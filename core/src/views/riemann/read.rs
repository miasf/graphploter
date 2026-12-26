//! 本来の形を入れる（文書 28 の 2.5a の (b)）: Σ で書いた行から、関数・分割・代表点を読み取る。**値はいつも今までの Σ の計算**で、
//! ここで決めるのは絵と説明だけ。読み取った形は、必ず元の式と数で比べて確かめる（[`agrees`]。n がスライダーなら n を 3 つ）
//!
//! 1. 名前から: `f({zeta}_(k)) @lap x_(k)`・`f({zeta}_(k))(x_(k)-x_(k-1))`（幅が分割の幅。[`by_names`]）
//! 2. 等分: `f(a+k(b-a)/n)(b-a)/n`・`(1/n) Σ f(k/n)`（定義した関数の引数が番号の 1 次式で、幅と同じ刻み。[`by_steps`]）
//! 3. 関数も分割も書いていない `(k/n)^2 (1/n)` は、読み方が 1 つに決まらないので勧めるだけ（[`suggested`]）

use super::super::partition::{nodes_of, short, Nodes};
use super::{bin, num, number, tidy, Integrand, Kind, Sum, Tags, POINT};
use crate::eval::{Params, Program};
use crate::expand::{sequence_index, split_subscript, Expander};
use crate::parser::{BinOp, Expr};

/// 読み取りの答え
#[derive(Debug, Clone)]
pub(crate) enum Found {
    /// リーマン和でない
    No,
    /// リーマン和
    Sum(Box<Sum>),
    /// リーマン和とも読める（関数の x の式と、[0, 1] の等分の和）
    Maybe(Box<Sum>),
    /// 分割の幅を掛けているが、代表点が区間の外（理由の文）
    Outside(String),
}

/// 番号を動かす Σ 1 つと、その外と中の因子（真なら割る側）
struct Series {
    var: String,
    lo: i64,
    hi: i64,
    /// 上の端の式
    top: Expr,
    factors: Vec<(Expr, bool)>,
}

/// 積・商を因子に分ける
pub(super) fn factors(e: &Expr, under: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, under, out);
            factors(b, under, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, under, out);
            factors(b, !under, out);
        }
        Expr::Num(v) if *v == 1.0 => {}
        e => out.push((e.clone(), under)),
    }
}

pub(super) fn product(list: &[(Expr, bool)]) -> Expr {
    let mut out: Option<Expr> = None;
    for (e, under) in list {
        out = Some(match (out, under) {
            (None, false) => e.clone(),
            (None, true) => bin(BinOp::Div, num(1.0), e.clone()),
            (Some(a), false) => bin(BinOp::Mul, a, e.clone()),
            (Some(a), true) => bin(BinOp::Div, a, e.clone()),
        });
    }
    out.unwrap_or(num(1.0))
}

fn series(x: &mut Expander, e: &Expr) -> Option<Series> {
    let mut outer = Vec::new();
    factors(e, false, &mut outer);
    let at = outer.iter().position(|(e, under)| !under && matches!(e, Expr::Binder { op, .. } if op == "sum"))?;
    let (Expr::Binder { var, args, body, .. }, _) = outer.remove(at) else { return None };
    if outer.iter().any(|(e, _)| e.uses_var(&var) || matches!(e, Expr::Binder { .. })) {
        return None;
    }
    let args = super::super::partition::bounds(x, &var, &args, &body).ok()?.unwrap_or(args);
    let [lo, top] = args.as_slice() else { return None };
    if top.infinity_sign().is_some() || lo.infinity_sign().is_some() {
        return None;
    }
    let (a, b) = (x.integer(lo, "Σ の範囲").ok()?, x.integer(top, "Σ の範囲").ok()?);
    if b < a {
        return None;
    }
    factors(&body, false, &mut outer);
    Some(Series { var, lo: a, hi: b, top: top.clone(), factors: outer })
}

/// 式の行を読み取る
pub(crate) fn read(x: &mut Expander, e: &Expr) -> Found {
    let Some(s) = crate::expand::isolated(|| series(x, e)) else { return Found::No };
    if let Some(found) = crate::expand::isolated(|| by_names(x, &s)) {
        return found;
    }
    if let Some(sum) = crate::expand::isolated(|| by_steps(x, &s)) {
        return Found::Sum(Box::new(sum));
    }
    crate::expand::isolated(|| suggested(x, &s)).map_or(Found::No, |s| Found::Maybe(Box::new(s)))
}

pub(super) fn put(e: &Expr, var: &str, v: f64) -> Expr {
    e.substitute(&|n| (n == var).then_some(num(v)))
}

/// 式の中の、番号を使う部分式の全部（小さい順。関数の引数を先に）
pub(super) fn pieces(e: &Expr, var: &str) -> Vec<Expr> {
    let args = std::cell::RefCell::new(Vec::new());
    let all = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|n| {
        if n.uses_var(var) {
            if let Expr::Apply { args: a, .. } | Expr::Call(_, a) = n {
                args.borrow_mut().extend(a.iter().cloned());
            }
            all.borrow_mut().push(n.clone());
        }
        None
    });
    let (mut args, mut all) = (args.into_inner(), all.into_inner());
    all.sort_by_key(Expr::node_count);
    args.append(&mut all);
    args
}

/// 部分式 `part` を変数 [`POINT`] に替えて、番号が消えれば、その関数
fn function_of(e: &Expr, part: &Expr, var: &str) -> Option<Integrand> {
    let body = e.rewrite(&|n| (n == part).then(|| Expr::Var(POINT.into())));
    if body.uses_var(var) || !body.uses_var(POINT) {
        return None;
    }
    Some(match &body {
        Expr::Apply { name, primes: 0, args } if matches!(args.as_slice(), [Expr::Var(v)] if v == POINT) => Integrand::Named(name.clone()),
        _ => Integrand::Body(POINT.into(), body),
    })
}

/// 分割の幅の因子: 点の文字・番号のずれ s（[x_{k+s-1}, x_{k+s}]）・スティルチェスの g
pub(super) fn width_factor(x: &Expander, e: &Expr, var: &str) -> Option<(String, i64, Option<Integrand>)> {
    let node = |e: &Expr| -> Option<(String, i64)> {
        let Expr::Index { name, index } = e else { return None };
        let (1, s) = sequence_index(index, var)? else { return None };
        super::super::partition::is_letter(x, name).then(|| (name.clone(), s))
    };
    match e {
        Expr::Op { op, args } if op == "nodewidth" => node(args.first()?).map(|(l, s)| (l, s, None)),
        Expr::Bin(BinOp::Sub, a, b) => {
            if let (Some((l, s)), Some((m, t))) = (node(a), node(b)) {
                return (l == m && t == s - 1).then_some((l, s, None));
            }
            let (Expr::Apply { name: g, primes: 0, args: p }, Expr::Apply { name: h, primes: 0, args: q }) = (&**a, &**b) else { return None };
            let ((l, s), (m, t)) = (node(p.first()?)?, node(q.first()?)?);
            (g == h && l == m && t == s - 1).then(|| (l, s, Some(Integrand::Named(g.clone()))))
        }
        _ => None,
    }
}

/// 1. 分割の点の幅を掛けた和
fn by_names(x: &mut Expander, s: &Series) -> Option<Found> {
    let at = s.factors.iter().position(|(e, under)| !under && width_factor(x, e, &s.var).is_some())?;
    let (letter, shift, weight) = width_factor(x, &s.factors[at].0, &s.var)?;
    let rest: Vec<(Expr, bool)> = s.factors.iter().enumerate().filter(|(j, _)| *j != at).map(|(_, f)| f.clone()).collect();
    let rest = product(&rest);
    let partition = partition_name(x, &letter)?;
    let nodes = nodes_of(x, &partition).ok()?;
    let n = nodes.count();
    let full = s.lo + shift == 1 && s.hi + shift == n as i64;
    let count = super::super::partition::count_expr(x, &partition);
    let base = |f: Integrand, tags: Tags| Sum {
        kind: Kind::Tagged,
        name: String::new(),
        f,
        nodes: nodes.clone(),
        tags,
        weight: weight.clone(),
        written: Vec::new(),
        count: count.clone(),
        letter: Some(letter.clone()),
    };
    // 番号を使わない（定数の）関数
    if !rest.uses_var(&s.var) {
        return full.then(|| Found::Sum(Box::new(base(Integrand::Body(POINT.into(), rest.clone()), Tags::Share(0.0)))));
    }
    let mut outside: Option<String> = None;
    for part in pieces(&rest, &s.var) {
        // 番号だけの式・関数の値は、代表点でない（点の四則だけ）
        if !indexed(&part) || !is_point(&part) {
            continue;
        }
        let Some(f) = function_of(&rest, &part, &s.var) else { continue };
        // 小区間 j の代表点は、番号 j − shift の値
        let tag = part.substitute(&|v| (v == s.var).then(|| if shift == 0 { Expr::Var(super::INDEX.into()) } else { bin(BinOp::Sub, Expr::Var(super::INDEX.into()), num(shift as f64)) }));
        let tags = chosen(x, &part, &s.var, shift, &nodes).unwrap_or(Tags::Term(super::INDEX.into(), tag));
        let sum = base(f, tags);
        let (from, to) = ((s.lo + shift).max(1) as usize, (s.hi + shift).clamp(0, n as i64) as usize);
        match place(x, &sum, from, to) {
            Some(Ok(_)) if !full => return Some(Found::No),
            Some(Ok(share)) => {
                let tags = share.map_or(sum.tags.clone(), |t| if matches!(sum.tags, Tags::Chosen(_)) { sum.tags.clone() } else { Tags::Share(t) });
                return Some(Found::Sum(Box::new(Sum { tags, ..sum })));
            }
            Some(Err((j, v))) if outside.is_none() => {
                outside = Some(format!("代表点が区間の外です（{} は、幅を掛けた区間 [{}, {}] に入りません）", short(v), short(nodes.at(j - 1)), short(nodes.at(j))));
            }
            _ => {}
        }
    }
    Some(outside.map_or(Found::No, Found::Outside))
}

/// 点の文字の分割の名前
pub(super) fn partition_name(x: &Expander, letter: &str) -> Option<Expr> {
    super::super::partition::of_letter(x, letter).map(Expr::Var)
}

/// 点の四則だけの式か
pub(super) fn is_point(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Var(_) | Expr::Index { .. } => true,
        Expr::Neg(a) => is_point(a),
        Expr::Bin(BinOp::Pow, ..) => false,
        Expr::Bin(_, a, b) => is_point(a) && is_point(b),
        _ => false,
    }
}

/// 番号つきの名前を使う式か
pub(super) fn indexed(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Index { .. }));
        None
    });
    found.get()
}

/// 同じ番号の、選んだ元の行の名前か
pub(super) fn chosen(x: &mut Expander, part: &Expr, var: &str, shift: i64, nodes: &Nodes) -> Option<Tags> {
    let Expr::Index { name, index } = part else { return None };
    if sequence_index(index, var)? != (1, shift) {
        return None;
    }
    let c = super::choices_of(x, &Expr::Var(name.clone())).ok()??;
    c.nodes().is_some_and(|d| super::same(d, nodes)).then_some(Tags::Chosen(c))
}

/// 代表点が、番号 from〜to の小区間に入っているか。入っていれば、どこでも同じ割合（0・1/2・1）ならその割合。入っていなければ、その区間と点
#[allow(clippy::type_complexity)]
pub(super) fn place(x: &mut Expander, s: &Sum, from: usize, to: usize) -> Option<Result<Option<f64>, (usize, f64)>> {
    let near = 1e-9;
    let mut share: Option<Option<f64>> = None;
    for j in from..=to.min(from + super::KEPT) {
        let t = s.tag(x, j).ok()?;
        let v = number(x, &t).ok()?;
        let (a, b) = (s.nodes.at(j - 1), s.nodes.at(j));
        let at = (v - a) / (b - a);
        if !(-near..=1.0 + near).contains(&at) {
            return Some(Err((j, v)));
        }
        let kind = [0.0, 0.5, 1.0].into_iter().find(|t| (at - t).abs() < near);
        share = Some(match share {
            None => kind,
            Some(k) if k == kind => k,
            _ => None,
        });
    }
    Some(Ok(share?))
}

/// 番号の 1 次式の、書いたずれ c（$k-1$ なら −1、$2k-1$ なら −1/2。無ければ 0）
fn written_shift(e: &Expr, var: &str) -> f64 {
    // いちばん内側の k + c（1 + (k − 1)/4 では k − 1）
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|n| {
        let mut vars = Vec::new();
        n.collect_vars(&mut vars);
        if matches!(n, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) && vars == [var.to_string()] {
            found.borrow_mut().push(n.clone());
        }
        None
    });
    let Some(n) = found.into_inner().into_iter().min_by_key(Expr::node_count) else { return 0.0 };
    let Ok(p) = Program::compile_with(&n, &[var], &Params::default()) else { return 0.0 };
    let [a, b, c] = [0.0, 1.0, 2.0].map(|k| super::eval(&p, k));
    if b != a && (c - b - (b - a)).abs() < 1e-12 { a / (b - a) } else { 0.0 }
}

/// 上の端が使うスライダー（1 つだけのとき。区間の数を文字のまま持つ）
fn slider(x: &Expander, top: &Expr) -> Option<String> {
    let mut v = Vec::new();
    top.collect_vars(&mut v);
    match v.as_slice() {
        [n] if x.params.contains_key(n) => Some(n.clone()),
        _ => None,
    }
}

/// 区間の数の式（番号が 0 からなら n − 1 + 1 を n に）
pub(super) fn cells_of(top: &Expr, lo: i64) -> Option<Expr> {
    match (lo, top) {
        (1, e) => Some(e.clone()),
        (0, Expr::Bin(BinOp::Sub, a, b)) if matches!(**b, Expr::Num(v) if v == 1.0) => Some((**a).clone()),
        (0, Expr::Num(v)) => Some(num(v + 1.0)),
        (0, e) => Some(bin(BinOp::Add, e.clone(), num(1.0))),
        _ => None,
    }
}

/// [a, b] の n 等分
pub(super) fn even(x: &mut Expander, a: Expr, b: Expr, n: f64) -> Option<Nodes> {
    nodes_of(x, &Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![a, b]), num(n)] }).ok()
}

/// 番号の 1 次式の代表点 `tag` が等分のものなら、その分割と、小区間の中の割合と、幅
pub(super) fn steady(x: &mut Expander, tag: &Expr, (var, lo, hi, top): (&str, i64, i64, &Expr)) -> Option<(Nodes, f64, f64)> {
    if !matches!(lo, 0 | 1) {
        return None;
    }
    let at = |x: &mut Expander, k: f64| number(x, &put(tag, var, k)).ok();
    let v: Vec<f64> = (0..4).map(|k| at(x, k as f64)).collect::<Option<_>>()?;
    let w = v[1] - v[0];
    let scale = v.iter().fold(w.abs(), |m, v| m.max(v.abs()));
    if !(w > 0.0) || v.windows(2).any(|p| (p[1] - p[0] - w).abs() > 1e-9 * scale) {
        return None;
    }
    let n = (hi - lo + 1) as f64;
    // 代表点の割合: 書いたずれから。端が n によらない（n を変えても動かない）ものを選ぶ
    let guess = lo as f64 + written_shift(tag, var);
    let usual = lo as f64;
    let slider = slider(x, top);
    let start = |x: &mut Expander, t: f64| number(x, &put(tag, var, lo as f64 - t)).ok();
    let mut found = None;
    for t in [guess, usual, 1.0, 0.0, 0.5] {
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        let a = start(x, t)?;
        let steady = match &slider {
            Some(m) => [n + 1.0, 2.0 * n + 3.0].iter().all(|v| with_param(x, m, *v, |y| start(y, t)).is_some_and(|b| (a - b).abs() <= 1e-9 * scale)),
            None => true,
        };
        if steady {
            found = Some((t, a));
            break;
        }
    }
    let (share, a) = found.or_else(|| start(x, usual).map(|a| (usual, a)))?;
    let (a, b) = (tidy(a), tidy(a + w * n));
    let near = |v: f64| if v.abs() < 1e-12 * scale { 0.0 } else { v };
    Some((even(x, num(near(a)), num(near(b)), n)?, share, w))
}

/// 2. 定義した関数の引数が番号の 1 次式で、その刻みと同じ幅を掛けた和
fn by_steps(x: &mut Expander, s: &Series) -> Option<Sum> {
    if !matches!(s.lo, 0 | 1) {
        return None;
    }
    let (inside, width): (Vec<_>, Vec<_>) = s.factors.iter().cloned().partition(|(e, _)| e.uses_var(&s.var));
    let rest = product(&inside);
    let tags = std::cell::RefCell::new(Vec::new());
    let _ = rest.rewrite(&|n| {
        if let Expr::Apply { args, .. } = n {
            if let [a] = args.as_slice() {
                if a.uses_var(&s.var) && !indexed(a) && !tags.borrow().contains(a) {
                    tags.borrow_mut().push(a.clone());
                }
            }
        }
        None
    });
    let [tag] = tags.into_inner().try_into().ok()?;
    let f = function_of(&rest, &tag, &s.var)?;
    // 幅を書いていない Σ f(k) は、ふつうの和
    if width.is_empty() {
        return None;
    }
    let w = number(x, &product(&width)).ok()?;
    let (nodes, share, step) = steady(x, &tag, (&s.var, s.lo, s.hi, &s.top))?;
    let scale = nodes.ends().0.abs().max(nodes.ends().1.abs()).max(w.abs());
    if (step - w).abs() > 1e-9 * scale {
        return None;
    }
    let sum = Sum { kind: Kind::Tagged, name: String::new(), f, nodes, tags: Tags::Share(share), weight: None, written: Vec::new(), count: cells_of(&s.top, s.lo), letter: None };
    agrees(x, s, &sum).then_some(sum)
}

/// スライダー `name` の値だけを変えて計算する
fn with_param<T>(x: &Expander, name: &str, v: f64, f: impl FnOnce(&mut Expander) -> T) -> T {
    let mut params = x.params.clone();
    params.insert(name.into(), num_complex::Complex64::new(v, 0.0));
    f(&mut Expander::new(x.defs, &params))
}

/// 読み取った和が、元の Σ の項と同じか（初め・真ん中・終わりの 3 項と、多すぎなければ和の全部）
fn agrees(x: &mut Expander, s: &Series, sum: &Sum) -> bool {
    let body = product(&s.factors);
    let n = sum.nodes.count();
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-9);
    [1, n.div_ceil(2), n].into_iter().all(|j| {
        let own = number(x, &put(&body, &s.var, (s.lo + j as i64 - 1) as f64));
        let read = sum.tag(x, j).and_then(|t| number(x, &bin(BinOp::Mul, sum.f.at(&t), sum.size(j))));
        matches!((own, read), (Ok(a), Ok(b)) if near(a, b))
    })
}

/// 0 を足す・1 を掛けるなどを片付ける
pub(crate) fn tidied(e: &Expr) -> Expr {
    let is = |e: &Expr, v: f64| matches!(e, Expr::Num(n) if *n == v);
    match e {
        Expr::Neg(a) => match tidied(a) {
            Expr::Num(v) => num(-v),
            Expr::Neg(b) => *b,
            a => Expr::Neg(Box::new(a)),
        },
        Expr::Bin(op, a, b) => {
            let (a, b) = (tidied(a), tidied(b));
            if let (Expr::Num(p), Expr::Num(q)) = (&a, &b) {
                let v = match op {
                    BinOp::Add => p + q,
                    BinOp::Sub => p - q,
                    BinOp::Mul => p * q,
                    BinOp::Div => p / q,
                    BinOp::Pow => p.powf(*q),
                };
                if v.is_finite() && v.fract() == 0.0 && v.abs() < 1e9 {
                    return num(v);
                }
            }
            match op {
                BinOp::Add if is(&a, 0.0) => b,
                BinOp::Add | BinOp::Sub if is(&b, 0.0) => a,
                BinOp::Mul if is(&a, 1.0) => b,
                BinOp::Mul | BinOp::Div | BinOp::Pow if is(&b, 1.0) => a,
                BinOp::Mul if is(&a, 0.0) || is(&b, 0.0) => num(0.0),
                _ => bin(*op, a, b),
            }
        }
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(tidied).collect()),
        e => e.clone(),
    }
}

/// 数 `v` を（指数を除いて）文字 `name` に替えた式
fn lifted(e: &Expr, v: f64, name: &str) -> Expr {
    e.rewrite(&|n| match n {
        Expr::Num(w) if *w == v => Some(Expr::Var(name.into())),
        Expr::Bin(BinOp::Pow, a, b) => Some(bin(BinOp::Pow, lifted(a, v, name), (**b).clone())),
        _ => None,
    })
}

/// 項 T(k, n) を $g(\frac kn)\frac1n$ と見たときの g（x の式）。n によらなければ `None`
pub(super) fn unit_function(x: &mut Expander, term: &Expr, var: &str, n: &str, shift: f64) -> Option<Expr> {
    if !term.uses_var(var) || !term.uses_var(n) || indexed(term) {
        return None;
    }
    // スライダー n の今の値を入れずに、2 変数の式として
    let mut params = x.params.clone();
    params.remove(n);
    let e = Expander::new(x.defs, &params).scalar(term).ok()?;
    let p = Program::compile_with(&e, &[var, n], &params).ok()?;
    let at = |u: f64, m: f64| {
        let mut out = [f64::NAN];
        p.eval_batch_real(&[&[u * m - shift], &[m]], &mut out);
        out[0] * m
    };
    // n によらないことは式の形で（下の n の値で 0 になる (n − 3)(n − 7)… は、点では見えない）
    // n = w² と置くと、正の数であることが形で分かる（√n² = n）
    let (u, w) = ("riemannu", "riemannw");
    let count = bin(BinOp::Pow, Expr::Var(w.into()), num(2.0));
    let place = bin(BinOp::Sub, bin(BinOp::Mul, Expr::Var(u.into()), count.clone()), num(shift));
    let own = e.substitute(&|v| if v == var { Some(place.clone()) } else { (v == n).then(|| count.clone()) });
    let scaled = bin(BinOp::Mul, own, count.clone());
    if crate::solve::form::degree(&scaled, &[w], &[u, w], &params) != Some(0) {
        return None;
    }
    let mut values = Vec::new();
    for u in [0.13, 0.37, 0.58, 0.71, 0.94] {
        let v = at(u, 7.0);
        if !v.is_finite() || [3.0, 20.0, 101.0].iter().any(|m| !((at(u, *m) - v).abs() <= 1e-9 * v.abs().max(1e-6))) {
            return None;
        }
        values.push((u, v));
    }
    // n = 1 を入れれば、x の式になる
    let k = if shift == 0.0 { Expr::Var("x".into()) } else { bin(BinOp::Sub, Expr::Var("x".into()), num(shift)) };
    let g = term.substitute(&|v| if v == var { Some(k.clone()) } else if v == n { Some(num(1.0)) } else { None });
    let g = folded(&tidied(&g));
    let q = Program::compile_with(&Expander::new(x.defs, x.params).scalar(&g).ok()?, &["x"], x.params).ok()?;
    values.iter().all(|(u, v)| (super::eval(&q, *u) - v).abs() <= 1e-9 * v.abs().max(1e-6)).then_some(g)
}

/// x − 1 + 1・(2(x + 1/2) − 1)/2 のような 1 次式を、数で確かめて x に
fn folded(e: &Expr) -> Expr {
    e.rewrite(&|n| {
        let mut vars = Vec::new();
        n.collect_vars(&mut vars);
        if matches!(n, Expr::Var(_)) || vars != ["x"] {
            return None;
        }
        let p = Program::compile_with(n, &["x"], &Params::default()).ok()?;
        [0.3, 1.7, -2.2, 5.9].iter().all(|v| (super::eval(&p, *v) - v).abs() < 1e-12).then(|| Expr::Var("x".into()))
    })
}

/// 3. 関数も分割も書いていない和: [0, 1] の n 等分とも読めるか
fn suggested(x: &mut Expander, s: &Series) -> Option<Sum> {
    if !matches!(s.lo, 0 | 1) || s.hi - s.lo < 1 {
        return None;
    }
    let term = product(&s.factors);
    let n = (s.hi - s.lo + 1) as f64;
    let count = cells_of(&s.top, s.lo)?;
    // 個数の文字（数で書いた個数は、その数の所を文字に）
    let (term, name) = match &count {
        Expr::Var(v) => (term, v.clone()),
        Expr::Num(v) => (lifted(&term, *v, "riemanncount"), "riemanncount".to_string()),
        _ => return None,
    };
    let shift = written_shift(&term, &s.var);
    let mut found = None;
    for c in [shift, 0.0] {
        let share = s.lo as f64 + c;
        if (0.0..=1.0).contains(&share) {
            if let Some(g) = unit_function(x, &term, &s.var, &name, c) {
                found = Some((g, share));
                break;
            }
        }
    }
    let (g, share) = found?;
    let nodes = even(x, num(0.0), num(1.0), n)?;
    let sum = Sum { kind: Kind::Tagged, name: String::new(), f: Integrand::Body("x".into(), g), nodes, tags: Tags::Share(share), weight: None, written: Vec::new(), count: Some(count), letter: None };
    agrees(x, s, &sum).then_some(sum)
}

/// $\lim_{n\to\infty}\sum$ の中身が等分のリーマン和なら、その関数と両端
pub(crate) fn limit(x: &mut Expander, e: &Expr) -> Option<Sum> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || args.first()?.infinity_sign() != Some(1) || split_subscript(var).is_some() {
        return None;
    }
    crate::expand::without_param(var, || with_param(x, var, 8.0, |y| {
        crate::expand::isolated(|| {
            let s = series(y, body)?;
            let sum = by_steps(y, &s).or_else(|| suggested(y, &s))?;
            matches!(cells_of(&s.top, s.lo)?, Expr::Var(v) if v == *var).then_some(sum)
        })
    }))
}
