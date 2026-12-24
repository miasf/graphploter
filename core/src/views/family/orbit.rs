//! 座標の入った漸化式の項を、番号ごとに並べた点の図（文書 33 の TI10）: 分岐図 $\{(x,a_n)\mid x\in[0,4],\ n\in\{100,\dots,200\}\}$・
//! $a_{n+1}=xa_n(1-a_n)$。項の式は番号とともに 2 倍ずつ大きくなるので、式を作らず、媒介変数の値ごとに数で進める

use super::{Family, Line};
use crate::expand::current_defs;
use crate::parser::{BinOp, Expr};
use crate::eval::Program;
use crate::scene::{Density, BREAK, Frames, Layer, Part, Role, Scene, Target, Track, P3};
use crate::views::Row;

/// 番号がここまでなら、項の式を作って曲線で描く今までの道（前の項が 1 回だけ出る $a_n^2+x$ は、式が 2 倍ずつにならないので長め）
const SMALL: f64 = 10.0;
const SMALL_ONCE: f64 = 25.0;
/// 進める番号の上限
const LONG: f64 = 100_000.0;
/// 点の総数の目安（点で描く・濃さの図で描く）
const POINTS: usize = 300_000;
const DENSE: usize = 600_000;
/// `bifurcation(f, …)` の、捨てる項の数と、濃さの図に使う項の数
const BURN_IN: i64 = 400;
pub(super) const SAMPLES: i64 = 200;

/// $n+d$ の $d$
fn shift(e: &Expr, n: &str) -> Option<i64> {
    match e {
        Expr::Var(v) if v == n => Some(0),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => match **b {
            Expr::Num(k) if k.fract() == 0.0 => shift(a, n).map(|s| if *op == BinOp::Add { s + k as i64 } else { s - k as i64 }),
            _ => None,
        },
        _ => None,
    }
}

/// この形の行なら、その図
pub(super) fn scene(line: &Line, f: &Family, row: &Row) -> Result<Option<Scene>, String> {
    let ([t], [index]) = (&f.params[..], &f.indices[..]) else { return Ok(None) };
    let defs = current_defs();
    // 点が使う数列は 1 つだけで、番号は n のまま
    let found = std::cell::RefCell::new(Vec::new());
    let other = std::cell::Cell::new(false);
    line.point.rewrite(&|e| {
        match e {
            Expr::Index { name, index: k } if matches!(&**k, Expr::Var(v) if *v == index.name) => found.borrow_mut().push(name.clone()),
            Expr::Index { .. } | Expr::Binder { .. } => other.set(true),
            _ => {}
        }
        None
    });
    let mut names = found.into_inner();
    names.dedup();
    let ([name], false) = (&names[..], other.get() || defs.get(&t.name).is_some()) else { return Ok(None) };
    let Some((var, left, body)) = defs.seq(name).and_then(|s| s.single_step()) else { return Ok(None) };
    let (before, number) = (" s", " n");
    let (uses, bad) = (std::cell::Cell::new(0), std::cell::Cell::new(false));
    let step = body.rewrite(&|e| match e {
        Expr::Index { name: other, index } => {
            uses.set(uses.get() + 1);
            bad.set(bad.get() || other != name || shift(index, var) != Some(left - 1));
            Some(Expr::Var(before.into()))
        }
        Expr::Binder { .. } => {
            bad.set(true);
            None
        }
        _ => None,
    });
    let endless = index.endless;
    let total = f.total();
    let at: Vec<f64> = (0..total).map(|k| f.at(k)[0]).collect();
    let last = at.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let small = if uses.get() > 1 { SMALL } else { SMALL_ONCE };
    if bad.get() || uses.get() == 0 || !body.uses_var(&t.name) || !(last > small && last <= LONG) || at.iter().any(|k| k.fract() != 0.0) {
        return Ok(None);
    }
    let Some(first) = defs.first_known_term(name, row.params) else { return Ok(None) };
    let one = |e: &Expr| -> Result<Option<Expr>, String> { Ok(match &row.expanded(e)?[..] { [e] => Some(e.clone()), _ => None }) };
    let step = step.substitute(&|v| (v == var).then(|| Expr::Var(number.into())));
    let (Some(step), Some(start)) = (one(&step)?, one(&Expr::Index { name: name.clone(), index: Box::new(Expr::Num(first as f64)) })?) else { return Ok(None) };
    // 前の項の 1 次式（$a_{n+1}=xa_n$ など）は、番号ごとの曲線のまま
    if uses.get() == 1 {
        let slope = crate::diff::diff(&step, before).and_then(|d| crate::diff::diff(&d, before));
        if slope.is_ok_and(|d| d == Expr::Num(0.0)) {
            return Ok(None);
        }
    }
    let bend = bend_of(&step, before, number, |d| row.compile(d, &[&t.name, before, number]));
    let step = row.compile(&step, &[&t.name, before, number])?;
    let start = row.compile(&start, &[&t.name])?;
    let point = line.point.rewrite(&|e| match e {
        Expr::Index { .. } => Some(Expr::Var(before.into())),
        _ => None,
    });
    let point_exprs = row.expanded(&point)?;
    let point = point_exprs.iter().map(|e| row.compile(e, &[&index.name, &t.name, before])).collect::<Result<Vec<_>, _>>()?;
    if !(2..=3).contains(&point.len()) {
        return Ok(None);
    }
    // 点の式が番号そのものを使うなら、枝・筋の曲線は 1 つに決まらない
    let steady = !point_exprs.iter().any(|e| e.uses_var(&index.name));
    crate::expand::note_used(name);

    let kind = format!("番号ごとの点（n = {}〜{} の {total} 個。x の値ごとに漸化式を進めた）", at.iter().copied().fold(f64::INFINITY, f64::min), last).replace("n = ", &format!("{} = ", index.name)).replace("x の", &format!("{} の", t.name));
    let kind = if endless { format!("番号ごとの点（{} = {} から先の {total} 個。拡大すると項を増やす。{} の値ごとに漸化式を進めた）", index.name, at[0], t.name) } else { kind };
    if let Some(name) = &line.defines {
        crate::expand::mark_def_line(name, Some(kind.clone()));
    }
    let mut scene = Scene::new(kind);
    if !row.draw {
        return Ok(Some(scene));
    }
    let axis = point_exprs.iter().position(|e| *e == Expr::Var(t.name.clone()));
    let mut order = at;
    order.sort_by(f64::total_cmp);
    order.dedup();
    let walk = Walk { step: &step, bend: bend.as_ref(), start: &start, point: &point, order, first, left, lo: t.lo, hi: t.hi, axis, endless, steady };
    walk.draw(&mut scene, &index.name, row)?;
    Ok(Some(scene))
}

/// `bifurcation(f, 初期値, 下限, 上限)`: 2D では、定義で書いた分岐図と同じ濃さの図で描く（3D・点で描く設定なら今までの点の並び）
pub(super) fn command(row: &Row) -> Result<Option<Scene>, String> {
    if !row.flat || !row.draw || row.settings.on("dots", false) || !row.source.strip_prefix("@bifurcation").is_some_and(|r| r.trim_start().starts_with('(')) {
        return Ok(None);
    }
    // 引数の誤りの文は、今までの道に任せる
    let Some(args) = Some(row.args()).filter(|a| a.len() == 4) else { return Ok(None) };
    let (map, [t, state, n]) = (args[0].text.trim(), [" r", " s", " n"]);
    if crate::expand::function_sides(map) != Some((2, 1)) {
        return Ok(None);
    }
    let number = |k: usize| -> Result<Option<f64>, String> {
        Ok(match &row.exprs(&args[k].text)?[..] {
            [e] => {
                let mut out = [0.0];
                row.compile(e, &[" "])?.eval_batch_real(&[&[0.0]], &mut out);
                Some(out[0])
            }
            _ => None,
        })
    };
    let (Some(from), Some(lo), Some(hi)) = (number(1)?, number(2)?, number(3)?) else { return Ok(None) };
    if !(lo < hi && lo.is_finite() && hi.is_finite() && from.is_finite()) {
        return Ok(None);
    }
    let var = |v: &str| Expr::Var(v.into());
    let call = Expr::Apply { name: map.into(), primes: 0, args: vec![var(state), var(t)] };
    let (step, bend) = match &row.expanded(&call)?[..] {
        [e] => (row.compile(e, &[t, state, n])?, bend_of(e, state, n, |d| row.compile(d, &[t, state, n]))),
        _ => return Ok(None),
    };
    let start = row.compile(&Expr::Num(from), &[t])?;
    let point = [row.compile(&var(t), &[n, t, state])?, row.compile(&var(state), &[n, t, state])?];
    let mut scene = Scene::new(format!("分岐図（{} 番目からの {SAMPLES} 項の濃さ。拡大すると項を増やす）", BURN_IN + 1));
    let order = (BURN_IN + 1..=BURN_IN + SAMPLES).map(|k| k as f64).collect();
    let walk = Walk { step: &step, bend: bend.as_ref(), start: &start, point: &point, order, first: 0, left: 1, lo, hi, axis: Some(0), endless: true, steady: true };
    walk.draw(&mut scene, "n", row)?;
    Ok(Some(scene))
}

/// 右辺の、前の項での微分（番号を使う右辺・微分できない右辺は None）
fn bend_of(step: &Expr, before: &str, number: &str, compile: impl Fn(&Expr) -> Result<Program, String>) -> Option<Program> {
    (!step.uses_var(number)).then(|| crate::diff::diff(step, before).ok()).flatten().and_then(|d| compile(&d).ok())
}

/// 元の座標から画面の点へ（[`Row::place`] は 1 次式なので、初めに係数だけ取り出しておく）
struct Placing {
    base: P3,
    grow: [P3; 3],
}

impl Placing {
    fn new(row: &Row, dims: usize) -> Placing {
        let base = row.place(&vec![0.0; dims]);
        let mut grow = [[0.0; 3]; 3];
        for (k, g) in grow.iter_mut().enumerate().take(dims) {
            let mut p = vec![0.0; dims];
            p[k] = 1.0;
            let one = row.place(&p);
            *g = [one[0] - base[0], one[1] - base[1], one[2] - base[2]];
        }
        Placing { base, grow }
    }

    /// 成分ごとに並べた点の j 番目（値が無ければ None）
    fn at(&self, out: &[Vec<f64>], j: usize) -> Option<P3> {
        let mut p = self.base;
        for (o, g) in out.iter().zip(&self.grow) {
            if !o[j].is_finite() {
                return None;
            }
            for (p, g) in p.iter_mut().zip(g) {
                *p += g * o[j];
            }
        }
        Some(p)
    }
}

/// 濃さの図に足す線の、頂点と明るさ（1 で、その列の点が全部集まった枝と同じ）
#[derive(Default)]
struct Trace {
    points: Vec<P3>,
    light: Vec<f32>,
}

impl Trace {
    fn push(&mut self, p: P3, light: f64) {
        self.points.push(p);
        self.light.push(light as f32);
    }

    fn cut(&mut self) {
        if self.points.last().is_some_and(|p| p[0].is_finite()) {
            self.push(BREAK, 0.0);
        }
    }
}

/// 落ち着いた列の並び（周期の枝）の、列ごとの値
struct Settled {
    /// 小さい順の値（落ち着いていない列は空）
    values: Vec<Vec<f64>>,
    /// 続きが短い列（細い窓。拡大すると枝になって現れる）
    thin: Vec<bool>,
    /// 枝が分かれる所の、まだ落ち着いていない列（枝の線でつないだ。カオスではないので、筋は無い）
    slow: Vec<bool>,
    /// 隣どうしが離れていかない、まだ落ち着いていない列（カオスではないので、筋は無い）
    calm: Vec<bool>,
}

/// 媒介変数の値ごとに、漸化式を数で進める
struct Walk<'a> {
    /// (媒介変数, 前の項, 番号) → 次の項
    step: &'a Program,
    /// `step` の、前の項での微分
    bend: Option<&'a Program>,
    /// 媒介変数 → 初項
    start: &'a Program,
    /// (番号, 媒介変数, 項) → 点の成分
    point: &'a [Program],
    /// 点を置く番号（小さい順）
    order: Vec<f64>,
    /// 初項の番号と、規則の左辺の番号のずれ
    first: i64,
    left: i64,
    lo: f64,
    hi: f64,
    /// 媒介変数がそのまま入っている点の成分
    axis: Option<usize>,
    /// 番号に終わりが無い（拡大で見える点が減った分だけ、先の項まで進めて足す）
    endless: bool,
    /// 点の式が番号そのものを使わない
    steady: bool,
}

/// 濃い筋（[`Walk::creases`]）を、頂点を何回写した所まで調べるか
const DEEPEST: usize = 64;
/// 筋の、いちばん浅い所の明るさと、描くのをやめる明るさ・枝の線の明るさ
const RIDGE: f64 = 0.3;
const FAINT: f64 = 0.002;
const BRANCH: f64 = 0.4;
/// 同じ値と見る近さ（値の範囲の、画面に見えている分に対して）
const SAME: f64 = 3e-4;
/// これより短い（列の数）落ち着いた所は、細い窓と見る
const THIN: usize = 8;
/// 1 回進むごとの、隣どうしの離れ方（$\ln|f'|$ の平均）が、これより大きければカオスと見る
const SPREADS: f64 = 0.02;
/// 枝の線をつなぐ、落ち着いていない列の数の上限
const BRIDGE: usize = 40;
/// 筋の近くに点があるかを見る、前後の列の数
const AROUND: usize = 24;
/// 線でつなぐ枝の数の上限
const BRANCHES: usize = 64;
/// 終わりの無い番号の図を拡大したとき、進める項の合計（列の数 × 番号の数）の上限（描き終わり・動かしている間）
const WORK: [usize; 2] = [6_000_000, 800_000];

impl Walk<'_> {
    /// 列ごとの値の並び（`columns[j]` は小さい順）を、落ち着いた所（値が数か所に集まる）とそうでない所に分ける。`near` より近い値は同じと見る
    fn settled(columns: &[Vec<f64>], near: f64) -> Settled {
        let mut values: Vec<Vec<f64>> = columns
            .iter()
            .map(|v| {
                let mut out: Vec<(f64, usize)> = Vec::new();
                for (k, x) in v.iter().enumerate() {
                    match out.last_mut() {
                        Some((sum, n)) if x - v[k - 1] <= near => (*sum, *n) = (*sum + x, *n + 1),
                        _ => out.push((*x, 1)),
                    }
                }
                let few = out.len() <= BRANCHES && 2 * out.len() <= v.len();
                // 周期なら、どの値も同じ回数ずつ通る（落ち着く途中の列は、行き先だけに多く集まる）
                let most = out.iter().map(|o| o.1).max().unwrap_or(0);
                let even = out.iter().all(|o| 2 * o.1 >= most);
                // 1 か所に集まって見えても、広がっていれば枝ではない
                if few && even && v.last().zip(v.first()).is_some_and(|(b, a)| out.len() > 1 || b - a <= 4.0 * near) { out.iter().map(|(s, n)| s / *n as f64).collect() } else { Vec::new() }
            })
            .collect();
        let mut thin = vec![false; values.len()];
        let mut from = 0;
        while from < values.len() {
            let to = (from..values.len()).find(|&j| values[j].is_empty()).unwrap_or(values.len());
            // 画面の端で切れた所は、短くても窓とは限らない
            if to - from < THIN && from > 0 && to < values.len() {
                for j in from..to {
                    thin[j] = true;
                    values[j].clear();
                }
            }
            from = to + 1;
        }
        let slow = vec![false; values.len()];
        let calm = slow.clone();
        Settled { values, thin, slow, calm }
    }

    /// 落ち着いていない列のうち、カオスでない列: 点の列の上の $\ln|f'|$ の平均（リアプノフ指数）が正でない。
    /// 続きが短い所（細い窓や、たまたまの列）は数えない
    fn calm(&self, ts: &[f64], columns: &[Vec<f64>], settled: &mut Settled) {
        let Some(bend) = self.bend else { return };
        let (mut t, mut v, mut of) = (Vec::new(), Vec::new(), Vec::new());
        for (j, c) in columns.iter().enumerate().filter(|(j, _)| settled.values[*j].is_empty()) {
            t.resize(t.len() + c.len(), ts[j]);
            of.resize(of.len() + c.len(), j);
            v.extend_from_slice(c);
        }
        let mut out = vec![f64::NAN; v.len()];
        bend.eval_batch_real(&[&t, &v, &vec![0.0; v.len()]], &mut out);
        let mut sum = vec![0.0; ts.len()];
        for (j, m) in of.into_iter().zip(&out) {
            sum[j] += m.abs().max(1e-12).ln();
        }
        let still = |j: usize| !settled.values[j].is_empty() || !columns[j].is_empty() && sum[j] <= SPREADS * columns[j].len() as f64;
        let still: Vec<bool> = (0..ts.len()).map(still).collect();
        let mut from = 0;
        while from < still.len() {
            let to = (from..still.len()).find(|&j| !still[j]).unwrap_or(still.len());
            if to - from >= THIN {
                (from..to).for_each(|j| settled.calm[j] = settled.values[j].is_empty());
            }
            from = to + 1;
        }
    }

    /// 周期の枝を線でつなぐ（倍に分かれる所は、分かれた 2 本を元の 1 本へ）。点だけでは、拡大したとき急な所が飛び飛びになる
    fn branches(&self, trace: &mut Trace, ts: &[f64], columns: &[Vec<f64>], settled: &mut Settled, to_screen: &dyn Fn(&[f64], &[f64]) -> Vec<Option<P3>>, seen: &dyn Fn(&P3) -> bool) {
        let mut before: Option<usize> = None;
        for j in 0..ts.len() {
            let b = &settled.values[j];
            if b.is_empty() {
                continue;
            }
            // 分かれる所の近くは落ち着くのが遅いので、切れ目を越えてつなぐ
            if let Some(i) = before.filter(|i| j - i <= BRIDGE) {
                let a = &settled.values[i];
                let pairs: Vec<(f64, f64)> = if a.len() == b.len() {
                    a.iter().copied().zip(b.iter().copied()).collect()
                } else if 2 * a.len() == b.len() {
                    b.iter().enumerate().map(|(k, y)| (a[k / 2], *y)).collect()
                } else if a.len() == 2 * b.len() {
                    a.iter().enumerate().map(|(k, x)| (*x, b[k / 2])).collect()
                } else {
                    Vec::new()
                };
                // 間の列がカオスでないか、その値が、つなぐ 2 点の間に収まっているときだけ（カオスをはさんだ別の窓どうしはつながない）
                let gap = pairs.iter().map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                let inside = |v: &f64| pairs.iter().any(|(a, b)| (a.min(*b) - gap..=a.max(*b) + gap).contains(v));
                if !settled.calm[i + 1..j].iter().all(|c| *c) && !columns[i + 1..j].iter().flatten().all(inside) {
                    before = Some(j);
                    continue;
                }
                if !pairs.is_empty() {
                    settled.slow[i + 1..j].fill(true);
                }
                let (x, y): (Vec<f64>, Vec<f64>) = pairs.into_iter().unzip();
                for (p, q) in to_screen(&vec![ts[i]; x.len()], &x).into_iter().zip(to_screen(&vec![ts[j]; y.len()], &y)) {
                    if let (Some(p), Some(q)) = (p, q) {
                        if seen(&p) || seen(&q) {
                            trace.push(p, BRANCH);
                            trace.push(q, BRANCH);
                            trace.cut();
                        }
                    }
                }
            }
            before = Some(j);
        }
    }

    /// カオスの帯の中の濃い筋: 山・谷（$f'(c)=0$）を写した $c_1=f(c),\ c_2=f(c_1),\dots$ の曲線。$f$ は山の頂上の近くの点を集めるので、
    /// 帯の縁と中の筋は、どれもこの曲線になる。明るさは、そこに集まる点の濃さの形 $A_k/\sqrt{|y-c_k|}$ の
    /// $A_k\propto1/\sqrt{|f'(c_1)\cdots f'(c_{k-1})|}$ から決め、画面で急な所は（同じ点が縦に散らばるので）薄くする。
    /// 縦に $Z$ 倍に拡大すると 1 画素の中の筋の強さは $\sqrt Z$ 倍になるので、拡大するほど深い筋が現れる
    #[allow(clippy::too_many_arguments)]
    fn creases(&self, trace: &mut Trace, ts: &[f64], columns: &[Vec<f64>], settled: &Settled, zoom: f64, to_screen: &dyn Fn(&[f64], &[f64]) -> Vec<Option<P3>>, seen: &dyn Fn(&P3) -> bool, slope: &dyn Fn(&P3, &P3) -> f64) {
        let Some(bend) = self.bend.filter(|_| settled.values.iter().any(Vec::is_empty)) else { return };
        let ends = columns.iter().filter_map(|v| v.first().zip(v.last())).fold((f64::INFINITY, f64::NEG_INFINITY), |e, (a, b)| (e.0.min(*a), e.1.max(*b)));
        let wide = ends.1 - ends.0;
        if !(wide > 0.0 && wide.is_finite()) {
            return;
        }
        let zero = vec![0.0; ts.len()];
        let at = |prog: &Program, s: &[f64]| {
            let mut out = vec![f64::NAN; ts.len()];
            prog.eval_batch_real(&[ts, s, &zero], &mut out);
            out
        };
        let same = 1e-5 * wide / zoom;
        // 値の範囲を分けて微分の符号の変わる所を探し、2 分法で細かくする
        const CUTS: usize = 48;
        let cut = |k: usize| ends.0 + wide * k as f64 / CUTS as f64;
        let slopes: Vec<Vec<f64>> = (0..=CUTS).map(|k| at(bend, &vec![cut(k); ts.len()])).collect();
        let found: Vec<Vec<usize>> = (0..ts.len()).map(|j| (0..CUTS).filter(|&k| slopes[k][j] * slopes[k + 1][j] < 0.0 || slopes[k][j] == 0.0 && slopes[k + 1][j] != 0.0).collect()).collect();
        for nth in 0..found.iter().map(Vec::len).max().unwrap_or(0).min(4) {
            let side = |d: usize| -> Vec<f64> { found.iter().map(|f| f.get(nth).map_or(f64::NAN, |k| cut(k + d))).collect() };
            let (mut a, mut b) = (side(0), side(1));
            let below = at(bend, &a);
            for _ in 0..52 {
                let mid: Vec<f64> = a.iter().zip(&b).map(|(a, b)| 0.5 * (a + b)).collect();
                for (j, m) in at(bend, &mid).into_iter().enumerate() {
                    if below[j] == 0.0 {
                        b[j] = a[j];
                    } else if m * below[j] > 0.0 {
                        a[j] = mid[j];
                    } else {
                        b[j] = mid[j];
                    }
                }
            }
            let mut c = at(self.step, &b);
            // 写した回数だけの、f の微分の積
            let mut spread = vec![1.0f64; ts.len()];
            let mut passed: Vec<Vec<f64>> = Vec::new();
            for _ in 0..DEEPEST {
                // 前に通った所へ戻った列（細い窓の周期）は、同じ線を重ねるだけなので終わり
                for before in &passed {
                    for ((d, c), b) in spread.iter_mut().zip(&c).zip(before) {
                        if (c - b).abs() <= same {
                            *d = f64::INFINITY;
                        }
                    }
                }
                let strong: Vec<f64> = spread.iter().map(|d| RIDGE / (1.0 + d / zoom).sqrt()).collect();
                if strong.iter().all(|w| !(*w >= FAINT)) {
                    break;
                }
                // 点の列の近くにあるか（別の落ち着き先へ向かう山もある。列ごとの点は飛び飛びなので、前後の列のどれかで近ければよい）
                let near: Vec<bool> = columns
                    .iter()
                    .zip(&c)
                    .map(|(v, c)| {
                        let k = v.partition_point(|v| v < c);
                        [k.checked_sub(1), Some(k)].into_iter().flatten().filter_map(|k| v.get(k)).any(|v| (v - c).abs() < 0.02 * wide)
                    })
                    .collect();
                let places = to_screen(ts, &c);
                let shown = |j: usize| places[j].is_some_and(|p| seen(&p));
                trace.cut();
                for j in 0..ts.len() {
                    let side = [j.checked_sub(1), Some(j + 1)].into_iter().flatten().filter(|&i| i < ts.len());
                    let on = settled.values[j].is_empty() && !settled.slow[j] && !settled.calm[j] && (shown(j) || side.clone().any(shown)) && near[j.saturating_sub(AROUND)..(j + AROUND + 1).min(ts.len())].contains(&true);
                    let Some(p) = places[j].filter(|_| on) else {
                        trace.cut();
                        continue;
                    };
                    let steep = side.filter_map(|i| places[i]).map(|q| slope(&p, &q)).fold(0.0, f64::max);
                    let light = strong[j] / (1.0 + steep * steep).powf(0.75);
                    if !(light >= FAINT) {
                        trace.cut();
                    } else {
                        trace.push(p, light);
                    }
                }
                for (d, m) in spread.iter_mut().zip(at(bend, &c)) {
                    *d *= m.abs();
                }
                let next = at(self.step, &c);
                passed.push(std::mem::replace(&mut c, next));
            }
        }
        trace.cut();
    }

    /// 媒介変数が画面の横・縦のどちらか 1 つだけを動かすなら、(画面の向き, 0 のときの位置, 1 増えたときの動き)
    fn along(&self, row: &Row) -> Option<(usize, f64, f64)> {
        let mut p = vec![0.0; self.point.len()];
        let zero = row.place(&p);
        p[self.axis?] = 1.0;
        let one = row.place(&p);
        match [one[0] - zero[0], one[1] - zero[1]] {
            [d, e] if d != 0.0 && e == 0.0 => Some((0, zero[0], d)),
            [d, e] if d == 0.0 && e != 0.0 => Some((1, zero[1], e)),
            _ => None,
        }
    }

    fn draw(&self, scene: &mut Scene, index: &str, row: &Row) -> Result<(), String> {
        let dense = row.flat && !row.settings.on("dots", false);
        let (mut lo, mut hi) = (self.lo, self.hi);
        // 濃さの図は、見えている範囲だけを細かく（拡大しても模様が粗くならないように）
        let along = self.along(row).filter(|_| dense);
        if let Some((k, zero, d)) = along {
            let (a, b) = ((row.view[2 * k] - zero) / d, (row.view[2 * k + 1] - zero) / d);
            let (a, b) = (a.min(b).max(lo), a.max(b).min(hi));
            if a < b {
                (lo, hi) = (a, b);
            }
        }
        let limit = match (row.coarse, dense) {
            (true, true) => 600,
            (true, false) => 300,
            (false, true) => 3000,
            (false, false) => 2400,
        };
        let columns = ((if dense { DENSE } else { POINTS }) / self.order.len().max(1)).clamp(200, 3000).min(limit);
        let ts: Vec<f64> = (0..=columns).map(|k| lo + (hi - lo) * k as f64 / columns as f64).collect();
        let mut state = vec![0.0; ts.len()];
        self.start.eval_batch_real(&[&ts], &mut state);
        let mut slots: Vec<(f64, Vec<P3>)> = Vec::new();
        let mut next = vec![0.0; ts.len()];
        let mut k = self.first;
        // 枝分かれの近くは落ち着くのが遅いので、拡大した分だけ、先に進めてから点を置く
        let zoom = (self.hi - self.lo) / (hi - lo);
        let settle = if self.endless && along.is_some() { (BURN_IN as f64 * (zoom.min(10.0) - 1.0)) as i64 } else { 0 };
        let mut out: Vec<Vec<f64>> = vec![vec![0.0; ts.len()]; self.point.len()];
        let ridges = along.is_some() && self.steady && row.settings.on("ridges", true);
        let placing = Placing::new(row, self.point.len());
        let mut columns_of: Vec<Vec<f64>> = vec![Vec::new(); if ridges { ts.len() } else { 0 }];
        // 画面の縦（媒介変数の動かない向き）に、点が広がっている範囲
        let mut tall = (f64::INFINITY, f64::NEG_INFINITY);
        let seen = |p: &P3| !dense || (0..2).all(|j| (row.view[2 * j]..=row.view[2 * j + 1]).contains(&p[j]));
        let (mut placed, mut inside) = (0usize, 0usize);
        // 1 まわり目は番号のとおり。終わりの無い番号で、見えている点が少なければ、続きの項を同じ数ずつ足す
        let mut round = 0;
        let mut rounds = 1;
        while round < rounds {
            for (slot, &want) in self.order.iter().enumerate() {
                if want < self.first as f64 {
                    continue;
                }
                let goal = want as i64 + settle + (round * self.order.len()) as i64;
                while k < goal {
                    // a_(v+left) = 右辺 の v
                    let v = vec![(k + 1 - self.left) as f64; ts.len()];
                    self.step.eval_batch_real(&[&ts, &state, &v], &mut next);
                    std::mem::swap(&mut state, &mut next);
                    k += 1;
                }
                let n = vec![goal as f64; ts.len()];
                for (p, out) in self.point.iter().zip(&mut out) {
                    p.eval_batch_real(&[&n, &ts, &state], out);
                }
                let all = (0..ts.len()).filter_map(|j| placing.at(&out, j));
                let points: Vec<P3> = all
                    .inspect(|p| {
                        placed += 1;
                        let y = p[along.map_or(1, |a| 1 - a.0)];
                        tall = (tall.0.min(y), tall.1.max(y));
                    })
                    .filter(seen)
                    .collect();
                inside += points.len();
                if round > 0 {
                    if let Some(s) = slots.iter_mut().find(|s| s.0 == want) {
                        s.1.extend(points);
                    }
                    continue;
                }
                slots.push((want, points));
                if ridges && slot < SAMPLES as usize {
                    columns_of.iter_mut().zip(&state).filter(|(_, v)| v.is_finite()).for_each(|(c, v)| c.push(*v));
                }
            }
            if round == 0 && self.endless && along.is_some() && inside > 0 {
                let most = WORK[usize::from(row.coarse)] / (ts.len() * self.order.len()).max(1);
                rounds = (placed / inside).min(most).max(1);
            }
            round += 1;
        }
        let mut trace = Trace::default();
        if let Some((k, _, d)) = along.filter(|_| ridges) {
            columns_of.iter_mut().for_each(|v| v.sort_by(f64::total_cmp));
            let size = [row.view[1] - row.view[0], row.view[3] - row.view[2]];
            let zoom = ((tall.1 - tall.0) / size[1 - k]).max(1.0);
            let wide = columns_of.iter().filter_map(|v| Some(v.last()? - v.first()?)).fold(0.0, f64::max);
            let mut settled = Self::settled(&columns_of, SAME * wide / zoom);
            let last = self.order.last().copied().unwrap_or(0.0);
            let to_screen = |t: &[f64], s: &[f64]| -> Vec<Option<P3>> {
                let n = vec![last; t.len()];
                let mut out = vec![vec![f64::NAN; t.len()]; self.point.len()];
                for (p, out) in self.point.iter().zip(&mut out) {
                    p.eval_batch_real(&[&n, t, s], out);
                }
                (0..t.len()).map(|j| placing.at(&out, j)).collect()
            };
            let slope = |p: &P3, q: &P3| ((p[1 - k] - q[1 - k]) / size[1 - k]).abs() / ((p[k] - q[k]) / size[k]).abs().max(1e-12);
            self.calm(&ts, &columns_of, &mut settled);
            self.branches(&mut trace, &ts, &columns_of, &mut settled, &to_screen, &seen);
            self.creases(&mut trace, &ts, &columns_of, &settled, zoom, &to_screen, &seen, &slope);
            // 数列だけの細い窓は、同じ所に点が重なって、ごみのような濃い点になる。拡大して窓が広がったときに描く
            // 終わりの無い番号なら、落ち着く途中の点も描かない（先の項へ行くほど枝に寄る）
            let hidden: Vec<bool> = settled.thin.iter().zip(&settled.slow).map(|(thin, slow)| *thin || self.endless && *slow).collect();
            if hidden.contains(&true) {
                let step = d * (hi - lo) / columns as f64;
                let first = placing.base[k] + d * lo;
                for s in &mut slots {
                    s.1.retain(|p| !hidden.get(((p[k] - first) / step).round() as usize).copied().unwrap_or(false));
                }
            }
        }
        if placed == 0 {
            return Err(format!("どの {index} でも点の値がありません。初項か範囲を直してください"));
        }
        slots.retain(|s| !s.1.is_empty());
        if slots.is_empty() {
            return Ok(());
        }
        let mut layer = Layer { role: Role::Main, ..Default::default() };
        if !trace.points.is_empty() {
            let mut line = Layer::new(Role::Main, &trace.points);
            line.values = trace.light;
            line.density = Some(Density { gap: [0.0; 2], columns: ts.len() });
            scene.line(line);
        }
        if dense {
            let mut gap = [0.0; 2];
            if let Some((k, _, d)) = along {
                gap[k] = (d * (hi - lo) / columns as f64).abs();
            }
            layer.density = Some(Density { gap, columns: ts.len() });
        }
        let mut ends = Vec::new();
        for (n, points) in &slots {
            layer.pieces.push((layer.points.len() / 3) as u32);
            layer.tags.push(format!("{index} = {n}"));
            layer.points.extend(points.iter().flatten());
            ends.push((layer.points.len() / 3) as f64);
        }
        let target = Target::Points(scene.point(layer));
        if slots.len() >= 2 {
            scene.frames = Some(Frames {
                name: index.into(),
                times: slots.iter().map(|s| s.0).collect(),
                at: slots.len() - 1,
                tracks: vec![Track { target, part: Part::Shown, data: ends.iter().flat_map(|e| [0.0, *e]).collect() }],
                texts: slots.iter().map(|s| format!("{index} = {}", s.0)).collect(),
            });
        }
        Ok(())
    }
}
