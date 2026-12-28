//! 流れの 3 つの分解: 両端のつながった箱（周期 P。平面の正方形・立方体）の上の場 $F=\nabla p+R+h$。
//!
//! - $\nabla p$ は渦の無い部分、R は湧き出しの無い部分（どちらも 1 周の平均は 0）、h は一定の流れ。波（フーリエ係数）ごとに、波の向きの成分が
//!   $\nabla p$、残りが R、番号 0 の波が h。3 つは直交するので、長さの 2 乗の積分が足し算になる
//! - 発散は $\nabla p$ だけ、回転は R だけから出る。h は発散も回転も 0 なので、その 2 つを見ても出てこない
//! - 縁のある正方形は、縁の条件（⚙ `exedge`）を決めたときだけ分ける。`tangent`: R が縁に沿う（$R\cdot n=0$。p を縁で折り返す）、
//!   `zero`: 縁で p = 0（p を符号を変えて折り返す）。折り返した 2 倍の箱の上で、同じ計算になる
//! - ⚙ `exmesh`: 正方形を三角形に分け、辺ごとの流れの積分を、向きの付いた接続行列で分ける（[`super::mesh`]）
//! - [`names_row`]: 関数の名前だけの等式 $F=G+R+H$ に、引数を補う

use std::f64::consts::TAU;

use super::{line, padded, plain, sized, vector, Choice, Made, Row, Show};
use crate::equation::coord_index;
use crate::eval::Program;
use crate::expand::Def;
use crate::parser::{Expr, Tok};
use crate::scene::{Act, Action, Arrow, Knob, Role, Scene, BREAK, P3};
use crate::views::{split_args, split_outside, unwritten};
use fieldnum::expansion::{mean_square, split_field, value, Complex, Parts, Wave};

const AXES: [&str; 3] = ["x", "y", "z"];
/// 矢印の並び（1 辺の数。平面・立体）
const ARROWS: [usize; 2] = [13, 5];
/// 三角形の網の 1 辺の分け方
const CELLS: usize = 6;

/// 読んだ場
struct Field {
    name: Option<String>,
    comps: Vec<Program>,
    /// 1 辺の長さ
    side: f64,
    /// 縁の条件（無ければ、両端がつながる）
    edge: Option<Edge>,
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Tangent,
    Zero,
}

impl Field {
    fn dims(&self) -> usize {
        self.comps.len()
    }

    /// 点ごとの値（成分ごと）
    fn at(&self, points: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let d = self.dims();
        let columns: Vec<Vec<f64>> = (0..d).map(|i| points.iter().map(|p| p[i]).collect()).collect();
        let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        self.comps
            .iter()
            .map(|c| {
                let mut out = vec![0.0; points.len()];
                c.eval_batch_real(&inputs, &mut out);
                out
            })
            .collect()
    }

    /// 縁で折り返した場の、2 倍の箱の点での値
    fn folded(&self, points: &[Vec<f64>], edge: Edge) -> Vec<Vec<f64>> {
        let side = self.side;
        let back: Vec<Vec<f64>> = points.iter().map(|p| p.iter().map(|x| if *x > side { 2.0 * side - x } else { *x }).collect()).collect();
        let mut out = self.at(&back);
        for (i, column) in out.iter_mut().enumerate() {
            for (v, p) in column.iter_mut().zip(points) {
                for (j, x) in p.iter().enumerate() {
                    // p が偶なら p の x_i の微分は x_i について奇、p が奇なら逆
                    if (i == j) == (edge == Edge::Tangent) {
                        *v *= if *x == 0.0 || *x == side { 0.0 } else if *x > side { -1.0 } else { 1.0 };
                    }
                }
            }
        }
        out
    }

    fn periods(&self) -> Vec<f64> {
        vec![if self.edge.is_some() { 2.0 * self.side } else { self.side }; self.dims()]
    }

    /// 3 つに分ける。標本を細かくしながら、上の方の波が見えなくなるまで
    fn split(&self, coarse: bool) -> Result<(Parts, usize), String> {
        let (d, periods) = (self.dims(), self.periods());
        let levels: &[usize] = if d == 2 { &[16, 32, 64, 128] } else { &[12, 24] };
        let levels = if coarse { &levels[..levels.len() - 1] } else { levels };
        let mut out = None;
        for &m in levels {
            let points: Vec<Vec<f64>> = (0..m.pow(d as u32)).map(|k| (0..d).map(|a| periods[a] * (k / m.pow(a as u32) % m) as f64 / m as f64).collect()).collect();
            let samples = match self.edge {
                None => self.at(&points),
                Some(e) => self.folded(&points, e),
            };
            if samples.iter().flatten().any(|v| !v.is_finite()) {
                return Err("場の値が決まらない点があるので、分けられません".into());
            }
            let parts = split_field(&periods, m, &samples);
            let done = parts.tail < 1e-12;
            out = Some((parts, m));
            if done {
                break;
            }
        }
        out.ok_or_else(|| "内部エラー: 標本の数".into())
    }
}

/// 行の全体が、座標だけで決まる場か: 組 `(…, …)` か `F(x,y)=(…, …)`
fn read(row: &Row) -> Result<Option<Field>, String> {
    let text = row.source;
    if text.contains(['<', '>', '≤', '≥', '∈', '∼', '⦃', '\'', '∀', '∃', '⇒', '⇔']) || !text.contains(',') {
        return Ok(None);
    }
    let sides = split_outside(text, '=').unwrap_or_default();
    let (name, body) = match sides.as_slice() {
        [all] => (None, all.text.clone()),
        [left, right] => {
            let Some((head, args)) = left.text.trim().strip_suffix(')').and_then(|l| l.split_once('(')) else { return Ok(None) };
            let args: Vec<String> = split_args(args).unwrap_or_default().into_iter().map(|a| a.text).collect();
            let name = unwritten(head.trim());
            if args.len() < 2 || !args.iter().zip(AXES).all(|(a, b)| a == b) || !matches!(crate::expand::current_defs().get(&name), Some(Def::Function { .. })) {
                return Ok(None);
            }
            (Some(name), right.text.clone())
        }
        _ => return Ok(None),
    };
    let Ok(comps) = crate::expand::isolated(|| row.exprs(&body)) else { return Ok(None) };
    let d = comps.len();
    if !(2..=3).contains(&d) || comps.iter().any(|e| matches!(e, Expr::List(..) | Expr::Matrix { .. } | Expr::Tuple(_))) {
        return Ok(None);
    }
    let letters = super::free_letters(&comps, row);
    if letters.is_empty() || letters.iter().any(|v| coord_index(v).is_none_or(|k| k >= d)) {
        return Ok(None);
    }
    let comps = comps.iter().map(|e| row.compile(e, &AXES[..d])).collect::<Result<Vec<_>, _>>()?;
    let side = match row.settings.text("exper").filter(|t| !t.trim().is_empty()) {
        Some(t) => row.number(t, "1 辺の長さ（周期）")?,
        None => TAU,
    };
    if side <= 0.0 {
        return Err("1 辺の長さ（周期）は、正の数にしてください".into());
    }
    let edge = match row.settings.text("exedge") {
        Some("tangent") => Some(Edge::Tangent),
        Some("zero") => Some(Edge::Zero),
        _ => None,
    };
    let field = Field { name, comps, side, edge };
    if edge.is_none() && !joined(&field) {
        return Err(format!(
            "1 辺 {} の正方形の両端で、流れがつながりません。縁のある領域として分けるには、縁の条件を ⚙ で決めてください（条件を変えると、分け方も変わります）",
            plain(side)
        ));
    }
    Ok(Some(field))
}

/// 周期だけずらしても同じ値か（いくつかの点で調べる）
fn joined(f: &Field) -> bool {
    let d = f.dims();
    let points: Vec<Vec<f64>> = (0..24).map(|k| (0..d).map(|a| f.side * ((k as f64 + 0.37) * [0.618_033_988_7, 0.414_213_562_4, 0.732_050_807_6][a]).fract()).collect()).collect();
    let base = f.at(&points);
    let size = base.iter().flatten().fold(1.0f64, |s, v| s.max(v.abs()));
    (0..d).all(|a| {
        let moved: Vec<Vec<f64>> = points.iter().map(|p| p.iter().enumerate().map(|(i, x)| if i == a { x + f.side } else { *x }).collect()).collect();
        f.at(&moved).iter().flatten().zip(base.iter().flatten()).all(|(x, y)| !x.is_finite() && !y.is_finite() || (x - y).abs() <= 1e-8 * size)
    })
}

pub(super) fn made(row: &Row) -> Result<Option<Made>, String> {
    let Some(f) = read(row)? else { return Ok(None) };
    let d = f.dims();
    let choice = Choice::of(row, 1, 3, 1);
    let names = ["渦の無い部分 ∇p", "湧き出しの無い部分 R", "一定の流れ h"];
    let mut s = Scene::new(format!("流れの 3 つの分解 F = ∇p + R + h（1 辺 {} の{}{}）", plain(f.side), if d == 2 { "正方形" } else { "立方体" }, if f.edge.is_none() { "、両端がつながる" } else { "、縁あり" }));
    s.knobs = names.iter().enumerate().map(|(k, n)| Knob { key: "exterm", name: (*n).into(), value: (k + 1) as f64, slider: None }).collect();
    if !row.draw {
        return Ok(Some(Made { scene: s, name: f.name }));
    }
    let (parts, m) = f.split(row.coarse)?;
    let periods = f.periods();
    let volume = f.side.powi(d as i32);
    // 選んだものに、どの部分が入るか
    let on: [bool; 3] = std::array::from_fn(|j| match choice.show {
        Show::Whole => true,
        Show::Term => j + 1 == choice.k,
        Show::Sum => j < choice.k,
        Show::Rest => j >= choice.k,
    });
    let words = match choice.show {
        Show::Whole => "元の流れ F".to_string(),
        Show::Term => names[choice.k - 1].to_string(),
        Show::Sum => format!("{} まで足した所", ["∇p", "∇p + R", "∇p + R + h"][choice.k - 1]),
        Show::Rest => format!("F と、{} の差", ["∇p", "∇p + R", "∇p + R + h"][choice.k - 1]),
    };
    let squares = [mean_square(&parts.gradient), mean_square(&parts.turning), parts.constant.iter().map(|v| v * v).sum::<f64>()].map(|v| v * volume);
    s.note(format!("見せているもの: {words}"));
    s.note(match f.edge {
        None => format!("一定の流れ h ≈ {}。発散も回転も 0 なので、発散と回転だけを見ても出てきません", vector(&parts.constant)),
        Some(Edge::Tangent) => "縁のある正方形には穴が無いので、残りの流れはありません。一定の流れは、この条件では ∇p に入ります".into(),
        Some(Edge::Zero) => "縁のある正方形には穴が無いので、残りの流れはありません。一定の流れは、この条件では R に入ります".into(),
    });
    s.note(format!("長さの 2 乗の積分: ∇p {} ＋ R {} ＋ h {} ＝ F {}", padded(squares[0]).trim(), padded(squares[1]).trim(), padded(squares[2]).trim(), padded(squares.iter().sum()).trim()));
    let (flux, turn) = (derivative_size(&parts.gradient, &periods, volume, false), derivative_size(&parts.turning, &periods, volume, true));
    s.note(if f.edge.is_none() {
        format!("発散の 2 乗の積分 {} は ∇p だけから、回転の 2 乗の積分 {} は R だけから出ます", padded(flux).trim(), padded(turn).trim())
    } else {
        "発散は ∇p だけから、回転は R だけから出ます".into()
    });
    s.note(match f.edge {
        None if parts.tail < 1e-12 => format!("1 辺 {m} 点の標本から波ごとに計算しました（{} 番より上の波は見えません）", m / 3),
        None => format!("1 辺 {m} 点の標本からの近似です（上の方の波が、大きさの {} だけ残っています）", sized(parts.tail)),
        Some(Edge::Tangent) => format!("縁の条件: R は縁に沿う（R·n = 0）。1 辺 {m} 点の標本からの近似で、縁のそばは粗くなります"),
        Some(Edge::Zero) => format!("縁の条件: 縁で p = 0（∇p は縁に垂直）。1 辺 {m} 点の標本からの近似で、縁のそばは粗くなります"),
    });
    let pick = |x: &[f64]| -> Vec<f64> {
        let mut out = vec![0.0; d];
        let mut add = |v: Vec<f64>| out.iter_mut().zip(v).for_each(|(o, v)| *o += v);
        if on[0] {
            add(value(&parts.gradient, &periods, x));
        }
        if on[1] {
            add(value(&parts.turning, &periods, x));
        }
        if on[2] {
            add(parts.constant.clone());
        }
        out
    };
    if row.settings.on("exmesh", false) && d == 2 {
        meshed(row, &f, choice, &mut s)?;
    } else {
        arrows(row, &f, &pick, &mut s);
    }
    frame(row, &f, &mut s);
    let half = f.side / 2.0;
    s.actions.push(Action { label: "図に合わせる".into(), what: Act::Zoom([half, half, if d == 3 { half } else { 0.0 }, half * 1.25]) });
    Ok(Some(Made { scene: s, name: f.name }))
}

/// 発散（`turn` なら回転）の 2 乗の積分
fn derivative_size(waves: &[Wave], periods: &[f64], volume: f64, turn: bool) -> f64 {
    waves
        .iter()
        .map(|w| {
            let xi: Vec<f64> = w.k.iter().zip(periods).map(|(k, p)| *k as f64 * TAU / p).collect();
            let long: f64 = xi.iter().map(|x| x * x).sum();
            let whole: f64 = w.c.iter().map(|z| z.0 * z.0 + z.1 * z.1).sum();
            let dot = xi.iter().zip(&w.c).fold((0.0, 0.0), |s, (x, z)| (s.0 + x * z.0, s.1 + x * z.1));
            let along = dot.0 * dot.0 + dot.1 * dot.1;
            if turn { long * whole - along } else { along }
        })
        .sum::<f64>()
        * volume
}

/// 箱の縁の線
fn frame(row: &Row, f: &Field, s: &mut Scene) {
    let d = f.dims();
    let mut out: Vec<P3> = Vec::new();
    for corner in 0..1usize << d {
        for a in (0..d).filter(|a| corner >> a & 1 == 0) {
            for end in [corner, corner | 1 << a] {
                out.push(row.place(&(0..d).map(|i| if end >> i & 1 == 1 { f.side } else { 0.0 }).collect::<Vec<_>>()));
            }
            out.push(BREAK);
        }
    }
    line(s, Role::Aux, 0, if f.edge.is_none() { "向かい合う辺がつながる" } else { "縁" }, &out);
}

fn arrows(row: &Row, f: &Field, pick: &dyn Fn(&[f64]) -> Vec<f64>, s: &mut Scene) {
    let d = f.dims();
    let m = ARROWS[d - 2];
    let points: Vec<Vec<f64>> = (0..m.pow(d as u32)).map(|k| (0..d).map(|a| f.side * ((k / m.pow(a as u32) % m) as f64 + 0.5) / m as f64).collect()).collect();
    let whole = f.at(&points);
    let size = |v: &[f64]| v.iter().fold(0.0f64, |s, x| s.hypot(*x));
    let shown: Vec<Vec<f64>> = points.iter().map(|p| pick(p)).collect();
    let mine: Vec<Vec<f64>> = (0..points.len()).map(|k| whole.iter().map(|c| c[k]).collect()).collect();
    // どれを選んでも同じ縮尺（元の流れのいちばん長い矢印が、マス 1 つ分）
    let top = mine.iter().chain(&shown).map(|v| size(v)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let scale = if top > 0.0 { 0.95 * f.side / m as f64 / top } else { 1.0 };
    for (role, all) in [(Role::Faint, &mine), (Role::Main, &shown)] {
        for (p, v) in points.iter().zip(all).filter(|(_, v)| v.iter().all(|x| x.is_finite())) {
            let end = |t: f64| row.place(&p.iter().zip(v).map(|(p, v)| p + t * scale * v).collect::<Vec<_>>());
            s.arrows.push(Arrow { role, tone: 0, from: end(-0.5), to: end(0.5), tag: String::new() });
        }
    }
    s.note(format!("矢印の長さは、値の {} 倍（どれを選んでも同じ縮尺。薄い矢印は元の流れ）", plain(scale)));
}

/// 正方形を三角形に分けた網の上で、辺ごとの流れの積分を分ける
fn meshed(row: &Row, f: &Field, choice: Choice, s: &mut Scene) -> Result<(), String> {
    if f.edge == Some(Edge::Zero) {
        return Err("三角形の網の上の分け方は、両端がつながるときと、縁に沿う条件のときに使えます".into());
    }
    let round = f.edge.is_none();
    let n = CELLS;
    // 縁があれば、右と上の縁にも頂点がある
    let m = if round { n } else { n + 1 };
    let id = |i: usize, j: usize| i % m + m * (j % m);
    let triangles: Vec<[usize; 3]> = (0..n * n)
        .flat_map(|k| {
            let (i, j) = (k % n, k / n);
            [[id(i, j), id(i + 1, j), id(i + 1, j + 1)], [id(i, j), id(i + 1, j + 1), id(i, j + 1)]]
        })
        .collect();
    let c = Complex::new(m * m, &triangles).ok_or("内部エラー: 三角形の網")?;
    let step = f.side / n as f64;
    // 辺の始点と、終点までの向き（つながる縁をまたぐ辺は、短い方）
    let near = |a: usize, b: usize| -> f64 {
        let e = b as f64 - a as f64;
        if round && e.abs() > 1.5 { e - e.signum() * n as f64 } else { e }
    };
    let ways: Vec<([f64; 2], [f64; 2])> = c
        .edges
        .iter()
        .map(|[a, b]| {
            let v = [near(a % m, b % m) * step, near(a / m, b / m) * step];
            let mut p = [(a % m) as f64 * step, (a / m) as f64 * step];
            // 左と下の縁から外へ出る辺は、つながる右と上の縁から中へ引く
            for (p, v) in p.iter_mut().zip(&v) {
                if *p + v < -0.5 * step {
                    *p += f.side;
                }
            }
            (p, v)
        })
        .collect();
    let (nodes, weights) = ([-0.861_136_311_594_052_6, -0.339_981_043_584_856_3, 0.339_981_043_584_856_3, 0.861_136_311_594_052_6], [0.347_854_845_137_453_9, 0.652_145_154_862_546_1, 0.652_145_154_862_546_1, 0.347_854_845_137_453_9]);
    let w: Vec<f64> = ways
        .iter()
        .map(|(p, v)| {
            let points: Vec<Vec<f64>> = nodes.iter().map(|t| (0..2).map(|i| p[i] + v[i] * (t + 1.0) / 2.0).collect()).collect();
            let at = f.at(&points);
            (0..4).map(|k| weights[k] / 2.0 * (at[0][k] * v[0] + at[1][k] * v[1])).sum()
        })
        .collect();
    if w.iter().any(|v| !v.is_finite()) {
        return Err("場の値が決まらない点があるので、分けられません".into());
    }
    let parts = c.split(&w);
    let sum = |on: &dyn Fn(usize) -> bool| -> Vec<f64> { (0..w.len()).map(|e| (0..3).filter(|j| on(*j)).map(|j| parts[j][e]).sum()).collect() };
    let mine = match choice.show {
        Show::Whole => w.clone(),
        Show::Term => sum(&|j| j + 1 == choice.k),
        Show::Sum => sum(&|j| j < choice.k),
        Show::Rest => sum(&|j| j >= choice.k),
    };
    let (e, v, t) = (c.edges.len(), c.vertices, c.faces.len());
    let (one, two) = (fieldnum::expansion::rank(c.first()), fieldnum::expansion::rank(c.second()));
    let (Some(one), Some(two)) = (one, two) else { return Err("接続行列の階数を計算できません".into()) };
    s.note(format!("三角形の網（頂点 {v}・辺 {e}・三角形 {t}）: 辺 → 頂点の接続行列 D₁ の階数 {one}、三角形 → 辺の D₂ の階数 {two}、残り {e} − {one} − {two} = {} 次元", e - one - two));
    let square = |x: &[f64]| x.iter().map(|v| v * v).sum::<f64>();
    s.note(format!("辺の値の 2 乗の和: 頂点の値の差 {} ＋ 三角形を回る流れ {} ＋ 残り {} ＝ {}（網の上の分け方で、上の積分とは別の数）", plain(square(&parts[0])), plain(square(&parts[1])), plain(square(&parts[2])), plain(square(&w))));
    // 辺ごとの矢印: 長さは、辺の長さで割った値（流れの、辺の向きの成分の平均）
    let long = |v: &[f64; 2]| v[0].hypot(v[1]);
    let top = w.iter().chain(&mine).zip(ways.iter().cycle()).map(|(x, (_, v))| (x / long(v)).abs()).fold(0.0, f64::max);
    let mut lines = Vec::new();
    for (p, v) in &ways {
        lines.extend([row.place(p), row.place(&[p[0] + v[0], p[1] + v[1]]), BREAK]);
    }
    line(s, Role::Faint, 0, "三角形の網の辺", &lines);
    for (role, all) in [(Role::Faint, &w), (Role::Main, &mine)] {
        for ((p, v), x) in ways.iter().zip(all) {
            let k = if top > 0.0 { 0.9 * step * x / long(v) / top / long(v) } else { 0.0 };
            let end = |t: f64| row.place(&[p[0] + v[0] * (0.5 + t * k), p[1] + v[1] * (0.5 + t * k)]);
            s.arrows.push(Arrow { role, tone: 0, from: end(-0.5), to: end(0.5), tag: String::new() });
        }
    }
    Ok(())
}

/// 関数の名前だけの等式 $F=G+R+H$ に、引数を補った文 $G(x,y)+R(x,y)+H(x,y)=F(x,y)$。
/// 両辺が、名前の数の倍の和・差（と $\nabla p$・組）だけのときに限る。$df$・$f_{yx}$・$J_F$・$[X,Y]$・$h(P,Q)$ などは、ほかの機能が読む
pub(super) fn names_row(row: &Row) -> Option<String> {
    let s = row.source;
    if s.matches('=').count() != 1 {
        return None;
    }
    let (left, right) = s.split_once('=')?;
    let defs = crate::expand::current_defs();
    let args = |name: &str| -> Option<Vec<String>> {
        match defs.get(name)? {
            Def::Function { args, .. } if args.len() >= 2 && args.iter().zip(AXES).all(|(a, b)| a == b) => Some(args.clone()),
            _ => None,
        }
    };
    let number = |name: &str| row.params.contains_key(name);
    let own = args(&unwritten(left.trim()));
    // 初めに見つけた名前の引数にそろえる
    let mut list = own.clone();
    let (r, more) = with_arguments(right, &args, &number, &mut list)?;
    if let Some(own) = &own {
        return more.then(|| format!("{r}={}({})", left.trim(), own.join(",")));
    }
    let (l, some) = with_arguments(left, &args, &number, &mut list)?;
    (some || more).then(|| format!("{l}={r}"))
}

/// 関数の名前だけの等式 $F=\nabla p+R$ は、どの点でも等しいかの文（成り立つ点の集まりを描く方程式でなく）。`text` は引数を補った文
pub(super) fn everywhere(text: &str, params: &crate::eval::Params) -> Option<String> {
    // 引数を書いていない勾配 ∇p は ∇p(x,y)
    let scan = crate::generic::Scan::new(text)?;
    let mut chars: Vec<String> = text.chars().map(String::from).collect();
    let defs = crate::expand::current_defs();
    for k in 1..scan.len_tokens() {
        let (Some(Tok::Op(op)), Some(Tok::Var(n))) = (scan.tok(k - 1), scan.tok(k)) else { continue };
        if let (Some(Def::Function { args, .. }), true) = (defs.get(n), op == "grad" && scan.tok(k + 1) != Some(&Tok::LParen)) {
            chars[scan.end(k) - 1].push_str(&format!("({})", args.join(",")));
        }
    }
    let text = chars.concat();
    let names = scan.names();
    let used = |v: &str| names.iter().any(|n| n == v);
    let head: String = AXES.iter().filter(|v| used(v)).map(|v| format!("@forall({v}∈ℝ) ")).collect();
    let kind = crate::expand::isolated(|| {
        crate::equation::judged(&(head + &text), params)?.ok()?;
        crate::expand::kind_label()
    })?;
    (kind.contains("（真）") || kind.contains("（偽）")).then_some(kind)
}

/// 引数を書いていない関数の名前に、引数を補った文と、補ったか。引数の違う名前・和と差でない形が混ざれば None
fn with_arguments(text: &str, args: &dyn Fn(&str) -> Option<Vec<String>>, number: &dyn Fn(&str) -> bool, list: &mut Option<Vec<String>>) -> Option<(String, bool)> {
    let toks = crate::parser::tokenize(text).ok()?;
    let mut chars: Vec<String> = text.chars().map(String::from).collect();
    let mut added = false;
    // 開いている括弧: 名前・命令の引数の括弧か
    let mut open: Vec<bool> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        let before = k.checked_sub(1).map(|k| &toks[k].tok);
        let name = match &t.tok {
            Tok::Num(_) | Tok::Const(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Eof => continue,
            Tok::LParen => {
                open.push(matches!(before, Some(Tok::Var(_) | Tok::Op(_))));
                continue;
            }
            Tok::RParen => {
                open.pop()?;
                continue;
            }
            Tok::Comma if !open.is_empty() => continue,
            Tok::Op(op) if op == "grad" || op == "diff" => continue,
            Tok::Var(name) => name,
            _ => return None,
        };
        let inside = open.contains(&true);
        let Some(theirs) = args(name) else {
            // スライダーと、書いてある引数の中の座標
            if number(name) || inside && AXES.contains(&name.as_str()) {
                continue;
            }
            return None;
        };
        if toks.get(k + 1).is_some_and(|n| n.tok == Tok::LParen) {
            continue;
        }
        if inside || !toks.get(k + 1).is_none_or(|n| matches!(n.tok, Tok::Plus | Tok::Minus | Tok::Slash | Tok::RParen | Tok::Eof)) {
            return None;
        }
        if *list.get_or_insert_with(|| theirs.clone()) != theirs {
            return None;
        }
        // @grad p・@diff(y) q は、引数を書かなくても読める
        let head: String = text.chars().take(t.pos).collect::<String>().trim_end().to_string();
        let derived = if head.ends_with(')') { head.rfind("@diff(").is_some_and(|at| !head[at..head.len() - 1].contains(')')) } else { matches!(before, Some(Tok::Op(_))) };
        if derived {
            continue;
        }
        let end = toks.get(k + 1).map_or(chars.len(), |n| n.pos);
        let last = (t.pos..end).rev().find(|j| !chars[*j].trim().is_empty())?;
        chars[last].push_str(&format!("({})", theirs.join(",")));
        added = true;
    }
    Some((chars.concat(), added))
}
