//! 有限集合の関係の図（`docs/plan-relations.md` の FN1・FN2。文書 13）: 要素を点、`a R b` を a から b への矢印にした有向グラフと、半順序のハッセ図。
//!
//! - 配置: 要素を、画面が渡す枠（⚙「見せ方」を選んだときの表示範囲）の中央の円の上に、上から時計回りに等間隔で並べる（24 個まで）
//! - 矢印は直線。両向きの組は、それぞれ進む向きの右へ少し曲げた 2 本。自分への矢印は、円の外向きの小さな輪
//! - 矢じりは式の線に入れる（反例の印の線は文字の色になるので、矢印と分ける）
//! - 札（要素の名前）は、点の外向き（輪の先）に置く。文字の大きさは画面が決める（拡大しても同じ。`Viewer.ts`）
//! - 推移閉包（FN2）: 有向グラフに、Warshall で求めた閉包で足される辺を破線（短い線の並び）で足す
//! - ハッセ図（FN2。[`hasse`]）: 半順序の被覆関係の辺だけを、下から上へ段に並べる（段は最長の鎖の長さ。矢じりは付けない）。128 個まで
//!
//! 描く道: 画面が [`set_request`] で見せ方を頼み、`equation` の集合の行の頭が [`finite_plot`] を呼ぶ。
//! 図は `Plot::Points`（`line: true`。点は長さ 0 の線、線は NaN で区切る）。札と、反例の印に使う図は [`take_drawn`] で `lib.rs` へ。
//! 矢印図（FN3）も、同じ [`Diagram`] に配置の関数を足す

use std::cell::{Cell, RefCell};

use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};
use crate::relation::judge::{Grade, Report, Tri};
use crate::relation::judge::{ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};

/// 有向グラフにできる要素の数の上限
pub const MAX_NODES: usize = 24;
/// ハッセ図にできる要素の数の上限（全部の組で半順序かを確かめる数。`relation::finite::FULL` と同じ）
pub const MAX_HASSE: usize = crate::relation::finite::FULL;

/// 見せ方の番号（`lib.rs` の `diagram_style` の `view`）: 0 格子の点（既定）・1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す
pub const DOTS: u32 = 0;
pub const DIGRAPH: u32 = 1;
pub const HASSE: u32 = 2;
pub const CLOSURE: u32 = 3;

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
}

/// 並べ方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// 円の上（有向グラフ）
    Circle,
    /// 段に並べる（ハッセ図。辺は矢じりの無い線）
    Hasse,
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
    fn sizes(&self) -> Sizes {
        let r = self.radius;
        let chord = self.spacing;
        Sizes { gap: (0.05 * r).min(0.2 * chord), head: (0.06 * r).min(0.25 * chord), loop_r: (0.06 * r).min(0.25 * chord), bend: 0.12 }
    }

    /// 点 `i` の外向き（札・輪の向き。単位の長さ）
    fn outward(&self, i: usize) -> P {
        self.out.get(i).copied().unwrap_or([0.0, 1.0])
    }

    fn has(&self, from: usize, to: usize) -> bool {
        self.edges.iter().any(|e| e.from == from && e.to == to)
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

    /// 辺の道（両向きの組は曲げる）
    fn edge_path(&self, e: &Edge) -> Vec<P> {
        self.path(e.from, e.to, e.from != e.to && self.has(e.to, e.from))
    }

    /// 組 (from, to) を図の上で指す点（反例の印）: 描いた辺ならその道の中ほど、描いていない組は曲げた道（輪）の中ほど
    fn pair_point(&self, from: usize, to: usize) -> P {
        let path = if self.has(from, to) { self.edge(from, to) } else { self.path(from, to, from != to) };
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
}

/// 有向グラフに並べる。`inside(i, j)` は (要素 i, 要素 j) が関係に入るか。`frame` は並べる枠 [横の最小, 最大, 縦の最小, 最大]。
/// 要素が 24 個を超えれば誤り
pub fn digraph(elements: Vec<Vec<f64>>, inside: &dyn Fn(usize, usize) -> bool, frame: [f64; 4]) -> Result<Diagram, String> {
    let n = elements.len();
    if n > MAX_NODES {
        return Err(format!("有向グラフは {MAX_NODES} 個まで（今は {n} 個）"));
    }
    let ok = frame.iter().all(|v| v.is_finite()) && frame[1] > frame[0] && frame[3] > frame[2];
    let frame = if ok { frame } else { [-5.0, 5.0, -5.0, 5.0] };
    let center = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0];
    let radius = 0.36 * (frame[1] - frame[0]).min(frame[3] - frame[2]);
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
    Ok(Diagram { elements, nodes, labels, edges, center, radius, layout: Layout::Circle, out, spacing, levels: Vec::new() })
}

/// 推移閉包（Warshall）で足される組（`inside` に無く、閉包に入る組。`(from, to)` の順に並べる）
pub fn closure_extra(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let mut m: Vec<bool> = (0..n * n).map(|k| inside(k / n, k % n)).collect();
    for k in 0..n {
        for i in 0..n {
            if m[i * n + k] {
                for j in 0..n {
                    if m[k * n + j] {
                        m[i * n + j] = true;
                    }
                }
            }
        }
    }
    (0..n * n).filter(|&k| m[k] && !inside(k / n, k % n)).map(|k| (k / n, k % n)).collect()
}

/// 有向グラフに、推移閉包で足される辺を破線で足す（FN2）。足した本数を返す
pub fn add_closure(d: &mut Diagram, inside: &dyn Fn(usize, usize) -> bool) -> usize {
    let extra = closure_extra(d.nodes.len(), inside);
    let added = extra.len();
    d.edges.extend(extra.into_iter().map(|(from, to)| Edge { from, to, style: DASHED }));
    d.edges.sort_by_key(|e| (e.from, e.to));
    added
}

/// 半順序でなければ、成り立たない最初の法則の名前（反射律・反対称律・推移律の順）
pub fn partial_order_failure(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Option<&'static str> {
    if (0..n).any(|i| !inside(i, i)) {
        return Some("反射律");
    }
    if (0..n).any(|i| (i + 1..n).any(|j| inside(i, j) && inside(j, i))) {
        return Some("反対称律");
    }
    let bad = (0..n).any(|a| (0..n).filter(|&b| inside(a, b)).any(|b| (0..n).any(|c| inside(b, c) && !inside(a, c))));
    bad.then_some("推移律")
}

/// 被覆関係（`a < b` で、間に入る要素の無い組。`(下, 上)` の順に並べる）。`inside` は半順序とする
pub fn covers(n: usize, inside: &dyn Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let lt = |i: usize, j: usize| i != j && inside(i, j);
    let mut out = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if lt(i, j) && !(0..n).any(|k| k != i && k != j && lt(i, k) && lt(k, j)) {
                out.push((i, j));
            }
        }
    }
    out
}

/// ハッセ図に並べる（FN2）。`inside` は半順序（[`partial_order_failure`] が None）とする。
/// 辺は被覆関係だけ（下から上へ。矢じりは付けない）。段は最長の鎖の長さ（極小元が 0 段）。
/// 段の中の並びは、となりの段の重心で `sweeps` 回（上へ・下へを交互に）並べ替え、辺の交差が最も少ない並びを使う（並べ替えの前より増えない）。
/// その後、段の中の点を 1 つずつほかの位置へ動かしてみて、交差が減れば残す（`sweeps` 回まで）。
/// 要素が [`MAX_HASSE`] 個を超えれば誤り
pub fn hasse(elements: Vec<Vec<f64>>, inside: &dyn Fn(usize, usize) -> bool, frame: [f64; 4], sweeps: usize) -> Result<Diagram, String> {
    let n = elements.len();
    if n > MAX_HASSE {
        return Err(format!("ハッセ図は {MAX_HASSE} 個まで（今は {n} 個）"));
    }
    let ok = frame.iter().all(|v| v.is_finite()) && frame[1] > frame[0] && frame[3] > frame[2];
    let frame = if ok { frame } else { [-5.0, 5.0, -5.0, 5.0] };
    let center = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0];
    let radius = 0.36 * (frame[1] - frame[0]).min(frame[3] - frame[2]);
    let (bw, bh) = (0.72 * (frame[1] - frame[0]), 0.72 * (frame[3] - frame[2]));
    let cov = covers(n, inside);
    // 段: 下にある要素の数の少ない順（線形拡大）に、被覆の下の段 + 1 の最大
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&v| ((0..n).filter(|&k| k != v && inside(k, v)).count(), v));
    let mut levels = vec![0usize; n];
    for &v in &order {
        levels[v] = cov.iter().filter(|c| c.1 == v).map(|c| levels[c.0] + 1).max().unwrap_or(0);
    }
    let tiers = levels.iter().max().map_or(0, |m| m + 1);
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); tiers];
    for v in 0..n {
        layers[levels[v]].push(v);
    }
    let widest = layers.iter().map(Vec::len).max().unwrap_or(1);
    let dx = if widest > 1 { bw / (widest - 1) as f64 } else { 0.0 };
    let y_of = |l: usize| if tiers > 1 { center[1] - bh / 2.0 + bh * l as f64 / (tiers - 1) as f64 } else { center[1] };
    let place = |layers: &[Vec<usize>]| -> Vec<P> {
        let mut nodes = vec![[0.0, 0.0]; n];
        for (l, layer) in layers.iter().enumerate() {
            let m = layer.len() as f64;
            for (k, &v) in layer.iter().enumerate() {
                nodes[v] = [center[0] + (k as f64 - (m - 1.0) / 2.0) * dx, y_of(l)];
            }
        }
        nodes
    };
    let mut nodes = place(&layers);
    let mut best = (crossings_of(&nodes, &cov), layers.clone());
    for s in 0..sweeps {
        let up = s % 2 == 0;
        let range: Vec<usize> = if up { (1..tiers).collect() } else { (0..tiers.saturating_sub(1)).rev().collect() };
        for l in range {
            // 重心: 上へ並べるときは下の被覆の相手、下へは上の相手の横の位置の平均（相手が無ければ今の位置）
            let key = |v: usize| {
                let xs: Vec<f64> = cov.iter().filter_map(|&(a, b)| if up && b == v { Some(nodes[a][0]) } else if !up && a == v { Some(nodes[b][0]) } else { None }).collect();
                if xs.is_empty() { nodes[v][0] } else { xs.iter().sum::<f64>() / xs.len() as f64 }
            };
            let mut keyed: Vec<(f64, usize)> = layers[l].iter().map(|&v| (key(v), v)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            layers[l] = keyed.into_iter().map(|(_, v)| v).collect();
            nodes = place(&layers);
        }
        let c = crossings_of(&nodes, &cov);
        if c < best.0 {
            best = (c, layers.clone());
        }
    }
    // 仕上げ: 段の中の点を 1 つずつ、段の中のほかの位置へ動かしてみて、交差が減れば残す（重心だけでは同じ重心の並びが決まらず、
    // 整除（1〜12）で 2 つ残った。となりどうしの入れ替えでは 2 つ先へ動かす並べ替えに届かない）
    // 交差を数える手間（辺の組の数）の合計は SIFT_WORK まで（要素が多い図で止まらないため。決まった手間なので結果は毎回同じ）
    let per = cov.len() * cov.len() / 2 + n;
    let mut work = 0usize;
    if sweeps > 0 {
        'sift: for _ in 0..sweeps {
            let before = best.0;
            for l in 0..tiers {
                // 段 l の点を動かして変わるのは、段 l につながる辺の交差だけ（それだけを数えて比べる）
                let touch: Vec<bool> = cov.iter().map(|&(a, b)| levels[a] == l || levels[b] == l).collect();
                let mut here = crossings_touching(&place(&best.1), &cov, &touch);
                let members = best.1[l].clone();
                for v in members {
                    if best.0 == 0 {
                        break;
                    }
                    let mut layers = best.1.clone();
                    let at = layers[l].iter().position(|&w| w == v).unwrap_or(0);
                    layers[l].remove(at);
                    for k in 0..=layers[l].len() {
                        if k == at {
                            continue;
                        }
                        work += per;
                        if work > SIFT_WORK {
                            break 'sift;
                        }
                        layers[l].insert(k, v);
                        let c = crossings_touching(&place(&layers), &cov, &touch);
                        if c < here {
                            best = (best.0 - (here - c), layers.clone());
                            here = c;
                        }
                        layers[l].remove(k);
                    }
                }
            }
            if best.0 == before || best.0 == 0 {
                break;
            }
        }
    }
    let nodes = place(&best.1);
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
    let out = (0..n)
        .map(|v| {
            let dirs: Vec<f64> = cov
                .iter()
                .filter_map(|&(a, b)| if a == v { Some(b) } else if b == v { Some(a) } else { None })
                .map(|w| (nodes[w][1] - nodes[v][1]).atan2(nodes[w][0] - nodes[v][0]))
                .collect();
            label_direction(&dirs)
        })
        .collect();
    let labels = elements.iter().map(|e| element_text(e)).collect();
    let edges = cov.into_iter().map(|(from, to)| Edge { from, to, style: SOLID }).collect();
    Ok(Diagram { elements, nodes, labels, edges, center, radius, layout: Layout::Hasse, out, spacing, levels })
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
fn element_text(e: &[f64]) -> String {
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

// ---------------------------------------------------------------------------
// 画面からの頼みと、描いた図
// ---------------------------------------------------------------------------

/// 画面からの頼み（`lib.rs` の `diagram_style`）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Request {
    /// 見せ方: 0 格子の点（既定）・1 有向グラフ・2 ハッセ図・3 有向グラフに推移閉包を足す（[`DOTS`]・[`DIGRAPH`]・[`HASSE`]・[`CLOSURE`]）
    pub view: u32,
    /// 並べる枠 [横の最小, 最大, 縦の最小, 最大]（⚙ で選んだときの表示範囲）
    pub frame: [f64; 4],
}

/// 描いた結果（[`take_drawn`]）
#[derive(Debug, Clone, Default)]
pub struct Drawn {
    /// 有向グラフにできる行か（⚙「見せ方」を出す）
    pub available: bool,
    /// 有向グラフで描いたなら、その図
    pub diagram: Option<Diagram>,
}

thread_local! {
    static REQUEST: Cell<Option<Request>> = const { Cell::new(None) };
    static DRAWN: RefCell<Option<Drawn>> = const { RefCell::new(None) };
}

/// 次の式の組み立ての間だけ効く頼み（`None` で止める。描いた結果は [`take_drawn`] まで残す）。頼むときは前に描いた結果を捨てる
pub fn set_request(r: Option<Request>) {
    if r.is_some() {
        DRAWN.with(|d| *d.borrow_mut() = None);
    }
    REQUEST.with(|c| c.set(r));
}

/// 描いた結果を取り出す（頼みが無かった・有限集合の関係の行でなければ None）
pub fn take_drawn() -> Option<Drawn> {
    DRAWN.with(|d| d.borrow_mut().take())
}

/// 台が有限集合 `A × A` の関係の集合の定義 `⦃(a, b) ∣ ((a, b) ∈ A × A) ∧ 条件⦄`（平面の点の 4 つ組も）なら、
/// 有向グラフにできることを覚え、⚙ で有向グラフを選んでいれば図を返す（`equation` の集合の行の頭。頼みが無ければいつも None）。
/// 要素が 24 個を超えれば、注記を足して None（今までどおり格子の点）
pub fn finite_plot(formula: &Formula, params: &Params) -> Option<Plot> {
    let request = REQUEST.with(Cell::get)?;
    let Formula::Set(SetE::Builder { point, cond }) = formula else { return None };
    let (elements, cond, half) = carrier(point, cond, params)?;
    DRAWN.with(|d| *d.borrow_mut() = Some(Drawn { available: true, diagram: None }));
    if !matches!(request.view, DIGRAPH | HASSE | CLOSURE) {
        // 平面の点どうしの関係（4 つ組）は格子の点も描けないので、有向グラフにできることを添える
        if half == 2 {
            crate::expand::add_note("⚙「見せ方」で有向グラフにできます");
        }
        return None;
    }
    let n = elements.len();
    let wants_hasse = request.view == HASSE;
    if wants_hasse && n > MAX_HASSE {
        crate::expand::add_note(&format!("ハッセ図は {MAX_HASSE} 個まで（今は {n} 個）。格子の点で描いています"));
        return None;
    }
    if !wants_hasse && n > MAX_NODES {
        crate::expand::add_note(&format!("有向グラフは {MAX_NODES} 個まで（今は {n} 個）。格子の点で描いています"));
        return None;
    }
    let Expr::Tuple(items) = point else { return None };
    let vars: Vec<String> = items.iter().filter_map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect();
    let r = crate::relation::Relation {
        name: String::new(),
        left: crate::relation::Side { vars: vars[..half].to_vec(), set: None },
        right: crate::relation::Side { vars: vars[half..].to_vec(), set: None },
        cond,
        declared: crate::relation::Declared::Set,
    };
    let pts: Vec<Vec<f64>> = elements.iter().flat_map(|a| elements.iter().map(move |b| a.iter().chain(b).copied().collect())).collect();
    let spread = {
        let (lo, hi) = elements.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        if hi > lo { hi - lo } else { 1.0 }
    };
    let cells = crate::relation::finite::classify(&r, params, &pts, spread);
    let edges = cells.iter().filter(|c| **c == Tri::Edge).count();
    let inside = |i: usize, j: usize| cells[i * n + j] == Tri::In;
    if wants_hasse {
        // ハッセ図（FN2）: 半順序のときだけ。そうでなければ、成り立たない法則を書いて有向グラフ（24 個を超えれば格子の点）で描く
        let why = if edges > 0 { Some(format!("境目で決められない組が {edges} 個ある")) } else { partial_order_failure(n, &inside).map(|law| format!("{law} ✗")) };
        match why {
            None => {
                let d = hasse(elements, &inside, request.frame, 4).ok()?;
                let tiers = d.levels.iter().max().map_or(0, |m| m + 1);
                crate::expand::set_kind(format!("ハッセ図（点 {n} 個・被覆の辺 {} 本・{tiers} 段） · {}", d.edges.len(), extremal_text(&d, &inside)));
                let points = to_lines(&d);
                DRAWN.with(|x| *x.borrow_mut() = Some(Drawn { available: true, diagram: Some(d) }));
                return Some(Plot::Points { points, line: true, sequence: None });
            }
            Some(why) if n > MAX_NODES => {
                crate::expand::add_note(&format!("ハッセ図は半順序だけ（{why}）。格子の点で描いています"));
                return None;
            }
            Some(why) => crate::expand::add_note(&format!("ハッセ図は半順序だけ（{why}）。有向グラフで描いています")),
        }
    }
    let mut d = digraph(elements, &inside, request.frame).ok()?;
    let added = if request.view == CLOSURE { Some(add_closure(&mut d, &inside)) } else { None };
    let loops = d.edges.iter().filter(|e| e.from == e.to && e.style == SOLID).count();
    let mut kind = format!("有向グラフ（点 {n} 個・矢印 {} 本。うち輪 {loops} 本）", d.edges.len() - added.unwrap_or(0));
    match added {
        Some(0) => kind.push_str("。推移閉包で足す矢印は無い（推移的）"),
        Some(k) => kind.push_str(&format!("。推移閉包で足した {k} 本を破線で")),
        None => {}
    }
    if edges > 0 {
        kind.push_str(&format!("。境目で決められない組 {edges} 個は描いていない"));
    }
    crate::expand::set_kind(kind);
    let points = to_lines(&d);
    DRAWN.with(|x| *x.borrow_mut() = Some(Drawn { available: true, diagram: Some(d) }));
    Some(Plot::Points { points, line: true, sequence: None })
}

/// 集合の定義の点と条件から、台 `A × A` の要素の一覧・台を外した条件・左の変数の数（点の変数が違う変数 2 つか 4 つで、
/// 台（[`crate::relation::split_carrier`]）の左右が同じ要素の並びに数え上げられるときだけ）
fn carrier(point: &Expr, cond: &Formula, params: &Params) -> Option<(Vec<Vec<f64>>, Formula, usize)> {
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
    if left != right || left.is_empty() || left.iter().any(|e| e.len() != half) {
        return None;
    }
    Some((left, cond, half))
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
        // 24 個まで
        assert!(digraph((0..25).map(|k| vec![k as f64]).collect(), &|_, _| false, [-1.0, 1.0, -1.0, 1.0]).is_err());
    }
}
