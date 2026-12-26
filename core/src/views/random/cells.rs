//! 場合の分かれる条件と、段の条件の確率（$P(\lfloor nX\rfloor=\lfloor nY\rfloor)$、$Y=BX+(1-B)Z$）を、標本でなく有限個の和で求める [`chance`]。
//!
//! 1. 離散の乱数（$B$）の値ごとに場合を分け、値を入れて式を簡単にする（$B=1$ なら $Y=X$、$B=0$ なら $Y=Z$）
//! 2. 場合ごとの条件が
//!    - $\lfloor cX+r\rfloor$（天井・四捨五入も）の 1 次式だけなら、段の境目で区間に分けて、区間の確率は分布関数の差から。別々の乱数は独立なので、
//!      値の和の分布は畳み込みで（$P(\lfloor nX\rfloor=\lfloor nZ\rfloor)=\sum_kP(\lfloor nX\rfloor=k)P(\lfloor nZ\rfloor=k)$）
//!    - 段が無ければ、分布の式から（[`super::exact_prob`]）
//! 3. どれかの場合が求められなければ `None`（今までの道・標本）

use super::expect::{atoms_of, nodes};
use super::*;

/// 場合の数・区間の数の目安（超えたら標本に任せる）
const CASES: usize = 20_000;
const CELLS: f64 = 2e6;
/// 分布関数の値を取る点の変数
const EDGE: &str = "#edge";

fn is_step(f: Func) -> bool {
    matches!(f, Func::Floor | Func::Ceil | Func::Round)
}

/// 条件の確率 $P(A)$・$P(A\mid B)$（`parts` は $\mathbf 1_{A\cap B}$ と $\mathbf 1_B$）
pub(super) fn chance(parts: &[Expr], params: &Params) -> Option<Result<f64, String>> {
    let whole = match parts.get(1) {
        Some(b) => total(b, params)?,
        None => 1.0,
    };
    if whole <= 0.0 {
        return Some(Err(moments::NEVER.into()));
    }
    let v = total(&parts[0], params)? / whole;
    // 境目を見落としていないかを、標本とも比べる
    let what = if parts.len() == 2 { Statistic::Ratio } else { Statistic::Mean };
    let (cols, _) = columns(parts, params, 4_000).ok()?;
    let enough = parts.len() == 1 || cols[1].iter().sum::<f64>() >= 20.0;
    if enough && (statistic(what, &cols) - v).abs() > 10.0 * spread(what, &cols).max(1.0 / 4_000.0) {
        return None;
    }
    Some(Ok(v.clamp(0.0, 1.0)))
}

/// 指示関数 1 つの平均。段も、離散と続いた値の混ざりも無ければ `None`（ほかの道が求める）
fn total(event: &Expr, params: &Params) -> Option<f64> {
    if !random(event) {
        return constant(event, params);
    }
    let all = nodes(event)?;
    let (discrete, other): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|n| atoms_of(n).is_some());
    let mut steps = false;
    walk(event, &mut |e| {
        steps |= matches!(e, Expr::Call(f, _) if is_step(*f)) && random(e);
        steps
    });
    if other.is_empty() || (discrete.is_empty() && !steps) {
        return None;
    }
    let lists: Vec<Vec<(f64, f64)>> = discrete.iter().map(atoms_of).collect::<Option<_>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if size > CASES {
        return None;
    }
    let mut out = Vec::with_capacity(size);
    for k in 0..size {
        let (mut rest, mut weight) = (k, 1.0);
        let at: Vec<f64> = lists.iter().map(|l| {
            let (v, p) = l[rest % l.len()];
            rest /= l.len();
            weight *= p;
            v
        }).collect();
        let e = event.rewrite(&|n: &Expr| discrete.iter().position(|d| d == n).map(|j| num(at[j])));
        out.push(weight * case(&e, params)?);
    }
    Some(crate::accurate::sum(&out))
}

/// 続いた値の乱数だけの条件（「かつ」）の確率
fn case(event: &Expr, params: &Params) -> Option<f64> {
    let e = tidy(event, params);
    if !random(&e) {
        return constant(&e, params);
    }
    let mut open: Vec<(Linear, bool)> = Vec::new();
    let mut margins = Vec::new();
    let mut stepped = true;
    for (m, strict) in events_of(&e)? {
        let l = linear(&m, params, &|e| matches!(e, Expr::Call(f, _) if is_step(*f)) || is_draw(e))?;
        let terms: Vec<(Expr, f64)> = l.terms.into_iter().filter(|t| t.1 != 0.0).collect();
        let rest = constant(&l.rest, params)?;
        if terms.is_empty() {
            // 乱数が打ち消し合った条件（⌊nX⌋ = ⌊nX⌋）
            if if strict { rest > slack(rest) } else { rest >= -slack(rest) } {
                continue;
            }
            return Some(0.0);
        }
        stepped &= terms.iter().all(|t| matches!(t.0, Expr::Call(f, _) if is_step(f)));
        margins.push((m, strict));
        open.push((Linear { rest: num(rest), terms }, strict));
    }
    if open.is_empty() {
        return Some(1.0);
    }
    if !stepped {
        return constant(&exact_prob(&margins, params).or_else(|| family::chance(&margins, params))?, params);
    }
    // 同じ乱数を使う条件どうしをまとめる（別のまとまりは独立）
    let mut groups: Vec<(Vec<Expr>, Vec<(Linear, bool)>)> = Vec::new();
    for c in open {
        let mut own: Vec<Expr> = c.0.terms.iter().filter_map(|t| nodes(&t.0)).flatten().collect();
        let (near, far): (Vec<_>, Vec<_>) = groups.into_iter().partition(|g| g.0.iter().any(|n| own.contains(n)));
        let mut all = Vec::new();
        for (n, l) in near {
            own.extend(n);
            all.extend(l);
        }
        all.push(c);
        groups = far;
        groups.push((own, all));
    }
    groups.iter().map(|(_, g)| group(g, params)).product()
}

fn slack(v: f64) -> f64 {
    1e-9 * v.abs().max(1.0)
}

/// 式を簡単にする: 乱数の無い所は数に、0・1 の積を消し、段の中は $cX+r$ の決まった書き方に（同じ段が同じ式になる）
fn tidy(e: &Expr, params: &Params) -> Expr {
    if !random(e) {
        return constant(e, params).map_or_else(|| e.clone(), num);
    }
    if is_draw(e) {
        return e.clone();
    }
    let t = |a: &Expr| tidy(a, params);
    match e {
        Expr::Neg(a) => crate::diff::neg(t(a)),
        Expr::Bin(BinOp::Add, a, b) => crate::diff::add(t(a), t(b)),
        Expr::Bin(BinOp::Sub, a, b) => crate::diff::sub(t(a), t(b)),
        Expr::Bin(BinOp::Mul, a, b) => crate::diff::mul(t(a), t(b)),
        Expr::Bin(BinOp::Div, a, b) => crate::diff::div(t(a), t(b)),
        Expr::Bin(op, a, b) => bin(*op, t(a), t(b)),
        Expr::Call(f, args) if is_step(*f) && args.len() == 1 => {
            let a = t(&args[0]);
            let line = linear(&a, params, &is_draw).and_then(|l| Some((constant(&l.rest, params)?, l.terms)));
            call(*f, vec![match line {
                Some((rest, terms)) => terms.into_iter().filter(|t| t.1 != 0.0).fold(num(rest), |s, (n, c)| crate::diff::add(s, crate::diff::mul(num(c), n))),
                None => a,
            }])
        }
        Expr::Call(f, args) => call(*f, args.iter().map(t).collect()),
        e => e.clone(),
    }
}

/// 同じ乱数を使う条件のまとまりの確率: どの条件も、同じ段の和 $S$ の何倍かについてのものだけ
fn group(conds: &[(Linear, bool)], params: &Params) -> Option<f64> {
    let base = &conds[0].0.terms;
    // S の範囲 [lo, hi]（端を含まないか）
    let (mut lo, mut hi) = ((f64::NEG_INFINITY, false), (f64::INFINITY, false));
    for (l, strict) in conds {
        if l.terms.len() != base.len() {
            return None;
        }
        let ratio = l.terms.iter().find(|t| t.0 == base[0].0)?.1 / base[0].1;
        for (n, c) in base {
            let own = l.terms.iter().find(|t| t.0 == *n)?.1;
            if (own - ratio * c).abs() > 1e-12 * own.abs() {
                return None;
            }
        }
        let Expr::Num(rest) = l.rest else { return None };
        let edge = -rest / ratio;
        if ratio > 0.0 {
            if edge > lo.0 || (edge == lo.0 && *strict) {
                lo = (edge, *strict);
            }
        } else if edge < hi.0 || (edge == hi.0 && *strict) {
            hi = (edge, *strict);
        }
    }
    // 乱数ごとに、段の和の値と確率
    let mut draws: Vec<(Expr, Vec<(Expr, f64)>)> = Vec::new();
    for (step, c) in base {
        let n = nodes(step)?;
        let [node] = n.as_slice() else { return None };
        match draws.iter_mut().find(|d| d.0 == *node) {
            Some(d) => d.1.push((step.clone(), *c)),
            None => draws.push((node.clone(), vec![(step.clone(), *c)])),
        }
    }
    let mut laws = draws.iter().map(|(n, t)| values(n, t, params)).collect::<Option<Vec<_>>>()?;
    laws.sort_by_key(Vec::len);
    let last = laws.pop()?;
    let mut sum = vec![(0.0, 1.0)];
    for l in laws {
        if sum.len() as f64 * l.len() as f64 > 10.0 * CELLS {
            return None;
        }
        sum = gathered(sum.iter().flat_map(|(a, p)| l.iter().map(move |(b, q)| (a + b, p * q))).collect());
    }
    // 最後の 1 つは、値の順に並べた確率の和を引く
    let mut below = vec![0.0];
    last.iter().for_each(|(_, p)| below.push(below[below.len() - 1] + p));
    let count = |edge: f64, with: bool| {
        let edge = if with { edge + slack(edge) } else { edge - slack(edge) };
        last.partition_point(|v| v.0 <= edge)
    };
    let parts: Vec<f64> = sum.iter().map(|(a, p)| {
        let (from, to) = (count(lo.0 - a, lo.1), count(hi.0 - a, !hi.1));
        // 値 1 つなら、和の差でなくその確率（桁を落とさない）
        p * if to == from + 1 { last[from].1 } else if to > from { below[to] - below[from] } else { 0.0 }
    }).collect();
    Some(crate::accurate::sum(&parts))
}

/// 値の順に並べて、同じ値の確率をまとめる
fn gathered(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(v.len());
    for (x, p) in v {
        match out.last_mut() {
            Some(l) if x - l.0 <= slack(x) => l.1 += p,
            _ => out.push((x, p)),
        }
    }
    out
}

/// 乱数 1 つの段の和 $\sum_jd_j\lfloor c_jX+r_j\rfloor$ の値と確率（段の境目で区間に分け、分布関数の差から）
fn values(node: &Expr, steps: &[(Expr, f64)], params: &Params) -> Option<Vec<(f64, f64)>> {
    let (lo, hi) = support(node)?;
    let mut edges = vec![lo, hi];
    let mut lines = Vec::new();
    for (e, d) in steps {
        let Expr::Call(f, args) = e else { return None };
        let l = linear(&args[0], params, &is_draw)?;
        let ([(_, c)], rest) = (l.terms.as_slice(), constant(&l.rest, params)?) else { return None };
        let shift = if *f == Func::Round { 0.5 } else { 0.0 };
        let (a, b) = (c * lo + rest + shift, c * hi + rest + shift);
        let (first, last) = (a.min(b).ceil(), a.max(b).floor());
        if !(last - first < CELLS) {
            return None;
        }
        let count = (last - first).max(-1.0) as i64;
        edges.extend((0..=count).map(|k| (first + k as f64 - rest - shift) / c).filter(|x| *x > lo && *x < hi));
        lines.push((*f, *c, rest, *d));
    }
    edges.sort_by(f64::total_cmp);
    edges.dedup();
    let prog = Program::compile_with(&cdf(node, Expr::Var(EDGE.into()), false)?, &[EDGE], params).ok()?;
    let mut below = vec![0.0; edges.len()];
    prog.eval_batch_real(&[&edges], &mut below);
    // 範囲の外は、無いか、丸めより小さい
    below[0] = 0.0;
    *below.last_mut()? = 1.0;
    let at = |x: f64| lines.iter().map(|(f, c, r, d)| d * match f {
        Func::Floor => (c * x + r).floor(),
        Func::Ceil => (c * x + r).ceil(),
        _ => (c * x + r + 0.5).floor(),
    }).sum::<f64>();
    let cells = edges.windows(2).zip(below.windows(2)).map(|(e, p)| (at(0.5 * (e[0] + e[1])), p[1] - p[0])).filter(|c| c.1 > 0.0);
    Some(gathered(cells.collect()))
}

/// 続いた値の乱数の、値の範囲。範囲に終わりの無い分布は、残りの確率が丸めより小さくなる所まで（裾の重い分布は `None`）
fn support(node: &Expr) -> Option<(f64, f64)> {
    let Expr::Call(_, args) = node else { return None };
    if args[0] == num(FROM_TABLE as f64) {
        let Expr::Num(id) = args[1] else { return None };
        let t = table(id as u64)?;
        let Table::Density(d, _) = &*t else { return None };
        let (a, b) = (d.quantile(0.0), d.quantile(1.0));
        return (a.is_finite() && b.is_finite()).then_some((a, b));
    }
    let (law, _) = law_of_node(node)?;
    let (a, b) = law.support();
    if law.discrete() || ((a.is_infinite() || b.is_infinite()) && law.heavy_tail()) {
        return None;
    }
    let (mean, sd) = law.middle();
    let (a, b) = (a.max(mean - 40.0 * sd), b.min(mean + 40.0 * sd));
    (a < b).then_some((a, b))
}
