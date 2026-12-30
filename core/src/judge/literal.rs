//! 文の中の数の、f64 に収まらない桁（誤った真偽の直し 1 の A5）。
//!
//! 式の数は f64 なので、$2^{53}$ を超える整数や桁の長い小数は、読んだときに丸められている。そのまま正確な値と見ると
//! $2^{64}=18446744073709551616$ が偽、$12345678901234567891=12345678901234567890$ が真になる。
//!
//! - 行の文字に桁が残っていれば、小さい整数の式（$a\cdot10^{12}+b$）に直して、正確に読む（[`restored`]）
//! - 同じ f64 になる違う数が 1 つの行にあれば、どちらか分からないので、近くの数とだけ読ませる
//! - 残った大きい数・長い数は、[`exact`] が None を返し、幅つきで読む

use std::collections::HashMap;

use crate::exact::num::{self, Int, Nat, Rat};
use crate::parser::{BinOp, Expr, Formula};

/// 正確な値と見る小数の、小数点より下の桁と、全部の桁
const PLACES: usize = 13;
const DIGITS: usize = 15;
/// 整数を分ける桁
const CHUNK: usize = 12;
/// f64 が全部の整数を表せる上限
const WHOLE: f64 = 9_007_199_254_740_992.0;

/// 書いた数がそのまま入っていると見てよい f64 の、正確な値
pub(crate) fn exact(v: f64) -> Option<Rat> {
    if v.abs() >= WHOLE {
        return None;
    }
    let r = num::rat_of_literal(v)?;
    if v.fract() == 0.0 {
        return Some(r);
    }
    let digits = format!("{}", v.abs()).trim_start_matches(['0', '.']).bytes().filter(u8::is_ascii_digit).count();
    (digits <= DIGITS && *r.denominator() <= Nat::from(10u8).pow(PLACES)).then_some(r)
}

/// 分数を、f64 に収まる整数だけの式に
pub(crate) fn written(r: &Rat) -> Expr {
    let d = Int::from(r.denominator().clone());
    let n = whole(r.numerator());
    if d == Int::ONE { n } else { Expr::Bin(BinOp::Div, Box::new(n), Box::new(whole(&d))) }
}

/// 整数を、f64 に収まる整数だけの式に
pub(super) fn whole(k: &Int) -> Expr {
    let small = |t: &str| Expr::Num(t.parse().unwrap_or(0.0));
    let text = k.to_string();
    let (minus, text) = text.strip_prefix('-').map_or((false, text.as_str()), |t| (true, t));
    let size = if text.len() <= DIGITS {
        small(text)
    } else {
        let head = (text.len() - 1) % CHUNK + 1;
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let step = Expr::Num(10f64.powi(CHUNK as i32));
        (head..text.len()).step_by(CHUNK).fold(small(&text[..head]), |acc, at| bin(BinOp::Add, bin(BinOp::Mul, acc, step.clone()), small(&text[at..at + CHUNK])))
    };
    match (minus, size) {
        (false, e) => e,
        (true, Expr::Num(v)) => Expr::Num(-v),
        (true, e) => Expr::Neg(Box::new(e)),
    }
}

/// 行の文字にある数の、f64 ごとの正確な値。違う数が同じ f64 になれば None
fn digits_of(source: &str) -> HashMap<u64, Option<Rat>> {
    let c: Vec<char> = source.chars().collect();
    let mut out: HashMap<u64, Option<Rat>> = HashMap::new();
    let mut k = 0;
    while k < c.len() {
        let name = k > 0 && (c[k - 1].is_alphanumeric() || c[k - 1] == '_' || c[k - 1] == '.');
        if !c[k].is_ascii_digit() || name {
            k += 1;
            continue;
        }
        let from = k;
        let run = |mut k: usize| {
            while c.get(k).is_some_and(char::is_ascii_digit) {
                k += 1;
            }
            k
        };
        k = run(k);
        let int: String = c[from..k].iter().collect();
        let mut frac = String::new();
        if c.get(k) == Some(&'.') && c.get(k + 1).is_some_and(char::is_ascii_digit) {
            let to = run(k + 1);
            frac = c[k + 1..to].iter().collect();
            k = to;
        }
        let (Ok(v), Ok(n)) = (format!("{int}.{frac}0").parse::<f64>(), format!("{int}{frac}").parse::<Int>()) else { continue };
        let r = Rat::from_parts(n, Nat::from(10u8).pow(frac.len()));
        out.entry(v.to_bits()).and_modify(|old| if old.as_ref() != Some(&r) { *old = None }).or_insert(Some(r));
    }
    out
}

/// 文にある数のうち、f64 の値からは正確に読めないものの、書いてある桁の値
pub(crate) fn lost_digits(source: &str) -> HashMap<u64, Option<Rat>> {
    let mut known = digits_of(source);
    known.retain(|bits, r| r.is_none() || exact(f64::from_bits(*bits)) != *r);
    known
}

/// 式の数が、どれも書いたとおりの値と見てよいか（桁の長い数・大きい数が無い）。式の計算で「同じ」と言う前に見る
pub(crate) fn faithful(e: &Expr) -> bool {
    let ok = std::cell::Cell::new(crate::expand::current_defs().digits.is_empty());
    e.rewrite(&|e| {
        if let Expr::Num(v) = e {
            ok.set(ok.get() && v.abs() < 1e9 && exact(*v).is_some());
        }
        None
    });
    ok.get()
}

/// 文の数が、どれも書いたとおりの値か（±∞ は端の印）。同じ f64 になる違う数のある行の数は [`restored`] が 16 桁の数にしてあるので、受けない
pub(super) fn faithful_formula(f: &Formula) -> bool {
    let ok = std::cell::Cell::new(crate::expand::current_defs().digits.is_empty());
    let _ = f.rewrite_exprs(&|e| {
        if let Expr::Num(v) = e {
            ok.set(ok.get() && (v.is_infinite() || exact(*v).is_some()));
        }
        None
    });
    ok.get()
}

/// 行の文字 `text` を読んだ式 `e` の、丸められた数を、書いてある桁に戻す。どの桁か分からなければ None
pub(crate) fn restored_expr(text: &str, e: &Expr) -> Option<Expr> {
    let known = lost_digits(text);
    if known.values().any(Option::is_none) {
        return None;
    }
    Some(e.rewrite(&|x| if let Expr::Num(v) = x { known.get(&v.to_bits())?.as_ref().map(written) } else { None }))
}

/// 行 `source` を読んだ式 `f` の、丸められた数を、書いてある桁に戻す
pub(crate) fn restored(source: &str, f: &Formula) -> Formula {
    // f64 のままで正確に読める数は、そのまま
    let known = lost_digits(source);
    if known.is_empty() {
        return f.clone();
    }
    f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            let Expr::Num(v) = x else { return None };
            Some(match known.get(&v.to_bits())? {
                Some(r) => written(r),
                // 隣の f64 は 16 桁以上なので、近くの数とだけ読まれる
                None => Expr::Num(v.next_up()),
            })
        }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(e: &Expr) -> Rat {
        match e {
            Expr::Num(v) => exact(*v).unwrap(),
            Expr::Neg(a) => -value(a),
            Expr::Bin(BinOp::Add, a, b) => value(a) + value(b),
            Expr::Bin(BinOp::Mul, a, b) => value(a) * value(b),
            Expr::Bin(BinOp::Div, a, b) => value(a) / value(b),
            _ => panic!("{e:?}"),
        }
    }

    #[test]
    fn long_integers_keep_every_digit() {
        for t in ["0", "-7", "999999999999999", "1000000000000000", "9007199254740993", "-18446744073709551616", "265252859812191058636308480000000", "1000000000000000000000000000001"] {
            let k: Int = t.parse().unwrap();
            assert_eq!(value(&whole(&k)), Rat::from(k), "{t}");
        }
    }

    #[test]
    fn only_numbers_that_survived_f64_are_exact() {
        for v in [0.0, 1.0, -0.5, 9_007_199_254_740_991.0, 0.0000000000001, 123.456] {
            assert!(exact(v).is_some(), "{v}");
        }
        for v in [9_007_199_254_740_992.0, 1e20, 0.1 + 0.2, 1.0f64.next_up(), std::f64::consts::PI, 123456.0f64.next_up()] {
            assert!(exact(v).is_none(), "{v}");
        }
    }

    #[test]
    fn two_numbers_with_the_same_f64_are_not_guessed() {
        let k = digits_of("x_12+12345678901234567891=12345678901234567890+1.5+a3");
        assert_eq!(k.get(&1.2345678901234567e19f64.to_bits()), Some(&None));
        assert_eq!(k.get(&1.5f64.to_bits()), Some(&Some(Rat::from_parts(Int::from(3), Nat::from(2u8)))));
        assert!(!k.contains_key(&12f64.to_bits()) && !k.contains_key(&3f64.to_bits()));
    }
}
