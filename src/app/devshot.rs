use super::{Action, App, Page};
use crate::config::RevealMode;

pub struct DevShot {
    path: String,
    frame: u32,
}

impl DevShot {
    pub fn from_env() -> Option<Self> {
        std::env::var("DMR_SHOT").ok().map(|path| DevShot { path, frame: 0 })
    }
}

impl App {
    pub(super) fn devshot(&mut self, ctx: &egui::Context) {
        let Some(d) = self.devshot.as_mut() else {
            return;
        };
        d.frame += 1;
        let frame = d.frame;
        let path = d.path.clone();
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        self.focused = true;
        if env("DMR_SHOT_OPERATOR") != "1" {
            self.policy.require_operator = false;
        }
        if frame == 2 {
            self.policy.hide_on_blur = false;
            if let Ok(h) = env("DMR_SHOT_HEIGHT").parse::<f32>() {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1320.0, h)));
            }
            self.page = match env("DMR_SHOT_PAGE").as_str() {
                "policy" => Page::Policy,
                "journal" => Page::Journal,
                "integrity" => Page::Integrity,
                _ => Page::Console,
            };
            match env("DMR_SHOT_ALG").as_str() {
                "128" => self.alg = crate::config::Algorithm::Aes128,
                "arc4" => self.alg = crate::config::Algorithm::Arc4,
                _ => {}
            }
            if env("DMR_SHOT_GENERATE") == "1" {
                self.apply(Action::Generate);
                if env("DMR_SHOT_REVEAL") == "1" {
                    self.policy.reveal_mode = RevealMode::Toggle;
                    self.apply(Action::Reveal(0));
                    self.apply(Action::Copy(1));
                }
            }
        }
        let at = |k: &str, d: u32| env(k).parse::<u32>().unwrap_or(d);
        if frame == at("DMR_SHOT_DESTROY_AT", 0) {
            self.apply(Action::DestroyAll);
        }
        if frame == at("DMR_SHOT_FRAME", 40) {
            ctx.request_screenshot(move |img| {
                let [w, h] = img.size;
                let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                image::save_buffer(&path, &bytes, w as u32, h as u32, image::ExtendedColorType::Rgba8).expect("save screenshot");
                std::process::exit(0);
            });
        }
        ctx.request_repaint();
    }
}
