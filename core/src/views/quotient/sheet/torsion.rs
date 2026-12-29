//! 商の元の位数・足し算・属するか・番号で並べた類の集合。
//!
//! - 位数: 割る側の基底の座標が全部分数なら、分母の最小公倍数。無理数の座標か、割っていない向きの成分があれば無限
//! - $\{[\frac{3n}7]\mid n\in\mathbb N\}$: 1 次式で係数が分数なら、係数の生成する有限群（をずらしたもの）で、個数は分母から決まる。多項式なら、係数の
//!   分母の最小公倍数だけ番号を進めると同じ類に戻るので、その 1 周だけを調べる。無理数の係数なら無限個で、円の上では詰まっている（ワイルの定理）
//! - 下付きの無い $[a]$ は、一覧に商の行が 1 つだけあるときだけ類と読む。$\mathbb Z/n\mathbb Z$ の行の類は、今までの道（剰余の計算）のまま

use std::collections::HashSet;
use std::rc::Rc;

use super::super::{int, over_one, rational, zero, Quot};
use super::change::{degrees, linear, put, uses};
use super::space::{number, shown, Flat, Kind, Space};
use super::{classes, map, picture, plane, quietly, replaced, Answer, Class, Page};
use crate::exact::num::{gcd, lcm, Int, Nat, Rat};
use crate::exact::term::{sub, Term};
use crate::scene::Scene;
use crate::textbook::class_sums::combination;
use crate::views::set_of_sets::{braced, matching, outside, split};
use crate::views::Row;

/// 1 周を調べる番号の数の上限（計算の時間の守り）
const ROUND: u64 = 3_000_000;
/// 図に点を描く類の数・文に並べる類の数
const DRAWN: usize = 2000;
const WRITTEN: usize = 12;

/// 類の商（下付き・番号だけの法・一覧にただ 1 つの商）
fn home(c: &Class, page: &Page) -> Option<Space> {
    match &c.space {
        Some(t) => {
            let n = t.trim();
            let whole = !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) || page.params.get(n).is_some_and(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re >= 1.0);
            if whole {
                page.reads(n);
                return Space::read(&format!("ℤ/{n}ℤ"));
            }
            page.space(t)
        }
        None => {
            let listed = split(&c.inner, |c| ",;:".contains(c)).len() > 1;
            let floats = listed || ["x", "y", "z"].iter().any(|v| crate::generic::uses(&c.inner, v) && !page.params.contains_key(*v));
            page.only().or_else(|| related(page)).filter(|s| !floats && !s.residues() && known(&c.inner, page))
        }
    }
}

/// 関係の行 1 つだけから決まる ℂ の商: $\exists n\in\mathbb Z\ w=3^nz$ と、$z-w\in\mathbb Z+i\mathbb Z$。ほかの関係の類の等しさは、今までの道が条件から決める
fn related(page: &Page) -> Option<Space> {
    let all = page.relations();
    let [(sign, x, y, body)] = all.as_slice() else { return None };
    let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return None };
    let t: String = body.split_whitespace().collect();
    let lattice = t.strip_prefix(&format!("{x}-{y}∈")).or_else(|| t.strip_prefix(&format!("{y}-{x}∈")));
    if let Some(l) = lattice.filter(|l| l.contains('ℤ') && l.contains('i') && !l.contains("sin") && !l.contains("pi")) {
        page.uses(sign);
        return Space::read(&format!("ℂ/({l})"));
    }
    if !t.starts_with("@exists(") {
        return None;
    }
    let p = plane::Text::of_relation("ℂ^(×)", x, y, body)?;
    page.uses(sign);
    Some(Space { text: format!("ℂ^(×)/{sign}"), kind: Kind::Plane(p) })
}

/// 数とスライダーだけの式か
pub(super) fn known(text: &str, page: &Page) -> bool {
    crate::parser::tokenize(text).is_ok_and(|t| t.iter().all(|t| if let crate::parser::Tok::Var(v) = &t.tok { page.params.contains_key(v) } else { true }))
}

/// `judged`: 群で割った商の類どうしの等しさにも、真偽で答える（写像の値 `f([3])=[1]` を書き直した行）
pub(super) fn read(line: &str, page: &Page, judged: bool) -> Result<Option<Answer>, String> {
    let whole = fractions(line);
    let line = whole.as_deref().unwrap_or(line);
    if line.contains("⦃") {
        if let Some(a) = sets(line, page)? {
            return Ok(Some(a));
        }
    }
    let all = classes(line);
    if all.is_empty() || line.contains(['⇔', '→', '⦃', '∣']) {
        return Ok(None);
    }
    let mut now = line.to_string();
    let changed = orders(&mut now, page)?;
    if let Some(Outcome::Own(a)) = changed {
        return Ok(Some(a));
    }
    let mut done = matches!(changed, Some(Outcome::Changed));
    let mut notes = vec!["ord は、何倍すると 0 の類になるか（元の位数）です".to_string()];
    if let Some(t) = inverses(&now, page)? {
        notes = vec!["[a]⁻¹ は、掛けると [1] になる類です".into()];
        now = t;
        done = true;
    }
    if let Some(a) = members(&now, page) {
        return a.map(Some);
    }
    if let Some(a) = sums(&now, page, judged || done)? {
        return Ok(Some(a));
    }
    if let Some(t) = residues(&now, page) {
        return Ok(Some(t));
    }
    Ok(done.then(|| Answer::Text(now, notes)))
}

/// 下付きが同じ $\mathbb Z/n\mathbb Z$ の類だけの文（∀・∃・かつ の中など）を、剰余の計算の道が読む、下付きの無い類に
fn residues(line: &str, page: &Page) -> Option<Answer> {
    let all = classes(line);
    let spaces = all.iter().map(|c| c.space.as_ref().and_then(|_| home(c, page))).collect::<Option<Vec<_>>>()?;
    let first = spaces.first().filter(|s| s.residues())?;
    if spaces.iter().all(Space::residues) && spaces.iter().any(|s| s.label() != first.label()) {
        return apart(line, &all, &spaces);
    }
    if spaces.iter().any(|s| s.label() != first.label()) || !line.contains(['∀', '∃', '∧', '∨', '⇒', '¬', '@']) {
        return None;
    }
    let t = replaced(line, &all, |c| format!(" @gauss({}) ", c.inner));
    Some(Answer::Text(format!("{}\u{1}{}", t.trim(), first.text), vec![format!("[ ] は、{} の類です", first.label())]))
}

/// 法の違う類の入った文 $[a]_6=[b]_6\Rightarrow[a]_4=[b]_4$ は、類の等式を 1 つずつ余りの条件に
fn apart(line: &str, all: &[Class], spaces: &[Space]) -> Option<Answer> {
    let (mut out, mut from) = (String::new(), 0);
    for (p, s) in all.chunks(2).zip(spaces.chunks(2)) {
        let ([a, b], [s, t]) = (p, s) else { return None };
        let sign = line[a.to..b.from].trim();
        // 前後に足し算などが続く類は、ここでは読まない
        let edge = |t: &str| t.trim().is_empty() || t.trim_end().ends_with(['⇒', '⇔', '∧', '∨', '¬', '(', ')']);
        let after = line[b.to..].trim_start();
        let ends = after.is_empty() || after.starts_with(['⇒', '⇔', '∧', '∨', ')']);
        if s.label() != t.label() || !matches!(sign, "=" | "≠") || !edge(&line[from..a.from]) || !ends {
            return None;
        }
        let n = s.text.trim_start_matches("ℤ/").trim_end_matches('ℤ');
        out.push_str(&format!("{}mod(({})-({}),{n}){sign}0", &line[from..a.from], a.inner, b.inner));
        from = b.to;
    }
    Some(Answer::Text(out + &line[from..], vec!["[a]ₙ = [b]ₙ は、a − b が n で割り切れることです".into()]))
}

/// 小数部分の集合 $|\{\frac{3n}7-\lfloor\frac{3n}7\rfloor\mid n\in\mathbb N\}|$ の個数は、$\mathbb R/\mathbb Z$ の類の個数
fn fractions(line: &str) -> Option<String> {
    let open = line.find('⦃')?;
    let end = open + matching(&line[open..])?;
    if !line[..open].trim_end().ends_with("abs(") {
        return None;
    }
    let (head, cond) = line[open + '⦃'.len_utf8()..end].split_once('∣')?;
    let tight: String = head.split_whitespace().collect();
    let inner = match tight.strip_prefix("mod(").and_then(|t| t.strip_suffix(",1)")) {
        Some(t) => t.to_string(),
        None => {
            let (a, b) = tight.split_once("-floor(")?;
            let b = b.strip_suffix(')')?;
            (super::space::peel(a) == super::space::peel(b)).then(|| b.to_string())?
        }
    };
    Some(format!("{}⦃[{inner}]_(ℝ/ℤ)∣{cond}{}", &line[..open], &line[end..]))
}

/// 剰余の類の逆元 `[2]_(7)^(-1)`・`[2]^(-1)`（一覧の商が ℤ/7ℤ だけのとき）を、逆元の代表に
fn inverses(line: &str, page: &Page) -> Result<Option<String>, String> {
    let mut text = line.to_string();
    while let Some((c, space, k, end)) = classes(&text).into_iter().find_map(|c| {
        let rest = &text[c.to..];
        let open = rest.trim_start().strip_prefix('^').filter(|r| r.starts_with('('))?;
        let from = text.len() - open.len();
        let end = from + matching(open)? + 1;
        let k = text[from + 1..end - 1].trim().strip_prefix('-')?.trim().parse::<u32>().ok().filter(|k| *k >= 1)?;
        let space = home(&c, page).or_else(|| page.only().filter(|_| c.space.is_none() && known(&c.inner, page))).filter(Space::residues)?;
        Some((c, space, k, end))
    }) {
        let n = quietly(page, &c.inner, |row| {
            let f = Flat::new(row, &space)?.ok_or("類の計算ができない商です")?;
            let q = f.quot.as_ref().ok_or("類の計算ができない商です")?;
            let (p, _) = q.point(row, &c.inner)?;
            let ([p], Some(p0)) = (p.as_slice(), p.first().and_then(Term::as_rat).and_then(crate::exact::num::as_int)) else {
                return Err(format!("{} の類の逆元は、まだ計算できません", f.label));
            };
            let _ = p;
            let m = Int::from(q.count());
            crate::exact::num::mod_inverse(&p0, &m).ok_or_else(|| format!("{p0} は {} の単元でないので、逆元がありません（{p0} と {m} の公約数が 1 でない）", f.label))
        })?;
        let tail = if k == 1 { String::new() } else { format!("^({k})") };
        let sub = c.space.as_ref().map_or(String::new(), |s| format!("_({s})"));
        let new = if c.space.is_some() { format!("[{n}]{sub}{tail}") } else { format!(" @gauss({n}) {tail}") };
        text.replace_range(c.from..end, &new);
    }
    Ok((text != line).then_some(text))
}

// ---------------------------------------------------------------------------
// 位数
// ---------------------------------------------------------------------------

enum Outcome {
    Changed,
    Own(Answer),
}

/// 類の足し算の文 → 代表の式と、その商
fn combined(text: &str, page: &Page) -> Option<(String, Space, bool)> {
    let all = classes(text);
    let spaces: Vec<Space> = all.iter().map(|c| home(c, page)).collect::<Option<_>>()?;
    let first = spaces.first()?.clone();
    if spaces.iter().any(|s| s.label() != first.label()) {
        return None;
    }
    let (t, class, product) = combination(&replaced(text, &all, |c| format!(" @gauss({}) ", grouped(&c.inner))))?;
    class.then_some((t, first, product))
}

/// 成分をカンマで並べた点を、組に
fn grouped(inner: &str) -> String {
    if split(inner, |c| c == ',').len() > 1 { format!("({inner})") } else { inner.to_string() }
}

/// 元の位数（無限なら None）
fn order(row: &Row, text: &str, space: &Space) -> Result<Option<Int>, String> {
    let label = space.label();
    let flat = Flat::new(row, space)?.ok_or_else(|| format!("{label} は足し算の群でないので、位数がありません"))?;
    let q = flat.quot.as_ref().ok_or_else(|| format!("{label} は割っていない集合です"))?;
    let (p, _) = q.point(row, text)?;
    if flat.holds(&p) == Some(false) {
        return Err(format!("{} は {label} の元の代表ではありません", shown(text)));
    }
    let (along, across) = q.coords(&p);
    if !zero(&across) {
        return Ok(None);
    }
    let mut n = Int::ONE;
    for c in &along {
        match rational(c) {
            Ok(Some(r)) => n = lcm(&n, &Int::from(r.denominator().clone())),
            Ok(None) => return Ok(None),
            Err(()) => return Err(format!("[{}] の位数が有限かを、式から決められません", shown(text))),
        }
    }
    Ok(Some(n))
}

fn orders(line: &mut String, page: &Page) -> Result<Option<Outcome>, String> {
    let mut out = None;
    let mut from = 0;
    loop {
        let hit = [("{ord}", 0), ("abs(", 1)].iter().filter_map(|(w, back)| line[from..].find(w).map(|k| (k + from, k + from + w.len() - back))).min();
        let Some((k, open)) = hit else { return Ok(out) };
        let rest = &line[open..];
        let skip = rest.len() - rest.trim_start().len();
        let end = matching(&rest[skip..]).filter(|_| rest[skip..].starts_with('('));
        let Some(end) = end else {
            from = open;
            continue;
        };
        let word = line[k..].starts_with("{ord}");
        let inner = rest[skip + 1..skip + end].to_string();
        let stop = open + skip + end + 1;
        from = open;
        // |[a]| は、下付きのある類だけ（無ければ床関数の絶対値）
        if !word && !classes(&inner).iter().all(|c| c.space.is_some()) || classes(&inner).is_empty() {
            continue;
        }
        let Some((text, space, _)) = combined(&inner, page) else { continue };
        match quietly(page, &text, |row| order(row, &text, &space))? {
            Some(n) => {
                line.replace_range(k..stop, &format!("({n})"));
                from = k + 1;
                out = Some(Outcome::Changed);
            }
            None => {
                let (before, after) = (line[..k].trim().to_string(), line[stop..].trim().to_string());
                let name = format!("[{}]", shown(&text));
                let why = format!("{name} は、何倍しても {} の 0 の類にならないので、位数は無限です", space.label());
                let kind = match (before.as_str(), after.as_str()) {
                    ("", "") => why,
                    ("", "=∞") | ("", "= ∞") | ("∞=", "") => format!("成り立つ（真）: {why}"),
                    ("", a) if a.starts_with('=') && known(&a[1..], page) => format!("成り立たない（偽）: {why}"),
                    _ => return Err(format!("{why}。式の中の数としては使えません")),
                };
                return Ok(Some(Outcome::Own(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone())))))));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 属するか・足し算
// ---------------------------------------------------------------------------

/// `[a]∈X`・`[a]∉X`
fn members(line: &str, page: &Page) -> Option<Result<Answer, String>> {
    let at = outside(line, |c| "∈∉".contains(c));
    let [(k, sign)] = at.as_slice() else { return None };
    let left = line[..*k].trim();
    let right = line[k + sign.len_utf8()..].trim();
    let all = classes(left);
    let [c] = all.as_slice() else { return None };
    if c.from != 0 || c.to != left.len() || split(&c.inner, |c| c == ':').len() > 1 || right.contains(['∧', '∨', '⇒', '⇔']) {
        return None;
    }
    let space = page.space(right).filter(Space::divided)?;
    let (text, not) = (grouped(&c.inner), *sign == '∉');
    page.reads(&text);
    Some(Ok(Answer::Own(Rc::new(move |row| {
        let label = space.label();
        let (inside, why) = match (&space.kind, Flat::new(row, &space)?) {
            (Kind::Plane(p), _) => {
                let p = plane::Plane::new(row, p)?;
                let s = p.classes(row, std::slice::from_ref(&text), false);
                (s.is_ok(), String::new())
            }
            (_, Some(f)) => {
                let v = map::terms(row, &text, &[], false, false)?;
                let shaped = f.split(&v).is_some();
                let inside = if shaped { f.holds(&v).ok_or_else(|| format!("{} が {label} の元の代表かを決められません", shown(&text)))? } else { false };
                let why = match (&f.local, v.as_slice()) {
                    (Some(_), [x]) if x.as_rat().is_some() => format!("（分母 {} の素因数で決まります）", x.as_rat().map_or(Nat::ONE, |q| q.denominator().clone())),
                    _ => String::new(),
                };
                (inside, why)
            }
            _ => return Err(format!("{label} の点は、斉次座標 [z : w] で書いてください")),
        };
        let set = label.rsplit_once('/').map_or(label.clone(), |p| super::space::peel(p.0).to_string());
        let p = shown(&text);
        Ok(Scene::new(format!("{}: {p} は {set} {}{why}", if inside != not { "成り立つ（真）" } else { "成り立たない（偽）" }, if inside { "の元なので、類の 1 つです" } else { "の元でないので、類がありません" })))
    }))))
}

/// 類の等しさ・足し算
fn sums(line: &str, page: &Page, judged: bool) -> Result<Option<Answer>, String> {
    let cuts = outside(line, |c| "=≠∼".contains(c));
    if !outside(line, |c| "<>≤≥∧∨⇒¬∪∩⊂⊆∈,".contains(c)).is_empty() || cuts.len() > 1 && cuts.iter().any(|c| c.1 != '=') {
        return Ok(None);
    }
    let sides = split(line, |c| "=≠∼".contains(c));
    let all = classes(line);
    // 平らな距離 d([a],[b]) と、過程の名前などの入った @class(W,3) は、今までの道
    let distance = |c: &Class| {
        let before = line[..c.from].trim_end();
        let before = before.strip_suffix(',').map_or(before, |b| classes(b).last().map_or(b, |l| line[..l.from].trim_end()));
        before.strip_suffix("d(").is_some_and(|b| !b.ends_with(|c: char| c.is_alphanumeric() || c == '_'))
    };
    if all.iter().any(|c| distance(c) || line[c.from..].starts_with("@class(") && !known(&c.inner, page)) {
        return Ok(None);
    }
    let single = |t: &str| classes(t).first().is_some_and(|c| c.from == 0 && c.to == t.trim().len());
    let bare = sides.iter().all(|t| single(t.trim()));
    let spaces: Option<Vec<Space>> = all.iter().map(|c| home(c, page)).collect();
    let Some(spaces) = spaces else { return Ok(None) };
    let Some(first) = spaces.first().cloned() else { return Ok(None) };
    if spaces.iter().any(|s| s.label() != first.label()) {
        return if bare { Ok(None) } else { Err("違う商の類どうしは計算できません。下付きを同じ商にしてください".into()) };
    }
    let not = cuts.first().is_some_and(|c| c.1 == '≠');
    if let Kind::Plane(p) = &first.kind {
        // 折り返し・ずらした直線 ℝ/(x∼-x)・ℝ/(x∼x+1) の類は、同じ類の点も言う今までの道
        let whole = super::space::tidy(&first.text);
        if bare && p.real() && !whole.contains("^(×)") && !whole.contains('∖') && all.iter().all(|c| c.space.is_some()) {
            return Ok(None);
        }
        if !bare || sides.len() > 2 {
            return Err(format!("{} の類の足し算・掛け算は、代表の取り方で変わるので計算できません", first.label()));
        }
        let (p, texts) = (p.clone(), all.iter().map(|c| c.inner.clone()).collect::<Vec<_>>());
        page.reads(line);
        return Ok(Some(Answer::Own(Rc::new(move |row| plane::Plane::new(row, &p)?.classes(row, &texts, not)))));
    }
    if matches!(first.kind, Kind::Proj(_)) {
        return Ok(None);
    }
    // 群で割った商の類だけの行・2 つの比べは、今までの道（図・平らな距離）
    let short = |c: &Class| c.space.as_deref().is_none_or(|s| s.chars().all(char::is_alphanumeric));
    let truth = sides.len() == 2 && (judged || all.iter().any(short) && !line.contains("@class("));
    if bare && sides.len() <= 2 && !truth && !matches!(first.kind, Kind::Local(_)) {
        if all.iter().all(|c| c.space.as_deref().is_some_and(|s| !s.chars().all(char::is_alphanumeric))) || all.iter().any(|c| line[c.from..].starts_with("@class(")) {
            return Ok(None);
        }
        let t = replaced(line, &all, |c| format!("[{}]_({})", c.inner, first.text));
        return Ok(Some(Answer::Text(t, vec![format!("[ ] は、{} の類と読みました", first.label())])));
    }
    let combos: Option<Vec<(String, Space, bool)>> = sides.iter().map(|t| combined(t, page)).collect();
    let Some(combos) = combos else {
        // 逆元などは、剰余の計算の道へ
        if first.residues() && all.iter().all(|c| c.space.is_some()) {
            let t = replaced(line, &all, |c| format!(" @gauss({}) ", c.inner));
            return Ok(Some(Answer::Text(format!("{}\u{1}{}", t.trim(), first.text), vec![format!("[ ] は、{} の類です", first.label())])));
        }
        return Ok(None);
    };
    let product = combos.iter().any(|c| c.2);
    if product && !first.residues() {
        return Err(format!("{} の類の掛け算は、代表の取り方で変わります（整数倍と足し算だけを計算できます）", first.label()));
    }
    let texts: Vec<String> = combos.into_iter().map(|c| c.0).collect();
    page.reads(line);
    Ok(Some(Answer::Own(Rc::new(move |row| {
        let f = Flat::new(row, &first)?.ok_or("類の計算ができない商です")?;
        let q = f.quot.as_ref().ok_or("類の計算ができない商です")?;
        let mut points = Vec::new();
        for t in &texts {
            let (p, _) = q.point(row, t)?;
            if f.holds(&p) == Some(false) {
                return Err(format!("{} は {} の元の代表ではありません", shown(t), f.label));
            }
            points.push(p);
        }
        let name = |p: &[Term]| f.class_text(p);
        let same = points.windows(2).all(|w| q.same(&w[0], &w[1]));
        let mut s = match points.as_slice() {
            [p] => Scene::new(format!("{}（{} の類）", name(p), f.label)),
            v => Scene::new(format!("{}: {}（{} の類）", if same != not { "成り立つ（真）" } else { "成り立たない（偽）" }, v.iter().map(|p| name(p)).collect::<Vec<_>>().join(if same { " = " } else { " と " }), f.label)),
        };
        if row.draw && !same_only(&f) {
            dots(row, &mut s, q, &points.iter().map(|p| q.coords(p).0.iter().map(|c| super::super::float(&sub(c.clone(), super::super::floor(c)))).collect()).collect::<Vec<_>>(), &points.iter().map(|p| name(p)).collect::<Vec<_>>());
        }
        Ok(s)
    }))))
}

/// 図の無い商（3 次元より上）
fn same_only(f: &Flat) -> bool {
    f.axes.len() > 2
}

/// 基底の座標の点を描く
fn dots(row: &Row, s: &mut Scene, q: &Quot, at: &[Vec<f64>], texts: &[String]) {
    if q.axes.len() == 1 {
        let l = q.around();
        picture::circle(row, s, l, &at.iter().map(|c| c[0] * l).collect::<Vec<_>>(), texts);
    } else if q.torus() {
        picture::sheet(row, s, q, &at.iter().map(|c| [c[0], c[1]]).collect::<Vec<_>>());
    }
}

// ---------------------------------------------------------------------------
// 番号で並べた類の集合
// ---------------------------------------------------------------------------

/// 番号で並べた類の集合の文
#[derive(Clone)]
struct Listed {
    body: String,
    letters: Vec<String>,
    space: Space,
    /// 番号が有限個なら、その文の並び（文字ごと）
    ranges: Option<Vec<Vec<String>>>,
}

/// 類の集合（値を求めたもの）
struct Orbit {
    flat: Flat,
    /// 有限なら、基底の座標（0 以上 1 未満）の全部
    points: Option<Vec<Vec<Rat>>>,
    /// 個数（`points` に全部を並べないときも）
    count: Option<Int>,
    /// 無限の理由
    why: String,
    /// 割る前の集合の点だけか
    inside: Option<bool>,
}

/// 番号の条件 `n∈ℕ`・`m,n∈ℤ` の文字
fn numbers(cond: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let compact: String = cond.split_whitespace().collect();
    let mut open: Vec<String> = Vec::new();
    for part in split(&compact, |c| ",∧".contains(c)) {
        let (v, range) = match part.split_once('∈') {
            Some((v, r)) => (v, Some(r)),
            None => (part, None),
        };
        if v.chars().count() != 1 || !v.starts_with(char::is_alphabetic) {
            return None;
        }
        open.push(v.into());
        match range {
            Some("ℕ" | "ℤ" | "ℕ^(+)" | "ℤ^(+)" | "ℤ_(>0)" | "ℤ_(≥0)") => out.append(&mut open),
            Some(_) => return None,
            None => {}
        }
    }
    (open.is_empty() && !out.is_empty()).then_some(out)
}

/// 有限の範囲 `1<=n<=3`・`n∈⦃1,2,3⦄` の、文字と番号の並び
fn limited(cond: &str, page: &Page) -> Option<Vec<(String, Vec<String>)>> {
    let mut out = Vec::new();
    let compact: String = cond.split_whitespace().collect();
    let whole = |t: &str| quietly(page, t, |row| row.number(t, "番号の範囲")).ok().filter(|v| v.is_finite() && v.fract() == 0.0).map(|v| v as i64);
    let letter = |t: &str| t.chars().count() == 1 && t.starts_with(char::is_alphabetic) && !page.params.contains_key(t);
    let mut parts: Vec<&str> = split(&compact, |c| ",∧".contains(c));
    // n∈ℤ・n∈ℕ と書き添えた範囲
    parts.retain(|p| !matches!(p.split_once('∈'), Some((_, "ℤ" | "ℕ"))));
    for p in parts {
        if let Some((v, r)) = p.split_once('∈') {
            let items = braced(r).filter(|_| letter(v))?;
            let list: Vec<String> = split(items, |c| c == ',').into_iter().map(String::from).collect();
            list.iter().all(|t| known(t, page)).then(|| out.push((v.to_string(), list)))?;
            continue;
        }
        let t = p.replace("<=", "≤");
        let at = outside(&t, |c| "<≤".contains(c));
        let [(i, a), (j, b)] = at.as_slice() else { return None };
        let v = &t[i + a.len_utf8()..*j];
        let (lo, hi) = (whole(&t[..*i])? + i64::from(*a == '<'), whole(&t[j + b.len_utf8()..])? - i64::from(*b == '<'));
        if !letter(v) || hi - lo > ROUND as i64 {
            return None;
        }
        out.push((v.to_string(), (lo..=hi).map(|n| format!("({n})")).collect()));
    }
    page.reads(cond);
    (!out.is_empty()).then_some(out)
}

fn listed(set: &str, right: Option<&Space>, page: &Page) -> Option<Listed> {
    let inner = braced(set)?;
    let parts = split(inner, |c| c == '∣');
    let [head, cond] = parts.as_slice() else { return None };
    let head = head.trim();
    let all = classes(head);
    let [c] = all.as_slice() else { return None };
    if c.from != 0 || c.to != head.len() {
        return None;
    }
    let (letters, ranges) = match numbers(cond) {
        Some(l) => (l, None),
        None => limited(cond, page).map(|v| {
            let (l, r) = v.into_iter().unzip();
            (l, Some(r))
        })?,
    };
    let own = match &c.space {
        Some(t) => Some(page.space(t)?),
        None => right.cloned().or_else(|| page.only()).or_else(|| by_difference(page)),
    };
    let space = own.filter(Space::divided)?;
    // 剰余の集合 {[2a] ∣ a ∈ ℤ} は、ℤ/nℤ の行があれば今までの道
    if space.residues() && c.space.is_none() && right.is_none() {
        return None;
    }
    page.reads(&c.inner);
    Some(Listed { body: grouped(&c.inner), letters, space, ranges })
}

/// 差で決まる関係 $x\sim y\iff x-y\in\mathbb Z$ の商 $\mathbb R/\mathbb Z$
fn by_difference(page: &Page) -> Option<Space> {
    let all = page.relations();
    let [(sign, x, y, body)] = all.as_slice() else { return None };
    let ([x], [y]) = (x.as_slice(), y.as_slice()) else { return None };
    let t: String = body.split_whitespace().collect();
    let l = t.strip_prefix(&format!("{x}-{y}∈")).or_else(|| t.strip_prefix(&format!("{y}-{x}∈")))?;
    page.uses(sign);
    Space::read(&format!("ℝ/({l})"))
}

fn orbit(row: &Row, l: &Listed) -> Result<Orbit, String> {
    let label = l.space.label();
    let flat = Flat::new(row, &l.space)?.ok_or_else(|| format!("{label} の類の並びは、まだ読めません"))?;
    let q = flat.quot.as_ref().ok_or_else(|| format!("{label} は割っていない集合です"))?;
    let v = map::terms(row, &l.body, &l.letters, true, true)?;
    let v = match v.as_slice() {
        // 複素数の値は、文字が実数なので実部と虚部に分ける
        [z] if flat.complex => {
            let (c, b) = linear(z, &l.letters).ok_or("番号の 1 次式で書いてください")?;
            let split = |t: &Term| crate::exact::term::re_im(t).ok_or("値の実部と虚部を決められません");
            let parts = c.iter().map(&split).collect::<Result<Vec<_>, _>>()?;
            let base = split(&b)?;
            let sum = |k: usize| {
                let of = |p: &(Term, Term)| if k == 0 { p.0.clone() } else { p.1.clone() };
                crate::exact::term::add(parts.iter().zip(&l.letters).map(|(p, n)| crate::exact::term::mul(vec![of(p), Term::Sym(n.clone())])).chain([of(&base)]).collect())
            };
            vec![sum(0), sum(1)]
        }
        v => v.to_vec(),
    };
    if v.len() != q.axes.len() {
        return Err(format!("{label} の点の成分の数が違います"));
    }
    if let Some(ranges) = &l.ranges {
        return few(l, ranges, &v, flat);
    }
    let (along, across) = q.coords(&v);
    let mut out = Orbit { points: None, count: None, why: String::new(), inside: None, flat };
    let unsure = || "番号ごとの値が有理数かを決められないので、個数を決められません".to_string();
    if uses(&across, &l.letters) {
        out.why = "割っていない向きに、限りなく進みます".into();
        out.inside = Some(true);
        return Ok(out);
    }
    let real = out.flat.axes.iter().all(|a| *a == super::super::Axis::Real);
    let lines: Option<Vec<(Vec<Term>, Term)>> = along.iter().map(|t| linear(t, &l.letters)).collect();
    let decide = |t: &Term| rational(t).map_err(|()| unsure());
    let mut irrational = None;
    if let Some(lines) = &lines {
        let mut gens: Vec<Vec<Rat>> = vec![Vec::new(); l.letters.len()];
        let mut base = Vec::new();
        for (c, b) in lines {
            for (k, x) in c.iter().enumerate() {
                match decide(x)? {
                    Some(r) => gens[k].push(r),
                    None => irrational = Some(x.clone()),
                }
            }
            // ずらす量は、無理数でも個数は変わらない
            base.push(rational(b).ok().flatten().ok_or(()));
        }
        if irrational.is_none() {
            let (count, basis) = group(&gens, along.len());
            out.count = Some(count.clone());
            if let (Ok(base), Ok(n)) = (base.into_iter().collect::<Result<Vec<Rat>, ()>>(), usize::try_from(&count)) {
                out.inside = Some(real || inside(&out, l, &v)?);
                if n <= DRAWN {
                    out.points = Some(spread(&basis, &base, n));
                }
            } else {
                out.inside = if real { Some(true) } else { inside(&out, l, &v).ok() };
            }
            return Ok(out);
        }
    } else {
        // 番号 1 つの多項式
        let [n] = l.letters.as_slice() else { return Err(unsure()) };
        let polys: Vec<Vec<Term>> = along.iter().map(|t| coefficients(t, n)).collect::<Option<_>>().ok_or("番号の多項式で書いてください（sin n のような値は、個数を決められません）")?;
        let mut all: Vec<Vec<Rat>> = Vec::new();
        for p in &polys {
            let mut row = Vec::new();
            for (k, c) in p.iter().enumerate() {
                match decide(c)? {
                    Some(r) => row.push(r),
                    None if k == 0 => return Err(unsure()),
                    None => irrational = Some(c.clone()),
                }
            }
            all.push(row);
        }
        if irrational.is_none() {
            let points = round(&all).ok_or("番号の 1 周が長すぎるので、個数を数えていません")?;
            out.count = Some(Int::from(points.len()));
            out.inside = Some(real || inside(&out, l, &v)?);
            if points.len() <= DRAWN {
                out.points = Some(points);
            }
            return Ok(out);
        }
    }
    let c = irrational.map_or(String::new(), |c| number(&c));
    out.why = format!("番号に掛かる数 {c} が無理数なので、限りなく多くの類になります");
    if along.len() == 1 && real {
        out.why.push_str("。円周のどの弧にも、この集合の点が入ります（稠密。ワイルの定理）");
    }
    out.inside = if real { Some(true) } else { inside(&out, l, &v).ok() };
    Ok(out)
}

/// 番号が有限個の集合: 全部を計算する
fn few(l: &Listed, ranges: &[Vec<String>], v: &[Term], flat: Flat) -> Result<Orbit, String> {
    let label = flat.label.clone();
    let q = flat.quot.as_ref().ok_or_else(|| format!("{label} は割っていない集合です"))?;
    let total = ranges.iter().map(|r| r.len() as u64).try_fold(1u64, u64::checked_mul).filter(|n| *n <= ROUND / 10).ok_or("番号の組が多すぎるので、個数を数えていません")?;
    let mut points: Vec<Vec<Rat>> = Vec::new();
    let mut inside = true;
    for mut k in 0..total {
        let mut at = Vec::new();
        for r in ranges {
            let n = r.len() as u64;
            at.push(crate::exact::term_of(&crate::parser::parse_with(&r[(k % n) as usize], &[]).map_err(|e| e.to_string())?, &crate::eval::Params::new()).ok_or("番号の値を決められません")?);
            k /= n;
        }
        let p: Vec<Term> = v.iter().map(|t| put(t, &l.letters, &at)).collect();
        inside &= flat.holds(&p).ok_or_else(|| format!("値が {label} の点かを決められません"))?;
        let (along, across) = q.coords(&p);
        if !zero(&across) {
            return Err(format!("{label} の割っていない向きに散らばる点の個数は、まだ数えられません"));
        }
        points.push(along.iter().map(|c| rational(c).ok().flatten().map(|c| part(&c))).collect::<Option<Vec<_>>>().ok_or("値の座標が分数でないので、個数を決められません")?);
    }
    points.sort();
    points.dedup();
    Ok(Orbit { count: Some(Int::from(points.len())), points: (points.len() <= DRAWN).then_some(points), why: String::new(), inside: Some(inside), flat })
}

/// どの番号の値も、割る前の集合（ℚ・$\mathbb Z[\frac1m]$・ℤ）の点か
fn inside(o: &Orbit, l: &Listed, v: &[Term]) -> Result<bool, String> {
    let unsure = || format!("値がいつも {} の点かを決められません", o.flat.label);
    let deg: Vec<Vec<u32>> = v.iter().map(|t| degrees(t, &l.letters)).collect::<Option<_>>().ok_or_else(unsure)?;
    let top: Vec<i64> = (0..l.letters.len()).map(|k| i64::from(deg.iter().map(|d| d[k]).max().unwrap_or(0))).collect();
    // 次数 + 1 個ずつの番号で全部が入れば、どの番号でも入る（値は、その点の値の整数倍の和）
    let mut at: Vec<Vec<Term>> = vec![Vec::new()];
    for d in top {
        at = at.iter().flat_map(|p| (0..=d).map(move |k| p.iter().cloned().chain([Term::int(k)]).collect())).collect();
    }
    let mut all = true;
    for p in at {
        all &= o.flat.holds(&v.iter().map(|t| put(t, &l.letters, &p)).collect::<Vec<_>>()).ok_or_else(unsure)?;
    }
    Ok(all)
}

/// 1 文字の多項式の係数（定数から）
fn coefficients(t: &Term, n: &str) -> Option<Vec<Term>> {
    let vars = [n.to_string()];
    let d = degrees(t, &vars)?[0];
    let mut out = Vec::new();
    for k in 0..=d {
        let mut c = t.clone();
        // k 回微分して 0 を入れ、k! で割る
        for _ in 0..k {
            c = crate::exact::diff::diff(&c, n).ok()?;
        }
        let c = put(&c, &vars, &[Term::zero()]);
        let f: i64 = (1..=i64::from(k)).product();
        out.push(crate::exact::term::div(c, Term::int(f)));
    }
    Some(out)
}

/// 分数の列の生成する $(\mathbb Q/\mathbb Z)^k$ の部分群の、元の数と、格子の三角の基底
fn group(gens: &[Vec<Rat>], k: usize) -> (Int, Vec<Vec<Rat>>) {
    let d = gens.iter().flatten().fold(Int::ONE, |l, q| lcm(&l, &Int::from(q.denominator().clone())));
    let scale = |q: &Rat| q.numerator() * (&d / Int::from(q.denominator().clone()));
    let mut rows: Vec<Vec<Int>> = gens.iter().map(|g| g.iter().map(scale).collect()).collect();
    for i in 0..k {
        rows.push((0..k).map(|j| if i == j { d.clone() } else { Int::ZERO }).collect());
    }
    let mut basis: Vec<Vec<Int>> = Vec::new();
    for c in 0..k {
        // 列 c を 1 つの行だけに残す
        loop {
            rows.retain(|r| r.iter().any(|x| *x != Int::ZERO));
            let mut own: Vec<usize> = (0..rows.len()).filter(|i| rows[*i][c] != Int::ZERO).collect();
            own.sort_by_key(|i| if rows[*i][c] < Int::ZERO { -rows[*i][c].clone() } else { rows[*i][c].clone() });
            let Some(first) = own.first().copied() else { break };
            if own.len() == 1 {
                basis.push(rows.remove(first));
                break;
            }
            let lead = rows[first].clone();
            for i in own.into_iter().skip(1) {
                let q = &rows[i][c] / &lead[c];
                let new: Vec<Int> = rows[i].iter().zip(&lead).map(|(a, b)| a - &q * b).collect();
                rows[i] = new;
            }
        }
    }
    let size = basis.iter().enumerate().fold(Int::ONE, |n, (c, b)| {
        let lead = if b[c] < Int::ZERO { -b[c].clone() } else { b[c].clone() };
        n * (&d / lead)
    });
    let back = basis.iter().map(|b| b.iter().map(|x| Rat::from(x.clone()) / Rat::from(d.clone())).collect()).collect();
    (size, back)
}

fn part(q: &Rat) -> Rat {
    q.clone() - Rat::from(q.clone().floor())
}

/// 部分群の元の全部を、`base` だけずらしたもの（座標は 0 以上 1 未満）
fn spread(basis: &[Vec<Rat>], base: &[Rat], n: usize) -> Vec<Vec<Rat>> {
    let start: Vec<Rat> = base.iter().map(part).collect();
    let mut seen: HashSet<Vec<Rat>> = HashSet::from([start.clone()]);
    let mut out = vec![start];
    let mut k = 0;
    while k < out.len() && out.len() <= n {
        for b in basis {
            let next: Vec<Rat> = out[k].iter().zip(b).map(|(x, y)| part(&(x.clone() + y))).collect();
            if seen.insert(next.clone()) {
                out.push(next);
            }
        }
        k += 1;
    }
    out.sort();
    out
}

/// 係数が分数の多項式の、番号 1 周の値（座標は 0 以上 1 未満。多すぎれば None）
fn round(polys: &[Vec<Rat>]) -> Option<Vec<Vec<Rat>>> {
    let all: Vec<Rat> = polys.iter().flatten().cloned().collect();
    let (_, d) = over_one(&all)?;
    let n = u64::try_from(d).ok().filter(|n| *n <= ROUND)?;
    let whole: Vec<Vec<i128>> = polys.iter().map(|p| p.iter().map(|q| int(&Term::Num(q * Rat::from(Int::from(d)))).map(|v| v.rem_euclid(d))).collect::<Option<_>>()).collect::<Option<_>>()?;
    let mut seen: HashSet<Vec<i128>> = HashSet::new();
    for k in 0..i128::from(n) {
        seen.insert(whole.iter().map(|p| p.iter().rev().fold(0i128, |a, c| (a * k + c).rem_euclid(d))).collect());
    }
    let mut out: Vec<Vec<Rat>> = seen.into_iter().map(|v| v.into_iter().map(|x| Rat::from(Int::from(x)) / Rat::from(Int::from(d))).collect()).collect();
    out.sort();
    Some(out)
}

impl Orbit {
    fn text(&self, p: &[Rat]) -> String {
        let Some(q) = &self.flat.quot else { return String::new() };
        let parts: Vec<(Term, &[Term])> = p.iter().map(|c| Term::Num(c.clone())).zip(q.basis.iter().map(Vec::as_slice)).collect();
        self.flat.class_text(&super::super::combine(&parts))
    }

    fn describe(&self) -> String {
        match (&self.count, &self.points) {
            (Some(n), Some(p)) => {
                let shown = p.iter().take(WRITTEN).map(|p| self.text(p)).collect::<Vec<_>>().join(", ");
                format!("{n} 個の類: {shown}{}", if p.len() > WRITTEN { ", …" } else { "" })
            }
            (Some(n), None) => format!("{n} 個の類"),
            _ => format!("無限個の類（{}）", self.why),
        }
    }

    fn draw(&self, row: &Row, s: &mut Scene) {
        if let (true, Some(p), Some(q)) = (row.draw, &self.points, &self.flat.quot) {
            let near = |c: &Rat| c.to_f64().value();
            let texts: Vec<String> = if p.len() <= 40 { p.iter().map(|p| self.text(p)).collect() } else { vec![String::new(); p.len()] };
            dots(row, s, q, &p.iter().map(|p| p.iter().map(near).collect()).collect::<Vec<_>>(), &texts);
        }
    }
}

fn sets(line: &str, page: &Page) -> Result<Option<Answer>, String> {
    if !line.contains('∣') || classes(line).is_empty() {
        return Ok(None);
    }
    let Some(open) = line.find('⦃') else { return Ok(None) };
    let Some(end) = matching(&line[open..]).map(|e| open + e + '⦄'.len_utf8()) else { return Ok(None) };
    let (before, set, after) = (line[..open].trim(), &line[open..end], line[end..].trim());
    let sign = after.chars().next();
    let rest = sign.map_or("", |c| after[c.len_utf8()..].trim());
    // 個数 |S|
    if let (Some(head), Some(tail)) = (before.strip_suffix("abs("), after.strip_prefix(')')) {
        let Some(l) = listed(set, None, page) else { return Ok(None) };
        let o = quietly(page, &l.body, |row| orbit(row, &l))?;
        let tail = tail.trim();
        return Ok(Some(match &o.count {
            Some(n) => Answer::Text(format!("{head}({n}){tail}"), vec![format!("{} の部分集合の個数。{}", o.flat.label, o.describe())]),
            None => {
                let truth = match tail {
                    "" => String::new(),
                    "=∞" | "= ∞" => "成り立つ（真）: ".into(),
                    t if t.starts_with('=') && known(&t[1..], page) => "成り立たない（偽）: ".into(),
                    _ => return Err(format!("{}。式の中の数としては使えません", o.describe())),
                };
                let kind = format!("{truth}{}", o.describe());
                Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))
            }
        }));
    }
    if !before.is_empty() {
        return Ok(None);
    }
    match sign {
        None => {
            let Some(l) = listed(set, None, page) else { return Ok(None) };
            Ok(Some(Answer::Own(Rc::new(move |row| {
                let o = orbit(row, &l)?;
                let mut s = Scene::new(format!("{}（{} の部分集合）", o.describe(), o.flat.label));
                o.draw(row, &mut s);
                Ok(s)
            }))))
        }
        Some(c) if "⊂⊆⊄⊈".contains(c) => {
            let Some(space) = page.space(rest).filter(Space::divided) else { return Ok(None) };
            let Some(l) = listed(set, Some(&space), page) else { return Ok(None) };
            if l.space.label() != space.label() {
                return Ok(None);
            }
            let not = "⊄⊈".contains(c);
            Ok(Some(Answer::Own(Rc::new(move |row| {
                let o = orbit(row, &l)?;
                let inside = o.inside.ok_or_else(|| format!("値がいつも {} の点かを決められません", o.flat.label))?;
                let mut s = Scene::new(format!("{}: {}{}", if inside != not { "成り立つ（真）" } else { "成り立たない（偽）" }, o.describe(), if inside { String::new() } else { format!("。{} の点でない値があります", o.flat.label) }));
                o.draw(row, &mut s);
                Ok(s)
            }))))
        }
        Some(c @ ('=' | '≠')) => {
            // 並べた類の集合との等しさ
            let Some(items) = braced(rest).filter(|t| !t.contains('∣')).map(|t| split(t, |c| c == ',')) else { return Ok(None) };
            let Some(l) = listed(set, None, page) else { return Ok(None) };
            let mut texts = Vec::new();
            for i in items {
                let all = classes(i.trim());
                let [one] = all.as_slice() else { return Ok(None) };
                texts.push(one.inner.clone());
            }
            page.reads(rest);
            Ok(Some(Answer::Own(Rc::new(move |row| {
                let o = orbit(row, &l)?;
                let q = o.flat.quot.as_ref().ok_or("類の計算ができない商です")?;
                let mut other: Vec<Vec<Rat>> = Vec::new();
                for t in &texts {
                    let (p, _) = q.point(row, t)?;
                    let c = q.coords(&p).0.iter().map(|c| rational(c).ok().flatten().map(|c| part(&c))).collect::<Option<Vec<_>>>().ok_or("並べた類の座標が分数でないので、比べられません")?;
                    other.push(c);
                }
                other.sort();
                other.dedup();
                let same = match (&o.points, &o.count) {
                    (Some(p), _) => *p == other,
                    (None, Some(n)) if *n != Int::from(other.len()) => false,
                    (None, None) => false,
                    _ => return Err("元が多すぎるので、比べていません".into()),
                };
                let mut s = Scene::new(format!("{}: 左は {}", if same == (c == '=') { "成り立つ（真）" } else { "成り立たない（偽）" }, o.describe()));
                o.draw(row, &mut s);
                Ok(s)
            }))))
        }
        _ => Ok(None),
    }
}

/// $\mathbb Z[\frac1m]/\mathbb Z$ の行
pub(super) fn local_row(row: &Row, space: &Space) -> Result<Scene, String> {
    let f = Flat::new(row, space)?.ok_or("商を読めません")?;
    let m = f.local.clone().ok_or("商を読めません")?;
    if m == Int::ONE {
        return Ok(Scene::new(format!("{}（0 の類だけ）", f.label)));
    }
    // m の素因数
    let mut primes: Vec<u64> = Vec::new();
    let mut rest = m.clone();
    let mut p = 2u64;
    while rest > Int::ONE && Int::from(p) * Int::from(p) <= rest && p < 2_000_000 {
        if gcd(&rest, &Int::from(p)) != Int::ONE {
            primes.push(p);
            while gcd(&rest, &Int::from(p)) != Int::ONE {
                rest /= Int::from(p);
            }
        }
        p += 1;
    }
    let mut names: Vec<String> = primes.iter().map(u64::to_string).collect();
    if rest > Int::ONE {
        names.push(rest.to_string());
    }
    let what = match names.as_slice() {
        [p] => format!("分母が {p} のべきの数の点。どの元の位数も {p} のべきで、{p} のどのべきの位数の元もある"),
        v => format!("分母の素因数が {} だけの数の点。どの元の位数も、これらの素数だけの積", v.join(", ")),
    };
    let mut s = Scene::new(format!("{}（円の上の、{what}）", f.label));
    if row.draw {
        let radical: u64 = names.iter().filter_map(|n| n.parse::<u64>().ok()).product();
        let mut d = radical.max(2);
        while d.saturating_mul(radical) <= 72 {
            d *= radical;
        }
        if d <= 2000 {
            let q = f.quot.as_ref().ok_or("商を読めません")?;
            let texts: Vec<String> = (0..d).map(|k| f.class_text(&[Term::rat(k as i64, d)])).collect();
            dots(row, &mut s, q, &(0..d).map(|k| vec![k as f64 / d as f64]).collect::<Vec<_>>(), &texts);
            s.note(format!("図は、分母が {d} までの {d} 個の類。分母を増やすと、円周のどの弧にも詰まっていきます"));
        }
    }
    Ok(s)
}
