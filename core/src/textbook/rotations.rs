//! 平面の回転の行列 $R(\theta)=\begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}$ の書き方。
//!
//! - R を決めた行が無いときの $R(\theta)^n=R(n\theta)$・$R(\alpha)R(\beta)=R(\alpha+\beta)$・$\det R(\theta)=1$ は、回転の行列の行があるものとして読む。
//!   引数が角（ギリシャ文字・$\pi$ の式・0）のときだけ。$R(x+y)=R(x)R(y)$ は、決めていない関数の等式のまま
//! - $R(\theta)=\dots$ の行があれば、その行列で読む（回転でなくてもよい）
//! - 番号が文字の $R(\theta)^n$ は、成分を書いた行列の累乗 $\begin{pmatrix}\cdots\end{pmatrix}^n$ の文に直す（今までの道が、n についての帰納法で答える）。
//!   回転の行列の $R(\theta)^mR(\theta)^n$・$R(\theta)^{-n}$ のような形は、$R(\theta)^k=R(k\theta)$（k は整数）で角の式に直す

use crate::derivatives::told_with;
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;

/// 行 `R(θ)=⟦…⟧` の、引数と行列の文
struct Rule {
    name: String,
    argument: String,
    matrix: String,
    /// 回転の行列か
    rotation: bool,
}

const TURN: &str = "⟦cos theta,-sin theta;sin theta,cos theta⟧";

fn tight(t: &str) -> String {
    t.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect()
}

fn rule(line: &str) -> Option<Rule> {
    let (l, r) = line.split_once('=')?;
    let s = Scan::new(l)?;
    let (Some(Tok::Var(name)), Some(Tok::LParen), Some(Tok::Var(a)), Some(Tok::RParen), 4) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.len_tokens()) else { return None };
    let r = r.trim();
    if !r.starts_with('⟦') || !r.ends_with('⟧') || r[3..r.len() - 3].contains('⟦') || name.len() != 1 || !name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let plain = tight(r).replace(['(', ')'], "");
    Some(Rule { name: name.clone(), argument: a.clone(), matrix: r.into(), rotation: plain == format!("⟦cos{a},-sin{a};sin{a},cos{a}⟧") })
}

/// 角の式か: ギリシャ文字（$\pi$ も）が入っているか、0
fn angle(t: &str) -> bool {
    let Some(s) = Scan::new(t) else { return false };
    let greek = (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Var(v)) => crate::parser::is_greek_letter(v) || v == "pi",
        _ => false,
    }) || tight(t).contains("pi");
    greek || t.trim() == "0"
}

/// 名前 `name` の使われ方 `R(…)` の場所（字句）と引数
fn calls(s: &Scan, name: &str) -> Vec<(usize, usize, String)> {
    s.uses(name).filter_map(|k| {
        (s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
        let close = s.close(k + 1)?;
        Some((k, close, s.chars(s.end(k + 1), s.start(close))))
    }).collect()
}

/// 右上の番号 `^(n)`・`^(-n)`・`^(m+1)`: 文字の入ったもの（転置・数は除く）の、文と終わりの字句
fn raised(s: &Scan, close: usize) -> Option<(String, usize)> {
    if s.tok(close + 1) != Some(&Tok::Caret) || s.tok(close + 2) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(close + 2)?;
    let inner = s.chars(s.end(close + 2), s.start(end));
    let letters = Scan::new(&inner)?.names();
    (!letters.is_empty() && letters.iter().all(|n| matches!(n.as_str(), "n" | "m" | "k" | "l" | "N"))).then_some((inner, end))
}

/// 行列の中の引数に `by` を入れた文
fn put(r: &Rule, by: &str) -> Option<String> {
    let s = Scan::new(&r.matrix)?;
    let mut out = String::new();
    let mut from = 0;
    for k in s.uses(&r.argument) {
        out += &s.chars(from, s.start(k));
        out += &format!("({by})");
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 番号が文字の累乗を開いた文
fn powers(own: &str, r: &Rule) -> Option<String> {
    let s = Scan::new(own)?;
    let all = calls(&s, &r.name);
    let hits: Vec<(usize, usize, String, String, usize)> = all.iter().filter_map(|(k, c, a)| raised(&s, *c).map(|(n, e)| (*k, *c, a.clone(), n, e))).collect();
    let [first, rest @ ..] = hits.as_slice() else { return None };
    // R(θ)^n = （R の式）: 成分を書いた行列の累乗の文
    let whole = first.0 == 0 && matches!(first.3.trim(), "n" | "m" | "k" | "N") && rest.is_empty() && s.tok(first.4 + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq));
    if whole {
        let after = s.from(first.4 + 2);
        let t = Scan::new(&after)?;
        if calls(&t, &r.name).iter().all(|(_, _, a)| angle(a) || r.rotation || !a.is_empty()) && !after.contains(['⇒', '⇔', '=']) {
            let mut right = String::new();
            let mut from = 0;
            for (k, c, a) in calls(&t, &r.name) {
                right += &t.chars(from, t.start(k));
                right += &put(r, &a)?;
                from = t.end(c);
            }
            right += &t.chars(from, t.len());
            return Some(format!("{}^({})={right}", put(r, &first.2)?, first.3));
        }
    }
    if !r.rotation {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    for (k, _, a, n, e) in &hits {
        out += &s.chars(from, s.start(*k));
        out += &format!("{}(({n})({a}))", r.name);
        from = s.end(*e);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 回転の行列の行を読む。一覧に行を足したときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if crate::implicit_maps::fragment() {
        return None;
    }
    let mut added = None;
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        if !own.contains('=') || !own.contains('(') || crate::derivatives::answered(&own).is_some() || rule(&own).is_some() {
            continue;
        }
        let Some(s) = Scan::new(&own) else { continue };
        let defined = src.lines().filter(|l| l.trim() != own).filter_map(rule).find(|r| !calls(&s, &r.name).is_empty());
        let mut notes = Vec::new();
        let r = match defined {
            Some(r) => r,
            None => {
                let all = calls(&s, "R");
                let settled = params.contains_key("R") || src.lines().any(|l| l.trim() != own && (left_name(l).as_deref() == Some("R") || l.trim_start().starts_with("R(") || l.trim_start().starts_with("R:")));
                // R の付いた所がどれも、角を入れた R(θ)
                let fine = !all.is_empty() && s.uses("R").count() == all.len() && all.iter().all(|(_, _, a)| angle(a)) && !own.contains(['⦃', '∈', '[', '\'', ';', ',']) && !["@diff", "@int", "@lim", "∂", "@grad"].iter().any(|w| own.contains(w));
                // R(θ)=1+cos θ は極方程式・関数の定義
                let head = all.first().is_some_and(|(k, c, a)| *k == 0 && s.tok(c + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)) && Scan::new(a).is_some_and(|t| t.len_tokens() == 1 && matches!(t.tok(0), Some(Tok::Var(v)) if v != "pi")) && all.len() == 1);
                if settled || !fine || head {
                    continue;
                }
                notes.push("R(θ) を決めた行が無いので、平面の回転の行列 (cos θ, −sin θ; sin θ, cos θ) と読みました".to_string());
                added = Some(format!("{}\nR(theta)={TURN}", added.as_deref().unwrap_or(src)));
                Rule { name: "R".into(), argument: "theta".into(), matrix: TURN.into(), rotation: true }
            }
        };
        if let Some(now) = powers(&own, &r) {
            if r.rotation && !now.contains('⟦') {
                notes.push(format!("{0}(θ)^k は、整数 k で {0}(kθ) と計算しました", r.name));
            }
            *row = now;
        }
        if !notes.is_empty() {
            told_with(row, notes, Vec::new());
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(src: &str, own: &str) -> String {
        let mut rows = [own.to_string()];
        open(src, &mut rows, &Params::new());
        rows[0].chars().filter(|c| !c.is_whitespace()).collect()
    }

    #[test]
    fn powers_with_letters_open() {
        assert_eq!(read("", "R(theta)^(n)=R(n theta)"), "⟦cos(theta),-sin(theta);sin(theta),cos(theta)⟧^(n)=⟦cos(ntheta),-sin(ntheta);sin(ntheta),cos(ntheta)⟧");
        assert_eq!(read("", "R(theta)^(m)R(theta)^(-n)=R((m-n)theta)"), "R((m)(theta))R((-n)(theta))=R((m-n)theta)");
        assert_eq!(read("R(t)=⟦1,t;0,1⟧", "R(a)^(n)=R(na)"), "⟦1,(a);0,1⟧^(n)=⟦1,(na);0,1⟧");
        // 関数の等式・極方程式・ほかの R
        assert_eq!(read("", "R(x+y)=R(x)R(y)"), "R(x+y)=R(x)R(y)");
        assert_eq!(read("", "R(theta)=1+cos theta"), "R(theta)=1+costheta");
        assert_eq!(open("R=3", &mut ["R(theta)=2R(0)".to_string()], &Params::new()), None);
    }
}
