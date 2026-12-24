//! 分解の図（文書 37 の LN6）: 行列を「1 段ずつの動き」に分けて見せる。
//!
//! - 特異値分解 $A=U\Sigma V^{\mathsf T}$: 単位円 → 回す（$V^{\mathsf T}$）→ 軸の向きに伸ばす（$\Sigma$）→ 回す（$U$）
//! - 極分解 $A=QS$: 単位円 → 直角に交わる向きに伸ばす（$S$）→ 回す（$Q$）
//! - QR 分解: 列を直交化する段（[`crate::views::subspaces::stages`]）
//!
//! 図は 2×2（2D・3D 表示）と 3×3（3D 表示）。ほかの大きさは、分けた行列だけを説明に書く

use super::values::{Grid, Op, Task};
use crate::equation::format_number;
use crate::linalg::Matrix;
use crate::parser::Expr;
use crate::scene::{Arrow, Frames, Layer, Part, Role, Scene, Target, Track, P3};
use crate::views::Row;

/// 1 段のコマの数と、円の点の数
const STEPS: usize = 16;
const POINTS: usize = 96;

/// 行列の成分の文
fn text(m: &Matrix) -> String {
    let line = |i: usize| (0..m.cols).map(|j| format_number(m.at(i, j))).collect::<Vec<_>>().join(", ");
    format!("({})", (0..m.rows).map(line).collect::<Vec<_>>().join(" ; "))
}

fn shown(name: &str) -> String {
    crate::expand::split_subscript(name).map_or_else(|| if name == "Sigma" { "Σ".into() } else { name.to_string() }, |(h, d)| format!("{h}{d}"))
}

fn matrix(row: &Row, g: &Grid<Expr>) -> Option<Matrix> {
    Matrix::from_items(g.rows, g.cols, &g.a, row.params)
}

pub(super) fn row(row: &Row, op: Op, names: &[String], task: &Task<Expr>, grids: &[Grid<Expr>]) -> Result<Scene, String> {
    let name = |k: usize| names.get(k).map_or_else(|| shown(op.parts()[k][0]), |n| shown(n));
    let numbers: Option<Vec<Matrix>> = grids.iter().map(|g| matrix(row, g)).collect();
    let mut out = Scene::new(op.title());
    let Some(parts) = numbers else {
        out.note("成分に座標か複素数があるので、図は描きません");
        return Ok(out);
    };
    let a = matrix(row, &task.a);
    if op == Op::Qr {
        if let Some(a) = &a {
            let mut s = crate::views::subspaces::stages(row, a)?;
            s.kind = op.title().into();
            s.notes.clear();
            out = s;
        }
    }
    out.note(parts.iter().enumerate().map(|(k, m)| format!("{} = {}", name(k), text(m))).collect::<Vec<_>>().join("、"));
    if op == Op::Qr || !row.draw {
        return Ok(out);
    }
    let n = task.a.cols;
    if task.a.rows != n || n > if row.flat { 2 } else { 3 } || n < 2 {
        out.note(if n == 3 && task.a.rows == 3 { "3D 表示にすると、段の図を描けます" } else { "段の図は、2×2 と 3×3 の行列だけ描きます" });
        return Ok(out);
    }
    let mut parts = parts;
    if op == Op::Svd && determinant(&parts[2]) < 0.0 {
        // V が鏡映（裏返し）なら、U と V の終わりの列の符号を一緒に変えると、積は同じまま V が回転になる（平面の中で回して見せられる）
        for m in [0, 2] {
            (0..n).for_each(|i| parts[m].a[i * n + n - 1] *= -1.0);
        }
    }
    let word = |m: &Matrix| if determinant(m) < 0.0 { "裏返して回す" } else { "回す" };
    let stages: Vec<(Matrix, String)> = if op == Op::Svd {
        vec![
            (parts[2].transpose(), format!("1. {}ᵀ で回す（向きだけが変わる）", name(2))),
            (parts[1].clone(), format!("2. {} で軸の向きに伸ばす（{} 倍）", name(1), (0..n).map(|k| format_number(parts[1].at(k, k))).collect::<Vec<_>>().join(" 倍と "))),
            (parts[0].clone(), format!("3. {} で{} → A の行き先", name(0), word(&parts[0]))),
        ]
    } else {
        vec![
            (parts[1].clone(), format!("1. {} で、直角に交わる向きに伸ばす", name(1))),
            (parts[0].clone(), format!("2. {} で{} → A の行き先", name(0), word(&parts[0]))),
        ]
    };
    // 目印: 特異値分解は V の列（最後に σU の列になる）、極分解は標準の向き
    let marks: Vec<Vec<f64>> = (0..n).map(|j| (0..n).map(|i| if op == Op::Svd { parts[2].at(i, j) } else { f64::from(u8::from(i == j)) }).collect()).collect();
    draw(row, &mut out, n, &stages, &marks);
    Ok(out)
}

fn determinant(m: &Matrix) -> f64 {
    let v = |i: usize, j: usize| m.at(i, j);
    if m.rows == 2 {
        return v(0, 0) * v(1, 1) - v(0, 1) * v(1, 0);
    }
    v(0, 0) * (v(1, 1) * v(2, 2) - v(1, 2) * v(2, 1)) - v(0, 1) * (v(1, 0) * v(2, 2) - v(1, 2) * v(2, 0)) + v(0, 2) * (v(1, 0) * v(2, 1) - v(1, 1) * v(2, 0))
}

fn apply(m: &Matrix, v: &[f64]) -> Vec<f64> {
    (0..m.rows).map(|i| (0..m.cols).map(|j| m.at(i, j) * v[j]).sum()).collect()
}

/// 段の途中の行列。回転（行列式が正の直交行列）は回し、ほかは成分をまっすぐ動かす
fn between(m: &Matrix, t: f64) -> Matrix {
    let n = m.rows;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let turn = n == 2 && near(m.at(0, 0), m.at(1, 1)) && near(m.at(0, 1), -m.at(1, 0)) && near(m.at(0, 0).hypot(m.at(1, 0)), 1.0);
    if turn {
        let angle = m.at(1, 0).atan2(m.at(0, 0)) * t;
        let (s, c) = angle.sin_cos();
        return Matrix::new(2, 2, vec![c, -s, s, c]);
    }
    if n == 3 {
        if let Some(r) = turned(m, t) {
            return r;
        }
    }
    Matrix::new(n, n, (0..n * n).map(|k| { let e = f64::from(u8::from(k / n == k % n)); e + (m.at(k / n, k % n) - e) * t }).collect())
}

/// 3 次の回転を、軸のまわりに t 倍だけ回したもの。回転でなければ None
fn turned(m: &Matrix, t: f64) -> Option<Matrix> {
    let column = |j: usize| [m.at(0, j), m.at(1, j), m.at(2, j)];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (p, q, r) = (column(0), column(1), column(2));
    let cross = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
    if (0..3).any(|i| (cross[i] - r[i]).abs() > 1e-9) || (dot(p, p) - 1.0).abs() > 1e-9 || dot(p, q).abs() > 1e-9 {
        return None;
    }
    let angle = ((m.at(0, 0) + m.at(1, 1) + m.at(2, 2) - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
    let raw = [m.at(2, 1) - m.at(1, 2), m.at(0, 2) - m.at(2, 0), m.at(1, 0) - m.at(0, 1)];
    let len = dot(raw, raw).sqrt();
    let axis = if len > 1e-9 {
        raw.map(|v| v / len)
    } else if angle < 1.0 {
        return Some(Matrix::new(3, 3, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]));
    } else {
        // 半回転: (R + I)/2 = aaᵀ のいちばん長い列
        let k = (0..3).max_by(|a, b| m.at(*a, *a).total_cmp(&m.at(*b, *b)))?;
        let v: [f64; 3] = std::array::from_fn(|i| m.at(i, k) + f64::from(u8::from(i == k)));
        let l = dot(v, v).sqrt();
        v.map(|x| x / l)
    };
    let (s, c) = (angle * t).sin_cos();
    let [x, y, z] = axis;
    let k = 1.0 - c;
    Some(Matrix::new(3, 3, vec![c + x * x * k, x * y * k - z * s, x * z * k + y * s, y * x * k + z * s, c + y * y * k, y * z * k - x * s, z * x * k - y * s, z * y * k + x * s, c + z * z * k]))
}

fn draw(row: &Row, out: &mut Scene, n: usize, stages: &[(Matrix, String)], marks: &[Vec<f64>]) {
    let at = |v: &[f64]| -> P3 { row.place(&[v[0], v[1], v.get(2).copied().unwrap_or(0.0)]) };
    // 単位円（3 次は、直交する 3 つの大円）
    let circle = |p: usize, q: usize| -> Vec<Vec<f64>> {
        (0..=POINTS)
            .map(|k| {
                let (s, c) = (std::f64::consts::TAU * k as f64 / POINTS as f64).sin_cos();
                let mut v = vec![0.0; n];
                (v[p], v[q]) = (c, s);
                v
            })
            .collect()
    };
    let rings: Vec<Vec<Vec<f64>>> = if n == 2 { vec![circle(0, 1)] } else { vec![circle(0, 1), circle(1, 2), circle(0, 2)] };
    // 円の輪が目印の向きを通るように、3 次では目印の向きに合わせる
    let rings: Vec<Vec<Vec<f64>>> = if n == 3 {
        let to = Matrix::new(3, 3, (0..9).map(|k| marks[k % 3][k / 3]).collect());
        rings.iter().map(|r| r.iter().map(|v| apply(&to, v)).collect()).collect()
    } else {
        rings
    };
    let origin = vec![0.0; n];
    for r in &rings {
        out.line(Layer::new(Role::Faint, &r.iter().map(|v| at(v)).collect::<Vec<_>>()));
    }
    // コマ: 段ごとに、そこまでの積 × 途中の行列
    let mut so_far = Matrix::new(n, n, (0..n * n).map(|k| f64::from(u8::from(k / n == k % n))).collect());
    let mut shots: Vec<(f64, Matrix, String)> = vec![(0.0, so_far.clone(), "はじめの単位円".into())];
    for (k, (m, title)) in stages.iter().enumerate() {
        for i in 1..=STEPS {
            let t = i as f64 / STEPS as f64;
            let ease = t * t * (3.0 - 2.0 * t);
            shots.push((k as f64 + t, product(&between(m, ease), &so_far), title.clone()));
        }
        so_far = product(m, &so_far);
    }
    let moving: Vec<usize> = rings.iter().map(|r| out.line(Layer::new(Role::Main, &r.iter().map(|v| at(&apply(&so_far, v))).collect::<Vec<_>>()))).collect();
    for (k, v) in marks.iter().enumerate() {
        out.arrows.push(Arrow { role: Role::Result, tone: k as u8 + 1, from: at(&origin), to: at(&apply(&so_far, v)), tag: String::new() });
    }
    let mut tracks: Vec<Track> = rings
        .iter()
        .zip(&moving)
        .map(|(r, line)| Track { target: Target::Lines(*line), part: Part::All, data: shots.iter().flat_map(|(_, m, _)| r.iter().flat_map(|v| at(&apply(m, v))).collect::<Vec<_>>()).collect() })
        .collect();
    tracks.push(Track {
        target: Target::Arrows,
        part: Part::All,
        data: shots.iter().flat_map(|(_, m, _)| marks.iter().flat_map(|v| [at(&origin), at(&apply(m, v))]).flatten().collect::<Vec<_>>()).collect(),
    });
    out.frames = Some(Frames {
        name: "段".into(),
        times: shots.iter().map(|s| s.0).collect(),
        at: shots.len() - 1,
        tracks,
        texts: shots.into_iter().map(|s| s.2).collect(),
    });
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let n = a.rows;
    Matrix::new(n, n, (0..n * n).map(|k| (0..n).map(|r| a.at(k / n, r) * b.at(r, k % n)).sum()).collect())
}
