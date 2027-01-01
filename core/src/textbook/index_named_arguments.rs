//! 番号によく使う文字を引数にした関数の族 $P_n(k)=k(k-1)^{n-1}$（彩色多項式など）の定義で、引数の名前を替える。
//!
//! 番号つきの関数を読む段は、$k$・$m$ の引数を 2 つ目の番号の掛け算と見て受けず、$P_3(2)$ は決めた式でなくルジャンドル多項式の値
//! （$Q_3(2)$ は「変数 k は使えません」）になっていた。引数は束縛された文字なので、名前を替えても同じ定義

use crate::generic::{written, Scan};
use crate::parser::{Rel, Tok};

/// 一覧の行を書き直す。これから読む行そのものは、書いたまま
pub(crate) fn open(src: &str, rows: &[String]) -> Option<String> {
    if !src.contains(")(") {
        return None;
    }
    let mut changed = false;
    let out: Vec<String> = src
        .lines()
        .map(|l| {
            // これから読む行が同じ引数の文字を使っていれば（$F_3(k)=k(k-1)^2$）、そのまま
            let own = rows.iter().any(|r| r.trim() == l.trim() || ["k", "m", "l", "j"].iter().any(|a| r.contains(&format!(")({a})")) && l.contains(&format!(")({a})="))));
            match renamed(l.trim()).filter(|_| !own) {
                Some(new) => {
                    changed = true;
                    new
                }
                None => l.to_string(),
            }
        })
        .collect();
    changed.then(|| out.join("\n"))
}

fn renamed(l: &str) -> Option<String> {
    let s = Scan::new(l)?;
    let var = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.as_str()) } else { None };
    // 名前 _(番号)(引数)=
    let (name, index, arg) = (var(0)?, var(3)?, var(6)?);
    let shape = s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen) && s.tok(4) == Some(&Tok::RParen) && s.tok(5) == Some(&Tok::LParen) && s.tok(7) == Some(&Tok::RParen) && s.tok(8) == Some(&Tok::Rel(Rel::Eq));
    if !shape || !matches!(arg, "k" | "m" | "l" | "j") || index == arg || name == arg {
        return None;
    }
    let names = s.names();
    let fresh = ["t", "a", "s", "u", "b"].into_iter().find(|f| !names.iter().any(|n| n == f))?;
    let (mut out, mut last) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|k| var(*k) == Some(arg)) {
        out += &s.chars(last, s.start(k));
        out += &format!(" {} ", written(fresh));
        last = s.end(k);
    }
    Some(out + &s.chars(last, s.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_argument_is_renamed() {
        let squeezed = |l: &str| renamed(l).map(|t| t.replace(' ', ""));
        assert_eq!(squeezed("P_(n)(k)=k(k-1)^(n-1)").as_deref(), Some("P_(n)(t)=t(t-1)^(n-1)"));
        assert_eq!(squeezed("P_(n)(k)=k t^(n)").as_deref(), Some("P_(n)(a)=at^(n)"));
        assert_eq!(squeezed("P_(n)(x)=x^(n)"), None);
    }
}
