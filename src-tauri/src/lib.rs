mod projects;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            projects::list_projects,
            projects::get_project_thumbnail
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
