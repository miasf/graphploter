//! 範囲の書いていない、条件だけの添字の組 $\sum_{\substack{i<j\\i+j=6}}ij$・$\sum_{ab=12}a$。
//!
//! 書いた条件だけでは範囲が決まらず、下の端の無い添字を 1 以上の整数とすると有限個に決まるときは、そう読んで、読み方の文を残す
//! （1 つの添字の $\sum_{n\le x}$ と同じ約束）。書いた条件だけで有限個に決まる $\sum_{a^2+b^2=25}$ は、今までどおり負の数も動く。
//! 1 以上としても決まらない $\sum_{i-j=2}$ は、範囲を書くように断る

use super::*;
use crate::parser::{Chain, Formula};

impl Expander<'_> {
    /// [`Expander::enumerate`]。範囲が決まらなければ、下の端の無い添字を 1 以上の整数として
    pub(crate) fn enumerate_open(&mut self, vars: &[String], cond: &Formula) -> Result<Vec<Vec<f64>>, String> {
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
        let from_one = |v: &&String| Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), Expr::Var((*v).clone())], rels: vec![Rel::Le], pos: vec![0, 0] });
        let mut parts = if let Formula::And(v) = cond { v.clone() } else { vec![cond.clone()] };
        parts.extend(open.iter().map(from_one));
        let values = self.enumerate(vars, &Formula::And(parts)).map_err(|_| why)?;
        let names: Vec<String> = open.iter().map(|v| crate::ellipsis::tex_of(&Expr::Var((*v).clone()))).collect();
        crate::ellipsis::record(crate::ellipsis::Reading {
            shape: crate::ellipsis::Shape::Convention,
            latex: format!(r"{}\ \text{{は 1 以上の整数と読みました}}", names.join(",")),
            rewritten: String::new(),
        });
        Ok(values)
    }
}
