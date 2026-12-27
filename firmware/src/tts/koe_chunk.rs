//! 超长 koe 按标点切成不超过合成上限的块。

use super::koe;
pub fn prepare_chunks(raw: &str) -> Result<Vec<String>, String> {
    if crate::config::live::tts_doubao() {
        return split_text(raw, crate::config::live::max_koe_bytes());
    }
    let koe = koe::sanitize(raw)?;
    split(&koe, crate::config::live::max_koe_bytes())
}

fn split_text(raw: &str, max: usize) -> Result<Vec<String>, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("empty text".into());
    }
    if text.len() <= max {
        return Ok(vec![text.to_string()]);
    }
    let mut chunks = Vec::new();
    let mut current = String::new();
    for clause in clauses(text) {
        if clause.len() > max {
            flush(&mut chunks, &mut current);
            chunks.extend(hard_split(&clause, max)?);
            continue;
        }
        if current.len() + clause.len() > max {
            flush(&mut chunks, &mut current);
        }
        current.push_str(&clause);
    }
    flush(&mut chunks, &mut current);
    if chunks.is_empty() {
        return Err("empty text".into());
    }
    Ok(chunks)
}

fn split(koe: &str, max: usize) -> Result<Vec<String>, String> {
    if koe.len() <= max {
        koe::validate_chunk(koe)?;
        return Ok(vec![koe.to_string()]);
    }
    let mut chunks = Vec::new();
    let mut current = String::new();
    for clause in clauses(koe) {
        if clause.len() > max {
            flush(&mut chunks, &mut current);
            chunks.extend(hard_split(&clause, max)?);
            continue;
        }
        if current.len() + clause.len() > max {
            flush(&mut chunks, &mut current);
        }
        current.push_str(&clause);
    }
    flush(&mut chunks, &mut current);
    if chunks.is_empty() {
        return Err("empty koe".into());
    }
    for chunk in &chunks {
        koe::validate_chunk(chunk)?;
    }
    Ok(chunks)
}

fn clauses(koe: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut rest = koe;
    while !rest.is_empty() {
        if rest.starts_with('<') {
            let end = rest.find('>').map(|index| index + 1).unwrap_or(rest.len());
            current.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }
        let ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
        current.push(ch);
        if koe::is_break(ch) {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn hard_split(clause: &str, max: usize) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut rest = clause;
    while !rest.is_empty() {
        let take = if rest.starts_with('<') {
            rest.find('>').map(|index| index + 1).unwrap_or(rest.len())
        } else {
            rest.chars().next().unwrap().len_utf8()
        };
        if !current.is_empty() && current.len() + take > max {
            out.push(std::mem::take(&mut current));
        }
        if take > max {
            return Err(format!("koe too long: {} bytes", take));
        }
        current.push_str(&rest[..take]);
        rest = &rest[take..];
    }
    if !current.is_empty() {
        out.push(current);
    }
    Ok(out)
}

fn flush(chunks: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        chunks.push(std::mem::take(current));
    }
}
