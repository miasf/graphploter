//! 自分で決めた分布の乱数の、平均・確率・密度・独立。分数のままの積分（[`region`]）→ 数値の 2 重積分（[`numeric`]）の順に試し、
//! どちらもできなければ `None`（呼ぶ側が、今までの道か標本に任せる）

use super::*;

// ---------------------------------------------------------------------------
// 平均・確率
// ---------------------------------------------------------------------------

fn kind_of(node: &Expr) -> Option<(usize, u64)> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(id)) = (&args[0], &args[1]) else { return None };
    Some((*kind as usize, *id as u64))
}

/// 自分で決めた分布の乱数の入った式か
pub(in crate::views::random) fn involved(e: &Expr) -> bool {
    let mut found = false;
    walk(e, &mut |n| {
        found |= kind_of(n).is_some_and(|(k, id)| match k {
            JOINT | PICK => true,
            FROM_TABLE => matches!(table(id).as_deref(), Some(Table::Weighted(_)) | Some(Table::Density(_, Own { given: Some(_), .. }))),
            _ => false,
        });
        found
    });
    found
}

/// 式の中の乱数の節（同時密度の成分も）。ほかの形の乱数があれば `None`
fn draws(es: &[Expr]) -> Option<Vec<Expr>> {
    let mut out: Vec<Expr> = Vec::new();
    for e in es {
        let mut inside: Vec<Expr> = Vec::new();
        let plain = e.rewrite(&|n: &Expr| kind_of(n).is_some_and(|k| k.0 == JOINT).then(|| num(0.0)));
        walk(e, &mut |n| {
            let hit = kind_of(n).is_some_and(|k| k.0 == JOINT);
            if hit && !inside.contains(n) {
                inside.push(n.clone());
            }
            hit
        });
        inside.extend(nodes(&plain)?);
        for n in inside {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    Some(out)
}

/// 続いた値の節を変数にした、分数のままの場所
struct Space {
    /// 節と、替える変数
    swaps: Vec<(Expr, String)>,
    /// 積分する変数の全部（使っていない成分も）
    vars: Vec<String>,
    cells: Vec<Zone>,
}

impl Space {
    fn new(list: &[Expr], params: &Params) -> Option<Space> {
        let mut out = Space { swaps: Vec::new(), vars: Vec::new(), cells: vec![Zone { on: Vec::new(), value: Sum::number(Rat::ONE) }] };
        let mut done: Vec<Expr> = Vec::new();
        for (k, n) in list.iter().enumerate() {
            let (kind, id) = kind_of(n)?;
            if kind == JOINT {
                let Expr::Call(_, args) = n else { return None };
                let t = table(id)?;
                let Table::Joint(j) = &*t else { return None };
                let Expr::Num(i) = args[2] else { return None };
                // 同じ組の成分は、同じ変数の並びに
                let mut whole = args.clone();
                whole[2] = num(0.0);
                let whole = call(Func::RandAt, whole);
                let at = done.iter().position(|d| *d == whole);
                let g = at.unwrap_or(done.len());
                let name = |i: usize| format!("#s{g}_{i}");
                if at.is_none() {
                    done.push(whole);
                    let mut own = j.cells.clone()?;
                    for i in 0..j.names.len() {
                        own = renamed(&own, &var(i), &name(i))?;
                        out.vars.push(name(i));
                    }
                    out.cells = region::product(&out.cells, &own)?;
                }
                out.swaps.push((n.clone(), name(i as usize)));
                continue;
            }
            let v = format!("#d{k}");
            let own = if kind == FROM_TABLE {
                match &*table(id)? {
                    Table::Density(_, Own { given: Some(c), .. }) => renamed(c.as_ref()?, &var(0), &v)?,
                    _ => return None,
                }
            } else {
                named(n, &v, params)?
            };
            out.cells = region::product(&out.cells, &own)?;
            out.vars.push(v.clone());
            out.swaps.push((n.clone(), v));
        }
        Some(out)
    }

    fn put(&self, e: &Expr) -> Expr {
        e.rewrite(&|n: &Expr| self.swaps.iter().find(|s| s.0 == *n).map(|s| Expr::Var(s.1.clone())))
    }

    /// 因子を掛けた範囲
    fn with(&self, factors: &[Expr], params: &Params) -> Option<Vec<Zone>> {
        factors.iter().try_fold(self.cells.clone(), |c, f| region::product(&c, &region::cells(&self.put(f), params)?))
    }
}

/// 名前のある分布のうち、「多項式 × e の 1 次式乗」の密度
fn named(node: &Expr, v: &str, params: &Params) -> Option<Vec<Zone>> {
    let (d, _) = law_of_node(node)?;
    let x = || Expr::Var(v.into());
    let whole = |k: f64| k.fract() == 0.0 && (1.0..=12.0).contains(&k);
    let on = |margins: Vec<Expr>, body: Expr| call(Func::Piece, [vec![num(margins.len() as f64), num(0.0)], margins, vec![body, num(0.0), num(0.0), num(0.0)]].concat());
    let power = |b: Expr, k: f64| bin(BinOp::Pow, b, num(k));
    let factorial = |k: f64| (1..=k as u32).map(f64::from).product::<f64>();
    let e = match d {
        Dist::Uniform { a, b } => on(vec![sub(x(), num(a)), sub(num(b), x())], div(num(1.0), sub(num(b), num(a)))),
        Dist::Exp { rate } => on(vec![x()], mul(num(rate), call(Func::Exp, vec![mul(num(-rate), x())]))),
        Dist::Gamma { k, theta } if whole(k) => on(vec![x()], div(mul(power(x(), k - 1.0), call(Func::Exp, vec![Expr::Neg(Box::new(div(x(), num(theta))))])), mul(num(factorial(k - 1.0)), power(num(theta), k)))),
        Dist::Beta { a, b } if whole(a) && whole(b) => {
            let c = factorial(a + b - 1.0) / factorial(a - 1.0) / factorial(b - 1.0);
            on(vec![x(), sub(num(1.0), x())], mul(num(c.round()), mul(power(x(), a - 1.0), power(sub(num(1.0), x()), b - 1.0))))
        }
        _ => return None,
    };
    region::cells(&e, params)
}

/// 離散の節の値と、分数の確率
fn exact_atoms(node: &Expr) -> Option<Vec<(f64, Rat)>> {
    let (kind, id) = kind_of(node)?;
    if kind != FROM_TABLE {
        return None;
    }
    match &*table(id)? {
        Table::Weighted(w) => Some(w.at.iter().copied().zip(w.exact.clone()?).collect()),
        Table::Values(v, _) => Some(v.iter().map(|v| (*v, Rat::ONE / Rat::from(v_count(node)))).collect()),
        _ => None,
    }
}

fn v_count(node: &Expr) -> i64 {
    atoms_of(node).map_or(1, |a| a.len() as i64)
}

/// 因子の積の平均を、分数（と e の累乗）のまま。自分で決めた乱数が無いか、形が合わなければ `None`
fn exact(factors: &[Expr], params: &Params) -> Option<Result<Sum, Stop>> {
    if !factors.iter().any(involved) || factors.iter().any(|f| !free_vars(f, params).is_empty()) {
        return None;
    }
    let all = draws(factors)?;
    let (jumps, smooth): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some());
    let lists = jumps.iter().map(exact_atoms).collect::<Option<Vec<_>>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if size > if smooth.is_empty() { WORLDS } else { 200 } {
        return None;
    }
    let space = Space::new(&smooth, params)?;
    let mut out = Sum::default();
    for k in 0..size {
        let (mut rest, mut chance) = (k, Rat::ONE);
        let at: Vec<f64> = lists.iter().map(|l| {
            let (v, p) = &l[rest % l.len()];
            rest /= l.len();
            chance = &chance * p;
            *v
        }).collect();
        let put = |e: &Expr| {
            let e = e.rewrite(&|n: &Expr| jumps.iter().position(|j| j == n).map(|j| num(at[j])));
            e.rewrite(&|n: &Expr| match n {
                Expr::Call(Func::RandAt, a) if kind_of(n).is_some_and(|k| k.0 == PICK) && matches!(a[2], Expr::Num(_)) => constant(n, params).map(num),
                _ => None,
            })
        };
        let now: Vec<Expr> = factors.iter().map(put).collect();
        let (fixed, moving): (Vec<Expr>, Vec<Expr>) = now.into_iter().partition(|f| !random(f));
        // 条件（後ろの因子）が外れれば、値の無い量も見ない
        let mut value = Sum::number(chance);
        for f in fixed.iter().rev() {
            if value.is_zero() {
                break;
            }
            value = value.times(&settled(f, params)?)?;
        }
        if value.is_zero() {
            continue;
        }
        if !moving.is_empty() {
            match region::total(&space.with(&moving, params)?, &space.vars) {
                Ok(t) => value = value.times(&t)?,
                Err(e) => return Some(Err(e)),
            }
        }
        out = out.plus(&value, &Rat::ONE);
    }
    Some(Ok(out))
}

/// $e^t$。t が大きすぎる所（そこの密度は $e^{-700}$ より小さい）は、あふれないように止める
fn grown(t: Expr) -> Expr {
    call(Func::Exp, vec![call(Func::Min, vec![t, num(700.0)])])
}

/// 同時密度 1 つ（名前 2 つ）の因子の積の平均を、数値の 2 重積分で。同じ点の取り方で全体の積分が 1 にならなければ、答えない
fn numeric(factors: &[Expr], params: &Params) -> Option<f64> {
    let node = draws(factors)?.into_iter().next()?;
    let t = table(kind_of(&node).filter(|k| k.0 == JOINT)?.1)?;
    let Table::Joint(j) = &*t else { return None };
    let fine = *j.fine.get_or_init(|| integrated(&[add(num(1.0), mul(num(0.0), node.clone()))], params).is_some_and(|v| (v - 1.0).abs() <= 1e-7));
    if fine { integrated(factors, params) } else { None }
}

fn integrated(factors: &[Expr], params: &Params) -> Option<f64> {
    let all = draws(factors)?;
    let mut joint: Option<(u64, Vec<Expr>)> = None;
    for n in &all {
        let (kind, id) = kind_of(n)?;
        if kind != JOINT {
            return None;
        }
        let Expr::Call(_, args) = n else { return None };
        joint = Some((id, args.clone())).filter(|_| joint.as_ref().is_none_or(|j| j.0 == id && j.1[3..] == args[3..]));
        joint.as_ref()?;
    }
    let (id, args) = joint?;
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    if j.sides.len() != 2 {
        return None;
    }
    // 成分ごとの、一様な乱数 u からの置き換えと、その傾き
    let maps: Vec<Vec<(Expr, Expr)>> = (0..2).map(|i| {
        let d = &j.sides[i].0;
        let [lo, a, m, b, hi] = [0.0, 0.25, 0.5, 0.75, 1.0].map(|u| d.quantile(u));
        // これより近い端は、値の範囲の本当の端（正規分布の 38σ のような、値が 0 に丸まる所でない）
        let wide = 8.0 * (b - a).max(1e-300);
        let unit = |from: f64, to: f64| {
            let id = fieldnum::rng::name_id(&format!("#unit{i}")) as f64;
            rand_node(vec![num(laws::find("U").map_or(1.0, |k| k.0 as f64)), num(from), num(to), num(0.0), num(id), num(0.0), Expr::Var(SAMPLE.into())])
        };
        // 端から遠くへ: x = 端 ± s·u/(1 − u)
        let far = |from: f64, way: f64| {
            let u = unit(0.0, 1.0);
            let rest = sub(num(1.0), u.clone());
            (add(num(from), div(mul(num(way), u), rest.clone())), div(num(way.abs()), bin(BinOp::Pow, rest, num(2.0))))
        };
        // 裾の軽い分布は、似た形の分布で引く（重さ = 密度 ÷ その分布の密度）
        let light = |end: f64| (end - m).abs() < 12.0 * (b - a);
        let drawn = |name: &str, p: f64, q: f64| {
            let id = fieldnum::rng::name_id(&format!("#like{i}")) as f64;
            rand_node(vec![num(laws::find(name).map_or(0.0, |k| k.0 as f64)), num(p), num(q), num(0.0), num(id), num(0.0), Expr::Var(SAMPLE.into())])
        };
        let ends = [m - lo < wide, hi - m < wide];
        if ends == [false, false] && d.var > 0.0 && light(d.quantile(1e-9)) && light(d.quantile(1.0 - 1e-9)) {
            let n = drawn("N", d.mean, d.var);
            let off = bin(BinOp::Pow, sub(n.clone(), num(d.mean)), num(2.0));
            return vec![(n, mul(num((std::f64::consts::TAU * d.var).sqrt()), grown(div(off, num(2.0 * d.var)))))];
        }
        if ends == [true, false] && d.mean > lo && d.var.is_finite() && (d.quantile(1.0 - 1e-9) - m) < 60.0 * (b - a) {
            let rate = 1.0 / (d.mean - lo);
            let n = drawn("Exp", rate, 0.0);
            let at = if lo == 0.0 { n.clone() } else { add(num(lo), n.clone()) };
            return vec![(at, div(grown(mul(num(rate), n)), num(rate)))];
        }
        match (m - lo < wide, hi - m < wide) {
            (true, true) => vec![(unit(lo, hi), num(hi - lo))],
            (true, false) => vec![far(lo, b - a)],
            (false, true) => vec![far(hi, a - b)],
            _ => vec![far(m, b - a), far(m, a - b)],
        }
    }).collect();
    let mut total = 0.0;
    for p in &maps[0] {
        for q in &maps[1] {
            let place = [&p.0, &q.0];
            let body = apart(&j.body.substitute(&|v| (0..2).find(|i| var(*i) == v).map(|i| place[i].clone())));
            let own = factors.iter().map(|f| {
                f.rewrite(&|n: &Expr| match (kind_of(n), n) {
                    (Some((JOINT, _)), Expr::Call(_, a)) if a[3..] == args[3..] => (0..2).find(|i| a[2] == num(*i as f64)).map(|i| place[i].clone()),
                    _ => None,
                })
            });
            let whole = own.chain([body, p.1.clone(), q.1.clone()]).reduce(mul)?;
            total += Terms::new(None, params).total(&whole).ok()?;
        }
    }
    Some(total)
}

/// 場合が 1 つの密度を、条件（1 か 0）× 値に
fn apart(e: &Expr) -> Expr {
    let Expr::Call(Func::Piece, args) = e else { return e.clone() };
    let Expr::Num(k) = args[0] else { return e.clone() };
    let k = k as usize;
    let end = args.len();
    let rest = &args[3 + k..];
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0 || v.is_nan());
    if end > 3 + k && !(rest.len() == 3 && rest.iter().all(zero)) {
        return e.clone();
    }
    let on = call(Func::Piece, [&args[..2 + k], &[num(1.0), num(0.0), num(0.0), num(0.0)]].concat());
    mul(args[2 + k].clone(), on)
}

type Found = Result<(f64, How), Failure>;

/// 別々の行で分布を決めた乱数を一緒に使うときの注
fn apart_note(factors: &[Expr]) {
    let mut laws: Vec<String> = Vec::new();
    for f in factors {
        walk(f, &mut |n| {
            if let (true, Expr::Call(_, a)) = (kind_of(n).is_some_and(|k| k.0 != PICK) && involved(n), n) {
                let key = format!("{:?}", &a[3..6]);
                if !laws.contains(&key) {
                    laws.push(key);
                }
                return true;
            }
            false
        });
    }
    if laws.len() > 1 {
        crate::expand::add_note("別々の行で分布を決めた乱数は、互いに独立とみています（独立でなければ、同時密度の行を書いてください）");
    }
}

/// 因子の積の平均。求められなければ [`Failure::Unknown`]
fn average(factors: &[Expr], params: &Params) -> Found {
    apart_note(factors);
    match exact(factors, params) {
        Some(Ok(s)) => return s.value().filter(|v| v.is_finite()).map(|v| (v, How::Sum)).ok_or(Failure::Unknown),
        // 発散する項が 1 つでもあれば、量の全部は無限大か決まらない（0 以上の因子だけなら無限大）
        Some(Err(Stop::Endless)) => return Err(Failure::Endless),
        _ => {}
    }
    numeric(factors, params).map(|v| (v, How::Integral)).ok_or(Failure::Unknown)
}

/// 平均（`square` なら分散）を、条件つきでも。自分で決めた乱数が無いか、求められなければ `None`
pub(in crate::views::random) fn moment(e: &Expr, cond: Option<&Expr>, square: bool, params: &Params) -> Option<Result<Found, String>> {
    if !involved(e) && !cond.is_some_and(involved) {
        return None;
    }
    let with = |g: Vec<Expr>| -> Vec<Expr> { g.into_iter().chain(cond.cloned()).collect() };
    let run = || -> Found {
        let (p, mut how) = match cond {
            Some(c) => average(std::slice::from_ref(c), params)?,
            None => (1.0, How::Sum),
        };
        if p <= 0.0 {
            return Ok((f64::NAN, how));
        }
        let mut mean = |g: Vec<Expr>| -> Result<f64, Failure> {
            let (v, h) = average(&with(g), params)?;
            how = if h > how { h } else { how };
            Ok(v / p)
        };
        let m = mean(vec![e.clone()]);
        if !square {
            return m.map(|m| (m, how));
        }
        let m = m?;
        let off = sub(e.clone(), num(m));
        let v = match exact(&with(vec![e.clone(), e.clone()]), params) {
            // 分数のままなら、2 乗の平均 − 平均の 2 乗で桁が落ちない
            Some(Ok(_)) => return closed(Statistic::Var, &with(vec![e.clone()]), params).and_then(|s| Some((s.0.value()?, How::Sum))).ok_or(Failure::Unknown),
            _ => mean(vec![off.clone(), off])?,
        };
        Ok((v.max(0.0), how))
    };
    match run() {
        Err(Failure::Unknown) => None,
        Ok((v, _)) if v.is_nan() => Some(Err(moments::NEVER.into())),
        r => Some(Ok(r)),
    }
}

/// 2 つの量の共分散
pub(in crate::views::random) fn shared(a: &Expr, b: &Expr, params: &Params) -> Option<(f64, How)> {
    if !involved(a) && !involved(b) {
        return None;
    }
    let both = [a.clone(), b.clone()];
    if let Some((s, None)) = closed(Statistic::Cov, &both, params) {
        return s.value().map(|v| (v, How::Sum));
    }
    let ((p, _), (q, _)) = (average(&both[..1], params).ok()?, average(&both[1..], params).ok()?);
    average(&[sub(a.clone(), num(p)), sub(b.clone(), num(q))], params).ok()
}

/// 平均・分散・共分散・条件つきの確率の、分数のままの値（分子と、あれば分母）
fn closed(what: Statistic, parts: &[Expr], params: &Params) -> Option<(Sum, Option<Sum>)> {
    let mean = |f: &[Expr]| exact(f, params).and_then(Result::ok).or_else(|| f.iter().all(|e| !random(e)).then(|| f.iter().try_fold(Sum::number(Rat::ONE), |s, e| s.times(&settled(e, params)?))).flatten());
    // 数で割れるなら割る（e の累乗の入った分母は、分数の式のまま）
    let over = |a: Sum, b: Sum| -> Option<(Sum, Option<Sum>)> {
        match b.rational() {
            Some(r) if r.is_zero() => None,
            Some(r) => Some((Sum::default().plus(&a, &(Rat::ONE / r)), None)),
            None => Some((a, Some(b))),
        }
    };
    let minus = |a: Sum, b: Sum| a.plus(&b, &Rat::from(-1));
    match (what, parts) {
        (Statistic::Mean | Statistic::Ratio, [g]) => Some((mean(&[g.clone()])?, None)),
        (Statistic::Mean | Statistic::Ratio | Statistic::Given, [g, c]) => over(mean(&[g.clone(), c.clone()])?, mean(&[c.clone()])?),
        (Statistic::Var, [g]) => {
            let m = mean(&[g.clone()])?;
            Some((minus(mean(&[g.clone(), g.clone()])?, m.times(&m)?), None))
        }
        (Statistic::Var | Statistic::GivenVar, [g, c]) => {
            // (E[g²1]·p − E[g1]²)/p²
            let (s, m, p) = (mean(&[g.clone(), g.clone(), c.clone()])?, mean(&[g.clone(), c.clone()])?, mean(&[c.clone()])?);
            over(minus(s.times(&p)?, m.times(&m)?), p.times(&p)?)
        }
        (Statistic::Cov, [a, b]) => Some((minus(mean(&[a.clone(), b.clone()])?, mean(&[a.clone()])?.times(&mean(&[b.clone()])?)?), None)),
        _ => None,
    }
}

/// 厳密値の道に渡す式（自分で決めた乱数が無ければ外の `None`）
pub(in crate::views::random) fn form(what: Statistic, parts: &[Expr], params: &Params) -> Option<Option<Expr>> {
    if !parts.iter().any(involved) {
        return None;
    }
    let write = |(a, b): (Sum, Option<Sum>)| Some(match b {
        Some(b) => div(a.expr()?, b.expr()?),
        None => a.expr()?,
    });
    Some(match (what, parts) {
        (Statistic::Corr, [a, b]) => (|| {
            let one = |w: Statistic, p: &[Expr]| closed(w, p, params).and_then(write);
            let (p, q) = (one(Statistic::Var, std::slice::from_ref(a))?, one(Statistic::Var, std::slice::from_ref(b))?);
            if constant(&p, params)? <= 0.0 || constant(&q, params)? <= 0.0 {
                return None;
            }
            Some(div(one(Statistic::Cov, parts)?, call(Func::Sqrt, vec![mul(p, q)])))
        })(),
        _ => closed(what, parts, params).and_then(write),
    })
}

/// 条件の確率 $P(A)$・$P(A\mid B)$（`parts` は $\mathbf 1_{A\cap B}$ と $\mathbf 1_B$）。文字が残っていれば、その式
pub(in crate::views::random) fn chance(parts: &[Expr], params: &Params) -> Option<Result<(Expr, How), String>> {
    if !parts.iter().any(involved) {
        return None;
    }
    if parts.iter().any(|p| !free_vars(p, params).is_empty()) {
        // 続いた値だけなら、残った文字の式
        let list = draws(parts)?;
        if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
            return mixture(parts, params).map(Ok);
        }
        let space = Space::new(&list, params)?;
        let whole = |p: &Expr| space.vars.iter().try_fold(space.with(std::slice::from_ref(p), params)?, |c, v| region::over(&c, v).ok());
        let top = whole(&parts[0])?;
        let Some(b) = parts.get(1) else {
            tell(&top, &crate::expand::pretty_name);
            return Some(Ok((region::expr(&top)?, How::Sum)));
        };
        return Some(Ok((div(region::expr(&top)?, region::expr(&whole(b)?)?), How::Sum)));
    }
    let (whole, how) = match parts.get(1) {
        Some(b) => average(std::slice::from_ref(b), params).ok()?,
        None => (1.0, How::Sum),
    };
    if whole <= 0.0 {
        return Some(Err(moments::NEVER.into()));
    }
    let (v, h) = average(&parts[..1], params).ok()?;
    Some(Ok((num((v / whole).clamp(0.0, 1.0)), if h > how { h } else { how })))
}

/// 値が有限個の乱数だけの、文字の残った量の平均: 値ごとの和 $\sum_kp_k\,g(v_k)$（母関数 $E[s^X]$）
fn mixture(parts: &[Expr], params: &Params) -> Option<(Expr, How)> {
    const MOST: usize = 200;
    let names = draws(parts)?;
    let lists: Vec<Vec<(f64, Expr)>> = names.iter().map(|n| match exact_atoms(n) {
        Some(l) => l.iter().map(|(v, p)| Some((*v, region::fraction(p)?))).collect::<Option<_>>(),
        None => atoms_of(n).map(|l| l.into_iter().map(|(v, p)| (v, num(p))).collect()),
    }).collect::<Option<_>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if names.is_empty() || size > MOST {
        return None;
    }
    let mut sums: Vec<Option<Expr>> = vec![None; parts.len()];
    for k in 0..size {
        let mut rest = k;
        let mut chance: Option<Expr> = None;
        let at: Vec<f64> = lists.iter().map(|l| {
            let (v, p) = &l[rest % l.len()];
            rest /= l.len();
            chance = Some(chance.take().map_or(p.clone(), |c| mul(c, p.clone())));
            *v
        }).collect();
        for (s, p) in sums.iter_mut().zip(parts) {
            let g = p.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|j| num(at[j])));
            // 組の番号から引いた成分は、数にする
            let g = g.rewrite(&|n: &Expr| kind_of(n).filter(|k| k.0 == PICK).and_then(|_| constant(n, params)).map(num));
            let t = mul(chance.clone()?, crate::diff::exactly(|| g.clone()));
            *s = Some(s.take().map_or(t.clone(), |o| add(o, t)));
        }
    }
    let mut sums = sums.into_iter().flatten();
    let first = sums.next()?;
    Some((sums.next().map_or(first.clone(), |b| div(first, b)), How::Sum))
}

/// 文字の残った量の平均（$E[s^X]$・$E[e^{tX}]$）
pub(in crate::views::random) fn lettered(x: &mut Expander, e: &Expr, cond: Option<&Expr>, spread: bool) -> Option<(Expr, How)> {
    if let Some(c) = cond.filter(|c| !spread && !free_vars(c, x.params).is_empty()) {
        // 値を文字で書いた条件 E[Y ∣ X=x] は、条件つきの密度の平均
        let Expr::Call(Func::Piece, args) = c else { return None };
        let (Expr::Num(1.0), Some(Expr::Neg(a))) = (&args[0], args.get(2)) else { return None };
        let Expr::Call(Func::Abs, d) = &**a else { return None };
        if involved(c) || involved(e) {
            return given_value(e, &d[..1], &[num(0.0)], x.params);
        }
        // 宣言した乱数なら、E[Y ∣ X] の式の X に値を入れる
        let l = linear(&d[0], x.params, &is_draw)?;
        let q = l.terms.iter().map(|(n, k)| if *k == 1.0 { n.clone() } else { mul(num(*k), n.clone()) }).reduce(add)?;
        let at = Expr::Neg(Box::new(l.rest));
        let (f, how) = moments::formula(e, &[q], x.params)?;
        return Some((f.substitute(&|v| (v == moments::given_var_name(0)).then(|| at.clone())), how));
    }
    if spread || cond.is_some() || !random(e) {
        return None;
    }
    let list = draws(std::slice::from_ref(e))?;
    if list.iter().all(|n| kind_of(n).is_some_and(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        // 名前のある分布で値が限りなくあるものは、並べた所までの和になるので使わない
        let ends = list.iter().all(|n| law_of_node(n).is_none_or(|(d, _)| d.whole_range().0.is_finite() && d.whole_range().1.is_finite()));
        return ends.then(|| mixture(std::slice::from_ref(e), x.params)).flatten();
    }
    if !involved(e) {
        return None;
    }
    // 多項式なら、分数のまま
    if let Some(space) = Space::new(&list, x.params) {
        let done = space.with(std::slice::from_ref(e), x.params).and_then(|c| space.vars.iter().try_fold(c, |c, v| region::over(&c, v).ok()));
        if let Some(c) = done {
            tell(&c, &crate::expand::pretty_name);
            return Some((region::expr(&c)?, How::Sum));
        }
    }
    // 1 つだけなら、密度を掛けた積分の式
    let [node] = list.as_slice() else { return None };
    let (node, e) = match kind_of(node)? {
        (JOINT, _) => {
            let own = alone(x, node)?;
            (own.clone(), e.rewrite(&|n: &Expr| (n == node).then(|| own.clone())))
        }
        _ => (node.clone(), e.clone()),
    };
    let t = table(kind_of(&node)?.1)?;
    let Table::Density(_, own) = &*t else { return None };
    const INNER: &str = "#inner";
    let on = e.rewrite(&|n: &Expr| (*n == node).then(|| Expr::Var(INNER.into())));
    let body = own.body.substitute(&|v| (v == SAMPLE).then(|| Expr::Var(INNER.into())));
    let whole = match apart(&body) {
        // 条件の中へ量を入れて、端を根から決める
        Expr::Bin(BinOp::Mul, value, gate) if matches!(*gate, Expr::Call(Func::Piece, _)) => {
            let Expr::Call(f, mut args) = *gate else { return None };
            let k = args.len() - 4;
            args[k] = mul(on, *value);
            call(f, args)
        }
        _ => mul(on, body),
    };
    across(x, &whole, INNER).map(|e| (e, How::Integral))
}

// ---------------------------------------------------------------------------
// 密度
// ---------------------------------------------------------------------------

/// 残った文字の式を、行の注にするために覚える（量だけの行 $f_X(x)$・$y=F_X(x)$ のとき）
fn tell(cells: &[Zone], name: &dyn Fn(&str) -> String) {
    if rows::telling() {
        rows::told(text(cells, name));
    }
}

/// 範囲ごとの値の文 `x + 1/2（0 ≤ x ≤ 1）、ほかは 0`（長すぎれば `None`）
fn text(cells: &[Zone], name: &dyn Fn(&str) -> String) -> Option<String> {
    let mut names: Vec<&String> = cells.iter().flat_map(|c| c.on.iter().flat_map(|l| l.at.keys())).collect();
    names.sort();
    names.dedup();
    let number = |r: &Rat| Sum::number(r.clone()).text(name);
    let parts: Vec<String> = match names.as_slice() {
        [] => cells.iter().map(|c| c.value.text(name)).collect(),
        [v] => region::intervals(cells, v)?.iter().map(|(a, b, s)| {
            let v = name(v);
            let on = match (a, b) {
                (Some(a), Some(b)) => format!("（{} ≤ {v} ≤ {}）", number(a), number(b)),
                (Some(a), None) => format!("（{v} ≥ {}）", number(a)),
                (None, Some(b)) => format!("（{v} ≤ {}）", number(b)),
                _ => String::new(),
            };
            format!("{}{on}", s.text(name))
        }).collect(),
        _ => match cells {
            [c] => vec![format!("{}（{}）", c.value.text(name), within(&c.on, name))],
            _ => return None,
        },
    };
    let whole = parts.join("、");
    let ranged = !names.is_empty();
    // スライダーの値で長さが変わっても、注の数は変えない
    let long = whole.chars().count() > 160;
    (!parts.is_empty()).then(|| if long { "長くなるので、書きません".into() } else if ranged { format!("{whole}。ほかの所は 0") } else { whole })
}

/// 範囲の文 `0 ≤ x ≤ 1, y ≥ 0, y − x ≥ 0`
fn within(on: &[Line], name: &dyn Fn(&str) -> String) -> String {
    let number = |r: &Rat| Sum::number(r.clone()).text(name);
    let mut ends: Vec<(String, Option<Rat>, Option<Rat>)> = Vec::new();
    let mut rest = Vec::new();
    for l in on {
        let (Some((v, a)), 1) = (l.at.iter().next(), l.at.len()) else {
            rest.push(format!("{} ≥ 0", region::line_text(l, name)));
            continue;
        };
        let at = -l.c.clone() / a;
        let k = ends.iter().position(|e| e.0 == *v).unwrap_or_else(|| {
            ends.push((v.clone(), None, None));
            ends.len() - 1
        });
        if *a > Rat::ZERO { ends[k].1 = Some(at) } else { ends[k].2 = Some(at) }
    }
    let side = |(v, a, b): &(String, Option<Rat>, Option<Rat>)| match (a, b) {
        (Some(a), Some(b)) => format!("{} ≤ {} ≤ {}", number(a), name(v), number(b)),
        (Some(a), None) => format!("{} ≥ {}", name(v), number(a)),
        (_, Some(b)) => format!("{} ≤ {}", name(v), number(b)),
        _ => name(v),
    };
    ends.iter().map(side).chain(rest).collect::<Vec<_>>().join(", ")
}

/// 条件つきの密度 $f_{Q\mid C}$（`qs` の初めの `k` 個が量、残りが条件）
pub(in crate::views::random) fn conditional(x: &mut Expander, qs: &[Expr], vs: &[Expr], k: usize) -> Option<Result<Expr, String>> {
    if !qs.iter().any(involved) || draws(qs)?.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    let one = num(1.0);
    let ((a, top), (b, below)) = match (slice(x, &one, qs, vs)?, slice(x, &one, &qs[k..], &vs[k..])?) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Some(Err(e)),
    };
    if constant(&b, x.params) == Some(0.0) {
        return Some(Err("条件の値のところの密度が 0 なので、条件つきの密度は決まりません".into()));
    }
    let letters: Option<Vec<String>> = vs.iter().map(|v| if let Expr::Var(n) = v { Some(crate::expand::pretty_name(n)) } else { None }).collect();
    if let (true, Some([t]), Some([u]), Some(l)) = (rows::telling(), top.as_deref(), below.as_deref(), letters) {
        // 分母の文字は、条件の量だけの番号
        let name = |from: usize| {
            let l = l.clone();
            move |v: &str| v.strip_prefix("#v").and_then(|j| l.get(from + j.parse::<usize>().ok()?).cloned()).unwrap_or_else(|| crate::expand::pretty_name(v))
        };
        let wrap = |t: String| if t.contains(' ') { format!("({t})") } else { t };
        let shown = format!("{}/{}（{}）", wrap(t.value.text(&name(0))), wrap(u.value.text(&name(k))), within(&t.on, &name(0)));
        rows::told(Some(if shown.chars().count() > 160 { "長くなるので、書きません".into() } else { shown }));
    }
    Some(Ok(div(a, b)))
}

/// 組の成分の節 1 つの、それだけの分布の節
fn alone(x: &mut Expander, node: &Expr) -> Option<Expr> {
    let (JOINT, id) = kind_of(node)? else { return None };
    let Expr::Call(_, args) = node else { return None };
    let Expr::Num(i) = args[2] else { return None };
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    let (n, i) = (j.names.len(), i as usize);
    let cells = match &j.cells {
        Some(c) => {
            let mut now = c.clone();
            for k in (0..n).filter(|k| *k != i) {
                now = region::over(&now, &var(k)).ok()?;
            }
            Some(renamed(&now, &var(i), &var(0))?)
        }
        None => None,
    };
    let e = match &cells {
        Some(c) => region::expr(c)?,
        None => crate::expand::isolated(|| side(x, &j.body, &None, n, i))?.substitute(&|v| (v == var(i)).then(|| Expr::Var(var(0)))),
    };
    let id = single(&e, cells, x.params).ok()?.id?;
    let mut args = args.clone();
    (args[0], args[1], args[2], args[4]) = (num(FROM_TABLE as f64), num(id as f64), num(0.0), num(fieldnum::rng::name_id(&format!("#alone{id}/{i}")) as f64));
    Some(call(Func::RandAt, args))
}

/// 量 `qs` が値 `vs` になる所の $\int w\,f$（`weight` を掛けた、残りの成分の積分）。分数のままなら範囲も返す
fn slice(x: &mut Expander, weight: &Expr, qs: &[Expr], vs: &[Expr]) -> Option<Result<(Expr, Option<Vec<Zone>>), String>> {
    let params = x.params;
    let list = draws(&[qs, std::slice::from_ref(weight)].concat())?;
    let out = |k: usize| format!("#v{k}");
    let back = |e: Expr| e.substitute(&|v| (0..vs.len()).find(|k| out(*k) == v).map(|k| vs[k].clone()));
    // 1 次式を値について解く: 変数と、替える 1 次式。傾きの積も
    let solve = |own: &[Expr]| -> Option<Result<(Vec<(String, Line)>, Rat), String>> {
        let mut lines: Vec<Line> = own.iter().map(|q| region::line(q, params)).collect::<Option<_>>()?;
        let (mut found, mut size): (Vec<(String, Line)>, Rat) = (Vec::new(), Rat::ONE);
        for k in 0..lines.len() {
            let l = lines[k].clone();
            let Some((v, a)) = l.at.iter().find(|t| t.0.starts_with("#s") || t.0.starts_with("#d")) else {
                return Some(Err(if own.len() == 1 { "この量は 1 つの決まった値なので、密度がありません" } else { "この組の値は、いつも 1 本の直線（か平面）の上にあるので、密度がありません" }.into()));
            };
            // v = (値 − 残り)/a
            let to = l.solved(v, &Line::var(&out(k)));
            size = size * a;
            for o in lines.iter_mut().skip(k + 1) {
                *o = o.put(v, &to);
            }
            for f in found.iter_mut() {
                f.1 = f.1.put(v, &to);
            }
            found.push((v.clone(), to));
        }
        Some(Ok((found, size)))
    };
    if let Some(space) = Space::new(&list, params) {
        let own: Vec<Expr> = qs.iter().map(|q| space.put(q)).collect();
        if let Some(found) = solve(&own) {
            let (found, size) = match found {
                Ok(f) => f,
                Err(e) => return Some(Err(e)),
            };
            let run = || -> Option<Vec<Zone>> {
                let mut cells = space.with(std::slice::from_ref(weight), params)?;
                for (v, to) in &found {
                    cells = region::put(&cells, v, to)?;
                }
                for v in space.vars.iter().filter(|v| !found.iter().any(|f| f.0 == **v)) {
                    cells = region::over(&cells, v).ok()?;
                }
                let shrink = Sum::number(Rat::ONE / region::size(&size));
                region::product(&cells, &[Zone { on: Vec::new(), value: shrink }])
            };
            if let Some(cells) = run() {
                return Some(Ok((back(region::expr(&cells)?), Some(cells))));
            }
        }
    }
    // 名前 2 つの同時密度 1 つ: 残りの成分の数値の積分
    let (_, id) = kind_of(list.first()?).filter(|k| k.0 == JOINT)?;
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    let Expr::Call(_, first) = &list[0] else { return None };
    if j.names.len() != 2 {
        return None;
    }
    let name = |i: usize| format!("#s0_{i}");
    let mut fine = true;
    let put = |e: &Expr| e.rewrite(&|n: &Expr| match (kind_of(n), n) {
        (Some((JOINT, k)), Expr::Call(_, a)) if k == id && a[3..] == first[3..] => (0..2).find(|i| a[2] == num(*i as f64)).map(|i| Expr::Var(name(i))),
        _ => None,
    });
    let own: Vec<Expr> = qs.iter().map(put).collect();
    let (found, size) = match solve(&own)? {
        Ok(f) => f,
        Err(e) => return Some(Err(e)),
    };
    let body = j.body.substitute(&|v| (0..2).find(|i| var(*i) == v).map(|i| Expr::Var(name(i))));
    let w = put(weight);
    fine &= !random(&w) && own.iter().all(|q| !random(q));
    if !fine {
        return None;
    }
    // 条件の中に重さを入れる（端を根から決めるため）
    let whole = if w == num(1.0) { body } else {
        match apart(&body) {
            Expr::Bin(BinOp::Mul, value, gate) if matches!(*gate, Expr::Call(Func::Piece, _)) => {
                let Expr::Call(f, mut args) = *gate else { return None };
                let k = args.len() - 4;
                args[k] = mul(w, *value);
                call(f, args)
            }
            _ => mul(w, body),
        }
    };
    let whole = found.iter().try_fold(whole, |e, (v, to)| {
        let to = to.expr()?;
        Some(e.substitute(&|n| (n == v).then(|| to.clone())))
    })?;
    let rest: Vec<String> = (0..2).map(name).filter(|v| !found.iter().any(|f| f.0 == *v)).collect();
    let e = match rest.as_slice() {
        [] => whole,
        [t] => across(x, &whole, t)?,
        _ => return None,
    };
    let size = region::float(&region::size(&size));
    Some(Ok((back(if size == 1.0 { e } else { div(e, num(size)) }), None)))
}

/// 量の組の密度の式。自分で決めた続いた値の乱数が無ければ `None`（とびとびの値は、今までの道）
pub(in crate::views::random) fn density(x: &mut Expander, qs: &[Expr], vs: &[Expr]) -> Option<Result<Expr, String>> {
    if !qs.iter().any(involved) {
        return None;
    }
    let list = draws(qs)?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    if let Some(r) = slice(x, &num(1.0), qs, vs) {
        return Some(r.map(|(e, cells)| {
            // 値の所がただの文字なら、式を注に
            let letters: Option<Vec<String>> = vs.iter().map(|v| if let Expr::Var(n) = v { Some(crate::expand::pretty_name(n)) } else { None }).collect();
            if let (Some(c), Some(l)) = (cells, letters) {
                tell(&c, &|v| v.strip_prefix("#v").and_then(|k| l.get(k.parse::<usize>().ok()?).cloned()).unwrap_or_else(|| crate::expand::pretty_name(v)));
            }
            e
        }));
    }
    // 1 つの乱数の累乗 Xⁿ は、分数のままの式になることがある
    if let ([q], [v]) = (qs, vs) {
        if let Some(c) = raised(q, &crate::expand::pretty_name(if let Expr::Var(n) = v { n } else { "" }), x.params) {
            if let Some(e) = region::expr(&c) {
                return Some(Ok(e.substitute(&|n| (n == "#v0").then(|| v.clone()))));
            }
        }
    }
    // 成分 1 つの曲がった式 X²・ln X は、その成分だけの分布から
    let joint: Vec<Expr> = list.iter().filter(|n| kind_of(n).is_some_and(|k| k.0 == JOINT)).cloned().collect();
    let ([q], [n]) = (qs, joint.as_slice()) else { return (!joint.is_empty()).then(|| Err(super::density::UNKNOWN.into())) };
    let own = alone(x, n)?;
    let q = q.rewrite(&|m: &Expr| (m == n).then(|| own.clone()));
    Some(super::density::joint(x, &[q], vs))
}

/// $X^n$（n は 2 以上の整数）の密度 $\sum f(\pm v^{1/n})\frac{v^{1/n-1}}n$ が、$v$ の多項式になるなら、その範囲（変数は `#v0`）
fn raised(q: &Expr, shown: &str, params: &Params) -> Option<Vec<Zone>> {
    let Expr::Bin(BinOp::Pow, node, k) = q else { return None };
    let n = constant(k, params).filter(|k| k.fract() == 0.0 && (2.0..=12.0).contains(k))? as u32;
    let list = draws(std::slice::from_ref(node))?;
    if list != [(**node).clone()] {
        return None;
    }
    let space = Space::new(&list, params)?;
    let own = &space.swaps[0].1;
    let mut cells = space.cells.clone();
    for v in space.vars.iter().filter(|v| *v != own) {
        cells = region::over(&cells, v).ok()?;
    }
    let mut out = Vec::new();
    for (a, b, s) in region::intervals(&cells, own)? {
        out.extend(region::powered(&s, own, (a.as_ref(), b.as_ref()), n, "#v0")?);
    }
    tell(&out, &|_| shown.to_string());
    Some(out)
}

/// $E[g\mid Y=v]$ の式（`vs` は、条件の量の値の式）
pub(in crate::views::random) fn given_value(g: &Expr, ys: &[Expr], vs: &[Expr], params: &Params) -> Option<(Expr, How)> {
    if !involved(g) && !ys.iter().any(involved) {
        return None;
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, params);
    let list = draws(&[ys, std::slice::from_ref(g)].concat())?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    let (a, p) = slice(&mut x, g, ys, vs)?.ok()?;
    let (b, _) = slice(&mut x, &num(1.0), ys, vs)?.ok()?;
    Some((div(a, b), if p.is_some() { How::Sum } else { How::Integral }))
}

/// 式が、変数 1 つずつの式の積（範囲の条件も 1 つずつ）か
fn separate(e: &Expr) -> bool {
    let alone = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().filter(|v| v.starts_with("#g")).count() <= 1
    };
    /// 和が、変数 1 つずつの項の和か（数を掛ける・数で割るのは、項ごとに）
    fn sum(e: &Expr, alone: &dyn Fn(&Expr) -> bool) -> bool {
        let fixed = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            !v.iter().any(|v| v.starts_with("#g"))
        };
        alone(e) || match e {
            Expr::Neg(a) => sum(a, alone),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => sum(a, alone) && sum(b, alone),
            Expr::Bin(BinOp::Mul, a, b) => fixed(a) && sum(b, alone) || fixed(b) && sum(a, alone),
            Expr::Bin(BinOp::Div, a, b) => fixed(b) && sum(a, alone),
            _ => false,
        }
    }
    fn product(e: &Expr, alone: &dyn Fn(&Expr) -> bool) -> bool {
        alone(e) || match e {
            Expr::Neg(a) => product(a, alone),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => product(a, alone) && product(b, alone),
            Expr::Call(Func::Exp, a) => sum(&a[0], alone),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) => sum(k, alone),
            // 場合が 1 つで、条件が 1 つずつの変数だけ
            Expr::Call(Func::Piece, args) => {
                let Expr::Num(k) = args[0] else { return false };
                let k = k as usize;
                args.len() == k + 6 && args[2..2 + k].iter().all(alone) && product(&args[2 + k], alone) && args[k + 5] == num(0.0)
            }
            _ => false,
        }
    }
    product(e, &alone)
}

/// 分数のままにできない同時密度（名前 2 つ）で、別々の密度の積と違う点があれば、独立でない
fn uneven(list: &[Expr]) -> Option<(bool, String)> {
    let [a, b] = list else { return None };
    let (Expr::Call(_, p), Expr::Call(_, q)) = (a, b) else { return None };
    let t = table(kind_of(a)?.1)?;
    let Table::Joint(j) = &*t else { return None };
    if p[1] != q[1] || p[3..] != q[3..] || j.sides.len() != 2 {
        return None;
    }
    if separate(&j.body) {
        return Some((true, "同時密度が、X だけの式と Y だけの式の積で、範囲も別々に決まります".replace('X', &j.names[0]).replace('Y', &j.names[1])));
    }
    (0..60).find_map(|k| {
        let u = [0.754_877_67, 0.569_840_29].map(|r| ((f64::from(k) + 0.5) * r).fract());
        let (at, v) = j.at(&u);
        ((v - 1.0).abs() > 1e-4).then(|| (false, format!("点 ({}, {}) で、同時密度は別々の密度の積の {} 倍です", short(at[0]), short(at[1]), short(v))))
    })
}

/// 同時密度の成分どうしが独立か（決められなければ `None`）
pub(in crate::views::random) fn independent(a: &[Expr], b: &[Expr], params: &Params) -> Option<(bool, String)> {
    let all = [a, b].concat();
    if !all.iter().any(involved) {
        return None;
    }
    let list = draws(&all)?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT)) || all.iter().any(|e| !list.contains(e)) {
        // 成分そのものでなければ、共分散が 0 でないことだけを使う
        for p in a {
            for q in b {
                let (v, _) = shared(p, q, params)?;
                if v.abs() > 1e-6 {
                    return Some((false, format!("共分散が {} で、0 ではありません", short(v))));
                }
            }
        }
        return None;
    }
    let Some(space) = Space::new(&list, params) else { return uneven(&list) };
    let names = |v: &[Expr]| -> Vec<String> { v.iter().filter_map(|e| space.swaps.iter().find(|s| s.0 == *e).map(|s| s.1.clone())).collect() };
    let (p, q) = (names(a), names(b));
    if p.iter().any(|v| q.contains(v)) {
        return Some((false, "同じ乱数が両方にあります".into()));
    }
    let keep = |on: &[&Vec<String>]| space.vars.iter().filter(|v| !on.iter().any(|l| l.contains(v))).try_fold(space.cells.clone(), |c, v| region::over(&c, v).ok());
    let (both, left, right) = (keep(&[&p, &q])?, keep(&[&p])?, keep(&[&q])?);
    let apart = region::product(&left, &right)?;
    // 範囲ごとの値が全部同じなら、式として等しい
    let same = both.len() == apart.len() && both.iter().all(|c| apart.contains(c));
    if same {
        return Some((true, "同時密度が、別々の密度の積と同じ式です".into()));
    }
    // 違う点を 1 つ挙げる
    let vars: Vec<String> = [p, q].concat();
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let progs = [&both, &apart].map(|c| region::expr(c).and_then(|e| Program::compile_with(&e, &refs, params).ok()));
    let [Some(f), Some(g)] = progs else { return None };
    let sides: Vec<Vec<f64>> = (0..60).map(|k| vars.iter().enumerate().map(|(i, v)| {
        let e = keep(&[&vec![v.clone()]]).and_then(|c| region::intervals(&c, v));
        let u = ((k as f64 + 0.5) * [0.754_877_67, 0.569_840_29, 0.436_1][i % 3]).fract();
        e.and_then(|e| {
            let (a, b) = (e.first()?.0.as_ref().map(region::float), e.last()?.1.as_ref().map(region::float));
            Some(match (a, b) {
                (Some(a), Some(b)) => a + (b - a) * u,
                (Some(a), None) => a + 3.0 * u,
                (None, Some(b)) => b - 3.0 * u,
                _ => 6.0 * u - 3.0,
            })
        }).unwrap_or(0.0)
    }).collect()).collect();
    for s in &sides {
        let cols: Vec<&[f64]> = s.iter().map(std::slice::from_ref).collect();
        let (mut u, mut v) = ([0.0], [0.0]);
        f.eval_batch_real(&cols, &mut u);
        g.eval_batch_real(&cols, &mut v);
        if (u[0] - v[0]).abs() > 1e-9 * u[0].abs().max(v[0].abs()).max(1e-12) {
            let at = s.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ");
            return Some((false, format!("点 ({at}) で、同時密度は {}、別々の密度の積は {} です", short(u[0]), short(v[0]))));
        }
    }
    None
}
