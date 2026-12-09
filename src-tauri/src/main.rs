// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;

use database::Database;
use std::sync::Mutex;
use tauri::{State, Manager};

type DbState<'a> = State<'a, Mutex<Database>>;

// Collections commands
#[tauri::command]
fn get_collections(db: DbState) -> Result<Vec<database::Collection>, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.get_all_collections().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_collection(db: DbState, id: i64) -> Result<Option<database::Collection>, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.get_collection(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_collection(
    db: DbState,
    name: String,
    description: Option<String>,
) -> Result<database::Collection, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.create_collection(name, description).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_collection(
    db: DbState,
    id: i64,
    name: String,
    description: Option<String>,
) -> Result<database::Collection, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.update_collection(id, name, description).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_collection(db: DbState, id: i64) -> Result<bool, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.delete_collection(id).map_err(|e| e.to_string())
}

// Diagrams commands
#[tauri::command]
fn get_diagrams_by_collection(db: DbState, collection_id: i64) -> Result<Vec<database::Diagram>, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.get_diagrams_by_collection(collection_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_diagram(db: DbState, id: i64) -> Result<Option<database::Diagram>, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.get_diagram(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_diagram(
    db: DbState,
    collection_id: i64,
    name: String,
    content: String,
) -> Result<database::Diagram, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.create_diagram(collection_id, name, content).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_diagram(
    db: DbState,
    id: i64,
    name: String,
    content: String,
) -> Result<database::Diagram, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.update_diagram(id, name, content).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_diagram(db: DbState, id: i64) -> Result<bool, String> {
    let db = db.lock().map_err(|e| e.to_string())?;
    db.delete_diagram(id).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Get app data directory
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to get app data directory: {}", e))?;
            
            // Initialize database
            let database = Database::new(app_data_dir)
                .map_err(|e| format!("Failed to initialize database: {}", e))?;
            
            app.manage(Mutex::new(database));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_collections,
            get_collection,
            create_collection,
            update_collection,
            delete_collection,
            get_diagrams_by_collection,
            get_diagram,
            create_diagram,
            update_diagram,
            delete_diagram,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

