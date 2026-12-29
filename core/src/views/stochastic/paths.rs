//! 方程式で決めた過程 $X$ や、2 つ以上のブラウン運動の入った等式（文書 41 の CG9）: $\int_0^TX_t\,dW_t=X_T-1$（$dX=X\,dW$、$X_0=1$）・
//! $\int_0^TW\,dB+\int_0^TB\,dW=W_TB_T-\rho T$。
//!
//! # 真
//!
//! 差を $\Phi(X_T,W_T,T)+\sum c_k\int_0^Tf_k\,d(\cdot)$ と見て、$\Phi$ を伊藤の公式で開き、初めの値と、$dW^{(m)}$・$dt$ の係数を全部集める。どれも恒等的に
//! 0 なら、どの道でも（確率 0 の例外を除いて）等しい
//!
//! # 偽
//!
//! 係数が式として 0 でないことだけでは、$X_T$ と $W_T$ が関係していて打ち消すことがある（$X_t=e^{W_t-t/2}$ なら $X_t-e^{W_t-t/2}=0$）。次のときだけ「偽」と言う:
//!
//! - 端の $T$ が文字で、初めの点での値が違う、または初めの点で $dW$ の係数が 0 でない（小さい $T$ で外れる）
//! - 端の時刻での $dW$ の係数が、互いに独立なブラウン運動だけの式か、初めの点で揺れる過程 1 つだけの式で、なめらか（0 になる確率は 0）。終わりの直前の時刻まで
//!   決めても、残りの揺れの分散が 0 にならない
//! - $dW$ の係数がすべて 0 で、$dt$ の係数が同じ条件の式で、過程によって変わる
//!
//! $X_T=e^{W_T-T/2}$ のように、過程の値がブラウン運動だけの式と等しいという行は、右辺が $X$ と同じ方程式・同じ初めの値を満たすかで決める
//! （なめらかな係数の方程式の解は 1 つ。[`solution`]）。
//!
//! 道の数値は使わない

use std::rc::Rc;

use super::super::random::{self, num};
use super::super::sde::{self, meaning_of, state_letter, Integral, Kind, Law, Meaning};
use super::form::{nodes, only_paths, Verdict, OUTER};
use crate::diff::{add, diff, mul, sub};
use crate::eval::Params;
use crate::exact::vanish::{decide, expr_with, Zero};
use crate::parser::Expr;

fn slope(e: &Expr, v: &str) -> Option<Expr> {
    if e.uses_var(v) { diff(e, v).ok() } else { Some(num(0.0)) }
}

/// 差を開いた係数
struct Opened {
    law: Law,
    /// 初めの点での値
    start: Expr,
    /// ブラウン運動ごとの $dW$ の係数と、$dt$ の係数（過程の文字と `t` の式）
    spread: Vec<Expr>,
    drift: Expr,
}

impl Opened {
    fn of(d: &Expr, params: &Params) -> Option<(Opened, Expr)> {
        let mut end: Option<Expr> = None;
        let mut names: Vec<String> = Vec::new();
        let mut slots: Vec<(Expr, Expr)> = Vec::new();
        let mut parts: Vec<Rc<Integral>> = Vec::new();
        let mut firsts: Vec<(Expr, String)> = Vec::new();
        let mut name = |n: &str| if !names.iter().any(|m| m == n) { names.push(n.to_string()) };
        for n in nodes(d) {
            let (what, at, own) = meaning_of(&n)?;
            let still = *at == num(0.0) && !matches!(what, Meaning::Integral(_));
            if !still && end.get_or_insert_with(|| at.clone()) != at {
                return None;
            }
            match what {
                Meaning::Wiener(w) => {
                    name(&w);
                    if still { slots.push((n.clone(), num(0.0))) } else { slots.push((n.clone(), Expr::Var(state_letter(&w)))) }
                }
                Meaning::Process => {
                    name(&own);
                    if still { firsts.push((n.clone(), own)) } else { slots.push((n.clone(), Expr::Var(state_letter(&own)))) }
                }
                Meaning::Integral(i) => {
                    if i.from != num(0.0) || !i.inner.is_empty() || i.body.uses_var(OUTER) {
                        return None;
                    }
                    let mut vars = Vec::new();
                    i.body.collect_vars(&mut vars);
                    vars.iter().filter_map(|v| v.strip_prefix("sdestate_")).for_each(&mut name);
                    if i.kind != Kind::Time {
                        name(&i.by);
                    }
                    slots.push((n.clone(), Expr::Var(format!("sdepart{}", parts.len()))));
                    parts.push(i);
                }
            }
        }
        let end = end?;
        let law = sde::law(names, params).ok()?;
        if law.from != 0 || law.starts.iter().any(random::random) {
            return None;
        }
        let place = |n: &str| law.states.iter().position(|s| s == n);
        for (n, own) in firsts {
            slots.push((n, law.starts[place(&own)?].clone()));
        }
        let letters: Vec<String> = law.states.iter().map(|s| state_letter(s)).collect();
        let whole = d.rewrite(&|e| slots.iter().find(|s| s.0 == *e).map(|s| s.1.clone()));
        let hole = |k: usize| format!("sdepart{k}");
        // 端の時刻の文字
        let time = if let Expr::Var(t) = &end { Some(t.clone()) } else { random::constant(&end, params).filter(|v| *v > 0.0).map(|_| String::new()) }?;
        let phi = whole.substitute(&|v| if v.starts_with("sdepart") { Some(num(0.0)) } else { (v == time).then(|| Expr::Var("t".into())) });
        // $\Phi$ の伊藤の公式
        let count = law.noises.len();
        let mut spread = vec![num(0.0); count];
        let mut drift = slope(&phi, "t")?;
        let along = |g: &Expr, k: usize, spread: &mut Vec<Expr>, drift: &mut Expr| {
            for (m, s) in spread.iter_mut().enumerate() {
                *s = add(s.clone(), mul(g.clone(), law.spread[k][m].clone()));
            }
            *drift = add(drift.clone(), mul(g.clone(), law.drift[k].clone()));
        };
        let cross = |j: usize, k: usize| (0..count).fold(num(0.0), |s, m| add(s, mul(law.spread[j][m].clone(), law.spread[k][m].clone())));
        for (j, v) in letters.iter().enumerate() {
            let one = slope(&phi, v)?;
            if one == num(0.0) {
                continue;
            }
            along(&one, j, &mut spread, &mut drift);
            for (k, w) in letters.iter().enumerate() {
                let two = slope(&one, w)?;
                if two != num(0.0) {
                    drift = add(drift, mul(num(0.5), mul(two, cross(j, k))));
                }
            }
        }
        for (k, i) in parts.iter().enumerate() {
            let c = diff(&whole, &hole(k)).ok()?;
            // 積分の 1 次式で、係数は数・スライダーだけ
            if !random::free_vars(&c, params).is_empty() || !time.is_empty() && (c.uses_var(&time) || i.body.uses_var(&time) && time != "t") {
                return None;
            }
            let f = mul(c, i.body.clone());
            if i.kind == Kind::Time {
                drift = add(drift, f);
                continue;
            }
            let j = place(&i.by)?;
            along(&f, j, &mut spread, &mut drift);
            if i.kind == Kind::Strat {
                for (k, w) in letters.iter().enumerate() {
                    drift = add(drift, mul(num(0.5), mul(slope(&f, w)?, cross(j, k))));
                }
            }
        }
        let start = phi.substitute(&|v| if v == "t" { Some(num(0.0)) } else { letters.iter().position(|l| l == v).map(|k| law.starts[k].clone()) });
        Some((Opened { law, start, spread, drift }, end))
    }

    fn zero(&self, e: &Expr, params: &Params) -> Zero {
        let mut vars: Vec<String> = self.law.states.iter().map(|s| state_letter(s)).chain(std::iter::once("t".into())).collect();
        e.collect_vars(&mut vars);
        vars.retain(|v| !params.contains_key(v));
        match expr_with(e, params, &vars) {
            Ok((t, a)) => decide(&t, &a, &[], params),
            Err(_) => Zero::Unknown,
        }
    }

    /// 初めの点での値
    fn at_start(&self, e: &Expr, params: &Params) -> Option<f64> {
        let e = e.substitute(&|v| if v == "t" { Some(num(0.0)) } else { self.law.states.iter().position(|s| state_letter(s) == v).map(|k| self.law.starts[k].clone()) });
        random::constant(&e, params)
    }

    /// 式が、$T>0$ で 0 になる確率が 0 と分かる形か（値が式として 0 でないことは、別に確かめる）
    fn spreads_out(&self, e: &Expr, params: &Params) -> bool {
        if !super::smooth(e) {
            return false;
        }
        let used: Vec<usize> = (0..self.law.states.len()).filter(|k| e.uses_var(&state_letter(&self.law.states[*k]))).collect();
        // 係数が定数の 1 次結合で動くもの（ブラウン運動と、その和）は、互いに 1 次独立なら密度を持つ
        let flat = |k: usize| -> Option<Vec<f64>> {
            (self.law.drift[k] == num(0.0)).then_some(())?;
            self.law.spread[k].iter().map(|b| random::constant(b, params)).collect()
        };
        if let Some(rows) = used.iter().map(|k| flat(*k)).collect::<Option<Vec<_>>>() {
            return independent(rows);
        }
        // 過程 1 つだけで、初めの点で揺れる
        let [k] = used[..] else { return false };
        let alone = |b: &Expr| super::smooth(b) && (0..self.law.states.len()).all(|j| j == k || !b.uses_var(&state_letter(&self.law.states[j])));
        alone(&self.law.drift[k]) && self.law.spread[k].iter().all(alone) && self.law.spread[k].iter().any(|b| self.at_start(b, params).is_some_and(|v| v.abs() > 1e-12))
    }
}

/// 行が 1 次独立か
fn independent(mut rows: Vec<Vec<f64>>) -> bool {
    let n = rows.len();
    let mut col = 0;
    for r in 0..n {
        loop {
            if col >= rows[r].len() {
                return false;
            }
            let Some(p) = (r..n).max_by(|a, b| rows[*a][col].abs().total_cmp(&rows[*b][col].abs())).filter(|p| rows[*p][col].abs() > 1e-9) else {
                col += 1;
                continue;
            };
            rows.swap(r, p);
            break;
        }
        for i in r + 1..n {
            let by = rows[i][col] / rows[r][col];
            for c in col..rows[i].len() {
                rows[i][c] -= by * rows[r][c];
            }
        }
        col += 1;
    }
    true
}

/// $X_T=g(W_T,T)$: $g$ が $X$ の方程式と初めの値を満たせば、解は 1 つなので等しい。満たさなければ、どの $T$ でも等しいことはない
fn solution(left: &Expr, right: &Expr, params: &Params) -> Verdict {
    let one = |e: &Expr| match meaning_of(e) {
        Some((Meaning::Process, at, own)) => Some((own, at.clone())),
        _ => None,
    };
    let Some(((own, end), g)) = one(left).map(|x| (x, right)).or_else(|| one(right).map(|x| (x, left))) else { return Verdict::Unknown };
    let mut names = vec![own.clone()];
    let mut slots = Vec::new();
    for n in nodes(g) {
        let Some((Meaning::Wiener(w), at, _)) = meaning_of(&n) else { return Verdict::Unknown };
        if *at != end {
            return Verdict::Unknown;
        }
        slots.push((n.clone(), Expr::Var(state_letter(&w))));
        if !names.contains(&w) {
            names.push(w);
        }
    }
    let Ok(law) = sde::law(names, params) else { return Verdict::Unknown };
    let time = if let Expr::Var(t) = &end { t.clone() } else { return Verdict::Unknown };
    let g = g.rewrite(&|e| slots.iter().find(|s| s.0 == *e).map(|s| s.1.clone())).substitute(&|v| (v == time).then(|| Expr::Var("t".into())));
    let Some(k) = law.states.iter().position(|s| *s == own) else { return Verdict::Unknown };
    let made = || -> Option<Vec<Expr>> {
        let x = state_letter(&own);
        let only = |e: &Expr| super::smooth(e) && law.states.iter().all(|s| *s == own || !e.uses_var(&state_letter(s)));
        if law.from != 0 || random::random(&law.starts[k]) || !only(&law.drift[k]) || !law.spread[k].iter().all(only) {
            return None;
        }
        let put = |e: &Expr| e.substitute(&|v| (v == x).then(|| g.clone()));
        let mut drift = slope(&g, "t")?;
        let mut out = vec![sub(g.substitute(&|v| (v == "t" || v.starts_with("sdestate_")).then_some(num(0.0))), law.starts[k].clone())];
        for (m, w) in law.noises.iter().enumerate() {
            let w = state_letter(w);
            let one = slope(&g, &w)?;
            drift = add(drift, mul(num(0.5), slope(&one, &w)?));
            out.push(sub(one, put(&law.spread[k][m])));
        }
        out.push(sub(drift, put(&law.drift[k])));
        Some(out)
    };
    let Some(all) = made() else { return Verdict::Unknown };
    let o = Opened { law, start: num(0.0), spread: Vec::new(), drift: num(0.0) };
    let mut now = false;
    for e in &all {
        match o.zero(e, params) {
            Zero::Always(by) => now |= by,
            Zero::Never(..) if !params.contains_key(&time) => return Verdict::Different(String::new()),
            _ => return Verdict::Unknown,
        }
    }
    Verdict::Same(now)
}

/// 差 `left − right` が、どの道でも 0 か
pub(super) fn judge(left: &Expr, right: &Expr, params: &Params) -> Verdict {
    match opened(left, right, params) {
        Verdict::Unknown => solution(left, right, params),
        v => v,
    }
}

fn opened(left: &Expr, right: &Expr, params: &Params) -> Verdict {
    let d = sub(left.clone(), right.clone());
    if !only_paths(&d) {
        return Verdict::Unknown;
    }
    let Some((o, end)) = Opened::of(&d, params) else { return Verdict::Unknown };
    let letter = matches!(&end, Expr::Var(t) if !params.contains_key(t));
    let mut now = false;
    let mut sure = true;
    let start = o.zero(&o.start, params);
    match start {
        Zero::Always(by) => now |= by,
        // どの T でも、の T → 0
        Zero::Never(..) if letter => return Verdict::Different(String::new()),
        _ => sure = false,
    }
    let mut waves = Vec::new();
    for b in &o.spread {
        match o.zero(b, params) {
            Zero::Always(by) => now |= by,
            z => waves.push((b, matches!(z, Zero::Never(..)))),
        }
    }
    let drift = o.zero(&o.drift, params);
    if let (true, true, Zero::Always(by)) = (sure, waves.is_empty(), &drift) {
        return Verdict::Same(now || *by);
    }
    if letter && waves.iter().any(|(b, _)| o.at_start(b, params).is_some_and(|v| v.abs() > 1e-12)) {
        return Verdict::Different(String::new());
    }
    let at_end = |e: &Expr| if letter { e.clone() } else { e.substitute(&|v| (v == "t").then(|| end.clone())) };
    for (b, _) in &waves {
        let b = at_end(b);
        if matches!(o.zero(&b, params), Zero::Never(..)) && o.spreads_out(&b, params) {
            return Verdict::Different(String::new());
        }
    }
    if !waves.is_empty() {
        return Verdict::Unknown;
    }
    // dW の係数がすべて 0: 残りは c + ∫a dt
    let a = at_end(&o.drift);
    let random = o.law.states.iter().any(|s| slope(&a, &state_letter(s)).is_some_and(|d| matches!(o.zero(&d, params), Zero::Never(..))));
    if random {
        return if o.spreads_out(&a, params) { Verdict::Different(String::new()) } else { Verdict::Unknown };
    }
    // 時間だけの積分。過程の文字が打ち消し合って残らないなら、どの値を入れても同じ
    let still = o.law.states.iter().all(|s| slope(&o.drift, &state_letter(s)).is_some_and(|d| matches!(o.zero(&d, params), Zero::Always(_))));
    if still {
        let g = o.drift.substitute(&|v| v.starts_with("sdestate_").then_some(num(0.0)));
        if let Some(i) = super::limits::time_integral(&g, "t", &num(0.0), &end, params) {
            return match o.zero(&add(o.start.clone(), i), params) {
                Zero::Always(by) => Verdict::Same(now || by || !letter),
                Zero::Never(..) => Verdict::Different(String::new()),
                Zero::Unknown => Verdict::Unknown,
            };
        }
    }
    Verdict::Unknown
}
