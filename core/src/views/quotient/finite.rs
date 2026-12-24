//! 有限集合の商 $A/R$（文書 36 の RG4）: 類の一覧と、類ごとの色の図。文は `{quotient}(A,R)`（`textbook/quotients.rs` が作る）。
//!
//! - A の要素を全部並べ、全部の組で $R$ を式のまま調べる（小数の近さでは決めない）。反射律・対称律・推移律のどれかが壊れていれば、
//!   壊れた組を示して断る。決められない組があれば、そう答える
//! - 図: 数直線の要素は軸の上の点、平面の要素はその場所の点。類ごとに色を変え、同じ類の要素を弧（平面では線）でつなぐ
//! - 集合の集合の文としては、類を書き並べた `⦃⦃1,4⦄,⦃2,5⦄⦄` と同じ（[`family`]）

use super::super::relation_points;
use super::super::set_of_sets::{matching, name_of, split};
use super::super::setmath::Num;
use super::super::table::number_text;
use super::super::{Row, Shaped};
use super::COLORS;
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};

/// 商の文の頭
pub(crate) const FINITE: &str = "{quotient}(";
/// 文に並べる類の数・図に字を書く要素の数
const SHOWN: usize = 12;
const LETTERED: usize = 60;
/// 弧を分ける数
const ARC: usize = 24;

type Point = Vec<Num>;

/// 商の文の、台と関係の文と、その後ろ
fn parts(text: &str) -> Option<(&str, &str, &str)> {
    let rest = super::super::set_of_sets::bare(text).strip_prefix(FINITE.strip_suffix('(')?)?;
    let end = matching(rest)?;
    let inner = &rest[1..end];
    let cut = split(inner, |c| c == ',');
    let rel = cut.last().filter(|_| cut.len() > 1)?;
    let set = inner[..inner.len() - rel.len()].trim_end().strip_suffix(',')?;
    Some((set.trim(), rel.trim(), &rest[end + 1..]))
}

/// 文の全体が、有限集合の商か
pub(crate) fn is_quotient(text: &str) -> bool {
    parts(text).is_some_and(|p| p.2.trim().is_empty())
}

struct Classes {
    points: Vec<Point>,
    /// 要素ごとの、類の番号
    class: Vec<usize>,
    count: usize,
}

fn expr(p: &Point) -> Vec<Expr> {
    p.iter().map(Num::expr).collect()
}

fn text(p: &Point) -> String {
    let v: Vec<String> = p.iter().map(|n| n.q.as_ref().map_or_else(|| number_text(n.v), |q| q.0.to_string().replace('-', "−"))).collect();
    if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
}

fn same(p: &[Num], q: &[Num]) -> bool {
    p.len() == q.len() && p.iter().zip(q).all(|(a, b)| a.cmp(b) == std::cmp::Ordering::Equal)
}

fn parse(t: &str) -> Result<SetE, String> {
    // ∼・≈ は、名前と同じに引ける関係の記号
    if crate::expand::relation_names().iter().any(|n| n == t) {
        return Ok(SetE::Named(t.into()));
    }
    crate::parser::parse_set(t, &crate::expand::names()).map_err(|e| e.to_string())
}

/// 関係を示す文字（断る文に出す）
fn sign(rel: &str) -> String {
    if name_of(rel).is_some() || rel.chars().count() == 1 { crate::relation::sign_text(rel) } else { "R".into() }
}

/// 類に分ける。同値関係でなければ、壊れた組を示した誤り
fn classes(set: &str, rel: &str) -> Result<Classes, String> {
    let params = crate::expand::sliders();
    crate::views::note_sliders(set, &params);
    crate::views::note_sliders(rel, &params);
    let carrier = parse(set)?;
    let relation = parse(rel)?;
    let points = relation_points(&carrier, &params).ok_or("商 A/R の A は、要素を全部並べられる有限集合にしてください")?;
    let n = points.len();
    let k = points.first().map_or(1, Vec::len);
    // 書き並べた関係 {(1, 1), (1, 2), …} は、一覧にあるか
    let listed = crate::relation::enumerate(&relation, &params).is_some().then(|| relation_points(&relation, &params)).flatten();
    if listed.as_ref().is_some_and(|l| l.iter().any(|p| p.len() != 2 * k)) {
        return Err(format!("関係 {} の組の成分の数が、集合の要素の成分の数（{k}）と合いません", sign(rel)));
    }
    let job = crate::timing::job();
    let mut holds = vec![false; n * n];
    for i in 0..n {
        for j in 0..n {
            let pair: Point = points[i].iter().chain(&points[j]).cloned().collect();
            holds[i * n + j] = match &listed {
                Some(l) => l.iter().any(|p| same(p, &pair)),
                None => {
                    let f = Formula::In(Expr::Tuple(expr(&pair)), relation.clone());
                    crate::relation::class::settled(&f, &params).ok_or_else(|| format!("数値では決められません（{} {} {} が成り立つか）", text(&points[i]), sign(rel), text(&points[j])))?
                }
            };
        }
        if job.out_of_time() {
            return Err(format!("要素の組が多く、時間内に全部は調べ切れませんでした（{} 個のうち {} 個まで）", n * n, (i + 1) * n));
        }
    }
    let on = |i: usize, j: usize| holds[i * n + j];
    let (r, at) = (sign(rel), |i: usize| text(&points[i]));
    let broken = |law: &str, why: String| Err(format!("{r} はこの集合の上の同値関係でないので、類に分けられません。{law}が壊れています: {why}"));
    if let Some(i) = (0..n).find(|&i| !on(i, i)) {
        return broken("反射律", format!("{0} {r} {0} が成り立ちません", at(i)));
    }
    if let Some((i, j)) = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).find(|&(i, j)| on(i, j) && !on(j, i)) {
        return broken("対称律", format!("{0} {r} {1} なのに、{1} {r} {0} が成り立ちません", at(i), at(j)));
    }
    let chain = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|&(i, j)| on(i, j)).find_map(|(i, j)| (0..n).find(|&l| on(j, l) && !on(i, l)).map(|l| (i, j, l)));
    if let Some((i, j, l)) = chain {
        return broken("推移律", format!("{0} {r} {1} と {1} {r} {2} なのに、{0} {r} {2} が成り立ちません", at(i), at(j), at(l)));
    }
    let mut class = vec![usize::MAX; n];
    let mut count = 0;
    for i in 0..n {
        if class[i] == usize::MAX {
            (0..n).filter(|&j| on(i, j)).for_each(|j| class[j] = count);
            count += 1;
        }
    }
    Ok(Classes { points, class, count })
}

/// 類を書き並べた、集合の集合の文 `⦃⦃1,4⦄,⦃2,5⦄,⦃3,6⦄⦄`
pub(crate) fn family(text: &str) -> Option<Result<String, String>> {
    let (set, rel, rest) = parts(text)?;
    if !rest.trim().is_empty() {
        return None;
    }
    let number = |n: &Num| match &n.q {
        Some(q) => Ok(format!("({})", q.0)),
        None => crate::views::measure::expr_text(&n.expr()).ok_or_else(|| "類の要素を、式の文に直せません".to_string()),
    };
    let one = |p: &Point| -> Result<String, String> {
        let v: Vec<String> = p.iter().map(number).collect::<Result<_, _>>()?;
        Ok(if let [one] = v.as_slice() { one.clone() } else { format!("({})", v.join(",")) })
    };
    let made = || -> Result<String, String> {
        let c = classes(set, rel)?;
        let list: Vec<String> = (0..c.count)
            .map(|k| Ok(format!("⦃{}⦄", c.points.iter().zip(&c.class).filter(|p| *p.1 == k).map(|p| one(p.0)).collect::<Result<Vec<_>, String>>()?.join(","))))
            .collect::<Result<_, String>>()?;
        Ok(format!("⦃{}⦄", list.join(",")))
    };
    Some(made())
}

/// 商の行 `A/R`・定義の行 `Q=A/R`
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains(FINITE) {
        return Ok(Shaped::No);
    }
    let body = match row.source.split_once('=') {
        Some((h, r)) if name_of(h).is_some() && is_quotient(r) => r,
        _ => row.source,
    };
    let Some((set, rel, rest)) = parts(body).filter(|p| p.2.trim().is_empty()) else { return Ok(Shaped::No) };
    let _ = rest;
    let c = classes(set, rel)?;
    let name = name_of(set).map_or_else(|| "A".to_string(), |n| crate::expand::pretty_name(&n));
    let mut scene = Scene::new(format!("商 {name}/{}（{} 個の類）", sign(rel), c.count));
    let one = |k: usize| {
        let v: Vec<String> = c.points.iter().zip(&c.class).filter(|p| *p.1 == k).map(|p| text(p.0)).collect();
        format!("{{{}}}", v.join(", "))
    };
    let mut list: Vec<String> = (0..c.count.min(SHOWN)).map(one).collect();
    if c.count > SHOWN {
        list.push("…".into());
    }
    if !list.is_empty() {
        scene.note(list.join("・"));
    }
    if row.draw {
        draw(row, &c, &mut scene);
    }
    Ok(Shaped::Scene(scene))
}

fn draw(row: &Row, c: &Classes, scene: &mut Scene) {
    let at = |p: &Point| -> Vec<f64> { p.iter().map(|n| n.v).collect() };
    let place = |p: &[f64]| row.place(p);
    let line = c.points.first().is_none_or(|p| p.len() == 1);
    let width = (row.view[1] - row.view[0]).abs();
    for k in 0..c.count {
        // 1 番目の類は行の色、次からは違う色
        let tone = (k as i128 % COLORS) as u8;
        let own: Vec<Vec<f64>> = c.points.iter().zip(&c.class).filter(|p| *p.1 == k).map(|p| at(p.0)).collect();
        let mut join: Vec<P3> = Vec::new();
        for w in own.windows(2) {
            if line {
                // 数直線の上の弧。類ごとに上下を替えて、重なりを減らす
                let (a, b) = (w[0][0], w[1][0]);
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let high = side * (0.5 * (b - a).abs()).min(0.2 * width);
                join.extend((0..=ARC).map(|j| {
                    let t = std::f64::consts::PI * j as f64 / ARC as f64;
                    place(&[0.5 * (a + b) - 0.5 * (b - a) * t.cos(), high * t.sin()])
                }));
            } else {
                join.extend([place(&w[0]), place(&w[1])]);
            }
            join.push(BREAK);
        }
        if !join.is_empty() {
            scene.line(Layer::new(Role::Aux, &join).tone(tone));
        }
        let dots: Vec<P3> = own.iter().map(|p| place(p)).collect();
        scene.point(Layer::new(Role::Main, &dots).tone(tone).named(&format!("類 {}", k + 1)));
    }
    if c.points.len() <= LETTERED {
        for (p, k) in c.points.iter().zip(&c.class) {
            // 弧の無い側に字を置く
            let mut q = at(p);
            if line {
                q.push(if k % 2 == 0 { -0.03 * width } else { 0.03 * width });
            } else if q.len() > 1 {
                q[1] += 0.03 * width;
            }
            scene.labels.push(Label { at: place(&q), text: text(p), role: Role::Main });
        }
    }
}
