//! 0・1 の状態の動き（固定点・周期・更新の順番・可逆か）（文書 32 `docs/plan-boolean-algebra.md` の BA8）。
//!
//! - どの書き方も [`read`] が 1 つの表（状態 × 入力 → 次の状態）にする: `transitions(G)`・`transitions(x,y)`（漸化式の名前）・
//!   `(x,y)↦(x⊕y,x)`・定義の行 `G(x,y)=(x⊕y,x)`・1 行に並べた漸化式・`Q'=T⊕Q`。動きの計算は `fieldnum::transition`
//! - 名前を付けない書き方・定義の行は、**論理の演算（∧・∨・⊕・¬・⇒）があって、0 と 1 の組での値がいつも 0・1 のときだけ**この図にする。
//!   ほかの行（ベクトル場 $(y,x)$・写像 $(x+y,x)$）は今までどおり。`transitions(G)` は記号によらず、値が 0・1 なら描く
//! - 初めの値（`x_0=1`）も入力も決まっている漸化式 1 本ずつの行は、今までどおり数列の図。図にするのは `transitions(x,y)`
//! - 1 行に並べた漸化式は、定義の表を作るときに 1 つずつの行に分ける（[`separated`]。`x_3` などがほかの行から使える）
//! - ⚙ の鍵: `order`（同時・`first`・`last`・`single`）・`from`（▶ を始める状態の番号。点を押しても入る）・`layout`（`cube`・`rings`）・
//!   `steps`（入力の決まっている動きの歩数）・`arrowtext`（矢印のそばの字）
//! - テストは `core/tests/bool_transitions.rs`

pub(super) mod draw;
mod read;

use super::{Claim, Known, Row, Shaped};
use crate::scene::Scene;
use read::Rule;

/// 入力の決まっている動きの、⚙ で決めていないときの歩数
const STEPS: f64 = 24.0;
/// 種類の文の頭
const KIND: &str = "0・1 の状態の動き";

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if text.starts_with("{mapping}") {
        return Ok(unnamed(row).unwrap_or(Shaped::No));
    }
    let mut logical = read::logical(text);
    // y_(n+1)=x_(n) は、論理の演算のある相方の行 x_(n+1)=x_(n)⊕y_(n) があれば、この図
    if !text.contains('=') || !logical && !text.contains("mod") && !text.contains("+1)") {
        return Ok(Shaped::No);
    }
    if let Some((name, rule)) = read::definition(text) {
        // 同じ名前のスライダーがあれば積の式、上の行に同じ名前の定義があれば方程式
        if row.params.contains_key(&name) {
            return Ok(Shaped::No);
        }
        let shaped = quiet(row, &rule);
        if let Shaped::Scene(s) = &shaped {
            crate::expand::mark_def_line(&name, Some(s.kind.clone()));
        }
        return Ok(shaped);
    }
    let names = read::stepped(text);
    if names.is_empty() {
        return Ok(Shaped::No);
    }
    let single = names.len() == 1;
    let primed = read::primed(text);
    // x′ = x + y は微分方程式の行
    if primed && !logical {
        return Ok(Shaped::No);
    }
    let old = single && !primed;
    let system = match read::system(row, Some(text), &names) {
        Ok(Some(s)) => s,
        Ok(None) => return Ok(Shaped::No),
        Err(_) if old || !logical => return Ok(Shaped::No),
        Err(e) => return Err(e),
    };
    if !system.rule.boolean() {
        return Ok(Shaped::No);
    }
    logical |= system.rule.logical();
    // 初めの値が一部だけ決まっている漸化式は、足りない値を今までの道が言う
    if old && system.missing > 0 && system.missing < system.rule.states.len() {
        return Ok(Shaped::No);
    }
    let model = match system.rule.model(row, system.start, steps(row)) {
        Ok(Some(m)) => m,
        Ok(None) => return Ok(Shaped::Scene(Scene::new(KIND))),
        Err(_) if old || !logical => return Ok(Shaped::No),
        Err(e) => return Err(e),
    };
    if old && system.start.is_some() && (model.inputs.is_empty() || model.feed.is_some()) {
        return Ok(Shaped::No);
    }
    // 行を分けて書いた連立は、いちばん上の行だけが描く
    if single && !names.contains(&system.first) {
        let mut s = Scene::new(KIND);
        s.note(format!("図は、{} の行に描いています（{} をまとめて 1 つの状態にする）", crate::expand::screen_name(&system.first), model.states.join("・")));
        crate::expand::mark_def_line(&names[0], Some(s.kind.clone()));
        return Ok(Shaped::Scene(s));
    }
    let s = draw::scene(row, &model);
    // 番号つきの漸化式は、数列の定義の行でもある
    if !primed {
        crate::expand::mark_def_line(&names[0], Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// ほかの行から名前で使われる行。写像 `G` はふつうの関数の定義のまま、漸化式は数列の定義のままなので、引き受けない
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// `{transitions}(…)` の行
pub fn transitions(row: &Row) -> Result<Shaped, String> {
    const HOW: &str = "transitions(G) の形で、写像の名前（G(x, y) = (x ⊕ y, x) の G）・漸化式の名前（transitions(x, y)）・(x, y) ↦ (x ⊕ y, x) のどれかを入れてください";
    let args = row.args();
    if args.is_empty() {
        return Err(HOW.into());
    }
    if let [a] = args.as_slice() {
        if a.text.contains('↦') {
            let rule = read::arrow(&a.text).ok_or(HOW)?;
            return named(row, &rule, None);
        }
        let name = read::name(&a.text).ok_or(HOW)?;
        if crate::expand::function_arity(&name).is_some() {
            return named(row, &read::function(row, &name)?, None);
        }
    }
    let names: Vec<String> = args.iter().map(|a| read::name(&a.text)).collect::<Option<_>>().ok_or(HOW)?;
    let Some(system) = read::system(row, None, &names)? else {
        let n = crate::expand::screen_name(&names[0]);
        if let Some(k) = read::ahead(&names[0]) {
            let m = if n == "y" { "z" } else { "y" };
            let how = if k == 2 {
                format!("{m}_n = {n}_(n+1) と置いて、{n}_(n+1) = {m}_n と {m}_(n+1) = …（{m}_n と {n}_n の式）の 2 行にすると、状態の図になります")
            } else {
                format!("{n}_(n+1) から {n}_(n+{}) までに 1 つずつ名前を付けて、番号が 1 つだけ進む {k} 行にすると、状態の図になります", k - 1)
            };
            return Err(format!("{n} は {k} 個前までの値を使うので、1 つの値だけでは次が決まりません。{how}"));
        }
        return Err(format!("{n} は、写像でも漸化式でもありません（G(x, y) = (x ⊕ y, x) のような写像の行か、{n}_(n+1) = … の行を足してください）"));
    };
    if let Some(n) = names.iter().find(|n| !system.rule.states.contains(n)) {
        let n = crate::expand::screen_name(n);
        return Err(format!("{n} の漸化式がありません（{n}_(n+1) = … の行を足してください）"));
    }
    named(row, &system.rule, system.start)
}

/// 名前の無い写像 `(x,y)↦(x⊕y,x)` の行。0・1 の写像でなければ None（`image_pane::row` が先に聞き、None の行だけを受け持つ）
pub fn unnamed(row: &Row) -> Option<Shaped> {
    let shaped = quiet(row, &read::unnamed(row)?);
    (!matches!(shaped, Shaped::No)).then_some(shaped)
}

/// 1 行に並べた 0・1 の漸化式を、1 つずつの行に分ける（分けるものが無ければ None）。定義の表を作る初めに通す
pub(crate) fn separated(lines: &[&str]) -> Option<Vec<String>> {
    let one = |l: &str| (l.contains("+1)") && l.contains(',') && (read::logical(l) || l.contains("mod"))).then(|| read::separated(l)).flatten();
    lines.iter().any(|l| one(l).is_some()).then(|| lines.iter().flat_map(|l| one(l).unwrap_or_else(|| vec![l.to_string()])).collect())
}

fn steps(row: &Row) -> usize {
    row.settings.number("steps", STEPS).clamp(1.0, 1e6) as usize
}

/// 頼まれた図（読めなければ誤り）
fn named(row: &Row, rule: &Rule, start: Option<(i64, usize)>) -> Result<Shaped, String> {
    Ok(Shaped::Scene(match rule.model(row, start, steps(row))? {
        Some(m) => draw::scene(row, &m),
        None => Scene::new(KIND),
    }))
}

/// 形で見つけた写像の図（0・1 の写像でなければ、今までの道へ）
fn quiet(row: &Row, rule: &Rule) -> Shaped {
    match rule.model(row, None, 0) {
        Ok(Some(m)) => Shaped::Scene(draw::scene(row, &m)),
        Ok(None) => Shaped::Scene(Scene::new(KIND)),
        Err(_) => Shaped::No,
    }
}
