//! 構造定数で決めた積の行（[`crate::products`]）の答えと絵。答えは `products/say.rs` が決めたもので、ここは描くだけ。
//!
//! | 行 | 図 |
//! |---|---|
//! | 積の決め方 | 積の表。左の見出しの元に、上の見出しの元を右から掛けた値。法則が壊れる組を囲む |
//! | 括弧積 $[e_i,e_j]$ | 同じ表。升は [左, 上] |
//! | $e^2=pe+q$ と、その元 | 平面 $(a,b)$ ＝ 元 $a+be$。共役と掛けて 0 になる直線（零因子）と、1・−1 になる曲線、元の矢印 |

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::products::table::Table;
use crate::products::Picture;
use crate::scene::{Arrow, Label, Layer, Role, Scene, BREAK, P3};

/// 字を書く表の行の数（図だけの限り。計算には限りが無い）
const SHOWN: usize = 64;
/// 平面の線の端
const FAR: f64 = 60.0;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::products::shown(row.source) else { return Ok(Shaped::No) };
    crate::exterior::mark(&s.uses);
    if let Some(n) = &s.name {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if row.draw {
        match &s.picture {
            Some(Picture::Table(t, marks)) => table(t, marks, row.params, &mut out),
            Some(Picture::Plane(rule, at)) => plane(row, rule, at.as_deref(), &mut out),
            None => {}
        }
    }
    Ok(Shaped::Scene(out))
}

fn table(t: &Table, marks: &[(usize, usize)], params: &Params, out: &mut Scene) {
    let n = t.dim();
    if n > SHOWN {
        return out.note(format!("表の図は、基底が {SHOWN} 個までのときに描きます"));
    }
    let now = t.map(|c| crate::exact::vanish::at_sliders(c, params)).unwrap_or_else(|| t.clone());
    let names: Vec<String> = t.names.iter().map(|x| x[0].clone()).collect();
    let texts: Vec<String> = (0..n * n).map(|p| now.product(p / n, p % n).map_or("未定".into(), |v| crate::products::written(&now, &v))).collect();
    let marks: Vec<[u32; 2]> = marks.iter().map(|(i, j)| [*i as u32, *j as u32]).collect();
    crate::structure::draw::worded_table(out, &names, &texts, &marks);
    out.note("図は積の表: 左の見出しの元に、上の見出しの元を右から掛けた値。同じ色は同じ値");
}

fn now(t: &Term, params: &Params) -> Option<f64> {
    let t = crate::exact::vanish::at_sliders(t, params).filter(Term::is_number)?;
    crate::exact::ball::eval(&t, 80).ok().map(|b| b.to_f64().0).filter(|v| v.is_finite())
}

/// 元 $a+be$ の平面
fn plane(row: &Row, [p, q]: &[Term; 2], at: Option<&[Term]>, out: &mut Scene) {
    let (Some(p), Some(q)) = (now(p, row.params), now(q, row.params)) else { return };
    // 元と共役の積 N(a + be) = a² + pab − qb²
    let norm = |a: f64, b: f64| a * a + p * a * b - q * b * b;
    let spot = |a: f64, b: f64| -> P3 { row.place(&[a, b]) };
    if let Some(v) = at {
        if let (Some(a), Some(b)) = (now(&v[0], row.params), now(&v[1], row.params)) {
            out.arrows.push(Arrow { from: spot(0.0, 0.0), to: spot(a, b), role: Role::Main, tone: 0, tag: String::new() });
        }
        return;
    }
    let d = p * p + 4.0 * q;
    if d >= 0.0 {
        let mut lines = Vec::new();
        let roots = if d == 0.0 { vec![-p / 2.0] } else { vec![(-p + d.sqrt()) / 2.0, (-p - d.sqrt()) / 2.0] };
        for a in roots {
            let r = FAR / a.hypot(1.0);
            lines.extend([spot(-a * r, -r), spot(a * r, r), BREAK]);
        }
        out.line(Layer::new(Role::Main, &lines).named("0 になる直線"));
    } else {
        out.points.push(Layer::new(Role::Main, &[spot(0.0, 0.0)]));
    }
    for (sign, role, name) in [(1.0, Role::Result, "1 になる所"), (-1.0, Role::Aux, "−1 になる所")] {
        let mut line: Vec<P3> = Vec::new();
        for k in 0..=1440 {
            let t = f64::from(k) / 1440.0 * std::f64::consts::TAU;
            let v = norm(t.cos(), t.sin()) * sign;
            if v * FAR * FAR > 1.0 {
                let r = v.sqrt().recip();
                line.push(spot(r * t.cos(), r * t.sin()));
            } else if line.last().is_some_and(|x| !x[0].is_nan()) {
                line.push(BREAK);
            }
        }
        if line.iter().any(|x| !x[0].is_nan()) {
            out.line(Layer::new(role, &line).named(name));
        }
    }
    for (a, b, t) in [(1.0, 0.0, "1"), (0.0, 1.0, "e")] {
        out.labels.push(Label { at: spot(a, b), text: t.into(), role: Role::Aux });
    }
    out.note("図の横は a、縦は b。線は、元 a + be と共役の積が 0・1・−1 になる所");
}

/// 右下の式
pub(crate) fn report(source: &str) -> Option<Report> {
    let s = crate::products::shown(source)?;
    let Some(latex) = s.latex else { return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into()))) };
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec!["積の表と、線形性"];
    Some(rep)
}
