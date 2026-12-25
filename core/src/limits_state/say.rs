//! 値の式を、行の説明の地の文に書く形にする（$\frac1{s-1}$ → 1/(s − 1)、$\frac{\sqrt\pi}2$ → √π/2）。
//! 数だけの短い式は [`crate::exact::plain`] と同じ形になり、文字の入った式も書ける

use crate::exact::num::{self, Rat};
use crate::exact::term::{split_coeff, Atom, Term};
use crate::functions::Func;

/// 結びつきの強さ（弱い順）
const SUM: u8 = 1;
const PRODUCT: u8 = 2;
const POWER: u8 = 3;
const ATOM: u8 = 4;

pub(crate) fn term(t: &Term) -> String {
    write(t).0
}

fn wrap(t: &Term, least: u8) -> String {
    let (s, p) = write(t);
    if p < least { format!("({s})") } else { s }
}

fn rational(q: &Rat) -> (String, u8) {
    let s = q.to_string().replace('-', "−");
    let p = if s.contains('/') || s.starts_with('−') { PRODUCT } else { ATOM };
    (s, p)
}

/// 係数の符号（負なら真）
fn negative(t: &Term) -> bool {
    num::sign(&split_coeff(t).0) < 0
}

fn write(t: &Term) -> (String, u8) {
    match t {
        Term::Num(q) => rational(q),
        Term::Atom(a) => (
            match a {
                Atom::Pi => "π",
                Atom::E => "e",
                Atom::I => "i",
                Atom::EulerGamma => "γ",
                Atom::Catalan => "G",
            }
            .into(),
            ATOM,
        ),
        Term::Sym(s) => (s.clone(), ATOM),
        Term::Add(v) => {
            // 正の項から。同じなら文字の項から
            let mut v: Vec<&Term> = v.iter().collect();
            v.sort_by_key(|t| (negative(t), t.is_number()));
            let mut out = String::new();
            for (k, t) in v.iter().enumerate() {
                let minus = negative(t);
                let s = if minus { wrap(&crate::exact::term::neg((*t).clone()), PRODUCT) } else { wrap(t, PRODUCT) };
                out.push_str(match (k, minus) {
                    (0, true) => "−",
                    (0, false) => "",
                    (_, true) => " − ",
                    (_, false) => " + ",
                });
                out.push_str(&s);
            }
            (out, SUM)
        }
        Term::Mul(_) => product(t),
        Term::Pow(b, e) => match e.as_rat() {
            Some(q) if num::sign(q) < 0 => product(t),
            Some(q) if q.to_string() == "1/2" => (format!("√{}", wrap(b, ATOM)), POWER),
            _ => (format!("{}^{}", wrap(b, ATOM), wrap(e, ATOM)), POWER),
        },
        Term::Fn(f, a) => {
            let name = match f {
                Func::Zeta => "ζ",
                Func::Gamma => "Γ",
                Func::Abs => return (format!("|{}|", a.first().map_or_else(String::new, term)), ATOM),
                Func::Surd if a.len() == 2 && a[1].as_rat().is_some() => return (format!("{}乗根({})", term(&a[1]), term(&a[0])), ATOM),
                Func::Cbrt if a.len() == 1 => return (format!("3乗根({})", term(&a[0])), ATOM),
                Func::Ln | Func::Sin | Func::Cos | Func::Tan | Func::Atan => {
                    let name = match f {
                        Func::Ln => "ln",
                        Func::Sin => "sin",
                        Func::Cos => "cos",
                        Func::Tan => "tan",
                        _ => "arctan",
                    };
                    return (format!("{name} {}", a.first().map_or_else(String::new, |x| wrap(x, ATOM))), POWER);
                }
                _ => return (crate::exact::latex::to_engine(t).trim().to_string(), SUM),
            };
            (format!("{name}({})", a.iter().map(term).collect::<Vec<_>>().join(", ")), ATOM)
        }
        _ => (crate::exact::latex::to_engine(t).trim().to_string(), SUM),
    }
}

/// 積を、分子と分母に分けて書く
fn product(t: &Term) -> (String, u8) {
    let (q, rest) = split_coeff(t);
    let minus = num::sign(&q) < 0;
    let (mut top, mut bottom): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let size = if minus { -q } else { q };
    let (n, d) = (size.numerator().to_string(), size.denominator().to_string());
    if n != "1" {
        top.push(n);
    }
    if d != "1" {
        bottom.push(d);
    }
    let factors = match &rest {
        Term::Mul(v) => v.clone(),
        o if o.is_one() => Vec::new(),
        o => vec![o.clone()],
    };
    for f in &factors {
        match f {
            Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0) => {
                let up = crate::exact::term::pow((**b).clone(), crate::exact::term::neg((**e).clone()));
                bottom.push(wrap(&up, POWER));
            }
            f => top.push(wrap(f, POWER)),
        }
    }
    let join = |v: &[String]| v.join(" ");
    let mut s = if top.is_empty() { "1".to_string() } else { join(&top) };
    match bottom.as_slice() {
        [] => {}
        below => {
            // ln 3/2 は、(ln 3)/2 か ln(3/2) か分からない
            if top.len() == 1 && ["ln ", "sin ", "cos ", "tan ", "arctan "].iter().any(|f| s.starts_with(f)) {
                s = format!("({s})");
            }
            s = if let [one] = below { format!("{s}/{one}") } else { format!("{s}/({})", join(below)) };
        }
    }
    if minus {
        s = format!("−{s}");
    }
    let level = if minus || !bottom.is_empty() || top.len() > 1 { PRODUCT } else { POWER };
    (s, level)
}
