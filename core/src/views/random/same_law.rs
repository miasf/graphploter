//! 量の分布の主張の行 $X+Y\sim\operatorname{Poisson}(5)$・$\frac{\bar X-\mu}{\sigma/\sqrt n}\sim N(0,1)$・$\min(X,Y)\sim\operatorname{Exp}(2)$。
//!
//! 真と言うのは、左の量の分布が定理から名前つきで分かって、右と母数まで同じとき（[`known`]）:
//!
//! - 独立な正規分布の 1 次式は正規分布。二項（$p$ が同じ）・ポアソン・負の二項（$p$ が同じ）・ガンマ（尺度が同じ）・コーシーは、和で閉じる
//! - 一様・指数・ガンマ・ワイブル・コーシーの定数倍、$n-X$（二項）・$1-X$（ベータ）
//! - 指数分布の最小は指数分布、$U(0,1)$ の順序統計量はベータ分布、幾何分布の最小は幾何分布
//! - $Z_1^2+\dots+Z_n^2$ はカイ二乗、$-c\ln U$ は指数、$e^Z$ は対数正規、正規分布の比はコーシー、$Z/\sqrt{V/\nu}$ は $t$、$\frac{V/d_1}{W/d_2}$ は $F$
//!
//! 偽と言うのは、分布が分かって右と違うときと、分からなくても平均・分散・分布関数のどれかが（標本でない計算で）違うとき。
//! どちらでもなければ決めない。標本の形が似ていることは根拠にしない

use fieldnum::dist::Dist;

use super::expect::{atoms_of, nodes, parts_of};
use super::*;

/// 右の分布の、左と比べる形（同じ分布の別の書き方をそろえる）
fn plain(d: Dist) -> Dist {
    match d {
        Dist::Exp { rate } => Dist::Gamma { k: 1.0, theta: 1.0 / rate },
        Dist::Weibull { k: 1.0, lambda } => Dist::Gamma { k: 1.0, theta: lambda },
        Dist::Beta { a: 1.0, b: 1.0 } => Dist::Uniform { a: 0.0, b: 1.0 },
        Dist::StudentT { nu: 1.0 } => Dist::Cauchy { at: 0.0, width: 1.0 },
        d => d,
    }
}

fn numbers(d: &Dist) -> [f64; 3] {
    match *d {
        Dist::Normal { mean, var } | Dist::LogNormal { mean, var } => [mean, var, 0.0],
        Dist::Uniform { a, b } | Dist::Beta { a, b } => [a, b, 0.0],
        Dist::Exp { rate } | Dist::Poisson { rate } => [rate, 0.0, 0.0],
        Dist::Gamma { k, theta } => [k, theta, 0.0],
        Dist::Binomial { n, p } => [n, p, 0.0],
        Dist::NegBinomial { r, p } => [r, p, 0.0],
        Dist::Hypergeometric { total, marked, drawn } => [total, marked, drawn],
        Dist::StudentT { nu } => [nu, 0.0, 0.0],
        Dist::FRatio { d1, d2 } => [d1, d2, 0.0],
        Dist::Cauchy { at, width } => [at, width, 0.0],
        Dist::Weibull { k, lambda } => [k, lambda, 0.0],
    }
}

/// 母数まで同じ分布か（計算の丸めの違いは同じとみる）
fn same(a: Dist, b: Dist) -> bool {
    let (a, b) = (plain(a), plain(b));
    std::mem::discriminant(&a) == std::mem::discriminant(&b) && numbers(&a).iter().zip(numbers(&b)).all(|(p, q)| close(*p, q))
}

fn close(p: f64, q: f64) -> bool {
    (p - q).abs() <= 1e-11 * p.abs().max(q.abs()).max(1e-3)
}

/// 分布の書き方
fn shown(d: &Dist) -> String {
    let t = |v: f64| short(v);
    match *d {
        Dist::Normal { mean, var } => format!("N({}, {})", t(mean), t(var)),
        Dist::LogNormal { mean, var } => format!("LogNormal({}, {})", t(mean), t(var)),
        Dist::Uniform { a, b } => format!("U({}, {})", t(a), t(b)),
        Dist::Beta { a, b } => format!("Beta({}, {})", t(a), t(b)),
        Dist::Exp { rate } => format!("Exp({})", t(rate)),
        Dist::Gamma { k: 1.0, theta } => format!("Exp({})", t(1.0 / theta)),
        Dist::Gamma { k, theta: 2.0 } if (2.0 * k).fract() == 0.0 => format!("χ²({})", t(2.0 * k)),
        Dist::Gamma { k, theta } => format!("Gamma({}, {})", t(k), t(theta)),
        Dist::Poisson { rate } => format!("Poisson({})", t(rate)),
        Dist::Binomial { n: 1.0, p } => format!("Ber({})", t(p)),
        Dist::Binomial { n, p } => format!("Bin({}, {})", t(n), t(p)),
        Dist::NegBinomial { r: 1.0, p } => format!("Geom({})", t(p)),
        Dist::NegBinomial { r, p } => format!("NB({}, {})", t(r), t(p)),
        Dist::Hypergeometric { total, marked, drawn } => format!("HG({}, {}, {})", t(total), t(marked), t(drawn)),
        Dist::StudentT { nu } => format!("t({})", t(nu)),
        Dist::FRatio { d1, d2 } => format!("F({}, {})", t(d1), t(d2)),
        Dist::Cauchy { at, width } => format!("Cauchy({}, {})", t(at), t(width)),
        Dist::Weibull { k, lambda } => format!("Weibull({}, {})", t(k), t(lambda)),
    }
}

fn law(node: &Expr) -> Option<Dist> {
    law_of_node(node).map(|l| l.0)
}

/// 独立な項の和の分布: 1 次式 $c+\sum d_iX_i$
fn line(c: f64, terms: &[(Expr, f64)]) -> Option<(Dist, &'static str)> {
    let all: Vec<(Dist, f64)> = terms.iter().map(|(n, d)| Some((law(n)?, *d))).collect::<Option<_>>()?;
    if let Some((mean, var)) = expect::law_of_sum(terms) {
        return (var > 0.0).then_some((Dist::Normal { mean: c + mean, var }, "独立な正規分布の 1 次式は正規分布"));
    }
    if all.iter().all(|t| matches!(t.0, Dist::Cauchy { .. })) {
        let (at, width) = all.iter().fold((c, 0.0), |(m, w), (d, k)| if let Dist::Cauchy { at, width } = d { (m + k * at, w + k.abs() * width) } else { (m, w) });
        return Some((Dist::Cauchy { at, width }, "独立なコーシー分布の 1 次式はコーシー分布"));
    }
    // 尺度のそろったガンマ（指数・カイ二乗）の和
    if c == 0.0 && all.iter().all(|(d, k)| *k > 0.0 && matches!(d, Dist::Gamma { .. } | Dist::Exp { .. })) {
        let own: Vec<(f64, f64)> = all.iter().map(|(d, k)| match plain(*d) {
            Dist::Gamma { k: shape, theta } => (shape, theta * k),
            _ => (f64::NAN, f64::NAN),
        }).collect();
        return own.iter().all(|t| close(t.1, own[0].1)).then(|| (Dist::Gamma { k: own.iter().map(|t| t.0).sum(), theta: own[0].1 }, "尺度の同じ独立なガンマ分布（指数・カイ二乗も）の和はガンマ分布"));
    }
    if let [(d, k)] = all.as_slice() {
        let why = "名前のある分布の 1 次式";
        match *d {
            Dist::Uniform { a, b } => {
                let (p, q) = (c + k * a, c + k * b);
                return Some((Dist::Uniform { a: p.min(q), b: p.max(q) }, why));
            }
            Dist::Weibull { k: shape, lambda } if c == 0.0 && *k > 0.0 => return Some((Dist::Weibull { k: shape, lambda: k * lambda }, why)),
            Dist::Binomial { n, p } if c == n && *k == -1.0 => return Some((Dist::Binomial { n, p: 1.0 - p }, "当たりと外れを入れ替えた二項分布")),
            Dist::Beta { a, b } if c == 1.0 && *k == -1.0 => return Some((Dist::Beta { a: b, b: a }, why)),
            Dist::LogNormal { mean, var } if c == 0.0 && *k > 0.0 => return Some((Dist::LogNormal { mean: mean + k.ln(), var }, why)),
            _ => {}
        }
    }
    if c != 0.0 || all.iter().any(|t| t.1 != 1.0) {
        return None;
    }
    if all.len() == 1 {
        return Some((all[0].0, "宣言した分布"));
    }
    // 整数の値の、和で閉じる分布
    let total = |f: &dyn Fn(&Dist) -> Option<(f64, f64)>| -> Option<(f64, f64)> {
        let v: Vec<(f64, f64)> = all.iter().map(|t| f(&t.0)).collect::<Option<_>>()?;
        v.iter().all(|t| t.1 == v[0].1).then(|| (v.iter().map(|t| t.0).sum(), v[0].1))
    };
    if let Some((rate, _)) = total(&|d| if let Dist::Poisson { rate } = d { Some((*rate, 0.0)) } else { None }) {
        return Some((Dist::Poisson { rate }, "独立なポアソン分布の和はポアソン分布"));
    }
    if let Some((n, p)) = total(&|d| if let Dist::Binomial { n, p } = d { Some((*n, *p)) } else { None }) {
        return Some((Dist::Binomial { n, p }, "p の同じ独立な二項分布（ベルヌーイも）の和は二項分布"));
    }
    if let Some((r, p)) = total(&|d| if let Dist::NegBinomial { r, p } = d { Some((*r, *p)) } else { None }) {
        return Some((Dist::NegBinomial { r, p }, "p の同じ独立な幾何分布・負の二項分布の和は負の二項分布"));
    }
    None
}

/// 平均 0 の正規分布の 1 次式なら、その分散と使う乱数
fn centered(e: &Expr, params: &Params) -> Option<(f64, Vec<Expr>)> {
    let (c, terms) = parts_of(e, params)?;
    let (mean, var) = expect::law_of_sum(&terms)?;
    ((c + mean).abs() < 1e-12 && var > 0.0).then(|| (var, terms.into_iter().map(|t| t.0).collect()))
}

/// 足し算の項
fn addends(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            addends(a, out);
            addends(b, out);
        }
        e => out.push(e.clone()),
    }
}

/// 乱数の無い因子と、残り
fn scaled(e: &Expr, params: &Params) -> Option<(f64, Expr)> {
    match e {
        Expr::Neg(a) => scaled(a, params).map(|(c, e)| (-c, e)),
        Expr::Bin(BinOp::Mul, a, b) if !random(a) => scaled(b, params).and_then(|(c, e)| Some((c * constant(a, params)?, e))),
        Expr::Bin(BinOp::Mul, a, b) if !random(b) => scaled(a, params).and_then(|(c, e)| Some((c * constant(b, params)?, e))),
        Expr::Bin(BinOp::Div, a, b) if !random(b) => scaled(a, params).and_then(|(c, e)| Some((c / constant(b, params)?, e))),
        e => Some((1.0, e.clone())),
    }
}

/// カイ二乗の定数倍 $\sum Z_i^2$（分散のそろった、独立で平均 0 の正規分布の 2 乗の和）・$-c\ln U$ の和
fn summed(e: &Expr, params: &Params) -> Option<(Dist, &'static str)> {
    let mut all = Vec::new();
    addends(e, &mut all);
    let mut used: Vec<Expr> = Vec::new();
    let mut parts: Vec<(f64, f64)> = Vec::new();
    let mut why = "";
    for t in all {
        let (c, e) = scaled(&t, params)?;
        let own;
        match &e {
            Expr::Bin(BinOp::Pow, b, k) if constant(k, params) == Some(2.0) => {
                // (aZ)² の中の倍も分散に入る
                let (var, nodes) = centered(b, params)?;
                parts.push((0.5, 2.0 * var * c));
                (own, why) = (nodes, "独立な標準正規分布の 2 乗の和はカイ二乗分布");
            }
            Expr::Call(Func::Ln, a) => {
                // U か 1 − U
                let (r, terms) = parts_of(&a[0], params)?;
                let [(n, d)] = terms.as_slice() else { return None };
                if !matches!(law(n)?, Dist::Uniform { a: 0.0, b: 1.0 }) || !(r == 0.0 && *d == 1.0 || r == 1.0 && *d == -1.0) {
                    return None;
                }
                parts.push((1.0, -c));
                (own, why) = (vec![n.clone()], "U(0, 1) の −ln は指数分布");
            }
            _ => return None,
        }
        if own.iter().any(|n| used.contains(n)) {
            return None;
        }
        used.extend(own);
    }
    let theta = parts.first()?.1;
    (theta > 0.0 && parts.iter().all(|p| close(p.1, theta))).then(|| (Dist::Gamma { k: parts.iter().map(|p| p.0).sum(), theta }, why))
}

/// ガンマ分布の量（宣言した乱数・和・2 乗の和）の、形・尺度・使う乱数
fn gamma(e: &Expr, params: &Params) -> Option<(f64, f64, Vec<Expr>)> {
    let (c, e) = scaled(e, params)?;
    let of = |d: Dist| if let Dist::Gamma { k, theta } = plain(d) { Some((k, theta * c)) } else { None };
    let found = match parts_of(&e, params) {
        Some((r, t)) => line(r, &t)?.0,
        None => summed(&e, params)?.0,
    };
    let (k, theta) = of(found)?;
    (theta > 0.0).then_some((k, theta, nodes(&e)?))
}

/// 定理から分かる、量の分布と、そのわけ
fn known(e: &Expr, params: &Params) -> Option<(Dist, &'static str)> {
    if let Some((c, terms)) = parts_of(e, params) {
        if let Some(found) = line(c, &terms) {
            return Some(found);
        }
    }
    if let Some(found) = summed(e, params) {
        return Some(found);
    }
    if let Some(d) = ranks::law(e) {
        return Some((d, "独立な乱数の最大・最小・順序統計量の分布"));
    }
    match e {
        Expr::Call(Func::Exp, a) => {
            let (c, t) = parts_of(&a[0], params)?;
            let (m, var) = expect::law_of_sum(&t)?;
            return (var > 0.0).then_some((Dist::LogNormal { mean: c + m, var }, "ln を取ると正規分布"));
        }
        Expr::Bin(BinOp::Pow, b, k) if matches!(**b, Expr::Const(Constant::E)) => return known(&call(Func::Exp, vec![(**k).clone()]), params),
        Expr::Call(Func::Ln, a) => {
            if let Dist::LogNormal { mean, var } = law(&a[0])? {
                return Some((Dist::Normal { mean, var }, "対数正規分布の ln は正規分布"));
            }
            return None;
        }
        _ => {}
    }
    let (c, e) = scaled(e, params)?;
    let Expr::Bin(BinOp::Div, a, b) = &e else { return None };
    let apart = |p: &[Expr], q: &[Expr]| !p.iter().any(|n| q.contains(n));
    if let Some((var, own)) = centered(a, params) {
        let (s, b) = scaled(b, params)?;
        if let Some((other, more)) = centered(&b, params) {
            return apart(&own, &more).then(|| (Dist::Cauchy { at: 0.0, width: (c / s).abs() * (var / other).sqrt() }, "独立な平均 0 の正規分布の比はコーシー分布"));
        }
        let Expr::Call(Func::Sqrt, v) = &b else { return None };
        let (k, theta, more) = gamma(&v[0], params)?;
        // Z/√(V/ν) は、V/ν の平均が Z の分散と同じとき
        let ratio = (c / s).powi(2) * var / (k * theta);
        return (apart(&own, &more) && close(ratio, 1.0)).then_some((Dist::StudentT { nu: 2.0 * k }, "Z/√(V/ν)（Z は標準正規、V は自由度 ν のカイ二乗、独立）は t 分布"));
    }
    let ((k, p, own), (l, q, more)) = (gamma(a, params)?, gamma(b, params)?);
    (apart(&own, &more) && close(c * k * p, l * q)).then_some((Dist::FRatio { d1: 2.0 * k, d2: 2.0 * l }, "カイ二乗を自由度で割った、独立な 2 つの比は F 分布"))
}

/// 平均・分散・分布関数のどれかが違えば、その文
fn differs(e: &Expr, want: &Dist, params: &Params) -> Option<String> {
    let far = |a: f64, b: f64| (a - b).abs() > 1e-6 * a.abs().max(b.abs()).max(1e-2);
    let all = nodes(e)?;
    let whole = all.iter().all(|n| atoms_of(n).is_some());
    if !whole && want.discrete() && parts_of(e, params).is_some_and(|(_, t)| t.iter().any(|t| atoms_of(&t.0).is_none())) {
        return Some("左の量は続いた値です".into());
    }
    if whole && !want.discrete() {
        return Some("左の量は、とびとびの値だけを取ります".into());
    }
    for (spread, name, b) in [(false, "平均", want.mean()), (true, "分散", want.var())] {
        if let Some(a) = moments::fixed(e, spread, params).filter(|a| a.is_finite() && b.is_finite()) {
            if far(a, b) {
                return Some(format!("左の量の{name}は {}、右の分布の{name}は {}", short(a), short(b)));
            }
        }
    }
    // 分布関数を、右の分布の四分位のあたりで
    let (mean, sd) = want.middle();
    for k in [0.0, -0.7, 0.7, 1.5, -1.5] {
        let t = if want.discrete() { (mean + k * sd).round() } else { mean + k * sd };
        let event = when(sub(num(t), e.clone()), num(1.0), num(0.0));
        if let Some(a) = moments::fixed(&event, false, params) {
            let b = crate::views::spread::below(want, t);
            if a.is_finite() && b.is_finite() && far(a, b) {
                return Some(format!("P(左 ≤ {}) は {}、右の分布では {}", short(t), short(a), short(b)));
            }
        }
    }
    None
}

/// 行 `量∼分布`（量が名前 1 つの宣言でないとき）
pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    if row.source.matches('∼').count() != 1 {
        return Ok(None);
    }
    let Some((left, right)) = sides(row.source) else { return Ok(None) };
    if declared(row.source).is_some() || vector::read(row.source).is_some() {
        return Ok(None);
    }
    let Some((kind, args)) = laws::read(right) else { return Ok(None) };
    let defs = current_defs();
    if !mentions(left, &defs.views) || split_args(left).is_none_or(|a| a.len() != 1) || left.contains("@ito(") || left.contains("@strat(") {
        return Ok(None);
    }
    let taken = |n: &str| words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    let text = words::rewritten(left, &defs.views, &taken).unwrap_or_else(|| left.to_string());
    let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let mut x = Expander::new(&defs, row.params);
    let e = inner(&mut x, &[&e])?.remove(0);
    if let Some(v) = free_vars(&e, row.params).first() {
        return Err(format!("変数 '{v}' はここでは使えません"));
    }
    if !random(&e) || matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Ok(None);
    }
    let mut values = Vec::new();
    for a in &args {
        let p = x.scalar(&crate::parser::parse_with(a, &crate::expand::names()).map_err(|e| e.to_string())?)?;
        values.push(constant(&p, row.params).ok_or_else(|| unknown(&p, row.params, "分布の母数"))?);
    }
    values.resize(values.len().max(2), 0.0);
    laws::check(kind, &values)?;
    let packed: Vec<f64> = laws::packed(values.iter().map(|v| num(*v)).collect()).iter().filter_map(|e| constant(e, row.params)).collect();
    let want = dist(kind, packed[0], packed.get(1).copied().unwrap_or(0.0)).ok_or("この分布とは比べられません")?;
    let mut s = match known(&e, row.params) {
        Some((d, why)) => {
            let yes = same(d, want);
            let mut s = Scene::new(if yes { format!("成り立つ（真）。左の量は {} に従う", shown(&want)) } else { format!("成り立たない（偽）。左の量は {} に従う", shown(&d)) });
            s.note(why);
            s
        }
        None => match differs(&e, &want, row.params) {
            Some(why) => Scene::new(format!("成り立たない（偽）。{why}")),
            None => {
                let mut s = Scene::new("同じ分布かは、この方法では決められません");
                s.note("平均・分散・いくつかの点での分布関数に、違いは見つかりませんでした（求められたものだけ）");
                s
            }
        },
    };
    s.note("∼ の左が量のとき、右の分布に従うかを調べます（標本でなく、分布の式から）");
    Ok(Some(s))
}
