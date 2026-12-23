//! 直交化の段（文書 30 の DF4）: ベクトルを 1 本ずつ取り、前の向きへの射影を 1 つずつ引いていくのを ▶ で見せる。

use fieldnum::matrices::orthogonalize;

use crate::equation::{format_number, vector_text};
use crate::linalg::{independent_rows, Matrix};
use crate::scene::{Arrow, Frames, Label, Layer, Part, Role, Scene, Target, Track, P3};
use crate::views::Row;

/// 1 段のコマの数
const STEPS: usize = 12;
/// ⚙「最後に長さを 1 にする」
const UNIT: &str = "unit";

fn number(k: usize) -> String {
    (k + 1).to_string().chars().filter_map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10)? as usize)).collect()
}

fn size(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// 1 コマの絵: 今のベクトルの並び・引く射影（始まりと先）・相手の向きの直線・直角の印
struct Shot {
    time: f64,
    now: Vec<Vec<f64>>,
    part: [Vec<f64>; 2],
    along: [Vec<f64>; 2],
    corner: [Vec<f64>; 3],
    text: String,
}

/// 列を順に直交化する図
pub(super) fn row(row: &Row, m: &Matrix) -> Result<Scene, String> {
    let (n, count) = (m.rows, m.cols);
    let vs: Vec<Vec<f64>> = (0..count).map(|j| (0..n).map(|i| m.at(i, j)).collect()).collect();
    // 成分が有理数なら、1 次結合かどうかを正確に決める
    let zero = m.transpose().rationals().and_then(|q| independent_rows(&q.chunks(n).map(<[_]>::to_vec).collect::<Vec<_>>())).map(|keep| keep.into_iter().map(|k| !k).collect::<Vec<_>>());
    let (steps, left) = orthogonalize(&vs, zero.as_deref());
    let kept = left.iter().flatten().count();
    let unit = row.settings.on(UNIT, false);
    let mut out = Scene::new(format!("直交化（{count} 本 → 直交する {kept} 本{}）", if unit { "、長さ 1" } else { "" }));
    let result = |k: usize| -> Vec<f64> {
        let w = left[k].clone().unwrap_or_else(|| vec![0.0; n]);
        if unit && size(&w) > 0.0 { w.iter().map(|x| x / size(&w)).collect() } else { w }
    };
    out.note(left.iter().enumerate().filter(|(_, w)| w.is_some()).map(|(k, _)| format!("w{} = {}", number(k), vector_text(&result(k)))).collect::<Vec<_>>().join("、"));
    for (k, w) in left.iter().enumerate() {
        if w.is_none() {
            out.note(gone(k, &vs));
        }
    }
    let room = if row.flat { 2 } else { 3 };
    if n > room {
        out.note(format!("{n} 次元のベクトルなので、図は描けません{}", if n == 3 { "（3D 表示にすると描けます）" } else { "" }));
        return Ok(out);
    }
    if !row.draw {
        return Ok(out);
    }
    let at = |v: &[f64]| -> P3 { row.place(&[v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0)]) };
    let origin = vec![0.0; n];
    let still = || ([origin.clone(), origin.clone()], [origin.clone(), origin.clone()], [origin.clone(), origin.clone(), origin.clone()]);
    let mut now = vs.clone();
    let mut shots = Vec::new();
    let mut time = 0.0;
    let (part, along, corner) = still();
    shots.push(Shot { time, now: now.clone(), part, along, corner, text: "元の並び".into() });
    for k in 0..count {
        for s in steps.iter().filter(|s| s.k == k) {
            let c = s.part.iter().zip(&result_direction(&left, s.onto)).map(|(p, q)| p * q).sum::<f64>();
            let title = format!("v{} から w{} の向きの射影 {} を引く", number(k), number(s.onto), vector_text(&s.part));
            let q = result_direction(&left, s.onto);
            let far = 1.15 * vs.iter().map(|v| size(v)).fold(0.0, f64::max);
            for i in 1..=STEPS {
                let t = i as f64 / STEPS as f64;
                let w: Vec<f64> = s.before.iter().zip(&s.after).map(|(a, b)| a + (b - a) * t).collect();
                now[k] = w.clone();
                // 引く射影は、相手の直線の上の足から、動く先へ付いていく
                let foot: Vec<f64> = s.part.iter().map(|p| p * (1.0 - t)).collect();
                let e = 0.06 * far;
                let up = size(&s.after);
                let corner = if c.abs() > 1e-12 * far && up > 1e-12 * far {
                    let go = |a: f64, b: f64| foot.iter().zip(q.iter().zip(&s.after)).map(|(p, (q, r))| p + a * q + b * r / up).collect::<Vec<f64>>();
                    [go(-e * c.signum(), 0.0), go(-e * c.signum(), e), go(0.0, e)]
                } else {
                    [origin.clone(), origin.clone(), origin.clone()]
                };
                let last = i == STEPS && size(&w) <= 1e-12 * far;
                shots.push(Shot {
                    time: time + t,
                    now: now.clone(),
                    part: [origin.clone(), foot],
                    along: [q.iter().map(|x| -far * x).collect(), q.iter().map(|x| far * x).collect()],
                    corner,
                    text: if last { format!("{title} → 0 になる") } else { title.clone() },
                });
            }
            time += 1.0;
        }
        if unit && left[k].is_some() {
            let (a, b) = (now[k].clone(), result(k));
            for i in 1..=STEPS {
                let t = i as f64 / STEPS as f64;
                now[k] = a.iter().zip(&b).map(|(x, y)| x + (y - x) * t).collect();
                let (part, along, corner) = still();
                shots.push(Shot { time: time + t, now: now.clone(), part, along, corner, text: format!("w{} の長さ {} を 1 にする", number(k), format_number(size(&a))) });
            }
            time += 1.0;
        }
    }
    let (part, along, corner) = still();
    let done = if kept == count { "どの 2 本も直交している".to_string() } else { format!("直交する {kept} 本が残った") };
    shots.push(Shot { time: time + 0.001, now, part, along, corner, text: done });

    // 元の並びは薄い矢印のまま残し、動く矢印は層のコマで。押す前の絵は、終わりのコマ
    let faint: Vec<Arrow> = vs.iter().enumerate().map(|(k, v)| Arrow { role: Role::Faint, tone: k as u8 + 1, from: at(&origin), to: at(v), tag: format!("v{}", number(k)) }).collect();
    let end = shots.last().map(|s| s.now.clone()).unwrap_or_default();
    out.arrows = faint;
    out.arrows.extend(end.iter().enumerate().map(|(k, w)| Arrow { role: Role::Main, tone: k as u8 + 1, from: at(&origin), to: at(w), tag: if left[k].is_some() { format!("w{}", number(k)) } else { String::new() } }));
    out.arrows.push(Arrow { role: Role::Warn, tone: 0, from: at(&origin), to: at(&origin), tag: String::new() });
    let line = out.line(Layer::new(Role::Aux, &[at(&origin), at(&origin)]));
    let mark = out.line(Layer::new(Role::Aux, &[at(&origin); 3]));
    for (k, w) in left.iter().enumerate() {
        if w.is_none() {
            out.labels.push(Label { at: at(&origin), text: format!("w{} = 0", number(k)), role: Role::Warn });
        }
    }
    let flat = |all: &[Vec<f64>]| all.iter().flat_map(|v| at(v)).collect::<Vec<f64>>();
    let arrows = shots.iter().flat_map(|s| {
        let mut v: Vec<f64> = vs.iter().chain(&s.now).flat_map(|w| [at(&origin), at(w)]).flatten().collect();
        v.extend(flat(&s.part));
        v
    });
    let tracks = vec![
        Track { target: Target::Arrows, part: Part::All, data: arrows.collect() },
        Track { target: Target::Lines(line), part: Part::All, data: shots.iter().flat_map(|s| flat(&s.along)).collect() },
        Track { target: Target::Lines(mark), part: Part::All, data: shots.iter().flat_map(|s| flat(&s.corner)).collect() },
    ];
    out.frames = Some(Frames {
        name: "段".into(),
        times: shots.iter().map(|s| s.time).collect(),
        at: shots.len() - 1,
        tracks,
        texts: shots.into_iter().map(|s| s.text).collect(),
    });
    Ok(out)
}

/// `k` 番目の残ったベクトルの向き（長さ 1）
fn result_direction(left: &[Option<Vec<f64>>], k: usize) -> Vec<f64> {
    let Some(w) = &left[k] else { return Vec::new() };
    let s = size(w);
    w.iter().map(|x| x / s).collect()
}

/// 0 になったベクトルの説明
fn gone(k: usize, vs: &[Vec<f64>]) -> String {
    if size(&vs[k]) == 0.0 {
        return format!("v{} は 0 ベクトルなので除きます", number(k));
    }
    let before: Vec<String> = (0..k).map(|j| format!("v{}", number(j))).collect();
    format!("v{} は射影を引くと 0 になる（{} の 1 次結合）", number(k), before.join(", "))
}
