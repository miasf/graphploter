//! 計量の図: 点ごとの長さ 1 の輪 $\{w\mid g_c(w,w)=1\}$。符号が正でない計量では輪が閉じず、$g(w,w)=-1$ の側を薄く添える。
//! その輪は双曲線なので、近づく先の向き $g(w,w)=0$（光円錐）も点ごとに引く。
//! つかんだ矢印は、長さ 1, 2, 3, … の輪を横切る（横切った数が長さ）

use super::{add, by, lattice, nice, norm, number, one_program, signed, sub, values, vector, Board, V};
use crate::eval::Program;
use crate::exact::term::{add as sum, mul, Term};
use crate::forms::{engine_text, Book, Coord, Form};
use crate::scene::{Label, Role, Scene};

const TURN: usize = 96;

/// 向き θ ごとの、長さ `size` の輪の点（`sign` は g の符号の側）。届かない向き・`far` より遠い所で切る
fn ring(at: V, axes: [V; 2], g: [f64; 3], size: f64, sign: f64, far: f64) -> Vec<Vec<V>> {
    let mut runs = vec![Vec::new()];
    for k in 0..=TURN {
        let (s, c) = (std::f64::consts::TAU * k as f64 / TURN as f64).sin_cos();
        let q = sign * (g[0] * c * c + 2.0 * g[1] * c * s + g[2] * s * s);
        let r = size / q.sqrt();
        if q > 0.0 && r <= far {
            runs.last_mut().expect("空でない").push(add(at, add(by(axes[0], r * c), by(axes[1], r * s))));
        } else if !runs.last().expect("空でない").is_empty() {
            runs.push(Vec::new());
        }
    }
    runs.retain(|r| r.len() > 1);
    runs
}

/// 点 `at` の、$g(w,w)=0$ の 2 つの向き（光円錐）の線。符号が不定でなければ空
fn cone(at: V, axes: [V; 2], g: [f64; 3], size: f64) -> Vec<Vec<V>> {
    let [a, b, c] = g;
    let d = b * b - a * c;
    if !(d > 0.0) {
        return Vec::new();
    }
    // a x² + 2b xy + c y² = 0。0 の近くの引き算を避けて、片方は積から
    let q = -(b + b.signum() * d.sqrt());
    [[q, a], [c, q]].into_iter().filter_map(|[x, y]| {
        let n = x.hypot(y);
        let v = add(by(axes[0], x / n * size), by(axes[1], y / n * size));
        (n > 0.0 && n.is_finite()).then(|| vec![sub(at, v), add(at, v)])
    }).collect()
}

pub(super) fn draw(board: &Board, book: &Book, names: &[Coord], rows: &[Vec<Term>], out: &mut Scene) -> Result<(), String> {
    let n = names.len();
    if n < 2 || n > 3 || n == 3 && board.row.flat {
        out.note(if n == 3 { "長さ 1 の輪は、3D の表示で描きます" } else { "長さ 1 の輪は、座標が 2 つか 3 つの計量で描きます" });
        return Ok(());
    }
    let vars: Vec<String> = names.iter().map(Coord::name).collect();
    let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
    let texts: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|t| engine_text(t).ok_or_else(|| "計量の成分を書けません".to_string())).collect()).collect::<Result<_, _>>()?;
    let parts: Vec<Vec<Program>> = texts.iter().map(|r| r.iter().map(|t| one_program(board.row, t, &vars)).collect()).collect::<Result<_, _>>()?;
    let (mut centers, cell) = lattice(board.row, if n == 2 { 9.0 } else { 3.0 });
    if n == 3 {
        let v = board.row.view;
        let layers = 3;
        let flat = centers.clone();
        let count = flat[0].len();
        centers = vec![flat[0].repeat(layers), flat[1].repeat(layers), (0..layers).flat_map(|k| vec![v[4] + (k as f64 + 0.5) * (v[5] - v[4]) / layers as f64; count]).collect()];
    }
    let table: Vec<Vec<Vec<f64>>> = parts.iter().map(|r| r.iter().map(|p| values(p, &centers)).collect()).collect();
    let pairs: &[[usize; 2]] = if n == 2 { &[[0, 1]] } else { &[[0, 1], [1, 2], [2, 0]] };
    let unit = |k: usize| {
        let mut e = [0.0; 3];
        e[k] = 1.0;
        e
    };
    // 輪の大きさ: 座標の向きの長さ 1 の矢印の長さから。マスに収まるように、全部を同じ倍で縮める
    let mut reach: Vec<f64> = (0..n).flat_map(|k| table[k][k].iter().map(|g| 1.0 / g.abs().sqrt())).filter(|r| r.is_finite()).collect();
    reach.sort_by(f64::total_cmp);
    let usual = reach.get(reach.len() * 8 / 10).copied().unwrap_or(1.0);
    let scale = if (0.15 * cell..=0.42 * cell).contains(&usual) { 1.0 } else { nice(0.3 * cell / usual) };
    let (mut own, mut other, mut cones) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..centers[0].len() {
        let c = [centers[0][i], centers[1][i], centers.get(2).map_or(0.0, |z| z[i])];
        for [a, b] in pairs {
            let g = [table[*a][*a][i], table[*a][*b][i], table[*b][*b][i]];
            if g.iter().all(|x| x.is_finite()) {
                own.extend(ring(c, [unit(*a), unit(*b)], g, scale, 1.0, 0.48 * cell));
                other.extend(ring(c, [unit(*a), unit(*b)], g, scale, -1.0, 0.48 * cell));
                cones.extend(cone(c, [unit(*a), unit(*b)], g, 0.46 * cell));
            }
        }
    }
    let name = if scale == 1.0 { "長さ 1 の輪".to_string() } else { format!("長さ 1 の輪（{} 倍の大きさで）", number(scale)) };
    out.line(board.line(Role::Main, &own).named(&name));
    if !other.is_empty() {
        out.line(board.line(Role::Aux, &other).named("g(v, v) = −1 の所"));
    }
    if !cones.is_empty() {
        out.line(board.line(Role::Faint, &cones).named("光円錐 g(v, v) = 0 の向き"));
        out.note("計量の符号が不定なので、長さ 1 の輪は楕円でなく双曲線です。間の線は、長さが 0 の向き（光円錐）");
    }
    board.axes(names, out);
    if n == 3 {
        return Ok(());
    }
    // つかむ点と矢印
    let (point, arrows) = board.held(out, 2, 1);
    let (p, v) = (vector(&point), vector(&arrows[0]));
    let at = |t: &str| book.measure(&Form { terms: [(Vec::new(), t.to_string())].into(), ..Default::default() }, names, &p[..2], &[]);
    let g: Option<Vec<(Term, f64)>> = [&texts[0][0], &texts[0][1], &texts[1][1]].into_iter().map(|t| at(t)).collect();
    out.handles.extend(board.hold(add(p, v), &arrows[0], Some("fv")));
    out.handles.extend(board.hold(p, &point, Some("fp")));
    let Some(g) = g else {
        out.note("つかんだ点では、計量が決まりません（点を動かしてください）");
        return Ok(());
    };
    let exact = |x: f64| crate::exact::num::rat_of_literal(x).map_or_else(Term::zero, Term::Num);
    let (a, b) = (exact(v[0]), exact(v[1]));
    let square = sum(vec![mul(vec![g[0].0.clone(), a.clone(), a.clone()]), mul(vec![Term::int(2), g[1].0.clone(), a, b.clone()]), mul(vec![g[2].0.clone(), b.clone(), b])]);
    let size = g[0].1 * v[0] * v[0] + 2.0 * g[1].1 * v[0] * v[1] + g[2].1 * v[1] * v[1];
    let long = size.abs().sqrt();
    let step = if long <= 6.0 { 1.0 } else { nice(long / 4.0) };
    let last = (long / step + 1e-9).floor().max(1.0) as usize;
    let sign = if size < 0.0 { -1.0 } else { 1.0 };
    let far = 2.5 * norm(sub(v, [0.0; 3])).max(1e-9);
    let rings: Vec<Vec<V>> = (1..=last).flat_map(|k| ring(p, [unit(0), unit(1)], [g[0].1, g[1].1, g[2].1], k as f64 * step, sign, far)).collect();
    out.line(board.line(Role::Aux, &rings).tone(1).named(&format!("つかんだ点の、長さ {0}, {1}, … の輪", number(step), number(2.0 * step))));
    out.arrows.push(board.arrow(Role::Main, p, add(p, v), "v"));
    let shown = super::super::forms::value_words(&crate::exact::vanish::simple(&square, &Default::default()));
    let shown = if shown.chars().count() > 12 { format!("約 {}", number(size)) } else { shown };
    let text = if size < 0.0 { format!("g(v, v) = {}", signed(&shown, size)) } else { format!("長さ {}（2 乗 {shown}）", number(long)) };
    out.labels.push(Label { at: board.at(add(p, by(v, 1.12))), text, role: Role::Result });
    out.note("輪は、その点から長さ 1 の矢印の先の集まり。矢印 v が横切った輪の数が、v の長さ");
    Ok(())
}
