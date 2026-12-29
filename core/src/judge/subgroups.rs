//! 1 次式が $c\mathbb Z$・$\mathbb Q$ に入るという条件どうしの「ならば」を、実数を動く文字のまま決める。
//!
//! $\forall x,y\in\mathbb R\ (x-y\in\mathbb Z\Rightarrow y-x\in\mathbb Z)$・$x-y\in\mathbb Z\land y-z\in\mathbb Z\Rightarrow x-z\in\mathbb Z$ など、
//! $\mathbb R/\mathbb Z$・$\mathbb R/\mathbb Q$ の関係が同値関係であることの文。
//!
//! 前提の 1 次式 $L_1,\dots,L_k$ が 1 次独立なら、その値の組は（$\mathbb Z$・$\mathbb Q$ の元のうち）どれにもなれる。結論 $M$ は、$L$ の張る空間に無ければ
//! どの実数にもなれるので偽。あれば $M=\sum\lambda_iL_i+r$ と 1 通りに書けて、$\lambda$ と $r$ だけで真偽が決まる。独立でなければ、定数の無い $\mathbb Z$ の条件だけを、格子の双対で決める（[`dual`]）

use super::Params;
use crate::exact::num::{Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 1 次式の係数（文字の順）と、最後に定数
type Line = Vec<Rat>;

struct Place<'a> {
    vars: Vec<String>,
    params: &'a Params,
}

fn number(e: &Expr, params: &Params) -> Option<Rat> {
    let (p, q) = super::residues::exact(e, params)?;
    let int = |v: i128| i64::try_from(v).ok().map(|v| Rat::from(Int::from(v)));
    Some(int(p)? / int(q).filter(|q| *q != Rat::from(Int::from(0)))?)
}

impl Place<'_> {
    fn line(&self, e: &Expr) -> Option<Line> {
        let zero = || vec![Rat::from(Int::from(0)); self.vars.len() + 1];
        let constant = |l: &Line| l[..self.vars.len()].iter().all(|c| *c == Rat::from(Int::from(0))).then(|| l[self.vars.len()].clone());
        let scaled = |l: Line, by: &Rat| l.into_iter().map(|c| c * by.clone()).collect::<Line>();
        Some(match e {
            Expr::Var(v) if self.vars.contains(v) => {
                let mut l = zero();
                l[self.vars.iter().position(|w| w == v)?] = Rat::from(Int::from(1));
                l
            }
            Expr::Neg(a) => scaled(self.line(a)?, &Rat::from(Int::from(-1))),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.line(a)?, self.line(b)?);
                match op {
                    BinOp::Add => a.into_iter().zip(b).map(|(x, y)| x + y).collect(),
                    BinOp::Sub => a.into_iter().zip(b).map(|(x, y)| x - y).collect(),
                    BinOp::Mul => match (constant(&a), constant(&b)) {
                        (Some(c), _) => scaled(b, &c),
                        (_, Some(c)) => scaled(a, &c),
                        _ => return None,
                    },
                    BinOp::Div => {
                        let c = constant(&b).filter(|c| *c != Rat::from(Int::from(0)))?;
                        scaled(a, &(Rat::from(Int::from(1)) / c))
                    }
                    BinOp::Pow => {
                        let mut l = zero();
                        (constant(&a)?, constant(&b)?);
                        l[self.vars.len()] = number(e, self.params)?;
                        l
                    }
                }
            }
            e => {
                let mut l = zero();
                l[self.vars.len()] = number(e, self.params)?;
                l
            }
        })
    }

    /// 条件が「1 次式が ℤ・ℚ に入る」の「かつ」なら、その並び（ℚ なら true）
    fn members(&self, f: &Formula, out: &mut Vec<(Line, bool)>) -> Option<()> {
        match f {
            Formula::True => {}
            Formula::And(v) => v.iter().try_for_each(|g| self.members(g, out))?,
            Formula::In(e, SetE::Numbers(c @ ('ℤ' | 'ℚ'))) if !matches!(e, Expr::Tuple(_)) => out.push((self.line(e)?, *c == 'ℚ')),
            Formula::In(p, s) => {
                let cond = crate::logic::member(p, s, &crate::expand::set_def).ok()?;
                if cond == *f {
                    return None;
                }
                self.members(&cond, out)?;
            }
            // x mod c = 0 は x/c ∈ ℤ
            Formula::Chain(c) => {
                let ([Expr::Call(Func::Mod, a), zero], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
                let [x, by] = a.as_slice() else { return None };
                if *zero != Expr::Num(0.0) || number(by, self.params)? == Rat::from(Int::from(0)) {
                    return None;
                }
                out.push((self.line(&Expr::Bin(BinOp::Div, Box::new(x.clone()), Box::new(by.clone())))?, false));
            }
            // ∃k∈ℤ x − y = ck
            Formula::Quant { exists: true, var, range: Some(range), body } if matches!(**range, SetE::Numbers('ℤ' | 'ℚ')) => {
                let Formula::Chain(c) = &**body else { return None };
                let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
                let coefs = crate::expand::polynomial_coefficients(&crate::diff::sub(a.clone(), b.clone()), var)?;
                let [rest, by] = coefs.as_slice() else { return None };
                if number(by, self.params)? == Rat::from(Int::from(0)) {
                    return None;
                }
                out.push((self.line(&Expr::Bin(BinOp::Div, Box::new(rest.clone()), Box::new(by.clone())))?, **range == SetE::Numbers('ℚ')));
            }
            _ => return None,
        }
        Some(())
    }

    fn holds(&self, f: &Formula, given: &[(Line, bool)]) -> Option<bool> {
        match f {
            Formula::Implies(a, b) => {
                let mut given = given.to_vec();
                self.members(a, &mut given)?;
                self.holds(b, &given)
            }
            Formula::Iff(a, b) => {
                let one = |a: &Formula, b: &Formula| self.holds(&Formula::Implies(Box::new(a.clone()), Box::new(b.clone())), given);
                match (one(a, b), one(b, a)) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                }
            }
            f => {
                let mut wanted = Vec::new();
                self.members(f, &mut wanted)?;
                let all: Vec<Option<bool>> = wanted.iter().map(|w| follows(given, w)).collect();
                if all.contains(&Some(false)) { Some(false) } else { all.iter().all(Option::is_some).then_some(true) }
            }
        }
    }
}

/// 前提 `given` から、結論 `want` が出るか
fn follows(given: &[(Line, bool)], want: &(Line, bool)) -> Option<bool> {
    independent(given, want).or_else(|| dual(given, want))
}

/// どれも定数の無い ℤ の条件なら、1 次独立でなくてもよい: 係数の並びの整数の 1 次結合の全体を Λ とすると、
/// $\{x\mid\forall\lambda\in\Lambda\ \lambda\cdot x\in\mathbb Z\}$ の上で $M$ が整数になるのは、$M\in\Lambda$ のときに限る（双対の双対は元の格子）
fn dual(given: &[(Line, bool)], want: &(Line, bool)) -> Option<bool> {
    let zero = Rat::from(Int::from(0));
    let n = want.0.len() - 1;
    if want.1 || given.iter().any(|g| g.1 || g.0[n] != zero) {
        return None;
    }
    let minus = |a: &mut [Rat], b: &[Rat], c: &Rat| a.iter_mut().zip(b).for_each(|(x, y)| *x = x.clone() - y.clone() * c.clone());
    let mut rows: Vec<Line> = given.iter().map(|g| g.0[..n].to_vec()).collect();
    let mut m = want.0[..n].to_vec();
    let mut from = 0;
    for col in 0..n {
        // 互除法で、この列の 0 でない行を 1 つに
        loop {
            let live: Vec<usize> = (from..rows.len()).filter(|r| rows[*r][col] != zero).collect();
            let Some(least) = live.iter().copied().min_by(|a, b| size(&rows[*a][col]).cmp(&size(&rows[*b][col]))) else { break };
            if live.len() == 1 {
                rows.swap(from, least);
                let c = m[col].clone() / rows[from][col].clone();
                if crate::exact::num::as_int(&c).is_none() {
                    return Some(false);
                }
                let base = rows[from].clone();
                minus(&mut m, &base, &c);
                from += 1;
                break;
            }
            let base = rows[least].clone();
            for r in live.into_iter().filter(|r| *r != least) {
                let c = Rat::from((rows[r][col].clone() / base[col].clone()).floor());
                minus(&mut rows[r], &base, &c);
            }
        }
        if m[col] != zero {
            return Some(false);
        }
    }
    Some(crate::exact::num::as_int(&want.0[n]).is_some())
}

fn size(r: &Rat) -> Rat {
    if *r < Rat::from(Int::from(0)) { Rat::from(Int::from(0)) - r.clone() } else { r.clone() }
}

/// 1 次独立な前提のとき
fn independent(given: &[(Line, bool)], want: &(Line, bool)) -> Option<bool> {
    let zero = Rat::from(Int::from(0));
    let n = want.0.len() - 1;
    let k = given.len();
    // 行 = 文字、列 = λ と右辺
    let mut m: Vec<Vec<Rat>> = (0..n).map(|v| given.iter().map(|g| g.0[v].clone()).chain([want.0[v].clone()]).collect()).collect();
    let mut row = 0;
    for col in 0..k {
        // 係数が 0 の列が残れば、前提は 1 次独立でない
        let p = (row..n).find(|r| m[*r][col] != zero)?;
        m.swap(row, p);
        let by = m[row][col].clone();
        m[row].iter_mut().for_each(|x| *x = x.clone() / by.clone());
        for r in 0..n {
            if r != row && m[r][col] != zero {
                let c = m[r][col].clone();
                for j in 0..=k {
                    let d = m[row][j].clone() * c.clone();
                    m[r][j] = m[r][j].clone() - d;
                }
            }
        }
        row += 1;
    }
    if m[row..].iter().any(|r| r[k] != zero) {
        return Some(false);
    }
    if want.1 {
        return Some(true);
    }
    let rest = given.iter().zip(&m).fold(want.0[n].clone(), |r, (g, l)| r - g.0[n].clone() * l[k].clone());
    let whole = |r: &Rat| crate::exact::num::as_int(r).is_some();
    Some(whole(&rest) && given.iter().zip(&m).all(|(g, l)| if g.1 { l[k] == zero } else { whole(&l[k]) }))
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let (mut at, mut vars, mut ranges, mut natural) = (f, Vec::new(), Vec::new(), false);
    while let Formula::Quant { exists: false, var, range, body } = at {
        match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => {}
            Some(SetE::Numbers(c @ ('ℤ' | 'ℕ' | 'ℚ'))) => {
                natural |= *c == 'ℕ';
                ranges.push((var.clone(), *c == 'ℚ'));
            }
            _ => return None,
        }
        if vars.contains(var) {
            return None;
        }
        vars.push(var.clone());
        at = body;
    }
    if vars.is_empty() {
        return None;
    }
    let place = Place { vars, params };
    let given = ranges.iter().map(|(v, q)| Some((place.line(&Expr::Var(v.clone()))?, *q))).collect::<Option<Vec<_>>>()?;
    // ℕ を ℤ と読んで真なら真。偽は、負の数だけの反例かもしれない
    place.holds(at, &given).filter(|t| *t || !natural)
}
