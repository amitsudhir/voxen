#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use cpal::traits::{DeviceTrait, HostTrait};
#[tauri::command]
fn microphones() -> Result<Vec<String>, String> {
    cpal::default_host().input_devices().map_err(|e| e.to_string())?
        .map(|device| device.name().map_err(|e| e.to_string())).collect()
}
fn main() {
    tauri::Builder::default().invoke_handler(tauri::generate_handler![microphones])
        .run(tauri::generate_context!()).expect("Voxen failed to start");
}
