//! 閉じた形に読めない平面の集合の凸包を、縁の点を並べた細かい多角形で求める（文書 30 の DF10）。
//!
//! - 条件で書いた集合: 入らないと言える箱を区間演算で捨てて、全体が入る箱を決め、中の 1 点から出した光線ごとに、いちばん外の点を
//!   区間演算で外側から探す（だから、離れた部分を見落とさない）。光線の間は、縁のふくらみが目に見えなくなるまで半分に割る
//! - 媒介変数 1 つの曲線 $\{(f(t),g(t))\mid a\le t\le b\}$: 範囲を等分した点の凸包
//! - 箱が決まらない（限りなく伸びるかもしれない）ときは、答えを出さない

use super::body::{points, Found};
use crate::eval::Program;
use crate::interval::{Interval, Range};
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, SetE};
use crate::views::setmath::convex::Num;
use crate::views::setmath::shape::{self, Seg};

type P = [f64; 2];

/// 条件（「または」の中の「かつ」。左 − 右 の符号）
pub struct Tests(Vec<Vec<(Program, Op)>>);

impl Tests {
    pub fn new(clauses: &[Vec<Lit>]) -> Option<Tests> {
        let sliders = crate::expand::sliders();
        let one = |l: &Lit| {
            let p = Program::compile_with(&shape::difference(l)?, &["x", "y"], &sliders).ok()?;
            crate::expand::note_params(p.used_params());
            Some((p, l.op))
        };
        clauses.iter().map(|c| c.iter().map(one).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>().map(Tests)
    }

    /// 集合の条件
    pub fn of(s: &SetE) -> Option<Tests> {
        let at = Expr::Tuple(vec![Expr::Var("x".into()), Expr::Var("y".into())]);
        Tests::new(&shape::clauses(&Formula::In(at, s.clone()), &["x".into(), "y".into()])?)
    }

    /// 箱の中に入る点があるかもしれないか
    fn may(&self, b: &[Interval; 2]) -> bool {
        let one = |(p, op): &(Program, Op)| match p.eval_interval(b) {
            Range::Unknown => true,
            Range::Known(i) => match op {
                Op::Ne => true,
                Op::Eq => i.lo <= 0.0 && i.hi >= 0.0,
                _ => i.lo <= 0.0,
            },
        };
        self.0.iter().any(|c| c.iter().all(one))
    }

    /// 点での、いちばんゆるい部分の「条件からのはみ出し」（0 以下なら入る。値が無ければ ∞）
    pub fn beyond(&self, p: P) -> f64 {
        let one = |(f, op): &(Program, Op)| {
            let mut out = [0.0];
            f.eval_batch_real(&[&[p[0]], &[p[1]]], &mut out);
            match op {
                _ if out[0].is_nan() => f64::INFINITY,
                Op::Eq => out[0].abs(),
                Op::Ne => if out[0] == 0.0 { f64::INFINITY } else { 0.0 },
                _ => out[0],
            }
        };
        self.0.iter().map(|c| c.iter().map(one).fold(f64::NEG_INFINITY, f64::max)).fold(f64::INFINITY, f64::min)
    }

    fn strict(&self) -> bool {
        self.0.iter().flatten().any(|l| l.1 == Op::Lt)
    }

    /// 全部が入る正方形 ±r の r。分からなければ None。調べるのは `END` まで（次数の高い式の値があふれると何も言えないので、近いほうへ替える）
    fn reach(&self) -> Option<f64> {
        const END: [f64; 4] = [1e150, 1e70, 1e35, 1e15];
        let inside = |r: f64, end: f64| {
            let any = Interval::new(-end, end);
            let far = [Interval::new(r, end), Interval::new(-end, -r)];
            far.iter().all(|f| !self.may(&[*f, any]) && !self.may(&[any, *f]))
        };
        let end = END.into_iter().find(|e| inside(1048576.0, *e))?;
        (-10..=20).map(|k| 2f64.powi(k)).find(|r| inside(*r, end))
    }

    /// 入る点 1 つ（箱を半分ずつに割りながら真ん中を試す）。入る点が無いと言えれば `Ok(None)`
    fn some_point(&self, r: f64) -> Result<Option<P>, ()> {
        let mut boxes = std::collections::VecDeque::from([[-r, r, -r, r]]);
        for _ in 0..60_000 {
            let Some([a, b, c, d]) = boxes.pop_front() else { return Ok(None) };
            if !self.may(&[Interval::new(a, b), Interval::new(c, d)]) {
                continue;
            }
            let mid = [0.5 * (a + b), 0.5 * (c + d)];
            if self.beyond(mid) <= 0.0 {
                return Ok(Some(mid));
            }
            boxes.extend([[a, mid[0], c, mid[1]], [mid[0], b, c, mid[1]], [a, mid[0], mid[1], d], [mid[0], b, mid[1], d]]);
        }
        Err(())
    }

    /// 点 c から角 t へ出した光線の上の、いちばん遠い入る点までの長さ（無ければ None）
    fn far(&self, c: P, t: f64, most: f64) -> Option<f64> {
        let (cos, sin) = (t.cos(), t.sin());
        let on = |c: f64, k: f64, a: f64, b: f64| Interval::new(c + (k * a).min(k * b), c + (k * a).max(k * b));
        let mut stack = vec![(0.0, most)];
        for _ in 0..4000 {
            let (a, b) = stack.pop()?;
            if !self.may(&[on(c[0], cos, a, b), on(c[1], sin, a, b)]) {
                continue;
            }
            if b - a <= 1e-13 * most {
                return Some(b);
            }
            let mid = 0.5 * (a + b);
            stack.extend([(a, mid), (mid, b)]);
        }
        None
    }
}

/// 凸包の頂点だけの形
fn hull(v: &[P], open: bool, convex: Option<bool>) -> Found {
    let v: Vec<P> = fieldnum::plane::hull(v).into_iter().map(|k| v[k]).collect();
    Found { shape: points(straight(v).into_iter().map(|p| p.map(Num::of)).collect()), convex, rough: true, open }
}

/// まっすぐな辺の上に、丸めの分だけずれて並ぶ頂点を除く（辺 1 本が細切れにならないように）
fn straight(v: Vec<P>) -> Vec<P> {
    let size = v.iter().flatten().fold(0.0f64, |m, c| m.max(c.abs()));
    let on = |a: P, b: P, c: P| {
        let d = [c[0] - a[0], c[1] - a[1]];
        ((b[0] - a[0]) * d[1] - (b[1] - a[1]) * d[0]).abs() <= 1e-9 * size * d[0].hypot(d[1])
    };
    // 辺の途中から始まらないように、いちばん鋭い角から 1 周する
    let n = v.len();
    let bend = |k: usize| {
        let (a, b, c) = (v[(k + n - 1) % n], v[k], v[(k + 1) % n]);
        let (p, q) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        (p[0] * q[1] - p[1] * q[0]).atan2(p[0] * q[0] + p[1] * q[1])
    };
    let Some(first) = (0..n).max_by(|a, b| bend(*a).total_cmp(&bend(*b))) else { return v };
    let mut out: Vec<P> = Vec::new();
    for k in 0..=n {
        let p = v[(first + k) % n];
        while out.len() > 1 && on(out[out.len() - 2], out[out.len() - 1], p) {
            out.pop();
        }
        out.push(p);
    }
    out.pop();
    out
}

/// 光線の間を割るのをやめる、縁のふくらみ（全体の大きさに対して）
const FLAT: f64 = 4e-6;

const UNDECIDED: &str = "この集合の支持関数は、数値では決められません（全体が入る範囲か、中の点が見つかりません）";

/// 条件で書いた集合
pub fn region(clauses: &[Vec<Lit>]) -> Result<Option<Found>, String> {
    let tests = Tests::new(clauses).ok_or(UNDECIDED)?;
    let r = tests.reach().ok_or(UNDECIDED)?;
    let Some(mut c) = tests.some_point(r).map_err(|_| UNDECIDED)? else { return Ok(None) };
    let most = 2.0 * std::f64::consts::SQRT_2 * r;
    let to = |c: P, t: f64| tests.far(c, t, most).map(|s| [c[0] + s * t.cos(), c[1] + s * t.sin()]);
    let turn = std::f64::consts::TAU;
    let around = |c: P, n: usize| (0..n).map(|k| to(c, turn * k as f64 / n as f64)).collect::<Option<Vec<P>>>();
    // 真ん中に近い点から見直す（縁の近くからだと、向こう側がまばらになる）
    if let Some(v) = around(c, 24) {
        let mid = [0, 1].map(|k| v.iter().map(|p| p[k]).sum::<f64>() / 24.0);
        if tests.beyond(mid) <= 0.0 {
            c = mid;
        }
    }
    const FIRST: usize = 180;
    let first = around(c, FIRST).ok_or(UNDECIDED)?;
    let size = first.iter().map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).fold(0.0, f64::max);
    let mut out: Vec<P> = first.clone();
    let mut todo: Vec<(f64, P, f64, P, u32)> =
        (0..FIRST).map(|k| (turn * k as f64 / FIRST as f64, first[k], turn * (k + 1) as f64 / FIRST as f64, first[(k + 1) % FIRST], 0)).collect();
    while let Some((s, p, t, q, depth)) = todo.pop() {
        let mid = 0.5 * (s + t);
        let m = to(c, mid).ok_or(UNDECIDED)?;
        // 真ん中の点の、弦からの出っ張り
        let d = [q[0] - p[0], q[1] - p[1]];
        let long = d[0].hypot(d[1]);
        let off = if long > 0.0 { ((m[0] - p[0]) * d[1] - (m[1] - p[1]) * d[0]) / long } else { 0.0 };
        // 丸い縁は、割るほど平らになる（出っ張り ÷ 弦 が 0 に近づく）。角は割っても平らにならないので、角の点に着くまで割る
        let smooth = off <= FLAT * size && off <= 2e-3 * long;
        if depth > 0 && (smooth || long <= 1e-12 * size) || depth > 48 {
            continue;
        }
        out.push(m);
        todo.extend([(s, p, mid, m, depth + 1), (mid, m, t, q, depth + 1)]);
    }
    Ok(Some(hull(&out, tests.strict(), None)))
}

/// 媒介変数 1 つの曲線
pub fn image(point: &Expr, cond: &Formula) -> Result<Found, String> {
    const ONLY: &str = "像の形の集合の支持関数は、限りのある範囲を動く文字 1 つの曲線だけを計算できます";
    let qs = crate::logic::components(point);
    let bound = crate::bound::names(point, cond, &crate::expand::is_slider);
    let mut vars = Vec::new();
    qs.iter().for_each(|q| q.collect_vars(&mut vars));
    vars.retain(|v| bound.contains(v));
    vars.dedup();
    let ([_, _], [t]) = (qs.as_slice(), vars.as_slice()) else { return Err(ONLY.into()) };
    let on = shape::segments(&SetE::Builder { point: Expr::Var(t.clone()), cond: Box::new(cond.clone()) }).ok_or(ONLY)?;
    let sliders = crate::expand::sliders();
    let progs = qs
        .iter()
        .map(|e| {
            let p = Program::compile_with(&crate::expand::expand(e, &sliders)?, &[t], &sliders)?;
            crate::expand::note_params(p.used_params());
            Ok(p)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut all: Vec<P> = Vec::new();
    for s in &on {
        let Seg { lo: Some((lo, _)), hi: Some((hi, _)) } = s else { return Err(ONLY.into()) };
        const N: usize = 2048;
        let ts: Vec<f64> = (0..=N).map(|k| lo.v + (hi.v - lo.v) * k as f64 / N as f64).collect();
        let mut out = [vec![0.0; ts.len()], vec![0.0; ts.len()]];
        for (p, out) in progs.iter().zip(&mut out) {
            p.eval_batch_real(&[&ts], out);
        }
        all.extend(out[0].iter().zip(&out[1]).map(|(x, y)| [*x, *y]));
    }
    if all.is_empty() || all.iter().flatten().any(|v| !v.is_finite()) {
        return Err(UNDECIDED.into());
    }
    Ok(hull(&all, false, None))
}
