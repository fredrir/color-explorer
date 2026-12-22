use color_engine::Oklch;
use tauri::AppHandle;

#[cfg(target_os = "macos")]
#[path = "sampler/macos.rs"]
mod platform;

#[cfg(not(target_os = "macos"))]
#[path = "sampler/unsupported.rs"]
mod platform;

type Sample = Result<Option<Oklch>, String>;

#[tauri::command]
pub async fn pick_screen_color(app: AppHandle) -> Sample {
    platform::pick(app).await
}

#[tauri::command]
pub fn sampler_supported() -> bool {
    cfg!(target_os = "macos")
}
