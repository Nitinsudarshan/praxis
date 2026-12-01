use crate::core::models::*;
use crate::core::PraxisEngine;
use std::path::PathBuf;
use tauri::State;

type CmdResult<T> = Result<T, String>;

fn map_err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[tauri::command]
pub fn get_profile_snapshot(engine: State<'_, PraxisEngine>) -> CmdResult<ProfileSnapshot> {
    engine.get_profile_snapshot().map_err(map_err)
}

#[tauri::command]
pub fn upload_document_path(
    engine: State<'_, PraxisEngine>,
    path: String,
    source_type: SourceType,
    replaces_document_id: Option<String>,
) -> CmdResult<UploadResult> {
    engine
        .upload_document_from_path(
            &PathBuf::from(path),
            source_type,
            replaces_document_id.as_deref(),
        )
        .map_err(map_err)
}

#[tauri::command]
pub fn delete_document(engine: State<'_, PraxisEngine>, doc_id: String) -> CmdResult<()> {
    engine.delete_document(&doc_id).map_err(map_err)
}

#[tauri::command]
pub fn export_source_document(
    engine: State<'_, PraxisEngine>,
    doc_id: String,
    destination: String,
) -> CmdResult<()> {
    engine
        .export_source_document(&doc_id, &PathBuf::from(destination))
        .map_err(map_err)
}

#[tauri::command]
pub fn update_attribute(
    engine: State<'_, PraxisEngine>,
    field_key: String,
    value: String,
) -> CmdResult<ProfileAttribute> {
    engine.update_attribute(&field_key, &value).map_err(map_err)
}

#[tauri::command]
pub fn confirm_attribute(engine: State<'_, PraxisEngine>, field_key: String) -> CmdResult<()> {
    engine.confirm_attribute(&field_key).map_err(map_err)
}

#[tauri::command]
pub fn resolve_conflict(
    engine: State<'_, PraxisEngine>,
    conflict_id: String,
    use_candidate: bool,
) -> CmdResult<()> {
    engine
        .resolve_conflict(&conflict_id, use_candidate)
        .map_err(map_err)
}

#[tauri::command]
pub fn dismiss_conflict(engine: State<'_, PraxisEngine>, conflict_id: String) -> CmdResult<()> {
    engine.dismiss_conflict(&conflict_id).map_err(map_err)
}

#[tauri::command]
pub fn reparse_all_documents(engine: State<'_, PraxisEngine>) -> CmdResult<usize> {
    engine.reparse_all_documents().map_err(map_err)
}

#[tauri::command]
pub fn save_work_experience(
    engine: State<'_, PraxisEngine>,
    input: WorkExperienceInput,
) -> CmdResult<WorkExperience> {
    engine.save_work_experience(input).map_err(map_err)
}

#[tauri::command]
pub fn delete_work_experience(engine: State<'_, PraxisEngine>, id: String) -> CmdResult<()> {
    engine.delete_work_experience(&id).map_err(map_err)
}

#[tauri::command]
pub fn save_education(
    engine: State<'_, PraxisEngine>,
    input: EducationInput,
) -> CmdResult<Education> {
    engine.save_education(input).map_err(map_err)
}

#[tauri::command]
pub fn delete_education(engine: State<'_, PraxisEngine>, id: String) -> CmdResult<()> {
    engine.delete_education(&id).map_err(map_err)
}

#[tauri::command]
pub fn save_skill(engine: State<'_, PraxisEngine>, input: SkillInput) -> CmdResult<SkillItem> {
    engine.save_skill(input).map_err(map_err)
}

#[tauri::command]
pub fn delete_skill(engine: State<'_, PraxisEngine>, id: String) -> CmdResult<()> {
    engine.delete_skill(&id).map_err(map_err)
}

#[tauri::command]
pub fn set_onboarding_completed(
    engine: State<'_, PraxisEngine>,
    completed: bool,
) -> CmdResult<()> {
    engine.set_onboarding_completed(completed).map_err(map_err)
}

#[tauri::command]
pub fn create_backup(
    engine: State<'_, PraxisEngine>,
    destination: String,
) -> CmdResult<BackupManifest> {
    engine
        .create_backup(&PathBuf::from(destination))
        .map_err(map_err)
}

#[tauri::command]
pub fn restore_backup(
    engine: State<'_, PraxisEngine>,
    archive_path: String,
) -> CmdResult<BackupManifest> {
    engine
        .restore_backup(&PathBuf::from(archive_path))
        .map_err(map_err)
}

#[tauri::command]
pub fn export_profile_json(
    engine: State<'_, PraxisEngine>,
    destination: String,
) -> CmdResult<()> {
    engine
        .export_profile_json(&PathBuf::from(destination))
        .map_err(map_err)
}

#[tauri::command]
pub fn export_profile_markdown(
    engine: State<'_, PraxisEngine>,
    destination: String,
) -> CmdResult<()> {
    engine
        .export_profile_markdown(&PathBuf::from(destination))
        .map_err(map_err)
}
