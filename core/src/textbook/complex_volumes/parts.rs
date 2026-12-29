//! 中身を $c\,\prod|z_j|^{p_j}e^{im_j\theta_j}\,g(|z_1|^2,\dots)$ の和に開く。

use super::exprs::{add, call, div, is_num, literal, mul, neg, num, pow, rational, text, value};
use super::Letters;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 項の数の上限（これより多ければ、開かずに実部と虚部の道へ）
const MOST: usize = 200;

/// 1 つの項 $i^{\text{turn}}\cdot k\cdot\prod|z_j|^{p_j}e^{im_j\theta_j}\cdot g$
#[derive(Clone, Debug)]
pub(super) struct Part {
    turn: u8,
    /// 文字の入っていない因子
    k: Option<Expr>,
    pub p: Vec<i32>,
    pub m: Vec<i32>,
    /// $s_j=|z_j|^2$ だけの因子
    g: Option<Expr>,
    /// `g` が $e^{\sum c_js_j}$×（有界で連続な関数）と分かるときの $c_j$（分からなければ None）
    rate: Option<Vec<f64>>,
    /// 文字が 1 つのとき、`g` の遠くでの大きさ $|z|^{\text{fall}}$（`rate` の「有界な関数」の減り方）
    fall: f64,
}

fn both(a: &Option<Expr>, b: &Option<Expr>) -> Option<Expr> {
    match (a, b) {
        (Some(a), Some(b)) => Some(mul(a.clone(), b.clone())),
        (a, b) => a.clone().or(b.clone()),
    }
}

impl Part {
    fn one(n: usize) -> Part {
        Part { turn: 0, k: None, p: vec![0; n], m: vec![0; n], g: None, rate: Some(vec![0.0; n]), fall: 0.0 }
    }

    fn times(&self, o: &Part) -> Part {
        let sum = |a: &[i32], b: &[i32]| a.iter().zip(b).map(|(a, b)| a + b).collect();
        let rate = self.rate.as_ref().zip(o.rate.as_ref()).map(|(a, b)| a.iter().zip(b).map(|(a, b)| a + b).collect());
        Part { turn: (self.turn + o.turn) % 4, k: both(&self.k, &o.k), p: sum(&self.p, &o.p), m: sum(&self.m, &o.m), g: both(&self.g, &o.g), rate, fall: self.fall + o.fall }
    }

    fn conj(&self) -> Part {
        let k = self.k.clone().map(|k| if has_i(&k) { call(Func::Conj, k) } else { k });
        let g = self.g.clone().map(|g| if has_i(&g) { call(Func::Conj, g) } else { g });
        Part { turn: (4 - self.turn) % 4, k, m: self.m.iter().map(|m| -m).collect(), g, ..self.clone() }
    }

    fn inverse(&self) -> Part {
        let flip = |v: &[i32]| v.iter().map(|a| -a).collect();
        // 1/g は、有界とは限らない
        let rate = if self.g.is_none() { self.rate.clone() } else { None };
        Part { turn: (4 - self.turn) % 4, k: self.k.clone().map(|k| div(num(1.0), k)), p: flip(&self.p), m: flip(&self.m), g: self.g.clone().map(|g| div(num(1.0), g)), rate, fall: 0.0 }
    }

    /// 大きさの 2 乗 $|z_j|^2$（文字 1 つの項から）
    pub fn size(self) -> Part {
        self.times(&self.conj())
    }

    /// 係数に入っている文字
    pub fn letters(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.k.iter().chain(&self.g).for_each(|e| e.collect_vars(&mut out));
        out
    }

    pub fn turns(&self) -> bool {
        self.m.iter().any(|m| *m != 0)
    }

    /// この項だけで、範囲の上で絶対収束すると言えるか。`near`・`far` は、文字 j が 0 の近く・限りなく遠くまで動くか
    pub fn settles(&self, near: &[bool], far: &[bool]) -> bool {
        let Some(rate) = &self.rate else { return false };
        (0..self.p.len()).all(|j| (self.p[j] > -2 || !near[j]) && (!far[j] || rate[j] < 0.0 || self.p.len() == 1 && rate[j] == 0.0 && f64::from(self.p[j]) + self.fall < -2.0))
    }

    /// この項だけで、絶対収束しないと言えるか（文字が 1 つのとき。`near` は、範囲に 0 のまわりが入るか）
    pub fn diverges(&self, near: bool, far: bool) -> bool {
        let known = self.p.len() == 1 && self.rate.as_ref().is_some_and(|r| r[0] == 0.0) && (self.g.is_none() || self.fall != 0.0);
        known && (near && self.p[0] <= -2 || far && f64::from(self.p[0]) + self.fall >= -2.0)
    }

    /// $m=0$ の項の、$s_j$ の式。`i` の奇数乗が残れば 2 つ目が真
    fn radial(&self, s: &[String]) -> (Expr, bool) {
        let mut out = self.k.clone();
        for (p, s) in self.p.iter().zip(s).filter(|x| *x.0 != 0) {
            let v = Expr::Var(s.clone());
            let e = match p {
                2 => v,
                p if p % 2 == 0 => pow(v, num(f64::from(p / 2))),
                p => pow(v, div(num(f64::from(*p)), num(2.0))),
            };
            out = both(&out, &Some(e));
        }
        let out = both(&out, &self.g).unwrap_or_else(|| num(1.0));
        (if self.turn >= 2 { neg(out) } else { out }, self.turn % 2 == 1)
    }

    /// 文字の入っていない項か
    pub fn constant(&self) -> bool {
        !self.turns() && self.g.is_none() && self.p.iter().all(|p| *p == 0)
    }

    /// 1 つの文字だけの $k|z_j|^p$ なら、番号・p・k
    pub fn single(&self) -> Option<(usize, i32, Expr)> {
        let j = self.p.iter().position(|p| *p != 0)?;
        (!self.turns() && self.g.is_none() && self.turn % 2 == 0 && self.p.iter().filter(|p| **p != 0).count() == 1).then(|| {
            let k = self.k.clone().unwrap_or_else(|| num(1.0));
            (j, self.p[j], if self.turn == 2 { neg(k) } else { k })
        })
    }
}

fn has_i(e: &Expr) -> bool {
    match e {
        Expr::Const(Constant::I) => true,
        Expr::Neg(a) => has_i(a),
        Expr::Bin(_, a, b) => has_i(a) || has_i(b),
        Expr::Call(_, v) | Expr::Apply { args: v, .. } => v.iter().any(has_i),
        _ => false,
    }
}

/// 全部の項が $m=0$ なら、$s_j$ の式（虚数の項があれば `i` を掛けて書く）
pub(super) fn radial(parts: &[Part], s: &[String]) -> Option<Expr> {
    if parts.iter().any(Part::turns) {
        return None;
    }
    let mut out: Option<Expr> = None;
    for p in parts {
        let (e, i) = p.radial(s);
        let e = if i { mul(Expr::Const(Constant::I), e) } else { e };
        out = Some(match out {
            None => e,
            Some(o) => add(o, e),
        });
    }
    Some(out.unwrap_or_else(|| num(0.0)))
}

/// 指数 $E$ の、$|z_j|^2$ の係数（定数と $|z_j|^2$ の数の倍だけの和のとき）
fn slopes(parts: &[Part], at: &Letters) -> Option<Vec<f64>> {
    let mut out = vec![0.0; at.names.len()];
    for p in parts {
        if p.constant() {
            continue;
        }
        let (j, 2, k) = p.single()? else { return None };
        out[j] += value(&k, at.params)?;
    }
    Some(out)
}

/// $s_j$ の関数 `g` の項
fn opaque(g: Expr, rate: Option<Vec<f64>>, n: usize) -> Vec<Part> {
    vec![Part { g: Some(g), rate, ..Part::one(n) }]
}

/// 0 にならない、$c+\sum k|z|^p$（$c,k>0$）の遠くでの次数（文字が 1 つのとき）
fn growth(parts: &[Part], at: &Letters) -> Option<f64> {
    let positive = |k: Expr| value(&k, at.params).is_some_and(|v| v > 0.0);
    let steady = |p: &Part| p.constant() && p.turn == 0 && positive(p.k.clone().unwrap_or_else(|| num(1.0)));
    let known = at.names.len() == 1 && parts.iter().any(steady) && parts.iter().all(|p| steady(p) || p.single().is_some_and(|(_, p, k)| p > 0 && positive(k)));
    known.then(|| parts.iter().map(|p| p.p[0]).max().unwrap_or(0).into())
}

/// 底 `base` の `up` 乗（$1/(1+|z|^2)^q$ なら、有界で、遠くでの減り方も分かる）
fn raised(base: &[Part], up: Expr, at: &Letters) -> Option<Vec<Part>> {
    let n = at.names.len();
    let fall = value(&up, at.params).filter(|v| *v < 0.0).zip(growth(base, at)).map(|(v, d)| v * d);
    let mut out = opaque(pow(radial(base, &at.s)?, up), fall.map(|_| vec![0.0; n]), n);
    out[0].fall = fall.unwrap_or(0.0);
    Some(out)
}

fn product(a: &[Part], b: &[Part]) -> Option<Vec<Part>> {
    (a.len() * b.len() <= MOST).then(|| gathered(a.iter().flat_map(|x| b.iter().map(|y| x.times(y))).collect()))
}

/// 同じ形の項をまとめる（打ち消し合う項が残ると、$|z+1-1|$ が $|z|$ と分からない）
fn gathered(parts: Vec<Part>) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for mut p in parts {
        // i^2 = −1 は係数へ
        if p.turn >= 2 {
            p.turn -= 2;
            p.k = Some(neg(p.k.take().unwrap_or_else(|| num(1.0))));
        }
        let of = |p: &Part| p.k.as_ref().map_or_else(|| rational(&num(1.0)), rational);
        let same = |o: &Part| {
            let g = |x: &Option<Expr>| x.as_ref().map(text);
            // 数の係数か、符号だけが逆の係数
            let k = of(o).is_some() && of(&p).is_some() || o.k.clone().map(neg).as_ref().map(text) == p.k.as_ref().map(text);
            o.turn == p.turn && o.p == p.p && o.m == p.m && g(&o.g) == g(&p.g) && k
        };
        let Some(at) = out.iter().position(same) else {
            out.push(p);
            continue;
        };
        match of(&out[at]).zip(of(&p)).map(|(a, b)| a + b) {
            Some(v) if v != Rat::ZERO => match literal(&v) {
                Some(k) => out[at].k = Some(k),
                None => out.push(p),
            },
            _ => {
                out.remove(at);
            }
        }
    }
    out
}

fn scaled(parts: Vec<Part>, k: Expr) -> Vec<Part> {
    let n = parts.first().map_or(0, |p| p.p.len());
    let k = Part { k: Some(k), ..Part::one(n) };
    parts.iter().map(|p| p.times(&k)).collect()
}

fn turned(parts: Vec<Part>, turn: u8) -> Vec<Part> {
    parts.into_iter().map(|p| Part { turn: (p.turn + turn) % 4, ..p }).collect()
}

fn conj(parts: &[Part]) -> Vec<Part> {
    parts.iter().map(Part::conj).collect()
}

/// $|E|^2$
fn square(parts: &[Part]) -> Option<Vec<Part>> {
    product(parts, &conj(parts))
}

/// 式 `e` を項の和に（開けなければ None）
pub(super) fn parts(e: &Expr, at: &Letters) -> Option<Vec<Part>> {
    let n = at.names.len();
    if !at.touches(e) {
        return Some(match e {
            Expr::Const(Constant::I) => turned(vec![Part::one(n)], 1),
            Expr::Num(v) if *v == 1.0 => vec![Part::one(n)],
            Expr::Num(v) if *v == 0.0 => Vec::new(),
            Expr::Neg(a) => turned(parts(a, at)?, 2),
            Expr::Bin(BinOp::Mul, a, b) => product(&parts(a, at)?, &parts(b, at)?)?,
            Expr::Bin(BinOp::Add, a, b) if has_i(e) => [parts(a, at)?, parts(b, at)?].concat(),
            Expr::Bin(BinOp::Sub, a, b) if has_i(e) => [parts(a, at)?, turned(parts(b, at)?, 2)].concat(),
            _ => vec![Part { k: Some(e.clone()), ..Part::one(n) }],
        });
    }
    match e {
        Expr::Var(v) => {
            let j = at.index(v);
            if let Some(j) = j {
                let mut one = Part::one(n);
                (one.p[j], one.m[j]) = (1, 1);
                return Some(vec![one]);
            }
            // z = x + iy の x・y
            let z = parts(&Expr::Var(at.names[0].clone()), at)?;
            let half = |p: Vec<Part>| scaled(p, div(num(1.0), num(2.0)));
            match v.as_str() {
                "x" if at.plane() => Some(half([z.clone(), conj(&z)].concat())),
                "y" if at.plane() => Some(turned(half([z.clone(), turned(conj(&z), 2)].concat()), 3)),
                _ => None,
            }
        }
        Expr::Neg(a) => Some(turned(parts(a, at)?, 2)),
        Expr::Bin(BinOp::Add, a, b) => Some(gathered([parts(a, at)?, parts(b, at)?].concat())),
        Expr::Bin(BinOp::Sub, a, b) => Some(gathered([parts(a, at)?, turned(parts(b, at)?, 2)].concat())),
        Expr::Bin(BinOp::Mul, a, b) => product(&parts(a, at)?, &parts(b, at)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (parts(a, at)?, parts(b, at)?);
            match b.as_slice() {
                [one] => product(&a, &[one.inverse()]),
                _ => product(&a, &raised(&b, num(-1.0), at)?),
            }
        }
        Expr::Bin(BinOp::Pow, a, b) => power(a, b, at),
        Expr::Call(f, v) => match (f, v.as_slice()) {
            (Func::Conj, [a]) => Some(conj(&parts(a, at)?)),
            (Func::Exp, [a]) => power(&Expr::Const(Constant::E), a, at),
            (Func::Abs, [a]) => {
                if at.whole(a) {
                    return Some(opaque(call(Func::Sqrt, at.total()), None, n));
                }
                let a = parts(a, at)?;
                match a.as_slice() {
                    [one] => {
                        let size = |x: &Option<Expr>| x.clone().map(|x| if matches!(x, Expr::Num(v) if v >= 0.0) { x } else { call(Func::Abs, x) });
                        // e の実数のべきは、いつも正
                        let g = if one.rate.is_some() && one.g.as_ref().is_some_and(|g| !has_i(g) && matches!(g, Expr::Bin(BinOp::Pow, b, _) if matches!(**b, Expr::Const(Constant::E)))) { one.g.clone() } else { size(&one.g) };
                        Some(vec![Part { turn: 0, k: size(&one.k), m: vec![0; n], g, ..one.clone() }])
                    }
                    many => Some(opaque(call(Func::Sqrt, radial(&square(many)?, &at.s)?), None, n)),
                }
            }
            (Func::Re | Func::Im, [a]) => {
                let a = parts(a, at)?;
                let bar = conj(&a);
                let half = |p: Vec<Part>| scaled(p, div(num(1.0), num(2.0)));
                Some(if *f == Func::Re { half([a, bar].concat()) } else { turned(half([a, turned(bar, 2)].concat()), 3) })
            }
            (f, v) => {
                let inner = v.iter().map(|a| radial(&parts(a, at)?, &at.s)).collect::<Option<Vec<Expr>>>()?;
                let calm = matches!(f, Func::Sin | Func::Cos) && !inner.iter().any(has_i);
                Some(opaque(Expr::Call(*f, inner), calm.then(|| vec![0.0; n]), n))
            }
        },
        _ => None,
    }
}

fn power(a: &Expr, b: &Expr, at: &Letters) -> Option<Vec<Part>> {
    let n = at.names.len();
    if !at.touches(b) {
        let v = value(b, at.params);
        // |E|^2 は、開いてから
        if let (Expr::Call(Func::Abs, inner), Some(v)) = (a, v) {
            if v >= 2.0 && v % 2.0 == 0.0 && v <= 12.0 && is_num(b) {
                let one = if at.whole(&inner[0]) { at.squares() } else { square(&parts(&inner[0], at)?)? };
                return (1..(v / 2.0) as usize).try_fold(one.clone(), |out, _| product(&out, &one));
            }
        }
        let base = parts(a, at)?;
        if let Some(v) = v.filter(|v| v.fract() == 0.0 && v.abs() <= 16.0 && is_num(b)) {
            if v >= 0.0 {
                return (0..v as usize).try_fold(vec![Part::one(n)], |out, _| product(&out, &base));
            }
            if let [one] = base.as_slice() {
                let one = one.inverse();
                return (0..-v as usize).try_fold(vec![Part::one(n)], |out, _| product(&out, std::slice::from_ref(&one)));
            }
        }
        return raised(&base, b.clone(), at);
    }
    let up = parts(b, at)?;
    let base = radial(&parts(a, at)?, &at.s)?;
    let slope = matches!(base, Expr::Const(Constant::E)).then(|| slopes(&up, at)).flatten();
    Some(opaque(pow(base, radial(&up, &at.s)?), slope, n))
}
