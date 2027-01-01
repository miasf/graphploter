//! 空間の元の計算（文書 37 の LN5）: 数の組・多項式・行列・複素数を、文字の入ったまま多項式の並びで持つ。
//!
//! 多項式の空間の変数 $t$ も、虚数単位 $i$（$i^2=-1$）も、一般の元の座標 $c_k$ も、同じ多項式の文字なので、写像の規則に一般の元を入れた値が
//! 座標の 1 次式かどうかで、線型かどうかが決まる（微分・積分・転置・共役も、同じ見方）

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use fieldnum::elimination::Grid;
use fieldnum::multilinear::{Mono, Poly, Rat};

use super::{Field, World};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 虚数単位の文字の番号
pub(super) const UNIT: u32 = 0;
/// 一般の元の座標の文字の番号の始まり
pub(super) const COORD: u32 = 1 << 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Num,
    Vec(usize),
    Mat(usize, usize),
}

impl Shape {
    fn size(self) -> usize {
        match self {
            Shape::Num => 1,
            Shape::Vec(n) => n,
            Shape::Mat(r, c) => r * c,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Value {
    pub shape: Shape,
    pub items: Vec<Poly>,
}

/// 計算できなかった理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Halt {
    Big,
    /// 正確に計算できない数・関数（√2・sin）。数で試すことはできる
    Rough(String),
    Cannot(String),
}

impl Halt {
    pub fn text(self) -> String {
        match self {
            Halt::Big => super::BIG.into(),
            Halt::Rough(s) | Halt::Cannot(s) => s,
        }
    }
}

fn no<T>(text: impl Into<String>) -> Result<T, Halt> {
    Err(Halt::Cannot(text.into()))
}

/// 動く文字の値。`arg` は、多項式の空間の元なら、その変数の番号（`p'`・`p(1)` が使える）
#[derive(Debug, Clone)]
pub(super) struct Letter {
    pub value: Value,
    pub arg: Option<u32>,
}

pub(super) type Env = BTreeMap<String, Letter>;

impl Value {
    pub fn num(p: Poly) -> Value {
        Value { shape: Shape::Num, items: vec![p] }
    }

    pub fn is_zero(&self) -> bool {
        self.items.iter().all(Poly::is_zero)
    }

    pub fn each(&self, f: impl Fn(&Poly) -> Option<Poly>) -> Result<Value, Halt> {
        Ok(Value { shape: self.shape, items: self.items.iter().map(f).collect::<Option<_>>().ok_or(Halt::Big)? })
    }

    fn fit(self, shape: Shape) -> Result<Value, Halt> {
        if self.shape == shape {
            Ok(self)
        } else if self.shape == Shape::Num && self.is_zero() {
            Ok(Value { shape, items: vec![Poly::zero(); shape.size()] })
        } else if self.shape.size() == 1 && shape.size() == 1 {
            Ok(Value { shape, items: self.items })
        } else {
            no("成分の数がそろっていません")
        }
    }

    pub fn plus(self, o: Value, minus: bool) -> Result<Value, Halt> {
        let shape = if self.shape == Shape::Num { o.shape } else { self.shape };
        let (a, b) = (self.fit(shape)?, o.fit(shape)?);
        let items = a.items.iter().zip(&b.items).map(|(p, q)| if minus { p.sub(q) } else { p.add(q) }).collect::<Option<_>>().ok_or(Halt::Big)?;
        Ok(Value { shape, items })
    }

    /// 行の数・列の数（ベクトルは縦）
    fn sides(&self) -> (usize, usize) {
        match self.shape {
            Shape::Num => (1, 1),
            Shape::Vec(n) => (n, 1),
            Shape::Mat(r, c) => (r, c),
        }
    }

    fn times(self, o: Value) -> Result<Value, Halt> {
        if self.shape == Shape::Num {
            return o.each(|p| product(p, &self.items[0]));
        }
        if o.shape == Shape::Num {
            return self.each(|p| product(p, &o.items[0]));
        }
        let ((r, k), (l, c)) = (self.sides(), o.sides());
        if k != l {
            return no("この積は、行と列の数がそろっていません");
        }
        let items = (0..r * c)
            .map(|at| (0..k).try_fold(Poly::zero(), |s, j| s.add(&product(&self.items[at / c * k + j], &o.items[j * c + at % c])?)))
            .collect::<Option<Vec<_>>>()
            .ok_or(Halt::Big)?;
        let shape = match (r, c) {
            (1, 1) => Shape::Num,
            (r, 1) => Shape::Vec(r),
            (r, c) => Shape::Mat(r, c),
        };
        Ok(Value { shape, items })
    }

    /// 文字の無い行列・ベクトルなら、数の表（ベクトルは縦）
    pub fn grid(&self) -> Option<Grid<Rat>> {
        let (r, c) = self.sides();
        Some(Grid::new(r, c, self.items.iter().map(Poly::number).collect::<Option<_>>()?))
    }

    /// 複素数の行列なら、実部・虚部を並べた 2 倍の大きさの実数の行列
    pub fn doubled(&self) -> Option<Grid<Rat>> {
        let (r, c) = self.sides();
        let mut out = vec![Rat::ZERO; 4 * r * c];
        for (k, p) in self.items.iter().enumerate() {
            let (i, j) = (k / c, k % c);
            for (m, x) in &p.0 {
                let (row, value) = match m.as_slice() {
                    [] => (0, *x),
                    [(UNIT, 1)] => (1, *x),
                    _ => return None,
                };
                // a+bi 倍: (1,0) → (a,b)、(0,1) → (−b,a)
                out[(2 * i + row) * 2 * c + 2 * j] = value;
                out[(2 * i + 1 - row) * 2 * c + 2 * j + 1] = if row == 1 { value.neg() } else { value };
            }
        }
        Some(Grid::new(2 * r, 2 * c, out))
    }

    pub fn is_complex(&self) -> bool {
        self.items.iter().any(|p| p.vars().contains(&UNIT))
    }

    pub fn of_complex(g: &Grid<(Rat, Rat)>) -> Value {
        let items = g.a.iter().map(|(a, b)| Poly([(vec![], *a), (vec![(UNIT, 1)], *b)].into_iter().filter(|x: &(Mono, Rat)| !x.1.is_zero()).collect_tree())).collect();
        let shape = if g.cols == 1 && g.rows > 1 { Shape::Vec(g.rows) } else if g.rows * g.cols == 1 { Shape::Num } else { Shape::Mat(g.rows, g.cols) };
        Value { shape, items }
    }

    pub fn of_grid(g: &Grid<Rat>) -> Value {
        let shape = if g.cols == 1 && g.rows > 1 { Shape::Vec(g.rows) } else if g.rows * g.cols == 1 { Shape::Num } else { Shape::Mat(g.rows, g.cols) };
        Value { shape, items: g.a.iter().map(|r| Poly::constant(*r)).collect() }
    }
}

/// 積（$i^2=-1$ でまとめる）
pub(super) fn product(a: &Poly, b: &Poly) -> Option<Poly> {
    let p = a.mul(b)?;
    if !p.0.keys().any(|m| m.first().is_some_and(|f| f.0 == UNIT && f.1 > 1)) {
        return Some(p);
    }
    let mut out = Poly::zero();
    for (m, r) in &p.0 {
        let (k, mut rest) = match m.first() {
            Some(&(UNIT, k)) => (k, m[1..].to_vec()),
            _ => (0, m.clone()),
        };
        if k % 2 == 1 {
            rest.insert(0, (UNIT, 1));
        }
        out = out.add(&Poly([(rest, if k % 4 > 1 { r.neg() } else { *r })].into()))?;
    }
    Some(out)
}

/// 文字 `v` で微分
fn derivative(p: &Poly, v: u32) -> Option<Poly> {
    let mut out = Poly::zero();
    for (m, r) in &p.0 {
        let Some(at) = m.iter().position(|x| x.0 == v) else { continue };
        let mut n: Mono = m.clone();
        let k = n[at].1;
        if k == 1 { n.remove(at); } else { n[at].1 -= 1; }
        out = out.add(&Poly([(n, r.mul(Rat::int(i128::from(k)))?)].into()))?;
    }
    Some(out)
}

/// 文字 `v` の原始関数（定数項 0）
fn primitive(p: &Poly, v: u32) -> Option<Poly> {
    let mut out = Poly::zero();
    for (m, r) in &p.0 {
        let k = m.iter().find(|x| x.0 == v).map_or(0, |x| x.1);
        let one = Poly([(m.clone(), r.mul(Rat::new(1, i128::from(k) + 1)?)?)].into());
        out = out.add(&one.mul(&Poly::var(v))?)?;
    }
    Some(out)
}

/// 文字を式に替える（$i$ のまとめつき）
pub(super) fn put(p: &Poly, v: u32, by: &Poly) -> Option<Poly> {
    let mut out = Poly::zero();
    for (m, r) in &p.0 {
        let k = m.iter().find(|x| x.0 == v).map_or(0, |x| x.1);
        let mut term = Poly([(m.iter().filter(|x| x.0 != v).copied().collect::<Mono>(), *r)].into());
        for _ in 0..k {
            term = product(&term, by)?;
        }
        out = out.add(&term)?;
    }
    Some(out)
}

/// 式を読むときの決めごと
pub(super) struct Reader<'a, 'b> {
    pub world: &'a World<'b>,
    /// 字の番号（1 から）
    names: RefCell<Vec<String>>,
    /// 決めていない文字を、多項式の変数として使ってよいか
    pub free: bool,
    /// 基本のベクトル $e_k$・単位行列 $I$ の大きさ
    pub size: Cell<Option<usize>>,
    depth: Cell<usize>,
}

impl<'a, 'b> Reader<'a, 'b> {
    pub fn new(world: &'a World<'b>) -> Reader<'a, 'b> {
        Reader { world, names: RefCell::default(), free: true, size: Cell::new(None), depth: Cell::new(0) }
    }

    pub fn var(&self, name: &str) -> u32 {
        let mut n = self.names.borrow_mut();
        let k = n.iter().position(|x| x == name).unwrap_or_else(|| {
            n.push(name.into());
            n.len() - 1
        });
        k as u32 + 1
    }

    pub fn name(&self, v: u32) -> String {
        if v == UNIT { "i".into() } else { self.names.borrow().get(v as usize - 1).cloned().unwrap_or_default() }
    }

    pub fn text(&self, text: &str, env: &Env) -> Result<Value, Halt> {
        // (p+q)' は、多項式の変数での微分
        let var = env.values().find_map(|l| l.arg).map_or("t".into(), |v| self.name(v));
        let text = &super::maps::primes(text, &var);
        let e = self.world.parse(text, env).ok_or_else(|| Halt::Cannot(format!("{} を、空間の元の式として読めません", super::plain(text))))?;
        self.eval(&e, env)
    }

    fn identity(n: usize) -> Value {
        Value { shape: if n == 1 { Shape::Num } else { Shape::Mat(n, n) }, items: (0..n * n).map(|c| Poly::constant(Rat::int(i128::from(c / n == c % n)))).collect() }
    }

    fn letter(&self, name: &str, env: &Env) -> Result<Value, Halt> {
        if let Some(l) = env.get(name) {
            return Ok(l.value.clone());
        }
        // 成分 x_1（名前は x1）
        let digits = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if let (Some(l), Ok(k)) = (env.get(digits.trim_end_matches('_')), name[digits.len()..].parse::<usize>()) {
            return self.component(&l.value, k, name);
        }
        if let Some(r) = self.world.slider(name) {
            return r.map(|r| Value::num(Poly::constant(r))).ok_or_else(|| Halt::Rough(format!("{} の値を、分数で書けません", crate::expand::screen_name(name))));
        }
        if let Some(m) = self.world.map(name).map_err(Halt::Cannot)? {
            return match m.read_linear(self.world) {
                Ok(l) => Ok(l.complex_entries().map_or_else(|| Value::of_grid(&l.matrix), |g| Value::of_complex(&g))),
                Err(e) => no(e.text()),
            };
        }
        if let Some(text) = self.world.constant(name) {
            return self.deeper(|| {
                // 定義の右辺の決めていない文字は、多項式の変数
                self.text(&text, &Env::new())
            });
        }
        if let Some(base) = self.world.constant(digits.trim_end_matches('_')) {
            if let Ok(k) = name[digits.len()..].parse::<usize>() {
                let v = self.deeper(|| self.text(&base, &Env::new()))?;
                return self.component(&v, k, name);
            }
        }
        let number = |head: &str| name.strip_prefix(head).map(|d| d.trim_start_matches('_')).and_then(|d| d.parse::<usize>().ok());
        if let Some(k) = number("vec_e").or_else(|| number("e")) {
            return match self.size.get() {
                Some(n) if (1..=n).contains(&k) => Ok(Value { shape: Shape::Vec(n), items: (1..=n).map(|j| Poly::constant(Rat::int(i128::from(j == k)))).collect() }),
                Some(n) => no(format!("e_{k} は、{n} 成分のベクトルにありません")),
                None => no("基本のベクトルの成分の数が、ここからは決まりません"),
            };
        }
        if let Some(n) = number("I").or(if name == "I" { self.size.get() } else { None }).filter(|n| (1..=60).contains(n)) {
            return Ok(Self::identity(n));
        }
        if name == "O" {
            return Ok(Value::num(Poly::zero()));
        }
        if self.free && name.chars().count() == 1 && name.chars().all(|c| c.is_lowercase()) {
            return Ok(Value::num(Poly::var(self.var(name))));
        }
        no(format!("{} が決まっていません", crate::expand::screen_name(name)))
    }

    fn component(&self, v: &Value, k: usize, name: &str) -> Result<Value, Halt> {
        match v.shape {
            Shape::Vec(n) if (1..=n).contains(&k) => Ok(Value::num(v.items[k - 1].clone())),
            // A_{12}（行と列が 1 桁）
            Shape::Mat(r, c) if (1..=r).contains(&(k / 10)) && (1..=c).contains(&(k % 10)) => Ok(Value::num(v.items[(k / 10 - 1) * c + k % 10 - 1].clone())),
            Shape::Num if k == 1 => Ok(v.clone()),
            _ => no(format!("{} という成分はありません", crate::expand::screen_name(name))),
        }
    }

    pub fn deeper<T>(&self, f: impl FnOnce() -> Result<T, Halt>) -> Result<T, Halt> {
        let d = self.depth.get();
        if d > 24 {
            return no("定義の入れ子が深すぎます");
        }
        self.depth.set(d + 1);
        let out = f();
        self.depth.set(d);
        out
    }

    fn scalar(&self, e: &Expr, env: &Env) -> Result<Poly, Halt> {
        let v = self.eval(e, env)?;
        if v.shape == Shape::Num { Ok(v.items[0].clone()) } else { no("成分は、数にしてください") }
    }

    fn whole(&self, e: &Expr, env: &Env) -> Result<i128, Halt> {
        self.scalar(e, env)?.number().filter(|r| r.d == 1).map(|r| r.n).ok_or_else(|| Halt::Cannot("番号・べきは、整数にしてください".into()))
    }

    pub fn eval(&self, e: &Expr, env: &Env) -> Result<Value, Halt> {
        let v = self.step(e, env)?;
        if v.items.iter().map(|p| p.0.len()).sum::<usize>() > 60_000 {
            return Err(Halt::Big);
        }
        Ok(v)
    }

    fn step(&self, e: &Expr, env: &Env) -> Result<Value, Halt> {
        Ok(match e {
            Expr::Num(v) => Value::num(Poly::constant(Rat::decimal(&format!("{v}")).ok_or(Halt::Big)?)),
            Expr::Const(Constant::I) => Value::num(Poly::var(UNIT)),
            Expr::Const(_) => return Err(Halt::Rough("π・e の入った成分は、まだ正確に計算できません（分数にしてください）".into())),
            Expr::Var(n) => self.letter(n, env)?,
            Expr::Neg(a) => self.eval(a, env)?.each(|p| p.scale(Rat::int(-1)))?,
            Expr::Bin(BinOp::Pow, a, b) => self.power(a, b, env)?,
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.eval(a, env)?, self.eval(b, env)?);
                match op {
                    BinOp::Add => x.plus(y, false)?,
                    BinOp::Sub => x.plus(y, true)?,
                    BinOp::Mul => x.times(y)?,
                    BinOp::Div => match Some(&y).filter(|y| y.shape == Shape::Num).and_then(|y| y.items[0].number()) {
                        Some(r) if r.is_zero() => return no("0 で割っています"),
                        Some(r) => x.each(|p| p.scale(r.inv()?))?,
                        None => return Err(Halt::Rough("文字で割る式は、多項式ではありません".into())),
                    },
                    BinOp::Pow => return no("べきを読めません"),
                }
            }
            Expr::Tuple(v) => {
                let items = v.iter().map(|e| self.scalar(e, env)).collect::<Result<Vec<_>, _>>()?;
                Value { shape: Shape::Vec(items.len()), items }
            }
            Expr::Matrix { rows, cols, items } => {
                let items = items.iter().map(|e| self.scalar(e, env)).collect::<Result<Vec<_>, _>>()?;
                let shape = if *cols == 1 && *rows > 1 { Shape::Vec(*rows) } else { Shape::Mat(*rows, *cols) };
                Value { shape, items }
            }
            Expr::Prime { name, order } => self.primed(name, *order, env)?,
            Expr::Apply { name, primes, args } => self.call(name, *primes, args, env)?,
            Expr::Index { name, index } => {
                let k = self.whole(index, env)?;
                self.letter(&format!("{name}{k}"), env)?
            }
            Expr::Binder { op, var, args, body } => self.binder(op, var, args, body, env)?,
            Expr::Call(f, args) => self.function(*f, args, env)?,
            Expr::Op { op, args } => self.command(op, args, env)?,
            _ => return Err(Halt::Rough("多項式でない式です".into())),
        })
    }

    fn power(&self, a: &Expr, b: &Expr, env: &Env) -> Result<Value, Halt> {
        // A^T（転置の印は、決めていない T）
        if matches!(b, Expr::Var(t) if t == "T" && !env.contains_key("T")) {
            return self.transpose(self.eval(a, env)?);
        }
        // 随伴 A^*・A^†（複素の数・ベクトル・行列）
        if matches!(b, Expr::Var(t) if matches!(t.as_str(), "∗" | "†")) {
            let minus = Poly::var(UNIT).scale(Rat::int(-1)).ok_or(Halt::Big)?;
            return self.transpose(self.eval(a, env)?)?.each(|p| put(p, UNIT, &minus));
        }
        let x = self.eval(a, env)?;
        let k = self.scalar(b, env)?.number().filter(|k| k.d == 1 && k.n.abs() <= 64);
        let Some(k) = k else { return Err(Halt::Rough("べきは、整数だけが使えます".into())) };
        let one = match x.sides() {
            (1, 1) => Value::num(Poly::constant(Rat::ONE)),
            (r, c) if r == c => Self::identity(r),
            _ => return no("べきは、数と正方行列だけが使えます"),
        };
        let base = if k.n < 0 { self.inverse(&x)? } else { x };
        (0..k.n.abs()).try_fold(one, |p, _| p.times(base.clone()))
    }

    fn inverse(&self, x: &Value) -> Result<Value, Halt> {
        // 複素数の成分: 2 倍の大きさの実数の行列で
        if let (true, Some(g)) = (x.is_complex(), x.doubled()) {
            if g.rows != g.cols {
                return no("逆行列は、正方行列だけにあります");
            }
            let inv = fieldnum::elimination::left_inverse(&Field(None), &g).ok_or(Halt::Big)?.ok_or_else(|| Halt::Cannot("逆行列がありません（行列式が 0）".into()))?;
            let n = g.rows / 2;
            return Ok(Value::of_complex(&Grid::new(n, n, (0..n * n).map(|k| (inv.row(2 * (k / n))[2 * (k % n)], inv.row(2 * (k / n) + 1)[2 * (k % n)])).collect())));
        }
        let g = x.grid().ok_or_else(|| Halt::Rough("文字の入った逆数・逆行列は、多項式ではありません".into()))?;
        if g.rows != g.cols {
            return no("逆行列は、正方行列だけにあります");
        }
        let inv = fieldnum::elimination::left_inverse(&Field(None), &g).ok_or(Halt::Big)?;
        inv.map(|g| Value::of_grid(&g)).ok_or_else(|| Halt::Cannot("逆行列がありません（行列式が 0）".into()))
    }

    fn transpose(&self, x: Value) -> Result<Value, Halt> {
        let (r, c) = x.sides();
        let items = (0..r * c).map(|k| x.items[k % r * c + k / r].clone()).collect();
        Ok(Value { shape: if r == 1 && c > 1 { Shape::Vec(c) } else if r * c == 1 { Shape::Num } else { Shape::Mat(c, r) }, items })
    }

    /// $p^{(k)}$
    fn primed(&self, name: &str, order: u8, env: &Env) -> Result<Value, Halt> {
        let Some(Letter { value, arg: Some(v) }) = env.get(name) else {
            // 名前を決めた多項式 p=t^2 の p'
            let text = self.world.constant(name).ok_or_else(|| Halt::Cannot(format!("{} の微分が分かりません", crate::expand::screen_name(name))))?;
            let value = self.deeper(|| self.text(&text, &Env::new()))?;
            let v = self.variable(&value).ok_or_else(|| Halt::Cannot(format!("{} は、1 つの文字の多項式ではありません", crate::expand::screen_name(name))))?;
            return (0..order).try_fold(value, |p, _| p.each(|p| derivative(p, v)));
        };
        (0..order).try_fold(value.clone(), |p, _| p.each(|p| derivative(p, *v)))
    }

    /// 値の中の、ただ 1 つの多項式の変数（無ければ、何でもよいので 1 つ目の名前）
    fn variable(&self, v: &Value) -> Option<u32> {
        let all: std::collections::BTreeSet<u32> = v.items.iter().flat_map(|p| p.vars()).filter(|v| *v != UNIT && *v < COORD).collect();
        match all.len() {
            0 => Some(self.var("t")),
            1 => all.first().copied(),
            _ => None,
        }
    }

    fn call(&self, name: &str, primes: u8, args: &[Expr], env: &Env) -> Result<Value, Halt> {
        if let Some(Letter { arg: Some(v), .. }) = env.get(name) {
            let p = self.primed(name, primes, env)?;
            let [at] = args else { return no(format!("{} の引数は 1 つです", crate::expand::screen_name(name))) };
            let at = self.eval(at, env)?;
            let [by] = at.items.as_slice() else { return no("多項式に入れるのは、数か式にしてください") };
            return p.each(|p| put(p, *v, by));
        }
        // a(x+y) を、数 a の掛け算と読む
        if primes == 0 && (env.contains_key(name) || self.world.slider(name).is_some()) {
            if let [a] = args {
                return self.letter(name, env)?.times(self.eval(a, env)?);
            }
        }
        if primes == 0 && self.world.is_map(name) {
            if let Some(m) = self.world.map(name).map_err(Halt::Cannot)? {
                let v = if let [a] = args { self.eval(a, env)? } else { self.step(&Expr::Tuple(args.to_vec()), env)? };
                return self.deeper(|| m.value(self, v));
            }
        }
        let Some((params, body)) = self.world.function(name) else {
            return Err(Halt::Rough(format!("{} は、ここではまだ使えません", crate::expand::screen_name(name))));
        };
        let mut given: Vec<Value> = args.iter().map(|a| self.eval(a, env)).collect::<Result<_, _>>()?;
        // T(u) の u が組なら、成分に分ける
        if let ([one], true) = (given.as_slice(), params.len() > 1) {
            given = one.items.iter().map(|p| Value::num(p.clone())).collect();
        }
        if params.len() != given.len() {
            return no(format!("{} の引数の数が違います", crate::expand::screen_name(name)));
        }
        let (own, arg) = if primes > 0 { (vec![Value::num(Poly::var(self.var("t#")))], Some(self.var("t#"))) } else { (given, None) };
        let inner = params.into_iter().zip(own).map(|(p, value)| (p, Letter { value, arg: None })).collect_tree();
        let v = self.deeper(|| self.text(&body, &inner))?;
        let Some(t) = arg else { return Ok(v) };
        let at = self.eval(&args[0], env)?;
        let v = (0..primes).try_fold(v, |p, _| p.each(|p| derivative(p, t)))?;
        v.each(|p| put(p, t, &at.items[0]))
    }

    fn binder(&self, op: &str, var: &str, args: &[Expr], body: &Expr, env: &Env) -> Result<Value, Halt> {
        // 束縛する文字は、外の同じ名前を隠す（多項式の変数 t は、同じ番号のまま使ってよい）
        let v = self.var(var);
        let mut inner = env.clone();
        inner.insert(var.into(), Letter { value: Value::num(Poly::var(v)), arg: None });
        match (op, args) {
            ("diff", []) => self.eval(body, &inner)?.each(|p| derivative(p, v)),
            ("int", [lo, hi]) => {
                let (lo, hi) = (self.scalar(lo, env)?, self.scalar(hi, env)?);
                self.eval(body, &inner)?.each(|p| {
                    let q = primitive(p, v)?;
                    put(&q, v, &hi)?.sub(&put(&q, v, &lo)?)
                })
            }
            ("sum", [lo, hi]) => {
                let (lo, hi) = (self.whole(lo, env)?, self.whole(hi, env)?);
                if hi - lo > 200 {
                    return Err(Halt::Big);
                }
                (lo..=hi).try_fold(Value::num(Poly::zero()), |s, k| {
                    let mut one = env.clone();
                    one.insert(var.into(), Letter { value: Value::num(Poly::constant(Rat::int(k))), arg: None });
                    s.plus(self.eval(body, &one)?, false)
                })
            }
            _ => Err(Halt::Rough("この記号の式は、ここではまだ使えません".into())),
        }
    }

    fn function(&self, f: Func, args: &[Expr], env: &Env) -> Result<Value, Halt> {
        let v: Vec<Value> = args.iter().map(|a| self.eval(a, env)).collect::<Result<_, _>>()?;
        let numbers = || v.iter().map(|v| (v.shape == Shape::Num).then(|| v.items[0].number()).flatten()).collect::<Option<Vec<Rat>>>();
        let minus = Poly::var(UNIT).scale(Rat::int(-1)).ok_or(Halt::Big)?;
        let part = |p: &Poly, imaginary: bool| Poly(p.0.iter().filter(|(m, _)| m.first().is_some_and(|x| x.0 == UNIT) == imaginary).map(|(m, r)| (if imaginary { m[1..].to_vec() } else { m.clone() }, *r)).collect_tree());
        match (f, v.as_slice()) {
            (Func::Conj, [z]) => z.each(|p| put(p, UNIT, &minus)),
            (Func::Re, [z]) => z.each(|p| Some(part(p, false))),
            (Func::Im, [z]) => z.each(|p| Some(part(p, true))),
            (Func::Abs, [_]) => match numbers().as_deref() {
                Some([r]) => Ok(Value::num(Poly::constant(if r.n < 0 { r.neg() } else { *r }))),
                _ => Err(Halt::Rough("| | は、多項式ではありません".into())),
            },
            (Func::Max | Func::Min, _) => match numbers() {
                Some(r) if !r.is_empty() => {
                    let by = |a: &&Rat, b: &&Rat| a.value().total_cmp(&b.value());
                    let r = if f == Func::Max { r.iter().max_by(by) } else { r.iter().min_by(by) };
                    Ok(Value::num(Poly::constant(*r.expect("空でない"))))
                }
                _ => Err(Halt::Rough("max・min は、多項式ではありません".into())),
            },
            (Func::Sqrt, [_]) if numbers().is_some_and(|r| r[0].n >= 0 && root(r[0]).is_some()) => {
                Ok(Value::num(Poly::constant(numbers().and_then(|r| root(r[0])).expect("確かめた"))))
            }
            _ if numbers().is_some() => Err(Halt::Rough("√2 のような分数でない成分は、まだ正確に計算できません（階数・次元は、近い値では決めません）".into())),
            _ => Err(Halt::Rough("この関数は、多項式ではありません".into())),
        }
    }

    fn command(&self, op: &str, args: &[Expr], env: &Env) -> Result<Value, Halt> {
        let v: Vec<Value> = args.iter().map(|a| self.eval(a, env)).collect::<Result<_, _>>()?;
        match (op, v.as_slice()) {
            ("tr", [a]) => match a.sides() {
                (r, c) if r == c => (0..r).try_fold(Poly::zero(), |s, i| s.add(&a.items[i * r + i])).map(Value::num).ok_or(Halt::Big),
                _ => no("tr には、正方行列を渡してください"),
            },
            ("transpose", [a]) => self.transpose(a.clone()),
            ("inv", [a]) => self.inverse(a),
            ("det", [a]) => match a.sides() {
                (r, c) if r == c && r <= 5 => determinant(&a.items, r).map(Value::num).ok_or(Halt::Big),
                (r, c) if r == c => a.grid().and_then(|g| fieldnum::elimination::det(&Field(None), &g)).map(|d| Value::num(Poly::constant(d))).ok_or(Halt::Big),
                _ => no("det には、正方行列を渡してください"),
            },
            // 複素のベクトルの内積は、どちらの成分を共役にするかの決まりが 2 つある
            ("dot", [a, b]) if a.is_complex() || b.is_complex() => no("複素数の成分の内積は、共役にする側が本によって違うので、u^* v のように書いてください"),
            ("dot", [a, b]) if a.items.len() == b.items.len() => a.items.iter().zip(&b.items).try_fold(Poly::zero(), |s, (p, q)| s.add(&product(p, q)?)).map(Value::num).ok_or(Halt::Big),
            ("cross", [a, b]) if a.shape == Shape::Vec(3) && b.shape == a.shape => {
                let part = |i: usize, j: usize| product(&a.items[i], &b.items[j])?.sub(&product(&a.items[j], &b.items[i])?);
                Ok(Value { shape: a.shape, items: [part(1, 2), part(2, 0), part(0, 1)].into_iter().collect::<Option<_>>().ok_or(Halt::Big)? })
            }
            // u × v は、数どうしなら積
            ("cross", [a, b]) if a.shape == Shape::Num || b.shape == Shape::Num => a.clone().times(b.clone()),
            (crate::parser::KRONECKER, [a, b]) => {
                let ((r, c), (p, q)) = (a.sides(), b.sides());
                let items = (0..r * p * c * q).map(|k| { let (i, j) = (k / (c * q), k % (c * q)); product(&a.items[i / p * c + j / q], &b.items[i % p * q + j % q]) }).collect::<Option<Vec<_>>>().ok_or(Halt::Big)?;
                Ok(Value { shape: if c * q == 1 { Shape::Vec(r * p) } else { Shape::Mat(r * p, c * q) }, items })
            }
            _ => Err(Halt::Rough("この命令は、空間の元の式ではまだ使えません".into())),
        }
    }
}

/// ちょうど分数になる平方根
fn root(r: Rat) -> Option<Rat> {
    let one = |n: i128| { let s = (n as f64).sqrt().round() as i128; (s.checked_mul(s) == Some(n)).then_some(s) };
    Rat::new(one(r.n)?, one(r.d)?)
}

fn determinant(m: &[Poly], n: usize) -> Option<Poly> {
    if n == 0 {
        return Some(Poly::constant(Rat::ONE));
    }
    let mut sum = Poly::zero();
    for j in 0..n {
        let rest: Vec<Poly> = (1..n).flat_map(|i| (0..n).filter(move |k| *k != j).map(move |k| (i, k))).map(|(i, k)| m[i * n + k].clone()).collect();
        let part = product(&m[j], &determinant(&rest, n - 1)?)?;
        sum = if j % 2 == 0 { sum.add(&part)? } else { sum.sub(&part)? };
    }
    Some(sum)
}
