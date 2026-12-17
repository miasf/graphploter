//! 極限で確かめる主張の行（文書 21 の RD14・D23）。latex.ts が 1 行にそれだけの形で渡す:
//!
//! - 漸近等価 `@asymp(x, a, f, g)`（`f \sim g \quad (x \to a)`。向きつきは `@asymp(x, a, ±1, f, g)`）: $\lim_{x\to a} f/g = 1$ か。
//!   説明に「f/g → 1.000」、偽ならその極限の値
//! - 一様収束 `@unif(f_n, f)`・`@unif(f_n, f, x, a, b)`（`f_n \rightrightarrows f`・`(x \in [a, b])`・`(\text{unif.})`）:
//!   $\sup_x \lvert f_n(x) - f(x)\rvert \to 0$（$n \to \infty$）か。x の範囲が無ければ表示範囲（説明に書く）
//! - 収束 `@tends(a_n, a)`・`@tends(f_n, f, x, a, b)`（`\lim` の外の `a_n \to a`）: $n \to \infty$ の極限か。座標を使えば範囲の格子の各点で
//!
//! 2 つを `⇔` で結んだ行は、両方の真偽が同じなら真。極限は今の `@lim` の道（`limit.rs`）で求める

use crate::equation::Plot;
use crate::eval::{Params, Program};
use crate::parser::{parse_system_with, Expr};
use num_complex::Complex64 as C;

const HEADS: [&str; 3] = ["@asymp(", "@unif(", "@tends("];
/// 一様収束で sup を取る格子の点の数
const SUP_POINTS: usize = 401;
/// 点ごとの収束で確かめる格子の点の数
const POINTWISE_POINTS: usize = 41;

/// 極限で確かめる主張の行なら、その結果。そうでなければ None
pub(crate) fn limit_claim_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !HEADS.iter().any(|h| source.contains(h)) {
        return None;
    }
    // 括弧の外の ⇔ で分ける
    let mut parts = vec![String::new()];
    let mut depth = 0i32;
    for c in source.chars() {
        match c {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        if depth == 0 && c == '⇔' {
            parts.push(String::new());
        } else {
            parts.last_mut().unwrap().push(c);
        }
    }
    if parts.len() > 2 || parts.iter().any(|p| !HEADS.iter().any(|h| p.trim_start().starts_with(h))) {
        return None;
    }
    Some(judge_parts(&parts, params))
}

fn judge_parts(parts: &[String], params: &Params) -> Result<Plot, String> {
    let mut results = Vec::new();
    for p in parts {
        let chains = parse_system_with(p.trim(), &crate::expand::names()).map_err(|e| e.message)?;
        let [chain] = chains.as_slice() else { return Err(ONE_ROW.into()) };
        let ([Expr::Op { op, args }], true) = (chain.exprs.as_slice(), chain.rels.is_empty()) else { return Err(ONE_ROW.into()) };
        // 抽象の f_n・a_n（定義の無い添字の付いた名前）は確かめず、定義が無いと言う（907）
        args.iter().try_for_each(crate::expand::undefined_terms_in)?;
        let r = match op.as_str() {
            "asymp" => asymptotic(args, params)?,
            "unif" => uniform(args, params)?,
            _ => tends(args, params)?,
        };
        results.push(r);
    }
    // π(x)（素数の個数の関数の書き方）は π·x と読む（D23）
    let pi = parts.iter().any(|p| {
        let squeezed: String = p.chars().filter(|c| !c.is_whitespace()).collect();
        squeezed.contains("π(") || squeezed.contains(",pi(") || squeezed.contains("(pi(")
    });
    if pi {
        crate::ellipsis::record_note(r"\pi(x)\ \text{を}\ \pi\cdot x\ \text{と読みました（素数の個数の関数ではありません）}".into());
    }
    let reading = if pi { "（π(x) を π·x と読みました）" } else { "" };
    let kind = match results.as_slice() {
        [(t, why)] => format!("{}: {why}{reading}", truth(*t)),
        [(a, wa), (b, wb)] => format!("{}: 左は{}（{wa}）、右は{}（{wb}）{reading}", truth(a == b), short_truth(*a), short_truth(*b)),
        _ => return Err(ONE_ROW.into()),
    };
    crate::expand::set_kind(kind);
    Ok(Plot::Multi(Vec::new()))
}

const ONE_ROW: &str = "∼（x → a）・⇉・→ の主張は、1 行にそれだけを書いてください（⇔ で 2 つを結ぶのはよい）";

fn truth(t: bool) -> &'static str {
    if t { "成り立つ（真）" } else { "成り立たない（偽）" }
}

fn short_truth(t: bool) -> &'static str {
    if t { "真" } else { "偽" }
}

/// 数の文（有効数字 4 桁で 1.000 のように桁をそろえる）
fn value_text(v: f64) -> String {
    if v.is_infinite() {
        return if v > 0.0 { "+∞".into() } else { "−∞".into() };
    }
    if v.abs() < 1e-12 {
        return "0".into();
    }
    format!("{v:.3}").replace('-', "−")
}

/// 極限の誤りのうち、極限が無い（主張は偽）とみなすもの
fn no_limit(e: &str) -> bool {
    e.contains("振動") || e.contains("一致しません")
}

/// 漸近等価 f ∼ g（x → a）
fn asymptotic(args: &[Expr], params: &Params) -> Result<(bool, String), String> {
    let (var, target, side, f, g) = match args {
        [Expr::Var(v), t, f, g] => (v, t, None, f, g),
        [Expr::Var(v), t, s, f, g] => (v, t, Some(s), f, g),
        _ => return Err("∼ の後ろの括弧には、(x → a) の形で変数と近づく先を書いてください".into()),
    };
    let mut largs = vec![target.clone()];
    largs.extend(side.cloned());
    let ratio = Expr::Bin(crate::parser::BinOp::Div, Box::new(f.clone()), Box::new(g.clone()));
    let lim = Expr::Binder { op: "lim".into(), var: var.clone(), args: largs, body: Box::new(ratio) };
    match crate::expand::expand(&lim, params).and_then(|e| value(&e, params)) {
        Ok(v) => Ok(((v - 1.0).abs() <= 1e-6, format!("f/g → {}", value_text(v)))),
        Err(e) if no_limit(&e) => Ok((false, format!("f/g の極限がありません（{e}）"))),
        Err(e) => Err(e),
    }
}

/// 数とパラメータの式の値（±∞ も）
fn value(e: &Expr, params: &Params) -> Result<f64, String> {
    let p = Program::compile_with(e, &[], params).map_err(|err| crate::eval::param_error(err.clone(), || err))?;
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    if out[0].im != 0.0 || out[0].re.is_nan() {
        return Err("値が実数になりません".into());
    }
    Ok(out[0].re)
}

/// 主張の x の範囲: 書いた [a, b] か、表示範囲（説明に足す文）
fn range(args: &[Expr], params: &Params) -> Result<(String, f64, f64, String), String> {
    match args {
        [Expr::Var(x), a, b] => {
            let (a, b) = (crate::expand::expand(a, params)?, crate::expand::expand(b, params)?);
            let (a, b) = (value(&a, params)?, value(&b, params)?);
            if !(a.is_finite() && b.is_finite() && a <= b) {
                return Err("x の範囲は、[0, 1] のような有限の区間にしてください".into());
            }
            Ok((x.clone(), a, b, String::new()))
        }
        [] => {
            let [x0, x1, ..] = crate::expand::view_box();
            Ok(("x".into(), x0, x1, format!("。x は表示範囲 [{}, {}]", value_text0(x0), value_text0(x1))))
        }
        _ => Err("⇉ の範囲は (x ∈ [a, b]) の形で書いてください".into()),
    }
}

/// 範囲の端の文（整数ならそのまま）
fn value_text0(v: f64) -> String {
    crate::limit::number_text(v)
}

/// 中身を、n と x の式に展開してコンパイルする（定義の無い a_n は誤り「a_n の定義がありません」）
fn compiled(e: &Expr, vars: &[&str], params: &Params) -> Result<Program, String> {
    let e = crate::expand::expand(e, params)?;
    Program::compile_with(&e, vars, params).map_err(|err| crate::eval::param_error(err.clone(), || err))
}

/// 一様収束 f_n ⇉ f
fn uniform(args: &[Expr], params: &Params) -> Result<(bool, String), String> {
    let [l, r, rest @ ..] = args else { return Err("⇉ の左右に式を書いてください".into()) };
    let (x, a, b, note) = range(rest, params)?;
    let fl = compiled(l, &["n", &x], params)?;
    let fr = compiled(r, &[&x], params)?;
    let xs: Vec<f64> = (0..SUP_POINTS).map(|k| a + (b - a) * k as f64 / (SUP_POINTS - 1) as f64).collect();
    let mut limit_vals = vec![C::new(0.0, 0.0); xs.len()];
    fr.eval_batch(&[&xs], &mut limit_vals);
    let mut sample = |ns: &[f64]| -> Result<Vec<f64>, String> {
        Ok(ns
            .iter()
            .map(|&n| {
                let col = vec![n; xs.len()];
                let mut out = vec![C::new(0.0, 0.0); xs.len()];
                fl.eval_batch(&[&col, &xs], &mut out);
                out.iter().zip(&limit_vals).map(|(p, q)| (p - q).norm()).fold(0.0, |m: f64, d| if d.is_nan() { f64::INFINITY } else { m.max(d) })
            })
            .collect())
    };
    // 格子の上の sup が n ごとに揺れる列（sin(nx)/n）は、`@lim` の $\sin n / n$ と同じく遠くの添字も見て決める（#361）
    match crate::limit::sequence_closed_form(&mut sample, "n", false, 1.0).and_then(|(_, report)| report.value()) {
        Ok(v) => Ok((v.abs() <= 1e-6, format!("sup|f_n − f| → {}{note}", value_text(v)))),
        Err(e) if no_limit(&e) => Ok((false, format!("sup|f_n − f| が 0 に近づきません（{e}）{note}"))),
        Err(e) => Err(e),
    }
}

/// 収束 a_n → a（座標を使えば、範囲の格子の各点で）
fn tends(args: &[Expr], params: &Params) -> Result<(bool, String), String> {
    let [l, r, rest @ ..] = args else { return Err("→ の左右に式を書いてください".into()) };
    let expanded = crate::expand::expand(l, params)?;
    let mut free = Vec::new();
    expanded.collect_vars(&mut free);
    free.retain(|n| n != "n" && !params.contains_key(n));
    if free.is_empty() && rest.is_empty() {
        let lim = Expr::Binder { op: "lim".into(), var: "n".into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(l.clone()) };
        let target = value(&crate::expand::expand(r, params)?, params)?;
        return match crate::expand::expand(&lim, params).and_then(|e| value(&e, params)) {
            Ok(v) => Ok((same(v, target), format!("極限 {}", value_text(v)))),
            Err(e) if no_limit(&e) => Ok((false, format!("極限がありません（{e}）"))),
            Err(e) => Err(e),
        };
    }
    let (x, a, b, note) = range(rest, params)?;
    let fl = compiled(l, &["n", &x], params)?;
    let fr = compiled(r, &[&x], params)?;
    // 収束を確かめられない点があっても、近づかない点が別にあれば偽（近づかない点を先に言う）
    let mut unsure: Option<String> = None;
    for k in 0..POINTWISE_POINTS {
        let at = a + (b - a) * k as f64 / (POINTWISE_POINTS - 1) as f64;
        let mut target = [C::new(0.0, 0.0)];
        fr.eval_batch(&[&[at]], &mut target);
        let mut sample = |ns: &[f64]| -> Result<Vec<f64>, String> {
            let col = vec![at; ns.len()];
            let mut out = vec![C::new(0.0, 0.0); ns.len()];
            fl.eval_batch(&[ns, &col], &mut out);
            Ok(out.into_iter().map(crate::limit::real_sample).collect())
        };
        let ok = match crate::limit::sequence_closed_form(&mut sample, "n", false, 1.0).and_then(|(_, report)| report.value()) {
            Ok(v) => target[0].im == 0.0 && same(v, target[0].re),
            Err(e) if no_limit(&e) => false,
            Err(e) => {
                unsure.get_or_insert(e);
                continue;
            }
        };
        if !ok {
            return Ok((false, format!("x = {} で近づきません{note}", crate::limit::number_text(at))));
        }
    }
    if let Some(e) = unsure {
        return Err(e);
    }
    Ok((true, format!("範囲の {POINTWISE_POINTS} 点で近づきます{note}")))
}

fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs()))
}
