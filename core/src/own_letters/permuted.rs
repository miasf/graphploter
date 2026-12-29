//! 置換の名前に使う $\pi$（検算 qa9）: $\pi=(1\ 3)$・$\pi=\begin{pmatrix}1&2&3\\2&3&1\end{pmatrix}$ の行がある一覧と、
//! $\pi$ を動かす行 $\sum_{\pi\in S_3}\operatorname{sgn}(\pi)$・$\forall\pi\in S_4$・$\{\pi\in S_3\mid\dots\}$。
//!
//! 円周率のままだと、$\sigma\pi=\pi\sigma$ が数の積として「真」になる。ここでふつうの名前 `{pi}` に替えて、後は置換の道に任せる。
//!
//! - 置換を決めた行があれば、一覧の中の π はその置換。ただし、数の後ろの $2\pi$・$\frac{\pi}{3}$・$\sin\pi$ の π は円周率のまま
//! - 動かす行の π は、その行の中だけ
//! - $\pi=3$ のような、置換でない右辺は今までどおり（円周率と 3 の等式）

use super::Opened;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

const PI: Tok = Tok::Const(Constant::Pi);

fn whole(t: Option<&Tok>) -> bool {
    matches!(t, Some(Tok::Num(v)) if v.fract() == 0.0 && *v >= 1.0)
}

/// 字句 `at` から、置換を書いた積 $(1\ 3)$・$(1\ 2)(3\ 4)$・2 行の書き方が続くなら、その後ろの字句
fn written(s: &Scan, at: usize) -> Option<usize> {
    let mut k = at;
    while k < s.len_tokens() {
        let end = s.close(k)?;
        let inside = k + 1..end;
        let ok = match s.tok(k)? {
            // 巡回: 番号を空白だけで並べる
            Tok::LParen => inside.len() >= 2 && inside.clone().all(|j| whole(s.tok(j))),
            // 2 行: 番号と区切りだけで、行の区切りは 1 つ
            Tok::LMat => {
                let rows = s.chars(s.start(k + 1), s.start(end));
                let row = |t: &str| t.split(',').map(|v| v.trim().parse::<usize>().ok()).collect::<Option<Vec<_>>>();
                let rows: Option<Vec<Vec<usize>>> = rows.split(';').map(row).collect();
                let full = |r: &[usize]| r.len() >= 2 && (1..=r.len()).all(|v| r.contains(&v));
                rows.is_some_and(|r| r.len() == 2 && r[0].len() == r[1].len() && r.iter().all(|r| full(r)))
            }
            _ => false,
        };
        if !ok {
            return None;
        }
        k = end + 1;
    }
    (k > at).then_some(k)
}

/// 置換を決める行 $\pi=(1\ 3)$ か
fn defines(line: &str) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    s.tok(0) == Some(&PI) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && written(&s, 2) == Some(s.len_tokens())
}

/// 対称群 $S_3$・$S_n$・$\mathfrak S_3$ の字句か
fn symmetric(t: Option<&Tok>) -> bool {
    matches!(t, Some(Tok::Var(v)) if ["S", "frak_S"].iter().any(|n| v.strip_prefix(n).is_some_and(|r| r.bytes().all(|b| b.is_ascii_digit()))))
}

/// この行が π を動かすか: `@sumset(pi; pi∈S_3)`・`@forall(pi∈S_3)`・`⦃pi∣(pi∈S_3)∧…⦄`
fn moves(s: &Scan) -> bool {
    (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&PI) && s.tok(k + 1) == Some(&Tok::Sym('∈')) && symmetric(s.tok(k + 2))).any(|k| {
        s.around(k).iter().any(|&o| {
            let first = s.tok(o + 1) == Some(&PI);
            let binder = o > 0 && matches!(s.tok(o - 1), Some(Tok::Op(n)) if matches!(n.as_str(), "sumset" | "prodset" | "forall" | "exists" | "unique"));
            first && (binder || s.tok(o) == Some(&Tok::Sym('⦃')) && s.tok(o + 2) == Some(&Tok::Sym('∣')))
        })
    })
}

/// 円周率と読む所か: 係数の後ろ・分数の上・関数の中
fn number(s: &Scan, k: usize) -> bool {
    // 番号を入れた 2π(1) は、置換の値
    if s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3) && (whole(s.tok(k + 2)) || matches!(s.tok(k + 2), Some(Tok::Const(Constant::I))) || matches!(s.tok(k + 2), Some(Tok::Var(v)) if matches!(v.as_str(), "j" | "k" | "l" | "m" | "n"))) {
        return false;
    }
    let coefficient = k > 0 && matches!(s.tok(k - 1), Some(Tok::Num(_)));
    let before = |o: usize| o.checked_sub(1).and_then(|j| s.tok(j));
    let ratio = s.tok(k + 1) == Some(&Tok::Slash) || s.tok(k + 1) == Some(&Tok::RParen) && s.around(k).first().is_some_and(|&o| o + 1 == k) && s.tok(k + 2) == Some(&Tok::Slash);
    let inside = matches!(before(k), Some(Tok::Func(f)) if *f != Func::Sign)
        || s.around(k).iter().any(|&o| matches!(before(o), Some(Tok::Func(f)) if !matches!(f, Func::Sign | Func::Abs)) && !matches!(s.tok(k + 1), Some(Tok::LParen)));
    coefficient || ratio || inside
}

fn renamed(line: &str, all: bool) -> Option<String> {
    let s = Scan::new(line)?;
    let bound = moves(&s);
    if !(all || bound) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&PI) && !number(&s, k)) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str("{pi}");
        from = s.end(k);
    }
    if from == 0 {
        return None;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 一覧 `src` と、これから読む行 `rows` を書き直す（置換の π が無ければ None）
pub(super) fn open(src: &str, rows: &mut [String]) -> Option<Opened> {
    let lines = || src.lines().chain(rows.iter().map(String::as_str)).filter(|l| l.contains("pi"));
    let all = lines().filter(|l| l.trim_start().starts_with("pi")).any(defines);
    if !all && !lines().any(|l| l.contains("∈S") || l.contains("∈ S") || l.contains("frak_S")) {
        return None;
    }
    let read: Vec<Option<String>> = src.lines().map(|l| renamed(l, all)).collect();
    let mut changed = read.iter().any(Option::is_some);
    let src = src.lines().zip(read).map(|(l, r)| r.unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n");
    let mut notes = Vec::new();
    for r in rows.iter_mut() {
        if let Some(t) = renamed(r, all) {
            notes.push("π は置換の名前です（円周率ではありません）".to_string());
            *r = t;
            changed = true;
        }
    }
    changed.then_some(Opened { src, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(defs: &str, row: &str) -> String {
        let mut rows = [row.to_string()];
        open(defs, &mut rows);
        rows[0].replace(' ', "")
    }

    #[test]
    fn a_permutation_called_pi() {
        for d in ["pi =(1 3)", "pi = ⟦1,2,3;3,2,1⟧", "pi =(1 2)(3 4)"] {
            assert_eq!(read(d, "sigma pi = pi sigma"), "sigma{pi}={pi}sigma", "{d}");
            assert_eq!(read(d, " pi (1)"), "{pi}(1)", "{d}");
            assert_eq!(read(d, "sign( pi )"), "sign({pi})", "{d}");
        }
        // 円周率のまま
        for row in ["2 pi", "sin( pi )", "((pi)/(3))", "cos(2 pi x)"] {
            assert_eq!(read("pi =(1 3)", row), row.replace(' ', ""), "{row}");
        }
    }

    #[test]
    fn pi_moving_through_the_symmetric_group() {
        assert_eq!(read("", "@sumset( pi ; pi ∈S_3) sign( pi )"), "@sumset({pi};{pi}∈S_3)sign({pi})");
        assert_eq!(read("", "@sumset( pi ; pi ∈S_2) 2 pi (1)"), "@sumset({pi};{pi}∈S_2)2{pi}(1)");
        assert_eq!(read("", "@forall( pi ∈S_4) pi ^(12)=e"), "@forall({pi}∈S_4){pi}^(12)=e");
        assert_eq!(read("", "⦃ pi ∣( pi ∈S_3)∧( pi (1)=1)⦄"), "⦃{pi}∣({pi}∈S_3)∧({pi}(1)=1)⦄");
    }

    #[test]
    fn other_rows_keep_the_number() {
        for (d, row) in [("pi =3", "2 pi"), ("", "pi =3"), ("", "pi ∈ℚ"), ("", "pi =(1,3)"), ("a=1", "x= pi "), ("pi = ⟦1,2;3,4⟧", "pi x")] {
            assert_eq!(read(d, row), row.replace(' ', ""), "{row}");
        }
    }
}
