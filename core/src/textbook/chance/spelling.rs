//! 読む前に、確率の行の書き方をそろえる。
//!
//! | 書き方 | そろえた形 |
//! |---|---|
//! | `@lawclaim(M_(X)(t),…)`（`views/random/given.rs` が、2 つ目の $M_X(t)=\dots$ の行から作る） | $M_X(t)$ の行の右辺 `E[e^(tX)]` を入れた等式（分布の母数が文字のとき） |
//! | $\mu_X$・$\sigma_X$・$\sigma_X^2$・$\rho_{X,Y}$・$\rho_{XY}$ | `E[X]`・`sigma (X)`・`rho (X,Y)`（その名前を決めた行が無いとき） |
//! | $\varphi_X(t)$（`{phi_X} (t)`） | `{varphi}_(X) (t)`（特性関数。`transforms.rs`） |
//! | $S_n=\sum_{k=1}^nX_k$ の $S_n$ | 1 つの文字 $S$ |

use crate::generic::Scan;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{name_of, split};

const CLAIM: &str = "@lawclaim(";

fn equation(l: &str) -> Option<String> {
    let inner = l.trim().strip_prefix(CLAIM)?.strip_suffix(')')?;
    let [a, b] = split(inner, |c| c == ',')[..] else { return None };
    Some(format!("{a}={b}"))
}

/// 添字の付いた平均・標準偏差・相関を、括弧の形に
fn subscripts(t: &str, sheet: &Sheet) -> Option<String> {
    let letter = |x: &str| x.len() == 1 && x.starts_with(|c: char| c.is_ascii_uppercase() && !"EVP".contains(c));
    let made = |name: &str| sheet.others.iter().filter(|l| l.trim() != t).any(|l| l.split_once('=').is_some_and(|(h, _)| h.replace(' ', "") == name));
    let (mut out, mut rest, mut changed) = (String::new(), t, false);
    while let Some(c) = rest.chars().next() {
        let found = [("{mu_", "E["), ("{sigma_", "sigma ("), ("{phi_", "{varphi}_("), ("{varphi_", "{varphi}_(")].iter().find_map(|(head, open)| {
            let x = rest.strip_prefix(head)?;
            let end = x.find('}')?;
            (letter(&x[..end]) && !made(&rest[..head.len() + end + 1])).then(|| (head.len() + end + 1, format!(" {open}{}{} ", &x[..end], if open.ends_with('[') { "]" } else { ")" })))
        });
        let found = found.or_else(|| {
            let head = ["{rho}_(", "rho_("].into_iter().find(|h| rest.starts_with(h))?;
            let end = rest.find(')')?;
            let inner = rest[head.len()..end].replace([' ', ','], "");
            let (x, y) = (inner.get(..1)?, inner.get(1..)?);
            (letter(x) && letter(y) && !made(&rest[..=end])).then(|| (end + 1, format!(" rho ({x},{y}) ")))
        });
        match found {
            Some((len, new)) => {
                out += &new;
                rest = &rest[len..];
                changed = true;
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    changed.then_some(out)
}

/// 直した行と一覧（直す所が無ければ None）
pub(super) fn plain(t: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    if let Some(own) = subscripts(t, sheet).filter(|_| t.contains(['=', '<', '>', '≤', '≥'])) {
        return Some((own, sheet.lines.clone()));
    }
    let laws: Vec<&String> = sheet.others.iter().filter(|l| l.contains('∼')).collect();
    if laws.is_empty() {
        return None;
    }
    if t.starts_with(CLAIM) {
        let free = |l: &&&String| l.split_once('∼').and_then(|(_, r)| crate::views::random_law(r)).is_some_and(|(_, args)| args.iter().any(|a| Scan::new(a).is_some_and(|s| s.names().iter().any(|n| !sheet.params.contains_key(n) && !crate::expand::is_defined(n)))));
        laws.iter().find(free)?;
        let own = equation(t)?;
        return Some((own, sheet.lines.iter().map(|l| equation(l).unwrap_or_else(|| l.clone())).collect()));
    }
    // 番号 n の付いた量 S_(n)。標本の文字 X_(n) は別
    let drawn = |x: &str| laws.iter().any(|l| l.split('∼').next().is_some_and(|h| split(h, |c| c == ',').iter().any(|h| h.replace(' ', "").starts_with(&format!("{x}_")))));
    let mut names: Vec<(String, String)> = Vec::new();
    for l in &sheet.others {
        let Some((head, _)) = l.split_once('=') else { continue };
        let head = head.replace(' ', "");
        let Some((x, n)) = head.strip_suffix(')').and_then(|h| h.split_once("_(")) else { continue };
        let one = |t: &str, upper: bool| t.len() == 1 && t.starts_with(|c: char| if upper { c.is_ascii_uppercase() } else { c.is_ascii_lowercase() });
        if one(x, true) && one(n, false) && !drawn(x) && name_of(x).is_some() {
            names.push((format!("{x}_({n})"), x.to_string()));
        }
    }
    let swap = |l: &str| names.iter().fold(l.to_string(), |t, (a, b)| t.replace(a.as_str(), b));
    let own = swap(t);
    (own != t).then(|| (own, sheet.lines.iter().map(|l| swap(l)).collect()))
}
