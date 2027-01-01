//! 曲線 $F(z,w)=0$（正則な多項式・文字 2 つ）の、代数で決まる見せ方。
//!
//! | 見せ方 | 図 |
//! |---|---|
//! | `parts` 既約な成分 | $\mathbb C$ の上の既約な因子ごとの面を、色を変えて（因数分解は [`crate::varieties::factor`]） |
//! | `normal` 法線 | 点での $\nabla\operatorname{Re}F$・$\nabla\operatorname{Im}F$ と、それが張る法平面・接平面 |
//! | `cone` 接錐 | 原点の近くを $1/\varepsilon$ 倍した $\varepsilon^{-d}F(\varepsilon z,\varepsilon w)=0$ と、一番低い次数の部分 $F_d=0$ |

use fieldnum::trees::CollectTree as _;
use super::draw::{curve_sheets, faces, guess_at, length, named_point, Board};
use super::{decimal, number, ports, tuple, Target, ANGLE, SHRINK};
use crate::scene::{Arrow, Layer, Role, Scene};
use fieldnum::complex_zeros::poly::Poly;
use fieldnum::complex_zeros::{flat, settled, tangent, z, Field, Z};

/// 拡大の ε の初めの値
pub(super) const SHRINK_AT: f64 = 0.3;

/// 色の番号（1 から。成分が多ければ、同じ並びをくり返す）
fn tone(k: usize) -> u8 {
    (k % 6) as u8 + 1
}

fn poly_of(p: &crate::varieties::field::Poly<num_complex::Complex64>) -> Poly {
    Poly::new(p.n, p.t.iter().map(|(e, c)| (e.clone(), z(c.re, c.im))))
}

pub(super) fn parts(b: &Board, t: &Target) -> Scene {
    let mut out = Scene::new("零点の集合の、ℂ の上の既約な成分");
    let blank = |out: &mut Scene, why: &str| {
        out.note(format!("既約な成分: {why}"));
        out.note("因数分解: なし");
    };
    let Some(f) = t.exact.as_ref().filter(|_| t.n() == 2) else {
        blank(&mut out, "係数が有理数の、文字 2 つの多項式の等式で使えます");
        return out;
    };
    let Some(v) = crate::varieties::factor::factors(f) else {
        blank(&mut out, "因数分解の計算が大きすぎて、求められませんでした");
        return out;
    };
    let names = t.faces();
    let (total, over_r, over_q) = (v.iter().map(|r| r.over_c).sum::<usize>(), v.iter().map(|r| r.over_r).sum::<usize>(), v.len());
    let mut k = 0;
    for r in &v {
        for p in &r.parts {
            let name = match &p.exact {
                Some(e) => format!("{} = 0", crate::varieties::pieces::text(&crate::varieties::pieces::leading(e), &names)),
                None => format!("{} = 0 の因子 {}", ports::plain(&r.poly, &t.vars), k + 1),
            };
            let name = if p.times > 1 { format!("{name}（{} 重）", p.times) } else { name };
            let made = curve_sheets(b, &poly_of(&p.near));
            out.fill(Layer::new(Role::Main, &faces(b, &made.parts.concat())).tone(tone(k)).sheets(4).named(&name));
            k += 1;
        }
    }
    out.note(if total == 1 { "既約な成分: 1 個（ℂ の上でも、これより次数の低い式の積には書けない。厳密）".to_string() } else { format!("既約な成分: {total} 個を、色を変えて描いた（ℂ の上の因数分解。厳密）") });
    out.note(format!("因数分解: {}。既約な因子の数は、重なりを除いて ℚ の上 {over_q} 個・ℝ の上 {over_r} 個・ℂ の上 {total} 個", ports::plain(f, &t.vars)));
    out
}

pub(super) fn normal(b: &Board, t: &Target) -> Scene {
    let mut out = Scene::new("複素の零点の集合の、点での法平面と接平面");
    let f = t.field();
    if t.n() != 2 || !f.holomorphic() {
        out.note("点: この見せ方は、z̄ や |z| を使わない、複素数 2 つの式 F(z, w) = 0 だけです");
        out.note("勾配: なし");
        out.note("向き: なし");
        return out;
    }
    let s = curve_sheets(b, super::draw::solver(t));
    out.fill(Layer::new(Role::Main, &faces(b, &s.parts.concat())).sheets(4).named("零点の集合"));
    let Some(p) = settled(f, &guess_at(b, t.n())) else {
        out.note("点: ⚙ の点の近くに、零点を見つけられなかった");
        out.note("勾配: なし");
        out.note("向き: なし");
        return out;
    };
    out.note(format!("点: {}（⚙ の点にいちばん近いあたりの零点。近似）", named_point(t, &p)));
    let g = f.slopes(&p);
    // 正則なので ∇Re F = (Re F_z, −Im F_z, …)、∇Im F = (Im F_z, Re F_z, …)
    let re: Vec<f64> = g.own.iter().flat_map(|c| [c.re, -c.im]).collect();
    let im: Vec<f64> = g.own.iter().flat_map(|c| [c.im, c.re]).collect();
    let row = |v: &[f64]| tuple(v.iter().map(|x| decimal((x * 1e6).round() / 1e6)));
    out.note(format!("勾配（Re z, Im z, Re w, Im w の順）: ∇Re F = {}, ∇Im F = {}", row(&re), row(&im)));
    let spot = b.at(&p);
    out.handles.extend(b.handle(spot, &|c| (c < 4).then_some(c)));
    let Some(ways) = tangent::tangents(f, &p) else {
        out.point(Layer::new(Role::Warn, &[spot]));
        out.note("向き: dF = 0 の点なので、2 つの勾配は法平面を張らない（接平面も 1 つに決まらない）");
        return out;
    };
    out.point(Layer::new(Role::Closed, &[spot]));
    let long = 0.4 * b.half;
    let base = flat(&p);
    let unit = |v: &[f64]| { let n = length(v); v.iter().map(|x| x / n).collect::<Vec<f64>>() };
    let (re, im) = (unit(&re), unit(&im));
    let corner = |u: &[f64], v: &[f64], a: f64, c: f64| b.put(&base.iter().enumerate().map(|(k, x)| x + long * (a * u[k] + c * v[k])).collect::<Vec<_>>());
    let square = |u: &[f64], v: &[f64]| { let q = [corner(u, v, -1.0, -1.0), corner(u, v, 1.0, -1.0), corner(u, v, 1.0, 1.0), corner(u, v, -1.0, 1.0)]; [q[0], q[1], q[2], q[0], q[2], q[3]] };
    let angle = b.row.settings.number(ANGLE, 0.0);
    if let Some(u) = ways.way(if angle.is_finite() { angle } else { 0.0 }) {
        let v = tangent::turned(&u);
        out.fill(Layer::new(Role::Main, &square(&u, &v)).tone(1).named("接平面"));
        let most = [&u, &v].iter().flat_map(|a| [&re, &im].map(|c| a.iter().zip(c.iter()).map(|(x, y)| x * y).sum::<f64>().abs())).fold(0.0, f64::max);
        out.note(format!("向き: 法平面（2 つの勾配が張る面）と接平面は直交する（接ベクトルと勾配の内積は、どれも {}）。∇Re F と ∇Im F は直交し、長さは等しい", if most < 1e-9 { "0（丸めの範囲）".into() } else { decimal(most) }));
    } else {
        out.note("向き: 接ベクトルを求められなかった");
    }
    out.fill(Layer::new(Role::Main, &square(&re, &im)).tone(2).named("法平面"));
    for (v, tag) in [(&re, "∇Re F"), (&im, "∇Im F")] {
        let to = b.put(&base.iter().zip(v).map(|(x, y)| x + long * y).collect::<Vec<_>>());
        out.arrows.push(Arrow { role: Role::Main, tone: 2, from: spot, to, tag: tag.into() });
    }
    out
}

pub(super) fn cone(b: &Board, t: &Target) -> Scene {
    let mut out = Scene::new("原点の近くを拡大した零点の集合と、接錐");
    let none = |out: &mut Scene, why: String| {
        out.note(why);
        out.note("拡大: なし");
    };
    let Some(f) = t.poly.as_ref().filter(|_| t.n() == 2) else {
        none(&mut out, "接錐: 複素数 2 つの多項式の等式で使えます".into());
        return out;
    };
    let size = |e: &[u32]| e.iter().sum::<u32>();
    let d = f.terms.iter().map(|(e, _)| size(e)).min().unwrap_or(0);
    if d == 0 {
        none(&mut out, format!("接錐: 原点での値が {} なので、原点は零点の集合の点ではありません", number(f.value(&[Z::ZERO, Z::ZERO]))));
        return out;
    }
    let eps = b.row.settings.number(SHRINK, SHRINK_AT);
    let eps = if eps.is_finite() && eps >= 0.0 { eps } else { SHRINK_AT };
    let low = Poly::new(2, f.terms.iter().filter(|(e, _)| size(e) == d).cloned());
    let near = Poly::new(2, f.terms.iter().map(|(e, c)| (e.clone(), c.scale(eps.powi((size(e) - d) as i32)))));
    out.fill(Layer::new(Role::Main, &faces(b, &curve_sheets(b, &near).parts.concat())).tone(1).sheets(4).named("拡大した零点の集合 ε⁻ᵈF(εz, εw) = 0"));
    out.fill(Layer::new(Role::Main, &faces(b, &curve_sheets(b, &low).parts.concat())).tone(2).sheets(4).named("接錐（一番低い次数の部分 = 0）"));
    out.point(Layer::new(Role::Closed, &[b.at(&[Z::ZERO, Z::ZERO])]));
    let names = t.faces();
    let text = match &t.exact {
        Some(p) => { let m = crate::exact::mpoly::MPoly { n: 2, t: p.t.iter().filter(|(e, _)| size(e) == d).map(|(e, c)| (e.clone(), c.clone())).collect_tree().into() }; ports::plain(&m, &t.vars) }
        None => format!("{d} 次の部分"),
    };
    out.note(format!("接錐: 一番低い次数 d = {d} の部分 {text} = 0{}", if d == 1 { "（原点での接平面）" } else { "" }));
    out.note(format!("拡大: ε = {} で、ε^(−{d})F(ε{}, ε{}) = 0 の面。ε を 0 に近づけると、係数は接錐の式に近づく（ε = 0 では同じ式）", decimal(eps), names[0], names[1]));
    out
}
