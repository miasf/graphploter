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
use crate::forms::{self, engine_text, Book, Coord, Form};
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
        let t = Book::readable(&vanish::simple(&t, &a));
        if !t.is_zero() {
            out.push((key.clone(), t));
        }
    }
    Ok(out)
}

pub(super) fn basis(key: &[Coord], wedge: &str) -> String {
    key.iter().map(|k| format!("d{}", crate::expand::screen_name(&k.name()))).collect::<Vec<_>>().join(wedge)
}

fn basis_latex(key: &[Coord], tensor: bool) -> String {
    key.iter().map(|k| format!("d{}", crate::exact::boolean::name_latex(&k.name()))).collect::<Vec<_>>().join(if tensor { r"\otimes " } else { r"\wedge " })
}

/// 項の並び。`coef` は係数の文（頭の − はそのまま符号に）、`gap` は係数と dx の間
fn joined(terms: &[Item], coef: impl Fn(&Term) -> String, base: impl Fn(&[Coord]) -> String, gap: &str, minus: char, wide: bool) -> String {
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
pub(super) fn coefficient(t: &Term) -> String {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    let mut t = t.clone();
    for v in vars {
        let shown = crate::exact::boolean::name_latex(&v);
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
pub(crate) fn plain(terms: &[Item], tensor: bool) -> String {
    joined(terms, |t| crate::exact::plain::text(&lettered(t)).unwrap_or_else(|| words(&coefficient(t))), |k| basis(k, sign(tensor)), " ", '−', true)
}

/// 番号つきの文字 x5 を、画面の書き方 x_5 に
fn lettered(t: &Term) -> Term {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    vars.into_iter().fold(t.clone(), |t, v| match crate::expand::screen_name(&v) {
        s if s != v && s.contains('_') => crate::exact::diff::subst_checked(&t, &v, &Term::Sym(s)).unwrap_or(t),
        _ => t,
    })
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
    if !forms::owns(source, &lines, params) {
        return None;
    }
    let book = Book::new(lines, params);
    if book.equation(source).is_some() || unequal(&book, source).is_some() {
        return Some(Report::new(Outcome::NotFound("真偽は式の下に書きました".into())));
    }
    let text = forms::definition(source, &book).map_or(source, |d| d.1);
    let terms = match book.read(text).and_then(|f| Ok((simplified(&book, &f)?, f.tensor))) {
        Ok(t) => t,
        Err(e) => return Some(Report::new(Outcome::NotFound(e))),
    };
    let shown = latex(&terms.0, terms.1);
    let mut rep = Report::new(Outcome::Found(Term::Sym(shown.clone())));
    rep.input_latex = shown.clone();
    rep.latex = shown;
    rep.rules = vec!["微分形式: dx∧dx = 0・dy∧dx = −dx∧dy と、係数の偏微分"];
    Some(rep)
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if let Some(kind) = Book::new(lines.clone(), row.params).dual_basis(row.source) {
        return Ok(Shaped::Scene(Scene::new(kind)));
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
    // α∧dα の行: α = 0 の平面に接する曲面があるか（文書 39 の WF7）
    if let Some(told) = book.tangent_surface(row.source, row.params) {
        crate::expand::add_note(&told);
    }
    if let Some((l, r)) = unequal(&book, row.source) {
        return different(&book, &l, &r, row.params).map(|k| Shaped::Scene(Scene::new(k)));
    }
    if let Some((l, r)) = book.equation(row.source) {
        return equation(&book, &l, &r, row.params).map(|k| Shaped::Scene(Scene::new(k)));
    }
    let text = forms::definition(row.source, &book).map_or(row.source, |d| d.1);
    let f = book.read(text)?;
    let terms = simplified(&book, &f)?;
    let kind = described(&f, &terms);
    let key = |axes: &[usize]| axes.iter().map(|k| Coord::named(["x", "y", "z"][*k])).collect::<Vec<_>>();
    let space = terms.iter().any(|(k, _)| k.contains(&key(&[2])[0])) || terms.iter().any(|(_, t)| crate::exact::solve::contains(t, "z"));
    let known = |t: &Term| {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        vars.iter().all(|v| row.params.contains_key(v) || matches!(v.as_str(), "x" | "y" | "z"))
    };
    let drawable = !terms.is_empty() && !f.tensor && terms.iter().all(|(k, t)| k.len() == f.degree && k.iter().all(|k| k.axis().is_some()) && known(t));
    if !drawable {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let get = |axes: &[usize], sign: &str| terms.iter().find(|t| t.0 == key(axes)).map_or("0".to_string(), |t| format!("{sign}({})", engine_text(&t.1).unwrap_or_else(|| to_engine(&t.1))));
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
        (0, _) if moves => {
            note("図は、この関数の値");
            Shaped::Rewrite(format!("{}={}", if space { "w" } else { "z" }, get(&[], "")))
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
    let said = equation(book, l, r, params)?;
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
fn equation(book: &Book, l: &str, r: &str, params: &Params) -> Result<String, String> {
    let (a, b) = (book.read(l)?, book.read(r)?);
    let empty = |f: &Form| f.terms.values().map(|c| book.term(c).map(|(t, a)| vanish::simple(&t, &a).is_zero())).collect::<Result<Vec<_>, _>>().map(|v| v.iter().all(|z| *z));
    if a.degree != b.degree && !a.mixed && !b.mixed && !empty(&a)? && !empty(&b)? {
        return Ok(format!("成り立たない（偽）。左は {} 次、右は {} 次の形式です", a.degree, b.degree));
    }
    let undefined = [&a, &b].map(|f| excluded(book, f)).concat();
    let mut constants: Vec<String> = [&a, &b].iter().flat_map(|f| f.terms.values()).flat_map(|c| book.constants(c)).collect();
    constants.sort();
    constants.dedup();
    let general = book.unknowns();
    let diff = a.minus(b)?;
    let (mut unknown, mut now) = (false, false);
    for (key, text) in &diff.terms {
        let (t, assume) = match book.term(text) {
            Ok(t) => t,
            Err(_) => {
                unknown = true;
                continue;
            }
        };
        if !general.is_empty() && !vanish::simple(&t, &assume).is_zero() {
            let Some((functions, gap)) = book.counterexample(&vanish::simple(&t, &assume)) else {
                unknown = true;
                continue;
            };
            let what = if key.is_empty() { "0 次の項".to_string() } else { format!("{} の係数", basis(key, sign(diff.tensor))) };
            let gap = crate::exact::plain::text(&gap).unwrap_or_else(|| words(&coefficient(&gap)));
            return Ok(format!("一般には成り立たない。反例: {functions} なら、{what}の差（左 − 右）が {gap}"));
        }
        match vanish::decide(&t, &assume, &[], params) {
            Zero::Always(at) => now |= at,
            Zero::Never(p, v) => {
                let at = if p.is_empty() { String::new() } else { format!("{} で、", vanish::point_text(&p)) };
                let what = if key.is_empty() { "0 次の項".to_string() } else { format!("{} の係数", basis(key, sign(diff.tensor))) };
                return Ok(format!("成り立たない（偽）。{at}{what}の差（左 − 右）が {}", crate::critical::num_text(v)));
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
    Ok(if unknown {
        "真か偽か、この方法では決められません".into()
    } else if now {
        let place = if undefined.is_empty() { String::new() } else { format!("{everywhere}、") };
        format!("成り立つ（真）。スライダーの今の値で、{place}係数の差が全部 0{given}")
    } else {
        format!("成り立つ（真）。{everywhere}、係数の差が全部 0{given}")
    })
}

/// 係数が割っている式（座標の入ったもの。0 になる所では、形式が決まらない）
pub(crate) fn excluded(book: &Book, f: &Form) -> Vec<String> {
    fn walk(t: &Term, out: &mut Vec<Term>) {
        match t {
            Term::Pow(b, e) => {
                if e.as_rat().is_some_and(|q| crate::exact::num::sign(q) < 0) && !out.contains(b) {
                    out.push((**b).clone());
                }
                walk(b, out);
                walk(e, out);
            }
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|t| walk(t, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    f.terms.values().filter_map(|c| book.term(c).ok()).for_each(|(t, _)| walk(&t, &mut found));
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
