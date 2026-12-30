//! 複素数の座標が 2 つ以上ある方程式と写像を、切り方・閉路・計量・変数の役目を変えて調べる行。
//!
//! | 書き方 | 中身 |
//! |---|---|
//! | $V\cap\{(e^{i\theta}s,e^{i\theta}t)\mid s,t\in\mathbb R\}$・$\{(s,t)\in\mathbb R^2\mid F(e^{i\theta}s,e^{i\theta}t)=0\}$・$V\cap\{p+\lambda v\mid\lambda\in\mathbb C\}$ | [`planes`]（係数は [`phase`]） |
//! | $\{\lambda\in\mathbb C\mid F(p+\lambda v)=0\}$ の次数と向き | [`directions`] |
//! | $\lvert\{z\in\mathbb C\mid z^2=w\}\rvert$・$w^2=z$ の入力ごとの値の個数・別の行の $z=4$ | [`inputs`] |
//! | $\operatorname{Mon}(\gamma_1)$・$\sigma_{\gamma_1}$（閉路に沿った根の置換）・$W(t)^2=\gamma(t),\ W(0)=1$ の $W(2\pi)$ | [`super::braids::circuits`]・[`super::braids::lifts`]（絵はここ） |
//! | $\sum g_{ij}\dot x^i\dot x^j$ の長さ・$F^*g$・両端を結ぶ測地線 | [`lengths`] |
//!
//! - 行を読むのは [`crate::complex_rows`] の段（[`read`]）。答えは、今までの道が読める文か、答えの印か、絵の印 `@complexcut(番号)` に替える
//! - 決めるのは厳密に分かるときだけ。小数で求めた点は「近似」と書く

mod directions;
mod inputs;
mod lengths;
mod phase;
mod planes;

pub(super) use inputs::both_ways;
pub(crate) use lengths::put;
pub(super) use planes::uses;

use std::cell::RefCell;

use num_complex::Complex64 as C;

use super::table::{board, Color, Paint, Place};
use super::{Row, Shaped};
use crate::complex_rows::{said, Page, Told};
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::varieties::field::Poly;

const HEAD: &str = "@complexcut(";

/// 絵の中身（座標は ℂⁿ の点）
#[derive(Debug, Clone, Default)]
pub(crate) struct Picture {
    /// 媒介変数の平面・直線の成分の式
    pub at: Vec<Poly<C>>,
    /// 媒介変数が複素数か
    pub complex: bool,
    /// 平面の全体
    pub whole: bool,
    /// 平面の上の曲線の式（媒介変数の実数の多項式）
    pub curve: Option<Poly<C>>,
    /// 平面の上の連立（図は、見つけた点）
    pub several: Vec<Poly<C>>,
    pub points: Vec<Vec<C>>,
    /// 実の座標の折れ線（名前・点の列）
    pub lines: Vec<(String, Vec<Vec<f64>>)>,
    /// 実の座標の目印の点（名前・点）
    pub marks: Vec<(String, Vec<f64>)>,
    /// 表（1 行目は見出し）
    pub table: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Drawn {
    pub kind: String,
    pub notes: Vec<String>,
    pub uses: Vec<String>,
    pub picture: Picture,
}

thread_local! {
    static KEPT: RefCell<Vec<Drawn>> = const { RefCell::new(Vec::new()) };
}

/// 覚えておく絵の数（1 回の読みで使う数よりずっと多く）
const MOST: usize = 256;

/// 絵の印
pub(crate) fn keep(d: Drawn) -> String {
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= MOST {
            k.clear();
        }
        k.push(d);
        format!("{HEAD}{})", k.len() - 1)
    })
}

fn verdict(truth: bool, why: &str) -> String {
    said(format!("{}（{why}）", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), String::new())
}

/// 行を、答えの印か、今までの道が読める文に
pub(crate) fn read(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let line = line.trim();
    if line.starts_with(HEAD) || line.contains('\n') {
        return Ok(None);
    }
    if let Some(r) = super::braids::circuits::row(page, line) {
        return r.map(Some);
    }
    if let Some(r) = super::braids::lifts::row(page, line) {
        return r.map(Some);
    }
    let complex = line.contains('ℂ') || page.lines.iter().any(|l| l.contains('ℂ'));
    // 別の行の値 z=4 を入れた文で、続きを読む
    let filled = if line.contains('ℂ') { inputs::filled(page, line) } else { None };
    let (now, mut told) = filled.clone().unwrap_or_else(|| (line.to_string(), Told::default()));
    let mut found = None;
    if complex || line.contains(['⦃', '∅']) || line.starts_with("@exists(") || line.starts_with("@forall(") {
        found = planes::row(page, &now);
    }
    if found.is_none() && line.contains('ℂ') {
        found = directions::row(page, &now);
    }
    let found = found.or_else(|| inputs::row(page, &now));
    let found = match found {
        None => lengths::row(page, &now)?,
        f => f,
    };
    let Some((text, more)) = found else {
        return Ok(filled);
    };
    more.notes.into_iter().for_each(|n| told.note(n));
    told.uses(more.names);
    // 後の段が行をさらに書き直しても、注を引き継ぐ
    told.notes.iter_mut().filter(|n| !n.starts_with(crate::textbook::OWN)).for_each(|n| n.insert(0, crate::textbook::OWN));
    if text.trim() == line && crate::complex_rows::told(line).is_some_and(|t| told.notes.iter().all(|n| t.notes.contains(n))) {
        return Ok(None);
    }
    // 絵の印の行の注は、絵が持っている
    if text.starts_with(HEAD) {
        told.notes.clear();
    }
    Ok(Some((text, told)))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(k) = row.source.strip_prefix(HEAD).and_then(|r| r.strip_suffix(')')).and_then(|k| k.parse::<usize>().ok()) else { return Ok(Shaped::No) };
    let Some(d) = KEPT.with(|v| v.borrow().get(k).cloned()) else { return Err("内部エラー: 切り口の行の読みがありません".into()) };
    // 使ったスライダーと定義（値が変わったら計算し直す）
    let (sliders, defs): (Vec<String>, Vec<String>) = d.uses.iter().cloned().partition(|n| row.params.contains_key(n));
    crate::expand::note_params(&sliders);
    defs.iter().for_each(|n| crate::expand::note_used(n));
    let mut s = Scene::new(d.kind.clone());
    d.notes.iter().for_each(|n| s.note(n.clone()));
    if row.draw {
        draw(row, &d.picture, &mut s);
    }
    Ok(Shaped::Scene(s))
}

/// ℂⁿ の点を、実部・虚部の順の実の座標に
fn opened(p: &[C]) -> Vec<f64> {
    p.iter().flat_map(|c| [c.re, c.im]).collect()
}

fn draw(row: &Row, p: &Picture, s: &mut Scene) {
    let place = |q: &[C]| row.place(&opened(q));
    let at = |v: &[f64]| place(&p.at.iter().map(|f| f.at(&v.iter().map(|x| C::new(*x, 0.0)).collect::<Vec<_>>())).collect::<Vec<_>>());
    let size = row.view.iter().fold(1.0f64, |m, v| if v.is_finite() { m.max(v.abs()) } else { m });
    let m = p.at.first().map_or(0, |f| f.n);
    // 媒介変数の範囲: 列の長さで割って、図の枠の全体に届くように
    let reach = {
        let long = (0..m).map(|k| {
            let mut e = vec![0; m];
            e[k] = 1;
            p.at.iter().filter_map(|f| f.t.get(&e)).map(|c| c.norm_sqr()).sum::<f64>().sqrt()
        }).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min);
        if long.is_finite() { 1.5 * size / long } else { size }
    };
    if let Some(f) = p.curve.as_ref().filter(|_| m == 2) {
        let mut line: Vec<P3> = Vec::new();
        for piece in traced(&|s, t| f.at(&[C::new(s, 0.0), C::new(t, 0.0)]).re, reach) {
            line.extend(piece.iter().map(|q| at(q)));
            line.push(BREAK);
        }
        s.line(Layer::new(Role::Main, &line).named("交わり"));
    }
    if p.whole {
        let mut line: Vec<P3> = Vec::new();
        for k in -6..=6 {
            let u = reach * f64::from(k) / 6.0;
            for turned in [false, true] {
                let ends = [-reach, reach].map(|v| if turned { [v, u] } else { [u, v] });
                line.extend(ends.iter().map(|q| if p.complex { place(&p.at.iter().map(|f| f.at(&[C::new(q[0], q[1])])).collect::<Vec<_>>()) } else { at(&q[..m.min(2)].iter().copied().chain(std::iter::repeat_n(0.0, m.saturating_sub(2))).collect::<Vec<_>>()) }));
                line.push(BREAK);
            }
        }
        s.line(Layer::new(Role::Main, &line));
    }
    let mut dots: Vec<P3> = p.points.iter().map(|q| place(q)).collect();
    if !p.several.is_empty() && m <= 2 {
        let found = solved(&p.several, m, reach);
        s.note(format!("表示範囲の中で見つけた点は {} 個（近似。全部とは限りません）", found.len()));
        dots.extend(found.iter().map(|q| at(q)));
    }
    if !dots.is_empty() {
        s.point(Layer::new(Role::Result, &dots).named("交わり"));
    }
    for (k, (name, l)) in p.lines.iter().enumerate() {
        s.line(Layer::new(Role::Main, &l.iter().map(|q| row.place(q)).collect::<Vec<_>>()).tone(k as u8).named(name));
    }
    for (name, q) in &p.marks {
        s.point(Layer::new(Role::Warn, &[row.place(q)]).named(name));
    }
    if row.space.dims < 2 * p.at.len() && (p.curve.is_some() || !dots.is_empty() || p.whole) {
        s.note(format!("この表示には座標が {} つまでしか無いので、残りを落とした影です（次元を {} にすると全部の座標で描きます）", row.space.dims, 2 * p.at.len()));
    }
    table(row, p, s);
}

/// 表を、右上の向きの升目に書く（2D の表示だけ）
fn table(row: &Row, p: &Picture, s: &mut Scene) {
    let (h, w) = (p.table.len(), p.table.first().map_or(0, Vec::len));
    if h == 0 || w == 0 || !row.flat {
        return;
    }
    // 下の行から
    let texts: Vec<String> = p.table.iter().rev().flatten().cloned().collect();
    let values: Vec<f64> = (0..h).rev().flat_map(|j| (0..w).map(move |i| f64::from(u8::from(j == 0 || i == 0)))).collect();
    let place = Place { w, h, corner: [0.5, 0.5], index: None };
    let paint = Paint::new([0.0, 1.0].into_iter(), Color::Class);
    let mut b = board(&values, &place, &paint, texts, true);
    b.raster.labels = vec!["置換の値".into(), "見出し".into()];
    s.cells = Some(b);
}

/// $f=0$ の折れ線（$[-r,r]^2$ の格子の辺の上の零点をつなぐ）
fn traced(f: &dyn Fn(f64, f64) -> f64, r: f64) -> Vec<Vec<[f64; 2]>> {
    const N: usize = 240;
    // 格子の点が、ちょうど零点に乗らないように、わずかにずらす
    let x = |k: usize| r * (2.0 * (k as f64 + 0.137) / N as f64 - 1.0);
    let v: Vec<f64> = (0..=N).flat_map(|j| (0..=N).map(move |i| (i, j))).map(|(i, j)| f(x(i), x(j))).collect();
    let val = |i: usize, j: usize| v[j * (N + 1) + i];
    // 辺の番号: 横 (i,j,0)・縦 (i,j,1)
    let cross = |i: usize, j: usize, up: usize| -> [f64; 2] {
        let (mut a, mut b) = (0.0f64, 1.0f64);
        let at = |u: f64| if up == 1 { [x(i), x(j) + u * (x(j + 1) - x(j))] } else { [x(i) + u * (x(i + 1) - x(i)), x(j)] };
        let first = val(i, j) < 0.0;
        for _ in 0..40 {
            let u = 0.5 * (a + b);
            let q = at(u);
            if (f(q[0], q[1]) < 0.0) == first { a = u } else { b = u }
        }
        at(0.5 * (a + b))
    };
    let mut joins: std::collections::HashMap<[usize; 3], Vec<[usize; 3]>> = std::collections::HashMap::new();
    let mut order: Vec<[usize; 3]> = Vec::new();
    for j in 0..N {
        for i in 0..N {
            let s = [val(i, j) < 0.0, val(i + 1, j) < 0.0, val(i + 1, j + 1) < 0.0, val(i, j + 1) < 0.0];
            let edges = [[i, j, 0], [i + 1, j, 1], [i, j + 1, 0], [i, j, 1]];
            let hit: Vec<[usize; 3]> = (0..4).filter(|k| s[*k] != s[(k + 1) % 4]).map(|k| edges[k]).collect();
            let pairs: Vec<[[usize; 3]; 2]> = match hit[..] {
                [a, b] => vec![[a, b]],
                [a, b, c, d] => {
                    let middle = f(0.5 * (x(i) + x(i + 1)), 0.5 * (x(j) + x(j + 1))) < 0.0;
                    if middle == s[0] { vec![[a, b], [c, d]] } else { vec![[d, a], [b, c]] }
                }
                _ => Vec::new(),
            };
            for [a, b] in pairs {
                for (p, q) in [(a, b), (b, a)] {
                    let e = joins.entry(p).or_default();
                    if e.is_empty() {
                        order.push(p);
                    }
                    e.push(q);
                }
            }
        }
    }
    let mut seen: std::collections::HashSet<[usize; 3]> = std::collections::HashSet::new();
    let mut out = Vec::new();
    // 端のある線を先に、閉じた線を後に
    let ends: Vec<[usize; 3]> = order.iter().filter(|e| joins[*e].len() == 1).copied().chain(order.iter().copied()).collect();
    for e in ends {
        if !seen.insert(e) {
            continue;
        }
        let mut line = vec![e];
        while let Some(n) = joins[&line[line.len() - 1]].iter().find(|n| !seen.contains(*n)).copied() {
            seen.insert(n);
            line.push(n);
        }
        if line.len() > 2 && joins[&line[line.len() - 1]].contains(&e) {
            line.push(e);
        }
        out.push(line.iter().map(|e| cross(e[0], e[1], e[2])).collect());
    }
    out
}

/// 実数の連立の、範囲の中の解（格子から始めるニュートン法。近似）
fn solved(eqs: &[Poly<C>], m: usize, r: f64) -> Vec<Vec<f64>> {
    let value = |q: &[f64]| -> Vec<f64> {
        let q: Vec<C> = q.iter().map(|x| C::new(*x, 0.0)).collect();
        eqs.iter().map(|f| f.at(&q).re).collect()
    };
    let slopes: Vec<Vec<Poly<C>>> = eqs.iter().map(|f| (0..m).map(|k| f.slope(k)).collect()).collect();
    let mut out: Vec<Vec<f64>> = Vec::new();
    const SEEDS: i32 = 24;
    for a in -SEEDS..=SEEDS {
        for b in if m == 2 { -SEEDS..=SEEDS } else { 0..=0 } {
            let mut q: Vec<f64> = [a, b][..m].iter().map(|k| r * (f64::from(*k) + 0.31) / f64::from(SEEDS)).collect();
            for _ in 0..40 {
                // 最小 2 乗のニュートン法
                let c: Vec<C> = q.iter().map(|x| C::new(*x, 0.0)).collect();
                let v = value(&q);
                let j: Vec<Vec<f64>> = slopes.iter().map(|s| s.iter().map(|f| f.at(&c).re).collect()).collect();
                let step = match m {
                    1 => {
                        let (n, d) = j.iter().zip(&v).fold((0.0, 0.0), |(n, d), (j, v)| (n + j[0] * v, d + j[0] * j[0]));
                        vec![n / d]
                    }
                    _ => {
                        let (mut g, mut h) = ([0.0; 2], [0.0; 3]);
                        for (j, v) in j.iter().zip(&v) {
                            g[0] += j[0] * v;
                            g[1] += j[1] * v;
                            h[0] += j[0] * j[0];
                            h[1] += j[0] * j[1];
                            h[2] += j[1] * j[1];
                        }
                        let d = h[0] * h[2] - h[1] * h[1];
                        vec![(h[2] * g[0] - h[1] * g[1]) / d, (h[0] * g[1] - h[1] * g[0]) / d]
                    }
                };
                if step.iter().any(|s| !s.is_finite()) {
                    q[0] = f64::NAN;
                    break;
                }
                q.iter_mut().zip(&step).for_each(|(x, s)| *x -= s);
                if step.iter().all(|s| s.abs() < 1e-14 * r) {
                    break;
                }
            }
            let good = q.iter().all(|x| x.is_finite() && x.abs() <= r) && value(&q).iter().zip(eqs).all(|(v, f)| v.abs() <= 1e-10 * f.t.values().map(|c| c.norm()).sum::<f64>() * (1.0 + r).powi(f.degree() as i32));
            if good && !out.iter().any(|p| p.iter().zip(&q).all(|(a, b)| (a - b).abs() < 1e-6 * r)) {
                out.push(q);
            }
        }
    }
    out
}
