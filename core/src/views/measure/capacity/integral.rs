//! 足し算でない積分（文書 41 の CG8）: ショケ積分
//! $(C)\int_Xf\,d\nu=\int_0^\infty\nu(\{f\ge t\})\,dt+\int_{-\infty}^0(\nu(\{f\ge t\})-\nu(X))\,dt$ と、上限と最小の積分
//! $(S)\int_Xf\,d\nu=\sup_{t\ge0}\min(t,\nu(\{f\ge t\}))$。
//!
//! 高さ $t$ の軸を、$\nu(\{f\ge t\})$ が 1 つの式で書ける区間（[`Step`]）に分ける。有限集合なら段（値はそのまま足す）、数直線の関数なら
//! 層の大きさの式（`lebesgue/layers.rs`）を切れ目ごとに分けたもの。測度も同じ道で切り、$\int f\,d\mu$ の値を写さない

use super::super::exprs::{self, mul, num, sub, total, var};
use super::super::mass::{Kind, Mass, Measure, Meter};
use super::super::sets;
use super::super::{lebesgue, measure_value, set_of, short};
use super::{is_capacity, label_of, letter, of_name, order, Capacity, Check, Rule, CHOQUET, FAR, SUGENO};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::views::darboux::shape::{rises, shape};
use std::cmp::Ordering;

/// 高さの文字
pub(super) const HEIGHT: &str = "caplevel";
/// 点を 1 つずつ並べる数の目安（これより多ければ、時間を見ながら）
const MANY: usize = 4096;

/// どの積分か
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views::measure) enum Way {
    /// 層の高さで足す
    Choquet,
    /// 上限と最小
    Sugeno,
}

/// 高さの区間 1 つ
#[derive(Debug, Clone)]
pub(super) struct Step {
    pub lo: Mass,
    pub hi: Mass,
    /// この区間の中での $\nu(\{f\ge t\})$（$t$ は [`HEIGHT`]）
    pub size: Expr,
    pub exact: bool,
}

/// 層に切ったもの
#[derive(Debug, Clone)]
pub(super) struct Layers {
    /// 下から順に
    pub steps: Vec<Step>,
    /// $\nu(X)$
    pub whole: Mass,
    /// 値の下端と上端（±∞ もある）
    pub low: Mass,
    pub high: Mass,
    /// 点の並び（有限集合のとき。点と値。値の小さい順）
    pub points: Vec<(f64, Mass)>,
}

/// 積分 1 つの頼み
#[derive(Debug, Clone)]
pub(super) struct Asked {
    pub way: Way,
    pub by: Capacity,
    pub on: SetE,
    /// $x$ の式（展開する前）
    pub f: Expr,
    /// 書き方が $\int f\,d\nu$ だけか（どの積分で読んだかを言う）
    pub bare: bool,
}

/// 引数 [動く文字, 集合, 測度の式, 中身] が、足し算でない積分か。今までの測度の積分なら None
fn meant(x: &mut Expander, args: &[Expr]) -> Option<(Way, Expr, bool, bool)> {
    let [Expr::Var(v), _, m, body] = args else { return None };
    // ∫ x dN の N が、行で決めた集合関数（字句では積む文字）
    let named = |x: &Expander, m: &Expr| {
        let own = matches!(m, Expr::Var(d) if d == "dx") && is_capacity(x, &var(v)) && !body.uses_var(v);
        if own { (var(v), true) } else { (m.clone(), false) }
    };
    match m {
        Expr::Op { op, args } if (op == CHOQUET || op == SUGENO) && args.len() == 1 => {
            let (m, moved) = named(x, &args[0]);
            Some((if op == CHOQUET { Way::Choquet } else { Way::Sugeno }, m, false, moved))
        }
        m => {
            let (m, moved) = named(x, m);
            is_capacity(x, &m).then_some((Way::Choquet, m, true, moved))
        }
    }
}

/// 足し算でない積分の頼み。ほかの積分なら None
pub(super) fn asked(x: &mut Expander, args: &[Expr]) -> Option<Result<Asked, String>> {
    let (way, m, bare, moved) = meant(x, args)?;
    let [Expr::Var(v), set, _, f] = args else { return None };
    let v = if moved { "x" } else { v };
    Some(read_ask(x, way, &m, bare, v, set, f))
}

fn read_ask(x: &mut Expander, way: Way, m: &Expr, bare: bool, v: &str, set: &Expr, f: &Expr) -> Result<Asked, String> {
    let set = set_of(set).ok_or("内部エラー: 集合の引数の形")?;
    let by = match m {
        Expr::Var(n) if is_capacity(x, m) => of_name(x, n)?,
        // (C)∫ x dx は、長さで
        Expr::Var(n) if n == "dx" => Capacity::of_measure(Measure::lebesgue(), "長さ".into()),
        m => {
            let own = measure_value(x, m)?;
            if let Some(n) = &own.assumed {
                return Err(format!("{n} を決める行がありません（{n}(A) = λ(A)² や、{n}({{1}}) = 0.3, … のような行を足してください）"));
            }
            Capacity::of_measure(own, label_of(m))
        }
    };
    // 範囲を書かない ∫ f dν は、行に書いた全体の集合の上
    let mut on = lebesgue::named(set);
    if let (SetE::Numbers('ℝ'), Some(w)) = (&on, &by.whole) {
        on = w.clone();
    }
    if matches!(&on, SetE::Interval { lo, hi, .. } if [lo, hi].iter().any(|e| super::super::mass::COORDS.iter().any(|c| e.uses_var(c)))) {
        return Err("端の動く範囲の上の、足し算でない積分は、まだ計算できません（端をスライダーにしてください）".into());
    }
    let q = lebesgue::Ask::of(x, f, v, &on, Measure::of(Kind::Count, 0))?;
    if q.dim != 1 {
        return Err("足し算でない積分は、数直線の集合の上だけで計算できます".into());
    }
    super::super::note_sliders(&x.scalar(&q.f).unwrap_or(num(0.0)), x.params);
    Ok(Asked { way, by, on: q.on, f: q.f, bare })
}

/// 積む文字（端が文字の式の中だけ）
const PLACE: &str = "caps";

/// 上の端が文字のショケ積分 $(C)\int_{[c,a]}f\,d\nu$。ν が長さだけの式 $G(\lambda(A))$ で、f が上がるだけなら、層 $\{f\ge t\}$ は $[s,a]$ なので
/// $f(c)G(a-c)+\int_c^aG(a-s)f'(s)\,ds$、下がるだけなら $f(a)G(a-c)+\int_c^aG(s-c)(-f'(s))\,ds$（高さ $t=f(s)$ の置き換え）。
/// 端が数・スライダーなら None（今までの層の計算）
pub(in crate::views::measure) fn lettered(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    let [Expr::Var(v), set, _, f] = args else { return None };
    let SetE::Interval { lo, hi, .. } = sets::resolved(&lebesgue::named(set_of(set)?), x.params) else { return None };
    if exprs::value(&hi, x.params).is_some() || hi.infinity_sign().is_some() {
        return None;
    }
    let (way, m, _, moved) = meant(x, args)?;
    let v = if moved { "x" } else { v };
    let start = exprs::value(&lo, x.params)?;
    let by = match &m {
        Expr::Var(n) if is_capacity(x, &m) => of_name(x, n),
        _ => return None,
    };
    let refuse = |why: &str| Some(Err(format!("上の端が文字の{}は、{why}（端をスライダーにすれば計算できます）", title(way))));
    if way == Way::Sugeno {
        return refuse("まだ式にできません");
    }
    let by = match by {
        Ok(b) => b,
        Err(e) => return Some(Err(e)),
    };
    let Rule::Formula { g, .. } = by.rule.clone() else { return refuse("表で決めた集合関数では計算できません") };
    if by.whole.is_some() {
        return refuse("全体の集合 X を決めた集合関数では計算できません");
    }
    match by.check(x, None) {
        Ok(Check::Broken(why)) => return Some(Err(format!("{} は増えるだけの集合関数ではないので、{}を決められません。{why}", by.name, title(way)))),
        Ok(Check::Proven) => {}
        Ok(Check::Unsure) => crate::expand::add_note(&format!("{} が増えるだけの集合関数かは、確かめきれていません", by.name)),
        Err(e) => return Some(Err(e)),
    }
    // 長さ L の区間の大きさ
    let length = "caplength";
    let mut g = g;
    for (k, m) in by.leaves(x, &SetE::Numbers('ℝ')).into_iter().enumerate() {
        let flat = m.parts.iter().map(|p| match (&p.kind, &p.on) {
            (Kind::Density(c), None) if exprs::value(c, x.params).is_some() => Some(mul(p.scale.clone(), mul(c.clone(), var(length)))),
            _ => None,
        });
        let Some(sizes) = flat.collect::<Option<Vec<Expr>>>() else { return refuse("長さの式で決めた集合関数だけ計算できます") };
        g = exprs::put(&g, &letter(k), &total(sizes));
    }
    let f = match x.scalar(&put_everywhere(f, v, &var(PLACE))) {
        Ok(f) => f,
        Err(e) => return Some(Err(e)),
    };
    let Ok(d) = crate::diff::diff(&f, PLACE) else { return refuse("微分できる f だけ計算できます") };
    // f′ の符号は、c から先の全部で
    let moved = exprs::put(&d, PLACE, &crate::diff::add(lo.clone(), var(length)));
    let signed = |e: &Expr, x: &Expander| super::lowest(e, &[(length.to_string(), f64::INFINITY)], x).is_some_and(|l| l >= 0.0);
    let (up, down) = (signed(&moved, x), signed(&crate::diff::neg(moved.clone()), x));
    if !up && !down {
        return refuse("下の端から先で、f が上がるだけか下がるだけのときに計算できます");
    }
    let size = |l: Expr| exprs::put(&g, length, &l);
    let (s, whole) = (var(PLACE), size(sub(hi.clone(), lo.clone())));
    let (base, inner) = if up {
        (exprs::put(&f, PLACE, &lo), mul(size(sub(hi.clone(), s)), d))
    } else {
        (exprs::put(&f, PLACE, &hi), mul(size(sub(s, lo.clone())), crate::diff::neg(d)))
    };
    crate::expand::add_note(&format!("上の端の文字は、{} 以上とします", short(start)));
    Some(Ok(crate::diff::add(mul(base, whole), Expr::Binder { op: "int".into(), var: PLACE.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(inner) })))
}

/// 引数の測度の式が、包んだものか、集合関数の名前か（ほかの読み方をさせないため）
pub(in crate::views::measure) fn pointed(x: &mut Expander, args: &[Expr]) -> bool {
    meant(x, args).is_some()
}

/// 積分の値。足し算でない積分でなければ None
pub(in crate::views::measure) fn mass(x: &mut Expander, args: &[Expr]) -> Option<Result<Mass, String>> {
    let q = asked(x, args)?;
    Some(q.and_then(|q| value(x, &q)))
}

/// 値と、知らせる文
fn value(x: &mut Expander, q: &Asked) -> Result<Mass, String> {
    let n = q.by.name.clone();
    let mut notes: Vec<String> = Vec::new();
    match q.by.check(x, Some(&q.on))? {
        Check::Broken(why) => return Err(format!("{} は増えるだけの集合関数ではないので、{}を決められません。{why}", n, title(q.way))),
        Check::Unsure if q.by.measure.is_none() => notes.push(format!("{n} が増えるだけの集合関数かは、確かめきれていません")),
        _ => {}
    }
    if q.bare {
        notes.push(format!("{n} は足し算の成り立たない集合関数なので、∫ f d{n} をショケ積分として読みました"));
    }
    let layers = layers(x, q)?;
    let mut out = match q.way {
        Way::Choquet => choquet(x, q, &layers)?,
        Way::Sugeno => sugeno(x, q, &layers)?,
    };
    if q.way == Way::Choquet {
        if q.by.measure.is_some() {
            notes.push(format!("{n} は足し算の成り立つ測度なので、ショケ積分は普通の積分 ∫ f d{n} と同じです"));
        } else if let Some(sums) = q.by.adds_up(x, &q.on) {
            // どちらのときも 1 文（スライダーで切り替わっても、下の行の位置が動かないように）
            notes.push(if sums {
                format!("この集合の上では {n} の足し算が成り立つので、普通の積分とまったく同じ量です")
            } else {
                format!("この集合の上では {n} の足し算が成り立たないので、普通の積分とは違う量です")
            });
        }
    }
    out.notes = notes;
    Ok(out)
}

pub(super) fn title(w: Way) -> &'static str {
    match w {
        Way::Choquet => "ショケ積分",
        Way::Sugeno => "上限と最小の積分",
    }
}

// ---------------------------------------------------------------------------
// 層に切る
// ---------------------------------------------------------------------------

/// 範囲の点（有限集合のとき。式つき）
pub(in crate::views::measure) fn listed(x: &mut Expander, on: &SetE) -> Option<Vec<Expr>> {
    if let SetE::Finite(v) = sets::resolved(on, x.params) {
        // 同じ数は 1 回だけ
        let mut out: Vec<(f64, Expr)> = Vec::new();
        for e in v {
            let a = exprs::value(&e, x.params)?;
            if !out.iter().any(|p| (p.0 - a).abs() <= 1e-12 * (1.0 + a.abs())) {
                out.push((a, e));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        return Some(out.into_iter().map(|p| p.1).collect());
    }
    let open = sets::opened(on, x.params);
    if let Some(v) = crate::relation::enumerate(&open, x.params).or_else(|| crate::value_logic::finite::listed(&open, x.params)) {
        let mut v: Vec<f64> = v.into_iter().filter(|p| p.len() == 1).map(|p| p[0]).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        return Some(v.into_iter().map(lebesgue::exactly).collect());
    }
    // 条件で絞った有限集合 {x ∈ {√2, 3} ∣ x > 0}: 数直線の計算で、点だけになるか（ℤ は、整数の側が区間なので違う）
    let found = sets::Sets::new(x.params);
    let c = found.line(on).filter(|c| [&c.whole, &c.rational, &c.irrational].iter().all(|l| l.spans.iter().all(|s| s.is_point())))?;
    found.learn(on);
    // 整数の点は整数の側に、ほかの点は有理数・無理数の両方の側にあるもの（片方だけなら、入るかどうかが決まらない）
    let at = |l: &crate::line_set::LineSet, whole: bool| l.spans.iter().map(|s| s.lo).filter(|v| (v.fract() == 0.0) == whole).collect::<Vec<f64>>();
    let (mut points, others) = (at(&c.whole, true), at(&c.rational, false));
    if others != at(&c.irrational, false) {
        return None;
    }
    points.extend(others);
    points.sort_by(f64::total_cmp);
    Some(points.into_iter().map(|v| found.end(v).0).collect())
}

/// 高さの動く集合の大きさを積む $\int_a^b\nu(\{f\ge t\})\,dt$ を、大きさの式の切れ目ごとに分けた積分の和（厳密値の道のため。中身は書いた式のまま）
pub(in crate::views::measure) fn by_levels(x: &mut Expander, v: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
    let [lo, hi] = args else { return None };
    // 具体化した定義 ν({f ≥ t}) = |{f ≥ t}|² は、開くまで中が見えない
    let sized = std::cell::Cell::new(false);
    body.rewrite(&|n| {
        sized.set(sized.get() || matches!(n, Expr::Op { op, .. } if matches!(op.as_str(), "measure" | "size" | "length")) || matches!(n, Expr::Apply { name, .. } if name.contains(crate::generic::MARK)));
        None
    });
    if !sized.get() {
        return None;
    }
    let t = var(HEIGHT);
    // 積む文字は、集合の条件の中にもある
    let inner = crate::expand::isolated(|| x.scalar(&put_everywhere(body, v, &t))).ok()?;
    if solved(&inner) || inner.uses_var(v) {
        return None;
    }
    let (a, b) = (exprs::value(lo, x.params)?, exprs::value(hi, x.params)?);
    let mut ends: Vec<(f64, Expr)> = Vec::new();
    let cuts = margins(&inner);
    if cuts.is_empty() {
        return None;
    }
    for c in cuts {
        let w = exprs::value(&c, x.params)?;
        if w > a && w < b && !ends.iter().any(|e| order(e.0, w) == Ordering::Equal) {
            ends.push((w, if let Expr::Num(w) = c { lebesgue::exactly(w) } else { c }));
        }
    }
    if ends.iter().any(|e| lebesgue::rounded(&e.1)) {
        return None;
    }
    ends.sort_by(|p, q| p.0.total_cmp(&q.0));
    ends.insert(0, (a, lo.clone()));
    ends.push((b, hi.clone()));
    let mut terms = Vec::new();
    for w in ends.windows(2) {
        let (p, q) = (w[0].0, w[1].0);
        let mid = match (p.is_finite(), q.is_finite()) {
            (true, true) => p + 0.4375 * (q - p),
            (true, false) => p + 1.0,
            (false, true) => q - 1.0,
            _ => 0.0,
        };
        let h = chosen(&inner, mid, x);
        if !h.uses_var(HEIGHT) && exprs::value(&h, x.params) == Some(0.0) {
            continue;
        }
        terms.push(Expr::Binder { op: "int".into(), var: "t".into(), args: vec![w[0].1.clone(), w[1].1.clone()], body: Box::new(exprs::put(&h, HEIGHT, &var("t"))) });
    }
    Some(total(terms))
}

/// 集合の条件の中まで、文字に式を入れる
fn put_everywhere(e: &Expr, v: &str, to: &Expr) -> Expr {
    let one = |e: &Expr| matches!(e, Expr::Var(w) if w == v).then(|| to.clone());
    e.rewrite(&|n| match n {
        Expr::Cond(f) => Some(Expr::Cond(Box::new(match &**f {
            Formula::Set(s) => Formula::Set(s.rewrite_exprs(&one)),
            f => f.rewrite_exprs(&one),
        }))),
        n => one(n),
    })
}

pub(super) fn layers(x: &mut Expander, q: &Asked) -> Result<Layers, String> {
    match listed(x, &q.on) {
        Some(points) => of_points(x, q, points),
        None if matches!(q.by.rule, Rule::Table { .. }) => {
            // 表の点のうち、範囲に入るもの
            let Rule::Table { points, .. } = &q.by.rule else { return Err("内部エラー: 集合関数の表".into()) };
            let own: Vec<Expr> = points.iter().filter(|p| super::holds(x, &p.1, &q.on)).map(|p| p.1.clone()).collect();
            of_points(x, q, own)
        }
        None => of_line(x, q),
    }
}

fn exact(e: Expr, v: f64) -> Mass {
    Mass { expr: e, value: v, exact: true, notes: Vec::new() }
}

/// 有限集合: 値の小さい順に並べ、値の間ごとに $\nu(\{f\ge t\})$ は 1 つの数
fn of_points(x: &mut Expander, q: &Asked, points: Vec<Expr>) -> Result<Layers, String> {
    let job = crate::timing::job();
    let whole = q.by.size(x, &q.on)?;
    let mut at: Vec<(Expr, f64, Mass)> = Vec::new();
    for (k, p) in points.into_iter().enumerate() {
        let v = Meter { x }.value_at(&q.f, std::slice::from_ref(&p))?;
        let a = exprs::value(&p, x.params).unwrap_or(f64::NAN);
        at.push((p, a, v));
        if k > MANY && k % 64 == 0 && job.out_of_time() {
            return Err("計算が大きすぎます（点が多すぎます）".into());
        }
    }
    at.sort_by(|a, b| a.2.value.total_cmp(&b.2.value));
    let mut out = Layers { steps: Vec::new(), whole, low: exact(num(0.0), 0.0), high: exact(num(0.0), 0.0), points: at.iter().map(|p| (p.1, p.2.clone())).collect() };
    let (Some(first), Some(last)) = (at.first(), at.last()) else { return Ok(out) };
    (out.low, out.high) = (first.2.clone(), last.2.clone());
    let mut k = 0;
    while k < at.len() {
        let next = (k + 1..at.len()).find(|j| order(at[*j].2.value, at[k].2.value) != Ordering::Equal);
        let Some(j) = next else { break };
        let set = SetE::Finite(at[j..].iter().map(|p| p.0.clone()).collect());
        let size = q.by.size(x, &set)?;
        out.steps.push(Step { lo: at[k].2.clone(), hi: at[j].2.clone(), size: size.expr, exact: size.exact });
        k = j;
        if k > MANY.min(256) && job.out_of_time() {
            return Err("計算が大きすぎます（点が多すぎます）".into());
        }
    }
    Ok(out)
}

/// 数直線の集合: 層の大きさの式を、切れ目ごとに
fn of_line(x: &mut Expander, q: &Asked) -> Result<Layers, String> {
    let Rule::Formula { g, .. } = &q.by.rule else { return Err("内部エラー: 集合関数の式".into()) };
    let whole = q.by.size(x, &q.on)?;
    let t = var(HEIGHT);
    let mut sizes = Vec::new();
    for m in q.by.leaves(x, &q.on) {
        let terms = lebesgue::layers::parts(x, &m, &q.on, &q.f, Rel::Ge, &t)?;
        sizes.push(x.scalar(&total(terms))?);
    }
    // 計算の途中で小数になった 1/2 は、分数に戻す（小数を書いた式なら、小数のまま）
    if !decimals(&q.f) && !decimals(g) {
        sizes = sizes.iter().map(fractions).collect();
    }
    let known = pretty_values(x, q);
    let mut ends: Vec<Mass> = Vec::new();
    // 切れ目（段の余白 v − t の v）
    for c in sizes.iter().flat_map(margins).collect::<Vec<Expr>>() {
        let Some(v) = exprs::value(&c, x.params).filter(|v| v.is_finite() && v.abs() < FAR) else { continue };
        if ends.iter().any(|m| order(m.value, v) == Ordering::Equal) {
            continue;
        }
        ends.push(tidy(x, c, v, &known));
    }
    ends.sort_by(|a, b| a.value.total_cmp(&b.value));
    let far = |s: f64| exact(num(s * f64::INFINITY), s * f64::INFINITY);
    let mut all = vec![far(-1.0)];
    all.extend(ends);
    all.push(far(1.0));
    let mut steps = Vec::new();
    for w in all.windows(2) {
        let (a, b) = (w[0].value, w[1].value);
        let mid = match (a.is_finite(), b.is_finite()) {
            (true, true) => a + 0.4375 * (b - a),
            (true, false) => a + 1.0,
            (false, true) => b - 1.0,
            _ => 0.0,
        };
        let mut e = g.clone();
        let mut fine = true;
        for (k, s) in sizes.iter().enumerate() {
            let own = chosen(s, mid, x);
            fine &= !solved(&own);
            // 限りなく大きい層は、極限で
            if exprs::value(&exprs::put(&own, HEIGHT, &num(mid)), x.params).is_some_and(f64::is_infinite) {
                let n = letter(k);
                e = match exprs::limit_at_infinity(&e, &n, x.params) {
                    Some(Ok(e)) => e,
                    Some(Err(s)) => num(f64::from(s) * f64::INFINITY),
                    None => return Err(format!("{} の値は、大きさが ∞ の集合では決められません", q.by.name)),
                };
                continue;
            }
            e = exprs::put(&e, &letter(k), &own);
        }
        let e = x.scalar(&e)?;
        steps.push(Step { lo: w[0].clone(), hi: w[1].clone(), size: e, exact: fine });
    }
    // 値の範囲の外（下は ν(X)、上は 0）は要らない
    let same = |s: &Step, v: f64, x: &Expander| !s.size.uses_var(HEIGHT) && exprs::value(&s.size, x.params).is_some_and(|w| w == v || order(w, v) == Ordering::Equal);
    if steps.first().is_some_and(|s| same(s, whole.value, x)) {
        steps.remove(0);
    }
    if steps.last().is_some_and(|s| same(s, 0.0, x)) {
        steps.pop();
    }
    let low = steps.first().map_or(exact(num(0.0), 0.0), |s| s.lo.clone());
    let high = steps.last().map_or(low.clone(), |s| s.hi.clone());
    // 1 つの値だけの関数（長さ 0 の段）
    let (low, high) = match (steps.is_empty(), all.get(1)) {
        (true, Some(m)) if m.value.is_finite() => (m.clone(), m.clone()),
        _ => (low, high),
    };
    Ok(Layers { steps, whole, low, high, points: Vec::new() })
}

/// 小数の書いてある式か
fn decimals(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Num(v) if v.fract() != 0.0));
        None
    });
    found.get()
}

/// 短い小数を分数に
fn fractions(e: &Expr) -> Expr {
    e.rewrite(&|n| match n {
        Expr::Num(v) if v.fract() != 0.0 => Some(lebesgue::exactly(*v)),
        _ => None,
    })
}

/// 場合分けの余白（高さ $t$ の 1 次式）が 0 になる $t$ の式
fn margins(e: &Expr) -> Vec<Expr> {
    let out = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|n| {
        // max・min は、2 つの項の大小が入れ替わる所
        if let Expr::Call(Func::Max | Func::Min, args) = n {
            let forms: Vec<Vec<Expr>> = args.iter().map(branches).collect();
            for (k, a) in forms.iter().enumerate() {
                for (p, q) in a.iter().flat_map(|p| forms[k + 1..].iter().flatten().map(move |q| (p, q))) {
                    let at = |v: f64| exprs::put(&sub(p.clone(), q.clone()), HEIGHT, &num(v));
                    let slope = sub(at(1.0), at(0.0));
                    let tidy = |e: &Expr| exprs::rational(e, &Default::default());
                    let level = tidy(&slope).is_some_and(|r| r == crate::exact::num::Rat::ZERO);
                    if (p.uses_var(HEIGHT) || q.uses_var(HEIGHT)) && !level {
                        let root = mul(exprs::div(at(0.0), slope), num(-1.0));
                        out.borrow_mut().push(tidy(&root).and_then(|r| exprs::of_rat(&r)).unwrap_or(root));
                    }
                }
            }
            let inner: Vec<Expr> = args.iter().flat_map(margins).collect();
            out.borrow_mut().extend(inner);
            return Some(num(0.0));
        }
        let Expr::Call(Func::Piece, args) = n else { return None };
        let mut k = 0;
        while k + 2 < args.len() {
            let Expr::Num(count) = args[k] else { break };
            for m in args.iter().skip(k + 2).take(count as usize).filter(|m| m.uses_var(HEIGHT)) {
                let at = |v: f64| exprs::put(m, HEIGHT, &num(v));
                // m(t) = m(0) ± t
                out.borrow_mut().push(match m {
                    Expr::Bin(BinOp::Sub, a, b) if **b == var(HEIGHT) => (**a).clone(),
                    Expr::Bin(BinOp::Sub, a, b) if **a == var(HEIGHT) => (**b).clone(),
                    _ => mul(exprs::div(at(0.0), sub(at(1.0), at(0.0))), num(-1.0)),
                });
            }
            k += count as usize + 3;
        }
        // 値の中の場合分けも見る
        let inner: Vec<Expr> = args.iter().flat_map(margins).collect();
        out.borrow_mut().extend(inner);
        Some(num(0.0))
    });
    out.into_inner()
}

/// 中の max・min を、どれか 1 つの項に取り替えた式の全部
fn branches(e: &Expr) -> Vec<Expr> {
    let found = std::cell::RefCell::new(None);
    e.rewrite(&|n| {
        let first = found.borrow().is_none();
        if let (Expr::Call(Func::Max | Func::Min, args), true) = (n, first) {
            *found.borrow_mut() = Some((n.clone(), args.clone()));
        }
        None
    });
    let Some((node, args)) = found.into_inner() else { return vec![e.clone()] };
    args.iter().flat_map(|a| branches(&e.rewrite(&|n| (*n == node).then(|| a.clone())))).take(16).collect()
}

/// 高さ `at` で成り立つ場合だけを残した式
fn chosen(e: &Expr, at: f64, x: &Expander) -> Expr {
    e.rewrite(&|n| {
        if let Expr::Call(f @ (Func::Max | Func::Min), args) = n {
            let values = args.iter().map(|a| exprs::value(&exprs::put(a, HEIGHT, &num(at)), x.params)).collect::<Option<Vec<_>>>()?;
            let best = (0..args.len()).max_by(|a, b| if *f == Func::Max { values[*a].total_cmp(&values[*b]) } else { values[*b].total_cmp(&values[*a]) })?;
            return Some(chosen(&args[best], at, x));
        }
        let Expr::Call(Func::Piece, args) = n else { return None };
        let mut k = 0;
        while k + 2 < args.len() {
            let (Expr::Num(count), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return None };
            let (count, strict) = (*count as usize, *strict as u64);
            let mut fits = true;
            for (j, m) in args.iter().skip(k + 2).take(count).enumerate() {
                let v = exprs::value(&exprs::put(m, HEIGHT, &num(at)), x.params)?;
                fits &= if strict >> j & 1 == 1 { v > 0.0 } else { v >= 0.0 };
            }
            let value = args.get(k + 2 + count)?;
            if fits {
                return Some(chosen(value, at, x));
            }
            k += count + 3;
        }
        None
    })
}

/// 点ごとに数で解く逆関数の節が残っているか
fn solved(e: &Expr) -> bool {
    format!("{e:?}").contains(crate::relation::implicit::OP)
}

/// 関数の、範囲の端と山・谷での値の式（丸めた切れ目を、式に戻すため）
fn pretty_values(x: &mut Expander, q: &Asked) -> Vec<(f64, Expr)> {
    let mut out = Vec::new();
    let Ok(e) = lebesgue::almost(x, &q.f, 1).and_then(|e| x.scalar(&e)) else { return out };
    let Ok(ends) = super::super::spans(&q.on, x.params) else { return out };
    let mut push = |x: &Expander, v: Expr| {
        if let Some(w) = exprs::value(&v, x.params).filter(|w| w.is_finite()) {
            out.push((w, v));
        }
    };
    for [lo, hi] in &ends {
        for end in [lo, hi].into_iter().flatten().filter(|e| e.exact) {
            push(x, exprs::put(&e, "x", &end.expr));
        }
        let (a, b) = (lo.as_ref().map_or(-FAR, |e| e.value), hi.as_ref().map_or(FAR, |e| e.value));
        if a >= b || !e.uses_var("x") {
            continue;
        }
        let Ok(form) = shape(&e, "x", x.params, a, b) else { continue };
        for gap in &form.gaps {
            let (runs, _) = rises(gap, "x", x.params, 10f64.max(2.0 * gap.a.abs().min(1e6)).max(2.0 * gap.b.abs().min(1e6)));
            let Ok(d) = crate::diff::diff(&gap.e, "x") else { continue };
            for r in runs.iter().filter(|r| r.a > gap.a) {
                let at = lebesgue::exactly(r.a);
                let own = match at {
                    // 丸めた点は、導関数の根の式で
                    Expr::Num(v) if v.fract() != 0.0 => exprs::solve(&d, &num(0.0), "x", r.a, x.params),
                    e => Some(e),
                };
                if let Some(at) = own {
                    push(x, exprs::put(&gap.e, "x", &at));
                }
            }
        }
        // 跳びの前後の値
        for gap in form.gaps.iter().filter(|g| !g.e.uses_var("x")) {
            push(x, gap.e.clone());
        }
    }
    out
}

/// 切れ目 1 つ: 数のままなら、式に戻す
fn tidy(x: &Expander, c: Expr, v: f64, known: &[(f64, Expr)]) -> Mass {
    let rough = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|n| {
            found.set(found.get() || matches!(n, Expr::Num(v) if v.fract() != 0.0 && v.to_string().len() > 10));
            None
        });
        found.get()
    };
    if !rough(&c) && exprs::value(&c, x.params) == Some(v) {
        return exact(if let Expr::Num(v) = c { lebesgue::exactly(v) } else { c }, v);
    }
    if let Some((w, e)) = known.iter().find(|(w, e)| (w - v).abs() <= 1e-8 * (1.0 + v.abs()) && !rough(e)) {
        return exact(e.clone(), *w);
    }
    Mass { expr: num(v), value: v, exact: false, notes: Vec::new() }
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 区間 1 つの $\int_a^b h\,dt$
fn piece(x: &mut Expander, a: &Mass, b: &Mass, h: &Expr, fine: bool) -> Result<Mass, String> {
    let fine = fine && a.exact && b.exact;
    if !h.uses_var(HEIGHT) {
        let height = Meter { x }.mass(h.clone(), fine)?;
        if height.value == 0.0 {
            return Ok(Mass::zero());
        }
        let wide = b.value - a.value;
        let size = Mass { expr: if wide.is_infinite() { num(wide) } else { sub(b.expr.clone(), a.expr.clone()) }, value: wide, exact: fine, notes: Vec::new() };
        return Ok(size.times(height));
    }
    let t = "t";
    Meter { x }.integral(&[(t, a.expr.clone(), b.expr.clone())], &exprs::put(h, HEIGHT, &var(t)), fine)
}

/// ショケ積分の値
pub(super) fn choquet(x: &mut Expander, q: &Asked, l: &Layers) -> Result<Mass, String> {
    let zero = exact(num(0.0), 0.0);
    let whole = &l.whole;
    let mut out = Mass::zero();
    if l.low.value < 0.0 && whole.value.is_infinite() {
        return Err(format!("{}(全体) が ∞ で、f に負の値があるので、ショケ積分の値は決まりません（∞ − ∞）", q.by.name));
    }
    // いちばん低い値までの、全体の層
    if l.low.value > 0.0 {
        out = out.plus(l.low.clone().times(whole.clone()));
    }
    let less = |h: &Expr| sub(h.clone(), whole.expr.clone());
    for s in &l.steps {
        let fine = s.exact && whole.exact;
        if s.hi.value <= 0.0 {
            out = out.plus(piece(x, &s.lo, &s.hi, &less(&s.size), fine)?);
        } else if s.lo.value >= 0.0 {
            out = out.plus(piece(x, &s.lo, &s.hi, &s.size, s.exact)?);
        } else {
            out = out.plus(piece(x, &s.lo, &zero, &less(&s.size), fine)?).plus(piece(x, &zero, &s.hi, &s.size, s.exact)?);
        }
    }
    // 値が負だけなら、いちばん高い値から 0 までは −ν(X)
    if l.high.value < 0.0 {
        out = out.plus(l.high.clone().times(whole.clone()));
    }
    if out.value.is_nan() {
        return Err("ショケ積分の値は決まりません（∞ − ∞ になります）".into());
    }
    Ok(out)
}

/// 上限と最小の積分の値: $\nu(\{f\ge t\})$ は $t$ が上がると減るので、$t$ と交わる高さ
pub(super) fn sugeno(x: &mut Expander, q: &Asked, l: &Layers) -> Result<Mass, String> {
    if l.low.value < 0.0 {
        return Err(format!("(S)∫ f d{} は、0 以上の関数だけに決まっています（f に負の値 {} があります）", q.by.name, short(l.low.value)));
    }
    let least = |a: &Mass, b: &Mass| if a.value <= b.value { a.clone() } else { b.clone() };
    let mut best = least(&l.low, &l.whole);
    for s in &l.steps {
        let at = |x: &mut Expander, m: &Mass| -> Result<Mass, String> {
            if !s.size.uses_var(HEIGHT) {
                return Meter { x }.mass(s.size.clone(), s.exact);
            }
            if m.value.is_infinite() {
                return Ok(match exprs::limit_at_infinity(&s.size, HEIGHT, x.params) {
                    Some(Ok(e)) => Meter { x }.mass(e, s.exact)?,
                    Some(Err(_)) => Mass::infinite(),
                    None => Mass { exact: false, ..Mass::zero() },
                });
            }
            Meter { x }.mass(exprs::put(&s.size, HEIGHT, &m.expr), s.exact && m.exact)
        };
        let (top, bottom) = (at(x, &s.hi)?, at(x, &s.lo)?);
        let own = if top.value >= s.hi.value {
            s.hi.clone()
        } else if bottom.value <= s.lo.value {
            bottom
        } else if !s.size.uses_var(HEIGHT) {
            top
        } else {
            crossing(x, s)?
        };
        if own.value > best.value {
            best = own;
        }
    }
    best.notes.clear();
    Ok(best)
}

/// 区間の中で $\nu(\{f\ge t\})=t$ となる高さ
fn crossing(x: &mut Expander, s: &Step) -> Result<Mass, String> {
    let gap = |v: f64, x: &Expander| exprs::value(&exprs::put(&s.size, HEIGHT, &num(v)), x.params).map(|h| h - v).filter(|d| !d.is_nan());
    let (mut a, mut b) = (s.lo.value, s.hi.value);
    if b.is_infinite() {
        b = a.max(1.0);
        while gap(b, x).ok_or("ν({f ≥ t}) の値を計算できません")? > 0.0 && b < FAR {
            b *= 2.0;
        }
    }
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m <= a || m >= b {
            break;
        }
        if gap(m, x).ok_or("ν({f ≥ t}) の値を計算できません")? > 0.0 { a = m } else { b = m }
    }
    let v = 0.5 * (a + b);
    let made = if s.exact { exprs::solve(&s.size, &var(HEIGHT), HEIGHT, v, x.params) } else { None };
    Ok(match made {
        Some(e) => exact(e, v),
        None => Mass { expr: num(v), value: v, exact: false, notes: Vec::new() },
    })
}
