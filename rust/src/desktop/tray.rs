//! System tray menu, owned by the GUI thread.
use eframe::egui;
use std::sync::mpsc;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

#[derive(Clone, Copy)]
pub enum Command {
    Show,
    Hide,
    Exit,
}

pub struct Tray {
    _icon: TrayIcon,
    events: mpsc::Receiver<Command>,
}

impl Tray {
    pub fn new(ctx: &egui::Context) -> Result<Self, Box<dyn std::error::Error>> {
        let menu = Menu::new();
        let show = MenuItem::new("Show", true, None);
        let hide = MenuItem::new("Hide", true, None);
        let exit = MenuItem::new("Exit", true, None);
        menu.append_items(&[&show, &hide, &exit])?;
        let (show_id, hide_id, exit_id) = (show.id().clone(), hide.id().clone(), exit.id().clone());
        // Draw a small original icon: dark background, three lyric lines.
        let mut rgba = Vec::with_capacity(32 * 32 * 4);
        for y in 0..32 {
            for x in 0..32 {
                let line = (5..27).contains(&x)
                    && ((7..10).contains(&y) || (15..18).contains(&y) || (23..26).contains(&y));
                rgba.extend_from_slice(if line {
                    &[255, 213, 74, 255]
                } else {
                    &[20, 20, 28, 255]
                });
            }
        }
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Lyrics Overlay (Rust)")
            .with_icon(Icon::from_rgba(rgba, 32, 32)?)
            .build()?;
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let command = if event.id == show_id {
                Command::Show
            } else if event.id == hide_id {
                Command::Hide
            } else if event.id == exit_id {
                Command::Exit
            } else {
                return;
            };
            let _ = tx.send(command);
            ctx.request_repaint();
        }));
        Ok(Self {
            _icon: icon,
            events: rx,
        })
    }

    pub fn next(&self) -> Option<Command> {
        self.events.try_recv().ok()
    }
}
