use crate::core::error::Result;
use rusqlite::Connection;
use std::path::Path;

pub const SCHEMA_VERSION: u32 = 1;

pub fn open_connection(db_path: &Path) -> Result<Connection> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        ",
    )?;
    initialize_schema(&conn)?;
    Ok(conn)
}

fn initialize_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS source_documents (
            id TEXT PRIMARY KEY,
            original_filename TEXT NOT NULL,
            source_type TEXT NOT NULL,
            mime_type TEXT NOT NULL,
            sha256 TEXT NOT NULL,
            stored_rel_path TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            raw_text TEXT NOT NULL,
            parse_status TEXT NOT NULL,
            parse_notes TEXT,
            is_active INTEGER NOT NULL DEFAULT 1,
            replaced_by_id TEXT,
            uploaded_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS extracted_facts (
            id TEXT PRIMARY KEY,
            source_document_id TEXT NOT NULL,
            field_key TEXT NOT NULL,
            value_json TEXT NOT NULL,
            extraction_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            needs_review INTEGER NOT NULL DEFAULT 0,
            extracted_at TEXT NOT NULL,
            FOREIGN KEY (source_document_id) REFERENCES source_documents(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS profile_attributes (
            field_key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            source_document_id TEXT,
            attribution_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            needs_review INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS work_experiences (
            id TEXT PRIMARY KEY,
            organization TEXT NOT NULL,
            designation TEXT NOT NULL,
            start_date TEXT,
            end_date TEXT,
            is_current INTEGER NOT NULL DEFAULT 0,
            industry TEXT,
            responsibilities_json TEXT NOT NULL DEFAULT '[]',
            achievements_json TEXT NOT NULL DEFAULT '[]',
            projects_json TEXT NOT NULL DEFAULT '[]',
            source_document_id TEXT,
            attribution_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            needs_review INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS educations (
            id TEXT PRIMARY KEY,
            institution TEXT NOT NULL,
            qualification TEXT NOT NULL,
            field_of_study TEXT,
            start_date TEXT,
            end_date TEXT,
            source_document_id TEXT,
            attribution_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            needs_review INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS skills (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            category TEXT NOT NULL,
            source_document_id TEXT,
            attribution_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            needs_review INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS profile_conflicts (
            id TEXT PRIMARY KEY,
            field_key TEXT NOT NULL,
            existing_value TEXT NOT NULL,
            existing_source_document_id TEXT,
            candidate_value TEXT NOT NULL,
            candidate_source_document_id TEXT,
            candidate_confidence REAL NOT NULL,
            status TEXT NOT NULL DEFAULT 'open',
            created_at TEXT NOT NULL,
            resolved_at TEXT,
            FOREIGN KEY (existing_source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL,
            FOREIGN KEY (candidate_source_document_id) REFERENCES source_documents(id) ON DELETE SET NULL
        );

        CREATE INDEX IF NOT EXISTS idx_extracted_facts_doc ON extracted_facts(source_document_id);
        CREATE INDEX IF NOT EXISTS idx_conflicts_status ON profile_conflicts(status);
        ",
    )?;

    conn.execute(
        "INSERT OR REPLACE INTO schema_meta (key, value) VALUES ('schema_version', ?1)",
        [SCHEMA_VERSION.to_string()],
    )?;

    Ok(())
}
