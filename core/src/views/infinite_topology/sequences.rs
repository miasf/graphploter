//! 数列の列 $x^{(n)}=(x^{(n)}_1,x^{(n)}_2,\dots)$ の収束。
//!
//! - **直積の位相**: どの座標 $k$ でも $x^{(n)}_k\to a_k$ となること
//! - **箱の位相**: そのうえで、有限個の座標を除いて、いつかはちょうど $x^{(n)}_k=a_k$ となること（そうでなければ、
//!   項と違う座標を 1 つずつ避ける箱 $\prod(a_k-\varepsilon_k,a_k+\varepsilon_k)$ に、いつまでも入らない）
//!
//! 有限個の組 $(\frac1n,\frac1n)$・数 $\frac1n$ は、座標が有限個のときで、2 つの位相は同じ

use super::terms::{self, Fate, Goal, Term};
use super::words::{Place, Said, Trait};
use super::{lines, unknown};
use crate::scene::Scene;
use crate::textbook::index_sets::Ratio;
use crate::textbook::padic::parsed;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};
use crate::views::unbounded::truth;
use crate::views::{Row, Shaped};

/// 数列の列
struct Sequence {
    name: String,
    /// 番号の文字
    n: String,
    coordinates: Coordinates,
    /// 「…」をどう読んだか
    note: String,
}

enum Coordinates {
    Endless(Term),
    /// 有限個の組・数
    Finite(Vec<Term>),
}

/// 左辺 `x^((n))`・`x_(n)` の、名前と番号
fn head(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let (name, rest) = t.split_once("^((").and_then(|(a, r)| Some((a, r.strip_suffix("))")?))).or_else(|| t.split_once("_(").and_then(|(a, r)| Some((a, r.strip_suffix(')')?))))?;
    let n = rest.trim();
    (n.chars().count() == 1 && n.starts_with(char::is_alphabetic)).then(|| Some((name_of(name)?, n.to_string())))?
}

/// 行の終わりの `∈ℝ^(ℕ)`・` in ℝ^(ℕ)` を外す
fn placed(text: &str) -> &str {
    let t = text.trim();
    for end in ["∈ℝ^(ℕ)", "∈ ℝ^(ℕ)", " in ℝ^(ℕ)", " inℝ^(ℕ)"] {
        if let Some(r) = t.strip_suffix(end) {
            return r.trim();
        }
    }
    t
}

/// 座標の番号の文字が書いていない式 `(1/(n+k))` の、番号でない文字
fn other(text: &str, n: &str) -> Option<String> {
    let v: Vec<String> = terms::letters(&parsed(text)?).into_iter().filter(|v| v != n).collect();
    match v.as_slice() {
        [k] if ["k", "j", "m", "i", "l"].contains(&k.as_str()) => Some(k.clone()),
        _ => None,
    }
}

/// 定義の行を読む
fn definition(line: &str) -> Option<Sequence> {
    let (left, right) = line.split_once('=')?;
    let right = placed(right);
    // 番号を 2 つ付けた行 x_(k)^((n))=… は x_(n,k)=@indexed((n),k;;…) で届く
    if let Some(inner) = right.strip_prefix("@indexed((").and_then(|r| r.strip_suffix(')')) {
        let (heads, body) = inner.split_once(";;")?;
        let (n, k) = heads.split_once("),")?;
        let (n, k) = (n.trim(), k.trim());
        let name = name_of(left.split_once("_(")?.0)?;
        // 番号の範囲の書いてあるもの・番号が 1 文字ずつでないものは、別の行
        if n.chars().count() != 1 || k.chars().count() != 1 {
            return None;
        }
        return Some(Sequence { name, n: n.into(), coordinates: Coordinates::Endless(general(body, n, k)?), note: String::new() });
    }
    let raised = left.contains("^((");
    // x_(k)^((n))=…・x^((n))_(k)=…
    let two = left.trim().split_once("_(").filter(|_| raised);
    if let Some((a, rest)) = two {
        let (k, more) = rest.split_once(')')?;
        let (name, n) = head(&format!("{a}{more}"))?;
        return Some(Sequence { name, coordinates: Coordinates::Endless(general(right, &n, k.trim())?), n, note: String::new() });
    }
    let (name, n) = head(left)?;
    if let Some((k, body)) = right.strip_prefix("@seqof(").and_then(|r| r.split_once(')')) {
        return Some(Sequence { name, coordinates: Coordinates::Endless(general(body, &n, k.trim())?), n, note: String::new() });
    }
    if right.contains('…') {
        let (t, note) = terms::listed(right, &n)?;
        return Some(Sequence { name, n, coordinates: Coordinates::Endless(t), note });
    }
    if !raised && !(right.starts_with('(') && matching(right) == Some(right.len() - 1) && split(&right[1..right.len() - 1], |c| c == ',').len() > 1) {
        return None;
    }
    if let Some(k) = other(right, &n) {
        return Some(Sequence { name, coordinates: Coordinates::Endless(general(right, &n, &k)?), n, note: String::new() });
    }
    let t = bare(right);
    let items = if t.starts_with('(') && matching(t) == Some(t.len() - 1) { split(&t[1..t.len() - 1], |c| c == ',') } else { vec![t] };
    let v = items.iter().map(|t| Some(Term::Plain(terms::put(&parsed(t)?, &n, &n)?))).collect::<Option<_>>()?;
    Some(Sequence { name, n, coordinates: Coordinates::Finite(v), note: String::new() })
}

/// 一般項 `1/(nk)`・場合分け
fn general(text: &str, n: &str, k: &str) -> Option<Term> {
    terms::cases(text, n, k).or_else(|| terms::put(&parsed(bare(text))?, n, k).map(Term::Plain))
}

/// 行の中の `x^((n))` の、式の一覧で決めた列
fn known(text: &str) -> Option<Sequence> {
    let (name, _) = head(text)?;
    let all = lines();
    let found = all.iter().filter_map(|l| {
        // 右辺が主張の行は、定義でない
        l.split_once('=').filter(|(h, _)| h.contains("^((") || h.contains("_("))?;
        definition(l)
    }).find(|s| s.name == name)?;
    crate::expand::note_used(&name);
    Some(found)
}

/// 名前のある列の行だが、決めた行が読めないとき（決めた行が無ければ None）
fn unread(text: &str) -> Option<Shaped> {
    let (name, _) = head(text)?;
    lines().iter().find(|l| l.contains('…') && l.split_once('=').is_some_and(|(h, _)| h.contains("^((") && head(h).is_some_and(|h| h.0 == name)))?;
    crate::expand::note_used(&name);
    Some(unknown(RULE))
}

const RULE: &str = "「…」の先の規則が、書いてある項から決まりません。x^{(n)}_k = … のように、k 番の座標の式で書いてください";

/// 2 つの位相での行き先
struct Limit {
    /// 収束する先。座標が有限個なら、その値の並び
    to: Result<(Goal, Option<usize>), String>,
    boxed: bool,
}

fn limit(s: &Sequence) -> Result<Limit, String> {
    match &s.coordinates {
        Coordinates::Endless(t) => Ok(match terms::fate(t, &s.n)? {
            Fate::Tends { to, exact } => Limit { to: Ok((to, None)), boxed: exact },
            Fate::Strays(why) => Limit { to: Err(why), boxed: false },
        }),
        Coordinates::Finite(v) => {
            let mut first = Vec::new();
            for t in v {
                match terms::fate(t, &s.n)? {
                    Fate::Tends { to, .. } => first.push(to.at(1).ok_or("座標の極限が決まりません")?),
                    Fate::Strays(why) => return Ok(Limit { to: Err(why), boxed: false }),
                }
            }
            let zero = Ratio::of(&crate::parser::Expr::Num(0.0)).ok_or("座標の極限が決まりません")?;
            let n = first.len();
            Ok(Limit { to: Ok((Goal { first, rest: zero }, Some(n))), boxed: true })
        }
    }
}

fn text_of(g: &Goal, size: Option<usize>) -> String {
    let one = |k: usize| g.at(k).map_or_else(|| "?".into(), |q| crate::views::recursion::limit::shown(&q));
    match size {
        Some(1) => one(1),
        Some(n) => format!("({})", (1..=n).map(one).collect::<Vec<_>>().join(", ")),
        None => g.text(),
    }
}

const BOXED: &str = "箱の位相で収束するのは、有限個の座標を除いて、いつかはちょうど極限の値になるときだけです";

/// 説明: 座標ごとと、箱の位相
fn explain(scene: &mut Scene, s: &Sequence, l: &Limit) {
    if !s.note.is_empty() {
        scene.note(s.note.clone());
    }
    let Ok((to, size)) = &l.to else {
        scene.note("直積の位相の収束は、どの座標でも収束すること。1 つの座標でも収束しなければ、箱の位相でも収束しません");
        return;
    };
    if size.is_some() {
        scene.note(format!("座標ごとの極限は {}", text_of(to, *size)));
        return;
    }
    scene.note(format!("座標ごとの極限は {}。直積の位相の収束は、どの座標でも収束することです", to.text()));
    scene.note(if l.boxed { format!("{BOXED}。この列はそうなっています") } else { format!("{BOXED}。この列は、いくら番号 {} を進めても、極限の値と違う座標がいくらでも残ります", s.n) });
}

/// 収束する先の文 `0`・`(0,0,…)`・`(0,0)`
fn goal(text: &str, size: Option<usize>) -> Result<Goal, String> {
    let t = bare(placed(text));
    let zero = |k: f64| Ratio::of(&crate::parser::Expr::Num(k)).ok_or_else(|| "収束する先を読めません".to_string());
    let bad = || "収束する先は、0 か、(0, 0, …)・(a₁, a₂) のような数の並びで書いてください".to_string();
    if t.contains('…') {
        if size.is_some() {
            return Err("左の列は座標が有限個で、右は限りなく続く列です".into());
        }
        return match terms::listed(t, "").ok_or_else(bad)?.0 {
            Term::Plain(e) => Ok(Goal { first: Vec::new(), rest: Ratio::of(&e).ok_or_else(bad)? }),
            Term::Firsts(v, e) => Ok(Goal { first: v.iter().map(terms::exact).collect::<Option<_>>().ok_or_else(bad)?, rest: Ratio::of(&e).ok_or_else(bad)? }),
            Term::Cases(..) => Err(bad()),
        };
    }
    let items: Vec<&str> = if t.starts_with('(') && matching(t) == Some(t.len() - 1) { split(&t[1..t.len() - 1], |c| c == ',') } else { vec![t] };
    let v = items.iter().map(|t| parsed(t).and_then(|e| terms::exact(&e))).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
    match (size, v.as_slice()) {
        // 0 は (0, 0, …)
        (_, [z]) if z.is_zero() => Ok(Goal { first: Vec::new(), rest: zero(0.0)? }),
        (Some(n), v) if v.len() == n => Ok(Goal { first: v.to_vec(), rest: zero(0.0)? }),
        _ => Err("座標の数が、左の列と合いません".into()),
    }
}

/// 主張「列は（`to` へ）収束する」の答え
fn claim(s: &Sequence, place: Place, to: Option<&str>, not: bool) -> Result<Shaped, String> {
    let l = match limit(s) {
        Ok(l) => l,
        Err(why) => return Ok(unknown(&why)),
    };
    let size = l.to.as_ref().ok().and_then(|t| t.1);
    let mut v = l.to.is_ok() && (place != Place::Box || l.boxed);
    let mut why = l.to.as_ref().err().cloned().unwrap_or_default();
    if let (Ok((found, _)), Some(to)) = (&l.to, to) {
        let goal = goal(to, size)?;
        match found.differs(&goal) {
            Some(0) => {}
            Some(k) => {
                v = false;
                let one = |g: &Goal| g.at(k).map_or_else(|| "?".into(), |q| crate::views::recursion::limit::shown(&q));
                why = if size == Some(1) { format!("極限は {} です", one(found)) } else { format!("{k} 番の座標の極限は {} で、{} ではありません", one(found), one(&goal)) };
            }
            None => return Ok(unknown("座標ごとの極限と、書いてある先を比べられません")),
        }
    }
    let mut scene = truth(v != not, &why);
    if size.is_none() {
        scene.note(if place == Place::Usual { "位相を書いていないので、直積の位相（座標ごとの収束）で読みました。箱の位相なら「は箱の位相で収束する」と書きます".into() } else { format!("{}で読みました", place.word()) });
    }
    explain(&mut scene, s, &l);
    Ok(Shaped::Scene(scene))
}

/// 「… は（箱の位相で）収束する」
pub(super) fn said(_: &Row, s: &Said) -> Result<Shaped, String> {
    debug_assert_eq!(s.trait_, Trait::Converges);
    match known(&s.subject) {
        Some(q) => claim(&q, s.place, s.to.as_deref(), s.not),
        None => Ok(unread(&s.subject).unwrap_or(Shaped::No)),
    }
}

/// 右辺の後ろの、位相の注記 ` ( box )`・`(箱の位相)`
fn noted(text: &str) -> (&str, Place) {
    let t = text.trim();
    let Some((k, _)) = t.char_indices().rev().find(|(k, c)| *c == '(' && matching(&t[*k..]) == Some(t.len() - k - 1)) else { return (t, Place::Usual) };
    let inner: String = t[k + 1..t.len() - 1].chars().filter(|c| !c.is_whitespace()).collect();
    match inner.as_str() {
        "box" | "箱の位相" | "箱の位相で" | "boxtopology" | "intheboxtopology" if k > 0 => (t[..k].trim(), Place::Box),
        "product" | "直積の位相" | "直積の位相で" | "積の位相" | "producttopology" | "intheproducttopology" if k > 0 => (t[..k].trim(), Place::Product),
        _ => (t, Place::Usual),
    }
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    // x^((n))→a
    if let Some(inner) = text.strip_prefix("@tends((").and_then(|t| t.strip_suffix("))")) {
        // `(…),(…)` の、外側の区切り
        let Some(k) = matching(&text["@tends(".len()..]) else { return Ok(Shaped::No) };
        let Some((l, r)) = inner.get(..k - 1).zip(inner.get(k + 2..)) else { return Ok(Shaped::No) };
        // その場に書いた列 (1/n,1/n,…)→(0,0,…) の番号は n
        let here = || terms::listed(l, "n").map(|(t, note)| Sequence { name: String::new(), n: "n".into(), coordinates: Coordinates::Endless(t), note });
        let Some(s) = known(l).or_else(here) else { return Ok(unread(l).unwrap_or(Shaped::No)) };
        let (to, place) = noted(r);
        return claim(&s, place, Some(to), false);
    }
    // lim x^((n))・lim x^((n)) = a
    if let Some(rest) = text.strip_prefix("@lim(") {
        let Some((n, rest)) = rest.split_once(",∞)") else { return Ok(Shaped::No) };
        let marks = outside(rest, |c| "=≠<>≤≥∈∧∨⇒⇔".contains(c));
        let (l, r) = match marks[..] {
            [] => (rest, None),
            [(k, '=')] => (&rest[..k], Some(&rest[k + 1..])),
            _ => return Ok(Shaped::No),
        };
        if head(l).is_none_or(|h| h.1 != n.trim()) {
            return Ok(Shaped::No);
        }
        let Some(s) = known(l) else { return Ok(unread(l).unwrap_or(Shaped::No)) };
        if let Some(r) = r {
            let (to, place) = noted(r);
            return claim(&s, place, Some(to), false);
        }
        return alone(&s, false).map(Shaped::Scene);
    }
    // 定義の行
    if !text.contains("^((") || text.contains("@indexed(") {
        return Ok(Shaped::No);
    }
    let Some((left, right)) = text.split_once('=') else { return Ok(Shaped::No) };
    if left.contains(['∈', '<', '>', '≠', '∣']) || head(left).is_none() && !left.contains("_(") {
        return Ok(Shaped::No);
    }
    match definition(text) {
        // 数の列 x^((n))=1/n の行は、今までの道
        Some(Sequence { coordinates: Coordinates::Finite(v), .. }) if v.len() < 2 => Ok(Shaped::No),
        Some(s) => alone(&s, true).map(Shaped::Scene),
        None if right.contains('…') => {
            let out = unknown(RULE);
            if let (Some((name, _)), Shaped::Scene(s)) = (head(left), &out) {
                crate::expand::mark_def_line(&name, Some(s.kind.clone()));
            }
            Ok(out)
        }
        None => Ok(Shaped::No),
    }
}

/// 列だけの行・定義の行・極限だけの行
fn alone(s: &Sequence, defines: bool) -> Result<Scene, String> {
    let out = described(s, defines);
    if defines {
        crate::expand::mark_def_line(&s.name, Some(out.kind.clone()));
    }
    Ok(out)
}

fn described(s: &Sequence, defines: bool) -> Scene {
    let shown = format!("{}⁽ⁿ⁾", crate::expand::pretty_name(&s.name)).replace('ⁿ', if s.n == "k" { "ᵏ" } else { "ⁿ" });
    let l = match limit(s) {
        Ok(l) => l,
        Err(why) => {
            let mut out = Scene::new(format!("数列の列 {shown}（収束するかは、まだ決められません）"));
            out.note(why);
            return out;
        }
    };
    let kind = match &l.to {
        Err(_) => "収束しない（直積の位相でも、箱の位相でも）".to_string(),
        Ok((to, Some(n))) => format!("{} に収束", text_of(to, Some(*n))),
        Ok((to, None)) => format!("直積の位相で {} に収束・箱の位相で{}", to.text(), if l.boxed { "も収束" } else { "は収束しない" }),
    };
    let mut out = Scene::new(if defines { format!("数列の列 {shown}: {kind}") } else { kind });
    if let Err(why) = &l.to {
        out.note(why.clone());
    }
    explain(&mut out, s, &l);
    out
}
