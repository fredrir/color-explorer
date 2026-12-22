use tauri::AppHandle;

use super::Sample;

pub async fn pick(_app: AppHandle) -> Sample {
    Err("unsupported".into())
}
