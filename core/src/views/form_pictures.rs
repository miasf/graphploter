//! 微分形式の図（文書 39 の WF5）。値・係数・片は、形式の計算が返したもの（[`crate::forms::picture`]）だけを使い、ここは置き方と描き方だけを決める。
//!
//! - [`bundle`]: 1 次の形式を、点ごとの短い平行線の束で。つかんだ矢印が横切った本数が $\omega_p(v)$
//! - [`area`]: 2 次の形式に入れた 2 本の矢印の、向きつきの平行四辺形
//! - [`pull`]: 引き戻し $F^*\beta$ の、元の格子と写した格子
//! - [`edge`]: ストークスの等式（小さい四角の縁の打ち消しと、寄与の棒）・4 次元以上の箱の面のカード・鎖の片
//! - [`rings`]: 計量の、点ごとの長さ 1 の輪
//!
//! ⚙ の鍵: [`SHOW`]（見せ方）、`fp0`・`fp1`・`fp2`（つかむ点）、`fv0`〜・`fw0`〜（矢印の成分）、`fpn`（細かさ）。`fp` などは、描いたときに
//! 行に覚えさせる（表示範囲を動かしても、つかむ点が動かないように）。値の行では、つかんだ分を行の中の数かスライダーに書き戻す

mod area;
mod bundle;
mod edge;
mod pull;
mod rings;

use std::rc::Rc;

use super::{Row, Settings, CONTEXT};
use crate::equation::Space;
use crate::eval::{Params, Program};
use crate::exact::term::Term;
use crate::forms::picture::{Drawn, Hold, Slot};
use crate::forms::{Book, Coord, Form};
use crate::scene::{Arrow, InputPoint, Knob, Layer, Role, Scene, Write, P3};

/// 見せ方の設定の鍵
pub(super) const SHOW: &str = "formpic";
/// ⚙ に出す見せ方の並び（1 つ目が既定）を渡す鍵
const CHOICES: &str = "formpics";
pub(super) const NONE: &str = "none";

type V = [f64; 3];

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn by(a: V, k: f64) -> V {
    a.map(|x| k * x)
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 1・2・5 × 10ᵏ の、近い数
fn nice(v: f64) -> f64 {
    if !(v > 0.0 && v.is_finite()) {
        return 1.0;
    }
    let ten = 10f64.powf(v.log10().floor());
    let f = v / ten;
    ten * if f < 1.5 { 1.0 } else if f < 3.5 { 2.0 } else if f < 7.5 { 5.0 } else { 10.0 }
}

fn number(x: f64) -> String {
    crate::limit::number_text((x * 1e4).round() / 1e4)
}

/// 符号を字でも見せる（「+3」「−3」「0」）
fn signed(text: &str, value: f64) -> String {
    if value > 0.0 && !text.starts_with('+') { format!("+{text}") } else { text.to_string() }
}

fn signed_term(t: &Term, value: f64) -> String {
    let text = super::forms::value_words(t);
    signed(&if text.chars().count() > 14 { format!("約 {}", number(value)) } else { text }, value)
}

/// 描く板
struct Board<'a, 'b> {
    row: &'a Row<'b>,
}

impl Board<'_, '_> {
    fn at(&self, p: V) -> P3 {
        self.row.place(&p)
    }

    /// 表示範囲の横・縦の幅
    fn size(&self) -> [f64; 2] {
        [self.row.view[1] - self.row.view[0], self.row.view[3] - self.row.view[2]]
    }

    fn line(&self, role: Role, runs: &[Vec<V>]) -> Layer {
        let mut points = Vec::new();
        for r in runs {
            points.extend(r.iter().flat_map(|p| self.at(*p)));
            points.extend([f64::NAN; 3]);
        }
        Layer { role, points, ..Default::default() }
    }

    fn faces(&self, role: Role, corners: &[[V; 4]]) -> Layer {
        let points: Vec<P3> = corners.iter().flat_map(|c| [c[0], c[1], c[2], c[0], c[2], c[3]]).map(|p| self.at(p)).collect();
        Layer::new(role, &points)
    }

    fn arrow(&self, role: Role, from: V, to: V, tag: &str) -> Arrow {
        Arrow { role, tone: 0, from: self.at(from), to: self.at(to), tag: tag.into() }
    }

    /// 設定の数。無ければ `default` を行に覚えさせる
    fn kept(&self, out: &mut Scene, key: &str, default: f64) -> f64 {
        if self.row.settings.text(key).is_none() {
            out.keep.push((key.into(), format!("{default}")));
        }
        self.row.settings.number(key, default)
    }

    /// つかむ点と矢印の、設定に覚える値。初めは表示範囲の真ん中から 1 つずれた、きりのよい所
    /// （真ん中の原点では、係数が 0 の形式が多い）
    fn held(&self, out: &mut Scene, n: usize, vectors: usize) -> (Vec<Slot>, Vec<Vec<Slot>>) {
        let v = self.row.view;
        let [w, h] = self.size();
        let step = nice(w.min(h) / 16.0);
        let slot = |x: f64| Slot { value: x, write: None };
        let point = (0..n).map(|k| slot(self.kept(out, &format!("fp{k}"), (((v[2 * k] + v[2 * k + 1]) / 2.0 / step).round() + 1.0) * step))).collect();
        let first = [[1.0, 1.0, 0.0], [2.0, 0.0, 0.0]][vectors - 1];
        let shapes = [first, [1.0, 1.0, if n == 3 { 1.0 } else { 0.0 }]];
        let arrows = (0..vectors).map(|j| (0..n).map(|k| slot(self.kept(out, &format!("{}{k}", ["fv", "fw"][j]), step * shapes[j][k]))).collect()).collect();
        (point, arrows)
    }

    /// 点か矢先のつかめる所。`setting` は、書き戻す先の無い成分を覚える設定の鍵の頭（値の行では None）
    fn hold(&self, at: V, slots: &[Slot], setting: Option<&str>) -> Option<InputPoint> {
        let [w, h] = self.size();
        let mut write = [Write::None, Write::None, Write::None];
        for (k, s) in slots.iter().enumerate().take(if self.row.flat { 2 } else { 3 }) {
            let key = match (&s.write, setting) {
                (Some(Hold::Number(k)), _) => format!("number:{k}"),
                (Some(Hold::Slider(n)), _) => format!("param:{n}"),
                (None, Some(head)) => format!("{head}{k}"),
                (None, None) => continue,
            };
            let reach = 2.0 * w.max(h).max(s.value.abs());
            let mut slope = [0.0; 3];
            slope[k] = 1.0;
            write[k] = Write::Slide { key, value: s.value, slope, range: (-reach, reach), around: false };
        }
        write.iter().any(|w| *w != Write::None).then(|| InputPoint { at: self.at(at), write, within: None })
    }

    /// 横・縦の座標が x, y でないときの説明
    fn axes(&self, names: &[Coord], out: &mut Scene) {
        if names.iter().enumerate().any(|(k, c)| c.axis() != Some(k)) {
            let shown: Vec<String> = names.iter().zip(["横", "縦", "奥行き"]).map(|(c, a)| format!("{a}が {}", crate::expand::screen_name(&c.name()))).collect();
            out.note(format!("図は、{}", shown.join("、")));
        }
    }

    /// 点を回る矢印: `u` から `v` へ、小さいほうの角で
    fn turn(&self, out: &mut Scene, role: Role, base: V, u: V, v: V) {
        let (a, b) = (norm(u), norm(v));
        let flat = norm(cross(u, v)) < 1e-9 * a * b || a * b == 0.0;
        let e = by(u, 1.0 / a.max(1e-300));
        let f = sub(v, by(e, dot(e, v)));
        let f = by(f, 1.0 / norm(f).max(1e-300));
        let (angle, size) = if flat { (0.0, 0.0) } else { (dot(v, f).atan2(dot(v, e)), 0.35 * a.min(b)) };
        let path = |t: f64| if flat { base } else { add(base, by(add(by(e, (angle * t).cos()), by(f, (angle * t).sin())), size)) };
        self.whirl(out, role, path);
    }

    /// 道 `path`（0〜1）に沿う、先に矢じりの付いた線
    fn whirl(&self, out: &mut Scene, role: Role, path: impl Fn(f64) -> V) {
        const N: usize = 24;
        let arc: Vec<V> = (0..=N).map(|k| path(k as f64 / N as f64)).collect();
        out.line(self.line(role, &[arc[..N].to_vec()]));
        out.arrows.push(self.arrow(role, arc[N - 2], arc[N], ""));
    }
}

fn vector(slots: &[Slot]) -> V {
    let mut v = [0.0; 3];
    slots.iter().zip(&mut v).for_each(|(s, x)| *x = s.value);
    v
}

/// 形式の係数を計算する命令。`names` の順の成分の組 `keys` ごと（無い項は None）
fn programs(row: &Row, form: &Form, names: &[Coord], keys: &[Vec<Coord>]) -> Result<Vec<Option<Program>>, String> {
    let vars: Vec<String> = names.iter().map(Coord::name).collect();
    let vars: Vec<&str> = vars.iter().map(String::as_str).collect();
    keys.iter().map(|k| form.terms.get(k).map(|c| one_program(row, c, &vars)).transpose()).collect()
}

fn one_program(row: &Row, text: &str, vars: &[&str]) -> Result<Program, String> {
    row.program(text, vars)?.into_iter().next().ok_or_else(|| "係数を計算できません".into())
}

/// 点の並び（成分ごとの列）での値
fn values(p: &Program, columns: &[Vec<f64>]) -> Vec<f64> {
    let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![0.0; columns.first().map_or(1, Vec::len)];
    p.eval_batch_real(&inputs, &mut out);
    out
}

/// 表示範囲を分けた、マスの真ん中の点（x の列・y の列）と、マスの 1 辺
fn lattice(row: &Row, default: f64) -> (Vec<Vec<f64>>, f64) {
    let v = row.view;
    let n = row.settings.number("fpn", default).round().max(1.0);
    let cell = (v[1] - v[0]) / n;
    let rows = ((v[3] - v[2]) / cell).round().max(1.0) as usize;
    let gap = (v[3] - v[2]) / rows as f64;
    let mut out = vec![Vec::new(), Vec::new()];
    for j in 0..rows {
        for i in 0..n as usize {
            out[0].push(v[0] + (i as f64 + 0.5) * cell);
            out[1].push(v[2] + (j as f64 + 0.5) * gap);
        }
    }
    (out, cell.min(gap))
}

/// 選べる見せ方を ⚙ に渡す
pub(super) fn offer(out: &mut Scene, choices: &[&str]) {
    out.knobs.push(Knob { key: CHOICES, name: choices.join(","), value: 0.0, slider: None });
}

/// 図を消していない行か
pub(super) fn on(row: &Row) -> bool {
    row.draw && row.settings.text(SHOW) != Some(NONE)
}

/// 形式の行（式・定義）の、選べる見せ方と、選んだ図。`now` は今までの図があるか。図を描いたら真
pub(super) fn form(row: &Row, book: &Book, text: &str, f: &Form, now: bool, out: &mut Scene) -> Result<bool, String> {
    if f.tensor || f.mixed || !(1..=2).contains(&f.degree) || f.terms.is_empty() {
        return Ok(false);
    }
    let Some(names) = book.picture_names(f) else { return Ok(false) };
    let known = |c: &String| book.letters(c, 0).iter().all(|l| names.contains(l)) && book.constants(c).is_empty();
    if !book.unknowns().is_empty() || !f.terms.values().all(known) {
        return Ok(false);
    }
    let pulled = book.pulled_row(text);
    let plain = if f.degree == 1 { "arrows" } else { "value" };
    let own = if f.degree == 1 { "lines" } else { "area" };
    let mut choices = vec![if now { plain } else { NONE }, own];
    if pulled.is_some() {
        choices.insert(if now { 2 } else { 0 }, "pull");
    }
    offer(out, &choices);
    if !row.draw {
        return Ok(false);
    }
    let board = Board { row };
    match (row.settings.text(SHOW).filter(|s| choices.contains(s)).unwrap_or(choices[0]), pulled) {
        ("lines", _) => bundle::field(&board, book, f, &names, out)?,
        ("area", _) => area::form(&board, book, f, &names, out),
        ("pull", Some(p)) => pull::draw(&board, &p, out)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// ストークスの等式の行の図
pub(super) fn edges(row: &Row, d: &Drawn, out: &mut Scene) {
    offer(out, &["edge", NONE]);
    if on(row) {
        edge::stokes(&Board { row }, d, out);
    }
}

/// 鎖を決める行の図
pub(super) fn chain(row: &Row, d: &Drawn, out: &mut Scene) {
    offer(out, &["chain", NONE]);
    if on(row) {
        edge::chain(&Board { row }, d, out);
    }
}

/// 計量の行の図
pub(super) fn metric(row: &Row, book: &Book, names: &[Coord], rows: &[Vec<Term>], out: &mut Scene) -> Result<(), String> {
    offer(out, &["rings", NONE]);
    if on(row) {
        rings::draw(&Board { row }, book, names, rows, out)?;
    }
    Ok(())
}

/// 行の全体が、1 つの積分 `@intset(…)(…)` か
fn single_integral(source: &str) -> bool {
    let chars: Vec<char> = source.trim().chars().collect();
    if !source.trim().starts_with("@intset(") {
        return false;
    }
    let Some(a) = super::matching(&chars, 7) else { return false };
    chars.get(a + 1) == Some(&'(') && super::matching(&chars, a + 1) == Some(chars.len() - 1)
}

/// 値に書き直した行 $\omega_p(v)$・$\int_{\partial[0,1]^4}\omega$ に重ねる図を置く（`equation.rs` が、値の行を描いた後に呼ぶ）
pub(crate) fn lay(source: &str, drawn: Option<Rc<Drawn>>, params: &Params, space: &Space) {
    let context = CONTEXT.with(|c| c.borrow().as_ref().filter(|c| c.over.is_none()).map(|c| (c.view, c.flat, c.coarse, c.draw, c.settings.clone())));
    let Some((view, flat, coarse, draw, settings)) = context else { return };
    let settings: Settings = settings;
    let row = Row { source: source.trim(), params, space, view, flat, coarse, draw, settings: &settings };
    let mut out = Scene::default();
    let board = Board { row: &row };
    if let Some(d) = drawn.filter(|_| single_integral(source)) {
        let cards = d.whole.as_ref().is_some_and(|w| w.0 >= 4);
        if !cards && (d.n > 3 || d.cells.is_empty()) {
            return;
        }
        offer(&mut out, &[if cards { "cards" } else { "chain" }, NONE]);
        if on(&row) {
            if cards { edge::cards(&board, &d, &mut out) } else { edge::chain(&board, &d, &mut out) }
        }
    } else {
        let defs = crate::expand::current_defs();
        let book = Book::new(defs.views.lines(), params);
        let Some(m) = book.measured(row.source) else { return };
        offer(&mut out, &[if m.form.degree == 1 { "lines" } else { "area" }, NONE]);
        if on(&row) {
            if m.form.degree == 1 { bundle::value(&board, &book, &m, &mut out) } else { area::value(&board, &m, &mut out) }
        }
    }
    // 値は図の札と式の下に出るので、高さが値の平面は描かない
    out.value_only = on(&row);
    if out.check().is_err() {
        return;
    }
    CONTEXT.with(|c| {
        if let Some(c) = c.borrow_mut().as_mut() {
            c.over = Some(Scene { feature: "forms", ..out });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_numbers() {
        for (v, want) in [(0.7, 0.5), (0.8, 1.0), (1.4, 1.0), (2.0, 2.0), (4.0, 5.0), (90.0, 100.0), (0.0, 1.0)] {
            assert!((nice(v) - want).abs() < 1e-12, "{v}: {}", nice(v));
        }
    }

    #[test]
    fn only_a_whole_integral() {
        assert!(single_integral("@intset((x,y),(x,y)∈∂K; {form})(omega)"));
        assert!(!single_integral("@intset((x,y),(x,y)∈∂K; {form})(omega)+1"));
        assert!(!single_integral("2@intset((x,y),(x,y)∈∂K; {form})(omega)"));
    }
}
