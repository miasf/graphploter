//! 矢印図と、有限集合の像・逆像（`docs/plan-relations.md` の FN3。文書 13）。
//!
//! - 台が有限集合 A × B の関係を、A を左の列・B を右の列に並べ、a R b なら a から b へ矢印を引く（[`columns`]）。
//!   矢印の出ない左の点・来ない右の点を灰色、2 本以上の点を赤にする（RL8 の「写像か」の色の意味とそろえる。[`Diagram::tones`]）
//! - 逆関係 `R^(-1)` の行は、R と同じ列に並べて矢印を逆向きに（右から左へ）。合成 `S∘R` の行は 3 列（A → B → C）
//! - 像 `f[A₀]`・逆像 `f^(-1)[B₀]` の行は、部分集合と像の点を塗った丸にし、列の中で続けて並べて角の丸い枠で囲む（オイラー図。1 列に枠 1 つ）。
//!   説明は「f[{1, 2}] = {0, 1}」（要素 16 個まで）。既定（数直線の点）では、像・逆像の要素を数直線の上の点で描く
//! - 逆関係・合成の行の既定（格子の点）は、全部の組を調べて入る組の点を描く（FN0 の定義の行と同じ絵）

use std::cell::Cell;

use super::{keep_diagram, label_direction, record, square_plot, to_lines, Diagram, Edge, Layout, Request, ARROWS, CLOSURE, DIGRAPH, DOTS, HASSE, MAX_HASSE, MAX_NODES, P, SOLID, TONE_GRAY, TONE_PICKED, TONE_PLAIN, TONE_RED};
use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{Formula, SetE};
use crate::relation::judge::Tri;

/// 矢印図の 1 列に並べられる要素の数（ハッセ図と同じ。全数の判定の数）
pub const MAX_COLUMN: usize = MAX_HASSE;

/// 説明に並べる要素の数（像・逆像。これを超えたら「…（n 個）」）
const LISTED: usize = 16;

/// 色の付いた点の説明に並べる数（これを超えたら「ほか n 個」）
const TONE_LISTED: usize = 12;

/// 台が有限集合の関係（左右の要素と、全部の組の所属）
#[derive(Debug, Clone, PartialEq)]
pub struct Finite {
    pub left: Vec<Vec<f64>>,
    pub right: Vec<Vec<f64>>,
    /// 組 (left[i], right[j]) の所属（`cells[i * right.len() + j]`）
    pub cells: Vec<Tri>,
}

impl Finite {
    pub fn cell(&self, i: usize, j: usize) -> Tri {
        self.cells[i * self.right.len() + j]
    }

    pub fn inside(&self, i: usize, j: usize) -> bool {
        self.cell(i, j) == Tri::In
    }

    /// 境目で決められない組の数
    pub fn unsure(&self) -> usize {
        self.cells.iter().filter(|c| **c == Tri::Edge).count()
    }

    /// 左右を入れ替えた関係（逆関係）
    pub fn transpose(&self) -> Finite {
        let (n, m) = (self.left.len(), self.right.len());
        Finite { left: self.right.clone(), right: self.left.clone(), cells: (0..m * n).map(|k| self.cell(k % n, k / n)).collect() }
    }

    /// 名前・集合の定義・逆関係・合成から、台が有限集合の関係を作る（台が数え上げられなければ None）
    pub fn of_set(s: &SetE, params: &Params) -> Option<Finite> {
        of_set_depth(s, params, 0)
    }
}

fn of_set_depth(s: &SetE, params: &Params, depth: usize) -> Option<Finite> {
    match s {
        SetE::Named(n) if depth < 8 => of_set_depth(&crate::expand::set_def(n)?, params, depth + 1),
        SetE::Builder { point, cond } => {
            let sides = super::carrier(point, cond, params)?;
            Some(Finite { cells: super::cells_of(point, &sides, params), left: sides.left, right: sides.right })
        }
        SetE::Inverse(a) => Some(of_set_depth(a, params, depth + 1)?.transpose()),
        SetE::Compose(s, r) => {
            let r = of_set_depth(r, params, depth + 1)?;
            let s = of_set_depth(s, params, depth + 1)?;
            Some(compose(&r, &s).0)
        }
        _ => None,
    }
}

/// 合成 S ∘ R（R で行ってから S）。R の右の要素を S の左の要素の中から探してつなぐ（無い要素はつながない）。
/// 組 (a, c) は、ある b で (a, b) ∈ R・(b, c) ∈ S が両方入れば入る、両方とも「入らない」でない b があれば境目、ほかは入らない。
/// 戻り値の 2 つ目は、R の右の要素ごとの S の左の番号
pub fn compose(r: &Finite, s: &Finite) -> (Finite, Vec<Option<usize>>) {
    let (n, mid, k) = (r.left.len(), r.right.len(), s.right.len());
    let link: Vec<Option<usize>> = r.right.iter().map(|b| s.left.iter().position(|x| x == b)).collect();
    // 行ごとの集合（64 個ずつの語）で、入る・入らないでない、を別々に足す
    let words = k.div_ceil(64);
    let row = |want: &dyn Fn(Tri) -> bool, j: usize| -> Vec<u64> {
        let mut v = vec![0u64; words];
        for c in 0..k {
            if want(s.cell(j, c)) {
                v[c / 64] |= 1 << (c % 64);
            }
        }
        v
    };
    let s_in: Vec<Option<Vec<u64>>> = link.iter().map(|l| l.map(|j| row(&|t| t == Tri::In, j))).collect();
    let s_maybe: Vec<Option<Vec<u64>>> = link.iter().map(|l| l.map(|j| row(&|t| t != Tri::Out, j))).collect();
    let mut cells = Vec::with_capacity(n * k);
    for a in 0..n {
        let (mut yes, mut maybe) = (vec![0u64; words], vec![0u64; words]);
        for b in 0..mid {
            let t = r.cell(a, b);
            if t == Tri::In {
                if let Some(v) = &s_in[b] {
                    yes.iter_mut().zip(v).for_each(|(x, y)| *x |= y);
                }
            }
            if t != Tri::Out {
                if let Some(v) = &s_maybe[b] {
                    maybe.iter_mut().zip(v).for_each(|(x, y)| *x |= y);
                }
            }
        }
        for c in 0..k {
            let bit = 1u64 << (c % 64);
            cells.push(if yes[c / 64] & bit != 0 {
                Tri::In
            } else if maybe[c / 64] & bit != 0 {
                Tri::Edge
            } else {
                Tri::Out
            });
        }
    }
    (Finite { left: r.left.clone(), right: s.right.clone(), cells }, link)
}

/// 矢印図の形
pub enum Shape {
    /// 関係そのもの（定義の行）: 左の列から右の列へ
    Plain,
    /// 逆関係（元の関係 R と同じ列に並べ、右から左へ）。中身は元の R
    Inverse(Finite),
    /// 合成 S ∘ R（3 列）: R・S と、説明に使う名前（S ∘ R・R・S）
    Compose { r: Finite, s: Finite, names: [String; 3] },
}

// ---------------------------------------------------------------------------
// 並べ方
// ---------------------------------------------------------------------------

/// 列に並べる（矢印図）。`cols` は列ごとの要素（上から）、`links` は点の番号（列の順に通した番号）の組 (from, to)。
/// 列は枠の中央に横に等間隔、列の中の点は縦に等間隔で中央に寄せる。札は左の列は左、右の列は右、真ん中の列はつながる線の無い向き。
/// 1 列が [`MAX_COLUMN`] 個を超えれば誤り
pub fn columns(cols: Vec<Vec<Vec<f64>>>, links: &[(usize, usize)], frame: [f64; 4]) -> Result<Diagram, String> {
    if let Some(n) = cols.iter().map(Vec::len).find(|&n| n > MAX_COLUMN) {
        return Err(format!("矢印図は 1 列 {MAX_COLUMN} 個まで（今は {n} 個）"));
    }
    let ok = frame.iter().all(|v| v.is_finite()) && frame[1] > frame[0] && frame[3] > frame[2];
    let frame = if ok { frame } else { [-5.0, 5.0, -5.0, 5.0] };
    let (w, h) = (frame[1] - frame[0], frame[3] - frame[2]);
    let center = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0];
    let k = cols.len().max(1);
    // 使う広さは枠の 0.6 倍（左右の列の外に札と像・逆像の枠、上に画面の右上の操作ボタンが来るので、円・ハッセ図の 0.72 倍より狭く）
    let (bw, bh) = (0.6 * w, 0.6 * h);
    // 列の間: 枠の幅を列で等分（縦の広さより広くしない。横長の画面で列が離れすぎないように）
    let gap = if k > 1 { (bw / (k - 1) as f64).min(bh) } else { 0.0 };
    let tallest = cols.iter().map(Vec::len).max().unwrap_or(1);
    // 列の中の点の間: 最も多い列が枠の高さに収まるように（列の間の 0.4 倍より広くしない。点の少ない列が縦に間延びしないように）
    let dy = if tallest > 1 { (bh / (tallest - 1) as f64).min(if k > 1 { 0.4 * gap } else { bh }) } else { 0.0 };
    let mut elements = Vec::new();
    let mut nodes = Vec::new();
    let mut column = Vec::new();
    for (c, col) in cols.into_iter().enumerate() {
        let x = center[0] + (c as f64 - (k - 1) as f64 / 2.0) * gap;
        let m = col.len();
        for (i, e) in col.into_iter().enumerate() {
            nodes.push([x, center[1] + ((m as f64 - 1.0) / 2.0 - i as f64) * dy]);
            elements.push(e);
            column.push(c);
        }
    }
    let n = nodes.len();
    let edges: Vec<Edge> = links.iter().filter(|(a, b)| *a < n && *b < n && a != b).map(|&(from, to)| Edge { from, to, style: SOLID }).collect();
    let out = (0..n)
        .map(|v| match column[v] {
            0 if k > 1 => [-1.0, 0.0],
            c if c + 1 == k && k > 1 => [1.0, 0.0],
            _ => {
                let dirs: Vec<f64> = edges
                    .iter()
                    .filter_map(|e| if e.from == v { Some(e.to) } else if e.to == v { Some(e.from) } else { None })
                    .map(|u| (nodes[u][1] - nodes[v][1]).atan2(nodes[u][0] - nodes[v][0]))
                    .collect();
                label_direction(&dirs)
            }
        })
        .collect();
    let spacing = match (dy > 0.0, gap > 0.0) {
        (true, true) => dy.min(gap),
        (true, false) => dy,
        (false, true) => gap,
        _ => 0.36 * w.min(h),
    };
    let labels = elements.iter().map(|e| super::element_text(e)).collect();
    Ok(Diagram {
        elements,
        nodes,
        labels,
        edges,
        center,
        radius: 0.36 * w.min(h),
        layout: Layout::Columns,
        out,
        spacing,
        levels: Vec::new(),
        tones: vec![TONE_PLAIN; n],
        column,
        frames: Vec::new(),
        pair_columns: (0, k.saturating_sub(1)),
    })
}

/// 部分集合を続けて並べる順（`member` の要素を、最初の要素の位置から続けて並べる。ほかの順は変えない）
pub fn grouped(member: &[bool]) -> Vec<usize> {
    let n = member.len();
    let Some(first) = member.iter().position(|&m| m) else { return (0..n).collect() };
    let mut out: Vec<usize> = (0..first).filter(|&i| !member[i]).collect();
    out.extend((0..n).filter(|&i| member[i]));
    out.extend((first..n).filter(|&i| !member[i]));
    out
}

/// 点 `members`（同じ列）を、札も入れて角の丸い枠で囲む（オイラー図）。札の大きさは画面の画素で決まるので、
/// 頼みの枠の画素の大きさ（[`super::set_pixels`]。無ければ横 800 画素）から、選んだときの拡大での札の幅を見積もる
pub fn add_frame(d: &mut Diagram, members: &[usize], frame_width: f64) {
    let Some(&first) = members.first() else { return };
    let px = super::PIXELS.with(Cell::get).map_or(800.0, |p| p[0]);
    let per = if frame_width.is_finite() && frame_width > 0.0 { frame_width / px } else { 0.01 };
    let c = d.column.get(first).copied().unwrap_or(0);
    let last = d.column.iter().max().copied().unwrap_or(0);
    let xs: Vec<f64> = members.iter().map(|&i| d.nodes[i][0]).collect();
    let ys: Vec<f64> = members.iter().map(|&i| d.nodes[i][1]).collect();
    let (x0, x1) = (xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    let (y0, y1) = (ys.iter().copied().fold(f64::INFINITY, f64::min), ys.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    // 札の幅（13 px の太字の数字 1 文字 8 px ほど＋余白）と、点から札までの間（輪の先 + 4 px）
    let chars = members.iter().map(|&i| d.labels[i].chars().count()).max().unwrap_or(1) as f64;
    let label = 2.0 * d.sizes().loop_r + (4.0 + 8.0 * chars + 10.0) * per;
    let pad = 14.0 * per;
    let pad_y = 16.0 * per;
    let (left, right) = match c {
        0 if last > 0 => (x0 - label, x1 + pad),
        c if c == last && last > 0 => (x0 - pad, x1 + label),
        _ => (x0 - pad, x1 + pad),
    };
    let (bottom, top) = (y0 - pad_y, y1 + pad_y);
    let r = (10.0 * per).min(0.5 * (right - left)).min(0.5 * (top - bottom));
    let mut path: Vec<P> = Vec::new();
    // 右上の角から反時計回り（角ごとに 6 等分の 1/4 円）
    let corners = [([right - r, top - r], 0.0), ([left + r, top - r], 0.5), ([left + r, bottom + r], 1.0), ([right - r, bottom + r], 1.5)];
    for (cc, start) in corners {
        for s in 0..=6 {
            let a = std::f64::consts::PI * (start + 0.5 * s as f64 / 6.0);
            path.push([cc[0] + r * a.cos(), cc[1] + r * a.sin()]);
        }
    }
    path.push(path[0]);
    d.frames.push(path);
}

/// 矢印の数から点の色分け: 出る側の点は出る矢印、来る側の点は来る矢印が 0 本なら灰色、2 本以上なら赤
fn degree_tones(n: usize, m: usize, inside: &dyn Fn(usize, usize) -> bool) -> (Vec<u8>, Vec<u8>) {
    let tone = |k: usize| match k {
        0 => TONE_GRAY,
        1 => TONE_PLAIN,
        _ => TONE_RED,
    };
    let src = (0..n).map(|i| tone((0..m).filter(|&j| inside(i, j)).count())).collect();
    let dst = (0..m).map(|j| tone((0..n).filter(|&i| inside(i, j)).count())).collect();
    (src, dst)
}

/// 名前の並び（12 個まで。超えたら「ほか n 個」）
fn names_text(labels: &[String]) -> String {
    let mut words: Vec<String> = labels.iter().take(TONE_LISTED).cloned().collect();
    if labels.len() > TONE_LISTED {
        words.push(format!("ほか {} 個", labels.len() - TONE_LISTED));
    }
    words.join(", ")
}

/// 色分けの説明: 「赤: 2 本以上来る 1」など。色の付いた点が無ければ「どの点も矢印 1 本（全単射）」。
/// `words` は [出る側の 0 本, 2 本以上, 来る側の 0 本, 2 本以上] の言い方
fn tones_text(src: &[u8], src_labels: &[String], dst: &[u8], dst_labels: &[String], words: [&str; 4], all_one: &str) -> String {
    let pick = |t: &[u8], l: &[String], want: u8| -> Vec<String> { t.iter().zip(l).filter(|(x, _)| **x == want).map(|(_, s)| s.clone()).collect() };
    let mut parts = Vec::new();
    for (k, (t, l, want)) in [(src, src_labels, TONE_GRAY), (src, src_labels, TONE_RED), (dst, dst_labels, TONE_GRAY), (dst, dst_labels, TONE_RED)].into_iter().enumerate() {
        let v = pick(t, l, want);
        if !v.is_empty() {
            let color = if want == TONE_GRAY { "灰色" } else { "赤" };
            parts.push(format!("{color}: {} {}", words[k], names_text(&v)));
        }
    }
    if parts.is_empty() {
        all_one.to_string()
    } else {
        parts.join(" · ")
    }
}

/// 関係の矢印図（定義の行・逆関係・合成）を描く。1 列が多すぎれば注記を足して None（呼ぶ側が格子の点で描く）
pub fn relation_arrows(rel: &Finite, shape: &Shape, frame: [f64; 4]) -> Option<Plot> {
    let unsure = rel.unsure();
    let (d, kind) = match shape {
        Shape::Plain | Shape::Inverse(_) => {
            // 逆関係は元の関係の列のまま（左 A・右 B）、矢印を右から左へ
            let inverse = matches!(shape, Shape::Inverse(_));
            let base = match shape {
                Shape::Inverse(r) => r,
                _ => rel,
            };
            let (n, m) = (base.left.len(), base.right.len());
            let mut links = Vec::new();
            for i in 0..n {
                for j in 0..m {
                    if base.inside(i, j) {
                        links.push(if inverse { (n + j, i) } else { (i, n + j) });
                    }
                }
            }
            let mut d = match columns(vec![base.left.clone(), base.right.clone()], &links, frame) {
                Ok(d) => d,
                Err(e) => {
                    crate::expand::add_note(&format!("{e}。格子の点で描いています"));
                    return None;
                }
            };
            let (src, dst) = degree_tones(rel.left.len(), rel.right.len(), &|i, j| rel.inside(i, j));
            let (src_l, dst_l): (Vec<String>, Vec<String>) = if inverse { (d.labels[n..].to_vec(), d.labels[..n].to_vec()) } else { (d.labels[..n].to_vec(), d.labels[n..].to_vec()) };
            let text = tones_text(&src, &src_l, &dst, &dst_l, ["矢印の出ない", "2 本以上出る", "矢印の来ない", "2 本以上来る"], "どの点も矢印 1 本（全単射）");
            if inverse {
                d.tones = dst.into_iter().chain(src).collect();
                d.pair_columns = (1, 0);
            } else {
                d.tones = src.into_iter().chain(dst).collect();
            }
            let head = if inverse { format!("右の {m} 個から左の {n} 個へ") } else { format!("左の {n} 個から右の {m} 個へ") };
            (d, format!("矢印図（{head}・矢印 {} 本） · {text}", links.len()))
        }
        Shape::Compose { r, s, names } => {
            // 3 列: A（R の左）・B（R の右と、R に無い S の左）・C（S の右）。色分けは合成 S ∘ R の組で、左と右の列だけ
            let (n, k) = (r.left.len(), s.right.len());
            let mut middle = r.right.clone();
            middle.extend(s.left.iter().filter(|b| !r.right.contains(b)).cloned());
            let mid = middle.len();
            let mut links = Vec::new();
            for i in 0..n {
                for j in 0..r.right.len() {
                    if r.inside(i, j) {
                        links.push((i, n + j));
                    }
                }
            }
            let mut s_arrows = 0;
            for (j, b) in s.left.iter().enumerate() {
                let at = middle.iter().position(|x| x == b).unwrap_or(0);
                for c in 0..k {
                    if s.inside(j, c) {
                        links.push((n + at, n + mid + c));
                        s_arrows += 1;
                    }
                }
            }
            let r_arrows = links.len() - s_arrows;
            let mut d = match columns(vec![r.left.clone(), middle, s.right.clone()], &links, frame) {
                Ok(d) => d,
                Err(e) => {
                    crate::expand::add_note(&format!("{e}。格子の点で描いています"));
                    return None;
                }
            };
            let (src, dst) = degree_tones(n, k, &|i, j| rel.inside(i, j));
            let text = tones_text(&src, &d.labels[..n], &dst, &d.labels[n + mid..], ["右の列へ行けない", "右の列の 2 つ以上へ行ける", "左の列から来ない", "左の列の 2 つ以上から来る"], "左の点はどれも右の 1 点へ・右の点はどれも左の 1 点から（全単射）");
            d.tones = src.into_iter().chain(std::iter::repeat_n(TONE_PLAIN, mid)).chain(dst).collect();
            let pairs = rel.cells.iter().filter(|c| **c == Tri::In).count();
            let [sr, rn, sn] = names;
            (d, format!("矢印図（{sr}: 左の {n} 個 → 真ん中の {mid} 個 → 右の {k} 個・{rn} の矢印 {r_arrows} 本・{sn} の矢印 {s_arrows} 本。{sr} の組 {pairs} 個） · {text}"))
        }
    };
    let mut kind = kind;
    if unsure > 0 {
        kind.push_str(&format!("。境目で決められない組 {unsure} 個は描いていない"));
    }
    crate::expand::set_kind(kind);
    let points = to_lines(&d);
    keep_diagram(d);
    Some(Plot::Points { points, line: true, sequence: None })
}

// ---------------------------------------------------------------------------
// 逆関係・合成・像・逆像の行
// ---------------------------------------------------------------------------

/// 名前を画面に出す形（`A0`・`A_0` → A₀）
fn pretty(name: &str) -> String {
    const SUB: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
    let mut chars = name.chars();
    let Some(first) = chars.next() else { return String::new() };
    let rest: String = chars.filter(|c| *c != '_').collect();
    if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
        std::iter::once(first).chain(rest.chars().map(|c| SUB[c.to_digit(10).unwrap_or(0) as usize])).collect()
    } else {
        name.to_string()
    }
}

/// 集合の式の名前（説明に使う。名前・逆関係・合成だけ）
fn set_name(s: &SetE) -> String {
    match s {
        SetE::Named(n) => pretty(n),
        SetE::Inverse(a) => format!("{}⁻¹", set_name(a)),
        SetE::Compose(a, b) => format!("{} ∘ {}", set_name(a), set_name(b)),
        _ => "…".into(),
    }
}

/// 要素の並びの文字: 「{0, 1}」（16 個まで。超えたら「{0, 1, …}（20 個）」。無ければ ∅）
pub fn list_text(els: &[&Vec<f64>]) -> String {
    if els.is_empty() {
        return "∅".into();
    }
    let words: Vec<String> = els.iter().take(LISTED).map(|e| super::element_text(e)).collect();
    if els.len() > LISTED {
        format!("{{{}, …}}（{} 個）", words.join(", "), els.len())
    } else {
        format!("{{{}}}", words.join(", "))
    }
}

/// 逆関係・合成・像・逆像の行（`R^(-1)`・`S∘R`・`f[A₀]`・`f^(-1)[B₀]`。定義の行 `T = S∘R` の右辺も）で、関係の台が有限集合なら描く
/// （`equation` の集合の行の頭。当てはまらなければ None で、今までの道）。
/// 頼みが無ければ既定の見せ方（格子の点・数直線の点）で描き、矢印図にできることを覚える（画面が ⚙「見せ方」を出す）
pub fn derived_plot(formula: &Formula, params: &Params) -> Option<Plot> {
    let Formula::Set(s) = formula else { return None };
    let request = super::REQUEST.with(Cell::get);
    let view = request.map_or(DOTS, |r| r.view);
    let frame = request.map_or([f64::NAN; 4], |r| r.frame);
    match s {
        SetE::Inverse(a) => {
            let r = Finite::of_set(a, params)?;
            let rel = r.transpose();
            relation_view(rel, Shape::Inverse(r), view, request, frame)
        }
        SetE::Compose(sb, rb) => {
            let r = Finite::of_set(rb, params)?;
            let s2 = Finite::of_set(sb, params)?;
            let rel = compose(&r, &s2).0;
            let names = [set_name(s), set_name(rb), set_name(sb)];
            relation_view(rel, Shape::Compose { r, s: s2, names }, view, request, frame)
        }
        SetE::Image(f, x) => image_view(f, x, false, params, view, frame),
        SetE::Preimage(f, y) => image_view(f, y, true, params, view, frame),
        _ => None,
    }
}

/// 逆関係・合成の行を、見せ方に従って描く（既定は全部の組を調べた格子の点）
fn relation_view(rel: Finite, shape: Shape, view: u32, request: Option<Request>, frame: [f64; 4]) -> Option<Plot> {
    let square = rel.left == rel.right;
    record(square, if matches!(shape, Shape::Compose { .. }) { 2 } else { 1 });
    let n = rel.left.len();
    match view {
        ARROWS => {
            if let Some(p) = relation_arrows(&rel, &shape, frame) {
                return Some(p);
            }
        }
        DIGRAPH | CLOSURE | HASSE if square => {
            let limit = if view == HASSE { MAX_HASSE } else { MAX_NODES };
            if n > limit {
                let what = if view == HASSE { "ハッセ図" } else { "有向グラフ" };
                crate::expand::add_note(&format!("{what}は {limit} 個まで（今は {n} 個）。格子の点で描いています"));
            } else if let Some(p) = square_plot(rel.left.clone(), &rel.cells, request.unwrap_or(Request { view, frame })) {
                return Some(p);
            }
        }
        DIGRAPH | CLOSURE | HASSE => crate::expand::add_note("有向グラフ・ハッセ図は、台が A × A（左右が同じ集合）のときだけ。格子の点で描いています"),
        _ => {}
    }
    Some(dots(&rel))
}

/// 関係の入る組を格子の点で描く（要素が数のとき。平面の点どうしは 4 次元なので描かない）
fn dots(rel: &Finite) -> Plot {
    let total = rel.cells.len();
    let unsure = rel.unsure();
    if rel.left.iter().chain(&rel.right).any(|e| e.len() != 1) {
        crate::expand::set_kind("平面の点どうしの関係（4 次元なので描きません）".into());
        crate::expand::add_note("⚙「見せ方」で矢印図にできます");
        return Plot::Multi(Vec::new());
    }
    let m = rel.right.len();
    let points: Vec<[f64; 3]> = (0..total).filter(|&k| rel.cells[k] == Tri::In).map(|k| [rel.left[k / m][0], rel.right[k % m][0], 0.0]).collect();
    let mut kind = format!("有限集合の点 {} 個（全部の点 {total} 個を調べた）", points.len());
    if unsure > 0 {
        kind.push_str(&format!("。境目で決められない点 {unsure} 個は描いていない"));
    }
    crate::expand::set_kind(kind);
    Plot::Points { points, line: false, sequence: None }
}

/// 像 f[X]（`pre` なら逆像 f⁻¹[X]）の行: f は台が有限集合の関係の名前、X は数え上げられる集合
fn image_view(f: &str, x: &SetE, pre: bool, params: &Params, view: u32, frame: [f64; 4]) -> Option<Plot> {
    let rel = Finite::of_set(&SetE::Named(f.to_string()), params)?;
    let sub = crate::relation::enumerate(x, params)?;
    record(false, 3);
    let (n, m) = (rel.left.len(), rel.right.len());
    // 部分集合の側（像は左、逆像は右）と、結果の側
    let (from, to) = if pre { (&rel.right, &rel.left) } else { (&rel.left, &rel.right) };
    let pair = |a: usize, b: usize| if pre { rel.cell(b, a) } else { rel.cell(a, b) };
    let picked: Vec<bool> = from.iter().map(|e| sub.contains(e)).collect();
    let outside: Vec<&Vec<f64>> = sub.iter().filter(|e| !from.contains(e)).collect();
    let mut result = vec![false; to.len()];
    let mut unsure = 0;
    for (b, r) in result.iter_mut().enumerate() {
        let cells: Vec<Tri> = (0..from.len()).filter(|&a| picked[a]).map(|a| pair(a, b)).collect();
        *r = cells.contains(&Tri::In);
        if !*r && cells.contains(&Tri::Edge) {
            unsure += 1;
        }
    }
    let els: Vec<&Vec<f64>> = to.iter().zip(&result).filter(|(_, r)| **r).map(|(e, _)| e).collect();
    let subject = match x {
        SetE::Named(n) => pretty(n),
        _ => list_text(&sub.iter().collect::<Vec<_>>()),
    };
    let head = if pre { format!("{}⁻¹[{subject}]", pretty(f)) } else { format!("{}[{subject}]", pretty(f)) };
    let mut text = format!("{head} = {}", list_text(&els));
    if unsure > 0 {
        text.push_str(&format!("（ほかに境目で決められない要素 {unsure} 個）"));
    }
    if view == ARROWS {
        // 部分集合と像を、それぞれの列で続けて並べる
        let left_member: Vec<bool> = if pre { result.clone() } else { picked.clone() };
        let right_member: Vec<bool> = if pre { picked.clone() } else { result.clone() };
        let (lo, ro) = (grouped(&left_member), grouped(&right_member));
        let mut lpos = vec![0; n];
        let mut rpos = vec![0; m];
        lo.iter().enumerate().for_each(|(p, &i)| lpos[i] = p);
        ro.iter().enumerate().for_each(|(p, &j)| rpos[j] = p);
        let mut links = Vec::new();
        for i in 0..n {
            for j in 0..m {
                if rel.inside(i, j) {
                    links.push((lpos[i], n + rpos[j]));
                }
            }
        }
        let cols = vec![lo.iter().map(|&i| rel.left[i].clone()).collect(), ro.iter().map(|&j| rel.right[j].clone()).collect()];
        match columns(cols, &links, frame) {
            Ok(mut d) => {
                let lm: Vec<usize> = (0..n).filter(|&p| left_member[lo[p]]).collect();
                let rm: Vec<usize> = (0..m).filter(|&p| right_member[ro[p]]).map(|p| n + p).collect();
                for &i in lm.iter().chain(&rm) {
                    d.tones[i] = TONE_PICKED;
                }
                let width = if frame[1] > frame[0] && (frame[1] - frame[0]).is_finite() { frame[1] - frame[0] } else { 10.0 };
                add_frame(&mut d, &lm, width);
                add_frame(&mut d, &rm, width);
                let mut kind = format!("{text} · 矢印図（左の {n} 個から右の {m} 個へ・矢印 {} 本）", links.len());
                if !outside.is_empty() {
                    let side = if pre { "右" } else { "左" };
                    kind.push_str(&format!("。{side}の列に無い {} は描いていない", names_text(&outside.iter().map(|e| super::element_text(e)).collect::<Vec<_>>())));
                }
                crate::expand::set_kind(kind);
                let points = to_lines(&d);
                keep_diagram(d);
                return Some(Plot::Points { points, line: true, sequence: None });
            }
            Err(e) => crate::expand::add_note(&format!("{e}。数直線の点で描いています")),
        }
    }
    // 既定: 像・逆像の要素を、数直線（平面の点なら平面）の点で
    let flat = els.iter().all(|e| e.len() == 1);
    let points: Vec<[f64; 3]> = els.iter().map(|e| [e[0], e.get(1).copied().unwrap_or(0.0), 0.0]).collect();
    let place = if flat { "数直線" } else { "平面" };
    crate::expand::set_kind(format!("{text}（{place}の点 {} 個）", points.len()));
    if points.is_empty() {
        return Some(Plot::Multi(Vec::new()));
    }
    Some(Plot::Points { points, line: false, sequence: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_keeps_order() {
        assert_eq!(grouped(&[false, true, false, true]), vec![0, 1, 3, 2]);
        assert_eq!(grouped(&[true, false, true]), vec![0, 2, 1]);
        assert_eq!(grouped(&[false, false]), vec![0, 1]);
    }

    #[test]
    fn composition_is_three_valued() {
        let el = |v: &[f64]| v.iter().map(|x| vec![*x]).collect::<Vec<_>>();
        // R: 1 → a（10）、2 → b（20 は境目）。S: 10 → 100、20 → 100
        let r = Finite { left: el(&[1.0, 2.0]), right: el(&[10.0, 20.0]), cells: vec![Tri::In, Tri::Out, Tri::Out, Tri::Edge] };
        let s = Finite { left: el(&[10.0, 20.0]), right: el(&[100.0]), cells: vec![Tri::In, Tri::In] };
        let (t, link) = compose(&r, &s);
        assert_eq!(t.cells, vec![Tri::In, Tri::Edge]);
        assert_eq!(link, vec![Some(0), Some(1)]);
        assert_eq!(r.transpose().transpose(), r);
        assert_eq!(pretty("A0"), "A₀");
        assert_eq!(pretty("A_12"), "A₁₂");
        assert_eq!(pretty("f"), "f");
    }
}
