use egui::{Align, Align2, Layout, Sense, Stroke, Ui, pos2, vec2};

use super::chrome::{state_color, tone_color};
use super::{Action, App};
use crate::config::{Marking, PRESETS, RevealMode, ThemeChoice};
use crate::platform::{self, State};
use crate::ui::icons::{self, Icon};
use crate::ui::theme;
use crate::ui::widgets::{self as w, Button};

fn page_title(ui: &mut Ui, p: &theme::Palette, title: &str, sub: &str) {
    w::text(ui, title, theme::semibold(24.0), p.text);
    ui.add_space(-6.0);
    w::text(ui, sub, theme::regular(13.0), p.muted);
    ui.add_space(14.0);
}

fn preset_secs(ui: &mut Ui, p: &theme::Palette, value: &mut u64, options: &[(u64, &str)], enabled: bool) {
    let mut i = options.iter().position(|(s, _)| s == value).unwrap_or(0);
    let labels: Vec<&str> = options.iter().map(|(_, l)| *l).collect();
    if w::segmented(ui, p, &mut i, &labels, 58.0, enabled) {
        *value = options[i].0;
    }
}

fn state_label(s: State) -> &'static str {
    match s {
        State::Active => "ACTIVE",
        State::Partial => "PARTIAL",
        State::Unavailable => "N/A",
        State::Failed => "FAILED",
    }
}

impl App {
    pub(super) fn policy_page(&mut self, ui: &mut Ui) {
        let p = self.palette();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            page_title(
                ui,
                &p,
                "Security policy",
                "Controls how key material may be exposed. Policy lives for this session only and is never saved.",
            );
            let gap = 12.0;

            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "EXPOSURE CONTROL", None);
                w::setting_row(
                    ui,
                    &p,
                    "Reveal method",
                    "Hold: a key is visible only while the pointer is held on it. Toggle: each key is revealed until hidden again.",
                    |ui| {
                        let mut i = if self.policy.reveal_mode == RevealMode::Hold { 0 } else { 1 };
                        if w::segmented(ui, &p, &mut i, &["Hold", "Toggle"], 80.0, true) {
                            self.policy.reveal_mode = if i == 0 { RevealMode::Hold } else { RevealMode::Toggle };
                            self.keys.iter_mut().for_each(|k| k.revealed = false);
                        }
                    },
                );
                ui.add_space(gap);
                w::setting_row(
                    ui,
                    &p,
                    "Mask when unattended",
                    "Hide every key as soon as the console loses focus or is minimised.",
                    |ui| {
                        w::toggle(ui, &p, &mut self.policy.hide_on_blur, true);
                    },
                );
            });
            ui.add_space(gap);

            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "CLIPBOARD", None);
                w::setting_row(
                    ui,
                    &p,
                    "Automatic clearing",
                    "Clear a copied key from the clipboard after the delay, provided the clipboard still holds it.",
                    |ui| {
                        let on = self.policy.clipboard_wipe;
                        preset_secs(
                            ui,
                            &p,
                            &mut self.policy.clipboard_wipe_secs,
                            &[(10, "10 s"), (15, "15 s"), (30, "30 s"), (60, "60 s")],
                            on,
                        );
                        ui.add_space(10.0);
                        w::toggle(ui, &p, &mut self.policy.clipboard_wipe, true);
                    },
                );
                ui.add_space(gap);
                w::setting_row(ui, &p, "Isolation", &format!("Copied keys are {}.", crate::clipboard::Clipboard::isolation()), |ui| {
                    w::badge(ui, "ENFORCED", p.ok, false);
                });
            });
            ui.add_space(gap);

            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "RETENTION", None);
                w::setting_row(
                    ui,
                    &p,
                    "Automatic destruction",
                    "Destroy generated keys and overwrite their memory after this period. Applies to the next generation.",
                    |ui| {
                        let on = self.policy.auto_destroy;
                        preset_secs(
                            ui,
                            &p,
                            &mut self.policy.auto_destroy_secs,
                            &[(60, "1 m"), (180, "3 m"), (300, "5 m"), (900, "15 m")],
                            on,
                        );
                        ui.add_space(10.0);
                        w::toggle(ui, &p, &mut self.policy.auto_destroy, true);
                    },
                );
            });
            ui.add_space(gap);

            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "OPERATOR VERIFICATION", None);
                let available = self.operator.available == Some(true);
                let desc = match (self.operator.available, self.operator_forced) {
                    (_, true) => format!("Required by the --require-operator launch option. Uses {}.", platform::OPERATOR_METHOD),
                    (Some(true), _) => {
                        format!("Require {} (face, fingerprint or PIN) before any key is revealed or copied.", platform::OPERATOR_METHOD)
                    }
                    (Some(false), _) => format!("{} is not set up on this computer.", platform::OPERATOR_METHOD),
                    (None, _) => "Checking availability…".into(),
                };
                w::setting_row(ui, &p, "Require operator verification", &desc, |ui| {
                    let before = self.policy.require_operator;
                    w::toggle(ui, &p, &mut self.policy.require_operator, available && !self.operator_forced);
                    if before != self.policy.require_operator {
                        self.operator.until = None;
                        self.keys.iter_mut().for_each(|k| k.revealed = false);
                        let msg = if self.policy.require_operator {
                            "Operator verification now required"
                        } else {
                            "Operator verification no longer required"
                        };
                        self.journal.add(crate::journal::Tone::Warn, msg);
                    }
                });
                ui.add_space(gap);
                w::setting_row(
                    ui,
                    &p,
                    "Authorisation window",
                    "How long one verification authorises reveal and copy before the console locks again.",
                    |ui| {
                        let on = self.policy.require_operator;
                        preset_secs(
                            ui,
                            &p,
                            &mut self.policy.operator_window_secs,
                            &[(30, "30 s"), (120, "2 m"), (300, "5 m"), (900, "15 m")],
                            on,
                        );
                    },
                );
            });
            ui.add_space(gap);

            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "PRESENTATION", None);
                let locked = self.marking_locked;
                w::setting_row(
                    ui,
                    &p,
                    "Classification marking",
                    if locked {
                        "Set by the --marking launch option and locked for this session."
                    } else {
                        "Banner shown above and below the console and in the window title."
                    },
                    |ui| {
                        let mut i = self.marking.preset_index().unwrap_or(usize::MAX);
                        let labels = ["U", "CUI", "C", "S", "TS"];
                        if !locked && i == usize::MAX {
                            i = 0;
                        }
                        let mut j = i.min(PRESETS.len() - 1);
                        if w::segmented(ui, &p, &mut j, &labels, 50.0, !locked) {
                            self.marking = Marking::preset(j);
                            self.journal.add(crate::journal::Tone::Info, format!("Marking set to {}", self.marking.text));
                        }
                    },
                );
                ui.add_space(gap);
                w::setting_row(
                    ui,
                    &p,
                    "Colour scheme",
                    "Follow the operating system, force graphite or paper, or use night: red light on black for dark rooms.",
                    |ui| {
                        let all = [ThemeChoice::System, ThemeChoice::Dark, ThemeChoice::Light, ThemeChoice::Night];
                        let mut i = all.iter().position(|t| *t == self.policy.theme).unwrap_or(0);
                        if w::segmented(ui, &p, &mut i, &["System", "Graphite", "Paper", "Night"], 72.0, true) {
                            self.policy.theme = all[i];
                        }
                    },
                );
            });
            ui.add_space(8.0);
        });
    }

    pub(super) fn journal_page(&mut self, ui: &mut Ui) {
        let p = self.palette();
        page_title(
            ui,
            &p,
            "Session journal",
            "Every security-relevant event of this session, in UTC. Held in memory only; it never contains key material.",
        );
        w::card(ui, &p, |ui| {
            w::card_title(ui, &p, "EVENTS", None);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for e in self.journal.entries.iter().rev() {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                    let painter = ui.painter();
                    let y = rect.center().y;
                    painter.text(pos2(rect.left() + 4.0, y), Align2::LEFT_CENTER, &e.time, theme::mono(12.0), p.muted);
                    painter.circle_filled(pos2(rect.left() + 186.0, y), 3.2, tone_color(&p, e.tone));
                    let g = painter.layout(e.text.clone(), theme::regular(13.0), p.text, rect.width() - 210.0);
                    painter.galley(pos2(rect.left() + 200.0, y - g.size().y / 2.0), g, p.text);
                    painter.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, p.line));
                }
            });
        });
    }

    pub(super) fn integrity_page(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let p = self.palette();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            page_title(
                ui,
                &p,
                "System integrity",
                "Self-test results and the protections this console has applied to itself on this computer.",
            );
            w::card(ui, &p, |ui| {
                ui.horizontal(|ui| {
                    w::card_title(ui, &p, "POWER-ON SELF-TESTS", None);
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if Button::new("Run again").icon(Icon::Refresh).show(ui, &p).clicked() {
                            actions.push(Action::RerunTests);
                        }
                    });
                });
                for t in &self.tests {
                    row(ui, &p, t.name, &t.detail, if t.passed { "PASS" } else { "FAIL" }, if t.passed { p.ok } else { p.bad });
                }
            });
            ui.add_space(12.0);
            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "PLATFORM PROTECTIONS", None);
                for pr in self.protections() {
                    row(ui, &p, pr.name, &pr.detail, state_label(pr.state), state_color(&p, pr.state));
                }
            });
            ui.add_space(12.0);
            w::card(ui, &p, |ui| {
                w::card_title(ui, &p, "BUILD", None);
                let profile = if cfg!(debug_assertions) { "debug (not for operational use)" } else { "release" };
                let items = [
                    ("Version", env!("CARGO_PKG_VERSION").to_string()),
                    ("Target", format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)),
                    ("Operating system", platform::os_name()),
                    ("Profile", profile.to_string()),
                    ("Random source", if cfg!(windows) { "ProcessPrng (BCryptPrimitives)" } else { "getrandom(2)" }.to_string()),
                    ("Key check value", "AES-ECB(K, 0¹²⁸), first 24 bits".to_string()),
                ];
                for (k, v) in items {
                    ui.horizontal(|ui| {
                        ui.set_min_height(26.0);
                        w::fixed(ui, 200.0, false, |ui| w::text(ui, k, theme::medium(12.5), p.muted));
                        w::text(ui, &v, theme::mono(12.5), p.text);
                    });
                }
            });
            ui.add_space(8.0);
        });
    }
}

fn row(ui: &mut Ui, p: &theme::Palette, name: &str, detail: &str, badge: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        let ic = if color == p.ok {
            Icon::Check
        } else if color == p.bad {
            Icon::Cross
        } else {
            Icon::Alert
        };
        icons::paint(ui.painter(), ic, r.center(), 14.0, color);
        w::fixed(ui, 220.0, false, |ui| w::text(ui, name, theme::medium(13.0), p.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            w::fixed(ui, 74.0, true, |ui| w::badge(ui, badge, color, false));
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                w::wrapped(ui, detail, theme::regular(12.5), p.text2);
            });
        });
    });
    w::hrule(ui, p);
}
