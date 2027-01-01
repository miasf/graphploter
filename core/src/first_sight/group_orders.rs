//! 位数だけを決めた群の性質: $\lvert G\rvert=7$ の下の「$G$ は巡回群」・$\lvert G\rvert=p^2$ の下の「$G$ は可換群」・「$\lvert G\rvert=15$ ならば $G$ は巡回群」。
//!
//! 位数 $n$ の群がどれもその性質を持つかは、$n$ の素因数分解で決まる:
//!
//! | 性質 | どれもその性質を持つ $n=\prod p_i^{a_i}$ |
//! |---|---|
//! | 巡回群 | $\gcd(n,\varphi(n))=1$ |
//! | べき零群 | どの $i,j$ と $1\le k\le a_i$ でも $p_i^k\not\equiv1\pmod{p_j}$ |
//! | 可換群 | べき零で、$a_i\le2$ |
//! | 可解群 | 奇数（ファイト・トンプソンの定理）・素因数が 2 種類まで（バーンサイドの定理）なら、どれも。60・168 の倍数には、可解でない群がある |
//! | 単純群 | 素数なら、どれも。素数でなければ、巡回群が単純でない |
//!
//! 持たない群があるときは、その 1 つを言う。文字の位数は、素数 $p$ の $p$・$p^2$・$p^k$ だけ

use crate::textbook::Sheet;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Cyclic,
    Abelian,
    Nilpotent,
    Solvable,
    Simple,
}

fn kind(w: &str) -> Option<Kind> {
    Some(match w {
        "巡回群" => Kind::Cyclic,
        "アーベル群" | "可換群" | "可換" => Kind::Abelian,
        "べき零群" | "冪零群" => Kind::Nilpotent,
        "可解群" => Kind::Solvable,
        "単純群" => Kind::Simple,
        _ => return None,
    })
}

/// 群の位数
enum Size {
    Number(u64),
    /// 素数 p の k 乗
    Prime(String, u32),
}

/// `abs(G)=12`・`abs(G)=p^(2)` の、群の名前と位数
fn size(t: &str, primes: &[String]) -> Option<(String, Size)> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let (g, n) = t.strip_prefix("abs(").or_else(|| t.strip_prefix("{count}("))?.split_once(")=")?;
    if !matches!(g, "G" | "H" | "K" | "N") {
        return None;
    }
    if let Ok(n) = n.parse::<u64>() {
        return (1..=1_000_000).contains(&n).then(|| (g.to_string(), Size::Number(n)));
    }
    let (p, k) = match n.split_once("^(") {
        Some((p, k)) => (p, k.strip_suffix(')')?.parse::<u32>().ok().filter(|k| *k > 0)?),
        None => (n, 1),
    };
    primes.iter().any(|q| q == p).then(|| (g.to_string(), Size::Prime(p.to_string(), k)))
}

fn factors(mut n: u64) -> Vec<(u64, u32)> {
    let (mut out, mut p) = (Vec::new(), 2);
    while p * p <= n {
        let mut k = 0;
        while n % p == 0 {
            n /= p;
            k += 1;
        }
        if k > 0 {
            out.push((p, k));
        }
        p += 1;
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

/// 位数 n の群がどれもべき零でないなら、作用する素数の組 (q, p, k): p^k ≡ 1 (mod q)
fn acting(f: &[(u64, u32)]) -> Option<(u64, u64, u32)> {
    f.iter().find_map(|&(p, a)| f.iter().filter(|q| q.0 != p).find_map(|&(q, _)| (1..=a).find(|k| (0..*k).fold(1, |r, _| r * p % q) == 1).map(|k| (q, p, k))))
}

/// 位数 $n$ の、可換でない群の言い方
fn twisted(n: u64, (q, p, k): (u64, u64, u32)) -> String {
    let one = if k == 1 { format!("ℤ/{p}ℤ") } else { format!("(ℤ/{p}ℤ)^{k}") };
    let rest = n / (q * p.pow(k));
    let tail = if rest == 1 { String::new() } else { format!(" × ℤ/{rest}ℤ") };
    match n {
        6 => "3 次の対称群 S₃".into(),
        12 => "4 次の交代群 A₄".into(),
        _ if q == 2 && k == 1 && rest == 1 => format!("二面体群（正 {p} 角形の合同変換）"),
        _ => format!("半直積 {one} ⋊ ℤ/{q}ℤ{tail}"),
    }
}

/// 性質を、どの群も持つか（Ok は理由、Err は持たない群）。決められなければ None
fn all(n: u64, kind: Kind) -> Option<Result<String, String>> {
    let f = factors(n);
    let action = acting(&f);
    let square = f.iter().find(|x| x.1 > 1).copied();
    Some(match kind {
        Kind::Cyclic => match (action, square) {
            (None, None) => Ok(if f.len() == 1 { "位数が素数の群は、単位元でないどの元も全体を生成します".into() } else { format!("{n} と φ({n}) が互いに素なので、位数 {n} の群は 1 つだけです") }),
            (Some(a), _) => Err(twisted(n, a)),
            (None, Some((p, _))) => Err(format!("ℤ/{p}ℤ × ℤ/{}ℤ", n / p)),
        },
        Kind::Abelian => match (action, f.iter().find(|x| x.1 > 2)) {
            (None, None) => Ok(if f.len() == 1 && f[0].1 == 2 { "位数が素数の 2 乗の群は可換です".into() } else { format!("シロー部分群がどれも正規で可換になります（{n} = {}）", product(&f)) }),
            (Some(a), _) => Err(twisted(n, a)),
            (None, Some((p, _))) => {
                let rest = n / p.pow(3);
                let tail = if rest == 1 { String::new() } else { format!(" × ℤ/{rest}ℤ") };
                Err(if *p == 2 { format!("二面体群（正 4 角形の合同変換）{tail}") } else { format!("𝔽_{p} の成分の、対角が 1 の 3 次の上三角行列の群{tail}") })
            }
        },
        Kind::Nilpotent => match action {
            None => Ok("シロー部分群がどれも正規になります".into()),
            Some(a) => Err(twisted(n, a)),
        },
        Kind::Solvable if n % 60 == 0 => Err(if n == 60 { "5 次の交代群 A₅".into() } else { format!("A₅ × ℤ/{}ℤ", n / 60) }),
        Kind::Solvable if n % 168 == 0 => Err(if n == 168 { "GL₃(𝔽₂)".into() } else { format!("GL₃(𝔽₂) × ℤ/{}ℤ", n / 168) }),
        Kind::Solvable if n % 2 == 1 => Ok("位数が奇数の群は可解です（ファイト・トンプソンの定理）".into()),
        Kind::Solvable if f.len() <= 2 => Ok("位数の素因数が 2 種類までの群は可解です（バーンサイドの定理）".into()),
        Kind::Solvable => return None,
        Kind::Simple if f.len() == 1 && f[0].1 == 1 => Ok("位数が素数の群の部分群は、単位元だけと全体だけです".into()),
        Kind::Simple => Err(if n == 1 { "単位元だけの群".into() } else { format!("巡回群 ℤ/{n}ℤ（位数 {} の部分群が正規）", f[0].0) }),
    })
}

fn product(f: &[(u64, u32)]) -> String {
    f.iter().map(|(p, k)| if *k == 1 { p.to_string() } else { format!("{p}^{k}") }).collect::<Vec<_>>().join("·")
}

/// 位数が素数の累乗 $p^k$
fn all_prime(p: &str, k: u32, kind: Kind) -> Result<String, String> {
    let two = format!("ℤ/{p}ℤ × ℤ/{p}ℤ");
    match (kind, k) {
        (Kind::Cyclic | Kind::Abelian | Kind::Simple, 1) => Ok("位数が素数の群は、単位元でないどの元も全体を生成します".into()),
        (Kind::Cyclic, 2) => Err(two),
        (Kind::Cyclic, _) => Err(format!("ℤ/{p}ℤ × ℤ/{p}^{}ℤ", k - 1)),
        (Kind::Abelian, 2) => Ok("位数が素数の 2 乗の群は可換です".into()),
        (Kind::Abelian, _) => Err(format!("p = 2、k = {k} のとき、正 4 角形の二面体群{}", if k == 3 { String::new() } else { format!(" × ℤ/2^{}ℤ", k - 3) }).replace("k = ", "指数 ")),
        (Kind::Nilpotent | Kind::Solvable, _) => Ok("位数が素数の累乗の群は、中心が単位元だけでないので、べき零です".into()),
        (Kind::Simple, _) => Err(format!("巡回群 ℤ/{p}^{k}ℤ")),
    }
}

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if !line.contains('は') || !line.contains('群') && !line.contains("可換") {
        return None;
    }
    let (condition, claim) = match line.split_once('⇒') {
        Some((a, b)) => (Some(a.trim()), b.trim()),
        None => (None, line),
    };
    let (g, word) = claim.split_once('は')?;
    let (g, kind) = (g.trim(), kind(word.trim())?);
    // この行より上の行
    let end = sheet.lines.iter().position(|l| l.trim() == line).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = others.iter().copied().filter(|l| sheet.lines[..end].iter().any(|m| m.trim() == *l)).collect();
    let primes: Vec<String> = above.iter().filter_map(|l| crate::textbook::whole_claims::ranged(l)).filter(|r| r.1 == crate::textbook::whole_claims::PRIMES).flat_map(|r| r.0).collect();
    let mut found = condition.map(|c| size(c, &primes));
    for l in above.iter().filter(|l| crate::generic::uses(l, g)) {
        match l.split_once('は').map(|(n, w)| (n.trim(), w.trim())) {
            Some((n, "群" | "有限群")) if n == g => {}
            // ほかの条件のある行は、今までの段へ
            None if found.is_none() => found = Some(size(l, &primes)),
            _ => return None,
        }
    }
    let (name, n) = found??;
    if name != g || sheet.params.contains_key(g) || crate::expand::is_defined(g) {
        return None;
    }
    let (said, order) = match &n {
        Size::Number(n) => (all(*n, kind)?, n.to_string()),
        Size::Prime(p, k) => (all_prime(p, *k, kind), if *k == 1 { p.clone() } else { format!("{p}^{k}") }),
    };
    super::told(match said {
        Ok(why) => format!("成り立つ（真）。位数 {order} の群は、どれも{}です（{why}）", word.trim()),
        Err(other) => format!("成り立たない（偽）。反例: 位数 {order} の群のうち、{other}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_of_an_order() {
        let yes = |k: Kind| (1..=60).filter(|n| matches!(all(*n, k), Some(Ok(_)))).collect::<Vec<u64>>();
        // 位数 n の群が 1 つだけの n
        assert_eq!(yes(Kind::Cyclic), [1, 2, 3, 5, 7, 11, 13, 15, 17, 19, 23, 29, 31, 33, 35, 37, 41, 43, 47, 51, 53, 59]);
        // どの群も可換な n
        assert_eq!(yes(Kind::Abelian), [1, 2, 3, 4, 5, 7, 9, 11, 13, 15, 17, 19, 23, 25, 29, 31, 33, 35, 37, 41, 43, 45, 47, 49, 51, 53, 59]);
        assert_eq!(yes(Kind::Solvable), (1..60).filter(|n| *n != 30 && *n != 42).collect::<Vec<u64>>());
        assert_eq!(size("abs(G)=12", &[]).map(|s| s.0).as_deref(), Some("G"));
        assert!(size("abs(G)=p^(2)", &[]).is_none() && size("abs(G)=p^(2)", &["p".into()]).is_some());
    }
}
