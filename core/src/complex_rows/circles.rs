//! 値を決めていない文字の入った円 $\lvert z-c\rvert=\varepsilon$ の上の積分 $\oint f\,dz=2\pi i\sum\operatorname{Res}$。
//!
//! 特異点 $p$ が円の中かは、$\lvert p-c\rvert^2-r^2$ の符号で決まる。文字 $\varepsilon$ の動く範囲を、この式の零点で分け、範囲ごとに中の留数を足す。
//!
//! - ほかの行の条件 $0<\varepsilon<1$・$r>1$・$\varepsilon\in(0,1)$ があれば、その範囲だけ。値が 1 つに決まれば、その値に直す
//! - 決まらなければ、範囲ごとの値を並べる。等式の行は、成り立つ範囲を言う
//! - 半径が 0 以下になる範囲は、円でないので除く。特異点が円の上に乗る値では、積分が決まらないと言う

use super::*;
use crate::exact::term::{add, call, div, mul, neg, pow, sub};
use crate::exact::{assume, commands, diff, num, residue, solve, vanish, Budget};
use crate::functions::Func;
use crate::parser::{Expr, Rel};

/// 積分の書き方 1 つの、始まりと終わりの字
fn find(line: &str) -> Option<(usize, usize)> {
    let at = line.find("@intset(")?;
    let open = at + "@intset".len();
    let first = open + crate::views::set_of_sets::matching(&line[open..])? + 1;
    let gap = line[first..].len() - line[first..].trim_start().len();
    let body = first + gap;
    let end = if line[body..].starts_with('(') { body + crate::views::set_of_sets::matching(&line[body..])? + 1 } else { return None };
    Some((at, end))
}

/// 開いた範囲（端の式。None は限り無し）
#[derive(Clone, Debug)]
struct Span {
    lo: Option<Term>,
    hi: Option<Term>,
}

fn real_value(t: &Term) -> Option<f64> {
    number(t).filter(|v| v.im.abs() < 1e-18 * (1.0 + v.re.abs())).map(|v| v.re)
}

/// 文字 `e` の条件の行が決める範囲（端の開閉も）。条件が無ければ None
fn condition(page: &Page, e: &str) -> Option<(Span, [bool; 2])> {
    let (mut lo, mut hi): (Option<Term>, Option<Term>) = (None, None);
    let mut closed = [false, false];
    let mut any = false;
    let value = |x: &Expr| term_of(x, &[], page.params).ok().filter(|t| real_value(t).is_some());
    let higher = |a: &Option<Term>, b: &Term| a.as_ref().is_none_or(|a| real_value(a) <= real_value(b));
    let lower = |a: &Option<Term>, b: &Term| a.as_ref().is_none_or(|a| real_value(a) >= real_value(b));
    for l in &page.lines {
        if !names(l).iter().any(|n| n == e) || l.contains(['@', '⦃', '∣', '⇒', '⇔']) {
            continue;
        }
        // ε ∈ (0,1)
        let l = match crate::views::set_of_sets::split(l, |c| c == '∈')[..] {
            [x, s] if crate::views::set_of_sets::name_of(x).as_deref() == Some(e) => {
                let s = crate::views::set_of_sets::bare(s);
                let [a, b] = crate::views::set_of_sets::split(s.get(1..s.len() - 1).unwrap_or(""), |c| c == ',')[..] else { continue };
                let (p, q) = (if s.starts_with('[') { "<=" } else { "<" }, if s.ends_with(']') { "<=" } else { "<" });
                format!("{a}{p}{x}{q}{b}")
            }
            _ => l.clone(),
        };
        let Ok(chains) = crate::parser::parse_system_with(&l, &[]) else { continue };
        for c in &chains {
            let Some(at) = c.exprs.iter().position(|x| matches!(x, Expr::Var(n) if n == e)) else { continue };
            for (k, rel) in c.rels.iter().enumerate() {
                let (other, up) = if k == at { (&c.exprs[k + 1], matches!(rel, Rel::Lt | Rel::Le)) } else if k + 1 == at { (&c.exprs[k], matches!(rel, Rel::Gt | Rel::Ge)) } else { continue };
                if *rel == Rel::Eq || other.infinity_sign().is_some() {
                    continue;
                }
                let Some(t) = value(other) else { continue };
                any = true;
                let shut = matches!(rel, Rel::Le | Rel::Ge);
                if up && lower(&hi, &t) {
                    hi = Some(t);
                    closed[1] = shut;
                } else if !up && higher(&lo, &t) {
                    lo = Some(t);
                    closed[0] = shut;
                }
            }
        }
    }
    any.then_some((Span { lo, hi }, closed))
}

/// 被積分関数を、和の項ごとに (残り, 1 次式の因子とその指数) に
pub(crate) fn poles(f: &Term, center: &Term, reach: &Term) -> Option<Vec<Term>> {
    let mut out: Vec<Term> = Vec::new();
    let mut push = |p: Term| {
        if !out.iter().any(|q| vanish::vanishes(&sub(p.clone(), q.clone()))) {
            out.push(p);
        }
    };
    let moves = !free_of(f, "z");
    if !moves {
        residue::singular_points(f, "z", center, reach)?.into_iter().for_each(&mut push);
        return Some(out);
    }
    // 文字の残る式: 分母が z の 1 次式の積のとき
    for t in if let Term::Add(v) = f { v.clone() } else { vec![f.clone()] } {
        for g in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
            if !solve::contains(&g, "z") {
                continue;
            }
            match &g {
                Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0 && q.is_int()) => {
                    let c = solve::poly_in(b, "z")?;
                    match c.as_slice() {
                        [c0, c1] => push(neat(&neg(div(c0.clone(), c1.clone())))),
                        // z² + b z + c
                        [c0, c1, c2] => {
                            let root = pow(add(vec![mul(vec![c1.clone(), c1.clone()]), mul(vec![Term::int(-4), c0.clone(), c2.clone()])]), Term::rat(1, 2));
                            for s in [1, -1] {
                                push(neat(&div(add(vec![neg(c1.clone()), mul(vec![Term::int(s), root.clone()])]), mul(vec![Term::int(2), c2.clone()]))));
                            }
                        }
                        _ => return None,
                    }
                }
                g if entire(g) => {}
                _ => return None,
            }
        }
    }
    Some(out)
}

/// 分母の、z のいちばん高い次数の係数（0 になる文字の値では、特異点の数が変わる）
fn leading(f: &Term) -> Vec<Term> {
    match f {
        Term::Add(v) | Term::Mul(v) => v.iter().flat_map(leading).collect(),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0) => solve::poly_in(b, "z").filter(|c| c.len() > 1).and_then(|c| c.last().cloned()).filter(|c| !c.is_number()).into_iter().collect(),
        _ => Vec::new(),
    }
}

/// z のほかに文字があるか、無いか
fn free_of(f: &Term, z: &str) -> bool {
    let mut vars = Vec::new();
    solve::collect_syms(f, &mut vars);
    vars.iter().all(|v| v == z)
}

/// z の整関数か
fn entire(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(entire),
        Term::Pow(b, e) => e.as_rat().is_some_and(|q| q.is_int() && num::sign(q) >= 0) && entire(b) || **b == Term::Atom(Atom::E) && entire(e),
        Term::Fn(Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp, v) => v.iter().all(entire),
        t => !solve::contains(t, "z"),
    }
}

/// 留数（文字の残る式は、1 次式の因子を外して微分する）
pub(crate) fn residue_at(f: &Term, p: &Term) -> Option<Term> {
    if free_of(f, "z") && p.is_number() {
        return residue::residue(f, "z", p, &Budget::new(WORK)).ok()?;
    }
    let mut sum = Vec::new();
    for t in if let Term::Add(v) = f { v.clone() } else { vec![f.clone()] } {
        let (mut rest, mut order) = (Vec::new(), 0i64);
        for g in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
            let hit = match &g {
                Term::Pow(b, e) => e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(k).ok()).filter(|k| *k < 0 && vanish::vanishes(&neat(&diff::subst(b, "z", p)))).map(|k| (b, k)),
                _ => None,
            };
            match hit {
                Some((b, k)) => {
                    // 1 次式 c(z−p) か、2 次式 c(z−p)(z−q)
                    let c = solve::poly_in(b, "z")?;
                    let left = match c.as_slice() {
                        [_, c1] => c1.clone(),
                        [_, c1, c2] => add(vec![mul(vec![c2.clone(), add(vec![sym("z"), p.clone()])]), c1.clone()]),
                        _ => return None,
                    };
                    order += -k;
                    rest.push(pow(left, Term::int(k)));
                }
                None => rest.push(g),
            }
        }
        if order == 0 {
            continue;
        }
        let (mut g, mut fact) = (mul(rest), 1i64);
        for k in 1..order {
            g = diff::diff(&g, "z").ok()?;
            fact = fact.checked_mul(k)?;
        }
        let v = diff::subst_checked(&g, "z", p).ok()?;
        sum.push(mul(vec![v, Term::rat(1, fact as u64)]));
    }
    Some(neat(&add(sum)))
}

/// 範囲ごとの値
struct Cell {
    span: Span,
    value: Term,
}

struct Cases {
    cells: Vec<Cell>,
    /// 特異点が円の上に乗る文字の値
    edges: Vec<Term>,
    /// ここまでの値だけを調べた
    upto: Option<Term>,
}

/// 範囲の中の、有理数の点
fn inner(s: &Span) -> Option<Term> {
    let (a, b) = (s.lo.as_ref().map(|t| real_value(t)), s.hi.as_ref().map(|t| real_value(t)));
    let v = match (a, b) {
        (Some(a), Some(b)) => 0.5 * (a? + b?),
        (Some(a), None) => a?.floor() + 2.0,
        (None, Some(b)) => b?.ceil() - 2.0,
        (None, None) => 0.0,
    };
    num::rat_of_literal(v).map(Term::Num)
}

/// 積分の値を、文字 `e` の範囲ごとに
fn cases(page: &Page, whole: &str, e: &str, given: &Option<(Span, [bool; 2])>, claim: bool) -> Result<Option<Cases>, String> {
    page.with(whole, |t| {
        let expr = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Expr::Op { op, args } = &expr else { return Ok(None) };
        let [Expr::Var(z), Expr::Op { op: rel, args: sides }, Expr::Op { op: mode, .. }, body] = args.as_slice() else { return Ok(None) };
        if op != "intset" || z != "z" || rel != "rel:=" || mode != "mode:d_z" {
            return Ok(None);
        }
        let [l, r] = sides.as_slice() else { return Ok(None) };
        let (Expr::Call(Func::Abs, a), rad) = (match l { Expr::Call(Func::Abs, _) => (l, r), _ => (r, l) }) else { return Ok(None) };
        let letters = [("z", sym("z"), Props::NONE), (e, sym(e), Props::REAL)];
        let line = term_of(&a[0], &letters, page.params)?;
        let Some([c0, c1]) = solve::poly_in(&line, "z").and_then(|v| <[Term; 2]>::try_from(v).ok()) else { return Ok(None) };
        let (center, rad) = (neat(&neg(div(c0, c1.clone()))), term_of(rad, &letters, page.params)?);
        if !c1.is_number() {
            return Ok(None);
        }
        let rad = mul(vec![rad, pow(call(Func::Abs, vec![c1]), Term::int(-1))]);
        let f = term_of(body, &letters, page.params)?;
        if solve::contains(&rad, "z") {
            return Ok(None);
        }
        // 特異点を探す範囲: 文字の上の端での円（端が無ければ、広く）
        let hi = given.as_ref().and_then(|g| g.0.hi.clone());
        // 特異点が限り無く続く式の、調べる大きさ（文字がそのまま半径のとき）
        let low = given.as_ref().and_then(|g| g.0.lo.as_ref().and_then(real_value)).unwrap_or(0.0);
        let far = (claim && hi.is_none() && rad == sym(e)).then(|| Term::int((low.max(0.0) + 10.0).ceil() as i64));
        let trig = !free_of(&f, "z") || rational(&f);
        let far = far.filter(|_| !trig);
        let reach = match &hi {
            Some(h) => diff::subst_checked(&rad, e, h).ok().filter(|t| real_value(t).is_some()),
            None => None,
        };
        let reach = match reach {
            Some(r) => add(vec![r, Term::one()]),
            None if trig => Term::int(1000),
            // 等式の行は、始めの方の範囲だけを答える（[`Cases::upto`] で、そこまでと言う）
            None if far.is_some() => far.clone().unwrap_or_else(Term::one),
            None => return Err(format!("{} に上の端が無いと、円の中の特異点が限り無く増えるので、値を 1 つの式で書けません（0 < {} < 1 のような行を足してください）", crate::expand::screen_name(e), crate::expand::screen_name(e))),
        };
        let at = if center.is_number() { center.clone() } else { Term::zero() };
        let Some(points) = poles(&f, &at, &reach) else { return Ok(None) };
        let real = assume::Assumptions::new().with(e, Props::REAL);
        // |p − c|² − r²
        let mut gaps = Vec::new();
        for p in &points {
            let d = sub(p.clone(), center.clone());
            let bar = if let Some(v) = d.is_number().then(|| crate::exact::term::re_im(&d)).flatten() {
                sub(v.0, mul(vec![i(), v.1]))
            } else {
                assume::conjugate(&d, &real).ok_or("特異点と円の中心の距離を計算できません")?
            };
            gaps.push(neat(&commands::expand(&sub(mul(vec![d, bar]), mul(vec![rad.clone(), rad.clone()])))));
        }
        // 範囲を、|p − c|² = r² と r = 0 の点で分ける
        let mut cuts: Vec<(f64, Term, bool)> = Vec::new();
        let leads = leading(&f);
        for (g, edge) in gaps.iter().map(|g| (g, true)).chain([(&rad, false)]).chain(leads.iter().map(|g| (g, false))) {
            if !solve::contains(g, e) {
                continue;
            }
            let s = solve::solve(g, &Term::zero(), e, &Budget::new(WORK)).map_err(why)?;
            if s.all || !s.families.is_empty() || !s.spans.is_empty() {
                return Ok(None);
            }
            for p in s.points {
                let Some(v) = real_value(&p) else { return Ok(None) };
                // 半径が文字そのものなら、境目は中心と特異点の距離（√(4π²) でなく 2π）
                let p = if edge && rad == sym(e) {
                    points.iter().map(|q| neat(&call(Func::Abs, vec![sub(q.clone(), center.clone())]))).find(|d| real_value(d).is_some_and(|d| (d - v).abs() <= 1e-12 * (1.0 + v.abs()))).unwrap_or(p)
                } else {
                    p
                };
                match cuts.iter_mut().find(|c| (c.0 - v).abs() <= 1e-12 * (1.0 + v.abs())) {
                    Some(c) => c.2 |= edge,
                    None => cuts.push((v, p, edge)),
                }
            }
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut whole, shut) = given.clone().unwrap_or((Span { lo: None, hi: None }, [false; 2]));
        if far.is_some() {
            whole.hi = far.clone();
        }
        let (lo, hi) = (whole.lo.as_ref().and_then(real_value).unwrap_or(f64::NEG_INFINITY), whole.hi.as_ref().and_then(real_value).unwrap_or(f64::INFINITY));
        if lo >= hi {
            return Err("文字の条件に合う値がありません".into());
        }
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * (1.0 + a.abs());
        let mut marks: Vec<Option<Term>> = vec![whole.lo.clone()];
        let mut edges = Vec::new();
        for (v, t, edge) in &cuts {
            let on_end = shut[0] && near(*v, lo) || shut[1] && near(*v, hi);
            if *v > lo && *v < hi && !near(*v, lo) && !near(*v, hi) {
                marks.push(Some(t.clone()));
                if *edge {
                    edges.push(t.clone());
                }
            } else if *edge && on_end {
                edges.push(t.clone());
            }
        }
        marks.push(whole.hi.clone());
        let mut cells: Vec<Cell> = Vec::new();
        for w in marks.windows(2) {
            let span = Span { lo: w[0].clone(), hi: w[1].clone() };
            let Some(v) = inner(&span) else { return Ok(None) };
            let sign = |t: &Term| -> Option<f64> { real_value(&diff::subst_checked(t, e, &v).ok()?) };
            match sign(&rad) {
                Some(r) if r > 0.0 => {}
                Some(_) => continue,
                None => return Ok(None),
            }
            let mut list = Vec::new();
            for (p, g) in points.iter().zip(&gaps) {
                match sign(g) {
                    Some(d) if d < 0.0 => list.push(residue_at(&f, p).ok_or("留数を計算できません")?),
                    Some(d) if d > 0.0 => {}
                    // 分けた範囲の中で 0 のまま（いつも円の上）
                    _ => return Err("どの半径でも、円の上に特異点があります".into()),
                }
            }
            let value = neat(&commands::expand(&mul(vec![Term::int(2), Term::Atom(Atom::Pi), i(), add(list)])));
            cells.push(Cell { span, value });
        }
        // 円でなくなった範囲の端の、乗る値は言わない
        edges.retain(|t| diff::subst_checked(&rad, e, t).ok().and_then(|r| real_value(&r)).is_some_and(|r| r > 1e-12));
        if cells.is_empty() {
            return Err("条件に合う円（半径が正）がありません".into());
        }
        Ok(Some(Cases { cells, edges, upto: far }))
    })
}

/// 三角関数の無い、極が有限個の式か
fn rational(t: &Term) -> bool {
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().all(rational),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0) => solve::poly_in(b, "z").is_some() || !solve::contains(b, "z"),
        Term::Pow(b, _) => entire(t) || rational(b),
        t => entire(t),
    }
}

/// 範囲の文「0 < r < 1」
fn place(s: &Span, e: &str) -> String {
    let e = crate::expand::screen_name(e);
    match (&s.lo, &s.hi) {
        (Some(a), Some(b)) => format!("{} < {e} < {}", words(a), words(b)),
        (Some(a), None) => format!("{e} > {}", words(a)),
        (None, Some(b)) => format!("{e} < {}", words(b)),
        (None, None) => format!("どの {e}"),
    }
}

/// 値の同じ、となりの範囲をまとめる（間に特異点の乗る値があれば、まとめない）
fn joined(c: Cases) -> Cases {
    let mut out: Vec<Cell> = Vec::new();
    for cell in c.cells {
        let edge = cell.span.lo.as_ref().is_some_and(|t| c.edges.contains(t));
        match out.last_mut() {
            Some(last) if !edge && last.span.hi == cell.span.lo && vanish::vanishes(&sub(last.value.clone(), cell.value.clone())) => last.span.hi = cell.span.hi,
            _ => out.push(cell),
        }
    }
    Cases { cells: out, edges: c.edges, upto: c.upto }
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, line) in rows.iter().enumerate().filter(|(_, l)| l.contains("@intset(") && l.contains("abs(") && l.contains("d_z")) {
        let line = line.trim();
        if line.contains(['⇒', '⇔', '∣', '∧', '∨']) || line.contains("@forall") {
            continue;
        }
        let Some((a, b)) = find(line) else { continue };
        let whole = &line[a..b];
        // 値の決まっていない文字が、ちょうど 1 つ
        let open: Vec<String> = names(whole).into_iter().filter(|n| n != "z" && !n.starts_with("d_") && !n.starts_with("absd_") && page.free(n) && !matches!(n.as_str(), "x" | "y")).collect();
        let [e] = open.as_slice() else { continue };
        // 内側の周回積分の文字 ∮_{|z|=1}∮_{|w|=1} … dw dz は、決まっていない文字でない（crate::textbook の complex_volumes/loops.rs）
        if called(whole, e) || whole.contains(&format!("@intset(({})", crate::views::written(e))) {
            continue;
        }
        let given = condition(page, e);
        // $\lvert a\rvert<1$ の行があれば、a は複素数。その条件の下で（complex_given/quantified.rs）
        let sized = format!("abs({})", crate::views::written(e));
        if given.is_none() && page.lines.iter().any(|l| !l.contains('@') && l.contains(['<', '>', '≤', '≥']) && tight(l).contains(&sized)) {
            continue;
        }
        // 範囲の行が無い値の行・場合分けとの等式は、スライダーのある行と同じ、範囲ごとの表（crate::limits_state の loops）で答える
        if given.is_none() && (sides(line).is_none() || line.contains("@cases(")) {
            continue;
        }
        let Some(c) = cases(page, whole, e, &given, sides(line).is_some() && !line.contains("@cases("))? else { continue };
        let c = joined(c);
        let screen = crate::expand::screen_name(e);
        let mut told = Told::default();
        if given.is_none() && c.cells.iter().any(|c| c.span.lo.as_ref().and_then(real_value).is_none_or(|v| v < 0.0)) {
            told.note(format!("{screen} は実数として、場合に分けました"));
        }
        told.uses(names(whole).into_iter().filter(|n| page.taken(n)));
        let edges = if c.edges.is_empty() { String::new() } else { format!("{screen} = {} では、特異点が円の上にあるので決まりません", c.edges.iter().map(words).collect::<Vec<_>>().join(", ")) };
        // 1 つに決まる: 値に直す
        if let ([one], true, true) = (c.cells.as_slice(), c.edges.is_empty() && c.upto.is_none(), given.is_some() || c.cells.len() == 1) {
            let of = place(&one.span, e);
            told.note(match &given {
                Some(_) => format!("{of} のどの {screen} でも同じ計算です（円の中の特異点の留数の和）"),
                None => format!("{of} でこの値です（円の中の特異点の留数の和）"),
            });
            let t = format!("{}{}{}", &line[..a], text(&one.value), &line[b..]);
            if free_letter(&one.value, e) {
                edit.rows.push((r, t, told));
                continue;
            }
        }
        // 範囲ごとに、行の全体を計算する
        let put = |v: &Term| format!("{}{}{}", &line[..a], text(v), &line[b..]);
        let letters = [(e.as_str(), sym(e), Props::REAL)];
        if sides(line).is_some() {
            let mut good = Vec::new();
            let mut bad = Vec::new();
            for cell in &c.cells {
                let t = put(&cell.value);
                let (l, m) = sides(&t).ok_or("等式を読めません")?;
                let d = commands::expand(&sub(page.term(l, &letters)?, page.term(m, &letters)?));
                if vanish::vanishes(&d) {
                    good.push(place(&cell.span, e));
                } else if at_sample(&d, e, &cell.span) {
                    bad.push(format!("{} では積分は {}", place(&cell.span, e), words(&cell.value)));
                } else {
                    return Err("真偽を決められません".into());
                }
            }
            let mut tail = if edges.is_empty() { String::new() } else { format!("。{edges}") };
            if let Some(t) = &c.upto {
                tail.push_str(&format!("。円の中の特異点は限り無く増えるので、{screen} < {} の範囲だけを調べました", words(t)));
            }
            let kind = match (good.is_empty(), bad.is_empty()) {
                (true, _) => format!("成り立たない（偽）。{}{tail}", bad.join("、")),
                (false, true) => format!("{} のとき成り立つ（真）{tail}", good.join("、")),
                _ => format!("{} のときだけ成り立つ（真）。{}{tail}", good.join("、"), bad.join("、")),
            };
            edit.rows.push((r, said(kind, String::new()), told));
            continue;
        }
        if crate::views::set_of_sets::split(line, |c| "=<>≠∈".contains(c)).len() > 1 {
            continue;
        }
        let mut list = Vec::new();
        for cell in &c.cells {
            list.push((place(&cell.span, e), neat(&page.term(&put(&cell.value), &letters)?)));
        }
        let kind = list.iter().map(|(p, v)| format!("{p} のとき {}", words(v))).chain((!edges.is_empty()).then_some(edges)).collect::<Vec<_>>().join("、");
        let tex = if let [(_, v)] = list.as_slice() { latex(v) } else { String::new() };
        edit.rows.push((r, said(kind, tex), told));
    }
    Ok(edit)
}

fn free_letter(t: &Term, e: &str) -> bool {
    !solve::contains(t, e)
}

/// 範囲の中の点で、0 でないか
fn at_sample(d: &Term, e: &str, s: &Span) -> bool {
    inner(s).and_then(|v| diff::subst_checked(d, e, &v).ok()).filter(|t| t.is_number()).is_some_and(|t| crate::exact::ball::value(&t, 160).is_ok_and(|v| !v.contains_zero()))
}
