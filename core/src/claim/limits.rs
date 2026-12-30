//! 極限で確かめる主張の行（文書 21 の RD14・D23）。latex.ts が 1 行にそれだけの形で渡す:
//!
//! - 漸近等価 `@asymp(x, a, f, g)`（`f \sim g \quad (x \to a)`。向きつきは `@asymp(x, a, ±1, f, g)`）: $\lim_{x\to a} f/g = 1$ か。
//!   説明に「f/g → 1.000」、偽ならその極限の値
//! - 一様収束 `@unif(f_n, f)`・`@unif(f_n, f, x, a, b)`（`f_n \rightrightarrows f`・`(x \in [a, b])`・`(\text{unif.})`）:
//!   $\sup_x \lvert f_n(x) - f(x)\rvert \to 0$（$n \to \infty$）か。x の範囲が無ければ表示範囲（説明に書く）
//! - 収束 `@tends(a_n, a)`・`@tends(f_n, f, x, a, b)`（`\lim` の外の `a_n \to a`）: $n \to \infty$ の極限か。座標を使えば範囲の格子の各点で
//!
//! 答えは 4 通り（[`Seen`]）: 式の計算（[`crate::exact`]・[`crate::limits_state`]）で極限が決まれば真・偽。番号や x の点の見本（一様収束の山は細かく追う。
//! `limits/peaks.rs`）でしか調べていないときは、近づいても「真」でなく「調べた点では成り立つ」、違う値に見えても「決められません」と言う
//! （$\lfloor n/10^6\rfloor$ は、調べた番号で全部 0）。
//!
//! 2 つを `⇔` で結んだ行は、両方の真偽が同じなら真。極限は今の `@lim` の道（`limit.rs`）で求める

mod peaks;

use crate::equation::Plot;
use crate::eval::{Params, Program};
use crate::parser::{parse_system_with, BinOp, Expr};
use num_complex::Complex64 as C;

const HEADS: [&str; 3] = ["@asymp(", "@unif(", "@tends("];
/// 主張の答え
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    True,
    /// 調べた点では成り立つ（すべての点では決められない）
    Sampled,
    False,
    /// 決められない
    Unknown,
}

impl From<bool> for Seen {
    fn from(t: bool) -> Seen {
        if t { Seen::True } else { Seen::False }
    }
}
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
        let counted = counting(p.trim());
        let chains = parse_system_with(&counted, &crate::expand::names()).map_err(|e| e.message)?;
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
    // ∞ へ近づく変数そのものでない π(x) は、π·x と読む（D23）
    let pi = parts.iter().any(|p| {
        let squeezed: String = counting(p).chars().filter(|c| !c.is_whitespace()).collect();
        squeezed.contains("π(") || squeezed.contains(",pi(") || squeezed.contains("(pi(")
    });
    if pi {
        crate::ellipsis::record_note(r"\pi(x)\ \text{を}\ \pi\cdot x\ \text{と読みました（素数の個数の関数ではありません）}".into());
    }
    let reading = if pi { "（π(x) を π·x と読みました）" } else { "" };
    let kind = match results.as_slice() {
        [(t, why)] => format!("{}: {why}{reading}", truth(*t)),
        [(a, wa), (b, wb)] => {
            let both = match (a, b) {
                // 同じ主張どうし
                _ if parts[0].trim() == parts[1].trim() => Seen::True,
                (Seen::Unknown, _) | (_, Seen::Unknown) => Seen::Unknown,
                (Seen::Sampled, Seen::False) | (Seen::False, Seen::Sampled) => Seen::False,
                (Seen::Sampled, _) | (_, Seen::Sampled) => Seen::Sampled,
                _ => (a == b).into(),
            };
            format!("{}: 左は{}（{wa}）、右は{}（{wb}）{reading}", truth(both), short_truth(*a), short_truth(*b))
        }
        _ => return Err(ONE_ROW.into()),
    };
    crate::expand::set_kind(kind);
    Ok(Plot::Multi(Vec::new()))
}

/// $x\to\infty$ の漸近等価の中の $\pi(x)$ を、素数の個数に
fn counting(text: &str) -> String {
    let var = text.trim().strip_prefix("@asymp(").and_then(|t| t.split_once(',')).filter(|(_, rest)| rest.trim_start().starts_with('∞')).map(|(v, _)| v.trim());
    var.map_or_else(|| text.to_string(), |v| crate::views::landau::counting_text(text, Some(v)))
}

const ONE_ROW: &str = "∼（x → a）・⇉・→ の主張は、1 行にそれだけを書いてください（⇔ で 2 つを結ぶのはよい）";

fn truth(t: Seen) -> &'static str {
    match t {
        Seen::True => "成り立つ（真）",
        Seen::Sampled => "調べた点では成り立つ",
        Seen::False => "成り立たない（偽）",
        Seen::Unknown => "真か偽か、数値では決められません",
    }
}

fn short_truth(t: Seen) -> &'static str {
    match t {
        Seen::True => "真",
        Seen::Sampled => "調べた点では真",
        Seen::False => "偽",
        Seen::Unknown => "不明",
    }
}

/// 数の文（有効数字 4 桁で 1.000 のように桁をそろえる）
pub(crate) fn value_text(v: f64) -> String {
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
fn asymptotic(args: &[Expr], params: &Params) -> Result<(Seen, String), String> {
    let (var, target, side, f, g) = match args {
        [Expr::Var(v), t, f, g] => (v, t, None, f, g),
        [Expr::Var(v), t, s, f, g] => (v, t, Some(s), f, g),
        _ => return Err("∼ の後ろの括弧には、(x → a) の形で変数と近づく先を書いてください".into()),
    };
    let mut largs = vec![target.clone()];
    largs.extend(side.cloned());
    // 数論の和・関数は、数値の比でなく、証明された定理から（文書 36 の RG9）
    match crate::views::landau::equivalent(var, target, f, g, params) {
        Some(Ok((t, why))) => return Ok((t.into(), why)),
        Some(Err(why)) => return Ok((Seen::Unknown, why)),
        None => {}
    }
    let ratio = Expr::Bin(BinOp::Div, Box::new(f.clone()), Box::new(g.clone()));
    let lim = Expr::Binder { op: "lim".into(), var: var.clone(), args: largs, body: Box::new(ratio) };
    match crate::expand::expand(&lim, params).and_then(|e| value(&e, params)) {
        Ok(v) => {
            let one = Expr::Num(1.0);
            if let Some(o) = super::sign_between(&lim, &one) {
                return Ok((o.is_eq().into(), format!("f/g → {}", target_text(v, 1.0, o.is_eq()))));
            }
            let toward = side.map_or(0, |s| if s.is_minus_one() { -1 } else { 1 });
            let Expr::Binder { body, .. } = &lim else { return Err(ONE_ROW.into()) };
            Ok(settled(body, var, target, toward, &one, 1.0, v, "f/g →", params))
        }
        Err(e) if no_limit(&e) => Ok((Seen::False, format!("f/g の極限がありません（{e}）"))),
        // 数値では決まらない比（∞/∞ になる $n!/(\sqrt{2\pi n}(\frac ne)^n)$）は、厳密の道で（文書 36 の RG3）
        Err(e) => {
            use crate::views::landau::{exact_limit, Limit};
            let Expr::Binder { body, .. } = &lim else { return Err(e) };
            let toward = side.map_or(0, |s| if s.is_minus_one() { -1 } else { 1 });
            match exact_limit(body, var, target, toward, params) {
                Limit::Value(v) => {
                    let t = super::sign_of_difference(&lim, &Expr::Num(1.0), params).map_or(same(v, 1.0), |o| o.is_eq());
                    Ok((t.into(), format!("f/g → {}", target_text(v, 1.0, t))))
                }
                Limit::Infinite(up) => Ok((Seen::False, format!("f/g → {}", if up { "+∞" } else { "−∞" }))),
                _ => Err(e),
            }
        }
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

/// 終わりの無い範囲 $x\in\mathbb R$・$x\in[0,\infty)$（書いたときだけ）
fn endless_range(args: &[Expr], params: &Params) -> Option<(String, f64, f64, String)> {
    let [Expr::Var(x), a, b] = args else { return None };
    let end = |e: &Expr| match e.infinity_sign() {
        Some(s) => Some(f64::from(s) * f64::INFINITY),
        None => crate::expand::expand(e, params).and_then(|e| value(&e, params)).ok(),
    };
    let (a, b) = (end(a)?, end(b)?);
    (a < b && !(a.is_finite() && b.is_finite())).then(|| (x.clone(), a, b, String::new()))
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
fn uniform(args: &[Expr], params: &Params) -> Result<(Seen, String), String> {
    let [l, r, rest @ ..] = args else { return Err("⇉ の左右に式を書いてください".into()) };
    let (x, a, b, note) = match endless_range(rest, params) { Some(r) => r, None => range(rest, params)? };
    // 端と停留点の値の極限が式で決まれば、それで
    match crate::expand::uniform_gap(l, r, &x, [a, b], params) {
        Some(0.0) => return Ok((Seen::True, format!("sup|f_n − f| → 0{note}"))),
        Some(v) => return Ok((Seen::False, format!("sup|f_n − f| → {}{note}", value_text(v)))),
        None => {}
    }
    if let Some(why) = crate::expand::uniform_away(l, r, &x, [a, b], params) {
        return Ok((Seen::False, format!("{why}{note}")));
    }
    // 終わりの無い範囲は、点を並べて調べきれない
    if !(a.is_finite() && b.is_finite()) {
        return Ok((Seen::Unknown, "x の範囲に終わりが無く、sup|f_n − f| の極限を式の計算で求められません".into()));
    }
    let fl = compiled(&at_integers(l), &["n", &x], params)?;
    let fr = compiled(r, &[&x], params)?;
    // 番号 n での |f_n − f|
    let gap = |n: f64, xs: &[f64]| -> Vec<f64> {
        let col = vec![n; xs.len()];
        let (mut p, mut q) = (vec![C::new(0.0, 0.0); xs.len()], vec![C::new(0.0, 0.0); xs.len()]);
        fl.eval_batch(&[&col, xs], &mut p);
        fr.eval_batch(&[xs], &mut q);
        p.iter().zip(&q).map(|(p, q)| (p - q).norm()).collect()
    };
    let peaks = peaks::Peaks::new(a, b, &gap);
    let mut sample = |ns: &[f64]| -> Result<Vec<f64>, String> { Ok(ns.iter().map(|&n| peaks.sup(n, &gap)).collect()) };
    // 格子の上の sup が n ごとに揺れる列（sin(nx)/n）は、`@lim` の $\sin n / n$ と同じく遠くの添字も見て決める（#361）
    match crate::limit::sequence_closed_form(&mut sample, "n", false, 1.0).and_then(|(_, report)| report.value()) {
        Ok(v) if v.abs() <= 1e-6 => Ok((Seen::Sampled, format!("sup|f_n − f| → 0（x の標本点で調べた。すべての点で成り立つかは決められません）{note}"))),
        Ok(v) => Ok((if steady(l) && steady(r) { Seen::False } else { Seen::Unknown }, format!("sup|f_n − f| → {}{note}", value_text(v)))),
        Err(e) if no_limit(&e) => Ok((Seen::False, format!("sup|f_n − f| が 0 に近づきません（{e}）{note}"))),
        Err(e) => Err(e),
    }
}

/// 収束 a_n → a（座標を使えば、範囲の格子の各点で）
fn tends(args: &[Expr], params: &Params) -> Result<(Seen, String), String> {
    let [l, r, rest @ ..] = args else { return Err("→ の左右に式を書いてください".into()) };
    // 書いたままの式（`at_integers` は余りの関数を入れる）
    let written = l;
    let l = &at_integers(l);
    let mut free = Vec::new();
    // 番号の付いた数列 a_n は、番号の決まらないまま開けない（極限の中で開く）
    let numbered = matches!(l, Expr::Index { index, .. } if **index == Expr::Var("n".into()));
    if numbered { l.clone() } else { crate::expand::expand(l, params)? }.collect_vars(&mut free);
    free.retain(|n| n != "n" && !params.contains_key(n));
    if free.is_empty() && rest.is_empty() {
        let lim = Expr::Binder { op: "lim".into(), var: "n".into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(l.clone()) };
        let target = value(&crate::expand::expand(r, params)?, params)?;
        return match crate::expand::expand(&lim, params).and_then(|e| value(&e, params)) {
            Ok(v) => {
                // 厳密の道で極限と行き先の差の符号が分かれば、それで決める（10⁻⁹ → 0 は偽）
                if let Some(order) = super::sign_between(&lim, r) {
                    let shown = if order.is_eq() { target } else { v };
                    return Ok((order.is_eq().into(), format!("極限 {}", target_text(shown, target, order.is_eq()))));
                }
                Ok(settled(written, "n", &Expr::Num(f64::INFINITY), 0, r, target, v, "極限", params))
            }
            Err(e) if no_limit(&e) => {
                // 大きい数・場合分けのある列の揺れは、調べた番号の間だけのことかもしれない（$\sin(n)e^{-n/10^8}$）
                if !steady(written) {
                    return Ok((Seen::Unknown, "調べた番号では揺れていて、その先の動きは分かりません".into()));
                }
                let Ok(p) = compiled(l, &["n"], params) else { return Ok((Seen::False, format!("極限がありません（{e}）"))) };
                let stays = stays_at(target, &|ns: &[f64]| {
                    let mut out = vec![C::new(0.0, 0.0); ns.len()];
                    p.eval_batch(&[ns], &mut out);
                    out
                });
                Ok(if stays { (Seen::True, format!("極限 {}", value_text(target))) } else { (Seen::False, format!("極限がありません（{e}）")) })
            }
            Err(e) => Err(e),
        };
    }
    let (x, a, b, note) = range(rest, params)?;
    // 文字 x の範囲ごとの極限が式で決まれば、それで
    if let Some(answer) = pointwise(l, r, &x, [a, b], false, params) {
        return Ok((answer.0, format!("{}{note}", answer.1)));
    }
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
            Err(e) if no_limit(&e) => {
                target[0].im == 0.0
                    && stays_at(target[0].re, &|ns: &[f64]| {
                        let col = vec![at; ns.len()];
                        let mut out = vec![C::new(0.0, 0.0); ns.len()];
                        fl.eval_batch(&[ns, &col], &mut out);
                        out
                    })
            }
            Err(e) => {
                unsure.get_or_insert(e);
                continue;
            }
        };
        if !ok {
            let seen = if steady(written) { Seen::False } else { Seen::Unknown };
            return Ok((seen, format!("x = {} で近づきません{note}", crate::limit::number_text(at))));
        }
    }
    if let Some(e) = unsure {
        return Err(e);
    }
    Ok((Seen::Sampled, format!("範囲の {POINTWISE_POINTS} 点で近づきます（すべての点で成り立つかは決められません）{note}")))
}

/// 端を除いたどの点でも `l` が `r` に近づくと、式の計算で分かるか（端は測度 0 なので、ほとんど至る所の収束にはこれで足りる）
pub(crate) fn inside_by_formula(l: &Expr, r: &Expr, x: &str, span: [f64; 2], params: &Params) -> bool {
    pointwise(l, r, x, span, true, params).is_some_and(|a| a.0 == Seen::True) || settles_on(l, r, x, span, params)
}

/// $a<x<b$ のどの点でも、ある番号から先はずっと $l=r$（幅の縮む区間の上の関数 $n\,1_{(0,1/n)}$）
fn settles_on(l: &Expr, r: &Expr, x: &str, [a, b]: [f64; 2], params: &Params) -> bool {
    use crate::parser::{Chain, Formula, Rel, SetE};
    let point = |e: &Expr| e.substitute(&|v| (v == x).then(|| Expr::Var("x′".into())));
    let same = Formula::Chain(Chain { exprs: vec![point(l), point(r)], rels: vec![Rel::Eq], pos: vec![0, 0] });
    let quant = |exists: bool, var: &str, range: SetE, body: Formula| Formula::Quant { exists, var: var.into(), range: Some(Box::new(range)), body: Box::new(body) };
    let tail = SetE::Interval { lo: Expr::Var("N′".into()), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
    let far = quant(false, "n", SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(tail)), same);
    let all = quant(false, "x′", SetE::Interval { lo: Expr::Num(a), hi: Expr::Num(b), lo_open: true, hi_open: true }, quant(true, "N′", SetE::Numbers('ℕ'), far));
    crate::expand::isolated(|| crate::judge::truth(&all, params)) == Some(true)
}

/// 関数の列（番号 `n` と `x` の式）の一様収束・各点の収束の、式の計算での答えと理由（`views/lebesgue/converge.rs` から）
pub(crate) fn by_formula(l: &Expr, r: &Expr, x: &str, span: [f64; 2], uniform: bool, params: &Params) -> Option<(bool, String)> {
    if uniform {
        return match crate::expand::uniform_gap(l, r, x, span, params) {
            Some(v) => Some((v == 0.0, format!("sup|f_n − f| → {}", value_text(v)))),
            None => crate::expand::uniform_away(l, r, x, span, params).map(|why| (false, why)),
        };
    }
    pointwise(l, r, x, span, false, params).map(|(s, why)| (s == Seen::True, why))
}

/// 点ごとの収束 $\forall x\in[a,b],\ \lim l=r$ の、式の計算での答え
fn pointwise(l: &Expr, r: &Expr, x: &str, [a, b]: [f64; 2], open: bool, params: &Params) -> Option<(Seen, String)> {
    use crate::parser::{Chain, Formula, Rel, SetE};
    // 一様に近づけば、どの点でも近づく
    if crate::expand::uniform_gap(l, r, x, [a, b], params) == Some(0.0) {
        return Some((Seen::True, "範囲の全部で、一様に近づきます".into()));
    }
    let lim = Expr::Binder { op: "lim".into(), var: "n".into(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(l.clone()) };
    let body = Formula::Chain(Chain { exprs: vec![lim, r.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] });
    let range = SetE::Interval { lo: Expr::Num(a), hi: Expr::Num(b), lo_open: open, hi_open: open };
    let whole = Formula::Quant { exists: false, var: x.into(), range: Some(Box::new(range)), body: Box::new(body) };
    let told = crate::exact::with_work_limit(crate::limits_state::eval::WORK, || crate::expand::isolated(|| crate::limits_state::pointwise::judged(&whole, params))).0?;
    let rest = |head: &str| told.strip_prefix(head).map(|t| t.trim_start_matches('。').to_string());
    rest("成り立つ（真）").map(|t| (Seen::True, format!("{t}近づきます"))).or_else(|| rest("成り立たない（偽）").map(|t| (Seen::False, t)))
}

/// 数で見た値 `v` の極限を、式の計算で確かめた答え。決まらなければ、近い値は「調べた点では」、違う値は「決められない」
#[allow(clippy::too_many_arguments)]
fn settled(body: &Expr, var: &str, to: &Expr, side: i8, r: &Expr, target: f64, v: f64, head: &str, params: &Params) -> (Seen, String) {
    use crate::views::landau::{exact_limit, Limit};
    let gap = Expr::Bin(BinOp::Sub, Box::new(body.clone()), Box::new(r.clone()));
    let text = |t: bool| format!("{head} {}", target_text(if t { target } else { v }, target, t));
    if target.is_infinite() {
        return match exact_limit(body, var, to, side, params) {
            Limit::Infinite(up) => (((target > 0.0) == up).into(), format!("{head} {}", if up { "+∞" } else { "−∞" })),
            Limit::Value(w) => (Seen::False, format!("{head} {}", value_text(w))),
            _ if v == target => (Seen::Sampled, text(true)),
            _ => (Seen::Unknown, format!("調べた点までの値からは、{head} {} に見えます", value_text(v))),
        };
    }
    match exact_limit(&gap, var, to, side, params) {
        Limit::Value(w) if w == 0.0 => (Seen::True, text(true)),
        Limit::Value(w) => (Seen::False, format!("{head} {}", target_text(target + w, target, false))),
        Limit::Infinite(up) => (Seen::False, format!("{head} {}", if up { "+∞" } else { "−∞" })),
        _ if same(v, target) => (Seen::Sampled, format!("{}（見積もり。ちょうど等しいかは決められません）", text(true))),
        _ => (Seen::Unknown, format!("調べた点までの値からは、{head} {} に見えます", value_text(v))),
    }
}

/// 調べた番号の先でも同じ動きをすると見てよい式か（場合分け・$\lfloor\ \rfloor$・とても大きい数・小さい数が無い）
pub(crate) fn steady(e: &Expr) -> bool {
    !super::doubt::broken(e) && super::doubt::ordinary(e, 1e4)
}

/// 数値で求めた極限 `a` が `b` と言えるか（±∞ は、同じ ±∞ だけ）
fn same(a: f64, b: f64) -> bool {
    a == b || (a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-6 * (1.0 + a.abs().max(b.abs())))
}

/// 極限の値の文。行き先と違うのに同じ文になるときは、差も書く
fn target_text(v: f64, target: f64, same: bool) -> String {
    let t = value_text(v);
    if same || t != value_text(target) && !(target == 0.0 && t.trim_start_matches('−') == "0.000") { t } else { format!("{t}（極限との差 {}）", super::tiny_text(v - target)) }
}

/// どの番号でも、丸めの差のほかは `target` のままか（$\sin n\pi$ の値は 0 と $10^{-16}$ を行き来するので、そのままだと「振動」に見える）
fn stays_at(target: f64, terms: &dyn Fn(&[f64]) -> Vec<C>) -> bool {
    let ns: Vec<f64> = (1..=64).map(f64::from).chain((7..=40).flat_map(|k| (0..8).map(move |j| 2f64.powi(k) + f64::from(j)))).collect();
    target.is_finite() && terms(&ns).iter().all(|v| (v - target).norm() <= 1e-14 * (1.0 + target.abs()))
}

/// 番号 $n$ は整数なので、$\sin$・$\cos$・$\tan$ の中の $\frac pqn\pi$ を $\frac{pn\bmod2q}q\pi$ に直した式。
/// そのまま計算すると、大きい $n$ で丸めが育って $\sin n\pi$ が 0 から離れる
pub(crate) fn at_integers(e: &Expr) -> Expr {
    use crate::functions::Func;
    use crate::parser::Constant;
    /// 和の項（真なら符号が逆）
    fn terms<'a>(e: &'a Expr, minus: bool, out: &mut Vec<(&'a Expr, bool)>) {
        match e {
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                terms(a, minus, out);
                terms(b, minus != (*op == BinOp::Sub), out);
            }
            Expr::Neg(a) => terms(a, !minus, out),
            _ => out.push((e, minus)),
        }
    }
    /// 積の、整数の分子・分母と、π・n の数
    fn turn(e: &Expr) -> Option<(f64, f64, u32, u32)> {
        match e {
            Expr::Num(v) if v.fract() == 0.0 && *v != 0.0 && v.abs() <= 1e6 => Some((*v, 1.0, 0, 0)),
            Expr::Const(Constant::Pi) => Some((1.0, 1.0, 1, 0)),
            Expr::Var(v) if v == "n" => Some((1.0, 1.0, 0, 1)),
            Expr::Neg(a) => turn(a).map(|(p, q, i, j)| (-p, q, i, j)),
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((p, q, i, j), (r, s, k, l)) = (turn(a)?, turn(b)?);
                Some((p * r, q * s, i + k, j + l))
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let ((p, q, i, j), (r, s, 0, 0)) = (turn(a)?, turn(b)?) else { return None };
                Some((p * s, q * r, i, j))
            }
            _ => None,
        }
    }
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    e.rewrite(&|x| {
        let Expr::Call(f @ (Func::Sin | Func::Cos | Func::Tan), args) = x else { return None };
        let [arg] = &args[..] else { return None };
        let mut parts = Vec::new();
        terms(arg, false, &mut parts);
        let mut hit = false;
        let mut sum: Option<Expr> = None;
        for (t, minus) in parts {
            let made = match turn(t) {
                Some((p, q, 1, 1)) if p.abs() <= 1e6 && q.abs() <= 1e6 => {
                    hit = true;
                    let (p, q) = if q < 0.0 { (-p, -q) } else { (p, q) };
                    let left = Expr::Call(Func::Mod, vec![bin(BinOp::Mul, Expr::Num(p), Expr::Var("n".into())), Expr::Num(2.0 * q)]);
                    bin(BinOp::Mul, bin(BinOp::Div, left, Expr::Num(q)), Expr::Const(Constant::Pi))
                }
                _ => t.clone(),
            };
            sum = Some(match (sum, minus) {
                (None, false) => made,
                (None, true) => Expr::Neg(Box::new(made)),
                (Some(s), false) => bin(BinOp::Add, s, made),
                (Some(s), true) => bin(BinOp::Sub, s, made),
            });
        }
        if hit { Some(Expr::Call(*f, vec![sum?])) } else { None }
    })
}
