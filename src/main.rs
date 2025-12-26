use eframe::egui;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader},
    path::PathBuf,
};

fn main() {
    let checklists = get_checklists();
    let checklist_app = ChecklistApp { checklists };
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "My egui App",
        native_options,
        Box::new(|_cc| Ok(Box::new(checklist_app))),
    )
    .expect("oh shit");
}

#[derive(Default)]
struct ChecklistApp {
    checklists: Vec<Checklist>,
}

impl ChecklistApp {
    fn _new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.

        Self::default()
    }
}

impl eframe::App for ChecklistApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for checklist in &mut self.checklists {
                    ui.collapsing(&checklist.title, |ui| {
                        let mut i = 0;
                        for item in &checklist.items {
                            if is_checklist_heading(&item) {
                                ui.heading(&item[1..]);
                            } else if is_checklist_check(&item) {
                                checklist.checkbox_states.push(false);
                                ui.checkbox(&mut checklist.checkbox_states[i], &item[1..]);
                                i += 1;
                            }
                        }
                    });
                }
            });
        });
    }
}

fn is_checklist_heading(checklist_item: &str) -> bool {
    checklist_item.trim().starts_with("#")
}

fn is_checklist_check(checklist_item: &str) -> bool {
    checklist_item.trim().starts_with("-")
}

#[derive(Debug)]
struct Checklist {
    title: String,
    items: Vec<String>,
    checkbox_states: Vec<bool>,
}

fn get_checklists() -> Vec<Checklist> {
    let mut checklists = Vec::new();

    let entries = fs::read_dir("./checklists").expect("could not read directory");

    for entry in entries.into_iter().filter_map(Result::ok) {
        let path: PathBuf = entry.path();

        if path.is_file() {
            let Some(filename) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some((name, extension)) = filename.rsplit_once('.') else {
                continue;
            };

            if extension != "cl" {
                continue;
            }

            let mut checklist_items: Vec<String> = Vec::new();

            let Ok(file) = File::open(path.clone()) else {
                continue;
            };
            let reader = BufReader::new(file);

            for line in reader.lines() {
                let trimmed_line = match line {
                    Ok(line) => line.trim().to_string(),
                    _err => "".to_string(),
                };
                if trimmed_line.len() > 0 {
                    checklist_items.push(trimmed_line);
                }
            }

            checklists.push(Checklist {
                title: name.to_string(),
                items: checklist_items,
                checkbox_states: Vec::new(),
            });
        }
    }

    checklists
}
