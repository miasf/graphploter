//! 様相 ◇P・□P・開集合の代数・平面の部分空間（文書 32 `docs/plan-boolean-algebra.md` の BA10）。
//!
//! | 行 | 何をするか |
//! |---|---|
//! | $\Diamond_RP$・$\Box_RP$・$\operatorname{Up}(W,R)$・$\operatorname{int}_T(A)$ | 行を読む前に、定義の集合の文に書き直す（[`open`]・`modal/notation.rs`） |
//! | その集合の入った文 $\Box_RP\subseteq P$・$\forall P\subseteq W\,(P\subseteq\Box_R\Diamond_RP)$ | 有限なら、要素を並べて全部調べる（`modal/claims.rs`） |
//! | 上に閉じた集合の代数の値・反例 | 点の矢印の図に塗る（[`shown_states`]） |
//! | 平面の部分空間 $a\cap(b+c)$・$L=(\{\{0\},a,b,c,\mathbb R^2\},\cap,+,{}^\perp,\dots)$ | 印の行に替えて `modal/plane.rs` が答える |
//! | 定義の文 $\{x\in W\mid\exists y\in W\,((x,y)\in R\land y\in P)\}$（短い名前から来た行も同じ文） | 今までの道の点の絵。⚙ `modal=arrows` で、関係の矢印の図の上に（`modal/graph.rs`） |
//!
//! ⚙ の値: `modal`（`arrows` なら矢印の図）・`modalat`（理由を見る点の番号。図の点を押しても入る）・
//! `modalshow`（`refl`・`trans`・`sym`: 関係の性質と式の対応を、全部の P で調べる）
//!
//! `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返す

use std::cell::RefCell;

pub(crate) use claims::put;

use super::{Claim, Known, Row, Shaped};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Act, Action, Scene};
use crate::value_logic::finite::Truth;

mod claims;
mod graph;
mod notation;
mod plane;

thread_local! {
    /// 区間に替えた名前（定義の行の名前と、使った名前。読む行は空の名前）。[`origins`] が、計算し直しの印にする
    static USED: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 書き直すものがあるかもしれない一覧か（文字を見るだけ）
fn maybe(line: &str) -> bool {
    line.contains(['◇', '□']) || ["@dalembert", "{Up}", "@relint(", "@relcl(", "@relbd(", "@relext(", "@span"].iter().any(|t| line.contains(t))
}

/// 式の一覧 `src` とこれから読む行 `rows` の中の、様相・区間の名前などの書き方を、定義の文に書き直す（無ければ None）。
/// 代数の行を読む前に呼ぶ（`crate::algebra::declare`）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    USED.with(|u| u.borrow_mut().clear());
    let lines = || src.lines().map(str::trim).filter(|l| !l.is_empty());
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let table = notation::Rows::read(lines().chain(own.iter().map(String::as_str)), params);
    let intervals = notation::intervals(&table);
    let written = lines().chain(own.iter().map(String::as_str)).any(maybe);
    let written = written || lines().any(|l| l.contains("∈ℝ⦄"));
    if !written && intervals.is_empty() && !own.iter().any(|r| r.starts_with('(')) {
        return None;
    }
    let mut used: Vec<(String, Vec<String>)> = Vec::new();
    let mut one = |l: &str, row: bool| -> String {
        let mut text = l.to_string();
        if let Some((t, names)) = notation::opened(&text, &intervals, &table) {
            let name = if row { String::new() } else { t.split_once('=').map(|(n, _)| crate::expand::set_def_name(n)).unwrap_or_default() };
            used.push((name, names));
            text = t;
        }
        if let Some(t) = notation::equal_interval(&text, &table) {
            text = t;
        }
        if maybe(&text) {
            if text.contains("@fracpart") && !text.contains("@span") {
                text = crate::textbook::braces::beside_sets(&text, true).unwrap_or(text);
            }
            for f in [notation::modal, notation::upward, notation::finite_topology] {
                text = f(&text, &table).unwrap_or(text);
            }
        }
        text
    };
    let new: Vec<String> = lines().map(|l| one(l, false)).collect();
    let mut mine: Vec<String> = own.iter().map(|r| one(r, true)).collect();
    // 平面の部分空間の行は、印の行に
    plane::open(&mut mine, &new, &table);
    let changed = new.iter().map(String::as_str).ne(lines()) || mine != own;
    if !changed {
        return None;
    }
    rows.clone_from_slice(&mine);
    USED.with(|u| *u.borrow_mut() = used);
    Some(new.join("\n"))
}

/// 区間に替えた名前を、計算し直しの印に足す（一般の定義を具体化した後に呼ぶ）
pub(crate) fn origins() {
    let used = USED.with(|u| u.borrow().clone());
    if used.is_empty() {
        return;
    }
    let (row, names): (Vec<_>, Vec<_>) = used.into_iter().partition(|(n, _)| n.is_empty());
    crate::generic::also(names, row.into_iter().flat_map(|(_, v)| v).collect());
}

/// ◇P・□P の定義の集合を読んだもの
struct Modal {
    /// 定義の行 `Q=…` の名前
    name: Option<String>,
    world: SetE,
    var: [String; 2],
    all: bool,
    relation: Formula,
    given: SetE,
}

/// 定義の文 `⦃x∣(x∈W)∧(@exists(y∈W) (x,y)∈R∧y∈P)⦄`・`…(@forall(y∈W) (x,y)∈R⇒y∈P)…`・`…(@exists(y∈P) (x,y)∈R)…`
fn read(text: &str) -> Option<Modal> {
    let (name, set) = match text.split_once('=') {
        Some((n, s)) if !n.contains(['⦃', '(', '⇔', '∈']) => (Some(crate::expand::set_def_name(n)), s),
        _ => (None, text),
    };
    let set = super::set_of_sets::bare(set);
    if !set.starts_with('⦃') || !["@exists(", "@forall("].iter().any(|q| set.contains(q)) {
        return None;
    }
    let SetE::Builder { point: Expr::Var(x), cond } = crate::parser::parse_set(set, &crate::expand::names()).ok()? else { return None };
    let Formula::And(parts) = *cond else { return None };
    let [Formula::In(Expr::Var(v), world), Formula::Quant { exists, var: y, range: Some(range), body }] = &parts[..] else { return None };
    if *v != x || *y == x {
        return None;
    }
    // x・y のほかの文字を含まない関係の文
    let related = |f: &Formula| {
        let mut vars = Vec::new();
        f.collect_vars(&mut vars);
        vars.contains(&x) && vars.contains(y)
    };
    let given = |f: &Formula| match f {
        Formula::In(Expr::Var(v), s) if v == y => Some(s.clone()),
        _ => None,
    };
    let (relation, given) = match (&**body, exists) {
        (Formula::And(v), true) => match &v[..] {
            [r, p] | [p, r] if related(r) && given(p).is_some() => (r.clone(), given(p)?),
            _ => return None,
        },
        (Formula::Implies(r, p), false) if related(r) => ((**r).clone(), given(p)?),
        // 範囲が P: ∃y∈P (x,y)∈R
        (r, true) if related(r) && format!("{range:?}") != format!("{world:?}") => (r.clone(), (**range).clone()),
        _ => return None,
    };
    Some(Modal { name, world: world.clone(), var: [x, y.clone()], all: !exists, relation, given })
}

/// 集合の名前（名前の付いていない集合は `other`）
fn set_word(s: &SetE, other: &str) -> String {
    match s {
        SetE::Named(n) => crate::expand::screen_name(n),
        _ => other.into(),
    }
}

/// 有限の範囲の全部を調べて、矢印の図にする。有限でなければ None
fn figure(row: &Row, m: &Modal) -> Option<Scene> {
    let mut t = Truth::new(row.params);
    let points = t.elements(&m.world).ok()?;
    if points.is_empty() || points.iter().any(|p| p.len() != 1) {
        return None;
    }
    let values: Vec<Rat> = points.iter().map(|p| p[0].clone()).collect();
    let mut fine = true;
    let frame = fieldnum::kripke::Frame::new(values.len(), &mut |a, b| {
        fine && t.at(vec![(m.var[0].clone(), values[a].clone()), (m.var[1].clone(), values[b].clone())], &m.relation).unwrap_or_else(|_| {
            fine = false;
            false
        })
    });
    if !fine {
        return None;
    }
    let given: Vec<bool> = points.iter().map(|p| t.member(&m.given, p).ok()).collect::<Option<_>>()?;
    crate::expand::note_params(&t.used);
    let answer = if m.all { frame.square(&given) } else { frame.diamond(&given) };
    let p = set_word(&m.given, "P");
    let relation = match &m.relation {
        Formula::In(_, s) => set_word(s, "関係"),
        _ => "関係".into(),
    };
    let named = m.name.as_deref().map(|n| format!("{} = ", crate::expand::screen_name(n))).unwrap_or_default();
    let sign = if m.all { "□" } else { "◇" };
    let mut s = graph::figure(row, &graph::Figure { names: values.iter().map(|v| v.to_string()).collect(), frame, given: (p.clone(), given), answer: (format!("{named}{sign}{p}"), answer), all: m.all, relation: &relation });
    if !matches!(m.given, SetE::Named(_)) && row.draw {
        s.note("P は、この行の中に書いた集合（元の名前の後ろの字）");
    }
    Some(s)
}

/// ◇・□ の定義の文かもしれない行か（文字を見るだけ）
fn quantified(text: &str) -> bool {
    text.contains('⦃') && text.contains('∣') && (text.contains("@exists(") || text.contains("@forall("))
}

/// 文の中に、◇・□ の定義の集合が入っているか（行の全体・定義の右辺を除く）
fn inside(text: &str) -> bool {
    use super::set_of_sets::matching;
    let own = text.split_once('=').filter(|(n, _)| notation::plain_name(n).is_some()).map_or(text, |t| t.1);
    text.match_indices('⦃').any(|(k, _)| matching(&text[k..]).map(|e| &text[k..k + e + '⦄'.len_utf8()]).is_some_and(|t| t != super::set_of_sets::bare(own) && quantified(t) && read(t).is_some()))
}

/// どの機能も受け持たない、◇・□ の定義の行に、矢印の図にするボタンと ⚙ を付ける（絵と種類の文は今までの道のまま）
pub(super) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    if !matches!(shaped, Shaped::No) || !row.draw || !quantified(row.source) {
        return (feature, shaped);
    }
    if read(row.source).and_then(|m| figure(&Row { draw: false, ..*row }, &m)).is_none() {
        return (feature, shaped);
    }
    let actions = vec![Action { label: "矢印の図で見る".into(), what: Act::Set("modal".into(), "arrows".into()) }];
    ("modal", Shaped::Over(Scene { actions, ..Scene::default() }))
}

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if let Some(answer) = plane::answer(row) {
        return answer;
    }
    if !quantified(text) {
        return Ok(Shaped::No);
    }
    if inside(text) && !row.settings.on("evon", false) {
        if let Some(s) = claims::row(row) {
            crate::expand::set_kind(s.kind.clone());
            return Ok(Shaped::Scene(s));
        }
    }
    if row.settings.text("modal") != Some("arrows") {
        return Ok(Shaped::No);
    }
    let Some(m) = read(text) else { return Ok(Shaped::No) };
    let Some(s) = figure(row, &m) else { return Ok(Shaped::No) };
    if let Some(n) = &m.name {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// 上に閉じた集合・有限の位相の代数（順序だけで決めた、∩ と ∪ で閉じた集合の束）の値を、点の矢印の図に塗る。
/// 点 x から y への矢印は「x の入る元の全部に y も入る」（上に閉じた集合の代数なら、もとの順序）。`counter` の反例の文字も名前の後ろに書く
pub(super) fn shown_states(row: &Row, k: &str, value: &str, counter: Option<&crate::algebra::Verdict>, s: &mut Scene) {
    use crate::algebra::Elem;
    let Some(a) = crate::algebra::find(k, row.params).filter(|a| a.ordered && row.draw) else { return };
    let n = a.atoms.len();
    let sets: Option<Vec<Vec<bool>>> = a.elems.iter().map(|e| if let Elem::Set(v) = e { Some((0..n as u32).map(|k| v.contains(&k)).collect()) } else { None }).collect();
    let Some(sets) = sets.filter(|v| n > 0 && n <= 40 && v.len() <= 512) else { return };
    let has = |f: &dyn Fn(bool, bool) -> bool| sets.iter().all(|u| sets.iter().all(|v| sets.contains(&u.iter().zip(v).map(|(x, y)| f(*x, *y)).collect())));
    if !has(&|x, y| x && y) || !has(&|x, y| x || y) {
        return;
    }
    let of = |t: &str| (0..a.elems.len()).find(|j| a.text(*j as u32) == t).map(|j| sets[j].clone());
    // 値の文が空なら、いちばん上の元
    let top = a.finite.as_ref().and_then(|f| f.one).map(|k| sets[k as usize].clone());
    let Some(filled) = (if value.is_empty() { top } else { of(value) }) else { return };
    let frame = fieldnum::kripke::specialization(n, &sets);
    let mut marks = vec![Vec::new(); n];
    if let Some(crate::algebra::Verdict::Counter(v)) = counter {
        for (letter, text) in v {
            for (m, on) in marks.iter_mut().zip(of(text).unwrap_or_default()) {
                if on {
                    m.push(letter.clone());
                }
            }
        }
    }
    let marks: Vec<String> = marks.into_iter().map(|m| m.join("・")).collect();
    graph::states(row, s, &a.atoms, &frame, &filled, &marks);
}

/// ほかの行から名前で使われる行（書き直した文が、ふつうの集合の定義になるので、引き受けない）
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}
