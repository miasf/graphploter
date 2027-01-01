//! 大きさを 1 つ決めた値の、じかの計算。閉じた式（[`super::say::Reader::value`]）を使わず、行列を書き並べて掛け・掃き出すので、
//! 式の答えとの照らし合わせと、反例の値に使う（式が $n\ge2$ からしか成り立たなくても、ここは $n=1$ から正しい）。
//!
//! 数は、正確な分数 [`Exact`]（文字があると計算できない）と、素数で割った余り [`Residue`]（文字に決まった値を入れる）の 2 通り

use super::say::Reader;
use super::*;

/// 計算に使う数
pub(super) trait Arith {
    type E: Clone + PartialEq;
    fn at(&self) -> &Env;
    fn read(&self, t: &T, at: &Env) -> Option<Self::E>;
    fn add(&self, a: &Self::E, b: &Self::E) -> Option<Self::E>;
    fn mul(&self, a: &Self::E, b: &Self::E) -> Option<Self::E>;
    /// 0 なら None
    fn inverse(&self, a: &Self::E) -> Option<Self::E>;
    fn int(&self, k: i64) -> Self::E;
}

pub(super) struct Exact(pub Env);
pub(super) struct Residue(pub Env);

impl Arith for Exact {
    type E = Rat;
    fn at(&self) -> &Env {
        &self.0
    }
    fn read(&self, t: &T, at: &Env) -> Option<Rat> {
        t.exact(at)
    }
    fn add(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.add(*b)
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.mul(*b)
    }
    fn inverse(&self, a: &Rat) -> Option<Rat> {
        a.inv()
    }
    fn int(&self, k: i64) -> Rat {
        Rat::int(k as i128)
    }
}

impl Arith for Residue {
    type E = u64;
    fn at(&self) -> &Env {
        &self.0
    }
    fn read(&self, t: &T, at: &Env) -> Option<u64> {
        t.residue(at)
    }
    fn add(&self, a: &u64, b: &u64) -> Option<u64> {
        Some((a + b) % self.0.modulus)
    }
    fn mul(&self, a: &u64, b: &u64) -> Option<u64> {
        Some(core::mul_mod(*a, *b, self.0.modulus))
    }
    fn inverse(&self, a: &u64) -> Option<u64> {
        core::inv_mod(*a, self.0.modulus)
    }
    fn int(&self, k: i64) -> u64 {
        core::int_mod(k as i128, self.0.modulus)
    }
}

type Grid<E> = Vec<Vec<E>>;

/// 数か行列
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Cell<E> {
    S(E),
    M(Grid<E>),
}

fn product<A: Arith>(a: &A, x: &Grid<A::E>, y: &Grid<A::E>) -> Option<Grid<A::E>> {
    x.iter().map(|r| (0..y.first()?.len()).map(|j| r.iter().zip(y).try_fold(a.int(0), |s, (v, row)| a.add(&s, &a.mul(v, &row[j])?))).collect()).collect()
}

/// 掃き出し: 右に `side` を並べて、(行列式, 階数)
fn sweep<A: Arith>(a: &A, m: &mut Grid<A::E>, side: &mut Grid<A::E>) -> Option<(A::E, usize)> {
    let n = m.len();
    let (mut det, mut rank) = (a.int(1), 0);
    for c in 0..m.first().map_or(0, Vec::len) {
        let Some(r) = (rank..n).find(|r| m[*r][c] != a.int(0)) else {
            det = a.int(0);
            continue;
        };
        if r != rank {
            m.swap(r, rank);
            side.swap(r, rank);
            det = a.mul(&det, &a.int(-1))?;
        }
        det = a.mul(&det, &m[rank][c])?;
        let inv = a.inverse(&m[rank][c])?;
        for row in [&mut m[rank], &mut side[rank]] {
            for x in row.iter_mut() {
                *x = a.mul(x, &inv)?;
            }
        }
        let (top, own) = (m[rank].clone(), side[rank].clone());
        for k in (0..n).filter(|k| *k != rank) {
            let f = a.mul(&m[k][c], &a.int(-1))?;
            for (row, top) in [(&mut m[k], &top), (&mut side[k], &own)] {
                for (x, y) in row.iter_mut().zip(top) {
                    *x = a.add(x, &a.mul(&f, y)?)?;
                }
            }
        }
        rank += 1;
        if rank == n {
            break;
        }
    }
    Some((det, rank))
}

impl Reader<'_> {
    pub(super) fn grid<A: Arith>(&self, a: &A, t: &T, n: i64) -> Option<Grid<A::E>> {
        // 100 万次の行列を並べない
        crate::effort::pay((n.unsigned_abs()).saturating_mul(n.unsigned_abs()).saturating_mul(20)).ok()?;
        let at = a.at().clone().with(S, n);
        (1..=n).map(|i| (1..=n).map(|j| a.read(t, &at.clone().with(I, i).with(J, j))).collect()).collect()
    }

    /// 式の、大きさ [`S`] を決めた値
    pub(super) fn direct<A: Arith>(&self, a: &A, e: &Expr) -> Option<Cell<A::E>> {
        let n = *a.at().whole.get(S)?;
        if let Some(t) = self.named(e) {
            return self.grid(a, &t, n).map(Cell::M);
        }
        if !self.holds_matrix(e) {
            return a.read(&self.scalar_term(e)?, a.at()).map(Cell::S);
        }
        if let Expr::Index { name, index } = e {
            return self.wedge_direct(a, name, index);
        }
        let each = |x: Cell<A::E>, f: &dyn Fn(&A::E) -> Option<A::E>| match x {
            Cell::S(v) => f(&v).map(Cell::S),
            Cell::M(m) => m.iter().map(|r| r.iter().map(f).collect()).collect::<Option<_>>().map(Cell::M),
        };
        let times = |x: Cell<A::E>, y: Cell<A::E>| match (x, y) {
            (Cell::M(x), Cell::M(y)) => product(a, &x, &y).map(Cell::M),
            (Cell::S(k), m) | (m, Cell::S(k)) => each(m, &|v| a.mul(&k, v)),
        };
        let inverted = |x: Cell<A::E>| match x {
            Cell::S(v) => a.inverse(&v).map(Cell::S),
            Cell::M(mut m) => {
                let n = m.len();
                let mut side: Grid<A::E> = (0..n).map(|i| (0..n).map(|j| a.int(i64::from(i == j))).collect()).collect();
                (sweep(a, &mut m, &mut side)?.1 == n).then_some(Cell::M(side))
            }
        };
        match e {
            Expr::Neg(x) => each(self.direct(a, x)?, &|v| a.mul(&a.int(-1), v)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), x, y) => {
                let (x, mut y) = (self.direct(a, x)?, self.direct(a, y)?);
                if *op == BinOp::Sub {
                    y = each(y, &|v| a.mul(&a.int(-1), v))?;
                }
                match (x, y) {
                    (Cell::S(x), Cell::S(y)) => a.add(&x, &y).map(Cell::S),
                    (Cell::M(x), Cell::M(y)) => x.iter().zip(&y).map(|(r, s)| r.iter().zip(s).map(|(x, y)| a.add(x, y)).collect()).collect::<Option<_>>().map(Cell::M),
                    _ => None,
                }
            }
            Expr::Bin(BinOp::Mul, x, y) => times(self.direct(a, x)?, self.direct(a, y)?),
            Expr::Bin(BinOp::Div, x, y) => match self.direct(a, y)? {
                k @ Cell::S(_) => times(self.direct(a, x)?, inverted(k)?),
                Cell::M(_) => None,
            },
            Expr::Bin(BinOp::Pow, x, k) => {
                if let (Expr::Var(t), Some(Cell::M(m))) = (&**k, self.direct(a, x)) {
                    if t == "T" {
                        return Some(Cell::M((0..m.len()).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect()));
                    }
                }
                let k = self.scalar_term(k)?.exact(a.at()).filter(|r| r.d == 1 && r.n.abs() <= 40)?.n;
                let base = self.direct(a, x)?;
                let base = if k < 0 { inverted(base)? } else { base };
                if k == 0 {
                    return match base {
                        Cell::S(_) => Some(Cell::S(a.int(1))),
                        Cell::M(m) => Some(Cell::M((0..m.len()).map(|i| (0..m.len()).map(|j| a.int(i64::from(i == j))).collect()).collect())),
                    };
                }
                (1..k.abs()).try_fold(base.clone(), |s, _| times(s, base.clone()))
            }
            Expr::Op { op, args } => {
                // det K_{n+1}: ずらした大きさの行列
                let inside = |x: &Expr| -> Option<Cell<A::E>> {
                    if let (Expr::Index { name, index }, "det") = (x, op.as_str()) {
                        if let Some(f) = self.entry_of(name) {
                            let n = self.scalar_term(index)?.exact(a.at()).filter(|r| r.d == 1 && (1..=80).contains(&r.n))?.n as i64;
                            let (p, q) = self.scale_of(name);
                            return self.grid(a, &f, p * n + q).map(Cell::M);
                        }
                    }
                    self.direct(a, x)
                };
                match (op.as_str(), args.as_slice()) {
                    ("transpose", [x]) => self.direct(a, &Expr::Bin(BinOp::Pow, Box::new(x.clone()), Box::new(Expr::Var("T".into())))),
                    ("inv", [x]) => inverted(self.direct(a, x)?),
                    ("det" | "rank", [x]) => {
                        let Cell::M(mut m) = inside(x)? else { return None };
                        let mut side = vec![Vec::new(); m.len()];
                        let (d, r) = sweep(a, &mut m, &mut side)?;
                        Some(Cell::S(if op == "det" { d } else { a.int(r as i64) }))
                    }
                    ("tr", [x]) => {
                        let Cell::M(m) = self.direct(a, x)? else { return None };
                        m.iter().enumerate().try_fold(a.int(0), |s, (k, r)| a.add(&s, &r[k])).map(Cell::S)
                    }
                    ("submat", [x, i, j]) => {
                        let Cell::M(m) = self.direct(a, x)? else { return None };
                        let at = |e: &Expr| self.scalar_term(e)?.exact(a.at()).filter(|r| r.d == 1 && r.n >= 1).map(|r| r.n as usize - 1);
                        m.get(at(i)?)?.get(at(j)?).cloned().map(Cell::S)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
