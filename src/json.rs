//! Minimal JSON helpers (no external crates): parse project objects, escape strings.
use crate::nucleo::Project;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_u64(obj: &str, key: &str) -> Result<u64, String> {
    let v = field_num(obj, key).ok_or_else(|| format!("missing {}", key))?;
    if v < 0.0 || v.fract() != 0.0 {
        return Err(format!("{} must be a non-negative integer", key));
    }
    Ok(v as u64)
}

/// Parse {"projects":[{...}, ...]} (also accepts a bare array).
pub fn parse_projects(input: &str) -> Result<Vec<Project>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Project {
                                name,
                                category: field_str(obj, "category")
                                    .ok_or("missing category")?,
                                contributions: field_u64(obj, "contributions")?,
                                goal: field_u64(obj, "goal")?,
                                volunteers: field_u64(obj, "volunteers")?,
                                hours: field_num(obj, "hours").ok_or("missing hours")?,
                                per_day: field_num(obj, "per_day").ok_or("missing per_day")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no projects found".into());
    }
    Ok(out)
}
