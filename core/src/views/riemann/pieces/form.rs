//! 種類を広げたリーマン和の、本来の形（文書 28 の 2.5a の (c)）: $\sum_i\sum_jf(\xi_i,\eta_j)\Delta x_i\Delta y_j$・
//! $\sum_kf(\gamma(\tau_k))\lVert\gamma(t_k)-\gamma(t_{k-1})\rVert$・$\sum_{i,j}F(S)\cdot(S_u\times S_v)\Delta u_i\Delta v_j$ など。
//! 並べる順とボタンは 1 変数（[`super::super::form`]）と同じ: 書いた形 → 代表点の決まり → 一般項を入れた形 → 閉じた形・厳密値 → 数

use super::super::form::{argument, exact_tex, exact_value, name_tex, number_tex, readable, rounded, tag_name, wrapped, written_tag, Shape, Stages};
use super::super::{balanced, bin, gcd, num, tidy, whole, Kind, Sum, Tags, INDEX};
use super::{vars, wanted, Fun, Pieces, Sort};
use crate::ellipsis::tex_of;
use crate::exact::{convert::Converter, latex, simplify, term::{self, Term}, Budget};
use crate::expand::{Def, Expander};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 項を並べて書く数
const LISTED: usize = 6;
/// 厳密値の道に使う仕事の量
const WORK: u64 = 300_000;
/// 厳密値を項ごとに足す小片の数
const EXACT: f64 = 400.0;

/// 番号の文字（分割ごと。区間の数の式に出る文字は避ける）
fn indices(p: &Pieces) -> Vec<String> {
    if p.dims() == 1 {
        return vec![INDEX.into()];
    }
    let mut used = Vec::new();
    p.axes.iter().filter_map(|a| a.count.as_ref()).for_each(|c| c.collect_vars(&mut used));
    let free: Vec<String> = ["i", "j", "k", "l", "m", "p", "q", "r", "s"].iter().map(|s| s.to_string()).filter(|s| !used.contains(s)).collect();
    (0..p.dims()).map(|d| free.get(d).cloned().unwrap_or_else(|| format!("k_{{{}}}", d + 1))).collect()
}

/// 分割 d の点の文字（決まらなければ、行にできない仮の文字）
fn letter(p: &Pieces, d: usize) -> String {
    p.axes[d].letter.clone().or_else(|| wanted(p.map.is_some(), p.dims(), d).first().map(|s| s.to_string())).unwrap_or_else(|| "x".into())
}

/// 番号の文字を k から `to` に替える
fn indexed(e: &Expr, to: &str) -> Expr {
    e.substitute(&|v| (v == INDEX).then(|| Expr::Var(to.into())))
}

/// 代表点を、書ける形にした分割の決まり。1 つの ζ を別の分割にも使うときは、選び方の割合（左端・右端）に直す
fn writable(p: &Pieces, a: &Sum) -> Option<Sum> {
    if !p.shared {
        return Some(a.clone());
    }
    a.share().map(|s| a.with_share(s))
}

/// 代表点の LaTeX にする式（書けなければ $\zeta_{ij}$）
fn tags(p: &Pieces, ks: &[String]) -> Option<Vec<Expr>> {
    p.axes.iter().enumerate().map(|(d, a)| Some(indexed(&written_tag(&writable(p, a)?, &letter(p, d)), &ks[d]))).collect()
}

fn list(e: &[Expr]) -> String {
    e.iter().map(tex_of).collect::<Vec<_>>().join(",")
}

/// 関数の値の LaTeX: 名前なら $f(\cdot)$、式ならその式
fn applied(f: &Fun, args: &[Expr], inside: Option<String>) -> Option<String> {
    match &f.name {
        Some(n) => Some(format!("{}\\left({}\\right)", name_tex(n), inside.unwrap_or_else(|| list(args)))),
        None if !f.letters.iter().any(|l| f.body.uses_var(l)) => readable(shown(&f.body)),
        None => readable(shown(&f.at(args))),
    }
}

/// 式の LaTeX（組は括弧、和は括弧で包む）
fn shown(e: &Expr) -> String {
    match e {
        Expr::Tuple(v) => format!("\\left({}\\right)", list(v)),
        e => wrapped(e),
    }
}

/// 分割 d の点 $x_{k+s}$
fn node(letter: &str, k: &str, s: i32) -> Expr {
    let k = Expr::Var(k.into());
    Expr::Index { name: letter.into(), index: Box::new(if s == 0 { k } else { bin(BinOp::Sub, k, num(f64::from(-s))) }) }
}

/// 区間の数の LaTeX と、スライダーを使う式なら、その式
fn count(a: &Sum) -> (String, Option<Expr>) {
    match a.count.as_ref().filter(|e| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.is_empty() && !v.iter().any(|n| n == INDEX)
    }) {
        Some(e) => (tex_of(e), Some(e.clone())),
        None => (a.nodes.count().to_string(), None),
    }
}

/// 図形の上の点の LaTeX $\gamma(\tau_k)$（名前の無い図形は、成分を並べたもの）
fn placed(g: &Fun, at: &[Expr]) -> Option<String> {
    match &g.name {
        Some(n) => Some(format!("{}\\left({}\\right)", name_tex(n), list(at))),
        None => readable(shown(&g.at(at))),
    }
}

/// 図形の上の点での、関数の値の LaTeX
fn value(p: &Pieces, x: &mut Expander, at: &[Expr]) -> Option<String> {
    let Some(g) = &p.map else { return applied(&p.f, at, None) };
    if p.f.name.is_some() {
        // 名前の無い図形は、成分をそのまま引数に: f(cos τ_k, sin τ_k)
        let inside = match (&g.name, g.at(at)) {
            (None, Expr::Tuple(v)) => readable(list(&v))?,
            _ => placed(g, at)?,
        };
        return applied(&p.f, &[], Some(inside));
    }
    let point: Vec<Expr> = match g.opened(x, at)? {
        Expr::Tuple(v) => v,
        Expr::Matrix { items, .. } => items,
        _ => return None,
    };
    applied(&p.f, &point, None)
}

/// 名前のある図形の、変数の名前（$S_u$ の u）
fn letters(x: &Expander, g: &Fun) -> Option<Vec<String>> {
    match x.defs.get(g.name.as_deref()?) {
        Some(Def::Function { args, .. }) => Some(args.clone()),
        _ => None,
    }
}

/// 1 段目の、足すものの文と、そのまま行として読み戻せるか
pub(crate) fn written(x: &mut Expander, p: &Pieces) -> Option<(Shape, bool)> {
    let ks = indices(p);
    let indices: Vec<[String; 3]> = ks.iter().zip(&p.axes).map(|(k, a)| [k.clone(), "1".into(), count(a).0]).collect();
    let widths: String = (0..p.dims()).map(|d| format!("\\Delta {}_{{{}}}", name_tex(&letter(p, d)), ks[d])).collect();
    // 代表点に名前か規則があり、点の文字がこの分割のもののときだけ、行にできる
    let own = p.axes.iter().all(|a| a.letter.is_some() && (p.kind != Kind::Tagged || matches!(a.tags, Tags::Share(_)) || tag_name(a).is_some() || p.shared));
    if p.kind != Kind::Tagged {
        let op = if p.kind == Kind::Upper { "\\sup" } else { "\\inf" };
        let names: Vec<Expr> = if p.f.name.is_some() { (0..p.dims()).map(|d| Expr::Var(wanted(false, p.dims(), d).first().unwrap_or(&"x").to_string())).collect() } else { p.f.letters.iter().map(|l| Expr::Var(l.clone())).collect() };
        let point = if names.len() == 1 { tex_of(&names[0]) } else { format!("\\left({}\\right)", list(&names)) };
        let cell: Vec<String> = (0..p.dims()).map(|d| format!("\\left[{},{}\\right]", tex_of(&node(&letter(p, d), &ks[d], -1)), tex_of(&node(&letter(p, d), &ks[d], 0)))).collect();
        let value = format!("{op}_{{{point}\\in{}}}{}", cell.join("\\times"), applied(&p.f, &names, None)?);
        return Some((Shape { indices, value, size: format!("\\,{widths}") }, false));
    }
    let Some(at) = tags(p, &ks) else {
        // 1 つの ζ から小片ごとに選んだ点（手・乱数・任意）: ζ_{ij}
        let name = tag_name(&p.axes[0]).map_or("\\zeta".into(), |n| name_tex(&n));
        let z = format!("{name}_{{{}}}", ks.concat());
        let inside = match &p.map {
            None => z,
            Some(g) => format!("{}\\left({z}\\right)", g.name.as_ref().map_or("\\Phi".into(), |n| name_tex(n))),
        };
        let f = p.f.name.as_ref().map_or("f".to_string(), |n| name_tex(n));
        let value = format!("{f}\\left({inside}\\right)");
        let size = if p.map.is_none() { widths } else { size(x, p, &ks, &[], &format!("{name}_{{{}}}", ks.concat()), &widths)?.0 };
        return Some((Shape { indices, value, size }, false));
    };
    let value = if p.f.is_one() { String::new() } else { value(p, x, &at)? };
    if p.map.is_none() {
        return Some((Shape { indices, value, size: widths }, own));
    }
    let (size, whole) = size(x, p, &ks, &at, &list(&at), &widths)?;
    Some((Shape { indices, value, size }, own && whole))
}

/// 小片の大きさの LaTeX と、行として読めるか
fn size(x: &mut Expander, p: &Pieces, ks: &[String], at: &[Expr], inside: &str, widths: &str) -> Option<(String, bool)> {
    let g = p.map.as_ref()?;
    let sort = p.sort().ok()?;
    let boxed = |t: String| if p.f.parts.is_some() { format!("\\cdot\\left({t}\\right)") } else { format!("\\left\\|{t}\\right\\|") };
    if p.dims() == 1 {
        let l = letter(p, 0);
        let (a, b) = (placed(g, &[node(&l, &ks[0], -1)])?, placed(g, &[node(&l, &ks[0], 0)])?);
        return Some((boxed(format!("{b}-{a}")), true));
    }
    let name = g.name.as_ref().map(|n| name_tex(n));
    if matches!(sort, Sort::Surface | Sort::Flux) && p.space == 3 {
        if let (Some(n), Some(l)) = (&name, letters(x, g)) {
            let side = |d: usize| format!("{n}_{{{}}}\\left({inside}\\right)", name_tex(&l[d]));
            return Some((format!("{}{widths}", boxed(format!("{}\\times {}", side(0), side(1)))), !at.is_empty()));
        }
    }
    // 名前の無い図形は、大きさの式を開いて書く。書けなければ記号で
    if !at.is_empty() && p.f.parts.is_none() {
        if let Some(t) = density(x, p).map(|d| put(&d, at)).and_then(|d| readable(wrapped(&d))) {
            let dot = if !p.f.is_one() && t.starts_with(|c: char| c.is_ascii_digit()) { "\\cdot " } else { "" };
            return Some((format!("{dot}{t}{widths}"), name.is_none()));
        }
    }
    let n = name.unwrap_or("\\Phi".into());
    Some(match sort {
        Sort::Flux | Sort::HyperFlux => (format!("\\cdot N\\left({inside}\\right){widths}"), false),
        _ => (format!("\\sqrt{{\\det\\left(J_{{{n}}}^{{\\mathsf{{T}}}}J_{{{n}}}\\right)}}{widths}"), false),
    })
}

fn put(e: &Expr, at: &[Expr]) -> Expr {
    e.substitute(&|n| (0..at.len()).find(|d| n == super::var(*d)).map(|d| at[d].clone()))
}

/// 接する小片の大きさの、変数の式 $\sqrt{\det(J^{\mathsf T}J)}$（簡約したもの）
fn density(x: &mut Expander, p: &Pieces) -> Option<Expr> {
    let one = Fun { name: None, letters: Vec::new(), body: num(1.0), parts: None };
    let unit = vec![num(1.0); p.dims()];
    let e = Pieces { f: one, ..p.clone() }.term(x, &vars(p.dims()), &unit, &unit, &unit).ok()?;
    let e = x.scalar(&e).ok()?;
    Some(simpler(x, p, &e).unwrap_or(e))
}

/// $\cos^2=1-\sin^2$（`to` が cos なら逆）で、片方の 2 乗を消して展開した式。三角関数の多項式なら、これで 1 つの形に決まる
fn pythagoras(t: &Term, to: Func) -> Term {
    fn go(t: &Term, to: Func) -> Term {
        let list = |v: &[Term]| v.iter().map(|x| go(x, to)).collect::<Vec<_>>();
        match t {
            Term::Add(v) => term::add(list(v)),
            Term::Mul(v) => term::mul(list(v)),
            Term::Fn(f, v) => term::call(*f, list(v)),
            Term::Pow(b, e) => {
                let from = if to == Func::Sin { Func::Cos } else { Func::Sin };
                if let (Term::Fn(f, v), Term::Num(n)) = (&**b, &**e) {
                    if let Some(n) = (*f == from).then(|| (2..=12).find(|k| Term::int(*k) == Term::Num(n.clone()))).flatten() {
                        let one = term::sub(Term::one(), term::pow(term::call(to, v.clone()), Term::int(2)));
                        let rest = if n % 2 == 1 { (**b).clone() } else { Term::one() };
                        return term::mul(vec![term::pow(one, Term::int(n / 2)), rest]);
                    }
                }
                term::pow(go(b, to), go(e, to))
            }
            t => t.clone(),
        }
    }
    crate::exact::commands::expand(&go(&crate::exact::commands::expand(t), to))
}

/// 根号の中が 2 乗の積なら外す（$\sqrt{\sin^2u}=\lvert\sin u\rvert$）
fn unrooted(e: &Expr) -> Expr {
    let abs = |b: &Expr| if matches!(b, Expr::Num(_)) { b.clone() } else { Expr::Call(Func::Abs, vec![b.clone()]) };
    match e {
        Expr::Num(v) if *v >= 0.0 && v.sqrt().fract() == 0.0 => num(v.sqrt()),
        Expr::Bin(BinOp::Pow, b, n) => match whole(n) {
            Some(2.0) => abs(b),
            Some(n) if n % 2.0 == 0.0 => Expr::Call(Func::Abs, vec![bin(BinOp::Pow, (**b).clone(), num(n / 2.0))]),
            _ => Expr::Call(Func::Sqrt, vec![e.clone()]),
        },
        Expr::Bin(BinOp::Mul, a, b) => crate::diff::mul(unrooted(a), unrooted(b)),
        e => Expr::Call(Func::Sqrt, vec![e.clone()]),
    }
}

/// 簡約した式（元の式と数で合うときだけ）。根号の因子は、中を簡約してから外し、箱の全部で 0 以上の式の | | も外す
fn simpler(x: &mut Expander, p: &Pieces, e: &Expr) -> Option<Expr> {
    if let Expr::Bin(BinOp::Mul, a, b) = e {
        let (p1, p2) = (simpler(x, p, a), simpler(x, p, b));
        let out = crate::diff::mul(p1.unwrap_or_else(|| (**a).clone()), p2.unwrap_or_else(|| (**b).clone()));
        return Some(out).filter(|o| o != e);
    }
    let inside = match e {
        Expr::Call(Func::Sqrt, v) => v.first()?,
        e => e,
    };
    let found = polished(x, p, inside)?;
    if std::ptr::eq(inside, e) {
        return Some(found);
    }
    let out = unrooted(&found);
    let ends: Vec<(String, Expr, Expr)> = p.axes.iter().enumerate().map(|(d, a)| { let (lo, hi) = a.nodes.ends(); (super::var(d), num(lo), num(hi)) }).collect();
    Some(out.rewrite(&|n| match n {
        Expr::Call(Func::Abs, v) => {
            let mut x = Expander::new(x.defs, x.params);
            // 端の丸め（sin π = 1.2e-16）の分だけ見逃す
            let low = crate::views::choice::reach::reach_box(&mut x, &v[0], &ends).ok().filter(|r| r.proven)?.lo;
            (low >= -1e-12).then(|| v[0].clone())
        }
        _ => None,
    }))
}

/// 厳密値の道で簡約した式（元の式と数で合うときだけ）
fn polished(x: &mut Expander, p: &Pieces, e: &Expr) -> Option<Expr> {
    let m = p.dims();
    // 厳密値の道の文字は、式に出てこない 1 文字にする（長い名前は、読み戻すときに積に分かれる）
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    let names: Vec<String> = ["p", "q", "k", "l", "m", "n", "g", "h", "s", "a", "b", "c"].iter().map(|s| s.to_string()).filter(|s| !used.contains(s)).take(m).collect();
    if names.len() < m {
        return None;
    }
    let own = put(e, &names.iter().map(|n| Expr::Var(n.clone())).collect::<Vec<_>>());
    let (found, _) = crate::exact::with_work_limit(WORK, || {
        let mut c = Converter::new(x.defs, x.params);
        for n in &names {
            c.assume.set(n, crate::exact::assume::Props::REAL);
        }
        let binds = names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
        let t = c.term_with(binds, &own).ok()?;
        // 三角関数の 2 乗をそろえた形と、簡約の探索の、短いもの
        let all = [t.clone(), pythagoras(&t, Func::Sin), pythagoras(&t, Func::Cos)];
        let best = all.into_iter().min_by_key(|t| simplify::score(t, simplify::Prefer::default()))?;
        Some(simplify::simplify(&best, &c.assume, simplify::Prefer::default(), &Budget::new(WORK / 10)))
    });
    let text = latex::to_engine(&found?);
    let back = crate::parser::parse_with(&text, &[]).ok()?;
    let back = back.substitute(&|n| names.iter().position(|w| w == n).map(|d| Expr::Var(super::var(d))));
    // 箱の中の点で比べる
    let same = [0.21, 0.5, 0.83].iter().enumerate().all(|(j, s)| {
        let at: Vec<Expr> = p.axes.iter().enumerate().map(|(d, a)| { let (lo, hi) = a.nodes.ends(); num(lo + (hi - lo) * (s + 0.07 * (j as f64 - d as f64)).clamp(0.05, 0.95)) }).collect();
        let v = |e: &Expr, x: &mut Expander| crate::expand::isolated(|| super::super::number(x, &put(e, &at))).ok();
        matches!((v(e, x), v(&back, x)), (Some(a), Some(b)) if (a - b).abs() <= 1e-9 * a.abs().max(1e-3))
    });
    (same && back.node_count() <= e.node_count()).then_some(back)
}

/// 等分の一般項: 分割ごとの代表点・両端・幅（等分でない・規則の無い選び方なら `None`）
struct General {
    at: Vec<Expr>,
    lo: Vec<Expr>,
    hi: Vec<Expr>,
    widths: Vec<Expr>,
}

fn evenly(p: &Pieces, ks: &[String]) -> Option<General> {
    let mut out = General { at: Vec::new(), lo: Vec::new(), hi: Vec::new(), widths: Vec::new() };
    for (a, k) in p.axes.iter().zip(ks) {
        let n = count(a).1.unwrap_or_else(|| num(a.nodes.count() as f64));
        let k = Expr::Var(k.clone());
        let (at, width) = a.general(&k, &n)?;
        out.at.push(at);
        out.widths.push(width);
        out.lo.push(a.with_share(0.0).general(&k, &n)?.0);
        out.hi.push(a.with_share(1.0).general(&k, &n)?.0);
    }
    Some(out)
}

/// 幅の積を 1 つの分数に（$\frac12\cdot\frac13$ → $\frac16$・$\frac1n\cdot\frac1m$ → $\frac1{nm}$）
fn product(widths: &[Expr]) -> Expr {
    let (mut top, mut under) = ((1.0, Vec::new()), (1.0, Vec::new()));
    fn take(e: &Expr, to: &mut (f64, Vec<Expr>)) {
        match (whole(e), e) {
            (Some(v), _) => to.0 *= v,
            (_, Expr::Bin(BinOp::Mul, a, b)) => {
                take(a, to);
                take(b, to);
            }
            _ => to.1.push(e.clone()),
        }
    }
    for w in widths {
        match w {
            Expr::Bin(BinOp::Div, a, b) => {
                take(a, &mut top);
                take(b, &mut under);
            }
            e => take(e, &mut top),
        }
    }
    let g = gcd(top.0, under.0);
    let join = |(v, list): (f64, Vec<Expr>)| -> Expr {
        // 同じ因子は累乗に
        let mut powers: Vec<(Expr, f64)> = Vec::new();
        for e in list {
            match powers.iter_mut().find(|p| p.0 == e) {
                Some(p) => p.1 += 1.0,
                None => powers.push((e, 1.0)),
            }
        }
        let rest = powers.into_iter().map(|(e, n)| if n == 1.0 { e } else { bin(BinOp::Pow, e, num(n)) }).reduce(|a, b| bin(BinOp::Mul, a, b));
        match rest {
            Some(r) if v == 1.0 => r,
            Some(r) => bin(BinOp::Mul, num(v), r),
            None => num(v),
        }
    };
    let (a, b) = (join((top.0 / g, top.1)), join((under.0 / g, under.1)));
    if matches!(b, Expr::Num(v) if v == 1.0) { a } else { bin(BinOp::Div, a, b) }
}

/// 2 段目: 等分の一般項を入れた文
fn general(x: &mut Expander, p: &Pieces) -> Option<Shape> {
    let ks = indices(p);
    let g = evenly(p, &ks)?;
    let indices: Vec<[String; 3]> = ks.iter().zip(&p.axes).map(|(k, a)| [k.clone(), "1".into(), count(a).0]).collect();
    let wide = product(&g.widths);
    let width = if matches!(wide, Expr::Num(v) if v == 1.0) { String::new() } else { format!("\\cdot {}", readable(wrapped(&wide))?) };
    let point: Vec<Expr> = match &p.map {
        None => g.at.clone(),
        Some(f) => match f.opened(x, &g.at)? {
            Expr::Tuple(v) => v,
            _ => return None,
        },
    };
    let value = match p.f.opened(x, &point).and_then(|e| readable(shown(&e))) {
        Some(t) => t,
        None => applied(&p.f, &point, None)?,
    };
    let one = value == "1";
    let Some(map) = &p.map else {
        // 定数 1 の関数では、大きさだけ
        let size = if one && !width.is_empty() { width.trim_start_matches("\\cdot ").to_string() } else { width };
        return Some(Shape { indices, value: if one && !size.is_empty() { String::new() } else { value }, size });
    };
    if p.dims() == 1 {
        let mut side = |at: &[Expr]| map.opened(x, at).and_then(|e| readable(shown(&e)));
        let t = format!("{}-{}", side(&g.hi)?, side(&g.lo)?);
        return Some(if p.f.parts.is_some() {
            Shape { indices, value, size: format!("\\cdot\\left({t}\\right)") }
        } else {
            Shape { indices, value: if one { String::new() } else { value }, size: format!("\\left\\|{t}\\right\\|") }
        });
    }
    // 接する小片: 値と大きさをまとめて、簡約した式
    let unit = vec![num(1.0); p.dims()];
    let e = p.term(x, &vars(p.dims()), &unit, &unit, &unit).and_then(|e| x.scalar(&e)).ok()?;
    let e = simpler(x, p, &e).unwrap_or(e);
    let t = readable(wrapped(&put(&e, &g.at))).filter(|t| t.len() <= 400)?;
    Some(if t == "1" && !width.is_empty() { Shape { indices, value: String::new(), size: width.trim_start_matches("\\cdot ").into() } } else { Shape { indices, value: t, size: width } })
}

/// 規則の無い選び方・等分でない分割: 項を並べた文（$n$ 重で、少ないときだけ）
fn listed(x: &mut Expander, p: &Pieces) -> Option<String> {
    if p.count() > LISTED as f64 || p.map.is_some() {
        return None;
    }
    let mut out = Vec::new();
    let mut cut = false;
    for c in 0..p.count() as u128 {
        let ks = p.split(c);
        let mut at = Vec::new();
        for (a, &k) in p.axes.iter().zip(&ks) {
            let (e, c) = rounded(&a.tag(x, k).ok()?);
            cut |= c;
            at.push(e);
        }
        let wide: f64 = p.axes.iter().zip(&ks).map(|(a, &k)| a.nodes.at(k) - a.nodes.at(k - 1)).product();
        let (wide, c) = rounded(&num(tidy(wide)));
        cut |= c;
        let value = p.f.opened(x, &at).and_then(|e| readable(shown(&e))).or_else(|| applied(&p.f, &at, None))?;
        out.push(format!("{value}\\cdot {}", tex_of(&wide)));
    }
    Some(format!("{}{}", if cut { "\\approx " } else { "=" }, out.join("+")))
}

/// $\sum_{k=1}^{hi}$ `t` の閉じた形。項ごとに、番号 k を使わない因子（ほかの分割の番号・個数）を外に出してから足す
fn summed(t: &Term, k: &str, hi: &Term, n: usize) -> Option<Term> {
    use crate::exact::{diff::subst_checked, finite_sum, integrate::has};
    let parts = match crate::exact::commands::expand(t) {
        Term::Add(v) => v,
        t => vec![t],
    };
    let mut out = Vec::new();
    for p in parts {
        let list = match p {
            Term::Mul(v) => v,
            t => vec![t],
        };
        let (own, rest): (Vec<Term>, Vec<Term>) = list.into_iter().partition(|f| has(f, k));
        let own = term::mul(own);
        let sum = if !has(&own, k) {
            hi.clone()
        } else if matches!(hi, Term::Num(_)) {
            // 個数が数の分割は、1 つずつ
            if n > LISTED * LISTED {
                return None;
            }
            term::add((1..=n).map(|j| subst_checked(&own, k, &Term::int(j as i64)).ok()).collect::<Option<Vec<_>>>()?)
        } else {
            finite_sum::closed_form(&own, k, &Term::one(), hi, &Budget::new(WORK)).ok()??
        };
        out.push(term::mul(rest.into_iter().chain([sum]).collect()));
    }
    let out = term::add(out);
    Some(simplify::simplify(&out, &Default::default(), simplify::Prefer::Factored, &Budget::new(WORK / 10)))
}

/// 3 段目: 文字 n の閉じた形と、厳密値
fn closed(x: &mut Expander, p: &Pieces, v: f64) -> (Option<String>, Option<String>) {
    use crate::exact::assume::Props;
    let ks = indices(p);
    let symbols: Vec<Option<Expr>> = p.axes.iter().map(|a| count(a).1).collect();
    let simple = p.map.is_none() || p.dims() > 1;
    if simple && symbols.iter().any(Option::is_some) {
        let mut names = Vec::new();
        symbols.iter().flatten().for_each(|e| e.collect_vars(&mut names));
        let term = evenly(p, &ks).and_then(|g| {
            if p.map.is_none() {
                return Some(bin(BinOp::Mul, p.f.opened(x, &g.at)?, product(&g.widths)));
            }
            let unit = vec![num(1.0); p.dims()];
            let e = p.term(x, &vars(p.dims()), &unit, &unit, &unit).and_then(|e| x.scalar(&e)).ok()?;
            let e = simpler(x, p, &e).unwrap_or(e);
            Some(bin(BinOp::Mul, put(&e, &g.at), product(&g.widths)))
        });
        if let Some(t) = term {
            let (found, _) = crate::exact::with_work_limit(WORK, || {
                let mut c = Converter::new(x.defs, x.params);
                for n in names.iter().chain(&ks) {
                    c.assume.set(n, Props::INTEGER);
                }
                let binds: Vec<(String, Term)> = names.iter().chain(&ks).map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
                let mut t = c.term_with(binds.clone(), &t).ok()?;
                for d in (0..p.dims()).rev() {
                    let top = symbols[d].clone().unwrap_or_else(|| num(p.axes[d].nodes.count() as f64));
                    let hi = c.term_with(binds.clone(), &top).ok()?;
                    t = summed(&t, &ks[d], &hi, p.axes[d].nodes.count())?;
                }
                Some((t, c.decimal))
            });
            if let Some((f, decimal)) = found {
                let mut c = Converter::new(x.defs, x.params);
                let now = names.iter().try_fold(f.clone(), |t, n| {
                    let v = c.term(&num(x.params.get(n)?.re)).ok()?;
                    crate::exact::diff::subst_checked(&t, n, &v).ok()
                });
                if let Some(value) = now.and_then(|t| exact_tex(x, &t, decimal, v)) {
                    let form = Some(latex::to_latex(&f, &latex::Style { decimal, input: false })).filter(|t| t.len() <= 200);
                    return (form, Some(value));
                }
            }
        }
    }
    if p.count() > EXACT {
        return (None, None);
    }
    let Ok(terms) = p.terms(x) else { return (None, None) };
    (None, exact_value(x, &balanced(&terms), v))
}

/// 行に書いた和 $R(f,\Delta_1\times\Delta_2,\zeta;S)$ の LaTeX
pub(crate) fn head(p: &Pieces) -> String {
    fn arg(e: &Expr) -> String {
        match e {
            Expr::Op { op, args } if op == "cross" => args.iter().map(arg).collect::<Vec<_>>().join("\\times "),
            Expr::Tuple(v) => format!("\\left({}\\right)", v.iter().map(arg).collect::<Vec<_>>().join(",")),
            e => argument(e),
        }
    }
    let args: Vec<String> = p.written.iter().take(3).filter(|a| !matches!(a, Expr::Text(_))).map(arg).collect();
    let g = p.written.get(3).map_or(String::new(), |g| format!(";{}", arg(g)));
    format!("{}\\left({}{g}\\right)", name_tex(&p.name), args.join(","))
}

/// 代表点の決まりの行
fn rule(x: &mut Expander, p: &Pieces) -> Option<String> {
    if p.kind != Kind::Tagged {
        return None;
    }
    if p.shared {
        let Tags::Chosen(c) = &p.axes[0].tags else { return None };
        let how = if c.arbitrary() { "小片ごとに任意".to_string() } else { format!("どの分割でも {}", c.rule.label()) };
        return Some(format!("{}\\ \\text{{: {how}}}", name_tex(c.name())));
    }
    let mut out: Vec<String> = Vec::new();
    for a in &p.axes {
        let t = match &a.tags {
            Tags::Chosen(c) => c.explain(x).ok(),
            Tags::Items(v) => {
                let shown: Vec<String> = v.iter().take(8).map(|e| tex_of(&rounded(e).0)).collect();
                Some(format!("{}=\\left({}{}\\right)", tag_name(a).map_or("\\zeta".into(), |n| name_tex(&n)), shown.join(","), if v.len() > 8 { ",\\dots" } else { "" }))
            }
            _ => None,
        };
        out.extend(t.filter(|t| !out.contains(t)));
    }
    (!out.is_empty()).then(|| out.join(",\\quad "))
}

/// 和の本来の形の全部の段（`v` は値）
pub(crate) fn stages(x: &mut Expander, p: &Pieces, v: Option<f64>) -> Stages {
    let mut out = Stages::default();
    let mut chain: Vec<String> = Vec::new();
    let own = !p.written.is_empty();
    if own {
        let head = head(p);
        let shape = written(x, p);
        chain.push(match &shape {
            Some((t, _)) => format!("{head}={}", t.tex()),
            None => head,
        });
        out.row = shape.filter(|s| s.1).map(|s| s.0.tex());
    }
    let rule = rule(x, p);
    if p.kind == Kind::Tagged && !p.arbitrary() {
        if let Some(t) = general(x, p) {
            let t = t.tex();
            chain.push(format!("={t}"));
            out.general = Some(t);
        } else if let Some(t) = listed(x, p) {
            chain.push(t);
        }
    }
    if let Some(v) = v.filter(|v| v.is_finite() && !p.arbitrary()) {
        let (form, value) = if p.kind == Kind::Tagged { closed(x, p, v) } else { (None, None) };
        let (n, sure) = number_tex(v);
        let mut last = String::new();
        if let Some(f) = form.filter(|f| Some(f) != value.as_ref()) {
            last.push_str(&format!("={f}"));
        }
        if let Some(t) = value.filter(|t| *t != n) {
            last.push_str(&format!("={t}"));
        }
        last.push_str(&format!("{}{n}", if sure { "=" } else { "\\approx " }));
        chain.push(last);
    } else if let Some(v) = v.filter(|_| !p.arbitrary()) {
        chain.push(format!("={}", number_tex(v).0));
    }
    out.whole = chain.concat();
    if let Some(r) = rule {
        chain.insert(usize::from(own), r);
    }
    out.lines = chain;
    out
}
