//! 同じ書き方の、もう 1 つのふつうの読み。今までの読みで偽になった行だけを読み直す。
//!
//! | 書き方 | 今までの読み | もう 1 つの読み |
//! |---|---|---|
//! | $\pi(100)=25$ | 円周率と数の積 | $x$ 以下の素数の個数 |
//! | $A-B=\{1\}$（$A$・$B$ は集合） | 元どうしの差の集合 | 差集合 $A\setminus B$ |
//! | $\operatorname{ord}_7(2)=3$（添字が素数） | $p$ で割り切れる回数 | $p$ を法とする位数 |
//! | $e^2=9$（上に $e=3$ の行） | 自然対数の底 | 上の行で決めた数 |
//! | $1\frac12=\frac12$ | 帯分数 | 積 $1\times\frac12$（答えは変えず、注だけ） |
//!
//! どれも、読み直して**真と決まったとき**だけ使う。どちらの読みでも偽なら、そう注に書く

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};
use crate::textbook::Sheet;

/// 読み直し方 1 つ
pub(super) struct Way {
    pub src: String,
    pub row: String,
    /// 真になったときの断り
    pub why: String,
    /// 答えは変えずに、真になることだけを注に書く読みの、注の文
    pub aside: Option<String>,
    /// どちらの読みでも偽のときの注
    pub both: Option<String>,
}

impl Way {
    fn new(src: String, row: String, name: &str, read: &str, usual: &str) -> Way {
        Way { src, row, why: format!("{name} は、{read}と読みました（{usual}と読むと、成り立ちません）"), aside: None, both: Some(format!("{name} を、{read}と読んでも、成り立ちません")) }
    }
}

/// 字の位置 `from..to` を `new` に替えた文
fn replaced(text: &str, mut at: Vec<(usize, usize, &str)>) -> String {
    at.sort_by_key(|a| std::cmp::Reverse(a.0));
    let mut chars: Vec<char> = text.chars().collect();
    for (from, to, new) in at {
        chars.splice(from..to, new.chars());
    }
    chars.into_iter().collect()
}

/// $\pi(100)$ の $\pi$ を、素数の個数の関数に。積 $2\pi(3)$ や、括弧の付かない $\pi$ がある行は読まない
fn primes(text: &str) -> Option<String> {
    if !text.contains("pi") {
        return None;
    }
    let s = Scan::new(text)?;
    let mut at = Vec::new();
    for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Const(Constant::Pi))) {
        let alone = k.checked_sub(1).is_none_or(|b| matches!(s.tok(b), Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::LParen | Tok::Comma)));
        let close = (s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1)).flatten();
        // 中身は数だけ: π(g²+x²) は円周率の積
        let number = close.is_some_and(|c| (k + 2..c).all(|j| matches!(s.tok(j), Some(Tok::Num(_) | Tok::Caret | Tok::LParen | Tok::RParen))));
        // π(x)x・π(3)² は、円の式
        let ended = close.is_some_and(|c| matches!(s.tok(c + 1), None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::RParen | Tok::Comma)));
        if !alone || !ended || !number {
            return None;
        }
        at.push((s.start(k), s.end(k), " primepi"));
    }
    (!at.is_empty()).then(|| replaced(text, at))
}

/// 集合の名前か、並べて書いた集合の間の − を ∖ に
fn differences(text: &str) -> Option<String> {
    if !text.contains('-') {
        return None;
    }
    // 画面の変換は、元 1 つの {1} を小数部分と読む。集合と引き算・比べる側は集合
    let own = listed(text);
    let text = own.as_str();
    let s = Scan::new(text)?;
    let set = |k: usize| matches!(s.tok(k), Some(Tok::Var(n)) if crate::expand::set_as_written(n).is_some());
    let at: Vec<(usize, usize, &str)> = (1..s.len_tokens())
        .filter(|k| s.tok(*k) == Some(&Tok::Minus))
        .filter(|k| (set(k - 1) || s.tok(k - 1) == Some(&Tok::Sym('⦄'))) && (set(k + 1) || s.tok(k + 1) == Some(&Tok::Sym('⦃'))))
        .map(|k| (s.start(k), s.end(k), "∖"))
        .collect();
    (!at.is_empty()).then(|| replaced(text, at))
}

/// `@fracpart(1)` を `⦃1⦄` に
fn listed(text: &str) -> String {
    const HEAD: &str = "@fracpart(";
    let Some(k) = text.find(HEAD) else { return text.into() };
    let inner = &text[k + HEAD.len() - 1..];
    let Some(end) = crate::views::set_of_sets::matching(inner) else { return text.into() };
    format!("{}⦃{}⦄{}", &text[..k], &inner[1..end], listed(&inner[end + 1..]))
}

/// 自分で決めた $e$。`value` は、名前 `{e}`（スライダー）か、決めた行の右辺（画面では、$e=3$ の行はスライダーにならない）
fn own_base(text: &str, value: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let at: Vec<(usize, usize, &str)> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Const(Constant::E))).map(|k| (s.start(k), s.end(k), value)).collect();
    (!at.is_empty()).then(|| replaced(text, at))
}

/// 特殊関数の名前を自分で決めた行 $\operatorname{erf}(x)=x$ がある $\operatorname{erf}(2)=2$: その行の関数に。
/// $\sin x=x$ のような初等関数の行は、方程式なので読まない
fn own_function(src: &str, row: &str) -> Option<(String, String, String)> {
    use crate::functions::Func;
    let head = |l: &str| -> Option<(Func, String)> {
        let s = Scan::new(l)?;
        match (s.tok(0)?, s.tok(1)?, s.tok(2)?, s.tok(3)?, s.tok(4)?) {
            (Tok::Func(f), Tok::LParen, Tok::Var(v), Tok::RParen, Tok::Rel(crate::parser::Rel::Eq)) if v.len() == 1 && matches!(f, Func::Erf | Func::Erfc | Func::Gamma | Func::Zeta | Func::Digamma) => Some((*f, s.chars(0, s.end(0)))),
            _ => None,
        }
    };
    let (f, name) = src.lines().filter(|l| l.trim() != row.trim()).find_map(head)?;
    let put = |t: &str| -> Option<String> {
        let s = Scan::new(t)?;
        let at: Vec<(usize, usize, &str)> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Func(f))).map(|k| (s.start(k), s.end(k), "{ownfn}")).collect();
        (!at.is_empty()).then(|| replaced(t, at).replace("{ownfn} (", "{ownfn}("))
    };
    let lines: Vec<String> = src.lines().map(|l| put(l).unwrap_or_else(|| l.to_string())).collect();
    Some((name, lines.join("\n"), put(row)?))
}

/// 帯分数 `@mixed(1,1,2)` を、整数と分数の積に
fn multiplied(text: &str) -> Option<(String, String)> {
    const HEAD: &str = "@mixed(";
    let (mut out, mut rest, mut first) = (String::new(), text, None);
    while let Some(k) = rest.find(HEAD) {
        let end = rest[k..].find(')')? + k;
        let parts: Vec<&str> = rest[k + HEAD.len()..end].split(',').map(str::trim).collect();
        let [a, b, c] = parts.as_slice() else { return None };
        out.push_str(&rest[..k]);
        out.push_str(&format!("(({a})*(({b})/({c})))"));
        first.get_or_insert_with(|| format!("{a} × {b}/{c}"));
        rest = &rest[end + 1..];
    }
    Some((out + rest, first?))
}

/// 数 $e$ を決める行 $e=3$ の右辺（数の式だけ）
fn named_e(line: &str) -> Option<&str> {
    let right = line.trim_start().strip_prefix('e')?.trim_start().strip_prefix('=')?.trim();
    let s = Scan::new(right)?;
    // 置換 e=(1 2) は数でない
    let pair = (1..s.len_tokens()).any(|k| matches!((s.tok(k - 1), s.tok(k)), (Some(Tok::Num(_)), Some(Tok::Num(_)))));
    (s.len_tokens() > 0 && !pair && s.names().is_empty() && !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(Constant::E) | Tok::Rel(_) | Tok::Op(_))))).then_some(right)
}

pub(super) fn ways(src: &str, row: &str) -> Vec<Way> {
    let mut out = Vec::new();
    if !row.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return out;
    }
    if let Some(t) = primes(row) {
        out.push(Way::new(src.into(), t, "π(x)", "x 以下の素数の個数", "円周率との積"));
    }
    if let Some(t) = differences(row) {
        let lines: Vec<String> = src.lines().map(|l| differences(l).unwrap_or_else(|| l.to_string())).collect();
        out.push(Way::new(lines.join("\n"), t, "集合の −", "差集合 A∖B ", "元どうしの差 a − b の集合"));
    }
    if row.contains("{ord}_") {
        let params = Params::new();
        let lines: Vec<String> = src.lines().map(String::from).collect();
        let own = [row.to_string()];
        if let Ok(Some(t)) = crate::textbook::number_theory::orders_modulo(row, &Sheet::new(&params, &lines, &own)) {
            out.push(Way::new(src.into(), t, "ord_p(a)", "p を法とする位数（aᵏ ≡ 1 となる最小の正の整数 k）", "p で割り切れる回数"));
        }
    }
    if named_e(row).is_some() {
        // e=3 の行そのもの: 比べた相手と、下の行での使い方
        let aside = Some("e は、自然対数の底と比べました。この行で e を決めたと読むなら、下の e のある行は、自然対数の底では成り立たないときに、この行の値で読み直します".to_string());
        out.push(Way { src: src.into(), row: "1=1".into(), why: String::new(), aside, both: None });
    } else {
        let line = src.lines().find_map(named_e).map(|v| format!("({v})"));
        let value = if crate::expand::is_slider("e") { Some("{e}".to_string()) } else { line };
        if let Some(t) = value.and_then(|v| own_base(row, &v)) {
            out.push(Way::new(src.into(), t, "e", "ほかの行で決めた数", "自然対数の底"));
        }
    }
    if let Some((name, lines, t)) = own_function(src, row) {
        out.push(Way::new(lines, t, &name, "ほかの行で決めた関数", "決まった名前の特殊関数"));
    }
    if let Some((t, first)) = multiplied(row) {
        let aside = Some(format!("帯分数でなく積 {first} と読むと、成り立ちます。積のときは、間に × か · を書いてください"));
        out.push(Way { src: src.into(), row: t, why: String::new(), aside, both: None });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_counting_function_is_read() {
        assert_eq!(primes("pi (100)=25").map(|t| t.replace(' ', "")).as_deref(), Some("primepi(100)=25"));
        for t in ["2 pi (3)=6", "pi (3)^(2)=9", "pi =3", "pi (2)+ pi =3"] {
            assert_eq!(primes(t), None, "{t}");
        }
    }

    #[test]
    fn a_mixed_number_as_a_product() {
        assert_eq!(multiplied("@mixed(1,1,2) =((1)/(2))").unwrap().0, "((1)*((1)/(2))) =((1)/(2))");
        assert!(multiplied("x=1").is_none());
    }

    #[test]
    fn a_single_element() {
        assert_eq!(listed("A∖B= @fracpart(1)"), "A∖B= ⦃1⦄");
    }
}
