//! 有限集合の関係の図（`docs/plan-relations.md` の FN1。文書 13）: 要素を点、`a R b` を a から b への矢印にした有向グラフ。
//!
//! - 配置: 要素を、画面が渡す枠（⚙「見せ方」を選んだときの表示範囲）の中央の円の上に、上から時計回りに等間隔で並べる（24 個まで）
//! - 矢印は直線。両向きの組は、それぞれ進む向きの右へ少し曲げた 2 本。自分への矢印は、円の外向きの小さな輪
//! - 矢じりは式の線に入れる（反例の印の線は文字の色になるので、矢印と分ける）
//! - 札（要素の名前）は、点の外向き（輪の先）に置く。文字の大きさは画面が決める（拡大しても同じ。`Viewer.ts`）
//!
//! 描く道: 画面が [`set_request`] で見せ方を頼み、`equation` の集合の行の頭が [`finite_plot`] を呼ぶ。
//! 図は `Plot::Points`（`line: true`。点は長さ 0 の線、線は NaN で区切る）。札と、反例の印に使う図は [`take_drawn`] で `lib.rs` へ。
//! ハッセ図（FN2）・矢印図（FN3）も、同じ [`Diagram`] に配置の関数を足す

use std::cell::{Cell, RefCell};

use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};
use crate::relation::judge::{Grade, Report, Tri};
use crate::relation::judge::{ANTISYMMETRIC, AT_MOST_ONE, COMPLETE, EACH_HAS, INJECTIVE, IRREFLEXIVE, REFLEXIVE, SURJECTIVE, SYMMETRIC, TRANSITIVE};

/// 有向グラフにできる要素の数の上限
pub const MAX_NODES: usize = 24;

/// 平面の点 [横, 縦]
type P = [f64; 2];

/// 辺の見せ方: 0 実線・1 破線（推移閉包で足した辺。FN2）・2 強調
pub const SOLID: u8 = 0;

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
    /// 並べた円の中心と半径
    pub center: P,
    pub radius: f64,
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
        let n = self.nodes.len();
        let r = self.radius;
        let chord = if n > 1 { 2.0 * r * (std::f64::consts::PI / n as f64).sin() } else { r };
        Sizes { gap: (0.05 * r).min(0.2 * chord), head: (0.06 * r).min(0.25 * chord), loop_r: (0.06 * r).min(0.25 * chord), bend: 0.12 }
    }

    /// 点 `i` の外向き（円の中心から離れる向き。単位の長さ）
    fn outward(&self, i: usize) -> P {
        let p = self.nodes[i];
        let d = [p[0] - self.center[0], p[1] - self.center[1]];
        let l = d[0].hypot(d[1]);
        if l > 0.0 { [d[0] / l, d[1] / l] } else { [0.0, 1.0] }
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
    let nodes = (0..n)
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
    Ok(Diagram { elements, nodes, labels, edges, center, radius })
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
        out.extend(path.iter().map(|p| [p[0], p[1], 0.0]));
        out.push(gap);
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
    let missing = |i: usize, j: usize| d.path(i, j, i != j);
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
    /// 見せ方: 0 格子の点（既定）・1 有向グラフ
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
    if request.view != 1 {
        // 平面の点どうしの関係（4 つ組）は格子の点も描けないので、有向グラフにできることを添える
        if half == 2 {
            crate::expand::add_note("⚙「見せ方」で有向グラフにできます");
        }
        return None;
    }
    let n = elements.len();
    if n > MAX_NODES {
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
    let d = digraph(elements, &|i, j| cells[i * n + j] == Tri::In, request.frame).ok()?;
    let loops = d.edges.iter().filter(|e| e.from == e.to).count();
    let mut kind = format!("有向グラフ（点 {n} 個・矢印 {} 本。うち輪 {loops} 本）", d.edges.len());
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
