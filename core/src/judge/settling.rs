//! 前の項 1 つだけで決まる漸化式 $a_{n+1}=f(a_n)$ の、行き先: 収束・有界・発散。値を追うだけでなく、$f$ の傾きの範囲（区間の計算）で示す。
//!
//! - 収束: 行き先のまわりの区間で $|f'|\le q<1$、$f$ がその区間を中へ写し、ある項がそこへ入る（縮小写像）。
//!   または、項が単調に動いて、限りを越えない（[`super::orbits`]）
//! - 初めの項へちょうど戻る: 1 個なら一定、2 個以上なら発散（有界）
//! - 発散（有界）: $p\ge2$ 個の離れた値を順に回る軌道に、$p$ 回の写しで縮んで近づく
//! - 発散（$\pm\infty$）: 初めの項から先の全部で $f'\ge1$、$f(a)>a$ なので、1 歩の幅が縮まない
//! - 有界: 項の動く範囲から少しずつ広げて、$f$ が自分の中へ写す区間を見つける（区間を細かく分けて確かめる）
//!
//! どれでもなければ None

use super::orbits::{self, X};
use super::wide::Wide;
use crate::eval::{Params, Program};
use crate::interval::{Interval, Range};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 項を追う数
const TERMS: usize = 20_000;
/// 回る値の数の上限
const ROUND: usize = 16;
/// 初めの項へちょうど戻る周期を調べる長さ
const RETURN: usize = 6;
/// 区間を広げる回数
const GROW: usize = 24;
/// 区間を分ける数
const CELLS: usize = 2_000;

/// 数列の行き先
#[derive(Debug)]
pub(crate) enum Fate {
    /// 近づく値のおよそ
    Settles(f64),
    /// 順に近づく値
    Cycles(Vec<f64>),
    /// 上か下へ限りなく
    Escapes(bool),
    /// 有界なことだけ
    Stays,
}

impl Fate {
    /// 近づく値のおよそ
    pub(crate) fn goes(&self) -> Option<f64> {
        if let Fate::Settles(v) = self { Some(*v) } else { None }
    }

    pub(crate) fn bounded(&self) -> bool {
        !matches!(self, Fate::Escapes(_))
    }

    /// 収束するか（分からなければ None）
    pub(crate) fn converges(&self) -> Option<bool> {
        match self {
            Fate::Settles(_) => Some(true),
            Fate::Cycles(_) | Fate::Escapes(_) => Some(false),
            Fate::Stays => None,
        }
    }

    /// 理由の文（`name` は見せる名前）
    pub(crate) fn why(&self, name: &str) -> String {
        let short = |v: &f64| {
            let t = format!("{:.4}", if v.abs() < 5e-5 { 0.0 } else { *v });
            t.trim_end_matches('0').trim_end_matches('.').replace('-', "−")
        };
        match self {
            Fate::Settles(v) => format!("漸化式の右辺が、行き先のまわりで差を縮めることから。{name}_n は約 {} に近づく", short(v)),
            Fate::Cycles(v) => format!("{name}_n は {} 個の値 {} を順に回る動きに近づく", v.len(), v.iter().map(short).collect::<Vec<_>>().join(", ")),
            Fate::Escapes(up) => format!("1 歩の幅が縮まないので、{name}_n は {}∞ に発散する", if *up { "" } else { "−" }),
            Fate::Stays => "漸化式の右辺が、項の動く範囲をその中へ写すことから".into(),
        }
    }
}

struct Map {
    f: Program,
    slope: Program,
}

impl Map {
    fn at(&self, x: f64) -> Option<f64> {
        let mut out = [num_complex::Complex64::default()];
        self.f.eval_batch(&[&[x]], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    }

    /// 区間での傾きの大きさの上限
    fn steepest(&self, lo: f64, hi: f64) -> Option<f64> {
        match self.slope.eval_interval(&[Interval::new(lo, hi)]) {
            Range::Known(i) => Some(i.lo.abs().max(i.hi.abs())).filter(|v| v.is_finite()),
            Range::Unknown => None,
        }
    }

    /// `cycle` の 1 つ目のまわり `room` の区間が、1 回りで中へ縮むか。どの値のまわりの区間も重ならないか
    fn shrinks(&self, cycle: &[f64], room: f64) -> bool {
        let mut wide = room;
        let mut around = Vec::new();
        for (k, c) in cycle.iter().enumerate() {
            around.push((c - wide, c + wide));
            let next = cycle[(k + 1) % cycle.len()];
            let (Some(q), Some(to)) = (self.steepest(c - wide, c + wide), self.at(*c)) else { return false };
            wide = q * wide + (to - next).abs() + 1e-14 * (1.0 + next.abs());
        }
        let apart = around.iter().enumerate().all(|(i, a)| around[..i].iter().all(|b| a.1 < b.0 || b.1 < a.0));
        apart && wide <= 0.999 * room
    }

    /// 区間 [lo, hi] の像を囲む区間（細かく分けて合わせる）
    fn image(&self, lo: f64, hi: f64) -> Option<(f64, f64)> {
        let step = (hi - lo) / CELLS as f64;
        (0..CELLS).try_fold((f64::INFINITY, f64::NEG_INFINITY), |(p, q), k| {
            let (a, b) = (lo + step * k as f64, if k + 1 == CELLS { hi } else { lo + step * (k + 1) as f64 });
            match self.f.eval_interval(&[Interval::new(a, b)]) {
                Range::Known(i) if i.lo.is_finite() && i.hi.is_finite() => Some((p.min(i.lo), q.max(i.hi))),
                _ => None,
            }
        })
    }

    /// [lo, hi] を含み、$f$ が自分の中へ写す区間があるか。像がはみ出した側へ少しずつ広げて探す
    fn trapped(&self, mut lo: f64, mut hi: f64) -> Option<(f64, f64)> {
        for _ in 0..GROW {
            let (p, q) = self.image(lo, hi)?;
            if lo <= p && q <= hi {
                return Some((lo, hi));
            }
            let more = 0.01 * (hi - lo) + 1e-9 * (1.0 + hi.abs());
            if p < lo {
                lo = p - more;
            }
            if q > hi {
                hi = q + more;
            }
        }
        None
    }
}

/// 数列 `name` の行き先
pub(crate) fn fate(name: &str, params: &Params) -> Option<Fate> {
    let (f, start) = orbits::step(name, None, params)?;
    let slope = crate::diff::diff(&f, X).ok()?;
    let map = Map { f: Program::compile_with(&f, &[X], params).ok()?, slope: Program::compile_with(&slope, &[X], params).ok()? };
    let first = orbits::value(&start, params)?;
    if let Some(v) = returns(&map, &f, &start, first, params) {
        return Some(if v.len() == 1 { Fate::Settles(first) } else { Fate::Cycles(v) });
    }
    let next = map.at(first)?;
    // 初めの項から先で f' ≥ 1
    if next != first {
        let up = next > first;
        let beyond = if up { (first, f64::INFINITY) } else { (f64::NEG_INFINITY, first) };
        if (next - first).abs() > 1e-9 * (1.0 + first.abs()) && Wide::new(&slope, X, params).and_then(|w| w.over(beyond.0, beyond.1)).is_some_and(|v| v.0 >= 1.0) {
            return Some(Fate::Escapes(up));
        }
    }
    let (mut now, mut low, mut high) = (first, first, first);
    for _ in 0..TERMS {
        now = map.at(now)?;
        (low, high) = (low.min(now), high.max(now));
    }
    let mut cycle = vec![now];
    while cycle.len() <= ROUND {
        let v = map.at(*cycle.last()?)?;
        if (v - now).abs() <= 1e-9 * (1.0 + now.abs()) {
            break;
        }
        cycle.push(v);
    }
    if cycle.len() <= ROUND {
        let gap = cycle.iter().enumerate().flat_map(|(i, a)| cycle[..i].iter().map(move |b| (a - b).abs())).fold(f64::INFINITY, f64::min);
        let size = (1.0 + now.abs()).min(gap);
        if [0.3, 0.1, 0.03, 0.01, 1e-3, 1e-4, 1e-5].iter().any(|w| map.shrinks(&cycle, w * size)) {
            return Some(if cycle.len() == 1 { Fate::Settles(now) } else { Fate::Cycles(cycle) });
        }
    }
    // 1 点に縮まない（傾きがちょうど 1 の）行き先でも、単調で限りがあれば収束する
    let mut from = start;
    for _ in 0..3 {
        if orbits::monotone(&f, &from, params) {
            return Some(Fate::Settles(now));
        }
        from = f.substitute(&|v: &str| (v == X).then(|| from.clone()));
    }
    map.trapped(low, high).map(|_| Fate::Stays)
}

/// $\forall n\ a_n>c$（$c$ は数）: 項の全部が入る区間を見つけて、その区間が $c$ の片側にあれば真（偽とは言わない）
pub(super) fn beside(f: &Formula, params: &Params) -> bool {
    let read = || {
        let Formula::Quant { exists: false, var: n, range, body } = f else { return None };
        super::recurring::first(range.as_deref())?;
        let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
        let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        let up = match rel {
            Rel::Gt | Rel::Ge => true,
            Rel::Lt | Rel::Le => false,
            Rel::Eq => return None,
        };
        let (name, index, c, up) = match (l, r) {
            (Expr::Index { name, index }, c) => (name, index, c, up),
            (c, Expr::Index { name, index }) => (name, index, c, !up),
            _ => return None,
        };
        if c.uses_var(n) || super::induction::linear(index, n).is_none_or(|(k, _)| k != 1) {
            return None;
        }
        let c = orbits::value(c, params)?;
        let (g, start) = orbits::step(name, None, params)?;
        let first = orbits::value(&start, params)?;
        let map = Map { f: Program::compile_with(&g, &[X], params).ok()?, slope: Program::compile_with(&Expr::Num(0.0), &[X], params).ok()? };
        let (mut now, mut low, mut high) = (first, first, first);
        for _ in 0..200 {
            now = map.at(now)?;
            (low, high) = (low.min(now), high.max(now));
        }
        let (lo, hi) = map.trapped(low, high)?;
        Some(if up { lo > c } else { hi < c })
    };
    read() == Some(true)
}

/// 何回か写すと初めの項へちょうど戻るなら、その 1 回りの値（$a_{n+1}=1-a_n$・$1-1/a_n$。戻ることは厳密値で確かめる）
fn returns(map: &Map, f: &Expr, start: &Expr, first: f64, params: &Params) -> Option<Vec<f64>> {
    let mut values = vec![first];
    let mut term = start.clone();
    for _ in 0..RETURN {
        term = f.substitute(&|v: &str| (v == X).then(|| term.clone()));
        let v = map.at(*values.last()?)?;
        if (v - first).abs() <= 1e-9 * (1.0 + first.abs()) {
            let gap = Expr::Bin(BinOp::Sub, Box::new(term.clone()), Box::new(start.clone()));
            return crate::belongs::is_exact_zero(&gap, params).then_some(values);
        }
        values.push(v);
    }
    None
}

/// $\exists t\ \forall n\ |a_n|\le t$ の真偽と理由
pub(super) fn bounded(f: &Formula, params: &Params) -> Option<(bool, String)> {
    let Formula::Quant { exists: true, var: t, range: None, body } = f else { return None };
    let Formula::Quant { exists: false, var: n, range, body } = &**body else { return None };
    super::recurring::first(range.as_deref())?;
    let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
    let [l, r] = exprs.as_slice() else { return None };
    let (size, cap) = match rels.as_slice() {
        [Rel::Le | Rel::Lt] => (l, r),
        [Rel::Ge | Rel::Gt] => (r, l),
        _ => return None,
    };
    if !matches!(cap, Expr::Var(v) if v == t) {
        return None;
    }
    let Expr::Call(crate::functions::Func::Abs, v) = size else { return None };
    let [Expr::Index { name, index }] = v.as_slice() else { return None };
    super::induction::linear(index, n).filter(|(c, _)| *c == 1)?;
    let fate = fate(name, params)?;
    Some((fate.bounded(), fate.why(&crate::expand::screen_name(name))))
}
