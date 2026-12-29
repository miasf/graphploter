//! 円の積の上の周回積分 $\oint_{|z|=1}\oint_{|w|=2}\frac{dw\,dz}{z(w-z)}$ を、内側から順に留数で消す。
//!
//! 内側の極は $w=A+Bz$ のように外側の文字と一緒に動く。$|z-c|=r$ の上で、円の中にあるか外にあるかがいつも同じときだけ答える。
//! いちばん外側の 1 重は、ふつうの周回積分として残す。

use num_complex::Complex64;

use super::exprs::{add, div, mul, neg, num, pow, text};
use super::{inlined, matching, name};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel};
use crate::textbook::Sheet;

const HEAD: &str = "@intset((";

/// 円 $|z-c|=r$
struct Circle {
    letter: String,
    centre: Complex64,
    radius: f64,
}

/// 文の中の、円の上の 1 重の積分: 始まり・中身の始まり・終わり・円・向きが逆か
struct Loop {
    body: usize,
    end: usize,
    circle: Circle,
    back: bool,
}

/// 1 次式 $\sum k_jz_j+c$
struct Affine {
    k: Vec<Complex64>,
    c: Complex64,
}

fn affine(e: &Expr, letters: &[&str], params: &Params) -> Option<Affine> {
    let go = |e: &Expr| affine(e, letters, params);
    let flat = |c: Complex64| Affine { k: vec![Complex64::ZERO; letters.len()], c };
    let join = |a: Affine, b: Affine, s: f64| Affine { k: a.k.iter().zip(&b.k).map(|(a, b)| a + b * s).collect(), c: a.c + b.c * s };
    let times = |a: Affine, c: Complex64| Affine { k: a.k.iter().map(|k| k * c).collect(), c: a.c * c };
    let constant = |a: &Affine| a.k.iter().all(|k| *k == Complex64::ZERO);
    Some(match e {
        Expr::Num(v) => flat((*v).into()),
        Expr::Const(Constant::I) => flat(Complex64::I),
        Expr::Const(Constant::Pi) => flat(std::f64::consts::PI.into()),
        Expr::Const(Constant::E) => flat(std::f64::consts::E.into()),
        Expr::Var(v) => match letters.iter().position(|l| l == v) {
            Some(j) => {
                let mut out = flat(Complex64::ZERO);
                out.k[j] = Complex64::ONE;
                out
            }
            None => flat(*params.get(v)?),
        },
        Expr::Neg(a) => times(go(a)?, (-1.0).into()),
        Expr::Bin(BinOp::Add, a, b) => join(go(a)?, go(b)?, 1.0),
        Expr::Bin(BinOp::Sub, a, b) => join(go(a)?, go(b)?, -1.0),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if constant(&a) { times(b, a.c) } else if constant(&b) { times(a, b.c) } else { return None }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = go(b).filter(|b| constant(b) && b.c != Complex64::ZERO)?;
            times(go(a)?, b.c.inv())
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if !constant(&a) || !constant(&b) {
                return None;
            }
            flat(a.c.powc(b.c))
        }
        Expr::Call(Func::Sqrt, v) => flat(go(v.first()?).filter(&constant)?.c.sqrt()),
        _ => return None,
    })
}

fn has(e: &Expr, v: &str) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|x| x == v)
}

/// `w` について整関数と分かる形か
fn entire(e: &Expr, w: &str) -> bool {
    if !has(e, w) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => entire(a, w),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => entire(a, w) && entire(b, w),
        Expr::Bin(BinOp::Div, a, b) => entire(a, w) && !has(b, w),
        Expr::Bin(BinOp::Pow, a, b) => match &**b {
            Expr::Num(v) if *v >= 0.0 && v.fract() == 0.0 => entire(a, w),
            _ => !has(a, w) && matches!(**a, Expr::Const(Constant::E)) && entire(b, w),
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos, v) => v.iter().all(|a| entire(a, w)),
        _ => false,
    }
}

/// 積に分ける: 分子の因子と、分母の因子（重なりの数つき）
fn factors(e: &Expr, up: bool, top: &mut Vec<Expr>, low: &mut Vec<(Expr, usize)>) {
    let small = |b: &Expr| match b {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() <= 12.0 => Some(*v as i32),
        Expr::Neg(b) => match &**b { Expr::Num(v) if v.fract() == 0.0 && v.abs() <= 12.0 => Some(-(*v as i32)), _ => None },
        _ => None,
    };
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, up, top, low);
            factors(b, up, top, low);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, up, top, low);
            factors(b, !up, top, low);
        }
        Expr::Neg(a) => {
            top.push(num(-1.0));
            factors(a, up, top, low);
        }
        Expr::Bin(BinOp::Pow, a, b) if small(b).is_some_and(|n| n != 0) => {
            let n = small(b).unwrap_or(1);
            for _ in 0..n.abs() {
                factors(a, up == (n > 0), top, low);
            }
        }
        e if up => top.push(e.clone()),
        e => low.push((e.clone(), 1)),
    }
}

/// $\oint_{\text{円}}e\,dw$ の値（$2\pi i$ を除いた留数の和）。答えられない形なら None、経路の上に極が乗るなら Err
fn residues(e: &Expr, c: &Circle, outer: &[&Circle], params: &Params) -> Result<Option<Expr>, String> {
    let w = c.letter.as_str();
    if entire(e, w) {
        return Ok(Some(num(0.0)));
    }
    match e {
        Expr::Neg(a) => return Ok(residues(a, c, outer, params)?.map(neg)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (Some(a), Some(b)) = (residues(a, c, outer, params)?, residues(b, c, outer, params)?) else { return Ok(None) };
            return Ok(Some(add(a, if *op == BinOp::Sub { neg(b) } else { b })));
        }
        _ => {}
    }
    let (mut top, mut low) = (Vec::new(), Vec::new());
    factors(e, true, &mut top, &mut low);
    if !top.iter().all(|t| entire(t, w)) {
        return Ok(None);
    }
    // 分母の因子ごとの根 w = A + Σ B_j z_j
    let letters: Vec<&str> = std::iter::once(w).chain(outer.iter().map(|c| c.letter.as_str())).collect();
    let at = |f: &Expr, v: Expr| f.substitute(&|n| (n == w).then(|| v.clone()));
    struct Root { at: Expr, slope: Expr, map: Vec<Complex64>, times: usize }
    let mut roots: Vec<Root> = Vec::new();
    let mut rest = Vec::new();
    for (f, times) in low {
        if !has(&f, w) {
            rest.push(f);
            continue;
        }
        let Some(a) = affine(&f, &letters, params).filter(|a| a.k[0].norm() > 1e-12) else { return Ok(None) };
        let zero = at(&f, num(0.0));
        let slope = add(at(&f, num(1.0)), neg(zero.clone()));
        let map: Vec<Complex64> = a.k[1..].iter().chain([&a.c]).map(|k| -k / a.k[0]).collect();
        let same = |r: &Root| r.map.iter().zip(&map).all(|(a, b)| (a - b).norm() < 1e-12);
        match roots.iter_mut().find(|r| same(r)) {
            Some(r) => {
                r.times += times;
                r.slope = mul(r.slope.clone(), slope);
            }
            None => roots.push(Root { at: neg(div(zero, slope.clone())), slope, map, times }),
        }
    }
    let mut inside = Vec::new();
    for (j, r) in roots.iter().enumerate() {
        // w0 − c = K + Σ B_j(z_j − c_j) の大きさの範囲
        let turns: Vec<f64> = r.map.iter().zip(outer).map(|(b, o)| b.norm() * o.radius).collect();
        let k = (r.map.iter().zip(outer).map(|(b, o)| b * o.centre).sum::<Complex64>() + r.map[outer.len()] - c.centre).norm();
        let most = turns.iter().sum::<f64>() + k;
        let least = turns.iter().chain([&k]).map(|t| 2.0 * t - most).fold(0.0, f64::max);
        if most < c.radius - 1e-9 {
            inside.push(j);
        } else if least <= c.radius + 1e-9 {
            let shown = crate::expand::screen_name(w);
            return Err(if (most - c.radius).abs() < 1e-9 && (least - c.radius).abs() < 1e-9 {
                format!("{shown} の積分の経路の上に特異点があるので、値が決まりません")
            } else {
                format!("{shown} の極が、ほかの文字の動きにつれて経路を横切るので、順に積分した値を式にできません")
            });
        }
    }
    let mut out = num(0.0);
    for j in inside {
        let r = &roots[j];
        // 残りの因子
        let below = roots.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, o)| mul(o.slope.clone(), pow(add(Expr::Var(w.into()), neg(o.at.clone())), num(o.times as f64)))).chain(rest.iter().cloned()).fold(r.slope.clone(), mul);
        let above = top.iter().cloned().reduce(mul).unwrap_or_else(|| num(1.0));
        let g = div(above, below);
        let g = if r.times > 1 {
            let Ok(g) = crate::diff::diff_n(&g, w, r.times - 1) else { return Ok(None) };
            div(g, num((1..r.times).product::<usize>() as f64))
        } else {
            g
        };
        out = add(out, at(&g, r.at.clone()));
    }
    Ok(Some(out))
}

/// 位置 `from` の `@intset((z),abs(z-c)=r; {d_z})(…)`
fn circle(text: &str, from: usize, params: &Params) -> Option<Loop> {
    let end = matching(text, from + HEAD.len() - 2)?;
    let head = &text[from + HEAD.len() - 1..end];
    let point = matching(head, 0)?;
    let letter = name(&head[1..point])?;
    let (cond, marks) = head[point + 1..].trim_start().strip_prefix(',')?.split_once(';')?;
    let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
    let mark = format!("{{d_{letter}}}");
    if marks.first() != Some(&mark.as_str()) || marks.iter().skip(1).any(|m| *m != "{rev}") || !text[end + 1..].starts_with('(') {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(cond, &[]).ok()? else { return None };
    let ([Expr::Call(Func::Abs, v), r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let inner = affine(v.first()?, &[&letter], params).filter(|a| (a.k[0] - Complex64::ONE).norm() < 1e-12)?;
    let radius = affine(r, &[], params)?.c;
    (radius.im == 0.0 && radius.re > 0.0).then_some(())?;
    Some(Loop { body: end + 2, end: matching(text, end + 1)?, circle: Circle { letter, centre: -inner.c, radius: radius.re }, back: marks.len() > 1 })
}

/// 円の積分の入れ子を、いちばん外側の 1 重まで消した文（入れ子が無い・答えられない形なら None）
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    if line.matches(HEAD).count() < 2 || !line.contains("abs(") {
        return Ok(None);
    }
    let mut text_ = line.to_string();
    let mut done = Vec::new();
    let mut search = 0;
    while let Some(at) = text_[search..].find(HEAD).map(|k| k + search) {
        let mut nest = Vec::new();
        let mut next = at;
        while let Some(l) = circle(&text_, next, sheet.params) {
            let inner = l.body + text_[l.body..].len() - text_[l.body..].trim_start().len();
            let (deep, close) = (text_[inner..].starts_with(HEAD), l.end);
            nest.push(l);
            // 中身が、次の積分だけ
            if !deep || circle(&text_, inner, sheet.params).is_none_or(|m| !text_[m.end + 1..close].trim().is_empty()) {
                break;
            }
            next = inner;
        }
        search = at + HEAD.len();
        if nest.len() < 2 || (0..nest.len()).any(|i| (0..i).any(|j| nest[i].circle.letter == nest[j].circle.letter)) {
            continue;
        }
        let last = &nest[nest.len() - 1];
        let known: Vec<String> = sheet.functions().keys().cloned().collect();
        let Ok(body) = crate::parser::parse_with(&text_[last.body..last.end], &known) else { continue };
        let mut e = inlined(&body, sheet, 0);
        let mut gone = Vec::new();
        for j in (1..nest.len()).rev() {
            let outer: Vec<&Circle> = nest[..j].iter().map(|l| &l.circle).collect();
            let Some(r) = residues(&e, &nest[j].circle, &outer, sheet.params)? else { break };
            let r = if nest[j].back { neg(r) } else { r };
            e = mul(mul(mul(num(2.0), Expr::Const(Constant::Pi)), Expr::Const(Constant::I)), r);
            gone.push(crate::expand::screen_name(&nest[j].circle.letter));
        }
        if gone.len() + 1 != nest.len() {
            continue;
        }
        let Some(inside) = text(&e) else { continue };
        let new = format!("{}{inside}{}", &text_[..nest[0].body], &text_[nest[0].end..]);
        search = nest[0].body + inside.len();
        text_ = new;
        done.extend(gone);
    }
    if done.is_empty() {
        return Ok(None);
    }
    notes.push(format!("内側から順に、{} の円の中の留数を取りました", done.join("・")));
    Ok(Some(text_))
}
