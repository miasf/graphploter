//! 「$f:G\to H$ は準同型」の下の $f(ab)=f(a)f(b)$・$f(a^{-1})=f(a)^{-1}$・$f(e)=e$。
//!
//! 両辺を、$f$ を当てた文字とその逆の並び（自由群の語）に開いて、隣り合う逆どうしを消す。同じ並びなら、どの準同型でも成り立つ。
//! 違えば、自由群の上の恒等写像（自由群は有限の群で近似できるので、有限の群でもよい）で成り立たない。
//! $G$・$H$・元についてのほかの行があれば、真だけを言う

use super::{arrow, name_of, said, tight, Page, Told};
use crate::parser::{BinOp, Constant, Expr, Formula, Rel};

/// 長い累乗は読まない
const LONG: i64 = 40;

/// 文字と、逆かどうか
type Word = Vec<(String, bool)>;

/// 「f:G→H は準同型」の名前
fn declared(line: &str) -> Option<(String, [String; 2])> {
    let (who, word) = said(line)?;
    let (f, x, y) = arrow(who)?;
    let plain = word.trim_end_matches("写像");
    let sides = [name_of(&x)?, name_of(&y)?];
    (plain == "準同型" || plain == "群準同型" || plain == "群の準同型").then_some((f, sides))
}

fn push(w: &mut Word, x: (String, bool)) {
    if w.last().is_some_and(|l| l.0 == x.0 && l.1 != x.1) {
        w.pop();
    } else {
        w.push(x);
    }
}

fn joined(mut a: Word, b: Word) -> Word {
    b.into_iter().for_each(|x| push(&mut a, x));
    a
}

fn inverse(a: Word) -> Word {
    a.into_iter().rev().map(|(n, i)| (n, !i)).collect()
}

fn whole(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() <= LONG as f64 => Some(*v as i64),
        Expr::Neg(a) => whole(a).map(|v| -v),
        _ => None,
    }
}

/// 式を語に。`inside` なら $f$ の引数の中（$G$ の元）、外なら $H$ の元（$f$ の値と単位元だけ）
fn word(e: &Expr, f: &str, inside: bool) -> Option<Word> {
    Some(match e {
        Expr::Const(Constant::E) => Word::new(),
        Expr::Var(n) if inside && n.len() == 1 && n != f && n.starts_with(|c: char| c.is_ascii_lowercase()) => vec![(n.clone(), false)],
        Expr::Apply { name, primes: 0, args } if name == f && !inside => word(args.first().filter(|_| args.len() == 1)?, f, true)?,
        Expr::Bin(BinOp::Mul, a, b) => joined(word(a, f, inside)?, word(b, f, inside)?),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (base, k) = (word(a, f, inside)?, whole(k)?);
            let base = if k < 0 { inverse(base) } else { base };
            (0..k.abs()).fold(Word::new(), |w, _| joined(w, base.clone()))
        }
        _ => return None,
    })
}

pub(super) fn read(own: &str, page: &Page) -> Option<Told> {
    let maps: Vec<(String, [String; 2])> = page.lines.iter().filter_map(|l| declared(l)).collect();
    let t = tight(own);
    if t.contains(['⦃', '⟦', '∈', ';', '\'', '→', 'は', '+', '@']) {
        return None;
    }
    let Formula::Chain(c) = maps.iter().find_map(|(f, _)| crate::parser::parse_formula(own, std::slice::from_ref(f)).ok())? else { return None };
    if c.rels.is_empty() || c.rels.iter().any(|r| *r != Rel::Eq) {
        return None;
    }
    let (f, sides) = maps.iter().find(|(f, _)| c.exprs.iter().any(|e| uses(e, f)))?;
    if page.decided(f) {
        return None;
    }
    let words: Vec<Word> = c.exprs.iter().map(|e| word(e, f, false)).collect::<Option<_>>()?;
    let letters: Vec<&String> = words.iter().flatten().map(|x| &x.0).collect();
    if letters.iter().any(|n| page.decided(n)) {
        return None;
    }
    let shown = crate::expand::screen_name(f);
    let notes = vec![format!("上の行を条件に、どの準同型 {shown} でもと読みました")];
    if words.windows(2).all(|w| w[0] == w[1]) {
        return Some(Told { kind: format!("成り立つ（真）。準同型は積・単位元・逆元を保ちます"), notes });
    }
    // f(a)=e は、核に入るという条件
    let single = |w: &Word| w.len() <= 1;
    if words.iter().all(single) {
        return Some(Told { kind: format!("{shown} と元についての条件です（どの準同型でも成り立つ等式ではありません）"), notes: Vec::new() });
    }
    let others = page.lines.iter().any(|l| declared(l).is_none() && (crate::generic::uses(l, f) || sides.iter().any(|n| crate::generic::uses(l, n)) || letters.iter().any(|n| crate::generic::uses(l, n))) && !l.contains('∈'));
    (!others).then(|| Told { kind: format!("成り立たない（偽）。反例: {} = {} が可換でない群で、{shown} が恒等写像のとき、両辺の元が違うことがあります", sides[0], sides[1]), notes })
}

fn uses(e: &Expr, f: &str) -> bool {
    match e {
        Expr::Apply { name, .. } => name == f,
        Expr::Bin(_, a, b) => uses(a, f) || uses(b, f),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homomorphisms() {
        let params = crate::eval::Params::new();
        let told = |t: &str| read(t, &Page { lines: vec!["f:G→H は準同型"], params: &params }).map_or(String::new(), |t| t.kind);
        for t in ["f(ab)=f(a)f(b)", "f(a^(-1))=f(a)^(-1)", "f(e)=e", "f(aba^(-1))=f(a)f(b)f(a)^(-1)", "f(a^(3))=f(a)^(3)"] {
            assert!(told(t).starts_with("成り立つ（真）"), "{t}: {}", told(t));
        }
        for t in ["f(ab)=f(b)f(a)", "f(ab)=f(a)", "f((ab)^(-1))=f(a)^(-1)f(b)^(-1)"] {
            assert!(told(t).starts_with("成り立たない（偽）"), "{t}: {}", told(t));
        }
        assert!(told("f(a)=e").contains("条件です"));
        for t in ["f(ab)=ab", "f(a+b)=f(a)+f(b)", "y=x"] {
            assert_eq!(told(t), "", "{t}");
        }
    }
}
