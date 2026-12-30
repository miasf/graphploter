//! 2 つの複素数の関係 $w^2=z$・$w=z^2+c$・$w=e^z$ の、入力と出力を入れ替えたときの値の個数。
//!
//! 関係を、出力の文字 $u$ について $P(u)=0$（係数は入力 $v$ の多項式）か、$f(u)=h(v)$ の形に読み、
//! 「ふつうの $v$ での個数」と「違う個数になる $v$ の全部」を [`Count`] にする。
//!
//! | $f$ | $f(u)=t$ の解の個数 |
//! |---|---|
//! | $d$ 次の多項式 | $d$ 個。判別式が 0 になる $t$ では少ない |
//! | $Ae^{au+b}+B$ | 限りなく多い。$t=B$ では 0 個 |
//! | $\sin(au+b)$・$\cos(au+b)$ | どの $t$ でも限りなく多い |
//!
//! 宣言 $(z,w)\in\mathbb C^2$ の下の関係の行には、［`super::super::complex_zeros`］が [`both_ways`] の文を注に足す。
//! どちらの形でもなければ None（今までの道）。決めた値の行 $z=4$ は、集合の条件の中の $z$ に入れる（[`filled`]）

use std::cell::RefCell;

use num_complex::Complex64 as C;

use super::phase::Reader;
use super::verdict;
use crate::complex_rows::{Page, Told};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{tokenize, BinOp, Constant, Expr, Formula, Rel, SetE, Tok};
use crate::varieties::field::{shared, trimmed, Poly};
use crate::varieties::pieces::{number, Pc};
use crate::views::set_of_sets::{matching, name_of, split};
use crate::views::singular::numbers::{self, Cx};

/// 解の個数
#[derive(Debug, Clone, Copy, PartialEq)]
enum Size {
    Some(usize),
    Endless,
}

impl Size {
    fn face(self) -> String {
        match self {
            Size::Some(0) => "無し（0 個）".into(),
            Size::Some(n) => format!("{n} 個"),
            Size::Endless => "限りなく多い".into(),
        }
    }

    /// `個数 記号 n`
    fn holds(self, op: &str, n: f64) -> Option<bool> {
        let v = match self {
            Size::Some(k) => k as f64,
            Size::Endless => f64::INFINITY,
        };
        Some(match op {
            "=" => v == n,
            "≠" => v != n,
            "<" => v < n,
            "<=" => v <= n,
            ">" => v > n,
            ">=" => v >= n,
            _ => return None,
        })
    }
}

/// 入力の値ごとの、出力の個数
#[derive(Debug, Clone)]
struct Count {
    usual: Size,
    /// 個数の違う入力の全部
    special: Vec<(Cx, Size)>,
}

impl Count {
    fn face(&self, input: &str) -> String {
        let mut out = self.usual.face();
        if !self.special.is_empty() {
            let all: Vec<String> = self.special.iter().map(|(v, n)| format!("{input} = {} では{}{}", number(v), if matches!(n, Size::Some(k) if *k > 0) { " " } else { "" }, n.face())).collect();
            out.push_str(&format!("（{}）", all.join("、")));
        }
        out
    }
}

/// 1 変数の式の違う根の数（0 の式なら、どの値も根）
fn roots(c: Vec<Cx>) -> Option<Size> {
    let c = trimmed(c);
    Some(match c.len() {
        0 => Size::Endless,
        1 => Size::Some(0),
        n => {
            let slope = trimmed(c.iter().enumerate().skip(1).map(|(k, x)| x.scale(&Rat::from(k as u32))).collect());
            Size::Some(n - shared(&c, &slope)?.len())
        }
    })
}

fn line(p: &Pc) -> Vec<Cx> {
    let mut out = vec![Cx::zero(); p.degree() as usize + 1];
    p.t.iter().for_each(|(e, c)| out[e[0] as usize] = c.clone());
    trimmed(out)
}

/// 文字 `names` の、正確な係数の多項式
fn polynomial(e: &Expr, names: &[String], params: &Params) -> Option<Pc> {
    let open = RefCell::new(Vec::new());
    let p = Reader { names, params, open: &open }.read(e)?;
    Some(Poly { n: p.n, t: p.t.iter().map(|(e, c)| Some((e.clone(), c.exact()?))).collect::<Option<_>>()? })
}

/// 2 変数の式 P(u, v) の、v ごとの u の個数
fn by_polynomial(p: &Pc) -> Option<Count> {
    let d = p.t.keys().map(|e| e[0]).max()?;
    if d == 0 {
        return None;
    }
    let mut c = vec![Poly::zero(1); d as usize + 1];
    p.t.iter().for_each(|(e, x)| c[e[0] as usize].put(vec![e[1]], x.clone()));
    // 個数の変わりうる v: 先頭の係数が 0・判別式が 0
    let mut spots: Vec<Cx> = Vec::new();
    let mut add = |p: &Pc| -> Option<()> {
        let l = line(p);
        if l.len() > 1 {
            for r in numbers::all_roots(&l)? {
                if !spots.contains(&r) {
                    spots.push(r);
                }
            }
        }
        Some(())
    };
    add(&c[d as usize])?;
    // u^d の項と定数の項だけなら、定数の項の 0 が重根
    let middle = c[1..d as usize].iter().any(|x| !x.is_zero());
    if middle {
        let q = super::directions::discriminant(&c)?;
        // どの v でも重根のある式（重なった因子）
        if q.is_zero() {
            return None;
        }
        add(&q)?;
    } else if d > 1 {
        if c[0].is_zero() {
            return None;
        }
        add(&c[0])?;
    }
    let usual = Size::Some(d as usize);
    let special = spots.into_iter().map(|v| Some((v.clone(), roots(c.iter().map(|q| q.at(std::slice::from_ref(&v))).collect())?))).collect::<Option<Vec<_>>>()?;
    Some(Count { usual, special: special.into_iter().filter(|x| x.1 != usual).collect() })
}

/// 1 次式 $au+b$ で、$a$ が 0 でないか（係数は π なども可。スライダーの値で $a=0$ になることもある）
fn slanted(e: &Expr, u: &str, params: &Params) -> bool {
    fn degree(e: &Expr, u: &str) -> Option<u32> {
        if !e.uses_var(u) {
            return Some(0);
        }
        match e {
            Expr::Var(_) => Some(1),
            Expr::Neg(a) => degree(a, u),
            Expr::Bin(BinOp::Mul, a, b) => Some(degree(a, u)? + degree(b, u)?).filter(|_| ![a, b].iter().any(|x| matches!(***x, Expr::Num(0.0)))),
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(u) => degree(a, u),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => match (degree(a, u)?, degree(b, u)?) {
                (1, 0) | (0, 1) => Some(1),
                _ => None,
            },
            _ => None,
        }
    }
    let at = |v: f64| {
        let mut out = [C::new(0.0, 0.0)];
        let own = e.substitute(&|n| (n == u).then_some(Expr::Num(v)));
        crate::eval::Program::compile_with(&own, &[], params).ok()?.eval_batch(&[], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    degree(e, u) == Some(1) && at(1.0).zip(at(0.0)).is_some_and(|(a, b)| (a - b).norm() > 1e-12 * (1.0 + a.norm()))
}

/// 指数・三角関数の形
enum Wide {
    /// $e^{au+b}$ の `times` 倍 + `plus`
    Exp { times: Cx, plus: Cx },
    /// $\sin(au+b)$・$\cos(au+b)$
    Round,
}

fn wide(e: &Expr, u: &str, params: &Params) -> Option<Wide> {
    let constant = |e: &Expr| if e.uses_var(u) { None } else { polynomial(e, &[], params)?.as_constant() };
    let scaled = |w: Wide, c: Cx| if c.is_zero() { None } else { Some(match w { Wide::Exp { times, plus } => Wide::Exp { times: times.mul(&c), plus: plus.mul(&c) }, w => w }) };
    let moved = |w: Wide, c: Cx| match w { Wide::Exp { times, plus } => Wide::Exp { times, plus: plus.add(&c) }, w => w };
    match e {
        Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) && slanted(k, u, params) => Some(Wide::Exp { times: Cx::one(), plus: Cx::zero() }),
        Expr::Call(Func::Exp, v) if v.len() == 1 && slanted(&v[0], u, params) => Some(Wide::Exp { times: Cx::one(), plus: Cx::zero() }),
        Expr::Call(Func::Sin | Func::Cos, v) if v.len() == 1 && slanted(&v[0], u, params) => Some(Wide::Round),
        Expr::Neg(a) => scaled(wide(a, u, params)?, Cx::one().neg()),
        Expr::Bin(BinOp::Mul, a, b) => match constant(a) {
            Some(c) => scaled(wide(b, u, params)?, c),
            None => scaled(wide(a, u, params)?, constant(b)?),
        },
        Expr::Bin(BinOp::Div, a, b) => scaled(wide(a, u, params)?, constant(b)?.inverse()?),
        Expr::Bin(BinOp::Add, a, b) => match constant(a) {
            Some(c) => Some(moved(wide(b, u, params)?, c)),
            None => Some(moved(wide(a, u, params)?, constant(b)?)),
        },
        Expr::Bin(BinOp::Sub, a, b) => match constant(a) {
            Some(c) => Some(moved(scaled(wide(b, u, params)?, Cx::one().neg())?, c)),
            None => Some(moved(wide(a, u, params)?, constant(b)?.neg())),
        },
        _ => None,
    }
}

/// どの複素数でも値の決まる式（四則は割り算を除く・整数乗・指数・正弦・余弦）
fn entire(e: &Expr, v: &str) -> bool {
    let go = |e: &Expr| entire(e, v);
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && !b.uses_var(v),
        Expr::Bin(BinOp::Pow, a, b) => matches!(**a, Expr::Const(Constant::E)) && go(b) || go(a) && matches!(**b, Expr::Num(n) if n >= 0.0 && n.fract() == 0.0),
        Expr::Call(Func::Exp | Func::Sin | Func::Cos, a) => a.iter().all(go),
        _ => false,
    }
}

/// 関係 a = b の、入力 `v` ごとの出力 `u` の個数
fn count(a: &Expr, b: &Expr, u: &str, v: &str, params: &Params) -> Option<Count> {
    let names = [u.to_string(), v.to_string()];
    let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    if let Some(p) = polynomial(&gap, &names, params) {
        return by_polynomial(&p);
    }
    // f(u) = h(v)
    let (f, h) = if !a.uses_var(v) && !b.uses_var(u) { (a, b) } else if !a.uses_var(u) && !b.uses_var(v) { (b, a) } else { return None };
    if !f.uses_var(u) || !h.uses_var(v) || !entire(h, v) {
        return None;
    }
    // h(v) = t となる v の全部（多項式か、指数）
    let hits = |t: &Cx| -> Option<Vec<Cx>> {
        if let Some(q) = polynomial(h, std::slice::from_ref(&names[1]), params) {
            let q = q.sub(&Poly::constant(1, t.clone()));
            return numbers::all_roots(&line(&q));
        }
        match wide(h, v, params)? {
            Wide::Exp { plus, .. } if plus == *t => Some(Vec::new()),
            _ => None,
        }
    };
    if let Some(w) = wide(f, u, params) {
        return Some(match w {
            Wide::Exp { plus, .. } => Count { usual: Size::Endless, special: hits(&plus)?.into_iter().map(|v| (v, Size::Some(0))).collect() },
            Wide::Round => Count { usual: Size::Endless, special: Vec::new() },
        });
    }
    // f は多項式: 判別式が 0 になる t の全部
    let p = polynomial(f, std::slice::from_ref(&names[0]), params)?;
    let both = {
        let mut q = Poly::zero(2);
        p.t.iter().for_each(|(e, c)| q.put(vec![e[0], 0], c.clone()));
        q.put(vec![0, 1], Cx::one().neg());
        q
    };
    let own = by_polynomial(&both)?;
    let mut special = Vec::new();
    for (t, n) in &own.special {
        special.extend(hits(t)?.into_iter().map(|v| (v, *n)));
    }
    Some(Count { usual: own.usual, special })
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 集合 `⦃z∣(z∈ℂ)∧(z²=w)⦄` の、動く文字・残る文字と、w ごとの個数
fn of_set(set: &str, params: &Params) -> Option<(String, String, Count)> {
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(set, &crate::expand::names())).ok()?;
    let SetE::Builder { point: Expr::Var(u), cond } = &s else { return None };
    let (mut home, mut eq) = (false, None);
    for c in conjuncts(cond) {
        match c {
            Formula::In(Expr::Var(v), SetE::Numbers('ℂ')) if v == u => home = true,
            Formula::Chain(c) if c.rels == [Rel::Eq] && eq.is_none() => eq = Some((c.exprs[0].clone(), c.exprs[1].clone())),
            _ => return None,
        }
    }
    let (a, b) = eq.filter(|_| home)?;
    let (v, n) = relation(&a, &b, u, params)?;
    Some((u.clone(), v, n))
}

/// 関係の、`u` でないほうの文字と個数
fn relation(a: &Expr, b: &Expr, u: &str, params: &Params) -> Option<(String, Count)> {
    let [a, b] = [a, b].map(|e| crate::expand::expand(e, params).ok());
    let (a, b) = (a?, b?);
    let mut free = Vec::new();
    a.collect_vars(&mut free);
    b.collect_vars(&mut free);
    free.retain(|v| v != u && !params.contains_key(v));
    let [v] = &free[..] else { return None };
    count(&a, &b, u, v, params).map(|n| (v.clone(), n))
}

/// 数の前の空白
fn gap(n: &Count) -> &'static str {
    if matches!(n.usual, Size::Some(k) if k > 0) { " " } else { "" }
}

/// 別の行の値の行 `z=4` の値の文（文字だけの左辺で、右辺が複素数の値）
fn given(page: &Page, name: &str) -> Option<(String, C)> {
    if page.params.contains_key(name) || !matches!(name, "x" | "y" | "z" | "w" | "u" | "v" | "t" | "s") {
        return None;
    }
    let v = page.value(name)?;
    if v.contains(['=', '<', '>', '∈', '⦃', '[', ',', '@', '⟦', '∧', '∨']) {
        return None;
    }
    let c = page.with(&v, |t| crate::equation::eval_constant_complex(t, page.params).map_err(|e| e.to_string())).ok()?;
    c.is_finite().then(|| (format!("({v})"), c))
}

/// 複素数の集合の条件の中の、別の行が値を決めた文字（$z=4$ の行と $\{w\in\mathbb C\mid w^2=z\}$）を、その値に
pub(super) fn filled(page: &Page, line: &str) -> Option<(String, Told)> {
    let (mut now, mut from) = (line.to_string(), 0);
    let mut told = Told::default();
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let end = a + matching(&now[a..])? + '⦄'.len_utf8();
        let set = now[a..end].to_string();
        from = a + '⦃'.len_utf8();
        let Some((point, cond)) = set['⦃'.len_utf8()..].split_once('∣') else { continue };
        // 1 つの複素数の集合だけ（組の集合の文字は、自分の座標）
        let Some(own) = name_of(point).filter(|_| cond.contains('ℂ')) else { continue };
        let toks = tokenize(cond).ok()?;
        let chars: Vec<char> = cond.chars().collect();
        let (mut out, mut at) = (String::new(), 0);
        for t in &toks {
            let Tok::Var(n) = &t.tok else { continue };
            let long = n.chars().count();
            // 名前が文にそのままある 1 文字の名前だけ
            if *n == own || long != 1 || chars.get(t.pos).map(char::to_string).as_deref() != Some(n) {
                continue;
            }
            let Some((v, c)) = given(page, n) else { continue };
            out.extend(&chars[at..t.pos]);
            out.push_str(&v);
            at = t.pos + 1;
            told.uses([n.clone()]);
            // z = 4 は、図の行としては平面の式なので、値と読んだことを書く
            if matches!(n.as_str(), "x" | "y" | "z") && c.im == 0.0 {
                told.note(format!("{n} は、{n} = {} の行の値にしました", crate::complex_rows::short(c)));
            }
        }
        if at > 0 {
            out.extend(&chars[at..]);
            let text = format!("⦃{point}∣{out}");
            now.replace_range(a..end, &text);
            from = a + text.len();
        }
    }
    (!told.names.is_empty()).then_some((now, told))
}

/// `abs( ⦃…⦄ )` の中身
fn sized(t: &str) -> Option<&str> {
    let r = t.trim().strip_prefix("abs")?.trim();
    (r.starts_with('(') && matching(r) == Some(r.len() - 1)).then(|| r[1..r.len() - 1].trim()).filter(|r| r.starts_with('⦃') && matching(r) == Some(r.len() - '⦄'.len_utf8()))
}

pub(super) fn row(page: &Page, line: &str) -> Option<(String, Told)> {
    let mut told = Told::default();
    let run = |set: &str| page.with(set, |t| Ok(of_set(t, page.params))).ok().flatten();
    let whole = |t: &str| t.starts_with('⦃') && matching(t) == Some(t.len() - '⦄'.len_utf8());
    if line.contains('ℂ') && line.contains('⦃') {
        // 集合だけ・個数だけの行で、w が決まっていない
        if let Some(set) = if whole(line) { Some(line) } else { sized(line) } {
            let (u, v, n) = run(set).filter(|x| !page.taken(&x.1))?;
            let [u, v] = [u, v].map(|n| crate::expand::screen_name(&n));
            told.uses(super::planes::uses(page, line));
            let head = if whole(line) { format!("{v} で決まる {u} の集合。要素は{}", gap(&n)) } else { format!("個数は{}", gap(&n)) };
            return Some((crate::complex_rows::said(format!("{head}{}。{v} の値の行を足すと、その {v} での集合を計算します", n.face(&v)), String::new()), told));
        }
        return every(page, line);
    }
    None
}

/// 宣言した 2 つの文字の関係 `gap` = 0（左 − 右）が、どちらかの向きで関数（いつも 1 つ）なら、向きごとの値の個数の文
pub(crate) fn both_ways(gap_of: &Expr, vars: &[String], params: &Params) -> Option<String> {
    let [z, w] = vars else { return None };
    let zero = Expr::Num(0.0);
    let (a, b) = match gap_of {
        Expr::Bin(BinOp::Sub, a, b) => (&**a, &**b),
        e => (e, &zero),
    };
    let one = |u: &str, v: &str| relation(a, b, u, params).filter(|x| x.0 == v).map(|x| x.1);
    let (from_z, from_w) = (one(w, z)?, one(z, w)?);
    if ![&from_z, &from_w].iter().any(|n| n.usual == Size::Some(1) && n.special.is_empty()) {
        return None;
    }
    let [z, w] = [z, w].map(|n| crate::declare::face(n));
    Some(format!("{z} を入力にすると {w} は{}{}。{w} を入力にすると {z} は{}{}", gap(&from_z), from_z.face(&z), gap(&from_w), from_w.face(&w)))
}

/// `@forall(w∈ℂ) abs(⦃…⦄)=2`（範囲は ℂ・ℝ と、そこから有限個の点を除いたもの）
fn every(page: &Page, line: &str) -> Option<(String, Told)> {
    let (all, rest) = match line.strip_prefix("@forall") {
        Some(r) => (true, r),
        None => (false, line.strip_prefix("@exists")?),
    };
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    // 範囲を書かない ∀w は、∀w ∈ ℝ と同じ
    let (v, home) = rest[1..end].split_once('∈').unwrap_or((&rest[1..end], "ℝ"));
    let v = name_of(v)?;
    // ℝ を動く w では、個数の違う実数の w だけを見る
    let home = home.trim();
    let real = home.starts_with('ℝ') || home.starts_with("[-∞,∞]");
    let less = match home.strip_prefix('ℂ').or_else(|| home.strip_prefix('ℝ')).or_else(|| home.strip_prefix("[-∞,∞]"))?.trim() {
        "" => Vec::new(),
        // ℂ^×・ℝ^× は、0 を除いたもの
        "^(×)" | "^(∗)" | "^(*)" => vec![Cx::zero()],
        r => {
            let r = r.strip_prefix('∖')?.trim();
            page.with(r, |t| Ok(super::planes::finite(t, page.params))).ok()??.into_iter().flatten().collect::<Vec<Cx>>()
        }
    };
    let body = crate::views::set_of_sets::bare(rest[end + 1..].trim());
    // 個数 記号 数
    let packed = body.replace("<=", "≤").replace(">=", "≥");
    let parts = split(&packed, |c| matches!(c, '=' | '≠' | '<' | '>' | '≤' | '≥'));
    let [set, n] = parts[..] else { return None };
    let op = packed[set.as_ptr() as usize - packed.as_ptr() as usize + set.len()..].trim_start().chars().next()?;
    let op = match op { '=' => "=", '≠' => "≠", '<' => "<", '>' => ">", '≤' => "<=", _ => ">=" };
    let n: f64 = n.trim().parse().ok()?;
    let set = sized(set)?;
    let (u, own, count) = page.with(set, |t| Ok(of_set(t, page.params))).ok().flatten()?;
    if own != v {
        return None;
    }
    let shown = crate::expand::screen_name(&v);
    // ふつうの値の例: 除いた値でも、個数の違う値でもない整数
    let plain = (1..200).map(|k| Cx::rational(Rat::from(k))).find(|c| !less.contains(c) && !count.special.iter().any(|x| x.0 == *c))?;
    let cases = std::iter::once((plain, count.usual)).chain(count.special.iter().filter(|x| !less.contains(&x.0) && (!real || x.0.is_real())).cloned());
    let mut hit = None;
    for (at, size) in cases {
        if size.holds(op, n)? != all {
            hit = Some((at, size));
            break;
        }
    }
    let truth = hit.is_none() == all;
    let why = match &hit {
        Some((at, size)) => format!("{}: {shown} = {} のとき、解は{}{}", if all { "反例" } else { "例" }, number(at), if *size == Size::Some(0) || *size == Size::Endless { "" } else { " " }, size.face()),
        None => format!("{shown} の値を、個数の変わる所で分けて全部調べました"),
    };
    let mut told = Told::default();
    told.note(format!("{} の個数は{}{}", crate::expand::screen_name(&u), gap(&count), count.face(&shown)));
    told.uses(super::planes::uses(page, line));
    Some((verdict(truth, &why), told))
}
