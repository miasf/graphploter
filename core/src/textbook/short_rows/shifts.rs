//! 番号をずらす作用素 $E a_n=a_{n+1}$ と差分 $\Delta=E-1$・$\nabla=1-E^{-1}$ の式。
//!
//! - 作用素だけの等式 $E=1+\Delta$・$\Delta\nabla=\Delta-\nabla$ は、どちらも $E$ の多項式（負の冪も）に直して比べる
//! - $(E-1)^2a_n$・$(E-3)a_n=0$ は、$\sum_jc_ja_{n+j}$ に開いて、今までの道（番号の等式）に渡す
//! - $E$ を自分で決めてある一覧では読まない

use std::collections::BTreeMap;

use super::{answered, Edit};
use crate::complex_rows::{Page, Told};
use crate::exact::num::Rat;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// $\sum_jc_jE^j$
type Poly = BTreeMap<i64, Rat>;

/// 冪の限り
const POWER: usize = 30;
/// 番号の文字
const INDEX: [&str; 5] = ["n", "k", "m", "i", "j"];

fn whole(v: i64) -> Rat {
    Rat::from(crate::exact::num::Int::from(v))
}

fn plus(a: &Poly, b: &Poly, sign: i64) -> Poly {
    let mut out = a.clone();
    for (k, c) in b {
        *out.entry(*k).or_insert(Rat::ZERO) += c.clone() * whole(sign);
    }
    out.retain(|_, c| !c.is_zero());
    out
}

fn times(a: &Poly, b: &Poly) -> Poly {
    let mut out = Poly::new();
    for (i, x) in a {
        for (j, y) in b {
            *out.entry(i + j).or_insert(Rat::ZERO) += x.clone() * y;
        }
    }
    out.retain(|_, c| !c.is_zero());
    out
}

/// 1 つの記号の作用素と、次の字句
fn atom(s: &Scan, k: usize) -> Option<(Poly, usize)> {
    let step = |list: &[(i64, i64)]| list.iter().map(|(k, c)| (*k, whole(*c))).collect::<Poly>();
    let power = |p: Poly, end: usize| {
        let text = s.chars(s.end(k + 1), s.start(end - 1));
        let n: usize = text.trim().parse().ok().filter(|n| *n <= POWER)?;
        Some(((0..n).fold(step(&[(0, 1)]), |a, _| times(&a, &p)), end))
    };
    match s.tok(k)? {
        Tok::Var(v) if v == "E" => Some((step(&[(1, 1)]), k + 1)),
        Tok::Var(v) if v == "Delta" => Some((step(&[(1, 1), (0, -1)]), k + 1)),
        Tok::Op(o) if o == "lap" => Some((step(&[(1, 1), (0, -1)]), k + 1)),
        Tok::Op(o) if o == "grad" => Some((step(&[(0, 1), (-1, -1)]), k + 1)),
        Tok::Op(o) if o == "findiff" => power(step(&[(1, 1), (0, -1)]), s.close(k + 1)? + 1),
        Tok::Op(o) if o == "backdiff" => power(step(&[(0, 1), (-1, -1)]), s.close(k + 1)? + 1),
        _ => None,
    }
}

/// 作用素の式。`a` から読めた所まで（`b` の手前）。項の終わりに作用素でないものが来たら、そこで止まる
fn product(s: &Scan, a: usize, b: usize) -> Option<(Poly, usize, bool)> {
    let mut out: Poly = [(0, whole(1))].into();
    let (mut k, mut any) = (a, false);
    while k < b {
        let (mut p, mut next) = match s.tok(k)? {
            Tok::Star | Tok::Compose => {
                k += 1;
                continue;
            }
            Tok::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => ([(0, whole(*v as i64))].into(), k + 1),
            Tok::LParen => {
                let end = s.close(k).filter(|e| *e < b)?;
                let (p, moved) = sum(s, k + 1, end)?;
                any |= moved;
                (p, end + 1)
            }
            _ => match atom(s, k) {
                Some(x) => {
                    any = true;
                    x
                }
                None => break,
            },
        };
        p.retain(|_, c: &mut Rat| !c.is_zero());
        if s.tok(next) == Some(&Tok::Caret) && next < b {
            let end = s.close(next + 1).filter(|e| *e < b)?;
            let n: i64 = s.chars(s.end(next + 1), s.start(end)).replace(' ', "").parse().ok()?;
            // 負の冪は E だけ
            p = if n < 0 {
                let single: Option<(i64, Rat)> = (p.len() == 1).then(|| p.iter().next().map(|(k, c)| (*k, c.clone()))).flatten().filter(|x| x.1 == Rat::ONE);
                [(single?.0 * n, Rat::ONE)].into()
            } else {
                (0..usize::try_from(n).ok().filter(|n| *n <= POWER)?).fold([(0, whole(1))].into(), |a: Poly, _| times(&a, &p))
            };
            next = end + 1;
        }
        out = times(&out, &p);
        k = next;
    }
    Some((out, k, any))
}

/// 作用素だけの和
fn sum(s: &Scan, a: usize, b: usize) -> Option<(Poly, bool)> {
    let mut out = Poly::new();
    let (mut k, mut sign, mut any) = (a, 1, false);
    let mut ready = true;
    while k < b {
        match s.tok(k)? {
            Tok::Plus => k += 1,
            Tok::Minus => {
                sign = -sign;
                k += 1;
            }
            _ if !ready => return None,
            _ => {
                let (p, next, moved) = product(s, k, b)?;
                if next == k || next < b && !matches!(s.tok(next), Some(Tok::Plus | Tok::Minus)) {
                    return None;
                }
                out = plus(&out, &p, sign);
                (sign, k) = (1, next);
                any |= moved;
                ready = false;
                continue;
            }
        }
        ready = true;
    }
    Some((out, any))
}

/// 括弧の外の = で分けた、字句の範囲
fn sides(s: &Scan) -> Option<Vec<(usize, usize)>> {
    let n = s.len_tokens();
    let (mut out, mut from, mut k) = (Vec::new(), 0, 0);
    while k < n {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket => k = s.close(k)?,
            Tok::Rel(Rel::Eq) => {
                out.push((from, k));
                from = k + 1;
            }
            Tok::Rel(_) | Tok::Comma | Tok::Sym(_) => return None,
            _ => {}
        }
        k += 1;
    }
    out.push((from, n));
    out.iter().all(|x| x.0 < x.1).then_some(out)
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    if page.taken("E") || page.taken("Delta") {
        return Ok(edit);
    }
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if !line.contains('E') && !(line.contains("@lap") || line.contains("@grad") || line.contains("{Delta}")) {
            continue;
        }
        let Some(s) = Scan::new(line) else { continue };
        let Some(parts) = sides(&s) else { continue };
        // 作用素だけの等式
        let all: Option<Vec<(Poly, bool)>> = parts.iter().map(|(a, b)| sum(&s, *a, *b)).collect();
        if let Some(v) = all.filter(|v| v.len() == 2 && v.iter().any(|x| x.1)) {
            let same = v[0].0 == v[1].0;
            let kind = if same { "成り立つ（真）。どの数列に掛けても同じ".to_string() } else { format!("成り立たない（偽）。E でそろえると、左辺は {}、右辺は {}", words(&v[0].0), words(&v[1].0)) };
            let mut told = Told::default();
            told.note("E は番号を 1 つ進める作用素、Δ = E − 1、∇ = 1 − E⁻¹");
            edit.rows.push((r, answered(kind, "", None), told));
            continue;
        }
        if let Some(t) = opened(&s, page, &parts) {
            let mut told = Told::default();
            told.note("E は番号を 1 つ進める作用素（E aₙ = aₙ₊₁）と読みました");
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

/// 項ごとに、括弧の中に作用素のある `(E-1)^(2)a_(n)` を開いた文（そういう項が無ければ None）
fn opened(s: &Scan, page: &Page, parts: &[(usize, usize)]) -> Option<String> {
    let mut out = String::new();
    let mut hit = false;
    for (j, (a, b)) in parts.iter().enumerate() {
        if j > 0 {
            out.push('=');
        }
        let mut k = *a;
        while k < *b {
            // 項の終わり
            let mut end = k;
            while end < *b {
                match s.tok(end)? {
                    Tok::LParen | Tok::LBracket => end = s.close(end)?,
                    Tok::Plus | Tok::Minus if end > k => break,
                    _ => {}
                }
                end += 1;
            }
            let head = if matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) { k + 1 } else { k };
            out.push_str(&s.chars(s.start(k), s.start(head)));
            let grouped = (head..end).any(|i| s.tok(i) == Some(&Tok::LParen) && matches!(s.tok(i + 1), Some(Tok::Var(v)) if v == "E") || s.tok(i) == Some(&Tok::LParen) && s.close(i).is_some_and(|e| (i..e).any(|x| matches!(s.tok(x), Some(Tok::Var(v)) if v == "E"))));
            let made = if grouped { product(s, head, end).filter(|p| p.2 && p.1 < end) } else { None };
            match made {
                Some((p, from, _)) => {
                    let operand = s.chars(s.start(from), s.end(end - 1));
                    let t = Scan::new(&operand)?;
                    let letters: Vec<&str> = INDEX.into_iter().filter(|l| t.uses(l).next().is_some() && !page.taken(l)).collect();
                    let [n] = letters[..] else { return None };
                    let shifted = |by: i64| {
                        let (mut o, mut at) = (String::new(), 0);
                        for x in t.uses(n) {
                            o.push_str(&t.chars(at, t.start(x)));
                            o.push_str(&if by == 0 { n.to_string() } else { format!("({n}{by:+})") });
                            at = t.end(x);
                        }
                        o + &t.chars(at, t.len())
                    };
                    let list: Vec<String> = p.iter().map(|(by, c)| format!("{}*({})", crate::exact::latex::to_engine(&crate::exact::term::Term::Num(c.clone())), shifted(*by))).collect();
                    out.push_str(&if list.is_empty() { "0".to_string() } else { format!("({})", list.join("+")) });
                    hit = true;
                }
                None => out.push_str(&s.chars(s.start(head), s.end(end - 1))),
            }
            k = end;
        }
    }
    hit.then_some(out)
}

/// 地の文の $E^2-2E+1$
fn words(p: &Poly) -> String {
    if p.is_empty() {
        return "0".into();
    }
    let mut out = String::new();
    for (k, c) in p.iter().rev() {
        let minus = *c < Rat::ZERO;
        let size = if minus { -c.clone() } else { c.clone() };
        out.push_str(match (out.is_empty(), minus) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        });
        if size != Rat::ONE || *k == 0 {
            out.push_str(&size.to_string());
        }
        match k {
            0 => {}
            1 => out.push('E'),
            k => out.push_str(&format!("E{}", crate::derivatives::show::raised(&k.to_string().replace('-', "−")).unwrap_or_else(|| format!("^({k})")))),
        }
    }
    out
}
