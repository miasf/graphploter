//! ほとんど至る所（a.e.）の行・不連続点の集合 $D_f$・有理数と無理数で値の違う関数の行（文書 28 の 2.7・2.7a）。
//!
//! | 行 | 答え |
//! |---|---|
//! | `f=g a.e.`・`f<=g mu -a.e.`・`f=0 a.e.on [0,1]`・`f=g a.e. ,0<=x<=1`・`f=g ほとんど至る所` | 成り立たない所の測度が 0 か |
//! | `@tends((f_(n)),(f a.e.))` | 標本の点ごとに近づくか（数値） |
//! | `D_(f)`・`{disc}(f)` | 不連続点の集合（[`discontinuities`]） |

use super::super::draw::{axis, set_on_axis};
use super::super::exprs::{self, num, var};
use super::super::mass::{self, Mass, Measure, Meter};
use super::super::sets::{self, Sets, UNKNOWN, VAR};
use super::super::{shown, short, DISCONTINUITIES};
use super::integral::cut;
use super::{asks_rational, at_rationals, exactly, generic, simple, Ask};
use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::line_set::Span;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::views::{Row, Shaped};

/// a.e. の書き方（長いものから）
const MARKS: [&str; 4] = ["a.e.", "a.e", "ほとんど至る所", "almost everywhere"];

/// a.e. の行: 主張の文・測度の名前・範囲の文
pub(super) struct Claimed {
    pub text: String,
    measure: Option<String>,
    pub on: Vec<String>,
}

/// 文を、主張と a.e. の後ろに分ける（全部の行で呼ばれるので、文字の並びで早く返す）
pub(super) fn split(text: &str) -> Option<Claimed> {
    let (at, mark) = MARKS.iter().find_map(|m| text.find(m).map(|k| (k, *m)))?;
    let (mut left, right) = (text[..at].trim_end(), text[at + mark.len()..].trim());
    let right = right.trim_start_matches(')').trim();
    left = left.strip_suffix('(').unwrap_or(left).trim_end();
    let mut measure = None;
    if let Some(l) = left.strip_suffix('-') {
        let l = l.trim_end();
        let k = l.rfind(' ').map_or(0, |k| k + 1);
        measure = Some(l[k..].trim_start_matches('(').to_string());
        left = l[..k].trim_end();
        left = left.strip_suffix('(').unwrap_or(left).trim_end();
    }
    let right = ["on ", "in ", ",", "("].iter().fold(right, |r, h| r.strip_prefix(h).unwrap_or(r).trim_start());
    let on = if right.is_empty() { Vec::new() } else { crate::views::split_outside(right, ',')?.into_iter().map(|a| a.text).collect() };
    Some(Claimed { text: left.trim_end_matches(',').trim().to_string(), measure, on })
}

/// 範囲の文を、集合に
pub(super) fn place(on: &[String]) -> Result<SetE, String> {
    let names = crate::expand::names();
    if on.is_empty() {
        return Ok(SetE::Numbers('ℝ'));
    }
    let whole = on.join(",");
    if let Ok(s) = crate::parser::parse_set(&whole, &names) {
        return Ok(s);
    }
    let f = on.iter().map(|c| crate::parser::parse_formula(c, &names).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
    let mut vars = Vec::new();
    f.iter().for_each(|f| f.collect_vars(&mut vars));
    let point = if vars.iter().any(|v| v == "y") { sets::point_of(&["x", "y"]) } else { var("x") };
    // x ∈ A だけなら、A そのもの
    if let [Formula::In(p, s)] = f.as_slice() {
        if *p == point {
            return Ok(s.clone());
        }
    }
    Ok(SetE::Builder { point, cond: Box::new(Formula::And(f)) })
}

/// a.e. と書いた行か
pub(super) fn marked(text: &str) -> bool {
    MARKS.iter().any(|m| text.contains(m))
}

/// a.e. の行（ほかの行なら `None`）
pub(in crate::views::measure) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    let text = row.source;
    if !marked(text) {
        return None;
    }
    Some(if let Some(inner) = text.strip_prefix("@tends(").and_then(|t| t.strip_suffix(')')) { tends(row, inner) } else { relation(row, text) })
}

/// 関係の行 `f=g a.e.`
fn relation(row: &Row, text: &str) -> Result<Shaped, String> {
    let shape = || "ほとんど至る所（a.e.）の行は、f = g a.e. のように、関係の後ろに書いてください".to_string();
    let c = split(text).ok_or_else(shape)?;
    let names = crate::expand::names();
    let (exprs, rels): (Vec<Expr>, Vec<Option<Rel>>) = match crate::parser::parse_formula(&c.text, &names).map_err(|e| e.to_string())? {
        Formula::Chain(c) => (c.exprs, c.rels.into_iter().map(Some).collect()),
        Formula::Ne(a, b) => (vec![a, b], vec![None]),
        _ => return Err(shape()),
    };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let measure = match &c.measure {
        Some(m) => {
            let e = crate::parser::parse_with(m, &names).map_err(|e| e.to_string())?;
            super::super::measure_value(&mut x, &e)?
        }
        None => Measure::lebesgue(),
    };
    let on = place(&c.on)?;
    let zero = num(0.0);
    let mut bad = Mass::zero();
    let mut asks: Vec<(Ask, Option<Rel>)> = Vec::new();
    for (k, r) in rels.iter().enumerate() {
        let q = Ask::of(&mut x, &exprs[k], "x", &on, measure.clone())?;
        let o = Ask::of(&mut x, &exprs[k + 1], "x", &on, measure.clone())?;
        let q = Ask { f: exprs::sub(q.f, o.f), ..q };
        // 成り立たない所: 差がこの関係になる所
        let wrong: &[Rel] = match r {
            Some(Rel::Eq) => &[Rel::Gt, Rel::Lt],
            Some(Rel::Le) => &[Rel::Gt],
            Some(Rel::Lt) => &[Rel::Ge],
            Some(Rel::Ge) => &[Rel::Lt],
            Some(Rel::Gt) => &[Rel::Le],
            None => &[Rel::Eq],
        };
        for w in wrong {
            let own = q.level(&mut x, *w, &zero)?;
            bad = bad.plus(own);
        }
        asks.push((q, *r));
    }
    let what = if matches!(rels.as_slice(), [Some(Rel::Eq)]) { "違う所" } else { "成り立たない所" };
    let mut s = if bad.value == 0.0 {
        Scene::new(format!("ほとんど至る所で成り立つ（真）: {what}の測度は 0"))
    } else {
        Scene::new(format!("ほとんど至る所では成り立たない（偽）: {what}の測度は {}", short(bad.value)))
    };
    if let Some(name) = c.measure.as_ref().filter(|_| measure.assumed.is_some()) {
        s.note(format!("{} を決めていないので、長さで測りました", shown(name)));
    }
    if let [(q, Some(Rel::Eq))] = asks.as_slice() {
        if q.dim == 1 {
            differing(row, &mut x, q, &mut s, bad.value);
        }
    }
    Ok(Shaped::Scene(s))
}

/// 値の違う点の説明と、軸の上の絵
fn differing(row: &Row, x: &mut Expander, q: &Ask, s: &mut Scene, size: f64) {
    let zero = num(0.0);
    let Ok(split) = asks_rational(x, &q.f, 1) else { return };
    let Ok(e) = (if split { at_rationals(x, &q.f, 1) } else { generic(x, &q.f, 1) }) else { return };
    let e = simple(&e, &[], x.params);
    if e == num(0.0) {
        return;
    }
    let sets = Sets::new(x.params);
    let within = SetE::Inter(Box::new(SetE::closed(num(row.view[0]), num(row.view[1]))), Box::new(q.on.clone()));
    if split && size == 0.0 {
        s.note("違うのは有理数の点だけです。有理数は可算個なので、測度は 0");
        return;
    }
    let mut spans: Vec<Span> = Vec::new();
    for r in [Rel::Gt, Rel::Lt] {
        let Some(c) = sets.line(&cut(&within, &e, r, &zero, 1)) else { return };
        spans.extend(c.irrational.spans.iter().chain(&c.rational.spans).copied());
        let whole = c.whole.spans.iter().flat_map(|w| {
            let (a, b) = (w.lo.ceil() as i64, w.hi.floor() as i64);
            (a..=b).map(|k| k as f64).filter(|k| w.contains(*k)).map(Span::point).collect::<Vec<_>>()
        });
        spans.extend(whole);
    }
    spans.sort_by(|a, b| a.lo.total_cmp(&b.lo).then(b.hi.total_cmp(&a.hi)));
    let mut kept: Vec<Span> = Vec::new();
    for p in spans {
        if !kept.iter().any(|k| k.lo <= p.lo && p.hi <= k.hi) {
            kept.push(p);
        }
    }
    if size == 0.0 && !kept.is_empty() && kept.iter().all(Span::is_point) {
        let at: Vec<String> = kept.iter().take(4).map(|p| short(p.lo)).collect();
        let more = if kept.len() > 4 { " など" } else { "" };
        s.note(format!("違うのは x = {}{more} の点だけです", at.join("・")));
    }
    if row.draw {
        set_on_axis(s, &axis(row), &kept);
    }
}

// ---------------------------------------------------------------------------
// f_n → f a.e.
// ---------------------------------------------------------------------------

/// 見る番号
const STAGES: std::ops::RangeInclusive<u32> = 3..=20;
/// 見る点の数
const SEEN: usize = 401;

/// 点 1 つでの行き先
#[derive(Clone, Copy, PartialEq)]
enum Goes {
    There,
    Away,
    Unsure,
}

/// 番号を倍にしたときの差の並びから
fn goes(gaps: &[f64]) -> Goes {
    // 大きくなりすぎて計算できなくなった（1.005 の 2^20 乗）
    if let Some(k) = gaps.iter().position(|g| g.is_nan()) {
        return if k >= 2 && gaps[k - 1] > 1e6 && gaps[k - 1] > gaps[k - 2] { Goes::Away } else { Goes::Unsure };
    }
    let last = &gaps[gaps.len() - 4..];
    if last.iter().any(|g| g.is_nan()) || last.iter().any(|g| g.is_infinite()) {
        return if last.iter().any(|g| g.is_nan()) { Goes::Unsure } else { Goes::Away };
    }
    if last.iter().all(|g| *g <= 1e-9) || (last[3] <= 1e-2 && last.windows(2).all(|w| w[1] <= 0.98 * w[0] || w[1] <= 1e-9)) {
        return Goes::There;
    }
    if last.iter().any(|g| *g >= 0.5 * gaps.iter().copied().fold(0.0, f64::max).min(1.0)) && last[3] >= 0.9 * last[0].min(1.0) {
        return Goes::Away;
    }
    Goes::Unsure
}

fn tends(row: &Row, inner: &str) -> Result<Shaped, String> {
    let shape = || "a.e. の収束は、f_n → f a.e. の形で書いてください".to_string();
    let args = crate::views::split_outside(inner, ',').ok_or_else(shape)?;
    let [from, to] = args.as_slice() else { return Err(shape()) };
    let bare = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t.trim()).to_string();
    let c = split(&bare(&to.text)).ok_or_else(shape)?;
    if c.measure.is_some() {
        return Err("f_n → f a.e. は、長さでの「ほとんど至る所」だけ調べられます".into());
    }
    let names = crate::expand::names();
    let left = crate::parser::parse_with(&bare(&from.text), &names).map_err(|e| e.to_string())?;
    let (n, body) = match &left {
        // f_n: 番号つきの関数の x での値（番号ごとに読む）
        Expr::Index { name, index } => match &**index {
            Expr::Var(n) => (n.clone(), Err(crate::views::written(name))),
            _ => return Err(shape()),
        },
        e => ("n".to_string(), Ok(e.clone())),
    };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let right = crate::parser::parse_with(&c.text, &names).map_err(|e| e.to_string())?;
    let on = place(&c.on)?;
    let g = Ask::of(&mut x, &right, "x", &on, Measure::lebesgue())?;
    if g.dim != 1 {
        return Err("f_n → f a.e. は、1 変数の関数だけ調べられます".into());
    }
    let goal = g.almost(&x)?;
    // 見る点: 範囲（終わりが無ければ、表示範囲との共通部分）の、むらの無い点と、短い小数の点・端
    let sets = Sets::new(row.params);
    let whole = sets.line(&g.on).ok_or_else(|| sets.unknown(&g.on))?;
    let size = |s: &Span| s.hi - s.lo;
    let spans: Vec<Span> = whole
        .irrational
        .spans
        .iter()
        .filter(|s| s.hi > s.lo)
        .map(|s| Span { lo: if s.lo.is_finite() { s.lo } else { row.view[0].min(s.hi - 10.0) }, hi: if s.hi.is_finite() { s.hi } else { row.view[1].max(s.lo + 10.0) }, ..*s })
        .filter(|s| s.hi > s.lo)
        .collect();
    let total: f64 = spans.iter().map(size).sum();
    if total == 0.0 {
        return Ok(Shaped::Scene(Scene::new("ほとんど至る所で近づく（真）: 範囲の長さが 0")));
    }
    let mut xs: Vec<f64> = Vec::new();
    for s in &spans {
        let m = ((SEEN as f64 * size(s) / total).ceil() as usize).max(8);
        xs.extend((0..m).map(|k| s.lo + size(s) * (k as f64 + 0.414_213_562) / m as f64));
    }
    let generic_count = xs.len();
    for s in &spans {
        xs.extend([s.lo, s.hi].into_iter().filter(|v| whole.irrational.contains(*v) || whole.rational.contains(*v)));
        let step = 2f64.powf((size(s) / 32.0).log2().ceil());
        let mut v = (s.lo / step).ceil() * step;
        while v <= s.hi {
            if s.contains(v) {
                xs.push(v);
            }
            v += step;
        }
    }
    let wanted = exprs::values(&goal, "x", &xs, row.params).ok_or_else(shape)?;
    let mut gaps: Vec<Vec<f64>> = vec![Vec::new(); xs.len()];
    for k in STAGES {
        let k = 1u32 << k;
        let at = match &body {
            Ok(e) => exprs::put(e, &n, &num(f64::from(k))),
            Err(name) => crate::parser::parse_with(&format!("{name}_({k})(x)"), &names).map_err(|e| e.to_string())?,
        };
        let e = crate::expand::without_param(&n, || x.scalar(&at))?;
        let e = simple(&e, &["x"], row.params);
        if let Some(e) = crate::eval::param_error_in(&e, &["x"], row.params) {
            return Err(e);
        }
        let v = exprs::values(&e, "x", &xs, row.params).ok_or_else(shape)?;
        gaps.iter_mut().zip(v.iter().zip(&wanted)).for_each(|(g, (v, w))| g.push((v - w).abs()));
    }
    let found: Vec<Goes> = gaps.iter().map(|g| goes(g)).collect();
    let (many, few) = found.split_at(generic_count);
    let away = many.iter().filter(|g| **g == Goes::Away).count();
    let place = |k: usize| short(xs[k]);
    if away >= 3 {
        let k = many.iter().position(|g| *g == Goes::Away).unwrap_or(0);
        let mut s = Scene::new("ほとんど至る所では近づかない（偽。標本で確かめました）");
        s.note(format!("たとえば x = {} の近くで近づきません（調べた {} 点のうち {away} 点）", place(k), generic_count));
        return Ok(Shaped::Scene(s));
    }
    // 近づくのがゆっくりな点が少しあっても、決めない
    if many.iter().any(|g| *g != Goes::There) {
        let k = many.iter().position(|g| *g != Goes::There).unwrap_or(0);
        return Err(format!("{UNKNOWN}（x = {} で近づくかどうかが、番号 {} まででは決まりません）", place(k), 1u32 << STAGES.end()));
    }
    // 2 のべきの番号だけでは、何度も戻ってくる列（すべるこぶ）を見落とす
    if let Some(at) = super::converge::returns(row, &mut x, &bare(&from.text), &g.f, &xs[..generic_count]) {
        let mut s = Scene::new("ほとんど至る所では近づかない（偽。標本で確かめました）");
        s.note(format!("たとえば x = {} の近くで、番号を大きくしても何度も離れます", short(at)));
        return Ok(Shaped::Scene(s));
    }
    // どの点でも近づくと、式の計算で分かれば真
    let run = super::converge::Run::written(&bare(&from.text), body.as_ref().ok(), &n, &g.f, &g.on);
    let proved = matches!(spans.as_slice(), [s] if whole.irrational.spans.len() == 1 && whole.irrational.spans[0].lo == s.lo && whole.irrational.spans[0].hi == s.hi && run.is_some_and(|r| r.inside([s.lo, s.hi], row.params)));
    let mut s = Scene::new(if proved { "ほとんど至る所で近づく（真。端のほかの、どの点でも近づく）" } else { "調べた点では、ほとんど至る所で近づく（標本で確かめました。真か偽かは決められません）" });
    let mut out: Vec<f64> = few.iter().enumerate().filter(|(_, g)| **g == Goes::Away).map(|(k, _)| xs[generic_count + k]).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    if !out.is_empty() {
        let at: Vec<String> = out.iter().take(4).map(|v| short(*v)).collect();
        s.note(format!("近づかない点 x = {}{} は、測度 0 なので数えません", at.join("・"), if out.len() > 4 { " など" } else { "" }));
        if row.draw {
            set_on_axis(&mut s, &axis(row), &out.iter().map(|v| Span::point(*v)).collect::<Vec<_>>());
        }
    }
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 不連続点の集合
// ---------------------------------------------------------------------------

/// 跳び・折れのありうる所の条件（$\lfloor u\rfloor$ の $u\in\mathbb Z$・$\operatorname{sgn}u$ の $u=0$・場合分けの境目・分母の 0）。知らない関数があれば `None`
fn breaks(e: &Expr, out: &mut Vec<Formula>) -> Option<()> {
    let zero = |u: &Expr| Formula::Chain(Chain { exprs: vec![u.clone(), num(0.0)], rels: vec![Rel::Eq], pos: vec![0, 0] });
    let whole = |u: Expr| Formula::In(u, SetE::Numbers('ℤ'));
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => {}
        Expr::Neg(a) => breaks(a, out)?,
        Expr::Bin(op, a, b) => {
            breaks(a, out)?;
            breaks(b, out)?;
            if *op == crate::parser::BinOp::Div && b.uses_var("x") {
                out.push(zero(b));
            }
        }
        Expr::Call(f, args) => {
            args.iter().try_for_each(|a| breaks(a, out))?;
            use Func::*;
            match (f, args.as_slice()) {
                (Floor | Ceil, [u]) => out.push(whole(u.clone())),
                (Round, [u]) => out.push(whole(exprs::add(u.clone(), exactly(0.5)))),
                (Sign, [u]) => out.push(zero(u)),
                (Piece, args) => {
                    let mut k = 0;
                    while k + 2 < args.len() {
                        let Expr::Num(n) = &args[k] else { return None };
                        let n = *n as usize;
                        out.extend(args.get(k + 2..k + 2 + n)?.iter().filter(|m| m.uses_var("x")).map(|m| match m {
                            Expr::Neg(a) => match &**a {
                                Expr::Call(Abs, d) => zero(&d[0]),
                                _ => zero(m),
                            },
                            Expr::Call(Abs, d) => zero(&d[0]),
                            m => zero(m),
                        }));
                        k += n + 3;
                    }
                }
                (Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Sqrt | Cbrt | Surd | Ln | Log10 | Exp | Abs | Min | Max, _) => {}
                _ => return None,
            }
        }
        _ => return None,
    }
    Some(())
}

/// 関数 `f` の不連続点の集合。関数でない・決められないときは `Err(理由)`
pub(in crate::views::measure) fn discontinuities(name: &str) -> Result<SetE, String> {
    let defs = crate::expand::current_defs();
    let params = crate::expand::sliders();
    let mut x = Expander::new(&defs, &params);
    let f = var(name);
    match crate::expand::function_arity(name) {
        Some(1) => crate::expand::note_used(name),
        Some(_) => return Err("不連続点の集合は、1 変数の関数だけ調べられます".into()),
        None => return Err(format!("関数 {} を決める行がありません", shown(name))),
    }
    let at = Expr::Apply { name: name.into(), primes: 0, args: vec![var("x")] };
    let split = asks_rational(&x, &at, 1)?;
    let (p, q) = (simple(&at_rationals(&x, &at, 1)?, &[], &params), simple(&generic(&x, &at, 1)?, &[], &params));
    let mut conds = Vec::new();
    let unknown = || format!("{UNKNOWN}（関数 {} の不連続点）", shown(name));
    for e in if split { vec![&p, &q] } else { vec![&q] } {
        breaks(e, &mut conds).ok_or_else(unknown)?;
    }
    let sets = Sets::new(&params);
    // ℚ で値が違う所は、どこでも不連続
    let apart = split.then(|| SetE::Builder { point: var("x"), cond: Box::new(Formula::Ne(p.clone(), q.clone())) });
    let jump = |x: &mut Expander, v: f64| -> Result<bool, String> {
        // 値の無い点（1/x の 0）は、不連続点に数えない
        let here = x.scalar(&Expr::Apply { name: name.into(), primes: 0, args: vec![exactly(v)] })?;
        if exprs::value(&here, x.params).is_none_or(|v| !v.is_finite()) {
            return Ok(false);
        }
        match crate::expand::isolated(|| crate::views::darboux::oscillation(x, &[f.clone(), num(v)]))? {
            Val::S(Expr::Num(w)) => Ok(w != 0.0),
            _ => Err(unknown()),
        }
    };
    let mut points: Vec<Expr> = Vec::new();
    let mut lists: Vec<SetE> = Vec::new();
    for c in conds {
        let k = SetE::Builder { point: var("x"), cond: Box::new(c.clone()) };
        let line = SetE::Builder { point: var(VAR), cond: Box::new(crate::logic::substitute(&c, &|n: &str| (n == "x").then(|| var(VAR)))) };
        match sets.line(&line) {
            Some(l) if l.bounded() => {
                sets.learn(&line);
                let mut at: Vec<f64> = [&l.whole, &l.rational, &l.irrational].into_iter().flat_map(|s| s.spans.iter().map(|s| s.lo)).filter(|v| l.whole.contains(*v) || v.fract() != 0.0).collect();
                at.sort_by(f64::total_cmp);
                at.dedup();
                for v in at {
                    if jump(&mut x, v)? && !points.iter().any(|p| exprs::value(p, &params) == Some(v)) {
                        points.push(sets.end(v).0);
                    }
                }
            }
            // 終わりの無い並び: 近くの点がどれも同じなら、その並びの全部
            other => {
                let near = SetE::Inter(Box::new(SetE::closed(num(-20.0), num(20.0))), Box::new(line.clone()));
                let l = other.map_or_else(|| sets.line(&near), Some).ok_or_else(unknown)?;
                let mut at: Vec<f64> = mass::whole_points(&l, 12);
                at.extend([&l.rational, &l.irrational].into_iter().flat_map(|s| s.spans.iter().filter(|s| s.is_point()).map(|s| s.lo)).filter(|v| v.abs() <= 20.0 && v.fract() != 0.0).take(12));
                let found = at.iter().map(|v| jump(&mut x, *v)).collect::<Result<Vec<bool>, _>>()?;
                if found.iter().all(|f| *f) && !found.is_empty() {
                    let whole = l.whole.spans.iter().any(|s| s.lo.is_infinite() && s.hi.is_infinite()) && l.rational.spans.is_empty();
                    lists.push(if whole { SetE::Numbers('ℤ') } else { k });
                } else if found.iter().any(|f| *f) {
                    return Err(unknown());
                }
            }
        }
    }
    let mut all: Vec<SetE> = lists;
    if !points.is_empty() {
        all.push(SetE::Finite(points));
    }
    all.extend(apart);
    Ok(all.into_iter().reduce(|a, b| SetE::Union(Box::new(a), Box::new(b))).unwrap_or(SetE::Empty))
}

/// 行 `D_(f)`・`{disc}(f)` の絵と説明
pub(in crate::views::measure) fn disc_row(row: &Row) -> Option<Result<Shaped, String>> {
    let text = row.source;
    if !text.starts_with("D_(") && !text.starts_with("{disc}") || text.contains(['=', '<', '>', '∈', '≠']) {
        return None;
    }
    let read = crate::parser::parse_set(text, &crate::expand::names()).ok()?;
    let (name, whole) = match &read {
        SetE::Named(n) => (n.strip_prefix(DISCONTINUITIES)?.to_string(), true),
        // D_f ∩ [0, 1]
        SetE::Inter(a, _) | SetE::Diff(a, _) => match &**a {
            SetE::Named(n) => (n.strip_prefix(DISCONTINUITIES)?.to_string(), false),
            _ => return None,
        },
        _ => return None,
    };
    let part = |s: SetE| match &read {
        SetE::Inter(_, b) => SetE::Inter(Box::new(s), b.clone()),
        SetE::Diff(_, b) => SetE::Diff(Box::new(s), b.clone()),
        _ => s,
    };
    Some(discontinuities(&name).map(part).map(|s| {
        let f = shown(&name);
        let what = match &s {
            SetE::Empty => "無い（値のある点では、どこでも連続）".to_string(),
            SetE::Numbers('ℤ') => "整数の全部".into(),
            SetE::Finite(v) => {
                let at: Vec<String> = v.iter().take(4).map(|e| exprs::value(e, row.params).map_or("?".into(), short)).collect();
                format!("{} 個: x = {}{}", v.len(), at.join("・"), if v.len() > 4 { " など" } else { "" })
            }
            // 範囲で区切ったもの: 点を並べられれば、その数
            _ if !whole => match Sets::new(row.params).line(&s).filter(|c| c.countable() && c.bounded()) {
                Some(c) => {
                    let mut at: Vec<f64> = c.irrational.spans.iter().map(|s| s.lo).chain(mass::whole_points(&c, 1000)).collect();
                    at.sort_by(f64::total_cmp);
                    at.dedup();
                    format!("その範囲に {} 個", at.len())
                }
                None => "その範囲に限りなくある".into(),
            },
            _ => "終わりなくある".into(),
        };
        let mut scene = Scene::new(format!("{f} の不連続点の集合: {what}"));
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, row.params);
        let size = match &s {
            SetE::Finite(_) | SetE::Empty | SetE::Numbers('ℤ') => Some(0.0),
            s if Sets::new(row.params).discrete(s) => Some(0.0),
            _ => crate::expand::isolated(|| (Meter { x: &mut x }).measure(&Measure::lebesgue(), &s)).ok().map(|m| m.value),
        };
        if let Some(v) = size {
            scene.note(if v == 0.0 { "測度は 0。だから、有界な区間で有界なら、リーマン積分できます".to_string() } else { format!("測度は {}。0 でないので、そこを含む区間ではリーマン積分できません", short(v)) });
        }
        if row.draw {
            let line = axis(row);
            if let Some(spans) = mass::seen(&s, row.params, line.lo, line.hi) {
                set_on_axis(&mut scene, &line, &spans);
            }
        }
        Shaped::Scene(scene)
    }))
}

// ---------------------------------------------------------------------------
// ふつうの ∫ の行の 1 行
// ---------------------------------------------------------------------------

/// 跳びのありうる関数を使う式か
fn jumps(e: &Expr) -> bool {
    match e {
        Expr::Neg(a) => jumps(a),
        Expr::Bin(_, a, b) => jumps(a) || jumps(b),
        Expr::Call(f, args) => matches!(f, Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Piece | Func::Mod) || args.iter().any(jumps),
        _ => false,
    }
}

/// $\int_a^bf\,dx$ だけの行で、f が有限個の所で跳ぶときの知らせ（連続な関数・計算できないときは何も言わない）
pub(in crate::views::measure) fn riemann_note(text: &str, params: &Params) {
    if !text.starts_with("@int(") {
        return;
    }
    let Ok(Expr::Binder { op, var: v, args, body }) = crate::parser::parse_with(text, &crate::expand::names()) else { return };
    let ([a, b], "int") = (args.as_slice(), op.as_str()) else { return };
    if matches!(*body, Expr::Binder { .. }) {
        return;
    }
    // 𝟏_ℚ を使う関数の幕は描けない（種類が「積分の値」だと、画面が「∫ 積分を描く」を始めて誤りになる）
    if super::mentions_rational(&body, 0) {
        crate::expand::set_kind("有理数の点を除いた積分の値".into());
        return;
    }
    let note = crate::expand::isolated(|| {
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, params);
        let open = x.scalar(&body).ok()?;
        if !jumps(&open) || crate::eval::param_error_in(&open, &[&v], params).is_some() {
            return None;
        }
        let r = crate::views::darboux::integrable(&mut x, &body, &v, a, b).ok()?;
        let count = r.reason.strip_prefix("不連続点は ").and_then(|t| t.split_once(' ')).map(|(n, _)| n.to_string())?;
        (r.equal == Some(true)).then(|| format!("不連続点は {count} 個で、測度 0。有界なので、リーマン積分できます"))
    });
    if let Some(n) = note {
        crate::expand::add_note(&n);
    }
}

// ---------------------------------------------------------------------------
// 有理数と無理数で値の違う関数の行
// ---------------------------------------------------------------------------

/// 点線の点の数（見えている幅あたり）
const DOTS: usize = 90;

/// 行 `f(x)=x𝟏_ℚ(x)`・`y=𝟏_ℚ(x)`: 有理数での値と無理数での値を、2 本の線で（今までは「ℚ は描けません」の誤り）
pub(in crate::views::measure) fn split_row(row: &Row) -> Option<Shaped> {
    let text = row.source;
    if !text.contains('ℚ') || text.contains('⦃') || text.contains("@int") {
        return None;
    }
    let (left, right) = text.split_once('=')?;
    let left = left.trim();
    let name = left.strip_suffix("(x)").map(crate::views::unwritten);
    if left != "y" && !name.as_ref().is_some_and(|n| crate::expand::function_arity(n) == Some(1)) {
        return None;
    }
    let e = crate::parser::parse_with(right.trim(), &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let x = Expander::new(&defs, row.params);
    if !asks_rational(&x, &e, 1).ok()? {
        return None;
    }
    let (p, q) = (simple(&at_rationals(&x, &e, 1).ok()?, &[], row.params), simple(&generic(&x, &e, 1).ok()?, &[], row.params));
    let known = |e: &Expr| crate::eval::param_error_in(e, &["x"], row.params).is_none();
    if !known(&p) || !known(&q) {
        return None;
    }
    let mut s = Scene::new("有理数と無理数で値の違う関数");
    s.note("並んだ点は x が有理数のときの値、線は x が無理数のときの値です。どちらの x も、どの区間にも詰まっています");
    if row.draw {
        let (lo, hi) = (row.view[0], row.view[1]);
        let n = 1200;
        let xs = crate::log_axes::spread(lo, hi, n);
        let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
        let tall = (row.view[3] - row.view[2]).abs();
        let out = |y: f64| !y.is_finite() || y < row.view[2] - tall || y > row.view[3] + tall;
        let line: Vec<P3> = exprs::values(&q, "x", &xs, row.params)?.iter().zip(&xs).map(|(y, x)| if out(*y) { BREAK } else { at(*x, *y) }).collect();
        s.line(Layer::new(Role::Main, &line).named("無理数での値"));
        // 間隔のそろった点（座標は 2 進の小数なので、本当に有理数）
        let step = 2f64.powf(((hi - lo) / DOTS as f64).log2().round());
        let dots: Vec<f64> = (0..).map(|k| ((lo / step).ceil() + f64::from(k)) * step).take_while(|x| *x <= hi).collect();
        let points: Vec<P3> = exprs::values(&p, "x", &dots, row.params)?.iter().zip(&dots).filter(|(y, _)| !out(**y)).map(|(y, x)| at(*x, *y)).collect();
        if !points.is_empty() {
            s.point(Layer::new(Role::Aux, &points).named("有理数での値"));
        }
    }
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some("有理数と無理数で値の違う関数".into()));
    }
    Some(Shaped::Scene(s))
}
