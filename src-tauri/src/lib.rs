//! AgentBox Core Engine
//!
//! Hardware detection, browser detection, model recommendations,
//! Ollama installation, configuration automation, and external API support.

mod api_provider;
mod browser;
pub mod commands;
mod hardware;
mod models;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            commands::scan_system,
            commands::hardware_info,
            commands::browser_info,
            commands::model_table,
            commands::check_ollama,
            commands::install_ollama,
            commands::download_model,
            commands::configure_privacy,
            commands::save_api_config,
            commands::load_api_config,
            commands::test_api_connection,
            commands::list_remote_models,
            commands::chat_api_send,
            commands::verify_model_installed,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AgentBox");
}
