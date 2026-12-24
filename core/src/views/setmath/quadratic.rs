//! 2 次式の最小・最大（最小二乗法 $\min_{v\in\mathbb R^n}\lVert Av-b\rVert$ など。文書 33 の TI10）。
//!
//! 式を係数の表 $v^{\mathsf T}Hv+g\cdot v+c$ に直し、平方完成（対称な掃き出し）で解く。係数が有理数なら、点も値も丸めの無い分数になる。
//! ノルム $\lVert u\rVert=\sqrt{u\cdot u}$ は、中の 2 次式と同じ点で最小になる。

use std::cmp::Ordering;

use super::convex::Num;
use super::number;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 動かす文字の数の上限（掃き出しの大きさ）
const LETTERS: usize = 12;

/// 2 次以下の式
#[derive(Clone)]
struct Quadratic {
    c: Num,
    /// 1 次の係数
    g: Vec<Num>,
    /// 2 次の係数（対称。$v_iv_j$ の係数を半分ずつ）
    h: Vec<Vec<Num>>,
}

/// 1 次の項の無い 2 次式の、対称な係数の表（行の順）と定数。その形でなければ None
pub(crate) fn form(e: &Expr, names: &[String]) -> Option<(Vec<Num>, Num)> {
    let q = Quadratic::read(e, names)?;
    q.g.iter().all(Num::is_zero).then(|| (q.h.concat(), q.c))
}

/// 最小（最大）を取る所
pub(crate) enum Least {
    /// 値と、取る点。`free` は、いくら動かしてもよい向きの残る文字の番号（空なら、点はただ 1 つ）
    At { value: Num, point: Vec<Num>, free: Vec<usize>, flat: Vec<Expr> },
    /// いくらでも小さく（大きく）なる
    Endless,
}

impl Quadratic {
    fn constant(c: Num, n: usize) -> Quadratic {
        Quadratic { c, g: vec![Num::whole(0); n], h: vec![vec![Num::whole(0); n]; n] }
    }

    fn degree(&self) -> usize {
        let some = |v: &[Num]| v.iter().any(|x| !x.is_zero());
        if self.h.iter().any(|r| some(r)) { 2 } else { usize::from(some(&self.g)) }
    }

    fn each(&self, o: &Quadratic, f: impl Fn(&Num, &Num) -> Num) -> Quadratic {
        let row = |a: &[Num], b: &[Num]| a.iter().zip(b).map(|(a, b)| f(a, b)).collect::<Vec<_>>();
        Quadratic { c: f(&self.c, &o.c), g: row(&self.g, &o.g), h: self.h.iter().zip(&o.h).map(|(a, b)| row(a, b)).collect() }
    }

    fn times(&self, k: &Num) -> Quadratic {
        self.each(self, |a, _| a.mul(k))
    }

    fn mul(&self, o: &Quadratic) -> Option<Quadratic> {
        match (self.degree(), o.degree()) {
            (0, _) => Some(o.times(&self.c)),
            (_, 0) => Some(self.times(&o.c)),
            (1, 1) => {
                let half = Num::whole(1).div(&Num::whole(2));
                let mut out = Quadratic::constant(self.c.mul(&o.c), self.g.len());
                for i in 0..self.g.len() {
                    out.g[i] = self.g[i].mul(&o.c).add(&self.c.mul(&o.g[i]));
                    for j in 0..self.g.len() {
                        out.h[i][j] = self.g[i].mul(&o.g[j]).add(&self.g[j].mul(&o.g[i])).mul(&half);
                    }
                }
                Some(out)
            }
            _ => None,
        }
    }

    /// 式（定義を開いたもの）から。2 次以下の多項式でなければ None
    fn read(e: &Expr, names: &[String]) -> Option<Quadratic> {
        let n = names.len();
        if !names.iter().any(|v| e.uses_var(v)) {
            return Some(Quadratic::constant(number(e)?, n));
        }
        let read = |e: &Expr| Quadratic::read(e, names);
        match e {
            Expr::Var(v) => {
                let mut out = Quadratic::constant(Num::whole(0), n);
                out.g[names.iter().position(|m| m == v)?] = Num::whole(1);
                Some(out)
            }
            Expr::Neg(a) => Some(read(a)?.times(&Num::whole(-1))),
            Expr::Bin(BinOp::Add, a, b) => Some(read(a)?.each(&read(b)?, Num::add)),
            Expr::Bin(BinOp::Sub, a, b) => Some(read(a)?.each(&read(b)?, Num::sub)),
            Expr::Bin(BinOp::Mul, a, b) => read(a)?.mul(&read(b)?),
            Expr::Bin(BinOp::Div, a, b) if !names.iter().any(|v| b.uses_var(v)) => {
                let k = number(b)?;
                (!k.is_zero()).then(|| ())?;
                Some(read(a)?.times(&Num::whole(1).div(&k)))
            }
            Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
                // ‖u‖² = u·u
                (Expr::Call(Func::Sqrt, v), Expr::Num(2.0)) => square_root_inside(read(&v[0])?),
                (Expr::Call(Func::Abs, v), Expr::Num(2.0)) => {
                    let a = read(&v[0])?;
                    a.mul(&a)
                }
                (a, Expr::Num(2.0)) => {
                    let a = read(a)?;
                    a.mul(&a)
                }
                (a, Expr::Num(1.0)) => read(a),
                _ => None,
            },
            _ => None,
        }
    }

    fn value(&self, at: &[Num]) -> Num {
        let mut out = self.c.clone();
        for (i, x) in at.iter().enumerate() {
            out = out.add(&self.g[i].mul(x));
            for (j, y) in at.iter().enumerate() {
                out = out.add(&self.h[i][j].mul(x).mul(y));
            }
        }
        out
    }

    /// 最小
    fn least(&self, names: &[String]) -> Least {
        let n = self.g.len();
        let (two, mut a) = (Num::whole(2), self.h.clone());
        // 勾配 2Hv + g = 0 を、対称に掃き出す
        let mut r: Vec<Num> = self.g.iter().map(|g| g.neg().div(&two)).collect();
        let scale = self.h.iter().flatten().fold(0.0f64, |m, x| m.max(x.v.abs()));
        let sized = r.iter().fold(0.0f64, |m, x| m.max(x.v.abs()));
        let mut free = Vec::new();
        for i in 0..n {
            match a[i][i].sign_at(scale) {
                Ordering::Less => return Least::Endless,
                Ordering::Equal => {
                    if (i + 1..n).any(|j| a[i][j].sign_at(scale) != Ordering::Equal) || r[i].sign_at(sized) != Ordering::Equal {
                        return Least::Endless;
                    }
                    free.push(i);
                }
                Ordering::Greater => {
                    for j in i + 1..n {
                        let k = a[j][i].div(&a[i][i]);
                        for l in i..n {
                            a[j][l] = a[j][l].sub(&k.mul(&a[i][l]));
                        }
                        r[j] = r[j].sub(&k.mul(&r[i]));
                    }
                }
            }
        }
        let mut point = vec![Num::whole(0); n];
        for i in (0..n).rev().filter(|i| !free.contains(i)) {
            let sum = (i + 1..n).fold(r[i].clone(), |s, j| s.sub(&a[i][j].mul(&point[j])));
            point[i] = sum.div(&a[i][i]);
        }
        // 点が 1 つに決まらないときの、最小を取る所の 1 次方程式（左辺 − 右辺）
        let flat = (0..n)
            .filter(|i| !free.is_empty() && !free.contains(i))
            .map(|i| (i..n).fold(r[i].neg().expr(), |s, j| crate::diff::add(s, crate::diff::mul(a[i][j].expr(), Expr::Var(names[j].clone())))))
            .collect();
        Least::At { value: self.value(&point), point, free, flat }
    }
}

/// $\sqrt{q}^{\,2}=q$（$q$ は平方の和なので 0 以上のとき。最小が 0 以上かで確かめる）
fn square_root_inside(q: Quadratic) -> Option<Quadratic> {
    nonnegative(&q).then_some(q)
}

fn nonnegative(q: &Quadratic) -> bool {
    let names = vec![String::new(); q.g.len()];
    matches!(q.least(&names), Least::At { value, .. } if value.sign_at(q.c.v.abs()) != Ordering::Less)
}

/// 全体 $\mathbb R^n$ の上の、`f`（定義を開いた式）の最小（`max` なら最大）。`f` が 2 次以下の多項式か、その平方根でなければ None
pub(crate) fn least(f: &Expr, names: &[String], max: bool) -> Option<Least> {
    if names.len() > LETTERS {
        return None;
    }
    // k√q（k > 0）の最小は、q の最小の所
    if let Expr::Call(Func::Sqrt | Func::Abs, v) = f {
        let inner = Quadratic::read(&v[0], names)?;
        let inner = if matches!(f, Expr::Call(Func::Abs, _)) { inner.mul(&inner)? } else { inner };
        if !nonnegative(&inner) {
            return None;
        }
        return Some(match signed(&inner, names, max) {
            Least::At { value, point, free, flat } => Least::At { value: value.sqrt(), point, free, flat },
            Least::Endless => Least::Endless,
        });
    }
    Some(signed(&Quadratic::read(f, names)?, names, max))
}

fn signed(q: &Quadratic, names: &[String], max: bool) -> Least {
    if !max {
        return q.least(names);
    }
    match q.times(&Num::whole(-1)).least(names) {
        Least::At { value, point, free, flat } => Least::At { value: value.neg(), point, free, flat },
        Least::Endless => Least::Endless,
    }
}

/// 球の式 $k\lVert v-c\rVert^2-kr^2$（$k>0$。どの文字も同じ係数）なら、中心 c と $r^2$
pub(super) fn ball(f: &Expr, names: &[String]) -> Option<(Vec<Num>, Num)> {
    if names.len() > LETTERS {
        return None;
    }
    let q = Quadratic::read(f, names)?;
    let k = &q.h[0][0];
    let round = (0..names.len()).all(|i| (0..names.len()).all(|j| if i == j { q.h[i][i].cmp(k) == Ordering::Equal } else { q.h[i][j].is_zero() }));
    if !round || k.sign_at(1.0) != Ordering::Greater {
        return None;
    }
    match q.least(names) {
        Least::At { value, point, .. } => Some((point, value.neg().div(k))),
        Least::Endless => None,
    }
}
