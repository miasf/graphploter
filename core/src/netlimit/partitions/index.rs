//! 番号で変わる分割の上の $\lim_{n\to\infty}$: $\Delta_n=\ldots$、スライダー n を使う分割 $\Delta=\operatorname{partition}([0,1],n)$・$\{x_k\}_{k=0}^{n+1}$。
//!
//! $n\to\infty$ と $\lvert\Delta\rvert\to0$ は別のもの: $[0,\frac12]$ を割らずに残りだけを n 等分すると、$|\Delta|=\frac12$ のまま。
//! そのときは、縮まない小区間の項と、残りの積分の和が極限になる（$x^2$ の左端なら $0\cdot\frac12+\int_{1/2}^1x^2dx=\frac7{24}$）。
//!
//! 今までの極限の道は、式の中に見えている n しか動かさないので、分割の行の n は止まったままになる。分割が n で変わるときだけ、ここで受け持つ

use super::draw::{integral_tex, keep_fill, strips};
use super::{between, cleaned, extrapolated, near, shrinking, size, told, visit, width, End, Shell, Verdict, UNKNOWN};
use crate::expand::{add_note, without_param, Expander};
use crate::netlimit::spread::judge;
use crate::parser::{BinOp, Expr};
use crate::scene::{Follow, Frames, MiniSeries, Scene, Series};
use crate::views::choice::{apart, simplest};
use crate::views::darboux::{integrable, Integrable};
use crate::views::partition::{self, name_of, nodes_of, Nodes};
use crate::views::riemann::{self, form, read, Kind, Sum, Tags};
use crate::views::{Row, Shaped};

/// 調べる番号の段の数の既定 $n=2,4,\ldots,2^{10}$
const LEVELS: usize = 10;
/// 1 つの番号で調べる小区間の数の目安（$2^n$ 個のように急に増える分割は、小さい番号だけで判定する）
const CELLS: usize = 100_000;

/// 幅の行き先
#[derive(Debug, Clone, Copy, PartialEq)]
enum Width {
    Zero,
    Stays(f64),
    Unknown,
}

struct Found {
    verdict: Verdict,
    /// 任意の代表点で、値の広がりが上の和と下の和か
    arbitrary: bool,
    width: Width,
    /// 極限になる式（∫ と数）と、その LaTeX
    form: Option<(Expr, Option<String>)>,
    /// 幅が 0 に近づくときの、どの選び方でもの判定
    whole: Option<Integrable>,
    shells: Vec<Shell>,
    /// 段ごとの（番号, 分割, 和）
    levels: Vec<(f64, Nodes, Option<Sum>)>,
}

/// n を入れたときの計算の道具
fn with<T>(x: &Expander, var: &str, n: f64, f: impl FnOnce(&mut Expander) -> T) -> T {
    let mut params = x.params.clone();
    params.insert(var.into(), num_complex::Complex64::new(n, 0.0));
    f(&mut Expander::new(x.defs, &params))
}

/// 中身の使う分割（番号つきの $\Delta_n$ は、番号の式のまま）
fn partition_in(x: &Expander, body: &Expr, var: &str) -> Option<Expr> {
    if !x.defs.views.iter().any(|c| c.label == "分割") {
        return None;
    }
    let mut family = None;
    visit(body, &mut |n| {
        if let Expr::Index { name, index } = n {
            if index.uses_var(var) && x.defs.views.get(name).is_some_and(|c| c.label == "分割") {
                family.get_or_insert(n.clone());
            }
        }
    });
    family.or_else(|| name_of(x, &partition::uses(x, body, None)?).map(Expr::Var))
}

fn nodes_at(x: &Expander, var: &str, of: &Expr, n: f64) -> Result<Nodes, String> {
    with(x, var, n, |y| crate::expand::isolated(|| nodes_of(y, &of.substitute(&|v| (v == var).then_some(Expr::Num(n))))))
}

/// 分割が n で変わるか（読めなければ `None`）
fn moves(x: &Expander, var: &str, of: &Expr) -> Option<bool> {
    let (a, b) = (nodes_at(x, var, of, 5.0).ok()?, nodes_at(x, var, of, 9.0).ok()?);
    Some(a.count() != b.count() || (0..=a.count()).any(|k| a.at(k) != b.at(k)))
}

/// $n\to\infty$ の極限の節なら、（変数, 中身, 使う分割）
fn read_limit<'e>(x: &Expander, var: &'e str, args: &[Expr], body: &'e Expr) -> Option<(&'e str, &'e Expr, Expr)> {
    if args.first()?.infinity_sign() != Some(1) || x.defs.views.is_empty() {
        return None;
    }
    let of = partition_in(x, body, var)?;
    Some((var, body, of))
}

/// 中身が和 1 つなら、番号 n でのその和
fn sum_at(y: &mut Expander, body: &Expr) -> Option<Sum> {
    match body {
        Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !riemann::is_taken(y, args) => Sum::of(y, op, args).ok(),
        _ => match read::read(y, body) {
            read::Found::Sum(s) => Some(*s),
            _ => None,
        },
    }
}

fn find(x: &mut Expander, var: &str, body: &Expr, of: &Expr, steps: usize) -> Result<Found, String> {
    let replaced = |nodes: &Nodes| if let Expr::Var(name) = of { vec![(name.clone(), nodes.clone())] } else { Vec::new() };
    // 番号 n での値の範囲（ふつうは 1 つの値。任意の代表点なら下の和から上の和まで）と、分割・和
    let at = |n: f64| -> Result<([f64; 2], Nodes, Option<Sum>), String> {
        let nodes = nodes_at(x, var, of, n)?;
        if nodes.count() > CELLS {
            return Err(String::new());
        }
        let list = replaced(&nodes);
        with(x, var, n, |y| {
            partition::replaced(&list, || {
                apart(None, || {
                    crate::expand::isolated(|| {
                        let e = body.substitute(&|v| (v == var).then_some(Expr::Num(n)));
                        let sum = sum_at(y, &e);
                        if let Some(s) = sum.as_ref().filter(|s| s.arbitrary()) {
                            let r = s.extremes(y)?;
                            return Ok(([r.lower, r.upper], nodes.clone(), sum));
                        }
                        let v = riemann::number(y, &e)?;
                        Ok(([v; 2], nodes.clone(), sum))
                    })
                })
            })
        })
    };
    let mut shells: Vec<Shell> = Vec::new();
    let mut widths: Vec<Shell> = Vec::new();
    let mut levels: Vec<(f64, Nodes, Option<Sum>)> = Vec::new();
    let mut even: Vec<f64> = Vec::new();
    let mut ends: [Vec<f64>; 2] = Default::default();
    let mut failed: Option<String> = None;
    let point = |e: f64, n: f64| End { e, noise: 1e-15 * if e.is_finite() { e.abs() } else { 0.0 }, at: vec![n] };
    // 急に増える分割（2^n 等分）は、番号を 1 つずつ
    let quick = nodes_at(x, var, of, 40.0).map_or(true, |n| n.count() > CELLS);
    let count = if quick { 3 * steps } else { steps };
    for k in 1..=count {
        let base = if quick { k as f64 } else { (k as f64).exp2() };
        let ns = if quick { vec![base] } else { vec![base, base + 1.0, 1.5 * base, 2.0 * base - 1.0] };
        let (mut span, mut wide): (super::Span, super::Span) = (None, None);
        for n in ns {
            match at(n) {
                Ok((v, nodes, sum)) => {
                    v.iter().for_each(|v| super::widen(&mut span, *v, &[n]));
                    super::widen(&mut wide, nodes.mesh(), &[n]);
                    if n == base {
                        ends[0].push(v[0]);
                        ends[1].push(v[1]);
                        even.push(if v[0] == v[1] { v[0] } else { f64::NAN });
                        levels.push((n, nodes, sum));
                    }
                }
                Err(e) => {
                    failed.get_or_insert(e);
                }
            }
        }
        let (Some((lo, hi)), Some((a, b))) = (span, wide) else {
            if quick { break } else { continue };
        };
        shells.push(Shell { k, lo, hi });
        widths.push(Shell { k, lo: point(a.e, base), hi: point(b.e, base) });
    }
    if levels.is_empty() {
        return Err(failed.filter(|e| !e.is_empty()).unwrap_or_else(|| super::super::NO_VALUE.into()));
    }
    // 幅の行き先
    let m: Vec<f64> = widths.iter().map(|s| s.hi.e).collect();
    let last = m[m.len() - 1];
    let half = m[m.len() / 2];
    let width_to = if m.len() < 4 {
        Width::Unknown
    } else if last <= 0.1 * m[m.len() / 3] || last <= 1e-6 * m[0] {
        Width::Zero
    } else if last >= 0.98 * half {
        Width::Stays(extrapolated(&m).map_or(last, |v| cleaned(v, last)))
    } else {
        Width::Unknown
    };
    let arbitrary = levels[0].2.as_ref().is_some_and(|s| s.arbitrary());
    let line = extrapolated(&even);
    let mut verdict = judge(&shells, line);
    if let (Verdict::Unknown, Some(v)) = (verdict, line.filter(|v| shrinking(&shells, *v))) {
        verdict = Verdict::Value(v);
    }
    // 和 1 つなら、極限になる式
    let (mut form, mut whole) = (None, None);
    let (n, nodes, sum) = &levels[levels.len() - 1];
    if let Some(s) = sum.as_ref().filter(|s| s.weight.is_none()) {
        with(x, var, *n, |y| {
            let f = s.f.at(&Expr::Var("x".into()));
            let (a, b) = (nice(nodes.at(0), nodes.expr(0)), nice(nodes.at(nodes.count()), nodes.expr(nodes.count())));
            whole = crate::expand::isolated(|| integrable(y, &f, "x", &a, &b)).ok();
            let Some(i) = &whole else { return };
            match width_to {
                Width::Zero => {
                    let e = match s.kind {
                        Kind::Tagged => i.upper_form.clone().filter(|_| i.equal == Some(true)),
                        Kind::Upper => i.upper_form.clone(),
                        Kind::Lower => i.lower_form.clone(),
                    };
                    let placed = Sum { nodes: partition::from_points(vec![nodes.at(0), nodes.at(nodes.count())], vec![a, b]).unwrap_or_else(|_| nodes.clone()), ..s.clone() };
                    form = e.map(|e| (e, integral_tex(y, &placed).filter(|_| i.equal == Some(true))));
                }
                Width::Stays(_) if s.kind == Kind::Tagged && i.equal == Some(true) && !s.arbitrary() && levels.len() > 1 => {
                    form = left_over(y, &levels[levels.len() - 2].1, nodes, s);
                }
                _ => {}
            }
        });
    }
    // 式の値と、番号を大きくした値が合うときだけ使う
    if let Some((e, _)) = &form {
        let v = with(x, var, *n, |y| crate::expand::isolated(|| riemann::number(y, e)));
        let tol = 0.01 * size(&shells) + 4.0 * width(&shells);
        match (v, verdict) {
            (Ok(v), Verdict::Value(w)) if near(v, w, tol) => verdict = Verdict::Value(v),
            (Ok(v), Verdict::Unknown) if shrinking(&shells, v) || shells.len() < 6 => verdict = Verdict::Value(v),
            (Ok(v), Verdict::Differ(..)) if width_to == Width::Zero => {
                // 積分できるのに広がりが残るのは、食い違い
                let _ = v;
                verdict = Verdict::Unknown;
                form = None;
            }
            _ => form = None,
        }
    }
    if let Verdict::Value(v) = &mut verdict {
        *v = cleaned(*v, size(&shells));
    }
    // 残る広がりの両端も、番号を大きくした列を延ばした値で
    if let Verdict::Differ(l, h) = &mut verdict {
        let tol = 0.05 * (*h - *l).abs();
        for (v, list) in [l, h].into_iter().zip(&ends) {
            *v = super::rounded(extrapolated(list).filter(|w| near(*w, *v, tol)).unwrap_or(*v));
        }
    }
    Ok(Found { verdict, arbitrary, width: width_to, form, whole, shells, levels })
}

/// 数を、分母の小さい分数の式に（なければ、もとの式）
fn nice(v: f64, e: Expr) -> Expr {
    if v.fract() == 0.0 {
        return Expr::Num(v);
    }
    let t = 1e-11 * v.abs().max(1.0);
    match simplest(v - t, v + t) {
        Some((p, q)) if q <= 1000.0 => Expr::Bin(BinOp::Div, Box::new(Expr::Num(p)), Box::new(Expr::Num(q))),
        _ => e,
    }
}

/// 縮まない小区間の項と、残りの積分の和（`before` は 1 つ前の段の分割。動かない小区間が見分けられなければ `None`）
fn left_over(y: &mut Expander, before: &Nodes, nodes: &Nodes, s: &Sum) -> Option<(Expr, Option<String>)> {
    let cells = |n: &Nodes| (1..=n.count()).map(|k| (n.at(k - 1), n.at(k))).collect::<Vec<_>>();
    let (old, new) = (cells(before), cells(nodes));
    let tol = 1e-9 * (nodes.ends().1 - nodes.ends().0);
    let same = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() <= tol && (p.1 - q.1).abs() <= tol;
    let stays = |c: (f64, f64)| old.iter().any(|o| same(*o, c));
    let small = new.iter().map(|c| c.1 - c.0).fold(f64::INFINITY, f64::min);
    let fixed: Vec<usize> = (0..new.len()).filter(|&k| new[k].1 - new[k].0 > 4.0 * small && stays(new[k])).collect();
    if fixed.is_empty() || fixed.len() > 8 {
        return None;
    }
    // 残りの小区間は縮んでいること
    let widest = |c: &[(f64, f64)], other: &[(f64, f64)]| c.iter().filter(|p| !other.iter().any(|q| same(**p, *q))).map(|p| p.1 - p.0).fold(0.0, f64::max);
    if new.len() == fixed.len() || widest(&new, &old) > 0.7 * widest(&old, &new) {
        return None;
    }
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let end = |k: usize| nice(nodes.at(k), nodes.expr(k));
    let mut parts: Vec<Expr> = Vec::new();
    let mut tex: Vec<Option<String>> = Vec::new();
    let mut from = 0;
    let show = |e: &Expr| Some(crate::ellipsis::tex_of(e)).filter(|t| !t.contains("\\ldots"));
    for k in fixed.iter().copied().chain([new.len()]) {
        if k > from {
            let (a, b) = (end(from), end(k));
            let body = s.f.at(&Expr::Var("x".into()));
            parts.push(Expr::Binder { op: "int".into(), var: "x".into(), args: vec![a.clone(), b.clone()], body: Box::new(body) });
            let rest = Sum { nodes: partition::from_points(vec![nodes.at(from), nodes.at(k)], vec![a, b]).ok()?, ..s.clone() };
            tex.push(integral_tex(y, &rest));
        }
        if k < new.len() {
            // 縮まない小区間の代表点（どの段でも同じ割合の所）
            let t = s.tag(y, k + 1).ok()?;
            let at = nice(riemann::number(y, &t).ok()?, t);
            let size = match (end(k), end(k + 1)) {
                (Expr::Num(a), b) if a == 0.0 => b,
                (a, b) => nice(new[k].1 - new[k].0, bin(BinOp::Sub, b, a)),
            };
            let value = s.f.opened(y, &at).unwrap_or_else(|| s.f.at(&at));
            let sign = matches!(value, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_));
            tex.push(show(&value).zip(show(&size)).map(|(v, w)| if sign { format!("\\left({v}\\right)\\cdot {w}") } else { format!("{v}\\cdot {w}") }));
            parts.push(bin(BinOp::Mul, value, size));
        }
        from = k + 1;
    }
    let tex: Option<Vec<String>> = tex.into_iter().collect();
    let e = parts.into_iter().reduce(|a, b| bin(BinOp::Add, a, b))?;
    Some((e, tex.map(|t| t.join("+"))))
}

/// 幅が 0 に近づかないときの知らせ
fn warning(var: &str, w: Width) -> Option<String> {
    match w {
        Width::Stays(m) => Some(format!("{var} → ∞ でも、分割の幅 |Δ| は {} のままで、0 に近づきません。{var} → ∞ と |Δ| → 0 は別の極限です", told(m))),
        Width::Unknown => Some(format!("{var} → ∞ で |Δ| が 0 に近づくかは、数値では決められません")),
        Width::Zero => None,
    }
}

/// 式の中の値。分割が n で変わらなければ `None`（今までの極限）
pub(crate) fn sequence_value(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Expr>, String> {
    let Some((var, body, of)) = read_limit(x, var, args, body) else { return Ok(None) };
    without_param(var, || {
        if moves(x, var, &of) != Some(true) {
            return Ok(None);
        }
        crate::expand::mark_numeric();
        let f = crate::timing::whole(|| find(x, var, body, &of, LEVELS))?;
        if let Some(t) = warning(var, f.width) {
            add_note(&t);
        }
        match f.verdict {
            Verdict::Value(v) | Verdict::Infinite(v) => Ok(Some(Expr::Num(v))),
            Verdict::Differ(l, h) if f.arbitrary => Err(format!("極限は決まりません（代表点の選び方で {}変わります）", between(l, h))),
            Verdict::Differ(l, h) => Err(format!("極限は存在しません（{var} を大きくしても {}変わります）", between(l, h))),
            Verdict::Unknown => Err(UNKNOWN.into()),
        }
    })
}

/// 行の絵
pub(super) fn row(row: &Row, x: &mut Expander, e: &Expr) -> Result<Shaped, String> {
    let Expr::Binder { op, var, args, body } = e else { return Ok(Shaped::No) };
    if !matches!(op.as_str(), "lim" | "seqlim") {
        return Ok(Shaped::No);
    }
    let Some((var, body, of)) = read_limit(x, var, args, body) else { return Ok(Shaped::No) };
    without_param(var, || {
        match moves(x, var, &of) {
            Some(true) => {}
            // 分割が n で変わらない: 値は今までの道。0 に近づかないことだけを知らせる
            Some(false) if !body.uses_var(var) => {
                let mut s = Scene::default();
                let m = nodes_at(x, var, &of, 5.0)?.mesh();
                s.note(format!("分割は {var} で変わらないので、幅 |Δ| は {} のままで、0 に近づきません（細かくする極限は lim の下に |Δ| → 0 と書きます）", told(m)));
                return Ok(Shaped::Over(s));
            }
            _ => return Ok(Shaped::No),
        }
        if !row.draw {
            return Ok(Shaped::Scene(Scene::new("分割の番号を大きくした極限")));
        }
        let steps = row.settings.number("steps", LEVELS as f64).max(6.0) as usize;
        let f = crate::timing::whole(|| find(x, var, body, &of, steps))?;
        Ok(Shaped::Scene(scene(row, x, var, &f)))
    })
}

fn scene(row: &Row, x: &mut Expander, var: &str, f: &Found) -> Scene {
    let mut s = Scene::new(match f.verdict {
        Verdict::Value(v) => format!("極限 ≈ {}（{var} → ∞）", told(v)),
        Verdict::Infinite(v) => format!("極限 = {}（{var} → ∞）", told(v)),
        Verdict::Differ(l, h) => format!("極限なし（{} {}）", if f.arbitrary { "代表点の選び方で" } else { "番号を大きくしても" }, between(l, h)),
        Verdict::Unknown => "極限を数値では決められません".into(),
    });
    let first = &f.levels[0].2;
    if let (Verdict::Value(v), Some((e, tex))) = (f.verdict, &f.form) {
        let (n, sure) = form::number_tex(v);
        let head = first.as_ref().filter(|s| !s.written.is_empty()).map_or(String::new(), |s| {
            // 番号を入れた分割の名前でなく、書いた形に近い R(f,Δ,ζ)
            if s.written.iter().any(|w| matches!(w, Expr::Index { .. })) { String::new() } else { format!("\\lim_{{{var}\\to\\infty}}{}", form::head(s)) }
        });
        let mut t = head;
        if let Some(i) = tex {
            t.push_str(&format!("={i}"));
        }
        match form::exact_value(x, e, v).filter(|t| *t != n) {
            Some(q) => t.push_str(&format!("={q}{}{n}", if sure { "=" } else { "\\approx " })),
            None => t.push_str(&format!("{}{n}", if sure { "=" } else { "\\approx " })),
        }
        s.note(format!("${t}$"));
    }
    if let Some(t) = warning(var, f.width) {
        s.note(t);
    }
    if let (Width::Stays(_), Some(i), Verdict::Value(v)) = (f.width, f.whole.as_ref().filter(|i| i.equal == Some(true)), f.verdict) {
        if let Some(u) = i.upper {
            let same = near(u, v, 1e-6 * u.abs().max(1.0));
            s.note(format!("|Δ| → 0 の極限（積分の値）は {} で、{}", told(u), if same { "この極限と同じ値になります" } else { "この極限とは違います" }));
        }
    }
    if let (Width::Zero, Some(i)) = (f.width, &f.whole) {
        let tagged = first.as_ref().is_some_and(|s| s.kind == Kind::Tagged && !matches!(s.tags, Tags::Items(_)));
        if tagged {
            s.note(format!("分割の幅 |Δ| は 0 に近づきます。{}", i.verdict()));
        }
    } else if f.width == Width::Zero {
        s.note("分割の幅 |Δ| は 0 に近づきます");
    }
    s.note(format!("数値判定: {var} = {} から {} までの値の広がりを調べました", f.levels[0].0, f.levels[f.levels.len() - 1].0));
    // 小さなグラフ: 横が番号
    let xs: Vec<f64> = f.levels.iter().map(|l| l.0).collect();
    let pick = |g: fn(&Shell) -> f64| -> Vec<f64> { (0..xs.len()).map(|i| f.shells.get(i).map_or(f64::NAN, g)).map(|v| if v.is_finite() { v } else { f64::NAN }).collect() };
    let names = if f.arbitrary { ["上の和", "下の和"] } else { ["最大", "最小"] };
    let mut series = vec![Series { name: names[0].into(), ys: pick(|s| s.hi.e) }, Series { name: names[1].into(), ys: pick(|s| s.lo.e) }];
    if let Verdict::Value(v) = f.verdict {
        series.push(Series { name: "極限".into(), ys: vec![v; xs.len()] });
    }
    series.push(Series { name: "幅 |Δ|".into(), ys: f.levels.iter().map(|l| l.1.mesh()).collect() });
    s.graphs = vec![MiniSeries { title: format!("{var} と値の広がり"), xs: xs.clone(), series, log: [true, false], follow: Follow::Frames }];
    s.band = true;
    let texts = f
        .levels
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let v = f.shells.get(i).map_or(String::new(), |s| if told(s.lo.e) == told(s.hi.e) { format!("値は {}", told(s.lo.e)) } else { format!("値は {}", between(s.lo.e, s.hi.e).trim_end()) });
            format!("{var} = {}: |Δ| = {}、{v}", l.0, told(l.1.mesh()))
        })
        .collect();
    let mut frames = Frames { name: var.into(), times: xs, at: 0, tracks: Vec::new(), texts };
    let show = row.settings.text("show").unwrap_or("");
    if show != "none" {
        let (nodes, sums): (Vec<Nodes>, Vec<Option<Sum>>) = f.levels.iter().map(|l| (l.1.clone(), l.2.clone().filter(|s| s.weight.is_none()))).unzip();
        // 多すぎる小区間は、描ける段の図のまま
        let fit = nodes.iter().rposition(|n| n.count() <= 520).unwrap_or(0);
        let hold = |i: usize| i.min(fit);
        let nodes: Vec<Nodes> = (0..nodes.len()).map(|i| nodes[hold(i)].clone()).collect();
        let sums: Vec<Option<Sum>> = (0..sums.len()).map(|i| sums[hold(i)].clone()).collect();
        let band = show != "ring" && f.arbitrary;
        let cells = |s: &Option<Sum>, x: &mut Expander| match s {
            Some(s) if band || s.kind != Kind::Tagged => crate::timing::whole(|| crate::expand::isolated(|| s.extremes(x))).map_or(Vec::new(), |e| e.cells),
            _ => Vec::new(),
        };
        let cells: Vec<_> = sums.iter().map(|s| cells(s, x)).collect();
        strips(row, x, &nodes, &sums, &cells, band, &mut s, &mut frames);
    }
    keep_fill(&mut s, show == "none" && f.levels.iter().any(|l| l.2.as_ref().is_some_and(|s| s.weight.is_none())));
    s.frames = Some(frames);
    s
}
