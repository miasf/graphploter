//! 有理数を動かす像 {(f(t), g(t)) | t ∈ ℚ}（文書 27 の NQ5）。
//!
//! - t = p/q を分母の小さい順に並べ、点は分数のまま計算して、同じ点を 1 つにする（[`discrete::listed`]）。▶ で分母の上限が増える
//! - 後ろに、t を実数で動かした曲線を薄く引く。f が連続で条件が不等式だけなら、像はその曲線の上で稠密なので、そう書く（条件に等式があるときなどは書かない）
//! - t の範囲は、1 次の条件と、表示範囲に入る t から決める。t がどんなに大きくても像が見えているとき（円の媒介変数）は、分子の大きさも分母と同じ上限で止める
//! - t ∉ ℚ（ℝ∖ℚ）は、薄い曲線と説明だけ
//! - ⚙: `q`（分母の上限）・`closure`（薄い曲線を重ねる）。どれも前は誤りだった行なので、行の印によらない

use super::{chain, discrete, linear_bounds};
use crate::equation::{Plot, Space};
use crate::eval::{as_real, Params, Program};
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::timing::now_ms;
use crate::views::numbers::grow::{self, Grown};
use num_complex::Complex64;

/// t の候補を並べる時間（条件と点の計算は `discrete` が 3 秒で区切る）
const LISTING_MS: f64 = 1000.0;
/// 自動で決める分母の上限の、いちばん大きい数
const AUTO: i64 = 60;
/// 行き先の決まらない像（cos t など）を止める t の大きさ
const FAR: f64 = 16.0;

fn rational(f: &Formula) -> Option<&str> {
    match f {
        Formula::In(Expr::Var(v), SetE::Numbers('ℚ')) => Some(v),
        _ => None,
    }
}

/// 条件の「かつ」に t ∈ ℚ か t ∉ ℚ があれば、その図（1 行だけの図にする。和の中では [`in_union`]）
pub(super) fn find(items: &[Expr], cond: &Formula, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let mut conds = Vec::new();
    discrete::conjuncts(cond, &mut conds, 0);
    let inside = conds.iter().find_map(rational);
    let outside = conds.iter().find_map(|c| if let Formula::Not(f) = c { rational(f) } else { None });
    let Some(name) = inside.or(outside).map(str::to_string) else { return Ok(None) };
    if space.coord_names.is_some() || space.complex_coords || space.surface.is_some() || items.iter().any(|e| matches!(e, Expr::List(..) | Expr::Tuple(_))) {
        return Ok(None);
    }
    if inside.is_some() && outside.is_some() {
        return Err("有理数と無理数の条件は、1 つの文字に片方だけ書いてください".into());
    }
    let whole = inside.is_some();
    let rest: Vec<Formula> = conds
        .into_iter()
        .filter(|c| rational(c).is_none() && !matches!(c, Formula::Not(f) if rational(f).is_some()) && !matches!(c, Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if *v == name))
        .collect();
    let mut names = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut names));
    rest.iter().for_each(|c| c.collect_vars(&mut names));
    let free = |n: &String| *n != name && !params.contains_key(n) && crate::expand::expand(&Expr::Var(n.clone()), params).is_ok_and(|e| e == Expr::Var(n.clone()));
    if let Some(n) = names.iter().find(|n| free(n)) {
        return Err(format!("有理数を動かす像は、動かす文字が 1 つ（{name}）だけのときに描けます。{n} も動いています"));
    }
    if params.contains_key(&name) {
        return Ok(None);
    }
    let curve = Curve::new(items, &rest, &name, params, space)?;
    let mut s = Scene { feature: "numbers", ..Default::default() };
    if curve.shown() {
        s.line(Layer { role: Role::Faint, name: format!("{name} が実数のとき"), points: curve.line(), ..Default::default() });
    }
    if !whole {
        s.kind = "無理数 ℝ∖ℚ の像".into();
        s.note(if curve.dense {
            format!("{name} が無理数の点は、{name} を実数で動かした図（薄い線）の上で稠密です。1 つずつは描き分けられないので、点は出していません")
        } else {
            "無理数の点は 1 つずつ描き分けられないので、点は出していません".into()
        });
        curve.limit_note(&mut s);
        return Ok(Some(Plot::Scene(Box::new(s))));
    }
    let (upto, list, points) = curve.points(items, &rest, params)?;
    s.kind = format!("有理数 ℚ の像（分母 {upto} まで。点 {} 個）", points.len());
    let mut note = format!("{name} = p/q を、分母 {upto} まで");
    if curve.endless() {
        note.push_str("（分子の大きさも、同じ数まで）");
    }
    if curve.dense {
        note.push_str(&format!("。像は、{name} を実数で動かした図（薄い線）の上で稠密"));
    }
    s.note(note);
    curve.limit_note(&mut s);
    let rows = space.view_rows();
    let place = |p: &[f64]| rows.each_ref().map(|(c, k)| c + k.iter().zip(p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>());
    let points: Vec<(i64, P3)> = points.iter().map(|(k, p)| (list[*k].2, place(p))).collect();
    if points.is_empty() {
        s.note("この分母までに、条件の成り立つ有理数（か、表示範囲に入る点）がありません");
        return Ok(Some(Plot::Scene(Box::new(s))));
    }
    // 点の印（8 px）どうしが重なるほど多ければ、小さい印に
    let small = curve.dense && points.len() as f64 * 10.0 > curve.long();
    let layer = Layer { name: format!("分母 {upto} まで"), ..Default::default() };
    grow::finish(&mut s, vec![Grown { layer, points }], upto, "分母", small);
    Ok(Some(Plot::Scene(Box::new(s))))
}

/// ほかの図形との和（∪）の中では、点だけにする（絵は 1 行に 1 つしか出せない）
pub(crate) fn in_union(plot: Plot) -> Result<Plot, String> {
    let Plot::Scene(s) = plot else { return Ok(plot) };
    if s.points.is_empty() {
        return Err("無理数を動かす像は、∪ の中では使えません（1 つの行に分けてください）".into());
    }
    let points = s.points.iter().flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect();
    Ok(Plot::Points { points, line: false, sequence: None })
}

/// t を実数で動かした図
struct Curve {
    /// 動かす文字
    name: String,
    maps: Vec<Program>,
    /// 条件（「かつ」の並びの「または」。空なら条件なし）
    clauses: Vec<Vec<(Program, Program, Op)>>,
    /// t の範囲（±∞ なら、どんなに大きい t でも見えている）
    range: (f64, f64),
    /// 果てまで見えているのに行き先の決まらない t（cos t など）を、途中で止めたか
    stopped: bool,
    /// 像が、この図の上で稠密と言えるか
    dense: bool,
    space: Space,
    view: [f64; 6],
    flat: bool,
    /// 1 画素の幅
    px: f64,
}

/// 値がつながって変わる式か（⌊x⌋ などが無い）
fn continuous(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => continuous(a),
        Expr::Bin(op, a, b) => matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow) && continuous(a) && continuous(b),
        Expr::Call(f, args) => {
            matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Exp | Func::Ln | Func::Sqrt | Func::Abs | Func::Re | Func::Im | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan) && args.iter().all(continuous)
        }
        _ => false,
    }
}

impl Curve {
    fn new(items: &[Expr], rest: &[Formula], name: &str, params: &Params, space: &Space) -> Result<Curve, String> {
        let settings = crate::views::settings();
        let (view, flat) = (crate::expand::view_box(), space.flat_slice || crate::equation::flat_view());
        let px = settings.number("px", 0.0);
        let px = if px > 0.0 { px } else if flat { (view[1] - view[0]) / 1350.0 } else { (0..3).map(|k| view[2 * k + 1] - view[2 * k]).fold(0.0, f64::max) / 400.0 };
        let compile = |e: &Expr| -> Result<Program, String> {
            let p = Program::compile_with(&crate::expand::expand(e, params)?, &[name], params)?;
            crate::expand::note_params(p.used_params());
            Ok(p)
        };
        let maps = items.iter().map(compile).collect::<Result<Vec<_>, _>>()?;
        let standard = Space::standard();
        let coords = standard.shown();
        let lits: Vec<Vec<Lit>> = if rest.is_empty() { Vec::new() } else { crate::logic::clauses(&Formula::And(rest.to_vec()), &coords, &crate::expand::set_def)? };
        if !rest.is_empty() && lits.is_empty() {
            return Err("条件の成り立つ数がありません".into());
        }
        let clauses = lits.iter().map(|c| c.iter().map(|l| Ok((compile(&l.l)?, compile(&l.r)?, l.op))).collect::<Result<Vec<_>, String>>()).collect::<Result<Vec<_>, _>>()?;
        // 1 次の条件から決まる範囲（「または」は全部を含む範囲）
        let put = |e: &Expr| Ok::<_, String>(crate::expand::expand(e, params)?.substitute(&|n| (n == name).then(|| Expr::Var(coords[0].clone()))));
        let mut bounds = (f64::INFINITY, f64::NEG_INFINITY);
        let mut plain = true;
        for c in &lits {
            let mut chains = Vec::new();
            for l in c {
                let rel = match l.op {
                    Op::Lt => Rel::Lt,
                    Op::Le => Rel::Le,
                    Op::Eq => Rel::Eq,
                    Op::Ne => continue,
                };
                let (a, b) = (put(&l.l)?, put(&l.r)?);
                let linear = super::affine(&a, &coords, params).is_some() && super::affine(&b, &coords, params).is_some();
                // 1 次でない ≤ は、1 点だけで成り立つことがある
                plain &= l.op == Op::Lt || (l.op == Op::Le && linear);
                plain &= continuous(&a) && continuous(&b);
                chains.push(chain(a, rel, b));
            }
            let (lo, hi) = linear_bounds(&chains, &coords, params)[0];
            let (lo, hi) = (lo.unwrap_or(f64::NEG_INFINITY), hi.unwrap_or(f64::INFINITY));
            plain &= lo < hi;
            bounds = (bounds.0.min(lo), bounds.1.max(hi));
        }
        if clauses.is_empty() {
            bounds = (f64::NEG_INFINITY, f64::INFINITY);
        }
        let expanded = items.iter().map(|e| crate::expand::expand(e, params)).collect::<Result<Vec<_>, _>>()?;
        let dense = plain && expanded.iter().all(continuous) && expanded.iter().any(|e| e.uses_var(name));
        let mut c = Curve { name: name.into(), maps, clauses, range: bounds, stopped: false, dense, space: space.clone(), view, flat, px };
        c.range = c.seen(bounds);
        // t → ±∞ で像が 1 点に近づかなければ、決まった長さで止める
        let (lo, hi) = c.range;
        let from = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0.0 };
        let loose = |sign: f64| {
            let at = |k: i32| c.at(from + sign * 2f64.powi(k));
            !matches!((at(20), at(21)), (Some(p), Some(q)) if (0..3).all(|k| (p[k] - q[k]).abs() <= 2.0 * c.px))
        };
        c.range = (if lo.is_infinite() && loose(-1.0) { from - FAR } else { lo }, if hi.is_infinite() && loose(1.0) { from + FAR } else { hi });
        c.stopped = c.range != (lo, hi);
        Ok(c)
    }

    fn limit_note(&self, s: &mut Scene) {
        if self.stopped {
            let text = |v: f64| if v.is_finite() { format!("{v}").replace('-', "−") } else { "∞".into() };
            s.note(format!("{} は {} から {} まで", self.name, text(self.range.0), text(self.range.1)));
        }
    }

    fn endless(&self) -> bool {
        self.range.0.is_infinite() || self.range.1.is_infinite()
    }

    fn shown(&self) -> bool {
        crate::views::settings().on("closure", true)
    }

    fn holds(&self, t: f64) -> bool {
        let value = |p: &Program| {
            let mut out = [Complex64::default()];
            p.eval_batch(&[&[t]], &mut out);
            as_real(out[0])
        };
        self.clauses.is_empty()
            || self.clauses.iter().any(|c| {
                c.iter().all(|(l, r, op)| {
                    let (l, r) = (value(l), value(r));
                    match op {
                        Op::Eq => l == r,
                        Op::Ne => l != r,
                        Op::Lt => l < r,
                        Op::Le => l <= r,
                    }
                })
            })
    }

    /// 画面の軸に合わせた場所（条件が成り立たない・値が無ければ `None`）
    fn at(&self, t: f64) -> Option<P3> {
        if !self.holds(t) {
            return None;
        }
        let mut out = [Complex64::default()];
        let p: Vec<f64> = self
            .maps
            .iter()
            .map(|m| {
                m.eval_batch(&[&[t]], &mut out);
                as_real(out[0])
            })
            .collect();
        p.iter().all(|v| v.is_finite()).then(|| self.space.view_rows().map(|(c, k)| c + k.iter().zip(&p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>()))
    }

    fn visible(&self, p: &P3, pad: f64) -> bool {
        (0..if self.flat { 2 } else { 3 }).all(|k| {
            let (lo, hi) = (self.view[2 * k], self.view[2 * k + 1]);
            let pad = pad * (hi - lo);
            p[k] >= lo - pad && p[k] <= hi + pad
        })
    }

    /// 像が見えている t の範囲（両端が決まっていれば、そのまま）
    fn seen(&self, (lo, hi): (f64, f64)) -> (f64, f64) {
        if lo.is_finite() && hi.is_finite() {
            return (lo, hi);
        }
        // 0 か、決まっている端から、外へ 2 倍ずつ
        let from = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0.0 };
        let side = |sign: f64| {
            let grid = |k: i32| from + sign * 2f64.powi(k / 32 - 10) * (1.0 + f64::from(k % 32) / 32.0);
            let last = (0..=1000).rev().find(|k| self.at(grid(*k)).is_some_and(|p| self.visible(&p, 0.0)));
            match last {
                Some(k) if k > 900 => f64::INFINITY,
                Some(k) => sign * (grid(k + 1) - from),
                None => 0.0,
            }
        };
        let up = if hi.is_finite() { hi } else { from + side(1.0) };
        let down = if lo.is_finite() { lo } else { from - side(-1.0) };
        if down == up {
            // 見える t が 1 つも見つからない（条件が 1 点だけなど）
            let far = self.view.iter().fold(1.0f64, |m, v| m.max(v.abs()));
            return (if lo.is_finite() { lo } else { from - far }, if hi.is_finite() { hi } else { from + far });
        }
        (down, up)
    }

    /// 媒介変数 s（−1 から 1）の t
    fn input(&self, s: f64) -> f64 {
        let tan = |s: f64| (std::f64::consts::FRAC_PI_2 * s).tan();
        match self.range {
            (lo, hi) if lo.is_finite() && hi.is_finite() => 0.5 * (lo * (1.0 - s) + hi * (1.0 + s)),
            (lo, _) if lo.is_finite() => lo + tan(0.5 * (1.0 + s)),
            (_, hi) if hi.is_finite() => hi - tan(0.5 * (1.0 - s)),
            _ => tan(s),
        }
    }

    /// 薄い曲線（折れ線。値の無い所・跳ぶ所で切る）
    fn line(&self) -> Vec<f64> {
        const PARTS: usize = 400;
        let mut out: Vec<P3> = Vec::new();
        let end = 1.0 - 1e-9;
        let at = |k: usize| (2.0 * k as f64 / PARTS as f64 - 1.0).clamp(-end, end);
        let infinite = self.endless();
        let at = |k: usize| if infinite { at(k) } else { 2.0 * k as f64 / PARTS as f64 - 1.0 };
        let mut last = (at(0), self.at(self.input(at(0))));
        out.extend(last.1);
        for k in 1..=PARTS {
            let next = (at(k), self.at(self.input(at(k))));
            self.refine(last, next, 0, &mut out);
            last = next;
        }
        out.concat()
    }

    /// a の点の後ろに、b までの折れ線をつなぐ
    fn refine(&self, a: (f64, Option<P3>), b: (f64, Option<P3>), depth: u32, out: &mut Vec<P3>) {
        let far = |p: &P3, q: &P3| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt() / self.px;
        let near = |p: &Option<P3>| p.as_ref().is_some_and(|p| self.visible(p, 0.5));
        let enough = match (&a.1, &b.1) {
            (Some(p), Some(q)) => far(p, q) <= 3.0 || !(near(&a.1) || near(&b.1)),
            (None, None) => true,
            _ => false,
        };
        if !enough && depth < 14 {
            let s = 0.5 * (a.0 + b.0);
            let mid = (s, self.at(self.input(s)));
            self.refine(a, mid, depth + 1, out);
            self.refine(mid, b, depth + 1, out);
            return;
        }
        match (&a.1, &b.1) {
            (Some(p), Some(q)) => {
                if !enough && far(p, q) > 30.0 {
                    out.push(BREAK);
                }
                out.push(*q);
            }
            (_, Some(q)) => out.extend([BREAK, *q]),
            _ => {}
        }
    }

    /// 見えている曲線の長さ [px]
    fn long(&self) -> f64 {
        let line = self.line();
        let points: Vec<P3> = line.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
        let step = |w: &[P3]| (0..3).map(|k| (w[0][k] - w[1][k]).powi(2)).sum::<f64>().sqrt() / self.px;
        points.windows(2).filter(|w| w.iter().all(|p| p[0].is_finite() && self.visible(p, 0.0))).map(step).sum()
    }

    /// 分母 q の候補（分子, 分母, 初めて出る上限）
    fn with(&self, q: i64, upto: i64, out: &mut Vec<(i64, i64, i64)>) {
        let d = q as f64;
        let (lo, hi) = self.range;
        // 果ての無い側は、決まっている端（無ければ 0）から、分子の上限まで
        let from = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0.0 };
        let reach = upto as f64;
        let a = if lo.is_finite() { (lo * d - 1e-9).ceil() } else { (from * d - reach).ceil() };
        let b = if hi.is_finite() { (hi * d + 1e-9).floor() } else { (from * d + reach).floor() };
        for p in a as i64..=b as i64 {
            if fieldnum::lattice::gcd_ext(i128::from(p), i128::from(q)).0 == 1 {
                let steps = if self.endless() { (p as f64 - from * d).abs().ceil() as i64 } else { 0 };
                out.push((p, q, q.max(steps)));
            }
        }
    }

    /// 分母の上限・候補・像の点（候補の番号と場所。同じ点は、分母のいちばん小さいもの 1 つ）
    #[allow(clippy::type_complexity)]
    fn points(&self, items: &[Expr], rest: &[Formula], params: &Params) -> Result<(i64, Vec<(i64, i64, i64)>, Vec<(usize, Vec<f64>)>), String> {
        let asked = crate::views::settings().number("q", 0.0);
        let all = |n: i64| {
            let start = now_ms();
            let mut out = Vec::new();
            for q in 1..=n {
                if q > 1 && q % 64 == 0 && now_ms() - start > LISTING_MS {
                    crate::expand::add_note(&format!("分母 {n} までのうち、1 秒で並べた分母 {} まで", q - 1));
                    break;
                }
                self.with(q, n, &mut out);
            }
            out.sort_by_key(|c| (c.2, c.1));
            out
        };
        let (n, list) = if asked >= 1.0 {
            let n = asked.min(1e9) as i64;
            (n, all(n))
        } else {
            // 点の間隔が、曲線の上で平均 12 画素ほどになる分母まで
            // 条件が等式のとき（曲線が無い）は、多めに調べる
            let want = if self.dense { (self.long() / 12.0).clamp(9.0, 400.0) } else { 400.0 } as usize;
            let mut n = 1;
            let mut list = all(1);
            while list.len() < want && n < AUTO {
                n += 1;
                list = all(n);
            }
            (n, list)
        };
        let values: Vec<Expr> = list.iter().map(|(p, q, _)| if *q == 1 { Expr::Num(*p as f64) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(*p as f64)), Box::new(Expr::Num(*q as f64))) }).collect();
        let points = discrete::listed(items, &self.name, values, rest, params)?.ok_or("有理数を動かす像の条件が、分数で調べられない形です")?;
        Ok((n, list, points))
    }
}
