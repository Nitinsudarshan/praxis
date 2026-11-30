# Praxis — Phase 1 Architecture

## Design Goals

- **Local-first & offline-capable:** Zero mandatory cloud services, zero Docker, zero external AI APIs, zero user registration.
- **Cross-platform from Day 1:** OS-appropriate application data directories via Tauri's `app_data_dir()` resolver (never hardcoded Windows paths).
- **Decoupled business logic:** All domain logic lives in pure Rust modules under `src-tauri/src/core/` with zero dependency on Tauri or OS-specific UI APIs. Tauri commands (`src-tauri/src/commands.rs`) are thin adapters over `core::PraxisEngine`.
- **Privacy by default:** Logs record operational events and error codes only — never personal data, document text, or file contents.

## High-Level Layers

```text
React + TypeScript + Vite UI (src/)
        │  Tauri IPC (typed invoke calls)
        ▼
Thin Tauri Shell (src-tauri/src/lib.rs, commands.rs)
        │  Resolves OS app_data_dir, opens OS dialogs
        ▼
Pure Rust Domain Core (src-tauri/src/core/)
  ├── db.rs          SQLite schema, migrations, transactions (bundled rusqlite)
  ├── models.rs      Domain types, attribution, confidence, conflict models
  ├── storage.rs     Immutable local document vault + SHA-256 content addressing
  ├── parser/        Local PDF (pdf-extract) & DOCX (zip + quick-xml) extraction
  │   ├── pdf.rs     PDF text extraction
  │   ├── docx.rs    DOCX XML paragraph & table extraction
  │   └── structured.rs  Deterministic heuristic parser (explicit vs inferred + confidence)
  ├── profile.rs     5-layer profile consolidation, conflict detection, user confirmation
  ├── backup.rs      ZIP backup/restore (DB + documents + manifest), JSON/Markdown export
  └── logging.rs     PII-free operational file logger
```

## Five-Layer Profile Data Model

1. **Original Source Documents (`source_documents`)**
   - Immutable binary copies stored in `<app_data_dir>/documents/<id>.<ext>` with SHA-256 checksum, MIME type, `source_type` (`resume_pdf`, `resume_docx`, `linkedin_pdf`, `manual`, future sources), `raw_text`, and replacement chain (`replaced_by_id`).
   - Multiple documents associate with **one** consolidated professional profile.
2. **Extracted Facts (`extracted_facts`)**
   - Every parsed attribute is recorded against its `source_document_id` with `field_key`, `value_json`, `extraction_kind` (`explicit` | `inferred`), `confidence` (`0.0..=1.0`), `needs_review`, and `extracted_at`.
3. **Consolidated Profile (`profile_attributes`, `work_experiences`, `educations`, `skills`, `profile_links`)**
   - Single source of truth for the user's professional identity.
   - Every attribute carries `source_document_id`, `attribution_kind` (`extracted_explicit` | `extracted_inferred` | `user_confirmed`), `confidence`, `created_at`, and `updated_at`.
4. **Conflict Preservation (`profile_conflicts`)**
   - When a newly uploaded document produces a different value for a scalar field (e.g., email, phone, location, full name, headline) that already has a value, Praxis **never silently overwrites** the existing value.
   - Both the existing value and candidate value (with their source document IDs, confidence scores, and timestamps) are stored in `profile_conflicts` for explicit user resolution.
5. **User-Confirmed State**
   - Editing or confirming any field marks `attribution_kind = 'user_confirmed'`, preserving original source documents and raw extracted facts for full auditability.

## Extensibility for Phases 2–6

- **Phase 2 (Profile Intelligence):** `extracted_facts` + `confidence` + `needs_review` + `profile_conflicts` provide the exact substrate for clarification questions and progressive profiling.
- **Phase 3 (Opportunity Engine):** Normalized `work_experiences`, `skills`, and `educations` tables are ready for local matching and transparent scoring.
- **Phase 4 (Competency Intelligence):** Structured roles, achievements, projects, and skill categories support competency mapping and radar visualizations.
- **Phase 5 (Vox Integration):** Because `PraxisEngine` is decoupled from Tauri, a future local IPC/CLI or Vox adapter can read/propose profile updates using the same confirmation & attribution pipeline.
- **Phase 6 (Hosted Sync):** Every record has stable UUIDs and ISO-8601 timestamps (`created_at`, `updated_at`) for future opt-in sync without breaking local-first operation.
