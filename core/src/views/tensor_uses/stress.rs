//! 応力: 法線 $n$ の面に働く力 $t=\sigma n$ と、その法線成分 $\sigma_n=n\cdot\sigma n$・せん断成分。図はモールの円
//!
//! - `mohr(σ)`・`mohr(σ,θ)`（2×2。$n=(\cos\theta,\sin\theta)$）・`mohr(σ,n)`（2×2・3×3。n は長さ 1 にそろえる）
//! - 符号: 引張が正・圧縮が負。平面のせん断成分は、$n$ を 90° 回した向き $m$ の成分 $\tau=m\cdot\sigma n$。立体では大きさ
//!   $\tau=\sqrt{\lvert\sigma n\rvert^2-\sigma_n^2}$
//! - 平面では $(\sigma_n,\tau)=\left(\frac{a+d}2+\frac{a-d}2\cos2\theta+b\sin2\theta,\ b\cos2\theta-\frac{a-d}2\sin2\theta\right)$。
//!   $n$ を $\theta$ 回すと、円の上の点は逆の向きに $2\theta$ 回る。静水圧 $\sigma=pI$ なら円は点になる

use super::{number_text, Read};
use crate::exact::matrix::{is_zero, EMat};
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::scene::{Act, Action, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, P3};
use crate::views::{Row, Shaped};

/// 円の点の数・▶ のコマの数
const POINTS: usize = 128;
const STEPS: usize = 72;

/// 面に働く力の分解（式のまま）
#[derive(Debug, Clone, PartialEq)]
pub struct Traction {
    /// $t=\sigma n$
    pub force: Vec<Term>,
    /// 法線成分 $n\cdot t$
    pub normal: Term,
    /// せん断成分（平面は符号つき、立体は大きさ）
    pub shear: Term,
}

fn dot(a: &[Term], b: &[Term]) -> Term {
    crate::exact::commands::expand(&add(a.iter().zip(b).map(|(x, y)| mul(vec![x.clone(), y.clone()])).collect()))
}

/// 応力 `sigma`（`shape` は (n, n)。行優先）の、長さ 1 の法線 `n` の面に働く力
pub fn traction(shape: &[usize], sigma: &[Term], n: &[Term]) -> Result<Traction, String> {
    let d = square(shape, sigma.len())?;
    if n.len() != d {
        return Err(format!("法線の成分は {d} 個にしてください（{} 個です）", n.len()));
    }
    let length = dot(n, n);
    if !is_zero(&sub(length, Term::one())) {
        return Err("法線の長さが 1 ではありません".into());
    }
    let force: Vec<Term> = sigma.chunks(d).map(|row| dot(row, n)).collect();
    let normal = dot(&force, n);
    let shear = if d == 2 {
        dot(&force, &[mul(vec![Term::int(-1), n[1].clone()]), n[0].clone()])
    } else {
        let rest = crate::exact::commands::expand(&sub(dot(&force, &force), pow(normal.clone(), Term::int(2))));
        if is_zero(&rest) { Term::zero() } else { pow(rest, Term::rat(1, 2)) }
    };
    Ok(Traction { force, normal, shear })
}

/// 主応力（固有値。大きい順）。式で書けなければ None
pub fn principal(shape: &[usize], sigma: &[Term]) -> Option<Vec<Term>> {
    let d = square(shape, sigma.len()).ok()?;
    super::entropy::exact_values(&EMat { rows: d, cols: d, a: sigma.to_vec() })
}

fn square(shape: &[usize], count: usize) -> Result<usize, String> {
    match shape {
        [a, b] if a == b && (2..=3).contains(a) && count == a * b => Ok(*a),
        _ => Err("応力は、2×2 か 3×3 の行列にしてください".into()),
    }
}

/// 小数の応力（図に使う）
struct Stress {
    d: usize,
    a: Vec<f64>,
}

impl Stress {
    /// 面の力の (法線成分, せん断成分)
    fn at(&self, n: &[f64]) -> (f64, f64) {
        let t: Vec<f64> = self.a.chunks(self.d).map(|r| r.iter().zip(n).map(|(x, y)| x * y).sum()).collect();
        let normal: f64 = t.iter().zip(n).map(|(x, y)| x * y).sum();
        if self.d == 2 {
            return (normal, t[1] * n[0] - t[0] * n[1]);
        }
        // 引き算で桁が落ちないよう、法線の分を引いたベクトルの長さで
        (normal, t.iter().zip(n).map(|(x, y)| (x - normal * y).powi(2)).sum::<f64>().sqrt())
    }
}

/// 応力の行列を読む（実数・対称）
fn stress(read: &Read) -> Result<Stress, String> {
    let d = square(&[read.rows, read.cols], read.values.len())?;
    if read.values.iter().any(|v| v.1 != 0.0) {
        return Err("応力の成分は、実数にしてください".into());
    }
    let a: Vec<f64> = read.values.iter().map(|v| v.0).collect();
    let size = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for i in 0..d {
        for j in 0..i {
            if (a[i * d + j] - a[j * d + i]).abs() > 1e-9 * size {
                return Err(format!("応力は対称行列にしてください（({0}, {1}) 成分と ({1}, {0}) 成分が違います）", j + 1, i + 1));
            }
        }
    }
    Ok(Stress { d, a })
}

/// 2 つ目の引数から、長さ 1 の法線・説明の頭（「θ = 0.5 の面」）・式のままの法線
struct Normal {
    n: Vec<f64>,
    text: String,
    terms: Option<Vec<Term>>,
}

fn normal(row: &Row, d: usize, text: Option<&str>) -> Result<Normal, String> {
    let Some(text) = text else {
        let n: Vec<f64> = (0..d).map(|k| if k == 0 { 1.0 } else { 0.0 }).collect();
        return Ok(Normal { terms: Some(n.iter().map(|v| Term::int(*v as i64)).collect()), n, text: "n = x 軸の向きの面".into() });
    };
    let r = Read::of(row, text, "面の向き")?;
    if r.values.iter().any(|v| v.1 != 0.0) {
        return Err("面の向きは、実数にしてください".into());
    }
    if r.values.len() == 1 {
        if d == 3 {
            return Err("3×3 の応力では、面の向きを法線のベクトル (1, 1, 1) の形で書いてください".into());
        }
        let v = r.values[0].0;
        let trig = |f: crate::functions::Func| r.terms.as_ref().map(|t| crate::exact::term::call(f, vec![t[0].clone()]));
        let terms = trig(crate::functions::Func::Cos).zip(trig(crate::functions::Func::Sin)).map(|(c, s)| vec![c, s]);
        return Ok(Normal { n: vec![v.cos(), v.sin()], text: format!("θ = {} の面", r.text(0)), terms });
    }
    if r.values.len() != d || r.cols != 1 {
        return Err(format!("面の向きは、角 θ か、成分が {d} 個のベクトルにしてください"));
    }
    let v: Vec<f64> = r.values.iter().map(|v| v.0).collect();
    let size = v.iter().map(|v| v * v).sum::<f64>().sqrt();
    if size == 0.0 {
        return Err("法線のベクトルが 0 なので、面の向きが決まりません".into());
    }
    let terms = r.terms.as_ref().map(|t| {
        let back = pow(dot(t, t), Term::rat(-1, 2));
        t.iter().map(|x| crate::exact::commands::expand(&mul(vec![back.clone(), x.clone()]))).collect::<Vec<_>>()
    });
    let list = (0..d).map(|k| r.text(k)).collect::<Vec<_>>().join(", ");
    Ok(Normal { n: v.iter().map(|x| x / size).collect(), text: format!("n = ({list}) の向き（長さ 1 にそろえて）の面"), terms })
}

/// 円 1 つ（中心の横・半径）の点
fn circle(row: &Row, c: f64, r: f64, half: bool) -> Vec<P3> {
    let turn = if half { std::f64::consts::PI } else { std::f64::consts::TAU };
    (0..=POINTS).map(|k| turn * k as f64 / POINTS as f64).map(|t| place(row, c + r * t.cos(), r * t.sin())).collect()
}

fn place(row: &Row, x: f64, y: f64) -> P3 {
    crate::views::walsh::draw::place_at(row, x, y)
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let (a, dir) = match args.as_slice() {
        [a] => (a, None),
        [a, n] => (a, Some(n.text.as_str())),
        _ => return Err("モールの円は mohr(σ)・mohr(σ, θ)・mohr(σ, n) の形で書いてください".into()),
    };
    let read = Read::of(row, &a.text, "応力")?;
    let s = stress(&read)?;
    let n = normal(row, s.d, dir)?;
    let shape = [s.d, s.d];
    // 主応力
    let exact = read.terms.as_ref().and_then(|t| principal(&shape, t));
    let values: Vec<f64> = match &exact {
        Some(t) => t.iter().map(|t| super::entropy::number(t).map_or(f64::NAN, |v| v.0)).collect(),
        None => super::entropy::numeric_values(s.d, &read.values).ok_or("主応力を計算できませんでした")?,
    };
    let text = |k: usize| exact.as_ref().map_or_else(|| super::short(values[k]), |t| number_text(&t[k]));
    let (most, least) = (values[0], values[s.d - 1]);
    let max_shear = exact.as_ref().map_or_else(|| super::short(0.5 * (most - least)), |t| number_text(&crate::exact::commands::expand(&mul(vec![Term::rat(1, 2), sub(t[0].clone(), t[s.d - 1].clone())]))));
    let (normal_part, shear_part) = s.at(&n.n);
    let split = read.terms.as_ref().zip(n.terms.as_ref()).and_then(|(a, n)| traction(&shape, a, n).ok());
    let parts = split.map_or_else(|| (super::short(normal_part), super::short(shear_part)), |t| (number_text(&t.normal), number_text(&t.shear)));
    let point = (most - least).abs() <= 1e-12 * most.abs().max(least.abs());

    let mut out = Scene::new("モールの円（横: 法線応力 σₙ・縦: せん断応力 τ）");
    out.note(format!("主応力 {}。引張が正、圧縮が負", (0..s.d).map(|k| format!("σ{} = {}", ["₁", "₂", "₃"][k], text(k))).collect::<Vec<_>>().join("、")));
    out.note(format!("最大せん断 τ_max = (σ₁ − σ{})/2 = {max_shear}", if s.d == 2 { "₂" } else { "₃" }));
    out.note(format!("{}: 法線成分 σₙ = {}、せん断成分 τ = {}", n.text, parts.0, parts.1));
    out.note(match (point, s.d) {
        (true, _) => format!("静水圧だけなので、円は 1 点 ({}, 0) につぶれます（どの面でも、せん断は 0）", text(0)),
        (false, 2) => "n を θ 回すと、円の上の点は逆の向きに 2θ 回ります。τ は n を 90° 回した向きの成分".into(),
        (false, _) => "どの面の点も、いちばん大きい円の中で、小さい 2 つの円の外にあります。τ は大きさ".into(),
    });
    if !row.draw {
        return Ok(Shaped::Scene(out));
    }
    draw(row, &mut out, &s, &n.n, &values, (normal_part, shear_part));
    Ok(Shaped::Scene(out))
}

fn draw(row: &Row, out: &mut Scene, s: &Stress, n: &[f64], values: &[f64], now: (f64, f64)) {
    let (most, least) = (values[0], values[s.d - 1]);
    let (c, r) = (0.5 * (most + least), 0.5 * (most - least));
    let reach = if r > 0.0 { r } else { most.abs().max(1.0) };
    // τ = 0 の線
    out.line(Layer::new(Role::Faint, &[place(row, (c - 1.3 * reach).min(0.0), 0.0), place(row, (c + 1.3 * reach).max(0.0), 0.0)]));
    out.line(Layer::new(Role::Main, &circle(row, c, r, false)));
    if s.d == 3 {
        for k in 0..2 {
            out.line(Layer::new(Role::Main, &circle(row, 0.5 * (values[k] + values[k + 1]), 0.5 * (values[k] - values[k + 1]), false)).tone(k as u8 + 1));
        }
    }
    let names = ["σ₁", "σ₂", "σ₃"];
    out.point(Layer::new(Role::Result, &values.iter().map(|v| place(row, *v, 0.0)).collect::<Vec<_>>()));
    for (k, v) in values.iter().enumerate() {
        out.labels.push(Label { at: place(row, *v, 0.0), text: names[k].into(), role: Role::Result });
    }
    if r > 0.0 {
        out.point(Layer::new(Role::Aux, &[place(row, c, r)]));
        out.labels.push(Label { at: place(row, c, r), text: "τ_max".into(), role: Role::Aux });
    }
    // 中心から今の面の点へ
    let arm = out.line(Layer::new(Role::Aux, &[place(row, c, 0.0), place(row, now.0, now.1)]));
    let dot = out.point(Layer::new(Role::Closed, &[place(row, now.0, now.1)]));
    if s.d == 2 {
        // ▶: 面の向きを、今の向きから半回転（円の上の点は 1 周）
        let from = n[1].atan2(n[0]);
        let (mut arms, mut dots, mut times, mut texts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut normals, mut shears) = (Vec::new(), Vec::new());
        for k in 0..=STEPS {
            let turn = std::f64::consts::PI * k as f64 / STEPS as f64;
            let t = from + turn;
            let (x, y) = s.at(&[t.cos(), t.sin()]);
            arms.extend(place(row, c, 0.0).into_iter().chain(place(row, x, y)));
            dots.extend(place(row, x, y));
            let degrees = turn.to_degrees();
            times.push(degrees);
            texts.push(format!("n を {}° 回す → 点は {}° 回る（σₙ = {}、τ = {}）", super::short(degrees), super::short(2.0 * degrees), super::short(x), super::short(y)));
            normals.push(x);
            shears.push(y);
        }
        out.graphs.push(MiniSeries {
            title: "n を回した角（度）と、面に働く力の成分".into(),
            xs: times.clone(),
            series: vec![Series { name: "σₙ".into(), ys: normals }, Series { name: "τ".into(), ys: shears }],
            log: [false, false],
            follow: Follow::Frames,
        });
        let tracks = vec![Track { target: Target::Lines(arm), part: Part::All, data: arms }, Track { target: Target::Points(dot), part: Part::All, data: dots }];
        out.frames = Some(Frames { name: "n の角".into(), times, at: 0, tracks, texts });
    }
    let half = 1.4 * reach;
    out.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [c, 0.0, 0.0, half] } else { [c, 0.0, 0.0, half] }) });
}
