//! 論理関数の展開・ブール微分・判定・性質（計画 `docs/plan-logic-circuits.md` の BL3）。どれも真理値表からの決まった計算。
//!
//! - リード・マラー展開（代数標準形・ジェガルキン多項式）: 真理値表のメビウス変換（XOR の累積）で、係数が 1 の単項式を出す
//! - ブール微分 $\frac{\partial F}{\partial x} = F|_{x=1} \oplus F|_{x=0}$
//! - シャノン展開 $F = \overline{x}\,F|_{x=0} + x\,F|_{x=1}$
//! - 判定（恒真・充足・真の組の数）とポストの 5 性質（0 を保つ・1 を保つ・自己双対・単調・線形）。シェファー関数（それだけで完全）か
//!
//! ドントケアのある関数では、性質とリード・マラー展開はドントケアを 0 にした関数で考える。微分・展開はドントケアを引き継ぐ

use super::bool_forms::{render, sop, Ex, Notation};
use super::boolean::{bit, minimize_with_dc, name_latex};

/// リード・マラー展開の単項式（ビット 2^(n−1−k) が変数 k。0 は定数 1）。次数の低い順、同じ次数は変数の順
pub fn anf(n: usize, on: &[u16]) -> Vec<u16> {
    let size = 1usize << n;
    let mut a: Vec<bool> = (0..size as u16).map(|m| on.binary_search(&m).is_ok()).collect();
    for k in 0..n {
        let b = bit(n, k) as usize;
        for m in 0..size {
            if m & b != 0 {
                a[m] ^= a[m ^ b];
            }
        }
    }
    let mut out: Vec<u16> = (0..size).filter(|&m| a[m]).map(|m| m as u16).collect();
    // 次数 → 変数の順（先頭の変数を含む単項式が先）
    out.sort_by_key(|&m| (m.count_ones(), std::cmp::Reverse(m)));
    out
}

/// リード・マラー展開の値（組 m）
pub fn anf_value(monos: &[u16], m: u16) -> bool {
    monos.iter().fold(false, |acc, &t| acc ^ (m & t == t))
}

/// リード・マラー展開の (論理記号, 回路の記法) の (LaTeX, エンジンの文字列)
pub fn anf_texts(monos: &[u16], vars: &[String]) -> ((String, String), (String, String)) {
    let n = vars.len();
    if monos.is_empty() {
        return (("\\bot".into(), "⊥".into()), ("0".into(), "0".into()));
    }
    let long = vars.iter().any(|v| v.chars().count() > 1);
    let (mut lt, mut lg, mut ct, mut cg) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for &t in monos {
        let ks: Vec<usize> = (0..n).filter(|&k| t & bit(n, k) != 0).collect();
        if ks.is_empty() {
            lt.push("\\top".to_string());
            lg.push("⊤".to_string());
            ct.push("1".to_string());
            cg.push("1".to_string());
            continue;
        }
        let names: Vec<String> = ks.iter().map(|&k| name_latex(&vars[k])).collect();
        let raw: Vec<String> = ks.iter().map(|&k| vars[k].clone()).collect();
        if ks.len() == 1 {
            lt.push(names[0].clone());
            lg.push(raw[0].clone());
        } else {
            lt.push(format!("\\left({}\\right)", names.join("\\land ")));
            lg.push(format!("({})", raw.join("∧")));
        }
        ct.push(names.join(if long { "\\cdot " } else { "" }));
        cg.push(raw.join("*"));
    }
    ((lt.join("\\oplus "), lg.join("⊕")), (ct.join("\\oplus "), cg.join("⊕")))
}

/// ブール微分の (真の組, ドントケアの組)
pub fn derivative(n: usize, on: &[u16], dc: &[u16], k: usize) -> (Vec<u16>, Vec<u16>) {
    let b = bit(n, k);
    let (mut d_on, mut d_dc) = (Vec::new(), Vec::new());
    for m in 0..(1u32 << n) as u16 {
        let (m1, m0) = (m | b, m & !b);
        if dc.binary_search(&m1).is_ok() || dc.binary_search(&m0).is_ok() {
            d_dc.push(m);
        } else if on.binary_search(&m1).is_ok() != on.binary_search(&m0).is_ok() {
            d_on.push(m);
        }
    }
    (d_on, d_dc)
}

/// 変数 k を c に固定した関数（ほかの変数の関数として、全部の組で）の (真, ドントケア)
fn cofactor(n: usize, on: &[u16], dc: &[u16], k: usize, c: bool) -> (Vec<u16>, Vec<u16>) {
    let b = bit(n, k);
    let fix = |m: u16| if c { m | b } else { m & !b };
    let on2 = (0..(1u32 << n) as u16).filter(|&m| on.binary_search(&fix(m)).is_ok()).collect();
    let dc2 = (0..(1u32 << n) as u16).filter(|&m| dc.binary_search(&fix(m)).is_ok()).collect();
    (on2, dc2)
}

/// シャノン展開の式の木 $\overline{x}\,F_0 + x\,F_1$（余因子は最小積和形）
pub fn shannon(n: usize, on: &[u16], dc: &[u16], k: usize, limit: u64) -> Option<Ex> {
    let mut terms = Vec::new();
    for c in [false, true] {
        let (o, d) = cofactor(n, on, dc, k, c);
        let f = sop(&minimize_with_dc(n, &o, &d, limit)?);
        match f {
            Ex::Const(false) => {}
            Ex::Const(true) => terms.push(Ex::Lit(k, c)),
            e => terms.push(Ex::And(vec![Ex::Lit(k, c), e])),
        }
    }
    Some(match terms.len() {
        0 => Ex::Const(false),
        1 => terms.pop().unwrap_or(Ex::Const(false)),
        _ => Ex::Or(terms),
    })
}

/// 性質の行（名前, 成り立つか, 説明・反例）
pub type Prop = (&'static str, bool, String);

/// 組 m の変数の値（A=1, B=0）
fn assignment(m: u16, vars: &[String]) -> String {
    let n = vars.len();
    vars.iter().enumerate().map(|(k, v)| format!("{}={}", v, u8::from(m & bit(n, k) != 0))).collect::<Vec<_>>().join(", ")
}

/// 判定とポストの 5 性質（ドントケアは 0 として）
pub fn properties(vars: &[String], on: &[u16]) -> Vec<Prop> {
    let n = vars.len();
    let size = 1u32 << n;
    let full = (size - 1) as u16;
    let f = |m: u16| on.binary_search(&m).is_ok();
    let mut out: Vec<Prop> = Vec::new();
    out.push(("恒真（トートロジー）", on.len() as u32 == size, if on.len() as u32 == size { "全部の組で 1".into() } else { format!("{} で 0", assignment((0..size as u16).find(|&m| !f(m)).unwrap_or(0), vars)) }));
    out.push(("充足可能", !on.is_empty(), on.first().map_or("どの組でも 0（恒偽）".into(), |&m| format!("{} で 1", assignment(m, vars)))));
    out.push(("真の組の数", true, format!("{} / {}", on.len(), size)));
    let zero = !f(0);
    out.push(("0 を保つ", zero, format!("F(0,…,0) = {}", u8::from(!zero))));
    let one = f(full);
    out.push(("1 を保つ", one, format!("F(1,…,1) = {}", u8::from(one))));
    let sd = (0..size as u16).find(|&m| f(m) == f(full ^ m));
    out.push(("自己双対", sd.is_none(), sd.map_or("どの組でも、全部の変数を反転すると値も反転する".into(), |m| format!("{} と、その反転で値が同じ", assignment(m, vars)))));
    // 単調: m ⊂ m' で F(m) = 1・F(m') = 0 の組（1 ビットだけ違う組で調べれば十分）
    let mono = (0..size as u16).find_map(|m| (0..n).map(|k| bit(n, k)).find(|&b| m & b == 0 && f(m) && !f(m | b)).map(|b| (m, m | b)));
    out.push(("単調", mono.is_none(), mono.map_or("変数を 0 から 1 にして値が 1 から 0 になる所が無い".into(), |(a, b)| format!("{} で 1、{} で 0", assignment(a, vars), assignment(b, vars)))));
    let monos = anf(n, on);
    let lin = monos.iter().all(|t| t.count_ones() <= 1);
    out.push(("線形", lin, if lin { "リード・マラー展開が 1 次以下".into() } else { "リード・マラー展開に 2 次以上の項がある".into() }));
    let sheffer = !zero && !one && sd.is_some() && mono.is_some() && !lin;
    out.push(("シェファー関数（これだけで完全）", sheffer, if sheffer { "5 つの性質をどれも持たない（ポストの完全性定理）".into() } else { "5 つの性質のどれかを持つので、これだけでは全部の関数を作れない".into() }));
    out
}

/// 変数ごとのブール微分と、シャノン展開。((変数の LaTeX, 論理記号の LaTeX, 回路の記法の LaTeX), …)
pub fn derivatives_and_expansions(vars: &[String], on: &[u16], dc: &[u16], limit: u64) -> (Vec<(String, String, String)>, Vec<(String, String, String)>) {
    let n = vars.len();
    let mut derivs = Vec::new();
    let mut expansions = Vec::new();
    for k in 0..n {
        let (d_on, d_dc) = derivative(n, on, dc, k);
        if let Some(d) = minimize_with_dc(n, &d_on, &d_dc, limit) {
            let e = sop(&d);
            derivs.push((name_latex(&vars[k]), render(&e, vars, Notation::Logic).0, render(&e, vars, Notation::Circuit).0));
        }
        if let Some(e) = shannon(n, on, dc, k, limit) {
            // 照らし合わせ: ドントケアでない組で元と同じ
            if (0..(1u32 << n) as u16).all(|m| dc.binary_search(&m).is_ok() || e.value(n, m) == on.binary_search(&m).is_ok()) {
                expansions.push((name_latex(&vars[k]), render(&e, vars, Notation::Logic).0, render(&e, vars, Notation::Circuit).0));
            }
        }
    }
    (derivs, expansions)
}

/// 静的ハザード（BL5）: 1 ビットだけ違う 2 つの組がどちらも `on`（ドントケアでない）なのに、両方を覆う項が `terms` に無い組の対。
/// 積和形の静的 1 ハザード（`on` = 真の組、`terms` = 最小積和形の項）と、和積形の静的 0 ハザード（`on` = 偽の組、`terms` = ¬F の最小積和形の項）の両方に使う
pub fn static_hazards(n: usize, on: &[u16], terms: &[super::boolean::Implicant]) -> Vec<(u16, u16)> {
    let covers = |t: &super::boolean::Implicant, m: u16| m & !t.mask == t.bits;
    let mut out = Vec::new();
    for &a in on {
        for k in 0..n {
            let b = a | bit(n, k);
            if b == a || on.binary_search(&b).is_err() {
                continue;
            }
            if !terms.iter().any(|t| covers(t, a) && covers(t, b)) {
                out.push((a, b));
            }
        }
    }
    out
}

/// ハザードの無い積和形: 最小積和形に、ハザードの対を両方覆う主項（合意項。文字のいちばん少ないもの）を足す
pub fn hazard_free(n: usize, on: &[u16], dc: &[u16], min: &super::boolean::Dnf) -> super::boolean::Dnf {
    let mut all: Vec<u16> = on.iter().chain(dc).copied().collect();
    all.sort_unstable();
    all.dedup();
    let primes = super::boolean::prime_implicants(n, &all);
    let covers = |t: &super::boolean::Implicant, m: u16| m & !t.mask == t.bits;
    let mut terms = min.terms.clone();
    for (a, b) in static_hazards(n, on, &min.terms) {
        if terms.iter().any(|t| covers(t, a) && covers(t, b)) {
            continue;
        }
        if let Some(p) = primes.iter().filter(|p| covers(p, a) && covers(p, b)).min_by_key(|p| n as u32 - p.mask.count_ones()) {
            terms.push(*p);
        }
    }
    let mut d = super::boolean::Dnf { n, terms };
    d.terms.sort_by_key(|t| (n as u32 - t.mask.count_ones(), super::boolean::order_key_vec(n, t)));
    d
}
