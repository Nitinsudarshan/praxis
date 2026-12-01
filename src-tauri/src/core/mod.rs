pub mod backup;
pub mod db;
pub mod error;
pub mod logging;
pub mod models;
pub mod parser;
pub mod profile;
pub mod storage;

use crate::core::error::Result;
use crate::core::logging::AppLogger;
use crate::core::models::*;
use crate::core::storage::DocumentVault;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Pure-Rust, OS-agnostic Praxis core engine.
/// Independent of Tauri and UI layers so all business logic is unit- and integration-testable.
pub struct PraxisEngine {
    data_dir: PathBuf,
    db_path: PathBuf,
    vault: DocumentVault,
    logger: AppLogger,
    conn: Mutex<Connection>,
}

impl PraxisEngine {
    pub fn open(data_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&data_dir)?;
        let db_path = data_dir.join("praxis.db");
        let vault = DocumentVault::new(&data_dir)?;
        let logger = AppLogger::new(&data_dir);
        let conn = db::open_connection(&db_path)?;
        logger.info("engine_initialized", "schema_v1");

        Ok(Self {
            data_dir,
            db_path,
            vault,
            logger,
            conn: Mutex::new(conn),
        })
    }

    pub fn get_profile_snapshot(&self) -> Result<ProfileSnapshot> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::get_profile_snapshot(
            &conn,
            &self.data_dir,
            &self.db_path,
            self.vault.documents_dir(),
            self.logger.log_path(),
        )
    }

    pub fn upload_document_bytes(
        &self,
        filename: &str,
        bytes: &[u8],
        source_type: SourceType,
        replaces_document_id: Option<&str>,
    ) -> Result<UploadResult> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let res = profile::ingest_document(
            &mut conn,
            &self.vault,
            filename,
            bytes,
            source_type,
            replaces_document_id,
        );
        match &res {
            Ok(r) => self.logger.info(
                "document_ingested",
                &format!(
                    "type={} facts={} conflicts={}",
                    r.document.source_type.as_str(),
                    r.facts_extracted,
                    r.conflicts_detected
                ),
            ),
            Err(_) => self.logger.warn("document_ingest_failed", "parse_or_validation_error"),
        }
        res
    }

    pub fn upload_document_from_path(
        &self,
        path: &Path,
        source_type: SourceType,
        replaces_document_id: Option<&str>,
    ) -> Result<UploadResult> {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document");
        let bytes = std::fs::read(path)?;
        self.upload_document_bytes(filename, &bytes, source_type, replaces_document_id)
    }

    pub fn delete_document(&self, doc_id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::delete_document(&conn, &self.vault, doc_id)?;
        self.logger.info("document_deleted", "ok");
        Ok(())
    }

    pub fn export_source_document(&self, doc_id: &str, destination: &Path) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let (rel_path, _) = profile::get_stored_rel_path(&conn, doc_id)?;
        self.vault.export_document(&rel_path, destination)?;
        self.logger.info("document_exported", "ok");
        Ok(())
    }

    pub fn update_attribute(&self, field_key: &str, value: &str) -> Result<ProfileAttribute> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let attr = profile::upsert_user_attribute(&conn, field_key, value)?;
        self.logger.info("attribute_updated", &format!("key={field_key}"));
        Ok(attr)
    }

    pub fn confirm_attribute(&self, field_key: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::confirm_attribute(&conn, field_key)?;
        self.logger.info("attribute_confirmed", &format!("key={field_key}"));
        Ok(())
    }

    pub fn resolve_conflict(&self, conflict_id: &str, use_candidate: bool) -> Result<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        profile::resolve_conflict(&mut conn, conflict_id, use_candidate)?;
        self.logger.info(
            "conflict_resolved",
            if use_candidate { "use_candidate" } else { "keep_existing" },
        );
        Ok(())
    }

    pub fn dismiss_conflict(&self, conflict_id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::dismiss_conflict(&conn, conflict_id)?;
        self.logger.info("conflict_dismissed", "ok");
        Ok(())
    }

    pub fn reparse_all_documents(&self) -> Result<usize> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let count = profile::reparse_all_documents(&mut conn, &self.vault)?;
        self.logger
            .info("documents_reparsed", &format!("count={count}"));
        Ok(count)
    }

    pub fn save_work_experience(&self, input: WorkExperienceInput) -> Result<WorkExperience> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let exp = profile::save_work_experience(&conn, input)?;
        self.logger.info("experience_saved", "ok");
        Ok(exp)
    }

    pub fn delete_work_experience(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::delete_work_experience(&conn, id)?;
        self.logger.info("experience_deleted", "ok");
        Ok(())
    }

    pub fn save_education(&self, input: EducationInput) -> Result<Education> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let edu = profile::save_education(&conn, input)?;
        self.logger.info("education_saved", "ok");
        Ok(edu)
    }

    pub fn delete_education(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::delete_education(&conn, id)?;
        self.logger.info("education_deleted", "ok");
        Ok(())
    }

    pub fn save_skill(&self, input: SkillInput) -> Result<SkillItem> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let skill = profile::save_skill(&conn, input)?;
        self.logger.info("skill_saved", "ok");
        Ok(skill)
    }

    pub fn delete_skill(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::delete_skill(&conn, id)?;
        self.logger.info("skill_deleted", "ok");
        Ok(())
    }

    pub fn set_onboarding_completed(&self, completed: bool) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        profile::set_onboarding_completed(&conn, completed)
    }

    pub fn create_backup(&self, destination_zip: &Path) -> Result<BackupManifest> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let manifest =
            backup::create_backup_archive(&conn, self.vault.documents_dir(), destination_zip)?;
        self.logger.info(
            "backup_created",
            &format!("docs={}", manifest.document_count),
        );
        Ok(manifest)
    }

    pub fn restore_backup(&self, archive_path: &Path) -> Result<BackupManifest> {
        let mut conn_guard = self.conn.lock().expect("db mutex poisoned");
        // Drop active connection by swapping with an in-memory dummy before overwriting DB file
        let dummy = Connection::open_in_memory()?;
        let old_conn = std::mem::replace(&mut *conn_guard, dummy);
        drop(old_conn);

        let manifest =
            backup::restore_backup_archive(archive_path, &self.db_path, self.vault.documents_dir())?;
        let reopened = db::open_connection(&self.db_path)?;
        *conn_guard = reopened;
        self.logger.info("backup_restored", &format!("docs={}", manifest.document_count));
        Ok(manifest)
    }

    pub fn export_profile_json(&self, destination: &Path) -> Result<()> {
        let snapshot = self.get_profile_snapshot()?;
        backup::export_profile_json(&snapshot, destination)?;
        self.logger.info("profile_exported_json", "ok");
        Ok(())
    }

    pub fn export_profile_markdown(&self, destination: &Path) -> Result<()> {
        let snapshot = self.get_profile_snapshot()?;
        backup::export_profile_markdown(&snapshot, destination)?;
        self.logger.info("profile_exported_markdown", "ok");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_test_docx(paragraphs: &[&str]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();
            zip.start_file("word/document.xml", opts).unwrap();
            let mut xml = String::from(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
            );
            for p in paragraphs {
                let escaped = p
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;");
                xml.push_str(&format!("<w:p><w:r><w:t>{escaped}</w:t></w:r></w:p>"));
            }
            xml.push_str("</w:body></w:document>");
            zip.write_all(xml.as_bytes()).unwrap();
            zip.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn test_multi_resume_consolidation_and_conflict_preservation() {
        let tmp = TempDir::new().unwrap();
        let engine = PraxisEngine::open(tmp.path().to_path_buf()).unwrap();

        let docx_v1 = make_test_docx(&[
            "Aarav Mehta",
            "Principal Systems Architect",
            "aarav.mehta@example.com | +1 415-555-0192 | Austin, TX",
            "https://linkedin.com/in/aaravmehta",
            "Experience",
            "Staff Engineer at CloudScale Tech (Jan 2021 - Present)",
            "- Reduced p99 latency by 45% across distributed ingestion services",
            "- Led architecture reviews across 4 engineering teams",
            "Education",
            "B.Tech in Computer Science - National Institute of Technology (2012 - 2016)",
            "Skills",
            "Technical: Rust, TypeScript, React",
            "Tools: SQLite, Docker, AWS",
            "Certifications",
            "AWS Certified Solutions Architect",
        ]);

        let res1 = engine
            .upload_document_bytes("aarav_v1.docx", &docx_v1, SourceType::ResumeDocx, None)
            .unwrap();
        assert_eq!(res1.conflicts_detected, 0);
        assert!(res1.facts_extracted >= 6);
        assert_eq!(res1.experiences_added, 1);
        assert_eq!(res1.educations_added, 1);
        assert!(res1.skills_added >= 5);

        // Upload a second resume version with a DIFFERENT email and location
        let docx_v2 = make_test_docx(&[
            "Aarav Mehta",
            "aarav.work@example.org | +1 415-555-0192 | Seattle, WA",
            "Experience",
            "Senior Software Engineer at FinCore Payments (2018 - 2020)",
            "- Delivered 3x throughput improvement for settlement pipelines",
        ]);

        let res2 = engine
            .upload_document_bytes("aarav_v2.docx", &docx_v2, SourceType::ResumeDocx, None)
            .unwrap();

        // Must preserve both documents in one profile and flag conflicts rather than overwriting
        assert!(res2.conflicts_detected >= 1);

        let snap = engine.get_profile_snapshot().unwrap();
        assert_eq!(snap.documents.len(), 2);
        assert_eq!(snap.experiences.len(), 2);

        let email_attr = snap
            .attributes
            .iter()
            .find(|a| a.field_key == "email")
            .unwrap();
        assert_eq!(email_attr.value, "aarav.mehta@example.com");

        let email_conflict = snap
            .conflicts
            .iter()
            .find(|c| c.field_key == "email" && c.status == "open")
            .unwrap();
        assert_eq!(email_conflict.candidate_value, "aarav.work@example.org");

        // Resolve conflict by choosing candidate
        engine.resolve_conflict(&email_conflict.id, true).unwrap();
        let snap_after = engine.get_profile_snapshot().unwrap();
        let email_updated = snap_after
            .attributes
            .iter()
            .find(|a| a.field_key == "email")
            .unwrap();
        assert_eq!(email_updated.value, "aarav.work@example.org");
        assert_eq!(email_updated.attribution_kind, AttributionKind::UserConfirmed);
    }

    #[test]
    fn test_backup_restore_and_exports() {
        let tmp = TempDir::new().unwrap();
        let engine = PraxisEngine::open(tmp.path().to_path_buf()).unwrap();

        let docx = make_test_docx(&[
            "Maya Lin",
            "maya.lin@example.com",
            "Skills",
            "Rust, SQLite, Product Strategy",
        ]);
        let upload = engine
            .upload_document_bytes("maya.docx", &docx, SourceType::ResumeDocx, None)
            .unwrap();

        let backup_zip = tmp.path().join("praxis-backup.zip");
        let manifest = engine.create_backup(&backup_zip).unwrap();
        assert_eq!(manifest.document_count, 1);
        assert!(backup_zip.exists());

        // Export JSON, Markdown, and original document
        let json_out = tmp.path().join("profile.json");
        let md_out = tmp.path().join("profile.md");
        let doc_out = tmp.path().join("exported_maya.docx");
        engine.export_profile_json(&json_out).unwrap();
        engine.export_profile_markdown(&md_out).unwrap();
        engine
            .export_source_document(&upload.document.id, &doc_out)
            .unwrap();
        assert!(json_out.exists());
        assert!(md_out.exists());
        assert_eq!(std::fs::read(&doc_out).unwrap(), docx);

        // Restore into a completely fresh data directory
        let tmp2 = TempDir::new().unwrap();
        let engine2 = PraxisEngine::open(tmp2.path().to_path_buf()).unwrap();
        let restored = engine2.restore_backup(&backup_zip).unwrap();
        assert_eq!(restored.document_count, 1);

        let snap2 = engine2.get_profile_snapshot().unwrap();
        assert_eq!(snap2.documents.len(), 1);
        assert_eq!(
            snap2
                .attributes
                .iter()
                .find(|a| a.field_key == "full_name")
                .unwrap()
                .value,
            "Maya Lin"
        );
    }

    #[test]
    fn test_logs_contain_no_pii() {
        let tmp = TempDir::new().unwrap();
        let engine = PraxisEngine::open(tmp.path().to_path_buf()).unwrap();
        engine
            .update_attribute("email", "secret.person@example.com")
            .unwrap();
        engine.update_attribute("full_name", "Secret Person").unwrap();

        let log_contents = std::fs::read_to_string(tmp.path().join("logs").join("praxis.log")).unwrap();
        assert!(!log_contents.contains("secret.person@example.com"));
        assert!(!log_contents.contains("Secret Person"));
    }

    #[test]
    fn test_executive_resume_layout_and_no_false_location() {
        let resume_text = "\
Rohan Sharma Phone: +91 98 1234 5678
Email: rohan.sharma@example.com
Business & Operations Leader | Education & EdTech | Growth, Scale & Execution
Business and operations leader with 14+ years of experience driving growth, operational excellence, and organizational scale across Education and EdTech ecosystems.
WORK EXPERIENCE
Head - CEO's Office | Strategy, Programs & Operations October 2025 - Present
EduBridge Foundation | Education & Employability | Social Impact
Partner with the CEO to drive strategic initiatives and operational governance.
● Drive execution and performance management across key organizational initiatives.
● Reduced operational turnaround time by 40% through workflow automation.
Chief Business Officer (CBO) | Business Operations & Growth February 2024 - June 2024
LearnSphere | K-12 Assessments & Test Prep | EdTech
● Led cross-functional operations across Sales, Product, Marketing, and Delivery.
● Expanded institutional partnerships, driving 35% YoY growth in contract value.
EDUCATION, CERTIFICATIONS & CREDENTIALS
Education
MBA (PGDM) | Great Lakes Institute of Management (In Progress) Aug 2025 - July 2027
Bachelor of Engineering (Mechanical) | Vemana Institute of Technology July 2006 - August 2010
Operational Excellence
Lean Six Sigma Black Belt (LSSGB) - AIGPE
Data Analytics, Business Analytics, and Business Intelligence
Google Data Analytics - Google Career Certificates
Leadership Strategies and Organizational Development
Leadership Skills - IIM Ahmedabad
";
        let parsed = parser::structured::parse_resume_text(resume_text, &SourceType::ResumePdf);

        let scalar = |k: &str| {
            parsed
                .scalars
                .iter()
                .find(|s| s.field_key == k)
                .map(|s| s.value.as_str())
        };

        assert_eq!(scalar("full_name"), Some("Rohan Sharma"));
        assert_eq!(scalar("phone"), Some("+91 98 1234 5678"));
        assert_eq!(scalar("email"), Some("rohan.sharma@example.com"));
        assert_eq!(
            scalar("location"),
            None,
            "Must NOT fabricate a false location from 'Business Analytics, and'"
        );
        assert!(scalar("headline").unwrap().contains("Business & Operations Leader"));
        assert!(scalar("summary").unwrap().contains("14+ years"));

        assert_eq!(parsed.experiences.len(), 2);
        assert_eq!(parsed.experiences[0].organization, "EduBridge Foundation");
        assert!(parsed.experiences[0].designation.contains("Head - CEO's Office"));
        assert!(parsed.experiences[0].is_current);
        assert_eq!(
            parsed.experiences[0].industry.as_deref(),
            Some("Education & Employability | Social Impact")
        );
        assert!(!parsed.experiences[0].achievements.is_empty());

        assert_eq!(parsed.educations.len(), 2);
        assert_eq!(parsed.educations[0].qualification, "MBA (PGDM)");
        assert!(parsed.educations[0].institution.contains("Great Lakes"));
        assert_eq!(parsed.educations[1].field_of_study.as_deref(), Some("Mechanical"));

        let certs: Vec<&str> = parsed
            .skills
            .iter()
            .filter(|s| s.category == SkillCategory::Certification)
            .map(|s| s.name.as_str())
            .collect();
        assert!(certs.iter().any(|c| c.contains("Lean Six Sigma")));
        assert!(certs.iter().any(|c| c.contains("Google Data Analytics")));
        assert!(certs.iter().any(|c| c.contains("IIM Ahmedabad")));
    }

    #[test]
    fn test_pdf_kerning_repair() {
        let fragmented = "W O R K  E X P E R I E N C E\nB usiness A n alytics, and D ata";
        let repaired = parser::pdf::repair_kerning_artifacts(fragmented);
        assert!(repaired.contains("WORK"));
        assert!(repaired.contains("EXPERIENCE"));
        assert!(repaired.contains("Business"));
        assert!(repaired.contains("Analytics"));
    }
}
