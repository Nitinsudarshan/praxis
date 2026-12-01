pub mod commands;
pub mod core;

use crate::core::PraxisEngine;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to resolve OS app data directory: {e}"))?;
            let engine = PraxisEngine::open(app_data_dir)
                .map_err(|e| format!("Failed to initialize Praxis local engine: {e}"))?;
            app.manage(engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_profile_snapshot,
            commands::upload_document_path,
            commands::delete_document,
            commands::export_source_document,
            commands::update_attribute,
            commands::confirm_attribute,
            commands::resolve_conflict,
            commands::dismiss_conflict,
            commands::reparse_all_documents,
            commands::save_work_experience,
            commands::delete_work_experience,
            commands::save_education,
            commands::delete_education,
            commands::save_skill,
            commands::delete_skill,
            commands::set_onboarding_completed,
            commands::create_backup,
            commands::restore_backup,
            commands::export_profile_json,
            commands::export_profile_markdown,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Praxis desktop application");
}
