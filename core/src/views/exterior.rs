//! 外積代数の行（文書 40 の EA1・EA2）の答えと絵。行の答えは `crate::exterior` が決めたもの（[`crate::exterior::shown`]）で、ここは
//! 文字の入った係数の簡約（$\sqrt2$・$\sin t$ のある式）と、描くことだけをする。
//!
//! 絵（部品は `views/unfold.rs`）: 平面の 2 本のベクトルの外積 $u\wedge v$・$T(e_1)\wedge T(e_2)$・$(\Lambda^2T)(e_1\wedge e_2)$ は、2 本の張る平行四辺形。▶ で
//! 4 枚に分け、同じものがつぶれ、裏返った 1 枚と差し引いて 1 枚にまとまる。空間の 3 本は平行六面体で、▶ で 6 つの項を 1 つずつ足す。
//! 符号は、色と、回る矢印と、札の ± の 3 つで見せる

use super::unfold::{self, Look, Solid};
use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::exterior::{Arrows, Block, Shown};
use crate::limit::number_text;
use crate::scene::{Act, Action, Arrow, InputPoint, Label, Role, Scene, Write};

/// 係数の簡約（0 になった項は外す）
struct Simple {
    kind: String,
    latex: String,
}

fn simplified(s: &Shown, params: &Params) -> Result<Simple, String> {
    let (mut plain, mut latex) = (Vec::new(), Vec::new());
    for p in &s.parts {
        let (t, a) = vanish::term(&p.coef, params).map_err(|e| format!("係数 {} を式のまま計算できません（{e}）", p.coef))?;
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
        let Ok((t, a)) = vanish::term(text, params) else {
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
    if let Some(t) = s.picture.as_ref().filter(|_| row.draw) {
        block(row, t, &mut out);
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

/// 向きつきの平行四辺形（2 次）・平行六面体（3 次）
fn block(row: &Row, b: &Block, out: &mut Scene) {
    let hold = |k: usize| -> InputPoint {
        let c = &b.columns[k];
        let part = |j: usize| c.get(j).copied().unwrap_or(0.0);
        let write = [0, 1, 2].map(|j| b.sliders[k].get(j).cloned().flatten().map_or(Write::None, Write::Param));
        InputPoint { at: row.place(&[part(0), part(1), part(2)]), write, within: None }
    };
    let handles: Vec<InputPoint> = (0..b.columns.len()).map(hold).filter(|h| h.write.iter().any(|w| *w != Write::None)).collect();
    let n = b.columns.len();
    let number = |x: f64| number_text((x * 1e4).round() / 1e4);
    let top = if n == 2 { "e₁∧e₂" } else { "e₁∧e₂∧e₃" };
    // 符号は、色だけでなく字でも
    let value = match (b.value * 1e4).round() {
        v if v == 0.0 => "0（1 次従属）".into(),
        v if v > 0.0 => format!("+{} {top}", number(b.value)),
        _ => format!("{} {top}", number(b.value)),
    };
    if n == 2 {
        let v = |k: usize| [b.columns[k][0], b.columns[k][1]];
        let words = words(v(0), v(1), b.value);
        unfold::area(row, v(0), v(1), Look { words, names: [b.names[0].clone(), b.names[1].clone()], value, handles, merge: true }, out);
    } else {
        let v = |k: usize| [b.columns[k][0], b.columns[k][1], b.columns[k][2]];
        unfold::volume(row, Solid { columns: [v(0), v(1), v(2)], names: [b.names[0].clone(), b.names[1].clone(), b.names[2].clone()], value, handles }, out);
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
