//! 論理関数のいろいろな形（計画 `docs/plan-logic-circuits.md` の BL2）。
//!
//! 主加法標準形・主乗法標準形・最小積和形・最小和積形・NAND だけの 2 段・NOR だけの 2 段・双対を、真理値表（とドントケア）から作る。
//! どの形も、論理記号（∧ ∨ ¬）と回路の記法（+・積・上線）の両方で書く（D2: 画面で切り替える）。
//! 作った形は、出す前に式の木を全部の組で計算して、ドントケアでない組で元と同じことを確かめる

use super::boolean::{bit, minimize_with_dc, name_latex, Dnf, Implicant};

/// 形の式の木
#[derive(Debug, Clone, PartialEq)]
pub enum Ex {
    Const(bool),
    /// (変数の番号, 肯定か)
    Lit(usize, bool),
    Not(Box<Ex>),
    And(Vec<Ex>),
    Or(Vec<Ex>),
}

impl Ex {
    /// 組 m（ビット 2^(n−1−k) が変数 k）での値
    pub fn value(&self, n: usize, m: u16) -> bool {
        match self {
            Ex::Const(b) => *b,
            Ex::Lit(k, pos) => (m & bit(n, *k) != 0) == *pos,
            Ex::Not(a) => !a.value(n, m),
            Ex::And(v) => v.iter().all(|e| e.value(n, m)),
            Ex::Or(v) => v.iter().any(|e| e.value(n, m)),
        }
    }
}

/// 記法
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    /// ∧ ∨ ¬
    Logic,
    /// + ・ 上線
    Circuit,
}

/// 項の文字（変数の順）
fn lits(n: usize, t: &Implicant) -> Vec<(usize, bool)> {
    (0..n).filter(|&k| t.mask & bit(n, k) == 0).map(|k| (k, t.bits & bit(n, k) != 0)).collect()
}

fn and_of(v: Vec<Ex>, empty: bool) -> Ex {
    match v.len() {
        0 => Ex::Const(empty),
        1 => v.into_iter().next().unwrap_or(Ex::Const(empty)),
        _ => Ex::And(v),
    }
}

fn or_of(v: Vec<Ex>, empty: bool) -> Ex {
    match v.len() {
        0 => Ex::Const(empty),
        1 => v.into_iter().next().unwrap_or(Ex::Const(empty)),
        _ => Ex::Or(v),
    }
}

/// 積和形の木（項の積を和で）
pub fn sop(d: &Dnf) -> Ex {
    let n = d.n;
    or_of(d.terms.iter().map(|t| and_of(lits(n, t).into_iter().map(|(k, p)| Ex::Lit(k, p)).collect(), true)).collect(), false)
}

/// 和積形の木。`neg` は ¬F の積和形で、その項 1 つが節 1 つ（文字を全部反転して和にする）
pub fn pos_from_negation(neg: &Dnf) -> Ex {
    let n = neg.n;
    and_of(neg.terms.iter().map(|t| or_of(lits(n, t).into_iter().map(|(k, p)| Ex::Lit(k, !p)).collect(), false)).collect(), true)
}

/// NAND だけの 2 段: $\overline{\overline{P_1}\cdot\overline{P_2}\cdots}$（1 文字の項 $x$ は、そのまま $\overline{x}$ を入れる）
pub fn nand2(d: &Dnf) -> Ex {
    let n = d.n;
    if d.terms.is_empty() || d.terms.iter().any(|t| lits(n, t).is_empty()) {
        return sop(d);
    }
    let inner: Vec<Ex> = d
        .terms
        .iter()
        .map(|t| {
            let ls = lits(n, t);
            if ls.len() == 1 {
                Ex::Lit(ls[0].0, !ls[0].1)
            } else {
                Ex::Not(Box::new(Ex::And(ls.into_iter().map(|(k, p)| Ex::Lit(k, p)).collect())))
            }
        })
        .collect();
    Ex::Not(Box::new(and_of(inner, true)))
}

/// NOR だけの 2 段: $\overline{\overline{S_1}+\overline{S_2}+\cdots}$（`neg` は ¬F の積和形。1 文字の節 $x$ は $\overline{x}$）
pub fn nor2(neg: &Dnf) -> Ex {
    let n = neg.n;
    if neg.terms.is_empty() || neg.terms.iter().any(|t| lits(n, t).is_empty()) {
        return pos_from_negation(neg);
    }
    let inner: Vec<Ex> = neg
        .terms
        .iter()
        .map(|t| {
            // 節 = 文字を反転した和
            let ls: Vec<(usize, bool)> = lits(n, t).into_iter().map(|(k, p)| (k, !p)).collect();
            if ls.len() == 1 {
                Ex::Lit(ls[0].0, !ls[0].1)
            } else {
                Ex::Not(Box::new(Ex::Or(ls.into_iter().map(|(k, p)| Ex::Lit(k, p)).collect())))
            }
        })
        .collect();
    Ex::Not(Box::new(or_of(inner, false)))
}

/// 主加法標準形（最小項の和）
pub fn canonical_sop(n: usize, on: &[u16]) -> Ex {
    or_of(on.iter().map(|&m| and_of((0..n).map(|k| Ex::Lit(k, m & bit(n, k) != 0)).collect(), true)).collect(), false)
}

/// 主乗法標準形（最大項の積）。`off` は偽の組（最大項 $M_i$ は、組 i で偽になる和）
pub fn canonical_pos(n: usize, off: &[u16]) -> Ex {
    and_of(off.iter().map(|&m| or_of((0..n).map(|k| Ex::Lit(k, m & bit(n, k) == 0)).collect(), false)).collect(), true)
}

/// 式の強さ（括弧の要る所を決める）: 0 = 和、1 = 積、2 = 否定・文字・定数
fn prec(e: &Ex) -> u8 {
    match e {
        Ex::Or(v) if v.len() > 1 => 0,
        Ex::And(v) if v.len() > 1 => 1,
        _ => 2,
    }
}

/// 上線（否定）で始まる式か（回路の記法で、並べるときに \, を入れる）
fn overlined(e: &Ex) -> bool {
    matches!(e, Ex::Not(_) | Ex::Lit(_, false))
}

/// (LaTeX, エンジンの文字列)
pub fn render(e: &Ex, vars: &[String], nt: Notation) -> (String, String) {
    let long = vars.iter().any(|v| v.chars().count() > 1);
    render_in(e, vars, nt, long, false)
}

/// `top_or` は、いちばん外の和の項として書いているか（論理記号の積は、和の項なら括弧で囲む: DM3 の形）
fn render_in(e: &Ex, vars: &[String], nt: Notation, long: bool, top_or: bool) -> (String, String) {
    match (e, nt) {
        (Ex::Const(b), Notation::Logic) => (if *b { "\\top" } else { "\\bot" }.into(), if *b { "⊤" } else { "⊥" }.into()),
        (Ex::Const(b), Notation::Circuit) => (if *b { "1" } else { "0" }.into(), if *b { "1" } else { "0" }.into()),
        (Ex::Lit(k, true), _) => (name_latex(&vars[*k]), vars[*k].clone()),
        (Ex::Lit(k, false), Notation::Logic) => (format!("\\lnot {}", name_latex(&vars[*k])), format!("¬{}", vars[*k])),
        (Ex::Lit(k, false), Notation::Circuit) => (format!("\\overline{{{}}}", name_latex(&vars[*k])), format!("conj({})", vars[*k])),
        (Ex::Not(a), Notation::Circuit) => {
            let (t, g) = render_in(a, vars, nt, long, false);
            (format!("\\overline{{{t}}}"), format!("conj({g})"))
        }
        (Ex::Not(a), Notation::Logic) => {
            let (t, g) = render_in(a, vars, nt, long, false);
            if prec(a) == 2 {
                (format!("\\lnot {t}"), format!("¬{g}"))
            } else {
                (format!("\\lnot\\left({t}\\right)"), format!("¬({g})"))
            }
        }
        (Ex::Or(v), _) => {
            let parts: Vec<(String, String)> = v.iter().map(|c| render_in(c, vars, nt, long, v.len() > 1)).collect();
            let (sep_t, sep_g) = if nt == Notation::Logic { ("\\lor ", "∨") } else { ("+", "+") };
            (parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(sep_t), parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join(sep_g))
        }
        (Ex::And(v), Notation::Logic) => {
            let parts: Vec<(String, String)> = v
                .iter()
                .map(|c| {
                    let (t, g) = render_in(c, vars, nt, long, false);
                    if prec(c) == 0 {
                        (format!("\\left({t}\\right)"), format!("({g})"))
                    } else {
                        (t, g)
                    }
                })
                .collect();
            let t = parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join("\\land ");
            let g = parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join("∧");
            if top_or && v.len() > 1 {
                (format!("\\left({t}\\right)"), format!("({g})"))
            } else {
                (t, g)
            }
        }
        (Ex::And(v), Notation::Circuit) => {
            let mut t = String::new();
            let mut gs = Vec::new();
            for (j, c) in v.iter().enumerate() {
                let (ct, cg) = render_in(c, vars, nt, long, false);
                let (ct, cg) = if prec(c) == 0 { (format!("\\left({ct}\\right)"), format!("({cg})")) } else { (ct, cg) };
                if j > 0 {
                    let prev = &v[j - 1];
                    if long || matches!(prev, Ex::Not(_)) || matches!(c, Ex::Not(_)) {
                        t.push_str("\\cdot ");
                    } else if overlined(prev) && overlined(c) {
                        t.push_str("\\,");
                    }
                }
                t.push_str(&ct);
                gs.push(cg);
            }
            (t, gs.join("*"))
        }
    }
}

/// 1 つの形
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub name: &'static str,
    /// 添える番号の記法（$\sum m(1, 3)$ など。無ければ空）
    pub note: String,
    pub logic: (String, String),
    pub circuit: (String, String),
}

/// 番号の並び（`1,3,5`）
fn numbers(v: &[u16]) -> String {
    v.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(",")
}

/// 標準形を全部の項で書くのは、項がこの数まで（多いと番号の記法だけ）
const MAX_CANONICAL_TERMS: usize = 64;

/// 論理関数の形の一覧。`on`・`dc` は真・ドントケアの組。どれかの形が元と合わなければ Err（出さない）
pub fn forms(vars: &[String], on: &[u16], dc: &[u16], limit: u64) -> Result<Vec<Form>, String> {
    let n = vars.len();
    let size = 1u32 << n;
    let off: Vec<u16> = (0..size as u16).filter(|m| on.binary_search(m).is_err() && dc.binary_search(m).is_err()).collect();
    let min = minimize_with_dc(n, on, dc, limit).ok_or("時間切れ")?;
    let neg = minimize_with_dc(n, &off, dc, limit).ok_or("時間切れ")?;
    // 双対 F^d(x) = ¬F(¬x)
    let full = (size - 1) as u16;
    let dual_on: Vec<u16> = (0..size as u16).filter(|&m| off.binary_search(&(full ^ m)).is_ok()).collect();
    let dual_dc: Vec<u16> = (0..size as u16).filter(|&m| dc.binary_search(&(full ^ m)).is_ok()).collect();
    let dual = minimize_with_dc(n, &dual_on, &dual_dc, limit).ok_or("時間切れ")?;

    let dc_note = if dc.is_empty() { String::new() } else { format!("+\\sum d({})", numbers(dc)) };
    let mut out = Vec::new();
    let mut push = |name: &'static str, note: String, e: Option<Ex>, check: &dyn Fn(&Ex) -> bool| -> Result<(), String> {
        let (logic, circuit) = match &e {
            Some(e) => {
                if !check(e) {
                    return Err(format!("{name}が元の式と合いません"));
                }
                (render(e, vars, Notation::Logic), render(e, vars, Notation::Circuit))
            }
            None => ((String::new(), String::new()), (String::new(), String::new())),
        };
        out.push(Form { name, note, logic, circuit });
        Ok(())
    };
    let same = |e: &Ex| (0..size as u16).all(|m| dc.binary_search(&m).is_ok() || e.value(n, m) == on.binary_search(&m).is_ok());
    let canonical = |count: usize| (count <= MAX_CANONICAL_TERMS).then_some(());
    push("主加法標準形", format!("\\sum m({}){dc_note}", numbers(on)), canonical(on.len()).map(|_| canonical_sop(n, on)), &|e| {
        // 主加法標準形はドントケアを 0 にしたもの
        (0..size as u16).all(|m| e.value(n, m) == on.binary_search(&m).is_ok())
    })?;
    push("主乗法標準形", format!("\\prod M({}){}", numbers(&off), if dc.is_empty() { String::new() } else { format!("\\cdot\\prod d({})", numbers(dc)) }), canonical(off.len()).map(|_| canonical_pos(n, &off)), &|e| {
        // 主乗法標準形はドントケアを 1 にしたもの
        (0..size as u16).all(|m| e.value(n, m) == off.binary_search(&m).is_err())
    })?;
    push("最小積和形", String::new(), Some(sop(&min)), &same)?;
    push("最小和積形", String::new(), Some(pos_from_negation(&neg)), &same)?;
    push("NAND だけ（2 段）", String::new(), Some(nand2(&min)), &same)?;
    push("NOR だけ（2 段）", String::new(), Some(nor2(&neg)), &same)?;
    let dual_ex = sop(&dual);
    let dual_ok = |e: &Ex| (0..size as u16).all(|m| dual_dc.binary_search(&m).is_ok() || e.value(n, m) == dual_on.binary_search(&m).is_ok());
    push("双対 Fᵈ（最小積和形）", String::new(), Some(dual_ex), &dual_ok)?;
    // リード・マラー展開（BL3。ドントケアは 0 として）
    let monos = super::bool_props::anf(n, on);
    if !(0..size as u16).all(|m| super::bool_props::anf_value(&monos, m) == on.binary_search(&m).is_ok()) {
        return Err("リード・マラー展開が元の式と合いません".into());
    }
    let (logic, circuit) = super::bool_props::anf_texts(&monos, vars);
    out.push(Form { name: "リード・マラー展開（XOR の多項式）", note: String::new(), logic, circuit });
    Ok(out)
}
