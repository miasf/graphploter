//! 論理式の行の「詳しく」の欄に渡す JSON（計画 `docs/plan-logic-circuits.md` の BL2）。
//! serde は使わない（WASM を大きくしないため）。形は:
//!
//! ```text
//! { "circuit": bool, "name": "F" | null, "table": "<Truth::encode>",
//!   "forms": [ { "name": "...", "note": "\\sum m(1,3)", "logic": ["LaTeX", "エンジン"], "circuit": ["LaTeX", "エンジン"] } ] }
//! ```

use super::bool_forms::{forms, Form};
use super::boolean::Truth;

/// JSON の文字列（引用符つき）
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn pair(p: &(String, String)) -> String {
    format!("[{},{}]", json_str(&p.0), json_str(&p.1))
}

fn form_json(f: &Form) -> String {
    format!("{{\"name\":{},\"note\":{},\"logic\":{},\"circuit\":{}}}", json_str(f.name), json_str(&f.note), pair(&f.logic), pair(&f.circuit))
}

/// 「詳しく」の欄の JSON。形が作れなかった（時間切れ・照らし合わせで食い違った）ときは、形の一覧を空にする
pub fn encode(name: Option<&str>, truth: &Truth, vars: &[String], on: &[u16], dc: &[u16], limit: u64) -> String {
    let list = forms(vars, on, dc, limit).unwrap_or_default();
    format!(
        "{{\"circuit\":{},\"name\":{},\"table\":{},\"forms\":[{}]}}",
        truth.circuit,
        name.map_or("null".to_string(), json_str),
        json_str(&truth.encode()),
        list.iter().map(form_json).collect::<Vec<_>>().join(",")
    )
}
