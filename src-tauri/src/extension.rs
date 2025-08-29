use std::sync::Arc;

use g_rust::{
    extension::{
        extension::{Extension, ExtensionInfo},
        parsers::incoming::UserChange,
    },
    protocol::hmessage::HMessage,
};
use once_cell::sync::OnceCell;
use tauri::AppHandle;
use tauri::Emitter;

pub static EXTENSION: OnceCell<Arc<Extension<ExtendedWardrobe>>> = OnceCell::new();

#[derive(Debug, Default)]
pub struct ExtendedWardrobe {
    app: Option<Arc<AppHandle>>,
    current_look: Option<String>,
}

pub fn init_extension(app: &AppHandle) {
    let mut ext: Extension<ExtendedWardrobe> = Extension::new();
    ext.info = ExtensionInfo {
        name: "Extended Wardrobe".to_string(),
        description: "Extends the Wardrobe to far beyond 10 items".to_string(),
        author: "kyranet".to_string(),
        version: "0.1.0".to_string(),
    };
    ext.globals.app = Some(Arc::new(app.clone()));
    ext.intercept(on_user_change);

    let ext_arc = Arc::new(ext);
    let mut ext_arc_for_thread = ext_arc.clone();
    EXTENSION.set(ext_arc).ok();

    std::thread::spawn(move || {
        Arc::get_mut(&mut ext_arc_for_thread).unwrap().run();
    });
}

fn on_user_change(
    ext: &mut Extension<ExtendedWardrobe>,
    _msg: &mut HMessage,
    change: &mut UserChange,
) {
    // If the user change is not for the current user, omit:
    if change.id.0 != -1 {
        return;
    }

    // If the current look is the same as the new one, omit:
    if ext
        .globals
        .current_look
        .clone()
        .is_some_and(|look| look == change.figure)
    {
        return;
    }

    println!("User change detected: {:?}", change);
    if let Some(ref handle) = ext.globals.app {
        let _ = handle.emit(
            "current-look-update",
            CurrentLookUpdate {
                figure: change.figure.to_string(),
                gender: change.sex.to_string(),
            },
        );
    }
}

#[derive(Clone, serde::Serialize)]
struct CurrentLookUpdate {
    figure: String,
    gender: String,
}
