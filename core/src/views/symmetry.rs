//! 対称性での分け方の行。
//!
//! | 行 | 中身 |
//! |---|---|
//! | $\operatorname{parts}(T)$ | [`parts`]: 行列を、跡・交代・跡の無い対称に分ける。番号 3 つの $T_{ijk}$ は、全対称・全交代・残り |
//! | $\operatorname{pauli}(A)$・$A=\sum_Pc_PP,\ c_P=2^{-n}\operatorname{tr}(P^*A)$ | [`pauli`]: $I,X,Y,Z$ のテンソル積の和 |
//! | $\operatorname{powersum}(6x^2y)$ | [`powers`]: 斉次多項式を、1 次式の累乗の和で |
//! | $\dim\operatorname{Sym}^k(\mathbb R^n)$ | $\binom{n+k-1}k$ に直す（全交代 $\dim\Lambda^k$ は外積代数の行） |
//! | $A^n$・$A^n=\lambda^nI+n\lambda^{n-1}N$（$n$ は決めていない文字） | [`shear`]: 伸びとせん断。等式は数学的帰納法で |
//!
//! どれも答えは厳密な式（[`Term`]）で、描くのは今の値。和の式を書いた行の真偽は、今までの行列・多項式の等式の道がそのまま答える

use super::table::{board, Paint, Place};
use super::{head, Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::exact::{Outcome, Report};
use crate::scene::{Arrow, Label, Role, Scene};

mod parts;
mod pauli;
mod powers;
pub(crate) mod shear;

/// ほかの段より先に、行の文を読める形に: パウリの和の定義・括弧の無い引数（[`pauli::open`]）・$\dim\operatorname{Sym}^k(\mathbb R^n)$
pub(crate) fn open(line: &str) -> Option<String> {
    pauli::open(line).or_else(|| symmetric_dimension(line))
}

/// $\dim\operatorname{Sym}^k(\mathbb R^n)=\binom{n+k-1}k$（変数 $n$ 個の、次数 $k$ の単項式の数）
fn symmetric_dimension(line: &str) -> Option<String> {
    let at = line.find("@dim {Sym}")?;
    let power = line[at + "@dim {Sym}".len()..].trim_start().strip_prefix('^')?;
    let end = super::set_of_sets::matching(power)?;
    let (k, rest) = (&power[1..end], power[end + 1..].trim_start());
    let close = super::set_of_sets::matching(rest)?;
    let inner = rest[1..close].trim().strip_prefix(['ℝ', 'ℂ', 'ℚ'])?.strip_prefix("^(")?.strip_suffix(')')?;
    let tail = &rest[close + 1..];
    let next = format!("{} nCr(({inner})+({k})-1,{k}) {tail}", &line[..at]);
    Some(symmetric_dimension(&next).unwrap_or(next))
}

/// 命令の名前
const WORDS: [&str; 3] = ["parts", "pauli", "powersum"];

/// 答え
#[derive(Default)]
struct Answer {
    kind: String,
    notes: Vec<String>,
    latex: Option<String>,
    boards: Vec<Board>,
    /// ブロッホ球の矢印（$I$ の係数を除いた 3 つの係数）
    arrow: Option<[f64; 3]>,
}

/// 値の升目 1 枚（上の行から）と、左上の升の位置
struct Board {
    title: String,
    rows: usize,
    cols: usize,
    cells: Vec<Option<Term>>,
    /// 升の位置（右・下）
    at: (usize, usize),
}

/// 行の引数 1 つの厳密な値（スライダーは文字のまま）
fn exact(text: &str, params: &Params) -> Result<Term, String> {
    vanish::term_with(text, params, &[]).map(|x| x.0)
}

fn answer(source: &str, params: &Params) -> Option<Result<Answer, String>> {
    let h = head(source).filter(|h| WORDS.contains(&h.name.as_str()))?;
    if crate::expand::is_defined(&h.name) || params.contains_key(&h.name) {
        return None;
    }
    let args: Vec<String> = h.args?.into_iter().map(|a| a.text.trim().to_string()).filter(|a| !a.is_empty()).collect();
    super::note_sliders(source, params);
    Some(match (h.name.as_str(), args.as_slice()) {
        ("parts", [t]) => parts::answer(t, params),
        ("pauli", [a]) => pauli::answer(a, None, params),
        ("pauli", [a, c]) => pauli::answer(a, Some(c), params),
        ("powersum", [f]) => powers::answer(f, params),
        ("powersum", _) => Err("powersum(f) の引数は、斉次多項式 1 つです（例 powersum(6x^2y)）".into()),
        (n, _) => Err(format!("{n}(A) の引数は、行列 1 つです")),
    })
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(a) = answer(row.source, row.params) else { return Ok(Shaped::No) };
    let a = a?;
    crate::expand::set_kind(a.kind.clone());
    let mut out = Scene::new(a.kind);
    a.notes.into_iter().for_each(|n| out.note(n));
    if row.draw {
        draw(row, &a.boards, &mut out);
        if let Some(v) = a.arrow {
            out.arrows.push(Arrow { from: row.place(&[0.0; 3]), to: row.place(&v), role: Role::Main, tone: 0, tag: String::new() });
            out.note("図の矢印は (X の係数, Y の係数, Z の係数)");
        }
    }
    Ok(Shaped::Scene(out))
}

/// 括弧の累乗のある多項式の等式（$6x^2y=(x+y)^3-(x-y)^3-2y^3$）が恒等式なら、そう注に書く。描くのは今までの道
pub fn identity(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !s.contains(")^(") || s.matches('=').count() != 1 || s.contains(['<', '>', '@', '{', '⦃', '⟦', ',', '∈', '_', '/', '∣', '!']) && !s.contains("((1)/(") {
        return Ok(Shaped::No);
    }
    let (Some((l, r)), Some(scan)) = (s.split_once('='), crate::generic::Scan::new(s)) else { return Ok(Shaped::No) };
    let names = scan.names();
    // 変数は座標の x, y, z だけ。ほかはスライダー
    let plane = |v: &String| matches!(v.as_str(), "x" | "y" | "z");
    let known = names.iter().all(|v| plane(v) || row.params.contains_key(v));
    let powers = (0..scan.len_tokens()).all(|k| !matches!(scan.tok(k), Some(crate::parser::Tok::Func(_) | crate::parser::Tok::Const(_) | crate::parser::Tok::Op(_))));
    if !known || !powers || !names.iter().any(plane) {
        return Ok(Shaped::No);
    }
    let read = |t: &str| vanish::term_with(t, row.params, &[]).ok().map(|x| x.0);
    let (Some(a), Some(b)) = (read(l), read(r)) else { return Ok(Shaped::No) };
    if tidy(crate::exact::term::sub(a, b)).is_zero() {
        let list: Vec<&str> = names.iter().filter(|v| plane(v)).map(String::as_str).collect();
        crate::expand::add_note(&format!("両辺を展開すると同じ式なので、どの {} でも成り立つ（真。恒等式）", list.join(", ")));
    }
    Ok(Shaped::No)
}

/// スライダーの今の値での、実数の値
fn now(t: &Term, params: &Params) -> Option<f64> {
    let t = vanish::at_sliders(t, params).filter(Term::is_number)?;
    if crate::exact::term::has_i(&t) {
        return None;
    }
    crate::exact::ball::eval(&t, 80).ok().map(|b| b.to_f64().0).filter(|v| v.is_finite())
}

/// 升目を並べて描く。色は全部の升に共通の目盛り
fn draw(row: &Row, boards: &[Board], out: &mut Scene) {
    let (Some(w), Some(h)) = (boards.iter().map(|b| b.at.0 + b.cols).max(), boards.iter().map(|b| b.at.1 + b.rows).max()) else { return };
    let mut values = vec![f64::NAN; w * h];
    let mut texts = vec![String::new(); w * h];
    let mut rounded = boards.iter().flat_map(|b| &b.cells).flatten().any(|c| !c.is_number());
    for b in boards {
        for (k, c) in b.cells.iter().enumerate() {
            let (x, y) = (b.at.0 + k % b.cols, b.at.1 + k / b.cols);
            // 升は下の行から
            let p = (h - 1 - y) * w + x;
            let shown = c.as_ref().and_then(|c| vanish::at_sliders(c, row.params));
            values[p] = shown.as_ref().and_then(|c| now(c, row.params)).unwrap_or(f64::NAN);
            // 升に入る短い式（3/2 など）はそのまま、長ければ小数で
            let text = shown.map_or(String::new(), |c| crate::textbook::hypercomplex::coefficient(&c));
            texts[p] = if text.chars().count() > 5 && values[p].is_finite() {
                rounded = true;
                crate::limit::number_text((values[p] * 100.0).round() / 100.0 + 0.0)
            } else {
                text
            };
        }
        out.labels.push(Label { at: [b.at.0 as f64 + b.cols as f64 / 2.0, 0.45 - b.at.1 as f64, 0.0], text: b.title.clone(), role: Role::Main });
    }
    if rounded {
        out.note("升の数は、長い式なら小数第 2 位までに丸めた値");
    }
    let place = Place { index: None, corner: [0.5, 0.5 - h as f64], ..Place::matrix([0, 0], h, w) };
    let most = values.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    out.cells = Some(board(&values, &place, &Paint::Value, texts, true));
    if most > 0.0 {
        out.cell_style.range = Some((-most, most));
    }
}

/// 右下の式を、ほかの文で計算する行（固有値が 2 つ以上の $A^n$ は `matpow(A)`）
pub(crate) fn reworded(source: &str, params: &Params) -> Option<String> {
    shear::report(source, params)?.err()
}

/// 右下の式
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    if let Some(Ok(latex)) = shear::report(source, params) {
        return Some(match latex {
            Some(l) => found(l, "二項定理（I と N は交換する）"),
            None => Report::new(Outcome::NotFound("答えは式の下に書きました".into())),
        });
    }
    if !WORDS.iter().any(|w| source.trim_start().strip_prefix('{').is_some_and(|s| s.starts_with(w))) {
        return None;
    }
    let latex = match answer(source, params)? {
        Ok(Answer { latex: Some(l), .. }) => l,
        Ok(_) => return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into()))),
        Err(e) => return Some(Report::new(Outcome::NotFound(e))),
    };
    Some(found(latex, "対称性での分け方"))
}

fn found(latex: String, rule: &'static str) -> Report {
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec![rule];
    rep
}

/// 係数つきの項をつないだ式（`(係数, 項)`。`latex` が偽なら画面の文）
fn joined(list: &[(Term, String)], latex: bool) -> String {
    let mut out = String::new();
    for (c, name) in list {
        let s = if latex { crate::exact::latex::to_latex(c, &crate::exact::latex::Style { decimal: false, input: false }) } else { crate::textbook::hypercomplex::coefficient(c) };
        let sum = matches!(c, Term::Add(_));
        let (negative, size) = match s.strip_prefix(['−', '-']).filter(|_| !sum) {
            Some(r) => (true, r.trim().to_string()),
            None => (false, s),
        };
        out += match (out.is_empty(), negative, latex) {
            (true, true, true) => "-",
            (true, true, false) => "−",
            (true, false, _) => "",
            (false, true, true) => "-",
            (false, true, false) => " − ",
            (false, false, true) => "+",
            (false, false, false) => " + ",
        };
        out += &match size.as_str() {
            "1" => name.clone(),
            s if sum && latex => format!("\\left({s}\\right){name}"),
            s if sum || !latex && s.contains([' ', '/']) => format!("({s}){name}"),
            s => format!("{s}{name}"),
        };
    }
    if out.is_empty() { "0".into() } else { out }
}

fn tidy(t: Term) -> Term {
    let t = crate::exact::commands::expand(&t);
    if vanish::vanishes(&t) { Term::zero() } else { t }
}
