//! 断面の積分 $A(c) = \iint_{D_c} f(x, y, c)\,dx\,dy$（文書 10 の SL6・D6）。
//!
//! 縦の座標（2D の断面の平面に垂直な座標）を $c$ に固定した 2 重積分を、領域の積分（[`crate::region`]）で $c$ のチェビシェフの点ごとに求める。
//! $A(c)$ をさらに $c$ で積分すると 3 重積分になる（カヴァリエリの考え方: 立体を薄い板の重ね合わせとして見る）。
//!
//! - 対象は 3 つ: 3 重積分の図の式 `cases(f, 領域) = 0`（領域は書いたまま。設定の箱では切らない）、不等式の領域（$f = 1$。断面積。
//!   横・奥は設定の箱の中だけ）、3 変数の関数（領域は設定の箱）
//! - $c$ の点は、領域が縦の座標で広がる範囲（切り口の端を二分法で詰めたもの）と $[lo, hi]$（設定の箱の縦の範囲）の重なりの上の、
//!   チェビシェフ・ロバットの点 $n$ 個。点の数を 9 → 17 → 33 → 65 と増やすと、前の点は全部次の点に含まれる（覚えた値を使う）
//! - $\int A\,dc$ は、その点の補間多項式の積分（クレンショウ・カーティス）。範囲の外では $A = 0$
//! - 座標系の座標面（SL13・D24。[`slice_area_on_surface`]）: 変数は座標系の座標の値 (横 u, 奥 v, 縦 c)。
//!   $A(c) = \iint_{D_c} f(\mathbf T)\,\lVert\mathbf T_u \times \mathbf T_v\rVert\,du\,dv$（本当の面積の積分）。合計は、$c$ が面からの距離なら
//!   $\int A\,dc$、そうでなければ $\int B\,dc$（$B$ は体積要素 $\lvert\det D\mathbf T\rvert$ を掛けたもの。範囲の中の 3 重積分）

use crate::equation::Plot;
use crate::eval::{as_real, Program};
use crate::mesh::Domain;
use crate::quad;
use crate::region::{self, Input};
use crate::surface::{self, Jacobian};
use std::rc::Rc;

type C = num_complex::Complex64;

/// 1 つの $c$ の 2 重積分の計算の回数の上限（ふつうの点は 1,000 回ほど）
const BUDGET: u64 = 200_000;
/// 切り口の箱を探す格子の分割数（[`region::integrate_in`]。見つからなければ、いつもの 128 で探し直す）
const COARSE_GRID: usize = 48;
/// 範囲の端の点で、まず試す計算の回数の上限（[`area_at_node`]）
const EDGE_BUDGET: u64 = 2_000;
/// 2 重積分の相対誤差の目標に掛ける数（[`region::integrate_in`]。外側 10⁻⁷・内側 10⁻⁹。A(c) の目標は 10⁻⁶）
const REL_SCALE: f64 = 100.0;

/// 座標面の上の積分で、中身に掛ける要素（SL13）
#[derive(Clone)]
pub struct Weight {
    jac: Rc<Jacobian>,
    /// 体積要素 |det DT|（偽なら面積要素 |T_u × T_v|）
    det: bool,
}

/// 何を積分するか（[`target`]）
#[derive(Clone)]
pub struct Target {
    /// 中身 $f$（変数は表示中の 3 つの座標。無ければ 1）
    f: Option<Program>,
    /// 領域の条件（どれも 0 以上が中。変数は表示中の 3 つの座標）
    conds: Vec<Program>,
    /// 横・奥を設定の箱の中だけにするか（不等式の領域・3 変数の関数）
    clip: bool,
    /// 説明（「3 重積分」など）
    pub what: &'static str,
    /// 中身に掛ける要素（座標面の上の積分。SL13）
    weight: Option<Weight>,
}

/// 式の図形から、断面の積分の対象を取り出す。対象でなければ Err（理由）
pub fn target(plot: &Plot) -> Result<Target, String> {
    match plot {
        // 3 重積分の図（cases(f, 領域) = 0）。値 f と、領域の不等式 G ≤ 0（中は −G ≥ 0）
        Plot::Implicit { prog, .. } => match prog.single_case() {
            Some((f, cuts, _)) => Ok(Target { f: Some(f), conds: cuts.iter().map(Program::negated).collect(), clip: false, what: "3 重積分", weight: None }),
            None => Err(NOT_TARGET.into()),
        },
        // 不等式だけの領域: 断面積（f = 1）
        Plot::System { eqs, cuts, .. } if eqs.is_empty() && !cuts.is_empty() => {
            Ok(Target { f: None, conds: cuts.iter().map(Program::negated).collect(), clip: true, what: "不等式の領域", weight: None })
        }
        Plot::Scalar { prog, .. } => Ok(Target { f: Some(prog.clone()), conds: Vec::new(), clip: true, what: "3 変数の関数", weight: None }),
        _ => Err(NOT_TARGET.into()),
    }
}

/// 合計の種類（SL13・D24）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TotalKind {
    /// $\int A(c)\,dc$（平面の断面と、c が面からの距離の座標面）
    AreaIntegral,
    /// $\iiint f\,dV$（c が長さでない座標面。A を積分しても体積にならない）
    Volume,
}

const NOT_TARGET: &str = "断面の積分は、3 重積分・不等式の領域・3 変数の関数で計算できます";

/// 断面の積分の結果
#[derive(Debug, Clone, PartialEq)]
pub struct SliceArea {
    /// 領域が縦の座標で広がる範囲と [lo, hi] の重なり（点を置いた範囲）。空なら None（A ≡ 0）
    pub support: Option<(f64, f64)>,
    /// 点の位置（小さい順）と値。計算できない点は NaN
    pub c: Vec<f64>,
    pub a: Vec<f64>,
    /// $\int_{lo}^{hi} A\,dc$（計算できない点があれば NaN）
    pub total: f64,
    /// 誤差が目標に届かなかった点があるか
    pub approximate: bool,
    /// 合計の種類
    pub total_kind: TotalKind,
    /// 座標面の上の積分か（[`Self::pack`] の最後に合計の種類を足す）
    pub surface: bool,
}

impl SliceArea {
    /// 画面に渡す形: [範囲の下, 上, 合計, 近似か, 点の数, c…, A…]（範囲が空なら下・上は NaN）。
    /// 座標面の上の積分（SL13）は最後に合計の種類（0: ∫A dc、1: ∭ f dV）を足す
    pub fn pack(&self) -> Vec<f64> {
        let (a, b) = self.support.unwrap_or((f64::NAN, f64::NAN));
        let mut v = vec![a, b, self.total, if self.approximate { 1.0 } else { 0.0 }, self.c.len() as f64];
        v.extend(&self.c);
        v.extend(&self.a);
        if self.surface {
            v.push(if self.total_kind == TotalKind::Volume { 1.0 } else { 0.0 });
        }
        v
    }
}

/// 領域の広がり（c ごとの 2 重積分で横・奥の端に使う箱と、c の範囲）。対象・箱・範囲ごとに 1 回だけ求める
#[derive(Clone)]
struct Reach {
    support: Option<(f64, f64)>,
    known: [(Option<f64>, Option<f64>); 2],
}

thread_local! {
    /// 覚えた値（文書 10 の SL6 の 2: 点を 9 → 17 → 33 → 65 と増やす間、前の点を計算し直さない）。
    /// 鍵は対象の式（コンパイル済みの命令列。パラメータの値を含む）・設定の箱・c の範囲。断面の位置・画面の範囲は入れない。
    /// 座標面の上の積分（SL13）は面積要素と体積要素の 2 つを交互に求めるので、4 つまで覚える（古いものから捨てる）
    static MEMO: std::cell::RefCell<Vec<(String, Reach, Vec<(f64, f64, bool)>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 覚えた値を置く（同じ鍵は置き換え、4 つを超えたら古いものから捨てる）
fn remember(key: String, reach: Reach, vals: Vec<(f64, f64, bool)>) {
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|(k, ..)| *k != key);
        m.push((key, reach, vals));
        if m.len() > 4 {
            m.remove(0);
        }
    })
}

/// 断面の積分 A(c) を、c ∈ [lo, hi] のチェビシェフ・ロバットの点 n 個（2 以上）で求める。`home` は設定の箱（表示中の座標の順。
/// 縦 = 2 番目）。領域の横・奥の広がりが求められない（どこまでも続く）ときは Err
pub fn slice_area(t: &Target, home: Domain, lo: f64, hi: f64, n: usize) -> Result<SliceArea, String> {
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return Err("断面を動かす範囲（縦の座標の設定の箱）が空です".into());
    }
    let n = n.clamp(2, 1025);
    let weight = t.weight.as_ref().map(|w| format!("{:?}|{}", w.jac, w.det)).unwrap_or_default();
    let key = format!("{:?}|{:?}|{}|{:?}|{:?}|{lo}|{hi}|{weight}", t.f, t.conds, t.clip, home.lo, home.hi);
    let memo = MEMO.with(|m| m.borrow().iter().find(|(k, ..)| *k == key).map(|(_, r, v)| (r.clone(), v.clone())));
    let (reach, mut known_vals) = match memo {
        Some(m) => m,
        None => (reach(t, home, lo, hi)?, Vec::new()),
    };
    let Some((a, b)) = reach.support else {
        remember(key, reach, Vec::new());
        return Ok(SliceArea { support: None, c: Vec::new(), a: Vec::new(), total: 0.0, approximate: false, total_kind: TotalKind::AreaIntegral, surface: false });
    };
    let (mid, half) = (0.5 * (a + b), 0.5 * (b - a));
    let m = n - 1;
    let mut cs = Vec::with_capacity(n);
    let mut vals = Vec::with_capacity(n);
    let mut roughs = Vec::with_capacity(n);
    let approximate;
    for k in 0..n {
        // 端はちょうど a・b（cos の丸めで範囲の外に出ないように）
        let c = if k == 0 { a } else if k == m { b } else { mid - half * (std::f64::consts::PI * k as f64 / m as f64).cos() };
        let hit = known_vals.iter().find(|(x, ..)| x.to_bits() == c.to_bits()).map(|&(_, v, r)| (v, r));
        let (v, rough) = match hit {
            Some(h) => h,
            None => {
                let h = area_at_node(t, &reach.known, c, if k == 0 { 1.0 } else if k == m { -1.0 } else { 0.0 }, b - a);
                known_vals.push((c, h.0, h.1));
                h
            }
        };
        roughs.push(rough);
        cs.push(c);
        vals.push(v);
    }
    remember(key, reach, known_vals);
    // 誤差の目標に届かなかった点でも、値が全体の 10⁻⁸ より小さい点（領域の端の近くの細い切り口。値の打ち消しで相対誤差が目標に届かない）は数えない
    let peak = vals.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    approximate = cs.iter().zip(&vals).zip(&roughs).any(|((_, v), &r)| r && !(v.abs() <= 1e-8 * peak));
    let w = clenshaw_curtis(m);
    let total = if vals.iter().all(|v| v.is_finite()) { half * w.iter().zip(&vals).map(|(w, v)| w * v).sum::<f64>() } else { f64::NAN };
    Ok(SliceArea { support: Some((a, b)), c: cs, a: vals, total, approximate, total_kind: TotalKind::AreaIntegral, surface: false })
}

/// 座標系の座標面の上の断面の積分（SL13・D24）。`t` は座標系の座標の値 (横, 奥, 縦) の式にした対象（`lib.rs` が座標面の写像を代入して作る）、
/// `jac` は写像 T とその偏微分、`home` は座標の作る範囲の箱（横, 奥, 縦）、[lo, hi] は縦（固定した座標）の範囲。
/// 領域は作る範囲の中だけ（引き戻した領域と作る範囲の重なり）。c が面からの距離でなければ、合計は体積要素を掛けた 3 重積分
pub fn slice_area_on_surface(t: &Target, jac: Jacobian, home: Domain, lo: f64, hi: f64, n: usize) -> Result<SliceArea, String> {
    let ranges = [(home.lo[0], home.hi[0]), (home.lo[1], home.hi[1]), (home.lo[2], home.hi[2])];
    // c が面からの距離か: c の範囲を 8 等分した 9 枚の全部で
    let distance = (0..=8).all(|k| surface::surface_info(&jac, ranges, lo + (hi - lo) * k as f64 / 8.0).distance);
    let jac = Rc::new(jac);
    let mut ta = t.clone();
    ta.clip = true;
    ta.weight = Some(Weight { jac: jac.clone(), det: false });
    let mut r = slice_area(&ta, home, lo, hi, n)?;
    r.surface = true;
    if !distance {
        let mut tb = ta;
        tb.weight = Some(Weight { jac, det: true });
        let b = slice_area(&tb, home, lo, hi, n)?;
        r.total = b.total;
        r.approximate |= b.approximate;
        r.total_kind = TotalKind::Volume;
    }
    Ok(r)
}

/// 領域の広がり: 縦の座標の範囲（[lo, hi] との重なり）と、横・奥の箱
fn reach(t: &Target, home: Domain, lo: f64, hi: f64) -> Result<Reach, String> {
    let boxed = |k: usize| (Some(home.lo[k]), Some(home.hi[k]));
    let side = |k: usize| if t.clip { boxed(k) } else { (None, None) };
    // 縦の座標だけの条件（立方体の −1 ≤ z ≤ 1 など）は、線の上の標本と二分法で範囲を先に決める。
    // 残りの条件の広がりを探すとき、範囲の外の c で切り口が空になるのを箱全体を探して確かめる（とても遅い）のを避ける
    let (only_c, rest): (Vec<&Program>, Vec<&Program>) = t.conds.iter().partition(|p| !p.uses_var_index(0) && !p.uses_var_index(1));
    let (lo, hi) = match c_range(&only_c, lo, hi) {
        Some(r) => r,
        None => return Ok(Reach { support: None, known: [boxed(0), boxed(1)] }),
    };
    if rest.is_empty() {
        // 3 変数の関数・縦の座標だけの条件: 横・奥は設定の箱（3 重積分で横・奥の範囲が無ければ、どこまでも続く）
        if !t.clip && !t.conds.is_empty() {
            return Err("積分する領域が、横・奥にどこまでも続いているようです（変数の範囲を 0 ≤ x ≤ 1 のように書いてください）".into());
        }
        return Ok(Reach { support: Some((lo, hi)), known: [boxed(0), boxed(1)] });
    }
    // 箱の座標 (縦, 横, 奥) → 式の変数 (横, 奥, 縦)
    let rest: Vec<Program> = rest.into_iter().cloned().collect();
    let ext = region::extent(rest, 3, &[(Some(lo), Some(hi)), side(0), side(1)], vec![Input::Coord(1), Input::Coord(2), Input::Coord(0)])?;
    let Some(ext) = ext else { return Ok(Reach { support: None, known: [boxed(0), boxed(1)] }) };
    if ext.outer.is_empty() {
        return Ok(Reach { support: None, known: [boxed(0), boxed(1)] });
    }
    let a = ext.outer.iter().map(|s| s.0).fold(f64::INFINITY, f64::min).max(lo);
    let b = ext.outer.iter().map(|s| s.1).fold(f64::NEG_INFINITY, f64::max).min(hi);
    // 横・奥の箱: 見つけた箱を両側に幅の 1/4 ずつ広げる（格子の点より細い所を切り落とさない。設定の箱で切るなら越えない）
    let wide = |k: usize| {
        let (l, h) = (ext.lo[k + 1], ext.hi[k + 1]);
        let w = h - l;
        let (bl, bh) = side(k);
        (Some((l - 0.25 * w).max(bl.unwrap_or(f64::NEG_INFINITY))), Some((h + 0.25 * w).min(bh.unwrap_or(f64::INFINITY))))
    };
    Ok(Reach { support: (a <= b).then_some((a, b)), known: [wide(0), wide(1)] })
}

/// 縦の座標だけの条件をみたす c の範囲（[lo, hi] の中。いくつかの区間に分かれるなら、それを囲む範囲）。無ければ None。
/// 端は、標本の間を二分法で詰めた条件をみたす側の点
fn c_range(conds: &[&Program], lo: f64, hi: f64) -> Option<(f64, f64)> {
    if conds.is_empty() {
        return Some((lo, hi));
    }
    let ok = |c: f64| {
        conds.iter().all(|p| {
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[&[0.0], &[0.0], &[c]], &mut out);
            as_real(out[0]) >= 0.0
        })
    };
    const M: usize = 1024;
    let at = |j: usize| if j == M { hi } else { lo + (hi - lo) * j as f64 / M as f64 };
    let first = (0..=M).find(|&j| ok(at(j)))?;
    let last = (0..=M).rev().find(|&j| ok(at(j)))?;
    let refine = |mut inside: f64, mut outside: f64| {
        for _ in 0..80 {
            let m = 0.5 * (inside + outside);
            if m == inside || m == outside {
                break;
            }
            if ok(m) { inside = m } else { outside = m }
        }
        inside
    };
    let a = if first == 0 { lo } else { refine(at(first), at(first - 1)) };
    let b = if last == M { hi } else { refine(at(last), at(last + 1)) };
    Some((a, b))
}

/// 点 c の A（[`area_at`]）。範囲の端の点（`inward` が ±1。端は領域のすぐ内側）で、少ない回数で誤差の目標に届かなければ、内側へ範囲の幅の 10⁻⁷ だけ寄せた所の値にする
/// （球の端のように切り口がとても細い所では、中身の値が打ち消し合ってほぼ 0 になり、相対誤差の目標に届かない。寄せた分の違いは 10⁻⁷ 程度）
fn area_at_node(t: &Target, known: &[(Option<f64>, Option<f64>); 2], c: f64, inward: f64, width: f64) -> (f64, bool) {
    if inward == 0.0 {
        return area_at(t, known, c, BUDGET);
    }
    // 端: まず少ない回数（ふつうの点の 2 倍ほど）で。届かなければ（打ち消しで回数を使い切る）寄せた所で求め直す
    let r = area_at(t, known, c, EDGE_BUDGET);
    if r.0.is_finite() && !r.1 {
        return r;
    }
    let s = area_at(t, known, c + inward * 1e-7 * width, BUDGET);
    if s.0.is_finite() || !r.0.is_finite() { s } else { r }
}

/// 縦の座標 = c の断面の上の 2 重積分と、誤差が目標に届かなかったか。計算できなければ NaN
fn area_at(t: &Target, known: &[(Option<f64>, Option<f64>); 2], c: f64, budget: u64) -> (f64, bool) {
    // 横・奥を使わない条件（立方体の −1 ≤ z ≤ 1 など）は、c で決まる定数: 外なら切り口は空、中なら外す。
    // 残すと、切り口の端を条件の値で探すとき（はさみうち法）、端の近くの c で値がほぼ 0 の定数が混ざり、端が詰まらない
    let mut conds = Vec::with_capacity(t.conds.len());
    for p in &t.conds {
        if p.uses_var_index(0) || p.uses_var_index(1) {
            conds.push(p.clone());
            continue;
        }
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[0.0], &[0.0], &[c]], &mut out);
        if !(as_real(out[0]) >= 0.0) {
            return (0.0, false);
        }
    }
    let budget = quad::Budget::new(budget);
    let integrand = |inputs: &[&[f64]], out: &mut [f64]| {
        let len = out.len();
        let cc = vec![c; len];
        match &t.f {
            None => out.fill(1.0),
            Some(f) => {
                let ins = [inputs[0], inputs[1], cc.as_slice()];
                let mut vals = vec![C::new(0.0, 0.0); len];
                f.eval_batch(&ins, &mut vals);
                for (o, v) in out.iter_mut().zip(&vals) {
                    *o = as_real(*v);
                }
            }
        }
        // 座標面の上（SL13）: 面積要素（または体積要素）を掛ける
        if let Some(w) = &t.weight {
            let jv = w.jac.eval(inputs[0], inputs[1], &cc);
            for (k, o) in out.iter_mut().enumerate() {
                *o *= surface::element(&jv, k, w.det);
            }
        }
    };
    // 箱を探す格子は、まず粗く（速い）。点が 1 つも入らなければ（範囲の端の近くの細い切り口）、いつもの細かさで探し直す
    let inputs = || vec![Input::Coord(0), Input::Coord(1), Input::Fixed(c)];
    let r = match region::integrate_in(conds.clone(), 2, known, inputs(), REL_SCALE, COARSE_GRID, &integrand, &budget) {
        Err(()) => region::integrate_in(conds, 2, known, inputs(), REL_SCALE, 0, &integrand, &budget),
        r => r,
    };
    match r {
        Ok(Some((v, done))) => (v, !done || budget.rough.get()),
        // 格子の点が 1 つも入らない: 空か、格子より細い切り口（領域の端の近く）。面積はほぼ 0
        Err(()) => (0.0, false),
        Ok(None) => (f64::NAN, true),
    }
}

/// クレンショウ・カーティスの重み（[-1, 1] の点 cos(kπ/m)、k = 0..m）
fn clenshaw_curtis(m: usize) -> Vec<f64> {
    if m == 0 {
        return vec![2.0];
    }
    (0..=m)
        .map(|k| {
            let ck = if k == 0 || k == m { 1.0 } else { 2.0 };
            let mut s = 1.0;
            for j in 1..=m / 2 {
                let bj = if 2 * j == m { 1.0 } else { 2.0 };
                s -= bj / (4.0 * (j * j) as f64 - 1.0) * (2.0 * std::f64::consts::PI * (j * k) as f64 / m as f64).cos();
            }
            ck / m as f64 * s
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::clenshaw_curtis;

    #[test]
    fn weights_integrate_polynomials() {
        for m in [8usize, 16, 64] {
            let w = clenshaw_curtis(m);
            let x: Vec<f64> = (0..=m).map(|k| (std::f64::consts::PI * k as f64 / m as f64).cos()).collect();
            // ∫ x⁴ dx = 2/5、∫ 1 dx = 2
            let s0: f64 = w.iter().sum();
            let s4: f64 = w.iter().zip(&x).map(|(w, x)| w * x.powi(4)).sum();
            assert!((s0 - 2.0).abs() < 1e-13 && (s4 - 0.4).abs() < 1e-13, "{m}: {s0} {s4}");
        }
    }
}
