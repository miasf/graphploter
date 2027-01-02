//! 誤りの文に、何を足せばよいかを添える（行を読み終えた後の、文だけの段。答えは変えない）。
//!
//! | 行 | 前の文 | 今の文 |
//! |---|---|---|
//! | $\lvert S_n\rvert=n^2$（$S_n$ の行が無い） | 変数 'n' はここでは使えません | 同じ文に、対称群の個数 $n!$ と読んだことと、足す行の形 |
//! | $\sum_{k=1}^{10}k^2+k$ | 変数 'k' はここでは使えません | 同じ文に、和の中身が後ろの項 1 つだけなことと、括弧の付け方 |
//! | $\sum_{k=1}^{10}k^2+k=440$ | 反例だけ | 答えに、同じことの注 |
//! | $x^{2/3}+y^{2/3}=1$ | 弧 1 本だけで、わけが無い | 主値なので中身が負の所は描いていないことと、根号での書き方 |
//! | $\lvert S_n\rvert=n^2$（$S_n=\{1,\dots,n\}$） | 'n' の値が決まらない | 同じ文に、スライダーか ∀ |

use crate::equation::Plot;
use crate::eval::Params;
use crate::expand::{screen_name, Def};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};

/// 誤り「変数 'k' はここでは使えません…」の名前
fn unknown(err: &str) -> Option<&str> {
    let (name, rest) = err.strip_prefix("変数 '")?.split_once('\'')?;
    rest.starts_with(" はここでは使えません").then_some(name)
}

/// 番号 `v` の付いた、どこにも決まっていない名前 `S_(n)`
fn undefined_family(source: &str, v: &str, params: &Params) -> Option<String> {
    let s = Scan::new(source)?;
    let known = crate::expand::names();
    (0..s.len_tokens()).find_map(|k| {
        let Some(Tok::Var(a)) = s.tok(k) else { return None };
        if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
            return None;
        }
        let end = s.close(k + 2)?;
        // 組合せ・順列の C_n^r・P_n^r・A_n^r
        if matches!(a.as_str(), "C" | "P" | "A") && s.tok(end + 1) == Some(&Tok::Caret) {
            return None;
        }
        let index = s.chars(s.end(k + 2), s.start(end));
        let own = Scan::new(&index)?.names().iter().any(|n| n == v);
        // 番号を数で書いた行 a_1 = (1,2)・P_0 = (0,0) があれば、足りないのは n の値
        let listed = known.iter().any(|p| p.strip_prefix(a.as_str()).is_some_and(|r| { let r = r.trim_start_matches(['_', '(', '{']); !r.is_empty() && r.trim_end_matches([')', '}']).bytes().all(|b| b.is_ascii_digit()) }));
        // 番号の付いた数だけがある（初項だけの漸化式）なら、足りないのは別の行
        let starts = params.keys().any(|p| p.strip_prefix(a.as_str()).is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())));
        (own && !starts && !listed && !known.contains(a) && !params.contains_key(a) && crate::expand::seq_def(a).is_none() && !crate::expand::is_defined(a) && !crate::views::families::is_family(a)).then(|| a.clone())
    })
}

/// 文字 `v` を番号にする和・積の記号
fn bound_by(source: &str, v: &str) -> Option<&'static str> {
    let own = crate::views::written(v);
    [("@sum(", "Σ"), ("@sumset(", "Σ"), ("@prod(", "Π"), ("@prodset(", "Π")].into_iter().find_map(|(h, sign)| {
        source.match_indices(h).any(|(k, _)| {
            let rest = source[k + h.len()..].trim_start();
            rest.strip_prefix(own.trim()).is_some_and(|r| r.trim_start().starts_with([',', ';']))
        }).then_some(sign)
    })
}

fn outside(sign: &str, v: &str) -> String {
    let v = screen_name(v);
    format!("{sign} の中身は、すぐ後ろの項 1 つだけ（次の + か − の前まで）なので、{v} が {sign} の外に残っています。{v} の入る項を全部中に入れるなら、{sign} (…) のように括弧で囲んでください")
}

/// 誤りの文に、足りないものを添える
pub(crate) fn explain(source: &str, params: &Params, err: String) -> String {
    if let Some(t) = crate::worded::unread(source, &err) {
        return t;
    }
    if let Some(v) = unknown(&err) {
        if crate::textbook::permutations::free_letter().as_deref() == Some(v) {
            let v = screen_name(v);
            return format!("{err}。|S_{v}| は、{v} 次の対称群の元の個数 {v}! と読みました。{v} = 3 のような行（スライダー）を足すか、∀{v} ∈ ℕ (|S_{v}| = …) と書いてください。S_{v} を自分で決めるなら、S_{v} = … の行を足してください");
        }
        if let Some(a) = undefined_family(source, v, params) {
            let (a, v) = (screen_name(&a), screen_name(v));
            // 頭の文は、画面がスライダーのボタンに使う
            return format!("{err}。{a}_{v} が決まっていません。数の列なら {a}_{v} = … の行を、集合の列なら {a}_{v} = {{…}} の行を足してください");
        }
        if let Some(sign) = bound_by(source, v) {
            // 頭の文は、画面がスライダーのボタンに使う
            return format!("{err}。{}", outside(sign, v));
        }
    }
    if err.ends_with("の値が決まらないので、集合の個数を決められません") {
        if let Some((v, _)) = err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')) {
            let v = screen_name(v);
            return format!("{err}。{v} = 3 のような行（スライダー）を足すか、∀{v} ∈ ℕ (…) のように、どの {v} についての文かを書いてください");
        }
    }
    err
}

/// f(z) を 2 度書いた 2 つ目の行 `f(z)=z^k g(z)` にだけ出てくる g を、ほかの行（$g(0)=1$ など）を調べるときに使っているか。
/// g を決める行が無いので、g(0) を数の文字 g と 0 の積に読んで反例を答えないよう、足す行を言う
pub(crate) fn factor_without_a_row(src: &str, rows: &[String]) -> Result<(), String> {
    let lines: Vec<(String, &str)> = src.lines().filter_map(|l| l.split_once('=')).map(|(h, r)| (h.chars().filter(|c| !c.is_whitespace()).collect(), r)).collect();
    let known = crate::expand::names();
    for (k, (head, right)) in lines.iter().enumerate() {
        let Some((f, z)) = head.strip_suffix(')').and_then(|h| h.split_once('(')) else { continue };
        if z.contains(',') || !lines.iter().take(k).any(|(h, _)| h == head) {
            continue;
        }
        let Some(s) = Scan::new(right) else { continue };
        for i in 0..s.len_tokens() {
            let Some(Tok::Var(g)) = s.tok(i) else { continue };
            let applied = s.tok(i + 1) == Some(&Tok::LParen) && s.close(i + 1).is_some_and(|e| s.chars(s.end(i + 1), s.start(e)).trim() == z);
            if !applied || g == z || known.contains(g) || crate::expand::is_defined(g) {
                continue;
            }
            let own = crate::views::written(g);
            let own = own.trim();
            let given = |h: &String| h == own || h.starts_with(&format!("{own}("));
            // 2 つ目の行そのもの（g(0)≠0 を添えた形も）は、g を正則な関数と読む今までの道で
            let other = |r: &&String| r.split_once('=').is_none_or(|(h, _)| h.chars().filter(|c| !c.is_whitespace()).ne(head.chars()));
            let used = rows.iter().filter(other).any(|r| Scan::new(r).is_some_and(|s| (0..s.len_tokens()).any(|i| s.tok(i) == Some(&Tok::Var(g.clone())) && s.tok(i + 1) == Some(&Tok::LParen))));
            if used && !lines.iter().any(|(h, _)| given(h)) && !rows.iter().filter_map(|r| r.split_once('=')).any(|(h, _)| h.trim() == format!("{own}({z})")) {
                let (g, f, z) = (screen_name(g), screen_name(f), screen_name(z));
                return Err(format!("{g} を決める行がありません。{f}({z}) は前の行で決まっているので、{g}({z}) を {f}({z}) の割り算の形 {g}({z}) = … の行で足すか、値は lim で書いてください"));
            }
        }
    }
    Ok(())
}

/// 符号の変わる中身か: 座標 1 つの 1 次式（$x$・$x-1$・$-2x$）
fn changes_sign(e: &Expr) -> bool {
    match e {
        Expr::Var(v) => matches!(v.as_str(), "x" | "y" | "z"),
        Expr::Neg(a) => changes_sign(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => (changes_sign(a) && matches!(**b, Expr::Num(_))) || (changes_sign(b) && matches!(**a, Expr::Num(_))),
        Expr::Bin(BinOp::Mul, a, b) => matches!((&**a, &**b), (Expr::Num(c), e) | (e, Expr::Num(c)) if *c != 0.0 && changes_sign(e)),
        _ => false,
    }
}

/// 分母が奇数の分数の指数（約分した形。整数になるものと分母が偶数のものは無し）
fn odd_root(e: &Expr) -> Option<(i64, i64)> {
    let (e, sign) = if let Expr::Neg(a) = e { (&**a, -1) } else { (e, 1) };
    let Expr::Bin(BinOp::Div, a, b) = e else { return None };
    let (a, sign) = if let Expr::Neg(a) = &**a { (&**a, -sign) } else { (&**a, sign) };
    let (Expr::Num(p), Expr::Num(q)) = (a, &**b) else { return None };
    let whole = |v: f64| v.fract() == 0.0 && (1.0..1000.0).contains(&v);
    if !whole(*p) || !whole(*q) {
        return None;
    }
    let (p, q) = (*p as i64, *q as i64);
    let g = (1..=p.min(q)).rev().find(|g| p % g == 0 && q % g == 0)?;
    (q / g > 1 && q / g % 2 == 1).then_some((sign * p / g, q / g))
}

/// 式の中の、符号の変わる中身の分数乗。決めた関数の中も見る
fn half_power(e: &Expr, depth: u8) -> Option<(Expr, i64, i64)> {
    let found = std::cell::RefCell::new(None);
    e.rewrite(&|e| {
        if found.borrow().is_some() {
            return None;
        }
        let hit = match e {
            Expr::Bin(BinOp::Pow, a, b) if changes_sign(a) => odd_root(b).map(|(p, q)| ((**a).clone(), p, q)),
            Expr::Apply { name, primes: 0, args } if depth > 0 => match crate::expand::current_defs().get(name) {
                Some(Def::Function { args: own, body }) if own.len() == args.len() => {
                    half_power(&body.substitute(&|v| own.iter().position(|a| a == v).map(|k| args[k].clone())), depth - 1)
                }
                _ => None,
            },
            _ => None,
        };
        if hit.is_some() {
            *found.borrow_mut() = hit;
        }
        None
    });
    found.into_inner()
}

/// 実数のグラフ・陰関数の行に $x^{2/3}$ のような分数乗があれば、負の側を描いていないわけと、根号での書き方
fn half_drawn(source: &str, params: &Params, plot: &Plot) {
    // 範囲を書いた行（x > 0 など）は、書いた人が決めた範囲
    if !source.contains(['/', '(']) || !matches!(plot, Plot::Explicit { .. } | Plot::Implicit { from: None, .. }) || source.contains(['<', '>', '≤', '≥', '≠', '∈', '∣', '∀', '∃']) {
        return;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return };
    let exprs = || chains.iter().flat_map(|c| &c.exprs);
    if !exprs().all(|e| crate::eval::real_expression(e, params)) {
        return;
    }
    let Some((base, p, q)) = exprs().find_map(|e| half_power(e, 3)) else { return };
    let base = match &base {
        Expr::Var(v) => screen_name(v),
        _ => "(中身)".into(),
    };
    let inside = if p.abs() == 1 { base.clone() } else { format!("{base}^{}", p.abs()) };
    let root = format!("\\sqrt[{q}]{{{inside}}}");
    let written = if p < 0 { format!("1/{root}") } else { root };
    crate::expand::add_note(&format!("{base}^({p}/{q}) は主値で読むので、{}が負の所は実数にならず、描いていません。負の側も描くなら {written} と書いてください", if base.starts_with('(') { "中身".to_string() } else { format!("{base} ") }));
}

/// 真偽を答えた行で、和の番号と同じ文字が和の外にも残っていれば、その注を足す
pub(crate) fn remark(source: &str, params: &Params, plot: &Plot) {
    half_drawn(source, params, plot);
    if !source.contains('@') || source.contains(['∀', '∃']) || source.contains("@forall") || source.contains("@exists") || !crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()).starts_with("成り立") {
        return;
    }
    // 条件で書いた和 Σ_{d∣n} の番号は、集めた文字の中に残るので見分けられない
    if source.contains("@sumset(") || source.contains("@prodset(") {
        return;
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return };
    let mut free = Vec::new();
    chains.iter().flat_map(|c| &c.exprs).for_each(|e| e.collect_vars(&mut free));
    let left = free.iter().find_map(|v| bound_by(source, v).filter(|_| !params.contains_key(v) && !crate::expand::is_defined(v)).map(|s| (s, v.clone())));
    if let Some((sign, v)) = left {
        crate::expand::add_note(&outside(sign, &v));
    }
}
