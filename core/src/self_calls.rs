//! 右辺に自分自身が残る定義（$F_k(x)=F_{k-1}(x)+k$・$f(x)=f(x-1)+1$・$f=g+1,\ g=f-1$）の守り。
//!
//! 名前を式に置き換える段は、どれも「置き換えるたびに名前が減る」ことを当てにしている。右辺に自分が残る定義では減らないので、
//! 終わらないか、深さの上限まで 2 倍・3 倍に増える。段ごとに回数を数えるのでなく、**開き始める前に**、たどって自分に戻る名前を
//! ここで見つけて開かない（自分に戻らない名前だけなら、置き換えは名前の数より深くならないので、必ず終わる）。
//!
//! - 引数のある関数・引数の無い名前・番号の付いた列・番号と引数の両方を取る関数の列の、どの定義の行も読む
//! - 引数の文字は名前に数えない（$f(x)=x^2$ と $x=f(1)$ は、自分に戻らない）
//! - 同じ名前の行が 2 つあれば、上の行が決める行（下の行は主張 $f(x)=2f(\frac x2)$・$g_x(y)=g_y(x)$ のことがある）。偶数番と奇数番のように、
//!   番号の一部だけを決める行 $a_{2n}=\dots$ は、全部読む

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};

/// 行が決める名前・番号の一部だけを決めるか・右辺で使う名前
fn read(line: &str) -> Option<(String, bool, Vec<String>)> {
    // 自分を使う行は、名前が 2 回出てくる
    let s = Scan::new(line.trim())?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let mut k = 1;
    let mut own = Vec::new();
    let mut partial = false;
    if s.tok(1) == Some(&Tok::Sub) {
        k = s.close(2).map_or(3, |e| e + 1);
        // a_{-1}=0 は、始めの値の行
        if !(2..k).any(|j| matches!(s.tok(j), Some(Tok::Var(_) | Tok::Const(_)))) {
            return None;
        }
        // 番号が文字 1 つか、そのずれなら、その行だけで全部の番号が決まる
        partial = (2..k).any(|j| matches!((s.tok(j), s.tok(j + 1)), (Some(Tok::Num(_)), Some(Tok::Var(_) | Tok::LParen))));
    }
    if s.tok(k) == Some(&Tok::LParen) {
        let end = s.close(k)?;
        // g_x(y+z)=…・ρ(X^T)=… は、主張
        if !(k + 1..end).all(|j| matches!(s.tok(j), Some(Tok::Var(_) | Tok::Comma | Tok::Const(_) | Tok::Num(_) | Tok::Plus | Tok::Minus))) || s.tok(1) == Some(&Tok::Sub) && !(k + 1..end).all(|j| matches!(s.tok(j), Some(Tok::Var(_) | Tok::Comma))) {
            return None;
        }
        own.extend((k + 1..end).filter_map(|j| if let Some(Tok::Var(v)) = s.tok(j) { Some(v.clone()) } else { None }));
        // f(0)=1 は、始めの値の行
        if own.is_empty() {
            return None;
        }
        k = end + 1;
    }
    if s.tok(k) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let used = (k + 1..s.len_tokens()).filter_map(|j| if let Some(Tok::Var(v)) = s.tok(j) { Some(v) } else { None }).filter(|v| !own.contains(v)).cloned().collect();
    Some((name.clone(), partial, used))
}

/// 定義をたどると自分自身に戻る名前の全部
pub(crate) fn names<'a>(lines: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
    let mut uses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, partial, used) in lines.into_iter().filter(|l| l.contains('=')).filter_map(|l| read(l)) {
        if partial {
            uses.entry(name).or_default().extend(used);
        } else {
            uses.entry(name).or_insert(used);
        }
    }
    returning(&uses)
}

/// 「名前 → 右辺で使う名前」の表で、たどると自分に戻る名前の全部
pub(crate) fn returning(uses: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    uses.keys().filter(|n| returns(n, uses)).cloned().collect()
}

/// 式の中の、呼び出した名前・引数の無い名前（集合・数列の番号の付いた名前は除く）
pub(crate) fn called(e: &Expr) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Apply { name, .. } | Expr::Prime { name, .. } | Expr::Var(name) = x {
            out.borrow_mut().push(name.clone());
        }
        None
    });
    out.into_inner()
}

/// 式の中の、番号の付いた名前 $a_{n-1}$
pub(crate) fn indexed(e: &Expr) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Index { name, .. } = x {
            out.borrow_mut().push(name.clone());
        }
        None
    });
    out.into_inner()
}

/// `name` から定義をたどって、`name` に戻るか
fn returns(name: &str, uses: &BTreeMap<String, Vec<String>>) -> bool {
    let (mut seen, mut left) = (BTreeSet::new(), vec![name]);
    while let Some(at) = left.pop() {
        for next in uses.get(at).into_iter().flatten() {
            if next == name {
                return true;
            }
            if seen.insert(next.as_str()) {
                left.push(next);
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(lines: &[&str]) -> Vec<String> {
        names(&lines.iter().map(|l| l.to_string()).collect::<Vec<_>>()).into_iter().collect()
    }

    #[test]
    fn finds_what_returns_to_itself() {
        assert_eq!(found(&["f(x)=f(x-1)+1", "g(x)=x+1"]), ["f"]);
        assert_eq!(found(&["f(x)=g(x)+1", "g(x)=f(x)-1", "h(x)=f(x)"]), ["f", "g"]);
        assert_eq!(found(&["f(0)=1", "f(n)=g(n-1)", "g(n)=f(n-1)+1"]), ["f", "g"]);
        assert_eq!(found(&["a_(n+1)=2a_(n)+1"]), ["a"]);
        assert_eq!(found(&["a_(-1)=0", "a_(n)=a_(n-1)+1"]), ["a"]);
        assert_eq!(found(&["F_(k)(x)=F_(k-1)(x)+k"]), ["F"]);
        assert_eq!(found(&["{phi}=1+((1)/({phi}))"]), ["phi"]);
        // 引数の文字と、同じ頭の下の行（主張）
        assert!(found(&["f(x)=x^(2)", "x=f(1)"]).is_empty());
        assert!(found(&["f(x)=3x", "f(x)=2f(x/2)"]).is_empty());
        assert!(found(&["g_(a)(x)=x+a", "h(x)=g_(2)(x)"]).is_empty());
        assert!(found(&["g_(x)(y)=x+y", "g_(x)(y)=g_(y)(x)", "g_(x)(y+z)=g_(x)(y)+g_(x)(z)"]).is_empty());
        assert!(found(&["{rho}_(P)(X^(T))={rho}_(P)(X)^(T)", "{rho}_(P)(X)=PXP^(T)"]).is_empty());
        assert_eq!(found(&["a_(2n)=n", "a_(2n+1)=a_(2n)+a_(n)"]), ["a"]);
    }
}
