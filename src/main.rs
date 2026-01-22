mod persist;
mod states;
use eframe::{
    Error, NativeOptions,
    egui::{self, IconData, ViewportBuilder},
};
use states::AppState;
use std::sync::Arc;

fn load_icon() -> Option<Arc<IconData>> {
    let data = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"));
    Some(Arc::new(data.expect("Failed to load icon!")))
}

fn main() -> Result<(), Error> {
    let options = NativeOptions {
        viewport: ViewportBuilder {
            icon: load_icon(),
            ..Default::default()
        },
        ..Default::default()
    };
    eframe::run_native(
        "ScratchR",
        options,
        Box::new(|cc| Ok(Box::new(ScratchR::new(cc)))),
    )
}

struct ScratchR {
    state: AppState,
}

impl ScratchR {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            state: persist::load(),
        }
    }
}

impl eframe::App for ScratchR {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.state.tabs.is_empty() {
            self.state.tabs.push(states::Tab {
                title: "Tab 1".into(),
                text: "".into(),
            });
            self.state.cur_tab = 0;
        }

        let ctrl = ctx.input(|i| i.modifiers.ctrl);

        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::T)) {
            let mut tab = states::Tab::default();
            tab.title = format!("Tab {}", self.state.tabs.len() + 1);
            self.state.tabs.push(tab);
            self.state.cur_tab = self.state.tabs.len() - 1;
        }

        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::W)) {
            self.state.close_tab = Some(self.state.cur_tab);
        }

        if ctrl && ctx.input(|i| i.key_pressed(egui::Key::Tab)) && !self.state.tabs.is_empty() {
            if ctx.input(|i| i.modifiers.shift) {
                if self.state.cur_tab == 0 {
                    self.state.cur_tab = self.state.tabs.len().saturating_sub(1);
                } else {
                    self.state.cur_tab -= 1;
                }
            } else {
                self.state.cur_tab = (self.state.cur_tab + 1) % self.state.tabs.len();
            }
        }

        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.set_opacity(0.5);
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, tab) in self.state.tabs.iter().enumerate() {
                        let label = &tab.title;
                        let response = ui.selectable_label(self.state.cur_tab == i, label);
                        if response.clicked() {
                            self.state.cur_tab = i;
                        }

                        if response.clicked_by(egui::PointerButton::Middle) {
                            self.state.close_tab = Some(i);
                        }

                        response.context_menu(|ui| {
                            if ui.button("Rename").clicked() {
                                self.state.rename_tab = Some(i);
                            }

                            if ui.button("Close").clicked() {
                                self.state.close_tab = Some(i);
                            }
                        });
                    }

                    if ui.button("+").clicked() {
                        let mut tab = states::Tab::default();
                        tab.title = format!("Tab {}", self.state.tabs.len() + 1);
                        self.state.tabs.push(tab);
                        self.state.cur_tab = self.state.tabs.len() - 1;
                    }
                })
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.text_edit_multiline(&mut self.state.tabs[self.state.cur_tab].text);
                    })
                },
            );
        });

        //do last so things dont go boom
        if let Some(i) = self.state.close_tab {
            self.state.tabs.remove(i);
            if self.state.cur_tab >= self.state.tabs.len() {
                self.state.cur_tab = self.state.tabs.len().saturating_sub(1);
            }
            self.state.close_tab = None;
        }

        if let Some(i) = self.state.rename_tab {
            egui::Window::new("Rename Tab")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let edit = ui.text_edit_singleline(&mut self.state.tabs[i].title);
                    if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.state.rename_tab = None;
                    }
                });
        }
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        persist::save(&self.state);
    }
}
