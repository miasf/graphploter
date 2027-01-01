//! 行列の写像の微分 $Df(X)[H]=\lim_{h\to0}\frac{f(X+hH)-f(X)}h$（文書 41 の CG2）。積の順を保つ:
//! $f(X)=X^3$ なら $X^2H+XHX+HX^2$（$3X^2H$ ではない）。
//!
//! | 式 | 微分 |
//! |---|---|
//! | $AB$ | $dA\,B+A\,dB$ |
//! | $A^{-1}$ | $-A^{-1}\,dA\,A^{-1}$ |
//! | $A^{\mathsf T}$ | $(dA)^{\mathsf T}$ |
//! | $\operatorname{tr}A$ | $\operatorname{tr}dA$ |
//! | $\det A$ | $\operatorname{tr}(\operatorname{adj}(A)\,dA)$（$A$ が正則でなくても正しい） |
//! | $e^A$ | $\int_0^1e^{sA}\,dA\,e^{(1-s)A}\,ds$（$A$ と $dA$ が交換するときだけ $e^A\,dA$） |
//!
//! 書き方は $Df(X)[H]$・$D_Hf(X)$・$D(X\mapsto X^2)(A)[H]$・$D_H(X\mapsto X^2)(A)$。$[H]$ の無い $D(X\mapsto X^2)$ は、写像 $H\mapsto XH+HX$ を答える（文書 41 の CG9）
//!
//! 式は、**語**（行列の文字の、順のある並び）の和で持つ（[`Val`]）。$X$・$H$ が数の行列なら、開いた式を今までの道が計算する。
//! 決めていなければ、式のまま答え、等式は語が全部同じなら「真」、小さい整数の行列で外れれば「偽」と答える

use std::collections::BTreeMap;

use super::{direction::slots, function, taken, Answer};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::{Read, Sheet};

mod named;

type R<T> = Result<T, String>;

/// 行列の因子: 文字か、和のまま逆行列になった式。`turned` は転置、`inverse` は逆行列
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Factor {
    base: Base,
    turned: bool,
    inverse: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Base {
    Letter(String),
    /// 和の逆行列 $(X+A)^{-1}$ の中
    Sum(Val),
    /// 余因子行列 $\operatorname{adj}(A)$
    Adj(Val),
    /// 指数関数 $e^A$
    Exp(Val),
    /// 指数関数の微分 $\int_0^1e^{sA}He^{(1-s)A}\,ds$（A, H）
    Frechet(Val, Val),
}

/// 数の因子
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Scalar {
    Letter(String),
    Trace(Vec<Factor>),
    Det(Val),
    /// $1/s$
    Inverse(Val),
    Call(String, Val),
}

/// 1 つの項: 係数（分子・分母）・数の因子・行列の因子
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Word {
    scalars: Vec<Scalar>,
    factors: Vec<Factor>,
    by: (i64, i64),
}

/// 項の和。`matrix` は値が行列か
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Val {
    matrix: bool,
    words: Vec<Word>,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs().max(1) } else { gcd(b, a % b) }
}

const BIG: &str = "係数が大きすぎます";

fn ratio(a: i128, b: i128) -> R<(i64, i64)> {
    let (mut p, mut q) = (a.abs(), b.abs());
    while q != 0 {
        (p, q) = (q, p % q);
    }
    let g = p.max(1) * if b < 0 { -1 } else { 1 };
    Ok((i64::try_from(a / g).map_err(|_| BIG)?, i64::try_from(b / g).map_err(|_| BIG)?))
}

impl Val {
    fn number(a: i64, b: i64) -> Val {
        let words = if a == 0 { Vec::new() } else { vec![Word { scalars: Vec::new(), factors: Vec::new(), by: (a / gcd(a, b), b / gcd(a, b)) }] };
        Val { matrix: false, words }
    }

    fn letter(name: &str, matrix: bool) -> Val {
        let (scalars, factors) = if matrix { (Vec::new(), vec![Factor { base: Base::Letter(name.into()), turned: false, inverse: false }]) } else { (vec![Scalar::Letter(name.into())], Vec::new()) };
        Val { matrix, words: vec![Word { scalars, factors, by: (1, 1) }] }
    }

    fn scalar(s: Scalar) -> Val {
        Val { matrix: false, words: vec![Word { scalars: vec![s], factors: Vec::new(), by: (1, 1) }] }
    }

    fn zero(matrix: bool) -> Val {
        Val { matrix, words: Vec::new() }
    }

    fn unit() -> Val {
        Val { matrix: true, ..Val::number(1, 1) }
    }

    /// 行列の因子 1 つ
    fn factor(base: Base) -> Val {
        Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![Factor { base, turned: false, inverse: false }], by: (1, 1) }] }
    }

    fn exp(&self) -> Val {
        if self.words.is_empty() { Val::unit() } else { Val::factor(Base::Exp(self.clone())) }
    }

    /// 式の形だけで、交換すると分かるか
    fn commutes(&self, o: &Val) -> bool {
        matches!((self.mul(o), o.mul(self)), (Ok(a), Ok(b)) if a == b)
    }

    /// $e^A$ の、$A$ を $H$（self）の向きに動かした微分。H について 1 次なので、項ごとに分ける
    fn through_exp(&self, a: &Val) -> R<Val> {
        let mut out = Val::zero(true);
        for w in &self.words {
            let h = Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: w.factors.clone(), by: (1, 1) }] };
            let one = if a.commutes(&h) { h.mul(&a.exp())? } else {
                // A と交換する端の因子は、積分の外へ（X H と e^{sX²} なら X を外に）
                let alone = |f: &Factor| Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![f.clone()], by: (1, 1) }] };
                let left = w.factors.iter().take_while(|f| a.commutes(&alone(f))).count();
                let right = w.factors.iter().rev().take_while(|f| a.commutes(&alone(f))).count();
                let part = |f: &[Factor]| Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: f.to_vec(), by: (1, 1) }] };
                let n = w.factors.len();
                part(&w.factors[..left]).mul(&Val::factor(Base::Frechet(a.clone(), part(&w.factors[left..n - right]))))?.mul(&part(&w.factors[n - right..]))?
            };
            let c = Val { matrix: false, words: vec![Word { factors: Vec::new(), ..w.clone() }] };
            out = out.add(c.mul(&one)?)?;
        }
        Ok(out)
    }

    /// 文字 `s` を含むか
    fn mentions(&self, s: &str) -> bool {
        let mut all = Vec::new();
        letters_of(self, &mut all);
        all.iter().any(|(n, _)| n == s)
    }

    /// $\int_0^1$ の中身 $e^{sA}Me^{(1-s)A}$（s と 1 − s は逆でもよい）の積分
    fn averaged(&self, s: &str) -> R<Val> {
        let not = || Err("行列の写像の式の中の積分は、∫₀¹ e^{sA} H e^{(1−s)A} ds の形だけ読めます".to_string());
        let mut out = Val::zero(true);
        let t = Val::letter(s, false);
        for w in &self.words {
            // e^{sA} と交換する因子は、積のときに外へ出ている
            let exp = |f: &Factor| matches!(&f.base, Base::Exp(p) if p.mentions(s));
            let (Some(from), Some(to), false) = (w.factors.iter().position(exp), w.factors.iter().rposition(exp), w.scalars.iter().any(|x| Val::scalar(x.clone()).mentions(s))) else { return not() };
            let (first, last) = (&w.factors[from], &w.factors[to]);
            let (Base::Exp(p), Base::Exp(q), true) = (&first.base, &last.base, from < to) else { return not() };
            let part = |f: &[Factor]| Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: f.to_vec(), by: (1, 1) }] };
            let (before, m, after) = (part(&w.factors[..from]), part(&w.factors[from + 1..to]), part(&w.factors[to + 1..]));
            let a = p.clone().add(q.clone())?;
            let whole = |f: &Factor| !f.turned && !f.inverse;
            if a.mentions(s) || [&before, &m, &after].iter().any(|v| v.mentions(s)) || !whole(first) || !whole(last) || t.mul(&a)? != *p && t.mul(&a)? != *q {
                return not();
            }
            let c = Val { matrix: false, words: vec![Word { factors: Vec::new(), ..w.clone() }] };
            out = out.add(c.mul(&before.mul(&m.through_exp(&a)?)?.mul(&after)?)?)?;
        }
        Ok(out)
    }

    /// 同じ語をまとめて並べる
    fn sorted(matrix: bool, words: Vec<Word>) -> R<Val> {
        let mut all: BTreeMap<(Vec<Scalar>, Vec<Factor>), (i64, i64)> = BTreeMap::new();
        for mut w in words {
            w.scalars.sort();
            let e = all.entry((w.scalars, w.factors)).or_insert((0, 1));
            let (a, b) = (e.0, w.by);
            *e = ratio(i128::from(a) * i128::from(b.1) + i128::from(b.0) * i128::from(e.1), i128::from(e.1) * i128::from(b.1))?;
        }
        Ok(Val { matrix, words: all.into_iter().filter(|(_, c)| c.0 != 0).map(|((scalars, factors), by)| Word { scalars, factors, by }).collect() })
    }

    fn add(self, o: Val) -> R<Val> {
        // 数 + 行列 は、数 × 単位行列ではない
        if self.matrix != o.matrix && !self.words.is_empty() && !o.words.is_empty() {
            return Err("行列と数は足せません（単位行列 I を掛けてください）".into());
        }
        let matrix = self.matrix || o.matrix;
        Val::sorted(matrix, self.words.into_iter().chain(o.words).collect())
    }

    fn scaled(mut self, a: i64, b: i64) -> R<Val> {
        for w in &mut self.words {
            w.by = ratio(i128::from(w.by.0) * i128::from(a), i128::from(w.by.1) * i128::from(b))?;
        }
        self.words.retain(|w| w.by.0 != 0);
        Ok(self)
    }

    fn mul(&self, o: &Val) -> R<Val> {
        if self.words.len() * o.words.len() > 400 {
            return Err("式が大きくなりすぎます".into());
        }
        let mut out = Vec::new();
        for a in &self.words {
            for b in &o.words {
                let mut factors = a.factors.clone();
                for f in &b.factors {
                    // A A⁻¹ = I
                    match factors.last() {
                        Some(g) if g.base == f.base && g.turned == f.turned && g.inverse != f.inverse => {
                            factors.pop();
                        }
                        // e^A A = A e^A の形にそろえる
                        Some(Factor { base: Base::Exp(a), turned: false, inverse: false }) if !matches!(f.base, Base::Exp(_) | Base::Frechet(..)) && a.commutes(&Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![f.clone()], by: (1, 1) }] }) => {
                            factors.insert(factors.len() - 1, f.clone());
                        }
                        _ => factors.push(f.clone()),
                    }
                }
                let mut scalars: Vec<Scalar> = a.scalars.clone();
                for s in &b.scalars {
                    // s · (1/s) = 1
                    let undone = |t: &Scalar| match (t, s) {
                        (Scalar::Inverse(v), s) | (s, Scalar::Inverse(v)) => *v == Val::scalar(s.clone()),
                        _ => false,
                    };
                    match scalars.iter().position(undone) {
                        Some(k) => {
                            scalars.remove(k);
                        }
                        None => scalars.push(s.clone()),
                    }
                }
                out.push(Word { scalars, factors, by: ratio(i128::from(a.by.0) * i128::from(b.by.0), i128::from(a.by.1) * i128::from(b.by.1))? });
            }
        }
        Val::sorted(self.matrix || o.matrix, out)
    }

    fn turned(&self) -> R<Val> {
        let words = self.words.iter().map(|w| {
            let factors = w.factors.iter().rev().map(|f| Factor { turned: !f.turned, ..f.clone() }).collect();
            Word { factors, ..w.clone() }
        });
        Val::sorted(self.matrix, words.collect())
    }

    fn inverse(&self) -> R<Val> {
        if self.words.is_empty() {
            return Err("0 の逆行列（逆数）はありません".into());
        }
        if !self.matrix {
            if let [w] = self.words.as_slice() {
                if w.scalars.is_empty() {
                    return Ok(Val::number(w.by.1 * w.by.0.signum(), w.by.0.abs()));
                }
            }
            return Ok(Val::scalar(Scalar::Inverse(self.clone())));
        }
        if let [w] = self.words.as_slice() {
            if w.scalars.is_empty() {
                let factors = w.factors.iter().rev().map(|f| Factor { inverse: !f.inverse, ..f.clone() }).collect();
                return Ok(Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors, by: (w.by.1 * w.by.0.signum(), w.by.0.abs()) }] });
            }
        }
        Ok(Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![Factor { base: Base::Sum(self.clone()), turned: false, inverse: true }], by: (1, 1) }] })
    }

    fn power(&self, n: i64) -> R<Val> {
        if n.abs() > 12 {
            return Err("行列の累乗の微分は、12 乗までにしてください".into());
        }
        let base = if n < 0 { self.inverse()? } else { self.clone() };
        let one = Val { matrix: self.matrix, ..Val::number(1, 1) };
        (0..n.abs()).try_fold(one, |acc, _| acc.mul(&base))
    }

    /// トレース。語は、巡回と転置で同じになるもののうち、いちばん小さい並びにそろえる
    fn trace(&self) -> R<Val> {
        let mut out = Vec::new();
        for w in &self.words {
            // tr ∫ e^{sA} H e^{(1−s)A} ds = tr(e^A H)
            if let [Factor { base: Base::Frechet(a, h), turned: false, inverse: false }] = w.factors.as_slice() {
                for v in a.exp().mul(h)?.trace()?.words {
                    let by = ratio(i128::from(v.by.0) * i128::from(w.by.0), i128::from(v.by.1) * i128::from(w.by.1))?;
                    out.push(Word { scalars: v.scalars.into_iter().chain(w.scalars.clone()).collect(), factors: Vec::new(), by });
                }
                continue;
            }
            let turned: Vec<Factor> = w.factors.iter().rev().map(|f| Factor { turned: !f.turned, ..f.clone() }).collect();
            let spin = |v: &[Factor]| (0..v.len().max(1)).map(|k| [&v[k.min(v.len())..], &v[..k.min(v.len())]].concat()).min().unwrap_or_default();
            // tr(A A⁻¹ B) のように、輪にすると隣り合うものは、mul が片方だけ消している
            let mut ring = w.factors.clone();
            while ring.len() >= 2 && { let (a, b) = (&ring[0], &ring[ring.len() - 1]); a.base == b.base && a.turned == b.turned && a.inverse != b.inverse } {
                ring.pop();
                ring.remove(0);
            }
            let best = if ring.len() == w.factors.len() { spin(&w.factors).min(spin(&turned)) } else { spin(&ring) };
            let mut scalars = w.scalars.clone();
            scalars.push(Scalar::Trace(best));
            out.push(Word { scalars, factors: Vec::new(), by: w.by });
        }
        Val::sorted(false, out)
    }

    /// 行列の文字 1 つの余因子行列を、$\operatorname{adj}(X)=\det(X)X^{-1}$ に（$X^{-1}$ の出てくる等式だけ。$X$ が正則のとき正しい）
    fn without_adjugate(&self) -> R<Val> {
        let mut out = Val::zero(self.matrix);
        for w in &self.words {
            let mut now = Val { matrix: false, words: vec![Word { scalars: Vec::new(), factors: Vec::new(), by: w.by }] };
            let row = |f: &[Factor]| -> R<Val> {
                let mut m = Val { matrix: true, ..Val::number(1, 1) };
                for x in f {
                    m = m.mul(&match &x.base {
                        Base::Adj(v) if !x.turned && !x.inverse => Val::scalar(Scalar::Det(v.clone())).mul(&v.inverse()?)?,
                        _ => Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![x.clone()], by: (1, 1) }] },
                    })?;
                }
                Ok(m)
            };
            for s in &w.scalars {
                now = now.mul(&match s {
                    Scalar::Trace(f) => row(f)?.trace()?,
                    s => Val::scalar(s.clone()),
                })?;
            }
            if self.matrix {
                now = now.mul(&row(&w.factors)?)?;
            }
            out = out.add(now)?;
        }
        Ok(out)
    }

    /// 逆行列 $X^{-1}$ が出てくるか
    fn inverts(&self) -> bool {
        let f = |v: &[Factor]| v.iter().any(|f| f.inverse);
        self.words.iter().any(|w| f(&w.factors) || w.scalars.iter().any(|s| matches!(s, Scalar::Trace(v) if f(v))))
    }

    fn adjugate(&self) -> Val {
        Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: vec![Factor { base: Base::Adj(self.clone()), turned: false, inverse: false }], by: (1, 1) }] }
    }
}

/// 式を読む所: 行列の文字・式の一覧
struct Reader<'a> {
    sheet: &'a Sheet<'a>,
    /// 行列と読む文字
    matrices: &'a dyn Fn(&str) -> bool,
}

fn integer(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(n) if n.fract() == 0.0 && n.abs() < 1e9 => Some(*n as i64),
        Expr::Neg(a) => integer(a).map(|n| -n),
        _ => None,
    }
}

/// フロベニウスのノルム $\lVert A\rVert_F$ の A
fn frobenius(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Op { op, args } if op == "lpnorm" => match args.as_slice() {
            [a, Expr::Var(f)] if f == "F" => Some(a),
            [a, Expr::Text(f)] if f == "F" => Some(a),
            _ => None,
        },
        _ => None,
    }
}

fn turn(e: &Expr) -> bool {
    matches!(e, Expr::Var(t) if matches!(t.as_str(), "T" | "⊤" | "top")) || matches!(e, Expr::Text(t) if t == "T")
}

const LIMIT: &str = "行列の極限は、差の商 (f(X+tH)−f(X))/t の形で計算できます";

/// 式と、微分（動く文字が無ければ None の代わりに 0）
struct Pair {
    v: Val,
    d: Val,
}

impl Reader<'_> {
    /// 式の値と、`x` を `along` の向きに動かした微分。`env` は関数の引数の値
    fn both(&self, e: &Expr, env: &[(String, Pair)], depth: usize) -> R<Pair> {
        if depth > 16 {
            return Err("関数の呼び出しの入れ子が深すぎます".into());
        }
        let go = |e: &Expr| self.both(e, env, depth);
        let still = |v: Val| Pair { d: Val::zero(v.matrix), v };
        Ok(match e {
            Expr::Num(n) => {
                let r = crate::exact::num::rat_of_literal(*n).ok_or("数を読めません")?;
                let (a, b) = (i64::try_from(r.numerator().clone()).map_err(|_| BIG)?, i64::try_from(crate::exact::num::Int::from(r.denominator().clone())).map_err(|_| BIG)?);
                still(Val::number(a, b))
            }
            // 階乗 k!（Γ(k + 1)）
            Expr::Call(Func::Gamma, a) if matches!(a.as_slice(), [Expr::Bin(BinOp::Add, k, _)] if integer(k).is_some_and(|k| (0..=20).contains(&k))) => {
                let [Expr::Bin(_, k, _)] = a.as_slice() else { return Err(BIG.into()) };
                still(Val::number((1..=integer(k).unwrap_or(0)).product(), 1))
            }
            Expr::Var(n) => {
                if let Some((_, p)) = env.iter().find(|p| p.0 == *n) {
                    return Ok(Pair { v: p.v.clone(), d: p.d.clone() });
                }
                if n == "I" && !taken(self.sheet, "I") {
                    return Ok(still(Val { matrix: true, ..Val::number(1, 1) }));
                }
                still(Val::letter(n, (self.matrices)(n)))
            }
            // 決めていない行列の文字との式の中の I_2 は、大きさの合う単位行列
            Expr::Index { name, index } if name == "I" && matches!(**index, Expr::Num(_)) && !taken(self.sheet, "I") => still(Val { matrix: true, ..Val::number(1, 1) }),
            Expr::Neg(a) => {
                let a = go(a)?;
                Pair { v: a.v.scaled(-1, 1)?, d: a.d.scaled(-1, 1)? }
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                let s = if *op == BinOp::Add { 1 } else { -1 };
                Pair { v: a.v.add(b.v.scaled(s, 1)?)?, d: a.d.add(b.d.scaled(s, 1)?)? }
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                Pair { d: a.d.mul(&b.v)?.add(a.v.mul(&b.d)?)?, v: a.v.mul(&b.v)? }
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                if b.v.matrix {
                    return Err("行列での割り算は、逆行列 X⁻¹ で書いてください".into());
                }
                let i = b.v.inverse()?;
                // (a/b)' = a'/b − a b'/b²
                let d = a.d.mul(&i)?.add(a.v.mul(&b.d)?.mul(&i)?.mul(&i)?.scaled(-1, 1)?)?;
                Pair { v: a.v.mul(&i)?, d }
            }
            Expr::Bin(BinOp::Pow, a, n) if matches!(**a, Expr::Const(crate::parser::Constant::E)) => self.exponential(n, env, depth)?,
            Expr::Call(Func::Exp, a) if a.len() == 1 => self.exponential(&a[0], env, depth)?,
            Expr::Binder { op, var, args, body } if op == "int" && matches!(args.as_slice(), [Expr::Num(0.0), Expr::Num(1.0)]) => {
                let inside = go(body)?;
                if !inside.d.words.is_empty() || !inside.v.matrix {
                    return Err("積分の入った行列の写像の微分は、まだ計算できません".into());
                }
                still(inside.v.averaged(var)?)
            }
            // lim_{t→0} N(t)/t は、N(0)=0 なら N'(0)
            Expr::Binder { op, var, args, body } if op == "lim" && matches!(args.first(), Some(Expr::Num(0.0))) && env.iter().all(|p| p.1.d.words.is_empty()) => {
                let Expr::Bin(BinOp::Div, top, by) = &**body else { return Err(LIMIT.into()) };
                let at_zero = |d: Val, e: &Expr| -> R<Pair> {
                    let mut env: Vec<(String, Pair)> = env.iter().map(|(n, p)| (n.clone(), Pair { v: p.v.clone(), d: p.d.clone() })).collect();
                    env.insert(0, (var.clone(), Pair { v: Val::zero(d.matrix), d }));
                    self.both(e, &env, depth + 1)
                };
                match (&**by, &**top) {
                    (Expr::Var(t), _) if t == var => {
                        let n = at_zero(Val::number(1, 1), top)?;
                        if !n.v.words.is_empty() {
                            return Err(LIMIT.into());
                        }
                        still(n.d)
                    }
                    // ‖N(H)‖/‖H‖ → 0 は、N(0)=0 で、N の 1 次の部分が 0 のとき
                    (Expr::Op { op: a, args: h }, Expr::Op { op: b, args: n }) if a == "norm" && b == "norm" && matches!(h.as_slice(), [Expr::Var(h)] if h == var) && n.len() == 1 => {
                        let n = at_zero(Val::letter(var, true), &n[0])?;
                        if !n.v.words.is_empty() || !n.d.words.is_empty() {
                            return Err(format!("極限は 0 になりません（{} の 1 次の項 {} が残るので、近づく向きによって値が違います）", crate::expand::screen_name(var), super::show::words(&shown(&n.d, Style::Latex)).unwrap_or_default()));
                        }
                        still(Val::zero(false))
                    }
                    _ => return Err(LIMIT.into()),
                }
            }
            // ‖A‖_F² = tr(AᵀA)
            Expr::Bin(BinOp::Pow, a, n) if frobenius(a).is_some() && integer(n).is_some_and(|n| n > 0 && n % 2 == 0) => {
                let square = self.squared(frobenius(a).unwrap_or(a), env, depth)?;
                let half = integer(n).unwrap_or(2) / 2;
                Pair { d: square.v.power(half - 1)?.scaled(half, 1)?.mul(&square.d)?, v: square.v.power(half)? }
            }
            Expr::Op { .. } if frobenius(e).is_some() => {
                let square = self.squared(frobenius(e).unwrap_or(e), env, depth)?;
                let v = Val::scalar(Scalar::Call("sqrt".into(), square.v));
                Pair { d: v.inverse()?.scaled(1, 2)?.mul(&square.d)?, v }
            }
            Expr::Bin(BinOp::Pow, a, n) if turn(n) => {
                let a = go(a)?;
                Pair { v: a.v.turned()?, d: a.d.turned()? }
            }
            Expr::Bin(BinOp::Pow, a, n) => {
                let n = integer(n).ok_or("行列の累乗の回数は、整数の数で書いてください")?;
                let a = go(a)?;
                if a.v.words.is_empty() && n <= 0 {
                    return Err("0 の逆行列はありません".into());
                }
                // d(A^n) = Σ A^k dA A^{n−1−k}、負なら −Σ A^{-1-k} dA A^{-(n-k)}
                let mut d = Val::zero(a.v.matrix);
                for k in 0..n.abs() {
                    let one = if n > 0 { a.v.power(k)?.mul(&a.d)?.mul(&a.v.power(n - 1 - k)?)? } else { a.v.power(-1 - k)?.mul(&a.d)?.mul(&a.v.power(n + k)?)?.scaled(-1, 1)? };
                    d = d.add(one)?;
                }
                Pair { v: a.v.power(n)?, d }
            }
            Expr::Op { op, args } if op == "tr" && args.len() == 1 => {
                let a = go(&args[0])?;
                Pair { v: a.v.trace()?, d: a.d.trace()? }
            }
            Expr::Op { op, args } if op == "adj" && args.len() == 1 => {
                let a = go(&args[0])?;
                if !a.d.words.is_empty() {
                    return Err("余因子行列の微分は、まだ計算できません".into());
                }
                still(a.v.adjugate())
            }
            Expr::Op { op, args } if op == "det" && args.len() == 1 => {
                let a = go(&args[0])?;
                let d = if a.d.words.is_empty() { Val::zero(false) } else { a.v.adjugate().mul(&a.d)?.trace()? };
                Pair { v: Val::scalar(Scalar::Det(a.v)), d }
            }
            Expr::Call(f, args) if args.len() == 1 => {
                let a = go(&args[0])?;
                if a.v.matrix {
                    return Err(format!("{} の中には、数の式を書いてください（行列の関数の微分は、まだ計算できません）", f.names()[0]));
                }
                let call = |n: &str| Val::scalar(Scalar::Call(n.into(), a.v.clone()));
                let outer = match f {
                    Func::Ln => a.v.inverse()?,
                    Func::Exp => call("exp"),
                    Func::Sin => call("cos"),
                    Func::Cos => call("sin").scaled(-1, 1)?,
                    Func::Sqrt => call("sqrt").inverse()?.scaled(1, 2)?,
                    _ if a.d.words.is_empty() => Val::number(0, 1),
                    _ => return Err(format!("{} の微分は、行列の写像の中ではまだ計算できません", f.names()[0])),
                };
                Pair { v: call(f.names()[0]), d: outer.mul(&a.d)? }
            }
            Expr::Apply { name, primes: 0, args } => {
                let (letters, body) = function(self.sheet, name).ok_or_else(|| format!("関数 {name} が決まっていません"))?;
                if self.sheet.returns(name) {
                    return Err(format!("{name} の定義が {name} 自身を使っています"));
                }
                if letters.len() != args.len() {
                    return Err(format!("{name} の引数は {} 個です", letters.len()));
                }
                let body = crate::parser::parse_with(&body, &names(self.sheet)).map_err(|e| e.to_string())?;
                let env: Vec<(String, Pair)> = letters.into_iter().zip(args).map(|(l, a)| Ok((l, go(a)?))).collect::<R<_>>()?;
                self.both(&body, &env, depth + 1)?
            }
            _ => return Err("行列の写像の微分は、和・積・整数乗・e^X・転置・tr・det で書いた式で計算できます".into()),
        })
    }

    /// $\operatorname{tr}(A^{\mathsf T}A)$ と、その微分
    fn squared(&self, a: &Expr, env: &[(String, Pair)], depth: usize) -> R<Pair> {
        let a = self.both(a, env, depth)?;
        if !a.v.matrix && !a.d.matrix {
            return Err("フロベニウスのノルムの中には、行列を書いてください".into());
        }
        let t = a.v.turned()?;
        Ok(Pair { v: t.mul(&a.v)?.trace()?, d: a.d.turned()?.mul(&a.v)?.add(t.mul(&a.d)?)?.trace()? })
    }

    /// $e^A$ と、その微分
    fn exponential(&self, a: &Expr, env: &[(String, Pair)], depth: usize) -> R<Pair> {
        let a = self.both(a, env, depth)?;
        if !a.v.matrix && !a.d.matrix {
            let v = Val::scalar(Scalar::Call("exp".into(), a.v));
            return Ok(Pair { d: v.mul(&a.d)?, v });
        }
        Ok(Pair { d: a.d.through_exp(&a.v)?, v: a.v.exp() })
    }
}

/// 式の一覧の関数の名前（呼び出しと読ませるため）
fn names(sheet: &Sheet) -> Vec<String> {
    sheet.lines.iter().filter_map(|l| crate::parser::definition_head(l)).map(|d| d.0).collect()
}

/// 見せ方: 計算エンジンの文・LaTeX・地の文
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Engine,
    Latex,
}

fn letter(n: &str, st: Style) -> String {
    if st == Style::Engine { crate::views::written(n) } else { super::show::name_latex(n) }
}

/// 行列の因子の並び（続く同じ因子は累乗に）
fn factors(v: &[Factor], st: Style) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut k = 0;
    while k < v.len() {
        let run = v[k..].iter().take_while(|f| **f == v[k]).count();
        let f = &v[k];
        let (base, group) = match &f.base {
            Base::Letter(n) => (letter(n, st), false),
            Base::Sum(s) => (shown(s, st), true),
            Base::Adj(s) if st == Style::Engine => (format!("{{adj}}({})", shown(s, st)), false),
            Base::Adj(s) => (format!("\\operatorname{{adj}}\\left({}\\right)", shown(s, st)), false),
            Base::Exp(s) => (if st == Style::Engine { format!("e^({})", shown(s, st)) } else { format!("e^{{{}}}", shown(s, st)) }, run > 1 || f.inverse || f.turned),
            Base::Frechet(a, h) => (averaged(a, h, st), st == Style::Engine || run > 1 || f.inverse || f.turned || v.len() > 1),
        };
        let wrap = |s: String| if st == Style::Engine { format!("({s})") } else { format!("\\left({s}\\right)") };
        let base = if group { wrap(base) } else { base };
        let power = if f.inverse { -(run as i64) } else { run as i64 };
        out.push(match (st, f.turned, power) {
            (_, false, 1) => base,
            (Style::Engine, false, n) => format!("{base}^({n})"),
            (Style::Engine, true, 1) => format!("{base}^(T)"),
            (Style::Engine, true, n) => format!("({base}^(T))^({n})"),
            (Style::Latex, false, n) => format!("{base}^{{{n}}}"),
            (Style::Latex, true, 1) => format!("{base}^{{\\mathsf T}}"),
            (Style::Latex, true, n) => format!("(\n{base}^{{\\mathsf T}})^{{{n}}}").replace('\n', ""),
        });
        k += run;
    }
    out.join(if st == Style::Engine { " " } else { "" })
}

/// $\int_0^1e^{sA}He^{(1-s)A}\,ds$ の書き方
fn averaged(a: &Val, h: &Val, st: Style) -> String {
    let s = ["s", "r", "q", "p", "t"].into_iter().find(|s| !a.mentions(s) && !h.mentions(s)).unwrap_or("s");
    let many = |v: &Val| v.words.len() > 1 || v.words.iter().any(|w| w.by.0 < 0);
    let (p, m) = (shown(a, st), shown(h, st));
    if st == Style::Engine {
        return format!("@int({s},0,1)(e^({s}*({p})) ({m}) e^((1-{s})*({p})))");
    }
    let inner = if many(a) { format!("\\left({p}\\right)") } else { p };
    let m = if many(h) { format!("\\left({m}\\right)") } else { m };
    format!("\\int_{{0}}^{{1}}e^{{{s}{inner}}}{m}e^{{\\left(1-{s}\\right){inner}}}\\,d{s}")
}

fn scalar(s: &Scalar, st: Style) -> String {
    let latex = st == Style::Latex;
    match s {
        Scalar::Letter(n) => letter(n, st),
        Scalar::Trace(v) => {
            let inner = if v.is_empty() { "I".into() } else { factors(v, st) };
            if latex { format!("\\operatorname{{tr}}\\left({inner}\\right)") } else { format!("@tr({inner})") }
        }
        Scalar::Det(v) => if latex { format!("\\det\\left({}\\right)", shown(v, st)) } else { format!("@det({})", shown(v, st)) },
        Scalar::Inverse(v) => if latex { format!("\\frac{{1}}{{{}}}", shown(v, st)) } else { format!("(1/({}))", shown(v, st)) },
        Scalar::Call(n, v) => if latex { format!("\\{n}\\left({}\\right)", shown(v, st)) } else { format!("{n}({})", shown(v, st)) },
    }
}

fn shown(v: &Val, st: Style) -> String {
    if v.words.is_empty() {
        return "0".into();
    }
    let latex = st == Style::Latex;
    let mut out = String::new();
    for (k, w) in v.words.iter().enumerate() {
        let minus = w.by.0 < 0;
        out.push_str(if minus { "-" } else if k > 0 { "+" } else { "" });
        let by = (w.by.0.abs(), w.by.1);
        let mut parts: Vec<String> = Vec::new();
        if by != (1, 1) || w.scalars.is_empty() && w.factors.is_empty() && !v.matrix {
            parts.push(match (by, latex) {
                ((a, 1), _) => a.to_string(),
                ((a, b), true) => format!("\\frac{{{a}}}{{{b}}}"),
                ((a, b), false) => format!("({a}/{b})"),
            });
        }
        parts.extend(w.scalars.iter().map(|s| scalar(s, st)));
        if v.matrix {
            parts.push(if w.factors.is_empty() { "I".into() } else { factors(&w.factors, st) });
        }
        out.push_str(&parts.join(if latex { "" } else { " " }));
    }
    out
}

/// 微分した写像のすぐ右の `[H]` 1 か所: 写像の式の文・点・向き・始まりと終わり
struct Found {
    body: Map,
    at: String,
    along: String,
    /// 2 階からの、残りの向き（$D^2f(X)[H,K]$ の K）
    more: Vec<String>,
    from: usize,
    to: usize,
}

enum Map {
    Named(String),
    Op(String),
    /// 式のまま書いた写像 $D(X^{-1})[H]$（文書 37 の LN8）。動かす行列は、式の中の H でない行列の名前
    Body,
    /// 名前の無い写像 $X\mapsto X^2$ の、引数と式の文
    Arrow(String, String),
}

/// 字句 `k` から始まる写像: $f$・$\det$・$\operatorname{tr}$・$(X\mapsto X^2)$ と、次の字句
fn map_at(s: &Scan, k: usize) -> Option<(Map, usize)> {
    match (s.tok(k)?, s.tok(k + 1)?) {
        (Tok::Var(f), Tok::LParen) => Some((Map::Named(f.clone()), k + 1)),
        (Tok::Op(o), Tok::LParen) if matches!(o.as_str(), "det" | "tr") => Some((Map::Op(o.clone()), k + 1)),
        (Tok::LParen, Tok::Var(v)) if s.tok(k + 2) == Some(&Tok::Sym('↦')) => {
            let end = s.close(k)?;
            Some((Map::Arrow(v.clone(), s.chars(s.start(k + 3), s.start(end)).trim().into()), end + 1))
        }
        _ => None,
    }
}

/// $D_Hf(A)$・$D_H(X\mapsto X^2)(A)$・$D(X\mapsto X^2)(A)[H]$。点・向きの無い $D(X\mapsto X^2)$ は、向きを空にして返す
fn mapped(s: &Scan, k: usize) -> Option<Found> {
    let Tok::Var(d) = s.tok(k)? else { return None };
    let (along, at) = if let Some(h) = d.strip_prefix("D_").filter(|h| !h.is_empty()) {
        (Some(h.to_string()), k + 1)
    } else if d == "D" && s.tok(k + 1) == Some(&Tok::Sub) {
        let end = s.close(k + 2)?;
        (Some(s.arguments(k + 2, end).join(",")), end + 1)
    } else if d == "D" {
        (None, k + 1)
    } else {
        return None;
    };
    let (body, next) = map_at(s, at)?;
    let arrow = if let Map::Arrow(v, _) = &body { Some(v.clone()) } else { None };
    if along.is_none() && arrow.is_none() {
        return None;
    }
    // 点を書かなければ、写像の文字のまま
    let (point, mut to) = match (s.tok(next) == Some(&Tok::LParen)).then(|| s.close(next)).flatten() {
        Some(end) => (s.arguments(next, end).join(","), end),
        None => (arrow?, next - 1),
    };
    let along = match along {
        Some(h) => h,
        None => match slots(s, to + 1) {
            Some((dirs, end)) => {
                let [h] = dirs.as_slice() else { return None };
                to = end;
                h.clone()
            }
            None => String::new(),
        },
    };
    Some(Found { body, at: point, along, more: Vec::new(), from: k, to })
}

fn found(s: &Scan, k: usize) -> Option<Found> {
    if let Some(f) = mapped(s, k) {
        return Some(f);
    }
    if let Some((order, f, args, dirs, to)) = super::direction::applied(s, k) {
        let ([a], [h, more @ ..]) = (args.as_slice(), dirs.as_slice()) else { return None };
        (dirs.len() == order).then_some(())?;
        return Some(Found { body: Map::Named(f), at: a.clone(), along: h.clone(), more: more.to_vec(), from: k, to });
    }
    // D^2(X^3)[H,K]・D^2\det(X)[H,K]
    if let (Some(Tok::Var(d)), Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) {
        if d == "D" && n.fract() == 0.0 && (2.0..=6.0).contains(n) {
            let (body, open) = match s.tok(k + 5)? {
                Tok::LParen => (Map::Body, k + 5),
                Tok::Op(o) if matches!(o.as_str(), "det" | "tr") && s.tok(k + 6) == Some(&Tok::LParen) => (Map::Op(o.clone()), k + 6),
                _ => return None,
            };
            let end = s.close(open)?;
            let (dirs, to) = slots(s, end + 1)?;
            let at = s.arguments(open, end);
            let ([a], [h, more @ ..]) = (at.as_slice(), dirs.as_slice()) else { return None };
            (dirs.len() == *n as usize).then_some(())?;
            return Some(Found { body, at: a.clone(), along: h.clone(), more: more.to_vec(), from: k, to });
        }
    }
    // D(X^{-1})[H]
    if let (Some(Tok::Var(d)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) {
        if d == "D" {
            let end = s.close(k + 1)?;
            let (dirs, to) = slots(s, end + 1)?;
            let at = s.arguments(k + 1, end);
            let ([a], [h]) = (at.as_slice(), dirs.as_slice()) else { return None };
            return Some(Found { body: Map::Body, at: a.clone(), along: h.clone(), more: Vec::new(), from: k, to });
        }
    }
    // D det(A)[H]・D tr(A)[H]
    let (Tok::Var(d), Some(Tok::Op(o)), Some(Tok::LParen)) = (s.tok(k)?, s.tok(k + 1), s.tok(k + 2)) else { return None };
    if d != "D" || !matches!(o.as_str(), "det" | "tr") {
        return None;
    }
    let end = s.close(k + 2)?;
    let (dirs, to) = slots(s, end + 1)?;
    let [h] = dirs.as_slice() else { return None };
    Some(Found { body: Map::Op(o.clone()), at: s.arguments(k + 2, end).join(","), along: h.clone(), more: Vec::new(), from: k, to })
}

/// 名前が、行列と決めてあるか。書き方の文字でなく、右辺の式の形で見る（$X=E_{12}$・$X=2I_2+H$・$X=A^{-1}$ も行列、$c=\det A$ は数）
pub(super) fn defined(sheet: &Sheet, n: &str) -> bool {
    named(sheet, n, 0)
}

fn named(sheet: &Sheet, n: &str, depth: usize) -> bool {
    depth < 8 && sheet.lines.iter().any(|l| {
        let Some((h, r)) = l.split_once('=') else { return false };
        crate::views::unwritten(h.trim()) == n && crate::parser::parse_with(r.trim(), &names(sheet)).map_or(r.contains('⟦'), |e| shaped(sheet, &e, &[], depth + 1))
    })
}

/// 式の値が行列か。`own` は関数の引数の文字（行列かどうか）
fn shaped(sheet: &Sheet, e: &Expr, own: &[(String, bool)], depth: usize) -> bool {
    let go = |e: &Expr| shaped(sheet, e, own, depth);
    // 大きさを添字に書いた I_2・行列単位 E_12
    let unit = |name: &str, index: &str| {
        let digits = index.chars().all(|c| c.is_ascii_digit());
        digits && !taken(sheet, name) && match name { "I" => true, "E" => index.len() == 2, _ => false }
    };
    match e {
        Expr::Matrix { .. } => true,
        Expr::Var(n) => match own.iter().find(|p| p.0 == *n) {
            Some(p) => p.1,
            None => named(sheet, n, depth) || !taken(sheet, n) && n.chars().next().is_some_and(|c| unit(&c.to_string(), &n[c.len_utf8()..])),
        },
        Expr::Index { name, index } => matches!(&**index, Expr::Num(k) if *k >= 1.0 && k.fract() == 0.0 && unit(name, &format!("{k}"))),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => go(a) || go(b),
        // 行列とベクトルの積はベクトル
        Expr::Bin(BinOp::Mul, a, b) => (go(a) || go(b)) && ![a, b].iter().any(|e| matches!(***e, Expr::Tuple(_))),
        Expr::Bin(BinOp::Div | BinOp::Pow, a, _) => go(a),
        Expr::Op { op, args } if op == "adj" => args.iter().any(go),
        Expr::Op { op, .. } if matches!(op.as_str(), "diag" | "matrixof") => true,
        Expr::Apply { name, .. } if name == "diag" => true,
        Expr::Apply { name, primes: 0, args } => depth < 8 && function(sheet, name).filter(|(l, _)| l.len() == args.len()).is_some_and(|(letters, body)| {
            let own: Vec<(String, bool)> = letters.into_iter().zip(args.iter().map(go)).collect();
            crate::parser::parse_with(&body, &names(sheet)).is_ok_and(|b| shaped(sheet, &b, &own, depth + 1))
        }),
        _ => false,
    }
}

/// 行の全体が $Df$・$Df(A)$（$f(X)=X^2$、$A$ は行列の文字）なら、写像の式を書いた形 $D(X\mapsto X^2)(A)$
fn unapplied(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (Some(Tok::Var(d)), Some(Tok::Var(f))) = (s.tok(0), s.tok(1)) else { return None };
    let (letters, body) = function(sheet, f).filter(|_| d == "D")?;
    let [x] = letters.as_slice() else { return None };
    let upper = |n: &str| n.chars().next().is_some_and(char::is_uppercase) && !sheet.params.contains_key(n);
    let at = match (s.tok(2), s.tok(3), s.tok(4), s.len_tokens()) {
        (.., 2) if upper(x) => x.clone(),
        (Some(Tok::LParen), Some(Tok::Var(a)), Some(Tok::RParen), 5) if defined(sheet, a) || upper(x) && upper(a) && !taken(sheet, a) => a.clone(),
        _ => return None,
    };
    Some(format!("D({x}↦{body})({at})"))
}

/// ほかの段（$Df$ を超関数の微分・$f'$ と読む）より前に、行列の写像を分ける
pub(super) fn whole(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(if line.trim_start().starts_with('D') && !taken(sheet, "D") { unapplied(line, sheet) } else { None })
}

/// 書いたままの行列 `⟦…⟧` と単位行列 `I_2` に、仮の名前を付けた行と、名前ごとのもとの文
fn lifted(line: &str) -> Option<(String, Vec<(String, String)>)> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut held: Vec<(String, String)> = Vec::new();
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        let end = match s.tok(k) {
            Some(Tok::LMat) => s.close(k),
            Some(Tok::Var(v)) if v.strip_prefix('I').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) => Some(k),
            _ => None,
        };
        let Some(end) = end else { continue };
        let text = s.chars(s.start(k), s.end(end));
        let at = held.iter().position(|h| h.1 == text).unwrap_or_else(|| {
            held.push((format!("{HELD}{}", (b'A' + held.len() as u8 % 26) as char), text));
            held.len() - 1
        });
        out += &s.chars(from, s.start(k));
        out += &format!("{{{}}}", held[at].0);
        from = s.end(end);
    }
    (!held.is_empty()).then(|| (out + &s.chars(from, s.len()), held))
}

/// 2 階からの微分の間、動かす行列に付ける名前
const MOVED: &str = "Movingmatrix";

/// 仮の名前の頭
const HELD: &str = "Heldmatrix";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // D\det(A)[I_2]・Df(⟦…⟧)[H] の、名前の無い行列
    if line.contains('D') && !line.contains("@lim(") && (line.contains("@gauss(") || line.contains(")[")) && !taken(sheet, "D") {
        if let Some((text, held)) = lifted(line) {
            let back = |t: String| held.iter().fold(t, |t, (n, m)| t.replace(&format!("{{{n}}}"), m));
            return Ok(read_named(&text, sheet, notes)?.map(back));
        }
    }
    read_named(line, sheet, notes)
}

fn read_named(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let own = !taken(sheet, "D");
    // f'(X)[H] は Df(X)[H]
    let primed = own.then(|| slotted(line, sheet)).flatten();
    let line = primed.as_deref().unwrap_or(line);
    let quotient = line.contains("@lim(") && !line.contains(['D', '⟦']);
    if !quotient && (!line.contains('D') || !line.contains(['[', '@', '↦', '_']) || !own) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 決めていない大文字も、行列の文字
    let open = |n: &str| n.chars().next().is_some_and(char::is_uppercase) && !taken(sheet, n) && n != "D";
    let matrices = |n: &str| defined(sheet, n) || open(n);
    let names = names(sheet);
    let reader = Reader { sheet, matrices: &matrices };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let hit = found(&s, k).filter(|f| {
            let letters = |t: &str| Scan::new(t).map(|s| s.names()).unwrap_or_default();
            let (a, h) = (letters(&f.at), letters(&f.along));
            let matrix = |t: &str, v: &[String]| t.contains('⟦') || v.iter().any(|n| matrices(n));
            // D_Hf(A) の f は、決めた 1 変数の関数だけ
            let known = !matches!(&f.body, Map::Named(n) if f.from + 1 < s.len_tokens() && !matches!(function(sheet, n), Some((v, _)) if v.len() == 1) && s.tok(f.from) != Some(&Tok::Var("D".into())));
            known && matrix(&f.at, &a) && (f.along.is_empty() || matrix(&f.along, &h)) && f.more.iter().all(|m| matrix(m, &letters(m)))
        });
        let Some(f) = hit else {
            k += 1;
            continue;
        };
        if f.at.contains('⟦') || f.along.contains('⟦') || f.more.iter().any(|m| m.contains('⟦')) {
            return Err("行列には名前を付けてください（X = … の行を足して、Df(X)[H] の形で）".into());
        }
        let parse = |t: &str| crate::parser::parse_with(t, &names).map_err(|e| e.to_string());
        // 式のまま書いた写像は、動かす行列の文字で
        let moved = match f.body {
            Map::Body => {
                let mut inside = Scan::new(&f.at).map(|s| s.names()).unwrap_or_default();
                let along: Vec<String> = std::iter::once(&f.along).chain(&f.more).flat_map(|t| Scan::new(t).map(|s| s.names()).unwrap_or_default()).collect();
                inside.retain(|n| matrices(n) && !along.contains(n) && !matches!(n.as_str(), "I" | "T" | "O"));
                inside.sort();
                inside.dedup();
                match inside.as_slice() {
                    [one] => Some(one.clone()),
                    [] => return Err("D(…)[H] の中に、動かす行列の名前がありません".into()),
                    many => return Err(format!("{} のどれで微分するか決まりません（f(X)=… の行を足して、Df(A)[H] と書いてください）", many.join("・"))),
                }
            }
            _ => None,
        };
        let x = match &moved {
            Some(n) => Val::letter(n, true),
            None => reader.both(&parse(&f.at)?, &[], 0)?.v,
        };
        // 向きの無い D(X ↦ X²)(A) は、写像 H ↦ …
        let open_map = f.along.is_empty();
        let own = ["H", "K", "V"].into_iter().find(|h| !generic_uses(line, h)).unwrap_or("H");
        let h = if open_map { Val::letter(own, true) } else { reader.both(&parse(&f.along)?, &[], 0)?.v };
        let (letters, body) = match &f.body {
            Map::Op(o) => ("X".to_string(), Expr::Op { op: o.clone(), args: vec![Expr::Var("X".into())] }),
            Map::Body => (moved.clone().unwrap_or_default(), parse(&f.at)?),
            Map::Named(n) => {
                let Some((v, b)) = function(sheet, n) else { return Err(format!("関数 {} が決まっていません", crate::expand::screen_name(n))) };
                let [v] = v.as_slice() else { return Err(format!("{} は 1 つの行列の関数にしてください", crate::expand::screen_name(n))) };
                (v.clone(), parse(&b)?)
            }
            Map::Arrow(v, b) => (v.clone(), parse(b)?),
        };
        // 行列式の 2 階からは、数の行列なら ε₁, ε₂, … の式として微分する
        if let (false, Some(t)) = (f.more.is_empty(), in_steps(&f, line, sheet)) {
            out.push_str(&s.chars(from, s.start(f.from)));
            out.push_str(&t);
            from = s.end(f.to);
            k = f.to + 1;
            if let Map::Named(n) = &f.body {
                super::remember(vec![n.clone()]);
            }
            continue;
        }
        // 2 階からは、点を文字のまま 1 つずつ微分して、終わりに点を入れる
        let (letters, body, h) = if f.more.is_empty() { (letters, body, h) } else {
            let (mut letters, mut body, mut h) = (letters, body, h);
            let still = |n: &str| Val::letter(n, true);
            let inner = |n: &str| n == MOVED || matrices(n);
            let reader = Reader { sheet, matrices: &inner };
            for next in &f.more {
                let d = reader.both(&body, &[(letters, Pair { v: still(MOVED), d: h })], 0)?.d;
                body = parse(&shown(&d, Style::Engine))?;
                letters = MOVED.to_string();
                h = reader.both(&parse(next)?, &[], 0)?.v;
            }
            (letters, body, h)
        };
        let d = reader.both(&body, &[(letters, Pair { v: x, d: h })], 0)?.d;
        if open_map {
            if f.from != 0 || f.to + 1 != s.len_tokens() {
                return Err(format!("D(…)(…) は写像なので、向きを [{own}] のように入れてから、式の中で使ってください"));
            }
            let latex = shown(&d, Style::Latex);
            let kind = format!("行列の写像の微分（積の順を保つ）: {own} ↦ {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
            return Ok(Some(super::answer(Answer { kind, latex: format!("{own}\\mapsto {latex}") })));
        }
        out.push_str(&s.chars(from, s.start(f.from)));
        // 数の値は、tr だけの行（「tr = …」の平面）と読まれないように、和の形で
        out.push_str(&if d.matrix { format!("({})", shown(&d, Style::Engine)) } else { format!("(0+{})", shown(&d, Style::Engine)) });
        from = s.end(f.to);
        k = f.to + 1;
        if let Map::Named(n) = f.body {
            super::remember(vec![n]);
        }
    }
    if from == 0 && !(quotient && undecided(&s, sheet)) {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    let left = Scan::new(&out).map(|s| s.names()).unwrap_or_default();
    // 大きさを書いた I_2・行列単位 E_12 は、決めていない文字ではない
    let unit = |n: &str| {
        let sized = |c: char| out.match_indices(&format!("{c}_")).any(|(i, m)| out[i + m.len()..].starts_with(|c: char| c.is_ascii_digit()));
        let digits = |r: &str| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit());
        matches!(n, "T" | "I") || n.starts_with(HELD) || n == "E" && sized('E') || n.strip_prefix(['I', 'E']).is_some_and(digits)
    };
    if !left.iter().any(|n| open(n) && !unit(n)) {
        notes.push("行列の写像の微分を、積の順を保って計算しました".into());
        return Ok(Some(out));
    }
    // 決めていない行列の文字が残る: 式のまま
    let sides: Vec<&str> = out.split('=').collect();
    let sides = match sides.iter().map(|t| Ok(reader.both(&crate::parser::parse_with(t.trim(), &names).map_err(|e| e.to_string())?, &[], 0)?.v)).collect::<R<Vec<Val>>>() {
        // 数の文字と読む今までの道へ（極限が 0 にならないと分かったときは、そのわけを言う）
        Err(e) if quotient && !e.starts_with("極限は") => return Ok(None),
        Err(e) if quotient && line.contains('=') => return Ok(Some(super::answer(Answer { kind: format!("成り立たない（偽）。{e}"), latex: String::new() }))),
        sides => sides?,
    };
    if quotient {
        notes.push("大文字の名前は行列と読みました（積の順を保って計算します）".into());
    }
    judged(&sides).map(Some)
}

/// $D^kf(A)[H_1,\dots,H_k]=\left.\partial_{\varepsilon_1}\cdots\partial_{\varepsilon_k}f(A+\sum\varepsilon_iH_i)\right|_0$ の文。
/// 値が数（行列式を使う）で、行列が全部決めてあるときだけ（余因子行列の微分は、文字のままでは書けないため）
fn in_steps(f: &Found, line: &str, sheet: &Sheet) -> Option<String> {
    let set = |t: &str| Scan::new(t).is_some_and(|s| s.names().iter().all(|n| defined(sheet, n)));
    let dirs: Vec<&String> = std::iter::once(&f.along).chain(&f.more).collect();
    (set(&f.at) && dirs.iter().all(|h| set(h))).then_some(())?;
    let call = match &f.body {
        Map::Op(o) if o == "det" => "@det".to_string(),
        Map::Named(n) => {
            let (_, body) = function(sheet, n)?;
            body.contains("@det").then_some(())?;
            crate::views::written(n)
        }
        _ => return None,
    };
    let steps: Vec<String> = (0..dirs.len()).map(|i| format!("{{step{}}}", (b'a' + i as u8) as char)).collect();
    steps.iter().all(|e| !line.contains(e)).then_some(())?;
    let inside: String = steps.iter().zip(&dirs).map(|(e, h)| format!("+{e}*({h})")).collect();
    let diffs: String = steps.iter().map(|e| format!("@diff({e}) ")).collect();
    let zero: String = steps.iter().map(|e| format!(",{e},0")).collect();
    Some(format!("(0+@at({diffs}{call}(({}){inside}){zero}))", f.at))
}

/// 決めていない行列の文字の残る式・等式の答え
fn judged(sides: &[Val]) -> Result<String, String> {
    let first = shown(&sides[0], Style::Latex);
    let text = |l: &str| super::show::words(l).unwrap_or_else(|| "右下の式".into());
    if sides.len() == 1 {
        return Ok(super::answer(Answer { kind: format!("行列の写像の微分（積の順を保つ）: {}", text(&first)), latex: first }));
    }
    for p in sides.windows(2) {
        if p[0].matrix != p[1].matrix && !p[0].words.is_empty() && !p[1].words.is_empty() {
            return Err("等号の左右の、片方が行列で、片方が数です".into());
        }
        let mut d = p[0].clone().add(p[1].clone().scaled(-1, 1)?)?;
        if d.inverts() {
            d = d.without_adjugate()?;
        }
        if !d.words.is_empty() {
            let kind = match counterexample(&d) {
                Some(why) => format!("成り立たない（偽）。{why}"),
                None => "真か偽か、この方法では決められません".into(),
            };
            return Ok(super::answer(Answer { kind, latex: String::new() }));
        }
    }
    let which = if sides.iter().any(Val::inverts) { "逆行列のある、どの行列でも等しい" } else { "どの行列でも等しい" };
    Ok(super::answer(Answer { kind: format!("成り立つ（真）。{which}（左辺を計算すると {}）", text(&first)), latex: String::new() }))
}

/// ほかの段より先に読む形: 丸い括弧の $Df(X)(H)$・$df_X(H)$ を $Df(X)[H]$ に、決めた行列 $X$ での定義の極限
/// $\lim_{H\to0}\frac{\lVert f(X+H)-f(X)-L(H)\rVert}{\lVert H\rVert}$ を値に
pub(super) fn early(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let round = parenthesized(line, sheet);
    let line = round.as_deref().unwrap_or(line);
    if let Some(t) = named::early(line, sheet, notes)? {
        return Ok(Some(t));
    }
    Ok(frechet(line, sheet, notes)?.or(round))
}

/// 行列と読む名前か: 決めた行列か、決めていない大文字 1 つ
fn lettered(sheet: &Sheet, t: &str) -> bool {
    let open = |n: &str| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) && !taken(sheet, n) && !sheet.params.contains_key(n);
    Scan::new(t).is_some_and(|s| s.names().iter().any(|n| defined(sheet, n) || open(n)))
}

fn parenthesized(line: &str, sheet: &Sheet) -> Option<String> {
    let has = |d: &str| line.contains(d) && !taken(sheet, d) && !sheet.params.contains_key(d);
    let (small, large) = (has("d") && line.contains("_("), has("D") && line.contains(")("));
    (small || large).then_some(())?;
    let s = Scan::new(line)?;
    let hit = |k: usize| -> Option<(String, String, String, usize)> {
        let (Tok::Var(d), Tok::Var(f)) = (s.tok(k)?, s.tok(k + 1)?) else { return None };
        // Df(X) の ( か、df_(X) の (
        let open = if large && d == "D" { k + 2 } else if small && d == "d" && s.tok(k + 2) == Some(&Tok::Sub) { k + 3 } else { return None };
        (s.tok(open) == Some(&Tok::LParen)).then_some(())?;
        let end = s.close(open)?;
        let (dirs, to) = match s.tok(end + 1)? {
            Tok::LParen => s.close(end + 1).map(|to| (s.arguments(end + 1, to), to))?,
            _ if d == "d" => slots(&s, end + 1)?,
            _ => return None,
        };
        let at = s.arguments(open, end);
        let ([a], [h]) = (at.as_slice(), dirs.as_slice()) else { return None };
        (function(sheet, f).is_some_and(|(l, _)| l.len() == 1) && lettered(sheet, a) && lettered(sheet, h)).then(|| (f.clone(), a.clone(), h.clone(), to))
    };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let Some((f, a, h, to)) = hit(k) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" D{}({a}) @gauss({h}) ", crate::views::written(&f)));
        from = s.end(to);
        k = to + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 決めた行列での、フレシェ微分の定義の極限。分子の $H$ の 1 次の部分を、行列単位 $E_{ij}$ ごとに計算する
fn frechet(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@lim(") || !line.contains("@norm(") && !line.contains("@lpnorm(") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let hit = (|| {
            matches!(s.tok(k), Some(Tok::Op(o)) if o == "lim").then_some(())?;
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let [h, zero] = args.as_slice() else { return None };
            let upper = h.chars().count() == 1 && h.chars().all(|c| c.is_ascii_uppercase());
            (upper && matches!(zero.as_str(), "0" | "O") && s.tok(end + 1) == Some(&Tok::LParen)).then_some(())?;
            let to = s.close(end + 1)?;
            Some((h.clone(), s.chars(s.end(end + 1), s.start(to)), to))
        })();
        let Some((h, body, to)) = hit else {
            k += 1;
            continue;
        };
        let Some(zero) = vanishing(&h, &body, sheet)? else { return Ok(None) };
        if let Err(why) = zero {
            return Err(format!("極限は存在しません（分子に {h} の 1 次の項が残るので、近づく向きによって比が違います。{why}）"));
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str("(0)");
        from = s.end(to);
        k = to + 1;
    }
    if from == 0 {
        return Ok(None);
    }
    notes.push("f(X+H) を H の 1 次の項まで展開し、行列の成分 1 つずつの向きで、1 次の項が 0 になることを確かめました（2 次より先の項は ‖H‖ より速く 0 に近づきます）".into());
    super::remember(super::slope::names(line, sheet));
    Ok(Some(out + &s.chars(from, s.len())))
}

/// 比の分子の 1 次の項が 0 か。0 でなければ、残る向きの文。この形でなければ None
fn vanishing(h: &str, body: &str, sheet: &Sheet) -> R<Option<Result<(), String>>> {
    let names = names(sheet);
    let Ok(Expr::Bin(BinOp::Div, top, by)) = crate::parser::parse_with(body, &names) else { return Ok(None) };
    let size = |e: &Expr| -> Option<Expr> {
        match e {
            Expr::Op { op, args } if op == "norm" && args.len() == 1 => Some(args[0].clone()),
            e => frobenius(e).cloned(),
        }
    };
    if !matches!(size(&by), Some(Expr::Var(v)) if v == h) {
        return Ok(None);
    }
    let inside = match &*top {
        Expr::Call(Func::Abs, a) if a.len() == 1 => a[0].clone(),
        e => match size(e) {
            Some(e) => e,
            None => return Ok(None),
        },
    };
    let open = |n: &str| n.chars().next().is_some_and(char::is_uppercase) && !taken(sheet, n) && n != "D";
    let matrices = |n: &str| n == h || defined(sheet, n) || open(n);
    let reader = Reader { sheet, matrices: &matrices };
    let Ok(n) = reader.both(&inside, &[(h.to_string(), Pair { v: Val::zero(true), d: Val::letter(h, true) })], 0) else { return Ok(None) };
    // 決めていない行列のある式は、式のまま比べる段が読む
    let mut letters = Vec::new();
    letters_of(&n.d, &mut letters);
    letters_of(&n.v, &mut letters);
    if letters.iter().any(|(l, _)| l != h && open(l)) || !sheet.lines.iter().any(|l| l.contains('⟦')) {
        return Ok(None);
    }
    let value = |t: &str| crate::exact::evaluate_term(t, sheet.params).ok().map(|t| t.0).filter(|t| !t.has_division_by_zero());
    super::with_definitions(sheet, || {
        let parts = |t: Term| if let Term::Matrix(_, _, v) = t { v } else { vec![t] };
        let gone = |t: &Term| if t.is_zero() { Some(true) } else { crate::exact::ball::is_zero(t, &mut Vec::new()) };
        // H = 0 での分子
        if !n.v.words.is_empty() {
            let Some(at) = value(&shown(&n.v, Style::Engine)) else { return Ok(None) };
            for t in parts(at) {
                match gone(&t) {
                    Some(true) => {}
                    Some(false) => return Err("極限は存在しません（H = 0 で分子が 0 にならないので、発散します）".into()),
                    None => return Ok(None),
                }
            }
        }
        if n.d.words.is_empty() {
            return Ok(Some(Ok(())));
        }
        // H の大きさは、決めた行列に合わせる（正方だけ）
        let Some(m) = letters.iter().filter(|(l, m)| *m && l != h).find_map(|(l, _)| match value(&crate::views::written(l)) {
            Some(Term::Matrix(m, n, _)) if m == n => Some(m),
            _ => None,
        }) else { return Ok(None) };
        let text = shown(&n.d, Style::Engine);
        for i in 0..m {
            for j in 0..m {
                let rows: Vec<String> = (0..m).map(|a| (0..m).map(|b| if (a, b) == (i, j) { "1" } else { "0" }).collect::<Vec<_>>().join(",")).collect();
                let Some(t) = value(&super::direction::renamed(&text, h, &format!("⟦{}⟧", rows.join(";")))) else { return Ok(None) };
                for t in parts(t) {
                    match gone(&t) {
                        Some(true) => {}
                        Some(false) => return Ok(Some(Err(format!("{h} の ({}, {}) 成分だけを動かすと残ります", i + 1, j + 1)))),
                        None => return Ok(None),
                    }
                }
            }
        }
        Ok(Some(Ok(())))
    })
}

/// 文の中の $f'(X)[H]$（X か H が行列）を、$Df(X)[H]$ に
fn slotted(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains('\'') || !line.contains(['[', '@']) {
        return None;
    }
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let hit = super::direction::slotted(&s, k).filter(|(f, at, dirs, _)| {
            let matrix = |t: &String| Scan::new(t).is_some_and(|s| s.names().iter().any(|n| defined(sheet, n)));
            dirs.len() == 1 && function(sheet, f).is_some_and(|(l, _)| l.len() == 1) && at.iter().chain(dirs).any(matrix)
        });
        let Some((f, at, dirs, to)) = hit else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" D{}({}) @gauss({}) ", crate::views::written(&f), at.join(","), dirs.join(",")));
        from = s.end(to);
        k = to + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 決めていない大文字の名前が 2 つ以上、掛け算で並ぶ極限か（$\lim_{t\to0}\frac{f(X+tH)-f(X)}t$ の X・H）
pub(super) fn undecided(s: &Scan, sheet: &Sheet) -> bool {
    let mut names: Vec<String> = s.names().into_iter().filter(|n| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) && !taken(sheet, n) && !sheet.params.contains_key(n)).collect();
    names.sort();
    names.dedup();
    let called = |n: &String| s.uses(n).any(|k| matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)));
    names.len() >= 2 && !names.iter().any(called)
}

fn generic_uses(line: &str, n: &str) -> bool {
    crate::generic::uses(line, n)
}

/// 行列の指数関数（n 次。小さくしてからテイラーの和、2 乗をくり返す）
fn expm(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let times = |a: &[Vec<f64>], b: &[Vec<f64>]| -> Vec<Vec<f64>> { (0..n).map(|i| (0..n).map(|j| (0..n).map(|k| a[i][k] * b[k][j]).sum()).collect()).collect() };
    let size = a.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max);
    let halves = (size.max(1.0).log2().ceil() as i32 + 3).min(60);
    let small: Vec<Vec<f64>> = a.iter().map(|r| r.iter().map(|x| x * 2f64.powi(-halves)).collect()).collect();
    let unit: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    let (mut out, mut term) = (unit.clone(), unit);
    for k in 1..=16 {
        term = times(&term, &small).into_iter().map(|r| r.into_iter().map(|x| x / f64::from(k)).collect()).collect();
        out.iter_mut().zip(&term).for_each(|(o, t)| o.iter_mut().zip(t).for_each(|(o, t)| *o += t));
    }
    (0..halves).fold(out, |m, _| times(&m, &m))
}

type Square = [[f64; 2]; 2];

fn product(a: Square, b: Square) -> Square {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

fn evaluated(v: &Val, at: &dyn Fn(&str) -> Square) -> Option<Square> {
    let one = |s: f64| [[s, 0.0], [0.0, s]];
    let mut out = one(0.0);
    for w in &v.words {
        let mut m = one(w.by.0 as f64 / w.by.1 as f64);
        for s in &w.scalars {
            let c = match s {
                // 数の文字にも、整数を入れる
                Scalar::Letter(n) => at(n)[0][0],
                Scalar::Trace(f) => {
                    let m = evaluated(&Val { matrix: true, words: vec![Word { scalars: Vec::new(), factors: f.clone(), by: (1, 1) }] }, at)?;
                    m[0][0] + m[1][1]
                }
                Scalar::Det(v) => {
                    let m = evaluated(v, at)?;
                    m[0][0] * m[1][1] - m[0][1] * m[1][0]
                }
                Scalar::Inverse(v) => 1.0 / evaluated(v, at)?[0][0],
                Scalar::Call(n, v) => {
                    let x = evaluated(v, at)?[0][0];
                    match n.as_str() {
                        "ln" => x.ln(),
                        "exp" => x.exp(),
                        "sin" => x.sin(),
                        "cos" => x.cos(),
                        "sqrt" => x.sqrt(),
                        _ => return None,
                    }
                }
            };
            m = product(m, one(c));
        }
        for f in &w.factors {
            let mut b = match &f.base {
                Base::Letter(n) => at(n),
                Base::Sum(v) => evaluated(v, at)?,
                Base::Adj(v) => {
                    let m = evaluated(v, at)?;
                    [[m[1][1], -m[0][1]], [-m[1][0], m[0][0]]]
                }
                Base::Exp(v) => {
                    let m = expm(&evaluated(v, at)?.map(|r| r.to_vec()));
                    [[m[0][0], m[0][1]], [m[1][0], m[1][1]]]
                }
                // exp [A, H; 0, A] の右上
                Base::Frechet(a, h) => {
                    let (a, h) = (evaluated(a, at)?, evaluated(h, at)?);
                    let m = expm(&(0..4).map(|i| (0..4).map(|j| match (i / 2, j / 2) { (0, 1) => h[i % 2][j % 2], (1, 0) => 0.0, _ => a[i % 2][j % 2] }).collect()).collect::<Vec<_>>());
                    [[m[0][2], m[0][3]], [m[1][2], m[1][3]]]
                }
            };
            if f.turned {
                b = [[b[0][0], b[1][0]], [b[0][1], b[1][1]]];
            }
            if f.inverse {
                let d = b[0][0] * b[1][1] - b[0][1] * b[1][0];
                b = [[b[1][1] / d, -b[0][1] / d], [-b[1][0] / d, b[0][0] / d]];
            }
            m = product(m, b);
        }
        for i in 0..2 {
            for j in 0..2 {
                out[i][j] += m[i][j];
            }
        }
    }
    out.iter().flatten().all(|x| x.is_finite()).then_some(out)
}

fn letters_of(v: &Val, out: &mut Vec<(String, bool)>) {
    let mut put = |n: &str, m: bool| if !out.iter().any(|o| o.0 == n) { out.push((n.into(), m)) };
    let mut inner: Vec<&Val> = Vec::new();
    let mut lists: Vec<&[Factor]> = Vec::new();
    for w in &v.words {
        lists.push(&w.factors);
        for s in &w.scalars {
            match s {
                Scalar::Letter(n) => put(n, false),
                Scalar::Trace(f) => lists.push(f),
                Scalar::Det(v) | Scalar::Inverse(v) | Scalar::Call(_, v) => inner.push(v),
            }
        }
    }
    for f in lists.into_iter().flatten() {
        match &f.base {
            Base::Letter(n) => put(n, true),
            Base::Sum(v) | Base::Adj(v) | Base::Exp(v) => inner.push(v),
            Base::Frechet(a, h) => inner.extend([a, h]),
        }
    }
    inner.into_iter().for_each(|v| letters_of(v, out));
}

/// 差 `d` が 0 にならない、2 × 2 の整数の行列
fn counterexample(d: &Val) -> Option<String> {
    let mut letters = Vec::new();
    letters_of(d, &mut letters);
    letters.sort();
    let mut seed = 7u64;
    for round in 0..40 {
        let values: Vec<Square> = letters.iter().map(|_| std::array::from_fn(|_| std::array::from_fn(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let span = 3 + round / 10;
            ((seed >> 33) % (span + 1)) as f64 - if round < 5 { 0.0 } else { 1.0 }
        }))).collect();
        let at = |n: &str| letters.iter().position(|l| l.0 == n).map_or([[0.0; 2]; 2], |k| values[k]);
        let Some(m) = evaluated(d, &at) else { continue };
        let big = m.iter().flatten().fold(0.0f64, |a, x| a.max(x.abs()));
        if big > 1e-3 {
            let num = |v: f64| crate::critical::num_text(v);
            let text: Vec<String> = letters.iter().zip(&values).map(|((n, m), v)| {
                let n = crate::expand::screen_name(n);
                if *m { format!("{n} = [{}, {}; {}, {}]", num(v[0][0]), num(v[0][1]), num(v[1][0]), num(v[1][1])) } else { format!("{n} = {}", num(v[0][0])) }
            }).collect();
            return Some(format!("{} で左右が違います", text.join("、")));
        }
    }
    None
}
