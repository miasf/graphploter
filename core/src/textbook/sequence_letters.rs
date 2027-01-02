//! 初項・公差・公比などの文字を決めていない数列の等式: $a_n=a+(n-1)d$ の下の $a_{n+1}-a_n=d$・$\sum_{k=1}^na_k=\frac{n(2a+(n-1)d)}2$、
//! $a_0=P,\ a_{n+1}=(1+r)a_n$ の下の $a_n=P(1+r)^n$、$b_n=a_{n+1}-a_n$ の下の $a_n=a_1+\sum_{k=1}^{n-1}b_k$。
//!
//! 項を、番号 $n$ と $W=r^n$（底ごとに 1 つの文字）の分数式にして比べる。決めていない数列の項 $a_n,a_{n+1},\dots$ は 1 つずつの文字。
//! - $\sum_{k=p}^{n+c}t_k$ のある等式は、$n$ を 1 増やしたときの差と、始めの番号での値で（数学的帰納法）
//! - 漸化式で決めた数列の一般項は、始めの項と、漸化式に入れた式が恒等的に成り立つかで
//! - 違う番号・文字の値があれば反例。ほかの行に文字の条件があるときは、偽とは言わない
//!
//! 文字の無い数列は、今までの道（`discrete/letters.rs`）が答える

use std::cell::RefCell;

use super::chance::poly::{Frac, Poly};
use super::coefficients::constant;
use super::{Read, Sheet};
use crate::derivatives::{answer, answered, Answer};
use crate::exact::num::{as_int, rat_of_literal, Int, Rat};
use crate::parser::{parse, BinOp, Expr};
use crate::views::set_of_sets::split;

type Env<'a> = &'a [(String, Frac)];

fn num(n: i64) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

fn whole(f: &Frac) -> Option<i64> {
    as_int(&(constant(&f.0)? / constant(&f.1)?))?.try_into().ok()
}

/// 番号の付いた名前 `a_(n+1)`・`a_1` の、名前と番号
fn term_of(e: &Expr) -> Option<(String, Expr)> {
    match e {
        Expr::Index { name, index } => Some((name.clone(), (**index).clone())),
        Expr::Var(v) => {
            // a_1 は、1 つの名前 `a1`（か `a_1`）として読まれる
            let at = v.find(|c: char| c.is_ascii_digit()).filter(|at| *at > 0)?;
            let name = v[..at].trim_end_matches('_');
            // 内部の仮の名前 #t0 は、項でない
            name.chars().all(|c| c.is_ascii_alphabetic()).then_some(())?;
            Some((name.to_string(), Expr::Num(v[at..].parse::<u32>().ok()?.into())))
        }
        _ => None,
    }
}

/// 数列の規則
enum Rule {
    /// `a_(n)=…`（番号の文字と式）
    Plain(String, Expr),
    /// 漸化式 `a_(n+1)=…a_(n)…` の両辺と番号の文字、始めの項
    Step { var: String, sides: (Expr, Expr), starts: Vec<(i64, Expr)>, order: i64, low: i64 },
    /// 始めの項の足りない漸化式
    Loose { var: String, sides: (Expr, Expr), order: i64, low: i64 },
}

/// 和 $\sum_{k=lo}^{n+c}$
struct Sum {
    var: String,
    low: i64,
    shift: i64,
    body: Expr,
    env: Vec<(String, Frac)>,
}

struct Reader<'a> {
    sheet: &'a Sheet<'a>,
    rules: &'a [(String, Rule)],
    /// 番号の文字
    n: String,
    /// $W=b^n$ の底
    bases: RefCell<Vec<Frac>>,
    sums: RefCell<Vec<Sum>>,
    depth: std::cell::Cell<u32>,
    /// 漸化式で減らすときの、残す項の始めの番号（$n+c$ の c か、番号そのもの）
    floor: std::cell::Cell<i64>,
}

impl Reader<'_> {
    fn base(&self, b: &Frac) -> String {
        let mut all = self.bases.borrow_mut();
        let k = all.iter().position(|c| c.0 == b.0 && c.1 == b.1).unwrap_or_else(|| {
            all.push(b.clone());
            all.len() - 1
        });
        format!("#w{k}")
    }

    /// $b^{pn+q}$
    fn power(&self, b: &Frac, x: &Frac) -> Option<Frac> {
        let times = |f: &Frac, e: i64| -> Option<Frac> {
            (e.abs() <= 40).then_some(())?;
            let p = f.pow(e.unsigned_abs() as u32)?;
            if e < 0 { num(1).div(&p) } else { Some(p) }
        };
        if let Some(e) = whole(x) {
            return times(b, e);
        }
        let by = Rat::ONE / constant(&x.1)?;
        let parts = super::coefficients::by_degree(&x.0.scale(&by), &self.n);
        let [q, p] = parts.as_slice() else { return None };
        let (q, p) = (whole(&Frac::of(q.clone()))?, whole(&Frac::of(p.clone()))?);
        // 単項式の底は、因子ごとに
        let mut out = times(b, q)?;
        for (side, sign) in [(&b.0, 1), (&b.1, -1)] {
            let single = side.0.iter().next().filter(|_| side.0.len() == 1);
            let factors: Vec<(Frac, i64)> = match single {
                Some((k, c)) => {
                    let mut v: Vec<(Frac, i64)> = k.iter().map(|(n, e)| (Frac::of(Poly::var(n)), i64::from(*e))).collect();
                    v.extend(primes(c)?);
                    v
                }
                None => vec![(Frac::of(side.clone()), 1)],
            };
            for (f, e) in factors {
                let w = Frac::of(Poly::var(&self.base(&f)));
                // (−1)^n の 2 乗は 1
                let minus = f.0 == Poly::num(-Rat::ONE);
                out = out.mul(&times(&w, if minus { (e * p).rem_euclid(2) } else { e * p * sign })?)?;
            }
        }
        Some(out)
    }

    fn read(&self, e: &Expr, env: Env) -> Option<Frac> {
        let go = |e: &Expr| self.read(e, env);
        if let Some((name, index)) = term_of(e) {
            return self.term(&name, &self.read(&index, env)?);
        }
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Var(v) => match env.iter().rev().find(|(n, _)| n == v) {
                Some((_, f)) => f.clone(),
                None => {
                    free(v, self.sheet).then_some(())?;
                    Frac::of(Poly::var(v))
                }
            },
            Expr::Neg(a) => go(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => go(a)?.add(&go(b)?)?,
            Expr::Bin(BinOp::Sub, a, b) => go(a)?.sub(&go(b)?)?,
            Expr::Bin(BinOp::Mul, a, b) => go(a)?.mul(&go(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => go(a)?.div(&go(b)?)?,
            Expr::Bin(BinOp::Pow, a, b) => self.power(&go(a)?, &go(b)?)?,
            Expr::Binder { op, var, args, body } if op == "sum" => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (whole(&go(lo)?)?, go(hi)?);
                if let Some(hi) = whole(&hi) {
                    (hi - lo <= 60).then_some(())?;
                    let mut out = num(0);
                    for k in lo..=hi {
                        let mut at = env.to_vec();
                        at.push((var.clone(), num(k)));
                        out = out.add(&self.read(body, &at)?)?;
                    }
                    return Some(out);
                }
                // 上の端は n+c
                let shift = whole(&hi.sub(&Frac::of(Poly::var(&self.n)))?)?;
                let mut all = self.sums.borrow_mut();
                all.push(Sum { var: var.clone(), low: lo, shift, body: (**body).clone(), env: env.to_vec() });
                Frac::of(Poly::var(&format!("#S{}", all.len() - 1)))
            }
            _ => return None,
        })
    }

    fn term(&self, name: &str, at: &Frac) -> Option<Frac> {
        match self.rules.iter().find(|r| r.0 == name) {
            Some((_, Rule::Plain(var, body))) => {
                (self.depth.get() < 6).then_some(())?;
                self.depth.set(self.depth.get() + 1);
                let out = self.read(body, &[(var.clone(), at.clone())]);
                self.depth.set(self.depth.get() - 1);
                out
            }
            Some((_, Rule::Step { var, sides, order, low, .. } | Rule::Loose { var, sides, order, low })) => self.lowered(name, at, var, sides, *order, *low),
            None => {
                if let Some(k) = whole(at) {
                    return Some(Frac::of(Poly::var(&format!("#a{name}@{k}"))));
                }
                let k = whole(&at.sub(&Frac::of(Poly::var(&self.n)))?)?;
                Some(Frac::of(Poly::var(&format!("#a{name}+{k}"))))
            }
        }
    }
}

impl Reader<'_> {
    /// 漸化式 $a_{n+1}=2a_n+1$ で、始めの `order` 個の項の式に減らした項
    fn lowered(&self, name: &str, at: &Frac, var: &str, sides: &(Expr, Expr), order: i64, low: i64) -> Option<Frac> {
        let (k, text) = match whole(at) {
            Some(k) => (k, format!("#a{name}@{k}")),
            None => {
                let k = whole(&at.sub(&Frac::of(Poly::var(&self.n)))?)?;
                (k, format!("#a{name}+{k}"))
            }
        };
        let above = k - self.floor.get();
        if (0..order).contains(&above) {
            return Some(Frac::of(Poly::var(&text)));
        }
        if !(0..=8).contains(&above) || self.depth.get() > 24 {
            return None;
        }
        // いちばん後の項について解く
        const TOP: &str = "#top";
        let high = low + order;
        let marked = |e: &Expr| e.rewrite(&|x| term_of(x).filter(|(_, i)| offset(i, var) == Some(high)).map(|_| Expr::Var(TOP.into())));
        let env = [(var.to_string(), at.sub(&num(high))?), (TOP.to_string(), Frac::of(Poly::var(TOP)))];
        self.depth.set(self.depth.get() + 1);
        let gap = (|| self.read(&marked(&sides.0), &env)?.sub(&self.read(&marked(&sides.1), &env)?))();
        self.depth.set(self.depth.get() - 1);
        let parts = super::coefficients::by_degree(&gap?.0, TOP);
        let [rest, by] = parts.as_slice() else { return None };
        Frac::of(rest.clone()).neg().div(&Frac::of(by.clone()))
    }
}

/// 整数の比の素因数（負なら −1 も）
fn primes(c: &Rat) -> Option<Vec<(Frac, i64)>> {
    let mut out = Vec::new();
    for (n, sign) in [(c.numerator().clone(), 1i64), (Int::from(c.denominator().clone()), -1)] {
        let mut n: i64 = n.try_into().ok().filter(|n: &i64| n.abs() < 1_000_000)?;
        if n < 0 {
            out.push((num(-1), 1));
            n = -n;
        }
        let mut p = 2;
        while n > 1 {
            while n % p == 0 {
                out.push((num(p), sign));
                n /= p;
            }
            p += 1;
        }
    }
    Some(out)
}

fn free(n: &str, sheet: &Sheet) -> bool {
    let plain = n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic()) && !matches!(n, "x" | "y" | "z" | "e" | "i") || super::given_equations::letter(n);
    // E は番号を 1 増やす演算、D は微分
    plain && !matches!(n, "E" | "D") && !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !(n.starts_with(|c: char| c.is_ascii_uppercase()) && sheet.names(n))
}

fn sides(row: &str) -> Option<(Expr, Expr)> {
    if row.contains(['⇔', '⇒', '∧', '∨', '∈', '<', '>', '≤', '≥', '≠', '⦃', ';', '∣', '\'', '[', '⟦', '∞', '|']) || row.replace("@sum(", "").contains('@') {
        return None;
    }
    let parts = split(row, |c| c == '=');
    let [l, r] = parts.as_slice() else { return None };
    Some((parse(l).ok()?, parse(r).ok()?))
}

/// 式に出る数列の項（名前・番号）
fn terms(e: &Expr) -> Vec<(String, Expr)> {
    let all = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        all.borrow_mut().extend(term_of(x));
        None
    });
    all.into_inner()
}

/// 番号 $n+c$ の c
fn offset(index: &Expr, n: &str) -> Option<i64> {
    let f = super::chance::poly::read(index, &|v| (v == n).then(|| Frac::of(Poly::var(n))))?;
    whole(&f.sub(&Frac::of(Poly::var(n)))?)
}

/// 数列の規則の行を読む
fn rules(lines: &[&str]) -> Vec<(String, Rule)> {
    // 1 行に並べた規則と初項 a_(n+1)=…, a_1=a も
    let read: Vec<(Expr, Expr)> = lines.iter().flat_map(|l| split(l, |c| c == ',')).filter_map(sides).collect();
    let mut out: Vec<(String, Rule)> = Vec::new();
    for (l, r) in &read {
        let all = [terms(l), terms(r)].concat();
        let Some(n) = all.iter().find_map(|(_, i)| {
            let mut v = Vec::new();
            i.collect_vars(&mut v);
            if let [n] = v.as_slice() { Some(n.clone()) } else { None }
        }) else { continue };
        // 一般項
        if let Some((name, Expr::Var(v))) = term_of(l) {
            if !terms(r).iter().any(|t| t.0 == name) && !out.iter().any(|o| o.0 == name) {
                out.push((name, Rule::Plain(v, r.clone())));
                continue;
            }
        }
        // 漸化式: 出てくる数列が 1 つだけか、連立漸化式 a_(n+1)=3a_n+b_n（左辺の項が、いちばん後の番号）
        let name = term_of(l).map_or_else(|| all[0].0.clone(), |t| t.0);
        let several = all.iter().any(|t| t.0 != name);
        let last = || {
            let top = offset(&term_of(l)?.1, &n)?;
            terms(r).iter().all(|t| offset(&t.1, &n).is_some_and(|k| k < top)).then_some(())
        };
        if several && last().is_none() || out.iter().any(|o| o.0 == name) {
            continue;
        }
        let Some(at) = all.iter().map(|t| offset(&t.1, &n)).collect::<Option<Vec<i64>>>() else { continue };
        let (Some(low), Some(high)) = (at.iter().min(), at.iter().max()) else { continue };
        if high == low {
            continue;
        }
        let starts: Vec<(i64, Expr)> = read.iter().filter_map(|(a, b)| {
            let (m, Expr::Num(k)) = term_of(a)? else { return None };
            (m == name && terms(b).is_empty()).then(|| (k as i64, b.clone()))
        }).collect();
        let (var, sides, order, low) = (n, (l.clone(), r.clone()), high - low, *low);
        out.push((name, if !several && starts.len() as i64 == order { Rule::Step { var, sides, starts, order, low } } else { Rule::Loose { var, sides, order, low } }));
    }
    out
}

/// 数の集合でない集合の元 $g\in G$ と書いた文字が、`asked` の中にあるか（積の順を替えられないことがある）
pub(crate) fn elements(lines: &[&str], asked: &dyn Fn(&String) -> bool) -> bool {
    let numbers = |s: &str| matches!(s.trim(), "ℝ" | "ℕ" | "ℤ" | "ℚ" | "ℂ");
    lines.iter().any(|l| l.split_once('∈').is_some_and(|(a, s)| !numbers(s) && !s.contains(['(', '[', '⦃', '∩']) && crate::generic::Scan::new(a).is_some_and(|s| s.names().iter().any(asked))))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains('=') || !t.contains('_') && !t.contains("@sum(") || !sheet.lines.iter().any(|l| l.contains("_(")) {
        return Ok(None);
    }
    Ok(told(t, sheet).filter(|a| !answered(a).is_some_and(|a| a.kind.contains("（偽）")) || !settles(t, sheet)))
}

/// 互いに使う決まりの片方か: $b_n=a_{n-1}+2$ の下の $a_n=b_{n-1}+1$ は、たどると前の番号の自分に戻るので、a を決める行
/// （どの a でも成り立つという主張ではない）。$b_n=a_{n+1}-a_n$ の下の $a_{n+1}=a_n+2b_n$ のように、前の番号に戻らないものは主張のまま
fn settles(t: &str, sheet: &Sheet) -> bool {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let steps: Vec<(String, Vec<(String, Option<i64>)>)> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).chain([t]).filter_map(|l| {
        let (l, r) = sides(l)?;
        let (name, index) = term_of(&l)?;
        let mut v = Vec::new();
        index.collect_vars(&mut v);
        let [n] = v.as_slice() else { return None };
        let top = offset(&index, n)?;
        Some((name, terms(&r).into_iter().filter(|(_, i)| !matches!(i, Expr::Num(_))).map(|(m, i)| (m, offset(&i, n).map(|k| k - top))).collect()))
    }).collect();
    let Some((own, uses)) = sides(t).and_then(|(l, _)| term_of(&l)).zip(steps.last()).filter(|((m, _), (name, _))| m == name).map(|(_, (name, uses))| (name, uses)) else { return false };
    // 上の行が決めている列についての行は、主張
    if steps[..steps.len() - 1].iter().any(|s| s.0 == *own) {
        return false;
    }
    /// 自分に戻ったか。前の番号に戻らない道・番号のずれが分からない道があれば None
    fn back(uses: &[(String, Option<i64>)], at: i64, own: &str, path: &mut Vec<String>, steps: &[(String, Vec<(String, Option<i64>)>)]) -> Option<bool> {
        let mut found = false;
        for (m, by) in uses {
            let at = at + (*by)?;
            if m == own {
                (at < 0).then_some(())?;
                found |= !path.is_empty();
            } else if let Some((_, next)) = steps.iter().find(|s| s.0 == *m).filter(|_| !path.contains(m) && path.len() < 6) {
                path.push(m.clone());
                found |= back(next, at, own, path, steps)?;
                path.pop();
            }
        }
        Some(found)
    }
    back(uses, 0, own, &mut Vec::new(), &steps) == Some(true)
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = sides(t)?;
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let lines: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).collect();
    let rules = rules(&lines);
    let own = [terms(&l), terms(&r)].concat();
    // 和の番号は、主張の番号でない
    let summed = |n: &String| t.replace(' ', "").contains(&format!("@sum({n},"));
    let n = own.iter().find_map(|(_, i)| {
        let mut v = Vec::new();
        i.collect_vars(&mut v);
        if let [n] = v.as_slice() { Some(n.clone()).filter(|n| !summed(n)) } else { None }
    }).filter(|n| matches!(n.as_str(), "n" | "k" | "m" | "j")).or_else(|| (t.contains("@sum(") || !own.is_empty()).then(|| "n".to_string()))?;
    // 使う規則
    let mut names: Vec<String> = own.iter().map(|t| t.0.clone()).collect();
    fn reach(e: &Expr, names: &mut Vec<String>, rules: &[(String, Rule)]) {
        for (m, _) in terms(e) {
            if !names.contains(&m) {
                names.push(m.clone());
                match rules.iter().find(|r| r.0 == m).map(|r| &r.1) {
                    Some(Rule::Plain(_, b)) => reach(b, names, rules),
                    Some(Rule::Loose { sides, .. }) => reach(&sides.1, names, rules),
                    _ => {}
                }
            }
        }
    }
    for m in names.clone() {
        match rules.iter().find(|r| r.0 == m).map(|r| &r.1) {
            Some(Rule::Plain(_, b)) => reach(b, &mut names, &rules),
            Some(Rule::Loose { sides, .. }) => reach(&sides.1, &mut names, &rules),
            _ => {}
        }
    }
    if !names.iter().any(|m| rules.iter().any(|r| r.0 == *m)) {
        return None;
    }
    // 成分を決めた並び u=[1,2,3]・組 p=(2,1)・行列 H は、決めていない数列ではない
    let listed = |b: &str| b.starts_with(['[', '⟦']) || b.starts_with('(') && b.ends_with(')') && split(&b[1..b.len() - 1], |c| c == ',').len() > 1;
    if names.iter().any(|m| sheet.others.iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == m.as_str() && listed(b.trim())))) {
        return None;
    }
    // $X_k\sim U(0,1)$ の和 $S_n$ は、乱数
    if sheet.others.iter().any(|l| l.contains('∼') && names.iter().any(|m| l.split('∼').next().is_some_and(|h| h.trim_start().starts_with(&format!("{m}_"))))) {
        return None;
    }
    // $(E-3)b_n=0$ の E は、番号を 1 つ進める作用素
    let shift = |l: &str| l.starts_with("(E") || l.contains(" E ") || l.contains("(E-") || l.contains("(E+") || l.contains("(E^(");
    if shift(t) && !sheet.params.contains_key("E") && !sheet.others.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| a.trim() == "E")) {
        return None;
    }
    let reader = Reader { sheet, rules: &rules, n: n.clone(), bases: RefCell::new(Vec::new()), sums: RefCell::new(Vec::new()), depth: Default::default(), floor: Default::default() };
    // 決めていない文字が 1 つも無ければ、今までの道で
    let mut letters: Vec<String> = Vec::new();
    let mut gather = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        for m in v {
            let bound = matches!(m.as_str(), "k" | "j" | "l") || m == n;
            if !bound && term_of(&Expr::Var(m.clone())).is_none() && free(&m, sheet) && !letters.contains(&m) {
                letters.push(m);
            }
        }
    };
    gather(&l);
    gather(&r);
    for m in &names {
        match rules.iter().find(|r| r.0 == *m) {
            Some((_, Rule::Plain(_, b))) => gather(b),
            Some((_, Rule::Step { sides, starts, .. })) => {
                gather(&sides.0);
                gather(&sides.1);
                starts.iter().for_each(|s| gather(&s.1));
            }
            Some((_, Rule::Loose { sides, .. })) => {
                gather(&sides.0);
                gather(&sides.1);
            }
            None => {}
        }
    }
    let open = names.iter().any(|m| rules.iter().all(|r| r.0 != *m));
    // 決めていない数列の、項の等式は、今までの道（`discrete/any_sequence.rs`）が答える。数列を決める形の行 a_n=… だけ
    let stepped = names.iter().any(|m| rules.iter().any(|r| r.0 == *m && matches!(r.1, Rule::Step { .. } | Rule::Loose { .. })));
    if letters.is_empty() && !stepped && (!open || term_of(&l).is_none()) {
        return None;
    }
    // ほかの行の条件（b²=ac など）に文字があれば、偽とは言わない
    let parts: Vec<&str> = lines.iter().flat_map(|l| split(l, |c| c == ',')).collect();
    let used = |l: &&str| sides(l).is_some_and(|(a, b)| [&a, &b].iter().any(|e| terms(e).iter().any(|t| names.contains(&t.0))));
    let conditioned = parts.iter().any(|l| !used(l) && l.contains(['=', '<', '>', '≤', '≥', '∈']) && crate::generic::Scan::new(l).is_some_and(|s| s.names().iter().any(|m| letters.contains(m))));
    // $g,a\in G$ の文字は、積の順を替えられないことがある
    if elements(&lines, &|m| letters.contains(m) || names.contains(m)) {
        return None;
    }
    let at = |k: Option<i64>, more: i64| vec![(n.clone(), match k {
        Some(k) => num(k),
        None => Frac(Poly::var(&n).add(&Poly::num(Rat::from(more))), Poly::num(Rat::ONE)),
    })];

    // 漸化式で決めた数列の一般項
    let recursive = own.iter().find_map(|t| rules.iter().find(|r| r.0 == t.0 && matches!(r.1, Rule::Step { .. })));
    let closing = |name: &str| terms(&r).is_empty() && matches!(term_of(&l), Some((m, Expr::Var(v))) if m == name && v == n);
    let recursive = recursive.filter(|(name, _)| closing(name));
    // 文字の無い数列の一般項は、今までの道（`discrete/letters.rs`。分母が 0 になる番号・違う数列の文も出す）
    if recursive.is_some() && letters.is_empty() {
        return None;
    }
    if recursive.is_none() && stepped {
        // $a_{n+1}+1=2(a_n+1)$: 漸化式で項を減らして比べる
        if t.contains("@sum(") {
            return None;
        }
        let low = own.iter().filter_map(|(_, i)| offset(i, &n)).min()?;
        let gap = |env: &[(String, Frac)]| -> Option<Frac> { reader.read(&l, env)?.sub(&reader.read(&r, env)?) };
        for floor in low - 2..=low {
            reader.floor.set(floor);
            if gap(&at(None, 0)).is_some_and(|d| d.0.is_zero()) {
                return Some(said(&letters, "漸化式で番号の大きい項を小さい項の式に直すと、両辺が同じ式"));
            }
        }
        // 始めの項の決まらない数列だけ、始めの項を選んで反例に。数列を決める形の行 a_(n+1)=… と、ほかの条件のある数列では言わない
        let named = |l: &str, m: &str| l.contains(&format!("{m}_(")) || l.contains(&format!("{m}_")) || sides(l).is_some_and(|(a, b)| [terms(&a), terms(&b)].concat().iter().any(|t| t.0 == m));
        let single = names.iter().all(|m| match rules.iter().find(|r| r.0 == *m).map(|r| &r.1) {
            Some(Rule::Plain(..)) => true,
            Some(Rule::Loose { .. }) => parts.iter().filter(|p| named(p, m) && !sides(p).is_some_and(|(a, _)| term_of(&a).is_some_and(|t| t.0 != *m && names.contains(&t.0)))).count() == 1,
            _ => false,
        });
        // スライダー a1=1 になった始めの項
        let begun = names.iter().any(|m| sheet.params.keys().any(|k| k.strip_prefix(m.as_str()).is_some_and(|r| !r.trim_start_matches('_').is_empty() && r.trim_start_matches('_').chars().all(|c| c.is_ascii_digit()))));
        if conditioned || open || !single || begun || term_of(&l).is_some() {
            return None;
        }
        return (2..=5).find_map(|k| {
            let floor = k + low;
            (floor >= 1).then_some(())?;
            reader.floor.set(floor);
            let d = gap(&at(Some(k), 0)).filter(|d| !d.0.is_zero())?;
            chosen(&d, &letters, &format!("{n} = {k}"))
        });
    }
    if let Some((_, Rule::Step { var, sides, starts, order, low })) = recursive {
        let closed = |x: &Frac| reader.read(&r, &[(n.clone(), x.clone())]);
        for (k, b) in starts {
            let d = closed(&num(*k))?.sub(&reader.read(b, &[])?)?;
            if !d.0.is_zero() {
                return if conditioned { None } else { wrong(&d, &letters, &format!("{n} = {k}")) };
            }
        }
        // 漸化式に入れる
        let placed = |x: &Frac| -> Option<Frac> {
            let opened = |e: &Expr| -> Option<Frac> {
                // 項を `@項` の文字に置いてから
                let list = RefCell::new(Vec::new());
                let plain = e.rewrite(&|y| {
                    let (_, i) = term_of(y)?;
                    let mut v = list.borrow_mut();
                    v.push(i);
                    Some(Expr::Var(format!("#t{}", v.len() - 1)))
                });
                let mut env = vec![(var.clone(), x.clone())];
                for (k, i) in list.into_inner().iter().enumerate() {
                    let at = reader.read(i, &[(var.clone(), x.clone())])?;
                    env.push((format!("#t{k}"), closed(&at)?));
                }
                reader.read(&plain, &env)
            };
            opened(&sides.0)?.sub(&opened(&sides.1)?)
        };
        let first = starts.iter().map(|s| s.0).min()? - low;
        if (0..*order).any(|k| !starts.iter().any(|s| s.0 == first + low + k)) {
            return None;
        }
        if placed(&Frac::of(Poly::var(&n)))?.0.is_zero() {
            return Some(said(&letters, "始めの項と、漸化式に入れた式が等しい（数学的帰納法）"));
        }
        if conditioned {
            return None;
        }
        return (first..first + 4).find_map(|k| placed(&num(k)).filter(|d| !d.0.is_zero()).and_then(|d| wrong(&d, &letters, &format!("{n} = {}", k + low + order))));
    }

    // 一般項の等式
    let gap = |env: &[(String, Frac)]| -> Option<Frac> { reader.read(&l, env)?.sub(&reader.read(&r, env)?) };
    let whole_gap = gap(&at(None, 0))?;
    let sums = reader.sums.take();
    if sums.is_empty() {
        if whole_gap.0.is_zero() {
            return Some(said(&letters, "一般項を入れて計算した両辺が、同じ式"));
        }
        if conditioned {
            return None;
        }
        if open {
            return (2..=4).find_map(|k| gap(&at(Some(k), 0)).and_then(|d| unlike(&d, &letters, &format!("{n} = {k}"))));
        }
        return (1..=4).find_map(|k| gap(&at(Some(k), 0)).filter(|d| !d.0.is_zero()).and_then(|d| wrong(&d, &letters, &format!("{n} = {k}"))));
    }
    // 上の端の番号が 1 増えると、次の項が増える
    let first = sums.iter().map(|s| s.low - 1 - s.shift).max()?.max(1);
    let steps = || -> Option<bool> {
        // 始め
        if !gap(&at(Some(first), 0))?.0.is_zero() {
            return Some(false);
        }
        reader.sums.take();
        let coefficient = |k: usize| -> Option<Frac> {
            let parts = super::coefficients::by_degree(&whole_gap.0, &format!("#S{k}"));
            let [_, c] = parts.as_slice() else { return None };
            Some(Frac(c.clone(), whole_gap.1.clone()))
        };
        // 差 D(n)=Σ c_k(n) S_k(n)+rest(n)。$S_k(n+1)=S_k(n)+t_k$ を入れた D(n+1) が、D(n) から出るか
        let next = {
            let next = gap(&at(None, 1))?;
            let later = reader.sums.take();
            if later.len() != sums.len() {
                return None;
            }
            let mut p = next.0.clone();
            for (k, s) in sums.iter().enumerate() {
                let mut env = s.env.clone();
                env.push((s.var.clone(), Frac::of(Poly::var(&n).add(&Poly::num(Rat::from(s.shift + 1))))));
                let t = reader.read(&s.body, &env)?;
                if !reader.sums.take().is_empty() {
                    return None;
                }
                // 分母ごと入れる
                let parts = super::coefficients::by_degree(&p, &format!("#S{k}"));
                p = match parts.as_slice() {
                    [_] => p,
                    [a, b] => a.add(&b.mul(&Poly::var(&format!("#S{k}")))?).mul(&t.1)?.add(&b.mul(&t.0)?),
                    _ => return None,
                };
            }
            p
        };
        // D(n)=0 を 1 つ目の和について解いて、D(n+1) に入れる
        let c = coefficient(0)?;
        let rest = super::coefficients::by_degree(&whole_gap.0, "#S0")[0].clone();
        let parts = super::coefficients::by_degree(&next, "#S0");
        let done = match parts.as_slice() {
            [a] => a.clone(),
            [a, b] => a.mul(&c.0)?.sub(&b.mul(&rest)?),
            _ => return None,
        };
        Some(done.is_zero())
    };
    if steps() == Some(true) {
        return Some(said(&letters, "番号を 1 増やしたときの差と、始めの番号での値が等しい（数学的帰納法）"));
    }
    if conditioned {
        return None;
    }
    if open {
        return (first..first + 3).find_map(|k| gap(&at(Some(k), 0)).and_then(|d| unlike(&d, &letters, &format!("{n} = {k}"))));
    }
    (first..first + 4).find_map(|k| gap(&at(Some(k), 0)).filter(|d| !d.0.is_zero()).and_then(|d| wrong(&d, &letters, &format!("{n} = {k}"))))
}

fn said(letters: &[String], why: &str) -> String {
    let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let what = if list.is_empty() { "どの数列でも".to_string() } else { format!("両辺が決まるどの {list} でも") };
    answer(Answer { kind: format!("成り立つ（真）。どの番号でも、{what}（{why}）"), latex: String::new() })
}

/// 決めていない数列に $k^2$ を入れた反例
fn unlike(d: &Frac, letters: &[String], at: &str) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    let value = |n: &str| -> Option<Rat> {
        match n.strip_prefix("#a") {
            Some(t) => t.split_once('@')?.1.parse::<i64>().ok().map(|k| Rat::from(k * k)),
            None => letters.iter().position(|m| m == n).map(|k| Rat::from(k as i64 + 2)),
        }
    };
    for n in d.letters() {
        if let Some((m, _)) = n.strip_prefix("#a").and_then(|t| t.split_once('@')) {
            if !names.iter().any(|x| x == m) {
                names.push(m.to_string());
            }
        }
    }
    let v = d.eval(&value).filter(|v| *v != Rat::ZERO)?;
    let shown: Vec<String> = names.iter().map(|m| format!("{}_k = k²", crate::expand::screen_name(m))).chain(std::iter::once(at.to_string())).chain(letters.iter().filter_map(|n| value(n).map(|v| format!("{} = {v}", crate::expand::screen_name(n))))).collect();
    let v = if v < Rat::ZERO { format!("−{}", -v) } else { v.to_string() };
    Some(answer(Answer { kind: format!("一般には成り立たない（偽）。反例: {} のとき、左辺 − 右辺 = {v}", shown.join("、")), latex: String::new() }))
}

/// 始めの項と文字の値を選んだ反例
fn chosen(d: &Frac, letters: &[String], at: &str) -> Option<String> {
    let free = d.letters();
    (1..=3).find_map(|s| {
        let value = |n: &str| free.iter().position(|m| m == n).map(|k| Rat::from(k as i64 + s));
        let v = d.eval(&value).filter(|v| *v != Rat::ZERO)?;
        let shown = |n: &String| match n.strip_prefix("#a").and_then(|t| t.split_once('@')) {
            Some((m, k)) => format!("{}_{k}", crate::expand::screen_name(m)),
            None => crate::expand::screen_name(n),
        };
        let used: Vec<String> = free.iter().filter(|n| n.starts_with("#a") || letters.contains(n)).filter_map(|n| value(n).map(|v| format!("{} = {v}", shown(n)))).collect();
        let v = if v < Rat::ZERO { format!("−{}", -v) } else { v.to_string() };
        Some(answer(Answer { kind: format!("一般には成り立たない（偽）。反例: {} のとき、左辺 − 右辺 = {v}", std::iter::once(at.to_string()).chain(used).collect::<Vec<_>>().join("、")), latex: String::new() }))
    })
}

/// 差が 0 でない文字の値
fn wrong(d: &Frac, letters: &[String], at: &str) -> Option<String> {
    const TRY: [i64; 6] = [1, 2, 3, 5, 7, 4];
    (0..TRY.len()).find_map(|s| {
        let value = |n: &str| letters.iter().position(|m| m == n).map(|k| Rat::from(TRY[(k + s) % TRY.len()]));
        let v = d.eval(&value).filter(|v| *v != Rat::ZERO)?;
        let used: Vec<String> = letters.iter().filter_map(|n| value(n).map(|v| format!("{} = {v}", crate::expand::screen_name(n)))).collect();
        let v = if v < Rat::ZERO { format!("−{}", -v) } else { v.to_string() };
        Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {} のとき、左辺 − 右辺 = {v}", std::iter::once(at.to_string()).chain(used).collect::<Vec<_>>().join("、")), latex: String::new() }))
    })
}
