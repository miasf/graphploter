//! 調べられる形の文 [`F`] の量化を内側から消して、残った文字の条件にする（文書 31 の LF2）。
//!
//! 囲んだ値（$\sin x$ など）・決められない条件・値の定義されない所があるので、答えを 2 通り作る:
//!
//! - **強める**（`strong`）: もとの文より強い条件。これが真なら、もとの文は真
//! - **弱める**: もとの文より弱い条件。これが偽なら、もとの文は偽
//!
//! 整数・有理数の量化も同じ考えで、弱めるときは実数に広げ、強めるときは「長さ 1 の閉区間には整数がある」
//! 「空でない開区間には有理数がある」を使う。

use super::algebra::{self, and, at_end, atom, eliminate, or, Cond, End, Sign, Stop};
use super::simplify::assuming;
use super::build::{cmp, Aux, Fr, Fun, Kind, No, F, N};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};

type R<T> = Result<T, Stop>;

/// 途中の大きさを見る（`JUDGE_TRACE` を立てたテストのときだけ）
pub(crate) fn trace(f: impl FnOnce() -> String) {
    if cfg!(not(target_arch = "wasm32")) && std::env::var_os("JUDGE_TRACE").is_some() {
        eprintln!("{}", f());
    }
}

/// 長くかかった処理を名指しする（`JUDGE_TRACE` を立てたテストのときだけ）
#[cfg(test)]
pub(crate) fn timed<T>(name: &str, info: impl Fn() -> String, f: impl FnOnce() -> T) -> T {
    let start = std::time::Instant::now();
    let before = algebra::used();
    let out = f();
    let ms = start.elapsed().as_millis();
    TOTALS.with(|t| {
        let mut t = t.borrow_mut();
        let e = t.entry(name.to_string()).or_insert((0, 0, 0));
        *e = (e.0 + 1, e.1 + start.elapsed().as_micros(), e.2 + algebra::used() - before);
    });
    if ms > 200 {
        trace(|| format!("長い {name} {ms} ms 仕事 {} {}", algebra::used() - before, info()));
    }
    out
}
#[cfg(test)]
thread_local! {
    /// 処理ごとの、回数・かかった時間（µs。中の処理も含む）・仕事の量
    pub(crate) static TOTALS: std::cell::RefCell<std::collections::BTreeMap<String, (u64, u128, i64)>> = std::cell::RefCell::default();
}
#[cfg(not(test))]
pub(crate) fn timed<T>(_: &str, _: impl Fn() -> String, f: impl FnOnce() -> T) -> T {
    f()
}

thread_local! {
    /// 軽い調べ方か（囲みの不等式を絞り、整数は端だけを試す）
    static QUICK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 軽い調べ方かどうかで、する計算が変わる所を通ったか（[`asking`]）
    static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `f` の答えと、その計算が、軽い調べ方かどうかで変わるものだったか
pub(crate) fn asking<T>(f: impl FnOnce() -> T) -> (T, bool) {
    let before = ASKED.replace(false);
    let out = f();
    let asked = ASKED.get();
    ASKED.set(before || asked);
    (out, asked)
}

/// 強めた条件と弱めた条件が同じになる文か: 決められない条件・値の定義されない所・囲んだ値が無く、動く文字はどれも実数
pub(crate) fn even(f: &F) -> bool {
    match f {
        F::True | F::False => true,
        F::Unknown => false,
        F::Lit { dom, .. } => *dom == Cond::True,
        F::And(v) | F::Or(v) => v.iter().all(even),
        F::Q { kind, aux, body, .. } => *kind == Kind::Real && aux.is_empty() && even(body),
        F::Unique { one, all, .. } => even(one) && even(all),
    }
}

/// 軽い調べ方（`on`）か、全部の不等式を使う調べ方で計算する
pub(crate) fn quickly<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let before = QUICK.with(|q| q.replace(on));
    let out = f();
    QUICK.with(|q| q.set(before));
    out
}

fn quick() -> bool {
    ASKED.set(true);
    QUICK.with(|q| q.get())
}

/// 囲んだ値について使う不等式
fn facts(a: &Aux) -> Cond {
    if quick() { a.light.clone() } else { a.facts.clone() }
}

/// 途中で使う変数
const S1: usize = N - 1;
const S2: usize = N - 2;

fn stop(n: No) -> Stop {
    let _ = n;
    Stop::Big
}

/// 変数の種類（量化の外側から順に）
pub(crate) type Kinds = Vec<(usize, Kind)>;

/// 量化の無い条件に直す
pub(crate) fn reduce(f: &F, strong: bool, kinds: &mut Kinds) -> R<Cond> {
    Ok(match f {
        F::True => Cond::True,
        F::False => Cond::False,
        F::Unknown => if strong { Cond::False } else { Cond::True },
        F::Lit { main, dom, .. } => if strong { and(vec![dom.clone(), main.clone()]) } else { or(vec![dom.not(), main.clone()]) },
        F::And(v) => join(v, true, strong, kinds)?,
        F::Or(v) => join(v, false, strong, kinds)?,
        F::Q { ex, var, kind, aux, body, .. } => {
            kinds.push((*var, *kind));
            let inner = reduce(body, strong, kinds);
            trace(|| format!("{}{} v{var} {kind:?} aux {:?} strong {strong}: 中身 {:?}", if *ex { "∃" } else { "∀" }, "", aux.iter().map(|a| (a.var, a.fun)).collect::<Vec<_>>(), inner.as_ref().map(Cond::size)));
            let end = if aux.is_empty() { one_way(body, *ex, *var, *kind, kinds) } else { None };
            let out = inner.and_then(|c| {
                if let Some(end) = &end {
                    let c = if *ex { c } else { c.not() };
                    let c = at_end(&c, *var, end)?;
                    Ok(if *ex { c } else { c.not() })
                } else if *ex {
                    exists(*var, *kind, aux, &c, strong, kinds)
                } else {
                    Ok(exists(*var, *kind, aux, &c.not(), !strong, kinds)?.not())
                }
            });
            kinds.pop();
            trace(|| format!("  v{var} を消した: {:?} 使った量 {}", out.as_ref().map(Cond::size), algebra::used()));
            out?
        }
        F::Unique { neg, one, all } => {
            // 1 変数だけの条件なら、解を数える。強めた条件の解はどれも本当の解で、本当の解はどれも弱めた条件の解なので、
            // 強めた条件に 1 つ・弱めた条件に 1 つまでなら真、強めた条件に 2 つか、弱めた条件に 1 つも無ければ偽
            if let F::Q { var, kind, aux, body, .. } = &**one {
                if aux.is_empty() && *kind != Kind::Rat {
                    let mut count = |strong: bool| -> R<Option<usize>> {
                        kinds.push((*var, *kind));
                        let c = reduce(body, strong, kinds);
                        kinds.pop();
                        let c = c?;
                        Ok(if c.vars().iter().all(|v| v == var) { Some(algebra::count(&c, *var, *kind == Kind::Int)?) } else { None })
                    };
                    let (sure, may) = (count(true)?, count(false)?);
                    let only = if sure.is_some_and(|n| n >= 2) || may == Some(0) {
                        Some(false)
                    } else if sure == Some(1) && may == Some(1) {
                        Some(true)
                    } else {
                        None
                    };
                    if let Some(only) = only {
                        return Ok(if only != *neg { Cond::True } else { Cond::False });
                    }
                }
            }
            reduce(all, strong, kinds)?
        }
    })
}

/// ∃v（`ex` でなければ、否定した ∃v）の中身が、v の片側に行くほど成り立ちやすいとき、その行き先。
///
/// $\exists N\,\forall n\ge N$ の $N$（大きいほどよい → $+\infty$）、$\exists\delta>0\,\forall x(\lvert x\rvert<\delta\Rightarrow\dots)$ の
/// $\delta$（小さいほどよい → $0+$）、$\forall\varepsilon>0$ の $\varepsilon$ など。候補を全部入れるのと同じ答えが、1 回の代入で出る。
/// 強めた条件では、そこで成り立てば本当に v がある。弱めた条件では、もとの文に v があれば行き先まで成り立ち続ける
fn one_way(body: &F, ex: bool, v: usize, kind: Kind, kinds: &Kinds) -> Option<End> {
    // 原子の向き（true: v が大きいほどよい）。片側に決まらなければ None
    fn atoms(c: &Cond, v: usize, no: bool, out: &mut Vec<bool>) -> bool {
        let mut ok = true;
        c.atoms(&mut |p, s| match p.deg_in(v) {
            0 => {}
            1 if matches!(s, Sign::Lt | Sign::Le) => match algebra::coefficients(p, v)[1].as_constant() {
                Some(c) => out.push((num::sign(&c) < 0) != no),
                None => ok = false,
            },
            _ => ok = false,
        });
        ok
    }
    fn walk(f: &F, v: usize, no: bool, out: &mut Vec<bool>) -> bool {
        match f {
            F::True | F::False | F::Unknown => true,
            F::Lit { main, dom, way } => {
                !dom.uses(v)
                    && match way.iter().find(|w| w.0 == v) {
                        Some((_, up)) => {
                            out.push(*up != no);
                            true
                        }
                        None => atoms(main, v, no, out),
                    }
            }
            F::And(w) | F::Or(w) => w.iter().all(|g| walk(g, v, no, out)),
            F::Q { aux, body, .. } => !aux.iter().any(|a| a.args.iter().any(|x| x.uses(v))) && walk(body, v, no, out),
            F::Unique { .. } => false,
        }
    }
    let parts: &[F] = match (body, ex) {
        (F::And(w), true) | (F::Or(w), false) => w,
        _ => std::slice::from_ref(body),
    };
    // いちばん外の「かつ」にある下の端 l < v・l ≤ v は、別に数える
    let mut low: Vec<(MPoly, bool)> = Vec::new();
    let mut ways = Vec::new();
    for g in parts {
        if let F::Lit { main, dom: Cond::True, .. } = g {
            let c = if ex { main.clone() } else { main.not() };
            if let Cond::Atom(p, s @ (Sign::Lt | Sign::Le)) = &c {
                if p.deg_in(v) == 1 {
                    let g = algebra::coefficients(p, v);
                    if let Some(a) = g[1].as_constant().filter(|a| num::sign(a) < 0) {
                        let end = (g[0].scale(&(-Rat::ONE / a)), *s == Sign::Lt);
                        if !low.contains(&end) {
                            low.push(end);
                        }
                        continue;
                    }
                }
            }
        }
        if !walk(g, v, !ex, &mut ways) {
            return None;
        }
    }
    if ways.iter().all(|up| *up) {
        return Some(End::Plus);
    }
    if ways.iter().any(|up| *up) {
        return None;
    }
    let (l, open) = match &low[..] {
        [] => return Some(End::Minus),
        [one] => one.clone(),
        _ => return None,
    };
    let one = |k: Rat| MPoly::constant(N, k);
    match (kind, l.as_constant()) {
        (Kind::Real, _) if open => Some(End::Right(l)),
        (Kind::Real, _) => Some(End::On(l)),
        (Kind::Int, Some(c)) => Some(End::On(one(if open { Rat::from(c.floor()) + Rat::ONE } else { Rat::from(c.ceil()) }))),
        (Kind::Int, None) if whole(&l, kinds) => Some(End::On(if open { l.add(&one(Rat::ONE)).ok()? } else { l })),
        (Kind::Rat, Some(_)) => Some(if open { End::Right(l) } else { End::On(l) }),
        _ => None,
    }
}

/// 整数の値だけを取る式か（$\frac{n^2+n}2$ のように、係数が整数でなくても、分母を法とするどの余りでも割り切れればよい）
pub(super) fn whole(p: &MPoly, kinds: &Kinds) -> bool {
    let vars: Vec<usize> = (0..N).filter(|i| p.deg_in(*i) > 0).collect();
    if !vars.iter().all(|i| lattice(kinds, *i, true)) {
        return false;
    }
    let d = p.t.values().fold(Int::ONE, |d, c| num::lcm(&d, &Int::from(c.denominator().clone())));
    if d == Int::ONE {
        return true;
    }
    let Some(m) = i64::try_from(d).ok().filter(|m| *m <= 60 && vars.len() <= 3 && m.pow(vars.len() as u32) <= 5000) else { return false };
    residues(&p.scale(&Rat::from(Int::from(m))), &vars, m).all(|r| r == 0)
}

/// 整数の係数の式の、変数の余りの組ごとの値（m を法とする）
fn residues(p: &MPoly, vars: &[usize], m: i64) -> impl Iterator<Item = i64> {
    let terms: Vec<(i64, Vec<u32>)> = p
        .t
        .iter()
        .map(|(e, c)| (i64::try_from(num::modulo(&num::as_int(c).unwrap_or(Int::ZERO), &Int::from(m))).unwrap_or(0), vars.iter().map(|v| e[*v]).collect()))
        .collect();
    let n = vars.len();
    (0..m.pow(n as u32)).map(move |mut code| {
        let r: Vec<i64> = (0..n)
            .map(|_| {
                let d = code % m;
                code /= m;
                d
            })
            .collect();
        terms.iter().fold(0, |sum, (c, e)| (sum + e.iter().zip(&r).fold(*c, |t, (k, r)| (0..*k).fold(t, |t, _| t * r % m))) % m)
    })
}

/// ∧（`all`）・∨。量化の無い条件を先に読み、そこから分かることを、量化のある部分の計算に渡す
fn join(v: &[F], all: bool, strong: bool, kinds: &mut Kinds) -> R<Cond> {
    let (unit, zero) = if all { (Cond::True, Cond::False) } else { (Cond::False, Cond::True) };
    let mut out = Vec::new();
    // ψ₁ ∧ ψ₂ の ψ₂ は ψ₁ が真の所だけ、ψ₁ ∨ ψ₂ の ψ₂ は ψ₁ が偽の所だけ見ればよい
    let mut known = Vec::new();
    let (plain, deep): (Vec<&F>, Vec<&F>) = v.iter().partition(|g| matches!(g, F::True | F::False | F::Unknown | F::Lit { .. }));
    for g in plain.into_iter().chain(deep) {
        let c = assuming(&known, || reduce(g, strong, kinds))?;
        if c == zero {
            return Ok(zero);
        }
        if c != unit {
            known.push(if all { c.clone() } else { c.not() });
            out.push(c);
        }
    }
    Ok(if all { and(out) } else { or(out) })
}

/// 定数の値（π・sin 1 など）の変数を消す
pub(crate) fn close(c: Cond, constants: &[Aux], strong: bool) -> R<Cond> {
    if strong { Ok(some_value(constants, &c.not())?.not()) } else { some_value(constants, &c) }
}

/// 囲んだ値がどれかのとき: ∃t (K ∧ φ)
fn some_value(aux: &[Aux], phi: &Cond) -> R<Cond> {
    let live = |phi: &Cond| -> Vec<usize> { (0..aux.len()).filter(|k| phi.uses(aux[*k].var)).collect() };
    if live(phi).is_empty() {
        return Ok(phi.clone());
    }
    let facts = aux.iter().map(facts).collect::<Vec<_>>();
    block(aux.iter().map(|a| a.var).collect(), and(facts.into_iter().chain([phi.clone()]).collect()))
}

/// $\exists$ `vars` を消した条件
pub(crate) fn some(vars: &[usize], phi: Cond) -> R<Cond> {
    block(vars.to_vec(), phi)
}

/// 続いた ∃ を、消しやすい順に消す
fn block(vars: Vec<usize>, phi: Cond) -> R<Cond> {
    timed("組", || format!("変数 {vars:?} 原子 {}", phi.size()), || ordered(vars.clone(), phi.clone()))
}

fn ordered(mut vars: Vec<usize>, phi: Cond) -> R<Cond> {
    // ∃ は ∨ に分けられる。分けてから、それぞれに合う順で
    if let Cond::Or(v) = &phi {
        let mut out = Vec::new();
        for c in v {
            match block(vars.clone(), c.clone())? {
                Cond::True => return Ok(Cond::True),
                c => out.push(c),
            }
        }
        return Ok(or(out));
    }
    vars.retain(|v| phi.uses(*v));
    if vars.is_empty() {
        return Ok(phi);
    }
    let score = |v: usize| -> u32 {
        let mut best = 10 * phi.degree(v);
        if let Cond::And(w) = &phi {
            for c in w {
                if let Cond::Atom(p, Sign::Eq) = c {
                    if p.deg_in(v) == 1 && algebra::coefficients(p, v)[1].as_constant().is_some() {
                        best = 0;
                    }
                }
            }
        }
        best
    };
    vars.sort_by_key(|v| score(*v));
    let mut last = Stop::Degree;
    for k in 0..vars.len() {
        match eliminate(&phi, vars[k]) {
            Ok(c) => {
                let mut rest = vars.clone();
                rest.remove(k);
                match block(rest, c) {
                    Ok(c) => return Ok(c),
                    Err(e) => last = e,
                }
            }
            Err(e) => last = e,
        }
        if last == Stop::Big {
            break;
        }
    }
    Err(last)
}

/// ∃v φ を消す。`strong` なら強い条件、そうでなければ弱い条件
fn exists(v: usize, kind: Kind, aux: &[Aux], phi: &Cond, strong: bool, kinds: &Kinds) -> R<Cond> {
    if !strong {
        if kind == Kind::Int {
            let c = some_value(aux, phi)?;
            return integer(v, &c, false, kinds);
        }
        if kind == Kind::Rat && phi.vars() == [v] {
            return Ok(if algebra::rational_in(phi, v)? { Cond::True } else { Cond::False });
        }
        let facts = aux.iter().map(facts);
        return block(aux.iter().map(|a| a.var).chain([v]).collect(), and(facts.chain([phi.clone()]).collect()));
    }
    // 根号は値がちょうど決まるので、∃ のまま。囲んだ値は、どの値でも成り立つ所だけを残す
    let (exact, loose): (Vec<&Aux>, Vec<&Aux>) = aux.iter().partition(|a| a.exact());
    if loose.iter().all(|a| !phi.uses(a.var)) && kind == Kind::Real {
        let facts = exact.iter().map(|a| facts(a));
        return block(exact.iter().map(|a| a.var).chain([v]).collect(), and(facts.chain([phi.clone()]).collect()));
    }
    let plain = all_values(aux, phi).and_then(|c| match kind {
        Kind::Real => eliminate(&c, v),
        Kind::Int => integer(v, &c, true, kinds),
        Kind::Rat => rational(v, &c, kinds),
    });
    if plain == Ok(Cond::True) {
        return plain;
    }
    // どれかの道で強い条件ができれば、「または」でつなぐ
    let mut more = Vec::new();
    if kind == Kind::Real {
        more.push(attained(v, aux, phi));
    }
    more.push(window(v, aux, phi));
    let mut out: Vec<Cond> = more.into_iter().filter_map(|c| c.ok().flatten()).collect();
    match plain {
        Err(e) if out.is_empty() => return Err(e),
        plain => out.extend(plain.ok()),
    }
    Ok(or(out))
}

/// $\sin$・$\cos$ が $\frac12$ 以上（$-\frac12$ 以下）の所は、長さ $\frac{2\pi}3>2$ の区間が $2\pi$ ごとに並ぶ。中身が $kv+l$（$\lvert k\rvert\le2$）なら、
/// 長さ $9/\lvert k\rvert$ のどの区間にも、そういう整数 v（実数でも有理数でも）がある:
/// ∃a ∀y ∈ [a, a + 9/|k|] ∀t ∈ [1/2, 1] φ(y, t) なら ∃v φ(v, sin(kv + l))
fn window(v: usize, aux: &[Aux], phi: &Cond) -> R<Option<Cond>> {
    let used: Vec<&Aux> = aux.iter().filter(|a| phi.uses(a.var)).collect();
    let [a] = used[..] else { return Ok(None) };
    if nested(a, aux) || !matches!(a.fun, Fun::Sin | Fun::Cos) || !a.args[0].den.is_empty() || a.args[0].num.deg_in(v) != 1 {
        return Ok(None);
    }
    let int = |k: i64| Rat::from(Int::from(k));
    let Some(k) = algebra::coefficients(&a.args[0].num, v)[1].as_constant() else { return Ok(None) };
    let k = if num::sign(&k) < 0 { -k } else { k };
    if k > int(2) {
        return Ok(None);
    }
    let (t, y, start) = (Fr::var(a.var), Fr::var(v), Fr::var(S2));
    let end = Fr::of(start.num.add(&MPoly::constant(N, int(9) / k)).map_err(|_| Stop::Big)?);
    let le = |a: &Fr, b: &Fr| cmp(a, b, Sign::Le).map_err(stop);
    let half = int(1) / int(2);
    let mut out = Vec::new();
    for (lo, hi) in [(half.clone(), int(1)), (int(-1), -half)] {
        let bad = and(vec![le(&Fr::rat(lo), &t)?, le(&t, &Fr::rat(hi))?, phi.not()]);
        let bad = and(vec![le(&start, &y)?, le(&y, &end)?, eliminate(&bad, a.var)?]);
        out.push(eliminate(&eliminate(&bad, v)?.not(), S2)?);
    }
    Ok(Some(or(out)))
}

/// 引数に、同じ変数で動く別の値（$\sin(x-\lfloor x\rfloor)$ の $\lfloor x\rfloor$）が入っているか。そのときは、引数が 1 次式に見えても、
/// どの値も取るとは言えない
fn nested(a: &Aux, aux: &[Aux]) -> bool {
    a.args.iter().any(|g| aux.iter().any(|b| g.uses(b.var)))
}

/// 関数がどの値も取ることを使って、∃x φ(x, f(g(x))) の強い条件を作る
fn attained(v: usize, aux: &[Aux], phi: &Cond) -> R<Option<Cond>> {
    let used: Vec<&Aux> = aux.iter().filter(|a| phi.uses(a.var)).collect();
    let [a] = used[..] else { return Ok(None) };
    if nested(a, aux) {
        return Ok(None);
    }
    let t = Fr::var(a.var);
    let small = |k: i64, d: i64| Fr::rat(Rat::from(Int::from(k)) / Rat::from(Int::from(d)));
    let between = |lo: &Fr, x: &Fr, hi: &Fr, s: Sign| -> R<Cond> { Ok(and(vec![cmp(lo, x, s).map_err(stop)?, cmp(x, hi, s).map_err(stop)?])) };
    // x が関数の中だけにあり、中身が 1 次式なら、x の代わりに関数の値を動かす
    let g = &a.args[0];
    if !phi.uses(v) && a.args.len() == 1 && g.den.is_empty() && g.num.deg_in(v) == 1 && algebra::coefficients(&g.num, v)[1].as_constant().is_some() {
        let range = match a.fun {
            Fun::Exp => cmp(&small(0, 1), &t, Sign::Lt).map_err(stop)?,
            Fun::Sin | Fun::Cos => between(&small(-1, 1), &t, &small(1, 1), Sign::Le)?,
            Fun::Tanh => between(&small(-1, 1), &t, &small(1, 1), Sign::Lt)?,
            Fun::Atan => between(&small(-157, 100), &t, &small(157, 100), Sign::Lt)?,
            Fun::Sinh | Fun::Ln => Cond::True,
            _ => return Ok(None),
        };
        return Ok(Some(eliminate(&and(vec![range, phi.clone()]), a.var)?));
    }
    // sin・cos は、長さ 2π の区間でどの値も取る:
    // ∃t ∈ [−1, 1] ∃a ∀y ∈ [a, a + 7] ∃x (g(x) = y ∧ φ(x, t))
    if !matches!(a.fun, Fun::Sin | Fun::Cos) {
        return Ok(None);
    }
    let (y, start) = (Fr::var(S1), Fr::var(S2));
    let mut hit = vec![cmp(g, &y, Sign::Eq).map_err(stop)?, phi.clone()];
    hit.extend(g.den.iter().map(|d| atom(d.clone(), Sign::Ne)));
    let inner = eliminate(&and(hit), v)?;
    let end = Fr::of(start.num.add(&MPoly::constant(N, Rat::from(Int::from(7)))).map_err(|_| Stop::Big)?);
    let c = eliminate(&and(vec![between(&start, &y, &end, Sign::Le)?, inner.not()]), S1)?.not();
    let c = eliminate(&c, S2)?;
    Ok(Some(eliminate(&and(vec![between(&small(-1, 1), &t, &small(1, 1), Sign::Le)?, c]), a.var)?))
}

/// v の種類が整数の仲間か（`int` が false なら有理数でもよい）
fn lattice(kinds: &Kinds, v: usize, int: bool) -> bool {
    kinds.iter().any(|(w, k)| *w == v && (*k == Kind::Int || (!int && *k == Kind::Rat)))
}

/// ∃n ∈ ℤ φ
fn integer(v: usize, phi: &Cond, strong: bool, kinds: &Kinds) -> R<Cond> {
    if !phi.uses(v) {
        return Ok(phi.clone());
    }
    if let Cond::Or(w) = phi {
        let mut out = Vec::new();
        for c in w {
            match integer(v, c, strong, kinds)? {
                Cond::True => return Ok(Cond::True),
                c => out.push(c),
            }
        }
        return Ok(or(out));
    }
    // 1 変数だけなら、ちょうど決まる
    if phi.vars() == [v] {
        return Ok(if algebra::integer_in(phi, v)?.is_some() { Cond::True } else { Cond::False });
    }
    if !strong {
        if let Cond::And(w) = phi {
            if w.iter().any(|c| matches!(c, Cond::Atom(p, Sign::Eq) if no_residue(p, kinds))) {
                return Ok(Cond::False);
            }
        }
        if matches!(phi, Cond::Atom(p, Sign::Eq) if no_residue(p, kinds)) {
            return Ok(Cond::False);
        }
        return eliminate(phi, v);
    }
    let mut out = Vec::new();
    if let Some(c) = substitute_equation(v, phi, kinds, true)? {
        out.push(c);
    }
    // 端の整数（n ≥ N なら n = N）
    let mut ends: Vec<MPoly> = Vec::new();
    phi.atoms(&mut |p, s| {
        if p.deg_in(v) != 1 {
            return;
        }
        let g = algebra::coefficients(p, v);
        let Some(a) = g[1].as_constant() else { return };
        let value = g[0].scale(&(-Rat::ONE / a.clone()));
        if value.as_constant().is_some() || !whole(&value, kinds) {
            return;
        }
        let shift = match s {
            Sign::Le | Sign::Eq => 0,
            _ => -i64::from(num::sign(&a)),
        };
        if let Ok(e) = value.add(&MPoly::constant(N, Rat::from(Int::from(shift)))) {
            if !ends.contains(&e) {
                ends.push(e);
            }
        }
    });
    for e in ends {
        out.push(at_end(phi, v, &End::On(e))?);
    }
    // 小さい整数
    for k in -2..=2 {
        out.push(phi.put(v, &Rat::from(Int::from(k)))?);
    }
    if quick() {
        return Ok(or(out));
    }
    // 長さ 1 の閉区間 [a, a + 1] の全部で成り立つなら、その中の整数でも成り立つ
    let (x, a) = (Fr::var(v), Fr::var(S1));
    let end = Fr::of(a.num.add(&MPoly::one(N)).map_err(|_| Stop::Big)?);
    let inside = and(vec![cmp(&a, &x, Sign::Le).map_err(stop)?, cmp(&x, &end, Sign::Le).map_err(stop)?]);
    match eliminate(&and(vec![inside, phi.not()]), v).and_then(|c| eliminate(&c.not(), S1)) {
        Ok(c) => out.push(c),
        Err(Stop::Big) => return Err(Stop::Big),
        Err(_) => {}
    }
    Ok(or(out))
}

/// ∃q ∈ ℚ φ の強い条件: 開いた条件にせばめる（空でない開集合には有理数がある）
fn rational(v: usize, phi: &Cond, kinds: &Kinds) -> R<Cond> {
    if !phi.uses(v) {
        return Ok(phi.clone());
    }
    if phi.vars() == [v] {
        return Ok(if algebra::rational_in(phi, v)? { Cond::True } else { Cond::False });
    }
    if let Cond::Or(w) = phi {
        return Ok(or(w.iter().map(|c| rational(v, c, kinds)).collect::<R<_>>()?));
    }
    let mut out = Vec::new();
    if let Some(c) = substitute_equation(v, phi, kinds, false)? {
        out.push(c);
    }
    for k in -1..=1 {
        out.push(phi.put(v, &Rat::from(Int::from(k)))?);
    }
    out.push(eliminate(&opened(phi, v), v)?);
    Ok(or(out))
}

/// v の入った ≤ を < に、= を偽にする
fn opened(c: &Cond, v: usize) -> Cond {
    match c {
        Cond::Atom(p, s) if p.deg_in(v) > 0 => match s {
            Sign::Le => atom(p.clone(), Sign::Lt),
            Sign::Eq => Cond::False,
            _ => c.clone(),
        },
        Cond::And(w) => and(w.iter().map(|c| opened(c, v)).collect()),
        Cond::Or(w) => or(w.iter().map(|c| opened(c, v)).collect()),
        _ => c.clone(),
    }
}

/// 「かつ」の中の 1 次の等式から v = （整数・有理数の値だけを取る式）と解ければ、それを入れた条件
fn substitute_equation(v: usize, phi: &Cond, kinds: &Kinds, int: bool) -> R<Option<Cond>> {
    let parts: Vec<&Cond> = if let Cond::And(w) = phi { w.iter().collect() } else { vec![phi] };
    for c in parts {
        let Cond::Atom(p, Sign::Eq) = c else { continue };
        if p.deg_in(v) != 1 {
            continue;
        }
        let g = algebra::coefficients(p, v);
        let Some(a) = g[1].as_constant() else {
            // 有理数の変数だけの係数なら、0 でない所で v = −q/p も有理数（$ab=1$）
            if !int && (0..N).all(|i| g[0].deg_in(i) + g[1].deg_in(i) == 0 || lattice(kinds, i, false)) {
                return Ok(Some(and(vec![atom(g[1].clone(), Sign::Ne), eliminate(phi, v)?])));
            }
            continue;
        };
        let value = g[0].scale(&(-Rat::ONE / a));
        let ok = if int { whole(&value, kinds) } else { (0..N).all(|i| value.deg_in(i) == 0 || lattice(kinds, i, false)) };
        if ok {
            return Ok(Some(eliminate(phi, v)?));
        }
    }
    Ok(None)
}

/// 整数の変数だけの等式 p = 0 が、ある数を法として解を持たないか
fn no_residue(p: &MPoly, kinds: &Kinds) -> bool {
    let vars: Vec<usize> = (0..N).filter(|i| p.deg_in(*i) > 0).collect();
    if vars.is_empty() || vars.len() > 3 || !vars.iter().all(|v| lattice(kinds, *v, true)) || !p.t.values().all(|c| num::as_int(c).is_some()) {
        return false;
    }
    let mut moduli: Vec<i64> = vec![2, 3, 4, 5, 7, 8, 9, 11, 13, 16];
    // 1 次式なら、係数の最大公約数で決まる
    if p.t.keys().all(|e| e.iter().sum::<u32>() <= 1) {
        let g = p.t.iter().filter(|(e, _)| e.iter().any(|k| *k > 0)).fold(Int::ZERO, |g, (_, c)| num::gcd(&g, &num::as_int(c).unwrap_or(Int::ZERO)));
        let c = p.t.get(&vec![0; N]).and_then(num::as_int).unwrap_or(Int::ZERO);
        return g != Int::ZERO && num::modulo(&c, &g) != Int::ZERO;
    }
    moduli.retain(|m| m.pow(vars.len() as u32) <= 5000);
    moduli.into_iter().any(|m| residues(p, &vars, m).all(|r| r != 0))
}

/// 真の ∃・偽の ∀ の、いちばん外側の変数に入れる値
pub(crate) fn witness(f: &F, truth: bool, constants: &[Aux]) -> Option<algebra::Sample> {
    let F::Q { ex, var, kind, aux, body, .. } = f else { return None };
    if *ex != truth {
        return None;
    }
    // 証拠の側から見て強い条件（真なら φ、偽なら ¬φ）
    let c = reduce(body, truth, &mut vec![(*var, *kind)]).ok()?;
    let c = if truth { c } else { c.not() };
    let c = close(all_values(aux, &c).ok()?, constants, true).ok()?;
    if c == Cond::True {
        return Some(algebra::Sample::Exact(Rat::ZERO));
    }
    match kind {
        Kind::Int => algebra::integer_in(&c, *var).ok().flatten().map(|n| algebra::Sample::Exact(Rat::from(n))),
        _ if c.vars() == [*var] => algebra::solve_line(&c, *var).ok().flatten(),
        _ => None,
    }
}

/// 囲んだ値がどれでも成り立つ所
fn all_values(aux: &[Aux], phi: &Cond) -> R<Cond> {
    let mut c = phi.clone();
    for a in aux.iter().rev() {
        if c.uses(a.var) {
            c = if a.exact() { eliminate(&and(vec![facts(a), c]), a.var)? } else { eliminate(&and(vec![facts(a), c.not()]), a.var)?.not() };
        }
    }
    Ok(c)
}
