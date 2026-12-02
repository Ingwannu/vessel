//! Named keystrokes shared by one-shot terminal clients. Interactive
//! clients can still use the escape sequences emitted for their live UI.

use std::str::FromStr;

/// A named keystroke in a non-interactive send using normal xterm modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedTerminalKey {
    /// Return.
    Enter,
    /// Horizontal tab.
    Tab,
    /// Literal escape.
    Escape,
    /// Backspace as DEL.
    Backspace,
    /// Cursor up.
    Up,
    /// Cursor down.
    Down,
    /// Cursor right.
    Right,
    /// Cursor left.
    Left,
    /// Control-C.
    CtrlC,
    /// Control-D.
    CtrlD,
    /// Control-Z.
    CtrlZ,
}

/// A keystroke name outside the one-shot vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("use enter, tab, escape, backspace, up, down, right, left, ctrl_c, ctrl_d or ctrl_z")]
pub struct UnknownTerminalKey;

impl FromStr for NamedTerminalKey {
    type Err = UnknownTerminalKey;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Ok(match name {
            "enter" => Self::Enter,
            "tab" => Self::Tab,
            "escape" => Self::Escape,
            "backspace" => Self::Backspace,
            "up" => Self::Up,
            "down" => Self::Down,
            "right" => Self::Right,
            "left" => Self::Left,
            "ctrl_c" => Self::CtrlC,
            "ctrl_d" => Self::CtrlD,
            "ctrl_z" => Self::CtrlZ,
            _unrecognised => return Err(UnknownTerminalKey),
        })
    }
}

impl NamedTerminalKey {
    /// Bytes in the normal mode used by the one-shot terminal tools.
    #[must_use]
    pub const fn bytes(self) -> &'static [u8] {
        match self {
            Self::Enter => b"\r",
            Self::Tab => b"\t",
            Self::Escape => b"\x1b",
            Self::Backspace => b"\x7f",
            Self::Up => b"\x1b[A",
            Self::Down => b"\x1b[B",
            Self::Right => b"\x1b[C",
            Self::Left => b"\x1b[D",
            Self::CtrlC => b"\x03",
            Self::CtrlD => b"\x04",
            Self::CtrlZ => b"\x1a",
        }
    }
}
