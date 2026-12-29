//! 値域を刻む和（文書 28 の 2.7・RL7）: $\int_Af\,d\mu$ の行の ⚙「値域を刻む」と、式で書いた単関数の和
//! $\sum_{k=1}^ny_{k-1}\,\mu(f^{-1}([y_{k-1},y_k)))$ の絵。
//!
//! - 値を 0 から外へ刻み、$f$ を 0 に近い側の目盛りまで下げた単関数 $\varphi$ の積分を出す。負の値は $f^-$ を同じように刻んで引く。
//!   いちばん上の目盛り $y_n$ 以上の所は、$y_n$ の高さで足す（$\mathbf1_A$ の 1・上に有界でない $f$）
//! - 大きさは [`Ask::level`] の $G(y)=\mu(\{f\ge y\})$ だけから: $\sum_ky_{k-1}\mu(B_k)=\sum_k(y_k-y_{k-1})G(y_k)$（∞ − ∞ が出ない）
//! - 絵の塗りは全部 1 枚の層（帯の色・軸の上の集まりの色・目盛りの色が、必ず同じになる）。色は帯の高さで決まる
//! - ▶ と小さなグラフは、同じ目盛りを残したまま、刻みを半分ずつにしていく
//!
//! ⚙: `slice`（値域を刻む）・`slicen`（等分の数）・`slicenodes`（分割の名前か並び。空なら等分）・
//! `cut.<n>.<k>`・`cut.<n>.m<k>`（つかんで動かした目盛りの、0 から端までの割合。m は負の側）

use std::collections::HashMap;

use super::super::draw::{axis, plane, Line, POINTS};
use super::super::exprs::{self, num, sub};
use super::super::mass::{Kind, Mass, Measure};
use super::super::{set_of, short};
use super::{almost, asks_rational, norms, Ask};
use crate::eval::Program;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel, SetE};
use crate::scene::{Act, Action, Follow, Frames, InputPoint, Label, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};
use crate::views::partition::nodes_of;
use crate::views::riemann::form;
use crate::views::{choice, Row};

/// 等分の数の既定（⚙ `slicen`。画面の MeasureSettings.svelte と同じ数に）
const COUNT: f64 = 4.0;
/// 刻みを倍にする段の数と、1 段の帯の数の目安（これより細かい段は描かない。初めの段はいつも描く）
const LEVELS: usize = 8;
const SMALL: usize = 1024;
/// 項を書き並べる帯の数・厳密値を探す帯の数
const TOLD: usize = 6;
const EXACT: usize = 12;
/// 絵の標本の数（表示範囲の幅あたり）と、色の変わり目を詰める帯の数の目安（これより細かい帯は、画素より細い）
const SAMPLES: f64 = 1400.0;
const FINE: usize = 200;
/// 目盛りの線・札を描く帯の数の目安
const RULED: usize = 64;
const TAGGED: usize = 10;

// ---------------------------------------------------------------------------
// 目盛り
// ---------------------------------------------------------------------------

/// 目盛り 1 つ（0 からの隔たりと、その式）
type Mark = (f64, Expr);

/// 0 から外へ向かう目盛り（正の側か、負の側）。初めはいつも 0
#[derive(Debug, Clone, Default)]
struct Side {
    marks: Vec<Mark>,
    /// 目盛りの外まで値が続くか（上に有界でない・分割がそこまで届かない）
    open: bool,
}

impl Side {
    /// 帯の数
    fn count(&self) -> usize {
        self.marks.len().saturating_sub(1)
    }

    fn top(&self) -> f64 {
        self.marks.last().map_or(0.0, |m| m.0)
    }

    /// 隔たり v の入る帯の番号（いちばん上の目盛り以上なら、帯の数）
    fn band(&self, v: f64) -> usize {
        self.marks.partition_point(|m| m.0 <= v).saturating_sub(1)
    }

    /// 間を半分にした目盛り。外まで続くなら、`first` より上は比のそろった目盛りで 2 倍の高さまで足す
    fn halved(&self, first: f64, step: usize) -> Side {
        let mut marks: Vec<Mark> = Vec::with_capacity(2 * self.marks.len());
        for w in self.marks.windows(2) {
            // first より上は、比をそろえる（真ん中は幾何平均）
            let mid = if w[0].0 >= first && w[0].0 > 0.0 { (w[0].0 * w[1].0).sqrt() } else { 0.5 * (w[0].0 + w[1].0) };
            marks.extend([w[0].clone(), (mid, num(mid))]);
        }
        marks.extend(self.marks.last().cloned());
        if self.open && self.top() > 0.0 {
            let top = self.top();
            marks.extend((1..=step).map(|k| top * 2f64.powf(k as f64 / step as f64)).map(|v| (v, num(v))));
        }
        Side { marks, open: self.open }
    }
}

/// 正の側と負の側
type Cuts = [Side; 2];

fn bands(c: &Cuts) -> usize {
    c[0].count() + c[1].count()
}

/// 大きさ $\mu(\{f\ge y\})$・$\mu(\{f\le-y\})$ を覚えておく道具
struct Sizes<'q> {
    q: &'q Ask,
    known: HashMap<(usize, u64), f64>,
    /// ほとんどすべての点で 0 以上か
    plus: bool,
}

impl Sizes<'_> {
    /// 側 `side` で、隔たりが `m` 以上の所の大きさ
    fn mass(&mut self, x: &mut Expander, side: usize, m: &Mark) -> Result<Mass, String> {
        // 値 0 の点は正の側に入れる
        let (r, t) = match (side, m.0 == 0.0) {
            (0, _) => (Rel::Ge, m.1.clone()),
            (_, true) => (Rel::Lt, num(0.0)),
            _ => (Rel::Le, if let Expr::Num(v) = m.1 { num(-v) } else { Expr::Neg(Box::new(m.1.clone())) }),
        };
        // 負の値が無ければ、値が 0 以上の所は集合の全体（場合分けの関数の 0 の所を、解かずに済む）
        let all;
        let q = if m.0 == 0.0 && side == 0 && self.plus { all = Ask { f: num(0.0), ..self.q.clone() }; &all } else { self.q };
        let out = crate::expand::isolated(|| super::layers::level(x, q, r, &t))?;
        self.known.insert((side, m.0.to_bits()), out.value);
        Ok(out)
    }

    fn size(&mut self, x: &mut Expander, side: usize, m: &Mark) -> Result<f64, String> {
        match self.known.get(&(side, m.0.to_bits())) {
            Some(v) => Ok(*v),
            None => self.mass(x, side, m).map(|m| m.value),
        }
    }
}

/// 刻んだ和
#[derive(Debug, Clone, Default)]
struct Total {
    /// 側ごとの、0 に近い側の目盛りで足した和・遠い側の目盛りで足した和（目盛りの外まで続けば ∞）
    near: [f64; 2],
    far: [f64; 2],
    /// 側ごとの、帯の大きさ（最後は、いちばん外の目盛りから先）
    sizes: [Vec<f64>; 2],
}

impl Total {
    fn value(&self) -> f64 {
        self.near[0] - self.near[1]
    }

    fn outer(&self) -> f64 {
        self.far[0] - self.far[1]
    }
}

/// 掛け算（$0\cdot\infty=0$）
fn times(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

/// 目盛りごとの大きさから和を作る
fn total(cuts: &Cuts, mut size: impl FnMut(usize, &Mark) -> Result<f64, String>) -> Result<Total, String> {
    let mut out = Total::default();
    for (s, side) in cuts.iter().enumerate().filter(|(_, s)| !s.marks.is_empty()) {
        let g: Vec<f64> = side
            .marks
            .iter()
            .enumerate()
            .map(|(k, m)| match size(s, m) {
                // 0 の高さの帯の大きさは、和に効かない
                Err(e) if k == 0 && e != LATE => Ok(f64::NAN),
                g => g,
            })
            .collect::<Result<_, _>>()?;
        for (k, w) in side.marks.windows(2).enumerate() {
            out.near[s] += times(w[1].0 - w[0].0, g[k + 1]);
            // 1 つ外の目盛りまでの、足りない分
            out.far[s] += times(w[1].0 - w[0].0, g[k]);
            out.sizes[s].push(if g[k].is_nan() || g[k].is_infinite() && g[k + 1].is_infinite() { f64::NAN } else { (g[k] - g[k + 1]).max(0.0) });
        }
        let last = g[g.len() - 1];
        if side.open && last > 0.0 {
            out.far[s] = f64::INFINITY;
        }
        out.sizes[s].push(last);
    }
    Ok(out)
}

/// 上に有界でない側の、等分する高さ: $T\,\mu(\{f\ge T\})$ が値の 1/8 までに小さくなる、いちばん小さい 2 のべき
fn cap(x: &mut Expander, sizes: &mut Sizes, side: usize, value: f64) -> Result<f64, String> {
    let mut fits = |t: f64| -> Result<bool, String> {
        let g = sizes.size(x, side, &(t, num(t)))?;
        Ok(g.is_finite() && (!value.is_finite() || t * g <= 0.126 * value))
    };
    let mut t = 1.0;
    if fits(t)? {
        while t > 1e-6 && fits(0.5 * t)? {
            t *= 0.5;
        }
        // どこまで小さくしても合うなら（値が 0 の近くだけ）、1 のまま
        return Ok(if t > 1e-6 { t } else { 1.0 });
    }
    while t < 1e12 {
        t *= 2.0;
        if fits(t)? {
            break;
        }
    }
    Ok(t)
}

/// 側の、本質的な上限（その側に値が無ければ 0）
fn reach(x: &mut Expander, q: &Ask, side: usize) -> Result<Mass, String> {
    let m = crate::expand::isolated(|| norms::essential(x, q, side == 0))?;
    Ok(match (side, m.value) {
        (0, v) if v > 0.0 => m,
        (1, v) if v < 0.0 => Mass { expr: match m.expr { Expr::Num(v) => num(-v), Expr::Neg(e) => *e, e => Expr::Neg(Box::new(e)) }, value: -v, ..m },
        _ => Mass::zero(),
    })
}

/// ⚙ に書いた分割の文（`Δ`・`\Delta_1`・`[0,1/4,1]`）
fn named_nodes(row: &Row) -> Option<String> {
    let t = row.settings.text("slicenodes")?.trim();
    (!t.is_empty()).then(|| t.replace("\\Delta", "{Delta}").replace('Δ', "{Delta}").replace("{Delta}{Delta}", "{Delta}"))
}

/// 分割の点を、0 から外への目盛りに分ける。`tops` は側ごとの値の上限
fn split(nodes: &[Mark], tops: [f64; 2]) -> Cuts {
    let side = |s: usize| -> Side {
        if tops[s] == 0.0 {
            return Side::default();
        }
        let mut marks: Vec<Mark> = nodes
            .iter()
            .filter(|m| if s == 0 { m.0 > 0.0 } else { m.0 < 0.0 })
            .map(|m| (m.0.abs(), if s == 0 { m.1.clone() } else { exprs::value(&m.1, &Default::default()).map_or_else(|| Expr::Neg(Box::new(m.1.clone())), |v| num(-v)) }))
            .collect();
        if s == 1 {
            marks.reverse();
        }
        marks.insert(0, (0.0, num(0.0)));
        let open = marks[marks.len() - 1].0 < tops[s] * (1.0 - 1e-12);
        Side { marks, open }
    };
    [side(0), side(1)]
}

/// ⚙ の刻み方の目盛り
fn cuts(row: &Row, x: &mut Expander, sizes: &mut Sizes, value: [f64; 2]) -> Result<Cuts, String> {
    let q = sizes.q;
    let mut tops = [reach(x, q, 0)?, reach(x, q, 1)?];
    // 測度 0 の所にだけ値のある関数（𝟏_ℚ）は、ふつうの上限・下限までを刻む
    if tops.iter().all(|t| t.value == 0.0) && q.dim == 1 {
        for (s, t) in tops.iter_mut().enumerate() {
            let f = if s == 0 { q.f.clone() } else { Expr::Neg(Box::new(q.f.clone())) };
            let top = crate::expand::isolated(|| choice::reach::reach_over(x, &f, "x", &q.on)).map_or(0.0, |r| r.hi);
            if top > 0.0 && top.is_finite() {
                *t = Mass { expr: num(top), value: top, ..Mass::zero() };
            }
        }
    }
    if let Some(t) = named_nodes(row) {
        let e = crate::parser::parse_with(&t, &crate::expand::names()).map_err(|_| format!("⚙ の「{t}」を、分割の名前（Δ）か点の並び [0,1/4,1] として読めません"))?;
        let d = nodes_of(x, &e)?;
        let nodes: Vec<Mark> = (0..=d.count()).map(|k| (d.at(k), d.expr(k))).collect();
        return Ok(split(&nodes, [tops[0].value, tops[1].value]));
    }
    let n = count(row);
    // 両側に値があれば、高いほうの 1/n ずつ（0 をはさんで同じ刻み）
    let mut highs: Vec<(Mark, bool)> = Vec::new();
    for (s, t) in tops.into_iter().enumerate() {
        highs.push(if t.value.is_infinite() { let v = cap(x, sizes, s, value[s])?; ((v, num(v)), true) } else { ((t.value, t.expr), false) });
    }
    let tall = if highs[1].0 .0 > highs[0].0 .0 { 1 } else { 0 };
    let (top, e) = highs[tall].0.clone();
    if top == 0.0 {
        return Ok(Cuts::default());
    }
    let mark = |k: usize| -> Mark {
        let part = exprs::div(num(k as f64), num(n as f64));
        (top * k as f64 / n as f64, if k == n { e.clone() } else { exprs::mul(e.clone(), part) })
    };
    let side = |s: usize| -> Side {
        let own = highs[s].0 .0;
        if own == 0.0 {
            return Side::default();
        }
        let mut marks = vec![(0.0, num(0.0))];
        for k in 1..=n {
            let usual = mark(k);
            let share = row.settings.number(&key(n, k, s == 1), f64::NAN);
            let moved = if s == 0 { share } else { 1.0 - share } * top;
            // 隣を越えた割合（数え方を変える前のもの）は使わない
            let below = marks[k - 1].0;
            let ok = k < n && moved > below && moved < top;
            marks.push(if ok { (moved, num(moved)) } else if usual.0 > below { usual } else { let v = 0.5 * (below + top); (v, num(v)) });
            // 低いほうの側は、値の届く所まで
            if marks[k].0 >= own * (1.0 - 1e-12) && !highs[s].1 {
                break;
            }
        }
        Side { marks, open: highs[s].1 || own > top }
    };
    Ok([side(0), side(1)])
}

fn key(n: usize, k: usize, minus: bool) -> String {
    format!("cut.{n}.{}{k}", if minus { "m" } else { "" })
}

fn count(row: &Row) -> usize {
    row.settings.number("slicen", COUNT).round().max(1.0).min(1e9) as usize
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// ⚙「値域を刻む」が入っているか
pub(in crate::views::measure) fn on(row: &Row) -> bool {
    row.settings.on("slice", false)
}

/// $\int_Af\,d\mu$ の行の絵
pub(in crate::views::measure) fn scene(row: &Row, x: &mut Expander, q: &Ask) -> Result<Scene, String> {
    let sides = crate::expand::isolated(|| q.sides(x))?;
    let mut sizes = Sizes { q, known: HashMap::new(), plus: sides.minus.value == 0.0 };
    let work = crate::timing::digest(&[&"slices", q, row.params, &crate::expand::current_defs()]);
    let paused = match resume::<HashMap<(usize, u64), f64>>(&work) {
        Resumed::Done(k) | Resumed::Continue(Some(k)) => { sizes.known = k; false }
        Resumed::Paused(k) => { sizes.known = k; true }
        Resumed::Continue(None) => false,
    };
    let mut out = Scene::default();
    let made = cuts(row, x, &mut sizes, [sides.plus.value, sides.minus.value]);
    let cuts = match made {
        Ok(c) => c,
        Err(e) => {
            save(&work, sizes.known, true);
            return Err(e);
        }
    };
    if bands(&cuts) == 0 {
        out.note("関数の値は、ほとんどすべての点で 0 です");
        return Ok(out);
    }
    let integral = Some(sides.plus.value - sides.minus.value).filter(|v| !v.is_nan());
    // 打ち消し合った丸めの残りは 0
    let integral = integral.map(|v| if v.abs() <= 1e-12 * (sides.plus.value + sides.minus.value) { 0.0 } else { v });
    // 段ごとの目盛りと和（刻みを半分ずつ。時間が足りなければ、続きは次の頼みで）
    let job = crate::timing::job();
    let mut late = paused;
    let mut stages: Vec<(Cuts, Option<Total>)> = Vec::new();
    let mut now = cuts.clone();
    let first = [cuts[0].top(), cuts[1].top()];
    let levels = if row.coarse { LEVELS / 2 } else { LEVELS };
    let step = [0, 1].map(|s| cuts[s].count().div_ceil(4).max(1));
    for j in 0..levels {
        if j > 0 {
            now = [now[0].halved(first[0], step[0] << (j - 1)), now[1].halved(first[1], step[1] << (j - 1))];
            if bands(&now) > SMALL {
                break;
            }
        }
        let sum = total(&now, |s, m| {
            if !late || sizes.known.contains_key(&(s, m.0.to_bits())) {
                let v = sizes.size(x, s, m)?;
                late = late || job.out_of_time();
                return Ok(v);
            }
            Err(LATE.into())
        });
        match sum {
            Ok(t) => stages.push((now.clone(), Some(t))),
            Err(e) if e == LATE => {
                note_unfinished(&format!("値域を刻んだ帯 {} 個まで", sizes.known.len()));
                if j == 0 {
                    stages.push((now.clone(), None));
                }
                break;
            }
            Err(e) if j == 0 => return Err(e),
            Err(_) => break,
        }
    }
    let known = std::mem::take(&mut sizes.known);
    save(&work, known, !late);
    if let Some((_, Some(t))) = stages.first() {
        told(row, x, q, &cuts, t, integral, &mut out);
    }
    rows(row, x, q, &cuts, stages[0].1.as_ref(), &mut out);
    graph(&stages, integral, &mut out);
    let sides: Vec<Cuts> = stages.iter().map(|s| s.0.clone()).collect();
    let texts = stages.iter().map(|(c, t)| match t {
        Some(t) => format!("{} 個の帯: 和 {}", bands(c), short(t.value())),
        None => format!("{} 個の帯", bands(c)),
    });
    picture(row, x, q, &sides, texts.collect(), true, &mut out);
    if out.frames.is_none() {
        out.graphs.iter_mut().for_each(|g| g.follow = Follow::None);
    }
    if named_nodes(row).is_none() {
        out.handles = handles(row, &cuts, ribbon(row, x, q));
    }
    Ok(out)
}

const LATE: &str = "計算の途中です";

/// 式で書いた単関数の和の行（$\sum_{k=1}^ny_{k-1}\,\mu(f^{-1}([y_{k-1},y_k)))$）に重ねる絵。ほかの式は `None`
pub(in crate::views::measure) fn written(row: &Row, x: &mut Expander, e: &Expr) -> Option<Scene> {
    let Expr::Binder { op, var: k, args, body } = e else { return None };
    let ([from, to], "sum") = (args.as_slice(), op.as_str()) else { return None };
    let Expr::Bin(BinOp::Mul, a, b) = &**body else { return None };
    let (height, size) = if matches!(&**b, Expr::Op { op, .. } if op == "measure") { (a, b) } else { (b, a) };
    let (Expr::Index { name, index }, Expr::Op { op, args }) = (&**height, &**size) else { return None };
    let ("measure", [m, set]) = (op.as_str(), args.as_slice()) else { return None };
    let before = |e: &Expr| exprs::value(&exprs::put(e, k, &num(7.0)), x.params) == Some(6.0);
    let here = |e: &Expr| *e == exprs::var(k);
    if !before(index) {
        return None;
    }
    // f⁻¹([y_{k−1}, y_k)) か、それと A の共通部分
    fn band(s: &SetE) -> Option<(&String, &SetE)> {
        if let SetE::Preimage(f, b) = s { Some((f, b)) } else { None }
    }
    let set = set_of(set)?;
    let (found, on) = match set {
        SetE::Inter(a, b) if band(a).is_some() => (band(a)?, (**b).clone()),
        SetE::Inter(a, b) => (band(b)?, (**a).clone()),
        s => (band(s)?, SetE::Numbers('ℝ')),
    };
    let SetE::Interval { lo: Expr::Index { name: p, index: i }, hi: Expr::Index { name: r, index: j }, lo_open: false, hi_open: true } = found.1 else { return None };
    if p != name || r != name || !before(i) || !here(j) {
        return None;
    }
    let f = found.0.clone();
    let d = crate::expand::isolated(|| nodes_of(x, &Expr::Var(name.clone()))).ok()?;
    let to = crate::views::partition::bounds(x, k, args_of(from, to).as_slice(), body).ok().flatten().and_then(|v| v.get(1).cloned()).unwrap_or_else(|| to.clone());
    let whole = exprs::value(from, x.params) == Some(1.0) && exprs::value(&to, x.params) == Some(d.count() as f64);
    // 負の値の帯では、書いた式の y_{k−1} は 0 から遠い側になるので、同じ絵にならない
    if !whole || d.at(0) < 0.0 {
        return None;
    }
    crate::expand::isolated(|| {
        let m = super::super::measure_value(x, m).ok()?;
        let q = Ask::of(x, &Expr::Var(f), "x", &on, m).ok()?;
        let mut marks: Vec<Mark> = (0..=d.count()).map(|k| (d.at(k), d.expr(k))).collect();
        if marks[0].0 > 0.0 {
            marks.insert(0, (0.0, num(0.0)));
        }
        let cuts: Cuts = [Side { marks, open: false }, Side::default()];
        let mut out = Scene::default();
        out.note("帯の高さは、その帯の下の目盛り y_{k−1}。同じ色の x の集まりの大きさを掛けて足します");
        picture(row, x, &q, &[cuts], Vec::new(), false, &mut out);
        Some(out)
    })
}

fn args_of(a: &Expr, b: &Expr) -> Vec<Expr> {
    vec![a.clone(), b.clone()]
}

// ---------------------------------------------------------------------------
// 説明とボタン
// ---------------------------------------------------------------------------

fn told(row: &Row, x: &mut Expander, q: &Ask, cuts: &Cuts, t: &Total, integral: Option<f64>, out: &mut Scene) {
    let v = t.value();
    let (two, one) = (cuts[0].count() > 0 && cuts[1].count() > 0, usize::from(cuts[0].count() == 0));
    // 厳密値: 帯が少ないときだけ、式のまま足し直す
    let mut exact = None;
    if bands(cuts) <= EXACT && v.is_finite() {
        exact = crate::expand::isolated(|| -> Option<String> {
            let mut sizes = Sizes { q, known: HashMap::new(), plus: cuts[1].marks.is_empty() };
            let mut terms = Vec::new();
            for (s, side) in cuts.iter().enumerate() {
                for w in side.marks.windows(2) {
                    let m = sizes.mass(x, s, &w[1]).ok().filter(|m| m.exact)?;
                    if m.value != 0.0 {
                        let one = exprs::mul(sub(w[1].1.clone(), w[0].1.clone()), m.expr);
                        terms.push(if s == 0 { one } else { Expr::Neg(Box::new(one)) });
                    }
                }
            }
            form::exact_value(x, &exprs::total(terms), v)
        });
    }
    let (n, sure) = form::number_tex(v);
    let shown = match &exact {
        Some(t) if *t != n => format!("={t}{}", if t.contains('\\') { format!("{}{n}", if sure { "=" } else { "\\approx " }) } else { String::new() }),
        _ => format!("{}{n}", if sure { "=" } else { "\\approx " }),
    };
    let mu = "\\mu";
    let head = if two {
        format!("\\sum_ky_{{k-1}}\\,{mu}\\left(f^+\\in\\left[y_{{k-1}},y_k\\right)\\right)-\\sum_ky_{{k-1}}\\,{mu}\\left(f^-\\in\\left[y_{{k-1}},y_k\\right)\\right)")
    } else {
        format!("{}\\sum_ky_{{k-1}}\\,{mu}\\left({}\\in\\left[y_{{k-1}},y_k\\right)\\right)", if one == 1 { "-" } else { "" }, if one == 1 { "f^-" } else { "f" })
    };
    out.note(format!("${head}{shown}$"));
    if two {
        out.note(format!("正の部分の和 {}、負の部分の和 {} の差（負の値は、0 に近い側の目盛りで）", short(t.near[0]), short(t.near[1])));
    }
    // 帯ごとの項
    if !two && cuts[one].count() <= TOLD {
        let side = &cuts[one];
        let mut terms: Vec<String> = side.marks.iter().zip(&t.sizes[one]).map(|(m, g)| format!("{}·{}", short(m.0), if g.is_nan() { "?".into() } else { short(*g) })).collect();
        // いちばん上の目盛りちょうどの所に大きさが無ければ、書かない
        if t.sizes[one].last() == Some(&0.0) {
            terms.pop();
        }
        out.note(format!("帯ごとに「高さ·大きさ」: {}{}", if one == 1 { "−(" } else { "" }, terms.join(" + ")) + if one == 1 { ")" } else { "" });
    }
    if let Some(i) = integral {
        let far = t.outer();
        let gap = if i.is_finite() && v.is_finite() {
            let d = v - i;
            let d = if d.abs() <= 1e-12 * (1.0 + i.abs()) { 0.0 } else { d };
            format!("∫ = {} との差 {}", short(i), short(d).replace('-', "−"))
        } else {
            format!("∫ = {}", short(i).replace("inf", "∞"))
        };
        let up = if far.is_finite() { format!("。1 つ外の目盛り y_k で足すと {}", short(far)) } else { String::new() };
        out.note(format!("{gap}{up}"));
    }
    for (s, side) in cuts.iter().enumerate().filter(|(_, s)| s.open) {
        out.note(format!("値は {} {} より外まで続くので、そこから先は {} の高さで足しています", if s == 0 { "" } else { "−" }, short(side.top()), short(side.top())).replace("は  ", "は "));
    }
    if q.measure.parts.iter().any(|p| matches!(p.kind, Kind::Density(_))) && asks_rational(x, &q.f, q.dim).unwrap_or(false) {
        out.note("有理数の点の集まりは、どの帯に入っても長さ 0 なので、和に効きません");
    }
    if q.dim == 1 && q.measure.parts.iter().any(|p| matches!(&p.kind, Kind::Density(g) if g.uses_var("x"))) {
        out.note("密度のある測度なので、塗った面積ではなく「高さ·測度」が項の値です");
    }
    if named_nodes(row).is_some() {
        out.note("目盛りは、分割の行で動かせます（その行の ⚙「置く軸」を縦にすると、縦の軸の上でつかめます）");
    }
}

/// ボタン「この和を行にする」（分割の行と、Σ の行）
fn rows(_: &Row, x: &mut Expander, q: &Ask, cuts: &Cuts, t: Option<&Total>, out: &mut Scene) {
    let Some(t) = t else { return };
    let made = || -> Option<Vec<String>> {
        let defs = crate::expand::current_defs();
        let free = |n: &str| !x.params.contains_key(n) && defs.get(n).is_none() && defs.views.get(n).is_none() && defs.seq(n).is_none() && !crate::expand::is_set_name(n);
        let mut rows = Vec::new();
        // 関数の名前（式で書いた関数なら、名前を付ける行を足す）
        let own = if let Expr::Apply { name, primes: 0, args } = &q.f { (args.as_slice() == [exprs::var("x")]).then(|| form::name_tex(name)) } else { None };
        let f = match own {
            Some(f) if q.dim == 1 => f,
            _ if q.dim == 1 => {
                let f = ["f", "g", "h", "F", "G", "H"].into_iter().find(|n| free(n))?;
                let body = crate::ellipsis::tex_of(&q.f);
                if body.contains("\\ldots") {
                    return None;
                }
                rows.push(format!("{f}\\left(x\\right)={body}"));
                f.to_string()
            }
            _ => return None,
        };
        // 測度の名前
        let mu = measure_tex(&q.measure)?;
        let on = if q.on == SetE::Numbers('ℝ') { String::new() } else { format!("\\cap {}", grouped(&choice::set_tex(&q.on, &num(0.0))?)) };
        // 点の文字と、分割の名前
        let taken = |l: &str| !free(l) || defs.views.lines().iter().any(|v| v.contains(&format!("{l}_0")) || v.contains(&format!("{l}_(")));
        let y = ["y", "v", "u", "s", "p"].into_iter().find(|l| !taken(l))?;
        let delta = if defs.views.get("Delta").is_none() && !x.params.contains_key("Delta") {
            String::new()
        } else {
            let k = (1..100).find(|k| free(&format!("Delta{k}")))?;
            format!("\\Delta_{{{k}}}:")
        };
        let tex = |v: f64, e: &Expr| {
            let (n, sure) = form::number_tex(v);
            if sure { return n; }
            let t = crate::ellipsis::tex_of(e);
            if super::rounded(e) || t.contains("\\ldots") { format!("{v}") } else { t }
        };
        // 目盛りを、下から上へ並べる
        let mut all: Vec<Mark> = cuts[1].marks.iter().skip(1).rev().map(|m| (-m.0, Expr::Neg(Box::new(m.1.clone())))).collect();
        let zero = all.len();
        all.extend(if cuts[0].marks.is_empty() { &cuts[1].marks[..1] } else { &cuts[0].marks[..] }.iter().cloned());
        let n = all.len() - 1;
        let sub = |k: usize| if k < 10 { format!("{k}") } else { format!("{{{k}}}") };
        let (a, b) = (all[0].0, all[n].0);
        let even = all.iter().enumerate().all(|(k, m)| (m.0 - (a + (b - a) * k as f64 / n as f64)).abs() <= 1e-12 * (b - a));
        rows.push(if even && n > 1 {
            format!("{delta}{}={y}_0<\\cdots<{y}_{}={}", tex(a, &all[0].1), sub(n), tex(b, &all[n].1))
        } else if n <= 60 {
            let links: Vec<String> = all.iter().enumerate().map(|(k, m)| if k == n && n > 0 { format!("{y}_{}={}", sub(k), tex(m.0, &m.1)) } else { format!("{}={y}_{}", tex(m.0, &m.1), sub(k)) }).collect();
            format!("{delta}{}", links.join("<"))
        } else {
            return None;
        });
        let part = |from: usize, to: usize, up: bool| {
            let (h, l, r) = if up { ("k-1", "[", ")") } else { ("k", "(", "]") };
            let h = if h == "k" { "k".to_string() } else { format!("{{{h}}}") };
            format!("\\sum_{{k={from}}}^{{{to}}}{y}_{h}\\,{mu}\\left({f}^{{-1}}\\left(\\left{l}{y}_{{k-1}},{y}_k\\right{r}\\right){on}\\right)")
        };
        let mut sums = Vec::new();
        if n > zero {
            sums.push(part(zero + 1, n, true));
            if t.sizes[0].last().is_some_and(|v| *v > 0.0) {
                sums.push(format!("{y}_{}\\,{mu}\\left({f}^{{-1}}\\left(\\left[{y}_{},\\infty\\right)\\right){on}\\right)", sub(n), sub(n)));
            }
        }
        if zero > 0 {
            sums.push(part(1, zero, false));
            if t.sizes[1].last().is_some_and(|v| *v > 0.0) {
                sums.push(format!("{y}_0\\,{mu}\\left({f}^{{-1}}\\left(\\left(-\\infty,{y}_0\\right]\\right){on}\\right)"));
            }
        }
        rows.push(sums.join("+"));
        Some(rows)
    };
    if let Some(rows) = made() {
        out.actions.push(Action { label: "この和を行にする".into(), what: Act::AddRows(rows) });
    }
}

/// 集合の式が ∪・∖ なら、括弧で包む
fn grouped(t: &str) -> String {
    if ["\\cup", "\\cap", "\\setminus"].iter().any(|o| t.contains(o)) { format!("\\left({t}\\right)") } else { t.into() }
}

/// 測度の LaTeX: λ・数える測度・決めた名前（名前で書いていない測度は `None`）
fn measure_tex(m: &Measure) -> Option<String> {
    if let Some(name) = &m.assumed {
        return Some(match name.as_str() {
            "μ" => "\\mu".into(),
            "ν" => "\\nu".into(),
            "λ" => "\\lambda".into(),
            n => form::name_tex(n),
        });
    }
    let plain = |p: &super::super::mass::Part| p.on.is_none() && p.scale == num(1.0);
    match m.parts.as_slice() {
        [p] if plain(p) && matches!(&p.kind, Kind::Density(g) if *g == num(1.0)) => Some("\\lambda".into()),
        [p] if plain(p) && matches!(p.kind, Kind::Count) => Some("\\#".into()),
        // 名前で決めた測度: 同じ中身の行を探す
        _ => {
            let defs = crate::expand::current_defs();
            let mut names = defs.views.iter().filter(|c| c.marks.iter().any(|k| k.ends_with(crate::parser::MEASURE)));
            let params = crate::eval::Params::new();
            let mut x = Expander::new(&defs, &params);
            let same = |x: &mut Expander, n: &str| super::super::measure_value(x, &Expr::Var(n.into())).is_ok_and(|v| format!("{:?}", v.parts) == format!("{:?}", m.parts));
            names.find(|c| same(&mut x, c.name())).map(|c| form::name_tex(c.name()))
        }
    }
}

/// 刻みごとの和が ∫ の値へ近づく様子
fn graph(stages: &[(Cuts, Option<Total>)], integral: Option<f64>, out: &mut Scene) {
    let done: Vec<(&Cuts, &Total)> = stages.iter().filter_map(|(c, t)| Some((c, t.as_ref()?))).collect();
    if done.len() < 2 {
        return;
    }
    let finite = |v: f64| if v.is_finite() { v } else { f64::NAN };
    let mut series = vec![Series { name: "刻んだ和".into(), ys: done.iter().map(|d| finite(d.1.value())).collect() }];
    let far: Vec<f64> = done.iter().map(|d| finite(d.1.outer())).collect();
    if far.iter().any(|v| v.is_finite()) {
        series.push(Series { name: "1 つ外の目盛りで足す".into(), ys: far });
    }
    if let Some(i) = integral.filter(|v| v.is_finite()) {
        series.push(Series { name: "∫".into(), ys: vec![i; done.len()] });
    }
    if series[0].ys.iter().any(|v| v.is_finite()) {
        out.graphs.push(MiniSeries { title: "帯の数を増やしたときの和".into(), xs: done.iter().map(|d| bands(d.0) as f64).collect(), series, log: [true, false], follow: Follow::Frames });
    }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 積分する集合の、見えている左端と右端
fn extent(row: &Row, x: &mut Expander, q: &Ask) -> Option<(f64, f64)> {
    let line = axis(row);
    let (dense, bars) = super::draw::gather(&line, x, q);
    let ends = dense.iter().flat_map(|d| d.0.iter().flat_map(|s| [s.lo, s.hi])).chain(bars.iter().map(|b| b.0));
    let (a, b) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    (a <= b).then_some((a.max(line.lo), b.min(line.hi)))
}

/// 縦の目盛りの色の帯の、左端と右端（集合のすぐ左。左にはみ出すなら、表示範囲の左端）
fn ribbon(row: &Row, x: &mut Expander, q: &Ask) -> [f64; 2] {
    let wide = row.view[1] - row.view[0];
    let a = extent(row, x, q).map_or(row.view[0], |e| e.0);
    let right = (a - 0.012 * wide).max(row.view[0] + 0.022 * wide);
    [right - 0.018 * wide, right]
}

/// 塗りの層 1 枚分
#[derive(Default)]
struct Paint {
    points: Vec<P3>,
    values: Vec<f32>,
}

impl Paint {
    fn block(&mut self, row: &Row, x: [f64; 2], y: [f64; 2], color: f64) {
        let c = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]].map(|p| row.place(&[p[0], p[1], 0.0]));
        self.points.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
        self.values.extend([color as f32; 6]);
    }
}

/// 帯の色（0〜1。いちばん下の帯からいちばん上の目盛りまで）
fn color(cuts: &Cuts, first: &Cuts, side: usize, k: usize) -> f64 {
    let (lo, hi) = (-first[1].top(), first[0].top());
    let m = &cuts[side].marks;
    let mid = if k + 1 < m.len() { 0.5 * (m[k].0 + m[k + 1].0) } else { m[k].0 };
    let y = if side == 0 { mid } else { -mid };
    ((y - lo) / (hi - lo)).clamp(0.0, 1.0)
}

/// 同じ帯の値を取る x の区間: 左端・右端・側・帯の番号
type Run = (f64, f64, usize, usize);

/// 数直線の関数の値を、帯ごとの x の区間に分ける
fn runs(f: &Program, a: f64, b: f64, wide: f64, cuts: &Cuts, fine: bool) -> Vec<Run> {
    let n = ((SAMPLES * (b - a) / wide).ceil() as usize).max(8);
    let place = |v: f64| -> Option<(usize, usize)> {
        let s = usize::from(v < 0.0);
        (!v.is_nan() && !cuts[s].marks.is_empty()).then(|| (s, cuts[s].band(v.abs())))
    };
    let at = |t: f64| -> f64 {
        let mut v = [f64::NAN];
        f.eval_batch_real(&[&[t]], &mut v);
        v[0]
    };
    let xs: Vec<f64> = (0..n).map(|k| a + (b - a) * (k as f64 + 0.5) / n as f64).collect();
    let mut v = vec![f64::NAN; n];
    f.eval_batch_real(&[&xs], &mut v);
    let mut out: Vec<Run> = Vec::new();
    let mut push = |a: f64, b: f64, p: Option<(usize, usize)>| {
        let Some((s, k)) = p else { return };
        match out.last_mut() {
            Some(l) if (l.2, l.3) == (s, k) && l.1 == a => l.1 = b,
            _ => out.push((a, b, s, k)),
        }
    };
    let mut from = a;
    for i in 0..n {
        let here = place(v[i]);
        let Some(next) = xs.get(i + 1) else {
            push(from, b, here);
            break;
        };
        let there = place(v[i + 1]);
        if here == there {
            continue;
        }
        if !fine {
            let mid = 0.5 * (xs[i] + next);
            push(from, mid, here);
            from = mid;
            continue;
        }
        // 色の変わる所を、半分ずつにして詰める（急な所では、間の帯も順に）
        let (mut p, mut now) = (xs[i], here);
        for _ in 0..64 {
            let (mut l, mut r) = (p, *next);
            for _ in 0..40 {
                let m = 0.5 * (l + r);
                if place(at(m)) == now { l = m } else { r = m }
            }
            push(from, r, now);
            (from, p) = (r, r);
            now = place(at(r));
            if now == there {
                break;
            }
        }
        if now != there {
            push(from, *next, now);
            from = *next;
        }
    }
    out
}

/// 曲線の点（値の無い所と跳びで切る。終わりは切れ目）
pub(super) fn trace(line: &Line, xs: &[f64], ys: &[f64]) -> Vec<P3> {
    let (wide, far) = (line.hi - line.lo, 50.0 * line.tall);
    let mut out = Vec::with_capacity(xs.len() + 1);
    let mut last: Option<(f64, f64)> = None;
    for (x, y) in xs.iter().zip(ys) {
        // 画面の上で 40 倍より急に、高さの 1/20 より大きく変わる所は、線でつながない
        let jump = last.is_some_and(|(p, q)| (y - q).abs() > 0.05 * line.tall && (y - q).abs() / line.tall > 40.0 * (x - p) / wide);
        if y.is_nan() || jump {
            out.push(BREAK);
        }
        if !y.is_nan() {
            out.push(line.row.place(&[*x, y.clamp(-far, far), 0.0]));
            last = Some((*x, *y));
        }
    }
    out.push(BREAK);
    out
}

/// 段ごとの絵を ▶ のコマにする（`handles` は、⚙ の行か。Σ で書いた行は 1 段だけ）
fn picture(row: &Row, x: &mut Expander, q: &Ask, stages: &[Cuts], texts: Vec<String>, own: bool, out: &mut Scene) {
    if q.dim == 2 && row.flat {
        flat(row, x, q, &stages[0], out);
        return;
    }
    if q.dim != 1 {
        return;
    }
    let line: Line = axis(row);
    let Ok(f) = almost(x, &q.f, 1).and_then(|e| x.scalar(&e)).and_then(|e| Program::compile_with(&e, &["x"], x.params)) else { return };
    let (dense, bars) = super::draw::gather(&line, x, q);
    let wide = line.hi - line.lo;
    let thick = 0.03 * line.tall;
    let Some((_, right)) = extent(row, x, q) else { return };
    let rib = ribbon(row, x, q);
    let mut spans: Vec<(f64, f64)> = dense.iter().flat_map(|d| d.0.iter().map(|s| (s.lo.max(line.lo), s.hi.min(line.hi)))).filter(|s| s.1 > s.0).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans.dedup_by(|b, a| if b.0 <= a.1 { a.1 = a.1.max(b.1); true } else { false });
    // 積分する関数の曲線
    let mut curve: Vec<P3> = Vec::new();
    for (a, b) in &spans {
        let n = ((600.0 * (b - a) / wide).ceil() as usize).max(2);
        let xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * (k as f64).clamp(1e-6, n as f64 - 1e-6) / n as f64).collect();
        let mut v = vec![f64::NAN; xs.len()];
        f.eval_batch_real(&[&xs], &mut v);
        curve.extend(trace(&line, &xs, &v));
    }
    let (mut main, mut pale) = (Paint::default(), Paint::default());
    let (mut tops, mut rules): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
    let mut dots: Vec<P3> = Vec::new();
    let mut shown: [Vec<f64>; 5] = Default::default();
    for cuts in stages {
        let start = [main.points.len(), pale.points.len(), tops.len(), rules.len(), dots.len()];
        let level = |s: usize, k: usize| if s == 0 { cuts[s].marks[k].0 } else { -cuts[s].marks[k].0 };
        // 帯の値を取る x の集まり: 軸に沿った色（柱と反対の側に）と、柱
        let column = |main: &mut Paint, x: [f64; 2], s: usize, k: usize| {
            let c = color(cuts, &stages[0], s, k);
            let y = level(s, k);
            main.block(row, x, if s == 0 { [-1.3 * thick, -0.3 * thick] } else { [0.3 * thick, 1.3 * thick] }, c);
            if y != 0.0 {
                main.block(row, x, [0.0, y], c);
            }
        };
        let fine = bands(cuts) <= FINE;
        let ruled = bands(cuts) <= RULED;
        // 横の帯: 柱の重ならない所だけに薄く（柱の色が、軸の上の色と同じに見えるように）
        let across = |pale: &mut Paint, x: [f64; 2], s: usize, k: usize| {
            for (t, side) in cuts.iter().enumerate().filter(|_| ruled) {
                for j in (0..side.count()).filter(|j| t != s || *j >= k) {
                    pale.block(row, x, [level(t, j), level(t, j + 1)], color(cuts, &stages[0], t, j));
                }
            }
        };
        // 点の重みの所は、柱を細く分けて描く（重ねて塗ると色が変わる）
        let thin = 0.004 * wide;
        let atoms: Vec<&(f64, f64, f64)> = bars.iter().filter(|b| !b.1.is_nan() && b.2 != 0.0 && !cuts[usize::from(b.1 < 0.0)].marks.is_empty()).collect();
        let holes = |a: f64, b: f64| -> Vec<(f64, f64)> {
            let mut out = vec![(a, b)];
            for at in &atoms {
                out = out.into_iter().flat_map(|(p, q)| [(p, q.min(at.0 - thin)), (p.max(at.0 + thin), q)]).filter(|s| s.1 > s.0).collect();
            }
            out
        };
        for (a, b) in &spans {
            for (p, r, s, k) in runs(&f, *a, *b, wide, cuts, fine) {
                // 書いた和（own でない）は、いちばん上の目盛り以上の所を足さない
                if !own && k == cuts[s].count() {
                    continue;
                }
                for (p, r) in holes(p, r) {
                    column(&mut main, [p, r], s, k);
                }
                across(&mut pale, [p, r], s, k);
                let y = level(s, k);
                tops.extend([row.place(&[p, y, 0.0]), row.place(&[r, y, 0.0]), BREAK]);
            }
        }
        for (at, v, _) in &atoms {
            let s = usize::from(*v < 0.0);
            let k = cuts[s].band(v.abs());
            if own || k < cuts[s].count() {
                column(&mut main, [at - thin, at + thin], s, k);
                dots.push(row.place(&[*at, level(s, k), 0.0]));
            }
        }
        // 縦の目盛りの色と、横の帯
        for (s, side) in cuts.iter().enumerate() {
            for k in 0..side.count() {
                let (c, y) = (color(cuts, &stages[0], s, k), [level(s, k), level(s, k + 1)]);
                main.block(row, rib, y, c);
            }
            if ruled {
                for k in 0..side.marks.len() {
                    let y = level(s, k);
                    rules.extend([row.place(&[rib[0], y, 0.0]), row.place(&[right, y, 0.0]), BREAK]);
                }
            }
        }
        for ((list, from), to) in shown.iter_mut().zip(start).zip([main.points.len(), pale.points.len(), tops.len(), rules.len(), dots.len()]) {
            list.extend([from as f64, (to - from) as f64]);
        }
    }
    let one = |p: Paint, role: Role, name: &str| Layer { range: Some((0.0, 1.0)), ..Layer::new(role, &p.points).colored(p.values, Palette::Value).named(name) };
    let targets = [
        Target::Fills(out.fill(one(main, Role::Main, "帯の色（同じ色の x の集まり）"))),
        Target::Fills(out.fill(one(pale, Role::Faint, ""))),
        Target::Lines(out.line(Layer::new(Role::Main, &tops).named("刻んだ高さの関数"))),
        Target::Lines(out.line(Layer::new(Role::Faint, &rules))),
        Target::Points(out.point(Layer::new(Role::Main, &dots).named(if dots.is_empty() { "" } else { POINTS }))),
    ];
    // 重みの札（個数で足すときの 1 は書かない）
    if bars.len() <= TAGGED {
        for b in bars.iter().filter(|b| b.2 != 1.0 && !b.1.is_nan()) {
            out.labels.push(Label { at: row.place(&[b.0, b.1 + 0.03 * line.tall, 0.0]), text: format!("×{}", short(b.2)), role: Role::Main });
        }
    }
    if curve.iter().any(|p| !p[0].is_nan()) {
        out.line(Layer::new(Role::Aux, &curve).tone(1).named("積分する関数"));
    }
    if stages.len() > 1 {
        let tracks = targets.into_iter().zip(shown).map(|(target, data)| Track { target, part: Part::Shown, data }).collect();
        out.frames = Some(Frames { name: "帯".into(), times: stages.iter().map(|c| bands(c) as f64).collect(), at: 0, tracks, texts });
    }
    let first = &stages[0];
    if bands(first) <= TAGGED {
        for (s, side) in first.iter().enumerate() {
            for (k, m) in side.marks.iter().enumerate().filter(|(k, _)| s == 0 || *k > 0) {
                let v = if s == 0 { m.0 } else { -m.0 };
                let _ = k;
                out.labels.push(Label { at: row.place(&[rib[0] - 0.022 * wide, v, 0.0]), text: short(v).replace('-', "−"), role: Role::Main });
            }
        }
    }
}

/// 平面の集合の上: 刻んだ高さの関数の色のマス
fn flat(row: &Row, x: &mut Expander, q: &Ask, cuts: &Cuts, out: &mut Scene) {
    let Ok(e) = almost(x, &q.f, 2).and_then(|e| x.scalar(&e)) else { return };
    if bands(cuts) > RULED {
        return;
    }
    // 外の目盛りから順に「e ≥ y なら y」
    let mut args = Vec::new();
    for (s, side) in cuts.iter().enumerate() {
        for m in side.marks.iter().rev().filter(|m| m.0 > 0.0) {
            let (margin, v) = if s == 0 { (sub(e.clone(), num(m.0)), m.0) } else { (sub(num(-m.0), e.clone()), -m.0) };
            args.extend([num(1.0), num(0.0), margin, num(v)]);
        }
    }
    args.extend([num(0.0), num(0.0), num(0.0)]);
    let step = Expr::Call(Func::Piece, args);
    let mut m = q.measure.clone();
    for p in &mut m.parts {
        if let Kind::Density(g) = &mut p.kind {
            *g = exprs::mul(step.clone(), g.clone());
        }
    }
    plane(out, row, &m, Some(&q.on));
}

/// つかめる目盛り（いちばん外の目盛りと 0 は、値の範囲で決まるので動かない）
fn handles(row: &Row, cuts: &Cuts, rib: [f64; 2]) -> Vec<InputPoint> {
    let n = count(row);
    if n > RULED || row.settings.text("slicen").is_some_and(|t| t.trim().parse::<f64>().is_err() && !t.trim().is_empty()) {
        return Vec::new();
    }
    let top = cuts[0].top().max(cuts[1].top());
    let mut out = Vec::new();
    for (s, side) in cuts.iter().enumerate() {
        for k in 1..side.count() {
            let (a, v, b) = (side.marks[k - 1].0, side.marks[k].0, side.marks[k + 1].0);
            let gap = 1e-3 * (b - a);
            let (y, within, ends) = if s == 0 { (v, [a + gap, b - gap], (0.0, top)) } else { (-v, [-b + gap, -a - gap], (-top, 0.0)) };
            out.push(InputPoint {
                at: row.place(&[0.5 * (rib[0] + rib[1]), y, 0.0]),
                write: [Write::None, Write::Share(key(n, k, s == 1), ends.0, ends.1), Write::None],
                within: Some(within),
            });
        }
    }
    out
}
