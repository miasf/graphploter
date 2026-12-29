//! 順番のある積の、指数の中身での展開。
//!
//! - 指数の積 $e^{X_1}e^{X_2}\cdots=e^{Z_1+Z_2+\cdots}$（$X=tA,\ tB$ なら $Z_1=t(A+B)$・$Z_2=\frac{t^2}2[A,B]$。$Z_k$ は $t^k$ の項）
//! - $U'=A(t)U$・$\prod_a^b(I+A(s)\,ds)=e^{\Omega_1+\Omega_2+\cdots}$（$\Omega_1=\int A$・$\Omega_2=\frac12\iint_{r<s}[A(s),A(r)]$）
//!
//! 指数の積は、右の因数から順に 1 ずつの時間だけ $U'=XU$ を進めたもの（区切って別の行列を掛ける）なので、同じ計算で済む:
//! A を ε 倍したときの ε のべきの係数 $D_k=\int AD_{k-1}$（直接足す形。[`fieldnum::expansion::dyson`]）を求め、その対数の係数が中身の項
//! （[`fieldnum::expansion::log_series`]）。どの次数でも出る。
//!
//! - 途中で終わる（[A,B] が両方と交換する・全部交換する）ことは、成分の式の計算で 0 と示せたときだけ言う
//! - 級数の収束は $\int\lVert A\rVert_2<\pi$ なら言える（十分条件。超えたときは、この条件では言えないと書く）
//! - 図: 点 p を順に動かした道。元の道・選んだもの・（2 つの積なら）順番を逆にした道

use super::{above, below, dot, free_letters, grid, image, line, minus, plain, sized, square, vector, Choice, Made, Row, Show};
use crate::diff::mul;
use crate::exact::matrix::{add_m, mul_m, scale, EMat};
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::scene::{Act, Action, Arrow, Follow, Frames, InputPoint, Knob, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, P3};
use crate::views::product_integral::{self as product, closed};
use crate::views::{Claim, Use};
use fieldnum::expansion::{dyson, exponential, identity, log_series, size, times};

type M = Vec<f64>;

/// 道の 1 区間の刻みの数・▶ のコマの間の刻みの数
const FINE: usize = 120;
const EACH: usize = 2;
/// 次数ごとの差のグラフに出す次数（選んだ次数が大きければ、そこまで）
const ORDERS: usize = 6;

/// 読んだ行
struct Read {
    n: usize,
    kind: Kind,
    /// 右に掛けたベクトル
    start: Option<Vec<f64>>,
    /// 時刻の文字と、今の値にした数（文字のままの端・t）
    letter: Option<(String, f64)>,
    /// 行が決める名前 U
    name: Option<String>,
}

enum Kind {
    /// $e^{X_1}e^{X_2}\cdots$（左から）。`items` は成分の式（文字は [`Read::letter`]）
    Product { items: Vec<Vec<Expr>>, at: Vec<M> },
    /// $A(s)$ の成分の式と文字、範囲
    Ordered { items: Vec<Expr>, var: String, from: f64, to: f64 },
}

/// $e^X$ の X
fn exponent(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Pow, a, x) if matches!(**a, Expr::Const(Constant::E)) => Some(x),
        Expr::Call(Func::Exp, x) => x.first(),
        _ => None,
    }
}

fn factors(e: &Expr) -> Vec<&Expr> {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            let mut out = factors(a);
            out.extend(factors(b));
            out
        }
        e => vec![e],
    }
}

/// 数の成分の n 次のベクトル
fn column(e: &Expr, n: usize, row: &Row) -> Option<Vec<f64>> {
    let (r, c, items) = crate::expand::isolated(|| crate::expand::matrix_value(e, row.params)).ok()??;
    if r * c != n || c != 1 {
        return None;
    }
    crate::expand::numbers(&items, row.params)
}

/// 右の因数の並びを、1 つのベクトルに（無ければ None の Some）
fn tail(rest: &[&Expr], n: usize, row: &Row) -> Option<Option<Vec<f64>>> {
    match rest {
        [] => Some(None),
        [v] => column(v, n, row).map(Some),
        _ => None,
    }
}

/// 文字のままの時刻の終わり（⚙）
fn length(row: &Row) -> f64 {
    let v = row.settings.number("exlen", 1.0);
    if v == 0.0 { 1.0 } else { v }
}

/// $e^{X_1}e^{X_2}\cdots v$
fn read_product(row: &Row) -> Option<Read> {
    if row.source.matches("e^(").count() + row.source.matches("exp").count() < 2 {
        return None;
    }
    let e = super::single(row)?;
    let all = factors(&e);
    let count = all.iter().take_while(|e| exponent(e).is_some_and(|x| square(x, row).is_some())).count();
    if count < 2 {
        return None;
    }
    let made: Vec<(usize, Vec<Expr>)> = all[..count].iter().map(|e| square(exponent(e)?, row)).collect::<Option<_>>()?;
    let n = made[0].0;
    if made.iter().any(|m| m.0 != n) {
        return None;
    }
    let start = tail(&all[count..], n, row)?;
    let items: Vec<Vec<Expr>> = made.into_iter().map(|m| m.1).collect();
    let letters = free_letters(&items.concat(), row);
    let letter = match letters.as_slice() {
        [] => None,
        [t] => Some((t.clone(), length(row))),
        _ => return None,
    };
    let at = items.iter().map(|m| values(m, letter.as_ref().map(|l| (l.0.as_str(), l.1)), row)).collect::<Option<_>>()?;
    Some(Read { n, kind: Kind::Product { items, at }, start, letter, name: None })
}

/// 成分の式の、文字に数を入れた値（文字が無ければ、スライダーの今の値だけで）
fn values(items: &[Expr], at: Option<(&str, f64)>, row: &Row) -> Option<M> {
    let (name, value) = at.unwrap_or(("#none", 0.0));
    items
        .iter()
        .map(|e| {
            let p = row.compile(e, &[name]).ok()?;
            let mut out = [0.0];
            p.eval_batch_real(&[&[value]], &mut out);
            out[0].is_finite().then_some(out[0])
        })
        .collect()
}

/// $\prod_a^b(I+A(s)\,ds)$（とベクトル）。`open` なら、端が文字の行だけ
fn read_integral(row: &Row, open: bool) -> Result<Option<Read>, String> {
    if !product::mentioned(row.source) {
        return Ok(None);
    }
    let Some(e) = super::single(row) else { return Ok(None) };
    let all = factors(&e);
    let Some((Expr::Binder { op, var, args, body }, rest)) = all.split_first() else { return Ok(None) };
    let ([lo, hi], true) = (args.as_slice(), product::is_name(op)) else { return Ok(None) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (lo, hi) = (x.scalar(lo)?, x.scalar(hi)?);
    let number = |e: &Expr| crate::expand::numbers(std::slice::from_ref(e), row.params).map(|v| v[0]);
    let Some(from) = number(&lo) else { return Ok(None) };
    let (to, letter) = match (&hi, number(&hi)) {
        (_, Some(b)) => (b, None),
        (Expr::Var(t), None) => {
            let to = from + length(row);
            (to, Some((t.clone(), to)))
        }
        _ => return Ok(None),
    };
    if from == to || open && letter.is_none() {
        return Ok(None);
    }
    let (m, local) = product::field_of(&mut x, op, var, body)?;
    let Some(start) = tail(rest, m.rows, row) else { return Ok(None) };
    if m.rows < 2 || free_letters(&m.items, row).iter().any(|v| *v != local) {
        return Ok(None);
    }
    Ok(Some(Read { n: m.rows, kind: Kind::Ordered { items: m.items, var: local, from, to }, start, letter, name: None }))
}

/// $U'=A(t)U$（後ろに $U(0)=I$ があってもよい）
fn read_equation(row: &Row) -> Result<Option<Read>, String> {
    let s = row.source;
    if !s.contains('\'') && !s.contains("@diff(") || !s.contains('=') || s.contains(['<', '>', '∈', '⦃', '⇒', '⇔', '≤', '≥']) {
        return Ok(None);
    }
    let Some(parts) = crate::views::split_args(s) else { return Ok(None) };
    let names = crate::expand::names();
    let Some(Ok(chains)) = parts.first().map(|p| crate::parser::parse_system_with(&p.text, &names)) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let ([left, right], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return Ok(None) };
    let (name, t) = match left {
        Expr::Prime { name, order: 1 } => (name, "t"),
        // U'(t)・d/dt U(t) と、時刻を書いてもよい
        Expr::Apply { name, primes: 1, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == "t") => (name, "t"),
        Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => match &**body {
            Expr::Var(n) => (n, var.as_str()),
            Expr::Apply { name: n, primes: 0, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == var) => (n, var.as_str()),
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    if crate::equation::coord_index(name).is_some() || crate::expand::is_defined(name) || row.params.contains_key(name) {
        return Ok(None);
    }
    let all = factors(right);
    // U(t) と書いてもよい
    let unknown = |e: &Expr| matches!(e, Expr::Var(n) if n == name) || matches!(e, Expr::Apply { name: n, primes: 0, args } if n == name && matches!(args.as_slice(), [Expr::Var(v)] if v == t));
    let Some((last, front)) = all.split_last().filter(|(l, f)| unknown(l) && !f.is_empty()) else { return Ok(None) };
    let _ = last;
    let a = front.iter().skip(1).fold((*front[0]).clone(), |p, q| Expr::Bin(BinOp::Mul, Box::new(p), Box::new((*q).clone())));
    let Some((n, items)) = square(&a, row) else { return Ok(None) };
    if free_letters(&items, row).iter().any(|v| v != t) {
        return Ok(None);
    }
    let mut from = 0.0;
    for p in &parts[1..] {
        let given = || format!("始めの条件は、{0}({1}) = I の形で書いてください（{0} は {1} = 0 で単位行列と読みます）", crate::expand::screen_name(name), "a");
        let (head, value) = p.text.split_once('=').ok_or_else(given)?;
        let at = head.trim().strip_prefix(crate::views::written(name).as_str()).and_then(|h| h.trim().strip_prefix('(')?.strip_suffix(')')).ok_or_else(given)?;
        let unit = value.trim() == "I" || {
            let e = crate::parser::parse_with(value, &names).map_err(|e| e.to_string())?;
            square(&e, row).and_then(|(m, items)| Some((m, crate::expand::numbers(&items, row.params)?))) == Some((n, identity(n)))
        };
        if !unit {
            return Err(given());
        }
        from = row.number(at, "始めの時刻")?;
    }
    // スライダー t があれば、その値の時刻まで
    let to = match row.params.get(t).map(|v| v.re) {
        Some(now) => {
            crate::expand::note_params(&[t.to_string()]);
            // 始めの時刻ちょうどでは、見えないほど短く進める（単位行列のまま。前後のスライダーの値と図がつながる）
            if now == from { from + 1e-9 } else { now }
        }
        None => from + length(row),
    };
    Ok(Some(Read { n, kind: Kind::Ordered { items, var: t.into(), from, to }, start: None, letter: Some((t.into(), to)), name: Some(name.clone()) }))
}

/// $U'=A(t)U$ の行の U（A が行列と、行の文から分かるときだけ）: ほかの行の式の中で $U(1)$ と使える
pub(crate) fn claim(line: &str, known: &crate::views::Known) -> Option<Claim> {
    let (name, _, a) = named(line)?;
    let used: Vec<String> = crate::parser::tokenize(&a).ok()?.into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect();
    let matrix = |l: &&str| l.contains('⟦') && l.split_once('=').is_some_and(|(h, _)| used.contains(&crate::views::unwritten(h.split('(').next().unwrap_or("").trim())));
    if !(a.contains('⟦') || known.lines.iter().any(matrix)) || known.params.contains_key(&name) {
        return None;
    }
    // 時刻を書いた U'(t) = A(t)U(t) は、U を決めた行がほかにあれば、確かめる等式
    let timed = |l: &str| l.split_once('=').is_some_and(|(h, _)| h.trim_end().ends_with("(t)"));
    let made = |l: &str| named(l).is_some_and(|m| m.0 == name && !timed(l)) || crate::parser::definition_head(l).is_some_and(|h| crate::views::unwritten(&h.0) == name);
    if timed(line) && known.lines.iter().any(|l| l.trim() != line.trim() && made(l)) {
        return None;
    }
    let mut c = Claim::new("行列の微分方程式", line, &[&name]);
    c.callable = true;
    c.value = Some(value_at);
    Some(c)
}

/// 行の文の、U の名前（大文字 1 つ）・始めの時刻の文・A(t) の文
fn named(line: &str) -> Option<(String, String, String)> {
    if !(line.contains('\'') || line.contains("@diff(t)")) || !line.contains('=') {
        return None;
    }
    let parts = crate::views::split_args(line)?;
    let (left, right) = parts.first()?.text.split_once('=')?;
    let left: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    let left = left.strip_suffix("(t)").unwrap_or(&left);
    let name = left.strip_suffix('\'').or_else(|| left.strip_prefix("@diff(t)"))?.to_string();
    if name.chars().count() != 1 || !name.chars().all(|c| c.is_ascii_uppercase()) {
        return None;
    }
    let right = right.trim();
    let a = right.strip_suffix("(t)").map_or(right, str::trim_end).strip_suffix(name.as_str())?.trim().to_string();
    if a.is_empty() || right.contains(['=', '<', '>', '∈']) {
        return None;
    }
    let mut from = "0".to_string();
    for p in &parts[1..] {
        let (head, value) = p.text.split_once('=')?;
        from = head.trim().strip_prefix(name.as_str())?.trim().strip_prefix('(')?.strip_suffix(')')?.to_string();
        if value.trim() != "I" {
            return None;
        }
    }
    Some((name, from, a))
}

/// 積の中の時刻の名前
const INSIDE: &str = "prods";

/// 行の中の $U(t_1)$ を、積の積分 $\operatorname{P}\exp\int_{t_0}^{t_1}A\,ds$ と書き直した文（$U'=A(t)U$ の行があるとき）。
/// $\det U(2)=1$・$\frac{d}{dt}U(t)=A(t)U(t)$ などが、積の積分の規則で決まる
pub(super) fn spelled(row: &Row) -> Option<String> {
    let defs = crate::expand::current_defs();
    let toks = crate::parser::tokenize(row.source).ok()?;
    let chars: Vec<char> = row.source.chars().collect();
    let mut out = String::new();
    let mut done = 0;
    for (k, t) in toks.iter().enumerate() {
        let Tok::Var(n) = &t.tok else { continue };
        if t.pos < done || toks.get(k + 1).is_none_or(|p| p.tok != Tok::LParen) {
            continue;
        }
        let Some(c) = defs.views.get(n).filter(|c| c.line.trim() != row.source.trim()) else { continue };
        let Some((name, from, a)) = named(&c.line).filter(|m| m.0 == *n) else { continue };
        let open = toks[k + 1].pos;
        let close = crate::views::matching(&chars, open)?;
        let at: String = chars[open + 1..close].iter().collect();
        // 入れ子 U(U(1)…) は書かない
        if at.contains(name.as_str()) {
            return None;
        }
        let mut inner: Vec<String> = a.chars().map(String::from).collect();
        for t in crate::parser::tokenize(&a).ok()? {
            if matches!(&t.tok, Tok::Var(v) if v == "t") {
                inner[t.pos] = format!("{{{INSIDE}}}");
            }
        }
        out.extend(&chars[done..t.pos]);
        out.push_str(&format!(" (@{}({{{INSIDE}}},{from},{at})({}))", product::ORDERED, inner.concat()));
        done = close + 1;
        crate::expand::note_used(&name);
        super::super::note_sliders(&c.line, row.params);
    }
    out.extend(&chars[done..]);
    (done > 0).then_some(out)
}

/// 式の中の $U(t_1)$: 始めの時刻からの積の積分
fn value_at(x: &mut Expander, c: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let ([at], None) = (of.args, of.index) else {
        return Err(format!("{0} は時刻の関数です。{0}(1) のように、時刻を書いてください", of.name));
    };
    let Some((_, from, a)) = named(&c.line) else { return Ok(None) };
    let read = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string());
    // 端に t があっても、中の時刻と混ざらない
    let body = read(&a)?.substitute(&|v| (v == "t").then(|| Expr::Var(INSIDE.into())));
    let ends = vec![read(&from)?, x.scalar(at)?];
    // 式で書ければ、式の値（小数で解いた近似にしない）
    if let Ok(m) = closed::form(x, product::ORDERED, INSIDE, &ends, &body) {
        let items = m.items.iter().map(|e| x.scalar(e)).collect::<Result<Vec<_>, _>>()?;
        return Ok(Some(Val::S(crate::expand::linalg::Mat { items, ..m }.into_expr())));
    }
    x.val(&Expr::Binder { op: product::ORDERED.into(), var: INSIDE.into(), args: ends, body: Box::new(body) }).map(Some)
}

/// ⚙ を入れた行
pub(super) fn made(row: &Row) -> Result<Option<Made>, String> {
    let read = match read_product(row) {
        Some(r) => Some(r),
        None => match read_integral(row, false)? {
            Some(r) => Some(r),
            None => read_equation(row)?,
        },
    };
    read.map(|r| build(row, r, true)).transpose()
}

/// ⚙ を入れなくても読む行: $U'=A(t)U$ と、端が文字の $\prod_a^t$・$t$ の入った $e^{tA}e^{tB}$（元の式の図だけ）
pub(super) fn unopened(row: &Row) -> Result<Option<Made>, String> {
    let read = match read_equation(row)? {
        Some(r) => Some(r),
        None => match read_integral(row, true)? {
            Some(r) => Some(r),
            None => read_product(row).filter(|r| r.letter.is_some() && r.start.is_none()),
        },
    };
    // ⚙ を入れた行の絵は、この後で [`made`] が作る
    if super::wanted(row) {
        return Ok(read.map(|_| Made { scene: Scene::new("展開できない行列の式"), name: None }));
    }
    read.map(|r| build(row, r, false)).transpose()
}

/// 時刻の並びと、そこでの元の式・直接足す係数・中身の係数
struct Path {
    at: Vec<f64>,
    whole: Vec<M>,
    direct: Vec<Vec<M>>,
    inside: Vec<Vec<M>>,
    /// $\int\lVert A\rVert_2$
    long: f64,
}

/// 行列の作用素ノルム
fn norm(n: usize, m: &[f64]) -> f64 {
    let z: Vec<(f64, f64)> = m.iter().map(|x| (*x, 0.0)).collect();
    fieldnum::matrices::singular_values(n, n, &z)[0]
}

/// 指数の積の、時刻 s（右の因数から 1 ずつ）までの積
fn stepped(n: usize, all: &[&M], s: f64) -> M {
    let mut out = identity(n);
    for (k, m) in all.iter().enumerate() {
        let part = (s - k as f64).clamp(0.0, 1.0);
        if part > 0.0 {
            out = times(n, &exponential(n, &m.iter().map(|x| x * part).collect::<Vec<_>>()), &out);
        }
    }
    out
}

/// A を ε 倍したときの、終わりの時刻の元の式
fn shrunk(row: &Row, r: &Read, eps: f64) -> Option<M> {
    match &r.kind {
        Kind::Product { at, .. } => {
            let small: Vec<M> = at.iter().rev().map(|m| m.iter().map(|x| x * eps).collect()).collect();
            Some(stepped(r.n, &small.iter().collect::<Vec<_>>(), small.len() as f64))
        }
        Kind::Ordered { items, var, from, to } => {
            let items = items.iter().map(|e| mul(Expr::Num(eps), e.clone())).collect();
            let field = product::Field::new(r.n, items, var, row.params).ok()?;
            real(&field.along(&[*from, *to], row.params).ok()?.pop()?.y)
        }
    }
}

fn real(y: &[num_complex::Complex64]) -> Option<M> {
    let big = y.iter().fold(1.0f64, |s, z| s.max(z.norm()));
    y.iter().all(|z| z.im.abs() <= 1e-12 * big).then(|| y.iter().map(|z| z.re).collect())
}

fn path(row: &Row, r: &Read, top: usize) -> Result<Path, String> {
    let n = r.n;
    let fine = if row.coarse { FINE / 3 } else { FINE };
    let (at, whole, coefs, long) = match &r.kind {
        Kind::Product { at: m, .. } => {
            let order: Vec<&M> = m.iter().rev().collect();
            let steps = (fine / order.len()).max(8);
            let grid: Vec<f64> = (0..=steps * order.len()).map(|k| k as f64 / steps as f64).collect();
            let coefs = dyson(n, &|s| Some(order[(s as usize).min(order.len() - 1)].clone()), &grid, top);
            let whole = grid.iter().map(|s| stepped(n, &order, *s)).collect();
            (grid, whole, coefs, order.iter().map(|m| norm(n, m)).sum())
        }
        Kind::Ordered { items, var, from, to } => {
            let field = product::Field::new(n, items.clone(), var, row.params)?;
            // 跳び・折れのある所で区切る
            let mut nodes: Vec<f64> = (0..=fine).map(|k| if k == fine { *to } else { from + (to - from) * k as f64 / fine as f64 }).collect();
            for e in items {
                nodes.extend(crate::breakpoints::find(e, var, row.params, from.min(*to), from.max(*to)).points.into_iter().filter(|p| from.min(*to) < *p && *p < from.max(*to)));
            }
            nodes.sort_by(f64::total_cmp);
            nodes.dedup_by(|a, b| (*a - *b).abs() <= 1e-13 * (to - from).abs());
            if to < from {
                nodes.reverse();
            }
            let whole = field.along(&nodes, row.params)?.iter().map(|y| real(&y.y)).collect::<Option<Vec<_>>>().ok_or("成分が実数でないので、この展開の図は描けません")?;
            let one = |s: f64| field.at(&[s]).ok().and_then(|m| real(&m[0]));
            let coefs = dyson(n, &one, &nodes, top);
            let long = nodes.windows(2).map(|w| one(0.5 * (w[0] + w[1])).map_or(f64::NAN, |m| norm(n, &m) * (w[1] - w[0]).abs())).sum();
            (nodes, whole, coefs, long)
        }
    };
    let direct = coefs.ok_or("A(s) の値が決まらない所があるので、次数ごとの項を計算できません")?;
    let inside = direct.iter().map(|d| log_series(n, d)).collect();
    Ok(Path { at, whole, direct, inside, long })
}

impl Path {
    /// k 次まで足した所（`inside` なら指数の中身で足して e の肩に、そうでなければ直接足す）
    fn sum(&self, n: usize, i: usize, k: usize, inside: bool) -> M {
        let of = |all: &[M], from: usize| all[from..=k].iter().fold(vec![0.0; n * n], |s, m| s.iter().zip(m).map(|(x, y)| x + y).collect::<M>());
        if inside { exponential(n, &of(&self.inside[i], 1)) } else { of(&self.direct[i], 0) }
    }
}

/// 式の計算で分かったこと
struct Known {
    /// 中身の項が、この次数で終わる（そこまで足すとちょうど等しい）
    ends: Option<usize>,
    /// 反対称 $A^{\mathsf T}=-A$ か
    turning: bool,
}

/// 成分の式から、途中で終わるか・反対称かを決める
fn known(row: &Row, r: &Read) -> Known {
    let term = |items: &[Expr], free: &[String]| -> Option<EMat> {
        let a = items.iter().map(|e| vanish::expr_with(e, row.params, free).ok().map(|t| t.0)).collect::<Option<Vec<_>>>()?;
        Some(EMat { rows: r.n, cols: r.n, a })
    };
    let zero = |m: &EMat, letters: &[&str]| m.a.iter().all(|t| vanish::vanishes(t) || closed::vanishes(t, letters));
    let bracket = |a: &EMat, b: &EMat| add_m(&mul_m(a, b).ok()?, &scale(&Term::int(-1), &mul_m(b, a).ok()?)).ok();
    let turning = |m: &EMat, letters: &[&str]| add_m(m, &m.transpose()).is_ok_and(|s| zero(&s, letters));
    let work = || match &r.kind {
        Kind::Product { items, .. } => {
            let free: Vec<String> = r.letter.iter().map(|l| l.0.clone()).collect();
            let letters: Vec<&str> = free.iter().map(String::as_str).collect();
            let all = items.iter().map(|m| term(m, &free)).collect::<Option<Vec<_>>>()?;
            let mut pairs = Vec::new();
            for (i, a) in all.iter().enumerate() {
                for b in &all[i + 1..] {
                    pairs.push(bracket(a, b)?);
                }
            }
            let ends = if pairs.iter().all(|c| zero(c, &letters)) {
                Some(1)
            } else if pairs.iter().all(|c| all.iter().all(|a| bracket(a, c).is_some_and(|d| zero(&d, &letters)))) {
                Some(2)
            } else {
                None
            };
            Some(Known { ends, turning: all.iter().all(|m| turning(m, &letters)) })
        }
        Kind::Ordered { items, var, .. } => {
            let a = term(items, std::slice::from_ref(var))?;
            let at = |v: &str| EMat { rows: a.rows, cols: a.cols, a: a.a.iter().map(|t| crate::exact::diff::subst(t, var, &Term::Sym(v.into()))).collect() };
            let c = bracket(&at("#p"), &at("#q"))?;
            let letters = ["#p", "#q", "#w"];
            let ends = if zero(&c, &letters) {
                Some(1)
            } else if bracket(&at("#w"), &c).is_some_and(|d| zero(&d, &letters)) {
                Some(2)
            } else {
                None
            };
            Some(Known { ends, turning: turning(&a, &[var]) })
        }
    };
    crate::exact::with_work_limit(1_000_000, work).0.unwrap_or(Known { ends: None, turning: false })
}

/// 中身の項の名前（行の書き方で）
fn term_name(r: &Read, k: usize, inside: bool) -> String {
    match (&r.kind, inside) {
        (Kind::Product { at, .. }, true) => match (k, at.len()) {
            (1, 2) => "Z₁ = X + Y".into(),
            (2, 2) => "Z₂ = ½[X, Y]".into(),
            (3, 2) => "Z₃ = ([X, [X, Y]] + [Y, [Y, X]])/12".into(),
            _ => format!("Z{}（{k} 次の項）", below(k)),
        },
        (Kind::Ordered { .. }, true) => match k {
            1 => "Ω₁ = ∫A ds".into(),
            2 => "Ω₂ = ½∬[A(s), A(r)] dr ds（r < s）".into(),
            _ => format!("Ω{}（{k} 次の項）", below(k)),
        },
        (_, false) => match k {
            0 => "D₀ = I".into(),
            _ => format!("D{}（直接足す {k} 次の項）", below(k)),
        },
    }
}

fn build(row: &Row, r: Read, open: bool) -> Result<Made, String> {
    let n = r.n;
    let choice = if open { Choice::of(row, 1, 60, 2) } else { Choice { show: Show::Whole, k: 1 } };
    let inside = row.settings.text("exform") != Some("direct");
    let top = choice.k.max(ORDERS);
    let what = match &r.kind {
        Kind::Product { at, .. } if at.len() == 2 => "指数の積 e^X e^Y".to_string(),
        Kind::Product { at, .. } => format!("{} つの指数の積", at.len()),
        Kind::Ordered { .. } => match &r.name {
            Some(u) => format!("{0}′ = A(t){0} の解", crate::expand::screen_name(u)),
            None => "積の積分".into(),
        },
    };
    let when = r.letter.as_ref().map_or(String::new(), |(t, v)| format!("。{} = {} のとき", crate::expand::screen_name(t), plain_time(*v)));
    let mut s = Scene::new(format!("{what}（{n}×{n} の行列{when}）"));
    if open {
        s.knobs = (1..=top).map(|k| Knob { key: "exterm", name: term_name(&r, k, inside), value: k as f64, slider: None }).collect();
    }
    if !row.draw {
        return Ok(Made { scene: s, name: r.name });
    }
    let p = path(row, &r, top)?;
    let last = p.at.len() - 1;
    let whole = p.whole[last].clone();
    if !whole.iter().all(|x| x.is_finite()) {
        return Err("行列の値が大きくなりすぎます".into());
    }
    let pick = |i: usize| -> M {
        match choice.show {
            Show::Whole => p.whole[i].clone(),
            Show::Term if inside => p.inside[i][choice.k].clone(),
            Show::Term => p.direct[i][choice.k].clone(),
            Show::Sum => p.sum(n, i, choice.k, inside),
            Show::Rest => minus(&p.whole[i], &p.sum(n, i, choice.k, inside)),
        }
    };
    if open {
        opened_notes(row, &r, &p, choice, inside, &pick(last), &mut s);
    } else {
        s.note(format!("値 ≈ {}", grid(n, &whole)));
        if let Kind::Ordered { from, .. } = &r.kind {
            s.note(format!("後の時刻を左から掛けます。{} = {} で単位行列", r.letter.as_ref().map_or("s".into(), |l| crate::expand::screen_name(&l.0).to_string()), plain_time(*from)));
        } else {
            s.note("右の因数から順に動かします（1 つの A の流れ x′ = Ax ではありません）");
        }
    }
    if n > 3 {
        s.note("図は 2 次・3 次の行列で描きます");
    } else {
        picture(row, &r, &p, &pick, open, &mut s);
    }
    Ok(Made { scene: s, name: r.name })
}

fn plain_time(v: f64) -> String {
    crate::equation::format_number((v * 1e4).round() / 1e4)
}

fn opened_notes(row: &Row, r: &Read, p: &Path, choice: Choice, inside: bool, picked: &M, s: &mut Scene) {
    let n = r.n;
    let last = p.at.len() - 1;
    let whole = &p.whole[last];
    let k = choice.k;
    let gap = |k: usize, inside: bool| size(&minus(whole, &p.sum(n, last, k, inside)));
    let words = match (choice.show, inside) {
        (Show::Whole, _) => "元の式".to_string(),
        (Show::Term, _) => term_name(r, k, inside),
        (Show::Sum, true) => format!("中身を {k} 次まで足した e^( )"),
        (Show::Sum, false) => format!("直接 {k} 次まで足した所"),
        (Show::Rest, true) => format!("元の式と、中身を {k} 次まで足した e^( ) の差"),
        (Show::Rest, false) => format!("元の式と、直接 {k} 次まで足した所の差"),
    };
    s.note(format!("{words} ≈ {}", grid(n, picked)));
    s.note(format!("元の式との差の大きさ（{k} 次まで）: 中身で足す {}・直接足す {}", sized(gap(k, true)), sized(gap(k, false))));
    let known = known(row, r);
    let bound = std::f64::consts::PI;
    s.note(match known.ends {
        Some(1) => "行列どうしが交換するので、1 次の項だけで、ちょうど等しくなります".into(),
        Some(_) => "交換子がすべての行列と交換するので、3 次から先の項はすべて 0 で、2 次までで、ちょうど等しくなります".into(),
        None if p.long < bound => format!("有限個の項を足した所は、近似です。項を増やし続けたとき、中身の級数は収束します（∫‖A‖ ≈ {} < π。十分条件）", plain(p.long)),
        None => format!("有限個の項を足した所は、近似です。項を増やし続けたときに収束するかは、この条件（∫‖A‖ < π）では言えません（∫‖A‖ ≈ {}）", plain(p.long)),
    });
    let bent = |inside: bool| {
        let m = p.sum(n, last, k, inside);
        let t: M = (0..n * n).map(|e| m[e % n * n + e / n]).collect();
        size(&minus(&times(n, &t, &m), &identity(n)))
    };
    s.note(if known.turning {
        format!("Aᵀ = −A なので、中身で足す方はどの次数でも回転行列のままです。VᵀV − I の大きさ: 直接足す方は {}", sized(bent(false)))
    } else {
        format!("Aᵀ = −A でないので、回転行列とは限りません。VᵀV − I の大きさ: 元の式 {}", sized(size(&minus(&times(n, &(0..n * n).map(|e| whole[e % n * n + e / n]).collect::<M>(), whole), &identity(n)))))
    });
    if let Kind::Product { at, .. } = &r.kind {
        if let [x, y] = at.as_slice() {
            let c = minus(&times(n, x, y), &times(n, y, x));
            let swapped = minus(whole, &times(n, &exponential(n, y), &exponential(n, x)));
            s.note(format!("順番の違い e^X e^Y − e^Y e^X の大きさは {}、[X, Y] は {}（この差の始めの項は [X, Y] そのもの。½ が付くのは指数の中身）", sized(size(&swapped)), sized(size(&c))));
        }
    }
    let shown = p.inside[last].len() - 1;
    let clean = |v: f64| if v > 1e-15 { v } else { f64::NAN };
    s.graphs.push(MiniSeries {
        title: "次数ごとの、元の式との差の大きさ".into(),
        xs: (1..=shown).map(|k| k as f64).collect(),
        series: [("中身で足す", true), ("直接足す", false)].iter().map(|(name, way)| Series { name: (*name).into(), ys: (1..=shown).map(|k| clean(gap(k, *way))).collect() }).collect(),
        log: [false, true],
        follow: Follow::At(k as f64),
    });
    if row.coarse {
        // 動かしている間も、グラフの数と見出しは変えない
        s.graphs.push(MiniSeries { title: scaled_title(k), xs: vec![0.5, 1.0], series: vec![Series { name: "中身で足す".into(), ys: vec![f64::NAN; 2] }, Series { name: "直接足す".into(), ys: vec![f64::NAN; 2] }], log: [true, true], follow: Follow::None });
        return;
    }
    // A を ε 倍すると、k 次の項は ε^k 倍
    let eps: Vec<f64> = (0..=6).rev().map(|j| 0.5f64.powi(j)).collect();
    let small: Vec<Option<M>> = eps.iter().map(|e| shrunk(row, r, *e)).collect();
    let at = |e: f64, way: bool| -> M {
        let all = if way { &p.inside[last] } else { &p.direct[last] };
        let sum = (0..=k).fold(vec![0.0; n * n], |s, j| s.iter().zip(&all[j]).map(|(x, y)| x + y * e.powi(j as i32)).collect::<M>());
        if way { exponential(n, &sum) } else { sum }
    };
    let series = |way: bool| -> Vec<f64> { eps.iter().zip(&small).map(|(e, m)| m.as_ref().map_or(f64::NAN, |m| clean(size(&minus(m, &at(*e, way)))))).collect() };
    s.graphs.push(MiniSeries {
        title: scaled_title(k),
        xs: eps.clone(),
        series: vec![Series { name: "中身で足す".into(), ys: series(true) }, Series { name: "直接足す".into(), ys: series(false) }],
        log: [true, true],
        follow: Follow::None,
    });
}

fn scaled_title(k: usize) -> String {
    format!("行列を ε 倍したときの差（{k} 次までなら ε{} で縮む）", above(k + 1))
}

/// 動かす点: 行に書いたベクトル、無ければ ⚙ の点
fn start(row: &Row, r: &Read) -> Vec<f64> {
    r.start.clone().unwrap_or_else(|| ["expx", "expy", "expz"].iter().zip([1.0, 0.6, 0.8]).take(r.n).map(|(k, v)| row.settings.number(k, v)).collect())
}

fn picture(row: &Row, r: &Read, p: &Path, pick: &dyn Fn(usize) -> M, open: bool, s: &mut Scene) {
    let n = r.n;
    let v = start(row, r);
    let last = p.at.len() - 1;
    let far = std::cell::Cell::new(1.0f64);
    let put = |m: &M| -> P3 {
        let q = image(n, m, &v);
        far.set(q.iter().fold(far.get(), |m, x| m.max(x.abs())));
        row.place(&q)
    };
    let own: Vec<P3> = p.whole.iter().map(&put).collect();
    let base = line(s, if open { Role::Aux } else { Role::Main }, 0, "元の式で動く点の道", &own);
    let mut moving = vec![base];
    let mut mine = own.clone();
    if open {
        mine = (0..=last).map(|i| put(&pick(i))).collect();
        moving.push(line(s, Role::Main, 0, "選んだもので動く点の道", &mine));
    }
    if let Kind::Product { at, .. } = &r.kind {
        // 順番を逆にした道
        let order: Vec<&M> = at.iter().collect();
        let other: Vec<P3> = p.at.iter().map(|t| put(&stepped(n, &order, *t))).collect();
        line(s, Role::Aux, 2, "順番を逆にして動かした道", &other);
        line(s, Role::Result, 1, "終点の差", &[own[last], other[last]]);
        dot(s, Role::Aux, 2, "順番を逆にしたときの終点", other[last]);
    }
    let from = row.place(&v);
    let zero = row.place(&vec![0.0; n]);
    dot(s, Role::Faint, 0, "始めの点 p", from);
    let end = dot(s, Role::Result, 0, "元の式での終点", own[last]);
    s.arrows.push(Arrow { role: Role::Main, tone: 0, from: zero, to: mine[last], tag: String::new() });
    // ▶ で時刻を進める
    let shots: Vec<usize> = (0..=last).step_by(EACH).chain((last % EACH != 0).then_some(last)).collect();
    let mut tracks: Vec<Track> = moving.iter().map(|l| Track { target: Target::Lines(*l), part: Part::Shown, data: shots.iter().flat_map(|k| [0.0, (*k + 1) as f64]).collect() }).collect();
    tracks.push(Track { target: Target::Points(end), part: Part::All, data: shots.iter().flat_map(|k| own[*k]).collect() });
    tracks.push(Track { target: Target::Arrows, part: Part::All, data: shots.iter().flat_map(|k| zero.into_iter().chain(mine[*k])).collect() });
    let name = match &r.kind {
        Kind::Product { .. } => "段".to_string(),
        Kind::Ordered { var, .. } => r.letter.as_ref().map_or_else(|| if var.starts_with("prodvar") { "s".into() } else { var.clone() }, |l| crate::expand::screen_name(&l.0).to_string()),
    };
    let texts = shots.iter().map(|k| format!("{name} = {}: 元の式 {}{}", plain(p.at[*k]), vector(&image(n, &p.whole[*k], &v)), if open { format!("・選んだもの {}", vector(&image(n, &pick(*k), &v))) } else { String::new() })).collect();
    s.frames = Some(Frames { name, times: shots.iter().map(|k| p.at[*k]).collect(), at: shots.len() - 1, tracks, texts });
    if r.start.is_none() {
        let key = |k: usize| if k < n { Write::Setting(["expx", "expy", "expz"][k].into()) } else { Write::None };
        s.handles.push(InputPoint { at: from, write: [key(0), key(1), if row.flat { Write::None } else { key(2) }], within: None });
    }
    s.actions.push(Action { label: "図に合わせる".into(), what: Act::Zoom([0.0, 0.0, 0.0, far.get() * 1.15]) });
}
