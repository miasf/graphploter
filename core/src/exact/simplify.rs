//! 簡約の探索（計画 `docs/plan-exact-core.md` の EX9）。
//!
//! 答えの式に、値の変わらない変形をいくつも試し、答えの形の物差し（[`score`]。小さいほどよい）で一番よいものを選ぶ（Wolfram の `Simplify` と同じ考え）。
//! - 変形（[`TRANSFORMS`]）: 正規化のやり直し・展開・因数分解（EX6）・通分・約分・部分分数・根号（EX7）・2 倍角を減らす向き・対数をまとめる／分ける（EX8 の性質つき）・性質の書き換え（EX8）
//! - 探索: 幅の狭い最良優先（候補を [`BEAM`] 個まで持ち、各候補に全部の変形を 1 回ずつ当て、物差しで上位を残す。[`ROUNDS`] 回まで）。予算を使い、超えたらそこまでで一番よいもの
//! - 物差しが同じなら元の式を残す（形を変えるのは、はっきりよくなるときだけ）
//! - 選んだ式は、元の式と値が同じことを確かめてから返す（数は高い精度の値で、文字の式は性質に合う有理数の点で）。確かめられなければ元の式
//! - 約分で分母の因数が消えたら、条件（$x \ne 1$）を添える。条件は分母の因数を比べて作る（どの変形が消したかによらない。正規化の積も $x \cdot x^{-1}$ を消すため）
//!
//! 数だけの式（文字を含まない）は 2.6 の形が正規化で決まっているので、展開・因数分解・通分・部分分数は当てない（対数・2 倍角・根号だけ）

use super::assume::{self, Assumptions, Condition, Sign};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{self, add, call, mul, pow, split_coeff, Term};
use super::{ball, Budget};
use crate::functions::Func;
use dashu::base::Abs;
use std::collections::HashSet;

/// 答えの形の希望（問題の種類で決める。2.6）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Prefer {
    /// 短い方（展開した形と因数分解した形の短い方）
    #[default]
    Any,
    Expanded,
    Factored,
    PartialFractions,
}

/// 探索で持つ候補の数
pub const BEAM: usize = 8;
/// 探索の回数
pub const ROUNDS: usize = 4;

/// 変形の名前（[`transform`] に渡す）
pub const TRANSFORMS: [&str; 12] = ["normalize", "expand", "factor", "together", "cancel", "cancel_factored", "apart", "radicals", "double_angle", "log_combine", "log_expand", "refine"];

/// 簡約の結果
#[derive(Clone, Debug)]
pub struct Simplified {
    pub term: Term,
    /// 約分で消えた分母の因数の条件（$x \ne 1$）
    pub conditions: Vec<Condition>,
    /// 形を変えたか
    pub changed: bool,
    /// 使った仕事の量（変形の手間と、正規化の手間）
    pub work: u64,
}

/// 答えを簡約する（形だけ。条件は [`simplify_full`]）
pub fn simplify(t: &Term, a: &Assumptions, prefer: Prefer, budget: &Budget) -> Term {
    simplify_full(t, a, prefer, budget).term
}

/// 式の行で簡約を試す値があるか: 文字の分母か関数の呼び出しを含む（多項式だけの行は、展開・因数分解の形を選び直さない）
pub fn worth_trying(t: &Term) -> bool {
    fn has_fn(t: &Term) -> bool {
        match t {
            Term::Fn(..) => true,
            Term::Add(v) | Term::Mul(v) => v.iter().any(has_fn),
            Term::Pow(b, e) => has_fn(b) || has_fn(e),
            _ => false,
        }
    }
    has_sym_den(t) || has_fn(t)
}

/// 1 つの候補
struct Cand {
    term: Term,
    score: u32,
}

/// 答えを簡約し、条件と手間も返す
pub fn simplify_full(t: &Term, a: &Assumptions, prefer: Prefer, budget: &Budget) -> Simplified {
    let unchanged = |work| Simplified { term: t.clone(), conditions: Vec::new(), changed: false, work };
    if matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) || t.size() > 4000 {
        return unchanged(0);
    }
    let limit = budget.remaining();
    FACTORS.with(|m| m.borrow_mut().clear());
    let (best, used) = super::with_work_limit(limit, || search(t, a, prefer, budget));
    let _ = budget.charge(used);
    let Some(best) = best else { return unchanged(used) };
    if best == *t || !same_value(t, &best, a) {
        return unchanged(used);
    }
    let conditions = lost_denominators(t, &best, a);
    Simplified { term: best, conditions, changed: true, work: used }
}

/// 幅の狭い最良優先。よりよい式が見つかれば Some
fn search(t: &Term, a: &Assumptions, prefer: Prefer, budget: &Budget) -> Option<Term> {
    let start = score(t, prefer);
    let mut seen: HashSet<Term> = HashSet::new();
    seen.insert(t.clone());
    let mut beam = vec![Cand { term: t.clone(), score: start }];
    let mut best: Option<Cand> = None;
    'rounds: for _ in 0..ROUNDS {
        let mut fresh = Vec::new();
        for c in &beam {
            for name in TRANSFORMS {
                if budget.charge(c.term.size() as u64 + 1).is_err() || super::exhausted() {
                    break 'rounds;
                }
                let Some(n) = transform_with(name, &c.term, a, budget) else { continue };
                if n.size() > 4 * t.size() + 40 || !seen.insert(n.clone()) {
                    continue;
                }
                let s = score(&n, prefer);
                if s < best.as_ref().map_or(start, |b| b.score) {
                    best = Some(Cand { term: n.clone(), score: s });
                }
                fresh.push(Cand { term: n, score: s });
            }
        }
        if fresh.is_empty() {
            break;
        }
        beam.extend(fresh);
        // 物差しの順（同じなら先に作った方）
        beam.sort_by_key(|c| c.score);
        beam.truncate(BEAM);
    }
    best.map(|b| b.term)
}

// ---------------------------------------------------------------- 物差し

#[derive(Default)]
struct Stats {
    nodes: u32,
    /// 分母の根号
    radical_den: u32,
    /// 入れ子の根号
    nested: u32,
    /// 和の中に並んだ、文字を含む分母（分数の和）
    negative_exp: u32,
    /// 2.6 に合わない形（分数の和・繁分数・同じ係数でまとめられる対数）
    bad: u32,
    /// 希望の形に合わない所
    unwanted: u32,
}

/// 物差し（小さいほどよい）: 節の数 ＋ 分母の根号 ×5 ＋ 入れ子の根号 ×3 ＋ 負の指数 ×2 ＋ 2.6 に合わない形 ×2（＋ 希望に合わない所 ×5）。
/// 負の指数は、和の項に並んだ文字の分母（$\frac1x + \frac1{x+1}$ の 2 つ）を数える（1 本の分数線の分母は数えない）
pub fn score(t: &Term, prefer: Prefer) -> u32 {
    let mut s = Stats::default();
    walk(t, prefer, &mut s);
    s.nodes + 5 * s.radical_den + 3 * s.nested + 2 * s.negative_exp + 2 * s.bad + 5 * s.unwanted
}

fn frac_exp(e: &Term) -> bool {
    e.as_rat().is_some_and(|q| num::as_int(q).is_none())
}

fn neg_exp(e: &Term) -> bool {
    e.as_rat().is_some_and(|q| num::sign(q) < 0)
}

/// 根号（整数でない有理数乗）を含むか
fn has_radical(t: &Term) -> bool {
    match t {
        Term::Pow(b, e) => frac_exp(e) || has_radical(b),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_radical),
        _ => false,
    }
}

/// 文字を含む分母（負の整数乗）を含むか
fn has_sym_den(t: &Term) -> bool {
    match t {
        Term::Pow(b, e) => (neg_exp(e) && !b.is_number()) || has_sym_den(b),
        Term::Add(v) | Term::Mul(v) => v.iter().any(has_sym_den),
        _ => false,
    }
}

/// 項（積）が文字の分母を持つか
fn term_has_den(t: &Term) -> bool {
    let fs: &[Term] = match t {
        Term::Mul(v) => v,
        other => std::slice::from_ref(other),
    };
    fs.iter().any(|f| matches!(f, Term::Pow(b, e) if neg_exp(e) && !b.is_number()))
}

/// 1 変数の多項式として 2 次以上の項を持つ和（展開した多項式）
fn expanded_poly(v: &[Term]) -> bool {
    v.iter().any(|x| {
        let fs: &[Term] = match x {
            Term::Mul(f) => f,
            other => std::slice::from_ref(other),
        };
        fs.iter().any(|f| matches!(f, Term::Pow(b, e) if matches!(&**b, Term::Sym(_)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k >= Int::from(2))))
    })
}

fn walk(t: &Term, prefer: Prefer, s: &mut Stats) {
    s.nodes += 1;
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => {}
        Term::Pow(b, e) => {
            if neg_exp(e) && (frac_exp(e) || has_radical(b)) {
                s.radical_den += 1;
            }
            if frac_exp(e) && has_radical(b) {
                s.nested += 1;
            }
            if neg_exp(e) && !b.is_number() && has_sym_den(b) {
                s.bad += 1;
            }
            let pos_int = e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ONE);
            if prefer == Prefer::Expanded && pos_int && matches!(&**b, Term::Add(_)) && !b.is_number() {
                s.unwanted += 1;
            }
            walk(b, prefer, s);
            walk(e, prefer, s);
        }
        Term::Add(v) => {
            let dens = v.iter().filter(|x| term_has_den(x)).count() as u32;
            if dens >= 2 {
                s.negative_exp += dens;
                s.bad += dens;
            }
            // 同じ大きさの係数の対数が 2 つ以上（ln 2 + ln 3、½ln|x − 1| − ½ln|x + 1|）
            let mut logs: Vec<Rat> = Vec::new();
            for x in v {
                let (c, r) = split_coeff(x);
                if matches!(r, Term::Fn(Func::Ln, _)) {
                    let c = c.abs();
                    if logs.contains(&c) {
                        s.bad += 1;
                    } else {
                        logs.push(c);
                    }
                }
            }
            if !t.is_number() {
                if prefer == Prefer::Factored && expanded_poly(v) {
                    s.unwanted += 1;
                }
                if prefer == Prefer::PartialFractions && v.iter().any(|x| matches!(x, Term::Pow(..) | Term::Mul(_)) && den_factors(x) >= 2) {
                    s.unwanted += 1;
                }
            }
            v.iter().for_each(|x| walk(x, prefer, s));
        }
        Term::Mul(v) => {
            if !t.is_number() {
                if prefer == Prefer::Expanded && v.iter().any(|f| matches!(f, Term::Add(_)) && !f.is_number()) {
                    s.unwanted += 1;
                }
                if prefer == Prefer::PartialFractions && den_factors(t) >= 2 {
                    s.unwanted += 1;
                }
            }
            v.iter().for_each(|x| walk(x, prefer, s));
        }
        Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().for_each(|x| walk(x, prefer, s)),
    }
}

/// 項の文字の分母の因数の数
fn den_factors(t: &Term) -> usize {
    let fs: &[Term] = match t {
        Term::Mul(v) => v,
        other => std::slice::from_ref(other),
    };
    fs.iter().filter(|f| matches!(f, Term::Pow(b, e) if neg_exp(e) && !b.is_number())).count()
}

// ---------------------------------------------------------------- 変形

/// 変形 `name` を式 `t` に当てる（形が変わらなければ None）。どの変形も値を変えない（分母の因数が消えるときは、呼び出し側が条件を添える）
pub fn transform(name: &str, t: &Term, a: &Assumptions) -> Option<Term> {
    transform_with(name, t, a, &Budget::new(1_000_000))
}

/// [`transform`] の、因数分解・部分分数の手間を `budget` で数える版
pub fn transform_with(name: &str, t: &Term, a: &Assumptions, budget: &Budget) -> Option<Term> {
    let out = match name {
        "normalize" => renormalize(t),
        "expand" => {
            if t.is_number() {
                return None;
            }
            super::commands::expand(t)
        }
        "factor" => everywhere(t, &|x| factor_node(x, budget)),
        "together" => everywhere(t, &|x| together_node(x)),
        "cancel" => everywhere(t, &|x| cancel_node(x, false, budget)),
        "cancel_factored" => everywhere(t, &|x| cancel_node(x, true, budget)),
        "apart" => everywhere(t, &|x| apart_node(x, budget)),
        "radicals" => everywhere(t, &|x| radical_node(x)),
        "double_angle" => everywhere(t, &|x| double_angle_node(x)),
        "log_combine" => everywhere(t, &|x| log_combine_node(x, a)),
        "log_expand" => assume::expand_log(t, a),
        "refine" => assume::refine(t, a),
        _ => return None,
    };
    (out != *t).then_some(out)
}

/// 下から作り直す（正規化の関数をもう一度通す）
fn renormalize(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(renormalize).collect()),
        Term::Mul(v) => mul(v.iter().map(renormalize).collect()),
        Term::Pow(b, e) => pow(renormalize(b), renormalize(e)),
        Term::Fn(f, v) => call(*f, v.iter().map(renormalize).collect()),
        other => other.clone(),
    }
}

/// 節ごとの変形 `f` を、下から全部の節に 1 回ずつ当てる（子が変わった節だけ作り直す）
fn everywhere(t: &Term, f: &dyn Fn(&Term) -> Option<Term>) -> Term {
    fn go(t: &Term, f: &dyn Fn(&Term) -> Option<Term>) -> Option<Term> {
        let kids = |v: &[Term]| -> Option<Vec<Term>> {
            let new: Vec<Option<Term>> = v.iter().map(|x| go(x, f)).collect();
            new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, o)| n.unwrap_or_else(|| o.clone())).collect())
        };
        let rebuilt = match t {
            Term::Add(v) => kids(v).map(add),
            Term::Mul(v) => kids(v).map(mul),
            Term::Pow(b, e) => match (go(b, f), go(e, f)) {
                (None, None) => None,
                (nb, ne) => Some(pow(nb.unwrap_or_else(|| (**b).clone()), ne.unwrap_or_else(|| (**e).clone()))),
            },
            Term::Fn(g, v) => kids(v).map(|v| call(*g, v)),
            _ => None,
        };
        match &rebuilt {
            Some(r) => f(r).or(rebuilt),
            None => f(t),
        }
    }
    go(t, f).unwrap_or_else(|| t.clone())
}

/// 式の文字（1 つだけなら Some）
fn single_var(t: &Term) -> Option<String> {
    let mut vs = Vec::new();
    super::solve::collect_syms(t, &mut vs);
    match vs.as_slice() {
        [x] => Some(x.clone()),
        _ => None,
    }
}

thread_local! {
    /// 探索の間の因数分解の覚え（同じ多項式を何度も分解しない。[`simplify_full`] の始めに空にする）
    static FACTORS: std::cell::RefCell<std::collections::HashMap<Poly, poly::Factored>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// 因数分解（覚えを使う）。手間を予算に数える（次数の 2 乗 × 10。分解しきれなければ覚えない）
fn factor_cached(p: &Poly, budget: &Budget) -> poly::Factored {
    if let Some(f) = FACTORS.with(|m| m.borrow().get(p).cloned()) {
        return f;
    }
    let d = p.deg().max(1) as u64;
    if budget.charge(10 * d * d).is_err() {
        return poly::Factored { unit: Rat::ONE, factors: vec![(p.clone(), 1)], complete: false };
    }
    let f = poly::factor(p, budget);
    if f.complete {
        FACTORS.with(|m| m.borrow_mut().insert(p.clone(), f.clone()));
    }
    f
}

/// 因数分解の結果を式に（unit × ∏ f^k。f は原始多項式）
fn factored_term(unit: &Rat, factors: &[(Poly, u32)], x: &str, sign: i64) -> Term {
    let mut fs = vec![Term::Num(unit.clone())];
    for (f, k) in factors {
        fs.push(pow(poly::from_poly(f, x), Term::int(sign * *k as i64)));
    }
    mul(fs)
}

/// 1 変数の多項式（2 次以上）を有理数の上で因数分解する
fn factor_node(t: &Term, budget: &Budget) -> Option<Term> {
    if t.is_number() || !matches!(t, Term::Add(_)) {
        return None;
    }
    let x = single_var(t)?;
    let p = poly::to_poly(t, &x)?;
    if p.deg() < 2 {
        return None;
    }
    let fac = factor_cached(&p, budget);
    if !fac.complete || (fac.factors.len() == 1 && fac.factors[0].1 == 1) {
        return None;
    }
    Some(factored_term(&fac.unit, &fac.factors, &x, 1))
}

/// 項を、係数を除いた因子と、文字の分母（底, 重なり）に分ける
fn split_den(t: &Term) -> Vec<(Term, Int)> {
    let fs: &[Term] = match t {
        Term::Mul(v) => v,
        other => std::slice::from_ref(other),
    };
    fs.iter()
        .filter_map(|f| match f {
            Term::Pow(b, e) if neg_exp(e) && !b.is_number() => e.as_rat().and_then(num::as_int).map(|k| ((**b).clone(), -k)),
            _ => None,
        })
        .collect()
}

/// 通分: 分母を持つ項が 2 つ以上ある和を、1 本の分数線にする（分母は底ごとの重なりの最大の積、分子は展開する）
fn together_node(t: &Term) -> Option<Term> {
    let Term::Add(v) = t else { return None };
    if t.is_number() || v.iter().filter(|x| term_has_den(x)).count() < 2 {
        return None;
    }
    let mut lcm: Vec<(Term, Int)> = Vec::new();
    for x in v {
        for (b, k) in split_den(x) {
            match lcm.iter_mut().find(|(c, _)| *c == b) {
                Some(e) => {
                    if k > e.1 {
                        e.1 = k;
                    }
                }
                None => lcm.push((b, k)),
            }
        }
    }
    let common: Vec<Term> = lcm.iter().map(|(b, k)| pow(b.clone(), Term::Num(Rat::from(k.clone())))).collect();
    let numer = add(v.iter().map(|x| super::commands::expand(&mul(std::iter::once(x.clone()).chain(common.iter().cloned()).collect()))).collect());
    let numer = super::commands::expand(&numer);
    let mut fs = vec![numer];
    fs.extend(lcm.into_iter().map(|(b, k)| pow(b, Term::Num(-Rat::from(k)))));
    Some(mul(fs))
}

/// 1 変数の有理関数（分母が 1 次以上）を (分子, 分母) にし、GCD で約分する
fn reduced_rational(t: &Term) -> Option<(String, Poly, Poly)> {
    if t.is_number() || !matches!(t, Term::Mul(_) | Term::Add(_) | Term::Pow(..)) || !has_sym_den(t) {
        return None;
    }
    let x = single_var(t)?;
    let (n, d) = poly::to_rational(t, &x)?;
    if d.deg() < 1 || n.deg() > 60 || d.deg() > 60 {
        return None;
    }
    let g = poly::gcd(&n, &d);
    Some((x, n.divrem(&g).0, d.divrem(&g).0))
}

/// 約分: 分子と分母の共通の因数を消す。分子は展開した形（`factored` なら因数分解した形）、分母は因数分解した形
fn cancel_node(t: &Term, factored: bool, budget: &Budget) -> Option<Term> {
    let (x, n, d) = reduced_rational(t)?;
    if d.deg() < 1 {
        return Some(poly::from_poly(&n.scale(&(Rat::ONE / d.lc())), &x));
    }
    let fd = factor_cached(&d, budget);
    if !fd.complete {
        return None;
    }
    let mut fs = Vec::new();
    if factored {
        let fnum = factor_cached(&n, budget);
        if !fnum.complete {
            return None;
        }
        fs.push(factored_term(&(fnum.unit.clone() / fd.unit.clone()), &fnum.factors, &x, 1));
    } else {
        let (c, np) = n.primitive();
        fs.push(Term::Num(c / fd.unit.clone()));
        fs.push(poly::from_poly(&np, &x));
    }
    for (f, k) in &fd.factors {
        fs.push(pow(poly::from_poly(f, &x), Term::int(-(*k as i64))));
    }
    Some(mul(fs))
}

/// 部分分数（有理数の上）
fn apart_node(t: &Term, budget: &Budget) -> Option<Term> {
    let (x, n, d) = reduced_rational(t)?;
    if d.deg() < 1 {
        return None;
    }
    let (q, parts) = poly::apart(&n, &d, budget)?;
    let mut out = vec![poly::from_poly(&q, &x)];
    for (num_p, f, j) in parts {
        out.push(mul(vec![poly::from_poly(&num_p, &x), pow(poly::from_poly(&f, &x), Term::int(-(j as i64)))]));
    }
    Some(add(out))
}

/// 根号（EX7）: 数の和の逆数の有理化、入れ子の根号を外す
fn radical_node(t: &Term) -> Option<Term> {
    let Term::Pow(b, e) = t else { return None };
    if !b.is_number() || !matches!(&**b, Term::Add(_)) {
        return None;
    }
    let q = e.as_rat()?;
    if *q == Rat::from_parts(Int::ONE, num::Nat::from(2u8)) {
        return super::algebraic::denest_sqrt(b);
    }
    let k = num::as_int(q).filter(|k| *k < Int::ZERO)?;
    let inv = super::algebraic::inverse(b)?;
    Some(pow(inv, Term::Num(Rat::from(-k))))
}

/// 2 倍角を減らす向きだけ: $\sin u\cos u = \frac12\sin 2u$、$c\cos^2u - c\sin^2u = c\cos 2u$
fn double_angle_node(t: &Term) -> Option<Term> {
    match t {
        Term::Mul(v) => {
            let si = v.iter().position(|f| matches!(f, Term::Fn(Func::Sin, a) if a.len() == 1))?;
            let Term::Fn(_, a) = &v[si] else { return None };
            let u = a[0].clone();
            let ci = v.iter().position(|f| *f == Term::Fn(Func::Cos, vec![u.clone()]))?;
            let mut rest: Vec<Term> = v.iter().enumerate().filter(|(i, _)| *i != si && *i != ci).map(|(_, f)| f.clone()).collect();
            rest.push(Term::rat(1, 2));
            rest.push(call(Func::Sin, vec![mul(vec![Term::int(2), u])]));
            Some(mul(rest))
        }
        Term::Add(v) => {
            let sq = |f: Func, x: &Term| -> Option<Term> {
                match x {
                    Term::Pow(b, e) if e.as_rat().is_some_and(|q| *q == Rat::from(Int::from(2))) => match &**b {
                        Term::Fn(g, a) if *g == f && a.len() == 1 => Some(a[0].clone()),
                        _ => None,
                    },
                    _ => None,
                }
            };
            for (i, x) in v.iter().enumerate() {
                let (c, r) = split_coeff(x);
                let Some(u) = sq(Func::Cos, &r) else { continue };
                let target = mul(vec![Term::Num(-c.clone()), pow(Term::Fn(Func::Sin, vec![u.clone()]), Term::int(2))]);
                if let Some(j) = v.iter().position(|y| *y == target) {
                    let mut out: Vec<Term> = v.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, y)| y.clone()).collect();
                    out.push(mul(vec![Term::Num(c), call(Func::Cos, vec![mul(vec![Term::int(2), u])])]));
                    return Some(add(out));
                }
            }
            None
        }
        _ => None,
    }
}

/// 正の数・正と分かる式か
fn positive(t: &Term, a: &Assumptions) -> bool {
    if t.is_number() {
        return term::is_positive_number(t) || super::values::real_sign(t) == Some(1);
    }
    assume::sign(t, a) == Sign::Pos
}

/// $\ln w$ を作る。正規化が素数の対数の和に分ける数（$\ln 6$）は分けない形のまま持つ
fn ln_of(w: Term) -> Term {
    let r = call(Func::Ln, vec![w.clone()]);
    if matches!(r, Term::Add(_)) && w.is_number() {
        Term::Fn(Func::Ln, vec![w])
    } else {
        r
    }
}

/// 対数をまとめる: 係数の大きさが同じ対数の項を 1 つに（$\ln 2 + \ln 3 = \ln 6$、$\frac12\ln|a| - \frac12\ln|b| = \frac12\ln\left|\frac ab\right|$）。
/// 真数が全部正と分かるか、全部絶対値のときだけ（$\ln|a| + \ln|b| = \ln|ab|$ はいつも成り立つ）
fn log_combine_node(t: &Term, a: &Assumptions) -> Option<Term> {
    let Term::Add(v) = t else { return None };
    let logs: Vec<(usize, Rat, Term)> = v
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let (c, r) = split_coeff(x);
            match r {
                Term::Fn(Func::Ln, args) if args.len() == 1 => Some((i, c, args[0].clone())),
                _ => None,
            }
        })
        .collect();
    for (_, c0, _) in &logs {
        let size = c0.clone().abs();
        let group: Vec<&(usize, Rat, Term)> = logs.iter().filter(|(_, c, _)| c.clone().abs() == size).collect();
        if group.len() < 2 {
            continue;
        }
        let all_abs = group.iter().all(|(_, _, w)| matches!(w, Term::Fn(Func::Abs, x) if x.len() == 1));
        if !all_abs && !group.iter().all(|(_, _, w)| positive(w, a)) {
            continue;
        }
        let all_neg = group.iter().all(|(_, c, _)| num::sign(c) < 0);
        let inner = |w: &Term| -> Term {
            match w {
                Term::Fn(Func::Abs, x) if all_abs => x[0].clone(),
                other => other.clone(),
            }
        };
        let parts: Vec<Term> = group.iter().map(|(_, c, w)| if all_neg || num::sign(c) > 0 { inner(w) } else { pow(inner(w), Term::int(-1)) }).collect();
        let prod = mul(parts);
        let w = if all_abs { call(Func::Abs, vec![prod]) } else { prod };
        let coef = if all_neg { -size } else { size };
        let used: Vec<usize> = group.iter().map(|(i, _, _)| *i).collect();
        let mut out: Vec<Term> = v.iter().enumerate().filter(|(i, _)| !used.contains(i)).map(|(_, x)| x.clone()).collect();
        out.push(mul(vec![Term::Num(coef), ln_of(w)]));
        return Some(add(out));
    }
    None
}

// ---------------------------------------------------------------- 確かめ・条件

/// 2 つの式の値が同じか: 数は高い精度の値で、文字の式は性質に合う有理数の点（両方が計算できる点が 3 つ以上、食い違う点が無い）で
pub fn same_value(a0: &Term, b0: &Term, a: &Assumptions) -> bool {
    let diff = |x: &Term, y: &Term| add(vec![x.clone(), term::neg(y.clone())]);
    if a0.is_number() && b0.is_number() {
        return ball::is_zero(&diff(a0, b0), &mut Vec::new()) == Some(true);
    }
    let mut vars = Vec::new();
    super::solve::collect_syms(a0, &mut vars);
    super::solve::collect_syms(b0, &mut vars);
    let mut ok = 0;
    for point in assume::sample_points(&vars, a, 8) {
        let (mut x, mut y) = (a0.clone(), b0.clone());
        let mut defined = true;
        for (name, v) in &point {
            match (super::diff::subst_checked(&x, name, v), super::diff::subst_checked(&y, name, v)) {
                (Ok(p), Ok(q)) => {
                    x = p;
                    y = q;
                }
                _ => {
                    defined = false;
                    break;
                }
            }
        }
        if !defined || x.has_division_by_zero() || y.has_division_by_zero() {
            continue;
        }
        // 片方だけ値が出ない点は、定義域が違う（捨てる）
        let (vx, vy) = (ball::value(&x, 64), ball::value(&y, 64));
        match (vx.is_ok(), vy.is_ok()) {
            (true, true) => {}
            (false, false) => continue,
            _ => return false,
        }
        match ball::is_zero(&diff(&x, &y), &mut Vec::new()) {
            Some(true) => ok += 1,
            Some(false) => return false,
            None => continue,
        }
    }
    ok >= 3
}

/// 文字の分母の底（下の節も全部）
fn denominators(t: &Term, out: &mut Vec<Term>) {
    match t {
        Term::Pow(b, e) => {
            if neg_exp(e) && !b.is_number() && !out.contains(b) {
                out.push((**b).clone());
            }
            denominators(b, out);
            denominators(e, out);
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|x| denominators(x, out)),
        _ => {}
    }
}

/// 元の式の分母の因数のうち、簡約した式の分母から消えたものの条件（$x \ne 1$）。性質で成り立つと決まる条件は付けない
fn lost_denominators(orig: &Term, new: &Term, a: &Assumptions) -> Vec<Condition> {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    denominators(orig, &mut before);
    denominators(new, &mut after);
    let mut out: Vec<Condition> = Vec::new();
    let mut push = |c: Condition| {
        if c.decide(a) != Some(true) && !out.contains(&c) {
            out.push(c);
        }
    };
    let budget = Budget::new(200_000);
    for b in &before {
        if after.contains(b) {
            continue;
        }
        // 1 変数の多項式なら、既約な因数ごとに、新しい分母のどれかと共通の根を持つか見る
        let x = single_var(b);
        let p = x.as_ref().and_then(|x| poly::to_poly(b, x));
        let (Some(x), Some(p)) = (x, p) else {
            push(Condition::Ne(b.clone(), Term::zero()));
            continue;
        };
        let after_polys: Vec<Poly> = after.iter().filter_map(|c| poly::to_poly(c, &x)).collect();
        let fac = factor_cached(&p, &budget);
        for (f, _) in &fac.factors {
            if after_polys.iter().any(|g| poly::gcd(f, g).deg() >= 1) {
                continue;
            }
            if f.deg() == 1 {
                // f = c1 x + c0 → x ≠ −c0/c1
                let r = -f.0[0].clone() / f.0[1].clone();
                push(Condition::Ne(Term::Sym(x.clone()), Term::Num(r)));
            } else {
                push(Condition::Ne(poly::from_poly(f, &x), Term::zero()));
            }
        }
    }
    out
}

/// 条件を答えの LaTeX の後に添える（2.6: 「（$x \ne 1$ のとき）」）
pub fn with_conditions(latex: &str, conditions: &[Condition]) -> String {
    if conditions.is_empty() {
        return latex.to_string();
    }
    let cs: Vec<String> = conditions.iter().map(Condition::latex).collect();
    format!("{latex}\\quad\\text{{（}}{}\\text{{ のとき）}}", cs.join(",\\ "))
}
