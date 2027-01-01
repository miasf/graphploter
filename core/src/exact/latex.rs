//! 厳密値の道の式の書き出し: 画面の LaTeX と、「行に追加」のエンジンの文字列（計画 `docs/plan-exact-core.md` の EX4）。
//!
//! 答えの形（計画の 2.6 と、EX0 で足した決まり）:
//! - 数だけの和の項の順: 有理数 → 根号（中の数の小さい順）→ π → e → 対数 → γ → G → ζ。π と e のべきは指数の大きい順。
//!   先頭が負なら、最初の正の項を先頭に出す（$\sqrt5 - 1$、$1 + \sqrt2$、$\frac{\sqrt6 - \sqrt2}{4}$）
//! - 有理数と根号だけの和は 1 本の分数線にまとめる。定数（π など）を含む和は項ごとの分数（$\frac{\pi^3}{54} + \frac{\sqrt3\pi^2}{6}$）
//! - 負のべきは分母に置く（$-\frac{1}{\pi}$、$\frac{1}{2e}$）
//! - 複素数は「実部 + 虚部 i」（$\frac12 + \frac{\sqrt3}{2}i$、$\pi i$）
//! - 自然対数は `\ln`（このアプリの `\log` は常用対数。D5 の計画との違い）
//! - 小数の入力があれば、有限小数で書ける値は小数（`0.3`）。書けない値は分数（計画の 2.7）
//!
//! 同じ決まりを `tools/exact/cases.py` の `fmt` も持つ（例題の表の答えを作る）。片方を直したら、もう片方も直す。

use super::num::{self, Int, Nat, Rat};
use super::term::{re_im, split_coeff, Atom, Term};
use crate::functions::Func;
use dashu::base::{Abs, BitTest};

/// 書き出しの設定
#[derive(Debug, Clone, Copy, Default)]
pub struct Style {
    /// 入力に小数があった（有限小数で書ける値は小数で出す）
    pub decimal: bool,
    /// 行として読める形にする（γ・G を `\\operatorname{eulergamma}`・`\\operatorname{catalan}` にする。D10）
    pub input: bool,
}

const KINDS: [&str; 9] = ["rational", "sqrt", "pi", "e", "ln", "gamma", "catalan", "zeta", "other"];

fn kind_index(k: &str) -> usize {
    KINDS.iter().position(|x| *x == k).unwrap_or(8)
}

/// 並べるための種類と鍵
#[derive(Debug, Clone, Copy)]
struct Kind {
    name: &'static str,
    key: f64,
}

impl Kind {
    fn sort_key(&self) -> (usize, f64) {
        let k = if self.name == "pi" || self.name == "e" { -self.key } else { self.key };
        (kind_index(self.name), k)
    }
}

fn cmp_kind(a: &Kind, b: &Kind) -> std::cmp::Ordering {
    let (ai, ak) = a.sort_key();
    let (bi, bk) = b.sort_key();
    ai.cmp(&bi).then(ak.partial_cmp(&bk).unwrap_or(std::cmp::Ordering::Equal))
}

fn int_text(n: &Int) -> String {
    n.to_string()
}

/// 整数 c × 本体（本体は空でもよい）
fn coef_times(c: &Int, body: &str) -> String {
    if body.is_empty() {
        return int_text(c);
    }
    if *c == Int::ONE {
        return body.to_string();
    }
    if *c == -Int::ONE {
        return format!("-{body}");
    }
    // 2 × 4^{k} を 24^{k} と読ませない
    let dot = if body.starts_with(|c: char| c.is_ascii_digit()) { "\\cdot " } else { "" };
    format!("{}{dot}{body}", int_text(c))
}

/// 係数を除いた単項の LaTeX と種類（分子の部分だけ。分母は [`split_rest`] で分けてある）
fn atom(t: &Term, style: &Style) -> (String, Kind) {
    let k = |name: &'static str, key: f64| Kind { name, key };
    match t {
        Term::Num(q) if *q == Rat::ONE => (String::new(), k("rational", 0.0)),
        Term::Atom(Atom::Pi) => ("\\pi".into(), k("pi", 1.0)),
        Term::Atom(Atom::E) => ("e".into(), k("e", 1.0)),
        Term::Atom(Atom::I) => ("i".into(), k("other", 0.0)),
        Term::Atom(Atom::EulerGamma) => (if style.input { "\\operatorname{eulergamma}".into() } else { "\\gamma".into() }, k("gamma", 0.0)),
        Term::Atom(Atom::Catalan) => (if style.input { "\\operatorname{catalan}".into() } else { "G".into() }, k("catalan", 0.0)),
        Term::Pow(b, e) => {
            if let (Term::Num(r), Term::Num(q)) = (&**b, &**e) {
                if let (Some(r), true) = (num::as_int(r), *q.numerator() == Int::ONE) {
                    let n = u64::try_from(q.denominator()).unwrap_or(0);
                    let rf = r.to_f64().value();
                    return match n {
                        2 => (format!("\\sqrt{{{r}}}"), k("sqrt", rf)),
                        _ => (format!("\\sqrt[{n}]{{{r}}}"), k("sqrt", rf + 0.5)),
                    };
                }
            }
            if **b == Term::Atom(Atom::Pi) {
                if let Some(q) = e.as_rat() {
                    if *q == Rat::from_parts(Int::ONE, Nat::from(2u8)) {
                        return ("\\sqrt{\\pi}".into(), k("pi", 0.5));
                    }
                    if let Some(n) = num::as_int(q) {
                        return (format!("\\pi^{{{n}}}"), k("pi", n.to_f64().value()));
                    }
                }
            }
            if **b == Term::Atom(Atom::E) {
                if let Some(n) = e.as_rat().and_then(num::as_int) {
                    return (format!("e^{{{n}}}"), k("e", n.to_f64().value()));
                }
                return (format!("e^{{{}}}", to_latex(e, style)), k("e", 99.0));
            }
            if e.as_rat().is_some_and(|q| *q == Rat::from_parts(Int::ONE, Nat::from(2u8))) {
                return (format!("\\sqrt{{{}}}", to_latex(b, style)), k("sqrt", 1000.0));
            }
            (power(b, e, style), k("other", 0.0))
        }
        Term::Fn(Func::Ln, a) if a.len() == 1 && a[0].as_rat().and_then(num::as_int).is_some() => {
            let n = num::as_int(a[0].as_rat().unwrap()).unwrap();
            (format!("\\ln {n}"), k("ln", n.to_f64().value()))
        }
        Term::Fn(Func::Zeta, a) if a.len() == 1 && a[0].as_rat().and_then(num::as_int).is_some() => {
            let n = num::as_int(a[0].as_rat().unwrap()).unwrap();
            (format!("\\zeta({n})"), k("zeta", n.to_f64().value()))
        }
        Term::Mul(v) => {
            // 和の因子は括弧に入れる: \left(1-q\right)\left(1+\sqrt{2}\right)
            let factor = |f: &Term| match f {
                Term::Add(_) => (format!("\\left({}\\right)", atom(f, style).0), k("other", 0.0)),
                _ => atom(f, style),
            };
            let mut parts: Vec<(String, Kind)> = v.iter().map(factor).collect();
            parts.sort_by(|a, b| cmp_kind(&a.1, &b.1));
            // 種類は、いちばん後ろの種類のもの（同じなら最初）
            let mut best = parts[0].1;
            for (_, kd) in &parts {
                if kind_index(kd.name) > kind_index(best.name) {
                    best = *kd;
                }
            }
            let mut s = String::new();
            for (i, (p, _)) in parts.iter().enumerate() {
                // 文字の命令の後に文字が続くときは空白を入れる（\pi i）
                if i > 0 && needs_space(&s, p) {
                    s.push(' ');
                }
                if i > 0 && p.starts_with(|c: char| c.is_ascii_digit()) {
                    s.push_str("\\cdot ");
                }
                s.push_str(p);
            }
            (s, best)
        }
        other => (generic(other, style), k("other", 0.0)),
    }
}

fn needs_space(left: &str, right: &str) -> bool {
    let ends_command = left.rsplit('\\').next().is_some_and(|tail| left.contains('\\') && !tail.is_empty() && tail.chars().all(|c| c.is_ascii_alphabetic()));
    ends_command && right.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
}

/// 係数を除いた部分を、分子の因子と分母の因子に分ける
fn split_rest(rest: &Term) -> (Term, Term) {
    let fs: Vec<Term> = match rest {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut num_f = Vec::new();
    let mut den_f = Vec::new();
    for f in fs {
        match &f {
            // 負の整数乗と、文字を含む底の負の分数乗（$\frac{1}{3(x^2+4)^{3/2}}$。前は $(x^2+4)^{-\frac32}$。IG0）
            Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0 && (num::as_int(q).is_some() || !b.is_number())) => {
                let k = -e.as_rat().unwrap().clone();
                den_f.push(if k == Rat::ONE { (**b).clone() } else { Term::Pow(b.clone(), Box::new(Term::Num(k))) });
            }
            // 2 以上の整数の底の、文字の項の係数が全部負の指数: \frac{n+2}{2^{n}}、\frac{1}{2^{n-1}}（文書 8 の DM1）
            Term::Pow(b, e) if b.as_rat().is_some_and(|q| num::as_int(q).is_some_and(|i| i > Int::ONE)) && !e.is_number() && match &**e {
                Term::Add(v) => v.iter().all(|t| t.is_number() || num::sign(&split_coeff(t).0) < 0),
                other => num::sign(&split_coeff(other).0) < 0,
            } => {
                den_f.push(super::term::pow((**b).clone(), super::term::neg((**e).clone())));
            }
            _ => num_f.push(f),
        }
    }
    let pack = |v: Vec<Term>| match v.len() {
        0 => Term::one(),
        1 => v.into_iter().next().unwrap(),
        _ => Term::Mul(v),
    };
    (pack(num_f), pack(den_f))
}

/// 実数の数の和の LaTeX（係数は有理数）
fn real_number(t: &Term, style: &Style) -> String {
    let parts: Vec<Term> = match t {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    struct Item {
        c: Rat,
        num: String,
        den: String,
        kind: Kind,
    }
    let mut items: Vec<Item> = parts
        .iter()
        .map(|p| {
            let (c, rest) = split_coeff(p);
            let (nf, df) = split_rest(&rest);
            let (num, kind) = atom(&nf, style);
            let den = if df.is_one() { String::new() } else { atom(&df, style).0 };
            // 係数の後ろの和は括弧に、数字で始まる因子は「·」で分ける: \frac{1}{2\left(1-e^{-2\pi}\right)}（前は 21-e^{-2\pi} と読めた。文書 41 の CG9）
            let after = |s: String, t: &Term, bare: bool| match t {
                _ if bare => s,
                Term::Add(_) if !s.starts_with("\\left(") => format!("\\left({s}\\right)"),
                _ if s.starts_with(|c: char| c.is_ascii_digit()) => format!("\\cdot {s}"),
                _ => s,
            };
            let num = after(num, &nf, nf.is_one() || c == Rat::ONE || c.numerator().clone().abs() == Int::ONE && (*c.denominator() != Nat::ONE || !df.is_one()));
            let den = after(den, &df, *c.denominator() == Nat::ONE);
            Item { c, num, den, kind }
        })
        .collect();
    items.sort_by(|a, b| cmp_kind(&a.kind, &b.kind));
    if num::sign(&items[0].c) < 0 {
        if let Some(pos) = items.iter().position(|it| num::sign(&it.c) > 0) {
            let it = items.remove(pos);
            items.insert(0, it);
        }
    }
    let algebraic = items.iter().all(|it| (it.kind.name == "rational" || it.kind.name == "sqrt") && it.den.is_empty());
    if algebraic && items.len() > 1 {
        let mut den = Int::ONE;
        for it in &items {
            den = num::lcm(&den, &Int::from(it.c.denominator().clone()));
        }
        // 全部の項が負なら、符号を分数線の前に出す（$-\frac{3+\sqrt{33}}{2}$）。分母が無いときは出さない（$-3-\sqrt{33}$）
        let neg = den != Int::ONE && items.iter().all(|it| num::sign(&it.c) < 0);
        let mut s = String::new();
        for (i, it) in items.iter().enumerate() {
            let m = num::as_int(&(it.c.clone() * Rat::from(den.clone()))).unwrap();
            let m = if neg { -m } else { m };
            let part = coef_times(&m, &it.num);
            if i > 0 && !part.starts_with('-') {
                s.push('+');
            }
            s.push_str(&part);
        }
        let body = if den == Int::ONE { s } else { format!("\\frac{{{s}}}{{{den}}}") };
        return if neg { format!("-{body}") } else { body };
    }
    let mut s = String::new();
    for (i, it) in items.iter().enumerate() {
        let q = it.c.denominator();
        let part = if *q == Nat::ONE && it.den.is_empty() {
            coef_times(it.c.numerator(), &it.num)
        } else {
            let p = it.c.numerator().clone().abs();
            let top = if it.num.is_empty() { int_text(&p) } else { coef_times(&p, &it.num) };
            let bottom = format!("{}{}", if *q == Nat::ONE { String::new() } else { q.to_string() }, it.den);
            format!("{}\\frac{{{top}}}{{{bottom}}}", if num::sign(&it.c) < 0 { "-" } else { "" })
        };
        if i > 0 && !part.starts_with('-') {
            s.push('+');
        }
        s.push_str(&part);
    }
    s
}

/// 有限小数で書けるなら、その 10 進の文字列
pub fn decimal_text(q: &Rat) -> Option<String> {
    let mut d = Int::from(q.denominator().clone());
    let (mut a, mut b) = (0usize, 0usize);
    while !d.bit(0) {
        d >>= 1;
        a += 1;
    }
    while (&d % Int::from(5)).is_zero() {
        d /= Int::from(5);
        b += 1;
    }
    if d != Int::ONE {
        return None;
    }
    let k = a.max(b);
    let scaled = num::as_int(&(q.clone() * Rat::from(Int::from(10).pow(k))))?;
    let neg = scaled < Int::ZERO;
    let digits = scaled.abs().to_string();
    let s = if k == 0 {
        digits
    } else {
        let padded = format!("{digits:0>width$}", width = k + 1);
        let (int, frac) = padded.split_at(padded.len() - k);
        let frac = frac.trim_end_matches('0');
        if frac.is_empty() { int.to_string() } else { format!("{int}.{frac}") }
    };
    Some(if neg { format!("-{s}") } else { s })
}

/// 画面に出す LaTeX
pub fn to_latex(t: &Term, style: &Style) -> String {
    if let Term::Num(q) = t {
        if style.decimal {
            if let Some(d) = decimal_text(q) {
                return d;
            }
        }
        return real_number(t, style);
    }
    if t.is_number() {
        if let Some((re, im)) = re_im(t) {
            if im.is_zero() {
                return real_number(&re, style);
            }
            let mut s = if re.is_zero() { String::new() } else { real_number(&re, style) };
            let it = if im.is_one() {
                "i".to_string()
            } else if im == Term::int(-1) {
                "-i".to_string()
            } else if matches!(im, Term::Add(_)) && top_level_sum(&real_number(&im, style)) {
                // 虚部が和の形で書かれる（2 + √3）なら括弧に入れる（2+\sqrt{3}i は 2 + √3 i と読める。文書 8 の CF0）。
                // 1 つの分数（\frac{1+\sqrt{3}}{4}）なら括弧は要らない。先頭が負なら − を外に出す
                let body = real_number(&im, style);
                match body.strip_prefix('-') {
                    Some(_) => format!("-\\left({}\\right)i", real_number(&super::term::neg(im.clone()), style)),
                    None => format!("\\left({body}\\right)i"),
                }
            } else {
                let body = real_number(&im, style);
                let sp = if needs_space(&body, "i") { " " } else { "" };
                // 数を引数にした関数で終わる（\sinh 1）なら、\sinh 1i と読めないよう i を前に（i\sinh 1。文書 8 の CF0）
                let head = body.trim_end_matches(|c: char| c.is_ascii_digit());
                if head.len() < body.len() && needs_space(head.trim_end(), "i") {
                    match body.strip_prefix('-') {
                        Some(b) => format!("-i{b}"),
                        None => format!("i{body}"),
                    }
                } else {
                    format!("{body}{sp}i")
                }
            };
            if !s.is_empty() && !it.starts_with('-') {
                s.push('+');
            }
            s.push_str(&it);
            return s;
        }
    }
    generic(t, style)
}

/// 書いた式の一番外（{} の外）に + か −（先頭の符号は除く）があるか（虚部を括弧に入れるかの判定）
fn top_level_sum(s: &str) -> bool {
    let mut depth = 0i32;
    for (k, c) in s.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '+' | '-' if depth == 0 && k > 0 => return true,
            _ => {}
        }
    }
    false
}

fn func_latex(f: Func) -> String {
    match f {
        Func::Sin => "\\sin".into(),
        Func::Cos => "\\cos".into(),
        Func::Tan => "\\tan".into(),
        Func::Asin => "\\arcsin".into(),
        Func::Acos => "\\arccos".into(),
        Func::Atan => "\\arctan".into(),
        Func::Sinh => "\\sinh".into(),
        Func::Cosh => "\\cosh".into(),
        Func::Tanh => "\\tanh".into(),
        Func::Exp => "\\exp".into(),
        Func::Ln => "\\ln".into(),
        Func::Log10 => "\\log".into(),
        Func::Gamma => "\\Gamma".into(),
        Func::Zeta => "\\zeta".into(),
        Func::Digamma => "\\psi".into(),
        // ヘヴィサイド関数 H(t)・デルタ関数 δ(t)（入力の latex.ts も同じ形を読む）
        Func::Heaviside => "\\operatorname{H}".into(),
        Func::Dirac => "\\delta".into(),
        other => format!("\\operatorname{{{}}}", other.names().first().copied().unwrap_or("?")),
    }
}

/// 座標・媒介変数の文字か（和の項の順で次数を数える文字）
fn coordinate(s: &str) -> bool {
    crate::equation::coord_index(s).is_some() || matches!(s, "t" | "u" | "v")
}

/// 単項式（数 × 文字の正の整数乗の積）の、座標の文字ごとの指数（ほかの文字は係数とみなす）。単項式でなければ None
fn monomial(t: &Term) -> Option<Vec<(String, i64)>> {
    let mut out: Vec<(String, i64)> = Vec::new();
    let mut put = |s: &str, k: i64| {
        if !coordinate(s) {
            return;
        }
        match out.iter_mut().find(|(n, _)| n == s) {
            Some(e) => e.1 += k,
            None => out.push((s.to_string(), k)),
        }
    };
    let factors: Vec<&Term> = match t {
        Term::Mul(v) => v.iter().collect(),
        other => vec![other],
    };
    for f in factors {
        match f {
            Term::Num(_) => {}
            Term::Sym(s) => put(s, 1),
            Term::Pow(b, e) => match (&**b, e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())) {
                (Term::Sym(s), Some(k)) if k > 0 => put(s, k),
                _ => return None,
            },
            _ => return None,
        }
    }
    Some(out)
}

/// 座標の文字を含むか
fn has_coordinate(t: &Term) -> bool {
    match t {
        Term::Sym(s) => coordinate(s),
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_coordinate),
        Term::Pow(b, e) => has_coordinate(b) || has_coordinate(e),
    }
}

/// 「単項式 × 座標の関数」の項（$x\ln x$・$x^2\cos x$・$\frac{x\sqrt{1-x^2}}{2}$）の、単項式の次数。そうでなければ None
fn monomial_times_function(t: &Term) -> Option<i64> {
    let Term::Mul(v) = t else { return None };
    let mut deg = 0;
    let mut other = false;
    for f in v {
        match f {
            Term::Num(_) => {}
            Term::Sym(s) if coordinate(s) => deg += 1,
            Term::Pow(b, e) if matches!(&**b, Term::Sym(s) if coordinate(s)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ZERO) => {
                deg += e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).unwrap_or(1);
            }
            // 多項式の因子（$\frac{(x^3+1)\ln(x+1)}{3}$）は最高次の次数
            Term::Add(w) if w.iter().all(|t| t.is_number() || monomial(t).is_some()) && has_coordinate(f) => {
                deg += w.iter().filter_map(monomial).map(|m| m.iter().map(|(_, k)| *k).sum::<i64>()).max().unwrap_or(0);
            }
            f if has_coordinate(f) => other = true,
            _ => {}
        }
    }
    (deg > 0 && other).then_some(deg)
}

/// 「多項式 × 関数の呼び出し（の正の整数乗）」の項か（部分積分の $-x^2\cos x$・$-\frac{(x^2+4x-3)\cos 2x}{2}$。
/// 根号・負のべきの付いた $x\sqrt{1-x^2}$・$\frac{x}{\tan x}$ は違う）
fn poly_times_call(t: &Term) -> bool {
    let Term::Mul(v) = t else { return false };
    let mut poly = false;
    let mut call = false;
    for f in v {
        match f {
            Term::Num(_) => {}
            Term::Fn(..) => call = true,
            Term::Pow(b, e) if matches!(&**b, Term::Fn(..)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ZERO) => call = true,
            f if monomial(f).is_some_and(|m| !m.is_empty()) => poly = true,
            Term::Add(w) if w.iter().all(|t| t.is_number() || monomial(t).is_some()) && has_coordinate(f) => poly = true,
            _ => return false,
        }
    }
    poly && call
}

/// 和の項を並べる鍵（小さいほど先）: (0 = 単項式と「単項式 × 関数」/ 2 = ほか / 3 = 数, −座標の次数,
/// 0 = 単項式 × 関数 / 1 = 単項式, 座標の順の (文字, −指数))。次数の高い順で、同じ次数なら関数の付いた項が先。
/// 原始関数の $x\ln^2x - 2x\ln x + 2x$・$x\ln(x^2+1) - 2x + 2\arctan x$・$\frac{(x^3+1)\ln(x+1)}{3} - \frac{x^3}{9} + \frac{x^2}{6} - \frac{x}{3}$ の順（IG0）
fn term_order(t: &Term) -> (u8, i64, u8, Vec<(usize, i64)>) {
    if t.is_number() {
        return (3, 0, 0, Vec::new());
    }
    if let Some(d) = monomial_times_function(t) {
        return (0, -d, 0, Vec::new());
    }
    let Some(m) = monomial(t) else { return (2, 0, 0, Vec::new()) };
    let rank = |s: &str| crate::equation::coord_index(s).unwrap_or(100 + s.chars().next().map_or(0, |c| c as usize));
    let mut lex: Vec<(usize, i64)> = m.iter().map(|(s, k)| (rank(s), -*k)).collect();
    lex.sort();
    (0, -m.iter().map(|(_, k)| *k).sum::<i64>(), 1, lex)
}

/// 積分定数 $C_1, C_2, \ldots$（常微分方程式の一般解。文書 8 の OD0）を含むか
fn has_constant(t: &Term) -> bool {
    match t {
        Term::Sym(s) => s.strip_prefix("C_").is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_digit())),
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_constant),
        Term::Pow(b, e) => has_constant(b) || has_constant(e),
    }
}

/// 座標の文字（のべき）の因子なら、x, y, z の順の番号
fn coordinate_rank(f: &Term) -> Option<usize> {
    let rank = |s: &str| crate::equation::coord_index(s).unwrap_or(100 + s.chars().next().map_or(0, |c| c as usize));
    match f {
        Term::Sym(s) if coordinate(s) => Some(rank(s)),
        Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ZERO) => match &**b {
            Term::Sym(s) if coordinate(s) => Some(rank(s)),
            _ => None,
        },
        _ => None,
    }
}

/// 和の項を、教科書の順にするか（座標の 1 次以上の単項式があるときだけ。$\frac{\pi}{6} + 2\pi n$ のような和は正規の順のまま）
fn reorder_sum(v: &[Term]) -> bool {
    // 「単項式 × 関数」の項だけの和も（$x^3\sin x + 3x^2\cos x - 6x\sin x - 6\cos x$。IG0）
    v.iter().any(|t| monomial(t).is_some_and(|m| !m.is_empty()) || monomial_times_function(t).is_some())
}

/// 一般の式（文字を含む式・根号の和の中など）。文書 8 の各ステップで形を整える
fn generic(t: &Term, style: &Style) -> String {
    match t {
        Term::Num(_) => to_latex(t, style),
        Term::Atom(_) => atom(t, style).0,
        Term::Sym(s) => s.clone(),
        Term::Add(v) => {
            // 全部の項に共通の指数関数 e^u があれば、くくり出す: (x² − 2x + 2)e^x
            if let Some(common) = common_exp(v) {
                let inv = super::term::pow(common.clone(), Term::int(-1));
                let rest = super::term::add(v.iter().map(|t| super::term::mul(vec![t.clone(), inv.clone()])).collect());
                if !matches!(rest, Term::Add(_)) || !common_exp(match &rest { Term::Add(r) => r, _ => unreachable!() }).is_some() {
                    return generic(&Term::Mul(vec![rest, common]), style);
                }
            }
            // 項の分母（係数の分母）が全部同じ 2 以上なら、1 本の分数線にまとめる: (x√(1 − x²) + arcsin x)/2。
            // 文字の分母を持つ項があればまとめない（分数を重ねない: \frac{x}{2(x^2+1)} + \frac{\arctan x}{2}。IG1）
            let symbolic_den = v.iter().any(|x| !split_rest(&split_coeff(x).1).1.is_one());
            if v.len() >= 2 && !t.is_number() && !symbolic_den {
                let dens: Vec<Int> = v.iter().map(|x| Int::from(split_coeff(x).0.denominator().clone())).collect();
                if dens[0] > Int::ONE && dens.iter().all(|d| *d == dens[0]) {
                    let d = Rat::from(dens[0].clone());
                    let scaled = super::term::add(v.iter().map(|x| super::term::mul(vec![Term::Num(d.clone()), x.clone()])).collect());
                    let neg_all = v.iter().all(|x| num::sign(&split_coeff(x).0) < 0);
                    let body = if neg_all { generic(&super::term::neg(scaled), style) } else { generic(&scaled, style) };
                    return format!("{}\\frac{{{body}}}{{{}}}", if neg_all { "-" } else { "" }, dens[0]);
                }
            }
            // 項の順: 多項式の項（次数の高い順。同じ次数は x, y, z の順に指数の大きいもの）→ ほかの項（正規の順）→ 数（式の表示 x³ + 2y）
            let mut order: Vec<&Term> = v.iter().collect();
            if reorder_sum(v) {
                order.sort_by(|a, b| term_order(a).cmp(&term_order(b)));
            } else if let Some(degs) = letter_degrees(v) {
                // 座標でない 1 文字の多項式も次数の高い順: 3n^{2}+3n-1（有限和の閉じた形。文書 8 の DM1）
                let mut pairs: Vec<(i64, &Term)> = degs.into_iter().zip(v.iter()).collect();
                pairs.sort_by(|a, b| b.0.cmp(&a.0));
                order = pairs.into_iter().map(|p| p.1).collect();
            }
            // 多項式で最高次の係数が負なら、次数の低い順（$1 + x - x^2$、$3 - 2x - x^2$。前は $x - x^2 + 1$。IG0）
            let poly_only = order.iter().all(|t| t.is_number() || monomial(t).is_some());
            if poly_only && reorder_sum(v) && order.first().is_some_and(|t| num::sign(&split_coeff(t).0) < 0) && order.iter().any(|t| num::sign(&split_coeff(t).0) > 0) {
                order.reverse();
            }
            // 積分定数（常微分方程式の一般解の C_1）を含む項は和の最後: x + C_1、1 + C_1e^{x}、\ln(e^{x} + C_1)（文書 8 の OD0）
            if order.iter().any(|t| has_constant(t)) && order.iter().any(|t| !has_constant(t)) {
                let (free, with): (Vec<&Term>, Vec<&Term>) = order.into_iter().partition(|t| !has_constant(t));
                order = free.into_iter().chain(with).collect();
            }
            // 先頭の負の項の後ろへ正の項を回す。ただし次数の順に並べた「単項式 × 関数」が先頭なら、負のまま
            // （部分積分の $-x^2\cos x + 2x\sin x + 2\cos x$。IG0）
            let pf_first = reorder_sum(v) && order.first().is_some_and(|t| poly_times_call(t));
            let mut parts: Vec<String> = order.into_iter().map(|x| to_latex(x, style)).collect();
            if !pf_first && parts.first().is_some_and(|p| p.starts_with('-')) {
                if let Some(pos) = parts.iter().position(|p| !p.starts_with('-')) {
                    let first = parts.remove(pos);
                    parts.insert(0, first);
                }
            }
            let mut s = String::new();
            for (i, part) in parts.into_iter().enumerate() {
                if i > 0 && !part.starts_with('-') {
                    s.push('+');
                }
                s.push_str(&part);
            }
            s
        }
        Term::Mul(_) => {
            let (c, rest) = split_coeff(t);
            let (nf, df) = split_rest(&rest);
            // 係数が数の和（根号の和）なら、係数として前に出す: -\frac{3\sqrt{2}+2\sqrt{3}}{48}\ln\left|…\right|（前は括弧に入れた負の分数。IG0）
            if df.is_one() {
                let fs: Vec<Term> = match &nf {
                    Term::Mul(v) => v.clone(),
                    other => vec![other.clone()],
                };
                let (sums, others): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|f| matches!(f, Term::Add(_)) && f.is_number());
                if sums.len() == 1 && !others.is_empty() {
                    let coef = to_latex(&super::term::mul(vec![Term::Num(c.clone()), sums[0].clone()]), style);
                    let body = factors(&pack(others), style);
                    return if single_fraction(&coef) { format!("{coef}{body}") } else { format!("\\left({coef}\\right){body}") };
                }
            }
            // 和の因子の分数の係数と、全部負の符号を外に出す（分数を重ねない: -\frac{2x+1}{2\left(x-1\right)^{2}}、
            // \frac{\left(x^{2}-1\right)e^{x^{2}}}{2}、-\frac{e^{-x}\left(\sin x+\cos x\right)}{2}。IG1・IG0）
            let (c, nf) = pull_content(c, nf);
            let body = factors(&nf, style);
            if df.is_one() && *c.denominator() == Nat::ONE {
                return coef_times(c.numerator(), &body);
            }
            // 小数の入力なら、係数も小数で（0.5(x + 2)²。式の表示）
            if style.decimal && df.is_one() && !body.is_empty() {
                if let Some(d) = decimal_text(&c) {
                    let dot = if body.starts_with(|c: char| c.is_ascii_digit()) { "\\cdot " } else { "" };
                    return format!("{d}{dot}{body}");
                }
            }
            let p = c.numerator().clone().abs();
            // 係数の分数 × 関数で、関数の引数が分数なら、分数を重ねない: \frac{1}{2}\ln\left|\frac{x-1}{x+1}\right|（EX9）
            if df.is_one() && matches!(nf, Term::Fn(..)) && body.contains("\\frac") {
                return format!("{}\\frac{{{}}}{{{}}}{body}", if num::sign(&c) < 0 { "-" } else { "" }, int_text(&p), c.denominator());
            }
            // 分子が和 1 つで係数が ±1 なら括弧を付けない: \frac{2x+1}{x\left(x+1\right)}（EX9 の通分）
            let body = if p == Int::ONE && matches!(nf, Term::Add(_)) && !df.is_one() { to_latex(&nf, style) } else { body };
            let top = if body.is_empty() { int_text(&p) } else { coef_times(&p, &body) };
            let q = c.denominator();
            // 分母が和 1 つ: 係数の分母が 1 なら括弧なし（\frac{1}{x^2+1}）、あれば括弧（\frac{1}{2\left(x^2+1\right)}。前は 2x^2+1 と読めた）
            let den = match &df {
                Term::Add(_) if *q == Nat::ONE => to_latex(&df, style),
                Term::Add(_) => format!("\\left({}\\right)", to_latex(&df, style)),
                _ => den_factors(&df, style),
            };
            let bottom = format!("{}{}", if *q == Nat::ONE { String::new() } else { q.to_string() }, den);
            format!("{}\\frac{{{top}}}{{{bottom}}}", if num::sign(&c) < 0 { "-" } else { "" })
        }
        Term::Pow(b, e) => power(b, e, style),
        Term::Fn(f, args) => call_latex(*f, args, None, style),
        Term::Tuple(v) => format!("\\left({}\\right)", v.iter().map(|x| to_latex(x, style)).collect::<Vec<_>>().join(",")),
        Term::List(v) => format!("\\left[{}\\right]", v.iter().map(|x| to_latex(x, style)).collect::<Vec<_>>().join(",")),
        Term::Matrix(r, c, v) => {
            // 20×20 より大きい行列は、初めの 6 つと終わりの 1 つだけを見せる（計算は全部の成分で）
            let shown = |n: usize| -> Vec<Option<usize>> { if (*r).max(*c) > 20 && n > 8 { (0..6).map(Some).chain([None, Some(n - 1)]).collect() } else { (0..n).map(Some).collect() } };
            let cell = |i: &Option<usize>, j: &Option<usize>| match (i, j) {
                (Some(i), Some(j)) => to_latex(&v[i * c + j], style),
                (Some(_), None) => "\\cdots".into(),
                (None, Some(_)) => "\\vdots".into(),
                (None, None) => "\\ddots".into(),
            };
            let (down, across) = (shown(*r), shown(*c));
            let rows: Vec<String> = down.iter().map(|i| across.iter().map(|j| cell(i, j)).collect::<Vec<_>>().join(" & ")).collect();
            format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows.join("\\\\"))
        }
    }
}

/// 因子を積に（正規化しない: 係数を配らない）
fn pack(v: Vec<Term>) -> Term {
    match v.len() {
        0 => Term::one(),
        1 => v.into_iter().next().unwrap(),
        _ => Term::Mul(v),
    }
}

/// 文字列全体が 1 つの分数 `\frac{…}{…}`（前に − があってもよい）か
fn single_fraction(s: &str) -> bool {
    let Some(rest) = s.trim_start_matches('-').strip_prefix("\\frac") else { return false };
    let mut depth = 0;
    let mut groups = 0;
    for (i, ch) in rest.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    groups += 1;
                    if groups == 2 {
                        return i + 1 == rest.len();
                    }
                }
            }
            _ if depth == 0 => return false,
            _ => {}
        }
    }
    false
}

/// 分子の因子の和（文字を含むもの）から、係数の分母の最小公倍数と、項が全部負なら符号を、係数 c に移す
fn pull_content(mut c: Rat, nf: Term) -> (Rat, Term) {
    let fs: Vec<Term> = match nf {
        Term::Mul(v) => v,
        other => vec![other],
    };
    let mut out = Vec::with_capacity(fs.len());
    for f in fs {
        if let Term::Add(v) = &f {
            if !f.is_number() {
                let coefs: Vec<Rat> = v.iter().map(|x| split_coeff(x).0).collect();
                let den = coefs.iter().fold(Int::ONE, |acc, q| num::lcm(&acc, &Int::from(q.denominator().clone())));
                let numer = coefs.iter().fold(Int::ZERO, |acc, q| num::gcd(&acc, q.numerator()));
                let negative = coefs.iter().all(|q| num::sign(q) < 0);
                if den != Int::ONE || numer != Int::ONE || negative {
                    // f = k · (f / k)、k = ±(分子の gcd)/(分母の lcm)。(2\sqrt{x}-2)e^{\sqrt{x}} は 2(\sqrt{x}-1)e^{\sqrt{x}}
                    let k = Rat::from_parts_signed(if negative { -numer } else { numer }, den);
                    c *= k.clone();
                    let inv_k = Rat::ONE / k;
                    out.push(super::term::add(v.iter().map(|x| super::term::mul(vec![Term::Num(inv_k.clone()), x.clone()])).collect()));
                    continue;
                }
            }
        }
        out.push(f);
    }
    (c, pack(out))
}

/// 和の全部の項に共通の e^u（u は文字を含む）
fn common_exp(v: &[Term]) -> Option<Term> {
    let exps = |t: &Term| -> Vec<Term> {
        let fs: Vec<Term> = match t {
            Term::Mul(f) => f.clone(),
            other => vec![other.clone()],
        };
        fs.into_iter().filter(|f| matches!(f, Term::Pow(b, e) if **b == Term::Atom(Atom::E) && !e.is_number())).collect()
    };
    let first = exps(v.first()?);
    first.into_iter().find(|c| v.iter().all(|t| exps(t).contains(c)))
}

/// 分母の因子。多項式の因子だけ（文字・文字のべき・多項式の和）なら、単項式を先に: x\left(x+1\right)（EX9 の通分）。ほかは [`factors`]
fn den_factors(t: &Term, style: &Style) -> String {
    if let Term::Mul(v) = t {
        let poly_like = |f: &Term| !has_fn(f) && !f.is_number();
        if v.iter().all(poly_like) && v.iter().any(|f| matches!(f, Term::Add(_))) {
            let mut s = String::new();
            for f in v.iter().filter(|f| !matches!(f, Term::Add(_))).chain(v.iter().filter(|f| matches!(f, Term::Add(_)))) {
                let p = match f {
                    Term::Add(_) => format!("\\left({}\\right)", to_latex(f, style)),
                    _ => atom(f, style).0,
                };
                if needs_space(&s, &p) {
                    s.push(' ');
                }
                s.push_str(&p);
            }
            return s;
        }
    }
    factors(t, style)
}

fn factors(t: &Term, style: &Style) -> String {
    if t.is_one() {
        return String::new();
    }
    let fs: Vec<Term> = match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    // 掛ける順: 数（根号・定数。2.6 の「数・根号・定数・文字の順」: \sqrt{2}x）→ 多項式の和（括弧）→ ほかの因子 →
    // 多項式でない和（e^x(\sin x − \cos x)）。関数の無い和（e^x + 1 も）は前に: (e^{x}+1)\ln(e^{x}+1)（IG0）
    fn has_call(t: &Term) -> bool {
        match t {
            Term::Fn(..) => true,
            Term::Pow(b, e) => has_call(b) || has_call(e),
            Term::Add(v) | Term::Mul(v) => v.iter().any(has_call),
            _ => false,
        }
    }
    let is_poly_sum = |f: &Term| matches!(f, Term::Add(_)) && !has_call(f);
    let is_const = |f: &Term| f.is_number() && !matches!(f, Term::Add(_));
    // 数の関数（\sin 2・\ln 3）は括弧の無い引数で書くので、後ろに因子が続くと引数に読める（\sin 2x^{2}）。最後に: x^{2}\sin 2（文書 8 の OD1）
    let is_const_call = |f: &Term| is_const(f) && has_call(f);
    let is_step = |f: &Term| matches!(f, Term::Fn(Func::Heaviside, _)) && !is_const(f);
    // 座標でない 1 文字（のべき）は多項式の和の前に: n(n+1)(2n+1)（有限和の閉じた形。文書 8 の DM1）
    let is_letter = |f: &Term| match f {
        Term::Sym(s) => s.len() == 1 && !coordinate(s),
        Term::Pow(b, e) => matches!(&**b, Term::Sym(s) if s.len() == 1 && !coordinate(s)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ZERO),
        _ => false,
    };
    let fs: Vec<Term> = fs
        .iter()
        .filter(|f| is_const(f) && !is_const_call(f))
        .cloned()
        // ヘヴィサイド関数は数の次に: H(t − 1)\sin(t − 1)（教科書の u(t − a)f(t − a) の順）
        .chain(fs.iter().filter(|f| is_step(f)).cloned())
        .chain(fs.iter().filter(|f| is_letter(f)).cloned())
        .chain(fs.iter().filter(|f| is_poly_sum(f)).cloned())
        .chain(fs.iter().filter(|f| !matches!(f, Term::Add(_)) && !is_const(f) && !is_step(f) && !is_letter(f)).cloned())
        .chain(fs.iter().filter(|f| matches!(f, Term::Add(_)) && !is_poly_sum(f)).cloned())
        .chain(fs.iter().filter(|f| is_const_call(f)).cloned())
        .collect();
    // 座標の文字のべきは、同じ場所の中で x, y, z の順に（x^{2}y。正規の順では y が x^{2} より先。文書 8 の OD0）
    let mut fs = fs;
    let at: Vec<usize> = (0..fs.len()).filter(|&i| coordinate_rank(&fs[i]).is_some()).collect();
    let mut coords: Vec<Term> = at.iter().map(|&i| fs[i].clone()).collect();
    coords.sort_by_key(|f| coordinate_rank(f));
    for (i, f) in at.into_iter().zip(coords) {
        fs[i] = f;
    }
    // 座標の文字のべきは指数関数の前に: x^{2}e^{-x}（正規の順では e^{-x} が x^{2} より先。文書 8 の OD1）
    let is_exp = |f: &Term| matches!(f, Term::Pow(b, e) if **b == Term::Atom(Atom::E) && !e.is_number());
    if let Some(first) = fs.iter().position(is_exp) {
        let tail = fs.split_off(first);
        let (coords, rest): (Vec<Term>, Vec<Term>) = tail.into_iter().partition(|f| coordinate_rank(f).is_some());
        fs.extend(coords);
        fs.extend(rest);
    }
    let mut s = String::new();
    // 前の因子が、括弧の無い引数の関数 \sin x か
    let mut bare = false;
    for f in fs {
        let p = match &f {
            Term::Add(_) => format!("\\left({}\\right)", to_latex(&f, style)),
            _ => atom(&f, style).0,
        };
        // 後ろの文字は、間を空けて引数の外と分かるように: \sin x\,y（続けて書くと sin(xy) と読む）
        let base = |t: &Term| match t {
            Term::Pow(b, _) => (**b).clone(),
            t => t.clone(),
        };
        if bare && matches!(base(&f), Term::Sym(_) | Term::Atom(Atom::Pi)) {
            s.push_str("\\,");
        }
        bare = matches!(base(&f), Term::Fn(..)) && !p.ends_with([')', '|', '!']) && !["\\sqrt", "\\binom", "\\left"].iter().any(|h| p.starts_with(h));
        if needs_space(&s, &p) {
            s.push(' ');
        }
        // 数字で始まる因子が後ろに続くときは「·」を入れる（n2^{n} は 2 桁の数と紛れる: n \cdot 2^{n}）
        // 括弧の後ろは紛れないので付けない: (n-1)2^{n+1}（文書 8 の DM1）
        if !s.is_empty() && !s.ends_with("\\right)") && p.starts_with(|c: char| c.is_ascii_digit()) {
            s.push_str("\\cdot ");
        }
        // 文字 δ の後ろの括弧は「·」で分ける（\delta\left(…\right) はデルタ関数と読む）
        if s.ends_with("\\delta") && p.starts_with("\\left(") {
            s.push_str("\\cdot ");
        }
        s.push_str(&p);
    }
    s
}

/// 関数の呼び出し。引数が 1 文字・正の整数・「整数 × 1 文字」なら括弧を付けない（`\\sin x`・`\\ln 2`・`\\cos 3x`）。
/// `power` があれば関数の名前の肩に付ける（`\\sin^{2}x`）
fn call_latex(f: Func, args: &[Term], power: Option<&Term>, style: &Style) -> String {
    let name = func_latex(f);
    let name = match power {
        Some(k) => format!("{name}^{{{}}}", to_latex(k, style)),
        None => name,
    };
    // 値としての ∧・∨・⊕・¬（文書 32 の BA1）
    if let (Some(s), None) = (crate::value_logic::latex(f, &args.iter().map(|a| to_latex(a, style)).collect::<Vec<_>>()), power) {
        return s;
    }
    // 実数の n 乗根 surd(x, n)（#165）は根号で書く（入力の \sqrt[n]{x} と同じ意味）
    if let (Func::Surd, [x, n]) = (f, args) {
        let root = format!("\\sqrt[{}]{{{}}}", to_latex(n, style), to_latex(x, style));
        return match power {
            Some(k) => format!("\\left({root}\\right)^{{{}}}", to_latex(k, style)),
            None => root,
        };
    }
    // 二項係数・文字の階乗（Γ(n + 2) = (n + 1)!。文書 8 の DM1）
    if let (Func::NCr, [a, b]) = (f, args) {
        let s = format!("\\binom{{{}}}{{{}}}", to_latex(a, style), to_latex(b, style));
        return power.map_or(s.clone(), |k| format!("{s}^{{{}}}", to_latex(k, style)));
    }
    if let (Func::Gamma, [a]) = (f, args) {
        if let Some(m) = factorial_arg(a) {
            let inner = if matches!(m, Term::Sym(_)) { to_latex(&m, style) } else { format!("\\left({}\\right)", to_latex(&m, style)) };
            return match power {
                Some(k) => format!("\\left({inner}!\\right)^{{{}}}", to_latex(k, style)),
                None => format!("{inner}!"),
            };
        }
    }
    if f == Func::Abs && args.len() == 1 && power.is_none() {
        return format!("\\left|{}\\right|", to_latex(&args[0], style));
    }
    // ln|u| は括弧を重ねない
    if let [Term::Fn(Func::Abs, inner)] = args {
        if inner.len() == 1 && matches!(f, Func::Ln | Func::Log10) {
            return format!("{name}\\left|{}\\right|", to_latex(&inner[0], style));
        }
    }
    if let [a] = args {
        let short = match a {
            Term::Sym(_) => true,
            Term::Num(q) => num::sign(q) > 0 && *q.denominator() == Nat::ONE,
            Term::Mul(v) => v.len() == 2 && matches!(&v[0], Term::Num(q) if num::sign(q) > 0 && *q.denominator() == Nat::ONE) && matches!(&v[1], Term::Sym(_)),
            _ => false,
        };
        // \delta t は文字 δ と t の積と読めるので、デルタ関数はいつも括弧。\Gamma n も文字 Γ と n の積と読めるので、ガンマ関数もいつも括弧（決めたこと 5）
        if short && !name.starts_with("\\operatorname") && !matches!(f, Func::Dirac | Func::Gamma) {
            return format!("{name} {}", to_latex(a, style));
        }
    }
    let inner: Vec<String> = args.iter().map(|a| to_latex(a, style)).collect();
    format!("{name}\\left({}\\right)", inner.join(","))
}

/// 和の項が全部、座標でない同じ 1 文字の「有理数 × 文字の 0 以上の整数乗」なら、項ごとの次数
fn letter_degrees(v: &[Term]) -> Option<Vec<i64>> {
    let mut name: Option<String> = None;
    let mut out = Vec::new();
    for t in v {
        let (_, r) = split_coeff(t);
        let (s, d) = match &r {
            Term::Num(_) => {
                out.push(0);
                continue;
            }
            Term::Sym(s) => (s.clone(), 1),
            Term::Pow(b, e) => match (&**b, e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())) {
                (Term::Sym(s), Some(k)) if k > 0 => (s.clone(), k),
                _ => return None,
            },
            _ => return None,
        };
        if s.len() != 1 || coordinate(&s) || name.as_ref().is_some_and(|n| *n != s) {
            return None;
        }
        name = Some(s);
        out.push(d);
    }
    name.map(|_| out)
}

/// Γ の引数が「文字 1 つの整数係数の 1 次式 + 1 以上の整数」（$n + 2$・$2n + 1$）なら、階乗の中身（引数 − 1）
fn factorial_arg(a: &Term) -> Option<Term> {
    if a.is_number() {
        return None;
    }
    let (c, rest): (Vec<Term>, Vec<Term>) = match a {
        Term::Add(v) => v.iter().cloned().partition(Term::is_number),
        other => (Vec::new(), vec![other.clone()]),
    };
    let c = c.first().and_then(|t| t.as_rat()).cloned().unwrap_or(Rat::ZERO);
    let [r] = rest.as_slice() else { return None };
    let (k, s) = split_coeff(r);
    if !matches!(s, Term::Sym(_)) || num::as_int(&k).is_none_or(|k| k < Int::ONE) || num::as_int(&c).is_none_or(|c| c < Int::ONE) {
        return None;
    }
    Some(super::term::add(vec![a.clone(), Term::int(-1)]))
}

/// 変数の無い、正の実数と分かる定数か（数値の球で確かめる）
fn positive_constant(b: &Term) -> bool {
    super::ball::value(b, 64).is_ok_and(|v| v.is_real() && !v.contains_zero() && v.to_f64().0 > 0.0)
}

fn power(b: &Term, e: &Term, style: &Style) -> String {
    if let Some(q) = e.as_rat() {
        // 負の整数乗は分数に
        if num::sign(q) < 0 && num::as_int(q).is_some() {
            let k = -q.clone();
            // 底が和・関数なら括弧なし（\frac{1}{x+1}、\frac{1}{\cos x}。前は \frac{1}{\left(\cos x\right)}）
            let den = if k != Rat::ONE { power(b, &Term::Num(k), style) } else if matches!(b, Term::Add(_) | Term::Fn(..)) { to_latex(b, style) } else { power_base(b, style) };
            return format!("\\frac{{1}}{{{den}}}");
        }
        // 文字を含む底の負の分数乗も分数に（\frac{1}{\sqrt{x^{2}+1}}。IG0）
        if num::sign(q) < 0 && !b.is_number() {
            return format!("\\frac{{1}}{{{}}}", power(b, &Term::Num(-q.clone()), style));
        }
        // 1/n 乗は根号に
        if *q.numerator() == Int::ONE {
            let n = q.denominator();
            // 奇数乗の根号 \sqrt[3]{x} は、入力では実数の根（#165）。この項は主値 x^{1/3} なので、底が正と分からなければ累乗で書く
            //（正の定数なら主値 = 実数の根なので根号のまま。カルダノの公式の ∛((9 − √69)/18) など）
            if n.clone() % Nat::from(2u8) == Nat::ONE && *n != Nat::ONE && !super::term::is_positive_number(b) && !positive_constant(b) {
                return format!("{}^{{\\frac{{1}}{{{n}}}}}", power_base(b, style));
            }
            let inner = to_latex(b, style);
            return if *n == Nat::from(2u8) { format!("\\sqrt{{{inner}}}") } else { format!("\\sqrt[{n}]{{{inner}}}") };
        }
        // 関数の正の整数乗は名前の肩に
        if let (Term::Fn(f, args), Some(_)) = (b, num::as_int(q).filter(|k| *k > Int::ONE)) {
            if !matches!(f, Func::Abs) {
                return call_latex(*f, args, Some(e), style);
            }
        }
    }
    format!("{}^{{{}}}", power_base(b, style), to_latex(e, style))
}

fn power_base(b: &Term, style: &Style) -> String {
    match b {
        Term::Sym(_) | Term::Atom(_) => to_latex(b, style),
        Term::Num(q) if num::sign(q) > 0 && *q.denominator() == Nat::ONE => to_latex(b, style),
        _ => format!("\\left({}\\right)", to_latex(b, style)),
    }
}

/// 「行に追加」に使うエンジンの文字列（`parser.rs` が読める形。かっこは多めに付ける）
pub fn to_engine(t: &Term) -> String {
    match t {
        Term::Num(q) => {
            if *q.denominator() == Nat::ONE {
                let n = q.numerator();
                if *n < Int::ZERO { format!("({n})") } else { n.to_string() }
            } else {
                format!("({}/{})", q.numerator(), q.denominator())
            }
        }
        Term::Atom(Atom::Pi) => "π".into(),
        Term::Atom(Atom::E) => "e".into(),
        Term::Atom(Atom::I) => "i".into(),
        Term::Atom(Atom::EulerGamma) => "eulergamma".into(),
        Term::Atom(Atom::Catalan) => "catalan".into(),
        Term::Sym(s) => s.clone(),
        Term::Add(v) => format!("({})", v.iter().map(to_engine).collect::<Vec<_>>().join("+")),
        Term::Mul(v) => format!("({})", v.iter().map(to_engine).collect::<Vec<_>>().join("*")),
        Term::Pow(b, e) => format!("({})^({})", to_engine(b), to_engine(e)),
        // 場合分けの中だけの関数には名前が無い（`?` は読み戻せないので、使う側は「書けない形」と分かる）
        Term::Fn(f, args) => format!("{}({})", crate::value_logic::engine_name(*f).unwrap_or_else(|| f.names().first().copied().unwrap_or("?").into()), args.iter().map(to_engine).collect::<Vec<_>>().join(",")),
        Term::Tuple(v) => format!("({})", v.iter().map(to_engine).collect::<Vec<_>>().join(",")),
        Term::List(v) => format!("[{}]", v.iter().map(to_engine).collect::<Vec<_>>().join(",")),
        Term::Matrix(r, c, v) => {
            let rows: Vec<String> = (0..*r).map(|i| (0..*c).map(|j| to_engine(&v[i * c + j])).collect::<Vec<_>>().join(",")).collect();
            format!("⟦{}⟧", rows.join(";"))
        }
    }
}

/// 関数（sin・ln など）や e^u を含むか
fn has_fn(t: &Term) -> bool {
    match t {
        Term::Fn(..) => true,
        Term::Pow(b, e) => **b == Term::Atom(Atom::E) || has_fn(b) || has_fn(e),
        Term::Add(v) | Term::Mul(v) => v.iter().any(has_fn),
        _ => false,
    }
}
