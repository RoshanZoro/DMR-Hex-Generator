use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Good,
    Warn,
    Bad,
}

pub struct Entry {
    pub time: String,
    pub tone: Tone,
    pub text: String,
}

/// Session journal, held in memory only. Never contains key material.
#[derive(Default)]
pub struct Journal {
    pub entries: Vec<Entry>,
}

const LIMIT: usize = 1000;

impl Journal {
    pub fn add(&mut self, tone: Tone, text: impl Into<String>) {
        if self.entries.len() == LIMIT {
            self.entries.remove(0);
        }
        self.entries.push(Entry { time: utc_now(true), tone, text: text.into() });
    }
}

fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + (m <= 2) as i64, m, d)
}

pub fn utc_now(with_date: bool) -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (h, m, s) = (secs / 3600 % 24, secs / 60 % 60, secs % 60);
    if with_date {
        let (y, mo, d) = civil(secs.div_euclid(86_400));
        format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02}Z")
    } else {
        format!("{h:02}:{m:02}:{s:02}Z")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn civil_dates() {
        assert_eq!(super::civil(0), (1970, 1, 1));
        assert_eq!(super::civil(20_454), (2026, 1, 1));
        assert_eq!(super::civil(11_016), (2000, 2, 29));
    }
}
