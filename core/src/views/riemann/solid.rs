//! 1 変数のリーマン和の 1 項 $f(\zeta_k)\,\Delta x_k$ を、短冊でない形で描く（文書 30 の DF14）。⚙ `shape` が選ぶ形の表 [`SHAPES`]。
//!
//! どの形も、**大きさ（体積・面積）がちょうど 1 項の大きさ**になるように、項の値から決める。だから、回転体に限らず、どんな関数の和でも使える:
//! - 板: 切り口の面積が $f(\zeta)$、厚さが $\Delta x$。円・正方形・正三角形・半円。円は ⚙ `hole`（内側の半径 $g(x)$）で輪（ワッシャー）になる
//! - 筒: 半径 $x_{k-1}$ から $x_k$ までの筒。体積が $f(\zeta)\Delta x$ になる高さ。軸は $y$ 軸
//! - 扇形: 角 $x_{k-1}$ から $x_k$ まで。面積が $f(\zeta)\Delta\theta$ になる半径 $\sqrt{2f(\zeta)}$
//!
//! 2D 表示では、板と筒は正面から見た形（長方形）になる

use std::f64::consts::{PI, TAU};

use super::super::Row;
use super::draw::{layers, Bar};
use super::{num, number};
use crate::expand::Expander;
use crate::parser::Expr;
use crate::scene::{Layer, Role, Scene, BREAK, P3};

/// 切り口の輪郭（面積 1。横は底の向き、縦は立つ向き）を、角の数の目安から
type Outline = fn(usize) -> Vec<[f64; 2]>;

#[derive(Clone, Copy)]
enum Form {
    Plate(Outline),
    Shell,
    Sector,
}

/// ⚙ の値・種類の文に付ける名前・1 項の説明・形
const SHAPES: &[(&str, &str, &str, Form)] = &[
    ("disk", "円板法", "円板 1 枚の体積が 1 項です: 切り口の面積 $f\\left(\\zeta\\right)$ × 厚さ $\\Delta x$（半径 $\\sqrt{f\\left(\\zeta\\right)/\\pi}$）", Form::Plate(disk)),
    ("square", "断面積の積分。切り口は正方形", "板 1 枚の体積が 1 項です: 切り口の面積 $f\\left(\\zeta\\right)$ × 厚さ $\\Delta x$", Form::Plate(square)),
    ("triangle", "断面積の積分。切り口は正三角形", "板 1 枚の体積が 1 項です: 切り口の面積 $f\\left(\\zeta\\right)$ × 厚さ $\\Delta x$", Form::Plate(triangle)),
    ("half", "断面積の積分。切り口は半円", "板 1 枚の体積が 1 項です: 切り口の面積 $f\\left(\\zeta\\right)$ × 厚さ $\\Delta x$", Form::Plate(half)),
    ("shell", "円筒殻法・バームクーヘン積分", "筒 1 枚の体積が 1 項です: 広げた面積 $f\\left(\\zeta\\right)=2\\pi x\\cdot h$ × 厚さ $\\Delta x$（$y$ 軸のまわり）", Form::Shell),
    ("sector", "極座標の面積。小片は扇形", "扇形 1 枚の面積が 1 項です: $\\frac{1}{2}r^2\\Delta\\theta$（$f\\left(\\zeta\\right)=\\frac{1}{2}r^2$）", Form::Sector),
];
const WASHER: (&str, &str) = ("ワッシャー法", "輪 1 枚の体積が 1 項です: 輪の面積 $f\\left(\\zeta\\right)=\\pi\\left(R^2-g^2\\right)$ × 厚さ $\\Delta x$");

fn disk(n: usize) -> Vec<[f64; 2]> {
    let r = PI.recip().sqrt();
    (0..n).map(|k| TAU * k as f64 / n as f64).map(|t| [r * t.cos(), r * t.sin()]).collect()
}

fn square(_: usize) -> Vec<[f64; 2]> {
    vec![[-0.5, 0.0], [0.5, 0.0], [0.5, 1.0], [-0.5, 1.0]]
}

fn triangle(_: usize) -> Vec<[f64; 2]> {
    // 1 辺 a の正三角形の面積は a²√3/4
    let a = 2.0 / 3f64.powf(0.25);
    vec![[-0.5 * a, 0.0], [0.5 * a, 0.0], [0.0, 0.5 * a * 3f64.sqrt()]]
}

fn half(n: usize) -> Vec<[f64; 2]> {
    let (r, n) = ((2.0 / PI).sqrt(), (n / 2).max(6));
    (0..=n).map(|k| PI * k as f64 / n as f64).map(|t| [r * t.cos(), r * t.sin()]).collect()
}

/// 選んだ形
pub(crate) struct Shape {
    form: Form,
    name: &'static str,
    about: &'static str,
    hole: Option<Expr>,
    trouble: Option<String>,
}

/// ⚙ の値を読む。短冊（値が無いか `bar`）なら `None`
pub(crate) fn read(row: &Row) -> Option<Shape> {
    let key = row.settings.text("shape")?.trim();
    let &(_, name, about, form) = SHAPES.iter().find(|s| s.0 == key)?;
    let mut out = Shape { form, name, about, hole: None, trouble: None };
    let text = row.settings.text("hole").map(str::trim).filter(|t| !t.is_empty() && *t != "0");
    if let (Some(text), "disk") = (text, key) {
        match crate::parser::parse_with(text, &crate::expand::names()) {
            Ok(Expr::Var(f)) if crate::expand::function_arity(&f) == Some(1) => out.hole = Some(Expr::Apply { name: f, primes: 0, args: vec![Expr::Var("x".into())] }),
            Ok(e) => out.hole = Some(e),
            Err(e) => out.trouble = Some(format!("内側の半径を読めません: {}", e.message)),
        }
        if out.hole.is_some() {
            (out.name, out.about) = WASHER;
        }
    }
    Some(out)
}

impl Shape {
    /// 種類の文に付ける名前
    pub fn name(&self) -> &'static str {
        self.name
    }
}

/// 塗り（三角形）と輪郭
#[derive(Default)]
struct Ink {
    fill: Vec<P3>,
    line: Vec<P3>,
}

impl Ink {
    fn quad(&mut self, row: &Row, c: [[f64; 3]; 4]) {
        let c = c.map(|p| row.place(&p));
        self.fill.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
    }

    fn ring(&mut self, row: &Row, points: &[[f64; 3]]) {
        self.line.extend(points.iter().chain(points.first()).map(|p| row.place(p)));
        self.line.push(BREAK);
    }

    /// 輪郭 `outer`（と内側の `inner`。点の数は同じ）を、`at` で a から b まで動かした立体。穴が無ければ、ふたは扇の形の三角形
    fn sweep(&mut self, row: &Row, outer: &[[f64; 2]], inner: Option<&[[f64; 2]]>, a: f64, b: f64, at: &dyn Fn(f64, [f64; 2]) -> [f64; 3]) {
        let n = outer.len();
        for side in [Some(outer), inner].into_iter().flatten() {
            for k in 0..n {
                let (p, q) = (side[k], side[(k + 1) % n]);
                self.quad(row, [at(a, p), at(a, q), at(b, q), at(b, p)]);
            }
            for e in [a, b] {
                self.ring(row, &side.iter().map(|p| at(e, *p)).collect::<Vec<_>>());
            }
        }
        for e in [a, b] {
            for k in 0..n {
                let j = (k + 1) % n;
                match inner {
                    Some(inner) => self.quad(row, [at(e, outer[k]), at(e, outer[j]), at(e, inner[j]), at(e, inner[k])]),
                    None if k > 0 && j > 0 => self.fill.extend([outer[0], outer[k], outer[j]].map(|p| row.place(&at(e, p)))),
                    None => {}
                }
            }
        }
    }
}

/// 項（横の端と値）を、選んだ形で描く。`at` は代表点
pub(crate) fn draw(row: &Row, x: &mut Expander, shape: &Shape, bars: &[Bar], at: &[f64], fine: bool, out: &mut Scene) {
    out.note(shape.about);
    if let Some(t) = &shape.trouble {
        out.note(t.clone());
    }
    // 1 つの形に使う角の数（全部で 6 千ほど）
    let round = (6000 / bars.len().max(1)).clamp(12, 48);
    let mut parts = [Ink::default(), Ink::default()];
    let mut flat: [Vec<Bar>; 2] = Default::default();
    let mut across = false;
    for (b, at) in bars.iter().zip(at) {
        let v = b.y[1];
        let [a, e] = b.x;
        if !v.is_finite() || a == e {
            continue;
        }
        let tone = usize::from(v < 0.0);
        let ink = &mut parts[tone];
        let size = v.abs();
        match shape.form {
            Form::Plate(outline) => {
                let hole = shape.hole.as_ref().map(|g| {
                    let g = g.substitute(&|n: &str| (n == "x").then(|| num(*at)));
                    number(x, &g).map_or(f64::NAN, f64::abs)
                });
                if hole.is_some_and(|g| g.is_nan()) {
                    continue;
                }
                let g = hole.unwrap_or(0.0);
                let unit = outline(round);
                // 円の輪郭は半径 1/√π。穴の分だけ外へ
                let scale = (size + PI * g * g).sqrt();
                let grow = |s: f64| unit.iter().map(|p| [s * p[0], s * p[1]]).collect::<Vec<_>>();
                if row.flat {
                    let wide = unit.iter().map(|p| p[0].abs()).fold(0.0, f64::max) * scale;
                    let spans = if g > 0.0 { vec![[-wide, -g], [g, wide]] } else { vec![[-wide, wide]] };
                    flat[tone].extend(spans.into_iter().map(|y| Bar { x: b.x, y }));
                } else {
                    let inner = (g > 0.0).then(|| grow(g * PI.sqrt()));
                    ink.sweep(row, &grow(scale), inner.as_deref(), a, e, &|t, p| [t, p[0], p[1]]);
                }
            }
            Form::Shell => {
                if a * e < 0.0 {
                    across = true;
                    continue;
                }
                let h = v * (e - a).abs() / (PI * (e * e - a * a).abs());
                let (r0, r1) = (a.abs().min(e.abs()), a.abs().max(e.abs()));
                if row.flat {
                    flat[tone].extend([[r0, r1], [-r1, -r0]].map(|x| Bar { x, y: [0.0, h] }));
                } else {
                    let circle = |r: f64| (0..round).map(|k| TAU * k as f64 / round as f64).map(|t| [r * t.cos(), r * t.sin()]).collect::<Vec<_>>();
                    let inner = (r0 > 0.0).then(|| circle(r0));
                    ink.sweep(row, &circle(r1), inner.as_deref(), 0.0, h, &|t, p| [p[0], t, p[1]]);
                }
            }
            Form::Sector => {
                let r = (2.0 * size).sqrt();
                let n = ((e - a).abs() * 24.0 / PI).ceil().clamp(1.0, 96.0) as usize;
                let arc: Vec<[f64; 3]> = (0..=n).map(|k| a + (e - a) * k as f64 / n as f64).map(|t| [r * t.cos(), r * t.sin(), 0.0]).collect();
                for w in arc.windows(2) {
                    ink.fill.extend([[0.0; 3], w[0], w[1]].map(|p| row.place(&p)));
                }
                let rim: Vec<[f64; 3]> = std::iter::once([0.0; 3]).chain(arc).collect();
                ink.ring(row, &rim);
            }
        }
    }
    if across {
        out.note("回転の軸（0）をまたぐ小区間の筒は描いていません（0 を分割の点に入れてください）");
    }
    let name = match shape.form {
        Form::Plate(_) if shape.hole.is_some() => "輪",
        Form::Plate(_) => "板",
        Form::Shell => "筒",
        Form::Sector => "扇形",
    };
    for (tone, (ink, bars)) in parts.iter_mut().zip(&flat).enumerate() {
        let (fill, line) = layers(row, bars);
        ink.fill.extend(fill);
        ink.line.extend(line);
        if ink.fill.is_empty() {
            continue;
        }
        let label = if tone == 0 { name.to_string() } else { format!("負の{name}") };
        out.fill(Layer::new(Role::Main, &ink.fill).tone(tone as u8).named(&label));
        if fine {
            out.line(Layer::new(Role::Main, &ink.line).tone(tone as u8));
        }
    }
}
