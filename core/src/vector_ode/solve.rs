//! 初期条件で決まる解。
//!
//! | 形 | 解き方 |
//! |---|---|
//! | 右辺が時間だけ | 成分ごとに、階数の回数だけ積分する |
//! | 成分ごとに分かれる線形 | [`crate::exact::ode_linear`]・[`crate::exact::ode`] |
//! | 係数が定数の線形（どの大きさでも） | $e^{(t-t_0)M}\mathbf y_0+\int_{t_0}^te^{(t-s)M}\mathbf b(s)\,ds$ |
//! | $\mathbf r''=\mathbf F$ で、等速円運動（楕円の振動）になる初期条件 | $\mathbf r=\mathbf r_0\cos\omega(t-t_0)+\frac{\mathbf v_0}\omega\sin\omega(t-t_0)$ を方程式に入れて確かめる |
//! | そのほか | 数値解（ドルマン・プリンス法）。値は近似 |
//!
//! 式の解は、方程式に入れて 0 と示せたときだけ使う（右辺は初期値の近くで滑らかなので、条件を満たす解は 1 つ）

use super::read::{System, Value};
use super::{primes, shown, slot, sym, tex, Group, Solved, TIME};
use crate::complex_rows::{neat, number};
use crate::eval::{Params, Program};
use crate::exact::matrix::{inverse, mul_m, EMat};
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Term};
use crate::exact::{commands, diff, integrate, latex, matfun, vanish, Budget};
use crate::functions::Func;

/// 解く間の時間の文字（ほかの文字は残っていない）
const T: &str = "t";
/// 解く仕事の量
const EFFORT: u64 = 1_000_000;
/// 数値解の、1 歩の誤差の許し（絶対, 相対）と、確かめの粗いもの
const FINE: (f64, f64) = (1e-13, 1e-11);
const ROUGH: (f64, f64) = (1e-10, 1e-8);

/// 決まった解
pub(crate) enum Known {
    /// 式で書ける解: 状態の成分ごとの式（文字は [`TIME`]）
    /// （`circular` は、初期条件が合ったときだけの等速円運動の形）
    Exact { states: Vec<Term>, at: Term, circular: bool },
    /// 数値解: 初めの時刻と値。`sure` でなければ、解が 1 つに決まるとは限らない（右辺が初めの点で滑らかでない）
    Numeric { flow: Flow, at: Term, start: Vec<Term>, sure: bool },
    /// 条件が足りない
    Open { missing: String },
}

/// 数値解
pub(crate) struct Flow {
    programs: Vec<Program>,
    t0: f64,
    y0: Vec<f64>,
}

/// 式（文字は `vars`）の計算する命令
pub(super) fn program(t: &Term, vars: &[&str]) -> Option<Program> {
    let e = crate::parser::parse_with(&latex::to_engine(t), &[]).ok()?;
    let empty = Params::new();
    let e = crate::expand::expand(&e, &empty).ok()?;
    Program::compile_with(&e, vars, &empty).ok()
}

/// 状態の文字と時間の文字
pub(super) fn letters(n: usize) -> Vec<String> {
    (0..n).map(slot).chain([TIME.to_string()]).collect()
}

impl Flow {
    fn new(s: &System, t0: f64, y0: Vec<f64>) -> Option<Flow> {
        let vars = letters(s.len());
        let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
        let programs = s.rates().iter().map(|r| program(r, &vars)).collect::<Option<Vec<_>>>()?;
        Some(Flow { programs, t0, y0 })
    }

    pub(super) fn from(&self) -> f64 {
        self.t0
    }

    /// 右辺の傾きが、初めの点の近くで限りなく大きくならないか（$\sqrt{|\mathbf r|}$・$|\mathbf r|^{2/3}$ の $\mathbf r=\mathbf 0$ では大きくなり、解が 2 つ以上ありうる）
    fn smooth(&self) -> bool {
        let n = self.y0.len();
        let mut rate = crate::ode_rhs(&self.programs);
        let mut at = |y: &[f64]| {
            let mut out = vec![0.0; n];
            rate(self.t0, y, &mut out);
            out
        };
        let first = at(&self.y0);
        let size = self.y0.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        // 点を少しずらしたときの、右辺の変わる割合
        let mut slope = |e: f64| {
            (0..n).flat_map(|k| [e, -e].map(|d| (k, d))).fold(0.0f64, |m, (k, d)| {
                let mut y = self.y0.clone();
                y[k] += d;
                at(&y).iter().zip(&first).map(|(a, b)| (a - b).abs() / e).filter(|v| v.is_finite()).fold(m, f64::max)
            })
        };
        let (a, b, c) = (slope(1e-3 * size), slope(1e-5 * size), slope(1e-7 * size));
        !(b > 3.0 * a.max(1.0) && c > 3.0 * b)
    }

    /// 時刻 `t` での状態（そこまで続かなければ None）
    fn reach(&self, t: f64, tol: (f64, f64)) -> Option<Vec<f64>> {
        if t == self.t0 {
            return Some(self.y0.clone());
        }
        let opt = crate::ode::Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: crate::ode::MAX_STEPS };
        let mut last = (self.t0, self.y0.clone());
        crate::ode::solve_with_tol(&mut crate::ode_rhs(&self.programs), self.t0, &self.y0, t, opt, tol, &mut |s| {
            last = (s.t1, s.y1.to_vec());
            last.1.iter().all(|v| v.is_finite() && v.abs() < 1e12)
        });
        let there = (last.0 - t).abs() <= 1e-12 * (1.0 + t.abs()) && last.1.iter().all(|v| v.is_finite() && v.abs() < 1e12);
        there.then_some(last.1)
    }

    /// 時刻 `t` での状態と、粗い計算とのずれ
    pub(super) fn at(&self, t: f64) -> Option<(Vec<f64>, f64)> {
        let (a, b) = (self.reach(t, FINE)?, self.reach(t, ROUGH)?);
        let gap = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        let size = a.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        (gap <= 1e-4 * size).then_some((a, gap))
    }
}

fn rename(t: &Term, from: &str, to: Term) -> Term {
    diff::subst(t, &format!("{{{from}}}"), &to)
}

fn zero(t: &Term) -> bool {
    t.is_zero() || vanish::vanishes(t) || {
        let t = neat(&commands::expand(t));
        t.is_zero() || vanish::vanishes(&t)
    }
}

/// 式が恒等的に 0 か（[`TIME`] と状態の文字を、読める名前に替えてから調べる）
pub(super) fn vanishes(t: &Term, states: usize) -> bool {
    let t = rename(t, TIME, Term::Sym(T.into()));
    zero(&(0..states).fold(t, |t, k| rename(&t, &slot(k), Term::Sym(format!("s_{k}")))))
}

/// 条件から、初めの時刻と状態の値（全部そろっていれば）
fn start(g: &Group) -> Option<(Term, Vec<Term>)> {
    let s = &g.system;
    let at = g.conditions.first()?.at.clone();
    let mut y: Vec<Option<Term>> = vec![None; s.len()];
    for c in g.conditions.iter().filter(|c| c.at == at) {
        for (i, v) in c.value.iter().enumerate() {
            y[s.slot(c.unknown, i, c.order)] = Some(v.clone());
        }
    }
    Some((at, y.into_iter().collect::<Option<Vec<_>>>()?))
}

/// 方程式を解く
pub(super) fn solved(g: &Group, params: &Params) -> Solved {
    let (known, _) = crate::exact::with_work_limit(super::WORK, || known(g, params));
    let mut notes = Vec::new();
    let names = g.unknowns().iter().map(|u| shown(&u.name)).collect::<Vec<_>>().join(", ");
    if g.guessed {
        notes.push(format!("成分の数が式だけでは決まらないので、{names} を {} 成分のベクトルと読みました（条件 {}(0) = (…) を書くと、その成分の数になります）", g.system.size, shown(&g.unknowns()[0].name)));
    }
    let latex = match &known {
        Known::Exact { states, circular, .. } => {
            // スライダーで初期条件を動かしても注の数が変わらないように、数値で解いたときの注の代わり
            if *circular {
                notes.push(format!("この初期条件では {names} が等速円運動（か楕円の振動）になり、解を式で書けます"));
            }
            let one = |k: usize| {
                let u = &g.unknowns()[k];
                let items = (0..g.system.size).map(|i| tidy(&states[g.system.slot(k, i, 0)])).collect::<Vec<_>>();
                format!("{}({})={}", tex(&u.name), letter(g), tuple(&items, &g.system.var))
            };
            (0..g.unknowns().len()).map(one).collect::<Vec<_>>().join(",\\quad ")
        }
        Known::Numeric { sure, .. } => {
            notes.push(if *sure { format!("{names} の解を表す式は見つからないので、数値で解いています（値は近似）") } else { format!("{}。図は、数値計算が見つけた 1 つの解です", branching(&names)) });
            String::new()
        }
        Known::Open { missing } => {
            let general = crate::exact::with_work_limit(super::WORK, || general(g)).0;
            let constant = constants(g);
            notes.push(match &general {
                Some(_) => format!("条件 {missing} が無いので、解は 1 つに決まりません。{constant}"),
                None => format!("条件 {missing} が無いので、解は 1 つに決まりません（条件の行を足すと、その解を描きます）"),
            });
            general.unwrap_or_default()
        }
    };
    Solved { group: g.clone(), known, latex, notes }
}

/// 解が 1 つに決まるとは限らないときの文
pub(super) fn branching(names: &str) -> String {
    format!("右辺が初めの点で滑らかでない（傾きが限りなく大きくなる）ので、{names} の解が 1 つに決まるとは限りません")
}

fn letter(g: &Group) -> String {
    let v = &g.system.var;
    if v.chars().count() > 1 { format!("\\{v}") } else { v.clone() }
}

/// 積分定数の説明
fn constants(g: &Group) -> String {
    let n = g.system.size;
    let list = |c: &str| format!("({})", (1..=n).map(|k| format!("{c}{}", char::from_u32(0x2080 + k as u32 % 10).unwrap_or(' '))).collect::<Vec<_>>().join(", "));
    match g.unknowns().iter().map(|u| u.order).sum::<usize>() {
        1 => format!("積分定数はベクトル C = {}", list("C")),
        k => format!("積分定数は {k} 個のベクトルで、それぞれ {n} 成分です"),
    }
}

/// 条件で決まる解
fn known(g: &Group, params: &Params) -> Known {
    let s = &g.system;
    let Some((at, start)) = start(g) else {
        if let Some(k) = between(g) {
            return k;
        }
        let missing = |(k, u): (usize, &super::Unknown)| {
            let t0 = g.conditions.first().map_or("0".to_string(), |c| crate::complex_rows::words(&c.at));
            (0..u.order).filter(|j| !g.conditions.iter().any(|c| c.unknown == k && c.order == *j)).map(|j| format!("{}{}({t0})", shown(&u.name), primes(j))).collect::<Vec<_>>()
        };
        let list = g.unknowns().iter().enumerate().flat_map(missing).collect::<Vec<_>>().join(", ");
        let apart = g.conditions.iter().any(|c| c.at != g.conditions[0].at);
        return Known::Open { missing: if apart { format!("{list}（今の 2 つの時刻の値からは、解を 1 つに決められません）") } else { list } };
    };
    if let Some((states, circular)) = exact(s, &at, &start, params) {
        return Known::Exact { states, at, circular };
    }
    let flow = (|| Flow::new(s, number(&at)?.re, start.iter().map(|v| number(v).map(|v| v.re)).collect::<Option<Vec<_>>>()?))();
    match flow {
        Some(flow) => {
            let sure = flow.smooth();
            Known::Numeric { flow, at, start, sure }
        }
        None => Known::Open { missing: "（数で書いた初期値）".into() },
    }
}

/// 2 階の方程式の、2 つの時刻での値 $\mathbf r(a)$・$\mathbf r(b)$ を結ぶ解（係数が定数の線形・右辺が時間だけのとき）
fn between(g: &Group) -> Option<Known> {
    let s = &g.system;
    let [a, b] = g.conditions.as_slice() else { return None };
    if s.unknowns.len() != 1 || s.unknowns[0].order != 2 || a.order != 0 || b.order != 0 || a.at == b.at {
        return None;
    }
    let n = s.size;
    // r(a) を固定し、r'(a) = 0 と r'(a) = e_j の解の、時刻 b での値から
    let run = |speed: &dyn Fn(usize) -> Term| {
        let mut y = vec![Term::zero(); s.len()];
        for i in 0..n {
            y[s.slot(0, i, 0)] = a.value[i].clone();
            y[s.slot(0, i, 1)] = speed(i);
        }
        exact(s, &a.at, &y, &Params::new()).map(|x| x.0).map(|x| (0..n).map(|i| neat(&rename(&x[s.slot(0, i, 0)], TIME, b.at.clone()))).collect::<Vec<_>>())
    };
    let rest = run(&|_| Term::zero())?;
    let mut m = vec![Term::zero(); n * n];
    for j in 0..n {
        let v = run(&|i| if i == j { Term::one() } else { Term::zero() })?;
        (0..n).for_each(|i| m[i * n + j] = neat(&sub(v[i].clone(), rest[i].clone())));
    }
    let m = EMat { rows: n, cols: n, a: m };
    if crate::exact::matrix::det(&m).ok().is_none_or(|d| zero(&d)) {
        return None;
    }
    let gap = EMat { rows: n, cols: 1, a: (0..n).map(|i| sub(b.value[i].clone(), rest[i].clone())).collect() };
    let speed = mul_m(&inverse(&m).ok()?, &gap).ok()?;
    let mut y = vec![Term::zero(); s.len()];
    for i in 0..n {
        y[s.slot(0, i, 0)] = a.value[i].clone();
        y[s.slot(0, i, 1)] = neat(&speed.a[i]);
    }
    exact(s, &a.at, &y, &Params::new()).map(|(states, circular)| Known::Exact { states, at: a.at.clone(), circular })
}

/// 状態の成分ごとの、式の解（文字は [`TIME`]）と、等速円運動の形か
fn exact(s: &System, at: &Term, start: &[Term], params: &Params) -> Option<(Vec<Term>, bool)> {
    let tops: Vec<Term> = s.tops.iter().map(|t| rename(t, TIME, Term::Sym(T.into()))).collect();
    let moving = s.tops.iter().any(|t| s.still(t));
    let (places, proven) = if !moving {
        (integrated(s, &tops, at, start)?, false)
    } else if let Some(p) = apart(s, &tops, at, start, params) {
        (p, false)
    } else if let Some(p) = linear(s, &tops, at, start) {
        (p, false)
    } else {
        (turning(s, &tops, at, start)?, true)
    };
    // 導関数の成分
    let mut states = vec![Term::zero(); s.len()];
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            let mut p = places[u * s.size + i].clone();
            for j in 0..unknown.order {
                states[s.slot(u, i, j)] = p.clone();
                p = diff::diff(&p, T).ok()?;
            }
        }
    }
    let put = |t: &Term| (0..states.len()).fold(t.clone(), |t, k| rename(&t, &slot(k), states[k].clone()));
    // 方程式と条件に入れて確かめる
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            let left = diff::diff(&states[s.slot(u, i, unknown.order - 1)], T).ok()?;
            let gap = sub(left, put(&tops[u * s.size + i]));
            if !zero(&gap) && (proven || !small(&gap, at)) {
                return None;
            }
        }
    }
    for (k, y) in start.iter().enumerate() {
        let v = diff::subst_checked(&states[k], T, at).ok()?;
        let gap = sub(v, y.clone());
        if !zero(&gap) && !number(&gap).is_some_and(|z| z.norm() < 1e-9) {
            return None;
        }
    }
    Some((states.iter().map(|t| diff::subst(t, T, &sym(TIME))).collect(), proven))
}

/// 初めの時刻の近くの値が、どれも 0 に近いか
fn small(t: &Term, at: &Term) -> bool {
    let (Some(p), Some(a)) = (program(t, &[T]), number(at)) else { return false };
    let xs: Vec<f64> = (1..=8).map(|k| a.re + 0.17 * f64::from(k)).collect();
    let mut out = vec![0.0; xs.len()];
    p.eval_batch_real(&[&xs], &mut out);
    let seen: Vec<f64> = out.into_iter().filter(|v| v.is_finite()).collect();
    seen.len() >= 4 && seen.iter().all(|v| v.abs() < 1e-9)
}

/// 右辺が時間だけ: 階数の回数だけ積分する
fn integrated(s: &System, tops: &[Term], at: &Term, start: &[Term]) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            let mut f = tops[u * s.size + i].clone();
            for j in (0..unknown.order).rev() {
                let whole = integrate::antiderivative(&f, T).ok()??;
                let from = diff::subst_checked(&whole, T, at).ok()?;
                f = commands::expand(&add(vec![signed(&whole, at), neg(from), start[s.slot(u, i, j)].clone()]));
            }
            out.push(neat_sum(&f));
        }
    }
    Some(out)
}

/// 原始関数の $\ln|u|$ を、初めの時刻を含む区間での $\ln u$ か $\ln(-u)$ に（$u=0$ では途切れるので、区間の中で $u$ の符号は変わらない）
fn signed(t: &Term, at: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(|t| signed(t, at)).collect::<Vec<_>>();
    match t {
        Term::Fn(Func::Ln, v) => match v.as_slice() {
            [Term::Fn(Func::Abs, u)] if u.len() == 1 => match number(&diff::subst(&u[0], T, at)).filter(|z| z.im == 0.0 && z.re != 0.0) {
                Some(z) => call(Func::Ln, vec![if z.re > 0.0 { u[0].clone() } else { commands::expand(&neg(u[0].clone())) }]),
                None => t.clone(),
            },
            _ => t.clone(),
        },
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        t => t.clone(),
    }
}

/// 項ごとに整えた和（項の多い式を、1 つの分数にまとめない）
fn neat_sum(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(neat).collect()),
        t => neat(t),
    }
}

/// 成分ごとに分かれる方程式: 数の方程式として解く
fn apart(s: &System, tops: &[Term], at: &Term, start: &[Term], params: &Params) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            let own = s.slot(u, i, 0)..s.slot(u, i, 0) + unknown.order;
            let f = &tops[u * s.size + i];
            if (0..s.len()).any(|k| !own.contains(&k) && crate::exact::solve::contains(f, &format!("{{{}}}", slot(k)))) {
                return None;
            }
            // 未知関数 y・独立変数 x の文に
            let f = diff::subst(f, T, &Term::Sym("x".into()));
            let mut text = latex::to_engine(&f);
            for (j, k) in own.clone().enumerate() {
                text = text.replace(&format!("{{{}}}", slot(k)), &format!("y{}", "'".repeat(j)));
            }
            let a = latex::to_engine(at);
            let conds: Vec<String> = own.clone().enumerate().map(|(j, k)| format!("y{}({a})={}", "'".repeat(j), latex::to_engine(&start[k]))).collect();
            let line = format!("y{}={text}, {}", "'".repeat(unknown.order), conds.join(", "));
            let phi = match crate::exact::ode_linear::solutions(&line, params, EFFORT) {
                Some((var, list, None)) => diff::subst(&list.first()?.1, &var, &Term::Sym(T.into())),
                // 片側でしか続かない解（オイラー型）は、数値解に任せる
                Some(_) => return None,
                None if unknown.order == 1 => {
                    let one = crate::exact::ode::solution(&line, params, EFFORT)?;
                    // 途中で発散する解は、数値解に任せる
                    if !crate::exact::ode::entire(&one.phi) {
                        return None;
                    }
                    diff::subst(&one.phi, &one.x, &Term::Sym(T.into()))
                }
                None => return None,
            };
            out.push(phi);
        }
    }
    Some(out)
}

/// 係数が定数の線形の方程式: 行列の指数関数で
fn linear(s: &System, tops: &[Term], at: &Term, start: &[Term]) -> Option<Vec<Term>> {
    let n = s.len();
    let rates: Vec<Term> = {
        let own = System { tops: tops.to_vec(), ..s.clone() };
        own.rates()
    };
    let mut m = Vec::with_capacity(n * n);
    let mut rest = Vec::with_capacity(n);
    for r in &rates {
        for k in 0..n {
            let c = neat(&diff::diff(r, &format!("{{{}}}", slot(k))).ok()?);
            if !c.is_number() {
                return None;
            }
            m.push(c);
        }
        rest.push(neat(&(0..n).fold(r.clone(), |t, k| rename(&t, &slot(k), Term::zero()))));
    }
    let m = EMat { rows: n, cols: n, a: m };
    if !m.a.iter().all(|t| t.as_rat().is_some()) {
        return None;
    }
    // e^{Mt}
    let budget = Budget::new(EFFORT);
    let e = crate::exact::eigen::eigen(&m, n.max(8), &budget).ok()?;
    let flow = matfun::exact(&matfun::MatFn::Exp, &Term::Sym(T.into()), &e, &budget).ok()?.items;
    let from = |by: Term| -> EMat { EMat { rows: n, cols: n, a: flow.iter().map(|t| diff::subst(t, T, &by)).collect() } };
    let ahead = from(sub(Term::Sym(T.into()), at.clone()));
    let y = EMat { rows: n, cols: 1, a: start.to_vec() };
    let mut out = mul_m(&ahead, &y).ok()?.a;
    if rest.iter().any(|b| !b.is_zero()) {
        // ∫ e^{M(t−s)} b(s) ds（文字 s_0 で積分する）
        const S: &str = "s_0";
        let back = from(sub(Term::Sym(T.into()), Term::Sym(S.into())));
        let b = EMat { rows: n, cols: 1, a: rest.iter().map(|b| diff::subst(b, T, &Term::Sym(S.into()))).collect() };
        for (o, f) in out.iter_mut().zip(mul_m(&back, &b).ok()?.a) {
            let whole = integrate::antiderivative(&commands::expand(&f), S).ok()??;
            let (hi, lo) = (diff::subst_checked(&whole, S, &Term::Sym(T.into())).ok()?, diff::subst_checked(&whole, S, at).ok()?);
            *o = add(vec![o.clone(), hi, neg(lo)]);
        }
    }
    let mut places = Vec::new();
    for u in 0..s.unknowns.len() {
        for i in 0..s.size {
            places.push(neat_sum(&commands::expand(&out[s.slot(u, i, 0)])));
        }
    }
    Some(places)
}

/// 等速円運動（楕円の振動）の形 $\mathbf r_0\cos\omega(t-t_0)+\frac{\mathbf v_0}\omega\sin\omega(t-t_0)$。初めの点で合う ω を決めて、呼んだ側が確かめる
fn turning(s: &System, tops: &[Term], at: &Term, start: &[Term]) -> Option<Vec<Term>> {
    if s.unknowns.iter().any(|u| u.order != 2) {
        return None;
    }
    let put = |t: &Term| diff::subst(&(0..start.len()).fold(t.clone(), |t, k| rename(&t, &slot(k), start[k].clone())), T, at);
    // 2 つの星のように使い合う方程式は、全部の成分を並べた 1 つのベクトルと見る
    let all = |j: usize| -> Vec<Term> { (0..s.unknowns.len()).flat_map(|u| (0..s.size).map(move |i| (u, i))).map(|(u, i)| start[s.slot(u, i, j)].clone()).collect() };
    let (r, v) = (all(0), all(1));
    let a: Vec<Term> = tops.iter().map(|t| neat(&put(t))).collect();
    let dot = |a: &[Term], b: &[Term]| add(a.iter().zip(b).map(|(a, b)| mul(vec![a.clone(), b.clone()])).collect());
    let size = neat(&dot(&r, &r));
    if size.is_zero() {
        return None;
    }
    let square = neat(&neg(div(dot(&a, &r), size)));
    if !number(&square).is_some_and(|z| z.im == 0.0 && z.re > 1e-12) {
        return None;
    }
    let w = neat(&pow(square, Term::rat(1, 2)));
    let angle = commands::expand(&mul(vec![w.clone(), sub(Term::Sym(T.into()), at.clone())]));
    let (c, d) = (call(Func::Cos, vec![angle.clone()]), call(Func::Sin, vec![angle]));
    Some(r.iter().zip(&v).map(|(r, v)| add(vec![mul(vec![r.clone(), c.clone()]), mul(vec![neat(&div(v.clone(), w.clone())), d.clone()])])).collect())
}

/// 画面に出す形
pub(super) fn tidy(t: &Term) -> Term {
    neat_sum(&commands::expand(t))
}

/// 成分の並びの LaTeX
pub(super) fn tuple(items: &[Term], var: &str) -> String {
    let st = latex::Style { decimal: false, input: false };
    let t = |t: &Term| latex::to_latex(&diff::subst(t, &format!("{{{TIME}}}"), &Term::Sym(var.into())), &st);
    format!("\\left({}\\right)", items.iter().map(t).collect::<Vec<_>>().join(",\\ "))
}

/// 条件が無いときの、一般解の LaTeX
fn general(g: &Group) -> Option<String> {
    let s = &g.system;
    let [u] = s.unknowns.as_slice() else { return None };
    let v = letter(g);
    let head = format!("{}({v})=", tex(&u.name));
    // 右辺が時間だけ
    if !s.tops.iter().any(|t| s.still(t)) {
        let mut own = Vec::new();
        for t in &s.tops {
            let mut f = rename(t, TIME, Term::Sym(T.into()));
            for _ in 0..u.order {
                f = commands::expand(&integrate::antiderivative(&f, T).ok()??);
            }
            own.push(neat_sum(&diff::subst(&f, T, &sym(TIME))));
        }
        let own_zero = own.iter().all(Term::is_zero);
        let mut parts = if own_zero { Vec::new() } else { vec![tuple(&own, &s.var)] };
        for j in (0..u.order).rev() {
            let power = match j {
                0 => String::new(),
                1 => v.clone(),
                j => format!("{v}^{{{j}}}"),
            };
            let c = if u.order == 1 { "\\mathbf{C}".to_string() } else { format!("\\mathbf{{C}}_{{{}}}", u.order - j) };
            parts.push(format!("{power}{c}"));
        }
        return Some(head + &parts.join("+"));
    }
    // どの成分も同じ、係数が定数の斉次の方程式: 数の一般解の定数をベクトルに
    let own = |i: usize| (0..u.order).map(move |j| (i, j));
    let row = |i: usize| -> Option<Vec<Term>> {
        let mut rest = s.tops[i].clone();
        let mut c = Vec::new();
        for (i, j) in own(i) {
            let name = format!("{{{}}}", slot(s.slot(0, i, j)));
            let k = neat(&diff::diff(&s.tops[i], &name).ok()?);
            if !k.is_number() {
                return None;
            }
            rest = sub(rest, mul(vec![k.clone(), Term::Sym(name)]));
            c.push(k);
        }
        neat(&commands::expand(&rest)).is_zero().then_some(c)
    };
    let c = row(0)?;
    if !(1..s.size).all(|i| row(i).is_some_and(|x| x == c)) {
        return None;
    }
    let line = format!(
        "y{}={}",
        "'".repeat(u.order),
        c.iter().enumerate().map(|(j, k)| format!("{}*y{}", latex::to_engine(k), "'".repeat(j))).collect::<Vec<_>>().join("+")
    );
    let rep = crate::exact::evaluate_with(&line, &Params::new(), EFFORT);
    let body = rep.latex.strip_prefix("y=").or_else(|| rep.latex.strip_prefix("y = "))?.to_string();
    if !body.contains("C_") && !body.contains("C ") {
        return None;
    }
    let body = body.replace("C_{", "\\mathbf{C}_{").replace("C_1", "\\mathbf{C}_{1}").replace("C_2", "\\mathbf{C}_{2}").replace("C_3", "\\mathbf{C}_{3}").replace("C_4", "\\mathbf{C}_{4}");
    // 数の方程式の独立変数 x
    let mut out = String::new();
    let mut word = false;
    for ch in body.chars() {
        let letter = ch.is_ascii_alphabetic();
        if ch == 'x' && !word { out.push_str(&v) } else { out.push(ch) }
        word = ch == '\\' || word && letter;
    }
    Some(head + &if u.order == 1 { out.replace("\\mathbf{C}_{1}", "\\mathbf{C}") } else { out })
}

impl Solved {
    /// 時刻 `at` での状態の値。近似なら `rough` を立てる
    pub(super) fn values(&self, at: &Term, rough: &std::cell::Cell<bool>) -> Result<Vec<Term>, String> {
        let names = self.group.unknowns().iter().map(|u| shown(&u.name)).collect::<Vec<_>>().join(", ");
        let words = |t: &Term| crate::complex_rows::words(t);
        match &self.known {
            Known::Exact { states, at: from, .. } => {
                if at == from || states.iter().all(whole) || self.continues(from, at) {
                    let put = |t: &Term| diff::subst_checked(t, &format!("{{{TIME}}}"), at).map(|t| neat(&t));
                    if let Ok(v) = states.iter().map(put).collect::<Result<Vec<_>, _>>() {
                        return Ok(v);
                    }
                }
                Err(format!("{names} の解は、初期条件の時刻 {} から {} まで続きません（途中で発散するか、右辺の値がなくなります）", words(from), words(at)))
            }
            Known::Numeric { flow, at: from, start, sure } => {
                if at == from {
                    return Ok(start.clone());
                }
                if !sure {
                    return Err(branching(&names));
                }
                let t = number(at).filter(|z| z.im == 0.0).ok_or_else(|| format!("{names} の解を表す式が見つからないので、文字の入った時刻での値は計算できません（{names}(1) のように、数の時刻で書いてください）"))?.re;
                let (v, _) = flow.at(t).ok_or_else(|| format!("{names} の解の、時刻 {} での値は決められません（途中で発散するか、右辺の値がなくなるか、計算の誤差が大きく育ちます）", words(at)))?;
                rough.set(true);
                Ok(v.into_iter().map(|v| crate::exact::num::rat_of_literal(v).map_or(Term::zero(), Term::Num)).collect())
            }
            Known::Open { missing } => Err(format!("{names} の値は決まりません（方程式に、条件 {missing} を足してください）")),
        }
    }

    /// 右辺が、`from` から `to` まで途切れずに値を持つか（右辺が時間だけの式）
    pub(super) fn continues(&self, from: &Term, to: &Term) -> bool {
        let (Some(a), Some(b)) = (number(from), number(to)) else { return false };
        let s = &self.group.system;
        let y0: Option<Vec<f64>> = match &self.known {
            Known::Exact { states, .. } => states.iter().map(|t| number(&diff::subst(t, &format!("{{{TIME}}}"), from)).map(|z| z.re)).collect(),
            _ => None,
        };
        y0.and_then(|y| Flow::new(s, a.re, y)).is_some_and(|f| f.at(b.re).is_some())
    }

    /// 式の解（状態の成分ごと）
    pub(super) fn states(&self) -> Option<&[Term]> {
        if let Known::Exact { states, .. } = &self.known { Some(states) } else { None }
    }
}

/// どの時刻でも滑らかな式か
pub(super) fn whole(t: &Term) -> bool {
    crate::exact::ode::entire(t)
}

/// 成分ごとの文（画面の地の文）
pub(super) fn words(v: &Value<f64>) -> String {
    let one = |v: f64| crate::complex_rows::short(num_complex::Complex64::new(v, 0.0));
    match v {
        Value::One(v) => one(*v),
        Value::Many(v) => format!("({})", v.iter().map(|v| one(*v)).collect::<Vec<_>>().join(", ")),
    }
}
