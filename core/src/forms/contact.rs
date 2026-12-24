//! 1 次の形式 $\alpha$ の核（$\alpha=0$ の平面の場）に、どこでも接する曲面があるか（文書 39 の WF7）。
//!
//! 行が $\alpha\wedge d\alpha$ の形（$d\alpha\wedge\alpha$・$=0$・$\ne0$ の付いたものも）なら、$\alpha\wedge d\alpha$ が恒等的に 0 かを係数の式で決め、
//! 行の下に書く。$\alpha\wedge d\alpha\ne0$ の点では $\alpha\ne0$ なので平面があり、その点を通る接する曲面は無い。$\alpha\wedge d\alpha=0$ なら、
//! $\alpha\ne0$ の所のどの点のまわりにもある（フロベニウスの定理）。
//!
//! 形は文字では見分けない: ∧ の因子を左右 2 つに分けて計算し、片方が 1 次の形式、もう片方がその外微分と係数まで同じかを見る

use super::read::{Book, Text};
use super::Form;
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::parser::{Rel, Tok};

/// 式の符号（どんな実数の文字でも）
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Positive,
    NonNegative,
    Unknown,
}

fn sign(t: &Term) -> Sign {
    match t {
        Term::Num(_) if t.is_zero() => Sign::NonNegative,
        Term::Num(q) if crate::exact::num::sign(q) > 0 => Sign::Positive,
        Term::Atom(crate::exact::term::Atom::E | crate::exact::term::Atom::Pi) => Sign::Positive,
        // e^{f} と、式の偶数乗
        Term::Pow(b, _) if sign(b) == Sign::Positive => Sign::Positive,
        Term::Pow(_, e) if (1..=32).any(|k| **e == Term::int(2 * k)) => Sign::NonNegative,
        Term::Add(v) => {
            let s: Vec<Sign> = v.iter().map(sign).collect();
            if s.contains(&Sign::Unknown) { Sign::Unknown } else if s.contains(&Sign::Positive) { Sign::Positive } else { Sign::NonNegative }
        }
        Term::Mul(v) => {
            let s: Vec<Sign> = v.iter().map(sign).collect();
            if s.contains(&Sign::Unknown) { Sign::Unknown } else if s.contains(&Sign::NonNegative) { Sign::NonNegative } else { Sign::Positive }
        }
        _ => Sign::Unknown,
    }
}

/// どの点でも 0 でないと示せるか（0 でない数・いつも正の式・いつも負の式）
pub(crate) fn never_zero(t: &Term) -> bool {
    let minus = crate::exact::term::mul(vec![Term::int(-1), t.clone()]);
    t.is_number() && !t.is_zero() || sign(t) == Sign::Positive || sign(&minus) == Sign::Positive
}

impl Book<'_> {
    /// ∧ だけでできた式が $\alpha\wedge d\alpha$・$d\alpha\wedge\alpha$ なら、その α
    fn contact(&self, text: &str) -> Option<Form> {
        let text = self.indexed(text).ok()?.unwrap_or_else(|| text.to_string());
        let t = Text::read(&text)?;
        let n = t.toks.len();
        if t.terms(0, n).len() != 1 {
            return None;
        }
        self.scan(&t);
        let cuts = t.outside(0, n, |k| t.toks[k].tok == Tok::Sym('∧'));
        cuts.iter().find_map(|k| {
            let (a, b) = (self.sum(&t, 0, *k, 0).ok()?, self.sum(&t, k + 1, n, 0).ok()?);
            let found = [(&a, &b), (&b, &a)].into_iter().find_map(|(a, b)| {
                let one = a.degree == 1 && b.degree == 2 && !(a.mixed || a.tensor || b.mixed || b.tensor) && !a.terms.is_empty();
                let gap = self.derivative(a).ok().filter(|_| one)?.minus(b.clone()).ok()?;
                gap.terms.values().all(|c| self.term(c).is_ok_and(|(t, a)| vanish::simple(&t, &a).is_zero())).then(|| a.clone())
            });
            found
        })
    }

    /// 行が α∧dα の話なら、α = 0 の平面に接する曲面があるかの文
    pub(crate) fn tangent_surface(&self, source: &str, params: &Params) -> Option<String> {
        if !source.contains('∧') {
            return None;
        }
        let text = super::definition(source, self).map_or(source, |d| d.1);
        let t = Text::read(text)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_) | Tok::Sym('≠')));
        let zero = |a: usize, b: usize| t.slice(a, b) == "0";
        let body = match cuts[..] {
            [] => text.to_string(),
            [k] if !matches!(t.toks[k].tok, Tok::Rel(Rel::Eq) | Tok::Sym('≠')) => return None,
            [k] if zero(k + 1, n) => t.slice(0, k),
            [k] if zero(0, k) => t.slice(k + 1, n),
            _ => return None,
        };
        let alpha = self.contact(&body)?;
        let product = alpha.wedge(&self.derivative(&alpha).ok()?).ok()?;
        // z の入った形式は、空間の中の平面（x と z だけでも）
        let used = self.used(&alpha);
        let space = used.iter().any(|c| c.axis() == Some(2)) && used.iter().all(|c| c.axis().is_some());
        let (what, surface) = match if space { 3 } else { used.len() } {
            0..=2 => ("直線", "曲線"),
            3 => ("平面", "曲面"),
            _ => ("超平面", "超曲面"),
        };
        let shown = |t: &Term| crate::exact::plain::text(t).unwrap_or_else(|| crate::views::forms::words(&crate::exact::latex::to_latex(t, &crate::exact::latex::Style { decimal: false, input: false })));
        // どの平面の話か: 短ければ、形式の式も
        let named = match crate::views::forms::simplified(self, &alpha).map(|v| crate::views::forms::plain(&v, false)) {
            Ok(s) if s.chars().count() <= 48 => format!("{what} {s} = 0 "),
            _ => format!("この形式 = 0 の{what}"),
        };
        let (mut everywhere, mut now, mut left) = (false, false, Vec::new());
        for c in product.terms.values() {
            let (t, assume) = self.term(c).ok()?;
            match vanish::decide(&t, &assume, &[], params) {
                Zero::Always(at) => now |= at,
                Zero::Unknown => return None,
                Zero::Never(..) => {
                    let t = vanish::simple(&vanish::at_sliders(&t, params)?, &assume);
                    // 決めていない関数の入った α は、関数で変わる
                    if !self.unknowns().is_empty() {
                        return None;
                    }
                    everywhere |= never_zero(&t);
                    let text = shown(&t);
                    if !left.contains(&text) {
                        left.push(text);
                    }
                }
            }
        }
        let when = if now || !params.is_empty() && self.moved(&alpha, params) { "スライダーの今の値では、" } else { "" };
        let holes = self.holes(&alpha);
        Some(if left.is_empty() {
            let place = std::iter::once("この形式が 0 でない所".to_string()).chain(holes).collect::<Vec<_>>().join("で、");
            format!("{when}{place}では、どの点のまわりにも、{named}にどこでも接する{surface}が作れる")
        } else if everywhere {
            let place = if holes.is_empty() { "どの点のまわりでも".to_string() } else { format!("{}のどの点のまわりでも", holes.join("、")) };
            format!("{when}{named}にどこでも接する{surface}は、{place}作れない")
        } else {
            let place = if left.len() == 1 { format!("{} ≠ 0 の所", left[0]) } else { format!("{} のどれかが 0 でない所", left.join("・")) };
            format!("{when}{place}では、{named}にどこでも接する{surface}は作れない")
        })
    }

    /// 係数にスライダーが入っているか
    fn moved(&self, f: &Form, params: &Params) -> bool {
        f.terms.values().any(|c| self.term(c).is_ok_and(|(t, _)| params.keys().any(|p| crate::exact::solve::contains(&t, p))))
    }

    /// 係数の決まらない所を除く文
    fn holes(&self, f: &Form) -> Vec<String> {
        crate::views::forms::excluded(self, [f, f]).into_iter().map(|d| format!("{d} ≠ 0 の所")).collect()
    }
}
