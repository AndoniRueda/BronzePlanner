//! Parser del formato de texto que devuelve el MCP de OP.GG.
//!
//! Ejemplo de entrada:
//! ```text
//! class Data: core_items,runes
//! class CoreItems: ids
//! class Runes: primary_page_id,primary_rune_ids
//!
//! Root(Data(CoreItems([3118,3152]),Runes(8100,[8112,8126])))
//! ```
//! Las líneas `class X: a,b` dan los nombres de los argumentos posicionales de `X(...)`.
//! El resultado se convierte a `serde_json::Value` (objetos con esos nombres).

use serde_json::{Map, Number, Value};
use std::collections::HashMap;

pub fn parse(text: &str) -> Result<Value, String> {
    let mut classes: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut expr = String::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("class ") {
            if let Some((name, fields)) = rest.split_once(':') {
                let f = fields.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
                classes.insert(name.trim(), f);
            }
        } else if !t.is_empty() {
            expr.push_str(t);
        }
    }
    let mut p = Parser { s: expr.as_bytes(), i: 0, depth: 0, classes: &classes };
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("texto sobrante en la posición {}", p.i));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    /// Anidamiento actual: se limita para que una respuesta malformada no desborde la pila.
    depth: usize,
    classes: &'a HashMap<&'a str, Vec<&'a str>>,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }

    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("se esperaba '{}' en la posición {}", c as char, self.i))
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        const MAX_DEPTH: usize = 64;
        if self.depth >= MAX_DEPTH {
            return Err(format!("anidamiento excesivo en la posición {}", self.i));
        }
        self.depth += 1;
        let v = self.value_inner();
        self.depth -= 1;
        v
    }

    fn value_inner(&mut self) -> Result<Value, String> {
        match self.peek() {
            Some(b'[') => {
                self.i += 1;
                Ok(Value::Array(self.items(b']')?))
            }
            Some(q @ (b'"' | b'\'')) => self.string(q),
            Some(c) if c == b'-' || c.is_ascii_digit() => self.number(),
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => self.ident_or_call(),
            other => Err(format!("carácter inesperado {:?} en la posición {}", other.map(|c| c as char), self.i)),
        }
    }

    /// Lista de valores separados por comas hasta `close` (que se consume).
    fn items(&mut self, close: u8) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        if self.peek() == Some(close) {
            self.i += 1;
            return Ok(out);
        }
        loop {
            out.push(self.value()?);
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(c) if c == close => {
                    self.i += 1;
                    return Ok(out);
                }
                _ => return Err(format!("se esperaba ',' o '{}' en la posición {}", close as char, self.i)),
            }
        }
    }

    fn ident_or_call(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.s.len() && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_') {
            self.i += 1;
        }
        let name = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
        if self.peek() != Some(b'(') {
            return Ok(match name {
                "True" | "true" => Value::Bool(true),
                "False" | "false" => Value::Bool(false),
                "None" | "null" => Value::Null,
                other => Value::String(other.to_string()),
            });
        }
        self.expect(b'(')?;
        let args = self.items(b')')?;
        match self.classes.get(name) {
            Some(fields) if !fields.is_empty() => {
                let mut obj = Map::new();
                for (k, v) in fields.iter().zip(args) {
                    obj.insert((*k).to_string(), v);
                }
                Ok(Value::Object(obj))
            }
            _ => Ok(Value::Array(args)),
        }
    }

    fn string(&mut self, quote: u8) -> Result<Value, String> {
        self.i += 1;
        let mut buf: Vec<u8> = Vec::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            self.i += 1;
            if c == quote {
                return Ok(Value::String(String::from_utf8_lossy(&buf).into_owned()));
            }
            if c != b'\\' {
                buf.push(c);
                continue;
            }
            let Some(&e) = self.s.get(self.i) else { break };
            self.i += 1;
            match e {
                b'n' => buf.push(b'\n'),
                b't' => buf.push(b'\t'),
                b'u' => {
                    let hex = self.s.get(self.i..self.i + 4).and_then(|h| std::str::from_utf8(h).ok());
                    let ch = hex.and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32);
                    self.i += 4;
                    let mut tmp = [0u8; 4];
                    buf.extend_from_slice(ch.unwrap_or('?').encode_utf8(&mut tmp).as_bytes());
                }
                other => buf.push(other),
            }
        }
        Err("cadena sin cerrar".into())
    }

    fn number(&mut self) -> Result<Value, String> {
        let start = self.i;
        while self.i < self.s.len() && matches!(self.s[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
            self.i += 1;
        }
        let txt = std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
        if let Ok(n) = txt.parse::<i64>() {
            return Ok(Value::Number(n.into()));
        }
        txt.parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map(Value::Number)
            .ok_or_else(|| format!("número inválido '{txt}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_opgg_sample() {
        let txt = "class Root: data\nclass Data: core_items,fourth_items,runes,name\nclass CoreItems: ids\nclass Opt: ids,pick_rate\nclass Runes: primary_page_id,primary_rune_ids\n\nRoot(Data(CoreItems([3118,3152]),[Opt([6333],0.2),Opt([3026],0.15)],Runes(8100,[8112,8126]),\"Dr. \\\"Mundo\\\"\"))";
        let v = parse(txt).unwrap();
        assert_eq!(v["data"]["core_items"]["ids"][1], 3152);
        assert_eq!(v["data"]["fourth_items"][1]["ids"][0], 3026);
        assert_eq!(v["data"]["fourth_items"][0]["pick_rate"], 0.2);
        assert_eq!(v["data"]["runes"]["primary_rune_ids"][0], 8112);
        assert_eq!(v["data"]["name"], "Dr. \"Mundo\"");
    }

    #[test]
    fn rejects_deep_nesting() {
        let deep = "[".repeat(10_000) + &"]".repeat(10_000);
        assert!(parse(&deep).is_err());
        assert!(parse("[[[1]]]").is_ok());
    }
}
