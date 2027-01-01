//! 名前のある分布の表（文書 25 の FV1・文書 36 の RG1）: `∼` の右の書き方を、分布の番号と引数の文に読む [`read`] と、番号と母数から分布を作る [`dist`]。
//!
//! 番号は、乱数の節 [`crate::functions::Func::RandAt`] の種類になる。0〜6 は前からの分布、[`MORE`] からが文書 36 で足した分布
//! （7〜17 は表や割合など、ほかの種類）。引数は 2 つまでなので、超幾何分布の 3 つは [`packed`] で 2 つに詰める。
//!
//! 書き方が 2 通りある分布は、どちらに読んだかを行の下に書く（[`note`]）

use fieldnum::dist::Dist;

use super::{add, bin, call, div, mul, num, rand_node, split_args, sub, when};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 分布 1 つ: 名前（初めが代表。行の種類の文に出す）・引数の数
struct Named {
    names: &'static [&'static str],
    args: usize,
}

const TABLE: &[Named] = &[
    Named { names: &["N"], args: 2 },
    Named { names: &["U"], args: 2 },
    Named { names: &["Exp"], args: 1 },
    Named { names: &["Bin"], args: 2 },
    Named { names: &["Poisson", "Po", "Poi", "Pois"], args: 1 },
    Named { names: &["Beta"], args: 2 },
    Named { names: &["Gamma", "gamma"], args: 2 },
    Named { names: &["Ber", "Bernoulli", "Bern"], args: 1 },
    Named { names: &["Geom", "Geo", "Ge", "Geometric"], args: 1 },
    Named { names: &["NB", "NegBin", "NegativeBinomial"], args: 2 },
    Named { names: &["HG", "Hyp", "HGeom", "Hypergeom", "Hypergeometric"], args: 3 },
    Named { names: &["t"], args: 1 },
    Named { names: &["χ²"], args: 1 },
    Named { names: &["F"], args: 2 },
    Named { names: &["Cauchy"], args: 2 },
    Named { names: &["LogNormal", "Lognormal", "LN"], args: 2 },
    Named { names: &["Weibull"], args: 2 },
];

/// 前からの分布の数と、足した分布の種類の番号の始まり
const FIRST: usize = 7;
const MORE: usize = 32;

/// 累積を式で書けない分布の割合: [`SHARE_OF`], 分布の種類, 母数 a, b, 値 v, 向き（0: ≤、1: <、2: >、3: ≥）
pub(in crate::views) const SHARE_OF: usize = 16;

/// 分布の書き方（誤りの文に出す）
pub(super) const HOW: &str = "∼ の右に書けるのは N(平均, 分散)・U(a, b)・Exp(λ)・Bin(n, p)・Poisson(λ)・Beta(a, b)・Gamma(k, θ)・Ber(p)・Geom(p)・NB(r, p)・HG(N, K, n)・t(ν)・χ²(ν)・F(d₁, d₂)・Cauchy(x₀, γ)・LogNormal(μ, σ²)・Weibull(k, λ)、有限集合 {1, 2, 3}、1 変数の関数（密度）の名前です";

fn kind_of(at: usize) -> usize {
    if at < FIRST { at } else { at - FIRST + MORE }
}

fn row_of(kind: usize) -> Option<&'static Named> {
    if kind < FIRST { TABLE.get(kind) } else { TABLE.get(kind.checked_sub(MORE)? + FIRST) }
}

/// 分布の代表の名前
pub(in crate::views) fn name(kind: usize) -> &'static str {
    row_of(kind).map_or("", |d| d.names[0])
}

/// 種類の番号が、名前のある分布か
pub(in crate::views) fn is_named(kind: usize) -> bool {
    row_of(kind).is_some()
}

/// 名前の文（`N`・`{Exp}`・`{cal_N}`・`{chi} ^(2)`）の分布の種類と引数の数
pub(in crate::views) fn find(text: &str) -> Option<(usize, usize)> {
    let t = text.trim();
    let n = t.trim_start_matches('{').trim_end_matches('}');
    let n = if t.replace(' ', "") == "{chi}^(2)" { "χ²" } else { n.strip_prefix("cal_").unwrap_or(n) };
    let at = TABLE.iter().position(|d| d.names.contains(&n))?;
    Some((kind_of(at), TABLE[at].args))
}

/// `∼` の右の全体を、分布の種類と引数の文に。引数は括弧 `F(5,10)`・`{chi} ^(2)(5)` か、t・F・χ² の添字 `t_5`・`F_(5,10)`・`{chi}_5^(2)`・`{chi_nu} ^(2)`
pub(in crate::views) fn read(right: &str) -> Option<(usize, Vec<String>)> {
    let texts = |s: &str| Some(split_args(s)?.into_iter().map(|a| a.text).collect::<Vec<_>>());
    // 後ろの括弧の始まり（χ² の (2) は名前のうち）
    let open = match right.find("^(2)").filter(|_| right.trim_start().starts_with("{chi")) {
        Some(k) => right[k + 4..].find('(').map(|j| k + 4 + j),
        None => right.find('('),
    };
    if let Some((open, (kind, count))) = open.and_then(|k| Some((k, find(&right[..k])?))) {
        let args = texts(right[open..].strip_prefix('(')?.strip_suffix(')')?)?;
        return (args.len() == count && args.iter().all(|a| !a.is_empty())).then_some((kind, args));
    }
    // 母数を省いた標準の形（標準コーシー分布・ln X が標準正規分布）
    if let Some((kind, count)) = find(right).filter(|k| matches!(name(k.0), "Cauchy" | "LogNormal")) {
        return Some((kind, (0..count).map(|k| k.to_string()).collect()));
    }
    // 添字
    let r = right.replace(' ', "");
    let (base, sub) = if let Some(s) = r.strip_prefix("{chi").and_then(|s| s.strip_suffix("^(2)")) {
        // {chi}_5・{chi}_(n)・{chi_nu}
        ("{chi}^(2)", s.strip_prefix("}_").or_else(|| s.strip_prefix('_')?.strip_suffix('}'))?)
    } else {
        let s = r.strip_prefix('{').and_then(|s| s.strip_suffix('}')).unwrap_or(&r);
        s.split_once('_').filter(|(b, _)| matches!(*b, "t" | "F"))?
    };
    let (kind, count) = find(base)?;
    let plain = !sub.is_empty() && sub.chars().all(char::is_alphanumeric);
    let args = texts(sub.strip_prefix('(').and_then(|s| s.strip_suffix(')')).or_else(|| plain.then_some(sub))?)?;
    (args.len() == count && args.iter().all(|a| !a.is_empty())).then_some((kind, args))
}

const UNIT: f64 = (1u64 << 26) as f64;

/// 超幾何分布の 3 つの母数 (N, K, n) を 2 つに詰める（n·2²⁶ + K）
pub(super) fn packed(args: Vec<Expr>) -> Vec<Expr> {
    match <[Expr; 3]>::try_from(args) {
        Ok([total, marked, drawn]) => vec![total, add(marked, mul(num(UNIT), drawn))],
        Err(args) => args,
    }
}

/// 種類の番号と母数の分布
pub(in crate::views) fn dist(kind: usize, a: f64, b: f64) -> Option<Dist> {
    Some(match name(kind) {
        "N" => Dist::Normal { mean: a, var: b },
        "U" => Dist::Uniform { a, b },
        "Exp" => Dist::Exp { rate: a },
        "Bin" => Dist::Binomial { n: a, p: b },
        "Poisson" => Dist::Poisson { rate: a },
        "Beta" => Dist::Beta { a, b },
        "Gamma" => Dist::Gamma { k: a, theta: b },
        // 1 回だけの二項分布・形 ν/2 と尺度 2 のガンマ分布
        "Ber" => Dist::Binomial { n: 1.0, p: a },
        "χ²" => Dist::Gamma { k: 0.5 * a, theta: 2.0 },
        "Geom" => Dist::NegBinomial { r: 1.0, p: a },
        "NB" => Dist::NegBinomial { r: a, p: b },
        "HG" => {
            let drawn = (b / UNIT).floor();
            Dist::Hypergeometric { total: a, marked: b - drawn * UNIT, drawn }
        }
        "t" => Dist::StudentT { nu: a },
        "F" => Dist::FRatio { d1: a, d2: b },
        "Cauchy" => Dist::Cauchy { at: a, width: b },
        "LogNormal" => Dist::LogNormal { mean: a, var: b },
        "Weibull" => Dist::Weibull { k: a, lambda: b },
        _ => return None,
    })
}

/// 母数（詰める前）が範囲の中か
pub(super) fn check(kind: usize, args: &[f64]) -> Result<(), String> {
    match (name(kind), args) {
        ("Ber", [p, ..]) if !(0.0..=1.0).contains(p) => Err(format!("ベルヌーイ分布 Ber(p) の p は 0 から 1 の間にしてください（今は {p}）")),
        ("χ²", [nu, ..]) if !(*nu > 0.0 && nu.is_finite()) => Err(format!("カイ二乗分布 χ²(ν) の自由度 ν は正の数にしてください（今は {nu}）")),
        ("HG", [total, marked, drawn]) => {
            if args.iter().any(|v| *v >= UNIT) {
                return Err("超幾何分布の個数は 67,108,863 までです".into());
            }
            Dist::Hypergeometric { total: *total, marked: *marked, drawn: *drawn }.check()
        }
        (_, [a, rest @ ..]) => dist(kind, *a, rest.first().copied().unwrap_or(0.0)).map_or(Ok(()), |d| d.check()),
        _ => Ok(()),
    }
}

/// 流儀や、平均の決まらないことの注（行の下に出す）
pub(super) fn note(kind: usize) -> Option<&'static str> {
    Some(match name(kind) {
        "Geom" => "値は k ≥ 1: 確率 p のくじに初めて当たるまでに引く回数（当たった回も数える。はずれの回数で数える流儀なら X − 1）",
        "NB" => "値は k ≥ r: 確率 p のくじに r 回当たるまでに引く回数（当たった回も数える。はずれの回数で数える流儀なら X − r）",
        "HG" => "N 個のうち K 個が当たりの袋から、戻さずに n 個引いたときの当たりの数",
        "Ber" => "確率 p で 1、ほかは 0",
        "LogNormal" => "ln X が、平均 μ・分散 σ² の正規分布になる",
        "Weibull" => "k は形、λ は尺度（P(X > x) = e^(−(x/λ)^k)）",
        "Cauchy" => "x₀ は真ん中、γ は半分の高さになるまでの幅。裾が重く、平均も分散もありません（標本の平均は、標本を増やしても収束しません）",
        _ => return None,
    })
}

/// 命令 `Func::RandAt`（種類 [`SHARE_OF`]）の値。`v` は種類の次から
pub(super) fn share_at(v: &[f64]) -> f64 {
    let (Some(d), at) = (dist(v[0] as usize, v[1], v[2]), v[3]) else { return f64::NAN };
    let slack = 1e-9 * at.abs().max(1.0);
    match v[4] as i64 {
        0 => picked(&d, (at + slack).floor()),
        1 => picked(&d, (at - slack).ceil() - 1.0),
        2 => 1.0 - picked(&d, (at + slack).floor()),
        _ => 1.0 - picked(&d, (at - slack).ceil() - 1.0),
    }
}

/// 超幾何分布の累積（整数 `v` まで。近い端から足す）
pub(in crate::views) fn picked(d: &Dist, v: f64) -> f64 {
    let (first, last) = d.whole_range();
    if v < first || v >= last {
        return if v < first { 0.0 } else { 1.0 };
    }
    let sum = |a: f64, b: f64| (a as i64..=b as i64).map(|k| d.pdf(k as f64)).sum::<f64>();
    if v < d.mean() { sum(first, v) } else { 1.0 - sum(v + 1.0, last) }.clamp(0.0, 1.0)
}

/// 足した分布の割合の式: `upper` なら $P(X > v)$（`strict` でなければ $\ge$）、でなければ $P(X \le v)$（`strict` なら $<$）
pub(super) fn share(kind: usize, a: f64, b: f64, v: Expr, strict: bool, upper: bool) -> Option<Expr> {
    let pi = || Expr::Const(Constant::Pi);
    let beta = |z: Expr, p: Expr, q: Expr| call(Func::BetaReg, vec![z, p, q]);
    let half = |e: Expr| mul(num(0.5), e);
    let above = |v: Expr| call(Func::Max, vec![v, num(0.0)]);
    Some(match dist(kind, a, b)? {
        Dist::NegBinomial { r, p } => {
            // m = 「v 以下（端を分ける所では v より小さい）」のいちばん大きい整数。P(X ≤ m) = I_p(r, m − r + 1)
            let m = if strict == upper { call(Func::Floor, vec![add(v, num(1e-9))]) } else { sub(call(Func::Ceil, vec![sub(v, num(1e-9))]), num(1.0)) };
            let more = add(above(sub(m.clone(), num(r))), num(1.0));
            let some = if upper { beta(num(1.0 - p), more, num(r)) } else { beta(num(p), num(r), more) };
            when(sub(m, num(r)), some, num(if upper { 1.0 } else { 0.0 }))
        }
        Dist::Hypergeometric { .. } => {
            let way = match (upper, strict) {
                (false, false) => 0.0,
                (false, true) => 1.0,
                (true, true) => 2.0,
                (true, false) => 3.0,
            };
            rand_node(vec![num(SHARE_OF as f64), num(kind as f64), num(a), num(b), v, num(way)])
        }
        Dist::StudentT { nu } => {
            // 外側の片方 ½ I_{ν/(ν+v²)}(ν/2, 1/2)
            let far = half(beta(div(num(nu), add(num(nu), mul(v.clone(), v.clone()))), num(0.5 * nu), num(0.5)));
            let near = sub(num(1.0), far.clone());
            if upper { when(v, far, near) } else { when(v, near, far) }
        }
        Dist::FRatio { d1, d2 } => {
            let v = above(v);
            let below = add(mul(num(d1), v.clone()), num(d2));
            if upper { beta(div(num(d2), below), num(0.5 * d2), num(0.5 * d1)) } else { beta(div(mul(num(d1), v), below), num(0.5 * d1), num(0.5 * d2)) }
        }
        Dist::Cauchy { at, width } => {
            // 遠い側の裾は atan(γ/|v − x₀|)/π（1 から引かない）
            let d = if upper { sub(v, num(at)) } else { sub(num(at), v) };
            let far = div(call(Func::Atan, vec![div(num(width), call(Func::Max, vec![d.clone(), num(1e-300)]))]), pi());
            let near = sub(num(0.5), div(call(Func::Atan, vec![div(d.clone(), num(width))]), pi()));
            when(sub(d, num(width)), far, near)
        }
        Dist::LogNormal { mean, var } => {
            let l = call(Func::Ln, vec![call(Func::Max, vec![v.clone(), num(f64::MIN_POSITIVE)])]);
            let d = if upper { sub(l, num(mean)) } else { sub(num(mean), l) };
            let some = half(call(Func::Erfc, vec![div(d, num((2.0 * var).sqrt()))]));
            when(sub(v, num(f64::MIN_POSITIVE)), some, num(if upper { 1.0 } else { 0.0 }))
        }
        Dist::Weibull { k, lambda } => {
            let rest = call(Func::Exp, vec![Expr::Neg(Box::new(bin(BinOp::Pow, div(above(v), num(lambda)), num(k))))]);
            if upper { rest } else { sub(num(1.0), rest) }
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distributions_are_read_from_the_text() {
        let of = |s: &str| read(s).map(|(k, a)| (name(k), a.join(";")));
        let ok = |n: &'static str, a: &str| Some((n, a.to_string()));
        for (text, want) in [
            ("t_5", ok("t", "5")), ("t(5)", ok("t", "5")), ("t_(n)", ok("t", "n")), ("{t_nu}", ok("t", "nu")), ("t_(n-1)", ok("t", "n-1")),
            (" {chi} ^(2)(5)", ok("χ²", "5")), (" {chi}_5^(2)", ok("χ²", "5")), (" {chi_nu} ^(2)", ok("χ²", "nu")), ("{chi}_(n)^(2)", ok("χ²", "n")),
            ("F(5,10)", ok("F", "5;10")), ("F_(5,10)", ok("F", "5;10")), (" {Geom} (0.3)", ok("Geom", "0.3")), ("Cauchy (0,1)", ok("Cauchy", "0;1")),
            ("{Bernoulli}(p)", ok("Ber", "p")), ("{HG}(50,5,10)", ok("HG", "50;5;10")), ("{LN}(0,1)", ok("LogNormal", "0;1")), ("{cal_N}(0,1)", ok("N", "0;1")),
            // 引数の数の違うもの・後ろに続きのあるもの・ほかの名前
            ("t", None), ("t_(1,2)", None), ("F(5)", None), ("F_5", None), ("{chi} ^(3)(5)", None), ("{chi}(5)", None), ("t(5)+1", None), ("s_5", None), ("{Geom}()", None),
        ] {
            assert_eq!(of(text), want, "{text}");
        }
    }

    #[test]
    fn three_numbers_fit_in_two() {
        let pack = |n: f64, k: f64, m: f64| dist(find("HG").unwrap().0, n, k + m * UNIT).unwrap();
        assert_eq!(pack(50.0, 5.0, 10.0), Dist::Hypergeometric { total: 50.0, marked: 5.0, drawn: 10.0 });
        assert_eq!(pack(5e7, 4e7, 0.0), Dist::Hypergeometric { total: 5e7, marked: 4e7, drawn: 0.0 });
    }
}
