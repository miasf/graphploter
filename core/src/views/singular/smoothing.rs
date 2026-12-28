//! ほどき: 特異点のある $f=0$ と並べた $f=\delta$ の、特異点のまわりのつながり方の変化と、消える輪の長さ。
//!
//! - 平面の曲線で、2 次の部分の階数が 1 以上なら、分裂の補題で $\pm v^2\pm u^{k+1}=\delta$ と同じつながり方になる（$\delta$ が小さいとき）
//! - 曲面の 2 次の部分が退化しない点では、$p$ 個の正・$q$ 個の負の平方の和になり、$\delta>0$ では $p-1$ 次元、$\delta<0$ では $q-1$ 次元の球面が消える
//! - 輪の長さ: 平面では曲線 $f=\delta$ の輪を実際にたどる。曲面の首の輪は、2 次の部分だけの式（$x^2+y^2-z^2$ など）ならちょうどその楕円、
//!   ほかは 2 次の部分で測った近似
//!
//! 文は $\delta$ の符号によらず 1 行で、絵は首の輪の線だけ

use super::germ::{Cx, Germ, Local};
use super::words::{decimal, point};
use super::zeros::{zeros, Zeros};
use crate::exact::mpoly::MPoly;
use crate::scene::{Layer, Role, Scene, P3};
use crate::views::Row;

/// 対称な行列（3 × 3 まで）の固有値と固有ベクトル（ヤコビ法）
fn axes(mut a: Vec<Vec<f64>>) -> Vec<(f64, Vec<f64>)> {
    let n = a.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for _ in 0..60 {
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let t = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
                let (s, c) = t.sin_cos();
                for k in 0..n {
                    let (x, y) = (a[k][p], a[k][q]);
                    (a[k][p], a[k][q]) = (c * x - s * y, s * x + c * y);
                    let (x, y) = (v[k][p], v[k][q]);
                    (v[k][p], v[k][q]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..n {
                    let (x, y) = (a[p][k], a[q][k]);
                    (a[p][k], a[q][k]) = (c * x - s * y, s * x + c * y);
                }
            }
        }
    }
    (0..n).map(|k| (a[k][k], (0..n).map(|i| v[i][k]).collect())).collect()
}

/// 楕円の周の長さ（算術幾何平均）
fn ellipse(a: f64, b: f64) -> f64 {
    let (mut x, mut y) = (a.max(b), a.min(b));
    let (mut sum, mut power) = (0.5 * (x * x - y * y), 1.0);
    for _ in 0..40 {
        let c = 0.5 * (x - y);
        sum += power * c * c;
        power *= 2.0;
        (x, y) = (0.5 * (x + y), (x * y).sqrt());
        if c == 0.0 {
            break;
        }
    }
    let m = a.max(b);
    std::f64::consts::TAU / x * (m * m - sum)
}

/// 値と勾配（点からのずれ）
fn value(f: &Local, at: &[f64]) -> (f64, Vec<f64>) {
    let (mut v, mut g) = (0.0, vec![0.0; at.len()]);
    for (e, c) in f {
        let c = c.approx().0;
        v += c * e.iter().zip(at).map(|(k, x)| x.powi(*k as i32)).product::<f64>();
        for k in (0..at.len()).filter(|k| e[*k] > 0) {
            g[k] += c * f64::from(e[k]) * e.iter().zip(at).enumerate().map(|(j, (m, x))| x.powi(*m as i32 - i32::from(j == k))).product::<f64>();
        }
    }
    (v, g)
}

/// 曲線 f = δ の、点を囲む輪の長さ
fn traced(f: &Local, delta: f64) -> Option<f64> {
    // 横の向きの半直線で、いちばん近い点
    let top = f.keys().map(|e| e[0]).max()? as usize;
    let mut c = vec![0.0; top + 1];
    for (e, v) in f.iter().filter(|(e, _)| e[1] == 0) {
        c[e[0] as usize] = v.approx().0;
    }
    c[0] = -delta;
    let start = crate::groebner::real_roots(&c).into_iter().filter(|t| *t > 0.0).fold(f64::INFINITY, f64::min);
    if !start.is_finite() {
        return None;
    }
    let of = |p: [f64; 2]| {
        let (v, g) = value(f, &p);
        (v - delta, [g[0], g[1]])
    };
    let job = crate::timing::job();
    let (length, path) = fieldnum::links::ring(&of, [start, 0.0], 0.01 * start, 1e4 * start, &|| job.out_of_time())?;
    // 点のまわりを 1 回まわるか
    let turns: f64 = (0..path.len())
        .map(|k| {
            let (a, b) = (path[k], path[(k + 1) % path.len()]);
            (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])
        })
        .sum();
    ((turns.abs() - std::f64::consts::TAU).abs() < 0.1).then_some(length)
}

/// 特異点 1 つのほどけ方の文。首の輪があれば、その点の列も
fn change(f: &Local, g: &Germ, at: &[Cx], delta: f64) -> (String, Option<Vec<Vec<f64>>>) {
    let n = at.len();
    let odd = |k: u32| k % 2 == 1;
    if n == 2 {
        let Some(chain) = g.chain.as_ref().filter(|_| g.order == 2) else {
            return (format!("いちばん低い次数が {} なので、つながり方の変化はここでは決めていません", g.order), None);
        };
        let k = chain.k;
        let loops = format!("複素数まで広げると、消える輪は {k} 本");
        // 2 つの平方の符号: k = 1 なら 2 次の部分、ほかは残りの 1 変数の式
        let (up, down) = if k == 1 { g.signs } else { (g.signs.0 + usize::from(chain.sign > 0), g.signs.1 + usize::from(chain.sign < 0)) };
        if !odd(k) {
            return (format!("f = 0 では尖っている。δ ≠ 0 では尖りが丸まって、なめらかな 1 本の枝になる（実の輪は、できも消えもしない）。{loops}"), None);
        }
        if up == 1 && down == 1 {
            let meet = if k == 1 { "2 本の枝が交わっている" } else { "2 本の枝が接している" };
            return (format!("f = 0 では {meet}。δ ≠ 0 では離れた 2 本の枝になり、δ の符号でつながる相手が替わる（実の輪は、できも消えもしない）。{loops}"), None);
        }
        let side = if up == 2 { "δ > 0" } else { "δ < 0" };
        let now = if delta == 0.0 {
            "今は δ = 0 で、輪の長さ 0（1 点）".into()
        } else if (delta > 0.0) == (up == 2) {
            match traced(f, delta) {
                Some(l) => format!("今の輪の長さは ≈{}", decimal(l)),
                None => "今の δ では、この点だけを囲む輪にはなっていません（δ が大きい）".into(),
            }
        } else {
            "今の δ では、この点の近くに実の点は無い".into()
        };
        return (format!("f = 0 では孤立点。{side} で小さな輪 1 本になり、δ → 0 で点に消える。{now}。{loops}"), None);
    }
    if g.rank < n {
        return (format!("2 次の部分の階数が {} で退化しているので、つながり方の変化はここでは決めていません", g.rank), None);
    }
    let (p, q) = g.signs;
    // 2 次の部分の行列と、向きのそろった軸
    let h: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let mut e = vec![0u32; n];
                    e[i] += 1;
                    e[j] += 1;
                    f.get(&e).map_or(0.0, |c| c.approx().0) * if i == j { 1.0 } else { 0.5 }
                })
                .collect()
        })
        .collect();
    let axes = axes(h);
    let whole = f.keys().all(|e| e.iter().sum::<u32>() == 2);
    let about = if whole { "" } else { "（2 次の部分で測った近似）" };
    let near = |positive: bool| -> Vec<(f64, Vec<f64>)> { axes.iter().filter(|(l, _)| (*l > 0.0) == positive).map(|(l, v)| ((delta / l).abs().sqrt(), v.clone())).collect() };
    let origin: Vec<f64> = at.iter().map(|c| c.approx().0).collect();
    if p == n || q == n {
        let side = if p == n { "δ > 0" } else { "δ < 0" };
        let now = if delta == 0.0 {
            "今は δ = 0 で 1 点".into()
        } else if (delta > 0.0) == (p == n) {
            let r: Vec<String> = near(p == n).iter().map(|(r, _)| decimal(*r)).collect();
            format!("今の半径は 3 つの軸の向きに ≈{}{about}", r.join(", "))
        } else {
            "今の δ では、この点の近くに実の点は無い".into()
        };
        return (format!("f = 0 では孤立点。{side} で小さな球面になり、δ → 0 で点に消える。{now}"), None);
    }
    // 平方が 2 つの側で首の輪、1 つの側で 2 枚
    let neck = p == 2;
    let (one, two) = if neck { ("δ > 0", "δ < 0") } else { ("δ < 0", "δ > 0") };
    let mut ring = None;
    let now = if delta == 0.0 {
        "今は δ = 0 で、首の輪の長さ 0（円錐の先）".into()
    } else if (delta > 0.0) == neck {
        let a = near(neck);
        ring = Some((0..=120).map(|k| {
            let (s, c) = (std::f64::consts::TAU * k as f64 / 120.0).sin_cos();
            (0..n).map(|i| origin[i] + a[0].0 * c * a[0].1[i] + a[1].0 * s * a[1].1[i]).collect()
        }).collect());
        format!("今の首の輪の長さは ≈{}{about}", decimal(ellipse(a[0].0, a[1].0)))
    } else {
        let a = near(!neck);
        format!("今は 2 枚で、いちばん近い所の間は ≈{}{about}", decimal(2.0 * a[0].0))
    };
    (format!("f = 0 では円錐の先でつながっている。{one} では首でつながった 1 枚で、首の輪が δ → 0 で点に消える。{two} では 2 枚に離れる。{now}"), ring)
}

/// 行 $F=0$ が、並べた行 $G=0$ を定数だけずらした $G=\delta$ なら、その $\delta$
pub(super) fn shift(f: &MPoly, g: &MPoly) -> Option<f64> {
    let (e, c) = g.t.iter().next_back()?;
    if e.iter().all(|k| *k == 0) {
        return None;
    }
    let k = f.t.get(e)?.clone() / c;
    // F = k (G − δ)
    let gap = g.sub(&f.scale(&(crate::exact::num::Rat::ONE / k))).ok()?.as_constant()?;
    Some(gap.to_f64().value())
}

/// 並べた行 `g` = 0 の特異点のほどけ。特異点が無ければ None（スライダーを動かしても、行の数は変わらない）
pub(super) fn scene(row: &Row, g: &MPoly, delta: f64) -> Option<Scene> {
    let n = g.n;
    let mut s = Scene::default();
    match super::singular_zeros(g, true) {
        Zeros::Points(p) if p.is_empty() => return None,
        Zeros::Points(points) => {
            let mut told = Vec::new();
            for at in &points {
                let f = super::germ::moved(g, at);
                let isolated = matches!(zeros(&super::system(g), n, false), Zeros::Points(_) | Zeros::Unknown);
                let Some(germ) = super::germ::germ(&f, n, isolated) else { continue };
                let (text, ring) = change(&f, &germ, at, delta);
                told.push(format!("{} — {text}", point(at)));
                if let Some(ring) = ring {
                    let p: Vec<P3> = ring.iter().map(|q| row.place(q)).collect();
                    s.line(Layer::new(Role::Result, &p).named("消える輪"));
                }
            }
            s.note(format!("並べた行 f = 0 の特異点のほどけ（この行は f = δ、今の δ = {}）: {}", decimal(delta), told.join(" ／ ")));
        }
        Zeros::Many(..) => s.note(format!("並べた行 f = 0 の特異点は孤立していないので、ほどけ方は決めていません（この行は f = δ、今の δ = {}）", decimal(delta))),
        Zeros::Near(_) | Zeros::Unknown => s.note(format!("並べた行 f = 0 の特異点を厳密に書けないので、ほどけ方は決めていません（この行は f = δ、今の δ = {}）", decimal(delta))),
    }
    Some(s)
}
