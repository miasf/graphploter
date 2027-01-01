//! 括弧の中に縦に 2 つ並べた $\binom12$: 二項係数か、列ベクトルか。
//!
//! 数だけの組で、次のどれかなら列ベクトル。ほかは二項係数のまま
//! - 行列に掛けている $A\binom12$・$\begin{pmatrix}2&0\\0&3\end{pmatrix}\binom11$（相手の辺も）
//! - 名前 $v=\binom12$ を、大きさ $|v|$・内積 $v\cdot w$・行列の積に使っている
//! - $v=\binom34$ と名前を決める行で、上の数が小さい
//! - 内積 $\binom12\cdot\binom34$・1 次の等式 $2\binom13=\binom26$ で、上の数が下の数より小さい組がある（二項係数なら 0）

use super::{constant, replaced, Kind, Page};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 二項係数の場所: 始まり・終わりの次・上・下
fn places(s: &Scan) -> Vec<(usize, usize, String, String)> {
    (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Func(Func::NCr)) && s.tok(k + 1) == Some(&Tok::LParen)).filter_map(|k| {
        let e = s.close(k + 1)?;
        let a = s.arguments(k + 1, e);
        let [x, y] = a.as_slice() else { return None };
        Some((k, e + 1, x.clone(), y.clone()))
    }).collect()
}

fn column(s: &Scan, at: &[(usize, usize, String, String)]) -> String {
    replaced(s, &at.iter().map(|(a, b, x, y)| (*a, *b, format!("⟦{x};{y}⟧"))).collect::<Vec<_>>())
}

/// 数だけの組か・上が小さい組があるか
fn numeric(at: &[(usize, usize, String, String)]) -> bool {
    at.iter().all(|(.., x, y)| constant(x).is_some() && constant(y).is_some())
}

fn small(at: &[(usize, usize, String, String)]) -> bool {
    at.iter().any(|(.., x, y)| constant(x).zip(constant(y)).is_some_and(|(x, y)| x < y))
}

pub(super) fn read(p: &mut Page) {
    if !p.lines.iter().any(|l| l.contains("nCr")) && !p.row.contains("nCr") {
        return;
    }
    let named = vectors(p);
    let Some(s) = Scan::new(&p.row) else { return };
    let at = places(&s);
    if at.is_empty() || !numeric(&at) {
        if named {
            p.note("縦に並べた括弧は、列ベクトルと読みました（二項係数ではありません）");
        }
        return;
    }
    let matrix = |k: usize| match s.tok(k) {
        Some(Tok::RMat) => true,
        Some(Tok::Var(v)) => p.kind(v) == Some(Kind::Matrix),
        _ => false,
    };
    let applied = at.iter().any(|(a, ..)| *a > 0 && matrix(a - 1));
    let dotted = at.windows(2).any(|w| w[0].1 + 1 == w[1].0 && s.tok(w[0].1) == Some(&Tok::Star));
    // v=\binom34 は、二項係数なら 0 なので、ベクトルを決める行
    let defines = matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && at.len() == 1 && at[0].0 == 2 && at[0].1 == s.len_tokens();
    if applied || named || small(&at) && (dotted || defines || sums(&s, &at)) {
        let now = column(&s, &at);
        p.put(now);
        p.note("縦に並べた括弧は、列ベクトルと読みました（二項係数ではありません）");
    }
}

/// 両辺が「数 × 組」の和の等式か
fn sums(s: &Scan, at: &[(usize, usize, String, String)]) -> bool {
    let n = s.len_tokens();
    let Some(e) = s.find_outside(|t| *t == Tok::Rel(Rel::Eq)) else { return false };
    let mut starts = vec![0, e + 1];
    starts.extend((0..n).filter(|&k| matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) && s.around(k).is_empty() && k > 0 && k != e + 1).map(|k| k + 1));
    starts.sort_unstable();
    starts.iter().enumerate().all(|(j, &a)| {
        let b = starts.get(j + 1).map_or(n, |b| b - 1);
        let inside: Vec<_> = at.iter().filter(|(x, y, ..)| *x >= a && *y <= b).collect();
        let [(x, y, ..)] = inside.as_slice() else { return false };
        *y == b && (a..*x).all(|k| matches!(s.tok(k), Some(Tok::Num(_) | Tok::Minus | Tok::Star | Tok::LParen | Tok::RParen | Tok::Slash)))
    })
}

/// $v=\binom12$ の名前を、大きさ・内積・行列の積に使っている行なら、決めた行を列ベクトルに
fn vectors(p: &mut Page) -> bool {
    let Some(s) = Scan::new(&p.row) else { return false };
    let defined: Vec<(usize, String)> = p.lines.iter().enumerate().filter(|(k, _)| Some(*k) != p.own).filter_map(|(k, l)| {
        let d = Scan::new(l)?;
        let Tok::Var(v) = d.tok(0)? else { return None };
        let at = places(&d);
        (d.tok(1) == Some(&Tok::Rel(Rel::Eq)) && !at.is_empty() && numeric(&at) && at.first().is_some_and(|a| a.0 == 2 && a.1 == d.len_tokens())).then(|| (k, v.clone()))
    }).collect();
    let is = |t: Option<&Tok>| matches!(t, Some(Tok::Var(v)) if defined.iter().any(|d| d.1 == *v));
    let used = defined.iter().any(|(_, v)| s.uses(v).any(|k| {
        let measured = k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Func(Func::Abs) | Tok::Op(_)));
        let dotted = s.tok(k + 1) == Some(&Tok::Star) && is(s.tok(k + 2));
        let applied = k > 0 && match s.tok(k - 1) {
            Some(Tok::RMat) => true,
            Some(Tok::Var(m)) => p.kind(m) == Some(Kind::Matrix),
            _ => false,
        };
        measured || dotted || applied
    }));
    // 矢印・太字の名前 \vec a=\binom12 と、上の数が小さい v=\binom34 は、いつもベクトル
    let arrow = defined.iter().any(|(k, v)| s.uses(v).next().is_some() && (v.starts_with("vec_") || Scan::new(&p.lines[*k]).is_some_and(|d| small(&places(&d)))));
    if !used && !arrow {
        return false;
    }
    for (k, v) in defined {
        if let Some(t) = Scan::new(&p.lines[k]).map(|d| column(&d, &places(&d))) {
            p.lines[k] = t;
        }
        p.used.push(v);
    }
    true
}
