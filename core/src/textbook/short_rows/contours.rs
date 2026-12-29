//! 別の行で決めた曲線 $C$・縁 $\partial D$ の上の $\oint_C\frac{f(z)}{z-a}\,dz$ を、決めていない $a$ の場所ごとに。
//!
//! - 曲線は、名前の行から円か楕円を読む（$C\colon\lvert z\rvert=2$・$C(t)=2e^{it}$・$C\colon x^2+y^2=4$・$D=\{\lvert z\rvert\le2\}$ の縁・$C=\partial D$）
//! - 特異点が中にあるかは $a$ で決まる。円なら $\lvert a\rvert<2$ のような条件で、ほかの曲線なら「$C$ の内側」で分け、中の留数の和を書く
//! - $a$ は複素数。曲線の上に乗る $a$ では、積分が決まらないと言う。$\lvert a\rvert<1$ のような条件の行があれば、合う場合だけ

use super::{answered, shown, Edit};
use crate::complex_rows::circles::{poles, residue_at};
use crate::complex_rows::{self, Page, Told};
use crate::exact::assume::Props;
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use crate::exact::{commands, diff, solve, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use num_complex::Complex64;

/// 1 周する曲線
#[derive(Debug, Clone)]
enum Curve {
    Circle { center: Term, radius: Term },
    /// 楕円: 2 次式 $q(x,y)<0$ が内側
    Oval(Term),
}

/// 曲線と、反時計回りか
type Loop = (Curve, bool);

fn sym(n: &str) -> Term {
    Term::Sym(n.into())
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

/// $\lvert\alpha z+\beta\rvert=R$ の円
fn circle(line: &Term, r: &Term) -> Option<Curve> {
    let c = solve::poly_in(line, "z")?;
    let [c0, c1] = c.as_slice() else { return None };
    if !c1.is_number() || !c0.is_number() {
        return None;
    }
    let radius = complex_rows::neat(&div(r.clone(), call(Func::Abs, vec![c1.clone()])));
    let center = complex_rows::neat(&neg(div(c0.clone(), c1.clone())));
    (complex_rows::number(&radius)?.re > 0.0).then_some(Curve::Circle { center, radius })
}

/// 等式・不等式 `E ? R` の境目の曲線。外側の条件（$\lvert z\rvert\ge2$）は、有界でないので読まない
fn border(cond: &str, page: &Page) -> Option<Curve> {
    let s = Scan::new(cond)?;
    let cut = s.find_outside(|t| matches!(t, Tok::Rel(_)))?;
    let Some(Tok::Rel(rel)) = s.tok(cut) else { return None };
    if s.find_outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Sym(_))) != Some(cut) || (cut + 1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_)))) {
        return None;
    }
    let (mut l, mut r) = (s.chars(0, s.start(cut)), s.chars(s.end(cut), s.len()));
    match rel {
        Rel::Gt | Rel::Ge => std::mem::swap(&mut l, &mut r),
        _ => {}
    }
    // |E| = R
    let one = Scan::new(&l)?;
    if one.tok(0) == Some(&Tok::Func(Func::Abs)) && one.close(1)? + 1 == one.len_tokens() {
        let inner = one.chars(one.end(1), one.start(one.len_tokens() - 1));
        let line = page.term(&inner, &[("z", sym("z"), Props::NONE), ("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL)]).ok()?;
        if !solve::contains(&line, "x") && !solve::contains(&line, "y") {
            return circle(&line, &page.term(&r, &[]).ok()?);
        }
        return None;
    }
    // 2 次式
    let real = [("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL)];
    let q = commands::expand(&sub(page.term(&l, &real).ok()?, page.term(&r, &real).ok()?));
    let part = |a: usize, b: usize| -> Option<f64> {
        let c = solve::poly_in(&q, "x")?.get(a).cloned().unwrap_or_else(Term::zero);
        let c = solve::poly_in(&c, "y")?.get(b).cloned().unwrap_or_else(Term::zero);
        complex_rows::number(&c).map(|v| v.re).or_else(|| c.is_zero().then_some(0.0))
    };
    let high = solve::poly_in(&q, "x")?.len() <= 3 && solve::poly_in(&q, "y")?.len() <= 3 && part(2, 1)? == 0.0 && part(1, 2)? == 0.0 && part(2, 2)? == 0.0;
    let (a, b, c, d, e, f) = (part(2, 0)?, part(1, 1)?, part(0, 2)?, part(1, 0)?, part(0, 1)?, part(0, 0)?);
    if !high || a <= 0.0 || 4.0 * a * c - b * b <= 0.0 {
        return None;
    }
    // 中心での値が負なら、点でも空でもない
    let det = 4.0 * a * c - b * b;
    let (x, y) = ((b * e - 2.0 * c * d) / det, (b * d - 2.0 * a * e) / det);
    let low = a * x * x + b * x * y + c * y * y + d * x + e * y + f;
    if low >= 0.0 {
        return None;
    }
    if a == c && b == 0.0 {
        // 円に直す
        let t = |a: usize, b: usize| solve::poly_in(&q, "x").and_then(|v| v.get(a).cloned()).and_then(|v| solve::poly_in(&v, "y")).and_then(|v| v.get(b).cloned()).unwrap_or_else(Term::zero);
        let lead = t(2, 0);
        let half = |v: Term| commands::expand(&div(v, mul(vec![Term::int(2), lead.clone()])));
        let (p, q0) = (half(t(1, 0)), half(t(0, 1)));
        let r2 = commands::expand(&add(vec![mul(vec![p.clone(), p.clone()]), mul(vec![q0.clone(), q0.clone()]), neg(div(t(0, 0), lead.clone()))]));
        return Some(Curve::Circle { center: complex_rows::neat(&neg(add(vec![p, mul(vec![i(), q0])]))), radius: complex_rows::neat(&pow(r2, Term::rat(1, 2))) });
    }
    Some(Curve::Oval(q))
}

/// 名前 `from` を `to` に替えた文
fn renamed(text: &str, from: &str, to: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for k in s.uses(from) {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(to);
        at = s.end(k);
    }
    out.push_str(&s.chars(at, s.len()));
    out
}

/// 積分の変数を z にそろえた行（$\oint_C\frac{dw}{w-a}$・$\zeta$ でも）
fn in_z(line: &str) -> String {
    let own = || {
        let v = line.split_once("; {d_")?.1.split_once('}')?.0;
        let s = Scan::new(line)?;
        (v != "z" && s.uses(v).next().is_some() && s.uses("z").next().is_none()).then(|| renamed(&line.replace(&format!("{{d_{v}}}"), "{d_z}"), v, "z"))
    };
    own().unwrap_or_else(|| line.into())
}

/// 名前 `n` の曲線（`edge` なら、集合 n の縁）
fn named(n: &str, edge: bool, page: &Page, depth: usize) -> Option<Loop> {
    use crate::views::set_of_sets::{bare, braced, name_of, split};
    if depth > 6 {
        return None;
    }
    if let Some(right) = page.value(n) {
        let r = bare(right.trim());
        if let Some(d) = r.strip_prefix('∂').filter(|_| !edge) {
            return named(&name_of(bare(d))?, true, page, depth + 1);
        }
        let inner = braced(r)?;
        let [v, cond] = split(inner, |c| c == '∣')[..] else { return None };
        // {w ∣ |w−i|=2} の w も z と同じ
        let cond = &match name_of(v) {
            Some(v) if v != "z" => renamed(cond, &v, "z"),
            _ => cond.to_string(),
        };
        let related = |c: &str| {
            let closed = c.contains('<') || c.contains('>');
            (closed == edge).then(|| border(c, page))?
        };
        // (z∈ℂ)∧(abs(z)=1)
        let parts: Vec<&str> = split(cond, |c| c == '∧' || c == ',').into_iter().map(bare).filter(|p| !p.contains('∈')).collect();
        let [one] = parts.as_slice() else { return None };
        return related(one).map(|c| (c, true));
    }
    if edge {
        return None;
    }
    // C(t) = c + R e^{±it}
    let (args, right) = page.function(n)?;
    let [t] = args.as_slice() else { return None };
    let (value, range) = match right.trim().strip_prefix("@cases(").and_then(|r| r.strip_suffix(')')) {
        Some(r) => split(r, |c| c == ',')[..].first().zip(split(r, |c| c == ',').get(1)).map(|(a, b)| (a.to_string(), Some(b.to_string())))?,
        None => (right.clone(), None),
    };
    if let Some(r) = range {
        let r: String = r.chars().filter(|c| !c.is_whitespace()).collect();
        if r != format!("0<={t}<=2pi") && r != format!("0<={t}<2pi") {
            return None;
        }
    }
    let f = page.term(&value, &[(t.as_str(), sym(t), Props::REAL)]).ok()?;
    let at = |k: i64| diff::subst_checked(&f, t, &mul(vec![Term::rat(k, 4), Term::Atom(Atom::Pi)])).ok().map(|v| commands::expand(&v));
    // 0・π の中点が中心。4 点と、式そのものを確かめる
    let (p, q, s) = (at(0)?, at(4)?, at(2)?);
    let center = complex_rows::neat(&mul(vec![Term::rat(1, 2), add(vec![p.clone(), q])]));
    let arm = commands::expand(&sub(p, center.clone()));
    for sign in [1, -1] {
        let turn = pow(Term::Atom(Atom::E), mul(vec![Term::int(sign), i(), sym(t)]));
        let same = (0..8).all(|k| {
            let d = at(k).map(|v| {
                let w = diff::subst_checked(&add(vec![center.clone(), mul(vec![arm.clone(), turn.clone()])]), t, &mul(vec![Term::rat(k, 4), Term::Atom(Atom::Pi)]));
                w.is_ok_and(|w| vanish::vanishes(&commands::expand(&sub(v, w))))
            });
            d == Some(true)
        });
        // 三角多項式としても同じか: 差を式のまま
        let gap = commands::expand(&sub(f.clone(), add(vec![center.clone(), mul(vec![arm.clone(), turn])])));
        if same && (vanish::vanishes(&gap) || complex_rows::neat(&gap).is_zero()) {
            let radius = complex_rows::neat(&call(Func::Abs, vec![arm.clone()]));
            let _ = &s;
            return (complex_rows::number(&radius)?.re > 0.0).then_some((Curve::Circle { center, radius }, sign > 0));
        }
    }
    None
}

/// 積分 1 つ
struct Integral {
    from: usize,
    to: usize,
    name: String,
    curve: Loop,
    body: String,
}

fn find(line: &str, page: &Page) -> Option<Integral> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "intset"))?;
    let end = s.close(k + 1)?;
    let whole = s.chars(s.end(k + 1), s.start(end));
    let parts = crate::views::set_of_sets::split(&whole, |c| c == ';');
    let [over, mode] = parts[..] else { return None };
    if s.tok(end + 1) != Some(&Tok::LParen) {
        return None;
    }
    let last = s.close(end + 1)?;
    let mut body = s.chars(s.start(end + 1), s.end(last));
    match mode.trim() {
        "{d_z}" => {}
        // dz を分子に書いた形
        "{form}" => {
            let t = Scan::new(&body)?;
            let spots: Vec<usize> = (0..t.len_tokens()).filter(|j| matches!(t.tok(*j), Some(Tok::Var(v)) if v == "dz") || matches!((t.tok(*j), t.tok(j + 1)), (Some(Tok::Var(d)), Some(Tok::Var(z))) if d == "d" && z == "z")).collect();
            let [at] = spots[..] else { return None };
            let to = if matches!(t.tok(at), Some(Tok::Var(v)) if v == "dz") { at } else { at + 1 };
            // 分子の dz: そこを 1 に
            body = format!("{}1{}", t.chars(0, t.start(at)), t.chars(t.end(to), t.len()));
        }
        _ => return None,
    }
    let over = over.trim();
    let (name, edge) = match over.split_once('∈') {
        None => match over.strip_prefix('∂') {
            Some(d) => (crate::views::set_of_sets::name_of(crate::views::set_of_sets::bare(d))?, true),
            None => (crate::views::set_of_sets::name_of(over)?, false),
        },
        Some((_, d)) => match d.trim().strip_prefix('∂') {
            Some(d) => (crate::views::set_of_sets::name_of(crate::views::set_of_sets::bare(d))?, true),
            None => (crate::views::set_of_sets::name_of(d)?, false),
        },
    };
    let curve = named(&name, edge, page, 0)?;
    Some(Integral { from: s.start(k), to: s.end(last), name: if edge { format!("∂{}", shown(&name)) } else { shown(&name) }, curve, body })
}

/// 特異点の、中か外かの条件
struct Gate {
    /// 中にあるときの文・外・上
    inside: String,
    outside: String,
    on: String,
    points: Vec<Term>,
    /// 動かす文字
    letter: String,
}

fn value_at(t: &Term, a: &str, v: Complex64) -> Option<Complex64> {
    let part = |x: f64| crate::exact::num::rat_of_literal(x).map(Term::Num);
    let v = add(vec![part(v.re)?, mul(vec![part(v.im)?, i()])]);
    complex_rows::number(&commands::expand(&diff::subst_checked(t, a, &v).ok()?))
}

/// 点が曲線の中か（1 なら中、−1 なら外、0 なら上）
fn side(c: &Curve, p: Complex64) -> Option<i32> {
    let d = match c {
        Curve::Circle { center, radius } => (p - complex_rows::number(center)?).norm() - complex_rows::number(radius)?.re,
        Curve::Oval(q) => {
            let at = |t: &Term, x: &str, v: f64| Some(diff::subst(t, x, &Term::Num(crate::exact::num::rat_of_literal(v)?)));
            complex_rows::number(&at(&at(q, "x", p.re)?, "y", p.im)?).map_or(0.0, |v| v.re)
        }
    };
    Some(if d.abs() < 1e-9 { 0 } else if d < 0.0 { 1 } else { -1 })
}

/// 特異点 `p` の条件の文
fn gate(c: &Curve, p: &Term, a: &str, name: &str) -> Gate {
    let w = |t: &Term| super::words(&complex_rows::neat(t));
    if let Curve::Circle { center, radius } = c {
        // p = αa + β なら、a の条件に
        let (q, r) = match solve::poly_in(p, a).as_deref() {
            Some([b, k]) if k.is_number() => {
                let q = add(vec![sym(a), complex_rows::neat(&div(sub(b.clone(), center.clone()), k.clone()))]);
                (q, complex_rows::neat(&div(radius.clone(), call(Func::Abs, vec![k.clone()]))))
            }
            _ => (sub(p.clone(), center.clone()), radius.clone()),
        };
        let size = format!("|{}|", w(&q));
        return Gate { inside: format!("{size} < {}", w(&r)), outside: format!("{size} > {}", w(&r)), on: format!("{size} = {}", w(&r)), points: vec![p.clone()], letter: a.into() };
    }
    let q = w(p);
    Gate { inside: format!("{q} が {name} の内側"), outside: format!("{q} が {name} の外側"), on: format!("{q} が {name} の上"), points: vec![p.clone()], letter: a.into() }
}

/// 条件の行 `abs(a)<1` に合うか
fn allowed(page: &Page, a: &str, v: Complex64) -> bool {
    page.lines.iter().filter(|l| l.contains(['<', '>']) && !l.contains(['⦃', '∣', '@', '⇒'])).all(|l| {
        let Some(s) = Scan::new(l) else { return true };
        if !s.names().iter().all(|n| n == a) || s.names().is_empty() {
            return true;
        }
        let Ok(chains) = crate::parser::parse_system_with(l, &[]) else { return true };
        chains.iter().all(|c| {
            let at: Option<Vec<f64>> = c.exprs.iter().map(|e| complex_rows::term_of(e, &[(a, sym(a), Props::NONE)], page.params).ok().and_then(|t| if solve::contains(&t, a) { value_at(&t, a, v) } else { complex_rows::number(&t) }).filter(|v| v.im.abs() < 1e-12).map(|v| v.re)).collect();
            at.is_some_and(|v| c.rels.iter().enumerate().all(|(k, r)| match r {
                Rel::Lt => v[k] < v[k + 1],
                Rel::Le => v[k] <= v[k + 1],
                Rel::Gt => v[k] > v[k + 1],
                Rel::Ge => v[k] >= v[k + 1],
                Rel::Eq => (v[k] - v[k + 1]).abs() < 1e-9,
            }))
        })
    })
}

/// $a$ の平面の円（中心・半径）: 条件 $\lvert\alpha a+\beta\rvert<R$ の境目と、特異点が曲線に乗る $a$
fn rings(page: &Page, a: &str, curve: &Curve, gates: &[Gate]) -> (Vec<(Complex64, f64)>, Vec<(Complex64, f64)>) {
    let ring = |t: &Term, center: Complex64, radius: f64| {
        let c = solve::poly_in(t, a)?;
        let [b, k] = c.as_slice() else { return None };
        let (b, k) = (complex_rows::number(b)?, complex_rows::number(k)?);
        (k.norm() > 0.0 && radius > 0.0).then(|| ((center - b) / k, radius / k.norm()))
    };
    let mut conds = Vec::new();
    for l in page.lines.iter().filter(|l| l.contains("abs(") && l.contains(['<', '>']) && !l.contains(['⦃', '∣', '@', '⇒'])) {
        let Some(s) = Scan::new(l) else { continue };
        let Some(open) = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Func(Func::Abs)))).map(|k| k + 1) else { continue };
        let Some(end) = s.close(open) else { continue };
        let Ok(inner) = page.term(&s.chars(s.end(open), s.start(end)), &[(a, sym(a), Props::NONE)]) else { continue };
        // 両側の数
        for part in crate::views::set_of_sets::split(l, |c| matches!(c, '<' | '>' | '=')) {
            let r = page.term(part, &[]).ok().and_then(|t| complex_rows::number(&t));
            conds.extend(r.and_then(|r| ring(&inner, Complex64::new(0.0, 0.0), r.re)));
        }
    }
    let mut edges = Vec::new();
    if let Curve::Circle { center, radius } = curve {
        if let (Some(c), Some(r)) = (complex_rows::number(center), complex_rows::number(radius)) {
            edges.extend(gates.iter().filter(|g| g.letter == a).flat_map(|g| &g.points).filter_map(|p| ring(p, c, r.re)));
        }
    }
    (conds, edges)
}

/// 調べる $a$: 粗い格子と、どの円についても、中心・境目のすぐ内と外（ほかの円の中心の向きを必ず入れる）
fn samples(far: f64, all: &[(Complex64, f64)]) -> Vec<Complex64> {
    let steps = 6i32;
    let mut out: Vec<Complex64> = (-steps..=steps).flat_map(|p| (-steps..=steps).map(move |q| Complex64::new(f64::from(p) * 0.547 * far + 0.011, f64::from(q) * 0.547 * far + 0.007))).collect();
    for (c, r) in all {
        out.push(*c + Complex64::new(1e-3 * r, 0.7e-3 * r));
        let mut angles: Vec<f64> = (0..24).map(|k| f64::from(k) * std::f64::consts::TAU / 24.0 + 0.013).collect();
        for (d, _) in all.iter().filter(|o| (o.0 - c).norm() > 1e-12) {
            let t = (d - c).arg();
            angles.extend([t, t + std::f64::consts::PI]);
        }
        out.extend(angles.iter().flat_map(|t| [1.0 - 1e-4, 1.0 + 1e-4].map(|s| *c + Complex64::from_polar(r * s, *t))));
    }
    out
}

/// $\pm\sqrt{a^2}$ の組は $\pm a$ と同じ
fn unrooted(t: &Term) -> Term {
    match t {
        Term::Pow(p, e) if **e == Term::rat(1, 2) => match &**p {
            Term::Pow(q, two) if **two == Term::int(2) => (**q).clone(),
            _ => t.clone(),
        },
        Term::Add(v) => add(v.iter().map(unrooted).collect()),
        Term::Mul(v) => mul(v.iter().map(unrooted).collect()),
        _ => t.clone(),
    }
}

/// 「… のとき」（かなの後ろは空けない）
fn when(place: &str) -> String {
    if place.ends_with(|c: char| c.is_ascii()) { format!("{place} のとき") } else { format!("{place}のとき") }
}

/// 半径の決まっていない円 $C\colon\lvert z\rvert=R$ の行なら、円の式を積分の下に入れた文（場合分けは、円を直に書いた行の道が答える）
fn with_circle(line: &str, page: &Page) -> Option<String> {
    let at = line.find("@intset(")? + "@intset(".len();
    let (name, rest) = line[at..].split_once(';')?;
    let right = page.value(&crate::views::set_of_sets::name_of(name)?)?;
    let inner = crate::views::set_of_sets::braced(right.trim())?;
    let [_, cond] = crate::views::set_of_sets::split(inner, |c| c == '∣')[..] else { return None };
    let s = Scan::new(cond)?;
    let open = s.names().iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z") && page.free(n));
    (open && cond.trim_start().starts_with("abs(") && !cond.contains(['∧', ',', '<', '>'])).then(|| format!("{}(z),{};{rest}", &line[..at], cond.trim()))
}

/// 条件つきの主張 1 つ: 条件の行と、等式
type Case = (Vec<String>, String);

/// $\forall a\in\mathbb C\ (\lvert a\rvert<2\Rightarrow\oint=2\pi i)$・$\oint=2\pi i\ (\lvert a\rvert<2)$・$\oint=\begin{cases}\dots\end{cases}$ を、条件つきの等式の並びに。
/// 条件は $\lvert a-c\rvert$ の大きさだけ
fn conditioned(line: &str) -> Option<Vec<Case>> {
    let (q, body) = super::quantified(line);
    if q.iter().any(|x| x.exists || x.range.as_deref().is_some_and(|r| r != "ℂ")) {
        return None;
    }
    let size = |t: &str| {
        let t = crate::views::set_of_sets::bare(t.trim()).trim().to_string();
        (t.starts_with("abs(") && t.contains(['<', '>']) && !t.contains([',', '∧', '∨', '@'])).then_some(t)
    };
    let claim = |t: &str| t.matches("@intset(").count() == 1 && !t.contains(['⇒', '⇔', '∧', '∨']);
    if let Some((c, e)) = super::implication(&body) {
        return if claim(&e) { Some(vec![(vec![size(&c)?], e)]) } else { None };
    }
    let sides = crate::views::set_of_sets::split(&body, |c| c == '=');
    if let [l, r] = sides[..] {
        if let Some(inner) = r.trim().strip_prefix("@cases(").and_then(|t| t.strip_suffix(')')) {
            let mut out = Vec::new();
            for part in crate::views::set_of_sets::split(inner, |c| c == ';') {
                let [v, c] = crate::views::set_of_sets::split(part, |c| c == ',')[..] else { return None };
                out.push((vec![size(c)?], format!("{}={}", l.trim(), v.trim())));
            }
            return claim(l).then_some(out);
        }
    }
    let v = super::pieces(&body);
    let (e, conds) = v.split_first()?;
    if conds.is_empty() && q.is_empty() || !claim(e) || !e.contains('=') {
        return None;
    }
    Some(vec![(conds.iter().map(|c| size(c)).collect::<Option<_>>()?, e.clone())])
}

/// 条件つきの主張の行の答え
fn judged(line: &str, page: &Page) -> Option<(String, Told)> {
    let cases = conditioned(line)?;
    let mut told = Told::default();
    let mut good = Vec::new();
    for (conds, claim) in &cases {
        let mut lines: Vec<String> = page.lines.iter().filter(|l| *l != line).cloned().collect();
        lines.extend(conds.iter().cloned());
        let own = Page { lines, params: page.params };
        let edit = read(&own, &[claim.clone()]).ok()?;
        let (_, t, more) = edit.rows.into_iter().next()?;
        let kind = crate::derivatives::answered(&t)?.kind;
        told.uses(more.names);
        let place = conds.iter().map(|c| c.replace("abs(", "|").replace(')', "|").replace("<=", " ≤ ").replace(">=", " ≥ ").replace('<', " < ").replace('>', " > ")).collect::<Vec<_>>().join("、");
        if kind.starts_with("成り立つ（真）") && kind.contains("決まりません") {
            // 範囲の中に、積分の決まらない a がある
            let why = kind.trim_start_matches("成り立つ（真）").trim_matches(['（', '）']).to_string();
            return Some((answered(format!("真か偽か決まりません。{why}。ほかの {place} では成り立ちます"), "", None), told));
        }
        if kind.starts_with("成り立つ（真）") {
            good.push(place);
        } else if kind.starts_with("成り立たない（偽）") {
            let place = if place.is_empty() { String::new() } else { format!("（条件 {place} の下）") };
            return Some((answered(format!("{kind}{place}"), "", None), told));
        } else if kind.contains("だけ成り立つ（真）") {
            // 一部の a だけで成り立つ主張は、「どの a でも」では偽
            return Some((answered(format!("成り立たない（偽）。どの場所でもではなく、{}", kind.replace("成り立つ（真）", "成り立つ")), "", None), told));
        } else {
            return None;
        }
    }
    let on = good.iter().filter(|g| !g.is_empty()).cloned().collect::<Vec<_>>().join(" と ");
    Some((answered(if on.is_empty() { "成り立つ（真）".to_string() } else { format!("成り立つ（真）。{on} の、どの場所でも") }, "", None), told))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        // 積分の文字の条件の行 |a|<1（使う積分の行が一覧にあるときだけ）
        if row.trim_start().starts_with("abs(") && !row.contains("@intset(") {
            let own = Scan::new(row).map(|s| s.names()).unwrap_or_default();
            if let ([a], true) = (own.as_slice(), row.contains(['<', '>'])) {
                if page.free(a) && !matches!(a.as_str(), "x" | "y" | "z") && page.lines.iter().any(|l| l.contains("@intset(") && l.contains("; {d_") && Scan::new(l).is_some_and(|s| s.uses(a).next().is_some())) {
                    edit.rows.push((r, answered(format!("{} の条件（この文字を使う積分の行が、この範囲で答えます）", shown(a)), "", None), Told::default()));
                }
            }
            continue;
        }
        let turned = if row.contains("@intset(") { in_z(row.trim()) } else { row.trim().to_string() };
        let line = turned.as_str();
        if line.contains("@intset(") && line.contains("{d_z}") {
            if let Some((t, told)) = judged(line, page) {
                edit.rows.push((r, t, told));
                continue;
            }
        }
        if !line.contains("@intset(") || !(line.contains("{d_z}") || line.contains("{form}")) || line.contains(['⇒', '⇔', '⦃', '∧', '∨']) || line.matches("@intset(").count() != 1 {
            continue;
        }
        let used = Scan::new(line).map(|s| s.names()).unwrap_or_default();
        let open: Vec<&String> = used.iter().filter(|n| !matches!(n.as_str(), "z" | "x" | "y" | "t" | "dz" | "d" | "form") && !n.starts_with("d_") && page.free(n)).collect();
        if open.is_empty() {
            if let Some(t) = with_circle(line, page) {
                let mut told = Told::default();
                told.uses(used.iter().filter(|n| page.taken(n)).cloned());
                edit.rows.push((r, t, told));
            }
            continue;
        }
        if open.len() > 2 {
            continue;
        }
        let Some(f) = find(line, page) else { continue };
        let called = |a: &String| Scan::new(&f.body).is_some_and(|s| s.uses(a).any(|k| s.tok(k + 1) == Some(&Tok::LParen) && !matches!(a.as_str(), "a" | "b" | "c" | "w")));
        if open.iter().any(|a| f.name == shown(a) || called(a)) {
            continue;
        }
        if let Some((t, told)) = one(page, line, &f, &open)? {
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

fn one(page: &Page, line: &str, f: &Integral, names: &[&String]) -> Result<Option<(String, Told)>, String> {
    let own: Vec<(&str, Term, Props)> = names.iter().map(|a| (a.as_str(), sym(a), Props::NONE)).collect();
    let letters: Vec<(&str, Term, Props)> = own.iter().cloned().chain([("z", sym("z"), Props::NONE)]).collect();
    let Ok(body) = page.term(&f.body, &letters) else { return Ok(None) };
    let (curve, forward) = &f.curve;
    // 特異点を探す広さ: 曲線がすっぽり入る円
    let (center, reach) = match curve {
        Curve::Circle { center, radius } => (center.clone(), add(vec![radius.clone(), Term::one()])),
        Curve::Oval(_) => (Term::zero(), Term::int(1000)),
    };
    let Some(points) = poles(&body, &center, &reach) else { return Ok(None) };
    // 値の決まった特異点と、a で動く特異点
    let (mut fixed, mut gates): (Vec<Term>, Vec<Gate>) = (Vec::new(), Vec::new());
    let points: Vec<Term> = if points.len() == 2 { points.iter().map(unrooted).collect() } else { points };
    for p in points {
        let moving: Vec<&&String> = names.iter().filter(|a| solve::contains(&p, a)).collect();
        if moving.len() > 1 {
            return Ok(None);
        }
        let Some(a) = moving.first() else {
            let Some(v) = complex_rows::number(&p) else { return Ok(None) };
            match side(curve, v) {
                Some(1) => fixed.push(p),
                Some(-1) => {}
                _ => return Err(format!("特異点 z = {} が {} の上にあるので、積分は決まりません", complex_rows::words(&p), f.name)),
            }
            continue;
        };
        let g = gate(curve, &p, a, &f.name);
        // a と −a のように、条件が同じ特異点をまとめる（円の中心について対称）
        let same = gates.iter_mut().find(|h| {
            h.inside == g.inside || h.letter == g.letter && matches!(curve, Curve::Circle { center, .. } if vanish::vanishes(&commands::expand(&add(vec![h.points[0].clone(), p.clone(), mul(vec![Term::int(-2), center.clone()])]))))
        });
        match same {
            Some(h) => h.points.extend(g.points),
            None => gates.push(g),
        }
    }
    if gates.len() > 3 {
        return Ok(None);
    }
    let sum = |list: &[&Term]| -> Option<Term> {
        let v: Option<Vec<Term>> = list.iter().map(|p| residue_at(&body, p)).collect();
        let turns = Term::int(if *forward { 2 } else { -2 });
        Some(complex_rows::neat(&commands::expand(&mul(vec![turns, Term::Atom(Atom::Pi), i(), add(v?)]))))
    };
    // 起こりうる組を、a の格子点で調べる
    let far = match curve {
        Curve::Circle { center, radius } => complex_rows::number(center).map_or(0.0, |v| v.norm()) + complex_rows::number(radius).map_or(1.0, |v| v.re),
        Curve::Oval(_) => 8.0,
    };
    // 文字ごとに、その文字の特異点の組
    let mut seen: Vec<std::collections::BTreeSet<usize>> = vec![Default::default(); names.len()];
    // 条件の中に、特異点が曲線に乗る a があるか（条件が無ければ、いつもある）
    let mut touches = false;
    for (a, found) in names.iter().zip(&mut seen) {
        let (conds, edges) = rings(page, a, curve, &gates);
        let all: Vec<(Complex64, f64)> = conds.iter().chain(&edges).copied().collect();
        for v in samples(far, &all) {
            if !allowed(page, a, v) {
                continue;
            }
            let mask: Option<usize> = gates.iter().enumerate().filter(|(_, g)| g.letter == **a).try_fold(0, |m, (k, g)| match value_at(&g.points[0], a, v).and_then(|p| side(curve, p))? {
                1 => Some(m | 1 << k),
                -1 => Some(m),
                _ => None,
            });
            found.extend(mask);
        }
        // 同じ半径の |a|≤2 と曲線 |z|=2 は、ちょうど触れる
        touches |= conds.is_empty() || edges.is_empty() || edges.iter().any(|(c, r)| {
            let toward = conds.iter().filter(|o| (o.0 - c).norm() > 1e-12).flat_map(|o| [(o.0 - c).arg(), (c - o.0).arg()]);
            (0..24).map(|k| f64::from(k) * std::f64::consts::TAU / 24.0).chain(toward).any(|t| {
                let v = c + Complex64::from_polar(*r, t);
                conds.iter().any(|o| ((v - o.0).norm() - o.1).abs() < 1e-9 && page.lines.iter().any(|l| l.contains("abs(") && l.contains("<=") | l.contains(">=") && !l.contains(['⦃', '∣', '@']))) || allowed(page, a, v) && conds.iter().all(|o| ((v - o.0).norm() - o.1).abs() >= 1e-9)
            })
        });
    }
    let mut cells: Vec<(String, Term)> = Vec::new();
    let possible = seen.iter().fold(std::collections::BTreeSet::from([0usize]), |all, one| all.iter().flat_map(|m| one.iter().map(move |n| m | n)).collect());
    for m in possible.into_iter().rev() {
        let inside: Vec<&Term> = fixed.iter().chain(gates.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).flat_map(|(_, g)| &g.points)).collect();
        let Some(v) = sum(&inside) else { return Ok(None) };
        let place = gates.iter().enumerate().map(|(k, g)| if m >> k & 1 == 1 { g.inside.clone() } else { g.outside.clone() }).collect::<Vec<_>>().join(" かつ ");
        cells.push((place, v));
    }
    if cells.is_empty() {
        return Ok(None);
    }
    let edge = gates.iter().map(|g| g.on.clone()).collect::<Vec<_>>().join("、");
    let on = if gates.is_empty() || !touches { String::new() } else { format!("{edge}{}では特異点が {} の上にあるので決まりません", if edge.ends_with(|c: char| c.is_ascii()) { " " } else { "" }, f.name) };
    let shown_names = names.iter().map(|a| shown(a)).collect::<Vec<_>>().join(", ");
    // どこにあっても同じ値
    if (cells.len() > 1 || gates.is_empty()) && cells.iter().all(|c| vanish::vanishes(&sub(c.1.clone(), cells[0].1.clone()))) {
        cells = vec![(String::new(), cells[0].1.clone())];
    }
    let mut told = Told::default();
    told.uses(Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| page.taken(n)));
    let chars: Vec<char> = line.chars().collect();
    let put = |v: &Term| format!("{}{}{}", chars[..f.from].iter().collect::<String>(), complex_rows::text(v), chars[f.to..].iter().collect::<String>());
    let word = |t: &Term| super::words(t);
    let said = |place: &str| if place.is_empty() { format!("{shown_names} の場所によらず") } else { when(place) };
    let parts = crate::views::set_of_sets::split(line, |c| c == '=');
    // 積分の範囲の中の = は、外から見えない
    if let [_, _] = parts[..] {
        let (mut good, mut bad) = (Vec::new(), Vec::new());
        for (p, v) in &cells {
            let t = put(v);
            let sides = crate::views::set_of_sets::split(&t, |c| c == '=');
            let [l, m] = sides[..] else { return Ok(None) };
            let d = complex_rows::neat(&commands::expand(&sub(page.term(l, &own)?, page.term(m, &own)?)));
            if vanish::vanishes(&d) {
                good.push(p.clone());
            } else if (0..6).any(|k| {
                // 文字に数を入れて、違うことを確かめる
                let at = |j: usize| Complex64::new(0.3 + 0.7 * f64::from(k) + 0.31 * j as f64, 0.2 - 0.4 * f64::from(k) + 0.17 * j as f64);
                let part = |x: f64| crate::exact::num::rat_of_literal(x).map(Term::Num);
                let filled = names.iter().enumerate().try_fold(d.clone(), |t, (j, a)| diff::subst_checked(&t, a, &add(vec![part(at(j).re)?, mul(vec![part(at(j).im)?, i()])])).ok());
                filled.and_then(|t| complex_rows::number(&commands::expand(&t))).is_some_and(|v| v.norm() > 1e-9)
            }) {
                bad.push(format!("{} {}", said(p), word(v)));
            } else {
                return Err("真偽を決められません".into());
            }
        }
        let kind = match (good.is_empty(), bad.is_empty()) {
            (true, _) if on.is_empty() => format!("成り立たない（偽）。積分は、{}", bad.join("、")),
            (true, _) => format!("成り立たない（偽）。積分は、{}。{on}", bad.join("、")),
            (false, true) if on.is_empty() => "成り立つ（真）".to_string(),
            (false, true) => format!("成り立つ（真）（{on}）"),
            _ => format!("{}だけ成り立つ（真）。積分は、{}。{on}", good.iter().map(|p| when(p)).collect::<Vec<_>>().join("、"), bad.join("、")),
        };
        return Ok(Some((answered(kind, "", None), told)));
    }
    if parts.len() > 1 {
        return Ok(None);
    }
    let mut list = Vec::new();
    for (p, v) in &cells {
        list.push((p.clone(), complex_rows::neat(&page.term(&put(v), &own)?)));
    }
    let mut kind = list.iter().map(|(p, v)| format!("{} {}", said(p), word(v))).collect::<Vec<_>>().join("、");
    if !on.is_empty() {
        kind.push_str(&format!("。{on}"));
    }
    let tex = if let [(_, v)] = list.as_slice() { complex_rows::latex(v) } else { String::new() };
    Ok(Some((answered(kind, tex, None), told)))
}
