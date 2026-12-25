//! 過程の、決まった時刻の値の平均・確率・共分散（文書 36 の RG9）: ブラウン運動 $W_s,W_t$ とポアソン過程 $N_s,N_t$ は、時刻が違っても独立でないが、
//! 重ならない時間の増えは独立。時刻を小さい順に並べて $W_{t_2}=W_{t_1}+\Delta$ と書き直せば、増え 1 つずつが独立な $N(0,t_2-t_1)$・
//! $\operatorname{Poisson}(\lambda(t_2-t_1))$ になり、宣言した乱数と同じ道（和・積分）で値が出る（[`split`]）。
//!
//! 時刻に座標や文字 t が残る 1 次式は、$\operatorname{Cov}(W_s,W_t)=\min(s,t)$・$\operatorname{Cov}(N_s,N_t)=\lambda\min(s,t)$ から（[`mean`]・[`covariance`]）

use super::*;
use crate::views::arrivals::jump_of;
use crate::views::sde::{meaning_of, Meaning};

/// 過程 1 つ
#[derive(Debug, Clone, PartialEq)]
enum Process {
    Wiener(String),
    Arrivals(u64),
}

/// 節が過程の値なら、過程と時刻（ポアソン過程は、率 × 時刻）
fn process_of(e: &Expr) -> Option<(Process, Expr)> {
    if let Some((id, at)) = jump_of(e) {
        return Some((Process::Arrivals(id), at.clone()));
    }
    match meaning_of(e)? {
        (Meaning::Wiener(name), at, _) => Some((Process::Wiener(name), at.clone())),
        _ => None,
    }
}

/// 式の並びの中の過程の値を、独立な増えの和に。過程が無い・時刻が決まらない・ほかの道の値があれば `None`
pub(super) fn split(parts: &[Expr], params: &Params) -> Option<Vec<Expr>> {
    let mut found: Vec<(Process, Vec<f64>)> = Vec::new();
    let mut fine = true;
    for p in parts {
        walk(p, &mut |n| {
            if !matches!(n, Expr::Call(Func::RandAt, _)) {
                return false;
            }
            match process_of(n) {
                Some((who, at)) => match constant(&at, params) {
                    Some(t) if t >= 0.0 => match found.iter_mut().find(|f| f.0 == who) {
                        Some(f) => f.1.push(t),
                        None => found.push((who, vec![t])),
                    },
                    _ => fine = false,
                },
                None => fine &= meaning_of(n).is_none(),
            }
            true
        });
    }
    if !fine || found.is_empty() {
        return None;
    }
    let kind = |name: &str| laws::find(name).map(|k| num(k.0 as f64));
    let (normal, poisson) = (kind("N")?, kind("Poisson")?);
    for f in &mut found {
        f.1.push(0.0);
        f.1.sort_by(f64::total_cmp);
        f.1.dedup();
    }
    // 時刻 `to` までの増えの和
    let sum = |who: &Process, to: f64| -> Expr {
        let Some((_, times)) = found.iter().find(|f| f.0 == *who) else { return num(f64::NAN) };
        let one = |k: usize| {
            let gap = num(times[k + 1] - times[k]);
            let (kind, a, b, name) = match who {
                Process::Wiener(n) => (&normal, num(0.0), gap, format!("#gain{n}")),
                Process::Arrivals(id) => (&poisson, gap, num(0.0), format!("#gain·{id}")),
            };
            rand_node(vec![kind.clone(), a, b, num(1.0), num(fieldnum::rng::name_id(&name) as f64), num(k as f64), Expr::Var(SAMPLE.into())])
        };
        (0..times.len() - 1).take_while(|k| times[k + 1] <= to).map(one).reduce(add).unwrap_or(num(0.0))
    };
    Some(
        parts
            .iter()
            .map(|p| {
                p.rewrite(&|n: &Expr| {
                    let (who, at) = process_of(n)?;
                    Some(sum(&who, constant(&at, params)?))
                })
            })
            .collect(),
    )
}

/// 過程の値か、宣言した乱数 1 つの節
fn atom(e: &Expr) -> bool {
    process_of(e).is_some() || is_draw(e)
}

/// 1 次式に、過程の値があるか
fn lines(e: &Expr, params: &Params) -> Option<(Linear, bool)> {
    let l = linear(e, params, &atom)?;
    let any = l.terms.iter().any(|t| process_of(&t.0).is_some());
    Some((l, any))
}

/// 過程の値の 1 次式の平均の式
pub(super) fn mean(e: &Expr, params: &Params) -> Option<Expr> {
    let (l, true) = lines(e, params)? else { return None };
    l.terms.iter().try_fold(l.rest, |out, (n, c)| {
        let m = match process_of(n) {
            Some((Process::Wiener(_), _)) => return Some(out),
            Some((Process::Arrivals(_), at)) => at,
            None => moments(n)?.0,
        };
        Some(add(out, mul(num(*c), m)))
    })
}

/// 過程の値の 1 次式 2 つの相関の式。どの値も同じ時刻 t なら、共分散も分散も t に比例するので、相関は数になる
pub(super) fn correlation(a: &Expr, b: &Expr, params: &Params) -> Option<Expr> {
    let of = |a: &Expr, b: &Expr| covariance(a, b, params);
    let all = [of(a, b)?, of(a, a)?, of(b, b)?];
    let mut same = true;
    for e in [a, b] {
        for (n, _) in linear(e, params, &atom)?.terms {
            same &= process_of(&n).is_some_and(|(_, at)| {
                let when = |t: f64| constant(&at.substitute(&|v| (v == "t").then(|| num(t))), params);
                matches!((when(0.0), when(1.0), when(2.0)), (Some(0.0), Some(p), Some(q)) if p > 0.0 && (q - 2.0 * p).abs() <= 1e-12 * q)
            });
        }
    }
    if same {
        let [c, p, q] = all.each_ref().map(|e| constant(&e.substitute(&|v| (v == "t").then(|| num(1.0))), params));
        return Some(num(c? / (p? * q?).sqrt()));
    }
    let [c, p, q] = all;
    Some(div(c, call(Func::Sqrt, vec![mul(p, q)])))
}

/// 平均・分散・共分散・相関の命令 `op` の、時刻の文字が残る値の式
pub(in crate::views) fn symbolic(op: &str, parts: &[Expr], params: &Params) -> Option<Expr> {
    match (op, parts) {
        ("mean", [e]) => mean(e, params),
        ("var", [e]) => covariance(e, e, params),
        ("cov", [a, b]) => covariance(a, b, params),
        ("corr", [a, b]) => correlation(a, b, params),
        _ => None,
    }
}

/// 過程の値の 1 次式 2 つの共分散の式
pub(super) fn covariance(a: &Expr, b: &Expr, params: &Params) -> Option<Expr> {
    let ((p, some), (q, other)) = (lines(a, params)?, lines(b, params)?);
    if !some && !other {
        return None;
    }
    // 独立なものどうしでも、分散があることを確かめる
    for (n, _) in p.terms.iter().chain(&q.terms).filter(|t| process_of(&t.0).is_none()) {
        moments(n).filter(|m| matches!(m.1, Expr::Num(v) if v.is_finite()))?;
    }
    let mut out: Option<Expr> = None;
    for (n, c) in &p.terms {
        for (m, d) in &q.terms {
            let shared = match (process_of(n), process_of(m)) {
                (Some((w, s)), Some((v, t))) if w == v => if s == t { s } else { call(Func::Min, vec![s, t]) },
                (None, None) if n == m => moments(n)?.1,
                _ => continue,
            };
            let term = if c * d == 1.0 { shared } else { mul(num(c * d), shared) };
            out = Some(out.take().map_or(term.clone(), |o| add(o, term)));
        }
    }
    Some(out.unwrap_or(num(0.0)))
}
