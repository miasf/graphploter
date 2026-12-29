//! 式で決める表示範囲: 条件（$g(\mathbf q)\le 0$・$<$ と、その「かつ」「または」）の内側だけを残す。
//!
//! $\mathbf q$ は世界の座標: 行の回転（中心のずれも含む）の後、世界の回転 $W$・透視の前の座標で、[`crate::equation::World`] の箱
//! （`range`）と同じもの。全部の行が 1 つの範囲を分け合い、世界を回しても範囲は図形と一緒に回る。
//!
//! 条件は 1 つの数 $h(\mathbf q)$ にまとめる: 「かつ」は最大・「または」は最小で、内側 ⇔ $h\le0$（定義されない所は外）。
//! - 線は、区間演算で「全部が内側・全部が外側」と言えるまで分け、言えない細かい所は両端の符号で決めて、境目を根で求める
//! - 面は、境目が通るかもしれない三角形だけを細かくしてから、境目で切り直す（隣の三角形と辺の点を分け合う）
//! - 区間で決まらない所は、範囲の大きさの 1/4096（線）・1/96（面。三角形の頂点の符号が全部同じとき）より細かくは調べない。
//!   それより小さい出っ張り・へこみは落ちることがある（近似）

use crate::eval::{Params, Program};
use crate::interval::{Dec, Interval};
use crate::logic::Op;
use crate::mesh::{Domain, NdShape, View, ViewRow};
use std::cell::{Cell, RefCell};
use crate::adaptive::HashMap;
use std::collections::BinaryHeap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

/// 端の点を丸めで落とさない許し（両辺の大きさに対する割合）。$\le$ は広げ、$<$ は狭める（境目に重なった面を、粒の抜けた面にしない）
const EXACT: [f64; 2] = [1e-9, -1e-9];
/// f32 で届いた頂点の許し
const ROUNDED: [f64; 2] = [1e-6, -1e-6];
/// 範囲の式に使える座標の数（$x, y, z, w, w_2, \dots, w_7$）
const MAX_COORDS: usize = 10;

#[derive(Debug)]
pub(crate) struct Atom {
    l: Program,
    r: Program,
    op: Op,
    /// 両辺の式の文（同じ境目かを見分ける）
    key: [String; 2],
}

/// 式で決めた範囲
#[derive(Debug)]
pub struct Region {
    /// 「または」の中の「かつ」
    pub(crate) clauses: Vec<Vec<Atom>>,
    /// 使う座標の番号の最大 + 1（1 以上）
    pub coords: usize,
    /// 使う座標の番号
    pub used_coords: Vec<usize>,
    /// 使ったパラメータ（スライダー）の名前
    pub used_params: Vec<String>,
    /// 今の許し（$\le$ と $<$）
    tol: Cell<[f64; 2]>,
}

/// 点の列（座標ごと）
pub(crate) type Cols = Vec<Vec<f64>>;

impl Region {
    /// 条件の文を読む。関数・集合の定義（`expand::install`）が入っていれば使う。等式だけの条件は内側が無いので誤り
    pub fn parse(text: &str, params: &Params) -> Result<Region, String> {
        let formula = crate::parser::parse_formula(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let formula = crate::expand::expand_big(&formula, params)?;
        let lookup = crate::expand::set_def;
        if crate::logic::has_quantifier(&formula, &lookup) || crate::logic::has_topology(&formula, &lookup) {
            return Err("表示範囲の式に、∃・∀・閉包などは使えません".into());
        }
        let names: Vec<String> = (0..MAX_COORDS).map(crate::equation::coord_name).collect();
        let vars: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        let mut used_coords = Vec::new();
        let mut used_params: Vec<String> = Vec::new();
        let mut read = Vec::new();
        for clause in crate::logic::clauses(&formula, &names, &lookup)? {
            let mut atoms = Vec::new();
            for lit in clause {
                if lit.op == Op::Eq {
                    return Err("表示範囲は、≤ や < の不等式で書いてください（等式だけでは内側がありません）".into());
                }
                let exprs = [crate::expand::expand(&lit.l, params)?, crate::expand::expand(&lit.r, params)?];
                let key = exprs.each_ref().map(|e| format!("{e:?}"));
                let side = |e| Program::compile_with(e, &vars, params);
                let sides = [side(&exprs[0])?, side(&exprs[1])?];
                for p in &sides {
                    used_coords.extend((0..MAX_COORDS).filter(|&k| p.uses_var_index(k)));
                    used_params.extend(p.used_params().iter().cloned());
                }
                atoms.push((sides, lit.op, key));
            }
            read.push(atoms);
        }
        used_coords.sort();
        used_coords.dedup();
        used_params.sort();
        used_params.dedup();
        let clauses = read.into_iter().map(|c| c.into_iter().map(|([l, r], op, key)| Atom { l, r, op, key }).collect()).collect();
        Ok(Region { clauses, coords: used_coords.last().map_or(1, |k| k + 1), used_coords, used_params, tol: Cell::new(EXACT) })
    }

    /// 端の許しを付けない（境目をはさんだ長さ・積分を正確に求めるとき）
    pub(crate) fn exact(self) -> Region {
        self.tol.set([0.0; 2]);
        self
    }

    /// 点ごとの $h$（内側 ⇔ 0 以下。定義されない所は +∞）
    pub(crate) fn values(&self, cols: &[Vec<f64>]) -> Vec<f64> {
        let n = cols[0].len();
        let zero = vec![0.0; n];
        let inputs: Vec<&[f64]> = (0..MAX_COORDS).map(|k| cols.get(k).map_or(&zero[..], |c| &c[..])).collect();
        let mut out = vec![f64::INFINITY; n];
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        for clause in &self.clauses {
            let mut worst = vec![f64::NEG_INFINITY; n];
            for a in clause {
                a.l.eval_batch_real(&inputs, &mut l);
                a.r.eval_batch_real(&inputs, &mut r);
                for ((w, &l), &r) in worst.iter_mut().zip(&l).zip(&r) {
                    let h = a.value(l, r, self.tol.get());
                    *w = if h.is_nan() { f64::INFINITY } else { w.max(h) };
                }
            }
            out.iter_mut().zip(&worst).for_each(|(o, w)| *o = o.min(*w));
        }
        out
    }

    /// 1 点が内側か
    pub fn contains(&self, q: &[f64]) -> bool {
        let cols: Cols = (0..self.coords).map(|k| vec![q.get(k).copied().unwrap_or(0.0)]).collect();
        q.iter().all(|v| v.is_finite()) && self.values(&cols)[0] <= 0.0
    }

    /// 箱の上の $h$ の下の限りと上の限り。下が正なら全部が外、上が 0 以下なら全部が内
    pub(crate) fn range(&self, b: &[Interval]) -> (f64, f64) {
        let mut full = [Interval::point(0.0); MAX_COORDS];
        full[..b.len().min(MAX_COORDS)].copy_from_slice(&b[..b.len().min(MAX_COORDS)]);
        let mut out = (f64::INFINITY, f64::INFINITY);
        for clause in &self.clauses {
            let mut m = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            for a in clause {
                let r = a.range(&full, self.tol.get());
                m = (m.0.max(r.0), m.1.max(r.1));
                if m.0 > 0.0 {
                    break;
                }
            }
            // 途中でやめたかたまりは、上の限りが小さすぎるかもしれない（外と決まったので使わない）
            if m.0 > 0.0 {
                m.1 = f64::INFINITY;
            }
            out = (out.0.min(m.0), out.1.min(m.1));
        }
        out
    }
}

/// 点の集まりの内側（$h\le0$）。式で決めた範囲のほか、切り口の面の上の条件（`clip_cap.rs`）も同じ切り方で切る
pub(crate) trait Inside {
    /// 点ごとの $h$（内側 ⇔ 0 以下）
    fn values(&self, cols: &[Vec<f64>]) -> Vec<f64>;
    /// 箱の上の $h$ の下の限りと上の限り
    fn range(&self, b: &[Interval]) -> (f64, f64);
}

impl Inside for Region {
    fn values(&self, cols: &[Vec<f64>]) -> Vec<f64> {
        Region::values(self, cols)
    }
    fn range(&self, b: &[Interval]) -> (f64, f64) {
        Region::range(self, b)
    }
}

/// 内側の点 a から外側の点 b への線分の、境目の位置 t（内側の端。はさみうちと二分）
fn roots<R: Inside + ?Sized>(region: &R, a: &Cols, b: &Cols, ha: &[f64], hb: &[f64]) -> Vec<f64> {
    let n = ha.len();
    let mut lo = vec![0.0f64; n];
    let mut hi = vec![1.0f64; n];
    let (mut fl, mut fh) = (ha.to_vec(), hb.to_vec());
    let mut live: Vec<usize> = (0..n).filter(|&i| ha[i] < 0.0).collect();
    for step in 0..80 {
        if live.is_empty() {
            break;
        }
        let at: Vec<f64> = live
            .iter()
            .map(|&i| {
                let s = lo[i] + (hi[i] - lo[i]) * fl[i] / (fl[i] - fh[i]);
                if step % 3 == 2 || !(s > lo[i] && s < hi[i]) { 0.5 * (lo[i] + hi[i]) } else { s }
            })
            .collect();
        let cols: Cols = (0..a.len()).map(|k| live.iter().zip(&at).map(|(&i, &t)| lerp(a[k][i], b[k][i], t)).collect()).collect();
        let h = region.values(&cols);
        let mut next = Vec::with_capacity(live.len());
        for ((&i, &t), &h) in live.iter().zip(&at).zip(&h) {
            if h <= 0.0 {
                (lo[i], fl[i]) = (t, h);
                fh[i] *= 0.5; // 同じ側が続いたときに遅くならないように（イリノイ法）
            } else {
                (hi[i], fh[i]) = (t, h);
                fl[i] *= 0.5;
            }
            if hi[i] - lo[i] > 1e-14 && h != 0.0 {
                next.push(i);
            }
        }
        live = next;
    }
    lo
}

impl Atom {
    /// 両辺の値（`w` は範囲の式の座標ごとの列）
    pub(crate) fn sides(&self, w: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
        let n = w[0].len();
        let zero = vec![0.0; n];
        let inputs: Vec<&[f64]> = (0..MAX_COORDS).map(|k| w.get(k).map_or(&zero[..], |c| &c[..])).collect();
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        self.l.eval_batch_real(&inputs, &mut l);
        self.r.eval_batch_real(&inputs, &mut r);
        (l, r)
    }

    /// 左 − 右（内側で負）に、両辺の大きさの `slack` 倍を足したもの。定義されない所は +∞。≠ は厚みの無い所しか除かないので、いつも内側
    pub(crate) fn gap(&self, w: &[Vec<f64>], slack: f64) -> Vec<f64> {
        if !self.has_edge() {
            return vec![-1.0; w[0].len()];
        }
        let (l, r) = self.sides(w);
        l.iter().zip(&r).map(|(l, r)| l - r + slack * (l.abs() + r.abs() + 1e-3)).map(|h| if h.is_nan() { f64::INFINITY } else { h }).collect()
    }

    /// 箱の上の [`Atom::gap`] の下の限りと上の限り
    pub(crate) fn gap_range(&self, b: &[Interval], slack: f64) -> (f64, f64) {
        let mut full = [Interval::point(0.0); MAX_COORDS];
        full[..b.len().min(MAX_COORDS)].copy_from_slice(&b[..b.len().min(MAX_COORDS)]);
        self.range(&full, [slack.abs(), slack.abs()])
    }

    /// 内側の境目の面があるか（≠ には無い）
    pub(crate) fn has_edge(&self) -> bool {
        matches!(self.op, Op::Le | Op::Lt)
    }

    /// 境目と内側の向きが同じ式か
    pub(crate) fn same(&self, o: &Atom) -> bool {
        self.has_edge() && o.has_edge() && self.key == o.key
    }

    /// 境目が同じで、内側が逆の式か（x ≤ 0 と x ≥ 0）
    pub(crate) fn opposite(&self, o: &Atom) -> bool {
        self.has_edge() && o.has_edge() && self.key[0] == o.key[1] && self.key[1] == o.key[0]
    }

    /// 折れ・飛びがあるかもしれない式か
    pub(crate) fn may_crease(&self) -> bool {
        self.l.may_crease() || self.r.may_crease()
    }

    /// 左 − 右（内側で 0 以下）。端の点を落とさない許しを付ける。$<$ と ≠ は境目を含めない
    fn value(&self, l: f64, r: f64, tol: [f64; 2]) -> f64 {
        let size = l.abs() + r.abs() + 1e-3;
        match self.op {
            Op::Le => l - r - tol[0] * size,
            Op::Lt => {
                let h = l - r - tol[1] * size;
                if h == 0.0 { f64::MIN_POSITIVE } else { h }
            }
            Op::Ne | Op::Eq => {
                if (l - r).abs() > tol[0] * size { -1.0 } else if l.is_nan() || r.is_nan() { f64::NAN } else { 1.0 }
            }
        }
    }

    fn range(&self, b: &[Interval], tol: [f64; 2]) -> (f64, f64) {
        let (l, r) = (self.l.eval_interval_dec(b), self.r.eval_interval_dec(b));
        if l.is_empty() || r.is_empty() {
            return (f64::INFINITY, f64::INFINITY);
        }
        let partial = l.dec == Dec::Trv || r.dec == Dec::Trv;
        if self.op == Op::Ne {
            // 除くのは厚みの無い所だけ（点は values で除く）
            return (-1.0, if partial { f64::INFINITY } else { -1.0 });
        }
        let size = |a: f64, b: f64| a.abs().max(b.abs());
        let slack = 2.0 * tol[0].abs().max(tol[1].abs()) * (size(l.lo, l.hi) + size(r.lo, r.hi) + 1e-3);
        let (lo, hi) = (l.lo - r.hi - slack, l.hi - r.lo + slack);
        (if lo.is_nan() { f64::NEG_INFINITY } else { lo }, if partial || hi.is_nan() { f64::INFINITY } else { hi })
    }
}

/// 端の点を正確に返す内分
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    if t == 0.0 { a } else if t == 1.0 { b } else { a + (b - a) * t }
}

fn hull(cols: &Cols, verts: &[u32]) -> Vec<Interval> {
    cols.iter()
        .map(|c| verts.iter().fold(Interval::new(f64::INFINITY, f64::NEG_INFINITY), |i, &v| Interval::new(i.lo.min(c[v as usize]), i.hi.max(c[v as usize]))))
        .collect()
}

// ---------------------------------------------------------------------------
// 線と面を切る
// ---------------------------------------------------------------------------

/// 切った線の点: 元の点 a と b を t : 1 − t に内分した点（t が NaN なら切れ目）
pub type Mix = (u32, u32, f64);

/// 切った面: 足した頂点（番号は元の頂点の後ろに順に続く。a・b は先に足した頂点のこともある）と、三角形
#[derive(Debug, Default)]
pub struct Cut {
    pub made: Vec<Mix>,
    pub tris: Vec<u32>,
}

/// 細かく見る大きさの基準: 表示範囲の広がり `extent` と、点の広がりの小さいほう
fn scale_of(cols: &Cols, extent: f64) -> f64 {
    let own = cols
        .iter()
        .map(|c| {
            let (a, b) = c.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
            b - a
        })
        .fold(0.0, f64::max);
    if extent > 0.0 { own.min(extent) } else { own }
}

/// 折れ線（切れ目は NaN）の、内側の部分。全部が内側なら None
pub(crate) fn cut_line<R: Inside + ?Sized>(region: &R, cols: &Cols, extent: f64) -> Option<Vec<Mix>> {
    const IN: u8 = 0;
    const OUT: u8 = 1;
    const LEAF: u8 = 2;
    let n = cols[0].len();
    let ok = |k: usize| cols.iter().all(|c| c[k].is_finite());
    let fine = scale_of(cols, extent) / 4096.0;
    // 線分ごとに、内・外・（細かいので両端で決める）に分ける
    let mut pieces: Vec<(usize, f64, f64, u8)> = Vec::new();
    for k in 1..n {
        if !(ok(k - 1) && ok(k)) {
            continue;
        }
        let long = cols.iter().map(|c| (c[k] - c[k - 1]).powi(2)).sum::<f64>().sqrt();
        let mut stack = vec![(0.0f64, 1.0f64)];
        while let Some((t0, t1)) = stack.pop() {
            let b: Vec<Interval> = cols
                .iter()
                .map(|c| {
                    let (p, q) = (lerp(c[k - 1], c[k], t0), lerp(c[k - 1], c[k], t1));
                    Interval::new(p.min(q), p.max(q))
                })
                .collect();
            let (lo, hi) = region.range(&b);
            let state = if hi <= 0.0 { IN } else if lo > 0.0 { OUT } else { LEAF };
            if state == LEAF && (t1 - t0) * long > fine && t1 - t0 > 1.0 / 16384.0 {
                let m = 0.5 * (t0 + t1);
                stack.push((m, t1));
                stack.push((t0, m));
            } else {
                pieces.push((k, t0, t1, state));
            }
        }
    }
    let vertex: Vec<bool> = region.values(cols).iter().enumerate().map(|(k, h)| *h <= 0.0 && ok(k)).collect();
    // 両端で決める所の値と、境目
    let leaves: Vec<(usize, f64, f64)> = pieces.iter().filter(|p| p.3 == LEAF).map(|p| (p.0, p.1, p.2)).collect();
    let ends = |second: bool| -> Cols { cols.iter().map(|c| leaves.iter().map(|&(k, t0, t1)| lerp(c[k - 1], c[k], if second { t1 } else { t0 })).collect()).collect() };
    let (pa, pb) = (ends(false), ends(true));
    let (ha, hb) = (region.values(&pa), region.values(&pb));
    let mixed: Vec<usize> = (0..leaves.len()).filter(|&i| (ha[i] <= 0.0) != (hb[i] <= 0.0)).collect();
    let pick = |inside: bool| -> (Cols, Vec<f64>) {
        let first = |i: usize| (ha[i] <= 0.0) == inside;
        (
            (0..cols.len()).map(|c| mixed.iter().map(|&i| if first(i) { pa[c][i] } else { pb[c][i] }).collect()).collect(),
            mixed.iter().map(|&i| if first(i) { ha[i] } else { hb[i] }).collect(),
        )
    };
    let ((qi, hi), (qo, ho)) = (pick(true), pick(false));
    let mut root = vec![f64::NAN; leaves.len()];
    for (&i, s) in mixed.iter().zip(roots(region, &qi, &qo, &hi, &ho)) {
        let (_, t0, t1) = leaves[i];
        root[i] = if ha[i] <= 0.0 { t0 + (t1 - t0) * s } else { t1 - (t1 - t0) * s };
    }
    if vertex.iter().enumerate().all(|(k, v)| *v || !ok(k)) && pieces.iter().all(|p| p.3 != OUT) && (0..leaves.len()).all(|i| ha[i] <= 0.0 && hb[i] <= 0.0) {
        return None;
    }
    let mut out: Vec<Mix> = Vec::new();
    let gap = |out: &mut Vec<Mix>| {
        if out.last().is_some_and(|m| !m.2.is_nan()) {
            out.push((0, 0, f64::NAN));
        }
    };
    let mut joined = false; // 直前に出した点が、次の線分の始まりか
    let (mut at, mut leaf) = (0, 0);
    for k in 0..n {
        if !ok(k) {
            gap(&mut out);
            joined = false;
            continue;
        }
        if k == 0 || !ok(k - 1) {
            joined = false;
            if vertex[k] && (k + 1 == n || !ok(k + 1)) {
                gap(&mut out);
                out.push((k as u32, k as u32, 0.0));
            }
            continue;
        }
        // この線分の内側の区間
        let mut spans: Vec<(f64, f64)> = Vec::new();
        let mut open: Option<f64> = None;
        while at < pieces.len() && pieces[at].0 == k {
            let (_, t0, t1, state) = pieces[at];
            at += 1;
            let (first, last, r) = match state {
                IN => (true, true, 0.0),
                OUT => (false, false, 0.0),
                _ => {
                    leaf += 1;
                    (ha[leaf - 1] <= 0.0, hb[leaf - 1] <= 0.0, root[leaf - 1])
                }
            };
            if first {
                open.get_or_insert(t0);
            } else if let Some(s) = open.take() {
                spans.push((s, t0));
            }
            if first && !last {
                spans.push((open.take().unwrap_or(t0), r));
            } else if last && !first {
                open = Some(r);
            }
            if t1 == 1.0 {
                if let Some(s) = open.take() {
                    spans.push((s, 1.0));
                }
            }
        }
        let (p, q) = (k as u32 - 1, k as u32);
        let mut ended = false;
        for (s, e) in spans.into_iter().filter(|(s, e)| s < e) {
            if !(s == 0.0 && joined) {
                gap(&mut out);
                out.push(if s == 0.0 { (p, p, 0.0) } else { (p, q, s) });
            }
            out.push(if e == 1.0 { (q, q, 0.0) } else { (p, q, e) });
            ended = e == 1.0;
        }
        joined = ended;
    }
    if out.last().is_some_and(|m| m.2.is_nan()) {
        out.pop();
    }
    Some(out)
}

/// 三角形の集まりの、内側の部分。全部が内側なら None。`cols` には足した頂点の座標も続けて入る。
/// `again` は、一度切った図が混ざっているとき: 頂点が全部内側の細かい三角形は、そのまま残す（へこんだ境目の弦は、わずかに外を通る）
pub(crate) fn cut_triangles<R: Inside + ?Sized>(region: &R, cols: &mut Cols, tris: &[u32], extent: f64, again: bool) -> Option<Cut> {
    const OPEN: u8 = 0;
    const IN: u8 = 1;
    const LEAF: u8 = 2;
    let first = cols[0].len();
    let scale = scale_of(cols, extent);
    let mut h = region.values(cols);
    let mut made: Vec<Mix> = Vec::new();
    let bad: Vec<bool> = (0..first).map(|k| cols.iter().any(|c| !c[k].is_finite())).collect();
    let length = |cols: &Cols, a: u32, b: u32| cols.iter().map(|c| (c[a as usize] - c[b as usize]).powi(2)).sum::<f64>().sqrt();
    let longest = |cols: &Cols, t: &[u32; 3]| length(cols, t[0], t[1]).max(length(cols, t[1], t[2])).max(length(cols, t[2], t[0]));
    // 三角形・状態・細かさの基準（はじめから大きな三角形は、その 1/64 まで）
    let mut now: Vec<([u32; 3], u8, f64)> = tris
        .chunks_exact(3)
        .filter(|t| t.iter().all(|&v| !bad[v as usize]))
        .map(|t| {
            let t = [t[0], t[1], t[2]];
            (t, OPEN, scale.max(longest(cols, &t) / 64.0))
        })
        .collect();
    let mut dropped = 3 * now.len() != tris.len();
    loop {
        // 開いた三角形を決めるか、割る辺に印を付ける
        let mut wanted: Vec<(u32, u32)> = Vec::new();
        let mut probe: Vec<usize> = Vec::new();
        let mut kept = Vec::with_capacity(now.len());
        for (t, state, s) in now {
            let mut state = state;
            if state == OPEN {
                let (lo, hi) = region.range(&hull(cols, &t));
                if lo > 0.0 {
                    dropped = true;
                    continue;
                }
                if hi <= 0.0 {
                    state = IN;
                } else {
                    let size = longest(cols, &t);
                    let sides = t.iter().filter(|&&v| h[v as usize] <= 0.0).count();
                    if again && sides == 3 && size <= s / 24.0 {
                        state = IN;
                    } else if size > s / if sides % 3 == 0 { 96.0 } else { 48.0 } {
                        mark(cols, &t, size, &length, &mut wanted);
                    } else if sides % 3 != 0 && size > s / 512.0 {
                        probe.push(kept.len());
                    } else {
                        state = LEAF;
                    }
                }
            }
            kept.push((t, state, s));
        }
        now = kept;
        // 境目の通る三角形は、辺の中点で h が 1 次式に近ければ止める（弦と境目のずれが範囲の 2 × 10⁻⁴ 以下）
        if !probe.is_empty() {
            let mids: Cols = cols
                .iter()
                .map(|c| probe.iter().flat_map(|&i| { let t = now[i].0; [0, 1, 2].map(|e| 0.5 * (c[t[e] as usize] + c[t[(e + 1) % 3] as usize])) }).collect())
                .collect();
            let hm = region.values(&mids);
            for (n, &i) in probe.iter().enumerate() {
                let (t, _, s) = now[i];
                let v = t.map(|v| h[v as usize]);
                let off = (0..3).map(|e| (hm[3 * n + e] - 0.5 * (v[e] + v[(e + 1) % 3])).abs()).fold(0.0, f64::max);
                let slope = v[0].max(v[1]).max(v[2]) - v[0].min(v[1]).min(v[2]);
                let size = longest(cols, &t);
                if off * size <= 2e-4 * s * slope {
                    now[i].1 = LEAF;
                } else {
                    mark(cols, &t, size, &length, &mut wanted);
                }
            }
        }
        if wanted.is_empty() {
            break;
        }
        wanted.sort_unstable();
        wanted.dedup();
        let count = h.len();
        now = split_marked(cols, now, &wanted, &mut made, |t| t.0, |t, o| (t, o.1, o.2));
        let fresh: Cols = cols.iter().map(|c| c[count..].to_vec()).collect();
        h.extend(region.values(&fresh));
    }
    // 境目で切り直す
    let inside = |v: u32| h[v as usize] <= 0.0;
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for (t, state, _) in &now {
        if *state != IN {
            edges.extend((0..3).map(|e| (t[e], t[(e + 1) % 3])).filter(|&(a, b)| inside(a) != inside(b)).map(|(a, b)| (a.min(b), a.max(b))));
        }
    }
    edges.sort_unstable();
    edges.dedup();
    if edges.is_empty() && !dropped && now.iter().all(|(t, state, _)| *state == IN || inside(t[0])) {
        return None;
    }
    let side = |want: bool| -> (Cols, Vec<f64>) {
        let v: Vec<usize> = edges.iter().map(|&(a, b)| if inside(a) == want { a } else { b } as usize).collect();
        (cols.iter().map(|c| v.iter().map(|&v| c[v]).collect()).collect(), v.iter().map(|&v| h[v]).collect())
    };
    let ((qi, hi), (qo, ho)) = (side(true), side(false));
    let base = h.len();
    let mut cross: HashMap<(u32, u32), u32> = HashMap::with_capacity_and_hasher(edges.len(), Default::default());
    for (n, (&(a, b), s)) in edges.iter().zip(roots(region, &qi, &qo, &hi, &ho)).enumerate() {
        made.push(if inside(a) { (a, b, s) } else { (b, a, s) });
        cross.insert((a, b), (base + n) as u32);
        for (c, (p, q)) in cols.iter_mut().zip(qi.iter().zip(&qo)) {
            c.push(lerp(p[n], q[n], s));
        }
    }
    let mut out = Vec::with_capacity(3 * now.len());
    for (t, state, _) in &now {
        if *state == IN || t.iter().all(|&v| inside(v)) {
            out.extend_from_slice(t);
            continue;
        }
        let mut poly: Vec<u32> = Vec::with_capacity(4);
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            if inside(a) {
                poly.push(a);
            }
            if inside(a) != inside(b) {
                poly.push(cross[&(a.min(b), a.max(b))]);
            }
        }
        for i in 1..poly.len().saturating_sub(1) {
            out.extend_from_slice(&[poly[0], poly[i], poly[i + 1]]);
        }
    }
    Some(Cut { made, tris: out })
}

/// 印の付いた辺（番号の小さい順の組。重なり無し）の中点を足し、その辺を持つ三角形を割る（隣と点を分け合い、すき間を作らない）。
/// `verts` は三角形の頂点、`with` は割った三角形に元の印を付け直す
pub(crate) fn split_marked<T>(cols: &mut Cols, now: Vec<T>, wanted: &[(u32, u32)], made: &mut Vec<Mix>, verts: impl Fn(&T) -> [u32; 3], with: impl Fn([u32; 3], &T) -> T) -> Vec<T> {
    let length = |cols: &Cols, a: u32, b: u32| cols.iter().map(|c| (c[a as usize] - c[b as usize]).powi(2)).sum::<f64>().sqrt();
    let count = cols[0].len();
    let mut touched = vec![false; count];
    let mut middle: HashMap<(u32, u32), u32> = HashMap::with_capacity_and_hasher(wanted.len(), Default::default());
    for &(a, b) in wanted {
        (touched[a as usize], touched[b as usize]) = (true, true);
        middle.insert((a, b), (count + middle.len()) as u32);
        made.push((a, b, 0.5));
        for c in cols.iter_mut() {
            c.push(0.5 * (c[a as usize] + c[b as usize]));
        }
    }
    // 印の付いた辺を持つ三角形は、状態に関わらず割る（隣と点を分け合い、すき間を作らない）
    let mut next = Vec::with_capacity(now.len() + 2 * wanted.len());
    for old in now {
        let t = verts(&old);
        let mid = |e: usize| {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            if touched[a as usize] && touched[b as usize] { middle.get(&(a.min(b), a.max(b))).copied() } else { None }
        };
        let m = [mid(0), mid(1), mid(2)];
        let mut add = |t: [u32; 3]| next.push(with(t, &old));
        match m.iter().flatten().count() {
            0 => add(t),
            1 => {
                let e = m.iter().position(|v| v.is_some()).unwrap_or(0);
                let (a, b, c, x) = (t[e], t[(e + 1) % 3], t[(e + 2) % 3], m[e].unwrap_or(0));
                add([a, x, c]);
                add([x, b, c]);
            }
            2 => {
                // 印の無い辺の向かいの頂点 b の角を切り、残りの四角形を短いほうの対角線で分ける
                let e = (m.iter().position(|v| v.is_none()).unwrap_or(0) + 1) % 3;
                let (a, b, c) = (t[e], t[(e + 1) % 3], t[(e + 2) % 3]);
                let (x, y) = (m[e].unwrap_or(0), m[(e + 1) % 3].unwrap_or(0));
                add([x, b, y]);
                if length(cols, a, y) <= length(cols, x, c) {
                    add([a, x, y]);
                    add([a, y, c]);
                } else {
                    add([a, x, c]);
                    add([x, y, c]);
                }
            }
            _ => {
                let [x, y, z] = m.map(|v| v.unwrap_or(0));
                add([t[0], x, z]);
                add([x, t[1], y]);
                add([z, y, t[2]]);
                add([x, y, z]);
            }
        }
    }
    next
}

/// 割る辺: いちばん長い辺の半分より長い辺
fn mark(cols: &Cols, t: &[u32; 3], size: f64, length: &dyn Fn(&Cols, u32, u32) -> f64, wanted: &mut Vec<(u32, u32)>) {
    for e in 0..3 {
        let (a, b) = (t[e], t[(e + 1) % 3]);
        if length(cols, a, b) > 0.5 * size {
            wanted.push((a.min(b), a.max(b)));
        }
    }
}

// ---------------------------------------------------------------------------
// 計算エンジンの図形（NdShape）を切る
// ---------------------------------------------------------------------------

/// 範囲と、図形の点から世界の座標への 1 次式（使う座標の分だけ）
#[derive(Debug, Clone)]
pub struct Placed {
    region: Rc<Region>,
    rows: Vec<ViewRow>,
}

thread_local! {
    static REGION: RefCell<Option<Rc<Region>>> = const { RefCell::new(None) };
    /// 前に範囲を決めてから: 点の座標で切った（1）・切れない道を通った（2）
    static MARKS: Cell<u32> = const { Cell::new(0) };
    static STAMP: RefCell<String> = const { RefCell::new(String::new()) };
}

/// 表示範囲を決める（None なら無し）。依頼ごとに必ず呼ぶ
pub fn set_region(r: Option<Region>) {
    crate::clip_cap::forget_solids();
    MARKS.with(|m| m.set(0));
    REGION.with(|c| *c.borrow_mut() = r.map(Rc::new));
}

/// 今の範囲を、行の回転の後の座標（`row(k)` が k 番目の座標の 1 次式）に付けたもの（[`crate::equation::Space::view`] から呼ぶ）
pub(crate) fn placed(row: impl Fn(usize) -> ViewRow, rows: usize, dims: usize) -> Option<Placed> {
    let region = REGION.with(|c| c.borrow().clone())?;
    // 行の空間より先の座標は、いつも 0
    let rows = (0..region.coords).map(|k| if k < rows { row(k) } else { (0.0, vec![0.0; dims]) }).collect();
    Some(Placed { region, rows })
}

/// 今の範囲を見分ける文（途中まで作った図を、範囲が変わったら続けないため）
pub(crate) fn stamp() -> String {
    STAMP.with(|s| s.borrow().clone())
}

/// 今の範囲
pub(crate) fn current() -> Option<Rc<Region>> {
    REGION.with(|c| c.borrow().clone())
}

/// 図を作る所で範囲を入れたことを覚える（値の格子。[`crate::clip_volume`]）
pub(crate) fn note_cut() {
    MARKS.with(|m| m.set(m.get() | 1));
}

/// 点の座標で切れない道（外側の境界・像集合）を通ったことを覚える
pub(crate) fn note_missed() {
    if REGION.with(|c| c.borrow().is_some()) {
        MARKS.with(|m| m.set(m.get() | 2));
    }
}

/// n 次元の形を、[`View::region`] の内側だけにしたもの。切らなくてよいなら None（[`crate::mesh::project`] から呼ぶ。写す前の座標で切る）
pub(crate) fn clip(shape: &NdShape, view: &View, dom: Domain) -> Option<NdShape> {
    let Placed { region, rows } = view.region.as_ref()?;
    MARKS.with(|m| m.set(m.get() | 1));
    let d = shape.dims;
    let count = shape.points.len().checked_div(d).unwrap_or(0);
    if count == 0 {
        return None;
    }
    let mut cols: Cols = rows.iter().map(|(c0, cs)| shape.points.chunks_exact(d).map(|p| c0 + cs.iter().zip(p).filter(|(c, _)| **c != 0.0).map(|(c, x)| c * x).sum::<f64>()).collect()).collect();
    // 範囲の式に出ない座標が定義されない点も、点として扱わない
    for (k, p) in shape.points.chunks_exact(d).enumerate() {
        if p.iter().any(|v| !v.is_finite()) {
            cols[0][k] = f64::NAN;
        }
    }
    let extent = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(0.0, f64::max);
    let colored = shape.complex.len() == 3 * count;
    let Some((m, grid)) = &shape.grid else {
        let line = cut_line(&**region, &cols, extent)?;
        return Some(NdShape {
            points: mix_line(&shape.points, d, &line),
            complex: if colored { mix_line(&shape.complex, 3, &line) } else { Vec::new() },
            grid: None,
            tris: None,
            apparent: None,
            ..*shape
        });
    };
    let (base, tris) = match &shape.tris {
        Some((base, t)) => (*base, std::borrow::Cow::Borrowed(t)),
        None => (count, std::borrow::Cow::Owned(crate::mesh::grid_tris(*m, count))),
    };
    if shape.solid && shape.tris.is_none() {
        crate::clip_cap::note_solid(shape, view, rows, &tris, *m, dom);
    }
    let cut = cut_triangles(&**region, &mut cols, &tris, extent, false)?;
    let mut points = shape.points.clone();
    let mut complex = shape.complex.clone();
    let gd = if shape.solid { 3 } else { 2 };
    let mut grid: Vec<f32> = grid.chunks_exact(gd).flat_map(|g| [g[0], g[1]]).collect();
    mix_vertices(&mut points, d, &cut.made);
    mix_vertices(&mut grid, 2, &cut.made);
    if colored {
        mix_vertices(&mut complex, 3, &cut.made);
    }
    Some(NdShape { points, complex, grid: Some((*m, grid)), solid: false, tris: Some((base, cut.tris)), apparent: None, ..*shape })
}

/// 写像の元の側の点を、写した先の世界の座標で調べる（像集合の図。元の図の頂点の置き方に関わらず、境目を元の側の根で求める）
struct Mapped<'a> {
    placed: &'a Placed,
    dims: usize,
    arity: usize,
    map: &'a dyn Fn(&[f32]) -> Vec<f64>,
    /// 元の側の箱での、写した先の成分の範囲（分からなければ None）
    boxes: &'a dyn Fn(&[Interval]) -> Option<Vec<Interval>>,
}

impl Placed {
    /// 図形の点（`arity` 個ずつ。残りの座標は 0）の h
    fn values(&self, points: &[f64], arity: usize) -> Vec<f64> {
        let cols: Cols = self
            .rows
            .iter()
            .map(|(c0, cs)| points.chunks_exact(arity).map(|p| if p.iter().all(|v| v.is_finite()) { c0 + cs.iter().zip(p).filter(|(c, _)| **c != 0.0).map(|(c, x)| c * x).sum::<f64>() } else { f64::NAN }).collect())
            .collect();
        let bad: Vec<bool> = points.chunks_exact(arity).map(|p| p.iter().any(|v| !v.is_finite())).collect();
        self.region.values(&cols).into_iter().zip(bad).map(|(h, bad)| if bad { f64::INFINITY } else { h }).collect()
    }
}

impl Inside for Mapped<'_> {
    fn values(&self, cols: &[Vec<f64>]) -> Vec<f64> {
        let pts: Vec<f32> = (0..cols[0].len()).flat_map(|k| [0, 1, 2].map(|a| cols[a][k] as f32)).collect();
        if pts.is_empty() { Vec::new() } else { self.placed.values(&(self.map)(&pts), self.arity) }
    }
    fn range(&self, b: &[Interval]) -> (f64, f64) {
        let Some(p) = (self.boxes)(b) else { return (f64::NEG_INFINITY, f64::INFINITY) };
        let full = |k: usize| p.get(k).copied().unwrap_or(Interval::point(0.0));
        let rows: Vec<Interval> = self
            .placed
            .rows
            .iter()
            .map(|(c0, cs)| {
                let (mut lo, mut hi) = (*c0, *c0);
                for (k, &c) in cs.iter().enumerate().take(self.dims).filter(|(_, c)| **c != 0.0) {
                    let i = full(k);
                    (lo, hi) = (lo + if c > 0.0 { c * i.lo } else { c * i.hi }, hi + if c > 0.0 { c * i.hi } else { c * i.lo });
                }
                let e = 1e-6 * (lo.abs() + hi.abs());
                Interval::new(lo - e, hi + e)
            })
            .collect();
        self.placed.region.range(&rows)
    }
}

/// 像集合の、元の側の図 `m`（線なら `curve`）を、写した先が範囲に入る所だけにする
pub(crate) fn clip_source(m: &mut crate::mesh::Mesh, curve: bool, view: &View, dims: usize, arity: usize, map: &dyn Fn(&[f32]) -> Vec<f64>, boxes: &dyn Fn(&[Interval]) -> Option<Vec<Interval>>) {
    let Some(placed) = view.region.as_ref() else { return };
    note_cut();
    let inside = Mapped { placed, dims, arity, map, boxes };
    let n = m.positions.len() / 3;
    let mut cols: Cols = (0..3).map(|a| m.positions.iter().skip(a).step_by(3).map(|v| *v as f64).collect()).collect();
    let wide = |v: &[f32]| if n > 0 && !v.is_empty() && v.len() % n == 0 { v.len() / n } else { 0 };
    if curve {
        let Some(line) = cut_line(&inside, &cols, 0.0) else { return };
        for v in [&mut m.positions, &mut m.normals, &mut m.grid_coords, &mut m.complex] {
            let w = wide(v);
            if w > 0 {
                *v = mix_line(v, w, &line);
            }
        }
        return;
    }
    let Some(cut) = cut_triangles(&inside, &mut cols, &m.indices, 0.0, false) else { return };
    for v in [&mut m.positions, &mut m.normals, &mut m.grid_coords, &mut m.complex] {
        let w = wide(v);
        if w > 0 {
            mix_vertices(v, w, &cut.made);
        }
    }
    m.indices = cut.tris;
    m.lod.clear();
    m.lod_mesh = None;
}

/// 写した点（`arity` 個ずつ）が、範囲の外か（面・線の縁は丸めの分だけ許す）。範囲が無ければ空
pub(crate) fn mapped_outside(view: &View, points: &[f64], arity: usize) -> Vec<bool> {
    let Some(placed) = view.region.as_ref() else { return Vec::new() };
    note_cut();
    placed.region.tol.set([ROUNDED[0] * 10.0; 2]);
    let h = placed.values(points, arity);
    placed.region.tol.set(EXACT);
    h.into_iter().map(|h| h > 0.0).collect()
}

trait Mixed: Copy {
    fn mix(a: Self, b: Self, t: f64) -> Self;
}
impl Mixed for f64 {
    fn mix(a: f64, b: f64, t: f64) -> f64 {
        if t.is_nan() { t } else { lerp(a, b, t) }
    }
}
impl Mixed for f32 {
    fn mix(a: f32, b: f32, t: f64) -> f32 {
        <f64 as Mixed>::mix(a as f64, b as f64, t) as f32
    }
}

/// 点ごとの値（幅 `wide`）の後ろに、足した頂点の値を続ける
fn mix_vertices<T: Mixed>(data: &mut Vec<T>, wide: usize, made: &[Mix]) {
    for &(a, b, t) in made {
        for c in 0..wide {
            data.push(T::mix(data[a as usize * wide + c], data[b as usize * wide + c], t));
        }
    }
}

/// 切った線の、点ごとの値（幅 `wide`）
fn mix_line<T: Mixed>(data: &[T], wide: usize, line: &[Mix]) -> Vec<T> {
    line.iter().flat_map(|&(a, b, t)| (0..wide).map(move |c| T::mix(data[a as usize * wide + c], data[b as usize * wide + c], t))).collect()
}

// ---------------------------------------------------------------------------
// 範囲を含む小さい箱と、境目の枠
// ---------------------------------------------------------------------------

/// 詰めた箱
#[derive(Debug, Clone, PartialEq)]
pub struct TightBox {
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
    /// 余りが元の幅の 1/400 以下まで詰められたか（false でも、範囲を含むことは確か）
    pub tight: bool,
}

/// 端に近い順に取り出す箱（同じ近さなら、細かい箱から: 端の箱を 1 つ、早く最後まで調べる）
struct Near(f64, f64, Vec<Interval>);
impl PartialEq for Near {
    fn eq(&self, o: &Near) -> bool {
        self.cmp(o).is_eq()
    }
}
impl Eq for Near {}
impl PartialOrd for Near {
    fn partial_cmp(&self, o: &Near) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Near {
    fn cmp(&self, o: &Near) -> std::cmp::Ordering {
        o.0.total_cmp(&self.0).then(o.1.total_cmp(&self.1))
    }
}

impl Region {
    /// 直方体 [lo, hi] の中の範囲を、必ず含む小さい箱。区間で「範囲が無い」と言い切れたときだけ None。
    /// 面ごとに、端に近い箱から順に「外」と確かめて進める。途中でやめても、そこまでの端は正しい（詰め方が足りないだけ）
    pub fn tight_box(&self, lo: &[f64], hi: &[f64]) -> Option<TightBox> {
        const TRIES: usize = 60_000;
        let n = lo.len();
        let mut b: Vec<Interval> = lo.iter().zip(hi).map(|(&a, &b)| Interval::new(a, b)).collect();
        let mut tight = true;
        // 範囲が直方体よりずっと小さいときは、詰めた箱からもう一度
        for _ in 0..6 {
            let full: Vec<f64> = b.iter().map(|i| i.hi - i.lo).collect();
            for k in (0..n).filter(|&k| full[k] > 0.0) {
                for upper in [false, true] {
                    let key = |b: &[Interval]| if upper { -b[k].hi } else { b[k].lo };
                    let mut heap = BinaryHeap::from([Near(key(&b), 1.0, b.clone())]);
                    let mut end = None;
                    for tries in 0.. {
                        let Some(Near(at, size, c)) = heap.pop() else { break };
                        if self.range(&c).0 > 0.0 {
                            continue;
                        }
                        // 座標 k の幅は 1/400 まで、ほかは 1/200 まで（それより細かくしても外と言えないなら、端とみなす）。k から先に割る
                        let split = (0..n)
                            .filter(|&j| full[j] > 0.0)
                            .map(|j| (j, (c[j].hi - c[j].lo) / full[j] * if j == k { 400.0 } else { 200.0 }))
                            .filter(|s| s.1 > 1.0)
                            .max_by(|a, b| (a.1 * if a.0 == k { 8.0 } else { 1.0 }).total_cmp(&(b.1 * if b.0 == k { 8.0 } else { 1.0 })));
                        let Some((j, _)) = split.filter(|_| tries < TRIES) else {
                            tight &= tries < TRIES;
                            end = Some(at);
                            break;
                        };
                        let m = 0.5 * (c[j].lo + c[j].hi);
                        let (mut left, mut right) = (c.clone(), c);
                        left[j].hi = m;
                        right[j].lo = m;
                        heap.push(Near(key(&left), 0.5 * size, left));
                        heap.push(Near(key(&right), 0.5 * size, right));
                    }
                    let end = end?;
                    if upper {
                        b[k].hi = -end;
                    } else {
                        b[k].lo = end;
                    }
                }
            }
            if (0..n).all(|k| b[k].hi - b[k].lo >= 0.8 * full[k]) {
                break;
            }
        }
        if b.iter().all(|i| i.lo == i.hi) && self.range(&b).0 > 0.0 {
            return None;
        }
        Some(TightBox { lo: b.iter().map(|i| i.lo).collect(), hi: b.iter().map(|i| i.hi).collect(), tight })
    }

    /// 範囲（直方体 [lo, hi] の中）の境目の枠: 座標平面に平行な切り口の線（線分ごとに両端の点。点は `lo.len()` 個の座標）。
    /// 切り口は、詰めた箱の真ん中を通るもの（範囲に当たらなければ、真ん中から 1/4 ずらしたもの）と、範囲が直方体に届いている面。
    /// 全部の境目ではなく、形が分かるための代表の線
    pub fn frame(&self, lo: &[f64], hi: &[f64]) -> Vec<f64> {
        let n = lo.len();
        let Some(t) = self.tight_box(lo, hi) else { return Vec::new() };
        let wide: Vec<usize> = (0..n).filter(|&k| t.hi[k] > t.lo[k]).collect();
        let home: Vec<f64> = (0..n).map(|k| 0.5 * (t.lo[k] + t.hi[k])).collect();
        let mut out = Vec::new();
        for (x, &i) in wide.iter().enumerate() {
            for &j in &wide[x + 1..] {
                let rest: Vec<usize> = wide.iter().copied().filter(|&k| k != i && k != j).collect();
                let mut lines = self.slice_lines(&t, (lo, hi), &home, i, j);
                if lines.is_empty() {
                    // 1 つの座標をずらし、それでも無ければ、残りの全部の座標をずらす
                    let shift = |k: usize, s: f64| 0.25 * s * (t.hi[k] - t.lo[k]);
                    for &k in &rest {
                        for s in [-1.0, 1.0] {
                            let mut at = home.clone();
                            at[k] += shift(k, s);
                            lines.extend(self.slice_lines(&t, (lo, hi), &at, i, j));
                        }
                    }
                    if lines.is_empty() && rest.len() > 1 {
                        for c in 0..1usize << rest.len() {
                            let mut at = home.clone();
                            rest.iter().enumerate().for_each(|(b, &k)| at[k] += shift(k, if c >> b & 1 == 1 { 1.0 } else { -1.0 }));
                            lines.extend(self.slice_lines(&t, (lo, hi), &at, i, j));
                        }
                    }
                }
                out.append(&mut lines);
                for &k in &rest {
                    for (end, touches) in [(lo[k], t.lo[k] == lo[k]), (hi[k], t.hi[k] == hi[k])] {
                        if touches {
                            let mut at = home.clone();
                            at[k] = end;
                            out.append(&mut self.slice_lines(&t, (lo, hi), &at, i, j));
                        }
                    }
                }
            }
        }
        out
    }

    /// 点 `at` を通る、座標 i, j の平面での境目の線（箱 `t` の中）と、直方体の端に届いている所の線
    fn slice_lines(&self, t: &TightBox, (lo, hi): (&[f64], &[f64]), at: &[f64], i: usize, j: usize) -> Vec<f64> {
        const DEPTH: u32 = 7;
        let mut leaves: Vec<[f64; 4]> = Vec::new();
        let mut stack = vec![([t.lo[i], t.hi[i], t.lo[j], t.hi[j]], 0)];
        while let Some((c, depth)) = stack.pop() {
            let mut b: Vec<Interval> = at.iter().map(|&v| Interval::point(v)).collect();
            (b[i], b[j]) = (Interval::new(c[0], c[1]), Interval::new(c[2], c[3]));
            let (l, h) = self.range(&b);
            if l > 0.0 || h <= 0.0 {
                continue;
            }
            if depth == DEPTH {
                leaves.push(c);
                continue;
            }
            let (x, y) = (0.5 * (c[0] + c[1]), 0.5 * (c[2] + c[3]));
            for q in [[c[0], x, c[2], y], [x, c[1], c[2], y], [c[0], x, y, c[3]], [x, c[1], y, c[3]]] {
                stack.push((q, depth + 1));
            }
        }
        let point = |p: [f64; 2], k: usize| if k == i { p[0] } else if k == j { p[1] } else { at.get(k).copied().unwrap_or(0.0) };
        let columns = |ps: &[[f64; 2]]| -> Cols { (0..self.coords).map(|k| ps.iter().map(|&p| point(p, k)).collect()).collect() };
        // マスの 4 隅（回る順）と真ん中
        let corners = |c: &[f64; 4]| [[c[0], c[2]], [c[1], c[2]], [c[1], c[3]], [c[0], c[3]], [0.5 * (c[0] + c[1]), 0.5 * (c[2] + c[3])]];
        let all: Vec<[f64; 2]> = leaves.iter().flat_map(corners).collect();
        let mut ends: Vec<([f64; 2], [f64; 2])> = Vec::new(); // 内側と外側
        let mut found: Vec<(f64, f64)> = Vec::new();
        if !all.is_empty() {
            for v in self.values(&columns(&all)).chunks_exact(5).zip(all.chunks_exact(5)) {
                let (h, p) = v;
                let cross: Vec<usize> = (0..4).filter(|&e| (h[e] <= 0.0) != (h[(e + 1) % 4] <= 0.0)).collect();
                // 4 つの辺と交わるときは、真ん中と同じ側の隅がつながる
                let order: Vec<usize> = if cross.len() == 4 && (h[4] <= 0.0) == (h[0] <= 0.0) { vec![0, 1, 2, 3] } else if cross.len() == 4 { vec![3, 0, 1, 2] } else { cross };
                for e in order {
                    let (a, b) = (e, (e + 1) % 4);
                    let (a, b) = if h[a] <= 0.0 { (a, b) } else { (b, a) };
                    ends.push((p[a], p[b]));
                    found.push((h[a], h[b]));
                }
            }
        }
        let mut out = Vec::new();
        let mut push = |p: [f64; 2]| out.extend((0..at.len()).map(|k| point(p, k)));
        if !ends.is_empty() {
            let (a, b): (Vec<_>, Vec<_>) = ends.iter().copied().unzip();
            let (ha, hb): (Vec<_>, Vec<_>) = found.into_iter().unzip();
            for ((a, b), s) in ends.iter().zip(roots(self, &columns(&a), &columns(&b), &ha, &hb)) {
                push([lerp(a[0], b[0], s), lerp(a[1], b[1], s)]);
            }
        }
        // 直方体の端に届いている辺: その上の内側の部分
        for (k, side) in [(i, 0), (i, 1), (j, 0), (j, 1)] {
            let (own, limit) = if side == 0 { (t.lo[k], lo[k]) } else { (t.hi[k], hi[k]) };
            if own != limit {
                continue;
            }
            let (from, to) = if k == i { ([own, t.lo[j]], [own, t.hi[j]]) } else { ([t.lo[i], own], [t.hi[i], own]) };
            let whole = vec![(0, 0, 0.0), (1, 1, 0.0)];
            let line = cut_line(self, &columns(&[from, to]), 0.0).unwrap_or(whole);
            for w in line.windows(2).filter(|w| !w[0].2.is_nan() && !w[1].2.is_nan()) {
                for &(a, b, s) in w {
                    let (a, b) = (if a == 0 { from } else { to }, if b == 0 { from } else { to });
                    push([lerp(a[0], b[0], s), lerp(a[1], b[1], s)]);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// 画面との口
// ---------------------------------------------------------------------------

/// 表示範囲の式を決める（空なら無し）。[`crate::nd_world`] と同じく依頼ごとに呼ぶ。`definitions` はほかの行の定義、
/// パラメータは [`crate::plot`] と同じ形。戻り値は使ったパラメータの名前（コンマ区切り）
#[wasm_bindgen]
pub fn clip_region_set(text: &str, definitions: &str, param_names: &str, param_values: &[f64]) -> Result<String, JsError> {
    read_region(text, definitions, param_names, param_values).map_err(|e| JsError::new(&e))
}

/// [`clip_region_set`] の中身（テストからも呼ぶ）
pub fn read_region(text: &str, definitions: &str, param_names: &str, param_values: &[f64]) -> Result<String, String> {
    set_region(None);
    STAMP.with(|s| s.borrow_mut().clear());
    if text.trim().is_empty() {
        return Ok(String::new());
    }
    let names: Vec<&str> = param_names.split(',').filter(|s| !s.is_empty()).collect();
    if param_values.len() != 2 * names.len() {
        return Err("内部エラー: 名前と値の数が合っていません".into());
    }
    let params: Params = names.iter().zip(param_values.chunks_exact(2)).map(|(n, v)| (n.to_string(), num_complex::Complex64::new(v[0], v[1]))).collect();
    let mut rows = [text.to_string()];
    let needed = crate::needed_rows::kept(definitions, &rows);
    let _defs = crate::generic::install(needed.as_deref().unwrap_or(definitions), &mut rows, &params)?;
    let region = Region::parse(&rows[0], &params)?;
    let used = region.used_params.join(",");
    STAMP.with(|s| *s.borrow_mut() = format!("{text}|{definitions}|{param_names}|{param_values:?}"));
    set_region(Some(region));
    Ok(used)
}

/// 前に [`clip_region_set`] を呼んでから、図形を点の座標で切ったか（1）・切れない道（外側の境界・像集合）を通ったか（2）の和
#[wasm_bindgen]
pub fn clip_region_marks() -> u32 {
    MARKS.with(|m| m.get())
}

/// 今の範囲の式が使う座標の番号
#[wasm_bindgen]
pub fn clip_region_coords() -> Vec<u32> {
    REGION.with(|c| c.borrow().as_ref().map_or(Vec::new(), |r| r.used_coords.iter().map(|&k| k as u32).collect()))
}

/// 切った結果。足した点 k は、元の点（または先に足した点）a[k]・b[k] を t[k] : 1 − t[k] に内分したもの（線では、t が NaN なら切れ目で、
/// 点の列の全部。面では、元の頂点の後ろに続く頂点）
#[wasm_bindgen]
pub struct RegionCut {
    a: Vec<u32>,
    b: Vec<u32>,
    t: Vec<f64>,
    tris: Vec<u32>,
}

#[wasm_bindgen]
impl RegionCut {
    pub fn a(&self) -> Vec<u32> {
        self.a.clone()
    }
    pub fn b(&self) -> Vec<u32> {
        self.b.clone()
    }
    pub fn t(&self) -> Vec<f64> {
        self.t.clone()
    }
    pub fn tris(&self) -> Vec<u32> {
        self.tris.clone()
    }
}

/// 断面として計算した図（画面の 3 座標の点。画面側で世界に置くもの）を、今の範囲で切る。`indices` が空なら折れ線（`dots` なら、ばらばらの点）。
/// `offset` は頂点の基準点、`transform` は画面側で掛ける行の回転（3 × 4。無ければ空）、`axes` は画面の 3 座標の番号、
/// `slice` は座標ごとの断面の値、`extent` は表示範囲の広がり。全部が内側なら undefined
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn clip_region_cut(positions: &[f32], indices: &[u32], dots: bool, offset: &[f64], transform: &[f64], axes: &[u32], slice: &[f64], extent: f64) -> Option<RegionCut> {
    let region = REGION.with(|c| c.borrow().clone())?;
    let count = positions.len() / 3;
    if count == 0 || axes.len() != 3 {
        return None;
    }
    // 計算エンジンが一度切った図の境目の頂点は、f32 の丸めで外に出ていても残す（切り直すと、細い三角形が欠ける）
    let again = MARKS.with(|m| m.get()) & 1 == 1;
    region.tol.set(if again { [ROUNDED[0]; 2] } else { ROUNDED });
    let shown = |p: &[f32], a: usize| {
        let q = [0, 1, 2].map(|k| p[k] as f64 + offset.get(k).copied().unwrap_or(0.0));
        if transform.len() == 12 { transform[4 * a] * q[0] + transform[4 * a + 1] * q[1] + transform[4 * a + 2] * q[2] + transform[4 * a + 3] } else { q[a] }
    };
    let mut cols: Cols = (0..region.coords)
        .map(|k| match axes.iter().position(|&a| a as usize == k) {
            Some(a) => positions.chunks_exact(3).map(|p| shown(p, a)).collect(),
            None => vec![slice.get(k).copied().unwrap_or(0.0); count],
        })
        .collect();
    for (k, p) in positions.chunks_exact(3).enumerate() {
        if p.iter().any(|v| !v.is_finite()) {
            cols[0][k] = f64::NAN;
        }
    }
    let cut = if !indices.is_empty() {
        cut_triangles(&*region, &mut cols, indices, extent, again).map(|cut| (cut.made, cut.tris))
    } else if dots {
        let h = region.values(&cols);
        let kept: Vec<Mix> = (0..count).filter(|&k| h[k] <= 0.0 && cols[0][k].is_finite()).map(|k| (k as u32, k as u32, 0.0)).collect();
        (kept.len() < count).then(|| (kept, Vec::new()))
    } else {
        cut_line(&*region, &cols, extent).map(|line| (line, Vec::new()))
    };
    region.tol.set(EXACT);
    let (made, tris) = cut?;
    Some(RegionCut { a: made.iter().map(|m| m.0).collect(), b: made.iter().map(|m| m.1).collect(), t: made.iter().map(|m| m.2).collect(), tris })
}

/// 直方体 [lo, hi] の中の範囲を必ず含む箱 [下…, 上…, 十分に詰められたか]。範囲が無いと言い切れたら空
#[wasm_bindgen]
pub fn clip_region_box(lo: &[f64], hi: &[f64]) -> Vec<f64> {
    let b = REGION.with(|c| c.borrow().clone()).and_then(|r| r.tight_box(lo, hi));
    b.map_or(Vec::new(), |b| [b.lo, b.hi, vec![b.tight as u8 as f64]].concat())
}

/// 範囲の境目の枠の線分（[`Region::frame`]。点は座標 `lo.len()` 個ずつ、線分は 2 点ずつ）
#[wasm_bindgen]
pub fn clip_region_frame(lo: &[f64], hi: &[f64]) -> Vec<f64> {
    REGION.with(|c| c.borrow().clone()).map_or(Vec::new(), |r| r.frame(lo, hi))
}

// ---------------------------------------------------------------------------
// 外枠（範囲を、中に全部が入っている入れ物として見せる）
// ---------------------------------------------------------------------------

impl Region {
    /// ばらばらの線分（点は座標 `n` 個ずつ、線分は 2 点ずつ）の、内側の部分。同じ形で返す（格子・軸を範囲の中だけにする）
    pub fn segments(&self, points: &[f64], n: usize) -> Vec<f64> {
        let m = n.max(self.coords);
        let mut cols: Cols = vec![Vec::with_capacity(points.len() / n * 3 / 2); m];
        for s in points.chunks_exact(2 * n) {
            for (k, c) in cols.iter_mut().enumerate() {
                let at = |e: usize| if k < n { s[e * n + k] } else { 0.0 };
                c.extend([at(0), at(1), f64::NAN]);
            }
        }
        if cols[0].is_empty() {
            return Vec::new();
        }
        let Some(cut) = cut_line(self, &cols, 0.0) else { return points.to_vec() };
        let point = |&(a, b, t): &Mix| -> Vec<f64> { (0..n).map(|k| lerp(cols[k][a as usize], cols[k][b as usize], t)).collect() };
        let mut out = Vec::new();
        for w in cut.windows(2) {
            if !w[0].2.is_nan() && !w[1].2.is_nan() {
                out.extend(point(&w[0]));
                out.extend(point(&w[1]));
            }
        }
        out
    }

    /// 直方体 [lo, hi] の中の範囲を包む閉じた面（座標 `axes` の 3 つの空間で。ほかの座標は `lo` の値）。頂点（3 個ずつ）と三角形。
    /// 範囲が直方体に届いている所は、直方体の面でふたをする。見せるための面で、`cells` 分割より細かい形は落ちることがある
    pub fn shell(&self, lo: &[f64], hi: &[f64], axes: [usize; 3], cells: usize) -> (Vec<f64>, Vec<u32>) {
        let none = (Vec::new(), Vec::new());
        let Some(t) = self.tight_box(lo, hi) else { return none };
        let value = |p: &[[f64; 3]]| -> Vec<f64> {
            let cols: Cols = (0..lo.len().max(self.coords))
                .map(|k| match axes.iter().position(|&a| a == k) {
                    Some(i) => p.iter().map(|q| q[i]).collect(),
                    None => vec![lo.get(k).copied().unwrap_or(0.0); p.len()],
                })
                .collect();
            let mut h = self.values(&cols);
            for (h, q) in h.iter_mut().zip(p) {
                for i in 0..3 {
                    *h = h.max(lo[axes[i]] - q[i]).max(q[i] - hi[axes[i]]);
                }
            }
            h
        };
        level_surface(&value, axes.map(|a| t.lo[a]), axes.map(|a| t.hi[a]), cells)
    }
}

/// 値が 0 以下の所を包む閉じた面を、[lo, hi] を少しはみ出す `cells` 分割の格子で作る（頂点 3 個ずつと三角形。頂点は二分法で境目に寄せる）
pub(crate) fn level_surface(value: &dyn Fn(&[[f64; 3]]) -> Vec<f64>, lo: [f64; 3], hi: [f64; 3], cells: usize) -> (Vec<f64>, Vec<u32>) {
    let size = std::array::from_fn::<f64, 3, _>(|a| hi[a] - lo[a]);
    let step = size.iter().fold(0.0f64, |a, &b| a.max(b)) / cells as f64;
    if !(step > 0.0) {
        return (Vec::new(), Vec::new());
    }
    // 平らな面が格子の点にちょうど乗らないように、箱の外側へ半端にはみ出させる
    let count = size.map(|s| (s / step).ceil() as usize + 3);
    let from: [f64; 3] = std::array::from_fn(|i| 0.5 * (lo[i] + hi[i]) - 0.5 * step * (count[i] - 1) as f64 + 0.137 * step);
    let id = |c: [usize; 3]| c[0] + count[0] * (c[1] + count[1] * c[2]);
    let mut points = Vec::with_capacity(count.iter().product());
    for k in 0..count[2] {
        for j in 0..count[1] {
            for i in 0..count[0] {
                let c = [i, j, k];
                points.push(std::array::from_fn(|a| from[a] + step * c[a] as f64));
            }
        }
    }
    let h = value(&points);
    // 立方体を、向かい合う頂点を結ぶ 6 つの四面体に分ける（隣の立方体と面の分け方がそろう）
    const PATHS: [[usize; 2]; 6] = [[1, 3], [3, 2], [2, 6], [6, 4], [4, 5], [5, 1]];
    let mut index: HashMap<(usize, usize), u32> = HashMap::default();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    let mut tris: Vec<u32> = Vec::new();
    for k in 0..count[2] - 1 {
        for j in 0..count[1] - 1 {
            for i in 0..count[0] - 1 {
                let v: [usize; 8] = std::array::from_fn(|c| id([i + (c & 1), j + (c >> 1 & 1), k + (c >> 2 & 1)]));
                if v.iter().all(|&p| h[p] <= 0.0) || v.iter().all(|&p| h[p] > 0.0) {
                    continue;
                }
                for [a, b] in PATHS {
                    let (inside, outside): (Vec<usize>, Vec<usize>) = [v[0], v[a], v[b], v[7]].into_iter().partition(|&p| h[p] <= 0.0);
                    let mut on = |p: usize, q: usize| {
                        *index.entry((p, q)).or_insert_with(|| {
                            edges.push((p, q));
                            edges.len() as u32 - 1
                        })
                    };
                    match (&inside[..], &outside[..]) {
                        (&[p], &[x, y, z]) => tris.extend([on(p, x), on(p, y), on(p, z)]),
                        (&[x, y, z], &[p]) => tris.extend([on(x, p), on(y, p), on(z, p)]),
                        (&[p, q], &[x, y]) => {
                            let e = [on(p, x), on(p, y), on(q, y), on(q, x)];
                            tris.extend([e[0], e[1], e[2], e[0], e[2], e[3]]);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    let mut span: Vec<(f64, f64)> = vec![(0.0, 1.0); edges.len()];
    let mix = |&(p, q): &(usize, usize), t: f64| -> [f64; 3] { std::array::from_fn(|a| lerp(points[p][a], points[q][a], t)) };
    for _ in 0..14 {
        if edges.is_empty() {
            break;
        }
        let at: Vec<[f64; 3]> = edges.iter().zip(&span).map(|(e, s)| mix(e, 0.5 * (s.0 + s.1))).collect();
        for (s, h) in span.iter_mut().zip(value(&at)) {
            let m = 0.5 * (s.0 + s.1);
            if h <= 0.0 { s.0 = m } else { s.1 = m }
        }
    }
    // 面の向き: 内側から外側へ
    for t in tris.chunks_exact_mut(3) {
        let p = [t[0], t[1], t[2]].map(|v| mix(&edges[v as usize], span[v as usize].0));
        let (u, w) = ([0, 1, 2].map(|a| p[1][a] - p[0][a]), [0, 1, 2].map(|a| p[2][a] - p[0][a]));
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        let (a, b) = edges[t[0] as usize];
        if (0..3).map(|k| n[k] * (points[b][k] - points[a][k])).sum::<f64>() < 0.0 {
            t.swap(1, 2);
        }
    }
    (edges.iter().zip(&span).flat_map(|(e, s)| mix(e, s.0)).collect(), tris)
}

/// 線分の、範囲の内側の部分（[`Region::segments`]）。範囲が無ければそのまま
#[wasm_bindgen]
pub fn clip_region_segments(points: &[f64], size: usize) -> Vec<f64> {
    REGION.with(|c| c.borrow().clone()).map_or_else(|| points.to_vec(), |r| r.segments(points, size))
}

/// 範囲を包む面（[`crate::clip_cap::shell`]。面ごとに作るので、角・箱の端がぎざぎざにならない）。頂点の数・頂点（3 個ずつ）・三角形の順に並べる
#[wasm_bindgen]
pub fn clip_region_shell(lo: &[f64], hi: &[f64], axes: &[u32]) -> Vec<f64> {
    let (Some(r), &[x, y, z]) = (REGION.with(|c| c.borrow().clone()), axes) else { return Vec::new() };
    let axes = [x as usize, y as usize, z as usize];
    let end = |e: &[f64]| axes.map(|a| e.get(a).copied().unwrap_or(0.0));
    let c = crate::clip_cap::shell(&r, &crate::clip_cap::Place { axes, slice: lo.to_vec() }, end(lo), end(hi));
    let mut out = vec![(c.positions.len() / 3) as f64];
    out.extend(&c.positions);
    out.extend(c.tris.iter().map(|&t| t as f64));
    out
}
