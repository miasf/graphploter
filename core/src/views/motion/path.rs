//! 経路の変形: つまみ $s$ で動く経路 $\gamma_s=(1-s)\gamma_0+s\gamma_1$ の上の積分 $\int_{\gamma_s}f\,dz$ の行に、
//! $s=0$・$s=1$ の経路と、掃いた所・極・いちばん近い極までの距離を並べ、$s$ ごとの積分の値・長さ・距離を小さなグラフにする。
//!
//! - 経路は、スライダーの入った点の式と範囲なら何でもよい（$(1-s)\gamma_0+s\gamma_1$ でない動かし方も）。動かす文字は、経路の式に入っているスライダー
//!   （$\gamma_s$ の下付きの文字か $s$ を先に）
//! - 値は $s$ ごとに、行の積分をそのまま計算したもの。$f$ が正則なら、値の変わる所は、経路が特異点を越える所（合わせた輪の回転数の変わる $s$ を
//!   二分法で求める）だけ。$\bar z$ のように正則でなければ、少しずつ変わる
//! - 特異点は、掃いた範囲の点を種にして見つけたもの（[`crate::contour::singularities`]）だけを書く

use super::super::Row;
use crate::complex_rows::time::{cx, path_of, shown};
use crate::complex_rows::Page;
use crate::contour::{singularities, uses_nonholomorphic, SingularKind};
use crate::eval::{Params, Program};
use crate::expand::expand;
use crate::parser::Expr;
use crate::scene::{Follow, Label, Layer, MiniSeries, Role, Scene, Series, P3};
use fieldnum::complex_time::{winding, Cx};
use num_complex::Complex64 as C;

/// 描く線の点の数
const POINTS: usize = 720;
/// 小さなグラフの、s の数
const GRID: usize = 48;

/// 読んだ行
struct Reading {
    /// 動かすスライダー
    slider: String,
    /// 経路の点（文字は t とスライダー）
    curve: Program,
    range: [f64; 2],
    /// 積分の全体
    integral: Expr,
    /// 中身（文字は z）
    body: Expr,
}

fn find(e: &Expr) -> Option<Vec<Expr>> {
    let found = std::cell::RefCell::new(None);
    e.rewrite(&|x| match x {
        Expr::Op { op, args } if op == "intset" && args.len() >= 3 && matches!(&args[args.len() - 2], Expr::Op { op, .. } if op == "mode:d_z") => {
            found.borrow_mut().get_or_insert(args.clone());
            Some(x.clone())
        }
        _ => None,
    });
    found.into_inner()
}

/// 経路の上の複素積分の行か（文字の並びだけを見る）
pub(super) fn reads(row: &Row) -> bool {
    row.source.contains("@intset(") && row.source.contains("{d_z}")
}

fn read(row: &Row) -> Result<Reading, String> {
    let usable = || "スライダーで動く経路の上の積分の行（γ_s(t) = (1−s)γ₀(t) + sγ₁(t) の ∫_{γ_s} f dz）で使えます".to_string();
    let e = crate::parser::parse_with(row.source, &crate::expand::names()).map_err(|_| usable())?;
    let args = find(&e).ok_or_else(usable)?;
    let defs = crate::expand::current_defs();
    let page = Page { lines: defs.views.lines().iter().map(|l| l.trim().to_string()).collect(), params: row.params };
    let parse = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string());
    let (point, letter, ends) = match (&args[0], args.len()) {
        (Expr::Var(n), 3) => {
            let (point, t, a, b) = path_of(n, &page).ok_or_else(usable)?;
            (parse(&point)?, t, [parse(&a)?, parse(&b)?])
        }
        (p, 4) => match &args[1] {
            Expr::Op { op, args: r } if op.starts_with("rel:") && r.len() == 3 => {
                let Expr::Var(t) = &r[1] else { return Err(usable()) };
                (p.clone(), t.clone(), [r[0].clone(), r[2].clone()])
            }
            _ => return Err(usable()),
        },
        _ => return Err(usable()),
    };
    let point = expand(&point, row.params)?;
    let mut names = Vec::new();
    point.collect_vars(&mut names);
    let sliders: Vec<&String> = names.iter().filter(|n| **n != letter && row.params.contains_key(*n)).collect();
    let slider = sliders.iter().find(|n| n.as_str() == "s").or(sliders.first()).ok_or_else(usable)?.to_string();
    let constant = |e: &Expr| -> Result<f64, String> {
        let v = value(&expand(e, row.params)?, row.params)?;
        if v.im == 0.0 && v.re.is_finite() { Ok(v.re) } else { Err("経路の範囲の端が、数になりません".into()) }
    };
    let range = [constant(&ends[0])?, constant(&ends[1])?];
    let curve = Program::compile_with(&point, &[&letter, &slider], row.params).map_err(|e| e.to_string())?;
    crate::expand::note_params(curve.used_params());
    crate::expand::note_params(std::slice::from_ref(&slider));
    let body = expand(&args[args.len() - 1], row.params)?;
    Ok(Reading { slider, curve, range, integral: Expr::Op { op: "intset".into(), args }, body })
}

fn value(e: &Expr, params: &Params) -> Result<C, String> {
    let p = Program::compile_with(e, &[], params).map_err(|e| e.to_string())?;
    let mut out = [C::default()];
    p.eval_batch(&[], &mut out);
    Ok(out[0])
}

/// π の簡単な倍数なら、その文
fn pretty(v: C) -> String {
    let one = |x: f64| -> Option<String> {
        if x.abs() < 1e-7 {
            return Some("0".into());
        }
        (1..=6).find_map(|q| {
            let p = x / std::f64::consts::PI * q as f64;
            ((p - p.round()).abs() < 1e-7 && p.abs() < 60.0 && p.round() != 0.0).then(|| {
                let n = p.round().abs();
                let sign = if p < 0.0 { "−" } else { "" };
                format!("{sign}{}π{}", if n == 1.0 { String::new() } else { n.to_string() }, if q == 1 { String::new() } else { format!("/{q}") })
            })
        })
    };
    match (one(v.re), one(v.im)) {
        (Some(a), Some(b)) if a == "0" && b == "0" => "0".into(),
        (Some(a), Some(b)) if a == "0" => match b.split_once('/') {
            Some((n, q)) => format!("{n}i/{q}"),
            None => format!("{b}i"),
        },
        (Some(a), Some(b)) if b == "0" => a,
        _ => format!("約 {}", shown(v)),
    }
}

impl Reading {
    fn points(&self, s: f64, n: usize) -> Vec<C> {
        let ts: Vec<f64> = (0..=n).map(|k| if k == n { self.range[1] } else { self.range[0] + (self.range[1] - self.range[0]) * k as f64 / n as f64 }).collect();
        let mut out = vec![C::default(); ts.len()];
        self.curve.eval_batch(&[&ts, &vec![s; ts.len()]], &mut out);
        out
    }

    /// s での積分の値（経路が特異点に当たるなどで決まらなければ None）
    fn at(&self, s: f64, params: &Params) -> Option<C> {
        let mut params = params.clone();
        params.insert(self.slider.clone(), C::new(s, 0.0));
        let e = expand(&self.integral, &params).ok()?;
        value(&e, &params).ok().filter(|v| v.re.is_finite() && v.im.is_finite())
    }

    /// $\gamma_s$ を進み、$\gamma_0$ を戻る輪が点を回る数
    fn turns(&self, s: f64, from: f64, p: C) -> Option<i64> {
        let ring: Vec<Cx> = self.points(s, POINTS).into_iter().chain(self.points(from, POINTS).into_iter().rev()).map(cx).collect();
        winding(&ring, cx(p))
    }
}

fn length(line: &[C]) -> f64 {
    line.windows(2).map(|w| (w[1] - w[0]).norm()).sum()
}

/// 折れ線の上の、点 `p` にいちばん近い点
fn closest(line: &[C], p: C) -> C {
    let foot = |a: C, b: C| {
        let d = b - a;
        let u = if d.norm_sqr() > 0.0 { (((p - a) * d.conj()).re / d.norm_sqr()).clamp(0.0, 1.0) } else { 0.0 };
        a + d * u
    };
    line.windows(2).map(|w| foot(w[0], w[1])).min_by(|a, b| (a - p).norm().total_cmp(&(b - p).norm())).unwrap_or(p)
}

fn number(v: f64) -> String {
    shown(C::new(v, 0.0))
}

pub(super) fn draw(row: &Row) -> Result<Scene, String> {
    let r = read(row)?;
    let now = row.params.get(&r.slider).map_or(0.0, |v| v.re);
    let name = crate::expand::screen_name(&r.slider);
    let place = |z: C| -> P3 { row.place(&[z.re, z.im, 0.0]) };
    let (first, last, line) = (r.points(0.0, POINTS), r.points(1.0, POINTS), r.points(now, POINTS));
    if [&first, &last, &line].iter().any(|l| l.iter().any(|z| !z.re.is_finite() || !z.im.is_finite())) {
        return Err(format!("経路の点の値が決まらない所があります（{name} = 0・{name} = 1・今の {name} の経路が要ります）"));
    }
    let mut s = Scene::new(format!("経路を {name} で動かしたときの積分（薄い線が {name} = 0 と {name} = 1、濃い線が今）"));
    // 掃いた範囲の格子（種と、うすい塗り）
    let sheet = |to: f64, rows: usize, cols: usize| -> Vec<C> { (0..=rows).flat_map(|k| r.points(to * k as f64 / rows as f64, cols)).collect() };
    let seeds = sheet(1.0, 16, 24);
    let scale = length(&first).max(length(&last)).max(1e-9);
    let holomorphic = !uses_nonholomorphic(&r.body, "z");
    let mut poles = if holomorphic { singularities(&r.body, "z", row.params, &seeds, scale).unwrap_or_default() } else { Vec::new() };
    let reach = seeds.iter().map(|z| z.norm()).fold(0.0, f64::max) + scale;
    poles.retain(|p| p.z.norm() <= reach);
    poles.sort_by(|a, b| a.z.re.total_cmp(&b.z.re).then(a.z.im.total_cmp(&b.z.im)));
    // 掃いた所
    if now != 0.0 {
        let cells: Vec<P3> = sheet(now, 24, 96).into_iter().map(place).collect();
        s.fill(Layer { grid: Some([97, 25]), ..Layer::new(Role::Aux, &cells) }.named(&format!("{name} = 0 から今までに通った所")));
    }
    let drawn = |l: &[C]| -> Vec<P3> { l.iter().map(|z| place(*z)).collect() };
    s.line(Layer::new(Role::Aux, &drawn(&first)).tone(1).named(&format!("{name} = 0 の経路")));
    s.line(Layer::new(Role::Aux, &drawn(&last)).tone(2).named(&format!("{name} = 1 の経路")));
    s.line(Layer::new(Role::Main, &drawn(&line)).named("今の経路"));
    let same = |a: C, b: C| (a - b).norm() <= 1e-9 * (1.0 + scale);
    let fixed = [0, POINTS].map(|k| same(first[k], last[k]) && same(first[k], line[k]));
    s.point(Layer::new(Role::Closed, &[place(line[0]), place(line[POINTS])]).named("始点と終点"));
    // 極と、いちばん近い極までの線
    let gap = |l: &[C]| poles.iter().map(|p| (closest(l, p.z) - p.z).norm()).fold(f64::INFINITY, f64::min);
    let near = poles.iter().map(|p| (p.z, closest(&line, p.z))).min_by(|a, b| (a.0 - a.1).norm().total_cmp(&(b.0 - b.1).norm()));
    if !poles.is_empty() {
        s.point(Layer::new(Role::Warn, &poles.iter().map(|p| place(p.z)).collect::<Vec<_>>()).named("特異点"));
        for p in &poles {
            s.labels.push(Label { at: place(p.z), text: format!("z = {}", shown(p.z)), role: Role::Warn });
        }
    }
    if let Some((p, q)) = near {
        s.line(Layer::new(Role::Result, &[place(p), place(q)]).named("いちばん近い特異点までの距離"));
    }
    // s ごとの値
    let (lo, hi) = (now.min(0.0), now.max(1.0));
    let xs: Vec<f64> = (0..=GRID).map(|k| lo + (hi - lo) * k as f64 / GRID as f64).collect();
    let values: Vec<Option<C>> = xs.iter().map(|x| r.at(*x, row.params)).collect();
    let part = |f: fn(&C) -> f64| values.iter().map(|v| v.as_ref().map_or(f64::NAN, f)).collect::<Vec<_>>();
    let follow = Follow::At(now);
    s.graphs.push(MiniSeries {
        title: format!("積分の値（横は {name}）"),
        xs: xs.clone(),
        series: vec![Series { name: "実部".into(), ys: part(|v| v.re) }, Series { name: "虚部".into(), ys: part(|v| v.im) }],
        log: [false, false],
        follow,
    });
    let lines: Vec<Vec<C>> = xs.iter().map(|x| r.points(*x, POINTS)).collect();
    let mut sizes = vec![Series { name: "長さ".into(), ys: lines.iter().map(|l| length(l)).collect() }];
    if !poles.is_empty() {
        sizes.push(Series { name: "いちばん近い特異点まで".into(), ys: lines.iter().map(|l| gap(l)).collect() });
    }
    s.graphs.push(MiniSeries { title: format!("長さと距離（横は {name}）"), xs: xs.clone(), series: sizes, log: [false, false], follow });
    // 説明（いつも 3 行）
    let here = r.at(now, row.params);
    let written = here.map_or("値なし（経路が特異点を通るか、値が決まりません）".to_string(), pretty);
    // 値の札は、特異点からいちばん離れた所に
    let clear = |z: C| poles.iter().map(|p| (p.z - z).norm()).fold(f64::INFINITY, f64::min);
    let spot = [2, 1, 3].map(|k| line[k * POINTS / 4]).into_iter().fold(line[POINTS / 2], |a, b| if clear(b) > 1.2 * clear(a) { b } else { a });
    s.labels.push(Label { at: place(spot), text: here.map_or("値なし".into(), pretty), role: Role::Result });
    s.labels = super::spaced(std::mem::take(&mut s.labels), row);
    s.note(format!(
        "{name} = {}: 積分は {written}、長さは 約 {}{}",
        number(now),
        number(length(&line)),
        near.map_or(String::new(), |(p, q)| format!("、いちばん近い特異点 z = {} まで 約 {}", shown(p), number((p - q).norm())))
    ));
    let mut crossed = Vec::new();
    for p in &poles {
        let turns = |x: f64| r.turns(x, lo, p.z);
        let list: Vec<(f64, i64)> = xs.iter().filter_map(|x| turns(*x).map(|n| (*x, n))).collect();
        for w in list.windows(2).filter(|w| w[0].1 != w[1].1) {
            let (mut a, mut b) = (w[0].0, w[1].0);
            for _ in 0..40 {
                let m = 0.5 * (a + b);
                match turns(m) {
                    Some(n) if n == w[0].1 => a = m,
                    Some(_) => b = m,
                    None => {
                        (a, b) = (m, m);
                        break;
                    }
                }
            }
            crossed.push((0.5 * (a + b), p, w[0].0, w[1].0));
        }
    }
    crossed.sort_by(|a, b| a.0.total_cmp(&b.0));
    s.note(if !holomorphic {
        "中身が正則でない（z̄・|z| など）ので、端を止めて動かしても、値は少しずつ変わります".to_string()
    } else if crossed.is_empty() {
        if poles.is_empty() { "動かす間に、特異点は見つかっていません".into() } else { "動かす間に、見つけた特異点を越えません".to_string() }
    } else {
        let one = |(x, p, a, b): &(f64, &crate::contour::Singularity, f64, f64)| {
            let what = match p.kind {
                SingularKind::Pole(m) => format!("{m} 位の極"),
                SingularKind::Other => "特異点".into(),
            };
            // 越える前と後の値の差（ほかの特異点を同じ所で越えるときは、合わせた差）
            let jump = r.at(*a, row.params).zip(r.at(*b, row.params)).map_or(String::new(), |(u, v)| if (v - u).norm() < 1e-7 { "。値は変わらない".into() } else { format!("。値は {} だけ変わる", pretty(v - u)) });
            format!("{name} = {} で{what} z = {} を越える{jump}", number(*x), shown(p.z))
        };
        crossed.iter().map(one).collect::<Vec<_>>().join("、")
    });
    s.note(match fixed {
        [true, true] => format!("始点 {} と終点 {} は止まっています{}", shown(line[0]), shown(line[POINTS]), if holomorphic { "。だから、特異点を越えない間は値が変わりません" } else { "" }),
        _ => format!("始点か終点が {name} で動きます（始点 {}、終点 {}）。端が動く分だけ、値も変わりえます", shown(line[0]), shown(line[POINTS])),
    });
    Ok(s)
}
