//! 符号つき測度の全変動 $\lvert\nu\rvert$・正の部分 $\nu^+$・負の部分 $\nu^-$（文書 36 の RG4）。どれも測度の式で、
//! $\lvert\nu\rvert(E)$・`mu=|nu|` のように、ほかの測度と同じに使える（解析器の命令 `absmeasure`・`posmeasure`・`negmeasure`）。
//!
//! - 点の重みは、**同じ点のものを先に足してから**符号を見る（$\delta_0-\delta_0=0$）
//! - 密度は、制限の集合の重なりごとに足した $g$ の、$g>0$ の所と $g<0$ の所に分ける（ハーン分解 $P=\{g>0\}$）
//! - 点の重みと密度は互いに特異なので、別々に分けてよい
//! - 番号の終わらない点の列は、点が全部違うと分かるとき（番号の 1 次式か、その逆数）だけ。写した測度・分布関数・積は、打ち消し合うかが
//!   分からないので答えない

use super::exprs::{self, add, div, mul, num, sub, var};
use super::mass::{Kind, Measure, Meter, Part, COORDS, LISTED};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 残す部分
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Both,
    Plus,
    Minus,
}

impl Side {
    pub fn of(op: &str) -> Option<Side> {
        Some(match op {
            "absmeasure" => Side::Both,
            "posmeasure" => Side::Plus,
            "negmeasure" => Side::Minus,
            _ => return None,
        })
    }

    fn keeps(self, positive: bool) -> bool {
        match self {
            Side::Both => true,
            Side::Plus => positive,
            Side::Minus => !positive,
        }
    }
}

const ONLY: &str = "この測度の全変動・正の部分・負の部分は、まだ計算できません（点の重みと密度の和だけ）";
/// 制限の集合の重なりを分ける、密度の部分の数の上限（部分の数の 2 乗でなく、2 の冪で増える）
const OVERLAPS: usize = 8;

fn positive(g: &Expr, open: bool, dim: usize) -> SetE {
    let names = &COORDS[..dim];
    let point = if dim == 1 { var("x") } else { Expr::Tuple(names.iter().map(|n| var(n)).collect()) };
    let (exprs, rel) = if open { (vec![g.clone(), num(0.0)], Rel::Gt) } else { (vec![g.clone(), num(0.0)], Rel::Lt) };
    SetE::Builder { point, cond: Box::new(Formula::Chain(Chain { exprs, rels: vec![rel], pos: vec![0; 2] })) }
}

/// 関数の増分の部分を、数直線の全部の上の密度と点の重みに直した測度（文書 41 の CG1）
pub(super) fn lowered(x: &mut Expander, m: &Measure) -> Result<Measure, String> {
    let mut parts = Vec::new();
    for p in &m.parts {
        let Kind::Increment { name, f, weight } = &p.kind else {
            parts.push(p.clone());
            continue;
        };
        let on = p.on.clone().unwrap_or(SetE::Numbers('ℝ'));
        for q in super::increment::parts(&mut Meter { x }, name, f, weight, &on)?.parts {
            let q = if let Some(on) = &p.on { q.within(on) } else { q };
            parts.push(Part { scale: mul(p.scale.clone(), q.scale.clone()), ..q });
        }
    }
    Ok(Measure { parts, assumed: m.assumed.clone() })
}

pub(super) fn split(x: &mut Expander, m: &Measure, side: Side) -> Result<Measure, String> {
    let m = &lowered(x, m)?;
    let mut atoms: Vec<(Vec<Expr>, Expr)> = Vec::new();
    let mut endless: Vec<Part> = Vec::new();
    let mut dense: Vec<Part> = Vec::new();
    let mut fractal: Vec<Part> = Vec::new();
    for p in &m.parts {
        match &p.kind {
            Kind::Density(_) => dense.push(p.clone()),
            Kind::Point(at) => gather(x, &mut atoms, at, p.scale.clone(), p.on.as_ref())?,
            Kind::Points { n, from, to: Some(to), weight, at } if to - from < LISTED * 64 => {
                for k in *from..=*to {
                    let k = num(k as f64);
                    let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &k)).collect();
                    gather(x, &mut atoms, &place, mul(p.scale.clone(), exprs::put(weight, n, &k)), p.on.as_ref())?;
                }
            }
            Kind::Points { .. } | Kind::Count => endless.push(p.clone()),
            // 自己相似な測度は、ほかの部分と互いに特異（同じ測度を足し引きした 2 つは、分けて答えない）
            Kind::Similar { weight: Expr::Num(1.0), .. } if m.parts.iter().filter(|q| matches!(q.kind, Kind::Similar { .. })).count() == 1 => fractal.push(p.clone()),
            _ => return Err(ONLY.into()),
        }
    }
    let mut parts = Vec::new();
    for p in fractal {
        let (value, zero) = sign(x, &p.scale)?;
        if !zero && side.keeps(value) {
            parts.push(Part { scale: exprs::call(Func::Abs, p.scale.clone()), ..p });
        }
    }
    let dim = m.dim();
    for (at, w) in atoms {
        let (value, zero) = sign(x, &w)?;
        if !zero && side.keeps(value) {
            let k = at.len();
            parts.push(Part { scale: if value { w } else { Expr::Neg(Box::new(w)) }, kind: Kind::Point(at), dim: k, on: None });
        }
    }
    match endless.as_slice() {
        [] => {}
        [p] if m.parts.len() == 1 + dense.len() => parts.extend(listed(x, p, side)?),
        _ => return Err(format!("{ONLY}。番号の終わらない点の重みと、ほかの点の重みが、同じ点で打ち消し合うかを決められません")),
    }
    parts.extend(densities(x, dense, dim, side)?);
    Ok(Measure { parts, assumed: m.assumed.clone() })
}

/// 数の式の符号（正か）と、0 か
fn sign(x: &mut Expander, w: &Expr) -> Result<(bool, bool), String> {
    let e = x.scalar(w)?;
    let zero = num(0.0);
    match crate::belongs::order(&e, &zero, x.params) {
        Some(0) => Ok((true, true)),
        Some(s) => Ok((s > 0, false)),
        None => Err("数値では決められません（点の重みの符号）".into()),
    }
}

/// 点の重みを、同じ点のものに足す
fn gather(x: &mut Expander, atoms: &mut Vec<(Vec<Expr>, Expr)>, at: &[Expr], w: Expr, on: Option<&SetE>) -> Result<(), String> {
    if let Some(s) = on {
        if !(Meter { x }).inside(at, s)? {
            return Ok(());
        }
    }
    for (p, old) in atoms.iter_mut().filter(|a| a.0.len() == at.len()) {
        let mut same = true;
        for (a, b) in p.iter().zip(at) {
            let (a, b) = (x.scalar(a)?, x.scalar(b)?);
            same &= match crate::belongs::order(&a, &b, x.params) {
                Some(s) => s == 0,
                None => return Err("数値では決められません（重みのある 2 点が、同じ点か）".into()),
            };
        }
        if same {
            *old = add(old.clone(), w);
            return Ok(());
        }
    }
    atoms.push((at.to_vec(), w));
    Ok(())
}

/// 点の重みの部分を、同じ点のものを足した（点, 重み）の並びに。重みが 0 になった点は除く（文書 41 の CG1）
pub(super) fn gathered(x: &mut Expander, points: &[Part]) -> Result<Vec<(Expr, Expr)>, String> {
    let mut atoms = Vec::new();
    for p in points {
        match &p.kind {
            Kind::Point(at) => gather(x, &mut atoms, at, p.scale.clone(), p.on.as_ref())?,
            Kind::Points { n, from, to: Some(to), weight, at } => {
                for k in *from..=*to {
                    let k = num(k as f64);
                    let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &k)).collect();
                    gather(x, &mut atoms, &place, mul(p.scale.clone(), exprs::put(weight, n, &k)), p.on.as_ref())?;
                }
            }
            _ => return Err(ONLY.into()),
        }
    }
    let mut out = Vec::new();
    for (at, w) in atoms {
        if !sign(x, &w)?.1 {
            out.push((at[0].clone(), w));
        }
    }
    Ok(out)
}

/// 番号の終わらない点の重みと、数える測度
fn listed(x: &mut Expander, p: &Part, side: Side) -> Result<Vec<Part>, String> {
    let (value, zero) = sign(x, &p.scale)?;
    if zero {
        return Ok(Vec::new());
    }
    let scale = exprs::call(Func::Abs, p.scale.clone());
    let Kind::Points { n, from, to, weight, at } = &p.kind else {
        return Ok(if side.keeps(value) { vec![Part { scale, ..p.clone() }] } else { Vec::new() });
    };
    // 番号の 1 次式か、その逆数なら、点は全部違う
    let steady = |e: &Expr| {
        let slope = crate::diff::diff(e, n).ok()?;
        (!slope.uses_var(n)).then(|| exprs::value(&slope, x.params)).flatten().filter(|v| *v != 0.0)
    };
    let apart = at.iter().any(|e| steady(e).is_some() || matches!(e, Expr::Bin(crate::parser::BinOp::Div, a, b) if !a.uses_var(n) && exprs::value(a, x.params).is_some_and(|v| v != 0.0) && steady(b).is_some()));
    if !apart {
        return Err(format!("{ONLY}。番号の列の点がすべて異なるかを決められません"));
    }
    let size = exprs::call(Func::Abs, weight.clone());
    let own = if value { weight.clone() } else { Expr::Neg(Box::new(weight.clone())) };
    let half = |e: Expr| div(e, num(2.0));
    let weight = match side {
        Side::Both => size,
        Side::Plus => half(add(size, own)),
        Side::Minus => half(sub(size, own)),
    };
    Ok(vec![Part { scale, kind: Kind::Points { n: n.clone(), from: *from, to: *to, weight, at: at.clone() }, ..p.clone() }])
}

/// 密度の部分: 制限の集合の重なりごとに足して、符号で分ける
fn densities(x: &mut Expander, dense: Vec<Part>, dim: usize, side: Side) -> Result<Vec<Part>, String> {
    let (free, held): (Vec<Part>, Vec<Part>) = dense.into_iter().partition(|p| p.on.is_none());
    if held.len() > OVERLAPS {
        return Err(ONLY.into());
    }
    let own = |p: &Part| match &p.kind {
        Kind::Density(g) => mul(p.scale.clone(), g.clone()),
        _ => num(0.0),
    };
    let base = free.iter().map(own).reduce(add);
    let mut out = Vec::new();
    for pick in 0..1usize << held.len() {
        let mut g = base.clone();
        let mut on: Option<SetE> = None;
        let mut meet = |s: SetE| {
            on = Some(match on.take() {
                Some(o) => SetE::Inter(Box::new(o), Box::new(s)),
                None => s,
            });
        };
        for (k, p) in held.iter().enumerate() {
            let Some(s) = &p.on else { continue };
            if pick >> k & 1 == 1 {
                g = Some(g.map_or_else(|| own(p), |g| add(g, own(p))));
                meet(s.clone());
            } else {
                meet(SetE::Complement(Box::new(s.clone())));
            }
        }
        let Some(g) = g else { continue };
        let g = x.scalar(&g)?;
        // 何次元でも同じ定数の密度は、座標の数を決めずに
        let used = COORDS.iter().rposition(|n| g.uses_var(n)).map_or(0, |k| k + 1);
        if used == 0 {
            let (value, zero) = sign(x, &g)?;
            if !zero && side.keeps(value) {
                out.push(Part { scale: exprs::call(Func::Abs, g), kind: Kind::Density(num(1.0)), dim, on });
            }
            continue;
        }
        let dim = dim.max(used);
        for up in [true, false] {
            if !side.keeps(up) {
                continue;
            }
            let place = positive(&g, up, dim);
            let on = match &on {
                Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(place)),
                None => place,
            };
            let g = if up { g.clone() } else { Expr::Neg(Box::new(g.clone())) };
            out.push(Part { scale: num(1.0), kind: Kind::Density(g), dim, on: Some(on) });
        }
    }
    Ok(out)
}
