use egui::text::LayoutJob;
use egui::{Align2, Color32, CursorIcon, FontId, Rect, Response, Sense, Stroke, StrokeKind, TextFormat, Ui, pos2, vec2};

use super::icons::{self, Icon};
use super::motion;
use super::theme::{self, Palette, RADIUS};

pub fn spaced(text: &str, font: FontId, color: Color32, spacing: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(text, 0.0, TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() });
    job
}

pub fn caps(ui: &mut Ui, text: &str, size: f32, color: Color32) -> Response {
    ui.label(spaced(text, theme::semibold(size), color, size * 0.11))
}

pub fn text(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    ui.label(egui::RichText::new(text).font(font).color(color))
}

pub fn wrapped(ui: &mut Ui, s: &str, font: FontId, color: Color32) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(s).font(font).color(color)).wrap())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub struct Button<'a> {
    pub label: &'a str,
    pub icon: Option<Icon>,
    pub kind: Kind,
    pub height: f32,
    pub min_width: f32,
    pub enabled: bool,
    pub caps: bool,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Button { label, icon: None, kind: Kind::Secondary, height: 30.0, min_width: 0.0, enabled: true, caps: false }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.min_width = w;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn caps(mut self) -> Self {
        self.caps = true;
        self
    }

    pub fn show(self, ui: &mut Ui, p: &Palette) -> Response {
        let size = if self.height >= 40.0 { 13.5 } else { 12.5 };
        let (fg, fill, stroke, hover_fill) = match self.kind {
            Kind::Primary => (p.on_accent, p.accent, p.accent, p.accent_hi),
            Kind::Secondary => (p.text, p.raised, p.line_strong, p.raised),
            Kind::Ghost => (p.text2, Color32::TRANSPARENT, Color32::TRANSPARENT, p.raised),
            Kind::Danger => (p.bad, Color32::TRANSPARENT, p.bad.gamma_multiply(0.6), p.bad.gamma_multiply(0.12)),
        };
        let job =
            if self.caps { spaced(self.label, theme::semibold(size), fg, 1.2) } else { spaced(self.label, theme::medium(size), fg, 0.0) };
        let galley = ui.painter().layout_job(job);
        let icon_w = if self.icon.is_some() { 16.0 + if self.label.is_empty() { 0.0 } else { 8.0 } } else { 0.0 };
        let pad = if self.label.is_empty() { (self.height - 16.0) / 2.0 } else { 14.0 };
        let w = (galley.size().x + icon_w + pad * 2.0).max(self.min_width);
        let sense = if self.enabled { Sense::click() } else { Sense::hover() };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, self.height), sense);
        if ui.is_rect_visible(rect) {
            let t = ui.ctx().animate_bool_responsive(resp.id.with("hover"), resp.hovered() && self.enabled);
            let pressed = resp.is_pointer_button_down_on() && self.enabled;
            let press = motion::spring(ui.ctx(), resp.id.with("press"), pressed as u8 as f32, 0.28, 0.62);
            let rect = rect.shrink2(rect.size() * 0.025 * press);
            let mut fill = lerp(fill, hover_fill, t);
            let mut stroke_c = if self.kind == Kind::Secondary { lerp(stroke, p.text2, t * 0.6) } else { stroke };
            fill = lerp(fill, fill.gamma_multiply(0.82), press);
            let alpha = if self.enabled { 1.0 } else { 0.38 };
            fill = fill.gamma_multiply(alpha);
            stroke_c = stroke_c.gamma_multiply(alpha);
            let painter = ui.painter();
            painter.rect(rect, RADIUS, fill, Stroke::new(1.0, stroke_c), StrokeKind::Inside);
            if self.kind == Kind::Primary && self.enabled {
                let hl = Rect::from_min_max(rect.min + vec2(1.0, 1.0), pos2(rect.max.x - 1.0, rect.min.y + 2.0));
                painter.rect_filled(hl, 0, p.accent_hi.gamma_multiply(0.45));
            }
            let content_w = galley.size().x + icon_w;
            let mut x = rect.center().x - content_w / 2.0;
            let fg = fg.gamma_multiply(alpha);
            if let Some(icon) = self.icon {
                icons::paint(painter, icon, pos2(x + 8.0, rect.center().y), 15.0, fg);
                x += icon_w;
            }
            painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, fg);
        }
        if self.enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
    }
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tip: &str, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), if enabled { Sense::click() } else { Sense::hover() });
    let t = ui.ctx().animate_bool_responsive(resp.id.with("hover"), resp.hovered() && enabled);
    let press = motion::spring(ui.ctx(), resp.id.with("press"), (resp.is_pointer_button_down_on() && enabled) as u8 as f32, 0.25, 0.6);
    let rect = rect.shrink(2.5 * press);
    let painter = ui.painter();
    painter.rect(
        rect,
        RADIUS,
        lerp(Color32::TRANSPARENT, p.raised, t),
        Stroke::new(1.0, lerp(p.line, p.line_strong, t)),
        StrokeKind::Inside,
    );
    let c = if enabled { lerp(p.text2, p.accent, t) } else { p.muted.gamma_multiply(0.5) };
    icons::paint(painter, icon, rect.center(), 15.0, c);
    let resp = resp.on_hover_text(tip);
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool, enabled: bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(38.0, 20.0), if enabled { Sense::click() } else { Sense::hover() });
    if resp.clicked() && enabled {
        *on = !*on;
        resp.mark_changed();
    }
    let s = motion::spring(ui.ctx(), resp.id.with("knob"), *on as u8 as f32, 0.38, 0.68);
    let held = motion::spring(ui.ctx(), resp.id.with("held"), (resp.is_pointer_button_down_on() && enabled) as u8 as f32, 0.25, 0.8);
    let t = s.clamp(0.0, 1.0);
    let a = if enabled { 1.0 } else { 0.4 };
    let track = lerp(p.sunken, p.accent, t).gamma_multiply(a);
    let painter = ui.painter();
    painter.rect(rect, 10, track, Stroke::new(1.0, lerp(p.line_strong, p.accent, t).gamma_multiply(a)), StrokeKind::Inside);
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, s);
    let stretch = 5.0 * held;
    let knob =
        Rect::from_center_size(pos2(x + if *on { -stretch / 2.0 } else { stretch / 2.0 }, rect.center().y), vec2(13.0 + stretch, 13.0));
    painter.rect_filled(knob, 7, lerp(p.text2, p.on_accent, t).gamma_multiply(a));
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// Equal-width segmented control. Returns true when the selection changed.
pub fn segmented(ui: &mut Ui, p: &Palette, selected: &mut usize, items: &[&str], cell_w: f32, enabled: bool) -> bool {
    let h = 32.0;
    let (rect, _) = ui.allocate_exact_size(vec2(cell_w * items.len() as f32, h), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect(rect, RADIUS, p.sunken, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let mut changed = false;
    let id = ui.scope_id().with(("seg", items.first().copied()));
    let pos = motion::spring(ui.ctx(), id, *selected as f32, 0.42, 0.78);
    let sel = Rect::from_min_size(pos2(rect.left() + pos * cell_w, rect.top()), vec2(cell_w, h)).shrink(3.0);
    painter.rect(sel, RADIUS - 1, p.raised, Stroke::new(1.0, p.line_strong), StrokeKind::Inside);
    painter.line_segment(
        [pos2(sel.left() + 8.0, sel.bottom() - 1.0), pos2(sel.right() - 8.0, sel.bottom() - 1.0)],
        Stroke::new(2.0, p.accent),
    );
    for (i, label) in items.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(rect.left() + i as f32 * cell_w, rect.top()), vec2(cell_w, h));
        let r = ui.interact(cell, id.with(i), if enabled { Sense::click() } else { Sense::hover() });
        if r.clicked() && *selected != i {
            *selected = i;
            changed = true;
        }
        let active = *selected == i;
        let color = if !enabled {
            p.muted
        } else if active {
            p.text
        } else if r.hovered() {
            p.text2
        } else {
            p.muted
        };
        painter.text(cell.center(), Align2::CENTER_CENTER, *label, if active { theme::semibold(12.5) } else { theme::medium(12.5) }, color);
        if enabled && !active {
            r.on_hover_cursor(CursorIcon::PointingHand);
        }
    }
    changed
}

pub fn stepper(ui: &mut Ui, p: &Palette, value: &mut usize, min: usize, max: usize, width: f32) -> bool {
    let h = 32.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect(rect, RADIUS, p.sunken, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let left = Rect::from_min_size(rect.min, vec2(h, h));
    let right = Rect::from_min_size(pos2(rect.right() - h, rect.top()), vec2(h, h));
    let mid = Rect::from_min_max(pos2(left.right(), rect.top()), pos2(right.left(), rect.bottom()));
    let id = ui.scope_id().with(("stepper", rect.min.x as i32, rect.min.y as i32));
    let mut changed = false;
    let step = |delta: i64, v: &mut usize| {
        let n = (*v as i64 + delta).clamp(min as i64, max as i64) as usize;
        let c = n != *v;
        *v = n;
        c
    };
    for (r, icon, delta) in [(left, Icon::Minus, -1i64), (right, Icon::Plus, 1)] {
        let resp = ui.interact(r, id.with(delta), Sense::click());
        let can = if delta < 0 { *value > min } else { *value < max };
        if resp.hovered() && can {
            painter.rect_filled(r.shrink(3.0), RADIUS - 1, p.raised);
        }
        let fast = ui.input(|i| i.modifiers.shift);
        if resp.clicked() && can {
            changed |= step(if fast { delta * 10 } else { delta }, value);
        }
        icons::paint(&painter, icon, r.center(), 13.0, if can { p.text2 } else { p.muted.gamma_multiply(0.5) });
        if can {
            resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Shift-click for steps of 10");
        }
    }
    painter.line_segment([pos2(left.right(), rect.top() + 7.0), pos2(left.right(), rect.bottom() - 7.0)], Stroke::new(1.0, p.line));
    painter.line_segment([pos2(right.left(), rect.top() + 7.0), pos2(right.left(), rect.bottom() - 7.0)], Stroke::new(1.0, p.line));
    painter.text(mid.center(), Align2::CENTER_CENTER, format!("{value}"), theme::mono_medium(14.0), p.text);
    changed
}

pub fn badge(ui: &mut Ui, text: &str, color: Color32, filled: bool) -> Response {
    let font = theme::semibold(10.5);
    let galley = ui.painter().layout_job(spaced(text, font, if filled { Color32::WHITE } else { color }, 0.9));
    let size = vec2(galley.size().x + 14.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    if filled {
        painter.rect_filled(rect, 2, color);
    } else {
        painter.rect(rect, 2, color.gamma_multiply(0.12), Stroke::new(1.0, color.gamma_multiply(0.55)), StrokeKind::Inside);
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// Status chip for the header: coloured LED, label, value.
pub fn chip(ui: &mut Ui, p: &Palette, label: &str, value: &str, color: Color32) -> Response {
    let lj = ui.painter().layout_job(spaced(label, theme::semibold(9.5), p.muted, 1.0));
    let vj = ui.painter().layout_job(spaced(value, theme::semibold(11.5), p.text, 0.5));
    let w = lj.size().x.max(vj.size().x) + 30.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, RADIUS, p.surface, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let led = pos2(rect.left() + 11.0, rect.center().y);
    let since = motion::since_change(ui.ctx(), resp.id.with("led"), motion::hash(color.to_array()));
    let ring = motion::progress(since, 0.9);
    if ring < 1.0 {
        painter.circle_stroke(led, 3.2 + ring * 10.0, Stroke::new(1.5, color.gamma_multiply(1.0 - ring)));
    }
    painter.circle_filled(led, 6.0, color.gamma_multiply(0.18));
    painter.circle_filled(led, 3.2, color);
    painter.galley(pos2(rect.left() + 21.0, rect.top() + 6.0), lj, p.muted);
    painter.galley(pos2(rect.left() + 21.0, rect.top() + 19.0), vj, p.text);
    resp
}

pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(RADIUS + 1)
        .inner_margin(egui::Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn card_title(ui: &mut Ui, p: &Palette, title: &str, sub: Option<&str>) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(3.0, 14.0), Sense::hover());
        ui.painter().rect_filled(r, 0, p.accent);
        ui.add_space(4.0);
        caps(ui, title, 11.5, p.text);
    });
    if let Some(sub) = sub {
        ui.add_space(-2.0);
        wrapped(ui, sub, theme::regular(12.5), p.muted);
    }
    ui.add_space(10.0);
}

pub fn fixed<R>(ui: &mut Ui, width: f32, right: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let layout = if right { egui::Layout::right_to_left(egui::Align::Center) } else { egui::Layout::left_to_right(egui::Align::Center) };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    add(&mut child)
}

pub fn hrule(ui: &mut Ui, p: &Palette) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0, p.line);
}

/// A settings row: title and description on the left, control on the right.
pub fn setting_row(ui: &mut Ui, p: &Palette, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let ctrl_w = 260.0;
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - ctrl_w - 16.0).max(200.0));
            text(ui, title, theme::medium(13.5), p.text);
            ui.add_space(-4.0);
            wrapped(ui, desc, theme::regular(12.0), p.muted);
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
}

pub fn progress(ui: &mut Ui, p: &Palette, frac: f32, color: Color32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 4.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 2, p.sunken);
    let mut f = rect;
    f.set_width(rect.width() * frac.clamp(0.0, 1.0));
    painter.rect_filled(f, 2, color);
}
