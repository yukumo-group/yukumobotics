//! 从尚未收齐的 speak 参数里取出已经完整的假名句子。

use serde_json::Value;

use yukumobotics_tts::aqtk::koe;

pub struct PartialKoe {
    pub text: String,
    pub complete: bool,
}

pub fn decode_koe(arguments: &str) -> Option<PartialKoe> {
    if let Ok(value) = serde_json::from_str::<Value>(arguments) {
        let text = value
            .get("koe")
            .or_else(|| value.get("text"))?
            .as_str()?
            .to_string();
        return Some(PartialKoe {
            text,
            complete: true,
        });
    }
    parse_partial_koe(arguments)
}

pub fn ready_prefix(koe: &str, complete: bool) -> &str {
    if complete {
        return koe;
    }
    let mut end = 0;
    for (index, ch) in koe.char_indices() {
        if koe::is_break(ch) {
            end = index + ch.len_utf8();
        }
    }
    &koe[..end]
}

fn parse_partial_koe(arguments: &str) -> Option<PartialKoe> {
    let (key, key_len) = arguments
        .find("\"koe\"")
        .map(|index| (index, 5))
        .or_else(|| arguments.find("\"text\"").map(|index| (index, 6)))?;
    let rest = arguments[key + key_len..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    decode_json_string(rest)
}

fn decode_json_string(input: &str) -> Option<PartialKoe> {
    let mut out = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                return Some(PartialKoe {
                    text: out,
                    complete: true,
                });
            }
            '\\' => {
                let Some(esc) = chars.next() else {
                    return Some(PartialKoe {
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
                                return Some(PartialKoe {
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
    Some(PartialKoe {
        text: out,
        complete: false,
    })
}
