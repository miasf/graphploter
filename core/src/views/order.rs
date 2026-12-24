//! 束のハッセ図・補元・含意・演算の組から作れる関数（文書 32 `docs/plan-boolean-algebra.md` の BA5）。
//!
//! | 行 | 絵 |
//! |---|---|
//! | $\operatorname{hasse}(K)$（$K$ は代数の行。順序だけの $K=(D,\preceq)$ も） | ハッセ図。⚙ で 2 つの元の ∧・∨ への道、含意の候補、補元、¬¬、法則の反例 |
//! | $\operatorname{hasse}(K,S)$ | 元の集まり $S$ と、その最大・最小の元（無ければ極大・極小の元）を光らせる |
//! | $\operatorname{hasse}(D,\preceq)$・$\operatorname{hasse}(R)$ | 台と順序・関係から直に |
//! | $\operatorname{gen}(\land,\lor)$ | 演算の組から作れる関数の全部（`order/gen.rs`） |
//!
//! $\operatorname{atoms}(K)$・束の順序の $\max$ は、値になるので `crate::algebra` が読む。絵は `order/draw.rs`、計算の芯は `fieldnum::poset`。
//!
//! ⚙ の値: `ordershow`（`path`・`imp`・`comp`・`neg`・`dist`・`mod`。無ければ全体）・`ordera`・`orderb`（元の番号）・`ordertap`（たたいた元を入れる側。
//! `a` か `b`）・`orderno`（何番目の反例か。1 から）・`genvars`（`gen` の変数の数）。代数の行では `draw=hasse`

use std::rc::Rc;

use fieldnum::poset::{Broken, Order};

use super::{Claim, Known, Row, Shaped};
use crate::algebra::ordered::{self, Poset};
use crate::algebra::{direct, eval, is_source, note_algebra, Algebra};
use crate::expand::pretty_name;
use crate::scene::Scene;

mod draw;
mod gen;

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    gen::counted_row(row)
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 代数の行の絵（⚙ の `draw`）: ハッセ図・含意の 2 つの定義の違い。None なら演算表
pub(crate) fn picture(row: &Row, a: &Algebra) -> Result<Option<Scene>, String> {
    match row.settings.text("draw") {
        Some("hasse") => {}
        None if a.ordered => {}
        Some("impdiff") => return Ok(draw::differences(a)),
        _ => return Ok(None),
    }
    let Some(f) = a.finite.as_ref().filter(|_| !a.single) else { return Ok(None) };
    let order = Order::of(f);
    if let Some(e) = broken(a, &order) {
        let mut s = Scene::default();
        s.note(format!("ハッセ図は描けません: {e}"));
        super::algebra::operation(row, &mut s, a);
        return Ok(Some(s));
    }
    Ok(Some(draw::figure(row, a, &order, None)?))
}

/// 演算 ∧ の決める順序が半順序でない理由
fn broken(a: &Algebra, order: &Order) -> Option<String> {
    let t = |k: usize| a.text(k as u32);
    let why = match order.broken()? {
        Broken::Reflexive(x) => format!("{0} ∧ {0} が {0} でない", t(x)),
        Broken::Antisymmetric(x, y) => format!("{0} と {1} が、互いに相手以下になる", t(x), t(y)),
        Broken::Transitive(x, y, z) => format!("{0} ≤ {1}、{1} ≤ {2} なのに {0} ≤ {2} でない", t(x), t(y), t(z)),
    };
    Some(format!("{} の x ≤ y（x ∧ y = x のこと）は半順序ではありません（{why}）", a.name))
}

/// 順序だけの代数の行で、束でないもの: 半順序の図と、束でない理由。束なら None
pub(super) fn unbounded(row: &Row, k: &str, name: &str) -> Result<Option<Scene>, String> {
    if crate::algebra::order_sign(k).is_empty() {
        return Ok(None);
    }
    note_algebra(k);
    let Some(p) = eval::poset(k, row.params)? else { return Ok(None) };
    let Some(problem) = &p.problem else { return Ok(None) };
    let kind = format!("半順序 {name}（元 {} 個、順序 {} から。束ではない）", p.order.n, crate::algebra::order_sign(k));
    let mut s = if row.draw { draw::figure(row, &p.algebra, &p.order, None)? } else { Scene::default() };
    s.kind = kind;
    s.notes.insert(0, problem.clone());
    s.note(compared(&p.order));
    Ok(Some(s))
}

/// 順序の法則がそろうことと、全順序かどうか（関係の構造 `crate::structure::relations` と同じ文）
fn compared(order: &Order) -> &'static str {
    if (0..order.n).all(|a| (0..a).all(|b| order.le(a, b) || order.le(b, a))) {
        "反射・反対称・推移がそろい、どの 2 つも比べられる（全順序）"
    } else {
        "反射・反対称・推移がそろう（半順序）。比べられない組がある"
    }
}

/// 順序だけで決めた束の行に足す、順序の文
pub(super) fn order_note(row: &Row, k: &str) -> Result<Option<&'static str>, String> {
    if crate::algebra::order_sign(k).is_empty() {
        return Ok(None);
    }
    Ok(eval::poset(k, row.params)?.map(|p| compared(&p.order)))
}

/// `{hasse}(…)` の行
pub fn hasse(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let usage = || "hasse(K) の K には、代数の行の名前・半順序の関係を入れてください（hasse(D, ≼) のように、台と順序を直に書くか、2 つ目に光らせる元の集まりを書いてもよい）".to_string();
    let waiting = || Ok(Shaped::Scene(Scene::new("順序の表を作っている途中")));
    let Some(first) = args.first() else { return Err(usage()) };
    let k = super::unwritten(&first.text);
    let mut lit = args.get(1).map(|a| a.text.clone());
    let named = pretty_name(&k);
    let (p, name): (Rc<Poset>, String) = if let Some(s) = lit.as_ref().and_then(|t| direct(&first.text, t, row.params)) {
        let name = s.name.clone();
        s.from.iter().for_each(|n| crate::expand::note_used(n));
        let Some(p) = eval::ordered_source(&s, row.params)? else { return waiting() };
        lit = None;
        (p, name)
    } else if is_source(&k) {
        note_algebra(&k);
        if !crate::algebra::order_sign(&k).is_empty() {
            let Some(p) = eval::poset(&k, row.params)? else { return waiting() };
            (p, named)
        } else {
            let Some(a) = eval::table(&k, row.params)? else { return waiting() };
            let Some(f) = &a.finite else { return Err(format!("{named} の台の元を並べられないので、ハッセ図は描けません")) };
            if a.single {
                return Err(format!("{named} は演算が 1 つの構造なので、順序がありません（∧ と ∨ のある代数か、順序の関係を入れてください）"));
            }
            let order = Order::of(f);
            if let Some(e) = broken(&a, &order) {
                return Err(e);
            }
            (Rc::new(Poset { algebra: a, order, problem: None }), named)
        }
    } else {
        crate::expand::note_used(&k);
        let made = crate::algebra::relation(&k, row.params).ok_or_else(usage)??;
        (Rc::new(made), named)
    };
    let a = &p.algebra;
    let set = match (&lit, args.len()) {
        (_, 3..) => return Err(usage()),
        (Some(t), _) if a.finite.is_some() => Some(eval::members(a, t, row.params)?),
        (Some(_), _) => return Err(p.problem.clone().unwrap_or_else(usage)),
        _ => None,
    };
    let kind = format!("ハッセ図 {name}（元 {} 個、線 {} 本）", p.order.n, p.order.covers().len());
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let mut s = draw::figure(row, a, &p.order, set.as_deref())?;
    s.kind = kind;
    if let Some(e) = &p.problem {
        s.notes.insert(0, e.clone());
    }
    Ok(Shaped::Scene(s))
}

/// `{atoms}(…)` の行（代数の行があれば、`crate::algebra` が値に替えるので、ここには来ない）
pub fn atoms(row: &Row) -> Result<Shaped, String> {
    let k = row.args().first().map_or(String::new(), |a| pretty_name(&super::unwritten(&a.text)));
    Err(format!("atoms(K) の K には、代数の行の名前を入れてください（{} = (台, ∧, ∨, ¬, 0, 1) か、順序だけの {0} = (台, ≼) の行を足してください）", if k.is_empty() { "K".into() } else { k }))
}

/// `{gen}(…)` の行
pub fn generated(row: &Row) -> Result<Shaped, String> {
    gen::row(row)
}

/// 関係の組の並びから作った半順序（[`crate::algebra::relation`]）の見せ方をそろえる
pub(crate) fn from_pairs(name: &str, a: Algebra, order: Order) -> Result<Poset, String> {
    ordered::finish(name, &pretty_name(name), a, order)
}
