//! 開球 $B(x,\varepsilon)$ で書いた開集合・閉集合の定義。
//!
//! - $\forall p\in U\ \exists r>0\ B(p,r)\subseteq U$ と $\dots\forall y\,(\lVert p-y\rVert<r\Rightarrow y\in U)$ は「U は開集合」、
//!   $\forall p\in X\setminus F\ \exists r>0\ B(p,r)\cap F=\varnothing$ は「F は閉集合」と同じ文なので、言葉の行の道（`views/infinite_topology/line.rs`）に渡す。
//!   区間 $(x-r,x+r)$ で書いた行は、今までどおり式の計算で決める（反例の点も出る）
//! - ほかの所の、決めていない $B(c,r)$ は、中心が数なら区間 $(c-r,c+r)$、組なら円板・球の条件に開く。
//!   $B$ を自分で決めた行があれば、それが距離の球のときだけ、上の 2 つの文として読む

use super::page::{shown, Page};
use super::space::{bare, split, tight, World};
use super::Answer;

/// 括弧の終わりの後ろ
fn after(t: &str) -> Option<usize> {
    if !t.starts_with('(') {
        return None;
    }
    let mut depth = 0i32;
    for (k, c) in t.char_indices() {
        depth += i32::from("([⦃⟦".contains(c)) - i32::from(")]⦄⟧".contains(c));
        if depth == 0 {
            return (c == ')').then_some(k + 1);
        }
    }
    None
}

/// 開球の文字
const LETTERS: [&str; 3] = ["B", "U", "N"];

/// 頭の開球 `B(p,r)`・`B(p;r)`・`B_(r)(p)` の、文字・中心・半径・長さ
fn ball(t: &str) -> Option<(&'static str, String, String, usize)> {
    let head = LETTERS.into_iter().find(|h| t.starts_with(h))?;
    let rest = &t[head.len()..];
    if let Some(r) = rest.strip_prefix('_') {
        let e = if r.starts_with('(') { after(r)? } else { r.find('(')? };
        let q = &r[e..];
        let f = q.starts_with('(').then(|| after(q)).flatten()?;
        return Some((head, bare_point(&q[..f]), bare(&r[..e]).into(), t.len() - q.len() + f));
    }
    if !rest.starts_with('(') {
        return None;
    }
    let e = after(rest)?;
    let args = split(&rest[1..e - 1], |c| c == ',' || c == ';');
    let [p, r] = args[..] else { return None };
    (head == "B").then(|| (head, p.trim().into(), r.trim().into(), head.len() + e))
}

/// `(p)` は p、`(0,0)` は組のまま
fn bare_point(t: &str) -> String {
    bare(t).to_string()
}

/// 自分で決めた球が、距離の球か（決めていなければ、ふつうの球）
fn metric(letter: &str, page: &Page) -> bool {
    if !page.defined(letter) && !page.function(letter) {
        return true;
    }
    page.lines.iter().any(|l| {
        let Some((h, r)) = l.split_once('=') else { return false };
        let (h, r) = (tight(h), tight(r));
        let Some((_, p, e, n)) = ball(&h).filter(|b| b.3 == h.len()) else { return false };
        let _ = n;
        let Some((y, _)) = r.strip_prefix('⦃').and_then(|r| r.split_once('∣')) else { return false };
        [format!("abs({p}-{y})<{e}"), format!("abs({y}-{p})<{e}"), format!("@norm({p}-{y})<{e}"), format!("@norm({y}-{p})<{e}")].iter().any(|w| r.contains(w.as_str()))
    })
}

/// 開集合・閉集合の定義の文か
fn whole(line: &str, page: &Page) -> Option<Answer> {
    let t = tight(line);
    let r = t.strip_prefix("@forall")?;
    let e = after(r)?;
    let (p, set) = r[1..e - 1].split_once('∈')?;
    let r = r[e..].strip_prefix("@exists")?;
    let e = after(r)?;
    let (radius, range) = r[1..e - 1].split_once('∈')?;
    if range != "(0,∞)" {
        return None;
    }
    let body = bare(&r[e..]);
    // ℝⁿ から有限個の点を除いた集合
    let mut whole = tight(set);
    if let Some(r) = super::space::name(&whole).and_then(|n| page.named(&n)) {
        whole = tight(bare(&r));
    }
    let punctured = whole.split_once('∖').is_some_and(|(l, r)| (l.starts_with("ℝ^(") || l.starts_with("[-∞,∞]×")) && !l.contains('⦃') && r.starts_with('⦃') && r.ends_with('⦄') && !r.contains('∣'));
    let open = || if punctured { Answer::Own(super::Shown::truth(Some(true), "有限個の点の集合は閉集合なので、その補集合は開集合です")) } else { Answer::Text(format!("{set} は 開"), vec![format!("「{} のどの点にも、中に入る開球がある」は、{} が開集合という文です", shown(set), shown(set))]) };
    if let Some((letter, c, s, n)) = ball(body) {
        if c != p || s != radius || !metric(letter, page) {
            return None;
        }
        let rest = &body[n..];
        // 数直線の集合で、B を自分で決めてあれば、今までの道が式の計算で答える
        if page.function(letter) && !planar(set, page) {
            return None;
        }
        if rest.strip_prefix(['⊆', '⊂']) == Some(set) {
            return Some(open());
        }
        let closed = rest.strip_prefix('∩').and_then(|r| r.strip_suffix("=∅"))?;
        let (room, f) = set.rsplit_once('∖')?;
        return (bare(f) == bare(closed) && room.starts_with('ℝ')).then(|| Answer::Text(format!("{f} は 閉"), vec![format!("「{} の外のどの点にも、{} と交わらない開球がある」は、{} が閉集合という文です", shown(f), shown(f), shown(f))]));
    }
    // 区間で書いた文は、式の計算で決まらない集合（ℚ を使うもの）だけ
    if bare(body.split(['⊆', '⊂']).next()?) == format!("({p}-{radius},{p}+{radius})") && body.ends_with(set) && dense(set, page) {
        return Some(open());
    }
    // ∀y (‖p−y‖<r ⇒ y∈U)
    let r = body.strip_prefix("@forall")?;
    let e = after(r)?;
    let y = r[1..e - 1].split('∈').next()?;
    let (l, right) = bare(&r[e..]).split_once('⇒')?;
    let near = [format!("abs({p}-{y})<{radius}"), format!("abs({y}-{p})<{radius}"), format!("@norm({p}-{y})<{radius}"), format!("@norm({y}-{p})<{radius}")].contains(&bare(l).to_string());
    (near && bare(right) == format!("{y}∈{set}") && planar(set, page)).then(open)
}

/// 平面・空間の集合か（点が組の集合）
fn planar(set: &str, page: &Page) -> bool {
    let mut t = tight(set);
    for _ in 0..8 {
        if let Some(r) = super::space::name(&t).and_then(|n| page.named(&n)) {
            t = tight(&r);
        } else {
            break;
        }
    }
    let t = bare(&t);
    t.starts_with("⦃(") || t.starts_with("ℝ^") || t.starts_with("ℝ×") || split(t, |c| c == '×').len() > 1 || t.contains("@forall") || t.contains('ℚ')
}

/// ℚ を使って決めた集合か
fn dense(set: &str, page: &Page) -> bool {
    set.contains('ℚ') || super::space::name(set).and_then(|n| page.named(&n)).is_some_and(|r| r.contains('ℚ'))
}

/// 中心の文字が動く集合
fn room<'a>(line: &'a str, p: &str) -> Option<&'a str> {
    let k = line.match_indices(&format!("{p}∈")).map(|x| x.0).find(|k| !line[..*k].ends_with(char::is_alphanumeric))?;
    let rest = &line[k + p.len() + '∈'.len_utf8()..];
    let end = rest.char_indices().scan(0i32, |d, (j, c)| {
        *d += i32::from("([⦃⟦".contains(c)) - i32::from(")]⦄⟧".contains(c));
        Some((j, c, *d))
    }).find(|(_, c, d)| *d < 0 || *d == 0 && "∧∣,⇒".contains(*c)).map_or(rest.len(), |x| x.0);
    Some(&rest[..end])
}

/// 区間・並べた集合・∅ との等号か（$B(2,3)=\frac1{12}$ はベータ関数）
fn equals_a_set(line: &str) -> bool {
    let sides = split(line, |c| c == '=' || c == '≠');
    let pair = |t: &str| t.strip_prefix(['[', '(']).and_then(|r| r.strip_suffix([']', ')'])).is_some_and(|r| split(r, |c| c == ',').len() == 2);
    sides.len() == 2 && sides.iter().any(|t| *t == "∅" || t.starts_with('⦃') || pair(t))
}

/// 決めていない $B(c,r)$ を、区間・円板に開く
fn opened(line: &str, page: &Page) -> Option<Answer> {
    if page.defined("B") || page.function("B") || !(line.contains(['⊆', '⊂', '∩', '∪', '∈']) || equals_a_set(line)) {
        return None;
    }
    let mut out = String::new();
    let mut from = 0;
    let mut told: Vec<String> = Vec::new();
    let squeezed = tight(line);
    for (k, _) in line.match_indices('B') {
        if k < from || line[..k].ends_with(|c: char| c.is_alphanumeric() || "_{@".contains(c)) {
            continue;
        }
        let Some((_, p, r, n)) = ball(&line[k..]) else { continue };
        let point = tight(&p);
        let new = if point.starts_with('(') && split(bare_tuple(&point)?, |c| c == ',').len() > 1 {
            let c = split(bare_tuple(&point)?, |c| c == ',');
            let names = ["x", "y", "z"];
            if c.len() > 3 {
                return None;
            }
            let v = &names[..c.len()];
            format!("⦃({})∣{}<({r})^(2)⦄", v.join(","), v.iter().zip(&c).map(|(v, c)| format!("({v}-({c}))^(2)")).collect::<Vec<_>>().join("+"))
        } else if page.number(&point).is_some() || room(&squeezed, &point).is_some_and(|s| !planar(s, page)) {
            format!("({p}-({r}),{p}+({r}))")
        } else {
            return None;
        };
        out.push_str(&line[from..k]);
        out.push_str(&new);
        from = k + n;
        let note = format!("{} は、中心 {}・半径 {} の開いた球（数直線なら区間）と読みました", shown(&line[k..k + n]), shown(&point), shown(&r));
        if !told.contains(&note) {
            told.push(note);
        }
    }
    if from == 0 {
        return None;
    }
    out.push_str(&line[from..]);
    Some(Answer::Text(out, told))
}

fn bare_tuple(t: &str) -> Option<&str> {
    t.strip_prefix('(')?.strip_suffix(')')
}

pub(super) fn read(line: &str, page: &Page) -> Option<Answer> {
    whole(line, page).or_else(|| opened(line, page))
}
