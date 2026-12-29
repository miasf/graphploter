//! 4 次元以上の空間から見た図の 1 点が、元の空間のどの点から来たか（逆像の照合）。
//!
//! 画面の点 $y$ に写る元の点は、写像 $y = v/(1 - a/D)$（$v$・$a$ は元の点 $p$ の 1 次式。2 段の透視でも、$a = u + (D_1/D_2)w$ で同じ形）の分母を払った
//! $v_i(p) + (y_i/D)\,a(p) = y_i$（$i = 1, 2, 3$）の解。どれも $p$ の 1 次式なので、解の全体は $n - 3$ 次元の平面（$n = 4$ なら直線）で、
//! そのうち視点の手前（$1 - a/D$ が [`NEAR`] 以上。描く所と同じ）だけが図に出る。1 次式は [`View`]（[`crate::equation::World`]）のものをそのまま使う。
//!
//! 行の図形との交わりは、
//! - 点・点の一覧・媒介変数の図形: 値を決めて写し、同じ画面の点に来るものを集める。同じ点かどうかは、元の空間の座標で決める
//! - 等式: 直線の上で 1 変数の多項式になれば、全部の実根。ほかは、画面側が [`values`] で値を聞いて探す（`fiber.ts`・`hiddenSets.ts`）

use crate::equation::{coord_name, Plot, Space};
use crate::eval::{Params, Program};
use crate::mesh::{View, ViewRow, NEAR};
use crate::parser::{BinOp, Expr};
use crate::pick::Setting;
use num_complex::Complex64 as C;

/// 画面の 1 点に写る元の点の全体: $p = \text{base} + \sum_k t_k\,\text{dirs}_k$。$t_k$ は座標 `free[k]` の値そのもの
#[derive(Debug, Clone, PartialEq)]
pub struct Fiber {
    pub base: Vec<f64>,
    pub dirs: Vec<Vec<f64>>,
    pub free: Vec<usize>,
}

impl Fiber {
    pub fn at(&self, t: &[f64]) -> Vec<f64> {
        let mut p = self.base.clone();
        for (d, t) in self.dirs.iter().zip(t) {
            p.iter_mut().zip(d).for_each(|(p, d)| *p += t * d);
        }
        p
    }
}

fn on(r: &ViewRow, p: &[f64]) -> f64 {
    r.0 + r.1.iter().zip(p).map(|(c, x)| c * x).sum::<f64>()
}

/// 1 次式の並び $c_0 + c \cdot p = 0$ の解の全体。`prefer` は、できればほかの座標で表したい座標。
/// 独立でない式が食い違うとき（食い違いが `tol` より大きい）は None
fn solve(eqs: Vec<ViewRow>, dims: usize, prefer: &[usize], tol: f64) -> Option<Fiber> {
    let mut m = eqs;
    let mut pivots: Vec<usize> = Vec::new();
    for r in 0..m.len() {
        // 残りの行の、一番大きい係数。prefer の座標は 1/10 までなら優先する
        let best = |some: &dyn Fn(usize) -> bool| {
            let mut b = (r, 0, 0.0f64);
            for (i, row) in m.iter().enumerate().skip(r) {
                for (k, c) in row.1.iter().enumerate().filter(|(k, _)| some(*k)) {
                    if c.abs() > b.2 {
                        b = (i, k, c.abs());
                    }
                }
            }
            b
        };
        let (all, own) = (best(&|_| true), best(&|k| prefer.contains(&k)));
        let (i, k, size) = if own.2 >= 0.1 * all.2 { own } else { all };
        if size < 1e-9 {
            if m[r..].iter().any(|row| row.0.abs() > tol) {
                return None;
            }
            break;
        }
        m.swap(r, i);
        let c = m[r].1[k];
        m[r].0 /= c;
        m[r].1.iter_mut().for_each(|x| *x /= c);
        m[r].1[k] = 1.0;
        let own = m[r].clone();
        for (_, row) in m.iter_mut().enumerate().filter(|(j, _)| *j != r) {
            let f = row.1[k];
            row.0 -= f * own.0;
            row.1.iter_mut().zip(&own.1).for_each(|(x, o)| *x -= f * o);
            row.1[k] = 0.0;
        }
        pivots.push(k);
    }
    let free: Vec<usize> = (0..dims).filter(|k| !pivots.contains(k)).collect();
    let mut base = vec![0.0; dims];
    pivots.iter().zip(&m).for_each(|(&k, row)| base[k] = -row.0);
    let dirs = free
        .iter()
        .map(|&f| {
            let mut d = vec![0.0; dims];
            d[f] = 1.0;
            pivots.iter().zip(&m).for_each(|(&k, row)| d[k] = -row.1[f]);
            d
        })
        .collect();
    Some(Fiber { base, dirs, free })
}

/// 画面の点 y に写る条件（元の点の 1 次式 = 0）
fn conditions(view: &View, y: [f64; 3]) -> Vec<ViewRow> {
    (0..3)
        .map(|i| {
            let (mut c0, mut c) = view.rows[i].clone();
            c0 -= y[i];
            if let Some((depth, _)) = view.hidden.first().filter(|_| view.dist > 0.0) {
                let f = y[i] / view.dist;
                c0 += f * depth.0;
                c.iter_mut().zip(&depth.1).for_each(|(c, d)| *c += f * d);
            }
            (c0, c)
        })
        .collect()
}

/// 画面の点 y に写る元の点の全体（視点の手前かは [`in_front`]）。
/// `axes` は画面の 3 座標の番号で、残りの座標の値で表す。どの点も写らない所（低い次元の行を真横から見たとき）は None
pub fn fiber(view: &View, dims: usize, axes: &[usize], y: [f64; 3], tol: f64) -> Option<Fiber> {
    solve(conditions(view, y), dims, axes, tol)
}

/// 点が視点の手前（図に描く所）か
pub fn in_front(view: &View, p: &[f64]) -> bool {
    view.near.iter().all(|r| on(r, p) >= 0.0) && (view.dist <= 0.0 || view.hidden.first().is_none_or(|(d, _)| 1.0 - on(d, p) / view.dist >= NEAR))
}

/// 重なっている元の点 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Origin {
    /// 元の点（式の座標）
    pub p: Vec<f64>,
    /// この点になる媒介変数の値の組（2 つ以上のこともある。点・等式なら空）
    pub vars: Vec<Vec<f64>>,
    /// 触れているだけ（重根・媒介変数の図形の折り目）
    pub touch: bool,
    /// 世界の箱の外（図には出ていない）
    pub outside: bool,
}

/// どう調べたか
#[derive(Debug, Clone, PartialEq)]
pub enum How {
    /// 点の座標を直接くらべた（全部）
    Points,
    /// 媒介変数の範囲を等分した格子から探した（格子の間は見落としうる）
    Grid { cells: usize },
    /// 1 変数の多項式の実根の全部
    Roots,
    /// 平面のどの点も図形の中（視点の手前の全部）
    Whole,
    /// 元の点の候補が 1 つだけ（平面が 1 点）で、式に入れて確かめた
    Single,
    /// 画面側が値を聞いて探す。`op` は 0 との関係
    Search { op: &'static str },
}

#[derive(Debug, Clone)]
pub struct Origins {
    /// 図形の上に寄せた画面の点
    pub y: [f64; 3],
    pub fiber: Fiber,
    pub how: How,
    /// 媒介変数の名前
    pub names: Vec<String>,
    pub found: Vec<Origin>,
}

/// 図形の読み方
enum Figure {
    /// 点の座標を式で決めた図形（成分の式の組ごと）と、媒介変数の名前・範囲
    Placed { sets: Vec<Vec<Program>>, vars: Vec<String>, ranges: Vec<(f64, f64)> },
    /// 等式 F = 0（あれば）と、不等式 G ≤ 0。変数は元の座標の全部
    Relation { eq: Option<(Rule, Expr)>, cuts: Vec<Rule>, strict: bool },
}

/// 元の座標の全部と、その後ろに続くスライダーの値で決まる式
struct Rule {
    prog: Program,
    more: Vec<f64>,
}

impl Rule {
    fn values(&self, points: &[Vec<f64>]) -> Vec<f64> {
        eval_many(&self.prog, points, &self.more)
    }
}

/// 値を聞く式（[`values`]）
struct Asked {
    rules: Vec<Rule>,
    fiber: Fiber,
}

thread_local! {
    static ASKED: std::cell::RefCell<(u32, Option<Asked>)> = const { std::cell::RefCell::new((0, None)) };
}

fn real(v: C) -> f64 {
    if v.im.abs() > 1e-9 * (1.0 + v.re.abs()) { f64::NAN } else { v.re }
}

/// 点ごとの値。`more` は、点の成分の後ろの変数の値（どの点でも同じ）
fn eval_many(p: &Program, points: &[Vec<f64>], more: &[f64]) -> Vec<f64> {
    let vars = points.first().map_or(0, Vec::len);
    let mut columns: Vec<Vec<f64>> = (0..vars).map(|k| points.iter().map(|q| q[k]).collect()).collect();
    columns.extend(more.iter().map(|v| vec![*v; points.len()]));
    let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![C::default(); points.len()];
    p.eval_batch(&refs, &mut out);
    out.into_iter().map(real).collect()
}

/// 直前の [`origins`] の番号（[`values`] に渡す）
pub fn asked_id() -> u32 {
    ASKED.with(|a| a.borrow().0)
}

/// [`How::Search`] の答えの式の値（不等式が何本もあれば最大）を、平面の上の点 t（`free` の座標の値の組を並べたもの）で。
/// `id` が直前の答えでなければ空
pub fn values(id: u32, ts: &[f64]) -> Vec<f64> {
    ASKED.with(|a| {
        let a = a.borrow();
        let Some(q) = a.1.as_ref().filter(|q| a.0 == id && !q.fiber.free.is_empty()) else { return Vec::new() };
        let points: Vec<Vec<f64>> = ts.chunks_exact(q.fiber.free.len()).map(|t| q.fiber.at(t)).collect();
        largest(&q.rules, &points)
    })
}

/// 式の値の最大（どれかに値が無ければ NaN）
fn largest(rules: &[Rule], points: &[Vec<f64>]) -> Vec<f64> {
    let mut out = vec![f64::NEG_INFINITY; points.len()];
    for r in rules {
        out.iter_mut().zip(r.values(points)).for_each(|(o, v)| *o = if v.is_nan() || o.is_nan() { f64::NAN } else { o.max(v) });
    }
    out
}

const CANNOT: &str = "この図形では調べられません";

/// 行の図形を、元の座標で読む。`plain` は行の回転の無い空間（元の座標のままの式にするため）
fn read(plot: Plot, s: &Setting, plain: &Space) -> Result<Figure, String> {
    let names: Vec<String> = (0..plain.dims).map(coord_name).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut consts = s.params.clone();
    names.iter().for_each(|n| {
        consts.remove(n);
    });
    let range = |vars: &[String]| vars.iter().map(|v| (s.range)(v)).map(|(a, b)| (a.min(b), a.max(b))).collect::<Vec<_>>();
    let equation = |f: Expr| -> Result<Figure, String> {
        Ok(Figure::Relation { eq: Some((Rule { prog: Program::compile_with(&f, &refs, &consts)?, more: Vec::new() }, f)), cuts: Vec::new(), strict: false })
    };
    let minus = |l: Expr, r: Expr| Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r));
    match plot {
        Plot::Curve { sets, vars } | Plot::Surface { sets, vars } | Plot::Volume { sets, vars } => {
            let ranges = range(&vars);
            Ok(Figure::Placed { sets, vars, ranges })
        }
        Plot::Locus(l) => {
            let vars = vec![l.var.clone()];
            let ranges = l.range.map_or_else(|| range(&vars), |r| vec![(r.0.min(r.1), r.0.max(r.1))]);
            Ok(Figure::Placed { sets: l.sets.clone(), vars, ranges })
        }
        Plot::Explicit { axis, expr, .. } => equation(minus(Expr::Var(names[plain.axes[axis]].clone()), *expr)),
        Plot::Implicit { sides: Some(sides), .. } => {
            let [l, r] = *sides;
            equation(minus(l, r))
        }
        // 等式 1 本までと不等式。等式の式は、その行だけを読んだもの（base）から
        Plot::System { base, eqs, cuts, strict, gpu: Some(gpu), .. } if eqs.len() <= 1 && !cuts.is_empty() => {
            let eq = match (eqs.len(), base) {
                (0, None) => None,
                (1, Some(b)) => match read(*b, s, plain)? {
                    Figure::Relation { eq, cuts, .. } if cuts.is_empty() => eq,
                    _ => return Err(CANNOT.into()),
                },
                _ => return Err(CANNOT.into()),
            };
            // 端を含むものと含まないものが混ざると、触れるだけの所を決められない
            if eq.is_none() && strict.iter().any(|s| *s != strict[0]) {
                return Err(CANNOT.into());
            }
            // スライダーの値は、後ろの変数に
            let more: Vec<f64> = gpu.params.iter().map(|n| s.params.get(n).map(|v| v.re)).collect::<Option<_>>().ok_or(CANNOT)?;
            // 隠れた座標だけの条件（w ≥ 0）は、断面の値での真偽の数に替わっている。元の条件は分からない
            let replaced = gpu.cuts.iter().any(|g| (0..plain.dims).all(|k| !g.uses_var_index(k)));
            if replaced || gpu.dims != plain.dims {
                return Err(CANNOT.into());
            }
            Ok(Figure::Relation { eq, cuts: gpu.cuts.into_iter().map(|prog| Rule { prog, more: more.clone() }).collect(), strict: strict[0] })
        }
        Plot::Multi(ps) if !ps.is_empty() => {
            // リストの行: 点の座標の図形は並べ、等式は積 = 0 にまとめる
            let mut all = ps.into_iter().map(|p| read(p, s, plain)).collect::<Result<Vec<_>, _>>()?;
            let mut out = all.remove(0);
            for f in all {
                out = match (out, f) {
                    (Figure::Placed { mut sets, vars, ranges }, Figure::Placed { sets: more, vars: v, .. }) if vars == v => {
                        sets.extend(more);
                        Figure::Placed { sets, vars, ranges }
                    }
                    (Figure::Relation { eq: Some((_, a)), cuts, .. }, Figure::Relation { eq: Some((_, b)), cuts: c, .. }) if cuts.is_empty() && c.is_empty() => {
                        equation(Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)))?
                    }
                    _ => return Err(CANNOT.into()),
                };
            }
            Ok(out)
        }
        _ => Err(CANNOT.into()),
    }
}

/// 文の中の関係の記号の数（<= や ≠ などの書き方も 1 つ）
fn relations(source: &str) -> usize {
    let all: Vec<char> = source.chars().filter(|c| !c.is_whitespace()).collect();
    (0..all.len()).filter(|&i| "<>≤≥≠∈∉".contains(all[i]) || all[i] == '=' && (i == 0 || !"<>!".contains(all[i - 1]))).count()
}

fn distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()
}

/// 押した画面の点 y（描いた三角形・折れ線の上なので、少しずれている）を `source` の図形の上へ寄せて、そこに重なっている元の点を求める。
/// `tol` は、寄せてよい距離（画面の 3 画素ほど）。調べられない行は Err
pub fn origins(source: &str, s: &Setting, y: [f64; 3], tol: f64) -> Result<Origins, String> {
    ASKED.with(|a| {
        let mut a = a.borrow_mut();
        *a = (a.0.wrapping_add(1), None);
    });
    if s.flat || s.view.own.is_none() {
        return Err(CANNOT.into());
    }
    let n = s.space.dims;
    let plain = Space { rotation: vec![0.0; s.space.rotation.len()], center: vec![0.0; s.space.center.len()], ..s.space.clone() };
    let figure = read(crate::equation::compile_with(source, s.params, &plain)?, s, &plain)?;
    let mut out = match figure {
        Figure::Placed { sets, vars, ranges } => placed(&sets, vars, &ranges, s, y, tol)?,
        // 書いた条件の数と合わなければ、読み落としている
        Figure::Relation { eq, cuts, .. } if relations(source) > eq.is_some() as usize + cuts.len() => return Err(CANNOT.into()),
        Figure::Relation { eq, cuts, strict } => relation(eq, cuts, strict, s, y, tol)?,
    };
    for o in &mut out.found {
        // 視点の手前の切り口（下の限りが無い）は in_front で見ている
        o.outside = s.view.clip.iter().any(|(r, lo, hi)| {
            let (v, slack) = (on(r, &o.p), 1e-6 * (1.0 + lo.abs().min(hi.abs())));
            lo.is_finite() && v < lo - slack || hi.is_finite() && v > hi + slack
        });
    }
    debug_assert_eq!(out.fiber.base.len(), n);
    Ok(out)
}

// ---- 点の座標で決まる図形 ----

/// 媒介変数の数ごとの、1 つの変数の等分の数
const CELLS: [usize; 4] = [1, 2048, 96, 26];

/// 媒介変数の値の組ごとの、元の点
fn points_at(progs: &[Program], ts: &[Vec<f64>], dims: usize) -> Vec<Vec<f64>> {
    let columns: Vec<Vec<f64>> = progs.iter().map(|p| eval_many(p, ts, &[])).collect();
    // 書いていない成分は 0
    (0..ts.len()).map(|i| (0..dims).map(|k| columns.get(k).map_or(0.0, |c| c[i])).collect()).collect()
}

struct Shape<'a> {
    progs: &'a [Program],
    ranges: &'a [(f64, f64)],
    s: &'a Setting<'a>,
}

impl Shape<'_> {
    fn point(&self, t: &[f64]) -> Vec<f64> {
        points_at(self.progs, &[t.to_vec()], self.s.space.dims).remove(0)
    }
    fn screen(&self, t: &[f64]) -> [f64; 3] {
        self.s.view.apply(&self.point(t))
    }
    fn clamp(&self, t: &mut [f64]) {
        t.iter_mut().zip(self.ranges).for_each(|(t, r)| *t = t.clamp(r.0, r.1));
    }
    /// 画面の像の微分（媒介変数ごとの 3 成分。範囲の幅を 1 とした大きさ）
    fn slopes(&self, t: &[f64]) -> Vec<[f64; 3]> {
        (0..t.len())
            .map(|k| {
                let wide = self.ranges[k].1 - self.ranges[k].0;
                let (mut a, mut b) = (t.to_vec(), t.to_vec());
                a[k] = (t[k] - 1e-6 * wide).max(self.ranges[k].0);
                b[k] = (t[k] + 1e-6 * wide).min(self.ranges[k].1);
                let (p, q, h) = (self.screen(&a), self.screen(&b), (b[k] - a[k]) / wide);
                [0, 1, 2].map(|c| (q[c] - p[c]) / h)
            })
            .collect()
    }
    /// 画面の点 y に一番近い所へ寄せる（ガウス・ニュートン法。範囲の端で止まる）
    fn settle(&self, mut t: Vec<f64>, y: &[f64; 3]) -> (Vec<f64>, f64) {
        let mut d = distance(&self.screen(&t), y);
        let mut damp = 1e-9;
        for _ in 0..60 {
            let e = self.screen(&t);
            let step = least(&self.slopes(&t), &[0, 1, 2].map(|c| y[c] - e[c]), damp);
            let mut next = t.clone();
            next.iter_mut().zip(&step).zip(self.ranges).for_each(|((t, d), r)| *t += d * (r.1 - r.0));
            self.clamp(&mut next);
            let to = distance(&self.screen(&next), y);
            if to < d {
                (t, d, damp) = (next, to, (damp * 0.1).max(1e-15));
            } else {
                damp *= 30.0;
                if damp > 1e6 {
                    break;
                }
            }
        }
        (t, d)
    }
    /// 格子の上で、画面の点 y への近さがまわりより遠くない所（近い順）
    fn starts(&self, y: &[f64; 3], cells: usize) -> Vec<(f64, Vec<f64>)> {
        let m = self.ranges.len();
        let side = cells + 1;
        let digit = |i: usize, k: usize| i / side.pow(k as u32) % side;
        let ts: Vec<Vec<f64>> = (0..side.pow(m as u32))
            .map(|i| (0..m).map(|k| self.ranges[k].0 + (self.ranges[k].1 - self.ranges[k].0) * digit(i, k) as f64 / cells as f64).collect())
            .collect();
        let d: Vec<f64> = points_at(self.progs, &ts, self.s.space.dims).iter().map(|p| distance(&self.s.view.apply(p), y)).collect();
        let lowest = |i: usize| {
            (0..m).all(|k| {
                let (c, w) = (digit(i, k), side.pow(k as u32));
                (c == 0 || !(d[i - w] < d[i])) && (c == cells || !(d[i + w] < d[i]))
            })
        };
        let mut out: Vec<_> = (0..ts.len()).filter(|&i| d[i].is_finite() && lowest(i)).map(|i| (d[i], ts[i].clone())).collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }
}

/// $\lvert J x - e\rvert^2 + \text{damp}\cdot\lvert J\rvert^2 \lvert x\rvert^2$ を最小にする x（J は列ごと）
fn least(columns: &[[f64; 3]], e: &[f64; 3], damp: f64) -> Vec<f64> {
    let m = columns.len();
    let dot = |a: &[f64; 3], b: &[f64; 3]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let size = columns.iter().map(|c| dot(c, c)).fold(1e-300, f64::max);
    let rows = (0..m)
        .map(|i| (-dot(&columns[i], e), (0..m).map(|j| dot(&columns[i], &columns[j]) + if i == j { damp * size } else { 0.0 }).collect()))
        .map(|(c, r): (f64, Vec<f64>)| (c / size, r.iter().map(|v| v / size).collect()))
        .collect();
    solve_square(rows)
}

/// 正方の 1 次方程式（部分的な掃き出し。解けない成分は 0）
fn solve_square(mut m: Vec<ViewRow>) -> Vec<f64> {
    let n = m.len();
    for k in 0..n {
        let best = (k..n).max_by(|&a, &b| m[a].1[k].abs().total_cmp(&m[b].1[k].abs())).unwrap_or(k);
        m.swap(k, best);
        let c = m[k].1[k];
        if !(c.abs() > 1e-300) {
            continue;
        }
        let own = m[k].clone();
        for (_, row) in m.iter_mut().enumerate().filter(|(j, _)| *j != k) {
            let f = row.1[k] / c;
            row.0 -= f * own.0;
            row.1.iter_mut().zip(&own.1).for_each(|(x, o)| *x -= f * o);
        }
    }
    (0..n).map(|k| if m[k].1[k].abs() > 1e-300 { -m[k].0 / m[k].1[k] } else { 0.0 }).collect()
}

fn placed(sets: &[Vec<Program>], vars: Vec<String>, ranges: &[(f64, f64)], s: &Setting, y: [f64; 3], tol: f64) -> Result<Origins, String> {
    let dims = s.space.dims;
    let m = vars.len();
    // 媒介変数を使わない組は、点
    let points = sets.iter().all(|progs| progs.iter().all(|p| (0..m).all(|k| !p.uses_var_index(k))));
    if !points && (m >= CELLS.len() || ranges.iter().any(|r| !(r.0.is_finite() && r.1.is_finite() && r.0 < r.1))) {
        return Err(CANNOT.into());
    }
    let shapes: Vec<Shape> = sets.iter().map(|progs| Shape { progs, ranges, s }).collect();
    let cells = CELLS[m.min(CELLS.len() - 1)];
    // 図形の上の、押した点に一番近い点へ寄せる
    let middle: Vec<f64> = ranges.iter().map(|r| if points { 0.0 } else { (r.0 + r.1) / 2.0 }).collect();
    let near: Vec<(usize, Vec<f64>, f64)> = shapes
        .iter()
        .enumerate()
        .flat_map(|(i, shape)| {
            if points {
                return vec![(i, middle.clone(), distance(&shape.screen(&middle), &y))];
            }
            shape.starts(&y, cells).into_iter().take(12).map(|(_, t)| shape.settle(t, &y)).map(|(t, d)| (i, t, d)).collect()
        })
        .filter(|(_, _, d)| *d <= tol)
        .collect();
    let first = near.iter().min_by(|a, b| a.2.total_cmp(&b.2)).ok_or(CANNOT)?;
    let mut at = shapes[first.0].screen(&first.1);
    let scale = 1.0 + at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if !points {
        // 押した所のすぐ近く（tol の中）で、図形の 2 つの所がちょうど重なっていれば、その重なりへ
        for b in near.iter().filter(|b| b.0 != first.0 || distance(&b.1, &first.1) > 1e-6) {
            if let Some(q) = crossing(&shapes[first.0], &first.1, &shapes[b.0], &b.1, scale).filter(|q| distance(q, &y) <= tol) {
                at = q;
                break;
            }
        }
    }
    let mut found: Vec<Origin> = Vec::new();
    for shape in &shapes {
        let exact: Vec<(Vec<f64>, bool)> = if points {
            Some((middle.clone(), false)).filter(|_| distance(&shape.screen(&middle), &at) <= 1e-9 * scale).into_iter().collect()
        } else {
            // 近い所から順に。離れた所から始めても、寄せた先が重なりなら数える
            shape
                .starts(&at, cells)
                .into_iter()
                .take(64)
                .map(|(_, t)| shape.settle(t, &at))
                .filter(|(_, d)| *d <= 1e-9 * scale)
                .map(|(t, _)| {
                    let folded = flat(&shape.slopes(&t));
                    (t, folded)
                })
                .collect()
        };
        for (t, touch) in exact {
            let p = shape.point(&t);
            let vars = if points { Vec::new() } else { vec![t] };
            // 同じ点かどうかは、元の空間の座標で決める
            match found.iter_mut().find(|o| distance(&o.p, &p) <= 1e-6 * scale) {
                Some(o) => {
                    let new: Vec<_> = vars.into_iter().filter(|t| !o.vars.iter().any(|v| v.iter().zip(t).zip(ranges).all(|((a, b), r)| (a - b).abs() <= 1e-5 * (r.1 - r.0)))).collect();
                    o.vars.extend(new);
                    o.touch |= touch;
                }
                None => found.push(Origin { p, vars, touch, outside: false }),
            }
        }
    }
    for o in &mut found {
        o.vars.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    }
    sort(&mut found, &s.space.axes);
    let fiber = fiber(&s.view, dims, &s.space.axes, at, 1e-6 * scale).ok_or(CANNOT)?;
    Ok(Origins { y: at, fiber, how: if points { How::Points } else { How::Grid { cells } }, names: if points { Vec::new() } else { vars }, found })
}

/// 微分の列が 1 次独立でない（画面の上で、図形が折れている・止まっている）
fn flat(columns: &[[f64; 3]]) -> bool {
    let mut rest: Vec<[f64; 3]> = columns.to_vec();
    let size = |c: &[f64; 3]| distance(c, &[0.0; 3]);
    let most = rest.iter().map(size).fold(0.0, f64::max);
    while let Some(k) = (0..rest.len()).max_by(|&a, &b| size(&rest[a]).total_cmp(&size(&rest[b]))) {
        let c = rest.swap_remove(k);
        let long = size(&c);
        if !(long > 1e-4 * most) {
            return true;
        }
        for r in &mut rest {
            let d = r.iter().zip(&c).map(|(a, b)| a * b).sum::<f64>() / (long * long);
            r.iter_mut().zip(&c).for_each(|(a, b)| *a -= d * b);
        }
    }
    false
}

/// 図形の 2 つの所 a・b の近くで、画面の像がちょうど重なる点。無ければ None
fn crossing(p: &Shape, a: &[f64], q: &Shape, b: &[f64], scale: f64) -> Option<[f64; 3]> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    for _ in 0..40 {
        let (x, y) = (p.screen(&a), q.screen(&b));
        if distance(&x, &y) <= 1e-11 * scale {
            // 2 つの所が同じ所へ寄っただけなら、重なりではない
            let apart = distance(&p.point(&a), &q.point(&b)) > 1e-6 * scale || !std::ptr::eq(p, q);
            return apart.then_some(x);
        }
        let mut columns = p.slopes(&a);
        columns.extend(q.slopes(&b).iter().map(|c| c.map(|v| -v)));
        let step = least(&columns, &[0, 1, 2].map(|c| y[c] - x[c]), 1e-10);
        a.iter_mut().zip(&step).zip(p.ranges).for_each(|((t, d), r)| *t += d * (r.1 - r.0));
        b.iter_mut().zip(&step[p.ranges.len()..]).zip(q.ranges).for_each(|((t, d), r)| *t += d * (r.1 - r.0));
        p.clamp(&mut a);
        q.clamp(&mut b);
    }
    None
}

/// 隠れた座標の大きい順に並べる
fn sort(found: &mut [Origin], axes: &[usize; 3]) {
    let key = |o: &Origin| -> Vec<f64> { (0..o.p.len()).filter(|k| !axes.contains(k)).chain(axes.iter().copied()).map(|k| -o.p[k]).collect() };
    found.sort_by(|a, b| {
        let near = |x: f64, y: f64| if (x - y).abs() < 1e-9 { std::cmp::Ordering::Equal } else { x.total_cmp(&y) };
        key(a).into_iter().zip(key(b)).map(|(x, y)| near(x, y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    });
}

// ---- 等式・不等式 ----

/// 平面の上の式を、座標 t の 1 変数の多項式の係数に（低い次数から）。多項式でない・次数が高すぎるなら None
fn along(f: &Expr, fiber: &Fiber, consts: &Params) -> Option<Vec<f64>> {
    const T: &str = "@t";
    const MAX_DEGREE: usize = 20;
    let d = fiber.dirs.first().filter(|_| fiber.dirs.len() == 1)?;
    let f = f.substitute(&|name: &str| {
        let k = crate::equation::coord_index(name).filter(|&k| k < fiber.base.len())?;
        let b = Expr::Num(fiber.base[k]);
        Some(if d[k] == 0.0 { b } else { Expr::Bin(BinOp::Add, Box::new(b), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(d[k])), Box::new(Expr::Var(T.into()))))) })
    });
    let c = crate::expand::polynomial_coefficients(&f, T).filter(|c| c.len() <= MAX_DEGREE + 1)?;
    c.iter().map(|e| crate::sweep::constant(e, consts)).collect()
}

/// 実根の全部と、触れるだけ（重根）か。どの t でも 0 なら None。`size` は t の目安の大きさ、`noise` は係数の丸めの大きさの割合
fn real_roots(c: &[f64], size: f64, noise: f64) -> Option<Vec<(f64, bool)>> {
    let mut c = c.to_vec();
    let most = c.iter().enumerate().map(|(k, a)| a.abs() * size.powi(k as i32)).fold(0.0, f64::max);
    while c.len() > 1 && c.last().is_some_and(|a| a.abs() * size.powi(c.len() as i32 - 1) <= noise * most) {
        c.pop();
    }
    if most == 0.0 {
        return None;
    }
    if c.len() == 1 {
        return Some(Vec::new());
    }
    let at = |x: f64| c.iter().rev().fold(0.0, |s, a| s * x + a);
    let zero = |x: f64| at(x).abs() <= noise * c.iter().enumerate().map(|(k, a)| a.abs() * x.abs().max(size).powi(k as i32)).sum::<f64>();
    let slope: Vec<f64> = c.iter().enumerate().skip(1).map(|(k, a)| k as f64 * a).collect();
    // 丸めの大きさの中でずっと 0 の区間は、1 つの根
    let same = |a: f64, b: f64| (1..8).all(|k| zero(a + (b - a) * k as f64 / 8.0));
    let mut out: Vec<(f64, bool)> = Vec::new();
    for x in crate::groebner::real_roots(&slope).into_iter().filter(|x| zero(*x)) {
        if !out.iter().any(|(r, _)| same(*r, x)) {
            out.push((x, true));
        }
    }
    for x in crate::groebner::real_roots(&c) {
        if !out.iter().any(|(r, _)| (r - x).abs() <= 1e-14 * size || same(*r, x)) {
            out.push((x, false));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Some(out)
}

fn relation(eq: Option<(Rule, Expr)>, cuts: Vec<Rule>, strict: bool, s: &Setting, y: [f64; 3], tol: f64) -> Result<Origins, String> {
    let n = s.space.dims;
    let mut consts = s.params.clone();
    (0..n).for_each(|k| {
        consts.remove(&coord_name(k));
    });
    let scale = 1.0 + y.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    // 図は、隠れた座標が断面の値の所だけ。押した点を、まずその断面の中の元の点に戻す
    let turn = s.space.rotation_matrix();
    let hidden: Vec<ViewRow> = (0..n)
        .filter(|k| !s.space.axes.contains(k))
        .map(|k| {
            let (c0, c) = s.space.view_row(k, &turn);
            (c0 - s.space.slice.get(k).copied().unwrap_or(0.0), c)
        })
        .collect();
    let mut all = conditions(&s.view, y);
    all.extend(hidden.iter().cloned());
    let spot = solve(all, n, &[], 1e-5 * scale + tol).ok_or(CANNOT)?;
    let mut y = y;
    // 断面を真横から見ているとき（押した点に断面の中の点が何個も重なる）は、寄せない
    let exact = spot.free.is_empty();
    if exact {
        let within = solve(hidden, n, &[], 1e-9 * scale).ok_or(CANNOT)?;
        let anchor = match &eq {
            Some((f, _)) => settle(f, spot.base.clone(), &within.dirs, scale).ok_or(CANNOT)?,
            None => {
                // 境目の面の上なら寄せる。中身の点（断面のふた）なら、そのまま
                let v = largest(&cuts, std::slice::from_ref(&spot.base))[0];
                if v < 0.0 { spot.base.clone() } else { cuts.iter().find_map(|g| settle(g, spot.base.clone(), &within.dirs, scale).filter(|p| distance(p, &spot.base) <= tol)).ok_or(CANNOT)? }
            }
        };
        // 描いた図と、ここで読んだ式が食い違っていないか
        let to = s.view.apply(&anchor);
        if !(distance(&to, &y) <= tol) || !in_front(&s.view, &anchor) {
            return Err(CANNOT.into());
        }
        y = to;
    }
    let fiber = fiber(&s.view, n, &s.space.axes, y, 1e-5 * scale).ok_or(CANNOT)?;
    let noise = if exact { 1e-13 } else { 1e-6 };
    let kept = |p: &Vec<f64>| cuts.iter().all(|g| g.values(std::slice::from_ref(p))[0] <= 1e-9 * scale);
    let done = |how: How, found: Vec<Origin>, fiber: Fiber| Ok(Origins { y, fiber, how, names: Vec::new(), found });
    let one = |p: Vec<f64>, touch: bool| Origin { p, vars: Vec::new(), touch, outside: false };
    if fiber.free.is_empty() {
        let p = fiber.base.clone();
        return done(How::Single, vec![one(p, false)], fiber);
    }
    if let Some((_, f)) = &eq {
        if let Some(c) = along(f, &fiber, &consts) {
            let Some(roots) = real_roots(&c, scale, noise) else {
                return if cuts.is_empty() { done(How::Whole, Vec::new(), fiber) } else { Err(CANNOT.into()) };
            };
            let mut found: Vec<Origin> =
                roots.into_iter().map(|(t, touch)| one(fiber.at(&[t]), touch)).filter(|o| in_front(&s.view, &o.p) && kept(&o.p)).collect();
            sort(&mut found, &s.space.axes);
            return done(How::Roots, found, fiber);
        }
        if !cuts.is_empty() {
            return Err(CANNOT.into());
        }
    }
    let op = if eq.is_some() { "=" } else if strict { "<" } else { "≤" };
    let rules = eq.map_or(cuts, |(f, _)| vec![f]);
    ASKED.with(|a| a.borrow_mut().1 = Some(Asked { rules, fiber: fiber.clone() }));
    done(How::Search { op }, Vec::new(), fiber)
}

/// 点 p を、向き dirs の中で動かして F = 0 の上へ寄せる（ニュートン法）。寄らなければ None
fn settle(f: &Rule, mut p: Vec<f64>, dirs: &[Vec<f64>], scale: f64) -> Option<Vec<f64>> {
    // 断面の中の正規直交な向き
    let mut e: Vec<Vec<f64>> = Vec::new();
    for d in dirs {
        let mut d = d.clone();
        for b in &e {
            let c: f64 = b.iter().zip(&d).map(|(a, b)| a * b).sum();
            d.iter_mut().zip(b).for_each(|(d, b)| *d -= c * b);
        }
        let long = d.iter().map(|v| v * v).sum::<f64>().sqrt();
        e.push(d.iter().map(|v| v / long).collect());
    }
    let h = 1e-5 * scale;
    let mut last = f64::INFINITY;
    for _ in 0..60 {
        let mut at = vec![p.clone()];
        for d in &e {
            at.extend([-h, h].map(|h| p.iter().zip(d).map(|(p, d)| p + h * d).collect::<Vec<f64>>()));
        }
        let v = f.values(&at);
        let g: Vec<f64> = v[1..].chunks_exact(2).map(|w| (w[1] - w[0]) / (2.0 * h)).collect();
        let g2: f64 = g.iter().map(|g| g * g).sum();
        if v[0] == 0.0 {
            return Some(p);
        }
        let step = v[0] / g2.sqrt();
        if !step.is_finite() {
            return None;
        }
        if step.abs() <= 1e-14 * scale || step.abs() <= 1e-9 * scale && step.abs() >= last {
            return Some(p);
        }
        last = step.abs();
        for (d, g) in e.iter().zip(&g) {
            p.iter_mut().zip(d).for_each(|(p, d)| *p -= v[0] * g / g2 * d);
        }
    }
    (last <= 1e-7 * scale).then_some(p)
}

// ---- 画面へ ----

fn list(v: &[f64]) -> String {
    let one = |v: &f64| if v.is_finite() { format!("{v:e}") } else { "null".into() };
    format!("[{}]", v.iter().map(one).collect::<Vec<_>>().join(","))
}

/// 画面に渡す JSON。`rows` は、式の座標から行の回転をした後の座標（断面の値と比べるもの）への 1 次式
pub fn json(o: &Origins, s: &Setting) -> String {
    let nested = |v: &[Vec<f64>]| format!("[{}]", v.iter().map(|r| list(r)).collect::<Vec<_>>().join(","));
    let turn = s.space.rotation_matrix();
    // 次元より先の座標（行の回転だけが使う）も。画面が段ごとの値を出すのに使う
    let turned: Vec<Vec<f64>> = (0..crate::equation::rot_dims(s.space.dims))
        .map(|k| {
            let (c0, c) = s.space.view_row(k, &turn);
            [vec![c0], c].concat()
        })
        .collect();
    let rows = &turned[..s.space.dims];
    let stages: Vec<Vec<f64>> = s.view.near.iter().map(|(c0, c)| [vec![*c0], c.clone()].concat()).collect();
    let front = s.view.hidden.first().filter(|_| s.view.dist > 0.0).map(|((c0, c), _)| [vec![c0 / s.view.dist], c.iter().map(|v| v / s.view.dist).collect()].concat());
    let (how, cells, op) = match &o.how {
        How::Points => ("points", 0, ""),
        How::Grid { cells } => ("grid", *cells, ""),
        How::Roots => ("roots", 0, ""),
        How::Whole => ("whole", 0, ""),
        How::Single => ("single", 0, ""),
        How::Search { op } => ("search", 0, *op),
    };
    // 複素数の媒介変数（declare/source.rs）は、元の文字の値で
    let given = |vars: &Vec<f64>| crate::declare::source::original(&o.names, vars);
    let names = o.found.iter().find_map(|f| given(f.vars.first()?)).map_or_else(|| o.names.clone(), |g| g.0);
    let found: Vec<String> = o
        .found
        .iter()
        .map(|f| {
            let vars: Vec<Vec<f64>> = f.vars.iter().map(|v| given(v).map_or_else(|| v.clone(), |g| g.1)).collect();
            format!(r#"{{"p":{},"vars":{},"touch":{},"outside":{}}}"#, list(&f.p), nested(&vars), f.touch, f.outside)
        })
        .collect();
    format!(
        r#"{{"id":{},"y":{},"base":{},"dirs":{},"free":{:?},"rows":{},"turned":{},"stages":{},"front":{},"near":{NEAR},"how":"{how}","cells":{cells},"op":"{op}","names":{:?},"found":[{}]}}"#,
        asked_id(),
        list(&o.y),
        list(&o.fiber.base),
        nested(&o.fiber.dirs),
        o.fiber.free,
        nested(rows),
        nested(&turned),
        nested(&stages),
        front.map_or("null".into(), |f| list(&f)),
        names,
        found.join(",")
    )
}
