//! 接ベクトルを、曲面の上の曲線に沿って平行に運ぶ。
//!
//! - 運ぶ向きの変わり方 $V' = -(V \cdot n')\,n$ は、曲線の上の法線 $n(t)$ だけで決まる。隣どうしの法線を重ねるいちばん小さい回転を続け、
//!   刻みを倍にした答えと合わせて、角度の誤差を刻みの 4 乗にする
//! - 一周の角度のずれは $\iint K\,dA$（$2\pi$ の整数倍を除いて）。囲んだ所の積分は、法線を使わずに曲率 $K$ と面積の要素から別に求める:
//!   媒介変数の平面で $\oint Q\,dv$、$Q(u, v) = \int_{u_0}^{u} K\,|\mathbf r_u \times \mathbf r_v|\,du'$（グリーンの公式。何度も囲む所は、その回数だけ数える）

use std::f64::consts::{PI, TAU};

use super::lines::poles;
use super::shape::{cross, dot, finite, length, plus, scaled, unit, Kind, Local, Shape, State, V3};

/// 曲線の点の数（8 の倍数。動かしている間は 1/4）
pub const SAMPLES: usize = 1920;

/// 曲線（位置の列）と、折れる所の番号
pub struct Track {
    pub states: Vec<State>,
    /// 角の点の番号（測地線の多角形だけ）。初めの点（0）も角
    pub corners: Vec<usize>,
}

/// 運んだ結果
#[derive(Clone, Debug)]
pub struct Carried {
    pub path: Vec<Local>,
    pub vectors: Vec<V3>,
    /// 進む向き（角では先の向き）
    pub ahead: Vec<V3>,
    /// 進んだ長さ
    pub gone: Vec<f64>,
    pub closed: Closed,
    /// 一周の角度のずれ（−π 〜 π。初めの向きから、法線のまわりに反時計回り）
    pub angle: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// 始点に戻らない
    No,
    /// 戻る
    Yes,
    /// 戻るが、裏返っている（メビウスの帯の一周）
    Reversed,
}

/// −π 〜 π に直す
pub fn wrapped(a: f64) -> f64 {
    a - TAU * (a / TAU).round()
}

/// 法線 a の接ベクトル v を、法線 b の接ベクトルへ（いちばん小さい回転）
fn turned(v: V3, a: V3, b: V3) -> V3 {
    let s = plus(a, 1.0, b);
    plus(v, -dot(v, b) / (1.0 + dot(a, b)), s)
}

/// 向き v から w への、n のまわりの角度
pub fn angle_between(v: V3, w: V3, n: V3) -> f64 {
    dot(cross(v, w), n).atan2(dot(v, w))
}

/// 曲線に沿って運ぶ。`start` は、進む向きから測った初めの角度
pub fn carry(shape: &Shape, track: &Track, start: f64) -> Result<Carried, String> {
    let found = shape.locals(&track.states);
    let missing = found.iter().filter(|l| l.is_none()).count();
    if found.len() < 9 || missing * 100 > found.len() || found.windows(2).any(|w| w[0].is_none() && w[1].is_none()) {
        return Err("曲線が、曲面の値の無い所か、法線が決まらない所を通ります（曲線の式と t の範囲を直してください）".into());
    }
    // 1 点だけ決まらない所（極を横切る）は、隣の法線で続ける
    let path: Vec<Local> = (0..found.len()).map(|k| found[k].or(if k > 0 { found[k - 1] } else { found[1] }).unwrap()).collect();
    if path.windows(2).any(|w| dot(w[0].n, w[1].n) < 0.0) {
        return Err("曲線の途中で、法線の向きが急に裏返ります（極・とがった所を通っています）".into());
    }
    let last = path.len() - 1;
    let mut gone = vec![0.0];
    for w in path.windows(2) {
        gone.push(gone[gone.len() - 1] + length(plus(w[1].p, -1.0, w[0].p)));
    }
    if !(gone[last] > 1e-9 * shape.size) {
        return Err("曲線が 1 点にとどまっています（t で動く式にしてください）".into());
    }
    let ahead: Vec<V3> = (0..=last).map(|k| forward(&path, &track.corners, k)).collect();
    let v0 = plus(scaled(ahead[0], start.cos()), start.sin(), cross(path[0].n, ahead[0]));
    let run = |step: usize| {
        let mut v = v0;
        let mut out = vec![v];
        for k in (step..=last).step_by(step) {
            v = turned(v, path[k - step].n, path[k].n);
            v = unit(plus(v, -dot(v, path[k].n), path[k].n)).unwrap_or(v);
            out.push(v);
        }
        out
    };
    let vectors = run(1);
    let closed = if length(plus(path[last].p, -1.0, path[0].p)) > 1e-6 * shape.size.max(1e-300) {
        Closed::No
    } else {
        match dot(path[last].n, path[0].n) {
            d if d > 0.999 => Closed::Yes,
            d if d < -0.999 => Closed::Reversed,
            _ => Closed::No,
        }
    };
    let angle = (closed == Closed::Yes).then(|| {
        let fine = angle_between(v0, vectors[last], path[0].n);
        if last % 2 != 0 {
            return fine;
        }
        let rough = angle_between(v0, *run(2).last().unwrap(), path[0].n);
        wrapped(fine + wrapped(fine - rough) / 3.0)
    });
    Ok(Carried { path, vectors, ahead, gone, closed, angle })
}

/// k 番目の点での進む向き（長さ 1。止まっている所は近くの動いた点から）
fn forward(path: &[Local], corners: &[usize], k: usize) -> V3 {
    let last = path.len() - 1;
    let from = path[k];
    let flat = |d: V3| unit(plus(d, -dot(d, from.n), from.n));
    // なめらかな所は両隣の差、角と両端は先（終わりは手前）
    if k > 0 && k < last && !corners.contains(&k) {
        if let Some(d) = flat(plus(path[k + 1].p, -1.0, path[k - 1].p)) {
            return d;
        }
    }
    // 端と角は片側の 3 点から（2 点の差だけだと、曲がる分の半歩だけ向きがずれる）
    let segment_end = corners.iter().copied().find(|c| *c > k).unwrap_or(last);
    if k + 2 <= segment_end {
        if let Some(d) = flat(leaving(path, k)) {
            return d;
        }
    } else if k == last && last >= 2 {
        if let Some(d) = flat(arriving(path, k)) {
            return d;
        }
    }
    let next = (k + 1..=last).find_map(|j| flat(plus(path[j].p, -1.0, from.p)));
    next.or_else(|| (0..k).rev().find_map(|j| flat(plus(from.p, -1.0, path[j].p)))).unwrap_or(from.e)
}

/// k 番目の点から先へ出る向き・k 番目の点に着く向き（片側の 3 点の 2 次の差分）
fn leaving(path: &[Local], k: usize) -> V3 {
    let d = |j: usize| plus(path[k + j].p, -1.0, path[k].p);
    plus(scaled(d(1), 4.0), -1.0, d(2))
}
fn arriving(path: &[Local], k: usize) -> V3 {
    let d = |j: usize| plus(path[k].p, -1.0, path[k - j].p);
    plus(scaled(d(1), 4.0), -1.0, d(2))
}

/// 囲んだ所の曲率の積分
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Inside {
    /// 囲んだ所を左に見て回るなら正の向きに数えた ∬K dA と、同じ数え方の面積。`tip` は、囲んだ端の点がとがっている（円すいの頂点）か
    Sum { curvature: f64, area: f64, tip: bool },
    /// 面の一部を囲んでいない（筒・ドーナツを一回りする曲線）
    Around,
    /// 求められない
    Unknown,
}

/// `coarse` なら（動かしている間）、曲線の点を 1/4・内側の点を半分にする
pub fn inside(shape: &Shape, track: &Track, coarse: bool) -> Inside {
    match &shape.kind {
        Kind::Param { .. } => inside_param(shape, &track.states, if coarse { (120, 16) } else { (480, 32) }),
        Kind::Implicit { .. } => inside_cone(shape, &track.states),
    }
}

/// ガウス・ルジャンドルの点と重み（−1 〜 1）
fn nodes(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let mut x = (PI * (k as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut slope = 1.0;
            for _ in 0..50 {
                let (mut a, mut b) = (1.0, x);
                for j in 2..=n {
                    (a, b) = (b, ((2 * j - 1) as f64 * x * b - (j - 1) as f64 * a) / j as f64);
                }
                slope = n as f64 * (x * b - a) / (x * x - 1.0);
                let d = b / slope;
                x -= d;
                if d.abs() < 1e-15 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * slope * slope))
        })
        .collect()
}

fn inside_param(shape: &Shape, all: &[State], (rows, depth): (usize, usize)) -> Inside {
    let Kind::Param { range, .. } = &shape.kind else { return Inside::Unknown };
    let every = ((all.len() - 1) / rows).max(1);
    if (all.len() - 1) % (2 * every) != 0 {
        return Inside::Unknown;
    }
    let s: Vec<State> = all.iter().step_by(every).copied().collect();
    let last = s.len() - 1;
    // 媒介変数の平面で、一周の間に範囲の幅の何倍ずれたか
    let turns = [0, 1].map(|k| (s[last][k] - s[0][k]) / (range[k].1 - range[k].0));
    if turns.iter().any(|t| (t - t.round()).abs() > 1e-6) {
        return Inside::Unknown;
    }
    let around = turns.map(|t| t.round() as i64);
    let middle = |k: usize| {
        let (lo, hi) = s.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        0.5 * (lo + hi)
    };
    // k: 内側の積分で動かす媒介変数。一周する向きと直交するほうを、1 点に集まる端から
    let (k, base, end) = match around {
        [0, 0] => (0, middle(0), false),
        [0, _] | [_, 0] => {
            let k = usize::from(around[0] != 0);
            let near = |high: bool| if high { range[k].1 } else { range[k].0 };
            let end = poles(shape).into_iter().filter(|p| p.0 == k).map(|p| near(p.1)).min_by(|a, b| (a - middle(k)).abs().total_cmp(&(b - middle(k)).abs()));
            match end {
                Some(e) => (k, e, true),
                None => return Inside::Around,
            }
        }
        _ => return Inside::Around,
    };
    let gl = nodes(depth);
    let at: Vec<State> = s
        .iter()
        .flat_map(|p| {
            gl.iter().map(move |(x, _)| {
                let mut q = *p;
                q[k] = base + 0.5 * (1.0 + x) * (p[k] - base);
                q
            })
        })
        .collect();
    let found = shape.locals(&at);
    let mut sums: Vec<[f64; 2]> = Vec::with_capacity(s.len());
    for (p, row) in s.iter().zip(found.chunks_exact(gl.len())) {
        let half = 0.5 * (p[k] - base);
        let mut q = [0.0; 2];
        for (l, (_, w)) in row.iter().zip(&gl) {
            match l {
                Some(l) => {
                    q[0] += w * half * l.gauss() * l.density();
                    q[1] += w * half * l.density();
                }
                // 曲線が端の点にいる・積分の幅が 0 の所は 0
                None if half.abs() <= 1e-9 * (range[k].1 - range[k].0).abs() => {}
                None => return Inside::Unknown,
            }
        }
        sums.push(q);
    }
    let o = 1 - k;
    let sign = if k == 0 { 1.0 } else { -1.0 };
    let walk = |step: usize| {
        let mut out = [0.0; 2];
        for j in (step..=last).step_by(step) {
            let d = s[j][o] - s[j - step][o];
            (0..2).for_each(|i| out[i] += 0.5 * sign * d * (sums[j][i] + sums[j - step][i]));
        }
        out
    };
    let (fine, rough) = (walk(1), walk(2));
    let [curvature, area] = [0, 1].map(|i| fine[i] + (fine[i] - rough[i]) / 3.0);
    if curvature.is_finite() && area.is_finite() { Inside::Sum { curvature, area, tip: end && sharp(shape, k, base) } } else { Inside::Unknown }
}

/// 範囲の端 `base` が集まる点がとがっているか: 近づいても、まわりの法線がそろわない
fn sharp(shape: &Shape, k: usize, base: f64) -> bool {
    let Kind::Param { range, .. } = &shape.kind else { return false };
    let (own, other) = (range[k], range[1 - k]);
    let inner = if (base - own.0).abs() < (base - own.1).abs() { 1.0 } else { -1.0 };
    let normals: Vec<V3> = (0..8)
        .filter_map(|j| {
            let mut s = [0.0; 3];
            s[k] = base + inner * 1e-3 * (own.1 - own.0);
            s[1 - k] = other.0 + (other.1 - other.0) * j as f64 / 8.0;
            shape.local(s).map(|l| l.n)
        })
        .collect();
    normals.iter().any(|n| dot(*n, normals[0]) < 0.99)
}

/// 陰関数の面: 曲線の真ん中から曲線までを、面の上へ寄せた三角形で埋める
fn inside_cone(shape: &Shape, all: &[State]) -> Inside {
    let mean = scaled(all[1..].iter().fold([0.0; 3], |a, p| plus(a, 1.0, *p)), 1.0 / (all.len() - 1) as f64);
    let reach = all.iter().map(|p| length(plus(*p, -1.0, mean))).fold(0.0, f64::max);
    // 真ん中が面からも曲線からも等しく遠い（大円）ときは、法線の側へ少しずらす
    let Some(first) = shape.local(all[0]) else { return Inside::Unknown };
    let turn = all.windows(2).fold([0.0; 3], |a, w| plus(a, 1.0, cross(plus(w[0], -1.0, mean), plus(w[1], -1.0, mean))));
    let Some(axis) = unit(turn) else { return Inside::Unknown };
    let side = if dot(axis, first.n) < 0.0 { -1.0 } else { 1.0 };
    let center = [0.0, 0.2, -0.2, 0.5, -0.5, 0.9, -0.9].iter().find_map(|k| {
        let at = shape.settle(plus(mean, k * side * reach, axis))?;
        (length(plus(at, -1.0, mean)) < 1.5 * reach).then_some(at)
    });
    let Some(center) = center else { return Inside::Unknown };
    let sum = |rings: usize, around: usize| -> Option<[f64; 2]> {
        let every = (all.len() - 1) / around;
        let mut before: Option<Vec<State>> = None;
        let mut rows: Vec<Vec<Local>> = vec![vec![shape.local(center)?; around + 1]];
        for r in 1..=rings {
            let s = r as f64 / rings as f64;
            let row: Vec<State> = (0..=around)
                .map(|j| {
                    let edge = all[j * every];
                    // 前の輪の点から外へ伸ばすと、面から離れにくい
                    let guess = match &before {
                        Some(b) => plus(b[j], 1.0 / (rings - r + 1) as f64, plus(edge, -1.0, b[j])),
                        None => plus(center, s, plus(edge, -1.0, center)),
                    };
                    shape.settle(guess)
                })
                .collect::<Option<_>>()?;
            rows.push(shape.locals(&row).into_iter().collect::<Option<_>>()?);
            before = Some(row);
        }
        let mut out = [0.0; 2];
        for w in rows.windows(2) {
            for j in 0..around {
                for t in [[w[0][j], w[1][j], w[1][j + 1]], [w[0][j], w[1][j + 1], w[0][j + 1]]] {
                    if dot(t[0].n, t[1].n) < 0.5 || dot(t[1].n, t[2].n) < 0.5 {
                        return None;
                    }
                    let n = plus(plus(t[0].n, 1.0, t[1].n), 1.0, t[2].n);
                    let twice = cross(plus(t[1].p, -1.0, t[0].p), plus(t[2].p, -1.0, t[0].p));
                    let area = 0.5 * length(twice) * dot(twice, n).signum();
                    out[0] += area * t.iter().map(Local::gauss).sum::<f64>() / 3.0;
                    out[1] += area;
                }
            }
        }
        Some(out)
    };
    if (all.len() - 1) % 240 != 0 {
        return Inside::Unknown;
    }
    match (sum(48, 240), sum(24, 120)) {
        (Some(fine), Some(rough)) => {
            let [curvature, area] = [0, 1].map(|i| fine[i] + (fine[i] - rough[i]) / 3.0);
            Inside::Sum { curvature, area, tip: false }
        }
        _ => Inside::Unknown,
    }
}

/// 角を順にまっすぐ（測地線で）結んだ、閉じた多角形
pub fn polygon(shape: &Shape, corners: &[State], samples: usize) -> Result<Track, String> {
    let ends: Vec<Local> = corners
        .iter()
        .enumerate()
        .map(|(k, s)| {
            shape.settle(*s).and_then(|s| shape.local(s)).ok_or(format!("角の {} 番目の点で、曲面の法線が決まりません（少しずらしてください）", k + 1))
        })
        .collect::<Result<_, _>>()?;
    let n = ends.len();
    // どの辺も 8 の倍数の歩数（全体で 480 か 240 の倍数）
    let per = (samples / n).div_ceil(480) * 480;
    let mut states = vec![ends[0].at];
    let mut marks = vec![0];
    for k in 0..n {
        let (a, b) = (&ends[k], &ends[(k + 1) % n]);
        let w = connect(shape, a, b).ok_or(format!("角の {} 番目と {} 番目を結ぶ測地線が見つかりません（角を近づけてください）", k + 1, (k + 1) % n + 1))?;
        let (line, _) = shape.geodesic(a, w, per).ok_or("測地線が、曲面の法線の決まらない所を通ります（角をずらしてください）")?;
        states.extend(line[1..].iter().map(|l| l.at));
        // 角の位置は、書いたとおりに（つながる向きの一周のずれは残す）
        marks.push(states.len() - 1);
    }
    marks.pop();
    Ok(Track { states, corners: marks })
}

/// 点 a から b へまっすぐ進む、初めの接ベクトル（長さ = 距離）。媒介変数の平面でまっすぐ結んだ途中の点を順に狙う
fn connect(shape: &Shape, a: &Local, b: &Local) -> Option<V3> {
    const PARTS: usize = 12;
    let aim = |s: f64| if s >= 1.0 { Some(*b) } else { shape.local(shape.settle(plus(a.at, s, plus(b.at, -1.0, a.at)))?) };
    let mut w: V3 = [0.0; 3];
    for j in 1..=PARTS {
        let s = j as f64 / PARTS as f64;
        let to = aim(s)?;
        w = if j == 1 {
            let d = plus(to.p, -1.0, a.p);
            plus(d, -dot(d, a.n), a.n)
        } else {
            scaled(w, j as f64 / (j - 1) as f64)
        };
        let far = length(plus(to.p, -1.0, a.p)).max(1e-12 * shape.size);
        let steps = if j == PARTS { 160 } else { 48 };
        let miss = |w: V3| -> Option<[f64; 2]> {
            let end = shape.geodesic(a, w, steps)?.0.pop()?;
            let d = plus(end.p, -1.0, to.p);
            finite(d).then(|| [dot(d, to.e), dot(d, to.g)])
        };
        let mut done = false;
        for _ in 0..20 {
            let r = miss(w)?;
            if r[0].hypot(r[1]) < 1e-10 * far {
                done = true;
                break;
            }
            let h = 1e-5 * length(w);
            let (p, q) = (miss(plus(w, h, a.e))?, miss(plus(w, h, a.g))?);
            let m = [[(p[0] - r[0]) / h, (q[0] - r[0]) / h], [(p[1] - r[1]) / h, (q[1] - r[1]) / h]];
            let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
            let (x, y) = ((m[1][1] * r[0] - m[0][1] * r[1]) / det, (m[0][0] * r[1] - m[1][0] * r[0]) / det);
            let far_step = x.hypot(y);
            if !far_step.is_finite() {
                return None;
            }
            let k = (0.5 * length(w) / far_step).min(1.0);
            w = plus(plus(w, -k * x, a.e), -k * y, a.g);
        }
        // 丸めの誤差で 10⁻¹⁰ まで届かなくても、見える大きさよりずっと近ければよい
        if !done && miss(w).is_none_or(|r| r[0].hypot(r[1]) > 1e-6 * far) {
            return None;
        }
    }
    Some(w)
}

/// 多角形の内角。`left` は、囲んだ所を左に見て回るか
pub fn interior(c: &Carried, corners: &[usize], left: bool) -> Vec<f64> {
    let last = c.path.len() - 1;
    corners
        .iter()
        .map(|&k| {
            let l = &c.path[k];
            let back = if k == 0 { last } else { k };
            let turn = angle_between(arriving(&c.path, back), leaving(&c.path, k), l.n);
            PI - if left { turn } else { -turn }
        })
        .collect()
}
