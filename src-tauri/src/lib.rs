mod menu;
mod sampler;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .menu(menu::build)
        .on_menu_event(menu::emit_action)
        .invoke_handler(tauri::generate_handler![
            sampler::pick_screen_color,
            sampler::sampler_supported
        ])
        .run(tauri::generate_context!())
        .expect("failed to run app");
}
