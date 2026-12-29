//! データの点（文書 25 の 2.3・FV2 当てはめと補間・FV12 平面の図形）。
//!
//! - 届く文: `f(x)={fit}(P,ax+b)`・`g(x)={spline}(P)`・`{hull}(P)`。`P=((0,1),(1,2))`・`P=[(0,1),(1,2)]` は今ある点の並びの定義、
//!   `L=[1,2,4]` は数の並びの定義（`expand.rs` の `is_number_list`。項は `L_1`・`L_(k)`）
//! - `fit`・`interp`・`spline`・`bezier` は [`super::CALLS`]。最後に引数を 1 つ足した `{spline}(P,x)` が「x での値」で、これが内部の本当の形。
//!   省いた引数は [`with_argument`] が文の上で補う: 定義の行 `g(x)={spline}(P)` は仮引数、`{spline}(P)(3)` は後ろの括弧、ほかは x
//!   （ベジエは t）。`Defs::parse` と [`row`] の両方が通すので、`g(3)`・`g'(x)`・∫g もふつうの関数と同じ
//! - 当てはめで決める文字は、右辺を展開した後に残る文字から、入れる座標とスライダーを除いたもの（[`Formula::new`]）。
//!   1 次だけの文字は 1 回の最小二乗、そうでない文字は散らばった初めの値から探す（[`search`]）
//! - 式の行そのものは今までの道が描き、残差の線・値の文・つかめる点は [`row`]（`SHAPES`）が [`Shaped::Over`] で重ねる。
//!   ほかの行 `f(3)` にまで注が付かないように、注は [`row`] だけが出す
//! - ⚙ の鍵: `points`（使った点）・`residual`（残差の線）・`graph`（ずれの小さなグラフ）・`polygon`（ベジエの制御点を結ぶ線）
//! - 計算の芯は `core/fieldnum/src/lsq.rs`・`spline.rs`。貼った表 → 並びは `web/src/lib/pointInput.ts`
//! - テストは `core/tests/view_data.rs`

use fieldnum::lsq::{self, Descent, Model, Solved};
use fieldnum::spline::{natural, Weights};

use super::{split_args, unwritten, Arg, Row, Shaped};
use crate::diff::diff;
use crate::eval::{Params, Program};
use crate::expand::{apply_body, arg_name, current_defs, Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, SetE};
use crate::scene::{Act, Action, InputPoint, Layer, MiniSeries, Role, Scene, Series, Write, BREAK, P3};
use crate::timing;

mod fit_claims;
pub(crate) mod plane;

const NAMES: [&str; 4] = ["fit", "interp", "spline", "bezier"];
/// 1 次でない当てはめで、最後まで進める初めの値の数
const STARTS: usize = 8;
/// 1 つの初めの値から進める歩数の上限（収束しなければ、そう知らせる）
const STEPS: usize = 300;
/// 初めの値を選ぶときに見る点の数の目安（最後はすべての点で当てはめる）
const GLANCE: usize = 200;
/// つかめる点を出す点の数（これより多いと、点が重なってつかめない）
const HANDLES: usize = 2000;

// ---------------------------------------------------------------------------
// 省いた引数を補う（文のまま）
// ---------------------------------------------------------------------------

/// 文字の列の中の `{名前} (…)`: 名前・始まり・開く括弧と閉じる括弧の位置
struct Found {
    name: &'static str,
    open: usize,
    close: usize,
}

fn matching(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (k, c) in chars.iter().enumerate().skip(open) {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

fn after_blanks(chars: &[char], mut k: usize) -> usize {
    while chars.get(k) == Some(&' ') {
        k += 1;
    }
    k
}

/// `at` から始まる命令（`{spline} (P)`・`@spline(P)`）
fn command_at(chars: &[char], at: usize) -> Option<Found> {
    let close = match chars[at] {
        '{' => Some('}'),
        '@' => None,
        _ => return None,
    };
    let word: String = chars[at + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == '_').collect();
    let name = NAMES.into_iter().find(|n| *n == word)?;
    let mut k = at + 1 + name.len();
    if let Some(c) = close {
        if chars.get(k) != Some(&c) {
            return None;
        }
        k += 1;
    }
    let open = after_blanks(chars, k);
    (chars.get(open) == Some(&'(')).then_some(())?;
    Some(Found { name, open, close: matching(chars, open)? })
}

/// 行に命令があるか（全部の行で呼ばれるので、先に文字だけを見る）
fn mentions(line: &str) -> bool {
    line.contains(['{', '@']) && NAMES.iter().any(|n| line.contains(&format!("{{{n}}}")) || line.contains(&format!("@{n}")))
}

/// 省いた引数を補った文（補う所が無ければ `None`）。`g(x)={spline}(P)` → `g(x)={spline}(P,x)`、`{spline}(P)(3)` → `{spline}(P,3)`、
/// `y={spline}(P)` → `y={spline}(P,x)`、引数の無い定義 `h={spline}(P)` → `h(x)={spline}(P,x)`（`h={fit}(P,ax+b)` も。
/// 引数が無いままだと、`h(x)` が「h の式 × x」と読まれるため）
///
/// `own` は、利用者が自分の行で定義した名前（`spline(x) = 2x` など）。そちらが勝つので、触らない
pub(crate) fn with_argument(line: &str, own: &[&str]) -> Option<String> {
    if !mentions(line) {
        return one_point(line);
    }
    // 定義の行なら仮引数（計算エンジンの文での書き方のまま）
    let head = crate::parser::definition_head(line).map(|(_, args)| args.iter().map(|a| super::written(a)).collect::<Vec<_>>());
    let left = line.split_once('=').map(|(l, _)| l.trim());
    let mut chars: Vec<char> = line.chars().collect();
    // 名前だけの左辺（引数の無い定義）
    let bare = left.filter(|l| *l != "r" && is_name(l) && crate::expand::definable(&unwritten(l)));
    let (mut changed, mut open) = (false, None);
    // 後ろから見る（中の命令 fit(P, spline(Q)) が先。前の位置はずれない）
    for at in (0..chars.len()).rev() {
        let Some(f) = command_at(&chars, at).filter(|f| !own.contains(&f.name)) else { continue };
        let inner: String = chars[f.open + 1..f.close].iter().collect();
        let Some(args) = split_args(&inner) else { continue };
        // 当てはめは、名前だけの式（自分の関数 g かもしれない）のときだけ補う
        let short = match f.name {
            "fit" => args.len() == 2,
            _ => args.len() == 1,
        };
        if !short {
            continue;
        }
        let next = after_blanks(&chars, f.close + 1);
        let given = (chars.get(next) == Some(&'(')).then(|| matching(&chars, next)).flatten();
        let (value, end) = match given {
            Some(end) => (chars[next + 1..end].iter().collect::<String>(), end),
            None if f.name == "fit" && !is_name(&args[1].text) => {
                open = open.or(Some("x"));
                continue;
            }
            // Σ・∫・微分の中は、どの文字の関数かを書いてもらう
            None if chars[..at].contains(&'@') => continue,
            None => {
                let var = match (&head, f.name, left) {
                    (Some(a), "fit", _) => a.join(","),
                    (Some(a), ..) => a[0].clone(),
                    (None, "bezier", _) => "t".into(),
                    (None, _, Some("x")) => "y".into(),
                    (None, _, Some("r")) => "theta".into(),
                    _ => "x".into(),
                };
                open = Some(if f.name == "bezier" { "t" } else { "x" });
                (var, f.close)
            }
        };
        chars.splice(f.close..=end, format!(",{value})").chars());
        changed = true;
    }
    let text = chars.into_iter().collect::<String>();
    match (bare, open, text.split_once('=')) {
        (Some(name), Some(v), Some((_, right))) => Some(format!("{name}({v})={right}")),
        _ => changed.then_some(text),
    }
}

/// 点 1 つの並び `P=[(0,1)]` は、画面の変換がガウス記号と読んで `P= @gauss((0,1))` で届く。点の組に床関数は無いので、並びに戻す
fn one_point(line: &str) -> Option<String> {
    let (left, right) = line.split_once('=')?;
    let inner = right.trim().strip_prefix("@gauss(")?.strip_suffix(')')?.trim();
    let parts = split_args(inner.strip_prefix('(')?.strip_suffix(')')?)?;
    (is_name(left) && parts.len() >= 2).then(|| format!("{left}=[{inner}]"))
}

/// 行の中で、利用者が関数として定義している命令の名前
pub(crate) fn own_names(lines: &[&str]) -> Vec<&'static str> {
    let heads: Vec<String> = lines.iter().filter(|l| mentions(l)).filter_map(|l| crate::parser::definition_head(l)).map(|h| h.0).collect();
    NAMES.into_iter().filter(|n| heads.iter().any(|h| h == n)).collect()
}

/// 名前 1 つの文か（`g`・`P_1`・`{alpha}`）
fn is_name(text: &str) -> bool {
    matches!(crate::parser::tokenize(text).as_deref(), Ok([t, end]) if matches!(t.tok, crate::parser::Tok::Var(_)) && end.tok == crate::parser::Tok::Eof)
}

// ---------------------------------------------------------------------------
// 式を組み立てる道具
// ---------------------------------------------------------------------------

fn var(name: &str) -> Expr {
    Expr::Var(name.into())
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn num(v: f64) -> Expr {
    // 負の数は、書いた式と同じ形（−1.5）にする
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

/// u − a
fn minus(u: &Expr, a: f64) -> Expr {
    if a == 0.0 {
        u.clone()
    } else if a < 0.0 {
        bin(BinOp::Add, u.clone(), Expr::Num(-a))
    } else {
        bin(BinOp::Sub, u.clone(), Expr::Num(a))
    }
}

/// 有効数字 `digits` 桁の数（文に出す。負号は −）
pub(super) fn shown(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    let trim = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let text = format!("{:.*e}", digits - 1, v);
    let (mantissa, e) = text.split_once('e').unwrap_or((&text, "0"));
    let e: i32 = e.parse().unwrap_or(0);
    let out = if v == 0.0 {
        "0".into()
    } else if (-4..6).contains(&e) {
        trim(format!("{v:.*}", (digits as i32 - 1 - e).max(0) as usize))
    } else {
        format!("{}×10^{e}", trim(mantissa.into()))
    };
    out.replace('-', "−")
}

/// スライダーの行に書く数（有効 12 桁。0.8000000000000002 と書かない。指数は使わない）
fn written_number(v: f64) -> String {
    let digits = if v == 0.0 { 0 } else { (11 - v.abs().log10().floor() as i32).max(0) as usize };
    let s = format!("{v:.digits$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

/// 文に出す名前（`a1` → a_1、`alpha` → α）
fn name_text(name: &str) -> String {
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    let greek = GREEK.iter().find(|g| g.0 == head).map_or(head, |g| g.1);
    if digits.is_empty() { greek.into() } else { format!("{greek}_{digits}") }
}

/// 名前の LaTeX（スライダーの行 `\alpha=2` を足すとき）
fn name_latex(name: &str) -> String {
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    let head = if GREEK.iter().any(|g| g.0 == head) {
        format!("\\{head}")
    } else if head.chars().count() > 1 {
        format!("\\operatorname{{{head}}}")
    } else {
        head.into()
    };
    if digits.is_empty() { head } else { format!("{head}_{{{digits}}}") }
}

const GREEK: [(&str, &str); 33] = [
    ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"),
    ("theta", "θ"), ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"),
    ("tau", "τ"), ("upsilon", "υ"), ("phi", "φ"), ("varphi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Gamma", "Γ"),
    ("Delta", "Δ"), ("Theta", "Θ"), ("Lambda", "Λ"), ("Xi", "Ξ"), ("Sigma", "Σ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Omega", "Ω"),
];

fn joined(names: &[String]) -> String {
    names.iter().map(|n| name_text(n)).collect::<Vec<_>>().join(", ")
}

// ---------------------------------------------------------------------------
// 点の並び
// ---------------------------------------------------------------------------

/// 点の並び（どの点も成分の数が同じ）
#[derive(Debug, Clone, PartialEq)]
struct Data {
    /// 文に出す名前
    name: String,
    points: Vec<Vec<f64>>,
}

impl Data {
    fn dims(&self) -> usize {
        self.points.first().map_or(0, Vec::len)
    }

    /// 定義の名前 `name` が、2 成分か 3 成分の点の並びなら、その点
    fn of_points(defs: &crate::expand::Defs, name: &str, row: &Row) -> Option<Data> {
        crate::expand::trial(|| data(&mut Expander::new(defs, row.params), &var(name)).ok().filter(|_| {
            // 数だけの並びは、番号を横にした点に読まれるので除く
            matches!(Expander::new(defs, row.params).val(&var(name)), Ok(Val::S(Expr::List(items, ..))) if items.iter().all(|i| matches!(i, Expr::Tuple(_))))
        }))
    }

    fn column(&self, k: usize) -> Vec<f64> {
        self.points.iter().map(|p| p[k]).collect()
    }
}

/// 引数 `e` の点の並びの、点ごとの成分（`principal.rs`）
pub(super) fn point_rows(x: &mut Expander, e: &Expr) -> Result<Vec<Vec<f64>>, String> {
    data(x, e).map(|d| d.points)
}

const EXAMPLE: &str = "P = [(0, 1), (1, 2), (3, 2)]";

/// 引数 `e` の点の並び。数だけの並び $[2, 3, 5]$ は、番号を横にした点 $(1, 2), (2, 3), (3, 5)$ と読む
fn data(x: &mut Expander, e: &Expr) -> Result<Data, String> {
    let given = match e {
        Expr::Var(v) => Some(v.as_str()),
        _ => None,
    };
    let name = given.map_or("1 つ目の引数".to_string(), name_text);
    if let Some(v) = given {
        let known = x.defs.get(v).is_some() || x.defs.views.get(v).is_some() || x.params.contains_key(v);
        if !known && x.val(e).is_ok_and(|w| matches!(&w, Val::S(Expr::Var(w)) if w == v)) {
            return Err(format!("点の並び {name} がありません（{} の行を足してください）", EXAMPLE.replace('P', &name)));
        }
        // 条件で書いた有限の集合 {(k, k²) | k ∈ {1, …, 5}}
        if matches!(x.defs.get(v), Some(Def::Set(_))) {
            let found = crate::expand::set_def(v).and_then(|s| set_points(x, &s, 0));
            crate::expand::note_params(&x.params.keys().cloned().collect::<Vec<_>>());
            return match found {
                Some(points) if points.first().is_some_and(|p| p.len() >= 2) => Ok(Data { name, points }),
                _ => Err(format!("集合 {name} の点を並べられません（点が有限個の集合か、{} のような点の並びにしてください）", EXAMPLE.replace('P', &name))),
            };
        }
    }
    let items = match x.val(e)? {
        Val::S(Expr::List(items, ..)) => items,
        Val::S(Expr::Tuple(items)) if !items.is_empty() && items.iter().all(|i| matches!(i, Expr::Tuple(_))) => items,
        // 点 1 つ
        Val::S(e @ Expr::Tuple(_)) => vec![e],
        _ => return Err(format!("{name} は点の並びではありません（{EXAMPLE} のように、点を [ ] の中に並べてください）")),
    };
    if items.is_empty() {
        return Err(format!("{name} に点がありません"));
    }
    let single = items.iter().filter(|i| !matches!(i, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. })).count();
    if single != 0 && single != items.len() {
        return Err(format!("{name} に、点と数が混ざっています（どれも (0, 1) の形の点にしてください）"));
    }
    let mut points: Vec<Vec<f64>> = Vec::with_capacity(items.len());
    for (k, item) in items.iter().enumerate() {
        let at = |c: &Expr| value(x, c, &name, k + 1);
        points.push(match item {
            Expr::Tuple(cs) => cs.iter().map(at).collect::<Result<_, _>>()?,
            Expr::List(..) | Expr::Matrix { .. } => return Err(format!("{name} の {} 番目は点ではありません（(0, 1) の形にしてください）", k + 1)),
            c => vec![(k + 1) as f64, at(c)?],
        });
    }
    let d = points[0].len();
    if let Some(k) = points.iter().position(|p| p.len() != d) {
        return Err(format!("{name} の点の成分の数がそろっていません（1 番目は {d} 個、{} 番目は {} 個）", k + 1, points[k].len()));
    }
    Ok(Data { name, points })
}

/// 有限個の点の集合の点: 書き並べた集合・名前・番号で並べた集合 {(k, k²) | k ∈ {1, …, 5}}・整数の範囲 {(k, k²) | k ∈ ℤ, 0 ≤ k ≤ n}。
/// 有限個と分からなければ `None`
pub(super) fn set_points(x: &mut Expander, s: &SetE, depth: usize) -> Option<Vec<Vec<f64>>> {
    use crate::parser::Formula as F;
    if let Some(p) = crate::relation::enumerate(s, x.params) {
        return Some(p);
    }
    let (point, cond) = match s {
        SetE::Named(n) if depth < 8 => return set_points(x, &crate::expand::set_def(n)?, depth + 1),
        SetE::Builder { point, cond } => (point, cond),
        _ => return None,
    };
    fn split<'a>(f: &'a F, out: &mut Vec<&'a F>) {
        match f {
            F::And(v) => v.iter().for_each(|f| split(f, out)),
            f => out.push(f),
        }
    }
    let mut parts = Vec::new();
    split(cond, &mut parts);
    // 新しく打った行の形 P = {p | p ∈ {…}} は、中の集合
    if let [F::In(p, inner)] = parts.as_slice() {
        if p == point && depth < 8 {
            return set_points(x, inner, depth + 1);
        }
    }
    let ranges: Vec<(&String, &SetE)> = parts.iter().filter_map(|f| if let F::In(Expr::Var(n), s) = f { Some((n, s)) } else { None }).collect();
    let vars: Vec<String> = ranges.iter().map(|r| r.0.clone()).collect();
    if vars.is_empty() || (1..vars.len()).any(|k| vars[..k].contains(&vars[k])) {
        return None;
    }
    let values: Vec<Vec<f64>> = if ranges.iter().all(|r| matches!(r.1, SetE::Numbers('ℤ' | 'ℕ'))) {
        x.enumerate(&vars, cond).ok()?
    } else if parts.len() == vars.len() {
        // どれも有限集合を動く番号
        let lists = ranges.iter().map(|r| crate::relation::enumerate(r.1, x.params)).collect::<Option<Vec<_>>>()?;
        lists.iter().fold(vec![Vec::new()], |all, list| all.iter().flat_map(|a| list.iter().map(move |v| a.iter().chain(v).copied().collect::<Vec<f64>>())).collect())
    } else {
        return None;
    };
    if values.iter().any(|v| v.len() != vars.len()) {
        return None;
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let columns: Vec<Vec<f64>> = (0..vars.len()).map(|k| values.iter().map(|v| v[k]).collect()).collect();
    let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let items = match point {
        Expr::Tuple(items) => items.as_slice(),
        e => std::slice::from_ref(e),
    };
    let mut out = vec![Vec::with_capacity(items.len()); values.len()];
    let mut one = vec![0.0; values.len()];
    for e in items {
        let e = x.scalar(e).ok()?;
        Program::compile_with(&e, &names, x.params).ok()?.eval_batch_real(&inputs, &mut one);
        out.iter_mut().zip(&one).for_each(|(p, v)| p.push(*v));
    }
    out.iter().flatten().all(|v| v.is_finite()).then_some(out)
}

/// 点の成分の値（スライダーは使ったと数える）
pub(super) fn value(x: &Expander, c: &Expr, name: &str, k: usize) -> Result<f64, String> {
    match c {
        Expr::Num(v) if v.is_finite() => return Ok(*v),
        Expr::Neg(a) => {
            if let Expr::Num(v) = **a {
                if v.is_finite() {
                    return Ok(-v);
                }
            }
        }
        _ => {}
    }
    if matches!(c, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err(format!("{name} の {k} 番目の点の成分は、数にしてください"));
    }
    if let Some(v) = x.constant_value(c) {
        return if v.im.abs() <= 1e-12 * v.re.abs().max(1.0) { Ok(v.re) } else { Err(format!("{name} の {k} 番目の点の値が、実数になりません")) };
    }
    let mut vars = Vec::new();
    c.collect_vars(&mut vars);
    match vars.into_iter().find(|v| !x.params.contains_key(v)) {
        Some(v) if crate::expand::definable(&v) && !v.starts_with('#') => Err(format!("変数 '{v}' はここでは使えません（{name} の {k} 番目の点。スライダーの行を足すか、数にしてください）")),
        Some(v) => Err(format!("{name} の {k} 番目の点に、座標の文字{}は使えません（数かスライダーにしてください）", if v.starts_with('#') { "".into() } else { format!(" {v} ") })),
        None => Err(format!("{name} の {k} 番目の点の値がありません（0 での割り算など）")),
    }
}

/// 2 成分の点を、横の座標の小さい順にして、横・縦に分ける。同じ点は 1 つに数え、横が同じで縦が違えば誤り
fn sorted(d: &Data, what: &str) -> Result<(Vec<f64>, Vec<f64>), String> {
    if d.dims() != 2 {
        return Err(format!("{what} の点は (x, y) の 2 成分にしてください（{} は {} 成分です）", d.name, d.dims()));
    }
    let mut p: Vec<(f64, f64)> = d.points.iter().map(|p| (p[0], p[1])).collect();
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup();
    if let Some(w) = p.windows(2).find(|w| w[0].0 == w[1].0) {
        return Err(format!(
            "x = {} の点が 2 つあり、値が {} と {} で違います（関数は 1 つの x に 1 つの値なので、どちらかを消すか、x をずらしてください）",
            shown(w[0].0, 6),
            shown(w[0].1, 6),
            shown(w[1].1, 6)
        ));
    }
    Ok(p.into_iter().unzip())
}

/// 命令の引数: 点の並びと、入れる値（無ければ、関数として返すための仮引数）
fn given(x: &mut Expander, args: &[Expr], name: &str) -> Result<(Data, Option<Expr>), String> {
    match args {
        [p] => Ok((data(x, p)?, None)),
        [p, u] => {
            let u = x.scalar(u)?;
            if matches!(u, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
                return Err(format!("{name} の 2 つ目には、入れる値を 1 つだけ書いてください（{name}(P, x)）"));
            }
            Ok((data(x, p)?, Some(u)))
        }
        _ => Err(format!("{name} は {name}(P) の形で書いてください（P は点の並び。例: {EXAMPLE}）")),
    }
}

/// 値を入れたら式、入れなければ 1 変数の関数
fn finish(u: Option<Expr>, body: impl FnOnce(&Expr) -> Result<Expr, String>) -> Result<Val, String> {
    match u {
        Some(u) => body(&u).map(Val::S),
        None => body(&var(&arg_name(0))).map(|body| Val::Fn { arity: 1, body }),
    }
}

/// 点が多すぎて式にできないときの誤り（計算エンジンの式の大きさの限り。1 点に `each` 個の節）
fn too_big(n: usize, each: usize, u: &Expr, name: &str) -> Result<(), String> {
    if n.saturating_mul(each + 2 * u.node_count()) <= crate::expand::MAX_NODES {
        return Ok(());
    }
    Err(format!("点が {} 個では {name} の式が大きくなりすぎます（点を間引くか、fit(P, …) で決まった形の式を当てはめてください）", timing::count_text(n as f64)))
}

// ---------------------------------------------------------------------------
// 補間
// ---------------------------------------------------------------------------

/// `interp(P)`: すべての点を通る多項式
pub(crate) fn interp(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (d, u) = given(x, args, "interp")?;
    let (xs, ys) = sorted(&d, "interp")?;
    finish(u, |u| {
        too_big(xs.len(), 6 * (xs.len().max(2) as f64).log2().ceil() as usize, u, "interp")?;
        let w = weights(&xs);
        if !w.done() {
            return Ok(Expr::Num(f64::NAN));
        }
        let ends = [ys.iter().copied().fold(f64::INFINITY, f64::min), ys.iter().copied().fold(f64::NEG_INFINITY, f64::max)];
        // 点が 1 つ・どの点も同じ高さなら定数
        if ends[0] == ends[1] {
            return Ok(num(ys[0]));
        }
        let body = lagrange(&w, &ys, u, 0, xs.len(), false).0;
        // 点から離れて、丸めの誤差で値が決まらない所は値なしにする
        let (lo, hi) = w.reach(&ys);
        let mut margins = Vec::new();
        if lo.is_finite() {
            margins.push(minus(u, lo));
        }
        if hi.is_finite() {
            margins.push(bin(BinOp::Sub, num(hi), u.clone()));
        }
        if margins.is_empty() {
            return Ok(body);
        }
        let head = [Expr::Num(margins.len() as f64), Expr::Num(0.0)];
        Ok(Expr::Call(Func::Piece, head.into_iter().chain(margins).chain([body]).collect()))
    })
}

/// 補間の重み（点の数の 2 乗の計算なので、時間で区切って続きから進める）
fn weights(xs: &[f64]) -> Weights {
    let key = timing::digest(&[&"interp", &xs]);
    let w = match timing::resume::<Weights>(&key) {
        timing::Resumed::Done(w) | timing::Resumed::Paused(w) => w,
        timing::Resumed::Continue(w) => {
            let mut w = w.unwrap_or_else(|| Weights::new(xs));
            let job = timing::job();
            while !w.done() && (w.w.len() % 64 != 0 || w.w.is_empty() || !job.out_of_time()) {
                w.step();
            }
            w
        }
    };
    if !w.done() {
        timing::note_unfinished(&format!("補間の係数 {} / {} 個まで", timing::count_text(w.w.len() as f64), timing::count_text(xs.len() as f64)));
    }
    timing::save(&key, w.clone(), w.done());
    w
}

/// 点 a..b の分の $\sum_k w_k y_k \prod_{j \ne k} r(u - x_j)$ と $\prod_j r(u - x_j)$（後ろは `product` のときだけ使える）。
/// 半分ずつに分けて作るので、式の大きさは点の数 × log。割り算も、大きい係数どうしの引き算も無い（点の上では、その点の値そのもの）
fn lagrange(w: &Weights, ys: &[f64], u: &Expr, a: usize, b: usize, product: bool) -> (Expr, Expr) {
    if b - a == 1 {
        let l = if product {
            let l = minus(u, w.x[a]);
            if w.scale == 1.0 { l } else { bin(BinOp::Mul, num(w.scale), l) }
        } else {
            Expr::Num(1.0)
        };
        return (num(w.w[a] * ys[a]), l);
    }
    let m = a + (b - a) / 2;
    let ((pl, ll), (pr, lr)) = (lagrange(w, ys, u, a, m, true), lagrange(w, ys, u, m, b, true));
    let all = if product { bin(BinOp::Mul, ll.clone(), lr.clone()) } else { Expr::Num(1.0) };
    (bin(BinOp::Add, bin(BinOp::Mul, pl, lr), bin(BinOp::Mul, pr, ll)), all)
}

/// `spline(P)`: 自然な 3 次のスプライン（両端の外は、端の傾きのまま直線で延ばす）
pub(crate) fn spline(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (d, u) = given(x, args, "spline")?;
    let (xs, ys) = sorted(&d, "spline")?;
    if xs.len() < 2 {
        return Err(format!("spline には、違う点が 2 つ以上要ります（{} は {} つ）", d.name, xs.len()));
    }
    finish(u, |u| {
        too_big(xs.len(), 26, u, "spline")?;
        let c = natural(&xs, &ys);
        let n = xs.len();
        let last = c[n - 2];
        let h = xs[n - 1] - xs[n - 2];
        let slope = last[0] + h * (2.0 * last[1] + 3.0 * h * last[2]);
        // 0 番は左の外、1..n−1 番は区間、n 番は右の外（端の点から直線）
        let part = |k: usize| -> Expr {
            let (at, y, c) = match k {
                0 => (xs[0], ys[0], [c[0][0], 0.0, 0.0]),
                k if k == n => (xs[n - 1], ys[n - 1], [slope, 0.0, 0.0]),
                k => (xs[k - 1], ys[k - 1], c[k - 1]),
            };
            let s = minus(u, at);
            let mut out = if c[2] == 0.0 && c[1] == 0.0 { num(c[0]) } else { bin(BinOp::Add, num(c[1]), bin(BinOp::Mul, s.clone(), num(c[2]))) };
            if c[2] != 0.0 || c[1] != 0.0 {
                out = bin(BinOp::Add, num(c[0]), bin(BinOp::Mul, s.clone(), out));
            }
            bin(BinOp::Add, num(y), bin(BinOp::Mul, s, out))
        };
        Ok(choose(&xs, u, &part, 0, n + 1))
    })
}

/// 部分 a..b のどれか（部分 k と k + 1 の境目が `xs[k]`）を選ぶ場合分け。半分ずつに分ける
fn choose(xs: &[f64], u: &Expr, part: &dyn Fn(usize) -> Expr, a: usize, b: usize) -> Expr {
    if b - a == 1 {
        return part(a);
    }
    let m = a + (b - a) / 2;
    let margin = bin(BinOp::Sub, num(xs[m - 1]), u.clone());
    // u ≤ xs[m − 1] なら前の半分、それ以外は後ろの半分
    let (left, right) = (choose(xs, u, part, a, m), choose(xs, u, part, m, b));
    Expr::Call(Func::Piece, vec![Expr::Num(1.0), Expr::Num(0.0), margin, left, Expr::Num(0.0), Expr::Num(0.0), right])
}

/// `bezier(P)`: ベジエ曲線 $\sum_k \binom{n}{k} t^k (1-t)^{n-k} P_k$（$0 \le t \le 1$ の組）
pub(crate) fn bezier(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (d, u) = given(x, args, "bezier")?;
    if d.points.len() < 2 {
        return Err(format!("bezier には、制御点が 2 つ以上要ります（{} は {} つ）", d.name, d.points.len()));
    }
    if d.dims() > 3 {
        return Err(format!("bezier の制御点は、2 成分か 3 成分にしてください（{} は {} 成分です）", d.name, d.dims()));
    }
    finish(u, |u| {
        let n = d.points.len() - 1;
        too_big(n + 1, 16 * d.dims(), u, "bezier")?;
        // 係数 C(n, k) が倍精度の数に収まらない次数では、項を m 乗根にしてから m 乗する
        let m = n / 1000 + 1;
        let rest = bin(BinOp::Sub, Expr::Num(1.0), u.clone());
        let mut ln = 0.0f64; // ln C(n, k)
        let mut exact = 1.0f64;
        let mut terms = Vec::with_capacity(n + 1);
        for k in 0..=n {
            let c = if m == 1 { exact } else { (ln / m as f64).exp() };
            let mut t = num(c);
            for (base, e) in [(u, k), (&rest, n - k)] {
                if e > 0 {
                    let e = e as f64 / m as f64;
                    let p = if e == 1.0 { base.clone() } else { bin(BinOp::Pow, base.clone(), Expr::Num(e)) };
                    t = if t == Expr::Num(1.0) { p } else { bin(BinOp::Mul, t, p) };
                }
            }
            terms.push(if m == 1 { t } else { bin(BinOp::Pow, t, Expr::Num(m as f64)) });
            let step = (n - k) as f64 / (k + 1) as f64;
            if k < n {
                ln += step.ln();
                // 掛けてから割ると、C(n, k) が 2^53 までの間は整数のまま
                exact = if exact < 1e12 { exact * (n - k) as f64 / (k + 1) as f64 } else { exact * step };
            }
        }
        let sum = |c: usize| {
            let parts: Vec<Expr> = d.points.iter().zip(&terms).filter(|(p, _)| p[c] != 0.0).map(|(p, t)| bin(BinOp::Mul, num(p[c]), t.clone())).collect();
            balanced(&parts)
        };
        Ok(Expr::Tuple((0..d.dims()).map(sum).collect()))
    })
}

/// 項の和を、半分ずつに分けて作る（深さが項の数の log）
fn balanced(parts: &[Expr]) -> Expr {
    match parts {
        [] => Expr::Num(0.0),
        [p] => p.clone(),
        _ => {
            let (a, b) = parts.split_at(parts.len() / 2);
            bin(BinOp::Add, balanced(a), balanced(b))
        }
    }
}

// ---------------------------------------------------------------------------
// 当てはめ
// ---------------------------------------------------------------------------

/// 決める文字のある式と、点
struct Formula {
    /// 式の、入れる値の文字（`#0` か `x` など）
    inputs: Vec<String>,
    unknowns: Vec<String>,
    body: Expr,
    value: Program,
    /// 決める文字ごとの微分（式で微分できなければ `None`。差で求める）
    slopes: Vec<Option<Program>>,
    /// 決める文字のうち、ほかを止めれば 1 次で、いっしょに 1 回の最小二乗で決まるもの
    linear: Vec<usize>,
    /// 入れる値の列
    at: Vec<Vec<f64>>,
    want: Vec<f64>,
}

/// 当てはめた結果
#[derive(Debug, Clone)]
struct Fitted {
    data: Data,
    inputs: Vec<String>,
    unknowns: Vec<String>,
    values: Vec<f64>,
    /// 決まった値を入れた式
    body: Expr,
    /// 点ごとの、点の値 − 式の値
    residuals: Vec<f64>,
    /// 1 次でない式か
    searched: bool,
    /// 1 次でない式の値が 1 通りに決まらない（式の形に重なりがある）
    loose: bool,
    /// 歩数の上限まで動き続けた
    restless: bool,
}

/// 座標の名前（決める文字にしない）
const COORDS: [&str; 4] = ["x", "y", "z", "w"];

impl Formula {
    fn new(x: &mut Expander, d: &Data, e: &Expr) -> Result<Formula, String> {
        let count = d.dims() - 1;
        let body = match x.val(e).map_err(|e| inner_name(e, x.params))? {
            Val::S(b) => b,
            // 関数の名前だけ `fit(P, g)`
            Val::Fn { arity, body } if arity == count => {
                let names: Vec<Expr> = if count == 1 { vec![var("x")] } else { COORDS.iter().map(|c| var(c)).collect() };
                apply_body(&body, &names)
            }
            Val::Fn { arity, .. } => return Err(format!("当てはめる関数は引数が {arity} 個ですが、{} の点には {} 個要ります（点の最後の成分が値、ほかが引数です）", d.name, count)),
        };
        if matches!(body, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
            return Err("当てはめる式は、値が 1 つの数になる式にしてください（fit(P, ax + b) の形）".into());
        }
        let mut vars = Vec::new();
        body.collect_vars(&mut vars);
        if vars.iter().any(|v| v == crate::expand::PM_SIGN) {
            return Err("当てはめる式に ± は使えません".into());
        }
        let has = |v: &str| vars.iter().any(|w| w == v);
        let hashes = vars.iter().filter_map(|v| v.strip_prefix('#')?.parse::<usize>().ok()).max();
        let inputs: Vec<String> = match hashes {
            Some(_) => (0..count).map(arg_name).collect(),
            None if count == 1 => vec![["x", "y", "theta", "t"].into_iter().find(|v| has(v)).unwrap_or("x").into()],
            None => COORDS.iter().take(count).map(|c| c.to_string()).collect(),
        };
        let input_text = |n: usize| if n == 1 { "x".to_string() } else { COORDS[..n.min(4)].join(", ") };
        if hashes.is_some_and(|k| k >= count) || (count > 1 && hashes.is_none() && !COORDS[..count.min(4)].iter().any(|c| has(c))) || count > 4 {
            return Err(format!(
                "{} の点は {} 成分なので、当てはめる式の引数は {} 個です（最後の成分が値、ほかが引数。例: f({}) = fit(…)）",
                d.name,
                d.dims(),
                count,
                input_text(count)
            ));
        }
        let unknowns: Vec<String> = vars.iter().filter(|v| !inputs.contains(v) && !x.params.contains_key(*v)).cloned().collect();
        if let Some(c) = unknowns.iter().find(|v| COORDS.contains(&v.as_str()) || v.starts_with('#')) {
            let here = if c.starts_with('#') { "もう 1 つの引数".to_string() } else { c.clone() };
            return Err(format!(
                "当てはめる式に {here} は使えません（{} の点は {} 成分なので、入れる文字は {} だけです）",
                d.name,
                d.dims(),
                if inputs[0].starts_with('#') { "関数の引数".into() } else { inputs.join(", ") }
            ));
        }
        let names: Vec<&str> = inputs.iter().chain(&unknowns).map(String::as_str).collect();
        let compile = |e: &Expr| Program::compile_with(e, &names, x.params);
        let value = compile(&body)?;
        crate::expand::note_params(value.used_params());
        let diffs: Vec<Option<Expr>> = unknowns.iter().map(|u| diff(&body, u).ok()).collect();
        let mut linear: Vec<usize> = Vec::new();
        for (k, d) in diffs.iter().enumerate() {
            let Some(d) = d else { continue };
            let apart = |j: usize| !d.uses_var(&unknowns[j]) && diffs[j].as_ref().is_some_and(|o| !o.uses_var(&unknowns[k]));
            if !d.uses_var(&unknowns[k]) && linear.iter().all(|&j| apart(j)) {
                linear.push(k);
            }
        }
        let slopes = diffs.iter().map(|d| d.as_ref().and_then(|d| compile(d).ok())).collect();
        let at = (0..count).map(|k| d.column(k)).collect();
        Ok(Formula { inputs, unknowns, body, value, slopes, linear, at, want: d.column(count) })
    }

    /// 点を間引いたもの（初めの値を選ぶとき）
    fn thinned(&self) -> Formula {
        let every = self.want.len().div_ceil(GLANCE).max(1);
        let thin = |v: &[f64]| v.iter().copied().step_by(every).collect::<Vec<_>>();
        Formula {
            inputs: self.inputs.clone(),
            unknowns: self.unknowns.clone(),
            body: self.body.clone(),
            value: self.value.clone(),
            slopes: self.slopes.clone(),
            linear: self.linear.clone(),
            at: self.at.iter().map(|c| thin(c)).collect(),
            want: thin(&self.want),
        }
    }

    fn eval(&self, p: &Program, c: &[f64]) -> Vec<f64> {
        let n = self.want.len();
        let fixed: Vec<Vec<f64>> = c.iter().map(|v| vec![*v; n]).collect();
        let cols: Vec<&[f64]> = self.at.iter().chain(&fixed).map(Vec::as_slice).collect();
        let mut out = vec![f64::NAN; n];
        p.eval_batch_real(&cols, &mut out);
        out
    }

    fn slope(&self, k: usize, c: &[f64]) -> Vec<f64> {
        let mut out = match &self.slopes[k] {
            Some(p) => self.eval(p, c),
            None => {
                let h = 1e-6 * c[k].abs().max(1.0);
                let side = |s: f64| {
                    let mut c = c.to_vec();
                    c[k] += s * h;
                    self.eval(&self.value, &c)
                };
                side(1.0).iter().zip(side(-1.0)).map(|(a, b)| (a - b) / (2.0 * h)).collect()
            }
        };
        // 折れ目の上の点では、傾きを 0 とみなす（1 歩の向きが少し変わるだけ）
        out.iter_mut().filter(|v| !v.is_finite()).for_each(|v| *v = 0.0);
        out
    }

    /// 1 次の文字だけを、残りの値を止めて決める
    fn settle(&self, c: &mut [f64]) -> Option<Solved> {
        self.linear.iter().for_each(|&k| c[k] = 0.0);
        let base = self.eval(&self.value, c);
        if base.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let cols: Vec<Vec<f64>> = self.linear.iter().map(|&k| self.slope(k, c)).collect();
        let rest: Vec<f64> = self.want.iter().zip(&base).map(|(w, b)| w - b).collect();
        let solved = lsq::linear(&cols, &rest);
        if let Solved::One(v) = &solved {
            // 式の値への効きが丸めの大きさしか無い値は 0（原点を通る直線の切片が 1.2×10^−15 と出ないように）
            let top = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            let small = 1e-14 * top(&rest);
            self.linear.iter().zip(v).zip(&cols).for_each(|((&k, v), col)| c[k] = if v.abs() * top(col) <= small { 0.0 } else { *v });
        }
        Some(solved)
    }
}

impl Model for Formula {
    fn residual(&self, c: &[f64]) -> Option<Vec<f64>> {
        let mut r = self.eval(&self.value, c);
        r.iter_mut().zip(&self.want).for_each(|(v, w)| *v -= w);
        r.iter().all(|v| v.is_finite()).then_some(r)
    }

    fn slopes(&self, c: &[f64]) -> Option<Vec<Vec<f64>>> {
        Some((0..c.len()).map(|k| self.slope(k, c)).collect())
    }
}

/// 展開の途中の「変数 'a' はここでは使えません」は、当てはめで決める文字を先に数にしようとした所。スライダーを足すボタンが出ない文にする
fn inner_name(e: String, params: &Params) -> String {
    match e.strip_prefix("変数 '").and_then(|r| r.split_once('\'')) {
        Some((v, _)) if !params.contains_key(v) => {
            format!("当てはめる式の中に、値が決まる前の {} を使えない所があります（Σ の端・積分・極限の中など。そこを使わない形に書き直してください）", if v.starts_with('#') { "引数".into() } else { name_text(v) })
        }
        _ => e,
    }
}

fn no_value(f: &Formula, c: &[f64], d: &Data) -> String {
    let out = f.eval(&f.value, c);
    match out.iter().position(|v| !v.is_finite()) {
        Some(k) => format!("{} の {} 番目の点（{}）で、当てはめる式の値がありません（0 での割り算・負の数の対数など）", d.name, k + 1, point_text(&d.points[k])),
        None => "当てはめの計算が進みません".into(),
    }
}

fn point_text(p: &[f64]) -> String {
    format!("({})", p.iter().map(|v| shown(*v, 5)).collect::<Vec<_>>().join(", "))
}

/// 1 次でない当てはめの探し方の途中
#[derive(Clone)]
struct Search {
    /// 次に見る初めの値の番号
    next: u64,
    /// 見た中で良かった初めの値（ずれの 2 乗の和, 決める数）。良い順
    best: Vec<(f64, Vec<f64>)>,
    runs: Vec<Descent>,
}

/// 初めの値を散らばせる底（素数）
const PRIMES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// `k` 番目の初めの値（1 次でない文字だけ。残りは 0）。大きさは、1・点の広がり・その逆数の 1/100〜100 倍か、点の並ぶ範囲の中
fn guess(f: &Formula, free: &[usize], k: u64) -> Vec<f64> {
    let span = |c: &[f64]| c.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    let mut c = vec![0.0; f.unknowns.len()];
    for (j, &u) in free.iter().enumerate() {
        let (lo, hi) = span(&f.at[j % f.at.len()]);
        let wide = if hi > lo { hi - lo } else { 1.0 };
        // 文字が多いときは、番号をずらして同じ底を使い回す
        let turn = k + 7919 * (j / (PRIMES.len() / 2)) as u64;
        let (a, b) = (lsq::halton(turn, PRIMES[(2 * j) % PRIMES.len()]), lsq::halton(turn, PRIMES[(2 * j + 1) % PRIMES.len()]));
        let sized = |s: f64, a: f64| {
            let (sign, a) = if a < 0.5 { (1.0, 2.0 * a) } else { (-1.0, 2.0 * a - 1.0) };
            sign * s * 10f64.powf(4.0 * a - 2.0)
        };
        c[u] = match (4.0 * b) as usize {
            0 => sized(1.0, a),
            1 => sized(1.0 / wide, a),
            2 => sized(wide, a),
            _ => lo + a * wide,
        };
    }
    c
}

/// 1 次でない当てはめ: 散らばった初めの値をたくさん見て、良かった 8 通りから減衰つきのガウス・ニュートンで進める。
/// 時間が来たら途中の状態を覚えて返す（その時までのいちばん良いもの）
fn search(f: &Formula, params: &Params) -> Search {
    let free: Vec<usize> = (0..f.unknowns.len()).filter(|k| !f.linear.contains(k)).collect();
    let total = 256u64 << free.len().min(4);
    let used: Vec<_> = f.value.used_params().iter().map(|p| (p, params.get(p))).collect();
    let key = timing::digest(&[&"fit", &f.body, &f.inputs, &f.at, &f.want, &used]);
    let mut s = match timing::resume::<Search>(&key) {
        timing::Resumed::Done(s) => {
            timing::save(&key, s.clone(), true);
            return s;
        }
        timing::Resumed::Paused(s) => {
            timing::note_unfinished(&progress(&s, total));
            timing::save(&key, s.clone(), false);
            return s;
        }
        timing::Resumed::Continue(s) => s.unwrap_or(Search { next: 0, best: Vec::new(), runs: Vec::new() }),
    };
    let job = timing::job();
    let done = run(f, &free, total, &mut s, &job);
    if !done {
        timing::note_unfinished(&progress(&s, total));
    }
    timing::save(&key, s.clone(), done);
    s
}

fn progress(s: &Search, total: u64) -> String {
    if s.next < total {
        format!("当てはめの初めの値 {} / {total} 通りまで", s.next)
    } else {
        format!("当てはめ {} / {STARTS} 通りまで", s.runs.iter().filter(|r| finished(r)).count())
    }
}

fn finished(r: &Descent) -> bool {
    r.done || r.steps >= STEPS
}

fn run(f: &Formula, free: &[usize], total: u64, s: &mut Search, job: &timing::Job) -> bool {
    if s.next < total {
        let few = f.thinned();
        while s.next < total {
            let mut c = guess(&few, free, s.next + 1);
            s.next += 1;
            if matches!(few.settle(&mut c), Some(Solved::One(_))) {
                let cost = few.residual(&c).map_or(f64::INFINITY, |r| lsq::square_sum(&r));
                let at = s.best.partition_point(|b| b.0 <= cost);
                if cost.is_finite() && at < STARTS {
                    s.best.insert(at, (cost, c));
                    s.best.truncate(STARTS);
                }
            }
            if s.next % 16 == 0 && !s.best.is_empty() && job.out_of_time() {
                return s.next >= total && s.runs.len() == s.best.len() && s.runs.iter().all(finished);
            }
        }
    }
    if s.runs.is_empty() {
        s.runs = s.best.iter().filter_map(|(_, c)| Descent::new(f, c.clone())).collect();
    }
    // 8 通りを 1 歩ずつ順に進める（途中で返しても、どれも同じだけ進んでいる）
    while let Some(r) = s.runs.iter_mut().filter(|r| !finished(r)).min_by_key(|r| r.steps) {
        r.step(f);
        if job.out_of_time() {
            return s.runs.iter().all(finished);
        }
    }
    true
}

/// 探した中で、いちばん良いもの。良さが丸めの違いだけなら、数の小さいもの（sin の位相の 2π の違いなど）。最後まで進んだかも返す
fn chosen(s: &Search, want: &[f64]) -> Option<(Vec<f64>, bool)> {
    let floor = 1e-22 * lsq::square_sum(want);
    let runs: Vec<&Descent> = s.runs.iter().filter(|r| r.cost.is_finite()).collect();
    let Some(top) = runs.iter().map(|r| r.cost).min_by(f64::total_cmp) else { return s.best.first().map(|b| (b.1.clone(), true)) };
    let size = |c: &[f64]| c.iter().map(|v| v.abs()).sum::<f64>();
    let same = |r: &&&Descent| r.cost <= top * (1.0 + 1e-9) + floor;
    let r = runs.iter().filter(same).min_by(|a, b| {
        let (sa, sb) = (size(&a.c), size(&b.c));
        // 大きさも同じ（符号だけの違い）なら、正の数が多いほう
        if (sa - sb).abs() <= 1e-6 * sa.max(sb) { b.c.iter().sum::<f64>().total_cmp(&a.c.iter().sum()) } else { sa.total_cmp(&sb) }
    })?;
    Some((r.c.clone(), r.done))
}

/// 式 `e` を点に当てはめる
fn fitted(x: &mut Expander, d: Data, e: &Expr) -> Result<Fitted, String> {
    if d.dims() < 2 {
        return Err(format!("{} の点は (x, y) のように 2 成分以上にしてください", d.name));
    }
    let f = Formula::new(x, &d, e)?;
    let mut c = vec![0.0; f.unknowns.len()];
    let searched = f.linear.len() < c.len();
    let (mut loose, mut restless) = (false, false);
    if searched {
        let s = search(&f, x.params);
        let Some((found, done)) = chosen(&s, &f.want) else {
            return Err(format!(
                "当てはめを始められる値が見つかりません（{} のすべての点で、式の値がある {} がありません。式を見直すか、どれかの文字をスライダーにして、目安の値に固定してください）",
                d.name,
                joined(&f.unknowns)
            ));
        };
        (c, restless) = (found, !done);
        let cols = f.slopes(&c).unwrap_or_default();
        loose = matches!(lsq::linear(&cols, &f.want), Solved::Many(_));
    } else if !c.is_empty() {
        match f.settle(&mut c) {
            None => return Err(no_value(&f, &c, &d)),
            Some(Solved::One(_)) => {}
            Some(Solved::Many(_)) => return Err(undecided(&f, &d)),
        }
    }
    let Some(r) = f.residual(&c) else { return Err(no_value(&f, &c, &d)) };
    let body = f.body.substitute(&|v: &str| f.unknowns.iter().position(|u| u == v).map(|k| num(c[k])));
    Ok(Fitted { data: d, inputs: f.inputs, unknowns: f.unknowns, values: c, body, residuals: r.iter().map(|v| -v).collect(), searched, loose, restless })
}

/// 1 次の文字が 1 通りに決まらないときの誤り
fn undecided(f: &Formula, d: &Data) -> String {
    let mut places: Vec<Vec<u64>> = (0..f.want.len()).map(|k| f.at.iter().map(|c| c[k].to_bits()).collect()).collect();
    places.sort_unstable();
    places.dedup();
    let (names, n) = (joined(&f.unknowns), f.unknowns.len());
    if places.len() < n {
        let which = if f.at.len() == 1 { "x の違う点" } else { "場所の違う点" };
        format!("点が足りません: {names} の {n} 個を決めるには、{which}が {n} つ以上要ります（{} には {} つ）", d.name, places.len())
    } else {
        // 年の 5 次式のように、x が広がりに比べて遠いと、列どうしが丸めの中で同じになる
        let far = f.at.iter().any(|c| {
            let (lo, hi) = c.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
            lo.abs().max(hi.abs()) > 20.0 * (hi - lo)
        });
        let hint = if far { "x が 0 から遠いので、x − 2000 のように、点の近くの数を引いた式にしてみてください" } else { "同じ働きの文字を 1 つにまとめるか、どれかをスライダーにして値を決めてください" };
        format!("{names} が 1 通りに決まりません（この点では、違う値でも同じ式になります。{hint}）")
    }
}

/// 命令の引数の数を見て、点・式・入れる値に分ける
fn fit_args<'a>(args: &'a [Expr]) -> Result<(&'a Expr, &'a Expr, &'a [Expr]), String> {
    match args {
        [p, e, at @ ..] => Ok((p, e, at)),
        _ => Err("当てはめは fit(P, ax + b) の形で書いてください（P は点の並び、2 つ目は決めたい文字のある式）".into()),
    }
}

/// `fit(P, ax + b)`: 右の式の、スライダーでも定義でもない文字を決めた式。`fit(P, ax + b, 3)` は、x = 3 での値
pub(crate) fn fit(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (p, e, at) = fit_args(args)?;
    let d = data(x, p)?;
    let f = fitted(x, d, e)?;
    if at.is_empty() {
        return Ok(Val::S(f.body));
    }
    let mut values = at.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    if let [Expr::Tuple(items)] = values.as_slice() {
        values = items.clone();
    }
    if values.len() != f.inputs.len() {
        return Err(format!("fit で入れる値は {} 個です（{} 個あります）", f.inputs.len(), values.len()));
    }
    Ok(Val::S(f.body.substitute(&|v: &str| f.inputs.iter().position(|i| i == v).map(|k| values[k].clone()))))
}

// ---------------------------------------------------------------------------
// 行に重ねる絵
// ---------------------------------------------------------------------------

/// 命令のある行（残差の線・値・注）と、点の並び・数の並びの定義の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(s) = fit_claims::row(row) {
        return Ok(s);
    }
    if mentions(row.source) {
        return command_row(row);
    }
    if let Some(text) = one_point(row.source) {
        return Ok(Shaped::Rewrite(text));
    }
    if let Some(r) = plane::named_row(row) {
        return r;
    }
    // 並びの定義の行 `P=[(0,1),…]`・`L=[1,2,4]`
    let Some((left, right)) = row.source.split_once('=') else { return Ok(Shaped::No) };
    let right = right.trim();
    if !right.starts_with('[') || !right.ends_with(']') {
        return Ok(Shaped::No);
    }
    let name = unwritten(left);
    let defs = current_defs();
    let Some(Def::Value(Expr::List(items, ..))) = defs.get(&name) else { return Ok(Shaped::No) };
    if items.iter().any(|i| matches!(i, Expr::Tuple(_))) {
        let at = row.source.chars().count() - right.chars().count();
        let mut s = Scene::default();
        if row.draw {
            s.handles = handles(row, &Arg { text: right.into(), at });
            if let Some(d) = Data::of_points(&defs, &name, row).filter(|_| row.settings.on("pointline", false)) {
                chained(row, &d, &mut s);
            }
        }
        return Ok(if s.handles.is_empty() { Shaped::No } else { Shaped::Over(s) });
    }
    // 点の名前を並べた L=[A,B,…]（文書 33 の残りの組 2）
    if let Some(points) = Data::of_points(&defs, &name, row) {
        return Ok(points_row(row, &name, &points));
    }
    if !crate::expand::is_number_list(&defs, &name, row.params) {
        return Ok(Shaped::No);
    }
    let mut x = Expander::new(&defs, row.params);
    let Val::S(Expr::List(items, ..)) = x.val(&var(&name))? else { return Ok(Shaped::No) };
    let shown_name = name_text(&name);
    if let Some(points) = complex_points(&x, &items) {
        return Ok(complex_row(row, &name, points));
    }
    let values = items.iter().enumerate().map(|(k, c)| value(&x, c, &shown_name, k + 1)).collect::<Result<Vec<_>, _>>();
    let values = values.map_err(|e| e.replace("番目の点", "番目の数"))?;
    let kind = format!("数の並び（{} 個）", values.len());
    crate::expand::mark_def_line(&name, Some(kind.clone()));
    let mut s = Scene::new(kind);
    s.note(format!("{shown_name}_1 = {} のように、番号で使えます", values.first().map_or("…".into(), |v| shown(*v, 6))));
    Ok(Shaped::Scene(s))
}

/// 実数でない数の入った並び C = [0, 1, 1 + i] の、複素平面の点（全部実数なら None）
fn complex_points(x: &Expander, items: &[Expr]) -> Option<Vec<Vec<f64>>> {
    let values: Vec<_> = items.iter().map(|e| x.constant_value(e)).collect::<Option<_>>()?;
    if values.iter().all(|v| v.im == 0.0) {
        return None;
    }
    let mut used = Vec::new();
    items.iter().for_each(|i| i.collect_vars(&mut used));
    used.retain(|v| x.params.contains_key(v));
    crate::expand::note_params(&used);
    Some(values.iter().map(|v| vec![v.re, v.im]).collect())
}

/// 複素数の並びの行の絵: 点と、書いた順に結ぶ折れ線（経路 $\int_C f(z)\,dz$ の C として使える）
fn complex_row(row: &Row, name: &str, points: Vec<Vec<f64>>) -> Shaped {
    let kind = format!("複素数の並び（{} 個）", points.len());
    crate::expand::mark_def_line(name, Some(kind.clone()));
    let mut s = Scene::new(kind);
    let shown_name = name_text(name);
    if row.draw {
        let d = Data { name: shown_name.clone(), points };
        chained(row, &d, &mut s);
        s.point(Layer::new(Role::Main, &d.points.iter().map(|p| row.place(p)).collect::<Vec<_>>()).named(&d.name));
    }
    s.note("x 軸が実部、y 軸が虚部");
    s.note(format!("書いた順に結ぶ折れ線の経路として、∫_{shown_name} f(z) dz に使えます"));
    Shaped::Scene(s)
}

/// 点の並びの点を、書いた順に結ぶ線（⚙「点を順に線で結ぶ」）
fn chained(row: &Row, d: &Data, s: &mut Scene) {
    s.line(Layer::new(Role::Aux, &d.points.iter().map(|p| row.place(p)).collect::<Vec<_>>()).named("点を順に結ぶ線"));
}

/// 点の名前を並べた定義の行の絵（点はその名前の行が描くので、線だけ）
fn points_row(row: &Row, name: &str, d: &Data) -> Shaped {
    let kind = format!("点の並び（{} 個）", d.points.len());
    crate::expand::mark_def_line(name, Some(kind.clone()));
    let mut s = Scene::new(kind);
    if row.draw && row.settings.on("pointline", false) {
        chained(row, d, &mut s);
    }
    let first = d.points.first().map(|p| p.iter().map(|v| shown(*v, 6)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
    s.note(format!("{}_1 = ({first}) のように、番号で使えます", name_text(name)));
    Shaped::Scene(s)
}

/// 式の中の命令を、外から順に集める
fn commands(e: &Expr, out: &mut Vec<(String, Vec<Expr>)>) {
    let found = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|n| {
        if let Expr::Op { op, args } = n {
            if NAMES.contains(&op.as_str()) {
                found.borrow_mut().push((op.clone(), args.clone()));
            }
        }
        None
    });
    out.extend(found.into_inner());
}

/// 命令のある行。式そのものは今までの道が描く
fn command_row(row: &Row) -> Result<Shaped, String> {
    let defs = current_defs();
    let own: Vec<&str> = NAMES.into_iter().filter(|n| defs.get(n).is_some() || row.params.contains_key(*n)).collect();
    let filled = with_argument(row.source, &own);
    let text = filled.as_deref().unwrap_or(row.source);
    // 曲線の媒介変数の範囲は、ベジエの 0 ≤ t ≤ 1
    let names = crate::expand::names();
    let Ok(chains) = crate::parser::parse_system_with(text, &names) else { return Ok(rewritten(filled)) };
    // 定義の行の仮引数は、内部の名前にしてから見る（f(t) = fit(P, at + b) の t）
    let formal: Vec<String> = crate::parser::definition_head(text).map(|h| h.1).unwrap_or_default();
    let plain = |e: &Expr| e.substitute(&|v: &str| formal.iter().position(|a| a == v).map(|k| var(&arg_name(k))));
    let mut found = Vec::new();
    chains.iter().flat_map(|c| &c.exprs).for_each(|e| commands(&plain(e), &mut found));
    let curve = |a: &Expr| matches!(a, Expr::Var(v) if v == "t" || v == &arg_name(0));
    if found.iter().any(|(op, args)| op == "bezier" && args.get(1).is_some_and(curve)) {
        crate::expand::set_param_range("t", 0.0, 1.0);
    }
    // 行の全体（= の右）が命令 1 つか
    let whole = match chains.as_slice() {
        [c] => c.exprs.last().map(plain).filter(|e| matches!(e, Expr::Op { op, args } if found.first().is_some_and(|f| f.0 == *op && f.1 == *args))),
        _ => None,
    };
    let left = match chains.as_slice() {
        [c] if c.exprs.len() == 2 => Some(&c.exprs[0]),
        _ => None,
    };
    // 利用者の同じ名前の関数・スライダーだけの行
    if found.is_empty() || !own.is_empty() && found.iter().all(|f| own.contains(&f.0.as_str())) {
        return Ok(rewritten(filled));
    }
    let mut x = Expander::new(&defs, row.params);
    let mut s = Scene::default();
    for (op, args) in &found {
        let main = whole.is_some() && found.len() == 1;
        match op.as_str() {
            "fit" => fit_notes(row, &mut x, &mut s, args, left.filter(|_| main), main, &formal)?,
            _ => point_notes(row, &mut x, &mut s, op, args, main)?,
        }
    }
    if !row.draw {
        return Ok(rewritten(filled));
    }
    if found.len() == 1 && whole.is_some() {
        s.handles.extend(inline_points(row.source).map(|a| handles(row, &a)).unwrap_or_default());
    }
    match filled {
        // 仮引数のある定義の行は、補った文が定義の表に入っているので、もとの文のまま今までの道へ渡せる
        Some(_) if crate::parser::definition_head(row.source).is_none() => {
            s.notes.iter().for_each(|n| crate::expand::add_note(n));
            Ok(rewritten(filled))
        }
        _ => Ok(Shaped::Over(s)),
    }
}

/// 使った点（点の並びの定義の行 `P = […]` は何も描かないので、使う行が見せる）
fn dots(row: &Row, s: &mut Scene, d: &Data) {
    if row.settings.on("points", true) {
        s.point(Layer::new(Role::Aux, &d.points.iter().map(|p| row.place(p)).collect::<Vec<_>>()).named(&d.name));
    }
}

fn rewritten(filled: Option<String>) -> Shaped {
    filled.map_or(Shaped::No, Shaped::Rewrite)
}

/// 当てはめの注・残差の線・小さなグラフ・ボタン
fn fit_notes(row: &Row, x: &mut Expander, s: &mut Scene, args: &[Expr], left: Option<&Expr>, main: bool, formal: &[String]) -> Result<(), String> {
    let (p, e, at) = fit_args(args)?;
    let d = data(x, p)?;
    let f = fitted(x, d, e)?;
    if !formal.is_empty() && !f.inputs[0].starts_with('#') && at.is_empty() && f.body.uses_var(&f.inputs[0]) {
        return Err(format!("左の引数は {} ですが、当てはめる式は {} の式です（どちらかの文字にそろえてください）", formal.join(", "), f.inputs[0]));
    }
    if !row.draw {
        return Ok(());
    }
    if f.unknowns.is_empty() {
        s.note("決める文字はありません（どの文字もスライダーか定義の値です。スライダーの行を消すと、その文字を決めます）");
    } else {
        s.note(f.unknowns.iter().zip(&f.values).map(|(n, v)| format!("{} = {}", name_text(n), shown(*v, 6))).collect::<Vec<_>>().join("、"));
    }
    s.note(size_text(&f));
    let exact = {
        let top = f.data.points.iter().fold(0.0f64, |m, p| m.max(p[p.len() - 1].abs()));
        f.residuals.iter().all(|r| r.abs() <= 1e-9 * top)
    };
    if f.restless {
        s.note("値がまだ動いています（この点に合う有限の値が無いか、式の形が合っていないようです）");
    } else if f.loose {
        s.note("この式では、違う値でも同じ曲線になります（出した値は、その 1 つです）");
    } else if f.searched && !exact {
        s.note(format!("いろいろな初めの値から探して、一番良かったものです（ほかにもっと良い値があるかもしれません。どれかの文字をスライダーにすると、その値に固定して残りを決めます）"));
    }
    if f.data.dims() == 3 {
        s.note(format!("{} の 3 つ目の成分を、1 つ目と 2 つ目から決める式です", f.data.name));
    }
    if !main {
        return Ok(());
    }
    if !f.unknowns.is_empty() {
        let rows = f.unknowns.iter().zip(&f.values).map(|(n, v)| format!("{}={}", name_latex(n), written_number(*v))).collect();
        s.actions.push(Action { label: "決まった値をスライダーにする".into(), what: Act::AddRows(rows) });
    }
    // 補った引数 fit(P, g, x) は、省いたのと同じ
    let own = |k: usize, a: &Expr| matches!(a, Expr::Var(v) if *v == f.inputs[k] || *v == arg_name(k));
    let as_is = at.is_empty() || (at.len() == f.inputs.len() && at.iter().enumerate().all(|(k, a)| own(k, a)));
    // 残差の線: y = f(x)・f(x) = …・z = f(x, y)。x = …・r = … のように向きの違う行には引かない
    let upright = as_is
        && match left {
            None => f.inputs[0] == "x",
            Some(Expr::Var(v)) => (v == "y" && f.inputs == ["x"]) || (v == "z" && f.inputs.len() == 2),
            Some(Expr::Apply { .. }) => true,
            _ => false,
        };
    if upright {
        dots(row, s, &f.data);
    }
    if upright && row.settings.on("residual", true) {
        let line: Vec<P3> = f
            .data
            .points
            .iter()
            .zip(&f.residuals)
            .flat_map(|(p, r)| {
                let mut q = p.clone();
                *q.last_mut().unwrap_or(&mut 0.0) -= r;
                [row.place(p), row.place(&q), BREAK]
            })
            .collect();
        s.line(Layer::new(Role::Aux, &line).named("ずれ"));
    }
    if f.data.dims() == 2 && f.data.points.len() > 1 && row.settings.on("graph", true) {
        let mut pairs: Vec<(f64, f64)> = f.data.points.iter().map(|p| p[0]).zip(f.residuals.iter().copied()).collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (xs, ys) = pairs.into_iter().unzip();
        s.graphs.push(MiniSeries { title: "ずれ（点 − 式）".into(), xs, series: vec![Series { name: "ずれ".into(), ys }], ..Default::default() });
    }
    Ok(())
}

/// ずれの大きさの文
fn size_text(f: &Fitted) -> String {
    let n = f.residuals.len() as f64;
    let rms = (lsq::square_sum(&f.residuals) / n).sqrt();
    let (k, top) = f.residuals.iter().enumerate().fold((0, 0.0f64), |m, (k, r)| if r.abs() > m.1 { (k, r.abs()) } else { m });
    let ys: Vec<f64> = f.data.points.iter().map(|p| p[p.len() - 1]).collect();
    let scale = ys.iter().fold(0.0f64, |m, y| m.max(y.abs()));
    if top <= 1e-9 * scale {
        return "ずれ: どの点も式の上にあります".into();
    }
    let mean = ys.iter().sum::<f64>() / n;
    let spread: f64 = ys.iter().map(|y| (y - mean) * (y - mean)).sum();
    let r2 = if spread > 0.0 { format!("、決定係数 R² = {}", shown(1.0 - rms * rms * n / spread, 4)) } else { String::new() };
    format!("ずれの大きさ（2 乗の平均の平方根）{}、ずれの最大値 {}（{}）{r2}", shown(rms, 4), shown(top, 4), point_text(&f.data.points[k]))
}

/// 補間・ベジエの注と、制御点を結ぶ線
fn point_notes(row: &Row, x: &mut Expander, s: &mut Scene, op: &str, args: &[Expr], main: bool) -> Result<(), String> {
    let Some(p) = args.first() else { return Ok(()) };
    if !row.draw {
        return Ok(());
    }
    let d = data(x, p)?;
    if main && (2..=3).contains(&d.dims()) {
        dots(row, s, &d);
    }
    match op {
        "interp" => {
            let (xs, ys) = sorted(&d, "interp")?;
            s.note(match xs.len() {
                1 => "点が 1 つなので、定数です".into(),
                2 => "2 つの点を通る直線".to_string(),
                n => format!("{n} 個の点をすべて通る、{} 次以下の多項式", n - 1),
            });
            let top = ys.iter().fold(0.0f64, |m, y| m.max(y.abs()));
            let w = weights(&xs);
            if xs.len() > 2 && w.done() && top > 0.0 {
                let (a, b) = (xs[0], xs[xs.len() - 1]);
                let errors = (0..200).map(|k| w.value(&ys, a + (b - a) * (k as f64 + 0.5) / 200.0).1);
                // max は NaN を捨てるので、値の無い所は ∞ と数える
                let error = errors.fold(0.0f64, |m, e| if e.is_nan() { f64::INFINITY } else { m.max(e) });
                if !error.is_finite() {
                    s.note("点が多く、端の近くの値が倍精度の数に収まりません（spline か fit が向いています）");
                } else if error > 1e-9 * top {
                    s.note(format!("次数が高いので、端の近くの値に ±{} ほどの丸めの誤差が入ります（spline ならこの誤差は出ません）", shown(error, 2)));
                }
                let (lo, hi) = w.reach(&ys);
                let sides: Vec<String> = [(lo, "<"), (hi, ">")].iter().filter(|s| s.0.is_finite()).map(|(v, s)| format!("x {s} {}", shown(*v, 3))).collect();
                if !sides.is_empty() {
                    s.note(format!("点から離れた {} は、丸めの誤差で値が決まらないので描きません", sides.join("・")));
                }
            }
        }
        "spline" => {
            sorted(&d, "spline")?;
            s.note(format!("{} 個の点を通る、区間ごとの 3 次式（つなぎ目で傾きと曲がりがそろう。端の点の外は直線）", d.points.len()));
        }
        _ => {
            s.note(format!("制御点 {} 個、{} 次のベジエ曲線（0 ≤ t ≤ 1。両端の点だけを通ります）", d.points.len(), d.points.len().saturating_sub(1)));
            if main && d.dims() <= 3 && row.settings.on("polygon", true) {
                s.line(Layer::new(Role::Aux, &d.points.iter().map(|p| row.place(p)).collect::<Vec<_>>()).named("制御点を結ぶ線"));
            }
        }
    }
    Ok(())
}

/// 命令の中に直に書いた並び `fit([(0,1),…], …)` の文と位置
fn inline_points(source: &str) -> Option<Arg> {
    let chars: Vec<char> = source.chars().collect();
    let f = (0..chars.len()).find_map(|at| command_at(&chars, at))?;
    let inner: String = chars[f.open + 1..f.close].iter().collect();
    let first = split_args(&inner)?.into_iter().next()?;
    first.text.starts_with('[').then(|| Arg { at: first.at + f.open + 1, ..first })
}

/// 並び `[(0,1),(a,2),…]` の、つかめる点。数で書いた成分はその数に、スライダー 1 つの成分はそのスライダーに書き戻す
fn handles(row: &Row, list: &Arg) -> Vec<InputPoint> {
    let inner = list.text.strip_prefix('[').and_then(|t| t.strip_suffix(']')).and_then(split_args).unwrap_or_default();
    if inner.len() > HANDLES {
        return Vec::new();
    }
    let numbers = row.numbers_in();
    let mut out = Vec::new();
    for p in inner {
        let Some(parts) = p.text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(split_args) else { continue };
        if !(2..=3).contains(&parts.len()) {
            continue;
        }
        let mut at = [0.0; 3];
        let mut write = [Write::None, Write::None, Write::None];
        for (k, part) in parts.iter().enumerate() {
            let (sign, word) = match part.text.strip_prefix(['-', '−']) {
                Some(w) => (-1.0, w.trim()),
                None => (1.0, part.text.as_str()),
            };
            let from = list.at + 1 + p.at + 1 + part.at;
            if let Ok(v) = word.parse::<f64>() {
                let i = numbers.partition_point(|n| n.1 < from);
                at[k] = sign * v;
                write[k] = if numbers.get(i).is_some_and(|n| n.1 < from + part.text.chars().count()) { Write::Number(i) } else { Write::None };
            } else if let Some(v) = row.params.get(&unwritten(word)).filter(|_| sign > 0.0) {
                at[k] = v.re;
                write[k] = Write::Param(unwritten(word));
            } else if let Ok(v) = row.number(&part.text, "点の成分") {
                at[k] = v;
            } else {
                write = [Write::None, Write::None, Write::None];
                break;
            }
        }
        if write.iter().any(|w| *w != Write::None) {
            out.push(InputPoint { at: row.place(&at), write, within: None });
        }
    }
    out
}

/// `hull(P)`: 凸包（[`plane`]）
pub fn hull(row: &Row) -> Result<Shaped, String> {
    plane::hull(row)
}

/// `voronoi(P)`: 最も近い点ごとの領分（[`plane`]）
pub fn voronoi(row: &Row) -> Result<Shaped, String> {
    plane::voronoi(row)
}

/// `delaunay(P)`: 三角形分割（[`plane`]）
pub fn delaunay(row: &Row) -> Result<Shaped, String> {
    plane::delaunay(row)
}
