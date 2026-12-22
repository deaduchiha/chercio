#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(input: &str) -> Option<Self> {
        let mut p = Parser {
            bytes: input.as_bytes(),
            pos: 0,
        };
        p.skip_ws();
        let value = p.parse_value(0)?;
        p.skip_ws();
        (p.pos == p.bytes.len()).then_some(value)
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Num(n) if n.is_finite() && *n >= 0.0 => Some(*n as u64),
            _ => None,
        }
    }
    #[allow(dead_code)]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) if n.is_finite() => Some(*n as i64),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }
    pub fn to_json_string(&self) -> String {
        match self {
            Json::Null => "null".to_owned(),
            Json::Bool(b) => {
                if *b {
                    "true".to_owned()
                } else {
                    "false".to_owned()
                }
            }
            Json::Num(n) => {
                if !n.is_finite() {
                    "0".to_owned()
                } else if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                    (*n as i64).to_string()
                } else {
                    n.to_string()
                }
            }
            Json::Str(s) => escape_json_str(s),
            Json::Arr(items) => {
                let inner: Vec<String> = items.iter().map(Json::to_json_string).collect();
                format!("[{}]", inner.join(","))
            }
            Json::Obj(entries) => {
                let inner: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| format!("{}:{}", escape_json_str(k), v.to_json_string()))
                    .collect();
                format!("{{{}}}", inner.join(","))
            }
        }
    }
}

pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }
    fn starts_with(&mut self, lit: &[u8]) -> bool {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            true
        } else {
            false
        }
    }
    fn parse_value(&mut self, depth: usize) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            b'n' => self.starts_with(b"null").then_some(Json::Null),
            b't' => self.starts_with(b"true").then_some(Json::Bool(true)),
            b'f' => self.starts_with(b"false").then_some(Json::Bool(false)),
            b'"' => self.parse_string().map(Json::Str),
            b'[' => self.parse_array(depth + 1),
            b'{' => self.parse_object(depth + 1),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => None,
        }
    }
    fn parse_hex4(&mut self) -> Option<u16> {
        let mut val = 0u16;
        for _ in 0..4 {
            let b = self.next()?;
            let digit = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => 10 + (b - b'a'),
                b'A'..=b'F' => 10 + (b - b'A'),
                _ => return None,
            };
            val = (val << 4) | u16::from(digit);
        }
        Some(val)
    }
    fn parse_string(&mut self) -> Option<String> {
        if self.next()? != b'"' {
            return None;
        }
        let mut out = String::new();
        loop {
            let b = self.next()?;
            match b {
                b'"' => return Some(out),
                b'\\' => match self.next()? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xd800..=0xdbff).contains(&code) {
                            if self.next()? != b'\\' || self.next()? != b'u' {
                                return None;
                            }
                            let low = self.parse_hex4()?;
                            if !(0xdc00..=0xdfff).contains(&low) {
                                return None;
                            }
                            let scalar = 0x10000
                                + ((u32::from(code) - 0xd800) << 10)
                                + (u32::from(low) - 0xdc00);
                            out.push(char::from_u32(scalar)?);
                        } else {
                            out.push(char::from_u32(u32::from(code))?);
                        }
                    }
                    _ => return None,
                },
                c if c < 0x20 => return None,
                c if c < 0x80 => out.push(c as char),
                _ => {
                    let start = self.pos - 1;
                    while let Some(next_b) = self.peek() {
                        if next_b == b'"' || next_b == b'\\' || next_b < 0x80 {
                            break;
                        }
                        self.pos += 1;
                    }
                    let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
                    out.push_str(slice);
                }
            }
        }
    }
    fn parse_number(&mut self) -> Option<Json> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let mut digits = false;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
            digits = true;
        }
        if !digits {
            return None;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            let mut frac = false;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
                frac = true;
            }
            if !frac {
                return None;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let mut exp = false;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
                exp = true;
            }
            if !exp {
                return None;
            }
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        let num = slice.parse::<f64>().ok()?;
        num.is_finite().then_some(Json::Num(num))
    }
    fn parse_array(&mut self, depth: usize) -> Option<Json> {
        if self.next()? != b'[' {
            return None;
        }
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Some(Json::Arr(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.next()? {
                b',' => continue,
                b']' => return Some(Json::Arr(items)),
                _ => return None,
            }
        }
    }
    fn parse_object(&mut self, depth: usize) -> Option<Json> {
        if self.next()? != b'{' {
            return None;
        }
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(Json::Obj(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next()? != b':' {
                return None;
            }
            let val = self.parse_value(depth)?;
            entries.push((key, val));
            self.skip_ws();
            match self.next()? {
                b',' => continue,
                b'}' => return Some(Json::Obj(entries)),
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_unicode_and_escapes() {
        let raw = r#"{"name":"Lee \"Mid\"","level":142,"ok":true,"empty":null,"arr":[1,2.5],"u":"\u00e9clair"}"#;
        let doc = Json::parse(raw).unwrap();
        assert_eq!(doc.get("name").and_then(Json::as_str), Some("Lee \"Mid\""));
        assert_eq!(doc.get("level").and_then(Json::as_u64), Some(142));
        assert_eq!(doc.get("ok").and_then(Json::as_bool), Some(true));
        assert_eq!(doc.get("empty"), Some(&Json::Null));
        assert_eq!(doc.get("u").and_then(Json::as_str), Some("éclair"));
        assert_eq!(
            doc.get("arr").and_then(Json::as_arr).map(<[Json]>::len),
            Some(2)
        );
        assert_eq!(escape_json_str("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn round_trips_json_string_losslessly() {
        let raw = r#"{"name":"Chercio: \"Kai'Sa\"","count":42,"neg":-5,"ratio":1.5,"ok":true,"off":false,"empty":null,"arr":[1,"two",{"nested":[true,null]}]}"#;
        let doc = Json::parse(raw).unwrap();
        let serialized = doc.to_json_string();
        assert_eq!(Json::parse(&serialized), Some(doc));
    }

    #[test]
    fn rejects_malformed_json() {
        assert!(Json::parse("").is_none());
        assert!(Json::parse("{bad}").is_none());
        assert!(Json::parse("[1,2,]").is_none());
        assert!(Json::parse("{\"a\":1} trailing").is_none());
        assert!(Json::parse("{\"a\":\"\\u12\"}").is_none());
    }
}
