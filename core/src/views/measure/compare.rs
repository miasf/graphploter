//! 測度どうしの関係（文書 41 の CG1）: 絶対連続 $\nu\ll\mu$（`@ll((nu),(mu))`）・互いに特異 $\nu\perp\mu$（`nu ⟂ mu`）・密度
//! $\frac{d\nu}{d\mu}$（`@rnd(nu,mu)`・`@rnd(nu,mu,x)`）・ルベーグ分解（`{nu}_(ac)`・`{nu}_(s)`・`{nu}_(pp)`・`{nu}_(sc)`）。
//!
//! 両方を、点の重み・密度・自己相似な部分に分けて（[`split`]。同じ点の重みと、重なる密度は先に足す）、部分ごとに比べる:
//!
//! - 点の重み: $\nu(\{a\})\ne0$ なのに $\mu(\{a\})=0$ の点があれば、$\ll$ でない。両方に重みのある点があれば、$\perp$ でない
//! - 密度: 数直線を、両方の密度の式が変わらない区間に分けて、恒等的に 0 か・0 でないかを式から決める
//! - 自己相似な部分は、密度・点の重みとは互いに特異。写しが同じなら重みで決まり、違う写しどうしは決めない
//!
//! 「長さ 0 の集合は無視してよい」は使わない。決められないものは、真とも偽とも言わずに断る

use super::exprs::{self, add, div, mul, num, sub, var};
use super::jordan;
use super::mass::{Kind, Measure, Meter, Part, LISTED};
use super::selfsimilar::{self, Fold};
use super::{set_of, short, shown};
use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::line_set::signs::{Sign, Solver};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::Scene;
use crate::views::darboux::shape::shape;
use crate::views::{Row, Shaped};

const FAR: f64 = crate::line_set::image::FAR;

/// 部分ごとに分けた測度（数直線）
struct Split {
    /// 点と重み（同じ点は足してある。重み 0 は除いた）
    atoms: Vec<(Expr, Expr)>,
    /// 番号の終わらない点の列・数える測度
    endless: Vec<Part>,
    /// 密度の和（無ければ 0。展開した x の式）
    dense: Expr,
    fractal: Vec<Part>,
}

const ONLY: &str = "この測度は、点の重みと密度に分けられないので、まだ比べられません";

/// 集合 `s` の上だけで `e`、ほかで 0
fn within(e: Expr, s: Option<&SetE>) -> Expr {
    let Some(s) = s else { return e };
    let case = |args: Vec<Expr>| Expr::Op { op: "case".into(), args };
    Expr::Op { op: "cases".into(), args: vec![case(vec![e, Expr::Cond(Box::new(Formula::In(var("x"), s.clone())))]), case(vec![num(0.0)])] }
}

fn split(x: &mut Expander, m: &Measure) -> Result<Split, String> {
    if m.dim() > 1 {
        return Err("測度の比べ方（≪・⊥・密度）は、数直線の測度どうしだけ使えます".into());
    }
    let mut out = Split { atoms: Vec::new(), endless: Vec::new(), dense: num(0.0), fractal: Vec::new() };
    let mut points = Vec::new();
    let mut terms = Vec::new();
    let mut todo = jordan::lowered(x, m)?.parts;
    todo.iter().for_each(|p| super::note_sliders(&p.scale, x.params));
    todo.reverse();
    while let Some(p) = todo.pop() {
        match &p.kind {
            Kind::Density(g) => terms.push(within(mul(p.scale.clone(), g.clone()), p.on.as_ref())),
            Kind::Point(_) => points.push(p),
            Kind::Points { to: Some(to), from, .. } if to - from < LISTED * 64 => points.push(p),
            Kind::Points { .. } => out.endless.push(p),
            Kind::Count => match p.on.as_ref().and_then(|s| crate::relation::enumerate(&super::sets::opened(s, x.params), x.params)) {
                Some(list) => {
                    for at in list.iter().filter_map(|v| v.first()) {
                        points.push(Part { scale: p.scale.clone(), kind: Kind::Point(vec![super::lebesgue::exactly(*at)]), dim: 1, on: None });
                    }
                }
                None => out.endless.push(p),
            },
            Kind::Cdf { ends, size, .. } => {
                let own = super::lebesgue::steps::of_cdf(&mut Meter { x }, ends, size, &SetE::Numbers('ℝ'))?;
                for q in own {
                    let q = if let Some(on) = &p.on { q.within(on) } else { q };
                    todo.push(Part { scale: mul(p.scale.clone(), q.scale.clone()), ..q });
                }
            }
            Kind::Similar { maps, weight, .. } => match selfsimilar::plain(maps, weight, x.params)? {
                Some(q) => {
                    let q = if let Some(on) = &p.on { q.within(on) } else { q };
                    todo.push(Part { scale: mul(p.scale.clone(), q.scale.clone()), ..q });
                }
                None if p.on.is_none() && !weight.uses_var("x") => out.fractal.push(p),
                None => return Err(format!("{ONLY}（自己相似な測度に、関数を掛けたもの・制限したもの）")),
            },
            _ => return Err(ONLY.into()),
        }
    }
    for (at, w) in jordan::gathered(x, &points)? {
        out.atoms.push((at, w));
    }
    out.dense = x.scalar(&exprs::total(terms))?;
    if out.dense.uses_var("y") || out.dense.uses_var("z") {
        return Err("測度の比べ方（≪・⊥・密度）は、数直線の測度どうしだけ使えます".into());
    }
    Ok(out)
}

/// 2 つの密度の式がどちらも変わらない区間と、その中で 0 でないか
struct Piece {
    a: f64,
    b: f64,
    nonzero: [bool; 2],
}

/// 区間の中で、式が恒等的に 0 か。決められなければ誤り
fn vanishes(e: &Expr, a: f64, b: f64, params: &Params) -> Result<bool, String> {
    if !e.uses_var("x") {
        return match crate::belongs::order(e, &num(0.0), params) {
            Some(s) => Ok(s == 0),
            None => Err("数値では決められません（密度が 0 か）".into()),
        };
    }
    if exprs::is_zero(e, "x", params) {
        return Ok(true);
    }
    let finite = |v: f64| if v.abs() < FAR { v.abs() } else { 0.0 };
    let mut s = Solver::new("x", params, 10.0_f64.max(2.0 * finite(a)).max(2.0 * finite(b)));
    s.near = 32.0_f64.max(s.size);
    // 符号の決まる所が 1 つでもあれば、0 ではない。解析的な式なので、そのとき 0 になるのは離れた点だけ
    if s.signs(e, a, b).gaps.iter().any(|g| matches!(g, Sign::Pos | Sign::Neg)) {
        return Ok(false);
    }
    Err(format!("数値では決められません（区間 ({}, {}) で、密度が 0 か）", short(a), short(b)))
}

fn pieces(x: &Expander, dense: [&Expr; 2]) -> Result<Vec<Piece>, String> {
    let mut shapes = Vec::new();
    for e in dense {
        super::note_sliders(e, x.params);
        let s = shape(e, "x", x.params, -FAR, FAR)?;
        if !s.complete() {
            return Err("密度の式を、変わらない区間に分けきれないので、比べられません".into());
        }
        shapes.push(s);
    }
    let mut xs: Vec<f64> = shapes.iter().flat_map(|s| s.gaps.iter().flat_map(|g| [g.a, g.b])).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * (1.0 + b.abs()));
    let mut out = Vec::new();
    for w in xs.windows(2) {
        let mid = 0.5 * w[0] + 0.5 * w[1];
        let mut nonzero = [false; 2];
        for (k, s) in shapes.iter().enumerate() {
            if let Some(g) = s.gaps.iter().find(|g| g.a <= mid && mid <= g.b) {
                nonzero[k] = !vanishes(&g.e, w[0], w[1], x.params)?;
            }
        }
        out.push(Piece { a: w[0], b: w[1], nonzero });
    }
    Ok(out)
}

/// 自己相似な部分どうしの関係
enum Kin {
    Same,
    Apart,
    Unknown,
}

fn kin(a: &[Fold], b: &[Fold], params: &Params) -> Result<Kin, String> {
    let ((p, sure), (q, also)) = (selfsimilar::system(a, params)?, selfsimilar::system(b, params)?);
    if !(sure && also) {
        return Ok(Kin::Unknown);
    }
    let sorted = |s: &crate::selfsimilar::System| {
        let mut v: Vec<_> = s.maps.iter().map(|m| (m.b.clone(), m.r.clone(), m.p.clone())).collect();
        v.sort();
        v
    };
    let (p1, q1) = (sorted(&p), sorted(&q));
    Ok(if p1 == q1 {
        Kin::Same
    } else if p.apart() && p1.iter().zip(&q1).all(|(a, b)| a.0 == b.0 && a.1 == b.1) && p1.len() == q1.len() {
        // 同じ写しで重みだけが違う: 大数の法則から、桁の割合の違う所にのる
        Kin::Apart
    } else if p.hull.1 < q.hull.0 || q.hull.1 < p.hull.0 {
        Kin::Apart
    } else {
        Kin::Unknown
    })
}

fn folds(p: &Part) -> &[Fold] {
    if let Kind::Similar { maps, .. } = &p.kind { maps } else { &[] }
}

/// 点 1 つの大きさ
fn at_point(x: &mut Expander, m: &Measure, at: &Expr) -> Result<f64, String> {
    let v = (Meter { x }).measure(m, &SetE::Finite(vec![at.clone()]))?.value;
    Ok(if v.abs() < 1e-14 { 0.0 } else { v })
}

fn place(x: &Expander, at: &Expr) -> String {
    exprs::value(at, x.params).map_or("?".into(), short)
}

/// 番号の列の、k 番目の点と重み（制限の外なら重み無し）
fn term(x: &mut Expander, p: &Part, k: i64) -> Result<Option<(Expr, f64)>, String> {
    let Kind::Points { n, from, weight, at, .. } = &p.kind else { return Ok(None) };
    let k = num((from + k) as f64);
    let at = exprs::put(&at[0], n, &k);
    if let Some(on) = &p.on {
        if !(Meter { x }).inside(std::slice::from_ref(&at), on)? {
            return Ok(None);
        }
    }
    let w = exprs::value(&mul(p.scale.clone(), exprs::put(weight, n, &k)), x.params).ok_or("点の重みは、数にしてください")?;
    Ok((w != 0.0).then_some((at, w)))
}

/// すべての点に重みのある、数える測度の部分があるか（0 でない集合は、どれも 0 でない）
fn counts(s: &Split) -> bool {
    s.endless.iter().any(|p| matches!(p.kind, Kind::Count) && p.on.is_none())
}

/// 番号の列どうしが、同じ点の列か
fn same_list(p: &Part, q: &Part) -> bool {
    match (&p.kind, &q.kind) {
        (Kind::Points { n, from, to, at, .. }, Kind::Points { n: m, from: from2, to: to2, at: at2, .. }) => {
            from2 <= from && (to2.is_none() || to.zip(*to2).is_some_and(|(a, b)| a <= b)) && q.on.is_none() && exprs::put(&at[0], n, &var("k")) == exprs::put(&at2[0], m, &var("k"))
        }
        _ => false,
    }
}

/// 番号の列の重みが、どの番号でも 0 でない形か（0 でない数 × 正の数の累乗・その逆数）
fn never_zero(p: &Part, params: &Params) -> bool {
    fn full(e: &Expr, n: &str, params: &Params) -> bool {
        if !e.uses_var(n) {
            return exprs::value(e, params).is_some_and(|v| v != 0.0);
        }
        match e {
            Expr::Neg(a) => full(a, n, params),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => full(a, n, params) && full(b, n, params),
            Expr::Bin(BinOp::Pow, a, _) => !a.uses_var(n) && exprs::value(a, params).is_some_and(|v| v > 0.0),
            Expr::Call(Func::Exp, _) => true,
            _ => false,
        }
    }
    match &p.kind {
        Kind::Points { n, weight, .. } => full(weight, n, params) && full(&p.scale, n, params),
        _ => false,
    }
}

/// 比べた答え: 真か、理由の文
struct Verdict {
    holds: bool,
    why: String,
}

const NAMES: [&str; 2] = ["ν", "μ"];

/// $\nu\ll\mu$
fn dominated(x: &mut Expander, nu: &Measure, mu: &Measure, names: [&str; 2]) -> Result<Verdict, String> {
    let [n, m] = names;
    let (a, b) = (split(x, nu)?, split(x, mu)?);
    if counts(&b) {
        return Ok(Verdict { holds: true, why: format!("{m} は数える測度なので、{m} で 0 になるのは空集合だけ") });
    }
    let no = |why: String| Ok(Verdict { holds: false, why });
    // 重みのある点で、もう片方の重みが 0
    for (at, w) in &a.atoms {
        if at_point(x, mu, at)? == 0.0 {
            return no(format!("点 x = {} は、{m} で測ると 0、{n} で測ると {}", place(x, at), exprs::value(w, x.params).map_or("0 でない".into(), short)));
        }
    }
    if counts(&a) {
        // すべての点に重みがある: μ の重みの無い点を探す
        for k in 0..LISTED {
            let at = add(num(k as f64), div(num(1.0), num(7.0)));
            if at_point(x, mu, &at)? == 0.0 {
                return no(format!("点 x = {} は、{m} で測ると 0、{n} で測ると 1", place(x, &at)));
            }
        }
        return Err(ONLY.into());
    }
    for p in &a.endless {
        for k in 0..LISTED {
            if let Some((at, w)) = term(x, p, k)? {
                if at_point(x, mu, &at)? == 0.0 {
                    return no(format!("点 x = {} は、{m} で測ると 0、{n} で測ると {}", place(x, &at), short(w)));
                }
            }
        }
        if !b.endless.iter().any(|q| same_list(p, q) && never_zero(q, x.params)) {
            return Err(format!("番号の終わらない点の重みの全部で {m} が 0 でないかを、決められません（初めの {LISTED} 個では 0 でない）"));
        }
    }
    let list = pieces(x, [&a.dense, &b.dense])?;
    if let Some(p) = list.iter().find(|p| p.nonzero[0] && !p.nonzero[1]) {
        let why = if b.atoms.is_empty() && b.endless.is_empty() && b.fractal.is_empty() { String::new() } else { format!("（{m} の重みのある、長さ 0 の所は除く）") };
        return no(format!("区間 ({}, {}) は{why}、{m} で測ると 0、{n} で測ると 0 でない", far(p.a), far(p.b)));
    }
    for p in &a.fractal {
        let mut found = false;
        let mut open = false;
        for q in &b.fractal {
            match kin(folds(p), folds(q), x.params)? {
                Kin::Same => found = true,
                Kin::Unknown => open = true,
                Kin::Apart => {}
            }
        }
        if !found && open {
            return Err("写しの違う自己相似な測度どうしの関係は、決められません".into());
        }
        if !found {
            return no(format!("{n} の自己相似な部分は長さ 0 の集合に集中していて、そこは {m} で測ると 0"));
        }
    }
    Ok(Verdict { holds: true, why: format!("{m} で測って 0 の集合は、{n} で測っても 0（点の重みと密度を、部分ごとに比べた）") })
}

fn far(v: f64) -> String {
    if v.abs() < FAR { short(v) } else if v > 0.0 { "∞".into() } else { "−∞".into() }
}

/// $\nu\perp\mu$
fn singular(x: &mut Expander, nu: &Measure, mu: &Measure, names: [&str; 2]) -> Result<Verdict, String> {
    let [n, m] = names;
    let (a, b) = (split(x, nu)?, split(x, mu)?);
    let no = |why: String| Ok(Verdict { holds: false, why });
    let both = |x: &Expander, at: &Expr| format!("点 x = {} は、{n} でも {m} でも 0 でない", place(x, at));
    for (at, _) in &a.atoms {
        if at_point(x, mu, at)? != 0.0 {
            return no(both(x, at));
        }
    }
    for (at, _) in &b.atoms {
        if at_point(x, nu, at)? != 0.0 {
            return no(both(x, at));
        }
    }
    for (p, other) in a.endless.iter().map(|p| (p, mu)).chain(b.endless.iter().map(|p| (p, nu))) {
        for k in 0..LISTED {
            if let Some((at, _)) = term(x, p, k)? {
                if at_point(x, other, &at)? != 0.0 {
                    return no(both(x, &at));
                }
            }
        }
    }
    let pair = pieces(x, [&a.dense, &b.dense])?;
    if let Some(p) = pair.iter().find(|p| p.nonzero[0] && p.nonzero[1]) {
        return no(format!("区間 ({}, {}) では、どちらの密度も 0 でない", far(p.a), far(p.b)));
    }
    // 数える測度は、空でない集合を 0 と測らない
    let nothing = |s: &Split, k: usize| s.atoms.is_empty() && s.endless.is_empty() && s.fractal.is_empty() && !pair.iter().any(|p| p.nonzero[k]);
    if counts(&a) && !nothing(&b, 1) || counts(&b) && !nothing(&a, 0) {
        return no(format!("数え上げ測度で 0 になるのは空集合だけなので、{n} と {m} は互いに特異でない"));
    }
    if !a.endless.is_empty() && !b.endless.is_empty() {
        return Err("番号の終わらない点の列どうしに、同じ点が無いかを決められません".into());
    }
    for p in &a.fractal {
        for q in &b.fractal {
            match kin(folds(p), folds(q), x.params)? {
                Kin::Same => return no("同じ自己相似な部分を持つ".into()),
                Kin::Unknown => return Err("写しの違う自己相似な測度どうしの関係は、決められません".into()),
                Kin::Apart => {}
            }
        }
    }
    Ok(Verdict { holds: true, why: format!("{n} と {m} がそれぞれ集中する集合を、交わらないように取れる（重みのある点・密度が 0 でない区間に、共通の所が無い）") })
}

/// 密度 $\frac{d\nu}{d\mu}$ の式（変数 x）
fn density(x: &mut Expander, nu: &Measure, mu: &Measure, names: [&str; 2]) -> Result<Expr, String> {
    let v = dominated(x, nu, mu, names)?;
    if !v.holds {
        return Err(format!("{0} は {1} に対して絶対連続でない（{0} ≪ {1} が成り立たない）ので、密度 d{0}/d{1} はありません: {2}", names[0], names[1], v.why));
    }
    let (a, b) = (split(x, nu)?, split(x, mu)?);
    let mut cases = Vec::new();
    let eq = |at: &Expr| Expr::Neg(Box::new(exprs::call(Func::Abs, sub(var("x"), at.clone()))));
    if counts(&b) {
        // 数える測度では、点の重みそのもの
        if a.dense != num(0.0) || !a.fractal.is_empty() || !a.endless.is_empty() || !b.atoms.is_empty() || b.endless.len() > 1 {
            return Err("この密度の式は、まだ書けません".into());
        }
        for (at, w) in &a.atoms {
            cases.extend([num(1.0), num(0.0), eq(at), div(w.clone(), b.endless[0].scale.clone())]);
        }
        cases.extend([num(0.0), num(0.0), num(0.0)]);
        return Ok(Expr::Call(Func::Piece, cases));
    }
    if !a.endless.is_empty() || !b.endless.is_empty() {
        return Err("番号の終わらない点の重みのある測度の密度の式は、まだ書けません".into());
    }
    for (at, w) in &b.atoms {
        let own = exprs::total(a.atoms.iter().filter(|(p, _)| place(x, p) == place(x, at)).filter(|(p, _)| crate::belongs::order(p, at, x.params) == Some(0)).map(|(_, w)| w.clone()).collect());
        cases.extend([num(1.0), num(0.0), eq(at), div(own, w.clone())]);
    }
    if !b.fractal.is_empty() {
        // 自己相似な部分は、長さ 0 の所の上なので、x の 1 つの式にならない。全体が同じ倍率のときだけ
        return whole_ratio(x, &a, &b).ok_or_else(|| "自己相似な部分のある測度の密度は、全体が同じ倍率のときだけ式にできます".to_string());
    }
    // μ の密度が 0 の所では 0 と決める（μ で測って 0 の所なので、どう決めても同じ）
    let ratio = if b.dense == num(0.0) {
        num(0.0)
    } else {
        let g = div(a.dense.clone(), b.dense.clone());
        let same = crate::diff::sub(a.dense.clone(), b.dense.clone()) == num(0.0) || a.dense == b.dense;
        let away = pieces(x, [&a.dense, &b.dense])?.iter().all(|p| p.nonzero[1]);
        let g = if same { num(1.0) } else { g };
        if away { g } else { Expr::Call(Func::Piece, vec![num(1.0), num(1.0), exprs::call(Func::Abs, b.dense.clone()), g, num(0.0), num(0.0), num(0.0)]) }
    };
    if cases.is_empty() {
        return Ok(ratio);
    }
    cases.extend([num(0.0), num(0.0), ratio]);
    Ok(Expr::Call(Func::Piece, cases))
}

/// 全部の部分が同じ倍率なら、その数
fn whole_ratio(x: &mut Expander, a: &Split, b: &Split) -> Option<Expr> {
    if a.fractal.len() != b.fractal.len() || a.atoms.len() != b.atoms.len() || b.fractal.len() != 1 {
        return None;
    }
    let c = div(a.fractal[0].scale.clone(), b.fractal[0].scale.clone());
    let same = |x: &Expander, p: &Expr, q: &Expr| crate::belongs::order(p, &mul(c.clone(), q.clone()), x.params) == Some(0);
    let atoms = a.atoms.iter().all(|(p, w)| b.atoms.iter().any(|(q, v)| crate::belongs::order(p, q, x.params) == Some(0) && same(x, w, v)));
    let rest = sub(a.dense.clone(), mul(c.clone(), b.dense.clone()));
    let flat = pieces(x, [&rest, &num(0.0)]).ok()?.iter().all(|p| !p.nonzero[0]);
    (atoms && flat).then_some(c)
}

// ---------------------------------------------------------------------------
// ルベーグ分解の部分
// ---------------------------------------------------------------------------

/// 添字 `ac`・`s`・`pp`・`sc`（字句が 1 文字ずつに分けても）
pub(super) fn part_name(index: &Expr) -> Option<&'static str> {
    fn letters(e: &Expr) -> Option<String> {
        match e {
            Expr::Var(v) => Some(v.clone()),
            Expr::Bin(BinOp::Mul, a, b) => Some(letters(a)? + &letters(b)?),
            _ => None,
        }
    }
    let name = letters(index)?;
    ["ac", "s", "pp", "sc"].into_iter().find(|n| *n == name).filter(|n| !n.chars().any(|c| crate::expand::is_slider(&c.to_string())))
}

/// 長さについての、絶対連続な部分（`ac`）・特異な部分（`s`）・点の重み（`pp`）・点の重みの無い特異な部分（`sc`）
pub(super) fn part(x: &mut Expander, m: &Measure, which: &str) -> Result<Measure, String> {
    let s = split(x, m)?;
    let mut parts = Vec::new();
    if which == "ac" && s.dense != num(0.0) {
        parts.push(Part::new(Kind::Density(s.dense), 1));
    }
    if matches!(which, "s" | "pp") {
        parts.extend(s.atoms.into_iter().map(|(at, scale)| Part { scale, kind: Kind::Point(vec![at]), dim: 1, on: None }));
        if s.endless.iter().any(|p| matches!(p.kind, Kind::Count)) {
            return Err("数える測度は、有限の測度の和に分けられないので、ルベーグ分解できません".into());
        }
        parts.extend(s.endless);
    }
    if matches!(which, "s" | "sc") {
        parts.extend(s.fractal);
    }
    Ok(Measure { parts, assumed: None })
}

/// 分解を 1 行で
fn told(x: &mut Expander, m: &Measure, name: &str) -> Option<String> {
    let s = split(x, m).ok()?;
    let mut out = Vec::new();
    if s.dense != num(0.0) {
        out.push("密度の部分（長さについて絶対連続）".to_string());
    }
    if !s.atoms.is_empty() {
        let list: Vec<String> = s.atoms.iter().take(4).map(|(at, w)| format!("x = {} に {}", place(x, at), exprs::value(w, x.params).map_or("?".into(), short))).collect();
        out.push(format!("点の重み（{}{}）", list.join("・"), if s.atoms.len() > 4 { " など" } else { "" }));
    }
    if !s.endless.is_empty() {
        out.push("終わりの無い点の重み".into());
    }
    if !s.fractal.is_empty() {
        out.push("密度も点の重みも無い特異な部分".into());
    }
    (!out.is_empty()).then(|| format!("{name} の分け方: {}", out.join("＋")))
}

// ---------------------------------------------------------------------------
// 行と命令
// ---------------------------------------------------------------------------

/// 否定の行 `¬(@ll(…))`（$\nu\not\ll\mu$）なら、中の文
fn denied(text: &str) -> Option<&str> {
    text.trim().strip_prefix('¬').map(|t| t.trim()).and_then(|t| t.strip_prefix('(')?.strip_suffix(')'))
}

/// 行 `@ll((nu),(mu))`・`nu ⟂ mu` の左右の文と、≪ か
fn sides(text: &str) -> Option<([String; 2], bool)> {
    if let Some(inner) = text.trim().strip_prefix("@ll(").and_then(|t| t.strip_suffix(')')) {
        let v = crate::views::split_outside(inner, ',')?;
        let [a, b] = v.as_slice() else { return None };
        return Some(([a.text.clone(), b.text.clone()], true));
    }
    let (a, b) = text.split_once('⟂')?;
    (!b.contains('⟂') && !text.contains(['=', '<', '>', ','])).then(|| ([a.trim().into(), b.trim().into()], false))
}

/// 測度どうしの関係の行か（`landau.rs` の $f\ll g$ と見分ける）
pub(crate) fn relates(text: &str, params: &Params) -> bool {
    let text = denied(text).unwrap_or(text).trim();
    if !text.contains('⟂') && !text.starts_with("@ll(") {
        return false;
    }
    let Some((both, _)) = sides(text) else { return false };
    let defs = crate::expand::current_defs();
    let x = Expander::new(&defs, params);
    both.iter().all(|t| crate::parser::parse_with(t, &crate::expand::names()).is_ok_and(|e| super::read::is_measure(&x, &e)))
}

/// 画面に出す、測度の式の名前
pub(super) fn title(e: &Expr, other: &str) -> String {
    match e {
        Expr::Var(n) => shown(n),
        Expr::Index { name, index } => format!("{}_{}", shown(name), part_name(index).unwrap_or("?")),
        _ => other.into(),
    }
}

/// 密度の等式の行 `@rnd(nu,mu,x)=2x`（$d\nu=2x\,d\mu$）の答え: $\mu$ で測って 0 の所を除いて等しいか
pub(super) fn density_row(row: &Row) -> Option<Result<Shaped, String>> {
    let text = row.source.trim();
    let (l, r) = text.split_once('=').filter(|(l, r)| l.trim_start().starts_with("@rnd(") && !r.contains(['=', '<', '>', '≤', '≥', '≠', '@', '∈', '⇔', '⇒', '∧', '∨']))?;
    let names = crate::expand::names();
    let (Ok(Expr::Op { op, args }), Ok(f)) = (crate::parser::parse_with(l.trim(), &names), crate::parser::parse_with(r.trim(), &names)) else { return None };
    let [nu, mu, Expr::Var(at)] = args.as_slice() else { return None };
    if op != "rnd" || !matches!(at.as_str(), "x" | "t") || row.params.contains_key(at) {
        return None;
    }
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if used.iter().any(|v| v != at && crate::equation::coord_index(v).is_some()) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    if !super::read::is_measure(&x, nu) || !super::read::is_measure(&x, mu) {
        return None;
    }
    let mut go = || -> Result<Shaped, String> {
        let (n, m) = (super::measure_value(&mut x, nu)?, super::measure_value(&mut x, mu)?);
        if let Some(n) = [&n, &m].into_iter().find_map(|m| m.assumed.as_ref()) {
            return Err(format!("測度 {n} を決める行がありません（{n} = 2λ + 3δ_1 のような行を足してください。長さなら λ と書きます）"));
        }
        let names = [title(nu, "左の測度"), title(mu, "右の測度")];
        let say = |holds: bool, why: String| {
            let answer = if holds { "成り立つ（真）" } else { "成り立たない（偽）" };
            let mut s = Scene::new(format!("{answer}。{why}"));
            s.note(format!("{} で測度 0 の集合を除いて、密度 d{}/d{} と比べました", names[1], names[0], names[1]));
            Ok(Shaped::Scene(s))
        };
        let v = dominated(&mut x, &n, &m, [&names[0], &names[1]])?;
        if !v.holds {
            return say(false, format!("{} は {} に対して絶対連続でないので、密度がありません: {}", names[0], names[1], v.why));
        }
        let f = x.scalar(&exprs::put(&f, at, &var("x")))?;
        let (a, b) = (split(&mut x, &n)?, split(&mut x, &m)?);
        if [&a, &b].iter().any(|s| !s.endless.is_empty() || !s.fractal.is_empty()) {
            return Err("番号の終わらない点の重みや、自己相似な部分のある測度の密度の等式は、まだ確かめられません".into());
        }
        let mut open = None;
        for (p, w) in &b.atoms {
            let own = exprs::total(a.atoms.iter().filter(|(q, _)| crate::belongs::order(q, p, row.params) == Some(0)).map(|(_, w)| w.clone()).collect());
            let here = place(&x, p);
            match crate::belongs::order(&div(own.clone(), w.clone()), &exprs::put(&f, "x", p), row.params) {
                Some(0) => {}
                Some(_) => {
                    let ratio = exprs::value(&div(own, w.clone()), row.params).map_or("?".into(), short);
                    return say(false, format!("点 {here} の重みの比は {ratio}、右辺は {}", exprs::value(&exprs::put(&f, "x", p), row.params).map_or("?".into(), short)));
                }
                None => open = Some(format!("点 {here} の重みの比と、右辺が等しいか、数値では決められません")),
            }
        }
        if b.dense != num(0.0) {
            let gap = sub(a.dense.clone(), mul(f.clone(), b.dense.clone()));
            for p in pieces(&x, [&b.dense, &gap])? {
                if p.nonzero != [true, true] {
                    continue;
                }
                // 違いの見える点（端のそばは避ける）
                let (lo, hi) = (p.a.max(-10.0).min(p.b), p.b.min(10.0).max(p.a));
                let mut xs: Vec<f64> = [0.5, 0.3, 0.7, 0.15, 0.85].iter().map(|k| lo + k * (hi - lo)).collect();
                xs.extend(xs.clone().iter().map(|v| v.round()).filter(|v| p.a < *v && *v < p.b).collect::<Vec<_>>());
                let (Some(own), Some(right)) = (exprs::values(&div(a.dense.clone(), b.dense.clone()), "x", &xs, row.params), exprs::values(&f, "x", &xs, row.params)) else { continue };
                let shown = (0..xs.len()).rev().find(|&k| own[k].is_finite() && (own[k] - right[k]).abs() > 1e-9 * (1.0 + own[k].abs()));
                let at = shown.map_or(String::new(), |k| format!("。x = {} で、密度は {}、右辺は {}", short(xs[k]), short(own[k]), short(right[k])));
                let range = match (p.a <= -FAR, p.b >= FAR) {
                    (true, true) => "数直線の全体".to_string(),
                    (true, false) => format!("区間 (−∞, {})", short(p.b)),
                    (false, true) => format!("区間 ({}, ∞)", short(p.a)),
                    _ => format!("区間 ({}, {})", short(p.a), short(p.b)),
                };
                return say(false, format!("{range}で違います{at}"));
            }
        }
        open.map_or_else(|| say(true, "密度が等しい".into()), Err)
    };
    Some(go())
}

/// 関係の行の答え
pub(super) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    if !relates(row.source, row.params) {
        return None;
    }
    let no = denied(row.source).is_some();
    let (both, less) = sides(denied(row.source).unwrap_or(row.source))?;
    let go = || -> Result<Shaped, String> {
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, row.params);
        let e = both.iter().map(|t| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
        let (nu, mu) = (super::measure_value(&mut x, &e[0])?, super::measure_value(&mut x, &e[1])?);
        let names = [title(&e[0], "左の測度"), title(&e[1], "右の測度")];
        // 決めていない ν・μ を長さと読んで、真偽を言わない
        if let Some(n) = [&nu, &mu].into_iter().find_map(|m| m.assumed.as_ref()) {
            return Err(format!("測度 {n} を決める行がありません（{n} = 2λ + 3δ_1 のような行を足してください。長さなら λ と書きます）"));
        }
        let pair = [names[0].as_str(), names[1].as_str()];
        let v = if less { dominated(&mut x, &nu, &mu, pair)? } else { singular(&mut x, &nu, &mu, pair)? };
        let answer = if v.holds != no { "成り立つ（真）" } else { "成り立たない（偽）" };
        let what = match (less, v.holds) {
            (true, true) => "絶対連続",
            (true, false) => "絶対連続でない",
            (false, true) => "互いに特異",
            (false, false) => "互いに特異でない",
        };
        let mut s = Scene::new(format!("{answer}。{what}: {}", v.why));
        for (m, name) in [(&nu, &names[0]), (&mu, &names[1])] {
            if let Some(t) = told(&mut x, m, name) {
                s.note(t);
            }
        }
        Ok(Shaped::Scene(s))
    };
    Some(go())
}

/// 密度 `@rnd(nu,mu)`（関数）・`@rnd(nu,mu,点)`（値）。両方が測度でなければ、今までの微分 $\frac{d\nu}{d\mu}$
pub(crate) fn rnd(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [nu, mu, at @ ..] = args else { return Err("内部エラー: 測度の密度の形".into()) };
    // 決めていない μ・ν は、測度でなくふつうの文字
    let own = |x: &mut Expander, e: &Expr| super::read::is_measure(x, e) && !(matches!(e, Expr::Var(n) if matches!(n.as_str(), "mu" | "nu")) && super::measure_value(x, e).is_ok_and(|m| m.assumed.is_some()));
    if !own(x, nu) || !own(x, mu) {
        let Expr::Var(v) = mu else { return Err("d/d の後には、変数か測度の名前を書いてください".into()) };
        let d = Expr::Binder { op: "diff".into(), var: v.clone(), args: Vec::new(), body: Box::new(nu.clone()) };
        return match at {
            [p] => x.val(&Expr::Op { op: "at".into(), args: vec![d, mu.clone(), p.clone()] }),
            _ => x.val(&d),
        };
    }
    let names = [title(nu, NAMES[0]), title(mu, NAMES[1])];
    let (n, m) = (super::measure_value(x, nu)?, super::measure_value(x, mu)?);
    let e = density(x, &n, &m, [&names[0], &names[1]])?;
    crate::expand::add_note(&format!("密度は、{0} で測度 0 の集合を除いて一意に定まる（重みのある点では重みの比、ほかは密度の比。{0} の無い所は 0 とした）", names[1]));
    match at {
        [p] => {
            let p = x.scalar(p)?;
            let e = exprs::put(&e, "x", &p);
            Ok(Val::S(crate::views::onesided::settled(&e, x.params).filter(|_| exprs::value(&p, x.params).is_some()).unwrap_or(e)))
        }
        _ => Ok(Val::Fn { arity: 1, body: exprs::put(&e, "x", &var(&crate::expand::arg_name(0))) }),
    }
}

/// 厳密値の道に渡す、点での密度の値
pub(super) fn exact_form(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    if args.len() != 3 || args.iter().any(|a| set_of(a).is_some()) {
        return None;
    }
    Some(match rnd(x, args) {
        Ok(Val::S(e)) => Ok(e),
        Ok(Val::Fn { .. }) => Err("関数です".into()),
        Err(e) => Err(e),
    })
}
