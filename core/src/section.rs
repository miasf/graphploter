//! ポアンカレ断面（文書 4 `docs/plan-visual-extras.md` の B6）。
//!
//! 常微分方程式の解が、決まった平面 $y_c = v$ を（決まった向きに）横切るたび、または時刻 $t = t_0 + kT$ ごとに、
//! その時の状態を印にする。歩の両端で $g$ の符号が変わったら、歩の中の補間（ドルマン・プリンス法の密な出力。4 次）の上で二分法をして、
//! 横切る時刻を $10^{-12}$ まで詰める

use crate::eval::{Program, ProgramSet};
use crate::ode::{self, Options, Step};

/// 断面の種類
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SectionKind {
    /// 状態の成分 `coord` が `value` になる所。`both` でなければ増える向き（$g$ が負から 0 以上へ）に横切った所だけ
    Plane { coord: usize, value: f64, both: bool },
    /// 時刻 $t_0 + kT$（$k = 1, 2, \ldots$。$t_0$ そのものは数えない）
    Period { t0: f64, period: f64 },
}

/// ⚙ の欄の文字列（`lib.rs` の `section_style` が入れる。式は計算エンジン用）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SectionSrc {
    /// 1 = 平面、2 = 周期
    pub kind: u32,
    /// 状態の成分の名前（`x`・`y'`。空なら最後の成分）
    pub coord: String,
    pub value: String,
    pub both: bool,
    pub period: String,
    pub skip: String,
    /// 解曲線も一緒に描く
    pub curves: bool,
}

/// 常微分方程式の行の断面（値を計算した後）
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    /// 周期の断面の t0 は、解くときに初期時刻を入れる
    pub kind: SectionKind,
    pub skip: f64,
    pub curves: bool,
    /// 説明の「z = 27 を上向き」「周期 2π ごと」
    pub label: String,
}

/// 断面の印の数の上限（1 本の解あたり）
pub const MAX_MARKS: usize = 20_000;

/// 断面の印
#[derive(Debug, Clone, Default)]
pub struct Section {
    /// 印ごとの (時刻, 状態)
    pub marks: Vec<(f64, Vec<f64>)>,
    /// 印の数が上限に届いたので、そこで止めた
    pub full: bool,
    /// 歩数の上限で、解くのを打ち切った
    pub truncated: bool,
    /// 受け入れた歩の数
    pub steps: usize,
}

/// 二分法で詰める時刻の幅
const TIME_TOL: f64 = 1e-12;

/// 断面を求めるときの解き方の既定（弦の補間なし・歩数は 1 本 200 万歩まで）
pub fn options(limit: f64) -> Options {
    Options { limit, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: 2_000_000 }
}

/// `y0`（時刻 `t0`）から `t1` まで解き、断面の印を集める。`skip` より前（$\lvert t - t_0\rvert < \text{skip}$）の印は捨てる。
/// 印が `max_points` 個になったら止める
#[allow(clippy::too_many_arguments)]
pub fn collect(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), y0: &[f64], t0: f64, t1: f64, kind: SectionKind, skip: f64, max_points: usize, opt: Options) -> Section {
    let n = y0.len();
    let mut out = Section::default();
    if max_points == 0 {
        return out;
    }
    let dir = if t1 >= t0 { 1.0 } else { -1.0 };
    // 周期の断面: 次に印を付ける k（解き始めの時刻より後の最初の k。1 以上）
    let mut next_k: f64 = match kind {
        SectionKind::Period { t0: tp, period } if period > 0.0 => (((t0 - tp) * dir / period).floor() + 1.0).max(1.0),
        _ => 1.0,
    };
    let mut p = vec![0.0; n];
    let kept = |t: f64| (t - t0).abs() >= skip;
    let mut steps = 0;
    let truncated = ode::solve_with(f, t0, y0, t1, opt, &mut |s: &Step| {
        steps += 1;
        match kind {
            SectionKind::Plane { coord, value, both } => {
                if coord >= n {
                    return false;
                }
                let g0 = s.y0[coord] - value;
                let g1 = s.y1[coord] - value;
                // 時間の向きに沿って、g が負から 0 以上へ（増える向き）。both なら正から 0 以下へも
                let up = g0 < 0.0 && g1 >= 0.0;
                let down = both && g0 > 0.0 && g1 <= 0.0;
                if up || down {
                    let theta = crossing(s, coord, value, up, &mut p);
                    let t = s.t0 + theta * s.h;
                    if kept(t) {
                        s.at(theta, &mut p);
                        out.marks.push((t, p.clone()));
                    }
                }
            }
            SectionKind::Period { t0: tp, period } => {
                if period.is_nan() || period <= 0.0 {
                    return false;
                }
                // 歩の終わりの時刻を、丸めの分だけ少し広げて含める（終わりの時刻 t1 = t0 + kT がちょうど印になるように）
                let end = s.t1 + dir * 1e-12 * s.t1.abs().max(1.0);
                loop {
                    let t = tp + dir * next_k * period;
                    if (t - s.t0) * dir <= 0.0 {
                        // 歩の始まりより前（解き始めが tp と違うとき）。次の k へ
                        next_k += 1.0;
                        continue;
                    }
                    if (t - end) * dir > 0.0 {
                        break;
                    }
                    let theta = ((t - s.t0) / s.h).clamp(0.0, 1.0);
                    next_k += 1.0;
                    if kept(t) {
                        s.at(theta, &mut p);
                        out.marks.push((t, p.clone()));
                        if out.marks.len() >= max_points {
                            break;
                        }
                    }
                }
            }
        }
        if out.marks.len() >= max_points {
            out.full = true;
            return false;
        }
        true
    });
    out.truncated = truncated;
    out.steps = steps;
    out
}

/// 歩の中で、補間した状態の成分 `coord` が `value` を横切る θ（二分法）。`up` なら g が負から正へ
fn crossing(s: &Step, coord: usize, value: f64, up: bool, p: &mut [f64]) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    let width = s.h.abs();
    for _ in 0..200 {
        if (hi - lo) * width <= TIME_TOL {
            break;
        }
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        s.at(mid, p);
        let g = p[coord] - value;
        // 横切る前の側（up なら負）にいれば lo を進める
        if (up && g < 0.0) || (!up && g > 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// 右辺の命令列（変数は状態の成分と、最後に独立変数）で、[`collect`] をする
#[allow(clippy::too_many_arguments)]
pub fn section(rhs: &[Program], y0: &[f64], t0: f64, t1: f64, kind: SectionKind, skip: f64, max_points: usize) -> Vec<Vec<f64>> {
    let mut f = rhs_fn(rhs);
    collect(&mut f, y0, t0, t1, kind, skip, max_points, options(1e12)).marks.into_iter().map(|(_, y)| y).collect()
}

/// 1 つの点での右辺（状態と独立変数 → 状態の導関数）。成分をまとめた 1 つの命令列で、1 点ずつ直に計算する
/// （成分どうしで同じ計算を共有し、呼び出しも 1 回。[`ProgramSet::eval_point`]）
pub fn rhs_fn(rhs: &[Program]) -> impl FnMut(f64, &[f64], &mut [f64]) {
    let set = ProgramSet::new(rhs);
    let nvars = rhs.first().map_or(0, |p| p.vars().len());
    let mut regs: Vec<f64> = Vec::new();
    let mut vars: Vec<f64> = Vec::new();
    move |t, y, dy| {
        vars.clear();
        vars.extend_from_slice(y);
        vars.push(t);
        set.eval_point(&vars[..nvars], &mut regs, &mut dy[..set.len()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harmonic_plane_both_directions() {
        // x' = y, y' = -x、(1, 0) から。y = 0 を両方の向きに: t = π, 2π, … ごとに (∓1, 0)
        let mut f = |_: f64, y: &[f64], dy: &mut [f64]| {
            dy[0] = y[1];
            dy[1] = -y[0];
        };
        let s = collect(&mut f, &[1.0, 0.0], 0.0, 10.0, SectionKind::Plane { coord: 1, value: 0.0, both: true }, 0.0, 100, options(1e9));
        assert_eq!(s.marks.len(), 3, "{:?}", s.marks);
        for (k, (t, y)) in s.marks.iter().enumerate() {
            assert!((t - (k + 1) as f64 * std::f64::consts::PI).abs() < 1e-6, "{t}");
            assert!(y[1].abs() < 1e-12);
        }
        // 上限で止まる
        let s = collect(&mut f, &[1.0, 0.0], 0.0, 100.0, SectionKind::Plane { coord: 1, value: 0.0, both: true }, 0.0, 5, options(1e9));
        assert!(s.full && s.marks.len() == 5);
        // 捨てる時間
        let s = collect(&mut f, &[1.0, 0.0], 0.0, 10.0, SectionKind::Plane { coord: 1, value: 0.0, both: true }, 4.0, 100, options(1e9));
        assert_eq!(s.marks.len(), 2);
    }

    #[test]
    fn period_marks_backward() {
        // 過去へ解いても、t0 − kT ごと
        let mut f = |_: f64, y: &[f64], dy: &mut [f64]| dy[0] = -y[0];
        let s = collect(&mut f, &[1.0], 0.0, -3.0, SectionKind::Period { t0: 0.0, period: 1.0 }, 0.0, 100, options(1e9));
        assert_eq!(s.marks.iter().map(|m| m.0).collect::<Vec<_>>(), vec![-1.0, -2.0, -3.0]);
        assert!((s.marks[1].1[0] - 2f64.exp()).abs() < 1e-5);
    }
}
