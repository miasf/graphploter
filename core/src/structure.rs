//! 構造（文書 31 の LF6）: 台に演算・距離・関係・集合の族・作用を組にして名前を付けた行 $G=(\mathbb Z/6\mathbb Z,+)$・$X=(\mathbb R^2,d)$・
//! $P=(D,\preceq)$・$T=(X,\mathcal O)$・$A=(G,X,\cdot)$ の、法則の検査と図。
//!
//! - 組の行を読むのは `crate::algebra`（`algebra/read.rs` の [`Shape`]）。束・ブール代数は今までどおり `views/algebra.rs` が答え、ほかはここ
//! - 法則は 1 つずつ調べて 1 行ずつ書く（[`Found`]）。有限の台は全部の組、式の計算で決まるものはそう書き、どちらでもなければ
//!   「反例を探した（n 組）」とだけ言う。演算が台の外に出る組・値の決まらない組は「閉じていない」と言い、法則の反例にはしない
//! - 短い書き方（$e_G$・$\operatorname{ord}_G(a)$・$a\star_GH$・$B_X(c,r)$）は [`short`]。隠れたふつうの定義に直すので、定義の行で
//!   書いたものと同じ道で計算する
//! - 図は [`draw`]（有限の台）と [`portrait`]（数直線の上の演算）。⚙ の値: `draw`（`table`・`plus`・`times`・`graph`・`order`・`line`・`none`）・`gens`（生成元。「1, 3」）
//! - 「群である」などの名前は、文の中では使えない。$\operatorname{Gr}(G):\Leftrightarrow\dots$ の定義の行を書く（定義の棚）

use std::collections::BTreeMap;

use crate::algebra::eval::{listed_elements, open_table, Elem, Opened, NO_VALUE};
use crate::algebra::{hidden, plane, Carrier, Form, OpDef, Role, Shape, Source};
use crate::eval::Params;
use crate::expand::{mark_def_line, pretty_name};
use crate::scene::{Act, Action, Scene};
use crate::views::{split_args, written, Row};

pub(crate) mod axiom_rows;
pub(crate) mod clauses;
pub(crate) mod draw;
pub(crate) mod laws;
pub(crate) mod maps;
pub(crate) mod matrices;
pub(crate) mod models;
pub(crate) mod named;
pub(crate) mod portrait;
pub(crate) mod powers;
pub(crate) mod relations;
pub(crate) mod rewriting;
pub(crate) mod short;
pub(crate) mod solved;
pub(crate) mod spaces;
pub(crate) mod theory;
pub(crate) mod transfer;

use laws::Found;

/// 台の元の成分の数（分からなければ 1）
pub(crate) fn dims(c: &Carrier) -> usize {
    if let Some(d) = plane(&c.text) {
        return d;
    }
    match &c.form {
        Form::Listed(v) => v.first().and_then(|e| inner(e)).map_or(1, |v| v.len()),
        Form::Set { tuples: true } => match c.text.rsplit_once("^(") {
            Some((_, k)) if !c.text.contains('×') => k.trim_end_matches(')').trim().parse().unwrap_or(1),
            _ if c.text.contains('×') => c.text.matches('×').count() + 1,
            // {(x,y) | …}
            _ => c.text.split_once('∣').and_then(|(h, _)| inner(h.trim_start_matches('⦃'))).map_or(1, |v| v.len()),
        },
        _ => 1,
    }
}

/// 丸括弧の組 `(a,b)` の成分（組でなければ None）
pub(crate) fn inner(t: &str) -> Option<Vec<String>> {
    let t = t.trim().strip_prefix('(')?.strip_suffix(')')?;
    split_args(t).filter(|v| v.len() > 1).map(|v| v.into_iter().map(|a| a.text).collect())
}

/// 隠れた関数の引数の文字（成分ごと）
const LETTERS: [&str; 8] = ["x", "y", "z", "w", "p", "q", "u", "v"];

/// 引数の成分の文字を、引数ごとに分けて
pub(crate) fn letters(dims: &[usize]) -> Option<Vec<Vec<String>>> {
    let mut all = LETTERS.iter().map(|c| c.to_string());
    let out: Vec<Vec<String>> = dims.iter().map(|d| all.by_ref().take(*d).collect()).collect();
    out.iter().zip(dims).all(|(v, d)| v.len() == *d).then_some(out)
}

/// 成分の並びを、関数に渡す文に（1 つなら数、2 つ以上なら組）
pub(crate) fn packed(v: &[String]) -> String {
    if let [one] = v { one.clone() } else { format!("({})", v.join(",")) }
}

/// 演算でない組の、隠れた定義の行（距離 `{Xǀdist}(x,y,z,w)`・作用 `{Aǀact}(x,y)`）
pub(crate) fn definitions(k: &str, s: &Source, stars: &BTreeMap<char, String>) -> Result<Vec<String>, String> {
    let (tail, sizes) = match s.shape {
        Shape::Distance => ("dist", vec![s.carrier.as_ref().map_or(1, dims); 2]),
        Shape::Action => ("act", vec![s.carrier.as_ref().map_or(1, dims), s.other.as_ref().map_or(1, dims)]),
        _ => return Ok(Vec::new()),
    };
    let Some(op) = s.ops.get(&Role::And) else { return Ok(Vec::new()) };
    let vars = letters(&sizes).ok_or_else(|| format!("{k} の元の成分が多すぎます（1 つの組は 4 個までにしてください）"))?;
    let args: Vec<String> = vars.iter().map(|v| packed(v)).collect();
    let body = match op {
        OpDef::Name(f) => format!("{}({})", written(f), args.join(",")),
        OpDef::Sign(c) => match stars.get(c) {
            Some(f) => format!("{f}({})", vars.concat().join(",")),
            None if vars.iter().all(|v| v.len() == 1) && "+-*×".contains(*c) => format!("x{}y", if *c == '×' { '*' } else { *c }),
            None => return Err(format!("{k} の {c} が決まっていません（x {c} y = … の行を書いてください）")),
        },
        OpDef::Rule(ps, body) => {
            let (mut names, mut put) = (Vec::new(), Vec::new());
            for (p, v) in ps.iter().zip(&vars) {
                if p.len() == v.len() {
                    names.extend(p.iter().cloned());
                    put.extend(v.iter().cloned());
                } else if let [p] = p.as_slice() {
                    // 1 文字 p で受けた組: 成分 p_1・p_2 と、p そのもの
                    names.extend((1..=v.len()).map(|j| format!("{p}{j}")).chain([p.clone()]));
                    put.extend(v.iter().cloned().chain([packed(v)]));
                } else {
                    return Err(format!("{k} の式の引数の形が、元の形と違います"));
                }
            }
            crate::algebra::substitute(body, &names.iter().collect::<Vec<_>>(), &put).ok_or_else(|| format!("{k} の式 {body} を読めません"))?
        }
        _ => return Err(format!("{k} の 2 つ目の成分を、2 つの元から数を決める式として読めません")),
    };
    let body = s.divisor.as_ref().map_or(body.clone(), |n| format!("mod({body},{n})"));
    Ok(vec![format!("{}({})={body}", hidden(k, tail), vars.concat().join(","))])
}

/// 演算の組が、和と積の組（環の法則で調べる）か: 書き方で分かるか、1 つ目の演算が群
fn is_ring(s: &Source, o: &Opened) -> bool {
    let two = s.ops.len() == 2 && s.ops.contains_key(&Role::Or) && s.designated.is_none();
    s.shape == Shape::Two || two && o.n > 1 && laws::is_group(o, 0)
}

/// 構造の行（束・ブール代数の行なら None）
pub(crate) fn scene(row: &Row, k: &str) -> Result<Option<Scene>, String> {
    let source = crate::algebra::world().source(k)?;
    let s = &*source;
    // 行列を条件で書いた集合は、数の集合と取り違えない
    if let Some(c) = s.carrier.as_ref().filter(|c| !matches!(c.form, Form::Listed(_)) && matrices::size(&c.text).is_none()) {
        if c.text.contains('⟦') || crate::algebra::world().value(&c.text).is_some_and(|v| v.contains('⟦')) {
            return Err("行列を条件で書いた集合の台は、まだ調べられません（行列を書き並べるか、M_2(ℝ)・GL_2(ℝ) と書いてください）".into());
        }
    }
    // ⚙「図」の「描かない」: 法則の答えだけ
    let quiet = Row { draw: row.draw && row.settings.text("draw") != Some("none"), ..*row };
    let row = if s.shape == Shape::Algebra { row } else { &quiet };
    let shown = crate::generic::shown(k);
    let name = if k == crate::algebra::NAMELESS { nameless_text(s) } else { pretty_name(shown) };
    let mut made = match s.shape {
        Shape::Algebra => {
            if s.ops.len() != 2 || !s.ops.contains_key(&Role::Or) {
                return Ok(None);
            }
            match open_table(k, row.params) {
                Ok(Some(o)) if is_ring(s, &o) => ring(&quiet, k, s, &name, o)?,
                _ => return Ok(None),
            }
        }
        Shape::One | Shape::Two => match open_table(k, row.params)? {
            None => Scene::new(format!("構造 {name}（演算の表を作っている途中）")),
            Some(o) if o.n == 0 && s.carrier.as_ref().is_some_and(|c| matches!(c.form, Form::Listed(_))) => return Err(format!("{name} の台に元がありません")),
            Some(o) if o.n == 0 => endless(row, k, s, &name)?,
            Some(o) if s.shape == Shape::One => single(row, k, s, &name, o)?,
            Some(o) => ring(row, k, s, &name, o)?,
        },
        Shape::Distance => spaces::distance(row, k, s, &name)?,
        Shape::Family => spaces::family(row, k, s, &name)?,
        Shape::Relation => relations::relation(row, k, s, &name)?,
        Shape::Action => maps::action(row, k, s, &name)?,
        Shape::Linear => crate::space::custom::scene(s, &name, row.params)?,
    };
    if k != crate::algebra::NAMELESS {
        mark_def_line(shown, None);
    }
    crate::algebra::note_algebra(k);
    // 自分で決めた演算の内部の記号（文書 43）を、書いた形に
    let written = |t: &mut String| *t = crate::operations::shown(t);
    written(&mut made.kind);
    made.notes.iter_mut().for_each(written);
    made.labels.iter_mut().for_each(|l| written(&mut l.text));
    made.actions.iter_mut().for_each(|a| written(&mut a.label));
    Ok(Some(made))
}

/// 法則の答えを、1 つ 1 行で書く
pub(crate) fn tell(s: &mut Scene, found: &[Found]) {
    for f in found {
        s.note(f.text());
    }
}

fn holds(found: &[Found], names: &[&str]) -> bool {
    names.iter().all(|n| found.iter().any(|f| f.name == *n && f.out.holds()))
}

/// 名前の無い行の、見せる名前 (ℝ, ⋆)
pub(crate) fn nameless_text(s: &Source) -> String {
    let set = s.carrier.as_ref().map_or(String::new(), |c| solved::set_shown(&c.text));
    let named = |r: Role| match s.ops.get(&r) {
        Some(crate::algebra::OpDef::Name(n)) => Some(crate::expand::screen_name(n)),
        _ => None,
    };
    let second = || match s.ops.get(&Role::Or) {
        Some(OpDef::Sign(c)) if *c != '*' => *c,
        _ => '·',
    };
    let sign = |r: Role| named(r).or_else(|| s.ops.get(&r).map(|_| crate::operations::shown(&if r == Role::And { crate::algebra::eval::single_sign(s) } else { second() }.to_string())));
    format!("({})", [Some(set), sign(Role::And), sign(Role::Or)].into_iter().flatten().collect::<Vec<_>>().join(", "))
}

/// 成り立つ法則で決まる名前（群になるときだけ。まだ決まらない法則があれば「構造」）
fn group_name(found: &[Found]) -> &'static str {
    match (holds(found, &["閉じている", "結合", "単位元", "逆元"]), holds(found, &["交換"])) {
        (true, true) => "可換群",
        (true, false) => "群",
        _ => "構造",
    }
}

fn ring_name(found: &[Found]) -> &'static str {
    match (holds(found, laws::RING), holds(found, &["積の交換"]), holds(found, &["0 以外の逆元"])) {
        (true, true, true) => "体",
        (true, true, false) => "可換環",
        (true, false, _) => "環",
        _ => "構造",
    }
}

/// 演算 1 つの構造（有限）
fn single(row: &Row, k: &str, s: &Source, name: &str, o: Opened) -> Result<Scene, String> {
    let sign = crate::algebra::eval::single_sign(s);
    let given = given(k, "単位元", &s.zero, &o, row.params)?;
    let found = laws::operation(&o, 0, sign, "", given);
    let what = group_name(&found);
    let mut out = Scene::new(format!("{what} {name}（元 {} 個）", o.n));
    tell(&mut out, &found);
    // 書いたままの ℤ/nℤ には、言うことが無い
    if what != "構造" && s.modulus.is_none() {
        named::note(&o).into_iter().for_each(|n| out.note(n));
    }
    if s.unclear {
        out.note(format!("台は 2 つの数の集合 {{{}}} と読みました。開区間なら、{} の代わりに区間をそのまま書いてください", (0..o.n as u32).map(|a| o.a.text(a)).collect::<Vec<_>>().join(", "), s.carrier.as_ref().map_or("名前", |c| c.text.as_str())));
    }
    if row.draw {
        draw::operations(row, &mut out, &o, &[sign], &found);
    }
    Ok(out)
}

/// 書いた元の番号
fn given(k: &str, what: &str, text: &Option<String>, o: &Opened, params: &Params) -> Result<Option<u32>, String> {
    let Some(t) = text else { return Ok(None) };
    match o.a.element(t, params).filter(|e| (*e as usize) < o.n) {
        Some(e) => Ok(Some(e)),
        None => Err(format!("{k} の {what} に当たる {t} が、台の元ではありません")),
    }
}

/// 和と積の構造（有限）
fn ring(row: &Row, k: &str, s: &Source, name: &str, o: Opened) -> Result<Scene, String> {
    let sign = |role, usual| match s.ops.get(&role) {
        Some(OpDef::Sign('*')) => '·',
        Some(OpDef::Sign(c)) => *c,
        _ => usual,
    };
    let signs = [sign(Role::And, '+'), sign(Role::Or, '·')];
    let zero = given(k, "0", &s.zero, &o, row.params)?;
    let one = given(k, "1", &s.one, &o, row.params)?;
    let found = laws::ring(&o, signs, zero, one);
    let what = ring_name(&found);
    let mut out = Scene::new(format!("{what} {name}（元 {} 個、演算 2 つ）", o.n));
    tell(&mut out, &found);
    if row.draw {
        draw::operations(row, &mut out, &o, &signs, &found);
    }
    Ok(out)
}

/// 台が無限の、演算の構造
fn endless(row: &Row, k: &str, s: &Source, name: &str) -> Result<Scene, String> {
    let (found, notes) = laws::endless(k, s, row.params);
    let what = if s.shape == Shape::Two { ring_name(&found) } else { group_name(&found) };
    let mut out = Scene::new(format!("{what} {name}（元は無限個）"));
    tell(&mut out, &found);
    notes.iter().for_each(|n| out.note(n));
    if found.iter().all(|f| f.out.holds()) {
        out.note("どの法則も、式の計算ですべての元について確かめられました");
    }
    if row.draw && s.shape == Shape::One {
        portrait::draw(row, &mut out, k, s, &found);
    }
    Ok(out)
}

/// 式を足すボタン
pub(crate) fn button(label: &str, rows: &[String]) -> Action {
    Action { label: label.into(), what: Act::AddRows(rows.to_vec()) }
}

/// 値の決まらない組も書ける、元の文
pub(crate) fn text(o: &Opened, v: u32) -> String {
    if v == NO_VALUE { "なし".into() } else { o.a.text(v) }
}

/// 台の元の並び
pub(crate) fn elements(k: &str, c: &Carrier, params: &Params) -> Result<(Vec<Elem>, Vec<String>), String> {
    let (elems, atoms) = listed_elements(k, c, params)?;
    if elems.is_empty() {
        return Err(format!("{} の台に元がありません", pretty_name(crate::generic::shown(k))));
    }
    Ok((elems, atoms))
}
