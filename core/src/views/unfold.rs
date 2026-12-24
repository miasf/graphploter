//! 平面の 2 本のベクトルの向きつきの平行四辺形を、▶ で 4 枚に分けて、つぶして、まとめる図。
//! 性質だけで決めた写像の行（`views/axioms.rs`。文書 35 の DT3）と、外積の行（`views/exterior.rs`。文書 40）が使う。
//!
//! 動きは 1 つ: 2 本を座標の向きに分けた 4 枚のうち、同じ向きの 2 枚がつぶれ、残りの 2 枚が原点に集まる。[`Look::merge`] があれば、
//! 最後に裏返った 1 枚を差し引いて、もとの正方形と同じ高さの 1 枚にする。文は使う側が段ごとに渡す

use super::Row;
use crate::scene::{Arrow, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};

pub(super) type P = [f64; 2];

pub(super) fn cross(u: P, v: P) -> f64 {
    u[0] * v[1] - u[1] * v[0]
}

pub(super) fn plus(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

pub(super) fn mix(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// 角 `at` から u・v に張る平行四辺形
#[derive(Clone, Copy)]
struct Tile {
    at: P,
    u: P,
    v: P,
}

const NONE: P = [0.0, 0.0];

impl Tile {
    fn corners(&self) -> [P; 4] {
        [self.at, plus(self.at, self.u), plus(plus(self.at, self.u), self.v), plus(self.at, self.v)]
    }

    fn towards(&self, o: &Tile, t: f64) -> Tile {
        Tile { at: mix(self.at, o.at, t), u: mix(self.u, o.u, t), v: mix(self.v, o.v, t) }
    }

    fn flat(at: P) -> Tile {
        Tile { at, u: NONE, v: NONE }
    }
}

/// 図の決めごと
pub(super) struct Look {
    /// 段ごとの文（6 つ。[`Look::merge`] なら 7 つ）: 全体・u を分ける・v も分ける・同じ向きの 2 つは 0・残りは 2 つ・まとめる・1 枚に
    pub words: Vec<String>,
    /// 矢印の先の名前
    pub names: [String; 2],
    /// 真ん中の札
    pub value: String,
    pub handles: Vec<InputPoint>,
    /// 外積の図: 段の文を図の中にも書き、もとの正方形・回る矢印を重ね、最後に 1 枚にまとめる
    pub merge: bool,
}

/// 段ごとの、4 枚の置き方。並びは (u₁e₁, v₁e₁)・(u₁e₁, v₂e₂)・(u₂e₂, v₁e₁)・(u₂e₂, v₂e₂)
fn stages(u: P, v: P, merge: bool) -> Vec<[Tile; 4]> {
    let (u1, u2, v1, v2) = ([u[0], 0.0], [0.0, u[1]], [v[0], 0.0], [0.0, v[1]]);
    let zero = Tile::flat(NONE);
    let whole = [zero, Tile { at: NONE, u, v }, Tile { at: u, u: NONE, v }, zero];
    let first = [zero, Tile { at: NONE, u: u1, v }, Tile { at: u1, u: u2, v }, zero];
    let four = [Tile { at: NONE, u: u1, v: v1 }, Tile { at: v1, u: u1, v: v2 }, Tile { at: u1, u: u2, v: v1 }, Tile { at: plus(u1, v1), u: u2, v: v2 }];
    let two = [zero, Tile { at: v1, u: u1, v: v2 }, Tile { at: u1, u: u2, v: v1 }, Tile::flat(plus(u1, v1))];
    let home = [zero, Tile { at: NONE, u: u1, v: v2 }, Tile { at: NONE, u: u2, v: v1 }, zero];
    let mut out = vec![whole, first, four, two, home, home];
    if merge {
        // もとの正方形と同じ高さ 1 の、横が倍率の 1 枚
        out.push([zero, Tile { at: NONE, u: [cross(u, v), 0.0], v: [0.0, 1.0] }, zero, zero]);
    }
    out
}

/// 平行四辺形の図を `out` に描く
pub(super) fn area(row: &Row, u: P, v: P, look: Look, out: &mut Scene) {
    let at = |p: P| -> P3 { row.place(&[p[0], p[1], 0.0]) };
    let steps = stages(u, v, look.merge);
    // 向きで色を分ける: 正の側と負の側の層を作り、その向きでない平行四辺形は、つぶしておく
    let faces = |tiles: &[Tile; 4], sign: f64| -> Vec<f64> {
        tiles
            .iter()
            .flat_map(|t| {
                let c = t.corners();
                let c = if cross(t.u, t.v) * sign > 0.0 { c } else { [t.at; 4] };
                [c[0], c[1], c[2], c[0], c[2], c[3]].into_iter().flat_map(|p| at(p))
            })
            .collect()
    };
    let edges = |tiles: &[Tile; 4]| -> Vec<f64> {
        tiles.iter().flat_map(|t| { let c = t.corners(); [at(c[0]), at(c[1]), at(c[2]), at(c[3]), at(c[0]), BREAK] }).flatten().collect()
    };
    let (mut plus_side, mut minus_side, mut rims, mut texts, mut times, mut stage) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    const MOVE: usize = 12;
    const REST: usize = 10;
    for (j, (tiles, text)) in steps.iter().zip(&look.words).enumerate() {
        let mut push = |t: &[Tile; 4]| {
            plus_side.extend(faces(t, 1.0));
            minus_side.extend(faces(t, -1.0));
            rims.extend(edges(t));
            texts.push(text.clone());
            times.push(times.len() as f64);
            stage.push(j);
        };
        if j > 0 {
            let before = &steps[j - 1];
            for m in 1..=MOVE {
                let t = m as f64 / MOVE as f64;
                let t = t * t * (3.0 - 2.0 * t);
                push(&[0, 1, 2, 3].map(|i| before[i].towards(&tiles[i], t)));
            }
        }
        (0..REST).for_each(|_| push(tiles));
    }
    let count = times.len();
    let size = plus_side.len() / count;
    let layer = |data: &[f64], n: usize, role| Layer { role, points: data[..n].to_vec(), ..Default::default() };
    let green = out.fill(layer(&plus_side, size, Role::Main).named("正の向き（u から v へ左回り）"));
    let red = out.fill(layer(&minus_side, size, Role::Warn).named("負の向き"));
    let rim = out.line(layer(&rims, rims.len() / count, Role::Aux));
    let o = at(NONE);
    if look.merge {
        let c = [NONE, [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(at);
        out.fill(Layer::new(Role::Faint, &[c[0], c[1], c[2], c[0], c[2], c[3]]).named("もとの正方形 e₁∧e₂"));
        out.line(Layer::new(Role::Faint, &[c[0], c[1], c[2], c[3], c[0]]));
    } else {
        // v を u の向きにずらしても、面積は同じ
        let long = 40.0 / u[0].hypot(u[1]).max(1e-9);
        let (far, near) = (plus(v, [u[0] * long, u[1] * long]), plus(v, [-u[0] * long, -u[1] * long]));
        out.line(Layer { role: Role::Faint, points: [at(near), at(far)].concat(), ..Default::default() }.named("v をこの線の上でずらしても、値は同じ"));
    }
    let first = out.arrows.len();
    for (p, tag) in [(u, &look.names[0]), (v, &look.names[1])] {
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: o, to: at(p), tag: tag.clone() });
    }
    out.handles.extend(look.handles);
    let half = plus(u, v);
    let mut tracks = Vec::new();
    let track = |target, data| Track { target, part: Part::All, data };
    if look.merge {
        turn(row, u, v, out);
        // 図の中の、今の段の式と値: 長さ 0 の矢印の札を、段ごとに 1 つずつ見せる
        let below = at([0.5 * half[0].clamp(-8.0, 8.0), [0.0, u[1], v[1], half[1]].into_iter().fold(0.0, f64::min) - 0.7]);
        let steady: Vec<f64> = out.arrows[first..].iter().flat_map(|a| a.from.into_iter().chain(a.to)).collect();
        for w in &look.words {
            out.arrows.push(Arrow { role: Role::Aux, tone: 0, from: below, to: below, tag: w.clone() });
        }
        let data = stage.iter().flat_map(|now| {
            let words = (0..look.words.len()).flat_map(move |j| if j == *now { [below, below].concat() } else { vec![f64::NAN; 6] });
            steady.iter().copied().chain(words).collect::<Vec<_>>()
        });
        tracks.push(track(Target::Arrows, data.collect()));
        out.labels.push(Label { at: at(inside(row, u, v, look.value.chars().count())), text: look.value, role: Role::Result });
    } else {
        out.labels.push(Label { at: at([0.5 * half[0], 0.5 * half[1]]), text: look.value, role: Role::Result });
    }
    tracks.extend([track(Target::Fills(green), plus_side), track(Target::Fills(red), minus_side), track(Target::Lines(rim), rims)]);
    out.frames = Some(Frames { name: "導く順".into(), times, at: 0, tracks, texts });
}

/// 値の札（`count` 字）の左の端: 平行四辺形の真ん中に収まればそこ、細くて辺に重なるなら、右の外へ引き出す
fn inside(row: &Row, u: P, v: P, count: usize) -> P {
    // 2D では、計算する範囲は見えている範囲の 1.5 倍（web の flatView.ts）
    let seen = if row.flat { 1.5 } else { 1.0 };
    let (wide, high) = ((row.view[1] - row.view[0]) / seen, (row.view[3] - row.view[2]) / seen);
    // 字の大きさを、画面の幅 1000・高さ 800 ほどの割合で見積もる
    let (length, height) = ((count as f64 * 7.5 + 16.0) / 1000.0 * wide, 34.0 / 800.0 * high);
    let area = cross(u, v).abs();
    // 真ん中を通る横の幅・縦の幅
    let across = area / u[1].abs().max(v[1].abs()).max(1e-9);
    let up = area / u[0].abs().max(v[0].abs()).max(1e-9);
    let middle = [0.5 * (u[0] + v[0]), 0.5 * (u[1] + v[1])];
    // 上下の行でも辺に当たらないだけの余裕
    if across > 1.25 * length && up > 1.5 * height {
        return [middle[0] - 0.5 * length, middle[1]];
    }
    let right = [NONE, u, v, plus(u, v)].into_iter().fold(NONE, |a, b| if b[0] > a[0] { b } else { a });
    [right[0] + 0.03 * wide, right[1] - 0.5 * height]
}

/// 回る矢印の弧（`n` 等分）の、終わりの何番目からを、矢じりの付いたまっすぐな矢印にするか。矢じりは矢印の長さで縮むので、短い弧では
/// 終わりの 4 割、長い弧では折れて見えないように 25° ほど
pub(super) fn head_of(angle: f64, n: usize) -> usize {
    n - (n as f64 * (0.45 / angle.abs().max(1e-9)).clamp(0.15, 0.4)).round() as usize
}

/// u から v へ回る矢印（つぶれていれば、長さ 0 のまま置く。物の数を変えない）
fn turn(row: &Row, u: P, v: P, out: &mut Scene) {
    let at = |p: P| -> P3 { row.place(&[p[0], p[1], 0.0]) };
    let (a, b) = (u[1].atan2(u[0]), v[1].atan2(v[0]));
    let mut angle = b - a;
    while angle > std::f64::consts::PI {
        angle -= std::f64::consts::TAU;
    }
    while angle < -std::f64::consts::PI {
        angle += std::f64::consts::TAU;
    }
    let area = cross(u, v);
    let size = if area.abs() > 1e-9 { 0.35 * u[0].hypot(u[1]).min(v[0].hypot(v[1])) } else { 0.0 };
    let role = if area >= 0.0 { Role::Main } else { Role::Warn };
    const N: usize = 24;
    let arc: Vec<P> = (0..=N).map(|k| a + angle * k as f64 / N as f64).map(|x| [size * x.cos(), size * x.sin()]).collect();
    let head = head_of(angle, N);
    out.line(Layer { role, points: arc[..=head].iter().flat_map(|p| at(*p)).collect(), ..Default::default() }.named("回る向き"));
    out.arrows.push(Arrow { role, tone: 0, from: at(arc[head]), to: at(arc[N]), tag: String::new() });
}

/// 空間の 3 本のベクトルの平行六面体の図
pub(super) struct Solid {
    /// 列 $Te_1,Te_2,Te_3$
    pub columns: [[f64; 3]; 3],
    pub names: [String; 3],
    pub value: String,
    pub handles: Vec<InputPoint>,
}

/// 3 次の外積: 27 項のうち残る 6 項（置換）を、座標の向きの箱として 1 つずつ足す
pub(super) fn volume(row: &Row, s: Solid, out: &mut Scene) {
    let at = |p: [f64; 3]| -> P3 { row.place(&p) };
    let add = |a: [f64; 3], b: [f64; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    // 角 o から 3 本に張る箱の、面の三角形（12 個）と辺
    let corner = |v: &[[f64; 3]; 3], k: usize| (0..3).filter(|j| k >> j & 1 == 1).fold([0.0; 3], |p, j| add(p, v[j]));
    let box_faces = |v: &[[f64; 3]; 3]| -> Vec<P3> {
        let mut points = Vec::with_capacity(36);
        for j in 0..3 {
            let (a, b) = (1usize << ((j + 1) % 3), 1usize << ((j + 2) % 3));
            for side in [0, 1usize << j] {
                let c = [side, side | a, side | a | b, side | b].map(|k| at(corner(v, k)));
                points.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            }
        }
        points
    };
    let box_edges = |v: &[[f64; 3]; 3]| -> Vec<P3> {
        (0..8usize).flat_map(|k| (0..3).filter(move |j| k >> j & 1 == 0).map(move |j| (k, k | 1 << j))).flat_map(|(a, b)| [at(corner(v, a)), at(corner(v, b)), BREAK]).collect()
    };
    let unit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    out.line(Layer::new(Role::Faint, &box_edges(&unit)).named("もとの立方体 e₁∧e₂∧e₃"));
    out.line(Layer::new(Role::Aux, &box_edges(&s.columns)).named("平行六面体の辺"));
    // 項: 置換 σ ごとに、列 k から e_σ(k) の成分を取った箱
    let all: Vec<Vec<usize>> = (1..=6).filter_map(|r| crate::permutation::unrank(3, r)).collect();
    let entries: Vec<f64> = (0..9).map(|c| s.columns[c % 3][c / 3]).collect();
    let term = |p: &[usize]| -> f64 { (0..3).map(|k| s.columns[k][p[k] - 1]).product::<f64>() * if crate::permutation::inversions(p) % 2 == 0 { 1.0 } else { -1.0 } };
    let values: Vec<f64> = all.iter().map(|p| term(p)).collect();
    let sides = |p: &[usize]| -> [[f64; 3]; 3] {
        [0, 1, 2].map(|k| {
            let mut v = [0.0; 3];
            v[p[k] - 1] = s.columns[k][p[k] - 1];
            v
        })
    };
    let whole = box_faces(&s.columns);
    let total: f64 = values.iter().sum();
    // コマ: 全体 → 6 項 → まとめ。正の項と負の項で層を分け、出ていないほうは 1 点につぶす
    let boxes: Vec<(Vec<P3>, bool)> = std::iter::once((whole.clone(), total >= 0.0)).chain(all.iter().zip(&values).map(|(p, v)| (box_faces(&sides(p)), *v >= 0.0))).chain([(whole, total >= 0.0)]).collect();
    let side = |k: usize, positive: bool| -> Vec<P3> { if boxes[k].1 == positive { boxes[k].0.clone() } else { vec![at([0.0; 3]); 36] } };
    let mut tracks = Vec::new();
    for (positive, role, name) in [(true, Role::Main, "正の向き（右手の並び）"), (false, Role::Warn, "負の向き（左手の並び）")] {
        let k = out.fill(Layer::new(role, &side(0, positive)).named(name));
        tracks.push(Track { target: Target::Fills(k), part: Part::All, data: (0..boxes.len()).flat_map(|k| side(k, positive)).flatten().collect() });
    }
    // 転置した番号の読み（列 k から行 σ(k)）は、行列の駒の図と同じ書き方にそろえる
    let (partial, mut texts) = super::permutation::progress(&all, &entries, 3, true, &values);
    texts.insert(0, format!("{}: 27 項に分けると、同じ e を 2 回含む 21 項は 0。残る 6 項を足す", s.names.join("∧")));
    texts.push(format!("まとめると {}（もとの立方体の {} 倍）", s.value, crate::limit::number_text((total * 1e4).round() / 1e4)));
    let steps: Vec<f64> = (0..boxes.len()).map(|k| k as f64).collect();
    let mut ys = vec![0.0];
    ys.extend(partial);
    ys.push(total);
    out.graphs.push(crate::scene::MiniSeries { title: "ここまでの倍率".into(), xs: steps.clone(), series: vec![crate::scene::Series { name: "和".into(), ys }], log: [false; 2], follow: crate::scene::Follow::Frames });
    let o = at([0.0; 3]);
    for (p, tag) in s.columns.iter().zip(&s.names) {
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: o, to: at(*p), tag: tag.clone() });
    }
    out.handles.extend(s.handles);
    let far = corner(&s.columns, 7);
    out.labels.push(Label { at: at(far.map(|x| 0.5 * x)), text: s.value, role: Role::Result });
    out.frames = Some(Frames { name: "項".into(), times: steps, at: 0, tracks, texts });
}
