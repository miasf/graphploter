//! 2 つの文字の多項式 $p(u,v)$（有理数の係数）が 0 になる所を、誤差なしで分ける。
//!
//! $\det(uA+vB)$ のように全部の項の次数が同じ多項式は、原点を通る直線の集まり（か、原点だけ）になる。
//! $\det=u^2$ のように符号が変わらない所も、根の重なりとして落とさない（格子で符号を見る方法では見えない）。

use crate::equation::format_number;
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::exact::poly::{gcd, rational_roots, Poly};
use crate::exact::roots::real_roots_f64;
use crate::exact::Budget;
use crate::parser::Expr;
use dashu::base::Abs;
use dashu::integer::UBig;

/// 根を探す仕事の量
const WORK: u64 = 4_000_000;

/// 原点を通る直線（向きと、式の文）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Line {
    pub dir: [f64; 2],
    pub text: String,
}

/// 0 になる所
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Zeros {
    /// どこでも 0
    All,
    /// 0 でない定数
    Never,
    /// 原点だけ
    Origin,
    /// 原点を通る直線の集まり
    Lines(Vec<Line>),
    /// 次数のそろわない多項式（曲線。形はここでは言わない）
    Curve,
}

/// 式を、文字 `names` の多項式に（ほかのスライダーは今の値。スライダーの値が短い小数でなければ `None`）
pub(crate) fn polynomial(e: &Expr, names: &[String], params: &Params) -> Option<MPoly> {
    let e = e.substitute(&|v: &str| {
        params.get(v).filter(|c| c.im == 0.0 && !names.iter().any(|n| n == v)).map(|c| if c.re < 0.0 { Expr::Neg(Box::new(Expr::Num(-c.re))) } else { Expr::Num(c.re) })
    });
    crate::textbook::resultants::expanded(&e, names)
}

/// 行列式を、文字 `names` の多項式に
pub(crate) fn determinant(n: usize, items: &[Expr], names: &[String], params: &Params) -> Option<MPoly> {
    let cells = items.iter().map(|e| polynomial(e, names, params)).collect::<Option<Vec<_>>>()?;
    let rows: Vec<Vec<MPoly>> = cells.chunks(n).map(<[MPoly]>::to_vec).collect();
    crate::textbook::resultants::determinant(&rows, names.len())
}

/// 分母が 2 と 5 だけか（有限の小数で書ける）
fn finite_decimal(c: &Rat) -> bool {
    let mut left = c.denominator().clone();
    for p in [2u32, 5] {
        while (&left % p) == 0 && left > UBig::ONE {
            left /= p;
        }
    }
    left == UBig::ONE
}

/// [`number`] が、値をそのまま書けるか（偽なら 4 桁に丸めて書く。再生中のスライダーの値など）
pub(crate) fn plain(c: &Rat) -> bool {
    let d = c.denominator();
    if finite_decimal(c) { *d <= UBig::from(1_000_000u32) } else { *d <= UBig::from(1000u32) }
}

/// 数の文: 整数・短い小数・小さな分数。長いものは 4 桁に丸める（[`plain`] が偽のとき。書く側が ≈ を付ける）
pub(crate) fn number(c: &Rat) -> String {
    let v = c.to_f64().value();
    let text = match (plain(c), finite_decimal(c)) {
        (true, false) => format!("{}/{}", c.numerator(), c.denominator()),
        (true, true) => format_number(v),
        _ => format_number(format!("{v:.4}").parse().unwrap_or(v)),
    };
    text.replace('-', "−")
}

/// 「= u² − v²」・「≈ 1.2346u² − v²」（丸めた係数があれば ≈）
pub(crate) fn equated(p: &MPoly, names: &[String]) -> String {
    format!("{} {}", if p.t.values().all(plain) { "=" } else { "≈" }, text(p, names))
}

fn power(name: &str, k: u32) -> String {
    match k {
        0 => String::new(),
        1 => name.into(),
        k => format!("{name}{}", k.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect::<String>()),
    }
}

/// 多項式の文（次数の高い項から。u² + 2uv − v²）
pub(crate) fn text(p: &MPoly, names: &[String]) -> String {
    let mut terms: Vec<_> = p.t.iter().collect();
    terms.sort_by(|a, b| b.0.iter().sum::<u32>().cmp(&a.0.iter().sum::<u32>()).then_with(|| b.0.cmp(a.0)));
    let mut out = String::new();
    for (e, c) in terms {
        let letters: String = e.iter().zip(names).map(|(k, n)| power(&crate::expand::screen_name(n), *k)).collect();
        let size = c.clone().abs();
        let digits = if size == Rat::ONE && !letters.is_empty() { String::new() } else { number(&size) };
        // 1/3 の後ろの文字は、分母に見えないように
        let digits = if digits.contains('/') && !letters.is_empty() { format!("({digits})") } else { digits };
        let minus = *c < Rat::ZERO;
        out.push_str(match (out.is_empty(), minus) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        });
        out.push_str(&digits);
        out.push_str(&letters);
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 多項式の値
pub(crate) fn at(p: &MPoly, v: &[Rat]) -> Rat {
    p.t.iter().fold(Rat::ZERO, |s, (e, c)| s + e.iter().zip(v).fold(c.clone(), |t, (k, x)| (0..*k).fold(t, |t, _| t * x)))
}

/// $v=su$ の文
fn slope(s: &Rat, names: &[String; 2]) -> String {
    let [u, v] = names;
    if s.is_zero() {
        return format!("{v} = 0");
    }
    if !plain(s) {
        return format!("{v} ≈ {}{u}", number(s));
    }
    let sign = if *s < Rat::ZERO { "−" } else { "" };
    let (n, d) = (s.numerator().clone().abs().to_string(), s.denominator().to_string());
    let top = if n == "1" { u.clone() } else { format!("{n}{u}") };
    format!("{v} = {sign}{top}{}", if d == "1" { String::new() } else { format!("/{d}") })
}

/// 0 になる所。根を決めきれなければ `None`
pub(crate) fn zeros(p: &MPoly, names: &[String]) -> Option<Zeros> {
    if p.is_zero() {
        return Some(Zeros::All);
    }
    if p.as_constant().is_some() {
        return Some(Zeros::Never);
    }
    let degree = |e: &crate::exact::terms::Exps| e.iter().sum::<u32>();
    let d = p.t.keys().map(degree).max()?;
    if p.n != 2 || p.t.keys().any(|e| degree(e) != d) {
        return Some(Zeros::Curve);
    }
    let shown = [crate::expand::screen_name(&names[0]), crate::expand::screen_name(&names[1])];
    // u = 1 と置いた、v の多項式
    let mut c = vec![Rat::ZERO; d as usize + 1];
    for (e, k) in &p.t {
        c[e[1] as usize] = k.clone();
    }
    let q = Poly::new(c);
    let mut lines = Vec::new();
    if q.deg() >= 1 {
        // 重なった根を 1 つにしてから
        let q = q.divrem(&gcd(&q, &q.deriv())).0;
        let exact = rational_roots(&q, &Budget::new(WORK)).ok()?;
        let rest = exact.iter().fold(q, |q, r| q.divrem(&Poly::new(vec![-r.clone(), Rat::ONE])).0);
        let mut found: Vec<(f64, String)> = exact.iter().map(|r| (r.to_f64().value(), slope(r, &shown))).collect();
        if rest.deg() >= 1 {
            found.extend(real_roots_f64(&rest, &Budget::new(WORK)).ok()?.into_iter().map(|s| (s, format!("{} ≈ {}{}", shown[1], format_number(s), shown[0]))));
        }
        found.sort_by(fieldnum::sorts::by_first);
        lines.extend(found.into_iter().map(|(s, text)| Line { dir: [1.0 / s.hypot(1.0), s / s.hypot(1.0)], text }));
    }
    if q.deg() < i64::from(d) {
        lines.push(Line { dir: [0.0, 1.0], text: format!("{} = 0", shown[0]) });
    }
    Some(if lines.is_empty() { Zeros::Origin } else { Zeros::Lines(lines) })
}

/// 0 になる所の文（`what` は「det M」など）
pub(crate) fn told(z: &Zeros, what: &str, names: &[String]) -> String {
    let pair = format!("({}, {})", crate::expand::screen_name(&names[0]), crate::expand::screen_name(&names[1]));
    match z {
        Zeros::All => format!("{what} = 0 は、どの {pair} でも成り立ちます"),
        Zeros::Never => format!("{what} = 0 になる {pair} はありません"),
        Zeros::Origin => format!("{what} = 0 になる {pair} は、原点 (0, 0) だけです"),
        Zeros::Lines(l) => format!("{what} = 0 になる {pair} は、原点を通る{}直線 {}", if l.len() == 1 { String::new() } else { format!(" {} 本の", l.len()) }, l.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("、")),
        Zeros::Curve => format!("{what} = 0 になる {pair} は、上の式を 0 と置いた曲線です"),
    }
}
