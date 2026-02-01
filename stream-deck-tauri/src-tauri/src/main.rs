// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::sync::Mutex;
use tauri::Manager;

mod usb_detect;
mod fifine;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ButtonConfig {
    id: String,
    label: String,
    action_type: String, // "command", "url", "multiaction"
    action: String,
    icon: Option<String>,
    color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeckConfig {
    buttons: Vec<ButtonConfig>,
}

// Execute a command
#[tauri::command]
fn execute_command(command: String) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    let output = Command::new("cmd")
        .args(["/C", &command])
        .output();
    
    #[cfg(not(target_os = "windows"))]
    let output = Command::new("sh")
        .args(["-c", &command])
        .output();

    match output {
        Ok(result) => {
            let stdout = String::from_utf8_lossy(&result.stdout);
            let stderr = String::from_utf8_lossy(&result.stderr);
            
            if result.status.success() {
                Ok(stdout.to_string())
            } else {
                Err(format!("Command failed: {}", stderr))
            }
        }
        Err(e) => Err(format!("Failed to execute command: {}", e)),
    }
}

// Open URL in default browser
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let command = format!("start {}", url);
    
    #[cfg(target_os = "macos")]
    let command = format!("open {}", url);
    
    #[cfg(target_os = "linux")]
    let command = format!("xdg-open {}", url);

    execute_command(command)?;
    Ok(())
}

// Save configuration
#[tauri::command]
fn save_config(app: tauri::AppHandle, config: DeckConfig) -> Result<(), String> {
    let config_path = app.path()
        .app_config_dir()
        .map_err(|e| format!("Failed to get config directory: {}", e))?
        .join("deck_config.json");

    // Ensure parent directory exists
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }

    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    
    std::fs::write(&config_path, json)
        .map_err(|e| format!("Failed to write config: {}", e))?;
    
    Ok(())
}

// Load configuration
#[tauri::command]
fn load_config(app: tauri::AppHandle) -> Result<DeckConfig, String> {
    let config_path = app.path()
        .app_config_dir()
        .map_err(|e| format!("Failed to get config directory: {}", e))?
        .join("deck_config.json");

    if !config_path.exists() {
        // Return default config
        return Ok(DeckConfig {
            buttons: vec![],
        });
    }

    let json = std::fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read config: {}", e))?;
    
    let config: DeckConfig = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse config: {}", e))?;
    
    Ok(config)
}

// List all USB HID devices
#[tauri::command]
fn list_usb_devices() -> Result<Vec<usb_detect::UsbDevice>, String> {
    usb_detect::list_all_devices()
}

// Find USB devices by search term
#[tauri::command]
fn find_usb_devices(search: String) -> Result<Vec<usb_detect::UsbDevice>, String> {
    usb_detect::find_devices(&search)
}

// Fifine deck commands
#[tauri::command]
fn fifine_connect(state: tauri::State<Mutex<fifine::FifineManager>>) -> Result<String, String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.connect()?;
    Ok("Connected to Fifine Amploigame D6".to_string())
}

#[tauri::command]
fn fifine_disconnect(state: tauri::State<Mutex<fifine::FifineManager>>) -> Result<(), String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.disconnect();
    Ok(())
}

#[tauri::command]
fn fifine_is_connected(state: tauri::State<Mutex<fifine::FifineManager>>) -> Result<bool, String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    Ok(manager.is_connected())
}

#[tauri::command]
fn fifine_test_read(state: tauri::State<Mutex<fifine::FifineManager>>, timeout_ms: i32) -> Result<Vec<u8>, String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.test_read(timeout_ms)
}

#[tauri::command]
fn fifine_test_write(state: tauri::State<Mutex<fifine::FifineManager>>, data: Vec<u8>) -> Result<(), String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.test_write(data)
}

#[tauri::command]
fn fifine_send_ack(state: tauri::State<Mutex<fifine::FifineManager>>) -> Result<(), String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.send_ack()
}

#[tauri::command]
fn fifine_monitor(state: tauri::State<Mutex<fifine::FifineManager>>, timeout_ms: i32, max_reads: usize) -> Result<Vec<Vec<u8>>, String> {
    let manager = state.lock().map_err(|_| "Lock error")?;
    manager.monitor_continuous(timeout_ms, max_reads)
}

fn main() {
    // Initialize Fifine manager
    let fifine_manager = Mutex::new(fifine::FifineManager::new());

    tauri::Builder::default()
        .manage(fifine_manager)
        .invoke_handler(tauri::generate_handler![
            execute_command,
            open_url,
            save_config,
            load_config,
            list_usb_devices,
            find_usb_devices,
            fifine_connect,
            fifine_disconnect,
            fifine_is_connected,
            fifine_test_read,
            fifine_test_write,
            fifine_send_ack,
            fifine_monitor
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
