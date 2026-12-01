use egui::Color32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Algorithm {
    Aes256,
    Aes128,
    Arc4,
}

impl Algorithm {
    pub const ALL: [Algorithm; 3] = [Algorithm::Aes256, Algorithm::Aes128, Algorithm::Arc4];

    pub fn bytes(self) -> usize {
        match self {
            Algorithm::Aes256 => 32,
            Algorithm::Aes128 => 16,
            Algorithm::Arc4 => 5,
        }
    }

    pub fn hex_len(self) -> usize {
        self.bytes() * 2
    }

    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Aes256 => "AES-256",
            Algorithm::Aes128 => "AES-128",
            Algorithm::Arc4 => "ARC4-40",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Algorithm::Aes256 => "256-bit · 64 hex",
            Algorithm::Aes128 => "128-bit · 32 hex",
            Algorithm::Arc4 => "40-bit · 10 hex · legacy",
        }
    }

    pub fn is_legacy(self) -> bool {
        self == Algorithm::Arc4
    }
}

pub const MAX_KEYS: usize = 100;
pub const MAX_KEY_ID: usize = 255;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RevealMode {
    Hold,
    Toggle,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Dark,
    Light,
    Night,
}

#[derive(Clone)]
pub struct Policy {
    pub reveal_mode: RevealMode,
    pub hide_on_blur: bool,
    pub clipboard_wipe: bool,
    pub clipboard_wipe_secs: u64,
    pub auto_destroy: bool,
    pub auto_destroy_secs: u64,
    pub require_operator: bool,
    pub operator_window_secs: u64,
    pub theme: ThemeChoice,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            reveal_mode: RevealMode::Hold,
            hide_on_blur: true,
            clipboard_wipe: true,
            clipboard_wipe_secs: 15,
            auto_destroy: true,
            auto_destroy_secs: 180,
            require_operator: false,
            operator_window_secs: 120,
            theme: ThemeChoice::System,
        }
    }
}

#[derive(Clone)]
pub struct Marking {
    pub text: String,
    pub bg: Color32,
    pub fg: Color32,
}

const fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

// Banner colours follow the common US CAPCO convention.
pub const PRESETS: [(&str, Color32, Color32); 5] = [
    ("UNCLASSIFIED", rgb(0x007A33), rgb(0xFFFFFF)),
    ("CUI", rgb(0x502B85), rgb(0xFFFFFF)),
    ("CONFIDENTIAL", rgb(0x0033A0), rgb(0xFFFFFF)),
    ("SECRET", rgb(0xC8102E), rgb(0xFFFFFF)),
    ("TOP SECRET", rgb(0xFF8C00), rgb(0x000000)),
];

impl Marking {
    pub fn preset(i: usize) -> Self {
        let (text, bg, fg) = PRESETS[i.min(PRESETS.len() - 1)];
        Marking { text: text.into(), bg, fg }
    }

    pub fn preset_index(&self) -> Option<usize> {
        PRESETS.iter().position(|(t, bg, _)| *t == self.text && *bg == self.bg)
    }

    pub fn parse(text: &str, color: Option<&str>) -> Result<Self, String> {
        let text = text.trim();
        if text.is_empty() || text.len() > 80 || text.chars().any(|c| c.is_control()) {
            return Err("marking must be 1-80 printable characters".into());
        }
        let upper = text.to_uppercase();
        let mut m = match PRESETS.iter().position(|(t, _, _)| *t == upper) {
            Some(i) => Marking::preset(i),
            None => Marking { text: upper, bg: PRESETS[3].1, fg: Color32::WHITE },
        };
        if let Some(c) = color {
            let c = c.trim_start_matches('#');
            let v = u32::from_str_radix(c, 16).ok().filter(|_| c.len() == 6).ok_or("colour must be RRGGBB")?;
            m.bg = rgb(v);
            let lum = 0.2126 * m.bg.r() as f32 + 0.7152 * m.bg.g() as f32 + 0.0722 * m.bg.b() as f32;
            m.fg = if lum > 150.0 { Color32::BLACK } else { Color32::WHITE };
        }
        Ok(m)
    }
}

pub struct Options {
    pub marking: Marking,
    pub theme: Option<ThemeChoice>,
    pub require_operator: bool,
    pub marking_locked: bool,
    pub self_test: bool,
}

pub fn parse_args() -> Result<Options, String> {
    let mut marking = None;
    let mut color = None;
    let mut theme = None;
    let mut require_operator = false;
    let mut self_test = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--marking" => marking = Some(args.next().ok_or("--marking needs a value")?),
            "--marking-color" => color = Some(args.next().ok_or("--marking-color needs a value")?),
            "--theme" => {
                theme = Some(match args.next().as_deref() {
                    Some("dark") => ThemeChoice::Dark,
                    Some("light") => ThemeChoice::Light,
                    Some("system") => ThemeChoice::System,
                    Some("night") => ThemeChoice::Night,
                    _ => return Err("--theme takes dark, light, night or system".into()),
                })
            }
            "--require-operator" => require_operator = true,
            "--self-test" => self_test = true,
            "-h" | "--help" => return Err(String::new()),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let marking_locked = marking.is_some();
    let marking = match marking {
        Some(t) => Marking::parse(&t, color.as_deref())?,
        None => Marking::preset(0),
    };
    Ok(Options { marking, theme, require_operator, marking_locked, self_test })
}

pub const USAGE: &str =
    "dmr_hex [--marking TEXT] [--marking-color RRGGBB] [--theme dark|light|night|system] [--require-operator] [--self-test]

  --marking            classification banner, e.g. SECRET or a custom caveat (locks it for the session)
  --marking-color      banner colour for a custom marking
  --theme              force the colour scheme (night: red light for dark rooms)
  --require-operator   require Windows Hello before keys can be revealed or copied (cannot be turned off)
  --self-test          run the self-tests and process protections, print a report and exit (0 = pass)";
