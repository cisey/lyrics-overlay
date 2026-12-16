//! Original nine palette choices and eight lyric highlight choices.
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily};
use std::{collections::HashSet, env, fs, path::PathBuf, sync::Arc};

pub struct Palette {
    pub bg: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub light: bool,
}
fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn palette(theme: &str) -> Palette {
    let (bg, text, muted, accent, light) = match theme {
        "amoled" => (0x000000, 0xd6d6d6, 0x6e6e6e, 0x00e5a8, false),
        "midnight" => (0x12101f, 0xd8d4f2, 0x7d77a8, 0xb388ff, false),
        "blue" => (0x0a1929, 0xb0c4de, 0x607d8b, 0x4fc3f7, false),
        "forest" => (0x0f1a14, 0xd3e6d9, 0x6f8f7c, 0x7be08a, false),
        "sunset" => (0x1f1216, 0xf1d9d0, 0x9a7378, 0xff9a62, false),
        "neon" => (0x0b0b12, 0xc8f7ff, 0x4a5a7a, 0xff2bd6, false),
        "light" => (0xf0f0f0, 0x202020, 0x808080, 0xc0392b, true),
        "paper" => (0xf4ecd8, 0x3b3226, 0xa39a86, 0xb5502b, true),
        _ => (0x14141c, 0xcfcfe0, 0x7a7a90, 0xffd54a, false),
    };
    Palette {
        bg: rgb(bg),
        text: rgb(text),
        muted: rgb(muted),
        accent: rgb(accent),
        light,
    }
}

pub fn accent(p: &Palette, name: &str) -> Color32 {
    let n = match (name, p.light) {
        ("yellow", false) => 0xffd54a,
        ("yellow", true) => 0xa67c00,
        ("orange", false) => 0xff9f43,
        ("orange", true) => 0xc85a00,
        ("green", false) => 0x4cd137,
        ("green", true) => 0x1e8449,
        ("blue", false) => 0x4fc3f7,
        ("blue", true) => 0x0b6fa4,
        ("pink", false) => 0xff6b9d,
        ("pink", true) => 0xc2185b,
        ("white", false) => 0xffffff,
        ("white", true) => 0x000000,
        ("red", false) => 0xe74c3c,
        ("red", true) => 0xb71c1c,
        _ => return p.accent,
    };
    rgb(n)
}

pub fn alpha(c: Color32, opacity: f64) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        (255.0 * (opacity / 100.0).clamp(0.0, 1.0)).round() as u8,
    )
}

/// Load installed Windows fonts, not redistribute them. Preserve bundled fallback glyphs.
pub fn install_fonts(ctx: &egui::Context) -> HashSet<String> {
    let mut defs = FontDefinitions::default();
    let mut available = HashSet::new();
    if let Some(root) = env::var_os("WINDIR") {
        let dir = PathBuf::from(root).join("Fonts");
        for (name, file) in [
            ("Segoe UI", "segoeui.ttf"),
            ("Calibri", "calibri.ttf"),
            ("Georgia", "georgia.ttf"),
            ("Verdana", "verdana.ttf"),
            ("Trebuchet MS", "trebuc.ttf"),
            ("Consolas", "consola.ttf"),
        ] {
            if let Ok(bytes) = fs::read(dir.join(file)) {
                defs.font_data
                    .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
                let mut fallbacks = defs
                    .families
                    .get(&FontFamily::Proportional)
                    .cloned()
                    .unwrap_or_default();
                fallbacks.insert(0, name.into());
                defs.families
                    .insert(FontFamily::Name(Arc::from(name)), fallbacks);
                available.insert(name.to_owned());
            }
        }
    }
    ctx.set_fonts(defs);
    available
}
