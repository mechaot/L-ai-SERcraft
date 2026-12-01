// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! List editor of the preset database, one tab each: layer presets and raster profiles (read-only tables,
//! delete per row), recent raster jobs (read-only, the last 10 job starts).
//!
//! Not part of the C# app (replaces `PSHelper/PSEditorForm.cs`). Delete is immediate and saved.

use eframe::egui::{self, Id};
use egui_extras::{Column, TableBuilder, TableRow};
use lg_services::layer_presets::LayerPreset;
use lg_services::raster_presets::{RasterHistoryEntry, RasterPreset, RasterSettings};

use super::SharedPresetDb;
use crate::forms::image_dock::{direction_text, started_text};
use crate::ui::i18n::{tr, tr_fmt, tr_plain};

/// Tabs of the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    /// Layer presets (SVG).
    Layers,
    /// Raster image profiles.
    Raster,
    /// Raster values of the last job starts.
    History,
}

/// Row height of the tables.
const ROW_H: f32 = 22.0;

/// Preset list editor.
pub struct PresetEditor {
    uid: u64,
    db: SharedPresetDb,
    tab: Tab,
    /// Last delete/save error, shown in red.
    error: Option<String>,
}

impl PresetEditor {
    /// Ctor.
    ///
    /// `db`: preset database. Returns the editor.
    pub fn new(db: SharedPresetDb) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self { uid: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed), db, tab: Tab::Layers, error: None }
    }

    /// Draw the editor; call every frame while open.
    ///
    /// `ctx`: egui context. Returns true on the frame the form closed.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let uid = self.uid;
        let title = tr_plain("Presets.EditorTitle");
        let mut closed = false;
        egui::Modal::new(Id::unique(("preset_editor", uid))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(crate::ui::fonts::bold(&title));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(crate::ui::widgets::ImageButton::new("mdi-close").size(egui::Vec2::splat(16.0))).clicked() {
                        closed = true;
                    }
                });
            });
            ui.separator();
            self.body(ui);
        });
        closed
    }

    /// Form body: tab row, table of the tab, error line, file path.
    ///
    /// `ui`: parent.
    fn body(&mut self, ui: &mut egui::Ui) {
        ui.set_width(760.0f32.min(ui.ctx().content_rect().width() - 80.0));
        ui.horizontal(|ui| {
            for (t, key) in [(Tab::Layers, "Presets.TabLayers"), (Tab::Raster, "Presets.TabRaster"), (Tab::History, "Presets.TabHistory")] {
                if ui.selectable_label(self.tab == t, tr_plain(key)).clicked() {
                    self.tab = t;
                }
            }
        });
        ui.add_space(2.0);
        // snapshot so the lock is not held while drawing
        let file = self.db.lock().unwrap_or_else(|e| e.into_inner()).file().map(|p| p.to_path_buf());
        match self.tab {
            Tab::Layers => {
                let rows = self.db.lock().unwrap_or_else(|e| e.into_inner()).presets().to_vec();
                self.layer_table(ui, &rows);
            }
            Tab::Raster => {
                let rows = self.db.lock().unwrap_or_else(|e| e.into_inner()).raster_presets().to_vec();
                self.raster_table(ui, &rows);
            }
            Tab::History => {
                let rows = self.db.lock().unwrap_or_else(|e| e.into_inner()).raster_history().to_vec();
                self.history_table(ui, &rows);
            }
        }
        if let Some(e) = &self.error {
            ui.colored_label(egui::Color32::from_rgb(200, 40, 40), e);
        }
        if let Some(f) = file {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(tr_fmt("Presets.File", &[&f.display()])).small());
        }
    }

    /// Table height for the current window. Returns the height in px.
    fn table_height(ui: &egui::Ui) -> f32 {
        (ui.ctx().content_rect().height() - 240.0).clamp(160.0, 480.0)
    }

    /// Layer presets with delete per row.
    ///
    /// `ui`: parent. `rows`: presets.
    fn layer_table(&mut self, ui: &mut egui::Ui, rows: &[LayerPreset]) {
        if rows.is_empty() {
            ui.label(egui::RichText::new(tr_plain("Presets.Empty")).italics());
        } else {
            let height = Self::table_height(ui);
            let mut delete: Option<String> = None;
            TableBuilder::new(ui)
                .id_salt(("preset_table", self.uid))
                .striped(true)
                .max_scroll_height(height)
                .min_scrolled_height(height.min(22.0 * rows.len() as f32 + 24.0))
                .column(Column::initial(170.0).resizable(true)) // name
                .column(Column::initial(55.0)) // passes
                .column(Column::initial(105.0)) // speed
                .column(Column::initial(80.0)) // power
                .column(Column::initial(50.0)) // mode
                .column(Column::initial(60.0)) // filter
                .column(Column::initial(130.0)) // fill
                .column(Column::remainder().at_least(24.0)) // delete
                .header(20.0, |mut h| {
                    for k in ["ColName", "ColPasses", "ColSpeed", "ColPower", "ColMode", "ColFilter", "ColFill"] {
                        h.col(|ui| {
                            ui.strong(tr(&format!("Presets.{k}")));
                        });
                    }
                    h.col(|_| {});
                })
                .body(|body| {
                    body.rows(22.0, rows.len(), |mut row| {
                        let p = &rows[row.index()];
                        row.col(|ui| {
                            ui.label(&p.name);
                        });
                        row.col(|ui| {
                            ui.label(p.passes.to_string());
                        });
                        row.col(|ui| {
                            ui.label(p.speed.to_string());
                        });
                        row.col(|ui| {
                            ui.label(format!("{:.1}", p.power_pct));
                        });
                        row.col(|ui| {
                            ui.label(&p.laser_on);
                        });
                        row.col(|ui| {
                            ui.label(&p.filter);
                        });
                        row.col(|ui| {
                            // "x" marks cross hatch
                            let mut t = if p.fill { format!("{:.2} mm · {}°{}", p.fill_distance, p.fill_angle.round(), if p.fill_cross { " · x" } else { "" }) } else { "—".to_owned() };
                            // per shape order tag
                            if p.fill && p.fill_per_shape {
                                t.push_str(&format!(" · {}", tr("Presets.PerShape")));
                            }
                            ui.label(t);
                        });
                        row.col(|ui| {
                            if ui.add(crate::ui::widgets::ImageButton::new("mdi-delete").size(egui::Vec2::splat(16.0))).on_hover_text(tr("Presets.Delete")).clicked() {
                                delete = Some(p.name.clone());
                            }
                        });
                    });
                });
            // delete at once, no confirmation
            if let Some(name) = delete {
                self.error = self.db.lock().unwrap_or_else(|e| e.into_inner()).delete(&name).err();
            }
        }
    }

    /// Raster profiles with delete per row.
    ///
    /// `ui`: parent. `rows`: profiles.
    fn raster_table(&mut self, ui: &mut egui::Ui, rows: &[RasterPreset]) {
        if rows.is_empty() {
            ui.label(egui::RichText::new(tr_plain("Presets.RasterEmpty")).italics());
            return;
        }
        let height = Self::table_height(ui);
        let mut delete: Option<String> = None;
        let mut t = TableBuilder::new(ui)
            .id_salt(("raster_table", self.uid))
            .striped(true)
            .max_scroll_height(height)
            .min_scrolled_height(height.min(ROW_H * rows.len() as f32 + 24.0))
            .column(Column::initial(150.0).resizable(true));
        t = settings_columns(t).column(Column::remainder().at_least(24.0));
        t.header(20.0, |mut h| {
            for k in std::iter::once("ColName").chain(SETTINGS_COLS) {
                h.col(|ui| {
                    ui.strong(tr(&format!("Presets.{k}")));
                });
            }
            h.col(|_| {});
        })
        .body(|body| {
            body.rows(ROW_H, rows.len(), |mut row| {
                let p = &rows[row.index()];
                row.col(|ui| {
                    ui.label(&p.name);
                });
                settings_cells(&mut row, &p.settings);
                row.col(|ui| {
                    if ui.add(crate::ui::widgets::ImageButton::new("mdi-delete").size(egui::Vec2::splat(16.0))).on_hover_text(tr("Presets.DeleteProfile")).clicked() {
                        delete = Some(p.name.clone());
                    }
                });
            });
        });
        // delete at once, no confirmation
        if let Some(name) = delete {
            self.error = self.db.lock().unwrap_or_else(|e| e.into_inner()).delete_raster(&name).err();
        }
    }

    /// Raster values of the last job starts, newest first (read-only).
    ///
    /// `ui`: parent. `rows`: history entries.
    fn history_table(&mut self, ui: &mut egui::Ui, rows: &[RasterHistoryEntry]) {
        ui.label(egui::RichText::new(tr_plain("Presets.HistoryNote")).small());
        if rows.is_empty() {
            ui.label(egui::RichText::new(tr_plain("Presets.HistoryEmpty")).italics());
            return;
        }
        let height = Self::table_height(ui);
        let mut t = TableBuilder::new(ui)
            .id_salt(("history_table", self.uid))
            .striped(true)
            .max_scroll_height(height)
            .min_scrolled_height(height.min(ROW_H * rows.len() as f32 + 24.0))
            .column(Column::initial(115.0)) // started
            .column(Column::initial(130.0).resizable(true)); // file
        t = settings_columns(t);
        t.header(20.0, |mut h| {
            for k in ["ColStarted", "ColFile"].into_iter().chain(SETTINGS_COLS) {
                h.col(|ui| {
                    ui.strong(tr(&format!("Presets.{k}")));
                });
            }
        })
        .body(|body| {
            body.rows(ROW_H, rows.len(), |mut row| {
                let e = &rows[row.index()];
                row.col(|ui| {
                    ui.label(started_text(e.started_unix_secs));
                });
                row.col(|ui| {
                    ui.label(&e.file);
                });
                settings_cells(&mut row, &e.settings);
            });
        });
    }
}

/// Header keys (`Presets.<key>`) of the raster value columns.
const SETTINGS_COLS: [&str; 7] = ["ColRange", "ColGamma", "ColLines", "ColDirection", "ColSpeed", "ColPower", "ColMode"];

/// Add the raster value columns (see [`SETTINGS_COLS`]).
///
/// `t`: table builder. Returns the builder with the columns.
fn settings_columns(t: TableBuilder<'_>) -> TableBuilder<'_> {
    t.column(Column::initial(60.0)) // range
        .column(Column::initial(48.0)) // gamma
        .column(Column::initial(58.0)) // lines per mm
        .column(Column::initial(78.0)) // direction
        .column(Column::initial(70.0)) // speed
        .column(Column::initial(88.0)) // power
        .column(Column::initial(40.0)) // mode
}

/// Cells of the raster value columns.
///
/// `row`: table row. `s`: values.
fn settings_cells(row: &mut TableRow<'_, '_>, s: &RasterSettings) {
    let cells = [
        format!("{}–{}", s.start, s.stop),
        format!("{:.2}", s.gamma),
        lg_dotnet::fmt_double_custom(s.quality, "0.###"),
        direction_text(&s.direction),
        s.speed.to_string(),
        format!("{:.1}–{:.1}", s.min_power_pct, s.max_power_pct),
        s.laser_on.clone(),
    ];
    for c in cells {
        row.col(|ui| {
            ui.label(c);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lg_services::layer_presets::PresetDb;
    use std::sync::{Arc, Mutex};

    /// Draw the editor in a fresh context (a few frames: tables measure first). `ed`: editor. Returns the texts
    /// on screen in the last frame.
    fn frame(ed: &mut PresetEditor) -> Vec<String> {
        let ctx = egui::Context::default();
        let mut texts = Vec::new();
        for _ in 0..3 {
            let ri = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 800.0))), ..Default::default() };
            let mut out = ctx.run_ui(ri, |ui| {
                ed.show(ui.ctx());
            });
            out.textures_delta.clear();
            let mut found = Vec::new();
            for cs in &out.shapes {
                crate::forms::job_test_harness::collect(&cs.shape, &mut found);
            }
            texts = found.into_iter().map(|(t, _)| t).collect();
        }
        texts
    }

    #[test]
    fn tabs_show_profiles_and_history_in_both_schemes() {
        use crate::ui::theme::{Scheme, Theme};
        let _g = crate::forms::form_util::test_guard();
        let before = Theme::current_scheme();
        let mut db = PresetDb::in_memory(vec![LayerPreset::example()]);
        let s = RasterSettings { start: 16, stop: 210, gamma: 1.8, quality: 7.5, direction: "Vertical".into(), speed: 1200, min_power_pct: 5.0, max_power_pct: 62.5, laser_on: "M4".into() };
        db.upsert_raster(RasterPreset { name: "Slate".into(), settings: s.clone() }).unwrap();
        db.record_raster_job(vec![("photo.png".into(), s)], 1_700_000_000).unwrap();
        let mut ed = PresetEditor::new(Arc::new(Mutex::new(db)));
        for sc in Scheme::ALL {
            Theme::set_current(sc);
            ed.tab = Tab::Layers;
            assert!(frame(&mut ed).iter().any(|t| t == lg_services::layer_presets::EXAMPLE_NAME));
            ed.tab = Tab::Raster;
            let t = frame(&mut ed);
            for want in ["Slate", "16–210", "1.80", "7.5", "1200", "5.0–62.5", "M4"] {
                assert!(t.iter().any(|x| x == want), "{want} missing in {t:?}");
            }
            ed.tab = Tab::History;
            let t = frame(&mut ed);
            assert!(t.iter().any(|x| x == "photo.png") && t.iter().any(|x| x == &started_text(1_700_000_000)), "{t:?}");
        }
        Theme::set_current(before);
    }
}
