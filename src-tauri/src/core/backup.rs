use crate::core::db::SCHEMA_VERSION;
use crate::core::error::{PraxisError, Result};
use crate::core::models::{BackupManifest, ProfileSnapshot};
use chrono::Utc;
use rusqlite::backup::Backup;
use rusqlite::Connection;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub fn create_backup_archive(
    conn: &Connection,
    documents_dir: &Path,
    destination_zip: &Path,
) -> Result<BackupManifest> {
    if let Some(parent) = destination_zip.parent() {
        fs::create_dir_all(parent)?;
    }

    // Create a clean atomic SQLite snapshot using the SQLite Online Backup API
    let snapshot_tmp = destination_zip.with_extension("praxis-db-snapshot.tmp");
    {
        let mut dst_conn = Connection::open(&snapshot_tmp)?;
        let backup = Backup::new(conn, &mut dst_conn)?;
        backup.run_to_completion(100, Duration::from_millis(10), None)?;
    }

    let file = File::create(destination_zip)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    // 1. Add praxis.db
    let db_bytes = fs::read(&snapshot_tmp)?;
    zip.start_file("praxis.db", options)?;
    zip.write_all(&db_bytes)?;
    let _ = fs::remove_file(&snapshot_tmp);

    // 2. Add original documents
    let mut document_count = 0usize;
    if documents_dir.exists() {
        for entry in fs::read_dir(documents_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    let bytes = fs::read(&path)?;
                    zip.start_file(format!("documents/{name}"), options)?;
                    zip.write_all(&bytes)?;
                    document_count += 1;
                }
            }
        }
    }

    // 3. Add manifest.json
    let manifest = BackupManifest {
        app: "praxis".to_string(),
        schema_version: SCHEMA_VERSION,
        created_at: Utc::now().to_rfc3339(),
        document_count,
    };
    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    zip.start_file("manifest.json", options)?;
    zip.write_all(manifest_json.as_bytes())?;

    zip.finish()?;
    Ok(manifest)
}

pub fn restore_backup_archive(
    archive_path: &Path,
    db_path: &Path,
    documents_dir: &Path,
) -> Result<BackupManifest> {
    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;

    // Validate manifest first
    let manifest: BackupManifest = {
        let mut mf = archive.by_name("manifest.json").map_err(|_| {
            PraxisError::InvalidInput("Backup archive is missing manifest.json".to_string())
        })?;
        let mut s = String::new();
        mf.read_to_string(&mut s)?;
        serde_json::from_str(&s)?
    };

    if manifest.app != "praxis" {
        return Err(PraxisError::InvalidInput(
            "Archive is not a valid Praxis backup.".to_string(),
        ));
    }

    // Validate praxis.db exists in archive
    let mut db_bytes = Vec::new();
    {
        let mut db_entry = archive.by_name("praxis.db").map_err(|_| {
            PraxisError::InvalidInput("Backup archive is missing praxis.db".to_string())
        })?;
        db_entry.read_to_end(&mut db_bytes)?;
    }

    if !db_bytes.starts_with(b"SQLite format 3\0") {
        return Err(PraxisError::InvalidInput(
            "Backup database file is not a valid SQLite database.".to_string(),
        ));
    }

    // Remove stale WAL/SHM files before replacing DB
    let wal_path = db_path.with_extension("db-wal");
    let shm_path = db_path.with_extension("db-shm");
    let _ = fs::remove_file(&wal_path);
    let _ = fs::remove_file(&shm_path);

    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(db_path, &db_bytes)?;

    // Replace documents directory cleanly
    if documents_dir.exists() {
        fs::remove_dir_all(documents_dir)?;
    }
    fs::create_dir_all(documents_dir)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name()?.to_string();
        if let Some(rel) = name.strip_prefix("documents/") {
            if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
                continue;
            }
            let out_path = documents_dir.join(rel);
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            fs::write(out_path, buf)?;
        }
    }

    Ok(manifest)
}

pub fn export_profile_json(snapshot: &ProfileSnapshot, destination: &Path) -> Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(snapshot)?;
    fs::write(destination, json)?;
    Ok(())
}

pub fn export_profile_markdown(snapshot: &ProfileSnapshot, destination: &Path) -> Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut md = String::new();
    let get_attr = |key: &str| -> Option<&str> {
        snapshot
            .attributes
            .iter()
            .find(|a| a.field_key == key && !a.value.trim().is_empty())
            .map(|a| a.value.as_str())
    };

    let name = get_attr("full_name").unwrap_or("Professional Profile");
    md.push_str(&format!("# {name}\n\n"));

    if let Some(headline) = get_attr("headline") {
        md.push_str(&format!("**{headline}**\n\n"));
    }

    let mut contact_parts = Vec::new();
    if let Some(email) = get_attr("email") {
        contact_parts.push(email.to_string());
    }
    if let Some(phone) = get_attr("phone") {
        contact_parts.push(phone.to_string());
    }
    if let Some(loc) = get_attr("location") {
        contact_parts.push(loc.to_string());
    }
    if let Some(li) = get_attr("linkedin_url") {
        contact_parts.push(li.to_string());
    }
    if !contact_parts.is_empty() {
        md.push_str(&format!("{}\n\n", contact_parts.join(" | ")));
    }

    if let Some(summary) = get_attr("summary") {
        md.push_str("## Summary\n\n");
        md.push_str(summary);
        md.push_str("\n\n");
    }

    if !snapshot.experiences.is_empty() {
        md.push_str("## Professional Experience\n\n");
        for exp in &snapshot.experiences {
            let dates = match (&exp.start_date, &exp.end_date, exp.is_current) {
                (Some(s), _, true) => format!("{s} – Present"),
                (Some(s), Some(e), false) => format!("{s} – {e}"),
                (Some(s), None, false) => s.clone(),
                _ => String::new(),
            };
            md.push_str(&format!("### {} — {}\n", exp.designation, exp.organization));
            if !dates.is_empty() {
                md.push_str(&format!("*{dates}*\n"));
            }
            if let Some(ind) = &exp.industry {
                md.push_str(&format!("Industry: {ind}\n"));
            }
            md.push('\n');
            for r in &exp.responsibilities {
                md.push_str(&format!("- {r}\n"));
            }
            for a in &exp.achievements {
                md.push_str(&format!("- **Achievement:** {a}\n"));
            }
            for p in &exp.projects {
                md.push_str(&format!("- **Project:** {p}\n"));
            }
            md.push('\n');
        }
    }

    if !snapshot.educations.is_empty() {
        md.push_str("## Education\n\n");
        for edu in &snapshot.educations {
            let field = edu
                .field_of_study
                .as_deref()
                .map(|f| format!(" in {f}"))
                .unwrap_or_default();
            md.push_str(&format!("- **{}{field}** — {}", edu.qualification, edu.institution));
            if let Some(end) = &edu.end_date {
                md.push_str(&format!(" ({end})"));
            }
            md.push('\n');
        }
        md.push('\n');
    }

    if !snapshot.skills.is_empty() {
        md.push_str("## Skills & Certifications\n\n");
        for skill in &snapshot.skills {
            md.push_str(&format!("- {} ({})\n", skill.name, skill.category.as_str()));
        }
        md.push('\n');
    }

    fs::write(destination, md)?;
    Ok(())
}
