//! Minimal parser for Valve's text KeyValues format (`.vdf`, `.acf`).
//!
//! Steam writes `libraryfolders.vdf` and `appmanifest_*.acf` in this format:
//! quoted keys, quoted string values, and `{ }` for nested objects.

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// Case-insensitive lookup, matching how Steam itself treats keys.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(entries) => entries
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Value::Str(_) => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            Value::Obj(_) => None,
        }
    }

    pub fn entries(&self) -> &[(String, Value)] {
        match self {
            Value::Obj(entries) => entries,
            Value::Str(_) => &[],
        }
    }
}

#[derive(Debug, PartialEq)]
enum Tok {
    Str(String),
    Open,
    Close,
}

pub fn parse(src: &str) -> Result<Value, String> {
    let toks = tokenize(src)?;
    let mut pos = 0;
    let entries = parse_entries(&toks, &mut pos, false)?;
    Ok(Value::Obj(entries))
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}
            '{' => toks.push(Tok::Open),
            '}' => toks.push(Tok::Close),
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '"' => {
                let mut s = String::new();
                loop {
                    match chars.next() {
                        None => return Err("unterminated string".into()),
                        Some('"') => break,
                        Some('\\') => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(other) => s.push(other),
                            None => return Err("unterminated escape".into()),
                        },
                        Some(other) => s.push(other),
                    }
                }
                toks.push(Tok::Str(s));
            }
            _ => {
                let mut s = String::from(c);
                while let Some(&n) = chars.peek() {
                    if n.is_whitespace() || n == '{' || n == '}' || n == '"' {
                        break;
                    }
                    s.push(n);
                    chars.next();
                }
                toks.push(Tok::Str(s));
            }
        }
    }
    Ok(toks)
}

fn parse_entries(
    toks: &[Tok],
    pos: &mut usize,
    nested: bool,
) -> Result<Vec<(String, Value)>, String> {
    let mut entries = Vec::new();
    loop {
        match toks.get(*pos) {
            None if nested => return Err("missing closing brace".into()),
            None => return Ok(entries),
            Some(Tok::Close) if nested => {
                *pos += 1;
                return Ok(entries);
            }
            Some(Tok::Close) => return Err("unexpected closing brace".into()),
            Some(Tok::Open) => return Err("object without a key".into()),
            Some(Tok::Str(key)) => {
                *pos += 1;
                match toks.get(*pos) {
                    Some(Tok::Str(v)) => {
                        entries.push((key.clone(), Value::Str(v.clone())));
                        *pos += 1;
                    }
                    Some(Tok::Open) => {
                        *pos += 1;
                        let children = parse_entries(toks, pos, true)?;
                        entries.push((key.clone(), Value::Obj(children)));
                    }
                    _ => return Err(format!("key {key:?} has no value")),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_library_folders() {
        let src = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"/home/user/.local/share/Steam"
		"apps"
		{
			"228980"		"190826351"
		}
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
}
"#;
        let v = parse(src).unwrap();
        let folders = v.get("libraryfolders").unwrap();
        assert_eq!(folders.entries().len(), 2);
        assert_eq!(
            folders.get("1").unwrap().get("path").unwrap().as_str(),
            Some("D:\\SteamLibrary")
        );
    }

    #[test]
    fn keys_are_case_insensitive_and_comments_skipped() {
        let v = parse("// header\n\"AppState\" { \"Name\" \"Balatro\" }").unwrap();
        let name = v
            .get("appstate")
            .and_then(|a| a.get("name"))
            .and_then(Value::as_str);
        assert_eq!(name, Some("Balatro"));
    }

    #[test]
    fn rejects_unbalanced_braces() {
        assert!(parse("\"a\" { \"b\" \"c\"").is_err());
    }
}
