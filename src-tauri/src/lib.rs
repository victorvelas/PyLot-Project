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
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::projects_commands::list_projects,
            commands::projects_commands::get_project,
            commands::projects_commands::create_project,
            commands::projects_commands::update_project,
            commands::projects_commands::delete_project,
            commands::projects_commands::get_project_thumbnail,
            commands::projects_commands::import_project_thumbnail,
            commands::projects_commands::preview_project_thumbnail,
            commands::projects_commands::check_git_available,
            commands::projects_commands::get_project_git_status,
            commands::projects_commands::remove_project_git,
            commands::projects_commands::open_project_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
