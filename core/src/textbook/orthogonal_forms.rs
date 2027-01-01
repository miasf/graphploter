//! 直交行列での対角化の文: $\exists Q\in O(2)\ Q^\top AQ=\operatorname{diag}(6,1)$・$\exists Q\in O(3)\ A=QDQ^\top$（A と右辺は成分が有理数の行列）。
//!
//! 実対称行列 A・B について、$Q^\top AQ=B$ となる直交行列 Q があることと、固有多項式が等しいことは同じ（スペクトル定理）。
//! A が対称なら $Q^\top AQ$ も対称なので、片方だけが対称なら無い。どちらも対称でなければ、固有多項式が違うときだけ「無い」と答える。
//! SO(n) でも同じ（固有ベクトル 1 つの符号を変えれば、行列式を 1 にできる）

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::parse;
use crate::textbook::chance::poly::{read as fraction, Frac};
use crate::views::set_of_sets::{bare, split};

type Mat = Vec<Vec<Rat>>;

fn number(t: &str) -> Option<Rat> {
    fraction(&parse(t).ok()?, &|_| None::<Frac>)?.eval(&|_| None)
}

/// 行列の値: 成分を書いた行列・`diag`・その行列の名前
fn matrix(t: &str, sheet: &Sheet, depth: usize) -> Option<Mat> {
    let t = bare(t.trim());
    if let Some(inner) = t.strip_prefix('⟦').and_then(|r| r.strip_suffix('⟧')) {
        let rows: Mat = split(inner, |c| c == ';').iter().map(|r| split(r.trim_start_matches(';'), |c| c == ',').iter().map(|x| number(x.trim_start_matches(','))).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?;
        let n = rows.len();
        return rows.iter().all(|r| r.len() == n).then_some(rows);
    }
    if let Some(inner) = t.strip_prefix("{diag}").or_else(|| t.strip_prefix("@diag")) {
        let inner = inner.trim().strip_prefix('(')?.strip_suffix(')')?;
        let d: Vec<Rat> = split(inner, |c| c == ',').iter().map(|x| number(x.trim_start_matches(','))).collect::<Option<_>>()?;
        return Some((0..d.len()).map(|i| (0..d.len()).map(|j| if i == j { d[i].clone() } else { Rat::ZERO }).collect()).collect());
    }
    if depth > 3 || t.len() != 1 {
        return None;
    }
    let line = sheet.lines.iter().find(|l| crate::generic::left_name(l).as_deref() == Some(t))?;
    matrix(line.split_once('=')?.1, sheet, depth + 1)
}

/// 固有多項式の係数（$\lambda^n$ の係数 1 を除く）。ファデーエフ・ルヴェリエの方法
fn polynomial(a: &Mat) -> Vec<Rat> {
    let n = a.len();
    let mut m: Mat = vec![vec![Rat::ZERO; n]; n];
    let mut out = Vec::new();
    let mut c = Rat::ONE;
    for k in 1..=n {
        // M ← AM + cI
        m = (0..n).map(|i| (0..n).map(|j| (0..n).fold(if i == j { c.clone() } else { Rat::ZERO }, |s, l| s + a[i][l].clone() * m[l][j].clone())).collect()).collect();
        let trace = (0..n).fold(Rat::ZERO, |s, i| (0..n).fold(s, |s, l| s + a[i][l].clone() * m[l][i].clone()));
        c = -trace / Rat::from(k as i64);
        out.push(c.clone());
    }
    out
}

fn symmetric(a: &Mat) -> bool {
    (0..a.len()).all(|i| (0..i).all(|j| a[i][j] == a[j][i]))
}

/// `Q^(T)XQ`・`QXQ^(T)` の X
fn between<'a>(side: &'a str, q: &str) -> Option<&'a str> {
    let t = side.trim();
    let turned = [format!("{q}^(T)"), format!("{q}^(-1)"), format!("{q}^( T)")];
    let left = turned.iter().find_map(|w| t.strip_prefix(w.as_str())).and_then(|r| r.trim_end().strip_suffix(q));
    left.or_else(|| turned.iter().find_map(|w| t.strip_suffix(w.as_str())).and_then(|r| r.trim_start().strip_prefix(q))).map(str::trim).filter(|x| !x.is_empty())
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let (head, rest) = t.strip_prefix("@exists(")?.split_once(')')?;
    let (q, space) = head.split_once('∈')?;
    let q = q.trim();
    if q.len() != 1 || !q.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    // `@exists(Q∈O) (2) …`（書いたまま）か、条件に直した `@exists(Q∈M_2(ℝ)) ((Q^(T)Q=I)∧(…))`
    let rotations;
    let (size, body) = if matches!(space.trim(), "O" | "SO" | "{SO}") {
        rotations = space.contains('S');
        let (n, body) = rest.trim_start().strip_prefix('(')?.split_once(')')?;
        (n.trim().parse::<usize>().ok()?, body.trim_start().trim_start_matches(',').to_string())
    } else {
        let n = space.trim().strip_prefix("M_")?.split('(').next()?.parse::<usize>().ok()?;
        let body = bare(rest.trim_start_matches(')').trim()).to_string();
        let parts = split(&body, |c| c == '∧');
        let [given, goal] = parts.as_slice() else { return None };
        let given: String = given.chars().filter(|c| !c.is_whitespace()).collect();
        let given = bare(&given).replace(&format!("I_{n}"), "I").replace(&format!("@det({q})"), &format!("@det{q}"));
        let unit = format!("{q}^(T){q}=I");
        rotations = given == format!("{unit}∧@det{q}=1");
        if !rotations && given != unit {
            return None;
        }
        (n, bare(goal.trim_start_matches('∧').trim()).to_string())
    };
    let sides = split(bare(body.trim()), |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    let r = r.trim_start_matches('=');
    let (inner, outer) = between(l, q).map(|x| (x, r)).or_else(|| between(r, q).map(|x| (x, *l)))?;
    let (a, b) = (matrix(inner, sheet, 0)?, matrix(outer, sheet, 0)?);
    if a.len() != size || b.len() != size {
        return None;
    }
    let same = polynomial(&a) == polynomial(&b);
    let group = if rotations { "SO" } else { "O" };
    let kind = match (symmetric(&a), symmetric(&b), same) {
        (true, true, true) => format!("成り立つ（真）。どちらも実対称行列で、固有多項式が等しいので、{group}({size}) の行列 {q} で移ります（スペクトル定理）"),
        (_, _, false) => format!("成り立たない（偽）。{q}ᵀ = {q}⁻¹ なので両辺の固有多項式は等しいはずですが、2 つの行列の固有多項式は違います"),
        (true, false, _) | (false, true, _) => format!("成り立たない（偽）。対称行列を直交行列 {q} で移した行列は対称ですが、片方だけが対称です"),
        _ => return None,
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
