//! 係数か初めの値が複素数の、線形の微分方程式の解の値: $y'=iy,\ y(0)=1$ のとき $y(\pi)=-1$。
//!
//! 実数だけの方程式は、今までの道（[`crate::textbook`] の解の値）が答える。ここは、式か条件に $i$ のあるときだけ:
//!
//! - 1 階 $y'=a(x)y+b(x)$: 積分因子 $y=e^{A}\left(\int e^{-A}b\,dx+c\right)$
//! - 係数が定数の 2〜4 階で、右辺が 0: 特性方程式の根 $\lambda$ の $x^je^{\lambda x}$ の組み合わせ
//!
//! 解は方程式に入れて 0 になることを確かめ、条件が階数の数だけそろったときだけ使う。別の行に書いた条件 $y(0)=1$ も読む

use super::*;
use crate::exact::term::{add, div, has_i, mul, neg, pow, sub};
use crate::exact::{commands, diff, integrate, solve, vanish, Budget};
use crate::parser::Rel;

/// 階数 `k` の導関数の文字
pub(super) fn mark(k: usize) -> String {
    format!("#d{k}")
}

fn exp(t: Term) -> Term {
    pow(Term::Atom(Atom::E), t)
}

fn zero(t: &Term) -> bool {
    vanish::vanishes(&commands::expand(t)) || vanish::vanishes(&neat(&commands::expand(t)))
}

/// 条件の行 `y(0)=1`・`y'(0)=i`: 階数・点・値の文
fn condition(line: &str, y: &str) -> Option<(usize, String, String)> {
    let (l, r) = sides(line)?;
    let s = Scan::new(l)?;
    if s.tok(0) != Some(&Tok::Var(y.into())) {
        return None;
    }
    let open = s.after_primes(0);
    let number = |k: usize| !matches!(s.tok(k), Some(Tok::Var(_)));
    (s.tok(open) == Some(&Tok::LParen) && (open..s.len_tokens()).all(number) && s.close(open) == Some(s.len_tokens() - 1)).then(|| (open - 1, s.chars(s.end(open), s.start(s.len_tokens() - 1)).trim().to_string(), r.trim().to_string()))
}

/// 解いた式（文字は x）と、未知関数の名前
pub(super) struct Solved {
    phi: Term,
    name: String,
}

/// 1 本の線形の方程式 $\sum c_ky^{(k)}=f$ を、条件で解く
fn solved(coeffs: &[Term], f: &Term, x: &str, conds: &[(usize, Term, Term)]) -> Option<Term> {
    let n = coeffs.len() - 1;
    if conds.len() != n {
        return None;
    }
    let (basis, extra) = if n == 1 {
        let a = neat(&neg(div(coeffs[0].clone(), coeffs[1].clone())));
        let b = neat(&div(f.clone(), coeffs[1].clone()));
        let whole = integrate::antiderivative(&a, x).ok()??;
        let extra = if b.is_zero() {
            Term::zero()
        } else {
            let g = commands::expand(&mul(vec![exp(neg(whole.clone())), b]));
            mul(vec![exp(whole.clone()), integrate::antiderivative(&g, x).ok()??])
        };
        (vec![exp(whole)], extra)
    } else {
        if !f.is_zero() || coeffs.iter().any(|c| !c.is_number()) {
            return None;
        }
        // 特性方程式の根（重なりは x を掛ける）
        let p = add(coeffs.iter().enumerate().map(|(k, c)| mul(vec![c.clone(), pow(sym("#l"), Term::int(k as i64))])).collect());
        let roots = match crate::exact::poly::to_poly(&p, "#l") {
            Some(p) => crate::exact::complex::poly_roots(&p, &Budget::new(WORK)).ok()??,
            None if n == 2 => {
                let root = pow(neat(&sub(mul(vec![coeffs[1].clone(), coeffs[1].clone()]), mul(vec![Term::int(4), coeffs[0].clone(), coeffs[2].clone()]))), Term::rat(1, 2));
                [1, -1].map(|s| neat(&div(add(vec![neg(coeffs[1].clone()), mul(vec![Term::int(s), root.clone()])]), mul(vec![Term::int(2), coeffs[2].clone()])))).to_vec()
            }
            None => return None,
        };
        let mut distinct: Vec<Term> = Vec::new();
        for r in roots {
            if !distinct.iter().any(|q| vanish::vanishes(&sub(q.clone(), r.clone()))) {
                distinct.push(r);
            }
        }
        let mut basis = Vec::new();
        for r in &distinct {
            // 重なりの数: p の微分が消える回数
            let mut q = p.clone();
            let mut j = 0;
            while vanish::vanishes(&neat(&diff::subst(&q, "#l", r))) && j < n {
                basis.push(mul(vec![pow(sym(x), Term::int(j as i64)), exp(mul(vec![r.clone(), sym(x)]))]));
                q = diff::diff(&q, "#l").ok()?;
                j += 1;
            }
        }
        (basis, Term::zero())
    };
    if basis.len() != n {
        return None;
    }
    // 条件の連立方程式を、掃き出しで
    let at = |t: &Term, k: usize, v: &Term| -> Option<Term> {
        let mut d = t.clone();
        for _ in 0..k {
            d = diff::diff(&d, x).ok()?;
        }
        diff::subst_checked(&d, x, v).ok().map(|t| neat(&t))
    };
    let mut m: Vec<Vec<Term>> = Vec::new();
    for (k, a, v) in conds {
        let mut row: Vec<Term> = basis.iter().map(|b| at(b, *k, a)).collect::<Option<_>>()?;
        row.push(neat(&sub(v.clone(), at(&extra, *k, a)?)));
        m.push(row);
    }
    for c in 0..n {
        let p = (c..n).find(|&r| !vanish::vanishes(&m[r][c]))?;
        m.swap(c, p);
        let lead = m[c][c].clone();
        m[c] = m[c].iter().map(|t| neat(&div(t.clone(), lead.clone()))).collect();
        for r in 0..n {
            if r != c {
                let k = m[r][c].clone();
                m[r] = (0..=n).map(|j| neat(&commands::expand(&sub(m[r][j].clone(), mul(vec![k.clone(), m[c][j].clone()]))))).collect();
            }
        }
    }
    let mut sum: Vec<Term> = basis.iter().enumerate().map(|(k, b)| mul(vec![m[k][n].clone(), b.clone()])).collect();
    sum.push(extra);
    let phi = neat(&add(sum));
    // 方程式に入れて確かめる
    let (mut d, mut left) = (phi.clone(), Vec::new());
    for c in coeffs {
        left.push(mul(vec![c.clone(), d.clone()]));
        d = diff::diff(&d, x).ok()?;
    }
    left.push(neg(f.clone()));
    (zero(&add(left)) && conds.iter().all(|(k, a, v)| at(&phi, *k, a).is_some_and(|t| zero(&sub(t, v.clone()))))).then_some(phi)
}

/// 読んだ方程式（文字は、未知関数が y・独立変数が x。導関数は [`mark`]）
pub(crate) struct Reading {
    pub name: String,
    /// 書いてあった独立変数
    pub var: String,
    pub order: usize,
    /// 両辺（導関数は [`mark`] の文字）
    pub sides: [crate::parser::Expr; 2],
    /// 条件: 階数・点・値
    pub conds: Vec<(usize, Term, Term)>,
    /// 文字をそろえた文
    pub shape: String,
    /// 条件を、ほかの行から取ったか
    pub apart: bool,
}

/// 方程式の行 `line` と、ほかの条件の行を読む
pub(super) fn reading(line: &str, page: &Page) -> Option<Reading> {
    let sheet = crate::textbook::Sheet::new(page.params, &page.lines, &[]);
    let (shape, pairs, var) = crate::textbook::ode_shape(line, &sheet)?;
    let [(name, _)] = pairs.as_slice() else { return None };
    let name = name.clone();
    let mut given: Vec<(usize, String, String)> = page.lines.iter().filter_map(|l| condition(l, &name)).collect();
    // 解の値を聞く行 y(π)=−1 は、条件でない: 方程式の行の条件が先
    let chains = page.with("0", |_| crate::parser::parse_system_with(&shape, &[]).map_err(|e| e.to_string())).ok()?;
    let mut own = Vec::new();
    let mut eqs = Vec::new();
    for c in &chains {
        let c = crate::parser::Chain { exprs: c.exprs.iter().map(crate::exact::ode::to_prime).collect(), ..c.clone() };
        match crate::exact::ode::condition(&c) {
            Some((_, k, at, v)) => own.push((usize::from(k), at, v)),
            None => eqs.push(c),
        }
    }
    let [eq] = eqs.as_slice() else { return None };
    if eq.rels != [Rel::Eq] || eq.exprs.len() != 2 {
        return None;
    }
    let order = eq.exprs.iter().flat_map(|e| e.primes()).filter(|p| p.0 == "y").map(|p| usize::from(p.1)).max().filter(|n| (1..=4).contains(n))?;
    let put = |e: &crate::parser::Expr| {
        e.rewrite(&|x| match x {
            crate::parser::Expr::Prime { name, order } if name == "y" => Some(crate::parser::Expr::Var(mark(usize::from(*order)))),
            _ => None,
        })
    };
    let params = page.params;
    let mut conds: Vec<(usize, Term, Term)> = Vec::new();
    for (k, a, v) in &own {
        conds.push((*k, page.with("0", |_| term_of(a, &[], params)).ok()?, page.with("0", |_| term_of(v, &[], params)).ok()?));
    }
    given.truncate(order.saturating_sub(conds.len()));
    let apart = !given.is_empty();
    let mut shape = shape;
    for (k, a, v) in given {
        shape += &format!(", y{}({a})={v}", "'".repeat(k));
        conds.push((k, page.term(&a, &[]).ok()?, page.term(&v, &[]).ok()?));
    }
    Some(Reading { name, var, order, sides: [put(&eq.exprs[0]), put(&eq.exprs[1])], conds, shape, apart })
}

/// 導関数の文字ごとの係数と、残りの項を右に移したもの（線形でなければ None）
fn coefficients(r: &Reading, page: &Page) -> Option<(Vec<Term>, Term)> {
    let marks: Vec<String> = (0..=r.order).map(mark).collect();
    let mut letters: Vec<(&str, Term, Props)> = vec![("x", sym("x"), Props::REAL), ("y", sym(&marks[0]), Props::NONE)];
    letters.extend(marks.iter().skip(1).map(|m| (m.as_str(), sym(m), Props::NONE)));
    let whole = page.with("0", |_| Ok(sub(term_of(&r.sides[0], &letters, page.params)?, term_of(&r.sides[1], &letters, page.params)?))).ok()?;
    let mut coeffs = Vec::new();
    for m in &marks {
        let c = diff::diff(&whole, m).ok()?;
        if marks.iter().any(|n| solve::contains(&c, n)) {
            return None;
        }
        coeffs.push(neat(&c));
    }
    Some((coeffs, neat(&neg(marks.iter().fold(whole, |t, m| diff::subst(&t, m, &Term::zero()))))))
}

/// 方程式の行 `line` と、ほかの条件の行から、解（式か条件に虚数単位のあるときだけ）
pub(super) fn solution(line: &str, page: &Page) -> Option<Solved> {
    let r = reading(line, page)?;
    let (coeffs, f) = coefficients(&r, page)?;
    if !coeffs.iter().any(has_i) && !has_i(&f) && !r.conds.iter().any(|c| has_i(&c.2)) {
        return None;
    }
    let phi = page.with("0", |_| Ok(solved(&coeffs, &f, "x", &r.conds))).ok()??;
    Some(Solved { phi, name: r.name })
}

/// 線形の方程式の解の式（文字は x。虚数単位が無くてもよい）
pub(super) fn formula(r: &Reading, page: &Page) -> Option<Term> {
    let (coeffs, f) = coefficients(r, page)?;
    page.with("0", |_| Ok(solved(&coeffs, &f, "x", &r.conds))).ok()?
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let equation = |l: &str| l.contains('=') && (l.contains(['\'', '′']) || l.contains("@diff("));
    if !page.lines.iter().any(|l| equation(l)) || !rows.iter().any(|r| r.contains('(')) {
        return Ok(edit);
    }
    let written_i = |l: &String| tokens_i(l);
    if !page.lines.iter().any(written_i) && !page.params.values().any(|v| v.im != 0.0) {
        return Ok(edit);
    }
    for l in page.lines.iter().filter(|l| equation(l)) {
        let sheet = crate::textbook::Sheet::new(page.params, &page.lines, &[]);
        let Some((_, pairs, _)) = crate::textbook::ode_shape(l, &sheet) else { continue };
        let [(name, _)] = pairs.as_slice() else { continue };
        // 使う行: 方程式でも条件でもない、y(…) のある行
        let asks: Vec<usize> = (0..rows.len()).filter(|k| rows[*k].trim() != l && crate::textbook::ode_shape(&rows[*k], &sheet).is_none() && names(&rows[*k]).contains(name)).collect();
        if asks.is_empty() {
            continue;
        }
        let others = Page { lines: page.lines.iter().filter(|x| !asks.iter().any(|k| rows[*k].trim() == **x)).cloned().collect(), params: page.params };
        let Some(s) = solution(l, &others) else {
            // i のある方程式の値を、積 y·1 の図にしない
            let given = others.lines.iter().any(|c| condition(c, name).is_some()) || l.contains(',');
            let called = |k: &usize| {
                Scan::new(&rows[*k]).is_some_and(|s| s.uses(name).any(|j| {
                    let open = s.after_primes(j);
                    s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|e| (open + 1..e).all(|m| !matches!(s.tok(m), Some(Tok::Var(v)) if !page.taken(v))))
                }))
            };
            if given && tokens_i(l) && asks.iter().any(called) {
                let n = crate::expand::screen_name(name);
                return Err(format!("{n} の値を決められません（複素数の微分方程式の解は、線形の 1 階と、係数が定数で右辺が 0 の 2〜4 階で、条件が階数の数だけそろったときだけ求めます）"));
            }
            continue;
        };
        for k in asks {
            let Some(t) = put(&rows[k], &s, page)? else { continue };
            let mut told = Told::default();
            told.uses(names(l).into_iter().filter(|n| page.params.contains_key(n)));
            told.note(format!("{} は、微分方程式の行の、条件で 1 つに決まる解です（値は複素数）", s.name));
            edit.rows.push((k, t, told));
        }
        break;
    }
    Ok(edit)
}

/// 虚数単位を書いているか
pub(super) fn tokens_i(l: &String) -> bool {
    let cs: Vec<char> = l.chars().collect();
    let letter = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_alphabetic());
    // 名前・命令の中の i を除く
    (0..cs.len()).any(|k| cs[k] == 'i' && {
        let from = (0..k).rev().take_while(|j| letter(cs.get(*j)) || matches!(cs[*j], '@' | '{')).last().unwrap_or(k);
        let to = (k..cs.len()).take_while(|j| letter(cs.get(*j))).last().unwrap_or(k);
        let word: String = cs[from..=to].iter().collect();
        !word.starts_with(['@', '{']) && !["pi", "sin", "sinh", "lim", "xi", "phi", "psi", "chi"].iter().any(|w| word.trim() == *w)
    })
}

/// 行の中の `y(式)`・`y'(式)` を値に
fn put(line: &str, s: &Solved, page: &Page) -> Result<Option<String>, String> {
    let Some(scan) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut any) = (String::new(), 0, false);
    for k in scan.uses(&s.name) {
        let open = scan.after_primes(k);
        if scan.start(k) < from || scan.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = scan.close(open) else { continue };
        let arg = scan.chars(scan.end(open), scan.start(end));
        // 座標と同じ文字 y(…) は、括弧の中が数のときだけ
        let free: Vec<String> = names(&arg).into_iter().filter(|n| !page.taken(n)).collect();
        if !free.is_empty() && crate::equation::coord_index(&s.name).is_some() || free.len() > 1 || free.contains(&s.name) {
            continue;
        }
        let letters: Vec<(&str, Term, Props)> = free.iter().map(|n| (n.as_str(), sym(n), Props::REAL)).collect();
        let at = page.term(&arg, &letters)?;
        let mut phi = s.phi.clone();
        for _ in 0..open - k - 1 {
            phi = diff::diff(&phi, "x").map_err(why)?;
        }
        let v = diff::subst_checked(&phi, "x", &at).map_err(|()| "この点では、解の値がありません".to_string())?;
        out.push_str(&scan.chars(from, scan.start(k)));
        out.push_str(&text(&neat(&v)));
        from = scan.end(end);
        any = true;
    }
    out.push_str(&scan.chars(from, scan.len()));
    Ok(any.then_some(out))
}
