//! 四元数を動く、⇔・∨・集合のある文: $\forall q\in\mathbb H\ (q^2=-1\Leftrightarrow\operatorname{Re}q=0\land\lvert q\rvert=1)$・
//! $\{q\in\mathbb H\mid q^2=-1\}=\{bi+cj+dk\mid b^2+c^2+d^2=1\}$。
//!
//! 四元数の文字を、成分 4 つの実数の文字に置き、等式を成分ごとの等式に直して、実数の文の判定（[`crate::judge`]）に渡す。積の順番は変えない。
//!
//! | 文 | 直した文 |
//! |---|---|
//! | $\lvert q\rvert=1$ | $a^2+b^2+c^2+d^2=1$ |
//! | $q\in\mathbb R$ | $b=c=d=0$ |
//! | $S=T$（四元数の集合） | $\forall u\ (u\in S\Leftrightarrow u\in T)$ |
//! | $\forall p\ (pq=qp)$（p について 1 次の同次の等式） | $p=1,i,j,k$ での 4 つの等式 |
//! | $S$ は無限集合 | 1 つの実数 $t$ で動く元（円など）が、全部 $S$ に入る |

use super::any::{declaration_names, fresh_trials};
use super::*;
use crate::parser::{Chain, Formula, Rel, SetE};

type Q = [Expr; 4];

fn n(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn null(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn plus(a: Expr, b: Expr) -> Expr {
    match (a, b) {
        (a, b) if null(&a) => b,
        (a, b) if null(&b) => a,
        (a, Expr::Neg(b)) => bin(BinOp::Sub, a, *b),
        (a, b) => bin(BinOp::Add, a, b),
    }
}

fn minus(a: Expr) -> Expr {
    match a {
        a if null(&a) => a,
        Expr::Neg(a) => *a,
        a => Expr::Neg(Box::new(a)),
    }
}

fn times(a: Expr, b: Expr) -> Expr {
    match (a, b) {
        (a, b) if null(&a) || null(&b) => n(0.0),
        (Expr::Num(1.0), x) | (x, Expr::Num(1.0)) => x,
        (Expr::Neg(a), Expr::Neg(b)) => times(*a, *b),
        (Expr::Neg(a), b) | (b, Expr::Neg(a)) => minus(times(*a, b)),
        (a, b) if a == b => bin(BinOp::Pow, a, n(2.0)),
        (a, b) => bin(BinOp::Mul, a, b),
    }
}

fn real(e: Expr) -> Q {
    [e, n(0.0), n(0.0), n(0.0)]
}

fn unit(k: usize) -> Q {
    std::array::from_fn(|i| n(f64::from(u8::from(i == k))))
}

fn product(a: &Q, b: &Q) -> Q {
    const SIGN: [[i32; 4]; 4] = [[1, 1, 1, 1], [1, -1, 1, -1], [1, -1, -1, 1], [1, 1, -1, -1]];
    let mut out: Q = std::array::from_fn(|_| n(0.0));
    for i in 0..4 {
        for j in 0..4 {
            let t = times(a[i].clone(), b[j].clone());
            let t = if SIGN[i][j] < 0 { minus(t) } else { t };
            out[i ^ j] = plus(std::mem::replace(&mut out[i ^ j], n(0.0)), t);
        }
    }
    out
}

fn squares(a: &Q) -> Expr {
    a.iter().fold(n(0.0), |s, x| plus(s, times(x.clone(), x.clone())))
}

fn conjugate(a: &Q) -> Q {
    std::array::from_fn(|k| if k == 0 { a[0].clone() } else { minus(a[k].clone()) })
}

fn pure_real(a: &Q) -> bool {
    a[1..].iter().all(null)
}

/// 四元数の文字と、その成分
type Env = Vec<(String, Q)>;

struct Reader {
    count: std::cell::Cell<usize>,
}

/// 式の値の成分。読めなければ None
fn value(e: &Expr, env: &Env) -> Option<Q> {
    let go = |e: &Expr| value(e, env);
    Some(match e {
        Expr::Num(_) => real(e.clone()),
        Expr::Const(Constant::I) => unit(1),
        Expr::Const(_) => real(e.clone()),
        Expr::Var(v) => match env.iter().rev().find(|x| x.0 == *v) {
            Some(x) => x.1.clone(),
            None if v == "uniti" => unit(1),
            None if v == "j" => unit(2),
            None if v == "k" => unit(3),
            None => real(e.clone()),
        },
        Expr::Neg(a) => go(a)?.map(minus),
        Expr::Bin(BinOp::Add, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            std::array::from_fn(|k| plus(a[k].clone(), b[k].clone()))
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            std::array::from_fn(|k| plus(a[k].clone(), minus(b[k].clone())))
        }
        Expr::Bin(BinOp::Mul, a, b) => product(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            if !pure_real(&b) {
                return None;
            }
            a.map(|x| if null(&x) { x } else { bin(BinOp::Div, x, b[0].clone()) })
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = match &**k {
                Expr::Num(k) => *k,
                Expr::Neg(k) => match **k {
                    Expr::Num(k) => -k,
                    _ => return None,
                },
                _ => return None,
            };
            let a = go(a)?;
            if k.fract() != 0.0 || k.abs() > 6.0 {
                return pure_real(&a).then(|| real(bin(BinOp::Pow, a[0].clone(), n(k))));
            }
            // |q|² は、根号の無い式に
            if let (Expr::Call(Func::Sqrt, s), true, true) = (&a[0], pure_real(&a), k == 2.0) {
                return Some(real(s[0].clone()));
            }
            let base = if k < 0.0 {
                let size = squares(&a);
                conjugate(&a).map(|x| if null(&x) { x } else { bin(BinOp::Div, x, size.clone()) })
            } else {
                a
            };
            (0..k.abs() as usize).fold(unit(0), |p, _| product(&p, &base))
        }
        Expr::Call(Func::Conj, a) if a.len() == 1 => conjugate(&go(&a[0])?),
        Expr::Call(Func::Re, a) if a.len() == 1 => real(go(&a[0])?[0].clone()),
        Expr::Call(Func::Im, a) if a.len() == 1 => {
            let mut v = go(&a[0])?;
            v[0] = n(0.0);
            v
        }
        Expr::Call(Func::Abs, a) if a.len() == 1 => real(Expr::Call(Func::Sqrt, vec![squares(&go(&a[0])?)])),
        Expr::Call(f, a) if a.len() == 1 => {
            let a = go(&a[0])?;
            if !pure_real(&a) {
                return None;
            }
            real(Expr::Call(*f, vec![a[0].clone()]))
        }
        _ => return None,
    })
}

fn chain(a: Expr, r: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0, 0] })
}

fn all(mut v: Vec<Formula>) -> Formula {
    v.retain(|f| *f != Formula::True);
    match v.len() {
        0 => Formula::True,
        1 => v.remove(0),
        _ => Formula::And(v),
    }
}

/// 等式を、成分ごとの等式に。長さと数の等式は、2 乗して
fn same(a: &Q, b: &Q) -> Formula {
    let root = |e: &Expr| if let Expr::Call(Func::Sqrt, s) = e { Some(s[0].clone()) } else { None };
    let positive = |e: &Expr| matches!(e, Expr::Num(v) if *v >= 0.0);
    all((0..4)
        .map(|k| match (&a[k], &b[k]) {
            (x, y) if x == y => Formula::True,
            (Expr::Num(x), Expr::Num(y)) => if x == y { Formula::True } else { Formula::False },
            (x, y) => match (root(x), root(y)) {
                (Some(s), Some(t)) => chain(s, Rel::Eq, t),
                (Some(s), None) if positive(y) => chain(s, Rel::Eq, times(y.clone(), y.clone())),
                (None, Some(s)) if positive(x) => chain(times(x.clone(), x.clone()), Rel::Eq, s),
                _ => chain(x.clone(), Rel::Eq, y.clone()),
            },
        })
        .collect())
}

impl Reader {
    fn fresh(&self, name: &str) -> (Q, [String; 4]) {
        let k = self.count.get();
        self.count.set(k + 1);
        let names: [String; 4] = std::array::from_fn(|i| format!("{}″{name}{k}", ["a", "b", "c", "d"][i]));
        (names.clone().map(Expr::Var), names)
    }

    fn formula(&self, f: &Formula, env: &Env) -> Option<Formula> {
        let go = |f: &Formula| self.formula(f, env);
        let two = |a: &Formula, b: &Formula| Some((Box::new(go(a)?), Box::new(go(b)?)));
        Some(match f {
            Formula::True | Formula::False => f.clone(),
            Formula::Chain(c) if !c.rels.is_empty() => {
                let v = c.exprs.iter().map(|e| value(e, env)).collect::<Option<Vec<_>>>()?;
                let one = |(k, r): (usize, &Rel)| match r {
                    Rel::Eq => Some(same(&v[k], &v[k + 1])),
                    r => (pure_real(&v[k]) && pure_real(&v[k + 1])).then(|| chain(v[k][0].clone(), *r, v[k + 1][0].clone())),
                };
                all(c.rels.iter().enumerate().map(one).collect::<Option<_>>()?)
            }
            Formula::Ne(a, b) => Formula::Not(Box::new(same(&value(a, env)?, &value(b, env)?))),
            Formula::Not(a) => Formula::Not(Box::new(go(a)?)),
            Formula::And(v) => all(v.iter().map(go).collect::<Option<_>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(go).collect::<Option<_>>()?),
            Formula::Implies(a, b) => {
                let (a, b) = two(a, b)?;
                Formula::Implies(a, b)
            }
            Formula::Iff(a, b) => {
                let (a, b) = two(a, b)?;
                Formula::Iff(a, b)
            }
            Formula::In(e, s) => self.member(&value(e, env)?, s, env)?,
            Formula::Quant { exists, var, range, body } => {
                let real_line = matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ')));
                if real_line {
                    let mut inner = env.clone();
                    inner.push((var.clone(), real(Expr::Var(var.clone()))));
                    return Some(Formula::Quant { exists: *exists, var: var.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(self.formula(body, &inner)?) });
                }
                let range = range.as_deref()?;
                // p について 1 次の同次の等式は、1・i・j・k で
                if let (false, true, Formula::Chain(c)) = (*exists, whole(range), &**body) {
                    if c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.iter().all(|e| crate::judge::linear_in(e, var)) {
                        return Some(all((0..4).map(|k| {
                            let mut inner = env.clone();
                            inner.push((var.clone(), unit(k)));
                            self.formula(body, &inner)
                        }).collect::<Option<_>>()?));
                    }
                }
                let (q, names) = self.fresh(var);
                let mut inner = env.clone();
                inner.push((var.clone(), q.clone()));
                let guard = self.member(&q, range, env)?;
                let body = self.formula(body, &inner)?;
                let body = match (guard, exists) {
                    (Formula::True, _) => body,
                    (g, true) => all(vec![g, body]),
                    (g, false) => Formula::Implies(Box::new(g), Box::new(body)),
                };
                names.iter().rev().fold(body, |b, x| Formula::Quant { exists: *exists, var: x.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(b) })
            }
            _ => return None,
        })
    }

    fn member(&self, q: &Q, s: &SetE, env: &Env) -> Option<Formula> {
        let go = |s: &SetE| self.member(q, s, env);
        Some(match s {
            s if whole(s) => Formula::True,
            SetE::Numbers('ℝ') => all(q[1..].iter().map(|x| if null(x) { Formula::True } else { chain(x.clone(), Rel::Eq, n(0.0)) }).collect()),
            SetE::Empty => Formula::False,
            SetE::Finite(v) => {
                let mut v = v.iter().map(|e| Some(same(q, &value(e, env)?))).collect::<Option<Vec<_>>>()?;
                if v.len() == 1 { v.remove(0) } else { Formula::Or(v) }
            }
            SetE::Union(a, b) => Formula::Or(vec![go(a)?, go(b)?]),
            SetE::Inter(a, b) => all(vec![go(a)?, go(b)?]),
            SetE::Diff(a, b) => all(vec![go(a)?, Formula::Not(Box::new(go(b)?))]),
            SetE::Complement(a) => Formula::Not(Box::new(go(a)?)),
            SetE::Builder { point: Expr::Var(v), cond } => {
                let mut inner = env.clone();
                inner.push((v.clone(), q.clone()));
                self.formula(cond, &inner)?
            }
            SetE::Builder { point, cond } => {
                // {bi + cj + dk ∣ 条件}: 点の中の、決めていない文字は実数（条件に p ∈ ℍ があれば四元数）
                let mut names = Vec::new();
                point.collect_vars(&mut names);
                cond.collect_vars(&mut names);
                names.retain(|x| !matches!(x.as_str(), "j" | "k" | "uniti") && !env.iter().any(|y| y.0 == *x) && !crate::expand::is_slider(x) && !crate::expand::is_defined(x));
                if names.iter().any(|x| quaternionic(cond, x)) {
                    return None;
                }
                let mut inner = env.clone();
                let mut swap: Vec<(String, Expr)> = Vec::new();
                let k = self.count.get();
                self.count.set(k + 1);
                for x in &names {
                    inner.push((x.clone(), real(Expr::Var(format!("{x}″{k}")))));
                }
                let p = value(point, &inner)?;
                // 成分が文字 1 つなら、そこへ q の成分を入れる
                for (a, b) in p.iter().zip(q) {
                    if let Expr::Var(x) = a {
                        if x.ends_with(&format!("″{k}")) && !swap.iter().any(|s| s.0 == *x) {
                            swap.push((x.clone(), b.clone()));
                        }
                    }
                }
                let body = all(vec![same(&p, q), self.formula(cond, &inner)?]);
                let body = crate::logic::substitute(&body, &|x| swap.iter().find(|s| s.0 == x).map(|s| s.1.clone()));
                let body = trimmed(body);
                names.iter().map(|x| format!("{x}″{k}")).filter(|x| !swap.iter().any(|s| s.0 == *x)).fold(body, |b, x| Formula::Quant { exists: true, var: x, range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(b) })
            }
            _ => return None,
        })
    }
}

/// 量化した実数の文字の数
fn quantified(f: &Formula) -> usize {
    match f {
        Formula::Quant { body, .. } => 1 + quantified(body),
        Formula::Not(a) => quantified(a),
        Formula::And(v) | Formula::Or(v) => v.iter().map(quantified).sum(),
        Formula::Implies(a, b) | Formula::Iff(a, b) => quantified(a) + quantified(b),
        _ => 0,
    }
}

/// 同じ式どうしの等式を外す
fn trimmed(f: Formula) -> Formula {
    match f {
        Formula::And(v) => all(v.into_iter().map(trimmed).collect()),
        Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs[0] == c.exprs[1] => Formula::True,
        f => f,
    }
}

fn whole(s: &SetE) -> bool {
    matches!(s, SetE::Named(n) if n == "vec_H")
}

/// 条件の中に x ∈ ℍ があるか
fn quaternionic(f: &Formula, x: &str) -> bool {
    match f {
        Formula::In(Expr::Var(v), s) => v == x && whole(s),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| quaternionic(g, x)),
        _ => false,
    }
}

/// 値の決まった文の真偽（丸めで見分けられなければ None）
fn numeric(f: &Formula, at: &dyn Fn(&str) -> Option<f64>) -> Option<bool> {
    fn number(e: &Expr, at: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
        let go = |e: &Expr| number(e, at);
        let v = match e {
            Expr::Num(v) => *v,
            Expr::Const(Constant::Pi) => std::f64::consts::PI,
            Expr::Const(Constant::E) => std::f64::consts::E,
            Expr::Var(v) => at(v)?,
            Expr::Neg(a) => -go(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(Func::Sqrt, a) => go(&a[0])?.sqrt(),
            _ => return None,
        };
        v.is_finite().then_some(v)
    }
    let go = |f: &Formula| numeric(f, at);
    let every = |v: Vec<Option<bool>>| if v.contains(&Some(false)) { Some(false) } else if v.contains(&None) { None } else { Some(true) };
    match f {
        Formula::True => Some(true),
        Formula::False => Some(false),
        Formula::Not(a) => go(a).map(|t| !t),
        Formula::And(v) => every(v.iter().map(go).collect()),
        Formula::Or(v) => every(v.iter().map(|g| go(g).map(|t| !t)).collect()).map(|t| !t),
        Formula::Implies(a, b) => match (go(a), go(b)) {
            (Some(false), _) | (_, Some(true)) => Some(true),
            (Some(true), Some(false)) => Some(false),
            _ => None,
        },
        Formula::Iff(a, b) => Some(go(a)? == go(b)?),
        Formula::Chain(c) => every(c.rels.iter().enumerate().map(|(k, r)| {
            let d = number(&c.exprs[k], at)? - number(&c.exprs[k + 1], at)?;
            let zero = if d.abs() < 1e-9 { true } else if d.abs() > 1e-6 { false } else { return None };
            Some(match r {
                Rel::Eq => zero,
                Rel::Lt => !zero && d < 0.0,
                Rel::Le => zero || d < 0.0,
                Rel::Gt => !zero && d > 0.0,
                Rel::Ge => zero || d > 0.0,
            })
        }).collect()),
        _ => None,
    }
}

/// 頭の同じ向きの四元数の文字に、簡単な値を入れて、決め手の例を探す
fn example(reader: &Reader, f: &Formula, env: &Env) -> Option<(bool, String)> {
    let Formula::Quant { exists, .. } = f else { return None };
    let mut names: Vec<&String> = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists: e, var, range: Some(range), body } = g {
        if e != exists || !whole(range) {
            break;
        }
        names.push(var);
        g = body;
    }
    if names.is_empty() || names.len() > 3 {
        return None;
    }
    // 整数のものの後に、長さ 1 の (3i + 4j)/5 など
    let mut pool: Vec<[f64; 4]> = fresh_trials().into_iter().map(|v| v.map(|c| c as f64)).collect();
    pool.extend([[0.0, 0.6, 0.8, 0.0], [0.0, 0.0, 0.6, 0.8], [0.6, 0.8, 0.0, 0.0]]);
    let mut at = vec![0usize; names.len()];
    loop {
        let mut inner = env.clone();
        for (x, k) in names.iter().zip(&at) {
            inner.push(((*x).clone(), pool[*k].map(n)));
        }
        if let Some(t) = reader.formula(g, &inner).and_then(|f| numeric(&f, &|_| None)) {
            if t == *exists {
                let shown = |v: &[f64; 4]| Algebra::Quaternion.shown(&v.iter().map(|c| Term::rat((c * 5.0).round() as i64, 5)).collect::<Vec<_>>());
                return Some((t, names.iter().zip(&at).map(|(x, k)| format!("{} = {}", crate::expand::screen_name(x), shown(&pool[*k]))).collect::<Vec<_>>().join("、")));
            }
        }
        let mut i = 0;
        loop {
            if i == at.len() {
                return None;
            }
            at[i] += 1;
            if at[i] < pool.len() {
                break;
            }
            at[i] = 0;
            i += 1;
        }
    }
}

/// 虚数単位 i を、文字に（解析器は、i のある集合を複素数の点の組と読む）
fn lettered(text: &str) -> Option<String> {
    let s = crate::generic::Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&crate::parser::Tok::Const(Constant::I)) {
            out += &s.chars(from, s.start(k));
            out += "{uniti}";
            from = s.end(k);
        }
    }
    Some(out + &s.chars(from, s.len()))
}

/// 括弧の外の `=` で分けた、集合どうしの等式
fn set_equality(line: &str) -> Option<(String, String)> {
    let mut depth = 0i32;
    let mut at = None;
    for (k, c) in line.char_indices() {
        match c {
            '(' | '⦃' | '[' | '⟦' => depth += 1,
            ')' | '⦄' | ']' | '⟧' => depth -= 1,
            '=' if depth == 0 => {
                if at.is_some() {
                    return None;
                }
                at = Some(k);
            }
            _ => {}
        }
    }
    let (a, b) = (line[..at?].trim(), line[at? + 1..].trim());
    (a.starts_with('⦃') && a.ends_with('⦄') && b.starts_with('⦃') && b.ends_with('⦄')).then(|| (a.into(), b.into()))
}

/// 四元数の文か（四元数の全体 ℍ を、動く文字か集合の条件に書いてある。複素数の文字の ℍ は上半平面）
fn about(line: &str) -> bool {
    let inside = |head: &str| line.match_indices(head).any(|(at, _)| {
        let before: String = line[..at].chars().rev().take_while(|c| c.is_alphanumeric() || matches!(c, ',' | ' ' | '′')).collect::<Vec<_>>().into_iter().rev().collect();
        let names: Vec<&str> = before.trim().split(',').map(str::trim).filter(|x| !x.is_empty()).collect();
        !names.is_empty() && !names.iter().all(|x| crate::textbook::known_names::complex(x))
    });
    inside(&format!("∈{QUATERNIONS}"))
}

pub(super) fn read(line: &str, page: &Page, notes: &mut Vec<String>) -> Read {
    if !line.contains(QUATERNIONS) || !about(line) || line.contains(" in ") {
        return Ok(None);
    }
    let params = page.sheet.params;
    let done = |kind: String, notes: &mut Vec<String>| {
        notes.push("四元数を成分 4 つの実数の文字に置いて、成分ごとの等式で調べました（i² = j² = k² = ijk = −1。積の順番は変えていません）".into());
        Ok(Some(answer(Answer { kind, latex: String::new() })))
    };
    // 宣言だけの行
    if declaration_names(line).is_some() {
        return Ok(None);
    }
    // {…} は無限集合
    for (word, finite) in [("は無限集合", false), ("は有限集合", true)] {
        let Some(set) = line.strip_suffix(word).map(str::trim).filter(|s| s.starts_with('⦃')) else { continue };
        let Some(set) = lettered(set) else { return Ok(None) };
        let Ok(f) = crate::parser::parse_formula(&format!("u∈{set}"), &[]) else { return Ok(None) };
        let t = || Expr::Var("t".into());
        let below = || bin(BinOp::Add, n(1.0), bin(BinOp::Pow, t(), n(2.0)));
        let circle = (bin(BinOp::Div, bin(BinOp::Sub, n(1.0), bin(BinOp::Pow, t(), n(2.0))), below()), bin(BinOp::Div, bin(BinOp::Mul, n(2.0), t()), below()));
        let families: [(Q, &str); 5] = [
            ([n(0.0), circle.0.clone(), circle.1.clone(), n(0.0)], "cos θ·i + sin θ·j"),
            ([circle.0.clone(), circle.1.clone(), n(0.0), n(0.0)], "cos θ + sin θ·i"),
            (real(t()), "実数 t"),
            ([n(0.0), t(), n(0.0), n(0.0)], "t·i"),
            ([n(1.0), n(0.0), t(), n(0.0)], "1 + t·j"),
        ];
        let reader = Reader { count: std::cell::Cell::new(0) };
        for (q, shown) in families {
            let Some(g) = reader.formula(&f, &vec![("u".into(), q)]) else { return Ok(None) };
            let g = Formula::Quant { exists: false, var: "t".into(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(g) };
            if crate::judge::real_truth(&g, params) == Some(true) {
                let kind = if finite { "成り立たない（偽）" } else { "成り立つ（真）" };
                return done(format!("{kind}。{shown} の形の元が全部入り、これは無限個あります"), notes);
            }
        }
        return Ok(None);
    }
    let text = match set_equality(line) {
        Some((a, b)) => format!("@forall(u∈{QUATERNIONS}) (u∈{a}⇔u∈{b})"),
        None => line.to_string(),
    };
    let Some(text) = lettered(&text) else { return Ok(None) };
    let Ok(f) = crate::parser::parse_formula(&text, &[]) else { return Ok(None) };
    // スライダー・定義のある名前は、ほかの道で
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if free.iter().any(|x| !matches!(x.as_str(), "j" | "k" | "uniti")) {
        return Ok(None);
    }
    let reader = Reader { count: std::cell::Cell::new(0) };
    let env: Env = Vec::new();
    if let Some((truth, shown)) = example(&reader, &f, &env) {
        let shown = if set_equality(line).is_some() { format!("{} は、片方の集合だけに入ります", shown.trim_start_matches("u = ")) } else if truth { format!("例: {shown}") } else { format!("反例: {shown}") };
        return done(format!("{}。{shown}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), notes);
    }
    let Some(g) = reader.formula(&f, &env) else { return Ok(None) };
    // 成分の文字が多い文は、実数の判定が長くかかる
    if quantified(&g) > 6 {
        return Ok(None);
    }
    match numeric(&g, &|_| None).or_else(|| crate::judge::real_truth(&g, params)) {
        Some(true) => done("成り立つ（真）".into(), notes),
        Some(false) => done("成り立たない（偽）".into(), notes),
        None => Ok(None),
    }
}
