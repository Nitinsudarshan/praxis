use crate::core::error::{PraxisError, Result};
use crate::core::models::*;
use crate::core::parser::{extract_and_parse, structured::ParsedResume};
use crate::core::storage::DocumentVault;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use uuid::Uuid;

pub fn ingest_document(
    conn: &mut Connection,
    vault: &DocumentVault,
    filename: &str,
    bytes: &[u8],
    source_type: SourceType,
    replaces_document_id: Option<&str>,
) -> Result<UploadResult> {
    if bytes.is_empty() {
        return Err(PraxisError::InvalidInput(
            "Uploaded file is empty.".to_string(),
        ));
    }

    let extension = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let mime_type = match (&source_type, extension.as_str()) {
        (SourceType::ResumePdf | SourceType::LinkedinPdf | SourceType::ProfessionalDocPdf, _)
        | (_, "pdf") => "application/pdf",
        (SourceType::ResumeDocx | SourceType::ProfessionalDocDocx, _) | (_, "docx") => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        _ => {
            return Err(PraxisError::UnsupportedFormat(format!(
                "Unsupported file type '.{extension}'. Please upload a PDF or DOCX document."
            )))
        }
    };

    let extracted = extract_and_parse(bytes, &source_type)?;
    let doc_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    let (stored_rel_path, sha256, file_size) = vault.store_bytes(&doc_id, &extension, bytes)?;

    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO source_documents (
            id, original_filename, source_type, mime_type, sha256, stored_rel_path,
            file_size, raw_text, parse_status, parse_notes, is_active, replaced_by_id, uploaded_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, NULL, ?11)",
        params![
            doc_id,
            filename,
            source_type.as_str(),
            mime_type,
            sha256,
            stored_rel_path,
            file_size as i64,
            extracted.raw_text,
            extracted.parse_status,
            extracted.parse_notes,
            now
        ],
    )?;

    if let Some(old_id) = replaces_document_id {
        tx.execute(
            "UPDATE source_documents SET is_active = 0, replaced_by_id = ?1 WHERE id = ?2",
            params![doc_id, old_id],
        )?;
    }

    let (facts_extracted, conflicts_detected, experiences_added, educations_added, skills_added) =
        merge_parsed_resume(&tx, &doc_id, &extracted.parsed, &now)?;

    tx.execute(
        "INSERT OR REPLACE INTO app_settings (key, value) VALUES ('onboarding_completed', 'true')",
        [],
    )?;

    tx.commit()?;

    let document = SourceDocument {
        id: doc_id,
        original_filename: filename.to_string(),
        source_type,
        mime_type: mime_type.to_string(),
        sha256,
        file_size,
        raw_text: extracted.raw_text,
        parse_status: extracted.parse_status,
        parse_notes: extracted.parse_notes,
        is_active: true,
        replaced_by_id: None,
        uploaded_at: now,
    };

    Ok(UploadResult {
        document,
        facts_extracted,
        conflicts_detected,
        experiences_added,
        educations_added,
        skills_added,
    })
}

fn merge_parsed_resume(
    tx: &rusqlite::Transaction<'_>,
    doc_id: &str,
    parsed: &ParsedResume,
    now: &str,
) -> Result<(usize, usize, usize, usize, usize)> {
    let mut facts_count = 0usize;
    let mut conflicts_count = 0usize;
    let mut exp_added = 0usize;
    let mut edu_added = 0usize;
    let mut skills_added = 0usize;

    // 1. Scalars -> extracted_facts + consolidated profile_attributes (with conflict preservation)
    for scalar in &parsed.scalars {
        let fact_id = Uuid::new_v4().to_string();
        let value_json = serde_json::to_string(&scalar.value)?;
        tx.execute(
            "INSERT INTO extracted_facts (
                id, source_document_id, field_key, value_json, extraction_kind,
                confidence, needs_review, extracted_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                fact_id,
                doc_id,
                scalar.field_key,
                value_json,
                scalar.extraction_kind.as_str(),
                scalar.confidence,
                scalar.needs_review as i32,
                now
            ],
        )?;
        facts_count += 1;

        let existing: Option<(String, Option<String>)> = tx
            .query_row(
                "SELECT value, source_document_id FROM profile_attributes WHERE field_key = ?1",
                params![scalar.field_key],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        match existing {
            None => {
                let attr_kind = match scalar.extraction_kind {
                    ExtractionKind::Explicit => AttributionKind::ExtractedExplicit,
                    ExtractionKind::Inferred => AttributionKind::ExtractedInferred,
                };
                tx.execute(
                    "INSERT INTO profile_attributes (
                        field_key, value, source_document_id, attribution_kind,
                        confidence, needs_review, created_at, updated_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        scalar.field_key,
                        scalar.value,
                        doc_id,
                        attr_kind.as_str(),
                        scalar.confidence,
                        scalar.needs_review as i32,
                        now,
                        now
                    ],
                )?;
            }
            Some((existing_val, existing_doc_id)) => {
                if !values_equivalent(&scalar.field_key, &existing_val, &scalar.value) {
                    // Never silently overwrite: record a conflict preserving both source values
                    let conflict_exists: bool = tx
                        .query_row(
                            "SELECT EXISTS(
                                SELECT 1 FROM profile_conflicts
                                WHERE field_key = ?1 AND lower(trim(candidate_value)) = lower(trim(?2)) AND status = 'open'
                            )",
                            params![scalar.field_key, scalar.value],
                            |row| row.get(0),
                        )?;
                    if !conflict_exists {
                        let conflict_id = Uuid::new_v4().to_string();
                        tx.execute(
                            "INSERT INTO profile_conflicts (
                                id, field_key, existing_value, existing_source_document_id,
                                candidate_value, candidate_source_document_id, candidate_confidence,
                                status, created_at, resolved_at
                            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'open', ?8, NULL)",
                            params![
                                conflict_id,
                                scalar.field_key,
                                existing_val,
                                existing_doc_id,
                                scalar.value,
                                doc_id,
                                scalar.confidence,
                                now
                            ],
                        )?;
                        conflicts_count += 1;
                    }
                }
            }
        }
    }

    // 2. Work experiences
    for exp in &parsed.experiences {
        let fact_id = Uuid::new_v4().to_string();
        let value_json = serde_json::json!({
            "organization": exp.organization,
            "designation": exp.designation,
            "start_date": exp.start_date,
            "end_date": exp.end_date,
        })
        .to_string();

        tx.execute(
            "INSERT INTO extracted_facts (
                id, source_document_id, field_key, value_json, extraction_kind,
                confidence, needs_review, extracted_at
            ) VALUES (?1, ?2, 'work_experience', ?3, ?4, ?5, ?6, ?7)",
            params![
                fact_id,
                doc_id,
                value_json,
                exp.extraction_kind.as_str(),
                exp.confidence,
                exp.needs_review as i32,
                now
            ],
        )?;
        facts_count += 1;

        let duplicate: bool = tx.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM work_experiences
                WHERE lower(trim(organization)) = lower(trim(?1))
                  AND lower(trim(designation)) = lower(trim(?2))
                  AND coalesce(start_date, '') = coalesce(?3, '')
            )",
            params![exp.organization, exp.designation, exp.start_date],
            |row| row.get(0),
        )?;

        if !duplicate {
            let id = Uuid::new_v4().to_string();
            let attr_kind = match exp.extraction_kind {
                ExtractionKind::Explicit => AttributionKind::ExtractedExplicit,
                ExtractionKind::Inferred => AttributionKind::ExtractedInferred,
            };
            tx.execute(
                "INSERT INTO work_experiences (
                    id, organization, designation, start_date, end_date, is_current,
                    industry, responsibilities_json, achievements_json, projects_json,
                    source_document_id, attribution_kind, confidence, needs_review,
                    created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                params![
                    id,
                    exp.organization,
                    exp.designation,
                    exp.start_date,
                    exp.end_date,
                    exp.is_current as i32,
                    exp.industry,
                    serde_json::to_string(&exp.responsibilities)?,
                    serde_json::to_string(&exp.achievements)?,
                    serde_json::to_string(&exp.projects)?,
                    doc_id,
                    attr_kind.as_str(),
                    exp.confidence,
                    exp.needs_review as i32,
                    now,
                    now
                ],
            )?;
            exp_added += 1;
        }
    }

    // 3. Educations
    for edu in &parsed.educations {
        let fact_id = Uuid::new_v4().to_string();
        let value_json = serde_json::json!({
            "institution": edu.institution,
            "qualification": edu.qualification,
            "field_of_study": edu.field_of_study,
        })
        .to_string();

        tx.execute(
            "INSERT INTO extracted_facts (
                id, source_document_id, field_key, value_json, extraction_kind,
                confidence, needs_review, extracted_at
            ) VALUES (?1, ?2, 'education', ?3, ?4, ?5, ?6, ?7)",
            params![
                fact_id,
                doc_id,
                value_json,
                edu.extraction_kind.as_str(),
                edu.confidence,
                edu.needs_review as i32,
                now
            ],
        )?;
        facts_count += 1;

        let duplicate: bool = tx.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM educations
                WHERE lower(trim(institution)) = lower(trim(?1))
                  AND lower(trim(qualification)) = lower(trim(?2))
            )",
            params![edu.institution, edu.qualification],
            |row| row.get(0),
        )?;

        if !duplicate {
            let id = Uuid::new_v4().to_string();
            let attr_kind = match edu.extraction_kind {
                ExtractionKind::Explicit => AttributionKind::ExtractedExplicit,
                ExtractionKind::Inferred => AttributionKind::ExtractedInferred,
            };
            tx.execute(
                "INSERT INTO educations (
                    id, institution, qualification, field_of_study, start_date, end_date,
                    source_document_id, attribution_kind, confidence, needs_review,
                    created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    id,
                    edu.institution,
                    edu.qualification,
                    edu.field_of_study,
                    edu.start_date,
                    edu.end_date,
                    doc_id,
                    attr_kind.as_str(),
                    edu.confidence,
                    edu.needs_review as i32,
                    now,
                    now
                ],
            )?;
            edu_added += 1;
        }
    }

    // 4. Skills
    for skill in &parsed.skills {
        let fact_id = Uuid::new_v4().to_string();
        let value_json = serde_json::json!({
            "name": skill.name,
            "category": skill.category.as_str(),
        })
        .to_string();

        tx.execute(
            "INSERT INTO extracted_facts (
                id, source_document_id, field_key, value_json, extraction_kind,
                confidence, needs_review, extracted_at
            ) VALUES (?1, ?2, 'skill', ?3, ?4, ?5, ?6, ?7)",
            params![
                fact_id,
                doc_id,
                value_json,
                skill.extraction_kind.as_str(),
                skill.confidence,
                skill.needs_review as i32,
                now
            ],
        )?;
        facts_count += 1;

        let duplicate: bool = tx.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM skills WHERE lower(trim(name)) = lower(trim(?1))
            )",
            params![skill.name],
            |row| row.get(0),
        )?;

        if !duplicate {
            let id = Uuid::new_v4().to_string();
            let attr_kind = match skill.extraction_kind {
                ExtractionKind::Explicit => AttributionKind::ExtractedExplicit,
                ExtractionKind::Inferred => AttributionKind::ExtractedInferred,
            };
            tx.execute(
                "INSERT INTO skills (
                    id, name, category, source_document_id, attribution_kind,
                    confidence, needs_review, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    skill.name,
                    skill.category.as_str(),
                    doc_id,
                    attr_kind.as_str(),
                    skill.confidence,
                    skill.needs_review as i32,
                    now,
                    now
                ],
            )?;
            skills_added += 1;
        }
    }

    Ok((
        facts_count,
        conflicts_count,
        exp_added,
        edu_added,
        skills_added,
    ))
}

pub fn upsert_user_attribute(conn: &Connection, field_key: &str, value: &str) -> Result<ProfileAttribute> {
    let trimmed_key = field_key.trim();
    if trimmed_key.is_empty() {
        return Err(PraxisError::InvalidInput("Field key cannot be empty".to_string()));
    }
    let trimmed_val = value.trim();
    let now = Utc::now().to_rfc3339();

    let existing_created: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT created_at, source_document_id FROM profile_attributes WHERE field_key = ?1",
            params![trimmed_key],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (created_at, source_doc_id) = match existing_created {
        Some((c, s)) => (c, s),
        None => (now.clone(), None),
    };

    conn.execute(
        "INSERT OR REPLACE INTO profile_attributes (
            field_key, value, source_document_id, attribution_kind,
            confidence, needs_review, created_at, updated_at
        ) VALUES (?1, ?2, ?3, 'user_confirmed', 1.0, 0, ?4, ?5)",
        params![trimmed_key, trimmed_val, source_doc_id, created_at, now],
    )?;

    Ok(ProfileAttribute {
        field_key: trimmed_key.to_string(),
        value: trimmed_val.to_string(),
        source_document_id: source_doc_id,
        attribution_kind: AttributionKind::UserConfirmed,
        confidence: 1.0,
        needs_review: false,
        created_at,
        updated_at: now,
    })
}

pub fn confirm_attribute(conn: &Connection, field_key: &str) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let updated = conn.execute(
        "UPDATE profile_attributes
         SET attribution_kind = 'user_confirmed', confidence = 1.0, needs_review = 0, updated_at = ?1
         WHERE field_key = ?2",
        params![now, field_key],
    )?;
    if updated == 0 {
        return Err(PraxisError::NotFound(format!("Attribute '{field_key}' not found")));
    }
    Ok(())
}

pub fn resolve_conflict(conn: &mut Connection, conflict_id: &str, use_candidate: bool) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let tx = conn.transaction()?;

    let conflict: Option<(String, String, Option<String>)> = tx
        .query_row(
            "SELECT field_key, candidate_value, candidate_source_document_id
             FROM profile_conflicts WHERE id = ?1",
            params![conflict_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let (field_key, candidate_value, candidate_doc_id) = conflict
        .ok_or_else(|| PraxisError::NotFound(format!("Conflict '{conflict_id}' not found")))?;

    if use_candidate {
        let created_at: String = tx
            .query_row(
                "SELECT created_at FROM profile_attributes WHERE field_key = ?1",
                params![field_key],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or_else(|| now.clone());

        tx.execute(
            "INSERT OR REPLACE INTO profile_attributes (
                field_key, value, source_document_id, attribution_kind,
                confidence, needs_review, created_at, updated_at
            ) VALUES (?1, ?2, ?3, 'user_confirmed', 1.0, 0, ?4, ?5)",
            params![field_key, candidate_value, candidate_doc_id, created_at, now],
        )?;
        tx.execute(
            "UPDATE profile_conflicts SET status = 'resolved_use_candidate', resolved_at = ?1 WHERE id = ?2",
            params![now, conflict_id],
        )?;
    } else {
        tx.execute(
            "UPDATE profile_attributes
             SET attribution_kind = 'user_confirmed', confidence = 1.0, needs_review = 0, updated_at = ?1
             WHERE field_key = ?2",
            params![now, field_key],
        )?;
        tx.execute(
            "UPDATE profile_conflicts SET status = 'resolved_keep_existing', resolved_at = ?1 WHERE id = ?2",
            params![now, conflict_id],
        )?;
    }

    tx.commit()?;
    Ok(())
}

pub fn save_work_experience(conn: &Connection, input: WorkExperienceInput) -> Result<WorkExperience> {
    if input.organization.trim().is_empty() || input.designation.trim().is_empty() {
        return Err(PraxisError::InvalidInput(
            "Organization and designation are required.".to_string(),
        ));
    }
    let now = Utc::now().to_rfc3339();
    let id = input.id.unwrap_or_else(|| Uuid::new_v4().to_string());

    let existing: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT created_at, source_document_id FROM work_experiences WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (created_at, source_document_id) = existing.unwrap_or_else(|| (now.clone(), None));

    conn.execute(
        "INSERT OR REPLACE INTO work_experiences (
            id, organization, designation, start_date, end_date, is_current, industry,
            responsibilities_json, achievements_json, projects_json,
            source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'user_confirmed', 1.0, 0, ?12, ?13)",
        params![
            id,
            input.organization.trim(),
            input.designation.trim(),
            input.start_date,
            input.end_date,
            input.is_current as i32,
            input.industry,
            serde_json::to_string(&input.responsibilities)?,
            serde_json::to_string(&input.achievements)?,
            serde_json::to_string(&input.projects)?,
            source_document_id,
            created_at,
            now
        ],
    )?;

    Ok(WorkExperience {
        id,
        organization: input.organization.trim().to_string(),
        designation: input.designation.trim().to_string(),
        start_date: input.start_date,
        end_date: input.end_date,
        is_current: input.is_current,
        industry: input.industry,
        responsibilities: input.responsibilities,
        achievements: input.achievements,
        projects: input.projects,
        source_document_id,
        attribution_kind: AttributionKind::UserConfirmed,
        confidence: 1.0,
        needs_review: false,
        created_at,
        updated_at: now,
    })
}

pub fn delete_work_experience(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM work_experiences WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn save_education(conn: &Connection, input: EducationInput) -> Result<Education> {
    if input.institution.trim().is_empty() || input.qualification.trim().is_empty() {
        return Err(PraxisError::InvalidInput(
            "Institution and qualification are required.".to_string(),
        ));
    }
    let now = Utc::now().to_rfc3339();
    let id = input.id.unwrap_or_else(|| Uuid::new_v4().to_string());

    let existing: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT created_at, source_document_id FROM educations WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (created_at, source_document_id) = existing.unwrap_or_else(|| (now.clone(), None));

    conn.execute(
        "INSERT OR REPLACE INTO educations (
            id, institution, qualification, field_of_study, start_date, end_date,
            source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'user_confirmed', 1.0, 0, ?8, ?9)",
        params![
            id,
            input.institution.trim(),
            input.qualification.trim(),
            input.field_of_study,
            input.start_date,
            input.end_date,
            source_document_id,
            created_at,
            now
        ],
    )?;

    Ok(Education {
        id,
        institution: input.institution.trim().to_string(),
        qualification: input.qualification.trim().to_string(),
        field_of_study: input.field_of_study,
        start_date: input.start_date,
        end_date: input.end_date,
        source_document_id,
        attribution_kind: AttributionKind::UserConfirmed,
        confidence: 1.0,
        needs_review: false,
        created_at,
        updated_at: now,
    })
}

pub fn delete_education(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM educations WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn save_skill(conn: &Connection, input: SkillInput) -> Result<SkillItem> {
    if input.name.trim().is_empty() {
        return Err(PraxisError::InvalidInput("Skill name is required.".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let id = input.id.unwrap_or_else(|| Uuid::new_v4().to_string());

    let existing: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT created_at, source_document_id FROM skills WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    let (created_at, source_document_id) = existing.unwrap_or_else(|| (now.clone(), None));

    conn.execute(
        "INSERT OR REPLACE INTO skills (
            id, name, category, source_document_id, attribution_kind,
            confidence, needs_review, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, 'user_confirmed', 1.0, 0, ?5, ?6)",
        params![
            id,
            input.name.trim(),
            input.category.as_str(),
            source_document_id,
            created_at,
            now
        ],
    )?;

    Ok(SkillItem {
        id,
        name: input.name.trim().to_string(),
        category: input.category,
        source_document_id,
        attribution_kind: AttributionKind::UserConfirmed,
        confidence: 1.0,
        needs_review: false,
        created_at,
        updated_at: now,
    })
}

pub fn delete_skill(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM skills WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn delete_document(conn: &Connection, vault: &DocumentVault, doc_id: &str) -> Result<()> {
    let rel_path: Option<String> = conn
        .query_row(
            "SELECT stored_rel_path FROM source_documents WHERE id = ?1",
            params![doc_id],
            |row| row.get(0),
        )
        .optional()?;

    let rel_path = rel_path.ok_or_else(|| PraxisError::NotFound("Document not found".to_string()))?;
    conn.execute("DELETE FROM source_documents WHERE id = ?1", params![doc_id])?;
    vault.delete_stored_file(&rel_path)?;
    Ok(())
}

pub fn get_stored_rel_path(conn: &Connection, doc_id: &str) -> Result<(String, String)> {
    conn.query_row(
        "SELECT stored_rel_path, original_filename FROM source_documents WHERE id = ?1",
        params![doc_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()?
    .ok_or_else(|| PraxisError::NotFound("Document not found".to_string()))
}

pub fn get_profile_snapshot(
    conn: &Connection,
    data_dir: &Path,
    db_path: &Path,
    documents_dir: &Path,
    log_path: &Path,
) -> Result<ProfileSnapshot> {
    let mut attr_stmt = conn.prepare(
        "SELECT field_key, value, source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
         FROM profile_attributes ORDER BY field_key",
    )?;
    let attributes = attr_stmt
        .query_map([], |row| {
            Ok(ProfileAttribute {
                field_key: row.get(0)?,
                value: row.get(1)?,
                source_document_id: row.get(2)?,
                attribution_kind: AttributionKind::from_db(&row.get::<_, String>(3)?),
                confidence: row.get(4)?,
                needs_review: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut exp_stmt = conn.prepare(
        "SELECT id, organization, designation, start_date, end_date, is_current, industry,
                responsibilities_json, achievements_json, projects_json,
                source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
         FROM work_experiences ORDER BY is_current DESC, created_at DESC",
    )?;
    let experiences = exp_stmt
        .query_map([], |row| {
            let resp_json: String = row.get(7)?;
            let ach_json: String = row.get(8)?;
            let proj_json: String = row.get(9)?;
            Ok(WorkExperience {
                id: row.get(0)?,
                organization: row.get(1)?,
                designation: row.get(2)?,
                start_date: row.get(3)?,
                end_date: row.get(4)?,
                is_current: row.get::<_, i32>(5)? != 0,
                industry: row.get(6)?,
                responsibilities: serde_json::from_str(&resp_json).unwrap_or_default(),
                achievements: serde_json::from_str(&ach_json).unwrap_or_default(),
                projects: serde_json::from_str(&proj_json).unwrap_or_default(),
                source_document_id: row.get(10)?,
                attribution_kind: AttributionKind::from_db(&row.get::<_, String>(11)?),
                confidence: row.get(12)?,
                needs_review: row.get::<_, i32>(13)? != 0,
                created_at: row.get(14)?,
                updated_at: row.get(15)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut edu_stmt = conn.prepare(
        "SELECT id, institution, qualification, field_of_study, start_date, end_date,
                source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
         FROM educations ORDER BY end_date DESC, created_at DESC",
    )?;
    let educations = edu_stmt
        .query_map([], |row| {
            Ok(Education {
                id: row.get(0)?,
                institution: row.get(1)?,
                qualification: row.get(2)?,
                field_of_study: row.get(3)?,
                start_date: row.get(4)?,
                end_date: row.get(5)?,
                source_document_id: row.get(6)?,
                attribution_kind: AttributionKind::from_db(&row.get::<_, String>(7)?),
                confidence: row.get(8)?,
                needs_review: row.get::<_, i32>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut skill_stmt = conn.prepare(
        "SELECT id, name, category, source_document_id, attribution_kind, confidence, needs_review, created_at, updated_at
         FROM skills ORDER BY category, lower(name)",
    )?;
    let skills = skill_stmt
        .query_map([], |row| {
            Ok(SkillItem {
                id: row.get(0)?,
                name: row.get(1)?,
                category: SkillCategory::from_db(&row.get::<_, String>(2)?),
                source_document_id: row.get(3)?,
                attribution_kind: AttributionKind::from_db(&row.get::<_, String>(4)?),
                confidence: row.get(5)?,
                needs_review: row.get::<_, i32>(6)? != 0,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut doc_stmt = conn.prepare(
        "SELECT id, original_filename, source_type, mime_type, sha256, file_size, raw_text,
                parse_status, parse_notes, is_active, replaced_by_id, uploaded_at
         FROM source_documents ORDER BY uploaded_at DESC",
    )?;
    let documents = doc_stmt
        .query_map([], |row| {
            Ok(SourceDocument {
                id: row.get(0)?,
                original_filename: row.get(1)?,
                source_type: SourceType::from_db(&row.get::<_, String>(2)?),
                mime_type: row.get(3)?,
                sha256: row.get(4)?,
                file_size: row.get::<_, i64>(5)? as u64,
                raw_text: row.get(6)?,
                parse_status: row.get(7)?,
                parse_notes: row.get(8)?,
                is_active: row.get::<_, i32>(9)? != 0,
                replaced_by_id: row.get(10)?,
                uploaded_at: row.get(11)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut conf_stmt = conn.prepare(
        "SELECT id, field_key, existing_value, existing_source_document_id,
                candidate_value, candidate_source_document_id, candidate_confidence,
                status, created_at, resolved_at
         FROM profile_conflicts ORDER BY CASE WHEN status = 'open' THEN 0 ELSE 1 END, created_at DESC",
    )?;
    let conflicts = conf_stmt
        .query_map([], |row| {
            Ok(ProfileConflict {
                id: row.get(0)?,
                field_key: row.get(1)?,
                existing_value: row.get(2)?,
                existing_source_document_id: row.get(3)?,
                candidate_value: row.get(4)?,
                candidate_source_document_id: row.get(5)?,
                candidate_confidence: row.get(6)?,
                status: row.get(7)?,
                created_at: row.get(8)?,
                resolved_at: row.get(9)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let extracted_facts_count: usize = conn.query_row(
        "SELECT COUNT(*) FROM extracted_facts",
        [],
        |row| row.get::<_, i64>(0),
    )? as usize;

    let onboarding_completed: bool = conn
        .query_row(
            "SELECT value FROM app_settings WHERE key = 'onboarding_completed'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .map(|v| v == "true")
        .unwrap_or(false)
        || !documents.is_empty()
        || !attributes.is_empty();

    Ok(ProfileSnapshot {
        attributes,
        experiences,
        educations,
        skills,
        documents,
        conflicts,
        extracted_facts_count,
        settings: AppSettings {
            data_dir: data_dir.to_string_lossy().to_string(),
            db_path: db_path.to_string_lossy().to_string(),
            documents_dir: documents_dir.to_string_lossy().to_string(),
            log_path: log_path.to_string_lossy().to_string(),
            onboarding_completed,
            offline_mode_enforced: true,
        },
    })
}

pub fn set_onboarding_completed(conn: &Connection, completed: bool) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO app_settings (key, value) VALUES ('onboarding_completed', ?1)",
        params![if completed { "true" } else { "false" }],
    )?;
    Ok(())
}

pub fn dismiss_conflict(conn: &Connection, conflict_id: &str) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let updated = conn.execute(
        "UPDATE profile_conflicts SET status = 'dismissed', resolved_at = ?1 WHERE id = ?2",
        params![now, conflict_id],
    )?;
    if updated == 0 {
        return Err(PraxisError::NotFound(format!("Conflict '{conflict_id}' not found")));
    }
    Ok(())
}

/// Re-parses all active source documents from their preserved original binary files on disk.
/// Preserves all `user_confirmed` attributes, experiences, educations, and skills while
/// refreshing unconfirmed extracted data and clearing stale open conflicts.
pub fn reparse_all_documents(conn: &mut Connection, vault: &DocumentVault) -> Result<usize> {
    let docs: Vec<(String, String, String)> = {
        let mut stmt = conn.prepare(
            "SELECT id, stored_rel_path, source_type FROM source_documents
             WHERE is_active = 1 ORDER BY uploaded_at ASC",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.collect::<std::result::Result<Vec<_>, _>>()?
    };

    let now = Utc::now().to_rfc3339();
    let tx = conn.transaction()?;

    // Clear stale unconfirmed extractions while keeping all user_confirmed records intact
    tx.execute("DELETE FROM extracted_facts", [])?;
    tx.execute("DELETE FROM profile_conflicts WHERE status = 'open'", [])?;
    tx.execute(
        "DELETE FROM profile_attributes WHERE attribution_kind != 'user_confirmed'",
        [],
    )?;
    tx.execute(
        "DELETE FROM work_experiences WHERE attribution_kind != 'user_confirmed'",
        [],
    )?;
    tx.execute(
        "DELETE FROM educations WHERE attribution_kind != 'user_confirmed'",
        [],
    )?;
    tx.execute(
        "DELETE FROM skills WHERE attribution_kind != 'user_confirmed'",
        [],
    )?;

    let mut reparsed = 0usize;
    for (doc_id, rel_path, source_type_str) in docs {
        let disk_path = vault.resolve_path(&rel_path);
        if !disk_path.exists() {
            continue;
        }
        let bytes = std::fs::read(&disk_path)?;
        let source_type = SourceType::from_db(&source_type_str);
        if let Ok(extracted) = extract_and_parse(&bytes, &source_type) {
            tx.execute(
                "UPDATE source_documents SET raw_text = ?1, parse_status = ?2, parse_notes = ?3 WHERE id = ?4",
                params![extracted.raw_text, extracted.parse_status, extracted.parse_notes, doc_id],
            )?;
            merge_parsed_resume(&tx, &doc_id, &extracted.parsed, &now)?;
            reparsed += 1;
        }
    }

    tx.commit()?;
    Ok(reparsed)
}

fn values_equivalent(field_key: &str, a: &str, b: &str) -> bool {
    let norm_a = a.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    let norm_b = b.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
    if norm_a == norm_b {
        return true;
    }
    if field_key == "phone" {
        let digits_a: String = a.chars().filter(|c| c.is_ascii_digit()).collect();
        let digits_b: String = b.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits_a.len() >= 10 && digits_b.len() >= 10 {
            let tail_a = &digits_a[digits_a.len() - 10..];
            let tail_b = &digits_b[digits_b.len() - 10..];
            return tail_a == tail_b;
        }
    }
    false
}
