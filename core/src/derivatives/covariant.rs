//! 共変微分と、その土台: 計量から決まる接続（レヴィ–チヴィタ接続）の $\Gamma^k_{ij}$・$\nabla_XY$・$\nabla_iV^j$・$\frac{D}{dt}\dot\gamma$ と、
//! ベクトル場を関数に掛ける $Xf=X(f)$・$(X\cdot\nabla)Y$・ヤコビ行列 $DY(p)[v]$・流れの引き戻しの極限 $\lim_{t\to0}\frac{\varphi_t^*\omega-\omega}t$。
//!
//! どれも、座標の並び（[`Chart`]）の上の成分の表（[`Val`]）にして計算する。式の形は見ず、行の中の記号を 1 つずつ成分の計算に替えるので、
//! 定義の成分の式と、記号の形が同じ答えになる。
//!
//! - 座標と計量は [`crate::forms`] の計量（`g=…`・`ds^2=…`・無ければ、座標の文字から決まる標準の計量）。
//!   $\Gamma^k_{ij}=\frac12\sum_lg^{kl}(\partial_ig_{jl}+\partial_jg_{il}-\partial_lg_{ij})$
//! - 添字の式 $\nabla_iV^j=\partial_iV^j+\Gamma^j_{ik}V^k$: 決まっていない番号の文字は、全部の番号について確かめる。1 つの項に 2 度出る文字は、
//!   和を取る（アインシュタインの規約。[`Eval::counted`]）。計量の行が無く、$g_{ij}$ と $\Gamma$ だけの式は、成分の決まっていない計量で確かめる
//! - 等式は、成分の差が恒等的に 0 か（[`super::calc::Calc::decide`]）。示せなければ「決められません」
//! - 受ける行は [`claims`] の印があるものだけ。読めなければ、今までの道に任せる

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::calc::{components, Calc, Verdict};
use super::{answer, formula, function, taken, with_definitions, Answer};
use crate::exact::term::{add, div, mul, neg, pow, sub, Term};
use crate::expand::screen_name;
use crate::forms::Book;
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::{unwritten, written};

mod changes;
mod curvature;
pub(super) mod curves;
mod lists;
mod names;
pub(crate) mod places;
pub(super) mod spelling;
pub(super) mod tidy;

type R<T> = Result<T, String>;

/// 成分の表。`up` は添字ごとに、上付き（ベクトルの側）か。成分は、添字を左から並べた順
#[derive(Clone, Debug)]
struct Val {
    up: Vec<bool>,
    c: Vec<Term>,
}

impl Val {
    fn scalar(t: Term) -> Val {
        Val { up: Vec::new(), c: vec![t] }
    }

    fn vector(c: Vec<Term>) -> Val {
        Val { up: vec![true], c }
    }

    fn is_scalar(&self) -> bool {
        self.up.is_empty()
    }

    fn zero(&self) -> bool {
        self.c.iter().all(Term::is_zero)
    }

    fn map(&self, f: impl Fn(&Term) -> R<Term>) -> R<Val> {
        Ok(Val { up: self.up.clone(), c: self.c.iter().map(f).collect::<R<_>>()? })
    }
}

/// 座標の並びと、計量・接続
struct Chart {
    names: Vec<String>,
    /// $g_{ij}$・$g^{ij}$
    metric: Vec<Vec<Term>>,
    inverse: Vec<Vec<Term>>,
    /// どの計量か（行の下に書く文）
    label: String,
    /// $\sqrt{|\det g|}$ と、正とした式（行に $\det g$・$|g|$ があるときだけ）
    root: Option<(Term, Vec<String>)>,
    /// $\Gamma^k_{ij}$（`[k][i][j]`）
    gamma: std::cell::OnceCell<Vec<Vec<Vec<Term>>>>,
    /// $R^k{}_{lij}$
    riemann: std::cell::OnceCell<Val>,
}

/// 名前と、後ろに付いた番号 `g22`
fn split(v: &str) -> (&str, &str) {
    v.split_at(v.trim_end_matches(|c: char| c.is_ascii_digit()).len())
}

impl Chart {
    fn n(&self) -> usize {
        self.names.len()
    }

    fn listed(&self) -> String {
        self.names.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ")
    }
}

/// 値がベクトルの関数 $X(x,y)=(\dots)$・$c(t)=(\dots)$: 引数の数と成分の数
fn vector_function(sheet: &Sheet, name: &str) -> Option<(Vec<String>, usize)> {
    let (args, right) = function(sheet, name)?;
    let s = Scan::new(&right)?;
    let last = s.len_tokens().checked_sub(1)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last)).then_some(())?;
    let n = s.arguments(0, last).len();
    // 1 つだけの成分 X(x)=(x²) は、大文字の名前のときだけベクトル場
    (n > 1 || args.len() == 1 && name.chars().next().is_some_and(char::is_uppercase)).then_some((args, n))
}

/// ベクトル場（引数と成分の数が同じ）
fn is_field(sheet: &Sheet, name: &str) -> bool {
    vector_function(sheet, name).is_some_and(|(a, n)| a.len() == n)
}

/// 決まったベクトル $a=(2,3)$ の成分の文
fn constant_vector(sheet: &Sheet, name: &str) -> Option<Vec<String>> {
    sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let s = Scan::new(r.trim()).filter(|_| unwritten(h.trim()) == name)?;
        let last = s.len_tokens().checked_sub(1)?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last)).then(|| s.arguments(0, last)).filter(|v| v.len() > 1)
    })
}

/// 数の関数
fn is_scalar_function(sheet: &Sheet, name: &str) -> bool {
    function(sheet, name).is_some() && vector_function(sheet, name).is_none()
}

/// 写像の族 $\varphi_t(x,y)=(\dots)$: 族の文字・引数・成分の文
fn family(sheet: &Sheet, name: &str) -> Option<(String, Vec<String>, Vec<String>)> {
    sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let s = Scan::new(h)?;
        (matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && s.tok(1) == Some(&Tok::Sub)).then_some(())?;
        // もう番号つきの定義に直してある行
        if let Some(row) = crate::textbook::index_rows::Row::parse(l) {
            let b = Scan::new(row.body.trim())?;
            let e = b.len_tokens().checked_sub(1)?;
            let [t] = &row.letters[..] else { return None };
            return (!row.params.is_empty() && b.tok(0) == Some(&Tok::LParen) && b.close(0) == Some(e)).then(|| (t.clone(), row.params.iter().map(|a| unwritten(a)).collect(), b.arguments(0, e)));
        }
        let end = s.close(2)?;
        let last = (s.tok(end + 1) == Some(&Tok::LParen)).then(|| s.close(end + 1))??;
        (last + 1 == s.len_tokens() && end == 4).then_some(())?;
        let Tok::Var(t) = s.tok(3)? else { return None };
        let args = s.arguments(end + 1, last).iter().map(|a| unwritten(a)).collect();
        let b = Scan::new(r.trim())?;
        let e = b.len_tokens().checked_sub(1)?;
        (b.tok(0) == Some(&Tok::LParen) && b.close(0) == Some(e)).then(|| (t.clone(), args, b.arguments(0, e)))
    })
}

fn is_op(s: &Scan, k: usize, name: &str) -> bool {
    matches!(s.tok(k), Some(Tok::Op(o)) if o == name)
}

/// 番号 1 つの付いた $\nabla_i$・$\nabla^i$ の、番号が上か（`∇^i` は、後ろ向きの差分 `@backdiff(i)` と同じ字で届く）
fn slanted_nabla(s: &Scan, k: usize) -> Option<bool> {
    let up = is_op(s, k, "backdiff");
    ((up || is_op(s, k, "bdiff")) && s.close(k + 1) == Some(k + 3)).then_some(up)
}

fn var(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

/// $D_X$・$D_{X}$ の X（ベクトル場の名前）と、終わりの次の字句
fn slanted(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let v = var(s, k)?;
    if let Some(x) = v.strip_prefix("D_").filter(|x| is_field(sheet, x) && !taken(sheet, v)) {
        return Some((x.into(), k + 1));
    }
    (v == "D" && !taken(sheet, "D") && s.tok(k + 1) == Some(&Tok::Sub) && s.close(k + 2) == Some(k + 4)).then_some(())?;
    let x = var(s, k + 3).filter(|x| is_field(sheet, x))?;
    Some((x.into(), k + 5))
}

/// $\Gamma$ の字句か（自分で決めた名前なら違う）
fn christoffel<'a>(s: &'a Scan, k: usize, sheet: &Sheet) -> Option<&'a str> {
    let digits = var(s, k)?.strip_prefix("Gamma")?;
    (digits.bytes().all(|b| b.is_ascii_digit()) && !own_name(sheet, "Gamma")).then_some(digits)
}

/// 名前 `name`（Γ・R）を、利用者が別のものに決めているか。添字が 2 つ以上の `Γ_(1,22)=-r` は、決める行でなく主張
fn own_name(sheet: &Sheet, name: &str) -> bool {
    if name == "R" {
        return curvature::own(sheet, name);
    }
    sheet.params.contains_key(name) || sheet.lines.iter().any(|l| {
        super::decides(l, name) && Scan::new(l.split('=').next().unwrap_or_default()).is_none_or(|h| h.tok(1) != Some(&Tok::Sub) || slots(&h, 1, "").len() < 2)
    })
}

/// 計量の行があるときの、添字 2 つの $g_{ij}$・$R_{ij}$ と、添字 4 つの $R^k{}_{lij}$
fn indexed_tensor(s: &Scan, k: usize, sheet: &Sheet) -> bool {
    let Some((v, digits)) = var(s, k).map(split) else { return false };
    if !matches!(v, "g" | "R" | "Ric" | "Riem") || digits.is_empty() && !matches!(s.tok(k + 1), Some(Tok::Sub | Tok::Caret)) || !has_metric(sheet) {
        return false;
    }
    // スライダー g_12・R_12 があれば、それ
    if !digits.is_empty() && var(s, k).is_some_and(|v| sheet.params.contains_key(v)) {
        return false;
    }
    match (v, placed(s, k).0.len()) {
        ("g", 2) => true,
        ("R", 2 | 4) | ("Ric", 2) | ("Riem", 4) => !curvature::own(sheet, v),
        _ => false,
    }
}

/// 上と下の添字、か、下の添字だけ `(1,22)` のある $\Gamma$
fn indexed_gamma(s: &Scan, k: usize, sheet: &Sheet) -> bool {
    christoffel(s, k, sheet).is_some_and(|d| {
        let slots = slots(s, k + 1, d);
        slots.iter().any(|x| x.1) && slots.iter().any(|x| !x.1) || slots.len() == 3
    })
}

/// 名前の後ろの添字 `_(ij)^(k)` を並べたもの（文字か数字・上付きか）。`digits` は、名前に付いた番号 `Gamma22`
/// 番号の数の決まった名前 g・R・Ric の後ろの添字と、次の字句。番号が足りていれば、後ろの `^(2)` は累乗
fn placed(s: &Scan, k: usize) -> (Vec<(String, bool)>, usize) {
    let (base, digits) = var(s, k).map(split).unwrap_or_default();
    let full = |n: usize| match changes::plain_name(base).unwrap_or(base) {
        "g" | "Ric" => n == 2,
        "Riem" => n == 4,
        "R" => n == 4 || n == 2,
        _ => false,
    };
    let whole = slots_to(s, k + 1, digits);
    let first = whole.0.iter().take_while(|x| x.1 == whole.0[0].1).count();
    // R_{12}^{34} のように、合わせて 4 つなら全部が添字
    if whole.0.len() == first || !full(first) || base.ends_with('R') && whole.0.len() == 4 {
        return whole;
    }
    let end = if digits.len() == first { k + 1 } else { s.close(k + 2).map_or(k + 1, |e| e + 1) };
    (whole.0[..first].to_vec(), end)
}

fn slots(s: &Scan, k: usize, digits: &str) -> Vec<(String, bool)> {
    slots_to(s, k, digits).0
}

fn slots_to(s: &Scan, mut k: usize, digits: &str) -> (Vec<(String, bool)>, usize) {
    let mut out: Vec<(String, bool)> = digits.chars().map(|c| (c.to_string(), false)).collect();
    loop {
        let up = match s.tok(k) {
            Some(Tok::Caret) => true,
            Some(Tok::Sub) => false,
            _ => break,
        };
        if s.tok(k + 1) != Some(&Tok::LParen) || out.iter().any(|x| x.1 == up) {
            break;
        }
        let Some(end) = s.close(k + 1) else { break };
        // l i j の li（対数積分）のように、続けた文字が関数の名前と同じ字になることがある
        let names = |j: usize| match s.tok(j) {
            Some(Tok::Func(_)) if s.tok(j + 1) != Some(&Tok::LParen) => Some(s.chars(s.start(j), s.end(j)).chars().map(|c| c.to_string()).collect()),
            _ => label(s, j).map(|l| vec![l]),
        };
        let Some(labels) = (k + 2..end).filter(|j| s.tok(*j) != Some(&Tok::Comma)).map(names).collect::<Option<Vec<Vec<String>>>>() else { break };
        let mut labels: Vec<String> = labels.concat();
        // 22 は、番号 2 つ
        labels = labels.into_iter().flat_map(|l| if l.bytes().all(|b| b.is_ascii_digit()) { l.chars().map(|c| c.to_string()).collect() } else { vec![l] }).collect();
        if labels.is_empty() {
            break;
        }
        out.extend(labels.into_iter().map(|l| (l, up)));
        k = end + 1;
    }
    (out, k)
}

/// 番号に使う文字か（座標の文字 t, x, y, … と、引き戻しの ∗ は違う）
fn number_letter(l: &str) -> bool {
    let greek = ["alpha", "beta", "gamma", "delta", "kappa", "lambda", "mu", "nu", "rho", "sigma", "tau"];
    greek.contains(&l) || l.len() == 1 && l.bytes().all(|b| b.is_ascii_lowercase()) && !matches!(l, "t" | "x" | "y" | "z" | "u" | "v" | "w")
}

fn label(s: &Scan, k: usize) -> Option<String> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v.clone()),
        Tok::Const(Constant::I) => Some("i".into()),
        Tok::Num(n) if n.fract() == 0.0 && *n > 0.0 => Some(format!("{n}")),
        _ => None,
    }
}

/// 名前を決める行 `名前(…)=…` か（同じ名前を、ほかの行が決めていれば、主張）
fn defines(line: &str, sheet: &Sheet) -> bool {
    let Some((head, _)) = super::definition(line, sheet) else { return false };
    let Some(s) = Scan::new(head) else { return true };
    let Some(name) = var(&s, 0) else { return true };
    if (s.len_tokens() > 1 || !split(name).1.is_empty()) && (christoffel(&s, 0, sheet).is_some() || indexed_tensor(&s, 0, sheet)) {
        return false;
    }
    // R=-2・Ric=-g は、計量の行から決まる曲率の主張。V_(i)=g_(ij)V^(j) も、V を決めた行があれば主張
    if name == "g" && has_metric(sheet) && curvature::on_fields(&s, 0, sheet) {
        return false;
    }
    if (s.len_tokens() == 1 || curvature::on_fields(&s, 0, sheet)) && curvature::curved(sheet, name).is_some() || names::known(sheet, name) && !slots(&s, 1, split(name).1).is_empty() || names::formal(sheet, split(name).0) && s.len_tokens() > 1 || changes::plain_name(name).is_some() && changes::wanted(&s) && s.len_tokens() > 1 {
        return false;
    }
    // Z(x,y)=∇_XY は、Z(1,2)=(−4,−3) という行があっても定義。X(h)=−y（h は決めた関数）は主張
    if let Some((_, args)) = crate::parser::definition_head(&format!("{head}=0")) {
        let first = sheet.lines.iter().find(|l| l.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|h| h.0 == name));
        if first.is_some_and(|l| l.trim() == line.trim()) && !args.iter().any(|a| function(sheet, a).is_some()) {
            return true;
        }
    }
    let same = |l: &&String| l.trim() != line.trim() && Scan::new(l.split('=').next().unwrap_or_default()).is_some_and(|h| var(&h, 0) == Some(name) && l.contains('='));
    !(s.len_tokens() > 1 && sheet.lines.iter().any(|l| same(&l)))
}

/// 名前 1 つの左辺 `K=…`・`Ric=…` の行が、計量の行から決まる曲率の主張か
pub(super) fn asserts(line: &str, sheet: &Sheet) -> bool {
    line.split_once('=').is_some_and(|(h, _)| matches!(h.trim(), "R" | "K" | "{Ric}" | "{Riem}") && curvature::curved(sheet, &unwritten(h.trim())).is_some())
}

/// この段の記号のある文か
fn claims(text: &str, sheet: &Sheet) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    let n = s.len_tokens();
    // 一覧と文の全部を読むので、字句ごとに聞かない（10^5 個の点を書いた行では、行の長さの 2 乗になる）
    let (has_metric, equation) = (has_metric(sheet), text.contains('='));
    let field = |k: usize| var(&s, k).is_some_and(|v| is_field(sheet, v));
    let vector = |k: usize| var(&s, k).is_some_and(|v| vector_function(sheet, v).is_some());
    let metric = |k: usize| var(&s, k) == Some("g") && has_metric;
    let inside = |a: usize, b: usize, f: &dyn Fn(usize) -> bool| (a..b).any(f);
    // 計量の行があるときの、決めた量の添字 V^(i)・F_(mu nu)
    let tensor = |k: usize| has_metric && var(&s, k).is_some_and(|v| (names::known(sheet, v) || names::formal(sheet, v)) && slots(&s, k + 1, split(v).1).iter().any(|x| number_letter(&x.0)));
    let curved = |k: usize| var(&s, k).is_some_and(|v| curvature::curved(sheet, v).is_some());
    if (0..n).any(|k| curved(k) && !matches!(var(&s, k), Some("R" | "K"))) || (0..n).any(curved) && curvature::plain_claim(&s, sheet) || has_metric && changes::wanted(&s) {
        return true;
    }
    // dx の 2 次式で書いた計量の det g・√|g|（行列の g は、行列の道が答える）
    if (0..n).any(|k| curvature::gram(&s, k, n).is_some()) && !text.contains("@int") && sheet.lines.iter().any(|l| metric_line(l) && !l.contains('⟦')) && !sheet.lines.iter().any(|l| metric_line(l) && l.contains('⟦')) {
        return true;
    }
    (0..n).any(|k| {
        if tensor(k) || var(&s, k) == Some("g") && has_metric && curvature::on_fields(&s, k, sheet) || has_metric && curves::speed(&s, k).is_some() || is_op(&s, k, "cdiff") && (0..n).any(&tensor) {
            return true;
        }
        // [∇_i, ∇_j]・∇^i（番号の文字で、差分をとる数列の番号でないもの）
        if s.tok(k) == Some(&Tok::LBracket) && is_op(&s, k + 1, "bdiff") && has_metric || has_metric && slanted_nabla(&s, k) == Some(true) && label(&s, k + 2).is_some_and(|l| number_letter(&l) && !taken(sheet, &l)) {
            return true;
        }
        if is_op(&s, k, "bdiff") && s.tok(k + 1) == Some(&Tok::LParen) {
            let Some(e) = s.close(k + 1) else { return false };
            // ∇_X・∇_{fX} と、ベクトル場・計量の ∇_i・∇_r
            let along = inside(k + 2, e, &field) && !inside(k + 2, e, &|j| field(j) && s.tok(j + 1) == Some(&Tok::LParen));
            let named = e == k + 3 && label(&s, k + 2).is_some() && (field(e + 1) || metric(e + 1) || is_op(&s, e + 1, "bdiff") || has_metric && is_op(&s, e + 1, "diff") && s.close(e + 2) == Some(e + 4) && matches!(s.tok(e + 5), None | Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::RParen)) || names::slope_of(&s, k, sheet) || indexed_tensor(&s, e + 1, sheet) || has_metric && s.tok(e + 1) == Some(&Tok::LParen) && s.close(e + 1).is_some_and(|c| inside(e + 2, c, &|j| indexed_tensor(&s, j, sheet) || tensor(j))) || tensor(e + 1) || var(&s, e + 1).is_some_and(|v| (names::known(sheet, v) || names::formal(sheet, split(v).0)) && !slots(&s, e + 2, split(v).1).is_empty()));
            // ∇_{c'}c'
            let moving = inside(k + 2, e, &|j| vector(j) && matches!(s.tok(j + 1), Some(Tok::Prime)) || curves::undecided(&s, j, sheet));
            return along || named || moving;
        }
        if is_op(&s, k, "grad") {
            // ∇Y・(X·∇)Y
            return field(k + 1) || metric(k + 1) || s.tok(k + 1) == Some(&Tok::RParen) && k >= 3 && field(k - 2) && s.tok(k - 3) == Some(&Tok::LParen);
        }
        if is_op(&s, k, "falling") {
            return s.close(k + 1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::LParen) && inside(k + 2, e, &|j| var(&s, j) == Some("d")));
        }
        if is_op(&s, k, "lim") || is_op(&s, k, "diff") || is_op(&s, k, "at") {
            // ベクトルの差の商と、流れの引き戻し
            let pulled = |j: usize| s.tok(j) == Some(&Tok::Caret) && var(&s, j + 2) == Some("∗");
            // 数だけのベクトルの極限は、今までの道
            let moves = |j: usize| var(&s, j).is_some_and(|v| crate::equation::coord_index(v).is_some()) || is_op(&s, k, "diff") && inside(k + 1, n, &|j| var(&s, j).is_some_and(|v| constant_vector(sheet, v).is_some()));
            return (inside(k + 1, n, &|j| vector(j) && s.tok(j + 1) == Some(&Tok::LParen)) && inside(0, n, &moves) || inside(k + 1, n, &pulled) || inside(k + 1, n, &|j| var(&s, j).is_some_and(|v| family(sheet, v).is_some_and(|f| f.1.len() > 1 && f.1.len() == f.2.len())))) && !text.contains("@int");
        }
        if indexed_gamma(&s, k, sheet) || slanted(&s, k, sheet).is_some() || indexed_tensor(&s, k, sheet) || braces(&s, k, sheet).is_some() {
            return true;
        }
        // 1 変数の場 X(x)=(x²) の 𝓛_X
        if var(&s, k) == Some("cal_L") && s.tok(k + 1) == Some(&Tok::Sub) && var(&s, k + 3).is_some_and(|v| vector_function(sheet, v).is_some_and(|f| f.0.len() == 1 && f.1 == 1)) {
            return true;
        }
        // 曲線の微分の入った等式 c''(t)-(c''(t)·c(t))c(t)=0（座標 x, y, z の無いもの）
        if equation && vector(k) && !field(k) && s.tok(k + 1) == Some(&Tok::Prime) {
            let e = s.after_primes(k);
            let own = |j: usize| var(&s, j).is_some_and(|v| matches!(v, "x" | "y" | "z") || v != "t" && !taken(sheet, v));
            // ‖c'(t)‖ のように、関数の中にベクトルがある式は、今までの道
            let within = |j: usize| matches!(s.tok(j), Some(Tok::Func(_))) && s.tok(j + 1) == Some(&Tok::LParen) && s.close(j + 1).is_some_and(|e| inside(j + 2, e, &vector));
            let odd = (0..n).any(|j| own(j) || within(j) || matches!(s.tok(j), Some(Tok::Op(_) | Tok::Cross | Tok::Rel(Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge))));
            return !odd && s.tok(e) == Some(&Tok::LParen) && var(&s, e + 1) == Some("t") && s.tok(e + 2) == Some(&Tok::RParen);
        }
        // DY(p)[v]
        if var(&s, k) == Some("D") && !taken(sheet, "D") && vector(k + 1) {
            let after = if s.tok(k + 2) == Some(&Tok::LParen) { s.close(k + 2).map(|e| e + 1) } else { Some(k + 2) };
            // 向きに場 X(x,y) が入るときだけ（決まったベクトルは、今までの道）
            return after.is_some_and(|e| (is_op(&s, e, "gauss") || s.tok(e) == Some(&Tok::LBracket)) && s.close(if is_op(&s, e, "gauss") { e + 1 } else { e }).is_some_and(|c| inside(e, c, &field)));
        }
        // (D/dt) c'
        if covariant_ratio(&s, k, sheet).is_some() {
            return true;
        }
        // X(h)・X(ω(Y))・Xh
        if field(k) && !(k > 0 && matches!(s.tok(k - 1), Some(Tok::Sub | Tok::LParen)) && s.tok(k + 1) == Some(&Tok::RParen)) {
            let plain = |j: usize| var(&s, j).is_some_and(|v| is_scalar_function(sheet, v));
            return match s.tok(k + 1) {
                Some(Tok::LParen) => s.close(k + 1).is_some_and(|e| {
                    let one = s.arguments(k + 1, e).len() == 1 && vector_function(sheet, var(&s, k).unwrap_or_default()).is_some_and(|f| f.1 > 1);
                    one && (e == k + 3 && plain(k + 2) || (k + 2..e).any(|j| field(j) && s.tok(j - 1) == Some(&Tok::LParen) && s.tok(j + 1) == Some(&Tok::RParen)))
                }),
                // dg=J g da のような、微分形式の積は違う（場を入れた df(X) は、数）
                _ => plain(k + 1) && !inside(0, n, &|j| var(&s, j) == Some("d") && !(plain(j + 1) && s.tok(j + 2) == Some(&Tok::LParen) && field(j + 3))),
            };
        }
        // [X,Y](1,2)
        if s.tok(k) == Some(&Tok::LBracket) {
            return s.close(k).is_some_and(|e| (s.tok(e + 1) == Some(&Tok::LParen) || var(&s, e + 1).is_some_and(|v| is_scalar_function(sheet, v))) && inside(k + 1, e, &field)) && !inside(0, n, &|j| var(&s, j) == Some("d"));
        }
        false
    })
}

/// 分数 `((D)/(dt))`・`((Dc')/(dt))`: 掛かる式の頭（上に書いてあれば、その範囲）と、分数の終わりの次
fn covariant_ratio(s: &Scan, k: usize, sheet: &Sheet) -> Option<(Option<(usize, usize)>, String, usize)> {
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && var(s, k + 2) == Some("D") && !taken(sheet, "D")).then_some(())?;
    let top = s.close(k + 1)?;
    (s.tok(top + 1) == Some(&Tok::Slash) && s.tok(top + 2) == Some(&Tok::LParen) && var(s, top + 3) == Some("d")).then_some(())?;
    let t = var(s, top + 4)?;
    (s.tok(top + 5) == Some(&Tok::RParen) && s.close(k) == Some(top + 6)).then_some(())?;
    Some(((top > k + 3).then_some((k + 3, top)), t.to_string(), top + 7))
}

fn has_metric(sheet: &Sheet) -> bool {
    sheet.lines.iter().any(|l| metric_line(l))
}

/// 計量を決める行か
fn metric_line(l: &str) -> bool {
    crate::forms::interval(l).is_some() || l.split_once('=').is_some_and(|(h, r)| {
        let h = h.trim();
        // g=0, ∇f=μ∇g のような、g が関数の行は違う
        let forms = || Scan::new(r).is_some_and(|s| (0..s.len_tokens()).any(|k| var(&s, k) == Some("d") && var(&s, k + 1).is_some()));
        (h == "g" || h.starts_with("g(")) && (r.contains('⟦') || r.contains('d') && forms())
    })
}

/// 波括弧の記号 $\begin{Bmatrix}k\\i\ j\end{Bmatrix}=\Gamma^k_{ij}$ は、縦 2 つの行列の字 `⟦k;i j⟧` で届く: 添字と、終わりの次の字句
fn braces(s: &Scan, k: usize, sheet: &Sheet) -> Option<(Vec<(String, bool)>, usize)> {
    // ⟦1;22⟧ の 22 は、番号 2 つ
    if s.tok(k) == Some(&Tok::LMat) && s.close(k) == Some(k + 4) && s.tok(k + 2) == Some(&Tok::Semi) && has_metric(sheet) {
        let (top, low) = (label(s, k + 1)?, label(s, k + 3)?);
        (low.len() == 2 && top.len() == 1 && (low.clone() + &top).bytes().all(|b| b.is_ascii_digit())).then_some(())?;
        return Some((std::iter::once((top, true)).chain(low.chars().map(|c| (c.to_string(), false))).collect(), k + 5));
    }
    (s.tok(k) == Some(&Tok::LMat) && s.close(k) == Some(k + 5) && s.tok(k + 2) == Some(&Tok::Semi) && has_metric(sheet)).then_some(())?;
    let names = [label(s, k + 1)?, label(s, k + 3)?, label(s, k + 4)?];
    names.iter().all(|n| !sheet.params.contains_key(n) && !taken(sheet, n)).then_some(())?;
    Some((names.into_iter().enumerate().map(|(i, n)| (n, i == 0)).collect(), k + 6))
}

struct Eval<'a> {
    sheet: &'a Sheet<'a>,
    calc: Calc<'a>,
    book: Book<'a>,
    chart: Chart,
    /// 決まった番号の文字
    index: RefCell<BTreeMap<String, usize>>,
    /// 使った名前（計量の行など）
    used: RefCell<BTreeSet<String>>,
    /// 計算した、添字つきの量の成分
    kept: RefCell<BTreeMap<String, Val>>,
    /// 行の中の、番号の付いた速さの曲線
    curve: Option<curves::Curve>,
    /// 座標の変換
    change: Option<changes::Change<'a>>,
}

/// 行を読む。受けなければ None
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // ∀ i, j, k は、番号の文字の全部の値
    let bare = unquantified(line, sheet).or_else(|| as_written(line, sheet));
    let line = bare.as_deref().unwrap_or(line);
    if !hinted(line) && !(hinted_by_metric(line) && has_metric(sheet)) {
        return Ok(None);
    }
    if defines(line, sheet) {
        return named(line, sheet, notes);
    }
    // 決めていない V の ∇_iV^j は、定数の差分 0 ではない
    if let Some(v) = undefined(line, sheet) {
        return Err(format!("{0} が決まっていません（{0}(x, y) = (…) のように、成分の行を足してください）", screen_name(&v)));
    }
    if !claims(line, sheet) {
        return Ok(None);
    }
    lenient(line, sheet, opened(line, sheet, notes, false))
}

/// 前の段が `K=7y` を y の関数の定義 `K(y)=7y` に直した行の、書いたままの文。`K(y)` を K と y の積と読まないため
fn as_written(line: &str, sheet: &Sheet) -> Option<String> {
    let (head, body) = line.split_once('=')?;
    let h = Scan::new(head)?;
    let name = var(&h, 0)?;
    if spelling::typed(line) {
        return None;
    }
    let last = h.len_tokens().checked_sub(1)?;
    (h.tok(1) == Some(&Tok::LParen) && h.close(1) == Some(last)).then_some(())?;
    let raw = sheet.lines.iter().find(|l| l.split_once('=').is_some_and(|(k, b)| b.trim() == body.trim() && Scan::new(k).is_some_and(|k| k.len_tokens() == 1 && var(&k, 0) == Some(name))));
    if let Some(l) = raw {
        return Some(l.trim().to_string());
    }
    // 番号の付いた成分 R_{1212}(y)=…、1 つの座標の関数 K(v)=…
    let letter = h.arguments(1, last).iter().all(|a| matches!(unwritten(a.trim()).as_str(), "x" | "y" | "z" | "r" | "theta" | "phi" | "u" | "v" | "t"));
    let numbered = !split(name).1.is_empty() && indexed_tensor(&h, 0, sheet);
    (has_metric(sheet) && letter && (numbered || curvature::is_name(name))).then(|| format!("{}={}", h.chars(h.start(0), h.end(0)), body.trim()))
}

/// 番号の文字を動く `@forall(i∈ℤ) @forall(j∈⦃1,2⦄) …` を外した、添字の式の行（計量の行と添字つきの量があるときだけ）
fn unquantified(line: &str, sheet: &Sheet) -> Option<String> {
    let mut rest = line.trim_start().strip_prefix("@forall(").filter(|_| has_metric(sheet))?;
    let mut letters: Vec<(String, String)> = Vec::new();
    loop {
        let s = Scan::new(&format!("({rest}"))?;
        let e = s.close(0)?;
        let inside = s.chars(s.end(0), s.start(e));
        let (names, set) = inside.split_once('∈').map_or((inside.as_str(), ""), |(a, b)| (a, b));
        letters.extend(names.split(',').map(|n| (unwritten(n.trim()), set.trim().to_string())));
        rest = &rest[(s.chars(0, s.end(e))).len() - 1..];
        let t = rest.trim_start();
        match t.strip_prefix("@forall(") {
            Some(r) => rest = r,
            None => {
                rest = t;
                break;
            }
        }
    }
    let s = Scan::new(rest)?;
    // 書いた番号の集合が、座標の数と同じか
    let size = || with_definitions(sheet, || {
        let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).filter(|l| l.trim() != line.trim()).collect();
        Book::new(lines, sheet.params).chart("").ok().map(|m| m.names.len())
    });
    let whole = |set: &str| set.is_empty() || set == "ℤ" || set == "ℕ" || {
        // {1, …, n}（座標の数まで）
        let inner = set.trim_start_matches('⦃').trim_end_matches('⦄');
        let v: Option<Vec<usize>> = inner.split(',').map(|t| t.trim().parse().ok()).collect();
        v.is_some_and(|v| v.len() > 1 && v.iter().enumerate().all(|(k, x)| *x == k + 1) && Some(v.len()) == size())
    };
    let labels: Vec<String> = (0..s.len_tokens()).filter(|k| var(&s, *k).is_some()).flat_map(|k| slots(&s, k + 1, "")).map(|x| x.0).collect();
    let tensor = (0..s.len_tokens()).any(|k| indexed_tensor(&s, k, sheet) || indexed_gamma(&s, k, sheet));
    (tensor && letters.iter().all(|(l, set)| number_letter(l) && whole(set) && labels.contains(l))).then(|| rest.to_string())
}

/// ∇・Γ・R・点での dω のほかの形（$c''(t)$・$Xf$・極限など）は、計算できなければ今までの道に任せる
fn lenient(line: &str, sheet: &Sheet, r: Read) -> Read {
    let own = ["@bdiff(", "@backdiff(", "Gamma", "R_(", "R^(", "@falling(", "Ric", "Riem", "tilde_"].iter().any(|w| line.contains(w)) || ["K", "R"].iter().any(|n| crate::generic::uses(line, n) && curvature::curved(sheet, n).is_some());
    // 和を取れない番号の理由は、いつも言う
    let told = r.as_ref().is_err_and(|e| e.starts_with("番号 ") || e.starts_with("det g "));
    if own || told { r } else { Ok(r.unwrap_or(None)) }
}

/// `g_(ij)V^(i)V^(j)` の、決めていない V。V の i 乗と読まないため、g・R・Γ の番号と同じ文字の付いたものだけを見る
fn unknown(line: &str, sheet: &Sheet) -> Option<String> {
    if !has_metric(sheet) || !line.contains("^(") && !line.contains("_(") {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let geometric = |k: usize| indexed_tensor(&s, k, sheet) || indexed_gamma(&s, k, sheet);
    let letters: BTreeSet<String> = (0..n).filter(|k| geometric(*k)).flat_map(|k| placed(&s, k).0).map(|x| x.0).filter(|l| number_letter(l)).collect();
    (0..n).find_map(|k| {
        let v = var(&s, k).filter(|v| !geometric(k) && split(v).1.is_empty() && !taken(sheet, v) && !names::formal(sheet, v) && !v.contains('_'))?;
        // 座標・曲線の x^i と、微分の d
        (!matches!(v, "x" | "y" | "z" | "d" | "Gamma" | "delta" | "partial") && !curvature::is_name(v) && !(k > 0 && var(&s, k - 1) == Some("d"))).then_some(())?;
        let found = slots(&s, k + 1, "");
        (!found.is_empty() && found.iter().all(|x| letters.contains(&x.0))).then(|| v.to_string())
    })
}

/// `∇_i V^j` の、決めていない V
fn undefined(line: &str, sheet: &Sheet) -> Option<String> {
    if let Some(v) = unknown(line, sheet) {
        return Some(v);
    }
    if !line.contains("@bdiff(") {
        return None;
    }
    let s = Scan::new(line)?;
    (0..s.len_tokens()).find_map(|k| {
        (is_op(&s, k, "bdiff") && s.close(k + 1) == Some(k + 3) && label(&s, k + 2).is_some_and(|l| number_letter(&l))).then_some(())?;
        let v = var(&s, k + 4).filter(|v| *v != "g" && !taken(sheet, v) && !indexed_tensor(&s, k + 4, sheet))?;
        let found = slots(&s, k + 5, "");
        (!found.is_empty() && found.iter().all(|x| number_letter(&x.0))).then(|| v.to_string())
    })
}

/// 名前だけの定義 `W=∇_XY` を、座標の場の定義 `W(x,y)=(…)` に
fn named(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some((head, right)) = super::definition(line, sheet) else { return Ok(None) };
    if Scan::new(head).is_none_or(|h| h.len_tokens() != 1) {
        return Ok(None);
    }
    let Some(text) = body(right.trim(), sheet, notes)? else { return Ok(None) };
    let names = with_definitions(sheet, || Eval::new(&Scan::new(right)?, right, sheet).ok().flatten().map(|e| e.chart.names));
    let Some(names) = names.filter(|n| n.iter().any(|n| crate::generic::uses(&text, n))) else { return Ok(None) };
    let line = format!("{}({})={text}", head.trim(), names.iter().map(|n| written(n)).collect::<Vec<_>>().join(","));
    crate::textbook::carry(&text, &line);
    Ok(Some(line))
}

/// 定義の行の右辺（成分を書いた式に。右辺が受ける形でなければ None）
pub(super) fn body(text: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !hinted(text) || text.contains('=') || !claims(text, sheet) {
        return Ok(None);
    }
    lenient(text, sheet, opened(text, sheet, notes, true))
}

/// 字の並びだけの目安
pub(super) fn hinted(line: &str) -> bool {
    !line.contains(['∀', '∃', '⦃', '⇔', '⇒', '∨', '<', '>', '≤', '≥']) && !line.contains("@forall") && !line.contains("@exists")
        && (["@bdiff(", "@backdiff(", "@grad", "⟦", "'(", "Gamma", "@lim(", "@diff(", "@falling(", "[", "@gauss("].iter().any(|w| line.contains(w)) || line.contains(char::is_uppercase))
}

/// 計量の行がある一覧でだけ読む形の目安（g^{ij}g_{ij}・V_iV^i・w_i・g̃_{ij}・ẋ^i）
pub(super) fn hinted_by_metric(line: &str) -> bool {
    ["g_", "g^(", "_(", ")g", " g", "tilde_", "bar_", "hat_", "@cdiff(", "@backdiff(", "@lap", "@det", "abs(g)", "'^("].iter().any(|w| line.contains(w)) && !line.contains(['∀', '∃', '⦃', '⇔', '⇒', '∨', '<', '>', '≤', '≥']) && !line.contains("@forall") && !line.contains("@exists")
}

/// `define` は、定義の行の右辺（いつも、ほかの行から使える式に）
fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>, define: bool) -> Read {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let done = with_definitions(sheet, || -> R<Option<(String, Vec<String>, Vec<String>)>> {
        let Some(e) = Eval::new(&s, line, sheet)? else { return Ok(None) };
        let text = e.row(&s, define)?;
        // 曲率・接続の行は、計量の決まらない座標の値を除いて言う
        if e.chart.gamma.get().is_some() && has_metric(sheet) && !define {
            let out = e.excluded();
            if !out.is_empty() {
                e.book.say_line(&format!("{} の所は除きます（計量かその逆の成分が決まりません）", out.join("・")));
            }
        }
        let used = e.used.take().into_iter().collect();
        Ok(Some((text, e.book.said(), used)))
    });
    match done {
        Ok(None) => Ok(None),
        Ok(Some((text, said, used))) => {
            let shown = |n: &String| !notes.contains(n);
            let said: Vec<String> = said.into_iter().filter(shown).collect();
            notes.extend(said);
            let mut names = s.names();
            names.extend(used);
            crate::textbook::depends(&text, super::reached(names.into_iter().filter(|n| taken(sheet, n)).collect(), sheet));
            Ok(Some(text))
        }
        Err(e) => Err(e),
    }
}

impl<'a> Eval<'a> {
    fn new(s: &Scan, line: &str, sheet: &'a Sheet<'a>) -> R<Option<Eval<'a>>> {
        let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).filter(|l| l.trim() != line.trim()).collect();
        let book = Book::new(lines, sheet.params);
        let mut opaque = BTreeSet::new();
        let own = (0..s.len_tokens()).any(|k| indexed_gamma(s, k, sheet));
        let line_curved = (0..s.len_tokens()).any(|k| var(s, k).is_some_and(|v| curvature::curved(sheet, v).is_some()) || curves::speed(s, k).is_some() || curves::undecided(s, k, sheet));
        // 座標の変換の行では、写像と新しい座標の計量の引数は、計量の座標でない
        let turning = changes::wanted(s);
        let changing = |v: &str| turning && (vector_function(sheet, v).is_some() || changes::plain_name(v).is_some());
        // 計量の行の座標が (r, θ) で、行の場が (x, y) の関数なら、その計量は使えない
        let metric = has_metric(sheet).then(|| {
            // 行列の計量の座標は、行に書いた添字の文字と、場の引数からも決める（曲線の時刻 t は座標でない）
            let labels = (0..s.len_tokens()).flat_map(|k| if var(s, k).is_some() { slots(s, k + 1, "") } else { Vec::new() }).map(|x| x.0);
            let args = s.names().into_iter().filter(|v| !changing(v)).filter_map(|v| function(sheet, &v)).filter(|f| f.0.len() > 1).flat_map(|f| f.0);
            let letters: Vec<String> = labels.chain(args).filter(|l| matches!(l.as_str(), "x" | "y" | "z" | "u" | "v" | "r" | "theta" | "phi")).map(|l| written(&l)).collect();
            book.chart(&letters.join(" "))
        }).transpose()?;
        let foreign = !turning && metric.as_ref().is_some_and(|m| s.names().iter().filter_map(|v| vector_function(sheet, v.strip_prefix("D_").unwrap_or(v))).filter(|f| f.0.len() == f.1).any(|f| f.0.iter().any(|a| !m.names.iter().any(|c| c.name() == unwritten(a)))));
        let uses_metric = own || line_curved || (0..s.len_tokens()).any(|k| indexed_tensor(s, k, sheet) || braces(s, k, sheet).is_some() || var(s, k) == Some("g"));
        if let Some(m) = metric.as_ref().filter(|_| foreign) {
            if uses_metric {
                return Err(format!("ベクトル場の引数と、計量の座標 {} が違います（同じ座標で書いてください）", m.order()));
            }
            book.say_line(&format!("計量の行の座標 {} と場の引数が違うので、その計量は使わず、場の座標の標準の計量で計算しました", m.order()));
        }
        let chart = if let Some(m) = metric.filter(|_| !foreign) {
            // 決めていない関数 A(r) の入る計量は、偏微分を文字のまま計算できない（any_tensor/chart.rs が先に読む）
            let mut names = Vec::new();
            m.rows.iter().flatten().for_each(|t| crate::exact::solve::collect_syms(t, &mut names));
            let called = |v: &str| sheet.lines.iter().any(|l| metric_line(l) && l.contains(&format!("{}(", written(v))));
            if let Some(v) = names.iter().filter_map(|n| n.strip_prefix("jet_")).map(|n| n.split('_').next().unwrap_or(n).to_string()).find(|v| called(v)) {
                return Err(format!("計量に決めていない関数 {} があり、この式はまだ計算できません（{} の式の行を足してください）", screen_name(&v), screen_name(&v)));
            }
            let root = (line.contains("abs(") || line.contains("@det")).then(|| book.root_of(&m).clone());
            Chart { names: m.names.iter().map(|c| c.name()).collect(), metric: m.rows.clone(), inverse: m.inverse().to_vec(), label: m.label().to_string(), root, gamma: Default::default(), riemann: Default::default() }
        } else {
            // 場の引数の文字（無ければ、関数の引数の文字）
            let called = |f: &dyn Fn(&str) -> Option<Vec<String>>| s.names().iter().find_map(|v| f(v.strip_prefix("D_").unwrap_or(v)));
            let names = called(&|v| vector_function(sheet, v).filter(|f| f.0.len() == f.1).map(|f| f.0))
                .or_else(|| called(&|v| family(sheet, v).map(|f| f.1)))
                .or_else(|| called(&|v| vector_function(sheet, v).map(|f| f.0)))
                .or_else(|| called(&|v| function(sheet, v).map(|f| f.0)));
            let names: Vec<String> = match names {
                Some(v) => v.iter().map(|a| unwritten(a)).collect(),
                None if own => {
                    // Γ と g_{ij} だけの、どの計量でも成り立つはずの式
                    let general = (0..s.len_tokens()).any(|k| var(s, k) == Some("g") && matches!(s.tok(k + 1), Some(Tok::Sub | Tok::Caret)));
                    if !general {
                        return Err("Γ を決める計量がありません。計量の行 g = … か ds² = … を足してください".into());
                    }
                    let n = (0..s.len_tokens()).find_map(|k| (is_op(s, k, "sum")).then(|| s.close(k + 1).map(|e| s.arguments(k + 1, e))).flatten()).and_then(|a| a.get(2)?.trim().parse::<usize>().ok()).unwrap_or(2);
                    if !(2..=3).contains(&n) {
                        return Err("成分の決まっていない計量の計算は、2 次元か 3 次元のときだけできます。計量の行 g = … を足してください".into());
                    }
                    let names: Vec<String> = ["x", "y", "z"][..n].iter().map(|x| x.to_string()).collect();
                    for i in 0..n {
                        for j in i..n {
                            opaque.insert(general_name(i, j));
                        }
                    }
                    names
                }
                None => match book.coordinates(line) {
                    Some(v) => v,
                    None => return Ok(None),
                },
            };
            if opaque.is_empty() {
                // 角の座標は、標準の計量（極座標など）。決まらなければ、計量を使う所で断る
                let round = names.iter().any(|n| matches!(n.as_str(), "r" | "theta" | "phi"));
                let m = if round { book.chart_on(&names).ok().filter(|m| m.names.len() == names.len()) } else { None };
                let n = names.len();
                match m {
                    Some(m) => {
                        let at: Vec<usize> = names.iter().map(|v| m.names.iter().position(|c| c.name() == *v).unwrap_or(0)).collect();
                        let picked = |t: &[Vec<Term>]| at.iter().map(|i| at.iter().map(|j| t[*i][*j].clone()).collect()).collect();
                        Chart { metric: picked(&m.rows), inverse: picked(m.inverse()), names, label: m.label().to_string(), root: None, gamma: Default::default(), riemann: Default::default() }
                    }
                    None if round && n > 1 => Chart { names, metric: Vec::new(), inverse: Vec::new(), label: String::new(), root: None, gamma: Default::default(), riemann: Default::default() },
                    None => {
                        let unit: Vec<Vec<Term>> = (0..n).map(|i| (0..n).map(|j| if i == j { Term::one() } else { Term::zero() }).collect()).collect();
                        Chart { names, metric: unit.clone(), inverse: unit, label: String::new(), root: None, gamma: Default::default(), riemann: Default::default() }
                    }
                }
            } else {
                Chart { names, metric: Vec::new(), inverse: Vec::new(), label: String::new(), root: None, gamma: Default::default(), riemann: Default::default() }
            }
        };
        let general = !opaque.is_empty();
        let mut e = Eval { sheet, calc: Calc::new(sheet.params, opaque), book, chart, index: Default::default(), used: Default::default(), kept: Default::default(), curve: None, change: None };
        if general {
            e.unknown_metric()?;
        } else if has_metric(sheet) {
            e.curve = curves::found(s, sheet, e.chart.n())?;
            e.prepare_change(s)?;
        }
        Ok(Some(e))
    }

    /// 成分の決まっていない対称な計量
    fn unknown_metric(&mut self) -> R<()> {
        let n = self.chart.n();
        let at: Vec<Expr> = self.chart.names.iter().map(|v| Expr::Var(v.clone())).collect();
        let cell = |i: usize, j: usize| self.calc.term(&Expr::Apply { name: general_name(i.min(j), i.max(j)), primes: 0, args: at.clone() }, &[]);
        let g: Vec<Vec<Term>> = (0..n).map(|i| (0..n).map(|j| cell(i, j)).collect::<R<_>>()).collect::<R<_>>()?;
        let det = determinant(&g);
        let minor = |i: usize, j: usize| {
            let m: Vec<Vec<Term>> = (0..n).filter(|a| *a != i).map(|a| (0..n).filter(|b| *b != j).map(|b| g[a][b].clone()).collect()).collect();
            let d = determinant(&m);
            if (i + j) % 2 == 0 { d } else { neg(d) }
        };
        self.chart.inverse = (0..n).map(|i| (0..n).map(|j| div(minor(j, i), det.clone())).collect()).collect();
        self.chart.metric = g;
        self.book.say_line("計量 g は、成分の決まっていない対称な行列のまま計算しました（どの計量でも）");
        Ok(())
    }

    // ---- 行の答え ----

    fn row(&self, s: &Scan, define: bool) -> R<String> {
        let n = s.len_tokens();
        let mut cuts = vec![0];
        let mut depth = 0i32;
        for k in 0..n {
            match s.tok(k) {
                Some(Tok::LParen | Tok::LBracket | Tok::LMat) => depth += 1,
                Some(Tok::RParen | Tok::RBracket | Tok::RMat) => depth -= 1,
                Some(Tok::Rel(Rel::Eq)) if depth == 0 => cuts.push(k + 1),
                Some(Tok::Rel(_)) => return Err("この式の不等号は、まだ読めません".into()),
                _ => {}
            }
        }
        let spans: Vec<(usize, usize)> = cuts.iter().enumerate().map(|(i, &a)| (a, cuts.get(i + 1).map_or(n, |b| b - 1))).collect();
        if spans.iter().any(|(a, b)| a >= b) {
            return Err("式が途中で終わっています".into());
        }
        // 2 度出る項の無い文字は、全部の番号について
        let mut free: BTreeSet<String> = BTreeSet::new();
        for (a, b) in &spans {
            for (p, q) in terms(s, *a, *b).into_iter().map(|t| (t.1, t.2)) {
                free.extend(self.counted(s, p, q).into_iter().filter(|x| x.1.total() == 1).map(|x| x.0));
            }
        }
        let free: Vec<String> = free.into_iter().collect();
        if let [(a, b)] = spans[..] {
            if !free.is_empty() && !define && matches!(self.curve, None | Some(curves::Curve::Known(_))) {
                return self.table(s, a, b, &free);
            }
            if !free.is_empty() && define {
                return Err(format!("番号 {} が決まっていません（1 から {} の数か、座標の名前を書いてください）", free.join(", "), self.chart.n()));
            }
            if matches!(self.curve, Some(curves::Curve::Free(_))) {
                return self.equations(&self.assigned(s, &spans, &free)?);
            }
            let v = self.side(s, a, b)?;
            // r, θ, t の式は、図にできないので式のまま見せる
            let drawn = v.c.iter().flat_map(|t| self.calc.letters(t)).all(|l| matches!(l.as_str(), "x" | "y" | "z") || self.sheet.params.contains_key(&l));
            if !define && !drawn && v.up.len() < 2 {
                let c: Vec<String> = v.c.iter().map(|t| self.shown(t).map(|_| self.tex(t))).collect::<R<_>>()?;
                let latex = if v.is_scalar() { c[0].clone() } else { format!("\\left({}\\right)", c.join(",")) };
                return Ok(answer(Answer { kind: format!("式のまま計算すると {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into())), latex }));
            }
            let texts = v.c.iter().map(|t| self.shown(t)).collect::<R<Vec<_>>>()?;
            return Ok(match v.up.len() {
                0 => texts[0].clone(),
                1 => format!("({})", texts.join(",")),
                2 => format!("⟦{}⟧", texts.chunks(self.chart.n()).map(|r| r.join(",")).collect::<Vec<_>>().join(";")),
                _ => return Err("3 つ以上の添字のある値は、成分（添字）を決めて書いてください".into()),
            });
        }
        if matches!(self.curve, Some(curves::Curve::Free(_))) {
            return self.equations(&self.assigned(s, &spans, &free)?);
        }
        let size = self.chart.n();
        let count = size.pow(free.len() as u32);
        let mut open = false;
        let mut moving: BTreeSet<String> = BTreeSet::new();
        for m in 0..count {
            let mut now = BTreeMap::new();
            let mut rest = m;
            for l in &free {
                now.insert(l.clone(), rest % size);
                rest /= size;
            }
            let which = if free.is_empty() { String::new() } else { format!("{} の成分で、", free.iter().map(|l| format!("{} = {}", screen_name(l), screen_name(&self.new_names().unwrap_or(&self.chart.names)[now[l]]))).collect::<Vec<_>>().join(", ")) };
            *self.index.borrow_mut() = now;
            let sides = spans.iter().map(|(a, b)| self.side(s, *a, *b)).collect::<R<Vec<_>>>()?;
            for p in sides.windows(2) {
                let (l, r) = (&p[0], &p[1]);
                p.iter().flat_map(|v| &v.c).for_each(|t| moving.extend(self.calc.letters(t)));
                let same = l.up.len() == r.up.len() && l.c.len() == r.c.len();
                if !same {
                    // 0 とだけは比べられる
                    let blank = |v: &Val| v.is_scalar() && v.zero();
                    let other = if blank(l) { r } else if blank(r) { l } else {
                        let (zl, zr) = (self.vanishes(l), self.vanishes(r));
                        if zl != zr && (l.up.len(), r.up.len()) != (0, 1) && (l.up.len(), r.up.len()) != (1, 0) {
                            return Ok(said(format!("成り立たない（偽）。{}は 0 で、{}は 0 ではありません", if zl { "左辺" } else { "右辺" }, if zl { "右辺" } else { "左辺" })));
                        }
                        return Err("等式の両側の、成分の数が違います".into());
                    };
                    if let Some(no) = self.compare(&other.c, &vec![Term::zero(); other.c.len()], &other.up, blank(l), &which, &mut open) {
                        return Ok(no);
                    }
                    continue;
                }
                if let Some(no) = self.compare(&l.c, &r.c, &l.up, false, &which, &mut open) {
                    return Ok(no);
                }
            }
        }
        if open {
            return Ok(said("真か偽か、この方法では決められません".into()));
        }
        // 約分で消えた座標も、どの値でも等しいと言う
        let written_letters = s.names();
        let mut letters: Vec<String> = self.chart.names.iter().filter(|v| moving.contains(*v) || written_letters.contains(v)).cloned().collect();
        letters.extend(moving.into_iter().filter(|v| !self.chart.names.contains(v)));
        letters.retain(|v| !self.sheet.params.contains_key(v));
        let names = letters.iter().map(|l| screen_name(l)).collect::<Vec<_>>().join(", ");
        let every = match letters.len() {
            0 => String::new(),
            1 => format!("。どの {names} でも等しい"),
            _ => format!("。どの ({names}) でも等しい"),
        };
        let every = if free.is_empty() { every } else { format!("。{} のどの成分でも等しい", free.iter().map(|l| screen_name(l)).collect::<Vec<_>>().join(", ")) };
        Ok(said(format!("成り立つ（真）{every}")))
    }

    /// 辺の値（曲線・座標の変換の行では、点を入れた後）
    fn side(&self, s: &Scan, a: usize, b: usize) -> R<Val> {
        self.in_new(self.on_curve(self.sum(s, a, b)?)?)
    }

    /// 番号の全部の組での、辺の値
    fn assigned(&self, s: &Scan, spans: &[(usize, usize)], free: &[String]) -> R<Vec<Vec<Val>>> {
        self.all(free.len()).iter().map(|at| {
            *self.index.borrow_mut() = free.iter().cloned().zip(at.iter().copied()).collect_tree();
            spans.iter().map(|(a, b)| self.side(s, *a, *b)).collect()
        }).collect()
    }

    fn vanishes(&self, v: &Val) -> bool {
        v.c.iter().all(|t| self.calc.zero(t))
    }

    /// 成分ごとに比べる。外れれば、偽の答え
    fn compare(&self, l: &[Term], r: &[Term], up: &[bool], swap: bool, which: &str, open: &mut bool) -> Option<String> {
        for (k, (a, b)) in l.iter().zip(r).enumerate() {
            let (a, b) = if swap { (b, a) } else { (a, b) };
            let mut names = Vec::new();
            [a, b].into_iter().for_each(|t| crate::exact::solve::collect_syms(t, &mut names));
            if tidy::normal(&sub(a.clone(), b.clone())).is_some_and(|t| t.is_zero()) && tidy::agrees(a, b, &names) {
                continue;
            }
            match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || self.calc.decide(&sub(a.clone(), b.clone()))).0 {
                Verdict::True => {}
                Verdict::Unknown => *open = true,
                Verdict::False(why) => {
                    let part = if up.is_empty() { String::new() } else { format!("{} 番目の成分は、", k + 1) };
                    return Some(said(format!("成り立たない（偽）。{which}{part}{why}")));
                }
            }
        }
        None
    }

    /// 約分した式（有理式と三角関数・指数関数の式。ほかは今までの整理）
    fn fit(&self, t: &Term) -> Term {
        tidy::normal(t).unwrap_or_else(|| self.calc.simple(t))
    }

    /// 見せる式: 約分した候補のうち、いちばん短いもの
    fn best(&self, t: &Term) -> Term {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let long = |t: &Term| self.calc.latex(t).len();
        let short = tidy::shown(t).into_iter().filter(|x| tidy::agrees(t, x, &names)).min_by_key(|x| long(x));
        short.unwrap_or_else(|| self.calc.neat(t))
    }

    /// 式の LaTeX（座標の θ・φ は `\theta`・`\phi`）
    fn tex(&self, t: &Term) -> String {
        let mut names: Vec<&str> = self.chart.names.iter().chain(self.new_names().unwrap_or(&[])).map(String::as_str).collect();
        names.extend(["theta", "phi"]);
        let t = names.into_iter().fold(self.best(t), |t, n| {
            let l = crate::exact::boolean::name_latex(n);
            if l == n { t } else { crate::exact::diff::subst(&t, n, &Term::Sym(format!("{{{l}}}"))) }
        });
        self.calc.latex(&t)
    }

    fn shown(&self, t: &Term) -> R<String> {
        let t = self.best(t);
        if t.has_division_by_zero() {
            return Err("0 で割る形になるので、この点では値がありません".into());
        }
        self.calc.engine(&t).map(|t| format!("({t})")).ok_or_else(|| "式の決まっていない関数が残るので、値を書けません".into())
    }

    // ---- 添字 ----

    /// 項（字句 a..b）の、決まっていない番号の文字と、出る回数
    fn counted(&self, s: &Scan, a: usize, b: usize) -> BTreeMap<String, Count> {
        let mut out: BTreeMap<String, Count> = BTreeMap::new();
        let put = |out: &mut BTreeMap<String, Count>, l: &str, n: Count| {
            if self.unset(l) {
                let c = out.entry(l.into()).or_default();
                *c = Count { up: c.up + n.up, down: c.down + n.down, either: c.either + n.either };
            }
        };
        let one = |up: bool| if up { Count { up: 1, ..Default::default() } } else { Count { down: 1, ..Default::default() } };
        let mut k = a;
        while k < b {
            if is_op(s, k, "sum") || endless(s, k) {
                // 和の文字は、もう数えない
                if let Some(e) = s.close(k + 1) {
                    let bound = label(s, k + 2);
                    for (l, n) in self.counted(s, e + 1, b) {
                        if Some(&l) != bound.as_ref() {
                            put(&mut out, &l, n);
                        }
                    }
                }
                break;
            }
            if (slanted_nabla(s, k).is_some() || is_op(s, k, "diff")) && s.close(k + 1) == Some(k + 3) {
                // d/ds の s は、ほかの所で番号に使っていなければ、ふつうの文字
                let numbered = |l: &String| !is_op(s, k, "diff") || self.numbered(s, l);
                if let Some(l) = label(s, k + 2).filter(numbered) {
                    put(&mut out, &l, one(slanted_nabla(s, k) == Some(true)));
                }
                k += 4;
                continue;
            }
            if let Some(v) = curves::speed(s, k).filter(|_| self.curve.is_some()) {
                put(&mut out, &v.label, one(true));
                k = v.end;
                continue;
            }
            if let Some((names, end)) = names::kronecker(s, k) {
                names.iter().for_each(|l| put(&mut out, l, Count { either: 1, ..Default::default() }));
                k = end;
                continue;
            }
            if let Some(p) = changes::partial(s, k) {
                if let Some((_, l)) = &p.top {
                    put(&mut out, l, one(true));
                }
                if let Some((x, y)) = p.inner {
                    self.counted(s, x, y).into_iter().for_each(|(l, n)| put(&mut out, &l, n));
                }
                p.by.iter().for_each(|x| put(&mut out, &x.1, one(false)));
                k = p.end;
                continue;
            }
            if var(s, k).is_some() {
                if self.indexable(s, k) {
                    let (v, end) = placed(s, k);
                    v.iter().for_each(|x| put(&mut out, &x.0, one(x.1)));
                    k = end.max(k + 1);
                    continue;
                }
            }
            if let (Some(Tok::LParen), Some(e)) = (s.tok(k), s.close(k)) {
                let mut most: BTreeMap<String, Count> = BTreeMap::new();
                for (_, p, q) in terms(s, k + 1, e.min(b)) {
                    for (l, n) in self.counted(s, p, q) {
                        // 括弧の中で和を取った番号は、外からは見えない
                        if n.total() > 1 {
                            continue;
                        }
                        let m = most.entry(l).or_default();
                        *m = Count { up: m.up.max(n.up), down: m.down.max(n.down), either: m.either.max(n.either) };
                    }
                }
                most.iter().for_each(|(l, n)| put(&mut out, l, *n));
                k = e + 1;
                continue;
            }
            k += 1;
        }
        out
    }

    /// 微分 `@diff(l)` の l が番号か: 添字のある量の行で、ほかの所の数の式に出ていない番号の文字
    fn numbered(&self, s: &Scan, l: &str) -> bool {
        let n = s.len_tokens();
        let mut inside = vec![false; n];
        let mut tensor = false;
        for k in 0..n {
            if self.indexable(s, k) {
                tensor = true;
                let end = placed(s, k).1.max(k + 1);
                inside[k..end].iter_mut().for_each(|x| *x = true);
            }
            // ∇_(∂_i)∂_j
            tensor |= slanted_nabla(s, k).is_some() && label(s, k + 2).is_some_and(|l| number_letter(&l));
            if matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "diff" | "bdiff" | "backdiff" | "sum")) {
                if let Some(e) = s.close(k + 1) {
                    inside[k..e].iter_mut().for_each(|x| *x = true);
                }
            }
        }
        tensor && number_letter(l) && (0..n).all(|k| inside[k] || label(s, k).as_deref() != Some(l))
    }

    /// 決まっていない番号の文字か
    fn unset(&self, l: &str) -> bool {
        number_letter(l) && !self.chart.names.iter().any(|n| n == l) && !self.index.borrow().contains_key(l) && !is_field(self.sheet, l) && l.chars().count() <= 6 && !self.sheet.params.contains_key(l)
    }

    /// 番号の付く名前か: Γ・計量 g・曲率 R・ベクトル場・1 次の形式
    fn indexable(&self, s: &Scan, k: usize) -> bool {
        let Some(v) = var(s, k) else { return false };
        if christoffel(s, k, self.sheet).is_some() || indexed_tensor(s, k, self.sheet) || self.is_changed(split(v).0) && !slots(s, k + 1, split(v).1).is_empty() {
            return true;
        }
        if self.named_tensor(s, k) {
            return true;
        }
        if !matches!(s.tok(k + 1), Some(Tok::Sub | Tok::Caret)) {
            return false;
        }
        let found = slots(s, k + 1, "");
        let whole = !found.is_empty() && found.iter().all(|(l, _)| number_letter(l) || l.bytes().all(|b| b.is_ascii_digit()) || self.chart.names.contains(l));
        whole && (v == "g" && !self.scalar_named("g") || v == "R" && !own_name(self.sheet, "R") && found.len() >= 2 || is_field(self.sheet, v) && found.len() == 1)
    }

    fn scalar_named(&self, v: &str) -> bool {
        let own = function(self.sheet, v).is_some_and(|(a, r)| !r.contains('⟦') && !a.iter().all(|a| is_field(self.sheet, &unwritten(a))));
        own || self.sheet.params.contains_key(v)
    }

    fn number(&self, l: &str) -> R<usize> {
        if let Some(k) = self.chart.names.iter().position(|n| n == l).or_else(|| self.index.borrow().get(l).copied()) {
            return Ok(k);
        }
        let n = self.chart.n();
        l.parse::<usize>().ok().filter(|k| (1..=n).contains(k)).map(|k| k - 1).ok_or_else(|| format!("添字 {} は、座標 ({}) の名前か、1 から {n} の番号にしてください", screen_name(l), self.chart.listed()))
    }

    fn offset(&self, at: &[usize]) -> usize {
        at.iter().fold(0, |k, i| k * self.chart.n() + i)
    }

    /// 成分 1 つ。書いた添字の上下が違えば、計量で上げ下げする
    fn component(&self, v: &Val, slots: &[(String, bool)], key: &str) -> R<Term> {
        if v.up.len() != slots.len() {
            return Err(format!("添字の数が違います（{} 個のはずです）", v.up.len()));
        }
        let at = slots.iter().map(|x| self.number(&x.0)).collect::<R<Vec<_>>>()?;
        if slots.iter().zip(&v.up).all(|(x, u)| x.1 == *u) {
            return Ok(v.c[self.offset(&at)].clone());
        }
        let key = format!("{key}:{}", slots.iter().map(|x| if x.1 { '^' } else { '_' }).collect::<String>());
        if let Some(v) = self.kept.borrow().get(&key) {
            return Ok(v.c[self.offset(&at)].clone());
        }
        let mut v = v.clone();
        for (k, (_, up)) in slots.iter().enumerate() {
            if v.up[k] != *up {
                v = if key.starts_with('~') { self.moved_new(&v, k)? } else { self.moved(&v, k)? };
            }
        }
        let out = v.c[self.offset(&at)].clone();
        self.kept.borrow_mut().insert(key, v);
        Ok(out)
    }

    /// 全部の添字の組
    fn all(&self, rank: usize) -> Vec<Vec<usize>> {
        (0..rank).fold(vec![Vec::new()], |v, _| v.iter().flat_map(|a| (0..self.chart.n()).map(move |i| [a.as_slice(), &[i]].concat())).collect())
    }

    /// 添字 `k` を上げ下げする
    fn moved(&self, v: &Val, k: usize) -> R<Val> {
        self.measured()?;
        let g = if v.up[k] { &self.chart.metric } else { &self.chart.inverse };
        let mut up = v.up.clone();
        up[k] = !up[k];
        let c = self.all(up.len()).iter().map(|at| {
            let parts = (0..self.chart.n()).map(|a| {
                let mut from = at.clone();
                from[k] = a;
                mul(vec![g[at[k]][a].clone(), v.c[self.offset(&from)].clone()])
            }).collect();
            self.fit(&add(parts))
        }).collect();
        Ok(Val { up, c })
    }

    /// 計量を使う（決まっていなければ断る。どの計量かを注に書く）
    fn measured(&self) -> R<()> {
        if self.chart.metric.is_empty() {
            return Err(format!("座標 ({}) の計量が決まっていません。計量の行 g = … か ds² = … を足してください", self.chart.listed()));
        }
        if !self.chart.label.is_empty() {
            self.book.say_line(&format!("計量は{}", self.chart.label));
        }
        Ok(())
    }

    fn gamma(&self) -> R<&Vec<Vec<Vec<Term>>>> {
        self.measured()?;
        if let Some(g) = self.chart.gamma.get() {
            return Ok(g);
        }
        let (n, g, names) = (self.chart.n(), &self.chart.metric, &self.chart.names);
        let d: Vec<Vec<Vec<Term>>> = (0..n).map(|i| (0..n).map(|j| (0..n).map(|l| self.calc.diff(&g[j][l], &names[i])).collect::<R<_>>()).collect::<R<_>>()).collect::<R<_>>()?;
        let lower = |l: usize, i: usize, j: usize| add(vec![d[i][j][l].clone(), d[j][i][l].clone(), neg(d[l][i][j].clone())]);
        let out: Vec<Vec<Vec<Term>>> = (0..n).map(|k| (0..n).map(|i| (0..n).map(|j| {
            let sum = (0..n).map(|l| mul(vec![Term::rat(1, 2), self.chart.inverse[k][l].clone(), lower(l, i, j)])).collect();
            self.fit(&add(sum))
        }).collect()).collect()).collect();
        Ok(self.chart.gamma.get_or_init(|| out))
    }

    /// $\nabla_iT$: 微分の添字を先頭に足した表
    fn nabla(&self, v: &Val) -> R<Val> {
        self.sized(v)?;
        let none = Vec::new();
        let gamma = if v.is_scalar() { &none } else { self.gamma()? };
        let n = self.chart.n();
        let up: Vec<bool> = std::iter::once(false).chain(v.up.iter().copied()).collect();
        let mut c = Vec::new();
        for at in self.all(up.len()) {
            let (i, rest) = (at[0], &at[1..]);
            let mut parts = vec![self.calc.diff(&v.c[self.offset(rest)], &self.chart.names[i])?];
            for (k, up) in v.up.iter().enumerate() {
                for a in 0..n {
                    let mut from = rest.to_vec();
                    from[k] = a;
                    let t = v.c[self.offset(&from)].clone();
                    parts.push(if *up { mul(vec![gamma[rest[k]][i][a].clone(), t]) } else { neg(mul(vec![gamma[a][i][rest[k]].clone(), t])) });
                }
            }
            c.push(self.fit(&add(parts)));
        }
        Ok(Val { up, c })
    }

    /// 曲率 $R^k{}_{lij}=\partial_i\Gamma^k_{jl}-\partial_j\Gamma^k_{il}+\Gamma^k_{ia}\Gamma^a_{jl}-\Gamma^k_{ja}\Gamma^a_{il}$
    fn curvature(&self) -> R<Val> {
        if let Some(v) = self.chart.riemann.get() {
            return Ok(v.clone());
        }
        let (g, n) = (self.gamma()?, self.chart.n());
        let mut c = Vec::new();
        for at in self.all(4) {
            let [k, l, i, j] = at[..] else { continue };
            // i, j について反対称
            if i >= j {
                c.push(Term::zero());
                continue;
            }
            let mut parts = vec![self.calc.diff(&g[k][j][l], &self.chart.names[i])?, neg(self.calc.diff(&g[k][i][l], &self.chart.names[j])?)];
            for a in 0..n {
                parts.push(mul(vec![g[k][i][a].clone(), g[a][j][l].clone()]));
                parts.push(neg(mul(vec![g[k][j][a].clone(), g[a][i][l].clone()])));
            }
            c.push(self.fit(&add(parts)));
        }
        for at in self.all(4) {
            if at[2] > at[3] {
                c[self.offset(&at)] = neg(c[self.offset(&[at[0], at[1], at[3], at[2]])].clone());
            }
        }
        self.book.say_line("曲率は R^k_{lij} = ∂ᵢΓ^k_{jl} − ∂ⱼΓ^k_{il} + Γ^k_{ia}Γ^a_{jl} − Γ^k_{ja}Γ^a_{il}、リッチは R_{lj} = R^i_{lij} と読みました");
        Ok(self.chart.riemann.get_or_init(|| Val { up: vec![true, false, false, false], c }).clone())
    }

    fn sized(&self, v: &Val) -> R<()> {
        let n = self.chart.n();
        if v.c.len() == n.pow(v.up.len() as u32) { Ok(()) } else { Err(format!("成分の数が、座標 ({}) の数 {n} と違います", self.chart.listed())) }
    }

    /// $\nabla_XT$・$X(f)$
    fn along(&self, x: &Val, v: &Val) -> R<Val> {
        self.sized(x)?;
        if x.up != [true] {
            return Err("∇ の向きは、ベクトル場にしてください".into());
        }
        self.contract(&self.nabla(v)?, x)
    }

    /// 先頭の添字にベクトルを入れる
    fn contract(&self, t: &Val, x: &Val) -> R<Val> {
        self.sized(x)?;
        self.sized(t)?;
        let up = t.up[1..].to_vec();
        let size = t.c.len() / self.chart.n();
        let c = (0..size).map(|k| self.fit(&add((0..self.chart.n()).map(|i| mul(vec![x.c[i].clone(), t.c[i * size + k].clone()])).collect()))).collect();
        Ok(Val { up, c })
    }

    /// $\mathcal L_XT$
    fn lie(&self, x: &Val, v: &Val) -> R<Val> {
        self.sized(x)?;
        if x.up != [true] {
            return Err("リー微分の向きは、ベクトル場にしてください".into());
        }
        self.sized(v)?;
        let n = self.chart.n();
        let names = &self.chart.names;
        let slope: Vec<Vec<Term>> = x.c.iter().map(|c| names.iter().map(|k| self.calc.diff(c, k)).collect::<R<_>>()).collect::<R<_>>()?;
        let mut c = Vec::new();
        for at in self.all(v.up.len()) {
            let own = &v.c[self.offset(&at)];
            let mut parts = (0..n).map(|a| Ok(mul(vec![x.c[a].clone(), self.calc.diff(own, &names[a])?]))).collect::<R<Vec<_>>>()?;
            for (k, up) in v.up.iter().enumerate() {
                for a in 0..n {
                    let mut from = at.clone();
                    from[k] = a;
                    let t = v.c[self.offset(&from)].clone();
                    parts.push(if *up { neg(mul(vec![slope[at[k]][a].clone(), t])) } else { mul(vec![slope[a][at[k]].clone(), t]) });
                }
            }
            c.push(self.fit(&add(parts)));
        }
        Ok(Val { up: v.up.clone(), c })
    }

    // ---- 式 ----

    fn sum(&self, s: &Scan, a: usize, b: usize) -> R<Val> {
        let mut out: Option<Val> = None;
        for (minus, p, q) in terms(s, a, b) {
            let v = self.term(s, p, q)?;
            let v = if minus { v.map(|t| Ok(neg(t.clone())))? } else { v };
            out = Some(match out {
                None => v,
                Some(o) if o.is_scalar() && o.zero() => v,
                Some(o) if v.is_scalar() && v.zero() => o,
                Some(o) => {
                    if o.up != v.up || o.c.len() != v.c.len() {
                        return Err("数・ベクトル・形式の、種類の違うものを足しています".into());
                    }
                    Val { up: o.up, c: o.c.into_iter().zip(v.c).map(|(a, b)| add(vec![a, b])).collect() }
                }
            });
        }
        out.ok_or_else(|| "式が途中で終わっています".into())
    }

    /// 項 1 つ。2 度出る番号の文字は、和を取る
    fn term(&self, s: &Scan, a: usize, b: usize) -> R<Val> {
        let twice: Vec<(String, Count)> = self.counted(s, a, b).into_iter().filter(|x| x.1.total() >= 2).collect();
        let Some((l, n)) = twice.first() else { return self.product(s, a, b) };
        // 計量の行があるときは、上と下に 1 回ずつ出る番号だけ
        if has_metric(self.sheet) && !(n.total() == 2 && n.up <= 1 && n.down <= 1) {
            let shown = screen_name(l);
            return Err(if n.total() > 2 { format!("番号 {shown} が、1 つの項に {} 回出ています（和を取るのは、上と下に 1 回ずつの番号だけです。別の和には別の文字を使ってください）", n.total()) } else {
                let side = if n.up > 1 { "上" } else { "下" };
                format!("番号 {shown} が{side}に 2 回出ています。和を取るのは、上と下に 1 回ずつ出る番号だけです（計量 g で上げ下げするか、Σ を書いてください）")
            });
        }
        self.book.say_line("1 つの項に 2 度出る番号は、和を取りました");
        let mut out: Vec<Val> = Vec::new();
        for k in 0..self.chart.n() {
            self.index.borrow_mut().insert(l.clone(), k);
            let v = self.term(s, a, b);
            self.index.borrow_mut().remove(l);
            out.push(v?);
        }
        // Γ^k_{ij} ∂_k は、ベクトルの和
        let up = out[0].up.clone();
        if out.iter().any(|v| v.up != up) {
            return Err("添字の式の項の種類が、番号によって違います".into());
        }
        let c = (0..out[0].c.len()).map(|j| self.fit(&add(out.iter().map(|v| v.c[j].clone()).collect()))).collect();
        Ok(Val { up, c })
    }

    /// 座標の向きのベクトル $\partial_i$
    fn basis(&self, i: usize) -> Val {
        Val::vector((0..self.chart.n()).map(|j| if i == j { Term::one() } else { Term::zero() }).collect())
    }

    fn product(&self, s: &Scan, a: usize, b: usize) -> R<Val> {
        // dx∧dy・x dx のような形式は、そのまま形式の読みに
        if let Some(v) = self.form(s, a, b)? {
            return Ok(v);
        }
        let mut acc: Option<Val> = None;
        let mut under = false;
        let mut k = a;
        while k < b {
            match s.tok(k) {
                Some(Tok::Star) => {
                    k += 1;
                    continue;
                }
                Some(Tok::Slash) => {
                    under = true;
                    k += 1;
                    continue;
                }
                _ => {}
            }
            let (v, next) = self.factor(s, k, b)?;
            if next <= k {
                return Err("式を読めません".into());
            }
            acc = Some(match acc {
                None if under => return Err("式を読めません".into()),
                None => v,
                Some(o) if under => {
                    if !v.is_scalar() {
                        return Err("ベクトルで割ることはできません".into());
                    }
                    o.map(|t| Ok(div(t.clone(), v.c[0].clone())))?
                }
                Some(o) => self.times(&o, &v)?,
            });
            under = false;
            k = next;
        }
        acc.ok_or_else(|| "式が途中で終わっています".into())
    }

    /// ふつうの計量（単位行列）か
    fn flat(&self) -> bool {
        self.chart.metric.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, t)| if i == j { t.is_one() } else { t.is_zero() })) && !self.chart.metric.is_empty()
    }

    fn times(&self, a: &Val, b: &Val) -> R<Val> {
        match (a.up.len(), b.up.len()) {
            (0, _) => b.map(|t| Ok(mul(vec![a.c[0].clone(), t.clone()]))),
            (_, 0) => a.map(|t| Ok(mul(vec![t.clone(), b.c[0].clone()]))),
            // 計量の座標の成分どうしなら、計量の内積 g(X, Y)
            (1, 1) if a.up == [true] && b.up == [true] && a.c.len() == b.c.len() && a.c.len() == self.chart.n() && !self.flat() => {
                if self.sheet.lines.iter().any(|l| l.split_once('=').and_then(|(h, _)| var(&Scan::new(h)?, 0).map(String::from)).is_some_and(|v| vector_function(self.sheet, &v).is_some_and(|f| f.0.len() == 1 && f.1 == self.chart.n()))) {
                    return Err("曲線の上の、計量での内積は、まだ計算できません（g の成分を書いてください）".into());
                }
                let low = self.moved(a, 0)?;
                self.book.say_line("内積は、計量 g(X, Y) で計算しました");
                Ok(Val::scalar(self.fit(&add(low.c.iter().zip(&b.c).map(|(x, y)| mul(vec![x.clone(), y.clone()])).collect()))))
            }
            // 内積（はめ込んだ空間の、ふつうの内積）
            (1, 1) if a.up == b.up && a.c.len() == b.c.len() => Ok(Val::scalar(add(a.c.iter().zip(&b.c).map(|(x, y)| mul(vec![x.clone(), y.clone()])).collect()))),
            // X·∇Y
            (1, 2) if a.up == [true] && !b.up[0] => self.contract(b, a),
            // ヤコビ行列とベクトル
            (2, 1) if a.up == [true, false] && a.c.len() % b.c.len() == 0 => Ok(Val::vector(a.c.chunks(b.c.len()).map(|r| self.fit(&add(r.iter().zip(&b.c).map(|(x, y)| mul(vec![x.clone(), y.clone()])).collect()))).collect())),
            _ => Err("この 2 つの積は、まだ読めません".into()),
        }
    }

    /// 字句 `k` からの因子 1 つと、その次の字句
    fn factor(&self, s: &Scan, k: usize, b: usize) -> R<(Val, usize)> {
        let (v, mut end) = self.plain_factor(s, k, b)?;
        // 累乗
        if s.tok(end) == Some(&Tok::Caret) && end < b && v.is_scalar() {
            let e = s.close(end + 1).filter(|e| *e < b && s.tok(end + 1) == Some(&Tok::LParen)).ok_or("指数を読めません")?;
            let p = self.text(&s.chars(s.end(end + 1), s.start(e)))?;
            return Ok((Val::scalar(pow(v.c[0].clone(), p)), e + 1));
        }
        let mut v = v;
        // 値の後ろの点 (1,2)・形式に入れるベクトル (X,Y)
        while s.tok(end) == Some(&Tok::LParen) && end < b && !self.own_call(s, k) {
            let Some(e) = s.close(end).filter(|e| *e < b) else { break };
            let args = s.arguments(end, e);
            if !v.is_scalar() && v.up.iter().all(|u| !u) && args.len() == v.up.len() && args.iter().all(|a| self.is_vector(a)) {
                for a in &args {
                    v = self.contract(&v, &self.within(a)?)?;
                }
                end = e + 1;
                continue;
            }
            let worked = self.worked(s, k, end);
            // K(v)・R_{1212}(y) の括弧が座標の文字だけなら、「その座標の関数」と書いただけ
            if worked && args.iter().all(|a| self.chart.names.contains(&unwritten(a.trim()))) && args.len() < self.chart.n() {
                end = e + 1;
                continue;
            }
            let point = if worked { self.point(&args)? } else { None };
            let Some(p) = point else { break };
            v = self.put(&v, &p)?;
            end = e + 1;
        }
        Ok((v, end))
    }

    /// 因子 k..end が、この段の計算した値（後ろの括弧を点と読む）か
    fn worked(&self, s: &Scan, k: usize, end: usize) -> bool {
        (k..end).any(|j| match s.tok(j) {
            Some(Tok::Op(o)) => matches!(o.as_str(), "bdiff" | "backdiff" | "grad"),
            Some(Tok::LBracket) => true,
            Some(Tok::Var(v)) => is_field(self.sheet, v) || christoffel(s, j, self.sheet).is_some() || self.indexable(s, j) || curvature::curved(self.sheet, v).is_some(),
            _ => false,
        })
    }

    /// 字句 `k` の名前が、自分で引数の括弧を読んだか
    fn own_call(&self, s: &Scan, k: usize) -> bool {
        // X(f)(1,2) の (f) は、X の引数でなく、掛ける関数。後ろの括弧は点
        let acts = |v: &str| vector_function(self.sheet, v).is_some_and(|f| f.0.len() > 1) && s.close(k + 1).is_some_and(|e| s.arguments(k + 1, e).len() == 1 && s.tok(e + 1) == Some(&Tok::LParen));
        self.curved_at(s, k).is_none() && !curvature::on_fields(s, k, self.sheet) && var(s, k).is_some_and(|v| !acts(v) && (vector_function(self.sheet, v).is_some() || is_scalar_function(self.sheet, v)) && s.tok(k + 1) == Some(&Tok::LParen))
    }

    fn is_vector(&self, text: &str) -> bool {
        Scan::new(text).is_some_and(|s| self.sum(&s, 0, s.len_tokens()).is_ok_and(|v| v.up == [true]))
    }

    fn within(&self, text: &str) -> R<Val> {
        let s = Scan::new(text).ok_or("式を読めません")?;
        self.sum(&s, 0, s.len_tokens())
    }

    /// 点の成分（座標の数だけの式か、ベクトル 1 つ）。まだ決まっていない 1 文字 $p$ は、座標そのもの
    fn point(&self, args: &[String]) -> R<Option<Vec<Term>>> {
        let n = self.chart.n();
        if args.len() == n && n > 1 {
            return args.iter().map(|a| self.within(a).and_then(|v| if v.is_scalar() { Ok(v.c[0].clone()) } else { Err("点の成分は、数にしてください".into()) })).collect::<R<Vec<_>>>().map(Some);
        }
        let [one] = args else { return Ok(None) };
        if self.free_point(one) {
            return Ok(Some(self.symbols()));
        }
        let name = unwritten(one.trim());
        let free = Scan::new(one).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_)))) && !taken(self.sheet, &name) && !self.chart.names.contains(&name);
        if free && n > 1 {
            return Ok(Some(self.chart.names.iter().map(|v| Term::Sym(v.clone())).collect()));
        }
        let v = self.within(one)?;
        Ok((v.c.len() == n && (v.up == [true] || n == 1)).then_some(v.c))
    }

    /// 座標に点の成分を入れる（同時に）
    fn put(&self, v: &Val, p: &[Term]) -> R<Val> {
        let names = &self.chart.names;
        if p.iter().zip(names).all(|(t, n)| *t == Term::Sym(n.clone())) {
            return Ok(v.clone());
        }
        v.map(|t| {
            let mut t = t.clone();
            for (k, n) in names.iter().enumerate() {
                t = self.calc.put(&t, n, &Term::Sym(format!("#at{k}")))?;
            }
            for (k, x) in p.iter().enumerate() {
                t = self.calc.put(&t, &format!("#at{k}"), x)?;
            }
            Ok(t)
        })
    }

    /// 数の式の文の値
    fn text(&self, text: &str) -> R<Term> {
        let t = formula::read(text.trim(), &self.calc)?;
        if t.has_division_by_zero() {
            return Err("0 で割る形になるので、値がありません".into());
        }
        Ok(t)
    }

    fn symbols(&self) -> Vec<Term> {
        self.chart.names.iter().map(|v| Term::Sym(v.clone())).collect()
    }

    /// 決めた関数の、引数 `at` での値（ベクトルなら成分ごと。`primes` 回微分してから）
    fn applied(&self, name: &str, at: &[Term], primes: usize) -> R<Vec<Term>> {
        self.used.borrow_mut().insert(name.into());
        let letters: Vec<String> = (0..at.len()).map(|k| format!("#in{k}")).collect();
        let env: Vec<(String, Term)> = letters.iter().map(|l| (l.clone(), Term::Sym(l.clone()))).collect();
        let e = Expr::Apply { name: name.into(), primes: 0, args: letters.iter().map(|l| Expr::Var(l.clone())).collect() };
        let t = self.calc.term(&e, &env)?;
        let parts = components(&t).unwrap_or_else(|| vec![t]);
        parts.into_iter().map(|t| {
            let mut t = self.calc.diff_n(&t, &letters[0], primes)?;
            for (l, a) in letters.iter().zip(at) {
                t = self.calc.put(&t, l, a)?;
            }
            Ok(t)
        }).collect()
    }

    /// 関数 `name` の引数が、この座標のものか（極座標の (r, θ) と直交座標の (x, y) を、並びだけで入れ替えない）
    fn fits(&self, name: &str) -> R<()> {
        let round = |v: &[String]| v.iter().any(|a| matches!(unwritten(a).as_str(), "r" | "theta" | "phi"));
        match function(self.sheet, name) {
            Some((a, _)) if a.len() == self.chart.n() && a.len() > 1 && round(&a) != round(&self.chart.names) => Err(format!("{}({}) の引数が、座標 ({}) と違います（同じ座標で書いてください）", screen_name(name), a.iter().map(|a| screen_name(&unwritten(a))).collect::<Vec<_>>().join(", "), self.chart.listed())),
            _ => Ok(()),
        }
    }

    /// ベクトル場 `name` の、座標の点での値
    fn field(&self, name: &str) -> R<Val> {
        self.fits(name)?;
        let v = Val::vector(self.applied(name, &self.symbols(), 0)?);
        self.sized(&v)?;
        Ok(v)
    }

    /// 添字の無い ∇ などの相手: 名前だけのもの（ベクトル場・関数・計量）か、因子。後ろの点は、微分した後に入れる
    fn target(&self, s: &Scan, k: usize, b: usize) -> R<(Val, usize, Option<Vec<Term>>)> {
        if let Some(v) = var(s, k) {
            let call = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1)).flatten().filter(|e| *e < b);
            let known = is_field(self.sheet, v) || function(self.sheet, v).is_some_and(|f| f.0.len() == self.chart.n()) && v != "g";
            if known {
                self.fits(v)?;
                let c = self.applied(v, &self.symbols(), 0)?;
                let v = if is_field(self.sheet, v) { Val::vector(c) } else { Val::scalar(c[0].clone()) };
                let Some(e) = call else { return Ok((v, k + 1, None)) };
                if let Some(p) = self.point(&s.arguments(k + 1, e))? {
                    return Ok((v, e + 1, Some(p)));
                }
                return Ok((v, k + 1, None));
            }
        }
        let (v, end) = self.factor(s, k, b)?;
        Ok((v, end, None))
    }

    /// 添字つきのもの `V^(j)`・`g_(ij)`・`∇_i V^(j)`: 成分の表と、書いた添字
    fn indexed(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, Vec<(String, bool)>, usize)>> {
        if let Some(up) = slanted_nabla(s, k).filter(|_| k + 4 < b) {
            let Some(l) = label(s, k + 2).filter(|l| self.unset(l) || self.number(l).is_ok()) else { return Ok(None) };
            let below = match self.indexed(s, k + 4, b)? {
                Some(v) => Some(v),
                None if names::slope_of(s, k, self.sheet) => self.plain_function(s, k + 4)?.map(|(v, end)| (v, Vec::new(), end)),
                None if s.tok(k + 4) == Some(&Tok::LParen) => self.bracketed(s, k + 4, b)?,
                None => None,
            };
            let Some((v, slots, end)) = below else { return Ok(None) };
            let key = if s.tok(k + 4) == Some(&Tok::LParen) { format!("∇({})", s.chars(s.start(k + 4), s.end(end - 1))) } else { String::new() } + &format!("∇{}", (k + 4..end).filter_map(|j| match s.tok(j) {
                Some(Tok::Op(o)) if o == "bdiff" => Some("∇".to_string()),
                Some(Tok::Op(o)) if o == "backdiff" => Some("∇^".to_string()),
                Some(Tok::Var(v)) if !number_letter(v) || j + slots.len() < end && matches!(s.tok(j + 1), Some(Tok::Sub | Tok::Caret)) => Some(split(v).0.to_string()),
                Some(Tok::Sub) => Some("_".into()),
                Some(Tok::Caret) => Some("^".into()),
                _ => None,
            }).collect::<String>());
            let known = self.kept.borrow().get(&key).cloned();
            let v = match known {
                Some(v) => v,
                None => {
                    let v = self.nabla(&v)?;
                    self.kept.borrow_mut().insert(key, v.clone());
                    v
                }
            };
            return Ok(Some((v, std::iter::once((l, up)).chain(slots).collect(), end)));
        }
        // [∇_i, ∇_j]T
        if s.tok(k) == Some(&Tok::LBracket) && is_op(s, k + 1, "bdiff") && s.close(k + 2) == Some(k + 4) && s.tok(k + 5) == Some(&Tok::Comma) && is_op(s, k + 6, "bdiff") && s.close(k + 7) == Some(k + 9) && s.tok(k + 10) == Some(&Tok::RBracket) && k + 11 < b {
            let (Some(i), Some(j)) = (label(s, k + 3), label(s, k + 8)) else { return Ok(None) };
            let inner = match self.indexed(s, k + 11, b)? {
                Some(v) => Some(v),
                None => self.plain_function(s, k + 11)?.map(|(v, end)| (v, Vec::new(), end)),
            };
            let Some((v, slots, end)) = inner else { return Ok(None) };
            return Ok(Some((self.swapped(&v)?, [(i, false), (j, false)].into_iter().chain(slots).collect(), end)));
        }
        if let Some((slots, end)) = braces(s, k, self.sheet) {
            let g = self.gamma()?;
            let v = Val { up: vec![true, false, false], c: self.all(3).iter().map(|a| g[a[0]][a[1]][a[2]].clone()).collect() };
            return Ok(Some((v, slots, end)));
        }
        if !self.indexable(s, k) {
            return Ok(None);
        }
        let name = split(var(s, k).unwrap_or_default()).0;
        let (slots, end) = placed(s, k);
        // 上を先に
        let slots: Vec<(String, bool)> = slots.iter().filter(|x| x.1).chain(slots.iter().filter(|x| !x.1)).cloned().collect();
        let v = match name {
            _ if self.is_changed(name) => self.changed(name, slots.len())?.ok_or_else(|| format!("{} の添字の数が違います", screen_name(name)))?,
            "g" => self.metric(),
            "R" | "Ric" | "Riem" => match slots.len() {
                4 => self.curvature()?,
                2 => self.ricci()?,
                _ => return Err("曲率 R の添字は、4 つか 2 つにしてください".into()),
            },
            _ if christoffel(s, k, self.sheet).is_some() => {
                let g = self.gamma()?;
                Val { up: vec![true, false, false], c: self.all(3).iter().map(|a| g[a[0]][a[1]][a[2]].clone()).collect() }
            }
            _ => match self.tensor(name)? {
                Some(v) => v,
                None => self.field(name)?,
            },
        };
        if v.up.len() != slots.len() {
            return Err(format!("{} の添字は {} 個にしてください", screen_name(name.trim_end_matches(|c: char| c.is_ascii_digit())), v.up.len()));
        }
        Ok(Some((v, slots, end)))
    }

    fn metric(&self) -> Val {
        Val { up: vec![false, false], c: self.chart.metric.concat() }
    }

    fn plain_factor(&self, s: &Scan, k: usize, b: usize) -> R<(Val, usize)> {
        // 番号の付いた速さ・分数で書いた番号の微分・δ
        if let Some(v) = curves::speed(s, k).filter(|v| self.curve.is_some() && v.end <= b) {
            let c = self.velocity(&v.curve, v.primes)?;
            return Ok((Val::scalar(c.c[self.number(&v.label)?].clone()), v.end));
        }
        if let Some(p) = changes::partial(s, k).filter(|p| p.end <= b) {
            return self.partial_value(s, &p, b);
        }
        if let Some((names, end)) = names::kronecker(s, k).filter(|x| x.1 <= b) {
            return Ok((self.kronecker_at(&names)?, end));
        }
        // 添字の成分
        if let Some((v, slots, end)) = self.indexed(s, k, b)? {
            // 上げ下げした表は、番号を除いた文ごとに覚える
            let name = (k..end).filter(|j| !matches!(s.tok(*j), Some(Tok::Var(v)) if number_letter(v)) || slots.is_empty()).filter_map(|j| match s.tok(j) {
                Some(Tok::Op(o)) => Some(o.clone()),
                Some(Tok::Var(v)) => Some(split(v).0.to_string()),
                _ => None,
            }).collect::<Vec<_>>().join(" ");
            let mark = if var(s, k).is_some_and(|v| changes::plain_name(v).is_some()) { "~" } else { "" };
            return Ok((Val::scalar(self.component(&v, &slots, &format!("{mark}{name}"))?), end));
        }
        if let Some(kind) = self.curved_at(s, k) {
            return Ok((self.named_curvature(kind)?, k + 1));
        }
        // 行列で書いた成分 Ric=⟦…⟧・g=⟦…⟧ は、下付きの番号 2 つの表
        if s.tok(k) == Some(&Tok::LMat) && has_metric(self.sheet) {
            let e = s.close(k).filter(|e| *e < b).ok_or("行列が閉じていません")?;
            let n = self.chart.n();
            let rows = names::cells(&s.chars(s.start(k), s.end(e))).filter(|r| r.len() == n && r.iter().all(|r| r.len() == n)).ok_or_else(|| format!("行列の大きさが、座標 ({}) の数 {n} と違います", self.chart.listed()))?;
            let c = rows.iter().flatten().map(|t| self.within(t).and_then(|v| if v.is_scalar() { Ok(v.c[0].clone()) } else { Err("行列の成分は、数にしてください".into()) })).collect::<R<Vec<_>>>()?;
            return Ok((Val { up: vec![false, false], c }, e + 1));
        }
        if let Some(v) = self.volume(s, k, b)? {
            return Ok(v);
        }
        if let Some(v) = self.function_of(s, k, b)? {
            return Ok(v);
        }
        let paren = |k: usize| (s.tok(k) == Some(&Tok::LParen)).then(|| s.close(k)).flatten().filter(|e| *e < b);
        if let Some(Tok::Op(o)) = s.tok(k) {
            let e = paren(k + 1);
            match (o.as_str(), e) {
                ("bdiff", Some(e)) => {
                    if curves::undecided(s, k + 2, self.sheet) && e == k + 4 && matches!(self.curve, Some(curves::Curve::Free(_))) {
                        return if curves::undecided(s, e + 1, self.sheet) && var(s, e + 1) == var(s, k + 2) { Ok((self.acceleration()?, e + 3)) } else { Err("決めていない曲線の速さに沿った微分は、その速さ自身にだけ使えます".into()) };
                    }
                    let numbered = |l: String| self.chart.names.iter().position(|n| *n == l).or_else(|| self.index.borrow().get(&l).copied());
                    let named = label(s, k + 2).filter(|_| e == k + 3).and_then(numbered);
                    let x = match named {
                        Some(i) => self.basis(i),
                        None => self.sum(s, k + 2, e)?,
                    };
                    let (v, end, p) = self.target(s, e + 1, b)?;
                    if v.up == [true] && (e + 1..end).chain(k..e).any(|j| s.tok(j) == Some(&Tok::Prime)) {
                        return Ok((self.moving(s, e + 1, end, None)?, end));
                    }
                    let v = self.along(&x, &v)?;
                    return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
                }
                // 計量のラプラシアン
                ("lap", _) if has_metric(self.sheet) => {
                    let (v, end, p) = self.target(s, k + 1, b)?;
                    let v = self.laplacian(&v)?;
                    return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
                }
                ("grad", _) => {
                    let (v, end, p) = self.target(s, k + 1, b)?;
                    let v = self.nabla(&v)?;
                    // 関数の勾配は、計量で上げる
                    let v = if v.up.len() == 1 { self.moved(&v, 0)? } else { v };
                    return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
                }
                ("sum" | "sumset", Some(e)) => {
                    let args = if endless(s, k) { vec![String::new(), "1".into(), String::new()] } else { s.arguments(k + 1, e) };
                    let ([_, lo, hi], Some(l)) = (&args[..], label(s, k + 2)) else { return Err("和の書き方が違います".into()) };
                    let whole = |t: &str| t.trim().parse::<usize>().ok();
                    let hi = whole(hi).unwrap_or(self.chart.n());
                    if whole(lo) != Some(1) || hi != self.chart.n() {
                        return Err(format!("添字の和は、1 から座標の数 {} までにしてください", self.chart.n()));
                    }
                    let mut out = Vec::new();
                    for i in 0..hi {
                        let before = self.index.borrow_mut().insert(l.clone(), i);
                        let v = self.term(s, e + 1, b);
                        let mut now = self.index.borrow_mut();
                        now.remove(&l);
                        if let Some(o) = before {
                            now.insert(l.clone(), o);
                        }
                        drop(now);
                        let v = v?;
                        if !v.is_scalar() {
                            return Err("添字の式の項は、成分（数）にしてください".into());
                        }
                        out.push(v.c[0].clone());
                    }
                    return Ok((Val::scalar(add(out)), b));
                }
                ("diff", Some(e)) => {
                    let args = s.arguments(k + 1, e);
                    let l = label(s, k + 2).ok_or("微分する文字を読めません")?;
                    // 後ろに何も無い ∂_θ・∂_k は、座標の向きのベクトル
                    if e + 1 >= b && args.len() == 1 {
                        let i = self.number(&l)?;
                        return Ok((self.basis(i), e + 1));
                    }
                    let times = args.get(1).map_or(Ok(1), |n| n.trim().parse::<usize>().map_err(|_| "微分の回数は、数で書いてください".to_string()))?;
                    // 番号の ∂_i は、すぐ右の 1 つに。文字の ∂_x・d/dt は、項の終わりまで
                    let numbered = !self.chart.names.contains(&l) && (self.index.borrow().contains_key(&l) || self.number(&l).is_ok());
                    let (v, end) = if numbered || self.indexed(s, e + 1, b)?.is_some() { self.factor(s, e + 1, self.one_function(s, e + 1, b))? } else { (self.product(s, e + 1, b)?, b) };
                    if numbered && self.change.is_some() {
                        let i = self.number(&l)?;
                        return Ok(((0..times).try_fold(v, |v, _| v.map(|t| self.slope(t, false, i)))?, end));
                    }
                    let by = if numbered { self.chart.names[self.number(&l)?].clone() } else { l };
                    return Ok((v.map(|t| self.calc.diff_n(t, &by, times))?, end));
                }
                ("lim", Some(e)) => {
                    let args = s.arguments(k + 1, e);
                    let (h, to) = (unwritten(args[0].trim()), args.get(1).ok_or("極限の書き方が違います")?);
                    let side = match args.get(2).map(|a| a.trim()) {
                        None | Some("0") => 0,
                        Some(a) if a.starts_with('-') || a.starts_with('−') => -1,
                        Some(_) => 1,
                    };
                    let a = self.text(to)?;
                    let v = self.product(s, e + 1, b)?;
                    return Ok((v.map(|t| self.calc.limit(&self.calc.simple(t), &h, &a, side))?, b));
                }
                ("at", Some(e)) => {
                    let args = s.arguments(k + 1, e);
                    let mut v = self.within(&args[0])?;
                    for p in args[1..].chunks(2) {
                        let [n, a] = p else { return Err("点での値の書き方が違います".into()) };
                        let a = self.text(a)?;
                        v = v.map(|t| self.calc.put(t, &unwritten(n.trim()), &a))?;
                    }
                    return Ok((v, e + 1));
                }
                // 入れる向き [v]
                ("gauss", Some(e)) => {
                    let v = self.sum(s, k + 2, e)?;
                    return if v.up == [true] { Ok((v, e + 1)) } else { self.chunk(s, k, b) };
                }
                // (dω)_{(2,3)}
                ("falling", Some(e)) => {
                    let args = s.arguments(k + 1, e);
                    let v = self.within(&args[0])?;
                    let p = self.point(&args[1..])?.ok_or("点の成分の数が、座標の数と違います")?;
                    return Ok((self.put(&v, &p)?, e + 1));
                }
                _ => {}
            }
        }
        // D/dt
        if let Some((own, t, next)) = covariant_ratio(s, k, self.sheet) {
            let (a, end) = match own {
                Some((a, e)) => ((a, e), next),
                None => {
                    let end = self.factor(s, next, b)?.1;
                    ((next, end), end)
                }
            };
            return Ok((self.moving(s, a.0, a.1, Some(&t))?, end));
        }
        // (X·∇)Y・(X·∇Y)
        if s.tok(k) == Some(&Tok::LParen) {
            if let Some(e) = paren(k).filter(|e| *e >= k + 4 && is_op(s, *e - 1, "grad") && s.tok(*e - 2) == Some(&Tok::Star)) {
                let x = self.sum(s, k + 1, e - 2)?;
                let (v, end, p) = self.target(s, e + 1, b)?;
                let v = self.along(&x, &v)?;
                return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
            }
        }
        if let Some((x, next)) = slanted(s, k, self.sheet) {
            let x = self.field(&x)?;
            let (v, end, p) = self.target(s, next, b)?;
            let v = self.along(&x, &v)?;
            return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
        }
        if var(s, k) == Some("cal_L") && s.tok(k + 1) == Some(&Tok::Sub) {
            let e = s.close(k + 2).filter(|e| *e < b).ok_or("リー微分の向きを読めません")?;
            let x = self.sum(s, k + 3, e)?;
            let (v, end, p) = self.target(s, e + 1, b)?;
            let v = self.lie(&x, &v)?;
            return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
        }
        // [X,Y]
        if s.tok(k) == Some(&Tok::LBracket) {
            let e = s.close(k).filter(|e| *e < b && s.tok(*e) == Some(&Tok::RBracket)).ok_or("[ ] を読めません")?;
            let args = s.arguments(k, e);
            // 入れる向き [v]
            if let [v] = &args[..] {
                return self.within(v).and_then(|v| if v.up == [true] { Ok((v, e + 1)) } else { Err("[ ] の中は、ベクトルにしてください".into()) });
            }
            let [x, y] = &args[..] else { return Err("[X, Y] は、2 つのベクトル場で書いてください".into()) };
            let made = self.lie(&self.within(x)?, &self.within(y)?)?;
            // [X,Y]f・[X,Y](f): 関数に掛ける
            if var(s, e + 1).is_some_and(|f| e + 1 < b && is_scalar_function(self.sheet, f)) {
                let (f, end, p) = self.target(s, e + 1, b)?;
                let v = self.along(&made, &f)?;
                return Ok((if let Some(p) = p { self.put(&v, &p)? } else { v }, end));
            }
            if let Some(c) = (e + 1 < b && s.tok(e + 1) == Some(&Tok::LParen)).then(|| s.close(e + 1)).flatten().filter(|c| *c < b) {
                if let [f] = &s.arguments(e + 1, c)[..] {
                    if let Some(f) = (!self.point_name(f)).then(|| self.function_or(f)).transpose()?.filter(Val::is_scalar) {
                        return Ok((self.along(&made, &f)?, c + 1));
                    }
                }
            }
            return Ok((made, e + 1));
        }
        // X·∇f
        if let Some(v) = var(s, k) {
            if let Some(end) = self.jacobian_head(s, k, b)? {
                return Ok(end);
            }
            let starred = s.tok(k + 1) == Some(&Tok::Caret) && var(s, k + 3) == Some("∗");
            if starred || family(self.sheet, v).is_some() {
                if let Some(r) = self.pullback(s, k, b)? {
                    return Ok(r);
                }
            }
            if let Some(end) = self.vector_name(s, k, b, v)? {
                return Ok(end);
            }
            // 形式の名前
            if v != "d" && self.book.is_form(&written(v)) {
                if let Some(w) = self.form(s, k, k + 1)? {
                    return Ok((w, k + 1));
                }
            }
            if v == "g" && has_metric(self.sheet) && !self.scalar_named("g") {
                return Ok((self.metric(), k + 1));
            }
            // (dφ_{-t})Y(q): 名前の d は、括弧の中で読む
        }
        if let (Some(Tok::LParen), Some(e)) = (s.tok(k), paren(k)) {
            let args = s.arguments(k, e);
            if args.len() > 1 {
                let c = args.iter().map(|a| self.within(a).and_then(|v| if v.is_scalar() { Ok(v.c[0].clone()) } else { Err("組の成分は、数にしてください".into()) })).collect::<R<Vec<_>>>()?;
                return Ok((Val::vector(c), e + 1));
            }
            // (dφ_{-t})Y(φ_t(p))
            if var(s, k + 1) == Some("d") && var(s, k + 2).is_some_and(|f| self.is_map(f)) {
                return self.pushed(s, k, e, b);
            }
            if self.special(s, k + 1, e) {
                return Ok((self.sum(s, k + 1, e)?, e + 1));
            }
        }
        self.chunk(s, k, b)
    }

    /// 曲線に沿った共変微分 $\frac{D}{dt}V$（$V$ は字句 a..b。曲線は、行の中の曲線の名前）
    fn moving(&self, s: &Scan, a: usize, b: usize, by: Option<&str>) -> R<Val> {
        let n = self.chart.n();
        // 決めていない曲線の ∇_(γ')γ'
        if matches!(&self.curve, Some(curves::Curve::Free(c)) if b == a + 2 && var(s, a) == Some(c)) {
            return self.acceleration();
        }
        let curve = (0..s.len_tokens()).find_map(|k| var(s, k).filter(|v| vector_function(self.sheet, v).is_some_and(|f| f.0.len() == 1 && f.1 == n) && s.tok(k + 1) == Some(&Tok::Prime)).map(String::from));
        let mut known: Vec<String> = self.sheet.lines.iter().filter_map(|l| Some(var(&Scan::new(l.split_once('=')?.0)?, 0)?.to_string())).filter(|v| vector_function(self.sheet, v).is_some_and(|f| f.0.len() == 1 && f.1 == n)).collect();
        let own: Vec<String> = (a..b).filter_map(|k| var(s, k).map(String::from)).collect();
        known.retain(|c| !own.contains(c));
        let c = match (curve, &known[..]) {
            (Some(c), _) => c,
            (None, [one]) => one.clone(),
            _ => return Err(format!("D/dt の曲線が決まりません（座標 ({}) の曲線 c(t) = (…) の行を 1 つ足すか、c′(t) を微分してください）", self.chart.listed())),
        };
        let args = vector_function(self.sheet, &c).map(|f| f.0).unwrap_or_default();
        let t = by.map_or_else(|| unwritten(&args[0]), String::from);
        let time = Term::Sym(t.clone());
        let v = if (a..b).any(|k| s.tok(k) == Some(&Tok::Prime)) && b - a == 2 { Val::vector(self.applied(&c, &[time.clone()], 1)?) } else { self.sum(s, a, b)? };
        if v.up != [true] || v.c.len() != n {
            return Err(format!("D/dt は、座標 ({}) の成分のベクトルに使ってください", self.chart.listed()));
        }
        let (at, speed) = (self.applied(&c, &[time.clone()], 0)?, self.applied(&c, &[time], 1)?);
        let gamma = self.gamma()?;
        let out = (0..n).map(|k| {
            let mut parts = vec![self.calc.diff(&v.c[k], &t)?];
            for i in 0..n {
                for j in 0..n {
                    let g = self.put(&Val::scalar(gamma[k][i][j].clone()), &at)?.c[0].clone();
                    parts.push(mul(vec![g, speed[i].clone(), v.c[j].clone()]));
                }
            }
            Ok(self.fit(&add(parts)))
        }).collect::<R<Vec<_>>>()?;
        Ok(Val::vector(out))
    }

    /// `DY(p)`・`DY`: ヤコビ行列
    fn jacobian_head(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, usize)>> {
        let Some(f) = var(s, k + 1).filter(|f| var(s, k) == Some("D") && !taken(self.sheet, "D") && k + 1 < b && vector_function(self.sheet, f).is_some()) else { return Ok(None) };
        let call = (s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close(k + 2)).flatten().filter(|e| *e < b);
        let n = vector_function(self.sheet, f).map_or(0, |f| f.0.len());
        let at = match call {
            Some(e) => self.place(&s.arguments(k + 2, e), n)?,
            None if n == self.chart.n() => self.symbols(),
            None => return Ok(None),
        };
        Ok(Some((self.jacobian(f, &at)?, call.map_or(k + 2, |e| e + 1))))
    }

    /// 写像の点の引数（`n` 個の式か、ベクトル 1 つか、決まっていない点の名前）
    fn place(&self, args: &[String], n: usize) -> R<Vec<Term>> {
        if args.len() == n {
            // 1 変数の関数の引数
            return args.iter().map(|a| self.within(a).and_then(|v| if v.is_scalar() { Ok(v.c[0].clone()) } else if n == 1 && v.c.len() == 1 { Ok(v.c[0].clone()) } else { Err("引数は、数にしてください".into()) })).collect();
        }
        self.point(args)?.filter(|p| p.len() == n).ok_or_else(|| "引数の数が違います".into())
    }

    fn jacobian(&self, f: &str, at: &[Term]) -> R<Val> {
        let letters: Vec<String> = (0..at.len()).map(|k| format!("#j{k}")).collect();
        let y = self.applied(f, &letters.iter().map(|l| Term::Sym(l.clone())).collect::<Vec<_>>(), 0)?;
        self.slopes(&y, &letters, at)
    }

    /// 成分 `y`（文字 `letters` の式）のヤコビ行列の、点 `at` での値
    fn slopes(&self, y: &[Term], letters: &[String], at: &[Term]) -> R<Val> {
        let mut c = Vec::new();
        for t in y {
            for l in letters {
                let mut d = self.calc.diff(t, l)?;
                for (l, a) in letters.iter().zip(at) {
                    d = self.calc.put(&d, l, a)?;
                }
                c.push(d);
            }
        }
        Ok(Val { up: vec![true, false], c })
    }

    /// ベクトルの値の名前: 場 `X`・`X(1,2)`・`X(h)`・曲線 `c''(t)`・決まったベクトル `a`
    fn vector_name(&self, s: &Scan, k: usize, b: usize, v: &str) -> R<Option<(Val, usize)>> {
        let after = s.after_primes(k);
        let primes = after - k - 1;
        let call = (s.tok(after) == Some(&Tok::LParen)).then(|| s.close(after)).flatten().filter(|e| *e < b);
        let Some((args, m)) = vector_function(self.sheet, v) else {
            let Some(c) = constant_vector(self.sheet, v).filter(|_| primes == 0) else { return Ok(None) };
            self.used.borrow_mut().insert(v.into());
            return Ok(Some((Val::vector(c.iter().map(|t| self.text(t)).collect::<R<_>>()?), k + 1)));
        };
        if let Some(e) = call {
            let given = s.arguments(after, e);
            let alone = given.len() == 1 && (args.len() > 1 || is_field(self.sheet, v) && Scan::new(&given[0]).is_some_and(|a| a.len_tokens() == 1 && var(&a, 0).is_some_and(|f| is_scalar_function(self.sheet, f))));
            // X(h)・X(ω(Y)): 関数に掛ける
            if alone && args.len() == m && primes == 0 && !self.point_name(&given[0]) {
                let f = self.function_or(&given[0])?;
                if f.is_scalar() {
                    return Ok(Some((self.along(&self.field(v)?, &f)?, e + 1)));
                }
            }
            if primes > 0 && args.len() != 1 {
                return Err(format!("{}′ は、1 変数の関数に使ってください", screen_name(v)));
            }
            let at = self.place(&given, args.len())?;
            return Ok(Some((Val::vector(self.applied(v, &at, primes)?), e + 1)));
        }
        if primes > 0 && args.len() == 1 {
            return Ok(Some((Val::vector(self.applied(v, &[Term::Sym(unwritten(&args[0]))], primes)?), after)));
        }
        if args.len() != m || primes > 0 {
            return Err(format!("{} は関数です。引数を書いてください", screen_name(v)));
        }
        let x = self.field(v)?;
        // Xf: すぐ右の関数 1 つに掛ける
        if let Some(f) = var(s, k + 1).filter(|f| k + 1 < b && is_scalar_function(self.sheet, f)) {
            self.used.borrow_mut().insert(f.into());
            let (f, end, p) = self.target(s, k + 1, b)?;
            let v = self.along(&x, &f)?;
            return Ok(Some((if let Some(p) = p { self.put(&v, &p)? } else { v }, end)));
        }
        Ok(Some((x, k + 1)))
    }

    fn point_name(&self, text: &str) -> bool {
        Scan::new(text).is_some_and(|s| s.len_tokens() == 1 && var(&s, 0).is_some_and(|v| !self.chart.names.iter().any(|n| n == v) && (!taken(self.sheet, v) || constant_vector(self.sheet, v).is_some())))
    }

    /// 引数を書かない関数の名前も読む
    fn function_or(&self, text: &str) -> R<Val> {
        let s = Scan::new(text).ok_or("式を読めません")?;
        self.sum(&s, 0, s.len_tokens())
    }

    fn is_map(&self, f: &str) -> bool {
        family(self.sheet, f).is_some() || vector_function(self.sheet, f).is_some_and(|x| x.0.len() == x.1)
    }

    /// 写像 $F$・$\varphi_t$（字句 `k` から）の、座標の文字での成分と、次の字句
    fn mapping(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Vec<Term>, usize)>> {
        let Some(f) = var(s, k) else { return Ok(None) };
        if let Some((t, args, parts)) = family(self.sheet, f) {
            let Some(e) = (s.tok(k + 1) == Some(&Tok::Sub)).then(|| s.close(k + 2)).flatten().filter(|e| *e < b) else { return Ok(None) };
            if args.len() != self.chart.n() || parts.len() != args.len() {
                return Err("流れの写像の引数と成分の数が、座標の数と違います".into());
            }
            self.used.borrow_mut().insert(f.into());
            let at = self.text(&s.chars(s.end(k + 2), s.start(e)))?;
            let y = parts.iter().map(|p| {
                let mut y = self.calc.put(&self.text(p)?, &t, &Term::Sym("#now".into()))?;
                for (j, a) in args.iter().enumerate() {
                    y = self.calc.put(&y, a, &Term::Sym(format!("#m{j}")))?;
                }
                for (j, v) in self.symbols().iter().enumerate() {
                    y = self.calc.put(&y, &format!("#m{j}"), v)?;
                }
                self.calc.put(&y, "#now", &at)
            }).collect::<R<Vec<_>>>()?;
            return Ok(Some((y, e + 1)));
        }
        if vector_function(self.sheet, f).is_some_and(|x| x.0.len() == x.1) {
            return Ok(Some((self.field(f)?.c, k + 1)));
        }
        Ok(None)
    }

    /// 引き戻し `F^(∗) ω`・`φ_(t)^(∗) ω` と、流れの点 `φ_(t)(p)`
    fn pullback(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, usize)>> {
        let Some((y, next)) = self.mapping(s, k, b)? else { return Ok(None) };
        let starred = s.tok(next) == Some(&Tok::Caret) && (var(s, next + 2) == Some("∗") && s.close(next + 1) == Some(next + 3) && next + 3 < b);
        if !starred {
            if family(self.sheet, var(s, k).unwrap_or_default()).is_none() {
                return Ok(None);
            }
            let e = (s.tok(next) == Some(&Tok::LParen)).then(|| s.close(next)).flatten().filter(|e| *e < b).ok_or("流れの写像の点を書いてください")?;
            let p = self.place(&s.arguments(next, e), self.chart.n())?;
            return Ok(Some((self.put(&Val::vector(y), &p)?, e + 1)));
        }
        let (w, end, _) = self.target(s, next + 4, b)?;
        self.sized(&w)?;
        if w.up.iter().any(|u| *u) {
            return Err("引き戻し F^* は、関数と形式に使ってください".into());
        }
        let moved = self.put(&w, &y)?;
        let j = self.slopes(&y, &self.chart.names, &self.symbols())?;
        let n = self.chart.n();
        let c = self.all(w.up.len()).iter().map(|at| {
            let parts = self.all(w.up.len()).iter().map(|from| {
                let mut f = vec![moved.c[self.offset(from)].clone()];
                f.extend(from.iter().zip(at).map(|(a, i)| j.c[a * n + i].clone()));
                mul(f)
            }).collect();
            self.fit(&add(parts))
        }).collect();
        Ok(Some((Val { up: w.up, c }, end)))
    }

    /// `(d φ_(-t))Y(q)`: q での微分を、q でのベクトルに
    fn pushed(&self, s: &Scan, k: usize, e: usize, b: usize) -> R<(Val, usize)> {
        let (y, next) = self.mapping(s, k + 2, e)?.ok_or("写像の微分を読めません")?;
        let field = var(s, e + 1).filter(|v| e + 1 < b && is_field(self.sheet, v)).ok_or("写像の微分 dφ のすぐ右に、点を書いたベクトル場を置いてください")?;
        let to = (s.tok(e + 2) == Some(&Tok::LParen)).then(|| s.close(e + 2)).flatten().filter(|t| *t < b && next == e).ok_or("写像の微分 dφ のベクトルの点を書いてください")?;
        let at = self.place(&s.arguments(e + 2, to), self.chart.n())?;
        let j = self.slopes(&y, &self.chart.names, &at)?;
        Ok((self.times(&j, &Val::vector(self.applied(field, &at, 0)?))?, to + 1))
    }

    /// 字句 a..b が微分形式なら、その成分（反対称な表）
    fn form(&self, s: &Scan, a: usize, b: usize) -> R<Option<Val>> {
        let own = |k: usize| matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "bdiff" | "lim" | "at" | "diff" | "falling" | "grad" | "sum")) || s.tok(k) == Some(&Tok::Caret) && var(s, k + 2) == Some("∗") || self.indexable(s, k) || curves::speed(s, k).is_some() || changes::partial(s, k).is_some() || var(s, k) == Some("cal_L") || covariant_ratio(s, k, self.sheet).is_some() || var(s, k).is_some_and(|v| family(self.sheet, v).is_some());
        if (a..b).any(own) {
            return Ok(None);
        }
        let text = s.chars(s.start(a), s.end(b - 1));
        // ω(X)・dω(X,Y) は、読んでから入れる
        let mut cut = b;
        if s.tok(b - 1) == Some(&Tok::RParen) {
            if let Some(o) = (a + 1..b).find(|k| s.tok(*k) == Some(&Tok::LParen) && s.close(*k) == Some(b - 1)) {
                if s.arguments(o, b - 1).iter().all(|x| self.is_vector(x)) {
                    cut = o;
                }
            }
        }
        let head = if cut < b { s.chars(s.start(a), s.end(cut - 1)) } else { text };
        if !self.book.is_form(&head) {
            return Ok(None);
        }
        let f = self.book.read(&head)?;
        if f.mixed || f.degree == 0 && f.terms.len() > 1 {
            return Ok(None);
        }
        let mut v = Val { up: vec![false; f.degree], c: vec![Term::zero(); self.chart.n().pow(f.degree as u32)] };
        for (key, coef) in &f.terms {
            let t = self.text(coef)?;
            let at = key.iter().map(|c| self.chart.names.iter().position(|n| *n == c.name()).ok_or_else(|| format!("形式の座標 {} が、座標 ({}) にありません", screen_name(&c.name()), self.chart.listed()))).collect::<R<Vec<_>>>()?;
            if f.tensor {
                v.c[self.offset(&at)] = t;
                continue;
            }
            for (p, minus) in arrangements(at.len()) {
                let to: Vec<usize> = p.iter().map(|i| at[*i]).collect();
                v.c[self.offset(&to)] = if minus { neg(t.clone()) } else { t.clone() };
            }
        }
        if cut < b {
            for x in s.arguments(cut, b - 1) {
                v = self.contract(&v, &self.within(&x)?)?;
            }
        }
        Ok(Some(v))
    }

    /// この段で読むものが、字句 a..b にあるか
    fn special(&self, s: &Scan, a: usize, b: usize) -> bool {
        (a..b).any(|k| self.special_at(s, k, b))
    }

    fn special_at(&self, s: &Scan, k: usize, b: usize) -> bool {
        match s.tok(k) {
            Some(Tok::Var(v)) => {
                vector_function(self.sheet, v).is_some()
                    || constant_vector(self.sheet, v).is_some()
                    || family(self.sheet, v).is_some()
                    || self.indexable(s, k)
                    || slanted(s, k, self.sheet).is_some()
                    || matches!(v.as_str(), "cal_L" | "d")
                    || v == "g" && has_metric(self.sheet)
                    || curvature::curved(self.sheet, v).is_some()
                    || curves::speed(s, k).is_some() && self.curve.is_some()
                    || self.book.is_form(&written(v))
            }
            Some(Tok::Op(o)) => matches!(o.as_str(), "bdiff" | "backdiff" | "grad" | "falling") || o == "diff" && s.close(k + 1).is_some_and(|e| e == k + 3 && e + 1 >= b) || self.numbered_slope(s, k) || o == "lap" && has_metric(self.sheet) || names::kronecker(s, k).is_some() || o == "det" && has_metric(self.sheet) && self.volume(s, k, b).is_ok_and(|v| v.is_some()) || o == "gauss" && s.close(k + 1).is_some_and(|e| self.special(s, k + 2, e) || (k + 2..e).any(|j| s.tok(j) == Some(&Tok::Comma))) || (matches!(o.as_str(), "lim" | "diff" | "at" | "sum") || endless(s, k)) && self.special(s, k + 1, b),
            Some(Tok::LBracket) => true,
            Some(Tok::LParen) if changes::partial(s, k).is_some() || self.curve.is_some() && curves::speed(s, k).is_some() => true,
            // 番号の付いた量・曲率を中に持つ関数
            Some(Tok::Func(_)) if has_metric(self.sheet) => match s.tok(k + 1) {
                Some(Tok::LParen) => self.volume(s, k, b).is_ok_and(|v| v.is_some()) || s.close(k + 1).is_some_and(|e| e < b && self.special(s, k + 2, e)),
                Some(Tok::Func(_) | Tok::Op(_)) => k + 1 < b && self.special_at(s, k + 1, b),
                _ => false,
            },
            // 組
            Some(Tok::LParen) => !matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Caret)) && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1) || covariant_ratio(s, k, self.sheet).is_some(),
            _ => false,
        }
    }

    /// 番号の微分 $\partial_i$（番号の値が決まっているもの）。$\partial_if\,\partial_jf$ の 2 つ目を、知らない文字 $j$ での微分（0）と読まないため
    fn numbered_slope(&self, s: &Scan, k: usize) -> bool {
        is_op(s, k, "diff") && s.close(k + 1) == Some(k + 3) && label(s, k + 2).is_some_and(|l| !self.chart.names.contains(&l) && self.index.borrow().contains_key(&l))
    }

    /// 字句 `k` から始まる、決めた関数 1 つ（引数・累乗まで）の終わりの次。$\partial_if\,h$ の微分は $f$ だけに掛かる
    fn one_function(&self, s: &Scan, k: usize, b: usize) -> usize {
        if !var(s, k).is_some_and(|f| is_scalar_function(self.sheet, f)) || s.tok(k + 1) == Some(&Tok::Prime) {
            return b;
        }
        let mut e = k + 1;
        if s.tok(e) == Some(&Tok::LParen) {
            e = s.close(e).map_or(b, |c| c + 1);
        }
        if s.tok(e) == Some(&Tok::Caret) && s.tok(e + 1) == Some(&Tok::LParen) {
            e = s.close(e + 1).map_or(b, |c| c + 1);
        }
        if s.tok(e) == Some(&Tok::Sub) { b } else { e.min(b) }
    }

    /// 字句 `k` からの、この段で読むものの無い数の式のひと続き
    fn chunk(&self, s: &Scan, k: usize, b: usize) -> R<(Val, usize)> {
        let mut e = k;
        while e < b {
            if self.special_at(s, e, b) {
                break;
            }
            let next = match s.tok(e) {
                Some(Tok::LParen | Tok::LMat) => {
                    let c = s.close(e).filter(|c| *c < b).ok_or("括弧が閉じていません")?;
                    if self.special(s, e + 1, c) {
                        break;
                    }
                    c + 1
                }
                Some(Tok::Op(_)) if s.tok(e + 1) == Some(&Tok::LParen) => s.close(e + 1).filter(|c| *c < b).ok_or("括弧が閉じていません")? + 1,
                _ => e + 1,
            };
            e = next;
        }
        while e > k && matches!(s.tok(e - 1), Some(Tok::Star | Tok::Slash)) {
            e -= 1;
        }
        if e == k {
            return Err("この式の並びは、まだ読めません".into());
        }
        // 引数を書かない関数の名前 f は f(x,y)
        let mut out = String::new();
        let mut from = s.start(k);
        for j in k..e {
            let Some(v) = var(s, j) else { continue };
            let Some((args, _)) = function(self.sheet, v) else { continue };
            self.used.borrow_mut().insert(v.into());
            let called = s.tok(j + 1) == Some(&Tok::LParen) && s.close(j + 1).is_some_and(|e| s.arguments(j + 1, e).len() == args.len()) || s.tok(j + 1) == Some(&Tok::Prime);
            if called || args.len() != self.chart.n() {
                continue;
            }
            self.fits(v)?;
            out.push_str(&s.chars(from, s.end(j)));
            out.push_str(&format!("({})", self.chart.names.iter().map(|n| written(n)).collect::<Vec<_>>().join(",")));
            from = s.end(j);
        }
        out.push_str(&s.chars(from, s.end(e - 1)));
        Ok((Val::scalar(self.text(&out)?), e))
    }
}

impl Eval<'_> {
    /// ∇ の後ろの括弧 `(R^(ij)-((1)/(2))Rg^(ij))`: 中の決まっていない番号ごとの成分の表と、その番号
    fn bracketed(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, Vec<(String, bool)>, usize)>> {
        let Some(e) = s.close(k).filter(|e| *e < b) else { return Ok(None) };
        // 項の番号（1 つの項に 1 度だけ出るもの）。上下は、どの項でも同じ
        let mut slots: Vec<(String, bool)> = Vec::new();
        for (n, (_, p, q)) in terms(s, k + 1, e).into_iter().enumerate() {
            let now = self.labels_once(s, p, q);
            if n > 0 && now.iter().any(|x| !slots.contains(x)) || n > 0 && now.len() != slots.len() {
                return Ok(None);
            }
            if n == 0 {
                slots = now;
            }
        }
        if slots.is_empty() {
            return Ok(None);
        }
        let before: Vec<Option<usize>> = slots.iter().map(|x| self.index.borrow().get(&x.0).copied()).collect();
        let made = self.all(slots.len()).iter().map(|at| {
            slots.iter().zip(at).for_each(|(x, i)| {
                self.index.borrow_mut().insert(x.0.clone(), *i);
            });
            self.sum(s, k + 1, e).and_then(|v| if v.is_scalar() { Ok(self.fit(&v.c[0])) } else { Err("添字の式の項は、成分（数）にしてください".into()) })
        }).collect::<R<Vec<_>>>();
        for (x, old) in slots.iter().zip(before) {
            let mut index = self.index.borrow_mut();
            match old {
                Some(o) => index.insert(x.0.clone(), o),
                None => index.remove(&x.0),
            };
        }
        Ok(Some((Val { up: slots.iter().map(|x| x.1).collect(), c: made? }, slots, e + 1)))
    }

    /// 項の、1 度だけ出る番号の文字と、上付きか（もう決まっている番号も）
    fn labels_once(&self, s: &Scan, a: usize, b: usize) -> Vec<(String, bool)> {
        let hidden = std::mem::take(&mut *self.index.borrow_mut());
        let found = self.counted(s, a, b);
        *self.index.borrow_mut() = hidden;
        found.into_iter().filter(|x| x.1.total() == 1 && x.1.either == 0).map(|(l, n)| (l, n.up == 1)).collect()
    }

    /// 中に添字の付いた量のある関数 `ln(…)`・`sqrt(…)`: 中を計算してから掛ける
    fn function_of(&self, s: &Scan, k: usize, b: usize) -> R<Option<(Val, usize)>> {
        const HELD: &str = "zzheld";
        let Some(Tok::Func(_)) = s.tok(k) else { return Ok(None) };
        if !has_metric(self.sheet) || k + 1 >= b {
            return Ok(None);
        }
        // ln √|g| のように、括弧の無い引数は次の因子 1 つ
        let bare = matches!(s.tok(k + 1), Some(Tok::Func(_) | Tok::Op(_))) && self.special_at(s, k + 1, b);
        let (v, next) = if bare {
            self.factor(s, k + 1, b)?
        } else {
            let Some(e) = s.close(k + 1).filter(|e| *e < b && self.special(s, k + 2, *e)) else { return Ok(None) };
            (self.sum(s, k + 2, e)?, e + 1)
        };
        if !v.is_scalar() {
            return Ok(None);
        }
        let f = self.text(&format!("{}({{{HELD}}})", s.chars(s.start(k), s.end(k))))?;
        Ok(Some((Val::scalar(self.calc.put(&f, HELD, &v.c[0])?), next)))
    }
}

/// 範囲を書かない和 $\sum_l$（`@sumset(l; ⊤)`）
fn endless(s: &Scan, k: usize) -> bool {
    is_op(s, k, "sumset") && s.close(k + 1) == Some(k + 5) && s.tok(k + 3) == Some(&Tok::Semi) && s.tok(k + 4) == Some(&Tok::Sym('⊤')) && label(s, k + 2).is_some()
}

/// 番号の文字が 1 つの項に出る回数: 上・下・δ の中
#[derive(Clone, Copy, Default, Debug)]
struct Count {
    up: usize,
    down: usize,
    either: usize,
}

impl Count {
    fn total(self) -> usize {
        self.up + self.down + self.either
    }
}

/// 字句 a..b の、いちばん外の + − で切った項（負か・始め・終わり）
pub(super) fn terms(s: &Scan, a: usize, b: usize) -> Vec<(bool, usize, usize)> {
    let mut out: Vec<(bool, usize, usize)> = Vec::new();
    let (mut depth, mut from, mut minus) = (0i32, a, false);
    for k in a..b {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat) => depth -= 1,
            Some(t @ (Tok::Plus | Tok::Minus)) if depth == 0 && !(k > a && matches!(s.tok(k - 1), Some(Tok::Star | Tok::Slash | Tok::Caret))) => {
                if k > from {
                    out.push((minus, from, k));
                }
                minus = *t == Tok::Minus;
                from = k + 1;
            }
            _ => {}
        }
    }
    if from < b {
        out.push((minus, from, b));
    }
    out
}

/// 並べ替えと、負の符号か
fn arrangements(n: usize) -> Vec<(Vec<usize>, bool)> {
    (0..n).fold(vec![(Vec::new(), false)], |all, k| {
        all.iter().flat_map(|(p, m)| (0..=k).map(move |at| {
            let mut p: Vec<usize> = p.clone();
            p.insert(at, k);
            (p, *m != ((k - at) % 2 == 1))
        })).collect()
    })
}

fn determinant(m: &[Vec<Term>]) -> Term {
    let n = m.len();
    if n == 0 {
        return Term::one();
    }
    add(arrangements(n).into_iter().map(|(p, minus)| {
        let t = mul(p.iter().enumerate().map(|(i, j)| m[i][*j].clone()).collect());
        if minus { neg(t) } else { t }
    }).collect())
}

fn general_name(i: usize, j: usize) -> String {
    format!("g{}{}", i + 1, j + 1)
}

fn said(kind: String) -> String {
    answer(Answer { kind, latex: String::new() })
}
