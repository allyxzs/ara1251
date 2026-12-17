//! Minimal JSON parser (std only), enough for this agent's input.
#[derive(Debug, Clone, PartialEq)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
    }
    pub fn as_f64(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
}
pub fn parse(input: &str) -> Result<Value, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut pos = 0usize;
    let v = value(&chars, &mut pos)?;
    skip(&chars, &mut pos);
    if pos != chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}
fn skip(c: &[char], p: &mut usize) { while *p < c.len() && c[*p].is_whitespace() { *p += 1; } }
fn value(c: &[char], p: &mut usize) -> Result<Value, String> {
    skip(c, p);
    match c.get(*p) {
        Some('{') => { *p += 1; let mut pairs = Vec::new(); skip(c, p);
            if c.get(*p) == Some(&'}') { *p += 1; return Ok(Value::Obj(pairs)); }
            loop { let k = match value(c, p)? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                skip(c, p); if c.get(*p) != Some(&':') { return Err("expected :".into()); } *p += 1;
                let v = value(c, p)?; pairs.push((k, v)); skip(c, p);
                match c.get(*p) { Some(',') => { *p += 1; } Some('}') => { *p += 1; break; } _ => return Err("expected , or }".into()) } }
            Ok(Value::Obj(pairs)) }
        Some('[') => { *p += 1; let mut items = Vec::new(); skip(c, p);
            if c.get(*p) == Some(&']') { *p += 1; return Ok(Value::Arr(items)); }
            loop { items.push(value(c, p)?); skip(c, p);
                match c.get(*p) { Some(',') => { *p += 1; } Some(']') => { *p += 1; break; } _ => return Err("expected , or ]".into()) } }
            Ok(Value::Arr(items)) }
        Some('"') => { *p += 1; let mut s = String::new();
            loop { match c.get(*p) { None => return Err("unterminated string".into()),
                Some('"') => { *p += 1; break; }
                Some('\\') => { *p += 1; match c.get(*p) {
                    Some('n') => s.push('\n'), Some('t') => s.push('\t'), Some('r') => s.push('\r'),
                    Some('u') => { let hex: String = c.iter().skip(*p + 1).take(4).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                        s.push(char::from_u32(code).ok_or("bad \\u escape")?); *p += 4; }
                    Some(other) => s.push(*other), None => return Err("bad escape".into()) } *p += 1; }
                Some(ch) => { s.push(*ch); *p += 1; } } }
            Ok(Value::Str(s)) }
        Some(_) => { let start = *p;
            while *p < c.len() && !matches!(c[*p], ',' | '}' | ']' | ':' ) && !c[*p].is_whitespace() { *p += 1; }
            let tok: String = c[start..*p].iter().collect();
            match tok.as_str() { "true" => Ok(Value::Bool(true)), "false" => Ok(Value::Bool(false)),
                "null" => Ok(Value::Null),
                _ => tok.parse::<f64>().map(Value::Num).map_err(|_| format!("invalid token {tok}")) } }
        None => Err("unexpected end".into()),
    }
}
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
