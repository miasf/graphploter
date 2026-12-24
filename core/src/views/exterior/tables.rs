//! 升の図: 2 本の外積の展開の表・3 本の 6 項・小行列式の升と使う行と列。
//!
//! 符号と、同じ番号が消えるかは、`fieldnum::exterior::sorted` に聞く（ここで決めない）

use fieldnum::exterior as core;

use super::board::{factor, number, role_of, signed, Board, Stages, V};
use super::space::part;
use super::{name_of, Look, PICK};
use crate::exterior::picture::{Block, Minors, Num};
use crate::scene::{Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, P3};

/// 升の並び: 左上の角と、升の大きさ
#[derive(Clone, Copy)]
struct Grid {
    left: f64,
    top: f64,
    w: f64,
    h: f64,
}

impl Grid {
    /// 升 (i 行, j 列) の、内側へ `inset` だけ縮めた角（左下・右下・右上・左上）
    fn cell(&self, i: f64, j: f64, inset: f64) -> [V; 4] {
        let (x0, x1) = (self.left + j * self.w + inset * self.h, self.left + (j + 1.0) * self.w - inset * self.h);
        let (y0, y1) = (self.top - (i + 1.0) * self.h + inset * self.h, self.top - i * self.h - inset * self.h);
        [[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]]
    }

    /// 升の中の、字を置く所（`down` は上からの割合）
    fn text(&self, i: f64, j: f64, down: f64) -> V {
        [self.left + (j + 0.04) * self.w, self.top - (i + down) * self.h, 0.0]
    }

    /// `rows` × `cols` の格子の線
    fn lines(&self, i0: f64, j0: f64, rows: usize, cols: usize) -> Vec<Vec<V>> {
        let (x, y) = (|j: f64| self.left + (j0 + j) * self.w, |i: f64| self.top - (i0 + i) * self.h);
        let (m, n) = (rows as f64, cols as f64);
        (0..=rows).map(|i| vec![[x(0.0), y(i as f64), 0.0], [x(n), y(i as f64), 0.0]]).chain((0..=cols).map(|j| vec![[x(j as f64), y(0.0), 0.0], [x(j as f64), y(m), 0.0]])).collect()
    }
}

/// 表示範囲の真ん中に、横 `cols`・縦 `rows` 升の表を置く（場所と大きさは、行に覚えさせる）
fn grid(board: &Board, out: &mut Scene, rows: f64, cols: f64, tall: f64) -> Grid {
    let v = board.row.view;
    let [wide, high] = board.size();
    let w = 0.88 * wide / cols;
    let h = (0.8 * high / rows).min(tall * w);
    let w = w.min(3.2 * h);
    let round = |x: f64| (x * 1e3).round() / 1e3;
    Grid {
        left: board.kept(out, "extx", round(0.5 * (v[0] + v[1]) - 0.5 * cols * w)),
        top: board.kept(out, "exty", round(0.5 * (v[2] + v[3]) + 0.5 * rows * h)),
        w: board.kept(out, "extw", round(w)).abs().max(1e-6),
        h: board.kept(out, "exth", round(h)).abs().max(1e-6),
    }
}

fn picked(board: &Board, count: usize, start: usize) -> usize {
    let k = board.row.settings.number(PICK, start as f64);
    if k >= 0.0 && (k as usize) < count { k as usize } else { start }
}

/// 升の全部を、たたいて選べるようにする（色の無い層）
fn tappable(board: &Board, faces: &[[V; 4]], out: &mut Scene) {
    let mut layer = board.quads(Role::Faint, faces);
    layer.pieces = (0..faces.len()).map(|k| 6 * k as u32).collect();
    layer.tags = vec![String::new(); faces.len()];
    layer.pick = PICK.into();
    out.fill(layer);
}

/// 2 本の外積を、成分ごとに分けた表。▶ で、同じ番号の升が消え、左下の升が右上へ重なって符号が変わり、番号の組ごとに 1 つの数になる
pub(super) fn table(board: &Board, b: &Block, look: &Look, out: &mut Scene) {
    let m = b.axes.len();
    let (u, v) = (&b.arms[0], &b.arms[1]);
    let g = grid(board, out, m as f64 + 1.0, m as f64 + 1.0, 0.55);
    let cells: Vec<(usize, usize)> = (0..m).flat_map(|i| (0..m).map(move |j| (i, j))).collect();
    let start = cells.iter().position(|(i, j)| i < j).unwrap_or(0);
    let pick = picked(board, cells.len(), start);
    let (pi, pj) = cells[pick];
    let term = |p: &Num, axis: usize| match p.text.as_str() {
        "1" => name_of(&[axis]),
        "−1" => format!("−{}", name_of(&[axis])),
        _ => format!("{} {}", p.text, name_of(&[axis])),
    };
    // 見出し: 左の列が u の項、上の行が v の項。選んだ升の元の項を光らせる
    out.fill(board.quads(Role::Result, &[g.cell(pi as f64 + 1.0, 0.0, 0.06), g.cell(0.0, pj as f64 + 1.0, 0.06)]).named("選んだ升の元の項"));
    for (k, axis) in b.axes.iter().enumerate() {
        out.labels.push(board.label(Role::Main, g.text(k as f64 + 1.0, 0.0, 0.7), term(&u.parts[*axis], *axis)));
        out.labels.push(board.label(Role::Main, g.text(0.0, k as f64 + 1.0, 0.7), term(&v.parts[*axis], *axis)));
    }
    // 式で書いた長い名前は、狭い画面で隣の升に重なるので、並びだけを書く
    let short = u.name.chars().count() + v.name.chars().count() <= 6;
    out.labels.push(board.label(Role::Main, g.text(0.0, 0.0, 0.7), if short { format!("{} ∧ {}", u.name, v.name) } else { "左 ∧ 上".into() }));
    let place = |(i, j): (usize, usize), inset: f64| g.cell(i as f64 + 1.0, j as f64 + 1.0, inset);
    tappable(board, &cells.iter().map(|c| place(*c, 0.0)).collect::<Vec<_>>(), out);
    out.line(board.line(Role::Aux, &g.lines(0.0, 0.0, m + 1, m + 1)));
    let rim = place((pi, pj), 0.0);
    out.line(board.line(Role::Result, &[vec![rim[0], rim[1], rim[2], rim[3], rim[0]]]));
    // 升ごとの行き先: 消える・そのまま・入れ替えて −
    let fate = |(i, j): (usize, usize)| core::sorted(&[b.axes[i], b.axes[j]]);
    let product = |(i, j): (usize, usize)| u.parts[b.axes[i]].value * v.parts[b.axes[j]].value;
    let total = |i: usize, j: usize| b.coefs.iter().find(|c| c.0 == [b.axes[i], b.axes[j]]).map_or(0.0, |c| c.1.value);
    let point = |c: (usize, usize)| [place(c, 0.5)[0]; 4];
    let shape = |stage: usize, c: (usize, usize)| -> ([V; 4], f64) {
        let (value, home) = (product(c), (c.0.min(c.1), c.0.max(c.1)));
        match (stage, fate(c)) {
            (0, _) => (place(c, 0.06), value),
            (_, None) => (point(c), value),
            (1, _) => (place(c, 0.06), value),
            (2, Some((_, odd))) => (place(home, 0.06), if odd { -value } else { value }),
            (_, Some((_, false))) => (place(c, 0.06), total(c.0, c.1)),
            _ => (point(home), value),
        }
    };
    let side = |stage: usize, sign: f64| -> Vec<[V; 4]> { cells.iter().map(|c| shape(stage, *c)).map(|(f, v)| if v * sign > 0.0 { f } else { [f[0]; 4] }).collect() };
    let flat = |faces: Vec<[V; 4]>| -> Vec<P3> { faces.iter().flat_map(|c| [c[0], c[1], c[2], c[0], c[2], c[3]]).map(|p| board.at(p)).collect() };
    let mut layers = Vec::new();
    for (sign, role, name) in [(1.0, Role::Main, "正の数"), (-1.0, Role::Warn, "負の数")] {
        let k = out.fill(board.quads(role, &side(0, sign)).named(name));
        layers.push((Target::Fills(k), (0..4).map(|s| flat(side(s, sign))).collect()));
    }
    let base = |(i, j): (usize, usize)| format!("{}∧{}", name_of(&[b.axes[i]]), name_of(&[b.axes[j]]));
    let times = |(i, j): (usize, usize)| format!("{}·{}", factor(&u.parts[b.axes[i]]), factor(&v.parts[b.axes[j]]));
    let word = |(i, j): (usize, usize), down: f64, text: String, role: Role| (board.at(g.text(i as f64 + 1.0, j as f64 + 1.3, down)), text, role);
    let mut words: Vec<Vec<(P3, String, Role)>> = vec![Vec::new(); 4];
    for c in &cells {
        let up = (c.1, c.0);
        let told = match fate(*c) {
            None => "重なって消える",
            Some((_, false)) => "そのまま",
            Some((_, true)) => "入れ替えて −",
        };
        words[0].push(word(*c, 0.5, format!("{} {}", times(*c), base(*c)), role_of(product(*c))));
        words[0].push(word(*c, 0.88, told.into(), Role::Aux));
        match fate(*c) {
            None => words[1].push(word(*c, 0.7, "0".into(), Role::Aux)),
            Some((_, odd)) => {
                words[1].push(word(*c, 0.7, format!("{} {}", times(*c), base(*c)), role_of(product(*c))));
                if odd {
                    words[2].push(word(up, 0.88, format!("− {}", times(*c)), role_of(-product(*c))));
                } else {
                    words[2].push(word(*c, 0.5, format!("{} {}", times(*c), base(*c)), role_of(product(*c))));
                    words[3].push(word(*c, 0.7, format!("{} {}", number(total(c.0, c.1)), base(*c)), Role::Result));
                }
            }
        }
    }
    let kept = b.coefs.len();
    let texts = vec![
        format!("{} 個の升に分ける", m * m),
        format!("同じ e が重なる {m} 個は 0"),
        "左下の升は、入れ替えて符号を変え、右上に重ねる".to_string(),
        if kept == 1 { format!("残りは 1 つの数: {}", look.value) } else { format!("残りは {kept} つの数: {}", b.coefs.iter().map(|(k, x)| format!("{} {}", signed(x), name_of(k))).collect::<Vec<_>>().join("、")) },
    ];
    Stages { name: "展開の順", texts, layers, words }.put(out);
    let how = match fate((pi, pj)) {
        None => "同じ e が重なるので 0".to_string(),
        Some((_, false)) => format!("番号が小さい順なので、そのまま {}", number(product((pi, pj)))),
        Some((key, true)) => format!("入れ替えて {} {}", number(-product((pi, pj))), name_of(&key)),
    };
    out.note(format!("選んだ升（升をたたくと選べる）: {} の {} と {} の {} から。{how}", u.name, term(&u.parts[b.axes[pi]], b.axes[pi]), v.name, term(&v.parts[b.axes[pj]], b.axes[pj])));
}

/// 左の行列と、右の升。右の升 1 つが、左のどの升から決まるか
struct Pairing {
    title: String,
    /// 左の行列の、行・列の見出しと字
    heads: [Vec<String>; 2],
    entries: Vec<Vec<String>>,
    /// 右の升の、行・列の見出し（空なら出さない）・字・符号を見る値・段の文・使う左の升
    names: [Vec<String>; 2],
    corner: String,
    cells: Vec<Lit>,
    /// 右の升の横幅（左の升の何倍か）
    wide: f64,
    what: &'static str,
}

struct Lit {
    text: String,
    value: f64,
    told: String,
    uses: Vec<(usize, usize)>,
}

fn pairing(board: &Board, x: &Pairing, columns: usize, out: &mut Scene) {
    let (m, n) = (x.entries.len(), x.entries.first().map_or(0, Vec::len));
    let rows = x.cells.len().div_ceil(columns);
    let headed = usize::from(!x.names[0].is_empty());
    let all = (n + 1) as f64 + 0.6 + (columns + headed) as f64 * x.wide;
    let g = grid(board, out, m.max(rows) as f64 + 1.0, all, 0.6);
    let right = Grid { left: g.left + (n as f64 + 1.6) * g.w, w: g.w * x.wide, ..g };
    let of = |k: usize| (k / columns, k % columns);
    let place = |k: usize, inset: f64| { let (i, j) = of(k); right.cell(i as f64 + 1.0, (j + headed) as f64, inset) };
    let pick = picked(board, x.cells.len(), 0);
    // 左
    out.labels.push(board.label(Role::Main, g.text(0.0, 0.0, 0.7), x.title.clone()));
    for (i, h) in x.heads[0].iter().enumerate() {
        out.labels.push(board.label(Role::Aux, g.text(i as f64 + 1.0, 0.0, 0.7), h.clone()));
    }
    for (j, h) in x.heads[1].iter().enumerate() {
        out.labels.push(board.label(Role::Aux, g.text(0.0, j as f64 + 1.0, 0.7), h.clone()));
    }
    for (i, r) in x.entries.iter().enumerate() {
        for (j, t) in r.iter().enumerate() {
            out.labels.push(board.label(Role::Main, g.text(i as f64 + 1.0, j as f64 + 1.2, 0.7), t.clone()));
        }
    }
    out.line(board.line(Role::Aux, &g.lines(1.0, 1.0, m, n)));
    // 右
    out.labels.push(board.label(Role::Main, right.text(0.0, 0.0, 0.7), x.corner.clone()));
    for (i, h) in x.names[0].iter().enumerate() {
        out.labels.push(board.label(Role::Aux, right.text(i as f64 + 1.0, 0.0, 0.7), h.clone()));
    }
    for (j, h) in x.names[1].iter().enumerate() {
        out.labels.push(board.label(Role::Aux, right.text(0.0, (j + headed) as f64, 0.7), h.clone()));
    }
    let faces: Vec<[V; 4]> = (0..x.cells.len()).map(|k| place(k, 0.0)).collect();
    tappable(board, &faces, out);
    board.sided(out, &(0..x.cells.len()).map(|k| (place(k, 0.05), x.cells[k].value)).collect::<Vec<_>>(), ["正の数", "負の数"], None);
    for (k, c) in x.cells.iter().enumerate() {
        let (i, j) = of(k);
        out.labels.push(Label { at: board.at(right.text(i as f64 + 1.0, (j + headed) as f64 + 0.05, 0.7)), text: c.text.clone(), role: Role::Main });
    }
    out.line(board.line(Role::Aux, &right.lines(1.0, headed as f64, rows, columns)));
    // 使う左の升を光らせる。▶ で、右の升を 1 つずつ進む
    let most = x.cells.iter().map(|c| c.uses.len()).max().unwrap_or(0);
    let lit = |k: usize| -> Vec<P3> {
        let own: Vec<[V; 4]> = x.cells[k].uses.iter().map(|(i, j)| g.cell(*i as f64 + 1.0, *j as f64 + 1.0, 0.08)).collect();
        let spare = own.first().map_or([[0.0; 3]; 4], |c| [c[0]; 4]);
        (0..most).map(|q| own.get(q).copied().unwrap_or(spare)).flat_map(|c| [c[0], c[1], c[2], c[0], c[2], c[3]]).map(|p| board.at(p)).collect()
    };
    let rim = |k: usize| -> Vec<P3> { let c = place(k, 0.0); [c[0], c[1], c[2], c[3], c[0]].map(|p| board.at(p)).to_vec() };
    let light = out.fill(Layer::new(Role::Result, &lit(pick)).named("選んだ升が使う成分"));
    let edge = out.line(Layer::new(Role::Result, &rim(pick)));
    let count = x.cells.len();
    let data = |f: &dyn Fn(usize) -> Vec<P3>| (0..count).flat_map(f).flatten().collect::<Vec<f64>>();
    out.frames = Some(Frames {
        name: x.what.into(),
        times: (1..=count).map(|k| k as f64).collect(),
        at: pick,
        tracks: vec![Track { target: Target::Fills(light), part: Part::All, data: data(&lit) }, Track { target: Target::Lines(edge), part: Part::All, data: data(&rim) }],
        texts: x.cells.iter().map(|c| c.told.clone()).collect(),
    });
    out.note(format!("選んだ{}（升をたたくと選べる）: {}", x.what, x.cells[pick].told));
}

/// 3 本の外積の 27 項のうち、残る 6 項
pub(super) fn terms(board: &Board, b: &Block, look: &Look, out: &mut Scene) {
    let n = 3;
    // 残る並びだけ（番号の重なる 21 項は 0）
    let orders: Vec<(Vec<usize>, bool)> = (0..n * n * n).map(|k| vec![k / 9, k / 3 % 3, k % 3]).filter_map(|w| core::sorted(&w).map(|(_, odd)| (w, odd))).collect();
    let mut sums = Vec::new();
    let cells: Vec<Lit> = orders
        .iter()
        .map(|(w, odd)| {
            let sign = if *odd { "−" } else { "+" };
            let value = w.iter().enumerate().map(|(c, r)| b.arms[c].parts[*r].value).product::<f64>() * if *odd { -1.0 } else { 1.0 };
            sums.push(sums.last().copied().unwrap_or(0.0) + value);
            let letters: String = w.iter().enumerate().map(|(c, r)| part(&b.arms[c].name, *r)).collect();
            let digits: Vec<String> = w.iter().enumerate().map(|(c, r)| factor(&b.arms[c].parts[*r])).collect();
            let shown = number(value);
            Lit {
                text: format!("{sign} {} = {shown}", digits.join("·")),
                value,
                told: format!("{} = {}、項は {sign}{letters} = {shown}。ここまでの和 {}", w.iter().map(|r| name_of(&[*r])).collect::<Vec<_>>().join("∧"), if *odd { "−e₁∧e₂∧e₃" } else { "e₁∧e₂∧e₃" }, number(sums[sums.len() - 1])),
                uses: w.iter().enumerate().map(|(c, r)| (*r, c)).collect(),
            }
        })
        .collect();
    let count = cells.len();
    let x = Pairing {
        title: String::new(),
        heads: [(0..n).map(|k| name_of(&[k])).collect(), b.arms.iter().map(|a| a.name.clone()).collect()],
        entries: (0..n).map(|i| b.arms.iter().map(|a| a.parts[i].text.clone()).collect()).collect(),
        names: [Vec::new(), Vec::new()],
        corner: format!("合計 {}", look.value),
        cells,
        // 縦に 1 列（狭い画面で、積の字が隣に重ならないように）
        wide: 3.0,
        what: "項",
    };
    pairing(board, &x, 1, out);
    out.graphs.push(MiniSeries { title: "ここまでの和".into(), xs: (1..=count).map(|k| k as f64).collect(), series: vec![Series { name: "和".into(), ys: sums }], log: [false; 2], follow: Follow::Frames });
}

/// $\Lambda^kA$ の升と、使う行と列
pub(super) fn minors(board: &Board, x: &Minors, out: &mut Scene) {
    let list = |key: &[usize]| key.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(",");
    let columns = x.cols.len();
    let cells = (0..x.rows.len() * columns)
        .map(|k| {
            let (i, j) = (&x.rows[k / columns], &x.cols[k % columns]);
            let c = &x.cells[k / columns][k % columns];
            // 2 次の小行列式は、積の差まで書く
            let entry = |p: usize, q: usize| factor(&x.entries[i[p]][j[q]]);
            let inner = if x.k == 2 { format!(" = {}·{} − {}·{}", entry(0, 0), entry(1, 1), entry(0, 1), entry(1, 0)) } else { String::new() };
            Lit { text: c.text.clone(), value: c.value, told: format!("{} の行 {} と列 {} の小行列式{inner} = {}", x.name, list(i), list(j), c.text), uses: i.iter().flat_map(|p| j.iter().map(move |q| (*p, *q))).collect() }
        })
        .collect();
    let numbers = |n: usize| (1..=n).map(|k| k.to_string()).collect::<Vec<_>>();
    let p = Pairing {
        title: x.name.clone(),
        heads: [numbers(x.entries.len()), numbers(x.entries.first().map_or(0, Vec::len))],
        entries: x.entries.iter().map(|r| r.iter().map(|c| c.text.clone()).collect()).collect(),
        names: [x.rows.iter().map(|i| format!("行 {}", list(i))).collect(), x.cols.iter().map(|j| format!("列 {}", list(j))).collect()],
        corner: format!("Λ{}", crate::exterior::picture::raised(x.k)),
        cells,
        wide: 1.3,
        what: "升",
    };
    pairing(board, &p, columns, out);
    out.note(format!("右の升は、左の {} から {} 行と {} 列を選んだ小行列式", x.name, x.k, x.k));
}
