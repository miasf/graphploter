//! 常微分方程式の境界値問題を、撃ち込み法で解く（#168。`docs/plan-ode-conditions.md` の 3 章）。
//!
//! 始点 $a$ で決まっていない成分 1 つを $s$ として $a$ から $b$ まで解き、$b$ の条件とのずれ
//! $g(s) = Y_s(b)_j - \beta$ を 0 にする $s$ を探す。
//!
//! - 線形（右辺が状態の 1 次式）なら $g$ は $s$ の 1 次式なので、2 回撃てば決まる（解は 1 つ・無数・無しのどれか）
//! - 非線形なら $s$ を広く撃ち、$g$ の符号が変わる所をイリノイ法（はさみうち法の改良）で詰める。見つからなくても「無い」とは言わない

use crate::ode;

/// 境界値問題（解ける形: 始点で決まっていない成分が 1 つ、終点の条件が 1 つ）
#[derive(Debug, Clone)]
pub struct Problem {
    /// 始点
    pub a: f64,
    /// 始点の状態（`free` の成分は使わない）
    pub start: Vec<f64>,
    /// 始点で決まっていない成分
    pub free: usize,
    /// 終点
    pub b: f64,
    /// 終点の条件: 成分と値
    pub target: (usize, f64),
    /// 右辺が状態の 1 次式か
    pub linear: bool,
}

/// 撃ち込み法の答え
#[derive(Debug, Clone, PartialEq)]
pub enum Shot {
    /// 線形で、解は 1 つ（決まっていない成分の値）
    Unique(f64),
    /// 線形で、どの値でも終点の条件に合う（解は無数）
    Infinite,
    /// 線形で、終点の値は決まっていない成分によらず `value` で、条件の値にならない（解は無い）
    Impossible { value: f64 },
    /// 非線形で、見つかった値（小さい順）
    Found(Vec<f64>),
    /// 非線形で、[-range, range] を探しても見つからなかった（解が無いとは限らない）
    NotFound { range: f64 },
}

/// 非線形のとき、決まっていない成分を探す範囲（0 の近くを細かく、±RANGE まで SCAN + 1 点）
pub const RANGE: f64 = 100.0;
const SCAN: usize = 160;
/// 見つける解の数の上限
pub const MAX_FOUND: usize = 4;
/// 撃ち込みの歩数の合計の上限
const TOTAL_STEPS: usize = 2_000_000;

/// 解き方（状態がこれを超えたら止める）
fn options(max_steps: usize) -> ode::Options {
    ode::Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps }
}

/// `y0` から a → b へ解いた終点の状態と、途中の成分の絶対値の最大・歩数。b に届かなければ None
fn end_state(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), a: f64, y0: &[f64], b: f64, max_steps: usize) -> (Option<(Vec<f64>, f64)>, usize) {
    end_state_with(f, a, y0, b, options(max_steps), ode::TOL)
}

/// [`end_state`] の解き方・許しを変えられる形
fn end_state_with(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), a: f64, y0: &[f64], b: f64, opt: ode::Options, tol: (f64, f64)) -> (Option<(Vec<f64>, f64)>, usize) {
    let mut big = y0.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut last = (a, y0.to_vec());
    let mut steps = 0;
    ode::solve_with_tol(f, a, y0, b, opt, tol, &mut |s: &ode::Step| {
        steps += 1;
        big = s.y1.iter().fold(big, |m, v| m.max(v.abs()));
        last = (s.t1, s.y1.to_vec());
        true
    });
    // 最後の歩の終わりの時刻は、丸めで b とわずかに違うことがある
    let reached = (b - last.0) * (b - a).signum() <= 1e-9 * (b - a).abs() && last.1.iter().all(|v| v.is_finite());
    (reached.then_some((last.1, big)), steps)
}

/// 撃ち込み法で解く。`f(t, y, dy)` は右辺
pub fn shoot(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), p: &Problem) -> Shot {
    let (j, beta) = p.target;
    let with = |s: f64| {
        let mut y = p.start.clone();
        y[p.free] = s;
        y
    };
    if p.linear {
        if let Some(shot) = linear(f, p) {
            return shot;
        }
        // 線形として決めた値が終点の条件に合わない（線形の判定の漏れ）: 非線形として撃ち直す（#310）
    }
    // 非線形: 0 の近くを細かく、±RANGE まで撃つ
    let top = (RANGE + 1.0).ln();
    let mut left = TOTAL_STEPS;
    let mut g = |s: f64, left: &mut usize| -> Option<f64> {
        if *left == 0 {
            return None;
        }
        let (end, steps) = end_state(f, p.a, &with(s), p.b, ode::MAX_STEPS.min(*left));
        *left -= steps.min(*left);
        end.map(|(y, _)| y[j] - beta)
    };
    let samples: Vec<(f64, Option<f64>)> = (0..=SCAN)
        .map(|k| {
            let u = -top + 2.0 * top * k as f64 / SCAN as f64;
            let s = u.signum() * (u.abs().exp() - 1.0);
            (s, g(s, &mut left))
        })
        .collect();
    let tol = 1e-6 * 1f64.max(beta.abs());
    let mut found: Vec<f64> = Vec::new();
    for w in samples.windows(2) {
        let ((s0, Some(g0)), (s1, Some(g1))) = (w[0], w[1]) else { continue };
        let root = if g0 == 0.0 {
            Some(s0)
        } else if g0.signum() != g1.signum() {
            refine(&mut |s| g(s, &mut left), (s0, g0), (s1, g1), tol)
        } else {
            None
        };
        if let Some(r) = root {
            if !found.iter().any(|x| (x - r).abs() <= 1e-6 * (1.0 + r.abs())) {
                found.push(r);
            }
        }
    }
    found.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    found.truncate(MAX_FOUND);
    found.sort_by(f64::total_cmp);
    if found.is_empty() {
        Shot::NotFound { range: RANGE }
    } else {
        Shot::Found(found)
    }
}

/// 線形の撃ち込み。特解（s = 0）と斉次の解の終点の値から s を決める。決めた s が終点の条件に合わなければ None。
///
/// 終点の値は、解法の誤差（相対 10⁻⁶ の許しで、区間 π で 10⁻⁷ ほど）より細かく見分けたいので（#311。y(3.1416) の
/// sin 3.1416 ≈ −7.3 × 10⁻⁶ は 0 でない）、許しの細かい 2 通り（10⁻¹⁰・10⁻¹²）で解き、その差を細かいほうの誤差の
/// 見積もりにする。斉次の解は箱で止めない（#312。線形なので s は比で決まり、10¹² を超えて育っても f64 の範囲なら使える）
fn linear(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), p: &Problem) -> Option<Shot> {
    let (j, beta) = p.target;
    let with = |s: f64| {
        let mut y = p.start.clone();
        y[p.free] = s;
        y
    };
    let open = ode::Options { limit: f64::INFINITY, ..options(ode::MAX_STEPS) };
    const FINE: (f64, f64) = (1e-15, 1e-12);
    const LOOSE: (f64, f64) = (1e-13, 1e-10);
    let n = p.start.len();
    let zero = vec![0.0; n];
    let mut f0 = vec![0.0; n];
    let mut unit = vec![0.0; n];
    unit[p.free] = 1.0;
    // (終点の値, 途中の大きさ, 誤差の見積もり)
    let mut ends = |hom: bool| -> Option<(f64, f64, f64)> {
        let y0 = if hom { unit.clone() } else { with(0.0) };
        let mut run = |tol: (f64, f64)| {
            if hom {
                // 斉次の解（右辺から t の項を引いたもの。始点は決まっていない成分だけ 1）
                let mut g = |t: f64, y: &[f64], dy: &mut [f64]| {
                    f(t, y, dy);
                    f(t, &zero, &mut f0);
                    dy.iter_mut().zip(&f0).for_each(|(d, c)| *d -= c);
                };
                end_state_with(&mut g, p.a, &y0, p.b, open, tol).0
            } else {
                end_state_with(f, p.a, &y0, p.b, open, tol).0
            }
        };
        let (fine, big) = run(FINE)?;
        let (loose, _) = run(LOOSE)?;
        Some((fine[j], big, (fine[j] - loose[j]).abs()))
    };
    let Some((part, part_big, part_err)) = ends(false) else {
        return Some(Shot::NotFound { range: 0.0 });
    };
    let Some((h, h_big, h_err)) = ends(true) else {
        return Some(Shot::NotFound { range: 0.0 });
    };
    // 斉次の解の終点の値が、解法の誤差と丸めより大きければ 0 でない: 解は 1 つ
    if h.abs() > 10.0 * h_err + 1e-12 * h_big {
        let s = (beta - part) / h;
        // 誤差の見積もりより小さい s は 0（y(0) = 1、y(π/2) = 0 の y′(0) が 10⁻¹³ ほどの数として出ないように）
        let s = if s.abs() <= 10.0 * (part_err + s.abs() * h_err) / h.abs() { 0.0 } else { s };
        // 決めた s で解き直して、終点の条件に合うかを確かめる（右辺が本当は線形でなければ合わない）。細かい許しで解くのは、
        // s が小さいと（y″ = 100y の s = 10/sinh 30）ふだんの許しの絶対の床 10⁻⁹ に埋もれて、育つ解が大きくずれるため
        let (end, _) = end_state_with(f, p.a, &with(s), p.b, open, FINE);
        let (y, big) = end?;
        return ((y[j] - beta).abs() <= 1e-6 * 1f64.max(beta.abs()).max(big)).then_some(Shot::Unique(s));
    }
    let scale = 1f64.max(beta.abs()).max(part_big);
    Some(if (part - beta).abs() <= 10.0 * part_err + 1e-10 * scale { Shot::Infinite } else { Shot::Impossible { value: part } })
}

/// 符号の変わる [s0, s1] の中の g の根を、イリノイ法で詰める。詰めた所で |g| が `tol` 以下でなければ None
/// （発散の飛びで符号が変わっただけの所）
fn refine(g: &mut dyn FnMut(f64) -> Option<f64>, (mut a, mut ga): (f64, f64), (mut b, mut gb): (f64, f64), tol: f64) -> Option<f64> {
    let mut side = 0;
    for _ in 0..100 {
        let c = if ga != gb { b - gb * (b - a) / (gb - ga) } else { 0.5 * (a + b) };
        let c = if c > a.min(b) && c < a.max(b) { c } else { 0.5 * (a + b) };
        let gc = g(c)?;
        if gc == 0.0 || (b - a).abs() <= 1e-13 * (1.0 + c.abs()) {
            return (gc.abs() <= tol).then_some(c);
        }
        if gc.signum() == gb.signum() {
            b = c;
            gb = gc;
            if side == 1 {
                ga *= 0.5;
            }
            side = 1;
        } else {
            a = c;
            ga = gc;
            if side == -1 {
                gb *= 0.5;
            }
            side = -1;
        }
        if gc.abs() <= tol * 1e-3 {
            return Some(c);
        }
    }
    let c = 0.5 * (a + b);
    g(c).filter(|v| v.abs() <= tol).map(|_| c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// y″ + y = 0（状態 (y, y′)）
    fn oscillator(_: f64, y: &[f64], dy: &mut [f64]) {
        dy[0] = y[1];
        dy[1] = -y[0];
    }

    fn problem(alpha: f64, b: f64, beta: f64, linear: bool) -> Problem {
        Problem { a: 0.0, start: vec![alpha, 0.0], free: 1, b, target: (0, beta), linear }
    }

    #[test]
    fn linear_three_cases() {
        // y(0) = 1, y(π/2) = 0: y = cos x（y′(0) = 0）
        let Shot::Unique(s) = shoot(&mut oscillator, &problem(1.0, PI / 2.0, 0.0, true)) else { panic!() };
        assert!(s.abs() < 1e-5, "{s}");
        // y(0) = 0, y(π/2) = 2: y = 2 sin x
        let Shot::Unique(s) = shoot(&mut oscillator, &problem(0.0, PI / 2.0, 2.0, true)) else { panic!() };
        assert!((s - 2.0).abs() < 1e-5, "{s}");
        // y(0) = 0, y(π) = 0: c sin x（無数）、y(π) = 1: 無し
        assert_eq!(shoot(&mut oscillator, &problem(0.0, PI, 0.0, true)), Shot::Infinite);
        assert!(matches!(shoot(&mut oscillator, &problem(0.0, PI, 1.0, true)), Shot::Impossible { value } if value.abs() < 1e-6));
        // 非線形の道でも同じ根が見つかる（1 つ）
        let Shot::Found(r) = shoot(&mut oscillator, &problem(0.0, PI / 2.0, 2.0, false)) else { panic!() };
        assert!(r.len() == 1 && (r[0] - 2.0).abs() < 1e-6, "{r:?}");
    }

    #[test]
    fn bratu() {
        // y″ = −λ e^y、y(0) = y(1) = 0: λ = 1 なら解は 2 つ（y′(0) ≈ 0.5494・10.8469）、λ = 4 なら無い（λ* ≈ 3.5138）
        let f = |l: f64| move |_: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = y[1];
            dy[1] = -l * y[0].exp();
        };
        let Shot::Found(r) = shoot(&mut f(1.0), &problem(0.0, 1.0, 0.0, false)) else { panic!() };
        assert_eq!(r.len(), 2, "{r:?}");
        assert!((r[0] - 0.549_4).abs() < 1e-3 && (r[1] - 10.846_9).abs() < 1e-2, "{r:?}");
        assert_eq!(shoot(&mut f(4.0), &problem(0.0, 1.0, 0.0, false)), Shot::NotFound { range: RANGE });
    }
}
