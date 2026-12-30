//! 誤りの文に、何を足せばよいかを添える（行を読み終えた後の、文だけの段。答えは変えない）。
//!
//! | 行 | 前の文 | 今の文 |
//! |---|---|---|
//! | $\lvert S_n\rvert=n^2$（$S_n$ の行が無い） | 変数 'n' はここでは使えません | $S_n$ が決まっていないことと、足す行の形 |
//! | $\sum_{k=1}^{10}k^2+k$ | 変数 'k' はここでは使えません | 同じ文に、和の中身が後ろの項 1 つだけなことと、括弧の付け方 |
//! | $\sum_{k=1}^{10}k^2+k=440$ | 反例だけ | 答えに、同じことの注 |
//! | $\lvert S_n\rvert=n^2$（$S_n=\{1,\dots,n\}$） | 'n' の値が決まらない | 同じ文に、スライダーか ∀ |

use crate::eval::Params;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;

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
        let index = s.chars(s.end(k + 2), s.start(end));
        let own = Scan::new(&index)?.names().iter().any(|n| n == v);
        // 番号の付いた数だけがある（初項だけの漸化式）なら、足りないのは別の行
        let starts = params.keys().any(|p| p.strip_prefix(a.as_str()).is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())));
        (own && !starts && !known.contains(a) && !params.contains_key(a) && crate::expand::seq_def(a).is_none() && !crate::expand::is_defined(a)).then(|| a.clone())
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
    if let Some(v) = unknown(&err) {
        if let Some(a) = undefined_family(source, v, params) {
            let (a, v) = (screen_name(&a), screen_name(v));
            return format!("{a}_{v} が決まっていません。数の列なら {a}_{v} = … の行を、集合の列なら {a}_{v} = {{…}} の行を足してください");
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

/// 真偽を答えた行で、和の番号と同じ文字が和の外にも残っていれば、その注を足す
pub(crate) fn remark(source: &str, params: &Params) {
    if !source.contains('@') || source.contains(['∀', '∃']) || source.contains("@forall") || source.contains("@exists") || !crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立")) {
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
