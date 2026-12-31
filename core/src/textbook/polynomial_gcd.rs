//! 多項式の最大公約・最小公倍 $\gcd(x^2-1,x^3-1)=x-1$・$\operatorname{lcm}(x-1,x^2-1)=x^2-1$。
//!
//! 読むのは、量化の無い等式 1 つで、中身のうち 2 つ以上が同じ文字の多項式（どれかが 2 次以上）のとき。係数は有理数。答えは最高次の係数を 1 に
//! したもの。$\gcd(x,12)=3$・$\forall n\in\mathbb Z\ \gcd(n,n+1)=1$ は、今までどおり整数の最大公約数

use super::{Read, Sheet};
use crate::exact::poly::{self, Poly};
use crate::exact::term::Term;
use crate::views::set_of_sets::{matching, split};

const HEADS: [&str; 2] = ["gcd", "lcm"];
/// 主の文字の候補
const LETTERS: [&str; 5] = ["x", "z", "t", "s", "X"];

fn polynomial(text: &str, x: &str, sheet: &Sheet) -> Option<Poly> {
    // 行で決めた p・p(x) と、導関数 p'(x)
    let t = text.trim();
    let head = t.strip_suffix(&format!("({x})")).unwrap_or(t);
    let name = head.trim_end_matches('\'');
    if let Some((v, body)) = super::resultants::function(name, sheet) {
        let own = plain(&body, &v, sheet)?;
        return Some((name.len()..head.len()).fold(own, |p, _| p.deriv()));
    }
    plain(t, x, sheet)
}

fn plain(text: &str, x: &str, sheet: &Sheet) -> Option<Poly> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let t = crate::complex_rows::term_of(&e, &[(x, Term::Sym(x.to_string()), Default::default())], sheet.params).ok()?;
    poly::to_poly(&crate::exact::commands::expand(&t), x)
}

fn value(least: bool, parts: &[Poly]) -> Option<Poly> {
    parts.iter().cloned().reduce(|a, b| {
        let d = poly::gcd(&a, &b);
        if least && !d.is_zero() { a.mul(&b).divrem(&d).0 } else { d }
    }).map(|p| p.monic())
}

/// 1 つの記号の値と、主の文字
fn call(least: bool, inner: &str, sheet: &Sheet) -> Option<(Poly, &'static str)> {
    let args = split(inner, |c| c == ',');
    if args.len() < 2 {
        return None;
    }
    LETTERS.into_iter().filter(|x| !sheet.params.contains_key(*x)).find_map(|x| {
        let parts = args.iter().map(|a| polynomial(a, x, sheet)).collect::<Option<Vec<_>>>()?;
        let moving = parts.iter().filter(|p| p.deg() >= 1).count() >= 2 && parts.iter().any(|p| p.deg() >= 2);
        Some((value(least, &parts).filter(|_| moving)?, x))
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !HEADS.iter().any(|h| line.contains(h)) || line.matches('=').count() != 1 || line.contains(['@', '∈', '∣', '⇒', '⇔', '∧', '∨', '<', '>', '≤', '≥', '⦃']) || line.contains("mod(") {
        return Ok(None);
    }
    // 自分の行 f(x)=gcd(…) は定義
    if crate::parser::definition_head(line).is_some_and(|h| !HEADS.contains(&h.0.as_str())) {
        return Ok(None);
    }
    let mut now = line.to_string();
    let mut letter = None;
    let mut from = 0;
    while let Some((at, head)) = HEADS.iter().filter_map(|h| Some((now[from..].find(h)? + from, *h))).min() {
        from = at + head.len();
        let open = from + (now[from..].len() - now[from..].trim_start().len());
        if !now[open..].starts_with('(') || now[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let Some(end) = matching(&now[open..]).map(|e| e + open) else { return Ok(None) };
        let Some((p, x)) = call(head == "lcm", &now[open + 1..end], sheet) else { return Ok(None) };
        if letter.is_some_and(|l| l != x) {
            return Ok(None);
        }
        letter = Some(x);
        let new = format!("({})", crate::complex_rows::text(&poly::from_poly(&p, x)));
        now.replace_range(at..=end, &new);
        from = at + new.len();
    }
    let Some(x) = letter else { return Ok(None) };
    notes.push(format!("gcd・lcm は {x} の多項式どうしで、最高次の係数を 1 にしました"));
    Ok(Some(format!("@forall({x}) {now}")))
}
