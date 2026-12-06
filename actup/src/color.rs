use std::env::{args, var};

pub enum ColorDepth {
    TrueColor,
    Ansi256,
    None,
}

impl ColorDepth {
    pub fn resolve() -> Self {
        if var("NO_COLOR")
            .ok()
            .map(|no_color| !no_color.is_empty())
            .unwrap_or(false)
            && !args().any(|arg| arg == "--color=always")
        {
            Self::None
        } else if var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit")) {
            Self::TrueColor
        } else if var("TERM").is_ok_and(|v| v.contains("256")) {
            Self::Ansi256
        } else {
            Self::None
        }
    }
}
