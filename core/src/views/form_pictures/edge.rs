//! 鎖と縁の図。
//!
//! - [`stokes`]: 範囲を小さい四角に分け、それぞれの縁を一回りする矢印を描く。▶ で隣どうしをくっつけると、向きが逆の 2 本ずつが消え、外の縁だけが残る。
//!   右に、縁の片ごとの寄与の棒（行の下に出している値と同じもの）と、縁の合計・中の積分の値の棒
//! - [`cards`]: 4 次元以上の範囲の縁の面を 1 枚ずつのカードに。向かい合う面を上下に並べ、寄与の大きさで色を付ける
//! - [`chain`]: 鎖の片ごとの向きの矢印と重み

use super::{add, by, norm, number, signed, sub, Board, V};
use crate::forms::picture::{Drawn, Patch, Share};
use crate::scene::{Frames, Label, Layer, Palette, Part, Role, Scene, Target, Track};

/// 小さい四角の 1 辺の数の上限（コマの全部の点を画面に渡すので、これより多いとメモリに収まらない）
const MANY: f64 = 64.0;

/// ▶ の最後の段（外の縁だけが残った絵）のコマの数
const LAST: usize = 10;

/// 小さい四角の 1 辺（道の点と、向き）
struct Side {
    path: Vec<V>,
    /// 四角の真ん中（離して描くときに、寄せる先）
    center: V,
    /// 逆向きの相手がある（か、1 点につぶれている）
    gone: bool,
}

/// 範囲の片を 1 辺 `n` 個に分けた小さい四角の辺
fn sides(patches: &[Patch], n: usize) -> Vec<Side> {
    let fine = (24 / n).max(3);
    let mut out: Vec<Side> = Vec::new();
    for c in patches {
        for j in 0..n {
            for i in 0..n {
                let at = |s: f64, t: f64| [(i as f64 + s) / n as f64, (j as f64 + t) / n as f64];
                let mut corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                if c.weight < 0.0 {
                    corners.reverse();
                }
                let center = c.points(&at(0.5, 0.5))[0];
                for k in 0..4 {
                    let (a, b): ([f64; 2], [f64; 2]) = (corners[k], corners[(k + 1) % 4]);
                    let path: Vec<f64> = (0..=fine).map(|m| m as f64 / fine as f64).flat_map(|t| at(a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]))).collect();
                    out.push(Side { path: c.points(&path), center, gone: false });
                }
            }
        }
    }
    // 向きが逆で重なる 2 本を見つける
    let size = extent(out.iter().flat_map(|s| &s.path)).map_or(1.0, |b| norm(sub(b[1], b[0])));
    let near = |a: V, b: V| norm(sub(a, b)) < 1e-6 * size;
    for a in 0..out.len() {
        if out[a].gone {
            continue;
        }
        let middle = out[a].path[out[a].path.len() / 2];
        if near(out[a].path[0], *out[a].path.last().unwrap_or(&middle)) && near(out[a].path[0], middle) {
            out[a].gone = true;
            continue;
        }
        let hit = (a + 1..out.len()).find(|b| !out[*b].gone && out[a].path.iter().zip(out[*b].path.iter().rev()).all(|(p, q)| near(*p, *q)));
        if let Some(b) = hit {
            out[a].gone = true;
            out[b].gone = true;
        }
    }
    out
}

/// 点の集まりを囲む箱
fn extent<'p>(points: impl Iterator<Item = &'p V>) -> Option<[V; 2]> {
    let mut out: Option<[V; 2]> = None;
    for p in points.filter(|p| p.iter().all(|x| x.is_finite())) {
        let [a, b] = out.get_or_insert([*p, *p]);
        for k in 0..3 {
            a[k] = a[k].min(p[k]);
            b[k] = b[k].max(p[k]);
        }
    }
    out
}

/// 道の途中の矢じり（線 2 本）。`dir` に直角な向きは、面の真ん中 `center` の側から決める
fn barbs(path: &[V], center: V, size: f64) -> [V; 3] {
    let m = path.len() / 2;
    let (a, b) = (path[m.saturating_sub(1)], path[(m + 1).min(path.len() - 1)]);
    let d = sub(b, a);
    let long = norm(d);
    if long < 1e-12 {
        return [path[m]; 3];
    }
    let d = by(d, 1.0 / long);
    let inward = sub(center, path[m]);
    let side = sub(inward, by(d, super::dot(inward, d)));
    let side = by(side, size / norm(side).max(1e-12));
    let tip = add(path[m], by(d, 0.6 * size));
    let back = add(path[m], by(d, -0.6 * size));
    [add(back, by(side, 0.7)), tip, sub(back, by(side, 0.7))]
}

pub(super) fn stokes(board: &Board, d: &Drawn, out: &mut Scene) {
    let Some((dims, inside)) = &d.whole else { return };
    if *dims >= 4 {
        cards(board, d, out);
        return;
    }
    let mut area = None;
    if d.n <= 3 && !d.cells.is_empty() {
        area = extent(d.cells.iter().flat_map(outline).collect::<Vec<_>>().iter().flatten());
        let split = *dims == 2 && !inside.is_empty();
        if split {
            loops(board, inside, out);
        }
        let line = kept(board, d, out);
        if split {
            // 残る縁は、打ち消しが終わってから見せる（▶ の前から見えていると、何が残ったのかが分からない）
            appear(out, line);
        }
    }
    bars(board, d, area, out);
}

/// 縁の片の形（1 次元なら曲線、2 次元なら 4 辺、点はそのまま）
fn outline(c: &Patch) -> Vec<Vec<V>> {
    const N: usize = 96;
    let line = |f: &dyn Fn(f64) -> Vec<f64>| c.points(&(0..=N).flat_map(|k| f(k as f64 / N as f64)).collect::<Vec<_>>());
    match c.dims {
        0 => vec![c.points(&[])],
        1 => vec![line(&|t| vec![t])],
        2 => (0..=4).flat_map(|k| { let s = k as f64 / 4.0; [line(&|t| vec![s, t]), line(&|t| vec![t, s])] }).collect(),
        _ => (0..3).flat_map(|k| (0..4).map(move |m| (k, m))).map(|(k, m)| line(&|t| { let mut p = vec![(m & 1) as f64, (m >> 1) as f64]; p.insert(k, t); p })).collect(),
    }
}

/// 縁の線と矢じりを、最後の段のコマだけに出す
fn appear(out: &mut Scene, line: usize) {
    let (size, arrows) = (out.lines[line].len() as f64, out.arrows.len() as f64);
    let Some(f) = &mut out.frames else { return };
    let n = f.times.len();
    let shown = |all: f64| (0..n).flat_map(|k| [0.0, if k + LAST >= n { all } else { 0.0 }]).collect();
    f.tracks.push(Track { target: Target::Lines(line), part: Part::Shown, data: shown(size) });
    if arrows > 0.0 {
        f.tracks.push(Track { target: Target::Arrows, part: Part::Shown, data: shown(arrows) });
    }
}

/// 残る縁と、その向き（線の層の番号を返す）
fn kept(board: &Board, d: &Drawn, out: &mut Scene) -> usize {
    let runs: Vec<Vec<V>> = d.cells.iter().filter(|c| c.dims > 0).flat_map(outline).collect();
    let role = if d.dims == 1 { Role::Result } else { Role::Aux };
    let line = out.line(board.line(role, &runs).named("残る縁 ∂M"));
    if d.dims == 1 {
        d.cells.iter().for_each(|c| heads(board, c, &[0.12, 0.62], Role::Result, out));
    }
    for c in d.cells.iter().filter(|c| c.dims == 0) {
        let p = c.points(&[])[0];
        out.point(Layer::new(if c.weight < 0.0 { Role::Warn } else { Role::Result }, &[board.at(p)]));
        out.labels.push(Label { at: board.at(p), text: if c.weight < 0.0 { "−" } else { "+" }.into(), role: Role::Result });
    }
    line
}

/// 曲線の片の上の、向きの矢じり（重みが負なら逆向き）
fn heads(board: &Board, c: &Patch, at: &[f64], role: Role, out: &mut Scene) {
    for t in at {
        let p = c.points(&[t - 0.05, t + 0.05]);
        let (a, b) = if c.weight < 0.0 { (p[1], p[0]) } else { (p[0], p[1]) };
        out.arrows.push(board.arrow(role, a, b, ""));
    }
}

/// 小さい四角の縁と、打ち消しの ▶
fn loops(board: &Board, inside: &[Patch], out: &mut Scene) {
    let asked = board.row.settings.number("fpn", 4.0).round().max(1.0);
    let n = asked.min(MANY) as usize;
    if asked > MANY {
        out.note(format!("四角は 1 辺 {MANY} 個で描いています（{asked} 個では、全部のコマの点が多すぎて画面に渡せません）"));
    }
    let list = sides(inside, n);
    let count = list.iter().filter(|s| s.gone).count();
    // apart: 四角どうしの離れ具合、left: 打ち消す辺の残り
    let frame = |apart: f64, left: f64, outer: f64| -> Vec<f64> {
        let mut points: Vec<V> = Vec::new();
        for s in &list {
            let keep = if s.gone { left } else { outer };
            let middle = s.path[s.path.len() / 2];
            let moved: Vec<V> = s.path.iter().map(|p| add(middle, by(sub(*p, middle), keep))).map(|p| add(s.center, by(sub(p, s.center), 1.0 - apart))).collect();
            if keep <= 0.0 {
                points.extend(vec![[f64::NAN; 3]; moved.len() + 5]);
                continue;
            }
            points.extend(&moved);
            points.push([f64::NAN; 3]);
            let long: f64 = s.path.windows(2).map(|w| norm(sub(w[1], w[0]))).sum();
            points.extend(barbs(&moved, s.center, 0.16 * keep * long.min(2.0 * norm(sub(s.center, middle)))));
            points.push([f64::NAN; 3]);
        }
        points.iter().flat_map(|p| if p[0].is_nan() { [f64::NAN; 3] } else { board.at(*p) }).collect()
    };
    let smooth = |k: usize, of: usize| { let t = k as f64 / of as f64; t * t * (3.0 - 2.0 * t) };
    const GAP: f64 = 0.2;
    let words = [
        format!("小さい四角 {} 枚の縁を、それぞれ同じ向きに一回りする", n * n * inside.len()),
        "隣どうしの四角をくっつける".to_string(),
        format!("くっついた辺 {count} 本は、2 本ずつ向きが逆なので、足すと 0"),
        "打ち消す相手のいない、外の縁だけが残る".to_string(),
    ];
    let mut data = Vec::new();
    let mut texts = Vec::new();
    let mut push = |f: Vec<f64>, k: usize| {
        data.extend(f);
        texts.push(words[k].clone());
    };
    (0..6).for_each(|_| push(frame(GAP, 1.0, 1.0), 0));
    (1..=10).for_each(|k| push(frame(GAP * (1.0 - smooth(k, 10)), 1.0, 1.0), 1));
    (1..=12).for_each(|k| push(frame(0.0, 1.0 - smooth(k, 12), 1.0), 2));
    (0..LAST).for_each(|_| push(frame(0.0, 0.0, 1.0), 3));
    let layer = out.line(Layer { role: Role::Main, points: frame(GAP, 1.0, 1.0), ..Default::default() }.named("小さい四角の縁"));
    let total = texts.len();
    out.frames = Some(Frames { name: "打ち消し".into(), times: (0..total).map(|k| k as f64).collect(), at: 0, tracks: vec![Track { target: Target::Lines(layer), part: Part::All, data }], texts });
}

/// 寄与の棒。範囲の図 `area` の右に、上から 1 段ずつ（正は右へ、負は左へ）。名前と値は棒の右に 1 行で書くので、狭い画面でも字が重ならない
fn bars(board: &Board, d: &Drawn, area: Option<[V; 2]>, out: &mut Scene) {
    let v = board.row.view;
    // 空間の図では、段を縦（z）に重ねる
    let up = if d.n == 3 && !board.row.flat { 2 } else { 1 };
    let [lo, hi] = area.unwrap_or([[v[0] + 0.1 * (v[1] - v[0]), v[2] + 0.35 * (v[3] - v[2]), 0.0], [v[0] + 0.3 * (v[1] - v[0]), v[2] + 0.65 * (v[3] - v[2]), 0.0]]);
    let size = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(1e-9);
    let mut list: Vec<(Share, Role)> = d.shares.iter().map(|s| (s.clone(), if s.value < 0.0 { Role::Warn } else { Role::Main })).collect();
    let single = d.shares.len();
    list.extend(d.total.iter().map(|s| (Share { label: "縁の合計".into(), ..s.clone() }, Role::Result)));
    list.extend(d.other.iter().map(|s| (Share { label: "中 ∫dω".into(), ..s.clone() }, Role::Result)));
    let most = list.iter().map(|x| x.0.value.abs()).filter(|x| x.is_finite()).fold(0.0, f64::max);
    let mut top = super::nice(most);
    if top < most {
        top = super::nice(2.0 * most);
    }
    let reach = 0.5 * size;
    let zero = if area.is_some() { hi[0] + 0.15 * size + reach } else { lo[0] + reach };
    let long = if most > 0.0 { reach / top } else { 0.0 };
    // 段の高さは、字 1 行が入るだけ。全部の段の真ん中を、範囲の真ん中にそろえる
    let step = (0.24 * size).max(0.03 * (v[3] - v[2]));
    let rows = list.len() as f64 + 0.4;
    let first = 0.5 * (lo[up] + hi[up]) + 0.5 * rows * step;
    let place = |x: f64, h: f64| -> V {
        let mut p = if up == 2 { [x, 0.5 * (lo[1] + hi[1]), 0.0] } else { [x, 0.0, 0.0] };
        p[up] = h;
        p
    };
    // 札の字の真ん中は、置いた点より少し上に来る
    let drop = 0.009 * (v[3] - v[2]);
    let mut faces: [Vec<[V; 4]>; 3] = Default::default();
    for (k, (s, role)) in list.iter().enumerate() {
        let middle = first - (k as f64 + 0.5 + if k >= single { 0.4 } else { 0.0 }) * step;
        let x = zero + if s.value.is_finite() { s.value * long } else { 0.0 };
        let half = 0.32 * step;
        faces[match role { Role::Main => 0, Role::Warn => 1, _ => 2 }].push([place(zero, middle - half), place(x, middle - half), place(x, middle + half), place(zero, middle + half)]);
        out.labels.push(Label { at: board.at(place(zero + reach, middle - drop)), text: format!("{} → {}", s.label, signed(&s.text, s.value)), role: *role });
    }
    out.line(board.line(Role::Faint, &[vec![place(zero, first), place(zero, first - rows * step)]]));
    for (f, (role, name)) in faces.iter().zip([(Role::Main, "正の寄与"), (Role::Warn, "負の寄与"), (Role::Result, "合計")]) {
        // 正と負の層をいつも両方置く（凡例の行の数を変えない）
        let empty = [[place(zero, first); 4]];
        out.fill(board.faces(role, if f.is_empty() { &empty } else { f }).named(name));
    }
}

/// 4 次元以上の範囲の縁: 面 1 つを 1 枚のカードに
pub(super) fn cards(board: &Board, d: &Drawn, out: &mut Scene) {
    if d.shares.is_empty() {
        return;
    }
    // 同じ文字を止めた面（x_1 = 1 と x_1 = 0）を、上下に並べる
    let head = |s: &Share| s.label.rsplit_once(" = ").map_or(s.label.clone(), |x| x.0.to_string());
    let mut groups: Vec<(String, usize)> = Vec::new();
    let mut places = Vec::new();
    for s in &d.shares {
        let h = head(s);
        let k = groups.iter().position(|g| g.0 == h).unwrap_or_else(|| {
            groups.push((h, 0));
            groups.len() - 1
        });
        places.push((k, groups[k].1));
        groups[k].1 += 1;
    }
    let deep = groups.iter().map(|g| g.1).max().unwrap_or(1);
    let (w, h, gap) = (3.2, 2.2, 0.5);
    let wide = groups.len() as f64 * (w + gap) - gap;
    let tall = deep as f64 * (h + gap) - gap;
    let corner = |(k, j): (usize, usize)| [k as f64 * (w + gap) - 0.5 * wide, 0.5 * tall - h - j as f64 * (h + gap), 0.0];
    let most = d.shares.iter().map(|s| s.value.abs()).filter(|x| x.is_finite()).fold(0.0, f64::max).max(1e-300);
    let (mut faces, mut colors, mut rims) = (Vec::new(), Vec::new(), Vec::new());
    for (s, at) in d.shares.iter().zip(&places) {
        let c = corner(*at);
        let own = [c, add(c, [w, 0.0, 0.0]), add(c, [w, h, 0.0]), add(c, [0.0, h, 0.0])];
        faces.push(own);
        colors.extend([if s.value.is_finite() { s.value as f32 } else { 0.0 }; 6]);
        rims.push(vec![own[0], own[1], own[2], own[3], own[0]]);
        out.labels.push(Label { at: board.at(add(c, [0.08 * w, 0.52 * h, 0.0])), text: s.label.clone(), role: Role::Main });
        out.labels.push(Label { at: board.at(add(c, [0.08 * w, 0.14 * h, 0.0])), text: signed(&s.text, s.value), role: Role::Main });
    }
    let total = d.total.as_ref().map(|t| format!("縁の合計 {}", signed(&t.text, t.value)));
    let inner = d.other.as_ref().map(|t| format!("中の積分 {}", signed(&t.text, t.value)));
    let line: Vec<String> = total.into_iter().chain(inner).collect();
    out.labels.push(Label { at: board.at([-0.5 * wide, -0.5 * tall - 0.9, 0.0]), text: line.join("、"), role: Role::Result });
    let fill = out.fill(Layer { range: Some((-most, most)), ..board.faces(Role::Main, &faces).colored(colors, Palette::Diverging) });
    out.line(board.line(Role::Aux, &rims));
    // ▶ 1 枚ずつ足す
    let mut sum = 0.0;
    let mut texts = vec!["▶ で、面を 1 枚ずつ足す".to_string()];
    for s in &d.shares {
        sum += s.value;
        texts.push(format!("{} まで足すと {}", s.label, signed(&number(sum), (sum * 1e4).round())));
    }
    let frames = texts.len();
    let shown = (0..frames).flat_map(|k| [0.0, 6.0 * k as f64]).collect();
    out.frames = Some(Frames { name: "面の枚数".into(), times: (0..frames).map(|k| k as f64).collect(), at: frames - 1, tracks: vec![Track { target: Target::Fills(fill), part: Part::Shown, data: shown }], texts });
    out.note(format!("縁は、{} 次元の面 {} 枚。上下に並べた 2 枚は向かい合う面で、外へ向く向きが逆なので、同じ形式でも符号が逆に入る", d.dims, d.shares.len()));
}

/// 鎖の片ごとの、向きの矢印と重み
pub(super) fn chain(board: &Board, d: &Drawn, out: &mut Scene) {
    if d.n > 3 || d.cells.is_empty() {
        out.note("片の図は、平面と空間の鎖だけ描きます");
        return;
    }
    for (k, c) in d.cells.iter().enumerate() {
        let tone = if d.cells.len() > 1 { k as u8 + 1 } else { 0 };
        let role = Role::Main;
        let name = if c.label.is_empty() { format!("{} 番目の片", k + 1) } else { c.label.clone() };
        let weight = signed(&c.weight_text, c.weight);
        let text = match d.shares.get(k) {
            Some(s) => format!("{name}（重み {weight}）→ {}", signed(&s.text, s.value)),
            None => format!("{name}（重み {weight}）"),
        };
        let first = out.arrows.len();
        let at = match c.dims {
            0 => {
                let p = c.points(&[])[0];
                out.point(Layer::new(role, &[board.at(p)]).tone(tone));
                p
            }
            1 => {
                out.line(board.line(role, &outline(c)).tone(tone));
                heads(board, c, &[0.2, 0.55, 0.9], role, out);
                // 名前は、番号の偶奇で上の端と下の端に分ける（隣の片の名前と重なりにくいように）
                let run = outline(c).concat();
                let up = if k % 2 == 0 { 1.0 } else { -1.0 };
                let end = run.iter().copied().filter(|p| p[1].is_finite()).max_by(|a, b| (up * a[1]).total_cmp(&(up * b[1]))).unwrap_or([0.0; 3]);
                add(end, [0.0, if up > 0.0 { 0.005 } else { -0.035 } * board.size()[1], 0.0])
            }
            2 => {
                out.line(board.line(role, &outline(c)).tone(tone));
                // 中を回る矢印: 媒介変数の左回り（重みが負なら逆）
                let sign = if c.weight < 0.0 { -1.0 } else { 1.0 };
                board.whirl(out, role, |t| c.points(&[0.5 + 0.2 * (5.2 * t).cos(), 0.5 + 0.2 * sign * (5.2 * t).sin()])[0]);
                c.points(&[0.5, 0.5])[0]
            }
            _ => {
                out.line(board.line(role, &outline(c)).tone(tone));
                c.points(&vec![0.5; c.dims])[0]
            }
        };
        out.arrows[first..].iter_mut().for_each(|a| a.tone = tone);
        out.labels.push(Label { at: board.at(at), text, role: Role::Main });
    }
    if let Some(t) = &d.total {
        let low = extent(d.cells.iter().flat_map(outline).collect::<Vec<_>>().iter().flatten()).map_or([0.0; 3], |b| [b[0][0], b[0][1] - 0.09 * board.size()[1], b[0][2]]);
        out.labels.push(Label { at: board.at(low), text: format!("合計 {}", signed(&t.text, t.value)), role: Role::Result });
    }
    out.note("矢印は、符号まで入れた向き（重みが負の片は、もとの向きと逆）。重み 2 は、同じ片を 2 度数える");
}
