//! 決めていない関数の性質の間の含意: $f$ は微分可能 $\Rightarrow f$ は連続（真）・$f$ は連続 $\Rightarrow f$ は一様連続（偽。$[a,b]$ でなら真）・
//! $f'(x)>0\Rightarrow f$ は狭義単調増加・$f_n\rightrightarrows f\Rightarrow f_n\to f$・$f_n$ は連続$,\ f_n\rightrightarrows f\Rightarrow f$ は連続。
//! $\varepsilon$–$\delta$ の定義の文との同値 $f$ は $x=a$ で連続 $\Leftrightarrow\forall\varepsilon>0\,\exists\delta>0\,\forall x\,(\dots)$ も。
//!
//! 1. 文を、関数 1 つ（関数の列 1 つ）の性質の並びにする。$\varepsilon$–$\delta$ の文は、量化の順から、どの性質の定義かを読む
//! 2. 条件の性質を全部持ち、結論の性質を持たない関数（[`EXAMPLES`]。性質は手で確かめた表）があれば偽
//! 3. 条件から、教科書の定理（[`RULES`]）をたどって結論が出れば真
//! 4. どちらでもなければ「決められません」
//!
//! $f$ を決めた行があれば、ここでは読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 性質
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum P {
    Continuous,
    Uniformly,
    Lipschitz,
    Differentiable,
    /// 導関数が連続
    Smooth,
    /// 導関数が有界
    BoundedSlope,
    Bounded,
    Up,
    Down,
    StrictUp,
    StrictDown,
    Integrable,
    Largest,
    Smallest,
    Constant,
    Convex,
    /// 導関数の符号
    SlopePositive,
    SlopeNonnegative,
    SlopeNegative,
    SlopeNonpositive,
    SlopeZero,
    Injective,
    /// 2 階の導関数 ≥ 0
    Bent,
    // 1 点 a で
    LimitAt,
    ContinuousAt,
    DifferentiableAt,
    /// a の近くで定数
    FlatAt,
    SlopeZeroAt,
    ExtremumAt,
    // 関数の列
    Uniform,
    Pointwise,
    EachContinuous,
    LimitContinuous,
    SwapIntegral,
    EachBounded,
    LimitBounded,
}
use P::*;

/// 定義域
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum On {
    /// 閉区間
    Closed,
    /// 有界な開区間
    Open,
    /// 数直線の全部・区間を書いていない
    Line,
}

/// 教科書の定理: 定義域（None はどこでも）・条件・結論
const RULES: &[(Option<On>, &[P], P)] = &[
    (None, &[Uniformly], Continuous),
    (None, &[Lipschitz], Uniformly),
    (None, &[Differentiable], Continuous),
    (None, &[Smooth], Differentiable),
    (None, &[BoundedSlope], Differentiable),
    (None, &[BoundedSlope], Lipschitz),
    (None, &[Lipschitz, Differentiable], BoundedSlope),
    (Some(On::Closed), &[Smooth], BoundedSlope),
    (Some(On::Closed), &[Continuous], Uniformly),
    (Some(On::Closed), &[Continuous], Bounded),
    (Some(On::Closed), &[Continuous], Largest),
    (Some(On::Closed), &[Continuous], Smallest),
    (Some(On::Closed), &[Continuous], Integrable),
    (Some(On::Closed), &[Up], Integrable),
    (Some(On::Closed), &[Down], Integrable),
    (Some(On::Closed), &[Up], Bounded),
    (Some(On::Closed), &[Down], Bounded),
    (Some(On::Closed), &[Integrable], Bounded),
    (Some(On::Open), &[Uniformly], Bounded),
    (None, &[Largest, Smallest], Bounded),
    (None, &[StrictUp], Up),
    (None, &[StrictDown], Down),
    (None, &[StrictUp], Injective),
    (None, &[StrictDown], Injective),
    (None, &[Constant], Smooth),
    (None, &[Constant], SlopeZero),
    (None, &[Constant], Up),
    (None, &[Constant], Down),
    (None, &[Constant], Largest),
    (None, &[Constant], Smallest),
    (None, &[Constant], Convex),
    (None, &[Up, Down], Constant),
    (None, &[SlopeZero], Constant),
    (None, &[SlopePositive], StrictUp),
    (None, &[SlopePositive], SlopeNonnegative),
    (None, &[SlopeNonnegative], Up),
    (None, &[SlopeNonnegative], Differentiable),
    (None, &[SlopeNegative], StrictDown),
    (None, &[SlopeNegative], SlopeNonpositive),
    (None, &[SlopeNonpositive], Down),
    (None, &[SlopeNonpositive], Differentiable),
    (None, &[Up, Differentiable], SlopeNonnegative),
    (None, &[Down, Differentiable], SlopeNonpositive),
    (None, &[Bent], Convex),
    (None, &[Bent], Differentiable),
    (Some(On::Open), &[Convex], Continuous),
    (Some(On::Line), &[Convex], Continuous),
    (None, &[Continuous], ContinuousAt),
    (None, &[Differentiable], DifferentiableAt),
    (None, &[DifferentiableAt], ContinuousAt),
    (None, &[ContinuousAt], LimitAt),
    (None, &[FlatAt], ContinuousAt),
    (None, &[FlatAt], DifferentiableAt),
    (None, &[DifferentiableAt, ExtremumAt], SlopeZeroAt),
    (None, &[SlopeZeroAt], DifferentiableAt),
    (None, &[Uniform], Pointwise),
    (None, &[Uniform, EachContinuous], LimitContinuous),
    // 積分と書いてあるので、どの f_n も積分できる
    (None, &[Uniform], SwapIntegral),
    (None, &[Uniform, EachBounded], LimitBounded),
];

/// 反例の関数: 定義域・見せ方・持っている性質（書いていない性質は、持っていない）。点は a = 0（開区間・閉区間では中の点）
const EXAMPLES: &[(On, &str, &[P])] = &[
    (On::Line, "f(x) = x²", &[Continuous, Differentiable, Smooth, Smallest, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt, ExtremumAt]),
    (On::Line, "f(x) = |x|", &[Continuous, Uniformly, Lipschitz, Smallest, Convex, LimitAt, ContinuousAt, ExtremumAt]),
    (On::Line, "f(x) = x³", &[Continuous, Differentiable, Smooth, Up, StrictUp, Injective, SlopeNonnegative, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Line, "f(x) = −x³", &[Continuous, Differentiable, Smooth, Down, StrictDown, Injective, SlopeNonpositive, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Line, "f(x) = ∛x", &[Continuous, Uniformly, Up, StrictUp, Injective, LimitAt, ContinuousAt]),
    (On::Line, "f(x) = sin x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Largest, Smallest, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Line, "f(x) = arctan x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Line, "f(x) = −arctan x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Down, StrictDown, Injective, SlopeNegative, SlopeNonpositive, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Line, "f(x) = sin(x²)", &[Continuous, Differentiable, Smooth, Bounded, Largest, Smallest, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt, ExtremumAt]),
    (On::Line, "f(x) = x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Line, "f(x) = eˣ", &[Continuous, Differentiable, Smooth, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Line, "f(x) = (x ≥ 0 なら 1、x < 0 なら 0)", &[Bounded, Up, Largest, Smallest]),
    (On::Line, "f(x) = (x ≠ 0 なら 0、x = 0 なら 1)", &[Bounded, Largest, Smallest, LimitAt, ExtremumAt]),
    (On::Line, "f(x) = x² sin(1/x)、f(0) = 0", &[Continuous, Differentiable, Uniformly, Lipschitz, BoundedSlope, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Line, "f(x) = (x が有理数なら 1、無理数なら 0)", &[Bounded, Largest, Smallest]),
    (On::Line, "f(x) = 1", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Up, Down, Largest, Smallest, Constant, Convex, Bent, SlopeZero, SlopeNonnegative, SlopeNonpositive, LimitAt, ContinuousAt, DifferentiableAt, FlatAt, SlopeZeroAt, ExtremumAt]),
    // [−1, 1]
    (On::Closed, "[−1, 1] で f(x) = |x|", &[Continuous, Uniformly, Lipschitz, Bounded, Integrable, Largest, Smallest, Convex, LimitAt, ContinuousAt, ExtremumAt]),
    (On::Closed, "[−1, 1] で f(x) = ∛x", &[Continuous, Uniformly, Bounded, Integrable, Largest, Smallest, Up, StrictUp, Injective, LimitAt, ContinuousAt]),
    (On::Closed, "[−1, 1] で f(x) = x³", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Integrable, Largest, Smallest, Up, StrictUp, Injective, SlopeNonnegative, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Closed, "[−1, 1] で f(x) = −x³", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Integrable, Largest, Smallest, Down, StrictDown, Injective, SlopeNonpositive, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Closed, "[−1, 1] で f(x) = x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Integrable, Largest, Smallest, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Closed, "[−1, 1] で f(x) = x²", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Integrable, Largest, Smallest, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt, ExtremumAt]),
    (On::Closed, "[−1, 1] で f(x) = (x ≥ 0 なら 1、x < 0 なら 0)", &[Bounded, Integrable, Up, Largest, Smallest]),
    (On::Closed, "[−1, 1] で f(x) = x² sin(1/x²)、f(0) = 0", &[Continuous, Uniformly, Differentiable, Bounded, Integrable, Largest, Smallest, LimitAt, ContinuousAt, DifferentiableAt, SlopeZeroAt]),
    (On::Closed, "[−1, 1] で f(x) = (x が有理数なら 1、無理数なら 0)", &[Bounded, Largest, Smallest]),
    (On::Closed, "[−1, 1] で f(x) = 1/x、f(0) = 0", &[Injective]),
    (On::Closed, "[−1, 1] で f(x) = 1", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Integrable, Largest, Smallest, Up, Down, Constant, Convex, Bent, SlopeZero, SlopeNonnegative, SlopeNonpositive, LimitAt, ContinuousAt, DifferentiableAt, FlatAt, SlopeZeroAt, ExtremumAt]),
    // (0, 1)
    (On::Open, "(0, 1) で f(x) = 1/x", &[Continuous, Differentiable, Smooth, Down, StrictDown, Injective, SlopeNegative, SlopeNonpositive, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Open, "(0, 1) で f(x) = −1/x", &[Continuous, Differentiable, Smooth, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Open, "(0, 1) で f(x) = sin(1/x)", &[Continuous, Differentiable, Smooth, Bounded, Largest, Smallest, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Open, "(0, 1) で f(x) = x", &[Continuous, Uniformly, Lipschitz, Differentiable, Smooth, BoundedSlope, Bounded, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, Convex, Bent, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Open, "(0, 1) で f(x) = √x", &[Continuous, Uniformly, Differentiable, Smooth, Bounded, Up, StrictUp, Injective, SlopePositive, SlopeNonnegative, LimitAt, ContinuousAt, DifferentiableAt]),
    (On::Open, "(0, 1) で f(x) = |x − 1/2|", &[Continuous, Uniformly, Lipschitz, Bounded, Smallest, Convex, LimitAt, ContinuousAt, ExtremumAt]),
    (On::Open, "(0, 1) で f(x) = (x ≥ 1/2 なら 1、x < 1/2 なら 0)", &[Bounded, Up, Largest, Smallest]),
];

/// 関数の列の反例（[0, 1] の上）
const LISTS: &[(&str, &[P])] = &[
    ("[0, 1] で f_n(x) = xⁿ（f(1) = 1、ほかでは 0）", &[Pointwise, EachContinuous, EachBounded, LimitBounded, SwapIntegral]),
    ("[0, 1] で f_n(x) = 2nx e^(−nx²)、f(x) = 0", &[Pointwise, EachContinuous, EachBounded, LimitContinuous, LimitBounded]),
    ("[0, 1] で f_n(x) = nx/(1 + n²x²)、f(x) = 0", &[Pointwise, EachContinuous, EachBounded, LimitContinuous, LimitBounded, SwapIntegral]),
    ("f_n(x) = (x が有理数なら 1/n、無理数なら 0)、f(x) = 0", &[Pointwise, Uniform, EachBounded, LimitContinuous, LimitBounded, SwapIntegral]),
    ("(0, 1] で f_n(x) = min(n, 1/x)、f(x) = 1/x", &[Pointwise, EachContinuous, EachBounded, LimitContinuous]),
    ("f_n(x) = (x が有理数なら 1、無理数なら 0)、f = f_n", &[Pointwise, Uniform, EachBounded, LimitBounded, SwapIntegral]),
    ("[0, 1] で f_n(x) = (−1)^n、f(x) = 0", &[EachContinuous, EachBounded, LimitContinuous, LimitBounded]),
];

const WORDS: &[(&str, P)] = &[
    ("一様連続", Uniformly),
    ("リプシッツ連続", Lipschitz),
    ("リプシッツ", Lipschitz),
    ("連続的微分可能", Smooth),
    ("連続的に微分可能", Smooth),
    ("連続微分可能", Smooth),
    ("C^1級", Smooth),
    ("C^(1)級", Smooth),
    ("微分可能", Differentiable),
    ("連続", Continuous),
    ("有界", Bounded),
    ("狭義単調増加", StrictUp),
    ("狭義単調減少", StrictDown),
    ("単調増加", Up),
    ("広義単調増加", Up),
    ("単調減少", Down),
    ("広義単調減少", Down),
    ("リーマン積分可能", Integrable),
    ("積分可能", Integrable),
    ("可積分", Integrable),
    ("最大値を持つ", Largest),
    ("最大値をもつ", Largest),
    ("最小値を持つ", Smallest),
    ("最小値をもつ", Smallest),
    ("定数関数", Constant),
    ("定数", Constant),
    ("一定", Constant),
    ("下に凸", Convex),
    ("凸関数", Convex),
    ("凸", Convex),
    ("単射", Injective),
];

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

fn at_point(p: P) -> Option<P> {
    Some(match p {
        Continuous => ContinuousAt,
        Differentiable => DifferentiableAt,
        _ => return None,
    })
}

/// 読んだ部品: 関数の名前・性質（否定なら false）・定義域（書いていなければ None）
struct Said {
    name: String,
    property: P,
    truth: bool,
    on: Option<On>,
}

fn domain(t: &str) -> Option<On> {
    let t = t.trim_start_matches("区間");
    if matches!(t, "ℝ" | "(-∞,∞)") {
        return Some(On::Line);
    }
    let inner = |a: char, b: char| t.strip_prefix(a).and_then(|r| r.strip_suffix(b)).is_some_and(|r| r.contains(',') && !r.contains('∞'));
    if inner('[', ']') {
        return Some(On::Closed);
    }
    inner('(', ')').then_some(On::Open)
}

/// 関数の名前。`f`・`f(x)`・`関数f`、列 `f_(n)`
fn function(t: &str) -> Option<(String, bool)> {
    let t = t.trim_start_matches("関数列").trim_start_matches("関数").trim_start_matches("各");
    let t = t.strip_suffix("(x)").unwrap_or(t);
    let t = t.strip_prefix("@fracpart(").and_then(|r| r.strip_suffix(')')).unwrap_or(t);
    if t.chars().count() == 1 && t.contains(|c: char| "fghuvFGH".contains(c)) {
        return Some((t.into(), false));
    }
    let (n, k) = t.split_once("_(")?;
    (n.chars().count() == 1 && n.contains(|c: char| "fghuF".contains(c)) && matches!(k, "n)" | "k)")).then(|| (n.into(), true))
}

/// 部品 1 つ
fn said(text: &str) -> Option<Said> {
    let t = bare(text.trim());
    if let Some(r) = t.strip_prefix('¬') {
        return said(r).map(|s| Said { truth: !s.truth, ..s });
    }
    if t.starts_with("@forall") || t.starts_with("@exists") {
        return defined(t);
    }
    let t = tight(t);
    // f(x) は [a,b] で 連続
    if let Some(at) = outside(&t, |c| c == 'は' || c == 'が').first().map(|x| x.0) {
        let (head, rest) = (&t[..at], &t[at + 'は'.len_utf8()..]);
        let (rest, truth) = ["ではない", "でない", "とは限らない"].iter().find_map(|w| rest.strip_suffix(w)).map_or((rest, true), |r| (r, false));
        let rest = rest.trim_end_matches("である").trim_end_matches("する");
        let (name, list) = function(head)?;
        // f に一様収束
        if list {
            if let Some((to, kind)) = rest.split_once('に') {
                let kind = match kind {
                    "一様収束" => Uniform,
                    "各点収束" => Pointwise,
                    _ => return None,
                };
                function(to).filter(|f| !f.1)?;
                return Some(Said { name, property: kind, truth, on: None });
            }
        }
        let (on, word) = match rest.split_once('で') {
            Some((a, w)) if w.chars().next().is_some() && !a.is_empty() => (Some(a), w),
            _ => (None, rest),
        };
        let word = word.trim_start_matches('、');
        // x=a で
        if let Some(a) = on.and_then(|o| o.strip_prefix("x=").or_else(|| o.strip_prefix('点'))) {
            (a.chars().count() == 1 && a.contains(|c: char| "abcp".contains(c))).then_some(())?;
            let property = match word {
                "極大" | "極小" | "極値をとる" | "極値を取る" => ExtremumAt,
                w => at_point(WORDS.iter().find(|x| x.0 == w)?.1)?,
            };
            return (!list).then_some(Said { name, property, truth, on: None });
        }
        let property = WORDS.iter().find(|x| x.0 == word)?.1;
        let on = match on {
            Some(o) => Some(domain(o)?),
            None => None,
        };
        let property = match (list, property) {
            (false, p) => p,
            (true, Continuous) => EachContinuous,
            (true, Bounded) => EachBounded,
            _ => return None,
        };
        return Some(Said { name, property, truth, on });
    }
    // f'(x) > 0・f''(x) ≥ 0
    for name in ["f", "g", "h", "F"] {
        let Some(rest) = t.strip_prefix(name) else { continue };
        let property = match rest.replace("<=", "≤").replace(">=", "≥").as_str() {
            "'(x)>0" => SlopePositive,
            "'(x)≥0" => SlopeNonnegative,
            "'(x)<0" => SlopeNegative,
            "'(x)≤0" => SlopeNonpositive,
            "'(x)=0" => SlopeZero,
            "''(x)≥0" => Bent,
            "'(a)=0" => SlopeZeroAt,
            _ => return limit_at(&t, name),
        };
        return Some(Said { name: name.into(), property, truth: true, on: None });
    }
    limit_at(&t, "f").or_else(|| swapped(&t))
}

/// $\lim_{x\to a}f(x)=f(a)$
fn limit_at(t: &str, name: &str) -> Option<Said> {
    let same = t == format!("@lim(x,a){name}(x)={name}(a)") || t == format!("@lim(h,0){name}(a+h)={name}(a)");
    same.then(|| Said { name: name.into(), property: ContinuousAt, truth: true, on: None })
}

/// $\lim_{n\to\infty}\int f_n=\int f$
fn swapped(t: &str) -> Option<Said> {
    let t = t.strip_prefix("@lim(n,∞)")?;
    let (l, r) = t.split_once('=')?;
    let (l, r) = (bare(l).strip_prefix("@int(x,")?, bare(r).strip_prefix("@int(x,")?);
    let (on, body) = l.split_once(")(")?;
    let (to, whole) = r.split_once(")(")?;
    let (name, list) = function(body.strip_suffix(')')?)?;
    (on == to && list && !on.contains('∞') && whole == format!("{name}(x))")).then_some(Said { name, property: SwapIntegral, truth: true, on: Some(On::Closed) })
}

/// $\varepsilon$–$\delta$ の文が、どの性質の定義か
fn defined(t: &str) -> Option<Said> {
    let mut q: Vec<(bool, String, String)> = Vec::new();
    let mut rest = t.trim();
    while let Some((exists, r)) = rest.strip_prefix("@forall").map(|r| (false, r)).or_else(|| rest.strip_prefix("@exists").map(|r| (true, r))) {
        let end = matching(r).filter(|_| r.starts_with('('))?;
        let inside = tight(&r[1..end]);
        let (v, set) = match inside.split_once('∈') {
            Some((v, s)) => (v.to_string(), s.to_string()),
            None => match inside.split(',').collect::<Vec<_>>().as_slice() {
                [v] => (v.to_string(), String::new()),
                [v, a, b] => (v.to_string(), format!("[{a},{b}]")),
                _ => return None,
            },
        };
        q.push((exists, crate::views::unwritten(&v).to_string(), set));
        rest = r[end + 1..].trim_start();
    }
    let body = bare(rest);
    let parts = split(body, |c| c == '⇒');
    let kind = |v: &str| match v {
        "varepsilon" | "epsilon" => 'e',
        "delta" => 'd',
        "a" | "c" | "x_0" | "x0" => 'a',
        "L" | "M" | "K" | "C" => 'L',
        "x" | "y" | "z" | "t" => 'x',
        _ => '?',
    };
    let order: String = q.iter().map(|h| kind(&h.1)).collect();
    let signs: String = q.iter().map(|h| if h.0 { '∃' } else { '∀' }).collect();
    // 動く点の範囲（どれも同じか、書いていない）
    let sets: Vec<&String> = q.iter().filter(|h| matches!(kind(&h.1), 'x' | 'a')).map(|h| &h.2).collect();
    if sets.windows(2).any(|w| w[0] != w[1]) || q.iter().any(|h| matches!(kind(&h.1), 'e' | 'd') && h.2 != "(0,∞)") {
        return None;
    }
    let on = match sets.first().map(|s| s.as_str()) {
        None | Some("") => None,
        Some(s) => Some(domain(s)?),
    };
    let moving: Vec<&String> = q.iter().filter(|h| kind(&h.1) == 'x').map(|h| &h.1).collect();
    // リプシッツ: ∃L ∀x,y |f(x)−f(y)| ≤ L|x−y|
    if let ([one], "Lxx", "∃∀∀") = (parts.as_slice(), order.as_str(), signs.as_str()) {
        let t = tight(one).replace("<=", "≤");
        let (l, r) = t.split_once('≤')?;
        let (x, y, k) = (moving[0], moving[1], &q[0].1);
        let name = tight(l).strip_prefix("abs(")?.chars().next()?.to_string();
        let gap = [format!("abs({name}({x})-{name}({y}))"), format!("abs({name}({y})-{name}({x}))")];
        let wide = [format!("{k}abs({x}-{y})"), format!("{k}abs({y}-{x})")];
        return (function(&name).is_some() && gap.contains(&l.to_string()) && wide.contains(&r.to_string())).then_some(Said { name, property: Lipschitz, truth: true, on });
    }
    // 条件 ⇒ 結論、または否定の形 条件 ∧ 結論の否定
    let negative = parts.len() == 1;
    let both = split(body, |c| c == '∧');
    let (given, then) = match (parts.as_slice(), both.as_slice()) {
        ([a, b], _) => (tight(bare(a)), tight(bare(b))),
        (_, [a, b]) => (tight(bare(a)), tight(bare(b))),
        _ => return None,
    };
    let then = then.replace("<=", "≤").replace(">=", "≥");
    let (gap, size) = if negative { then.split_once('≥').or_else(|| then.split_once('>'))? } else { then.split_once('<').or_else(|| then.split_once('≤'))? };
    if !matches!(size, "{varepsilon}" | "{epsilon}" | "varepsilon" | "epsilon") {
        return None;
    }
    let inner = gap.strip_prefix("abs(")?.strip_suffix(')')?;
    let (l, r) = inner.split_once(")-").map(|(l, r)| (format!("{l})"), r.to_string()))?;
    let name = l.chars().next()?.to_string();
    function(&name)?;
    let arg = |t: &str| t.strip_prefix(&format!("{name}(")).and_then(|r| r.strip_suffix(')')).map(crate::views::unwritten).map(|s| s.to_string());
    let (x, y) = (arg(&l)?, arg(&r));
    let y = y?;
    let near = |t: &str| ["{delta}", "delta"].iter().any(|d| [format!("abs({x}-{y})<{d}"), format!("abs({y}-{x})<{d}")].iter().any(|s| *s == t || format!("0<{s}") == t));
    if !near(&given.replace("{x_0}", "x_0")) || !moving.contains(&&x) {
        return None;
    }
    let signs = if negative { signs.chars().map(|c| if c == '∃' { '∀' } else { '∃' }).collect() } else { signs };
    let property = match (order.as_str(), signs.as_str(), moving.len()) {
        // a は決まった点
        ("edx", "∀∃∀", 1) if kind(&y) == 'a' => ContinuousAt,
        ("aedx" | "eadx", "∀∀∃∀", 1) => Continuous,
        ("xedx" | "exdx", "∀∀∃∀", 2) => Continuous,
        ("edxx" | "edxa" | "edax", "∀∃∀∀", _) => Uniformly,
        ("dex" | "dxe", "∃∀∀", 1) if kind(&y) == 'a' => FlatAt,
        _ => return None,
    };
    Some(Said { name, property, truth: !negative, on })
}

fn told(t: &str, sheet: &Sheet) -> Option<Found> {
    let quick = ["は", "が", "@lim(", "∃", "@exists("].iter().any(|w| t.contains(w)) && (t.contains('⇒') || t.contains('⇔'));
    if !quick || t.contains([';', '⟦', '⦃']) {
        return None;
    }
    let same = split(t, |c| c == '⇔');
    if same.len() > 2 {
        return None;
    }
    let sides: Vec<&str> = if same.len() == 2 { same.clone() } else {
        // 結論が ε–δ の文のときの、中の ⇒ は括弧の外に出ている
        let at = outside(t, |c| c == '⇒').first()?.0;
        vec![&t[..at], &t[at + '⇒'.len_utf8()..]]
    };
    let whole = |s: &str| -> Option<Vec<Said>> {
        if s.trim_start().starts_with("@forall") || s.trim_start().starts_with("@exists") {
            return Some(vec![said(s)?]);
        }
        split(bare(s), |c| c == ',' || c == '∧').into_iter().map(said).collect()
    };
    let (a, b) = (whole(sides[0])?, whole(sides[1])?);
    let names: Vec<&String> = a.iter().chain(&b).map(|s| &s.name).collect();
    if names.windows(2).any(|w| w[0] != w[1]) {
        return None;
    }
    let name = names[0].clone();
    if sheet.params.contains_key(&name) || crate::expand::is_defined(&name) || sheet.lines.iter().any(|l| l.trim() != t && l.split_once(['=', ':', '∈']).is_some_and(|(h, _)| crate::generic::uses(h, &name))) {
        return None;
    }
    // 定義域は、どの部品も同じか、書いていない（条件で [a,b]、結論で省く書き方もある）
    let mut all: Vec<On> = a.iter().chain(&b).filter_map(|s| s.on).collect();
    // [a,b] で連続、(a,b) で微分可能 は、閉区間の上の話
    let mixed = all.contains(&On::Closed) && all.contains(&On::Open);
    all.sort_by_key(|o| *o as u8);
    all.dedup();
    let on = match all.as_slice() {
        [] => On::Line,
        [o] => *o,
        _ if mixed => return None,
        _ => return None,
    };
    let lists = a.iter().chain(&b).any(|s| matches!(s.property, Uniform | Pointwise | EachContinuous | SwapIntegral | EachBounded));
    // 列の文の「f は連続」は、極限の関数
    let turn = |s: &Said| match s.property {
        Continuous if lists => LimitContinuous,
        Bounded if lists => LimitBounded,
        p => p,
    };
    let pair = |v: &[Said]| v.iter().map(|s| (turn(s), s.truth)).collect::<Vec<_>>();
    let (a, b) = (pair(&a), pair(&b));
    let one = implied(&a, &b, on, lists);
    if same.len() < 2 {
        return Some(one);
    }
    Some(match (one, implied(&b, &a, on, lists)) {
        (Found::False(t), _) | (_, Found::False(t)) => Found::False(t),
        (Found::True, Found::True) => Found::True,
        _ => Found::Open,
    })
}

enum Found {
    True,
    False(String),
    Open,
}

fn implied(given: &[(P, bool)], then: &[(P, bool)], on: On, lists: bool) -> Found {
    let fits = |has: &[P]| given.iter().all(|(p, t)| has.contains(p) == *t) && then.iter().any(|(p, t)| has.contains(p) != *t);
    if lists {
        if let Some((text, _)) = LISTS.iter().find(|e| fits(e.1)) {
            return Found::False((*text).into());
        }
    } else if let Some((_, text, _)) = EXAMPLES.iter().find(|e| e.0 == on && fits(e.2)) {
        return Found::False((*text).into());
    }
    // 対偶: 否定の結論は、それを条件に足して矛盾を探す
    let reach = |from: &[P]| {
        let mut known: Vec<P> = from.to_vec();
        loop {
            let new: Vec<P> = RULES.iter().filter(|(o, need, out)| o.is_none_or(|o| o == on) && !known.contains(out) && need.iter().all(|p| known.contains(p))).map(|r| r.2).collect();
            if new.is_empty() {
                return known;
            }
            known.extend(new);
        }
    };
    let yes: Vec<P> = given.iter().filter(|g| g.1).map(|g| g.0).collect();
    let no: Vec<P> = given.iter().filter(|g| !g.1).map(|g| g.0).collect();
    let all = then.iter().all(|(p, t)| {
        if *t {
            reach(&yes).contains(p)
        } else {
            let mut more = yes.clone();
            more.push(*p);
            let found = reach(&more);
            no.iter().any(|n| found.contains(n))
        }
    });
    if all { Found::True } else { Found::Open }
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    Ok(told(t, sheet).map(|f| {
        let list = t.contains("_(");
        let who = if list { "どの関数の列" } else { "どの関数" };
        let kind = match f {
            Found::True => format!("成り立つ（真）。{who}でも"),
            Found::False(at) => format!("成り立たない（偽）。反例: {at}"),
            Found::Open => "真か偽か、この方法では決められません".into(),
        };
        answer(Answer { kind, latex: String::new() })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表の反例が、定理に反していないか（性質の表の書き間違いを見つける）
    #[test]
    fn examples_obey_the_theorems() {
        for (on, text, has) in EXAMPLES {
            for (o, need, out) in RULES {
                if o.is_none_or(|o| o == *on) && need.iter().all(|p| has.contains(p)) {
                    assert!(has.contains(out), "{text}: {need:?} なのに {out:?} でない");
                }
            }
        }
        for (text, has) in LISTS {
            for (o, need, out) in RULES {
                if o.is_none() && need.iter().all(|p| has.contains(p)) {
                    assert!(has.contains(out), "{text}: {need:?} なのに {out:?} でない");
                }
            }
        }
    }
}
