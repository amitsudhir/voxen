#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
use cpal::traits::{DeviceTrait, HostTrait};
use std::sync::Mutex;
#[derive(Default)] struct Recording(Mutex<Option<audio::Capture>>);
#[tauri::command] fn microphones()->Result<Vec<String>,String>{cpal::default_host().input_devices().map_err(|e|e.to_string())?.map(|d|d.name().map_err(|e|e.to_string())).collect()}
#[tauri::command] async fn start_recording(index:Option<usize>,state:tauri::State<'_,Recording>)->Result<(),String>{let mut slot=state.0.lock().map_err(|e|e.to_string())?;if slot.is_some(){return Err("Already recording".into())}*slot=Some(audio::start(index)?);Ok(())}
#[tauri::command] async fn stop_recording(state:tauri::State<'_,Recording>)->Result<f64,String>{let capture=state.0.lock().map_err(|e|e.to_string())?.take().ok_or("Not recording")?;let _=capture.stop.send(());let pcm=capture.result.recv().map_err(|e|e.to_string())??;Ok(pcm.len() as f64/16000.0)}
fn main(){tauri::Builder::default().manage(Recording::default()).invoke_handler(tauri::generate_handler![microphones,start_recording,stop_recording]).run(tauri::generate_context!()).expect("Voxen failed to start");}
