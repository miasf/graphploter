//! べきの和の条件の下の、べきの和・単項式の上限: $x^4+y^4\le1\Rightarrow x^2+y^2\le\sqrt2$・$\max_{x^2+y^2=1}x^2y=\frac2{3\sqrt3}$。
//!
//! 条件 $\sum c_i\lvert x_i\rvert^a\le r$（$c_i>0$、$r>0$）の下で、
//!
//! - $b<a$ のとき $\sum d_i\lvert x_i\rvert^b$（$d_i\ge0$）の最大は、ヘルダーの不等式から
//!   $\Bigl(\sum(d_i^a/c_i^b)^{\frac1{a-b}}\Bigr)^{\frac{a-b}a}r^{\frac ba}$。等号になる点があるので、ちょうどこの値
//! - $b\ge a$ のとき、最大は 1 つの文字だけに全部を配ったときの $\max_id_i(r/c_i)^{b/a}$
//! - 単項式 $k\prod\lvert x_i\rvert^{m_i}$ の最大は、相加相乗平均の不等式から $k\prod\bigl(\frac{m_ir}{c_iS}\bigr)^{m_i/a}$（$S=\sum m_i$）
//!
//! 絶対値の無い奇数乗の項は、符号を選べるので $\lvert d_i\rvert$ で、偶数乗の負の係数の項は 0 にするのがいちばん良い。
//! 上限の値がちょうど分かるので、真も偽も言える

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "べきの和の条件の下での最大（ヘルダーの不等式・相加相乗平均の不等式の等号の値）と比べて確かめた";

/// 単項式: 係数と、文字ごとの（名前・指数・符号の付く奇数乗か）
#[derive(Debug, Clone)]
struct Mono {
    k: Rat,
    powers: Vec<(String, u32, bool)>,
}

fn num(q: &Rat) -> Option<Expr> {
    crate::logic::endless::fraction(q)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

struct Page<'a> {
    letters: &'a [String],
    params: &'a Params,
}

impl Page<'_> {
    fn fixed(&self, e: &Expr) -> bool {
        !self.letters.iter().any(|v| e.uses_var(v))
    }

    fn mono(&self, e: &Expr) -> Option<Mono> {
        if self.fixed(e) {
            return Some(Mono { k: super::fraction_of(e, self.params)?, powers: Vec::new() });
        }
        match e {
            Expr::Var(n) => Some(Mono { k: Rat::ONE, powers: vec![(n.clone(), 1, true)] }),
            Expr::Neg(a) => self.mono(a).map(|m| Mono { k: -m.k, ..m }),
            Expr::Call(Func::Abs, v) => {
                let [a] = v.as_slice() else { return None };
                let m = self.mono(a)?;
                Some(Mono { k: if m.k < Rat::ZERO { -m.k } else { m.k }, powers: m.powers.into_iter().map(|(n, p, _)| (n, p, false)).collect() })
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.mono(a)?, self.mono(b)?);
                let mut powers = a.powers;
                for (n, p, odd) in b.powers {
                    match powers.iter_mut().find(|x| x.0 == n) {
                        Some(x) => {
                            // |x|·x の符号は x
                            x.1 += p;
                            x.2 ^= odd;
                        }
                        None => powers.push((n, p, odd)),
                    }
                }
                Some(Mono { k: a.k * b.k, powers })
            }
            Expr::Bin(BinOp::Div, a, b) if self.fixed(b) => {
                let (m, d) = (self.mono(a)?, super::fraction_of(b, self.params)?);
                (d != Rat::ZERO).then(|| Mono { k: m.k / d, powers: m.powers })
            }
            Expr::Bin(BinOp::Pow, a, n) => {
                let Expr::Num(n) = **n else { return None };
                if n.fract() != 0.0 || !(1.0..=32.0).contains(&n) {
                    return None;
                }
                let (m, n) = (self.mono(a)?, n as u32);
                Some(Mono { k: (0..n).fold(Rat::ONE, |s, _| s * m.k.clone()), powers: m.powers.into_iter().map(|(v, p, odd)| (v, p * n, odd && n % 2 == 1)).collect() })
            }
            _ => None,
        }
    }

    /// 文字の項と、数の項（符号つき。有理数でなくてもよい）
    fn terms(&self, e: &Expr, minus: bool, out: &mut Vec<Mono>, rest: &mut Vec<Expr>) -> Option<()> {
        match e {
            e if self.fixed(e) => rest.push(if minus { Expr::Neg(Box::new(e.clone())) } else { e.clone() }),
            Expr::Neg(a) => return self.terms(a, !minus, out, rest),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                self.terms(a, minus, out, rest)?;
                self.terms(b, minus ^ (*op == BinOp::Sub), out, rest)?;
            }
            e => {
                let m = self.mono(e)?;
                let k = if minus { -m.k } else { m.k };
                match out.iter_mut().find(|o| o.powers == m.powers) {
                    Some(o) => o.k = o.k.clone() + k,
                    None => out.push(Mono { k, ..m }),
                }
            }
        }
        Some(())
    }

    /// 不等式 1 つを「文字の項の和 ≤ 数」に（等式・狭い不等式の印つき）
    fn below(&self, f: &Formula) -> Option<(Vec<Mono>, Expr, Rel)> {
        let Formula::Chain(c) = f else { return None };
        let ([a, b], [r]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
        let (small, large, r) = match r {
            Rel::Le | Rel::Lt | Rel::Eq => (a, b, *r),
            Rel::Ge => (b, a, Rel::Le),
            Rel::Gt => (b, a, Rel::Lt),
        };
        let (mut terms, mut rest) = (Vec::new(), Vec::new());
        self.terms(small, false, &mut terms, &mut rest)?;
        self.terms(large, true, &mut terms, &mut rest)?;
        terms.retain(|m| m.k != Rat::ZERO);
        let sum = rest.into_iter().reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0));
        Some((terms, Expr::Neg(Box::new(sum)), r))
    }

    fn sign(&self, e: &Expr) -> Option<i32> {
        crate::belongs::order(e, &Expr::Num(0.0), self.params)
    }
}

/// 条件 $\sum c_i\lvert x_i\rvert^a\le r$
struct Ball {
    parts: Vec<(String, Rat)>,
    power: u32,
    radius: Rat,
    rel: Rel,
}

impl Ball {
    fn read(f: &Formula, page: &Page) -> Option<Ball> {
        let (mut terms, mut radius, rel) = page.below(f)?;
        // 等式は、両辺の符号をそろえる
        if rel == Rel::Eq && terms.iter().all(|m| m.k < Rat::ZERO) {
            terms.iter_mut().for_each(|m| m.k = -m.k.clone());
            radius = Expr::Neg(Box::new(radius));
        }
        let radius = super::fraction_of(&radius, page.params).filter(|r| *r > Rat::ZERO)?;
        let mut parts = Vec::new();
        let mut power = None;
        for m in terms {
            let [(n, p, odd)] = m.powers.as_slice() else { return None };
            if m.k <= Rat::ZERO || *odd || *power.get_or_insert(*p) != *p || parts.iter().any(|(v, _)| v == n) {
                return None;
            }
            parts.push((n.clone(), m.k));
        }
        Some(Ball { parts, power: power?, radius, rel })
    }

    fn weight(&self, n: &str) -> Option<Rat> {
        self.parts.iter().find(|p| p.0 == n).map(|p| p.1.clone())
    }

    /// $\sum d_i x_i^b$ か単項式 1 つの最大。どの項も正にできなければ None
    fn most(&self, terms: &[Mono]) -> Option<Expr> {
        let a = self.power;
        let power = |q: &Rat, n: u32| (0..n).fold(Rat::ONE, |s, _| s * q.clone());
        let root = |q: &Rat, n: u32| -> Option<Expr> { Some(if n == 1 { num(q)? } else { bin(BinOp::Pow, num(q)?, bin(BinOp::Div, Expr::Num(1.0), Expr::Num(f64::from(n)))) }) };
        let size = |q: &Rat| if *q < Rat::ZERO { -q.clone() } else { q.clone() };
        if let [m] = terms {
            if m.powers.len() > 1 {
                if m.k < Rat::ZERO && !m.powers.iter().any(|p| p.2) {
                    return None;
                }
                let s = Rat::from(m.powers.iter().map(|p| p.1).sum::<u32>());
                let mut q = power(&size(&m.k), a);
                for (n, p, _) in &m.powers {
                    q = q * power(&(Rat::from(*p) * self.radius.clone() / (self.weight(n)? * s.clone())), *p);
                }
                return root(&q, a);
            }
        }
        let mut b = None;
        let mut parts: Vec<(Rat, Rat)> = Vec::new();
        for m in terms {
            let [(n, p, odd)] = m.powers.as_slice() else { return None };
            if *b.get_or_insert(*p) != *p {
                return None;
            }
            // 同じ文字の x と |x| の混ざった式は読まない
            if terms.iter().filter(|o| o.powers[0].0 == *n).count() > 1 {
                return None;
            }
            let c = self.weight(n)?;
            if *odd || m.k > Rat::ZERO {
                parts.push((size(&m.k), c));
            }
        }
        let b = b?;
        if parts.is_empty() {
            return None;
        }
        if b >= a {
            // (d^a (r/c)^b)^{1/a} の最大
            let q = parts.iter().map(|(d, c)| power(d, a) * power(&(self.radius.clone() / c.clone()), b)).max()?;
            return root(&q, a);
        }
        let p = a - b;
        let each: Vec<Rat> = parts.iter().map(|(d, c)| power(d, a) / power(c, b)).collect();
        if each.iter().all(|q| *q == each[0]) {
            // (n q^{1/p})^{p/a} r^{b/a} = (n^p q r^b)^{1/a}
            return root(&(power(&Rat::from(each.len() as u32), p) * each[0].clone() * power(&self.radius, b)), a);
        }
        let sum = each.iter().map(|q| root(q, p)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|x, y| bin(BinOp::Add, x, y))?;
        let over = |n: u32| bin(BinOp::Div, Expr::Num(f64::from(n)), Expr::Num(f64::from(a)));
        Some(bin(BinOp::Mul, bin(BinOp::Pow, sum, over(p)), bin(BinOp::Pow, num(&self.radius)?, over(b))))
    }
}

fn whole(range: Option<&SetE>) -> bool {
    match range {
        None | Some(SetE::Numbers('ℝ')) => true,
        Some(SetE::Interval { lo, hi, .. }) => lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1),
        _ => false,
    }
}

/// $\forall x,y\ (\text{べきの和の条件}\Rightarrow\text{べきの和}\le R)$ の真偽。形が違えば None
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let mut letters = Vec::new();
    let mut now = f;
    while let Formula::Quant { exists: false, var, range, body } = now {
        if !whole(range.as_deref()) || letters.contains(var) || params.contains_key(var) {
            return None;
        }
        letters.push(var.clone());
        now = body;
    }
    // {…} ⊆ {…} の文は、∀p (p ∈ A ⇒ p ∈ B) の形で届く。条件の側は、もう開いてある
    let Formula::Implies(a, b) = now else { return None };
    let page = Page { letters: &letters, params };
    let single = |f: &Formula| if let Formula::And(v) = f { if let [g] = v.as_slice() { g.clone() } else { f.clone() } } else { f.clone() };
    let ball = Ball::read(&single(a), &page)?;
    let (terms, bound, rel) = page.below(&single(b))?;
    if rel == Rel::Eq || terms.is_empty() {
        return None;
    }
    let top = ball.most(&terms)?;
    let order = crate::belongs::order(&top, &bound, params)?;
    Some(if rel == Rel::Lt && ball.rel != Rel::Lt { order < 0 } else { order <= 0 })
}

/// 集合 $\{g\mid\text{べきの和の条件}\}$ の最大（`up` でなければ最小）が `value` か
pub(super) fn best(set: &SetE, value: &Expr, up: bool, attained: bool, params: &Params) -> Option<bool> {
    let SetE::Builder { point, cond } = set else { return None };
    let mut letters = Vec::new();
    cond.collect_vars(&mut letters);
    letters.sort();
    letters.dedup();
    letters.retain(|n| !params.contains_key(n));
    let page = Page { letters: &letters, params };
    page.fixed(value).then_some(())?;
    let ball = Ball::read(cond, &page)?;
    if attained && ball.rel == Rel::Lt {
        return None;
    }
    let point = crate::expand::expand(point, params).ok()?;
    let mut free = Vec::new();
    point.collect_vars(&mut free);
    if free.iter().any(|n| !letters.contains(n) && !params.contains_key(n)) {
        return None;
    }
    let (mut terms, mut rest) = (Vec::new(), Vec::new());
    page.terms(&point, !up, &mut terms, &mut rest)?;
    terms.retain(|m| m.k != Rat::ZERO);
    let top = rest.into_iter().fold(ball.most(&terms)?, |a, b| bin(BinOp::Add, a, b));
    let top = if up { top } else { Expr::Neg(Box::new(top)) };
    let same = page.sign(&bin(BinOp::Sub, top.clone(), value.clone())).or_else(|| crate::belongs::order(&top, value, params))?;
    Some(same == 0)
}

/// 不等式 1 つの文（テスト用に、並びから作る）
#[cfg(test)]
fn chain(a: &str, r: Rel, b: &str) -> Formula {
    let e = |t: &str| crate::parser::parse(t).unwrap();
    Formula::Chain(crate::parser::Chain { exprs: vec![e(a), e(b)], rels: vec![r], pos: vec![0, 0] })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holds(p: (&str, Rel, &str), q: (&str, Rel, &str), letters: &[&str]) -> Option<bool> {
        let body = Formula::Implies(Box::new(chain(p.0, p.1, p.2)), Box::new(chain(q.0, q.1, q.2)));
        let f = letters.iter().rev().fold(body, |f, v| Formula::Quant { exists: false, var: v.to_string(), range: None, body: Box::new(f) });
        decide(&f, &Params::new())
    }

    #[test]
    fn largest_values_are_sharp() {
        use Rel::*;
        let xy = &["x", "y"][..];
        assert_eq!(holds(("x^(4)+y^(4)", Le, "1"), ("x^(2)+y^(2)", Le, "sqrt(2)"), xy), Some(true));
        assert_eq!(holds(("x^(4)+y^(4)", Le, "1"), ("x^(2)+y^(2)", Lt, "sqrt(2)"), xy), Some(false));
        assert_eq!(holds(("x^(4)+y^(4)", Lt, "1"), ("x^(2)+y^(2)", Lt, "sqrt(2)"), xy), Some(true));
        assert_eq!(holds(("x^(2)+2y^(2)", Le, "1"), ("x+y", Le, "sqrt(3/2)"), xy), Some(true));
        assert_eq!(holds(("x^(2)+2y^(2)", Le, "1"), ("x-y", Le, "6/5"), xy), Some(false));
        // 奇数乗でも偶数乗でもない符号
        assert_eq!(holds(("x^(2)+y^(2)", Le, "1"), ("x^(4)-y^(4)", Le, "1"), xy), Some(true));
        assert_eq!(holds(("abs(x)+abs(y)", Le, "2"), ("x^(2)+y^(2)", Le, "4"), xy), Some(true));
        assert_eq!(holds(("abs(x)+abs(y)", Le, "2"), ("x^(2)+y^(2)", Le, "3"), xy), Some(false));
        // 下から押さえる向き（−x − y ≤ √2）
        assert_eq!(holds(("x^(2)+y^(2)", Eq, "1"), ("x+y", Ge, "-sqrt(2)"), xy), Some(true));
        // 条件に無い文字・向きの逆の条件は読まない
        assert_eq!(holds(("x^(2)", Le, "1"), ("x+y", Le, "2"), xy), None);
        assert_eq!(holds(("x^(2)+y^(2)", Ge, "1"), ("x+y", Le, "2"), xy), None);
    }
}
