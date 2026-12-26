//! 無限個の部分集合から条件で選んだ集まり $D=\{A\subseteq\mathbb Q\mid A\ne\varnothing,\ \dots\}$（文書 34 の NS6 の D）。要素は並べられないので、
//! 条件の木のまま持ち、$L\in D$ を、$A$ に $L$ を入れた条件で決める。偽なら、破れた条件と、そのときの数を言う。
//!
//! 条件の中の、無限個の数を動く ∀・∃ は、大小と所属だけの条件なら正確に決まる（[`range`]・[`super::order`]）

use std::rc::Rc;

use super::super::setmath::Num;
use super::order::{self, Kind};
use super::read::{quoted, Cond, Elem, Env, Node};
use super::value::{Item, Set};
use crate::parser::SetE;

/// 条件で選んだ集まり
#[derive(Debug, Clone)]
pub(crate) struct Chosen {
    /// 部分集合を取る、もとの集合
    pub base: Set,
    pub var: String,
    /// 条件と、その文
    pub(super) conds: Rc<Vec<(String, Cond)>>,
    pub(super) env: Env,
}

/// 所属の答え
pub(super) enum Verdict {
    Yes,
    /// 入らない理由
    No(String),
    /// 決められない理由
    Unsure(String),
}

/// 例の数の文（無理数は、丸めた値と分かるように）
fn sample(i: &Item) -> String {
    match i {
        Item::Point(p) if p.len() == 1 && order::kind(&p[0]) == Some(Kind::Other) => format!("無理数 {}…", i.text()),
        i => i.text(),
    }
}

/// 条件の文を、読みやすい字に
pub(crate) fn shown(text: &str) -> String {
    let mut t = quoted(text);
    for (from, to) in [("@forall(", "∀"), ("@exists(", "∃")] {
        while let Some(k) = t.find(from) {
            let open = k + from.len() - 1;
            let Some(end) = super::matching(&t[open..]).map(|e| open + e) else { break };
            t = format!("{}{to}{}{}", &t[..k], &t[open + 1..end], &t[end + 1..]);
        }
    }
    let t = t.replace("<=", "≤").replace(">=", "≥").replace("^(2)", "²");
    let mut out = String::new();
    for c in t.chars() {
        if "=≠<>≤≥∈∉⊆⇒⇔∧∨".contains(c) && !"∀∃".contains(out.chars().rev().nth(1).unwrap_or(' ')) {
            out = format!("{} {c} ", out.trim_end());
        } else if c != ' ' || !out.ends_with(' ') {
            out.push(c);
        }
    }
    out.trim().to_string()
}

impl Chosen {
    pub fn text(&self) -> String {
        format!("{{{} ⊆ {} ∣ {}}}", self.var, self.base.text(), self.conds.iter().map(|c| shown(&c.0)).collect::<Vec<_>>().join(", "))
    }

    /// `i` が入るか
    pub(super) fn check(&self, i: &Item) -> Verdict {
        let Item::Set(s) = i else { return Verdict::No(format!("{} は集合ではありません", i.text())) };
        match s.within(&self.base) {
            Some(true) => {}
            Some(false) => {
                let why = s.outsider(&self.base).map(|x| format!("（{} が入っていません）", sample(&x))).unwrap_or_default();
                return Verdict::No(format!("{} の部分集合ではありません{why}", self.base.text()));
            }
            None => return Verdict::Unsure(format!("{} の部分集合かどうかを決められません", self.base.text())),
        }
        let mut unsure = None;
        for (text, cond) in self.conds.iter() {
            let mut env = self.env.clone();
            env.push((self.var.clone(), i.clone()));
            match cond.holds(&mut env) {
                Ok(true) => {}
                Ok(false) => {
                    let at = cond.broken(&mut env);
                    let at = if at.is_empty() { String::new() } else { format!("（{} のとき）", at.iter().map(|(n, i)| format!("{n} = {}", sample(i))).collect::<Vec<_>>().join("、")) };
                    return Verdict::No(format!("条件「{}」が成り立ちません{at}", shown(text)));
                }
                // 足し算などのある条件は、文を調べる芯（文書 31）で
                Err(e) => match self.sentence(text, s) {
                    Some(true) => {}
                    Some(false) => return Verdict::No(format!("条件「{}」が成り立ちません", shown(text))),
                    None => {
                        unsure.get_or_insert(format!("条件「{}」: {e}", shown(text)));
                    }
                },
            }
        }
        unsure.map_or(Verdict::Yes, Verdict::Unsure)
    }

    /// 条件の文の `A` に集合を入れた文の真偽
    fn sentence(&self, text: &str, s: &Set) -> Option<bool> {
        if !self.env.is_empty() {
            return None;
        }
        let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
        crate::judge::truth(&crate::judge::put_set(&f, &self.var, &s.set_expr()?), &crate::expand::sliders())
    }
}

/// 無限個の数を動く ∀・∃ の文字に入れてみる数と、それだけでは全部を調べたことにならない理由（大小と所属だけの条件なら None）。
/// 理由があっても、見つけた反例・例は確か
pub(super) fn range(over: &Set, body: &Cond, env: &mut Env) -> Result<(Vec<Item>, Option<String>), String> {
    const HARD: &str = "無限個の数を動く文字の条件が、大小（x < y・x ≤ 3）と所属（x ∈ A）だけの形でないので、全部を調べられません";
    let mut sets = Vec::new();
    let mut marks: Vec<Num> = Vec::new();
    let mut short = None;
    let from = expression(over).ok_or("文字が動く集合の要素が無限個あり、数直線の区間でもないので、全部を調べられません")?;
    sets.push(from.clone());
    if collect(body, env, &mut sets, &mut marks).is_none() {
        short = Some(HARD.to_string());
    }
    // もう選んだ数
    for (_, i) in env.iter() {
        if let Item::Point(p) = i {
            marks.extend(p.iter().cloned());
        }
    }
    let lines = sets.iter().map(order::line).collect::<Option<Vec<_>>>().ok_or("条件の中の集合の端の値を、式から決められません")?;
    lines.iter().for_each(|l| l.marks(&mut marks));
    let marks = order::sorted(marks);
    let gaps = order::gaps(&marks).ok_or(HARD)?;
    // 隙間の中で、整数だけ・整数のほかだけの集合（ℤ・ℚ∖ℤ）は、並び方の種類が無限にある
    for g in &gaps {
        if let Some(n) = &g.whole {
            if lines.iter().any(|l| l.has(n, Kind::Whole) != l.has(&g.ratio, Kind::Ratio)) {
                short.get_or_insert("整数だけを取り出した集合が条件に入っているので、全部を調べられません".into());
            }
        }
    }
    let mut out: Vec<(Num, Kind)> = Vec::new();
    for m in &marks {
        out.push((m.clone(), order::kind(m).ok_or(HARD)?));
    }
    for g in gaps {
        out.extend(g.whole.map(|n| (n, Kind::Whole)));
        out.push((g.ratio, Kind::Ratio));
        out.push((g.other, Kind::Other));
    }
    Ok((out.into_iter().filter(|(n, k)| lines[0].has(n, *k)).map(|(n, _)| Item::Point(vec![n])).collect(), short))
}

/// 数の集合の式
pub(super) fn expression(s: &Set) -> Option<SetE> {
    s.set_expr()
}

/// 条件に出てくる数の集合と、比べる数。大小と所属のほかがあれば None
fn collect(c: &Cond, env: &mut Env, sets: &mut Vec<SetE>, marks: &mut Vec<Num>) -> Option<()> {
    match c {
        Cond::And(v) | Cond::Or(v) => v.iter().try_for_each(|c| collect(c, env, sets, marks)),
        Cond::Not(c) => collect(c, env, sets, marks),
        Cond::Iff(a, b) => {
            collect(a, env, sets, marks)?;
            collect(b, env, sets, marks)
        }
        Cond::Num { order, .. } => {
            marks.extend(order.as_ref()?.iter().cloned());
            Some(())
        }
        Cond::Quant { bind, body, .. } | Cond::One { bind, body } => {
            sets.push(expression(&bind.over.value(env).ok()?)?);
            collect(body, env, sets, marks)
        }
        Cond::Rel(_, a, b) => [a, b].into_iter().try_for_each(|e| {
            let set = |n: &Node, env: &mut Env| expression(&n.value(env).ok()?);
            match e {
                // 今の文字の値か、中の量化の文字（数）
                Elem::Var(n) => match env.iter().rev().find(|x| x.0 == *n).map(|x| x.1.clone()) {
                    Some(Item::Set(s)) => sets.push(expression(&s)?),
                    Some(Item::Point(p)) => marks.extend(p),
                    Some(Item::Tag(_) | Item::Perm(_) | Item::Tuple(_)) => return None,
                    None => {}
                },
                Elem::Const(Item::Set(s)) => sets.push(expression(s)?),
                Elem::Const(Item::Point(p)) => marks.extend(p.iter().cloned()),
                Elem::Set(n) => sets.push(set(n, env)?),
                Elem::Expr(_) | Elem::Tuple(_) | Elem::Perm(_) | Elem::Number(_) | Elem::Const(_) => return None,
            }
            Some(())
        }),
    }
}
