//! 線型代数の定理のつながり（文書 37 の LN8）。
//!
//! | 行 | いつ | 答え |
//! |---|---|---|
//! | `{invertible}(A)`（$A$ は可逆） | いつも | 真偽と、可逆と同値な 8 つの条件の表 |
//! | 行列（`A=⟦…⟧`・`A`・`AB`） | ⚙ `linalg=equiv` | 同じ表と図 |
//! | $A^{-1}\in\mathbb Z^{n\times n}$・$M_n(\mathbb Q)$ | いつも | 成分がすべて整数・分数か |
//! | $\lambda_1(H)$・$\lambda_{\min}(H)$ の入った式 | いつも | 固有値を大きい順に並べた番号の値（[`eigenvalue`]） |
//! | 成分が決めていない文字の行列の文 | 今までは誤り | どの値でも成り立つか（[`lettered`]） |
//!
//! 8 つの条件は、**1 つから他を写さず、別々の手順で計算する**（[`table`]）。答えが食い違わないことは、テスト
//! （`core/tests/linear_theorems.rs`）が小さい行列の全部で確かめる。成分は √ などの式のまま計算し、0 か決められない数に
//! 当たった条件は「決められません」（近い数だから 0 とは言わない）。表は画面の `ConditionsPanel.svelte`

use fieldnum::decompose::Scalar;

use super::{Answer, Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{text, Arrow, InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};

/// ⚙ の「見せ方」の鍵と値（`web/src/lib/subspacesView.ts`）
const SHOW: &str = "linalg";
const EQUIV: &str = "equiv";
/// 表を作る行列の大きさの上限（小行列式を全部調べるので）
const MAX: usize = 6;
/// 式の計算に使ってよい仕事の量
const WORK: u64 = 3_000_000;

// ---------------------------------------------------------------------------
// 計算: 条件ごとに別の手順
// ---------------------------------------------------------------------------

type Rows = Vec<Vec<Term>>;

fn zero(t: &Term) -> Option<bool> {
    if crate::exact::exhausted() { None } else { Scalar::is_zero(t, t, 0.0) }
}

fn times(a: &Rows, b: &Rows) -> Rows {
    let cols = b.first().map_or(0, Vec::len);
    a.iter().map(|r| (0..cols).map(|j| crate::exact::term::add(r.iter().zip(b).map(|(x, y)| x.mul(&y[j])).collect())).collect()).collect()
}

fn turned(a: &Rows) -> Rows {
    (0..a.first().map_or(0, Vec::len)).map(|j| a.iter().map(|r| r[j].clone()).collect()).collect()
}

/// 初めの `lead` 列の掃き出し（簡約した階段形）と、ピボットの列
fn reduce(mut a: Rows, lead: usize) -> Option<(Rows, Vec<usize>)> {
    let mut pivots = Vec::new();
    for c in 0..lead {
        let r = pivots.len();
        let mut found = None;
        for (i, row) in a.iter().enumerate().skip(r) {
            if !zero(&row[c])? {
                found = Some(i);
                break;
            }
        }
        let Some(p) = found else { continue };
        a.swap(r, p);
        let d = a[r][c].clone();
        a[r].iter_mut().for_each(|v| *v = v.div(&d));
        let lead_row = a[r].clone();
        for (i, row) in a.iter_mut().enumerate() {
            if i != r && !zero(&row[c])? {
                let f = row[c].clone();
                row.iter_mut().zip(&lead_row).for_each(|(v, w)| *v = v.sub(&f.mul(w)));
            }
        }
        pivots.push(c);
    }
    Some((a, pivots))
}

/// 列を並べた行列 `cols` で $\sum x_jc_j=b$ を解く（内側の None は、解が無い）
fn solve(cols: &[Vec<Term>], b: &[Term]) -> Option<Option<Vec<Term>>> {
    let n = cols.len();
    let wide: Rows = (0..b.len()).map(|i| cols.iter().map(|c| c[i].clone()).chain([b[i].clone()]).collect()).collect();
    let (red, pivots) = reduce(wide, n + 1)?;
    if pivots.last() == Some(&n) {
        return Some(None);
    }
    let mut x = vec![Term::int(0); n];
    for (r, c) in pivots.iter().enumerate() {
        x[*c] = red[r][n].clone();
    }
    Some(Some(x))
}

/// 行列式（1 行目での展開を、残った列の組ごとに 1 度だけ計算する）
fn determinant(a: &Rows) -> Term {
    let n = a.len();
    let mut below: Vec<Option<Term>> = vec![None; 1 << n];
    below[0] = Some(Term::int(1));
    for left in 1usize..1 << n {
        let r = n - left.count_ones() as usize;
        let (mut sum, mut sign) = (Vec::new(), false);
        for c in (0..n).filter(|c| left >> c & 1 == 1) {
            if let Some(m) = &below[left & !(1 << c)] {
                let t = a[r][c].mul(m);
                sum.push(if sign { Term::int(0).sub(&t) } else { t });
            }
            sign = !sign;
        }
        below[left] = Some(crate::exact::term::add(sum));
    }
    below[(1 << n) - 1].clone().unwrap_or(Term::int(1))
}

/// n 個から k 個の番号
fn chosen(n: usize, k: usize) -> Vec<Vec<usize>> {
    (0usize..1 << n).filter(|b| b.count_ones() as usize == k).map(|b| (0..n).filter(|i| b >> i & 1 == 1).collect()).collect()
}

/// 固有多項式 $t^n+c_1t^{n-1}+\cdots+c_n$ の係数 $c_1,\ldots,c_n$（トレースだけから。行列式を使わない）
fn characteristic(a: &Rows) -> Vec<Term> {
    let n = a.len();
    let mut out: Vec<Term> = Vec::new();
    // M₁ = A、c_k = −tr(M_k)/k、M_{k+1} = A(M_k + c_k I)
    let mut m = a.clone();
    for k in 1..=n {
        let trace = crate::exact::term::add((0..n).map(|i| m[i][i].clone()).collect());
        let c = Term::int(0).sub(&trace).div(&Term::int(k as i64));
        out.push(c.clone());
        if k < n {
            for (i, row) in m.iter_mut().enumerate() {
                row[i] = row[i].add(&c);
            }
            m = times(a, &m);
        }
    }
    out
}

/// 1 つの条件の答え
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Truth {
    Yes,
    No,
    /// 0 か決められない数があった・計算が大きすぎた
    Unsure,
    /// この大きさの行列には無い言葉（長方形の行列式など）
    Absent,
}

impl Truth {
    fn code(self) -> &'static str {
        match self {
            Truth::Yes => "yes",
            Truth::No => "no",
            Truth::Unsure => "unsure",
            Truth::Absent => "absent",
        }
    }

    fn of(v: bool) -> Truth {
        if v { Truth::Yes } else { Truth::No }
    }
}

/// 表の 1 行: 鍵・条件の文・答え・根拠
#[derive(Debug, Clone)]
pub(crate) struct Line {
    pub key: &'static str,
    pub what: String,
    pub truth: Truth,
    pub why: String,
}

/// 数の文（分数はそのまま。根号の入った数は近い小数）
fn number(t: &Term) -> String {
    let minus = |s: String| s.replace('-', "−");
    if let Some(q) = t.as_rat() {
        return minus(q.to_string());
    }
    match crate::exact::ball::value(t, 64) {
        Ok(b) => { let v = b.to_f64().0; minus(crate::limit::number_text((v * 1e4).round() / 1e4)) }
        Err(_) => "?".into(),
    }
}

fn vector(v: &[Term]) -> String {
    format!("({})", v.iter().map(number).collect::<Vec<_>>().join(", "))
}

fn low(n: usize) -> String {
    n.to_string().chars().filter_map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10)? as usize)).collect()
}

/// $2v_1-v_3$（すべて 0 なら 0）
fn combination(x: &[Term], letter: &str) -> String {
    let mut out = String::new();
    for (j, c) in x.iter().enumerate() {
        let t = number(c);
        if t == "0" {
            continue;
        }
        let (minus, size) = t.strip_prefix('−').map_or((false, t.as_str()), |s| (true, s));
        out.push_str(match (out.is_empty(), minus) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
        if size != "1" {
            out.push_str(&if size.contains('/') { format!("({size})") } else { size.to_string() });
        }
        out.push_str(&format!("{letter}{}", low(j + 1)));
    }
    if out.is_empty() { "0".into() } else { out }
}

/// ベクトルの並びが独立か: 前から順に、それより前のものの和で書けるものを探す
fn independent(vs: &Rows, letter: &str) -> (Truth, String) {
    for (k, v) in vs.iter().enumerate() {
        match solve(&vs[..k], v) {
            None => return (Truth::Unsure, UNSURE.into()),
            Some(Some(x)) => return (Truth::No, format!("{letter}{} = {}", low(k + 1), combination(&x, letter))),
            Some(None) => {}
        }
    }
    (Truth::Yes, if vs.len() == 1 { format!("{letter}₁ は 0 でない") } else { "どれも、前にあるものの足し合わせで書けない".into() })
}

const UNSURE: &str = "0 かどうかを決められない数があります";
const SQUARE: &str = "正方行列だけの言葉";

/// 8 つの条件（`a` は m 行 n 列）。どれも、ほかの行の答えを見ない
pub(crate) fn table(a: &Rows) -> Vec<Line> {
    let (m, n) = (a.len(), a[0].len());
    let square = m == n;
    let line = |key, what: String, (truth, why): (Truth, String)| Line { key, what, truth, why };
    let unsure = || (Truth::Unsure, UNSURE.to_string());
    let absent = || (Truth::Absent, SQUARE.to_string());
    let unit = |k: usize, n: usize| (0..n).map(|i| Term::int(i64::from(i == k))).collect::<Vec<Term>>();
    // 逆行列を作って、掛け戻す
    let inverse = || {
        let wide = a.iter().enumerate().map(|(i, r)| r.iter().cloned().chain(unit(i, n)).collect()).collect();
        let Some((red, pivots)) = reduce(wide, n) else { return unsure() };
        if pivots.len() < n {
            return (Truth::No, "掃き出すと 0 だけの行が残る".into());
        }
        let back: Rows = red.iter().map(|r| r[n..].to_vec()).collect();
        let one = times(a, &back);
        for (i, row) in one.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                if zero(&v.sub(&Term::int(i64::from(i == j)))) != Some(true) {
                    return unsure();
                }
            }
        }
        (Truth::Yes, format!("A⁻¹ = ({})（掛け戻すと I）", back.iter().map(|r| r.iter().map(number).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")))
    };
    let det = || {
        let d = determinant(a);
        zero(&d).map_or_else(unsure, |z| (Truth::of(!z), format!("det A = {}", number(&d))))
    };
    let kernel = || {
        let Some((red, pivots)) = reduce(a.clone(), n) else { return unsure() };
        let Some(free) = (0..n).find(|c| !pivots.contains(c)) else { return (Truth::Yes, "Ax = 0 の解は x = 0 だけ".into()) };
        let mut v = unit(free, n);
        for (r, c) in pivots.iter().enumerate() {
            v[*c] = Term::int(0).sub(&red[r][free]);
        }
        (Truth::No, format!("A{} = 0", vector(&cleared(v))))
    };
    // 0 でない小行列式の、いちばん大きい次数
    let rank = || {
        let mut open = false;
        for k in (1..=m.min(n)).rev() {
            for i in chosen(m, k) {
                for j in chosen(n, k) {
                    let d = determinant(&i.iter().map(|&i| j.iter().map(|&j| a[i][j].clone()).collect()).collect());
                    match zero(&d) {
                        Some(true) => {}
                        Some(false) if open => return unsure(),
                        Some(false) => {
                            let what = if k < m.min(n) { format!("{} 次の小行列式はすべて 0", k + 1) } else { format!("{k} 次の小行列式 {} が 0 でない", number(&d)) };
                            return (Truth::of(k == n), format!("階数 {k}（{what}）"));
                        }
                        None => open = true,
                    }
                }
            }
            if crate::exact::exhausted() {
                return unsure();
            }
        }
        if open { unsure() } else { (Truth::No, "階数 0（成分がすべて 0）".into()) }
    };
    // どの b にも解がある ⇔ 座標軸の向き e₁, …, e_m のどれにも解がある
    let onto = || {
        let cols = turned(a);
        for k in 0..m {
            match solve(&cols, &unit(k, m)) {
                None => return unsure(),
                Some(None) => return (Truth::No, format!("b = {} に解が無い", vector(&unit(k, m)))),
                Some(Some(_)) => {}
            }
        }
        (Truth::Yes, format!("{} のどれにも解がある", if m == 1 { "e₁".into() } else if m == 2 { "e₁, e₂".into() } else { format!("e₁, …, e{}", low(m)) }))
    };
    let eigen = || {
        let c = characteristic(a);
        let Some(z) = zero(&c[n - 1]) else { return unsure() };
        let real = numbers(a).map(|m| m.eigenvalues()).filter(|e| e.iter().all(|e| e.im == 0.0) && !e.is_empty());
        let list = real.map(|e| {
            let one = |e: &crate::linalg::Eigenvalue| { let v = crate::limit::number_text((e.re * 1e4).round() / 1e4).replace('-', "−"); if e.mult > 1 { format!("{v}（{} 重）", e.mult) } else { v } };
            format!("固有値 {}", e.iter().map(one).collect::<Vec<_>>().join(", "))
        });
        (Truth::of(!z), list.unwrap_or_else(|| format!("固有値は実数でないものがある。固有多項式の t = 0 での値 {}", number(&c[n - 1]))))
    };
    let of = |f: &dyn Fn() -> (Truth, String)| if square { f() } else { absent() };
    let columns = independent(&turned(a), "a");
    let rows = independent(a, "r");
    vec![
        line("inverse", "A は可逆（逆行列がある）".into(), of(&inverse)),
        line("det", "det A ≠ 0".into(), of(&det)),
        line("kernel", "核が 0 だけ（ker A = {0}）".into(), kernel()),
        line("rank", format!("階数が列の数 {n} と同じ"), rank()),
        line("columns", "列が 1 次独立".into(), columns),
        line("rows", "行が 1 次独立".into(), rows),
        line("onto", "どの b にも Ax = b の解がある".into(), onto()),
        line("eigen", "固有値に 0 が無い".into(), of(&eigen)),
    ]
}

/// 整数の行列の条件（正方行列だけ）: 成分がすべて整数・det = ±1・逆行列の成分がすべて整数
pub(crate) fn whole(a: &Rows) -> Vec<Line> {
    let n = a.len();
    let square = n == a[0].len();
    let not = |t: &Term| t.as_rat().is_none_or(|q| q.denominator().to_string() != "1");
    let place = |m: &Rows| (0..m.len()).flat_map(|i| (0..m[0].len()).map(move |j| (i, j))).find(|(i, j)| not(&m[*i][*j])).map(|(i, j)| (i, j, number(&m[i][j])));
    let entries = |m: &Rows| place(m).map_or((Truth::Yes, "全部整数".to_string()), |(i, j, v)| (Truth::No, format!("({}, {}) 成分が {v}", i + 1, j + 1)));
    let line = |key, what: &str, (truth, why): (Truth, String)| Line { key, what: what.into(), truth, why };
    let own = entries(a);
    if !square {
        let absent = || (Truth::Absent, SQUARE.to_string());
        return vec![line("integer", "A の成分がすべて整数", own), line("unit", "det A = 1 か −1", absent()), line("back", "A⁻¹ の成分もすべて整数", absent())];
    }
    let d = determinant(a);
    let one = |v: i64| zero(&d.sub(&Term::int(v)));
    let unit = match (one(1), one(-1)) {
        (Some(p), Some(q)) => (Truth::of(p || q), format!("det A = {}", number(&d))),
        _ => (Truth::Unsure, UNSURE.into()),
    };
    let wide = a.iter().enumerate().map(|(i, r)| r.iter().cloned().chain((0..n).map(|j| Term::int(i64::from(i == j)))).collect()).collect();
    let back = match reduce(wide, n) {
        None => (Truth::Unsure, UNSURE.into()),
        Some((_, p)) if p.len() < n => (Truth::No, "逆行列が無い".into()),
        Some((red, _)) => entries(&red.iter().map(|r| r[n..].to_vec()).collect()),
    };
    vec![line("integer", "A の成分がすべて整数", own), line("unit", "det A = 1 か −1", unit), line("back", "A⁻¹ の成分もすべて整数", back)]
}

/// 長方形で条件が分かれるわけ
fn apart(a: &Rows, lines: &[Line]) -> String {
    let (m, n) = (a.len(), a[0].len());
    let is = |key: &str| lines.iter().find(|l| l.key == key).map(|l| l.truth);
    if m == n {
        let shown: Vec<&Line> = lines.iter().filter(|l| l.truth != Truth::Unsure).collect();
        return match shown.first() {
            Some(l) if shown.len() == lines.len() => format!("正方行列では、8 つはいつも同時に{}", if l.truth == Truth::Yes { "成り立つ" } else { "崩れる" }),
            _ => "0 かどうかを決められない数があります".into(),
        };
    }
    let wide = n > m;
    let head = if wide { format!("横長: {n} 本の列が ℝ{} に入るので、列は必ず余り、核は 0 だけにならない", up(m)) } else { format!("縦長: 列は {n} 本しか無いので、ℝ{} のすべてには届かない", up(m)) };
    let tail = match is(if wide { "rows" } else { "columns" }) {
        Some(Truth::Yes) if wide => "。行は独立なので、どの b にも解はある（1 つに決まらない）",
        Some(Truth::Yes) => "。列は独立なので、解があれば 1 つだけ",
        Some(Truth::No) if wide => "。行も従属なので、解の無い b もある",
        Some(Truth::No) => "。列も従属なので、解があっても 1 つに決まらない",
        _ => "",
    };
    format!("{head}{tail}")
}

fn up(n: usize) -> String {
    if n == 1 { String::new() } else { n.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect() }
}

/// 分母を払う（分数だけのとき）
fn cleared(v: Vec<Term>) -> Vec<Term> {
    let Some(q) = v.iter().map(|t| t.as_rat().cloned()).collect::<Option<Vec<_>>>() else { return v };
    let scale = q.iter().fold(crate::exact::num::Int::ONE, |s, r| crate::exact::num::lcm(&s, &r.denominator().clone().into()));
    let scale = Term::Num(scale.into());
    v.iter().map(|t| t.mul(&scale)).collect()
}

fn numbers(a: &Rows) -> Option<Matrix> {
    let v = a.iter().flatten().map(|t| crate::exact::ball::value(t, 64).ok().map(|b| b.to_f64().0).filter(|v| v.is_finite())).collect::<Option<Vec<_>>>()?;
    Some(Matrix::new(a.len(), a[0].len(), v))
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 行が見せる行列
struct Found {
    a: Rows,
    label: String,
    /// 成分の式から行き着くスライダー
    used: Vec<String>,
    /// 成分ごとの書き戻し先（つかめる列）
    write: Vec<Write>,
    /// 定義の行の名前
    name: Option<String>,
    /// `A は可逆` の行か
    stated: bool,
}

fn command(line: &str) -> Option<String> {
    let h = super::head(line).filter(|h| h.name == "invertible")?;
    match h.args.as_deref() { Some([a]) => Some(a.text.clone()), _ => None }
}

fn entries(row: &Row, e: &Expr) -> Result<Option<Rows>, String> {
    let Some((rows, cols, items)) = crate::expand::matrix_value(e, row.params)? else { return Ok(None) };
    crate::expand::note_names(&items);
    if valueless(&items, row.params) {
        return Err("今の値では、この行列の成分に値がありません（0 で割っています）".into());
    }
    if Matrix::from_items(rows, cols, &items, row.params).is_none() {
        return Err(crate::eval::only_numbers(&items, row.params, || "条件の表の行列は、成分を数とスライダーだけで書いてください（複素数・座標は使えません）".into()));
    }
    if rows > MAX || cols > MAX {
        return Err(format!("条件の表は {MAX}×{MAX} まで（{rows}×{cols} です）"));
    }
    let written = crate::judge::literal::restored_expr(row.source, e).unwrap_or_else(|| e.clone());
    let v = match crate::exact::term_of(&written, row.params) {
        Some(Term::Matrix(r, c, v)) if (r, c) == (rows, cols) => v,
        Some(Term::Tuple(v)) if v.len() == rows * cols => v,
        Some(t) if rows * cols == 1 => vec![t],
        _ => return Err("この行列の成分は、まだ厳密に計算できません".into()),
    };
    Ok(Some(v.chunks(cols).map(<[Term]>::to_vec).collect()))
}

/// 数とスライダーだけの成分なのに、今の値では数にならないものがあるか
fn valueless(items: &[Expr], params: &Params) -> bool {
    items.iter().any(|e| {
        crate::eval::Program::compile_with(e, &[], params).is_ok_and(|p| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            !out[0].re.is_finite()
        })
    })
}

/// 成分ごとの書き戻し先: この行に書いた数か、スライダー 1 つ
fn writes(row: &Row, e: &Expr, own: bool, size: usize) -> Vec<Write> {
    let items = match e {
        Expr::Matrix { items, .. } => items.clone(),
        Expr::Var(n) => match crate::expand::written_value(n) { Some(Expr::Matrix { items, .. }) => items, _ => return vec![Write::None; size] },
        _ => return vec![Write::None; size],
    };
    // 行に書いた行列なら、⟦ の後ろに並んだ成分の文から数の番号を引く
    let cs: Vec<char> = row.source.chars().collect();
    let numbers = row.numbers_in();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    if let Some(open) = cs.iter().position(|c| *c == '⟦').filter(|_| own) {
        let (mut depth, mut from) = (0, open + 1);
        for (k, c) in cs.iter().enumerate().skip(open) {
            match c {
                '(' | '[' | '⟦' | '{' => depth += 1,
                ')' | ']' | '⟧' | '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 || depth == 1 && matches!(c, ',' | ';') {
                spans.push((from, k));
                from = k + 1;
            }
            if depth == 0 {
                break;
            }
        }
    }
    let plain = |e: &Expr| matches!(e, Expr::Num(_)) || matches!(e, Expr::Neg(a) if matches!(**a, Expr::Num(_)));
    items
        .iter()
        .enumerate()
        .map(|(k, e)| match e {
            Expr::Var(n) if row.params.contains_key(n) => Write::Param(n.clone()),
            e if plain(e) && spans.len() == items.len() => numbers.iter().position(|(_, p)| (spans[k].0..spans[k].1).contains(p)).map_or(Write::None, Write::Number),
            _ => Write::None,
        })
        .collect()
}

fn found(row: &Row) -> Result<Option<Found>, String> {
    let names = crate::expand::names();
    if let Some(t) = command(row.source) {
        let e = crate::parser::parse_with(&t, &names).map_err(|e| e.to_string())?;
        let Some(a) = entries(row, &e)? else { return Err(format!("{t} は行列ではありません（可逆かどうかは、行列について言う言葉です）")) };
        let size = a.len() * a[0].len();
        return Ok(Some(Found { used: crate::expand::reached_in(&e, row.params), write: writes(row, &e, true, size), a, label: crate::equation::matrix_label(&e), name: None, stated: true }));
    }
    if row.settings.text(SHOW) != Some(EQUIV) {
        return Ok(None);
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &names) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let (e, name) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e.clone(), None),
        ([Rel::Eq], [Expr::Var(n), _]) if matches!(crate::expand::definition_line(&chain.exprs[0]), Some((_, 0, _))) => (chain.exprs[0].clone(), Some(n.clone())),
        _ => return Ok(None),
    };
    let Some(a) = entries(row, &e)?.filter(|a| a[0].len() > 1) else { return Ok(None) };
    let size = a.len() * a[0].len();
    Ok(Some(Found { used: crate::expand::reached_in(&e, row.params), write: writes(row, &e, name.is_some() || matches!(e, Expr::Matrix { .. }), size), a, label: crate::equation::matrix_label(&e), name, stated: false }))
}

/// $\lambda_k(H)$ だけの行: 値を種類の文に出す（図は `det A` の行と同じく、高さがその値の平面）
fn value_kind(row: &Row) {
    let Some(h) = row.source.strip_prefix('@').filter(|s| s.starts_with(EIGEN)).and_then(|_| super::head(row.source)) else { return };
    let Some([k, _]) = h.args.as_deref() else { return };
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return };
    if let Ok(Expr::Num(v)) = crate::expand::expand(&e, row.params) {
        let name = if k.text.trim() == "0" { "最小の固有値".to_string() } else { format!("固有値 λ{}", k.text.trim().parse().map_or(String::new(), low)) };
        crate::expand::set_kind(format!("{name} = {}（高さがこの値の平面）", crate::equation::format_number(v)));
    }
}

/// 決めた量の仕事の中で計算する。使い切ったら「決められない」が残る
fn worked<T>(f: impl FnOnce() -> T) -> T {
    crate::exact::with_work_limit(WORK, f).0
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(kind) = integral(row)? {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    value_kind(row);
    let Some(f) = found(row)? else { return Ok(Shaped::No) };
    let lines = worked(|| table(&f.a));
    let (m, n) = (f.a.len(), f.a[0].len());
    let l = &f.label;
    let truth = lines[0].truth;
    // 成分のスライダーの今の値での答え
    let when = || crate::claim::when_text(&f.used, row.params);
    let kind = match (f.stated, truth) {
        (true, Truth::Yes) => format!("成り立つ（真）: {l} は可逆{}", when()),
        (true, Truth::No) => format!("成り立たない（偽）: {l} は可逆でない{}", when()),
        (true, Truth::Absent) => format!("成り立たない（偽）: {l} は {m}×{n} で正方行列でない"),
        (true, Truth::Unsure) => "決められません: 0 かどうかを決められない数があります".into(),
        (false, Truth::Absent) => format!("{l} と、可逆の条件（長方形では分かれる）"),
        (false, _) => format!("{l} と、同値な 8 つの条件"),
    };
    let mut out = Scene::new(kind);
    if row.draw {
        draw(row, &f, &mut out);
    }
    if let Some(n) = &f.name {
        crate::expand::mark_def_line(n, Some(out.kind.clone()));
    }
    Ok(Shaped::Scene(out))
}

/// 表（JSON。読む側は `web/src/lib/views/conditions.ts`）
pub fn answer(row: &Row, _: &str) -> Result<Answer, String> {
    let Some(f) = found(row)? else { return Err("この行には、条件を調べる行列がありません".into()) };
    let lines = worked(|| table(&f.a));
    let whole = worked(|| whole(&f.a));
    // 表の文の A は、行に書いた名前に
    let named = |t: &str| if f.label == "A" { t.to_string() } else { t.replace("A⁻¹", &format!("{}⁻¹", f.label)).replace("det A", &format!("det {}", f.label)).replace("ker A", &format!("ker {}", f.label)).replace("A は", &format!("{} は", f.label)).replace("A の", &format!("{} の", f.label)).replace("Ax", &format!("{}x", f.label)).replace("A(", &format!("{}(", f.label)) };
    let list = |v: &[Line]| {
        let one = |l: &Line| format!("{{\"key\":{},\"what\":{},\"truth\":{},\"why\":{}}}", text(l.key), text(&named(&l.what)), text(l.truth.code()), text(&named(&l.why)));
        format!("[{}]", v.iter().map(one).collect::<Vec<_>>().join(","))
    };
    let head = format!("{{\"label\":{},\"rows\":{},\"cols\":{},\"lines\":{},\"whole\":{},\"apart\":{}}}", text(&f.label), f.a.len(), f.a[0].len(), list(&lines), list(&whole), text(&apart(&f.a, &lines)));
    Ok(Answer { head, data: Vec::new() })
}

// ---------------------------------------------------------------------------
// 図: 列の矢印（つかめる）と、行き先の方眼
// ---------------------------------------------------------------------------

fn draw(row: &Row, f: &Found, out: &mut Scene) {
    let (m, n) = (f.a.len(), f.a[0].len());
    let room = if row.flat { 2 } else { 3 };
    if m > room {
        out.note(format!("{} の列は {m} 次元なので描けません{}", f.label, if m == 3 { "（3D 表示にすると描けます）" } else { "" }));
        return;
    }
    let Some(a) = numbers(&f.a) else { return };
    let column = |j: usize| -> Vec<f64> { (0..m).map(|i| a.at(i, j)).collect() };
    let at = |c: &[f64]| -> P3 { row.place(&(0..m).map(|i| (0..c.len()).map(|j| c[j] * a.at(i, j)).sum()).collect::<Vec<f64>>()) };
    // 行き先の方眼（列が 2 本のとき）: 階数が落ちると、線や点に潰れる
    if n == 2 {
        const REACH: i32 = 4;
        let mut points = Vec::new();
        for k in -REACH..=REACH {
            let (k, r) = (f64::from(k), f64::from(REACH));
            points.extend([at(&[k, -r]), at(&[k, r]), BREAK, at(&[-r, k]), at(&[r, k]), BREAK]);
        }
        out.line(Layer::new(Role::Faint, &points).named("方眼の像"));
    }
    // 列が張る平行四辺形・平行六面体
    let quad = |o: [f64; 3], u: usize, v: usize| -> [P3; 4] {
        let go = |s: f64, t: f64| { let mut c = o; c[u] += s; c[v] += t; at(&c[..n.min(3)]) };
        [go(0.0, 0.0), go(1.0, 0.0), go(1.0, 1.0), go(0.0, 1.0)]
    };
    let mut faces: Vec<[P3; 4]> = Vec::new();
    if n == 2 {
        faces.push(quad([0.0; 3], 0, 1));
    } else if (m, n) == (3, 3) {
        for (u, v, w) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            faces.push(quad([0.0; 3], u, v));
            let mut far = [0.0; 3];
            far[w] = 1.0;
            faces.push(quad(far, u, v));
        }
    }
    if !faces.is_empty() {
        out.fill(Layer::new(Role::Aux, &faces.iter().flat_map(|c| [c[0], c[1], c[2], c[0], c[2], c[3]]).collect::<Vec<_>>()).sheets(faces.len()));
        out.line(Layer::new(Role::Aux, &faces.iter().flat_map(|c| [c[0], c[1], c[2], c[3], c[0], BREAK]).collect::<Vec<_>>()));
    }
    for j in 0..n {
        let tip = row.place(&column(j));
        out.arrows.push(Arrow { role: Role::Main, tone: j as u8 + 1, from: row.place(&vec![0.0; m]), to: tip, tag: format!("a{}", low(j + 1)) });
        let write = [0, 1, 2].map(|i| if i < m { f.write[i * n + j].clone() } else { Write::None });
        if write.iter().any(|w| *w != Write::None) {
            out.handles.push(InputPoint { at: tip, write, within: None });
        }
    }
    // 向きは、回る印でも
    if (m, n) == (2, 2) {
        let d = a.at(0, 0) * a.at(1, 1) - a.at(0, 1) * a.at(1, 0);
        let sign = if d.abs() < 1e-12 { "面積 0".to_string() } else { format!("{} 面積 {}", if d > 0.0 { "↺ +" } else { "↻ −" }, crate::limit::number_text((d.abs() * 1e3).round() / 1e3)) };
        out.labels.push(Label { at: at(&[0.5, 0.5]), text: sign, role: Role::Aux });
    }
}

// ---------------------------------------------------------------------------
// 成分が整数・有理数の行列
// ---------------------------------------------------------------------------

/// $A^{-1}\in\mathbb Z^{2\times2}$ だけの行の答え
fn integral(row: &Row) -> Result<Option<String>, String> {
    let line = row.source;
    if !crate::space::compound::integral(line) || line.contains(['⇔', '⇒', '∧', '∨', '¬', '⦃', '@']) && !line.contains("@submat") {
        return Ok(None);
    }
    let Some((at, sign)) = line.char_indices().find(|c| matches!(c.1, '∈' | '∉')) else { return Ok(None) };
    let (left, right) = (line[..at].trim(), &line[at + sign.len_utf8()..]);
    let Some((field @ ('ℤ' | 'ℚ'), rows, cols)) = crate::space::compound::matrices(right) else { return Ok(None) };
    let e = crate::parser::parse_with(left, &crate::expand::names()).map_err(|e| e.to_string())?;
    let value = match crate::expand::matrix_value(&e, row.params) {
        // 逆行列が無ければ、∈ も ∉ も成り立たない（スライダーで行列式が 0 になる所でも、行の形を変えない）
        Err(why) if why.contains("逆行列はありません") => {
            super::note_sliders(line, row.params);
            return Ok(Some(format!("成り立たない（偽）（左辺に値がありません。{why}）")));
        }
        v => v?,
    };
    let Some((r, c, items)) = value else { return Ok(None) };
    crate::expand::note_names(&items);
    let when = crate::claim::when_text(&crate::expand::reached_in(&e, row.params), row.params);
    let told = |inside: bool, why: String| Some(if inside == (sign == '∈') { format!("成り立つ（真）{when}（{why}）") } else { format!("成り立たない（偽）{when}（{why}）") });
    if (r, c) != (rows, cols) {
        return Ok(told(false, format!("左辺は {r}×{c} の行列")));
    }
    if Matrix::from_items(r, c, &items, row.params).is_none() {
        // スライダーの今の値で 0 で割るとき（行列式が 0 の逆行列）
        return Ok(valueless(&items, row.params).then(|| "成り立たない（偽）（左辺に値がありません。今の値では 0 で割っています）".into()));
    }
    let written = crate::judge::literal::restored_expr(line, &e).unwrap_or_else(|| e.clone());
    let v = match crate::exact::term_of(&written, row.params) {
        Some(Term::Matrix(_, _, v) | Term::Tuple(v)) => v,
        Some(t) => vec![t],
        None => return Ok(Some("決められません（この行列の成分は、まだ厳密に計算できません）".into())),
    };
    for (k, t) in v.iter().enumerate() {
        let place = format!("({}, {}) 成分", k / c + 1, k % c + 1);
        match t.as_rat() {
            Some(q) if field == 'ℤ' && q.denominator().to_string() != "1" => return Ok(told(false, format!("{place}が {} で、整数でない", number(t)))),
            Some(_) => {}
            // 整数・分数でないと言えるのは、書いた式が無理数と分かるとき
            None => match crate::judge::rational(&items[k]) {
                Some(_) => {}
                None => return Ok(Some(format!("決められません（{place}が整数・分数かどうか、式からは分かりません）"))),
            },
        }
    }
    Ok(told(true, if field == 'ℤ' { "成分がすべて整数".into() } else { "成分がすべて有理数".into() }))
}

// ---------------------------------------------------------------------------
// 固有値を大きい順に並べた番号
// ---------------------------------------------------------------------------

/// 計算エンジンの中の名前: `@eigat(k,M)`。k = 0 は最小の固有値、k = 1, 2, … は大きい方から k 番目
pub(crate) const EIGEN: &str = "eigat";

/// 番号の付いた固有値 $\lambda_1(H)$・$\lambda_{\min}(H)$・$\lambda_{\max}(H)$ を、[`EIGEN`] の式に書き直す。
/// 括弧の中が行列のときだけ（$\lambda_1(t)$ と決めた関数・スライダー $\lambda_1$ との積は、今までのまま）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    // 行の頭の ρ(P)=1 は、P が行列なら関数 ρ の定義でなく、スペクトル半径の等式
    let radius = |l: &str| -> Option<String> {
        let l = l.trim();
        let cs: Vec<char> = l.strip_prefix("rho").map(|r| r.trim_start().chars().collect())?;
        let end = (cs.first() == Some(&'(')).then(|| super::matching(&cs, 0)).flatten()?;
        let (inner, rest): (String, String) = (cs[1..end].iter().collect(), cs[end + 1..].iter().collect());
        let known = src.lines().chain(rows.iter().map(String::as_str)).any(|l| l.trim().strip_prefix(&inner).is_some_and(|r| r.trim_start().strip_prefix('=').is_some_and(|r| r.contains('⟦'))));
        (rest.trim_start().starts_with('=') && known && !params.contains_key("rho")).then(|| format!("@specrad({inner},{inner}){rest}"))
    };
    if rows.iter().map(String::as_str).chain(src.lines()).any(|l| radius(l).is_some()) {
        let new: Vec<String> = src.lines().map(|l| radius(l).unwrap_or_else(|| l.to_string())).collect();
        let own: Vec<Option<String>> = rows.iter().map(|r| radius(r)).collect();
        for (r, t) in rows.iter_mut().zip(own) {
            if let Some(t) = t {
                *r = t;
            }
        }
        let new = new.join("\n");
        return Some(open(&new, rows, params).unwrap_or(new));
    }
    const HEAD: &str = "{lambda}_";
    if !rows.iter().any(|r| r.contains(HEAD)) && !src.contains(HEAD) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(str::trim).chain(rows.iter().map(|r| r.trim())).map(String::from).collect();
    // ρ_{ij}=Σ_k… と成分で決めた行列も。同じ文は 1 回だけ読む（定義の表を作り直すので重い。[`super::matrix_open`] と同じ）
    let settled = crate::textbook::entries::settled(&lines, params);
    let known = std::cell::RefCell::new(std::collections::HashMap::<String, Option<usize>>::new());
    let size = |t: &str| {
        if let Some(v) = known.borrow().get(t) {
            return *v;
        }
        let found = crate::expand::isolated(|| {
            let _defs = crate::expand::install(crate::expand::Defs::parse(&settled.join("\n"), params));
            let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
            crate::expand::matrix_value(&e, params).ok()?.filter(|(r, c, _)| r * c > 1).map(|m| m.0)
        });
        known.borrow_mut().insert(t.to_string(), found);
        found
    };
    let matrix = |t: &str| size(t).is_some();
    // λ_1(t)=… と決めた名前（引数が行列でない）は、関数のまま
    let taken = |name: &str| params.contains_key(&name.replace(['{', '}', '_', '(', ')'], "")) || lines.iter().any(|l| {
        l.strip_prefix(name).and_then(|r| r.trim_start().strip_prefix('(')).and_then(|r| r.split_once(')')).is_some_and(|(a, r)| r.trim_start().starts_with('=') && !matrix(a)) || l.strip_prefix(name).is_some_and(|r| r.trim_start().starts_with('='))
    });
    let change = |line: &str| -> Option<String> {
        let mut out = String::new();
        let mut rest = line;
        let mut hit = false;
        let mut open: Vec<(String, usize)> = Vec::new();
        while let Some(at) = rest.find(HEAD) {
            let after = &rest[at + HEAD.len()..];
            out.push_str(&rest[..at]);
            let digits: usize = after.bytes().take_while(u8::is_ascii_digit).count();
            let index = if digits > 0 { Some((after[..digits].to_string(), digits)) } else { ["(min)", "(max)"].iter().find(|w| after.starts_with(**w)).map(|w| ((if *w == "(min)" { "0" } else { "1" }).to_string(), w.len())) };
            // Σ_k λ_k(ρ) の k（和の番号のときだけ）
            let index = index.or_else(|| {
                let v = after.strip_prefix('(')?.chars().next().filter(char::is_ascii_alphabetic)?;
                (after[2..].starts_with(')') && super::tensor_uses::summed(line, v)).then(|| (v.to_string(), 3))
            });
            let read = index.filter(|i| i.0 != "0" || digits == 0).and_then(|(k, len)| {
                let gap = after[len..].len() - after[len..].trim_start().len();
                let cs: Vec<char> = after[len + gap..].chars().collect();
                let end = (cs.first() == Some(&'(')).then(|| super::matching(&cs, 0)).flatten()?;
                let inner: String = cs[1..end].iter().collect();
                if !k.starts_with(|c: char| c.is_ascii_digit()) {
                    open.push((k.clone(), size(&inner)?));
                }
                (matrix(&inner) && !taken(&rest[at..at + HEAD.len() + len])).then(|| (format!("@{EIGEN}({k},{inner})"), at + HEAD.len() + len + gap + cs[..=end].iter().map(|c| c.len_utf8()).sum::<usize>()))
            });
            match read {
                Some((new, to)) => {
                    hit = true;
                    out.push_str(&new);
                    rest = &rest[to..];
                }
                None => {
                    out.push_str(HEAD);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        hit.then(|| super::tensor_uses::ranged(&out, &open))
    };
    for r in rows.iter_mut() {
        if let Some(t) = change(r) {
            *r = t;
        }
    }
    let new: Vec<String> = src.lines().map(|l| change(l).unwrap_or_else(|| l.to_string())).collect();
    let new = new.join("\n");
    (new != src).then_some(new)
}

/// `@eigat(k,M)` の k と、M の大きさの検査
fn order(k: &Expr, rows: usize, cols: usize) -> Result<usize, String> {
    let Expr::Num(k) = k else { return Err("固有値の番号は、1 以上の整数にしてください".into()) };
    if rows != cols {
        return Err(format!("固有値は正方行列で使えます（{rows}×{cols} です）"));
    }
    if *k > rows as f64 {
        return Err(format!("{rows}×{rows} の行列の固有値は {rows} 個です（大きい順に λ₁ から λ{}）", low(rows)));
    }
    Ok(if *k == 0.0 { rows } else { *k as usize })
}

/// 固有値 v のごく近くに、固有多項式のちょうど根になる分母の小さい分数があれば、その値
fn fraction_root(a: &Matrix, v: f64) -> Option<f64> {
    let q: Vec<Term> = a.rationals()?.into_iter().map(|r| Term::Num(r.0)).collect();
    let near = (1..=1000i64).map(|d| ((v * d as f64).round(), d)).find(|(p, d)| (p / *d as f64 - v).abs() <= 1e-12 * v.abs().max(1.0) && p.abs() < 9e15)?;
    let t = Term::rat(near.0 as i64, near.1 as u64);
    let shifted: Rows = (0..a.rows).map(|i| (0..a.rows).map(|j| if i == j { q[i * a.rows + j].sub(&t) } else { q[i * a.rows + j].clone() }).collect()).collect();
    (a.rows <= MAX && determinant(&shifted).is_zero()).then(|| near.0 / near.1 as f64)
}

/// 大きい方から k 番目の固有値。固有値が全部実数のときだけ
pub(crate) fn eigenvalue(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [k, m] = args else { return Err("λ_k(M) の引数は、行列 1 つにしてください".into()) };
    let m = Mat::of(&x.scalar(m)?).ok_or("λ_k(M) の M は、行列にしてください")?;
    let k = order(k, m.rows, m.cols)?;
    crate::expand::add_note("λ₁ ≥ λ₂ ≥ …: 固有値の大きい順。重なりも数える");
    if let Some(a) = Matrix::from_items(m.rows, m.cols, &m.items, x.params) {
        crate::expand::note_names(&m.items);
        let all = a.eigenvalues();
        if all.iter().any(|e| e.im != 0.0) {
            return Err("実数でない固有値があるので、大きい順に並べられません".into());
        }
        let mut v: Vec<f64> = all.iter().flat_map(|e| vec![e.re; e.mult]).collect();
        v.sort_by(|a, b| b.total_cmp(a));
        let v = *v.get(k - 1).ok_or("固有値を計算できませんでした")?;
        // 小数で求めた値なので、近い数と等しいとは言わない（等しいかは [`exact_eigenvalue`] の式で比べる）。ちょうど分数なら、その分数
        if let Some(q) = fraction_root(&a, v) {
            return Ok(Val::S(Expr::Num(q)));
        }
        crate::expand::mark_numeric();
        return Ok(Val::S(Expr::Num(v)));
    }
    // 2 次の対称行列は、文字のまま (a + d)/2 ± √(((a − d)/2)² + b²)
    if m.rows == 2 && m.at(0, 1) == m.at(1, 0) && !m.items.iter().any(crate::parser::uses_i) {
        let bin = |o: BinOp, a: Expr, b: Expr| Expr::Bin(o, Box::new(a), Box::new(b));
        let half = |e: Expr| bin(BinOp::Div, e, Expr::Num(2.0));
        let square = |e: Expr| bin(BinOp::Pow, e, Expr::Num(2.0));
        let (a, b, d) = (m.at(0, 0).clone(), m.at(0, 1).clone(), m.at(1, 1).clone());
        let root = Expr::Call(Func::Sqrt, vec![bin(BinOp::Add, square(half(bin(BinOp::Sub, a.clone(), d.clone()))), square(b))]);
        return Ok(Val::S(bin(if k == 1 { BinOp::Add } else { BinOp::Sub }, half(bin(BinOp::Add, a, d)), root)));
    }
    Err("λ_k(M) の成分は、数とスライダーだけで書いてください（文字のままは、2 次の対称行列だけ）".into())
}

/// 厳密値の道の [`EIGEN`]: 固有多項式の根を、大きい順に数える
pub(crate) fn exact_eigenvalue(k: &Expr, m: &crate::exact::matrix::EMat) -> Result<Term, crate::exact::Stop> {
    use crate::exact::Stop;
    let k = order(k, m.rows, m.cols).map_err(Stop::NotFound)?;
    let hard = || Stop::NotFound("この行列の固有値は、まだ厳密に計算できません".into());
    let mut v: Vec<(f64, Term)> = Vec::new();
    for (t, mult) in crate::exact::eigen::real_roots(m)?.ok_or_else(hard)? {
        let at = crate::exact::ball::value(&t, 64).map_err(|_| hard())?.to_f64().0;
        v.extend(std::iter::repeat_n((at, t), mult));
    }
    v.sort_by(fieldnum::sorts::by_first_down);
    v.into_iter().nth(k - 1).map(|v| v.1).ok_or_else(hard)
}

// ---------------------------------------------------------------------------
// 成分が決めていない文字の行列の文
// ---------------------------------------------------------------------------

/// 今までの道が誤りにした行のうち、行列の成分の決めていない文字についての文なら、どの値でも成り立つかを答える。
/// 文字が行列の定義の中にあるときだけ（行に書いた $\det A=k$ の k は、今までどおり、スライダーにするよう言う）
pub(crate) fn lettered(source: &str, params: &Params) -> Option<String> {
    let (truth, letters, at) = crate::judge::matrices::general(source, params)?;
    // ブロック行列 N=(O A; A O) の A は、数とは限らない（数なら N^T=N でも、行列では A^T=A のときだけ）
    let capital: Vec<String> = letters.iter().filter(|n| n.len() == 1 && !matches!(n.as_str(), "I" | "O" | "E") && n.starts_with(|c: char| c.is_ascii_uppercase())).cloned().collect();
    if truth && !capital.is_empty() {
        return Some(crate::discrete::as_either(&capital));
    }
    let all = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let at = at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
    Some(match (truth, at.is_empty()) {
        (true, _) => format!("成り立つ（真）。どの {all} でも（成分の文字の式の計算で決まった）"),
        (false, true) => format!("成り立たない（偽）。どの {all} でも成り立つわけではない"),
        (false, false) => format!("成り立たない（偽）。反例: {at}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(v: &[i64], cols: usize) -> Rows {
        v.chunks(cols).map(|r| r.iter().map(|x| Term::int(*x)).collect()).collect()
    }

    fn truths(a: &Rows) -> Vec<(&'static str, Truth)> {
        table(a).into_iter().map(|l| (l.key, l.truth)).collect()
    }

    /// 0〜base−1 の数字の並びを、`low` だけ下げた整数に
    fn digits(mut k: usize, base: usize, len: usize, low: i64) -> Vec<i64> {
        (0..len).map(|_| { let d = (k % base) as i64 + low; k /= base; d }).collect()
    }

    /// 正方行列の 8 つは、手で書いた行列式の式と、いつも全部同じ答え（成分 −2〜2 の 2 次の全部と、−1〜1 の 3 次を飛び飛びに）
    #[test]
    fn eight_conditions_agree_on_square_matrices() {
        let (mut yes, mut no) = (0, 0);
        let mut look = |v: &[i64], n: usize, det: i64| {
            let t = truths(&rows(v, n));
            assert!(t.iter().all(|(_, t)| *t == Truth::of(det != 0)), "{v:?}（det {det}）: {t:?}");
            if det == 0 { no += 1 } else { yes += 1 }
        };
        for k in 0..625 {
            let v = digits(k, 5, 4, -2);
            look(&v, 2, v[0] * v[3] - v[1] * v[2]);
        }
        for k in (0..19683).step_by(37) {
            let v = digits(k, 3, 9, -1);
            let d = v[0] * (v[4] * v[8] - v[5] * v[7]) - v[1] * (v[3] * v[8] - v[5] * v[6]) + v[2] * (v[3] * v[7] - v[4] * v[6]);
            look(&v, 3, d);
        }
        assert!(yes > 300 && no > 100, "真 {yes}・偽 {no}");
    }

    /// 長方形: 核・階数・列はそろい、行と「どの b にも解」がそろう。両方が成り立つことは無い。答えは 2 次の小行列式の手計算で
    #[test]
    fn rectangles_split_the_conditions() {
        let mut seen = [0; 2];
        for k in 0..729 {
            let v = digits(k, 3, 6, -1);
            let minors = [v[0] * v[4] - v[1] * v[3], v[0] * v[5] - v[2] * v[3], v[1] * v[5] - v[2] * v[4]];
            let full = minors.iter().any(|d| *d != 0);
            seen[usize::from(full)] += 1;
            for wide in [true, false] {
                let a = if wide { rows(&v, 3) } else { turned(&rows(&v, 3)) };
                for (key, t) in truths(&a) {
                    let want = match key {
                        "inverse" | "det" | "eigen" => Truth::Absent,
                        "kernel" | "rank" | "columns" => Truth::of(full && !wide),
                        _ => Truth::of(full && wide),
                    };
                    assert_eq!(t, want, "{key} {v:?}（横長 {wide}）");
                }
            }
        }
        assert!(seen[0] > 50 && seen[1] > 500, "{seen:?}");
    }

    /// 根号の成分でも、近い小数でなく式で決める
    #[test]
    fn roots_are_decided_exactly() {
        let r = crate::exact::term::pow(Term::int(2), Term::rat(1, 2));
        let a = vec![vec![r.clone(), Term::int(1)], vec![Term::int(2), r.clone()]];
        assert!(truths(&a).iter().all(|t| t.1 == Truth::No), "{:?}", truths(&a));
        // 10 桁まで同じ数 1.4142135624 に替えると、可逆
        let near = Term::rat(14_142_135_624, 10_000_000_000);
        let a = vec![vec![near, Term::int(1)], vec![Term::int(2), r]];
        assert!(truths(&a).iter().all(|t| t.1 == Truth::Yes), "{:?}", truths(&a));
    }

    /// 根拠の文は、本当のこと
    #[test]
    fn reasons_are_true() {
        let why = |a: &Rows, key: &str| table(a).into_iter().find(|l| l.key == key).unwrap().why;
        let s = rows(&[1, 2, 2, 4], 2);
        assert_eq!(why(&s, "kernel"), "A(−2, 1) = 0");
        assert_eq!(why(&s, "columns"), "a₂ = 2a₁");
        assert_eq!(why(&s, "rows"), "r₂ = 2r₁");
        assert_eq!(why(&s, "onto"), "b = (1, 0) に解が無い");
        assert_eq!(why(&s, "eigen"), "固有値 0, 5");
        let a = rows(&[1, 2, 3, 4], 2);
        assert_eq!(why(&a, "inverse"), "A⁻¹ = (−2, 1; 3/2, −1/2)（掛け戻すと I）");
        assert_eq!(why(&a, "det"), "det A = −2");
        assert_eq!(why(&rows(&[1, 2, 3, 0, 1, 4], 3), "columns"), "a₃ = −5a₁ + 4a₂");
        // 1/3 の入った答えは、分母を払う
        assert_eq!(why(&rows(&[3, 1, 3, 1], 2), "kernel"), "A(−1, 3) = 0");
    }

    /// 整数の行列: 逆行列も整数になるのは、det が ±1 のときだけ（成分 −2〜2 の 2 次の全部。逆行列は余因子の式で）
    #[test]
    fn integer_inverses_need_a_unit_determinant() {
        for k in 0..625 {
            let v = digits(k, 5, 4, -2);
            let d = v[0] * v[3] - v[1] * v[2];
            let back = d != 0 && v.iter().all(|x| x % d == 0);
            let t: Vec<Truth> = whole(&rows(&v, 2)).iter().map(|l| l.truth).collect();
            assert_eq!(t, [Truth::Yes, Truth::of(d.abs() == 1), Truth::of(back)], "{v:?}");
            assert_eq!(back, d.abs() == 1, "{v:?}");
        }
        // 整数でない成分があると、det = 1 でも逆行列は整数とは限らない
        let half = vec![vec![Term::rat(1, 2), Term::int(0)], vec![Term::int(0), Term::int(2)]];
        assert_eq!(whole(&half).iter().map(|l| l.truth).collect::<Vec<_>>(), [Truth::No, Truth::Yes, Truth::No]);
    }
}
