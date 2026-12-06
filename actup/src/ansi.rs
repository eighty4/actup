use crate::color::ColorDepth;

pub fn green_checkmark(color: &ColorDepth) -> &'static str {
    match color {
        ColorDepth::None => "✓",
        _ => "\x1b[32m✓\x1b[0m",
    }
}

pub fn red_error(color: &ColorDepth) -> &'static str {
    match color {
        ColorDepth::None => "error:",
        _ => "\x1b[0;31;1merror:\x1b[0m",
    }
}
