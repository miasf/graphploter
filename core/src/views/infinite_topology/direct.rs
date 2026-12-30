//! 帰納極限 $\varinjlim X_n$（$X_n\subseteq X_{n+1}$、写像は包含）。包含の帰納極限は、合併 $\bigcup_nX_n$ と同じ集まり。
//!
//! 読む族は、端が番号の分数式の区間（$[0,1-\frac1n]$）と、$\mathbb Z$ の倍 $\frac1{m^n}\mathbb Z$。広がっていくことを示せたときだけ、
//! 合併の行に直して今までの道に渡す

use super::{lines, unknown};
use crate::scene::Scene;
use crate::textbook::index_sets::{interval, put, Ratio};
use crate::views::set_of_sets::{bare, matching, outside};
use crate::views::unbounded::{tidy, truth};
use crate::views::{Row, Shaped};

/// 族が広がっていくか。None は決められない
fn growing(body: &str, n: &str) -> Option<bool> {
    let ends = interval(body, &lines())?;
    let low = |_: &str| 1;
    for (k, (e, _)) in ends.iter().enumerate() {
        if e.infinity_sign() == Some(if k == 0 { -1 } else { 1 }) {
            continue;
        }
        let r = Ratio::of(e).filter(|r| r.divisor_positive(&low))?;
        let step = if k == 0 { r.sub(&r.next(n)) } else { r.next(n).sub(&r) };
        if !step.is_zero() && !step.positive(&low, false) {
            return if r.sub(&r.next(n)).positive(&low, true) || r.next(n).sub(&r).positive(&low, true) { Some(false) } else { None };
        }
    }
    Some(true)
}

/// $\frac1{m^n}\mathbb Z$ の m
fn scaled(body: &str, n: &str) -> Option<u64> {
    let t: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let t = bare(&t).strip_suffix('ℤ')?;
    let t = bare(t).strip_prefix("(1)/(")?.strip_suffix(')')?;
    let m = bare(t).strip_suffix(&format!("^({n})"))?;
    m.parse().ok().filter(|m| *m >= 2)
}

/// m の素因数の積
fn radical(mut m: u64) -> u64 {
    let (mut out, mut d) = (1, 2);
    while d * d <= m {
        if m % d == 0 {
            out *= d;
            while m % d == 0 {
                m /= d;
            }
        }
        d += 1;
    }
    out * m
}

/// 名前 `X_(n)` の族の中身
fn family(body: &str, n: &str) -> Option<String> {
    let t = bare(body);
    let (name, _) = t.split_once("_(").filter(|(_, r)| *r == format!("{n})"))?;
    lines().iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (own, letter) = h.trim().split_once("_(")?;
        (own == name).then(|| put(r, letter.strip_suffix(')')?, n))?
    })
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let Some(at) = text.find("@colim(") else { return Ok(Shaped::No) };
    let from = at + "@colim".len();
    let Some(end) = matching(&text[from..]).map(|e| from + e) else { return Ok(Shaped::No) };
    let n = text[from + 1..end].trim();
    let rest = &text[end + 1..];
    let cut = outside(rest, |c| "=≠∈⊆⊇≅".contains(c)).first().copied();
    let body = cut.map_or(rest, |(k, _)| &rest[..k]).trim();
    let own = family(body, n);
    let inner = own.as_deref().unwrap_or(body);
    let small = super::small(n).1;
    let shown = tidy(body).replace(&format!("_({n})"), small);
    let head = text[..at].trim();
    if let Some(m) = scaled(inner, n) {
        let note = format!("(1/{m}ⁿ)ℤ ⊆ (1/{m}ⁿ⁺¹)ℤ なので、包含の帰納極限は合併 ⋃ (1/{m}ⁿ)ℤ = ℤ[1/{m}]（分母が {m} の累乗になる分数の全体）です");
        if let Some((k, sign @ ('=' | '≠' | '≅'))) = cut.filter(|_| head.is_empty()) {
            let right: String = rest[k + sign.len_utf8()..].chars().filter(|c| !c.is_whitespace()).collect();
            let want = sign != '≠';
            let other = bare(&right).strip_prefix("ℤ@gauss(").and_then(|r| r.strip_suffix(')')).and_then(|r| bare(r).strip_prefix("(1)/(")?.strip_suffix(')')?.parse::<u64>().ok());
            let v = match (right.as_str(), other) {
                (_, Some(k)) if k >= 1 => Some(radical(m) == radical(k)),
                ("ℚ" | "ℤ" | "ℝ", _) => Some(false),
                _ => None,
            };
            let Some(v) = v else { return Ok(unknown("ℤ[1/m]・ℤ・ℚ・ℝ との等号だけ比べられます")) };
            let mut s = truth(v == want, &note);
            if !v && right == "ℚ" {
                s.note(format!("分母に {m} の約数でない素因数がある分数は入りません"));
            }
            return Ok(Shaped::Scene(s));
        }
        if head.is_empty() && cut.is_none() {
            let mut s = Scene::new(format!("帰納極限 colim {shown} = ℤ[1/{m}]"));
            s.note(note);
            return Ok(Shaped::Scene(s));
        }
        return Ok(joined(head, n, body, &rest[body_end(rest, cut)..], &note));
    }
    match growing(inner, n) {
        Some(true) => Ok(joined(head, n, body, &rest[body_end(rest, cut)..], &format!("{shown} は n が進むと広がるので、包含の帰納極限は合併 ⋃ {shown} です"))),
        Some(false) => Err(format!("{shown} は n が進むと広がる族ではないので、n 番から n+1 番への包含がなく、帰納極限が決まりません。X_n ⊆ X_{{n+1}} となる族にしてください")),
        None => Ok(unknown("帰納極限を決められるのは、端が番号の分数式で広がっていく区間と、(1/mⁿ)ℤ の族です")),
    }
}

fn body_end(rest: &str, cut: Option<(usize, char)>) -> usize {
    cut.map_or(rest.len(), |c| c.0)
}

/// 合併の文に
fn joined(head: &str, n: &str, body: &str, tail: &str, note: &str) -> Shaped {
    crate::expand::add_note(note);
    Shaped::Rewrite(format!("{head} @bigcup({n}; 1<={n}<=∞) {body}{tail}").trim().to_string())
}
