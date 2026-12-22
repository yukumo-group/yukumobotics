//! AquesTalk 読み記号表白名单。表外组合先尝试丢掉非法小假名，再拒绝。

use super::koe_table::MORA;

pub fn repair(koe: &str) -> String {
    let chars: Vec<char> = koe.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '<' {
            let end = tag_end(&chars, index);
            out.extend(chars[index..end].iter());
            index = end;
            continue;
        }
        if let Some(len) = mora_len(&chars[index..]) {
            out.extend(chars[index..index + len].iter());
            index += len;
            continue;
        }
        if is_small_kana(chars[index]) {
            index += 1;
            continue;
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

pub fn check(koe: &str) -> Result<(), String> {
    let chars: Vec<char> = koe.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '<' {
            index = tag_end(&chars, index);
            continue;
        }
        if super::koe::is_break(chars[index])
            || matches!(
                chars[index],
                '\'' | '、' | '。' | '？' | ',' | '/' | ';' | '+' | '@'
            )
        {
            index += 1;
            continue;
        }
        let Some(len) = mora_len(&chars[index..]) else {
            return Err(format!("koe unknown mora {}", chars[index]));
        };
        index += len;
    }
    Ok(())
}

fn mora_len(chars: &[char]) -> Option<usize> {
    for len in [3usize, 2, 1] {
        if chars.len() < len {
            continue;
        }
        if chars[..len].iter().any(|ch| {
            super::koe::is_break(*ch) || matches!(*ch, '\'' | '<' | '>' | '、' | '。' | '？')
        }) {
            continue;
        }
        let canon = canonicalize(&chars[..len]);
        if MORA.contains(&canon.as_str()) {
            return Some(len);
        }
    }
    None
}

fn canonicalize(chars: &[char]) -> String {
    chars.iter().copied().map(fold_kana).collect()
}

fn fold_kana(ch: char) -> char {
    let folded = match ch {
        'ァ'..='ヶ' => char::from_u32(ch as u32 - 0x60).unwrap_or(ch),
        other => other,
    };
    match folded {
        'ゔ' => 'ぶ',
        'ゕ' => 'か',
        'ゖ' => 'け',
        'ぢ' => 'じ',
        'づ' => 'ず',
        other => other,
    }
}

fn is_small_kana(ch: char) -> bool {
    matches!(
        fold_kana(ch),
        'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'ゃ' | 'ゅ' | 'ょ'
    )
}

fn tag_end(chars: &[char], start: usize) -> usize {
    chars[start..]
        .iter()
        .position(|ch| *ch == '>')
        .map(|offset| start + offset + 1)
        .unwrap_or(chars.len())
}
