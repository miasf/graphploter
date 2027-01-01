//! 積分・級数・極限の**値の状態**（文書 41 の D3・CG3）。
//!
//! 答えは「数か、決められないか」の 2 通りではない。[`State`] は、有限の値・有限だが式で書けない値・$+\infty$・$-\infty$・振動・
//! 左右で違う・正の部分と負の部分が両方無限（$\infty-\infty$）を分けて持つ。「まだ決められない」は [`Stop::NotFound`]（理由つき）で、
//! 「値が無いと示せた」とは混ぜない。行の下の文（[`State::reason`]・[`State::told`]）も、足し算・比べ方も、ここの 1 か所で決める。
//!
//! - [`eval`]: 式から状態を求める（積分・主値・有限部分・級数・極限と、その四則）
//! - [`ends`]: 端の近くの振る舞いを、式の極限で調べる（数値の積分が大きくなっただけでは $+\infty$ と言わない）
//! - [`cases`]: 文字の条件つきの答え（$\int_1^\infty x^{-s}dx$ は $s>1$ のとき $\frac1{s-1}$、ほかは $+\infty$）
//! - [`loops`]: 文字で変わる円の上の複素積分の、文字の条件つきの答え・[`root_sums`]: 1 の n 乗根の上の和の、n と k の条件つきの答え
//! - [`parts`]: 主値・有限部分（書いたときだけの約束）
//! - [`row`]: 行の入口。今までの道が答えを出せなかった行だけを受ける（前に出ていた答え・絵は変えない）
//!
//! 等式は、両辺を**別々に**求めて比べる（D4）。片方の辺をもう片方に書き直してから比べない。値の差は、式の形で 0 と示せたときだけ
//! 「等しい」、誤差の範囲つきの計算で 0 を含まないときだけ「違う」と言い、近いだけなら決めない（[`same_value`]）

pub(crate) mod cases;
mod complex_ends;
pub(crate) mod convergence_words;
pub(crate) mod each_letter;
mod families;
mod growth;
mod taylor;
pub(crate) mod ends;
pub(crate) mod eval;
pub(crate) mod exceptions;
mod loops;
pub(crate) mod parts;
pub(crate) mod pointwise;
mod root_sums;
pub(crate) mod row;
pub(crate) mod say;
mod transforms;
mod undefined;
mod waves;

use crate::exact::assume::Assumptions;
use crate::exact::term::{add, neg, sub, Term};
use crate::exact::{angles, ball, commands, latex, simplify, zero_test, Budget};

/// 値の状態
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum State {
    /// 有限の値（式）
    Value(Term),
    /// 有限の値になると示せたが、式では書けない
    Finite,
    /// $+\infty$（真）・$-\infty$（偽）
    Infinite(bool),
    /// どの値にも、$\pm\infty$ にも近づかない
    Oscillates,
    /// 左からと右からで違う
    Sides(Box<State>, Box<State>),
    /// 正の部分と負の部分が、どちらも限りなく大きくなる（$\infty-\infty$）
    Cancels,
    /// 複素積分の経路の上に極がある
    Hits,
}

impl State {
    /// 数か ±∞ か（大小を比べられるか）
    pub(crate) fn ordered(&self) -> bool {
        matches!(self, State::Value(_) | State::Finite | State::Infinite(_))
    }

    /// 符号を反対にする
    pub(crate) fn negated(self) -> State {
        match self {
            State::Value(t) => State::Value(neg(t)),
            State::Infinite(up) => State::Infinite(!up),
            State::Sides(l, r) => State::Sides(Box::new(l.negated()), Box::new(r.negated())),
            s => s,
        }
    }

    /// 足し算。$\infty-\infty$ は消さない
    pub(crate) fn plus(self, other: State) -> State {
        use State::*;
        match (self, other) {
            (Value(a), Value(b)) => Value(add(vec![a, b])),
            // 値の無いものを足しても、値は決まらない
            (Cancels, _) | (_, Cancels) => Cancels,
            (Hits, _) | (_, Hits) => Hits,
            (Oscillates | Sides(..), _) | (_, Oscillates | Sides(..)) => Oscillates,
            (Infinite(a), Infinite(b)) => if a == b { Infinite(a) } else { Cancels },
            (Infinite(a), _) | (_, Infinite(a)) => Infinite(a),
            _ => Finite,
        }
    }

    /// 0 でない数を掛ける（`up` は正か）
    pub(crate) fn scaled(self, by: &Term, up: bool) -> State {
        match self {
            State::Value(t) => State::Value(crate::exact::term::mul(vec![by.clone(), t])),
            s if up => s,
            s => s.negated(),
        }
    }

    /// 値が無い理由の文（「存在しません（…）」の中と、行の下）。有限なら空
    pub(crate) fn reason(&self) -> String {
        match self {
            State::Value(_) | State::Finite => String::new(),
            State::Infinite(true) => "+∞ に発散します".into(),
            State::Infinite(false) => "−∞ に発散します".into(),
            State::Oscillates => "振動して、どの値にも近づきません".into(),
            State::Sides(l, r) => format!("左からは {}、右からは {} に近づきます", l.marked(), r.marked()),
            State::Cancels => "正の部分と負の部分がどちらも限りなく大きくなるので、値が決まりません（∞ − ∞）".into(),
            State::Hits => "経路の上に極があります".into(),
        }
    }

    /// 短い言い方（「左 +∞、右 5」の中。式は使わない）
    pub(crate) fn told(&self) -> String {
        match self {
            State::Value(t) if t.is_number() => number(t),
            State::Value(t) => say::term(t),
            State::Finite => "有限の値".into(),
            State::Infinite(up) => if *up { "+∞" } else { "−∞" }.into(),
            State::Oscillates => "振動して値なし".into(),
            State::Sides(l, r) => format!("左右で違う（左から {}、右から {}）", l.told(), r.told()),
            State::Cancels => "∞ − ∞ に発散して値なし".into(),
            State::Hits => "値なし（経路の上に極がある）".into(),
        }
    }

    /// 式の入った言い方（`$…$` の中は LaTeX）
    pub(crate) fn marked(&self) -> String {
        match self {
            State::Value(t) => format!("${}$", latex::to_latex(t, &latex::Style::default())),
            s => s.told(),
        }
    }
}

/// 数の式の、短い小数の文（整数・分数はそのまま）
pub(crate) fn number(t: &Term) -> String {
    if let Some(q) = t.as_rat() {
        let text = q.to_string().replace('-', "−");
        if text.chars().count() <= 12 {
            return text;
        }
    }
    let s = say::term(t);
    if s.chars().count() <= 14 && !s.contains(['@', '{', '*']) {
        return s;
    }
    match ball::value(t, 64) {
        Ok(b) if b.is_real() => crate::limit::number_text(b.to_f64().0),
        _ => format!("{}（式）", latex::to_engine(t).trim()),
    }
}

/// 差を 0 と示すための簡約の、仕事の量
const SAME_WORK: u64 = 400_000;

/// 2 つの数の式が等しいか。式の形で差が 0 と示せれば真、誤差の範囲つきの値が 0 を含まなければ偽、どちらでもなければ None（近いだけでは決めない）
pub(crate) fn same_value(a: &Term, b: &Term) -> Option<bool> {
    let d = sub(a.clone(), b.clone());
    if d.is_zero() {
        return Some(true);
    }
    if !d.is_number() {
        return None;
    }
    if apart(&d).is_some() {
        return Some(false);
    }
    (shown_zero(&d) || zero_for_every_angle(&d)).then_some(true)
}

/// $\cos1-\cos^2\frac12+\sin^2\frac12$ のように、sin・cos の中が分数だけの数: 角を共通の単位 θ の整数倍に置き換えた式が、どの θ でも 0 なら 0
fn zero_for_every_angle(d: &Term) -> bool {
    use crate::exact::num::as_int;
    use crate::functions::Func;
    const ANGLE: &str = "#angle";
    fn walk(t: &Term, f: &mut dyn FnMut(&Term) -> Option<Term>) -> Term {
        match t {
            Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => Term::Fn(*g, vec![f(&a[0]).unwrap_or_else(|| a[0].clone())]),
            Term::Fn(g, a) => Term::Fn(*g, a.iter().map(|t| walk(t, f)).collect()),
            Term::Add(v) => crate::exact::term::add(v.iter().map(|t| walk(t, f)).collect()),
            Term::Mul(v) => crate::exact::term::mul(v.iter().map(|t| walk(t, f)).collect()),
            Term::Pow(b, e) => crate::exact::term::pow(walk(b, f), walk(e, f)),
            _ => t.clone(),
        }
    }
    let mut angles: Vec<(i64, i64)> = Vec::new();
    walk(d, &mut |a| {
        let q = a.as_rat()?;
        let den = i64::try_from(&crate::exact::num::Int::from(q.denominator().clone())).ok()?;
        let top = as_int(&(q.clone() * crate::exact::num::Rat::from(den))).and_then(|n| i64::try_from(&n).ok())?;
        angles.push((top, den));
        None
    });
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let whole = angles.iter().fold(1i64, |l, a| l.saturating_mul(a.1 / gcd(l, a.1).max(1)));
    if angles.len() < 2 || !(1..=1_000_000).contains(&whole) {
        return false;
    }
    let unit = angles.iter().fold(0, |g, a| gcd(g, a.0.saturating_mul(whole / a.1)));
    // 角の倍率が大きいと、式の展開が重い
    if unit == 0 || angles.iter().any(|a| (a.0.saturating_mul(whole / a.1) / unit).abs() > 24) {
        return false;
    }
    let free = walk(d, &mut |a| {
        let k = as_int(&(a.as_rat()?.clone() * crate::exact::num::Rat::from(whole))).and_then(|n| i64::try_from(&n).ok())? / unit;
        Some(crate::exact::term::mul(vec![Term::int(k), Term::Sym(ANGLE.into())]))
    });
    matches!(crate::exact::zero_test::is_zero(&free, ANGLE), crate::exact::zero_test::Verdict::Zero)
}

/// 数の式の符号（誤差の範囲が 0 を含まないときだけ）
pub(crate) fn apart(d: &Term) -> Option<bool> {
    let v = ball::value(d, 128).ok()?;
    if v.contains_zero() || !v.is_real() {
        // 実数でない差も 0 ではない
        return (!v.contains_zero()).then_some(true);
    }
    Some(v.re.sign() == dashu::base::Sign::Positive)
}

/// 式の形で 0 と示せるか（展開・簡約・根号と三角関数の書き直し）
pub(crate) fn shown_zero(d: &Term) -> bool {
    let zero = |t: &Term| t.is_zero() || zero_test::is_zero(t, "#none") == zero_test::Verdict::Zero;
    if zero(d) {
        return true;
    }
    // 根号・三角関数の代数的数は、値の下界でちょうど決まる（検算 q11）
    if let Some(answer) = crate::exact::with_work_limit(SAME_WORK, || crate::exact::separation::zero(d)).0 {
        return answer;
    }
    let open = commands::expand(d);
    if zero(&open) {
        return true;
    }
    let none = Assumptions::new();
    let logs = commands::expand(&crate::exact::assume::expand_log(&open, &none));
    if zero(&logs) {
        return true;
    }
    let short = simplify::simplify(&logs, &none, simplify::Prefer::Any, &Budget::new(SAME_WORK));
    // 逆三角関数の値の和（マチンの公式など）は、複素数の積の偏角として
    if zero(&short) || zero(&commands::expand(&short)) || d.is_number() && angles::cancel(d, &shown_zero) {
        return true;
    }
    // 特殊関数の値は恒等式で
    crate::exact::special_zero::proved(d)
}

/// 2 つの状態が等しいか。値の無いものは、何とも等しくない
pub(crate) fn same(a: &State, b: &State) -> Option<bool> {
    use State::*;
    match (a, b) {
        (Value(a), Value(b)) => same_value(a, b),
        (Infinite(a), Infinite(b)) => Some(a == b),
        (Value(_) | Finite, Value(_) | Finite) => None,
        _ => Some(false),
    }
}
