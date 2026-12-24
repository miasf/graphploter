//! 掃き出しの図（文書 37 の LN3）。▶ で 1 手ずつ動く。
//!
//! - 連立方程式（右に $\mathbf b$ がある）: 行 1 つが直線（2 つの未知数）・平面（3 つ）。行の操作で線・面は動くが、全部が交わる所（解）は動かない。
//!   入れ替えは、2 本を交わりのまわりに回して入れ替える
//! - 行列だけ: 行を矢印にし、行が張る平行四辺形・平行六面体を塗る（行を足してもゆがむだけで大きさは同じ、$c$ 倍すれば $c$ 倍、入れ替えは裏返る）
//!
//! 消えた行（$0=0$）は描かない。矛盾した行（$0=5$）は、描ける線が無いことを段の文に書く

use super::plan::{circled, Kind, Plan, Problem, Right};
use crate::scene::{Arrow, Frames, Label, Layer, Part, Role, Scene, Target, Track, P3};
use crate::views::Row;

/// 1 手のコマの数
const STEPS: usize = 12;
const GONE: P3 = [f64::NAN; 3];

/// 0 とみなす大きさ（描く線を決めるだけ）
const TINY: f64 = 1e-12;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// k 手目の途中（t は 0〜1）の行
fn between(p: &Problem, plan: &Plan, k: usize, t: f64) -> Vec<Vec<f64>> {
    let mut rows: Vec<Vec<f64>> = plan.board(k).value.chunks(p.cols).map(<[f64]>::to_vec).collect();
    if t == 0.0 {
        return rows;
    }
    if t == 1.0 {
        return plan.board(k + 1).value.chunks(p.cols).map(<[f64]>::to_vec).collect();
    }
    let mix = |a: &[f64], x: f64, b: &[f64], y: f64| a.iter().zip(b).map(|(a, b)| x * a + y * b).collect::<Vec<f64>>();
    match plan.moves[k].kind {
        Kind::Add { to, from, c } => rows[to] = mix(&rows[to], 1.0, &rows[from], t * c),
        Kind::Scale(i, c) => {
            // 直線・平面は c 倍しても同じ
            let c = if p.right == Right::Vector { 1.0 } else { 1.0 + (c - 1.0) * t };
            rows[i].iter_mut().for_each(|v| *v *= c);
        }
        Kind::Swap(i, j) => {
            let (a, b) = (rows[i].clone(), rows[j].clone());
            if p.right == Right::Vector {
                // どの途中でも 2 本は違う線で、交わりを通る（終わりの −1 倍は同じ線）
                let size = |v: &[f64]| dot(&v[..p.lead], &v[..p.lead]).sqrt();
                let (s, u) = (size(&a), size(&b));
                if s < TINY || u < TINY {
                    return if t < 0.5 { rows } else { between(p, plan, k, 1.0) };
                }
                // 向きのそろった方へ回す（近い方の角）
                let turn = std::f64::consts::FRAC_PI_2 * t;
                let sign = if dot(&a[..p.lead], &b[..p.lead]) < 0.0 { -1.0 } else { 1.0 };
                rows[i] = mix(&a, turn.cos() / s, &b, sign * turn.sin() / u);
                rows[j] = mix(&b, turn.cos() / u, &a, -sign * turn.sin() / s);
            } else {
                rows[i] = mix(&a, 1.0 - t, &b, t);
                rows[j] = mix(&b, 1.0 - t, &a, t);
            }
        }
    }
    rows
}

/// 表示範囲の箱（座標ごとの下端・上端）
fn view(row: &Row) -> [[f64; 2]; 3] {
    let v = &row.view;
    // 2D の表示では [横, 縦] だけを使う
    [[v[0], v[1]], [v[2], v[3]], [v[4], v[5]]]
}

/// 直線 $n\cdot p=c$ の、箱の中の線分
fn segment(row: &Row, r: &[f64]) -> [P3; 2] {
    let (n, c) = (&r[..2], r[2]);
    let size = dot(n, n);
    if size.sqrt() < TINY {
        return [GONE; 2];
    }
    let b = view(row);
    // 箱の真ん中にいちばん近い点から、両側へ（はみ出す分は少しだけ）
    let mid = [(b[0][0] + b[0][1]) / 2.0, (b[1][0] + b[1][1]) / 2.0];
    let s = (c - dot(n, &mid)) / size;
    let (p, d) = ([mid[0] + s * n[0], mid[1] + s * n[1]], [-n[1], n[0]]);
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for k in 0..2 {
        if d[k].abs() < TINY * size.sqrt() {
            if p[k] < b[k][0] || p[k] > b[k][1] {
                return [GONE; 2];
            }
            continue;
        }
        let (x, y) = ((b[k][0] - p[k]) / d[k], (b[k][1] - p[k]) / d[k]);
        (lo, hi) = (lo.max(x.min(y)), hi.min(x.max(y)));
    }
    if lo >= hi {
        return [GONE; 2];
    }
    [lo, hi].map(|t| row.place(&[p[0] + t * d[0], p[1] + t * d[1], 0.0]))
}

/// 平面 $n\cdot p=c$ と箱の交わりの多角形（6 点。足りない分は終わりの点をくり返す）
fn polygon(row: &Row, r: &[f64]) -> [P3; 6] {
    let (n, c) = (&r[..3], r[3]);
    let size = dot(n, n).sqrt();
    if size < TINY {
        return [GONE; 6];
    }
    let b = view(row);
    let corner = |k: usize| [b[0][k & 1], b[1][k >> 1 & 1], b[2][k >> 2 & 1]];
    let mut found: Vec<[f64; 3]> = Vec::new();
    for a in 0..8usize {
        for axis in 0..3 {
            if a >> axis & 1 == 1 {
                continue;
            }
            let (p, q) = (corner(a), corner(a | 1 << axis));
            let (x, y) = (dot(n, &p) - c, dot(n, &q) - c);
            if x * y > 0.0 || x == y {
                continue;
            }
            let t = x / (x - y);
            let hit = [0, 1, 2].map(|k| p[k] + t * (q[k] - p[k]));
            let near = |o: &[f64; 3]| (0..3).all(|k| (o[k] - hit[k]).abs() <= 1e-9 * (b[k][1] - b[k][0]));
            if !found.iter().any(near) {
                found.push(hit);
            }
        }
    }
    if found.len() < 3 {
        return [GONE; 6];
    }
    // 面の中の 2 つの向きで、まわりの順に並べる
    let mid = [0, 1, 2].map(|k| found.iter().map(|p| p[k]).sum::<f64>() / found.len() as f64);
    let u = [0, 1, 2].map(|k| found[0][k] - mid[k]);
    let w = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]].map(|v| v / size);
    let angle = |p: &[f64; 3]| { let d = [0, 1, 2].map(|k| p[k] - mid[k]); dot(&d, &w).atan2(dot(&d, &u)) };
    found.sort_by(|p, q| angle(p).total_cmp(&angle(q)));
    let last = found[found.len() - 1];
    std::array::from_fn(|k| row.place(found.get(k).unwrap_or(&last)))
}

/// コマの並び: (時刻, 手の番号, 途中の割合)
fn clock(plan: &Plan) -> Vec<(f64, usize, f64)> {
    let mut out = vec![(0.0, 0, 0.0)];
    if plan.moves.is_empty() {
        // 手が無くても ▶ の棒は残す（スライダーを動かしている間に、下の行が動かないように）
        out.push((1.0, 0, 0.0));
    }
    for k in 0..plan.moves.len() {
        out.extend((1..=STEPS).map(|i| { let t = i as f64 / STEPS as f64; (k as f64 + t, k, t) }));
    }
    out
}

/// 段の文
fn told(p: &Problem, plan: &Plan, k: usize) -> String {
    let m = &plan.moves[k];
    let gone = match (m.kind, p.right) {
        (Kind::Add { to, .. }, Right::Vector) => {
            let r = &plan.board(k + 1).value[to * p.cols..(to + 1) * p.cols];
            let text = &plan.board(k + 1).text[(to + 1) * p.cols - 1];
            if r[..p.lead].iter().any(|v| *v != 0.0) { None } else if r[p.lead] == 0.0 { Some("（0 = 0。いらない式）".to_string()) } else { Some(format!("（0 = {text}。矛盾）")) }
        }
        _ => None,
    };
    // 1 行に収める（det の倍率は、下の表にもある）
    if let Some(gone) = gone {
        return format!("{} 手目 {}{gone}", k + 1, m.say);
    }
    let square = p.lead == p.rows;
    let det = match m.kind {
        _ if !square => String::new(),
        Kind::Add { .. } => "（det は変わらない）".into(),
        Kind::Swap(..) => "（det は −1 倍）".into(),
        Kind::Scale(..) => format!("（det は {} 倍）", m.factor),
    };
    format!("{} 手目 {}{det}", k + 1, m.say)
}

/// 図の全部（種類の文と注は、もう入っている）
pub(super) fn draw(row: &Row, p: &Problem, plan: &Plan, out: &mut Scene) {
    let clock = clock(plan);
    let at = row.settings.number(super::plan::AT, 0.0).max(0.0) as usize;
    let texts: Vec<String> = clock
        .iter()
        .map(|&(t, k, _)| match t {
            _ if plan.moves.is_empty() => "はじめから、もう終わっている形".into(),
            0.0 => "はじめの行列".into(),
            _ => told(p, plan, k),
        })
        .collect();
    let mut frames = Frames { name: "手".into(), times: clock.iter().map(|c| c.0).collect(), at: (at * STEPS).min(clock.len() - 1), tracks: Vec::new(), texts };
    let room = if row.flat { 2 } else { 3 };
    let shapes: Vec<Vec<Vec<f64>>> = clock.iter().map(|&(_, k, t)| between(p, plan, k, t)).collect();
    let drawn = match (p.right, p.lead) {
        (Right::Vector, 2) => lines(row, &shapes, &mut frames, out),
        (Right::Vector, 3) if room == 3 => planes(row, &shapes, &mut frames, out),
        (Right::Nothing | Right::Identity, n @ (2 | 3)) if n <= room && p.rows <= 6 => arrows(row, p, plan, &shapes, &mut frames, out),
        _ => false,
    };
    if drawn {
        solution(row, p, plan, out);
    } else if matches!(p.right, Right::Vector) || p.lead > 1 {
        out.note(match p.lead {
            3 if row.flat => "3 つの未知数の図は、3D 表示にすると描けます（手順の表は使えます）".to_string(),
            n if n > 3 => format!("{n} 次元なので図は描けません（手順の表は使えます）"),
            _ => String::new(),
        });
        out.notes.retain(|n| !n.is_empty());
    }
    if frames.times.len() > 1 {
        out.frames = Some(frames);
    }
}

fn lines(row: &Row, shapes: &[Vec<Vec<f64>>], frames: &mut Frames, out: &mut Scene) -> bool {
    let count = shapes[0].len();
    for i in 0..count {
        let all: Vec<[P3; 2]> = shapes.iter().map(|s| segment(row, &s[i])).collect();
        let k = out.line(Layer::new(Role::Main, &all[frames.at]).tone(i as u8 + 1).named(&circled(i)));
        frames.tracks.push(Track { target: Target::Lines(k), part: Part::All, data: all.iter().flatten().flatten().copied().collect() });
    }
    true
}

fn planes(row: &Row, shapes: &[Vec<Vec<f64>>], frames: &mut Frames, out: &mut Scene) -> bool {
    let count = shapes[0].len();
    for i in 0..count {
        let all: Vec<[P3; 6]> = shapes.iter().map(|s| polygon(row, &s[i])).collect();
        // 面が無いとき（消えた行・箱の外）は、つぶれた三角形
        let b = view(row);
        let mid = row.place(&[0, 1, 2].map(|k| (b[k][0] + b[k][1]) / 2.0));
        let fan = |p: &[P3; 6]| (1..5).flat_map(|k| if p[0][0].is_nan() { [mid; 3] } else { [p[0], p[k], p[k + 1]] }).collect::<Vec<P3>>();
        let edge = |p: &[P3; 6]| p.iter().copied().chain([p[0]]).collect::<Vec<P3>>();
        let k = out.fill(Layer::new(Role::Main, &fan(&all[frames.at])).tone(i as u8 + 1).named(&circled(i)).sheets(count));
        frames.tracks.push(Track { target: Target::Fills(k), part: Part::All, data: all.iter().flat_map(fan).flatten().collect() });
        let k = out.line(Layer::new(Role::Aux, &edge(&all[frames.at])).tone(i as u8 + 1));
        frames.tracks.push(Track { target: Target::Lines(k), part: Part::All, data: all.iter().flat_map(edge).flatten().collect() });
    }
    true
}

/// 行の矢印と、張る平行四辺形・平行六面体
fn arrows(row: &Row, p: &Problem, plan: &Plan, shapes: &[Vec<Vec<f64>>], frames: &mut Frames, out: &mut Scene) -> bool {
    let n = p.lead;
    let place = |v: &[f64]| row.place(&[v[0], v[1], v.get(2).copied().unwrap_or(0.0)]);
    let zero = place(&[0.0; 3]);
    if p.rows == n {
        // 行 i, j の面（六面体は、もう 1 本だけずらした面も）
        let faces = |s: &Vec<Vec<f64>>| -> Vec<P3> {
            let sum = |ks: &[usize]| place(&(0..n).map(|c| ks.iter().map(|&k| s[k][c]).sum()).collect::<Vec<f64>>());
            let quad = |i: usize, j: usize, up: &[usize]| {
                let go = |ks: &[usize]| sum(&[ks, up].concat());
                let q = [go(&[]), go(&[i]), go(&[i, j]), go(&[j])];
                [q[0], q[1], q[2], q[0], q[2], q[3]]
            };
            if n == 2 {
                quad(0, 1, &[]).to_vec()
            } else {
                [(0, 1, 2), (1, 2, 0), (2, 0, 1)].iter().flat_map(|&(i, j, k)| quad(i, j, &[]).into_iter().chain(quad(i, j, &[k]))).collect()
            }
        };
        let k = out.fill(Layer::new(Role::Aux, &faces(&shapes[frames.at])));
        frames.tracks.push(Track { target: Target::Fills(k), part: Part::All, data: shapes.iter().flat_map(faces).flatten().collect() });
        if let Some(d) = &plan.det {
            out.note(format!("塗った{}の{}（向きつき）が det。はじめは {d}", if n == 2 { "平行四辺形" } else { "平行六面体" }, if n == 2 { "面積" } else { "体積" }));
        }
    }
    out.arrows = shapes[frames.at].iter().enumerate().map(|(i, r)| Arrow { role: Role::Main, tone: i as u8 + 1, from: zero, to: place(r), tag: circled(i) }).collect();
    frames.tracks.push(Track { target: Target::Arrows, part: Part::All, data: shapes.iter().flat_map(|s| s.iter().flat_map(|r| [zero, place(r)])).flatten().collect() });
    true
}

/// 解（動かない所）
fn solution(row: &Row, p: &Problem, plan: &Plan, out: &mut Scene) {
    let Some((x, kernel)) = &plan.answer else { return };
    let place = |v: &[f64]| row.place(&[v[0], v[1], v.get(2).copied().unwrap_or(0.0)]);
    match kernel.as_slice() {
        [] => {
            let at = place(x);
            out.point(Layer::new(Role::Result, &[at]).named("解"));
            out.labels.push(Label { at, text: format!("解 {}", plan.place), role: Role::Result });
        }
        [d] if p.lead == 3 => {
            let reach = 2.0 * (0..3).map(|k| row.view[2 * k + 1] - row.view[2 * k]).fold(0.0, f64::max) / dot(d, d).sqrt();
            let b = view(row);
            // 箱の中だけ
            let mid = [0, 1, 2].map(|k| (b[k][0] + b[k][1]) / 2.0);
            let s = dot(&[0, 1, 2].map(|k| mid[k] - x[k]), d) / dot(d, d);
            let (mut lo, mut hi) = (s - reach, s + reach);
            for k in 0..3 {
                if d[k].abs() > TINY {
                    let (u, v) = ((b[k][0] - x[k]) / d[k], (b[k][1] - x[k]) / d[k]);
                    (lo, hi) = (lo.max(u.min(v)), hi.min(u.max(v)));
                }
            }
            if lo < hi {
                let go = |t: f64| place(&[0, 1, 2].map(|k| x[k] + t * d[k]));
                out.line(Layer::new(Role::Result, &[go(lo), go(hi)]).named("解の全部"));
            }
        }
        _ => {}
    }
}
