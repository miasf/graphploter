//! 姉妹の曲面: $S=\operatorname{Re}\bigl(e^{-i\theta}\Phi(\zeta)\bigr)$ の行に、面の上の 2 本の線（$u$ の線と $v$ の線）と、その長さを、
//! 回す前（$\theta=0$）の同じ線と並べて出す。
//!
//! 今の面は行の図のまま。その上に 2 本の線を太く引き、横に、回す前の面を同じ格子の線だけで並べて、同じ線を同じ色で引く。
//! つまんだ点を動かすと、4 本とも動く。
//!
//! 長さが変わらないわけ: $\zeta=u+iv$、$\mathbf r=\operatorname{Re}(e^{i\varphi}\Phi)$ とすると
//! $E-G=\operatorname{Re}(e^{2i\varphi}\,\Phi'\cdot\Phi')$、$F=-\frac12\operatorname{Im}(e^{2i\varphi}\,\Phi'\cdot\Phi')$、$E+G=\lVert\Phi'\rVert^2$。
//! だから共役を付けない $\Phi'\cdot\Phi'$ が 0 なら、$E,F,G$ は回しても同じで、$\mathbf r_{uu}+\mathbf r_{vv}=0$ と合わせて平均曲率も 0。
//! $\Phi'\cdot\Phi'=0$ は式のまま示し（$\zeta$ が実数の所で 0 なら、正則なので全部で 0）、示せなければ数値と書く

use super::super::Row;
use super::turn::{split, Angle, Rotor};
use crate::complex_rows::time::shown;
use crate::complex_rows::{sym, term_of};
use crate::diff::diff;
use crate::eval::Program;
use crate::exact::assume::Props;
use crate::exact::{diff as symbolic, term, vanish};
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Follow, InputPoint, Label, Layer, MiniSeries, Role, Scene, Series, Write, BREAK, P3};
use num_complex::Complex64 as C;

/// 線を引く範囲の半分・線の点の数
const HALF: f64 = 0.75;
const POINTS: usize = 96;
/// 並べる面の範囲の半分と、格子の線の数・間隔
const WIDE: f64 = 1.25;
const LINES: usize = 9;

/// 正則な $\Phi$ の成分（文字は `#u`・`#v`）と、その導関数・2 階の導関数
struct Sheet {
    value: Vec<Program>,
    slope: Vec<Program>,
    bend: Vec<Program>,
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

/// 中身の文字: 複素数 1 つか、u と v
enum Letters {
    One(String),
    Two(String, String),
}

fn letters(inner: &[Expr], row: &Row) -> Option<Letters> {
    let mut names = Vec::new();
    inner.iter().for_each(|e| e.collect_vars(&mut names));
    names.retain(|n| !row.params.contains_key(n));
    names.sort();
    match names.as_slice() {
        [a] => Some(Letters::One(a.clone())),
        [a, b] => Some(Letters::Two(a.clone(), b.clone())),
        _ => None,
    }
}

/// 行が、この形か
pub(super) fn read(row: &Row) -> Option<Rotor> {
    // 宣言 ζ ∈ ℂ のある行は、実の媒介変数の文に書き直してあるので、書いてあった文で
    let written = crate::declare::original_line(row.source);
    let rotor = super::turn::body(written.as_deref().unwrap_or(row.source)).and_then(|e| split(&e, row))?;
    (rotor.inner.len() == 3 && letters(&rotor.inner, row).is_some()).then_some(rotor)
}

fn at(p: &[Program], u: f64, v: f64) -> Vec<C> {
    p.iter()
        .map(|p| {
            let mut out = [C::default()];
            p.eval_batch(&[&[u], &[v]], &mut out);
            out[0]
        })
        .collect()
}

fn real(v: &[C], e: C) -> [f64; 3] {
    [0, 1, 2].map(|k| (e * v[k]).re)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Sheet {
    fn new(inner: &[Expr], row: &Row) -> Result<(Sheet, [String; 2]), String> {
        let zeta = Expr::Bin(BinOp::Add, Box::new(var("#u")), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(var("#v")))));
        let (put, names): (Vec<Expr>, [String; 2]) = match letters(inner, row).ok_or("中身の文字は、ζ 1 つか、u と v にしてください")? {
            Letters::One(z) => {
                let own = crate::expand::screen_name(&z);
                (inner.iter().map(|e| e.substitute(&|n| (n == z).then(|| zeta.clone()))).collect(), [format!("Re {own}"), format!("Im {own}")])
            }
            Letters::Two(u, v) => (inner.iter().map(|e| e.substitute(&|n| if n == u { Some(var("#u")) } else if n == v { Some(var("#v")) } else { None })).collect(), [crate::expand::screen_name(&u), crate::expand::screen_name(&v)]),
        };
        let make = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(e, &["#u", "#v"], row.params).map_err(|e| e.to_string())?;
            crate::expand::note_params(p.used_params());
            Ok(p)
        };
        let du: Vec<Expr> = put.iter().map(|e| diff(e, "#u")).collect::<Result<_, _>>()?;
        let duu: Vec<Expr> = du.iter().map(|e| diff(e, "#u")).collect::<Result<_, _>>()?;
        let dv: Vec<Program> = put.iter().map(|e| diff(e, "#v").and_then(|e| make(&e))).collect::<Result<_, _>>()?;
        let all = |v: &[Expr]| v.iter().map(make).collect::<Result<Vec<_>, _>>();
        let sheet = Sheet { value: all(&put)?, slope: all(&du)?, bend: all(&duu)? };
        // u + iv の正則な式か（コーシー・リーマンの方程式 ∂_v = i ∂_u）
        for k in 0..24 {
            let (u, v) = ((k as f64 * 0.618_033_988_7).fract() * 2.6 - 1.3, (k as f64 * 0.414_213_562_3).fract() * 2.4 - 1.2);
            let (a, b) = (at(&sheet.slope, u, v), at(&dv, u, v));
            if a.iter().zip(&b).any(|(a, b)| a.is_finite() && b.is_finite() && (a * C::new(0.0, 1.0) - b).norm() > 1e-7 * (1.0 + a.norm())) {
                return Err("中身が u + iv の正則な式ではないので、姉妹の曲面の族になりません".into());
            }
        }
        Ok((sheet, names))
    }

    /// 線の長さ（シンプソンの公式）
    fn length(&self, e: C, center: [f64; 2], along: usize) -> f64 {
        let h = 2.0 * HALF / POINTS as f64;
        (0..=POINTS)
            .map(|k| {
                let s = -HALF + h * k as f64;
                let (u, v) = if along == 0 { (center[0] + s, center[1]) } else { (center[0], center[1] + s) };
                // v の向きの導関数は i を掛けたもの
                let e = if along == 0 { e } else { e * C::new(0.0, 1.0) };
                let d = real(&at(&self.slope, u, v), e);
                let w = if k == 0 || k == POINTS { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 };
                w * dot(d, d).sqrt()
            })
            .sum::<f64>()
            * h
            / 3.0
    }

    fn line(&self, e: C, center: [f64; 2], along: usize, half: f64) -> Vec<[f64; 3]> {
        (0..=POINTS)
            .map(|k| {
                let s = -half + 2.0 * half * k as f64 / POINTS as f64;
                let (u, v) = if along == 0 { (center[0] + s, center[1]) } else { (center[0], center[1] + s) };
                real(&at(&self.value, u, v), e)
            })
            .collect()
    }

    /// 平均曲率の大きさの最大（格子の点で）
    fn mean(&self, e: C) -> f64 {
        let mut most = 0.0f64;
        for j in 0..11 {
            for k in 0..11 {
                let (u, v) = (-1.31 + 0.26 * j as f64, -1.27 + 0.253 * k as f64);
                let (d, b) = (at(&self.slope, u, v), at(&self.bend, u, v));
                let i = C::new(0.0, 1.0);
                let (ru, rv, ruu, ruv) = (real(&d, e), real(&d, e * i), real(&b, e), real(&b, e * i));
                let n = [ru[1] * rv[2] - ru[2] * rv[1], ru[2] * rv[0] - ru[0] * rv[2], ru[0] * rv[1] - ru[1] * rv[0]];
                let size = dot(n, n).sqrt();
                if !(size > 1e-6) {
                    continue;
                }
                let (l, m) = (dot(ruu, n) / size, dot(ruv, n) / size);
                // r_vv = −r_uu
                let h = (l * dot(rv, rv) - 2.0 * m * dot(ru, rv) - l * dot(ru, ru)) / (2.0 * size * size);
                most = most.max(h.abs());
            }
        }
        most
    }
}

/// $\Phi'\cdot\Phi'$ が恒等的に 0 と示せるか
fn isotropic(inner: &[Expr], row: &Row) -> Option<bool> {
    // 正則なので、実数の所（v = 0）で 0 なら全部で 0
    let put: Vec<Expr> = match letters(inner, row)? {
        Letters::One(z) => inner.iter().map(|e| e.substitute(&|n| (n == z).then(|| var("u")))).collect(),
        Letters::Two(u, v) => inner.iter().map(|e| e.substitute(&|n| if n == u { Some(var("u")) } else if n == v { Some(Expr::Num(0.0)) } else { None })).collect(),
    };
    let squares = put
        .iter()
        .map(|e| {
            let t = term_of(e, &[("u", sym("u"), Props::REAL)], row.params).ok()?;
            let d = symbolic::diff(&t, "u").ok()?;
            Some(term::mul(vec![d.clone(), d]))
        })
        .collect::<Option<Vec<_>>>()?;
    let sum = term::add(squares);
    Some(vanish::vanishes(&sum) || vanish::vanishes(&crate::exact::commands::expand(&sum)))
}

fn number(v: f64) -> String {
    shown(C::new(v, 0.0))
}

pub(super) fn draw(row: &Row, rotor: &Rotor) -> Result<Scene, String> {
    let angle = Angle::of(&rotor.angle, row)?;
    if !angle.slider {
        return Err(format!("回す角 {} をスライダーにすると、長さを並べられます", angle.name()));
    }
    let (sheet, names) = Sheet::new(&rotor.inner, row)?;
    let name = angle.name();
    let turned = |phi: f64| C::new(phi.cos(), phi.sin());
    let (now, first) = (turned(angle.now(row)), C::new(1.0, 0.0));
    let center = [row.settings.number("facex", 0.0), row.settings.number("facey", 0.0)];
    let mut s = Scene::default();
    let place = |p: [f64; 3]| row.place(&p);
    // 並べる面は、2 つの面の幅の分だけ横へ
    let coords: Vec<[f64; 2]> = (0..LINES).map(|k| -WIDE + 2.0 * WIDE * k as f64 / (LINES - 1) as f64).map(|c| [c, c]).collect();
    let mesh = |e: C| -> Vec<Vec<[f64; 3]>> { coords.iter().flat_map(|c| [sheet.line(e, [0.0, c[1]], 0, WIDE), sheet.line(e, [c[0], 0.0], 1, WIDE)]).collect() };
    let old = mesh(first);
    let reach = |m: &[Vec<[f64; 3]>], sign: f64| m.iter().flatten().map(|p| sign * p[0]).filter(|x| x.is_finite()).fold(0.0, f64::max).min(1e3);
    // 今の面の右の端は、どの角でも入る幅にして、回しても並べた面が動かないように
    let right = (0..8).map(|k| reach(&mesh(turned(std::f64::consts::TAU * k as f64 / 8.0)), 1.0)).fold(0.0, f64::max);
    let shift = right + reach(&old, -1.0) + 0.6;
    let aside = |p: [f64; 3]| place([p[0] + shift, p[1], p[2]]);
    let mut grid: Vec<P3> = Vec::new();
    for l in &old {
        grid.extend(l.iter().map(|p| aside(*p)));
        grid.push(BREAK);
    }
    s.line(Layer::new(Role::Aux, &grid).named(&format!("回す前の面（{name} = 0 にあたる Re Φ）を、横に並べたもの")));
    let mut words = Vec::new();
    for (k, letter) in names.iter().enumerate() {
        let tone = k as u8 + 1;
        let (a, b) = (sheet.line(now, center, k, HALF), sheet.line(first, center, k, HALF));
        let (la, lb) = (sheet.length(now, center, k), sheet.length(first, center, k));
        s.line(Layer::new(Role::Result, &a.iter().map(|p| place(*p)).collect::<Vec<_>>()).tone(tone).named(&format!("{letter} の線")));
        s.line(Layer::new(Role::Result, &b.iter().map(|p| aside(*p)).collect::<Vec<_>>()).tone(tone));
        // 2 本の札が重ならないように、逆の端に
        let tip = if k == 0 { POINTS } else { 0 };
        s.labels.push(Label { at: place(a[tip]), text: format!("長さ {}", number(la)), role: Role::Result });
        s.labels.push(Label { at: aside(b[tip]), text: format!("長さ {}", number(lb)), role: Role::Result });
        words.push(format!("{letter} の線は {}（回す前 {}）", number(la), number(lb)));
    }
    // つまむ点
    let spot = |e: C| real(&at(&sheet.value, center[0], center[1]), e);
    let slope = |k: usize| {
        let d = real(&at(&sheet.slope, center[0], center[1]), if k == 0 { now } else { now * C::new(0.0, 1.0) });
        let q = dot(d, d);
        place(if q > 1e-12 { d.map(|x| x / q) } else { [0.0; 3] })
    };
    s.point(Layer::new(Role::Result, &[place(spot(now)), aside(spot(first))]).named("線の交わる点（つまめます）"));
    let slide = |k: usize, key: &str| Write::Slide { key: key.into(), value: center[k], slope: slope(k), range: (-WIDE + HALF, WIDE - HALF), around: false };
    s.handles.push(InputPoint { at: place(spot(now)), write: [slide(0, "facex"), slide(1, "facey"), Write::None], within: None });
    // 回す角ごとの長さ
    let xs: Vec<f64> = (0..=48).map(|k| std::f64::consts::PI * k as f64 / 48.0).collect();
    let series = (0..2).map(|k| Series { name: format!("{} の線", names[k]), ys: xs.iter().map(|x| sheet.length(turned(*x), center, k)).collect() }).collect();
    s.graphs.push(MiniSeries { title: "線の長さ（横は回した角）".into(), xs, series, log: [false, false], follow: Follow::At(angle.now(row).abs().rem_euclid(std::f64::consts::PI)) });
    s.note(format!("面の上の長さ: {}", words.join("、")));
    let flat = isotropic(&rotor.inner, row);
    // 式で示せなくても、数値で 0 でないことは言える
    let most = (0..24)
        .map(|k| {
            let d = at(&sheet.slope, (k as f64 * 0.618_033_988_7).fract() * 2.6 - 1.3, (k as f64 * 0.414_213_562_3).fract() * 2.4 - 1.2);
            d.iter().map(|c| c * c).sum::<C>().norm() / (1e-300 + d.iter().map(|c| c.norm_sqr()).sum::<f64>())
        })
        .filter(|v| v.is_finite())
        .fold(0.0, f64::max);
    s.note(match (flat, most < 1e-9) {
        (Some(true), _) => format!("Φ′·Φ′ = 0（共役なし。式のまま確かめた）なので、第一基本形は E = G = ½‖Φ′‖²、F = 0 で、{name} によりません"),
        (_, true) => format!("Φ′·Φ′ は調べた 24 点で 0（式では示せていません）。第一基本形が {name} によらないのは、数値での見立てです"),
        _ => format!("Φ′·Φ′ が 0 でないので、面の上の長さは {name} で変わります"),
    });
    let h = sheet.mean(now);
    s.note(match (flat, most < 1e-9) {
        (Some(true), _) => format!("成分は調和（r_uu + r_vv = 0）で、格子は等角なので、平均曲率はどの {name} でも 0"),
        (_, true) => format!("平均曲率は、調べた 121 点で 0（いちばん大きくて 約 {h:.0e}）"),
        _ => format!("平均曲率は 0 ではありません（調べた 121 点でいちばん大きくて 約 {}）", number(h)),
    });
    Ok(s)
}
