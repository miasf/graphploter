//! 平均・分散・共分散の値を、厳密値の道（`core/src/exact/`）が読める分数・積分の式にする [`exact_form`]（文書 36 の RG1）。
//! $E[X\mid X>0]$（標準正規）は $\frac{\int_0^\infty xe^{-x^2/2}dx}{\int_0^\infty e^{-x^2/2}dx}$ になり、厳密値の道が $\sqrt{2/\pi}$ を出す。
//!
//! 作れる形だけを作る（ほかは `None`。行の値は [`super::moments`] の数のまま）:
//! - 書き並べた値の乱数だけ（さいころ）: 値の組の和。値が整数・分母の小さい分数なら分数
//! - 乱数 1 つと、その範囲の条件: 密度の比の積分（定数の因子は打ち消し合うので書かない）
//! - 条件の無い 1 次式・その分散と共分散: 分布の平均と分散の式
//!
//! 節の母数は数になっているので、0.3 のように 2 進の小数で書けない母数では作らない（近い分数の、違う値を厳密値と言わないため）

use fieldnum::dist::Dist;

use super::expect::{atoms_of, nodes};
use super::*;

mod interval;

const INF: f64 = f64::INFINITY;
/// 積分の変数の名前
pub(super) const V: &str = "v";

/// 値の行の文を、命令の文に直したもの（乱数の図でないか、直す所が無ければ `None`）
pub(crate) fn exact_row(source: &str, params: &Params) -> Option<String> {
    let defs = current_defs();
    if !mentions(source, &defs.views) || source.contains('∼') {
        return None;
    }
    words::rewritten(source, &defs.views, &|n| defs.get(n).is_some() || words::taken(n, source, params, &defs.views, &defs.views.lines()))
}

/// 命令 `op` の値の、分数・積分の式
pub(crate) fn exact_form(defs: &crate::expand::Defs, params: &Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    if matches!(op, "pdf" | "pdfgiven" | "pdfwithin") {
        return Some(super::density::exact(defs, params, op, args));
    }
    if let Some(own) = data_forms::form(defs, params, op, args) {
        return Some(own);
    }
    let what = match op {
        "mean" => Statistic::Mean,
        "var" => Statistic::Var,
        "cov" | "Cov" => Statistic::Cov,
        "corr" => Statistic::Corr,
        "prob" => Statistic::Ratio,
        // 標準偏差は、分散の平方根
        "std" => return Some(exact_form(defs, params, "var", args)?.map(|e| call(Func::Sqrt, vec![e]))),
        "cumulant" | "cumulantof" => {
            let refs: Vec<&Expr> = if op == "cumulant" { args.iter().skip(1).collect() } else { args.iter().collect() };
            let own = match inner(&mut Expander::new(defs, params), &refs) {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            let own = match (op, args.first().and_then(|n| constant(n, params))) {
                ("cumulant", Some(k)) if (1.0..=12.0).contains(&k) && k.fract() == 0.0 && own.len() == 1 => vec![own[0].clone(); k as usize],
                ("cumulant", _) => return Some(Err("この次数のキュムラントは、厳密値の式にできません".into())),
                _ => own,
            };
            return Some(cumulant::form(&own, params).ok_or_else(|| "このキュムラントは、厳密値の式にできません".into()));
        }
        _ => return None,
    };
    // 点の並びの共分散行列 cov(P)
    if let (Statistic::Cov, [p]) = (what, args) {
        if !named_in(p) {
            let why = || "この点の共分散行列は、厳密値にできません（成分が整数か短い小数の点だけ）".to_string();
            return Some(crate::views::principal::exact_cov(&mut Expander::new(defs, params), p).and_then(|m| m.ok_or_else(why)));
        }
    }
    // 点の並びの平均の点
    if let (Statistic::Mean, [p]) = (what, args) {
        if let Ok(Some(m)) = crate::views::principal::middle(&mut Expander::new(defs, params), p) {
            return Some(Ok(m));
        }
    }
    let refs: Vec<&Expr> = args.iter().collect();
    let parts = match inner(&mut Expander::new(defs, params), &refs) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    Some(form(what, &parts, params).ok_or_else(|| "この平均・分散は、厳密値の式にできません".into()))
}

pub(super) fn form(what: Statistic, parts: &[Expr], params: &Params) -> Option<Expr> {
    // 文字の残った母関数 E[e^{tX}]（ln を取って t で微分すると、キュムラント）
    if let (Statistic::Mean, [g]) = (what, parts) {
        if !free_vars(g, params).is_empty() {
            return generating::formal(g);
        }
    }
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_)) || !free_vars(p, params).is_empty()) {
        return None;
    }
    // 自分で決めた分布の乱数は、分数のままの積分から
    if let Some(own) = given::form(what, parts, params) {
        return own;
    }
    // ブラウン運動の道に沿った積分（文書 41 の CG5）
    use crate::views::stochastic::{closed, What};
    let path = match (what, parts) {
        (Statistic::Mean, [g]) => closed(What::Mean, &[g], params),
        (Statistic::Var, [g]) => closed(What::Var, &[g], params),
        (Statistic::Cov, [a, b]) => closed(What::Cov, &[a, b], params),
        _ => None,
    };
    if path.is_some() {
        return path;
    }
    // 過程の決まった時刻の値は、独立な増えの和に（文書 36 の RG9）
    if let Some(own) = increments::split(parts, params) {
        return form(what, &own, params);
    }
    let square = |e: &Expr| bin(BinOp::Pow, e.clone(), num(2.0));
    // 最大・最小・順序統計量 1 つの量は、もとの乱数 1 つの重みつきの平均に
    if let [g] = parts {
        if let Some(w) = ranks::weighted(g) {
            let square = |e: &Expr| ranks::weighted(&bin(BinOp::Pow, e.clone(), num(2.0)));
            return match what {
                Statistic::Mean => mean(&w, None, params),
                Statistic::Var => Some(sub(mean(&square(g)?, None, params)?, bin(BinOp::Pow, mean(&w, None, params)?, num(2.0)))),
                _ => None,
            };
        }
    }
    match (what, parts) {
        (Statistic::Mean, [g]) => mean(g, None, params),
        (Statistic::Mean, [g, c]) => mean(g, Some(c), params),
        // 条件の確率は、書き並べた値の乱数だけ
        (Statistic::Ratio, [a]) => poisson(a, params).or_else(|| counted(a, None, params)).or_else(|| interval::chance(a, params)),
        (Statistic::Ratio, [a, b]) => counted(&mul(a.clone(), b.clone()), Some(b), params),
        (Statistic::Var, [g]) => cov(g, g, params).or_else(|| Some(sub(mean(&square(g), None, params)?, square(&mean(g, None, params)?)))),
        (Statistic::Var, [g, c]) => Some(sub(mean(&square(g), Some(c), params)?, square(&mean(g, Some(c), params)?))),
        (Statistic::Cov, [a, b]) => cov(a, b, params).or_else(|| Some(sub(mean(&mul(a.clone(), b.clone()), None, params)?, mul(mean(a, None, params)?, mean(b, None, params)?)))),
        (Statistic::Corr, [a, b]) => {
            let c = form(Statistic::Cov, parts, params)?;
            let (p, q) = (form(Statistic::Var, std::slice::from_ref(a), params)?, form(Statistic::Var, std::slice::from_ref(b), params)?);
            Some(div(c, call(Func::Sqrt, vec![mul(p, q)])))
        }
        _ => None,
    }
}

/// 2 進の短い小数（整数・1/2・0.75 など。0.3 は入らない）か
fn clean(v: f64) -> bool {
    v.is_finite() && v.abs() < 1e9 && (v * 1024.0).fract() == 0.0
}

/// 数を分数の式に（`clean` でない数があれば `None`）
pub(super) fn fraction(v: f64) -> Option<Expr> {
    if !clean(v) {
        return None;
    }
    Some(if v.fract() == 0.0 { num(v) } else { div(num(v * 1024.0), num(1024.0)) })
}

pub(super) fn named_law(node: &Expr) -> Option<Dist> {
    let d = law_of_node(node)?.0;
    let Expr::Call(_, args) = node else { return None };
    (args[1..3].iter().all(|a| matches!(a, Expr::Num(v) if clean(*v)))).then_some(d)
}

/// 分布の平均と分散の式
fn law_moments(node: &Expr) -> Option<(Expr, Expr)> {
    if let Some(d) = named_law(node) {
        let f = fraction;
        return Some(match d {
            Dist::Normal { mean, var } => (f(mean)?, f(var)?),
            Dist::Uniform { a, b } => (f(0.5 * (a + b))?, div(f((b - a) * (b - a))?, num(12.0))),
            Dist::Exp { rate } => (div(num(1.0), f(rate)?), div(num(1.0), f(rate * rate)?)),
            Dist::Gamma { k, theta } => (f(k * theta)?, f(k * theta * theta)?),
            Dist::Beta { a, b } => (div(f(a)?, f(a + b)?), div(f(a * b)?, mul(f((a + b) * (a + b))?, f(a + b + 1.0)?))),
            Dist::Binomial { n, p } => (f(n * p)?, f(n * p * (1.0 - p))?),
            Dist::Poisson { rate } => (f(rate)?, f(rate)?),
            Dist::NegBinomial { r, p } => (div(f(r)?, f(p)?), div(f(r * (1.0 - p))?, f(p * p)?)),
            Dist::Hypergeometric { total, marked, drawn } if total > 1.0 => {
                (div(num(drawn * marked), num(total)), div(num(drawn * marked * (total - marked) * (total - drawn)), num(total * total * (total - 1.0))))
            }
            Dist::StudentT { nu } if nu > 2.0 => (num(0.0), div(f(nu)?, f(nu - 2.0)?)),
            _ => return None,
        });
    }
    // 書き並べた値
    let atoms = values(node)?;
    let n = num(atoms.len() as f64);
    let (a, b): (f64, f64) = (atoms.iter().sum(), atoms.iter().map(|v| v * v).sum());
    let mean = div(fraction(a)?, n.clone());
    Some((mean.clone(), sub(div(fraction(b)?, n), bin(BinOp::Pow, mean, num(2.0)))))
}

/// 書き並べた値（どれも等しい確率）
pub(super) fn values(node: &Expr) -> Option<Vec<f64>> {
    let Expr::Call(_, args) = node else { return None };
    if args[0] != num(FROM_TABLE as f64) {
        return None;
    }
    // 等しい確率の表だけ
    matches!(&args[1], Expr::Num(id) if matches!(table(*id as u64).as_deref(), Some(Table::Values(..)))).then_some(())?;
    let v: Vec<f64> = atoms_of(node)?.into_iter().map(|p| p.0).collect();
    v.iter().all(|v| clean(*v)).then_some(v)
}

/// 1 次式の分散・共分散（共通の乱数の分だけ）
fn cov(a: &Expr, b: &Expr, params: &Params) -> Option<Expr> {
    let line = |e: &Expr| linear(e, params, &is_draw).filter(|l| l.terms.iter().all(|t| clean(t.1)));
    let (p, q) = (line(a)?, line(b)?);
    let mut out = num(0.0);
    // 無関係な乱数にも、分散があることを確かめる
    for (n, _) in p.terms.iter().chain(&q.terms) {
        law_moments(n)?;
    }
    for (n, c) in &p.terms {
        for (_, d) in q.terms.iter().filter(|t| t.0 == *n) {
            out = add(out, mul(fraction(c * d)?, law_moments(n)?.1));
        }
    }
    Some(out)
}

/// 平均 $E[g\mid B]$
fn mean(g: &Expr, cond: Option<&Expr>, params: &Params) -> Option<Expr> {
    let mut names = nodes(g)?;
    for n in cond.map_or(Some(Vec::new()), nodes)? {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    if cond.is_none() {
        if let Some(l) = linear(g, params, &is_draw).filter(|l| l.terms.iter().all(|t| clean(t.1))) {
            return l.terms.iter().try_fold(l.rest, |out, (n, d)| Some(add(out, mul(fraction(*d)?, law_moments(n)?.0))));
        }
    }
    if names.iter().all(|n| values(n).is_some()) {
        return counted(g, cond, params);
    }
    let [node] = names.as_slice() else {
        if cond.is_some() {
            return None;
        }
        // 値が有限個の乱数の組は、組ごとの和。ほかは、独立な乱数ごとの平均の積の和に分ける
        return counted(g, None, params).or_else(|| {
            let parts = separated(g)?;
            parts.into_iter().try_fold(num(0.0), |out, (c, own)| {
                let one = own.iter().try_fold(c, |p, (_, e)| Some(mul(p, mean(e, None, params)?)))?;
                Some(add(out, one))
            })
        });
    };
    // 真ん中のある分布は、真ん中を 0 にずらして積分する（$e^{-(v-1)^2/8}$ でなく $e^{-v^2/8}$）
    let (law, at) = match named_law(node)? {
        Dist::Normal { mean, var } => (Dist::Normal { mean: 0.0, var }, mean),
        Dist::Cauchy { at, width } => (Dist::Cauchy { at: 0.0, width }, at),
        d => (d, 0.0),
    };
    let shift = |e: Expr, by: f64| Some(if by == 0.0 { e } else { add(e, fraction(by)?) });
    let (weight, (mut lo, mut hi)) = density(&law)?;
    // 条件: 乱数の 1 次の不等式だけ
    for (margin, _) in cond.map_or(Some(Vec::new()), |c| events_of(c))? {
        let l = linear(&margin, params, &is_draw)?;
        let [(n, d)] = l.terms.as_slice() else { return None };
        if n != node || *d == 0.0 {
            return None;
        }
        let edge = shift(div(Expr::Neg(Box::new(l.rest)), fraction(*d)?), -at)?;
        let at = constant(&edge, params)?;
        let side = if *d > 0.0 { &mut lo } else { &mut hi };
        let now = if let Expr::Num(v) = side { *v } else { constant(side, params)? };
        if (at > now) == (*d > 0.0) {
            *side = edge;
        }
    }
    let ends = |e: &Expr| if let Expr::Num(v) = e { Some(*v) } else { constant(e, params) };
    if ends(&lo)? >= ends(&hi)? {
        return None;
    }
    let place = shift(Expr::Var(V.into()), at)?;
    let g = g.rewrite(&|n: &Expr| (n == node).then(|| place.clone()));
    let over = |body: Expr| Expr::Binder { op: "int".into(), var: V.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(body) };
    let whole = over(weight.clone());
    // 多項式なら、べきごとの積分の和（厳密値の道は、和の全部より 1 つずつのほうが求めやすい）
    let Some(c) = polynomial(&g, params) else { return Some(div(over(mul(g, weight)), whole)) };
    let mut out = num(0.0);
    for (k, c) in c.iter().enumerate().filter(|c| *c.1 != 0.0) {
        let power = match k {
            0 => {
                out = add(out, fraction(*c)?);
                continue;
            }
            1 => Expr::Var(V.into()),
            _ => bin(BinOp::Pow, Expr::Var(V.into()), num(k as f64)),
        };
        out = add(out, mul(fraction(*c)?, div(over(mul(power, weight.clone())), whole.clone())));
    }
    Some(out)
}

/// 独立な乱数の式を、項の和に: 項は、乱数の無い係数と、乱数 1 つずつの因子の積。分けられない式・項が多い式は `None`
pub(super) fn separated(g: &Expr) -> Option<Vec<(Expr, Vec<(Expr, Expr)>)>> {
    type Terms = Vec<(Expr, Vec<(Expr, Expr)>)>;
    fn times(a: &Terms, b: &Terms) -> Option<Terms> {
        let mut out: Terms = Vec::new();
        for (c, x) in a {
            for (d, y) in b {
                let mut own = x.clone();
                for (n, e) in y {
                    match own.iter_mut().find(|t| t.0 == *n) {
                        Some(t) => t.1 = mul(t.1.clone(), e.clone()),
                        None => own.push((n.clone(), e.clone())),
                    }
                }
                out.push((mul(c.clone(), d.clone()), own));
            }
        }
        (out.len() <= 64).then_some(out)
    }
    match nodes(g)?.as_slice() {
        [] => return Some(vec![(g.clone(), Vec::new())]),
        [n] => return Some(vec![(num(1.0), vec![(n.clone(), g.clone())])]),
        _ => {}
    }
    match g {
        Expr::Neg(a) => Some(separated(a)?.into_iter().map(|(c, v)| (Expr::Neg(Box::new(c)), v)).collect()),
        Expr::Bin(BinOp::Add, a, b) => {
            let mut out = separated(a)?;
            out.extend(separated(b)?);
            Some(out)
        }
        Expr::Bin(BinOp::Sub, a, b) => separated(&add((**a).clone(), Expr::Neg(b.clone()))),
        Expr::Bin(BinOp::Mul, a, b) => times(&separated(a)?, &separated(b)?),
        Expr::Bin(BinOp::Div, a, b) if nodes(b)?.is_empty() => Some(separated(a)?.into_iter().map(|(c, v)| (div(c, (**b).clone()), v)).collect()),
        Expr::Bin(BinOp::Pow, a, n) => match &**n {
            Expr::Num(n) if n.fract() == 0.0 && (1.0..=6.0).contains(n) => {
                let one = separated(a)?;
                (1..*n as usize).try_fold(one.clone(), |p, _| times(&p, &one))
            }
            _ => None,
        },
        _ => None,
    }
}

/// 変数 [`V`] の多項式（6 次まで。係数は 2 進の短い小数）なら、低い次数からの係数。0〜9 での値の差分から読む
pub(super) fn polynomial(g: &Expr, params: &Params) -> Option<Vec<f64>> {
    const DEGREE: usize = 6;
    // 多項式かは式の形で決める（$\cos16\pi v$ は、下の点のどれでも 1）
    crate::solve::form::degree(g, &[V], &[V], params).filter(|d| *d as usize <= DEGREE)?;
    let prog = Program::compile_with(g, &[V], params).ok()?;
    let xs: Vec<f64> = (0..10).map(f64::from).collect();
    let mut ys = vec![0.0; 10];
    prog.eval_batch_real(&[&xs], &mut ys);
    // 前進差分 → ニュートンの形の係数 Δᵏ/k!
    let mut newton = Vec::new();
    let mut d = ys.clone();
    let mut factorial = 1.0;
    for k in 0..10 {
        if !d[0].is_finite() {
            return None;
        }
        newton.push(d[0] / factorial);
        d = d.windows(2).map(|w| w[1] - w[0]).collect();
        factorial *= (k + 1) as f64;
    }
    let size = ys.iter().fold(0.0f64, |m, y| m.max(y.abs()));
    if newton[DEGREE + 1..].iter().any(|v| v.abs() > 1e-12 * size) {
        return None;
    }
    // Σ aₖ v(v − 1)…(v − k + 1) を開く
    let mut out = vec![0.0; DEGREE + 1];
    let mut base = vec![1.0];
    for (k, a) in newton[..=DEGREE].iter().enumerate() {
        base.iter().enumerate().for_each(|(j, b)| out[j] += a * b);
        let mut next = vec![0.0; base.len() + 1];
        base.iter().enumerate().for_each(|(j, b)| {
            next[j + 1] += b;
            next[j] -= k as f64 * b;
        });
        base = next;
    }
    // 整数でない所・負の所でも合うか（|v|・⌊v⌋ などを除く）
    let value = |x: f64| out.iter().rev().fold(0.0, |s, c| s * x + c);
    let test = [-3.5, -0.25, 0.375, 6.75];
    let mut got = vec![0.0; test.len()];
    prog.eval_batch_real(&[&test], &mut got);
    let near = test.iter().zip(&got).all(|(x, y)| (value(*x) - y).abs() <= 1e-9 * size.max(1.0));
    let out: Vec<f64> = out.iter().map(|c| if (c * 1024.0 - (c * 1024.0).round()).abs() < 1e-7 { (c * 1024.0).round() / 1024.0 } else { *c }).collect();
    (near && out.iter().all(|c| clean(*c))).then_some(out)
}

/// 密度（定数の因子を除いたもの）と、値の範囲
fn density(d: &Dist) -> Option<(Expr, (Expr, Expr))> {
    let v = || Expr::Var(V.into());
    let e = |t: Expr| bin(BinOp::Pow, Expr::Const(Constant::E), Expr::Neg(Box::new(t)));
    let power = |b: Expr, k: f64| Some(if k == 0.0 { num(1.0) } else if k == 1.0 { b } else { bin(BinOp::Pow, b, fraction(k)?) });
    let two = |b: Expr| bin(BinOp::Pow, b, num(2.0));
    let off = |a: f64| Some(if a == 0.0 { v() } else { sub(v(), fraction(a)?) });
    let all = || (num(-INF), num(INF));
    let right = || (num(0.0), num(INF));
    Some(match *d {
        Dist::Normal { mean, var } if var > 0.0 => (e(div(two(off(mean)?), fraction(2.0 * var)?)), all()),
        Dist::Uniform { a, b } => (num(1.0), (fraction(a)?, fraction(b)?)),
        Dist::Exp { rate } => (e(mul(fraction(rate)?, v())), right()),
        Dist::Gamma { k, theta } => (mul(power(v(), k - 1.0)?, e(div(v(), fraction(theta)?))), right()),
        Dist::Beta { a, b } => (mul(power(v(), a - 1.0)?, power(sub(num(1.0), v()), b - 1.0)?), (num(0.0), num(1.0))),
        Dist::Cauchy { at, width } => (div(num(1.0), add(num(1.0), two(div(off(at)?, fraction(width)?)))), all()),
        Dist::StudentT { nu } => (power(add(num(1.0), div(two(v()), fraction(nu)?)), -0.5 * (nu + 1.0))?, all()),
        _ => return None,
    })
}

/// 二項分布の乱数の、値と確率の式 $\binom nk\frac{a^k(b-a)^{n-k}}{b^n}$（成功の確率が分母 1000 までの分数 $\frac ab$ のとき）
fn binomial_atoms(node: &Expr) -> Option<Vec<(f64, Expr)>> {
    let Some((Dist::Binomial { n, p }, _)) = law_of_node(node) else { return None };
    if !(1.0..=50.0).contains(&n) || n.fract() != 0.0 || p <= 0.0 || p >= 1.0 {
        return None;
    }
    let b = (1..=1000).map(f64::from).find(|b| (p * b).round() / b == p)?;
    let a = (p * b).round();
    let power = |x: f64, k: f64| bin(BinOp::Pow, num(x), num(k));
    let mut ways = 1.0;
    let mut out = Vec::new();
    for k in 0..=n as usize {
        let j = k as f64;
        out.push((j, div(mul(num(ways), mul(power(a, j), power(b - a, n - j))), power(b, n))));
        ways = ways * (n - j) / (j + 1.0);
    }
    // 数の道の確率と同じか
    let known = super::expect::atoms_of(node)?;
    let same = known.iter().all(|(v, w)| out.iter().any(|(x, e)| x == v && constant(e, &Params::default()).is_some_and(|e| (e - w).abs() <= 1e-9)));
    same.then_some(out)
}

/// ポアソン分布の乱数 1 つの範囲の確率 $\sum_k\frac{\lambda^k}{k!}e^{-\lambda}$（上に限りの無い範囲は、1 から引く）
fn poisson(event: &Expr, params: &Params) -> Option<Expr> {
    /// 並べる項の数
    const TERMS: f64 = 40.0;
    let names = nodes(event)?;
    let [node] = names.as_slice() else { return None };
    let Some(Dist::Poisson { rate }) = named_law(node) else { return None };
    let (mut lo, mut hi) = (0.0f64, INF);
    for (margin, strict) in events_of(event)? {
        let l = linear(&margin, params, &is_draw)?;
        let [(n, d)] = l.terms.as_slice() else { return None };
        if n != node || !clean(*d) || *d == 0.0 {
            return None;
        }
        // c + d·X ≥ 0（strict なら > 0）を満たす整数の端
        let c = constant(&l.rest, params).filter(|c| clean(*c))?;
        let edge = -c / d;
        let whole = edge.fract() == 0.0;
        if !whole && (edge - edge.round()).abs() < 1e-9 {
            return None;
        }
        if *d > 0.0 {
            lo = lo.max(if whole && strict { edge + 1.0 } else { edge.ceil() });
        } else {
            hi = hi.min(if whole && strict { edge - 1.0 } else { edge.floor() });
        }
    }
    let rate = fraction(rate)?;
    let sum = |lo: f64, hi: f64| -> Option<Expr> {
        if hi < lo {
            return Some(num(0.0));
        }
        if hi - lo >= TERMS || hi > 60.0 {
            return None;
        }
        let term = |k: f64| {
            let ways: f64 = (1..=k as u32).map(f64::from).product();
            // 階乗は 2^53 まで正確（18 より先は、掛け算のまま書く）
            let under = if k <= 18.0 { num(ways) } else { (1..=k as u32).map(|j| num(f64::from(j))).reduce(mul).unwrap_or(num(1.0)) };
            div(bin(BinOp::Pow, rate.clone(), num(k)), under)
        };
        let total = (lo as u32..=hi as u32).map(|k| term(f64::from(k))).reduce(add)?;
        Some(mul(total, bin(BinOp::Pow, Expr::Const(Constant::E), Expr::Neg(Box::new(rate.clone())))))
    };
    if hi.is_finite() { sum(lo, hi) } else { Some(sub(num(1.0), sum(0.0, lo - 1.0)?)) }
}

/// 二項分布の乱数の入った平均・確率: 値の組ごとの、値 × 確率の和（0 の項は書かない）
fn weighted(g: &Expr, cond: Option<&Expr>, names: &[Expr], params: &Params) -> Option<Expr> {
    let lists: Vec<Vec<(f64, Expr)>> = names
        .iter()
        .map(|n| match values(n) {
            Some(v) => {
                let one = div(num(1.0), num(v.len() as f64));
                Some(v.into_iter().map(|x| (x, one.clone())).collect())
            }
            None => binomial_atoms(n),
        })
        .collect::<Option<_>>()?;
    let size = lists.iter().map(Vec::len).fold(1, usize::saturating_mul);
    if names.is_empty() || size > 4_000 {
        return None;
    }
    let (mut top, mut under): (Vec<Expr>, Vec<Expr>) = Default::default();
    for k in 0..size {
        let mut rest = k;
        let at: Vec<&(f64, Expr)> = lists.iter().map(|l| {
            let v = &l[rest % l.len()];
            rest /= l.len();
            v
        }).collect();
        let put = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|j| num(at[j].0)));
        let weight = at.iter().map(|a| a.1.clone()).reduce(mul)?;
        if let Some(c) = cond {
            if constant(&put(c), params)? == 0.0 {
                continue;
            }
            under.push(weight.clone());
        }
        let term = put(g);
        let v = constant(&term, params)?;
        if v != 0.0 {
            top.push(mul(fraction(v).unwrap_or(term), weight));
        }
        if top.len().max(under.len()) > 120 {
            return None;
        }
    }
    let total = top.into_iter().reduce(add).unwrap_or(num(0.0));
    match (cond, under.into_iter().reduce(add)) {
        (None, _) => Some(total),
        (_, Some(w)) => Some(div(total, w)),
        _ => None,
    }
}

/// 書き並べた値の乱数だけの平均: 値の組を全部調べた分数
fn counted(g: &Expr, cond: Option<&Expr>, params: &Params) -> Option<Expr> {
    let mut names = nodes(g)?;
    names.extend(cond.map_or(Some(Vec::new()), nodes)?.into_iter().filter(|n| !names.contains(n)).collect::<Vec<_>>());
    let Some(lists) = names.iter().map(values).collect::<Option<Vec<Vec<f64>>>>() else { return weighted(g, cond, &names, params) };
    let size = lists.iter().map(Vec::len).fold(1, usize::saturating_mul);
    if names.is_empty() || size > 4_000 {
        return None;
    }
    let (mut count, mut total) = (0.0, 0.0);
    let mut whole = true;
    let mut terms: Vec<Expr> = Vec::new();
    for k in 0..size {
        let mut rest = k;
        let at: Vec<f64> = lists.iter().map(|l| {
            let v = l[rest % l.len()];
            rest /= l.len();
            v
        }).collect();
        let put = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|j| num(at[j])));
        if let Some(c) = cond {
            if constant(&put(c), params)? == 0.0 {
                continue;
            }
        }
        count += 1.0;
        let term = put(g);
        let v = constant(&term, params)?;
        whole &= clean(v);
        total += v;
        terms.push(term);
    }
    if count == 0.0 {
        return None;
    }
    if whole && clean(total) {
        return Some(div(fraction(total)?, num(count)));
    }
    if terms.len() > 40 {
        return None;
    }
    Some(div(terms.into_iter().reduce(add)?, num(count)))
}
