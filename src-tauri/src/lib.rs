use extension::EXTENSION;
use g_rust::extension::parsers::outgoing::UpdateFigureData;

mod extension;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn set_current_look(figure: &str, gender: &str) -> () {
    println!("Setting current look: {} ({})", figure, gender);
    if let Some(ext_arc) = EXTENSION.get() {
        println!("Found extension");
        println!("Locked extension");
        let result = ext_arc.send(UpdateFigureData {
            figure_string: figure.to_string(),
            gender: gender.to_string(),
        });
        println!("Result: {:?}", result);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, set_current_look])
        .setup(|app| {
            extension::init_extension(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
