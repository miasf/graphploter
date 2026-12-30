//! 縮んでいく集合の逆極限 $\varprojlim X_n$（$X_{n+1}\subseteq X_n$、写像は包含）。$\mathbb Z/m^n\mathbb Z$ の逆極限は `views/unbounded/inverse.rs`。
//!
//! 元は、つじつまの合う列 $(x_1,x_2,\dots)$（$x_n\in X_n$、$x_{n+1}$ を写すと $x_n$）。写像が包含なら $x_{n+1}=x_n$ なので、
//! どの項も同じ列で、その値は $\bigcap_nX_n$ の元。区間の端が番号の分数式で、単調と示せるときだけ決める

use super::terms;
use super::{lines, unknown};
use crate::scene::Scene;
use crate::textbook::index_sets::{interval, put, Ratio};
use crate::textbook::padic::parsed;
use crate::views::recursion::limit::shown;
use crate::views::set_of_sets::{bare, braced, matching, outside, split};
use crate::views::unbounded::{tidy, truth};
use crate::views::{Row, Shaped};

/// 端 1 つの動き方
#[derive(PartialEq, Clone, Copy)]
enum Way {
    Still,
    /// 内側へ
    In,
}

/// 共通部分の端: 値と、含まないか
struct End {
    at: crate::exact::num::Rat,
    open: bool,
}

/// $\bigcap_nX_n$ の両端。どちらかの端が ∞ なら None の端
fn common(body: &str, n: &str) -> Result<Option<[Option<End>; 2]>, String> {
    const FORM: &str = "決められるのは、区間の端が番号の分数式で、X_{n+1} ⊆ X_n と示せる族だけです";
    let one = put(body, n, n).ok_or(FORM)?;
    let Some(ends) = interval(&one, &lines()) else { return Err(FORM.into()) };
    let low = |_: &str| 1;
    let mut out: Vec<Option<End>> = Vec::new();
    let mut far = false;
    for (k, (e, open)) in ends.iter().enumerate() {
        if e.infinity_sign() == Some(if k == 0 { -1 } else { 1 }) {
            out.push(None);
            continue;
        }
        let r = Ratio::of(e).filter(|r| r.divisor_positive(&low)).ok_or(FORM)?;
        let (step, back) = (r.next(n).sub(&r), r.sub(&r.next(n)));
        let way = if step.is_zero() {
            Way::Still
        } else if (if k == 0 { &step } else { &back }).positive(&low, true) {
            Way::In
        } else {
            return Err("X_{n+1} ⊆ X_n ではないので、X_{n+1} から X_n への写像が、包含では決まりません。写像 fₙ を決めた逆極限は、まだ読めません".into());
        };
        match r.limit(n).and_then(|l| l.number()) {
            Some(at) => out.push(Some(End { at, open: way == Way::Still && *open })),
            // 端が ∞ へ行けば、どの点もいつか外れる
            None if way == Way::In => {
                far = true;
                out.push(None);
            }
            None => return Err(FORM.into()),
        }
    }
    // 初めの区間が空・端が行き違えば空
    let [Some(a), Some(b)] = &out[..] else {
        let [a, b]: [Option<End>; 2] = out.try_into().map_err(|_| FORM)?;
        return Ok((!far).then_some([a, b]));
    };
    if far || a.at > b.at || a.at == b.at && (a.open || b.open) {
        return Ok(None);
    }
    let [a, b]: [Option<End>; 2] = out.try_into().map_err(|_| FORM)?;
    Ok(Some([a, b]))
}

fn has(ends: &[Option<End>; 2], x: &crate::exact::num::Rat) -> bool {
    ends[0].as_ref().is_none_or(|e| *x > e.at || *x == e.at && !e.open) && ends[1].as_ref().is_none_or(|e| *x < e.at || *x == e.at && !e.open)
}

const CONDITION: &str = "元は、xₙ ∈ Xₙ で、xₙ₊₁ を Xₙ へ写すと xₙ になる列 (x₁, x₂, …)。写像は包含と読んだので xₙ₊₁ = xₙ、つまりどの項も同じ列です";

/// ℤ/mⁿℤ の族か（その文）
fn powers(body: &str, n: &str) -> Option<String> {
    let all = lines();
    let right = all.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (name, letter) = h.trim().split_once("_(")?;
        let letter = letter.strip_suffix(')')?;
        (body.trim() == format!("{name}_({n})")).then(|| put(r, letter, n))?
    })?;
    let t = bare(&right).to_string();
    (t.starts_with("ℤ/") && t.ends_with('ℤ')).then_some(t)
}

/// 定義の式で書いた逆極限 $\{(x_n)\in\prod_nX_n\mid x_{n+1}=x_n\}$・$\{\dots\mid x_{n+1}\equiv x_n\pmod{m^n}\}$ を、`@invlim(n) X_(n)` に
fn defined(text: &str) -> Option<String> {
    let inner = braced(bare(text))?;
    let (k, bar) = outside(inner, |c| c == '∣').first().copied()?;
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let head = tight(&inner[..k]);
    // 点は (x_(n)) か x
    let point = head.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(&head).to_string();
    let x = point.split_once("_(").map_or(point.as_str(), |p| p.0).to_string();
    let parts = split(inner[k + bar.len_utf8()..].trim(), |c| c == '∧');
    let [place, cond] = parts.as_slice() else { return None };
    let (l, set) = bare(place).split_once('∈')?;
    if tight(l) != head {
        return None;
    }
    let p = crate::views::unbounded::products::product_of(set)?;
    if !p.first.is_empty() || p.from != 1 {
        return None;
    }
    let mut cond = bare(cond).to_string();
    let mut n = p.letter.clone();
    if let Some(rest) = cond.strip_prefix("@forall") {
        let e = matching(rest).filter(|_| rest.is_char_boundary(1))?;
        let (v, on) = rest[1..e].split_once('∈')?;
        if !["ℕ", "ℤ"].contains(&on.trim()) {
            return None;
        }
        n = v.trim().to_string();
        cond = bare(rest[e + 1..].trim_start_matches([' ', ','])).to_string();
    }
    let body = put(&p.body, &p.letter, &n)?;
    let flat = tight(&cond).replace(&format!("({x}_({n}))"), "A").replace(&format!("({x}_({n}+1))"), "B").replace(&format!("{x}_({n})"), "A").replace(&format!("{x}_({n}+1)"), "B");
    let modulus = bare(&body).strip_prefix("ℤ/").and_then(|t| t.strip_suffix('ℤ')).map(tight);
    let fits = match modulus {
        Some(m) => [format!("mod(B-A,{m})=0"), format!("mod(A-B,{m})=0")].contains(&flat),
        None => ["A=B", "B=A"].contains(&flat.as_str()),
    };
    fits.then(|| format!("@invlim({n}) {body}"))
}

/// 定義の式で書いた逆極限の行と、その元の所属
pub(super) fn written(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains("@prod") || !text.contains('∣') {
        return Ok(Shaped::No);
    }
    let marks = outside(text, |c| "=≠∈∉⊆⊇∧∨⇒⇔<>≤≥".contains(c));
    let made = match marks[..] {
        [] => defined(text),
        [(k, sign @ ('∈' | '∉'))] => defined(&text[k + sign.len_utf8()..]).map(|t| format!("{}{sign} {t}", &text[..k])),
        _ => None,
    };
    let Some(t) = made else { return Ok(Shaped::No) };
    again(row, &t)
}

/// 書き直した文 `@invlim(n) …` を、もう一度読む
fn again(from: &Row, text: &str) -> Result<Shaped, String> {
    let next = Row { source: text, params: from.params, space: from.space, view: from.view, flat: from.flat, coarse: from.coarse, draw: from.draw, settings: from.settings };
    match row(&next)? {
        Shaped::No => crate::views::unbounded::row(&next),
        s => Ok(s),
    }
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let from = text.find("@invlim(").unwrap_or(0);
    let Some(end) = matching(&text[from + "@invlim".len()..]).map(|e| from + "@invlim".len() + e) else { return Ok(Shaped::No) };
    let (n, body) = (text[from + "@invlim(".len()..end].trim(), bare(&text[end + 1..]));
    // ℤ/mⁿℤ の行は、前からある道
    let modular = |t: &str| t.strip_prefix("ℤ/").and_then(|t| t.strip_suffix(&format!("^({n})ℤ"))).is_some();
    if modular(body) {
        return Ok(Shaped::No);
    }
    if let Some(t) = powers(body, n) {
        if modular(&t) {
            return again(row, &format!("{}@invlim({n}) {t}", &text[..from]));
        }
        return Ok(unknown("ℤ/mⁿℤ のほかの剰余の環の逆極限は、写像の向きが番号の大小だけでは決まりません"));
    }
    if body.starts_with("ℤ/") {
        return Ok(unknown("ℤ/nℤ の逆極限は、n が割り切る順に写像を並べます。読めるのは ℤ/mⁿℤ の形だけです"));
    }
    let head = text[..from].trim();
    // 逆極限と区間の等号: 包含の逆極限は、共通部分と同じ集まり
    if let ("", [(k, sign @ ('=' | '≠' | '≅'))]) = (head, outside(body, |c| "=≠≅".contains(c)).as_slice()) {
        let (family, right) = (bare(&body[..*k]), body[k + sign.len_utf8()..].trim());
        return Ok(match common(family, n) {
            Err(why) => unknown(&why),
            Ok(_) => {
                crate::expand::add_note("包含の逆極限の元は同じ値を並べた列 (x, x, x, …) なので、共通部分 ⋂ Xₙ と同じ集まりです（x と列を同じものと見ます）");
                Shaped::Rewrite(format!("@bigcap({n}; 1<={n}<=∞) {family}{}{right}", if *sign == '≠' { '≠' } else { '=' }))
            }
        });
    }
    let ends = match common(body, n) {
        Ok(e) => e,
        Err(why) => return Ok(unknown(&why)),
    };
    let set = |e: &[Option<End>; 2]| {
        let one = |e: &Option<End>, inf: &str| e.as_ref().map_or(inf.to_string(), |e| shown(&e.at));
        format!("{}{}, {}{}", if e[0].as_ref().is_none_or(|e| e.open) { "(" } else { "[" }, one(&e[0], "−∞"), one(&e[1], "∞"), if e[1].as_ref().is_none_or(|e| e.open) { ")" } else { "]" })
    };
    let point = ends.as_ref().and_then(|e| e[0].as_ref().zip(e[1].as_ref())).filter(|(a, b)| a.at == b.at).map(|(a, _)| shown(&a.at));
    let meet = match (&ends, &point) {
        (None, _) => "⋂ Xₙ = ∅".to_string(),
        (_, Some(p)) => format!("⋂ Xₙ = {{{p}}}"),
        (Some(e), _) => format!("⋂ Xₙ = {}", set(e)),
    };
    if head.is_empty() {
        let kind = match (&ends, &point) {
            (None, _) => "空集合".to_string(),
            (_, Some(p)) => format!("1 点（列 ({p}, {p}, {p}, …) だけ）"),
            (Some(e), _) => format!("{} と同じ集まり（同じ値を並べた列の全体）", set(e)),
        };
        let mut s = Scene::new(format!("逆極限 lim {}: {kind}", tidy(body).replace(&format!("_({n})"), super::small(n).1)));
        s.note(CONDITION);
        s.note(meet);
        return Ok(Shaped::Scene(s));
    }
    // 元の所属
    let marks = outside(head, |c| "=≠∈∉⊆⊇∧∨⇒⇔<>≤≥".contains(c));
    let [(k, sign @ ('∈' | '∉'))] = marks[..] else {
        return Err("逆極限の行に書けるのは、その集合だけか、元の所属（(0, 0, 0, …) ∈ …）です".into());
    };
    let left = head[..k].trim();
    if !head[k + sign.len_utf8()..].trim().is_empty() {
        return Ok(Shaped::No);
    }
    let want = sign == '∈';
    let Some(inner) = left.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|_| matching(left) == Some(left.len() - 1)) else { return Ok(unknown("元は、(0, 0, 0, …) のように並べた列で書いてください")) };
    let items = split(inner, |c| c == ',');
    let [first @ .., "…"] = items.as_slice() else { return Ok(unknown("元は限りなく続く列です。(0, 0, 0, …) のように … を付けてください")) };
    let Some(v) = first.iter().map(|t| parsed(t).and_then(|e| terms::exact(&e))).collect::<Option<Vec<_>>>() else { return Ok(unknown("列の項は、分数で書いてください")) };
    let mut s = if let Some(k) = v.windows(2).position(|w| w[0] != w[1]) {
        truth(!want, &format!("{} 番の項 {} を X_{} へ写しても {} のままで、{} 番の項 {} と合いません", k + 2, shown(&v[k + 1]), k + 1, shown(&v[k + 1]), k + 1, shown(&v[k])))
    } else {
        let Some(x) = v.first().filter(|_| v.len() > 1) else { return Ok(unknown("「…」の先の規則が決まるように、2 つ以上の項を書いてください")) };
        let inside = ends.as_ref().is_some_and(|e| has(e, x));
        truth(inside == want, &format!("どの項も {} の列で、{} は ⋂ Xₙ に{}", shown(x), shown(x), if inside { "入ります" } else { "入りません" }))
    };
    s.note(CONDITION);
    s.note(meet);
    Ok(Shaped::Scene(s))
}
