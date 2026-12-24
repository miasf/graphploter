//! 性質の行の式を、成分ごとの多項式にする（文書 35 の DT3）。写像の値 `D(引数)` は、係数 $T$ を置いた $\sum T_{ij}u_iv_j$。
//!
//! 変数の番号は 3 つに分ける: 係数 T（0〜）・決まっていない定数（[`ATOM`]〜。スライダー・π・名前だけの定数）・動く文字の成分（[`LETTER`]〜）

use std::cell::RefCell;
use std::collections::BTreeMap;

use fieldnum::multilinear::{Poly, Rat};

use super::Sheet;
use crate::parser::{BinOp, Constant, Expr};

pub(super) const ATOM: u32 = 1 << 24;
pub(super) const LETTER: u32 = 1 << 25;

/// 値の形
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Shape {
    Num,
    Vec(usize),
    /// 正方行列
    Mat(usize),
}

impl Shape {
    pub fn size(self) -> usize {
        match self {
            Shape::Num => 1,
            Shape::Vec(n) => n,
            Shape::Mat(n) => n * n,
        }
    }

    /// 基本のベクトル e_k・単位行列の大きさ
    pub fn dim(self) -> usize {
        match self {
            Shape::Num => 1,
            Shape::Vec(n) | Shape::Mat(n) => n,
        }
    }

    pub fn latex(self) -> String {
        match self {
            Shape::Num => "\\mathbb{R}".into(),
            Shape::Vec(n) => format!("\\mathbb{{R}}^{n}"),
            Shape::Mat(n) => format!("\\mathbb{{R}}^{{{n}\\times {n}}}"),
        }
    }
}

/// 式の値: 形と、成分の式（行列は行の順）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Value {
    pub shape: Shape,
    pub items: Vec<Poly>,
}

impl Value {
    fn num(p: Poly) -> Value {
        Value { shape: Shape::Num, items: vec![p] }
    }

    fn is_zero(&self) -> bool {
        self.items.iter().all(Poly::is_zero)
    }

    fn each(&self, f: impl Fn(&Poly) -> Option<Poly>) -> Result<Value, Halt> {
        Ok(Value { shape: self.shape, items: self.items.iter().map(f).collect::<Option<_>>().ok_or(Halt::Big)? })
    }

    /// 0 を、どの形の 0 とも見て、形をそろえる
    fn fit(self, shape: Shape) -> Result<Value, Halt> {
        if self.shape == shape {
            Ok(self)
        } else if self.shape == Shape::Num && self.is_zero() {
            Ok(Value { shape, items: vec![Poly::zero(); shape.size()] })
        } else {
            Err(Halt::Cannot("成分の数がそろっていません".into()))
        }
    }

    fn plus(self, o: Value, minus: bool) -> Result<Value, Halt> {
        let shape = if self.shape == Shape::Num && self.is_zero() { o.shape } else { self.shape };
        let (a, b) = (self.fit(shape)?, o.fit(shape)?);
        let items = a.items.iter().zip(&b.items).map(|(p, q)| if minus { p.sub(q) } else { p.add(q) }).collect::<Option<_>>().ok_or(Halt::Big)?;
        Ok(Value { shape, items })
    }

    fn times(self, o: Value) -> Result<Value, Halt> {
        let sum = |parts: &mut dyn Iterator<Item = (&Poly, &Poly)>| parts.map(|(p, q)| p.mul(q)).collect::<Option<Vec<_>>>().and_then(|v| v.iter().try_fold(Poly::zero(), |s, p| s.add(p))).ok_or(Halt::Big);
        match (self.shape, o.shape) {
            (Shape::Num, _) => o.each(|p| p.mul(&self.items[0])),
            (_, Shape::Num) => self.each(|p| p.mul(&o.items[0])),
            (Shape::Mat(n), Shape::Vec(m)) if n == m => {
                let items = (0..n).map(|i| sum(&mut (0..n).map(|k| (&self.items[i * n + k], &o.items[k])))).collect::<Result<_, _>>()?;
                Ok(Value { shape: o.shape, items })
            }
            (Shape::Mat(n), Shape::Mat(m)) if n == m => {
                let items = (0..n * n).map(|c| sum(&mut (0..n).map(|k| (&self.items[c / n * n + k], &o.items[k * n + c % n])))).collect::<Result<_, _>>()?;
                Ok(Value { shape: o.shape, items })
            }
            _ => Err(Halt::Cannot("この積は、成分の数がそろっていません".into())),
        }
    }

    pub fn minus(self, o: Value) -> Result<Value, Halt> {
        self.plus(o, true)
    }
}

/// 読めなかった理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Halt {
    /// 有理数の桁・項の数があふれた
    Big,
    Cannot(String),
}

impl Halt {
    pub fn text(&self) -> String {
        match self {
            Halt::Big => "数か式が大きすぎて、正確に計算できません".into(),
            Halt::Cannot(s) => s.clone(),
        }
    }
}

/// 写像 1 つを読むときの決めごと
pub(super) struct Ctx<'a> {
    pub sheet: &'a Sheet<'a>,
    pub name: &'a str,
    /// 引数の形
    pub takes: Vec<Shape>,
    pub gives: Shape,
    /// 係数 T の値（まだ決めていなければ None: 係数の変数のまま）
    pub values: Option<Vec<Poly>>,
    /// スライダーを今の値で読むか（引数の中のスライダーは、係数に掛かるので文字のままでは解けない）
    pub numeric: bool,
    /// 決まっていない定数の名前（[`ATOM`] からの番号の順）
    atoms: RefCell<Vec<String>>,
}

/// 動く文字の値
pub(super) type Env = BTreeMap<String, Value>;

/// 名前が基本のベクトル $e_1$・$\mathbf e_1$ の形なら、その番号
pub(super) fn unit(name: &str) -> Option<usize> {
    let d = name.strip_prefix("vec_e").or_else(|| name.strip_prefix('e'))?;
    let d = d.trim_start_matches('_');
    d.parse::<usize>().ok().filter(|k| (1..=99).contains(k))
}

/// 名前が単位行列 $I$・$I_n$ の形か
pub(super) fn identity(name: &str) -> Option<Option<usize>> {
    let d = name.strip_prefix('I')?.trim_start_matches('_');
    if d.is_empty() { Some(None) } else { d.parse::<usize>().ok().map(Some) }
}

/// 文字 `u` の成分 $u_1$ の名前 `u1` なら、その番号
pub(super) fn component(name: &str, letter: &str) -> Option<usize> {
    name.strip_prefix(letter)?.trim_start_matches('_').parse::<usize>().ok().filter(|k| *k >= 1)
}

const TERMS: usize = 60_000;

impl<'a> Ctx<'a> {
    pub fn new(sheet: &'a Sheet<'a>, name: &'a str, takes: Vec<Shape>, gives: Shape) -> Ctx<'a> {
        Ctx { sheet, name, takes, gives, values: None, numeric: false, atoms: RefCell::default() }
    }

    /// 覚えておいた答えから、値を計算できる形に戻す
    pub fn known(sheet: &'a Sheet<'a>, name: &'a str, takes: Vec<Shape>, gives: Shape, values: Vec<Poly>, atoms: Vec<String>) -> Ctx<'a> {
        Ctx { sheet, name, takes, gives, values: Some(values), numeric: false, atoms: RefCell::new(atoms) }
    }

    pub fn atoms(&self) -> Vec<String> {
        self.atoms.borrow().clone()
    }

    /// 係数の数
    pub fn unknowns(&self) -> usize {
        self.takes.iter().map(|s| s.size()).product::<usize>() * self.gives.size()
    }

    /// 定数の名前の変数
    pub fn atom(&self, name: &str) -> u32 {
        let mut a = self.atoms.borrow_mut();
        let k = a.iter().position(|n| n == name).unwrap_or_else(|| {
            a.push(name.into());
            a.len() - 1
        });
        ATOM + k as u32
    }

    pub fn atom_name(&self, v: u32) -> String {
        self.atoms.borrow()[(v - ATOM) as usize].clone()
    }

    pub fn has_atom(&self, name: &str) -> bool {
        self.atoms.borrow().iter().any(|n| n == name)
    }

    fn slider(&self, name: &str) -> Result<Value, Halt> {
        if !self.numeric {
            return Ok(Value::num(Poly::var(self.atom(name))));
        }
        let v = self.sheet.params[name];
        let r = (v.im == 0.0).then(|| Rat::decimal(&format!("{}", v.re))).flatten();
        r.map(|r| Value::num(Poly::constant(r))).ok_or_else(|| Halt::Cannot(format!("{} の値は、実数にしてください", crate::expand::screen_name(name))))
    }

    /// 単位行列
    fn identity(n: usize) -> Value {
        Value { shape: Shape::Mat(n), items: (0..n * n).map(|c| Poly::constant(Rat::int(i128::from(c / n == c % n)))).collect() }
    }

    fn var(&self, name: &str, env: &Env, dim: usize) -> Result<Value, Halt> {
        if let Some(v) = env.get(name) {
            return Ok(v.clone());
        }
        if let Some((v, k)) = env.iter().find_map(|(l, v)| component(name, l).filter(|_| matches!(v.shape, Shape::Vec(_))).map(|k| (v, k))) {
            return v.items.get(k - 1).cloned().map(Value::num).ok_or_else(|| Halt::Cannot(format!("{} という成分はありません", crate::expand::screen_name(name))));
        }
        if self.sheet.params.contains_key(name) {
            return self.slider(name);
        }
        if let Some(e) = self.sheet.constant(name) {
            return match e {
                Some(e) => self.sheet.deeper(|| self.eval(&e, &Env::new(), dim)),
                None => Err(Halt::Cannot(format!("{} は、数・点・行列の名前ではありません", crate::expand::screen_name(name)))),
            };
        }
        if let Some(k) = unit(name) {
            if k > dim {
                return Err(Halt::Cannot(format!("{} は、{dim} 成分のベクトルにありません", crate::expand::screen_name(name))));
            }
            return Ok(Value { shape: Shape::Vec(dim), items: (1..=dim).map(|j| Poly::constant(Rat::int(i128::from(j == k)))).collect() }).map(|v| if dim == 1 { Value::num(v.items[0].clone()) } else { v });
        }
        if let Some(n) = identity(name).filter(|_| self.takes.iter().any(|s| matches!(s, Shape::Mat(_)))) {
            return Ok(Self::identity(n.unwrap_or(dim)));
        }
        Ok(Value::num(Poly::var(self.atom(name))))
    }

    /// 式の値。`dim` は、$e_k$・$I$ の大きさ
    pub fn eval(&self, e: &Expr, env: &Env, dim: usize) -> Result<Value, Halt> {
        let v = match e {
            Expr::Num(v) => Value::num(Poly::constant(Rat::decimal(&format!("{v}")).ok_or(Halt::Big)?)),
            Expr::Const(Constant::Pi) => Value::num(Poly::var(self.atom("pi"))),
            Expr::Const(Constant::E) => Value::num(Poly::var(self.atom("e"))),
            Expr::Var(n) => self.var(n, env, dim)?,
            Expr::Neg(a) => self.eval(a, env, dim)?.each(|p| p.scale(Rat::int(-1)))?,
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.eval(a, env, dim)?, self.eval(b, env, dim)?);
                match op {
                    BinOp::Add => x.plus(y, false)?,
                    BinOp::Sub => x.plus(y, true)?,
                    BinOp::Mul => x.times(y)?,
                    BinOp::Div => {
                        let k = Some(&y).filter(|y| y.shape == Shape::Num).and_then(|y| y.items[0].number()).and_then(Rat::inv);
                        let k = k.ok_or_else(|| Halt::Cannot("文字で割る式は、まだ使えません".into()))?;
                        x.each(|p| p.scale(k))?
                    }
                    BinOp::Pow => {
                        let k = Some(&y).filter(|y| y.shape == Shape::Num).and_then(|y| y.items[0].number()).filter(|k| k.d == 1 && (0..=12).contains(&k.n));
                        let k = k.ok_or_else(|| Halt::Cannot("べきは、0 以上の整数だけが使えます".into()))?.n;
                        let one = match x.shape {
                            Shape::Num => Value::num(Poly::constant(Rat::ONE)),
                            Shape::Mat(n) => Self::identity(n),
                            Shape::Vec(_) => return Err(Halt::Cannot("ベクトルのべきは使えません".into())),
                        };
                        (0..k).try_fold(one, |p, _| p.times(x.clone()))?
                    }
                }
            }
            Expr::Tuple(items) => {
                let items = items.iter().map(|e| self.scalar(e, env)).collect::<Result<Vec<_>, _>>()?;
                Value { shape: Shape::Vec(items.len()), items }
            }
            Expr::Matrix { rows, cols, items } => {
                let shape = if *cols == 1 || *rows == 1 { Shape::Vec(rows * cols) } else { Shape::Mat(*rows) };
                if shape.size() != items.len() {
                    return Err(Halt::Cannot("正方形でない行列は、まだ使えません".into()));
                }
                Value { shape, items: items.iter().map(|e| self.scalar(e, env)).collect::<Result<_, _>>()? }
            }
            Expr::Apply { name, primes: 0, args } if name == self.name => self.call(args, env)?,
            Expr::Apply { name, primes: 0, args } => {
                let Some((params, body)) = self.sheet.function(name) else {
                    return Err(Halt::Cannot(format!("{} は、ここではまだ使えません", crate::expand::pretty_name(name))));
                };
                if params.len() != args.len() {
                    return Err(Halt::Cannot(format!("{} の引数の数が違います", crate::expand::pretty_name(name))));
                }
                let inner = params.into_iter().zip(args).map(|(p, a)| Ok((p, self.eval(a, env, dim)?))).collect::<Result<Env, Halt>>()?;
                self.sheet.deeper(|| self.eval(&body, &inner, dim))?
            }
            Expr::Op { op, args } => self.op(op, args, env, dim)?,
            _ => return Err(Halt::Cannot("足し算・掛け算でない式は、まだ使えません".into())),
        };
        if v.items.iter().map(|p| p.0.len()).sum::<usize>() > TERMS {
            return Err(Halt::Big);
        }
        Ok(v)
    }

    fn scalar(&self, e: &Expr, env: &Env) -> Result<Poly, Halt> {
        let v = self.eval(e, env, 1)?;
        if v.shape == Shape::Num { Ok(v.items[0].clone()) } else { Err(Halt::Cannot("成分は、数にしてください".into())) }
    }

    fn op(&self, op: &str, args: &[Expr], env: &Env, dim: usize) -> Result<Value, Halt> {
        let v: Vec<Value> = args.iter().map(|a| self.eval(a, env, dim)).collect::<Result<_, _>>()?;
        let pairs = |a: &Value, b: &Value| a.items.iter().zip(&b.items).try_fold(Poly::zero(), |s, (p, q)| s.add(&p.mul(q)?)).ok_or(Halt::Big);
        match (op, v.as_slice()) {
            ("det", [a]) => match a.shape {
                Shape::Mat(n) if n <= 5 => determinant(&a.items, n).map(Value::num).ok_or(Halt::Big),
                _ => Err(Halt::Cannot("det には、5 次までの正方行列を渡してください".into())),
            },
            ("tr", [a]) => match a.shape {
                Shape::Mat(n) => (0..n).try_fold(Poly::zero(), |s, i| s.add(&a.items[i * n + i])).map(Value::num).ok_or(Halt::Big),
                _ => Err(Halt::Cannot("tr には、正方行列を渡してください".into())),
            },
            ("transpose", [a]) => match a.shape {
                Shape::Mat(n) => Ok(Value { shape: a.shape, items: (0..n * n).map(|c| a.items[c % n * n + c / n].clone()).collect() }),
                _ => Err(Halt::Cannot("転置は、正方行列だけが使えます".into())),
            },
            ("dot", [a, b]) if a.shape == b.shape && matches!(a.shape, Shape::Vec(_)) => pairs(a, b).map(Value::num),
            ("cross", [a, b]) if a.shape == Shape::Vec(3) && b.shape == a.shape => {
                let part = |i: usize, j: usize| a.items[i].mul(&b.items[j])?.sub(&a.items[j].mul(&b.items[i])?);
                Ok(Value { shape: a.shape, items: [part(1, 2), part(2, 0), part(0, 1)].into_iter().collect::<Option<_>>().ok_or(Halt::Big)? })
            }
            _ => Err(Halt::Cannot("この命令は、性質の行ではまだ使えません".into())),
        }
    }

    /// 写像の値 $\sum T_{w,i,j,\dots}u_iv_j\cdots$
    fn call(&self, args: &[Expr], env: &Env) -> Result<Value, Halt> {
        // 引数が 1 つの写像に T(2, 3) と渡したら、点 (2, 3)
        let spread = self.takes.len() == 1 && args.len() > 1;
        let whole = [Expr::Tuple(args.to_vec())];
        let args = if spread { &whole[..] } else { args };
        if args.len() != self.takes.len() {
            return Err(Halt::Cannot(format!("{} の引数の数がそろっていません", crate::expand::pretty_name(self.name))));
        }
        let given: Vec<Value> = args.iter().zip(&self.takes).map(|(a, s)| self.eval(a, env, s.dim())?.fit(*s)).collect::<Result<_, _>>()?;
        // 引数の積を、番号の順に並べる
        let mut products = vec![Poly::constant(Rat::ONE)];
        for v in &given {
            products = products.iter().flat_map(|p| v.items.iter().map(move |q| p.mul(q))).collect::<Option<_>>().ok_or(Halt::Big)?;
        }
        let items = (0..self.gives.size())
            .map(|w| {
                products.iter().enumerate().filter(|(_, p)| !p.is_zero()).try_fold(Poly::zero(), |s, (k, p)| {
                    let k = w * products.len() + k;
                    let t = self.values.as_ref().map_or_else(|| Poly::var(k as u32), |v| v[k].clone());
                    s.add(&p.mul(&t)?)
                })
            })
            .collect::<Option<_>>()
            .ok_or(Halt::Big)?;
        Ok(Value { shape: self.gives, items })
    }

    /// 係数 `k` の、値の成分の番号と、引数ごとの成分の番号
    pub fn place(&self, k: usize) -> (usize, Vec<usize>) {
        let inner: usize = self.takes.iter().map(|s| s.size()).product();
        let (w, mut rest) = (k / inner, k % inner);
        let mut at: Vec<usize> = self.takes.iter().rev().map(|s| { let i = rest % s.size(); rest /= s.size(); i }).collect();
        at.reverse();
        (w, at)
    }
}

fn determinant(m: &[Poly], n: usize) -> Option<Poly> {
    if n == 0 {
        return Some(Poly::constant(Rat::ONE));
    }
    let mut sum = Poly::zero();
    for j in 0..n {
        let rest: Vec<Poly> = (1..n).flat_map(|i| (0..n).filter(move |k| *k != j).map(move |k| (i, k))).map(|(i, k)| m[i * n + k].clone()).collect();
        let part = m[j].mul(&determinant(&rest, n - 1)?)?;
        sum = if j % 2 == 0 { sum.add(&part)? } else { sum.sub(&part)? };
    }
    Some(sum)
}
