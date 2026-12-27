//! 从尚未收齐的 speak 参数里取出已经完整的播报片段。

use serde_json::Value;

use super::is_break;

pub struct PartialSpeak {
    pub text: String,
    pub complete: bool,
}

pub fn decode(arguments: &str) -> Option<PartialSpeak> {
    if let Ok(value) = serde_json::from_str::<Value>(arguments) {
        let text = value
            .get("koe")
            .or_else(|| value.get("text"))?
            .as_str()?
            .to_string();
        return Some(PartialSpeak {
            text,
            complete: true,
        });
    }
    parse_partial(arguments)
}

pub fn ready_prefix(text: &str, complete: bool) -> &str {
    if complete {
        return text;
    }
    let mut end = 0;
    for (index, ch) in text.char_indices() {
        if is_break(ch) {
            end = index + ch.len_utf8();
        }
    }
    &text[..end]
}

fn parse_partial(arguments: &str) -> Option<PartialSpeak> {
    let (key, key_len) = arguments
        .find("\"koe\"")
        .map(|index| (index, 5))
        .or_else(|| arguments.find("\"text\"").map(|index| (index, 6)))?;
    let rest = arguments[key + key_len..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    decode_json_string(rest)
}

fn decode_json_string(input: &str) -> Option<PartialSpeak> {
    let mut out = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                return Some(PartialSpeak {
                    text: out,
                    complete: true,
                });
            }
            '\\' => {
                let Some(esc) = chars.next() else {
                    return Some(PartialSpeak {
                        text: out,
                        complete: false,
                    });
                };
                match esc {
                    '"' | '\\' | '/' => out.push(esc),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let mut hex = String::new();
                        for _ in 0..4 {
                            let Some(digit) = chars.next() else {
                                return Some(PartialSpeak {
                                    text: out,
                                    complete: false,
                                });
                            };
                            hex.push(digit);
                        }
                        let code = u32::from_str_radix(&hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                    }
                    _ => return None,
                }
            }
            other => out.push(other),
        }
    }
    Some(PartialSpeak {
        text: out,
        complete: false,
    })
}
