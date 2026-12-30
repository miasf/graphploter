//! 行の終わりの言葉を、主語・位相・性質・否定に分ける。
//!
//! 画面は `\text{ is not compact}` を ` isnotcompact`、`\text{ は箱の位相で開}` を ` は箱の位相で開` にする。言葉の全部が下の表に当てはまる行だけを受け持つ

use crate::views::set_of_sets::outside;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Trait {
    Compact,
    Open,
    Closed,
    /// 開かつ閉
    Clopen,
    Bounded,
    /// 有界で閉
    Tight,
    Connected,
    Converges,
}

/// どの位相で
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    /// 書いていない（ℝ の部分集合ならふつうの位相、直積なら積の位相）
    Usual,
    Product,
    Box,
}

#[derive(Debug, Clone)]
pub(super) struct Said {
    pub subject: String,
    pub place: Place,
    pub trait_: Trait,
    /// 「でない」
    pub not: bool,
    /// 収束する先（書いてあれば）
    pub to: Option<String>,
}

impl Place {
    pub fn word(self) -> &'static str {
        if self == Place::Box { "箱の位相" } else { "直積の位相" }
    }
}

/// 初めに当てはまる頭を外す
fn cut<'a>(t: &'a str, heads: &[&str]) -> Option<&'a str> {
    heads.iter().find_map(|h| t.strip_prefix(h))
}

/// 位相の言葉（`箱の位相で`・`ℝの中で`）と、その残り
fn japanese_place(t: &str) -> (Place, &str) {
    if let Some(r) = cut(t, &["箱の位相では", "箱の位相で", "箱位相で", "箱型位相で"]) {
        return (Place::Box, r);
    }
    if let Some(r) = cut(t, &["直積の位相では", "直積の位相で", "直積位相で", "積の位相では", "積の位相で", "積位相で"]) {
        return (Place::Product, r);
    }
    (Place::Usual, cut(t, &["ℝの中で", "ℝで", "ℝの"]).unwrap_or(t))
}

fn japanese(tail: &str) -> Option<(Place, Trait, bool, Option<String>)> {
    let (place, mut t) = japanese_place(tail);
    let mut not = false;
    for end in ["です", "である", "だ"] {
        t = t.strip_suffix(end).unwrap_or(t);
    }
    // 収束する先: 「0 に収束する」
    for (end, no) in [("収束する", false), ("収束します", false), ("収束しない", true), ("収束しません", true)] {
        if let Some(r) = t.strip_suffix(end) {
            let to = r.strip_suffix('に').map(str::to_string);
            // 「0 に箱の位相で収束する」も
            let (inner, to) = match to {
                Some(to) => (Place::Usual, Some(to)),
                None if r.is_empty() => (Place::Usual, None),
                None => {
                    let k = r.find('に')?;
                    let (p, rest) = japanese_place(&r[k + 'に'.len_utf8()..]);
                    if !rest.is_empty() || p == Place::Usual {
                        return None;
                    }
                    (p, Some(r[..k].to_string()))
                }
            };
            return Some((if place == Place::Usual { inner } else { place }, Trait::Converges, no, to));
        }
    }
    for end in ["ではありません", "でありません", "ではない", "でない"] {
        if let Some(r) = t.strip_suffix(end) {
            (t, not) = (r, true);
            break;
        }
    }
    for (whole, tr) in [("開いて", Trait::Open), ("閉じて", Trait::Closed)] {
        match t.strip_prefix(whole) {
            Some("いる") => return Some((place, tr, not, None)),
            Some("いない") => return Some((place, tr, !not, None)),
            _ => {}
        }
    }
    let t = ["な部分集合", "部分集合", "な集合", "集合"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t);
    let tr = match t {
        "コンパクト" => Trait::Compact,
        "開" => Trait::Open,
        "閉" => Trait::Closed,
        "開かつ閉" | "閉かつ開" | "開閉" => Trait::Clopen,
        "有界" => Trait::Bounded,
        "有界閉" | "有界な閉" | "有界かつ閉" | "閉かつ有界" => Trait::Tight,
        // 直積と数直線の集合だけを決めるので、弧状連結と連結は同じ
        "連結" | "弧状連結" => Trait::Connected,
        _ => return None,
    };
    Some((place, tr, not, None))
}

fn english(tail: &str) -> Option<(Place, Trait, bool, Option<String>)> {
    let t = tail.to_ascii_lowercase();
    let place = |t: &str| match t {
        "" | "inℝ" => Some(Place::Usual),
        "intheboxtopology" | "inbox" | "(box)" => Some(Place::Box),
        "intheproducttopology" | "inproduct" | "(product)" => Some(Place::Product),
        _ => None,
    };
    for (head, not) in [("doesnotconverge", true), ("doesn'tconverge", true), ("converges", false)] {
        if let Some(r) = t.strip_prefix(head) {
            if let Some(p) = place(r) {
                return Some((p, Trait::Converges, not, None));
            }
            let to = r.strip_prefix("to")?;
            let k = to.find("inthe").unwrap_or(to.len());
            return Some((place(&to[k..])?, Trait::Converges, not, Some(to[..k].to_string())));
        }
    }
    let r = cut(&t, &["is", "are"]).unwrap_or(&t);
    let (r, not) = cut(r, &["not", "n't"]).map_or((r, false), |r| (r, true));
    let r = cut(r, &["an", "a"]).filter(|r| cut(r, &["compact", "open", "closed", "clopen", "bounded", "connected"]).is_some()).unwrap_or(r);
    let (word, tr) = [
        ("compact", Trait::Compact),
        ("closedandbounded", Trait::Tight),
        ("boundedandclosed", Trait::Tight),
        ("openandclosed", Trait::Clopen),
        ("clopen", Trait::Clopen),
        ("open", Trait::Open),
        ("closed", Trait::Closed),
        ("bounded", Trait::Bounded),
        ("pathconnected", Trait::Connected),
        ("path-connected", Trait::Connected),
        ("connected", Trait::Connected),
    ]
    .into_iter()
    .find(|(w, _)| r.starts_with(w))?;
    let r = &r[word.len()..];
    let r = cut(r, &["subset", "set"]).unwrap_or(r);
    Some((place(r)?, tr, not, None))
}

/// 行の文 `ℝ∖U はコンパクト`・`K isnotcompact`
pub(super) fn read(text: &str) -> Option<Said> {
    // 字の並びだけで、すぐ帰る
    const WORDS: [&str; 13] = ["コンパクト", "開", "閉", "有界", "連結", "収束", "compact", "open", "closed", "bounded", "connected", "converge", "Compact"];
    if !WORDS.iter().any(|w| text.contains(w)) {
        return None;
    }
    let solid = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let said = |k: usize, tail: Option<(Place, Trait, bool, Option<String>)>| {
        let subject = text[..k].trim();
        let (place, trait_, not, to) = tail?;
        (!subject.is_empty() && !subject.contains(['⇒', '⇔', '"', '`'])).then(|| Said { subject: subject.into(), place, trait_, not, to })
    };
    if let Some((k, c)) = outside(text, |c| c == 'は').first().copied() {
        return said(k, japanese(&solid(&text[k + c.len_utf8()..])));
    }
    // 英語: 空白の後から終わりまでの全部が言葉
    let gaps = outside(text, char::is_whitespace);
    gaps.iter().find_map(|(k, _)| said(*k, english(&solid(&text[*k..]))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tails() {
        let of = |t: &str| read(t).map(|s| (s.subject, s.place, s.trait_, s.not));
        assert_eq!(of("ℝ∖U はコンパクト"), Some(("ℝ∖U".into(), Place::Usual, Trait::Compact, false)));
        assert_eq!(of("K isnotcompact"), Some(("K".into(), Place::Usual, Trait::Compact, true)));
        assert_eq!(of("A は箱の位相で開"), Some(("A".into(), Place::Box, Trait::Open, false)));
        assert_eq!(of("A は閉集合でない"), Some(("A".into(), Place::Usual, Trait::Closed, true)));
        assert_eq!(of("A は ℝ のコンパクト集合"), Some(("A".into(), Place::Usual, Trait::Compact, false)));
        assert_eq!(of("A isanopenset"), Some(("A".into(), Place::Usual, Trait::Open, false)));
        assert_eq!(of("x^((n)) は箱の位相で収束しない"), Some(("x^((n))".into(), Place::Box, Trait::Converges, true)));
        assert_eq!(read("x^((n)) は 0 に箱の位相で収束する").and_then(|s| s.to), Some("0".into()));
        // 言葉の全部が当てはまらない行は、受け持たない
        assert_eq!(of("A は開いた箱"), None);
        assert_eq!(of("{open}(x)=x"), None);
        assert_eq!(of("K iscompact⇒K isclosed"), None);
    }
}
