//! 分割の和の極限（文書 41 の CG5）: $\lim_n\sum_{i=0}^{n-1}g(W_{t_i},W_{t_{i+1}},t_i)$ を、確率収束の極限の積分に直す。
//!
//! 1 つの間の中の点の値を $W_{t_i}=w$、$W_{t_{i+1}}=w+\delta$（間に点があれば $\delta=\delta_1+\delta_2$）と置いて、項を $\delta$ の 2 次・$\Delta t$ の 1 次まで
//! 展開する。$\delta_j$ の 1 次の係数が全部同じ $f$ なら $\int f\,dW$、2 次の係数は $\delta_j^2\to$（間の割合）$dt$、$\delta_j\delta_k$ と 3 次以上は消える。
//! だから、左の端の和は伊藤、両端の平均はストラトノビッチ（$\int f\,dW+\frac12\int f'\,dt$）、$\sum(\Delta W)^2$ は $T$ になる。
//! どれも例ごとの場合分けではなく、同じ展開から出る。滑らかでない項（$\lvert\Delta W\rvert$）と、間を通り過ぎる項は断る

use super::super::random::{self, num};
use super::super::sde;
use super::sums::{rat, Reading, Sum};
use crate::diff::{add, diff, mul};
use crate::eval::Params;
use crate::expand::current_defs;
use crate::parser::Expr;

/// 有理数の値（間の左の端からの割合など）
fn fraction(q: &crate::exact::num::Rat) -> f64 {
    q.to_f64().value()
}

/// 式の中の、過程の入った和の極限を全部直す。直した所の読みを `notes` に
pub(super) fn opened(e: &Expr, params: &Params, notes: &mut Vec<String>) -> Result<Expr, String> {
    let failed = std::cell::RefCell::new(None);
    let told = std::cell::RefCell::new(Vec::new());
    let out = e.rewrite(&|n| {
        let Expr::Binder { op, var, args, body } = n else { return None };
        if op != "lim" || args.first().and_then(Expr::infinity_sign) != Some(1) {
            return None;
        }
        // 和の前の係数 2Σ・符号は、極限の外に出してよい
        let (factor, sum) = peeled(body, var);
        let Expr::Binder { op, var: i, args: range, body: term } = sum else { return None };
        if op != "sum" || range.len() != 2 || !mentions(term) {
            return None;
        }
        match limit(var, i, &range[0], &range[1], term, params) {
            Ok((e, note)) => {
                told.borrow_mut().push(note);
                Some(match factor {
                    Some(c) => mul(c, e),
                    None => e,
                })
            }
            Err(e) => {
                failed.borrow_mut().get_or_insert(e);
                None
            }
        }
    });
    notes.extend(told.into_inner());
    match failed.into_inner() {
        Some(e) => {
            notes.push(String::new());
            Err(e)
        }
        None => Ok(out),
    }
}

/// 数の係数と、和
fn peeled<'a>(e: &'a Expr, n: &str) -> (Option<Expr>, &'a Expr) {
    match e {
        Expr::Bin(crate::parser::BinOp::Mul, a, b) if !a.uses_var(n) && !mentions(a) => {
            let (c, s) = peeled(b, n);
            (Some(c.map_or_else(|| (**a).clone(), |c| mul((**a).clone(), c))), s)
        }
        Expr::Neg(a) => {
            let (c, s) = peeled(a, n);
            (Some(crate::diff::neg(c.unwrap_or(num(1.0)))), s)
        }
        e => (None, e),
    }
}

/// 時刻を付けた過程があるか
fn mentions(e: &Expr) -> bool {
    let defs = current_defs();
    let mut found = false;
    random::walk(e, &mut |n| {
        found |= matches!(n, Expr::Index { name, .. } if defs.views.get(name).is_some_and(sde::is_process));
        found
    });
    found
}

const SHAPE: &str = "この和の極限は計算できません。i = 0, …, n − 1 の間ごとに、同じ間の点の値（W_{t_i}・W_{t_{i+1}}、W_{iT/n}・W_{(i+1)T/n} など）を使う形にしてください";

/// 和の極限の式（積分の節）と、読みの注
fn limit(n: &str, i: &str, lo: &Expr, hi: &Expr, term: &Expr, params: &Params) -> Result<(Expr, String), String> {
    let defs = current_defs();
    let bad = || SHAPE.to_string();
    let read = |e: &Expr| {
        // 分割の点 t_i・t_{i+1} は、番号のずれの文字に
        let node = |e: &Expr| -> Option<super::sums::Got<Sum>> {
            let Expr::Index { name, index } = e else { return None };
            let k = shift(index, i, params)?;
            (defs.get(name).is_none() && !params.contains_key(name)).then(|| Ok(Sum::letter(&format!("point{k}"))))
        };
        Reading { params, now: false, nonnegative: &|_| false, node: &node, opaque: &Default::default() }.read(e).map_err(|_| bad())
    };
    // 出てくる過程と時刻
    let mut uses: Vec<(String, Expr)> = Vec::new();
    random::walk(term, &mut |e| {
        if let Expr::Index { name, index } = e {
            if defs.views.get(name).is_some_and(sde::is_process) {
                if !uses.iter().any(|u| u.0 == *name && u.1 == **index) {
                    uses.push((name.clone(), (**index).clone()));
                }
                return true;
            }
        }
        false
    });
    if uses.iter().any(|u| !sde::is_noise(&u.0)) {
        return Err("和の極限を積分に直せるのは、ブラウン運動の値の和だけです".into());
    }
    let inverse = rat(-1, 1);
    let mut spots: Vec<crate::exact::num::Rat> = Vec::new();
    // 等分のときの [A, A + L] と、番号のずれ
    let mut length: Option<(Sum, Sum)> = None;
    let mut named = false;
    for (_, at) in &uses {
        let s = read(at)?;
        let points: Vec<String> = s.letters().into_iter().filter(|l| l.starts_with("point")).collect();
        if !points.is_empty() {
            named = true;
            // Σ c_k t_{i+k}（c の和は 1）は、間の割合 Σ c_k k とみる（中点など）
            let (mut spot, mut total) = (rat(0, 1), rat(0, 1));
            for p in &points {
                let k: i64 = p["point".len()..].parse().map_err(|_| bad())?;
                let c = s.slope(p).as_rat().ok_or_else(bad)?;
                spot = spot + c.clone() * rat(k, 1);
                total = total + c;
            }
            let rest = points.iter().try_fold(s.clone(), |s, p| s.put_in(p, &Sum::zero())).map_err(|_| bad())?;
            if total != rat(1, 1) || !rest.is_zero() {
                return Err(bad());
            }
            spots.push(spot);
            continue;
        }
        // A + (i + c) L/n
        let step = s.slope(i);
        let l = step.times(&Sum::letter(n));
        if l.uses(n) || l.uses(i) || l.is_zero() {
            return Err(bad());
        }
        let rest = s.put_in(i, &Sum::zero()).map_err(|_| bad())?;
        let shift = rest.slope(n).times(&Sum::letter(n)).times(&Sum::letter(n)).scaled(rat(-1, 1));
        let start = rest.minus(&shift.times(&Sum::letter(n).raised(&inverse, &|_| true).map_err(|_| bad())?));
        if shift.uses(n) || start.uses(n) {
            return Err(bad());
        }
        let c = shift.times(&l.raised(&inverse, &|_| true).map_err(|_| bad())?).as_rat().ok_or_else(bad)?;
        if length.as_ref().is_some_and(|p| p.0 != start || p.1 != l) {
            return Err(bad());
        }
        length = Some((start, l));
        spots.push(c);
    }
    if named && length.is_some() || spots.is_empty() {
        return Err(bad());
    }
    // 番号は、決まった数から n − 1 + 決まった数まで（端の有限個の項は、極限に効かない）
    let count = |e: &Expr| Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &Default::default() }.read(e).map_err(|_| bad());
    if count(lo)?.as_rat().is_none() || count(hi)?.minus(&Sum::letter(n)).as_rat().is_none() {
        return Err("和の番号は、i = 0 から n − 1 まで（か 1 から n まで）にしてください".into());
    }
    let mut order = spots.clone();
    order.sort();
    order.dedup();
    let first = order[0].clone();
    let span = order[order.len() - 1].clone() - first.clone();
    if span > rat(1, 1) {
        return Err("1 つの項が、2 つ以上の間にまたがっています。同じ間の点だけを使ってください".into());
    }
    let mut names: Vec<String> = uses.iter().map(|u| u.0.clone()).collect();
    names.sort();
    names.dedup();
    // 値を w + δ_1 + … + δ_j に
    let base = |w: &str| format!("sumbase{w}");
    let part = |w: &str, j: usize| format!("sumpart{j}of{w}");
    let gap = "sumgap";
    let value = |w: &str, spot: &crate::exact::num::Rat| {
        let j = order.iter().position(|o| o == spot).unwrap_or(0);
        (1..=j).fold(Expr::Var(base(w)), |s, j| add(s, Expr::Var(part(w, j))))
    };
    let time = |k: f64| add(Expr::Var("t".into()), mul(num(k), Expr::Var(gap.into())));
    let opened = term.rewrite(&|e| {
        let Expr::Index { name, index } = e else { return None };
        if let Some(k) = uses.iter().position(|u| u.0 == *name && u.1 == **index) {
            return Some(value(name, &spots[k]));
        }
        let k = shift(index, i, params)?;
        (named && defs.get(name).is_none()).then(|| time(k as f64 - fraction(&first)))
    });
    if opened.uses_var("t") && params.contains_key("t") {
        return Err("スライダー t があるので、和の時刻と区別できません。スライダーの名前を変えてください".into());
    }
    let (from, to) = match &length {
        Some((a, l)) => (a.expr(&|n| Expr::Var(n.into())), a.plus(l).expr(&|n| Expr::Var(n.into()))),
        None => (num(0.0), Expr::Var("T".into())),
    };
    // 番号 i = (t − A) n/L − c、1/n = Δ/L
    let opened = match &length {
        Some((_, l)) => {
            let l = l.expr(&|n| Expr::Var(n.into()));
            let n_text = crate::diff::div(l.clone(), Expr::Var(gap.into()));
            let i_text = crate::diff::sub(crate::diff::div(crate::diff::sub(Expr::Var("t".into()), from.clone()), Expr::Var(gap.into())), num(fraction(&first)));
            if opened.uses_var(i) || opened.uses_var(n) {
                // i/n の形だけ（i・n が別々に残ると、t の関数にならない）
                let s = Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &Default::default() }
                    .read(&opened)
                    .and_then(|s| {
                        let back = |e: &Expr| Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &Default::default() }.read(e);
                        let (i_sum, n_sum) = (back(&i_text)?, back(&n_text)?);
                        s.put_in(i, &i_sum)?.put_in(n, &n_sum)
                    })
                    .map_err(|_| bad())?;
                if !s.whole_powers(gap) {
                    return Err(bad());
                }
                s.expr(&|n| Expr::Var(n.into()))
            } else {
                opened
            }
        }
        None if opened.uses_var(i) || opened.uses_var(n) => return Err(bad()),
        None => opened,
    };
    if !super::smooth(&opened) {
        return Err("絶対値・√ などの、なめらかでない関数の入った和の極限は、伊藤の公式で直せません（Σ|ΔW| は発散します）".into());
    }
    let zero = |e: &Expr| {
        let e = e.substitute(&|v| (v == gap || v.starts_with("sumpart")).then(|| num(0.0)));
        settled(&e, params)
    };
    let slope = |e: &Expr, v: &str| if e.uses_var(v) { diff(e, v) } else { Ok(num(0.0)) };
    if zero(&opened) != num(0.0) {
        return Err("分割を細かくすると、1 つの項が 0 に近づかないので、和は収束しません（項に ΔW か Δt を掛けてください）".into());
    }
    let mut total = num(0.0);
    let mut drift = zero(&slope(&opened, gap)?);
    let binder = |op: &str, mut head: Vec<Expr>, body: Expr| {
        head.extend([from.clone(), to.clone()]);
        let body = body.substitute(&|v| names.iter().find(|w| base(w) == v).map(|w| Expr::Index { name: w.clone(), index: Box::new(Expr::Var("t".into())) }));
        Expr::Binder { op: op.into(), var: "t".into(), args: head, body: Box::new(body) }
    };
    for w in &names {
        let mut firsts = Vec::new();
        for j in 1..order.len() {
            let one = slope(&opened, &part(w, j))?;
            let two = zero(&slope(&one, &part(w, j))?);
            let wide = fraction(&(order[j].clone() - order[j - 1].clone()));
            if two != num(0.0) {
                drift = add(drift, mul(num(0.5 * wide), two));
            }
            firsts.push(zero(&one));
        }
        if firsts.iter().all(|f| *f == num(0.0)) {
            continue;
        }
        // 間の一部だけの増え・場所ごとに違う重みは、1 つの積分にならない
        if span != rat(1, 1) || firsts.windows(2).any(|p| settled(&crate::diff::sub(p[0].clone(), p[1].clone()), params) != num(0.0)) {
            return Err("間の全部の増え W_{t_{i+1}} − W_{t_i} に、同じ重みを掛ける形にしてください".into());
        }
        total = add(total, binder("ito", vec![Expr::Var(w.clone())], firsts[0].clone()));
    }
    let drift = settled(&drift, params);
    if drift != num(0.0) {
        let time_only = names.iter().all(|w| !drift.uses_var(&base(w)));
        // 時間だけの項は、式のまま積む
        let known = if time_only { time_integral(&drift, "t", &from, &to, params) } else { None };
        total = add(total, known.unwrap_or_else(|| binder("dtint", Vec::new(), drift.clone())));
    }
    let kind = if drift == num(0.0) { "左の端の値で足した和なので、極限は伊藤積分" } else { "和の極限を、項の展開（ΔW² → Δt）で、伊藤積分と時間の積分に直しました" };
    let note = if named { format!("{kind}。t_i は 0 から T までの分割で、幅が 0 に近づくとみました（確率収束）") } else { format!("{kind}（確率収束）") };
    Ok((total, note))
}

/// 文字 `v` の式の定積分を、式のまま。書けなければ `None`
pub(super) fn time_integral(f: &Expr, v: &str, from: &Expr, to: &Expr, params: &Params) -> Option<Expr> {
    let opaque = Default::default();
    let read = |e: &Expr| Reading { params, now: false, nonnegative: &|n| n == v || n.starts_with('T'), node: &|_| None, opaque: &opaque }.read(e).ok();
    let out = read(f)?.integral(v, &read(from)?, &read(to)?).ok()?;
    let plain = opaque.borrow().is_empty();
    plain.then(|| out.expr(&|n| Expr::Var(n.into())))
}

/// 文字を含む式の定積分を、文字のどの値でも正しい式に（文字が分母に来るものは None: $\int_0^1\cos xt\,dt=\frac{\sin x}x$ の $x=0$）。
/// 測度の、中身にほかの文字が残る積分から（文書 41 の CG9）
pub(in crate::views) fn closed_integral(f: &Expr, v: &str, from: &Expr, to: &Expr, params: &Params) -> Option<Expr> {
    let opaque = Default::default();
    // 定義の引数の名前 `#0` は、素数の文字（√2 の `#2`）と分ける
    const APART: &str = "·own";
    let own = |e: &Expr| e.substitute(&|n| n.strip_prefix('#').map(|k| Expr::Var(format!("{APART}{k}"))));
    let read = |e: &Expr| Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &opaque }.read(&own(e)).ok();
    let (f, a, b) = (read(f)?, read(from)?, read(to)?);
    if !f.whole_powers(v) || f.in_exponent(v) {
        return None;
    }
    let out = f.integral(v, &a, &b).ok()?;
    let fine = opaque.borrow().is_empty() && out.letters().iter().all(|n| out.whole_powers(n));
    fine.then(|| out.expr(&|n| Expr::Var(n.strip_prefix(APART).map_or_else(|| n.to_string(), |k| format!("#{k}")))))
}

/// 番号 `i + k` の k
fn shift(e: &Expr, i: &str, params: &Params) -> Option<i64> {
    let s = Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &Default::default() }.read(e).ok()?;
    let k = s.minus(&Sum::letter(i)).as_rat()?;
    crate::exact::num::as_int(&k).and_then(|k| i64::try_from(k).ok())
}

/// 1 通りの形に直した式（直せなければ、そのまま）
fn settled(e: &Expr, params: &Params) -> Expr {
    let opaque = Default::default();
    match (Reading { params, now: false, nonnegative: &|_| false, node: &|_| None, opaque: &opaque }).read(e) {
        Ok(s) if s.is_zero() => num(0.0),
        Ok(s) if opaque.borrow().is_empty() => s.expr(&|n| Expr::Var(n.into())),
        _ => e.clone(),
    }
}
