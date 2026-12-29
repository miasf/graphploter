//! 有限個の点の図: 段ごとに点を並べ、行き先へ矢印を引く。1 つを選ぶと、そこへ来る道の全部が光る。
//!
//! いちばん後ろの段（像）は、行の図の点と同じ所（数直線なら高さ 0）。前の段は、同じ横の座標のまま、下へ 1 段ずつ離して描く

use crate::scene::{Arrow, Label, Layer, Role, Scene, BREAK, P3};
use crate::views::setmath::Num;
use crate::views::Row;

/// 名前を書く、いちばん多い点の数（段ごと）
const NAMED: usize = 40;
/// 説明に並べる元の数
const SHOWN: usize = 8;

/// 点 1 つ
#[derive(Debug, Clone)]
pub(super) struct Node {
    pub at: Vec<f64>,
    pub text: String,
}

impl Node {
    pub fn of(p: &[Num]) -> Node {
        Node { at: p.iter().map(|n| n.v).collect(), text: super::point_text(p) }
    }
}

/// 段 `level` の点 `from` から、次の段の点 `to` へ
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Link {
    pub level: usize,
    pub from: usize,
    pub to: usize,
    /// 何番目の写像か（$f(X_n)\cup g(X_n)$ の f は 0、g は 1）
    pub tone: u8,
}

/// 選んだ点の、元の重みの和
pub(super) struct Weights {
    /// 重みの式の文（説明に出す）
    pub name: String,
    /// 始めの段の点ごとの重み
    pub of: Vec<Num>,
}

#[derive(Default)]
pub(super) struct Board {
    pub levels: Vec<Vec<Node>>,
    pub links: Vec<Link>,
    /// 段の名前（$X$・$g(X)$）
    pub names: Vec<String>,
    /// 選ぶ組（始めの段の点, 終わりの段の点）。空なら、終わりの段の点 1 つを選ぶ
    pub pairs: Vec<(usize, usize)>,
    pub weights: Option<Weights>,
    /// 始めの段のどの元も同じ確率と読めるか（$P(Y=y)$ を言うか）
    pub even: bool,
}

/// 選んだもの
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Chosen {
    pub index: usize,
    pub start: Option<usize>,
    pub end: usize,
}

impl Board {
    fn last(&self) -> usize {
        self.levels.len() - 1
    }

    /// 終わりの段の点ごとの、来る道の数（`start` があれば、そこから出る道だけ）
    fn counts(&self, start: Option<usize>) -> Vec<Vec<f64>> {
        let mut out: Vec<Vec<f64>> = self.levels.iter().map(|l| vec![0.0; l.len()]).collect();
        out[0].iter_mut().enumerate().for_each(|(k, v)| *v = if start.is_none_or(|s| s == k) { 1.0 } else { 0.0 });
        for level in 0..self.last() {
            for l in self.links.iter().filter(|l| l.level == level) {
                out[level + 1][l.to] += out[level][l.from];
            }
        }
        out
    }

    /// 点 `end` へ来る道の数
    pub fn ways(&self, start: Option<usize>, end: usize) -> f64 {
        self.counts(start)[self.last()][end]
    }

    /// ⚙ の番号（無ければ、来る道のいちばん多いもの）
    pub fn chosen(&self, row: &Row) -> Option<Chosen> {
        let n = if self.pairs.is_empty() { self.levels.last()?.len() } else { self.pairs.len() };
        let of = |index: usize| match self.pairs.get(index) {
            Some((s, e)) => Chosen { index, start: Some(*s), end: *e },
            None => Chosen { index, start: None, end: index },
        };
        let picked = row.settings.text(super::AT).and_then(|t| t.trim().parse::<usize>().ok()).filter(|k| *k < n);
        if let Some(k) = picked {
            return Some(of(k));
        }
        let all = self.counts(None);
        let size = |c: Chosen| match c.start {
            Some(s) => self.ways(Some(s), c.end),
            None => all[self.last()][c.end],
        };
        (0..n).map(|k| (k, size(of(k)))).fold(None, |best: Option<(usize, f64)>, (k, v)| if best.is_none_or(|b| v > b.1) { Some((k, v)) } else { best }).map(|b| of(b.0))
    }

    /// 選んだ点へ来る道に入る矢印
    pub fn lit(&self, c: Chosen) -> Vec<bool> {
        let ahead = self.counts(c.start);
        let mut back: Vec<Vec<bool>> = self.levels.iter().map(|l| vec![false; l.len()]).collect();
        back[self.last()][c.end] = true;
        let mut out = vec![false; self.links.len()];
        for level in (0..self.last()).rev() {
            for (k, l) in self.links.iter().enumerate().filter(|(_, l)| l.level == level) {
                if back[level + 1][l.to] && ahead[level][l.from] > 0.0 {
                    out[k] = true;
                    back[level][l.from] = true;
                }
            }
        }
        out
    }

    /// 始めの段の、選んだ点へ来る元
    pub fn sources(&self, c: Chosen) -> Vec<usize> {
        let lit = self.lit(c);
        let mut v: Vec<usize> = self.links.iter().zip(&lit).filter(|(l, on)| **on && l.level == 0).map(|(l, _)| l.from).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// 選んだ組の、間の段の点（段が 3 つのとき）
    pub fn middles(&self, c: Chosen) -> Vec<usize> {
        let lit = self.lit(c);
        let mut v: Vec<usize> = self.links.iter().zip(&lit).filter(|(l, on)| **on && l.level == 0).map(|(l, _)| l.to).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// 選んだ点の説明（図の中に、上から 1 行ずつ）
    pub fn words(&self, c: Chosen) -> Vec<String> {
        let text = |level: usize, k: usize| self.levels[level][k].text.clone();
        let list = |level: usize, v: &[usize]| {
            let shown: Vec<String> = v.iter().take(SHOWN).map(|k| text(level, *k)).collect();
            format!("{}{}", shown.join(", "), if v.len() > SHOWN { ", …" } else { "" })
        };
        let last = self.last();
        let end = text(last, c.end);
        if let Some(s) = c.start {
            let mid = self.middles(c);
            return vec![format!("({}, {end}) の間の点: {}", text(0, s), list(1, &mid)), format!("{} 通り", mid.len())];
        }
        let from = self.sources(c);
        if last > 1 {
            let ways = self.ways(None, c.end);
            return vec![format!("{end} へ来る道 {} 本", crate::timing::count_text(ways)), format!("{} から: {}", self.names[0], list(0, &from))];
        }
        let n = from.len();
        let mut out = vec![format!("{end} ← {}", list(0, &from))];
        let all = self.levels[0].len();
        let share = crate::views::setmath::Num::whole(n as i32).div(&Num::whole(all as i32));
        out.push(if self.even { format!("{n} 個（等確率なら {}）", super::number_text(&share)) } else { format!("{n} 個") });
        if let Some(w) = &self.weights {
            let sum = from.iter().fold(Num::whole(0), |s, k| s.add(&w.of[*k]));
            let zero = sum.is_zero();
            out.push(format!("重み {} の和 {}{}", w.name, super::number_text(&sum), if zero && n > 0 { "（0 でも、来る点はある）" } else { "" }));
        }
        out
    }
}

/// 図の寸法
pub(super) struct Frame {
    /// 段の間
    pub step: f64,
    /// 1 画素の幅
    pub px: f64,
}

impl Frame {
    pub fn of(row: &Row, levels: usize) -> Frame {
        // `row.view` は、見えている範囲の 1.5 倍
        let k = if row.flat { 2 } else { 4 };
        let tall = (row.view[k + 1] - row.view[k]) / if row.flat { 1.5 } else { 1.0 };
        // 3D では、いちばん下の段の名前も箱の中に入れる（箱の外は切り取られる）
        let deep = if row.flat { 0.42 } else { 0.34 };
        Frame { step: (0.2 * tall).min(deep * tall / (levels.max(2) - 1) as f64), px: crate::views::numbers::pixel(row) }
    }
}

/// 数直線の点 `x` を、線から `up` だけ上に
pub(super) fn raised(row: &Row, x: f64, up: f64) -> P3 {
    if row.flat {
        let p = row.place(&[x]);
        [p[0], p[1] + up, p[2]]
    } else {
        let p = row.place(&[x]);
        [p[0], p[1], p[2] + up]
    }
}

/// 点のまわりの輪
pub(super) fn ring(row: &Row, c: P3, r: f64) -> impl Iterator<Item = P3> {
    let flat = row.flat;
    (0..=32).map(move |j| f64::from(j) * std::f64::consts::TAU / 32.0).map(move |t| if flat { [c[0] + r * t.cos(), c[1] + r * t.sin(), c[2]] } else { [c[0] + r * t.cos(), c[1], c[2] + r * t.sin()] }).chain([BREAK])
}

fn shortened(p: P3, q: P3, by: f64) -> (P3, P3) {
    let v = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-300);
    let t = (by / l).min(0.3);
    let at = |s: f64| [p[0] + v[0] * s, p[1] + v[1] * s, p[2] + v[2] * s];
    (at(t), at(1.0 - t))
}

/// 段ごとの点の場所
fn places(b: &Board, row: &Row, f: &Frame) -> Vec<Vec<P3>> {
    let last = b.last();
    let wide = (row.view[1] - row.view[0]) / if row.flat { 1.5 } else { 1.0 };
    let mid = 0.5 * (row.view[0] + row.view[1]);
    b.levels
        .iter()
        .enumerate()
        .map(|(k, nodes)| {
            let down = -((last - k) as f64) * f.step;
            // 数でない点・平面の点は、像の段なら図の点の場所、前の段なら等間隔の列に
            if nodes.iter().all(|n| n.at.len() == 1) {
                return nodes.iter().map(|n| raised(row, n.at[0], down)).collect();
            }
            if k == last && b.pairs.is_empty() {
                return nodes.iter().map(|n| row.place(&n.at)).collect();
            }
            let n = nodes.len() as f64;
            (0..nodes.len()).map(|j| raised(row, mid + 0.86 * wide * ((j as f64 + 0.5) / n - 0.5), down)).collect()
        })
        .collect()
}

/// 図に描く
pub(super) fn draw(b: &Board, row: &Row, s: &mut Scene) {
    let f = Frame::of(row, b.levels.len());
    let at = places(b, row, &f);
    let last = b.last();
    let chosen = b.chosen(row);
    let lit = chosen.map_or(vec![false; b.links.len()], |c| b.lit(c));
    let gap = 9.0 * f.px;
    // 矢印: 光る道は 1 本ずつ、ほかは細い線（多くても重くならないように）
    let mut rest: Vec<Vec<P3>> = vec![Vec::new(); 2];
    for (l, on) in b.links.iter().zip(&lit) {
        let (p, q) = shortened(at[l.level][l.from], at[l.level + 1][l.to], gap);
        if *on {
            s.arrows.push(Arrow { role: Role::Result, tone: 0, from: p, to: q, tag: String::new() });
        } else {
            rest[usize::from(l.tone % 2)].extend([p, q, BREAK]);
        }
    }
    for (k, points) in rest.into_iter().enumerate().filter(|r| !r.1.is_empty()) {
        s.line(Layer::new(Role::Aux, &points).tone(k as u8));
    }
    // 点。終わりの段（組を選ぶ図では、組の点）をたたくと選べる
    let count = b.counts(None);
    for (k, points) in at.iter().enumerate() {
        let mut layer = Layer::new(if k == last { Role::Closed } else { Role::Main }, points).tone(if k == last { 0 } else { 1 });
        layer.pieces = (0..points.len() as u32).collect();
        layer.tags = b.levels[k].iter().enumerate().map(|(j, n)| if k == 0 { n.text.clone() } else { format!("{}: 来る道 {} 本", n.text, crate::timing::count_text(count[k][j])) }).collect();
        if k == last && b.pairs.is_empty() {
            layer.pick = super::AT.into();
        }
        s.point(layer);
    }
    if !b.pairs.is_empty() {
        let points: Vec<P3> = b.pairs.iter().map(|(p, q)| row.place(&[b.levels[0][*p].at.clone(), b.levels[last][*q].at.clone()].concat())).collect();
        let mut layer = Layer::new(Role::Closed, &points);
        layer.pieces = (0..points.len() as u32).collect();
        layer.tags = b.pairs.iter().map(|(p, q)| format!("({}, {})", b.levels[0][*p].text, b.levels[last][*q].text)).collect();
        layer.pick = super::AT.into();
        s.point(layer);
    }
    let Some(c) = chosen else { return };
    // 光る点の輪
    let mut glow: Vec<P3> = ring(row, at[last][c.end], 11.0 * f.px).collect();
    for (l, _) in b.links.iter().zip(&lit).filter(|p| *p.1) {
        glow.extend(ring(row, at[l.level][l.from], 11.0 * f.px));
    }
    if let Some((p, q)) = b.pairs.get(c.index) {
        glow.extend(ring(row, row.place(&[b.levels[0][*p].at.clone(), b.levels[last][*q].at.clone()].concat()), 11.0 * f.px));
    }
    s.line(Layer::new(Role::Result, &glow));
    // 名前: 前の段は点の下、像の段は選んだものの説明だけ（数直線の目盛りがある）。段の名前は、段のいちばん左に
    for (k, nodes) in b.levels.iter().enumerate().filter(|(k, _)| *k < last) {
        if nodes.len() <= NAMED {
            let names: Vec<(P3, String)> = nodes.iter().zip(&at[k]).map(|(n, p)| (*p, n.text.clone())).collect();
            named_under(row, s, &names, f.px);
        }
        let first = at[k].iter().copied().min_by(|p, q| p[0].total_cmp(&q[0]));
        if let (Some(p), Some(name)) = (first, b.names.get(k).filter(|n| !n.is_empty())) {
            s.labels.push(beside(row, p, name, f.px));
        }
    }
    let words = b.words(c);
    let top = at[last][c.end];
    stack(row, s, top, &words, f.px);
}

/// 段のいちばん左の点 `p` の、左に置く名前（行の凡例にすると、押したときに下の行が動く）
pub(super) fn beside(row: &Row, p: P3, name: &str, px: f64) -> Label {
    let side = p[0] - (long(name) + 28.0) * px;
    let at = if row.flat { [side, p[1] - 8.0 * px, p[2]] } else { [side, p[1], p[2] - 8.0 * px] };
    Label { at, text: name.to_string(), role: Role::Aux }
}

/// 点の名前を、点の下に左から並べる。前に書いた字と重なるものは書かない（選んだ点の値は、説明の札にある）
pub(super) fn named_under(row: &Row, s: &mut Scene, names: &[(P3, String)], px: f64) {
    let mut order: Vec<&(P3, String)> = names.iter().collect();
    order.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let mut right = f64::NEG_INFINITY;
    for (p, text) in order {
        let half = 0.5 * long(text) * px;
        if row.flat && p[0] - half < right {
            continue;
        }
        right = p[0] + half;
        s.labels.push(Label { at: under(row, *p, text, 34.0 * px, px), text: text.clone(), role: Role::Main });
    }
}

/// 点の真下に字を置く場所
fn under(row: &Row, p: P3, text: &str, down: f64, px: f64) -> P3 {
    // 画面の字は、置いた点の少し右上から始まる
    let side = -(0.5 * long(text) + 6.0) * px;
    if row.flat { [p[0] + side, p[1] - down, p[2]] } else { [p[0] + side, p[1], p[2] - down] }
}

/// 文の長さ（画素）
fn long(text: &str) -> f64 {
    text.chars().map(|c| if c.is_ascii() || matches!(c, '−' | '≈') { 7.5 } else { 13.0 }).sum()
}

/// 横 `x` から右へ書く長さ `long`（画素）の字が、2D の画面の右の端を越えるなら、入る所まで左へ
pub(super) fn kept(row: &Row, x: f64, long: f64, px: f64) -> f64 {
    if !row.flat {
        return x;
    }
    let (mid, half) = (0.5 * (row.view[0] + row.view[1]), 0.5 * (row.view[1] - row.view[0]) / 1.5);
    x.min(mid + half - (long + 14.0) * px).max(mid - half)
}

/// 説明の行を、点の上に下から積む
pub(super) fn stack(row: &Row, s: &mut Scene, p: P3, words: &[String], px: f64) {
    let n = words.len();
    let x = kept(row, p[0] + 6.0 * px, words.iter().map(|w| long(w)).fold(0.0, f64::max), px);
    for (k, w) in words.iter().enumerate() {
        let up = (26.0 + 20.0 * (n - 1 - k) as f64) * px;
        let at = if row.flat { [x, p[1] + up, p[2]] } else { [x, p[1], p[2] + up] };
        s.labels.push(Label { at, text: w.clone(), role: Role::Result });
    }
}
