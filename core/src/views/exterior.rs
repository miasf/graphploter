//! 外積代数の行（文書 40 の EA1・EA2）の答えと絵。行の答えは `crate::exterior` が決めたもの（[`crate::exterior::shown`]）で、ここは
//! 文字の入った係数の簡約（$\sqrt2$・$\sin t$ のある式）と、描くことだけをする。
//!
//! 絵: 平面の 2 本のベクトルの外積 $u\wedge v$・$(\Lambda^2T)(e_1\wedge e_2)$ は、2 本の張る平行四辺形。符号は、色と、$u$ から $v$ へ回る矢印と、札の数の 3 つで見せる

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::exterior::{Shown, Tile};
use crate::scene::{Act, Action, Arrow, Label, Layer, Role, Scene, P3};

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
    crate::expand::set_kind(kind.clone());
    let mut out = Scene::new(kind);
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if !s.add.is_empty() {
        let names = s.add.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
        out.actions.push(Action { label: format!("{names} のスライダーを足す"), what: Act::AddRows(s.add.iter().map(|n| format!("{}=1", crate::axioms::latex_name(n))).collect()) });
    }
    if let Some(t) = s.picture.as_ref().filter(|_| row.draw) {
        tile(row, t, &mut out);
    }
    Ok(Shaped::Scene(out))
}

/// 右下の式
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let s = crate::exterior::shown(source)?;
    let latex = if s.parts.is_empty() { s.latex.clone() } else { simplified(&s, params).ok().map(|x| x.latex) };
    let Some(latex) = latex else { return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into()))) };
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec!["外積代数: v∧v = 0 と、入れ替えの符号"];
    Some(rep)
}

/// 向きつきの平行四辺形
fn tile(row: &Row, t: &Tile, out: &mut Scene) {
    let (u, v) = (t.u, t.v);
    let at = |p: [f64; 2]| -> P3 { row.place(&[p[0], p[1], 0.0]) };
    let o = [0.0, 0.0];
    let sum = [u[0] + v[0], u[1] + v[1]];
    let area = u[0] * v[1] - u[1] * v[0];
    let (role, name) = if area >= 0.0 { (Role::Main, "正の向き（u から v へ左回り）") } else { (Role::Warn, "負の向き（u から v へ右回り）") };
    // 向きの両方の層をいつも置く（符号が変わっても、⚙ の層の並びが変わらない）
    for (r, n) in [(Role::Main, "正の向き（u から v へ左回り）"), (Role::Warn, "負の向き（u から v へ右回り）")] {
        let c = if r == role { [o, u, sum, o, sum, v] } else { [o; 6] };
        out.fill(Layer { role: r, points: c.into_iter().flat_map(at).collect(), ..Default::default() }.named(n));
    }
    let _ = name;
    out.line(Layer { role: Role::Aux, points: [u, sum, v].into_iter().flat_map(at).collect(), ..Default::default() }.named("平行四辺形の残りの辺"));
    for (p, tag) in [(u, &t.names[0]), (v, &t.names[1])] {
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: at(o), to: at(p), tag: tag.clone() });
    }
    // u から v へ回る矢印（つぶれていれば無し）
    let (a, b) = (u[1].atan2(u[0]), v[1].atan2(v[0]));
    let mut turn = b - a;
    while turn > std::f64::consts::PI {
        turn -= std::f64::consts::TAU;
    }
    while turn < -std::f64::consts::PI {
        turn += std::f64::consts::TAU;
    }
    let size = 0.35 * u[0].hypot(u[1]).min(v[0].hypot(v[1]));
    if area.abs() > 1e-9 {
        const N: usize = 24;
        let arc: Vec<[f64; 2]> = (0..=N).map(|k| a + turn * k as f64 / N as f64).map(|x| [size * x.cos(), size * x.sin()]).collect();
        out.line(Layer { role, points: arc[..N].iter().flat_map(|p| at(*p)).collect(), ..Default::default() }.named("回る向き"));
        out.arrows.push(Arrow { role, tone: 0, from: at(arc[N - 2]), to: at(arc[N]), tag: String::new() });
    }
    out.labels.push(Label { at: at([0.62 * sum[0], 0.62 * sum[1]]), text: format!("{} e₁∧e₂", t.value), role: Role::Result });
}
