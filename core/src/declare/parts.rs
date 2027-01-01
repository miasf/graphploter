//! 式を、実の座標の式の組（実部・虚部）に分ける。
//!
//! 実部と虚部は、実の「文字」（座標・スライダー・$e^x$ や $\sqrt{x^2+y^2}$ のような実数の値の部分）の有理数係数の多項式で持つので、
//! $z\bar z-\lvert z\rvert^2$ の虚部が 0 になることなどは、値を計算せずに式の上でちょうど決まる。
//! 分けられない関数 $f(z)$ は、`Re(f(…))`・`Im(f(…))` をそのまま 1 つの文字にする

use fieldnum::trees::CollectTree as _;
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use std::collections::{BTreeMap, HashMap};

/// 多項式の項の数の上限（超えたら、開かずに 1 つの文字にする）
const MAX_TERMS: usize = 600;
/// 開く累乗の上限
const MAX_POWER: u32 = 16;

/// 実の文字の多項式。鍵は（文字の番号, 指数）の、番号の順の並び
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Poly(BTreeMap<Vec<(usize, u32)>, Rat>);

impl Poly {
    fn constant(c: Rat) -> Poly {
        let mut p = Poly::default();
        p.put(Vec::new(), c);
        p
    }

    fn atom(k: usize) -> Poly {
        Poly(BTreeMap::from([(vec![(k, 1)], Rat::ONE)]))
    }

    fn put(&mut self, key: Vec<(usize, u32)>, c: Rat) {
        let sum = self.0.remove(&key).unwrap_or(Rat::ZERO) + c;
        if !sum.is_zero() {
            self.0.insert(key, sum);
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 数だけなら、その値
    pub fn as_constant(&self) -> Option<Rat> {
        match self.0.len() {
            0 => Some(Rat::ZERO),
            1 => self.0.get(&Vec::new()).cloned(),
            _ => None,
        }
    }

    pub fn add(&self, o: &Poly) -> Poly {
        let mut out = self.clone();
        o.0.iter().for_each(|(k, c)| out.put(k.clone(), c.clone()));
        out
    }

    pub fn scale(&self, c: &Rat) -> Poly {
        let mut out = Poly::default();
        self.0.iter().for_each(|(k, v)| out.put(k.clone(), v * c));
        out
    }

    pub fn neg(&self) -> Poly {
        self.scale(&-Rat::ONE)
    }

    pub fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.neg())
    }

    /// 積（項が多すぎれば None）
    fn mul(&self, o: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (a, p) in &self.0 {
            for (b, q) in &o.0 {
                let mut key: BTreeMap<usize, u32> = a.iter().copied().collect_tree();
                b.iter().for_each(|(k, e)| *key.entry(*k).or_insert(0) += e);
                out.put(key.into_iter().collect(), p * q);
            }
            if out.0.len() > MAX_TERMS {
                return None;
            }
        }
        Some(out)
    }

    /// 使っている文字の番号
    fn atoms(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.keys().flatten().map(|(k, _)| *k)
    }
}

/// 複素数の値の式の（実部, 虚部）
pub(super) type Pair = (Poly, Poly);

/// 式を分ける道具
#[derive(Default)]
pub(super) struct Splitter {
    /// 宣言した文字の、座標での形
    pub letters: HashMap<String, Pair>,
    /// 複素数の値のスライダー
    pub complex: Vec<String>,
    /// 実の文字の、計算エンジンの文と、座標を含むか
    atoms: Vec<(String, bool)>,
}

impl Splitter {
    fn named(&mut self, text: String, moves: bool) -> Poly {
        let k = self.atoms.iter().position(|a| a.0 == text).unwrap_or_else(|| {
            self.atoms.push((text, moves));
            self.atoms.len() - 1
        });
        Poly::atom(k)
    }

    /// 座標で決まる実数の値の文 `text`（媒介変数の範囲の写し方など）を 1 つの文字に
    pub fn atom(&mut self, text: String) -> Poly {
        self.named(text, true)
    }

    /// 実の座標 `k`
    pub fn coordinate(&mut self, k: usize) -> Poly {
        self.named(super::written(&crate::equation::coord_name(k)), true)
    }

    /// 実数の値の部分 `text`。`from` は、その中で使った多項式
    fn part(&mut self, text: String, from: &[&Poly]) -> Poly {
        let moves = from.iter().any(|p| self.moves(p));
        self.named(text, moves)
    }

    /// 座標を含むか（含まなければ、スライダーと数だけ）
    pub fn moves(&self, p: &Poly) -> bool {
        p.atoms().any(|k| self.atoms[k].1)
    }

    /// 計算エンジンの文
    pub fn text(&self, p: &Poly) -> String {
        if p.is_zero() {
            return "0".into();
        }
        let mut out = String::new();
        // 次数の高い項から
        let mut terms: Vec<_> = p.0.iter().collect();
        terms.sort_by_key(|(k, _)| std::cmp::Reverse(k.iter().map(|(_, e)| *e).sum::<u32>()));
        for (key, c) in terms {
            let minus = *c < Rat::ZERO;
            if minus {
                out.push('-');
            } else if !out.is_empty() {
                out.push('+');
            }
            let size = if minus { -c.clone() } else { c.clone() };
            let mut factors = Vec::new();
            if size != Rat::ONE || key.is_empty() {
                factors.push(match as_int(&size) {
                    Some(n) => n.to_string(),
                    None => format!("(({})/({}))", size.numerator(), size.denominator()),
                });
            }
            for (k, e) in key {
                let a = &self.atoms[*k].0;
                factors.push(if *e == 1 { a.clone() } else { format!("{a}^({e})") });
            }
            out.push_str(&factors.join("*"));
        }
        out
    }

    /// 複素数の値の文 `(P)+i*(Q)`
    fn whole(&self, v: &Pair) -> String {
        if v.1.is_zero() { format!("({})", self.text(&v.0)) } else { format!("(({})+i*({}))", self.text(&v.0), self.text(&v.1)) }
    }

    /// 分けられない値 `text` の実部と虚部
    pub fn opaque(&mut self, text: &str, from: &[&Poly]) -> Pair {
        (self.part(format!("Re({text})"), from), self.part(format!("Im({text})"), from))
    }

    fn product(&mut self, a: &Pair, b: &Pair) -> Pair {
        let parts = || Some((a.0.mul(&b.0)?.sub(&a.1.mul(&b.1)?), a.0.mul(&b.1)?.add(&a.1.mul(&b.0)?)));
        parts().unwrap_or_else(|| {
            let text = format!("{}*{}", self.whole(a), self.whole(b));
            self.opaque(&text, &[&a.0, &a.1, &b.0, &b.1])
        })
    }

    /// |v|² = P² + Q²
    fn square(&mut self, v: &Pair) -> Poly {
        let done = v.0.mul(&v.0).zip(v.1.mul(&v.1)).map(|(a, b)| a.add(&b));
        done.unwrap_or_else(|| {
            let text = format!("(({})^(2)+({})^(2))", self.text(&v.0), self.text(&v.1));
            self.part(text, &[&v.0, &v.1])
        })
    }

    fn quotient(&mut self, a: &Pair, b: &Pair) -> Pair {
        if let (true, Some(c)) = (b.1.is_zero(), b.0.as_constant().filter(|c| !c.is_zero())) {
            let k = Rat::ONE / c;
            return (a.0.scale(&k), a.1.scale(&k));
        }
        let (top, below) = if b.1.is_zero() { (a.clone(), b.0.clone()) } else { (self.product(a, &(b.0.clone(), b.1.neg())), self.square(b)) };
        let text = format!("(1/({}))", self.text(&below));
        let inverse = self.part(text, &[&below]);
        self.product(&top, &(inverse, Poly::default()))
    }

    fn power(&mut self, base: &Pair, k: u32) -> Pair {
        if k > MAX_POWER {
            let text = format!("{}^({k})", self.whole(base));
            return if base.1.is_zero() { (self.part(text, &[&base.0]), Poly::default()) } else { self.opaque(&text, &[&base.0, &base.1]) };
        }
        let one = (Poly::constant(Rat::ONE), Poly::default());
        (0..k).fold(one, |p, _| self.product(&p, base))
    }

    /// 実数の値の関数 f(P)（P は実数）
    fn real(&mut self, f: &str, p: &Poly) -> Poly {
        let text = format!("{f}({})", self.text(p));
        self.part(text, &[p])
    }

    fn exp(&mut self, v: &Pair) -> Pair {
        let size = if v.0.is_zero() { Poly::constant(Rat::ONE) } else { self.real("exp", &v.0) };
        if v.1.is_zero() {
            return (size, Poly::default());
        }
        let turn = (self.real("cos", &v.1), self.real("sin", &v.1));
        self.product(&(size, Poly::default()), &turn)
    }

    /// sin・cos・sinh・cosh を、実部と虚部の関数の積に
    fn wave(&mut self, f: Func, v: &Pair) -> Pair {
        let name = f.names()[0];
        if v.1.is_zero() {
            return (self.real(name, &v.0), Poly::default());
        }
        // sin(p+iq) = sin p cosh q + i cos p sinh q、cos = cos p cosh q − i sin p sinh q、
        // sinh = sinh p cos q + i cosh p sin q、cosh = cosh p cos q + i sinh p sin q
        let ([a, b], [c, d], minus) = match f {
            Func::Sin => (["sin", "cosh"], ["cos", "sinh"], false),
            Func::Cos => (["cos", "cosh"], ["sin", "sinh"], true),
            Func::Sinh => (["sinh", "cos"], ["cosh", "sin"], false),
            _ => (["cosh", "cos"], ["sinh", "sin"], false),
        };
        let real = |p: Poly| (p, Poly::default());
        let (a, b, c, d) = (self.real(a, &v.0), self.real(b, &v.1), self.real(c, &v.0), self.real(d, &v.1));
        let re = self.product(&real(a), &real(b)).0;
        let im = self.product(&real(c), &real(d)).0;
        (re, if minus { im.neg() } else { im })
    }

    fn call(&mut self, f: Func, args: &[Expr]) -> Result<Pair, String> {
        let v: Vec<Pair> = args.iter().map(|a| self.split(a)).collect::<Result<_, _>>()?;
        let zero = Poly::default();
        if let [z] = v.as_slice() {
            match f {
                Func::Re => return Ok((z.0.clone(), zero)),
                Func::Im => return Ok((z.1.clone(), zero)),
                Func::Conj => return Ok((z.0.clone(), z.1.neg())),
                Func::Exp => return Ok(self.exp(z)),
                Func::Sin | Func::Cos | Func::Sinh | Func::Cosh => return Ok(self.wave(f, z)),
                Func::Abs if z.1.is_zero() => return Ok((self.real("abs", &z.0), zero)),
                Func::Abs => {
                    let text = format!("sqrt(({})^(2)+({})^(2))", self.text(&z.0), self.text(&z.1));
                    return Ok((self.part(text, &[&z.0, &z.1]), zero));
                }
                Func::Arg => {
                    let text = format!("arg({})", self.whole(z));
                    return Ok((self.part(text, &[&z.0, &z.1]), zero));
                }
                _ => {}
            }
        }
        let texts: Vec<String> = v.iter().map(|z| self.whole(z)).collect();
        // 場合分けなど、名前で書けない関数
        let name = f.names().first().ok_or("この形の式は、実部と虚部に分けられません")?;
        let text = format!("{name}({})", texts.join(","));
        let from: Vec<&Poly> = v.iter().flat_map(|z| [&z.0, &z.1]).collect();
        // 実数の引数で、いつも実数の値になる関数
        let total = matches!(
            f,
            Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Atan | Func::Tanh | Func::Asinh | Func::Sinc | Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Mod | Func::Min | Func::Max
        );
        if total && v.iter().all(|z| z.1.is_zero()) {
            return Ok((self.part(text, &from), zero));
        }
        Ok(self.opaque(&text, &from))
    }

    /// 展開した式（定義・Σ などの無い式）を分ける
    pub fn split(&mut self, e: &Expr) -> Result<Pair, String> {
        let zero = Poly::default();
        Ok(match e {
            Expr::Num(v) => (Poly::constant(rat_of_literal(*v).ok_or("∞ は、ここでは使えません")?), zero),
            Expr::Const(Constant::I) => (zero, Poly::constant(Rat::ONE)),
            Expr::Const(c) => {
                let name = match c {
                    Constant::Pi => "pi",
                    Constant::E => "e",
                    Constant::EulerGamma => "{eulergamma}",
                    _ => "{catalan}",
                };
                (self.named(name.into(), false), zero)
            }
            Expr::Var(v) => {
                if let Some(p) = self.letters.get(v) {
                    return Ok(p.clone());
                }
                let name = super::written(v);
                if self.complex.contains(v) {
                    return Ok(self.opaque(&name, &[]));
                }
                (self.named(name, false), zero)
            }
            Expr::Neg(a) => {
                let v = self.split(a)?;
                (v.0.neg(), v.1.neg())
            }
            Expr::Bin(BinOp::Pow, a, b) => return self.pow(a, b),
            Expr::Bin(op, a, b) => {
                let (p, q) = (self.split(a)?, self.split(b)?);
                match op {
                    BinOp::Add => (p.0.add(&q.0), p.1.add(&q.1)),
                    BinOp::Sub => (p.0.sub(&q.0), p.1.sub(&q.1)),
                    BinOp::Mul => self.product(&p, &q),
                    _ => self.quotient(&p, &q),
                }
            }
            Expr::Call(f, args) => return self.call(*f, args),
            _ => return Err("この形の式は、実部と虚部に分けられません".into()),
        })
    }

    fn pow(&mut self, a: &Expr, b: &Expr) -> Result<Pair, String> {
        let k = self.split(b)?;
        let whole = k.0.as_constant().filter(|_| k.1.is_zero()).and_then(|c| as_int(&c)).and_then(|n| i64::try_from(&n).ok());
        if let Some(n) = whole {
            let size = u32::try_from(n.unsigned_abs()).map_err(|_| "指数が大きすぎます")?;
            let done = match a {
                // |z|² = z z̄ は √ を開いて
                Expr::Call(Func::Abs, args) if size % 2 == 0 && args.len() == 1 => {
                    let v = self.split(&args[0])?;
                    let s = self.square(&v);
                    self.power(&(s, Poly::default()), size / 2)
                }
                _ => {
                    let v = self.split(a)?;
                    self.power(&v, size)
                }
            };
            return Ok(if n < 0 { self.quotient(&(Poly::constant(Rat::ONE), Poly::default()), &done) } else { done });
        }
        if matches!(a, Expr::Const(Constant::E)) {
            return Ok(self.exp(&k));
        }
        let v = self.split(a)?;
        let text = format!("{}^{}", self.whole(&v), self.whole(&k));
        Ok(self.opaque(&text, &[&v.0, &v.1, &k.0, &k.1]))
    }
}
