#[derive(Debug)]
pub struct YamlStringScalar {
    pub content: String,
    pub comment: Option<String>,
}

// TODO validate maximum length a valid string scalar can be (combined max owner/repo length, max sha/tag/branch ref length, etc)
// TODO support parsing multi-line strings that use literal block (|) or double quote string scalars (and don't forget double quoted strings expand \n to whitespace)
pub fn parse_string_scalar(s: &str) -> Result<YamlStringScalar, ()> {
    let s = s.trim();
    let (content, comment) = match s.as_bytes().first() {
        Some(b'\'') => parse_single_tick(s)?,
        Some(b'"') => parse_double_tick(s)?,
        _ => match s.find(" #") {
            Some(index) => {
                let content = s[..index].trim_end().to_string();
                let comment = s[index + 2..].to_string();
                (content, Some(comment))
            }
            None => (s.to_string(), None),
        },
    };
    Ok(YamlStringScalar { content, comment })
}

fn parse_single_tick(s: &str) -> Result<(String, Option<String>), ()> {
    let mut chars = s.chars().peekable();
    chars.next();

    let mut result = String::with_capacity(s.len() - 1);
    let mut closed = false;

    while let Some(c) = chars.next() {
        if c == '\'' {
            if chars.peek().map(|c| *c == '\'').unwrap_or(false) {
                chars.next();
            } else {
                closed = true;
                break;
            }
        }
        result.push(c)
    }

    if !closed {
        Err(())
    } else {
        result.shrink_to_fit();
        Ok((result, advance_remainder(&mut chars)?))
    }
}

fn parse_double_tick(s: &str) -> Result<(String, Option<String>), ()> {
    let mut chars = s.chars();
    chars.next();

    let mut result = String::with_capacity(s.len() - 1);
    let mut closed = false;

    while let Some(c) = chars.next() {
        match c {
            '"' => {
                closed = true;
                break;
            }
            '\\' => match chars.next() {
                Some(c) => result.push(match c {
                    '"' | '\\' | '/' => c,
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    _ => return Err(()),
                }),
                None => return Err(()),
            },
            _ => result.push(c),
        }
    }

    if !closed {
        Err(())
    } else {
        result.shrink_to_fit();
        Ok((result, advance_remainder(&mut chars)?))
    }
}

fn advance_remainder(chars: &mut impl Iterator<Item = char>) -> Result<Option<String>, ()> {
    let mut comment: Option<String> = None;
    if let Some(c) = chars.next() {
        match c {
            ' ' => {
                while let Some(c) = chars.next() {
                    match c {
                        ' ' => continue,
                        '#' => {
                            comment = Some(chars.collect());
                            break;
                        }
                        _ => return Err(()),
                    };
                }
            }
            _ => return Err(()),
        };
    }
    Ok(comment)
}
