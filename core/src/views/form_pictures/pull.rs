//! 引き戻し $F^*\beta$ の図: 左に元の格子、右に $F$ で写した格子（どちらも同じ縮尺）。左の点をつかむと、対応するマスと、その点での倍率
//! （引き戻した形式の係数）を見せる。裏返る（向きつきの面積の倍率が負の）マスには、斜めの線を引く

use super::{number, one_program, signed, values, Board, V};
use crate::forms::picture::Pulled;
use crate::scene::{InputPoint, Label, Role, Scene, Write};

/// マスの 1 辺を分ける数（曲がった辺をなめらかに）
const FINE: usize = 6;

pub(super) fn draw(board: &Board, x: &Pulled, out: &mut Scene) -> Result<(), String> {
    let row = board.row;
    let names = [x.from[0].name(), x.from[1].name()];
    let vars = [names[0].as_str(), names[1].as_str()];
    let maps = [one_program(row, &x.comps[0], &vars)?, one_program(row, &x.comps[1], &vars)?];
    let (coef, area) = (one_program(row, &x.coef, &vars)?, one_program(row, &x.area, &vars)?);
    // 元の範囲と、マスの数
    let n = row.settings.number("fpn", 8.0).round().max(1.0) as usize;
    // 上端の始めの値は、表示範囲に合わせた、きりのよい数（行に覚えさせるので、拡大しても変わらない）
    let [w, h] = board.size();
    let start = super::nice(w.min(h) / 10.0);
    let mut end = |k: usize| {
        let lo = row.settings.number(&format!("fplo{k}"), 0.0);
        let hi = board.kept(out, &format!("fphi{k}"), start);
        if hi > lo { (lo, hi) } else { (lo, lo + 1.0) }
    };
    let ends = [end(0), end(1)];
    let along = |k: usize, t: f64| ends[k].0 + t * (ends[k].1 - ends[k].0);
    let image = |points: &[[f64; 2]]| -> Vec<V> {
        let columns = [0, 1].map(|k| points.iter().map(|p| p[k]).collect::<Vec<f64>>());
        let [a, b] = [values(&maps[0], &columns), values(&maps[1], &columns)];
        a.into_iter().zip(b).map(|(a, b)| [a, b, 0.0]).collect()
    };
    // 格子の線（マスの辺を細かく分けた折れ線）
    let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
    for k in 0..=n {
        let s = k as f64 / n as f64;
        let steps = (0..=n * FINE).map(|j| j as f64 / (n * FINE) as f64);
        runs.push(steps.clone().map(|t| [along(0, s), along(1, t)]).collect());
        runs.push(steps.map(|t| [along(0, t), along(1, s)]).collect());
    }
    let right: Vec<Vec<V>> = runs.iter().map(|r| image(r)).collect();
    // 左の格子は、写した格子の左に、重ならないように置く（きりのよい所にそろえて、スライダーで少し動いても動かさない）
    let least = right.iter().flatten().map(|p| p[0]).filter(|x| x.is_finite()).fold(f64::INFINITY, f64::min);
    let wide = ends[0].1 - ends[0].0;
    let step = super::nice(wide);
    let shift = if least.is_finite() { ((least - 0.35 * wide - ends[0].1) / step).floor() * step } else { 0.0 };
    let left = |p: [f64; 2]| -> V { [p[0] + shift, p[1], 0.0] };
    out.line(board.line(Role::Aux, &runs.iter().map(|r| r.iter().map(|p| left(*p)).collect()).collect::<Vec<_>>()).named("元の格子（左）と、写した格子（右）"));
    out.line(board.line(Role::Aux, &right));
    // 裏返るマス
    let cells: Vec<(usize, usize)> = (0..n).flat_map(|j| (0..n).map(move |i| (i, j))).collect();
    let inside = |i: usize, j: usize, s: f64, t: f64| [along(0, (i as f64 + s) / n as f64), along(1, (j as f64 + t) / n as f64)];
    let middle: Vec<[f64; 2]> = cells.iter().map(|(i, j)| inside(*i, *j, 0.5, 0.5)).collect();
    let turned = values(&area, &[0, 1].map(|k| middle.iter().map(|p| p[k]).collect::<Vec<f64>>()));
    let mut hatch: Vec<Vec<V>> = Vec::new();
    for ((i, j), _) in cells.iter().zip(&turned).filter(|(_, a)| **a < 0.0) {
        for shift in [0.0, 0.5] {
            let run: Vec<[f64; 2]> = (0..=4).map(|k| k as f64 / 4.0 * 0.5).map(|t| inside(*i, *j, shift + t, 0.5 - shift + t)).collect();
            hatch.push(run.iter().map(|p| left(*p)).collect());
            hatch.push(image(&run));
        }
    }
    out.line(board.line(Role::Warn, &hatch).named("斜線: 裏返った所（倍率が負）"));
    // つかんだ点と、そのマス
    let held = [0, 1].map(|k| {
        let middle = along(k, 0.6 + 0.05);
        row.settings.number(&format!("fps{k}"), middle).clamp(ends[k].0, ends[k].1)
    });
    let index = |k: usize| (((held[k] - ends[k].0) / (ends[k].1 - ends[k].0) * n as f64).floor() as usize).min(n - 1);
    let (i, j) = (index(0), index(1));
    let ring = |s: f64, t: f64| inside(i, j, s, t);
    let mut faces: Vec<[[f64; 2]; 4]> = Vec::new();
    for a in 0..FINE {
        for b in 0..FINE {
            let at = |a: usize, b: usize| ring(a as f64 / FINE as f64, b as f64 / FINE as f64);
            faces.push([at(a, b), at(a + 1, b), at(a + 1, b + 1), at(a, b + 1)]);
        }
    }
    let shown: Vec<[V; 4]> = faces.iter().map(|f| f.map(left)).chain(faces.iter().map(|f| { let q = image(f); [q[0], q[1], q[2], q[3]] })).collect();
    out.fill(board.faces(Role::Result, &shown).named("つかんだマスと、写したマス"));
    // マスの中を左回りにほぼ 1 周する矢印と、その写し（裏返れば右回り）
    let circle = |t: f64| ring(0.5 + 0.3 * (t * 5.2).cos(), 0.5 + 0.3 * (t * 5.2).sin());
    board.whirl(out, Role::Result, |t| left(circle(t)));
    board.whirl(out, Role::Result, |t| image(&[circle(t)])[0]);
    let one = |p| values(p, &[vec![held[0]], vec![held[1]]])[0];
    let (c, a) = (one(&coef), one(&area));
    let to = image(&[held])[0];
    let same = (c - a).abs() < 1e-9 * (1.0 + a.abs());
    let text = if same { format!("{} 倍", signed(&number(a), a)) } else { format!("面積 {} 倍、係数 {}", signed(&number(a), a), signed(&number(c), c)) };
    let far = image(&[ring(0.0, 0.0), ring(1.0, 0.0), ring(1.0, 1.0), ring(0.0, 1.0)]).into_iter().fold(to, |a, b| if b[0] > a[0] { b } else { a });
    out.labels.push(Label { at: board.at(far), text, role: Role::Result });
    out.point(crate::scene::Layer::new(Role::Result, &[board.at(left(held)), board.at(to)]));
    // 角の座標と、どちらの側か
    let shown_name = |c: &crate::forms::Coord| crate::expand::screen_name(&c.name());
    let low = 0.028 * h;
    let corner = |p: V, text: String| Label { at: board.at(p), text, role: Role::Aux };
    let top = right.iter().flatten().filter(|p| p[1].is_finite() && p[0].is_finite()).fold([0.0, f64::NEG_INFINITY, 0.0], |a, b| if b[1] > a[1] { *b } else { a });
    let place = |k: usize| format!("{} = {}〜{}", shown_name(&x.from[k]), number(ends[k].0), number(ends[k].1));
    let base = left([ends[0].0, ends[1].0]);
    out.labels.push(corner([base[0], left([0.0, ends[1].1])[1] + low, 0.0], format!("元 ({}, {})", shown_name(&x.from[0]), shown_name(&x.from[1]))));
    out.labels.push(corner([base[0], base[1] - 1.3 * low, 0.0], format!("{}、{}", place(0), place(1))));
    if top[1].is_finite() {
        out.labels.push(corner([top[0], top[1] + low, 0.0], format!("写した先 ({}, {})", shown_name(&x.to[0]), shown_name(&x.to[1]))));
    }
    let write = |k: usize| {
        let mut slope = [0.0; 3];
        slope[k] = 1.0;
        Write::Slide { key: format!("fps{k}"), value: held[k], slope, range: ends[k], around: false }
    };
    out.handles.push(InputPoint { at: board.at(left(held)), write: [write(0), write(1), Write::None], within: None });
    out.note("左の点をつかむと、対応するマスと、その点での倍率（引き戻した形式の係数）が変わる。回る矢印が逆になった所が、裏返った所");
    Ok(())
}
