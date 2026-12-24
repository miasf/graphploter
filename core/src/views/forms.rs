//! 微分形式の行（文書 36 の RG2）: 定義 $\omega=x\,dy-y\,dx$・式 $d\omega$・$\alpha\wedge\beta$ と、等式 $d(d\omega)=0$ の真偽。読み方は [`crate::forms`]。
//!
//! 図は係数を今までの道で描く: 平面の 1 次は矢印の場 $(P,Q)$、空間の 1 次・2 次は $(P,Q,R)$、平面の 2 次 $f\,dx\wedge dy$ は値 $f$。
//! 係数が全部数の 1 次の形式だけは、点の行に見えないように、ここで同じ矢印を並べる。

use super::{Claim, Known, Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_engine, to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::forms::{self, Book, Form};
use crate::scene::{Arrow, Scene};

/// 形式を決める行を引き受ける（ω を数・関数の定義として読ませない）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains('=') {
        return None;
    }
    let book = Book::new(known.lines.to_vec(), known.params);
    let (name, _) = forms::definition(line, &book)?;
    Some(Claim::new("微分形式", line, &[&name]))
}

/// 簡約した係数（座標の組と式。0 の項は無い）
fn simplified(f: &Form, params: &Params) -> Result<Vec<(Vec<usize>, Term)>, String> {
    let mut out = Vec::new();
    for (key, text) in &f.terms {
        let (t, a) = vanish::term(text, params).map_err(|e| format!("係数 {text} を式のまま計算できません（{e}）"))?;
        let t = vanish::simple(&t, &a);
        if !t.is_zero() {
            out.push((key.clone(), t));
        }
    }
    Ok(out)
}

fn basis(key: &[usize], d: &str, wedge: &str) -> String {
    key.iter().map(|k| format!("{d}{}", crate::expand::screen_name(forms::coord_name(*k)))).collect::<Vec<_>>().join(wedge)
}

fn basis_latex(key: &[usize]) -> String {
    let name = |k: &usize| match forms::coord_name(*k) {
        n if n.len() > 1 => format!("\\{n}"),
        n => n.to_string(),
    };
    key.iter().map(|k| format!("d{}", name(k))).collect::<Vec<_>>().join(r"\wedge ")
}

/// 項の並び。`coef` は係数の文（頭の − はそのまま符号に）、`gap` は係数と dx の間
fn joined(terms: &[(Vec<usize>, Term)], coef: impl Fn(&Term) -> String, base: impl Fn(&[usize]) -> String, gap: &str, minus: char, wide: bool) -> String {
    let mut out = String::new();
    for (key, t) in terms {
        let text = coef(t);
        let text = if matches!(t, Term::Add(_)) { format!("({text})") } else { text };
        let (negative, body) = match text.strip_prefix(minus) {
            Some(rest) => (true, rest.to_string()),
            None => (false, text),
        };
        let sign = if negative { minus } else { '+' };
        match (wide && !out.is_empty(), negative || !out.is_empty()) {
            (true, _) => out.push_str(&format!(" {sign} ")),
            (false, true) => out.push(sign),
            _ => {}
        }
        let base = base(key);
        match (body.as_str(), base.is_empty()) {
            (_, true) => out.push_str(&body),
            ("1", _) => out.push_str(&base),
            _ => out.push_str(&format!("{body}{gap}{base}")),
        }
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 係数の LaTeX（θ・α などの文字は、その命令に）
fn coefficient(t: &Term) -> String {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    let mut t = t.clone();
    for v in vars {
        let shown = crate::exact::boolean::name_latex(&v);
        if let Some(renamed) = Some(&shown).filter(|s| **s != v).and_then(|s| crate::exact::diff::subst_checked(&t, &v, &Term::Sym(format!("{{{s}}}"))).ok()) {
            t = renamed;
        }
    }
    to_latex(&t, &Style { decimal: false, input: false })
}

fn latex(terms: &[(Vec<usize>, Term)]) -> String {
    joined(terms, coefficient, basis_latex, r"\,", '-', false)
}

/// 長い係数の LaTeX を、説明の文の中の字に（分数は /、指数は上付きの字か ^( )）
pub(super) fn words(latex: &str) -> String {
    fn group(s: &str) -> (&str, &str) {
        let Some(inner) = s.strip_prefix('{') else {
            let n = s.chars().next().map_or(0, char::len_utf8);
            return s.split_at(n);
        };
        let mut depth = 1;
        for (i, c) in inner.char_indices() {
            depth += i32::from(c == '{') - i32::from(c == '}');
            if depth == 0 {
                return (&inner[..i], &inner[i + 1..]);
            }
        }
        (inner, "")
    }
    let wrap = |s: String| if s.chars().count() > 1 && !s.chars().all(|c| c.is_alphanumeric() || "⁰¹²³⁴⁵⁶⁷⁸⁹".contains(c)) { format!("({s})") } else { s };
    let (mut out, mut s) = (String::new(), latex);
    while let Some(c) = s.chars().next() {
        if let Some(rest) = s.strip_prefix(r"\frac") {
            let (a, rest) = group(rest);
            let (b, rest) = group(rest);
            out.push_str(&format!("{}/{}", wrap(words(a)), wrap(words(b))));
            s = rest;
        } else if let Some(rest) = s.strip_prefix(r"\sqrt") {
            let (a, rest) = group(rest);
            out.push_str(&format!("√{}", wrap(words(a))));
            s = rest;
        } else if let Some(rest) = s.strip_prefix('^') {
            let (a, rest) = group(rest);
            let raised: Option<String> = a.chars().map(|c| "0123456789-xyn".chars().zip("⁰¹²³⁴⁵⁶⁷⁸⁹⁻ˣʸⁿ".chars()).find(|p| p.0 == c).map(|p| p.1)).collect();
            out.push_str(&raised.unwrap_or_else(|| format!("^({})", words(a))));
            s = rest;
        } else if let Some(rest) = s.strip_prefix('\\') {
            let n = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
            let (name, rest) = rest.split_at(n.max(rest.chars().next().filter(|_| n == 0).map_or(0, char::len_utf8)));
            match name {
                "left" | "right" | "," | ";" | "!" => {}
                "cdot" => out.push('·'),
                "pi" => out.push('π'),
                name => {
                    let name = crate::expand::screen_name(name);
                    out.push_str(&name);
                    // 関数の名前と、続く文字の間を空ける
                    if name.chars().count() > 1 && !rest.trim_start().starts_with(['(', '^', '\\']) {
                        out.push(' ');
                    }
                }
            }
            s = rest.trim_start();
        } else {
            match c {
                '-' => out.push('−'),
                '{' | '}' | ' ' => {}
                c => out.push(c),
            }
            s = &s[c.len_utf8()..];
        }
    }
    out
}

/// 説明の文の中の形
fn plain(terms: &[(Vec<usize>, Term)]) -> String {
    joined(terms, |t| crate::exact::plain::text(t).unwrap_or_else(|| words(&coefficient(t))), |k| basis(k, "d", "∧"), " ", '−', true)
}

/// 右下の式（形式の定義・式の行。等式・ほかの行は None）
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let source = source.trim();
    if !forms::owns(source, &lines, params) {
        return None;
    }
    let book = Book::new(lines, params);
    if book.equation(source).is_some() {
        return Some(Report::new(Outcome::NotFound("真偽は式の下に書きました".into())));
    }
    let text = forms::definition(source, &book).map_or(source, |d| d.1);
    let terms = match book.read(text).and_then(|f| simplified(&f, params)) {
        Ok(t) => t,
        Err(e) => return Some(Report::new(Outcome::NotFound(e))),
    };
    let shown = latex(&terms);
    let mut rep = Report::new(Outcome::Found(Term::Sym(shown.clone())));
    rep.input_latex = shown.clone();
    rep.latex = shown;
    rep.rules = vec!["微分形式: dx∧dx = 0・dy∧dx = −dx∧dy と、係数の偏微分"];
    Some(rep)
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if !forms::owns(row.source, &lines, row.params) {
        return Ok(Shaped::No);
    }
    forms::note_names(row.source, &lines, row.params);
    let book = Book::new(lines, row.params);
    if let Some((l, r)) = book.equation(row.source) {
        return equation(&book, &l, &r, row.params).map(|k| Shaped::Scene(Scene::new(k)));
    }
    let text = forms::definition(row.source, &book).map_or(row.source, |d| d.1);
    let f = book.read(text)?;
    let terms = simplified(&f, row.params)?;
    let kind = format!("{} 次の微分形式 {}", f.degree, plain(&terms));
    let space = terms.iter().any(|(k, _)| k.contains(&2)) || terms.iter().any(|(_, t)| crate::exact::solve::contains(t, "z"));
    let known = |t: &Term| {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        vars.iter().all(|v| row.params.contains_key(v) || matches!(v.as_str(), "x" | "y" | "z"))
    };
    let drawable = !terms.is_empty() && terms.iter().all(|(k, t)| k.iter().all(|k| *k < 3) && known(t));
    if !drawable {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let get = |key: &[usize], sign: &str| terms.iter().find(|t| t.0 == key).map_or("0".to_string(), |t| format!("{sign}({})", to_engine(&t.1)));
    let moves = terms.iter().any(|(_, t)| ["x", "y", "z"].iter().any(|v| crate::exact::solve::contains(t, v)));
    let note = |what: &str| crate::expand::add_note(&format!("{kind}。{what}"));
    Ok(match (f.degree, space) {
        (1, _) if !moves => {
            let mut s = constant(row, [get(&[0], ""), get(&[1], ""), get(&[2], "")])?;
            s.kind = format!("{kind}（矢印は係数）");
            Shaped::Scene(s)
        }
        (1, false) => {
            note("矢印は係数 (P, Q)");
            Shaped::Rewrite(format!("({},{})", get(&[0], ""), get(&[1], "")))
        }
        (1, true) => {
            note("矢印は係数 (P, Q, R)");
            Shaped::Rewrite(format!("({},{},{})", get(&[0], ""), get(&[1], ""), get(&[2], "")))
        }
        (2, true) if moves => {
            note("矢印は係数 (P, Q, R)（P dy∧dz + Q dz∧dx + R dx∧dy）");
            Shaped::Rewrite(format!("({},{},{})", get(&[1, 2], ""), get(&[0, 2], "-"), get(&[0, 1], "")))
        }
        (2, false) if moves => {
            note("図は dx∧dy の係数の値");
            Shaped::Rewrite(format!("z={}", get(&[0, 1], "")))
        }
        _ => Shaped::Scene(Scene::new(kind)),
    })
}

/// 係数が数の 1 次の形式: 同じ矢印を並べる
fn constant(row: &Row, coef: [String; 3]) -> Result<Scene, String> {
    let mut scene = Scene::default();
    if !row.draw {
        return Ok(scene);
    }
    let v = [row.number(&coef[0], "係数")?, row.number(&coef[1], "係数")?, row.number(&coef[2], "係数")?];
    let size = v.iter().map(|c| c * c).sum::<f64>().sqrt();
    let n = 9;
    let view = row.view;
    let gap = (view[1] - view[0]) / n as f64;
    let step = |k: usize, i: usize| view[2 * k] + (i as f64 + 0.5) * (view[2 * k + 1] - view[2 * k]) / n as f64;
    let levels = if row.flat { 1 } else { 3 };
    for i in 0..n {
        for j in 0..n {
            for h in 0..levels {
                let z = if row.flat { 0.0 } else { view[4] + (h as f64 + 0.5) * (view[5] - view[4]) / levels as f64 };
                let c = [step(0, i), step(1, j), z];
                let end = |s: f64| row.place(&[0, 1, 2].map(|k| c[k] + s * 0.35 * gap * v[k] / size));
                scene.arrows.push(Arrow { from: end(-1.0), to: end(1.0), ..Default::default() });
            }
        }
    }
    Ok(scene)
}

/// 等式の行の答え。係数の差が全部、式のまま 0 になるときだけ真
fn equation(book: &Book, l: &str, r: &str, params: &Params) -> Result<String, String> {
    let (a, b) = (book.read(l)?, book.read(r)?);
    let degree = |f: &Form| simplified(f, params).map(|t| t.is_empty());
    if a.degree != b.degree && !degree(&a)? && !degree(&b)? {
        return Ok(format!("成り立たない（偽）。左は {} 次、右は {} 次の形式です", a.degree, b.degree));
    }
    let diff = if a.degree == b.degree { a.minus(b)? } else if degree(&a)? { b } else { a };
    let (mut unknown, mut now) = (false, false);
    for (key, text) in &diff.terms {
        let (t, assume) = match vanish::term(text, params) {
            Ok(t) => t,
            Err(_) => {
                unknown = true;
                continue;
            }
        };
        match vanish::decide(&t, &assume, &[], params) {
            Zero::Always(at) => now |= at,
            Zero::Never(p, v) => {
                let at = if p.is_empty() { String::new() } else { format!("{} で、", vanish::point_text(&p)) };
                return Ok(format!("成り立たない（偽）。{at}{} の係数の差（左 − 右）が {}", basis(key, "d", "∧"), crate::critical::num_text(v)));
            }
            Zero::Unknown => unknown = true,
        }
    }
    Ok(if unknown {
        "真か偽か、この方法では決められません".into()
    } else if now {
        "成り立つ（真）。スライダーの今の値で、係数の差が全部 0".into()
    } else {
        "成り立つ（真）。どの点でも、係数の差が全部 0".into()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_coefficients_are_written_in_plain_letters() {
        assert_eq!(super::words(r"e^{x}\sin y"), "eˣsin y");
        assert_eq!(super::words(r"-\frac{x}{x^{2}+y^{2}}"), "−x/(x²+y²)");
        assert_eq!(super::words(r"\cos\left(2x\right)e^{-2t}"), "cos(2x)e^(−2t)");
    }
}
