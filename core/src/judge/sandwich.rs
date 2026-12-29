//! たたみ込めない和の文 $\forall n\in\mathbb N,\ \sum_{k=1}^{n}\frac1{k^2}<2$ を、比べる和ではさんで決める（文書 33）。
//!
//! 項 $t(k)$ が、ある番号 $K$ から先でずっと正なら（負なら符号を替える）、部分和 $S_n$ は $K$ から先で増え続ける。だから
//! - $S_n>c$・$S_n\ge c$ は、$K$ までの和を分数の計算で比べれば決まる
//! - $S_n<c$・$S_n\le c$ は、$K$ までの和と、和の極限 $L\le c$ で決まる（$S_n$ は $L$ に届かないので、$L=c$ でも成り立つ）
//!
//! $L$ は、残りの和をはさんで求める:
//! - 項が有理関数 $\sim ak^{-g}$（$g\ge2$）なら、$F(k)=\frac{a'}{(g-1)(k+\frac12-s)^{g-1}}$ の差 $F(k-1)-F(k)$ と比べる。大小は、
//!   $k\to k+K$ と置き換えた多項式の係数が全部同じ符号になることで確かめる（途中の番号を試すのではない）
//! - 隣の項との比が $\rho<1$ 以下なら、等比数列と比べる（$\frac1{k!}$・$\frac k{2^k}$）
//! - $g\le1$ なら、和はいくらでも大きくなる
//!
//! $\exists n$ の文は、否定の $\forall n$ の文で。
//! はさんでも $c$ と分けられなければ、$L$ の正確な値（$\frac{\pi^2}6$ など）が $c$ と等しいかを見る。それでも決まらなければ None

use super::{closed, induction};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::finite_sum::{shifted, step_ratio};
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::term::{sub, Term};
use crate::exact::{ball, diff, values};
use crate::parser::{Expr, Formula, Rel};
use std::cell::RefCell;

/// 仕事の量の上限
const WORK: u64 = 1_500_000;
/// 分数の計算で足す番号の数（はさむ幅が足りなければ、次の数まで）
const STEPS: [i64; 4] = [12, 40, 120, 240];

/// 決まった答え
pub(super) struct Found {
    pub truth: bool,
    /// 外れる番号（偽で、番号まで分かったとき）
    pub at: Option<i64>,
    /// 番号の文字
    pub var: String,
    pub note: String,
}

fn whole(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

/// $x\ge0$ でいつも正か: 係数がすべて 0 以上で、定数項が正
fn positive(p: &Poly) -> bool {
    p.0.first().is_some_and(|c| num::sign(c) > 0) && p.0.iter().all(|c| num::sign(c) >= 0)
}

/// 文が $\forall n\ (c_1S_n+c_0\ \mathrm{rel}\ 0)$ の形なら、その答え
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Found> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    let least = closed::whole_from(range.as_deref())??;
    let mut parts = Vec::new();
    links(body, &mut parts)?;
    // ∃n (S > c) は、∀n (S ≤ c) の否定
    if *exists {
        let [(l, rel, r)] = parts.as_slice() else { return None };
        let back = match rel {
            Rel::Lt => Rel::Ge,
            Rel::Le => Rel::Gt,
            Rel::Gt => Rel::Le,
            Rel::Ge => Rel::Lt,
            Rel::Eq => return None,
        };
        let got = crate::exact::with_work_limit(WORK, || one(var, least, l, back, r, params)).0?;
        return Some(Found { truth: !got.truth, ..got });
    }
    let mut last: Option<Found> = None;
    for (l, rel, r) in parts {
        let got = crate::exact::with_work_limit(WORK, || one(var, least, &l, rel, &r, params)).0?;
        if !got.truth {
            return Some(got);
        }
        last = Some(got);
    }
    last
}

/// ∧ でつないだ大小の並び
fn links(f: &Formula, out: &mut Vec<(Expr, Rel, Expr)>) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|g| links(g, out)),
        Formula::Chain(c) => {
            for (k, r) in c.rels.iter().enumerate() {
                if *r == Rel::Eq {
                    return None;
                }
                out.push((c.exprs[k].clone(), *r, c.exprs[k + 1].clone()));
            }
            Some(())
        }
        _ => None,
    }
}

const SUM: &str = "#S";

/// 和 $\sum_{k=lo}^{n+d}t(k)$
struct Sum {
    k: String,
    lo: i64,
    shift: i64,
    body: Expr,
}

fn one(n: &str, least: i64, l: &Expr, rel: Rel, r: &Expr, params: &Params) -> Option<Found> {
    let sums: RefCell<Vec<Expr>> = RefCell::new(Vec::new());
    let read = |e: &Expr| {
        induction::opened(e).rewrite(&|x| match x {
            Expr::Binder { op, args, body, .. } if op == "sum" && args.len() == 2 && args[1].uses_var(n) && !args[0].uses_var(n) && !body.uses_var(n) => {
                let mut s = sums.borrow_mut();
                if !s.contains(x) {
                    s.push(x.clone());
                }
                Some(Expr::Var(SUM.into()))
            }
            _ => None,
        })
    };
    let (l, r) = (read(l), read(r));
    let sums = sums.into_inner();
    let [Expr::Binder { var: k, args, body, .. }] = &sums[..] else { return None };
    if l.uses_var(n) || r.uses_var(n) {
        return None;
    }
    let lo = match &args[0] {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => *v as i64,
        _ => return None,
    };
    let mut inside = Vec::new();
    body.collect_vars(&mut inside);
    if inside.iter().any(|v| v != k) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let own = |v: &str| (v.to_string(), Term::Sym(v.to_string()));
    let end = c.term_with(vec![own(n)], &args[1]).ok()?;
    let shift = i64::try_from(num::as_int(sub(end, Term::Sym(n.into())).as_rat()?)?).ok()?;
    // rel の左 − 右 = c₁ S + c₀
    let h = crate::exact::commands::expand(&sub(c.term_with(vec![own(SUM)], &l).ok()?, c.term_with(vec![own(SUM)], &r).ok()?));
    let slope = diff::diff(&h, SUM).ok().filter(Term::is_number)?;
    let base = diff::subst(&h, SUM, &Term::zero());
    let up = values::real_sign(&slope).filter(|s| *s != 0)?;
    // S と比べる数
    let bar = crate::exact::commands::expand(&crate::exact::term::div(crate::exact::term::neg(base), slope));
    if !bar.is_number() {
        return None;
    }
    let sum = Sum { k: k.clone(), lo, shift, body: (**body).clone() };
    let (below, strict) = match rel {
        Rel::Lt => (up > 0, true),
        Rel::Le => (up > 0, false),
        Rel::Gt => (up < 0, true),
        Rel::Ge => (up < 0, false),
        Rel::Eq => return None,
    };
    let (truth, at, note) = compare(&sum, least, below, strict, &bar, &mut c)?;
    Some(Found { truth, at: at.map(|m| m - shift), var: n.into(), note })
}

/// 項の先の様子
enum Tail {
    /// 番号 `from` から先の項は $F(k-1)-F(k)$ より小さい（$F(k)=\frac{a}{(g-1)(k+\frac12-s)^{g-1}}$）
    Power { a: Rat, g: u32, s: Rat },
    /// 番号 `from` から先で、隣の項との比が ρ 以下
    Ratio(Rat),
    /// 和は限りなく大きくなる
    Endless,
}

impl Tail {
    /// 番号 m より先の項の和の、上からの限り（`next` は t(m+1)）
    fn over(&self, m: i64, next: &Rat) -> Option<Rat> {
        match self {
            Tail::Power { a, g, s } => {
                let x = whole(m) + Rat::from(Int::from(1)) / whole(2) - s;
                let mut d = whole(i64::from(*g) - 1);
                for _ in 1..*g {
                    d *= &x;
                }
                Some(a.clone() / d)
            }
            Tail::Ratio(rho) => Some(next.clone() / (Rat::ONE - rho)),
            Tail::Endless => None,
        }
    }
}

/// 全部の番号 $m\ge$ `least + shift` で $S_m<$（`below`。でなければ $>$）`bar` か。答え・外れる番号・確かめ方
fn compare(sum: &Sum, least: i64, below: bool, strict: bool, bar: &Term, c: &mut Converter) -> Option<(bool, Option<i64>, String)> {
    let k = sum.k.as_str();
    if !closed::defined_from(&sum.body, k, sum.lo, c) && !factorials(&sum.body) {
        return None;
    }
    let t = c.term_with(vec![(k.to_string(), Term::Sym(k.into()))], &sum.body).ok()?;
    let at = |j: i64| -> Option<Rat> { diff::subst_checked(&t, k, &Term::int(j)).ok()?.as_rat().cloned() };
    // 先の項の符号と、はさみ方
    let (from, plus, tail) = ending(&t, k, sum.lo, &at)?;
    // 項が負の和は、−S と −c で
    let sign = |q: Rat| if plus { q } else { -q };
    let bar = if plus { bar.clone() } else { crate::exact::commands::expand(&crate::exact::term::neg(bar.clone())) };
    let below = below == plus;
    let side = |q: &Rat| values::real_sign(&sub(Term::Num(q.clone()), bar.clone()));
    let fits = |s: i32| if below { s < 0 || (!strict && s == 0) } else { s > 0 || (!strict && s == 0) };
    // 空の和から
    let first = (least + sum.shift).max(sum.lo - 1);
    let mut total = Rat::ZERO;
    let mut m = sum.lo - 1;
    let start = from.max(first);
    let word = |f: &str| f.to_string();
    'squeeze: for steps in STEPS {
        while m < start + steps {
            if m >= first {
                // 右辺との差が、高い精度の計算でも見分けられないほど小さい（e − 1 と、その部分和など）
                let Some(s) = side(&total) else { break 'squeeze };
                if !fits(s) {
                    return Some((false, Some(m), word("部分和を分数で計算して確かめた")));
                }
            }
            // from から先は増えるだけなので、下からの条件は、もう全部で成り立つ
            if !below && m >= start {
                return Some((true, None, format!("k > {from} の項の符号は変わらず、そこまでの和は分数で計算して確かめた")));
            }
            m += 1;
            total += sign(at(m)?);
        }
        let Some(s) = side(&total) else { break };
        if !fits(s) {
            return Some((false, Some(m), word("部分和を分数で計算して確かめた")));
        }
        let Some(rest) = tail.over(m, &sign(at(m + 1)?)) else {
            return Some((false, None, word("項は 1/k の定数倍より小さくならないので、和の大きさはいくらでも大きくなる")));
        };
        let Some(top) = side(&(total.clone() + &rest)) else { break };
        if top <= 0 {
            return Some((true, None, match &tail {
                Tail::Ratio(q) => format!("比べる和ではさんで確かめた: {m} 番目までの和は分数で計算し、その先は、隣の項との比が {q} 以下の等比数列と比べた"),
                _ => format!("比べる和ではさんで確かめた: {m} 番目までの和は分数で計算し、その先は、隣どうしで消える大きめの和と比べた"),
            }));
        }
    }
    // 下からの条件は、ここまでで決まっている
    if !below || m <= start {
        return None;
    }
    // 極限がちょうど c か（和は極限に届かない）
    let limit = c.term(&Expr::Binder { op: "sum".into(), var: sum.k.clone(), args: vec![Expr::Num(sum.lo as f64), Expr::Num(f64::INFINITY)], body: Box::new(sum.body.clone()) }).ok()?;
    let limit = if plus { limit } else { crate::exact::term::neg(limit) };
    let near = ball::value(&limit, 64).ok()?.to_f64().0;
    let (low, high) = (total.to_f64().value(), (total.clone() + tail.over(m, &sign(at(m + 1)?))?).to_f64().value());
    // 別に求めた範囲（はさんだ幅）の外なら、使わない
    if near < low - 1e-12 || near > high + 1e-12 {
        return None;
    }
    let gap = crate::exact::commands::expand(&sub(limit, bar.clone()));
    if gap.is_zero() || ball::is_zero(&gap, &mut Vec::new()) == Some(true) {
        return Some((true, None, word("和は増え続け、極限の値がちょうど右辺になる（極限には届かない）")));
    }
    if values::real_sign(&gap)? < 0 {
        return Some((true, None, word("和は増え続け、極限の値でも右辺より小さい")));
    }
    // 極限の方が大きい: 残りの和が、差より小さくなる番号
    let room = ball::value(&gap, 64).ok()?.to_f64().0;
    let far = (0..40).map(|j| m << j).find(|j| tail.over(*j, &Rat::ZERO).is_some_and(|r| r.to_f64().value() < room * 0.999)).filter(|_| matches!(tail, Tail::Power { .. }));
    Some((false, far, word("和の極限の値が、右辺より大きい")))
}

/// 階乗と、数の k 乗だけの式か（分母は 0 にならない）
fn factorials(e: &Expr) -> bool {
    use crate::parser::BinOp;
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => factorials(a),
        Expr::Bin(BinOp::Div, a, b) => factorials(a) && nonzero(b),
        Expr::Bin(BinOp::Pow, a, _) => factorials(a),
        Expr::Bin(_, a, b) => factorials(a) && factorials(b),
        Expr::Call(crate::functions::Func::Gamma, _) => true,
        _ => false,
    }
}

fn nonzero(e: &Expr) -> bool {
    use crate::parser::BinOp;
    match e {
        Expr::Num(v) => *v != 0.0,
        // 数の列は、k が 0 から始まると 0 で割る。項を 1 つずつ計算するときに、値が無いと分かる
        Expr::Var(_) | Expr::Const(_) => true,
        Expr::Bin(BinOp::Mul, a, b) => nonzero(a) && nonzero(b),
        Expr::Bin(BinOp::Pow, a, _) => nonzero(a),
        Expr::Call(crate::functions::Func::Gamma, _) => true,
        // 有理式の分母は [`closed::defined_from`] で
        _ => false,
    }
}

/// $t$ の先の様子: (番号 N, 正か, はさみ方)。N 以上の番号で、項の符号とはさみ方が確かめられている
fn ending(t: &Term, k: &str, lo: i64, at: &dyn Fn(i64) -> Option<Rat>) -> Option<(i64, bool, Tail)> {
    let starts = [1i64, 2, 3, 5, 10, 20, 50, 100, 200].map(|s| s.max(lo));
    if let Some((mut p, mut q)) = poly::to_rational(t, k) {
        let g = poly::gcd(&p, &q);
        (p, q) = (p.divrem(&g).0, q.divrem(&g).0);
        if p.is_zero() || q.is_zero() {
            return None;
        }
        if num::sign(&q.lc()) < 0 {
            (p, q) = (p.scale(&-Rat::ONE), q.scale(&-Rat::ONE));
        }
        let plus = num::sign(&p.lc()) > 0;
        if !plus {
            p = p.scale(&-Rat::ONE);
        }
        let settled = |s: i64| positive(&shifted(&p, &whole(s))) && positive(&shifted(&q, &whole(s)));
        let gap = q.deg() - p.deg();
        if gap <= 1 {
            let from = starts.into_iter().find(|s| settled(*s))?;
            return Some((from, plus, Tail::Endless));
        }
        let g = u32::try_from(gap).ok().filter(|g| *g <= 12)?;
        let lead = p.lc() / q.lc();
        let next = |p: &Poly| if p.deg() >= 1 { p.0[p.deg() as usize - 1].clone() / p.lc() } else { Rat::ZERO };
        // t ~ a k^{−g}(1 + b/k) を (k − s)^{−g} に合わせる
        let s = (next(&p) - next(&q)) / whole(i64::from(g));
        for from in starts {
            if !settled(from) {
                continue;
            }
            for (extra, more) in [(Rat::ZERO, Rat::ZERO), (Rat::ONE / whole(20), Rat::ZERO), (Rat::ONE / whole(2), Rat::ZERO), (Rat::ONE, Rat::ONE / whole(10))] {
                let s = s.clone() + extra;
                let a = lead.clone() * (Rat::ONE + more);
                // F(k−1) − F(k) − t(k) > 0 を、k = from + 1 + j（j ≥ 0）の多項式で
                let half = Rat::ONE / whole(2);
                let u = Poly::new(vec![-half.clone() - &s, Rat::ONE]).pow(g - 1);
                let v = Poly::new(vec![half - &s, Rat::ONE]).pow(g - 1);
                let top = v.sub(&u).scale(&a).mul(&q).sub(&u.mul(&v).mul(&p).scale(&whole(i64::from(g) - 1)));
                let to = whole(from + 1);
                if positive(&shifted(&u, &to)) && positive(&shifted(&v, &to)) && positive(&shifted(&top, &to)) {
                    return Some((from, plus, Tail::Power { a, g, s }));
                }
            }
        }
        return None;
    }
    let (n, d) = step_ratio(t, k)?;
    let (n, d) = if num::sign(&d.lc()) < 0 { (n.scale(&-Rat::ONE), d.scale(&-Rat::ONE)) } else { (n, d) };
    let settled = |s: i64| positive(&shifted(&n, &whole(s))) && positive(&shifted(&d, &whole(s)));
    let sign = |s: i64| at(s).map(|v| num::sign(&v)).filter(|v| *v != 0);
    // 比が 1 以上のまま: 項は 0 に近づかない
    if n.deg() > d.deg() || (n.deg() == d.deg() && n.lc() >= d.lc()) {
        let from = starts.into_iter().find(|s| settled(*s) && n.sub(&d).is_zero() | positive(&shifted(&n.sub(&d), &whole(*s))))?;
        return Some((from, sign(from)? > 0, Tail::Endless));
    }
    for from in starts {
        for rho in [(1i64, 10i64), (1, 4), (1, 2), (2, 3), (3, 4), (9, 10)] {
            let rho = whole(rho.0) / whole(rho.1);
            let left = d.scale(&rho).sub(&n);
            let good = left.is_zero() || shifted(&left, &whole(from)).0.iter().all(|c| num::sign(c) >= 0);
            if settled(from) && good {
                return Some((from, sign(from)? > 0, Tail::Ratio(rho)));
            }
        }
    }
    None
}
