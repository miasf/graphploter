//! ベクトルの内積・大きさ、根号・絶対値・三角比の入った等式を、上の行の等式の下で決める。
//!
//! | 上の行 | この行 |
//! |---|---|
//! | $\lvert\vec a\rvert=2,\ \lvert\vec b\rvert=3,\ \vec a\cdot\vec b=1$ | $\lvert\vec a+\vec b\rvert=\sqrt{15}$ |
//! | $\vec p=\frac{n\vec a+m\vec b}{m+n}$ | $n(\vec p-\vec a)=m(\vec b-\vec p)$ |
//! | $\overrightarrow{OG}=\frac13(\overrightarrow{OA}+\overrightarrow{OB}+\overrightarrow{OC})$ | $\overrightarrow{GA}+\overrightarrow{GB}+\overrightarrow{GC}=\vec0$ |
//! | $S=\frac12bc\sin A,\ a=2R\sin A$ | $S=\frac{abc}{4R}$ |
//! | $d=\frac{\lvert ax_0+by_0+c\rvert}{\sqrt{a^2+b^2}}$ | $d^2(a^2+b^2)=(ax_0+by_0+c)^2$ |
//!
//! 1. ベクトルは、文字の 1 次結合で持つ。$\overrightarrow{AB}$ は位置ベクトルの差。内積 $\vec a\cdot\vec b$・$\lvert\vec a\rvert^2$ は新しい数の文字（グラム行列の成分）
//!    なので、どの次元でも通用する。外積か成分 $(a_1,a_2)$ のある文では、成分の文字にする
//! 2. 大きさ・絶対値・根号は、平方の決まった 0 以上の文字、$\sin A$・$\cos A$ は平方の和が 1 の文字
//! 3. 「文字 = 式」の条件で文字を消し、残りの条件と結論を多項式にして、[`super::given_equations`] と同じ計算（結論の否定が条件と両立しないなら真、
//!    結論が条件と両立しないなら偽）
//!
//! 条件を満たす値によって変わるときは、整数の小さい組で反例を探し、見つからなければ答えない

mod defining;

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::given_equations::apart;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{parse_formula, BinOp, Chain, Constant, Expr, Formula, Rel, Tok};
use crate::textbook::chance::poly::{Frac, Poly};

/// 変数の数
const MOST: usize = 14;

fn num(n: i64) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

fn var(n: &str) -> Frac {
    Frac::of(Poly::var(n))
}

fn constant(f: &Frac) -> Option<Rat> {
    f.letters().is_empty().then(|| f.eval(&|_| None)).flatten()
}

/// 分母が数なら、払っておく
fn tidy(f: Frac) -> Frac {
    match f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten() {
        Some(d) if d != Rat::ZERO && d != Rat::ONE => Frac::of(f.0.scale(&(Rat::ONE / d))),
        _ if f.0.is_zero() => num(0),
        _ => f,
    }
}

type Sum = BTreeMap<String, Frac>;

/// 式の値: 数か、ベクトル（文字の 1 次結合）
#[derive(Clone, Debug)]
enum Value {
    Number(Frac),
    Vector(Sum),
}

/// ベクトルの文字 `vec_a` の a・`vec_e1` の e1・`vec_AB` の A, B
fn arrow(n: &str) -> Option<&str> {
    let n = n.strip_prefix("vec_")?;
    let b = n.as_bytes();
    if b.len() > 1 && b[0].is_ascii_lowercase() && b[1..].iter().all(u8::is_ascii_digit) {
        return Some(n);
    }
    (b.len() == 1 && b[0].is_ascii_lowercase() || b.len() == 2 && b.iter().all(u8::is_ascii_uppercase) && b[0] != b[1]).then_some(n)
}

/// 点 2 つの名前 AB か
fn points(p: &str) -> bool {
    p.len() == 2 && p.bytes().all(|b| b.is_ascii_uppercase())
}

/// 数の文字: 1 文字・ギリシャ文字と、番号の付いた文字
fn scalar(n: &str) -> bool {
    let (head, sub) = n.split_once('_').unwrap_or((n, ""));
    let head = head.trim_end_matches(|c: char| c.is_ascii_digit());
    if matches!(head, "e" | "i") {
        return false;
    }
    let named = head.len() == 1 && head.starts_with(|c: char| c.is_ascii_alphabetic()) || crate::parser::is_greek_letter(head) || head == "ell";
    named && !matches!(n, "e" | "i" | "O") && sub.len() <= 2 && sub.chars().all(|c| c.is_ascii_alphanumeric())
}

/// 平方の決まった 0 以上の文字
#[derive(Clone)]
struct Root {
    name: String,
    square: Frac,
}

/// 読む場
struct Field {
    /// 位置ベクトルの始点にした点（零ベクトル）
    origin: Option<String>,
    /// 成分で計算するときの次元
    axes: Option<usize>,
    roots: RefCell<Vec<Root>>,
    /// 三角関数の中の角
    angles: RefCell<Vec<(Expr, String)>>,
    /// 正と分かっている文字
    positive: Vec<String>,
}

impl Field {
    fn plus(a: &Sum, b: &Sum, by: &Frac) -> Option<Sum> {
        let mut out = a.clone();
        for (n, c) in b {
            let c = c.mul(by)?;
            let sum = match out.remove(n) {
                Some(d) => tidy(d.add(&c)?),
                None => tidy(c),
            };
            if !sum.0.is_zero() {
                out.insert(n.clone(), sum);
            }
        }
        Some(out)
    }

    fn letter(&self, n: &str) -> Sum {
        if self.origin.as_deref() == Some(n) {
            return Sum::new();
        }
        match self.axes {
            Some(d) => (1..=d).map(|k| (format!("#{k}"), var(&format!("{n}#{k}")))).collect_tree(),
            None => Sum::from([(n.to_string(), num(1))]),
        }
    }

    fn dot(a: &Sum, b: &Sum) -> Option<Frac> {
        let mut out = num(0);
        for (m, c) in a {
            for (n, d) in b {
                let g = match (m.starts_with('#'), n.starts_with('#')) {
                    (true, true) if m == n => num(1),
                    (true, true) => continue,
                    (false, false) => var(&format!("#g{}|{}", m.min(n), m.max(n))),
                    _ => return None,
                };
                out = tidy(out.add(&c.mul(d)?.mul(&g)?)?);
            }
        }
        Some(out)
    }

    fn cross(a: &Sum, b: &Sum) -> Option<Sum> {
        let at = |v: &Sum, k: usize| v.get(&format!("#{k}")).cloned().unwrap_or_else(|| num(0));
        let mut out = Sum::new();
        for (k, i, j) in [(1, 2, 3), (2, 3, 1), (3, 1, 2)] {
            let c = tidy(at(a, i).mul(&at(b, j))?.sub(&at(a, j).mul(&at(b, i))?)?);
            if !c.0.is_zero() {
                out.insert(format!("#{k}"), c);
            }
        }
        Some(out)
    }

    /// いつも 0 以上か（大きさ・根号・正の文字の積の和、平方の和）
    fn nonnegative(&self, f: &Frac) -> bool {
        let roots = self.roots.borrow();
        let fine = |p: &Poly| p.0.iter().all(|(k, c)| *c > Rat::ZERO && k.iter().all(|(n, e)| e % 2 == 0 && !n.starts_with("#g") || roots.iter().any(|r| r.name == *n) || self.positive.contains(n) || n.strip_prefix("#g").and_then(|g| g.split_once('|')).is_some_and(|(a, b)| a == b)));
        fine(&f.0) && fine(&f.1)
    }

    /// 平方が `square` の、0 以上の数
    fn root(&self, square: Frac) -> Option<Frac> {
        let square = tidy(square);
        if let Some(c) = constant(&square) {
            if c < Rat::ZERO {
                return None;
            }
            let whole = |v: crate::exact::num::Int| -> Option<i64> {
                let v = i64::try_from(v).ok()?;
                let r = (v as f64).sqrt().round() as i64;
                (r.checked_mul(r)? == v).then_some(r)
            };
            if let Some((a, b)) = whole(c.numerator().clone()).zip(whole(crate::exact::num::Int::from(c.denominator().clone()))) {
                return Some(Frac::of(Poly::num(Rat::from(a) / Rat::from(b))));
            }
        }
        // 正の 1 項の平方 √(r²) = r
        if let (1, true) = (square.0 .0.len(), square.1.letters().is_empty()) {
            let (k, c) = square.0 .0.iter().next()?;
            let fine = |n: &String| self.positive.contains(n) || self.roots.borrow().iter().any(|r| r.name == *n);
            if *c == Rat::ONE && !k.is_empty() && k.iter().all(|(n, e)| e % 2 == 0 && fine(n)) {
                return k.iter().try_fold(num(1), |f, (n, e)| f.mul(&var(n).pow(e / 2)?));
            }
        }
        let mut all = self.roots.borrow_mut();
        if let Some(r) = all.iter().find(|r| r.square.same(&square) == Some(true)) {
            return Some(var(&r.name));
        }
        let name = format!("#r{}", all.len());
        all.push(Root { name: name.clone(), square });
        Some(var(&name))
    }

    /// 平方の分かっている文字の、2 乗以上を直す
    fn folded(&self, f: &Frac) -> Option<Frac> {
        let mut f = f.clone();
        for _ in 0..4 {
            let roots = self.roots.borrow().clone();
            let mut changed = false;
            let mut one = |p: &Poly| -> Option<Frac> {
                let mut out = num(0);
                for (k, c) in &p.0 {
                    let mut key = k.clone();
                    let mut term = num(1);
                    for (n, e) in k {
                        let square = match n.strip_prefix("#s") {
                            Some(a) => Some(num(1).sub(&var(&format!("#c{a}")).pow(2)?)?),
                            None => roots.iter().find(|r| r.name == *n).map(|r| r.square.clone()),
                        };
                        if let Some(s) = square.filter(|_| *e >= 2) {
                            term = term.mul(&s.pow(e / 2)?)?;
                            if e % 2 == 0 { key.remove(n) } else { key.insert(n.clone(), 1) };
                            changed = true;
                        }
                    }
                    out = out.add(&term.mul(&Frac::of(Poly(BTreeMap::from([(key, c.clone())]))))?)?;
                }
                Some(out)
            };
            let (a, b) = (one(&f.0)?, one(&f.1)?);
            f = tidy(a.div(&b)?);
            if !changed {
                break;
            }
        }
        Some(f)
    }

    fn number(&self, e: &Expr) -> Option<Frac> {
        match self.value(e)? {
            Value::Number(f) => Some(f),
            Value::Vector(_) => None,
        }
    }

    fn value(&self, e: &Expr) -> Option<Value> {
        use Value::{Number, Vector};
        Some(match e {
            Expr::Num(v) => Number(Frac::of(Poly::num(rat_of_literal(*v)?))),
            // 円周率は、正の数の文字（等式は π のままで比べ、反例では値を入れる）
            Expr::Const(Constant::Pi) => Number(var("π")),
            Expr::Var(n) => match arrow(n) {
                Some(p) if points(p) => Vector(Field::plus(&self.letter(&format!("vec_{}", &p[1..])), &self.letter(&format!("vec_{}", &p[..1])), &num(-1))?),
                Some(_) => Vector(self.letter(n)),
                None if scalar(n) => Number(var(n)),
                None => return None,
            },
            Expr::Neg(a) => match self.value(a)? {
                Number(f) => Number(f.neg()),
                Vector(v) => Vector(Field::plus(&Sum::new(), &v, &num(-1))?),
            },
            Expr::Tuple(v) if self.axes == Some(v.len()) => {
                let mut out = Sum::new();
                for (k, e) in v.iter().enumerate() {
                    let c = tidy(self.number(e)?);
                    if !c.0.is_zero() {
                        out.insert(format!("#{}", k + 1), c);
                    }
                }
                Vector(out)
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let sign = num(if *op == BinOp::Add { 1 } else { -1 });
                match (self.value(a)?, self.value(b)?) {
                    (Number(a), Number(b)) => Number(tidy(a.add(&b.mul(&sign)?)?)),
                    (Vector(a), Vector(b)) => Vector(Field::plus(&a, &b, &sign)?),
                    // $\vec0$ は数の 0 で届く
                    (Vector(a), Number(b)) if b.0.is_zero() => Vector(a),
                    (Number(a), Vector(b)) if a.0.is_zero() => Vector(Field::plus(&Sum::new(), &b, &sign)?),
                    _ => return None,
                }
            }
            Expr::Bin(BinOp::Mul, a, b) => match (self.value(a)?, self.value(b)?) {
                (Number(a), Number(b)) => Number(self.folded(&a.mul(&b)?)?),
                // 大文字とベクトルの積 $A\vec v$ は、行列の文
                (Number(k), Vector(_)) | (Vector(_), Number(k)) if k.letters().iter().any(|n| n.starts_with(|c: char| c.is_ascii_uppercase())) => return None,
                (Number(k), Vector(v)) | (Vector(v), Number(k)) => Vector(Field::plus(&Sum::new(), &v, &k)?),
                (Vector(a), Vector(b)) => Number(Field::dot(&a, &b)?),
            },
            Expr::Bin(BinOp::Div, a, b) => {
                let one = num(1).div(&self.number(b)?)?;
                match self.value(a)? {
                    Number(a) => Number(tidy(a.mul(&one)?)),
                    Vector(v) => Vector(Field::plus(&Sum::new(), &v, &one)?),
                }
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let k: i64 = crate::exact::num::as_int(&constant(&self.number(k)?)?)?.try_into().ok()?;
                let p = match self.value(a)? {
                    Vector(v) if k == 2 => return Some(Number(Field::dot(&v, &v)?)),
                    Vector(_) => return None,
                    Number(f) => f.pow(u32::try_from(k.unsigned_abs()).ok().filter(|n| *n <= 12)?)?,
                };
                let p = self.folded(&p)?;
                Number(if k < 0 { num(1).div(&p)? } else { p })
            }
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("norm", [a]) => match self.value(a)? {
                    Vector(v) => Number(self.root(Field::dot(&v, &v)?)?),
                    Number(_) => return None,
                },
                ("dot", [a, b]) => match (self.value(a)?, self.value(b)?) {
                    (Vector(a), Vector(b)) => Number(Field::dot(&a, &b)?),
                    _ => return None,
                },
                ("cross", [a, b]) if self.axes == Some(3) => match (self.value(a)?, self.value(b)?) {
                    (Vector(a), Vector(b)) => Vector(Field::cross(&a, &b)?),
                    _ => return None,
                },
                _ => return None,
            },
            // 大文字だけの |A| は、行列式・集合の要素の数・群の位数
            Expr::Call(Func::Abs, a) if matches!(a.as_slice(), [Expr::Var(n)] if n.starts_with(|c: char| c.is_ascii_uppercase())) => return None,
            Expr::Call(Func::Abs, a) if a.len() == 1 => match self.value(&a[0])? {
                Vector(v) => Number(self.root(Field::dot(&v, &v)?)?),
                Number(f) if self.nonnegative(&f) => Number(f),
                Number(f) => Number(self.root(f.pow(2)?)?),
            },
            Expr::Call(Func::Sqrt, a) if a.len() == 1 => Number(self.root(self.number(&a[0])?)?),
            Expr::Call(f @ (Func::Sin | Func::Cos | Func::Tan), a) if a.len() == 1 => {
                let (s, c) = match turn(&a[0]) {
                    Some(t) => self.special(&t)?,
                    None => {
                        let n = self.angle(&a[0])?;
                        (var(&format!("#s{n}")), var(&format!("#c{n}")))
                    }
                };
                Number(match f {
                    Func::Sin => s,
                    Func::Cos => c,
                    _ => s.div(&c)?,
                })
            }
            _ => return None,
        })
    }

    /// $\theta=t\pi$（$\frac\pi6$・$\frac\pi4$ の倍数）の正弦と余弦
    fn special(&self, t: &Rat) -> Option<(Frac, Frac)> {
        let k: i64 = crate::exact::num::as_int(&(t.clone() * Rat::from(12i64)))?.try_into().ok()?;
        let half = |f: Frac| f.mul(&num(1).div(&num(2))?);
        // 0 から π/2 までの正弦
        let sine = |k: i64| -> Option<Frac> {
            match k {
                0 => Some(num(0)),
                2 => half(num(1)),
                3 => half(self.root(num(2))?),
                4 => half(self.root(num(3))?),
                6 => Some(num(1)),
                _ => None,
            }
        };
        let k = k.rem_euclid(24);
        let (r, q) = (k % 6, k / 6);
        let (s, c) = (sine(r)?, sine(6 - r)?);
        Some(match q {
            0 => (s, c),
            1 => (c, s.neg()),
            2 => (s.neg(), c.neg()),
            _ => (c.neg(), s),
        })
    }

    /// 角は、文字 1 つのものだけ（$A+B$ は [`super::angle_equations`]）
    fn angle(&self, e: &Expr) -> Option<String> {
        let Expr::Var(n) = e else { return None };
        let mut all = self.angles.borrow_mut();
        if !all.iter().any(|a| a.0 == *e) {
            all.push((e.clone(), n.clone()));
        }
        Some(n.clone())
    }

    /// 文字と値の決まり（根号の平方・$s^2+c^2=1$）と、分母
    fn relations(&self) -> Option<(Vec<Poly>, Vec<Poly>)> {
        let (mut ps, mut dens) = (Vec::new(), Vec::new());
        for r in self.roots.borrow().iter() {
            let d = var(&r.name).pow(2)?.sub(&r.square)?;
            ps.push(d.0);
            dens.push(r.square.1.clone());
        }
        for (_, n) in self.angles.borrow().iter() {
            let d = var(&format!("#s{n}")).pow(2)?.add(&var(&format!("#c{n}")).pow(2)?)?.sub(&num(1))?;
            ps.push(d.0);
        }
        Some((ps, dens))
    }
}

/// π の有理数倍の角の、倍率
fn turn(e: &Expr) -> Option<Rat> {
    let hit = any(e, &|x| matches!(x, Expr::Const(Constant::Pi)));
    let e = e.rewrite(&|x| matches!(x, Expr::Const(Constant::Pi)).then(|| Expr::Var("π".into())));
    let f = crate::textbook::chance::poly::read(&e, &|n| (n == "π").then(|| var("π")))?;
    let d = constant(&Frac::of(f.1))?;
    let mut keys = f.0 .0.iter();
    match (keys.next(), keys.next()) {
        (None, _) => Some(Rat::ZERO),
        (Some((k, c)), None) if hit && k.len() == 1 && k.get("π") == Some(&1) => Some(c.clone() / d),
        _ => None,
    }
}

/// 等式の両辺
type Pair = (Expr, Expr);

/// 条件か結論の行
#[derive(Clone, Default)]
struct Row {
    equal: Vec<Pair>,
    unequal: Vec<Pair>,
    /// 正の文字
    positive: Vec<String>,
}

fn simple(f: &Formula, out: &mut Row) -> Option<()> {
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) if !rels.is_empty() && rels.iter().all(|r| *r == Rel::Eq) => {
            out.equal.extend(exprs.windows(2).map(|w| (w[0].clone(), w[1].clone())));
        }
        Formula::Chain(Chain { exprs, rels, .. }) => {
            // 0 < θ < π の正弦、0 < θ < π/2 の余弦も正
            if let ([Expr::Num(z), Expr::Var(n), top], [Rel::Lt | Rel::Le, Rel::Lt | Rel::Le]) = (exprs.as_slice(), rels.as_slice()) {
                let t = turn(top).filter(|_| *z == 0.0)?;
                let open = rels.iter().all(|r| *r == Rel::Lt);
                if !open || t > Rat::ONE || t <= Rat::ZERO {
                    return None;
                }
                out.positive.push(format!("#s{n}"));
                if t * Rat::from(2i64) <= Rat::ONE {
                    out.positive.push(format!("#c{n}"));
                }
                return Some(());
            }
            // r > 0
            let [Expr::Var(n), Expr::Num(z)] = exprs.as_slice() else { return None };
            (rels == &[Rel::Gt] && *z == 0.0).then(|| out.positive.push(n.clone()))?;
        }
        Formula::Ne(a, b) => out.unequal.push((a.clone(), b.clone())),
        Formula::And(v) => v.iter().try_for_each(|g| simple(g, out))?,
        _ => return None,
    }
    Some(())
}

fn names(r: &Row) -> Vec<String> {
    let mut out: Vec<String> = r.positive.iter().map(|n| n.trim_start_matches("#s").trim_start_matches("#c").to_string()).collect();
    r.equal.iter().chain(&r.unequal).for_each(|(a, b)| {
        a.collect_vars(&mut out);
        b.collect_vars(&mut out);
    });
    // 点の文字で、つながりを見る
    let mut all: Vec<String> = out.iter().flat_map(|n| match arrow(n) {
        Some(p) if points(p) => p.chars().filter(|c| *c != 'O').map(|c| format!("vec_{c}")).collect(),
        _ => vec![n.clone()],
    }).collect();
    all.sort();
    all.dedup();
    all
}

/// 式の中に、当てはまる節があるか
fn any(e: &Expr, hit: &dyn Fn(&Expr) -> bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || hit(x));
        None
    });
    found.get()
}

fn every<'a>(rows: impl Iterator<Item = &'a Row>) -> Vec<&'a Expr> {
    rows.flat_map(|r| r.equal.iter().chain(&r.unequal)).flat_map(|(a, b)| [a, b]).collect()
}

/// 行を読む。読めない文字・演算があれば None
fn row(text: &str, sheet: &Sheet) -> Option<Formula> {
    let text = numbered_arrows(text);
    let text = text.as_str();
    if text.contains(['⦃', '⟦', '[', '∈', '∉', '∣', '…', '\'', 'ʹ', '∪', '∩', '∀', '∃']) || called(text) {
        return None;
    }
    // 垂直 $\vec a\perp\vec b$ は内積 0、平行 $\vec a\parallel\vec b$ は外積 0
    let parts: Vec<String> = crate::views::set_of_sets::split(text, |c| "⇒⇔∧".contains(c)).iter().map(|p| match p.split_once('⟂').map(|x| (x, '*')).or_else(|| p.split_once('∥').map(|x| (x, '×'))) {
        Some(((a, b), by)) if text.contains("vec_") => format!("(({}){by}({})=0)", a.trim(), b.trim()),
        _ => p.to_string(),
    }).collect();
    let signs: Vec<char> = crate::views::set_of_sets::outside(text, |c| "⇒⇔∧".contains(c)).into_iter().map(|x| x.1).collect();
    let text = parts.iter().enumerate().map(|(k, p)| if k == 0 { p.clone() } else { format!("{}{p}", signs[k - 1]) }).collect::<String>();
    let text = projected(&text).unwrap_or(text);
    let text = text.as_str();
    if text.contains(['⟂', '∥']) {
        return None;
    }
    let f = parse_formula(text, &crate::expand::names()).ok()?;
    let mut all = Vec::new();
    f.collect_vars(&mut all);
    let free = |n: &String| (arrow(n).is_some() || scalar(n)) && !sheet.params.contains_key(n);
    (!all.is_empty() && all.iter().all(free)).then_some(f)
}

/// ベクトル $\vec a$ そのものと一緒にある `{vec_a}_(1)` は、その成分か
pub(super) fn parts(t: &str, sheet: &Sheet) -> bool {
    let lines = || sheet.lines.iter().map(String::as_str).chain([t]);
    ('a'..='z').map(|c| format!("{{vec_{c}}}")).any(|v| {
        let numbered = lines().any(|l| l.contains(&format!("{v}_")));
        numbered && lines().any(|l| l.match_indices(&v).any(|(k, _)| !l[k + v.len()..].starts_with('_')))
    })
}

/// 番号の付いたベクトル `{vec_e}_1`・`{vec_e}_(1)` を、1 つの名前 `{vec_e1}` に
pub(super) fn numbered_arrows(text: &str) -> String {
    let mut out = text.to_string();
    let mut from = 0;
    while let Some(k) = out[from..].find("{vec_").map(|k| k + from) {
        from = k + 5;
        let Some(end) = out[from..].find('}').map(|e| e + from) else { break };
        let rest = &out[end + 1..];
        let digits: String = rest.strip_prefix('_').map(|r| r.trim_start_matches('(').chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
        if digits.is_empty() || end - from != 1 {
            continue;
        }
        let long = format!("_({digits})");
        let used = if rest.starts_with(&long) { long.len() } else if rest.starts_with("_(") { continue } else { digits.len() + 1 };
        out = format!("{}{digits}}}{}", &out[..end], &rest[used..]);
    }
    out
}

/// 関数の値 $F(x)$・$\vec r(t)$・$f(2)$ のような、括弧の中が文字か数 1 つのもの
fn called(text: &str) -> bool {
    let Some(s) = crate::generic::Scan::new(&text.replace(['⟂', '∥'], "*")) else { return true };
    (0..s.len_tokens()).any(|k| match (s.tok(k), s.tok(k + 1)) {
        // $\rho(X,Y)$ のような 2 つの引数も
        (Some(Tok::Var(n)), Some(Tok::LParen)) => matches!(n.as_str(), "f" | "g" | "h" | "F" | "G" | "H" | "phi" | "psi") || s.close(k + 1).is_some_and(|c| c == k + 3 || !n.starts_with("vec_") && s.arguments(k + 1, c).len() > 1),
        _ => false,
    })
}

/// 正射影 $\operatorname{proj}_{\vec b}\vec a$ は $\frac{\vec a\cdot\vec b}{\vec b\cdot\vec b}\vec b$
fn projected(text: &str) -> Option<String> {
    let (before, rest) = text.split_once("{proj}_(")?;
    let (to, rest) = rest.split_once(')')?;
    let rest = rest.trim_start();
    let end = if rest.starts_with('(') { crate::views::set_of_sets::matching(rest)? + 1 } else { rest.starts_with("{vec_").then(|| rest.find('}'))?? + 1 };
    let of = &rest[..end];
    let now = format!("{before}((({of})*({to}))/(({to})*({to})))({to}){}", &rest[end..]);
    Some(projected(&now).unwrap_or(now))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

/// r と θ だけの、r について解いた式 $r=f(\theta)$（右辺に θ のあるもの）か
fn polar_curve(line: &str) -> bool {
    let Some((head, body)) = line.split_once('=') else { return false };
    if head.trim() != "r" || body.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return false;
    }
    crate::generic::Scan::new(body).is_some_and(|s| {
        let v = s.names();
        !v.is_empty() && v.iter().all(|n| n == "theta")
    })
}

/// 極座標の曲線を並べた $r=1+\cos\theta$ と $r=2\cos\theta$ か: 1 つの点の条件と結論ではないので、主張と読まない。
/// 上の行がどれも曲線か、r・θ を使わない行のとき
pub(crate) fn polar_list(t: &str, lines: &[String]) -> bool {
    let above = &lines[..lines.iter().position(|l| l.trim() == t).unwrap_or(lines.len())];
    polar_curve(t) && above.iter().any(|l| polar_curve(l.trim())) && above.iter().all(|l| polar_curve(l.trim()) || !crate::generic::uses(l, "r") && !crate::generic::uses(l, "theta"))
}

/// 結論と、そのときの条件の行
#[derive(Clone)]
struct Case {
    given: Vec<Row>,
    goal: Row,
}

enum Verdict {
    Always,
    Never,
    Broken(String),
    /// 条件の無いベクトルの文字の 1 次結合が、0 になるとは限らない（零ベクトルなら成り立つので、[`Verdict::Never`] ではない）。
    /// 条件の行が無ければ、成り立たない例も
    Loose(Option<String>),
    Impossible,
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let marks = |s: &str| s.contains("vec_") || ["abs(", "sqrt(", "sin ", "cos ", "tan ", "@norm("].iter().any(|w| s.contains(w));
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    // $S=rs$・$PV=nRT$ のような、大文字の数。行列の文（[`super::matrix_rules`]）が読まなかったもの
    let capitals = |s: &str| s.contains(|c: char| c.is_ascii_uppercase());
    if super::matrix_rules::signed(t, &sheet.lines[..end]) {
        return None;
    }
    // $y-y_1=m(x-x_1)$ の、番号の付いた文字
    let numbered = |s: &str| {
        let b: Vec<char> = s.chars().collect();
        b.windows(3).any(|w| w[0].is_ascii_lowercase() && w[1] == '_' && w[2].is_ascii_digit()) && s.contains('=')
    };
    if !marks(t) && !numbered(t) && !sheet.lines[..end].iter().any(|l| marks(l)) && !(capitals(t) && sheet.lines[..end].iter().any(|l| capitals(l))) {
        return None;
    }
    let own = row(t, sheet)?;
    // $x_1^2+x_2^2=5$ の x₁, x₂ だけの行は、番号で書いた座標の図形
    let mut mine = Vec::new();
    own.collect_vars(&mut mine);
    let axis = |n: &String| n.strip_prefix(['x', 'y', 'z']).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    if mine.iter().all(axis) {
        return None;
    }
    // x・y・z の入った行は、ベクトルの文か $y-y_1=m(x-x_1)$ のほかは、図形の式
    // $x=r\cos\theta$ の行が上にあれば、$x^2+y^2=r^2$ の x はその値（ほかの文字の無い $x^2+y^2=1$ は図形のまま）
    let moved: Vec<&str> = ["x", "y", "z"].into_iter().filter(|c| sheet.lines[..end].iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == *c && !["x", "y", "z"].iter().any(|d| crate::generic::uses(b, d))))).collect();
    let others = mine.iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z"));
    let plane = |f: &Formula| {
        let mut v = Vec::new();
        f.collect_vars(&mut v);
        v.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") && !(others && moved.contains(&n.as_str()))) && !v.iter().any(|n| arrow(n).is_some() || n.len() == 2 && axis(n))
    };
    if plane(&own) && !matches!(own, Formula::Implies(..) | Formula::Iff(..)) {
        return None;
    }
    let arrow_sign = matches!(own, Formula::Implies(..) | Formula::Iff(..));
    let one = |f: &Formula| {
        let mut r = Row::default();
        simple(f, &mut r).map(|()| r)
    };
    let mut cases = match &own {
        Formula::Implies(a, b) => vec![Case { given: vec![one(a)?], goal: one(b)? }],
        Formula::Iff(a, b) => vec![Case { given: vec![one(a)?], goal: one(b)? }, Case { given: vec![one(b)?], goal: one(a)? }],
        f => vec![Case { given: Vec::new(), goal: one(f)? }],
    };
    if cases.iter().any(|c| c.goal.equal.is_empty() || !c.goal.unequal.is_empty() || !c.goal.positive.is_empty()) {
        return None;
    }
    // 条件として読めない行が、同じ文字を使っていれば、偽とは言わない
    let mine: Vec<String> = cases.iter().flat_map(|c| c.given.iter().chain([&c.goal])).flat_map(|r| every(std::iter::once(r)).into_iter().flat_map(|e| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v
    }).collect::<Vec<_>>()).collect();
    let unread = sheet.lines[..end].iter().map(|l| l.trim()).any(|l| l != t && mine.iter().any(|n| crate::generic::uses(l, n)) && row(l, sheet).filter(|f| !plane(f) || t.contains("vec_")).and_then(|f| one(&f)).is_none());
    // 文字でつながる上の行
    let above: Vec<Row> = sheet.lines[..end].iter().filter(|l| l.trim() != t).filter_map(|l| row(l.trim(), sheet).filter(|f| !plane(f) || t.contains("vec_")).and_then(|f| one(&f))).collect();
    let mut letters: Vec<String> = cases.iter().flat_map(|c| c.given.iter().chain([&c.goal])).flat_map(names).collect();
    let mut used = vec![false; above.len()];
    while let Some(k) = (0..above.len()).find(|&k| !used[k] && names(&above[k]).iter().any(|n| letters.contains(n))) {
        used[k] = true;
        letters.extend(names(&above[k]));
    }
    // 決めた名前は、その行が上にあって、ここで条件に使っているときだけ
    letters.sort();
    letters.dedup();
    let given: Vec<Row> = above.into_iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r).collect();
    // $M^2=M$ の M は行列（数なら 0 か 1 だけになる）
    let idempotent = |(a, b): &Pair| [(a, b), (b, a)].iter().any(|(a, b)| matches!((a, b), (Expr::Bin(BinOp::Pow, m, _), Expr::Var(n)) if n.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(&**m, Expr::Var(m) if m == n)));
    if given.iter().flat_map(|r| &r.equal).any(idempotent) {
        return None;
    }
    let defined = |n: &String| given.iter().any(|r| r.equal.iter().any(|(l, _)| matches!(l, Expr::Var(m) if m == n)));
    if letters.iter().any(|n| crate::expand::is_defined(n) && !defined(n)) || !arrow_sign && !given.iter().any(|r| !r.equal.is_empty()) && !t.contains("vec_") {
        return None;
    }
    // 自分の行が、初めて出る文字を決める行 $d=\frac{\dots}{\dots}$・$\vec p=\dots$
    if let (Formula::Chain(Chain { exprs, .. }), false) = (&own, arrow_sign) {
        if let Some(Expr::Var(n)) = exprs.first() {
            let point = arrow(n).is_some_and(points);
            if !point && !given.iter().any(|r| names(r).contains(n)) && (exprs.len() == 2 && !exprs[1].uses_var(n)) {
                return None;
            }
        }
    }
    let rows = given.len();
    cases.iter_mut().for_each(|c| c.given.splice(0..0, given.iter().cloned()).for_each(drop));
    if super::foreign::foreign(t, &letters, sheet) || parts(t, sheet) {
        return None;
    }
    // 点 A の座標の行 A=(0,0) があれば、$\overrightarrow{AB}$ は今までの道で値になる
    let placed = |n: &str| sheet.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(n) && l.split_once('=').is_some_and(|(_, r)| r.contains(',')));
    if letters.iter().any(|n| placed(n.trim_start_matches("vec_")) && n.trim_start_matches("vec_").starts_with(|c: char| c.is_ascii_uppercase())) || letters.iter().any(|n| n.starts_with("vec_") && n.len() == 5 && crate::expand::is_defined(&n[4..]) && n.ends_with(|c: char| c.is_ascii_uppercase())) {
        return None;
    }
    // 成分を書いた行列 `A=⟦…⟧` のように、条件として読めない行が決めた文字があれば、今までの道で
    let other = |l: &String| crate::generic::left_name(l).is_some_and(|n| letters.contains(&n)) && l.trim() != t && row(l.trim(), sheet).is_none();
    if sheet.lines.iter().any(other) {
        return None;
    }
    // 番号の付いた $a_1$・$A_{12}$ は、a・A を決めた行があれば、その項・成分
    let whole = |n: &String| n.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
    if letters.iter().filter(|n| !n.starts_with("vec_")).any(|n| whole(n).len() < n.len() && (crate::expand::is_defined(&whole(n)) || sheet.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(&whole(n))))) {
        return None;
    }
    // cos β と sin β の 2 行で角を決める組は、主張でない
    if let ([case], false) = (cases.as_slice(), arrow_sign || unread) {
        if let Some(n) = defining::angle(case, &letters) {
            let n = crate::views::choice::greek(&n);
            return Some(answer(Answer { kind: format!("角 {n} を決める条件です（上の行の cos {n}・sin {n} の値と合わせて、{n} は 2π の整数倍を除いて 1 つに決まります）"), latex: String::new() }));
        }
    }
    let verdicts: Vec<Verdict> = cases.iter().map(|c| decided(c, &letters)).collect::<Option<Vec<_>>>()?;
    // $|a|=|b|=|c|=1,\ a+b+c=0$・$\omega^3=1,\ \omega\ne1$ の文字は複素数。実数で「成り立たない」「満たす値がない」と言わない
    let sized = t.contains("abs(") || sheet.lines[..end].iter().any(|l| l.contains("abs("));
    if sized && !letters.iter().any(|n| n.starts_with("vec_")) && verdicts.iter().any(|v| matches!(v, Verdict::Impossible | Verdict::Never)) {
        return None;
    }
    // $\vec e_1$ は、標準の基底と読む段が条件の行を書き直していることがある
    let basis = letters.iter().any(|n| n.starts_with("vec_e") && n.len() > 5);
    // $a_1=5$ は、値を決める行かもしれないので、真のときだけ
    let value = matches!(&own, Formula::Chain(c) if matches!(c.exprs.as_slice(), [Expr::Var(_), r] if { let mut v = Vec::new(); r.collect_vars(&mut v); v.is_empty() }));
    if (unread || basis || value) && !verdicts.iter().all(|v| matches!(v, Verdict::Always)) {
        return None;
    }
    // $a=\sqrt2$ の下の $ab=2$ は、条件の行に無い文字 b を決める方程式
    if let (Formula::Chain(Chain { exprs, .. }), false, false) = (&own, arrow_sign, letters.iter().any(|n| n.starts_with("vec_"))) {
        let new = |n: &String| rows > 0 && !given.iter().any(|r| names(r).contains(n)) && exprs.iter().filter(|e| e.uses_var(n)).count() == 1;
        if exprs.len() == 2 && mine.iter().any(new) && verdicts.iter().any(|v| matches!(v, Verdict::Broken(_))) {
            return None;
        }
    }
    let count = match rows {
        0 => String::new(),
        1 => "上の行を条件にすると、".to_string(),
        n => format!("上の {n} 行を条件にすると、"),
    };
    let sides = cases.iter().map(triangle).find(|v| !v.is_empty());
    // 条件で値の決まる文字だけの文
    let none = letters.iter().all(defined);
    let free = letters.iter().filter(|n| !defined(n)).map(|n| crate::views::choice::greek(n.trim_start_matches("vec_"))).collect::<Vec<_>>().join("、");
    let root = || if let ([case], false) = (cases.as_slice(), arrow_sign) { defining::root(case, &letters) } else { None };
    let kind = if let Some(n) = verdicts.iter().any(|v| matches!(v, Verdict::Broken(_))).then(root).flatten() {
        let n = crate::views::choice::greek(&n);
        format!("{n} ≧ 0 のとき成り立つ（真）。{count}{n} が 0 以上のどの値でも等しくなります（根号の値は 0 以上なので、{n} が負の数なら符号が違います）")
    } else if let Some(Verdict::Broken(at)) = verdicts.iter().find(|v| matches!(v, Verdict::Broken(_))) {
        // 上に行の無い $\lvert\vec a\rvert=2$ は、下の行の条件のつもりのことが多い
        let number = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.is_empty()
        };
        if rows == 0 && matches!(&own, Formula::Chain(c) if c.exprs.len() == 2 && c.exprs.iter().any(number)) {
            format!("いつも成り立つ式ではありません（文字を決める条件の式と読みました）。成り立たない例: {at}")
        } else {
            format!("成り立たない（偽）。{count}反例があります: {at}")
        }
    } else if let (false, Some(Verdict::Loose(at))) = (verdicts.iter().any(|v| matches!(v, Verdict::Impossible | Verdict::Never)) || none || arrow_sign, verdicts.iter().find(|v| matches!(v, Verdict::Loose(_)))) {
        match at {
            Some(at) => format!("成り立たない（偽）。反例があります: {at}"),
            None => format!("成り立たない（偽）。{count}{free} の選び方によっては成り立ちません"),
        }
    } else if verdicts.iter().any(|v| matches!(v, Verdict::Impossible)) {
        if arrow_sign {
            return None;
        }
        "上の条件の行を同時に満たす値がありません".to_string()
    } else if none && verdicts.iter().all(|v| matches!(v, Verdict::Always)) {
        format!("成り立つ（真）。{}", count.trim_end_matches('、').replace("すると", "しました"))
    } else if none && !arrow_sign {
        format!("成り立たない（偽）。{}", count.trim_end_matches('、').replace("すると", "しました"))
    } else if verdicts.iter().all(|v| matches!(v, Verdict::Always)) {
        format!("成り立つ（真）。{count}条件を満たすどの {free} でも（内積・大きさの式を文字のまま計算して確かめました）").replace(if count.is_empty() { "条件を満たす" } else { "\u{0}" }, "")
    } else if arrow_sign {
        return None;
    } else {
        format!("成り立たない（偽）。{count}条件を満たすどの {free} でも成り立ちません").replace(if count.is_empty() { "条件を満たす" } else { "\u{0}" }, "")
    };
    if !none && kind.starts_with("成り立つ") && letters.iter().filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())).count() > 1 && case_products(t, &sheet.lines[..end]) {
        notes.push("大文字は数と読みました。行列では、積の順を変えると等しいとは限りません".into());
    }
    if let Some(v) = sides {
        notes.push(format!("三角形の辺の長さ {} は、正の数と読みました", v.join("、")));
    }
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 大文字どうしの積 $PV$ があるか
fn case_products(t: &str, lines: &[String]) -> bool {
    lines.iter().map(String::as_str).chain([t]).any(|l| l.as_bytes().windows(2).any(|w| w.iter().all(u8::is_ascii_uppercase)))
}

/// 条件の下での結論
fn decided(case: &Case, letters: &[String]) -> Option<Verdict> {
    let all = || every(case.given.iter().chain([&case.goal]));
    let tuples: Vec<usize> = all().iter().flat_map(|e| {
        let found = RefCell::new(Vec::new());
        let _ = e.rewrite(&|x| {
            if let Expr::Tuple(v) = x {
                found.borrow_mut().push(v.len());
            }
            None
        });
        found.into_inner()
    }).collect();
    let crossed = all().iter().any(|e| any(e, &|x| matches!(x, Expr::Op { op, .. } if op == "cross")));
    if tuples.iter().any(|n| *n != tuples[0] || *n > 4) {
        return None;
    }
    let axes = match (tuples.first(), crossed) {
        (Some(n), true) => (*n == 3).then_some(Some(3))?,
        (Some(n), false) => Some(*n),
        (None, true) => Some(3),
        (None, false) => None,
    };
    let mut positive: Vec<String> = case.given.iter().flat_map(|r| r.positive.clone()).collect();
    let sides = triangle(case);
    positive.extend(sides.iter().cloned());
    positive.push("π".into());
    // 点の名前 A・B の入ったベクトルは差だけなので、点 1 つを始点にする
    let mut points: Vec<String> = all().iter().flat_map(|e| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v
    }).filter_map(|n| arrow(&n).filter(|p| points(p)).map(|p| [format!("vec_{}", &p[..1]), format!("vec_{}", &p[1..])])).flatten().collect();
    points.sort();
    let origin = if points.iter().any(|p| p == "vec_O") { Some("vec_O".to_string()) } else { points.first().cloned() };
    let field = Field { origin: origin.clone(), axes, roots: RefCell::new(Vec::new()), angles: RefCell::new(Vec::new()), positive };

    // 「文字 = 式」の条件で文字を消す
    let mut given: Vec<Pair> = case.given.iter().flat_map(|r| r.equal.clone()).collect();
    let mut unequal: Vec<Pair> = case.given.iter().flat_map(|r| r.unequal.clone()).collect();
    unequal.extend(sides.iter().map(|n| (Expr::Var(n.clone()), Expr::Num(0.0))));
    let mut goal = case.goal.equal.clone();
    let lone = |given: &[Pair]| {
        given.iter().enumerate().find_map(|(k, (l, r))| {
            [(l, r), (r, l)].into_iter().find_map(|(x, y)| match x {
                Expr::Var(n) if !y.uses_var(n) && (!field.positive.contains(n) || sides.contains(n)) && arrow(n).is_none_or(|p| p.starts_with(|c: char| c.is_ascii_lowercase())) && !any(y, &|e| matches!(e, Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) if v[0].uses_var(n))) => Some((k, n.clone(), y.clone())),
                _ => None,
            })
        })
    };
    while let Some((k, n, by)) = lone(&given) {
        // 三角関数の中に出る角は、消さない
        let inside = given.iter().chain(&goal).chain(&unequal).flat_map(|(a, b)| [a, b]).any(|e| any(e, &|e| matches!(e, Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) if v[0].uses_var(&n))));
        if inside && turn(&by).is_none() {
            return None;
        }
        given.remove(k);
        let put = |e: &mut Expr| *e = e.rewrite(&|x| matches!(x, Expr::Var(m) if *m == n).then(|| by.clone()));
        given.iter_mut().chain(&mut goal).chain(&mut unequal).for_each(|(a, b)| {
            put(a);
            put(b);
        });
    }

    // 三角関数の中の角が外にも出る $A+B+C=\pi$・$\theta=\frac\pi4$ は、[`super::angle_equations`]
    for e in given.iter().chain(&goal).chain(&unequal).flat_map(|(a, b)| [a, b]) {
        let inside = RefCell::new(Vec::new());
        let _ = e.rewrite(&|x| {
            if let Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) = x {
                v[0].collect_vars(&mut inside.borrow_mut());
            }
            None
        });
        let inside = inside.into_inner();
        let loose = |e: &Expr| {
            let bare = e.rewrite(&|x| matches!(x, Expr::Call(Func::Sin | Func::Cos | Func::Tan, _)).then_some(Expr::Num(0.0)));
            let mut v = Vec::new();
            bare.collect_vars(&mut v);
            v
        };
        if !inside.is_empty() && given.iter().chain(&goal).chain(&unequal).flat_map(|(a, b)| [a, b]).any(|e| loose(e).iter().any(|n| inside.contains(n))) {
            return None;
        }
    }

    let gap = |(a, b): &Pair| -> Option<Value> {
        Some(match (field.value(a)?, field.value(b)?) {
            (Value::Vector(a), Value::Vector(b)) => Value::Vector(Field::plus(&a, &b, &num(-1))?),
            (Value::Vector(a), Value::Number(z)) | (Value::Number(z), Value::Vector(a)) if z.0.is_zero() => Value::Vector(a),
            (Value::Number(a), Value::Number(b)) => {
                // 0 以上どうしの等式は、平方して比べる
                let rooted = [&a, &b].iter().any(|f| f.letters().iter().any(|n| n.starts_with("#r") || n.starts_with("#s") || n.starts_with("#c")));
                let squared = rooted && field.nonnegative(&a) && field.nonnegative(&b);
                let (a, b) = if squared { (a.pow(2)?, b.pow(2)?) } else { (a, b) };
                Value::Number(field.folded(&a.sub(&b)?)?)
            }
            _ => return None,
        })
    };
    // ベクトルの等式の条件は、係数が 0 でない数の文字について解く
    let mut vectors: Vec<Sum> = Vec::new();
    let mut numbers: Vec<Frac> = Vec::new();
    for p in &given {
        match gap(p)? {
            Value::Vector(v) => vectors.push(v),
            Value::Number(f) => numbers.push(f),
        }
        // |a| = 2 は、平方する前の等式も（大きさは 0 以上）
        if let (Some(Value::Number(a)), Some(Value::Number(b))) = (field.value(&p.0), field.value(&p.1)) {
            numbers.push(field.folded(&a.sub(&b)?)?);
        }
    }
    let mut solved: Vec<(String, Sum)> = Vec::new();
    if field.axes.is_none() {
        while let Some((k, n, c)) = vectors.iter().enumerate().find_map(|(k, v)| v.iter().filter(|(n, _)| *n != "vec_O").find_map(|(n, c)| constant(c).filter(|c| *c != Rat::ZERO).map(|c| (k, n.clone(), c)))) {
            let mut v = vectors.remove(k);
            v.remove(&n);
            let by = Field::plus(&Sum::new(), &v, &Frac::of(Poly::num(-Rat::ONE / c)))?;
            for w in vectors.iter_mut().chain(solved.iter_mut().map(|s| &mut s.1)) {
                if let Some(c) = w.remove(&n) {
                    *w = Field::plus(w, &by, &c)?;
                }
            }
            solved.push((n, by));
        }
    }
    let put = |v: &Sum| -> Option<Sum> {
        solved.iter().try_fold(v.clone(), |mut v, (n, by)| match v.remove(n) {
            Some(c) => Field::plus(&v, by, &c),
            None => Some(v),
        })
    };
    // 消したベクトルの入った内積の文字も
    let deep = |f: &Frac| -> Option<Frac> {
        let opened = |p: &Poly| -> Option<Frac> {
            let mut out = num(0);
            for (k, c) in &p.0 {
                let mut term = Frac::of(Poly::num(c.clone()));
                for (n, e) in k {
                    let one = match n.strip_prefix("#g").and_then(|g| g.split_once('|')) {
                        Some((a, b)) => Field::dot(&put(&field.letter(a))?, &put(&field.letter(b))?)?,
                        None => var(n),
                    };
                    term = term.mul(&one.pow(*e)?)?;
                }
                out = out.add(&term)?;
            }
            Some(tidy(out))
        };
        opened(&f.0)?.div(&opened(&f.1)?)
    };
    let goals: Vec<Value> = goal.iter().map(gap).collect::<Option<_>>()?;
    let apart_from: Vec<Value> = unequal.iter().map(gap).collect::<Option<_>>()?;
    if !solved.is_empty() {
        let now = field.roots.borrow().clone();
        let now = now.into_iter().map(|r| Some(Root { square: deep(&r.square)?, name: r.name })).collect::<Option<Vec<_>>>()?;
        *field.roots.borrow_mut() = now;
        numbers = numbers.iter().map(&deep).collect::<Option<_>>()?;
    }
    // 残ったベクトルの等式は、出てくるどの文字との内積も 0
    let mut base: Vec<String> = letters.iter().filter(|n| n.starts_with("vec_") && Some(*n) != origin.as_ref() && !solved.iter().any(|s| s.0 == **n)).cloned().collect();
    base.dedup();
    let scalars = |v: &Sum| -> Option<Vec<Frac>> {
        if field.axes.is_some() { Some(v.values().cloned().collect()) } else { base.iter().map(|n| Field::dot(v, &field.letter(n))).collect() }
    };
    for v in &vectors {
        numbers.extend(scalars(v)?);
    }
    numbers.retain(|f| !f.0.is_zero());

    // 分母は 0 でない
    let (relations, mut dens) = field.relations()?;
    dens.extend(numbers.iter().map(|f| f.1.clone()));
    for v in &apart_from {
        let f = match v {
            Value::Number(f) => deep(f)?,
            Value::Vector(v) => {
                let v = put(v)?;
                Field::dot(&v, &v)?
            }
        };
        dens.extend([f.0, f.1]);
    }
    let setting = Setting { given: numbers.iter().map(|f| f.0.clone()).chain(relations).filter(|p| !p.is_zero()).collect(), dens };
    let mut never = false;
    let mut loose: Option<Option<String>> = None;
    let mut broken: Option<String> = None;
    for g in &goals {
        let mut combination = None;
        let parts: Vec<Frac> = match g {
            Value::Number(f) => vec![field.folded(&deep(f)?)?],
            Value::Vector(v) => {
                let v = put(v)?;
                // 条件の無い文字の 1 次結合は、係数が全部 0 のときだけ 0
                if field.axes.is_none() && numbers.is_empty() {
                    combination = Some(v.clone());
                }
                if field.axes.is_some() || numbers.is_empty() || v.is_empty() { v.values().cloned().collect() } else { scalars(&v)? }
            }
        };
        for f in parts.iter().filter(|f| !f.0.is_zero()) {
            match setting.check(f)? {
                Verdict::Always => {}
                Verdict::Impossible => return Some(Verdict::Impossible),
                Verdict::Never => match &combination {
                    Some(v) => loose = Some(case.given.is_empty().then(|| basis_example(v)).flatten()),
                    None => never = true,
                },
                _ => broken = Some(example(&field, &setting, f)?),
            }
        }
    }
    Some(if never { Verdict::Never } else if let Some(at) = loose { Verdict::Loose(at) } else if let Some(at) = broken { Verdict::Broken(at) } else { Verdict::Always })
}

/// 1 次結合の 0 にならないベクトルの値: 係数が 0 でない数の文字 1 つを $(1,0)$、ほかを零ベクトルに
fn basis_example(v: &Sum) -> Option<String> {
    let one = v.iter().find(|(_, c)| constant(c).is_some_and(|c| c != Rat::ZERO))?.0;
    let name = |n: &str| crate::views::choice::greek(n.trim_start_matches("vec_"));
    Some(v.keys().map(|n| format!("{} = {}", name(n), if n == one { "(1, 0)" } else { "(0, 0)" })).collect::<Vec<_>>().join("、"))
}

/// 三角形の辺の長さ（正の数）と読む文字: 角 A・B・C の三角比と一緒にある a・b・c と、外接円の半径 R
fn triangle(case: &Case) -> Vec<String> {
    let all = every(case.given.iter().chain([&case.goal]));
    let mut names = Vec::new();
    all.iter().for_each(|e| e.collect_vars(&mut names));
    let angle = all.iter().any(|e| any(e, &|x| matches!(x, Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) if matches!(&v[..], [Expr::Var(n)] if matches!(n.as_str(), "A" | "B" | "C")))));
    if angle { ["a", "b", "c", "R"].iter().filter(|n| names.iter().any(|m| m == *n)).map(|n| n.to_string()).collect() } else { Vec::new() }
}

struct Setting {
    given: Vec<Poly>,
    dens: Vec<Poly>,
}

impl Setting {
    fn check(&self, f: &Frac) -> Option<Verdict> {
        let one = Poly::num(Rat::ONE);
        let mut dens: Vec<Poly> = self.dens.iter().chain([&f.1]).filter(|d| !d.letters().is_empty()).cloned().collect();
        dens.sort_by_key(|d| format!("{d:?}"));
        dens.dedup();
        let mut ps = self.given.clone();
        for (k, d) in dens.iter().enumerate() {
            ps.push(d.mul(&Poly::var(&format!("#!u{k}")))?.sub(&one));
        }
        let with = |p: Poly| ps.iter().cloned().chain([p]).collect::<Vec<_>>();
        let mut names: Vec<String> = with(f.0.clone()).iter().flat_map(Poly::letters).collect();
        names.push("#!t".into());
        names.sort();
        names.dedup();
        if names.len() > MOST {
            return None;
        }
        let forced = apart::<MOST>(&with(f.0.mul(&Poly::var("#!t"))?.sub(&one)), &names)?;
        let never = apart::<MOST>(&with(f.0.clone()), &names)?;
        Some(match (forced, never) {
            (true, true) => Verdict::Impossible,
            (true, false) => Verdict::Always,
            (false, true) => Verdict::Never,
            (false, false) => Verdict::Broken(String::new()),
        })
    }
}

/// 条件を満たして、結論の崩れる値。残った条件の等式は、1 次で入る文字について解き、ほかの文字には小さい数を入れる
fn example(field: &Field, setting: &Setting, goal: &Frac) -> Option<String> {
    let roots = field.roots.borrow();
    let circle = |p: &Poly| p.0.keys().any(|k| k.iter().any(|(n, e)| n.starts_with("#s") && *e == 2)) && p.letters().len() == 2;
    let own = |p: &Poly| roots.iter().any(|r| p.letters().contains(&r.name) && var(&r.name).pow(2).and_then(|s| s.sub(&r.square)).is_some_and(|d| d.0 == *p));
    let mut equations: Vec<Poly> = setting.given.iter().filter(|p| !circle(p) && !own(p)).cloned().collect();
    equations.sort_by_key(|p| p.0.len());
    equations.dedup();
    let mut names: Vec<String> = setting.given.iter().chain(&setting.dens).chain([&goal.0, &goal.1]).flat_map(Poly::letters).collect();
    names.extend(roots.iter().flat_map(|r| [r.square.0.letters(), r.square.1.letters()].concat()));
    names.sort();
    names.dedup();
    names.retain(|n| !n.starts_with("#r") && n != "π");
    // 内積の文字に条件があれば、グラム行列の成分のまま動かす
    let bound = equations.iter().any(|p| p.letters().iter().any(|n| n.starts_with("#g") || n.starts_with("#r") && roots.iter().any(|r| r.name == *n && r.square.letters().iter().any(|m| m.starts_with("#g")))));
    let pair = |n: &str| n.strip_prefix("#g").and_then(|g| g.split_once('|')).map(|(a, b)| (a.to_string(), b.to_string()));
    let mut vectors: Vec<String> = names.iter().filter_map(|n| pair(n)).flat_map(|(a, b)| [a, b]).collect();
    vectors.sort();
    vectors.dedup();
    if bound {
        for (i, a) in vectors.iter().enumerate() {
            names.extend(vectors[i..].iter().map(|b| format!("#g{a}|{b}")));
        }
        names.sort();
        names.dedup();
    }
    let angles: Vec<String> = {
        let mut v: Vec<String> = names.iter().filter_map(|n| n.strip_prefix("#s").or_else(|| n.strip_prefix("#c")).map(String::from)).collect();
        v.sort();
        v.dedup();
        v
    };
    // 条件ごとに、1 次で入る文字を 1 つ解く
    let mut solved: Vec<(String, Poly)> = Vec::new();
    while !equations.is_empty() {
        let p = equations.remove(0);
        let p = &p;
        let linear = |n: &String| p.0.keys().all(|k| k.get(n).is_none_or(|e| *e == 1)) && !solved.iter().any(|s| s.0 == *n) && !field.positive.contains(n);
        let mut all: Vec<String> = p.letters().into_iter().filter(|n| !n.starts_with("#s") && !n.starts_with("#r") && linear(n) && (bound || !n.starts_with("#g"))).collect();
        // 三角比・内積・番号の付かない文字の順に
        all.sort_by_key(|n| if n.starts_with("#c") { 0 } else if n.starts_with("#g") { 1 } else { 2 });
        if let Some(n) = all.first() {
            // $an+b=0$ の n を、残りの式から消す（$-b/a$ を入れて、分母を払う）
            let part = |with: bool| Poly(p.0.iter().filter(|(k, _)| k.contains_key(n) == with).map(|(k, x)| (k.iter().filter(|e| e.0 != n).map(|(a, b)| (a.clone(), *b)).collect_tree(), x.clone())).collect_tree());
            let (a, b) = (part(true), part(false).scale(&-Rat::ONE));
            let put = |q: &Poly| -> Option<Poly> {
                let most = q.0.keys().map(|k| k.get(n).copied().unwrap_or(0)).max().unwrap_or(0);
                let mut out = Poly::num(Rat::ZERO);
                for (k, x) in &q.0 {
                    let e = k.get(n).copied().unwrap_or(0);
                    let mut term = Poly(BTreeMap::from([(k.iter().filter(|e| e.0 != n).map(|(a, b)| (a.clone(), *b)).collect_tree(), x.clone())]));
                    for _ in 0..e {
                        term = term.mul(&b)?;
                    }
                    for _ in e..most {
                        term = term.mul(&a)?;
                    }
                    out = out.add(&term);
                }
                Some(out)
            };
            equations = equations.iter().map(put).collect::<Option<Vec<_>>>()?.into_iter().filter(|q| !q.is_zero()).collect();
            solved.push((n.clone(), p.clone()));
        }
    }
    // 動かす文字と、その値
    #[derive(Clone, Copy)]
    enum Kind {
        Vector,
        Cosine,
        Square,
        Plain,
    }
    let is_solved = |n: &str| solved.iter().any(|s| s.0 == n);
    let mut free: Vec<(String, Kind)> = Vec::new();
    if !bound {
        free.extend(vectors.iter().map(|v| (v.clone(), Kind::Vector)));
    }
    free.extend(angles.iter().map(|a| format!("#c{a}")).filter(|n| !is_solved(n)).map(|n| (n, Kind::Cosine)));
    free.extend(names.iter().filter(|n| !is_solved(n) && !n.starts_with("#s") && !n.starts_with("#c") && (bound || !n.starts_with("#g"))).map(|n| (n.clone(), match pair(n) {
        Some((a, b)) if a == b => Kind::Square,
        _ => Kind::Plain,
    })));
    const VECTORS: [(f64, f64); 10] = [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, -1.0), (2.0, 1.0), (-1.0, 2.0), (2.0, -1.0), (3.0, 1.0), (0.0, 2.0), (2.0, 0.0)];
    const COSINES: [f64; 5] = [0.8, 0.6, 0.0, -0.6, 0.28];
    const SQUARES: [f64; 5] = [4.0, 9.0, 1.0, 5.0, 2.0];
    const PLAIN: [f64; 7] = [1.0, 2.0, 3.0, -1.0, 5.0, -2.0, 7.0];
    let size = |k: Kind| match k {
        Kind::Vector => VECTORS.len(),
        Kind::Cosine => COSINES.len(),
        Kind::Square => SQUARES.len(),
        Kind::Plain => PLAIN.len(),
    };
    let mut at: Vec<usize> = free.iter().enumerate().map(|(k, f)| k % size(f.1)).collect();
    let order: Vec<usize> = (0..free.len()).collect();
    for _ in 0..20_000 {
        let mut known: BTreeMap<String, f64> = BTreeMap::from([("π".to_string(), std::f64::consts::PI)]);
        let mut plane: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
        for (k, (n, kind)) in free.iter().enumerate() {
            match kind {
                Kind::Vector => {
                    plane.insert(n, VECTORS[at[k]]);
                }
                Kind::Cosine => {
                    known.insert(n.clone(), COSINES[at[k]]);
                }
                Kind::Square => {
                    known.insert(n.clone(), SQUARES[at[k]]);
                }
                Kind::Plain => {
                    known.insert(n.clone(), PLAIN[at[k]]);
                }
            }
        }
        if !bound {
            for n in names.iter().filter(|n| n.starts_with("#g")) {
                let (a, b) = pair(n)?;
                let (p, q) = (plane.get(a.as_str())?, plane.get(b.as_str())?);
                known.insert(n.clone(), p.0 * q.0 + p.1 * q.1);
            }
        }
        if completed(&mut known, &roots, &solved, &angles) && fits(&known, &roots, setting, goal, &field.positive, &vectors, bound) {
            let num = crate::critical::num_text;
            let greek = crate::views::choice::greek;
            let short = |v: &str| v.trim_start_matches("vec_").to_string();
            let mut out: Vec<String> = plane.iter().map(|(n, p)| format!("{} = ({}, {})", short(n), num(p.0), num(p.1))).collect();
            if bound {
                for n in names.iter().filter(|n| n.starts_with("#g")) {
                    let (a, b) = pair(n)?;
                    out.push(if a == b { format!("|{}|² = {}", short(&a), num(known[n])) } else { format!("{}·{} = {}", short(&a), short(&b), num(known[n])) });
                }
            }
            out.extend(angles.iter().map(|a| format!("cos {0} = {1}、sin {0} = {2}", greek(a), num(known[&format!("#c{a}")]), num(known[&format!("#s{a}")]))));
            let mut parts: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for n in names.iter().filter(|n| !n.starts_with("#g") && !n.starts_with("#s") && !n.starts_with("#c")) {
                match n.split_once('#') {
                    Some((h, c)) => parts.entry(short(h)).or_default().push(format!("第 {c} 成分 {}", num(known[n]))),
                    None => out.push(format!("{} = {}", greek(n), num(known[n]))),
                }
            }
            out.extend(parts.into_iter().map(|(n, v)| format!("{n} の{}", v.join("、"))));
            return Some(out.join("、"));
        }
        let Some(k) = order.iter().copied().find(|&k| at[k] + 1 < size(free[k].1)) else { return None };
        at[k] += 1;
        at[..k].iter_mut().for_each(|x| *x = 0);
    }
    None
}

fn at_point(p: &Poly, known: &BTreeMap<String, f64>) -> Option<f64> {
    p.0.iter().try_fold(0.0, |s, (k, c)| Some(s + k.iter().try_fold(c.to_f64().value(), |t, (n, e)| Some(t * known.get(n)?.powi(*e as i32)))?))
}

/// 決まった文字から、根号・解いた文字・正弦を決める。決まらない・値が無ければ偽
fn completed(known: &mut BTreeMap<String, f64>, roots: &[Root], solved: &[(String, Poly)], angles: &[String]) -> bool {
    for _ in 0..roots.len() + solved.len() + angles.len() + 1 {
        let before = known.len();
        for a in angles {
            let (s, c) = (format!("#s{a}"), format!("#c{a}"));
            if let Some(x) = known.get(&c).copied().filter(|_| !known.contains_key(&s)) {
                if x.abs() > 1.0 {
                    return false;
                }
                known.insert(s, (1.0 - x * x).sqrt());
            }
        }
        for r in roots.iter() {
            if known.contains_key(&r.name) {
                continue;
            }
            if let (Some(a), Some(b)) = (at_point(&r.square.0, known), at_point(&r.square.1, known)) {
                if b.abs() < 1e-9 || a / b < -1e-9 {
                    return false;
                }
                known.insert(r.name.clone(), (a / b).max(0.0).sqrt());
            }
        }
        for (n, p) in solved {
            if known.contains_key(n) {
                continue;
            }
            let (with, rest): (Vec<_>, Vec<_>) = p.0.iter().partition(|(k, _)| k.contains_key(n));
            let part = |v: Vec<(&BTreeMap<String, u32>, &Rat)>| Poly(v.into_iter().map(|(k, c)| (k.iter().filter(|x| x.0 != n).map(|(a, b)| (a.clone(), *b)).collect_tree(), c.clone())).collect_tree());
            if let (Some(a), Some(b)) = (at_point(&part(with), known), at_point(&part(rest), known)) {
                if a.abs() < 1e-9 {
                    return false;
                }
                known.insert(n.clone(), -b / a);
            }
        }
        if known.len() == before {
            break;
        }
    }
    roots.iter().all(|r| known.contains_key(&r.name)) && solved.iter().all(|s| known.contains_key(&s.0)) && angles.iter().all(|a| known.contains_key(&format!("#s{a}")) && known.contains_key(&format!("#c{a}")))
}

/// 条件が全部成り立ち、結論が崩れるか
fn fits(known: &BTreeMap<String, f64>, roots: &[Root], setting: &Setting, goal: &Frac, positive: &[String], vectors: &[String], bound: bool) -> bool {
    let at = |p: &Poly| at_point(p, known);
    let gram = |a: &String, b: &String| known.get(&format!("#g{}|{}", a.min(b), a.max(b))).copied().unwrap_or(0.0);
    if bound {
        // グラム行列は半正定値（3 つまで。主小行列式で）
        let v = vectors;
        if v.len() > 3 {
            return false;
        }
        for i in 0..v.len() {
            if gram(&v[i], &v[i]) < 0.0 {
                return false;
            }
            for j in 0..i {
                if gram(&v[i], &v[i]) * gram(&v[j], &v[j]) < gram(&v[i], &v[j]).powi(2) - 1e-9 {
                    return false;
                }
            }
        }
        if let [a, b, c] = v {
            let (x, y, z) = (gram(a, b), gram(a, c), gram(b, c));
            let (p, q, r) = (gram(a, a), gram(b, b), gram(c, c));
            if p * (q * r - z * z) - x * (x * r - y * z) + y * (x * z - q * y) < -1e-9 {
                return false;
            }
        }
    }
    let large = known.values().fold(1.0f64, |m, v| m.max(v.abs()));
    let noise = 1e-9 * large.powi(2);
    positive.iter().all(|n| known.get(n).is_none_or(|v| *v > 0.0))
        && setting.dens.iter().chain([&goal.1]).all(|d| at(d).is_some_and(|v| v.abs() > 1e-6))
        && setting.given.iter().all(|p| at(p).is_some_and(|v| v.abs() < noise))
        && roots.iter().all(|r| at(&r.square.0).zip(at(&r.square.1)).is_some_and(|(a, b)| (known[&r.name].powi(2) - a / b).abs() < noise && known[&r.name] >= 0.0))
        && at(&goal.0).is_some_and(|v| v.abs() > 1e-4 * large)
}
