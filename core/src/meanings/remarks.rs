//! 読み方が形で決まらなかった記号に、いちばん普通の読み方で答えたことと、別の意味で使うときの書き方を 1 文で添える。
//!
//! 真か偽を答えた行だけ。注は行の文だけで決まる（スライダーを動かしても、行の数は変わらない）。もう同じ記号の注があれば足さない

use super::tight;
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Tok};

fn truth(kind: &str) -> bool {
    ["成り立つ（真）", "成り立たない（偽）", "一般には成り立たない（偽）", "いつでも成り立つ式ではありません（偽）"].iter().any(|h| kind.starts_with(h))
}

pub(super) fn read(source: &str, kind: &str, said: &[String], params: &Params) -> Option<String> {
    if !truth(kind) || source.contains('⦃') {
        return None;
    }
    let s = Scan::new(source)?;
    let known = |mark: &str| kind.contains(mark) || said.iter().any(|n| n.contains(mark));
    let whole = |k: usize| -> bool {
        // (数) だけの括弧
        s.tok(k) == Some(&Tok::LParen) && matches!(s.tok(k + 1), Some(Tok::Num(n)) if n.fract() == 0.0) && s.tok(k + 2) == Some(&Tok::RParen)
    };
    let t = tight(source);
    for k in 0..s.len_tokens() {
        match s.tok(k)? {
            // f²(x)（f は自分の関数）
            Tok::Var(f) if s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::Num(2.0)) && s.tok(k + 4) == Some(&Tok::RParen) && s.tok(k + 5) == Some(&Tok::LParen) && !params.contains_key(f) && crate::expand::is_defined(f) && f.len() == 1 => {
                if !known("² は") {
                    return Some(format!("{f}²(x) は値の 2 乗 {f}(x)² と読みました（合成なら ({f} ∘ {f})(x) と書いてください）"));
                }
            }
            Tok::Const(Constant::Pi) if whole(k + 1) && (k == 0 || !matches!(s.tok(k - 1), Some(Tok::Num(_)))) => {
                if known("素数の個数と読んでも") && !known("primepi") {
                    return Some("素数の個数だけを調べるなら primepi(x) と書いてください".into());
                }
                if !kind.starts_with("成り立つ（真）") && !known("π は") && !known("π(") {
                    return Some("π は円周率と読みました（x 以下の素数の個数なら primepi(x) と書いてください）".into());
                }
            }
            // 数のスライダー T のある行の Aᵀ
            Tok::Caret if s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(t)) if t == "T") && s.tok(k + 3) == Some(&Tok::RParen) && params.contains_key("T") && matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(a)) if a.len() == 1 && a.starts_with(|c: char| c.is_ascii_uppercase()) && !params.contains_key(a)) => {
                if !known("転置") {
                    return Some("Aᵀ は転置と読みました（数 T 乗なら、T をほかの文字にしてください）".into());
                }
            }
            Tok::Func(Func::Totient) if whole(k + 1) => {
                if !known("φ") {
                    return Some("φ(n) は、n 以下で n と互いに素な正の整数の個数と読みました（ほかの φ なら、φ(x) = … の行を足してください）".into());
                }
            }
            Tok::Func(Func::DivisorSigma) if whole(k + 1) => {
                if !known("σ") {
                    return Some("σ(n) は n の約数の和と読みました（ほかの σ なら、σ(x) = … の行を足してください）".into());
                }
            }
            Tok::Num(_) if s.tok(k + 1) == Some(&Tok::Bang) && s.tok(k + 2) == Some(&Tok::Bang) => {
                if !known("二重階乗") {
                    return Some("n!! は二重階乗（1 つおきの積）と読みました（階乗の階乗なら (n!)! と書いてください）".into());
                }
            }
            _ => {}
        }
    }
    // 数だけの log の等式。底 10 と自然対数で真偽が変わる
    let other = || -> Option<bool> {
        let (l, r) = source.split_once('=').filter(|(l, r)| !r.contains('=') && !l.ends_with(['<', '>']))?;
        let same = |l: &str, r: &str| Some((super::evaluated(l, params)? - super::evaluated(r, params)?).abs() < 1e-9);
        Some(same(l, r)? != same(&l.replace("log", "ln"), &r.replace("log", "ln"))?)
    };
    let bare = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Func(Func::Log10)));
    if bare && s.names().is_empty() && !t.contains("ln") && !known("log") && other() == Some(true) {
        return Some("log は底 10 と読みました（底が e なら ln、2 なら log₂ と書いてください）".into());
    }
    None
}
