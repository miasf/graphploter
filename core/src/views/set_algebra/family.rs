//! 代数のイデアル・フィルター・超フィルターの全部: `ideals(K)`・`filters(K)`・`ultrafilters(K)`。
//!
//! - 値は集合の集合（[`value`]）。だから `#ideals(K)`・`I∈ideals(K)`・`ideals(K)=⦃I⊆K∣0_K∈I∧…⦄` が、定義の条件で選んだ集まりと同じ道で答える。
//!   元が札・組の代数でも同じ
//! - 行だけの絵は、定義の条件の行と同じ包含の図。⚙ の `show` が `paint` なら、代数の図の上に 1 つずつ塗り、▶ で次へ進む

use fieldnum::congruence;

use super::figure::{Panel, HIDDEN};
use super::set_of_sets::{self, Item, Place, Set};
use super::{shown_name, Row, Shaped};
use crate::algebra::eval::{self, Elem};
use crate::algebra::Algebra;
use crate::eval::Params;
use crate::parser::{BinOp, Expr};
use crate::scene::{Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK};

/// 何の集まりか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum What {
    Ideals,
    Filters,
    Ultra,
}

const HEADS: [(&str, What); 3] = [("{ideals}", What::Ideals), ("{filters}", What::Filters), ("{ultrafilters}", What::Ultra)];

impl What {
    fn name(self) -> &'static str {
        match self {
            What::Ideals => "イデアル",
            What::Filters => "フィルター",
            What::Ultra => "超フィルター",
        }
    }
}

/// `{ideals}(K)` の形なら、何の集まりかと、代数の名前の文と、その後ろ
pub(super) fn head(text: &str) -> Option<(What, &str, &str)> {
    let t = text.trim_start();
    let (h, what) = HEADS.iter().find(|h| t.starts_with(h.0))?;
    let rest = t[h.len()..].trim_start();
    let end = set_of_sets::matching(rest).filter(|_| rest.starts_with('('))?;
    Some((*what, rest[1..end].trim(), rest[end + 1..].trim_start()))
}

/// 番号の表のある代数を名前から
pub(super) fn finite(name: &str, params: &Params) -> Result<std::rc::Rc<Algebra>, String> {
    let k = crate::views::unwritten(name);
    let a = eval::table(&k, params)?.ok_or_else(|| format!("代数 {} の演算の表を作っている途中です", shown_name(&k)))?;
    crate::algebra::note_algebra(&k);
    if a.finite.is_none() {
        return Err(format!("代数 {} の元は並べられないので、全部は探せません（有限の台にしてください）", shown_name(&k)));
    }
    Ok(a)
}

/// 束（∧ と ∨ が、順序の最大の下界と最小の上界）でなければ、理由
pub(super) fn lattice(a: &Algebra) -> Result<(), String> {
    let k = shown_name(&a.name);
    if a.single {
        return Err(format!("{k} は演算 1 つの構造なので、∧ と ∨ のある代数で書いてください"));
    }
    match a.finite.as_ref().and_then(congruence::not_lattice) {
        Some((sign, x, y)) => Err(format!("{k} の ∧・∨ は束の法則をみたさない（{} {sign} {} が、順序 a ∧ b = a での{}でない）ので、イデアル・商は作れません", a.text(x), a.text(y), if sign == '∧' { "最大の下界" } else { "最小の上界" })),
        None => Ok(()),
    }
}

/// 集まりの全部（元の番号）
fn sets(a: &Algebra, what: What) -> Result<Vec<Vec<u32>>, String> {
    let Some(f) = &a.finite else { return Ok(Vec::new()) };
    lattice(a)?;
    let need = |one: bool| format!("代数 {} の {} が決まっていません（代数の行の終わりに 0 と 1 を書いてください）", shown_name(&a.name), u8::from(one));
    match what {
        What::Ideals => f.zero.map(|_| congruence::ideals(f)).ok_or_else(|| need(false)),
        What::Filters => f.one.map(|_| congruence::filters(f)).ok_or_else(|| need(true)),
        What::Ultra if f.zero.is_none() || f.one.is_none() => Err(need(f.one.is_none())),
        What::Ultra => congruence::ultrafilters(f).ok_or_else(|| format!("代数 {} の ¬ が決まっていません", shown_name(&a.name))),
    }
}

/// 代数の元を、集合の集合の要素に
pub(super) fn item(a: &Algebra, k: u32) -> Item {
    let number = |r: &crate::exact::num::Rat| {
        let t = r.to_string();
        let num = |t: &str| t.parse::<f64>().unwrap_or(f64::NAN);
        let e = match t.split_once('/') {
            Some((p, q)) => Expr::Bin(BinOp::Div, Box::new(Expr::Num(num(p))), Box::new(Expr::Num(num(q)))),
            None => Expr::Num(num(&t)),
        };
        crate::views::setmath::number(&e).unwrap_or_else(|| crate::views::setmath::Num::of(num(&t)))
    };
    match &a.elems[k as usize] {
        Elem::Num(r) => Item::Point(vec![number(r)]),
        Elem::Tuple(v) => Item::Point(v.iter().map(number).collect()),
        Elem::Tag(t) => Item::Tag(t.clone()),
        Elem::Set(v) => Item::Set(Set::of(v.iter().map(|i| a.atom(*i).map_or_else(|| Item::Tag(a.atoms[*i as usize].clone()), |r| Item::Point(r.iter().map(number).collect()))).collect())),
    }
}

fn set_of(a: &Algebra, v: &[u32]) -> Set {
    Set::of(v.iter().map(|k| item(a, *k)).collect())
}

/// 集合の値の要素の、代数での番号。台の元でないものがあれば、その要素の文
pub(super) fn indices(a: &Algebra, set: &Set) -> Result<Vec<u32>, String> {
    let set = set.listed()?;
    let items = set.items().ok_or("元を並べられない集合です")?;
    let own: Vec<Item> = (0..a.elems.len() as u32).map(|k| item(a, k)).collect();
    let mut out = items.iter().map(|i| own.iter().position(|o| o.same(i) == Some(true)).map(|k| k as u32).ok_or_else(|| format!("{} は、代数 {} の元ではありません", i.text(), shown_name(&a.name)))).collect::<Result<Vec<_>, _>>()?;
    out.sort_unstable();
    Ok(out)
}

/// 式の中の `{ideals}(K)` の値
pub(crate) fn value(text: &str) -> Option<Result<Set, String>> {
    let (what, name, rest) = head(text)?;
    if !rest.is_empty() {
        return None;
    }
    let params = crate::expand::sliders();
    Some(finite(name, &params).and_then(|a| Ok(Set::of(sets(&a, what)?.iter().map(|v| Item::Set(set_of(&a, v))).collect()))))
}

/// `{ideals}(K)` だけの行
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let (what, name, rest) = head(row.source).ok_or("ideals(K) のように、代数の名前を 1 つ書いてください")?;
    if !rest.is_empty() {
        // 式・主張の中の使い方は、集合の集合の道で
        return Ok(Shaped::No);
    }
    let a = finite(name, row.params)?;
    let all = sets(&a, what)?;
    let k = shown_name(&a.name);
    let texts: Vec<String> = all.iter().map(|v| set_of(&a, v).text()).collect();
    let proper = all.iter().filter(|v| v.len() < a.elems.len()).count();
    let count = match what {
        What::Filters if proper < all.len() => format!("{} 個（全体のほかは {proper} 個）", all.len()),
        _ => format!("{} 個", all.len()),
    };
    let list = if texts.is_empty() { String::new() } else { format!(": {}{}", texts.iter().take(set_of_sets::SHOWN).cloned().collect::<Vec<_>>().join(", "), if texts.len() > set_of_sets::SHOWN { ", …" } else { "" }) };
    let kind = format!("代数 {k} の{} {count}{list}", what.name());
    if all.is_empty() {
        let mut s = Scene::new(kind);
        s.note(format!("条件（{}）をみたす集まりはありません", condition(what)));
        return Ok(Shaped::Scene(s));
    }
    let mut s = if row.draw && row.settings.text("show") == Some("paint") {
        painted(row, &a, what, &all, &texts)?
    } else {
        let set = Set::of(all.iter().map(|v| Item::Set(set_of(&a, v))).collect());
        set_of_sets::picture(row, &set)?
    };
    s.kind = kind;
    s.note(format!("{}: {}", what.name(), condition(what)));
    Ok(Shaped::Scene(s))
}

fn condition(what: What) -> &'static str {
    match what {
        What::Ideals => "0 が入り、∨ に閉じ、下に閉じる",
        What::Filters => "1 が入り、∧ に閉じ、上に閉じる",
        What::Ultra => "0 の入らないフィルターで、どの x も、x か ¬x が入る",
    }
}

/// 代数の図の上に、集まりを 1 つずつ塗る。どれも、1 つの元の下（上）の全部なので、たたいた元の集まりも選べる
fn painted(row: &Row, a: &Algebra, what: What, all: &[Vec<u32>], texts: &[String]) -> Result<Scene, String> {
    let Some(f) = &a.finite else { return Ok(Scene::default()) };
    let mut s = Scene::default();
    let place = Place::new(row, &mut s);
    let names: Vec<String> = (0..f.n as u32).map(|k| a.text(k)).collect();
    let panel = Panel::new(&place, f, names, place.frame)?;
    panel.lines(&mut s);
    // 端の元: イデアルはいちばん上、フィルターはいちばん下
    let end = |v: &[u32]| v.iter().copied().find(|e| v.iter().all(|x| if what == What::Ideals { f.le(*x, *e) } else { f.le(*e, *x) }));
    let side = if what == What::Ideals { "下" } else { "上" };
    let ends: Vec<Option<u32>> = all.iter().map(|v| end(v)).collect();
    let chosen = row.settings.text("end").and_then(|t| t.trim().parse::<u32>().ok()).and_then(|e| ends.iter().position(|x| *x == Some(e)));
    // はじめは、真ん中の大きさのもの（全体や {0} だけでないもの）
    let at = chosen.unwrap_or(all.len() / 2);
    let tags: Vec<String> = (0..f.n as u32)
        .map(|k| match ends.iter().position(|e| *e == Some(k)) {
            Some(j) => format!("{}（たたくと、この元の{side}の全部: {}）", a.text(k), texts[j]),
            None => a.text(k),
        })
        .collect();
    panel.marks(&mut s, &|_| (false, 0), &tags, "end");
    let show = |v: &[u32]| -> Vec<[f64; 3]> { (0..f.n as u32).map(|k| if v.contains(&k) { panel.at[k as usize] } else { BREAK }).collect() };
    let layer = s.point(Layer { pieces: (0..f.n as u32).collect(), tags: tags.clone(), pick: "end".into(), ..Layer::new(Role::Closed, &show(&all[at])) });
    if panel.labels(&place, &mut s, &|_| false) {
        s.note(HIDDEN);
    }
    let text = |j: usize| format!("{} / {}: {}{}", j + 1, all.len(), texts[j], ends[j].map_or(String::new(), |e| format!("（{} の{side}の全部）", a.text(e))));
    s.note(format!("● が集まりの元、○ がほかの元。▶ で次の{}へ。元をたたくと、その{side}の全部になる", what.name()));
    if all.len() > 1 {
        s.frames = Some(Frames {
            name: what.name().into(),
            times: (0..all.len()).map(|j| j as f64 + 1.0).collect(),
            at,
            tracks: vec![Track { target: Target::Points(layer), part: Part::All, data: all.iter().flat_map(|v| show(v)).flatten().collect() }],
            texts: (0..all.len()).map(text).collect(),
        });
    } else {
        s.labels.push(Label { at: place.at([(place.frame[0] + place.frame[1]) / 2.0, place.frame[3] - 0.07 * (place.frame[3] - place.frame[2])]), text: texts[at].clone(), role: Role::Aux });
    }
    Ok(s)
}
