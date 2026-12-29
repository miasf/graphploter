//! 関数の級数 $\sum_k c(x)\,q(x)^k R(k)$ の収束する範囲と閉じた形（文書 33 の TI8）。
//!
//! べき級数 $\sum c_k (x-a)^k$ は、項の比の極限 $\lim\left|\frac{t_{k+1}}{t_k}\right| = |q(x)|\,L$ で決まる: 1 より小さい所で収束し、
//! 大きい所で発散する。ちょうど 1 の端は、項が $(\pm1)^k k^p\left(1+O\left(\frac1k\right)\right)$ の形になるので、
//! $+1$ なら $p<-1$、$-1$ なら $p<0$ のときだけ収束する（ガウスの判定・ライプニッツの判定）。
//! $R(k)$ は有理関数・その有理数乗・階乗（$\Gamma(ak+b)$）・$(ak+b)^{ck+d}$ の積。ほかの形は答えない（None）

use super::infinite_sum::{has, linear_in, split_geometric, symbolic_sum};
use super::num::{self, Int, Rat};
use super::poly;
use super::term::{mul, pow, Atom, Term};
use crate::functions::Func;
use dashu::base::Abs;

/// 収束する範囲
pub struct Region {
    /// 項の比の極限 $q(x)L$。`None` なら、階乗が勝って比が 0（どこでも収束）か ∞（底が 0 の点だけ）
    pub ratio: Option<Term>,
    /// 底 $q(x)$（係数の $L$ を掛ける前）
    pub base: Term,
    /// 比が ∞（$\sum k!\,x^k$）
    pub nowhere: bool,
    /// 範囲の文（「−1 ≤ x < 1」）
    pub text: String,
    /// 閉じた形（$\frac{1}{1-x}$）。範囲の中だけで正しい
    pub closed: Option<Term>,
    /// 中心 $a$・比が 1 になる幅 $\rho$（比が 0 か ∞ なら底が 1 になる幅）・底のべき $m$（$(x-a)^m$。分母にあれば負）
    pub shape: (f64, f64, f64),
    /// 比がちょうど $+1$・$-1$ の端で収束するか
    pub ends: [bool; 2],
}

impl Region {
    /// 比（どこでも収束するなら底）の大きさが `u` になる、中心の右の点と左の点
    pub fn at(&self, u: f64) -> [f64; 2] {
        let (a, rho, m) = self.shape;
        let d = rho * u.powf(1.0 / m);
        [a + d, a - d]
    }
}

/// 項の増え方: $|R(k+1)/R(k)|$ が $L\,k^{s}$ に近づき、$s = 0$・$L = 1$ のとき $R(k) \approx C k^{p}$
struct Growth {
    s: Rat,
    l: Vec<Term>,
    p: Rat,
}

fn growth(rest: &Term, k: &str) -> Option<Growth> {
    let fs: Vec<Term> = match rest {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut g = Growth { s: Rat::ZERO, l: Vec::new(), p: Rat::ZERO };
    let half = Rat::from_parts(Int::ONE, num::Nat::from(2u8));
    // Γ(ak + b)^e
    let gamma = |g: &mut Growth, arg: &Term, e: &Rat| -> Option<()> {
        let (a, b) = linear_in(arg, k)?;
        let (a, b) = (a.as_rat()?.clone(), b.as_rat()?.clone());
        if num::sign(&a) <= 0 {
            return None;
        }
        g.s += &(a.clone() * e);
        g.l.push(pow(Term::Num(a.clone()), Term::Num(a * e)));
        g.p += &((b - &half) * e);
        Some(())
    };
    for f in &fs {
        if let Some((n, d)) = poly::to_rational(f, k) {
            g.p += &Rat::from(Int::from(n.deg() - d.deg()));
            continue;
        }
        match f {
            Term::Fn(Func::Gamma, args) if args.len() == 1 => gamma(&mut g, &args[0], &Rat::ONE)?,
            Term::Pow(b, e) => match (&**b, e.as_rat()) {
                (Term::Fn(Func::Gamma, args), Some(e)) if args.len() == 1 => gamma(&mut g, &args[0], e)?,
                (b, Some(e)) => {
                    let (n, d) = poly::to_rational(b, k)?;
                    g.p += &(Rat::from(Int::from(n.deg() - d.deg())) * e);
                }
                // (ak + b)^{ck + d}: 比は (ak)^c e^c
                (b, None) => {
                    let (a, _) = linear_in(b, k)?;
                    let (c, d) = linear_in(e, k)?;
                    let (a, c, d) = (a.as_rat()?.clone(), c.as_rat()?.clone(), d.as_rat()?.clone());
                    if num::sign(&a) <= 0 {
                        return None;
                    }
                    g.s += &c;
                    g.l.push(pow(Term::Num(a), Term::Num(c.clone())));
                    g.l.push(pow(Term::Atom(Atom::E), Term::Num(c)));
                    g.p += &d;
                }
            },
            _ => return None,
        }
    }
    Some(g)
}

/// 数の文: 分母の小さい分数・小さい整数の平方根はそのまま、ほかは小数
pub(super) fn number(v: f64) -> String {
    let square = (v * v).round();
    if (2.0..=100.0).contains(&square) && (v * v - square).abs() < 1e-11 * square && (v - v.round()).abs() > 1e-9 {
        return format!("{}√{square}", if v < 0.0 { "−" } else { "" });
    }
    let q = (2..=20).find(|q| (v * *q as f64 - (v * *q as f64).round()).abs() < 1e-11 * v.abs().max(1.0) * *q as f64);
    match q {
        Some(q) if (v - v.round()).abs() > 1e-9 && v.abs() < 1000.0 => format!("{}/{q}", (v * q as f64).round()).replace('-', "−"),
        _ => crate::critical::num_text(v),
    }
}

fn real(t: &Term) -> Option<f64> {
    let (re, im) = super::ball::value(t, 64).ok()?.to_f64();
    (im == 0.0 && re.is_finite()).then_some(re)
}

/// 級数 $\sum_{k\ge lo} t$（`t` は `x` と `k` の式）の収束する範囲
pub fn region(t: &Term, k: &str, lo: i64, x: &str) -> Option<Region> {
    let (c, q, rest) = split_geometric(t, k);
    if c.is_zero() || rest.is_zero() || !has(&q, x) || has(&rest, x) {
        return None;
    }
    // 値の無い項（分母が 0 になる k）があれば、どの x でも和は無い
    let whole = |f: &Term| poly::to_rational(f, k).is_none_or(|(_, d)| (lo..lo.saturating_add(256)).all(|j| num::sign(&d.eval(&Rat::from(Int::from(j)))) != 0));
    let parts = match &rest {
        Term::Mul(v) => v.as_slice(),
        other => std::slice::from_ref(other),
    };
    if !parts.iter().all(whole) {
        return None;
    }
    let g = growth(&rest, k)?;
    // q = α (x − a)^m か α / (x − a)^m
    let (n, d) = poly::to_rational(&q, x)?;
    let (p, flip) = match (n.deg(), d.deg()) {
        (m, 0) if m > 0 => (n.scale(&(Rat::ONE / d.0[0].clone())), false),
        (0, m) if m > 0 => (d.scale(&(Rat::ONE / n.0[0].clone())), true),
        _ => return None,
    };
    let m = p.deg();
    let lead = p.0.last()?.clone();
    let center = -p.0[m as usize - 1].clone() / (lead.clone() * Rat::from(Int::from(m)));
    if poly::Poly::new(vec![-center.clone(), Rat::ONE]).pow(m as u32).scale(&lead).0 != p.0 {
        return None;
    }
    let a = center.to_f64().value();
    let closed = symbolic_sum(t, k, &Int::from(lo)).ok();
    let size = lead.clone().abs().to_f64().value();
    let power = if flip { -(m as f64) } else { m as f64 };
    let sign = num::sign(&g.s);
    if sign != 0 {
        // 階乗が勝つ: 比は 0 か ∞。底が分母にある形（1/x^k）は、中心で定義されない
        let nowhere = sign > 0;
        let text = match (nowhere, flip) {
            (false, false) => format!("すべての {x}"),
            (false, true) => format!("{x} ≠ {}", number(a)),
            (true, false) => format!("{x} = {} だけ", number(a)),
            (true, true) => return None,
        };
        return Some(Region { ratio: None, base: q, nowhere, text, closed: if nowhere { None } else { closed }, shape: (a, size.powf(-1.0 / m as f64), power), ends: [false; 2] });
    }
    let l = mul(g.l.clone());
    // |x − a| < ρ（flip なら > ρ）
    let scale = if flip { 1.0 / real(&l)? } else { real(&l)? };
    let rho = (1.0 / (size * scale)).powf(1.0 / m as f64);
    if !(rho.is_finite() && rho > 0.0) {
        return None;
    }
    // 端での収束: q L の符号と、項のべき p。係数 c(x) が 0 になる端は、項がすべて 0
    let kept = [&g.p + Rat::ONE, g.p.clone()].map(|p| num::sign(&p) < 0);
    let ends = |right: bool| -> bool {
        let at = if right { a + rho } else { a - rho };
        let plain = |c: &Term| -> Option<bool> {
            let v = super::diff::subst(c, x, &Term::Num(num::rat_of_literal(at)?));
            Some(real(&v)?.abs() < 1e-9)
        };
        if has(&c, x) && plain(&c) == Some(true) {
            return true;
        }
        let positive = (num::sign(&lead) > 0) == (right || m % 2 == 0);
        kept[usize::from(!positive)]
    };
    let (left, right) = (ends(false), ends(true));
    let (lo_text, hi_text) = (number(a - rho), number(a + rho));
    let mark = |closed: bool| if closed { "≤" } else { "<" };
    let text = if flip {
        format!("{x} {} {lo_text}, {hi_text} {} {x}", mark(left), mark(right))
    } else {
        format!("{lo_text} {} {x} {} {hi_text}", mark(left), mark(right))
    };
    Some(Region { ratio: Some(mul(vec![q.clone(), l])), base: q, nowhere: false, text, closed, shape: (a, rho, power), ends: kept })
}

/// 展開した項の式 `body` から（[`region`]）
pub fn of_body(body: &crate::parser::Expr, k: &str, lo: i64, x: &str, params: &crate::eval::Params) -> Option<Region> {
    let (r, _) = super::with_work_limit(400_000, || -> Option<Region> {
        let defs = crate::expand::current_defs();
        let mut c = super::convert::Converter::new(&defs, params);
        let vars = [k, x].map(|v| (v.to_string(), Term::Sym(v.to_string()))).to_vec();
        let t = c.term_with(vars, body).ok()?;
        region(&t, k, lo, x)
    });
    r
}
