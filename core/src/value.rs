//! 定数の式の値（文書 2 `docs/plan-analysis.md` の V0）。
//!
//! 座標も媒介変数も使わない式（`1+2`・`10^(50)`・`1+2i`・`[1,2,3]^2`・`(1,2)+(3,4)`・`f(2)`・`∫_0^1 t^2 dt`）の値を、
//! 展開した後の式から f64 で 1 回だけ計算する。頂点の座標（f32。しかも表示範囲の 3 倍で止めてある）から読むのをやめるため。
//! 画面は書式だけを受け持つ（V1 の `web/src/lib/valueText.ts`）。
//!
//! 値の 1 つ 1 つは「近似値」と「厳密値（この計画では常に無し）」の組（[`Shown`]）。将来の厳密値の計画は `exact` を埋めれば画面に出る。

pub(crate) mod poles;

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::{DecInterval, Interval};
use crate::parser::{BinOp, Expr};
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
    if poles::inside(e, params) {
        return Some(Shown { approx: Approx::Real(f64::NAN), exact: None });
    }
    if let Some(v) = settled(e, z, params).or_else(|| stepped(e, params)) {
        return Some(Shown { approx: Approx::of(v), exact: None });
    }
    Some(Shown { approx: Approx::of(z), exact: None })
}

/// f64 の値の幅（区間演算の囲み）が、値のこの割合を超えたら、桁が足りない（画面に出す 10 桁）
const SHORT: f64 = 1e-10;

/// 定数の式の f64 の値（実数で有限のとき）
fn real_of(e: &Expr, params: &Params) -> Option<f64> {
    let mut out = [C::new(0.0, 0.0)];
    Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
    (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
}

/// 値がちょうど整数の定数の式か（丸めの入らない大きさ）
fn at_integer(e: &Expr, params: &Params) -> bool {
    real_of(e, params).is_some_and(|v| v.fract() == 0.0 && v.abs() < 1e15)
}

/// 定数の式を f64 で計算したときの、値の幅（丸めの誤差が全部入る区間）。区間演算が使えない式は None。
/// 数だけの式は組み立てのときに 1 つの数に畳まれて幅が 0 になるので、書いた数を変数に置き換え、その値の 1 点の箱で計算する
/// （べきの指数は、整数のべきと分かるように数のまま）
fn spread(e: &Expr, params: &Params) -> Option<DecInterval> {
    fn open(e: &Expr, params: &Params, found: &mut Vec<f64>) -> Expr {
        let mut put = |x: f64| {
            found.push(x);
            Expr::Var(format!("\u{1}{}", found.len()))
        };
        match e {
            Expr::Num(x) => put(*x),
            Expr::Var(v) => match params.get(v) {
                Some(c) if c.im == 0.0 && c.re.is_finite() => put(c.re),
                _ => e.clone(),
            },
            Expr::Neg(a) => Expr::Neg(Box::new(open(a, params, found))),
            Expr::Bin(BinOp::Pow, a, b) => Expr::Bin(BinOp::Pow, Box::new(open(a, params, found)), b.clone()),
            Expr::Bin(o, a, b) => {
                let a = open(a, params, found);
                Expr::Bin(*o, Box::new(a), Box::new(open(b, params, found)))
            }
            // 区間の計算の無い、整数の点での ₙCₖ・k!（スライダーの n も）: 値を数として持つ
            Expr::Call(Func::NCr | Func::NPr | Func::Gamma, v) if v.iter().all(|a| at_integer(a, params)) => match real_of(e, params) {
                Some(x) => put(x),
                None => e.clone(),
            },
            Expr::Call(f, v) => Expr::Call(*f, v.iter().map(|a| open(a, params, found)).collect()),
            _ => e.clone(),
        }
    }
    let mut found = Vec::new();
    let opened = open(e, params, &mut found);
    let names: Vec<String> = (1..=found.len()).map(|k| format!("\u{1}{k}")).collect();
    let prog = Program::compile_with(&opened, &names.iter().map(String::as_str).collect::<Vec<_>>(), params).ok()?;
    if !prog.supports_interval() {
        return None;
    }
    let i = prog.eval_interval_dec(&found.iter().map(|&x| literal(x)).collect::<Vec<_>>());
    (i.lo.is_finite() && i.hi.is_finite()).then_some(i)
}

/// 値の決まる式 `e` が、丸めの幅を見込んでも、定義されていて有限と言えるか。場合分けは、選ばれる場合だけを見る
pub(crate) fn surely_finite(e: &Expr, params: &Params) -> bool {
    let odd = std::cell::Cell::new(false);
    let chosen = e.rewrite(&|x| {
        let Expr::Call(Func::Piece, args) = x else { return None };
        let margins: Vec<f64> = args.iter().map(|a| real_of(a, params).unwrap_or(f64::NAN)).collect();
        match crate::functions::piece_index(args.len(), |k| margins[k]) {
            // 境のすぐそばは、どちらの場合か分からない
            Some(k) if margins[..k].iter().all(|m| !m.is_nan() && (*m == 0.0 || m.abs() > 1e-9)) => Some(args[k].clone()),
            _ => {
                odd.set(true);
                None
            }
        }
    });
    !odd.get() && real_of(&chosen, params).is_some() && spread(&chosen, params).is_some_and(|i| i.dec > crate::interval::Dec::Trv)
}

/// f64 に丸まった数か（計算して畳んだ $\binom{70}{35}$・$0.9^{20}$ や $\frac13$）。書いた数 $10^{20}$・$0.9$ は桁が短いので、ちょうどとみなす
pub(crate) fn rounded(v: f64) -> bool {
    if !v.is_finite() || (v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0) {
        return false;
    }
    let text = format!("{v:e}");
    text.split('e').next().is_some_and(|m| m.chars().filter(char::is_ascii_digit).count() >= 16)
}

/// 書いた数の区間（丸まった数は、隣の数まで）
fn literal(x: f64) -> Interval {
    if rounded(x) { Interval::new(x.next_down(), x.next_up()) } else { Interval::point(x) }
}

/// 定数の式の行で、f64 では桁が足りないときの値（`source` を書いたとおりに分数で計算する。f64 に直すのは最後の 1 回）。
/// 桁が足りている・分数で計算できないなら None
pub(crate) fn mended(e: &Expr, source: &str, params: &Params) -> Option<Expr> {
    use crate::exact::fractions::{self, Value};
    if !short_of_digits(e, params) {
        return None;
    }
    let num = |q: &crate::exact::num::Rat| {
        let v = q.to_f64().value();
        v.is_finite().then_some(Expr::Num(v))
    };
    match (fractions::value(source, params)?, e) {
        (Value::Number(q), _) => num(&q),
        (Value::Matrix(_, 1, m), Expr::Tuple(items)) if m.len() == items.len() => m.iter().map(num).collect::<Option<_>>().map(Expr::Tuple),
        _ => None,
    }
}

/// 値を別の計算で確かめる式の、深さの上限
const DEEP: usize = 200;

/// 定数の式の行 `source`（展開した式は `e`）で、f64 では画面に出す桁が残らないときの、厳密値の道の高い精度の値。
/// $e-2.718281828$・$\sin 3.1415926$・$\tan(\frac\pi2-10^{-6})$・$\cos 10^{19}$ のように、分数では計算できない打ち消し。
/// 桁が足りている・厳密に計算できない（積分・極限など）なら None
pub(crate) fn sharper(e: &Expr, source: &str, params: &Params) -> Option<f64> {
    if source.contains(['@', '=']) || matches!(e, Expr::Tuple(_) | Expr::List(..)) {
        return None;
    }
    // 場合分けの関数の微分 F'(2) は厳密の道で計算できず、展開した式もとても大きいので、幅を測る前に降りる
    if source.contains('\'') && has_cases(e) {
        return None;
    }
    let mut out = [C::new(0.0, 0.0)];
    Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
    let v = out[0];
    // 途中の値が実数でない式（√−2·√−3）に、複素数の計算の値を出さない
    if (v.re.is_nan() || v.im.is_nan()) && crate::equation::not_real_by_d11(e, params) {
        return None;
    }
    // 展開の段で 1 つの数に畳まれた式 (sin(π/6) − 1/2)/10⁻¹² は、書いた式の形で見る
    let raw = written(e, source);
    let e = raw.as_ref().unwrap_or(e);
    // 何百個もつないだ和は、幅を再帰で測るとスタックに入らない（画面の計算は 4 MB）
    if e.depth() > DEEP {
        return None;
    }
    let wide = spread(e, params).map_or(has_waves(e) || v.im != 0.0, |i| i.hi - i.lo > SHORT * v.norm());
    let short = (has_sum(e) || has_waves(e)) && wide || has_waves(e) && rounded_literal(e);
    if !short {
        return None;
    }
    let long = crate::exact::fractions::long_integers(source);
    let (t, _) = crate::exact::evaluate_term(long.as_deref().unwrap_or(source), params).ok()?;
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let b = crate::exact::ball::value(&t, 128).ok().filter(crate::exact::ball::Ball::is_real)?;
    let w = b.to_f64().0;
    // 桁が足りていた値は、そのまま
    (w.is_finite() && !((v - w).norm() <= SHORT * w.abs())).then_some(w)
}

/// 展開の段で 1 つの数に畳まれた式 `e` の、書いたままの形（丸めの幅を見るため）。畳まれていなければ None
fn written(e: &Expr, source: &str) -> Option<Expr> {
    if !matches!(e, Expr::Num(_)) {
        return None;
    }
    crate::parser::parse_with(source, &crate::expand::names()).ok()
}

/// 場合分けを含む式か
fn has_cases(e: &Expr) -> bool {
    match e {
        Expr::Bin(_, a, b) => has_cases(a) || has_cases(b),
        Expr::Neg(a) => has_cases(a),
        Expr::Call(f, v) => matches!(f, Func::Piece) || v.iter().any(has_cases),
        _ => false,
    }
}

/// 三角関数を含む式か（引数の小さなずれが、値では大きくなる）
fn has_waves(e: &Expr) -> bool {
    match e {
        Expr::Bin(_, a, b) => has_waves(a) || has_waves(b),
        Expr::Neg(a) => has_waves(a),
        Expr::Call(f, v) => matches!(f, Func::Sin | Func::Cos | Func::Tan) || v.iter().any(has_waves),
        _ => false,
    }
}

/// f64 で計算すると、画面に出す桁より丸めの幅のほうが広い定数の式か（組は 1 つでもあれば）
pub(crate) fn short_of_digits(e: &Expr, params: &Params) -> bool {
    if let Expr::Tuple(items) = e {
        return items.iter().any(|a| short_of_digits(a, params));
    }
    has_sum(e) && spread(e, params).is_some_and(|i| i.hi - i.lo > SHORT * i.lo.abs().max(i.hi.abs()))
}

/// f64 で計算したときの丸めの幅（足し引きの無い式・見積もれない式は 0）
pub(crate) fn rounding_width(e: &Expr, params: &Params) -> f64 {
    if !has_sum(e) {
        return 0.0;
    }
    spread(e, params).map_or(0.0, |i| i.hi - i.lo)
}

/// 足し引きのある式か（桁落ちは足し引きだけで起きる）
fn has_sum(e: &Expr) -> bool {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => true,
        Expr::Bin(_, a, b) => has_sum(a) || has_sum(b),
        Expr::Neg(a) => has_sum(a),
        Expr::Call(_, v) => v.iter().any(has_sum),
        _ => false,
    }
}

/// 桁落ちで f64 の桁が足りない式 $2^{100}+1-2^{100}$ の、厳密の道でまとめてから計算した値（図と同じまとめ方。文書 22 の RC16）。
/// 桁が足りている・まとめられないなら None
fn settled(e: &Expr, z: C, params: &Params) -> Option<C> {
    if z.im != 0.0 || !z.re.is_finite() || !has_sum(e) {
        return None;
    }
    let wide = |i: DecInterval, x: f64| i.hi - i.lo > SHORT * x.abs();
    if !wide(spread(e, params)?, z.re) {
        return None;
    }
    let better = crate::claim::combined_value(e, params)?.expr;
    let prog = Program::compile_with(&better, &[], params).ok()?;
    let mut out = [C::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    let sure = out[0].re == 0.0 || !has_sum(&better) || spread(&better, params).is_some_and(|i| !wide(i, out[0].re));
    (out[0].re.is_finite() && out[0].im == 0.0 && sure).then_some(out[0])
}

/// 値が整数で跳ぶ関数の引数が、f64 では整数のすぐそば（相対 10⁻¹²）で、どちら側か決まらない式 $\lfloor\frac{0.3}{0.1}\rfloor$ の、厳密の道で計算した値。
/// 引数が離れている・厳密に計算できないなら None
fn stepped(e: &Expr, params: &Params) -> Option<C> {
    use crate::functions::Func;
    fn on_edge(e: &Expr, params: &Params) -> bool {
        let near = |a: &Expr| {
            if matches!(a, Expr::Num(_)) {
                return false;
            }
            let Ok(p) = Program::compile_with(a, &[], params) else { return false };
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            let v = out[0].re;
            out[0].im == 0.0 && v.is_finite() && (v - v.round()).abs() <= 1e-12 * v.abs().max(1.0)
        };
        match e {
            Expr::Call(f, a) => (matches!(f, Func::Floor | Func::Ceil | Func::Mod | Func::Round) && a.iter().any(near)) || a.iter().any(|x| on_edge(x, params)),
            Expr::Bin(_, a, b) => on_edge(a, params) || on_edge(b, params),
            Expr::Neg(a) => on_edge(a, params),
            _ => false,
        }
    }
    if !on_edge(e, params) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let (t, _) = crate::exact::with_work_limit(200_000, || crate::exact::convert::Converter::new(&defs, params).term(e));
    let b = crate::exact::ball::value(&t.ok().filter(|t| t.is_number())?, 64).ok()?;
    b.is_real().then(|| C::new(b.to_f64().0, 0.0)).filter(|v| v.re.is_finite())
}

/// 2^53 以上の整数の字句（下の桁が丸まっているかもしれない）を含むか
fn rounded_literal(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite() && v.fract() == 0.0 && v.abs() >= 9_007_199_254_740_992.0,
        Expr::Neg(a) => rounded_literal(a),
        Expr::Bin(_, a, b) => rounded_literal(a) || rounded_literal(b),
        Expr::Call(_, v) | Expr::Tuple(v) => v.iter().any(rounded_literal),
        _ => false,
    }
}

/// 定数の式 `source` を f64 で計算した値の幅の中に、値 `v` があるか（f64 の値との違いは、桁落ちで説明がつく）
pub(crate) fn within_rounding(source: &str, params: &Params, v: f64) -> bool {
    let Ok(e) = crate::equation::constant_expression(source, params) else { return false };
    spread(written(&e, source).as_ref().unwrap_or(&e), params).is_some_and(|i| i.lo <= v && v <= i.hi)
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
    let numeric = numeric || es.iter().any(rounded_literal);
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
