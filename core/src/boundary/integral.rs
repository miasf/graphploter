//! 集合の境界の上の積分（文書 11 の BD5）: 平面の領域 D の境界 ∂D・立体 V の境界 ∂V の上の点・重み・向き。
//!
//! 1. 集合 V を囲む箱を、格子の上の所属で探す（限りなく続けば誤り。内部の点が無ければ「内部が無い」）
//! 2. 原子 g_k ごとに、角のある式（abs・max・min）をなめらかな枝に分け（[`branches`]）、枝ごとに零点の線・面 {g = 0} の
//!    粗い標本を取る（`implicit::sample`）
//! 3. 標本の点での、ほかの原子の符号の組ごとに「部分」にする。部分 = 等式 g = 0 + 不等式 σ_j g_j ≥ 0（と枝の条件）。
//!    点と重みは `implicit::nodes`（媒介変数を作らない求積）。1 つの変数だけの不等式は、二分法で詰めた端を `known` に渡す
//! 4. 部分の点で型（BD1 の 3 つ組）を調べ、含む縁・含まない縁なら入れる。V が {g < 0} の側なら符号 +1（`implicit` の枠の
//!    向きのまま）、{g > 0} の側なら −1。切れ目・薄い部分・境界でない部分は入れない。部分の中で型が割れたら、点ごとの型で足す
//!
//! 向き（2.8）: 平面の領域は V を左に見る向き（外側は反時計回り、穴は時計回り）、立体は外向きの法線。
//! **等式の書き方・解いた座標の向きには依らない**（点ごとに、どちら側が V かを型で調べて決める）。
//! 同じ線・面を共有する 2 つの原子（x² + y² ≤ 1 と 2x² + 2y² ≤ 2 の和集合）は、番号の小さい原子の部分にだけ入れる
//!
//! 曲面の縁（文書 11 の BD6）: 縁の向きは面の法線から右ねじ。法線は面積分 ∬_S F · dS と同じものを使う（ストークスの定理の両辺がそろう）。
//! - 媒介変数の曲面・1 次式に解ける等式の曲面: 媒介変数の領域 D の境界（上の 1〜4。D を左に見る向き）を写像 r で写す（[`param_edge`]）。
//!   継ぎ目・1 点につぶれる辺は打ち消し合う。平面の領域・立体を媒介変数で書いたもの（極座標の円板）も同じ
//! - 1 次式に解けない等式の曲面 {F = 0, …}: 縁の部分は等式 2 本の曲線 {F = 0, g_k = 0}。相対位相の 3 つ組（面の上でずらす）で
//!   縁かどうかと S の側を調べ、符号を sign((n × ν_out) · t) にする（[`surface_edge_parts`]）

use super::{Cand, EdgeKind, SetScene};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::implicit::{self, Manifold, Node};
use crate::mesh::Domain;
use crate::parser::{BinOp, Expr};

/// 角のある式を分けた枝の数の上限（超えたら分けない）
const MAX_BRANCHES: usize = 64;
/// 零点の線・面の標本の、射影ごとの種の数（曲線は n 個、曲面は n × n 個）
const SAMPLE_2D: usize = 128;
const SAMPLE_3D: usize = 40;
/// 型を調べるずらす幅 δ（箱の対角線に掛ける）
const SHIFT: f64 = 1e-5;
/// 部分の型が「そろっている」とみなす、多数の型の重みの割合（残りは角のすぐ近くの点の読み違い）
const MAJORITY: f64 = 0.99;
/// 集合を囲む箱を探す格子の分割数（2D・3D）
const GRID: [usize; 2] = [128, 32];

/// 境界の部分 1 つ（原子 `atom` の零点の線・面の、ほかの原子の符号の組 1 つ分）
#[derive(Debug, Clone)]
pub struct Piece {
    pub atom: usize,
    /// 積分の点（重みは弧長・面積。枠は `implicit` の向き: {g < 0} を左に見る接線・{g < 0} から外へ向かう法線）
    pub nodes: Vec<Node>,
    /// 点ごとの向きの符号（V が {g < 0} の側なら +1、{g > 0} の側なら −1、境界でない点は 0）
    pub signs: Vec<f64>,
    /// 部分の型（点の重みの多数決。含む縁か含まない縁）
    pub kind: EdgeKind,
    /// 部分の中で型が割れた（点ごとの型で足した。値は近似）
    pub mixed: bool,
}

/// 境界の部分の全部
#[derive(Debug, Clone)]
pub struct BoundaryParts {
    /// 座標の数（2 か 3）
    pub dims: usize,
    pub pieces: Vec<Piece>,
    /// 薄い部分（内部の無い線・面）を見つけて、入れなかった
    pub thin: bool,
    /// 切れ目（V から抜いた線・面）を見つけて、入れなかった
    pub crack: bool,
    /// 集合の内部（面積・体積のある所）が見つからない（空か、内部の無い線・面だけ）。部分は空
    pub no_interior: bool,
    /// 集合を囲む箱
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    /// 式が使ったパラメータ（値が変わったら計算し直す）
    pub used: Vec<String>,
    /// 集合の面積・体積（自己検査の相手。塗る所の式を、領域の求積で。求められなければ None）
    pub measure: Option<f64>,
    /// 曲面の縁（文書 11 の BD6。[`surface_edge_parts`]）: 点は空間の曲線の上で、枠は [単位接線, 0]。
    /// 符号は、面の法線から右ねじの向き（T = n × ν）と接線が同じ向きなら +1
    pub surface_edge: bool,
    /// 曲面のベクトル面積 ∬_S n dS と面積（曲面の縁の自己検査の相手。½∮ r × dr と比べる。求められなければ None）
    pub vector_area: Option<([f64; 3], f64)>,
}

/// 自己検査（文書 11 の BD5・BD6）。合わなければ、いちばん大きい差。
/// - 領域・立体: 同じ点と重みの面積 ∮ x dy・体積 ⅓∯ u · n dS を `measure`（塗る所の式の求積）と比べる（相対 10⁻⁵）
/// - 曲面の縁: ½∮ r × dr を曲面のベクトル面積 ∬_S n dS と比べる（ストークスの定理。面積の 10⁻⁵）
/// - どれも、閉じた境界の上では ∮ dr = 0（∯ dS = 0。重みの和の 10⁻⁶）
pub fn self_check(parts: &BoundaryParts) -> Option<f64> {
    let dims = parts.dims;
    let curve = dims == 2 || parts.surface_edge;
    let (mut own, mut size, mut closure, mut swept) = (0.0, 0.0, [0.0f64; 3], [0.0f64; 3]);
    for piece in &parts.pieces {
        for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
            if s == 0.0 {
                continue;
            }
            let t = nd.frame[0];
            let n = normal_of(dims, &nd.frame);
            let dir = if curve { t } else { n };
            if !parts.surface_edge {
                own += s * nd.w * if dims == 2 { nd.u[0] * t[1] } else { (nd.u[0] * n[0] + nd.u[1] * n[1] + nd.u[2] * n[2]) / 3.0 };
            } else {
                let c = cross(nd.u, t);
                for (a, v) in swept.iter_mut().enumerate() {
                    *v += 0.5 * s * nd.w * c[a];
                }
            }
            size += nd.w;
            for (c, v) in closure.iter_mut().enumerate() {
                *v += s * nd.w * dir[c];
            }
        }
    }
    let mut off: Option<f64> = None;
    if let Some(r) = parts.measure {
        let d = (own - r).abs();
        if d > 1e-5 * r.abs().max(1e-300) {
            off = Some(d);
        }
    }
    if let Some((a, area)) = parts.vector_area {
        let d = (0..3).map(|c| (swept[c] - a[c]).powi(2)).sum::<f64>().sqrt();
        if d > 1e-5 * area.max(1e-300) {
            off = Some(d);
        }
    }
    let gap = closure.iter().map(|v| v * v).sum::<f64>().sqrt();
    if gap > 1e-6 * size.max(1e-300) {
        off = Some(off.map_or(gap, |d| d.max(gap)));
    }
    off
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 点の枠から、{g > 0} の側へ向く単位法線（2D は接線を時計回りに 90° 回したもの、3D は e₁ × e₂）
pub fn normal_of(dims: usize, frame: &[[f64; 3]; 2]) -> [f64; 3] {
    if dims == 2 {
        [frame[0][1], -frame[0][0], 0.0]
    } else {
        cross(frame[0], frame[1])
    }
}

impl BoundaryParts {
    /// 連結成分（点が近くでつながっているもの）ごとの、符号付きの面積 ½∮(x dy − y dx)（2D）・体積 ⅓∯ u · n dS（3D）。
    /// 正なら外側の境界（反時計回り・外向き）、負なら穴・空洞の境界。説明の文（「境界は 2 本の曲線」）に使う。
    /// 曲面の縁（[`BoundaryParts::surface_edge`]）は、成分ごとの長さ（正）。
    /// 升（箱の幅の 1/20）でつなぐので、升より近い 2 本の曲線は 1 本に数える
    pub fn components(&self) -> Vec<f64> {
        self.component_values(&[]).into_iter().map(|(m, _)| m).collect()
    }

    /// [`Self::components`] と同じ連結成分ごとの (符号付きの面積・体積, 値の和)。`values` は、部分の点（向きの符号が 0 でないもの）を
    /// 部分の順・点の順に並べたものごとの値（積分への寄与。文書 11 の BD7 の「部分ごとの値」）。足りなければ 0。並びは面積・体積の大きい順
    pub fn component_values(&self, values: &[f64]) -> Vec<(f64, f64)> {
        use std::collections::HashMap;
        let n = self.dims;
        let span = (0..n).map(|a| self.hi[a] - self.lo[a]).fold(0.0f64, f64::max);
        if !(span > 0.0) {
            return Vec::new();
        }
        let h = span / 20.0;
        let key = |u: [f64; 3]| -> [i64; 3] { std::array::from_fn(|a| if a < n { ((u[a] - self.lo[a]) / h).floor() as i64 } else { 0 }) };
        let mut cells: HashMap<[i64; 3], usize> = HashMap::new();
        for p in &self.pieces {
            for (nd, s) in p.nodes.iter().zip(&p.signs) {
                if *s != 0.0 {
                    let len = cells.len();
                    cells.entry(key(nd.u)).or_insert(len);
                }
            }
        }
        let mut parent: Vec<usize> = (0..cells.len()).collect();
        fn find(p: &mut [usize], mut i: usize) -> usize {
            while p[i] != i {
                p[i] = p[p[i]];
                i = p[i];
            }
            i
        }
        let r = if n == 3 { 1 } else { 0 };
        for (c, &i) in &cells {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -r..=r {
                        if let Some(&j) = cells.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                            let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                            if a != b {
                                parent[a] = b;
                            }
                        }
                    }
                }
            }
        }
        let mut sums: HashMap<usize, (f64, f64)> = HashMap::new();
        let mut k = 0usize;
        for p in &self.pieces {
            for (nd, s) in p.nodes.iter().zip(&p.signs) {
                if *s == 0.0 {
                    continue;
                }
                let value = values.get(k).copied().unwrap_or(0.0);
                k += 1;
                let Some(&i) = cells.get(&key(nd.u)) else { continue };
                let root = find(&mut parent, i);
                sums.entry(root).or_insert((0.0, 0.0)).1 += value;
                if self.surface_edge {
                    // 曲面の縁（空間の曲線）: 成分ごとの長さ（数を数えるだけ）
                    sums.entry(root).or_insert((0.0, 0.0)).0 += nd.w;
                    continue;
                }
                let v = if n == 2 {
                    let t = nd.frame[0];
                    0.5 * (nd.u[0] * t[1] - nd.u[1] * t[0])
                } else {
                    dot(nd.u, normal_of(3, &nd.frame)) / 3.0
                };
                sums.entry(root).or_insert((0.0, 0.0)).0 += s * nd.w * v;
            }
        }
        let mut out: Vec<(f64, f64)> = sums.into_values().collect();
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out
    }
}

/// 角のある式（abs・max・min）を、なめらかな枝に分ける。(枝の式, 枝の条件 c ≥ 0 の並び)。
/// `abs(u)` は u ≥ 0 の枝 u と −u ≥ 0 の枝 −u、`max(a, b)` は a − b ≥ 0 の枝 a と b − a ≥ 0 の枝 b（min は逆）。
/// 枝が [`MAX_BRANCHES`] を超えれば None
pub fn branches(e: &Expr) -> Option<Vec<(Expr, Vec<Expr>)>> {
    fn sub(a: &Expr, b: &Expr) -> Expr {
        Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
    }
    /// 子の枝の組み合わせ（積）
    fn product(parts: Vec<Vec<(Expr, Vec<Expr>)>>) -> Option<Vec<(Vec<Expr>, Vec<Expr>)>> {
        let mut acc: Vec<(Vec<Expr>, Vec<Expr>)> = vec![(Vec::new(), Vec::new())];
        for part in parts {
            let mut next = Vec::with_capacity(acc.len() * part.len());
            for (es, cs) in &acc {
                for (e, c) in &part {
                    let mut es2 = es.clone();
                    es2.push(e.clone());
                    let mut cs2 = cs.clone();
                    cs2.extend(c.iter().cloned());
                    next.push((es2, cs2));
                }
            }
            if next.len() > MAX_BRANCHES {
                return None;
            }
            acc = next;
        }
        Some(acc)
    }
    let kids = |args: &[Expr]| -> Option<Vec<(Vec<Expr>, Vec<Expr>)>> { product(args.iter().map(branches).collect::<Option<Vec<_>>>()?) };
    let out: Vec<(Expr, Vec<Expr>)> = match e {
        Expr::Neg(a) => branches(a)?.into_iter().map(|(x, c)| (Expr::Neg(Box::new(x)), c)).collect(),
        Expr::Bin(op, a, b) => kids(&[(**a).clone(), (**b).clone()])?
            .into_iter()
            .map(|(mut es, c)| {
                let r = es.pop().unwrap_or(Expr::Num(0.0));
                let l = es.pop().unwrap_or(Expr::Num(0.0));
                (Expr::Bin(*op, Box::new(l), Box::new(r)), c)
            })
            .collect(),
        Expr::Call(Func::Abs, args) if args.len() == 1 => {
            let mut v = Vec::new();
            for (u, c) in branches(&args[0])? {
                let mut cp = c.clone();
                cp.push(u.clone());
                v.push((u.clone(), cp));
                let neg = Expr::Neg(Box::new(u));
                let mut cn = c;
                cn.push(neg.clone());
                v.push((neg, cn));
            }
            v
        }
        Expr::Call(f @ (Func::Max | Func::Min), args) if args.len() == 2 => {
            let mut v = Vec::new();
            for (es, c) in kids(args)? {
                let (a, b) = (&es[0], &es[1]);
                // max: a を選ぶのは a ≥ b、min: a を選ぶのは a ≤ b
                let (first, second) = if *f == Func::Max { (sub(a, b), sub(b, a)) } else { (sub(b, a), sub(a, b)) };
                let mut ca = c.clone();
                ca.push(first);
                v.push((a.clone(), ca));
                let mut cb = c;
                cb.push(second);
                v.push((b.clone(), cb));
            }
            v
        }
        Expr::Call(f, args) => kids(args)?.into_iter().map(|(es, c)| (Expr::Call(*f, es), c)).collect(),
        _ => vec![(e.clone(), Vec::new())],
    };
    (out.len() <= MAX_BRANCHES).then_some(out)
}

/// 集合 V を囲む箱。端の書かれていない向きを原点のまわりから 2 倍ずつ広げ、V が箱の端に触れなくなったら、V の点の範囲まで縮める。
/// 格子の点が 1 つも V に入らなければ None（空か、内部の無い線・面だけ）。どこまで広げても端に触れるなら誤り
fn extent(scene: &SetScene) -> Result<Option<([f64; 3], [f64; 3])>, String> {
    let n = scene.dims;
    let g = GRID[n - 2];
    let grid = |lo: [f64; 3], hi: [f64; 3]| -> Option<[(usize, usize); 3]> {
        let total = (g + 1).pow(n as u32);
        let pts: Vec<[f64; 3]> = (0..total)
            .map(|idx| {
                let mut r = idx;
                let mut p = [0.0; 3];
                for (a, x) in p.iter_mut().enumerate().take(n) {
                    *x = lo[a] + (hi[a] - lo[a]) * (r % (g + 1)) as f64 / g as f64;
                    r /= g + 1;
                }
                p
            })
            .collect();
        let inside = scene.member(&pts);
        let mut ext: Option<[(usize, usize); 3]> = None;
        for (idx, _) in inside.iter().enumerate().filter(|(_, b)| **b) {
            let e = ext.get_or_insert([(usize::MAX, 0); 3]);
            let mut r = idx;
            for item in e.iter_mut().take(n) {
                let j = r % (g + 1);
                *item = (item.0.min(j), item.1.max(j));
                r /= g + 1;
            }
        }
        ext
    };
    let mut seen = false;
    for k in -3..=20 {
        let s = 2f64.powi(k);
        let mut lo = [0.0; 3];
        let mut hi = [0.0; 3];
        for a in 0..n {
            lo[a] = -s;
            hi[a] = s;
        }
        let Some(mut ext) = grid(lo, hi) else { continue };
        seen = true;
        if (0..n).any(|a| ext[a].0 == 0 || ext[a].1 == g) {
            continue;
        }
        // V の点の範囲の 3 マス外まで縮める（格子が細い所を外すので余裕を持たせる）。あまり縮まなくなったら終わり
        for _ in 0..60 {
            let mut shrunk = false;
            let (l0, h0) = (lo, hi);
            for a in 0..n {
                let step = (h0[a] - l0[a]) / g as f64;
                lo[a] = l0[a] + step * (ext[a].0 as f64 - 3.0);
                hi[a] = l0[a] + step * (ext[a].1 as f64 + 3.0);
                shrunk |= hi[a] - lo[a] < 0.5 * (h0[a] - l0[a]);
            }
            if !shrunk {
                break;
            }
            match grid(lo, hi) {
                Some(e) => ext = e,
                None => break,
            }
        }
        return Ok(Some((lo, hi)));
    }
    if seen {
        Err("集合が限りなく続いています。境界の上の積分は、不等式で区切った有界な集合で使ってください（例: −1 ≤ x ≤ 1）".into())
    } else {
        Ok(None)
    }
}

/// 1 つの変数 a だけの式 h（ほかの変数は使わない）で、{h ≥ 0} が区間 [lo, hi] の中の 1 つの区間なら、その端（二分法で
/// 隣の浮動小数点数まで詰める）。どこでも成り立たなければ Some(None)、2 つ以上の区間なら None
#[allow(clippy::option_option)]
fn single_interval(h: &Program, a: usize, dims: usize, lo: f64, hi: f64) -> Option<Option<(f64, f64)>> {
    const N: usize = 1024;
    let eval = |ts: &[f64]| -> Vec<bool> {
        let cols: Vec<Vec<f64>> = (0..h.vars().len()).map(|c| if c == a { ts.to_vec() } else { vec![0.0; ts.len()] }).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; ts.len()];
        if !ts.is_empty() {
            h.eval_batch_real(&inputs, &mut out);
        }
        out.iter().map(|v| *v >= 0.0).collect()
    };
    if a >= dims || h.vars().len() <= a {
        return None;
    }
    let ts: Vec<f64> = (0..=N).map(|j| lo + (hi - lo) * j as f64 / N as f64).collect();
    let ok = eval(&ts);
    let runs: Vec<(usize, usize)> = {
        let mut v = Vec::new();
        let mut start = None;
        for (j, &b) in ok.iter().enumerate() {
            match (b, start) {
                (true, None) => start = Some(j),
                (false, Some(s)) => {
                    v.push((s, j - 1));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            v.push((s, N));
        }
        v
    };
    match runs.len() {
        0 => return Some(None),
        1 => {}
        _ => return None,
    }
    let (s, e) = runs[0];
    // 成り立つ側 inside と、成り立たない側 outside の間を詰める
    let edge = |mut inside: f64, mut outside: f64| -> f64 {
        for _ in 0..80 {
            let m = 0.5 * (inside + outside);
            if m == inside || m == outside {
                break;
            }
            if eval(&[m])[0] {
                inside = m;
            } else {
                outside = m;
            }
        }
        inside
    };
    let l = if s == 0 { lo } else { edge(ts[s], ts[s - 1]) };
    let r = if e == N { hi } else { edge(ts[e], ts[e + 1]) };
    Some(Some((l, r)))
}

/// 部分の不等式（式と、コンパイルしたもの）
struct Ineq {
    expr: Expr,
    prog: Program,
}

/// 箱と、1 つの変数だけの不等式から、変数ごとの端。どこでも成り立たない不等式があれば None（部分は空）
fn known_of(ineqs: &[Ineq], vars: &[String], lo: [f64; 3], hi: [f64; 3]) -> Option<Vec<(Option<f64>, Option<f64>)>> {
    let dims = vars.len();
    let mut known: Vec<(f64, f64)> = (0..dims).map(|a| (lo[a], hi[a])).collect();
    for q in ineqs {
        let used: Vec<usize> = (0..dims).filter(|&a| q.expr.uses_var(&vars[a])).collect();
        let [a] = used[..] else { continue };
        match single_interval(&q.prog, a, dims, known[a].0, known[a].1) {
            Some(Some((l, r))) => known[a] = (l, r),
            Some(None) => return None,
            None => {}
        }
    }
    Some(known.into_iter().map(|(l, h)| (Some(l), Some(h))).collect())
}

/// 単位法線 ν から、`implicit` と同じ向きの枠（2D: {g < 0} を左に見る接線、3D: e₁ × e₂ = ν）
fn frame_of(dims: usize, nu: [f64; 3]) -> Option<[[f64; 3]; 2]> {
    if dims == 2 {
        return Some([[-nu[1], nu[0], 0.0], [0.0; 3]]);
    }
    let k = (0..3).min_by(|&i, &j| nu[i].abs().total_cmp(&nu[j].abs())).unwrap_or(0);
    let mut axis = [0.0; 3];
    axis[k] = 1.0;
    let e1 = cross(nu, axis);
    let len = dot(e1, e1).sqrt();
    if !(len > 1e-300) {
        return None;
    }
    let e1 = [e1[0] / len, e1[1] / len, e1[2] / len];
    Some([e1, cross(nu, e1)])
}

/// 枝の式 g が、ある変数 v の 1 次式 b v + c（b は 0 でない数、c は v を含まない式）なら (v の番号, b, c)。
/// 線分・平面の部分は、v を解いて残りの変数の領域の求積（`region::quadrature`）にする（端の √ の形もなめらかに扱えて、
/// 等式のまま求めるより正確。円柱のふた・立方体の面・ひし形の辺）
fn affine_in(g: &Expr, vars: &[String], params: &Params) -> Option<(usize, f64, Expr)> {
    // どの変数についても 1 次（勾配が定数）であること。y − √x（y について 1 次）は、解くと弧長の重みが x = 0 で発散して
    // 求積の精度が落ちるので、等式のままの求積にする
    for v in vars {
        let d = crate::diff::diff(g, v).ok()?;
        if vars.iter().any(|w| d.uses_var(w)) {
            return None;
        }
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut best: Option<(usize, f64, Expr)> = None;
    for (a, v) in vars.iter().enumerate() {
        if !g.uses_var(v) {
            continue;
        }
        let Some((_, _, c, Some(av), Some(bv))) = crate::solve::quadratic(g, v, &names, params) else { continue };
        if av.abs() > 1e-12 * bv.abs() || !(bv.abs() > 0.0) || !bv.is_finite() || c.uses_var(v) {
            continue;
        }
        if best.as_ref().is_none_or(|b| bv.abs() > b.1.abs()) {
            best = Some((a, bv, c));
        }
    }
    best
}

/// 1 次式の枝 g = b v + c = 0 の上の点と重み（v = −c / b を残りの変数の領域 {ineqs ≥ 0} の上で求積）。
/// 重みは弧長・面積（残りの変数の求積の重み × |∇g| / |b|）。求積できなければ None
#[allow(clippy::too_many_arguments)]
fn flat_nodes(
    affine: &(usize, f64, Expr),
    grads: &[Program],
    ineqs: &[Ineq],
    vars: &[String],
    params: &Params,
    lo: [f64; 3],
    hi: [f64; 3],
    used: &mut Vec<String>,
) -> Option<Vec<Node>> {
    let (a, b, c) = affine;
    let dims = vars.len();
    let others: Vec<usize> = (0..dims).filter(|i| i != a).collect();
    let names: Vec<&str> = others.iter().map(|&i| vars[i].as_str()).collect();
    let v = Expr::Neg(Box::new(Expr::Bin(BinOp::Div, Box::new(c.clone()), Box::new(Expr::Num(*b)))));
    let put = |e: &Expr| e.substitute(&|name: &str| (name == vars[*a]).then(|| v.clone()));
    let mut progs = Vec::with_capacity(ineqs.len());
    for q in ineqs {
        let p = Program::compile_with(&put(&q.expr), &names, params).ok()?;
        used.extend(p.used_params().iter().cloned());
        progs.push(p);
    }
    let vp = Program::compile_with(&v, &names, params).ok()?;
    let known: Vec<(Option<f64>, Option<f64>)> = others.iter().map(|&i| (Some(lo[i]), Some(hi[i]))).collect();
    let pts = crate::region::quadrature(progs, others.len(), &known).ok()?;
    if pts.is_empty() {
        return Some(Vec::new());
    }
    // 点を元の変数に戻す
    let cols: Vec<Vec<f64>> = (0..others.len()).map(|k| pts.iter().map(|(p, _)| p[k]).collect()).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut vs = vec![0.0; pts.len()];
    vp.eval_batch_real(&inputs[..vp.vars().len().min(inputs.len())], &mut vs);
    let us: Vec<[f64; 3]> = pts
        .iter()
        .zip(&vs)
        .map(|((p, _), &x)| {
            let mut u = [0.0; 3];
            for (k, &i) in others.iter().enumerate() {
                u[i] = p[k];
            }
            u[*a] = x;
            u
        })
        .collect();
    let ucols: Vec<Vec<f64>> = (0..dims).map(|i| us.iter().map(|u| u[i]).collect()).collect();
    let uin: Vec<&[f64]> = ucols.iter().map(Vec::as_slice).collect();
    let gradv: Vec<Vec<f64>> = grads
        .iter()
        .map(|g| {
            let mut out = vec![0.0; us.len()];
            g.eval_batch_real(&uin[..g.vars().len().min(uin.len())], &mut out);
            out
        })
        .collect();
    let mut out = Vec::with_capacity(us.len());
    for (i, (u, (_, w))) in us.iter().zip(&pts).enumerate() {
        let gv = [gradv[0][i], gradv[1][i], if dims == 3 { gradv[2][i] } else { 0.0 }];
        let len = dot(gv, gv).sqrt();
        if !(len.is_finite() && len > 0.0 && u.iter().all(|x| x.is_finite())) {
            continue;
        }
        let nu = [gv[0] / len, gv[1] / len, gv[2] / len];
        let Some(frame) = frame_of(dims, nu) else { continue };
        out.push(Node { u: *u, w: w * len / b.abs(), frame });
    }
    Some(out)
}

/// 箱の格子に、まわり（座標の向きに 1 マス）も全部 V に入る点があるか（集合に内部があるか）
fn has_interior(scene: &SetScene, lo: [f64; 3], hi: [f64; 3]) -> bool {
    let n = scene.dims;
    let g = GRID[n - 2];
    let total = (g + 1).pow(n as u32);
    let idx = |c: [usize; 3]| (0..n).rev().fold(0, |acc, a| acc * (g + 1) + c[a]);
    let pts: Vec<[f64; 3]> = (0..total)
        .map(|i| {
            let mut r = i;
            let mut p = [0.0; 3];
            for (a, x) in p.iter_mut().enumerate().take(n) {
                *x = lo[a] + (hi[a] - lo[a]) * (r % (g + 1)) as f64 / g as f64;
                r /= g + 1;
            }
            p
        })
        .collect();
    let inside = scene.member(&pts);
    (0..total).any(|i| {
        if !inside[i] {
            return false;
        }
        let mut c = [0usize; 3];
        let mut r = i;
        for x in c.iter_mut().take(n) {
            *x = r % (g + 1);
            r /= g + 1;
        }
        (0..n).all(|a| {
            if c[a] == 0 || c[a] == g {
                return false;
            }
            let (mut m, mut p) = (c, c);
            m[a] -= 1;
            p[a] += 1;
            inside[idx(m)] && inside[idx(p)]
        })
    })
}

/// 集合 V の面積・体積（自己検査の相手。塗る所の式 max_k min_j (−s_j g_j) ≥ 0 を、箱の中で `region::quadrature` で求積する）。
/// 等式のかたまりは面積・体積 0 なので落とし、≠ は面積・体積を変えないので落とす。求積できなければ None
fn reference_measure(scene: &SetScene, exprs: &[Expr], vars: &[String], params: &Params, lo: [f64; 3], hi: [f64; 3]) -> Option<f64> {
    let g = fill_inequality(scene, exprs, &[])?;
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let prog = Program::compile_with(&g, &names, params).ok()?;
    let n = vars.len();
    let known: Vec<(Option<f64>, Option<f64>)> = (0..n).map(|a| (Some(lo[a]), Some(hi[a]))).collect();
    let pts = crate::region::quadrature(vec![prog], n, &known).ok()?;
    Some(pts.iter().map(|(_, w)| w).sum())
}

/// 集合 `scene`（座標は `vars`。2 つか 3 つ）の境界の部分。式は座標 `vars` とパラメータ `params` でコンパイルする。
/// `scene` の原子には式があること（[`SetScene::from_topo`] で作ったもの）。表示範囲には依らない（2.5）
pub fn boundary_parts(scene: &mut SetScene, vars: &[String], params: &Params) -> Result<BoundaryParts, String> {
    let dims = scene.dims;
    if !(2..=3).contains(&dims) || vars.len() != dims {
        return Err("境界の上の積分は、平面の集合 {(x, y) | …} か空間の集合 {(x, y, z) | …} で使ってください".into());
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut used: Vec<String> = Vec::new();
    let mut compile = |e: &Expr| -> Result<Program, String> {
        let p = Program::compile_with(e, &names, params).map_err(|e| crate::eval::param_error(e, || format!("境界の上の積分の集合は、変数 {} とパラメータだけの式で書いてください", vars.join(", "))))?;
        used.extend(p.used_params().iter().cloned());
        Ok(p)
    };
    let empty = |lo, hi, no_interior| BoundaryParts {
        dims,
        pieces: Vec::new(),
        thin: false,
        crack: false,
        no_interior,
        lo,
        hi,
        used: Vec::new(),
        measure: None,
        surface_edge: false,
        vector_area: None,
    };
    let Some((lo, hi)) = extent(scene)? else {
        return Ok(empty([0.0; 3], [0.0; 3], true));
    };
    scene.set_view(&Domain { lo, hi });
    let diag = (0..dims).map(|a| (hi[a] - lo[a]).powi(2)).sum::<f64>().sqrt();
    let delta = SHIFT * diag;
    let mut out = empty(lo, hi, false);
    let n_atoms = scene.atoms.len();
    let mut exprs: Vec<Expr> = Vec::with_capacity(n_atoms);
    for a in &scene.atoms {
        exprs.push(a.expr.clone().ok_or("内部エラー: 境界の上の積分の原子に式がありません")?);
    }
    // 原子の不等式 g ≥ 0・−g ≥ 0（使うときに作る）
    let mut signed: Vec<[Option<Program>; 2]> = vec![[None, None]; n_atoms];
    let mut flat_used: Vec<String> = Vec::new();
    for k in 0..n_atoms {
        let brs = branches(&exprs[k]).unwrap_or_else(|| vec![(exprs[k].clone(), Vec::new())]);
        for (g, conds) in brs {
            let gp = compile(&g)?;
            let grads = vars.iter().map(|v| compile(&crate::diff::diff(&g, v)?)).collect::<Result<Vec<_>, String>>()?;
            let cond_ineqs: Vec<Ineq> = conds.into_iter().map(|c| Ok(Ineq { prog: compile(&c)?, expr: c })).collect::<Result<_, String>>()?;
            let Some(known) = known_of(&cond_ineqs, vars, lo, hi) else { continue };
            let base = Manifold { p: dims, eqs: vec![gp.clone()], grads: vec![grads.clone()], ineqs: cond_ineqs.iter().map(|q| q.prog.clone()).collect(), known };
            let sample = implicit::sample(&base, if dims == 2 { SAMPLE_2D } else { SAMPLE_3D });
            if sample.is_empty() {
                continue;
            }
            let affine = affine_in(&g, vars, params);
            let pts: Vec<[f64; 3]> = sample.iter().map(|s| s.u).collect();
            let vals = scene.values(&pts);
            let eps = scene.eps.clone();
            // 標本の点の型
            let normals: Vec<[f64; 3]> = sample.iter().map(|s| normal_of(dims, &s.frame)).collect();
            let types = scene.triples(Cand::Zero(k), &pts, &normals, delta);
            let edge = |i: usize| matches!(types[i].kind(), EdgeKind::Closed | EdgeKind::Open);
            // ほかの原子の扱い: 標本の半分以上で 0 なら同じ線・面を共有する原子（符号の組に入れない）。
            // 縁の点で定義されない原子は符号の組に入れない（部分の型が割れれば、点ごとの型で足す）。
            // 定義されない点がどれも縁でなければ（y ≤ √x の、x < 0 の y = 0）、組に入れて、定義される所だけを部分にする
            let near = |j: usize, i: usize| vals[j][i].abs() <= eps[j];
            let shared: Vec<bool> = (0..n_atoms).map(|j| j != k && (0..pts.len()).filter(|&i| near(j, i)).count() * 2 >= pts.len()).collect();
            let loose: Vec<bool> = (0..n_atoms).map(|j| j != k && !shared[j] && (0..pts.len()).any(|i| !vals[j][i].is_finite() && edge(i))).collect();
            let normal_atoms: Vec<usize> = (0..n_atoms).filter(|&j| j != k && !shared[j] && !loose[j]).collect();
            // 符号の組ごとの標本の点（番号の小さい原子と同じ線の上の点・ほかの原子の零点の上の点・定義されない点は除く）
            let mut groups: Vec<(Vec<bool>, Vec<usize>)> = Vec::new();
            for i in 0..pts.len() {
                if (0..k).any(|j| near(j, i)) || normal_atoms.iter().any(|&j| near(j, i) || !vals[j][i].is_finite()) {
                    continue;
                }
                let key: Vec<bool> = normal_atoms.iter().map(|&j| vals[j][i] > 0.0).collect();
                match groups.iter_mut().find(|g| g.0 == key) {
                    Some(g) => g.1.push(i),
                    None => groups.push((key, vec![i])),
                }
            }
            for (key, members) in groups {
                let count = |want: &[EdgeKind]| members.iter().filter(|&&i| want.contains(&types[i].kind())).count();
                let edges = count(&[EdgeKind::Closed, EdgeKind::Open]);
                if edges * 10 < members.len() {
                    // 境界でない（内部・外部・薄い部分・切れ目）
                    if count(&[EdgeKind::Thin]) * 2 > members.len() {
                        out.thin = true;
                    }
                    if count(&[EdgeKind::Crack]) * 2 > members.len() {
                        out.crack = true;
                    }
                    continue;
                }
                // 部分 = 等式 g = 0 + 枝の条件 + σ_j g_j ≥ 0
                let mut all: Vec<Ineq> = cond_ineqs.iter().map(|q| Ineq { expr: q.expr.clone(), prog: q.prog.clone() }).collect();
                for (&j, &positive) in normal_atoms.iter().zip(&key) {
                    let expr = if positive { exprs[j].clone() } else { Expr::Neg(Box::new(exprs[j].clone())) };
                    let slot = &mut signed[j][usize::from(!positive)];
                    if slot.is_none() {
                        *slot = Some(compile(&expr)?);
                    }
                    all.push(Ineq { prog: slot.clone().ok_or("内部エラー")?, expr });
                }
                let Some(known) = known_of(&all, vars, lo, hi) else { continue };
                // 1 次式（線分・平面）は残りの変数の領域の求積、ほかは等式のままの求積
                let flat = affine.as_ref().and_then(|af| flat_nodes(af, &grads, &all, vars, params, lo, hi, &mut flat_used));
                let mut nodes = match flat {
                    Some(n) => n,
                    None => {
                        let m = Manifold { p: dims, eqs: vec![gp.clone()], grads: vec![grads.clone()], ineqs: all.iter().map(|q| q.prog.clone()).collect(), known };
                        match implicit::nodes(&m) {
                            Ok(n) => n,
                            Err(_) => continue,
                        }
                    }
                };
                // 番号の小さい原子と同じ線・面の上の点は、その原子の部分で足す
                if k > 0 && !nodes.is_empty() {
                    let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                    let v = scene.values(&at);
                    let mut keep = (0..nodes.len()).map(|i| !(0..k).any(|j| v[j][i].abs() <= eps[j]));
                    nodes.retain(|_| keep.next().unwrap_or(true));
                }
                if nodes.is_empty() {
                    continue;
                }
                let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                let ns: Vec<[f64; 3]> = nodes.iter().map(|n| normal_of(dims, &n.frame)).collect();
                let ts = scene.triples(Cand::Zero(k), &at, &ns, delta);
                let signs: Vec<f64> = ts
                    .iter()
                    .map(|t| match t.kind() {
                        EdgeKind::Closed | EdgeKind::Open if t.minus && !t.plus => 1.0,
                        EdgeKind::Closed | EdgeKind::Open => -1.0,
                        _ => 0.0,
                    })
                    .collect();
                // 重みの多数決
                let total: f64 = nodes.iter().map(|n| n.w).sum();
                let weight = |s: f64| nodes.iter().zip(&signs).filter(|(_, &x)| x == s).map(|(n, _)| n.w).sum::<f64>();
                let (best, wbest) = [1.0, -1.0, 0.0].into_iter().map(|s| (s, weight(s))).fold((0.0, -1.0), |a, b| if b.1 > a.1 { b } else { a });
                let closed = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Closed).map(|(n, _)| n.w).sum::<f64>();
                let open = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Open).map(|(n, _)| n.w).sum::<f64>();
                let kind = if closed >= open { EdgeKind::Closed } else { EdgeKind::Open };
                if wbest >= MAJORITY * total {
                    if best == 0.0 {
                        continue;
                    }
                    let n = nodes.len();
                    out.pieces.push(Piece { atom: k, nodes, signs: vec![best; n], kind, mixed: false });
                } else {
                    out.pieces.push(Piece { atom: k, nodes, signs, kind, mixed: true });
                }
            }
        }
    }
    // 部分が無く、内部も無い（内部の無い線・面だけの集合。(x² + y² − 1)² ≤ 0 の円）
    if out.pieces.is_empty() && !has_interior(scene, lo, hi) {
        out.no_interior = true;
    }
    if !out.pieces.is_empty() {
        out.measure = reference_measure(scene, &exprs, vars, params, lo, hi);
    }
    used.extend(flat_used);
    used.sort();
    used.dedup();
    out.used = used;
    Ok(out)
}

// ---------------------------------------------------------------- 曲面の縁（文書 11 の BD6）

/// 曲面を囲む箱を探す、面の上の標本の種の数（射影ごとに n × n）
const SURFACE_SAMPLE: usize = 24;
/// 写した境界の「本当の縁」を決める升の数（写した点の範囲の幅あたり）
const EDGE_CELLS: f64 = 64.0;

/// 式を点ごとに計算する（変数は点の座標の順）
fn eval_at(prog: &Program, pts: &[[f64; 3]]) -> Vec<f64> {
    let n = prog.vars().len().min(3);
    let cols: Vec<Vec<f64>> = (0..n).map(|c| pts.iter().map(|p| p[c]).collect()).collect();
    let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![0.0; pts.len()];
    if !pts.is_empty() {
        prog.eval_batch_real(&inputs, &mut out);
    }
    out
}

/// 勾配の式（座標ごと）を点ごとに計算する
fn grad_at(grads: &[Program], pts: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let cols: Vec<Vec<f64>> = grads.iter().map(|g| eval_at(g, pts)).collect();
    (0..pts.len()).map(|i| std::array::from_fn(|c| cols.get(c).map_or(0.0, |v| v[i]))).collect()
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = dot(a, a).sqrt();
    (n.is_finite() && n > 1e-300).then(|| [a[0] / n, a[1] / n, a[2] / n])
}

/// 塗る所の式 max_k min_j (−s_j g_j) ≥ 0 の左辺（かたまりの ≠ は面積・体積を変えないので落とす）。
/// `surface` の原子の等式（相対位相の面）は条件から外し、ほかの等式のあるかたまりは落とす（面積・体積 0）
fn fill_inequality(scene: &SetScene, exprs: &[Expr], surface: &[usize]) -> Option<Expr> {
    use super::Rel;
    let clauses = scene.fill_clauses().ok()?;
    let mut alts: Vec<Expr> = Vec::new();
    for c in &clauses {
        if c.iter().any(|l| l.rel == Rel::Eq && !surface.contains(&l.atom)) {
            continue;
        }
        let gs: Vec<Expr> = c
            .iter()
            .filter(|l| matches!(l.rel, Rel::Lt | Rel::Le))
            .map(|l| {
                // s g ⋚ 0 を −s g ≥ 0 に。値の無い所（√x の x < 0 など）は外（min・max でまとめる前に。文書 22 の D11）
                let g = exprs[l.atom].clone();
                crate::diff::nan_outside(if l.flip { g } else { Expr::Neg(Box::new(g)) }, false)
            })
            .collect();
        alts.push(gs.into_iter().reduce(|a, b| Expr::Call(Func::Min, vec![a, b])).unwrap_or(Expr::Num(1.0)));
    }
    alts.into_iter().reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))
}

/// 曲面 S（面 {F = 0} の上の、所属 [`SetScene::member_on`] の点）を囲む箱。原点のまわりの箱 [−2ᵏ, 2ᵏ]³ の、面の上の粗い標本で
/// S の点を探し、箱の端に触れなくなったら、S の点の範囲の 2 マス外まで縮める（縮めた箱で標本を取り直して、もう 1 回詰める）。
/// S の点が見つからなければ None。どこまで広げても端に触れるなら誤り
fn surface_extent(scene: &SetScene, fp: &Program, fg: &[Program]) -> Result<Option<([f64; 3], [f64; 3])>, String> {
    let n = SURFACE_SAMPLE;
    let points = |lo: [f64; 3], hi: [f64; 3]| -> Vec<[f64; 3]> {
        let m = Manifold { p: 3, eqs: vec![fp.clone()], grads: vec![fg.to_vec()], ineqs: Vec::new(), known: (0..3).map(|a| (Some(lo[a]), Some(hi[a]))).collect() };
        let pts: Vec<[f64; 3]> = implicit::sample(&m, n).into_iter().map(|s| s.u).collect();
        let inside = scene.member_on(&pts);
        pts.into_iter().zip(inside).filter(|(_, b)| *b).map(|(p, _)| p).collect()
    };
    let range = |pts: &[[f64; 3]]| -> ([f64; 3], [f64; 3]) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in pts {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        (lo, hi)
    };
    // S の点の範囲 [a, b] の 2 マス外（箱 [lo, hi] の中に収める）
    let pad = |a: [f64; 3], b: [f64; 3], lo: [f64; 3], hi: [f64; 3]| -> ([f64; 3], [f64; 3]) {
        let mut l = [0.0; 3];
        let mut h = [0.0; 3];
        for c in 0..3 {
            let cell = (hi[c] - lo[c]) / n as f64;
            l[c] = (a[c] - 2.0 * cell).max(lo[c]);
            h[c] = (b[c] + 2.0 * cell).min(hi[c]);
        }
        (l, h)
    };
    let mut seen = false;
    for k in -3..=20 {
        let s = 2f64.powi(k);
        let (lo, hi) = ([-s; 3], [s; 3]);
        let pts = points(lo, hi);
        if pts.is_empty() {
            continue;
        }
        seen = true;
        let cell = 2.0 * s / n as f64;
        let (a, b) = range(&pts);
        if (0..3).any(|c| a[c] - lo[c] < cell || hi[c] - b[c] < cell) {
            continue;
        }
        let (lo2, hi2) = pad(a, b, lo, hi);
        let pts2 = points(lo2, hi2);
        if pts2.is_empty() {
            return Ok(Some((lo2, hi2)));
        }
        let (a2, b2) = range(&pts2);
        return Ok(Some(pad(a2, b2, lo2, hi2)));
    }
    if seen {
        Err("曲面が限りなく続いています。曲面の縁の上の積分は、不等式で区切った曲面で使ってください（例: −1 ≤ z ≤ 1）".into())
    } else {
        Ok(None)
    }
}

/// 曲面 S = {F = 0, 条件}（`scene` の相対位相の面が F の原子 1 つ。文書 11 の 2.6）の縁 ∂S の部分（BD6）。
/// `f` は面の等式（書いたとおりの向き: 左辺 − 右辺）、`normal` は点と ∇F から面の単位法線（面積分 ∬_S F · dS と同じ向き）を返す。
///
/// 縁の部分 = 等式 F = 0, g_k = 0（`implicit` の空間の曲線）+ ほかの原子の符号の組（BD5 の 3 と同じ分け方を、面の上で）。
/// 型は面に沿ってずらして調べ（相対位相の 3 つ組。ずらす向き ν_g は ∇g_k を接平面へ落としたもの）、点ごとに
/// T = n × ν（ν は面に接して S の外へ向く単位ベクトル）と `implicit` の接線（∇F × ∇g の向き）の符号を `signs` に入れる。
/// **等式の書き方・順番から来る向きは使わない**（1.2）。`area` なら、自己検査の相手のベクトル面積 ∬_S n dS も求める
pub fn surface_edge_parts(
    scene: &mut SetScene,
    f: &Expr,
    vars: &[String],
    params: &Params,
    normal: &dyn Fn([f64; 3], [f64; 3]) -> [f64; 3],
    area: bool,
) -> Result<BoundaryParts, String> {
    if scene.dims != 3 || vars.len() != 3 || scene.relative.len() != 1 {
        return Err("内部エラー: 曲面の縁の上の積分の集合".into());
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let mut used: Vec<String> = Vec::new();
    let mut compile = |e: &Expr| -> Result<Program, String> {
        let p = Program::compile_with(e, &names, params).map_err(|e| crate::eval::param_error(e, || format!("曲面の縁の上の積分の集合は、変数 {} とパラメータだけの式で書いてください", vars.join(", "))))?;
        used.extend(p.used_params().iter().cloned());
        Ok(p)
    };
    let fp = compile(f)?;
    let fg = vars.iter().map(|v| compile(&crate::diff::diff(f, v)?)).collect::<Result<Vec<_>, String>>()?;
    let surface = scene.relative.clone();
    let mut out = BoundaryParts {
        dims: 3,
        pieces: Vec::new(),
        thin: false,
        crack: false,
        no_interior: false,
        lo: [0.0; 3],
        hi: [0.0; 3],
        used: Vec::new(),
        measure: None,
        surface_edge: true,
        vector_area: None,
    };
    let Some((lo, hi)) = surface_extent(scene, &fp, &fg)? else {
        out.no_interior = true;
        return Ok(out);
    };
    out.lo = lo;
    out.hi = hi;
    scene.set_view(&Domain { lo, hi });
    let diag = (0..3).map(|a| (hi[a] - lo[a]).powi(2)).sum::<f64>().sqrt();
    let delta = SHIFT * diag;
    let n_atoms = scene.atoms.len();
    let mut exprs: Vec<Expr> = Vec::with_capacity(n_atoms);
    for a in &scene.atoms {
        exprs.push(a.expr.clone().ok_or("内部エラー: 曲面の縁の上の積分の原子に式がありません")?);
    }
    // 点ごとの、面に接して {g > 0} へ向く単位ベクトル ν_g = t × n̂_F（t は ∇F × ∇g の向きの接線）
    let inward = |pts: &[[f64; 3]], tangents: &[[f64; 3]]| -> Vec<[f64; 3]> {
        grad_at(&fg, pts).into_iter().zip(tangents).map(|(g, t)| unit(g).and_then(|n| unit(cross(*t, n))).unwrap_or([0.0; 3])).collect()
    };
    let mut signed: Vec<[Option<Program>; 2]> = vec![[None, None]; n_atoms];
    let mut candidates = false;
    for k in 0..n_atoms {
        if surface.contains(&k) {
            continue;
        }
        candidates = true;
        let brs = branches(&exprs[k]).unwrap_or_else(|| vec![(exprs[k].clone(), Vec::new())]);
        for (g, conds) in brs {
            let gp = compile(&g)?;
            let grads = vars.iter().map(|v| compile(&crate::diff::diff(&g, v)?)).collect::<Result<Vec<_>, String>>()?;
            let cond_ineqs: Vec<Ineq> = conds.into_iter().map(|c| Ok(Ineq { prog: compile(&c)?, expr: c })).collect::<Result<_, String>>()?;
            let Some(known) = known_of(&cond_ineqs, vars, lo, hi) else { continue };
            let curve = |ineqs: Vec<Program>, known: Vec<(Option<f64>, Option<f64>)>| Manifold { p: 3, eqs: vec![fp.clone(), gp.clone()], grads: vec![fg.clone(), grads.clone()], ineqs, known };
            let sample = implicit::sample(&curve(cond_ineqs.iter().map(|q| q.prog.clone()).collect(), known), SAMPLE_2D);
            if sample.is_empty() {
                continue;
            }
            let pts: Vec<[f64; 3]> = sample.iter().map(|s| s.u).collect();
            let vals = scene.values(&pts);
            let eps = scene.eps.clone();
            let dirs = inward(&pts, &sample.iter().map(|s| s.frame[0]).collect::<Vec<_>>());
            let types = scene.triples(Cand::Zero(k), &pts, &dirs, delta);
            let edge = |i: usize| matches!(types[i].kind(), EdgeKind::Closed | EdgeKind::Open);
            // ほかの原子の扱いは BD5 と同じ（面の等式の原子は、面の上でいつも 0 なので組に入れない）
            let other = |j: usize| j != k && !surface.contains(&j);
            let near = |j: usize, i: usize| vals[j][i].abs() <= eps[j];
            let shared: Vec<bool> = (0..n_atoms).map(|j| other(j) && (0..pts.len()).filter(|&i| near(j, i)).count() * 2 >= pts.len()).collect();
            let loose: Vec<bool> = (0..n_atoms).map(|j| other(j) && !shared[j] && (0..pts.len()).any(|i| !vals[j][i].is_finite() && edge(i))).collect();
            let normal_atoms: Vec<usize> = (0..n_atoms).filter(|&j| other(j) && !shared[j] && !loose[j]).collect();
            let mut groups: Vec<(Vec<bool>, Vec<usize>)> = Vec::new();
            for i in 0..pts.len() {
                if (0..k).any(|j| other(j) && near(j, i)) || normal_atoms.iter().any(|&j| near(j, i) || !vals[j][i].is_finite()) {
                    continue;
                }
                let key: Vec<bool> = normal_atoms.iter().map(|&j| vals[j][i] > 0.0).collect();
                match groups.iter_mut().find(|g| g.0 == key) {
                    Some(g) => g.1.push(i),
                    None => groups.push((key, vec![i])),
                }
            }
            for (key, members) in groups {
                let count = |want: &[EdgeKind]| members.iter().filter(|&&i| want.contains(&types[i].kind())).count();
                let edges = count(&[EdgeKind::Closed, EdgeKind::Open]);
                if edges * 10 < members.len() {
                    if count(&[EdgeKind::Thin]) * 2 > members.len() {
                        out.thin = true;
                    }
                    if count(&[EdgeKind::Crack]) * 2 > members.len() {
                        out.crack = true;
                    }
                    continue;
                }
                let mut all: Vec<Ineq> = cond_ineqs.iter().map(|q| Ineq { expr: q.expr.clone(), prog: q.prog.clone() }).collect();
                for (&j, &positive) in normal_atoms.iter().zip(&key) {
                    let expr = if positive { exprs[j].clone() } else { Expr::Neg(Box::new(exprs[j].clone())) };
                    let slot = &mut signed[j][usize::from(!positive)];
                    if slot.is_none() {
                        *slot = Some(compile(&expr)?);
                    }
                    all.push(Ineq { prog: slot.clone().ok_or("内部エラー")?, expr });
                }
                let Some(known) = known_of(&all, vars, lo, hi) else { continue };
                let mut nodes = match implicit::nodes(&curve(all.iter().map(|q| q.prog.clone()).collect(), known)) {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                // 番号の小さい原子と同じ線の上の点は、その原子の部分で足す
                if !nodes.is_empty() {
                    let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                    let v = scene.values(&at);
                    let mut keep = (0..nodes.len()).map(|i| !(0..k).any(|j| other(j) && v[j][i].abs() <= eps[j]));
                    nodes.retain(|_| keep.next().unwrap_or(true));
                }
                if nodes.is_empty() {
                    continue;
                }
                let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                let tangents: Vec<[f64; 3]> = nodes.iter().map(|n| n.frame[0]).collect();
                let dirs = inward(&at, &tangents);
                let ts = scene.triples(Cand::Zero(k), &at, &dirs, delta);
                let gf = grad_at(&fg, &at);
                // 向き: S が {g < 0} の側なら、外へ向く ν は +ν_g。T = n × ν と接線が同じ向きなら +1
                let signs: Vec<f64> = (0..nodes.len())
                    .map(|i| {
                        let t = ts[i];
                        if !matches!(t.kind(), EdgeKind::Closed | EdgeKind::Open) {
                            return 0.0;
                        }
                        let side = if t.minus && !t.plus { 1.0 } else { -1.0 };
                        let nu = [side * dirs[i][0], side * dirs[i][1], side * dirs[i][2]];
                        let along = dot(cross(normal(at[i], gf[i]), nu), tangents[i]);
                        if along > 0.0 {
                            1.0
                        } else if along < 0.0 {
                            -1.0
                        } else {
                            0.0
                        }
                    })
                    .collect();
                let total: f64 = nodes.iter().map(|n| n.w).sum();
                let weight = |s: f64| nodes.iter().zip(&signs).filter(|(_, &x)| x == s).map(|(n, _)| n.w).sum::<f64>();
                let (best, wbest) = [1.0, -1.0, 0.0].into_iter().map(|s| (s, weight(s))).fold((0.0, -1.0), |a, b| if b.1 > a.1 { b } else { a });
                let closed = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Closed).map(|(n, _)| n.w).sum::<f64>();
                let open = nodes.iter().zip(&ts).filter(|(_, t)| t.kind() == EdgeKind::Open).map(|(n, _)| n.w).sum::<f64>();
                let kind = if closed >= open { EdgeKind::Closed } else { EdgeKind::Open };
                if wbest >= MAJORITY * total {
                    if best == 0.0 {
                        continue;
                    }
                    let n = nodes.len();
                    out.pieces.push(Piece { atom: k, nodes, signs: vec![best; n], kind, mixed: false });
                } else {
                    out.pieces.push(Piece { atom: k, nodes, signs, kind, mixed: true });
                }
            }
        }
    }
    // 自己検査の相手: 曲面のベクトル面積 ∬_S n dS（縁の候補が無い曲面 — 球面 — は縁が無いので求めない）
    if area && candidates {
        if let Some(fill) = fill_inequality(scene, &exprs, &surface) {
            let fill = compile(&fill)?;
            let m = Manifold { p: 3, eqs: vec![fp.clone()], grads: vec![fg.clone()], ineqs: vec![fill], known: (0..3).map(|a| (Some(lo[a]), Some(hi[a]))).collect() };
            if let Ok(nodes) = implicit::nodes(&m) {
                let at: Vec<[f64; 3]> = nodes.iter().map(|n| n.u).collect();
                let gf = grad_at(&fg, &at);
                let mut a = [0.0; 3];
                let mut size = 0.0;
                for (i, nd) in nodes.iter().enumerate() {
                    let n = normal(at[i], gf[i]);
                    for (c, v) in a.iter_mut().enumerate() {
                        *v += nd.w * n[c];
                    }
                    size += nd.w;
                }
                out.vector_area = Some((a, size));
            }
        }
    }
    used.sort();
    used.dedup();
    out.used = used;
    Ok(out)
}

/// 写した境界の点 1 つ（[`param_edge`]）
#[derive(Debug, Clone, Copy)]
pub struct Mapped {
    /// 写した点 r(u)（点の成分が 2 つなら z は 0）
    pub r: [f64; 3],
    /// 媒介変数の空間での重み（∂D の弧長・面積）
    pub w: f64,
    /// 向きの付いた要素: 境界が曲線なら接ベクトル J t（長さは写した速さ）、曲面なら (J e₁) × (J e₂)。
    /// 向きの符号（部分の符号・写像の向き）を掛けてある。w · v が dr・dS
    pub v: [f64; 3],
    /// 本当の縁か（継ぎ目の行きと帰り・1 点につぶれた辺でない）。向きに依らない積分（∮ f ds）・絵の縁と矢じり（BD7）・説明に使う
    pub edge: bool,
    /// ∂D のどの部分（[`BoundaryParts::pieces`] の番号）の点か
    pub piece: usize,
}

/// 媒介変数の集合 r(D) の境界・縁（[`param_edge`]）
#[derive(Debug, Clone)]
pub struct ParamEdge {
    /// 媒介変数の領域 D の境界（BD5。自己検査はこれで）
    pub parts: BoundaryParts,
    pub nodes: Vec<Mapped>,
    /// 本当の縁の長さ・面積（継ぎ目が打ち消した後）と、写した境界の全部の長さ・面積
    pub edge_size: f64,
    pub total_size: f64,
    /// 写像が向きを逆にする（平面の領域・立体で、det J < 0）ので、∂D を逆にたどった
    pub flipped: bool,
    /// 本当の縁の連結成分の数
    pub components: usize,
    pub used: Vec<String>,
}

/// 写した点を升に入れ、升ごとに向きの付いた要素 w v を足す。継ぎ目（行きと帰り）は打ち消して 0 に、つぶれた辺は v = 0 になるので、
/// 足した長さ |Σ w v| が升の中の長さ Σ w |v| の半分を超える升を「縁らしい」とする。縁かどうかは ∂D の部分（`pieces` 個）ごとに決める:
/// 部分の長さ・面積の半分より多くが縁らしい升にあれば、その部分は全部が本当の縁（角の近くの升は継ぎ目と縁が混ざるので、点ごとには決めない）。
/// （本当の縁の長さ・面積 Σ w |v|, 全部の長さ・面積, 成分の数）
fn true_edge(nodes: &mut [Mapped], pieces: usize) -> (f64, f64, usize) {
    use std::collections::HashMap;
    let len = |v: [f64; 3]| dot(v, v).sqrt();
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for nd in nodes.iter().filter(|n| n.w * len(n.v) > 0.0) {
        for a in 0..3 {
            lo[a] = lo[a].min(nd.r[a]);
            hi[a] = hi[a].max(nd.r[a]);
        }
    }
    let span = (0..3).map(|a| hi[a] - lo[a]).fold(0.0f64, f64::max);
    if !(span > 0.0 && span.is_finite()) {
        return (0.0, 0.0, 0);
    }
    let h = span / EDGE_CELLS;
    // 升の端が座標のきりのよい所（継ぎ目の y = 0 など）に来ないように、半端な量ずらす
    let key = |r: [f64; 3]| -> [i64; 3] { std::array::from_fn(|a| ((r[a] - lo[a]) / h + 0.381_966_011_250_105).floor() as i64) };
    let mut cells: HashMap<[i64; 3], ([f64; 3], f64)> = HashMap::new();
    for nd in nodes.iter() {
        let e = cells.entry(key(nd.r)).or_insert(([0.0; 3], 0.0));
        for a in 0..3 {
            e.0[a] += nd.w * nd.v[a];
        }
        e.1 += nd.w * len(nd.v);
    }
    let is_edge = |c: &([f64; 3], f64)| c.1 > 0.0 && len(c.0) > 0.5 * c.1;
    // 部分ごとの（縁らしい升にある大きさ, 全部の大きさ）
    let mut by_piece = vec![(0.0f64, 0.0f64); pieces];
    for nd in nodes.iter() {
        let size = nd.w * len(nd.v);
        let e = &mut by_piece[nd.piece];
        e.1 += size;
        if cells.get(&key(nd.r)).is_some_and(is_edge) {
            e.0 += size;
        }
    }
    let (mut edge, mut total) = (0.0, 0.0);
    for nd in nodes.iter_mut() {
        let size = nd.w * len(nd.v);
        let (e, t) = by_piece[nd.piece];
        nd.edge = size > 0.0 && e > 0.5 * t;
        total += size;
        if nd.edge {
            edge += size;
        }
    }
    // 本当の縁の連結成分: 縁の点どうしを、点の間の距離の 2 倍（どの点も一番近い点までの距離が ρ 以下。距離 2ρ まででつなぐ）でつなぐ。
    // 求積の点は、媒介変数の空間の直線の上では疎ら（升でつなぐと、1 本の曲線が切れて数えられる）
    let pts: Vec<[f64; 3]> = nodes.iter().filter(|n| n.edge).map(|n| n.r).collect();
    let roots = linked_components(&pts);
    (edge, total, roots)
}

/// 点の集まりの連結成分の数。どの点も一番近い点までの距離が ρ 以下になる ρ をとり、距離 2ρ 以下の点どうしをつなぐ
/// （一様でない求積の点でも 1 本の曲線は 1 つになり、その間の 2 倍より離れた曲線は分かれる）
fn linked_components(pts: &[[f64; 3]]) -> usize {
    use std::collections::HashMap;
    let n = pts.len();
    if n <= 1 {
        return n;
    }
    let dist2 = |a: [f64; 3], b: [f64; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>();
    // 広がりの一番大きい軸で並べ、その軸の差で打ち切って一番近い点を探す
    let axis = (0..3)
        .map(|a| {
            let (lo, hi) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[a]), h.max(p[a])));
            (hi - lo, a)
        })
        .fold((f64::NEG_INFINITY, 0), |m, x| if x.0 > m.0 { x } else { m })
        .1;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| pts[i][axis].total_cmp(&pts[j][axis]));
    let mut rho2 = 0.0f64;
    for k in 0..n {
        let p = pts[order[k]];
        let mut best = f64::INFINITY;
        for j in (k + 1)..n {
            let q = pts[order[j]];
            if (q[axis] - p[axis]).powi(2) >= best {
                break;
            }
            best = best.min(dist2(p, q));
        }
        for j in (0..k).rev() {
            let q = pts[order[j]];
            if (q[axis] - p[axis]).powi(2) >= best {
                break;
            }
            best = best.min(dist2(p, q));
        }
        rho2 = rho2.max(best);
    }
    let link = 2.0 * rho2.sqrt();
    if !(link > 0.0 && link.is_finite()) {
        return 1;
    }
    let key = |r: [f64; 3]| -> [i64; 3] { std::array::from_fn(|a| (r[a] / link).floor() as i64) };
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (i, p) in pts.iter().enumerate() {
        cells.entry(key(*p)).or_default().push(i);
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for (i, p) in pts.iter().enumerate() {
        let c = key(*p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(near) = cells.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) else { continue };
                    for &j in near {
                        if j > i && dist2(*p, pts[j]) <= link * link {
                            let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                            if a != b {
                                parent[a] = b;
                            }
                        }
                    }
                }
            }
        }
    }
    (0..n).filter(|&i| find(&mut parent, i) == i).count()
}

/// 媒介変数の領域 D（変数 `params`、所属は `dscene`）の境界 ∂D を、写像 r（`comps`。`params` の式）で写したもの（文書 11 の BD6）。
///
/// - 曲面 r(D)（媒介変数 2 つ・点 3 成分）の縁は r(∂D)。∂D を D を左に見る向き（BD5）でたどると、法線 r_u × r_v から右ねじの向き
///   になる（面積分 ∬_S F · dS と同じ法線なので、ストークスの定理の両辺の向きがそろう）。値は Σ w F(r) · (r_u t_u + r_v t_v)
/// - 平面の領域・立体（媒介変数の数 = 点の成分の数）は、写した集合の符号付きの面積・体積（= ∫_D det J）が負なら逆にたどる
///   （写像が向きを逆にするとき。極座標の円板 (r cos θ, r sin θ) はそのまま）
///
/// 継ぎ目（球の v = 0 と v = 2π）は行きと帰りで、1 点につぶれる辺（極）は長さ 0 で打ち消すので、値はそのまま正しい。
/// 説明と絵のために、打ち消し合う所を除いた「本当の縁」も決める（[`Mapped::edge`]）
pub fn param_edge(dscene: &mut SetScene, params: &[String], comps: &[Expr], consts: &Params) -> Result<ParamEdge, String> {
    let (k, dim) = (params.len(), comps.len());
    if !((k == 2 && (dim == 2 || dim == 3)) || (k == 3 && dim == 3)) {
        return Err(match k {
            1 => "曲線の端は点なので、その上の積分はできません（∂ は、曲面・平面の領域・立体に使ってください）".to_string(),
            _ => format!("媒介変数 {k} つで {dim} 成分の点の集合の境界は、まだ計算できません（曲面は媒介変数 2 つ・点 3 成分、平面の領域は 2 つ・2 成分、立体は 3 つ・3 成分）"),
        });
    }
    let parts = boundary_parts(dscene, params, consts)?;
    let names: Vec<&str> = params.iter().map(String::as_str).collect();
    let mut used = parts.used.clone();
    let mut compile = |e: &Expr| -> Result<Program, String> {
        let p = Program::compile_with(e, &names, consts).map_err(|e| crate::eval::param_error(e, || format!("媒介変数の集合の点は、媒介変数 {} とパラメータだけの式で書いてください", params.join(", "))))?;
        used.extend(p.used_params().iter().cloned());
        Ok(p)
    };
    let cps = comps.iter().map(&mut compile).collect::<Result<Vec<_>, String>>()?;
    let mut jac: Vec<Vec<Program>> = Vec::with_capacity(dim);
    for c in comps {
        jac.push(params.iter().map(|p| compile(&crate::diff::diff(c, p)?)).collect::<Result<Vec<_>, String>>()?);
    }
    // ∂D の点（向きの符号が 0 でないもの）
    let mut src: Vec<(Node, f64, usize)> = Vec::new();
    for (j, piece) in parts.pieces.iter().enumerate() {
        for (nd, &s) in piece.nodes.iter().zip(&piece.signs) {
            if s != 0.0 {
                src.push((*nd, s, j));
            }
        }
    }
    let us: Vec<[f64; 3]> = src.iter().map(|(n, _, _)| n.u).collect();
    let rs: Vec<Vec<f64>> = cps.iter().map(|p| eval_at(p, &us)).collect();
    let js: Vec<Vec<Vec<f64>>> = jac.iter().map(|row| row.iter().map(|p| eval_at(p, &us)).collect()).collect();
    let mut nodes: Vec<Mapped> = Vec::with_capacity(src.len());
    for (i, &(nd, s, piece)) in src.iter().enumerate() {
        let push = |e: [f64; 3]| -> [f64; 3] { std::array::from_fn(|c| if c < dim { (0..k).map(|l| js[c][l][i] * e[l]).sum() } else { 0.0 }) };
        let v = if k == 2 { push(nd.frame[0]) } else { cross(push(nd.frame[0]), push(nd.frame[1])) };
        let r: [f64; 3] = std::array::from_fn(|c| if c < dim { rs[c][i] } else { 0.0 });
        if !(r.iter().chain(&v).all(|x| x.is_finite())) {
            continue;
        }
        nodes.push(Mapped { r, w: nd.w, v: [s * v[0], s * v[1], s * v[2]], edge: false, piece });
    }
    // 平面の領域・立体: 写した集合の符号付きの面積・体積（継ぎ目は打ち消す）が負なら、逆にたどる
    let mut flipped = false;
    if k == dim {
        let signed: f64 = nodes
            .iter()
            .map(|n| if k == 2 { 0.5 * n.w * (n.r[0] * n.v[1] - n.r[1] * n.v[0]) } else { n.w * dot(n.r, n.v) / 3.0 })
            .sum();
        if signed < 0.0 {
            flipped = true;
            for n in &mut nodes {
                n.v = [-n.v[0], -n.v[1], -n.v[2]];
            }
        }
    }
    let (edge_size, total_size, components) = true_edge(&mut nodes, parts.pieces.len());
    used.sort();
    used.dedup();
    Ok(ParamEdge { parts, nodes, edge_size, total_size, flipped, components, used })
}

// ---------------------------------------------------------------- 向きの矢印（文書 11 の BD7）

/// 曲面 S = {F = 0, 条件}（[`surface_edge_parts`] と同じ所属 `scene`）の上の点と単位法線（`normal`。面積分と同じ向き）と重み。
/// 箱 [lo, hi] の中を [`implicit::sample`] で粗く標本にし、S に入る点だけを残す（向きの矢印の法線の候補）
pub fn surface_samples(
    scene: &SetScene,
    f: &Expr,
    vars: &[String],
    params: &Params,
    normal: &dyn Fn([f64; 3], [f64; 3]) -> [f64; 3],
    lo: [f64; 3],
    hi: [f64; 3],
) -> Vec<([f64; 3], [f64; 3], f64)> {
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let Ok(fp) = Program::compile_with(f, &names, params) else { return Vec::new() };
    let Ok(fg) = vars.iter().map(|v| crate::diff::diff(f, v).map_err(|e| e.to_string()).and_then(|d| Program::compile_with(&d, &names, params).map_err(|e| e.to_string()))).collect::<Result<Vec<_>, String>>() else {
        return Vec::new();
    };
    if (0..3).any(|a| !(lo[a] < hi[a])) {
        return Vec::new();
    }
    let m = Manifold { p: 3, eqs: vec![fp], grads: vec![fg.clone()], ineqs: Vec::new(), known: (0..3).map(|a| (Some(lo[a]), Some(hi[a]))).collect() };
    let pts: Vec<[f64; 3]> = implicit::sample(&m, SURFACE_SAMPLE).into_iter().map(|s| s.u).collect();
    let inside = scene.member_on(&pts);
    let pts: Vec<[f64; 3]> = pts.into_iter().zip(inside).filter(|(_, b)| *b).map(|(p, _)| p).collect();
    let gs = grad_at(&fg, &pts);
    pts.iter().zip(gs).map(|(p, g)| (*p, normal(*p, g), 1.0)).collect()
}

/// 媒介変数の曲面 r(D)（D の所属は `dscene`、箱は [lo, hi]）の上の点と法線 r_u × r_v（面積分と同じ向き）と重み |r_u × r_v|。
/// D の箱を 24 × 24 の格子にして、D に入る格子点を写す（向きの矢印の法線の候補）
pub fn param_surface_samples(dscene: &SetScene, params: &[String], comps: &[Expr], consts: &Params, lo: [f64; 3], hi: [f64; 3]) -> Vec<([f64; 3], [f64; 3], f64)> {
    if params.len() != 2 || comps.len() != 3 || (0..2).any(|a| !(lo[a] < hi[a])) {
        return Vec::new();
    }
    let names: Vec<&str> = params.iter().map(String::as_str).collect();
    let compile = |e: &Expr| Program::compile_with(e, &names, consts).ok();
    let Some(cps) = comps.iter().map(compile).collect::<Option<Vec<_>>>() else { return Vec::new() };
    let mut jac: Vec<Vec<Program>> = Vec::new();
    for c in comps {
        let row: Option<Vec<Program>> = params.iter().map(|p| crate::diff::diff(c, p).ok().and_then(|d| compile(&d))).collect();
        let Some(row) = row else { return Vec::new() };
        jac.push(row);
    }
    let n = SURFACE_SAMPLE;
    let mut us: Vec<[f64; 3]> = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let a = (i as f64 + 0.5) / n as f64;
            let b = (j as f64 + 0.5) / n as f64;
            us.push([lo[0] + a * (hi[0] - lo[0]), lo[1] + b * (hi[1] - lo[1]), 0.0]);
        }
    }
    let inside = dscene.member(&us);
    let us: Vec<[f64; 3]> = us.into_iter().zip(inside).filter(|(_, b)| *b).map(|(u, _)| u).collect();
    let rs: Vec<Vec<f64>> = cps.iter().map(|p| eval_at(p, &us)).collect();
    let js: Vec<Vec<Vec<f64>>> = jac.iter().map(|row| row.iter().map(|p| eval_at(p, &us)).collect()).collect();
    (0..us.len())
        .filter_map(|i| {
            let r = [rs[0][i], rs[1][i], rs[2][i]];
            let ru = [js[0][0][i], js[1][0][i], js[2][0][i]];
            let rv = [js[0][1][i], js[1][1][i], js[2][1][i]];
            let nv = cross(ru, rv);
            let w = dot(nv, nv).sqrt();
            (w > 0.0 && w.is_finite() && r.iter().all(|x| x.is_finite())).then_some((r, nv, w))
        })
        .collect()
}

/// 向きの矢印を置く点を選ぶ（`width` は表示範囲の幅）。
/// - 曲線の接線: 幅の 1/8 ずつ離れた点（出てきた順に、選んだ点から幅の 1/8 以上離れていれば選ぶ）。どの部分にも 1 つは置く
/// - 曲面の法線: 部分ごとに、面積に比例して合わせて 9 本ほど（部分ごとに 2 本以上）。部分の重心に一番近い点から始めて、
///   選んだ点から一番遠い点を足していく（面の上に均等に散らばる）
pub fn pick_arrows(samples: &[crate::expand::Oriented], width: f64) -> Vec<crate::expand::Oriented> {
    let dist2 = |a: [f64; 3], b: [f64; 3]| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>();
    let mut out: Vec<crate::expand::Oriented> = Vec::new();
    // 曲線
    let spacing = width / 8.0;
    let curves: Vec<&crate::expand::Oriented> = samples.iter().filter(|s| !s.surface).collect();
    let mut chosen: Vec<crate::expand::Oriented> = Vec::new();
    for s in &curves {
        if chosen.iter().all(|c| dist2(c.p, s.p) >= spacing * spacing) {
            chosen.push(**s);
        }
    }
    let mut groups: Vec<usize> = curves.iter().map(|s| s.group).collect();
    groups.sort_unstable();
    groups.dedup();
    for g in groups {
        if chosen.iter().any(|c| c.group == g) {
            continue;
        }
        let members: Vec<&&crate::expand::Oriented> = curves.iter().filter(|s| s.group == g).collect();
        if let Some(s) = members.get(members.len() / 2) {
            chosen.push(***s);
        }
    }
    out.extend(chosen);
    // 曲面
    let surfaces: Vec<&crate::expand::Oriented> = samples.iter().filter(|s| s.surface).collect();
    let mut groups: Vec<usize> = surfaces.iter().map(|s| s.group).collect();
    groups.sort_unstable();
    groups.dedup();
    let weight = |g: usize| surfaces.iter().filter(|s| s.group == g).map(|s| s.w).sum::<f64>();
    let total: f64 = groups.iter().map(|&g| weight(g)).sum();
    for g in groups {
        let members: Vec<&crate::expand::Oriented> = surfaces.iter().filter(|s| s.group == g).copied().collect();
        let share = if total > 0.0 { 9.0 * weight(g) / total } else { 9.0 };
        let count = (share.round() as usize).max(2).min(members.len());
        if count == 0 {
            continue;
        }
        let wsum: f64 = members.iter().map(|s| s.w).sum();
        let center: [f64; 3] = std::array::from_fn(|c| if wsum > 0.0 { members.iter().map(|s| s.w * s.p[c]).sum::<f64>() / wsum } else { members[0].p[c] });
        let first = (0..members.len()).min_by(|&i, &j| dist2(members[i].p, center).total_cmp(&dist2(members[j].p, center))).unwrap_or(0);
        let mut near: Vec<f64> = members.iter().map(|s| dist2(s.p, members[first].p)).collect();
        out.push(*members[first]);
        for _ in 1..count {
            let (k, d) = near.iter().enumerate().fold((0, -1.0), |m, (i, &d)| if d > m.1 { (i, d) } else { m });
            if d <= 0.0 {
                break;
            }
            out.push(*members[k]);
            for (i, s) in members.iter().enumerate() {
                near[i] = near[i].min(dist2(s.p, members[k].p));
            }
        }
    }
    out
}
