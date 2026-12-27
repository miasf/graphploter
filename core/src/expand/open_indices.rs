//! 範囲の書いていない、条件だけの添字の組 $\sum_{\substack{i<j\\i+j=6}}ij$・$\sum_{ab=12}a$。
//!
//! 書いた条件だけで有限個に決まる $\sum_{a^2+b^2=25}$ は、負の数も動く。決まらないときは、下の端の無い添字を 1 以上の整数とし、
//! それで有限個に決まり、**0 から始めても同じ値**のときだけ、読み方の文を残して答える（$\sum_{i+j=6}ij$ は $0\cdot6=0$ なので同じ。
//! $\sum_{ab=12}$ は 0 が条件を満たさない）。0 から始めると値の変わる $\sum_{i+j=n}\binom ni$ と、1 以上としても決まらない
//! $\sum_{i-j=2}$ は、範囲を書くように断る

use super::*;
use crate::parser::{Chain, Formula};

impl Expander<'_> {
    /// [`Expander::enumerate`]。範囲が決まらなければ、下の端の無い添字を 1 以上の整数として。`body` は和（`sum`）か積の中身
    pub(crate) fn enumerate_open(&mut self, vars: &[String], cond: &Formula, body: &Expr, sum: bool) -> Result<Vec<Vec<f64>>, String> {
        let why = match self.enumerate(vars, cond) {
            Err(e) if vars.len() > 1 && e.starts_with("Σ・Π の添字") => e,
            r => return r,
        };
        let open: Vec<&String> = vars.iter().filter(|v| !written_domain(cond, v)).collect();
        if open.is_empty() {
            return Err(why);
        }
        // 条件の中の、決めていない文字（スライダーを足せば決まる）
        let mut used = Vec::new();
        cond.collect_vars(&mut used);
        if let Some(n) = used.iter().find(|n| !vars.contains(n) && !self.params.contains_key(*n) && !is_defined(n)) {
            return Err(format!("変数 '{n}' はここでは使えません（パラメータとして定義してください）"));
        }
        let zero = !open.iter().all(|v| self.never_zero(v, vars, cond));
        let mut from = |start: f64| {
            let low = open.iter().map(|v| Formula::Chain(Chain { exprs: vec![Expr::Num(start), Expr::Var((*v).clone())], rels: vec![Rel::Le], pos: vec![0, 0] }));
            let parts = if let Formula::And(v) = cond { v.clone() } else { vec![cond.clone()] };
            self.enumerate(vars, &Formula::And(parts.into_iter().chain(low).collect()))
        };
        let Ok(values) = from(1.0) else { return Err(why) };
        let mut same = true;
        if zero {
            let more = from(0.0).map_err(|_| why.clone())?;
            let idle = if sum { 0.0 } else { 1.0 };
            for extra in more.iter().filter(|t| !values.contains(t)) {
                same = false;
                let at = body.substitute(&|n: &str| vars.iter().position(|v| v == n).map(|k| Expr::Num(extra[k])));
                let v = isolated(|| self.scalar(&at)).ok().and_then(|e| self.constant_value(&e));
                if !v.is_some_and(|v| v.re == idle && v.im == 0.0) {
                    return Err(format!("{why}（0 から始めるか 1 から始めるかで、値が変わります）"));
                }
            }
        }
        let names: Vec<String> = open.iter().map(|v| crate::ellipsis::tex_of(&Expr::Var((*v).clone()))).collect();
        crate::ellipsis::record(crate::ellipsis::Reading {
            shape: crate::ellipsis::Shape::Convention,
            latex: format!(r"{}\ \text{{は 1 以上の整数と読みました{}}}", names.join(","), if same { "" } else { "（0 から始めても同じ値）" }),
            rewritten: String::new(),
        });
        Ok(values)
    }

    /// 添字 `v` が 0 だと、条件の等式の 1 つが、ほかの添字が何でも成り立たないか（$ab=12$ の $a=0$）
    fn never_zero(&mut self, v: &str, vars: &[String], cond: &Formula) -> bool {
        let defs = current_defs();
        let parts = if let Formula::And(v) = cond { v.as_slice() } else { std::slice::from_ref(cond) };
        parts.iter().any(|p| {
            let Formula::Chain(c) = p else { return false };
            let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return false };
            let gap = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone())).substitute(&|n: &str| (n == v).then_some(Expr::Num(0.0)));
            let t = crate::exact::convert::Converter::new(&defs, self.params).with_letters(vars, vars, &gap);
            t.is_ok_and(|t| crate::exact::commands::expand(&t).as_rat().is_some_and(|q| !q.is_zero()))
        })
    }
}
