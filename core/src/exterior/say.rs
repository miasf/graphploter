//! 外積代数の値の文: 説明の字（`5 e₁∧e₂ − e₁∧e₃`）・LaTeX・計算エンジンの式（文書 40）

use fieldnum::exterior::letters::Mono;
use fieldnum::exterior::Matrix;

use super::scalar::{Letter, Scalars, C};
use super::value::{Elem, Field, Kind, Space, Ten};
use crate::exact::num::{self, Rat};

/// 下付きの数字
pub(super) fn below(n: usize) -> String {
    n.to_string().chars().map(|c| char::from_u32('₀' as u32 + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect()
}

/// 上付きの数字
pub(super) fn raised(n: usize) -> String {
    n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or(c)).collect()
}

/// 見せる名前（`Lambda` は Λ）
pub(super) fn name(n: &str) -> String {
    if n == super::read::LAMBDA { "Λ".into() } else { crate::expand::screen_name(n) }
}

/// 基底のつなぎ方
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Sign {
    Wedge,
    Tensor,
    /// 双対の基底 $e^1\wedge e^2$
    Dual,
    /// 並べて書いた、クリフォードの積 $e_1e_2$
    Product(Names),
}

/// クリフォード代数の生成元の書き方（行に書いてあった名前）
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::exterior) struct Names {
    pub plain: &'static str,
    pub latex: &'static str,
    /// 初めの番号（$\gamma_0$ からなら 0）
    pub first: usize,
    /// $i^2=j^2=k^2=ijk=-1$ の 3 文字（説明の字と LaTeX）
    pub triple: Option<[(&'static str, &'static str); 3]>,
    /// 3 つ目の文字が $-e_1e_2$ か
    pub minus: bool,
}

impl Names {
    pub const E: Names = Names { plain: "e", latex: "e", first: 1, triple: None, minus: false };
}

/// ⊗ でつなぐか
impl From<bool> for Sign {
    fn from(tensor: bool) -> Sign {
        if tensor { Sign::Tensor } else { Sign::Wedge }
    }
}

/// 書き方
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Style {
    Plain,
    Latex,
    Engine,
}

impl Style {
    pub fn rat(self, r: &Rat) -> String {
        let (n, d) = (r.numerator(), r.denominator());
        if let Some(n) = num::as_int(r) {
            return if self == Style::Plain { n.to_string().replace('-', "−") } else { n.to_string() };
        }
        match self {
            Style::Plain => format!("{n}/{d}").replace('-', "−"),
            Style::Engine => format!("(({n})/({d}))"),
            Style::Latex => {
                let minus = num::sign(r) < 0;
                format!("{}\\frac{{{}}}{{{d}}}", if minus { "-" } else { "" }, n.to_string().trim_start_matches('-'))
            }
        }
    }

    fn letter(self, s: &Scalars, l: &Letter) -> String {
        match (l, self) {
            (Letter::Choose(x), Style::Plain) => format!("C({}, {})", self.coef(s, &x.0), self.coef(s, &x.1)),
            (Letter::Choose(x), Style::Latex) => format!("\\binom{{{}}}{{{}}}", self.coef(s, &x.0), self.coef(s, &x.1)),
            (Letter::Choose(x), Style::Engine) => format!("nCr({},{})", self.coef(s, &x.0), self.coef(s, &x.1)),
            (Letter::Two(x), Style::Latex) => format!("2^{{{}}}", self.coef(s, x)),
            (Letter::Two(x), _) => format!("2^({})", self.coef(s, x)),
            (Letter::Inverse(x), Style::Latex) => format!("\\frac{{1}}{{{}}}", self.coef(s, x)),
            (Letter::Inverse(x), _) => format!("(1/({}))", self.coef(s, x)),
            (Letter::Named(n), Style::Engine) => crate::views::written(n),
            (Letter::Named(n), Style::Latex) => crate::axioms::latex_name(n),
            (Letter::Named(n), Style::Plain) => crate::expand::screen_name(n),
            (Letter::Text(t), Style::Latex) => crate::axioms::quoted(t),
            (Letter::Text(t), _) => t.clone(),
            (Letter::Moving(n), Style::Latex) => n.trim_start_matches('·').to_string(),
            (Letter::Moving(n), _) => {
                let n = n.trim_start_matches('·');
                n.split_once('_').map_or(n.to_string(), |(a, b)| format!("{}{}", crate::expand::screen_name(a), b.parse().map_or(b.to_string(), below)))
            }
        }
    }

    fn mono(self, s: &Scalars, m: &Mono) -> String {
        let parts: Vec<String> = m
            .iter()
            .map(|(v, k)| {
                let l = self.letter(s, &s.name(*v));
                match (k, self) {
                    (1, _) => l,
                    (k, Style::Plain) => format!("{l}{}", raised(*k as usize)),
                    (k, Style::Latex) => format!("{l}^{{{k}}}"),
                    (k, Style::Engine) => format!("{l}^({k})"),
                }
            })
            .collect();
        parts.join(match self {
            Style::Plain => "",
            Style::Latex => " ",
            Style::Engine => "*",
        })
    }

    fn signs(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Style::Plain => (" + ", " − ", "−"),
            _ => ("+", "-", "-"),
        }
    }

    /// 係数の式
    pub fn coef(self, s: &Scalars, c: &C) -> String {
        // 次数の高い項から
        let mut terms: Vec<(&Mono, &Rat)> = c.terms.iter().collect();
        terms.sort_by_key(|(m, _)| std::cmp::Reverse(m.iter().map(|x| x.1).sum::<u32>()));
        let (plus, minus, head) = self.signs();
        let mut out = String::new();
        for (m, r) in terms {
            let negative = num::sign(r) < 0;
            out.push_str(match (out.is_empty(), negative) {
                (true, true) => head,
                (true, false) => "",
                (false, true) => minus,
                (false, false) => plus,
            });
            let size = if negative { -r.clone() } else { r.clone() };
            let letters = self.mono(s, m);
            if letters.is_empty() || size != Rat::ONE {
                out.push_str(&self.rat(&size));
                if !letters.is_empty() {
                    out.push_str(if self == Style::Engine { "*" } else if self == Style::Plain && num::as_int(&size).is_none() { " " } else { "" });
                }
            }
            out.push_str(&letters);
        }
        if out.is_empty() { "0".into() } else { out }
    }

    /// 基底の 1 つ $e_1\wedge e_3$（空なら空の文）
    pub fn basis(self, key: &[usize], sign: impl Into<Sign>) -> String {
        let sign = sign.into();
        if let Sign::Product(n) = sign {
            let latex = self != Style::Plain;
            if let Some(t) = n.triple {
                let (p, l) = match key {
                    [] => return String::new(),
                    [k] => t[*k],
                    _ => t[2],
                };
                return if latex { l.into() } else { p.into() };
            }
            return key.iter().map(|k| if latex { format!("{}_{{{}}}", n.latex, k + n.first) } else { format!("{}{}", n.plain, below(k + n.first)) }).collect();
        }
        let one = |k: &usize| match (self, sign) {
            (Style::Plain, Sign::Dual) => format!("e{}", raised(k + 1)),
            (Style::Plain, _) => format!("e{}", below(k + 1)),
            (_, Sign::Dual) => format!("e^{{{}}}", k + 1),
            _ => format!("e_{{{}}}", k + 1),
        };
        let sign = match (self, sign) {
            (Style::Plain, Sign::Tensor) => "⊗",
            (Style::Plain, _) => "∧",
            (_, Sign::Tensor) => "\\otimes ",
            _ => "\\wedge ",
        };
        key.iter().map(one).collect::<Vec<_>>().join(sign)
    }

    /// 係数 × 基底の和
    pub fn terms<'a>(self, s: &Scalars, terms: impl Iterator<Item = (&'a Vec<usize>, &'a C)>, sign: impl Into<Sign>) -> String {
        let sign = sign.into();
        let mut terms: Vec<_> = terms.collect();
        terms.sort_by_key(|(k, _)| k.len());
        joined(self, terms.into_iter().map(|(k, c)| (self.basis(k, sign), self.coef(s, c), c.terms.len() > 1)))
    }

    pub fn elem(self, s: &Scalars, e: &Elem) -> String {
        self.terms(s, e.x.terms.iter(), if e.dual { Sign::Dual } else { Sign::Wedge })
    }

    pub fn ten(self, s: &Scalars, t: &Ten) -> String {
        self.terms(s, t.x.terms.iter(), true)
    }

    pub fn matrix(self, s: &Scalars, m: &Matrix<C>) -> String {
        let rows = |cell: &str, row: &str| m.rows.iter().map(|r| r.iter().map(|c| self.coef(s, c)).collect::<Vec<_>>().join(cell)).collect::<Vec<_>>().join(row);
        match self {
            Style::Latex => format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows(" & ", "\\\\")),
            Style::Engine => format!("⟦{}⟧", rows(",", ";")),
            Style::Plain => format!("[{}]", rows(", ", "; ")),
        }
    }
}

/// 項（基底・係数の文・係数が和か）をつなぐ
pub(super) fn joined(style: Style, terms: impl Iterator<Item = (String, String, bool)>) -> String {
    let (plus, minus, head) = style.signs();
    let mut out = String::new();
    for (base, coef, sum) in terms {
        if coef == "0" {
            continue;
        }
        let (negative, body) = match coef.strip_prefix(head) {
            Some(rest) if !sum => (true, rest.to_string()),
            _ if sum && !base.is_empty() => (false, if style == Style::Latex { format!("\\left({coef}\\right)") } else { format!("({coef})") }),
            _ => (false, coef),
        };
        out.push_str(match (out.is_empty(), negative) {
            (true, true) => head,
            (true, false) => "",
            (false, true) => minus,
            (false, false) => plus,
        });
        match (base.is_empty(), body == "1") {
            (true, _) => out.push_str(&body),
            (false, true) => out.push_str(&base),
            (false, false) => out.push_str(&format!("{body}{}{base}", if style == Style::Latex { "\\," } else { " " })),
        }
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 空間の名前 $\Lambda^2(\mathbb R^4)$
pub(super) fn space(v: &Space, style: Style) -> String {
    let latex = style == Style::Latex;
    let field = match (v.field, latex) {
        (f, false) => f.plain(),
        (Field::Q, _) => "\\mathbb{Q}".into(),
        (Field::R, _) => "\\mathbb{R}".into(),
        (Field::C, _) => "\\mathbb{C}".into(),
        (Field::P(p), _) => format!("\\mathbb{{F}}_{{{p}}}"),
    };
    let field = if v.dual && v.n == 1 { format!("{field}{}", if latex { "^{*}" } else { "*" }) } else { field };
    let up = |n: usize| if latex { format!("^{{{n}}}") } else { raised(n) };
    let base = if v.n == 1 { field } else { format!("{field}{}", up(v.n)) };
    let base = match (v.dual && v.n != 1, latex) {
        (false, _) => base,
        (true, true) => format!("({base})^{{*}}"),
        (true, false) => format!("({base})*"),
    };
    let lambda = if latex { "\\Lambda" } else { "Λ" };
    match v.kind {
        Kind::Base => base,
        Kind::Power(k) => format!("{lambda}{}({base})", up(k)),
        Kind::Whole => format!("{lambda}({base})"),
        Kind::Graded(lo, hi) if latex => format!("\\bigoplus_{{j={lo}}}^{{{hi}}}\\Lambda^{{j}}({base})"),
        Kind::Graded(lo, hi) => format!("Λ{} から Λ{} までの直和（{base}）", raised(lo), raised(hi)),
        Kind::Tensors(r) if latex => format!("({base})^{{\\otimes {r}}}"),
        Kind::Tensors(r) => format!("({base})の {r} 個の ⊗"),
        Kind::Free => format!("T({base})"),
        Kind::Divided => format!("T({base})/I"),
        Kind::Clifford(_) if latex => format!("\\operatorname{{Cl}}({base})"),
        Kind::Clifford(_) => format!("Cl({base})"),
    }
}
