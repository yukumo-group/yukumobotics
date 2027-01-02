//! Flash-backed Mandarin readings and a two-level AQ10 accent approximation.
mod tables;

use tables::{KANA, WORDS};

const CHARACTERS: &[u8; 0x5200 * 2] = include_bytes!("characters.bin");

pub fn has_hanzi(text: &str) -> bool {
    text.chars().any(is_hanzi)
}

fn is_hanzi(c: char) -> bool {
    matches!(c, '〇' | '㐀'..='鿿' | '𠀀'..='𲎯')
}

fn character(ch: char) -> Result<u16, String> {
    let alias = match ch {
        '〇' | '0' => '零',
        '1' => '一',
        '2' => '二',
        '3' => '三',
        '4' => '四',
        '5' => '五',
        '6' => '六',
        '7' => '七',
        '8' => '八',
        '9' => '九',
        other => other,
    };
    if ('一'..='鿿').contains(&alias) {
        let i = (alias as usize - 0x4e00) * 2;
        let value = u16::from_le_bytes([CHARACTERS[i], CHARACTERS[i + 1]]);
        if value != 0 {
            return Ok(value);
        }
    }
    Err(format!("中文读音表未收录「{ch}」"))
}

fn word(rest: &str, first: char) -> Option<(&'static str, &'static [u16])> {
    let first_len = first.len_utf8();
    let start = WORDS.partition_point(|(key, _)| *key < &rest[..first_len]);
    WORDS[start..]
        .iter()
        .take_while(|(key, _)| key.starts_with(first))
        .filter(|(key, _)| rest.starts_with(key))
        .max_by_key(|(key, _)| key.len())
        .copied()
}

#[derive(Clone, Copy, Default)]
struct Accent {
    high: Option<bool>,
    previous_tone: u16,
}

impl Accent {
    fn syllable(&mut self, code: u16, ch: char, next: u16, ordinal: bool) -> String {
        let original = code & 7;
        let tone = match (ch, original, next) {
            ('一', 1, 4) if !ordinal => 2,
            ('一', 1, 1..=3) if !ordinal => 4,
            ('不', 4, 4) => 2,
            (_, 3, 3) => 2,
            _ => original,
        };
        let (head, tail, short) = KANA[usize::from(code >> 3)];
        let (head_high, tail_high) = match tone {
            1 => (true, true),
            2 => (false, true),
            3 => (false, false),
            4 => (true, false),
            _ => (self.previous_tone == 3, self.previous_tone == 3),
        };
        let mut out = String::new();
        if self.high == Some(true) && !head_high {
            out.push('\'');
        } else if self.high.is_some() && (!head_high || self.high == Some(false)) {
            out.push('/');
        } else if self.high.is_none() && head_high && tail_high {
            out.push('っ');
        }
        if tone == 5 && !short.is_empty() {
            out.push_str(short);
        } else {
            out.push_str(head);
            if head_high && !tail_high {
                out.push('\'');
            } else if !head_high && !tail_high {
                out.push('/');
            }
            out.push_str(tail);
        }
        self.high = Some(tail_high);
        self.previous_tone = original;
        out
    }
}

// A pending syllable supplies one character of lookahead for tone sandhi.
#[derive(Default)]
struct Renderer {
    chunks: Vec<String>,
    current: String,
    accent: Accent,
    pending: Option<(char, u16, bool)>,
    previous: Option<char>,
    max: usize,
}

impl Renderer {
    fn flush(&mut self) {
        if !self.current.is_empty() {
            self.chunks.push(std::mem::take(&mut self.current));
        }
        self.accent = Accent::default();
    }

    fn emit_pending(&mut self, next: u16) -> Result<(), String> {
        if let Some((ch, code, ordinal)) = self.pending.take() {
            let mut part = self.accent.syllable(code, ch, next, ordinal);
            if self.current.len() + part.len() > self.max {
                self.flush();
                part = self.accent.syllable(code, ch, next, ordinal);
            }
            self.append(&part)?;
        }
        Ok(())
    }

    fn append(&mut self, part: &str) -> Result<(), String> {
        if part.len() > self.max {
            return Err("单个发音超过 AQ10 分块上限".into());
        }
        if self.current.len() + part.len() > self.max {
            self.flush();
        }
        self.current.push_str(part);
        Ok(())
    }

    fn push(&mut self, ch: char, code: u16) -> Result<(), String> {
        self.emit_pending(code & 7)?;
        self.pending = Some((ch, code, self.previous == Some('第')));
        self.previous = Some(ch);
        Ok(())
    }
}

pub fn chunks(text: &str, max: usize) -> Result<Vec<String>, String> {
    let mut renderer = Renderer {
        max,
        ..Default::default()
    };
    let mut rest = text.trim();
    while let Some(ch) = rest.chars().next() {
        if let Some((phrase, readings)) = word(rest, ch) {
            for (c, code) in phrase.chars().zip(readings) {
                renderer.push(c, *code)?;
            }
            rest = &rest[phrase.len()..];
            continue;
        }
        rest = &rest[ch.len_utf8()..];
        if is_hanzi(ch) || ch.is_ascii_digit() {
            renderer.push(ch, character(ch)?)?;
            continue;
        }
        renderer.emit_pending(0)?;
        renderer.accent = Accent::default();
        renderer.previous = None;
        match ch {
            '，' | '、' | ',' | '：' | ':' | '；' | ';' => renderer.append("、")?,
            '。' | '.' | '！' | '!' => renderer.append("。")?,
            '？' | '?' => renderer.append("？")?,
            '「' | '」' | '“' | '”' | '（' | '）' | '《' | '》' => {}
            '％' | '%' => renderer.append("ぱーせんと")?,
            '-' | '—' | '…' => renderer.append("、")?,
            c if c.is_ascii_alphabetic() => {
                const LETTERS: [&str; 26] = [
                    "えー",
                    "びー",
                    "しー",
                    "でぃー",
                    "いー",
                    "えふ",
                    "じー",
                    "えいち",
                    "あい",
                    "じぇー",
                    "けー",
                    "える",
                    "えむ",
                    "えぬ",
                    "おー",
                    "ぴー",
                    "きゅー",
                    "あーる",
                    "えす",
                    "てぃー",
                    "ゆー",
                    "ぶい",
                    "だぶりゅー",
                    "えっくす",
                    "わい",
                    "ぜっと",
                ];
                renderer.append(LETTERS[(c.to_ascii_lowercase() as u8 - b'a') as usize])?;
            }
            c if c.is_whitespace() => {}
            _ => return Err(format!("中文拟音不支持「{ch}」")),
        }
    }
    renderer.emit_pending(0)?;
    renderer.flush();
    if renderer.chunks.is_empty() {
        return Err("empty Mandarin text".into());
    }
    Ok(renderer.chunks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_override_defaults_and_prefer_the_longest_match() {
        let (key, readings) = word("重新启动。", '重').unwrap();
        assert_eq!(key, "重新启动");
        assert_eq!(readings[0], character('虫').unwrap());
        assert_eq!(word("银行。", '银').unwrap().1[1], character('航').unwrap());
        assert_eq!(word("音乐。", '音').unwrap().1[1], character('月').unwrap());
        assert_eq!(character('行').unwrap(), character('形').unwrap());
    }

    #[test]
    fn tones_and_chunk_boundaries_survive_rendering() {
        let tones: std::collections::HashSet<_> = ["妈", "麻", "马", "骂"]
            .iter()
            .map(|s| chunks(s, 128).unwrap())
            .collect();
        assert_eq!(tones.len(), 4);
        assert_eq!(chunks("你好", 128).unwrap(), chunks("泥好", 128).unwrap());
        let parts = chunks(&"重新连接，正在调节音量。".repeat(6), 32).unwrap();
        assert!(parts.len() > 1);
        assert!(
            parts
                .iter()
                .all(|part| part.len() <= 32 && !part.starts_with(['/', '\'']))
        );
        assert!(chunks("𠀀", 128).is_err());
    }
}
