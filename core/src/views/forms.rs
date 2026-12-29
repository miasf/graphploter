//! 微分形式の行（文書 36 の RG2）: 定義 $\omega=x\,dy-y\,dx$・式 $d\omega$・$\alpha\wedge\beta$ と、等式 $d(d\omega)=0$ の真偽。読み方は [`crate::forms`]。
//!
//! 図は係数を今までの道で描く: 平面の 1 次は矢印の場 $(P,Q)$、空間の 1 次・2 次は $(P,Q,R)$、平面の 2 次 $f\,dx\wedge dy$ は値 $f$。
//! 係数が全部数の 1 次の形式だけは、点の行に見えないように、ここで同じ矢印を並べる。

use super::{form_pictures, Claim, Known, Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_engine, to_latex, Style};
use crate::exact::term::{add, mul, Atom, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::forms::{self, engine_text, Book, Coord, Form};
use crate::scene::{Arrow, Scene};

/// 形式を決める行を引き受ける（ω を数・関数の定義として読ませない）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains('=') {
        return None;
    }
    let book = Book::new(known.lines.to_vec(), known.params);
    // 計量の行 ds²=…・座標の入った行列の g=…（文書 39 の WF4）
    if forms::interval(line).is_some() {
        return Some(Claim::new("計量", line, &[forms::LINE]));
    }
    if line.trim_start().starts_with('g') && line.contains('⟦') && book.metric_row(line).is_some() {
        return Some(Claim::new("計量", line, &["g"]));
    }
    if let Some((name, _)) = forms::definition(line, &book) {
        return Some(Claim::new("微分形式", line, &[&name]));
    }
    // K = γ₁ − 2γ₂（鎖。文書 39 の WF3）
    if let Some((name, _)) = book.chain_definition(line) {
        return Some(Claim::new("鎖", line, &[&name]));
    }
    // d g(x) = g′(x) dx・d z̄ = dx − i dy を、関数 g・conj の定義と読ませない
    (line.trim_start().starts_with("d ") && book.equation(line).is_some()).then(|| Claim::new("微分形式の等式", line, &[&format!("#form {line}")]))
}

/// 項 1 つ: 座標の組と係数
pub(crate) type Item = (Vec<Coord>, Term);

/// 簡約した係数（座標の組と式。0 の項は無い）
pub(crate) fn simplified(book: &Book, f: &Form) -> Result<Vec<Item>, String> {
    let mut out = Vec::new();
    for (key, text) in &f.terms {
        if let Some(v) = book.constants(text).first() {
            // 決めていない文字は、今までの道の誤り（「a のスライダーを追加」）を出す
            return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        let (t, a) = book.term(text).map_err(|e| format!("係数 {text} を式のまま計算できません（{e}）"))?;
        let t = Book::readable(&whole(book, &t, &a).unwrap_or_else(|| vanish::simple(&t, &a)));
        if !t.is_zero() {
            out.push((key.clone(), t));
        }
    }
    Ok(out)
}

/// 複素の係数を「実部 + i 虚部」に整理した式（実数の係数なら None）
fn whole(book: &Book, t: &Term, a: &crate::exact::assume::Assumptions) -> Option<Term> {
    let (re, im) = halves(book, t, a)?;
    Some(add(vec![re, mul(vec![Term::Atom(Atom::I), im])]))
}

/// 複素の係数の実部と虚部（実数の係数なら None）
fn halves(book: &Book, t: &Term, a: &crate::exact::assume::Assumptions) -> Option<(Term, Term)> {
    (book.is_complex() || crate::exact::term::has_i(t)).then(|| book.real_and_imaginary(t, a))?
}

pub(super) fn basis(key: &[Coord], wedge: &str) -> String {
    key.iter().map(|k| format!("d{}", forms::bar_name(&k.name(), false).unwrap_or_else(|| crate::expand::screen_name(&k.name())))).collect::<Vec<_>>().join(wedge)
}

fn basis_latex(key: &[Coord], tensor: bool) -> String {
    key.iter().map(|k| format!("d{}", forms::bar_name(&k.name(), true).unwrap_or_else(|| crate::exact::boolean::name_latex(&k.name())))).collect::<Vec<_>>().join(if tensor { r"\otimes " } else { r"\wedge " })
}

/// 説明の文の中の形。係数の文の作り方を選べる
pub(super) fn plain_by(terms: &[Item], coef: impl Fn(&Term) -> String) -> String {
    joined(terms, coef, |k| basis(k, sign(false)), " ", '−', true)
}

/// 項の並び。`coef` は係数の文（頭の − はそのまま符号に）、`gap` は係数と dx の間
fn joined(terms: &[Item], coef: impl Fn(&Term) -> String, base: impl Fn(&[Coord]) -> String, gap: &str, minus: char, wide: bool) -> String {
    let mut out = String::new();
    for (key, t) in terms {
        let text = coef(t);
        let text = if matches!(t, Term::Add(_)) && (terms.len() > 1 || !base(key).is_empty()) { format!("({text})") } else { text };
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
pub(super) fn coefficient(t: &Term) -> String {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    let mut t = t.clone();
    for v in vars {
        let shown = forms::bar_name(&v, true).unwrap_or_else(|| crate::exact::boolean::name_latex(&v));
        if let Some(renamed) = Some(&shown).filter(|s| **s != v).and_then(|s| {
            // x_{2} は、指数を付けても括弧が要らない
            let bare = s.split_once("_{").is_some_and(|(h, d)| h.chars().count() == 1 && d.trim_end_matches('}').bytes().all(|b| b.is_ascii_digit()));
            crate::exact::diff::subst_checked(&t, &v, &Term::Sym(if bare { s.clone() } else { format!("{{{s}}}") })).ok()
        }) {
            t = renamed;
        }
    }
    to_latex(&t, &Style { decimal: false, input: false })
}

pub(super) fn latex(terms: &[Item], tensor: bool) -> String {
    joined(terms, coefficient, |k| basis_latex(k, tensor), r"\,", '-', false)
}

/// 長い係数の LaTeX を、説明の文の中の字に（分数は /、指数は上付きの字か ^( )）
pub(crate) fn words(latex: &str) -> String {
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
                "operatorname" => {
                    let (a, after) = group(rest);
                    if out.ends_with(|c: char| c.is_alphanumeric() || c == ')') {
                        out.push(' ');
                    }
                    out.push_str(a);
                    s = after;
                    continue;
                }
                "bar" => {
                    let (a, after) = group(rest);
                    out.push_str(&format!("{}\u{304}", words(a)));
                    s = after;
                    continue;
                }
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

/// 式 1 つの、説明の文の中の形
pub(crate) fn term_words(t: &Term) -> String {
    // θ のような文字は、地の文の字に替える道（[`words`]）で
    let greek = |t: &Term| {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        vars.iter().any(|v| v.is_ascii() && !crate::expand::screen_name(v).is_ascii())
    };
    Some(t).filter(|t| !greek(t)).and_then(|t| crate::exact::plain::text(&lettered(t))).unwrap_or_else(|| words(&coefficient(t)))
}

/// 値の文。スライダーの小数から来た、分母の大きい数は小数で（169π/100 でなく 1.69π）
pub(crate) fn value_words(t: &Term) -> String {
    let (c, rest) = crate::exact::term::split_coeff(t);
    let small = *c.denominator() < crate::exact::num::Nat::from(10u8);
    match crate::exact::latex::decimal_text(&c).filter(|_| !small) {
        Some(d) if rest.is_one() => d.replace('-', "−"),
        Some(d) if !matches!(rest, Term::Add(_)) => format!("{}{}", d.replace('-', "−"), term_words(&rest)),
        _ => term_words(t),
    }
}

/// 説明の文の中の形
pub(crate) fn plain(terms: &[Item], tensor: bool) -> String {
    written(terms, |k| basis(k, sign(tensor)))
}

/// 項の並びの地の文（`base` は座標の組の書き方。計量の dx²・dx dy）
pub(crate) fn written(terms: &[(Vec<Coord>, Term)], base: impl Fn(&[Coord]) -> String) -> String {
    joined(terms, term_words, base, " ", '−', true)
}

/// 番号つきの文字 x5 を、画面の書き方 x_5 に
fn lettered(t: &Term) -> Term {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    vars.into_iter().fold(t.clone(), |t, v| match crate::expand::screen_name(&v) {
        s if s != v && (s.contains('_') || matches!(v.as_str(), "zeta" | "xi" | "eta")) => crate::exact::diff::subst_checked(&t, &v, &Term::Sym(s)).unwrap_or(t),
        _ => t,
    })
}

/// 項の並びの文。0 次の値 1 つなら、括弧でくくらない
fn value_text(terms: &[Item]) -> String {
    match terms {
        [(key, t)] if key.is_empty() => crate::exact::plain::text(&lettered(t)).unwrap_or_else(|| words(&coefficient(t))),
        _ => plain(terms, false),
    }
}

/// dz・dz̄ の答えに、dx・dy の答えも並べる長さの上限（字の数）
const LONG_BASIS: usize = 90;

/// 複素の形式の種類の文「複素の 2 次の微分形式（(1, 1) 形式）dz∧dz̄ = −2i dx∧dy」
fn complex_kind(f: &Form, z: &[Item], xy: &[Item]) -> String {
    let z: Vec<Item> = z.iter().map(|(k, t)| (k.clone(), Book::readable(t))).collect();
    let (a, b) = (value_text(&z), value_text(xy));
    let both = if a == b || b.chars().count() > LONG_BASIS { a } else { format!("{a} = {b}") };
    let bars = |k: &[Coord]| k.iter().filter(|c| forms::bar_name(&c.name(), false).is_some()).count();
    let types: Vec<(usize, usize)> = z.iter().map(|(k, _)| (k.len() - bars(k), bars(k))).collect();
    match types.first() {
        _ if f.degree == 0 => format!("複素数の値の関数 {both}"),
        Some(t) if types.iter().all(|u| u == t) => format!("複素の {} 次の微分形式（({}, {}) 形式）{both}", f.degree, t.0, t.1),
        _ => format!("複素の {} 次の微分形式 {both}", f.degree),
    }
}

fn sign(tensor: bool) -> &'static str {
    if tensor { "⊗" } else { "∧" }
}

/// 種類の文「2 次の微分形式 2 dx∧dy」。次数の混じった形式は、次数ごとの数も
fn described(f: &Form, terms: &[Item]) -> String {
    let shown = plain(terms, f.tensor);
    let mut degrees: Vec<usize> = terms.iter().map(|t| t.0.len()).collect();
    degrees.sort_unstable();
    degrees.dedup();
    let kind = if degrees.len() > 1 {
        let list: Vec<String> = degrees.iter().map(|d| format!("{d} 次")).collect();
        format!("次数の混じった形式（{}）{shown}", list.join("・"))
    } else if f.tensor {
        format!("{} 階のテンソル {shown}", f.degree)
    } else {
        format!("{} 次の微分形式 {shown}", degrees.first().copied().filter(|_| f.mixed).unwrap_or(f.degree))
    };
    // x, y, z でない座標は、どの順に並べたか（向き）も
    let mut used: Vec<Coord> = terms.iter().flat_map(|t| t.0.clone()).collect();
    used.sort();
    used.dedup();
    if used.len() < 2 || f.tensor || used.iter().all(|c| c.axis().is_some()) {
        return kind;
    }
    format!("{kind}（座標の順: {}）", used.iter().map(|c| crate::expand::screen_name(&c.name())).collect::<Vec<_>>().join(", "))
}

/// 右下の式（形式の定義・式の行。等式・ほかの行は None）
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let source = source.trim();
    let stokes = forms::about_chains(source, &lines, params);
    if !stokes && !forms::owns(source, &lines, params) {
        return None;
    }
    let book = Book::new(lines, params);
    if book.metric_row(source).is_some() {
        return Some(Report::new(Outcome::NotFound("計量は式の下に書きました".into())));
    }
    if let Some(f) = book.field(source).filter(|_| !source.contains('=')) {
        let parts = f.comps.iter().map(|c| Ok(coefficient(&Book::readable(&book.term(c)?.0)))).collect::<Result<Vec<_>, String>>().ok()?;
        return Some(found(format!(r"\left({}\right)", parts.join(r",\,")), "ベクトル場: [X, Y]ⁱ = Σ (Xʲ∂ⱼYⁱ − Yʲ∂ⱼXⁱ)・(α^♯)ⁱ = Σ gⁱʲαⱼ"));
    }
    if stokes || book.fields(source).is_some() || book.equation(source).is_some() || unequal(&book, source).is_some() {
        return Some(Report::new(Outcome::NotFound("真偽は式の下に書きました".into())));
    }
    let value = book.wirtinger_row(source);
    if value.as_ref().is_some_and(|v| v.1.is_some()) {
        return Some(Report::new(Outcome::NotFound("真偽は式の下に書きました".into())));
    }
    let text = value.map(|v| v.0).unwrap_or_else(|| forms::definition(source, &book).map_or(source, |d| d.1).to_string());
    let terms = match book.read(&text).and_then(|f| Ok((simplified(&book, &f)?, f.tensor, book.in_z(&f)))) {
        Ok(t) => t,
        Err(e) => return Some(Report::new(Outcome::NotFound(e))),
    };
    let shown = latex(&terms.0, terms.1);
    // 複素の形式は、dz・dz̄ でも dx・dy でも
    let one = |v: &[Item], text: String| if let [(k, t)] = v { if k.is_empty() { coefficient(t) } else { text } } else { text };
    let shown = match terms.2.map(|z| z.into_iter().map(|(k, t)| (k, Book::readable(&t))).collect::<Vec<Item>>()).map(|z| one(&z, latex(&z, false))) {
        Some(z) => {
            let xy = one(&terms.0, shown);
            if z == xy || value_text(&terms.0).chars().count() > LONG_BASIS { z } else { format!("{z}={xy}") }
        }
        None => shown,
    };
    Some(found(shown, "微分形式: dx∧dx = 0・dy∧dx = −dx∧dy と、係数の偏微分"))
}

fn found(shown: String, rule: &'static str) -> Report {
    let mut rep = Report::new(Outcome::Found(Term::Sym(shown.clone())));
    rep.input_latex = shown.clone();
    rep.latex = shown;
    rep.rules = vec![rule];
    rep
}

/// 計量の行の図と、退化する所・成分の発散する所の文（図の端とは別のもの）
fn metric_picture(row: &Row, book: &Book, m: &forms::Metric, lines: &[&str], out: &mut Scene) -> Result<(), String> {
    if row.draw {
        let places = crate::derivatives::places(m, lines, row.params);
        let some = !places.is_empty();
        places.into_iter().for_each(|t| out.note(t));
        if some {
            out.note("図の端は、表示範囲の端です（計量の終わる所とは限りません）");
        }
    }
    form_pictures::metric(row, book, &m.names, &m.rows, out)
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if let Some(kind) = Book::new(lines.clone(), row.params).dual_basis(row.source) {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    // ストークスの等式と、鎖の等式 ∂∂M = 0（文書 39 の WF3）
    if let Some(a) = forms::chain_row(row.source, &lines, row.params)? {
        let mut out = Scene { notes: a.notes, ..Scene::new(a.kind) };
        if let Some(d) = &a.picture {
            form_pictures::edges(row, d, &mut out);
        }
        return Ok(Shaped::Scene(out));
    }
    if let Some(kind) = Book::new(lines.clone(), row.params).chain_kind(row.source) {
        forms::note_names(row.source, &lines, row.params);
        let mut out = Scene::new(kind);
        if let Some(d) = Book::new(lines.clone(), row.params).chain_picture(row.source) {
            form_pictures::chain(row, &d, &mut out);
        }
        return Ok(Shaped::Scene(out));
    }
    if !forms::owns(row.source, &lines, row.params) {
        return Ok(Shaped::No);
    }
    // F^*ω は引き戻し（行列の随伴と読んだ注意は消す）
    crate::expand::forget_note("A^* は共役転置");
    if let Some(kind) = element(row, &lines) {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    forms::note_names(row.source, &lines, row.params);
    let book = Book::new(lines, row.params);
    if let Some(m) = book.metric_row(row.source) {
        let m = m?;
        let (root, assumed) = book.root_of(&m);
        let root = written(&[(Vec::new(), root.clone())], |_| String::new());
        let given = if assumed.is_empty() { String::new() } else { format!("。{} の所で", assumed.join("・")) };
        let mut out = Scene::new(format!("計量 {}（座標の順: {}。√|det g| = {root}{given}）", m.text(), m.order()));
        metric_picture(row, &book, &m, &defs.views.lines(), &mut out)?;
        return Ok(Shaped::Scene(out));
    }
    // α∧dα の行: α = 0 の平面に接する曲面があるか（文書 39 の WF7）
    if let Some(told) = book.tangent_surface(row.source, row.params) {
        crate::expand::add_note(&told);
    }
    if let Some((l, r)) = unequal(&book, row.source) {
        return different(&book, &l, &r, row.params).map(|k| Shaped::Scene(Scene::new(k)));
    }
    let told = |k: String| if book.said().is_empty() { k } else { format!("{k}。{}", book.said().join("。")) };
    if let Some((a, b)) = book.fields(row.source) {
        let swap = a.names != b.names;
        if a.comps.len() != b.comps.len() || swap && a.names.iter().any(|n| !b.names.contains(n)) {
            let shown = |f: &forms::Field| f.names.iter().map(|c| crate::expand::screen_name(&c.name())).collect::<Vec<_>>().join(", ");
            return Err(format!("ベクトルの等式の両側の座標が違います（({}) と ({})）", shown(&a), shown(&b)));
        }
        return compare(&book, a.as_form(), b.as_form(), row.params, true).map(|k| Shaped::Scene(Scene::new(told(k))));
    }
    if let Some((l, r)) = book.equation(row.source) {
        let said = compare(&book, book.read(&l)?, book.read(&r)?, row.params, false)?;
        if let Some(why) = book.reading() {
            crate::expand::add_note(&why);
        }
        return Ok(Shaped::Scene(Scene::new(told(said))));
    }
    if let Some(f) = book.field(row.source) {
        return field(&book, &f, &told);
    }
    if let Some(e) = book.fault().filter(|_| row.source.contains('♯') && !row.source.contains('=')) {
        return Err(e);
    }
    let value = book.wirtinger_row(row.source);
    if let Some((l, Some(r))) = &value {
        let said = compare(&book, book.read(l)?, book.read(r)?, row.params, false)?;
        if let Some(why) = book.reading() {
            crate::expand::add_note(&why);
        }
        return Ok(Shaped::Scene(Scene::new(said)));
    }
    let text = value.map(|v| v.0).unwrap_or_else(|| forms::definition(row.source, &book).map_or(row.source, |d| d.1).to_string());
    let f = book.read(&text)?;
    let terms = simplified(&book, &f)?;
    let kind = told(match book.in_z(&f) {
        Some(z) => complex_kind(&f, &z, &terms),
        None => described(&f, &terms),
    });
    let read_as = || {
        if let Some(why) = book.reading() {
            crate::expand::add_note(&why);
        }
    };
    // 複素の係数の図は、実部（0 なら虚部）
    let real = !book.is_complex() && !terms.iter().any(|(_, t)| crate::exact::term::has_i(t));
    let (terms, part) = drawn(&book, &f, terms);
    let key = |axes: &[usize]| axes.iter().map(|k| Coord::named(["x", "y", "z"][*k])).collect::<Vec<_>>();
    let space = terms.iter().any(|(k, _)| k.contains(&key(&[2])[0])) || terms.iter().any(|(_, t)| crate::exact::solve::contains(t, "z"));
    let known = |t: &Term| {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        vars.iter().all(|v| row.params.contains_key(v) || matches!(v.as_str(), "x" | "y" | "z"))
    };
    let drawable = !terms.is_empty() && !f.tensor && terms.iter().all(|(k, t)| k.len() == f.degree && k.iter().all(|k| k.axis().is_some()) && known(t));
    // 平行線の束・平行四辺形・引き戻しの格子（文書 39 の WF5）。`plain` は、⚙ に渡す見せ方の並びだけを持つ
    let moves = terms.iter().any(|(_, t)| ["x", "y", "z"].iter().any(|v| crate::exact::solve::contains(t, v)));
    let mut plain = Scene::new(kind.clone());
    if real && !terms.is_empty() && form_pictures::form(row, &book, &text, &f, drawable && (f.degree == 1 || moves), &mut plain)? {
        read_as();
        return Ok(Shaped::Scene(plain));
    }
    // 計量 g = dx²+4dy² の行: 長さ 1 の輪
    if f.tensor && f.degree == 2 {
        if let Some(m) = forms::definition(row.source, &book).and_then(|d| book.named_metric(&d.0)) {
            metric_picture(row, &book, &m, &defs.views.lines(), &mut plain)?;
        }
    }
    if !drawable {
        read_as();
        return Ok(Shaped::Scene(plain));
    }
    let get = |axes: &[usize], sign: &str| terms.iter().find(|t| t.0 == key(axes)).map_or("0".to_string(), |t| format!("{sign}({})", engine_text(&t.1).unwrap_or_else(|| to_engine(&t.1))));
    let note = |what: &str| {
        crate::expand::add_note(&format!("{kind}。{what}"));
        read_as();
    };
    Ok(match (f.degree, space) {
        (1, _) if !moves => {
            let mut s = constant(row, [get(&[0], ""), get(&[1], ""), get(&[2], "")])?;
            s.kind = format!("{kind}（矢印は{part}係数）");
            s.knobs = plain.knobs;
            read_as();
            Shaped::Scene(s)
        }
        (1, false) => {
            note(&format!("矢印は{part}係数 (P, Q)"));
            Shaped::Recast(format!("({},{})", get(&[0], ""), get(&[1], "")), knobs(plain))
        }
        (1, true) => {
            note(&format!("矢印は{part}係数 (P, Q, R)"));
            Shaped::Recast(format!("({},{},{})", get(&[0], ""), get(&[1], ""), get(&[2], "")), knobs(plain))
        }
        (0, _) if moves => {
            note(&if part.is_empty() { "図は、この関数の値".to_string() } else { format!("図は、この関数の{}", part.trim_end_matches('の')) });
            Shaped::Rewrite(format!("{}={}", if space { "w" } else { "z" }, get(&[], "")))
        }
        (2, true) if moves => {
            note(&format!("矢印は{part}係数 (P, Q, R)（P dy∧dz + Q dz∧dx + R dx∧dy）"));
            Shaped::Recast(format!("({},{},{})", get(&[1, 2], ""), get(&[0, 2], "-"), get(&[0, 1], "")), knobs(plain))
        }
        (2, false) if moves => {
            note(&if part.is_empty() { "図は dx∧dy の係数の値".to_string() } else { format!("図は dx∧dy の係数の{}", part.trim_end_matches('の')) });
            Shaped::Recast(format!("z={}", get(&[0, 1], "")), knobs(plain))
        }
        _ => {
            read_as();
            Shaped::Scene(plain)
        }
    })
}

/// 今までの道で描く行に重ねる、⚙ の見せ方の並びだけの絵
fn knobs(s: Scene) -> Scene {
    Scene { knobs: s.knobs, ..Default::default() }
}

/// ベクトル場の行 $[X,Y]$・$(df)^\sharp$: 座標が x, y, z なら矢印の場、ほかの座標なら成分だけ
fn field(book: &Book, f: &forms::Field, told: &dyn Fn(String) -> String) -> Result<Shaped, String> {
    let mut parts = Vec::new();
    for c in &f.comps {
        if let Some(v) = book.constants(c).first() {
            return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        let t = Book::readable(&vanish::simple(&book.term(c)?.0, &Default::default()));
        parts.push(written(&[(Vec::new(), t)], |_| String::new()));
    }
    let kind = told(format!("({})", parts.join(", ")));
    if f.names.iter().enumerate().all(|(k, c)| c.axis() == Some(k)) && book.unknowns().is_empty() {
        crate::expand::add_note(&kind);
        return Ok(Shaped::Rewrite(f.tuple()));
    }
    let names: Vec<String> = f.names.iter().map(|c| crate::expand::screen_name(&c.name())).collect();
    Ok(Shaped::Scene(Scene::new(format!("ベクトル場 {kind}（成分は ∂/∂{} の順）", names.join(", ∂/∂")))))
}

/// 描く係数: 複素の係数があれば、実部（すべて 0 なら虚部）の項と、その名前
fn drawn(book: &Book, f: &Form, terms: Vec<Item>) -> (Vec<Item>, &'static str) {
    if !terms.iter().any(|(_, t)| crate::exact::term::has_i(t)) {
        return (terms, "");
    }
    let mut parts = (Vec::new(), Vec::new());
    for (key, text) in &f.terms {
        let Some((re, im)) = book.term(text).ok().and_then(|(t, a)| book.real_and_imaginary(&t, &a)) else { return (Vec::new(), "") };
        if !re.is_zero() {
            parts.0.push((key.clone(), re));
        }
        if !im.is_zero() {
            parts.1.push((key.clone(), im));
        }
    }
    if parts.0.is_empty() { (parts.1, "虚部の") } else { (parts.0, "実部の") }
}

/// 面積・体積の要素と形式を等号で結んだ行 $dV=dx\wedge dy\wedge dz$ の説明（真偽でなく、向きの話。文書 39 の D2）
fn element(row: &Row, lines: &[&str]) -> Option<String> {
    let (l, r) = row.source.split_once('=')?;
    let plain = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let book = Book::new(lines.to_vec(), row.params);
    let name = |s: &str| match plain(s).as_str() {
        "dV" => Some(("V", "体積", 3)),
        "dA" => Some(("A", "面積", 2)),
        _ => None,
    };
    let (what, other) = name(l).map(|n| (n, r)).or_else(|| name(r).map(|n| (n, l)))?;
    let f = book.read(other).ok()?;
    (book.sides(what.0).is_none() && f.degree == what.2 && !f.tensor && !f.mixed).then(|| {
        format!("d{} は向きの無い{}の要素、{} は向きのある {} 次の形式。向きを決めれば（{}）、積分の値は同じ", what.0, what.1, plain(other), f.degree, if f.degree == 3 { "(x, y, z) の順" } else { "(x, y) の順" })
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

/// $\alpha\wedge d\alpha\ne0$ のような、形式どうしの ≠ の行の両側
fn unequal(book: &Book, source: &str) -> Option<(String, String)> {
    let (l, r) = source.split_once('≠').filter(|(_, r)| !r.contains(['≠', '=']))?;
    let (l, r) = (l.trim(), r.trim());
    let side = |s: &str| s == "0" || book.is_form(s);
    (!l.contains('=') && side(l) && side(r) && (l != "0" || r != "0")).then(|| (l.to_string(), r.to_string()))
}

/// ≠ の行の答え: 形式として等しくなければ真（どの点でも違う、という意味ではないことを添える）
fn different(book: &Book, l: &str, r: &str, params: &Params) -> Result<String, String> {
    let said = compare(book, book.read(l)?, book.read(r)?, params, false)?;
    if let Some(rest) = said.strip_prefix(HOLDS) {
        return Ok(format!("{FAILS}。左右は等しい{rest}"));
    }
    if let Some(rest) = said.strip_prefix("一般には成り立たない。反例: ") {
        return Ok(format!("真か偽かは、関数で変わります。{rest}"));
    }
    let Some(rest) = said.strip_prefix(FAILS) else { return Ok(said) };
    let gap = book.read(l)?.minus(book.read(r)?)?;
    let everywhere = gap.terms.values().any(|c| {
        let now = book.term(c).ok().and_then(|(t, a)| Some(vanish::simple(&vanish::at_sliders(&t, params)?, &a)));
        now.is_some_and(|t| crate::forms::contact::never_zero(&t))
    });
    Ok(format!("{HOLDS}{rest}{}", if everywhere { "（どの点でも 0 でない）" } else { "（形式として等しくないという意味。係数が 0 になる点はあるかもしれません）" }))
}

const HOLDS: &str = "成り立つ（真）";
const FAILS: &str = "成り立たない（偽）";

/// 等式の行の答え。係数の差が全部、式のまま 0 になるときだけ真
fn compare(book: &Book, a: Form, b: Form, params: &Params, vector: bool) -> Result<String, String> {
    let empty = |f: &Form| f.terms.values().map(|c| book.term(c).map(|(t, a)| whole(book, &t, &a).unwrap_or_else(|| vanish::simple(&t, &a)).is_zero())).collect::<Result<Vec<_>, _>>().map(|v| v.iter().all(|z| *z));
    if a.degree != b.degree && !a.mixed && !b.mixed && !empty(&a)? && !empty(&b)? {
        return Ok(format!("成り立たない（偽）。左は {} 次、右は {} 次の形式です", a.degree, b.degree));
    }
    let undefined = excluded(book, [&a, &b]);
    let mut constants: Vec<String> = [&a, &b].iter().flat_map(|f| f.terms.values()).flat_map(|c| book.constants(c)).collect();
    constants.sort();
    constants.dedup();
    let general = book.unknowns();
    let function = a.degree == 0 && b.degree == 0;
    let diff = a.minus(b)?;
    let part = |key: &[Coord]| match key {
        [] if function => "値".to_string(),
        [] => "0 次の項".to_string(),
        [k] if vector => format!("{} 方向の成分", crate::expand::screen_name(&k.name())),
        _ => format!("{} の係数", basis(key, sign(diff.tensor))),
    };
    let (mut unknown, mut now) = (false, false);
    for (key, text) in &diff.terms {
        let (t, assume) = match book.term(text) {
            Ok(t) => t,
            Err(_) => {
                unknown = true;
                continue;
            }
        };
        let split = halves(book, &t, &assume);
        let t = whole(book, &t, &assume).unwrap_or(t);
        if !general.is_empty() && !vanish::simple(&t, &assume).is_zero() {
            let Some((functions, gap)) = book.counterexample(&vanish::simple(&t, &assume)) else {
                unknown = true;
                continue;
            };
            let what = part(key);
            let gap = crate::exact::plain::text(&gap).unwrap_or_else(|| words(&coefficient(&gap)));
            return Ok(format!("一般には成り立たない。反例: {functions} なら、{what}の差（左 − 右）が {gap}"));
        }
        // 複素の係数は、実部と虚部のどちらも 0 のときだけ 0
        let (answer, half) = match split {
            None => (vanish::decide(&t, &assume, &[], params), ""),
            Some((re, im)) => match (vanish::decide(&re, &assume, &[], params), vanish::decide(&im, &assume, &[], params)) {
                (Zero::Always(a), Zero::Always(b)) => (Zero::Always(a || b), ""),
                (n @ Zero::Never(..), _) => (n, "の実部"),
                (_, n @ Zero::Never(..)) => (n, "の虚部"),
                _ => (Zero::Unknown, ""),
            },
        };
        match answer {
            Zero::Always(at) => now |= at,
            Zero::Never(p, v) => {
                let at = if p.is_empty() { String::new() } else { format!("{} で、", vanish::point_text(&p)) };
                let what = part(key);
                return Ok(format!("成り立たない（偽）。{at}{what}の差（左 − 右）{half}が {}", crate::critical::num_text(v)));
            }
            Zero::Unknown => unknown = true,
        }
    }
    let shown = |v: &[String]| v.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ");
    let mut given = if constants.is_empty() { String::new() } else { format!("（{} は定数と読みました）", shown(&constants)) };
    if !general.is_empty() {
        given.push_str(&format!("（{} は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました）", shown(&general)));
    }
    let everywhere = if undefined.is_empty() { "どの点でも".to_string() } else { format!("{} の所で", undefined.iter().map(|d| format!("{d} ≠ 0")).collect::<Vec<_>>().join("、")) };
    let same = if vector { "成分がすべて等しい" } else if function { "両辺が等しい" } else { "係数の差がすべて 0" };
    Ok(if unknown {
        "真か偽か、この方法では決められません".into()
    } else if now {
        let place = if undefined.is_empty() { String::new() } else { format!("{everywhere}、") };
        format!("成り立つ（真）。スライダーの今の値で、{place}{same}{given}")
    } else {
        format!("成り立つ（真）。{everywhere}、{same}{given}")
    })
}

/// 係数が割っている式（座標の入ったもの。0 になる所では、形式が決まらない）
pub(crate) fn excluded(book: &Book, forms: [&Form; 2]) -> Vec<String> {
    forms.iter().flat_map(|f| f.terms.values()).filter_map(|c| book.term(c).ok()).for_each(|(t, a)| book.note_poles(&whole(book, &t, &a).unwrap_or(t)));
    // 0 にならないと分かる式（スライダーだけの式・正の数）は書かない
    let found = book.divisors();
    let moves = |t: &Term| {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        vars.iter().any(|v| book.coord(v).is_some())
    };
    let mut out: Vec<String> = Vec::new();
    for t in found.iter().filter(|t| moves(t)) {
        let text = crate::exact::plain::text(t).unwrap_or_else(|| words(&coefficient(t)));
        if !out.contains(&text) {
            out.push(text);
        }
    }
    out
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
