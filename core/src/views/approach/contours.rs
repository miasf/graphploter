//! 2D 表示の、経路の下に敷く等高線 $f(x,y)=c$（教材の図 ef2）。$\frac{xy}{x^2+y^2}$ のように極限の無い関数では、
//! 違う高さの線が近づく点に集まるのが見える。3D では曲面そのものがあるので描かない。

use crate::eval::Program;
use crate::limit::number_text;
use crate::scene::{Label, Layer, Palette, Role, Scene, BREAK, P3};
use crate::views::Row;

/// 高さの数の目安と、升の数（動かしている間は粗く）
const LEVELS: f64 = 9.0;
const CELLS: (usize, usize) = (160, 64);

/// 切りのよい間隔（1・2・5 × 10 のべき）
fn step(span: f64) -> f64 {
    let raw = span / LEVELS;
    let unit = 10f64.powf(raw.log10().floor());
    unit * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * unit >= raw * 0.999).unwrap_or(10.0)
}

/// `f` の等高線を `s` に足す。値がどこも同じ・決まらないなら何もしない
pub(super) fn draw(row: &Row, s: &mut Scene, f: &Program, point: [f64; 2]) {
    let v = row.view;
    let n = if row.coarse { CELLS.1 } else { CELLS.0 };
    let (dx, dy) = ((v[1] - v[0]) / n as f64, (v[3] - v[2]) / n as f64);
    let at = |i: usize, j: usize| [v[0] + dx * i as f64, v[2] + dy * j as f64];
    let nodes: Vec<[f64; 2]> = (0..=n).flat_map(|j| (0..=n).map(move |i| (i, j))).map(|(i, j)| at(i, j)).collect();
    let cols = [0, 1].map(|c| nodes.iter().map(|p| p[c]).collect::<Vec<_>>());
    let mut z = vec![0.0; nodes.len()];
    f.eval_batch_real(&[&cols[0], &cols[1]], &mut z);
    let mut sorted: Vec<f64> = z.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.len() < 16 {
        return;
    }
    sorted.sort_by(f64::total_cmp);
    // 極の近くの大きな値に間隔を取られないように、中ほどの 9 割で決める
    let part = |t: f64| sorted[((sorted.len() - 1) as f64 * t) as usize];
    let (lo, hi) = (part(0.05), part(0.95));
    if !(hi - lo > 1e-9 * (1.0 + lo.abs().max(hi.abs()))) {
        return;
    }
    let gap = step(hi - lo);
    let (first, last) = ((lo / gap).ceil() as i64, (hi / gap).floor() as i64);
    let half = 0.5 * (v[1] - v[0]).min(v[3] - v[2]);
    let (mut line, mut values): (Vec<P3>, Vec<f32>) = (Vec::new(), Vec::new());
    for k in first..=last {
        let c = k as f64 * gap;
        // 札を置く所: 近づく点から画面の半分の 0.6 倍ほど離れた所
        let mut label: Option<(f64, [f64; 2])> = None;
        for j in 0..n {
            for i in 0..n {
                let id = [j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i];
                let h = id.map(|k| z[k] - c);
                let corner = id.map(|k| nodes[k]);
                // 近づく点を含む升・値の決まらない升は飛ばす（点では値が飛ぶ）
                let holds = (corner[0][0]..=corner[2][0]).contains(&point[0]) && (corner[0][1]..=corner[2][1]).contains(&point[1]);
                if holds || h.iter().any(|v| !v.is_finite()) {
                    continue;
                }
                let cuts: Vec<[f64; 2]> = (0..4)
                    .filter(|&e| (h[e] < 0.0) != (h[(e + 1) % 4] < 0.0))
                    .map(|e| {
                        let (a, b) = (e, (e + 1) % 4);
                        let t = h[a] / (h[a] - h[b]);
                        [corner[a][0] + t * (corner[b][0] - corner[a][0]), corner[a][1] + t * (corner[b][1] - corner[a][1])]
                    })
                    .collect();
                // 鞍（切り口が 4 つ）は、真ん中の高さで組を決める
                let turn = usize::from(cuts.len() == 4 && (h.iter().sum::<f64>() < 0.0) != (h[0] < 0.0));
                for w in 0..cuts.len() / 2 {
                    let (a, b) = (cuts[(2 * w + turn) % cuts.len()], cuts[(2 * w + 1 + turn) % cuts.len()]);
                    line.extend([row.place(&a), row.place(&b), BREAK]);
                    values.extend([c as f32, c as f32, f32::NAN]);
                    let off = ((a[0] - point[0]).hypot(a[1] - point[1]) - 0.6 * half).abs();
                    if label.map_or(true, |(best, _)| off < best) {
                        label = Some((off, a));
                    }
                }
            }
        }
        if let Some((_, p)) = label.filter(|_| !row.coarse) {
            s.labels.push(Label { at: row.place(&p), text: number_text((c / gap).round() * gap), role: Role::Aux });
        }
    }
    if !line.is_empty() {
        s.line(Layer::new(Role::Aux, &line).colored(values, Palette::Value).named("等高線（f の値の色）"));
    }
}
