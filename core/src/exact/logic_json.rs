//! 論理式の行の「詳しく」の欄に渡す JSON（計画 `docs/plan-logic-circuits.md` の BL2）。
//! serde は使わない（WASM を大きくしないため）。形は:
//!
//! ```text
//! { "circuit": bool, "name": "F" | null, "table": "<Truth::encode>",
//!   "forms": [ { "name": "...", "note": "\\sum m(1,3)", "logic": ["LaTeX", "エンジン"], "circuit": ["LaTeX", "エンジン"] } ],
//!   "groups": [[bits, mask], …],   // 最小積和形の項（カルノー図の 1 の囲み。BL4）
//!   "zeros": [[bits, mask], …],    // ¬F の最小積和形の項（最小和積形の節。0 の囲み）
//!   "props": [["性質", bool, "説明"], …],            // 判定とポストの 5 性質（BL3）
//!   "derivs": [["変数", "論理記号", "回路"], …],     // ブール微分の最小積和形
//!   "shannon": [["変数", "論理記号", "回路"], …] }   // シャノン展開
//! ```

use super::bool_forms::{forms, Form};
use super::boolean::{minimize_with_dc, Implicant, Truth};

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

fn triples(v: &[(String, String, String)]) -> String {
    format!("[{}]", v.iter().map(|(a, b, c)| format!("[{},{},{}]", json_str(a), json_str(b), json_str(c))).collect::<Vec<_>>().join(","))
}

fn groups_json(v: &[Implicant]) -> String {
    format!("[{}]", v.iter().map(|t| format!("[{},{}]", t.bits, t.mask)).collect::<Vec<_>>().join(","))
}

/// 「詳しく」の欄の JSON。形が作れなかった（時間切れ・照らし合わせで食い違った）ときは、形の一覧を空にする
pub fn encode(name: Option<&str>, truth: &Truth, vars: &[String], on: &[u16], dc: &[u16], limit: u64) -> String {
    let list = forms(vars, on, dc, limit).unwrap_or_default();
    let n = vars.len();
    let off: Vec<u16> = (0..(1u32 << n) as u16).filter(|m| on.binary_search(m).is_err() && dc.binary_search(m).is_err()).collect();
    let groups = minimize_with_dc(n, on, dc, limit).map(|d| d.terms).unwrap_or_default();
    let zeros = minimize_with_dc(n, &off, dc, limit).map(|d| d.terms).unwrap_or_default();
    let props = super::bool_props::properties(vars, on);
    let (derivs, expansions) = super::bool_props::derivatives_and_expansions(vars, on, dc, limit);
    format!(
        "{{\"circuit\":{},\"name\":{},\"table\":{},\"forms\":[{}],\"groups\":{},\"zeros\":{},\"props\":[{}],\"derivs\":{},\"shannon\":{}}}",
        truth.circuit,
        name.map_or("null".to_string(), json_str),
        json_str(&truth.encode()),
        list.iter().map(form_json).collect::<Vec<_>>().join(","),
        groups_json(&groups),
        groups_json(&zeros),
        props.iter().map(|(name, ok, detail)| format!("[{},{},{}]", json_str(name), ok, json_str(detail))).collect::<Vec<_>>().join(","),
        triples(&derivs),
        triples(&expansions)
    )
}
