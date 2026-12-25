//! 1 本の方程式の解の集合 $\{x\mid\sin x=0\}$・$\{x\mid e^x=2,\ x>0\}$ の説明（文書 33）: 厳密値の道の方程式の解（[`crate::exact::solve`]）の全部から言う。
//!
//! - 有限個なら「有限集合（1 個: ln 2）」、無ければ「空集合」
//! - 限りなく続く解は「限りなく続く集合（x = πn、n は整数）」。範囲が両側とも書いてあれば、その中の解を並べて有限集合に
//!
//! 解の全部は、式の形から求めて元の式に入れて確かめたもの。数値で見つけた点は使わない。
//! 方程式が 1 本で、ほかの条件が $x$ の範囲だけの集合だけを読む

use super::{is_exact, number_text, Num};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::solve::{self, Solutions};
use crate::exact::term::{add, mul, Term};
use crate::exact::{ball, spans, Budget};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 1 つの方程式の仕事の量の上限
const WORK: u64 = 400_000;
/// 範囲の中に並べる解の数の上限
const MANY: i64 = 200;

/// 範囲の端（値の式・含むか）
type End = Option<(Term, bool)>;

struct Read<'a> {
    chain: &'a Chain,
    lo: End,
    hi: End,
}

fn value(t: &Term) -> Option<f64> {
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im == 0.0 && re.is_finite()).then_some(re)
}

/// 端の大小（0 は同じ）。決まらなければ None
fn order(a: &Term, b: &Term) -> Option<i32> {
    let d = crate::exact::term::sub(a.clone(), b.clone());
    if d.is_zero() || ball::is_zero(&d, &mut Vec::new()) == Some(true) {
        return Some(0);
    }
    crate::exact::values::real_sign(&d)
}

impl Read<'_> {
    fn above(&mut self, t: Term, closed: bool) -> Option<()> {
        let tighter = match &self.lo {
            None => true,
            Some((old, was)) => match order(&t, old)? {
                0 => *was && !closed,
                s => s > 0,
            },
        };
        if tighter {
            self.lo = Some((t, closed));
        }
        Some(())
    }

    fn below(&mut self, t: Term, closed: bool) -> Option<()> {
        let tighter = match &self.hi {
            None => true,
            Some((old, was)) => match order(&t, old)? {
                0 => *was && !closed,
                s => s < 0,
            },
        };
        if tighter {
            self.hi = Some((t, closed));
        }
        Some(())
    }

    fn holds(&self, t: &Term) -> Option<bool> {
        let low = match &self.lo {
            None => true,
            Some((e, closed)) => order(t, e).map(|s| s > 0 || (s == 0 && *closed))?,
        };
        let high = match &self.hi {
            None => true,
            Some((e, closed)) => order(t, e).map(|s| s < 0 || (s == 0 && *closed))?,
        };
        Some(low && high)
    }
}

/// 解の集合の説明と、有限個ならその要素。読む形でない・全部は求められないなら None
pub(super) fn words(set: &SetE, params: &Params) -> Option<(String, Vec<Vec<Num>>)> {
    let mut set = set.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &set else { break };
        set = crate::expand::set_def(n)?;
    }
    let SetE::Builder { point: Expr::Var(x), cond } = &set else { return None };
    if params.contains_key(x) || crate::expand::is_defined(x) {
        return None;
    }
    let defs = crate::expand::current_defs();
    crate::exact::with_work_limit(WORK, || {
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let mut c = Converter::new(&defs, params);
        // x だけの範囲と、方程式 1 本に分ける
        let mut read: Option<Read> = None;
        let mut limits: Vec<(Expr, Rel, bool)> = Vec::new();
        let is_x = |e: &Expr| matches!(e, Expr::Var(v) if v == x);
        for p in &parts {
            match p {
                Formula::True => {}
                Formula::In(e, SetE::Numbers('ℝ')) if is_x(e) => {}
                Formula::In(e, SetE::Interval { lo, hi, lo_open, hi_open }) if is_x(e) => {
                    limits.push((lo.clone(), if *lo_open { Rel::Gt } else { Rel::Ge }, true));
                    limits.push((hi.clone(), if *hi_open { Rel::Lt } else { Rel::Le }, true));
                }
                Formula::Chain(ch) if ch.rels == [Rel::Eq] => {
                    if read.is_some() {
                        return None;
                    }
                    read = Some(Read { chain: ch, lo: None, hi: None });
                }
                Formula::Chain(ch) => {
                    for (k, r) in ch.rels.iter().enumerate() {
                        let (a, b) = (&ch.exprs[k], &ch.exprs[k + 1]);
                        if is_x(a) && !b.uses_var(x) {
                            limits.push((b.clone(), *r, true));
                        } else if is_x(b) && !a.uses_var(x) {
                            limits.push((a.clone(), *r, false));
                        } else {
                            return None;
                        }
                    }
                }
                _ => return None,
            }
        }
        let mut read = read?;
        for (e, r, left) in limits {
            // x r e（left でなければ e r x）
            let up = matches!(r, Rel::Lt | Rel::Le) == left;
            if matches!(r, Rel::Eq) {
                return None;
            }
            match e.infinity_sign() {
                Some(s) if (s > 0) == up => continue,
                Some(_) => return None,
                None => {}
            }
            let t = c.term(&e).ok().filter(Term::is_number)?;
            let closed = matches!(r, Rel::Le | Rel::Ge);
            if up { read.below(t, closed)? } else { read.above(t, closed)? }
        }
        // 解の全部
        let own = |e: &Expr, c: &mut Converter| c.term_with(vec![(x.clone(), Term::Sym(x.clone()))], e);
        let [l, r] = read.chain.exprs.as_slice() else { return None };
        let (lt, rt) = (own(l, &mut c).ok()?, own(r, &mut c).ok()?);
        let mut free = Vec::new();
        [&lt, &rt].iter().for_each(|t| solve::collect_syms(t, &mut free));
        if free.iter().any(|v| v != x) || !free.iter().any(|v| v == x) {
            return None;
        }
        let mut domain = Vec::new();
        for e in [l, r] {
            // 定義域の条件を読めない式（tan x など）は、解の 1 つずつの値で確かめる（[`agrees`]）
            let _ = spans::needs_of_expr(e, x, &mut |e| own(e, &mut c), &mut domain);
        }
        let s = solve::solve_on(&lt, &rt, x, &domain, &Budget::new(WORK)).ok()?;
        if crate::exact::exhausted() || s.all || !s.spans.is_empty() || !agrees(&s, &read, x, params) {
            return None;
        }
        told(x, &s, &read)
    })
    .0
}

/// 書いた式を今の道で計算した値が、どの解でも合うか（値の無い解があれば、使わない）
fn agrees(s: &Solutions, read: &Read, x: &str, params: &Params) -> bool {
    let [l, r] = read.chain.exprs.as_slice() else { return false };
    let gap = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let Ok(prog) = crate::expand::expand(&gap, params).and_then(|e| crate::eval::Program::compile_with(&e, &[x], params)) else { return false };
    let near = s.families.iter().flat_map(|(b, p, r)| (-2..=2i64).filter(|n| r.contains(*n)).map(move |n| add(vec![b.clone(), mul(vec![p.clone(), Term::int(n)])])));
    s.points.iter().cloned().chain(near).all(|t| {
        let Some(v) = value(&t) else { return false };
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[&[v]], &mut out);
        out[0].re.is_finite() && out[0].norm() <= 1e-6 * (1.0 + v.abs())
    })
}

fn told(x: &str, s: &Solutions, read: &Read) -> Option<(String, Vec<Vec<Num>>)> {
    let mut found: Vec<Term> = Vec::new();
    for p in &s.points {
        if read.holds(p)? {
            found.push(p.clone());
        }
    }
    let mut endless = Vec::new();
    for (b, p, r) in &s.families {
        let (bv, pv) = (value(b)?, value(p)?);
        // 範囲に入る番号の端（1 つ広めに取って、1 つずつ確かめる）
        let lo = read.lo.as_ref().map(|e| value(&e.0)).map_or(Some(None), |v| v.map(|v| Some(((v - bv) / pv).floor() as i64 - 1)))?;
        let hi = read.hi.as_ref().map(|e| value(&e.0)).map_or(Some(None), |v| v.map(|v| Some(((v - bv) / pv).ceil() as i64 + 1)))?;
        let lo = match (lo, r.lo) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) };
        let hi = match (hi, r.hi) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
        match (lo, hi) {
            (Some(lo), Some(hi)) => {
                if hi - lo > MANY {
                    return None;
                }
                for n in (lo..=hi).filter(|n| r.contains(*n)) {
                    let t = add(vec![b.clone(), mul(vec![p.clone(), Term::int(n)])]);
                    if read.holds(&t)? {
                        found.push(t);
                    }
                }
            }
            // 片側だけ・範囲の無い族
            _ if read.lo.is_none() && read.hi.is_none() && r.lo.is_none() && r.hi.is_none() => endless.push((b.clone(), p.clone(), r.except.clone())),
            _ => return None,
        }
    }
    if !endless.is_empty() {
        if !found.is_empty() {
            return None;
        }
        let name = crate::expand::screen_name(x);
        let n = Term::Sym("n".into());
        let mut except: Vec<i64> = endless.iter().flat_map(|e| e.2.clone()).collect();
        except.dedup();
        if !except.is_empty() && endless.len() > 1 {
            return None;
        }
        let whole = if except.is_empty() { "整数".to_string() } else { format!(" {} 以外の整数", except.iter().map(i64::to_string).collect::<Vec<_>>().join("・")) };
        let one = |(b, p, _): &(Term, Term, Vec<i64>)| {
            let step = crate::exact::plain::text(&mul(vec![p.clone(), n.clone()]))?;
            Some(if b.is_zero() { step } else { format!("{} + {step}", crate::exact::plain::text(b)?) })
        };
        let list = endless.iter().map(one).collect::<Option<Vec<_>>>()?;
        return Some((format!("限りなく続く集合（{name} = {}、n は{whole}）", list.join("、")), Vec::new()));
    }
    let mut items: Vec<Num> = Vec::new();
    for t in found {
        let e = crate::judge::closed::expr(&t)?;
        let v = value(&t)?;
        if !items.iter().any(|n: &Num| (n.v - v).abs() <= 1e-12 * (1.0 + v.abs())) {
            let q = crate::linalg::rational_value(&e, &Params::new());
            items.push(Num::new(e, v, q));
        }
    }
    items.sort_by(|a, b| a.v.total_cmp(&b.v));
    // 正確に書けない解は、今までの説明に任せる
    if items.iter().any(|n| !is_exact(n) || number_text(n).starts_with('≈')) {
        return None;
    }
    let items: Vec<Vec<Num>> = items.into_iter().map(|n| vec![n]).collect();
    Some((super::text_of(&items), items))
}
