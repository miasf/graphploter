//! 定数の式の値（文書 2 `docs/plan-analysis.md` の V0）。
//!
//! 座標も媒介変数も使わない式（`1+2`・`10^(50)`・`1+2i`・`[1,2,3]^2`・`(1,2)+(3,4)`・`f(2)`・`∫_0^1 t^2 dt`）の値を、
//! 展開した後の式から f64 で 1 回だけ計算する。頂点の座標（f32。しかも表示範囲の 3 倍で止めてある）から読むのをやめるため。
//! 画面は書式だけを受け持つ（V1 の `web/src/lib/valueText.ts`）。
//!
//! 値の 1 つ 1 つは「近似値」と「厳密値（この計画では常に無し）」の組（[`Shown`]）。将来の厳密値の計画は `exact` を埋めれば画面に出る。

use crate::eval::{Params, Program};
use crate::parser::Expr;
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 近似値（f64）
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Approx {
    Real(f64),
    Complex(f64, f64),
    /// 実数の式（文書 22 の D11）で、途中の値が実数でないので値が無い（√−1 · √−1）。画面へは (NaN, NaN) で渡す
    /// （「実数の値になりません」と ⚙「複素数として評価」の案内。もともと定義されない 0/0 は Real(NaN) = (NaN, 0)）
    NotReal,
}

impl Approx {
    fn of(z: C) -> Self {
        // as_real は使わない（ln(−1) = πi を NaN にしないため）。虚部がちょうど 0 のときだけ実数
        if z.im == 0.0 { Self::Real(z.re) } else { Self::Complex(z.re, z.im) }
    }

    pub fn re_im(self) -> (f64, f64) {
        match self {
            Self::Real(v) => (v, 0.0),
            Self::Complex(re, im) => (re, im),
            Self::NotReal => (f64::NAN, f64::NAN),
        }
    }
}

/// 画面に出す数 1 つ。`exact` は将来の厳密値（LaTeX）。この計画では常に None
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub approx: Approx,
    pub exact: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Scalar,
    Tuple,
    List,
    ListOfTuples,
}

impl Shape {
    fn code(self) -> f64 {
        match self {
            Self::Scalar => 1.0,
            Self::Tuple => 2.0,
            Self::List => 3.0,
            Self::ListOfTuples => 4.0,
        }
    }
}

/// 定数の式の値
#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    pub shape: Shape,
    /// Scalar: [[v]]、Tuple: [[v1, v2, v3]]、List: [[v1], [v2], …]、ListOfTuples: [[a1, b1], [a2, b2], …]
    pub items: Vec<Vec<Shown>>,
    /// リストの全部の個数（items は先頭 [`MAX_ITEMS`] 個まで）
    pub total: usize,
    /// 数値の手続き（定積分・極限・∞ までの和・差分の導関数）を通ったか（V1 で「≈」にする）
    pub numeric: bool,
}

/// リストの値を計算する個数の上限（残りは個数だけ数える）
pub const MAX_ITEMS: usize = 64;

thread_local! {
    /// 最後にコンパイルした行が定数の式なら、その式（展開した後）。± の行は 2 つ（[`remember`]・[`take`]）
    static LAST: RefCell<Vec<Expr>> = const { RefCell::new(Vec::new()) };
}

/// 定数かもしれない 1 行の式（展開した後）を覚える（`equation.rs` の `compile_with`）。定数かどうかは [`of_exprs`] で決める
pub(crate) fn remember(es: Vec<Expr>) {
    LAST.with(|l| *l.borrow_mut() = es);
}

/// 覚えた式を取り出す（`lib.rs` の [`crate::plot`] が、計算の前に空にしてから使う）
pub(crate) fn take() -> Vec<Expr> {
    LAST.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// 1 つの数の式を f64 で計算する。座標・媒介変数など、値の決まらない名前があれば None
fn number(e: &Expr, params: &Params) -> Option<Shown> {
    if matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return None;
    }
    let prog = Program::compile_with(e, &[], params).ok()?;
    let mut out = [C::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    let z = out[0];
    // 実数の式（文書 22 の D11）で、途中の値が実数でないので値が無い（√−1 · √−1・√−4）: 「実数の値になりません」（画面は ⚙ の案内も出す）。
    // 約束を切った値（途中の複素数を使う）が有限なら、もともと定義されない式（0/0）とは分ける
    if prog.is_real_expression() && z.re.is_nan() && crate::equation::not_real_by_d11(e, params) {
        return Some(Shown { approx: Approx::NotReal, exact: None });
    }
    if !(z.re.is_finite() && z.im.is_finite()) {
        // 複素数の道では ±∞ の虚部が NaN になる（Γ(172) = ∞ + NaN i）・1/0 が NaN + NaN i になる。実数の道で ±∞（1/0・Γ(172)・100000!）か
        // 定義されない（0/0）なら実数の値にする（画面が「値が実数になりません。⚙ の複素数の色分けで…」と言わないように。#263）
        let mut r = [0.0];
        prog.eval_batch_real(&[], &mut r);
        if r[0].is_infinite() || (r[0].is_nan() && z.re.is_nan() && z.im.is_nan()) {
            return Some(Shown { approx: Approx::Real(r[0]), exact: None });
        }
        // 実数の ∞ に複素数の掛け算が入ると、虚部が ∞ · 0 = NaN になる（Γ(172)）。虚部の向きの ∞ は (±∞, ±∞) になるので、これは実数の ±∞
        if z.re.is_infinite() && z.im.is_nan() {
            return Some(Shown { approx: Approx::Real(z.re), exact: None });
        }
    }
    Some(Shown { approx: Approx::of(z), exact: None })
}

/// 組なら成分ごと、そうでなければ 1 つの数
fn row(e: &Expr, params: &Params) -> Option<(bool, Vec<Shown>)> {
    match e {
        Expr::Tuple(items) => items.iter().map(|it| number(it, params)).collect::<Option<Vec<_>>>().map(|v| (true, v)),
        _ => number(e, params).map(|v| (false, vec![v])),
    }
}

/// 定数の式の値。座標・媒介変数を使う式・行列・リストの中のリストは None。
/// `es` が 2 つ以上（± の行）なら、それぞれを要素にしたリスト
pub fn of_exprs(es: &[Expr], params: &Params, numeric: bool) -> Option<Values> {
    let variants: Vec<Expr> = match es {
        [] => return None,
        [e] if crate::equation::first_list(e).is_some() => {
            crate::equation::expand_lists(&[e.clone()]).ok()?.into_iter().map(|mut v| v.remove(0)).collect()
        }
        [e] => {
            let (tuple, items) = row(e, params)?;
            let shape = if tuple { Shape::Tuple } else { Shape::Scalar };
            return Some(Values { shape, items: vec![items], total: 1, numeric });
        }
        _ => {
            // ± の 2 つの値（どちらかがリストなら、値は出さない）
            if es.iter().any(|e| crate::equation::first_list(e).is_some()) {
                return None;
            }
            es.to_vec()
        }
    };
    let total = variants.len();
    let mut items = Vec::with_capacity(total.min(MAX_ITEMS));
    let mut tuple = None;
    for v in variants.iter().take(MAX_ITEMS) {
        let (t, r) = row(v, params)?;
        // 組と数が混ざる・組の長さがそろわないリストは出さない
        if tuple.is_some_and(|(t0, n0)| t0 != t || n0 != r.len()) {
            return None;
        }
        tuple = Some((t, r.len()));
        items.push(r);
    }
    // 先頭 64 個より後ろも、値が決まる式か（座標を使う要素が混ざっていれば、値の行ではない）だけ確かめる
    for v in variants.iter().skip(MAX_ITEMS) {
        let mut used = Vec::new();
        v.collect_vars(&mut used);
        if used.iter().any(|n| !params.contains_key(n)) {
            return None;
        }
    }
    let shape = if tuple.is_some_and(|(t, _)| t) { Shape::ListOfTuples } else { Shape::List };
    Some(Values { shape, items, total, numeric })
}

/// 1 つの実数の値（極限だけの行の値。$\pm\infty$ も）
pub fn real(v: f64, numeric: bool) -> Values {
    Values { shape: Shape::Scalar, items: vec![vec![Shown { approx: Approx::Real(v), exact: None }]], total: 1, numeric }
}

/// 画面に渡す並び: `[形 (1 数, 2 組, 3 リスト, 4 組のリスト), 個数, 1 個の長さ, numeric (0/1), 全部の個数, (re, im) × 個数 × 長さ]`。
/// 値が無ければ空。(NaN, NaN) は [`Approx::NotReal`]（実数の式で途中の値が実数でない）
pub fn flatten(v: Option<&Values>) -> Vec<f64> {
    let Some(v) = v else { return Vec::new() };
    let len = v.items.first().map_or(0, Vec::len);
    let mut out = vec![v.shape.code(), v.items.len() as f64, len as f64, f64::from(u8::from(v.numeric)), v.total as f64];
    for s in v.items.iter().flatten() {
        let (re, im) = s.approx.re_im();
        out.push(re);
        out.push(im);
    }
    out
}
