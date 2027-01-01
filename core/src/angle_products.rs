//! 三角関数の後ろに、括弧と角の文字を並べた書き方 $\sin(2k+1)x$・$\cos\left(n+\frac12\right)\theta$・$\sin(n+1)\pi x$。
//!
//! フーリエ級数の本では $\sin((2k+1)x)$ のこと。括弧の中が番号の文字（n, k など）と数の和だけで、すぐ後ろに角の文字（x, t, θ, φ）か
//! $\pi$、それらの分数（$\sin(2k+1)\frac{\pi x}L$）があるときだけ、積ではなく角の全体と読む。$\sin(x)x$・$\sin(2)x$・$\sin(a+b)x$ と、$\cdot$ を書いた $\sin(n+1)\cdot x$ は、今までどおり積

use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};

thread_local! {
    /// 読む行を書き直したか（行の注に書く）
    static READ: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

const NUMBERS: [&str; 6] = ["n", "k", "m", "j", "l", "N"];
const ANGLES: [&str; 6] = ["x", "t", "theta", "phi", "varphi", "u"];

/// 書き直した行（当てはまる所が無ければ None）
fn read(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Func(Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh))) {
            continue;
        }
        // sin²(n+1)x
        let open = match s.tok(k + 1) {
            Some(Tok::Caret) if s.tok(k + 2) == Some(&Tok::LParen) => s.close(k + 2)? + 1,
            Some(Tok::Caret) => k + 3,
            _ => k + 1,
        };
        if s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(open) else { continue };
        let inside = open + 1..end;
        let number = |j: usize| matches!(s.tok(j), Some(Tok::Var(v)) if NUMBERS.contains(&v.as_str()));
        let plain = inside.clone().all(|j| number(j) || matches!(s.tok(j), Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::RParen)));
        if !plain || !inside.clone().any(number) || !inside.clone().any(|j| matches!(s.tok(j), Some(Tok::Plus | Tok::Minus))) {
            continue;
        }
        let pi = |j: usize| matches!(s.tok(j), Some(Tok::Const(Constant::Pi)));
        // 積分・∀・微分の変数 y も、角の文字（名前を替えても、同じ読み方）
        let bound = |v: &String| !NUMBERS.contains(&v.as_str()) && (0..s.len_tokens()).any(|j| matches!(s.tok(j), Some(Tok::Op(o)) if matches!(o.as_str(), "int" | "forall" | "diff")) && s.tok(j + 1) == Some(&Tok::LParen) && s.tok(j + 2) == Some(&Tok::Var(v.clone())));
        let letter = |j: usize| matches!(s.tok(j), Some(Tok::Var(v)) if ANGLES.contains(&crate::views::unwritten(v).as_str()) || bound(v));
        let mut next = end + 1;
        while pi(next) {
            next += 1;
        }
        // 分数 ((πx)/(L)): π か角の文字のある、和でない比
        let share = |open: usize| {
            let close = s.close(open)?;
            let whole = s.tok(open + 1) == Some(&Tok::LParen) && s.close(open + 1).is_some_and(|c| s.tok(c + 1) == Some(&Tok::Slash) && (open + 1..c).any(|j| pi(j) || letter(j)));
            let plain = (open + 1..close).all(|j| matches!(s.tok(j), Some(Tok::Var(_) | Tok::Num(_) | Tok::Const(_) | Tok::LParen | Tok::RParen | Tok::Slash | Tok::Star)));
            (whole && plain).then_some(close)
        };
        let last = if letter(next) {
            next
        } else if let Some(close) = (s.tok(next) == Some(&Tok::LParen)).then(|| share(next)).flatten() {
            close
        } else if next > end + 1 {
            next - 1
        } else {
            continue;
        };
        // 関数の値 x(t)・べき x²・添字 x_1 は、積のまま
        if matches!(s.tok(last + 1), Some(Tok::LParen | Tok::Caret | Tok::Prime | Tok::Sub)) {
            continue;
        }
        out += &s.chars(from, s.start(open));
        out += &format!("({})", s.chars(s.start(open), s.end(last)));
        from = s.end(last);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 一覧と読む行を書き直す（変わった一覧）
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    if rows.first().is_none_or(|r| r.trim() != "0") {
        READ.set(false);
    }
    let hint = |l: &str| (l.contains("sin") || l.contains("cos") || l.contains("tan")) && l.contains(')');
    for r in rows.iter_mut().filter(|r| hint(r)) {
        if let Some(new) = read(r) {
            *r = new;
            READ.set(true);
        }
    }
    let mut changed = false;
    let lines: Vec<String> = src.lines().map(|l| if hint(l) { read(l).inspect(|_| changed = true) } else { None }.unwrap_or_else(|| l.to_string())).collect();
    changed.then(|| lines.join("\n"))
}

/// 書き直した行の注
pub(crate) fn note() {
    if READ.get() {
        crate::expand::add_note("sin(n+1)x の形は、角の全体 sin((n+1)x) と読みました。積なら sin(n+1)·x と書いてください");
    }
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn angles_after_a_bracket() {
        for (from, to) in [
            ("y= sin (2k+1)x", "y= sin ((2k+1)x)"),
            ("cos ((n+((1)/(2))))theta", "cos (((n+((1)/(2))))theta)"),
            ("((sin (2k+1) pi x)/(2k+1))", "((sin ((2k+1) pi x))/(2k+1))"),
            ("sin ^(2)(n+1)x", "sin ^(2)((n+1)x)"),
            ("cos (n+1) pi =(-1)^(n+1)", "cos ((n+1) pi) =(-1)^(n+1)"),
            ("@int(y,0,pi)(cos (n+1)y cos ny)", "@int(y,0,pi)(cos ((n+1)y) cos ny)"),
            ("sin (2k+1)((pi x)/(L))", "sin ((2k+1)((pi x)/(L)))"),
        ] {
            assert_eq!(read(from).as_deref(), Some(to), "{from}");
        }
        for same in ["sin (x)x", "sin (2)x", "sin (a+b)x", "sin (n+1)*x", "sin (n+1)x^(2)", "sin (n)x", "sin ((n+1)x)", "sin (x+n)x", "sin (n+1)x(t)", "sin (n+1)((n)/(2))", "sin (n+1)y", "@sum(k,1,n) sin (n+1)k", "sin (n+1)(x+1)", "sin (n+1)((x+1)/(2))"] {
            assert_eq!(read(same), None, "{same}");
        }
    }
}
