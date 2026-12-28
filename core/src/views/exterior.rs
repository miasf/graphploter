//! 外積代数の行（文書 40 の EA1・EA2）の答えと絵。行の答えは `crate::exterior` が決めたもの（[`crate::exterior::shown`]）で、ここは
//! 文字の入った係数の簡約（$\sqrt2$・$\sin t$ のある式）と、描くことだけをする。
//!
//! 絵（文書 40 の EA5）。どれを描くかは ⚙「見せ方」（鍵 [`SHOW`]）で選ぶ: [`plane`] 平行四辺形と、差を間隔で割る図・[`space`] 3 枚の壁への影と、
//! 体積の高さ・[`tables`] 展開の升・6 項・小行列式の升・[`cards`] 4 次元からの影のカード・[`world`] 4 次元からの形そのものと、成分の棒。成分・係数・書き戻す先は [`crate::exterior::picture`] が決めたもの。
//!
//! 平行四辺形と平行六面体の動き（`views/unfold.rs`）: 平面の 2 本のベクトルの外積 $u\wedge v$・$T(e_1)\wedge T(e_2)$・$(\Lambda^2T)(e_1\wedge e_2)$ は、2 本の張る平行四辺形。▶ で
//! 4 枚に分け、同じものがつぶれ、裏返った 1 枚と差し引いて 1 枚にまとまる。空間の 3 本は平行六面体で、▶ で 6 つの項を 1 つずつ足す。
//! 符号は、色と、回る矢印と、札の ± の 3 つで見せる

use super::{Row, Shaped, CONTEXT};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::exterior::picture::{self, Arm, Block, Picture};
use crate::exterior::{Arrows, Shown};
use crate::limit::number_text;
use crate::scene::{Act, Action, Arrow, InputPoint, Knob, Label, Role, Scene};

mod board;
mod cards;
mod plane;
mod space;
mod tables;
mod world;

use board::{Board, V};

/// 係数の簡約（0 になった項は外す）
struct Simple {
    kind: String,
    latex: String,
}

/// 係数の文の、決めていない文字（接平面 $r_a\wedge r_b$ の a・b。動く文字のまま計算する）
fn letters(text: &str, params: &Params) -> Vec<String> {
    crate::generic::Scan::new(text).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| !params.contains_key(n)).collect()
}

fn simplified(s: &Shown, params: &Params) -> Result<Simple, String> {
    let (mut plain, mut latex) = (Vec::new(), Vec::new());
    for p in &s.parts {
        let (t, a) = vanish::term_with(&p.coef, params, &letters(&p.coef, params)).map_err(|e| format!("係数 {} を式のまま計算できません（{e}）", p.coef))?;
        let t = vanish::simple(&t, &a);
        if t.is_zero() {
            continue;
        }
        let sum = matches!(t, Term::Add(_));
        let shown = to_latex(&t, &Style { decimal: false, input: false });
        plain.push((p.plain.clone(), crate::exact::plain::text(&t).unwrap_or_else(|| super::forms::words(&shown)), sum));
        latex.push((p.latex.clone(), shown, sum));
    }
    Ok(Simple { kind: crate::exterior::joined_plain(plain), latex: crate::exterior::joined_latex(latex) })
}

/// 式のままの塊のある等式の真偽
fn judged(s: &Shown, params: &Params) -> String {
    let (mut unknown, mut now) = (false, false);
    for (at, text) in &s.judge {
        let Ok((t, a)) = vanish::term_with(text, params, &letters(text, params)) else {
            unknown = true;
            continue;
        };
        match vanish::decide(&t, &a, &[], params) {
            Zero::Always(by) => now |= by,
            Zero::Never(p, v) => {
                let place = if p.is_empty() { String::new() } else { format!("{} で、", vanish::point_text(&p)) };
                return format!("成り立たない（偽）。{place}{at}の差（左 − 右）が {}", crate::critical::num_text(v));
            }
            Zero::Unknown => unknown = true,
        }
    }
    if unknown {
        "真か偽か、この方法では決められません".into()
    } else if now {
        "成り立つ（真）。スライダーの今の値で、係数の差が全部 0".into()
    } else {
        "成り立つ（真）".into()
    }
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::exterior::shown(row.source) else { return Ok(Shaped::No) };
    crate::exterior::mark(&s.uses);
    // 決めていない文字のスライダーができたら、計算し直す
    crate::expand::note_params(&s.add);
    let mut kind = s.kind.clone();
    if !s.judge.is_empty() {
        kind = judged(&s, row.params);
    } else if !s.parts.is_empty() {
        kind = format!("{} {}", s.kind, simplified(&s, row.params)?.kind);
    }
    if let Some(n) = &s.name {
        crate::expand::mark_def_line(n, Some(format!("{} の定義。{kind}", crate::expand::screen_name(n))));
        kind = format!("{} の定義。{kind}", crate::expand::screen_name(n));
    }
    if let Some(n) = &s.part_of {
        crate::expand::mark_def_line(n, None);
    }
    crate::expand::set_kind(kind.clone());
    let mut out = Scene::new(kind);
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if !s.add.is_empty() {
        let names = s.add.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
        out.actions.push(Action { label: format!("{names} のスライダーを足す"), what: Act::AddRows(s.add.iter().map(|n| format!("{}=1", crate::axioms::latex_name(n))).collect()) });
    }
    if let Some(t) = s.picture.as_ref() {
        draw(row, t, &mut out);
    }
    if let Some(a) = s.arrows.as_ref().filter(|_| row.draw) {
        arrow(row, a, s.name.as_deref(), !s.uses.iter().all(|n| !row.params.contains_key(n)), &mut out);
    }
    Ok(Shaped::Scene(out))
}

/// 原点からの矢印。名前があれば名前の字を、無ければ先の成分の札を付ける。今の成分は式の下にも（いつも 1 行）
fn arrow(row: &Row, a: &Arrows, name: Option<&str>, moves: bool, out: &mut Scene) {
    let Some(v) = a.items.iter().map(|t| crate::equation::eval_constant_with(t, row.params).ok().map(|x| x.0)).collect::<Option<Vec<f64>>>() else { return };
    let part = |j: usize| v.get(j).copied().unwrap_or(0.0);
    let tip = row.place(&[part(0), part(1), part(2)]);
    out.arrows.push(Arrow { from: row.place(&[0.0; 3]), to: tip, role: Role::Main, tone: 0, tag: name.map(crate::expand::screen_name).unwrap_or_default() });
    let text = format!("({})", v.iter().map(|x| number_text((x * 1e3).round() / 1e3)).collect::<Vec<_>>().join(", "));
    if moves {
        out.note(format!("今の値では {text}"));
    }
    if name.is_none() {
        out.labels.push(Label { at: tip, text, role: Role::Main });
    }
}

/// 右下の式
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let s = crate::exterior::shown(source)?;
    let latex = if s.parts.is_empty() { s.latex.clone() } else { simplified(&s, params).ok().map(|x| x.latex) };
    let Some(latex) = latex else { return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into()))) };
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec![if s.clifford { "クリフォード代数: v² = g(v,v) と、uv + vu = 2g(u,v)" } else { "外積代数: v∧v = 0 と、入れ替えの符号" }];
    Some(rep)
}

/// 見せ方の設定の鍵
const SHOW: &str = "extpic";
/// ⚙ に出す見せ方の並び（1 つ目が既定）を渡す鍵
const CHOICES: &str = "extpics";
const NONE: &str = "none";
/// 4 次元から上の形を、空間の中に描く見せ方
const WORLD: &str = "world";
/// たたいて選んだ升・影の番号の鍵
const PICK: &str = "extpick";

/// 図に出す値の字
struct Look {
    value: String,
}

/// 番号の組の字 $e_1\wedge e_3$
fn name_of(key: &[usize]) -> String {
    picture::plain_basis(key)
}

/// 矢印の先（空間の 3 つの座標まで）
fn vector(a: &Arm) -> V {
    [0, 1, 2].map(|k| a.parts.get(k).map_or(0.0, |p| p.value))
}

/// 矢先のつかめる点
fn grab(board: &Board, b: &Block, k: usize) -> Option<InputPoint> {
    let axis = |m: usize| (m < b.n && !(m == 2 && board.row.flat)).then_some((m, 1.0));
    board::hold(board, &b.arms[k], vector(&b.arms[k]), [axis(0), axis(1), axis(2)])
}

/// もとの面積の字（$\sqrt{46}$。正確でなければ数値）
fn area_text(board: &Board, b: &Block) -> String {
    let now = b.coefs.iter().map(|c| c.1.value.powi(2)).sum::<f64>().sqrt();
    let exact = |square: &str| {
        let (t, a) = vanish::term(&format!("sqrt({square})"), board.row.params).ok()?;
        let t = vanish::simple(&t, &a);
        // 文字の残る式・今の値と合わない式は使わない
        let near = b.square.is_empty().then(|| crate::exact::ball::value(&t, 64).ok().map(|v| v.to_f64().0));
        near.is_none_or(|v| v.is_some_and(|v| (v - now).abs() <= 1e-9 * now.max(1.0))).then(|| crate::exact::plain::text(&t)).flatten().filter(|t| t.chars().count() <= 14)
    };
    if b.square.is_empty() {
        // 式のままの塊（cos b）のある係数。回した矢印のように、2 乗の和が文字によらなければ正確に書ける
        exact(&b.coefs.iter().map(|c| format!("({})^(2)", c.1.engine)).collect::<Vec<_>>().join("+"))
    } else {
        exact(&b.square)
    }.unwrap_or_else(|| format!("約 {}", board::number(now)))
}

/// 式のままの塊（$\cos t$）のある数を、今の値の数値にする。計算できない数があれば None
fn settled(row: &Row, b: &Block) -> Option<Block> {
    let mut b = b.clone();
    let coefs = b.coefs.iter_mut().map(|c| &mut c.1);
    for n in b.arms.iter_mut().flat_map(|a| &mut a.parts).chain(coefs).filter(|n| n.value.is_nan()) {
        n.value = row.number(&n.engine, "成分").ok()?;
        n.text = board::number(n.value);
    }
    Some(b)
}

/// 見せ方を選べるようにして、選んだ図を描く。描いたら真
fn draw(row: &Row, p: &Picture, out: &mut Scene) -> bool {
    let board = Board { row };
    let wanted = row.settings.text(SHOW);
    let choose = |choices: &[&'static str], out: &mut Scene| -> &'static str {
        out.knobs.push(Knob { key: CHOICES, name: choices.join(","), value: 0.0, slider: None });
        choices.iter().copied().find(|c| Some(*c) == wanted).unwrap_or(choices[0])
    };
    let b = match p {
        Picture::Minors(x) => {
            let show = choose(&["minors", NONE], out) != NONE && row.draw;
            if show {
                tables::minors(&board, x, out);
            }
            return show;
        }
        Picture::Block(b) => b,
    };
    let Some(b) = settled(row, b) else { return false };
    let Some((key, top)) = b.coefs.first() else { return false };
    let number = |x: f64| number_text((x * 1e4).round() / 1e4);
    // 符号は、色だけでなく字でも
    let value = match (top.value * 1e4).round() {
        v if v == 0.0 => "0（1 次従属）".into(),
        v if v > 0.0 => format!("+{} {}", number(top.value), name_of(key)),
        _ => format!("{} {}", number(top.value), name_of(key)),
    };
    let look = Look { value };
    let ratio = plane::ratio(&board, &b);
    let whole = if b.n == 2 { "area" } else { "shadows" };
    let choices: &[&'static str] = match (b.n, b.k) {
        (2 | 3, 2) if ratio.is_some() => &["quotient", whole, "table", NONE],
        (2 | 3, 2) if b.written => &[whole, "table", NONE],
        // 因子を書いていない空間の元: 係数から戻した 1 組の図（0 なら、張る面が無い）
        (2 | 3, 2) if b.arms.len() == 2 => &[whole, NONE],
        (2 | 3, 2) => &[NONE],
        (3, _) => &["solid", "terms", NONE],
        (_, 3) => &["solids", WORLD, NONE],
        _ if b.written => &["cards", WORLD, "table", NONE],
        _ => &["cards", WORLD, NONE],
    };
    let show = choose(choices, out);
    if choices.contains(&WORLD) {
        // 行の下の 1 つのボタンで、カードと行き来する
        let (label, to) = if show == WORLD { ("影のカードに戻す", choices[0]) } else { ("形と影を、空間の中に描く", WORLD) };
        out.actions.push(Action { label: label.into(), what: Act::Set(SHOW.into(), to.into()) });
    }
    if !row.draw {
        return false;
    }
    match (show, &ratio) {
        ("quotient", Some(x)) => plane::quotient(&board, &b, x, out),
        ("area", _) => plane::area(&board, &b, &look, out),
        ("shadows", _) => space::shadows(&board, &b, out),
        ("solid", _) => space::solid(&board, &b, &look, out),
        ("table", _) => tables::table(&board, &b, &look, out),
        ("terms", _) => tables::terms(&board, &b, &look, out),
        ("cards", _) => cards::draw(&board, &b, out),
        ("solids", _) => cards::solids(&board, &b, out),
        (WORLD, _) => world::draw(&board, &b, out),
        _ => return false,
    }
    true
}

/// 数・3 成分の値になる行（$u\wedge v$・$W=u\wedge v$）に重ねる図を置く（`equation.rs` が、値の行を描いた後に呼ぶ）
pub(crate) fn lay(source: &str, params: &Params, space: &crate::equation::Space) {
    let Some(p) = crate::exterior::pictured(source) else { return };
    let context = CONTEXT.with(|c| c.borrow().as_ref().filter(|c| c.over.is_none()).map(|c| (c.view, c.flat, c.coarse, c.draw, c.settings.clone())));
    let Some((view, flat, coarse, on, settings)) = context else { return };
    let row = Row { source: source.trim(), params, space, view, flat, coarse, draw: on, settings: &settings };
    let mut out = Scene::default();
    // 平面の値は図の札と行に出るので、高さが値の平面は描かない（図を消せば、今までどおり描く）
    out.value_only = draw(&row, &p, &mut out);
    if out.check().is_ok() {
        CONTEXT.with(|c| {
            if let Some(c) = c.borrow_mut().as_mut() {
                c.over = Some(Scene { feature: "exterior", ..out });
            }
        });
    }
}

/// ▶ の段ごとの式: $(3e_1+e_2)\wedge(e_1+2e_2)$ を分けて、同じものを消し、並べ直して、まとめる
fn words(u: [f64; 2], v: [f64; 2], value: f64) -> Vec<String> {
    let number = |x: f64| number_text((x * 1e4).round() / 1e4);
    let sum = |terms: &[(&str, f64)]| crate::exterior::joined_plain(terms.iter().map(|(b, c)| (b.to_string(), number(*c), false)).collect());
    let (p, q) = (sum(&[("e₁", u[0]), ("e₂", u[1])]), sum(&[("e₁", v[0]), ("e₂", v[1])]));
    let (same1, up, down, same2) = (u[0] * v[0], u[0] * v[1], u[1] * v[0], u[1] * v[1]);
    let right = format!("∧({q})");
    vec![
        format!("({p})∧({q})"),
        format!("左を分ける: {}", sum(&[(&format!("e₁{right}"), u[0]), (&format!("e₂{right}"), u[1])])),
        format!("右も分ける: {}", sum(&[("e₁∧e₁", same1), ("e₁∧e₂", up), ("e₂∧e₁", down), ("e₂∧e₂", same2)])),
        format!("e₁∧e₁ = e₂∧e₂ = 0（つぶれる）: {}", sum(&[("e₁∧e₂", up), ("e₂∧e₁", down)])),
        format!("e₂∧e₁ = −e₁∧e₂（裏返る）: {}", sum(&[("e₁∧e₂", up), ("e₁∧e₂", -down)])),
        format!("まとめる: ({} − {}) e₁∧e₂", number(up), if down < 0.0 { format!("({})", number(down)) } else { number(down) }),
        match (value * 1e4).round() {
            x if x == 0.0 => "0（1 次従属なので、つぶれる）".into(),
            x if x > 0.0 => format!("{}（もとの正方形の {} 倍、向きは同じ）", sum(&[("e₁∧e₂", value)]), number(value)),
            _ => format!("{}（もとの正方形の {} 倍、向きは逆）", sum(&[("e₁∧e₂", value)]), number(-value)),
        },
    ]
}
