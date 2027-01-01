//! 文字の式が恒等的に 0 か（文書 36 の RG2。微分形式の等式・偏微分の文）。
//!
//! - **0**: 式のまま簡約して 0 になるとき（[`simplify::simplify_full`]・[`zero_test::is_zero`]）だけ。標本の点で合っても 0 と言わない
//! - **0 でない**: 有理数の点の値の球（誤差の幅つきの値）が 0 を含まないとき。その点を外れる点として返す
//! - どちらも示せなければ [`Zero::Unknown`]
//!
//! スライダーの文字は、まず文字のまま調べ（どんな値でも 0 なら [`Zero::Always`]）、残れば今の値を入れて調べる。

use super::assume::{self, Assumptions};
use super::simplify::{simplify_full, Prefer};
use super::term::Term;
use super::{ball, num, zero_test, Budget};
use crate::eval::Params;

/// [`decide`] の答え
#[derive(Debug, Clone, PartialEq)]
pub enum Zero {
    /// 恒等的に 0。`true` なら、スライダーの今の値のときだけ示した
    Always(bool),
    /// 0 でない点（文字と値）と、そこでの値
    Never(Vec<(String, Term)>, f64),
    Unknown,
}

/// 文の式を、スライダーの文字を残した厳密値の道の式にする
pub fn term(text: &str, params: &Params) -> Result<(Term, Assumptions), String> {
    term_with(text, params, &[])
}

/// [`term`] と同じ。決めていない名前 `free`（座標 x_1・q・写像の引数など）も、動く文字のまま残す
pub fn term_with(text: &str, params: &Params, free: &[String]) -> Result<(Term, Assumptions), String> {
    let defs = crate::expand::current_defs();
    let e = crate::parser::parse_with(text, &defs.names()).map_err(|e| e.to_string())?;
    drop(defs);
    expr_with(&e, params, free)
}

/// 読んだ式から（[`term_with`] と同じ）
pub fn expr_with(e: &crate::parser::Expr, params: &Params, free: &[String]) -> Result<(Term, Assumptions), String> {
    let first = read_with(e, params, free);
    if first.is_ok() || free.iter().all(|n| params.contains_key(n)) {
        return first;
    }
    // 決めた関数 x(t)=A cos ωt の式の中の ω も、文字のまま残す（スライダーの文字と同じ扱い）
    let mut own = params.clone();
    let defs = crate::expand::current_defs();
    let inner: Vec<&String> = free.iter().filter(|n| !params.contains_key(*n) && defs.get(n).is_none()).collect();
    drop(defs);
    inner.iter().for_each(|n| {
        own.insert((*n).clone(), num_complex::Complex64::new(1.0, 0.0));
    });
    read_with(e, &own, free).or(first)
}

fn read_with(e: &crate::parser::Expr, params: &Params, free: &[String]) -> Result<(Term, Assumptions), String> {
    let defs = crate::expand::current_defs();
    let (r, _) = super::with_work_limit(super::DEFAULT_WORK, || {
        let mut c = super::convert::Converter::new(&defs, params);
        c.keep_params = true;
        // 極座標の文字は、決めていなければ動く文字（x, y, z, t, u, v は変換がもう知っている）
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let polar = ["r", "s", "theta", "phi"].iter().filter(|v| vars.iter().any(|w| w == *v) && !params.contains_key(**v) && defs.get(v).is_none());
        let named = free.iter().filter(|v| defs.get(v).is_none()).map(String::as_str);
        let bound = polar.copied().chain(named).map(|v| (v.to_string(), Term::Sym(v.to_string()))).collect();
        c.term_with(bound, e).map(|t| (assume::refine(&t, &c.assume), c.assume))
    });
    r.map_err(|s| match s {
        super::Stop::NotFound(s) | super::Stop::NotExist(s) => s,
        super::Stop::TimeUp => "時間切れ".into(),
    })
}

/// 簡約した形
pub fn simple(t: &Term, a: &Assumptions) -> Term {
    if vanishes(t) {
        return Term::zero();
    }
    simplify_full(t, a, Prefer::Any, &Budget::new(super::simplify_budget(super::DEFAULT_WORK))).term
}

thread_local! {
    /// 整理した式と、そのときに数えた仕事の量（[`simple_kept`]）
    static KEPT: std::cell::RefCell<std::collections::HashMap<Term, (Term, u64)>> = std::cell::RefCell::default();
}

/// 覚えておく式の数。超えたら全部忘れて、また覚え直す（答えは変わらない）
const KEEP: usize = 4096;

/// 性質を決めない [`simple`] と同じ答えを、覚えておいて返す。定義の一覧の鎖・微分形式は、スライダーを 1 コマ動かすたびに、
/// どの行を読むときも同じ式（文字のまま。スライダーの値は入っていない）を整理し直す。
/// 数える仕事の量も同じにする。途中で上限・締め切りにかかった答えは覚えない
pub fn simple_kept(t: &Term) -> Term {
    if let Some((out, work)) = KEPT.with(|k| k.borrow().get(t).cloned()) {
        super::spend(work);
        return out;
    }
    let before = super::spent();
    let out = simple(t, &Assumptions::default());
    if !super::exhausted() {
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= KEEP {
                k.clear();
            }
            k.insert(t.clone(), (out.clone(), super::spent().saturating_sub(before)));
        });
    }
    out
}

/// 記号で 0 と示せるか
pub(crate) fn vanishes(t: &Term) -> bool {
    if t.is_zero() {
        return true;
    }
    if t.is_number() {
        return ball::is_zero(t, &mut Vec::new()) == Some(true);
    }
    if let Some(low) = lowered(t).or_else(|| elliptic(t)) {
        return vanishes(&low);
    }
    let mut vars = Vec::new();
    super::solve::collect_syms(t, &mut vars);
    vars.iter().any(|x| matches!(zero_test::is_zero(t, x), zero_test::Verdict::Zero)) || super::exp_poly::zero(t)
}

/// ヤコビの楕円関数を、$u$・$m$ の組ごとに文字 s・c・d と見て、$c^2=1-s^2$・$d^2=1-ms^2$ で書き直した式。無ければ None。
/// 文字にした式が 0 なら、もとの式も 0
fn elliptic(t: &Term) -> Option<Term> {
    use super::term::{add, call, mul, pow, sub};
    use crate::functions::Func;
    fn go(t: &Term, seen: &mut Vec<(Term, Term)>) -> Term {
        let mut all = |v: &[Term]| v.iter().map(|t| go(t, seen)).collect::<Vec<_>>();
        match t {
            Term::Add(v) => add(all(v)),
            Term::Mul(v) => mul(all(v)),
            Term::Pow(b, e) => {
                let own = match (&**b, e.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok())) {
                    (Term::Fn(f @ (Func::JacobiCN | Func::JacobiDN), v), Some(n)) if v.len() == 2 => Some((*f, v[1].clone(), n)),
                    _ => None,
                };
                let base = go(b, seen);
                let Some((f, m, n)) = own else { return pow(base, go(e, seen)) };
                let Term::Fn(_, v) = &**b else { return pow(base, go(e, seen)) };
                let s = go(&Term::Fn(Func::JacobiSN, v.clone()), seen);
                let of = if f == Func::JacobiCN { Term::one() } else { go(&m, seen) };
                let square = sub(Term::one(), mul(vec![of, pow(s, Term::int(2))]));
                mul(vec![pow(square, Term::int(n.div_euclid(2))), pow(base, Term::int(n.rem_euclid(2)))])
            }
            Term::Fn(f @ (Func::JacobiSN | Func::JacobiCN | Func::JacobiDN), v) if v.len() == 2 => {
                let key = (v[0].clone(), v[1].clone());
                let k = seen.iter().position(|s| *s == key).unwrap_or_else(|| {
                    seen.push(key);
                    seen.len() - 1
                });
                let head = match f {
                    Func::JacobiSN => 's',
                    Func::JacobiCN => 'c',
                    _ => 'd',
                };
                Term::Sym(format!("jacobiǀ{head}{k}"))
            }
            Term::Fn(f, v) => call(*f, all(v)),
            _ => t.clone(),
        }
    }
    let mut seen = Vec::new();
    let low = go(t, &mut seen);
    (!seen.is_empty()).then(|| super::commands::expand(&low))
}

/// 整数の次数のベッセル関数を、漸化式で次数 0 と 1 の値（別々の文字）の式に。無ければ None。
/// 文字にした式が 0 なら、もとの式も 0
fn lowered(t: &Term) -> Option<Term> {
    use super::term::{add, call, mul, neg, pow};
    use crate::functions::Func;
    fn order(f: Func, n: i64, u: &Term, seen: &mut Vec<(Func, i64, Term)>) -> Term {
        if n < 0 {
            let up = order(f, -n, u, seen);
            return if matches!(f, Func::BesselJ | Func::BesselY) && n % 2 != 0 { neg(up) } else { up };
        }
        if n < 2 {
            let key = (f, n, u.clone());
            let k = seen.iter().position(|s| *s == key).unwrap_or_else(|| {
                seen.push(key);
                seen.len() - 1
            });
            return Term::Sym(format!("besselǀ{k}"));
        }
        // F_{m+1} = ±(2m/u)F_m ± F_{m−1}（m = n − 1）
        let (a, b) = match f {
            Func::BesselI => (-1, 1),
            Func::BesselK => (1, 1),
            _ => (1, -1),
        };
        let step = mul(vec![Term::int(2 * a * (n - 1)), pow(u.clone(), Term::int(-1)), order(f, n - 1, u, seen)]);
        add(vec![step, mul(vec![Term::int(b), order(f, n - 2, u, seen)])])
    }
    fn go(t: &Term, seen: &mut Vec<(Func, i64, Term)>) -> Term {
        let mut all = |v: &[Term]| v.iter().map(|t| go(t, seen)).collect::<Vec<_>>();
        match t {
            Term::Add(v) => add(all(v)),
            Term::Mul(v) => mul(all(v)),
            Term::Pow(a, b) => pow(go(a, seen), go(b, seen)),
            Term::Fn(f @ (Func::BesselJ | Func::BesselY | Func::BesselI | Func::BesselK), v) if v.len() == 2 => {
                match v[0].as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok()).filter(|n| n.abs() <= 30) {
                    Some(n) => order(*f, n, &v[1], seen),
                    None => t.clone(),
                }
            }
            Term::Fn(f, v) => call(*f, all(v)),
            _ => t.clone(),
        }
    }
    let mut seen = Vec::new();
    let low = go(t, &mut seen);
    (!seen.is_empty()).then_some(low)
}

/// 式の計算だけで（簡約の段の前に）0 と示せるか
fn plainly(t: &Term) -> bool {
    // 仕事の量は別に数える（この道が使い切ると、後の簡約が何も言えなくなる）
    vanishes(t) || super::with_work_limit(super::DEFAULT_WORK / 5, || super::radical_identity::zero(t)).0
}

/// 簡約して 0 になるか
fn reduces(t: &Term, a: &Assumptions) -> bool {
    !t.is_number() && simplify_full(t, a, Prefer::Any, &Budget::new(super::simplify_budget(super::DEFAULT_WORK))).term.is_zero()
}

/// スライダーの今の値を入れた式。値が実数の有限の数でなければ None
pub(crate) fn at_sliders(t: &Term, params: &Params) -> Option<Term> {
    let mut vars = Vec::new();
    super::solve::collect_syms(t, &mut vars);
    let mut out = t.clone();
    for v in vars {
        let Some(c) = params.get(&v) else { continue };
        let q = num::rat_of_literal(c.re).filter(|_| c.im == 0.0)?;
        out = super::diff::subst_checked(&out, &v, &Term::Num(q)).ok()?;
    }
    Some(out)
}

/// 式 `t` が恒等的に 0 か。`guard` は、外れる点で実数の値を持っていてほしい式（元の関数。定義域の外の点を反例にしない）
pub fn decide(t: &Term, a: &Assumptions, guard: &[Term], params: &Params) -> Zero {
    if plainly(t) {
        return Zero::Always(false);
    }
    let Some(now) = at_sliders(t, params) else { return if reduces(t, a) { Zero::Always(false) } else { Zero::Unknown } };
    if now != *t && plainly(&now) {
        return if reduces(t, a) { Zero::Always(false) } else { Zero::Always(true) };
    }
    // 外れる点は、時間のかかる簡約より先に探す（簡約が仕事の量を使い切ると、点の値も計算できない）
    if let Some(guard) = guard.iter().map(|g| at_sliders(g, params)).collect::<Option<Vec<Term>>>() {
        if let Some(found) = super::with_work_limit(super::DEFAULT_WORK / 5, || outside(&now, a, &guard)).0 {
            return found;
        }
    }
    if reduces(t, a) {
        return Zero::Always(false);
    }
    if now != *t && reduces(&now, a) { Zero::Always(true) } else { Zero::Unknown }
}

/// 小さい整数 `v` が、文字の仮定（正・0 以上・0 でない…）に合うか
fn fits(p: assume::Props, v: &Term) -> bool {
    use assume::Props as P;
    let Some(q) = v.as_rat() else { return true };
    let s = super::num::sign(q);
    !(p.has(P::POSITIVE) && s <= 0 || p.has(P::NEGATIVE) && s >= 0 || p.has(P::NONZERO) && s == 0 || p.has(P::NONNEG) && s < 0 || p.has(P::NONPOS) && s > 0)
}

/// 対数の中身
pub(crate) fn logs(t: &Term, out: &mut Vec<Term>) {
    match t {
        Term::Fn(f, v) => {
            if *f == crate::functions::Func::Ln {
                out.extend(v.first().cloned());
            }
            v.iter().for_each(|t| logs(t, out));
        }
        Term::Add(v) | Term::Mul(v) => v.iter().for_each(|t| logs(t, out)),
        Term::Pow(b, e) => {
            logs(b, out);
            logs(e, out);
        }
        _ => {}
    }
}

/// 0 でない点
fn outside(now: &Term, a: &Assumptions, guard: &[Term]) -> Option<Zero> {
    let mut vars = Vec::new();
    std::iter::once(now).chain(guard).for_each(|t| super::solve::collect_syms(t, &mut vars));
    vars.sort();
    vars.dedup();
    let mut inside = Vec::new();
    logs(now, &mut inside);
    // 読みやすい小さな整数の点を先に
    let small = (0..12).map(|k| vars.iter().enumerate().map(|(i, v)| (v.clone(), Term::int([1, 2, 0, 1, 3, 2, 1][(k * (i + 1) + k / 7) % 7]))).collect::<Vec<_>>());
    for point in small.chain(assume::sample_points(&vars, a, 16)) {
        if crate::timing::overtime() {
            break;
        }
        if !point.iter().all(|(n, v)| fits(a.get(n), v)) {
            continue;
        }
        let put = |t: &Term| -> Option<Term> { point.iter().try_fold(t.clone(), |t, (n, v)| super::diff::subst_checked(&t, n, v).ok()) };
        // ln 0 どうしは式の上で打ち消し合うので、値の無い点を先に除く
        if inside.iter().any(|u| put(u).is_none_or(|u| u.is_zero())) {
            continue;
        }
        let at = |t: &Term| -> Option<ball::Ball> {
            let out = put(t)?;
            if !out.is_number() || out.has_division_by_zero() {
                return None;
            }
            ball::eval(&out, 160).ok()
        };
        if !guard.iter().all(|g| at(g).is_some_and(|b| b.to_f64().1.abs() < 1e-30)) {
            continue;
        }
        let Some(v) = at(now) else { continue };
        if !v.contains_zero() && v.to_f64().1.abs() < 1e-30 {
            return Some(Zero::Never(point, v.to_f64().0));
        }
    }
    None
}

/// 外れる点の文「(x, t) = (1, 2)」
pub fn point_text(p: &[(String, Term)]) -> String {
    let value = |t: &Term| super::plain::text(t).unwrap_or_else(|| "…".into());
    match p {
        [] => String::new(),
        [(n, v)] => format!("{} = {}", crate::expand::screen_name(n), value(v)),
        _ => format!(
            "({}) = ({})",
            p.iter().map(|(n, _)| if n.ends_with('}') { n.clone() } else { crate::expand::screen_name(n) }).collect::<Vec<_>>().join(", "),
            p.iter().map(|(_, v)| value(v)).collect::<Vec<_>>().join(", ")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(text: &str) -> Zero {
        let (t, a) = term(text, &Params::new()).unwrap();
        decide(&t, &a, &[], &Params::new())
    }

    #[test]
    fn identities_are_shown_and_others_get_a_point() {
        for yes in ["sin(x)^2+cos(x)^2-1", "(x+y)^2-x^2-2*x*y-y^2", "1/(x-1)-1/(x+1)-2/(x^2-1)", "e^(x+y)-e^x*e^y"] {
            assert_eq!(ask(yes), Zero::Always(false), "{yes}");
        }
        for no in ["sin(x)^2+cos(x)^2-2", "(x+y)^2-x^2-y^2", "x*y", "e^(x+y)-e^x"] {
            assert!(matches!(ask(no), Zero::Never(..)), "{no}: {:?}", ask(no));
        }
    }
}
