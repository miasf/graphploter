//! 選ぶ集合 A の形: 数直線の集合（端の式も持つ）・有限個の点・平面や空間の図形。ここは「A の中で、いちばん近い所」を答える

use crate::eval::Program;
use crate::expand::{set_def, Expander};
use crate::line_set::{self, LineSet, Span};
use crate::logic::Op;
use crate::parser::{Expr, Formula, SetE};

/// どんな数だけを選ぶか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Class {
    All,
    Rational,
    Irrational,
    Whole,
}

/// 数直線の区間（点も）と、端の式（書いた形のまま。解いて求めた端は数）
#[derive(Debug, Clone)]
pub(crate) struct Piece {
    pub span: Span,
    pub lo: Expr,
    pub hi: Expr,
}

/// 選ぶ集合
#[derive(Debug, Clone)]
pub(crate) enum Place {
    /// 数直線の集合（小さい順）
    Line { pieces: Vec<Piece>, class: Class, complete: bool },
    /// 組を書き並べた有限集合
    Points(Vec<Vec<(f64, Expr)>>),
    /// 平面・空間の図形
    Space(Region),
}

const DEPTH: usize = 16;

/// 集合から「有理数だけ」などの条件を外したもの
pub(super) fn classed(set: &SetE, depth: usize) -> Result<(SetE, Class), String> {
    let line = || SetE::Interval { lo: Expr::Num(f64::NEG_INFINITY), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
    if depth > DEPTH {
        return Err("集合の定義の入れ子が深すぎます".into());
    }
    Ok(match set {
        SetE::Numbers('ℝ') => (line(), Class::All),
        SetE::Numbers('ℚ') => (line(), Class::Rational),
        SetE::Numbers('ℤ') => (line(), Class::Whole),
        SetE::Numbers('ℕ') => (SetE::Interval { lo: Expr::Num(1.0), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true }, Class::Whole),
        SetE::Named(n) => match set_def(n) {
            Some(s) => classed(&s, depth + 1)?,
            None => return Err(format!("集合 {n} は定義されていません（{n} = [0, 1] のような行を足してください）")),
        },
        SetE::Complement(a) if **a == SetE::Numbers('ℚ') => (line(), Class::Irrational),
        SetE::Diff(a, b) if **b == SetE::Numbers('ℚ') => match classed(a, depth + 1)? {
            (a, Class::All | Class::Irrational) => (a, Class::Irrational),
            _ => return Err("選ぶ集合が空です（有理数から有理数を除きました）".into()),
        },
        SetE::Inter(a, b) => {
            let ((a, ca), (b, cb)) = (classed(a, depth + 1)?, classed(b, depth + 1)?);
            let class = match (ca, cb) {
                (Class::All, c) | (c, Class::All) => c,
                (c, d) if c == d => c,
                (Class::Irrational, _) | (_, Class::Irrational) => return Err("選ぶ集合が空です（有理数と無理数の共通部分）".into()),
                _ => Class::Whole,
            };
            (SetE::Inter(Box::new(a), Box::new(b)), class)
        }
        s => (s.clone(), Class::All),
    })
}

/// 数直線の集合を組み立てる道具（端の値 → 書いた式）
struct Ends {
    known: Vec<(f64, Expr)>,
}

impl Ends {
    fn number(&mut self, x: &mut Expander, e: &Expr) -> Result<f64, String> {
        if let Some(s) = e.infinity_sign() {
            return Ok(f64::INFINITY * s as f64);
        }
        let e = x.scalar(e)?;
        let v = x.constant_value(&e).filter(|c| c.im == 0.0).map(|c| c.re).ok_or_else(|| crate::eval::only_numbers(std::slice::from_ref(&e), x.params, || "選ぶ集合の端は、数とスライダーだけで書いてください".into()))?;
        self.known.push((v, e));
        Ok(v)
    }

    fn set(&mut self, x: &mut Expander, s: &SetE, depth: usize) -> Result<LineSet, String> {
        if depth > DEPTH {
            return Err("集合の定義の入れ子が深すぎます".into());
        }
        let whole = Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true);
        let of = |spans| LineSet::of(spans, &|_| 0.0);
        Ok(match s {
            SetE::Interval { lo, hi, lo_open, hi_open } => of(vec![Span::new(self.number(x, lo)?, self.number(x, hi)?, *lo_open, *hi_open)]),
            SetE::Finite(items) => of(items.iter().map(|e| self.number(x, e).map(Span::point)).collect::<Result<_, _>>()?),
            SetE::Empty => LineSet::empty(),
            SetE::Numbers('ℝ') => of(vec![whole]),
            SetE::Named(n) => match set_def(n) {
                Some(s) => self.set(x, &s, depth + 1)?,
                None => return Err(format!("集合 {n} は定義されていません")),
            },
            SetE::Union(a, b) => self.set(x, a, depth + 1)?.union(&self.set(x, b, depth + 1)?),
            SetE::Inter(a, b) => self.set(x, a, depth + 1)?.inter(&self.set(x, b, depth + 1)?),
            SetE::Diff(a, b) => {
                let b = self.set(x, b, depth + 1)?.complement(whole);
                self.set(x, a, depth + 1)?.inter(&b)
            }
            s => {
                // 条件で書いた集合は、条件を解く
                let var = "?x".to_string();
                let member = Formula::In(Expr::Var(var.clone()), s.clone());
                let mut clauses = crate::logic::clauses(&member, std::slice::from_ref(&var), &set_def)?;
                for l in clauses.iter_mut().flatten() {
                    (l.l, l.r) = (x.scalar(&l.l)?, x.scalar(&l.r)?);
                    for e in [&l.l, &l.r] {
                        let p = Program::compile_with(e, &[&var], x.params).map_err(|e| e.replace("?x", "x"))?;
                        crate::expand::note_params(p.used_params());
                    }
                }
                line_set::solve_all(&clauses, &var, x.params, None)
            }
        })
    }

    fn piece(&self, span: Span) -> Piece {
        let find = |v: f64| self.known.iter().find(|k| k.0 == v).map_or(Expr::Num(v), |k| k.1.clone());
        Piece { lo: find(span.lo), hi: find(span.hi), span }
    }
}

/// 集合 `set` の形
pub(super) fn place(x: &mut Expander, set: &SetE) -> Result<Place, String> {
    let dims = crate::logic::arity(set, &set_def)?;
    if dims == 1 {
        let (plain, class) = classed(set, 0)?;
        let mut ends = Ends { known: Vec::new() };
        let found = ends.set(x, &plain, 0)?;
        let pieces: Vec<Piece> = found.spans.iter().map(|s| ends.piece(*s)).collect();
        if pieces.is_empty() {
            return Err(if found.complete { "選ぶ集合が空です".into() } else { "選ぶ集合の要素を見つけられません（数値では、空かどうかを決められません）".into() });
        }
        return Ok(Place::Line { pieces, class, complete: found.complete });
    }
    if dims > 3 {
        return Err(format!("{dims} 次元の集合の上の最大・最小は、1 次の不等式か長さで囲まれた集合の上の、1 次式だけ計算できます"));
    }
    let mut listed = set.clone();
    for _ in 0..DEPTH {
        match &listed {
            SetE::Named(n) => match set_def(n) {
                Some(s) => listed = s,
                None => break,
            },
            _ => break,
        }
    }
    if let SetE::Finite(items) = &listed {
        let mut out = Vec::new();
        for i in items {
            let Expr::Tuple(cs) = x.scalar(i)? else { return Err("選ぶ集合の点を、組 (a, b) で書いてください".into()) };
            let p = cs
                .into_iter()
                .map(|c| match x.constant_value(&c).filter(|v| v.im == 0.0) {
                    Some(v) => Ok((v.re, c)),
                    None => Err(crate::eval::only_numbers(&[c], x.params, || "選ぶ集合の点は、数とスライダーだけで書いてください".into())),
                })
                .collect::<Result<Vec<_>, _>>()?;
            out.push(p);
        }
        return if out.is_empty() { Err("選ぶ集合が空です".into()) } else { Ok(Place::Points(out)) };
    }
    Region::new(x, set, dims).map(Place::Space)
}

impl Place {
    /// 有限個の点なら、その数
    pub fn finite(&self) -> bool {
        match self {
            Place::Line { pieces, .. } => pieces.iter().all(|p| p.span.is_point()),
            Place::Points(_) => true,
            Place::Space(_) => false,
        }
    }

    /// 点の成分の数
    pub fn dims(&self) -> usize {
        match self {
            Place::Line { .. } => 1,
            Place::Points(p) => p[0].len(),
            Place::Space(r) => r.dims,
        }
    }

    /// 数直線の集合の、いちばん左と右
    pub fn hull(&self) -> Option<(f64, f64)> {
        match self {
            Place::Line { pieces, .. } => Some((pieces.first()?.span.lo, pieces.last()?.span.hi)),
            _ => None,
        }
    }

    /// 点 `p` にいちばん近い、集合の点（開いた端・無限の端は少し内側）。平面・空間では、見つけられなければ None
    pub fn nearest(&self, p: &[f64]) -> Option<Vec<f64>> {
        match self {
            Place::Line { pieces, class, .. } => {
                let v = p[0];
                if *class == Class::Whole {
                    let r = v.round();
                    return (0..100_000).flat_map(|d| [r - d as f64, r + d as f64]).find(|k| pieces.iter().any(|q| q.span.contains(*k))).map(|k| vec![k]);
                }
                if pieces.iter().any(|q| q.span.contains(v)) {
                    return Some(vec![v]);
                }
                let gap = |s: &Span| if v < s.lo { s.lo - v } else if v > s.hi { v - s.hi } else { 0.0 };
                let s = pieces.iter().map(|q| &q.span).min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
                let wide = if (s.hi - s.lo).is_finite() { s.hi - s.lo } else { 1.0 };
                Some(vec![if v <= s.lo { if s.lo_open { s.lo + 1e-3 * wide } else { s.lo } } else if s.hi_open { s.hi - 1e-3 * wide } else { s.hi }])
            }
            Place::Points(items) => items.iter().map(|q| q.iter().map(|c| c.0).collect::<Vec<_>>()).min_by(|a, b| dist(a, p).total_cmp(&dist(b, p))),
            Place::Space(r) => r.nearest(p),
        }
    }
}

pub(super) fn dist(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt()
}

thread_local! {
    /// 図形（条件の式とスライダーの値）ごとの、中の点の見本
    #[allow(clippy::type_complexity)]
    static SAMPLES: std::cell::RefCell<Vec<(String, Vec<Vec<f64>>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 不等式・等式で書いた平面・空間の図形（「かつ」のかたまりの並び。原子は $g < 0$・$g \le 0$・$g = 0$・$g \ne 0$）
#[derive(Debug, Clone)]
pub(crate) struct Region {
    pub dims: usize,
    clauses: Vec<Vec<(Op, Program)>>,
    /// 中の点の見本（いつも同じ）
    pub samples: Vec<Vec<f64>>,
}

/// 平面・空間の図形 `set` を囲む箱（標本から山登りで決める）。空の図形・曲線や曲面なら誤り。限りの無い向きは 1e5 を超える数になる
pub(crate) fn box_of(x: &mut Expander, set: &SetE) -> Result<Vec<[f64; 2]>, String> {
    let Place::Space(r) = place(x, set)? else { return Err("平面か空間の範囲にしてください".into()) };
    if r.thin() {
        return Err("曲線・曲面の範囲は、媒介変数で書いてください".into());
    }
    if r.samples.is_empty() {
        return Err("範囲の中の点が見つかりません".into());
    }
    // 標本から軸の向き・斜めの向きへ遠くまで行っても中なら、限りが無い
    const FAR: f64 = 1e5;
    let away = |p: &[f64], k: usize| -> Vec<f64> { p.iter().enumerate().map(|(d, v)| v + 2.0 * FAR * [0.0, 1.0, -1.0][k / 3usize.pow(d as u32) % 3]).collect() };
    let directions = 3usize.pow(r.dims as u32);
    if r.samples.iter().any(|p| (1..directions).any(|k| r.contains(&away(p, k)))) || !r.sample(2.0 * FAR).is_empty() {
        return Err("範囲に限りがないので、囲む長方形を決められません".into());
    }
    Ok((0..r.dims)
        .map(|d| {
            let far = |sign: f64| {
                let p = super::reach::climb(&r, &|p: &[f64]| if p[d].abs() > FAR { f64::NEG_INFINITY } else { sign * p[d] });
                r.samples.iter().map(|q| sign * q[d]).fold(sign * p[d], f64::max) * sign
            };
            [far(-1.0), far(1.0)]
        })
        .collect())
}

impl Region {
    fn new(x: &mut Expander, set: &SetE, dims: usize) -> Result<Region, String> {
        let vars: Vec<String> = ["?x", "?y", "?z"][..dims].iter().map(|v| v.to_string()).collect();
        let point = Expr::Tuple(vars.iter().cloned().map(Expr::Var).collect());
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let mut clauses = Vec::new();
        let mut gs: Vec<(usize, Op, Expr)> = Vec::new();
        for c in crate::logic::clauses(&Formula::In(point, set.clone()), &vars, &set_def)? {
            let mut out = Vec::new();
            for l in c {
                let g = crate::diff::sub(x.scalar(&l.l)?, x.scalar(&l.r)?);
                let p = Program::compile_with(&g, &names, x.params).map_err(|e| e.replace('?', ""))?;
                crate::expand::note_params(p.used_params());
                gs.push((clauses.len(), l.op, g));
                out.push((l.op, p));
            }
            clauses.push(out);
        }
        let mut r = Region { dims, clauses, samples: Vec::new() };
        // つかんで動かしている間、同じ図形の見本を取り直さない
        let key = crate::timing::digest(&[&dims, &gs, x.params]);
        if let Some(s) = SAMPLES.with(|k| k.borrow().iter().find(|k| k.0 == key).map(|k| k.1.clone())) {
            r.samples = s;
            return Ok(r);
        }
        for size in [10.0, 1.0, 100.0, 1000.0] {
            r.samples = r.sample(size);
            if !r.samples.is_empty() {
                SAMPLES.with(|k| {
                    let mut k = k.borrow_mut();
                    if k.len() >= 8 {
                        k.remove(0);
                    }
                    k.push((key, r.samples.clone()));
                });
                return Ok(r);
            }
        }
        Err("選ぶ集合の点を見つけられません（数値では、空かどうかを決められません）".into())
    }

    fn eval(&self, g: &Program, p: &[f64]) -> f64 {
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let mut out = [f64::NAN];
        g.eval_batch_real(&cols, &mut out);
        out[0]
    }

    /// 等式だけは、丸めの分の許しを入れて見る
    fn holds(&self, clause: &[(Op, Program)], p: &[f64]) -> bool {
        let size = p.iter().fold(1.0f64, |m, v| m.max(v.abs()));
        clause.iter().all(|(op, g)| {
            let v = self.eval(g, p);
            match op {
                Op::Lt => v < 0.0,
                Op::Le => v <= 1e-12 * size,
                Op::Eq => v.abs() <= 1e-9 * size * size,
                Op::Ne => v != 0.0,
            }
        })
    }

    pub fn contains(&self, p: &[f64]) -> bool {
        self.clauses.iter().any(|c| self.holds(c, p))
    }

    /// 曲線・曲面（どのかたまりにも等式がある）か
    pub fn thin(&self) -> bool {
        self.clauses.iter().all(|c| c.iter().any(|l| l.0 == Op::Eq))
    }

    fn sample(&self, size: f64) -> Vec<Vec<f64>> {
        let n: usize = if self.dims == 2 { 40 } else { 12 };
        let mut out: Vec<Vec<f64>> = Vec::new();
        for c in &self.clauses {
            let eqs: Vec<(&Program, f64)> = c.iter().filter(|l| l.0 == Op::Eq).map(|l| (&l.1, 0.0)).collect();
            for k in 0..n.pow(self.dims as u32) {
                // 格子の中心を少しずらす（原点・軸の上の特別な所だけを見ないように）
                let p: Vec<f64> = (0..self.dims).map(|d| size * (2.0 * ((k / n.pow(d as u32) % n) as f64 + 0.5 + 0.03 * d as f64) / n as f64 - 1.0)).collect();
                let p = if eqs.is_empty() { p } else { self.solve(&eqs, p) };
                if p.iter().all(|v| v.is_finite()) && self.holds(c, &p) {
                    out.push(p);
                }
            }
        }
        out
    }

    /// 近くの、図形の上の点（曲線・曲面の上に戻す。いちばん近い点とは限らない）
    pub fn restore(&self, p: &[f64]) -> Option<Vec<f64>> {
        self.clauses.iter().find_map(|c| {
            let eqs: Vec<(&Program, f64)> = c.iter().filter(|l| l.0 == Op::Eq).map(|l| (&l.1, 0.0)).collect();
            let q = self.solve(&eqs, p.to_vec());
            (q.iter().all(|v| v.is_finite()) && self.holds(c, &q)).then_some(q)
        })
    }

    /// 等式 $g_i(p) = t_i$ の全部を満たす、近くの点（最小の動きのニュートン法）
    fn solve(&self, eqs: &[(&Program, f64)], mut p: Vec<f64>) -> Vec<f64> {
        for _ in 0..60 {
            let r: Vec<f64> = eqs.iter().map(|(g, t)| self.eval(g, &p) - t).collect();
            if r.iter().all(|v| *v == 0.0) {
                break;
            }
            let rows: Vec<Vec<f64>> = eqs.iter().map(|(g, _)| self.slope(g, &p)).collect();
            let Some(step) = least(&rows, &r) else { break };
            let size = step.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            for (v, s) in p.iter_mut().zip(&step) {
                *v -= s;
            }
            if !size.is_finite() || size <= 1e-16 * p.iter().fold(1.0f64, |m, v| m.max(v.abs())) {
                break;
            }
        }
        p
    }

    fn slope(&self, g: &Program, p: &[f64]) -> Vec<f64> {
        (0..p.len())
            .map(|d| {
                let h = 1e-6 * p[d].abs().max(1.0);
                let at = |s: f64| {
                    let mut q = p.to_vec();
                    q[d] += s;
                    self.eval(g, &q)
                };
                (at(h) - at(-h)) / (2.0 * h)
            })
            .collect()
    }

    /// 目当ての点 `t` にいちばん近い点
    pub fn nearest(&self, t: &[f64]) -> Option<Vec<f64>> {
        if self.contains(t) && !self.thin() {
            return Some(t.to_vec());
        }
        let mut seeds: Vec<&Vec<f64>> = self.samples.iter().collect();
        seeds.sort_by(|a, b| dist(a, t).total_cmp(&dist(b, t)));
        let mut best: Option<Vec<f64>> = None;
        let mut take = |p: Vec<f64>| {
            if best.as_ref().is_none_or(|b| dist(&p, t) < dist(b, t)) {
                best = Some(p);
            }
        };
        for c in &self.clauses {
            for seed in std::iter::once(t.to_vec()).chain(seeds.iter().take(3).map(|s| s.to_vec())) {
                if let Some(p) = self.closest(c, t, seed) {
                    take(p);
                }
            }
        }
        if let Some(s) = seeds.first() {
            take(s.to_vec());
        }
        // 見分けられない丸めの分は、切りのよい数にする（(1, 1e-17) を (1, 0) に）
        best.map(|p| {
            let q: Vec<f64> = p.iter().map(|v| (v * 1e12).round() / 1e12).collect();
            if self.contains(&q) && self.clauses.iter().any(|c| self.holds(c, &q) && c.iter().all(|(op, g)| *op != Op::Eq || self.eval(g, &q).abs() <= 1e-15)) { q } else { p }
        })
    }

    /// かたまり 1 つの中で、`t` にいちばん近い点（`p` から始める）。満たさない不等式は、境目の上の等式として足す
    fn closest(&self, c: &[(Op, Program)], t: &[f64], mut p: Vec<f64>) -> Option<Vec<f64>> {
        let mut active: Vec<usize> = (0..c.len()).filter(|&k| c[k].0 == Op::Eq).collect();
        for _ in 0..=c.len() {
            // < の境目は入らないので、少し内側
            let eqs: Vec<(&Program, f64)> = active.iter().map(|&k| (&c[k].1, if c[k].0 == Op::Lt { -1e-9 } else { 0.0 })).collect();
            if eqs.is_empty() {
                p = t.to_vec();
            } else {
                p = self.solve(&eqs, p);
                for _ in 0..200 {
                    let rows: Vec<Vec<f64>> = eqs.iter().map(|(g, _)| self.slope(g, &p)).collect();
                    // t への向きから、g の変わる向きを除く
                    let to: Vec<f64> = t.iter().zip(&p).map(|(a, b)| a - b).collect();
                    let along: Vec<f64> = rows.iter().map(|r| r.iter().zip(&to).map(|(a, b)| a * b).sum()).collect();
                    let Some(off) = least(&rows, &along) else { break };
                    let step: Vec<f64> = to.iter().zip(&off).map(|(a, b)| a - b).collect();
                    if dist(&step, &vec![0.0; step.len()]) <= 1e-14 * dist(t, &vec![0.0; t.len()]).max(1.0) {
                        break;
                    }
                    // 近づかなくなるまで、歩みを半分にする
                    let now = dist(&p, t);
                    let next = (0..30).map(|h| 0.5f64.powi(h)).find_map(|s| {
                        let q = self.solve(&eqs, p.iter().zip(&step).map(|(a, b)| a + s * b).collect());
                        (q.iter().all(|v| v.is_finite()) && dist(&q, t) < now).then_some(q)
                    });
                    match next {
                        Some(q) => p = q,
                        None => break,
                    }
                }
            }
            if p.iter().all(|v| v.is_finite()) && self.holds(c, &p) {
                return Some(p);
            }
            let broken = (0..c.len()).filter(|k| !active.contains(k)).find(|&k| !self.holds(&c[k..=k], &p))?;
            active.push(broken);
        }
        None
    }
}

/// 最小の大きさの $s$ で、$J s = r$（行が平行でも止まらないように、ごく小さい数を足す）
fn least(rows: &[Vec<f64>], r: &[f64]) -> Option<Vec<f64>> {
    let m = rows.len();
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let trace: f64 = rows.iter().map(|a| dot(a, a)).sum();
    if !(trace > 0.0 && trace.is_finite()) {
        return None;
    }
    let mut a: Vec<Vec<f64>> = (0..m)
        .map(|i| {
            let mut row: Vec<f64> = (0..m).map(|j| dot(&rows[i], &rows[j]) + if i == j { 1e-15 * trace } else { 0.0 }).collect();
            row.push(r[i]);
            row
        })
        .collect();
    for c in 0..m {
        let p = (c..m).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        a.swap(c, p);
        if a[c][c] == 0.0 {
            return None;
        }
        for i in 0..m {
            if i != c {
                let f = a[i][c] / a[c][c];
                for j in c..=m {
                    a[i][j] -= f * a[c][j];
                }
            }
        }
    }
    let k: Vec<f64> = (0..m).map(|i| a[i][m] / a[i][i]).collect();
    Some((0..rows[0].len()).map(|d| (0..m).map(|i| k[i] * rows[i][d]).sum()).collect())
}
