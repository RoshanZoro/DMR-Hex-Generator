#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Active,
    Partial,
    Unavailable,
    Failed,
}

#[derive(Clone)]
pub struct Protection {
    pub name: &'static str,
    pub detail: String,
    pub state: State,
}

impl Protection {
    pub fn new(name: &'static str, state: State, detail: impl Into<String>) -> Self {
        Protection { name, state, detail: detail.into() }
    }

    pub fn check(name: &'static str, ok: bool, on: &str, off: &str) -> Self {
        if ok { Self::new(name, State::Active, on) } else { Self::new(name, State::Failed, off) }
    }
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use self::unix::*;
