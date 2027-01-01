//! 決めていない命題 $P(n)$ の、番号の文: 数学的帰納法 $P(1)\land\forall k\in\mathbb N\,(P(k)\Rightarrow P(k+1))\Rightarrow\forall n\in\mathbb N\,P(n)$。
//!
//! $P$ は「真偽の並び」$P(1),P(2),\dots$。文が、重ならない量化 $\forall k\,\varphi$・$\exists k\,\varphi$（$\varphi$ は $P(k),\dots,P(k+s)$ の論理式）と
//! $P(1)$ のような数の番号の命題でできていれば、どの並びでも成り立つかは有限個で決まる:
//! 反例の並びがあるなら、続いた $s$ 個の真偽が同じ所で切り縮めて、始めの部分と、その後のくり返しがどちらも短い並びにできる
//! （長さ $s$ の窓は $2^s$ 通り。切り縮めても、どの番号でもの条件は残り、どこかで成り立つ条件は 1 つにつき 1 か所だけ残せばよい）。
//! その長さまでの並びを全部調べる。量化が重なる文は読まない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{parse_formula, BinOp, Expr, Formula, SetE};

/// 調べる並びの数の上限
const MOST: usize = 1 << 18;

enum S {
    /// 番号の文字 ＋ ずれ か、数の番号（true）
    At(bool, usize),
    Not(Box<S>),
    And(Vec<S>),
    Or(Vec<S>),
    /// ∃ なら true、始めの番号
    Any(bool, usize, Box<S>),
}

struct Reader {
    shift: usize,
    fixed: usize,
    counts: usize,
}

impl Reader {
    fn read(&mut self, f: &Formula, var: Option<&str>) -> Option<S> {
        let not = |s: S| S::Not(Box::new(s));
        Some(match f {
            // P(E) は floor(E) = 0 と書いてある
            Formula::Chain(c) => {
                let [Expr::Call(Func::Floor, v), Expr::Num(z)] = c.exprs.as_slice() else { return None };
                let small = |v: f64| (v.fract() == 0.0 && (0.0..=6.0).contains(&v)).then_some(v as usize);
                if *z != 0.0 {
                    return None;
                }
                match &v[0] {
                    Expr::Num(k) => {
                        let k = small(*k)?;
                        self.fixed = self.fixed.max(k);
                        S::At(true, k)
                    }
                    Expr::Var(n) if Some(n.as_str()) == var => S::At(false, 0),
                    Expr::Bin(BinOp::Add, n, k) => match (&**n, &**k) {
                        (Expr::Var(n), Expr::Num(k)) if Some(n.as_str()) == var => {
                            let k = small(*k).filter(|k| *k <= 3)?;
                            self.shift = self.shift.max(k);
                            S::At(false, k)
                        }
                        _ => return None,
                    },
                    _ => return None,
                }
            }
            Formula::Not(a) => not(self.read(a, var)?),
            Formula::And(v) => S::And(v.iter().map(|g| self.read(g, var)).collect::<Option<_>>()?),
            Formula::Or(v) => S::Or(v.iter().map(|g| self.read(g, var)).collect::<Option<_>>()?),
            Formula::Implies(a, b) => S::Or(vec![not(self.read(a, var)?), self.read(b, var)?]),
            Formula::Iff(a, b) => {
                let (p, q) = (self.read(a, var)?, self.read(b, var)?);
                let (r, s) = (self.read(a, var)?, self.read(b, var)?);
                S::Or(vec![S::And(vec![p, q]), S::And(vec![not(r), not(s)])])
            }
            Formula::Quant { exists, var: n, range, body } if var.is_none() => {
                let from = match range.as_deref() {
                    None | Some(SetE::Numbers('ℕ')) => 1,
                    Some(SetE::Inter(_, b)) => match &**b {
                        SetE::Interval { lo: Expr::Num(k), hi, lo_open: false, .. } if hi.infinity_sign() == Some(1) && k.fract() == 0.0 && (0.0..=6.0).contains(k) => *k as usize,
                        _ => return None,
                    },
                    _ => return None,
                };
                self.counts += 1;
                self.fixed = self.fixed.max(from);
                S::Any(*exists, from, Box::new(self.read(body, Some(n))?))
            }
            _ => return None,
        })
    }
}

/// 並び `w`（始めの `head` 個の後は、残りのくり返し）での真偽
fn holds(s: &S, w: &[bool], head: usize, at: usize) -> bool {
    let value = |k: usize| if k < w.len() { w[k] } else { w[head + (k - head) % (w.len() - head)] };
    match s {
        S::At(true, k) => value(*k),
        S::At(false, k) => value(at + k),
        S::Not(a) => !holds(a, w, head, at),
        S::And(v) => v.iter().all(|s| holds(s, w, head, at)),
        S::Or(v) => v.iter().any(|s| holds(s, w, head, at)),
        // くり返しの 1 周分まで見れば、全部の番号を見たことになる
        S::Any(true, from, b) => (*from..w.len().max(from + 1) + w.len()).any(|k| holds(b, w, head, k)),
        S::Any(false, from, b) => (*from..w.len().max(from + 1) + w.len()).all(|k| holds(b, w, head, k)),
    }
}

/// 括弧で範囲を示した量化 `∀k (…)` を 1 つの文に: 後ろに続く「⇒」は、量化の外
fn closed(t: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = ["@forall(", "@exists("].iter().filter_map(|w| rest.find(w)).min() {
        let open = k + "@forall".len();
        let end = open + crate::views::set_of_sets::matching(&rest[open..])?;
        let body = &rest[end + 1..];
        let skip = body.len() - body.trim_start().len();
        out += &rest[..k];
        if body.trim_start().starts_with('(') {
            let close = end + 1 + skip + crate::views::set_of_sets::matching(&body[skip..])?;
            out += &format!("({}{})", &rest[k..=end + skip], closed(&rest[end + 1 + skip..=close])?);
            rest = &rest[close + 1..];
        } else {
            out += &rest[k..=end];
            rest = body;
        }
    }
    Some(out + rest)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let squeezed: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if !squeezed.contains("P(") || !squeezed.contains("@forall(") && !squeezed.contains("@exists(") || squeezed.contains(['=', '<', '>', '≤', '≥', '⦃', '{']) {
        return None;
    }
    let given = sheet.params.contains_key("P") || crate::expand::is_defined("P") || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| l.trim_start().starts_with("P("));
    if given {
        return None;
    }
    // P(E) を floor(E) = 0 に
    let t = &closed(t)?;
    let (mut out, mut rest) = (String::new(), t.as_str());
    while let Some(k) = rest.find("P(") {
        let end = k + 1 + crate::views::set_of_sets::matching(&rest[k + 1..])?;
        out += &rest[..k];
        out += &format!("(floor{}=0)", &rest[k + 1..=end]);
        rest = &rest[end + 1..];
    }
    out += rest;
    let f = parse_formula(&out, &[]).ok()?;
    let mut r = Reader { shift: 0, fixed: 0, counts: 0 };
    let s = r.read(&f, None)?;
    if r.counts == 0 {
        return None;
    }
    let window = 1usize << r.shift;
    let (head, turn) = (r.fixed + 1 + (r.counts + 1) * window, window);
    if (1usize << (head + turn)) > MOST {
        return None;
    }
    notes.push("P(n) は、どの命題でもと読みました".into());
    for turn in 1..=turn {
        for code in 0..1usize << (head + turn) {
            let w: Vec<bool> = (0..head + turn).map(|k| code >> k & 1 == 1).collect();
            if !holds(&s, &w, head, 0) {
                let list: Vec<String> = (1..=4).map(|k| format!("P({k}) は{}", if w[k.min(w.len() - 1)] { "真" } else { "偽" })).collect();
                return Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {}、… の命題", list.join("、")), latex: String::new() }));
            }
        }
    }
    Some(answer(Answer { kind: "成り立つ（真）。番号の真偽の並びを、くり返しになるまで全部調べました（数学的帰納法）".into(), latex: String::new() }))
}
