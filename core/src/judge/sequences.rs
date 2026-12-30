//! 行列のべきの成分 $(A^k)_{ij}$・母関数の係数 $[x^n]\frac{x}{1-x-x^2}$・漸化式の項を、番号の文字のまま比べる等式。
//!
//! どれも、番号について**定数係数の線形の漸化式**を満たす数列:
//!
//! | 式 | 階数 | わけ |
//! |---|---|---|
//! | $(A^{ck+d})_{ij}$（A は d 次の数の行列） | d | ケーリー・ハミルトンの定理 |
//! | $[x^{cn+d}]\frac{P(x)}{Q(x)}$（$Q(0)\ne0$） | $\deg Q$（$n>\deg P-\deg Q$ から先） | 分母を払った式の係数 |
//! | $F_{cn+d}$（線形の漸化式） | 状態の数（[`super::recurring`]） | |
//!
//! 和・差・積・決まった範囲の和でも、階数の上限が分かる。両辺の差の階数の上限が B なら、続いた B 個の番号で 0 になれば、その先もずっと 0。
//! 番号の文字が 2 つ以上なら（$P^{m+n}=P^mP^n$）、文字ごとの上限の組を全部調べる: 1 つの文字を止めるごとに、残りの文字の数列として同じことが言える。
//! 違う番号があれば、それが反例。値はどれも分数のまま計算する

use std::cell::RefCell;
use std::collections::HashMap;

use super::{literal::exact, recurring};
use crate::eval::Params;
use crate::exact::num::{as_int, Rat};
use crate::exact::poly::{self, Poly};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 答えの注
const WHY: &str = "行列のべき・母関数の係数・線形の漸化式の項は、定数係数の線形の漸化式を満たすので、続いた何項かが（分数の計算で）等しければ、その先のどの番号でも等しい";
/// 階数の上限・調べる組の数・指数の目安（時間の守り。超えれば決めない）
const MOST: usize = 400;
const PAIRS: usize = 40_000;
const FAR: i64 = 100_000;

type Grid = Vec<Vec<Rat>>;

#[derive(Clone, PartialEq)]
enum V {
    S(Rat),
    M(Grid),
}

/// 番号の文字の値
type Env<'a> = [(&'a str, i64)];

struct Reader<'a> {
    params: &'a Params,
    /// 名前で決めた行列
    named: RefCell<HashMap<String, Option<Grid>>>,
    /// 求めたべき・級数の係数
    powers: RefCell<Vec<(Grid, Vec<Grid>)>>,
    series: RefCell<Vec<(Expr, Option<Series>)>>,
}

#[derive(Clone)]
struct Series {
    top: Poly,
    below: Poly,
    /// 求めた係数
    known: Vec<Rat>,
}

fn whole(r: &Rat) -> Option<i64> {
    as_int(r).and_then(|k| i64::try_from(k).ok())
}

fn times(a: &Grid, b: &Grid) -> Option<Grid> {
    (a.first()?.len() == b.len()).then_some(())?;
    Some(a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).fold(Rat::ZERO, |s, (x, row)| s + x * &row[j])).collect()).collect())
}

fn one(n: usize) -> Grid {
    (0..n).map(|i| (0..n).map(|j| if i == j { Rat::ONE } else { Rat::ZERO }).collect()).collect()
}

/// 成分の番号 `12`（1 桁ずつ）・`1·2`（つづけて書いた添字）・`1,2`
fn places(args: &[Rat]) -> Option<(usize, usize)> {
    let at = |r: &Rat| whole(r).filter(|k| (1..=99).contains(k)).map(|k| k as usize);
    match args {
        [ij] => at(ij).filter(|k| k / 10 > 0 && k % 10 > 0).map(|k| (k / 10, k % 10)),
        [i, j] => Some((at(i)?, at(j)?)),
        _ => None,
    }
}

impl Reader<'_> {
    fn matrix(&self, name: &str) -> Option<Grid> {
        if let Some(old) = self.named.borrow().get(name) {
            return old.clone();
        }
        // 自分自身に戻る定義で止まるように
        self.named.borrow_mut().insert(name.into(), None);
        let defs = crate::expand::current_defs();
        let out = match defs.get(name) {
            Some(Def::Value(e)) => match self.value(&e.clone(), &[]) {
                Some(V::M(m)) => Some(m),
                _ => None,
            },
            _ => None,
        };
        self.named.borrow_mut().insert(name.into(), out.clone());
        out
    }

    fn scalar(&self, e: &Expr, at: &Env) -> Option<Rat> {
        match self.value(e, at)? {
            V::S(r) => Some(r),
            V::M(_) => None,
        }
    }

    fn grid(&self, e: &Expr, at: &Env) -> Option<Grid> {
        match self.value(e, at)? {
            V::M(m) => Some(m),
            V::S(_) => None,
        }
    }

    /// 添字の番号の組。`1k` は、番号 1 と k を続けて書いたもの
    fn pair(&self, index: &Expr, at: &Env) -> Option<(usize, usize)> {
        match index {
            Expr::Bin(BinOp::Mul, i, j) => places(&[self.scalar(i, at)?, self.scalar(j, at)?]),
            Expr::Tuple(v) if v.len() == 2 => places(&[self.scalar(&v[0], at)?, self.scalar(&v[1], at)?]),
            e => places(&[self.scalar(e, at)?]),
        }
    }

    fn power(&self, a: Grid, k: i64) -> Option<Grid> {
        (a.first()?.len() == a.len() && k <= 4_000).then_some(())?;
        let k = usize::try_from(k).ok()?;
        let mut kept = self.powers.borrow_mut();
        let at = kept.iter().position(|(b, _)| *b == a).unwrap_or_else(|| {
            kept.push((a.clone(), vec![one(a.len())]));
            kept.len() - 1
        });
        while kept[at].1.len() <= k {
            let next = times(kept[at].1.last()?, &a)?;
            kept[at].1.push(next);
        }
        Some(kept[at].1[k].clone())
    }

    /// 母関数の分母と分子
    fn generated(&self, var: &str, body: &Expr) -> Option<Series> {
        let key = Expr::Binder { op: "coef".into(), var: var.into(), args: Vec::new(), body: Box::new(body.clone()) };
        if let Some((_, s)) = self.series.borrow().iter().find(|(k, _)| *k == key) {
            return s.clone();
        }
        let made = (|| {
            let defs = crate::expand::current_defs();
            let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 20, || {
                let mut c = crate::exact::convert::Converter::new(&defs, self.params);
                c.term_with(vec![(var.to_string(), crate::exact::term::Term::Sym(var.to_string()))], body).ok()
            })
            .0?;
            let (mut top, mut below) = poly::to_rational(&t, var)?;
            let g = poly::gcd(&top, &below);
            if g.deg() > 0 {
                (top, below) = (top.divrem(&g).0, below.divrem(&g).0);
            }
            below.0.first().filter(|c| !c.is_zero())?;
            Some(Series { top, below, known: Vec::new() })
        })();
        self.series.borrow_mut().push((key, made.clone()));
        made
    }

    fn coefficient(&self, var: &str, body: &Expr, n: i64) -> Option<Rat> {
        self.generated(var, body)?;
        if n < 0 {
            return Some(Rat::ZERO);
        }
        (n <= FAR).then_some(())?;
        let mut kept = self.series.borrow_mut();
        let s = kept.iter_mut().find(|(k, _)| matches!(k, Expr::Binder { var: v, body: b, .. } if v == var && **b == *body))?.1.as_mut()?;
        while s.known.len() as i64 <= n {
            let k = s.known.len();
            let mut v = s.top.0.get(k).cloned().unwrap_or(Rat::ZERO);
            for (j, q) in s.below.0.iter().enumerate().skip(1).take(k) {
                v -= q * &s.known[k - j];
            }
            s.known.push(v / &s.below.0[0]);
        }
        Some(s.known[n as usize].clone())
    }

    fn value(&self, e: &Expr, at: &Env) -> Option<V> {
        Some(match e {
            Expr::Num(v) => V::S(exact(*v)?),
            Expr::Var(v) => {
                if let Some((_, k)) = at.iter().rev().find(|(n, _)| n == v) {
                    return Some(V::S(Rat::from(*k)));
                }
                match self.params.get(v) {
                    Some(c) => V::S((c.im == 0.0).then(|| exact(c.re)).flatten()?),
                    None => V::M(self.matrix(v)?),
                }
            }
            Expr::Neg(a) => match self.value(a, at)? {
                V::S(r) => V::S(-r),
                V::M(m) => V::M(m.into_iter().map(|r| r.into_iter().map(|v| -v).collect()).collect()),
            },
            Expr::Bin(BinOp::Pow, a, b) => {
                let k = whole(&self.scalar(b, at)?)?;
                match self.value(a, at)? {
                    V::M(m) => V::M(self.power(m, k)?),
                    V::S(r) => {
                        if k < 0 && r.is_zero() || k.abs() > FAR {
                            return None;
                        }
                        V::S(r.pow(k as isize))
                    }
                }
            }
            Expr::Bin(op, a, b) => match (op, self.value(a, at)?, self.value(b, at)?) {
                (BinOp::Add, V::S(a), V::S(b)) => V::S(a + b),
                (BinOp::Sub, V::S(a), V::S(b)) => V::S(a - b),
                (BinOp::Mul, V::S(a), V::S(b)) => V::S(a * b),
                (BinOp::Div, V::S(a), V::S(b)) if !b.is_zero() => V::S(a / b),
                (BinOp::Mul, V::S(c), V::M(m)) | (BinOp::Mul, V::M(m), V::S(c)) => V::M(m.iter().map(|r| r.iter().map(|v| v * &c).collect()).collect()),
                (BinOp::Div, V::M(m), V::S(c)) if !c.is_zero() => V::M(m.iter().map(|r| r.iter().map(|v| v / &c).collect()).collect()),
                (BinOp::Mul, V::M(a), V::M(b)) => V::M(times(&a, &b)?),
                (BinOp::Add | BinOp::Sub, V::M(a), V::M(b)) if a.len() == b.len() && a[0].len() == b[0].len() => {
                    let join = |x: &Rat, y: &Rat| if *op == BinOp::Add { x + y } else { x - y };
                    V::M(a.iter().zip(&b).map(|(r, s)| r.iter().zip(s).map(|(x, y)| join(x, y)).collect()).collect())
                }
                _ => return None,
            },
            Expr::Matrix { rows, cols, items } => {
                let v: Vec<Rat> = items.iter().map(|i| self.scalar(i, at)).collect::<Option<_>>()?;
                (*cols > 0 && v.len() == rows * cols).then_some(())?;
                V::M(v.chunks(*cols).map(<[Rat]>::to_vec).collect())
            }
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("falling", [m, index]) => {
                    let m = self.grid(m, at)?;
                    let (i, j) = self.pair(index, at)?;
                    V::S(m.get(i - 1)?.get(j - 1)?.clone())
                }
                ("submat", [m, i, j]) => {
                    let m = self.grid(m, at)?;
                    let (i, j) = places(&[self.scalar(i, at)?, self.scalar(j, at)?])?;
                    V::S(m.get(i - 1)?.get(j - 1)?.clone())
                }
                ("tr", [m]) => {
                    let m = self.grid(m, at)?;
                    (m.len() == m[0].len()).then_some(())?;
                    V::S(m.iter().enumerate().fold(Rat::ZERO, |s, (i, r)| s + &r[i]))
                }
                _ => return None,
            },
            Expr::Call(Func::NCr, v) if v.len() == 2 => {
                let (n, k) = (whole(&self.scalar(&v[0], at)?)?, whole(&self.scalar(&v[1], at)?)?);
                // 上が負の整数のときは、多項式の値と二項係数の約束が分かれる
                (n >= 0).then_some(())?;
                V::S(crate::views::table::exact_call(Func::NCr, vec![Rat::from(n), Rat::from(k)])?)
            }
            Expr::Index { name, index } => {
                if let Some(m) = self.matrix(name) {
                    let (i, j) = self.pair(index, at)?;
                    return Some(V::S(m.get(i - 1)?.get(j - 1)?.clone()));
                }
                V::S(recurring::term(name, whole(&self.scalar(index, at)?)?, self.params)?)
            }
            Expr::Binder { op, var, args, body } => match (op.as_str(), args.as_slice()) {
                ("sum", [lo, hi]) => {
                    let (lo, hi) = (whole(&self.scalar(lo, at)?)?, whole(&self.scalar(hi, at)?)?);
                    (hi - lo <= 5_000).then_some(())?;
                    let mut out: Option<V> = None;
                    for k in lo..=hi {
                        let inner: Vec<(&str, i64)> = at.iter().copied().chain([(var.as_str(), k)]).collect();
                        let v = self.value(body, &inner)?;
                        out = Some(match (out, v) {
                            (None, v) => v,
                            (Some(V::S(a)), V::S(b)) => V::S(a + b),
                            _ => return None,
                        });
                    }
                    out.unwrap_or(V::S(Rat::ZERO))
                }
                ("coef", [n]) => V::S(self.coefficient(var, body, whole(&self.scalar(n, at)?)?)?),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// 行列の大きさ（番号の文字の値によらない）。数なら 1
    fn size(&self, e: &Expr) -> usize {
        match e {
            Expr::Matrix { cols, rows, .. } => *cols.max(rows),
            Expr::Var(n) => self.matrix(n).map_or(1, |m| m.len().max(m[0].len())),
            Expr::Neg(a) => self.size(a),
            Expr::Bin(BinOp::Pow, a, _) => self.size(a),
            Expr::Bin(_, a, b) => self.size(a).max(self.size(b)),
            _ => 1,
        }
    }

    /// `e` = c·n + （n の無い式）の c
    fn slope(&self, e: &Expr, n: &str) -> Option<i64> {
        Some(match e {
            e if !e.uses_var(n) => 0,
            Expr::Var(v) if v == n => 1,
            Expr::Neg(a) => -self.slope(a, n)?,
            Expr::Bin(BinOp::Add, a, b) => self.slope(a, n)? + self.slope(b, n)?,
            Expr::Bin(BinOp::Sub, a, b) => self.slope(a, n)? - self.slope(b, n)?,
            Expr::Bin(BinOp::Mul, a, b) => {
                let fixed = |e: &Expr| whole(&self.scalar(e, &[])?);
                if !a.uses_var(n) { fixed(a)? * self.slope(b, n)? } else if !b.uses_var(n) { fixed(b)? * self.slope(a, n)? } else { return None }
            }
            _ => return None,
        })
    }

    /// 文字 `n` の数列としての、線形の漸化式の階数の上限と、漸化式が成り立ち始めるまでの番号の数（ほかの文字の値によらない）
    fn order(&self, e: &Expr, n: &str) -> Option<(usize, i64)> {
        if !e.uses_var(n) {
            return Some((1, 0));
        }
        let small = |(d, late): (usize, i64)| (d <= MOST).then_some((d, late));
        let both = |a: &Expr, b: &Expr| Some((self.order(a, n)?, self.order(b, n)?));
        match e {
            Expr::Var(_) => Some((2, 0)),
            Expr::Neg(a) => self.order(a, n),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => both(a, b).and_then(|(p, q)| small((p.0 + q.0, p.1.max(q.1)))),
            Expr::Bin(BinOp::Mul, a, b) => {
                // 行列の積の成分は、成分の積の和
                let wide = self.size(a).min(self.size(b)).max(1);
                both(a, b).and_then(|(p, q)| small((p.0.checked_mul(q.0)?.checked_mul(wide)?, p.1.max(q.1))))
            }
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(n) => self.order(a, n),
            Expr::Bin(BinOp::Pow, a, b) if !a.uses_var(n) => {
                // 指数は、番号と一緒に増えるものだけ
                (1..=12).contains(&self.slope(b, n)?).then_some(())?;
                // 0 のべきと、逆行列の無い行列のべきも、指数 0 から先で固有多項式の漸化式を満たす
                Some((self.size(a), i64::from(self.size(a) == 1)))
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                (k.fract() == 0.0 && (1.0..=8.0).contains(&k) && self.size(a) == 1).then_some(())?;
                let (d, late) = self.order(a, n)?;
                small(((0..k as usize).try_fold(1usize, |c, j| Some(c.checked_mul(d + j)? / (j + 1)))?, late))
            }
            // C(n + 2, 2) は 2 次の多項式
            Expr::Call(Func::NCr, v) if v.len() == 2 && !v[1].uses_var(n) => {
                let k = whole(&self.scalar(&v[1], &[])?).filter(|k| (0..=60).contains(k))?;
                self.slope(&v[0], n)?;
                Some((k as usize + 1, 0))
            }
            Expr::Matrix { items, .. } => items.iter().map(|i| self.order(i, n)).try_fold((0, 0), |m, o| o.map(|o| (m.0.max(o.0), m.1.max(o.1)))),
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("falling", [m, i]) if !i.uses_var(n) => self.order(m, n),
                ("submat", [m, i, j]) if !i.uses_var(n) && !j.uses_var(n) => self.order(m, n),
                ("tr", [m]) => self.order(m, n).and_then(|(d, l)| small((d * self.size(m), l))),
                _ => None,
            },
            Expr::Index { name, index } => {
                (1..=12).contains(&self.slope(index, n)?).then_some(())?;
                recurring::shape(name, self.params)
            }
            Expr::Binder { op, var, args, body } => match (op.as_str(), args.as_slice()) {
                ("sum", [lo, hi]) if !lo.uses_var(n) && !hi.uses_var(n) => {
                    // 決まった個数の項の和
                    let (lo, hi) = (whole(&self.scalar(lo, &[])?)?, whole(&self.scalar(hi, &[])?)?);
                    let count = usize::try_from((hi - lo + 1).max(1)).ok()?;
                    self.order(body, n).and_then(|(d, l)| small((d.checked_mul(count)?, l)))
                }
                // 部分和は、差が項なので 1 つ増える
                ("sum", [lo, hi]) if !lo.uses_var(n) && !body.uses_var(n) && self.slope(hi, n)? == 1 => self.order(body, var).and_then(|(d, l)| small((d + 1, l + 1))),
                ("coef", [k]) if !body.uses_var(n) => {
                    (1..=12).contains(&self.slope(k, n)?).then_some(())?;
                    let s = self.generated(var, body)?;
                    let late = s.top.deg() as i64 - s.below.deg() as i64 + 1;
                    Some((usize::try_from(s.below.deg()).ok()?.max(1), late.max(0)))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// 番号の文字 1 つの範囲
enum Run {
    /// ここから先の全部
    From(i64),
    Listed(Vec<i64>),
}

fn run(s: Option<&SetE>, params: &Params) -> Option<Run> {
    if let Some(k) = recurring::first(s) {
        return Some(Run::From(k));
    }
    let end = |e: &Expr| super::residues::exact(e, params).filter(|q| q.1 == 1).and_then(|q| i64::try_from(q.0).ok());
    Some(Run::Listed(match s? {
        SetE::Finite(v) => v.iter().map(end).collect::<Option<_>>()?,
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers(c @ ('ℤ' | 'ℕ')), SetE::Interval { lo, hi, lo_open, hi_open }) | (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => {
                let (lo, hi) = (end(lo)? + i64::from(*lo_open), end(hi)? - i64::from(*hi_open));
                let lo = if *c == 'ℕ' { lo.max(1) } else { lo };
                (hi - lo < 1_000).then(|| (lo..=hi).collect())?
            }
            _ => return None,
        },
        _ => return None,
    }))
}

/// この道の相手（行列のべき・母関数の係数・行列の等式）が、番号の文字と一緒に入っているか
fn concerned(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        let moving = |e: &Expr| names.iter().any(|n| e.uses_var(n));
        hit.set(hit.get() || match x {
            Expr::Op { op, args } => matches!(op.as_str(), "falling" | "submat" | "tr") && moving(&args[0]),
            Expr::Binder { op, args, .. } => op == "coef" && args.iter().any(moving),
            Expr::Matrix { items, .. } => items.iter().any(moving),
            Expr::Bin(BinOp::Pow, a, k) => matches!(**a, Expr::Matrix { .. }) && moving(k),
            _ => false,
        });
        None
    });
    hit.get()
}

/// `body` = $\sum_jc_je^{a_jx}$（$\cosh$・$\sinh$ も）の、$c_j$ と $a_j$
fn exponentials(body: &Expr, x: &str) -> Option<Vec<(Expr, Expr)>> {
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let fixed = |e: &Expr| !e.uses_var(x);
    let scaled = |v: Vec<(Expr, Expr)>, f: &dyn Fn(Expr) -> Expr| v.into_iter().map(|(c, a)| (f(c), a)).collect::<Vec<_>>();
    let minus = |v| scaled(v, &|c| Expr::Neg(Box::new(c)));
    let slope = |e: &Expr| {
        let mut c = crate::expand::polynomial_coefficients(e, x).filter(|c| c.len() == 2)?;
        Some((c.pop()?, c.pop()?))
    };
    let raised = |p: &Expr| {
        let (a, b) = slope(p)?;
        let lead = if b == Expr::Num(0.0) { Expr::Num(1.0) } else { bin(BinOp::Pow, Expr::Const(crate::parser::Constant::E), b) };
        Some(vec![(lead, a)])
    };
    match body {
        Expr::Neg(a) => Some(minus(exponentials(a, x)?)),
        Expr::Bin(BinOp::Add, a, b) => Some([exponentials(a, x)?, exponentials(b, x)?].concat()),
        Expr::Bin(BinOp::Sub, a, b) => Some([exponentials(a, x)?, minus(exponentials(b, x)?)].concat()),
        Expr::Bin(BinOp::Mul, a, b) if fixed(a) => Some(scaled(exponentials(b, x)?, &|c| bin(BinOp::Mul, (**a).clone(), c))),
        Expr::Bin(BinOp::Mul, a, b) if fixed(b) => Some(scaled(exponentials(a, x)?, &|c| bin(BinOp::Mul, (**b).clone(), c))),
        Expr::Bin(BinOp::Div, a, b) if fixed(b) => Some(scaled(exponentials(a, x)?, &|c| bin(BinOp::Div, c, (**b).clone()))),
        Expr::Bin(BinOp::Pow, a, p) if matches!(**a, Expr::Const(crate::parser::Constant::E)) => raised(p),
        Expr::Call(Func::Exp, v) => raised(&v[0]),
        Expr::Call(f @ (Func::Cosh | Func::Sinh), v) => {
            let (a, b) = slope(&v[0])?;
            (b == Expr::Num(0.0)).then_some(())?;
            let half = || Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(Expr::Num(2.0)));
            let other = if *f == Func::Cosh { half() } else { Expr::Neg(Box::new(half())) };
            Some(vec![(half(), a.clone()), (other, Expr::Neg(Box::new(a)))])
        }
        _ => None,
    }
}

/// 指数関数の 1 次結合の係数 $[x^n]\sum c_je^{a_jx}=\sum c_j\frac{a_j^n}{n!}$ に直した文（n は 0 以上の整数を動く文字）。直す所が無ければ None
fn without_exponentials(f: &Formula, params: &Params) -> Option<Formula> {
    let mut names = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        if matches!(run(range.as_deref(), params), Some(Run::From(k)) if k >= 0) {
            names.push(var.clone());
        }
        now = body;
    }
    let hit = std::cell::Cell::new(false);
    let g = f.rewrite_exprs(&|e| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let ("coef", [Expr::Var(n)]) = (op.as_str(), args.as_slice()) else { return None };
        if !names.contains(n) || body.uses_var(n) {
            return None;
        }
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let below = Expr::Call(Func::Gamma, vec![bin(BinOp::Add, Expr::Var(n.clone()), Expr::Num(1.0))]);
        let all = exponentials(&super::induction::opened(body), var)?;
        let sum = all.into_iter().map(|(c, a)| bin(BinOp::Mul, c, bin(BinOp::Pow, a, Expr::Var(n.clone())))).reduce(|a, b| bin(BinOp::Add, a, b))?;
        hit.set(true);
        Some(bin(BinOp::Div, sum, below))
    });
    hit.get().then_some(g)
}

/// $\forall k\in\mathbb N\ (A^k)_{12}=\frac{2^k-(-1)^k}3$ の真偽と、偽なら違う番号
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, i64)>)> {
    let mut runs: Vec<(String, Run)> = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        if runs.iter().any(|r| r.0 == *var) || params.contains_key(var) {
            return None;
        }
        runs.push((var.clone(), run(range.as_deref(), params)?));
        now = body;
    }
    let names: Vec<String> = runs.iter().map(|r| r.0.clone()).collect();
    let chains: Vec<&crate::parser::Chain> = match now {
        Formula::Chain(c) => vec![c],
        Formula::And(v) => v.iter().map(|g| if let Formula::Chain(c) = g { Some(c) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    if runs.is_empty() || !chains.iter().all(|c| c.rels.iter().all(|r| *r == Rel::Eq)) || !chains.iter().any(|c| c.exprs.iter().any(|e| concerned(e, &names))) {
        return None;
    }
    let r = Reader { params, named: RefCell::default(), powers: RefCell::default(), series: RefCell::default() };
    for c in chains {
        for w in c.exprs.windows(2) {
            let (a, b) = (super::induction::opened(&w[0]), super::induction::opened(&w[1]));
            // 文字ごとの、調べる番号
            let mut lists: Vec<Vec<i64>> = Vec::new();
            for (n, run) in &runs {
                lists.push(match run {
                    Run::Listed(v) => v.clone(),
                    Run::From(k) => {
                        let (p, q) = (r.order(&a, n)?, r.order(&b, n)?);
                        let count = p.0 + q.0;
                        (count <= MOST).then_some(())?;
                        (*k..k + p.1.max(q.1) + count as i64).collect()
                    }
                });
            }
            if lists.iter().try_fold(1usize, |s, l| s.checked_mul(l.len())).is_none_or(|n| n > PAIRS) {
                return None;
            }
            if lists.iter().any(Vec::is_empty) {
                continue;
            }
            let job = crate::timing::job();
            let mut pick = vec![0; lists.len()];
            'all: loop {
                if job.out_of_time() {
                    return None;
                }
                let at: Vec<(&str, i64)> = names.iter().zip(&lists).zip(&pick).map(|((n, l), k)| (n.as_str(), l[*k])).collect();
                if r.value(&a, &at)? != r.value(&b, &at)? {
                    return Some((false, at.into_iter().map(|(n, k)| (n.to_string(), k)).collect()));
                }
                // いちばん外側の番号がゆっくり進む
                for k in (0..pick.len()).rev() {
                    pick[k] += 1;
                    if pick[k] < lists[k].len() {
                        continue 'all;
                    }
                    pick[k] = 0;
                }
                break;
            }
        }
    }
    Some((true, Vec::new()))
}

/// 行 `source` の答え。受けない行は None
pub(super) fn row(source: &str, params: &Params) -> Option<super::Answer> {
    if !source.trim_start().starts_with("@forall(") || !["@falling(", "@submat(", "@coef(", "⟦", "{tr}"].iter().any(|w| source.contains(w)) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let f = super::literal::restored(source, &f);
    if let Some(g) = crate::expand::isolated(|| without_exponentials(&f, params)) {
        let (super::Answer::Known(t, at), _) = super::decide(&g, params)? else { return None };
        crate::expand::add_note("e^(ax) の x^n の係数 aⁿ/n! を入れて確かめた");
        return Some(super::Answer::Known(t, at));
    }
    let (truth, at) = crate::expand::isolated(|| decide(&f, params))?;
    crate::expand::add_note(WHY);
    Some(super::Answer::Known(truth, at.into_iter().map(|(n, k)| (n, format!("= {}", k.to_string().replace('-', "−")))).collect()))
}

/// いちばん小さい番号の等式 $\min\{k\in\mathbb N\mid A^k=I\}=4$（A は数の行列）。`k` = 1 から順に、分数のまま確かめる。
/// 右辺まで見れば決まるので、位数が有限かを知らなくてよい
pub(super) fn least(source: &str, params: &Params) -> Option<bool> {
    if !source.contains("min") || !source.contains("_2") && !source.contains("_3") && !source.contains("⟦") && !source.contains("{tr}") && !source.contains('I') && !source.contains('E') {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [c] = chains.as_slice() else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let set = |e: &Expr| -> Option<SetE> {
        let Expr::Op { op, args } = e else { return None };
        let [Expr::Cond(f)] = args.as_slice() else { return None };
        let Formula::Set(s) = &**f else { return None };
        (op == "minof").then(|| s.clone())
    };
    let (s, goal) = set(l).map(|s| (s, r)).or_else(|| set(r).map(|s| (s, l)))?;
    let SetE::Builder { point: Expr::Var(k), cond } = &s else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let at = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(n), SetE::Numbers('ℕ')) if n == k))?;
    parts.remove(at);
    let [Formula::Chain(e)] = parts.as_slice() else { return None };
    let ([a, b], [Rel::Eq]) = (e.exprs.as_slice(), e.rels.as_slice()) else { return None };
    let reader = Reader { params, named: RefCell::default(), powers: RefCell::default(), series: RefCell::default() };
    let size = reader.size(a).max(reader.size(b));
    // 大きさを書いた単位行列・零行列 I_2・E_2・O_2
    let written = |e: &Expr| {
        e.rewrite(&|x| {
            let name = match x {
                Expr::Var(n) => n.replace('_', ""),
                _ => return None,
            };
            let digits = name.strip_prefix(['I', 'E', 'O'])?;
            let n: usize = if digits.is_empty() { size } else { digits.parse().ok()? };
            (n == size && !params.contains_key(&name) && !crate::expand::is_defined(&name)).then(|| Expr::Matrix {
                rows: n,
                cols: n,
                items: (0..n * n).map(|i| Expr::Num(f64::from(u8::from(i / n == i % n && !name.starts_with('O'))))).collect(),
            })
        })
    };
    let (a, b) = (written(a), written(b));
    (size > 1 && a.uses_var(k) | b.uses_var(k)).then_some(())?;
    let goal = whole(&reader.scalar(goal, &[])?).filter(|g| (1..=4_000).contains(g));
    let same = |n: i64| Some(reader.value(&a, &[(k.as_str(), n)])? == reader.value(&b, &[(k.as_str(), n)])?);
    let Some(goal) = goal else {
        // 自然数でない右辺は、集合の元でない。読める行かだけを確かめる
        same(1)?;
        return Some(false);
    };
    for n in 1..goal {
        if same(n)? {
            return Some(false);
        }
    }
    same(goal)
}

// ---------------------------------------------------------------------------
// 終わりの無い和と極限
// ---------------------------------------------------------------------------

/// いちばん短い漸化式 $\sum_{j=0}^Lc_ja_{i-j}=0$（$c_0=1$）の係数（バーレカンプ・マッシーの方法）。階数の上限が D なら、2D 個の項で決まる
fn shortest(a: &[Rat]) -> Vec<Rat> {
    let (mut c, mut b) = (vec![Rat::ONE], vec![Rat::ONE]);
    let (mut l, mut m, mut d) = (0usize, 1usize, Rat::ONE);
    for i in 0..a.len() {
        let gap = (0..=l).filter(|j| *j < c.len()).fold(Rat::ZERO, |s, j| s + &c[j] * &a[i - j]);
        if gap.is_zero() {
            m += 1;
            continue;
        }
        let old = c.clone();
        let k = &gap / &d;
        c.resize(c.len().max(b.len() + m), Rat::ZERO);
        for (j, v) in b.iter().enumerate() {
            c[j + m] = &c[j + m] - &(&k * v);
        }
        if 2 * l <= i {
            (l, b, d, m) = (i + 1 - l, old, gap, 1);
        } else {
            m += 1;
        }
    }
    c.resize(l + 1, Rat::ZERO);
    c
}

/// $\sum c_jz^{L-j}$ の根の大きさが、どれも 1 より小さいか（ジュリーの判定。分数のまま）
fn shrinks(c: &[Rat]) -> bool {
    let mut a = c.to_vec();
    while a.len() > 1 {
        let n = a.len() - 1;
        if a[0].is_zero() || &a[n] * &a[n] >= &a[0] * &a[0] {
            return false;
        }
        a = (0..n).map(|i| &a[0] * &a[i] - &a[n] * &a[n - i]).collect();
    }
    true
}

/// 値か、値が無いこと
enum End {
    Value(Rat),
    /// 収束しない
    None,
}

impl Reader<'_> {
    /// 番号 `from` から先の項の、漸化式の係数と、母関数の分子の z = 1 での値・それより前の項の和
    fn generating(&self, body: &Expr, n: &str, from: i64) -> Option<(Vec<Rat>, Vec<Rat>, Rat)> {
        let (d, late) = self.order(body, n)?;
        (d <= 40).then_some(())?;
        let start = from.max(late);
        let term = |k: i64| self.scalar(body, &[(n, k)]);
        let head = (from..start).try_fold(Rat::ZERO, |s, k| Some(s + term(k)?))?;
        let a: Vec<Rat> = (start..start + 2 * d as i64 + 2).map(term).collect::<Option<_>>()?;
        Some((shortest(&a), a, head))
    }

    fn series_value(&self, body: &Expr, n: &str, from: i64) -> Option<End> {
        let (c, a, head) = self.generating(body, n, from)?;
        if !shrinks(&c) {
            // いちばん短い漸化式に大きさ 1 以上の根があれば、項は 0 に近づかない
            return Some(End::None);
        }
        let top = (0..c.len() - 1).fold(Rat::ZERO, |s, i| (0..=i).fold(s, |s, j| s + &c[j] * &a[i - j]));
        let below = c.iter().fold(Rat::ZERO, |s, v| s + v);
        Some(End::Value(head + top / below))
    }

    fn limit_value(&self, body: &Expr, n: &str) -> Option<End> {
        let (c, a, _) = self.generating(body, n, 1)?;
        if shrinks(&c) {
            return Some(End::Value(Rat::ZERO));
        }
        // 根 1 を 1 つ除いて、残りがどれも縮むとき
        let mut rest = Vec::new();
        let mut sum = Rat::ZERO;
        for v in &c {
            sum += v;
            rest.push(sum.clone());
        }
        if !rest.pop()?.is_zero() || !shrinks(&rest) {
            return Some(End::None);
        }
        let top = (0..c.len() - 1).fold(Rat::ZERO, |s, i| (0..=i).fold(s, |s, j| s + &c[j] * &a[i - j]));
        let below = rest.iter().fold(Rat::ZERO, |s, v| s + v);
        Some(End::Value(top / below))
    }
}

/// 漸化式の項・行列のべきの成分が、番号の文字と一緒に入っているか
fn follows(e: &Expr, n: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Index { index, .. } if index.uses_var(n)));
        None
    });
    hit.get() || concerned(e, &[n.to_string()])
}

/// 漸化式の項・行列のべきの、終わりの無い和と極限の行 $\sum_{n=0}^\infty\frac{F_n}{2^n}=2$・$\lim_{n\to\infty}(P^{2n})_{12}=0$ の真偽と注
pub(super) fn endless(source: &str, params: &Params) -> Option<(bool, &'static str)> {
    if !source.contains('∞') || !source.contains("@sum(") && !source.contains("@lim(") || !source.contains(['=', '<', '>', '≠']) {
        return None;
    }
    let f = super::literal::restored(source, &crate::parser::parse_formula(source, &crate::expand::names()).ok()?);
    let (Formula::Chain(_) | Formula::Ne(..)) = f else { return None };
    let r = Reader { params, named: RefCell::default(), powers: RefCell::default(), series: RefCell::default() };
    let (hit, lost, wrong) = (std::cell::Cell::new(false), std::cell::Cell::new(false), std::cell::Cell::new(false));
    let g = f.rewrite_exprs(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let end = match (op.as_str(), args.as_slice()) {
            ("sum", [lo, hi]) if hi.infinity_sign() == Some(1) => {
                // 一般項に開くと無理数の累乗になるので、漸化式の項のままで
                let body = if follows(body, var) { (**body).clone() } else { super::induction::opened(body) };
                if !follows(&body, var) {
                    return None;
                }
                r.series_value(&body, var, whole(&r.scalar(lo, &[])?)?)
            }
            ("lim" | "seqlim", [to]) if to.infinity_sign() == Some(1) => {
                // 一般項に開くと無理数の累乗になるので、漸化式の項のままで
                let body = if follows(body, var) { (**body).clone() } else { super::induction::opened(body) };
                if !follows(&body, var) {
                    return None;
                }
                r.limit_value(&body, var)
            }
            _ => return None,
        };
        match end {
            Some(End::Value(v)) => {
                hit.set(true);
                Some(super::literal::written(&v))
            }
            Some(End::None) => {
                lost.set(true);
                None
            }
            None => {
                wrong.set(true);
                None
            }
        }
    });
    if wrong.get() {
        return None;
    }
    if lost.get() {
        // 値の無い辺のある等式は成り立たない（不等号・≠ は答えない）
        return matches!(&f, Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq)).then_some((false, "漸化式の根（固有値）の大きさから、この和・極限には値がありません"));
    }
    if !hit.get() {
        return None;
    }
    match super::decide(&g, params)?.0 {
        super::Answer::Known(t, _) => Some((t, "項の満たす、いちばん短い漸化式から、和・極限を分数で求めた")),
        super::Answer::Open { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_recurrences_and_roots() {
        let q = |a: i64, b: i64| Rat::from(a) / Rat::from(b);
        // 1, 1, 2, 3, 5, 8: a_i = a_{i−1} + a_{i−2}
        let c = shortest(&[1, 1, 2, 3, 5, 8, 13, 21].map(Rat::from));
        assert_eq!(c, vec![Rat::ONE, -Rat::ONE, -Rat::ONE]);
        assert!(!shrinks(&c));
        // F_n/2ⁿ の根は (1 ± √5)/4
        assert!(shrinks(&[Rat::ONE, q(-1, 2), q(-1, 4)]));
        // 根 1/2 と −1/3・根 1・根 ±i
        assert!(shrinks(&[Rat::ONE, q(-1, 6), q(-1, 6)]));
        assert!(!shrinks(&[Rat::ONE, -Rat::ONE]) && !shrinks(&[Rat::ONE, Rat::ZERO, Rat::ONE]));
        assert_eq!(shortest(&[Rat::ZERO, Rat::ZERO, Rat::ZERO, Rat::ZERO]), vec![Rat::ONE]);
    }
}
