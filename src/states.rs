use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub(crate) struct Tab {
    pub text: String,
    pub title: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct AppState {
    pub(crate) tabs: Vec<Tab>,
    pub(crate) cur_tab: usize,
    pub(crate) rename_tab: Option<usize>,
    pub(crate) close_tab: Option<usize>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            tabs: vec![Tab::default()],
            cur_tab: 0,
            rename_tab: None,
            close_tab: None,
        }
    }
}
