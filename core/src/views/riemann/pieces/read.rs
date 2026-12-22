//! 種類を広げたリーマン和を、本来の形で入れる（文書 28 の 2.5a の (c)）: $\sum_i\sum_j$・$\sum_k\cdots\lVert\gamma(t_k)-\gamma(t_{k-1})\rVert$ で書いた行から、
//! 関数・図形・分割・代表点を読み取る。**値はいつも今までの $\Sigma$ の計算**で、読み取った形は、必ず元の式と小片ごとに数で比べる（[`agrees`]）
//!
//! 1. 大きさの因子から種類を決める: 番号ごとの幅 $\Delta x_i$、弦 $\lVert\gamma(t_k)-\gamma(t_{k-1})\rVert$・$\cdot(\gamma(t_k)-\gamma(t_{k-1}))$、
//!    接する小片 $\lVert S_u\times S_v\rVert$・$\cdot(S_u\times S_v)$
//! 2. 幅を書いていない $\sum_i\sum_jf(\frac in,\frac jm)\frac1{nm}$ は、定義した関数の引数が番号の 1 次式で、刻みの積が掛けた数と同じときだけ（[`by_steps`]）
//! 3. $f(S)\lVert S_u\times S_v\rVert$ のように点を省いた書き方は、代表点を補った文にする（[`spelled`]）

use super::super::read::{cells_of, chosen, factors, indexed, is_point, partition_name, pieces, place, product, put, steady, width_factor};
use super::super::{bin, num, number, Integrand, Kind, Sum, Tags, INDEX, POINT};
use super::{size_of, var, Fun, Pieces};
use crate::expand::{sequence_index, Def, Expander};
use crate::parser::{BinOp, Expr, INDEXED};
use crate::views::partition::{is_letter, nodes_of, short, Nodes};

/// 読み取りの答え
#[derive(Debug, Clone)]
pub(crate) enum Found {
    Sum(Box<Pieces>),
    /// 小片の大きさを掛けているが、代表点が小区間の外（理由の文）
    Outside(String),
}

/// 入れ子の Σ 1 つ分の番号
struct Index {
    var: String,
    lo: i64,
    hi: i64,
    /// 上の端の式
    top: Expr,
}

/// 入れ子の Σ と、全部の因子（真なら割る側）
struct Nest {
    indices: Vec<Index>,
    factors: Vec<(Expr, bool)>,
}

fn nest(x: &mut Expander, e: &Expr) -> Option<Nest> {
    let mut out = Nest { indices: Vec::new(), factors: Vec::new() };
    let mut now = e.clone();
    loop {
        let mut list = Vec::new();
        factors(&now, false, &mut list);
        let Some(at) = list.iter().position(|(e, under)| !under && matches!(e, Expr::Binder { op, .. } if op == "sum")) else {
            out.factors.append(&mut list);
            return (!out.indices.is_empty()).then_some(out);
        };
        let (Expr::Binder { var, args, body, .. }, _) = list.remove(at) else { return None };
        if list.iter().any(|(e, _)| e.uses_var(&var) || matches!(e, Expr::Binder { .. })) || out.indices.iter().any(|i| i.var == var) {
            return None;
        }
        out.factors.append(&mut list);
        let args = crate::views::partition::bounds(x, &var, &args, &body).ok()?.unwrap_or(args);
        let [lo, top] = args.as_slice() else { return None };
        if lo.infinity_sign().is_some() || top.infinity_sign().is_some() {
            return None;
        }
        let (a, b) = (x.integer(lo, "Σ の範囲").ok()?, x.integer(top, "Σ の範囲").ok()?);
        if b < a {
            return None;
        }
        out.indices.push(Index { var, lo: a, hi: b, top: top.clone() });
        now = *body;
    }
}

/// 式の行を読み取る（1 変数のリーマン和・ふつうの和なら `None`）
pub(crate) fn read(x: &mut Expander, e: &Expr) -> Option<Found> {
    let n = crate::expand::isolated(|| nest(x, e))?;
    crate::expand::isolated(|| by_names(x, &n)).or_else(|| crate::expand::isolated(|| by_steps(x, &n)).map(|p| Found::Sum(Box::new(p))))
}

/// 点 $x_{k+s}$ の文字と番号のずれ
fn node(x: &Expander, e: &Expr, var: &str) -> Option<(String, i64)> {
    let Expr::Index { name, index } = e else { return None };
    let (1, s) = sequence_index(index, var)? else { return None };
    is_letter(x, name).then(|| (name.clone(), s))
}

/// 弦 $\gamma(t_k)-\gamma(t_{k-1})$: 点の文字・番号のずれ・図形
fn chord(x: &mut Expander, e: &Expr, var: &str) -> Option<(String, i64, Fun)> {
    let Expr::Bin(BinOp::Sub, a, b) = e else { return None };
    let found = pieces(a, var).into_iter().find_map(|p| node(x, &p, var))?;
    let (letter, s) = found;
    let open = |e: &Expr, s: i64| {
        e.rewrite(&|n| match n {
            Expr::Index { name, index } if *name == letter && sequence_index(index, var) == Some((1, s)) => Some(Expr::Var(super::var(0))),
            _ => None,
        })
    };
    let (p, q) = (open(a, s), open(b, s - 1));
    if p != q || p.uses_var(var) {
        return None;
    }
    shape(x, &p, 1).map(|g| (letter, s, g))
}

/// 変数 [`var`] の式で書いた図形（名前の呼び出し $\gamma(u_0)$ なら、その名前）。値が組でなければ `None`
fn shape(x: &mut Expander, e: &Expr, m: usize) -> Option<Fun> {
    let own: Vec<String> = (0..m).map(var).collect();
    if let Expr::Apply { name, primes: 0, args } = e {
        if args.len() == m && args.iter().zip(&own).all(|(a, v)| matches!(a, Expr::Var(n) if n == v)) {
            let (arity, parts) = crate::expand::function_sides(name)?;
            let letters = match x.defs.get(name) {
                Some(Def::Function { args, .. }) => args.clone(),
                _ => own,
            };
            return (arity == m && parts > 1).then(|| Fun { name: Some(name.clone()), letters, body: Expr::Var(name.clone()), parts: Some(parts) });
        }
    }
    let parts = size_of(&x.scalar(e).ok()?).filter(|p| *p > 1)?;
    Some(Fun { name: None, letters: own, body: e.clone(), parts: Some(parts) })
}

/// $S_u(\sigma,\tau)$ の形: 図形の名前・微分する引数の番号・点
fn partial(x: &Expander, e: &Expr) -> Option<(String, usize, Vec<Expr>)> {
    match e {
        Expr::Op { op, args } if op == INDEXED => {
            let [Expr::Var(name), Expr::Var(by), at @ ..] = args.as_slice() else { return None };
            let Some(Def::Function { args: formal, .. }) = x.defs.get(name) else { return None };
            Some((name.clone(), formal.iter().position(|a| a == by)?, at.to_vec()))
        }
        // 引数が x, y の図形: 今までの @at(S_x, x, a, y, b)
        Expr::Op { op, args } if op == "at" => {
            let [Expr::Index { name, index }, rest @ ..] = args.as_slice() else { return None };
            let Expr::Var(by) = &**index else { return None };
            let Some(Def::Function { args: formal, .. }) = x.defs.get(name) else { return None };
            let at: Vec<Expr> = rest.chunks(2).filter_map(|p| p.get(1).cloned()).collect();
            Some((name.clone(), formal.iter().position(|a| a == by)?, at))
        }
        _ => None,
    }
}

/// 接する小片 $S_u\times S_v$: 図形の名前と点（順が逆なら `None`）
fn tangent(x: &Expander, e: &Expr) -> Option<(String, Vec<Expr>)> {
    let Expr::Op { op, args } = e else { return None };
    let [a, b] = args.as_slice() else { return None };
    if op != "cross" {
        return None;
    }
    let ((s, i, p), (t, j, q)) = (partial(x, a)?, partial(x, b)?);
    (s == t && p == q && (i, j) == (0, 1) && p.len() == 2).then_some((s, p))
}

/// 大きさの因子（幅のほか）
enum Extent {
    /// 弦の図形
    Chord(Fun),
    /// 接する小片の図形の名前と点
    Tangent(String, Vec<Expr>),
}

/// 1. 分割の点の幅・弦・接する小片を掛けた和
fn by_names(x: &mut Expander, n: &Nest) -> Option<Found> {
    let m = n.indices.len();
    let mut rest = n.factors.clone();
    let mut extent = None;
    let mut cells: Vec<(String, i64)> = Vec::new();
    if m == 1 {
        let v = &n.indices[0].var;
        let inside = |e: &Expr| match e {
            Expr::Op { op, args } if op == "norm" => args.first().cloned().map(|a| (a, false)),
            e => Some((e.clone(), true)),
        };
        let (at, letter, shift, g) = rest.iter().enumerate().find_map(|(j, (e, under))| {
            let (e, _) = inside(e).filter(|_| !under)?;
            chord(x, &e, v).map(|(l, s, g)| (j, l, s, g))
        })?;
        rest.remove(at);
        cells.push((letter, shift));
        extent = Some(Extent::Chord(g));
    } else {
        for i in &n.indices {
            let at = rest.iter().position(|(e, under)| !under && matches!(width_factor(x, e, &i.var), Some((_, _, None))))?;
            let (letter, shift, _) = width_factor(x, &rest[at].0, &i.var)?;
            rest.remove(at);
            cells.push((letter, shift));
        }
        let found = rest.iter().enumerate().find_map(|(j, (e, under))| {
            let e = match e {
                Expr::Op { op, args } if op == "norm" => args.first()?,
                e => e,
            };
            tangent(x, e).filter(|_| !under).map(|t| (j, t))
        });
        if let Some((at, (s, p))) = found {
            rest.remove(at);
            extent = Some(Extent::Tangent(s, p));
        }
    }
    // 座標の順（x, y, z・u, v, w）に並べる: Σ_jΣ_i と書いても、x が横
    let rank = |l: &str| ["x", "t", "u", "y", "v", "z", "w", "p", "q"].iter().position(|c| *c == l).unwrap_or(9);
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by_key(|&k| rank(&cells[k].0));
    let indices: Vec<&Index> = order.iter().map(|&k| &n.indices[k]).collect();
    let cells: Vec<(String, i64)> = order.iter().map(|&k| cells[k].clone()).collect();
    // 分割と、番号の全部を足しているか
    let mut parts = Vec::new();
    let mut full = true;
    for (i, (letter, shift)) in indices.iter().zip(&cells) {
        let e = partition_name(x, letter)?;
        let nodes = nodes_of(x, &e).ok()?;
        full &= i.lo + shift == 1 && i.hi + shift == nodes.count() as i64;
        parts.push((e, nodes));
    }
    // 番号ごとの代表点: その番号だけの点の式を、変数に替えると番号が消えるもの
    let mut body = product(&rest);
    let mut tags = Vec::new();
    for (d, i) in indices.iter().enumerate() {
        let (shift, nodes) = (cells[d].1, &parts[d].1);
        let others: Vec<&str> = indices.iter().filter(|j| j.var != i.var).map(|j| j.var.as_str()).collect();
        if !body.uses_var(&i.var) {
            tags.push((Tags::Share(0.0), None));
            continue;
        }
        let part = pieces(&body, &i.var).into_iter().find(|p| {
            indexed(p) && is_point(p) && !others.iter().any(|o| p.uses_var(o)) && !body.rewrite(&|n| (n == p).then(|| Expr::Var(var(d)))).uses_var(&i.var)
        })?;
        body = body.rewrite(&|n| (*n == part).then(|| Expr::Var(var(d))));
        let k = Expr::Var(INDEX.into());
        let tag = part.substitute(&|v| (v == i.var).then(|| if shift == 0 { k.clone() } else { bin(BinOp::Sub, k.clone(), num(shift as f64)) }));
        tags.push((chosen(x, &part, &i.var, shift, nodes).unwrap_or(Tags::Term(INDEX.into(), tag)), Some(part)));
    }
    // 関数と図形
    let own: Vec<Expr> = (0..m).map(|d| Expr::Var(var(d))).collect();
    let (map, f) = match extent {
        Some(Extent::Chord(g)) => {
            let f = pulled(x, &body, &g)?;
            (Some(g), f)
        }
        Some(Extent::Tangent(name, at)) => {
            // 大きさの点も、同じ代表点
            for (d, a) in at.iter().enumerate() {
                match &tags[d].1 {
                    Some(p) if p == a => {}
                    // 関数が代表点を使わない（f = 1）なら、大きさの点から
                    None if is_point(a) && indexed(a) => {
                        let (i, shift) = (indices[d], cells[d].1);
                        let k = Expr::Var(INDEX.into());
                        let tag = a.substitute(&|v| (v == i.var).then(|| if shift == 0 { k.clone() } else { bin(BinOp::Sub, k.clone(), num(shift as f64)) }));
                        tags[d] = (chosen(x, a, &i.var, shift, &parts[d].1).unwrap_or(Tags::Term(INDEX.into(), tag)), Some(a.clone()));
                    }
                    _ => return None,
                }
            }
            let g = shape(x, &Expr::Apply { name, primes: 0, args: own }, m)?;
            let f = pulled(x, &body, &g)?;
            (Some(g), f)
        }
        None => {
            let f = match &body {
                Expr::Apply { name, primes: 0, args } if *args == own => named(x, name)?,
                e => Fun { name: None, letters: (0..m).map(var).collect(), body: e.clone(), parts: None },
            };
            (None, f)
        }
    };
    let mut axes = Vec::new();
    let mut outside = None;
    for (d, ((e, nodes), (tags, _))) in parts.into_iter().zip(tags).enumerate() {
        let axis = Sum {
            kind: Kind::Tagged,
            name: String::new(),
            f: Integrand::Body(POINT.into(), Expr::Var(POINT.into())),
            count: crate::views::partition::count_expr(x, &e),
            tags,
            weight: None,
            written: Vec::new(),
            letter: Some(cells[d].0.clone()),
            nodes,
        };
        let i = indices[d];
        let (from, to) = ((i.lo + cells[d].1).max(1) as usize, (i.hi + cells[d].1).clamp(0, axis.nodes.count() as i64) as usize);
        match place(x, &axis, from, to)? {
            Ok(share) => {
                let tags = share.filter(|_| !matches!(axis.tags, Tags::Chosen(_))).map_or(axis.tags.clone(), Tags::Share);
                axes.push(Sum { tags, ..axis });
            }
            Err((j, v)) => {
                let text = format!("代表点が区間の外です（{} は、幅を掛けた区間 [{}, {}] に入りません）", short(v), short(axis.nodes.at(j - 1)), short(axis.nodes.at(j)));
                outside.get_or_insert(text);
                axes.push(axis);
            }
        }
    }
    if let Some(t) = outside {
        return Some(Found::Outside(t));
    }
    if !full {
        return None;
    }
    let space = map.as_ref().and_then(|g| g.parts).unwrap_or(m);
    let p = Pieces { kind: Kind::Tagged, name: String::new(), f, map, axes, shared: false, written: Vec::new(), space };
    p.sort().ok()?;
    agrees(x, n, &p, &order).then(|| Found::Sum(Box::new(p)))
}

/// 名前のある関数
fn named(x: &Expander, name: &str) -> Option<Fun> {
    let arity = crate::expand::function_arity(name)?;
    let letters = match x.defs.get(name) {
        Some(Def::Function { args, .. }) => args.clone(),
        _ => ["x", "y", "z", "w"].iter().take(arity).map(|s| s.to_string()).collect(),
    };
    let parts = crate::expand::function_sides(name).map(|s| s.1).filter(|p| *p > 1);
    Some(Fun { name: Some(name.into()), letters, body: Expr::Var(name.into()), parts })
}

/// 変数 [`var`] の式 `body` を、図形 `g` の上の点の関数と見る: $f(\gamma(u_0))$ なら f、変数を使わなければ定数（ほかの形は `None`）
fn pulled(x: &mut Expander, body: &Expr, g: &Fun) -> Option<Fun> {
    let m = g.letters.len();
    let own: Vec<Expr> = (0..m).map(|d| Expr::Var(var(d))).collect();
    if !(0..m).any(|d| body.uses_var(&var(d))) {
        let parts = size_of(&x.scalar(body).ok()?);
        return Some(Fun { name: None, letters: Vec::new(), body: body.clone(), parts });
    }
    let Expr::Apply { name, primes: 0, args } = body else { return None };
    let point = g.at(&own);
    let same = match (args.as_slice(), &point) {
        ([a], p) if a == p => true,
        (list, Expr::Tuple(p)) => list == p.as_slice(),
        _ => false,
    };
    named(x, name).filter(|_| same)
}

/// 2. 幅を書いていない等分の和 $\sum_i\sum_jf(\frac in,\frac jm)\frac1{nm}$
fn by_steps(x: &mut Expander, n: &Nest) -> Option<Pieces> {
    let m = n.indices.len();
    if m < 2 {
        return None;
    }
    let (inside, outer): (Vec<_>, Vec<_>) = n.factors.iter().cloned().partition(|(e, _)| n.indices.iter().any(|i| e.uses_var(&i.var)));
    let [(Expr::Apply { name, primes: 0, args }, false)] = inside.as_slice() else { return None };
    if args.len() != m || outer.is_empty() {
        return None;
    }
    let f = named(x, name).filter(|f| f.parts.is_none() && f.letters.len() == m)?;
    let mut wide = 1.0;
    let mut axes: Vec<Option<Sum>> = vec![None; m];
    // 引数 d の番号が、何番目の Σ のものか
    let mut order = vec![0; m];
    for (at, i) in n.indices.iter().enumerate() {
        // この番号を使う引数は 1 つだけ
        let mut own = args.iter().enumerate().filter(|(_, a)| a.uses_var(&i.var));
        let (d, tag) = own.next()?;
        if own.next().is_some() || indexed(tag) || n.indices.iter().any(|j| j.var != i.var && tag.uses_var(&j.var)) {
            return None;
        }
        let (nodes, share, w): (Nodes, f64, f64) = steady(x, tag, (&i.var, i.lo, i.hi, &i.top))?;
        wide *= w;
        order[d] = at;
        axes[d] = Some(Sum {
            kind: Kind::Tagged,
            name: String::new(),
            f: Integrand::Body(POINT.into(), Expr::Var(POINT.into())),
            nodes,
            tags: Tags::Share(share),
            weight: None,
            written: Vec::new(),
            count: cells_of(&i.top, i.lo),
            letter: None,
        });
    }
    let axes = axes.into_iter().collect::<Option<Vec<_>>>()?;
    let w = number(x, &product(&outer)).ok()?;
    if (w - wide).abs() > 1e-9 * wide.abs() {
        return None;
    }
    let p = Pieces { kind: Kind::Tagged, name: String::new(), f, map: None, axes, shared: false, written: Vec::new(), space: m };
    agrees(x, n, &p, &order).then_some(p)
}

/// 読み取った和が、元の Σ の項と同じか（番号を少しずつずらした 5 つの小片で。`order` は、分割ごとの Σ の順番）
fn agrees(x: &mut Expander, n: &Nest, p: &Pieces, order: &[usize]) -> bool {
    let body = product(&n.factors);
    let Ok(mut kernel) = p.kernel(x) else { return false };
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-6);
    let step = vec![1; p.dims()];
    (0..5usize).all(|j| {
        let ks: Vec<usize> = p.axes.iter().enumerate().map(|(d, a)| 1 + (a.nodes.count() - 1) * ((j + 2 * d) % 5) / 4).collect();
        let at = order.iter().zip(&ks).fold(body.clone(), |e, (at, k)| put(&e, &n.indices[*at].var, (n.indices[*at].lo + *k as i64 - 1) as f64));
        let own = number(x, &at);
        let read = p.block(x, &mut kernel, &[ks], &step).map(|b| b.term(0));
        matches!((own, read), (Ok(a), Ok(b)) if near(a, b))
    })
}

/// 3. 点を省いた $f(S)\lVert S_u\times S_v\rVert\Delta u_i\Delta v_j$ に、代表点を補った文と、その知らせ。
/// 代表点は、その分割の小区間から選ぶ行が 1 つだけあればそれ、無ければ左端。補う所が無ければ `None`
pub(crate) fn spelled(x: &mut Expander, text: &str) -> Option<(String, String)> {
    if !text.contains('×') || !text.contains("_(") {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    // 点の無い S_u × S_v
    let found = std::cell::RefCell::new(None);
    let _ = e.rewrite(&|n| {
        if let Expr::Op { op, args } = n {
            if let ("cross", [Expr::Index { name: a, index: i }, Expr::Index { name: b, index: j }]) = (op.as_str(), args.as_slice()) {
                if let (Some(Def::Function { args: formal, .. }), Expr::Var(i), Expr::Var(j)) = (x.defs.get(a), &**i, &**j) {
                    if a == b && *formal == [i.clone(), j.clone()] {
                        found.borrow_mut().get_or_insert((a.clone(), formal.clone()));
                    }
                }
            }
        }
        None
    });
    let (name, formal) = found.into_inner()?;
    let n = crate::expand::isolated(|| nest(x, &e))?;
    if n.indices.len() != 2 {
        return None;
    }
    let mut tags = Vec::new();
    for i in &n.indices {
        let (letter, s, _) = n.factors.iter().find_map(|(e, _)| width_factor(x, e, &i.var))?;
        let own: Vec<String> = x.defs.views.iter().filter(|c| crate::views::choice::is_choice(c) && crate::views::choice::letter_of(c).as_deref() == Some(&letter)).map(|c| c.name().to_string()).collect();
        let index = |s: i64| match s {
            0 => i.var.clone(),
            s if s < 0 => format!("{}-{}", i.var, -s),
            s => format!("{}+{s}", i.var),
        };
        tags.push(match own.as_slice() {
            [one] => format!("{}_({})", crate::views::written(one), index(s)),
            _ => format!("{letter}_({})", index(s - 1)),
        });
    }
    let at = format!("({},{})", tags[0], tags[1]);
    let word = crate::views::written(&name);
    let mut out = text.to_string();
    for l in &formal {
        let part = format!("{word}_({})", crate::views::written(l));
        out = after(&out, &part, &at, |next| next != Some('('));
    }
    out = after(&out, &word, &at, |next| !matches!(next, Some('(' | '_')) && !next.is_some_and(char::is_alphanumeric));
    let shown = |t: &str| t.replace(['{', '}'], "");
    Some((out, format!("{0}・{0}_{1}・{0}_{2} は、代表点 ({3}, {4}) での値と読みました", crate::views::choice::greek(&name), formal[0], formal[1], shown(&tags[0]), shown(&tags[1]))))
}

/// 文の中の言葉 `word`（前が文字でなく、後ろが `ok` のもの）の後ろに `add` を足す
fn after(text: &str, word: &str, add: &str, ok: impl Fn(Option<char>) -> bool) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find(word) {
        let before = rest[..k].chars().next_back().or(out.chars().next_back());
        let tail = &rest[k + word.len()..];
        out.push_str(&rest[..k + word.len()]);
        if !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '@')) && ok(tail.trim_start().chars().next()) {
            out.push_str(add);
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}
