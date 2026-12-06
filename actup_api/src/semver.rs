use std::{
    iter::Peekable,
    str::{Chars, FromStr},
};

#[derive(Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct Semver {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub prerelease: Option<String>,
    pub build: Option<String>,
}

impl FromStr for Semver {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars().peekable();
        match chars.next() {
            Some('v') => {}
            _ => return Err(()),
        }
        let major = consume_release_segment(&mut chars)?;
        consumer_release_separator(&mut chars)?;
        let minor = consume_release_segment(&mut chars)?;
        consumer_release_separator(&mut chars)?;
        let patch = consume_release_segment(&mut chars)?;
        let (prerelease, build) = consume_prerelease_and_build(&mut chars)?;
        debug_assert!(chars.next().is_none());
        Ok(Self {
            major,
            minor,
            patch,
            prerelease,
            build,
        })
    }
}

fn consume_release_segment(chars: &mut Peekable<Chars>) -> Result<u32, ()> {
    let mut collected = String::with_capacity(8);
    while let Some(c) = chars.next_if(|c| c.is_ascii_digit()) {
        collected.push(c);
    }
    if collected.is_empty() {
        Err(())
    } else {
        collected.parse().map_err(|_| ())
    }
}

fn consumer_release_separator(chars: &mut Peekable<Chars>) -> Result<(), ()> {
    match chars.next_if(|c| *c == '.') {
        None => Err(()),
        Some(_) => Ok(()),
    }
}

fn consume_prerelease_and_build(
    chars: &mut Peekable<Chars>,
) -> Result<(Option<String>, Option<String>), ()> {
    let mut prerelease = None;
    let mut build = None;
    if let Some(c) = chars.next() {
        match c {
            '-' => {
                prerelease = Some(consume_prerelease_or_build(chars)?);
                if let Some(c) = chars.next() {
                    match c {
                        '+' => {
                            build = Some(consume_prerelease_or_build(chars)?);
                        }
                        _ => return Err(()),
                    }
                }
            }
            '+' => {
                build = Some(consume_prerelease_or_build(chars)?);
            }
            _ => return Err(()),
        }
    }
    Ok((prerelease, build))
}

fn consume_prerelease_or_build(chars: &mut Peekable<Chars>) -> Result<String, ()> {
    let mut collected = String::with_capacity(32);
    while let Some(c) = chars.next_if(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-') {
        if c == '.' && chars.peek().map(|c| *c == '.').unwrap_or(false) {
            return Err(());
        }
        collected.push(c);
    }
    if collected.is_empty() {
        Err(())
    } else {
        collected.shrink_to_fit();
        Ok(collected)
    }
}
