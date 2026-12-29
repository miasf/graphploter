//! 回数が文字の累乗の等式で、行列を行に直に書いたものと、∀ の付いたもの:
//! $\begin{pmatrix}I&I\\O&I\end{pmatrix}^k=\begin{pmatrix}I&kI\\O&I\end{pmatrix}$・$\forall k\in\mathbb N\ J^k=\begin{pmatrix}1&k\\0&1\end{pmatrix}$。
//!
//! - 確かめ方は、名前を付けた行列の行と同じ（[`super::symmetry::shear::proved`]。1 回目と、1 回増やしたとき）
//! - $I$・$O$ の大きさが決まらなければ、[`super::block_rows`] と同じに、区切りがどれも同じで、大きさによらない式のときだけ、一番小さい大きさで
//!   確かめて「どの大きさでも」と言い、区切りをそろえて補えば、そう断る（$K\oplus(C\otimes I_s)$ の累乗は、$K$ と $C$ の累乗だけで決まる）

use super::block_rows::{grid, read_both};
use super::symmetry::shear::At;
use crate::eval::Params;
use crate::exact::matrix::{mul_m, EMat};
use crate::exact::term::{add, Term};
use crate::expand::units::{self, Growth, Sizes};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use std::cell::RefCell;

/// 累乗の等式の行。ほかの行は None
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<(), String>> {
    if !source.contains("^(") || !source.contains(['⟦', '@']) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let (named, chain) = match &f {
        Formula::Quant { exists: false, var, range, body } => match (&**body, super::block_quantified::from(range.as_deref()?)) {
            (Formula::Chain(c), Some(1)) => (Some(var.clone()), c.clone()),
            _ => return None,
        },
        Formula::Chain(c) => (None, c.clone()),
        _ => return None,
    };
    let Chain { exprs, rels, .. } = &chain;
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    // B^n と、B^(2n) = (B^2)^n
    let power = |e: &Expr| match e {
        Expr::Bin(BinOp::Pow, b, n) => match &**n {
            Expr::Var(n) if n.chars().count() == 1 && n != "T" => Some(((**b).clone(), n.clone())),
            Expr::Bin(BinOp::Mul, c, n) => match (&**c, &**n) {
                (Expr::Num(c), Expr::Var(n)) if n.chars().count() == 1 && c.fract() == 0.0 && (1.0..=64.0).contains(c) => {
                    Some((Expr::Bin(BinOp::Pow, b.clone(), Box::new(Expr::Num(*c))), n.clone()))
                }
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let literal = |e: &Expr| match e {
        Expr::Matrix { .. } => true,
        Expr::Bin(BinOp::Pow, b, _) => matches!(**b, Expr::Matrix { .. }),
        _ => false,
    };
    let ((base, n), other) = match (power(l), power(r)) {
        (Some(p), None) => (p, r),
        (None, Some(p)) => (p, l),
        _ => return None,
    };
    let quantified = named.is_some();
    if named.is_some_and(|v| v != n) || !quantified && (params.contains_key(&n) || !matches!(n.as_str(), "n" | "k" | "m")) || crate::expand::is_defined(&n) {
        return None;
    }
    // 名前だけの A^n は、∀ が無ければ、今までの道
    if !quantified && !literal(&base) {
        return None;
    }
    let restored = |e: &Expr| crate::judge::literal::restored_expr(source, e);
    let (base, other) = restored(&base).zip(restored(other))?;
    // 回数の文字は数なので、大きさを読むときは数を入れておく
    let mut of = |e: &Expr| units::shape_of(&e.substitute(&|v| (v == n).then_some(Expr::Num(2.0))), params);
    let mut s = Sizes::reading(&mut of, &[]);
    s.alike = Some(Default::default());
    let mut when = "";
    let (base, other) = match read_both(&mut s, &base, &other) {
        Some((a, b)) if s.sys.open().is_empty() => (s.filled_in(&s.sys, &a, false).ok()?, s.filled_in(&s.sys, &b, false).ok()?),
        Some((a, b)) => {
            let fixed = [&a, &b].iter().all(|e| s.growth(e) == Some(Growth::Fixed));
            if !fixed || s.tangled {
                return None;
            }
            // 区切りが決まらなければ、同じ番号の区切りを同じ大きさとする
            let same = if s.sys.regular() {
                None
            } else {
                let mut b = s.sys.clone();
                if b.aligned() != Some(true) || !b.regular() {
                    return None;
                }
                Some(b)
            };
            when = if same.is_some() { "（同じ番号の区切りが同じ大きさのとき）" } else { "（ブロックの I・O がどの大きさでも）" };
            let least = grid(same.as_ref().unwrap_or(&s.sys), 1).into_iter().next()?;
            (s.filled_in(&least, &a, false).ok()?, s.filled_in(&least, &b, false).ok()?)
        }
        None => match s.sys.clash.take() {
            Some(why) => return Some(Err(format!("ブロック行列の大きさが合いません（{why}）"))),
            None => (base, other),
        },
    };
    let value = |e: &Expr| {
        // 文字の入った成分 kI は、先に展開しておく（ブロックは数の行列になっている）
        let opened = super::matrix_rows::opened(e, params).or_else(|| crate::expand::isolated(|| crate::expand::expand(e, params)).ok());
        let mut free = Vec::new();
        opened.as_ref().unwrap_or(e).collect_vars(&mut free);
        free.retain(|v| *v == n || v.contains('′'));
        let (t, _) = crate::exact::vanish::expr_with(opened.as_ref().unwrap_or(e), params, &free).ok()?;
        EMat::of_term(&t)
    };
    // 右辺の中の A^n は、成分の文字を並べた行列 X に置き、A^(n+1) は AX とする（どの X でも成り立てば、帰納法の 1 段になる）
    let inner: RefCell<Vec<(Expr, String)>> = RefCell::default();
    let other = other.rewrite(&|e| {
        let (b, _) = power(e).filter(|(_, k)| *k == n)?;
        let (rows, cols) = units::shape_of(&b, params).filter(|(r, c)| r == c && *r > 1)?;
        let name = format!("X′{}", inner.borrow().len());
        let items = (0..rows * cols).map(|k| Expr::Var(format!("{name}′{k}"))).collect();
        inner.borrow_mut().push((b, name));
        Some(Expr::Matrix { rows, cols, items })
    });
    let inner: Vec<(EMat, String)> = inner.into_inner().into_iter().map(|(b, x)| Some((value(&b)?, x))).collect::<Option<_>>()?;
    let (m, f) = (value(&base)?, value(&other)?);
    if m.rows != m.cols || (f.rows, f.cols) != (m.rows, m.cols) {
        return None;
    }
    let put = |f: &EMat, v: &str, w: &Term| -> Option<EMat> { Some(EMat { a: f.a.iter().map(|t| crate::exact::diff::subst_checked(t, v, w).ok()).collect::<Option<_>>()?, ..f.clone() }) };
    let side = |at: At| -> Option<EMat> {
        let mut out = match at {
            At::Here => return Some(f.clone()),
            At::Value(k) => put(&f, &n, &Term::int(k))?,
            At::Next => put(&f, &n, &add(vec![Term::Sym(n.clone()), Term::one()]))?,
        };
        for (a, x) in &inner {
            let size = a.rows;
            let letters = |mark: &str| EMat { rows: size, cols: size, a: (0..size * size).map(|k| Term::Sym(format!("{x}{mark}′{k}"))).collect() };
            let new = match at {
                At::Value(k) => crate::exact::matrix::power(a, k).ok()?,
                _ => mul_m(a, &letters("″")).ok()?,
            };
            for k in 0..size * size {
                out = put(&out, &format!("{x}′{k}"), &new.a[k])?;
            }
            // 入れた式の中の同じ文字を、もう一度替えないように、別の字で入れてから戻す
            for k in 0..size * size {
                out = put(&out, &format!("{x}″′{k}"), &Term::Sym(format!("{x}′{k}")))?;
            }
        }
        Some(out)
    };
    let (kind, notes) = super::symmetry::shear::proved(&m, &side, &n, params);
    super::note_sliders(source, params);
    crate::expand::note_params(&crate::expand::reached_in(&base, params));
    crate::expand::set_kind(format!("{kind}{when}"));
    notes.iter().for_each(|t| crate::expand::add_note(t));
    Some(Ok(()))
}
