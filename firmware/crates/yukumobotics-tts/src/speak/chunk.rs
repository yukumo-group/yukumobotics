//! 按当前合成后端把 speak 文本切成不超过上限的块。

use crate::aqtk::koe_chunk;

pub fn prepare_chunks(raw: &str) -> Result<Vec<String>, String> {
    if yukumobotics_config::live::tts_doubao() {
        return split_text(raw, yukumobotics_config::live::max_koe_bytes());
    }
    koe_chunk::prepare_chunks(raw)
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

fn clauses(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        current.push(ch);
        if crate::aqtk::koe::is_break(ch) {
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
        let take = rest.chars().next().unwrap().len_utf8();
        if !current.is_empty() && current.len() + take > max {
            out.push(std::mem::take(&mut current));
        }
        if take > max {
            return Err(format!("text too long: {} bytes", take));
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
