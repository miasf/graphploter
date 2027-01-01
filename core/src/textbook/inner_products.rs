//! どの内積空間・どの有界作用素でも成り立つかを聞く、ノルムと内積の公式。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $\lVert x+y\rVert^2+\lVert x-y\rVert^2=2\lVert x\rVert^2+2\lVert y\rVert^2$・$\langle x+y,z\rangle=\langle x,z\rangle+\langle y,z\rangle$ | 文字どうしの内積 $\langle x,x\rangle,\langle x,y\rangle,\dots$ の多項式にして、同じ式か |
//! | $\lvert\langle x,y\rangle\rvert\le\lVert x\rVert\lVert y\rVert$・$\lVert x+y\rVert\le\lVert x\rVert+\lVert y\rVert$ | 三角不等式の形（[`triangle`]）か、$x=(p,0),\ y=(q,r)$ と置いた実数の文 |
//! | $\sum_n\lvert\langle x,e_n\rangle\rvert^2\le\lVert x\rVert^2$ | $e_n$ は正規直交列。$\lVert x\rVert^2$ は、この和と、残りのベクトルのノルムの 2 乗の和 |
//! | $(ST)^*=T^*S^*$・$\lVert T^*T\rVert=\lVert T\rVert^2$・$\lVert ST\rVert\le\lVert S\rVert\lVert T\rVert$ | [`super::operator_norms`] |
//!
//! 「偽」は、平面のベクトルを実際に入れて、両辺がはっきり違ったときだけ。実の内積空間と読む（共役・虚数単位を書いた行は複素）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::chance::poly::Poly;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{parse, BinOp, Expr};
use crate::views::set_of_sets::{bare, split};

/// 関係 1 つの両辺と記号（`≤`・`<`・`=`）。大なりは入れ替える
pub(super) fn relation(text: &str) -> Option<(String, char, String)> {
    let t = text.replace("<=", "≤").replace(">=", "≥");
    let signs = crate::views::set_of_sets::outside(&t, |c| "=<>≤≥≠≈".contains(c));
    let [(at, c)] = signs.as_slice() else { return None };
    let (l, r) = (t[..*at].trim().to_string(), t[at + c.len_utf8()..].trim().to_string());
    if l.is_empty() || r.is_empty() {
        return None;
    }
    match c {
        '=' | '≤' | '<' => Some((l, *c, r)),
        '≥' => Some((r, '≤', l)),
        '>' => Some((r, '<', l)),
        _ => None,
    }
}

/// いつもの判定の種類の文
pub(crate) fn plain_kind(text: &str, sheet: &Sheet) -> Option<String> {
    crate::expand::isolated(|| crate::judge::statement_row(text, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))
}

/// いつもの判定に渡した答え（真か偽か決まったときだけ）
pub(super) fn judged(text: &str, sheet: &Sheet) -> Option<bool> {
    let kind = plain_kind(text, sheet)?;
    if kind.starts_with("成り立つ（真）") {
        Some(true)
    } else {
        kind.starts_with("成り立たない（偽）").then_some(false)
    }
}

/// 値を決めるだけの行 $\mu(A)=3$・$\int f=2$
pub(super) fn premise() -> Option<String> {
    told("条件（値を決める行。下の行の前提に使います）".into())
}

pub(super) fn told(kind: String) -> Option<String> {
    Some(answer(Answer { kind, latex: String::new() }))
}

/// ベクトルと読む文字
pub(super) fn vector(n: &str) -> bool {
    matches!(n, "x" | "y" | "z" | "u" | "v" | "w" | "f" | "g" | "h" | "phi" | "varphi" | "psi" | "xi" | "eta") || n.starts_with("vec_")
}

/// 数と読む文字
fn scalar(n: &str) -> bool {
    matches!(n, "a" | "b" | "c" | "t" | "s" | "k" | "alpha" | "beta" | "gamma" | "lambda" | "mu" | "theta")
}

/// 文字の 1 次結合
pub(super) type Combo = BTreeMap<String, Poly>;

/// ノルム・内積の入った式
#[derive(Clone, Debug)]
enum Value {
    Num(Rat),
    Letter(String),
    Norm(Combo),
    Dot(Combo, Combo),
    /// $\sum_n\langle u,e_n\rangle\overline{\langle v,e_n\rangle}$
    Series(Combo, Combo),
    Add(Vec<Value>),
    Mul(Vec<Value>),
    Pow(Box<Value>, u32),
    Div(Box<Value>, Box<Value>),
    Abs(Box<Value>),
}

fn rational(v: f64) -> Option<Rat> {
    (v.is_finite() && v.fract() == 0.0 && v.abs() < 1e9).then(|| Rat::from(v as i64))
}

fn plain(e: &Expr) -> Option<Poly> {
    Some(match e {
        Expr::Num(v) => Poly::num(rational(*v)?),
        Expr::Var(n) if scalar(n) => Poly::var(n),
        Expr::Neg(a) => Poly::num(Rat::ZERO).sub(&plain(a)?),
        Expr::Bin(BinOp::Add, a, b) => plain(a)?.add(&plain(b)?),
        Expr::Bin(BinOp::Sub, a, b) => plain(a)?.sub(&plain(b)?),
        Expr::Bin(BinOp::Mul, a, b) => plain(a)?.mul(&plain(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => match &**b {
            Expr::Num(v) if *v != 0.0 => plain(a)?.scale(&(Rat::ONE / rational(*v)?)),
            _ => return None,
        },
        _ => return None,
    })
}

/// ベクトルの 1 次結合 $ax+y$
pub(super) fn combo(e: &Expr) -> Option<Combo> {
    let joined = |a: Combo, b: Combo, s: i64| {
        let mut out = a;
        for (n, p) in b {
            let old = out.remove(&n).unwrap_or_else(|| Poly::num(Rat::ZERO));
            let new = old.add(&p.scale(&Rat::from(s)));
            if !new.is_zero() {
                out.insert(n, new);
            }
        }
        out
    };
    Some(match e {
        Expr::Var(n) if vector(n) => BTreeMap::from([(n.clone(), Poly::num(Rat::ONE))]),
        Expr::Num(v) if *v == 0.0 => Combo::new(),
        Expr::Neg(a) => joined(Combo::new(), combo(a)?, -1),
        Expr::Bin(BinOp::Add, a, b) => joined(combo(a)?, combo(b)?, 1),
        Expr::Bin(BinOp::Sub, a, b) => joined(combo(a)?, combo(b)?, -1),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (k, v) = match (plain(a), plain(b)) {
                (Some(k), None) => (k, combo(b)?),
                (None, Some(k)) => (k, combo(a)?),
                _ => return None,
            };
            v.into_iter().map(|(n, p)| Some((n, p.mul(&k)?))).collect::<Option<_>>()?
        }
        Expr::Bin(BinOp::Div, a, b) => match &**b {
            Expr::Num(v) if *v != 0.0 => {
                let k = Rat::ONE / rational(*v)?;
                combo(a)?.into_iter().map(|(n, p)| (n, p.scale(&k))).collect_tree()
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// $\langle u,e_n\rangle$ の u（番号 `k`）
fn coefficient(e: &Expr, k: &str) -> Option<Combo> {
    match e {
        Expr::Call(Func::Abs | Func::Conj, v) => coefficient(v.first()?, k),
        Expr::Op { op, args } if op == "dot" => {
            let [a, b] = args.as_slice() else { return None };
            let base = |e: &Expr| matches!(e, Expr::Index { name, index } if matches!(name.as_str(), "e" | "phi" | "varphi" | "psi" | "u" | "v" | "w") && matches!(&**index, Expr::Var(n) if n == k)) || matches!(e, Expr::Var(n) if n.split_once('_').is_some_and(|(_, i)| i == k));
            if base(b) { combo(a) } else if base(a) { combo(b) } else { None }
        }
        _ => None,
    }
}

/// 矢印・太字のベクトルの 1 次結合か
fn arrows(e: &Expr) -> bool {
    combo(e).is_some_and(|c| !c.is_empty() && c.keys().all(|n| n.starts_with("vec_")))
}

fn value(e: &Expr) -> Option<Value> {
    Some(match e {
        Expr::Num(v) => Value::Num(rational(*v)?),
        Expr::Var(n) if scalar(n) => Value::Letter(n.clone()),
        Expr::Neg(a) => Value::Mul(vec![Value::Num(Rat::from(-1)), value(a)?]),
        Expr::Bin(BinOp::Add, a, b) => Value::Add(vec![value(a)?, value(b)?]),
        Expr::Bin(BinOp::Sub, a, b) => Value::Add(vec![value(a)?, Value::Mul(vec![Value::Num(Rat::from(-1)), value(b)?])]),
        // 矢印のベクトルの積 a·b は内積
        Expr::Bin(BinOp::Mul, a, b) if arrows(a) && arrows(b) => Value::Dot(combo(a)?, combo(b)?),
        Expr::Bin(BinOp::Mul, a, b) => Value::Mul(vec![value(a)?, value(b)?]),
        Expr::Bin(BinOp::Div, a, b) => Value::Div(Box::new(value(a)?), Box::new(value(b)?)),
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if (1.0..=6.0).contains(k) && k.fract() == 0.0 => Value::Pow(Box::new(value(a)?), *k as u32),
            _ => return None,
        },
        Expr::Call(Func::Abs, v) => Value::Abs(Box::new(value(v.first()?)?)),
        Expr::Call(Func::Conj, v) => match value(v.first()?)? {
            Value::Dot(a, b) => Value::Dot(b, a),
            _ => return None,
        },
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("norm", [v]) => Value::Norm(combo(v)?),
            ("lpnorm", [v, Expr::Num(k)]) if *k == 2.0 => Value::Norm(combo(v)?),
            ("dot", [a, b]) => Value::Dot(combo(a)?, combo(b)?),
            _ => return None,
        },
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let [_, to] = args.as_slice() else { return None };
            (to.infinity_sign() == Some(1)).then_some(())?;
            match &**body {
                Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k == 2.0) => {
                    let u = coefficient(a, var)?;
                    Value::Series(u.clone(), u)
                }
                Expr::Bin(BinOp::Mul, a, b) => Value::Series(coefficient(a, var)?, coefficient(b, var)?),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 内積 $\langle x,y\rangle$ の名前（実の内積なので、順によらない）
fn gram(a: &str, b: &str) -> String {
    if a <= b { format!("g {a} {b}") } else { format!("g {b} {a}") }
}

fn dot(a: &Combo, b: &Combo, name: &dyn Fn(&str, &str) -> String) -> Option<Poly> {
    let mut out = Poly::num(Rat::ZERO);
    for (x, p) in a {
        for (y, q) in b {
            out = out.add(&p.mul(q)?.mul(&Poly::var(&name(x, y)))?);
        }
    }
    Some(out)
}

/// 級数のある式の、残りのベクトルの内積
fn left_over(a: &str, b: &str) -> String {
    gram(a, b).replacen('g', "r", 1)
}

/// 内積の多項式。ノルムは 2 乗の形だけ
fn polynomial(v: &Value) -> Option<Poly> {
    Some(match v {
        Value::Num(r) => Poly::num(r.clone()),
        Value::Letter(n) => Poly::var(n),
        Value::Dot(a, b) => dot(a, b, &gram)?,
        Value::Series(a, b) => dot(a, b, &gram)?.sub(&dot(a, b, &left_over)?),
        Value::Norm(_) | Value::Abs(_) => return None,
        Value::Add(v) => v.iter().try_fold(Poly::num(Rat::ZERO), |s, x| Some(s.add(&polynomial(x)?)))?,
        Value::Mul(_) => {
            // ‖x‖‖x‖ も 2 乗
            let mut list = Vec::new();
            flat(v, &mut list);
            let (mut norms, mut out) = (Vec::<&Value>::new(), Poly::num(Rat::ONE));
            for f in list {
                match f {
                    Value::Norm(_) | Value::Abs(_) => norms.push(f),
                    _ => out = out.mul(&polynomial(f)?)?,
                }
            }
            norms.sort_by_cached_key(|n| format!("{n:?}"));
            for pair in norms.chunks(2) {
                let [a, b] = pair else { return None };
                if format!("{a:?}") != format!("{b:?}") {
                    return None;
                }
                out = out.mul(&polynomial(&Value::Pow(Box::new((*a).clone()), 2))?)?;
            }
            out
        }
        Value::Div(a, b) => match polynomial(b)? {
            p if p.letters().is_empty() && !p.is_zero() => polynomial(a)?.scale(&(Rat::ONE / p.eval(&|_| None)?)),
            _ => return None,
        },
        Value::Pow(a, k) => {
            let (base, k) = match &**a {
                Value::Norm(c) if k % 2 == 0 => (dot(c, c, &gram)?, k / 2),
                Value::Abs(x) if k % 2 == 0 => (polynomial(x)?, *k),
                x => (polynomial(x)?, *k),
            };
            (0..k).try_fold(Poly::num(Rat::ONE), |s, _| s.mul(&base))?
        }
    })
}

fn flat<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    if let Value::Mul(v) = v {
        v.iter().for_each(|x| flat(x, out));
    } else {
        out.push(v);
    }
}

fn letters(v: &Value, vectors: &mut Vec<String>, scalars: &mut Vec<String>, series: &mut bool) {
    let mut of = |c: &Combo| {
        for (n, p) in c {
            if !vectors.contains(n) {
                vectors.push(n.clone());
            }
            p.letters().into_iter().for_each(|s| scalars.push(s));
        }
    };
    match v {
        Value::Norm(c) => of(c),
        Value::Dot(a, b) => {
            of(a);
            of(b);
        }
        Value::Series(a, b) => {
            of(a);
            of(b);
            *series = true;
        }
        Value::Letter(n) => scalars.push(n.clone()),
        Value::Num(_) => {}
        Value::Add(v) | Value::Mul(v) => v.iter().for_each(|x| letters(x, vectors, scalars, series)),
        Value::Pow(a, _) | Value::Abs(a) => letters(a, vectors, scalars, series),
        Value::Div(a, b) => {
            letters(a, vectors, scalars, series);
            letters(b, vectors, scalars, series);
        }
    }
}

/// 平面のベクトルと数を入れた値
struct Point<'a> {
    vectors: &'a BTreeMap<String, [i64; 2]>,
    scalars: &'a BTreeMap<String, i64>,
    /// 正規直交列が、1 つ目の方向だけか（級数の値が小さくなる）
    short: bool,
}

impl Point<'_> {
    fn place(&self, c: &Combo) -> Option<[f64; 2]> {
        let mut out = [0.0; 2];
        for (n, p) in c {
            let k = p.eval(&|s| self.scalars.get(s).map(|v| Rat::from(*v)))?.to_f64().value();
            let v = self.vectors.get(n)?;
            out[0] += k * v[0] as f64;
            out[1] += k * v[1] as f64;
        }
        Some(out)
    }

    fn at(&self, v: &Value) -> Option<f64> {
        Some(match v {
            Value::Num(r) => r.to_f64().value(),
            Value::Letter(n) => *self.scalars.get(n)? as f64,
            Value::Norm(c) => self.place(c).map(|p| p[0].hypot(p[1]))?,
            Value::Dot(a, b) => {
                let (a, b) = (self.place(a)?, self.place(b)?);
                a[0] * b[0] + a[1] * b[1]
            }
            Value::Series(a, b) => {
                let (a, b) = (self.place(a)?, self.place(b)?);
                a[0] * b[0] + if self.short { 0.0 } else { a[1] * b[1] }
            }
            Value::Add(v) => v.iter().map(|x| self.at(x)).sum::<Option<f64>>()?,
            Value::Mul(v) => v.iter().map(|x| self.at(x)).product::<Option<f64>>()?,
            Value::Pow(a, k) => self.at(a)?.powi(*k as i32),
            Value::Div(a, b) => self.at(a)? / self.at(b)?,
            Value::Abs(a) => self.at(a)?.abs(),
        })
    }
}

/// 1 つの関係
pub(super) struct Claim {
    left: Value,
    sign: char,
    right: Value,
}

fn claim(text: &str) -> Option<Claim> {
    // 直交 a⟂b
    if let Some((a, b)) = text.split_once('⟂') {
        let one = |t: &str| combo(&parse(t).ok()?);
        return Some(Claim { left: Value::Dot(one(a)?, one(b)?), sign: '=', right: Value::Num(Rat::ZERO) });
    }
    let (l, sign, r) = relation(crate::views::set_of_sets::bare(text))?;
    let one = |t: &str| value(&parse(t).ok()?);
    // ベクトルの等式 x=0・x=y は ‖x−y‖=0
    if sign == '=' {
        if let (Some(a), Some(b)) = (combo(&parse(&l).ok()?), combo(&parse(&r).ok()?)) {
            let mut gap = a;
            for (n, p) in b {
                let old = gap.remove(&n).unwrap_or_else(|| Poly::num(Rat::ZERO)).sub(&p);
                if !old.is_zero() {
                    gap.insert(n, old);
                }
            }
            return Some(Claim { left: Value::Pow(Box::new(Value::Norm(gap)), 2), sign, right: Value::Num(Rat::ZERO) });
        }
    }
    // ‖v‖=c・‖v‖=√c は、両辺の 2 乗
    if sign == '=' {
        let size = |t: &str| match parse(t).ok()? {
            Expr::Num(v) if v >= 0.0 => rational(v).map(|v| v.clone() * v),
            Expr::Call(Func::Sqrt, v) => match v.first()? {
                Expr::Num(v) if *v >= 0.0 => rational(*v),
                _ => None,
            },
            _ => None,
        };
        for (v, c) in [(&l, &r), (&r, &l)] {
            if let (Some(Value::Norm(w)), Some(c)) = (one(v), size(c)) {
                return Some(Claim { left: Value::Pow(Box::new(Value::Norm(w)), 2), sign, right: Value::Num(c) });
            }
        }
    }
    Some(Claim { left: one(&l)?, sign, right: one(&r)? })
}

impl Claim {
    /// 点で成り立つか（丸めの差は見分けない）
    fn holds(&self, p: &Point) -> Option<bool> {
        let (l, r) = (p.at(&self.left)?, p.at(&self.right)?);
        if !l.is_finite() || !r.is_finite() {
            return None;
        }
        let slack = 1e-9 * (1.0 + l.abs().max(r.abs()));
        Some(match self.sign {
            '=' => (l - r).abs() <= slack,
            '<' => l < r - slack,
            _ => l <= r + slack,
        })
    }

    fn gap(&self) -> Option<Poly> {
        Some(polynomial(&self.right)?.sub(&polynomial(&self.left)?))
    }
}

/// 和の項（符号つき）
fn terms(v: &Value, sign: Rat, out: &mut Vec<(Rat, Value)>) {
    match v {
        Value::Add(v) => v.iter().for_each(|x| terms(x, sign.clone(), out)),
        Value::Mul(_) => {
            let mut list = Vec::new();
            flat(v, &mut list);
            let (mut k, mut rest) = (sign, Vec::new());
            for f in list {
                match f {
                    Value::Num(r) => k *= r.clone(),
                    Value::Div(a, b) if matches!((&**a, &**b), (Value::Num(_), Value::Num(_))) => {
                        if let (Value::Num(a), Value::Num(b)) = (&**a, &**b) {
                            k *= a.clone() / b.clone();
                        }
                    }
                    _ => rest.push(f.clone()),
                }
            }
            match rest.len() {
                0 => out.push((k, Value::Num(Rat::ONE))),
                1 if matches!(rest[0], Value::Add(_)) => terms(&rest[0], k, out),
                1 => out.push((k, rest.remove(0))),
                _ => out.push((k, Value::Mul(rest))),
            }
        }
        _ => out.push((sign, v.clone())),
    }
}

/// 三角不等式の形 $\lVert v_0\rVert\le\sum c_i\lVert v_i\rVert$（$v_0=\sum\pm c_iv_i$）か
pub(super) fn triangle(small: &Value2, big: &[Value2]) -> bool {
    let n = big.len();
    if n > 6 {
        return false;
    }
    // 各 v_i を −c, 0, +c 倍
    let mut state = vec![0u8; n];
    loop {
        let mut sum: Combo = Combo::new();
        for (s, (c, v)) in state.iter().zip(big) {
            let k = match s { 0 => continue, 1 => c.clone(), _ => -c.clone() };
            for (x, p) in v {
                let old = sum.remove(x).unwrap_or_else(|| Poly::num(Rat::ZERO));
                sum.insert(x.clone(), old.add(&p.scale(&k)));
            }
        }
        sum.retain(|_, p| !p.is_zero());
        let target: Combo = small.1.iter().map(|(x, p)| (x.clone(), p.scale(&small.0))).filter(|(_, p)| !p.is_zero()).collect_tree();
        if sum == target {
            return true;
        }
        let Some(k) = state.iter().position(|s| *s < 2) else { return false };
        state[..k].iter_mut().for_each(|s| *s = 0);
        state[k] += 1;
    }
}

/// 正の倍数と、ベクトル
pub(super) type Value2 = (Rat, Combo);

/// $\lVert ax\rVert=\lvert a\rvert\lVert x\rVert$ の、文字 1 つの倍数を外へ
fn pulled(v: &Value) -> Value {
    match v {
        Value::Norm(c) => {
            let single = |p: &Poly| (p.0.len() == 1).then(|| p.0.iter().next().map(|(k, r)| (k.clone(), r.clone()))).flatten();
            let keys: Vec<_> = c.values().map(single).collect();
            let Some(Some((key, _))) = keys.first().cloned() else { return v.clone() };
            if key.is_empty() || !keys.iter().all(|k| k.as_ref().is_some_and(|k| k.0 == key)) {
                return v.clone();
            }
            let inner: Combo = c.iter().zip(&keys).map(|((n, _), k)| (n.clone(), Poly::num(k.as_ref().map_or(Rat::ZERO, |k| k.1.clone())))).collect_tree();
            let mut out: Vec<Value> = key.iter().flat_map(|(n, k)| vec![Value::Abs(Box::new(Value::Letter(n.clone()))); *k as usize]).collect();
            out.push(Value::Norm(inner));
            Value::Mul(out)
        }
        Value::Add(v) => Value::Add(v.iter().map(pulled).collect()),
        Value::Mul(v) => Value::Mul(v.iter().map(pulled).collect()),
        Value::Pow(a, k) => Value::Pow(Box::new(pulled(a)), *k),
        Value::Abs(a) => Value::Abs(Box::new(pulled(a))),
        Value::Div(a, b) => Value::Div(Box::new(pulled(a)), Box::new(pulled(b))),
        _ => v.clone(),
    }
}

/// ノルムの 1 次の不等式 $\sum\pm\lVert\cdot\rVert\le\dots$ が、三角不等式から出るか
fn linear(c: &Claim) -> bool {
    let mut all = Vec::new();
    terms(&c.right, Rat::ONE, &mut all);
    terms(&c.left, Rat::from(-1), &mut all);
    // $\bigl|\lVert x\rVert-\lVert y\rVert\bigr|\le\dots$ は、2 つの向き
    if let Some(k) = all.iter().position(|(r, v)| *r < Rat::ZERO && matches!(v, Value::Abs(_))) {
        let (r, v) = all.remove(k);
        let Value::Abs(inner) = v else { return false };
        return [1, -1].iter().all(|s| {
            let mut one = all.clone();
            terms(&inner, r.clone() * Rat::from(*s), &mut one);
            norms(&one)
        });
    }
    norms(&all)
}

fn norms(all: &[(Rat, Value)]) -> bool {
    let (mut small, mut big) = (Vec::new(), Vec::new());
    for (r, v) in all {
        let Value::Norm(c) = v else { return false };
        if *r < Rat::ZERO { small.push((-r.clone(), c.clone())) } else { big.push((r.clone(), c.clone())) }
    }
    small.is_empty() || small.len() == 1 && triangle(&small[0], &big)
}

/// $x=(p,0),\ y=(q,r)$ と置いた、実数の文
fn coordinates(c: &[&Claim], vectors: &[String], scalars: &[String], sheet: &Sheet) -> Option<bool> {
    const NAMES: [&str; 3] = ["p", "q", "r"];
    if vectors.len() > 2 || scalars.iter().any(|s| matches!(s.as_str(), "k" | "s")) {
        return None;
    }
    let place: Vec<[Option<&str>; 2]> = [[Some(NAMES[0]), None], [Some(NAMES[1]), Some(NAMES[2])]].into_iter().take(vectors.len()).collect();
    let part = |v: &Combo, k: usize| -> String {
        let t: Vec<String> = v.iter().filter_map(|(n, p)| {
            let at = place[vectors.iter().position(|m| m == n)?][k]?;
            Some(format!("({})*{at}", p.0.iter().map(|(key, r)| format!("({r}){}", key.iter().map(|(n, k)| format!("*{}^({k})", crate::views::written(n))).collect::<String>())).collect::<Vec<_>>().join("+")))
        }).collect();
        if t.is_empty() { "0".into() } else { format!("({})", t.join("+")) }
    };
    fn text(v: &Value, part: &dyn Fn(&Combo, usize) -> String) -> Option<String> {
        let all = |v: &[Value], by: &str| Some(format!("({})", v.iter().map(|x| text(x, part)).collect::<Option<Vec<_>>>()?.join(by)));
        Some(match v {
            Value::Num(r) => format!("({r})"),
            Value::Letter(n) => crate::views::written(n),
            Value::Norm(c) if part(c, 1) == "0" => format!("abs({})", part(c, 0)),
            Value::Norm(c) => format!("sqrt(({})^(2)+({})^(2))", part(c, 0), part(c, 1)),
            Value::Dot(a, b) => format!("({}*{}+{}*{})", part(a, 0), part(b, 0), part(a, 1), part(b, 1)),
            Value::Series(..) => return None,
            Value::Add(v) => all(v, "+")?,
            Value::Mul(v) => all(v, "*")?,
            Value::Pow(a, 2) if matches!(&**a, Value::Norm(_)) => {
                let Value::Norm(c) = &**a else { return None };
                format!("(({})^(2)+({})^(2))", part(c, 0), part(c, 1))
            }
            Value::Pow(a, k) => format!("({})^({k})", text(a, part)?),
            Value::Div(a, b) => format!("(({})/({}))", text(a, part)?, text(b, part)?),
            Value::Abs(a) => format!("abs({})", text(a, part)?),
        })
    }
    let one = |c: &Claim| Some(format!("({}{}{})", text(&c.left, &part)?, if c.sign == '≤' { "<=".to_string() } else { c.sign.to_string() }, text(&c.right, &part)?));
    let all: Vec<String> = c.iter().map(|c| one(c)).collect::<Option<_>>()?;
    let (last, given) = all.split_last()?;
    let body = if given.is_empty() { last.clone() } else { format!("{}⇒{last}", given.join("∧")) };
    let count = if vectors.len() == 2 { 3 } else { 1 };
    let heads: String = NAMES[..count].iter().map(|n| n.to_string()).chain(scalars.iter().map(|n| crate::views::written(n))).map(|n| format!("@forall({n}∈ℝ) ")).collect();
    judged(&format!("{heads}({body})"), sheet)
}

/// 積と大きさの不等式 $\lvert\langle u,v\rangle\rvert^k\le\lVert u\rVert^k\lVert v\rVert^k$ を、コーシー・シュワルツの不等式で
fn schwarz(c: &Claim) -> bool {
    // 両辺の 2 乗の差がグラム行列式 ⟨u,u⟩⟨v,v⟩−⟨u,v⟩² の正の倍数
    let square = |v: &Value| -> Option<Poly> {
        polynomial(v).or_else(|| polynomial(&Value::Pow(Box::new(v.clone()), 2)).or_else(|| {
            let mut list = Vec::new();
            flat(v, &mut list);
            list.iter().try_fold(Poly::num(Rat::ONE), |s, f| s.mul(&polynomial(&Value::Pow(Box::new((*f).clone()), 2))?))
        }))
    };
    let degree = |p: &Poly| p.0.keys().map(|k| k.iter().filter(|(n, _)| n.starts_with("g ")).map(|(_, e)| *e).sum::<u32>()).max().unwrap_or(0);
    let (Some(mut l), Some(mut r)) = (square(&c.left), square(&c.right)) else { return false };
    if polynomial(&c.left).is_some() != polynomial(&c.right).is_some() {
        // 片側だけ 2 乗してある
        if polynomial(&c.left).is_some() {
            l = match l.mul(&l) { Some(p) => p, None => return false };
        } else {
            r = match r.mul(&r) { Some(p) => p, None => return false };
        }
    }
    if degree(&l) != 2 || degree(&r) != 2 {
        return false;
    }
    let gap = r.sub(&l);
    let names: Vec<String> = gap.letters().into_iter().filter_map(|n| n.strip_prefix("g ").map(String::from)).flat_map(|n| n.split(' ').map(String::from).collect::<Vec<_>>()).collect();
    for a in &names {
        for b in names.iter().filter(|b| *b > a) {
            let det = match (Poly::var(&gram(a, a)).mul(&Poly::var(&gram(b, b))), Poly::var(&gram(a, b)).mul(&Poly::var(&gram(a, b)))) {
                (Some(p), Some(q)) => p.sub(&q),
                _ => return false,
            };
            let key = det.0.keys().next().cloned();
            let (Some(c), Some(d)) = (key.as_ref().and_then(|k| gap.0.get(k)), key.as_ref().and_then(|k| det.0.get(k))) else { continue };
            let k = c.clone() / d.clone();
            if k > Rat::ZERO && gap.sub(&det.scale(&k)).is_zero() {
                return true;
            }
        }
    }
    gap.is_zero()
}

/// 成分を決めた行 $x=(1,2)$ があるとき、$\lVert x+y\rVert$・$\langle x,y\rangle$ を成分の式に
pub(super) fn components(t: &str, sheet: &Sheet) -> Option<String> {
    let rows: Vec<(String, Vec<String>)> = sheet.lines.iter().filter(|l| l.trim() != t).filter_map(|l| {
        let (h, r) = l.split_once('=')?;
        let inner = r.trim().strip_prefix('(')?.strip_suffix(')')?;
        let parts = split(inner, |c| c == ',');
        // 実数の成分だけ（3+4i は、複素数のベクトルの今までの道で）
        let plain = |p: &&str| !p.replace("sqrt", "").replace("pi", "").contains(|c: char| c.is_alphabetic());
        (vector(h.trim()) && parts.len() > 1 && parts.iter().all(plain)).then(|| (h.trim().to_string(), parts.iter().map(|p| p.trim().to_string()).collect()))
    }).collect();
    if rows.is_empty() || rows.iter().any(|r| r.1.len() != rows[0].1.len()) {
        return None;
    }
    let parts = |c: &Combo| -> Option<Vec<String>> {
        (0..rows[0].1.len()).map(|k| {
            let terms: Vec<String> = c.iter().map(|(n, p)| {
                let v = &rows.iter().find(|r| r.0 == *n)?.1[k];
                let c = p.letters().is_empty().then(|| p.eval(&|_| None)).flatten()?;
                Some(format!("({c})*({v})"))
            }).collect::<Option<_>>()?;
            Some(if terms.is_empty() { "0".into() } else { terms.join("+") })
        }).collect()
    };
    let (mut out, mut at, mut hit) = (String::new(), 0, false);
    while at < t.len() {
        let rest = &t[at..];
        let head = ["@norm(", "@lpnorm(", "@dot("].into_iter().find(|h| rest.starts_with(h));
        let Some(h) = head else {
            let c = rest.chars().next()?;
            out.push(c);
            at += c.len_utf8();
            continue;
        };
        let open = h.len() - 1;
        let end = crate::views::set_of_sets::matching(&rest[open..])? + open;
        let mut inner = split(&rest[open + 1..end], |c| c == ',');
        // ‖x‖_p・‖x‖_∞ の p
        let power = (h == "@lpnorm(" && inner.len() == 2).then(|| inner.pop()).flatten().map(|p| bare(p).trim().to_string());
        let args: Vec<Vec<String>> = inner.into_iter().map(|a| parts(&combo(&parse(a).ok()?)?)).collect::<Option<_>>()?;
        out += &match (h, args.as_slice()) {
            ("@norm(", [a]) => format!("sqrt({})", a.iter().map(|x| format!("({x})^(2)")).collect::<Vec<_>>().join("+")),
            ("@lpnorm(", [a]) => {
                let sizes: Vec<String> = a.iter().map(|x| format!("abs({x})")).collect();
                match power?.as_str() {
                    "∞" => format!("max({})", sizes.join(",")),
                    "1" => format!("({})", sizes.join("+")),
                    "2" => format!("sqrt({})", a.iter().map(|x| format!("({x})^(2)")).collect::<Vec<_>>().join("+")),
                    p if p.parse::<f64>().is_ok_and(|p| p >= 1.0) => format!("({})^((1)/({p}))", sizes.iter().map(|x| format!("{x}^({p})")).collect::<Vec<_>>().join("+")),
                    _ => return None,
                }
            }
            ("@dot(", [a, b]) => format!("({})", a.iter().zip(b).map(|(x, y)| format!("({x})*({y})")).collect::<Vec<_>>().join("+")),
            _ => return None,
        };
        hit = true;
        at += end + 1;
    }
    for r in &rows {
        crate::derivatives::remember(vec![r.0.clone()]);
    }
    hit.then_some(out)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    // 条件の行 |a|=2・a·b=0 のあるときだけ（1 行だけなら、今までの道が答える）
    if t.contains("abs(") && t.contains("vec_") && sheet.lines.iter().any(|l| l.trim() != t && l.contains("vec_")) {
        // 点の座標・始点と終点の関係・条件の連立は、ベクトルの段のほうが正確に読む
        if let Some(out) = super::vector_rules::read(line, sheet, notes)? {
            return Ok(Some(out));
        }
        let lines: Vec<String> = sheet.lines.iter().map(|l| sized(l)).collect();
        let own = sized(t);
        if own != t && !own.contains(['∈', '⦃', '⟦', '[', ';', '⊛', '∣']) && !own.contains("@forall") && !own.contains("@exists") {
            return Ok(decided(&own, &Sheet::new(sheet.params, &lines, &[]), notes));
        }
    }
    if !["@norm(", "@dot(", "@lpnorm(", "^(∗)"].iter().any(|w| t.contains(w)) || t.contains(['∈', '⦃', '⟦', '∀', '∃', '[', ';', '⊛', '∣']) || t.contains("@forall") || t.contains("@exists") || t.contains("{hat_") {
        return Ok(None);
    }
    if let Some(t) = components(t, sheet) {
        notes.push("ベクトルの成分を入れました".into());
        return Ok(Some(t));
    }
    Ok(super::operator_norms::read(t, sheet).or_else(|| decided(t, sheet, notes)))
}

/// 矢印のベクトルの大きさ $|\vec a+\vec b|$ を $\lVert\vec a+\vec b\rVert$ に
fn sized(t: &str) -> String {
    let mut out = t.to_string();
    let mut from = 0;
    while let Some(k) = out[from..].find("abs(").map(|k| k + from) {
        let Some(end) = crate::views::set_of_sets::matching(&out[k + 3..]) else { break };
        from = k + 4;
        if out[k + 4..k + 3 + end].contains("vec_") && parse(&out[k + 4..k + 3 + end]).is_ok_and(|e| arrows(&e)) {
            out.replace_range(k..k + 4, "@norm(");
            from = k + 6;
        }
    }
    out
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 正規直交列 e_n の e は、自然対数の底でない
    let named = t.replace("e_(", "phi_(");
    let t = if t.contains("phi") { t } else { named.as_str() };
    let parts = split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [p, c] => (split(p, |c| c == ',' || c == '∧'), *c),
        _ => return None,
    };
    let claims = claim(last)?;
    let (mut vectors, mut scalars, mut series) = (Vec::new(), Vec::new(), false);
    letters(&claims.left, &mut vectors, &mut scalars, &mut series);
    letters(&claims.right, &mut vectors, &mut scalars, &mut series);
    // 決めたベクトル・関数・内積の行があれば、その値で読む
    // 片側だけにベクトルのある ‖x‖≤1・⟨x,y⟩=0 は、条件（図になる行もある）。⟨x,x⟩≥0 のように言えるときだけ答える
    let one_sided = {
        let on = |v: &Value| {
            let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), false);
            letters(v, &mut a, &mut b, &mut c);
            !a.is_empty()
        };
        on(&claims.left) != on(&claims.right)
    };
    let defined = |n: &String| crate::derivatives::taken(sheet, n) || sheet.params.contains_key(n);
    if vectors.is_empty() || vectors.len() > 4 || vectors.iter().chain(&scalars).any(defined) || sheet.lines.iter().any(|l| l.trim() != t && l.contains('=') && (l.trim().starts_with("@dot(") || l.trim().starts_with("@norm(")) && l.contains("@int")) {
        return None;
    }
    let mut given: Vec<Claim> = given.into_iter().map(claim).collect::<Option<_>>()?;
    // 上の行の条件 ⟨x,y⟩=0・‖x‖=1
    let mut above = 0;
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    // ‖u‖=‖v‖=1 は ‖u‖=‖v‖ と ‖v‖=1
    let lines: Vec<String> = sheet.lines[..end].iter().flat_map(|l| {
        let sides = split(l, |c| c == '=');
        if sides.len() > 2 && !l.contains(['<', '>', '≤', '≥', '≠']) { sides.windows(2).map(|w| format!("{}={}", w[0], w[1])).collect() } else { vec![l.clone()] }
    }).collect();
    // この段で読めない条件の行（$\vec a\times\vec b=\vec0$）。条件を満たさない反例で「偽」と言わない
    let mut unread = false;
    for l in &lines {
        let Some(c) = ["@norm(", "@dot(", "@lpnorm(", "vec_", "⟂"].iter().any(|w| l.contains(w)).then(|| claim(l)).flatten() else {
            unread |= l.contains(['=', '≠', '<', '>', '≤', '≥', '⟂', '∥']) && !l.contains(['∈', '⦃']) && vectors.iter().any(|n| crate::generic::uses(l, n));
            continue;
        };
        let (mut v, mut s, mut more) = (Vec::new(), Vec::new(), false);
        letters(&c.left, &mut v, &mut s, &mut more);
        letters(&c.right, &mut v, &mut s, &mut more);
        if v.iter().any(|n| vectors.contains(n)) && !more && !(v.iter().chain(&s).any(defined)) {
            v.into_iter().for_each(|n| if !vectors.contains(&n) { vectors.push(n) });
            given.push(c);
            above += 1;
        }
    }
    for c in &given {
        letters(&c.left, &mut vectors, &mut scalars, &mut series);
        letters(&c.right, &mut vectors, &mut scalars, &mut series);
    }
    vectors.sort();
    scalars.sort();
    scalars.dedup();
    if above > 0 {
        notes.push("上の行を条件にしました".into());
    }
    let shown = |v: &[String]| v.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    let whose = format!("どの内積空間の、どの {} でも{}", shown(&vectors), if scalars.is_empty() { String::new() } else { format!("（{} は数）", shown(&scalars)) });
    let complex = t.contains("conj(");
    let space = if complex { String::new() } else { "（実の内積で計算しました）".to_string() };
    let base = if series { format!("（{{eₙ}} は正規直交列{}）", if claims.sign == '=' { "" } else { "。ベッセルの不等式" }) } else { String::new() };

    // ⟨x,x⟩ ≥ 0
    if one_sided && given.is_empty() && !series {
        // ‖u‖=1・‖f‖₂=1 の行は、下の行の前提（x, y, z は図の座標でもあるので、図のまま）
        let number = [&claims.left, &claims.right].iter().any(|v| matches!(v, Value::Num(_)));
        let plane = vectors.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z"));
        if number && claims.gap().is_none_or(|g| g.letters().len() == 1) && !(plane && !t.contains("@lpnorm(")) && !matches!((&claims.left, &claims.right), (_, Value::Num(c)) | (Value::Num(c), _) if *c < Rat::ZERO) && !(claims.sign == '≤' && matches!(&claims.left, Value::Num(c) if *c <= Rat::ZERO)) {
            return premise();
        }
        let squares = claims.gap().is_some_and(|g| !g.is_zero() && g.0.iter().all(|(k, c)| *c > Rat::ZERO && k.len() == 1 && k.iter().all(|(n, e)| *e == 1 && n.strip_prefix("g ").and_then(|n| n.split_once(' ')).is_some_and(|(a, b)| a == b))));
        return if claims.sign == '≤' && squares && t.contains("@dot(") { told(format!("成り立つ（真）。{whose}")) } else { None };
    }
    // 等式: 内積の多項式として同じか
    let whole = series.then(|| claims.gap()).flatten();
    if let Some(gap) = &whole {
        let only = |p: &Poly| p.letters().iter().all(|n| n.starts_with("r "));
        if claims.sign == '=' && !gap.is_zero() && only(gap) {
            return told(format!("{{eₙ}} が完全正規直交系のとき成り立つ（真）。{whose}（パーセバルの等式。完全でない正規直交列では、左右の差が残ります）"));
        }
        // 残りのベクトルのノルムの 2 乗は 0 以上
        let squares = gap.0.iter().all(|(k, c)| *c >= Rat::ZERO && k.len() == 1 && k.iter().all(|(n, e)| *e == 1 && n.strip_prefix("r ").and_then(|n| n.split_once(' ')).is_some_and(|(a, b)| a == b)));
        if claims.sign == '≤' && squares {
            return told(format!("成り立つ（真）。{whose}{base}"));
        }
    }
    let gap = claims.gap();
    let facts: Option<Vec<Poly>> = given.iter().map(|c| (c.sign == '=').then(|| c.gap()).flatten()).collect();
    if let (Some(gap), Some(facts)) = (&gap, &facts) {
        let mut rest = gap.clone();
        // 条件の 1 次の文字 ⟨x,y⟩ を消す
        for f in facts {
            let single = f.0.iter().find(|(k, _)| k.len() == 1 && k.iter().all(|(n, e)| *e == 1 && n.starts_with("g ")) && f.0.keys().filter(|o| o.contains_key(k.keys().next().map_or("", |s| s.as_str()))).count() == 1);
            let Some((k, c)) = single else { continue };
            let name = k.keys().next()?.clone();
            let by = f.sub(&Poly(BTreeMap::from([(k.clone(), c.clone())]))).scale(&(Rat::from(-1) / c.clone()));
            rest = rest.put(&|n| (n == name).then(|| by.clone()))?;
        }
        if rest.is_zero() && matches!(claims.sign, '=' | '≤') {
            return told(format!("成り立つ（真）。{whose}{space}{base}"));
        }
        // 条件で決まる値と違う: ‖a‖=2・‖b‖=3・a·b=0 の下の ‖a+b‖=5
        let fixed = rest.letters().is_empty().then(|| rest.eval(&|_| None)).flatten();
        if claims.sign == '=' && vectors.len() == 2 && fixed.is_some_and(|v| v != Rat::ZERO) {
            let value = |a: &str, b: &str| facts.iter().find_map(|f| {
                let c = f.0.iter().find(|(k, _)| k.len() == 1 && (k.contains_key(&format!("g {a} {b}")) || k.contains_key(&format!("g {b} {a}"))) && k.values().all(|e| *e == 1))?.1.clone();
                let plain = f.0.iter().find(|(k, _)| k.is_empty()).map_or(Rat::ZERO, |p| p.1.clone());
                (f.0.keys().filter(|k| !k.is_empty()).count() == 1).then(|| -plain / c)
            });
            let (a, b) = (&vectors[0], &vectors[1]);
            if let (Some(p), Some(q), Some(r)) = (value(a, a), value(b, b), value(a, b)) {
                // そういうベクトルが実際にある
                if p >= Rat::ZERO && q >= Rat::ZERO && r.clone() * r <= p * q {
                    return told(format!("成り立たない（偽）。条件から決まる値と違います{space}"));
                }
            }
        }
    }
    // 反例: 平面のベクトル（長さを決めた条件 ‖v‖=3 の長さのものも）
    let mut pool: Vec<[i64; 2]> = vec![[1, 0], [1, 1], [0, 1], [2, 1], [-1, 2], [1, -2], [0, 0]];
    for c in &given {
        let size = match (&c.left, &c.right) {
            (Value::Norm(_), Value::Num(r)) => r.to_f64().value(),
            // ‖v‖=3 は ‖v‖²=9 にしてある
            (Value::Pow(n, 2), Value::Num(r)) if matches!(&**n, Value::Norm(_)) => r.to_f64().value().sqrt(),
            _ => continue,
        };
        {
            let v = size;
            if v.fract() == 0.0 && (2.0..=20.0).contains(&v) {
                let n = v as i64;
                [[n, 0], [0, n], [-n, 0]].into_iter().for_each(|p| if !pool.contains(&p) { pool.push(p) });
            }
        }
    }
    let numbers = [2, -1, 1, 3, 0];
    let total = pool.len().pow(vectors.len() as u32) * numbers.len().pow(scalars.len().min(3) as u32);
    if scalars.len() > 3 {
        return None;
    }
    let chosen = |k: usize| {
        let mut rest = k;
        let mut pick = |n: usize| {
            let d = rest % n;
            rest /= n;
            d
        };
        let v: BTreeMap<String, [i64; 2]> = vectors.iter().map(|n| (n.clone(), pool[pick(pool.len())])).collect_tree();
        let s: BTreeMap<String, i64> = scalars.iter().map(|n| (n.clone(), numbers[pick(numbers.len())])).collect_tree();
        (v, s)
    };
    let mut met = given.is_empty();
    for k in 0..total.min(60_000) {
        let (v, s) = chosen(k);
        let p = Point { vectors: &v, scalars: &s, short: k % 2 == 1 };
        if !given.iter().all(|c| c.holds(&p) == Some(true)) {
            continue;
        }
        met = true;
        // 等号の分かれ目の「<」は、0 でない組で
        if claims.holds(&p) == Some(false) {
            if unread || one_sided && given.is_empty() {
                return None;
            }
            let point = v.iter().map(|(n, c)| format!("{} = ({}, {})", crate::expand::screen_name(n), c[0], c[1])).chain(s.iter().map(|(n, c)| format!("{} = {c}", crate::expand::screen_name(n)))).collect::<Vec<_>>().join("、");
            // 値だけを聞く行 ⟨u,v⟩=0 の値が、上の行だけでは決まらない
            let number = [&claims.left, &claims.right].iter().any(|v| matches!(v, Value::Num(_)));
            if one_sided && number && claims.sign == '=' && !series && (0..total.min(60_000)).any(|k| {
                let (v, s) = chosen(k);
                let p = Point { vectors: &v, scalars: &s, short: false };
                given.iter().all(|c| c.holds(&p) == Some(true)) && claims.holds(&p) == Some(true)
            }) {
                return told(format!("上の行だけからは決まりません（値の違う例: {point}）"));
            }
            let (l, r) = (p.at(&claims.left)?, p.at(&claims.right)?);
            let num = crate::critical::num_text;
            let orth = if series { if p.short { "、{eₙ} が (1, 0) だけ" } else { "、{eₙ} が (1, 0), (0, 1)" } } else { "" };
            // ≥ で書いた行は、左右を入れ替えてある
            let (l, r) = if t.contains(">=") || t.contains(['≥', '>']) && !t.contains('≤') { (r, l) } else { (l, r) };
            return told(format!("一般には成り立たない（偽）。反例: {point}{orth} のとき、左辺 {}・右辺 {}", num(l), num(r)));
        }
    }
    if !met && !given.is_empty() {
        return told("真か偽か、この方法では決められません（条件を満たす例を、平面のベクトルで見つけられません）".into());
    }
    if !met || one_sided && given.is_empty() {
        return None;
    }
    let free = Claim { left: pulled(&claims.left), sign: claims.sign, right: pulled(&claims.right) };
    if given.is_empty() && !series {
        if claims.sign == '≤' && linear(&claims) {
            return told(format!("成り立つ（真）。{whose}（三角不等式）"));
        }
        if claims.sign == '≤' && schwarz(&claims) {
            return told(format!("成り立つ（真）。{whose}（コーシー・シュワルツの不等式）"));
        }
        // ‖ax‖=|a|‖x‖
        if claims.sign == '=' {
            let sorted = |v: &Value| {
                let mut l = Vec::new();
                flat(v, &mut l);
                let mut l: Vec<String> = l.iter().map(|x| format!("{x:?}")).collect();
                l.sort();
                l
            };
            if sorted(&free.left) == sorted(&free.right) {
                return told(format!("成り立つ（真）。{whose}"));
            }
        }
    }
    if !series {
        let all: Vec<&Claim> = given.iter().chain([&claims]).collect();
        if coordinates(&all, &vectors, &scalars, sheet) == Some(true) {
            return told(format!("成り立つ（真）。{whose}{space}"));
        }
    }
    told("真か偽か、この方法では決められません（平面のベクトルで試した限り、反例は見つかりません）".into())
}
