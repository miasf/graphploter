//! 素数の上の和・積（計画 `docs/plan-ellipsis.md` = 文書 19 の EL14。D23）。
//!
//! 素数全体の和 $\sum_p f(p)$・積 $\prod_p f(p)$ には加速の道が無いので、素数 ≤ N の部分和・部分積（区間ごとの篩 [`for_each_segment`]。
//! N の既定は $2^{20}$ で、[`set_limit`] で変えられる。上限は付けない）に、残り $\sum_{p>N} \ell(p)$（$\ell$ は和の項か積の項の対数）を
//! 素数定理の積分 $\int_N^\infty \frac{\ell(x)}{\ln x}\,dx$ で見積もって足す（[`tail`]）。
//! 見積もりの誤りはおよそ $\ell(N)\,\lvert\pi(N) - \mathrm{li}(N)\rvert$ で、$\sum_p \frac{1}{p^2}$・$\prod_p \frac{1}{1-p^{-2}}$ は $N = 2^{20}$ で
//! $10^{-11}$ ほど（mpmath で確かめた。見積もりなしの差は $10^{-7}$）。
//!
//! 判定（[`total`]）: N の半分の所の残りの見積もりと比べて、残りが半分ほど（[`SHRINK`] 倍以下）に減っていなければ値を出さない
//! （$\sum_p \frac1p$ は $\ln\ln N$ で増え、積分も発散する）。和なら級数のパネル（[`series_panel`]。部分和の点）に出す

use crate::limit::{Behavior, Graph, Report};
use std::cell::Cell;

/// 篩で調べる素数の上限 N の既定（$2^{20}$。素数 82,025 個）
pub const DEFAULT_LIMIT: u64 = 1 << 20;

/// 篩の 1 区間の幅
const SEGMENT: u64 = 1 << 16;

/// 残りの見積もりが、N を 2 倍にしたときにこの倍以下に減っていれば「小さくなる」（$\frac{1}{p^2}$ は 0.48 倍、$\frac{1}{p^{1.5}}$ は 0.71 倍）
const SHRINK: f64 = 0.6;

thread_local! {
    /// 篩で調べる素数の上限 N（⚙ の設定。[`set_limit`]）
    static LIMIT: Cell<u64> = const { Cell::new(DEFAULT_LIMIT) };
}

/// 篩で調べる素数の上限 N を決める（利用者の設定。上限は付けない。2 より小さい値は 2）
pub fn set_limit(n: u64) {
    LIMIT.with(|l| l.set(n.max(2)));
}

/// 篩で調べる素数の上限 N
pub fn limit() -> u64 {
    LIMIT.with(Cell::get)
}

/// `n` 以下の素数（エラトステネスの篩。区間ごとの篩の土台）
pub(crate) fn small_primes(n: u64) -> Vec<u64> {
    let n = n as usize;
    let mut composite = vec![false; n + 1];
    let mut out = Vec::new();
    for i in 2..=n {
        if composite[i] {
            continue;
        }
        out.push(i as u64);
        let mut j = i * i;
        while j <= n {
            composite[j] = true;
            j += i;
        }
    }
    out
}

/// $\lfloor\sqrt n\rfloor$
fn isqrt(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    r
}

/// 区間 `[lo, hi]` の素数を、小さい順に区間ごと（[`SEGMENT`] 個の整数ずつ）に `f` に渡す。`f` が false を返したら止める。
/// 覚えておく数は $\sqrt{hi}$ 以下の素数と 1 区間の分だけなので、hi に上限は無い
pub fn for_each_segment(lo: u64, hi: u64, mut f: impl FnMut(&[u64]) -> bool) {
    let lo = lo.max(2);
    if hi < lo {
        return;
    }
    // 篩う素数は、調べている所の平方根まで（初めから √hi まで並べると、hi = 10^18 で 10 億個を篩う）
    let most = isqrt(hi);
    let mut upto = most.min(1 << 16);
    let mut base = small_primes(upto);
    let mut start = lo;
    let mut found = Vec::new();
    loop {
        // 1 行の読みの中で 10^30 まで数え続けない（図を作る計算では数えない）
        crate::effort::charge(1_000);
        if crate::effort::over() {
            return;
        }
        let end = start.saturating_add(SEGMENT - 1).min(hi);
        if isqrt(end) > upto {
            upto = (2 * upto).max(isqrt(end)).min(most);
            base = small_primes(upto);
        }
        let mut composite = vec![false; (end - start + 1) as usize];
        for &q in &base {
            if q * q > end {
                break;
            }
            let first = (start.div_ceil(q) * q).max(q * q);
            let mut m = first;
            while m <= end {
                composite[(m - start) as usize] = true;
                m += q;
            }
        }
        found.clear();
        found.extend(composite.iter().enumerate().filter(|(_, c)| !**c).map(|(i, _)| start + i as u64));
        if !found.is_empty() && !f(&found) {
            return;
        }
        if end >= hi {
            return;
        }
        start = end + 1;
    }
}

/// Neumaier の補償つき和
#[derive(Clone, Copy, Default)]
struct Acc {
    sum: f64,
    comp: f64,
}

impl Acc {
    fn add(&mut self, t: f64) {
        let n = self.sum + t;
        self.comp += if self.sum.abs() >= t.abs() { (self.sum - n) + t } else { (t - n) + self.sum };
        self.sum = n;
    }

    fn value(self) -> f64 {
        self.sum + self.comp
    }
}

/// 残りの見積もり $\int_n^\infty \frac{\ell(x)}{\ln x}\,dx$。`ell` は実数の x の並び → $\ell(x)$。
/// $x = n e^u$ と置いて、$u$ の区間 $[0, 1], [1, 2], [2, 4], \dots$ をガウス・クロンロッド 15 点で足す。
/// 区間の分が和の $10^{-17}$ 倍より小さくなる前に x が f64 を超える所まで来たら（積分が発散する）、符号つきの ∞（符号が決まらなければ NaN）。
/// 実数にならない所があれば NaN
pub fn tail(ell: &dyn Fn(&[f64]) -> Vec<f64>, n: f64) -> f64 {
    use crate::quad::{WGK, XGK};
    let ln_n = n.ln();
    // u の上限: x = n e^u が 10^300 を超えない所
    let top = 690.0 - ln_n;
    let mut total = Acc::default();
    let mut quiet = 0;
    let (mut a, mut width) = (0.0f64, 1.0f64);
    let mut sign = 0.0f64;
    while a < top {
        let b = (a + width).min(top);
        // 1 つの区間を 8 つに分ける
        let pieces = 8;
        let h = (b - a) / pieces as f64;
        let mut us = Vec::with_capacity(pieces * 15);
        let mut ws = Vec::with_capacity(pieces * 15);
        for j in 0..pieces {
            let (c, r) = (a + (j as f64 + 0.5) * h, 0.5 * h);
            for (i, (&x, &w)) in XGK.iter().zip(&WGK).enumerate() {
                us.push(c - r * x);
                ws.push(w * r);
                if i < 7 {
                    us.push(c + r * x);
                    ws.push(w * r);
                }
            }
        }
        let xs: Vec<f64> = us.iter().map(|u| n * u.exp()).collect();
        let ls = ell(&xs);
        let mut piece = Acc::default();
        for ((l, x), (u, w)) in ls.iter().zip(&xs).zip(us.iter().zip(&ws)) {
            let g = l * x / (ln_n + u);
            if !g.is_finite() {
                return f64::NAN;
            }
            piece.add(g * w);
        }
        let p = piece.value();
        if p != 0.0 {
            sign = if sign == 0.0 || sign == p.signum() { p.signum() } else { f64::NAN };
        }
        total.add(p);
        let t = total.value();
        quiet = if p.abs() <= 1e-17 * t.abs() || (p == 0.0 && t == 0.0) { quiet + 1 } else { 0 };
        if quiet >= 2 {
            return t;
        }
        a = b;
        if a >= 1.0 {
            width = a;
        }
    }
    // 区間の分が小さくならないまま x が f64 を超えた: 発散（符号がそろわなければ NaN）
    if sign.is_nan() { f64::NAN } else { sign * f64::INFINITY }
}

/// 素数全体の和・積の数値（[`total`]）
#[derive(Debug, Clone, PartialEq)]
pub enum Total {
    /// 値と、足した残りの見積もり（値 − 素数 ≤ N の部分和・部分積）
    Value { value: f64, remainder: f64 },
    /// 残りの見積もりが小さくならない（`toward` は部分和・部分積の行き先が分かれば ±∞ か 0）
    NotShrinking { toward: Option<f64> },
    /// 素数 `at` の項が実数にならない
    NotReal { at: u64 },
}

/// 素数 ≤ `n` の項の和（積なら項の対数の和と、負の項の数・0 の項）。`next` は次に篩う区間の始まり（続きの状態。`docs/plan-bugfix.md` の 2.3）
#[derive(Clone)]
struct Partial {
    sum: Acc,
    negatives: u64,
    zero: bool,
    next: u64,
}

/// 素数 ≤ `n` の部分和（`logs` が Some なら部分積: `terms` は項の値、`logs` は項の対数 ln|a_p|）を、`acc.next` から続ける。
/// `sliced` なら、1 区間ごとに頼みの持ち時間（[`crate::timing::job`]）を見て、過ぎたら止める（`acc.next ≤ n` のまま返る）。
/// 区間の境目は 2 から [`SEGMENT`] ずつで、続けても 1 回で篩ったときと同じ（ビットまで同じ和）
fn partial(terms: &dyn Fn(&[f64]) -> Vec<f64>, logs: Option<&dyn Fn(&[f64]) -> Vec<f64>>, n: u64, mut acc: Partial, sliced: bool) -> Result<Partial, u64> {
    let mut bad = None;
    let mut stop = false;
    let job = crate::timing::job();
    for_each_segment(acc.next, n, |ps| {
        let xs: Vec<f64> = ps.iter().map(|&p| p as f64).collect();
        let vs = terms(&xs);
        let ls = logs.map(|l| l(&xs));
        for (i, v) in vs.iter().enumerate() {
            if !v.is_finite() {
                bad = Some(ps[i]);
                return false;
            }
            match &ls {
                None => acc.sum.add(*v),
                Some(ls) => {
                    if *v == 0.0 {
                        acc.zero = true;
                        continue;
                    }
                    if *v < 0.0 {
                        acc.negatives += 1;
                    }
                    if !ls[i].is_finite() {
                        bad = Some(ps[i]);
                        return false;
                    }
                    acc.sum.add(ls[i]);
                }
            }
        }
        // この区間の終わり（区間は 2 から SEGMENT ずつ。最後の区間は n まで）
        let last = *ps.last().unwrap_or(&acc.next);
        acc.next = (2 + (last - 2) / SEGMENT * SEGMENT + SEGMENT).min(n.saturating_add(1));
        if sliced && acc.next <= n && job.out_of_time() {
            stop = true;
            return false;
        }
        true
    });
    if bad.is_none() && !stop {
        acc.next = n.saturating_add(1);
    }
    match bad {
        Some(p) => Err(p),
        None => Ok(acc),
    }
}

/// 素数全体の和 $\sum_p a_p$（`logs` が None）か積 $\prod_p a_p$（`logs` は項の対数 $\ln\lvert a_p\rvert$。実数の x でも計算できること）。
/// 素数 ≤ `n` の部分和・部分積に、残りの見積もり（[`tail`]）を足す。積に 0 の項があれば 0
pub fn total(terms: &dyn Fn(&[f64]) -> Vec<f64>, logs: Option<&dyn Fn(&[f64]) -> Vec<f64>>, n: u64) -> Total {
    total_sliced(None, terms, logs, n).0
}

/// [`total`] を時間で区切るもの（止まらない守り。`docs/plan-bugfix.md` の 2.3）: `key`（項の式とパラメータの値）が Some なら、
/// 篩の途中の状態を覚えて、頼みの持ち時間を過ぎたらそこで止め、篩い終えた所 m（素数 ≤ m）までの部分和に残りの見積もりを足した途中の値と、
/// Some(m) を返す（m を N の代わりにした [`total`] と同じ判定）。次の頼みは続きから。最後まで篩ったら None
pub fn total_sliced(key: Option<&str>, terms: &dyn Fn(&[f64]) -> Vec<f64>, logs: Option<&dyn Fn(&[f64]) -> Vec<f64>>, n: u64) -> (Total, Option<u64>) {
    use crate::timing::Resumed;
    let n = n.max(4);
    let fresh = Partial { sum: Acc::default(), negatives: 0, zero: false, next: 2 };
    let key = key.map(|k| format!("primes\u{1}{n}\u{1}{}\u{1}{k}", logs.is_some()));
    // 覚えた状態: 終わった・この頼みでもう進めたものは、篩わずにそのまま使う
    let (start, keep) = match &key {
        None => (fresh, false),
        Some(k) => match crate::timing::resume::<Partial>(k) {
            Resumed::Done(a) | Resumed::Paused(a) => (a, true),
            Resumed::Continue(a) => (a.unwrap_or(fresh), false),
        },
    };
    let acc = if keep {
        start
    } else {
        match partial(terms, logs, n, start, key.is_some()) {
            Ok(a) => a,
            Err(at) => return (Total::NotReal { at }, None),
        }
    };
    if let Some(k) = &key {
        crate::timing::save(k, acc.clone(), acc.next > n);
    }
    // 篩い終えた所（途中なら、最後に篩った区間の終わり）
    let reached = (acc.next <= n).then(|| acc.next - 1);
    (finish(&acc, terms, logs, reached.unwrap_or(n)), reached)
}

/// 素数 ≤ `n` の部分和・部分積 `acc` に残りの見積もりを足して、値か判定にする
fn finish(acc: &Partial, terms: &dyn Fn(&[f64]) -> Vec<f64>, logs: Option<&dyn Fn(&[f64]) -> Vec<f64>>, n: u64) -> Total {
    if acc.zero {
        return Total::Value { value: 0.0, remainder: 0.0 };
    }
    let ell = logs.unwrap_or(terms);
    let (far, near) = (tail(ell, n as f64), tail(ell, (n / 2) as f64));
    let shrinking = far.is_finite() && near.is_finite() && (far == 0.0 || far.abs() <= SHRINK * near.abs());
    if !shrinking {
        // 行き先: 積分が ±∞ に発散したら、その向き（積は対数の和なので、+∞ → ∞、−∞ → 0）
        let toward = if far.is_infinite() {
            Some(match logs {
                None => far,
                Some(_) if far > 0.0 => f64::INFINITY,
                Some(_) => 0.0,
            })
        } else {
            None
        };
        return Total::NotShrinking { toward };
    }
    let s = acc.sum.value();
    match logs {
        None => Total::Value { value: s + far, remainder: far },
        Some(_) => {
            let sign = if acc.negatives % 2 == 1 { -1.0 } else { 1.0 };
            let part = sign * s.exp();
            let value = sign * (s + far).exp();
            Total::Value { value, remainder: value - part }
        }
    }
}

/// 注の文の数（「1,048,576」）
pub(crate) fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 注の文の見積もりの大きさ（有効数字 2 桁。「6.4×10⁻⁸」）
fn magnitude(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    let m = v / 10f64.powi(e);
    let (m, e) = if format!("{m:.1}").trim_start_matches('-') == "10.0" { (m / 10.0, e + 1) } else { (m, e) };
    if (-2..=2).contains(&e) {
        return format!("{:.*}", (1 - e).max(0) as usize, v);
    }
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let exp: String = e.to_string().chars().map(|c| if c == '-' { '⁻' } else { SUP[c.to_digit(10).unwrap() as usize] }).collect();
    format!("{m:.1}×10{exp}")
}

/// 値を出した行の注（「素数 1,048,576 まで。残りは見積もり（約 6.4×10⁻⁸）」）
pub fn note(n: u64, remainder: f64) -> String {
    format!("素数 {} まで。残りは見積もり（約 {}）", grouped(n), magnitude(remainder))
}

/// 1 行に素数全体の Σ だけを書いて値が出なかった行の、部分和 $S_n = \sum_{p \le n} a_p$ のパネル（文書 2 の X3 の器。
/// 判定の目安は出さない）。`toward` が ±∞ なら（残りの見積もりの積分が発散した）判定はその向きの発散。
/// 項が実数にならない素数があれば None
pub(crate) fn series_panel(terms: &dyn Fn(&[f64]) -> Vec<f64>, toward: Option<f64>, variable: &str, index: &str) -> Option<Result<(Graph, Report), String>> {
    // 素数 ≤ 2^20 の部分和の表（素数と、そこまでの和）
    let last = crate::convergence::MAX_TERMS;
    let mut primes = Vec::new();
    let mut sums = Vec::new();
    let mut acc = Acc::default();
    let mut ok = true;
    for_each_segment(2, last, |ps| {
        let xs: Vec<f64> = ps.iter().map(|&p| p as f64).collect();
        for (p, v) in ps.iter().zip(terms(&xs)) {
            if !v.is_finite() {
                ok = false;
                return false;
            }
            acc.add(v);
            primes.push(*p as f64);
            sums.push(acc.value());
        }
        true
    });
    if !ok {
        return None;
    }
    // S_n: n 以下の素数の項の和（n が整数でなければ NaN）
    let mut sample = |ns: &[f64]| -> Result<Vec<f64>, String> {
        Ok(ns
            .iter()
            .map(|&n| {
                if !n.is_finite() || n.fract() != 0.0 || n > last as f64 {
                    return f64::NAN;
                }
                match primes.partition_point(|&p| p <= n) {
                    0 => 0.0,
                    k => sums[k - 1],
                }
            })
            .collect())
    };
    let (graph, mut report) = match crate::limit::partial_sums(&mut sample, variable, true, 2.0) {
        Ok(r) => r,
        Err(e) => return Some(Err(e)),
    };
    if let Some(t) = toward.filter(|t| t.is_infinite()) {
        report.right = Behavior::Value(t);
    }
    report.convergence = Some(Box::new(crate::convergence::Convergence { series: true, product: false, moving: 1, split: f64::NAN, hints: Vec::new(), index: index.to_string() }));
    Some(graph.ok_or_else(|| "部分和のグラフが作れません".to_string()).map(|g| (g, report)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(lo: u64, hi: u64) -> usize {
        let mut n = 0;
        for_each_segment(lo, hi, |ps| {
            n += ps.len();
            true
        });
        n
    }

    #[test]
    fn segmented_sieve() {
        assert_eq!(count(2, 100), 25);
        assert_eq!(count(1, 1 << 20), 82_025);
        // 途中から（999,000〜1,000,000 の素数は 65 個。Python の篩で数えた）と、区間の境目をまたぐ所
        assert_eq!(count(999_000, 1_000_000), 65);
        assert_eq!(count(SEGMENT - 10, SEGMENT + 10), count(2, SEGMENT + 10) - count(2, SEGMENT - 11));
    }

    #[test]
    fn prime_sums_with_remainder() {
        let inv_sq = |xs: &[f64]| xs.iter().map(|x| 1.0 / (x * x)).collect::<Vec<_>>();
        let Total::Value { value, remainder } = total(&inv_sq, None, DEFAULT_LIMIT) else { panic!() };
        // Σ_p 1/p² = 0.4522474200410655（見積もりなしの差は 6.4 × 10⁻⁸）
        assert!((value - 0.452_247_420_041_065_5).abs() < 1e-10, "{value}");
        assert!((remainder - 6.44e-8).abs() < 1e-9, "{remainder}");
        // Π_p 1/(1 − p⁻²) = π²/6
        let value_of = |xs: &[f64]| xs.iter().map(|x| 1.0 / (1.0 - x.powi(-2))).collect::<Vec<_>>();
        let log_of = |xs: &[f64]| xs.iter().map(|x| -(-x.powi(-2)).ln_1p()).collect::<Vec<_>>();
        let Total::Value { value, .. } = total(&value_of, Some(&log_of), DEFAULT_LIMIT) else { panic!() };
        assert!((value - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-10, "{value}");
        // Σ_p 1/p は発散（残りの積分が +∞）
        let inv = |xs: &[f64]| xs.iter().map(|x| 1.0 / x).collect::<Vec<_>>();
        assert_eq!(total(&inv, None, DEFAULT_LIMIT), Total::NotShrinking { toward: Some(f64::INFINITY) });
        // Π_p (1 − 1/p) は 0 に発散
        let v = |xs: &[f64]| xs.iter().map(|x| 1.0 - 1.0 / x).collect::<Vec<_>>();
        let l = |xs: &[f64]| xs.iter().map(|x| (-1.0 / x).ln_1p()).collect::<Vec<_>>();
        assert_eq!(total(&v, Some(&l), DEFAULT_LIMIT), Total::NotShrinking { toward: Some(0.0) });
    }

    #[test]
    fn note_text() {
        assert_eq!(note(1 << 20, 6.44e-8), "素数 1,048,576 まで。残りは見積もり（約 6.4×10⁻⁸）");
        assert_eq!(magnitude(1.06e-7), "1.1×10⁻⁷");
        assert_eq!(magnitude(9.96e-5), "1.0×10⁻⁴");
        assert_eq!(magnitude(0.012), "0.012");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(999), "999");
    }
}
