//! 代数の行 K=(B,∧,∨,¬,0,1;E)・添字の演算・妥当と帰結の行（文書 32 `docs/plan-boolean-algebra.md` の BA2）の、答えと絵。
//!
//! 行を読むのは `crate::algebra`（一覧の全部を見て、代数の行を印の行 `@algebrarow(番号)` に替える）。ここは印の行だけを受け持つ:
//! 代数の行は色つきの演算表と法則の一覧、妥当・帰結の行は真偽と反例、札の代数の式は値
//!
//! ⚙ の値: `algebra`（添字の無い ∧・∨・¬ の行を読む代数の名前）・`draw`（`and`・`or`・`not`・`imp`・`meet` の表のどれを描くか。ほかの値は `order::picture` が受け持つ）

use super::table::{board, Color, Paint, Place};
use super::{Claim, Known, Row, Shaped};
use crate::algebra::eval::{self, Answer};
use crate::algebra::laws::{self, Outcome};
use crate::algebra::{note_algebra, Algebra, Asked, Query, Verdict};
use crate::expand::{mark_def_line, pretty_name, set_kind};
use crate::scene::{Act, Action, Label, Role, Scene};

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    // 公理だけで決めた演算の行（文書 43 の OP6）
    if let Some(s) = crate::structure::theory::row(row) {
        return Ok(Shaped::Scene(s));
    }
    // 値を 1 つずつ書いて決めた演算の行（文書 43 の OP3）
    if let Some(s) = crate::operations::entries::row(row).or_else(|| crate::operations::exponents::row(row)) {
        return Ok(Shaped::Scene(s));
    }
    let Some(q) = crate::algebra::query(row.source) else {
        return match with_readings(row)? {
            Shaped::No => Ok(crate::structure::clauses::note(row)),
            made => Ok(made),
        };
    };
    if super::set_algebra::owns(&q) {
        return Ok(Shaped::No);
    }
    let scene = match &q {
        Query::Map(_) => return Ok(Shaped::No),
        Query::Algebra(k) => return definition(row, k).map(Shaped::Scene),
        Query::Operation(name, what) => {
            mark_def_line(name, None);
            let mut s = Scene::new(what.clone());
            // 宣言した台で、本当に演算になっているか（D7）
            crate::operations::closure(name, row.params).into_iter().for_each(|n| s.note(n));
            s
        }
        Query::Table(t) => {
            mark_def_line(&t.name, None);
            let mut s = Scene::new(format!("演算表 {}（元 {} 個）", pretty_name(&t.name), t.cols.len()));
            table(&mut s, &t.rows, &t.cols, &t.cells.concat());
            s
        }
        Query::Models(asked) => models(row, asked)?,
        Query::Statement(k, asked) => statement(k, asked, row)?,
        Query::Truth(text, used) => {
            used.iter().for_each(|k| note_algebra(k));
            Scene::new(match crate::algebra::settled_truth(text, row.params) {
                Some(true) => "成り立つ（真）",
                Some(false) => "成り立たない（偽）",
                None => "真か偽か、この方法では決められません（分数で正確に計算できない式があります）",
            })
        }
        Query::Choice(k, reason) => choice(k, reason),
        Query::Waiting(k) => {
            note_algebra(k);
            Scene::new(format!("代数 {} の表を作っている途中（まだ決まらない）", pretty_name(k)))
        }
        Query::Cosets(k, h, text) => {
            note_algebra(k);
            crate::structure::maps::cosets(row, k, h, text)?
        }
    };
    let mut scene = scene;
    if !matches!(q, Query::Algebra(_)) {
        let (notes, actions) = readings();
        notes.into_iter().for_each(|n| scene.note(n));
        scene.actions.extend(actions);
    }
    set_kind(scene.kind.clone());
    Ok(Shaped::Scene(scene))
}

/// 決めていない含意などの読み方の知らせと、もう 1 つの定義にするボタン
fn readings() -> (Vec<String>, Vec<Action>) {
    let (mut notes, mut actions) = (Vec::new(), Vec::new());
    for (k, note) in crate::algebra::readings() {
        if note.contains("¬a∨b") {
            actions.push(by_negation(&k, "⇒ を ¬a ∨ b と決める"));
        }
        notes.push(note);
    }
    (notes, actions)
}

/// 計算エンジンの式になった行: 含意の読み方などの知らせを重ねる
fn with_readings(row: &Row) -> Result<Shaped, String> {
    let (notes, actions) = readings();
    Ok(match read_as(row)? {
        Shaped::No | Shaped::Over(_) if !notes.is_empty() => Shaped::Over(Scene { notes, actions, ..Scene::default() }),
        shaped => shaped,
    })
}

/// 代数の行の絵と種類の文。同じ名前の 2 つ目の行は、中では別の名前（`Kǀ1`）なので、誤りの文でも、書いた名前で言う
pub(super) fn definition(row: &Row, k: &str) -> Result<Scene, String> {
    let mut s = algebra(row, k).map_err(|e| match k.split_once(crate::generic::MARK) {
        Some((name, _)) => e.replace(k, name),
        // 名前の無い組の行 (ℝ,⋆)
        None if k == crate::algebra::NAMELESS => e.replace(&format!("{k} の "), "").replace(&format!("{k} の"), "").replace(k, "この組"),
        None => e,
    })?;
    if k == crate::algebra::NAMELESS {
        if let Ok(own) = crate::algebra::world().source(k) {
            s.kind = s.kind.replace(k, &crate::structure::nameless_text(&own));
        }
    }
    set_kind(s.kind.clone());
    Ok(s)
}

/// 添字の無い ∧・∨・¬ の行（代数の行が一覧にあるとき）: ⚙ の `algebra` の代数で読む。書いていなければ、⚙ の欄を出すだけ
fn read_as(row: &Row) -> Result<Shaped, String> {
    let k = row.settings.text("algebra").map(|k| super::unwritten(k.trim())).filter(|k| !k.is_empty());
    let Some(text) = crate::algebra::read_as(row.source, k.as_deref())? else { return Ok(Shaped::No) };
    Ok(match k {
        Some(k) => {
            crate::expand::add_note(&format!("∧・∨・¬ は代数 {} の演算", pretty_name(&k)));
            Shaped::Rewrite(text)
        }
        None => Shaped::Over(Scene::default()),
    })
}

/// ほかの行から名前で使われる行（代数の行は `crate::algebra` が先に読むので、ここには来ない）
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 代数の行
fn algebra(row: &Row, k: &str) -> Result<Scene, String> {
    // 群・環・距離・関係・集合の族・作用（文書 31 の LF6）
    if let Some(s) = crate::structure::scene(row, k)? {
        return Ok(s);
    }
    let written = crate::generic::shown(k);
    let derived = crate::algebra::derived(k);
    // 名前の無い行 K/I は、書いた形を名前にする
    if !written.is_empty() {
        mark_def_line(written, None);
    }
    let name = derived.as_ref().filter(|_| written.is_empty()).map_or_else(|| pretty_name(written), |d| d.text());
    if let Some(s) = derived.as_ref().map(|d| super::set_algebra::large(row, d)).transpose()?.flatten() {
        note_algebra(k);
        return Ok(s);
    }
    match super::order::unbounded(row, k, &name) {
        Ok(Some(s)) => return Ok(s),
        Ok(None) => {}
        // 半順序でない関係は、どの法則が壊れるかを、関係の構造として見せる
        Err(e) if e.contains("半順序ではありません") => {
            let source = crate::algebra::world().source(k)?;
            let mut s = crate::structure::relations::relation(row, k, &source, &name).map_err(|_| e.clone())?;
            s.note(e);
            return Ok(s);
        }
        Err(e) => return Err(e),
    }
    let made = eval::table(k, row.params)?;
    note_algebra(k);
    let Some(a) = made else { return Ok(Scene::new(format!("代数 {name}（演算の表を作っている途中）"))) };
    // 開集合の代数: 演算の値が開集合にならなければ、その例を言う
    let opens = laws::open_sets(k, row.params).transpose()?;
    let key = format!("algebra laws {}", a.stamp);
    let (found, _) = laws::all(&a, &key, row.params);
    let holds: Vec<&str> = found.iter().filter(|l| l.1 == Outcome::Holds).map(|l| l.0).collect();
    let all = holds.len() == laws::LAWS.len();
    let what = match (all, a.ordered) {
        (true, _) => "ブール代数",
        (_, true) => "束",
        _ => "代数",
    };
    let mut s = match &a.finite {
        Some(f) if a.ordered => Scene::new(format!("{what} {name}（元 {} 個、順序 {} から）", f.n, crate::algebra::order_sign(k))),
        Some(f) => Scene::new(format!("{what} {name}（元 {} 個、指定値 {}）", f.n, a.designated_text())),
        None if opens.is_some() => Scene::new(format!("数直線の開集合の代数 {name}（元は無限個。反例だけを探す）")),
        // 区間か、条件で書いた集合
        None => Scene::new(format!("{what} {name}（元を並べられないので、演算の表は作りません）")),
    };
    outcomes(&mut s, &found);
    if let Some(sample) = &opens {
        s.note(format!("？ の法則は、3 個の点で切った開集合 {} 個のどの組でも成り立ちます（すべての開集合で確かめたのではありません）", sample.elems.len()));
        return Ok(s);
    }
    if let Some(n) = super::order::order_note(row, k)? {
        s.note(n);
    }
    if !row.draw {
        return Ok(s);
    }
    if let Some(other) = super::set_algebra::picture(row, &a)? {
        return Ok(Scene { kind: s.kind, notes: other.notes.iter().chain(&s.notes).cloned().collect(), ..other });
    }
    if let Some(other) = super::order::picture(row, &a)? {
        // 分配は、上の法則の欄にもう出ている
        let notes = s.notes.into_iter().chain(other.notes.into_iter().filter(|n| !n.starts_with("分配法則は成り立ちます"))).collect();
        return Ok(Scene { kind: s.kind, notes, ..other });
    }
    operation(row, &mut s, &a);
    Ok(s)
}

/// 法則の ○・× の欄
pub(super) fn outcomes(s: &mut Scene, found: &[(&str, Outcome)]) {
    let names = |want: &Outcome| found.iter().filter(|l| l.1 == *want).map(|l| l.0).collect::<Vec<_>>().join("・");
    let yes = names(&Outcome::Holds);
    if !yes.is_empty() {
        s.note(format!("○ {yes}"));
    }
    for (name, o) in found {
        if let Outcome::Fails(at) = o {
            s.note(if at.is_empty() { format!("× {name}") } else { format!("× {name}（反例 {at}）") });
        }
    }
    let open = names(&Outcome::Unknown);
    if !open.is_empty() {
        s.note(format!("？ {open}（この方法では決められません）"));
    }
    let skipped = names(&Outcome::Skipped);
    if !skipped.is_empty() {
        s.note(format!("{skipped} は、¬ か 0・1 が決まっていないので調べていません"));
    }
}

/// 色つきの演算表を足す
pub(super) fn operation(row: &Row, s: &mut Scene, a: &Algebra) {
    let Some(f) = &a.finite else { return };
    let n = f.n;
    let text = |k: usize| a.text(k as u32);
    let names: Vec<String> = (0..n).map(text).collect();
    let (sign, cells) = match row.settings.text("draw").unwrap_or("and") {
        "or" => ("∨", &f.join),
        "not" if f.not.is_some() => ("¬", f.not.as_ref().unwrap_or(&f.meet)),
        "imp" if f.imp.is_some() => ("⇒", f.imp.as_ref().unwrap_or(&f.meet)),
        _ => ("∧", &f.meet),
    };
    let unary = cells.len() == n && sign == "¬";
    let rows = if unary { vec!["¬".to_string()] } else { names.clone() };
    paint(s, &rows, &names, cells, &names);
    s.labels.push(Label { at: [-0.5, 0.5, 0.0], text: sign.into(), role: Role::Main });
    s.note(if unary { "図は ¬ の表（上が元、下がその否定）".to_string() } else { format!("図は a {sign} b の表（a は左の見出し、b は上の見出し）。同じ色は同じ元") });
}

/// 元 × 元の表に、2 種類の印の色と字を付けた絵（含意の 2 つの定義の違い）
pub(super) fn marked(s: &mut Scene, names: &[String], cells: &[u32], texts: Vec<String>, kinds: [&str; 2]) {
    let n = names.len();
    paint(s, names, names, cells, &kinds.map(String::from));
    if let Some(c) = &mut s.cells {
        c.texts = (0..n).rev().flat_map(|i| texts[i * n..(i + 1) * n].to_vec()).collect();
    }
}

/// 値の番号の表の絵
fn paint(s: &mut Scene, rows: &[String], cols: &[String], cells: &[u32], names: &[String]) {
    let (h, w) = (rows.len(), cols.len());
    if h == 0 || w == 0 {
        return;
    }
    // 表の左上の角を原点に置く（座標軸が、升の字と見出しに重ならないように）
    let place = Place { corner: [0.5, 0.5 - h as f64], ..Place::matrix([0, 0], h, w) };
    // 下の行から
    let order: Vec<usize> = (0..h).rev().flat_map(|i| (0..w).map(move |j| i * w + j)).collect();
    let values: Vec<f64> = order.iter().map(|k| f64::from(cells[*k])).collect();
    let texts: Vec<String> = order.iter().map(|k| names[cells[*k] as usize].clone()).collect();
    let paint = Paint::new(values.iter().copied(), Color::Class);
    let mut b = board(&values, &place, &paint, texts, true);
    // 色の説明は、番号でなく元の名前で
    if let Paint::Class(seen) = &paint {
        b.raster.labels = seen.iter().map(|v| names[*v as usize].clone()).collect();
    }
    b.index = None;
    s.cells = Some(b);
    let head = |at, text: &String| Label { at, text: text.clone(), role: Role::Aux };
    s.labels.extend(rows.iter().enumerate().step_by(h.div_ceil(40)).map(|(k, t)| head([-0.5, -0.5 - k as f64, 0.0], t)));
    s.labels.extend(cols.iter().enumerate().step_by(w.div_ceil(40)).map(|(k, t)| head([k as f64 + 0.5, 0.5, 0.0], t)));
}

/// 演算表の行の絵（字のまま。どの代数の元かは、使う代数の行が決める）
fn table(s: &mut Scene, rows: &[String], cols: &[String], cells: &[String]) {
    let mut names: Vec<String> = Vec::new();
    let shown = |t: &String| crate::expand::pretty_name(&super::unwritten(&t.replace("((", "(").replace("))", ")")));
    let numbers: Vec<u32> = cells
        .iter()
        .map(|c| {
            let c = shown(c);
            names.iter().position(|n| *n == c).unwrap_or_else(|| {
                names.push(c);
                names.len() - 1
            }) as u32
        })
        .collect();
    let cols: Vec<String> = cols.iter().map(shown).collect();
    let rows: Vec<String> = if rows.is_empty() { vec!["¬".into()] } else { rows.iter().map(shown).collect() };
    if numbers.len() == rows.len() * cols.len() {
        paint(s, &rows, &cols, &numbers, &names);
    }
    s.note("K = (台, この表の名前, …) のように、代数の行の演算に使います");
}

/// 妥当 K ⊨ φ・帰結 φ, ψ ⊨_K χ
fn models(row: &Row, asked: &Asked) -> Result<Scene, String> {
    let r = crate::algebra::asked_models(asked, row.params)?;
    note_algebra(&r.name);
    let k = pretty_name(&r.name);
    let mut s = Scene::new(match (&r.verdict, r.letters.is_empty()) {
        (Some(Verdict::Checked(_)), true) => "成り立つ（真）".to_string(),
        (Some(Verdict::Checked(n)), false) => format!("成り立つ（真）。{} 組すべてで確かめた", crate::timing::count_text(*n as f64)),
        (Some(Verdict::Counter(v)), _) if v.is_empty() => "成り立たない（偽）".to_string(),
        (Some(Verdict::Counter(v)), _) => format!("成り立たない（偽）。反例: {}", v.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join("、")),
        (Some(Verdict::Tried(n)), _) => {
            let n = crate::timing::count_text(*n as f64);
            crate::timing::note_unfinished(&format!("{n} 組まで"));
            format!("調べた {n} 組では成り立つ（途中まで。全部ではない）")
        }
        (None, _) => r.text.clone(),
    });
    if let Some(v) = &r.value {
        s.note(match &r.designated {
            Some(e) => format!("このときの値は {v}（指定値 {e} に入りません）"),
            None => format!("このとき、両側の値は {v}"),
        });
    }
    if let Some(v) = &r.value {
        super::modal::shown_states(row, &r.name, v, r.verdict.as_ref(), &mut s);
    } else if let (Some(Verdict::Checked(_)), Some(_)) = (&r.verdict, &r.designated) {
        // どの元でも成り立つ式: すべての点を塗る（枝の数のスライダーを動かしても、図が消えない）
        super::modal::shown_states(row, &r.name, "", None, &mut s);
    }
    if r.vacuous {
        s.note("前提が指定値に入る組が 1 つも無いので、どんな結論も成り立ちます");
    }
    if !r.letters.is_empty() {
        s.note(format!("{} は、{k} のすべての元を動きます", r.letters.iter().map(|n| pretty_name(n)).collect::<Vec<_>>().join("・")));
    }
    let same: Vec<String> = r.letters.iter().filter(|n| row.params.contains_key(*n)).map(|n| pretty_name(n)).collect();
    if !same.is_empty() {
        s.note(format!("{} はスライダーの値でなく、どの元にもなる文字と読みました", same.join("・")));
    }
    if let Some((zero, one)) = &r.bounds {
        s.note(format!("式の 0 と 1 は、{k} の 0 と 1（{zero} と {one}）です"));
    }
    Ok(s)
}

/// 札・組・演算表の代数の、式と文
fn statement(k: &str, asked: &Asked, row: &Row) -> Result<Scene, String> {
    note_algebra(k);
    let list = |v: &[(String, String)]| v.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join("、");
    Ok(match eval::statement(k, asked, row.params)? {
        Answer::Value(v) => {
            let mut s = Scene::new(format!("値は {v}（代数 {} の元）", pretty_name(k)));
            super::modal::shown_states(row, k, &v, None, &mut s);
            s
        }
        Answer::Unfinished(n) => {
            crate::timing::note_unfinished(&format!("{n} 組まで"));
            Scene::new("調べている途中（まだ決まらない）")
        }
        Answer::Truth { holds, lead, evidence, count } => {
            let all = format!("{} 組すべてで確かめた", crate::timing::count_text(count as f64));
            Scene::new(match (holds, lead) {
                (true, Some(true)) if !evidence.is_empty() => format!("成り立つ（真）。例: {}", list(&evidence)),
                (true, Some(false)) => format!("成り立つ（真）。{all}"),
                (true, _) => "成り立つ（真）".into(),
                (false, Some(false)) if !evidence.is_empty() => format!("成り立たない（偽）。反例: {}", list(&evidence)),
                (false, Some(true)) => format!("成り立たない（偽）。{all}"),
                (false, _) => "成り立たない（偽）".into(),
            })
        }
    })
}

/// 含意を ¬a∨b と決める行を足すボタン
pub(super) fn by_negation(k: &str, label: &str) -> Action {
    let n = crate::algebra::latex_name(k);
    Action { label: label.into(), what: Act::AddRows(vec![format!("a\\Rightarrow_{{{n}}}b=\\lnot_{{{n}}}a\\lor_{{{n}}}b")]) }
}

/// 含意の 2 つの定義が違うとき: どちらかの行を足すボタン
fn choice(k: &str, reason: &str) -> Scene {
    note_algebra(k);
    let mut s = Scene::new("含意が決まっていない");
    s.problem = Some(format!("{reason}。どちらかの定義の行を足してください"));
    let n = crate::algebra::latex_name(k);
    let set = crate::algebra::latex_set(k);
    s.actions = vec![
        by_negation(k, "¬a ∨ b と決める"),
        Action {
            label: "a ∧ z ≤ b となる最大の z と決める".into(),
            what: Act::AddRows(vec![format!("a\\Rightarrow_{{{n}}}b=\\max\\left\\{{z\\in {set}\\mid a\\land_{{{n}}}z\\le_{{{n}}}b\\right\\}}")]),
        },
    ];
    s
}
