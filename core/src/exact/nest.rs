//! 入れ子の … の厳密値と高い精度の値（計画 `docs/plan-ellipsis.md` = 文書 19 の 2.5・EL5・D14）。
//!
//! 読み取り（`ellipsis::nest`）は、入れ子を `@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)` に書き直す（`crate::nest`）。
//!
//! - 自分に似た入れ子（B。文脈 $F$ が番号 `#j` を使わない）: $T = F(T)$ を方程式の厳密な解き方（[`solve::solve`]）で解き、
//!   数値の極限（60 桁）に 50 桁で合う根を答えにする（前置き $P$ があれば $P$(根)）。ほかの実数の根は注
//!   （「もう 1 つの不動点 … には、種 … から着かない」）。解けない・合う根が無いときは、100 桁の極限から形を推定し（[`pslq::guess`]）、
//!   推定した $c$ が $F(c) = c$ を記号で満たせば（[`zero_test`]）答えにする（√2 の塔の 2）。満たすと言えなければ見つからない
//!   （呼び出し側が元の問題の 100 桁の値から推定して「？」にする）。答えはどれも、呼び出し側がもう一度、元の問題の高い精度の値と照らし合わせる
//! - 番号が進む入れ子（C）: 厳密値は求めない（推定だけ。呼び出し側の「見つからない」の後の推定。ラマヌジャンの 3）
//! - 高い精度の値（[`limit`]。`hiprec` の照らし合わせの相手と推定の入力）: B は前から $T_{k+1} = F(T_k)$ を計算し、差の比が落ち着いたら
//!   残りを等比で押さえる。C は段の数を倍々にして、差が速く減れば（倍ごとに 1/64 より小さく）それ。減り方が遅ければ
//!   （ブラウンカーの連分数は $\frac1m$）、段の数の偶奇に分けて $\frac1m$ の多項式で外挿する（打ち切りの値は偶奇で交互に上下するので）。
//!   文脈が $T$ の 1 次分数（連分数）なら、1 次分数の行列の積を前から作って、どの段の数の値も 1 回の計算で出す

use super::ball::{self, Ball, Mag};
use super::convert::Converter;
use super::hiprec::{self, cost, heavy_calls, int_ball, neville_table, scale_of, small_enough, sub, Fail};
use super::num::{Int, Rat};
use super::term::{add, mul, neg, Term};
use super::zero_test::{self, Verdict};
use super::{latex, pslq, solve, Budget, Stop};
use crate::nest::{HOLE, INDEX, OP};
use crate::parser::Expr;
use std::cell::RefCell;

thread_local! {
    /// 入れ子の厳密値の注（ほかの不動点）。[`take_notes`]
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// これまでの入れ子の厳密値の注（「もう 1 つの不動点 $\frac{1-\sqrt{5}}{2}$ には、種 $1$ から着かない」）を取り出す（空にする）
pub fn take_notes() -> Vec<String> {
    NOTES.with(|n| std::mem::take(&mut *n.borrow_mut()))
}

fn note(s: String) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if !n.contains(&s) {
            n.push(s);
        }
    });
}

fn nf(s: impl Into<String>) -> Stop {
    Stop::NotFound(s.into())
}

// ---------------------------------------------------------------- 高い精度の値

/// 入れ子の部品の高い精度の値（精度 `usize` で計算する）
pub(super) struct Parts<'a> {
    /// 文脈 $C_j(T)$
    pub step: &'a dyn Fn(&Ball, i64, usize) -> Result<Ball, Fail>,
    /// 種 $S(j)$（$m$ 段の打ち切りでは $j = m + 1$）
    pub seed: &'a dyn Fn(i64, usize) -> Result<Ball, Fail>,
    /// 前置き $P(T)$（無ければ $T$ のまま）
    pub prefix: &'a dyn Fn(&Ball, usize) -> Result<Ball, Fail>,
    /// 文脈が 1 次分数 $\frac{aT + b}{cT + d}$ なら、その係数 $[a, b, c, d]$（番号 $j$ で）
    pub mobius: Option<&'a dyn Fn(i64, usize) -> Result<[Ball; 4], Fail>>,
    /// 文脈か種が番号を使う（C）
    pub progressive: bool,
}

/// B の前からの計算の段の数の上限
const MAX_STEPS: i64 = 1 << 16;
/// B で値がこれより大きくなったら発散とみなす（$1.5^{1.5^{\cdots}}$ の巨大なべきを計算しない）
const HUGE_LOG2: f64 = 128.0;
/// C の段の数を倍々にするときの最初と最後
const DOUBLE_FROM: i64 = 8;
const DOUBLE_TO: i64 = 1 << 12;
/// 倍々の差がこの比より小さく減れば速い収束
const FAST: f64 = 1.0 / 64.0;
/// 偶奇に分けた外挿の段の数: $N, N + 1, \dots, N + 2K - 1$（偶奇それぞれ $K$ 点）。ブラウンカーの連分数で 120 桁ほど
const RICH_N: i64 = 200;
const RICH_K: usize = 81;
/// 外挿で丸めの誤差が増える分（$\frac1m$ の 81 点の多項式の値で $2^{260}$ 倍ほど）の精度
const RICH_EXTRA: usize = 300;

fn mag_max(a: Mag, b: Mag) -> Mag {
    if a.lt(&b) {
        b
    } else {
        a
    }
}

/// 入れ子の極限（前置きまで入れた値）。返すボールの半径は誤差の見積もり
pub(super) fn limit(parts: &Parts, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    if parts.progressive {
        return progressive(parts, bits, budget);
    }
    let t = fixed(parts, None, bits)?;
    let p = t.prec();
    let v = (parts.prefix)(&t, p)?;
    if !small_enough(v.rad, bits, scale_of(&v)) {
        return Err(Fail::NotConverged("前置きで誤差が大きくなりました".into()));
    }
    Ok(v)
}

/// B: 前から $T_{k+1} = F(T_k)$ を計算した極限（前置きの前）。`start` があればそこから（低い精度の極限を続けて高い精度にする）
fn fixed(parts: &Parts, start: Option<&Ball>, bits: usize) -> Result<Ball, Fail> {
    let p = bits + 64;
    let mut t = match start {
        Some(s) => Ball::new(s.re.clone().with_precision(p).value(), s.im.clone().with_precision(p).value(), Mag::ZERO, p),
        None => (parts.seed)(1, p)?,
    };
    let target = |t: &Ball| scale_of(t).mul(Mag::pow2(-(bits as i64)));
    let (mut prev_d, mut prev_q): (Option<Mag>, Option<f64>) = (None, None);
    for k in 1..=MAX_STEPS {
        let next = (parts.step)(&t, k, p).map_err(|e| match e {
            Fail::NoValue(_) => Fail::NoValue(format!("{k} 段目の値が計算できません（大きくなりすぎた・定義域の外）")),
            e => e,
        })?;
        let next = checked(next, bits)?;
        let d = sub(&next, &t).mag();
        t = next;
        if t.mag().log2() > HUGE_LOG2 {
            return Err(Fail::NotConverged("入れ子の値が大きくなり続けます".into()));
        }
        if d.is_zero() {
            // この精度で動かない（不動点そのもの）
            return Ok(Ball::new(t.re.clone(), t.im.clone(), rounding(&t, bits), p));
        }
        if let Some(pd) = prev_d.filter(|pd| !pd.is_zero()) {
            let q = (d.log2() - pd.log2()).exp2();
            if let Some(pq) = prev_q {
                if q < 0.99 && q <= pq + 0.02 {
                    // 残り ≤ d q / (1 − q)（差が比 q 以下で減り続けるとき）。2 倍の余裕
                    let est = d.scale(2.0 * q / (1.0 - q)).add(rounding(&t, bits).scale(1.0 / (1.0 - q)));
                    if !target(&t).lt(&est) {
                        return Ok(Ball::new(t.re.clone(), t.im.clone(), est, p));
                    }
                    // 残りの段の数の見込みが上限を超えるなら、遅すぎる
                    let need = (target(&t).log2() - d.log2()) / q.log2();
                    if k >= 32 && need > (MAX_STEPS - k) as f64 {
                        return Err(Fail::NotConverged("入れ子の収束が遅すぎます".into()));
                    }
                } else if k >= 64 && q >= 0.999 {
                    return Err(Fail::NotConverged("入れ子の値が定まりません（振動・発散・遅すぎる収束）".into()));
                }
            }
            prev_q = Some(q);
        }
        prev_d = Some(d);
    }
    Err(Fail::NotConverged("入れ子の収束が遅すぎます".into()))
}

/// 1 段の計算の値の中心（半径を捨てる）。1 段の半径が大きすぎれば誤り。
///
/// 段をくり返すとボールの半径は 1 段ごとに大きめに見積もられて増えていく（連分数の 1 段 $1 + \frac1T$ で 1 ビットほど）が、
/// 本当の丸めの誤差は、収束する入れ子では縮む向きなので増えない。半径を持ち越さず、最後に丸めの分（[`rounding`]）を足す
fn checked(b: Ball, bits: usize) -> Result<Ball, Fail> {
    if !small_enough(b.rad, bits + 32, scale_of(&b)) {
        return Err(Fail::NoValue("入れ子の計算で丸めの誤差が大きくなりました".into()));
    }
    let p = b.prec();
    Ok(Ball::new(b.re, b.im, Mag::ZERO, p))
}

/// 持ち越さなかった丸めの誤差の見積もり（$2^{-\text{bits}-32}$ に値の大きさを掛けたもの）
fn rounding(v: &Ball, bits: usize) -> Mag {
    scale_of(v).mul(Mag::pow2(-(bits as i64) - 32))
}

/// 段の数 `ms` ごとの打ち切りの値 $P\bigl(C_1(\cdots C_m(S(m + 1))\cdots)\bigr)$（C）
fn truncated(parts: &Parts, ms: &[i64], p: usize) -> Result<Vec<Ball>, Fail> {
    if let Some(mobius) = parts.mobius {
        // 1 次分数の行列の積 $M_1 M_2 \cdots M_m$ を前から作り、種に当てる
        let top = ms.iter().copied().max().unwrap_or(0);
        let one = int_ball(&Int::ONE, p);
        let zero = int_ball(&Int::ZERO, p);
        let mut m = [one.clone(), zero.clone(), zero, one];
        let centre = |b: Ball| Ball::new(b.re, b.im, Mag::ZERO, p);
        let mut out = vec![None; ms.len()];
        for j in 1..=top {
            let [a, b, c, d] = mobius(j, p)?;
            let mul2 = |x: &Ball, y: &Ball, z: &Ball, w: &Ball| ball::add(&ball::mul(x, y), &ball::mul(z, w));
            m = [mul2(&m[0], &a, &m[1], &c), mul2(&m[0], &b, &m[1], &d), mul2(&m[2], &a, &m[3], &c), mul2(&m[2], &b, &m[3], &d)].map(centre);
            for (i, _) in ms.iter().enumerate().filter(|&(_, &mi)| mi == j) {
                let s = (parts.seed)(j + 1, p)?;
                let v = ball::mul(&ball::add(&ball::mul(&m[0], &s), &m[1]), &ball::inv(&ball::add(&ball::mul(&m[2], &s), &m[3]))?);
                out[i] = Some((parts.prefix)(&v, p)?);
            }
        }
        return out.into_iter().map(|v| v.ok_or_else(|| Fail::NoValue("段の数が 1 より小さい".into()))).collect();
    }
    ms.iter()
        .map(|&m| {
            let mut t = (parts.seed)(m + 1, p)?;
            for j in (1..=m).rev() {
                t = checked((parts.step)(&t, j, p)?, p.saturating_sub(64))?;
            }
            (parts.prefix)(&t, p)
        })
        .collect()
}

/// C: 段の数を倍々にした値の差が速く減ればそれ、遅ければ偶奇に分けた外挿
fn progressive(parts: &Parts, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    let p = bits + 64;
    let (mut prev, mut prev_d): (Option<Ball>, Option<Mag>) = (None, None);
    let mut slow = 0;
    let mut m = DOUBLE_FROM;
    let before = budget.used();
    while m <= DOUBLE_TO {
        let v = truncated(parts, &[m], p)?.pop().unwrap();
        if let Some(pv) = &prev {
            let d = sub(&v, pv).mag();
            if let Some(pd) = prev_d {
                if d.is_zero() || d.lt(&pd.scale(FAST)) {
                    let est = d.scale(2.0).add(v.rad).add(pv.rad).add(rounding(&v, bits));
                    if small_enough(est, bits, scale_of(&v)) {
                        return Ok(Ball::new(v.re.clone(), v.im.clone(), est, p));
                    }
                    slow = 0;
                } else {
                    slow += 1;
                    if slow >= 2 {
                        break;
                    }
                }
            }
            prev_d = Some(d);
        }
        prev = Some(v);
        m *= 2;
    }
    // 1 次分数でない文脈は、外挿の段を全部計算し直すので重い。倍々の計算の重さから見込んで、予算に入らなければやめる
    if parts.mobius.is_none() {
        let spent = (budget.used() - before).max(1) as f64;
        let steps_done = (2 * m.min(DOUBLE_TO)) as f64;
        let steps_need = (0..2 * RICH_K as i64).map(|i| (RICH_N + i) as f64).sum::<f64>();
        let scale = ((bits + RICH_EXTRA) as f64 / p as f64).powi(2);
        if spent / steps_done * steps_need * scale > budget.remaining() as f64 {
            return Err(Fail::NotConverged("入れ子の収束が遅く、外挿の計算が予算に入りません".into()));
        }
    }
    richardson(parts, bits, budget)
}

/// 段の数の偶奇に分けて、それぞれ $\frac1m$ の多項式で $m \to \infty$ へ外挿する。2 つの値の差と、次数を 1 つ・2 つ下げた値との差を誤差に入れる
fn richardson(parts: &Parts, bits: usize, budget: &Budget) -> Result<Ball, Fail> {
    let p = bits + RICH_EXTRA;
    let ms: Vec<i64> = (0..2 * RICH_K as i64).map(|i| RICH_N + i).collect();
    let vals = truncated(parts, &ms, p)?;
    let mut ends: Vec<(Ball, Mag)> = Vec::new();
    for parity in 0..2 {
        let idx: Vec<usize> = (parity..ms.len()).step_by(2).collect();
        let h: Vec<Ball> = idx.iter().map(|&i| Ball::rat(&Rat::from_parts(Int::ONE, dashu::integer::UBig::from(ms[i] as u64)), p)).collect();
        let v: Vec<Ball> = idx.iter().map(|&i| vals[i].clone()).collect();
        let table = neville_table(&h, &v, budget)?;
        let n = table.len() - 1;
        let (a, b, c) = (&table[n][0], &table[n - 1][0], &table[n - 2][0]);
        ends.push((a.clone(), mag_max(sub(a, b).mag(), sub(b, c).mag())));
    }
    let ((a, ea), (b, eb)) = (&ends[0], &ends[1]);
    let err = mag_max(mag_max(*ea, *eb), sub(a, b).mag()).scale(2.0).add(a.rad).add(b.rad).add(rounding(a, bits));
    if !small_enough(err, bits, scale_of(a)) {
        return Err(Fail::NotConverged("入れ子の極限の外挿が定まりません".into()));
    }
    Ok(Ball::new(a.re.clone(), a.im.clone(), err, p))
}

// ---------------------------------------------------------------- 1 次分数の文脈

/// 文脈 $C_j(T)$（穴 `#T` の式）が $T$ の 1 次分数 $\frac{aT + b}{cT + d}$ なら $[a, b, c, d]$（$T$ を含まない式）。
/// 和・積は $T$ を含む項・因子が 1 つだけのとき、べきは $-1$ 乗だけを見る（連分数の形）
pub(super) fn mobius(t: &Term) -> Option<[Term; 4]> {
    let has = |u: &Term| solve::contains(u, HOLE);
    if !has(t) {
        return Some([Term::zero(), t.clone(), Term::zero(), Term::one()]);
    }
    match t {
        Term::Sym(s) if s == HOLE => Some([Term::one(), Term::zero(), Term::zero(), Term::one()]),
        Term::Add(v) => {
            let (with, without): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|u| has(u));
            let [x] = with.as_slice() else { return None };
            let [a, b, c, d] = mobius(x)?;
            let k = add(without.into_iter().cloned().collect());
            Some([add(vec![a, mul(vec![k.clone(), c.clone()])]), add(vec![b, mul(vec![k, d.clone()])]), c, d])
        }
        Term::Mul(v) => {
            let (with, without): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|u| has(u));
            let [x] = with.as_slice() else { return None };
            let [a, b, c, d] = mobius(x)?;
            let k = mul(without.into_iter().cloned().collect());
            Some([mul(vec![k.clone(), a]), mul(vec![k, b]), c, d])
        }
        Term::Pow(base, e) if e.as_rat().is_some_and(|q| *q == Rat::from(-1)) => {
            let [a, b, c, d] = mobius(base)?;
            Some([c, d, a, b])
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- 厳密値

/// 厳密値の道の数値の計算に使う仕事の量（60 桁と 100 桁の極限）
const NUMERIC_WORK: u64 = super::DEFAULT_WORK / 2;
/// 方程式を解くのに使う仕事の量
const SOLVE_WORK: u64 = super::DEFAULT_WORK / 5;
/// 根を数値の極限と比べる桁（50 桁）
const MATCH_BITS: i64 = 166;

/// `@seqlim(var, ∞) 中身` の中身が入れ子の … なら、その厳密値（`convert.rs` の数列の極限から呼ぶ）。入れ子でなければ None
pub(super) fn seqlimit(c: &mut Converter, var: &str, body: &Expr) -> Option<Result<Term, Stop>> {
    let Expr::Op { op, args } = body else { return None };
    let [Expr::Var(m), context, seed, prefix, _] = args.as_slice() else { return None };
    if op != OP || m != var {
        return None;
    }
    Some(fixed_point(c, context, seed, prefix))
}

fn fixed_point(c: &mut Converter, context: &Expr, seed: &Expr, prefix: &Expr) -> Result<Term, Stop> {
    c.analytic = true;
    if context.uses_var(INDEX) || seed.uses_var(INDEX) {
        return Err(nf("番号が進む入れ子の厳密値は、高い精度の値からの推定だけです"));
    }
    let hole = || vec![(HOLE.to_string(), Term::Sym(HOLE.into()))];
    let f = c.term_with(hole(), context)?;
    let t0 = c.term(seed)?;
    let pre = match prefix {
        Expr::Var(v) if v == HOLE => None,
        e => Some(c.term_with(hole(), e)?),
    };
    let budget = Budget::new(NUMERIC_WORK);
    let r = fixed_point_of(&f, &t0, pre.as_ref(), &budget);
    super::spend(budget.used());
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    r
}

/// 式 `t`（穴 `#T` の式）の高い精度の値。重さを予算に数える
fn term_at(t: &Term, w: usize, vars: Vec<(String, Ball)>, p: usize, budget: &Budget) -> Result<Ball, Fail> {
    budget.charge(cost(w, p))?;
    Ok(ball::with_values(vars, || ball::eval(t, p))?)
}

fn fixed_point_of(f: &Term, t0: &Term, pre: Option<&Term>, budget: &Budget) -> Result<Term, Stop> {
    let wf = f.size() + heavy_calls(f, &[]);
    let w0 = t0.size() + heavy_calls(t0, &[]);
    let step = |t: &Ball, _j: i64, q: usize| term_at(f, wf, vec![(HOLE.into(), t.clone())], q, budget);
    let seed = |_j: i64, q: usize| term_at(t0, w0, Vec::new(), q, budget);
    let same = |t: &Ball, _q: usize| Ok(t.clone());
    let parts = Parts { step: &step, seed: &seed, prefix: &same, mobius: None, progressive: false };
    let why = |e: Fail| match e {
        Fail::TimeUp => Stop::TimeUp,
        Fail::NotConverged(s) | Fail::NoValue(s) | Fail::Unsupported(s) => nf(format!("入れ子の極限の高い精度の値が出ません（{s}）")),
    };
    // 1. 数値の極限（60 桁）と、T = F(T) の厳密な根
    let lim = fixed(&parts, None, hiprec::bits_for(hiprec::DIGITS)).map_err(why)?;
    let solve_budget = Budget::new(SOLVE_WORK);
    let solved = solve::solve(&Term::Sym(HOLE.into()), f, HOLE, &solve_budget);
    super::spend(solve_budget.used());
    if let Ok(s) = solved {
        let (hit, others): (Vec<Term>, Vec<Term>) = s.points.into_iter().partition(|r| agrees(r, &lim));
        if let [root] = hit.as_slice() {
            let others: Vec<Other> = others.into_iter().map(Other::Exact).collect();
            note_others(&others, t0, pre);
            return Ok(with_prefix(pre, root));
        }
    }
    // 2. 100 桁の極限から推定し、F(c) = c を記号で確かめる
    let hi = fixed(&parts, Some(&lim), hiprec::bits_for(pslq::HI_DIGITS)).map_err(why)?;
    let v = hiprec::hi_value(&hi, hi.prec());
    let Some(g) = pslq::guess(&v, pslq::Area::Limit, budget) else { return Err(nf("入れ子の不動点の厳密値は見つかりません")) };
    let d = add(vec![super::diff::subst(f, HOLE, &g.term), neg(g.term.clone())]);
    if d.is_zero() || zero_test::is_zero(&d, HOLE) == Verdict::Zero {
        let others = other_fixed_points(f, lim.to_f64().0);
        note_others(&others, t0, pre);
        return Ok(with_prefix(pre, &g.term));
    }
    Err(nf("入れ子の不動点を推定しましたが、T = F(T) を満たすと確かめられません"))
}

/// 前置き $P$ があれば $P(c)$
fn with_prefix(pre: Option<&Term>, c: &Term) -> Term {
    match pre {
        Some(p) => super::diff::subst(p, HOLE, c),
        None => c.clone(),
    }
}

/// 根 `r` が数値の極限 `lim` に 50 桁で合うか
fn agrees(r: &Term, lim: &Ball) -> bool {
    let Ok(b) = ball::value(r, lim.prec()) else { return false };
    let d = sub(&b, lim).mag();
    let tol = lim.rad.add(b.rad).add(scale_of(lim).mul(Mag::pow2(-MATCH_BITS)));
    !tol.lt(&d)
}

/// 極限でない不動点
#[derive(PartialEq)]
enum Other {
    Exact(Term),
    Approx(f64),
}

fn tex(t: &Term) -> String {
    latex::to_latex(t, &latex::Style { decimal: false, input: false })
}

fn approx_tex(v: f64) -> String {
    format!("{}\\ldots", crate::limit::number_text(v).replace('−', "-"))
}

/// ほかの不動点の注（「もう 1 つの不動点 $4$ には、種 $1$ から着かない」）。前置き $P$ があれば、不動点は $T$ の値で、その後ろに式の値 $P(T)$
fn note_others(others: &[Other], t0: &Term, pre: Option<&Term>) {
    if others.is_empty() {
        return;
    }
    let one = |o: &Other| -> String {
        let (t, value) = match o {
            Other::Exact(r) => (tex(r), pre.and_then(|p| super::diff::subst_checked(p, HOLE, r).ok()).map(|v| tex(&v))),
            Other::Approx(r) => {
                let v = pre.and_then(|p| super::num::rat_of_literal(*r).and_then(|q| ball::with_values(vec![(HOLE.into(), Ball::rat(&q, 64))], || ball::eval(p, 64)).ok()));
                (approx_tex(*r), v.filter(|b| b.is_real()).map(|b| approx_tex(b.re.to_f64().value())))
            }
        };
        match (pre, value) {
            (Some(_), Some(v)) => format!("$T = {t}$（式の値は ${v}$）"),
            (Some(_), None) => format!("$T = {t}$"),
            (None, _) => format!("${t}$"),
        }
    };
    let list = others.iter().map(one).collect::<Vec<_>>().join("・");
    let head = if others.len() == 1 { "もう 1 つの不動点" } else { "ほかの不動点" };
    let gap = if list.ends_with('）') { "" } else { " " };
    note(format!("{head} {list}{gap}には、種 ${}$ から着かない", tex(t0)));
}

/// $F(T) - T$ の符号の変わる所（$-64 \le T \le 64$）で見つけた、極限 `lim` でない実数の不動点の LaTeX。
/// 小さい分数（分母 12 まで）に近ければ、$F(q) = q$ を記号で確かめてその分数、ほかは数値
fn other_fixed_points(f: &Term, lim: f64) -> Vec<Other> {
    let g = |x: f64| -> f64 {
        let Some(q) = super::num::rat_of_literal(x) else { return f64::NAN };
        let xb = Ball::rat(&q, 64);
        match ball::with_values(vec![(HOLE.into(), xb)], || ball::eval(f, 64)) {
            Ok(b) if b.is_real() || b.im.to_f64().value() == 0.0 => b.re.to_f64().value() - x,
            _ => f64::NAN,
        }
    };
    let mut out = Vec::new();
    let (lo, n) = (-64.0, 1024);
    let h = 128.0 / n as f64;
    let mut prev = (lo, g(lo));
    for i in 1..=n {
        let x = lo + h * i as f64;
        let cur = (x, g(x));
        let (a, ga) = prev;
        prev = cur;
        if !(ga.is_finite() && cur.1.is_finite()) || ga.signum() == cur.1.signum() && ga != 0.0 {
            continue;
        }
        // 二分法
        let (mut a, mut b, mut ga) = (a, x, ga);
        for _ in 0..64 {
            let mid = 0.5 * (a + b);
            let gm = g(mid);
            if !gm.is_finite() {
                break;
            }
            if gm == 0.0 || gm.signum() == ga.signum() {
                a = mid;
                ga = gm;
            } else {
                b = mid;
            }
        }
        let r = 0.5 * (a + b);
        // 極（符号が飛ぶ所）と極限そのものは除く
        if !(g(r).abs() <= 1e-8 * (1.0 + r.abs())) || (r - lim).abs() <= 1e-6 * (1.0 + lim.abs()) {
            continue;
        }
        if out.len() >= 4 {
            break;
        }
        out.push(fixed_point_text(f, r));
    }
    out.dedup();
    out
}

/// 不動点 `r`（分母 12 までの分数で $F(q) = q$ が言えればその分数、ほかは数値）
fn fixed_point_text(f: &Term, r: f64) -> Other {
    for den in 1..=12u64 {
        let num = (r * den as f64).round();
        if (num / den as f64 - r).abs() > 1e-9 * (1.0 + r.abs()) || num.abs() > 1e9 {
            continue;
        }
        let q = Term::Num(Rat::from_parts(Int::from(num as i64), dashu::integer::UBig::from(den)));
        let d = add(vec![super::diff::subst(f, HOLE, &q), neg(q.clone())]);
        if d.is_zero() || zero_test::is_zero(&d, HOLE) == Verdict::Zero {
            return Other::Exact(q);
        }
    }
    Other::Approx(r)
}
