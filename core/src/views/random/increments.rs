//! 過程の、決まった時刻の値の平均・確率・共分散（文書 36 の RG9）: ブラウン運動 $W_s,W_t$ とポアソン過程 $N_s,N_t$ は、時刻が違っても独立でないが、
//! 重ならない時間の増えは独立。時刻を小さい順に並べて $W_{t_2}=W_{t_1}+\Delta$ と書き直せば、増え 1 つずつが独立な $N(0,t_2-t_1)$・
//! $\operatorname{Poisson}(\lambda(t_2-t_1))$ になり、宣言した乱数と同じ道（和・積分）で値が出る（[`split`]）。
//!
//! 時刻に座標や文字 t が残る 1 次式は、$\operatorname{Cov}(W_s,W_t)=\min(s,t)$・$\operatorname{Cov}(N_s,N_t)=\lambda\min(s,t)$ から（[`mean`]・[`covariance`]）

use super::*;
use crate::views::arrivals::jump_of;
use crate::views::sde::affine::{affine_of, Affine};
use crate::views::sde::{meaning_of, Meaning};

/// 過程 1 つ
#[derive(Debug, Clone, PartialEq)]
enum Process {
    Wiener(String),
    Arrivals(u64),
    /// 1 次式の方程式で決まる過程（表の番号と、その中の番号）
    Affine((u64, usize), Rc<Affine>),
}

impl Process {
    fn affine(&self) -> Option<&Rc<Affine>> {
        if let Process::Affine(_, a) = self { Some(a) } else { None }
    }

    /// 使うブラウン運動
    fn noises(&self) -> Vec<String> {
        match self {
            Process::Wiener(w) => vec![w.clone()],
            Process::Affine(_, a) => a.noises().cloned().collect(),
            Process::Arrivals(_) => Vec::new(),
        }
    }
}

/// 違う過程どうしが独立か（同じブラウン運動を使う・乱数の初めの値があるものは、独立と言えない）。`other` は、過程でない乱数も式にあるか
fn apart(all: &[Process], other: bool) -> bool {
    let own: Vec<&Process> = all.iter().enumerate().filter(|(k, p)| !all[..*k].contains(p)).map(|p| p.1).collect();
    if own.iter().all(|p| p.affine().is_none()) {
        return true;
    }
    let used: Vec<String> = own.iter().flat_map(|p| p.noises()).collect();
    let loose = own.iter().filter(|p| p.affine().is_some_and(|a| a.loose())).count();
    (1..used.len()).all(|k| !used[..k].contains(&used[k])) && (loose == 0 || loose == 1 && !other)
}

/// 節が過程の値なら、過程と時刻（ポアソン過程は、率 × 時刻）
fn process_of(e: &Expr) -> Option<(Process, Expr)> {
    if let Some((id, at)) = jump_of(e) {
        return Some((Process::Arrivals(id), at.clone()));
    }
    if let Some((key, a, at)) = affine_of(e) {
        return Some((Process::Affine(key, a), at.clone()));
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
                    Some(t) if t >= who.affine().map_or(0.0, |a| a.from) => match found.iter_mut().find(|f| f.0 == who) {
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
    // 同じブラウン運動を使う過程どうしは、増えに分けられない（乱数の初めの値は、式をそのまま入れるので、ほかの乱数があってもよい）
    let alone: Vec<Process> = found.iter().map(|f| f.0.clone()).collect();
    let used: Vec<String> = alone.iter().flat_map(Process::noises).collect();
    if alone.iter().any(|p| p.affine().is_some()) && (1..used.len()).any(|k| used[..k].contains(&used[k])) {
        return None;
    }
    let kind = |name: &str| laws::find(name).map(|k| num(k.0 as f64));
    let (normal, poisson) = (kind("N")?, kind("Poisson")?);
    for f in &mut found {
        f.1.push(f.0.affine().map_or(0.0, |a| a.from));
        f.1.sort_by(f64::total_cmp);
        f.1.dedup();
    }
    let gain = |kind: &Expr, a: Expr, b: Expr, name: &str, k: usize| rand_node(vec![kind.clone(), a, b, num(1.0), num(fieldnum::rng::name_id(name) as f64), num(k as f64), Expr::Var(SAMPLE.into())]);
    // 1 次式の方程式の過程は、時刻から時刻へ、独立な正規分布 1 つで進める
    let walked = |key: &(u64, usize), a: &Affine, times: &[f64], to: f64| -> Option<Expr> {
        (0..times.len() - 1).take_while(|k| times[k + 1] <= to).try_fold(a.start.clone(), |x, k| a.step(x, times[k + 1] - times[k], &|var| gain(&normal, num(0.0), num(var), &format!("#gain/{}·{}", key.0, key.1), k)))
    };
    for (who, times) in &found {
        if let Process::Affine(key, a) = who {
            walked(key, a, times, f64::INFINITY)?;
        }
    }
    // 時刻 `to` までの増えの和
    let sum = |who: &Process, to: f64| -> Expr {
        let Some((_, times)) = found.iter().find(|f| f.0 == *who) else { return num(f64::NAN) };
        if let Process::Affine(key, a) = who {
            return walked(key, a, times, to).unwrap_or(num(f64::NAN));
        }
        let one = |k: usize| {
            let gap = num(times[k + 1] - times[k]);
            let (kind, a, b, name) = match who {
                Process::Wiener(n) => (&normal, num(0.0), gap, format!("#gain{n}")),
                Process::Arrivals(id) | Process::Affine((id, _), _) => (&poisson, gap, num(0.0), format!("#gain·{id}")),
            };
            gain(kind, a, b, &name, k)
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
    let Some((l, any)) = lines(e, params) else { return product(e, params) };
    if !any || !affine_parts(&[&l], params)?.1 {
        return None;
    }
    l.terms.iter().try_fold(l.rest, |out, (n, c)| {
        let m = match process_of(n) {
            Some((Process::Wiener(_), _)) => return Some(out),
            Some((Process::Arrivals(_), at)) => at,
            Some((Process::Affine(_, a), at)) => within(a.mean(&at), &a, &at, params),
            None => moments(n)?.0,
        };
        Some(add(out, mul(num(*c), m)))
    })
}

/// 過程の値の 1 次式 2 つの相関の式。どの値も同じ時刻 t なら、共分散も分散も t に比例するので、相関は数になる
pub(super) fn correlation(a: &Expr, b: &Expr, params: &Params) -> Option<Expr> {
    let of = |a: &Expr, b: &Expr| covariance(a, b, params);
    let all = [of(a, b)?, of(a, a)?, of(b, b)?];
    let mut same = [a, b].iter().all(|e| !has_affine(e));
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
    if !affine_parts(&[&p, &q], params)?.1 {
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
                (Some((Process::Affine(k, a), s)), Some((Process::Affine(j, _), t))) if k == j => within(within(a.cov(&s, &t), &a, &s, params), &a, &t, params),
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

/// 式に、1 次式の方程式で決まる過程の値があるか
fn has_affine(e: &Expr) -> bool {
    let mut found = false;
    walk(e, &mut |n| {
        found |= affine_of(n).is_some();
        found
    });
    found
}

/// 1 次式の並びに、1 次式の方程式の過程があるかと、出てくる過程どうしが独立か（時刻が初めより前と決まっていれば `None`）
fn affine_parts(all: &[&Linear], params: &Params) -> Option<(bool, bool)> {
    let (mut found, mut other) = (Vec::new(), false);
    for (n, _) in all.iter().flat_map(|l| &l.terms) {
        match process_of(n) {
            Some((p, at)) => {
                if p.affine().is_some_and(|a| constant(&at, params).is_some_and(|t| t < a.from)) {
                    return None;
                }
                found.push(p);
            }
            None => other = true,
        }
    }
    Some((found.iter().any(|p| p.affine().is_some()), apart(&found, other)))
}

/// 時刻が座標のとき、過程の始まる前では値なしにした式
fn within(e: Expr, a: &Affine, at: &Expr, params: &Params) -> Expr {
    if free_vars(at, params).iter().any(|v| v != "t") { when(sub(at.clone(), num(a.from)), e, num(f64::NAN)) } else { e }
}

/// 1 次式の方程式の過程の、2 次の式の平均: $E[LM]=\operatorname{Cov}(L,M)+E[L]E[M]$ と、その和・定数倍
fn product(e: &Expr, params: &Params) -> Option<Expr> {
    if !has_affine(e) {
        return None;
    }
    let part = |e: &Expr| if random(e) { mean(e, params) } else { Some(e.clone()) };
    let both = |a: &Expr, b: &Expr| Some(add(covariance(a, b, params)?, mul(mean(a, params)?, mean(b, params)?)));
    match e {
        Expr::Neg(a) => Some(Expr::Neg(Box::new(part(a)?))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(bin(*op, part(a)?, part(b)?)),
        Expr::Bin(BinOp::Div, a, b) if !random(b) => Some(div(part(a)?, (**b).clone())),
        Expr::Bin(BinOp::Mul, a, b) if !(random(a) && random(b)) => Some(mul(part(a)?, part(b)?)),
        Expr::Bin(BinOp::Mul, a, b) => both(a, b),
        Expr::Bin(BinOp::Pow, a, k) if **k == num(2.0) => both(a, a),
        _ => None,
    }
}

/// 決まった時刻の、1 次式の方程式の過程の入った式の平均（`square` なら分散）
pub(super) fn value(e: &Expr, square: bool, params: &Params) -> Option<f64> {
    if !has_affine(e) || !free_vars(e, params).is_empty() {
        return None;
    }
    constant(&if square { covariance(e, e, params) } else { mean(e, params) }?, params)
}

/// 決まった時刻の、1 次式の方程式の過程の入った 2 つの 1 次式の共分散
pub(super) fn shared(a: &Expr, b: &Expr, params: &Params) -> Option<f64> {
    if !(has_affine(a) || has_affine(b)) || [a, b].iter().any(|e| !free_vars(e, params).is_empty()) {
        return None;
    }
    constant(&covariance(a, b, params)?, params)
}

/// 時刻 $t$ の式の、標本でない平均・分散の式と、いつも正規分布か（1 次式の方程式の過程の 1 次式だけ）
pub(in crate::views) struct Course {
    pub mean: Expr,
    pub var: Expr,
    pub normal: bool,
}

pub(in crate::views) fn course(e: &Expr, params: &Params) -> Option<Course> {
    if !has_affine(e) {
        return None;
    }
    let l = lines(e, params)?.0;
    let gauss = |n: &Expr| match process_of(n) {
        Some((Process::Affine(_, a), _)) => a.even() && (!a.loose() || linear(&a.start, params, &is_draw).is_some_and(|l| l.terms.iter().all(|t| matches!(law_of_node(&t.0), Some((Dist::Normal { .. }, _)))))),
        Some((Process::Wiener(_), _)) => true,
        Some((Process::Arrivals(_), _)) => false,
        None => matches!(law_of_node(n), Some((Dist::Normal { .. }, _))),
    };
    Some(Course { mean: mean(e, params)?, var: covariance(e, e, params)?, normal: l.terms.iter().all(|t| gauss(&t.0)) })
}
