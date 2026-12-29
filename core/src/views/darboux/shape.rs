//! 関数 1 つの、有界な区間（[`rises`] では無限でもよい）の上の形: 連続で折れ目の無い区間の並びと、その端での片側の極限（文書 28 の RL4b）。
//!
//! 上積分・下積分の判定（不連続点が有限個か・有界か）、全変動（上がり下がりの山と谷）、振れ幅、スティルチェス積分（g の跳び）が、
//! どれもここから答える。分けきれない所は、半分ずつにして調べ直す（時間で区切って続きを計算する）。跳びが 1 点に集まっていて
//! 分け終わらない所（$\lfloor\frac1x\rfloor$ の 0 の近く）は [`Shape::unknown`] に残す

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::Interval;
use crate::line_set::image::{one_side, regions, FAR};
use crate::line_set::signs::{replace, Sign, Solver};
use crate::parser::{BinOp, Expr};
use crate::timing::{job, note_unfinished, resume, save, Resumed};

/// 全体の幅の、この割合より狭くなっても分けきれない所は、跳びか振動が 1 点に集まっているとみなす
const NARROW: f64 = 1.0 / 1024.0;

/// 連続で折れ目の無い開区間 $(a, b)$
#[derive(Debug, Clone)]
pub(crate) struct Gap {
    pub a: f64,
    pub b: f64,
    /// 区間の中での式（$\lfloor x\rfloor$・場合分けなどを、その区間の値に直したもの）
    pub e: Expr,
    /// $a$ の右・$b$ の左の極限（±∞ もある。無い・決められないなら `None`）
    pub left: Option<f64>,
    pub right: Option<f64>,
    /// 値の範囲が有界か（決められなければ `None`）
    pub bounded: Option<bool>,
}

/// 区間の端・区間の間の点
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Node {
    pub x: f64,
    /// 値（無ければ `None`）
    pub v: Option<f64>,
    /// 左・右の極限（区間の外・決められない側は `None`）
    pub before: Option<f64>,
    pub after: Option<f64>,
}

impl Node {
    /// 点での値と、両側の極限のうち、分かっているもの
    fn values(&self) -> impl Iterator<Item = f64> {
        [self.v, self.before, self.after].into_iter().flatten()
    }

    /// この点での振れ幅（まわりをどれだけ狭めても残る、上限と下限の差）
    pub fn jump(&self) -> f64 {
        let (lo, hi) = self.values().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        if hi > lo { tiny(hi - lo, lo.abs().max(hi.abs())) } else { 0.0 }
    }

    /// 値が無い点の代わりの値（両側の極限の片方）
    pub fn filled(&self) -> Option<f64> {
        self.v.or(self.before).or(self.after)
    }
}

/// 丸めの分だけの差は 0
pub(crate) fn tiny(d: f64, size: f64) -> f64 {
    if d.abs() <= 1e-9 * size.max(1e-3) { 0.0 } else { d }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Shape {
    pub a: f64,
    pub b: f64,
    pub gaps: Vec<Gap>,
    /// 値の無い区間
    pub holes: Vec<(f64, f64)>,
    /// 分けきれなかった区間
    pub unknown: Vec<(f64, f64)>,
    /// 標本でだけ確かめた所・連続かどうかを式の形から言えない関数がある
    pub sampled: bool,
    /// 端と、区間の間の点（小さい順）
    pub nodes: Vec<Node>,
}

impl Shape {
    /// すべての点で分けられ、値の無い区間も無いか
    pub fn complete(&self) -> bool {
        self.unknown.is_empty() && self.holes.is_empty()
    }

    /// 不連続な点（値の無い点は、両側の極限が同じなら入れない）
    pub fn jumps(&self) -> impl Iterator<Item = &Node> {
        self.nodes.iter().filter(|n| n.jump() > 0.0)
    }

    /// 上に有界か・下に有界か（決められなければ `None`）
    pub fn bounds(&self) -> (Option<bool>, Option<bool>) {
        let side = |up: bool| {
            let far = if up { f64::INFINITY } else { f64::NEG_INFINITY };
            if self.gaps.iter().any(|g| g.left == Some(far) || g.right == Some(far)) {
                return Some(false);
            }
            let known = |g: &Gap| g.bounded == Some(true) || (g.left.is_some() && g.right.is_some());
            (self.unknown.is_empty() && self.gaps.iter().all(known)).then_some(true)
        };
        (side(true), side(false))
    }
}

/// 連続だと分かっている関数（値のある所で）
fn continuous(e: &Expr) -> bool {
    use Func::*;
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => continuous(a),
        Expr::Bin(_, a, b) => continuous(a) && continuous(b),
        Expr::Call(f, args) => {
            let known = matches!(
                f,
                Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Sqrt | Surd | Ln | Log10 | Exp | Abs | Min | Max
            );
            known && args.iter().all(continuous)
        }
        _ => false,
    }
}

/// 式の中の、いちばん内側の場合分け
fn piece(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Neg(a) => piece(a),
        Expr::Bin(_, a, b) => piece(a).or_else(|| piece(b)),
        Expr::Call(f, args) => args.iter().find_map(piece).or((*f == Func::Piece).then_some(e)),
        _ => None,
    }
}

type Part = (f64, f64, Expr);

struct Work<'a> {
    var: &'a str,
    params: &'a Params,
    size: f64,
}

impl Work<'_> {
    /// 場合分けを、条件の変わる点の間ごとの式に直す。`stuck` は分けられなかった区間
    fn cases(&self, s: &Solver, e: &Expr, lo: f64, hi: f64, out: &mut Vec<Part>, stuck: &mut Vec<(f64, f64)>) {
        let Some(node) = piece(e).cloned() else {
            out.push((lo, hi, e.clone()));
            return;
        };
        let Expr::Call(_, args) = &node else { return };
        // 場合ごとの (条件, 値)。条件は「余白 > 0（狭い）か ≥ 0」
        let mut list = Vec::new();
        let mut k = 0;
        while k + 2 <= args.len() {
            let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else {
                stuck.push((lo, hi));
                return;
            };
            let (n, strict) = (*n as usize, *strict as u64);
            if k + 2 + n >= args.len() {
                break;
            }
            let margins: Vec<_> = args[k + 2..k + 2 + n].iter().enumerate().map(|(j, m)| (s.signs(m, lo, hi), strict >> j & 1 == 1)).collect();
            list.push((margins, &args[k + 2 + n]));
            k += n + 3;
        }
        let mut xs: Vec<f64> = list.iter().flat_map(|(m, _)| m.iter().flat_map(|(c, _)| c.xs.iter().copied())).chain([lo, hi]).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() <= s.tol(*b));
        // 丸めでまとめた端の点は、もとの端のまま
        (xs[0], *xs.last_mut().expect("端の点")) = (lo, hi);
        for w in xs.windows(2) {
            let mid = 0.5 * w[0] + 0.5 * w[1];
            let sign = |c: &crate::line_set::signs::Cut<Sign>| c.gaps.iter().enumerate().find(|(k, _)| c.xs[*k] <= mid && mid <= c.xs[k + 1]).map_or(Sign::Unknown, |(_, g)| *g);
            let mut chosen = Some(Expr::Num(f64::NAN));
            for (margins, value) in &list {
                let signs: Vec<(Sign, bool)> = margins.iter().map(|(c, strict)| (sign(c), *strict)).collect();
                let holds = |(g, strict): &(Sign, bool)| *g == Sign::Pos || (*g == Sign::Zero && !strict);
                if signs.iter().all(holds) {
                    chosen = Some((*value).clone());
                    break;
                }
                // 決められない条件が残れば、ここは決められない（成り立たない条件が 1 つでもあれば、次の場合へ）
                if !signs.iter().any(|g| !holds(g) && g.0 != Sign::Unknown) {
                    chosen = None;
                    break;
                }
            }
            match chosen {
                Some(v) => self.cases(s, &replace(e, &node, &v), w[0], w[1], out, stuck),
                None => stuck.push((w[0], w[1])),
            }
        }
    }

    /// 区間 1 つを分ける。戻り値は、分けきれなかった区間
    fn cut(&self, e: &Expr, lo: f64, hi: f64, shape: &mut Shape) -> Vec<(f64, f64)> {
        let mut s = Solver::new(self.var, self.params, self.size);
        s.near = 32.0_f64.max(self.size);
        let (mut parts, mut stuck) = (Vec::new(), Vec::new());
        self.cases(&s, e, lo, hi, &mut parts, &mut stuck);
        for (p, q, e) in parts {
            if matches!(e, Expr::Num(v) if v.is_nan()) {
                shape.holes.push((p, q));
                continue;
            }
            let (list, pending) = regions(&s, &e, p, q);
            stuck.extend(pending);
            // `regions` が黙って落とす所は、値の無い区間
            let mut reached = p;
            let mut covered: Vec<(f64, f64)> = list.iter().map(|r| (r.0, r.1)).chain(stuck.iter().copied()).filter(|r| r.0 >= p && r.1 <= q).collect();
            covered.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (u, v) in covered {
                if u > reached + s.tol(u) {
                    shape.holes.push((reached, u));
                }
                reached = reached.max(v);
            }
            if q > reached + s.tol(q) {
                shape.holes.push((reached, q));
            }
            for (p, q, e) in list {
                let dom = s.domain(&e, p, q);
                for (k, g) in dom.gaps.iter().enumerate() {
                    let (u, v) = (dom.xs[k], dom.xs[k + 1]);
                    match g {
                        Sign::Undef => shape.holes.push((u, v)),
                        Sign::Pos => {
                            shape.sampled |= !continuous(&e);
                            let ends = (dom.at[k] == Sign::Pos, dom.at[k + 1] == Sign::Pos);
                            let (gap, sure) = self.gap(&s, &e, u, v, ends);
                            shape.sampled |= !sure;
                            shape.gaps.push(gap);
                        }
                        _ => stuck.push((u, v)),
                    }
                }
            }
        }
        shape.sampled |= s.sampled.get();
        stuck
    }

    /// 区間 1 つ。2 つ目は、端の近くで有界なことが、標本の極限でなく式（端でも値がある・区間演算）から言えるか（∞ の側は別に調べる）
    fn gap(&self, s: &Solver, e: &Expr, a: f64, b: f64, defined: (bool, bool)) -> (Gap, bool) {
        let (left, right) = (one_side(s, e, a, 1.0, defined.0), one_side(s, e, b, -1.0, defined.1));
        let far = |v: Option<f64>| v.is_some_and(|v| v.is_infinite());
        let known = |v: Option<f64>| v.is_some_and(f64::is_finite);
        // 端に近い所の値の範囲が、区間演算で有界か
        let near = |x: f64, to: f64| {
            let prog = s.program(e).filter(Program::supports_interval)?;
            (1..24).map(|k| x + (to - x) * 0.5_f64.powi(k)).map(|y| prog.eval_interval_dec(&[Interval::new(x.min(y), x.max(y))])).any(|r| r.bounded()).then_some(true)
        };
        let sure = [(left, defined.0, a, b), (right, defined.1, b, a)].iter().all(|&(v, d, x, to)| d || far(v) || x.abs() >= FAR || near(x, to).is_some());
        let bounded = if far(left) || far(right) {
            Some(false)
        } else if known(left) && known(right) {
            Some(true)
        } else {
            // 端で極限の無い（振動する）側は、区間演算で
            let sides = [(left, a, b), (right, b, a)];
            sides.iter().try_fold(true, |_, &(v, x, to)| if known(v) { Some(true) } else { near(x, to) })
        };
        (Gap { a, b, e: e.clone(), left, right, bounded }, sure)
    }
}

/// 展開した式 `e` の、$[a, b]$（$a < b$）の上の形。時間が足りなければ、続きを頼む誤りにする
pub(crate) fn shape(e: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Result<Shape, String> {
    let used: Vec<(&String, &num_complex::Complex64)> = params.iter().filter(|(n, _)| e.uses_var(n)).collect();
    let key = crate::timing::digest(&[&"darboux.shape", e, &var, &used, &a.to_bits(), &b.to_bits()]);
    type State = (Shape, Vec<(f64, f64)>);
    let (mut out, mut todo) = match resume::<State>(&key) {
        Resumed::Done(v) => {
            save(&key, v.clone(), true);
            return Ok(v.0);
        }
        Resumed::Paused(v) => {
            save(&key, v, false);
            return Err(BUSY.into());
        }
        Resumed::Continue(Some(v)) => v,
        Resumed::Continue(None) => (Shape { a, b, ..Default::default() }, vec![(a, b)]),
    };
    let finite = |v: f64| if v.abs() < FAR { v.abs() } else { 0.0 };
    let w = Work { var, params, size: 10.0_f64.max(2.0 * finite(a)).max(2.0 * finite(b)) };
    let whole = b - a;
    let work = job();
    while let Some((p, q)) = todo.pop() {
        for (u, v) in w.cut(e, p, q, &mut out) {
            if v - u <= NARROW * whole || !(0.5 * (u + v) > u && 0.5 * (u + v) < v) {
                out.unknown.push((u, v));
            } else if u > p || v < q {
                todo.push((u, v));
            } else {
                let mid = crate::boundary::shortest(0.6 * u + 0.4 * v, 0.4 * u + 0.6 * v);
                todo.extend([(mid, v), (u, mid)]);
            }
        }
        if !todo.is_empty() && work.out_of_time() {
            note_unfinished(&format!("関数を分けた区間 {} 個まで", out.gaps.len()));
            save(&key, (out, todo), false);
            return Err(BUSY.into());
        }
    }
    finish(&mut out, e, &w);
    save(&key, (out.clone(), Vec::<(f64, f64)>::new()), true);
    Ok(out)
}

pub(crate) const BUSY: &str = "計算の途中です（関数を、連続な区間に分けています）";

/// 並べ直して、間の点を作る
fn finish(out: &mut Shape, e: &Expr, w: &Work) {
    out.gaps.sort_by(|p, q| p.a.total_cmp(&q.a));
    for list in [&mut out.holes, &mut out.unknown] {
        list.sort_by(|p, q| p.0.total_cmp(&q.0));
        // 続いた区間は 1 つに
        let mut joined: Vec<(f64, f64)> = Vec::new();
        for &(u, v) in list.iter().filter(|r| r.0 < r.1) {
            match joined.last_mut() {
                Some(l) if u <= l.1 => l.1 = l.1.max(v),
                _ => joined.push((u, v)),
            }
        }
        *list = joined;
    }
    let s = Solver::new(w.var, w.params, w.size);
    let mut xs: Vec<f64> = out.gaps.iter().flat_map(|g| [g.a, g.b]).chain([out.a, out.b]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    out.nodes = xs
        .into_iter()
        .map(|x| {
            let v = if x.abs() < FAR { s.value(e, x).v } else { f64::NAN };
            let before = out.gaps.iter().find(|g| g.b == x).and_then(|g| g.right);
            let after = out.gaps.iter().find(|g| g.a == x).and_then(|g| g.left);
            Node { x, v: v.is_finite().then_some(v), before, after }
        })
        .collect();
}

/// 上がり・下がりの 1 区間
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Run {
    pub a: f64,
    pub b: f64,
    pub from: f64,
    pub to: f64,
}

/// 区間 1 つを、上がるだけ・下がるだけの所に分ける。分けきれない所（端の近くの限りない振動・導関数の無い関数）は 2 つ目に入れる
pub(crate) fn rises(g: &Gap, var: &str, params: &Params, size: f64) -> (Vec<Run>, Vec<(f64, f64)>) {
    let mut s = Solver::new(var, params, size);
    s.near = 32.0_f64.max(size);
    let Ok(d) = crate::diff::diff(&g.e, var) else { return (Vec::new(), vec![(g.a, g.b)]) };
    let cut = s.signs(&d, g.a, g.b);
    let last = cut.xs.len() - 1;
    let value = |k: usize| -> Option<f64> {
        if k == 0 { g.left } else if k == last { g.right } else { Some(s.value(&g.e, cut.xs[k]).v) }
    };
    let (mut runs, mut stuck) = (Vec::new(), Vec::new());
    for (k, sign) in cut.gaps.iter().enumerate() {
        let (a, b) = (cut.xs[k], cut.xs[k + 1]);
        match (sign, value(k), value(k + 1)) {
            (Sign::Pos | Sign::Neg | Sign::Zero, Some(from), Some(to)) => runs.push(Run { a, b, from, to: if *sign == Sign::Zero { from } else { to } }),
            _ => stuck.push((a, b)),
        }
    }
    if s.sampled.get() {
        return (Vec::new(), vec![(g.a, g.b)]);
    }
    (runs, stuck)
}

/// 式が、点 x で限りなく大きくなる形か（$\frac{n}{d}$ の $d$ が 0 で $n$ が 0 でない・$\ln0$）: 数の近さでなく、式の形で確かめたと言えるか
pub(crate) fn blows_up(s: &Solver, e: &Expr, x: f64) -> bool {
    let zero = |e: &Expr| s.value(e, x).v == 0.0;
    let full = |e: &Expr| {
        let v = s.value(e, x).v;
        v.is_finite() && v != 0.0
    };
    match e {
        Expr::Neg(a) => blows_up(s, a, x),
        Expr::Bin(BinOp::Div, a, b) => (zero(b) && full(a)) || (full(b) && blows_up(s, a, x)),
        Expr::Bin(BinOp::Mul, a, b) => (full(a) && blows_up(s, b, x)) || (full(b) && blows_up(s, a, x)),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let fine = |e: &Expr| s.value(e, x).v.is_finite();
            (fine(a) && blows_up(s, b, x)) || (fine(b) && blows_up(s, a, x))
        }
        Expr::Bin(BinOp::Pow, a, b) => zero(a) && s.value(b, x).v < 0.0,
        Expr::Call(Func::Ln | Func::Log10, args) => args.first().is_some_and(zero),
        _ => false,
    }
}
