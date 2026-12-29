//! 点の集まりを、いちばん広がった向きから見る図（主成分分析）と、共分散行列 $\operatorname{cov}(P)$。
//!
//! | 行 | ⚙ の値 `linalg` | 図 |
//! |---|---|---|
//! | 点の並び `[(1,2,3,4),…]`・点の集合 `⦃…⦄`・行列（1 行が 1 つの点）と、その名前 | `spread` | 平均を引き、広がりの大きい 3 つ（2D 表示では 2 つ）の向きに写した点 |
//!
//! - 図の軸は元の成分でなく、向き 1・2・3 に沿った平均からの長さ。だから表示する座標・回転の設定（`Row::place`）は通さない
//! - 割合は、広がり（分散）の合計に占める分。失われる分散の割合は、見せていない向きの分の合計
//! - 同じ広がりの向き・広がりの無い向きは 1 つに決まらないので、そう書く。図に効くか（つぶす向きまで決まらないか）も分けて言う
//! - 点の札は元の番号（行列なら行の番号）と、元の成分の全部。図で重なった点の札は、まとめて出す
//! - 点の集合は、同じ点を 1 つに数える（並びと行列は、書いた数だけ数える）
//! - 計算の芯は `core/fieldnum/src/principal.rs`、テストは `core/tests/view_principal.rs`

use std::collections::BTreeMap;

use fieldnum::principal::{Spread, Turning};

use super::data::{point_rows, shown, value};
use super::{unwritten, Row, Shaped};
use crate::expand::{current_defs, Expander, Val};
use crate::groebner::Rat;
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Label, Layer, Role, Scene, P3};
use crate::timing;

/// ⚙「見せ方」の鍵と値（`web/src/lib/subspacesView.ts`）
const SHOW: (&str, &str) = ("linalg", "spread");
/// 重なった点の札に、成分まで書く点の数
const TAGGED: usize = 8;
/// 札に出す成分の桁
const DIGITS: usize = 10;

/// 読んだ点: 元の番号（1 から）と成分
struct Points {
    rows: Vec<(usize, Vec<f64>)>,
    /// 行列の行か
    matrix: bool,
}

impl Points {
    fn values(&self) -> Vec<Vec<f64>> {
        self.rows.iter().map(|r| r.1.clone()).collect()
    }
}

/// 式の点。点の集まりでなければ `None`
fn gather(x: &mut Expander, e: &Expr) -> Result<Option<Points>, String> {
    let set = matches!(e, Expr::Var(n) if !x.params.contains_key(n) && (crate::expand::is_set_name(n) || x.defs.lists.contains_key(n)));
    if set && matches!(e, Expr::Var(n) if matches!(x.defs.get(n), Some(crate::expand::Def::Set(_)))) {
        return Ok(Some(once(point_rows(x, e)?)));
    }
    let point = |i: &Expr| matches!(i, Expr::Tuple(_));
    match x.val(e)? {
        Val::S(Expr::Matrix { rows, cols, items }) => {
            let all = items.iter().enumerate().map(|(k, c)| value(x, c, "行列", k / cols + 1)).collect::<Result<Vec<_>, _>>();
            let all = all.map_err(|e| e.replace("番目の点", "行目"))?;
            Ok(Some(Points { rows: (0..rows).map(|i| (i + 1, all[i * cols..(i + 1) * cols].to_vec())).collect(), matrix: true }))
        }
        Val::S(Expr::List(items, ..) | Expr::Tuple(items)) if !items.is_empty() && items.iter().all(point) => {
            let rows = point_rows(x, e)?;
            Ok(Some(if set { once(rows) } else { Points { rows: rows.into_iter().enumerate().map(|(k, p)| (k + 1, p)).collect(), matrix: false } }))
        }
        _ => Ok(None),
    }
}

/// 集合の点: 同じ点は 1 つ
fn once(all: Vec<Vec<f64>>) -> Points {
    let count = all.len();
    let mut seen = std::collections::BTreeSet::new();
    let rows: Vec<(usize, Vec<f64>)> = all.into_iter().enumerate().filter(|(_, p)| seen.insert(p.iter().map(|v| (v + 0.0).to_bits()).collect::<Vec<_>>())).map(|(k, p)| (k + 1, p)).collect();
    if rows.len() < count {
        crate::expand::add_note("集合なので、同じ点は 1 つに数えました");
    }
    Points { rows, matrix: false }
}

// ---------------------------------------------------------------------------
// 共分散行列
// ---------------------------------------------------------------------------

/// 点の集まりの平均の点（成分が 2 つ以上の点の並び・集合だけ。数の並び・行列・乱数なら `None`）
pub(super) fn middle(x: &mut Expander, e: &Expr) -> Result<Option<Expr>, String> {
    if super::random::named_in(e) || matches!(e, Expr::Tuple(_)) {
        return Ok(None);
    }
    // 番号の付いた乱数 W_t を、標本 1 本の値で読まない
    let Ok(Some(p)) = super::random::all(|| gather(x, e)) else { return Ok(None) };
    let all = p.values();
    let (n, d) = (all.len(), all.first().map_or(0, Vec::len));
    if p.matrix || d < 2 {
        return Ok(None);
    }
    let whole = Matrix::new(n, d, all.concat()).rationals().and_then(|q| {
        let count = Rat::new(n as i128, 1)?;
        (0..d).map(|j| Some(fraction(&(0..n).try_fold(Rat::zero(), |s, k| s.add(&q[k * d + j]))?.div(&count)?))).collect::<Option<Vec<_>>>()
    });
    Ok(Some(Expr::Tuple(whole.unwrap_or_else(|| (0..d).map(|j| Expr::Num(all.iter().map(|p| p[j]).sum::<f64>() / n as f64)).collect()))))
}

/// 行列でない点の集まりの、点と平均（書いたとおりの点。重なりは集合だけ 1 つに）
pub(super) fn points_of(x: &mut Expander, e: &Expr) -> Result<Option<Vec<Vec<f64>>>, String> {
    Ok(gather(x, e)?.map(|p| p.values()))
}

/// `cov(P)`: 点の集まりの共分散行列（$n$ で割る）。引数が 1 つのときだけ `random::cov` が呼ぶ
pub(super) fn cov(x: &mut Expander, e: &Expr) -> Result<Val, String> {
    let Some(p) = gather(x, e)? else {
        return Err("共分散行列 cov(P) の P は、点の並び P = [(0, 1), (1, 2), (3, 2)] か、1 行が 1 つの点の行列にしてください（数の並び 2 つなら Cov(L, M)、1 つなら Var(L)）".into());
    };
    let all = p.values();
    let (n, d) = (all.len(), all[0].len());
    let nth = if p.matrix { "行の数" } else { "点の個数" };
    crate::expand::add_note(&format!("共分散は、{nth} n = {n} で割ったもの{}", if n > 1 { format!("（n − 1 で割る値は、この {n}/{} 倍）", n - 1) } else { String::new() }));
    if p.matrix {
        crate::expand::add_note("行列の 1 行を 1 つの点と見ます（列どうしの共分散）");
    }
    let items = match exact(&all, n, d) {
        Some(q) => q,
        None => rounded(&all, n, d).into_iter().map(Expr::Num).collect(),
    };
    if items.iter().any(|i| matches!(i, Expr::Num(v) if !v.is_finite())) {
        return Err("共分散の値が大きすぎて、数で表せません".into());
    }
    // 1 成分の点の共分散行列は、数 1 つ
    Ok(Val::S(if d == 1 { items.into_iter().next().unwrap_or(Expr::Num(0.0)) } else { Expr::Matrix { rows: d, cols: d, items } }))
}

/// 厳密値の道に渡す共分散行列（成分が全部、整数か短い小数の点だけ）
pub(super) fn exact_cov(x: &mut Expander, e: &Expr) -> Result<Option<Expr>, String> {
    let Some(p) = gather(x, e)? else { return Ok(None) };
    let all = p.values();
    let d = all[0].len();
    Ok(exact(&all, all.len(), d).map(|mut items| if d == 1 { items.remove(0) } else { Expr::Matrix { rows: d, cols: d, items } }))
}

/// 成分が全部、整数か短い小数なら、分数で正確に
fn exact(all: &[Vec<f64>], n: usize, d: usize) -> Option<Vec<Expr>> {
    let q = Matrix::new(n, d, all.concat()).rationals()?;
    let count = Rat::new(n as i128, 1)?;
    let mean = |f: &dyn Fn(usize) -> Option<Rat>| -> Option<Rat> { (0..n).try_fold(Rat::zero(), |s, k| s.add(&f(k)?))?.div(&count) };
    let middle: Vec<Rat> = (0..d).map(|j| mean(&|k| Some(q[k * d + j].clone()))).collect::<Option<_>>()?;
    let off: Vec<Rat> = (0..n * d).map(|k| q[k].add(&middle[k % d].neg())).collect::<Option<_>>()?;
    let mut out = vec![Expr::Num(0.0); d * d];
    for i in 0..d {
        for j in i..d {
            let v = fraction(&mean(&|k| off[k * d + i].mul(&off[k * d + j]))?);
            (out[i * d + j], out[j * d + i]) = (v.clone(), v);
        }
    }
    Some(out)
}

/// 分数の式。整数・短い小数はその数、ほかは分子 ÷ 分母（どちらも f64 で正確なとき）
fn fraction(q: &Rat) -> Expr {
    let v = q.f();
    if crate::linalg::literal_rat(v).is_some_and(|r| r == *q) {
        return Expr::Num(v);
    }
    let (sign, text) = (v < 0.0, q.0.to_string());
    let part = |t: &str| t.trim_start_matches('-').parse::<f64>().ok().filter(|v| *v < 9_007_199_254_740_992.0);
    match text.split_once('/').and_then(|(a, b)| Some((part(a)?, part(b)?))) {
        Some((a, b)) => {
            let whole = Expr::Bin(BinOp::Div, Box::new(Expr::Num(a)), Box::new(Expr::Num(b)));
            if sign { Expr::Neg(Box::new(whole)) } else { whole }
        }
        None => Expr::Num(v),
    }
}

fn rounded(all: &[Vec<f64>], n: usize, d: usize) -> Vec<f64> {
    let count = n as f64;
    let mean: Vec<f64> = (0..d).map(|j| all[0][j] + all.iter().map(|p| p[j] - all[0][j]).sum::<f64>() / count).collect();
    let mut out = vec![0.0; d * d];
    for i in 0..d {
        for j in i..d {
            let v = all.iter().map(|p| (p[i] - mean[i]) * (p[j] - mean[j])).sum::<f64>() / count;
            (out[i * d + j], out[j * d + i]) = (v, v);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 広がりの向きから見た図
// ---------------------------------------------------------------------------

pub fn row(row: &Row) -> Result<Shaped, String> {
    if row.settings.text(SHOW.0) != Some(SHOW.1) {
        return Ok(Shaped::No);
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (e, name) = match row.source.split_once('=').map(|(l, r)| (unwritten(l.trim()), r)) {
        Some((n, _)) if defs.get(&n).is_some() => (Expr::Var(n.clone()), Some(n)),
        Some(_) => return Ok(Shaped::No),
        None => match crate::parser::parse_with(row.source, &crate::expand::names()) {
            Ok(e) => (e, None),
            Err(_) => return Ok(Shaped::No),
        },
    };
    let Some(p) = gather(&mut x, &e)? else { return Ok(Shaped::No) };
    let scene = picture(row, &p)?;
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}

fn picture(row: &Row, p: &Points) -> Result<Scene, String> {
    let all = p.values();
    let (n, d) = (all.len(), all[0].len());
    let mut out = Scene::new(format!("広がりの向きから見た図（{n} 個の点・{d} 成分）"));
    if !row.draw {
        return Ok(out);
    }
    let Some(mut s) = spread(&all) else {
        out.note("広がりの向きを計算しています");
        return Ok(out);
    };
    let room = if row.flat { 2 } else { 3 };
    s.right_handed(room);
    describe(&mut out, p, &s, room);
    let at: Vec<P3> = all.iter().map(|p| std::array::from_fn(|k| if k < room { s.place(p, room)[k] } else { 0.0 })).collect();
    let size = at.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    // 向きの線（点のある範囲）と名前
    for (k, share) in s.shares.iter().enumerate().take(room) {
        let along = |v: f64| -> P3 { std::array::from_fn(|j| if j == k { v } else { 0.0 }) };
        let (lo, hi) = at.iter().fold((0.0f64, 0.0f64), |(a, b), q| (a.min(q[k]), b.max(q[k])));
        out.line(Layer::new(Role::Aux, &[along(lo), along(hi)]));
        out.labels.push(Label { at: along(hi + 0.06 * size), text: format!("向き {}（{}）", k + 1, percent(*share)), role: Role::Aux });
    }
    let (places, tags) = tagged(p, &at, size);
    out.point(Layer { pieces: (0..places.len() as u32).collect(), tags, ..Layer::new(Role::Main, &places) });
    // 図は平均が原点。表示範囲からはみ出すか、小さすぎれば
    let v = &row.view;
    let near = (0..room).map(|k| v[2 * k + 1].min(-v[2 * k])).fold(f64::INFINITY, f64::min);
    if size > 0.0 && !(size <= near && size >= 0.15 * near) {
        out.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([0.0, 0.0, 0.0, 1.25 * size]) });
    }
    Ok(out)
}

/// 点の広がり。時間が来たら `None`（続きは次の頼みで）
fn spread(all: &[Vec<f64>]) -> Option<Spread> {
    let key = timing::digest(&[&"principal", &all]);
    let (mut t, mut done) = match timing::resume::<(Turning, bool)>(&key) {
        timing::Resumed::Done(s) | timing::Resumed::Paused(s) => {
            timing::save(&key, s.clone(), s.1);
            return s.1.then(|| s.0.finish());
        }
        timing::Resumed::Continue(Some(s)) => s,
        timing::Resumed::Continue(None) => (Turning::new(all)?, false),
    };
    let job = timing::job();
    while !done {
        done = t.step();
        if !done && job.out_of_time() {
            timing::note_unfinished(&format!("広がりの向き {} 周まで", t.sweeps()));
            break;
        }
    }
    timing::save(&key, (t.clone(), done), done);
    done.then(|| t.finish())
}

/// 割合の文。0 と 100% は、ちょうどのときだけ
fn percent(v: f64) -> String {
    if v > 0.0 && v < 0.0005 {
        "0.1% 未満".into()
    } else if v < 1.0 && v >= 0.9995 {
        "99.9% 超".into()
    } else {
        let t = format!("{:.1}", 100.0 * v);
        format!("{}%", t.strip_suffix(".0").unwrap_or(&t))
    }
}

/// 「向き 1・2・3」
fn directions(from: usize, to: usize) -> String {
    if to - from > 4 {
        return format!("向き {}〜{to}", from + 1);
    }
    format!("向き {}", (from..to).map(|k| (k + 1).to_string()).collect::<Vec<_>>().join("・"))
}

/// 行の説明: 割合・失われる分散の割合・軸の意味・決まらない向き・向きの成分
fn describe(out: &mut Scene, p: &Points, s: &Spread, room: usize) {
    let (n, d, rank) = (p.rows.len(), s.mean.len(), s.axes.len());
    let seen = rank.min(room);
    if rank == 0 {
        out.note(if n == 1 { "点が 1 つなので広がりが無く、向きは決まりません（図の点は、その点）".to_string() } else { format!("{n} 個の点がすべて同じ位置にあるので広がりが無く、向きは決まりません") });
        return;
    }
    let shares: Vec<String> = s.shares[..seen].iter().map(|v| percent(*v)).collect();
    let hidden: f64 = s.shares[seen..].iter().sum();
    let lost = if rank <= room { "失われる分散の割合 0%（点どうしの距離は、元のまま）".to_string() } else { format!("失われる分散の割合 {}（残りの {} 個の向き）", percent(hidden), rank - seen) };
    out.note(format!("{} の広がり（分散）は全体の {}、{lost}", directions(0, seen), shares.join("・")));
    out.note(format!("図の軸は元の成分ではなく、{} に沿った、平均 {} からの長さ", directions(0, seen), tuple(&s.mean, 6)));
    if rank < room.min(d) {
        let what = if rank == 1 { "1 本の直線" } else { "1 枚の平面" };
        let rest = if d - rank == 1 { format!("向き {d} には") } else { format!("向き {} から先は", rank + 1) };
        out.note(format!("点がすべて{what}の上にあります（丸めの範囲で）。{rest}広がりが無く、向きも決まりません"));
    }
    for &(a, b) in s.ties.iter().filter(|t| t.0 < room) {
        let which = directions(a, b);
        out.note(if b <= room {
            format!("{which} の広がりが同じ（丸めの範囲で）なので、この {} つの向きは 1 つに決まりません。図はその 1 つで、ほかの選び方では回るだけです", b - a)
        } else {
            format!("{which} の広がりが同じ（丸めの範囲で）なので、どの向きを残すかが 1 つに決まりません。図は選び方の 1 つで、別の選び方では形が変わります")
        });
    }
    for (k, a) in s.axes[..seen].iter().enumerate() {
        out.note(format!("向き {} = {}", k + 1, tuple(a, 6)));
    }
}

fn tuple(v: &[f64], digits: usize) -> String {
    format!("({})", v.iter().map(|x| shown(if x.abs() < 1e-15 { 0.0 } else { *x }, digits)).collect::<Vec<_>>().join(", "))
}

/// 図の点の場所（重なった点は 1 つ）と、元の番号・元の成分の札
fn tagged(p: &Points, at: &[P3], size: f64) -> (Vec<P3>, Vec<String>) {
    let step = if size > 0.0 { 1e-9 * size } else { 1.0 };
    let mut cells: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let mut places: Vec<P3> = Vec::new();
    let mut own: Vec<Vec<usize>> = Vec::new();
    for (k, q) in at.iter().enumerate() {
        let c = q.map(|v| (v / step).round() as i64);
        // 境目で隣の升に分かれた、同じ所の点も
        let same = (0..27i64).find_map(|t| cells.get(&[c[0] + t % 3 - 1, c[1] + t / 3 % 3 - 1, c[2] + t / 9 - 1]).copied());
        match same {
            Some(i) => own[i].push(k),
            None => {
                cells.insert(c, places.len());
                places.push(*q);
                own.push(vec![k]);
            }
        }
    }
    let one = |k: &usize| {
        let (number, v) = &p.rows[*k];
        let v = format!("({})", v.iter().map(|x| shown(*x, DIGITS)).collect::<Vec<_>>().join(", "));
        if p.matrix { format!("{number} 行目 {v}") } else { format!("{number} 番の点 {v}") }
    };
    let tags = own
        .iter()
        .map(|o| {
            let head = o.iter().take(TAGGED).map(one).collect::<Vec<_>>().join("、");
            if o.len() > TAGGED { format!("{head} ほか {} 個", o.len() - TAGGED) } else { head }
        })
        .collect();
    (places, tags)
}
