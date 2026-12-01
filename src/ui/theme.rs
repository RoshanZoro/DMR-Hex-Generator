use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Style, Visuals};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub night: bool,
    pub chrome: Color32,
    pub bg: Color32,
    pub rail: Color32,
    pub surface: Color32,
    pub sunken: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub const GRAPHITE: Palette = Palette {
    dark: true,
    night: false,
    chrome: hex(0x0E0F11),
    bg: hex(0x131417),
    rail: hex(0x0F1012),
    surface: hex(0x191A1E),
    sunken: hex(0x111215),
    raised: hex(0x222328),
    line: hex(0x2A2C31),
    line_strong: hex(0x3A3D44),
    text: hex(0xECE9E2),
    text2: hex(0xB4B1AA),
    muted: hex(0x7C7B77),
    accent: hex(0xC9A14A),
    accent_hi: hex(0xDDB866),
    accent_soft: hex(0x2E2716),
    on_accent: hex(0x15110A),
    ok: hex(0x4DB37E),
    warn: hex(0xE0A43A),
    bad: hex(0xE5564E),
};

pub const PAPER: Palette = Palette {
    dark: false,
    night: false,
    chrome: hex(0xE4E1DA),
    bg: hex(0xEFEDE7),
    rail: hex(0xE8E5DE),
    surface: hex(0xFBFAF7),
    sunken: hex(0xF2F0EB),
    raised: hex(0xFFFFFF),
    line: hex(0xD9D5CB),
    line_strong: hex(0xBFB9AD),
    text: hex(0x17181A),
    text2: hex(0x45443F),
    muted: hex(0x7D7A72),
    accent: hex(0x8A6716),
    accent_hi: hex(0x725410),
    accent_soft: hex(0xF1E7CF),
    on_accent: hex(0xFFFFFF),
    ok: hex(0x1F7A4D),
    warn: hex(0x9C6200),
    bad: hex(0xB3261E),
};

/// Red-light scheme for darkened rooms: black with every element a shade of
/// red, so the operator keeps their night vision. State is told apart by
/// brightness and icon rather than hue.
pub const NIGHT: Palette = Palette {
    dark: true,
    night: true,
    chrome: hex(0x050000),
    bg: hex(0x000000),
    rail: hex(0x030000),
    surface: hex(0x0A0000),
    sunken: hex(0x040000),
    raised: hex(0x170202),
    line: hex(0x2C0404),
    line_strong: hex(0x4E0808),
    text: hex(0xF0261A),
    text2: hex(0xC41E12),
    muted: hex(0x8C160C),
    accent: hex(0xFF2A18),
    accent_hi: hex(0xFF4F3D),
    accent_soft: hex(0x2E0503),
    on_accent: hex(0x000000),
    ok: hex(0xB81C10),
    warn: hex(0xFF5A40),
    bad: hex(0xFF1A0A),
};

pub fn palette(dark: bool, night: bool) -> Palette {
    if night {
        NIGHT
    } else if dark {
        GRAPHITE
    } else {
        PAPER
    }
}

const MEDIUM: &str = "medium";
const SEMIBOLD: &str = "semibold";
const MONO_MEDIUM: &str = "mono-medium";

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    };
    add("plex", include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf"));
    add("plex-medium", include_bytes!("../../assets/fonts/IBMPlexSans-Medium.ttf"));
    add("plex-semibold", include_bytes!("../../assets/fonts/IBMPlexSans-SemiBold.ttf"));
    add("plex-mono", include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf"));
    add("plex-mono-medium", include_bytes!("../../assets/fonts/IBMPlexMono-Medium.ttf"));

    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let family = |first: &str| std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, family("plex"));
    fonts.families.insert(FontFamily::Monospace, family("plex-mono"));
    fonts.families.insert(FontFamily::Name(MEDIUM.into()), family("plex-medium"));
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), family("plex-semibold"));
    fonts.families.insert(FontFamily::Name(MONO_MEDIUM.into()), family("plex-mono-medium"));
    ctx.set_fonts(fonts);
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

pub fn mono_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO_MEDIUM.into()))
}

pub const RADIUS: u8 = 3;

pub fn style(p: &Palette) -> Style {
    let mut s = Style::default();
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.dark_mode = p.dark;
    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg;
    v.window_fill = p.raised;
    v.window_stroke = Stroke::new(1.0, p.line_strong);
    v.window_corner_radius = CornerRadius::same(RADIUS + 1);
    v.menu_corner_radius = CornerRadius::same(RADIUS + 1);
    v.extreme_bg_color = p.sunken;
    v.faint_bg_color = p.surface;
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(if p.dark { 140 } else { 40 }) };
    v.window_shadow = v.popup_shadow;
    let r = CornerRadius::same(RADIUS);
    let w = &mut v.widgets;
    for (state, fill, stroke) in [
        (&mut w.noninteractive, p.surface, p.line),
        (&mut w.inactive, p.raised, p.line_strong),
        (&mut w.hovered, p.raised, p.accent),
        (&mut w.active, p.accent_soft, p.accent),
        (&mut w.open, p.raised, p.line_strong),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, stroke);
        state.fg_stroke = Stroke::new(1.0, p.text);
        state.corner_radius = r;
        state.expansion = 0.0;
    }
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text2);
    s.visuals = v;
    s.spacing.item_spacing = egui::vec2(8.0, 8.0);
    s.spacing.button_padding = egui::vec2(12.0, 6.0);
    s.spacing.interact_size.y = 30.0;
    s.spacing.scroll = egui::style::ScrollStyle::thin();
    s.spacing.scroll.bar_width = 6.0;
    s.interaction.selectable_labels = false;
    s.text_styles.insert(egui::TextStyle::Body, regular(13.5));
    s.text_styles.insert(egui::TextStyle::Button, medium(13.0));
    s.text_styles.insert(egui::TextStyle::Small, regular(11.5));
    s.text_styles.insert(egui::TextStyle::Monospace, mono(13.0));
    s
}
