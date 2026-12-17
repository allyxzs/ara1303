
// json.rs — minimal JSON parser/escaper (stdlib only, no crates).
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(BTreeMap<String, Value>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> {
        if let Value::Obj(m) = self { m.get(k) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
    pub fn as_num(&self) -> Option<f64> { if let Value::Num(x) = self { Some(*x) } else { None } }
}
pub fn escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c { '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c) }
    }
    out.push('"'); out
}
pub struct Parser<'a> { b: &'a [u8], i: usize }
pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = Parser { b: text.as_bytes(), i: 0 };
    let v = p.value()?; p.ws();
    if p.i != p.b.len() { return Err("trailing characters".into()); }
    Ok(v)
}
impl<'a> Parser<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> { self.ws(); self.b.get(self.i).copied().ok_or("unexpected end".to_string()) }
    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut m = BTreeMap::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Value::Obj(m)); }
                loop { let k = match self.value()? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.value()?; m.insert(k, v);
                    match self.peek()? { b',' => self.i += 1, b'}' => { self.i += 1; break; }
                        _ => return Err("expected , or }".into()) } }
                Ok(Value::Obj(m)) }
            b'[' => { self.i += 1; let mut a = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Value::Arr(a)); }
                loop { a.push(self.value()?);
                    match self.peek()? { b',' => self.i += 1, b']' => { self.i += 1; break; }
                        _ => return Err("expected , or ]".into()) } }
                Ok(Value::Arr(a)) }
            b'"' => Ok(Value::Str(self.string()?)),
            b't' => self.lit("true", Value::Bool(true)),
            b'f' => self.lit("false", Value::Bool(false)),
            b'n' => self.lit("null", Value::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, s: &str, v: Value) -> Result<Value, String> {
        if self.b[self.i..].starts_with(s.as_bytes()) { self.i += s.len(); Ok(v) }
        else { Err(format!("invalid literal, expected {s}")) }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
        std::str::from_utf8(&self.b[start..self.i]).unwrap_or("").parse::<f64>()
            .map(Value::Num).map_err(|_| "invalid number".to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1; let mut out = String::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
            match c {
                b'"' => break,
                b'\\' => { let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                    match e { b'n' => out.push('\n'), b't' => out.push('\t'), b'r' => out.push('\r'),
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'u' => { let hex = std::str::from_utf8(self.b.get(self.i..self.i+4).ok_or("bad \\u")?)
                                .map_err(|_| "bad \\u")?;
                            let code = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                            self.i += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); }
                        _ => return Err("bad escape".into()) } }
                _ => { let mut buf = vec![c];
                    while self.i < self.b.len() && (self.b[self.i] & 0xC0) == 0x80 { buf.push(self.b[self.i]); self.i += 1; }
                    out.push_str(&String::from_utf8_lossy(&buf)); }
            }
        }
        Ok(out)
    }
}
