//! 多価関数を経路に沿って続ける（`docs/plan-locus-complex-integral.md` の Z5）。
//!
//! 被積分関数に $\sqrt{\ }$・$\log$・有理数でない累乗などの多価の関数があると、主値で計算した値は枝の切れ目（負の実軸など）で飛ぶ。
//! 複素積分では、経路に沿って値を続けた関数（解析接続）を積分する: $\oint_{\lvert z\rvert=1}\sqrt z\,dz = -\frac43$（1 周で別の枝に移る）。
//!
//! 作り方（文書 1 の R5 の申し送りのとおり）:
//!
//! 1. 被積分関数の z を $x + iy$ に置き換えて [`crate::branch::enumerate`] で全部の枝の集合を作る（範囲は経路を囲む四角）。
//!    枝が 1 つ（一価）か、枝を作れない（座標を使う・規則の無い関数が多価の関数とつながる）なら、今までの道（[`along`] が `Ok(None)`）
//! 2. 経路を長さで [`POINTS`] 点（片ごとに t で等分）に取り、出発点の主値（枝 0）から続けた値の表を作る（全部の枝をまとめて計算し、
//!    となりの点へは R5 の [`crate::branch::follow`] の 1 歩と同じ決め方で進む。1 歩で決まらない区間だけ follow で詰める）。
//!    経路が分岐点・値の定義されない点の上を通ると止まるので、誤り（文書 6 の 2.4。[`Failure`] に止まった所）。
//!    始めの点・終わりの点が分岐点（$\int_0^{1+i}\sqrt z\,dz$）なら、その点を除いて続ける（端は積分できる。出発は 2 つ目の点の主値）
//! 3. 続けた値が主値とすべての点で同じ（枝の切れ目を通らない）なら、今までの道（`crossed` が false。結果は今と同じ）
//! 4. 違えば、積分の点の値は、表の近い点の続けた値から 1 歩で続けた値（[`Continued::integrand`]）。適応型の求積
//!    （`expand.rs` の `complex_closed` と同じ道。Z2 の近くの特異点の区間分け・誤りの文言もそのまま）に渡す。
//!    計画の土台の「点の値の表から和を作る」ではなく、表は続ける道しるべにして、求積の点ごとに枝を選ぶ（端の分岐点・近くの極も、今の精度のまま）。
//!    値の動きが小さい区間（ほとんど全部）の点は、両端の点の枝の式 1 つで計算する（速さ。全部の枝を計算するのは分岐点の近く・端の区間だけ）
//!
//! 表の 2 つの点のあいだは、[`crate::branch::follow`] では弦（線分）として続けるので、弦と経路（弧）のあいだに分岐点があると、違う側を回った値になる。
//! それを見つけるため、区間ごとに弧の真ん中の点の値を、両端の点から続けて比べる（違えば「分岐点のすぐ近く」の誤り）

use super::{Contour, Traced};
use crate::branch::follow::{finite, nearest, STEP};
use crate::branch::{self, Branches, StopWhy, ValueSet};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::cell::Cell;

/// 続けた値の表の点の数（経路全体。片ごとに長さの割合で、[`MIN_PER_PIECE`] 区間以上）
pub const POINTS: usize = 4096;
const MIN_PER_PIECE: usize = 16;
/// 弧の真ん中を調べない区間の、続けた値の動きの上限（ほかの値との間隔に対する比。[`Continued::check_arcs`]）
const CALM: f64 = 0.1;
/// 静かな区間の積分の点で、枝の式 1 つで計算した値を受け入れる、表の点の続けた値からの離れ方の上限（間隔に対する比。
/// 枝の式が切れ目で飛んだ値はほかの枝の値なので、間隔くらい離れる。[`Continued::integrand`]）
const NEAR: f64 = 0.3;
/// 枝の式の変数（z = x + i y の x・y。利用者が書けない名前）
const XV: &str = "#zx";
const YV: &str = "#zy";
const ZERO: C = C::new(0.0, 0.0);
const NAN: C = C::new(f64::NAN, f64::NAN);

/// 続けられなかった理由（[`Failure`]）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// 経路の始めの点の近くで、値が 1 つに決まらない
    Start,
    /// 経路が分岐点の上（またはすぐ近く）を通る（続ける枝が 1 つに決まらない）
    Branch,
    /// 経路の上に、値が定義されない点がある
    Undefined,
    /// 計算の回数の上限
    Budget,
    /// 表の作り直しが合わない（内部の食い違い）
    Internal,
}

/// 経路に沿って続けられなかった所（`expand.rs` が誤りの文にする）
#[derive(Debug, Clone)]
pub struct Failure {
    pub why: Why,
    /// 止まった所（経路の長さの 10⁻⁷ 倍より小さい実部・虚部は 0 にしてある）
    pub at: C,
    /// 多価の関数の名前（[`Continued::names`] と同じ）
    pub names: Vec<&'static str>,
}

/// 経路の 1 片の表（t で等分した `n + 1` 点。点 j の通し番号は `first + j`）
struct Table {
    gamma: Program,
    dgamma: Program,
    a: f64,
    b: f64,
    n: usize,
    first: usize,
}

/// 経路に沿って続けた多価関数（[`along`]）
pub struct Continued {
    /// 式の中の多価の関数の名前（説明の文に。√・log・累乗・arcsin など、出てきた順）
    pub names: Vec<&'static str>,
    /// 続けた値が主値と違う点があるか（枝の切れ目を通ったか）。false なら今までの道（主値）で同じ値になる
    pub crossed: bool,
    truncated: bool,
    /// 値の集合（0 は [`branch::enumerate`] の枝。打ち切った関数（対数の仲間）は、窓を動かして作り直したものを足していく）
    windows: Vec<Branches>,
    pieces: Vec<Table>,
    /// 表の点（通し番号）
    zs: Vec<C>,
    /// 続けた値（NaN: 分岐点で始まる・終わる経路の、その端の点）
    w: Vec<C>,
    /// 点 g から先へ続けるときの値の集合の番号・その集合の点 g の全部の値・続けた値の番号
    win: Vec<usize>,
    vals: Vec<Vec<C>>,
    slot: Vec<usize>,
    /// 点 g の続けた値とほかの値との間隔
    gap: Vec<f64>,
    /// 点 g から g + 1 への区間が静かか（両端の窓が同じで、値の動きが間隔の [`CALM`] 倍より小さい。
    /// その区間の積分の点は、両端の点の枝の式 1 つで計算する）
    quiet: Vec<bool>,
    /// 積分の点で、続けられなかった所（最初の 1 つ）
    failed: Cell<Option<C>>,
    length: f64,
}

/// 積分の点の t を含む表の区間（[`Continued::reference`]）
struct Ref {
    /// t に近い表の点（値の無い端の点は除く）
    g: usize,
    /// 区間の始めの点
    lo: usize,
    /// 区間のもう 1 つの点（g でないほう）
    other: usize,
    /// 区間が分岐点の端（値の無い点）に接する
    edge: bool,
}

/// 1 歩で続けた結果
enum Reach {
    Value(C),
    /// 分岐点に当たって止まった（止まる前の値に一番近い値）
    Stuck(C),
    Lost,
}

/// 複素積分の中身 `f`（変数 `var` の式。展開した後のもの）を、経路 `c` に沿って続けた値（Z5）。
/// 多価の関数が無い・枝を作れない・経路を数にできないときは `Ok(None)`（今までの道）。
/// 経路が分岐点・値の定義されない点の上を通るときは `Err`（止まった所）
pub fn along(c: &Contour, f: &Expr, var: &str, params: &Params) -> Result<Option<Continued>, Failure> {
    let Some(traced) = Traced::new(c, params) else { return Ok(None) };
    let length = traced.length;
    if !(length > 0.0 && length.is_finite()) {
        return Ok(None);
    }
    // 枝の集合（重複を除く標本点を取る所は、経路を囲む四角を少し広げたもの）
    let zxy = Expr::Bin(
        BinOp::Add,
        Box::new(Expr::Var(XV.into())),
        Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var(YV.into())))),
    );
    let fxy = f.substitute(&|v: &str| (v == var).then(|| zxy.clone()));
    let (mut lo, mut hi) = (C::new(f64::INFINITY, f64::INFINITY), C::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in &traced.pieces {
        for (_, z) in &p.points {
            lo = C::new(lo.re.min(z.re), lo.im.min(z.im));
            hi = C::new(hi.re.max(z.re), hi.im.max(z.im));
        }
    }
    let pad = 0.1 * (hi.re - lo.re).max(hi.im - lo.im) + 1e-6 * (1.0 + lo.norm().max(hi.norm()));
    let dom = [(lo.re - pad, hi.re + pad), (lo.im - pad, hi.im + pad)];
    let br: Branches = match branch::enumerate(&fxy, &[XV, YV], params, branch::DEFAULT_LOG_SHEETS, &dom) {
        Ok(b) if b.len() >= 2 => b,
        _ => return Ok(None),
    };
    let names = multivalued_names(f, var, params);
    let fail = |why: Why, at: C| Failure { why, at: snap(at, length), names: names.clone() };

    // 表の点（片ごとに t で等分。片の長さの割合で）
    let mut pieces = Vec::with_capacity(c.pieces.len());
    let mut zs: Vec<C> = Vec::new();
    for (k, p) in c.pieces.iter().enumerate() {
        let tp = &traced.pieces[k];
        let len: f64 = tp.points.windows(2).map(|w| (w[1].1 - w[0].1).norm()).sum();
        let n = ((POINTS as f64 * len / length).round() as usize).max(MIN_PER_PIECE);
        let (Ok(gamma), Ok(dgamma)) =
            (Program::compile_with(&p.gamma, &[p.var.as_str()], params), Program::compile_with(&p.dgamma, &[p.var.as_str()], params))
        else {
            return Ok(None);
        };
        let ts: Vec<f64> = (0..=n).map(|j| if j == n { tp.b } else { tp.a + (tp.b - tp.a) * j as f64 / n as f64 }).collect();
        let mut z = vec![ZERO; ts.len()];
        gamma.eval_batch(&[&ts], &mut z);
        if !z.iter().all(|z| finite(*z)) {
            return Ok(None);
        }
        pieces.push(Table { gamma, dgamma, a: tp.a, b: tp.b, n, first: zs.len() });
        zs.extend(z);
    }
    let m = zs.len();

    // 表の点の全部の値（窓 0 の枝。まとめて計算する）
    let n0 = br.sheets();
    let truncated = br.truncated();
    let xs: Vec<f64> = zs.iter().map(|z| z.re).collect();
    let ys: Vec<f64> = zs.iter().map(|z| z.im).collect();
    let base = br.values(&xs, &ys);
    if base.len() != m * n0 {
        return Err(fail(Why::Internal, zs[0]));
    }
    // 出発は始めの点の主値。始めの点が分岐点（主値がほかの値と区別できない）なら、2 つ目の点の主値から（follow の出発の決め方）
    let starts = |g: usize| branch::follow(&br, &zs[g..g + 1], base[g * n0]).stop.is_none();
    let from = if starts(0) {
        0
    } else if m > 1 && starts(1) {
        1
    } else {
        return Err(fail(Why::Start, zs[0]));
    };

    // 点ごとに続けた値・値の集合（窓）・続けた値の番号。となりの点へは R5 の follow の 1 歩と同じ決め方で進み、
    // 1 歩で決まらない区間（分岐点の近く）だけ follow で詰める。打ち切った関数は follow と同じく、端の枝に来たら窓を動かす
    let mut w = vec![NAN; m];
    w[from] = base[from * n0];
    let mut windows: Vec<Branches> = vec![br];
    let (mut win, mut vals, mut slot) = (vec![0usize; m], vec![Vec::new(); m], vec![0usize; m]);
    let mut cur = 0;
    let close = |v: C, d: f64| d <= 1e-9 * (1.0 + v.norm());
    // 動かした窓の値は、点 g から CHUNK 点ずつまとめて計算しておく（窓の番号・始めの点・値）
    const CHUNK: usize = 512;
    let mut chunk: (usize, usize, Vec<C>) = (0, 0, Vec::new());
    let mut at = |ws: &[Branches], id: usize, g: usize| -> Vec<C> {
        if id == 0 {
            return base[g * n0..(g + 1) * n0].to_vec();
        }
        let nw = ws[id].sheets();
        if chunk.0 != id || g < chunk.1 || (g - chunk.1 + 1) * nw > chunk.2.len() {
            let end = (g + CHUNK).min(m);
            chunk = (id, g, ws[id].values(&xs[g..end], &ys[g..end]));
        }
        let i = g - chunk.1;
        chunk.2[i * nw..(i + 1) * nw].to_vec()
    };
    let mut g = from;
    loop {
        let mut v = at(&windows, cur, g);
        let (mut l, mut d) = nearest(&v, w[g]);
        // 窓に無い（打ち切った関数）: 一番近い値の枝を真ん中にして、窓を動かしていく
        let mut tries = 0;
        while !close(w[g], d) && truncated && tries < 64 {
            let Some(nw) = windows[cur].recentered(l) else { break };
            windows.push(nw);
            cur = windows.len() - 1;
            v = at(&windows, cur, g);
            (l, d) = nearest(&v, w[g]);
            tries += 1;
        }
        if !close(w[g], d) {
            return Err(fail(Why::Internal, zs[g]));
        }
        if truncated && windows[cur].at_edge(l) {
            if let Some(nw) = windows[cur].recentered(l) {
                windows.push(nw);
                cur = windows.len() - 1;
                v = at(&windows, cur, g);
                (l, d) = nearest(&v, w[g]);
                if !close(w[g], d) {
                    return Err(fail(Why::Internal, zs[g]));
                }
            }
        }
        (win[g], slot[g]) = (cur, l);
        if g + 1 == m {
            vals[g] = v;
            break;
        }
        // 次の点へ
        let q = at(&windows, cur, g + 1);
        let next = match step(&v, l, &q, truncated) {
            Some(k) => Ok(q[k]),
            None => {
                let fl = branch::follow(&windows[cur], &[zs[g], zs[g + 1]], w[g]);
                match fl.stop {
                    None if finite(fl.values[1]) => Ok(fl.values[1]),
                    None => Err((StopWhy::Vanished, zs[g + 1], zs[g + 1])),
                    Some(s) => Err((s.why, s.z, s.next)),
                }
            }
        };
        vals[g] = v;
        match next {
            Ok(x) => w[g + 1] = x,
            Err((why, z, at_z)) => {
                // 終わりの点が分岐点（そこへ向かって詰めて止まった）なら、その点を除いて使う
                let at_end =
                    g + 2 == m && (at_z - zs[m - 1]).norm() <= 1e-9 * length && matches!(why, StopWhy::Ambiguous | StopWhy::Vanished);
                if at_end {
                    break;
                }
                return Err(match why {
                    StopWhy::Start | StopWhy::Ambiguous => fail(Why::Branch, at_z),
                    StopWhy::Vanished => fail(Why::Undefined, at_z),
                    StopWhy::Budget => fail(Why::Budget, z),
                });
            }
        }
        g += 1;
    }
    let crossed = (0..m).any(|g| finite(w[g]) && (w[g] - base[g * n0]).norm() > 1e-9 * (1.0 + w[g].norm()));
    let gap: Vec<f64> = (0..m).map(|g| if finite(w[g]) { gap_of(&vals[g], slot[g]) } else { f64::NAN }).collect();
    let mut out = Continued {
        names,
        crossed,
        truncated,
        windows,
        pieces,
        zs,
        w,
        win,
        vals,
        slot,
        gap,
        quiet: vec![false; m],
        failed: Cell::new(None),
        length,
    };
    let mut quiet = vec![false; m];
    for p in &out.pieces {
        for g0 in p.first..p.first + p.n {
            let g1 = g0 + 1;
            quiet[g0] = finite(out.w[g0])
                && finite(out.w[g1])
                && out.win[g0] == out.win[g1]
                && out.gap[g0].is_finite()
                && out.gap[g1].is_finite()
                && out.calm(g0, g1);
        }
    }
    out.quiet = quiet;
    if crossed {
        out.check_arcs()?;
    }
    Ok(Some(out))
}

impl Continued {
    /// 片 k の媒介変数の範囲 (a, b)
    pub fn range(&self, k: usize) -> (f64, f64) {
        (self.pieces[k].a, self.pieces[k].b)
    }

    /// 片 k の点 t ごとの、続けた値 × $\gamma'(t)$（`arc` なら × $\lvert\gamma'(t)\rvert$）。
    /// 続けられない点は NaN にして、[`Continued::failed`] に場所を残す
    pub fn integrand(&self, k: usize, ts: &[f64], out: &mut [C], arc: bool) {
        let p = &self.pieces[k];
        let n = ts.len();
        let mut zs = vec![ZERO; n];
        let mut ds = vec![ZERO; n];
        p.gamma.eval_batch(&[ts], &mut zs);
        p.dgamma.eval_batch(&[ts], &mut ds);
        let refs: Vec<Option<Ref>> = ts.iter().map(|&t| self.reference(p, t)).collect();
        let mut val = vec![NAN; n];
        let coords = |idx: &[usize]| -> (Vec<f64>, Vec<f64>) { idx.iter().map(|&i| (zs[i].re, zs[i].im)).unzip() };
        // 静かな区間の点: 近いほうの表の点の枝の式 1 つで計算する（窓・枝ごとにまとめて）。表の点の続けた値から離れていれば
        // （区間の中で枝の式が切れ目を通る）、もう 1 つの点の枝の式で。それでも離れていれば、下の道へ
        let mut slow: Vec<usize> = Vec::new();
        let mut todo: Vec<usize> = Vec::new();
        for (i, r) in refs.iter().enumerate() {
            match r {
                Some(r) if !r.edge && self.quiet[r.lo] => todo.push(i),
                Some(_) => slow.push(i),
                None => {}
            }
        }
        for round in 0..2 {
            let mut groups: Vec<((usize, usize), Vec<usize>)> = Vec::new();
            for &i in &todo {
                let Some(r) = refs[i].as_ref() else { continue };
                let b = if round == 0 { self.slot[r.g] } else { self.slot[r.other] };
                if round == 1 && b == self.slot[r.g] {
                    slow.push(i);
                    continue;
                }
                let key = (self.win[r.g], b);
                match groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, idx)) => idx.push(i),
                    None => groups.push((key, vec![i])),
                }
            }
            todo.clear();
            for ((id, b), idx) in groups {
                let (xs, ys) = coords(&idx);
                let mut v = vec![ZERO; idx.len()];
                self.windows[id].progs[b].eval_batch(&[&xs, &ys], &mut v);
                for (j, &i) in idx.iter().enumerate() {
                    let g = refs[i].as_ref().map_or(0, |r| r.g);
                    if finite(v[j]) && (v[j] - self.w[g]).norm() < NEAR * self.gap[g] {
                        val[i] = v[j];
                    } else {
                        todo.push(i);
                    }
                }
            }
        }
        slow.append(&mut todo);
        // 残りの点: 全部の枝を計算して、表の近い点の続けた値から 1 歩で続ける（窓ごとにまとめて。ふつうは 1 つ）
        let mut ids: Vec<usize> = slow.iter().filter_map(|&i| refs[i].as_ref().map(|r| self.win[r.g])).collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            let idx: Vec<usize> = slow.iter().copied().filter(|&i| refs[i].as_ref().is_some_and(|r| self.win[r.g] == id)).collect();
            let (xs, ys) = coords(&idx);
            let set = &self.windows[id];
            let nw = set.sheets();
            let v = set.values(&xs, &ys);
            for (j, &i) in idx.iter().enumerate() {
                let Some(r) = refs[i].as_ref() else { continue };
                let q = &v[j * nw..(j + 1) * nw];
                val[i] = match self.reach(r.g, zs[i], q) {
                    Reach::Value(x) => x,
                    // 端の分岐点へ向かう区間: 止まる前の値に一番近い値（端へまっすぐ続ける）
                    Reach::Stuck(x) if r.edge => x,
                    _ => {
                        if self.failed.get().is_none() {
                            self.failed.set(Some(snap(zs[i], self.length)));
                        }
                        NAN
                    }
                };
            }
        }
        for i in 0..n {
            out[i] = val[i] * if arc { C::new(ds[i].norm(), 0.0) } else { ds[i] };
        }
    }

    /// 積分の点で続けられなかった所（経路が分岐点のすぐ近くを通る）
    pub fn failed(&self) -> Option<C> {
        self.failed.get()
    }

    /// 片のつなぎ目・閉じた経路の始めと終わりの、t の丸めの隙間を閉じる項（[`super::seam_terms`] の、続けた値の版）。
    /// 隙間の手前の続けた値 × 隙間
    pub fn seam(&self, arc: bool) -> C {
        let np = self.pieces.len();
        let mut sum = ZERO;
        for k in 0..np {
            let end = self.pieces[k].first + self.pieces[k].n;
            let next = self.pieces[(k + 1) % np].first;
            let gap = self.zs[next] - self.zs[end];
            if gap.norm() == 0.0 || gap.norm() > 1e-12 * self.length || !finite(self.w[end]) {
                continue;
            }
            sum += if arc { self.w[end] * gap.norm() } else { self.w[end] * gap };
        }
        sum
    }

    /// t を含む表の区間と、t に近い表の点（[`Ref`]）
    fn reference(&self, p: &Table, t: f64) -> Option<Ref> {
        let s = (t - p.a) / (p.b - p.a) * p.n as f64;
        let j = if s.is_finite() { (s.floor().max(0.0) as usize).min(p.n - 1) } else { 0 };
        let (g0, g1) = (p.first + j, p.first + j + 1);
        let (g, edge) = match (finite(self.w[g0]), finite(self.w[g1])) {
            (true, true) => (if s - j as f64 > 0.5 { g1 } else { g0 }, false),
            (true, false) => (g0, true),
            (false, true) => (g1, true),
            _ => return None,
        };
        Some(Ref { g, lo: g0, other: if g == g0 { g1 } else { g0 }, edge })
    }

    /// 表の点 g の続けた値から、点 z（値の集合 `q`。集合は `win[g]`）へ続けた値。1 歩で決まれば（[`step`]）そのまま、
    /// そうでなければ弦の上で [`branch::follow`]
    fn reach(&self, g: usize, z: C, q: &[C]) -> Reach {
        if let Some(l) = step(&self.vals[g], self.slot[g], q, self.truncated) {
            return Reach::Value(q[l]);
        }
        let fl = branch::follow(&self.windows[self.win[g]], &[self.zs[g], z], self.w[g]);
        match fl.stop {
            None if finite(fl.values[1]) => Reach::Value(fl.values[1]),
            Some(s) if s.why == StopWhy::Ambiguous && q.iter().any(|x| finite(*x)) => Reach::Stuck(q[nearest(q, s.w).0]),
            _ => Reach::Lost,
        }
    }

    /// 表の区間ごとに、弧の真ん中の点の値を両端の点から続けて比べる（弦と弧のあいだに分岐点があると、違う値になる）。
    /// 弦と弧のあいだ（幅は弧の高さ。4096 点の単位円で 3 × 10⁻⁷）に分岐点があれば、その区間で続けた値は
    /// ほかの値との間隔と同じくらい動く（√ なら 0.7 倍、log なら 0.5 倍）。動きが間隔の [`CALM`] 倍より小さい区間は調べない
    fn check_arcs(&self) -> Result<(), Failure> {
        for p in &self.pieces {
            let js: Vec<usize> = (0..p.n)
                .filter(|&j| {
                    let (g0, g1) = (p.first + j, p.first + j + 1);
                    finite(self.w[g0]) && finite(self.w[g1]) && !self.calm(g0, g1)
                })
                .collect();
            if js.is_empty() {
                continue;
            }
            let ts: Vec<f64> = js.iter().map(|&j| p.a + (p.b - p.a) * (j as f64 + 0.5) / p.n as f64).collect();
            let mut zm = vec![ZERO; js.len()];
            p.gamma.eval_batch(&[&ts], &mut zm);
            // 窓ごとにまとめて計算する
            let mut cache: Vec<(usize, Vec<C>)> = Vec::new();
            for (i, &j) in js.iter().enumerate() {
                let (g0, g1) = (p.first + j, p.first + j + 1);
                let mut value_from = |g: usize| -> Reach {
                    let id = self.win[g];
                    if !cache.iter().any(|(c, _)| *c == id) {
                        let xs: Vec<f64> = zm.iter().map(|z| z.re).collect();
                        let ys: Vec<f64> = zm.iter().map(|z| z.im).collect();
                        cache.push((id, self.windows[id].values(&xs, &ys)));
                    }
                    let v = &cache.iter().find(|(c, _)| *c == id).expect("窓").1;
                    let nw = self.windows[id].sheets();
                    self.reach(g, zm[i], &v[i * nw..(i + 1) * nw])
                };
                let (l, r) = (value_from(g0), value_from(g1));
                let ok = match (l, r) {
                    (Reach::Value(a), Reach::Value(b)) => (a - b).norm() <= 1e-9 * (1.0 + a.norm()),
                    _ => false,
                };
                if !ok {
                    return Err(Failure { why: Why::Branch, at: snap(zm[i], self.length), names: self.names.clone() });
                }
            }
        }
        Ok(())
    }

    /// 表の点 g0 から g1 への続けた値の動きが、ほかの値との間隔（両端の小さいほう）の [`CALM`] 倍より小さいか
    /// （打ち切っていない関数は、R5 の follow と同じく重心の差を引く）
    fn calm(&self, g0: usize, g1: usize) -> bool {
        let (p, q) = (&self.vals[g0], &self.vals[g1]);
        let n = p.len();
        let all = |v: &[C]| v.iter().all(|x| finite(*x));
        let off = if !self.truncated && n >= 2 && q.len() == n && all(p) && all(q) {
            (p.iter().sum::<C>() - q.iter().sum::<C>()) / n as f64
        } else {
            ZERO
        };
        let gap = gap_of(p, self.slot[g0]).min(gap_of(q, self.slot[g1]));
        (self.w[g1] - (self.w[g0] - off)).norm() < CALM * gap
    }
}

/// 点の値 `p` の番号 k から、となりの点の値 `q` のどれへ 1 歩で続くか（R5 の follow の 1 歩と同じ決め方。
/// 続けた値が、その値とほかの値の間隔の [`STEP`] 倍より動かないときだけ。決まらなければ None（follow で詰める）
fn step(p: &[C], k: usize, q: &[C], truncated: bool) -> Option<usize> {
    let n = p.len();
    if q.len() != n || !finite(p[k]) {
        return None;
    }
    let count = |v: &[C]| v.iter().filter(|x| finite(**x)).count();
    let (np, nq) = (count(p), count(q));
    if nq == 0 {
        return None;
    }
    // 重心（一価の部分）を引いて比べる（打ち切っていない関数で、全部の値が両方の点で有限なとき）
    let off = if !truncated && n >= 2 && np == n && nq == n { (p.iter().sum::<C>() - q.iter().sum::<C>()) / n as f64 } else { ZERO };
    let (l, d) = nearest(q, p[k] - off);
    (finite(q[l]) && d < STEP * gap_of(p, k).min(gap_of(q, l))).then_some(l)
}

/// 値 `set[k]` とほかの有限な値との間隔の最小（ほかに無ければ無限大）
fn gap_of(set: &[C], k: usize) -> f64 {
    let mut g = f64::INFINITY;
    for (j, v) in set.iter().enumerate() {
        if j != k {
            g = g.min((v - set[k]).norm_sqr());
        }
    }
    g.sqrt()
}

/// 経路の長さの 10⁻⁷ 倍より小さい実部・虚部を 0 にする（止まった所の文言。分岐点 0 の近くを 1e−10 と書かない）
fn snap(z: C, length: f64) -> C {
    let tiny = 1e-7 * length;
    C::new(if z.re.abs() <= tiny { 0.0 } else { z.re }, if z.im.abs() <= tiny { 0.0 } else { z.im })
}

/// 式の中の多価の関数の名前（`var` に依るもの。出てきた順・重複なし）
pub fn multivalued_names(f: &Expr, var: &str, params: &Params) -> Vec<&'static str> {
    let mut out = Vec::new();
    names_in(f, var, params, &mut out);
    out
}

fn names_in(e: &Expr, var: &str, params: &Params, out: &mut Vec<&'static str>) {
    fn push(out: &mut Vec<&'static str>, s: &'static str) {
        if !out.contains(&s) {
            out.push(s);
        }
    }
    match e {
        Expr::Neg(a) => names_in(a, var, params, out),
        Expr::Bin(op, a, b) => {
            names_in(a, var, params, out);
            names_in(b, var, params, out);
            if *op == BinOp::Pow && a.uses_var(var) && (b.uses_var(var) || !integer_constant(b, params)) {
                push(out, "累乗");
            }
        }
        Expr::Call(f, args) => {
            for a in args {
                names_in(a, var, params, out);
            }
            if args.iter().any(|a| a.uses_var(var)) {
                let name = match (f, args.len()) {
                    (Func::Sqrt, 1) => Some("√"),
                    (Func::Surd, 2) | (Func::Cbrt, 1) => Some("累乗根"),
                    (Func::Ln, 1) | (Func::Log10, 1) => Some("log"),
                    (Func::Asin, 1) => Some("arcsin"),
                    (Func::Acos, 1) => Some("arccos"),
                    (Func::Atan, 1) => Some("arctan"),
                    (Func::Asinh, 1) => Some("arsinh"),
                    (Func::Acosh, 1) => Some("arcosh"),
                    (Func::Atanh, 1) => Some("artanh"),
                    (Func::LambertW, 1) => Some("W"),
                    _ => None,
                };
                if let Some(n) = name {
                    push(out, n);
                }
            }
        }
        Expr::Tuple(items) | Expr::List(items, ..) => items.iter().for_each(|a| names_in(a, var, params, out)),
        _ => {}
    }
}

/// 整数の定数か（パラメータは今の値）
fn integer_constant(e: &Expr, params: &Params) -> bool {
    let Ok(p) = Program::compile_with(e, &[], params) else { return false };
    let mut o = [ZERO];
    p.eval_batch(&[], &mut o);
    o[0].im == 0.0 && o[0].re.is_finite() && o[0].re.fract() == 0.0
}
