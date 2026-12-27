//! 場合分けの条件の中の、組どうしの比べ: $(x,y)\ne(0,0)$ は $x\ne0\lor y\ne0$、$(x,y)=(0,0)$ は $x=0\land y=0$。
//!
//! 条件を成分に開くので、値・厳密値・導関数の、どの道も同じに読める（前は「組は式の中では使えません」）

use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 行の中の `@cases(…)` の条件の、組どうしの比べを開く。無ければ None
pub(crate) fn opened(line: &str) -> Option<String> {
    let plain = |t: &str| t.contains("@cases(") && t.split(')').skip(1).any(|r| r.trim_start().starts_with(['≠', '=']) && r.trim_start().chars().nth(1).is_some_and(|c| c == '(' || c == ' '));
    if !plain(line) {
        return None;
    }
    let s = Scan::new(line)?;
    let n = s.len_tokens();
    let ranges: Vec<(usize, usize)> = (0..n).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "cases")).filter_map(|k| Some((k + 1, s.close(k + 1)?))).collect();
    // 呼び出し f(x,y) の括弧でない組だけ
    let start = |k: usize| k == 0 || matches!(s.tok(k - 1), Some(Tok::LParen | Tok::Comma | Tok::Semi | Tok::Sym('∧' | '∨' | '¬')));
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        let hit = (|| {
            (s.tok(k) == Some(&Tok::LParen) && start(k) && ranges.iter().any(|r| r.0 < k && k < r.1)).then_some(())?;
            let a = s.close(k)?;
            let equal = match s.tok(a + 1)? {
                Tok::Rel(Rel::Eq) => true,
                Tok::Sym('≠') => false,
                _ => return None,
            };
            (s.tok(a + 2) == Some(&Tok::LParen)).then_some(())?;
            let b = s.close(a + 2)?;
            matches!(s.tok(b + 1), Some(Tok::RParen | Tok::Comma | Tok::Semi | Tok::Sym('∧' | '∨'))).then_some(())?;
            let (l, r) = (s.arguments(k, a), s.arguments(a + 2, b));
            (l.len() > 1 && l.len() == r.len()).then_some((equal, l, r, b))
        })();
        let Some((equal, l, r, end)) = hit else {
            k += 1;
            continue;
        };
        let (sign, join) = if equal { ("=", "∧") } else { ("≠", "∨") };
        let parts: Vec<String> = l.iter().zip(&r).map(|(a, b)| format!("({}{sign}{})", a.trim(), b.trim())).collect();
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", parts.join(join)));
        from = s.end(end);
        k = end + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}
