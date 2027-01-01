//! 上の行を条件にした、番号つきの項の文: $a_n=ar^{n-1}$・$r\ne1$ の下の $\sum_{k=1}^na_k=\frac{a(1-r^n)}{1-r}$、
//! $a_{n+1}=pa_n+q$・$\alpha=p\alpha+q$ の下の $a_{n+1}-\alpha=p(a_n-\alpha)$。
//!
//! 番号の文字は「どの番号でも」、残りの文字は「どの実数でも」とし、文字でつながる条件の行を「ならば」の左に置く。
//! 数列を決める行 $a_{n+1}=\dots$ はそのまま定義として使い、条件にはしない。項の漸化式が文字の残る式のときは、左辺の項にその右辺を入れる
//! （この行の左辺が $a_{n+1}$ を使うときだけ）

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::body::written;
use crate::parser::{parse_formula, BinOp, Expr, Formula, Rel};
use crate::views::set_of_sets::split;

fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "e" | "i") || ["alpha", "beta", "gamma", "lambda", "mu", "theta", "omega"].contains(&n)
}

fn free(f: &Formula) -> Vec<String> {
    let mut v = Vec::new();
    f.collect_vars(&mut v);
    v.sort();
    v.dedup();
    v
}

/// 番号の入った名前と、番号の文字
fn terms(f: &Formula) -> (Vec<(String, Expr)>, Vec<String>) {
    let all = std::cell::RefCell::new((Vec::new(), Vec::new()));
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            if let Expr::Index { name, index } = x {
                let mut all = all.borrow_mut();
                all.0.push((name.clone(), (**index).clone()));
                index.collect_vars(&mut all.1);
            }
            None
        });
        None
    });
    let mut all = all.into_inner();
    all.1.sort();
    all.1.dedup();
    all
}

/// 1 階の漸化式の行 $a_{n+1}=g(a_n,n)$ の、名前・番号の文字・右辺
fn step(line: &str) -> Option<(String, String, Expr)> {
    let Formula::Chain(c) = parse_formula(line, &[]).ok()? else { return None };
    let ([Expr::Index { name, index }, rhs], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let Expr::Bin(BinOp::Add, n, one) = &**index else { return None };
    let (Expr::Var(n), Expr::Num(one)) = (&**n, &**one) else { return None };
    (*one == 1.0).then(|| (name.clone(), n.clone(), rhs.clone()))
}

/// 項 $a_{k+c}$（$c\ge1$）に漸化式の右辺を、$a_k$ になるまで入れた式
fn back(e: &Expr, name: &str, n: &str, rhs: &Expr, depth: usize) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Index { name: m, index } if m == name && depth > 0 => match &**index {
            Expr::Bin(BinOp::Add, k, c) if matches!((&**k, &**c), (Expr::Var(_), Expr::Num(c)) if *c >= 1.0 && *c <= 6.0 && c.fract() == 0.0) => {
                let Expr::Num(c) = **c else { return None };
                let at = if c == 1.0 { (**k).clone() } else { Expr::Bin(BinOp::Add, k.clone(), Box::new(Expr::Num(c - 1.0))) };
                // 右辺の a_n を a_{k+c−1} に、残りの n を k + c − 1 に
                let next = rhs.rewrite(&|y| match y {
                    Expr::Index { name: m, index } if m == name && matches!(&**index, Expr::Var(v) if v == n) => Some(Expr::Index { name: m.clone(), index: Box::new(at.clone()) }),
                    _ => None,
                });
                let next = next.rewrite(&|y| match y {
                    Expr::Index { .. } => Some(y.clone()),
                    Expr::Var(v) if v == n => Some(at.clone()),
                    _ => None,
                });
                Some(back(&next, name, n, rhs, depth - 1))
            }
            _ => None,
        },
        _ => None,
    })
}

/// 漸化式の行 `a_(n+1)=…` で決めた数列の項を、番号の小さい項に戻した式（[`crate::discrete::lettered_terms`]）
pub(crate) fn lowered(e: &Expr, name: &str, n: &str, shift: i64, rhs: &Expr) -> Expr {
    if shift == 1 { back(e, name, n, rhs, 6) } else { e.clone() }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let out = told(line.trim(), sheet, notes);
    Ok(crate::derivatives::elsewhere::settled(out, &[super::recurrence_claims::read, super::sequence_letters::read], line, sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !row.contains("_(") || !row.contains('=') || row.contains(['⦃', '⟦', ';', '∈', '…', '\'', '∞', '⇒']) || row.contains("@lim") {
        return None;
    }
    // 行列・極限などの命令のある行は、ほかの道
    if row.split('@').skip(1).any(|w| !w.starts_with("sum(") && !w.starts_with("prod(")) {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == row).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != row && !l.is_empty()).collect();
    if above.is_empty() {
        return None;
    }
    let f = parse_formula(row, &[]).ok()?;
    let (used, mut numbers) = terms(&f);
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n);
    // 項の名前は、どれも上の行で決めてある
    let head = |n: &str| above.iter().any(|l| l.strip_prefix(n).is_some_and(|r| r.starts_with("_(") && r.contains('=')));
    if used.is_empty() || !used.iter().all(|(n, _)| head(n)) {
        return None;
    }
    // 集合の列 V_0=∅・V_{n+1}=𝒫(V_n) の項は、数ではない
    if above.iter().any(|l| l.contains(['∅', '⦃', '∪', '∩']) || l.contains("{cal_P}")) {
        return None;
    }
    // 項だけの左辺 S_n=… は、定義の書き直しの道（discrete/lettered_terms.rs）
    if matches!(&f, Formula::Chain(c) if matches!(&c.exprs[0], Expr::Index { .. })) {
        return None;
    }
    numbers.retain(|n| !decided(n));
    // 番号が数だけの項の式・座標を使う漸化式 z_{n+1}=z_n^2+x+iy の下の |z_20|=2 は、図になる行
    if numbers.is_empty() || above.iter().filter_map(|l| step(l)).any(|(_, _, rhs)| ["x", "y", "z"].iter().any(|v| rhs.uses_var(v))) {
        return None;
    }
    let mut claim = f.clone();
    let (mut opened, mut lettered) = (false, false);
    for l in &above {
        let Some((name, n, rhs)) = step(l) else { continue };
        // 右辺に値の決まっていない文字のある漸化式だけを、入れて消す
        let mut v = Vec::new();
        rhs.collect_vars(&mut v);
        lettered |= v.iter().any(|m| *m != n && !decided(m));
        claim = claim.rewrite_exprs(&|e| Some(back(e, &name, &n, &rhs, 6)));
        opened = true;
    }
    // 入れた後の、決まらない項 a_n は、どの値でもよい 1 つの文字
    let mut names: Vec<(String, Expr, String)> = Vec::new();
    if opened {
        for (name, index) in terms(&claim).0 {
            if !names.iter().any(|(m, i, _)| *m == name && *i == index) {
                names.push((name.clone(), index, format!("{name}ʺ{}", names.len())));
            }
        }
        claim = claim.rewrite_exprs(&|e| Some(e.rewrite(&|x| {
            let Expr::Index { name, index } = x else { return None };
            names.iter().find(|(m, i, _)| m == name && *i == **index).map(|(_, _, t)| Expr::Var(t.clone()))
        })));
    }
    // 条件が無くても恒等式なら、それで真
    if opened {
        use crate::textbook::chance::poly::{read as fraction, Frac, Poly};
        let same = |c: &crate::parser::Chain| {
            let all: Option<Vec<Frac>> = c.exprs.iter().map(|e| fraction(e, &|n| (!sheet.params.contains_key(n)).then(|| Frac::of(Poly::var(n))))).collect();
            c.rels.iter().all(|r| *r == Rel::Eq) && all.is_some_and(|v| v.windows(2).all(|w| w[0].same(&w[1]) == Some(true)))
        };
        if matches!(&claim, Formula::Chain(c) if same(c)) {
            notes.push("上の行の漸化式を左辺に入れると、両辺が同じ式になります".into());
            return Some(answer(Answer { kind: "成り立つ（真）。どの番号でも".into(), latex: String::new() }));
        }
        if !lettered {
            return None;
        }
    }
    let mut letters: Vec<String> = free(&claim).into_iter().filter(|n| !decided(n)).collect();
    // 文字でつながる条件の行
    let rows: Vec<Formula> = above.iter().filter(|l| !l.contains("_(") && !l.contains(['@', '⦃', '⟦', '∈', ';'])).flat_map(|l| split(l, |c| c == ',')).filter_map(|l| parse_formula(l.trim(), &[]).ok()).filter(|g| match g {
        // 名前を決める行 n = 2・m = (a + b)/2 は、条件ではない
        Formula::Chain(c) => !matches!(c.exprs.as_slice(), [Expr::Var(n), e] if c.rels == [Rel::Eq] && !e.uses_var(n)),
        g => matches!(g, Formula::Ne(..)),
    }).collect();
    let mut given: Vec<Formula> = Vec::new();
    let mut left: Vec<&Formula> = rows.iter().collect();
    while let Some(k) = left.iter().position(|g| free(g).iter().any(|n| letters.contains(n))) {
        let g = left.remove(k);
        letters.extend(free(g).into_iter().filter(|n| !decided(n)));
        given.push(g.clone());
    }
    letters.sort();
    letters.dedup();
    if given.is_empty() && !opened || !letters.iter().all(|n| letter(n) || n.contains('ʺ')) || letters.len() > 7 {
        return None;
    }
    let whole = |n: &String| numbers.contains(n) || matches!(n.as_str(), "k" | "l" | "m" | "n");
    if opened {
        // 式の計算だけの文。1 次の条件 α = pα + q などは、判定の道が消す
        let body = given.into_iter().reduce(|a, b| Formula::And(vec![a, b])).map_or(claim.clone(), |g| Formula::Implies(Box::new(g), Box::new(claim.clone())));
        let all = letters.iter().rev().fold(body, |b, n| Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(crate::parser::SetE::Numbers(if whole(n) { 'ℕ' } else { 'ℝ' }))), body: Box::new(b) });
        notes.push("上の行の漸化式を左辺に入れ、残りの行を条件にしました".into());
        let (truth, _) = crate::expand::isolated(|| crate::judge::known(&all, sheet.params))?;
        // 決めた初項から出る a_n の値は 1 つずつなので、「どの値でも」の偽は、この行の偽とは限らない
        return Some(answer(Answer { kind: if truth { "成り立つ（真）。どの番号でも".into() } else { "真か偽か、この方法では決められません".into() }, latex: String::new() }));
    }
    let conditions: Vec<String> = above.iter().filter(|l| !l.contains("_(") && !l.contains(['@', '⦃', '⟦', '∈', ';'])).flat_map(|l| split(l, |c| c == ',')).filter(|l| parse_formula(l, &[]).is_ok_and(|g| given.contains(&g))).map(|l| format!("({l})")).collect();
    let heads: String = letters.iter().map(|n| format!("@forall({}∈{}) ", written(n), if whole(n) { "ℕ" } else { "ℝ" })).collect();
    notes.push("上の行を条件にし、どの番号・どの実数でもと読みました".into());
    Some(format!("{heads}({}⇒({row}))", conditions.join("∧")))
}
