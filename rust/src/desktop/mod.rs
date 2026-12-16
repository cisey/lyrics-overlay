//! Windows overlay preview. UI owns state, background workers own network I/O.
mod instance;
mod monitors;
mod storage;
mod theme;
mod tray;

use eframe::egui::{self, Align, Color32, FontFamily, FontId, RichText, Sense, ViewportCommand};
use lyrics_overlay_core::{
    controller::Controller,
    media::{windows::poll, MediaEvent},
    providers::{Query, ReqwestHttp, SearchEngine, SearchReport},
    settings::{Appearance, Geometry, COLORS, FONTS, THEMES},
    state::{Action, SearchRequest},
};
use std::{
    collections::HashSet,
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use storage::Storage;
use tokio::{runtime::Runtime, sync::watch, task::JoinHandle};

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let _instance = instance::acquire()?;
    let (storage, settings, cache, warning) = Storage::open();
    let geometry = settings.geometry();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Lyrics Overlay — Rust preview")
        .with_inner_size([geometry.width as f32, geometry.height as f32])
        .with_min_inner_size([300.0, 220.0])
        .with_decorations(false)
        .with_always_on_top()
        .with_transparent(true)
        .with_resizable(true);
    if let (Some(x), Some(y)) = (geometry.x, geometry.y) {
        viewport = viewport.with_position([x as f32, y as f32]);
    }
    Ok(eframe::run_native(
        "Lyrics Overlay",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            let runtime = Runtime::new()?;
            let http = Arc::new(ReqwestHttp::new()?);
            let (media_tx, media_rx) = watch::channel(MediaEvent::NoSession);
            let media_worker = runtime.spawn(poll(media_tx));
            let (result_tx, result_rx) = mpsc::channel();
            let fonts = theme::install_fonts(&cc.egui_ctx);
            let appearance = settings.appearance();
            let web_sources = settings.optional_web_sources();
            let controller = Controller {
                settings,
                cache,
                ..Default::default()
            };
            let log = lyrics_overlay_core::diagnostics::Log::new(storage.log_path());
            let tray = tray::Tray::new(&cc.egui_ctx);
            let mut app = Overlay {
                log,
                tray: tray.ok(),
                provider_warning: String::new(),
                show_log: false,
                hidden: false,
                geometry_dirty: false,
                monitors: monitors::MonitorTracker::default(),
                controller,
                storage,
                appearance,
                fonts,
                web_sources,
                warning,
                runtime,
                http,
                media_rx,
                media_worker,
                result_tx,
                result_rx,
                search_worker: None,
                query: String::new(),
                show_settings: false,
                last_inside: Instant::now(),
                started: Instant::now(),
                geometry,
                last_save: Instant::now(),
            };
            app.log.record("Rust preview started");
            if app.tray.is_none() {
                app.log
                    .record("Tray unavailable; minimize remains available");
            }
            app.apply_style(&cc.egui_ctx);
            if let Err(e) = app.storage.save_settings(&app.controller.settings) {
                app.warning = format!("Settings: {e}");
            }
            if let Err(e) = app.storage.save_cache(&app.controller.cache) {
                app.warning = format!("Cache: {e}");
            }
            Ok(Box::new(app))
        }),
    )?)
}

struct Overlay {
    log: lyrics_overlay_core::diagnostics::Log,
    tray: Option<tray::Tray>,
    show_log: bool,
    hidden: bool,
    geometry_dirty: bool,
    monitors: monitors::MonitorTracker,
    controller: Controller,
    storage: Storage,
    appearance: Appearance,
    fonts: HashSet<String>,
    web_sources: bool,
    warning: String,
    provider_warning: String,
    runtime: Runtime,
    http: Arc<ReqwestHttp>,
    media_rx: watch::Receiver<MediaEvent>,
    media_worker: JoinHandle<()>,
    result_tx: mpsc::Sender<(SearchRequest, SearchReport)>,
    result_rx: mpsc::Receiver<(SearchRequest, SearchReport)>,
    search_worker: Option<JoinHandle<()>>,
    query: String,
    show_settings: bool,
    last_inside: Instant,
    started: Instant,
    geometry: Geometry,
    last_save: Instant,
}

impl Overlay {
    fn cancel(&mut self) {
        if let Some(worker) = self.search_worker.take() {
            worker.abort();
        }
    }

    fn dispatch(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::None => {}
            Action::Save(candidate) => {
                if self.controller.remember(&Action::Save(candidate)) {
                    if let Err(e) = self.storage.save_cache(&self.controller.cache) {
                        self.warning = format!("Cache: {e}");
                    }
                }
            }
            Action::Search(request) => {
                self.cancel();
                self.provider_warning.clear();
                self.log.record("Search started");
                let engine = SearchEngine::new(self.http.clone()).with_optional_sources(
                    self.web_sources,
                    std::env::var("MUSIXMATCH_API_KEY").ok(),
                );
                let tx = self.result_tx.clone();
                let ctx = ctx.clone();
                self.search_worker = Some(self.runtime.spawn(async move {
                    let report = engine.search(&Query::from_request(&request)).await;
                    let _ = tx.send((request, report));
                    ctx.request_repaint();
                }));
            }
        }
    }

    fn update_workers(&mut self, ctx: &egui::Context) {
        if self.media_rx.has_changed().unwrap_or(false) {
            let event = self.media_rx.borrow_and_update().clone();
            let old = self.controller.search.generation();
            let was_error = self.controller.media_error.is_some();
            let action = self.controller.observe(event);
            if !was_error && self.controller.media_error.is_some() {
                self.log.record("Windows media unavailable; retrying");
            }
            if old != self.controller.search.generation() {
                self.cancel();
                self.provider_warning.clear();
            }
            self.dispatch(action, ctx);
        }
        while let Ok((request, report)) = self.result_rx.try_recv() {
            self.log.record(&format!(
                "Search finished: {} candidates, {} provider errors",
                report.candidates.len(),
                report.errors.len()
            ));
            if request.generation != self.controller.search.generation() {
                continue;
            }
            if !report.errors.is_empty() {
                self.provider_warning = format!(
                    "Search incomplete: {}",
                    report.errors.keys().cloned().collect::<Vec<_>>().join(", ")
                );
            }
            let failure = report.failure_message(&Query::from_request(&request));
            let action = self
                .controller
                .search
                .complete(&request, &report.candidates, &failure);
            self.dispatch(action, ctx);
        }
    }

    fn apply_style(&self, ctx: &egui::Context) {
        let p = theme::palette(&self.appearance.theme);
        let mut visuals = if p.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        visuals.override_text_color = Some(p.text);
        visuals.panel_fill = p.bg;
        ctx.set_visuals(visuals);
    }

    fn persist(&mut self) {
        self.controller.settings.set_appearance(&self.appearance);
        self.controller.settings.set_geometry(&self.geometry);
        self.controller
            .settings
            .set_optional_web_sources(self.web_sources);
        if let Err(e) =
            lyrics_overlay_core::settings::persist_with_retry_flag(&mut self.geometry_dirty, || {
                self.storage.save_settings(&self.controller.settings)
            })
        {
            self.warning = format!("Settings: {e}");
        }
    }

    fn titlebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let title = self
            .controller
            .media
            .as_ref()
            .map(|s| format!("{} — {}", s.song.title, s.song.artist))
            .unwrap_or_else(|| "Lyrics Overlay".into());
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 94.0).max(32.0);
            let response = ui.add_sized(
                [width, 24.0],
                egui::Label::new(RichText::new(title).strong())
                    .truncate()
                    .sense(Sense::click_and_drag()),
            );
            if response.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if response.secondary_clicked() {
                self.show_settings = !self.show_settings;
            }
            if ui.button("⚙").on_hover_text("Settings").clicked() {
                self.show_settings = !self.show_settings;
            }
            if ui.button("−").on_hover_text("Hide / minimize").clicked() {
                self.hide(ctx);
            }
            if ui.button("×").on_hover_text("Exit").clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    }

    fn controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search song…")
                    .desired_width((ui.available_width() - 118.0).max(55.0)),
            );
            let submit = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Search").clicked() || submit) && !self.query.trim().is_empty() {
                self.cancel();
                let a = self.controller.manual(self.query.clone());
                self.dispatch(a, ctx);
            }
            if ui.button("Auto").clicked() {
                let a = self.controller.auto();
                self.dispatch(a, ctx);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (label, delta) in [
                ("−5s", -5.0),
                ("−0.5s", -0.5),
                ("Reset", 0.0),
                ("+0.5s", 0.5),
                ("+5s", 5.0),
            ] {
                if ui.small_button(label).clicked() {
                    let value = if delta == 0.0 {
                        0.0
                    } else {
                        self.controller.search.offset + delta
                    };
                    self.controller.set_offset(value);
                    self.persist();
                }
            }
            if ui.small_button("Next ▸").clicked() {
                let a = self.controller.search.next_result();
                self.dispatch(a, ctx);
            }
        });
    }

    fn lyrics(&mut self, ui: &mut egui::Ui, now: Instant) {
        let p = theme::palette(&self.appearance.theme);
        let size = ui.available_size().max(egui::vec2(1.0, 1.0));
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if response.hovered() {
            let wheel = ui.input(|i| i.raw_scroll_delta.y);
            if wheel.abs() > 0.0 {
                self.controller.search.browse(
                    if wheel > 0.0 { -1 } else { 1 },
                    self.started.elapsed().as_secs_f64(),
                );
            }
        }
        let painter = ui.painter_at(rect);
        let family = if self.fonts.contains(&self.appearance.font) {
            FontFamily::Name(Arc::from(self.appearance.font.as_str()))
        } else {
            FontFamily::Proportional
        };
        let font = FontId::new(self.appearance.font_size as f32, family);
        if self.controller.search.lines.is_empty() {
            let message = if self.controller.media_error.is_some() {
                "Windows Media API unavailable — retrying"
            } else {
                &self.controller.search.message
            };
            let galley = painter.layout(
                message.to_owned(),
                font,
                p.text,
                (rect.width() - 12.0).max(1.0),
            );
            painter.galley(rect.center() - galley.size() / 2.0, galley, p.text);
            return;
        }
        let active = self.controller.active_line(now);
        let center = active.max(0);
        let row_height = rect.height() / 5.0;
        let mut clicked = None;
        for n in 0..5 {
            let idx = center + n as isize - 2;
            if idx < 0 {
                continue;
            }
            let Some(line) = self.controller.search.lines.get(idx as usize) else {
                continue;
            };
            let row = egui::Rect::from_min_size(
                rect.min + egui::vec2(0.0, n as f32 * row_height),
                egui::vec2(rect.width(), row_height),
            );
            let color = if idx == active {
                theme::accent(&p, &self.appearance.active_color)
            } else if (idx - active).abs() == 1 {
                p.text
            } else {
                p.muted
            };
            let color = theme::alpha(color, self.appearance.opacity);
            let mut fitted = font.clone();
            // Prefer keeping the active lyric readable; shrink wrapped lines to fit when possible.
            let mut galley = painter.layout(
                line.text.clone(),
                fitted.clone(),
                color,
                (row.width() - 12.0).max(1.0),
            );
            while galley.size().y > row.height() - 2.0 && fitted.size > 9.0 {
                fitted.size = (fitted.size - 1.0).max(9.0);
                galley = painter.layout(
                    line.text.clone(),
                    fitted.clone(),
                    color,
                    (row.width() - 12.0).max(1.0),
                );
            }
            let pos = row.center() - galley.size() / 2.0;
            let row_painter = painter.with_clip_rect(row);
            if self.appearance.transparent {
                let edge = if p.light {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                };
                for delta in [
                    egui::vec2(-1.0, 0.0),
                    egui::vec2(1.0, 0.0),
                    egui::vec2(0.0, -1.0),
                    egui::vec2(0.0, 1.0),
                ] {
                    row_painter.galley_with_override_text_color(pos + delta, galley.clone(), edge);
                }
            }
            row_painter.galley(pos, galley, color);
            let response = ui.interact(row, ui.id().with(("lyric", idx)), Sense::click());
            if response.clicked() {
                clicked = Some(idx as usize);
            }
            response.on_hover_text(&line.text);
        }
        if let Some(index) = clicked {
            self.controller.sync_line(index, now);
            self.persist();
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        let old = self.appearance.clone();
        let old_web = self.web_sources;
        let mut open = self.show_settings;
        let mut clear = false;
        egui::Window::new("Appearance & sources")
            .open(&mut open)
            .resizable(false)
            .show(ctx, |ui| {
                egui::ComboBox::from_label("Theme")
                    .selected_text(&self.appearance.theme)
                    .show_ui(ui, |ui| {
                        for t in THEMES {
                            ui.selectable_value(&mut self.appearance.theme, (*t).to_owned(), *t);
                        }
                    });
                egui::ComboBox::from_label("Active line")
                    .selected_text(&self.appearance.active_color)
                    .show_ui(ui, |ui| {
                        for c in COLORS {
                            ui.selectable_value(
                                &mut self.appearance.active_color,
                                (*c).to_owned(),
                                *c,
                            );
                        }
                    });
                egui::ComboBox::from_label("Font")
                    .selected_text(&self.appearance.font)
                    .show_ui(ui, |ui| {
                        for f in FONTS {
                            ui.add_enabled_ui(self.fonts.contains(*f), |ui| {
                                ui.selectable_value(&mut self.appearance.font, (*f).to_owned(), *f);
                            });
                        }
                    });
                egui::ComboBox::from_label("Text size")
                    .selected_text(self.appearance.font_size.to_string())
                    .show_ui(ui, |ui| {
                        for s in [14, 17, 21, 26, 32] {
                            ui.selectable_value(&mut self.appearance.font_size, s, s.to_string());
                        }
                    });
                ui.add(
                    egui::Slider::new(&mut self.appearance.opacity, 30.0..=100.0).text("Opacity %"),
                );
                ui.checkbox(&mut self.appearance.transparent, "Transparent lyrics");
                ui.checkbox(&mut self.appearance.autohide, "Auto-hide controls");
                ui.checkbox(&mut self.appearance.snap, "Snap to screen edges");
                if ui.button("View local diagnostics").clicked() {
                    self.show_log = true;
                }
                ui.checkbox(
                    &mut self.web_sources,
                    "Optional web sources (Megalobiz / Genius)",
                );
                ui.small("Musixmatch is optional via MUSIXMATCH_API_KEY.");
                ui.small(
                    "Search sends song title and artist to enabled third-party lyric services.",
                );
                clear = ui.button("Clear Rust lyrics cache").clicked();
                if !self.storage.writable_settings || !self.storage.writable_cache {
                    ui.small("Protected storage: changes are not saved to the affected file. Back up the original and restart after resolving the problem.");
                }
                if !self.warning.is_empty() {
                    ui.small(&self.warning);
                }
            });
        self.show_settings = open;
        if old != self.appearance || old_web != self.web_sources {
            self.apply_style(ctx);
            self.persist();
        }
        if clear {
            self.controller.cache.clear();
            if let Err(e) = self.storage.save_cache(&self.controller.cache) {
                self.warning = format!("Cache: {e}");
            }
        }
    }

    fn hide(&mut self, ctx: &egui::Context) {
        self.persist();
        if self.tray.is_some() {
            self.hidden = true;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }

    fn tray_events(&mut self, ctx: &egui::Context) {
        let event = self.tray.as_ref().and_then(tray::Tray::next);
        match event {
            Some(tray::Command::Show) => {
                self.hidden = false;
                self.last_inside = Instant::now();
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            Some(tray::Command::Hide) => self.hide(ctx),
            Some(tray::Command::Exit) => ctx.send_viewport_cmd(ViewportCommand::Close),
            None => {}
        }
    }

    fn log_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_log;
        egui::Window::new("Local diagnostics")
            .open(&mut open)
            .default_width(340.0)
            .show(ctx, |ui| {
                ui.small("Local only. Song names, lyrics and API keys are not recorded.");
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for line in self.log.lines() {
                            ui.monospace(line);
                        }
                    });
            });
        self.show_log = open;
    }

    fn record_geometry(&mut self, ctx: &egui::Context) {
        if self.hidden {
            return;
        }
        if let Some(rect) = ctx.input(|i| i.viewport().inner_rect) {
            if rect.width() >= 300.0 && rect.height() >= 220.0 {
                let next = Geometry {
                    x: Some(rect.min.x.round() as i32),
                    y: Some(rect.min.y.round() as i32),
                    width: rect.width().round() as u32,
                    height: rect.height().round() as u32,
                };
                if next != self.geometry {
                    self.geometry = next;
                    self.geometry_dirty = true;
                }
            }
        }
        if self.geometry_dirty
            && self.storage.writable_settings
            && self.last_save.elapsed() >= Duration::from_secs(5)
        {
            self.last_save = Instant::now();
            self.persist();
        }
    }
}

impl eframe::App for Overlay {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tray_events(ctx);
        self.update_workers(ctx);
        if self.hidden {
            ctx.request_repaint_after(Duration::from_millis(500));
            return;
        }
        let now = Instant::now();
        self.controller
            .search
            .tick(self.started.elapsed().as_secs_f64());
        if ctx.input(|i| i.pointer.hover_pos().is_some()) {
            self.last_inside = now;
        }
        let controls = !self.appearance.autohide
            || self.show_settings
            || self.show_log
            || self.last_inside.elapsed() < Duration::from_millis(1200);
        let p = theme::palette(&self.appearance.theme);
        let fill = if self.appearance.transparent {
            Color32::TRANSPARENT
        } else {
            theme::alpha(p.bg, self.appearance.opacity)
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(fill).inner_margin(8))
            .show(ctx, |ui| {
                if controls {
                    self.titlebar(ui, ctx);
                    self.controls(ui, ctx);
                }
                egui::TopBottomPanel::bottom("status")
                    .frame(egui::Frame::new().fill(Color32::TRANSPARENT))
                    .show_inside(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "{:.1}s · {}",
                                self.controller.search.offset, self.controller.search.source
                            ));
                            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                                let grip = ui.add(egui::Label::new("◢").sense(Sense::drag()));
                                if grip.drag_started() {
                                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(
                                        egui::ResizeDirection::SouthEast,
                                    ));
                                }
                            });
                        });
                        if !self.controller.search.note.is_empty() {
                            ui.small(&self.controller.search.note);
                        }
                        if !self.provider_warning.is_empty() {
                            ui.small(&self.provider_warning);
                        }
                        if !self.warning.is_empty() {
                            ui.small(&self.warning);
                        }
                    });
                self.lyrics(ui, now);
            });
        if self.show_settings {
            self.settings_window(ctx);
        }
        if self.show_log {
            self.log_window(ctx);
        }
        self.monitors.update(ctx, self.appearance.snap);
        self.record_geometry(ctx);
        ctx.request_repaint_after(
            if self.controller.media.as_ref().is_some_and(|m| m.playing) {
                Duration::from_millis(100)
            } else {
                Duration::from_millis(500)
            },
        );
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.cancel();
        self.media_worker.abort();
        self.persist();
        self.log.record("Application exited");
    }
}
