//! 行列が対角化できるか `{diagonalizable}(A)`（$A$ は対角化可能である）・`{diagonalizable}(A,no)`（対角化できない）・
//! `{diagonalizable}(A,real)`・`{diagonalizable}(A,complex)`（$\mathbb R$・$\mathbb C$ 上で）。
//!
//! 有理数の行列は、固有多項式の重なりを落とした $s(\lambda)$ について $s(A)=O$ か（最小多項式に重なりが無いか）を分数のまま調べる。
//! $s$ の実数の根の数が次数と同じなら、実数の中で対角化できる。固有値の小数の値は使わない。
//! `{similar}(A,B)` は $\exists P\in GL_n(\mathbb R),\ P^{-1}AP=B$（相似）。
//! 実数でない固有値があって $\mathbb C$ の上でだけ対角化できる行列は、どちらの数の範囲かを書かない文では真偽を言わない

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::linalg::Matrix;
use crate::parser::Expr;
use crate::scene::Scene;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// 実数の中で対角化できる
    Real,
    /// 複素数の中でだけ対角化できる
    Complex,
    /// どちらでもできない
    Never,
    /// 正方行列でない
    NotSquare,
    /// 決められない
    Unsure,
}

impl Answer {
    /// 数の範囲 `over`（`real`・`complex`・書いていなければ空）での真偽
    pub(crate) fn holds(self, over: &str) -> Option<bool> {
        match (self, over) {
            (Answer::Unsure, _) | (Answer::Complex, "") => None,
            (Answer::Real, _) | (Answer::Complex, "complex") => Some(true),
            _ => Some(false),
        }
    }
}

fn product(a: &[Rat], b: &[Rat], n: usize) -> Vec<Rat> {
    let mut out = vec![Rat::ZERO; n * n];
    for i in 0..n {
        for k in (0..n).filter(|k| !a[i * n + k].is_zero()) {
            for j in 0..n {
                out[i * n + j] += a[i * n + k].clone() * &b[k * n + j];
            }
        }
    }
    out
}

/// 多項式に行列を入れた値（ホーナー法）
fn value(p: &Poly, a: &[Rat], n: usize) -> Vec<Rat> {
    let mut at = vec![Rat::ZERO; n * n];
    for c in p.0.iter().rev() {
        at = product(&at, a, n);
        for i in 0..n {
            at[i * n + i] += c;
        }
    }
    at
}

/// 有理数の正方行列
fn rational(a: &[Rat], n: usize) -> Answer {
    let rows: Vec<Vec<Rat>> = a.chunks(n).map(<[Rat]>::to_vec).collect();
    let chi = crate::exact::eigen::char_poly(&rows);
    let plain = poly::squarefree(&chi).into_iter().fold(Poly::constant(Rat::ONE), |p, (f, _)| p.mul(&f));
    if value(&plain, a, n).iter().any(|v| !v.is_zero()) {
        Answer::Never
    } else if crate::exact::canonical::real_roots(&plain, None) as i64 == plain.deg() {
        Answer::Real
    } else {
        Answer::Complex
    }
}

/// 有理数の行列が相似か: 固有多項式が同じで、どの既約因数 $f$ とべき $k$ でも $\operatorname{rank}f(A)^k=\operatorname{rank}f(B)^k$。
/// 有理数の行列では、$\mathbb R$・$\mathbb C$ のどちらの P を許しても同じ
fn alike(a: &[Rat], b: &[Rat], n: usize) -> Option<bool> {
    let chi = |m: &[Rat]| crate::exact::eigen::char_poly(&m.chunks(n).map(<[Rat]>::to_vec).collect::<Vec<_>>());
    let p = chi(a);
    if p != chi(b) {
        return Some(false);
    }
    let parts = poly::factor(&p, &crate::exact::Budget::new(crate::exact::DEFAULT_WORK));
    if !parts.complete {
        return None;
    }
    let rank = |m: &[Rat]| {
        let v: Vec<Vec<crate::groebner::Rat>> = m.chunks(n).map(|r| r.iter().cloned().map(crate::groebner::Rat).collect()).collect();
        Some(crate::linalg::independent_rows(&v)?.iter().filter(|x| **x).count())
    };
    for (f, k) in &parts.factors {
        let (fa, fb) = (value(f, a, n), value(f, b, n));
        let (mut pa, mut pb) = (fa.clone(), fb.clone());
        for _ in 0..*k {
            if rank(&pa)? != rank(&pb)? {
                return Some(false);
            }
            (pa, pb) = (product(&pa, &fa, n), product(&pb, &fb, n));
        }
    }
    Some(true)
}

/// 式 `e` の行列。行列でなければ None
pub(crate) fn of(e: &Expr, params: &Params) -> Result<Option<Answer>, String> {
    let Some((rows, cols, items)) = crate::expand::matrix_value(e, params)? else { return Ok(None) };
    crate::expand::note_names(&items);
    if rows != cols {
        return Ok(Some(Answer::NotSquare));
    }
    let Some(m) = Matrix::from_items(rows, cols, &items, params) else { return Ok(Some(Answer::Unsure)) };
    Ok(Some(match m.rationals() {
        Some(q) => rational(&q.iter().map(|v| v.0.clone()).collect::<Vec<_>>(), rows),
        // 実対称行列は、いつもできる（向かい合う成分の式が同じとき）
        None if (0..rows).all(|i| (0..i).all(|j| items[i * cols + j] == items[j * cols + i])) => Answer::Real,
        None => Answer::Unsure,
    }))
}

/// `{similar}(A,B)`（$\exists P,\ P^{-1}AP=B$）・`{similar}(A,B,no)`
pub fn similar(row: &Row) -> Result<Shaped, String> {
    let Some(h) = super::head(row.source).filter(|h| h.name == "similar") else { return Ok(Shaped::No) };
    let (a, b, no) = match h.args.as_deref() {
        Some([a, b]) => (&a.text, &b.text, false),
        Some([a, b, w]) if w.text.trim() == "no" => (&a.text, &b.text, true),
        _ => return Err("相似かどうかは {similar}(A,B) の形で書いてください".into()),
    };
    let read = |t: &str| -> Result<(usize, usize, Option<Vec<Rat>>, Expr), String> {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Some((r, c, items)) = crate::expand::matrix_value(&e, row.params)? else { return Err(format!("{t} は行列ではありません")) };
        crate::expand::note_names(&items);
        let q = Matrix::from_items(r, c, &items, row.params).and_then(|m| m.rationals()).map(|v| v.into_iter().map(|x| x.0).collect());
        Ok((r, c, q, e))
    };
    let (p, q) = (read(a)?, read(b)?);
    let names = [&p.3, &q.3].map(crate::equation::matrix_label);
    let mut used = crate::expand::reached_in(&p.3, row.params);
    used.extend(crate::expand::reached_in(&q.3, row.params));
    let when = crate::claim::when_text(&used, row.params);
    let same = if p.0 != p.1 || (p.0, p.1) != (q.0, q.1) {
        Some(false)
    } else {
        p.2.as_deref().zip(q.2.as_deref()).and_then(|(x, y)| alike(x, y, p.0))
    };
    Ok(Shaped::Scene(Scene::new(match same {
        None => format!("決められません: 成分が有理数でない行列の相似は、まだ調べられません{when}"),
        Some(v) => {
            let fact = if v { "は相似（固有値と、細胞の大きさが同じ）" } else { "は相似でない（固有値か、細胞の大きさが違う）" };
            format!("{}: {} と {} {fact}{when}", if v != no { "成り立つ（真）" } else { "成り立たない（偽）" }, names[0], names[1])
        }
    })))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(h) = super::head(row.source).filter(|h| h.name == "diagonalizable") else { return Ok(Shaped::No) };
    let (text, word) = match h.args.as_deref() {
        Some([a]) => (&a.text, String::new()),
        Some([a, w]) => (&a.text, w.text.trim().to_string()),
        _ => return Err("対角化できるかは {diagonalizable}(A) の形で書いてください".into()),
    };
    let (no, over) = match word.as_str() {
        "no" => (true, ""),
        "noreal" => (true, "real"),
        "nocomplex" => (true, "complex"),
        w => (false, w),
    };
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Some(answer) = of(&e, row.params)? else { return Err(format!("{text} は行列ではありません（対角化できるかは、行列について言う言葉です）")) };
    let when = crate::claim::when_text(&crate::expand::reached_in(&e, row.params), row.params);
    let name = crate::equation::matrix_label(&e);
    let fact = match answer {
        Answer::Real => format!("{name} は（実数の中で）対角化できる"),
        Answer::Complex => format!("{name} には実数でない固有値があり、複素数の中でだけ対角化できる"),
        Answer::Never => format!("{name} は、重なった固有値の固有ベクトルが足りず、対角化できない"),
        Answer::NotSquare => format!("{name} は正方行列でない"),
        Answer::Unsure => "成分が有理数でない行列は、まだ調べられません".into(),
    };
    Ok(Shaped::Scene(Scene::new(match answer.holds(over) {
        Some(v) if v != no => format!("成り立つ（真）: {fact}{when}"),
        Some(_) => format!("成り立たない（偽）: {fact}{when}"),
        None if answer == Answer::Complex => format!("数の範囲で変わるので、真偽が決まりません: {fact}（ℝ 上・ℂ 上のどちらかを書いてください）{when}"),
        None => format!("決められません: {fact}{when}"),
    })))
}
