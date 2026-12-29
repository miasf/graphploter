//! 像・逆像を動く文字のある文と、文字で動く逆像の個数:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\forall y\in g(X)\ P(y)$・$\exists y\in g(X)\ P(y)$ | $\forall x\in X\ P(g(x))$・$\exists x\in X\ P(g(x))$ |
//! | $\forall x\in g^{-1}(B)\cap X\ P(x)$ | $\forall x\in X\ (g(x)\in B\Rightarrow P(x))$ |
//! | $\exists x\in g^{-1}(B)\ P(x)$ | $\exists x\in\mathbb R\ (g(x)\in B\land P(x))$ |
//! | $\sum_y\lvert g^{-1}(\{y\})\cap X\rvert$（y が動く文字） | $\sum_y\lvert\{x\mid x\in X,\ g(x)=y\}\rvert$ |
//!
//! どれも定義そのもの。X が有限集合でも区間でも同じ

use super::*;

/// 逆像と、交わりの残り `g^(-1)(B)∩X`
struct Preimage {
    map: Map,
    target: String,
    /// 残りの集合の文
    rest: Vec<String>,
    name: String,
}

/// 集合の文 `text` を、∩ でつないだ中に逆像が 1 つあるものとして読む
fn preimage(text: &str, sheet: &Sheet) -> Option<Preimage> {
    let (mut found, mut rest) = (None, Vec::new());
    for part in split(bare(text.trim()), |c| c == '∩') {
        let part = part.trim();
        let one = || {
            let s = Scan::new(part)?;
            let Some(Tok::Var(name)) = s.tok(0) else { return None };
            let (open, end) = inverse_at(&s, 0).filter(|p| p.1 + 1 == s.len_tokens())?;
            let target = s.chars(s.end(open), s.start(end));
            Some((map_of(name, sheet)?, target, name.clone()))
        };
        match one() {
            Some(_) if found.is_some() => return None,
            Some(p) => found = Some(p),
            None if part.is_empty() || outside(part, |c| "∪∖△".contains(c)).len() > 0 => return None,
            None => rest.push(part.to_string()),
        }
    }
    let (map, target, name) = found?;
    Some(Preimage { map, target, rest, name })
}

impl Preimage {
    /// 逆像の外の、点の動く範囲。引数が 2 つ以上なら、書いてあるときだけ
    fn base(&self) -> Option<String> {
        let mut parts = self.rest.clone();
        parts.extend(self.map.domain.clone());
        if parts.is_empty() {
            return (self.map.args.len() == 1).then(|| "ℝ".into());
        }
        Some(parts.join("∩"))
    }

    /// 点 `point`（文字の並び）が逆像に入る条件
    fn cond(&self, point: &[String]) -> Option<String> {
        let put: Vec<(String, String)> = self.map.args.iter().cloned().zip(point.iter().cloned()).collect();
        let value = renamed(&self.map.value, &put).filter(|_| put.len() == self.map.args.len())?;
        let target = bare(self.target.trim());
        let single = braced(target).filter(|i| !i.trim().is_empty() && outside(i, |c| c == '∣' || c == ',').is_empty());
        Some(single.map_or_else(|| format!("{value}∈{target}"), |e| format!("{value}=({})", bare(e.trim()))))
    }
}

/// 集合の名前か、集合と分かる文か
fn a_set(text: &str, sheet: &Sheet) -> bool {
    let t = text.trim();
    if set_like(t) || matches!(t, "ℝ" | "ℤ" | "ℕ" | "ℚ") {
        return true;
    }
    let Some(n) = crate::views::set_of_sets::name_of(t) else { return false };
    let row = || sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(l, _)| crate::views::set_of_sets::name_of(l).as_deref() == Some(n.as_str()));
    n.starts_with(char::is_uppercase) && !sheet.params.contains_key(&n) && !sheet.functions().contains_key(&n) && row()
}

/// 文の中で使っていない文字を `want` 個。引数の名前を優先する
fn letters(args: &[String], busy: &[String], sheet: &Sheet) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for a in args {
        let fine = |n: &str| !busy.iter().any(|b| b == n) && !out.iter().any(|b| b == n) && !sheet.params.contains_key(n) && !sheet.functions().contains_key(n);
        let n = std::iter::once(a.as_str()).chain(["t", "s", "u", "v", "p", "q", "a", "b"]).find(|n| fine(n))?.to_string();
        out.push(n);
    }
    Some(out)
}

fn point(letters: &[String]) -> String {
    let names: Vec<String> = letters.iter().map(|n| written(n)).collect();
    if names.len() == 1 { names[0].clone() } else { format!("({})", names.join(",")) }
}

/// 頭 1 つを直した文と、使った写像の名前
fn once(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(String, String)> {
    let s = Scan::new(line)?;
    for k in 0..s.len_tokens() {
        let Some(Tok::Op(op)) = s.tok(k) else { continue };
        if !matches!(op.as_str(), "forall" | "exists") || s.tok(k + 1) != Some(&Tok::LParen) || s.tok(k + 3) != Some(&Tok::Sym('∈')) {
            continue;
        }
        let (Some(Tok::Var(v)), Some(close)) = (s.tok(k + 2), s.close(k + 1)) else { continue };
        let range = s.chars(s.end(k + 3), s.start(close));
        // 文の終わり: 囲む括弧の終わりか、区切り
        let home = s.around(k);
        let mark = |j: usize| s.around(j) == home && matches!(s.chars(s.start(j), s.end(j)).as_str(), "," | ";" | ")" | "]");
        let stop = (close + 1..s.len_tokens()).find(|&j| mark(j)).or_else(|| home.first().and_then(|o| s.close(*o)));
        let till = stop.map_or(s.len(), |j| s.start(j));
        let body = s.chars(s.end(close), till);
        let Some(inner) = Scan::new(&body) else { continue };
        let again = (0..inner.len_tokens()).any(|j| matches!(inner.tok(j), Some(Tok::Op(_))) && inner.tok(j + 1) == Some(&Tok::LParen) && matches!(inner.tok(j + 2), Some(Tok::Var(n)) if n == v));
        if again || body.trim().is_empty() {
            continue;
        }
        let whole = |head: String| s.chars(0, s.start(k)) + &head + &s.chars(till, s.len());
        // 像 g(X)
        let image = || {
            let r = Scan::new(range.trim())?;
            let Some(Tok::Var(name)) = r.tok(0) else { return None };
            matches!(r.tok(1), Some(Tok::LParen | Tok::LBracket)).then_some(())?;
            let end = r.close(1).filter(|e| e + 1 == r.len_tokens())?;
            let from = r.chars(r.end(1), r.start(end));
            let map = map_of(name, sheet).filter(|m| braced(bare(&m.value)).is_none() && a_set(&from, sheet))?;
            let own = sheet.functions().get(name).is_some_and(|f| set_like(&f.1));
            (!own).then(|| (name.clone(), map, from.trim().to_string()))
        };
        if let Some((name, map, from)) = image() {
            let mut busy = s.names();
            busy.extend(Scan::new(&map.value).map(|m| m.names()).unwrap_or_default().into_iter().filter(|n| !map.args.contains(n)));
            let own = letters(&map.args, &busy, sheet)?;
            let put: Vec<(String, String)> = map.args.iter().cloned().zip(own.iter().cloned()).collect();
            let value = renamed(&map.value, &put)?;
            let (mut new, mut at) = (String::new(), 0);
            for j in inner.uses(v).collect::<Vec<_>>() {
                new.push_str(&inner.chars(at, inner.start(j)));
                new.push_str(&format!("({value})"));
                at = inner.end(j);
            }
            new.push_str(&inner.chars(at, inner.len()));
            notes.push(format!("{v} は像 {name}({from}) の元なので、{v} = {name}({}) と置いて調べました", own.join(", ")));
            return Some((whole(format!("@{op}({}∈{from}){}{new}", point(&own), if new.starts_with(' ') { "" } else { " " })), name));
        }
        if let Some(p) = preimage(&range, sheet) {
            let link = if op == "forall" { '⇒' } else { '∧' };
            // 文字 1 つで動く点は、引数が 1 つの写像だけ
            let (Some(cond), Some(base)) = (p.cond(std::slice::from_ref(v)), p.base()) else { continue };
            return Some((whole(format!("@{op}({}∈{base}) (({cond}){link}({}))", written(v), body.trim())), p.name));
        }
    }
    None
}

/// 個数 `{count} (g^(-1)(⦃y⦄)∩X)`・`abs(…)` で、逆像の中に動く文字があるもの
fn moving_count(line: &str, sheet: &Sheet) -> Option<(String, String)> {
    let s = Scan::new(line)?;
    let bound = |n: &str| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(_))) && s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(m)) if m == n));
    for k in 0..s.len_tokens() {
        let counted = matches!(s.tok(k), Some(Tok::Func(Func::Abs))) || matches!(s.tok(k), Some(Tok::Var(n)) if n == "count");
        if !counted || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(k + 1)?;
        let Some(p) = preimage(&s.chars(s.end(k + 1), s.start(end)), sheet) else { continue };
        if !Scan::new(&p.target)?.names().iter().any(|n| bound(n)) {
            continue;
        }
        let own = letters(&p.map.args, &s.names(), sheet)?;
        let (cond, at) = (p.cond(&own)?, point(&own));
        let base = p.rest.iter().chain(&p.map.domain).map(|r| format!("({at}∈{r})∧")).collect::<String>();
        return Some((format!("{}abs(⦃{at}∣{base}({cond})⦄){}", s.chars(0, s.start(k)), s.chars(s.end(end), s.len())), p.name));
    }
    None
}

/// 直した行と、使った写像の名前
pub(super) fn rewritten(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(String, Vec<String>)> {
    if !line.contains("@forall") && !line.contains("@exists") && !(line.contains("^(-1)") && line.contains('@')) {
        return None;
    }
    let (mut text, mut used) = (line.to_string(), Vec::new());
    for _ in 0..8 {
        let Some((new, name)) = moving_count(&text, sheet).or_else(|| once(&text, sheet, notes)) else { break };
        text = new;
        used.push(name);
    }
    (!used.is_empty()).then_some((text, used))
}
