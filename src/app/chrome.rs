use std::time::Instant;

use egui::{Align, Align2, CursorIcon, Frame, Layout, Margin, Panel, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::{Action, App, Page};
use crate::journal::{self, Tone};
use crate::platform::State;
use crate::ui::icons::{self, Icon};
use crate::ui::motion;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets::{self as w, Button, Kind};

pub fn tone_color(p: &Palette, t: Tone) -> egui::Color32 {
    match t {
        Tone::Info => p.text2,
        Tone::Good => p.ok,
        Tone::Warn => p.warn,
        Tone::Bad => p.bad,
    }
}

pub fn state_color(p: &Palette, s: State) -> egui::Color32 {
    match s {
        State::Active => p.ok,
        State::Partial => p.warn,
        State::Unavailable => p.muted,
        State::Failed => p.bad,
    }
}

pub fn mmss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

impl App {
    pub(super) fn layout(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let p = self.palette();
        let banner = Frame::NONE.fill(self.banner_colors().0);
        Panel::top("marking_top").exact_size(22.0).frame(banner).show_separator_line(false).show(ui, |ui| self.banner(ui));
        Panel::bottom("marking_bottom").exact_size(22.0).frame(banner).show_separator_line(false).show(ui, |ui| self.banner(ui));
        Panel::bottom("status")
            .exact_size(30.0)
            .frame(Frame::NONE.fill(p.chrome).inner_margin(Margin::symmetric(16, 0)))
            .show(ui, |ui| self.status_bar(ui));
        Panel::top("header")
            .exact_size(64.0)
            .frame(Frame::NONE.fill(p.chrome).inner_margin(Margin::symmetric(20, 0)))
            .show(ui, |ui| self.header(ui));
        Panel::left("rail")
            .exact_size(232.0)
            .resizable(false)
            .frame(Frame::NONE.fill(p.rail).inner_margin(Margin { left: 12, right: 12, top: 16, bottom: 14 }))
            .show(ui, |ui| self.rail(ui, actions));
        egui::CentralPanel::no_frame()
            .frame(Frame::NONE.fill(p.bg).inner_margin(Margin { left: 28, right: 28, top: 22, bottom: 12 }))
            .show(ui, |ui| {
                let t = motion::progress(motion::since_change(ui.ctx(), ui.scope_id().with("page"), self.page as u64), 0.38);
                ui.multiply_opacity(t);
                ui.add_space((1.0 - t) * 18.0);
                match self.page {
                    Page::Console => self.console(ui, actions),
                    Page::Policy => self.policy_page(ui),
                    Page::Journal => self.journal_page(ui),
                    Page::Integrity => self.integrity_page(ui, actions),
                }
            });
    }

    fn banner(&self, ui: &mut Ui) {
        let rect = ui.max_rect();
        let fg = self.banner_colors().1;
        let job = w::spaced(&self.marking.text, theme::semibold(11.5), fg, 2.4);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    }

    fn header(&mut self, ui: &mut Ui) {
        let p = self.palette();
        let rect = ui.max_rect();
        ui.painter().line_segment([rect.left_bottom() + vec2(-20.0, 0.0), rect.right_bottom() + vec2(20.0, 0.0)], Stroke::new(1.0, p.line));
        ui.horizontal_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            icons::emblem(ui.painter(), r.center(), 20.0, p.accent, if p.dark { p.surface } else { theme::GRAPHITE.bg });
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.add_space(12.0);
                ui.label(w::spaced("DMR KEY GENERATION CONSOLE", theme::semibold(14.0), p.text, 2.2));
                ui.add_space(-5.0);
                w::text(ui, &format!("Cryptographic key management  ·  session {}", self.session), theme::regular(11.5), p.muted);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (label, color) = if !self.policy.require_operator {
                    ("NOT REQUIRED".to_string(), p.muted)
                } else if let Some(u) = self.operator.until.filter(|u| *u > Instant::now()) {
                    (format!("VERIFIED {}", mmss(u.saturating_duration_since(Instant::now()).as_secs())), p.ok)
                } else {
                    ("LOCKED".to_string(), p.warn)
                };
                w::chip(ui, &p, "OPERATOR", &label, color);
                let capture = self.protections.iter().find(|x| x.name == "Screen capture shield").map(|x| x.state);
                let (cl, cc) = match capture {
                    Some(State::Active) => ("SHIELDED", p.ok),
                    Some(State::Partial) => ("PARTIAL", p.warn),
                    Some(State::Unavailable) => ("UNAVAILABLE", p.muted),
                    _ => ("EXPOSED", p.bad),
                };
                w::chip(ui, &p, "SCREEN CAPTURE", cl, cc)
                    .on_hover_text("Window contents are excluded from screenshots, recordings and screen sharing");
                let (ml, mc) = if self.mem.locked { ("LOCKED · SEALED", p.ok) } else { ("SEALED · UNLOCKED", p.warn) };
                w::chip(ui, &p, "KEY MEMORY", ml, mc);
                let ok = self.tests_ok();
                w::chip(ui, &p, "SELF-TEST", if ok { "PASS" } else { "FAIL" }, if ok { p.ok } else { p.bad });
            });
        });
    }

    fn nav(&mut self, ui: &mut Ui, page: Page, icon: Icon, label: &str, count: Option<usize>) -> Rect {
        let p = self.palette();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
        let active = self.page == page;
        let t = ui.ctx().animate_bool_responsive(resp.id.with("h"), resp.hovered() && !active);
        let painter = ui.painter();
        if t > 0.0 {
            painter.rect_filled(rect, theme::RADIUS, p.surface.gamma_multiply(t));
        }
        let c = if active { p.text } else { w::lerp(p.text2, p.text, t) };
        icons::paint(painter, icon, pos2(rect.left() + 22.0, rect.center().y), 16.0, if active { p.accent } else { c });
        painter.text(
            pos2(rect.left() + 42.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            if active { theme::semibold(13.5) } else { theme::medium(13.5) },
            c,
        );
        if let Some(n) = count.filter(|n| *n > 0) {
            let pop = motion::since_change(ui.ctx(), resp.id.with("count"), n as u64);
            let scale = 1.0 + 0.35 * (1.0 - motion::progress(pop, 0.45));
            let g = painter.layout_no_wrap(n.to_string(), theme::mono_medium(11.0), p.on_accent);
            let r =
                Rect::from_center_size(pos2(rect.right() - 12.0 - g.size().x / 2.0, rect.center().y), (g.size() + vec2(10.0, 4.0)) * scale);
            painter.rect_filled(r, 2, p.accent);
            painter.galley(r.center() - g.size() / 2.0, g, p.on_accent);
        }
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.page = page;
        }
        rect
    }

    fn rail(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let p = self.palette();
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            w::caps(ui, "OPERATIONS", 10.0, p.muted);
        });
        ui.add_space(2.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        let highlight = ui.painter().add(egui::Shape::Noop);
        let n = self.keys.len();
        let mut rects = Vec::new();
        rects.push((Page::Console, self.nav(ui, Page::Console, Icon::Key, "Key generation", Some(n))));
        rects.push((Page::Policy, self.nav(ui, Page::Policy, Icon::Sliders, "Security policy", None)));
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            w::caps(ui, "ASSURANCE", 10.0, p.muted);
        });
        ui.add_space(2.0);
        let events = self.journal.entries.len();
        rects.push((Page::Journal, self.nav(ui, Page::Journal, Icon::Journal, "Session journal", Some(events))));
        rects.push((Page::Integrity, self.nav(ui, Page::Integrity, Icon::Shield, "System integrity", None)));
        if let Some((_, r)) = rects.iter().find(|(pg, _)| *pg == self.page) {
            let y = motion::spring(ui.ctx(), ui.scope_id().with("nav-hl"), r.top(), 0.42, 0.8);
            let hl = Rect::from_min_size(pos2(r.left(), y), r.size());
            let bar = Rect::from_min_size(hl.min + vec2(0.0, 9.0), vec2(3.0, 20.0));
            ui.painter().set(
                highlight,
                egui::Shape::Vec(vec![
                    egui::epaint::RectShape::filled(hl, theme::RADIUS, p.raised).into(),
                    egui::epaint::RectShape::filled(bar, 1, p.accent).into(),
                ]),
            );
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let wfull = ui.available_width();
            if Button::new("EMERGENCY WIPE")
                .icon(Icon::Trash)
                .kind(Kind::Danger)
                .caps()
                .width(wfull)
                .height(34.0)
                .show(ui, &p)
                .on_hover_text("Destroy all keys, clear the clipboard and revoke operator access  (Ctrl+Shift+X)")
                .clicked()
            {
                actions.push(Action::EmergencyWipe);
            }
            if self.policy.require_operator {
                let verified = self.operator.until.is_some_and(|u| u > Instant::now());
                let pending = self.operator.pending.is_some();
                let b = if verified {
                    Button::new("Lock operator session").icon(Icon::Lock)
                } else {
                    Button::new(if pending { "Awaiting verification…" } else { "Verify operator" }).icon(Icon::Operator)
                };
                if b.width(wfull).enabled(!pending).show(ui, &p).clicked() {
                    actions.push(if verified { Action::Lock } else { Action::Verify });
                }
            }
            ui.add_space(4.0);
            self.session_block(ui);
        });
    }

    fn session_block(&self, ui: &mut Ui) {
        let p = self.palette();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 112.0), Sense::hover());
        let painter = ui.painter();
        painter.rect(rect, theme::RADIUS, p.surface, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        let g = painter.layout_job(w::spaced("SESSION", theme::semibold(9.5), p.muted, 1.0));
        painter.galley(rect.min + vec2(12.0, 10.0), g, p.muted);
        let up = self.started.elapsed().as_secs();
        let rows = [
            ("ID", self.session.clone()),
            ("UPTIME", format!("{:02}:{:02}:{:02}", up / 3600, up / 60 % 60, up % 60)),
            ("KEYS HELD", format!("{}", self.keys.len())),
            ("STORAGE", "RAM ONLY".to_string()),
        ];
        for (n, (k, v)) in rows.iter().enumerate() {
            let y = rect.top() + 38.0 + n as f32 * 19.0;
            painter.text(pos2(rect.left() + 12.0, y), Align2::LEFT_CENTER, *k, theme::medium(10.5), p.muted);
            painter.text(pos2(rect.right() - 12.0, y), Align2::RIGHT_CENTER, v, theme::mono_medium(11.5), p.text2);
        }
    }

    fn status_bar(&self, ui: &mut Ui) {
        let p = self.palette();
        let rect = ui.max_rect();
        ui.painter().line_segment([rect.left_top() + vec2(-16.0, 0.0), rect.right_top() + vec2(16.0, 0.0)], Stroke::new(1.0, p.line));
        ui.horizontal_centered(|ui| {
            let since = motion::since_change(ui.ctx(), ui.scope_id().with("status"), motion::hash(&self.status.0));
            let t = motion::progress(since, 0.4);
            let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
            let c = tone_color(&p, self.status.1);
            let c = if self.status.1 == Tone::Info { p.accent } else { c };
            let ring = motion::progress(since, 0.7);
            if ring < 1.0 {
                ui.painter().circle_stroke(r.center(), 3.5 + ring * 7.0, Stroke::new(1.5, c.gamma_multiply(1.0 - ring)));
            }
            ui.painter().circle_filled(r.center(), 3.5, c);
            ui.add_space(2.0 + (1.0 - t) * 8.0);
            w::text(ui, &self.status.0, theme::regular(12.0), p.text2.gamma_multiply(t));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                w::text(ui, &journal::utc_now(true), theme::mono(11.5), p.muted);
                let now = Instant::now();
                if let Some(d) = self.destroy_at {
                    let s = d.saturating_duration_since(now).as_secs();
                    ui.label(w::spaced(
                        &format!("AUTO-DESTRUCT {}", mmss(s)),
                        theme::semibold(10.5),
                        if s < 30 { p.warn } else { p.text2 },
                        1.0,
                    ));
                }
                if let Some(d) = self.clip.as_ref().and_then(|c| c.deadline) {
                    let s = d.saturating_duration_since(now).as_secs();
                    ui.label(w::spaced(&format!("CLIPBOARD CLEARS {}", mmss(s)), theme::semibold(10.5), p.warn, 1.0));
                } else if self.clip.is_some() {
                    ui.label(w::spaced("KEY ON CLIPBOARD", theme::semibold(10.5), p.bad, 1.0));
                }
                w::text(ui, "Ctrl+G generate   Esc hide   Ctrl+Shift+X wipe", theme::regular(11.0), p.muted);
            });
        });
    }
}
