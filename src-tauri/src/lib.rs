mod commands;
mod models;
mod services;
mod utilities;

#[cfg(test)]
mod tests;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::projects_commands::list_projects,
            commands::projects_commands::get_project_thumbnail
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
