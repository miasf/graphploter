//! 平均・分散・共分散・相関と、条件つきの平均（文書 25 の FV1・文書 36 の RG1）。命令 `@mean(式)`・`@mean(式,@cases(1,条件;0))`・`@var(…)`・
//! `@cov(X,Y)`・`@corr(X,Y)`・`@meangiven(X,Y)`・`@vargiven(X,Y)` の値と、それだけの行の絵。書き方を命令に直すのは [`super::words`]
//!
//! 値は、分布の式 → 和・積分（[`super::expect`]）→ 標本の平均 の順に試す。標本のときは ± を付ける
//!
//! # $E[X\mid Y]$（$Y$ の値ごとの平均）
//!
//! $Y$ の値を変数 [`GIVEN`] にした式 [`formula`] を作れれば、式の中では $Y$ をそこに入れる（それ自身が乱数）。行だけなら、$Y$ が離散なら
//! 値ごとの点、連続なら散布図と曲線を描く（[`given_row`]）

use super::expect::{self, atoms_of, nodes, opened, parts_of, Failure, How, Terms};
use super::*;

/// 条件の確率が 0 のときの誤り
pub(super) const NEVER: &str = "条件の確率が 0 なので、条件つきの値は決まりません（連続な量が、特定の 1 つの値になる条件など）。幅のある条件にするか、Y の値ごとの平均 E[X ∣ Y] の行にしてください";

/// $E[X\mid Y]$ の式の中の、$Y$ の値の変数（何番目の量か）
const GIVEN: &str = "#given";

/// 値ごとの条件つきの平均を、場合分けの式にする値の数・条件の値の組の数の目安
const CASES: usize = 64;
const PAIRS: usize = 4_000;

/// `@mean(式)`: 平均
pub(crate) fn mean(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    moment(x, args, Statistic::Mean, "平均 E[…]")
}

/// `@var(式)`: 分散
pub(crate) fn var(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    moment(x, args, Statistic::Var, "分散 V[…]")
}

fn moment(x: &mut Expander, args: &[Expr], what: Statistic, title: &str) -> Result<Val, String> {
    let (a, cond) = match args {
        [a] => (a, None),
        [a, c] if matches!(c, Expr::Op { op, .. } if op == "cases") => (a, Some(c)),
        _ => return Err(format!("{title} の中は、式 1 つにしてください")),
    };
    // 数の並び・有限集合の平均（文書 30 の DF1。前は並びのまま返し、分散は 0 だった）
    if cond.is_none() {
        // 点の並びの平均は、成分ごとの平均の点
        if let Some(m) = if what == Statistic::Mean { crate::views::principal::middle(x, a)? } else { None } {
            return Ok(Val::S(m));
        }
        if let Some(v) = crate::views::spread::data_moment(x, args, what == Statistic::Var)? {
            return Ok(Val::S(num(v)));
        }
    }
    let mut parts = inner(x, &std::iter::once(a).chain(cond).collect::<Vec<_>>())?;
    let cond = if parts.len() == 2 { parts.pop() } else { None };
    if let Some(c) = &cond {
        if !random(c) && !random(&parts[0]) {
            return Err("条件に乱数がありません（X ∼ N(0, 1) のような行を足して、その文字を使ってください）".into());
        }
    }
    if let Expr::Tuple(items) = &parts[0] {
        // 点の平均は成分ごと
        if what == Statistic::Var {
            return Err("分散 V[…] の中は、数 1 つの量にしてください（点なら成分ごとに書く）".into());
        }
        let out = items.iter().map(|e| one_moment(x, e.clone(), cond.as_ref(), what)).collect::<Result<Vec<_>, _>>()?;
        return Ok(Val::S(Expr::Tuple(out)));
    }
    one_moment(x, parts[0].clone(), cond.as_ref(), what).map(Val::S)
}

/// 計算の道で求めた値か、有限でないこと
pub(super) enum Reached {
    Value(f64, How),
    Endless,
    No,
}

/// 平均か分散を、和・積分で求める（条件の確率が 0 なら誤り）
pub(super) fn reached(e: &Expr, cond: Option<&Expr>, what: Statistic, params: &Params) -> Result<Reached, String> {
    // 自分で決めた分布の乱数
    if let Some(found) = given::moment(e, cond, what == Statistic::Var, params) {
        return found.map(|r| match r {
            Ok((v, how)) => Reached::Value(v, how),
            Err(Failure::Endless) => Reached::Endless,
            Err(Failure::Unknown) => Reached::No,
        });
    }
    // 独立な乱数の最大・最小・順序統計量は、もとの乱数 1 つの重みつきの平均から
    if let Some(found) = ranks::moment(e, cond, what == Statistic::Var, params) {
        match found {
            Ok((v, how)) => return Ok(Reached::Value(v, how)),
            Err(Failure::Endless) => return Ok(Reached::Endless),
            Err(Failure::Unknown) => {}
        }
    }
    // 残りの順序統計量は、最大・最小の式に開いて
    let flat: Vec<Expr> = std::iter::once(e).chain(cond).map(ranks::plain).collect();
    let (e, cond) = (&flat[0], flat.get(1));
    // 1 次式の方程式で決まる過程の 1 次式は、平均と分散の式から
    if let Some(v) = cond.is_none().then(|| increments::value(e, what == Statistic::Var, params)).flatten() {
        return Ok(Reached::Value(v, How::Sum));
    }
    // ブラウン運動の道に沿った積分は、伊藤の等長性などから（文書 41 の CG5）
    if cond.is_none() {
        use crate::views::stochastic::{known, What};
        if let Some(r) = known(if what == Statistic::Var { What::Var } else { What::Mean }, &[e], params) {
            if r.is_ok() || increments::split(&[e.clone()], params).is_none() {
                return r.map(|(v, exact)| Reached::Value(v, if exact { How::Sum } else { How::Integral }));
            }
        }
    }
    // 過程の決まった時刻の値は、独立な増えの和に（文書 36 の RG9）
    let own = increments::split(&std::iter::once(e).chain(cond).cloned().collect::<Vec<_>>(), params);
    let (e, cond) = own.as_ref().map_or((e, cond), |o| (&o[0], o.get(1)));
    let mut t = Terms::new(cond, params);
    let chance = if cond.is_some() {
        match t.chance() {
            Ok(p) if p <= 0.0 => return Err(NEVER.into()),
            Ok(p) => p,
            Err(_) => return Ok(Reached::No),
        }
    } else {
        1.0
    };
    let mean = match t.mean(e, chance) {
        Ok(m) => m,
        Err(Failure::Endless) if what == Statistic::Mean => return Ok(Reached::Endless),
        Err(_) => return Ok(Reached::No),
    };
    if what == Statistic::Mean {
        return Ok(Reached::Value(mean, t.how()));
    }
    let off = bin(BinOp::Pow, sub(e.clone(), num(mean)), num(2.0));
    Ok(match t.mean(&off, chance) {
        // 平均の丸めだけが残った分散は 0
        Ok(v) => Reached::Value(if v <= 1e-26 * mean * mean { 0.0 } else { v }, t.how()),
        Err(Failure::Endless) => Reached::Endless,
        Err(_) => Reached::No,
    })
}

/// 条件の無い量の平均（`square` なら分散）の、和か積分での値
pub(in crate::views) fn fixed(e: &Expr, square: bool, params: &Params) -> Option<f64> {
    match reached(e, None, if square { Statistic::Var } else { Statistic::Mean }, params).ok()? {
        Reached::Value(v, _) => Some(v),
        _ => None,
    }
}

/// 離散の乱数だけの条件の確率 $P(A)$・$P(A\mid B)$（`parts` は $\mathbf 1_{A\cap B}$ と $\mathbf 1_B$）。連続の乱数があれば `None`
pub(super) fn share(parts: &[Expr], params: &Params) -> Option<Result<f64, String>> {
    let all: Vec<Expr> = parts.iter().map(nodes).collect::<Option<Vec<_>>>()?.concat();
    all.iter().all(|n| atoms_of(n).is_some()).then_some(())?;
    let mut t = Terms::new(None, params);
    let whole = match parts.get(1) {
        Some(b) => t.total(b).ok()?,
        None => 1.0,
    };
    if whole <= 0.0 {
        return Some(Err(NEVER.into()));
    }
    Some(Ok(t.total(&parts[0]).ok()? / whole))
}

/// 続いた値の乱数の入った条件の確率 $P(A)$・$P(A\mid B)$ を、積分で（`parts` は [`share`] と同じ）
pub(super) fn double(parts: &[Expr], params: &Params) -> Option<Result<f64, String>> {
    let mut t = Terms::new(None, params);
    let whole = match parts.get(1) {
        Some(b) => t.total(b).ok()?,
        None => 1.0,
    };
    if whole <= 0.0 {
        return Some(Err(NEVER.into()));
    }
    let v = t.total(&parts[0]).ok()? / whole;
    // 境目を見落としていないかを、標本とも比べる
    let what = if parts.len() == 2 { Statistic::Ratio } else { Statistic::Mean };
    if let Ok((cols, _)) = columns(parts, params, 4_000) {
        let enough = parts.len() == 1 || cols[1].iter().sum::<f64>() >= 20.0;
        if enough && (statistic(what, &cols) - v).abs() > 10.0 * spread(what, &cols).max(1.0 / 4_000.0) {
            return None;
        }
    }
    Some(Ok(v.clamp(0.0, 1.0)))
}

fn one_moment(x: &mut Expander, e: Expr, cond: Option<&Expr>, what: Statistic) -> Result<Expr, String> {
    let spread = what == Statistic::Var;
    if !random(&e) && cond.is_none() {
        // 決まった量の平均はその量、分散は 0
        return Ok(if spread { num(0.0) } else { e });
    }
    // 独立な乱数の 1 次式なら正確な値: E = c + Σ dᵢ μᵢ、V = Σ dᵢ² σᵢ²
    let line = if cond.is_none() { linear(&e, x.params, &|e| is_draw(e)) } else { None };
    let exact = line.as_ref().and_then(|l| {
        let mut out = if spread { num(0.0) } else { l.rest.clone() };
        for (node, d) in &l.terms {
            let (m, v) = moments(node)?;
            out = add(out, if spread { mul(num(d * d), v) } else { mul(num(*d), m) });
        }
        Some(out)
    });
    let name = if spread { "分散" } else { "平均" };
    if exact.as_ref().and_then(|e| constant_or_nan(e, x.params)).is_some_and(f64::is_nan) {
        // 平均が決まらない（コーシー分布）のと、無限大なのは別
        let missing = line.is_some_and(|l| l.terms.iter().any(|(n, _)| law_of_node(n).is_some_and(|(_, m)| m.is_nan())));
        return Err(if missing { format!("この乱数の{name}はありません（裾が重く、大きさ × 密度の積分が収束しません）") } else { format!("この乱数の{name}は有限になりません（裾が重すぎます）") });
    }
    let mut exact = exact.map(|e| (e, How::Sum));
    // 時刻に座標の入った過程の値の 1 次式（文書 36 の RG9）
    if exact.is_none() && cond.is_none() && !free_vars(&e, x.params).is_empty() {
        exact = if spread { increments::covariance(&e, &e, x.params) } else { increments::mean(&e, x.params) }.map(|e| (e, How::Sum));
    }
    // 端に座標の入った条件（E[Z ∣ Z > x]）は、切り取った積率の式（文書 36 の RG9）
    if let Some(c) = cond.filter(|c| exact.is_none() && !free_vars(c, x.params).is_empty()) {
        exact = truncated::conditional(&e, c, spread, x.params).map(|e| (e, How::Sum));
    }
    // 値が有限個の乱数・自分で決めた分布の、文字の残った平均（母関数 E[s^X]）
    if exact.is_none() && !(free_vars(&e, x.params).is_empty() && cond.is_none_or(|c| free_vars(c, x.params).is_empty())) {
        exact = given::lettered(x, &e, cond, spread);
        // 続いた値・限りなくある値の分布の母関数 E[e^{tX}]
        if exact.is_none() && cond.is_none() && !spread {
            exact = generating::exponential(&e).map(|e| (e, How::Sum));
        }
    }
    // 標本の平均は、有限でない平均（E[1/X]）にも数を出すので、先に中身 × 密度の積分が収束するかを見る
    let mut endless = Endless::No;
    let fixed = free_vars(&e, x.params).is_empty() && cond.is_none_or(|c| free_vars(c, x.params).is_empty());
    if exact.is_none() {
        let diverges = |power: i32| cond.is_none() && endless_moment(&e, power, x.params);
        endless = match what {
            Statistic::Var if diverges(2) => Endless::Value("分散"),
            Statistic::Mean if diverges(1) => Endless::Value("平均"),
            Statistic::Mean if diverges(2) => Endless::Spread,
            _ => Endless::No,
        };
        // 続いた値の量がちょうど 1 つの値になる条件 E[Y ∣ X = 1]
        if let Some((v, _)) = cond.filter(|_| fixed).and_then(|c| point::value(&e, c, spread, x.params)) {
            return Ok(num(v));
        }
        if fixed && !matches!(endless, Endless::Value(_)) {
            match reached(&e, cond, what, x.params)? {
                // 曲がった条件の端は、点を並べて探すので見落とすことがある。標本と大きく食い違えば使わない
                Reached::Value(v, How::Integral) if cond.is_some_and(|c| !straight(c, x.params)) && !agrees(v, &e, cond, what, x.params) => {}
                Reached::Value(v, how) => exact = Some((num(v), how)),
                Reached::Endless => endless = Endless::Value(name),
                Reached::No => {}
            }
        }
    }
    // 値の行は、標本の移り変わりの絵と一緒に「有限になりません」と出す（[`value_scene`]）。ほかの式の中では値にしない
    let collecting = ESTIMATES.with(|e| e.borrow().is_some());
    match endless {
        Endless::Value(name) if !collecting => return Err(format!("この量の{name}は有限になりません（大きさ × 密度の積分が収束しません）")),
        Endless::Spread if !collecting && exact.is_none() => crate::expand::add_note("この量の分散は有限でないので、± は誤差の目安になりません"),
        _ => {}
    }
    let (parts, what) = match cond {
        None => (vec![e], what),
        // 条件の外では 0（値の無い標本を、条件が外していればよい: E[ln X ∣ X > 0]）
        Some(c) => (vec![expect::inside(c, e), c.clone()], if spread { Statistic::GivenVar } else { Statistic::Given }),
    };
    let out = summarize(x, parts, what, exact)?;
    if collecting && endless != Endless::No {
        ESTIMATES.with(|e| {
            if let Some(last) = e.borrow_mut().as_mut().and_then(|v| v.last_mut()) {
                last.endless = endless;
            }
        });
    }
    scalar(out)
}

/// 条件がどれも、乱数の 1 次の不等式か
fn straight(cond: &Expr, params: &Params) -> bool {
    events_of(cond).is_some_and(|m| m.iter().all(|(e, _)| linear(e, params, &|n| is_draw(n)).is_some()))
}

/// 求めた値が、標本からの値と（標準誤差の 20 倍までで）合うか
fn agrees(v: f64, e: &Expr, cond: Option<&Expr>, what: Statistic, params: &Params) -> bool {
    let Some(c) = cond else { return true };
    let what = if what == Statistic::Var { Statistic::GivenVar } else { Statistic::Given };
    match columns(&[expect::inside(c, e.clone()), c.clone()], params, 4_000) {
        Ok((cols, _)) if cols[1].iter().sum::<f64>() >= 20.0 => (statistic(what, &cols) - v).abs() <= 10.0 * spread(what, &cols) + 1e-9 * v.abs(),
        // 当てはまる標本が少なすぎれば、比べられない
        _ => true,
    }
}

fn scalar(v: Val) -> Result<Expr, String> {
    match v {
        Val::S(s) => Ok(s),
        Val::Fn { .. } => Err("内部エラー: 平均が関数になりました".into()),
    }
}

// ---------------------------------------------------------------------------
// 共分散・相関
// ---------------------------------------------------------------------------

/// `@cov(X,Y)`: 共分散 $E[(X-E[X])(Y-E[Y])]$。`cov(P)`（P は点の並びか行列）は、共分散行列
pub(crate) fn cov(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    if let [p] = args {
        if !super::named_in(p) {
            return crate::views::principal::cov(x, p);
        }
    }
    joint(x, args, Statistic::Cov)
}

/// `@corr(X,Y)`: 相関係数（共分散 ÷ 標準偏差の積）
pub(crate) fn corr(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    joint(x, args, Statistic::Corr)
}

fn joint(x: &mut Expander, args: &[Expr], what: Statistic) -> Result<Val, String> {
    let title = if what == Statistic::Cov { "共分散 Cov" } else { "相関係数 ρ" };
    let [a, b] = args else { return Err(format!("{title} は、2 つの量をカンマで分けて書いてください（例: Cov(X, Y)）")) };
    let flat = |v: f64, name: &str| if what == Statistic::Corr && v == 0.0 { Err(format!("{name}の標準偏差が 0 なので、相関係数は決まりません")) } else { Ok(()) };
    if let Some([p, q]) = crate::views::spread::data_pair(x, a, b)? {
        for (v, name) in [(&p, "1 つ目の並び"), (&q, "2 つ目の並び")] {
            flat(statistic(Statistic::Var, std::slice::from_ref(v)), name)?;
        }
        return Ok(Val::S(num(statistic(what, &[p, q]))));
    }
    let parts = inner(x, &[a, b])?;
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_))) {
        return Err(format!("{title} の 2 つは、どちらも数 1 つの量にしてください（点なら成分ごとに書く）"));
    }
    let fixed = parts.iter().all(|p| free_vars(p, x.params).is_empty());
    let mut exact = None;
    if fixed {
        // Cov(X, X)・Var(X)・Var(Y)
        let one = |p: &Expr, q: &Expr| -> Result<Reached, String> { together(p, q, x.params) };
        let all = if what == Statistic::Cov { vec![one(&parts[0], &parts[1])?] } else { vec![one(&parts[0], &parts[1])?, one(&parts[0], &parts[0])?, one(&parts[1], &parts[1])?] };
        if all.iter().any(|r| matches!(r, Reached::Endless)) {
            return Err(format!("この 2 つの量の{}は決まりません（分散が有限でない量があります）", if what == Statistic::Cov { "共分散" } else { "相関係数" }));
        }
        let values: Option<Vec<(f64, How)>> = all.iter().map(|r| if let Reached::Value(v, how) = r { Some((*v, *how)) } else { None }).collect();
        if let Some(v) = values {
            let how = v.iter().fold(How::Sum, |h, p| if p.1 > h { p.1 } else { h });
            let value = if let [c, p, q] = v.as_slice() {
                flat(p.0, "1 つ目の量")?;
                flat(q.0, "2 つ目の量")?;
                (c.0 / (p.0 * q.0).sqrt()).clamp(-1.0, 1.0)
            } else {
                v[0].0
            };
            exact = Some((num(value), how));
        } else if what == Statistic::Corr {
            for (r, name) in all[1..].iter().zip(["1 つ目の量", "2 つ目の量"]) {
                if let Reached::Value(v, _) = r {
                    flat(*v, name)?;
                }
            }
        }
        if !parts.iter().any(random) {
            return Ok(Val::S(num(0.0)));
        }
    } else {
        // 時刻に座標の入った過程の値の 1 次式（文書 36 の RG9）
        exact = increments::symbolic(if what == Statistic::Cov { "cov" } else { "corr" }, &parts, x.params).map(|e| (e, How::Sum));
    }
    summarize(x, parts, what, exact)
}

/// 2 つの量の共分散を、分布の式か、和・積分で
pub(super) fn together(a: &Expr, b: &Expr, params: &Params) -> Result<Reached, String> {
    if let Some((v, how)) = given::shared(a, b, params) {
        return Ok(Reached::Value(v, how));
    }
    if let Some(v) = increments::shared(a, b, params) {
        return Ok(Reached::Value(v, How::Sum));
    }
    if let Some(r) = crate::views::stochastic::known(crate::views::stochastic::What::Cov, &[a, b], params) {
        if r.is_ok() || increments::split(&[a.clone(), b.clone()], params).is_none() {
            return r.map(|(v, exact)| Reached::Value(v, if exact { How::Sum } else { How::Integral }));
        }
    }
    let own = increments::split(&[a.clone(), b.clone()], params);
    let (a, b) = own.as_ref().map_or((a, b), |o| (&o[0], &o[1]));
    if let (Some((_, p)), Some((_, q))) = (parts_of(a, params), parts_of(b, params)) {
        // 共通の乱数の分だけ。共通の乱数が無くても、平均の無い量があれば決まらない
        let known = |l: &[(Expr, f64)]| l.iter().all(|t| moments(&t.0).is_some_and(|(m, _)| matches!(m, Expr::Num(v) if v.is_finite())));
        if !known(&p) || !known(&q) {
            return Ok(Reached::Endless);
        }
        return Ok(match expect::cov(&p, &q) {
            Some(v) if v.is_finite() => Reached::Value(v, How::Sum),
            _ => Reached::Endless,
        });
    }
    let mut t = Terms::new(None, params);
    let mut middle = |e: &Expr| t.mean(e, 1.0);
    let (p, q) = match (middle(a), middle(b)) {
        (Ok(p), Ok(q)) => (p, q),
        (Err(Failure::Endless), _) | (_, Err(Failure::Endless)) => return Ok(Reached::Endless),
        _ => return Ok(Reached::No),
    };
    let off = |e: &Expr, m: f64| sub(e.clone(), num(m));
    let product = if a == b { bin(BinOp::Pow, off(a, p), num(2.0)) } else { mul(off(a, p), off(b, q)) };
    Ok(match t.mean(&product, 1.0) {
        Ok(v) => Reached::Value(v, t.how()),
        Err(Failure::Endless) => Reached::Endless,
        Err(_) => Reached::No,
    })
}

/// 標本でない共分散と、その大きさの目安（標準偏差の積）。求められなければ `None`
pub(super) fn covariance(a: &Expr, b: &Expr, params: &Params) -> Option<(f64, f64)> {
    let value = |p: &Expr, q: &Expr| match together(p, q, params) {
        Ok(Reached::Value(v, _)) if v.is_finite() => Some(v),
        _ => None,
    };
    Some((value(a, b)?, (value(a, a)? * value(b, b)?).sqrt()))
}

// ---------------------------------------------------------------------------
// E[X ∣ Y]
// ---------------------------------------------------------------------------

pub(super) fn given_var_name(k: usize) -> String {
    format!("{GIVEN}{k}")
}

/// $Y$ の値（変数 [`GIVEN`]）の式にした $E[g\mid Y_1,\dots]$。作れなければ `None`
pub(super) fn formula(g: &Expr, ys: &[Expr], params: &Params) -> Option<(Expr, How)> {
    if !ys.iter().chain([g]).all(|e| free_vars(e, params).is_empty()) {
        return None;
    }
    let at: Vec<Expr> = (0..ys.len()).map(|k| Expr::Var(given_var_name(k))).collect();
    given::given_value(g, ys, &at, params).or_else(|| exchanged(g, ys, params)).or_else(|| listed(g, ys, params)).or_else(|| projected(g, ys, params))
}

/// 量が宣言した乱数 1 つの 1 次式 $c + dN$（$d\ne0$）なら、(節, c, d)
fn lone(y: &Expr, params: &Params) -> Option<(Expr, f64, f64)> {
    let (c, terms) = parts_of(y, params)?;
    match terms.as_slice() {
        [(n, d)] => Some((n.clone(), c, *d)),
        _ => None,
    }
}

/// 条件の量が、どれも別々の乱数 1 つの 1 次式のとき、節を値の変数の式に替える表
fn swaps(ys: &[Expr], params: &Params) -> Option<Vec<(Expr, Expr)>> {
    let mut out: Vec<(Expr, Expr)> = Vec::new();
    for (k, y) in ys.iter().enumerate() {
        let (n, c, d) = lone(y, params)?;
        if out.iter().any(|t| t.0 == n) {
            return None;
        }
        let v = Expr::Var(given_var_name(k));
        out.push((n, if c == 0.0 && d == 1.0 { v } else { div(sub(v, num(c)), num(d)) }));
    }
    Some(out)
}

fn swapped(e: &Expr, table: &[(Expr, Expr)]) -> Expr {
    e.rewrite(&|n: &Expr| table.iter().find(|t| t.0 == *n).map(|t| t.1.clone()))
}

/// 条件の乱数を値に替え、ほかの乱数を平均に替える（$E[XY+W\mid Y] = E[X]\,y + E[W]$）
fn exchanged(g: &Expr, ys: &[Expr], params: &Params) -> Option<(Expr, How)> {
    let table = swaps(ys, params)?;
    let known = |n: &Expr| table.iter().any(|t| t.0 == *n);
    let mut t = Terms::new(None, params);
    let mut out: Option<Expr> = None;
    for factors in opened(g, params)? {
        let mut product: Option<Expr> = None;
        let mut times = |e: Expr| product = Some(product.take().map_or(e.clone(), |p| mul(p, e)));
        let sets: Vec<Vec<Expr>> = factors.iter().map(nodes).collect::<Option<_>>()?;
        // 条件の乱数だけの因子はそのまま、ほかの乱数の入った因子は、まとめて平均に
        let mut rest: Vec<Expr> = Vec::new();
        let mut others: Vec<Expr> = Vec::new();
        let mut mixed = false;
        for (f, own) in factors.iter().zip(&sets) {
            if own.iter().all(known) {
                times(swapped(f, &table));
                continue;
            }
            mixed |= own.iter().any(known);
            others.extend(own.iter().filter(|n| !known(n) && !others.contains(n)).cloned().collect::<Vec<_>>());
            rest.push(f.clone());
        }
        if !rest.is_empty() {
            let all = rest.into_iter().reduce(mul)?;
            if !mixed {
                times(num(t.total(&all).ok()?));
            } else {
                // ほかの乱数が離散なら、値ごとの和
                let lists: Vec<Vec<(f64, f64)>> = others.iter().map(atoms_of).collect::<Option<_>>()?;
                if lists.iter().map(Vec::len).product::<usize>() > CASES {
                    return None;
                }
                let sum = grid(&lists).into_iter().map(|(at, p)| {
                    let e = all.rewrite(&|n: &Expr| others.iter().position(|o| o == n).map(|k| num(at[k])));
                    mul(num(p), swapped(&e, &table))
                });
                times(sum.reduce(add)?);
            }
        }
        let product = product.unwrap_or(num(1.0));
        out = Some(out.take().map_or(product.clone(), |o| add(o, product)));
    }
    Some((out.unwrap_or(num(0.0)), t.how()))
}

/// 値の組すべてと、その確率
fn grid(lists: &[Vec<(f64, f64)>]) -> Vec<(Vec<f64>, f64)> {
    lists.iter().fold(vec![(Vec::new(), 1.0)], |out, l| {
        out.iter().flat_map(|(at, p)| l.iter().map(move |(v, q)| (at.iter().copied().chain([*v]).collect(), p * q))).collect()
    })
}

/// $Y$ が離散の乱数だけの量（$Y = X_1 + X_2$）のとき、$Y$ の値ごとの確率と平均
pub(super) fn table_of_values(g: &Expr, y: &Expr, params: &Params) -> Option<(Vec<(f64, f64, f64)>, How)> {
    let names = nodes(y)?;
    let lists: Vec<Vec<(f64, f64)>> = names.iter().map(atoms_of).collect::<Option<_>>()?;
    if names.is_empty() || lists.iter().map(Vec::len).fold(1, usize::saturating_mul) > PAIRS {
        return None;
    }
    let mut how = How::Sum;
    let mut rows: Vec<(f64, f64, f64)> = Vec::new();
    let mut t = Terms::new(None, params);
    for (at, p) in grid(&lists) {
        let put = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|o| o == n).map(|k| num(at[k])));
        let v = constant(&put(y), params)?;
        let m = t.total(&put(g)).ok()?;
        how = if t.how() > how { t.how() } else { how };
        match rows.iter_mut().find(|r| (r.0 - v).abs() <= 1e-9 * v.abs().max(1.0)) {
            Some(r) => {
                r.1 += p;
                r.2 += p * m;
            }
            None => rows.push((v, p, p * m)),
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.iter_mut().for_each(|r| r.2 /= r.1);
    Some((rows, how))
}

/// 値ごとの場合分けの式
fn listed(g: &Expr, ys: &[Expr], params: &Params) -> Option<(Expr, How)> {
    let [y] = ys else { return None };
    let (rows, how) = table_of_values(g, y, params)?;
    if rows.len() > CASES {
        return None;
    }
    let v = Expr::Var(given_var_name(0));
    let cases = rows.iter().rev().fold(num(f64::NAN), |rest, (at, _, m)| {
        let miss = call(Func::Abs, vec![sub(v.clone(), num(*at))]);
        when(sub(num(1e-9 * at.abs().max(1.0)), miss), num(*m), rest)
    });
    Some((cases, how))
}

/// 正規分布の 1 次式どうし: 直線 $m_g + \frac{\operatorname{Cov}(g,Y)}{\operatorname{Var}Y}(y - m_Y)$
fn projected(g: &Expr, ys: &[Expr], params: &Params) -> Option<(Expr, How)> {
    let [y] = ys else { return None };
    let ((c, own), (b, base)) = (parts_of(g, params)?, parts_of(y, params)?);
    let ((m, _), (my, var)) = (expect::law_of_sum(&own)?, expect::law_of_sum(&base)?);
    (var > 0.0).then_some(())?;
    let slope = expect::cov(&own, &base)? / var;
    Some((add(num(c + m), mul(num(slope), sub(Expr::Var(given_var_name(0)), num(b + my)))), How::Sum))
}

/// `@meangiven(X,Y,…)`: 条件つき期待値 $E[X\mid Y]$（$Y$ で決まる乱数）
pub(crate) fn given_mean(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    given(x, args, false)
}

/// `@vargiven(X,Y,…)`: 条件つき分散 $E[X^2\mid Y]-E[X\mid Y]^2$
pub(crate) fn given_var(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    given(x, args, true)
}

fn given(x: &mut Expander, args: &[Expr], spread: bool) -> Result<Val, String> {
    let [g, ys @ ..] = args else { return Err("条件つきの平均は E[X ∣ Y] の形で書いてください".into()) };
    let parts = inner(x, &std::iter::once(g).chain(ys).collect::<Vec<_>>())?;
    let (g, ys) = (&parts[0], &parts[1..]);
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_))) {
        return Err("E[X ∣ Y] の X と Y は、数 1 つの量にしてください".into());
    }
    let e = both(g, ys, spread, x.params).ok_or("この E[X ∣ Y] は、Y の式にできません（E[X ∣ Y] だけの行なら、標本から曲線を描けます。Y > 0 のような条件なら、値にできます）")?.0;
    let e = e.substitute(&|v: &str| ys.iter().enumerate().find(|(k, _)| given_var_name(*k) == v).map(|(_, y)| y.clone()));
    crate::expand::add_note("E[X ∣ Y] は Y で決まる乱数（Y の値ごとの X の平均。分布の式から）");
    // 標本 1 本で読む行では、その標本の値
    Ok(Val::S(match single_sample() {
        Some(k) => {
            SINGLE.set(SINGLE.get() + 1);
            e.substitute(&|v: &str| (v == SAMPLE).then(|| num(k as f64)))
        }
        None => e,
    }))
}

/// 値ごとの平均か分散の式
pub(super) fn both(g: &Expr, ys: &[Expr], spread: bool, params: &Params) -> Option<(Expr, How)> {
    let (m, how) = formula(g, ys, params)?;
    if !spread {
        return Some((m, how));
    }
    // 正規分布の 1 次式どうしなら、残りの分散はどの値でも同じ
    if let ([y], Some((_, own))) = (ys, parts_of(g, params)) {
        if let Some((_, base)) = parts_of(y, params) {
            if let (Some((_, all)), Some((_, var))) = (expect::law_of_sum(&own), expect::law_of_sum(&base)) {
                if var > 0.0 {
                    return Some((num((all - expect::cov(&own, &base)?.powi(2) / var).max(0.0)), How::Sum));
                }
            }
        }
    }
    let (q, other) = formula(&bin(BinOp::Pow, g.clone(), num(2.0)), ys, params)?;
    Some((sub(q, bin(BinOp::Pow, m, num(2.0))), if other > how { other } else { how }))
}

/// `E[X ∣ Y]`・`Var(X ∣ Y)` だけの行の絵
pub(super) fn given_row(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    if !text.contains("given(") {
        return Ok(None);
    }
    let Ok(Expr::Op { op, args }) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(None) };
    let (spread, [g, y]) = (op == "vargiven", args.as_slice()) else { return Ok(None) };
    if !spread && op != "meangiven" {
        return Ok(None);
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    let parts = inner(&mut x, &[g, y])?;
    if parts.iter().any(|p| matches!(p, Expr::Tuple(_))) {
        return Err("E[X ∣ Y] の X と Y は、数 1 つの量にしてください".into());
    }
    if parts.iter().any(|p| !free_vars(p, row.params).is_empty()) {
        return Ok(None);
    }
    let (g, y) = (&parts[0], &parts[1]);
    if !random(y) {
        return Err("∣ の右に乱数がありません".into());
    }
    // 札に出す名前は、書いた文から
    let written = row.source.split_once('∣').map(|(a, b)| (a.rsplit(['[', '(']).next().unwrap_or("X").trim().to_string(), b.trim_end_matches([']', ')', ' ']).trim().to_string()));
    let plain = |s: &str, or: &str| if !s.is_empty() && s.chars().count() <= 3 && s.chars().all(char::is_alphanumeric) { s.to_string() } else { or.to_string() };
    let (a, b) = written.map_or(("X".into(), "Y".into()), |(a, b)| (plain(&a, "左の量"), plain(&b, "右の量")));
    let what = if spread { "分散" } else { "平均" };
    let mut s = Scene::new(format!("{b} の値ごとの、{a} の{what}"));
    if !row.draw {
        return Ok(Some(s));
    }
    let (cols, done) = columns(&[y.clone(), g.clone()], row.params, count(DRAWN))?;
    let kept: Vec<usize> = (0..done).filter(|&k| cols.iter().all(|c| c[k].is_finite())).collect();
    if kept.is_empty() {
        return Err("この量には、実数の値がある標本が 1 つもありません（ln や √ の中が負になる・0 で割るなど）".into());
    }
    // 分散は、散布図と縦の目盛りの意味が違うので、点は描かない
    if !spread {
        let points: Vec<P3> = kept.iter().map(|&k| row.place(&[cols[0][k], cols[1][k]])).collect();
        let at = s.point(Layer::new(Role::Aux, &points).named("標本"));
        if !row.coarse && points.len() >= 20 {
            let times = steps(points.len(), 24, 1);
            let track = Track { target: Target::Points(at), part: Part::Shown, data: times.iter().flat_map(|&m| [0.0, m as f64]).collect() };
            s.frames = Some(growing(&times, vec![track]));
        }
    }
    s.note(format!("横は {b}、縦は {a} の{what}{}", if spread { "" } else { "（点は標本）" }));
    let mean_of = |rows: Vec<(f64, f64, f64)>, how: How| -> Option<(Vec<(f64, f64, f64)>, How)> { Some((rows, how)) };
    let table = table_of_values(g, y, row.params).and_then(|(m, how)| {
        if !spread {
            return mean_of(m, how);
        }
        let (q, other) = table_of_values(&bin(BinOp::Pow, g.clone(), num(2.0)), y, row.params)?;
        mean_of(m.iter().zip(&q).map(|(a, b)| (a.0, a.1, (b.2 - a.2 * a.2).max(0.0))).collect(), if other > how { other } else { how })
    });
    let told = |how: How| if how == How::Sum { "（正確。標本でなく、分布の式から）" } else { "（標本でなく、密度の積分から）" };
    if let Some((rows, how)) = table {
        let shown: Vec<&(f64, f64, f64)> = rows.iter().filter(|r| r.1 > 1e-6).collect();
        let points: Vec<P3> = shown.iter().map(|r| row.place(&[r.0, r.2])).collect();
        let name = format!("{b} の値ごとの{what}");
        s.point(Layer { pieces: (0..points.len() as u32).collect(), tags: shown.iter().map(|r| format!("{b} = {}：{what} {}（確率 {}）", short(r.0), short(r.2), short(r.1))).collect(), ..Layer::new(Role::Result, &points) }.named(&name));
        s.line(Layer::new(Role::Faint, &points));
        s.note(format!("{b} の値ごとの{what}は点{}", told(how)));
        let list: Vec<String> = shown.iter().take(8).map(|r| format!("{b} = {} なら {}", short(r.0), short(r.2))).collect();
        s.note(format!("{}{}", list.join("、"), if shown.len() > 8 { " など" } else { "" }));
    } else {
        curve(row, &mut s, (g, y), spread, (&a, &b), &kept.iter().map(|&k| (cols[0][k], cols[1][k])).collect::<Vec<_>>())?;
    }
    if !spread {
        if let Ok(Reached::Value(m, how)) = reached(g, None, Statistic::Mean, row.params) {
            s.note(format!("この{what}を {b} でもう一度平均すると、{a} の平均 {}{}", short(m), if how == How::Sum { "" } else { "（積分から）" }));
        }
    }
    Ok(Some(s))
}

/// 続いた $Y$: 値ごとの平均の曲線（式 → 値ごとの積分 → 標本の近くの平均）
fn curve(row: &Row, s: &mut Scene, (g, y): (&Expr, &Expr), spread: bool, (a, b): (&str, &str), sample: &[(f64, f64)]) -> Result<(), String> {
    let what = if spread { "分散" } else { "平均" };
    let mut at: Vec<f64> = sample.iter().map(|p| p.0).collect();
    at.sort_by(f64::total_cmp);
    let (lo, hi) = (at[0], at[at.len() - 1]);
    // 裾の長い量では、標本の順位でも点を取る
    let spots = |n: usize| -> Vec<f64> {
        let mut xs: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).chain((0..n).map(|k| at[k * (at.len() - 1) / n])).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        xs
    };
    let put = |xs: &[f64], ys: &[f64]| -> Vec<P3> { xs.iter().zip(ys).map(|(x, y)| if y.is_finite() { row.place(&[*x, *y]) } else { BREAK }).collect() };
    let name = format!("{b} の値ごとの{what}");
    if let Some((e, how)) = both(g, std::slice::from_ref(y), spread, row.params) {
        let prog = row.compile(&e, &[given_var_name(0).as_str()])?;
        let xs = spots(400);
        let mut ys = vec![0.0; xs.len()];
        prog.eval_batch_real(&[&xs], &mut ys);
        s.line(Layer::new(Role::Result, &put(&xs, &ys)).named(&name));
        s.note(format!("曲線は {b} の値ごとの{what}{}", if how == How::Sum { "（正確。標本でなく、分布の式から）" } else { "（標本でなく、密度の積分から）" }));
        return Ok(());
    }
    // 値を 1 つずつ入れて積分する
    if let Some((node, c, d)) = lone(y, row.params) {
        let job = timing::job();
        let xs = spots(60);
        let value = |v: f64| -> Option<f64> {
            let put = |e: &Expr| e.rewrite(&|n: &Expr| (*n == node).then(|| num((v - c) / d)));
            match reached(&put(g), None, if spread { Statistic::Var } else { Statistic::Mean }, row.params).ok()? {
                Reached::Value(m, _) => Some(m),
                _ => None,
            }
        };
        let mut ys = Vec::new();
        for (k, v) in xs.iter().enumerate() {
            match value(*v) {
                Some(m) if k < 8 || !job.out_of_time() => ys.push(m),
                _ => break,
            }
        }
        if ys.len() == xs.len() {
            s.line(Layer::new(Role::Result, &put(&xs, &ys)).named(&name));
            s.note(format!("曲線は {b} の値ごとの{what}（標本でなく、密度の積分から）"));
            return Ok(());
        }
    }
    // 標本の近くの平均: 近さの重み（正規分布の山）を付けた平均
    let h = fieldnum::spread::bandwidth(&at).max(1e-3 * (hi - lo));
    if !(h > 0.0) {
        return Err(format!("{b} がいつも同じ値なので、値ごとの{what}は 1 つだけです"));
    }
    let edge = |p: f64| at[((at.len() - 1) as f64 * p) as usize];
    let (from, to) = (edge(0.01), edge(0.99));
    let xs: Vec<f64> = (0..=160).map(|k| from + (to - from) * k as f64 / 160.0).collect();
    let ys: Vec<f64> = xs
        .iter()
        .map(|x| {
            let (mut w0, mut w1, mut w2) = (0.0, 0.0, 0.0);
            for (u, v) in sample {
                let w = (-0.5 * ((u - x) / h).powi(2)).exp();
                w0 += w;
                w1 += w * v;
                w2 += w * v * v;
            }
            if spread { w2 / w0 - (w1 / w0).powi(2) } else { w1 / w0 }
        })
        .collect();
    s.line(Layer::new(Role::Result, &put(&xs, &ys)).named(&name));
    s.note(format!("曲線は、標本 {} 個から見積もった {b} の値ごとの{what}（{b} の近い標本ほど重くした {a} の{what}。近さの幅 {}。標本の少ない両端は描きません）", timing::count_text(sample.len() as f64), short(h)));
    Ok(())
}

// ---------------------------------------------------------------------------
// 値の等式の行
// ---------------------------------------------------------------------------

/// 値を並べて比べる行の口。値だけでは真偽の決まらない行（値が等しい等式・∀ の文）は、定義の式に開いて文の判定に渡す（[`super::stated`]）
pub fn equality(row: &Row) -> Result<Shaped, String> {
    let known = |kind: &str| kind.contains("成り立つ（真）") || kind.contains("成り立たない（偽）");
    let out = compared(row);
    if matches!(&out, Ok(Shaped::Scene(s)) if known(&s.kind) || s.kind.contains("の定義")) || matches!(&out, Ok(Shaped::Rewrite(_))) {
        return out;
    }
    let Some((truth, at)) = super::stated::decided(row) else { return out };
    let head = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    let head = if at.is_empty() { head.to_string() } else { format!("{head}。{}: {at}", if truth { "例" } else { "反例" }) };
    // ∀ の行の曲線の図: 真偽がスライダーで入れ替わっても、注の行の数を変えない（種類の文に「正確な値」とある）
    let drawn = matches!(&out, Ok(Shaped::Scene(_))) && row.source.trim_start().starts_with("@forall");
    let mut same = false;
    let mut s = match out {
        // 両辺の値・曲線の絵は、そのまま
        Ok(Shaped::Scene(mut s)) => {
            same = s.notes.iter().any(|n| n.starts_with("両辺は同じ値です"));
            s.notes.retain(|n| !n.contains("証明ではありません") && !n.contains("確かめていません"));
            // 標本の値は、正確に決まった後には要らない
            let sampled = s.kind.contains("標本");
            s.notes.retain(|n| !sampled || !n.contains("標本"));
            s.kind = if s.kind.starts_with("左辺") && !sampled { format!("{head}。{}", s.kind) } else { head };
            s
        }
        _ => Scene::new(head),
    };
    const HOW: &str = "確率・平均・密度を分布の定義の式に直して、式の計算で確かめました（標本は使っていません）";
    if !drawn {
        s.note(if same { format!("両辺は同じ値です。{HOW}") } else { HOW.into() });
    }
    Ok(Shaped::Scene(s))
}

/// [`equality_row`] と、乱数を引数に取る定義の行の口（`Var(X) = …` は関数の定義の形なので、ほかの機能より先に見る）
fn compared(row: &Row) -> Result<Shaped, String> {
    let defs = current_defs();
    if let Some(Held::Rule(args, _)) = defs.views.iter().find(|c| c.line.trim() == row.source).and_then(held) {
        let name = crate::expand::pretty_name(&row.source[..row.source.find('(').unwrap_or(0)].trim().trim_matches(['{', '}']).to_string());
        crate::expand::set_kind(format!("{name}({}) の定義（{} に乱数を渡して使います）", args.join(", "), args.join("・")));
        return Ok(Shaped::Scene(Scene::new("定義".to_string())));
    }
    // 独立の行 B ⟂ (X, Z)（⟂ は式の字句に無いので、左右を別々に見る）
    if row.source.contains('⟂') && !defs.views.is_empty() {
        return apart::row(row);
    }
    // 量の分布の主張 X + Y ∼ Poisson(5)
    if row.source.contains('∼') && !defs.views.is_empty() {
        if let Some(s) = same_law::row(row)? {
            return Ok(Shaped::Scene(s));
        }
    }
    // 乱数の無い一覧では、データの平均の等式 E[P] = (2, 3) だけ
    if defs.views.is_empty() && !["@mean(", "@cov(", "@corr("].iter().any(|m| row.source.contains(m)) || row.source.contains(['∼', '⇔']) || !mentions(row.source, &defs.views) {
        return Ok(Shaped::No);
    }
    // 和の極限（大数の法則・中心極限定理）と、値の不等式（文書 36 の RG9）
    if let Some(s) = limits::row(row)? {
        return Ok(Shaped::Scene(s));
    }
    if row.source.contains(['<', '>', '≤', '≥']) {
        let taken = |n: &str| words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
        if let Some(s) = inequality::row(row, &taken)? {
            return Ok(Shaped::Scene(s));
        }
    }
    if !row.source.contains('=') {
        return Ok(Shaped::No);
    }
    let taken = |n: &str| words::taken(n, row.source, row.params, &defs.views, &defs.views.lines());
    Ok(equality_row(row, &defs.views, &taken)?.map_or(Shaped::No, Shaped::Scene))
}

/// 両辺が確率・平均・分散の値だけの等式の行 $\operatorname{Var}(X) = E[X^2]-E[X]^2$: 両辺の値を並べる（標本の値では、等しいと言わない）
pub(super) fn equality_row(row: &Row, claims: &crate::views::Claims, taken: &dyn Fn(&str) -> bool) -> Result<Option<Scene>, String> {
    let Some(sides) = crate::views::split_outside(row.source, '=').filter(|v| v.len() == 2) else { return Ok(None) };
    if sides.iter().any(|s| s.text.is_empty() || s.text.ends_with(['<', '>', '!', ':'])) {
        return Ok(None);
    }
    let mut parsed = Vec::new();
    for side in &sides {
        let text = words::rewritten(&side.text, claims, taken).unwrap_or_else(|| side.text.clone());
        let Ok(e) = crate::parser::parse_with(&text, &crate::expand::names()) else { return Ok(None) };
        parsed.push((text, e));
    }
    // 左辺が名前 1 つ（Y = …）なら定義、確率・平均の無い等式はほかの行
    let valued = |t: &str| ["@prob", "@mean(", "@var(", "@cov", "@corr", "@cumulant", "@pdf", "{median}", "{quantile}", "{std}", "{iqr}"].iter().any(|n| t.contains(n));
    // M''(0) − M'(0)² = Var(X) のように、左が計算の式なら、右だけにあってもよい
    let formula = matches!(parsed[0].1, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) && valued(&parsed[1].0);
    if !(valued(&parsed[0].0) || formula) || matches!(parsed[0].1, Expr::Var(_)) {
        return Ok(None);
    }
    let mut out = Vec::new();
    let mut points: Vec<Option<Vec<f64>>> = Vec::new();
    // 確率 1 つで、狭い所を落としていても、本当の値は求めた値以上のもの
    let mut low = Vec::new();
    for (_, e) in &parsed {
        ESTIMATES.with(|s| *s.borrow_mut() = Some(Vec::new()));
        let before = crate::expand::notes();
        let all = reading(Which::All, || crate::expand::expand(e, row.params)).map_err(explain);
        let found = ESTIMATES.with(|s| s.borrow_mut().take()).unwrap_or_default();
        // 和の番号ごとの確率 P(Z=5 ∣ X=x) は、標本の平均の式のまま入っていることがある
        let sampled = crate::expand::notes().iter().any(|n| n.contains("標本 ") && !before.contains(n));
        let all = all?;
        let vars: Vec<String> = (0..found.len()).map(estimate_name).collect();
        if let Expr::Tuple(items) = &all {
            // 点の並びの平均の点
            points.push(if found.is_empty() { items.iter().map(|e| constant(e, row.params)).collect::<Option<Vec<f64>>>() } else { None });
            continue;
        }
        if random(&all) || matches!(all, Expr::Tuple(_) | Expr::List(..)) || free_vars(&all, row.params).iter().any(|v| !vars.contains(v)) {
            return Ok(None);
        }
        let exact = found.iter().all(|f| f.exact.is_some());
        let value = {
            let at = |v: &str| vars.iter().position(|n| n == v).map(|k| num(found[k].exact.map_or_else(|| statistic(found[k].what, &found[k].columns), |e| e.0)));
            constant(&all.substitute(&at), row.params)
        };
        let text = if found.is_empty() { value.map_or("値なし".into(), short) } else { value_scene(&Row { draw: false, ..*row }, &all, &vars, &found)?.kind };
        let integral = found.iter().any(|f| matches!(f.exact, Some((_, How::Integral))));
        // 狭い所で値の飛ぶ式は、飛ぶ所を落としているかもしれない
        let odd = integral && super::inequality::jumpy(e);
        low.push(odd && super::inequality::one_chance(e));
        let exact = exact && !odd && !sampled;
        out.push((text, value, exact, integral));
    }
    if !points.is_empty() {
        let [Some(a), Some(b)] = points.as_slice() else { return Ok(None) };
        let text = |v: &[f64]| format!("({})", v.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", "));
        let near = a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-3));
        let mut s = Scene::new(format!("左辺: {}、右辺: {}", text(a), text(b)));
        s.note(if near { "両辺は同じ点です（計算の丸めの範囲で。証明ではありません）" } else { "両辺は違う点です" });
        return Ok(Some(s));
    }
    // 厳密値の道で、両辺の差が 0 と示せるか（二項分布の P(X=5) = 63/256）
    let proved = || {
        let term = |k: usize| crate::exact::evaluate_term(&parsed[k].0, row.params).ok().filter(|t| !t.1).map(|t| t.0);
        let gap = crate::exact::term::sub(term(0)?, term(1)?);
        Some(crate::exact::vanish::simple(&gap, &Default::default()).is_zero())
    };
    let (word, same) = match (&out[0], &out[1]) {
        ((_, Some(a), true, i), (_, Some(b), true, j)) => {
            // 密度の積分の値は、求積の誤差の分までは違うと言わない
            let near = (a - b).abs() <= if *i || *j { 1e-6 } else { 1e-9 } * a.abs().max(b.abs()).max(1e-3);
            if !near {
                ("成り立たない（偽）。", "両辺は違う値です")
            } else if proved() == Some(true) {
                ("成り立つ（真）。", "両辺は同じ値です（厳密値で確かめました）")
            } else {
                // 片側だけがちょうど 0（$P(X>10)$ と 0）や、求積の誤差の分は、同じ値と言わない
                let close = (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-3) && (*a == 0.0) == (*b == 0.0);
                ("", if close { "両辺は同じ値です（計算の丸めの範囲で。証明ではありません）" } else { "両辺の差は計算の誤差の範囲です（等しいかは確かめていません）" })
            }
        }
        _ if low.as_slice() == [true, false] && out[1].2 && matches!((out[0].1, out[1].1), (Some(a), Some(b)) if a > b + 1e-6 * a) || low.as_slice() == [false, true] && out[0].2 && matches!((out[0].1, out[1].1), (Some(a), Some(b)) if b > a + 1e-6 * b) => ("成り立たない（偽）。", "両辺は違う値です"),
        _ if out.iter().any(|o| !o.2 && o.3) && !out.iter().any(|o| o.0.contains("標本 ")) => ("", "狭い所で値の飛ぶ式の、積分の近似の値なので、等しいかは決められません"),
        _ => ("", "標本からの値が入っているので、等しいかは決められません"),
    };
    let mut s = Scene::new(format!("{word}左辺: {}、右辺: {}", out[0].0, out[1].0));
    s.note(same);
    Ok(Some(s))
}
