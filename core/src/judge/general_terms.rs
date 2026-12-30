//! 線形の漸化式で決まる数列の不等式 $\forall n\in\mathbb N\ F_n\ge n-1$・$F_n^2\le4^n$ を、一般項のいちばん大きい項で決める。
//!
//! 両辺の差 $d(n)$ が定数係数の線形の漸化式を満たし、階数の上限が $B$ なら（[`System::order`]）、続いた $2B$ 個の項から最短の漸化式が
//! ただ 1 つに決まる（バーレカンプ・マッシーの方法を分数で）。その特性方程式の根で $d(n)=\sum c_{ij}n^jr_i^n$ と書き、
//!
//! 1. 絶対値のいちばん大きい根 $\rho$ がただ 1 つの正の数で、その最高次の係数 $c$ が正なら、$d(n)$ は十分先で正
//! 2. ほかの項の大きさの和が $c\,n^J\rho^n$ を下回り、その先でも割合が減る一方になる番号 $N$ を、誤差の範囲つきの計算で求める
//! 3. $N$ より前の番号は、1 つずつ分数で調べる
//!
//! 同じ値をくり返す数列（$G_{n+2}=G_{n+1}-G_n$）は、1 回りを調べる。それ以外で根の大きさが並ぶときは決めない

use super::induction::opened;
use super::recurring::{first, System};
use crate::eval::Params;
use crate::exact::ball::{self, Ball};
use crate::exact::num::{self, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;
use crate::parser::{Expr, Formula, Rel};

/// 答えの注
pub(super) const WHY: &str = "両辺の差の一般項で、いちばん大きい項がほかの項の和を上回る番号（くり返す数列なら 1 回り）を求め、それより前の番号は 1 つずつ確かめた";
/// 階数・調べる番号の数の目安（時間の守り。超えれば決めない）
const ORDER: usize = 12;
const MOST: i64 = 3_000;
/// くり返しを探す長さの目安
const PERIOD: i64 = 60;
/// 計算の桁（ビット）
const BITS: usize = 256;

/// $\forall n\ L(n)\ge R(n)$ の真偽と、偽なら合わない番号
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Option<(String, i64)>)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let mut from = first(range.as_deref())?;
    if params.contains_key(var) {
        return None;
    }
    // n ≥ 3 ⇒ …
    let body = match &**body {
        Formula::Implies(p, q) => {
            from = from.max(start(p, var)?);
            &**q
        }
        f => f,
    };
    let Formula::Chain(c) = body else { return None };
    if c.exprs.len() < 2 || c.rels.contains(&Rel::Eq) {
        return None;
    }
    let sides: Vec<Expr> = c.exprs.iter().map(opened).collect();
    let mut all = true;
    for (w, rel) in sides.windows(2).zip(&c.rels) {
        // 差が正（0 以上）かに直す
        let (big, small, strict) = match rel {
            Rel::Lt => (&w[1], &w[0], true),
            Rel::Le => (&w[1], &w[0], false),
            Rel::Gt => (&w[0], &w[1], true),
            Rel::Ge => (&w[0], &w[1], false),
            Rel::Eq => return None,
        };
        match above(big, small, strict, var, from, params) {
            Some(Some(k)) => return Some((false, Some((var.clone(), k)))),
            Some(None) => {}
            None => all = false,
        }
    }
    all.then_some((true, None))
}

/// 条件 $n\ge a$・$n>a$ の、初めの番号
fn start(p: &Formula, var: &str) -> Option<i64> {
    let Formula::Chain(c) = p else { return None };
    let is = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let (a, strict) = match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([n, a], [r @ (Rel::Ge | Rel::Gt)]) if is(n) => (a, *r == Rel::Gt),
        ([a, n], [r @ (Rel::Le | Rel::Lt)]) if is(n) => (a, *r == Rel::Lt),
        _ => return None,
    };
    let Expr::Num(v) = a else { return None };
    (v.fract() == 0.0 && v.abs() < 1e6).then_some(*v as i64 + i64::from(strict))
}

/// `big` − `small` がどの番号でも正（`strict` でなければ 0 以上）なら `Some(None)`、合わない番号があれば `Some(Some(k))`
fn above(big: &Expr, small: &Expr, strict: bool, n: &str, from: i64, params: &Params) -> Option<Option<i64>> {
    let s = System::new(&[big, small], params)?;
    let d = |k: i64| Some(s.value(big, n, k)? - s.value(small, n, k)?);
    let fails = |v: &Rat| num::sign(v) < i32::from(strict);
    // はじめの番号は、いつも 1 つずつ
    for k in from..from + 40 {
        if fails(&d(k)?) {
            return Some(Some(k));
        }
    }
    let (states, back) = s.states()?;
    let order = s.order(big, n, states)? + s.order(small, n, states)?;
    if order > 60 {
        return None;
    }
    // 別に決めた項を過ぎて、漸化式だけで進む番号から
    let begin = from.max(s.pinned() + 1) + back + 12;
    let terms = (0..2 * order as i64 + 2).map(|i| d(begin + i)).collect::<Option<Vec<_>>>()?;
    let rule = shortest(&terms);
    if rule.len() > ORDER {
        return None;
    }
    if rule.is_empty() {
        // 差はずっと 0
        return (!strict).then_some(None);
    }
    // 続いた項（階数の個数）が同じ値に戻れば、その先はくり返し
    if let Some(p) = (1..=PERIOD).find(|p| (0..rule.len() as i64).all(|i| d(begin + i).is_some_and(|a| d(begin + i + p) == Some(a)))) {
        for k in from + 40..begin + p {
            if fails(&d(k)?) {
                return Some(Some(k));
            }
        }
        return Some(None);
    }
    let last = begin + settles(&rule, &terms)?;
    if last - from > MOST {
        return None;
    }
    for k in from + 40..last {
        if fails(&d(k)?) {
            return Some(Some(k));
        }
    }
    Some(None)
}

/// 最短の漸化式 $s_i=\sum_jc_js_{i-j}$ の係数（分数の上のバーレカンプ・マッシーの方法）
fn shortest(s: &[Rat]) -> Vec<Rat> {
    let (mut now, mut before): (Vec<Rat>, Vec<Rat>) = (Vec::new(), Vec::new());
    let mut failed: Option<(usize, Rat)> = None;
    for i in 0..s.len() {
        let guess = now.iter().enumerate().filter(|(j, _)| *j < i).fold(Rat::ZERO, |v, (j, c)| v + c.clone() * s[i - 1 - j].clone());
        let gap = s[i].clone() - guess;
        if gap.is_zero() {
            continue;
        }
        let Some((f, old)) = &failed else {
            // 初めて 0 でない項
            now = vec![Rat::ZERO; i + 1];
            failed = Some((i, gap));
            continue;
        };
        let rate = gap.clone() / old.clone();
        let mut next = vec![Rat::ZERO; i - f - 1];
        next.push(rate.clone());
        next.extend(before.iter().map(|c| -(c.clone() * rate.clone())));
        if next.len() < now.len() {
            next.resize(now.len(), Rat::ZERO);
        }
        for (a, b) in next.iter_mut().zip(&now) {
            *a += b;
        }
        if i + before.len() >= *f + now.len() {
            before = now;
            failed = Some((i, gap));
        }
        now = next;
    }
    now
}

/// 項 $c\,n^jr^n$（番号 n は、はじめの項を 0 番とする）
struct Part {
    root: Ball,
    power: u32,
    size: Ball,
}

/// 項の並びが、その先でずっと正になる番号（はじめの項を 0 番として）
fn settles(rule: &[Rat], terms: &[Rat]) -> Option<i64> {
    let order = rule.len();
    // χ(r) = r^d − c₁r^{d−1} − … − c_d
    let mut chi: Vec<Rat> = rule.iter().rev().map(|c| -c.clone()).collect();
    chi.push(Rat::ONE);
    let chi = Poly::new(chi);
    if chi.0[0].is_zero() {
        return None;
    }
    let budget = Budget::new(2_000_000);
    let factors = poly::factor(&chi, &budget);
    if !factors.complete {
        return None;
    }
    let mut basis: Vec<(Ball, u32)> = Vec::new();
    for (p, times) in &factors.factors {
        for r in crate::exact::solve::irreducible_roots(p, &budget).ok()?? {
            let r = ball::value(&r, BITS).ok()?;
            basis.extend((0..*times).map(|j| (r.clone(), j)));
        }
    }
    if basis.len() != order {
        return None;
    }
    // 係数: はじめの d 項に合わせる
    let whole = |v: i64| Ball::rat(&Rat::from(num::Int::from(v)), BITS);
    let at = |(r, j): &(Ball, u32), m: i64| Some(ball::mul(&ball::powi(r, m).ok()?, &if *j == 0 { whole(1) } else { whole(m.pow(*j)) }));
    let mut rows: Vec<Vec<Ball>> = Vec::new();
    for m in 0..order {
        let mut row = basis.iter().map(|b| at(b, m as i64)).collect::<Option<Vec<_>>>()?;
        row.push(Ball::rat(&terms[m], BITS));
        rows.push(row);
    }
    let sizes = solved(rows)?;
    let parts: Vec<Part> = basis.into_iter().zip(sizes).map(|((root, power), size)| Part { root, power, size }).collect();
    // いちばん大きい根。ほかの根は、はっきり小さい
    let top = parts.iter().max_by(|a, b| a.root.abs_upper().to_f64().total_cmp(&b.root.abs_upper().to_f64()))?;
    let (rho, im) = top.root.to_f64();
    if !top.root.is_real() && im.abs() > 1e-30 || rho <= 0.0 {
        return None;
    }
    let same = |p: &&Part| ball::add(&p.root, &ball::neg(&top.root)).contains_zero();
    let lead = parts.iter().filter(same).max_by_key(|p| p.power)?;
    let main = lead.size.to_f64().0;
    if lead.size.contains_zero() || main <= 0.0 || !main.is_finite() {
        return None;
    }
    // 割合 |c'/c|·n^{j−J}·(|r|/ρ)^n
    let mut shares: Vec<(f64, f64, f64)> = Vec::new();
    let mut least = 1.0f64;
    for p in &parts {
        if std::ptr::eq(p, lead) {
            continue;
        }
        let size = p.size.abs_upper().to_f64() / main * (1.0 + 1e-9);
        let power = f64::from(p.power) - f64::from(lead.power);
        if same(&p) {
            shares.push((size, power, 1.0));
            continue;
        }
        let rate = p.root.abs_upper().to_f64() / rho * (1.0 + 1e-12);
        if rate >= 1.0 - 1e-9 {
            return None;
        }
        // この先では減る一方
        if power > 0.0 {
            least = least.max(-power / rate.ln());
        }
        shares.push((size, power, rate));
    }
    let mut n = least.ceil();
    while n < MOST as f64 {
        let sum: f64 = shares.iter().map(|(c, j, r)| c * n.powf(*j) * r.powf(n)).sum();
        if sum < 0.99 {
            return Some(n as i64);
        }
        n = (n * 1.1).ceil();
    }
    None
}

/// 連立 1 次方程式（拡大係数行列）の解。0 と見分けられない軸しか無ければ None
fn solved(mut rows: Vec<Vec<Ball>>) -> Option<Vec<Ball>> {
    let n = rows.len();
    for k in 0..n {
        let best = (k..n).filter(|i| !rows[*i][k].contains_zero()).max_by(|a, b| rows[*a][k].abs_upper().to_f64().total_cmp(&rows[*b][k].abs_upper().to_f64()))?;
        rows.swap(k, best);
        let inverse = ball::inv(&rows[k][k]).ok()?;
        for j in k..=n {
            rows[k][j] = ball::mul(&rows[k][j], &inverse);
        }
        for i in (0..n).filter(|i| *i != k) {
            let by = ball::neg(&rows[i][k]);
            for j in k..=n {
                rows[i][j] = ball::add(&rows[i][j], &ball::mul(&by, &rows[k][j]));
            }
        }
    }
    rows.into_iter().map(|mut r| r.pop()).collect()
}
