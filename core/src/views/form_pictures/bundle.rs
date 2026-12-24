//! 1 次の形式の図: 点ごとの短い平行線の束。線は $\omega_c(w)=0,\pm m,\pm2m,\dots$ となる矢先 $w$ の集まりで、間隔は $m/|\omega_c|$（値が大きいほど細かい）。
//! 線に直角な短い矢印が、値の増える向き。つかんだ矢印は $\omega_p(v)/m$ 本の線を横切る

use super::{add, by, dot, lattice, nice, norm, number, programs, signed_term, sub, values, vector, Board, V};
use crate::forms::picture::{Measured, Slot};
use crate::forms::{Book, Coord, Form};
use crate::scene::{Label, Layer, Role, Scene};

/// マス 1 つに引く線の、片側の本数の上限（これより細かいと、線が見分けられない）
const FINE: f64 = 12.0;

/// 線 1 本の値: 1 で見やすければ 1、だめなら 1・2・5 × 10ᵏ。`lines` は、1 のときの本数
fn unit(lines: f64, most: f64) -> f64 {
    if !lines.is_finite() || lines <= 0.0 || (1.0..=most).contains(&lines) { 1.0 } else { nice(lines / (0.5 * most)) }
}

/// 形式の行 $\omega=P\,dx+Q\,dy$ の図
pub(super) fn field(board: &Board, book: &Book, f: &Form, names: &[Coord], out: &mut Scene) -> Result<(), String> {
    let (point, arrows) = board.held(out, names.len(), 1);
    let (p, v) = (vector(&point), vector(&arrows[0]));
    let mut m = board.row.settings.number("fpu", 0.0);
    let own = m <= 0.0;
    if names.len() == 2 {
        let (centers, cell) = lattice(board.row, 11.0);
        let coefs = programs(board.row, f, names, &names.iter().map(|c| vec![c.clone()]).collect::<Vec<_>>())?;
        let columns: Vec<Vec<f64>> = coefs.iter().map(|c| c.as_ref().map_or_else(|| vec![0.0; centers[0].len()], |c| values(c, &centers))).collect();
        let list: Vec<(V, V)> = (0..centers[0].len()).map(|i| ([centers[0][i], centers[1][i], 0.0], [columns[0][i], columns[1][i], 0.0])).filter(|(_, w)| norm(*w).is_finite()).collect();
        let mut sizes: Vec<f64> = list.iter().map(|x| norm(x.1)).filter(|s| *s > 0.0).collect();
        sizes.sort_by(f64::total_cmp);
        if own {
            m = unit(sizes.get(sizes.len() * 9 / 10).map_or(0.0, |s| s * 0.8 * cell), 8.0);
        }
        let near = |c: V| {
            // つかんだ矢印のそばの束は、重なるので外す
            let t = (dot(sub(c, p), v) / dot(v, v).max(1e-300)).clamp(0.0, 1.0);
            norm(sub(c, add(p, by(v, t)))) < 0.9 * cell
        };
        let (mut lines, mut marks, mut dense, mut still) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (c, w) in list.into_iter().filter(|x| !near(x.0)) {
            let size = norm(w);
            if size == 0.0 {
                still.push(board.at(c));
                continue;
            }
            let (along, side) = (by(w, 1.0 / size), [-w[1] / size, w[0] / size, 0.0]);
            let reach = 0.4 * cell;
            let run = |s: f64| vec![add(c, add(by(along, s), by(side, -reach))), add(c, add(by(along, s), by(side, reach)))];
            let count = (reach * size / m).floor();
            if count > FINE {
                let corner = |a: f64, b: f64| add(c, add(by(along, a * reach), by(side, b * reach)));
                dense.push([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]);
            } else {
                lines.extend((-(count as i64)..=count as i64).map(|k| run(k as f64 * m / size)));
            }
            marks.extend(chevron(c, along, side, reach.min(m / size)));
        }
        out.line(board.line(Role::Main, &lines).named(&format!("値が {} 変わるごとの線", number(m))));
        out.line(board.line(Role::Aux, &marks).named("増える向き"));
        if !dense.is_empty() {
            out.fill(board.faces(Role::Main, &dense).named("線が細かすぎる所"));
        }
        if !still.is_empty() {
            out.point(Layer::new(Role::Aux, &still).named("値がいつも 0 の点"));
        }
    }
    let Some((value, size)) = book.measure(f, names, &point.iter().map(|s| s.value).collect::<Vec<_>>(), &[arrows[0].iter().map(|s| s.value).collect()]) else {
        out.note("つかんだ点では、係数が決まりません（点を動かしてください）");
        out.handles.extend(board.hold(p, &point, Some("fp")));
        return Ok(());
    };
    if own && names.len() == 3 {
        m = unit(size.abs().max(1.0), 30.0);
    }
    draw(board, book, f, names, [&point, &arrows[0]], (signed_term(&value, size), size), m, true, out);
    board.axes(names, out);
    Ok(())
}

/// 値の行 $\omega_p(v)$ の図
pub(super) fn value(board: &Board, book: &Book, x: &Measured, out: &mut Scene) {
    let m = unit(x.size.abs().max(1.0), 30.0);
    draw(board, book, &x.form, &x.names, [&x.point, &x.vectors[0]], (signed_term(&x.value, x.size), x.size), m, false, out);
    board.axes(&x.names, out);
}

/// 増える向きの短い矢印
fn chevron(c: V, along: V, side: V, reach: f64) -> Vec<Vec<V>> {
    let tip = add(c, by(along, 0.75 * reach));
    let wing = |s: f64| add(tip, add(by(along, -0.3 * reach), by(side, s * 0.2 * reach)));
    vec![vec![c, tip], vec![wing(1.0), tip, wing(-1.0)]]
}

/// つかんだ点の束と、矢印
#[allow(clippy::too_many_arguments)]
fn draw(board: &Board, book: &Book, f: &Form, names: &[Coord], [point, arrow]: [&[Slot]; 2], (text, value): (String, f64), m: f64, own: bool, out: &mut Scene) {
    let (p, v) = (vector(point), vector(arrow));
    let n = names.len();
    // 形式の成分: 座標の向きの矢印を入れた値
    let at: Vec<f64> = point.iter().map(|s| s.value).collect();
    let part = |k: usize| book.measure(f, names, &at, &[(0..n).map(|j| if j == k { 1.0 } else { 0.0 }).collect()]).map_or(0.0, |x| x.1);
    let mut w = [0.0; 3];
    (0..n).for_each(|k| w[k] = part(k));
    let size = norm(w);
    let mut crossed_runs = Vec::new();
    let mut other_runs = Vec::new();
    let mut sheets = Vec::new();
    let mut crossings = Vec::new();
    if size > 0.0 {
        let along = by(w, 1.0 / size);
        let gap = m / size;
        // 線の向き（空間では面の 2 つの向き）
        let slide = sub(v, by(along, dot(v, along)));
        let side = if n == 2 {
            [-along[1], along[0], 0.0]
        } else {
            let k = (0..3).min_by(|a, b| along[*a].abs().total_cmp(&along[*b].abs())).unwrap_or(0);
            let mut e = [0.0; 3];
            e[k] = 1.0;
            let s = if norm(slide) > 1e-9 * norm(v) { slide } else { sub(e, by(along, dot(e, along))) };
            by(s, 1.0 / norm(s))
        };
        let third = super::cross(along, side);
        let middle = 0.5 * dot(v, side);
        let reach = middle.abs() + 0.35 * norm(v).max(1e-9);
        let steps = value / m;
        let exact = (steps - steps.round()).abs() < 1e-9;
        let whole = if exact { steps.round() } else { steps.trunc() } as i64;
        for k in whole.min(0) - 1..=whole.max(0) + 1 {
            let c = add(p, add(by(along, k as f64 * gap), by(side, middle)));
            let crossed = k != 0 && k.signum() == whole.signum() && k.abs() <= whole.abs();
            if n == 2 {
                let run = vec![add(c, by(side, -reach)), add(c, by(side, reach))];
                if crossed { crossed_runs.push(run) } else { other_runs.push(run) }
            } else {
                let corner = |a: f64, b: f64| add(c, add(by(side, a * reach), by(third, 0.6 * b * reach)));
                let face = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
                let run = vec![face[0], face[1], face[2], face[3], face[0]];
                if crossed { crossed_runs.push(run) } else { other_runs.push(run) }
                sheets.push(face);
            }
            if crossed {
                crossings.push(board.at(add(p, by(v, k as f64 / steps))));
            }
        }
        let mark = add(p, by(side, middle - 0.85 * reach * if middle >= 0.0 { 1.0 } else { -1.0 }));
        other_runs.extend(chevron(mark, along, side, gap.min(reach)));
    }
    if !sheets.is_empty() {
        out.fill(board.faces(Role::Aux, &sheets).sheets(sheets.len()));
    }
    let (thing, count) = if n == 2 { ("線", "本") } else { ("面", "枚") };
    out.line(board.line(Role::Aux, &other_runs).named(&format!("横切っていない{thing}")));
    out.line(board.line(Role::Result, &crossed_runs).named(&format!("矢印が横切った{thing}")));
    out.point(Layer::new(Role::Result, &crossings));
    out.arrows.push(board.arrow(Role::Main, p, add(p, v), "v"));
    let tail = if m == 1.0 { format!("{text} {count}") } else { format!("{text}（1 {count} = {}）", number(m)) };
    out.labels.push(Label { at: board.at(add(p, by(v, 1.12))), text: tail, role: Role::Result });
    out.note(format!("矢印 v が横切った{thing}の{count}数が ω_p(v)。増える向き（短い矢印の側）に横切れば +、逆なら −。v の始まりの{thing}は数えない"));
    let keys = if own { [Some("fp"), Some("fv")] } else { [None, None] };
    out.handles.extend(board.hold(add(p, v), arrow, keys[1]));
    out.handles.extend(board.hold(p, point, keys[0]));
}
