//! 行列値の微分形式の行（文書 39 の WF7）: 式 $A\wedge A$・$dA+A\wedge A$・定義 $\theta=g^{-1}\,dg$ と、等式の真偽。計算は [`crate::forms::matrix`]。
//!
//! 等式は、左右を別々に計算し、成分・座標の組ごとの係数の差が式のまま 0 になるときだけ真。値が 1 つの形式になる定義の行
//! （$\alpha=\operatorname{tr}(A)$）は、今までの形式の行と同じ図を出す

use super::forms::{basis, coefficient, excluded, latex, plain, simplified, words, Item};
use super::{Claim, Known, Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::forms::matrix::{answer, as_form, claimed, Answer, Mat, Reader, Val};
use crate::forms::{self, Book, Form};
use crate::scene::Scene;

/// これより長い成分の並びは、行の下に書かず、右下の式だけに出す
const WIDE: usize = 160;

/// 行列値の形式を決める行を引き受ける
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let name = claimed(line, known.lines, known.params)?;
    Some(Claim::new("行列値の微分形式", line, &[&name]))
}

/// 簡約した成分
struct Shown {
    plain: String,
    latex: String,
}

fn shown(book: &Book, m: &Mat) -> Result<Shown, String> {
    let cells: Vec<Vec<Item>> = m.cells.iter().map(|f| simplified(book, f)).collect::<Result<_, _>>()?;
    let rows = |by: &dyn Fn(&[Item]) -> String, cell: &str, row: &str| cells.chunks(m.cols).map(|r| r.iter().map(|c| by(c)).collect::<Vec<_>>().join(cell)).collect::<Vec<_>>().join(row);
    let zero = cells.iter().all(Vec::is_empty);
    Ok(Shown {
        plain: if zero { "O（すべての成分が 0）".into() } else { format!("({})", rows(&|c| plain(c, false), ", ", "; ")) },
        latex: format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", rows(&|c| latex(c, false), " & ", r"\\")),
    })
}

/// 単位行列の倍 `c I`（大きさが決まらない）は、2 次でも答えられないので断る
fn matrix(v: &Val) -> Result<&Mat, String> {
    match v {
        Val::Mat(m) => Ok(m),
        _ => Err("単位行列 I の大きさが決まりません（I_2 のように書いてください）".into()),
    }
}

/// 右下の式
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let book = Book::new(defs.views.lines(), params);
    let missing = |e: String| Some(Report::new(Outcome::NotFound(e)));
    let (name, v) = match answer(source.trim(), &Reader::new(&book, true)) {
        Ok(None) => return None,
        Ok(Some(Answer::Compare { .. })) => return missing("真偽は式の下に書きました".into()),
        Ok(Some(Answer::Value(name, v))) => (name, v),
        Err(e) => return missing(e),
    };
    if let Val::One(f) = &v {
        let text = as_form(f, &book).filter(|_| name.is_some());
        let shown = match text {
            Some(text) => return super::forms::report(&text, params),
            None => simplified(&book, f).map(|t| latex(&t, false)),
        };
        return match shown {
            Ok(s) => Some(found(s)),
            Err(e) => missing(e),
        };
    }
    match matrix(&v).and_then(|m| shown(&book, m)) {
        Ok(s) => Some(found(s.latex)),
        Err(e) => missing(e),
    }
}

fn found(latex: String) -> Report {
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec!["行列値の微分形式: (A∧B)_{ij} = Σ_k A_{ik}∧B_{kj}（積の順を保つ）"];
    rep
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let book = Book::new(lines.clone(), row.params);
    let reader = Reader::new(&book, true);
    let Some(a) = answer(row.source, &reader)? else { return Ok(Shaped::No) };
    forms::note_names(row.source, &lines, row.params);
    // g^{*} の注などは、行列の形式の行では当たらない。読み方は、ここで決めたものだけを書く
    reader.said.borrow().iter().for_each(|s| crate::expand::add_note(s));
    let kind = match a {
        Answer::Value(name, Val::One(f)) => {
            // α = tr(A): 1 つの形式の行と同じ図
            if let Some(text) = as_form(&f, &book).filter(|_| name.is_some()) {
                return super::forms::row(&Row { source: &text, ..*row });
            }
            format!("{} 次の微分形式 {}", f.degree, plain(&simplified(&book, &f)?, false))
        }
        Answer::Value(_, v) => {
            let m = matrix(&v)?;
            let s = shown(&book, m)?;
            let what = if m.degree == 0 { "関数".to_string() } else { format!("{} 次の微分形式", m.degree) };
            let cells = if s.plain.chars().count() > WIDE { "（成分は右下の式）".into() } else { format!(" {}", s.plain) };
            format!("{what}を成分に持つ {}×{} の行列{cells}{}", m.rows, m.cols, place(&book, &reader, &m.cells))
        }
        Answer::Compare { same, degrees: Some((a, b)), .. } => {
            let verdict = if same { "成り立たない（偽）" } else { "成り立つ（真）" };
            format!("{verdict}。左は {a} 次、右は {b} 次の形式です")
        }
        Answer::Compare { same, gap, sides, .. } => compared(&book, &reader, same, &gap, &sides, row.params)?,
    };
    Ok(Shaped::Scene(Scene::new(kind)))
}

/// 決まらない所を除く文「（x ≠ 0 の所で）」
fn place(book: &Book, reader: &Reader, cells: &[Form]) -> String {
    match holes(book, reader, cells) {
        v if v.is_empty() => String::new(),
        v => format!("（{} の所で）", v.join("、")),
    }
}

/// 係数の割る式と、逆行列の行列式（座標の入ったもの）
fn holes(book: &Book, reader: &Reader, cells: &[Form]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // 行列式で割った形の係数にして、同じ道で集める
    let guards = reader.guards.borrow().iter().map(|g| Form { terms: [(Vec::new(), format!("1/({g})"))].into(), ..Default::default() }).collect::<Vec<_>>();
    for f in cells.iter().chain(&guards) {
        for d in excluded(book, [f, f]) {
            let d = format!("{d} ≠ 0");
            if !out.contains(&d) {
                out.push(d);
            }
        }
    }
    out
}

/// 等式の答え
fn compared(book: &Book, reader: &Reader, same: bool, gap: &Mat, sides: &[Form], params: &Params) -> Result<String, String> {
    let mut constants: Vec<String> = sides.iter().flat_map(|f| f.terms.values()).flat_map(|c| book.constants(c)).collect();
    constants.sort();
    constants.dedup();
    let general = book.unknowns();
    let (mut unknown, mut now) = (false, false);
    let differs = |at: String, value: String, example: Option<String>| {
        let head = match (same, example) {
            (true, Some(f)) => return format!("一般には成り立たない。反例: {f} なら、{at}の差（左 − 右）が {value}"),
            (false, Some(f)) => return format!("真か偽かは、関数で変わります。{f} なら等しくなく、{at}の差（左 − 右）が {value}"),
            (true, None) => "成り立たない（偽）",
            (false, None) => "成り立つ（真）",
        };
        format!("{head}。{at}の差（左 − 右）が {value}")
    };
    for (k, f) in gap.cells.iter().enumerate() {
        for (key, text) in &f.terms {
            let Ok((t, assume)) = book.term(text) else {
                unknown = true;
                continue;
            };
            if crate::forms::normal::vanishes(&t) {
                continue;
            }
            let what = if key.is_empty() { "0 次の項".to_string() } else { format!("{} の係数", basis(key, "∧")) };
            let what = if gap.cells.len() > 1 { format!("{} 行 {} 列の {what}", k / gap.cols + 1, k % gap.cols + 1) } else { what };
            if !general.is_empty() && !vanish::simple(&t, &assume).is_zero() {
                let Some((functions, value)) = book.counterexample(&vanish::simple(&t, &assume)) else {
                    unknown = true;
                    continue;
                };
                let value = crate::exact::plain::text(&value).unwrap_or_else(|| words(&coefficient(&value)));
                return Ok(differs(what, value, Some(functions)));
            }
            match vanish::decide(&t, &assume, &[], params) {
                Zero::Always(at) => now |= at,
                Zero::Never(p, v) => {
                    let at = if p.is_empty() { String::new() } else { format!("{} で、", vanish::point_text(&p)) };
                    return Ok(differs(format!("{at}{what}"), crate::critical::num_text(v), None));
                }
                Zero::Unknown => unknown = true,
            }
        }
    }
    if unknown {
        return Ok("真か偽か、この方法では決められません".into());
    }
    let names = |v: &[String]| v.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ");
    let mut given = if constants.is_empty() { String::new() } else { format!("（{} は定数と読みました）", names(&constants)) };
    if !general.is_empty() {
        given.push_str(&format!("（{} は、どんななめらかな関数でも。偏微分の順は入れ替えてよいとしました）", names(&general)));
    }
    let holes = holes(book, reader, sides);
    let place = if holes.is_empty() { "どの点でも".to_string() } else { format!("{} の所で", holes.join("、")) };
    let verdict = if same { "成り立つ（真）" } else { "成り立たない（偽）。左右は等しい" };
    let when = if now { "スライダーの今の値で、" } else { "" };
    Ok(format!("{verdict}。{when}{place}、係数の差がすべて 0{given}"))
}
