//! 名前を決めた行を忘れている行の誤りに、その名前を添える（文だけの段。答えは変えない）。
//!
//! $z=u(x,y)$（$u$ の行が無い）は、$u$ を数の文字と読んで掛けるので「ベクトルの等式・不等式は、両側を同じ成分の数のベクトルにしてください」と
//! 言っていた。計算の途中で出た誤りには、どの名前が決まっていないかが書いていない。ここで行の全体を見て、決めた行の無い名前を足す。
//! 誤りの文がもう名前か、足りないものを言っていれば、何もしない。

use crate::eval::Params;
use crate::expand::screen_name;
use crate::parser::Expr;

thread_local! {
    /// 一覧の行の、左側（最初の = ∼ ∈ ⇔ : の前）に出てくる名前。定義は読む途中で書き直されるので、書いたままの文から取る
    static WRITTEN: std::cell::RefCell<(usize, Vec<String>)> = const { std::cell::RefCell::new((0, Vec::new())) };
}

thread_local! {
    /// 今読んでいる行の、書いたままの文（ほかの段が答えに替える前。[`graph_without_a_row`] が 1 度だけ使う）
    static ROW: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// 一覧を読んでいる間の印（中でもう一度読む小さな一覧で、名前を上書きしない）
pub(crate) struct Reading;

impl Drop for Reading {
    fn drop(&mut self) {
        WRITTEN.with(|w| w.borrow_mut().0 -= 1);
    }
}

/// 一覧 `src` を読み始める。行 `row` そのものは数えない
pub(crate) fn reading(src: &str, row: Option<&String>) -> Reading {
    WRITTEN.with(|w| {
        let mut w = w.borrow_mut();
        if w.0 == 0 {
            let left = |l: &str| crate::generic::Scan::new(l.split(['=', '∼', '∈', '⇔', ':']).next().unwrap_or("")).map(|s| s.names()).unwrap_or_default();
            ROW.with(|r| *r.borrow_mut() = row.cloned());
            w.1 = src.lines().filter(|l| row.is_none_or(|r| r.trim() != l.trim())).flat_map(left).collect();
        }
        w.0 += 1;
    });
    Reading
}

/// 行を読む間の印（読む途中でほかの段が小さな一覧を入れても、名前を上書きしない）
pub(crate) fn hold() -> Reading {
    WRITTEN.with(|w| w.borrow_mut().0 += 1);
    Reading
}

/// 足した文の頭（画面は、この後ろを先に出す。`web/src/lib/rowTrouble.ts`）
pub const HEAD: &str = "。なお、";

/// もう、足りないもの・直し方を言っている文の言葉
const SAID: [&str; 8] = ["決まって", "決まり", "定義", "ありません", "はここでは使えません", "行を足", "決められません", "次元を"];

/// 座標・媒介変数・角度・よく使う定数の文字。決めた行が無くても、そのまま使える
fn free_to_use(v: &str) -> bool {
    crate::equation::coord_index(v).is_some() || crate::equation::is_param_var(v) || matches!(v, "theta" | "phi" | "r" | "s" | "i" | "j" | "k" | "e" | "d" | "I" | "E" | "pi" | "rho" | "lambda")
}

/// 式に残る文字のうち、どの行も決めていないもの（出てきた順。読めない行は None）
fn undefined(source: &str, params: &Params) -> Option<Vec<String>> {
    let known = crate::expand::names();
    let chains = crate::parser::parse_system_with(source, &known).ok()?;
    let (mut vars, mut bound) = (Vec::new(), Vec::new());
    for c in &chains {
        c.exprs.iter().for_each(|e| e.collect_vars(&mut vars));
        // 定義の行の左辺 `A(s) = …`・`a_(n) = …`・`T = …` の名前と引数
        match c.exprs.as_slice() {
            [Expr::Var(v), _, ..] => bound.push(v.clone()),
            [Expr::Index { name, index }, _, ..] => {
                bound.push(name.clone());
                index.collect_vars(&mut bound);
            }
            [e @ Expr::Apply { .. }, _, ..] => e.collect_vars(&mut bound),
            [e, _, ..] if crate::expand::definition_line(e).is_some() => e.collect_vars(&mut bound),
            _ => {}
        }
    }
    // (T_a f)(x)=… は T を決める行、n(A∪B)=… の n は個数: 行の頭で引数か番号の付いた名前は言わない
    let text = source.trim_start_matches(['(', ' ']);
    let head: String = text.chars().take_while(|c| c.is_alphanumeric()).collect();
    if text[head.len()..].starts_with(['_', '(']) {
        bound.push(head);
    }
    // 2 文字以上の名前（Var・id）は、計算エンジンの言葉のことがあるので言わない
    let plain = |v: &str| v.starts_with(|c: char| c.is_ascii_alphabetic()) && v.chars().skip(1).all(|c| c.is_ascii_digit());
    // 媒介変数の字でも、z=u(x,y) のように引数を 2 つ以上付ければ関数
    let called = |v: &str| source.match_indices(&format!("{v}(")).any(|(k, h)| !source[..k].ends_with(char::is_alphanumeric) && source[k + h.len()..].split(')').next().is_some_and(|a| a.contains(',')));
    let written = WRITTEN.with(|w| w.borrow().1.clone());
    vars.retain(|v| {
        plain(v) && !written.contains(v) && !bound.contains(v) && !known.contains(v) && !params.contains_key(v) && (!free_to_use(v) || called(v)) && !crate::expand::is_defined(v) && crate::expand::seq_def(v).is_none() && !crate::views::families::is_family(v)
    });
    Some(vars)
}

/// いちばん外の読みの始めに、書いたままの行を取り出す
pub(crate) fn own_row() -> Option<String> {
    WRITTEN.with(|w| w.borrow().0 == 0).then(|| ROW.with(|r| r.borrow_mut().take())).flatten()
}

/// グラフの行 $y=\log|f(x-b)|$ で、$b$ の行を忘れているのに「偽」と答えたとき（上の $y=\dots$ の行を条件と読んで、$b$ に数を入れた反例）、足りない文字の誤り
pub(crate) fn graph_without_a_row(row: &str, params: &Params, kind: &str) -> Option<String> {
    if !kind.contains("成り立たない（偽）") || row.contains(['∀', '∃', '⇒', '⇔', '∣', '⦃']) || row.contains("@forall") || row.contains("@exists") {
        return None;
    }
    let (left, right) = row.split_once('=')?;
    let y = left.trim();
    if !matches!(y, "x" | "y" | "z") || right.contains('=') || crate::generic::Scan::new(right)?.names().iter().any(|n| n == y) {
        return None;
    }
    let v = undefined(row, params)?.into_iter().next()?;
    Some(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"))
}

/// 誤りの文 `err` に、決めた行の無い名前を足す
pub(crate) fn explain(source: &str, params: &Params, err: String) -> String {
    if SAID.iter().any(|w| err.contains(w)) || source.contains(['∀', '∃', '@', '∣']) {
        return err;
    }
    let Some(names) = undefined(source, params) else { return err };
    // 誤りの文が、その名前のことを言っている
    let told = |v: &str| {
        let n = screen_name(v);
        err.match_indices(&n).any(|(k, _)| !err[..k].ends_with(|c: char| c.is_ascii_alphanumeric()) && !err[k + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
    };
    let Some(first) = names.first().filter(|v| !told(v)) else { return err };
    let all = names.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join(", ");
    let called = source.contains(&format!("{}(", crate::views::written(first).trim()));
    let first = screen_name(first);
    format!("{err}{HEAD}{all} を決めた行がありません。{first}{} = … の行を足してください", if called { "(x)" } else { "" })
}
