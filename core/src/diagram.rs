//! 有限集合の関係の図（`docs/plan-relations.md` の FN1・FN2。文書 13）: 要素を点、`a R b` を a から b への矢印にした有向グラフと、半順序のハッセ図。
//!
//! - 配置: 要素を、画面が渡す枠（⚙「見せ方」を選んだときの表示範囲）の中央の円の上に、上から時計回りに等間隔で並べる
//! - 矢印は直線。両向きの組は、それぞれ進む向きの右へ少し曲げた 2 本。自分への矢印は、円の外向きの小さな輪
//! - 矢じりは式の線に入れる（反例の印の線は文字の色になるので、矢印と分ける）
//! - 札（要素の名前）は、点の外向き（輪の先）に置く。文字の大きさは画面が決める（拡大しても同じ。`Viewer.ts`）
//! - 推移閉包（FN2）: 有向グラフに、Warshall で求めた閉包で足される辺を破線（短い線の並び）で足す
//! - ハッセ図（FN2。[`hasse`]）: 半順序の被覆関係の辺だけを、下から上へ段に並べる（段は最長の鎖の長さ。矢じりは付けない）
//! - 要素の数に上限は付けない（`docs/plan-bugfix.md` の決めたこと 1。BF18）。時間のかかる所（半順序か・被覆関係・推移閉包）は
//!   止まらない守りの器（[`crate::timing`]）で区切り、途中まで描いて説明に「要素 300 個のうち 180 個まで描きました」と書く。
//!   組の表は 64 個ずつの語の集合（[`Bits`]）で持つ
//! - 矢印図（FN3。[`arrows`]）: 台 A × B の左右を 2 列（合成 S ∘ R は 3 列）に並べ、a R b なら左の a から右の b へ矢印。
//!   矢印の出ない・来ない点を灰色、2 本以上の点を赤（[`Diagram::tones`]）。像・逆像の行は、部分集合と像の点を塗った丸にし、角の丸い枠で囲む
//!
//! 描く道: 画面が [`set_request`] で見せ方を頼み、`equation` の集合の行の頭が [`finite_plot`] を呼ぶ（逆関係・合成・像・逆像の行は
//! [`arrows::derived_plot`]）。図は `Plot::Points`（`line: true`。点は長さ 0 の線、線は NaN で区切る）。札と、反例の印に使う図は
//! [`take_drawn`] で `lib.rs` へ

use std::cell::{Cell, RefCell};

use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};
use crate::relation::judge::{Grade, Report, Tri};
use crate::relation::judge::{ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};

pub mod arrows;

/// 見せ方の番号（`lib.rs` の `diagram_style` の `view`）: 0 格子の点（既定）・1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す・4 矢印図（FN3）
pub const DOTS: u32 = 0;
pub const DIGRAPH: u32 = 1;
pub const HASSE: u32 = 2;
pub const CLOSURE: u32 = 3;
pub const ARROWS: u32 = 4;

/// 点の色分け（[`Diagram::tones`]。矢印図の FN3）: 0 そのまま・1 灰色（矢印が出ない・来ない）・2 赤（2 本以上）・3 塗った丸（像・逆像の部分集合と像）
pub const TONE_PLAIN: u8 = 0;
pub const TONE_GRAY: u8 = 1;
pub const TONE_RED: u8 = 2;
pub const TONE_PICKED: u8 = 3;

/// 平面の点 [横, 縦]
type P = [f64; 2];

/// 辺の見せ方: 0 実線・1 破線（推移閉包で足した辺。FN2）・2 強調
pub const SOLID: u8 = 0;
pub const DASHED: u8 = 1;

/// 辺（`from` から `to` への矢印。`from == to` は輪）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    /// 0 実線・1 破線・2 強調
    pub style: u8,
}

/// 配置した図
#[derive(Debug, Clone, PartialEq)]
pub struct Diagram {
    /// 要素（座標の並び。1 つか、平面の点なら 2 つ）
    pub elements: Vec<Vec<f64>>,
    /// 点の位置
    pub nodes: Vec<P>,
    /// 札の文字（要素の名前）
    pub labels: Vec<String>,
    pub edges: Vec<Edge>,
    /// 並べた円の中心と半径（ハッセ図は枠の中心と、寸法の目安の長さ）
    pub center: P,
    pub radius: f64,
    /// 並べ方
    pub layout: Layout,
    /// 点ごとの札の向き（単位の長さ。円は外向き、ハッセ図は辺の無い向き）。輪もこの向きに描く
    pub out: Vec<P>,
    /// となりの点との間の長さ（円は弦、ハッセ図は点どうしの最も近い距離。線の端・矢じりの寸法を合わせる）
    pub spacing: f64,
    /// ハッセ図の段（点ごと。極小元が 0 段。有向グラフでは空）
    pub levels: Vec<usize>,
    /// 矢印図の列（点ごと。左から 0, 1, 2。ほかの並べ方では空）
    pub column: Vec<usize>,
    /// 点の色分け（点ごと。[`TONE_PLAIN`] ほか。空ならどれもそのまま）
    pub tones: Vec<u8>,
    /// 角の丸い枠（像・逆像の部分集合を囲む。閉じた折れ線）
    pub frames: Vec<Vec<P>>,
    /// 矢印図で、関係の組 (x, y) の x・y を探す列（反例の印。ふつうは (0, 最後の列)、逆関係は (1, 0)）
    pub pair_columns: (usize, usize),
}

/// 並べ方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// 円の上（有向グラフ）
    Circle,
    /// 段に並べる（ハッセ図。辺は矢じりの無い線）
    Hasse,
    /// 列に並べる（矢印図。FN3。辺は列から列への直線）
    Columns,
}

/// 図の寸法（円の半径から決める。となりの点との間が狭いときは、その間に合わせて小さくする）
#[derive(Debug, Clone, Copy)]
struct Sizes {
    /// 線の端を点から離す長さ
    gap: f64,
    /// 矢じりの長さ
    head: f64,
    /// 輪の半径
    loop_r: f64,
    /// 両向きの組を曲げる量（中点のずれ。2 点の距離に掛ける）
    bend: f64,
}

impl Diagram {
    /// 空の図（並べ方の関数が、決めた項目だけを書き換える元）
    fn blank() -> Diagram {
        Diagram {
            elements: Vec::new(),
            nodes: Vec::new(),
            labels: Vec::new(),
            edges: Vec::new(),
            center: [0.0, 0.0],
            radius: 1.0,
            layout: Layout::Circle,
            out: Vec::new(),
            spacing: 1.0,
            levels: Vec::new(),
            column: Vec::new(),
            tones: Vec::new(),
            frames: Vec::new(),
            pair_columns: (0, 1),
        }
    }

    fn sizes(&self) -> Sizes {
        let r = self.radius;
        let chord = self.spacing;
        Sizes { gap: (0.05 * r).min(0.2 * chord), head: (0.06 * r).min(0.25 * chord), loop_r: (0.06 * r).min(0.25 * chord), bend: 0.12 }
    }

    /// 点 `i` の外向き（札・輪の向き。単位の長さ）
    fn outward(&self, i: usize) -> P {
        self.out.get(i).copied().unwrap_or([0.0, 1.0])
    }

    /// 辺 `from → to` があるか（円・段の並べ方の辺は (from, to) の順に並べてあるので二分探索。辺の多い図で 2 乗の手間にしない）
    fn has(&self, from: usize, to: usize) -> bool {
        if self.layout == Layout::Columns {
            return self.edges.iter().any(|e| e.from == from && e.to == to);
        }
        self.edges.binary_search_by(|e| (e.from, e.to).cmp(&(from, to))).is_ok()
    }

    /// 札の置き場所: 札ごとに [横, 縦, 外向きの横, 外向きの縦]（輪の先。画面は外向きに札の半分の大きさだけずらす）
    pub fn label_anchors(&self) -> Vec<f64> {
        let s = self.sizes();
        (0..self.nodes.len())
            .flat_map(|i| {
                let (p, o) = (self.nodes[i], self.outward(i));
                [p[0] + o[0] * 2.0 * s.loop_r, p[1] + o[1] * 2.0 * s.loop_r, o[0], o[1]]
            })
            .collect()
    }

    /// 辺 `from → to` の道（端を点から離した折れ線）。`bent` なら進む向きの右へ曲げる。`from == to` は輪
    fn path(&self, from: usize, to: usize, bent: bool) -> Vec<P> {
        let s = self.sizes();
        if from == to {
            // 輪: 中心を外向きに輪の半径だけずらした円（点を通る）。点のそばの部分は点に隠れるので、そこを除いて反時計回りに
            let (p, o) = (self.nodes[from], self.outward(from));
            let c = [p[0] + o[0] * s.loop_r, p[1] + o[1] * s.loop_r];
            let back = (-o[1]).atan2(-o[0]);
            let (a0, a1) = (back + 0.7, back + std::f64::consts::TAU - 0.7);
            return (0..=24)
                .map(|k| {
                    let a = a0 + (a1 - a0) * k as f64 / 24.0;
                    [c[0] + s.loop_r * a.cos(), c[1] + s.loop_r * a.sin()]
                })
                .collect();
        }
        let (p, q) = (self.nodes[from], self.nodes[to]);
        let d = [q[0] - p[0], q[1] - p[1]];
        let len = d[0].hypot(d[1]);
        if len == 0.0 {
            return vec![p, q];
        }
        let t0 = (s.gap / len).min(0.4);
        let t1 = 1.0 - t0;
        if !bent {
            return vec![[p[0] + d[0] * t0, p[1] + d[1] * t0], [p[0] + d[0] * t1, p[1] + d[1] * t1]];
        }
        // 2 次のベジエ曲線（制御点は中点から右へ 2 h。曲線の中点は右へ h）
        let right = [d[1] / len, -d[0] / len];
        let h = s.bend * len;
        let c = [(p[0] + q[0]) / 2.0 + right[0] * 2.0 * h, (p[1] + q[1]) / 2.0 + right[1] * 2.0 * h];
        (0..=16)
            .map(|k| {
                let t = t0 + (t1 - t0) * k as f64 / 16.0;
                let u = 1.0 - t;
                [u * u * p[0] + 2.0 * u * t * c[0] + t * t * q[0], u * u * p[1] + 2.0 * u * t * c[1] + t * t * q[1]]
            })
            .collect()
    }

    /// 辺の道（両向きの組は曲げる。矢印図はいつも直線）
    fn edge_path(&self, e: &Edge) -> Vec<P> {
        self.path(e.from, e.to, e.from != e.to && self.layout != Layout::Columns && self.has(e.to, e.from))
    }

    /// 描いていない組の道を曲げるか（両向きの組と区別する。矢印図の列から列へは曲げない）
    fn bends(&self, from: usize, to: usize) -> bool {
        from != to && self.layout != Layout::Columns
    }

    /// 点の色分けの印（矢印図。FN3）: 色の付いた点ごとに [横, 縦, 色分け]（[`TONE_GRAY`] ほか。座標は基準点を引かない値）
    pub fn node_marks(&self) -> Vec<f64> {
        self.tones
            .iter()
            .zip(&self.nodes)
            .filter(|(t, _)| **t != TONE_PLAIN)
            .flat_map(|(t, p)| [p[0], p[1], *t as f64])
            .collect()
    }

    /// 組 (from, to) を図の上で指す点（反例の印）: 描いた辺ならその道の中ほど、描いていない組は曲げた道（輪）の中ほど
    fn pair_point(&self, from: usize, to: usize) -> P {
        let path = if self.has(from, to) { self.edge(from, to) } else { self.path(from, to, self.bends(from, to)) };
        // 直線は 2 点だけなので、その中点（曲線・輪は点の数が奇数で、真ん中の点が中ほど）
        match path.as_slice() {
            [a, b] => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            _ => path[path.len() / 2],
        }
    }

    fn edge(&self, from: usize, to: usize) -> Vec<P> {
        self.edge_path(&Edge { from, to, style: SOLID })
    }

    /// 要素の番号（座標がちょうど同じもの）
    fn index(&self, e: &[f64]) -> Option<usize> {
        self.elements.iter().position(|x| x.as_slice() == e)
    }

    /// 列 `c` の中の要素の番号（矢印図。同じ要素が左右の列にあるので、列で分けて探す）
    fn index_in(&self, c: usize, e: &[f64]) -> Option<usize> {
        (0..self.elements.len()).find(|&i| self.column.get(i) == Some(&c) && self.elements[i].as_slice() == e)
    }
}

/// 有向グラフに並べる。`inside(i, j)` は (要素 i, 要素 j) が関係に入るか。`frame` は並べる枠 [横の最小, 最大, 縦の最小, 最大]。
/// 要素の数に上限は無い（決めたこと 1）。辺は (from, to) の順
pub fn digraph(elements: Vec<Vec<f64>>, inside: &dyn Fn(usize, usize) -> bool, frame: [f64; 4]) -> Result<Diagram, String> {
    let n = elements.len();
    let ok = frame.iter().all(|v| v.is_finite()) && frame[1] > frame[0] && frame[3] > frame[2];
    let frame = if ok { frame } else { [-5.0, 5.0, -5.0, 5.0] };
    let (w, h) = (frame[1] - frame[0], frame[3] - frame[2]);
    // 縦長の枠では円を (h − w) / 4 だけ下げる（390 × 844 で右上の点 2 の札が右上の操作ボタンに隠れた。FN3 で直した。横長の枠では変わらない）
    let center = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0 - ((h - w) / 4.0).max(0.0)];
    let radius = 0.36 * w.min(h);
    let nodes: Vec<P> = (0..n)
        .map(|k| {
            let a = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k as f64 / n.max(1) as f64;
            if n == 1 { center } else { [center[0] + radius * a.cos(), center[1] + radius * a.sin()] }
        })
        .collect();
    let labels = elements.iter().map(|e| element_text(e)).collect();
    let mut edges = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if inside(i, j) {
                edges.push(Edge { from: i, to: j, style: SOLID });
            }
        }
    }
    let out = nodes
        .iter()
        .map(|p: &P| {
            let d = [p[0] - center[0], p[1] - center[1]];
            let l = d[0].hypot(d[1]);
            if l > 0.0 { [d[0] / l, d[1] / l] } else { [0.0, 1.0] }
        })
        .collect();
    let spacing = if n > 1 { 2.0 * radius * (std::f64::consts::PI / n as f64).sin() } else { radius };
    Ok(Diagram { elements, nodes, labels, edges, center, radius, layout: Layout::Circle, out, spacing, levels: Vec::new(), ..Diagram::blank() })
}

/// 組の表（行 i の語の集合に、i R j の j の印。64 個ずつの語）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Bits {
    n: usize,
    words: usize,
    bits: Vec<u64>,
}

impl Bits {
    fn empty(n: usize) -> Bits {
        let words = n.div_ceil(64).max(1);
        Bits { n, words, bits: vec![0; n * words] }
    }

    /// `inside(i, j)` の表
    fn of(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Bits {
        let mut b = Bits::empty(n);
        for i in 0..n {
            for j in 0..n {
                if inside(i, j) {
                    b.set(i, j);
                }
            }
        }
        b
    }

    /// 入れ替えた表（列ごとの集合）
    fn transpose(&self) -> Bits {
        let mut t = Bits::empty(self.n);
        for i in 0..self.n {
            for j in self.ones(i) {
                t.set(j, i);
            }
        }
        t
    }

    fn get(&self, i: usize, j: usize) -> bool {
        self.bits[i * self.words + j / 64] >> (j % 64) & 1 == 1
    }

    fn set(&mut self, i: usize, j: usize) {
        self.bits[i * self.words + j / 64] |= 1 << (j % 64);
    }

    fn row(&self, i: usize) -> &[u64] {
        &self.bits[i * self.words..(i + 1) * self.words]
    }

    /// 行 i の印の番号（小さい順）
    fn ones(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.row(i).iter().enumerate().flat_map(|(w, &word)| {
            let mut x = word;
            std::iter::from_fn(move || {
                (x != 0).then(|| {
                    let b = x.trailing_zeros() as usize;
                    x &= x - 1;
                    w * 64 + b
                })
            })
        })
    }

    /// 表の指紋（途中の状態の鍵）
    fn digest(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.n.hash(&mut h);
        self.bits.hash(&mut h);
        h.finish()
    }
}

/// 語の集合の「a ∩ mask ⊆ b」
fn subset_within(a: &[u64], mask: &[u64], b: &[u64]) -> bool {
    a.iter().zip(mask).zip(b).all(|((x, m), y)| x & m & !y == 0)
}

/// Warshall の段 k（要素 k を間に入れて行ける組を足す）
fn warshall_step(m: &mut Bits, k: usize) {
    let w = m.words;
    let via: Vec<u64> = m.row(k).to_vec();
    for i in 0..m.n {
        if m.get(i, k) {
            m.bits[i * w..(i + 1) * w].iter_mut().zip(&via).for_each(|(x, y)| *x |= y);
        }
    }
}

/// 閉包の表 `m` にあって `inside` に無い組（`(from, to)` の順）
fn closure_pairs(m: &Bits, inside: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    (0..m.n).flat_map(|i| m.ones(i).filter(move |&j| !inside(i, j)).map(move |j| (i, j))).collect()
}

/// 推移閉包（Warshall）で足される組（`inside` に無く、閉包に入る組。`(from, to)` の順に並べる）
pub fn closure_extra(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let mut m = Bits::of(n, inside);
    for k in 0..n {
        warshall_step(&mut m, k);
    }
    closure_pairs(&m, inside)
}

/// 有向グラフに、推移閉包で足される辺を破線で足す（FN2）。足した本数を返す
pub fn add_closure(d: &mut Diagram, inside: &dyn Fn(usize, usize) -> bool) -> usize {
    let extra = closure_extra(d.nodes.len(), inside);
    let added = extra.len();
    d.edges.extend(extra.into_iter().map(|(from, to)| Edge { from, to, style: DASHED }));
    d.edges.sort_by_key(|e| (e.from, e.to));
    added
}

/// 反射律・反対称律の確かめ（組の数の 2 乗の手間。推移律は [`partial_order_failure`]・[`HasseWork`]）
fn reflexive_antisymmetric_failure(r: &Bits) -> Option<&'static str> {
    let n = r.n;
    if (0..n).any(|i| !r.get(i, i)) {
        return Some("反射律");
    }
    if (0..n).any(|i| r.ones(i).any(|j| j > i && r.get(j, i))) {
        return Some("反対称律");
    }
    None
}

/// 半順序でなければ、成り立たない最初の法則の名前（反射律・反対称律・推移律の順）
pub fn partial_order_failure(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Option<&'static str> {
    let r = Bits::of(n, inside);
    if let Some(law) = reflexive_antisymmetric_failure(&r) {
        return Some(law);
    }
    // 推移律: a R b なら、b から行ける所は a からも行ける（行の集合の包含）
    let all = vec![u64::MAX; r.words];
    let bad = (0..n).any(|a| r.ones(a).any(|b| !subset_within(r.row(b), &all, r.row(a))));
    bad.then_some("推移律")
}

/// 被覆関係（`a < b` で、間に入る要素の無い組。`(下, 上)` の順に並べる）。`inside` は半順序とする
pub fn covers(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let r = Bits::of(n, inside);
    let c = r.transpose();
    let mut out = Vec::new();
    for i in 0..n {
        for j in r.ones(i) {
            if i != j && !between(&r, &c, i, j, None) {
                out.push((i, j));
            }
        }
    }
    out
}

/// i < k < j の k があるか（`within` があればその中の k だけ）
fn between(r: &Bits, c: &Bits, i: usize, j: usize, within: Option<&[u64]>) -> bool {
    let (up, down) = (r.row(i), c.row(j));
    let mut count = 0;
    for w in 0..r.words {
        let mut x = up[w] & down[w];
        if let Some(m) = within {
            x &= m[w];
        }
        if w == i / 64 {
            x &= !(1 << (i % 64));
        }
        if w == j / 64 {
            x &= !(1 << (j % 64));
        }
        count += x.count_ones();
        if count > 0 {
            return true;
        }
    }
    false
}

/// 半順序の段（最長の鎖の長さ）と、要素を足していく順（下にある要素の数の少ない順。半順序なら線形拡大）
fn hasse_order(r: &Bits) -> Vec<usize> {
    let n = r.n;
    let c = r.transpose();
    let mut order: Vec<usize> = (0..n).collect();
    let below = |v: usize| c.row(v).iter().map(|w| w.count_ones() as usize).sum::<usize>() - usize::from(r.get(v, v));
    let counts: Vec<usize> = (0..n).map(below).collect();
    order.sort_by_key(|&v| (counts[v], v));
    order
}

/// ハッセ図を作る途中の状態（[`square_plot`] が時間で区切る。決めたこと 1）: 要素を [`hasse_order`] の順に 1 つずつ足し、
/// 足すたびに、その要素を含む 3 つ組の推移律と、その要素の下の被覆を求める（足した要素の集まりはいつも下に閉じた集合）
#[derive(Debug, Clone)]
struct HasseWork {
    order: Vec<usize>,
    /// 足した要素の数（`order` の前から）
    added: usize,
    /// 足した要素の印
    mask: Vec<u64>,
    /// 足した要素の間の被覆関係（元の番号の (下, 上)）
    cov: Vec<(usize, usize)>,
    /// 段（元の番号ごと。足した要素だけ意味がある）
    levels: Vec<usize>,
    /// 推移律が成り立たないと分かった
    failed: bool,
    /// 要素を足し終えた後の、交差を減らす並べ替えの途中
    arrange: Option<ArrangeState>,
}

impl HasseWork {
    fn new(r: &Bits) -> HasseWork {
        HasseWork { order: hasse_order(r), added: 0, mask: vec![0; r.words], cov: Vec::new(), levels: vec![0; r.n], failed: false, arrange: None }
    }

    /// 次の要素を足す（反射律・反対称律は確かめてあるとする）
    fn step(&mut self, r: &Bits, c: &Bits) {
        let v = self.order[self.added];
        let mut m = self.mask.clone();
        m[v / 64] |= 1 << (v % 64);
        // 足した要素の上にある要素が、もう足してある: 半順序なら下にある要素の数が少ない（推移律が成り立たない）
        let above = r.row(v).iter().zip(&self.mask).any(|(x, y)| x & y != 0);
        // v を含む 3 つ組 (a, b, c) の推移律（a R b ∧ b R c ⇒ a R c。ほかの 2 つは足してある要素）
        let ok = !above
            && r.ones(v).filter(|&b| m[b / 64] >> (b % 64) & 1 == 1).all(|b| subset_within(r.row(b), &m, r.row(v)))
            && c.ones(v).filter(|&a| m[a / 64] >> (a % 64) & 1 == 1).all(|a| subset_within(r.row(v), &m, r.row(a)))
            && c.ones(v).filter(|&b| m[b / 64] >> (b % 64) & 1 == 1).all(|b| subset_within(c.row(b), &m, c.row(v)));
        if !ok {
            self.failed = true;
            return;
        }
        // v の下の被覆: u < v で、足した要素の中に u < k < v の k が無い
        let mut level = 0;
        for u in c.ones(v) {
            if u != v && self.mask[u / 64] >> (u % 64) & 1 == 1 && !between(r, c, u, v, Some(&self.mask)) {
                self.cov.push((u, v));
                level = level.max(self.levels[u] + 1);
            }
        }
        self.levels[v] = level;
        self.mask = m;
        self.added += 1;
    }

    fn done(&self) -> bool {
        self.failed || self.added == self.order.len()
    }
}

/// 有向グラフの推移閉包の途中の状態（Warshall の段。決めたこと 1）
#[derive(Debug, Clone)]
struct ClosureWork {
    k: usize,
    m: Bits,
}

/// ハッセ図に並べる（FN2）。`inside` は半順序（[`partial_order_failure`] が None）とする。
/// 辺は被覆関係だけ（下から上へ。矢じりは付けない）。段は最長の鎖の長さ（極小元が 0 段）。
/// 段の中の並びは、となりの段の重心で `sweeps` 回（上へ・下へを交互に）並べ替え、辺の交差が最も少ない並びを使う（並べ替えの前より増えない）。
/// その後、段の中の点を 1 つずつほかの位置へ動かしてみて、交差が減れば残す（`sweeps` 回まで）。となりの 2 つの段の点を 1 つずつ同時に動かすのも試す。
/// 要素の数に上限は無い（決めたこと 1。時間で区切るのは [`square_plot`]）
pub fn hasse(elements: Vec<Vec<f64>>, inside: &dyn Fn(usize, usize) -> bool, frame: [f64; 4], sweeps: usize) -> Result<Diagram, String> {
    let n = elements.len();
    let r = Bits::of(n, inside);
    let c = r.transpose();
    let mut work = HasseWork::new(&r);
    while !work.done() {
        work.step(&r, &c);
    }
    let layers = arrange(n, &work.cov, &work.levels, frame, sweeps);
    Ok(hasse_diagram(elements, work.cov, work.levels, &layers, frame))
}

/// ハッセ図の枠の中の寸法: (中心, 半径の目安, 使う幅, 使う高さ)
fn hasse_frame(frame: [f64; 4]) -> ([f64; 2], f64, f64, f64) {
    let ok = frame.iter().all(|v| v.is_finite()) && frame[1] > frame[0] && frame[3] > frame[2];
    let frame = if ok { frame } else { [-5.0, 5.0, -5.0, 5.0] };
    let center = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0];
    let radius = 0.36 * (frame[1] - frame[0]).min(frame[3] - frame[2]);
    // 縦は枠の 0.6 倍（0.72 倍だと、縦長の画面（390 × 844）で一番上の段の札が画面の右上の操作ボタンに隠れた。FN3 で直した）
    (center, radius, 0.72 * (frame[1] - frame[0]), 0.6 * (frame[3] - frame[2]))
}

/// ハッセ図を置く所: (中心, 使う幅, 使う高さ)（集合の集合の図。文書 26 の SN21）
pub(crate) fn hasse_room(frame: [f64; 4]) -> (P, f64, f64) {
    let (center, _, w, h) = hasse_frame(frame);
    (center, w, h)
}

/// 被覆関係 `cov`（(下, 上)）と段 `levels` の、点の位置（交差を減らす並べ替えの後。文書 26 の SN21）
pub(crate) fn hasse_places(n: usize, cov: &[(usize, usize)], levels: &[usize], frame: [f64; 4]) -> Vec<P> {
    hasse_places_by(n, cov, levels, frame, 4)
}

/// [`hasse_places`] で、並べ替えの回数を決める（元が多いときは 0）
pub(crate) fn hasse_places_by(n: usize, cov: &[(usize, usize)], levels: &[usize], frame: [f64; 4], sweeps: usize) -> Vec<P> {
    hasse_place(n, &arrange(n, cov, levels, frame, sweeps), frame)
}

/// 段の並びから点の位置（段の中は等間隔で中央に寄せる）
fn hasse_place(n: usize, layers: &[Vec<usize>], frame: [f64; 4]) -> Vec<P> {
    let (center, _, bw, bh) = hasse_frame(frame);
    let tiers = layers.len();
    let widest = layers.iter().map(Vec::len).max().unwrap_or(1);
    let dx = if widest > 1 { bw / (widest - 1) as f64 } else { 0.0 };
    let y_of = |l: usize| if tiers > 1 { center[1] - bh / 2.0 + bh * l as f64 / (tiers - 1) as f64 } else { center[1] };
    let mut nodes = vec![[0.0, 0.0]; n];
    for (l, layer) in layers.iter().enumerate() {
        let m = layer.len() as f64;
        for (k, &v) in layer.iter().enumerate() {
            nodes[v] = [center[0] + (k as f64 - (m - 1.0) / 2.0) * dx, y_of(l)];
        }
    }
    nodes
}

/// 被覆関係 `cov`（(下, 上) の順に並べてある）と段 `levels` のハッセ図（`layers` は段ごとの並び）
fn hasse_diagram(elements: Vec<Vec<f64>>, mut cov: Vec<(usize, usize)>, levels: Vec<usize>, layers: &[Vec<usize>], frame: [f64; 4]) -> Diagram {
    let n = elements.len();
    cov.sort_unstable();
    let (center, radius, _, _) = hasse_frame(frame);
    let nodes = hasse_place(n, layers, frame);
    let mut spacing = f64::INFINITY;
    for i in 0..n {
        for j in i + 1..n {
            spacing = spacing.min((nodes[i][0] - nodes[j][0]).hypot(nodes[i][1] - nodes[j][1]));
        }
    }
    if !spacing.is_finite() || spacing <= 0.0 {
        spacing = radius;
    }
    // 札の向き: つながる辺の向きから最も離れた向き（[`label_direction`]）
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in &cov {
        near[a].push(b);
        near[b].push(a);
    }
    let out = (0..n)
        .map(|v| {
            let dirs: Vec<f64> = near[v].iter().map(|&w| (nodes[w][1] - nodes[v][1]).atan2(nodes[w][0] - nodes[v][0])).collect();
            label_direction(&dirs)
        })
        .collect();
    let labels = elements.iter().map(|e| element_text(e)).collect();
    let edges = cov.into_iter().map(|(from, to)| Edge { from, to, style: SOLID }).collect();
    Diagram { elements, nodes, labels, edges, center, radius, layout: Layout::Hasse, out, spacing, levels, ..Diagram::blank() }
}

/// 段の中の並びを決める（交差を減らす並べ替え）。`cov` は (下, 上)、`levels` は段（`n` 個）
fn arrange(n: usize, cov: &[(usize, usize)], levels: &[usize], frame: [f64; 4], sweeps: usize) -> Vec<Vec<usize>> {
    let a = Arranger::new(n, cov, levels, frame, sweeps);
    let mut st = a.start();
    while st.stage != Stage::Done {
        a.unit(&mut st);
    }
    st.best.1
}

/// 段の中の並べ替えの途中の状態（[`Arranger`]。時間で区切る単位は、重心の並べ替え 1 回・仕上げの段 1 つ）
#[derive(Debug, Clone)]
struct ArrangeState {
    /// 重心の並べ替えの今の並び
    layers: Vec<Vec<usize>>,
    /// 交差の最も少ない並び (交差の数, 並び)
    best: (usize, Vec<Vec<usize>>),
    /// 仕上げに使った手間（[`SIFT_WORK`] まで）
    work: usize,
    stage: Stage,
}

/// 並べ替えの段階
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// 重心の並べ替えの s 回目
    Sweep(usize),
    /// 1 つずつ動かす仕上げ: 回・段・その回の始めの交差の数
    Sift { round: usize, l: usize, before: usize },
    /// となりの 2 つの段を同時に動かす仕上げの段
    Pair(usize),
    Done,
}

/// 並べ替えの道具（図ごとに決まるもの）。手間は決まった量で止める（結果は毎回同じ）。区切るのは時間でなく単位ごと（[`Self::unit`]）
struct Arranger<'a> {
    n: usize,
    cov: Vec<(usize, usize)>,
    levels: &'a [usize],
    frame: [f64; 4],
    sweeps: usize,
    tiers: usize,
    /// 交差を 1 回数える手間（辺の組の数）
    per: usize,
    /// 被覆の下の相手・上の相手（`cov` の順）
    lower: Vec<Vec<usize>>,
    upper: Vec<Vec<usize>>,
}

impl<'a> Arranger<'a> {
    fn new(n: usize, cov: &[(usize, usize)], levels: &'a [usize], frame: [f64; 4], sweeps: usize) -> Arranger<'a> {
        let mut cov = cov.to_vec();
        cov.sort_unstable();
        let tiers = levels.iter().max().map_or(0, |m| m + 1);
        // 交差を数える手間（辺の組の数）。重心の並べ替えは、1 回数えるのが [`SIFT_WORK`] を超える図ではしない
        // （辺が数千本を超える図。128 個までの図はいつも並べ替える）
        let per = cov.len() * cov.len() / 2 + n;
        let sweeps = if per > SIFT_WORK { 0 } else { sweeps };
        let mut lower: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut upper: Vec<Vec<usize>> = vec![Vec::new(); n];
        for &(a, b) in &cov {
            lower[b].push(a);
            upper[a].push(b);
        }
        Arranger { n, cov, levels, frame, sweeps, tiers, per, lower, upper }
    }

    fn place(&self, layers: &[Vec<usize>]) -> Vec<P> {
        hasse_place(self.n, layers, self.frame)
    }

    /// 並べ替えの前（段の中は番号の順）
    fn start(&self) -> ArrangeState {
        let mut layers: Vec<Vec<usize>> = vec![Vec::new(); self.tiers];
        for v in 0..self.n {
            layers[self.levels[v]].push(v);
        }
        if self.sweeps == 0 {
            return ArrangeState { best: (0, layers.clone()), layers, work: 0, stage: Stage::Done };
        }
        let c = crossings_of(&self.place(&layers), &self.cov);
        ArrangeState { best: (c, layers.clone()), layers, work: 0, stage: Stage::Sweep(0) }
    }

    /// 1 単位進める
    fn unit(&self, st: &mut ArrangeState) {
        let tiers = self.tiers;
        st.stage = match st.stage {
            Stage::Sweep(s) => {
                self.sweep(st, s);
                if s + 1 < self.sweeps { Stage::Sweep(s + 1) } else { Stage::Sift { round: 0, l: 0, before: st.best.0 } }
            }
            Stage::Sift { round, l, before } if l < tiers => {
                if self.sift(st, l) {
                    Stage::Pair(0)
                } else {
                    Stage::Sift { round, l: l + 1, before }
                }
            }
            Stage::Sift { round, before, .. } => {
                if st.best.0 == before || st.best.0 == 0 || round + 1 >= self.sweeps {
                    Stage::Pair(0)
                } else {
                    Stage::Sift { round: round + 1, l: 0, before: st.best.0 }
                }
            }
            Stage::Pair(l) if l + 1 < tiers && st.best.0 != 0 => {
                if self.pair(st, l) {
                    Stage::Done
                } else {
                    Stage::Pair(l + 1)
                }
            }
            Stage::Pair(_) | Stage::Done => Stage::Done,
        };
    }

    /// 重心の並べ替えの s 回目（偶数回は上へ、奇数回は下へ）
    fn sweep(&self, st: &mut ArrangeState, s: usize) {
        let up = s % 2 == 0;
        let range: Vec<usize> = if up { (1..self.tiers).collect() } else { (0..self.tiers.saturating_sub(1)).rev().collect() };
        let layers = &mut st.layers;
        let mut nodes = self.place(layers);
        for l in range {
            // 重心: 上へ並べるときは下の被覆の相手、下へは上の相手の横の位置の平均（相手が無ければ今の位置）
            let key = |v: usize| {
                let xs: Vec<f64> = if up { &self.lower[v] } else { &self.upper[v] }.iter().map(|&w| nodes[w][0]).collect();
                if xs.is_empty() { nodes[v][0] } else { xs.iter().sum::<f64>() / xs.len() as f64 }
            };
            let mut keyed: Vec<(f64, usize)> = layers[l].iter().map(|&v| (key(v), v)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            layers[l] = keyed.into_iter().map(|(_, v)| v).collect();
            nodes = self.place(layers);
        }
        let c = crossings_of(&nodes, &self.cov);
        if c < st.best.0 {
            st.best = (c, layers.clone());
        }
    }

    /// 仕上げ: 段 l の点を 1 つずつ、段の中のほかの位置へ動かしてみて、交差が減れば残す（重心だけでは同じ重心の並びが決まらず、
    /// 整除（1〜12）で 2 つ残った。となりどうしの入れ替えでは 2 つ先へ動かす並べ替えに届かない）。
    /// 交差を数える手間の合計は SIFT_WORK まで（超えたら true。要素が多い図で止まらないため。決まった手間なので結果は毎回同じ）
    fn sift(&self, st: &mut ArrangeState, l: usize) -> bool {
        // 点が 1 つの段は動かす先が無い（交差を数えない。段の多い図（全順序 2,000 個）で数えるだけの手間が 2 乗に効いた）
        if st.best.1[l].len() < 2 {
            return false;
        }
        let (cov, levels) = (&self.cov, self.levels);
        // 段 l の点を動かして変わるのは、段 l につながる辺の交差だけ（それだけを数えて比べる）
        let touch: Vec<bool> = cov.iter().map(|&(a, b)| levels[a] == l || levels[b] == l).collect();
        let mut here = crossings_touching(&self.place(&st.best.1), cov, &touch);
        let members = st.best.1[l].clone();
        for v in members {
            if st.best.0 == 0 {
                break;
            }
            let mut layers = st.best.1.clone();
            let at = layers[l].iter().position(|&w| w == v).unwrap_or(0);
            layers[l].remove(at);
            for k in 0..=layers[l].len() {
                if k == at {
                    continue;
                }
                st.work += self.per;
                if st.work > SIFT_WORK {
                    return true;
                }
                layers[l].insert(k, v);
                let c = crossings_touching(&self.place(&layers), cov, &touch);
                if c < here {
                    st.best = (st.best.0 - (here - c), layers.clone());
                    here = c;
                }
                layers[l].remove(k);
            }
        }
        false
    }

    /// となりの段 l・l + 1 の点を 1 つずつ同時に動かす（1 つずつ動かす仕上げでは届かない並べ替え。整除（1〜12）の 2 交差は、
    /// 5 を 2 の左へ・10 を 4 の左へと同時に動かすと 0 になる。FN3）。手間は上と合わせて SIFT_WORK まで（超えたら true）
    fn pair(&self, st: &mut ArrangeState, l: usize) -> bool {
        if st.best.1[l].len() < 2 || st.best.1[l + 1].len() < 2 {
            return false;
        }
        let (cov, levels) = (&self.cov, self.levels);
        let touch: Vec<bool> = cov.iter().map(|&(a, b)| [levels[a], levels[b]].iter().any(|&x| x == l || x == l + 1)).collect();
        let mut here = crossings_touching(&self.place(&st.best.1), cov, &touch);
        let (m1, m2) = (st.best.1[l].len(), st.best.1[l + 1].len());
        for v1 in 0..m1 {
            for k1 in (0..m1).filter(|&k| k != v1) {
                for v2 in 0..m2 {
                    for k2 in (0..m2).filter(|&k| k != v2) {
                        st.work += self.per;
                        if st.work > SIFT_WORK {
                            return true;
                        }
                        let mut layers = st.best.1.clone();
                        let x = layers[l].remove(v1);
                        layers[l].insert(k1, x);
                        let y = layers[l + 1].remove(v2);
                        layers[l + 1].insert(k2, y);
                        let c = crossings_touching(&self.place(&layers), cov, &touch);
                        if c < here {
                            st.best = (st.best.0 - (here - c), layers);
                            here = c;
                        }
                    }
                }
            }
        }
        false
    }
}

/// ハッセ図の仕上げの並べ替えの手間の上限（交差を調べる辺の組の数の合計。ネイティブで 40 ms ほど。整除（1〜128）はここで止まる）
const SIFT_WORK: usize = 10_000_000;

/// 札の向き: つながる辺の向き（角度）から最も離れた向き。右・左・下・上・斜めの 8 つから選び、右・左・下・上を 15° ぶん優先する
fn label_direction(dirs: &[f64]) -> P {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    let gap = |a: f64| dirs.iter().map(|d| (((a - d) % (2.0 * PI) + 3.0 * PI) % (2.0 * PI) - PI).abs()).fold(PI, f64::min);
    let cands = [0.0, PI, -FRAC_PI_2, FRAC_PI_2, FRAC_PI_4, 3.0 * FRAC_PI_4, -FRAC_PI_4, -3.0 * FRAC_PI_4];
    let bonus = 15f64.to_radians();
    let (_, a) = cands.iter().enumerate().fold((f64::NEG_INFINITY, 0.0), |best, (k, &a)| {
        let score = gap(a) + if k < 4 { bonus } else { 0.0 };
        if score > best.0 { (score, a) } else { best }
    });
    [a.cos(), a.sin()]
}

/// 辺（直線）どうしの交差の数（端を共有する辺どうしは数えない）
fn crossings_of(nodes: &[P], edges: &[(usize, usize)]) -> usize {
    crossings_touching(nodes, edges, &vec![true; edges.len()])
}

/// 辺の組のうち、少なくとも一方が `touch` の辺である組の交差の数
fn crossings_touching(nodes: &[P], edges: &[(usize, usize)], touch: &[bool]) -> usize {
    let cross = |o: P, a: P, b: P| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut count = 0;
    for (k, &(a, b)) in edges.iter().enumerate() {
        for (j, &(c, d)) in edges.iter().enumerate().skip(k + 1) {
            if !(touch[k] || touch[j]) || a == c || a == d || b == c || b == d {
                continue;
            }
            let (p, q, r, s) = (nodes[a], nodes[b], nodes[c], nodes[d]);
            let (d1, d2, d3, d4) = (cross(p, q, r), cross(p, q, s), cross(r, s, p), cross(r, s, q));
            if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
                count += 1;
            }
        }
    }
    count
}

/// 図の辺（直線で引いたとして）の交差の数（ハッセ図の並べ替えを確かめる）
pub fn crossings(d: &Diagram) -> usize {
    let edges: Vec<(usize, usize)> = d.edges.iter().filter(|e| e.from != e.to).map(|e| (e.from, e.to)).collect();
    crossings_of(&d.nodes, &edges)
}

/// 極大元・極小元・最大元・最小元の文（ハッセ図の説明。FN2）: 「極大元 7, 8, 9, 10, 11, 12 · 極小元 1 · 最小元 1」。
/// 最大元・最小元は有るときだけ。12 個を超えたら「ほか n 個」
pub fn extremal_text(d: &Diagram, inside: &dyn Fn(usize, usize) -> bool) -> String {
    const LISTED: usize = 12;
    let n = d.nodes.len();
    let list = |v: Vec<usize>| {
        let mut words: Vec<String> = v.iter().take(LISTED).map(|&i| d.labels[i].clone()).collect();
        if v.len() > LISTED {
            words.push(format!("ほか {} 個", v.len() - LISTED));
        }
        words.join(", ")
    };
    let maximal: Vec<usize> = (0..n).filter(|&i| !(0..n).any(|j| j != i && inside(i, j))).collect();
    let minimal: Vec<usize> = (0..n).filter(|&i| !(0..n).any(|j| j != i && inside(j, i))).collect();
    let mut parts = vec![format!("極大元 {}", list(maximal)), format!("極小元 {}", list(minimal))];
    if let Some(g) = (0..n).find(|&i| (0..n).all(|j| inside(j, i))) {
        parts.push(format!("最大元 {}", d.labels[g]));
    }
    if let Some(l) = (0..n).find(|&i| (0..n).all(|j| inside(i, j))) {
        parts.push(format!("最小元 {}", d.labels[l]));
    }
    parts.join(" · ")
}

/// 要素の名前（数は 6 桁まで、平面の点は (1, 2)）
pub(crate) fn element_text(e: &[f64]) -> String {
    let parts: Vec<String> = e.iter().map(|v| crate::critical::num_text(*v)).collect();
    if parts.len() == 1 { parts[0].clone() } else { format!("({})", parts.join(", ")) }
}

/// 図の線: 点（長さ 0 の線）・辺・矢じりを、NaN で区切った折れ線の並びにする（`Plot::Points` の `line: true`。縦は 0）
pub fn to_lines(d: &Diagram) -> Vec<[f64; 3]> {
    let s = d.sizes();
    let gap = [f64::NAN; 3];
    let mut out = Vec::new();
    for p in &d.nodes {
        out.extend([[p[0], p[1], 0.0], [p[0], p[1], 0.0], gap]);
    }
    // 像・逆像の部分集合の枠（FN3。閉じた折れ線）
    for f in &d.frames {
        out.extend(f.iter().map(|p| [p[0], p[1], 0.0]));
        out.push(gap);
    }
    for e in &d.edges {
        let path = d.edge_path(e);
        if e.style == DASHED {
            // 破線: 短い線の並び（推移閉包で足した辺）
            for dash in dashes(&path, 0.8 * s.head, 0.6 * s.head) {
                out.extend(dash.iter().map(|p| [p[0], p[1], 0.0]));
                out.push(gap);
            }
        } else {
            out.extend(path.iter().map(|p| [p[0], p[1], 0.0]));
            out.push(gap);
        }
        // ハッセ図は向きが下から上と決まっているので、矢じりを付けない
        if d.layout == Layout::Hasse {
            continue;
        }
        // 矢じり: 道の終わりの向きから ±25°
        let (a, b) = (path[path.len() - 2], path[path.len() - 1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        if l > 0.0 {
            let (ux, uy) = (dx / l, dy / l);
            let wing = |sign: f64| {
                let (c, sn) = (25f64.to_radians().cos(), sign * 25f64.to_radians().sin());
                let (rx, ry) = (ux * c - uy * sn, ux * sn + uy * c);
                [b[0] - rx * s.head, b[1] - ry * s.head, 0.0]
            };
            out.extend([wing(1.0), [b[0], b[1], 0.0], wing(-1.0), gap]);
        }
    }
    out
}

/// 折れ線を、長さ `on` の線と長さ `off` の間に切る（破線。最後の線は短くてもよい）
fn dashes(path: &[P], on: f64, off: f64) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    if !(on > 0.0 && off >= 0.0) {
        return vec![path.to_vec()];
    }
    let (mut drawing, mut left) = (true, on);
    let mut cur: Vec<P> = vec![path[0]];
    for w in path.windows(2) {
        let (mut a, b) = (w[0], w[1]);
        let mut len = (b[0] - a[0]).hypot(b[1] - a[1]);
        while len > left {
            let t = left / len;
            let m = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            if drawing {
                cur.push(m);
                out.push(std::mem::take(&mut cur));
            } else {
                cur = vec![m];
            }
            drawing = !drawing;
            len -= left;
            left = if drawing { on } else { off };
            a = m;
        }
        left -= len;
        if drawing {
            cur.push(b);
        }
    }
    if drawing && cur.len() > 1 {
        out.push(cur);
    }
    out
}

/// 性質 `k` の反例の印を、有向グラフの上に置く（D6 の有向グラフ版）: (塗った丸, 白丸, 折れ線)。
/// 組 (a, b) は、その辺の中ほどの点で指す（入る組は塗った丸、入らない組は白丸と、描かれていないその辺の道）。
/// 存在の主張の ✗（a から出る矢印が無い・b に来る矢印が無い）は、その点の白丸
pub fn witness_marks(d: &Diagram, report: &Report, k: usize) -> (Vec<P>, Vec<P>, Vec<Vec<P>>) {
    let v = report.verdicts[k];
    let (dl, dr) = report.dims;
    if v.grade != Grade::Refuted || dl != dr || !(1..=2).contains(&dl) {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let w = v.witness;
    if d.layout == Layout::Columns {
        return column_marks(d, k, &w, dl);
    }
    let el = |m: usize| d.index(&w[m * dl..(m + 1) * dl]);
    let need = match k {
        EACH_HAS | SURJECTIVE | REFLEXIVE | IRREFLEXIVE => 1,
        SYMMETRIC | ANTISYMMETRIC | COMPLETE => 2,
        _ => 3,
    };
    if need * dl > 6 {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let Some(ids) = (0..need).map(el).collect::<Option<Vec<usize>>>() else { return (Vec::new(), Vec::new(), Vec::new()) };
    let (a, b, c) = (ids[0], ids.get(1).copied().unwrap_or(0), ids.get(2).copied().unwrap_or(0));
    let pt = |i: usize, j: usize| d.pair_point(i, j);
    // 描いていない組の道（推移閉包の破線があれば、その道）
    let missing = |i: usize, j: usize| if d.has(i, j) { d.edge(i, j) } else { d.path(i, j, i != j) };
    match k {
        EACH_HAS | SURJECTIVE => (vec![], vec![d.nodes[a]], vec![]),
        REFLEXIVE => (vec![], vec![pt(a, a)], vec![missing(a, a)]),
        IRREFLEXIVE => (vec![pt(a, a)], vec![], vec![]),
        // y は 1 つまで: a から b₁・b₂ への 2 本
        AT_MOST_ONE => (vec![pt(a, b), pt(a, c)], vec![], vec![]),
        // 単射: a₁・a₂ から b への 2 本（証拠は [b, a₁, a₂]）
        INJECTIVE => (vec![pt(b, a), pt(c, a)], vec![], vec![]),
        SYMMETRIC => (vec![pt(a, b)], vec![pt(b, a)], vec![missing(b, a)]),
        ANTISYMMETRIC => (vec![pt(a, b), pt(b, a)], vec![], vec![]),
        TRANSITIVE => (vec![pt(a, b), pt(b, c)], vec![pt(a, c)], vec![missing(a, c)]),
        COMPLETE if a == b => (vec![], vec![pt(a, a)], vec![missing(a, a)]),
        COMPLETE => (vec![], vec![pt(a, b), pt(b, a)], vec![missing(a, b), missing(b, a)]),
        _ => (Vec::new(), Vec::new(), Vec::new()),
    }
}

/// 矢印図の上の反例の印（FN3）: 組 (x, y) は、x を [`Diagram::pair_columns`] の前の列、y を後の列で探し、その矢印の中ほどの点で指す
fn column_marks(d: &Diagram, k: usize, w: &[f64; 6], dl: usize) -> (Vec<P>, Vec<P>, Vec<Vec<P>>) {
    let none = || (Vec::new(), Vec::new(), Vec::new());
    let (cx, cy) = d.pair_columns;
    let at = |m: usize| w.get(m * dl..(m + 1) * dl);
    let x = |m: usize| at(m).and_then(|e| d.index_in(cx, e));
    let y = |m: usize| at(m).and_then(|e| d.index_in(cy, e));
    let pt = |i: usize, j: usize| d.pair_point(i, j);
    let missing = |i: usize, j: usize| if d.has(i, j) { d.edge(i, j) } else { d.path(i, j, false) };
    let pair = |a: usize, b: usize| Some((x(a)?, y(b)?));
    let got = match k {
        EACH_HAS => x(0).map(|a| (vec![], vec![d.nodes[a]], vec![])),
        SURJECTIVE => y(0).map(|b| (vec![], vec![d.nodes[b]], vec![])),
        REFLEXIVE => pair(0, 0).map(|(a, b)| (vec![], vec![pt(a, b)], vec![missing(a, b)])),
        IRREFLEXIVE => pair(0, 0).map(|(a, b)| (vec![pt(a, b)], vec![], vec![])),
        AT_MOST_ONE => pair(0, 1).zip(pair(0, 2)).map(|(p, q)| (vec![pt(p.0, p.1), pt(q.0, q.1)], vec![], vec![])),
        // 単射: 証拠は [b, a₁, a₂]
        INJECTIVE => pair(1, 0).zip(pair(2, 0)).map(|(p, q)| (vec![pt(p.0, p.1), pt(q.0, q.1)], vec![], vec![])),
        SYMMETRIC => pair(0, 1).zip(pair(1, 0)).map(|(p, q)| (vec![pt(p.0, p.1)], vec![pt(q.0, q.1)], vec![missing(q.0, q.1)])),
        ANTISYMMETRIC => pair(0, 1).zip(pair(1, 0)).map(|(p, q)| (vec![pt(p.0, p.1), pt(q.0, q.1)], vec![], vec![])),
        TRANSITIVE => match (pair(0, 1), pair(1, 2), pair(0, 2)) {
            (Some(p), Some(q), Some(r)) => Some((vec![pt(p.0, p.1), pt(q.0, q.1)], vec![pt(r.0, r.1)], vec![missing(r.0, r.1)])),
            _ => None,
        },
        COMPLETE => match (pair(0, 1), pair(1, 0)) {
            (Some(p), _) if at(0) == at(1) => Some((vec![], vec![pt(p.0, p.1)], vec![missing(p.0, p.1)])),
            (Some(p), Some(q)) => Some((vec![], vec![pt(p.0, p.1), pt(q.0, q.1)], vec![missing(p.0, p.1), missing(q.0, q.1)])),
            _ => None,
        },
        _ => None,
    };
    got.unwrap_or_else(none)
}

// ---------------------------------------------------------------------------
// 画面からの頼みと、描いた図
// ---------------------------------------------------------------------------

/// 画面からの頼み（`lib.rs` の `diagram_style`）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Request {
    /// 見せ方: 0 格子の点（既定）・1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す・4 矢印図（[`DOTS`]・[`DIGRAPH`]・[`HASSE`]・[`CLOSURE`]・[`ARROWS`]）
    pub view: u32,
    /// 並べる枠 [横の最小, 最大, 縦の最小, 最大]（⚙ で選んだときの表示範囲）
    pub frame: [f64; 4],
}

/// 描いた結果（[`take_drawn`]）
#[derive(Debug, Clone, Default)]
pub struct Drawn {
    /// 有向グラフにできる行か（台が A × A。⚙「見せ方」に有向グラフ・ハッセ図を出す）
    pub available: bool,
    /// 矢印図にできる行か（FN3。⚙「見せ方」に矢印図を出す）: 0 できない・1 関係（2 列）・2 合成 S ∘ R（3 列）・3 像・逆像（既定は数直線の点）
    pub arrows: u8,
    /// 有向グラフ・ハッセ図・矢印図で描いたなら、その図
    pub diagram: Option<Diagram>,
}

thread_local! {
    static REQUEST: Cell<Option<Request>> = const { Cell::new(None) };
    static DRAWN: RefCell<Option<Drawn>> = const { RefCell::new(None) };
    static PIXELS: Cell<Option<[f64; 2]>> = const { Cell::new(None) };
}

/// 次の式の組み立ての間だけ効く頼み（`None` で止める。描いた結果は [`take_drawn`] まで残す）。頼むときは前に描いた結果を捨てる
pub fn set_request(r: Option<Request>) {
    if r.is_some() {
        DRAWN.with(|d| *d.borrow_mut() = None);
    }
    REQUEST.with(|c| c.set(r));
}

/// 頼みの枠（[`Request::frame`]）の、画面の画素での大きさ [横, 縦]（矢印図の枠が札を囲む寸法。`lib.rs` の `diagram_style`。無ければ横 800 画素と見なす）
pub fn set_pixels(px: Option<[f64; 2]>) {
    PIXELS.with(|c| c.set(px.filter(|p| p.iter().all(|v| v.is_finite() && *v > 0.0))));
}

/// 描いた結果を取り出す（頼みが無かった・有限集合の関係の行でなければ None）
pub fn take_drawn() -> Option<Drawn> {
    DRAWN.with(|d| d.borrow_mut().take())
}

/// 描いた結果を覚える（図は後から [`keep_diagram`] で足す）
fn record(available: bool, arrows: u8) {
    DRAWN.with(|d| *d.borrow_mut() = Some(Drawn { available, arrows, diagram: None }));
}

/// 描いた図を覚える（[`record`] の後）
fn keep_diagram(diagram: Diagram) {
    DRAWN.with(|d| d.borrow_mut().get_or_insert_with(Drawn::default).diagram = Some(diagram));
}

/// 台が有限集合 `A × B` の関係の集合の定義 `⦃(a, b) ∣ ((a, b) ∈ A × B) ∧ 条件⦄`（平面の点の 4 つ組も）なら、
/// 有向グラフ（A × A のときだけ）・矢印図にできることを覚え、⚙ で選んでいれば図を返す（`equation` の集合の行の頭。頼みが無ければいつも None）。
/// 要素の数に上限は無い（決めたこと 1。時間のかかる所は [`square_plot`] が区切る）
pub fn finite_plot(formula: &Formula, params: &Params) -> Option<Plot> {
    let request = REQUEST.with(Cell::get)?;
    let Formula::Set(SetE::Builder { point, cond }) = formula else { return None };
    let sides = carrier(point, cond, params)?;
    let square = sides.left == sides.right;
    record(square, 1);
    if request.view == ARROWS {
        // 矢印図（FN3）: 左の列に A、右の列に B
        let rel = arrows::Finite { cells: cells_of(point, &sides, params), left: sides.left, right: sides.right };
        if let Some(p) = arrows::relation_arrows(&rel, &arrows::Shape::Plain, request.frame) {
            return Some(p);
        }
        return None;
    }
    let half = sides.half;
    if !square {
        // 台の左右が違う（A × B）関係は、有向グラフ・ハッセ図にしない（矢印図の役目）
        if half == 2 {
            crate::expand::add_note("⚙「見せ方」で矢印図にできます");
        } else if matches!(request.view, DIGRAPH | HASSE | CLOSURE) {
            crate::expand::add_note("有向グラフ・ハッセ図は、台が A × A（左右が同じ集合）のときだけ。格子の点で描いています");
        }
        return None;
    }
    if !matches!(request.view, DIGRAPH | HASSE | CLOSURE) {
        // 平面の点どうしの関係（4 つ組）は格子の点も描けないので、有向グラフにできることを添える
        if half == 2 {
            crate::expand::add_note("⚙「見せ方」で有向グラフにできます");
        }
        return None;
    }
    let cells = cells_of(point, &sides, params);
    square_plot(sides.left, &cells, request)
}

/// 台が A × A の関係（所属は `cells[i * n + j]`）を、有向グラフ・有向グラフ＋推移閉包・ハッセ図で描く。
/// ハッセ図は半順序のときだけ。そうでなければ成り立たない法則を書いて有向グラフで描く。
/// 要素の数に上限は無い（決めたこと 1）: 推移律・被覆関係・推移閉包は止まらない守りの器（[`crate::timing`]）で区切り、
/// 時間を過ぎたら途中まで描いて説明に「要素 300 個のうち 180 個まで描きました」（画面は「計算中」と続きの頼み）
pub(crate) fn square_plot(elements: Vec<Vec<f64>>, cells: &[Tri], request: Request) -> Option<Plot> {
    let n = elements.len();
    let edges = cells.iter().filter(|c| **c == Tri::Edge).count();
    let inside = |i: usize, j: usize| cells[i * n + j] == Tri::In;
    let rows = Bits::of(n, &inside);
    // 途中の状態の鍵: 組の表と枠（並べ替えの結果は枠に依る）
    let key = |what: &str| format!("diagram\u{1}{what}\u{1}{:016x}\u{1}{:?}", rows.digest(), request.frame.map(f64::to_bits));
    if request.view == HASSE {
        // ハッセ図（FN2）: 半順序のときだけ。そうでなければ、成り立たない法則を書いて有向グラフで描く
        let why = if edges > 0 {
            Some(format!("境目で決められない組が {edges} 個ある"))
        } else {
            match reflexive_antisymmetric_failure(&rows) {
                Some(law) => Some(format!("{law} ✗")),
                None => match hasse_sliced(elements.clone(), &rows, &inside, request.frame, &key("hasse")) {
                    Ok(plot) => return Some(plot),
                    Err(law) => Some(format!("{law} ✗")),
                },
            }
        };
        if let Some(why) = why {
            crate::expand::add_note(&format!("ハッセ図は半順序だけ（{why}）。有向グラフで描いています"));
        }
    }
    let mut d = digraph(elements, &inside, request.frame).ok()?;
    let added = if request.view == CLOSURE { closure_sliced(&mut d, &rows, &inside, &key("closure")) } else { None };
    let loops = d.edges.iter().filter(|e| e.from == e.to && e.style == SOLID).count();
    let solid = d.edges.iter().filter(|e| e.style == SOLID).count();
    let mut kind = format!("有向グラフ（点 {n} 個・矢印 {solid} 本。うち輪 {loops} 本）");
    match added {
        Some(0) => kind.push_str(if edges > 0 { "。推移閉包で足す矢印は無い" } else { "。推移閉包で足す矢印は無い（推移的）" }),
        Some(k) => kind.push_str(&format!("。推移閉包で足した {k} 本を破線で")),
        None => {}
    }
    if edges > 0 {
        kind.push_str(&format!("。境目で決められない組 {edges} 個は描いていない"));
    }
    crate::expand::set_kind(kind);
    let points = to_lines(&d);
    keep_diagram(d);
    Some(Plot::Points { points, line: true, sequence: None })
}

/// 時間で区切るハッセ図（[`square_plot`]。反射律・反対称律は確かめてある）。推移律が成り立たなければ Err（法則の名前）。
/// 要素を足し終えていなければ、足した要素（下に閉じた集合）のハッセ図を並べ替えずに描き、途中と知らせる。
/// 足し終えた後の交差を減らす並べ替え（決まった手間）も単位ごとに区切り、途中はそこまでの並びで描く
fn hasse_sliced(elements: Vec<Vec<f64>>, rows: &Bits, inside: &dyn Fn(usize, usize) -> bool, frame: [f64; 4], key: &str) -> Result<Plot, &'static str> {
    use crate::timing::{self, Resumed};
    let n = elements.len();
    let cols = rows.transpose();
    let (mut work, advance) = match timing::resume::<HasseWork>(key) {
        Resumed::Paused(w) | Resumed::Done(w) => (w, false),
        Resumed::Continue(Some(w)) => (w, true),
        Resumed::Continue(None) => (HasseWork::new(rows), true),
    };
    let job = timing::job();
    // 1 回の頼みで少なくとも 1 区切り（要素 1 つか、並べ替えの 1 単位）は進める
    let mut stepped = false;
    if advance {
        while !work.done() && !(stepped && job.out_of_time()) {
            work.step(rows, &cols);
            stepped = true;
        }
    }
    if work.failed {
        return Err("推移律");
    }
    let tiers_of = |levels: &[usize]| levels.iter().max().map_or(0, |m| m + 1);
    let (total, draw) = (timing::count_text(n as f64), |d: Diagram| {
        let points = to_lines(&d);
        keep_diagram(d);
        Plot::Points { points, line: true, sequence: None }
    });
    if !work.done() {
        // 途中: 足した要素だけのハッセ図（並べ替えない）
        let k = work.added;
        let picked: Vec<usize> = work.order[..k].to_vec();
        let mut at = vec![usize::MAX; n];
        picked.iter().enumerate().for_each(|(i, &v)| at[v] = i);
        let cov: Vec<(usize, usize)> = work.cov.iter().map(|&(a, b)| (at[a], at[b])).collect();
        let levels: Vec<usize> = picked.iter().map(|&v| work.levels[v]).collect();
        let els: Vec<Vec<f64>> = picked.iter().map(|&v| elements[v].clone()).collect();
        let layers = arrange(k, &cov, &levels, frame, 0);
        let d = hasse_diagram(els, cov, levels, &layers, frame);
        let done = timing::count_text(k as f64);
        timing::save(key, work, false);
        timing::note_unfinished(&format!("ハッセ図の要素 {total} 個のうち {done} 個まで"));
        crate::expand::add_note(&format!("要素 {total} 個のうち {done} 個まで描きました"));
        crate::expand::set_kind(format!("ハッセ図（点 {} 個・被覆の辺 {} 本・{} 段）", d.nodes.len(), d.edges.len(), tiers_of(&d.levels)));
        return Ok(draw(d));
    }
    // 交差を減らす並べ替え
    let arranger = Arranger::new(n, &work.cov, &work.levels, frame, 4);
    let mut st = work.arrange.take().unwrap_or_else(|| arranger.start());
    if advance {
        while st.stage != Stage::Done && !(stepped && job.out_of_time()) {
            arranger.unit(&mut st);
            stepped = true;
        }
    }
    let layers = st.best.1.clone();
    let finished = st.stage == Stage::Done;
    let d = hasse_diagram(elements, work.cov.clone(), work.levels.clone(), &layers, frame);
    crate::expand::set_kind(format!("ハッセ図（点 {n} 個・被覆の辺 {} 本・{} 段） · {}", d.edges.len(), tiers_of(&d.levels), extremal_text(&d, inside)));
    if !finished {
        // 途中: 全部の要素を、そこまでの並びで描く
        work.arrange = Some(st);
        timing::save(key, work, false);
        timing::note_unfinished("ハッセ図の並べ替え");
        crate::expand::add_note("辺の交差を減らす並べ替えの途中です");
    }
    Ok(draw(d))
}

/// 時間で区切る推移閉包（[`square_plot`]）: 終われば破線の辺を足して、足した本数。途中なら足さずに知らせて None
fn closure_sliced(d: &mut Diagram, rows: &Bits, inside: &dyn Fn(usize, usize) -> bool, key: &str) -> Option<usize> {
    use crate::timing::{self, Resumed};
    let n = rows.n;
    let (mut work, advance) = match timing::resume::<ClosureWork>(key) {
        Resumed::Paused(w) | Resumed::Done(w) => (w, false),
        Resumed::Continue(Some(w)) => (w, true),
        Resumed::Continue(None) => (ClosureWork { k: 0, m: rows.clone() }, true),
    };
    if advance {
        let job = timing::job();
        let mut stepped = false;
        while work.k < n && !(stepped && job.out_of_time()) {
            warshall_step(&mut work.m, work.k);
            work.k += 1;
            stepped = true;
        }
    }
    if work.k < n {
        let (done, total) = (timing::count_text(work.k as f64), timing::count_text(n as f64));
        timing::save(key, work, false);
        timing::note_unfinished(&format!("推移閉包の要素 {total} 個のうち {done} 個まで"));
        crate::expand::add_note(&format!("推移閉包は要素 {total} 個のうち {done} 個まで調べました"));
        return None;
    }
    let extra = closure_pairs(&work.m, inside);
    let added = extra.len();
    d.edges.extend(extra.into_iter().map(|(from, to)| Edge { from, to, style: DASHED }));
    d.edges.sort_by_key(|e| (e.from, e.to));
    Some(added)
}

/// 台が有限集合の関係の、左右の要素の一覧と台を外した条件（[`carrier`]）
pub(crate) struct Sides {
    pub left: Vec<Vec<f64>>,
    pub right: Vec<Vec<f64>>,
    pub cond: Formula,
    /// 左の変数の数（1 か、平面の点なら 2）
    pub half: usize,
}

/// 集合の定義の点と条件から、台 `A × B` の左右の要素の一覧・台を外した条件・左の変数の数（点の変数が違う変数 2 つか 4 つで、
/// 台（[`crate::relation::split_carrier`]）の左右が要素の並びに数え上げられるときだけ。左右は違う集合でもよい）
pub(crate) fn carrier(point: &Expr, cond: &Formula, params: &Params) -> Option<Sides> {
    let Expr::Tuple(items) = point else { return None };
    let vars: Vec<&str> = items.iter().map(|e| if let Expr::Var(v) = e { Some(v.as_str()) } else { None }).collect::<Option<_>>()?;
    if !matches!(vars.len(), 2 | 4) || (1..vars.len()).any(|k| vars[..k].contains(&vars[k])) {
        return None;
    }
    let half = vars.len() / 2;
    let (sets, cond) = crate::relation::split_carrier(cond, point, half);
    let (a, b) = sets?;
    let left = crate::relation::enumerate(&a, params)?;
    let right = if a == b { left.clone() } else { crate::relation::enumerate(&b, params)? };
    if left.is_empty() || right.is_empty() || left.iter().chain(&right).any(|e| e.len() != half) {
        return None;
    }
    Some(Sides { left, right, cond, half })
}

/// 全部の組 (左の要素 i, 右の要素 j) の所属（`i * 右の数 + j` の順。正確に比べられる組は正確に、ほかは 3 値の所属）
pub(crate) fn cells_of(point: &Expr, sides: &Sides, params: &Params) -> Vec<Tri> {
    let Expr::Tuple(items) = point else { return Vec::new() };
    let vars: Vec<String> = items.iter().filter_map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect();
    let half = sides.half;
    let r = crate::relation::Relation {
        name: String::new(),
        left: crate::relation::Side { vars: vars[..half].to_vec(), set: None },
        right: crate::relation::Side { vars: vars[half..].to_vec(), set: None },
        cond: sides.cond.clone(),
        declared: crate::relation::Declared::Set,
    };
    let pts: Vec<Vec<f64>> = sides.left.iter().flat_map(|a| sides.right.iter().map(move |b| a.iter().chain(b).copied().collect())).collect();
    let spread = {
        let (lo, hi) = sides.left.iter().chain(&sides.right).flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        if hi > lo { hi - lo } else { 1.0 }
    };
    crate::relation::finite::classify(&r, params, &pts, spread)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops_and_bends() {
        let els: Vec<Vec<f64>> = (1..=3).map(|k| vec![k as f64]).collect();
        // 1 → 2・2 → 1（両向き）・3 → 3（輪）
        let rel = |i: usize, j: usize| matches!((i, j), (0, 1) | (1, 0) | (2, 2));
        let d = digraph(els, &rel, [-5.0, 5.0, -5.0, 5.0]).unwrap();
        assert_eq!(d.edges.len(), 3);
        // 最初の点は上
        assert!((d.nodes[0][0]).abs() < 1e-12 && d.nodes[0][1] > 0.0);
        // 両向きの 2 本は、別々の側へ曲がる（中ほどの点が違う）
        let (m1, m2) = (d.pair_point(0, 1), d.pair_point(1, 0));
        assert!((m1[0] - m2[0]).hypot(m1[1] - m2[1]) > 0.1 * d.radius);
        // 輪は点の外側
        let lp = d.pair_point(2, 2);
        let out = |p: P| (p[0] - d.center[0]).hypot(p[1] - d.center[1]);
        assert!(out(lp) > d.radius);
        // 要素の数に上限は無い（BF18 の決めたこと 1。前は 24 個まで）
        assert!(digraph((0..25).map(|k| vec![k as f64]).collect(), &|_, _| false, [-1.0, 1.0, -1.0, 1.0]).is_ok());
    }

    /// 時間で区切るハッセ図（BF18 の決めたこと 1）: 作業の切れ目をとても小さくして 1 区切りずつ進めると、要素を足す所と並べ替えの所で
    /// 途中を知らせ、続けた結果は 1 回で作った図と同じ
    #[test]
    fn sliced_hasse_resumes() {
        use crate::timing;
        let n = 300;
        let inside = |i: usize, j: usize| (j + 1) % (i + 1) == 0;
        let els: Vec<Vec<f64>> = (1..=n).map(|k| vec![k as f64]).collect();
        let frame = [-10.0, 10.0, -6.0, 6.0];
        let rows = Bits::of(n, &inside);
        let once = hasse(els.clone(), &inside, frame, 4).unwrap();
        // どこで区切れるかは機械の忙しさで変わる（ほかの処理に割り込まれると、並べ替えが 1 回で終わる）。結果は毎回同じ、
        // 2 つの段のどちらでも区切れることは何回かのうちに見る
        timing::set_work_slice(1e-6);
        let (mut counted, mut sorted) = (false, false);
        for _ in 0..50 {
            timing::forget_all();
            let mut seen = Vec::new();
            let last = loop {
                let _s = timing::begin_slice();
                hasse_sliced(els.clone(), &rows, &inside, frame, "test-hasse").unwrap();
                let d = take_drawn().and_then(|d| d.diagram).unwrap();
                let u = timing::take_unfinished();
                if u.is_empty() {
                    break d;
                }
                seen.push(u);
                assert!(seen.len() < 100_000, "終わらない");
            };
            assert_eq!(last, once);
            counted |= seen.iter().any(|u| u.starts_with("ハッセ図の要素 300 個のうち "));
            sorted |= seen.iter().any(|u| u == "ハッセ図の並べ替え");
            if counted && sorted {
                break;
            }
        }
        timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
        assert!(counted && sorted, "{counted} {sorted}");
        // 半順序でない（推移律だけ ✗）: 途中で見つけて Err
        let near = |i: usize, j: usize| j == i || j == i + 1;
        let rows = Bits::of(50, &near);
        let _s = timing::begin_slice();
        assert_eq!(hasse_sliced((0..50).map(|k| vec![k as f64]).collect(), &rows, &near, frame, "test-near").err(), Some("推移律"));
        assert_eq!(partial_order_failure(50, &near), Some("推移律"));
    }

    /// 時間で区切る推移閉包（BF18）: 続けた結果は [`closure_extra`] と同じ
    #[test]
    fn sliced_closure_resumes() {
        use crate::timing;
        let n = 200;
        let chain = |i: usize, j: usize| j == i + 1;
        let rows = Bits::of(n, &chain);
        timing::forget_all();
        timing::set_work_slice(1e-6);
        let mut rounds = 0;
        let plain = digraph((0..n).map(|k| vec![k as f64]).collect(), &chain, [-1.0, 1.0, -1.0, 1.0]).unwrap();
        let (d, added) = loop {
            let mut d = plain.clone();
            let _s = timing::begin_slice();
            let added = closure_sliced(&mut d, &rows, &chain, "test-closure");
            rounds += 1;
            if timing::take_unfinished().is_empty() {
                break (d, added);
            }
            assert!(added.is_none() && rounds < 100_000);
        };
        timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
        // 回数は時計の刻みで変わる（1 目盛りの間に何段も進む）。2 回以上なら途中から続けている
        assert!(rounds > 1, "{rounds}");
        let extra = closure_extra(n, &chain);
        assert_eq!(added, Some(extra.len()));
        let dashed: Vec<(usize, usize)> = d.edges.iter().filter(|e| e.style == DASHED).map(|e| (e.from, e.to)).collect();
        assert_eq!(dashed, extra);
    }
}
