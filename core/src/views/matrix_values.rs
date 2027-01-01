//! 行列の値と文の、行の読み。
//!
//! - [`singular`]・[`exact_singular`]: 大きい方から k 番目の特異値。厳密値は $A^*A$ の固有値の平方根（複素数の成分は、実部と虚部を並べた 2 倍の
//!   大きさの実数の行列にする。どの特異値も 2 回ずつ出る）
//! - [`row`]・[`report`]: 決めていない文字 1 つの固有多項式の行 $\chi_A(\lambda)$・$m_A(\lambda)$・$\det(\lambda I-A)$ と、その等式
//! - [`flow`]: ベクトルで書いた連立の微分方程式 $\vec u'=B\vec u+b$・$\frac d{dt}(x,y)=(2y,x)$・$\frac{d\vec x}{dt}=B\vec x$ を、
//!   座標の導関数を並べた式 `⟦x';y'⟧=…` に
//!
//! 記号の読み替え（$\sigma_1(A)$ など）は [`super::matrix_open`]

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::matrix::EMat;
use crate::exact::term::{add, mul, neg, pow, Term};
use crate::exact::{ball, Stop};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};

// ---------------------------------------------------------------------------
// 特異値
// ---------------------------------------------------------------------------

/// 計算エンジンの中の名前 `@singat(k,M)`: 大きい方から k 番目の特異値
pub(crate) const SINGULAR: &str = "singat";

fn order(k: &Expr, rows: usize, cols: usize) -> Result<usize, String> {
    let Expr::Num(k) = k else { return Err("特異値の番号は、1 以上の整数にしてください".into()) };
    let most = rows.min(cols);
    if !(*k >= 1.0 && k.fract() == 0.0) {
        return Err("特異値の番号は、1 以上の整数にしてください".into());
    }
    if *k > most as f64 {
        return Err(format!("{rows}×{cols} の行列の特異値は {most} 個です（大きい順に σ₁ から）"));
    }
    Ok(*k as usize)
}

pub(crate) fn singular(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [k, m] = args else { return Err("σ_k(M) の引数は、行列 1 つにしてください".into()) };
    let v = super::subspaces::values::matrix(x, std::slice::from_ref(m), "特異値 σ_k")?;
    let k = order(k, v.rows, v.cols)?;
    if k == 1 {
        return super::subspaces::values::sigma_max(x, std::slice::from_ref(m));
    }
    if k == v.rows.min(v.cols) {
        return super::subspaces::values::sigma_min(x, std::slice::from_ref(m));
    }
    crate::expand::note_names(&v.items);
    let z = complex_numbers(&v.items, x.params).ok_or("間の番号の特異値は、成分が数とスライダーだけの行列で計算できます")?;
    let s = fieldnum::matrices::singular_values(v.rows, v.cols, &z)[k - 1];
    crate::expand::mark_numeric();
    Ok(Val::S(Expr::Num(s)))
}

/// ノルムの下付き op（作用素ノルム）。字句では o と p の積
pub(crate) fn is_op(e: &Expr) -> bool {
    match e {
        Expr::Var(n) => n == "op",
        Expr::Bin(BinOp::Mul, a, b) => matches!((&**a, &**b), (Expr::Var(o), Expr::Var(p)) if o == "o" && p == "p"),
        _ => false,
    }
}

fn complex_numbers(items: &[Expr], params: &Params) -> Option<Vec<(f64, f64)>> {
    items
        .iter()
        .map(|e| {
            let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
            let mut out = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].im.is_finite()).then_some((out[0].re, out[0].im))
        })
        .collect()
}

/// 特異値の全部（大きい順。根号で書けるとき）
fn singulars(m: &EMat) -> Result<Vec<Term>, Stop> {
    let hard = || Stop::NotFound("この行列の特異値・固有値は、まだ厳密に計算できません".into());
    let least = m.rows.min(m.cols);
    let real = m.a.iter().all(|t| t.as_rat().is_some());
    let whole = if real {
        m.clone()
    } else {
        // [[Re, −Im], [Im, Re]]
        let half = |t: Term| mul(vec![Term::rat(1, 2), t]);
        let conj = |t: &Term| crate::exact::term::call(Func::Conj, vec![t.clone()]);
        let i = Term::Atom(crate::exact::term::Atom::I);
        let re = |t: &Term| half(add(vec![t.clone(), conj(t)]));
        let im = |t: &Term| neg(mul(vec![i.clone(), half(add(vec![t.clone(), neg(conj(t))]))]));
        let (r, c) = (m.rows, m.cols);
        let at = |k: usize| {
            let (p, q) = (k / (2 * c), k % (2 * c));
            let t = m.at(p % r, q % c);
            match (p < r, q < c) {
                (true, true) | (false, false) => re(t),
                (true, false) => neg(im(t)),
                (false, true) => im(t),
            }
        };
        EMat { rows: 2 * r, cols: 2 * c, a: (0..4 * r * c).map(|k| crate::exact::commands::expand(&at(k))).collect() }
    };
    if !whole.a.iter().all(|t| t.as_rat().is_some()) {
        return Err(hard());
    }
    let turned = whole.transpose();
    let gram = if whole.rows <= whole.cols { crate::exact::matrix::mul_m(&whole, &turned)? } else { crate::exact::matrix::mul_m(&turned, &whole)? };
    let mut v: Vec<(f64, Term)> = Vec::new();
    for (t, mult) in crate::exact::eigen::real_roots(&gram)?.ok_or_else(hard)? {
        let at = ball::value(&t, 64).map_err(|_| hard())?.to_f64().0;
        let root = pow(t, Term::rat(1, 2));
        v.extend(std::iter::repeat_n((at, root), mult));
    }
    v.sort_by(fieldnum::sorts::by_first_down);
    let v: Vec<Term> = v.into_iter().map(|v| v.1).step_by(if real { 1 } else { 2 }).collect();
    if v.len() == least { Ok(v) } else { Err(hard()) }
}

/// 厳密値の道の特異値・作用素ノルム・条件数。自分の受け持つ名前でなければ None
pub(crate) fn exact_singular(op: &str, args: &[Expr], value: &mut dyn FnMut(&Expr) -> Result<Term, Stop>) -> Option<Result<Term, Stop>> {
    let (which, m) = match (op, args) {
        (SINGULAR, [k, m]) => (Some(k), m),
        ("sigmamax" | "sigmamin" | "cond" | "norm", [m]) => (None, m),
        ("lpnorm", [m, Expr::Num(p)]) if *p == 2.0 => (None, m),
        ("lpnorm", [m, p]) if is_op(p) => (None, m),
        _ => return None,
    };
    let m = match value(m) {
        Ok(t) => EMat::of_term(&t).filter(|m| m.rows > 1 && m.cols > 1)?,
        Err(e) => return Some(Err(e)),
    };
    let made = || -> Result<Term, Stop> {
        let k = which.map(|k| order(k, m.rows, m.cols).map_err(Stop::NotFound)).transpose()?;
        let s = singulars(&m)?;
        Ok(match (op, k) {
            (_, Some(k)) => s[k - 1].clone(),
            ("sigmamin", _) => s[s.len() - 1].clone(),
            ("cond", _) if s[s.len() - 1].is_zero() => return Err(Stop::NotFound("階数が落ちた行列の条件数は ∞ です".into())),
            ("cond", _) => mul(vec![s[0].clone(), pow(s[s.len() - 1].clone(), Term::int(-1))]),
            _ => s[0].clone(),
        })
    };
    Some(made())
}

// ---------------------------------------------------------------------------
// 決めていない文字の多項式
// ---------------------------------------------------------------------------

/// 行列式で書いた固有多項式の見出し
const DETERMINANT: &str = "行列式（文字の多項式）";

/// 決めていない文字（座標・媒介変数・添字の名前でない）が 1 つだけなら、その名前
fn free_letter(exprs: &[&Expr], params: &Params) -> Option<String> {
    let mut names = Vec::new();
    exprs.iter().for_each(|e| e.collect_vars(&mut names));
    names.sort();
    names.dedup();
    names.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !(matches!(n.as_str(), "I" | "E" | "O" | "T") && super::matrix_words::free(n)));
    let [name] = names.as_slice() else { return None };
    (crate::expand::definable(name) && crate::expand::current_defs().seq(name).is_none()).then(|| name.clone())
}

/// 番号の付いた呼び出し $m_A(\lambda)$ を、名前 `m_A` の呼び出しに（m は文字に数えない）
fn called(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Op { op, args } if op == crate::parser::INDEXED => match args.as_slice() {
            [Expr::Var(m), Expr::Var(a), at @ ..] if super::matrix_functions::named(&format!("{m}_{a}")).is_some() => Some(Expr::Apply { name: format!("{m}_{a}"), primes: 0, args: at.to_vec() }),
            _ => None,
        },
        _ => None,
    })
}

/// 固有多項式の書き方か。見出しの名前
fn head(e: &Expr, letter: &str, params: &Params) -> Option<String> {
    let of = |name: &str, args: &[Expr]| {
        let (least, a) = super::matrix_functions::named(name)?;
        let shown = args.iter().map(|_| crate::expand::screen_name(letter)).collect::<String>();
        matches!(args, [Expr::Var(v)] if v == letter).then(|| if least { format!("最小多項式 m_{a}({shown})") } else { format!("固有多項式 χ_{a}({shown})") })
    };
    match e {
        Expr::Apply { name, primes: 0, args } => of(name, args),
        // det(λI − A)・|A − λI|: 文字が、単位行列の倍の中にある
        Expr::Op { args, .. } | Expr::Call(Func::Abs, args) if matches!(e, Expr::Call(..)) || matches!(e, Expr::Op { op, .. } if op == "det") => {
            let [a] = args.as_slice() else { return None };
            let found = std::cell::Cell::new(false);
            a.rewrite(&|e| {
                found.set(found.get() || crate::expand::linalg::identity_multiple(e).is_some_and(|c| c.uses_var(letter)));
                None
            });
            let square = |(r, c, _): (usize, usize, Vec<Expr>)| r == c && c > 1;
            (found.get() && crate::expand::isolated(|| crate::expand::matrix_value(a, params)).ok().flatten().is_some_and(square)).then(|| DETERMINANT.to_string())
        }
        _ => None,
    }
}

/// 行が、決めていない文字 1 つの固有多項式だけなら、(見出し, 文字, 値)
fn polynomial(source: &str, params: &Params) -> Option<(String, String, Term)> {
    if !(source.starts_with("{chi_") || source.starts_with("m_(") || source.starts_with("@det") || source.starts_with("abs(")) || source.contains('=') {
        return None;
    }
    let e = called(&crate::parser::parse_with(source, &crate::expand::names()).ok()?);
    let letter = free_letter(&[&e], params)?;
    let head = head(&e, &letter, params)?;
    let e = super::matrix_rows::opened(&e, params).unwrap_or(e);
    let defs = crate::expand::current_defs();
    let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || crate::exact::convert::Converter::new(&defs, params).with_letters(std::slice::from_ref(&letter), &[], &e)).0.ok()?;
    let t = crate::exact::commands::expand(&t);
    Some((head, letter, t))
}

/// `chi_A(λ) = …` の、λ が決めていない文字で、右辺が行列式でない行か（定義ではなく、決まった多項式についての文）。
/// `rows` は、ほかの行
pub(crate) fn is_claim<'a>(line: &str, mut rows: impl Iterator<Item = &'a str>) -> bool {
    if !line.starts_with("{chi_") && !line.starts_with("m_(") || line.contains("@det") {
        return false;
    }
    let Some((left, right)) = line.split_once('=') else { return false };
    let t: String = left.chars().filter(|c| !matches!(c, ' ' | '{' | '}' | '(' | ')')).collect();
    let Some(rest) = t.strip_prefix("chi_").or_else(|| t.strip_prefix("m_")) else { return false };
    let Some(a) = rest.chars().next().filter(char::is_ascii_uppercase) else { return false };
    let letter = &rest[1..];
    let plain = !letter.is_empty() && letter.chars().all(|c| c.is_ascii_alphanumeric()) && !letter.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit());
    plain && !right.contains('=') && crate::expand::definable(letter) && rows.any(|l| l.trim_start().strip_prefix(a).is_some_and(|l| l.trim_start().starts_with('=')))
}

/// 固有多項式の行と、その等式
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    // 級数・極限で書いた行: t の入った指数関数は e^{tA} の行と同じ図、極限の数の行列は、その成分の行列と同じ図
    if (s.starts_with("@sum(") || s.starts_with("@lim(")) && !s.contains('=') {
        let e = crate::parser::parse_with(s, &crate::expand::names()).ok();
        let made = if let Some(Expr::Binder { op, var, args, body }) = &e { super::matrix_series::closed(op, var, args, body, row.params) } else { None };
        let Some(made) = made else { return Ok(Shaped::No) };
        if matches!(made, Expr::Call(Func::Exp, _)) && made.uses_var("t") {
            return super::canonical::flow(row).map(|f| f.map_or(Shaped::No, Shaped::Scene));
        }
        if s.starts_with("@sum(") {
            return Ok(Shaped::No);
        }
        let Some((_, cols, items)) = crate::expand::matrix_value(&made, row.params)? else { return Ok(Shaped::No) };
        let Some(v) = crate::expand::numbers(&items, row.params) else { return Ok(Shaped::No) };
        let lines: Vec<String> = v.chunks(cols).map(|r| r.iter().map(|v| format!("({v})")).collect::<Vec<_>>().join(",")).collect();
        super::note_sliders(s, row.params);
        return Ok(Shaped::Rewrite(format!("⟦{}⟧", lines.join(";"))));
    }
    if let Some(h) = s.strip_prefix('@').filter(|h| h.starts_with(SINGULAR)).and_then(|_| super::head(s)) {
        if let (Some([k, _]), Ok(e)) = (h.args.as_deref(), crate::parser::parse_with(s, &crate::expand::names())) {
            if let Ok(Expr::Num(v)) = crate::expand::expand(&e, row.params) {
                crate::expand::set_kind(format!("特異値 σ_{} = {}（大きい方から。高さがこの値の平面）", k.text.trim(), crate::equation::format_number(v)));
            }
        }
        return Ok(Shaped::No);
    }
    if let Some((head, letter, t)) = polynomial(s, row.params) {
        let shown = written(&t, &letter, &crate::expand::screen_name(&letter), false);
        let shown = crate::derivatives::show::words(&shown).unwrap_or(shown);
        super::note_sliders(s, row.params);
        return Ok(Shaped::Scene(crate::scene::Scene::new(format!("{head} = {shown}"))));
    }
    if !(s.starts_with("{chi_") || s.starts_with("m_(") || s.contains("@det") || s.starts_with("abs(")) || s.matches('=').count() != 1 || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥,;".contains(c)) {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    // 名前・自分で決める関数 p(λ) = det(λI − A) は、定義の行
    let own = |e: &Expr| matches!(e, Expr::Var(_)) || matches!(e, Expr::Apply { name, .. } if super::matrix_functions::named(name).is_none());
    if chain.rels != [Rel::Eq] || own(&called(&chain.exprs[0])) {
        return Ok(Shaped::No);
    }
    let chain = &crate::parser::Chain { exprs: chain.exprs.iter().map(called).collect(), ..chain.clone() };
    let [l, r] = chain.exprs.as_slice() else { return Ok(Shaped::No) };
    let Some(letter) = free_letter(&[l, r], row.params) else { return Ok(Shaped::No) };
    let (Some(name), other) = head(l, &letter, row.params).map_or_else(|| (head(r, &letter, row.params), l), |n| (Some(n), r)) else { return Ok(Shaped::No) };
    if !other.uses_var(&letter) {
        // 固有方程式 χ_A(λ) = 0 は、解く行 det(λI − A) = 0 に
        let Some(a) = name.strip_prefix("固有多項式 χ_").and_then(|t| t.chars().next()) else { return Ok(Shaped::No) };
        let (left, right) = s.split_once('=').unwrap_or((s, "0"));
        let rest = if other == r { right } else { left };
        return Ok(Shaped::Rewrite(format!("@det({}I-{a})={}", super::written(&letter), rest.trim())));
    }
    let Some(kind) = super::matrix_claims::decide(chain, false, row.params) else { return Ok(Shaped::No) };
    // 行列式の等式が文字のいくつかの値だけで成り立つときは、その値を言う道へ
    if name == DETERMINANT && !kind.starts_with("成り立つ（真）") {
        return Ok(Shaped::No);
    }
    crate::expand::clear_notes();
    super::note_sliders(s, row.params);
    Ok(Shaped::Scene(crate::scene::Scene::new(kind)))
}

/// 文字 `letter` を `name` と書いた LaTeX（項の並びは、1 文字の名前と同じ）
fn written(t: &Term, letter: &str, name: &str, input: bool) -> String {
    use crate::exact::latex::{to_latex, Style};
    let style = Style { decimal: false, input };
    // 係数が数の多項式は、x の多項式と同じ並び（出てくる命令は \frac だけなので、x は文字だけ）
    if let Some(p) = crate::exact::poly::to_poly(t, letter) {
        return to_latex(&crate::exact::poly::from_poly(&p, "x"), &style).replace('x', name);
    }
    const HELD: &str = "λ";
    to_latex(&crate::exact::diff::subst(t, letter, &Term::Sym(HELD.into())), &style).replace(HELD, name)
}

/// 固有多項式の行の、厳密値の欄
pub(crate) fn report(source: &str, params: &Params) -> Option<crate::exact::Report> {
    use crate::exact::{latex, Outcome, Report};
    let (_, letter, t) = polynomial(source.trim(), params)?;
    let name = if letter.chars().count() > 1 { format!("\\{letter} ") } else { letter.clone() };
    let tidy = |t: String| t.replace(" ^", "^").replace(" +", "+").replace(" -", "-").trim_end().to_string();
    let mut rep = Report::new(Outcome::NotFound(String::new()));
    rep.latex = tidy(written(&t, &letter, &name, false));
    rep.input_latex = tidy(written(&t, &letter, &name, true));
    rep.engine = latex::to_engine(&t);
    rep.rules = vec!["固有多項式"];
    rep.outcome = Outcome::Found(t);
    Some(rep)
}

// ---------------------------------------------------------------------------
// ベクトルで書いた連立の微分方程式
// ---------------------------------------------------------------------------

/// 左辺の未知のもの
enum Unknown {
    /// ベクトルの名前（文の中の書き方）
    Named(String),
    /// 座標を並べたもの（数）。`(t)` を付けて書いたか
    Written(usize, bool),
}

/// 座標 x,y(,z) を順に並べた `⟦x;y⟧`・`(x(t),y(t))`・`⟦x'(t);y'(t)⟧`。個数・階数・`(t)` を付けたか
fn coordinates(t: &str) -> Option<(usize, usize, bool)> {
    let inner = t.strip_prefix('⟦').and_then(|t| t.strip_suffix('⟧')).or_else(|| t.strip_prefix('(').and_then(|t| t.strip_suffix(')')))?;
    let parts: Vec<&str> = if t.starts_with('⟦') { inner.split(';').collect() } else { inner.split(',').collect() };
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    let mut seen: Option<(usize, bool)> = None;
    for (p, c) in parts.iter().zip(["x", "y", "z"]) {
        let rest = p.strip_prefix(c)?;
        let bare = rest.trim_start_matches('\'');
        let at = match bare {
            "" => false,
            "(t)" => true,
            _ => return None,
        };
        let now = (rest.len() - bare.len(), at);
        if *seen.get_or_insert(now) != now {
            return None;
        }
    }
    seen.map(|(k, at)| (parts.len(), k, at))
}

/// 左辺から、未知のものと階数
fn rate(left: &str) -> Option<(Unknown, usize)> {
    let t: String = left.chars().filter(|c| *c != ' ').collect();
    let unknown = |v: &str| -> Option<Unknown> {
        let named = v.strip_suffix("(t)").unwrap_or(v);
        if named.starts_with("{vec_") && named.ends_with('}') && named.chars().count() == 7 || named == "x" && v == named {
            return Some(Unknown::Named(named.to_string()));
        }
        coordinates(v).filter(|c| c.1 == 0).map(|c| Unknown::Written(c.0, c.2))
    };
    for (head, tail, k) in [("@diff(t)", "", 1), ("@diff(t,2)", "", 2), ("((d", ")/(dt))", 1), ("((d^(2)", ")/(dt^(2)))", 2)] {
        if let Some(v) = t.strip_prefix(head).and_then(|r| r.strip_suffix(tail)) {
            return unknown(v).map(|u| (u, k));
        }
    }
    if let Some((n, k, true)) = coordinates(&t) {
        return (k > 0).then_some((Unknown::Written(n, true), k));
    }
    let v = t.strip_suffix("(t)").unwrap_or(&t);
    let name = v.trim_end_matches('\'');
    let k = v.len() - name.len();
    if k == 0 {
        return None;
    }
    unknown(name).filter(|u| matches!(u, Unknown::Named(_))).map(|u| (u, k))
}

/// 文の中の名前 `v`（文字の途中でない所）を `by` に。`v(t)` も
fn put(text: &str, v: &str, by: &str) -> String {
    let (cs, name): (Vec<char>, Vec<char>) = (text.chars().collect(), v.chars().collect());
    let mut out = String::new();
    let mut k = 0;
    while k < cs.len() {
        let after = cs.get(k + name.len());
        let whole = v.starts_with('{') || (k == 0 || !(cs[k - 1].is_ascii_lowercase() || matches!(cs[k - 1], '_' | '{'))) && !after.is_some_and(|c| c.is_ascii_lowercase() || matches!(c, '_' | '\''));
        if !cs[k..].starts_with(&name) || !whole {
            out.push(cs[k]);
            k += 1;
            continue;
        }
        k += name.len();
        let mut at = k;
        while cs.get(at) == Some(&' ') {
            at += 1;
        }
        if cs[at..].starts_with(&['(', 't', ')']) {
            k = at + 3;
        }
        out.push_str(by);
    }
    out
}

/// ベクトルで書いた微分方程式の行を、座標の導関数を並べた式に（と、読み方の注）
pub(crate) fn flow(source: &str, params: &Params) -> Option<(String, Option<String>)> {
    // 別の行の条件を足して読み終えたもの
    if let Some(done) = crate::vector_ode::flowing(source) {
        return Some(done);
    }
    if !(source.contains('\'') || source.contains("@diff(") || source.contains("((d")) || source.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥".contains(c)) {
        return None;
    }
    let parts: Vec<String> = super::split_args(source)?.into_iter().map(|a| a.text).collect();
    let (left, right) = parts.first()?.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (unknown, k) = rate(left.trim())?;
    if params.contains_key("t") {
        return None;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let primes = "'".repeat(k);
    let head = |n: usize| format!("⟦{}⟧", ["x", "y", "z"][..n].iter().map(|c| format!("{c}{primes}")).collect::<Vec<_>>().join(";"));
    // 右辺が n 成分のベクトルになるか
    let fits = |text: &str, n: usize| {
        crate::parser::parse_with(text, &crate::expand::names()).ok().and_then(|e| crate::expand::isolated(|| crate::expand::matrix_value(&e, params)).ok().flatten()).is_some_and(|(r, c, _)| (r, c) == (n, 1))
    };
    match unknown {
        Unknown::Named(v) => {
            let bare = v.trim_matches(['{', '}']).to_string();
            if params.contains_key(&bare) || lines.iter().any(|l| l.trim() != source.trim() && l.split_once('=').is_some_and(|(h, _)| h.trim().starts_with(&v) && !h.contains('\''))) {
                return None;
            }
            // 矢印の無い x は、行列が掛かっているときだけベクトル（x′(t) = −x(t) は数の方程式）
            let acted = right.contains('⟦') || right.chars().any(|c| c.is_ascii_uppercase() && crate::expand::is_matrix_name(&c.to_string()));
            if v == "x" && !acted {
                return None;
            }
            let shown = bare.trim_start_matches("vec_").to_string();
            let (n, made) = (2..=3).find_map(|n| {
                let point = format!(" ⟦{}⟧ ", ["x", "y", "z"][..n].join(";"));
                let text = put(right, &v, &point);
                (text != right && fits(&text, n)).then(|| (n, format!("{}={text}", head(n))))
            })?;
            let given = parts[1..].iter().map(|p| start(p, &v, n)).collect::<Option<Vec<_>>>()?;
            let made = std::iter::once(made).chain(given).collect::<Vec<_>>().join(", ");
            Some((made, Some(format!("{shown} は (x, y) などの点と読みました"))))
        }
        Unknown::Written(n, at) => {
            // x(t)=… と決めた行があれば、決まった関数についての等式
            if ["x(t)", "y(t)", "z(t)"][..n].iter().any(|h| lines.iter().any(|l| l.trim().replace(' ', "").starts_with(&format!("{h}=")))) {
                return None;
            }
            let text = if at { ["x", "y", "z"][..n].iter().fold(right.to_string(), |t, c| put_at(&t, c)) } else { right.to_string() };
            fits(&text, n).then(|| (std::iter::once(format!("{}={text}", head(n))).chain(parts[1..].iter().cloned()).collect::<Vec<_>>().join(", "), None))
        }
    }
}

/// 初めの条件 $\vec x(0)=(1,0)$・$\vec x'(0)=b$ を、座標ごとの条件に。座標で書いた条件 `x(0)=1` はそのまま
fn start(part: &str, v: &str, n: usize) -> Option<String> {
    let (left, right) = part.split_once('=')?;
    let left: String = left.chars().filter(|c| *c != ' ').collect();
    let Some(at) = left.strip_prefix(v).filter(|r| r.trim_start_matches('\'').starts_with('(')) else {
        return Some(part.to_string());
    };
    let t = right.trim();
    let items: Vec<String> = if let Some(inner) = t.strip_prefix('⟦').and_then(|t| t.strip_suffix('⟧')).filter(|t| !t.contains(['⟦', ','])) {
        inner.split(';').map(|c| c.trim().to_string()).collect()
    } else if t.starts_with('(') && super::matching(&t.chars().collect::<Vec<_>>(), 0) == Some(t.chars().count() - 1) {
        super::split_args(&t[1..t.len() - 1])?.into_iter().map(|a| a.text.trim().to_string()).collect()
    } else if crate::expand::is_defined(t.trim_matches(['{', '}'])) {
        (1..=n).map(|k| format!("{t}_({k})")).collect()
    } else {
        return None;
    };
    (items.len() == n).then(|| items.iter().zip(["x", "y", "z"]).map(|(c, x)| format!("{x}{at}={c}")).collect::<Vec<_>>().join(", "))
}

/// `x(t)` を `x` に
fn put_at(text: &str, c: &str) -> String {
    text.replace(&format!("{c}(t)"), c)
}

/// 左辺が座標の導関数の並び・右辺がある等式の形か（字だけで見る。値は [`flow`] が確かめる）
pub(crate) fn is_flow(source: &str) -> bool {
    !source.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥".contains(c)) && super::split_args(source).and_then(|p| p.into_iter().next()).and_then(|p| rate(p.text.split_once('=')?.0.trim())).is_some_and(|(u, _)| matches!(u, Unknown::Written(..)))
}

/// 複素数の成分の行列の値も、行の下に大きさを出す（成分は厳密値の欄）
pub(crate) fn complex_shown(e: &Expr, params: &Params) -> bool {
    let Some(m) = Mat::of(e).filter(|m| m.cols > 1) else { return false };
    if !m.items.iter().any(crate::parser::uses_i) || complex_numbers(&m.items, params).is_none() {
        return false;
    }
    let mut names = Vec::new();
    m.items.iter().for_each(|e| e.collect_vars(&mut names));
    crate::expand::note_params(&names);
    crate::expand::set_kind(format!("{}（成分は複素数）", m.describe()));
    true
}

/// $\sqrt{\operatorname{tr}(A^\dagger A)}$
pub(crate) fn frobenius(a: &Expr) -> Expr {
    let turned = Expr::Bin(BinOp::Pow, Box::new(a.clone()), Box::new(Expr::Var("†".into())));
    let product = Expr::Bin(BinOp::Mul, Box::new(turned), Box::new(a.clone()));
    Expr::Call(Func::Sqrt, vec![Expr::Op { op: "tr".into(), args: vec![product] }])
}
