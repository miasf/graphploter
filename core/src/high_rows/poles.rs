//! 番号を文字のままにした極の留数 $\operatorname{Res}_{z=-n}\Gamma(z)=\frac{(-1)^n}{n!}$。
//!
//! $\Gamma(z)g(z)$ の g が z の多項式と指数関数だけ（どこでも正則）なら、留数は $\frac{(-1)^n}{n!}g(-n)$（$n=0,1,2,\dots$）。数の点の留数は
//! [`crate::exact::known_poles`] の展開で求めるので、ここは文字の番号だけ。番号が数の式にない形（$z=1-n$ など）・分母のある g は読まない。

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;

pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let row = rows.first()?.clone();
    let now = rewritten(&row, params)?;
    super::inline::tell("Γ(z) の極は z = 0, −1, −2, … で、z = −n での留数は (−1)ⁿ/n!（n は 0 以上の整数）".into());
    let out = src.lines().map(|l| if l.trim() == row.trim() { now.as_str() } else { l }).collect::<Vec<_>>().join("\n");
    rows[0] = now;
    Some(out)
}

fn rewritten(row: &str, params: &Params) -> Option<String> {
    let at = row.find("@res(")?;
    let c: Vec<char> = row[at + 4..].chars().collect();
    let close = crate::views::matching(&c, 0)?;
    let head: String = c[1..close].iter().filter(|c| !c.is_whitespace()).collect();
    let (z, point) = head.split_once(',')?;
    let n = point.strip_prefix('-')?;
    let one = |t: &str| t.chars().count() == 1 && t.chars().all(char::is_alphabetic);
    if !one(z) || !one(n) || params.contains_key(n) || z == n {
        return None;
    }
    // 中身は、足し引き・関係の記号まで
    let rest: String = c[close + 1..].iter().collect();
    let s = Scan::new(&rest)?;
    let end = (0..s.len_tokens()).find(|k| s.around(*k).is_empty() && matches!(s.tok(*k), Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Sym(_) | Tok::RParen))).unwrap_or(s.len_tokens());
    let body = s.until(end);
    let tail = s.from(end);
    // Γ(z) がちょうど 1 つ
    let b = Scan::new(&body)?;
    let gamma: Vec<usize> = (0..b.len_tokens()).filter(|k| b.tok(*k) == Some(&Tok::Func(crate::functions::Func::Gamma))).collect();
    let [g] = gamma[..] else { return None };
    let close = b.close(g + 1).filter(|e| *e == g + 3 && matches!(b.tok(g + 2), Some(Tok::Var(v)) if v == z))?;
    if b.tok(close + 1) == Some(&Tok::Caret) || !b.around(g).is_empty() {
        return None;
    }
    let mut factor = format!("{} {}", b.until(g), b.from(close + 1)).trim().to_string();
    if !factor.is_empty() {
        let f = Scan::new(&factor)?;
        let regular = (0..f.len_tokens()).all(|k| match f.tok(k) {
            Some(Tok::Slash | Tok::Func(_) | Tok::Op(_) | Tok::Sub) => false,
            // z の負のべき
            Some(Tok::Caret) => !(f.tok(k + 1) == Some(&Tok::LParen) && f.tok(k + 2) == Some(&Tok::Minus) && k > 0 && !matches!(f.tok(k - 1), Some(Tok::Num(_)))),
            _ => true,
        });
        if !regular {
            return None;
        }
        let (mut out, mut from) = (String::new(), 0);
        for k in f.uses(z).collect::<Vec<_>>() {
            out.push_str(&f.chars(from, f.start(k)));
            out.push_str(&format!("(-{n})"));
            from = f.end(k);
        }
        out.push_str(&f.chars(from, f.len()));
        factor = format!("*({out})");
    }
    Some(format!("{}(((-1)^({n}))/({n}!)){factor}{tail}", &row[..at]))
}
