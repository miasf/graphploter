//! 二重数 $\mathbb R[\varepsilon]/(\varepsilon^2)$・分解型複素数 $\mathbb R[j]/(j^2-1)$・四元数 $\mathbb H$ の中の計算（文書 44）。
//!
//! $1,\varepsilon$・$1,j$・$1,i,j,k$ の文字は、**環を書いた行の中だけ**の単位: `… \text{ in }\mathbb R[\varepsilon]/(\varepsilon^2)`・`… \text{ in }R`（$R$ は
//! ほかの行の名前）・`q=1+2i+3j+4k\in\mathbb H`。環を書いていない行の $j$・$k$・$\varepsilon$ は、今までどおりの文字（スライダー・番号）で、何も変わらない。
//! $q\in\mathbb H$ と決めた名前を使う行 $\lvert q\rvert$・$q^{-1}$ は、環を書かなくても $\mathbb H$ の中で計算する。
//!
//! 元は、単位ごとの係数の並び。係数は厳密な式（文字は実数）なので、$f(a+b\varepsilon)=f(a)+f'(a)b\varepsilon$ も文字のまま確かめられる。
//!
//! - $\mathbb R[t]/(f)$: 掛けて $f$ で割った余り。2 次なら逆元と、$t^2=0$・$t^2=1$ では関数の値も
//!   （$g(a+b\varepsilon)=g(a)+g'(a)b\varepsilon$、$g(a+bj)=\frac{g(a+b)+g(a-b)}2+\frac{g(a+b)-g(a-b)}2j$。べき級数に代入したものと同じ）
//! - $\mathbb H$: $i^2=j^2=k^2=ijk=-1$。積は順番を変えない。共役・ノルム・逆元。割り算 $p/q$ は、分母が実数のときだけ（$pq^{-1}$ と $q^{-1}p$ が違うので）
//! - $\mathbb H$ の元は、スカラー部とベクトル部の組 $(s,\mathbf v)$・$(a,b,c,d)$ とも、和 $s+\mathbf v$ とも書ける（$\mathbf v=(b,c,d)$ は $bi+cj+dk$）:
//!   $(0,\mathbf u)(0,\mathbf v)=(-\mathbf u\cdot\mathbf v,\mathbf u\times\mathbf v)$。$\mathbf u\cdot\mathbf v$・$\mathbf u\times\mathbf v$ は今までどおり内積・外積、
//!   並べて書いた $\mathbf u\mathbf v$ は四元数の積。$\operatorname{Im}q$ はベクトル部。答えのベクトル部は矢印でも描く
//! - 係数が分数だけの $\mathbb R[t]/(f)$ の行は、先に `rings/numbers.rs` が答える

mod any;
mod logic;

use std::cell::RefCell;

use super::{Read, Sheet};
use crate::derivatives::{answer, with_definitions, Answer};
use crate::exact::convert::Converter;
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Term};
use crate::exact::{ball, diff};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 四元数の体の文
const QUATERNIONS: &str = "{vec_H}";
/// 定義をたどる深さの上限
const DEPTH: usize = 12;

#[derive(Debug, Clone, PartialEq)]
enum Algebra {
    /// $\mathbb R[t]/(f)$: 文字と、$f$ の低い次数からの係数（最高次は 1 で、入れない）
    Quotient { letter: String, low: Vec<Term>, name: String },
    Quaternion,
}

type Element = Vec<Term>;
type Res<T> = Result<T, String>;

thread_local! {
    /// 答えの印の行と、その行が決める名前
    static DEFINES: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    /// 答えの印の行と、描くベクトル部
    static ARROWS: RefCell<Vec<(String, [f64; 3])>> = const { RefCell::new(Vec::new()) };
}

/// 答えの印の行の四元数の、ベクトル部（矢印で描く）
pub(crate) fn arrow(source: &str) -> Option<[f64; 3]> {
    ARROWS.with(|d| d.borrow().iter().rev().find(|x| x.0 == source.trim()).map(|x| x.1))
}

/// 答えの印の行 `mark` が、名前 `name` を決める
pub(crate) fn define(mark: &str, name: &str) {
    DEFINES.with(|d| d.borrow_mut().push((mark.trim().into(), name.into())));
}

/// 答えの印の行が決める名前
pub(crate) fn defines(source: &str) -> Option<String> {
    DEFINES.with(|d| d.borrow().iter().rev().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

pub(crate) fn tidy(t: Term) -> Term {
    crate::exact::commands::expand(&t)
}

pub(crate) fn zero(t: &Term) -> bool {
    t.is_zero() || t.is_number() && ball::is_zero(t, &mut Vec::new()) == Some(true)
}

impl Algebra {
    fn dim(&self) -> usize {
        match self {
            Algebra::Quotient { low, .. } => low.len(),
            Algebra::Quaternion => 4,
        }
    }

    fn name(&self) -> String {
        match self {
            Algebra::Quotient { name, .. } => name.clone(),
            Algebra::Quaternion => "四元数 ℍ".into(),
        }
    }

    fn scalar(&self, t: Term) -> Element {
        let mut v = vec![Term::zero(); self.dim()];
        v[0] = t;
        v
    }

    fn unit(&self, k: usize) -> Element {
        let mut v = vec![Term::zero(); self.dim()];
        v[k] = Term::one();
        v
    }

    fn times(&self, a: &[Term], b: &[Term]) -> Element {
        match self {
            Algebra::Quaternion => {
                // e_i e_j = ± e_k
                const SIGN: [[i64; 4]; 4] = [[1, 1, 1, 1], [1, -1, 1, -1], [1, -1, -1, 1], [1, 1, -1, -1]];
                let mut out = vec![Vec::new(); 4];
                for i in 0..4 {
                    for j in 0..4 {
                        out[i ^ j].push(mul(vec![Term::int(SIGN[i][j]), a[i].clone(), b[j].clone()]));
                    }
                }
                out.into_iter().map(|v| super::quaternion_rows::settled(tidy(add(v)))).collect()
            }
            Algebra::Quotient { low, .. } => {
                let n = low.len();
                let mut out = vec![Term::zero(); 2 * n - 1];
                for (i, x) in a.iter().enumerate() {
                    for (j, y) in b.iter().enumerate() {
                        out[i + j] = add(vec![out[i + j].clone(), mul(vec![x.clone(), y.clone()])]);
                    }
                }
                for k in (n..2 * n - 1).rev() {
                    let c = out.pop().unwrap_or_else(Term::zero);
                    for (j, l) in low.iter().enumerate() {
                        out[k - n + j] = sub(out[k - n + j].clone(), mul(vec![c.clone(), l.clone()]));
                    }
                }
                out.into_iter().map(tidy).collect()
            }
        }
    }

    /// 共役。$t^2+pt+q$ の 2 次なら $t\mapsto-p-t$
    fn conjugate(&self, a: &[Term]) -> Res<Element> {
        match self {
            Algebra::Quaternion => Ok(a.iter().enumerate().map(|(k, t)| if k == 0 { t.clone() } else { neg(t.clone()) }).collect()),
            Algebra::Quotient { low, .. } if low.len() == 2 => Ok(vec![tidy(sub(a[0].clone(), mul(vec![low[1].clone(), a[1].clone()]))), neg(a[1].clone())]),
            _ => Err(format!("{} の共役は決めていません（2 次の式で割った環だけ）", self.name())),
        }
    }

    /// $a\bar a$（実数）
    fn norm(&self, a: &[Term]) -> Res<Term> {
        Ok(self.times(a, &self.conjugate(a)?).swap_remove(0))
    }

    fn inverse(&self, a: &[Term]) -> Res<Element> {
        if a[1..].iter().all(zero) {
            if zero(&a[0]) {
                return Err("0 には逆元がありません（0 では割れません）".into());
            }
            return Ok(self.scalar(pow(a[0].clone(), Term::int(-1))));
        }
        let n = self.norm(a).map_err(|_| format!("{} の逆元は、2 次の式で割った環でだけ計算します", self.name()))?;
        if zero(&n) {
            return Err(format!("{} は {} の単元ではありません（0 でないのに、共役と掛けると 0。逆元も割り算もありません）", self.shown(a), self.name()));
        }
        Ok(self.conjugate(a)?.into_iter().map(|t| tidy(div(t, n.clone()))).collect())
    }

    /// 1 変数の関数 $g$（`#u` の式）の値
    fn apply(&self, g: &Term, a: &[Term]) -> Res<Element> {
        const U: &str = "#u";
        // e^{s+v} = e^s (cos|v| + sin|v| v/|v|)
        if *self == Algebra::Quaternion && *g == call(Func::Exp, vec![Term::Sym(U.into())]) && !a[1..].iter().all(zero) {
            let axis: Vec<usize> = (1..4).filter(|&k| !zero(&a[k])).collect();
            let size = if let [k] = axis.as_slice() { a[*k].clone() } else { super::quaternion_rows::length(&a[1..]) };
            let grow = call(Func::Exp, vec![a[0].clone()]);
            let turned = div(call(Func::Sin, vec![size.clone()]), size.clone());
            return Ok(a.iter().enumerate().map(|(k, t)| if k == 0 { tidy(mul(vec![grow.clone(), call(Func::Cos, vec![size.clone()])])) } else { tidy(mul(vec![grow.clone(), turned.clone(), t.clone()])) }).collect());
        }
        let at = |g: &Term, v: &Term| diff::subst_checked(g, U, v).ok().filter(|t| !t.has_division_by_zero()).ok_or_else(|| "0 で割ることになるので、値がありません".to_string());
        if a[1..].iter().all(zero) {
            return Ok(self.scalar(at(g, &a[0])?));
        }
        let square = match self {
            Algebra::Quotient { low, .. } if low.len() == 2 && low[1].is_zero() => low[0].as_rat().map(ToString::to_string),
            _ => None,
        };
        match square.as_deref() {
            Some("0") => {
                let slope = diff::diff(g, U).map_err(|_| "この関数は微分できません".to_string())?;
                Ok(vec![at(g, &a[0])?, tidy(mul(vec![at(&slope, &a[0])?, a[1].clone()]))])
            }
            Some("-1") => {
                let (p, q) = (at(g, &tidy(add(a.to_vec())))?, at(g, &tidy(sub(a[0].clone(), a[1].clone())))?);
                let half = |t: Term| tidy(mul(vec![Term::rat(1, 2), t]));
                Ok(vec![half(add(vec![p.clone(), q.clone()])), half(sub(p, q))])
            }
            _ => Err(format!("{} の中の関数の値は、まだ計算しません（和・差・積・整数の累乗・逆元だけ）", self.name())),
        }
    }

    /// 画面の文 $1+3\varepsilon$
    fn shown(&self, a: &[Term]) -> String {
        let unit = |k: usize| match self {
            _ if k == 0 => String::new(),
            Algebra::Quaternion => ["", "i", "j", "k"][k].to_string(),
            Algebra::Quotient { letter, .. } => format!("{}{}", crate::expand::screen_name(letter), if k == 1 { String::new() } else { crate::rings::ring::raised(k) }),
        };
        let mut out = String::new();
        for (k, c) in a.iter().enumerate().filter(|(_, c)| !zero(c)) {
            let s = coefficient(c);
            let (minus, size) = match s.strip_prefix('−') {
                Some(r) if !r.contains(['+', '−', ' ']) => (true, r.to_string()),
                _ => (false, s),
            };
            let size = match (k, size.as_str()) {
                (0, s) => s.to_string(),
                (_, "1") => String::new(),
                (_, s) if s.chars().all(|c| c.is_alphanumeric()) => s.to_string(),
                (_, s) => format!("({s})"),
            };
            out.push_str(match (out.is_empty(), minus) {
                (true, true) => "−",
                (true, false) => "",
                (false, true) => " − ",
                (false, false) => " + ",
            });
            out.push_str(&size);
            out.push_str(&unit(k));
        }
        if out.is_empty() { "0".into() } else { out }
    }

    /// 決まりの式 $\varepsilon^2=0$・$i^2=j^2=k^2=ijk=-1$
    fn rule(&self) -> String {
        match self {
            Algebra::Quaternion => "i² = j² = k² = ijk = −1（積は順番で変わる: ij = k、ji = −k）".into(),
            Algebra::Quotient { letter, low, .. } => {
                let x = crate::expand::screen_name(letter);
                let mut top: Element = low.iter().map(|t| tidy(neg(t.clone()))).collect();
                top.resize(low.len().max(1), Term::zero());
                let power = if low.len() == 1 { String::new() } else { crate::rings::ring::raised(low.len()) };
                format!("{x}{power} = {}", self.shown(&top))
            }
        }
    }
}

/// 係数の文 $3a^2b$
pub(crate) fn coefficient(c: &Term) -> String {
    let latex = crate::exact::latex::to_latex(c, &crate::exact::latex::Style { decimal: false, input: false });
    greek(crate::derivatives::show::words(&latex).unwrap_or_else(|| crate::limits_state::say::term(c)))
}

/// 文の中のギリシャ文字の名前を、その字に
fn greek(text: String) -> String {
    [("theta", "θ"), ("phi", "φ"), ("alpha", "α"), ("beta", "β"), ("delta", "δ"), ("lambda", "λ"), ("omega", "ω"), ("psi", "ψ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("kappa", "κ"), ("chi", "χ"), ("eta", "η")].iter().fold(text, |t, (a, b)| t.replace(a, b))
}

/// 文の、括弧の外の ` in R`・`∈ {vec_H}` を分ける
pub(crate) fn placed(text: &str) -> Option<(String, String)> {
    let mut depth = 0i32;
    for (k, c) in text.char_indices() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        if depth == 0 && c == ' ' && text[k + 1..].starts_with("in ") {
            return Some((text[..k].trim().into(), text[k + 4..].trim().into()));
        }
        if depth == 0 && c == '∈' && text[k + c.len_utf8()..].trim() == QUATERNIONS {
            return Some((text[..k].trim().into(), QUATERNIONS.into()));
        }
    }
    None
}

/// 名前だけの左辺 `q`・`{alpha}`
fn name_of(head: &str) -> Option<String> {
    let h = head.trim();
    let inner = h.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(h);
    let one = h.starts_with('{') || inner.split('_').next().is_some_and(|t| t.chars().count() == 1);
    (one && inner.starts_with(char::is_alphabetic) && inner.chars().all(|c| c.is_alphanumeric() || c == '_') && crate::equation::coord_index(inner).is_none()).then(|| crate::views::unwritten(h))
}

struct Page<'a, 'b> {
    sheet: &'a Sheet<'b>,
    /// 値を決めていない四元数の文字と、その成分（[`any`]）
    general: RefCell<Vec<(String, Element)>>,
}

impl Page<'_, '_> {
    fn right(&self, name: &str) -> Option<&str> {
        self.sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| name_of(h).as_deref() == Some(name)).map(|(_, r)| r.trim())
    }

    /// $\mathbb R[t]/(f)$・$\mathbb H$ の文か、その名前
    fn algebra(&self, text: &str, depth: usize) -> Option<Algebra> {
        let t = text.trim();
        if t == QUATERNIONS {
            return Some(Algebra::Quaternion);
        }
        if depth == 0 {
            return None;
        }
        if let Some(n) = name_of(t) {
            return self.algebra(self.right(&n)?, depth - 1);
        }
        let base = t.chars().next().filter(|c| matches!(c, 'ℝ' | 'ℚ'))?;
        let rest = t[base.len_utf8()..].trim_start().strip_prefix("@gauss(")?;
        let (letter, rest) = rest.split_once(')')?;
        let written = letter.trim();
        let letter = crate::views::unwritten(written);
        let f = rest.trim_start().strip_prefix('/')?.trim();
        if !(f.starts_with('(') && f.ends_with(')')) {
            return None;
        }
        let e = crate::parser::parse_with(f, &[letter.clone()]).ok()?;
        let coefs = crate::expand::polynomial_coefficients(&e, &letter)?;
        let coefs: Vec<Term> = coefs.iter().map(|c| self.term(c, &[])).collect::<Option<_>>()?;
        let mut coefs: Vec<Term> = coefs.into_iter().map(tidy).collect();
        while coefs.last().is_some_and(Term::is_zero) {
            coefs.pop();
        }
        let lead = coefs.pop().filter(|l| l.as_rat().is_some())?;
        if coefs.is_empty() || coefs.len() > 8 || !coefs.iter().all(|c| c.as_rat().is_some()) {
            return None;
        }
        let low: Vec<Term> = coefs.into_iter().map(|c| div(c, lead.clone())).collect();
        let mut whole: Element = low.clone();
        whole.push(Term::one());
        let x = crate::expand::screen_name(&letter);
        // 割る式の文: 高い次数から
        let mut f = String::new();
        for (k, c) in whole.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()) {
            let c = crate::limits_state::say::term(c);
            let (minus, size) = c.strip_prefix('−').map_or((false, c.clone()), |r| (true, r.to_string()));
            let power = match k { 0 => String::new(), 1 => x.clone(), k => format!("{x}{}", crate::rings::ring::raised(k)) };
            f.push_str(match (f.is_empty(), minus) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
            f.push_str(&if size == "1" && k > 0 { power } else { format!("{size}{power}") });
        }
        Some(Algebra::Quotient { name: format!("{base}[{x}]/({f})"), letter, low })
    }

    /// 単位の出てこない式の値（文字は実数）
    fn term(&self, e: &Expr, free: &[String]) -> Option<Term> {
        let defs = crate::expand::current_defs();
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || Converter::new(&defs, self.sheet.params).with_letters(free, &[], e).ok()).0.filter(|t| !t.has_division_by_zero())
    }

    /// 3 つの成分のベクトルに決めた名前 `{vec_u}=(2,1,0)`・$\mathbf w=\mathbf u\times\mathbf v$ の、右辺の文
    fn vector(&self, name: &str) -> Option<String> {
        let body = self.right(name).filter(|b| placed(b).is_none() && !b.contains(['=', '⦃', '⟦', '∈']))?;
        fn is(page: &Page, e: &Expr, depth: usize) -> bool {
            depth > 0 && match e {
                Expr::Tuple(v) => v.len() == 3,
                Expr::Op { op, .. } => op == "cross",
                Expr::Var(n) => page.right(n).filter(|b| placed(b).is_none()).and_then(|b| parsed(b).ok()).is_some_and(|e| is(page, &e, depth - 1)),
                Expr::Neg(a) => is(page, a, depth - 1),
                Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => is(page, a, depth - 1) && is(page, b, depth - 1),
                Expr::Bin(BinOp::Mul, a, b) => is(page, a, depth - 1) != is(page, b, depth - 1),
                Expr::Bin(BinOp::Div, a, _) => is(page, a, depth - 1),
                _ => false,
            }
        }
        is(self, &parsed(body).ok()?, DEPTH).then(|| self.dotted(body))
    }

    /// 文が、ベクトルの名前か組を使うか（元の名前 $q=e^{\mathbf n}$ の中も見る）
    fn uses_vectors(&self, text: &str) -> bool {
        fn go(page: &Page, text: &str, depth: usize) -> bool {
            let Some(s) = crate::generic::Scan::new(text).filter(|_| depth > 0) else { return false };
            let tuple = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&crate::parser::Tok::LParen) && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1));
            tuple || s.names().iter().any(|n| page.vector(n).is_some() || page.element(n).is_some_and(|(_, b)| go(page, &b, depth - 1)))
        }
        go(self, text, DEPTH)
    }

    /// 文の `u * v`（どちらもベクトルの名前。$\cdot$ と書いた積）を内積 `@dot(u,v)` に。並べて書いた $\mathbf u\mathbf v$ は四元数の積のまま
    fn dotted(&self, text: &str) -> String {
        use crate::parser::Tok;
        let Some(s) = crate::generic::Scan::new(text) else { return text.into() };
        let name = |k: usize| matches!(s.tok(k), Some(Tok::Var(n)) if self.vector(n).is_some());
        let (mut out, mut from) = (String::new(), 0);
        for k in 1..s.len_tokens() {
            if s.tok(k) == Some(&Tok::Star) && s.start(k - 1) >= from && name(k - 1) && name(k + 1) {
                out.push_str(&s.chars(from, s.start(k - 1)));
                out.push_str(&format!("@dot({},{})", s.chars(s.start(k - 1), s.end(k - 1)), s.chars(s.start(k + 1), s.end(k + 1))));
                from = s.end(k + 1);
            }
        }
        out.push_str(&s.chars(from, s.len()));
        out
    }

    /// 値を決めていない四元数の文字の成分
    fn letter(&self, name: &str) -> Option<Element> {
        self.general.borrow().iter().rev().find(|g| g.0 == name).map(|g| g.1.clone())
    }

    /// 元に決めた名前と、その環・式の文
    fn element(&self, name: &str) -> Option<(Algebra, String)> {
        let right = self.right(name)?;
        let Some((body, place)) = placed(right) else {
            // 決めていない四元数だけで作った r = pq
            let made = right.contains(|c: char| c.is_alphabetic()) && !right.contains(['=', '⦃', '⟦', '∈', '@', ',']) && {
                let known = any::declared(self);
                !known.is_empty() && crate::generic::Scan::new(right).is_some_and(|s| s.names().iter().any(|n| known.iter().any(|l| l.is(n))))
            };
            return made.then(|| (Algebra::Quaternion, right.to_string()));
        };
        Some((self.algebra(&place, DEPTH)?, body))
    }
}

struct Calc<'a, 'b, 'c> {
    page: &'a Page<'b, 'c>,
    of: &'a Algebra,
    free: RefCell<Vec<String>>,
}

impl Calc<'_, '_, '_> {
    /// 単位の文字の番号
    fn unit(&self, v: &str) -> Option<usize> {
        match self.of {
            Algebra::Quaternion => match v { "j" => Some(2), "k" => Some(3), _ => None },
            Algebra::Quotient { letter, .. } => (v == letter).then_some(1),
        }
    }

    /// 式に、単位か、元に決めた名前があるか
    fn moves(&self, e: &Expr, env: &[(String, Element)]) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        let quaternion = *self.of == Algebra::Quaternion;
        if quaternion && (names.iter().any(|n| !env.iter().any(|v| v.0 == *n) && self.page.vector(n).is_some()) || has_tuple(e)) {
            return true;
        }
        quaternion && crate::parser::uses_i(e) || names.iter().any(|n| env.iter().any(|v| v.0 == *n) || self.page.letter(n).is_some() || self.unit(n).is_some() || self.page.element(n).is_some())
    }

    fn eval(&self, e: &Expr, env: &[(String, Element)], depth: usize) -> Res<Element> {
        if depth == 0 {
            return Err("定義が深すぎます（自分を使う定義になっていないか、確かめてください）".into());
        }
        let quaternion = *self.of == Algebra::Quaternion;
        if !self.moves(e, env) {
            if crate::parser::uses_i(e) {
                return Err(format!("虚数単位 i は {} の元ではありません", self.of.name()));
            }
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            for n in names {
                let mut free = self.free.borrow_mut();
                if !self.page.sheet.params.contains_key(&n) && !crate::expand::is_defined(&n) && !free.contains(&n) {
                    free.push(n);
                }
            }
            let free = self.free.borrow().clone();
            let t = self.page.term(e, &free).ok_or_else(|| "係数の式を計算できません（0 で割っていないか・決めていない関数が無いか、確かめてください）".to_string())?;
            return Ok(self.of.scalar(tidy(t)));
        }
        let go = |e: &Expr| self.eval(e, env, depth - 1);
        // ベクトル (b, c, d) は b i + c j + d k
        let pure = |e: &Expr| -> Res<Element> {
            let v = go(e)?;
            if zero(&v[0]) { Ok(v) } else { Err("内積・外積は、スカラー部が 0 のもの（ベクトル）どうしだけです".into()) }
        };
        match e {
            Expr::Const(Constant::I) if quaternion => Ok(self.of.unit(1)),
            Expr::Tuple(v) if quaternion => match v.as_slice() {
                // (s, v)
                [s, w] => {
                    let (s, mut w) = (go(s)?, go(w)?);
                    if !s[1..].iter().all(zero) || !zero(&w[0]) {
                        return Err("四元数の組 (s, v) は、1 つ目がスカラー、2 つ目が 3 つの成分のベクトルです".into());
                    }
                    w[0] = s[0].clone();
                    Ok(w)
                }
                [_, _, _] | [_, _, _, _] => {
                    let mut out = if v.len() == 3 { vec![Term::zero()] } else { Vec::new() };
                    for c in v {
                        let mut c = go(c)?;
                        if !c[1..].iter().all(zero) {
                            return Err("四元数の成分は実数です".into());
                        }
                        out.push(c.swap_remove(0));
                    }
                    Ok(out)
                }
                _ => Err("四元数の組は (スカラー, ベクトル) か、4 つの成分 (a, b, c, d) です".into()),
            },
            Expr::Op { op, args } if quaternion && args.len() == 2 && matches!(op.as_str(), "cross" | "dot") => {
                // uv = −u·v + u×v
                let mut p = self.of.times(&pure(&args[0])?, &pure(&args[1])?);
                if op == "dot" {
                    return Ok(self.of.scalar(tidy(neg(p.swap_remove(0)))));
                }
                p[0] = Term::zero();
                Ok(p)
            }
            Expr::Var(v) if quaternion && !env.iter().any(|x| x.0 == *v) && self.page.vector(v).is_some() => {
                let inner = parsed(&self.page.vector(v).unwrap_or_default())?;
                self.eval(&inner, &[], depth - 1)
            }
            Expr::Var(v) => {
                if let Some((_, x)) = env.iter().find(|x| x.0 == *v) {
                    return Ok(x.clone());
                }
                if let Some(x) = self.page.letter(v) {
                    return Ok(x);
                }
                if let Some(k) = self.unit(v) {
                    return Ok(self.of.unit(k));
                }
                let (of, body) = self.page.element(v).ok_or_else(|| format!("{v} が決まっていません"))?;
                if of != *self.of {
                    return Err(format!("{} は {} の元なので、{} の中では計算できません", crate::expand::screen_name(v), of.name(), self.of.name()));
                }
                let inner = parsed(&body)?;
                self.eval(&inner, &[], depth - 1)
            }
            Expr::Neg(a) => Ok(go(a)?.into_iter().map(neg).collect()),
            Expr::Bin(op, a, b) => {
                if *op == BinOp::Pow {
                    return self.power(a, b, env, depth);
                }
                let (x, y) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => Ok(x.into_iter().zip(y).map(|(p, q)| tidy(add(vec![p, q]))).collect()),
                    BinOp::Sub => Ok(x.into_iter().zip(y).map(|(p, q)| tidy(sub(p, q))).collect()),
                    BinOp::Mul => Ok(self.of.times(&x, &y)),
                    _ => {
                        if quaternion && !y[1..].iter().all(zero) && !x[1..].iter().all(zero) {
                            return Err("四元数の割り算 p/q は、p q⁻¹ と q⁻¹ p のどちらか決まりません（値が違います）。p q^{-1} か q^{-1} p と書いてください".into());
                        }
                        Ok(self.of.times(&x, &self.of.inverse(&y)?))
                    }
                }
            }
            Expr::Call(Func::Conj, a) if a.len() == 1 => self.of.conjugate(&go(&a[0])?),
            Expr::Call(Func::Abs, a) if a.len() == 1 && quaternion => match &a[0] {
                // |pq| = |p||q|（ノルムは積を保つ）
                Expr::Bin(op @ (BinOp::Mul | BinOp::Div), p, q) => {
                    let size = |e: &Expr| Expr::Call(Func::Abs, vec![e.clone()]);
                    go(&Expr::Bin(*op, Box::new(size(p)), Box::new(size(q))))
                }
                Expr::Neg(p) => go(&Expr::Call(Func::Abs, vec![(**p).clone()])),
                Expr::Call(Func::Conj, p) if p.len() == 1 => go(&Expr::Call(Func::Abs, p.clone())),
                p => Ok(self.of.scalar(pow(self.of.norm(&go(p)?)?, Term::rat(1, 2)))),
            },
            Expr::Call(Func::Re, a) if a.len() == 1 && quaternion => Ok(self.of.scalar(go(&a[0])?.swap_remove(0))),
            Expr::Call(Func::Im, a) if a.len() == 1 && quaternion => {
                let mut v = go(&a[0])?;
                v[0] = Term::zero();
                Ok(v)
            }
            Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Arg, _) => Err(format!("{} の元の、絶対値・実部・虚部・偏角は決めていません", self.of.name())),
            Expr::Call(f, a) if a.len() == 1 => self.of.apply(&call(*f, vec![Term::Sym("#u".into())]), &go(&a[0])?),
            Expr::Apply { name, primes, args } => {
                let mut body = crate::expand::function_body(name).ok_or_else(|| format!("関数 {} が決まっていません", crate::expand::screen_name(name)))?;
                let own: Vec<String> = (0..args.len()).map(crate::expand::arg_name).collect();
                for _ in 0..*primes {
                    let [v] = own.as_slice() else { return Err("導関数は、引数が 1 つの関数だけです".into()) };
                    body = crate::diff::diff(&body, v)?;
                }
                let env: Vec<(String, Element)> = own.into_iter().zip(args.iter().map(go).collect::<Res<Vec<_>>>()?).collect();
                self.eval(&body, &env, depth - 1)
            }
            _ => Err(format!("この書き方は、{} の中ではまだ計算しません（和・差・積・累乗・逆元・共役と、関数の値だけ）", self.of.name())),
        }
    }

    fn power(&self, a: &Expr, k: &Expr, env: &[(String, Element)], depth: usize) -> Res<Element> {
        if self.moves(k, env) {
            // e^{a+bε}
            if matches!(a, Expr::Const(Constant::E)) {
                return self.of.apply(&call(Func::Exp, vec![Term::Sym("#u".into())]), &self.eval(k, env, depth - 1)?);
            }
            return Err(format!("{} の元を指数にした累乗は、e^x だけです", self.of.name()));
        }
        let x = self.eval(a, env, depth - 1)?;
        let k = self.eval(k, env, depth - 1)?.swap_remove(0);
        let whole = k.as_rat().and_then(crate::exact::num::as_int).and_then(|n| i64::try_from(&n).ok());
        match whole {
            Some(n) if n.abs() <= 256 => {
                let base = if n < 0 { self.of.inverse(&x)? } else { x };
                Ok((0..n.abs()).fold(self.of.scalar(Term::one()), |s, _| self.of.times(&s, &base)))
            }
            Some(_) => Err("累乗の指数は、−256 から 256 までの整数にしてください".into()),
            None => self.of.apply(&pow(Term::Sym("#u".into()), k), &x),
        }
    }
}

/// 式に、組 (a, b, …)・内積・外積があるか
fn has_tuple(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if matches!(e, Expr::Tuple(_)) || matches!(e, Expr::Op { op, .. } if matches!(op.as_str(), "cross" | "dot")) {
            found.set(true);
        }
        None
    });
    found.get()
}

pub(crate) fn parsed(text: &str) -> Res<Expr> {
    crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())
}

/// 括弧の外の `=`・`≠` で分ける。ほかの関係・論理があれば None
pub(crate) fn sides(text: &str) -> Option<(Vec<String>, Vec<char>)> {
    let (mut depth, mut out, mut signs) = (0i32, vec![String::new()], Vec::new());
    for c in text.chars() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        match c {
            '=' | '≠' if depth == 0 => {
                signs.push(c);
                out.push(String::new());
            }
            '∈' | '∉' | '<' | '>' | '≤' | '≥' | '∀' | '∃' | '⇒' | '⇔' | '∧' | '∨' | '¬' | '⦃' | ',' | ';' | '∣' if depth == 0 => return None,
            c => out[signs.len()].push(c),
        }
    }
    (!text.contains("@forall") && !text.contains("@exists") && out.iter().all(|s| !s.trim().is_empty())).then_some((out, signs))
}

/// 2 つの係数が等しいか: 真なら Some(true)、反例の文字の値があれば Some(false)
pub(crate) fn same(a: &Term, b: &Term, free: &[String], example: &mut Vec<(String, i64)>) -> Option<bool> {
    let d = tidy(sub(a.clone(), b.clone()));
    if d.is_zero() || crate::discrete::letters::vanishes(&d, free) || super::quaternion_rows::squares_joined(&d).is_zero() {
        return Some(true);
    }
    if d.is_number() {
        return crate::limits_state::same_value(a, b);
    }
    for shift in 0..4i64 {
        let at: Vec<(String, i64)> = free.iter().enumerate().map(|(k, n)| (n.clone(), 2 + shift + k as i64 * (3 + shift))).collect();
        let put = |t: &Term| at.iter().try_fold(t.clone(), |t, (n, v)| diff::subst_checked(&t, n, &Term::int(*v)).ok()).filter(|t| t.is_number() && !t.has_division_by_zero());
        let (Some(p), Some(q)) = (put(a), put(b)) else { continue };
        if crate::limits_state::same_value(&p, &q) == Some(false) {
            *example = at;
            return Some(false);
        }
    }
    None
}

pub(crate) fn letters_text(free: &[String]) -> String {
    free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    let candidate = |l: &str| l.contains(QUATERNIONS) || l.contains("@gauss(") && l.contains('/');
    if line.starts_with('@') && !line.contains(" in ") && !line.contains(QUATERNIONS) || !sheet.lines.iter().any(|l| candidate(l)) {
        return Ok(None);
    }
    // ベクトル H⃗ を使うページでは、読まない
    let vector = |l: &String| l.trim_start().strip_prefix(QUATERNIONS).is_some_and(|r| r.trim_start().starts_with(['=', '(']));
    if sheet.params.contains_key("vec_H") || sheet.lines.iter().any(vector) {
        return Ok(None);
    }
    let out = with_definitions(sheet, || row(line, sheet, notes))?;
    if let Some(mark) = &out {
        // 使った名前（環・元・関数・スライダー）が変わったら、計算し直す
        let text = line.split_once('=').filter(|(h, _)| name_of(h).is_some()).map_or(line, |p| p.1);
        let known = |n: &String| sheet.params.contains_key(n) || sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(h, _)| h.split('(').next().and_then(name_of).as_ref() == Some(n));
        super::depends(mark, crate::generic::Scan::new(text).map(|s| s.names()).unwrap_or_default().into_iter().filter(known).collect());
    }
    Ok(out)
}

fn row(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let page = Page { sheet, general: RefCell::default() };
    if let Some(done) = any::read(line, &page, notes)? {
        return Ok(Some(done));
    }
    if line.contains('⦃') {
        if let Some(done) = logic::read(line, &page, notes)? {
            return Ok(Some(done));
        }
    }
    if line.starts_with('@') && !line.contains(" in ") {
        return Ok(None);
    }
    // 名前を決める行か（同じ名前の 2 行目は、等式）
    let head = line.split_once('=').and_then(|(h, r)| name_of(h).map(|n| (n, r.trim()))).filter(|(n, r)| page.right(n) == Some(*r));
    let (name, text) = head.map_or((None, line), |(n, r)| (Some(n), r));
    let done = |kind: String, latex: String| {
        let kind = name.as_ref().map_or(kind.clone(), |n| format!("{} = {kind}", crate::expand::screen_name(n)));
        let mark = answer(Answer { kind, latex });
        if let Some(n) = &name {
            DEFINES.with(|d| d.borrow_mut().push((mark.clone(), n.clone())));
        }
        Ok(Some(mark))
    };
    // 環だけの行。1 文字の文字 ℝ[j]/(j²−1) は、商の図の行（views/quotient）
    if let Some(of) = page.algebra(text, 1).filter(|_| text == QUATERNIONS || name_of(text).is_none()) {
        if matches!(&of, Algebra::Quotient { letter, .. } if letter.chars().count() == 1) {
            return Ok(None);
        }
        notes.push(match &of {
            Algebra::Quaternion => "a + bi + cj + dk（係数は実数）の全体。この行の文字 i・j・k は、行の終わりに in ℍ と書いた行と、∈ ℍ と決めた名前の行だけで使えます".into(),
            // ε のように何乗かで 0 になる文字は、環を書かない行でも読む（derivatives/nilpotent.rs）
            of => {
                let free = matches!(of, Algebra::Quotient { letter, low, .. } if letter.chars().count() > 1 && low.iter().all(Term::is_zero));
                format!("どの元も、{} の形にただ 1 通りに書けます（係数は実数）。{}", general(of), if free { "この文字を使う行は、この環の中で計算します" } else { "この文字は、行の終わりに in と環を書いた行だけで使えます" })
            }
        });
        notes.push(of.rule());
        return done(if of == Algebra::Quaternion { of.name() } else { format!("剰余環 {}", of.name()) }, String::new());
    }
    let (body, of) = match placed(text) {
        Some((body, place)) => match page.algebra(&place, DEPTH) {
            Some(of) => (body, of),
            None => return Ok(None),
        },
        None => {
            // 元に決めた名前だけの行
            let Some(scan) = crate::generic::Scan::new(text) else { return Ok(None) };
            let mut found = scan.names().into_iter().filter(|n| name.as_ref() != Some(n)).filter_map(|n| if page.letter(&n).is_some() { Some((n, Algebra::Quaternion)) } else { page.element(&n).map(|e| (n, e.0)) });
            let Some((_, of)) = found.next().filter(|(_, of)| *of == Algebra::Quaternion || !matches!(of, Algebra::Quotient { .. }) || !text.contains("@gauss(")) else { return Ok(None) };
            if of == Algebra::Quaternion && scan.names().iter().any(|n| matches!(n.as_str(), "j" | "k") && !sheet.params.contains_key(n) && !crate::expand::is_defined(n)) {
                return Err("j・k を四元数の単位と読むなら、行の終わりに in ℍ（\\text{ in }\\mathbb H）と書いてください".into());
            }
            (text.to_string(), of)
        }
    };
    // 係数が分数だけの行で、もう答えの出ているもの（rings/numbers.rs）は、ここへ来ない
    if of == Algebra::Quaternion && matches!(body.replace(' ', "").as_str(), "i,j,k" | "1,i,j,k") {
        notes.push(of.rule());
        return done("成り立つ（真）。i・j・k は四元数の単位".into(), String::new());
    }
    let Some((parts, signs)) = sides(&body) else { return Ok(None) };
    let calc = Calc { page: &page, of: &of, free: RefCell::default() };
    let values = parts.iter().map(|p| calc.eval(&parsed(&if of == Algebra::Quaternion { page.dotted(p) } else { p.clone() })?, &[], DEPTH * 3)).collect::<Res<Vec<Element>>>()?;
    let free = calc.free.borrow().clone();

    // ベクトルから作った四元数は、数 1 つと矢印 1 本の組で見せる
    let paired = of == Algebra::Quaternion && parts.iter().any(|p| page.uses_vectors(p));
    let shown = |v: &[Term]| if paired { format!("{}（{}）", of.shown(v), pair(v)) } else { of.shown(v) };
    let rule = if paired { "四元数は、数 1 つと矢印 1 本の組（i, j, k が x, y, z の向き）".to_string() } else { format!("{} の中で計算しました: {}", of.name(), of.rule()) };
    // 主張の答えに添える式は、長ければ書かない
    let brief = |v: &[Term]| Some(shown(v)).filter(|t| t.chars().count() <= 400).unwrap_or_else(|| "長い式".into());
    let real = if free.is_empty() { String::new() } else { format!("。{} は実数", letters_text(&free)) };
    if signs.is_empty() {
        let v = &values[0];
        notes.push(format!("{rule}{real}"));
        if !paired && free.is_empty() && !v[1..].iter().all(zero) {
            if let Ok(c) = of.conjugate(v) {
                let n = of.norm(v)?;
                let size = if of == Algebra::Quaternion { format!("、大きさ {}", crate::limits_state::say::term(&pow(n.clone(), Term::rat(1, 2)))) } else { String::new() };
                notes.push(format!("共役 {}、共役との積 {}{size}", of.shown(&c), crate::limits_state::say::term(&n)));
                notes.push(match of.inverse(v) {
                    Ok(b) => format!("逆元 {}", of.shown(&b)),
                    Err(e) => e,
                });
            }
        }
        // 四元数の値なら、決める回転の軸と角
        if of == Algebra::Quaternion && (name.is_some() || scan_name(&parts[0])) {
            notes.extend(super::quaternion_rows::rotation(v));
        }
        let text = shown(v);
        let out = done(if name.is_some() { text } else { format!("値 {text}") }, String::new());
        // ベクトル部を矢印で
        let part = |t: &Term| crate::exact::vanish::at_sliders(t, sheet.params).and_then(|t| crate::exact::ode::real_value(&t));
        if let (Algebra::Quaternion, Ok(Some(mark)), Some(at)) = (&of, &out, v[1..].iter().map(part).collect::<Option<Vec<f64>>>()) {
            if at.iter().any(|c| *c != 0.0) {
                ARROWS.with(|a| a.borrow_mut().push((mark.clone(), [at[0], at[1], at[2]])));
            }
        }
        return out;
    }
    if name.is_some() {
        return Ok(None);
    }
    let mut open = false;
    for (k, sign) in signs.iter().enumerate() {
        let (a, b) = (&values[k], &values[k + 1]);
        let mut example = Vec::new();
        let each: Vec<Option<bool>> = a.iter().zip(b).map(|(p, q)| if example.is_empty() { same(p, q, &free, &mut example) } else { None }).collect();
        let equal = if each.contains(&Some(false)) { Some(false) } else if each.iter().all(|e| *e == Some(true)) { Some(true) } else { None };
        match (equal, *sign == '=') {
            (Some(true), true) => {}
            (Some(false), false) if free.is_empty() => {}
            (Some(e), equality) if e != equality => {
                let when = if example.is_empty() { String::new() } else { format!("。反例: {}", example.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、")) };
                notes.push(format!("{rule}{real}"));
                return done(format!("成り立たない（偽）{when}（左辺を計算すると {}、右辺は {}）", brief(a), brief(b)), String::new());
            }
            _ => open = true,
        }
    }
    notes.push(format!("{rule}{real}"));
    if open {
        return done("真か偽か、この方法では決められません".into(), String::new());
    }
    let every = if free.is_empty() { String::new() } else { format!("。両辺が決まるどの実数 {} でも", letters_text(&free)) };
    done(format!("成り立つ（真）{every}（計算すると {}）", brief(&values[0])), String::new())
}

/// 名前 1 つだけの文か
fn scan_name(text: &str) -> bool {
    crate::generic::Scan::new(text).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(crate::parser::Tok::Var(_))))
}

/// 数の部分と矢印の部分
fn pair(v: &[Term]) -> String {
    let one = |t: &Term| if zero(t) { "0".to_string() } else { coefficient(t) };
    let arrow = if v[1..].iter().all(zero) { "0".to_string() } else { format!("({})", v[1..].iter().map(one).collect::<Vec<_>>().join(", ")) };
    format!("数 {} と矢印 {arrow}", one(&v[0]))
}

/// $a+b\varepsilon$ の形
fn general(of: &Algebra) -> String {
    let Algebra::Quotient { letter, low, .. } = of else { return "a + bi + cj + dk".into() };
    let x = crate::expand::screen_name(letter);
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    (0..low.len())
        .map(|k| format!("{}{}", names[k], match k { 0 => String::new(), 1 => x.clone(), k => format!("{x}{}", crate::rings::ring::raised(k)) }))
        .collect::<Vec<_>>()
        .join(" + ")
}
