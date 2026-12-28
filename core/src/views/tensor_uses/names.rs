//! 添字の書き方のうち、番号の文字でないもの
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | 番号の $i'$: `{rho}_(ii')=@sum(j,1,2) …_(i'j)` | 行で使っていない 1 文字 `p` に付け替える |
//! | $\sigma_n=n^{\mathsf T}\sigma n$（n はほかの行で決めたベクトル） | 1 つの名前 `{sigma_n}` |
//! | $\sigma_x$・$\tau_{xy}$（`latex.ts` が 1 つの名前 `{tau_xy}` にする）で、関数 $\sigma(x,y)$ の行があるとき | 偏微分 `{sigma}_(x)` |

use std::collections::BTreeSet;

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 付け替えに使う文字（座標・媒介変数・定数と、番号によく使う文字のほか）
const FRESH: &str = "pqrsabcdghlmk";

/// 番号のプライムを、行で使っていない文字に
pub(super) fn primes(line: &str, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    if !line.contains('\'') || !line.contains("_(") {
        return None;
    }
    let cs: Vec<char> = line.chars().collect();
    // 添字の括弧の中の、文字とプライム
    let mut found: Vec<(char, usize)> = Vec::new();
    let mut k = 0;
    while k + 1 < cs.len() {
        if cs[k] == '_' && cs[k + 1] == '(' {
            let end = crate::views::matching(&cs, k + 1)?;
            for at in k + 2..end {
                let count = cs[at + 1..end].iter().take_while(|c| **c == '\'').count();
                if cs[at].is_ascii_alphabetic() && count > 0 && cs.get(at + 1 + count) != Some(&'(') && !found.contains(&(cs[at], count)) {
                    found.push((cs[at], count));
                }
            }
            k = end;
        }
        k += 1;
    }
    if found.is_empty() {
        return None;
    }
    let mut used: BTreeSet<char> = cs.iter().copied().collect();
    // 長いプライムから（i'' を i' と取り違えない）
    found.sort_by(|a, b| b.1.cmp(&a.1));
    let mut out = line.to_string();
    for (c, count) in found {
        let new = FRESH.chars().find(|n| !used.contains(n) && !taken(&n.to_string()))?;
        used.insert(new);
        out = out.replace(&format!("{c}{}", "'".repeat(count)), &new.to_string());
    }
    Some(out)
}

/// 1 つの名前にする添字つきの文字: `{sigma}_(n)` とその名前 `{sigma_n}`
pub(super) struct Alias {
    pub from: String,
    pub to: String,
    /// もとの文字（`sigma`）
    pub base: String,
}

/// 座標の添字つきの名前 `{sigma_x}` を、関数 `sigma(…)=…` の行がある文字だけ、偏微分 `{sigma}_(x)` に戻す
pub(super) fn derivatives(line: &str, function: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = line.to_string();
    for name in ["sigma", "tau", "varepsilon", "epsilon", "gamma"] {
        let head = format!("{{{name}_");
        if !out.contains(&head) || !function(name) {
            continue;
        }
        let mut parts = out.split(&head);
        let mut text = parts.next()?.to_string();
        for p in parts {
            match p.split_once('}').filter(|(sub, _)| !sub.is_empty() && sub.chars().all(|c| matches!(c, 'x' | 'y' | 'z'))) {
                Some((sub, rest)) => text += &format!("{{{name}}}_({sub}){rest}"),
                None => text += &format!("{head}{p}"),
            }
        }
        out = text;
    }
    (out != line).then_some(out)
}

/// 式の一覧から、1 つの名前と読む添字つきの文字を探す
pub(super) fn aliases(lines: &[&str], params: &Params) -> Vec<Alias> {
    let mut out: Vec<Alias> = Vec::new();
    for l in lines.iter().map(|l| l.trim()) {
        let Some((head, _)) = l.split_once('=') else { continue };
        let Some((base, sub)) = head.trim_end().strip_suffix(')').and_then(|h| h.split_once("_(")) else { continue };
        let greek = base.starts_with('{') && base.ends_with('}');
        let name = base.trim_start_matches('{').trim_end_matches('}');
        if name.is_empty() || !name.chars().all(char::is_alphabetic) || !(greek || name.chars().count() == 1) || params.contains_key(name) || out.iter().any(|a| a.from == head.trim_end()) {
            continue;
        }
        let one = sub.chars().count() == 1 && sub.chars().all(|c| c.is_ascii_alphabetic());
        let vector = one && !params.contains_key(sub) && lines.iter().any(|o| tuple(o, sub));
        if vector {
            out.push(Alias { from: head.trim_end().into(), to: format!(" {{{name}_{sub}}} "), base: name.into() });
        }
    }
    out
}

/// 行が、名前 `name` そのものか、その関数を決める行か
fn decides(line: &str, name: &str) -> bool {
    let Some(s) = Scan::new(line.trim()) else { return false };
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1).map(|e| e + 1) } else { Some(1) };
    matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && end.is_some_and(|e| s.tok(e) == Some(&Tok::Rel(Rel::Eq)))
}

/// 行が、名前 `name` を組 `n=(a,b)`・`n=1/√2 (1,1)` で決める行か
fn tuple(line: &str, name: &str) -> bool {
    let Some(s) = Scan::new(line.trim()) else { return false };
    let Some(last) = s.len_tokens().checked_sub(1) else { return false };
    decides(line, name)
        && s.tok(1) == Some(&Tok::Rel(Rel::Eq))
        && (2..last).any(|k| s.tok(k) == Some(&Tok::LParen) && s.around(k).is_empty() && s.arguments(k, s.close(k).unwrap_or(k)).len() > 1 && !matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_))))
}

/// 行の中の添字つきの文字を、1 つの名前に
pub(super) fn named(line: &str, all: &[Alias]) -> Option<String> {
    let mut out = line.to_string();
    for a in all {
        out = out.replace(&a.from, &a.to);
    }
    (out != line).then(|| out.trim().to_string())
}
