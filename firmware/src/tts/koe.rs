//! 合成前整理并检查 koe：标点、长度、汉字和非法记号。

use crate::config::speech;

pub fn prepare(koe: &str) -> Result<String, String> {
    let out = sanitize(koe)?;
    validate_chunk(&out)?;
    Ok(out)
}

pub fn sanitize(koe: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = koe.trim();
    while !rest.is_empty() {
        if rest.starts_with('<') {
            let Some(end) = rest.find('>') else {
                return Err("koe unclosed tag".into());
            };
            out.push_str(&rest[..=end]);
            rest = &rest[end + 1..];
            continue;
        }
        let ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
        match ch {
            '，' | ',' | '：' | ':' | '；' | '・' | '･' | '·' | '‧' => out.push('、'),
            '！' | '!' | '．' | '.' => out.push('。'),
            '?' => out.push('？'),
            '’' | '‘' | '＇' | '′' => out.push('\''),
            'ぢ' => out.push('じ'),
            'ヂ' => out.push('ジ'),
            'づ' => out.push('ず'),
            'ヅ' => out.push('ズ'),
            ' ' | '\n' | '\r' | '\t' | '　' | '「' | '」' | '『' | '』' | '“' | '”' | '"' =>
                {}
            other => out.push(other),
        }
    }
    if out.is_empty() {
        return Err("empty koe".into());
    }
    if out.contains('\0') {
        return Err("koe contains nul".into());
    }
    if out.chars().any(is_kanji) {
        return Err("koe contains kanji".into());
    }
    let out = collapse_dense_pauses(out);
    let out = super::koe_mora::repair(&out);
    if out.is_empty() {
        return Err("empty koe".into());
    }
    check_symbols(&out)?;
    check_sequence(&out)?;
    super::koe_mora::check(&out)?;
    Ok(out)
}

pub fn validate_chunk(koe: &str) -> Result<(), String> {
    let koe = koe.trim();
    if koe.is_empty() {
        return Err("empty koe".into());
    }
    if koe.len() > speech::MAX_KOE_BYTES {
        return Err(format!("koe too long: {} bytes", koe.len()));
    }
    if koe.contains('\0') {
        return Err("koe contains nul".into());
    }
    if koe.chars().any(is_kanji) {
        return Err("koe contains kanji".into());
    }
    check_symbols(koe)?;
    check_sequence(koe)?;
    super::koe_mora::check(koe)?;
    Ok(())
}

fn check_symbols(koe: &str) -> Result<(), String> {
    let mut rest = koe;
    while !rest.is_empty() {
        if rest.starts_with('<') {
            rest = skip_tag(rest)?;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        if !allowed_char(ch) {
            return Err(format!("koe illegal char {ch}"));
        }
        rest = &rest[ch.len_utf8()..];
    }
    Ok(())
}

fn skip_tag(rest: &str) -> Result<&str, String> {
    let Some(end) = rest.find('>') else {
        return Err("koe unclosed tag".into());
    };
    let tag = &rest[..=end];
    if tag.starts_with("<NUM ") || tag.starts_with("<NUMK ") || tag.starts_with("<ALPHA ") {
        Ok(&rest[end + 1..])
    } else {
        Err("koe illegal tag".into())
    }
}

fn allowed_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{3040}'..='\u{309F}'
            | '\u{30A1}'..='\u{30FA}'
            | 'ー'
            | 'ヽ'
            | 'ヾ'
            | '_'
            | '\''
            | '/'
            | ';'
            | '+'
            | ','
            | '、'
            | '。'
            | '？'
            | '@'
    )
}

fn check_sequence(koe: &str) -> Result<(), String> {
    let chars: Vec<char> = koe.chars().collect();
    for (index, ch) in chars.iter().enumerate() {
        if matches!(ch, 'っ' | 'ッ') {
            if chars.get(index + 1).is_none_or(|next| is_break(*next)) {
                return Err("koe sokuon before break".into());
            }
            if chars
                .get(index + 1)
                .is_some_and(|next| matches!(next, 'っ' | 'ッ' | 'ー'))
            {
                return Err("koe invalid sokuon sequence".into());
            }
        }
        if *ch == 'ー' && (index == 0 || is_break(chars[index - 1])) {
            return Err("koe long vowel at phrase start".into());
        }
    }
    Ok(())
}

pub fn is_break(ch: char) -> bool {
    matches!(ch, '、' | '。' | '？' | ',' | '/' | ';' | '+' | '@')
}

fn collapse_dense_pauses(koe: String) -> String {
    let mut pauses = 0usize;
    let mut kana = 0usize;
    let mut rest = koe.as_str();
    while !rest.is_empty() {
        if rest.starts_with('<') {
            let end = rest.find('>').map(|index| index + 1).unwrap_or(rest.len());
            rest = &rest[end..];
            continue;
        }
        let ch = rest.chars().next().unwrap();
        rest = &rest[ch.len_utf8()..];
        if ch == '、' {
            pauses = pauses.saturating_add(1);
        } else if is_kana(ch) {
            kana = kana.saturating_add(1);
        }
    }
    if pauses < 3 || pauses.saturating_mul(5) < kana {
        return koe;
    }
    koe.chars().filter(|ch| *ch != '、').collect()
}

fn is_kana(ch: char) -> bool {
    matches!(
        ch,
        '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30FA}' | 'ー' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ'
    )
}

fn is_kanji(ch: char) -> bool {
    matches!(ch, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}')
}
