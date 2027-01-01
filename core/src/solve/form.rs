//! 式を、変数と「かたまり」（中を開かない部分式 $\sin x$・$\sqrt{x+1}$ など）の多項式として読む。
//!
//! 「v の 2 次以下の式か」「係数は座標によらない数か」を、標本の点の値の一致でなく式の形で決めるのに使う（[`super::quadratic`]）。
//! 標本の点は、どう選んでも騙せる: $\sin(200\pi s)$ は小数 2 桁のどの点でも 0 で、「いつも 0 の 2 次式」に見える。
//!
//! - 和・差・積・整数乗を開いて、同じ項をまとめる（$(s+1)^2-s^2$ は 1 次）
//! - 割り算: 割る式が 1 つの項なら指数を引き、ほかは割り切れるか（$\frac{s^3+s}{s^2+1}=s$）を見る。割り切れなければ逆数を 1 つのかたまりに
//! - $\min(u,\infty)=u$、差の符号が分かる $\min(u,v)$・$\max(u,v)$（$\max(0,x^2)=x^2$）、符号の分かる $\lvert x^2+y^2\rvert$
//! - $\sqrt{s^4}=s^2$・$\lvert s\rvert^2=s^2$・$\sqrt u^2=u$・$\sin^2u=1-\cos^2u$
//!
//! - かたまりの中の式も同じ読み方でそろえる（$\sin\frac{un}{n}$ は $\sin u$）
//!
//! 係数は f64。打ち消した後の丸めの残り（足した数の大きさの 10⁻¹³ 倍まで）は 0 とみる

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::eval::{as_real, OpView, Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 項の数の上限（超えたら、形では決めない）
const MAX_TERMS: usize = 3000;
/// 開く累乗の上限
const MAX_POWER: f64 = 64.0;
/// 打ち消した後に 0 とみる、足した数の大きさに対する割合
const NOISE: f64 = 1e-13;

/// 項の中身: (かたまりの番号, 指数) を番号の順に。変数もかたまりの 1 つ
type Key = Vec<(usize, i32)>;

/// 多項式。項ごとに (係数, 足した数の大きさの和)
#[derive(Debug, Clone, Default, PartialEq)]
struct Poly(BTreeMap<Key, (f64, f64)>);

impl Poly {
    fn number(k: f64) -> Poly {
        Poly::term(Vec::new(), k)
    }

    fn term(key: Key, k: f64) -> Poly {
        let mut p = Poly::default();
        p.put(key, (k, k.abs()));
        p
    }

    fn put(&mut self, key: Key, (k, size): (f64, f64)) {
        let at = self.0.entry(key).or_insert((0.0, 0.0));
        *at = (at.0 + k, at.1 + size);
    }

    /// 打ち消して丸めの残りだけになった項を捨てる
    fn tidy(mut self) -> Option<Poly> {
        if self.0.len() > MAX_TERMS || !self.0.values().all(|(k, _)| k.is_finite()) {
            return None;
        }
        self.0.retain(|_, (k, size)| k.abs() > NOISE * *size);
        Some(self)
    }

    fn add(mut self, o: &Poly, sign: f64) -> Option<Poly> {
        o.0.iter().for_each(|(key, (k, size))| self.put(key.clone(), (sign * k, *size)));
        self.tidy()
    }

    /// 項が 1 つなら、それ
    fn single(&self) -> Option<(&Key, f64)> {
        let (key, (k, _)) = self.0.first_key_value().filter(|_| self.0.len() == 1)?;
        Some((key, *k))
    }
}

/// 2 つの項の中身の積（`sign` が −1 なら商）
fn joined(a: &Key, b: &Key, sign: i32) -> Key {
    let mut all: BTreeMap<usize, i32> = a.iter().copied().collect_tree();
    b.iter().for_each(|(i, n)| *all.entry(*i).or_insert(0) += sign * n);
    all.into_iter().filter(|(_, n)| *n != 0).collect()
}

struct Atom {
    e: Expr,
    /// 2 乗を書き直した形（$\lvert u\rvert^2=u^2$ など）
    square: Option<Poly>,
}

struct Reader<'a> {
    names: &'a [&'a str],
    params: &'a Params,
    atoms: Vec<Atom>,
}

impl Reader<'_> {
    fn index(&mut self, e: Expr, square: Option<Poly>) -> usize {
        self.atoms.iter().position(|a| a.e == e).unwrap_or_else(|| {
            self.atoms.push(Atom { e, square });
            self.atoms.len() - 1
        })
    }

    fn atom(&mut self, e: Expr, square: Option<Poly>) -> Poly {
        Poly::term(vec![(self.index(e, square), 1)], 1.0)
    }

    fn times(&self, a: &Poly, b: &Poly) -> Option<Poly> {
        if a.0.len() * b.0.len() > 4 * MAX_TERMS {
            return None;
        }
        let mut out = Poly::default();
        for (x, (k, s)) in &a.0 {
            for (y, (l, t)) in &b.0 {
                out.put(joined(x, y, 1), (k * l, s * t));
            }
        }
        self.squared(out.tidy()?)
    }

    /// 2 乗を書き直せるかたまりの、2 乗以上を消す
    fn squared(&self, p: Poly) -> Option<Poly> {
        let high = |key: &Key| key.iter().position(|(i, n)| *n >= 2 && self.atoms[*i].square.is_some());
        if !p.0.keys().any(|key| high(key).is_some()) {
            return Some(p);
        }
        let mut out = Poly::default();
        for (key, v) in p.0 {
            let Some(at) = high(&key) else {
                out.put(key, v);
                continue;
            };
            let (i, n) = key[at];
            let mut rest = key;
            if n % 2 == 1 {
                rest[at].1 = 1;
            } else {
                rest.remove(at);
            }
            let square = self.atoms[i].square.as_ref()?;
            let mut part = Poly::default();
            part.put(rest, v);
            for _ in 0..n / 2 {
                part = self.times(&part, square)?;
            }
            part.0.into_iter().for_each(|(key, v)| out.put(key, v));
        }
        out.tidy()
    }

    /// 割り切れるなら $a/b$。$b$ の項が 1 つなら、負の指数も使っていつも割る
    fn quotient(&self, a: &Poly, b: &Poly) -> Option<Poly> {
        if let Some((key, k)) = b.single() {
            let mut out = Poly::default();
            a.0.iter().for_each(|(x, (c, s))| out.put(joined(x, key, -1), (c / k, s / k.abs())));
            return out.tidy();
        }
        // 指数を並べて、辞書式の順で大きい項から割る
        let order = |key: &Key| {
            let mut v = vec![0; self.atoms.len()];
            key.iter().for_each(|(i, n)| v[*i] = *n);
            v
        };
        let top = |p: &Poly| p.0.iter().max_by_key(|(key, _)| order(key)).map(|(key, (k, _))| (key.clone(), *k));
        let (lead, k) = top(b)?;
        let (mut rest, mut out) = (a.clone(), Poly::default());
        for _ in 0..200 {
            let Some((key, c)) = top(&rest) else { return self.squared(out) };
            let q = joined(&key, &lead, -1);
            if q.iter().any(|(_, n)| *n < 0) {
                return None;
            }
            let mut part = Poly::default();
            b.0.iter().for_each(|(x, (l, s))| part.put(joined(x, &q, 1), (l * c / k, s * (c / k).abs())));
            rest = rest.add(&part, -1.0)?;
            // いちばん上の項は、丸めの残りも必ず消す
            rest.0.remove(&key);
            out.put(q, (c / k, (c / k).abs()));
        }
        None
    }

    fn over(&mut self, a: &Poly, b: &Poly) -> Option<Poly> {
        if b.0.is_empty() {
            return None;
        }
        if let Some(q) = self.quotient(a, b) {
            return Some(q);
        }
        // 分母の共通の因子は先に割る（n²/(n² + u²n²) は 1/(1 + u²)）
        let (common, b) = self.shared(b, false)?;
        let a = self.quotient(a, &common)?;
        let under = self.written(&b);
        let inverse = self.atom(Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(under)), None);
        self.times(&a, &inverse)
    }

    /// どの項にもある因子 1 つの項と、残り。`even` なら、因子は正の数と偶数乗だけ（$\sqrt{\ }$・$\ln$ の外へ出せるもの）
    fn shared(&self, p: &Poly, even: bool) -> Option<(Poly, Poly)> {
        let (first, (k, _)) = p.0.first_key_value()?;
        let mut key = Key::new();
        for (i, _) in first {
            let least = p.0.keys().map(|x| x.iter().find(|a| a.0 == *i).map_or(0, |a| a.1)).min()?;
            let n = if even { least - least.rem_euclid(2) } else { least };
            if n != 0 {
                key.push((*i, n));
            }
        }
        let common = Poly::term(key, if even { k.abs() } else { *k });
        let rest = self.quotient(p, &common)?;
        Some((common, rest))
    }

    /// 多項式を式に戻す（項の順が決まっているので、同じ多項式は同じ式になる）
    fn written(&self, p: &Poly) -> Expr {
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let power = |(i, n): &(usize, i32)| {
            let base = self.atoms[*i].e.clone();
            if *n == 1 { base } else { bin(BinOp::Pow, base, Expr::Num(f64::from(*n))) }
        };
        let term = |(key, (k, _)): (&Key, &(f64, f64))| key.iter().map(power).fold(Expr::Num(*k), |a, b| bin(BinOp::Mul, a, b));
        p.0.iter().map(term).reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0))
    }

    /// 座標を使わない式か
    fn fixed(&self, e: &Expr) -> bool {
        !self.names.iter().any(|n| e.uses_var(n))
    }

    /// 座標を使わない式の値
    fn value(&self, e: &Expr) -> Option<f64> {
        if let Expr::Num(k) = e {
            return Some(*k);
        }
        let mut out = [C::new(0.0, 0.0)];
        Program::compile_with(e, &[], self.params).ok()?.eval_batch(&[], &mut out);
        Some(as_real(out[0])).filter(|v| v.is_finite())
    }

    /// 値のある所で、いつも 0 以上か（係数が正で、どの因子も偶数乗か、$\lvert u\rvert$・$\sqrt u$・$e^u$）
    fn never_negative(&self, p: &Poly) -> bool {
        let calm = |i: usize| match &self.atoms[i].e {
            Expr::Call(Func::Abs | Func::Sqrt | Func::Exp, _) => true,
            Expr::Bin(BinOp::Pow, b, _) => **b == Expr::Const(crate::parser::Constant::E),
            _ => false,
        };
        p.0.iter().all(|(key, (k, _))| *k > 0.0 && key.iter().all(|(i, n)| n % 2 == 0 || calm(*i)))
    }

    /// 2 つの式の大きいほう・小さいほう。式の形で決まれば、それ。決まらなければ、中をそろえたかたまり
    /// （中を読むのは 1 回だけ: 決まらないたびに読み直すと、$\min(\min(\min(a,b),c),d)$ の 1 段ごとに時間が 2 倍になる）
    fn extreme(&mut self, f: Func, a: &Expr, b: &Expr) -> Option<Poly> {
        let max = f == Func::Max;
        for (u, v) in [(a, b), (b, a)] {
            if u.infinity_sign() == Some(if max { -1 } else { 1 }) {
                return match self.read(v) {
                    Some(p) => Some(p),
                    None => self.lumped(Expr::Call(f, vec![a.clone(), b.clone()])),
                };
            }
        }
        let (p, q) = (self.read(a), self.read(b));
        if let (Some(p), Some(q)) = (&p, &q) {
            if let Some(one) = self.larger(p, q, max) {
                return Some(one);
            }
        }
        let sides = [(p, a), (q, b)].map(|(p, e)| p.map_or_else(|| e.clone(), |p| self.written(&p)));
        self.lumped(Expr::Call(f, sides.to_vec()))
    }

    /// $\max(p,q)$・$\min(p,q)$ が、差の形で決まれば、それ
    fn larger(&self, p: &Poly, q: &Poly, max: bool) -> Option<Poly> {
        let gap = p.clone().add(q, -1.0)?;
        if self.never_negative(&gap) {
            return Some(if max { p } else { q }.clone());
        }
        let back = Poly::default().add(&gap, -1.0)?;
        self.never_negative(&back).then(|| if max { q } else { p }.clone())
    }

    /// $\sqrt p$（`root`）・$\lvert p\rvert$ を、項が 1 つで根が開けるときに書き直す
    fn opened(&mut self, p: &Poly, root: bool) -> Option<Poly> {
        let (key, k) = p.single()?;
        let key = key.clone();
        if root && !(k >= 0.0 && key.iter().all(|(_, n)| n % 2 == 0)) {
            return None;
        }
        let mut out = Poly::number(if root { k.sqrt() } else { k.abs() });
        for (i, n) in key {
            let n = if root { n / 2 } else { n };
            let at = if n % 2 == 0 {
                i
            } else {
                let size = Expr::Call(Func::Abs, vec![self.atoms[i].e.clone()]);
                self.index(size, Some(Poly::term(vec![(i, 2)], 1.0)))
            };
            out = self.times(&out, &Poly::term(vec![(at, n)], 1.0))?;
        }
        Some(out)
    }

    fn read(&mut self, e: &Expr) -> Option<Poly> {
        if self.fixed(e) {
            return self.value(e).map(Poly::number)?.tidy();
        }
        match e {
            Expr::Neg(a) => Poly::default().add(&self.read(a)?, -1.0),
            Expr::Bin(BinOp::Add, a, b) => self.read(a)?.add(&self.read(b)?, 1.0),
            Expr::Bin(BinOp::Sub, a, b) => self.read(a)?.add(&self.read(b)?, -1.0),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                self.times(&a, &b)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                self.over(&a, &b)
            }
            Expr::Bin(BinOp::Pow, a, n) if self.fixed(n) => {
                let k = self.value(n)?;
                if k.fract() == 0.0 && k.abs() <= MAX_POWER {
                    let base = self.read(a)?;
                    let p = (0..k.abs() as u32).try_fold(Poly::number(1.0), |p, _| self.times(&p, &base))?;
                    return if k < 0.0 { self.over(&Poly::number(1.0), &p) } else { Some(p) };
                }
                if k == 0.5 {
                    return self.read(&Expr::Call(Func::Sqrt, vec![(**a).clone()]));
                }
                self.lump(e)
            }
            Expr::Call(Func::Sqrt, a) if a.len() == 1 => {
                let p = self.read(&a[0])?;
                if let Some(out) = self.opened(&p, true) {
                    return Some(out);
                }
                let (common, rest) = self.shared(&p, true)?;
                let outer = self.opened(&common, true)?;
                let own = Expr::Call(Func::Sqrt, vec![self.written(&rest)]);
                let inner = self.atom(own, Some(rest));
                self.times(&outer, &inner)
            }
            // ln(c²p) = 2 ln|c| + ln p
            Expr::Call(Func::Ln, a) if a.len() == 1 => {
                let p = self.read(&a[0])?;
                let (common, rest) = self.shared(&p, true)?;
                let (key, k) = common.single()?;
                let mut out = Poly::number(k.ln());
                for (i, n) in key.clone() {
                    let size = Expr::Call(Func::Abs, vec![self.atoms[i].e.clone()]);
                    let one = self.atom(Expr::Call(Func::Ln, vec![size]), None);
                    out = out.add(&one, f64::from(n))?;
                }
                if rest != Poly::number(1.0) {
                    let own = Expr::Call(Func::Ln, vec![self.written(&rest)]);
                    let one = self.atom(own, None);
                    out = out.add(&one, 1.0)?;
                }
                Some(out)
            }
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let p = self.read(&a[0])?;
                if let Some(out) = self.opened(&p, false) {
                    return Some(out);
                }
                let back = Poly::default().add(&p, -1.0)?;
                if self.never_negative(&p) || self.never_negative(&back) {
                    return Some(if self.never_negative(&p) { p } else { back });
                }
                let square = self.times(&p, &p)?;
                let own = Expr::Call(Func::Abs, vec![self.written(&p)]);
                Some(self.atom(own, Some(square)))
            }
            Expr::Call(Func::Sin, a) if a.len() == 1 => {
                let inner = vec![self.sorted(&a[0])];
                let cos = self.atom(Expr::Call(Func::Cos, inner.clone()), None);
                let square = Poly::number(1.0).add(&self.times(&cos, &cos)?, -1.0)?;
                Some(self.atom(Expr::Call(Func::Sin, inner), Some(square)))
            }
            Expr::Call(f @ (Func::Max | Func::Min), a) if a.len() == 2 => {
                self.extreme(*f, &a[0], &a[1])
            }
            _ => self.lump(e),
        }
    }

    /// 中の式をそろえたかたまり。そろえたら座標が消えて数になることもある（$e^{x/x}$）
    fn lump(&mut self, e: &Expr) -> Option<Poly> {
        let own = match e {
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.sorted(a)), Box::new(self.sorted(b))),
            Expr::Call(f, a) => Expr::Call(*f, a.iter().map(|a| self.sorted(a)).collect()),
            e => e.clone(),
        };
        self.lumped(own)
    }

    /// 中をそろえた式の、かたまり
    fn lumped(&mut self, own: Expr) -> Option<Poly> {
        if self.fixed(&own) {
            return self.value(&own).map(Poly::number)?.tidy();
        }
        Some(self.atom(own, None))
    }

    /// 多項式として読んで、決まった順に書き直した式（読めなければそのまま）
    fn sorted(&mut self, e: &Expr) -> Expr {
        match self.read(e) {
            Some(p) => self.written(&p),
            None => e.clone(),
        }
    }
}

/// 式の形で分かったこと
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    /// v² の係数・v の係数が、座標によらない数か
    pub fixed: [bool; 2],
}

/// g が v の 2 次以下の式と、式の形で分かるか。`names` は座標（ほかの文字はパラメータ）。分からなければ None
pub fn quadratic_shape(g: &Expr, v: &str, names: &[&str], params: &Params) -> Option<Shape> {
    let mut r = Reader { names, params, atoms: Vec::new() };
    let p = r.read(g)?;
    let own = r.atoms.iter().position(|a| matches!(&a.e, Expr::Var(n) if n == v));
    let mut fixed = [true; 2];
    for key in p.0.keys() {
        let mut degree = 0;
        for (i, n) in key {
            if Some(*i) == own {
                degree = *n;
            } else if r.atoms[*i].e.uses_var(v) {
                return None;
            }
        }
        let rest = key.iter().any(|(i, _)| Some(*i) != own);
        match degree {
            0 => {}
            1 => fixed[1] &= !rest,
            2 => fixed[0] &= !rest,
            _ => return None,
        }
    }
    Some(Shape { fixed })
}

/// e が、式の形でどこでも 0 と分かるか。`names` は式の文字の全部
pub fn vanishes(e: &Expr, names: &[&str]) -> bool {
    let params = Params::new();
    Reader { names, params: &params, atoms: Vec::new() }.read(e).is_some_and(|p| p.0.is_empty())
}

/// e が `coords` の多項式と、式の形で分かれば、その全体の次数。係数は `coords` を使わない式でよい。`names` は `coords` を含む座標・文字の全部
/// （ほかの文字は、今の値のあるパラメータ）。分からなければ None
pub fn degree(e: &Expr, coords: &[&str], names: &[&str], params: &Params) -> Option<u32> {
    let mut r = Reader { names, params, atoms: Vec::new() };
    let p = r.read(e)?;
    let own: Vec<bool> = r.atoms.iter().map(|a| matches!(&a.e, Expr::Var(n) if coords.contains(&n.as_str()))).collect();
    let mut most = 0;
    for key in p.0.keys() {
        let mut total = 0;
        for (i, n) in key {
            if own[*i] {
                total += u32::try_from(*n).ok()?;
            } else if coords.iter().any(|c| r.atoms[*i].e.uses_var(c)) {
                return None;
            }
        }
        most = most.max(total);
    }
    Some(most)
}

/// 命令の列を式に戻す（変数は `p` の変数の名前。同じ命令を何度も使って式が大きくなりすぎるもの・式の形で読めない命令があれば None）
pub fn expr_of(p: &Program) -> Option<Expr> {
    const MOST: usize = 4000;
    let (ops, out) = p.view();
    let mut made: Vec<Option<(Expr, usize)>> = Vec::with_capacity(ops.len());
    for op in &ops {
        let at = |i: &usize| made[*i].clone();
        let one = || -> Option<(Expr, usize)> {
            Some(match op {
                OpView::Const(c) if c.im == 0.0 => (Expr::Num(c.re), 1),
                OpView::Var(k) => (Expr::Var(p.vars().get(*k)?.clone()), 1),
                OpView::Neg(a) => at(a).map(|(a, n)| (Expr::Neg(Box::new(a)), n + 1))?,
                OpView::Bin(o, a, b) => {
                    let ((a, n), (b, m)) = (at(a)?, at(b)?);
                    (Expr::Bin(*o, Box::new(a), Box::new(b)), n + m + 1)
                }
                OpView::Call(f, args) => {
                    let args: Vec<(Expr, usize)> = args.iter().map(at).collect::<Option<_>>()?;
                    let size = args.iter().map(|a| a.1).sum::<usize>() + 1;
                    (Expr::Call(*f, args.into_iter().map(|a| a.0).collect()), size)
                }
                _ => return None,
            })
        };
        made.push(one().filter(|m| m.1 <= MOST));
    }
    made.swap_remove(out).map(|m| m.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 入れ子の min は、段の数に比例する時間で読む（前は 1 段ごとに 2 倍で、40 段なら終わらなかった）
    #[test]
    fn nested_extremes_are_read_once() {
        let disk = |k: usize| crate::parser::parse(&format!("(x-{k})^2+y^2-1/9")).unwrap();
        let e = (1..=40).map(disk).reduce(|a, b| Expr::Call(Func::Min, vec![a, b])).unwrap();
        assert!(quadratic_shape(&e, "x", &["x", "y"], &Params::new()).is_none());
        let away = Expr::Call(Func::Max, vec![Expr::Num(f64::NEG_INFINITY), disk(1)]);
        assert_eq!(quadratic_shape(&away, "x", &["x", "y"], &Params::new()), Some(Shape { fixed: [true, true] }));
    }
    use crate::parser::parse;

    fn shape(src: &str) -> Option<[bool; 2]> {
        let params = Params::from([("k".to_string(), C::new(0.3, 0.0))]);
        quadratic_shape(&parse(src).unwrap(), "s", &["s", "x", "y"], &params).map(|s| s.fixed)
    }

    /// 2 次以下と形で分かる式。[v² の係数, v の係数] が座標によらないか
    #[test]
    fn quadratics_are_read_from_the_form() {
        for (src, fixed) in [
            ("3", [true, true]),
            ("sin(200 pi x)", [true, true]),
            ("x^2+s^2-1", [true, true]),
            ("(x-s)^2", [true, false]),
            ("(x-s)^2-x^2+2 x s", [true, true]),
            ("x s^2+s", [false, true]),
            ("sin(100 pi x) s", [true, false]),
            ("k s^2-0.3 s^2+s", [true, true]),
            ("(s+1)^3-s^3", [true, true]),
            ("0.1 s+0.2 s-0.3 s+x", [true, true]),
            ("abs(s)^2", [true, true]),
            ("abs(x s)^2/x^2", [true, true]),
            ("sqrt(s^4)", [true, true]),
            ("sqrt(s^2+1)^2", [true, true]),
            ("(s^3+s)/(s^2+1)", [true, true]),
            ("(s^4-x^4)/(s^2+x^2)", [true, true]),
            ("s/(x^2+1)", [true, false]),
            ("sin(x)^2 s+cos(x)^2 s", [true, true]),
            ("sin(s)-sin(s)+s", [true, true]),
            ("floor(x) s", [true, false]),
            ("abs(s^2+x^2)", [true, true]),
            ("max(0,s^2)", [true, true]),
            ("min(s^2+x,s^2+x+1)", [true, true]),
        ] {
            assert_eq!(shape(src), Some(fixed), "{src}");
        }
    }

    /// 多項式の全体の次数と、命令の列から戻した式
    #[test]
    fn total_degrees() {
        let params = Params::new();
        let names = ["x", "y", "n"];
        for (src, want) in [
            ("x+2y-1", Some(1)),
            ("n x+sin(n)", Some(1)),
            ("x^2+x y", Some(2)),
            ("(x+y)^2-(x-y)^2-4 x y+3", Some(0)),
            ("sin(x n/n)-sin(x)+y", Some(1)),
            ("e^(2 x-x)-e^x", Some(0)),
            ("x^2/(x^2+n^2 x^2)+y", Some(1)),
            ("sqrt(x^4+n x^4)/x^2", Some(0)),
            ("ln(3 n x^2)-ln(x^2)", Some(0)),
            ("ln(x)-ln(x^2)", None),
            ("sqrt(x^2+n)", None),
            ("x+sin(100 pi x)", None),
            ("x+max(y,0)", None),
            ("x/y", None),
            ("x+(1-cos(16 pi x))", None),
        ] {
            let e = parse(src).unwrap();
            assert_eq!(degree(&e, &["x", "y"], &names, &params), want, "{src}");
            let back = expr_of(&Program::compile(&e, &names).unwrap()).unwrap();
            assert_eq!(degree(&back, &["x", "y"], &names, &params), want, "{src} → {back:?}");
        }
    }

    /// 標本の点では 2 次以下に見えても、違う式
    #[test]
    fn functions_that_vanish_on_the_samples_are_refused() {
        for src in [
            "sin(200 pi s)",
            "sin(100 pi s)",
            "s+sin(200 pi s)",
            "x+sin(100 pi s)^2",
            "cos(200 pi s)",
            "floor(s)",
            "floor(100 s)-100 s",
            "abs(s)",
            "sqrt(s^2)",
            "sqrt(s)",
            "s^3",
            "1/s",
            "s^2/(s^2+1)",
            "max(s^2,0.0001)",
            "min(s^2-1,(s-3)^2-1)",
            "abs(s^2-1)",
            "exp(-10^6 (s-0.2)^2)",
            "(s-0.37)(s+1.29)(s-0.93)(s-2.13)(s+0.52)",
            "(100 s-37)(100 s+81)(100 s-53) x",
            "s sin(200 pi s)",
            "(s^3+1)/(s^2+1)",
            "10^(-13) s^3",
        ] {
            assert_eq!(shape(src), None, "{src}");
        }
    }
}
