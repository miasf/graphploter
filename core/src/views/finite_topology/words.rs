//! 有限の位相空間の、言葉の行: $(X,T)\text{ はハウスドルフ}$・$T\text{ は }X\text{ の位相}$・$\{2,3\}\text{ は }(X,T)\text{ で閉}$。
//!
//! 開集合の全部を見て決める。連結・コンパクトも、数直線の意味でなく $T$ の中の意味で答える（言葉の行の一般の道より先に見る）

use super::{pair, Pair, Space};
use crate::views::set_of_sets::{bare, name_of, outside, value_of};
use crate::views::unbounded::truth;
use crate::views::{Row, Shaped};

fn solid(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 行を、主語と言葉（空白なし）に
fn said(text: &str) -> Option<(&str, String)> {
    if let Some((k, c)) = outside(text, |c| c == 'は').first().copied() {
        return Some((text[..k].trim(), solid(&text[k + c.len_utf8()..])));
    }
    let k = text.find(" is")?;
    Some((text[..k].trim(), solid(&text[k..])))
}

/// 式の一覧の、名前 `n` の空間の行 S=(X,T)
fn named(n: &str) -> Option<Pair> {
    crate::expand::current_defs().views.lines().iter().filter_map(|l| pair(l)).find(|p| p.name.as_deref() == Some(n))
}

fn space_of(text: &str) -> Option<Pair> {
    let t = text.trim();
    let p = if t.starts_with('(') { pair(t)? } else { named(&name_of(t)?)? };
    // 開区間 (0,1) や、族でない組は、ほかの機能の行
    (value_of(&p.second).ok()?.listed().ok()?.items()?.iter().any(|i| matches!(i, crate::views::set_of_sets::Item::Set(_)))).then_some(p)
}

/// 足りない集合の並び
fn lacking(s: &Space) -> Option<String> {
    let v = s.missing().unwrap_or_default();
    (!v.is_empty()).then(|| v.iter().take(6).map(|c| s.tell(*c)).collect::<Vec<_>>().join("、"))
}

/// 2 点の分け方: 分けられない初めの組
fn unseparated(s: &Space, apart: impl Fn(u64, u64, usize, usize) -> bool) -> Option<(usize, usize)> {
    let near = s.near();
    let n = s.names.len();
    (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).find(|&(i, j)| !apart(near[i], near[j], i, j))
}

fn answer(v: bool, not: bool, why: &str) -> Shaped {
    Shaped::Scene(truth(v != not, why))
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains('は') && !text.contains(" is") {
        return Ok(Shaped::No);
    }
    let Some((subject, tail)) = said(text) else { return Ok(Shaped::No) };
    let mut t = tail.as_str();
    for e in ["です", "である", "だ"] {
        t = t.strip_suffix(e).unwrap_or(t);
    }
    let (t, mut not) = ["ではありません", "ではない", "でない"].iter().find_map(|e| t.strip_suffix(e)).map_or((t, false), |r| (r, true));
    let t = t.strip_prefix("isnot").map_or(t.to_string(), |r| {
        not = !not;
        format!("is{r}")
    });
    // T は X の位相・T は位相
    let family = |x: Option<&str>| -> Result<Shaped, String> {
        let Some(name) = name_of(subject) else { return Ok(Shaped::No) };
        let Some(items) = value_of(&name).ok().and_then(|v| v.listed().ok()) else { return Ok(Shaped::No) };
        let Some(items) = items.items() else { return Ok(Shaped::No) };
        // 台を書いていなければ、いちばん大きい集合
        let ground = match x {
            Some(x) => value_of(x)?,
            None => match items.iter().filter_map(|i| if let crate::views::set_of_sets::Item::Set(u) = i { Some(u) } else { None }).max_by(|a, b| a.count().unwrap_or(0.0).total_cmp(&b.count().unwrap_or(0.0))) {
                Some(u) => u.clone(),
                None => return Ok(Shaped::No),
            },
        };
        let s = match Space::new(&ground, &value_of(&name)?) {
            Ok(s) => s,
            Err(why) => return Ok(answer(false, not, &why)),
        };
        Ok(match lacking(&s) {
            None => answer(true, not, "∅ と全体が入り、2 つずつの和集合と共通部分がどれも入っています"),
            Some(v) => answer(false, not, &format!("和集合・共通部分・∅・全体のうち、足りない集合があります: {v}")),
        })
    };
    if matches!(t.as_str(), "位相" | "isatopology") {
        return family(None);
    }
    if let Some(x) = ["の位相", "上の位相"].iter().find_map(|w| t.strip_suffix(w)).filter(|x| !x.is_empty()).or_else(|| t.strip_prefix("isatopologyon")) {
        return family(Some(x));
    }
    if let Some(p) = space_of(subject) {
        let s = p.space().map_err(|e| format!("{}: {e}", p.shown()))?;
        let lack = lacking(&s);
        if matches!(t.as_str(), "位相空間" | "isatopologicalspace") {
            return Ok(answer(lack.is_none(), not, &lack.map_or("∅ と全体が入り、2 つずつの和集合と共通部分がどれも入っています".into(), |v| format!("足りない集合があります: {v}"))));
        }
        const WORDS: [&str; 22] = ["連結", "isconnected", "弧状連結", "コンパクト", "iscompact", "ハウスドルフ", "ハウスドルフ空間", "isHausdorff", "T_2", "T_2空間", "T_1", "T_1空間", "isT_1", "T_0", "T_0空間", "isT_0", "離散", "離散空間", "離散位相", "isdiscrete", "isT_2", "ispathconnected"];
        if !WORDS.contains(&t.as_str()) {
            return Ok(Shaped::No);
        }
        if let Some(v) = lack {
            return Err(format!("{} は位相空間になっていません（足りない集合: {v}）", p.shown()));
        }
        let name = |k: usize| s.names[k].clone();
        return Ok(match t.as_str() {
            "連結" | "isconnected" | "弧状連結" | "ispathconnected" => {
                let parts = s.parts();
                let why = if parts.len() > 1 { format!("交わらない開集合 {} と {} に分かれます", s.tell(parts[0]), s.tell(s.whole() & !parts[0])) } else { "開かつ閉な集合は ∅ と全体だけです（有限の位相空間では、弧状連結と連結は同じです）".into() };
                answer(parts.len() <= 1, not, &why)
            }
            "コンパクト" | "iscompact" => answer(true, not, "開集合が有限個なので、どの開被覆も有限個の開集合でできています"),
            "T_0" | "T_0空間" | "isT_0" => {
                let bad = unseparated(&s, |a, b, _, _| a != b);
                answer(bad.is_none(), not, &bad.map_or("どの 2 点も、片方だけを含む開集合があります".into(), |(i, j)| format!("{} と {} は、同じ開集合にだけ入ります", name(i), name(j))))
            }
            "T_1" | "T_1空間" | "isT_1" => {
                let bad = unseparated(&s, |a, b, i, j| a >> j & 1 == 0 && b >> i & 1 == 0);
                answer(bad.is_none(), not, &bad.map_or("どの 1 点の集合も閉集合です".into(), |(i, j)| format!("{} と {} のどちらか片方の開近傍は、いつももう片方を含みます", name(i), name(j))))
            }
            _ => {
                // 有限なら、ハウスドルフと離散は同じ
                let bad = unseparated(&s, |a, b, _, _| a & b == 0);
                let why = bad.map_or_else(|| "どの 2 点も、交わらない開集合で分けられます（有限の位相空間では、離散位相のときだけ）".to_string(), |(i, j)| format!("{} を含む最小の開集合 {} と、{} を含む最小の開集合 {} が交わります", name(i), s.tell(s.near()[i]), name(j), s.tell(s.near()[j])));
                answer(bad.is_none(), not, &why)
            }
        });
    }
    // A は (X,T) で閉・A は T の閉集合
    let place = ["で開集合", "で閉集合", "で開", "で閉", "の開集合", "の閉集合", "に関して開", "に関して閉"].iter().find_map(|w| t.strip_suffix(w).map(|p| (p.to_string(), w.contains('開'))));
    let Some((place, open)) = place else { return Ok(Shaped::No) };
    let p = match space_of(&place) {
        Some(p) => p,
        // 族の名前 T だけなら、式の一覧の (X,T)
        None => {
            let Some(n) = name_of(&place) else { return Ok(Shaped::No) };
            let own = crate::expand::current_defs().views.lines().iter().filter_map(|l| pair(l)).find(|p| name_of(&p.second).as_deref() == Some(n.as_str()));
            let Some(p) = own.or_else(|| {
                // 台は、族のいちばん大きい集合の名前
                let l = crate::expand::current_defs().views.lines().iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(n.as_str())).map(|p| p.1.to_string()))?;
                let inner = crate::views::set_of_sets::braced(bare(&l))?.to_string();
                let x = crate::views::set_of_sets::split(&inner, |c| c == ',').into_iter().filter_map(name_of).find(|x| x != "∅")?;
                Some(Pair { name: None, first: x, second: n.clone() })
            }) else { return Ok(Shaped::No) };
            if space_of(&format!("({},{})", p.first, p.second)).is_none() {
                return Ok(Shaped::No);
            }
            p
        }
    };
    let s = p.space().map_err(|e| format!("{}: {e}", p.shown()))?.checked(&p.shown())?;
    let a = s.code(&value_of(subject)?).map_err(|e| format!("{}: {e}", p.shown()))?;
    let rest = s.whole() & !a;
    Ok(if open {
        answer(s.has(a), not, &format!("{} は、開集合の族に{}", s.tell(a), if s.has(a) { "入っています" } else { "入っていません" }))
    } else {
        answer(s.has(rest), not, &format!("補集合 {} は、開集合の族に{}", s.tell(rest), if s.has(rest) { "入っています" } else { "入っていません" }))
    })
}
