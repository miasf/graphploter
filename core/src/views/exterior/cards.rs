//! 4 次元から上の 2 次の元: 座標平面ごとの影のカードと、1 枚の面に戻せるときだけの、その面の図

use super::board::{add, by, role_of, round_up, signed, Board, V};
use super::{area_text, name_of};
use crate::exterior::picture::Block;
use crate::scene::{Role, Scene};

pub(super) fn draw(board: &Board, b: &Block, out: &mut Scene) {
    let count = b.coefs.len();
    let simple = b.arms.len() == 2;
    // カードの並び（6 枚なら 3 × 2）と、右に 1 枚の面
    let columns = if count <= 6 { count.div_ceil(2) } else { (1.5 * count as f64).sqrt().ceil() as usize }.max(1);
    let rows = count.div_ceil(columns);
    let v = board.row.view;
    let [wide, high] = board.size();
    let (gap, foot) = (0.12, 0.34);
    let across = columns as f64 * (1.0 + gap) + 1.6;
    let side = (0.9 * wide / across).min(0.78 * high / (rows as f64 * (1.0 + foot)));
    let round = |x: f64| (x * 1e3).round() / 1e3;
    let side = board.kept(out, "extw", round(side)).abs().max(1e-6);
    let left = board.kept(out, "extx", round(0.5 * (v[0] + v[1]) - 0.5 * across * side));
    let top = board.kept(out, "exty", round(0.5 * (v[2] + v[3]) + 0.5 * rows as f64 * (1.0 + foot) * side));
    // 影の縮尺: いちばん長い成分が、カードの半分に収まるように
    let part = |k: usize, axis: usize| b.arms[k].parts[axis].value;
    let most = if simple {
        b.axes.iter().flat_map(|a| [part(0, *a), part(1, *a), part(0, *a) + part(1, *a)]).fold(0.0, |m: f64, x| m.max(x.abs()))
    } else {
        // 因子が無いときは、面積が係数の正方形を、カードの真ん中に
        b.coefs.iter().map(|c| 0.5 * c.1.value.abs().sqrt()).fold(0.0, f64::max)
    };
    let scale = 0.46 * side / board.kept(out, "exts", round_up(1.1 * most)).abs().max(1e-9);
    let middle = |k: usize| -> V { [left + ((k % columns) as f64 * (1.0 + gap) + 0.5) * side, top - ((k / columns) as f64 * (1.0 + foot) + 0.5) * side, 0.0] };
    let (mut frames, mut axes, mut faces, mut rims) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (k, (key, c)) in b.coefs.iter().enumerate() {
        let o = middle(k);
        let at = |x: f64, y: f64| add(o, [x * side, y * side, 0.0]);
        frames.push(vec![at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5), at(-0.5, -0.5)]);
        axes.extend([vec![at(-0.5, 0.0), at(0.5, 0.0)], vec![at(0.0, -0.5), at(0.0, 0.5)]]);
        let (i, j) = (key[0], key[1]);
        let face = if simple {
            let tip = |a: usize| [scale * part(a, i), scale * part(a, j), 0.0];
            let (p, q) = (tip(0), tip(1));
            out.arrows.push(board.arrow(Role::Main, o, add(o, p), if k == 0 { &b.arms[0].name } else { "" }));
            out.arrows.push(board.arrow(Role::Main, o, add(o, q), if k == 0 { &b.arms[1].name } else { "" }));
            board.turn(out, role_of(c.value), o, p, q);
            if b.written {
                for (a, t) in [(0, p), (1, q)] {
                    out.handles.extend(super::board::hold(board, &b.arms[a], add(o, t), [Some((i, scale)), Some((j, scale)), None]));
                }
            }
            [o, add(o, p), add(add(o, p), q), add(o, q)]
        } else {
            // 回る向きは、係数の符号
            let half = 0.5 * scale * c.value.abs().sqrt();
            let corner = |x: f64, y: f64| add(o, [half * x, half * y, 0.0]);
            let turned = if c.value < 0.0 { [0.0, -1.0, 0.0] } else { [0.0, 1.0, 0.0] };
            board.turn(out, role_of(c.value), o, [2.2 * half, 0.0, 0.0], by(turned, 2.2 * half));
            [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]
        };
        rims.push(vec![face[0], face[1], face[2], face[3], face[0]]);
        faces.push((face, c.value));
        out.labels.push(board.label(Role::Main, at(-0.5, -0.5 - 0.72 * foot), format!("{} {}", signed(c), name_of(key))));
    }
    board.sided(out, &faces, ["射影（正の向き）", "射影（負の向き）"], None);
    out.line(board.line(Role::Aux, &rims));
    out.line(board.line(Role::Faint, &axes));
    out.line(board.line(Role::Aux, &frames));
    if b.axes.len() < b.n {
        out.note(format!("{} 次元のうち、出てくる座標だけのカード。ほかの座標平面への射影は 0", b.n));
    }
    let area = area_text(board, b);
    let plane = [left + (columns as f64 * (1.0 + gap) + 0.15) * side, top - (0.5 * rows as f64 * (1.0 + foot)) * side, 0.0];
    if simple {
        // その面を真上から見た形: 1 本目を横に置く
        let dot = |a: usize, c: usize| (0..b.n).map(|k| part(a, k) * part(c, k)).sum::<f64>();
        let long = dot(0, 0).sqrt();
        let height = (dot(0, 0) * dot(1, 1) - dot(0, 1).powi(2)).max(0.0).sqrt() / long.max(1e-300);
        let (p, q) = ([long, 0.0, 0.0], [dot(0, 1) / long.max(1e-300), height, 0.0]);
        let most = [p, q, add(p, q)].iter().flatten().fold(0.0, |m: f64, x| m.max(x.abs()));
        let s = 1.1 * side / board.kept(out, "extp", round_up(1.1 * most)).abs().max(1e-9);
        let (p, q) = (by(p, s), by(q, s));
        let c = [plane, add(plane, p), add(add(plane, p), q), add(plane, q)];
        out.fill(board.quads(Role::Result, &[c]).named("戻した 1 枚の面（真上から見た形）"));
        out.line(board.line(Role::Result, &[vec![c[0], c[1], c[2], c[3], c[0]]]));
        for (a, t) in [(0, p), (1, q)] {
            out.arrows.push(board.arrow(Role::Result, plane, add(plane, t), &b.arms[a].name));
        }
        board.turn(out, Role::Result, plane, p, q);
        out.labels.push(board.label(Role::Result, add(plane, [0.0, -0.25 * side, 0.0]), format!("1 枚の面。面積 {area}")));
        told(b, out);
        out.note(format!("カードは、{} 枚の座標平面への射影。射影の面積の 2 乗の和 = 面積²（面積 {area}）", count));
        return;
    }
    let zero = b.coefs.iter().all(|c| c.1.value == 0.0);
    let short = if b.mixed.is_some() { "1 枚の面には戻せない" } else if zero { "0（面が無い）" } else { "射影の表だけ" };
    out.labels.push(board.label(Role::Result, [left, top + 0.06 * side, 0.0], short));
    told(b, out);
    out.note("面 1 枚の図は描かず、射影の表だけを出す。カードの正方形の面積が、係数の大きさ");
}

/// ベクトル 2 本・3 本の外積に戻せるかと、その組。カードと空間の中の図で同じ文（見せ方を替えても、説明の行の数が変わらない）
pub(super) fn told(b: &Block, out: &mut Scene) {
    let shown = |k: usize| format!("{} = ({})", b.arms[k].name, b.arms[k].parts.iter().map(|x| x.text.clone()).collect::<Vec<_>>().join(", "));
    let zero = b.coefs.iter().all(|c| c.1.value == 0.0);
    let flat = b.k == 2;
    match &b.mixed {
        _ if flat && b.arms.len() == 2 => {
            if !b.written {
                out.note(format!("1 枚の面に戻せる: {}、{}（同じ面を張る組は、ほかにもある）", shown(0), shown(1)));
            }
        }
        Some((relation, value)) => out.note(format!("{}: {relation} = {value}（戻せる元では 0）", if flat { "1 枚の面には戻せない" } else { "ベクトル 3 本の外積には戻せない" })),
        None if zero => out.note(if flat { "0 には、張る面がありません" } else { "係数がすべて 0。3 本が 1 次従属なら、張る平行六面体の体積は 0" }),
        None if b.arms.len() == 3 => out.note(format!("{}: {}、{}、{}", if b.written { "3 本の張る平行六面体" } else { "ベクトル 3 本の外積に戻せる" }, shown(0), shown(1), shown(2))),
        None => out.note(if flat { "1 枚の面に戻せるかは、今の値では決められません" } else { "ベクトル 3 本の外積に戻せるかは、今の値では決められません" }),
    }
}

/// 3 次の元の、座標 3 つずつの値の札: 体積が係数の大きさの立方体（斜めから見た形）を、カードに 1 つずつ。向きは、色・札の ±・回る矢印で
pub(super) fn solids(board: &Board, b: &Block, out: &mut Scene) {
    let count = b.coefs.len();
    let columns = if count <= 6 { count.div_ceil(2) } else { (1.5 * count as f64).sqrt().ceil() as usize }.max(1);
    let rows = count.div_ceil(columns);
    let v = board.row.view;
    let [wide, high] = board.size();
    let (gap, foot) = (0.14, 0.34);
    let across = columns as f64 * (1.0 + gap) - gap;
    let side = (0.86 * wide / across).min(0.76 * high / (rows as f64 * (1.0 + foot)));
    let round = |x: f64| (x * 1e3).round() / 1e3;
    let side = board.kept(out, "extw", round(side)).abs().max(1e-6);
    let left = board.kept(out, "extx", round(0.5 * (v[0] + v[1]) - 0.5 * across * side));
    let top = board.kept(out, "exty", round(0.5 * (v[2] + v[3]) + 0.5 * rows as f64 * (1.0 + foot) * side));
    // いちばん大きい立方体が、カードに収まる縮尺
    let most = b.coefs.iter().map(|c| c.1.value.abs().cbrt()).fold(0.0, f64::max);
    let scale = 0.58 * side / board.kept(out, "exts", round_up(1.1 * most)).abs().max(1e-9);
    // 奥行きの向き（横・縦）
    let deep = [0.42, 0.3];
    let (mut frames, mut faces, mut rims) = (Vec::new(), Vec::new(), Vec::new());
    for (k, (key, c)) in b.coefs.iter().enumerate() {
        let o = [left + ((k % columns) as f64 * (1.0 + gap) + 0.5) * side, top - ((k / columns) as f64 * (1.0 + foot) + 0.5) * side, 0.0];
        let at = |x: f64, y: f64| add(o, [x * side, y * side, 0.0]);
        frames.push(vec![at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5), at(-0.5, -0.5)]);
        let s = scale * c.value.abs().cbrt();
        // 立方体の点（横・縦・奥行きが 0 か 1）を、真ん中がカードの真ん中に来るように
        let corner = |x: f64, y: f64, z: f64| add(o, [s * (x + deep[0] * z - 0.5 * (1.0 + deep[0])), s * (y + deep[1] * z - 0.5 * (1.0 + deep[1])), 0.0]);
        let front = [corner(0.0, 0.0, 0.0), corner(1.0, 0.0, 0.0), corner(1.0, 1.0, 0.0), corner(0.0, 1.0, 0.0)];
        let roof = [corner(0.0, 1.0, 0.0), corner(1.0, 1.0, 0.0), corner(1.0, 1.0, 1.0), corner(0.0, 1.0, 1.0)];
        let wall = [corner(1.0, 0.0, 0.0), corner(1.0, 0.0, 1.0), corner(1.0, 1.0, 1.0), corner(1.0, 1.0, 0.0)];
        for f in [front, roof, wall] {
            rims.push(vec![f[0], f[1], f[2], f[3], f[0]]);
            faces.push((f, c.value));
        }
        let up = if c.value < 0.0 { [0.0, -0.9 * s, 0.0] } else { [0.0, 0.9 * s, 0.0] };
        let base = if c.value < 0.0 { corner(0.1, 0.9, 0.0) } else { corner(0.1, 0.1, 0.0) };
        board.turn(out, role_of(c.value), base, [0.9 * s, 0.0, 0.0], up);
        out.labels.push(board.label(Role::Main, at(-0.5, -0.5 - 0.6 * foot), format!("{} {}", signed(c), name_of(key))));
    }
    board.sided(out, &faces, ["射影の体積（正の向き）", "射影の体積（負の向き）"], None);
    out.line(board.line(Role::Aux, &rims));
    out.line(board.line(Role::Faint, &frames));
    if b.axes.len() < b.n {
        out.note(format!("{} 次元のうち、出てくる座標だけのカード。ほかの座標 3 つへの射影は 0", b.n));
    }
    let zero = b.coefs.iter().all(|c| c.1.value == 0.0);
    let volume = area_text(board, b);
    let short = match b.mixed {
        Some(_) => "ベクトル 3 本の外積には戻せない".to_string(),
        None if zero => "0（1 次従属）".into(),
        None if b.arms.len() == 3 => format!("体積 {volume}"),
        None => "射影の表だけ".into(),
    };
    out.labels.push(board.label(Role::Result, [left, top + 0.1 * side, 0.0], short));
    told(b, out);
    out.note(format!("カードは、座標 3 つずつへの射影。立方体の体積が係数の大きさで、係数の 2 乗の和 = 体積²（{volume} の 2 乗）"));
}
