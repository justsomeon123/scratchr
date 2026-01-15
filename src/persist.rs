use std::{fs, path::PathBuf};

use crate::states::AppState;

fn savepath() -> Option<PathBuf> {
    let p = dirs::data_dir();
    if let Some(mut path) = p {
        path.push("scratchr/state.json");
        Some(path)
    } else {
        None
    }
}

pub(crate) fn save(state: &AppState) {
    let d = serde_json::to_string_pretty(state).unwrap_or("{}".into());
    if let Some(path) = savepath() {
        if let Err(e) = fs::write(path, d) {
            eprintln!("Couldn't save, {:?}", e)
        }
    } else {
        eprint!("No file to write to.")
    }
}

pub(crate) fn load() -> AppState {
    if let Some(path) = savepath() {
        serde_json::from_str(&fs::read_to_string(path).unwrap_or("{}".into()))
            .unwrap_or(AppState::default())
    } else {
        AppState::default()
    }
}
