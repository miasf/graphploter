//! 順番のある指数と、行列のべきの和を、項ごとに開く図。
//!
//! | 行 | 元の値 | $n$ 次の項 |
//! |---|---|---|
//! | $\operatorname{P}\exp\int_a^bA\,ds$・$\prod_a^b(I+A\,ds)$・$I+\int A+\iint A(s)A(r)+\cdots$ | 積の積分（[`crate::views::product_integral`]） | $\int_{s_1>\cdots>s_n}A(s_1)\cdots A(s_n)$ |
//! | $(I-M)^{-1}$・$\sum_{n=0}^\infty M^n$・`neumann(M)` | 逆行列（ある時だけ） | $M^n$ |
//!
//! 級数で書いた 1 行目は [`read`] が `@pexp` に直す（2 つ目の積分が、後の時刻を左にした $A(s)A(r)$ のときだけ）。
//! 1 行目の級数は、A が範囲で有界ならいつでも元の値に近づく。2 行目は $\rho(M)<1$ のときだけで、近づかなくても逆行列があることがある。

use fieldnum::ordered::{exponential, identity, inverse, powers, terms, times};

use super::super::{product_integral, Row};
use super::{even, order, Show};
use crate::parser::{BinOp, Expr};
use crate::scene::{Arrow, Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, P3};

const FRAMES: usize = 48;

/// 行列のべきの和を持つかもしれない行か（文の字だけで見る）
pub(crate) fn mentioned(source: &str) -> bool {
    !source.contains(['=', '∈', '<', '>', '≠']) && (source.starts_with("{neumann}") || (source.starts_with('(') && source.ends_with("^(-1)")) || source.starts_with("@sum("))
}

enum Kind {
    /// 時刻で動く A(s)
    Field(product_integral::Ready),
    /// 行列 M と、その式の文（べきの和が収束するかを言うため）
    Power { m: usize, a: Vec<f64>, told: Told },
}

struct Told {
    text: String,
    inside: bool,
}

fn matrix(e: &Expr, row: &Row) -> Option<(usize, Vec<f64>)> {
    let (r, c, items) = crate::expand::isolated(|| crate::expand::matrix_value(e, row.params)).ok()??;
    let v = crate::expand::numbers(&items, row.params)?;
    (r == c && (2..=3).contains(&r) && v.iter().all(|v| v.is_finite())).then_some((r, v))
}

fn power(row: &Row) -> Option<Kind> {
    let e = crate::parser::parse_with(row.source, &crate::expand::names()).ok()?;
    let (m, a) = match &e {
        Expr::Op { op, args } if op == "neumann" => matrix(args.first()?, row)?,
        // (I − M)^{-1}
        Expr::Bin(BinOp::Pow, base, k) if matches!(&**k, Expr::Neg(v) if matches!(**v, Expr::Num(v) if v == 1.0)) || matches!(**k, Expr::Num(v) if v == -1.0) => {
            let Expr::Bin(BinOp::Sub, unit, _) = &**base else { return None };
            if !matches!(&**unit, Expr::Var(n) if n == "I" || n == "E") {
                return None;
            }
            let (m, v) = matrix(base, row)?;
            (m, identity(m).iter().zip(&v).map(|(i, v)| i - v).collect())
        }
        // 項が M^n: 0・1 番目から決めて、2〜4 番目で確かめる
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && crate::views::matrix_language::may_be_matrix(body) && matches!(args[0], Expr::Num(v) if v == 0.0) && args[1].infinity_sign() == Some(1) => {
            let at = |k: f64| matrix(&body.substitute(&|n| (n == var).then_some(Expr::Num(k))), row);
            let ((m, first), (_, a)) = (at(0.0)?, at(1.0)?);
            let size = |a: &[f64]| a.iter().fold(1.0f64, |s, v| s.max(v.abs()));
            let same = |p: &[f64], q: &[f64]| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= 1e-10 * size(q));
            let all = powers(m, &a, 4);
            if !same(&first, &all[0]) || !(2..=4).all(|k| at(k as f64).is_some_and(|(_, v)| same(&v, &all[k]))) {
                return None;
            }
            (m, a)
        }
        _ => return None,
    };
    let items: Vec<String> = a.chunks(m).map(|r| r.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(",")).collect();
    let (text, inside) = super::super::canonical::power_sum(row, &format!("⟦{}⟧", items.join(";"))).ok()?;
    Some(Kind::Power { m, a, told: Told { text, inside } })
}

fn text(m: usize, a: &[f64]) -> String {
    format!("[{}]", a.chunks(m).map(|r| r.iter().map(|v| even(*v)).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; "))
}

fn minus(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

fn largest(a: &[f64]) -> f64 {
    a.iter().fold(0.0, |s, v| s.max(v.abs()))
}

fn added(all: &[Vec<f64>], n: usize) -> Vec<f64> {
    all[1..=n].iter().fold(all[0].clone(), |s, d| s.iter().zip(d).map(|(x, y)| x + y).collect())
}

/// 大きさ（行の絶対値の和の最大。積の大きさを、大きさの積で押さえられる）
fn norm(m: usize, a: &[f64]) -> f64 {
    a.chunks(m).map(|r| r.iter().map(|v| v.abs()).sum()).fold(0.0, f64::max)
}

pub(crate) fn scene(row: &Row) -> Result<Option<Scene>, String> {
    let kind = if product_integral::mentioned(row.source) { product_integral::ready(row)?.map(Kind::Field) } else { power(row) };
    let Some(kind) = kind else { return Ok(None) };
    let n = order(row, 2).min(60);
    let show = match row.settings.text("exshow") {
        None => Show::Sum,
        _ => Show::of(row),
    };
    let what = match show {
        Show::Whole => "元の値".to_string(),
        Show::Term => format!("{n} 次の項"),
        Show::Sum => format!("{n} 次まで足した和"),
        Show::Rest => format!("元の値 − {n} 次まで足した和"),
    };
    // 収束しない無限個の和には値が無い。有限個の和と逆行列は、展開の図で見られる
    if let (Kind::Power { told, .. }, true) = (&kind, row.source.starts_with("@sum(") && !super::opened(row)) {
        if !told.inside {
            return Ok(Some(Scene { problem: Some(format!("この無限個の和には値がありません。{}", told.text.replace('A', "M"))), ..Scene::new("行列のべきの和") }));
        }
    }
    let head = if matches!(kind, Kind::Field(_)) { "順番のある指数" } else { "行列のべきの和" };
    let mut out = Scene::new(format!("{head}: {what}"));
    if !super::opened(row) || !row.draw {
        return Ok(Some(out));
    }
    super::super::note_sliders(row.source, row.params);
    match kind {
        Kind::Field(f) => field(row, &mut out, &f, n, show)?,
        Kind::Power { m, a, told } => series(row, &mut out, m, &a, &told, n, show),
    }
    Ok(Some(out))
}

/// 図の材料: コマごとの行列と、名前
struct Way<'a> {
    m: usize,
    at: &'a [Vec<f64>],
    role: Role,
    name: &'a str,
}

/// 始めの向き（無ければ単位ベクトル）を行列で動かした先
fn moved(m: usize, a: &[f64], start: Option<&[f64]>) -> Vec<P3> {
    let spot = |v: Vec<f64>| -> P3 { [v[0], v[1], v.get(2).copied().unwrap_or(0.0)] };
    match start {
        Some(v) => vec![spot(times(m, a, v))],
        None => (0..m).map(|j| spot((0..m).map(|i| a[i * m + j]).collect())).collect(),
    }
}

/// 道すじと、終わりの矢印。▶ で進める道すじの番号を返す
fn trail(out: &mut Scene, w: &Way, start: Option<&[f64]>, arrows: bool) -> Vec<usize> {
    let all: Vec<Vec<P3>> = w.at.iter().map(|a| moved(w.m, a, start)).collect();
    let count = all.first().map_or(0, Vec::len);
    let mut lines = Vec::new();
    for j in 0..count {
        let path: Vec<P3> = all.iter().map(|p| p[j]).collect();
        lines.push(out.line(Layer { tone: if w.role == Role::Main { j as u8 } else { 0 }, ..Layer::new(w.role, &path) }.named(w.name)));
        if arrows {
            let tag = if start.is_some() { "v".to_string() } else { ["e₁", "e₂", "e₃"][j].to_string() };
            out.arrows.push(Arrow { role: w.role, tone: if w.role == Role::Main { j as u8 } else { 0 }, from: [0.0; 3], to: path[path.len() - 1], tag });
        }
    }
    lines
}

fn field(row: &Row, out: &mut Scene, f: &product_integral::Ready, n: usize, show: Show) -> Result<(), String> {
    let m = f.n;
    let ts: Vec<f64> = (0..=FRAMES).map(|k| if k == FRAMES { f.b } else { f.a + (f.b - f.a) * k as f64 / FRAMES as f64 }).collect();
    let (whole, sums) = f.along(&ts, row.params)?;
    let top = n.max(8);
    let made = terms(m, &|s| f.at(s), &ts, top).map_err(|s| format!("s = {} で、A(s) の値が決まりません", crate::limit::number_text(s)))?;
    let pick = |k: usize| -> Vec<f64> {
        match show {
            Show::Whole => whole[k].clone(),
            Show::Term => made.at[k][n].clone(),
            Show::Sum => added(&made.at[k], n),
            Show::Rest => minus(&whole[k], &added(&made.at[k], n)),
        }
    };
    let chosen: Vec<Vec<f64>> = (0..=FRAMES).map(pick).collect();
    let plain: Vec<Vec<f64>> = sums.iter().map(|s| exponential(m, s)).collect();
    let start = f.start.as_deref();
    trail(out, &Way { m, at: &plain, role: Role::Faint, name: "順を忘れた exp∫A" }, start, false);
    trail(out, &Way { m, at: &whole, role: Role::Aux, name: "元の値" }, start, false);
    let lines = trail(out, &Way { m, at: &chosen, role: Role::Main, name: "選んだ見方" }, start, true);
    // 交換した差: 2 つの時刻の A を、順を替えて掛けた先と、その差
    let (s, t) = (f.a + 0.25 * (f.b - f.a), f.a + 0.75 * (f.b - f.a));
    let (early, late) = (f.at(s).ok_or("A(s) の値が決まりません")?, f.at(t).ok_or("A(s) の値が決まりません")?);
    let (first, second) = (times(m, &late, &early), times(m, &early, &late));
    let gap = largest(&minus(&first, &second));
    if row.settings.on("exswap", false) {
        for (p, q) in moved(m, &first, start).into_iter().zip(moved(m, &second, start)) {
            out.arrows.push(Arrow { role: Role::Aux, tone: 0, from: [0.0; 3], to: p, tag: "A(t)A(s)v".into() });
            out.arrows.push(Arrow { role: Role::Aux, tone: 0, from: [0.0; 3], to: q, tag: "A(s)A(t)v".into() });
            out.arrows.push(Arrow { role: Role::Result, tone: 0, from: q, to: p, tag: "差".into() });
        }
    }

    let (end, all) = (&whole[FRAMES], &made.at[FRAMES]);
    let short = crate::limit::number_text;
    let sum = added(all, n);
    let size = largest(end).max(1.0);
    out.note(format!("{n} 次の項 ≈ {}", text(m, &all[n])));
    out.note(format!("{n} 次までの和 ≈ {}、元の値 ≈ {}（成分の差は最大 {}）", text(m, &sum), text(m, end), even(largest(&minus(end, &sum)))));
    let half: Vec<f64> = times(m, &sums[FRAMES], &sums[FRAMES]).iter().map(|v| v / 2.0).collect();
    out.note(format!("順を忘れた exp∫A ≈ {}（元の値との差は最大 {}）。違いは 2 次の項からで、½(∫A)² との差は最大 {}", text(m, &plain[FRAMES]), even(largest(&minus(end, &plain[FRAMES]))), even(largest(&minus(&all[2], &half)))));
    out.note(format!("s = {}、t = {} で A(t)A(s) と A(s)A(t) の成分の差は最大 {}{}", short(s), short(t), even(gap), if gap > 1e-12 * size { "（順を替えると違う）" } else { "（この 2 つの時刻では同じ）" }));
    // ‖残り‖ ≤ Σ_{k>n} c^k/k!、c = ∫‖A‖
    let c = f.size(&ts);
    let mut power = 1.0;
    let mut rest = 0.0;
    for k in 1..=(n + 400) {
        power *= c / k as f64;
        rest += if k > n { power } else { 0.0 };
    }
    out.note(format!("{n} 次までの和は、積分を {n} 回まで重ねた有限個の項です。項を限りなく足すと、A が範囲で有界なら必ず元の値に近づきます。残りの大きさは Σ_(k>{n}) cᵏ/k! ≈ {} 以下（c = ∫‖A‖ ≈ {} は数値の積分）", even(rest), even(c)));
    out.graphs.push(errors("次数ごとの、元の値との差（縦は対数）", (0..=top).map(|k| largest(&minus(end, &added(all, k)))).collect(), n));
    frames(out, &lines, &chosen, m, start, f.name.clone(), ts);
    Ok(())
}

fn errors(title: &str, ys: Vec<f64>, n: usize) -> MiniSeries {
    MiniSeries {
        title: title.into(),
        xs: (0..ys.len()).map(|k| k as f64).collect(),
        series: vec![Series { name: "成分の差の最大".into(), ys: ys.into_iter().map(|v| if v > 0.0 { v } else { f64::NAN }).collect() }],
        log: [false, true],
        follow: Follow::At(n as f64),
    }
}

fn frames(out: &mut Scene, lines: &[usize], at: &[Vec<f64>], m: usize, start: Option<&[f64]>, name: String, ts: Vec<f64>) {
    let shots = at.len();
    let tracks = lines.iter().map(|l| Track { target: Target::Lines(*l), part: Part::Shown, data: (0..shots).flat_map(|k| [0.0, (k + 1) as f64]).collect() }).collect();
    let texts = at.iter().zip(&ts).map(|(a, t)| format!("{name} = {}: {}", even(*t), moved(m, a, start).iter().map(|p| format!("({})", p[..m].iter().map(|v| even(*v)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("・"))).collect();
    out.frames = Some(Frames { name, times: ts, at: shots - 1, tracks, texts });
}

fn series(row: &Row, out: &mut Scene, m: usize, a: &[f64], told: &Told, n: usize, show: Show) {
    let _ = row;
    let top = n.max(12);
    let all = powers(m, a, top);
    let left = minus(&identity(m), a);
    let back = inverse(m, &left);
    let whole = back.clone();
    let pick = |k: usize| -> Option<Vec<f64>> {
        match show {
            Show::Whole => whole.clone(),
            Show::Term => Some(all[k].clone()),
            Show::Sum => Some(added(&all, k)),
            Show::Rest => whole.as_ref().map(|w| minus(w, &added(&all, k))),
        }
    };
    let chosen: Vec<Vec<f64>> = (0..=n).filter_map(pick).collect();
    if let Some(w) = &whole {
        for p in moved(m, w, None) {
            out.arrows.push(Arrow { role: Role::Aux, tone: 0, from: [0.0; 3], to: p, tag: String::new() });
        }
        out.point(Layer::new(Role::Result, &moved(m, w, None)).named("(I − M)⁻¹ による値"));
    }
    if !chosen.is_empty() {
        let lines = trail(out, &Way { m, at: &chosen, role: Role::Main, name: "0 次から順に" }, None, true);
        for j in 0..m {
            let dots: Vec<P3> = chosen.iter().map(|c| moved(m, c, None)[j]).collect();
            out.point(Layer { tone: j as u8, ..Layer::new(Role::Main, &dots) });
        }
        if chosen.len() > 1 {
            let ts = (0..chosen.len()).map(|k| k as f64).collect();
            frames(out, &lines, &chosen, m, None, "n".into(), ts);
        }
    }
    let sum = added(&all, n);
    out.note(format!("{n} 次の項 M^{n} ≈ {}", text(m, &all[n])));
    out.note(match &whole {
        Some(w) => format!("{n} 次までの和 ≈ {}、逆行列 (I − M)⁻¹ ≈ {}（成分の差は最大 {}）", text(m, &sum), text(m, w), even(largest(&minus(w, &sum)))),
        None => format!("{n} 次までの和 ≈ {}、I − M の逆行列はありません（1 が M の固有値）", text(m, &sum)),
    });
    out.note(told.text.replace('A', "M"));
    out.note(match (&whole, told.inside) {
        (Some(_), true) => "有限個の和と逆行列の差は (I − M)⁻¹Mⁿ⁺¹ で、Mⁿ⁺¹ が 0 に近づくので消えます".to_string(),
        (Some(_), false) => "有限個の和と逆行列の差は (I − M)⁻¹Mⁿ⁺¹ です。逆行列はあっても、Mⁿ⁺¹ が 0 に近づかないので、逆行列は無限個の和の値ではありません".to_string(),
        (None, _) => "有限個の和はいつでも計算できますが、近づく先の逆行列がありません".to_string(),
    });
    // 行列の大きさでも、残りを上から押さえられるとき
    let size = norm(m, a);
    out.note(if size < 1.0 { format!("大きさ ‖M‖（行の絶対値の和の最大）≈ {} < 1 なので、残りは ‖M‖ⁿ⁺¹/(1 − ‖M‖) ≈ {} 以下", even(size), even(size.powi(n as i32 + 1) / (1.0 - size))) } else { format!("大きさ ‖M‖（行の絶対値の和の最大）≈ {} は 1 以上なので、この大きさからは残りの上限を言えません", even(size)) });
    if let Some(w) = &whole {
        out.graphs.push(errors("次数ごとの、逆行列との差（縦は対数）", (0..=top).map(|k| largest(&minus(w, &added(&all, k)))).collect(), n));
    }
}

/// 級数で書いた $I+\int_a^tA(s)\,ds+\int_a^t\!\int_a^sA(s)A(r)\,dr\,ds+\cdots$ を `@pexp(s,a,t)(A(s))` に直す段
pub(crate) fn read(line: &str) -> Option<String> {
    // 早い帰り道
    if !line.contains('…') || line.matches("@int(").count() < 3 {
        return None;
    }
    // 等式なら、級数の側だけを直す
    let sides = super::super::split_outside(line, '=')?;
    let made: Vec<Option<String>> = sides.iter().map(|s| side(&s.text)).collect();
    if made.iter().all(Option::is_none) {
        return None;
    }
    Some(made.into_iter().zip(&sides).map(|(m, s)| m.unwrap_or_else(|| s.text.clone())).collect::<Vec<_>>().join("="))
}

/// 級数だけの式
fn side(text: &str) -> Option<String> {
    let body = text.trim().strip_suffix('…')?.trim_end().strip_suffix('+')?.trim_end();
    let rest = body.strip_prefix('I').or_else(|| body.strip_prefix('E')).or_else(|| body.strip_prefix('1'))?.trim_start().strip_prefix('+')?;
    let parts = super::super::split_outside(rest, '+')?;
    let mut read = Vec::new();
    for p in &parts {
        read.push(crate::parser::parse_with(&p.text, &crate::expand::names()).ok()?);
    }
    let [Expr::Binder { op, var, args, body: one }, more @ ..] = read.as_slice() else { return None };
    let ([lo, hi], "int", false) = (args.as_slice(), op.as_str(), more.is_empty()) else { return None };
    // k 個目の項が、∫_a^t A(s₁)∫_a^{s₁} A(s₂)… と同じ並びか
    for (k, e) in more.iter().enumerate() {
        let (mut e, mut end, mut names) = (e.clone(), hi.clone(), Vec::new());
        for _ in 0..k + 2 {
            let Expr::Binder { op, var, args, body } = e else { return None };
            if op != "int" || args.len() != 2 || args[0] != *lo || args[1] != end {
                return None;
            }
            end = Expr::Var(var.clone());
            names.push(var);
            e = *body;
        }
        let own = |v: &String| one.substitute(&|n| (n == var).then(|| Expr::Var(v.clone())));
        let mut factors = Vec::new();
        product(&e, &mut factors);
        let mut want = Vec::new();
        names.iter().for_each(|v| product(&own(v), &mut want));
        if factors != want {
            return None;
        }
    }
    // 1 つ目の積分の文から、文字・端・中身をそのまま写す
    let first = parts[0].text.trim().strip_prefix("@int(")?;
    let chars: Vec<char> = first.chars().collect();
    let all: Vec<char> = std::iter::once('(').chain(chars.iter().copied()).collect();
    let close = super::super::matching(&all, 0)?;
    let head: String = all[1..close].iter().collect();
    let inner: String = all[close + 1..].iter().collect();
    Some(format!("(@pexp({head}){})", inner.trim()))
}

/// 積の因子を、書いた順に
fn product(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            product(a, out);
            product(b, out);
        }
        e => out.push(e.clone()),
    }
}
