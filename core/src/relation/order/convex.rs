//! 凸性（弦の判定。`docs/plan-relations.md` の PO1。文書 13）: 1 変数の関数の定義の行と、2D の集合の定義の行の ⚙「凸か調べる」（D16）。
//!
//! - 関数 f: 範囲（画面 V の横）の 97 点（と整数・0）の組 x₁・x₂ と t ∈ {1/2, 1/4, 3/4} で、
//!   f(t x₁ + (1 − t) x₂) ≤ t f(x₁) + (1 − t) f(x₂) を調べる。余白 10⁻⁹(1 + |値|) を超えて破れたら ✗（弦の中の点がグラフより下 = エピグラフの外）。
//!   見つけた弦は、値を計算し直して余白 10 倍でも破れるときだけ使う（`docs/plan-relations.md` の 6 章の「間違った ✗」）。
//!   出す弦は、端が両方とも整数の組を先に、その中で破れのいちばん大きいもの（読みやすい数で、図で見える大きさ）
//! - 2D の集合: 画面 V の格子で中の点（3 値の所属で確かに入る点）を集め、256 点の組の線分の 7 点のどれかが確かに「入らない」なら ✗。
//!   格子の 4 つの角が全部入る桝の中の点は調べない（速さのため。桝より細いくぼみは見落としうる）。出す弦は、7 点のうち桝の角が全部入らない点
//!   （はっきり外の点）がいちばん多いもの（同じなら長いほう。無ければ、はみ出る弦のうちいちばん長いもの）。端を整数・小数 1 桁・2 桁に丸めても破れるなら丸める
//! - 破れなければ「反例なし」（証明ではない。D4）。結果は数だけ返し、文は画面（`relationText.ts` の `convexText`）が作る

use std::cell::{Cell, RefCell};

use crate::eval::{as_real, Params, Program};
use crate::parser::{Expr, Formula, SetE};
use crate::relation::judge::{Grade, Indicator, Tri};
use crate::relation::{Declared, Relation, Side};
use num_complex::Complex64 as C;

/// 関数の標本の等間隔の点の数
pub const EVEN_SAMPLES: usize = 97;
/// 関数の標本に足す整数の数の上限
const MAX_INTEGERS: usize = 64;
/// 関数の弦の上の点の位置 t（1/2 を先に: 証拠の点が読みやすい数になる）
const FUNCTION_TS: [f64; 3] = [0.5, 0.25, 0.75];
/// 集合の中の標本の数
pub const SET_SAMPLES: usize = 256;
/// 集合の線分の上の 7 点
const SET_TS: [f64; 7] = [0.5, 0.25, 0.75, 0.125, 0.375, 0.625, 0.875];
/// 集合の格子の 1 辺の点の数
const GRID: usize = 64;
/// [`Convexity::flatten`] の長さ
pub const LENGTH: usize = 17;

/// 調べたもの
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 1 変数の関数（エピグラフが凸か）
    Function = 0,
    /// 2D の集合
    Set = 1,
}

/// ✗ の理由・調べられなかった理由
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// 弦の中の点がはみ出た（関数はグラフより下、集合は入らない）
    Outside = 0,
    /// 弦の中の点で f が定義されない（関数の定義域が凸でない）
    Undefined = 1,
    /// 中の点が見つからない（集合が曲線だけ・画面の外・小さすぎる）。判定できない
    NoInterior = 2,
}

/// はみ出た弦
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chord {
    /// 弦の端の 2 点
    pub a: [f64; 2],
    pub b: [f64; 2],
    /// 弦の中の、はみ出た点
    pub at: [f64; 2],
    /// 関数なら f(at の横)（定義されなければ NaN）。集合なら NaN
    pub value: f64,
}

/// 凸性の判定
#[derive(Debug, Clone, PartialEq)]
pub struct Convexity {
    pub kind: Kind,
    /// [`Grade::Refuted`]（✗）・[`Grade::NoCounterexample`]（反例なし）・[`Grade::Unknown`]（判定できない）
    pub grade: Grade,
    /// 調べた範囲 [横の最小, 最大, 縦の最小, 最大]（関数の縦は使わない）
    pub range: [f64; 4],
    /// 標本の点の数
    pub samples: usize,
    /// 調べた組の数
    pub pairs: usize,
    pub chord: Option<Chord>,
    pub cause: Cause,
}

impl Convexity {
    /// 画面に渡す並び（[`LENGTH`] 個）: [種類（0 関数・1 集合）, 格, 横の最小, 最大, 縦の最小, 最大, 標本の点の数, 組の数,
    /// 端 a の横, 縦, 端 b の横, 縦, はみ出た点の横, 縦, f(はみ出た点の横), 理由（0 はみ出た・1 定義されない・2 中の点が無い）, 時間 ms]。
    /// 弦が無ければ弦の 7 個は NaN、時間は呼ぶ側が入れる（ここでは 0）
    pub fn flatten(&self) -> Vec<f64> {
        let mut v = vec![self.kind as u8 as f64, self.grade as u8 as f64];
        v.extend(self.range);
        v.extend([self.samples as f64, self.pairs as f64]);
        match &self.chord {
            Some(c) => v.extend([c.a[0], c.a[1], c.b[0], c.b[1], c.at[0], c.at[1], c.value]),
            None => v.extend([f64::NAN; 7]),
        }
        v.extend([self.cause as u8 as f64, 0.0]);
        v
    }
}

fn eval(p: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    out.into_iter().map(as_real).collect()
}

fn is_integer(x: f64) -> bool {
    x.fract() == 0.0
}

/// 関数の標本: 等間隔の 97 点・範囲の中の整数（64 個まで。多ければ間引く）・0。見やすい順（整数を |x| の小さい順に先に、
/// ほかは粗い所から細かい所へ）に並べる。組を前から調べるので、証拠の弦の端が読みやすい数になる
fn samples(lo: f64, hi: f64) -> Vec<f64> {
    let n = EVEN_SAMPLES;
    let mut out: Vec<f64> = (0..n).map(|k| if k + 1 == n { hi } else { lo + (hi - lo) * k as f64 / (n - 1) as f64 }).collect();
    let (a, b) = (lo.ceil(), hi.floor());
    if a <= b && (b - a) < 1e15 {
        let step = ((b - a + 1.0) / MAX_INTEGERS as f64).ceil().max(1.0);
        let mut x = (a / step).ceil() * step;
        while x <= b {
            out.push(x);
            x += step;
        }
    }
    if lo <= 0.0 && 0.0 <= hi {
        out.push(0.0);
    }
    let mut out: Vec<f64> = out.into_iter().map(|x| x + 0.0).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    let (mut ints, rest): (Vec<f64>, Vec<f64>) = out.into_iter().partition(|x| is_integer(*x));
    ints.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then((*a < 0.0).cmp(&(*b < 0.0))));
    // 粗い所から: 添字の末尾の 0 のビットが多いほど先
    let mut rest: Vec<(usize, f64)> = rest.into_iter().enumerate().collect();
    rest.sort_by_key(|(i, _)| (std::cmp::Reverse(if *i == 0 { usize::BITS } else { i.trailing_zeros() }), *i));
    ints.extend(rest.into_iter().map(|(_, x)| x));
    ints
}

/// 弦の中の点 f(m) と弦の値 c の破れ（余白 `margin` 倍）。f(m) が定義されなければ [`Cause::Undefined`]
fn broken(fm: f64, c: f64, margin: f64) -> Option<Cause> {
    if fm.is_nan() || fm == f64::INFINITY {
        return Some(Cause::Undefined);
    }
    let eps = 1e-9 * margin * (1.0 + fm.abs().max(c.abs()));
    (fm > c + eps).then_some(Cause::Outside)
}

/// 1 変数の関数 `f`（変数 `var`）が凸か、範囲 `range` の標本の弦で調べる（PO1 の 2）
pub fn chords(f: &Expr, var: &str, params: &Params, range: (f64, f64)) -> Result<Convexity, String> {
    let (lo, hi) = range;
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return Err("範囲が正しくありません".into());
    }
    let p = Program::compile_with(f, &[var], params)?;
    let xs = samples(lo, hi);
    let fs = eval(&p, &xs);
    // 端は f が定義された点だけ
    let pts: Vec<(f64, f64)> = xs.iter().zip(&fs).filter(|(_, v)| v.is_finite()).map(|(x, v)| (*x, *v)).collect();
    let mut out = Convexity { kind: Kind::Function, grade: Grade::NoCounterexample, range: [lo, hi, f64::NAN, f64::NAN], samples: xs.len(), pairs: 0, chord: None, cause: Cause::Outside };
    if pts.len() < 2 {
        out.grade = Grade::Unknown;
        out.cause = Cause::NoInterior;
        return Ok(out);
    }
    // 弦の中の点をまとめて計算する（組ごとに 3 点）
    let mut ms = Vec::with_capacity(pts.len() * (pts.len() - 1) / 2 * FUNCTION_TS.len());
    for i in 1..pts.len() {
        for j in 0..i {
            for t in FUNCTION_TS {
                // 丸めの誤差で 0 から少しずれた点（−0.73 と 0.73 の中点の 10⁻¹⁶ など）は 0 にそろえる
                let (a, b) = (pts[i].0, pts[j].0);
                let m = t * a + (1.0 - t) * b;
                ms.push(if m.abs() <= 1e-12 * (a.abs() + b.abs()) { 0.0 } else { m });
            }
        }
    }
    let fm = eval(&p, &ms);
    out.pairs = pts.len() * (pts.len() - 1) / 2;
    // 定義されない点（穴）は、はみ出た弦が無いときだけ使う
    let mut undefined: Option<Chord> = None;
    // はみ出た弦は、端が両方とも整数の組を先に（読みやすい数）、その中で破れ（f(m) − 弦の値）がいちばん大きいもの（図で見える大きさ）
    let mut best: Option<(bool, f64, Chord)> = None;
    let mut k = 0;
    for i in 1..pts.len() {
        for j in 0..i {
            for t in FUNCTION_TS {
                let (a, b) = (pts[i], pts[j]);
                let m = ms[k];
                let v = fm[k];
                k += 1;
                let c = t * a.1 + (1.0 - t) * b.1;
                let Some(cause) = broken(v, c, 1.0) else { continue };
                let nice = is_integer(a.0) && is_integer(b.0);
                if cause == Cause::Outside && best.as_ref().is_some_and(|(n, gap, _)| (*n, *gap) >= (nice, v - c)) {
                    continue;
                }
                // 計算し直して、余白 10 倍でも破れるか
                let again = eval(&p, &[m])[0];
                if broken(again, c, 10.0) != Some(cause) {
                    continue;
                }
                let (a, b) = if a.0 <= b.0 { (a, b) } else { (b, a) };
                let chord = Chord { a: [a.0, a.1], b: [b.0, b.1], at: [m, c], value: again };
                if cause == Cause::Outside {
                    best = Some((nice, again - c, chord));
                } else {
                    undefined.get_or_insert(chord);
                }
            }
        }
    }
    if let Some((_, _, c)) = best {
        out.grade = Grade::Refuted;
        out.chord = Some(c);
    } else if let Some(c) = undefined {
        out.grade = Grade::Refuted;
        out.cause = Cause::Undefined;
        out.chord = Some(c);
    }
    Ok(out)
}

/// 名前 `name` の 2D の集合の所属（変数 x, y）
fn indicator(name: &str, params: &Params) -> Result<Indicator, String> {
    let var = |v: &str| Expr::Var(v.into());
    let r = Relation {
        name: name.into(),
        left: Side { vars: vec!["x".into()], set: None },
        right: Side { vars: vec!["y".into()], set: None },
        cond: Formula::In(Expr::Tuple(vec![var("x"), var("y")]), SetE::Named(name.into())),
        declared: Declared::Set,
    };
    Indicator::of(&r, params)
}

/// 格子（1 辺 [`GRID`] 点。箱の端を含む）の所属
struct Grid {
    rect: [f64; 4],
    inside: Vec<bool>,
}

impl Grid {
    fn new(ind: &Indicator, rect: [f64; 4]) -> Grid {
        let mut inside = Vec::with_capacity(GRID * GRID);
        for j in 0..GRID {
            for i in 0..GRID {
                let [x, y] = Self::node(rect, i, j);
                inside.push(ind.test(&[x], &[y]) == Tri::In);
            }
        }
        Grid { rect, inside }
    }

    fn node(rect: [f64; 4], i: usize, j: usize) -> [f64; 2] {
        let g = (GRID - 1) as f64;
        [rect[0] + (rect[1] - rect[0]) * i as f64 / g, rect[2] + (rect[3] - rect[2]) * j as f64 / g]
    }

    /// 中の格子の点
    fn points(&self) -> Vec<[f64; 2]> {
        (0..GRID * GRID).filter(|&k| self.inside[k]).map(|k| Self::node(self.rect, k % GRID, k / GRID)).collect()
    }

    /// 点 q を含む桝の 4 つの角が全部入るか（箱の外なら false）
    fn deep(&self, q: [f64; 2]) -> bool {
        self.corners(q).is_some_and(|c| c.iter().all(|&k| self.inside[k]))
    }

    /// 点 q を含む桝の 4 つの角が全部入らないか（箱の外なら false）
    fn deep_out(&self, q: [f64; 2]) -> bool {
        self.corners(q).is_some_and(|c| c.iter().all(|&k| !self.inside[k]))
    }

    /// 点 q を含む桝の 4 つの角の番号（箱の外なら None）
    fn corners(&self, q: [f64; 2]) -> Option<[usize; 4]> {
        let g = (GRID - 1) as f64;
        let u = (q[0] - self.rect[0]) / (self.rect[1] - self.rect[0]) * g;
        let v = (q[1] - self.rect[2]) / (self.rect[3] - self.rect[2]) * g;
        if !(u >= 0.0 && v >= 0.0 && u <= g && v <= g) {
            return None;
        }
        let i = (u.floor() as usize).min(GRID - 2);
        let j = (v.floor() as usize).min(GRID - 2);
        Some([j * GRID + i, j * GRID + i + 1, (j + 1) * GRID + i, (j + 1) * GRID + i + 1])
    }
}

/// 見つけた弦の端を、読みやすい数（整数・小数 1 桁・2 桁）に丸めても破れるなら丸めた弦
fn tidy(ind: &Indicator, a: [f64; 2], b: [f64; 2], t: f64) -> ([f64; 2], [f64; 2], [f64; 2]) {
    for scale in [1.0, 10.0, 100.0] {
        let r = |p: [f64; 2]| [(p[0] * scale).round() / scale + 0.0, (p[1] * scale).round() / scale + 0.0];
        let (ra, rb) = (r(a), r(b));
        if ra == rb {
            continue;
        }
        let q = [ra[0] + t * (rb[0] - ra[0]), ra[1] + t * (rb[1] - ra[1])];
        if ind.test(&[ra[0]], &[ra[1]]) == Tri::In && ind.test(&[rb[0]], &[rb[1]]) == Tri::In && ind.test_with_margin(&[q[0]], &[q[1]], 10.0) == Tri::Out {
            return (ra, rb, q);
        }
    }
    let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    (a, b, q)
}

/// 名前 `name` の 2D の集合が凸か、画面 `view` の中の標本の線分で調べる（PO1 の 2）
pub fn set_chords(name: &str, params: &Params, view: [f64; 4]) -> Result<Convexity, String> {
    if !(view.iter().all(|v| v.is_finite()) && view[0] < view[1] && view[2] < view[3]) {
        return Err("範囲が正しくありません".into());
    }
    let ind = indicator(name, params)?.with_scale((view[1] - view[0]).max(view[3] - view[2]));
    let mut out = Convexity { kind: Kind::Set, grade: Grade::NoCounterexample, range: view, samples: 0, pairs: 0, chord: None, cause: Cause::Outside };
    // 粗い格子で中の点の箱を決め、箱が小さければ箱の上で細かく取り直す
    let coarse = Grid::new(&ind, view);
    let pts = coarse.points();
    if pts.is_empty() {
        out.grade = Grade::Unknown;
        out.cause = Cause::NoInterior;
        return Ok(out);
    }
    let (cx, cy) = ((view[1] - view[0]) / (GRID - 1) as f64, (view[3] - view[2]) / (GRID - 1) as f64);
    let fold = |k: usize, f: fn(f64, f64) -> f64, init: f64| pts.iter().map(|p| p[k]).fold(init, f);
    let rect = [
        (fold(0, f64::min, f64::INFINITY) - cx).max(view[0]),
        (fold(0, f64::max, f64::NEG_INFINITY) + cx).min(view[1]),
        (fold(1, f64::min, f64::INFINITY) - cy).max(view[2]),
        (fold(1, f64::max, f64::NEG_INFINITY) + cy).min(view[3]),
    ];
    let grid = if (rect[1] - rect[0]) < 0.5 * (view[1] - view[0]) || (rect[3] - rect[2]) < 0.5 * (view[3] - view[2]) { Grid::new(&ind, rect) } else { coarse };
    let all = grid.points();
    if all.len() < 2 {
        out.grade = if all.is_empty() { Grade::Unknown } else { Grade::NoCounterexample };
        out.cause = if all.is_empty() { Cause::NoInterior } else { Cause::Outside };
        out.samples = all.len();
        return Ok(out);
    }
    // 256 点を、並び（行ごと）の上で等しい間隔に選ぶ
    let n = all.len().min(SET_SAMPLES);
    let chosen: Vec<[f64; 2]> = (0..n).map(|k| all[((2 * k + 1) * all.len()) / (2 * n)]).collect();
    out.samples = n;
    out.pairs = n * (n - 1) / 2;
    // 出す弦: 線分の 7 点のうち、格子の桝の角が全部入らない点（はっきり外の点）がいちばん多い組（同じなら長いほう）。
    // 数えるのは格子を引くだけで、良くなるときだけ確かめる（確かに入らない点を余白 10 倍でも）。図ではみ出しが見える弦になる
    let mut best: Option<((usize, f64), [f64; 2], [f64; 2], f64)> = None;
    for i in 1..n {
        for j in 0..i {
            let (a, b) = (chosen[j], chosen[i]);
            let at = |t: f64| [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
            let count = SET_TS.iter().filter(|&&t| grid.deep_out(at(t))).count();
            let score = (count, (b[0] - a[0]).hypot(b[1] - a[1]));
            if count == 0 || best.is_some_and(|(s, ..)| score <= s) {
                continue;
            }
            let sure = SET_TS.iter().copied().find(|&t| {
                let q = at(t);
                grid.deep_out(q) && ind.test(&[q[0]], &[q[1]]) == Tri::Out && ind.test_with_margin(&[q[0]], &[q[1]], 10.0) == Tri::Out
            });
            if let Some(t) = sure {
                best = Some((score, a, b, t));
            }
        }
    }
    if let Some((_, a, b, t)) = best {
        let (a, b, q) = tidy(&ind, a, b, t);
        let (a, b) = if a[0] < b[0] || (a[0] == b[0] && a[1] <= b[1]) { (a, b) } else { (b, a) };
        out.grade = Grade::Refuted;
        out.chord = Some(Chord { a, b, at: q, value: f64::NAN });
        return Ok(out);
    }
    // はっきり外の点が無い（桝より細いはみ出し）: 線分の 7 点を 1 つずつ調べ、はみ出る弦のうちいちばん長いもの（短い組は調べない）
    let mut best: Option<(f64, [f64; 2], [f64; 2], f64)> = None;
    for i in 1..n {
        for j in 0..i {
            let (a, b) = (chosen[j], chosen[i]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            if best.is_some_and(|(l, ..)| len <= l) {
                continue;
            }
            for t in SET_TS {
                let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
                if grid.deep(q) || ind.test(&[q[0]], &[q[1]]) != Tri::Out || ind.test_with_margin(&[q[0]], &[q[1]], 10.0) != Tri::Out {
                    continue;
                }
                best = Some((len, a, b, t));
                break;
            }
        }
    }
    if let Some((_, a, b, t)) = best {
        let (a, b, q) = tidy(&ind, a, b, t);
        let (a, b) = if a[0] < b[0] || (a[0] == b[0] && a[1] <= b[1]) { (a, b) } else { (b, a) };
        out.grade = Grade::Refuted;
        out.chord = Some(Chord { a, b, at: q, value: f64::NAN });
    }
    Ok(out)
}

/// 画面からの頼み（[`crate::convex_style`]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// 調べるか（false なら、調べられる行かだけ返す）
    pub on: bool,
    /// 反例の弦の印を出すか（情報の行の ✗ の語を押した）
    pub witness: bool,
    /// 画面 V [横の最小, 最大, 縦の最小, 最大]（調べる範囲。空なら計算する範囲）
    pub view: [f64; 4],
}

/// 画面に渡すもの（[`crate::relation::judge::screen::Shown::convex`]）
#[derive(Debug, Clone, Default)]
pub struct Shown {
    /// 凸か調べられる行か（⚙「凸か調べる」を出すか）
    pub available: bool,
    /// [`Convexity::flatten`]（時間 ms を入れたもの）。調べなければ空
    pub info: Vec<f64>,
    /// 弦の端（塗った丸）・はみ出た点（白丸）・弦の線（点ごとに 3 つ。基準点を引いた座標）
    pub marks: Vec<f32>,
    pub holes: Vec<f32>,
    pub lines: Vec<f32>,
}

/// 調べるもの
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// 1 変数の関数の定義の行（式と変数）
    Function(Expr, String),
    /// 2D の集合の定義の行（名前）
    Set(String),
}

/// 行が凸か調べられる行なら、その中身（2D 表示の、座標系を使わない行だけ呼ぶ）
pub fn target(plot: &crate::equation::Plot) -> Option<Target> {
    let name = crate::expand::def_line()?;
    if let crate::equation::Plot::Explicit { axis: 1, names, expr, rotated: false, .. } = plot {
        if crate::expand::function_arity(&name) == Some(1) {
            return Some(Target::Function((**expr).clone(), names[0].clone()));
        }
    }
    let set = crate::expand::set_def(&name)?;
    let lookup = |n: &str| crate::expand::set_def(n);
    (crate::logic::arity(&set, &lookup) == Ok(2)).then_some(Target::Set(name))
}

thread_local! {
    /// 次の [`crate::plot`] の頼み
    static STYLE: Cell<Option<Spec>> = const { Cell::new(None) };
    /// 前の判定（鍵, 結果, 時間 ms）。印だけを変えたときは調べ直さない
    static LAST: RefCell<Option<(String, Convexity, f64)>> = const { RefCell::new(None) };
}

/// 次の [`crate::plot`] だけに効く頼みを置く
pub fn set_style(s: Option<Spec>) {
    STYLE.with(|c| c.set(s));
}

/// 頼みを取り出す（[`crate::plot`] の最初に呼ぶ）
pub fn take_style() -> Option<Spec> {
    STYLE.with(Cell::take)
}

/// 行の凸性を、頼み `spec` に従って調べる。`key` は行の文字列と定義（前の判定を使ってよいかの鍵）、`domain` は計算する範囲（画面 V が無いとき）
pub fn show(plot: &crate::equation::Plot, spec: Option<Spec>, key: &str, params: &Params, domain: [f64; 4]) -> Shown {
    let Some(target) = target(plot) else { return Shown::default() };
    let mut out = Shown { available: true, ..Default::default() };
    let Some(spec) = spec.filter(|s| s.on) else { return out };
    let v = spec.view;
    let view = if v.iter().all(|x| x.is_finite()) && v[0] < v[1] && v[2] < v[3] { v } else { domain };
    let key = format!("{key}\u{1}{params:?}\u{1}{:?}", view.map(f64::to_bits));
    let cached = LAST.with(|l| l.borrow().as_ref().filter(|(k, _, _)| *k == key).map(|(_, c, ms)| (c.clone(), *ms)));
    let (result, ms) = match cached {
        Some(c) => c,
        None => {
            let t0 = crate::timing::now_ms();
            let r = match &target {
                Target::Function(e, var) => chords(e, var, params, (view[0], view[1])),
                Target::Set(name) => set_chords(name, params, view),
            };
            let Ok(r) = r else { return out };
            let ms = crate::timing::now_ms() - t0;
            LAST.with(|l| *l.borrow_mut() = Some((key, r.clone(), ms)));
            (r, ms)
        }
    };
    out.info = result.flatten();
    out.info[LENGTH - 1] = ms;
    if let (true, Some(c)) = (spec.witness, result.chord) {
        let xy = |p: [f64; 2]| crate::origin::xy32(p[0], p[1]);
        out.marks = [c.a, c.b].into_iter().flat_map(xy).collect();
        out.holes = xy(c.at).to_vec();
        out.lines = [c.a, c.b].into_iter().flat_map(xy).chain([f32::NAN; 3]).collect();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_nice_first() {
        let xs = samples(-5.0, 5.0);
        assert_eq!(&xs[..5], &[0.0, 1.0, -1.0, 2.0, -2.0]);
        assert!(xs.len() >= EVEN_SAMPLES && xs.len() <= EVEN_SAMPLES + 11, "{}", xs.len());
        let mut s = xs.clone();
        s.sort_by(f64::total_cmp);
        s.dedup();
        assert_eq!(s.len(), xs.len());
    }

    #[test]
    fn broken_chord_margin() {
        assert_eq!(broken(1.0, 1.0, 1.0), None);
        assert_eq!(broken(1.0 + 1e-12, 1.0, 1.0), None);
        assert_eq!(broken(1.1, 1.0, 1.0), Some(Cause::Outside));
        assert_eq!(broken(f64::NAN, 1.0, 1.0), Some(Cause::Undefined));
        assert_eq!(broken(f64::NEG_INFINITY, 1.0, 1.0), None);
    }
}
