//! とびとびの微積分・$q$ 解析・分数階の微積分（文書 41 の CG4）。
//!
//! 短い記号を、教科書の定義の式（今までの節だけの式）に書き直す。描く道と厳密値の道は同じ書き直し [`form`] を使うので、短い記号と、
//! 定義のまま書いた行の答えが食い違わない。書き直せないものは、何が足りないかを言って断る（ほかの意味で計算した値を黙って出さない）。
//!
//! | 書いた形 | 届く文 | 書き直し |
//! |---|---|---|
//! | $\Delta f(n)$・$\Delta a_n$・$\nabla a_n$ | `@lap f(n)`・`@grad a_(n)` | 差分 $f(n+1)-f(n)$（[`delta`]。$x,y,z$ の式ならラプラシアン・勾配） |
//! | $\Delta^kf(0)$・$\nabla^2a_n$・$E^2a_n$ | `@findiff(k)`・`@backdiff(k)`・`E^(2)a_(n)` | $\sum_j(-1)^{k-j}\binom kjf(n+j)$ など |
//! | $x^{\underline k}$・$x^{\overline 3}$ | `x^(@under(k))`・`x^(@over(3))` | 下降階乗・上昇階乗 |
//! | $D^\alpha f$・$I^\alpha f$・${}^CD^\alpha f$・${}^{GL}D^\alpha f$ | `D^(1/2)f(x)`・`@capd(1/2,0) f(x)` | [`fractional`] |
//! | $D_qf$・$[n]_q$・$[n]_q!$・$\int_0^af\,d_qx$ | `D_(q)f(x)`・`@class(n,q)`・`@qint(x,q,0,a)(f(x))` | [`quantum`] |
//! | $f^\Delta(t)$・$\int_a^bf\,\Delta t$・$\sigma(t)$・$\mu(t)$ | `f^({Delta})(t)`・`@tsint(t,a,b)(f(t))`・`sigma(t)` | [`scale`]（時間尺度 $\mathbb T$ の行を使う） |
//!
//! $D$・$I$・$E$・$\sigma$・$\mu$・$q$ は、同じ名前のスライダー・行列・自分で決めた関数があれば、そちらが先（[`taken`]）。読んだ意味は、いつも「読み方」の行に書く。
//! 解析器の側（字句から節を作る所）は `parser/discrete.rs`

use crate::eval::Params;
use crate::expand::{Defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::cell::RefCell;

pub(crate) mod any_sequence;
mod arcs;
mod index_sums;
mod tail_words;
pub(crate) mod complex_index;
mod circles;
mod stray;
pub(crate) mod kronecker;
pub(crate) mod complex_letters;
pub(crate) mod complex_fractions;
mod complex_points;
mod congruence;
pub(crate) mod counting;
pub(crate) use complex_letters::{as_either, beside_matrices, complex_text};
pub(crate) mod delta;
pub(crate) mod fractional;
mod kinks;
pub(crate) mod real_index;
pub(crate) mod letters;
pub(crate) mod lettered_terms;
pub(crate) mod moving;
pub(crate) mod parameter_points;
pub(crate) mod unknown;
pub(crate) mod whole_sums;
pub(crate) mod quantum;
pub(crate) mod scale;

/// 結果が変数の式のまま残る命令（微分と同じく、変数を束縛しない）
pub(crate) fn keeps_variable(op: &str) -> bool {
    matches!(op, "fracd" | "capd" | "glfd" | "fraci" | "qdiff")
}

/// この機能の命令か（`views::SIGNS` に [`call`] で並べてある名前）
pub(crate) fn is_name(op: &str) -> bool {
    keeps_variable(op) || matches!(op, "qint" | "qnum" | "qfact" | "qbinom" | "tsdiff" | "tsint" | "tsnext" | "tsprev" | "tsgrain")
}

/// 解析器が読み終える命令（節には残らない）
pub(crate) fn is_written(op: &str) -> bool {
    matches!(op, "findiff" | "backdiff" | "under" | "over")
}

thread_local! {
    /// 厳密値の道の中か（入れ子の $I^{1/2}I^{1/2}f$ の内側も、数値の求積にしない）
    static EXACT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 今の行の一覧から分かること（[`note_rows`]）
    static ROWS: RefCell<Rows> = const { RefCell::new(Rows { own: Vec::new(), scale: None, functions: Vec::new(), sequences: Vec::new() }) };
}

/// 定義の行の中の Δ・D^{1/2} も読めるように、定義の表ができる前に、行の文から取り出しておくもの
struct Rows {
    /// 利用者が決めている、記号と同じ字の名前（[`LETTERS`]）
    own: Vec<String>,
    /// 時間尺度 𝕋 の行の右辺
    scale: Option<String>,
    /// 関数の、名前と仮引数の文字
    functions: Vec<(String, Vec<String>)>,
    /// 数列の名前
    sequences: Vec<String>,
}

/// `f(n)=…`・`{phi}(x,y)=…` の名前と仮引数の文字、`a_(n)=…`・`a_(n+1)=…` の名前（仮引数は None）
fn definition(line: &str) -> Option<(String, Option<Vec<String>>)> {
    let t = line.trim_start();
    let (name, rest) = match t.strip_prefix('{') {
        Some(r) => r.split_once('}')?,
        None => t.split_at(t.chars().next()?.len_utf8()),
    };
    if !name.starts_with(char::is_alphabetic) {
        return None;
    }
    let rest = rest.trim_start();
    if let Some(sub) = rest.strip_prefix("_(") {
        let (_, after) = sub.split_once(')')?;
        return after.trim_start().starts_with('=').then(|| (name.into(), None));
    }
    let (arg, after) = rest.strip_prefix('(')?.split_once(')')?;
    let args: Vec<String> = arg.split(',').map(|a| a.trim().trim_matches(['{', '}']).to_string()).collect();
    let words = args.iter().all(|a| a.chars().all(char::is_alphanumeric) && a.starts_with(char::is_alphabetic));
    (words && after.trim_start().starts_with('=')).then(|| (name.into(), Some(args)))
}

/// 関数の仮引数の文字（行の文から）
pub(crate) fn written_arguments(name: &str) -> Option<Vec<String>> {
    ROWS.with(|r| r.borrow().functions.iter().find(|(n, _)| n == name).map(|(_, a)| a.clone()))
}

/// 数列の名前か（行の文から）
pub(crate) fn written_sequence(name: &str) -> bool {
    ROWS.with(|r| r.borrow().sequences.iter().any(|n| n == name))
}

/// 記号の名前として使う文字
const LETTERS: [&str; 9] = ["D", "I", "E", "q", "sigma", "mu", "rho", "Delta", "vec_T"];

/// 名前の後ろが、定義の左辺の残りか: 値 `=…`・関数 `(x,y)=…`・数列 `_(n)=…`。$D_qf(x)=\dots$・$I^{1/2}x=\dots$ は、等式の行
fn defines(rest: &str) -> bool {
    let close = |r: &str| {
        let mut depth = 0i32;
        r.char_indices().find_map(|(i, c)| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            (depth == 0).then_some(i + c.len_utf8())
        })
    };
    let mut r = rest;
    if let Some(sub) = r.strip_prefix('_') {
        // D_(q)(x^3)=… は q 微分
        if sub.starts_with("(q") {
            return false;
        }
        r = if sub.starts_with('(') { close(sub).map_or("", |e| &sub[e..]) } else { sub.trim_start_matches(|c: char| c.is_ascii_digit()) };
    }
    if r.starts_with('(') {
        r = close(r).map_or("", |e| &r[e..]);
    }
    r.trim_start().starts_with('=')
}

/// 式の一覧（改行区切り）とスライダーから、決めてある文字を覚える（定義の表を作る前に呼ぶ。定義の行の中の $D^{1/2}f$ も、これで見分ける）
pub(crate) fn note_rows(src: &str, params: &Params) {
    let head = |line: &str| {
        let t = line.trim_start();
        LETTERS.iter().find(|n| {
            let rest = t.strip_prefix(&format!("{{{n}}}")).or_else(|| t.strip_prefix(**n));
            rest.is_some_and(|r| defines(r.trim_start()))
        })
    };
    let mut own: Vec<String> = LETTERS.iter().filter(|n| params.contains_key(**n)).map(|n| n.to_string()).collect();
    let mut set = None;
    let (mut functions, mut sequences) = (Vec::new(), Vec::new());
    for line in src.lines() {
        match definition(line) {
            Some((name, Some(arg))) => functions.push((name, arg)),
            Some((name, None)) => sequences.push(name),
            None => {}
        }
        if let Some(n) = head(line) {
            own.push(n.to_string());
            if *n == "vec_T" && set.is_none() {
                set = line.split_once('=').map(|(_, r)| r.trim().to_string());
            }
        }
    }
    ROWS.with(|r| *r.borrow_mut() = Rows { own, scale: set, functions, sequences });
}

/// 利用者が決めている名前か（スライダー・定義の行）
pub(crate) fn taken(name: &str) -> bool {
    ROWS.with(|r| r.borrow().own.iter().any(|n| n == name)) || crate::expand::is_slider(name) || crate::expand::is_defined(name)
}

/// 時間尺度 𝕋 の行の右辺の文
pub(crate) fn scale_row() -> Option<String> {
    ROWS.with(|r| r.borrow().scale.clone())
}

/// 式の中の命令の値（[`crate::views::SIGNS`] から）。引数は [変数, 頭の引数…, 中身] か、並べた引数
macro_rules! calls {
    ($($name:ident),*) => { $(pub(crate) fn $name(x: &mut Expander, args: &[Expr]) -> Result<Val, String> { call(x, stringify!($name), args) })* };
}
calls!(fracd, capd, glfd, fraci, qdiff, qint, qnum, qfact, qbinom, tsdiff, tsint, tsnext, tsprev, tsgrain);

fn call(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    if let Some(joined) = fractional::joined(x, op, args) {
        return call(x, "fraci", &joined);
    }
    // (D^{1/2}f)・D_q f の f が関数の名前だけなら、答えも関数
    if let (true, [Expr::Var(var), head @ .., body]) = (keeps_variable(op), args) {
        if let Val::Fn { arity, body: f } = x.val(body)? {
            if arity != 1 {
                return Err("分数階・q の微分と積分は、引数が 1 つの関数に使えます（引数が 2 つ以上なら f(x,y) のように書いて、どの文字で微分するかを決めてください）".into());
            }
            let own = "#own";
            let f = crate::expand::apply_body(&f, &[Expr::Var(own.into())]);
            let mut args = vec![Expr::Var(own.into())];
            args.extend(head.iter().cloned());
            args.push(f);
            let e = form(x, op, &args, EXACT.get())?;
            let e = x.scalar(&e)?;
            let _ = var;
            return Ok(Val::Fn { arity: 1, body: e.substitute(&|n| (n == own).then(|| Expr::Var(crate::expand::arg_name(0)))) });
        }
    }
    let e = form(x, op, args, EXACT.get())?;
    x.val(&e)
}

/// 命令を、今までの節だけの式に書き直す。`exact` は厳密値の道から（数値の積分の和にせず、できなければ誤り）
fn form(x: &mut Expander, op: &str, args: &[Expr], exact: bool) -> Result<Expr, String> {
    match op {
        "fracd" | "capd" | "glfd" | "fraci" => fractional::form(x, op, args, exact),
        "qdiff" | "qint" | "qnum" | "qfact" | "qbinom" => quantum::form(x, op, args, exact),
        _ => scale::form(x, op, args, exact),
    }
}

/// 厳密値の道に渡す式（`exact/convert.rs` の `view_form` から）。ここの命令でなければ None
pub(crate) fn exact_form(defs: &Defs, params: &Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    if !is_name(op) {
        return None;
    }
    let mut x = Expander::new(defs, params);
    let before = EXACT.replace(true);
    let out = crate::expand::isolated(|| crate::diff::exactly(|| form(&mut x, op, args, true)));
    EXACT.set(before);
    Some(out)
}

// ---------------------------------------------------------------------------
// 式を作る道具
// ---------------------------------------------------------------------------

pub(crate) fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

pub(crate) fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

pub(crate) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

pub(crate) fn call1(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// `e` の変数 `name` に `value` を入れた式
pub(crate) fn put(e: &Expr, name: &str, value: &Expr) -> Expr {
    e.substitute(&|n| (n == name).then(|| value.clone()))
}

pub(crate) fn sum(items: impl IntoIterator<Item = Expr>) -> Expr {
    // 深い木にならないように、2 つずつ足す
    let mut v: Vec<Expr> = items.into_iter().filter(|e| !matches!(e, Expr::Num(z) if *z == 0.0)).collect();
    if v.is_empty() {
        return Expr::Num(0.0);
    }
    while v.len() > 1 {
        v = v.chunks(2).map(|c| if let [a, b] = c { crate::diff::add(a.clone(), b.clone()) } else { c[0].clone() }).collect();
    }
    v.remove(0)
}

/// 変数の無い、書いたままの式の数（スライダー・定義は使わない）。`1/2`・`0.5`・`-3`・`((1)/(2))`
pub(crate) fn literal(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => literal(a).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let (a, b) = (literal(a)?, literal(b)?);
            Some(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            })
        }
        Expr::Call(Func::Sqrt, a) => literal(a.first()?).map(f64::sqrt),
        _ => None,
    }
}

/// 数とスライダーの式の値。文字が残れば None（使ったスライダーは数える）
pub(crate) fn value(x: &mut Expander, e: &Expr) -> Option<f64> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| !x.params.contains_key(v)) {
        return None;
    }
    x.number(e, "値").ok()
}

/// 並べて足す項の上限
const LISTED: i64 = 2_000;

/// $\sum_{k\ge n}$ の節。点が $q^k$ と速く遠くへ行く和は、項がとうに 0 になった先で点のほうが桁あふれするので（$2^ke^{-2^k}$）、数値の道では、
/// 項が $10^{-18}$ 倍より小さくなって、そのまま同じ比より速く減り続けるのを見てから、そこまでを並べる。減らなければ、Σ の節のまま
fn endless_sum(x: &mut Expander, k: &str, n: i64, body: Expr, exact: bool) -> Expr {
    let whole = |body: Expr| Expr::Binder { op: "sum".into(), var: k.into(), args: vec![num(n as f64), Expr::Num(f64::INFINITY)], body: Box::new(body) };
    if exact {
        return whole(body);
    }
    let Ok(open) = x.scalar(&body) else { return whole(body) };
    let (mut most, mut small, mut last) = (0.0f64, 0usize, f64::INFINITY);
    for j in n..n + LISTED {
        let Some(v) = value(x, &put(&open, k, &num(j as f64))).map(f64::abs).filter(|v| v.is_finite()) else { return whole(body) };
        // 減り方が遅いもの（1/k² のような）は、残りを切り捨てない
        let falls = v == 0.0 || v < last * 0.99;
        small = if falls && v <= 1e-18 * most { small + 1 } else { 0 };
        (most, last) = (most.max(v), v);
        if small >= 40 {
            crate::expand::mark_numeric();
            return sum((n..=j - 38).map(|j| put(&open, k, &num(j as f64))));
        }
    }
    whole(body)
}

/// 小数で見せる数（誤差の見積もりなど）
pub(crate) fn shown(v: f64) -> String {
    if v == 0.0 || (1e-3..1e4).contains(&v.abs()) { format!("{}", (v * 1e6).round() / 1e6) } else { format!("{v:.0e}") }
}

/// 読み方の行（数式の間の文は `\text{…}` で書く）
pub(crate) fn reading(latex: String) {
    crate::ellipsis::record_note(latex);
}

pub(crate) fn tex(e: &Expr) -> String {
    crate::ellipsis::tex_of(e).trim().to_string()
}

/// 掛け算・べきの中に置く式。文字 1 つ・数 1 つでなければ括弧に入れる
pub(crate) fn tex_factor(e: &Expr) -> String {
    let t = tex(e);
    let one = matches!(e, Expr::Num(v) if *v >= 0.0) || matches!(e, Expr::Var(_) | Expr::Apply { .. } | Expr::Index { .. } | Expr::Const(_));
    if one { t } else { format!(r"\left({t}\right)") }
}
