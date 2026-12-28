//! 番号の付いた作用素 $(T_af)(x)=f(x-a)$・$(D_\lambda f)(x)=f(\lambda x)$・$P_tf(x)=\dots$ を、番号も引数にした作用素 `T(f,a)(x)=…` に直す段。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $(T_af)(x)=f(x-a)$・$T_a(f)(x)=\dots$ | `T(f,a)(x)=f(x-a)` |
//! | $(T_1f)(3)$・$T_2\sin$・$T_2(T_1f)$ | `T(f,1)(3)`・`T(sin,2)`・`T(T(f,1),2)` |
//! | $(T_1(T_2f))(x)=(T_3f)(x)$ | $\forall x\in\mathbb R$ を付けた文（積分・極限を使わない作用素だけ） |
//!
//! 名前は決めておかない: 「大文字 1 つに添字の文字、その後ろに小文字の関数」の頭で、右辺がその関数を使う行で見つける。
//! 頭の全部を括弧で包んだ $(\tau_af)(x)=\dots$ なら、ギリシャ文字の名前も。
//! $(D_cf)(x)=f(cx)$ を決めた一覧では、画面が番号の偏微分 `@pdiff(2) f` にして渡す $D_2f$ も、決めた作用素

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::written;

pub(super) struct Families {
    /// 名前・関数の仮引数の文字・極限や積分を使わないか
    names: Vec<(String, String, bool)>,
    functions: Vec<String>,
}

/// 定義の頭を、直した文にしたもの
struct Head {
    name: String,
    of: String,
    text: String,
    simple: bool,
}

/// 作用素の名前・番号に書くギリシャ文字
const GREEK: &[&str] = &["alpha", "beta", "gamma", "delta", "epsilon", "eta", "theta", "lambda", "mu", "nu", "rho", "sigma", "tau", "phi", "psi", "omega"];

/// 添字がギリシャ文字の名前 `{D_lambda}` を `D_({lambda})` に（`own` の名前だけ。None なら全部）
fn parted(line: &str, own: Option<&[(String, String, bool)]>) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(at) = rest.find('{') {
        let Some(end) = rest[at..].find('}').map(|e| at + e) else { break };
        let inside = &rest[at + 1..end];
        let greek = inside.split_once('_').filter(|(t, l)| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase()) && GREEK.contains(l));
        out += &rest[..at];
        match greek.filter(|(t, _)| own.is_none_or(|o| o.iter().any(|n| n.0 == *t))) {
            Some((t, l)) => out += &format!("{t}_({{{l}}})"),
            None => out += &rest[at..=end],
        }
        rest = &rest[end + 1..];
    }
    out + rest
}

/// 頭の番号のギリシャ文字は、その行だけの文字なので、使っていない 1 文字に替える（`{lambda}` は測度・`{mu}` は測度の名前とも読まれるため）。無ければ None
fn plain_index(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let at = usize::from(s.tok(0) == Some(&Tok::LParen));
    if s.tok(at + 1) != Some(&Tok::Sub) || s.tok(at + 2) != Some(&Tok::LParen) {
        return None;
    }
    let index = at + 3..s.close(at + 2)?;
    let mut spare = ["c", "k", "p", "q", "m", "n", "h", "s"].into_iter().filter(|l| s.uses(l).next().is_none());
    let mut pairs: Vec<(String, &str)> = Vec::new();
    for k in index.clone() {
        if let Some(Tok::Var(v)) = s.tok(k) {
            if GREEK.contains(&v.as_str()) && !pairs.iter().any(|p| p.0 == *v) {
                pairs.push((v.clone(), spare.next()?));
            }
        }
    }
    if pairs.is_empty() {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in index.start..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some((_, l)) = pairs.iter().find(|p| p.0 == *v) else { continue };
        out += &s.chars(from, s.start(k));
        out += &format!(" {l} ");
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

fn head(line: &str) -> Option<Head> {
    let line = &parted(line, None);
    let line = &plain_index(line).unwrap_or_else(|| line.clone());
    let s = Scan::new(line)?;
    let wrapped = s.tok(0) == Some(&Tok::LParen);
    let at = usize::from(wrapped);
    let (Some(Tok::Var(t)), Some(Tok::Sub), Some(Tok::LParen)) = (s.tok(at), s.tok(at + 1), s.tok(at + 2)) else { return None };
    let end = s.close(at + 2)?;
    let index = s.chars(s.end(at + 2), s.start(end));
    let letters: Vec<&str> = index.split(',').map(str::trim).collect();
    let greek = wrapped && GREEK.contains(&t.as_str());
    if !letters.iter().all(|l| crate::views::set_of_sets::name_of(l).is_some()) || !(greek || t.chars().count() == 1 && t.starts_with(char::is_uppercase)) {
        return None;
    }
    let (of, mut next) = match (s.tok(end + 1)?, s.tok(end + 2), s.tok(end + 3)) {
        (Tok::Var(f), ..) => (f, end + 2),
        (Tok::LParen, Some(Tok::Var(f)), Some(Tok::RParen)) => (f, end + 4),
        _ => return None,
    };
    if wrapped {
        if s.tok(next) != Some(&Tok::RParen) {
            return None;
        }
        next += 1;
    }
    let (Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(next), s.tok(next + 1), s.tok(next + 2), s.tok(next + 3)) else { return None };
    let body = s.from(next + 4);
    let lower = of.starts_with(char::is_lowercase) && crate::expand::callable(of);
    let uses = Scan::new(&body)?.uses(of).next().is_some();
    if !lower || !uses || of == x || letters.contains(&written(of).as_str()) {
        return None;
    }
    let simple = !["@int", "@lim", "@sum", "@prod"].iter().any(|w| body.contains(w));
    Some(Head { name: t.clone(), of: of.clone(), text: format!("{}({},{})({})={body}", written(t), written(of), index.trim(), written(x)), simple })
}

impl Families {
    pub(super) fn read(lines: &[String], own: &[String], params: &Params) -> Option<Families> {
        let all = || lines.iter().chain(own);
        let mut names: Vec<(String, String, bool)> = Vec::new();
        for h in all().filter_map(|l| head(l)) {
            if !params.contains_key(&h.name) && !names.iter().any(|n| n.0 == h.name) {
                names.push((h.name, h.of, h.simple));
            }
        }
        // 番号の無い同じ名前 `T=2`・`T(x)=…` があれば、混ぜない
        let plain = |n: &str| all().filter_map(|l| Scan::new(l)).any(|s| matches!(s.tok(0), Some(Tok::Var(v)) if v == n) && matches!(s.tok(1), Some(Tok::Rel(Rel::Eq) | Tok::LParen)));
        names.retain(|n| !plain(&n.0));
        let functions = all().filter_map(|l| super::laws::head(l).map(|h| h.name)).collect();
        (!names.is_empty()).then_some(Families { names, functions })
    }

    /// 字句 `k` から始まる当てはめの文と、次の字句
    fn applied(&self, s: &Scan, k: usize) -> Option<(String, usize)> {
        let Some(Tok::Var(t)) = s.tok(k) else { return None };
        // 番号が数字だけの `T_2`・`{tau}_2` は、1 つの名前の字句（`T2`・`tau2`）
        let short = self.names.iter().find_map(|n| t.strip_prefix(n.0.as_str()).filter(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())).map(|d| (n, d)));
        let ((t, dummy, _), index, j) = if let Some((family, digits)) = short {
            (family, digits.to_string(), k + 1)
        } else {
            let (Some(Tok::Sub), Some(Tok::LParen)) = (s.tok(k + 1), s.tok(k + 2)) else { return None };
            let end = s.close(k + 2)?;
            (self.names.iter().find(|n| n.0 == *t)?, s.chars(s.end(k + 2), s.start(end)), end + 1)
        };
        let (of, next) = match s.tok(j)? {
            Tok::Func(_) => (s.chars(s.start(j), s.end(j)).trim().to_string(), j + 1),
            Tok::Var(v) if v == dummy || self.functions.contains(v) => (written(v), j + 1),
            Tok::Var(_) => self.applied(s, j)?,
            Tok::LParen => {
                let close = s.close(j)?;
                let inner = s.chars(s.end(j), s.start(close));
                (self.inside(&inner).unwrap_or(inner).trim().to_string(), close + 1)
            }
            _ => return None,
        };
        Some((format!("{}({of},{})", written(t), index.trim()), next))
    }

    /// 決めた作用素の番号を `D_(…)` の形にそろえる: 添字のギリシャ文字と、番号の偏微分 `@pdiff(2) f`（$D$ を決めた一覧だけ）
    fn plainly(&self, line: &str) -> String {
        let line = parted(line, Some(&self.names));
        if !self.names.iter().any(|n| n.0 == "D") {
            return line;
        }
        let (mut out, mut rest) = (String::new(), line.as_str());
        while let Some(at) = rest.find("@pdiff(") {
            let tail = &rest[at + "@pdiff(".len()..];
            let digits = tail.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 && tail[digits..].starts_with(')') {
                out += rest[..at].trim_end();
                out += &format!("D_({})", &tail[..digits]);
                rest = tail[digits + 1..].trim_start();
            } else {
                out += &rest[..at + "@pdiff(".len()];
                rest = tail;
            }
        }
        out + rest
    }

    fn inside(&self, line: &str) -> Option<String> {
        let own = self.plainly(line);
        self.opened(&own).or_else(|| (own != line).then_some(own))
    }

    fn opened(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        let (mut out, mut from, mut k) = (String::new(), 0, 0);
        while k < s.len_tokens() {
            let wrapped = s.tok(k) == Some(&Tok::LParen) && !(k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Caret)));
            if let Some((t, next)) = self.applied(&s, k + usize::from(wrapped)) {
                let closes = wrapped && s.tok(next) == Some(&Tok::RParen);
                if !wrapped || closes {
                    let next = next + usize::from(closes);
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&t);
                    from = if next < s.len_tokens() { s.start(next) } else { s.len() };
                    k = next;
                    continue;
                }
            }
            k += 1;
        }
        out.push_str(&s.chars(from, s.len()));
        (out != line).then_some(out)
    }

    /// 定義として渡された行
    pub(super) fn line(&self, line: &str) -> Option<String> {
        match head(line).filter(|h| self.names.iter().any(|n| n.0 == h.name && n.1 == h.of)) {
            Some(h) => Some(self.inside(&h.text).unwrap_or(h.text)),
            None => self.inside(line),
        }
    }

    /// 読む行。関数だけの $T_2\sin$ はそのグラフ、等式 $(T_1f)(x)=\dots$ は「どの $x$ でも」
    pub(super) fn row(&self, line: &str) -> Option<String> {
        let new = self.line(line)?;
        let line = &self.plainly(line);
        let s = Scan::new(line)?;
        let start = usize::from(s.tok(0) == Some(&Tok::LParen));
        let Some((_, next)) = self.applied(&s, start) else { return Some(new) };
        let next = next + start;
        if next >= s.len_tokens() {
            return Some(format!("y={new}(x)"));
        }
        let simple = self.names.iter().any(|n| n.2 && matches!(s.tok(start), Some(Tok::Var(t)) if t.trim_end_matches(|c: char| c.is_ascii_digit()) == n.0));
        let equation = (s.tok(next), s.tok(next + 1), s.tok(next + 2), s.tok(next + 3));
        if let (true, None, (Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq)))) = (simple, head(line), equation) {
            // 決めた作用素の名前 `{tau}` の波括弧は、ほかの命令の括弧に数えない
            let right = self.names.iter().fold(s.from(next + 4), |r, n| r.replace(&format!("{{{}}}", n.0), &n.0));
            if x.chars().count() == 1 && !right.contains(['=', '<', '>', '∈', ',', '{']) {
                return Some(format!("@forall({x}∈ℝ) {new}"));
            }
        }
        Some(new)
    }
}
