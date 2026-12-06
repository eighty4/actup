use std::{iter::Peekable, range::Range};

/// TODO extend ranges for multi-line double-quote strings if newline whitespace is escaped
/// TODO support literal block scalars started with a |-\n
#[derive(Debug)]
pub struct FoundJobUsingActions {
    pub job_name: String,
    pub uses_actions: Vec<Range<usize>>,
}

pub fn find_jobs_using_actions(yaml: &str) -> Option<Vec<FoundJobUsingActions>> {
    let mut lines = LinesWithOffset::new(yaml).peekable();
    advance_to_jobs(&mut lines).and_then(|jobs_indent| parse_jobs(&mut lines, jobs_indent))
}

fn advance_to_jobs(lines: &mut Peekable<LinesWithOffset>) -> Option<usize> {
    loop {
        match lines.next() {
            None => return None,
            Some((_, line)) => {
                if let Some(indent) = line_content_indent(line)
                    && line[indent..].trim_end() == "jobs:"
                {
                    return Some(indent);
                }
            }
        }
    }
}

fn parse_jobs(
    lines: &mut Peekable<LinesWithOffset>,
    jobs_indent: usize,
) -> Option<Vec<FoundJobUsingActions>> {
    let mut result: Option<Vec<FoundJobUsingActions>> = None;
    while let Some((_, line)) = lines.next() {
        let Some(line_indent) = line_content_indent(line) else {
            continue;
        };
        if line_indent <= jobs_indent {
            break;
        }
        if let Some(uses_actions) = parse_job(lines, line_indent)
            && !uses_actions.is_empty()
        {
            let job_name = String::from(line.trim().trim_end_matches(':'));
            let job = FoundJobUsingActions {
                job_name,
                uses_actions,
            };
            match &mut result {
                None => result = Some(vec![job]),
                Some(jobs) => jobs.push(job),
            };
        }
    }
    result
}

fn parse_job(
    lines: &mut Peekable<LinesWithOffset>,
    job_name_indent: usize,
) -> Option<Vec<Range<usize>>> {
    let mut job_mapping_indent: Option<usize> = None;
    loop {
        let Some((_, line)) = lines.next() else {
            break None;
        };
        let Some(line_indent) = line_content_indent(line) else {
            continue;
        };
        if line_indent <= job_name_indent {
            break None;
        }
        let job_mapping_indent = match job_mapping_indent {
            Some(job_mapping_indent) => job_mapping_indent,
            None => {
                job_mapping_indent = Some(line_indent);
                line_indent
            }
        };
        if line[job_mapping_indent..].trim_end() != "steps:" || line_indent > job_mapping_indent {
            continue;
        }
        break Some(parse_steps(lines, job_mapping_indent));
    }
}

fn parse_steps(
    lines: &mut Peekable<LinesWithOffset>,
    job_mapping_indent: usize,
) -> Vec<Range<usize>> {
    let mut result: Vec<Range<usize>> = Vec::new();
    let mut step_sequence_indent: Option<usize> = None;
    loop {
        let line_indent = match lines.peek() {
            None => break,
            Some((_, line)) => {
                let Some(line_indent) = line_content_indent(line) else {
                    continue;
                };
                if line_indent <= job_mapping_indent {
                    break;
                }
                line_indent
            }
        };
        let (offset, line) = lines.next().unwrap();
        let step_sequence_indent = match step_sequence_indent {
            Some(step_sequence_indent) => step_sequence_indent,
            None => {
                let mut line_indent = line_indent;
                if &line[line_indent..line_indent + 2] == "- " {
                    line_indent += 2;
                }
                step_sequence_indent = Some(line_indent);
                line_indent
            }
        };
        let step_sequence_value_offset = step_sequence_indent + 6;
        if line.len() > step_sequence_value_offset
            && &line[step_sequence_indent..step_sequence_value_offset] == "uses: "
        {
            let start = offset + step_sequence_value_offset;
            let end = offset + line.len();
            result.push(Range { start, end });
        }
    }
    result
}

fn line_content_indent(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let indent = bytes.iter().position(|&b| b != b' ')?;
    if bytes[indent] != b'#' {
        Some(indent)
    } else {
        None
    }
}

struct LinesWithOffset<'a> {
    offset: usize,
    remaining: &'a str,
}

impl<'a> LinesWithOffset<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            offset: 0,
            remaining: s,
        }
    }
}

impl<'a> Iterator for LinesWithOffset<'a> {
    type Item = (usize, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }

        let start = self.offset;
        let (raw_line, remaining) = match self.remaining.find('\n') {
            Some(index) => self.remaining.split_at(index + 1),
            None => (self.remaining, ""),
        };

        self.offset += raw_line.len();
        self.remaining = remaining;

        let line = match raw_line.strip_suffix('\n') {
            Some(without_lf) => without_lf.strip_suffix('\r').unwrap_or(without_lf),
            None => raw_line,
        };

        let trimmed_line = line.trim_start();
        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            self.next()
        } else {
            Some((start, line))
        }
    }
}
