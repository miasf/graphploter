//! 番号の決まっていない式の行 $\Gamma^k_{ij}$・$R_{ij}$・$\nabla_iV^j$: 0 でない成分を全部並べる。番号が 2 つなら、行列の形でも。

use fieldnum::trees::CollectTree as _;
use super::{is_op, label, slots_to, split, var, Eval, R};
use crate::derivatives::{answer, show, Answer};
use crate::exact::boolean::name_latex;
use crate::expand::screen_name;
use crate::generic::Scan;

/// 式の下の文に並べる成分の数（右下の式には全部出す）
const SHOWN: usize = 12;

impl Eval<'_> {
    /// 字句 a..b の、番号ごとの値の一覧
    pub(super) fn table(&self, s: &Scan, a: usize, b: usize, free: &[String]) -> R<String> {
        let size = self.chart.n();
        // 行に出てくる順（Γ^k_{ij} なら k, i, j）
        let mut order: Vec<String> = Vec::new();
        for k in a..b {
            if let Some(l) = label(s, k).filter(|l| free.contains(l) && !order.contains(l)) {
                order.push(l);
            }
        }
        order.extend(free.iter().filter(|l| !order.contains(l)).cloned().collect::<Vec<_>>());
        let mut found: Vec<(String, String, String)> = Vec::new();
        let mut cells: Vec<String> = Vec::new();
        for at in self.all(order.len()) {
            *self.index.borrow_mut() = order.iter().cloned().zip(at.iter().copied()).collect_tree();
            let v = self.side(s, a, b)?;
            if !v.is_scalar() {
                return Err("添字の式の項は、成分（数）にしてください".into());
            }
            let t = self.best(&v.c[0]);
            if t.has_division_by_zero() {
                return Err("0 で割る形になるので、値がありません".into());
            }
            let latex = self.tex(&t);
            if !t.is_zero() {
                let (plain, tex) = self.component_name(s, a, b, &order, &at);
                let words = show::words(&latex).unwrap_or_else(|| "…".into());
                found.push((format!("{plain} = {words}"), format!("{tex}={latex}"), latex.clone()));
            }
            cells.push(latex);
        }
        self.index.borrow_mut().clear();
        let total = size.pow(order.len() as u32);
        if found.is_empty() {
            return Ok(answer(Answer { kind: format!("{total} 個の成分が、すべて 0"), latex: "0".into() }));
        }
        let shown: Vec<String> = found.iter().take(SHOWN).map(|f| f.0.clone()).collect();
        let more = if found.len() > SHOWN { format!("、…（0 でない成分は {} 個。右下の式にすべて表示）", found.len()) } else { String::new() };
        let rest = if found.len() < total { "。ほかの成分は 0" } else { "" };
        let kind = format!("{total} 個の成分: {}{more}{rest}", shown.join("、"));
        let latex = if order.len() == 2 {
            format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", cells.chunks(size).map(|r| r.join("&")).collect::<Vec<_>>().join(r"\\"))
        } else {
            found.iter().map(|f| f.1.clone()).collect::<Vec<_>>().join(r",\ ")
        };
        Ok(answer(Answer { kind, latex }))
    }

    /// 成分の名前: 1 つの量（∇ がいくつ付いていてもよい）なら Γ^r_{θθ}、ほかの式は番号の値
    fn component_name(&self, s: &Scan, a: usize, b: usize, order: &[String], at: &[usize]) -> (String, String) {
        let names = self.new_names().unwrap_or(&self.chart.names);
        let put = |l: &str| order.iter().position(|o| o == l).map(|k| at[k]).or_else(|| self.number(l).ok()).map(|k| names[k].clone()).unwrap_or_else(|| l.to_string());
        let (mut plain, mut tex) = (String::new(), String::new());
        let mut k = a;
        while is_op(s, k, "bdiff") && s.close(k + 1) == Some(k + 3) {
            let Some(l) = label(s, k + 2) else { break };
            let l = put(&l);
            plain.push_str(&format!("∇_{}", screen_name(&l)));
            tex.push_str(&format!(r"\nabla_{{{}}}", name_latex(&l)));
            k += 4;
        }
        if let Some((base, digits)) = var(s, k).map(split) {
            let (slots, end) = slots_to(s, k + 1, digits);
            if end == b && !slots.is_empty() {
                let list = |up: bool| slots.iter().filter(|x| x.1 == up).map(|x| put(&x.0)).collect::<Vec<_>>();
                let (up, down) = (list(true), list(false));
                let join = |v: &[String]| v.iter().map(|n| screen_name(n)).collect::<String>();
                let brace = |v: &[String]| if join(v).chars().count() == 1 { join(v) } else { format!("{{{}}}", join(v)) };
                plain.push_str(&match super::changes::plain_name(base).unwrap_or(base) {
                    "Gamma" => "Γ".to_string(),
                    n => screen_name(n),
                });
                if super::changes::plain_name(base).is_some() {
                    plain.push('\u{303}');
                }
                tex.push_str(&match super::changes::plain_name(base) {
                    Some(n) => format!(r"\tilde{{{}}}", name_latex(n)),
                    None if matches!(base, "Ric" | "Riem") => format!(r"\operatorname{{{base}}}"),
                    None => name_latex(base),
                });
                for (mark, v) in [('^', &up), ('_', &down)] {
                    if !v.is_empty() {
                        plain.push_str(&format!("{mark}{}", brace(v)));
                        tex.push_str(&format!("{mark}{{{}}}", v.iter().map(|n| name_latex(n)).collect::<Vec<_>>().join(" ")));
                    }
                }
                return (plain, tex);
            }
        }
        let pairs = |f: &dyn Fn(&str) -> String| order.iter().zip(at).map(|(l, i)| format!("{} = {}", f(l), f(&names[*i]))).collect::<Vec<_>>().join(", ");
        (format!("({})", pairs(&|n| screen_name(n))), format!("({})", pairs(&|n| name_latex(n))))
    }
}
