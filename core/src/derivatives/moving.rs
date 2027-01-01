//! 時刻 $t$ だけの、微分・積分・極限の等式 $X'(t)=u(X(t))$・$\frac d{dt}\int_0^{e^t}x\,dx=e^{2t}$・$\lim_{s\to t}\frac{|s^3-t^3|}{|s-t|}=3t^2$ の真偽。
//!
//! $t$ は図の座標でないので、前は「表示中の座標のどれかを使った式に」の誤りだった。両辺を別々に式のまま計算し（[`super::calc`]。ベクトルは成分ごと）、
//! 差が式の計算で 0 なら真、0 でない点が見つかれば偽。[`crate::discrete::letters::late`]（$t$ のほかの文字の等式）が決めなかった行だけを受ける。
//!
//! $t^2=4$ のような、$t$ の値を決める式は受けない。受けるのは、両辺のどちらかに $t$ で変わる微分・積分・極限（それで決めた関数の呼び出しも）があり、
//! 両辺に $t$ があるか、$t$ で微分した式の行

use std::cell::Cell;
use std::collections::BTreeSet;

use super::calc::{Calc, Verdict};
use super::formula;
use crate::exact::term::{sub, Term};
use crate::expand::Def;
use crate::parser::{Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

const T: &str = "t";

/// 微分・積分・極限が、式か、式の呼ぶ関数の中にあるか。2 つ目は、`t` での微分か、`t` に近づく極限があるか
fn operated(e: &Expr, depth: usize) -> (bool, bool) {
    let (found, slope) = (Cell::new(false), Cell::new(false));
    let defs = crate::expand::current_defs();
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Binder { op, var, args, .. } if matches!(op.as_str(), "lim" | "int" | "diff") => {
                found.set(true);
                // t に近づく極限（距離微分など）も、t ごとの値の文
                let toward = op == "lim" && args.first().is_some_and(|a| a.uses_var(T));
                slope.set(slope.get() || op == "diff" && var == T || toward);
            }
            Expr::Apply { name, primes, args } => {
                let moving = args.iter().any(|a| a.uses_var(T));
                if *primes > 0 {
                    found.set(true);
                    slope.set(slope.get() || moving);
                } else if let (Some(Def::Function { body, .. }), true) = (defs.get(name), depth < 12 && !defs.returns(name)) {
                    let (f, d) = operated(body, depth + 1);
                    found.set(found.get() || f);
                    slope.set(slope.get() || d && moving);
                }
            }
            _ => {}
        }
        None
    });
    (found.get(), slope.get())
}

/// 前の行で決めた関数を左に書いた `m(t)=…` は、同じ式なら決める行そのもの
fn defining(sides: &[Expr]) -> bool {
    let Expr::Apply { name, primes: 0, args } = &sides[0] else { return false };
    if !args.iter().all(|a| matches!(a, Expr::Var(_))) {
        return false;
    }
    match crate::expand::current_defs().get(name) {
        Some(Def::Function { body, .. }) => sides.len() == 2 && *body == sides[1],
        _ => true,
    }
}

fn statement(row: &Row) -> Option<Shaped> {
    let s = row.source;
    if !s.contains('=') || !s.contains(T) || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦".contains(c)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let ([chain], true) = (chains.as_slice(), chains.len() == 1) else { return None };
    if chain.exprs.len() < 2 || chain.rels.iter().any(|r| *r != Rel::Eq) || defining(&chain.exprs) {
        return None;
    }
    let mut free = Vec::new();
    chain.exprs.iter().for_each(|e| e.collect_vars(&mut free));
    free.retain(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n));
    if free.is_empty() || free.iter().any(|n| n != T) || row.params.contains_key(T) {
        return None;
    }
    let what: Vec<(bool, bool)> = chain.exprs.iter().map(|e| operated(e, 0)).collect();
    if !what.iter().any(|w| w.0) || !what.iter().any(|w| w.1) && !chain.exprs.iter().all(|e| e.uses_var(T)) {
        return None;
    }
    let calc = Calc::new(row.params, BTreeSet::new());
    let sides: Vec<Term> = chain.exprs.iter().map(|e| crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.term(e, &[])).0.ok().map(|t| super::rate::real_sizes(&t))).collect::<Option<_>>()?;
    let mut open = false;
    let mut why = None;
    for p in sides.windows(2) {
        match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || calc.decide(&sub(p[0].clone(), p[1].clone()))).0 {
            Verdict::True => {}
            Verdict::False(w) => why = why.or(Some(w)),
            Verdict::Unknown => open = true,
        }
    }
    let kind = match why {
        Some(w) => format!("成り立たない（偽）。{w}"),
        None if open => return None,
        None => "成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ）".into(),
    };
    crate::views::note_sliders(s, row.params);
    Some(Shaped::Scene(Scene::new(kind)))
}

/// [`crate::discrete::letters::late`] の後で
pub(crate) fn late(row: &Row) -> Result<Shaped, String> {
    let now = crate::discrete::letters::late(row)?;
    let undecided = match &now {
        Shaped::No => true,
        Shaped::Scene(s) => s.kind.starts_with("調べた") || s.kind.starts_with("真か偽か"),
        _ => false,
    };
    let now = if undecided { statement(row).unwrap_or(now) } else { now };
    // 座標でない文字だけの方程式 t² = 4
    Ok(match now {
        Shaped::No => crate::discrete::unknown::row(row).unwrap_or(Shaped::No),
        now => now,
    })
}

/// 何回でも微分できる、決まっていない関数 $f$ の恒等式 $\frac{f'''}{f'}-\frac32\left(\frac{f''}{f'}\right)^2=\frac d{dx}\frac{f''}{f'}-\dots$。
///
/// 微分した $f$ をもう一度 $\frac d{dx}$ で微分する等式（微分の規則の確かめ）だけを受ける。$f''(x)=-f(x)$ のような微分方程式は受けない
pub(super) fn identity(line: &str, sheet: &crate::textbook::Sheet, notes: &mut Vec<String>) -> crate::textbook::Read {
    use crate::generic::Scan;
    use crate::parser::Tok;
    if line.matches('=').count() != 1 || !line.contains("@diff(") || !line.contains("'(") || line.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦".contains(c)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let mut unknown = BTreeSet::new();
    let mut inside = false;
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Var(f)) if s.tok(k + 1) == Some(&Tok::Prime) => {
                let next = s.after_primes(k);
                let one = s.tok(next) == Some(&Tok::LParen) && s.close(next).is_some_and(|e| s.arguments(next, e).len() == 1);
                if !one || crate::equation::coord_index(f).is_some() {
                    return Ok(None);
                }
                if !super::taken(sheet, f) {
                    unknown.insert(f.clone());
                }
            }
            Some(Tok::Op(o)) if o == "diff" => {
                let Some(e) = s.close(k + 1) else { return Ok(None) };
                let end = super::ratio::body_end(&s, e + 1);
                inside |= (e + 1..end).any(|j| s.tok(j) == Some(&Tok::Prime));
            }
            _ => {}
        }
    }
    // 片側だけに微分のある (x f′(x))′ = 2x は、f を決める微分方程式
    if line.split('=').any(|t| !t.contains("'(")) {
        return Ok(None);
    }
    // 残りの文字は、動く文字 1 つだけ
    let moving: Vec<String> = s.names().into_iter().filter(|n| !unknown.contains(n) && !super::taken(sheet, n)).collect();
    if unknown.is_empty() || !inside || moving.len() != 1 {
        return Ok(None);
    }
    formula::row(line, unknown, sheet, "式のまま計算すると", notes).map(Some)
}
