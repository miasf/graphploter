//! 単純テンソルの和の式 $\sum_r a_r\otimes b_r\otimes c_r$・$\frac1h\big((a+hb)^{\otimes3}-a^{\otimes3}\big)$ の、ちょうどの成分。
//!
//! 成分は、決めていない文字のローラン多項式（指数は負でもよい）で、係数は [`Rad`]。$h\to0$ の極限は、h の負の冪が全部消えたときの
//! 定数項なので、数を近づけて試さずに決まる。
//!
//! 行列（⟦…⟧ と、行列の名前）が ⊗ に入る式は、今までどおりクロネッカー積の行なので、ここでは読まない（[`Halt::Not`]）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use fieldnum::tensor_ranks::Simple;

use crate::eval::Params;
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::exact::radical_field::Rad;
use crate::exact::term::{Atom, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, KRONECKER, KRONECKER_POWER};

/// ここで読めなかった理由
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Halt {
    /// テンソルの式ではない（今までの道へ）
    Not,
    /// テンソルの式だが、計算できない
    Fail(String),
}

/// 厳密な数にならない値（$\sin1$・$\pi$）を運ぶ文字の頭
pub(crate) const OPAQUE: &str = "#";

type Got<T> = Result<T, Halt>;

fn fail<T>(why: impl Into<String>) -> Got<T> {
    Err(Halt::Fail(why.into()))
}

/// 文字と指数の並び（0 の指数は入れない）→ 係数（0 は入れない）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Letters(BTreeMap<BTreeMap<String, i64>, Rad>);

impl Letters {
    pub fn number(c: Rad) -> Letters {
        Letters([(BTreeMap::new(), c)].into_iter().filter(|x| !x.1.is_zero()).collect_tree())
    }

    pub fn letter(name: &str) -> Letters {
        Letters([([(name.to_string(), 1)].into_iter().collect_tree(), Rad::rational(Rat::ONE))].into_iter().collect_tree())
    }

    /// 土台（[`crate::tensors`]）の成分から。厳密な数にならない部分は、中身の分からない 1 つの文字（[`OPAQUE`]）
    fn of_term(t: &Term, slider: &dyn Fn(&str) -> Option<Rad>) -> Letters {
        let number = |c: Rad| Letters::number(c);
        match t {
            Term::Num(q) => number(Rad::rational(q.clone())),
            Term::Atom(Atom::I) => number(Rad::i()),
            Term::Sym(n) => slider(n).map_or_else(|| Letters::letter(n), number),
            Term::Add(v) => v.iter().fold(Letters::default(), |s, x| s.add(&Letters::of_term(x, slider))),
            Term::Mul(v) => v.iter().fold(number(Rad::rational(Rat::ONE)), |s, x| s.mul(&Letters::of_term(x, slider))),
            Term::Pow(b, e) => {
                let whole = e.as_rat().and_then(as_int).and_then(|n| i64::try_from(n).ok()).filter(|n| n.abs() <= 200);
                let power = whole.and_then(|n| {
                    let b = Letters::of_term(b, slider);
                    let b = if n < 0 { b.inverse().ok()? } else { b };
                    Some((0..n.abs()).fold(number(Rad::rational(Rat::ONE)), |p, _| p.mul(&b)))
                });
                power.or_else(|| Rad::of_term(t).map(number)).unwrap_or_else(|| Letters::letter(&format!("{OPAQUE}{t:?}")))
            }
            _ => Letters::letter(&format!("{OPAQUE}{t:?}")),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 文字の無い数
    pub fn constant(&self) -> Option<Rad> {
        match self.0.iter().next() {
            None => Some(Rad::default()),
            Some((k, c)) if self.0.len() == 1 && k.is_empty() => Some(c.clone()),
            _ => None,
        }
    }

    pub fn add(&self, o: &Letters) -> Letters {
        let mut out = self.0.clone();
        for (k, c) in &o.0 {
            let sum = out.remove(k).map_or(c.clone(), |x| x.add(c));
            if !sum.is_zero() {
                out.insert(k.clone(), sum);
            }
        }
        Letters(out)
    }

    pub fn mul(&self, o: &Letters) -> Letters {
        let mut out = Letters::default();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let mut k = a.clone();
                for (n, e) in b {
                    *k.entry(n.clone()).or_insert(0) += e;
                }
                k.retain(|_, e| *e != 0);
                out = out.add(&Letters([(k, x.mul(y))].into_iter().filter(|x| !x.1.is_zero()).collect_tree()));
            }
        }
        out
    }

    /// 逆数（項が 1 つのときだけ。$1/(1+h)$ は多項式にならない）
    fn inverse(&self) -> Got<Letters> {
        let mut it = self.0.iter();
        let (Some((k, c)), None) = (it.next(), it.next()) else {
            return if self.is_zero() { fail("0 で割っています") } else { fail("文字の入った和で割る式は、ここでは計算しません") };
        };
        let Some(c) = c.inverse() else { return fail("割る数が複雑すぎます") };
        Ok(Letters([(k.iter().map(|(n, e)| (n.clone(), -e)).collect_tree(), c)].into_iter().collect_tree()))
    }

    /// `h → 0` の値: h の負の冪があれば、そのいちばん低い指数を Err で
    fn limit(&self, h: &str) -> Result<Letters, i64> {
        let power = |k: &BTreeMap<String, i64>| k.get(h).copied().unwrap_or(0);
        let low = self.0.keys().map(power).min().unwrap_or(0);
        if low < 0 { Err(low) } else { Ok(Letters(self.0.iter().filter(|(k, _)| power(k) == 0).map(|(k, c)| (k.clone(), c.clone())).collect_tree())) }
    }

    /// `h` の冪ごとの係数（ほかの文字は残らないとき）
    pub fn powers(&self, h: &str) -> Option<BTreeMap<i64, Rad>> {
        self.0.iter().map(|(k, c)| (k.keys().all(|n| n == h)).then(|| (k.get(h).copied().unwrap_or(0), c.clone()))).collect()
    }

    /// 変数 x・y・z（`n` 個まで）の多項式の、指数の並び → 係数。ほかの文字か負の冪があれば None
    pub fn form(&self, n: usize) -> Option<BTreeMap<Vec<usize>, Rad>> {
        let one = |(k, c): (&BTreeMap<String, i64>, &Rad)| {
            let mut e = vec![0; n];
            for (v, p) in k {
                let at = ["x", "y", "z"].iter().position(|x| x == v).filter(|i| *i < n)?;
                e[at] = usize::try_from(*p).ok()?;
            }
            Some((e, c.clone()))
        };
        self.0.iter().map(one).collect()
    }

    /// 計算エンジンの式の文
    pub fn engine(&self) -> String {
        let letter = |(n, e): (&String, &i64)| format!("*{}^({e})", crate::generic::written(n));
        if self.0.is_empty() { "0".into() } else { self.0.iter().map(|(k, c)| format!("({}){}", c.engine(), k.iter().map(letter).collect::<String>())).collect::<Vec<_>>().join("+") }
    }

    /// 文字 h だけの式の、小数の値
    pub fn at(&self, h: f64) -> (f64, f64) {
        self.0.iter().fold((0.0, 0.0), |s, (k, c)| {
            let (z, p) = (super::surds::approx(c), h.powi(k.values().sum::<i64>() as i32));
            (s.0 + z.0 * p, s.1 + z.1 * p)
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys().flat_map(|k| k.keys())
    }
}

/// 値: 形（数なら軸 0 本）と、行優先の成分
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Value {
    pub shape: Vec<usize>,
    pub items: Vec<Letters>,
    /// 式に書いた単純テンソルの項（軸ごとのベクトル）。成分だけで決めたテンソルが入っていれば None
    pub terms: Option<Vec<Simple<Letters>>>,
}

impl Value {
    fn number(c: Letters) -> Value {
        Value { shape: Vec::new(), items: vec![c], terms: None }
    }

    /// 文字 `name` の逆数
    pub fn reciprocal(name: &str) -> Value {
        Value::number(Letters([([(name.to_string(), -1)].into_iter().collect_tree(), Rad::rational(Rat::ONE))].into_iter().collect_tree()))
    }

    fn vector(items: Vec<Letters>) -> Value {
        Value { shape: vec![items.len()], terms: Some(vec![vec![items.clone()]]), items }
    }

    /// 成分だけで決めたテンソル
    pub fn fixed(shape: Vec<usize>, items: Vec<Rad>) -> Value {
        let items: Vec<Letters> = items.into_iter().map(Letters::number).collect();
        if shape.len() == 1 { Value::vector(items) } else { Value { shape, items, terms: None } }
    }

    /// 土台で読んだテンソル（成分は行優先）
    pub fn of_cells(shape: Vec<usize>, cells: &[Term], slider: &dyn Fn(&str) -> Option<Rad>) -> Value {
        let items: Vec<Letters> = cells.iter().map(|c| Letters::of_term(c, slider)).collect();
        if shape.len() == 1 { Value::vector(items) } else { Value { shape, items, terms: None } }
    }

    /// 式に書いた単純テンソルの項の数
    pub fn count(&self) -> Option<usize> {
        self.terms.as_ref().map(Vec::len)
    }

    /// 文字の無い成分。残っていれば、その文字
    pub fn constants(&self) -> Result<Vec<Rad>, Vec<String>> {
        let mut left: Vec<String> = self.items.iter().flat_map(Letters::names).cloned().collect();
        left.sort();
        left.dedup();
        if left.is_empty() { Ok(self.items.iter().filter_map(Letters::constant).collect()) } else { Err(left) }
    }

    fn scaled(&self, c: &Letters) -> Value {
        let mut terms = self.terms.clone();
        terms.iter_mut().flatten().for_each(|t| t[0].iter_mut().for_each(|x| *x = x.mul(c)));
        Value { shape: self.shape.clone(), items: self.items.iter().map(|x| x.mul(c)).collect(), terms }
    }

    fn plus(&self, o: &Value) -> Got<Value> {
        if self.shape != o.shape {
            let size = |v: &Value| if v.shape.is_empty() { "数".to_string() } else { format!("形 {}", super::answers::size(&v.shape)) };
            return fail(format!("{} と{} は足せません", size(self), size(o)));
        }
        let items: Vec<Letters> = self.items.iter().zip(&o.items).map(|(a, b)| a.add(b)).collect();
        if self.shape.len() == 1 {
            return Ok(Value::vector(items));
        }
        let terms = self.terms.as_ref().zip(o.terms.as_ref()).map(|(a, b)| [a.as_slice(), b].concat());
        Ok(Value { shape: self.shape.clone(), items, terms })
    }

    /// 成分ごとの差（形は同じ）
    pub fn minus(&self, o: &Value) -> Value {
        let minus = Letters::number(Rad::rational(-Rat::ONE));
        Value { shape: self.shape.clone(), items: self.items.iter().zip(&o.items).map(|(a, b)| a.add(&b.mul(&minus))).collect(), terms: None }
    }

    fn tensor(&self, o: &Value) -> Value {
        Value {
            shape: [self.shape.as_slice(), &o.shape].concat(),
            items: self.items.iter().flat_map(|a| o.items.iter().map(move |b| a.mul(b))).collect(),
            terms: self.terms.as_ref().zip(o.terms.as_ref()).map(|(a, b)| a.iter().flat_map(|x| b.iter().map(move |y| [x.as_slice(), y].concat())).collect()),
        }
    }

    /// 全部の成分の `h → 0` の極限。発散する成分があれば、その番号（平ら）と指数
    pub fn limit(&self, h: &str) -> Result<Value, (usize, i64)> {
        let items = self.items.iter().enumerate().map(|(n, x)| x.limit(h).map_err(|low| (n, low))).collect::<Result<_, _>>()?;
        Ok(Value { shape: self.shape.clone(), items, terms: None })
    }
}

/// 名前の値の引き先
pub(crate) trait Names {
    /// 名前の値。`Ok(None)` なら、決めていない文字
    fn value(&self, name: &str) -> Got<Option<Value>>;
    /// 関数の定義 `S(h)=…` の、仮の引数と右辺
    fn function(&self, name: &str) -> Option<(Vec<String>, Expr)>;
    /// 名前 `name` の定義の中へ入る。もう中にいれば（自分を使う定義）false
    fn enter(&self, name: &str) -> bool;
    /// いちばん内側の定義から出る
    fn leave(&self);
}

/// 文字の多項式の環（文字の残った成分のまま、超行列式を展開する）
pub(crate) struct Words;

impl fieldnum::canonical::Ring for Words {
    type E = Letters;
    fn zero(&self) -> Letters {
        Letters::default()
    }
    fn one(&self) -> Letters {
        Letters::number(Rad::rational(Rat::ONE))
    }
    fn add(&self, a: &Letters, b: &Letters) -> Letters {
        a.add(b)
    }
    fn neg(&self, a: &Letters) -> Letters {
        a.mul(&Letters::number(Rad::rational(-Rat::ONE)))
    }
    fn mul(&self, a: &Letters, b: &Letters) -> Letters {
        a.mul(b)
    }
}

/// スライダーの値（小数は、書いた 10 進のままの分数）
pub(crate) fn slider(name: &str, params: &Params) -> Option<Rad> {
    let v = params.get(name)?;
    let part = |x: f64| rat_of_literal(x).map(Rad::rational);
    Some(part(v.re)?.add(&part(v.im)?.mul(&Rad::i())))
}

pub(crate) fn eval(e: &Expr, names: &dyn Names, bound: &mut Vec<(String, Value)>) -> Got<Value> {
    let number = |c: Rad| Ok(Value::number(Letters::number(c)));
    let whole = |v: &Value| (v.shape.is_empty()).then(|| v.items[0].constant()?.as_rational()).flatten().and_then(|q| i64::try_from(as_int(&q)?).ok());
    match e {
        Expr::Num(v) => match rat_of_literal(*v) {
            Some(q) => number(Rad::rational(q)),
            None => fail("有限の数だけで書いてください"),
        },
        Expr::Const(Constant::I) => number(Rad::i()),
        // 厳密な数にならない値は、中身の分からない 1 つの文字として運ぶ（形と、決まる成分は分かる）
        Expr::Const(_) => Ok(Value::number(Letters::letter(&format!("{OPAQUE}{e:?}")))),
        Expr::Var(n) => {
            if let Some((_, v)) = bound.iter().rev().find(|b| b.0 == *n) {
                return Ok(v.clone());
            }
            Ok(names.value(n)?.unwrap_or_else(|| Value::number(Letters::letter(n))))
        }
        // a_(r): 番号を入れた名前 a1
        Expr::Index { name, index } => {
            let Some(k) = whole(&eval(index, names, bound)?) else { return Err(Halt::Not) };
            match names.value(&format!("{name}{k}"))? {
                Some(v) => Ok(v),
                None => fail(format!("{name}_{k} が決まっていません")),
            }
        }
        Expr::Apply { name, primes: 0, args } => {
            let Some((params, body)) = names.function(name).filter(|f| f.0.len() == args.len()) else { return Err(Halt::Not) };
            let given = args.iter().map(|a| eval(a, names, bound)).collect::<Got<Vec<_>>>()?;
            if !names.enter(name) {
                return Err(Halt::Not);
            }
            // 定義の中からは、外の束縛は見えない
            let v = eval(&body, names, &mut params.into_iter().zip(given).collect());
            names.leave();
            v
        }
        Expr::Neg(a) => Ok(eval(a, names, bound)?.scaled(&Letters::number(Rad::rational(-Rat::ONE)))),
        Expr::Bin(BinOp::Add, a, b) => {
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            x.plus(&y)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            x.plus(&y.scaled(&Letters::number(Rad::rational(-Rat::ONE))))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            match (x.shape.is_empty(), y.shape.is_empty()) {
                (true, _) => Ok(y.scaled(&x.items[0])),
                (_, true) => Ok(x.scaled(&y.items[0])),
                _ => Err(Halt::Not),
            }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            if !y.shape.is_empty() {
                return Err(Halt::Not);
            }
            Ok(x.scaled(&y.items[0].inverse()?))
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            if !x.shape.is_empty() {
                return Err(Halt::Not);
            }
            let half = y.items[0].constant().and_then(|c| c.as_rational());
            match (whole(&y), half) {
                (Some(k), _) if k.abs() <= 200 => {
                    let base = if k < 0 { x.items[0].inverse()? } else { x.items[0].clone() };
                    Ok(Value::number((0..k.abs()).fold(Letters::number(Rad::rational(Rat::ONE)), |p, _| p.mul(&base))))
                }
                (_, Some(q)) if q == Rat::ONE / Rat::from(2) => root(&x),
                _ => Err(Halt::Not),
            }
        }
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => root(&eval(&args[0], names, bound)?),
        // sin 1 など。束縛した文字の値まで同じなら、同じ数
        Expr::Call(_, args) => {
            for a in args {
                if !eval(a, names, bound)?.shape.is_empty() {
                    return Err(Halt::Not);
                }
            }
            Ok(Value::number(Letters::letter(&format!("{OPAQUE}{e:?}{bound:?}"))))
        }
        Expr::Tuple(items) => {
            let parts = items.iter().map(|x| eval(x, names, bound)).collect::<Got<Vec<_>>>()?;
            if parts.iter().any(|p| !p.shape.is_empty()) {
                return Err(Halt::Not);
            }
            Ok(Value::vector(parts.into_iter().map(|mut p| p.items.remove(0)).collect()))
        }
        Expr::Op { op, args } if op == KRONECKER => {
            let [a, b] = &args[..] else { return Err(Halt::Not) };
            let (x, y) = both(eval(a, names, bound), eval(b, names, bound))?;
            // 決めていない文字どうしの ⊗ は、今までの道の答え（誤りの文も）
            if x.shape.is_empty() || y.shape.is_empty() { Err(Halt::Not) } else { Ok(x.tensor(&y)) }
        }
        Expr::Op { op, args } if op == KRONECKER_POWER => {
            let [a, n] = &args[..] else { return Err(Halt::Not) };
            let (x, n) = (eval(a, names, bound)?, whole(&eval(n, names, bound)?));
            let Some(n) = n.filter(|n| *n >= 1) else { return fail("⊗ の累乗の指数は、1 以上の整数にしてください") };
            if x.items.len() > 1 && (x.items.len() as f64).powf(n as f64) > 1e6 {
                return fail(super::answers::LARGE);
            }
            if x.shape.is_empty() { Err(Halt::Not) } else { Ok((1..n).fold(x.clone(), |p, _| p.tensor(&x))) }
        }
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => {
            let ends = (whole(&eval(&args[0], names, bound)?), whole(&eval(&args[1], names, bound)?));
            let (Some(a), Some(b)) = ends else { return Err(Halt::Not) };
            if b < a || b - a > 10_000 {
                return Err(Halt::Not);
            }
            let mut out: Option<Value> = None;
            for k in a..=b {
                bound.push((var.clone(), Value::number(Letters::number(Rad::rational(Rat::from(k))))));
                let v = eval(body, names, bound);
                bound.pop();
                out = Some(match out {
                    None => v?,
                    Some(s) => s.plus(&v?)?,
                });
            }
            out.ok_or(Halt::Not)
        }
        _ => Err(Halt::Not),
    }
}

/// 2 つの答え。テンソルの式でない側（行列など）があれば、計算できない理由よりそちらを先に
fn both(a: Got<Value>, b: Got<Value>) -> Got<(Value, Value)> {
    match (a, b) {
        (Err(Halt::Not), _) | (_, Err(Halt::Not)) => Err(Halt::Not),
        (a, b) => Ok((a?, b?)),
    }
}

fn root(x: &Value) -> Got<Value> {
    if !x.shape.is_empty() {
        return Err(Halt::Not);
    }
    match x.items[0].constant().and_then(|c| c.sqrt()) {
        Some(r) => Ok(Value::number(Letters::number(r))),
        None => fail("根号の中が複雑すぎて、厳密な成分にできません"),
    }
}
