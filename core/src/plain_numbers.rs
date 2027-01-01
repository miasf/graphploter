//! 定義を読まなくても値の決まる、数だけの文（`docs/perf/frames.md`）。
//!
//! 画面は、行を 1 つ描くたびに、媒介変数の範囲の両端（`0`・`2 pi`・`-4.5`）を [`crate::eval_range`] で数にする。そのたびに一覧の全部の定義を
//! 読み直していて、スライダーの 1 コマの半分より多くを使っていた。数と π と、前に付けた符号・括弧・割り算だけの文は、どの定義があっても同じ値になる。
//!
//! 定義で意味の変わりうる文は、ここでは決めない（None。今までの道）:
//! - 名前・関数・べき・2 つの数の間の和・差・積（`*`・`+` は、行で決めた演算の記号と同じ字）
//! - π を使う文で、一覧に π を自分で決める行（`pi(x,y)=x`）がありそうなとき
//! - 値が決まらないもの（`1/0`。誤りの文は今までの道が書く）

use crate::eval::Params;
use crate::parser::{written_tokens, Constant, Tok};
use std::cell::RefCell;
use std::collections::HashMap;

/// 覚えておく文の数。超えたら忘れて、また読む（答えは変わらない）
const KEEP: usize = 1024;

thread_local! {
    /// 文 → (値, π を使うか)
    static KNOWN: RefCell<HashMap<String, Option<(f64, bool)>>> = RefCell::new(HashMap::new());
}

/// 数だけの文か。使ってよいのは数・π・括弧・割り算と、文か括弧の初めの符号。π を使うかを返す
fn plain(source: &str) -> Option<bool> {
    let tokens = written_tokens(source).ok()?;
    let mut pi = false;
    let mut first = true;
    for t in &tokens {
        match &t.tok {
            Tok::Num(_) | Tok::RParen | Tok::Slash | Tok::Eof => {}
            Tok::Const(Constant::Pi) => pi = true,
            Tok::Plus | Tok::Minus if first => {}
            Tok::LParen => {}
            _ => return None,
        }
        first = t.tok == Tok::LParen;
    }
    Some(pi)
}

fn read(source: &str) -> Option<(f64, bool)> {
    let pi = plain(source)?;
    let (v, _) = crate::equation::eval_constant_with(source, &Params::new()).ok()?;
    Some((v, pi))
}

/// 一覧に、π を自分で決める行がありそうか（`pi(x,y)=x`・`pi=…`・`pi:G→H`）
fn owns_pi(definitions: &str) -> bool {
    definitions.lines().any(|l| {
        let l = l.trim_start();
        l.starts_with("pi") || l.starts_with('π') || l.contains("pi(") || l.contains("pi (") || l.contains("pi:") || l.contains("pi :") || l.contains('π')
    })
}

/// 定義にもスライダーにもよらない、数だけの文か（π も使わない）
pub(crate) fn literal(source: &str) -> bool {
    plain(source) == Some(false)
}

/// 数だけの文の値。定義 `definitions` で変わりうる文は None
pub(crate) fn value(source: &str, definitions: &str) -> Option<f64> {
    let known = KNOWN.with(|k| k.borrow().get(source).copied());
    let found = known.unwrap_or_else(|| {
        let new = read(source);
        if crate::effort::over() {
            return new;
        }
        KNOWN.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= KEEP {
                k.clear();
            }
            k.insert(source.to_string(), new);
        });
        new
    });
    found.filter(|(_, pi)| !pi || !owns_pi(definitions)).map(|f| f.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn numbers_and_pi() {
        for (src, want) in [
            ("0", 0.0),
            ("2 pi", 2.0 * PI),
            ("2pi", 2.0 * PI),
            ("-4.5", -4.5),
            ("- pi", -PI),
            ("-((pi)/(2))", -PI / 2.0),
            ("((3)/(4))", 0.75),
            ("-8 pi", -8.0 * PI),
            ("(-3)/(2)", -1.5),
            ("+1", 1.0),
        ] {
            assert_eq!(value(src, "f(x)=x^(2)").map(f64::to_bits), Some(want.to_bits()), "{src}");
        }
    }

    #[test]
    fn left_to_the_definitions() {
        // 名前・関数・べき・2 つの数の演算・決まらない値
        for src in ["a", "2a", "f(2)", "sqrt(2)", "2^(3)", "1+2", "3-1", "2*3", "1/0", "", "(", "e", "i"] {
            assert_eq!(value(src, ""), None, "{src}");
        }
        // 自分で決めた π
        assert_eq!(value("2 pi", "pi(x,y)=x"), None);
        assert_eq!(value("2 pi", "f(x)=x\n pi:G→H"), None);
        // π を使わない文は、そのまま
        assert_eq!(value("2", "pi(x,y)=x"), Some(2.0));
        // π を値として使うだけの行は、π を決めない
        assert_eq!(value("2 pi", "f(x)=sin(2 pi x)"), Some(2.0 * PI));
    }
}
