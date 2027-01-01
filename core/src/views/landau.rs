//! 漸近の記法（文書 36 の RG3）: $f=O(g)$・$f=h+o(g)$・$f=\Theta(g)$・$f\ll g$・向きを書かない $f\sim g$。
//!
//! 行の文は、`latex.ts` が後ろの向き $(x\to a)$ を外して頭に付けた `@toward(x,a) f=h+O(g)`（片側は `@toward(x,a,1)`。$\ll$ は `@ll((f),(g))`）か、
//! 向きの無い `f=O(g)` のまま。向きが無いときは、変数が $n$ だけなら $n\to\infty$ と読み、ほかは書き方の案内を出す。
//!
//! 答えは比 $r=\frac{f-h}{g}$ の極限から（[`Judge`]）。標本では決めない:
//!
//! 1. 厳密の道の極限（[`exact_limit`]）。両側で決まらなければ片側ずつ
//! 2. 極限の無い比は、有界な因子（$\sin$・$\cos$ など）の値の範囲と、残りの極限から囲む（[`Judge::spread`]）。囲めれば $O$ は真
//! 3. 有界でない・0 に近づかないことは、振動する因子が 1 つだけで、残りの極限が ∞ か 0 でない数のときだけ言う（[`Judge::swing`]）。
//!    番号 $n$ の列では、中身が $\frac pqn+r$ のとき（[`spreads_out`]）だけ。$\sin n\pi$ のように振動が消えることがあるため
//!
//! どれでも決まらなければ「決められません」。$O(g)$ の前の係数・因子は中に入れる（$x\,O(x)=O(x^2)$）。
//! 名前 $O$・$o$・$\Theta$ を自分で決めた行・スライダーがあれば、そちら（この機能は何もしない）。
//!
//! 図は、$f$ と帯 $h\pm C\lvert g\rvert$。C は点をつかんで変える（⚙ の値 `landauC`）。帯の外に出た所は注意の色。

use crate::eval::{Params, Program};
use crate::exact::{ball, convert::Converter, term::Term, Stop};
use crate::functions::Func;
use crate::limit::number_text;
use crate::parser::{BinOp, Expr};
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::{Claim, Known, Row, Shaped};

mod classes;
pub(crate) mod theorems;

/// 向きの印
const TOWARD: &str = "@toward(";
/// $f\ll g$
const LESS: &str = "@ll(";
/// 厳密の道に使ってよい仕事の量（1 つの極限）
const WORK: u64 = 60_000;
/// 帯の大きさの設定の鍵
const KEY: &str = "landauC";
/// 曲線の点の数
const SAMPLES: usize = 800;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sign {
    Big,
    Small,
    Theta,
    /// $f\ll g$（$f=O(g)$ と同じ意味に読む）
    Less,
    /// $f\sim g$
    Same,
}

impl Sign {
    fn of(name: &str) -> Option<Sign> {
        match name {
            "O" => Some(Sign::Big),
            "o" => Some(Sign::Small),
            "Theta" => Some(Sign::Theta),
            _ => None,
        }
    }
}

const NAMES: [&str; 3] = ["O", "o", "Theta"];

/// 近づき方
#[derive(Clone, Debug)]
struct Toward {
    var: String,
    target: Expr,
    side: i8,
    /// 書いていないので補った
    implied: bool,
}

/// 主張 1 つ: $f-h$ と $g$ の比
struct Claimed {
    sign: Sign,
    f: Expr,
    /// 引く項（無ければ 0）
    h: Option<Expr>,
    g: Expr,
    toward: Toward,
}

/// 括弧の外で `cut` が真の字の位置（文字単位でなくバイト）
fn outside(text: &str, cut: &dyn Fn(char) -> bool) -> Vec<(usize, char)> {
    let mut depth = 0i32;
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => depth -= 1,
            _ if depth == 0 && cut(c) => out.push((i, c)),
            _ => {}
        }
    }
    out
}

/// 文の中に、後ろに括弧のある `O`・`o`・`{Theta}` があるか（読む前に早く分ける）
fn mentions(text: &str) -> bool {
    let squeezed = text.replace(' ', "");
    if squeezed.contains("{Theta}(") {
        return true;
    }
    squeezed.char_indices().any(|(i, c)| {
        (c == 'O' || c == 'o') && squeezed[i + 1..].starts_with('(') && !squeezed[..i].chars().next_back().is_some_and(|p| p.is_alphabetic() || p == '_' || p == '@')
    })
}

/// 論理や集合の記号のある行は、この機能の行でない（和の範囲 `@sumset(p; p<=x)` の括弧の中は別）
fn plain(text: &str) -> bool {
    outside(text, &|c| "⇔⇒∧∨¬∀∃∈⦃∣≠<>≤≥;,".contains(c)).is_empty() && !text.contains(['⦃', '⇔', '⇒']) && !text.contains("@forall") && !text.contains("@exists")
}

/// 向きの無い `f=O(g)` の形の行か（記号の名前を、ほかの行もスライダーも決めていないとき）
fn bare(text: &str, own: &dyn Fn(&str) -> bool) -> bool {
    mentions(text) && plain(text) && outside(text, &|c| c == '=').len() == 1 && !NAMES.iter().any(|n| own(n))
}

/// 定義の行として読ませない: $f(x)=\Theta(x^2)$ は f の定義ではない。名前は、ほかの行と重ならない行の文
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.starts_with(TOWARD) {
        let own = |n: &str| {
            let written = if n == "Theta" { "{Theta}" } else { n };
            known.params.contains_key(n)
                || known.lines.iter().any(|l| l.trim_start().strip_prefix(written).is_some_and(|r| r.trim_start().starts_with(['=', '(']) && l.contains('=')))
        };
        if !bare(line, &own) {
            return None;
        }
    }
    Some(Claim::new("漸近の主張", line, &[&format!("#landau {line}")]))
}

fn parse(text: &str) -> Result<Expr, String> {
    crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())
}

/// 和の項に分ける（真なら引く項）
fn terms(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            terms(a, minus, out);
            terms(b, minus != (*op == BinOp::Sub), out);
        }
        Expr::Neg(a) => terms(a, !minus, out),
        _ => out.push((e.clone(), minus)),
    }
}

/// 積の因子に分ける（真なら割る因子）。整数の累乗は、因子のくり返し
fn factors(e: &Expr, under: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            factors(a, under, out);
            factors(b, under != (*op == BinOp::Div), out);
        }
        Expr::Neg(a) => {
            out.push((Expr::Num(-1.0), under));
            factors(a, under, out);
        }
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=8.0).contains(&k)) => {
            let Expr::Num(k) = **k else { return };
            (0..k as usize).for_each(|_| factors(a, under, out));
        }
        _ => out.push((e.clone(), under)),
    }
}

fn product(fs: impl IntoIterator<Item = (Expr, bool)>) -> Expr {
    fs.into_iter().fold(Expr::Num(1.0), |p, (f, under)| if under { crate::diff::div(p, f) } else { crate::diff::mul(p, f) })
}

/// 右辺 $h\pm O(g)$ から（記号, h, g）。記号がちょうど 1 つの項に、因子として 1 回だけあるとき
fn split_right(right: &Expr) -> Option<(Sign, Option<Expr>, Expr)> {
    let mark = |e: &Expr| if let Expr::Var(v) = e { Sign::of(v) } else { None };
    let uses = |e: &Expr| NAMES.iter().any(|n| e.uses_var(n));
    let mut all = Vec::new();
    terms(right, false, &mut all);
    let (marked, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|(t, _)| uses(t));
    let [(t, _)] = marked.as_slice() else { return None };
    let mut fs = Vec::new();
    factors(t, false, &mut fs);
    let at = fs.iter().position(|(f, under)| !under && mark(f).is_some())?;
    let sign = mark(&fs.remove(at).0)?;
    if fs.iter().any(|(f, _)| uses(f)) {
        return None;
    }
    let h = rest.into_iter().fold(None, |h: Option<Expr>, (t, minus)| {
        Some(match (h, minus) {
            (None, false) => t,
            (None, true) => Expr::Neg(Box::new(t)),
            (Some(h), false) => crate::diff::add(h, t),
            (Some(h), true) => crate::diff::sub(h, t),
        })
    });
    Some((sign, h, product(fs)))
}

/// 漸近の主張の中の $\pi(x)$（$x\to\infty$ の x そのもの）を、素数の個数の関数に（文書 36 の RG9）。ほかの行の $\pi(x)$ は、今までどおり
/// $\pi\cdot x$（文書 21 の D23）。向き `toward` が無ければ、∼ の行の 1 文字の引数
pub(crate) fn counting_text(text: &str, var: Option<&str>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find("pi") {
        let before = rest[..k].chars().next_back();
        let (head, tail) = (&rest[..k], &rest[k + 2..]);
        let after = tail.trim_start();
        let name = after.strip_prefix('(').and_then(|t| t.split_once(')')).map(|(v, _)| v.trim());
        let hit = !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '{')
            && name.is_some_and(|v| var.map_or(v.chars().count() == 1 && v.starts_with(char::is_alphabetic), |w| w == v));
        out.push_str(head);
        out.push_str(if hit { " primepi" } else { "pi" });
        rest = tail;
    }
    out.push_str(rest);
    if out.contains(" primepi") && !text.contains("primepi") {
        crate::ellipsis::record_note(r"\pi(x)\ \text{を素数の個数の関数 }\pi_{\mathbb P}(x)\text{ と読みました（}x\to\infty\text{ の主張なので）}".into());
    }
    out
}

fn counting(text: &str, toward: Option<&Toward>) -> String {
    match toward {
        Some(t) if t.target.infinity_sign() != Some(1) => text.to_string(),
        t => counting_text(text, t.map(|t| t.var.as_str())),
    }
}

/// 左辺が、素数の個数か、範囲に変数 `v` の入る和か
fn counts(left: &str, v: &str) -> bool {
    (left.contains("primepi") || left.contains("@sumset(") || counting_text(left, Some(v)).contains("primepi")) && left.contains(v)
}

/// $f\sim g$ の主張を、証明された定理から（`claim/limits.rs` の `@asymp` の行が、数値の極限の前に聞く）。
/// 数論の関数が無ければ `None`。真偽と文、決められなければ文だけ
pub(crate) fn equivalent(var: &str, target: &Expr, f: &Expr, g: &Expr, params: &Params) -> Option<Result<(bool, String), String>> {
    let toward = Toward { var: var.into(), target: target.clone(), side: 0, implied: false };
    Some(match theorems::judge(Sign::Same, &crate::diff::div(f.clone(), g.clone()), &toward, params)? {
        Some(t) => Ok((t.answer.0, format!("{}。{}", t.answer.1.text().replacen("比", "f/g", 1), t.why))),
        None => Err("比の極限が、知られた定理の主な項からは決まりません".into()),
    })
}

/// 行を読む。この機能の行でなければ None
fn read(row: &Row) -> Result<Option<Claimed>, String> {
    let text = row.source;
    let own = |n: &str| row.params.contains_key(n) || crate::expand::current_defs().get(n).is_some();
    let (toward, body) = match text.strip_prefix(TOWARD) {
        Some(rest) => {
            let Some((i, _)) = close(rest) else { return Err("内部エラー: 向きの形".into()) };
            (read_toward(&rest[..i])?, rest[i + 1..].trim())
        }
        None if text.starts_with(LESS) || bare(text, &own) => (None, text),
        None => {
            // 関係 ∼ を決めていないシートの $n!\sim\sqrt{2\pi n}(\frac ne)^n$
            if !text.contains('∼') || !plain(text) || crate::expand::names().iter().any(|n| n == "∼") {
                return Ok(None);
            }
            let cuts = outside(text, &|c| c == '∼' || c == '=');
            let [(i, '∼')] = cuts.as_slice() else { return Ok(None) };
            let (Ok(f), Ok(g)) = (parse(&counting(&text[..*i], None)), parse(&counting(&text[i + '∼'.len_utf8()..], None))) else { return Ok(None) };
            // 番号の列のときだけ引き受ける。ほかは、関係の定義が無いという今までの誤り
            return Ok(match free(&[&f, &g], row) {
                Ok(vars) if vars == ["n"] => Some(Claimed { sign: Sign::Same, f, h: None, g, toward: endless() }),
                // 素数の個数・範囲に x の入る和は、大きい x の話
                Ok(vars) if vars.len() == 1 && counts(&text[..*i], &vars[0]) => Some(Claimed { sign: Sign::Same, f, h: None, g, toward: Toward { var: vars[0].clone(), ..endless() } }),
                _ => None,
            });
        }
    };
    let (sign, f, h, g) = if let Some(rest) = body.strip_prefix(LESS) {
        let inner = &counting(rest.trim_end().strip_suffix(')').ok_or("内部エラー: ≪ の形")?, toward.as_ref());
        let cuts = outside(inner, &|c| c == ',');
        let [(i, _)] = cuts.as_slice() else { return Err("≪ の左右に式を 1 つずつ書いてください".into()) };
        (Sign::Less, parse(&inner[..*i])?, None, parse(&inner[i + 1..])?)
    } else {
        if let Some(n) = NAMES.iter().find(|n| own(n)) {
            return Err(format!("{n} はほかの行で決めた名前なので、漸近の記号と読めません（その行の名前を変えてください）"));
        }
        let body = &counting(body, toward.as_ref());
        let cuts = outside(body, &|c| c == '=');
        let [(i, _)] = cuts.as_slice() else { return Err(SHAPE.into()) };
        let (f, right) = (parse(&body[..*i])?, parse(&body[i + 1..])?);
        let Some((sign, h, g)) = split_right(&right) else { return Err(SHAPE.into()) };
        if NAMES.iter().any(|n| f.uses_var(n)) {
            return Err(SHAPE.into());
        }
        (sign, f, h, g)
    };
    undefined_function(&f, row)?;
    let vars = free(&[&f, h.as_ref().unwrap_or(&Expr::Num(0.0)), &g], row)?;
    let toward = match toward {
        Some(t) => t,
        None if vars == ["n"] => endless(),
        None if vars.len() == 1 && h.as_ref().is_some_and(|h| expansion(h, &g, &vars[0]).is_some()) => {
            let far = h.as_ref().and_then(|h| expansion(h, &g, &vars[0])) == Some(true);
            Toward { var: vars[0].clone(), target: Expr::Num(if far { f64::INFINITY } else { 0.0 }), side: 0, implied: true }
        }
        None => {
            let v = vars.first().map_or("x", String::as_str);
            return Err(format!("{v} がどこへ近づくときの話かを、後ろに ({v} → 0) や ({v} → ∞) のように書いてください"));
        }
    };
    if let Some(v) = vars.iter().find(|v| **v != toward.var) {
        return Err(format!("変数 '{v}' はここでは使えません（使える変数: {}）", toward.var));
    }
    Ok(Some(Claimed { sign, f, h, g, toward }))
}

/// 展開 $f=x-\frac{x^3}6+o(x^3)$ の近づく先: 書いた項の次数がどれも誤差の次数以下なら 0（false）、どれも誤差の次数以上なら ∞（true）
fn expansion(h: &Expr, g: &Expr, x: &str) -> Option<bool> {
    fn degree(e: &Expr, x: &str) -> Option<f64> {
        if !e.uses_var(x) {
            return Some(0.0);
        }
        Some(match e {
            Expr::Var(_) => 1.0,
            Expr::Neg(a) => degree(a, x)?,
            Expr::Bin(BinOp::Mul, a, b) => degree(a, x)? + degree(b, x)?,
            Expr::Bin(BinOp::Div, a, b) => degree(a, x)? - degree(b, x)?,
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Num(n) => degree(a, x)? * n,
                _ => return None,
            },
            _ => return None,
        })
    }
    let last = degree(g, x)?;
    let mut parts = Vec::new();
    terms(h, false, &mut parts);
    let all: Vec<f64> = parts.iter().map(|(t, _)| degree(t, x)).collect::<Option<_>>()?;
    if last > 0.0 && all.iter().all(|d| *d >= 0.0 && *d <= last) {
        return Some(false);
    }
    // 1/x の展開 1+\frac1x+O(\frac1{x^2})・多項式の主な項 x^3+O(x^2)
    (all.iter().all(|d| *d >= last) && all.iter().any(|d| *d > last)).then_some(true)
}

const SHAPE: &str = "漸近の主張は、f = O(g)・f = h + o(g)・f = Θ(g) のように、右辺に O・o・Θ を 1 つだけ書いてください";

/// 開き括弧の後の文で、対になる閉じ括弧の位置
fn close(rest: &str) -> Option<(usize, char)> {
    let mut depth = 0;
    rest.char_indices().find(|(_, c)| {
        depth += i32::from(matches!(c, '(' | '[' | '{')) - i32::from(matches!(c, ')' | ']' | '}'));
        depth < 0
    })
}

fn read_toward(inner: &str) -> Result<Option<Toward>, String> {
    if inner.trim().is_empty() {
        return Ok(None);
    }
    let cuts: Vec<usize> = outside(inner, &|c| c == ',').into_iter().map(|c| c.0).collect();
    let piece = |k: usize| {
        let from = if k == 0 { 0 } else { cuts[k - 1] + 1 };
        inner[from..cuts.get(k).copied().unwrap_or(inner.len())].trim()
    };
    if cuts.is_empty() || cuts.len() > 2 {
        return Err("内部エラー: 向きの形".into());
    }
    let side = if cuts.len() == 2 { piece(2).parse::<i8>().map_err(|_| "内部エラー: 向きの形")? } else { 0 };
    let Expr::Var(var) = parse(piece(0))? else { return Err("向きは (x → 0) のように、変数と近づく先を書いてください".into()) };
    Ok(Some(Toward { var, target: parse(piece(1))?, side, implied: false }))
}

fn endless() -> Toward {
    Toward { var: "n".into(), target: Expr::Num(f64::INFINITY), side: 0, implied: true }
}

/// 左辺が、まだ決めていない関数の呼び出し $f(x)$ なら、その案内
fn undefined_function(f: &Expr, row: &Row) -> Result<(), String> {
    if let Expr::Bin(BinOp::Mul, name, arg) = f {
        if let (Expr::Var(name), Expr::Var(arg)) = (&**name, &**arg) {
            let known = row.params.contains_key(name) || crate::expand::current_defs().get(name).is_some() || crate::equation::coord_index(name).is_some();
            if !known && matches!(name.as_str(), "f" | "g" | "h" | "F" | "G" | "H" | "T") {
                return Err(format!("{name} が決まっていません。{name}({arg}) = … の行を足すと、この主張を確かめられます"));
            }
        }
    }
    Ok(())
}

/// 上の端に番号 $n$ の入る和 $\sum_{k=1}^{n}$ のある式に、書いてある変数。ほかの式は `None`
fn written(es: &[&Expr], row: &Row) -> Option<Vec<String>> {
    let summed = std::cell::Cell::new(false);
    for e in es {
        let _ = e.rewrite(&|x| {
            summed.set(summed.get() || matches!(x, Expr::Binder { op, args, .. } if op == "sum" && args.get(1).is_some_and(|b| b.uses_var("n"))));
            None
        });
    }
    let mut out = Vec::new();
    es.iter().for_each(|e| e.collect_vars(&mut out));
    out.retain(|n| !row.params.contains_key(n) && es.iter().any(|e| e.uses_var(n)));
    (summed.get() && out == ["n"]).then_some(out)
}

/// 展開した式に残る変数（スライダーでない名前）
fn free(es: &[&Expr], row: &Row) -> Result<Vec<String>, String> {
    if let Some(vars) = written(es, row) {
        return Ok(vars);
    }
    let mut out = Vec::new();
    for e in es {
        crate::expand::expand(e, row.params)?.collect_vars(&mut out);
    }
    out.retain(|n| !row.params.contains_key(n));
    Ok(out)
}

/// 極限の結果
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Limit {
    Value(f64),
    /// ±∞（真なら +∞）
    Infinite(bool),
    /// 極限が無いと分かった
    None,
    Unknown,
}

/// 厳密の道で決めた極限。0 は、ちょうど 0 と分かったときだけ `Value(0.0)`
pub(crate) fn exact_limit(body: &Expr, var: &str, target: &Expr, side: i8, params: &Params) -> Limit {
    let mut args = vec![target.clone()];
    if side != 0 {
        args.push(Expr::Num(f64::from(side)));
    }
    let lim = Expr::Binder { op: "lim".into(), var: var.into(), args, body: Box::new(body.clone()) };
    let defs = crate::expand::current_defs();
    let (found, _) = crate::exact::with_work_limit(WORK, || {
        let mut c = Converter::new(&defs, params);
        c.term(&lim).map(|t| value(&t))
    });
    match found {
        Ok(v) => v,
        Err(Stop::NotExist(why)) if why.starts_with("+∞") => Limit::Infinite(true),
        Err(Stop::NotExist(why)) if why.starts_with("−∞") => Limit::Infinite(false),
        Err(Stop::NotExist(_)) => Limit::None,
        Err(_) => Limit::Unknown,
    }
}

fn value(t: &Term) -> Limit {
    if t.is_zero() {
        return Limit::Value(0.0);
    }
    let Ok(b) = ball::value(t, 64) else { return Limit::Unknown };
    let v = b.to_f64().0;
    if b.is_real() && !b.contains_zero() && v.is_finite() && v != 0.0 { Limit::Value(v) } else { Limit::Unknown }
}

/// 比の調べ
struct Judge<'a> {
    toward: &'a Toward,
    params: &'a Params,
    /// 番号の列（n → ∞）
    sequence: bool,
}

impl Judge<'_> {
    fn limit(&self, e: &Expr, side: i8) -> Limit {
        if !e.uses_var(&self.toward.var) {
            let zero = Expr::Num(0.0);
            return exact_limit(&crate::diff::add(e.clone(), zero), &self.toward.var, &self.toward.target, side, self.params);
        }
        exact_limit(e, &self.toward.var, &self.toward.target, side, self.params)
    }

    /// 近づく先のそばでの値の範囲（どんな小さな幅を足しても、その中に入る）。囲めなければ None
    fn spread(&self, e: &Expr, side: i8) -> Option<(f64, f64)> {
        match self.limit(e, side) {
            Limit::Value(v) => return Some((v, v)),
            Limit::Infinite(_) => return None,
            _ => {}
        }
        let mut parts = Vec::new();
        terms(e, false, &mut parts);
        if parts.len() > 1 {
            let each = parts.iter().map(|(t, minus)| self.spread(t, side).map(|(a, b)| if *minus { (-b, -a) } else { (a, b) }));
            return each.collect::<Option<Vec<_>>>().map(|v| total(&v));
        }
        if let Expr::Call(f, args) = e {
            return self.bounded(*f, args);
        }
        let mut fs = Vec::new();
        factors(e, false, &mut fs);
        if fs.len() < 2 {
            return None;
        }
        // 囲める因子と、残り
        let mut held = (1.0, 1.0);
        let mut rest = Vec::new();
        for (f, under) in fs {
            match self.spread(&f, side) {
                Some((lo, hi)) if !under => held = times(held, (lo, hi)),
                Some((lo, hi)) if lo > 0.0 || hi < 0.0 => held = times(held, (1.0 / hi, 1.0 / lo)),
                _ => rest.push((f, under)),
            }
        }
        if rest.is_empty() {
            return Some(held);
        }
        match self.limit(&product(rest), side) {
            Limit::Value(v) => Some(times(held, (v, v))),
            _ => None,
        }
    }

    /// 値の範囲がいつも決まっている関数
    fn bounded(&self, f: Func, args: &[Expr]) -> Option<(f64, f64)> {
        use std::f64::consts::FRAC_PI_2;
        Some(match f {
            Func::Sin | Func::Cos | Func::Tanh | Func::Sign | Func::Moebius | Func::LegendreSymbol | Func::JacobiSymbol => (-1.0, 1.0),
            Func::Atan => (-FRAC_PI_2, FRAC_PI_2),
            Func::Heaviside | Func::IsPrime => (0.0, 1.0),
            Func::Mod => match args {
                [_, Expr::Num(m)] if *m > 0.0 => (0.0, *m),
                _ => return None,
            },
            _ => return None,
        })
    }

    /// 和の形の比の、振動する項の残りの大きさ: 項のうち 1 つだけが、1 種類の $\sin u$・$\cos u$（$u\to\pm\infty$）に、極限のある残り R を掛けたもので、
    /// ほかの項には極限があるとき、$\lvert R\rvert$ の極限（∞ も）。そのとき比は $c\pm R$ の近くを限りなく行き来する
    fn swing(&self, parts: &[Expr], side: i8) -> Option<f64> {
        let mut found = None;
        for t in parts {
            if matches!(self.limit(t, side), Limit::Value(_)) {
                continue;
            }
            let mut fs = Vec::new();
            factors(t, false, &mut fs);
            let wave = |f: &Expr| matches!(f, Expr::Call(Func::Sin | Func::Cos, a) if a.iter().any(|a| a.uses_var(&self.toward.var)));
            let (waves, rest): (Vec<_>, Vec<_>) = fs.into_iter().partition(|(f, under)| !under && wave(f));
            let (first, _) = waves.first()?;
            let Expr::Call(_, arg) = first else { return None };
            if self.sequence && !spreads_out(&arg[0]) {
                return None;
            }
            if found.is_some() || waves.iter().any(|(f, _)| f != first) || !smooth(&arg[0]) || !matches!(self.limit(&arg[0], side), Limit::Infinite(_)) {
                return None;
            }
            found = Some(match self.limit(&product(rest), side) {
                Limit::Value(v) => v.abs(),
                Limit::Infinite(_) => f64::INFINITY,
                _ => return None,
            });
        }
        found
    }

    /// 片側（か、両側まとめて）での答えと、比の文
    fn side(&self, sign: Sign, parts: &[Expr], side: i8) -> Option<(bool, Ratio)> {
        let whole = parts.iter().cloned().reduce(crate::diff::add).unwrap_or(Expr::Num(0.0));
        match self.limit(&whole, side) {
            Limit::Value(v) => {
                let t = match sign {
                    Sign::Big | Sign::Less => true,
                    Sign::Small => v == 0.0,
                    Sign::Theta => v != 0.0,
                    Sign::Same => match crate::claim::sign_of_difference(&self.lim(&whole, side), &Expr::Num(1.0), self.params) {
                        Some(order) => order.is_eq(),
                        None if (v - 1.0).abs() > 1e-9 => false,
                        None => return None,
                    },
                };
                return Some((t, Ratio::Limit(v)));
            }
            Limit::Infinite(up) => return Some((false, Ratio::Limit(if up { f64::INFINITY } else { f64::NEG_INFINITY }))),
            _ => {}
        }
        if let Some((lo, hi)) = self.spread(&whole, side).or_else(|| {
            parts.iter().map(|t| self.spread(t, side)).collect::<Option<Vec<_>>>().map(|v| total(&v))
        }) {
            let known = match sign {
                Sign::Big | Sign::Less => Some(true),
                Sign::Small if lo == 0.0 && hi == 0.0 => Some(true),
                Sign::Theta if lo > 0.0 || hi < 0.0 => Some(true),
                Sign::Same if lo > 1.0 || hi < 1.0 => Some(false),
                Sign::Small if lo > 0.0 || hi < 0.0 => Some(false),
                _ => None,
            };
            if let Some(t) = known {
                return Some((t, Ratio::Between(lo, hi)));
            }
        }
        let r = self.swing(parts, side)?;
        match sign {
            Sign::Big | Sign::Less | Sign::Theta if r == f64::INFINITY => Some((false, Ratio::Unbounded)),
            Sign::Small | Sign::Same if r > 0.0 => Some((false, Ratio::Swings)),
            // 0 に何度も戻るので、下から押さえられない（ほかの項が無いとき）
            Sign::Theta if parts.len() == 1 => Some((false, Ratio::Returns)),
            _ => None,
        }
    }

    fn lim(&self, e: &Expr, side: i8) -> Expr {
        let mut args = vec![self.toward.target.clone()];
        if side != 0 {
            args.push(Expr::Num(f64::from(side)));
        }
        Expr::Binder { op: "lim".into(), var: self.toward.var.clone(), args, body: Box::new(e.clone()) }
    }

    fn answer(&self, sign: Sign, parts: &[Expr]) -> Option<(bool, Vec<(i8, Ratio)>)> {
        let given = self.toward.side;
        if let Some((t, r)) = self.side(sign, parts, given) {
            return Some((t, vec![(given, r)]));
        }
        if given != 0 || self.toward.target.infinity_sign().is_some() {
            return None;
        }
        // 両側の極限が無い比（|x|/x）は、片側ずつ。どちらかで偽なら偽
        let sides: Vec<Option<(bool, Ratio)>> = [-1, 1].iter().map(|s| self.side(sign, parts, *s)).collect();
        if let Some(k) = sides.iter().position(|s| matches!(s, Some((false, _)))) {
            return sides[k].clone().map(|(t, r)| (t, vec![([-1, 1][k], r)]));
        }
        let all: Vec<(bool, Ratio)> = sides.into_iter().collect::<Option<_>>()?;
        Some((true, [-1, 1].into_iter().zip(all.into_iter().map(|a| a.1)).collect()))
    }
}

/// 番号の式の $\sin(k\pi n)$・$\tan(k\pi n)$（k は整数）は 0、$\cos(2k\pi n)$ は 1
fn half_turns(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Call(f @ (Func::Sin | Func::Tan | Func::Cos), a) = x else { return None };
        let mut fs = Vec::new();
        factors(a.first()?, false, &mut fs);
        let (mut turns, mut index, mut k) = (0, 0, 1.0);
        for (f, under) in fs {
            match f {
                Expr::Const(crate::parser::Constant::Pi) if !under => turns += 1,
                Expr::Var(v) if v == "n" && !under => index += 1,
                Expr::Num(v) if v.fract() == 0.0 && !under => k *= v,
                _ => return None,
            }
        }
        if turns != 1 || index == 0 || !(k.abs() < 1e15) {
            return None;
        }
        match f {
            Func::Cos if k % 2.0 == 0.0 => Some(Expr::Num(1.0)),
            Func::Cos => None,
            _ => Some(Expr::Num(0.0)),
        }
    })
}

/// 角 $an+b$（a, b は数で、a は 0 でない）か。a は 2 進の小数なので有理数で、π の有理数倍でないから、番号 n を動かすと
/// 角（$2\pi$ で割った余り）はどの向きの近くにも限りなく戻る（ワイルの一様分布）
fn spreads_out(arg: &Expr) -> bool {
    let mut parts = Vec::new();
    terms(arg, false, &mut parts);
    let mut slope = 0.0;
    for (t, minus) in &parts {
        let mut fs = Vec::new();
        factors(t, false, &mut fs);
        let (mut index, mut k) = (0, 1.0);
        for (f, under) in fs {
            match f {
                Expr::Num(v) if v != 0.0 => k = if under { k / v } else { k * v },
                Expr::Var(v) if v == "n" && !under => index += 1,
                _ => return false,
            }
        }
        if index > 1 {
            return false;
        }
        if index == 1 {
            slope += if *minus { -k } else { k };
        }
    }
    slope != 0.0
}

/// 続いている式か（跳ぶ関数・場合分けの無い式）。中身が連続なら、±∞ へ行く間にどんな位相も通る
fn smooth(e: &Expr) -> bool {
    let ok = std::cell::Cell::new(true);
    let _ = e.rewrite(&|x| {
        use Func::*;
        match x {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Neg(_) | Expr::Bin(..) => {}
            Expr::Call(Sin | Cos | Exp | Ln | Sqrt | Atan | Sinh | Cosh | Tanh | Abs, _) => {}
            _ => ok.set(false),
        }
        None
    });
    ok.get()
}

/// 範囲の和。小数の丸めで 0 を取り違えないように、0 でない範囲が 2 つ以上あれば、大きさの $10^{-12}$ 倍だけ外へ広げる
/// （$0.3-0.1\sin x-0.2\sin x$ の下の端は、そのまま足すと $2.7\times10^{-17}$ になり、0 に戻らないことになる）
fn total(all: &[(f64, f64)]) -> (f64, f64) {
    let solid: Vec<&(f64, f64)> = all.iter().filter(|(lo, hi)| *lo != 0.0 || *hi != 0.0).collect();
    let (lo, hi) = solid.iter().fold((0.0, 0.0), |(lo, hi), (a, b)| (lo + a, hi + b));
    let size: f64 = solid.iter().map(|(a, b)| a.abs().max(b.abs())).sum();
    let margin = if solid.len() > 1 { 1e-12 * size } else { 0.0 };
    (lo - margin, hi + margin)
}

fn times((a, b): (f64, f64), (c, d): (f64, f64)) -> (f64, f64) {
    let all = [a * c, a * d, b * c, b * d];
    (all.iter().copied().fold(f64::INFINITY, f64::min) + 0.0, all.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 0.0)
}

/// 見せる端の数（[`total`] で広げた分を丸める）
fn tidy(v: f64) -> f64 {
    if v == 0.0 {
        return 0.0;
    }
    let unit = 10f64.powi(9 - v.abs().log10().floor() as i32);
    let r = (v * unit).round() / unit;
    if r.is_finite() && v.abs() > 1e-9 { r + 0.0 } else { 0.0 }
}

/// 比について分かったこと
#[derive(Clone, Debug, PartialEq)]
enum Ratio {
    Limit(f64),
    /// 近づく先のそばで、この範囲（の少し外）に収まる
    Between(f64, f64),
    /// 振動の幅が限りなく大きくなる
    Unbounded,
    /// 振動して、極限が無い
    Swings,
    /// 何度も 0 に戻る
    Returns,
    /// 有界（幅は分からない）
    Bounded,
    /// 主な項の比はこの値に近づき、誤差の項の比は有界
    Near(f64),
}

impl Ratio {
    /// 帯の C の既定に使う、比の大きさ
    fn size(&self) -> f64 {
        match self {
            Ratio::Limit(v) => v.abs(),
            Ratio::Between(lo, hi) => lo.abs().max(hi.abs()),
            _ => 1.0,
        }
    }

    fn text(&self) -> String {
        match self {
            Ratio::Limit(v) if v.is_infinite() => format!("比 → {}", if *v > 0.0 { "+∞" } else { "−∞" }),
            Ratio::Limit(v) => format!("比 → {}", crate::claim::landau_value(*v)),
            Ratio::Between(lo, hi) => format!("比は {} 以上 {} 以下に収まる（端は、いくらでも小さい幅を足して）", number_text(tidy(*lo)), number_text(tidy(*hi))),
            Ratio::Unbounded => "比の振れ幅がいくらでも大きくなる".into(),
            Ratio::Swings => "比が振動して、極限がない".into(),
            Ratio::Bounded => "比は有界".into(),
            Ratio::Near(v) => format!("主な項の比 → {}、誤差の項の比は有界", crate::claim::landau_value(*v)),
            Ratio::Returns => "比が何度も 0 に戻るので、下から押さえられない".into(),
        }
    }
}

/// 漸近の主張の行の絵と答え
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    // ν ≪ μ が測度どうしなら、絶対連続（文書 41 の CG1）
    if super::measure::relates(text, row.params) {
        return Ok(Shaped::No);
    }
    // 自分で決めた O(p)={g(p)|g∈G}（軌道）の |O(p)|=4 は、大きい O でない
    if !text.starts_with("@toward(") && crate::expand::current_defs().views.lines().iter().any(|l| l.trim_start().starts_with("O(") && l.contains(")=") && !row.source.trim().eq(l.trim())) {
        return Ok(Shaped::No);
    }
    if text.starts_with("@lim(") && text.contains("pi (") {
        if let Some((v, _)) = text["@lim(".len()..].split_once(',').filter(|(_, rest)| rest.trim_start().starts_with('∞')) {
            if text.contains(&format!("pi ({})", v.trim())) && !text.contains("primepi (") {
                crate::ellipsis::record_note(r"\pi(x)\ \text{を}\ \pi\cdot x\ \text{と読みました。素数の個数の関数は }\pi_{\mathbb P}(x)\text{ と書きます}".into());
            }
        }
    }
    if !(text.starts_with(TOWARD) || text.starts_with(LESS) || text.contains('∼') || mentions(text)) {
        return Ok(Shaped::No);
    }
    let own = |n: &str| row.params.contains_key(n) || crate::expand::current_defs().get(n).is_some();
    if mentions(text) && !NAMES.iter().any(|n| own(n)) {
        if let Some(scene) = classes::told(text, row.params) {
            return Ok(Shaped::Scene(scene));
        }
    }
    let Some(c) = read(row)? else { return Ok(Shaped::No) };
    let sequence = c.toward.var == "n" && c.toward.target.infinity_sign() == Some(1);
    let fix = |e: &Expr| -> Result<Expr, String> {
        // 上の端が番号の和 Σ_{k=1}^{n} は展開できないので、書いたまま極限の道へ
        let e = match crate::expand::expand(e, row.params) {
            Err(_) if written(&[e], row).is_some() => e.clone(),
            e => e?,
        };
        Ok(if sequence { crate::claim::at_integers(&half_turns(&e)) } else { e })
    };
    let (f, g) = (fix(&c.f)?, fix(&c.g)?);
    let h = c.h.as_ref().map(&fix).transpose()?;
    // スライダーの値は、数として数える
    for e in [Some(&f), Some(&g), h.as_ref()].into_iter().flatten() {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|n| row.params.contains_key(n));
        crate::expand::note_params(&names);
    }
    let difference = h.as_ref().map_or_else(|| f.clone(), |h| crate::diff::sub(f.clone(), h.clone()));
    let mut parts = Vec::new();
    terms(&difference, false, &mut parts);
    let parts: Vec<Expr> = parts.into_iter().map(|(t, minus)| crate::diff::div(if minus { Expr::Neg(Box::new(t)) } else { t }, g.clone())).collect();
    let judge = Judge { toward: &c.toward, params: row.params, sequence };
    // 項ごとに割った比で決まらなければ、割る前の 1 つの分数で（打ち消し合う項）
    let one = [crate::diff::div(difference.clone(), g.clone())];
    let mut found = judge.answer(c.sign, &one).or_else(|| judge.answer(c.sign, &parts));
    // 数論の和・関数は、証明された定理の主な項から
    let mut theorem = None;
    if found.is_none() {
        if let Some(Some(t)) = theorems::judge(c.sign, &one[0], &c.toward, row.params) {
            found = Some((t.answer.0, vec![(c.toward.side, t.answer.1)]));
            theorem = Some(t.why);
        }
    }
    let mut kind = match &found {
        None => "真か偽か、決められません: 比の極限も、有界かどうかも分かりません".to_string(),
        Some((t, ratios)) => {
            let why: Vec<String> = ratios
                .iter()
                .map(|(s, r)| {
                    let side = match s {
                        _ if ratios.len() == 1 && c.toward.side == *s => "",
                        1 => "右から ",
                        _ => "左から ",
                    };
                    format!("{side}{}", r.text())
                })
                .collect();
            format!("{}: {}", if *t { "成り立つ（真）" } else { "成り立たない（偽）" }, why.join("、"))
        }
    };
    if let Some(why) = theorem {
        kind.push_str(&format!("。{why}"));
    }
    if c.toward.implied {
        kind.push_str(&format!("（{} → {} と読みました）", c.toward.var, if c.toward.target == Expr::Num(0.0) { "0" } else { "∞" }));
    }
    if c.sign == Sign::Less {
        kind.push_str("（≪ は O と同じ意味に読みました）");
    }
    let mut scene = Scene::new(kind);
    if row.draw && row.flat && c.sign != Sign::Same {
        let size = found.as_ref().map_or(1.0, |(_, r)| r.iter().map(|(_, r)| r.size()).fold(0.0, f64::max));
        let drawn = picture(row, &mut scene, &c, [&f, &g], h.as_ref(), size, sequence);
        // 番号の和 Σ_{k=1}^{n} は図にできない。答えが決まっていれば、答えだけ
        if found.is_none() || !sequence {
            drawn?;
        }
    }
    Ok(Shaped::Scene(scene))
}

/// $f$ と帯 $h\pm C\lvert g\rvert$
fn picture(row: &Row, s: &mut Scene, c: &Claimed, [f, g]: [&Expr; 2], h: Option<&Expr>, size: f64, sequence: bool) -> Result<(), String> {
    let var = c.toward.var.as_str();
    let [x0, x1, y0, y1, ..] = row.view;
    // 既定の C: 比の極限の大きさより少し大きい、切りのよい数（o は 1/2。どんな C でも最後は中に入る）
    let usual = if c.sign == Sign::Small || size == 0.0 || !size.is_finite() { 0.5 } else { round_up(1.2 * size) };
    let big = row.settings.number(KEY, usual).max(0.0);
    let (f, g) = (row.compile(f, &[var])?, row.compile(g, &[var])?);
    let h = h.map(|h| row.compile(h, &[var])).transpose()?;
    let xs: Vec<f64> = if sequence {
        let (first, last) = (x0.ceil().max(1.0), x1.floor());
        let count = (last - first + 1.0).clamp(0.0, SAMPLES as f64);
        (0..count as usize).map(|k| first + k as f64).collect()
    } else {
        (0..=SAMPLES).map(|k| x0 + (x1 - x0) * k as f64 / SAMPLES as f64).collect()
    };
    let at = |p: &Program| {
        let mut out = vec![0.0; xs.len()];
        p.eval_batch_real(&[&xs], &mut out);
        out
    };
    let (fs, gs) = (at(&f), at(&g));
    let hs = h.as_ref().map_or_else(|| vec![0.0; xs.len()], at);
    // 画面のずっと外の値は、縁の外で止める（塗りの三角形が大きくなりすぎないように）
    let tall = y1 - y0;
    let clip = |y: f64| y.clamp(y0 - tall, y1 + tall);
    let edge = |up: f64| -> Vec<f64> { hs.iter().zip(&gs).map(|(h, g)| h + up * big * g.abs()).collect() };
    let (top, bottom) = (edge(1.0), edge(-1.0));
    let mut band: Vec<P3> = Vec::new();
    for k in 1..xs.len() {
        let corner = [(k - 1, bottom[k - 1]), (k - 1, top[k - 1]), (k, bottom[k]), (k, top[k])];
        if corner.iter().all(|(_, y)| y.is_finite()) {
            let p = corner.map(|(k, y)| row.place(&[xs[k], clip(y), 0.0]));
            band.extend([p[0], p[1], p[2], p[1], p[3], p[2]]);
        }
    }
    s.fill(Layer::new(Role::Aux, &band).tone(1).named("帯 C|g|"));
    let line = |ys: &[f64]| -> Vec<P3> { xs.iter().zip(ys).map(|(x, y)| if y.is_finite() && *y == clip(*y) { row.place(&[*x, *y, 0.0]) } else { BREAK }).collect() };
    for ys in [&top, &bottom] {
        s.line(Layer::new(Role::Aux, &line(ys)).tone(1));
    }
    let inside: Vec<bool> = (0..xs.len()).map(|k| (fs[k] - hs[k]).abs() <= big * gs[k].abs() * (1.0 + 1e-12)).collect();
    if sequence {
        let points = |keep: bool| -> Vec<P3> { (0..xs.len()).filter(|&k| inside[k] == keep && fs[k].is_finite() && fs[k] == clip(fs[k])).map(|k| row.place(&[xs[k], fs[k], 0.0])).collect() };
        s.point(Layer::new(Role::Main, &points(true)).named("帯の中"));
        s.point(Layer::new(Role::Warn, &points(false)).named("帯の外"));
    } else {
        // 帯の外の所は、注意の色（隣の点まで延ばして、線が切れないように）
        let part = |keep: bool| -> Vec<P3> {
            let near = |k: usize| inside[k] == keep || (!keep && k > 0 && !inside[k - 1]) || (!keep && inside.get(k + 1) == Some(&false));
            let all = line(&fs);
            (0..xs.len()).map(|k| if near(k) { all[k] } else { BREAK }).collect()
        };
        s.line(Layer::new(Role::Main, &part(true)).named("帯の中"));
        s.line(Layer::new(Role::Warn, &part(false)).named("帯の外"));
    }
    // つまみ: 帯の上の縁の、画面の真ん中から右へ 3 割の所（つかんでいる間・スライダーを動かす間に、横へ動かない）。
    // そこが画面の外なら、真ん中に近い所（渡される範囲は画面より広いことがあるので、端には置かない）
    let (cx, cy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
    let up = |k: usize| (top[k] - cy).abs() / (y1 - y0) * 2.0;
    let away = |k: usize| ((xs[k] - cx).abs() / (x1 - x0) * 2.0).max(up(k));
    let usable = |k: &usize| gs[*k].is_finite() && gs[*k] != 0.0 && top[*k] > y0 && top[*k] < y1;
    let nearest = |cost: &dyn Fn(usize) -> f64| (0..xs.len()).filter(usable).map(|k| (k, cost(k))).min_by(|a, b| a.1.total_cmp(&b.1));
    let grip = nearest(&|k| (xs[k] - cx - 0.15 * (x1 - x0)).abs())
        .filter(|(k, off)| *off < 0.02 * (x1 - x0).max(1.0) && up(*k) < 0.8)
        .or_else(|| nearest(&|k| (away(k) - 0.3).abs() + if xs[k] < cx { 0.05 } else { 0.0 }));
    if let Some((k, _)) = grip {
        let p = row.place(&[xs[k], top[k], 0.0]);
        let write = Write::Slide { key: KEY.into(), value: big, slope: [0.0, 1.0 / gs[k].abs(), 0.0], range: (0.0, 10.0 * big.max(usual)), around: false };
        s.handles.push(InputPoint { at: p, write: [Write::None, write, Write::None], within: None });
        s.labels.push(Label { at: p, text: format!("C = {}", number_text(big)), role: Role::Aux });
    }
    Ok(())
}

/// 2 桁に切り上げた数
fn round_up(v: f64) -> f64 {
    let unit = 10f64.powf(v.log10().floor() - 1.0);
    let k = (v / unit - 1e-9).ceil();
    if unit < 1.0 { k / (1.0 / unit).round() } else { k * unit }
}
