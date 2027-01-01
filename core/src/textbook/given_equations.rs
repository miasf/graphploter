//! 上の行の等式を条件にした等式: $\alpha+\beta=3$・$\alpha\beta=2$ の下の $\alpha^2+\beta^2=5$、$a+\frac1a=3$ の下の $a^3+\frac1{a^3}=18$。
//!
//! 値を決めていない文字の、四則と累乗だけの等式を、分母を払った多項式 $p_1=0,\dots$ と $q=0$ にする（分母 $d$ には $ud=1$ を足す）。
//! - $p_1,\dots$ と $tq=1$ が同時に成り立たない（イデアルが 1 を含む）なら、条件を満たすどの値でも $q=0$ で、真
//! - $p_1,\dots$ と $q=0$ が同時に成り立たないなら、条件を満たすどの値でも $q\ne0$ で、偽
//!
//! 条件の行 $\omega\ne1$ は、差 $d$ に $ud=1$ を足す。どちらでもなければ（条件を満たす値によって変わる・条件が足りない）答えない。条件どうしが両立しないときは、そのことを答える

use std::collections::BTreeMap;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{Int, Rat};
use crate::exact::Budget;
use crate::parser::{parse, Tok};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};
use crate::views::set_of_sets::split;

/// 変数の数（文字・分母の逆数・$t$）
const MOST: usize = 8;
const WORK: u64 = 1_500_000;

/// 条件に使う文字か（座標・$e$・$i$ のほかの 1 文字と、ギリシャ文字）
pub(super) fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "e" | "i") || ["alpha", "beta", "gamma", "delta", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau", "omega"].contains(&n)
}

/// $f(1)$・$f(a)$ のような、関数の値のある行か（$a(b+c)$ は積）
pub(super) fn applied(row: &str) -> bool {
    let Some(s) = crate::generic::Scan::new(row) else { return true };
    (0..s.len_tokens()).any(|k| match (s.tok(k), s.tok(k + 1)) {
        (Some(Tok::Var(n)), Some(Tok::LParen)) => matches!(n.as_str(), "f" | "g" | "h" | "u" | "F" | "G" | "H" | "phi" | "psi") || s.close(k + 1) == Some(k + 3),
        _ => false,
    })
}

/// 等式 `=`・条件 `≠` の両辺の差。`capitals`: 大文字も数の文字と読む
fn difference(row: &str, sign: char, sheet: &Sheet, capitals: bool) -> Option<Frac> {
    if row.contains(['@', ';', ',', '∀', '∃', '⦃', '⟦', '[', '∈', '<', '>', '≤', '≥', '∣', '⇒', '⇔', '∧', '∨', '\'', '|']) || applied(row) {
        return None;
    }
    let sides = split(row, |c| c == '=' || c == '≠').into_iter().filter(|_| row.contains(sign)).collect::<Vec<_>>();
    let [l, r] = sides.as_slice() else { return None };
    // 値の決まった文字は、その値で
    let given = |n: &str| sheet.params.get(n).filter(|v| v.im == 0.0 && letter(n)).and_then(|v| crate::exact::num::rat_of_literal(v.re)).map(|v| Frac::of(Poly::num(v)));
    let leaf = |n: &str| if let Some(v) = given(n) { Some(v) } else { ((letter(n) || capitals && n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())) && !sheet.params.contains_key(n) && !crate::expand::is_defined(n)).then(|| Frac::of(Poly::var(n))) };
    let side = |t: &str| fraction(&parse(t).ok()?, &leaf);
    let d = side(l)?.sub(&side(r)?)?;
    (!d.0.is_zero() && !d.letters().is_empty()).then_some(d)
}

/// `name=…` の形（名前を決める行）か
fn defines(row: &str) -> bool {
    row.split_once('=').is_some_and(|(l, _)| matches!(parse(l), Ok(crate::parser::Expr::Var(_))))
}

/// 多項式の並びが、同時に 0 にならない（複素数の範囲でも）か。手に負えなければ None
pub(crate) fn apart<const MOST: usize>(ps: &[Poly], names: &[String]) -> Option<bool> {
    let terms = |p: &Poly| -> Option<Vec<([u16; MOST], Int)>> {
        let mut scale = Int::ONE;
        for c in p.0.values() {
            let d: Int = c.denominator().clone().into();
            if (&scale % &d) != Int::ZERO {
                scale *= d;
            }
        }
        p.0.iter()
            .map(|(k, c)| {
                let mut at = [0u16; MOST];
                for (n, e) in k {
                    at[names.iter().position(|m| m == n)?] = u16::try_from(*e).ok()?;
                }
                let v = c.clone() * Rat::from(scale.clone());
                v.is_int().then(|| (at, v.numerator().clone()))
            })
            .collect()
    };
    let all: Vec<_> = ps.iter().map(terms).collect::<Option<_>>()?;
    let basis = crate::groebner::reduced_basis::<MOST>(all, &Budget::new(WORK), f64::INFINITY, 200)?;
    Some(basis.iter().any(|p| p.len() == 1 && p[0].0 == [0; MOST]))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, false))
}

/// $m=2k+1,\ n=2l+1$ の下の $mn=2(2kl+k+l)+1$: 名前を決めた行だけの条件。右辺に開く道が読まなかったとき
pub(crate) fn opened(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    Ok(if defines(t) { None } else { told(t, sheet, true) })
}

fn told(t: &str, sheet: &Sheet, named: bool) -> Option<String> {
    if defines(t) && parse(t.split_once('=')?.1).is_ok_and(|e| matches!(e, crate::parser::Expr::Num(_))) {
        return None;
    }
    // $V=IR$ の下の $R=\frac VI$: 分母に書いた大文字は、行列でなく数
    let capitals = defines(t) && t.split_once("/(").is_some_and(|(_, r)| r.trim_start().starts_with(|c: char| c.is_ascii_uppercase()));
    let own = difference(t, '=', sheet, capitals)?;
    // 条件は、上の行の等式（画面は上の行だけを渡す）
    let end = sheet.lines.iter().position(|l| l.trim() == t).or_else(|| crate::complex_given::part_of(&sheet.lines, t)).unwrap_or(sheet.lines.len());
    let rows: Vec<(&String, Frac)> = sheet.lines[..end].iter().filter(|l| l.trim() != t).filter_map(|l| Some((l, difference(l.trim(), '=', sheet, capitals)?))).collect();
    let unequal: Vec<Frac> = sheet.lines[..end].iter().filter_map(|l| difference(l.trim(), '≠', sheet, capitals)).collect();
    // 共通の文字でつながる行だけ
    let mut letters = own.letters();
    let mut used = vec![false; rows.len()];
    loop {
        let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].1.letters().iter().any(|n| letters.contains(n))) else { break };
        used[k] = true;
        letters.extend(rows[k].1.letters());
        letters.sort();
        letters.dedup();
    }
    // $2\omega=\omega$ の ω は順序数
    if letters == ["omega"] {
        return None;
    }
    // $a,b\in G$・$A\in M_n$ の文字は、積の順を変えられない（any_group.rs・any_ring.rs）
    let ordered = |l: &String| l.split_once('∈').filter(|(h, _)| !h.contains('@')).is_some_and(|(h, set)| {
        let set = set.trim();
        let whole = set.starts_with("M_") || set.len() == 1 && set.starts_with(|c: char| c.is_ascii_uppercase()) && !matches!(set, "F" | "K" | "L" | "E");
        whole && h.split(',').any(|n| letters.contains(&crate::views::unwritten(n.trim())))
    });
    if sheet.lines.iter().any(ordered) {
        return None;
    }
    let given: Vec<&(&String, Frac)> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r).collect();
    // 名前を決めた行 $m=\frac{a+b}2$ だけなら、右辺に開く道で読む
    // $s=vt$ の下の $v=\frac st$ は、互いに相手で決める行なので、右辺に開けない（等式として解く）
    let each_other = defines(t) && given.iter().any(|(l, d)| {
        let name = |row: &str| row.split_once('=').map(|(h, _)| crate::views::unwritten(h.trim()));
        name(t).is_some_and(|v| d.letters().contains(&v)) && name(l).is_some_and(|s| own.letters().contains(&s)) && name(t) != name(l)
    });
    if given.is_empty() || !each_other && !named && given.iter().all(|(l, _)| defines(l)) {
        return None;
    }
    // 置換 $\sigma=(1\ 2)$・点 $v=(1,3)$ のように、ほかの決め方をした文字のある行は、数の式でない
    if named {
        let plain = |l: &String| given.iter().any(|(g, d)| g.trim() == l.trim() && d.letters().len() > 1);
        let defined = |n: &String| sheet.lines.iter().filter(|l| l.trim() != t && !plain(l)).any(|l| crate::generic::left_name(l.trim()).as_ref() == Some(n));
        if letters.iter().any(defined) {
            return None;
        }
    }
    // 分母 d には、u d = 1
    let mut dens: BTreeMap<String, Poly> = BTreeMap::new();
    for f in given.iter().map(|g| &g.1).chain([&own]) {
        if !f.1.letters().is_empty() {
            dens.insert(format!("{:?}", f.1), f.1.clone());
        }
    }
    for f in unequal.iter().filter(|f| f.letters().iter().all(|n| letters.contains(n))) {
        for p in [&f.0, &f.1].into_iter().filter(|p| !p.letters().is_empty()) {
            dens.insert(format!("{p:?}"), p.clone());
        }
    }
    let mut names = vec!["#t".to_string()];
    names.extend((0..dens.len()).map(|k| format!("#u{k}")));
    names.extend(letters.iter().cloned());
    if names.len() > MOST {
        return None;
    }
    let one = Poly::num(Rat::ONE);
    let mut ps: Vec<Poly> = given.iter().map(|g| g.1 .0.clone()).collect();
    for (k, d) in dens.values().enumerate() {
        ps.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one));
    }
    let with = |p: Poly| ps.iter().cloned().chain([p]).collect::<Vec<_>>();
    let forced = apart::<MOST>(&with(own.0.mul(&Poly::var("#t"))?.sub(&one)), &names)?;
    let never = apart::<MOST>(&with(own.0.clone()), &names)?;
    // 使ったスライダー（値が変わったら計算し直す）
    let used: Vec<String> = {
        let mut v: Vec<String> = given.iter().map(|g| g.0.as_str()).chain([t]).filter_map(crate::generic::Scan::new).flat_map(|s| s.names()).filter(|n| sheet.params.contains_key(n)).collect();
        v.sort();
        v.dedup();
        v
    };
    given.iter().map(|g| g.0.as_str()).chain([t]).for_each(|l| crate::views::note_sliders(l, sheet.params));
    let count = if given.len() == 1 { "上の行の等式".to_string() } else { format!("上の {} つの等式", given.len()) };
    let count = if used.is_empty() { count } else { format!("{} のとき、{count}", used.iter().map(|n| format!("{} = {}", crate::expand::screen_name(n), crate::critical::num_text(sheet.params[n].re))).collect::<Vec<_>>().join("、")) };
    let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let kind = match (forced, never) {
        (true, true) => format!("{count}を同時に満たす {list} の値がありません"),
        (true, false) => format!("成り立つ（真）。{count}を満たす、どの {list} でも（等式から文字を消して確かめました）"),
        (false, true) => format!("成り立たない（偽）。{count}を満たす {list} では、決して成り立ちません"),
        (false, false) if each_other => format!("{count}だけからは決まりません（満たす値によって変わります）"),
        // 名前を決めただけの行の下: 右辺の文字に数を入れて、反例を作る
        (false, false) if named => {
            let heads: Vec<(String, &str)> = given.iter().filter_map(|(l, _)| l.split_once('=').map(|(h, r)| (crate::views::unwritten(h.trim()), r))).collect();
            let at = [[1, 2], [2, 1], [1, 3], [2, 5]].iter().find_map(|v| {
                let mut at: BTreeMap<String, Rat> = letters.iter().filter(|n| !heads.iter().any(|h| h.0 == **n)).enumerate().map(|(k, n)| (n.clone(), Rat::from(v[k % 2]))).collect();
                for _ in 0..heads.len() {
                    for (h, r) in &heads {
                        let v = fraction(&parse(r).ok()?, &|n| at.get(n).cloned().map(|v| Frac::of(Poly::num(v)))).and_then(|f| f.eval(&|_| None));
                        if let Some(v) = v {
                            at.insert(h.clone(), v);
                        }
                    }
                }
                let wrong = letters.iter().all(|n| at.contains_key(n)) && own.eval(&|n| at.get(n).cloned())? != Rat::ZERO && given.iter().all(|g| g.1.eval(&|n| at.get(n).cloned()) == Some(Rat::ZERO));
                wrong.then_some(at)
            })?;
            format!("成り立たない（偽）。反例: {}", at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), v.to_string().replace('-', "−"))).collect::<Vec<_>>().join("、"))
        }
        (false, false) => return None,
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
