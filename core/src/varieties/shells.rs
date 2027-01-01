//! 複素数の曲線 $f(z,w)=0$（係数は有理数）を、球面 $\lvert z\rvert^2+\lvert w\rvert^2=\rho^2$ で切ったときの、つながった部分の数と、$\rho$ の境目。
//!
//! 曲線の上の関数 $N=\lvert z\rvert^2+\lvert w\rvert^2$ の臨界点は、$f=0$ と $\bar zf_w=\bar wf_z$ の解（特異点も入る）。$Z=\bar z$・$W=\bar w$ を
//! 別の文字と見た連立から、グレブナー基底で $N$ だけの多項式を求める。その正の根のほかでは、$N$ は臨界値を持たず、$N\le c$ の部分は
//! 有界なので、**根と根の間では、交わりの曲線の数は変わらない**。根の値は厳密、間の本数は、たどった曲線から数える（3 つの半径で同じになること）。
//! 臨界点があるか（根が、本当に共役どうしの解から来るか）は、数値で探す

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use fieldnum::links::{link_with, Point, Poly2};
use num_complex::Complex64 as C;

use super::factor::from_exact;
use super::field::Poly;
use crate::complex_rows::{Page, Told};
use crate::exact::algebraic::QRad;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{lcm, Int, Rat};
use crate::exact::poly::{self, Poly as Line};
use crate::exact::{roots, Budget};
use crate::groebner::{reduced_basis, Terms};
use crate::views::singular::numbers::{self, Cx};

const EFFORT: u64 = 4_000_000;
const LONGEST: usize = 60;
/// 覚えておく表の数
const KEPT: usize = 16;

/// 境目の半径 1 つ
#[derive(Debug, Clone)]
pub(crate) struct Level {
    /// $\rho^2$
    pub square: f64,
    /// $\rho$ の文
    pub text: String,
    /// その半径の臨界点。平面の円 1 つなら、中心が原点の円の 2 つの半径の向き
    pub circle: Option<[[f64; 4]; 2]>,
    pub points: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct Table {
    pub levels: Vec<Level>,
    /// 境目の間の本数（`levels` より 1 つ多い。0 番は、いちばん小さい境目より内側）
    pub counts: Vec<usize>,
}

/// 半径が表のどこか
pub(crate) enum Place<'a> {
    Between(usize),
    On(&'a Level, usize, usize),
}

impl Table {
    pub fn place(&self, r: f64) -> Place<'_> {
        for (k, l) in self.levels.iter().enumerate() {
            if (r * r - l.square).abs() < 1e-11 * (1.0 + l.square) {
                return Place::On(l, self.counts[k], self.counts[k + 1]);
            }
            if r * r < l.square {
                return Place::Between(self.counts[k]);
            }
        }
        Place::Between(self.counts[self.levels.len()])
    }

    /// 境目の半径での様子
    pub fn at(l: &Level, before: usize, after: usize) -> String {
        match (l.circle, before) {
            (Some(_), 0) => "円 1 つ".into(),
            (None, 0) if l.points > 0 => format!("点 {} 個", l.points),
            _ if before == after => format!("曲線が {} 点で交わる（前後とも {before} 本）", l.points),
            _ => format!("曲線が {} 点で交わり、{before} 本から {after} 本に変わる", l.points),
        }
    }

    /// 「ρ < 1 で空 ／ ρ = 1 で円 1 つ ／ ρ > 1 で 2 本」
    pub fn text(&self, rho: &str) -> String {
        let many = |n: usize| if n == 0 { "空".to_string() } else { format!("{n} 本") };
        let mut out: Vec<String> = Vec::new();
        for (k, n) in self.counts.iter().enumerate() {
            let low = k.checked_sub(1).map(|k| &self.levels[k].text);
            let high = self.levels.get(k).map(|l| &l.text);
            out.push(match (low, high) {
                (None, Some(h)) => format!("{rho} < {h} で{}{}", if *n == 0 { "" } else { " " }, many(*n)),
                (Some(l), Some(h)) => format!("{l} < {rho} < {h} で {}", many(*n)),
                (Some(l), None) => format!("{rho} > {l} で {}", many(*n)),
                (None, None) => format!("どの {rho} > 0 でも {}", many(*n)),
            });
            if let Some(l) = self.levels.get(k) {
                out.push(format!("{rho} = {} で{}", l.text, Table::at(l, *n, self.counts[k + 1])));
            }
        }
        out.join(" ／ ")
    }
}

/// N だけの式の、正の根（ρ² の値と、ρ の文）
fn levels(f: &MPoly) -> Option<Vec<(f64, String)>> {
    let n = 5;
    // 変数: z, w, Z, W, N
    let wide = |p: &Poly<Rat>, at: [usize; 2]| Poly { n, t: p.t.iter().map(|(e, c)| { let mut w = vec![0; n]; w[at[0]] = e[0]; w[at[1]] = e[1]; (w, c.clone()) }).collect_tree() };
    let f = from_exact(f);
    let (fz, fw) = (f.slope(0), f.slope(1));
    let x = |k: usize| Poly::<Rat>::var(n, k);
    let sys = [
        wide(&f, [0, 1]),
        wide(&f, [2, 3]),
        x(2).mul(&wide(&fw, [0, 1])).sub(&x(3).mul(&wide(&fz, [0, 1]))),
        x(0).mul(&wide(&fw, [2, 3])).sub(&x(1).mul(&wide(&fz, [2, 3]))),
        x(4).sub(&x(0).mul(&x(2))).sub(&x(1).mul(&x(3))),
    ];
    let terms = |p: &Poly<Rat>| -> Option<Terms<5>> {
        let l = p.t.values().fold(Int::ONE, |l, c| lcm(&l, &Int::from(c.denominator().clone())));
        p.t.iter().map(|(e, c)| {
            let mut m = [0u16; 5];
            for (k, v) in e.iter().enumerate() {
                m[k] = u16::try_from(*v).ok()?;
            }
            Some((m, c.numerator().clone() * (&l / Int::from(c.denominator().clone()))))
        }).collect()
    };
    let budget = Budget::new(EFFORT);
    let g = reduced_basis::<5>(sys.iter().map(terms).collect::<Option<_>>()?, &budget, f64::INFINITY, LONGEST)?;
    let own = g.iter().find(|p| p.iter().all(|(m, _)| m[..4].iter().all(|k| *k == 0)))?;
    let mut c = vec![Rat::ZERO; own.iter().map(|(m, _)| m[4]).max()? as usize + 1];
    own.iter().for_each(|(m, v)| c[m[4] as usize] = Rat::from(v.clone()));
    let split = poly::factor(&Line::new(c), &budget);
    if !split.complete {
        return None;
    }
    let mut out: Vec<(f64, String)> = Vec::new();
    for (p, _) in &split.factors {
        let exact = numbers::all_roots(&p.0.iter().map(|c| Cx::rational(c.clone())).collect::<Vec<_>>());
        match exact {
            Some(v) => {
                for q in v.iter().filter(|q| q.is_real() && q.sign() > 0) {
                    let text = match q.as_rational().and_then(|q| QRad::sqrt_rational(&q)) {
                        Some(r) => numbers::number(&Cx { re: r, im: QRad::rational(Rat::ZERO) }),
                        None => format!("√({})", numbers::number(q)),
                    };
                    out.push((q.approx().0, text));
                }
            }
            // N^k = q
            None if p.0[1..p.0.len() - 1].iter().all(|c| c.is_zero()) => {
                let (k, q) = (p.0.len() - 1, -p.0[0].clone() / p.0.last()?);
                if q > Rat::ZERO {
                    let face = if q.denominator().is_one() { q.to_string() } else { format!("({q})") };
                    out.push((q.to_f64().value().powf(1.0 / k as f64), format!("{face}^(1/{})", 2 * k)));
                }
            }
            None => {
                let c: Vec<f64> = p.0.iter().map(|c| c.to_f64().value()).collect();
                let value = |x: f64| c.iter().rev().fold(0.0, |s, a| s * x + a);
                for i in roots::isolate(p, &budget).ok()? {
                    let (mut lo, mut hi) = (i.lo.to_f64().value(), i.hi.to_f64().value());
                    let up = value(hi) > 0.0;
                    for _ in 0..200 {
                        let m = 0.5 * (lo + hi);
                        if (value(m) > 0.0) == up { hi = m } else { lo = m }
                    }
                    if hi > 0.0 {
                        out.push((hi, format!("{}（近似）", crate::views::singular::ports::decimal(hi.sqrt()))));
                    }
                }
            }
        }
    }
    out.sort_by(fieldnum::sorts::by_first);
    Some(out)
}

type V4 = [f64; 4];

fn solve4(mut a: [[f64; 5]; 4]) -> Option<V4> {
    for k in 0..4 {
        let p = (k..4).max_by(|x, y| a[*x][k].abs().total_cmp(&a[*y][k].abs()))?;
        a.swap(k, p);
        if a[k][k].abs() < 1e-14 {
            return None;
        }
        for i in (0..4).filter(|i| *i != k) {
            let m = a[i][k] / a[k][k];
            for j in k..5 {
                a[i][j] -= m * a[k][j];
            }
        }
    }
    Some([0, 1, 2, 3].map(|k| a[k][4] / a[k][k]))
}

struct Curve {
    f: Poly<C>,
    fz: Poly<C>,
    fw: Poly<C>,
}

impl Curve {
    fn new(f: &MPoly) -> Curve {
        let f = from_exact(f).map(&|c: &Rat| C::new(c.to_f64().value(), 0.0));
        Curve { fz: f.slope(0), fw: f.slope(1), f }
    }

    fn gap(&self, p: &V4) -> V4 {
        let (z, w) = (C::new(p[0], p[1]), C::new(p[2], p[3]));
        let (a, b) = (self.f.at(&[z, w]), z.conj() * self.fw.at(&[z, w]) - w.conj() * self.fz.at(&[z, w]));
        [a.re, a.im, b.re, b.im]
    }

    /// 臨界点を、ばらばらの始めの点から（少しだけ抑えたガウス・ニュートン法。解が曲線になっていても止まる）
    fn critical(&self, reach: f64) -> Vec<V4> {
        let mut out: Vec<V4> = Vec::new();
        for s in 0..320u32 {
            let t = f64::from(s) + 1.0;
            let mut p = [12.9898, 78.233, 37.719, 4.581].map(|k: f64| reach * ((t * k).sin() * 43758.5453).fract());
            for _ in 0..60 {
                let g = self.gap(&p);
                let mut j = [[0.0; 4]; 4];
                for k in 0..4 {
                    let h = 1e-6 * (1.0 + p[k].abs());
                    let (mut a, mut b) = (p, p);
                    a[k] += h;
                    b[k] -= h;
                    let (a, b) = (self.gap(&a), self.gap(&b));
                    (0..4).for_each(|i| j[i][k] = (a[i] - b[i]) / (2.0 * h));
                }
                let size = g.iter().map(|x| x * x).sum::<f64>();
                let mut m = [[0.0; 5]; 4];
                for r in 0..4 {
                    for c in 0..4 {
                        m[r][c] = (0..4).map(|i| j[i][r] * j[i][c]).sum::<f64>();
                    }
                    m[r][r] += 1e-10 + size.sqrt().min(1.0) * 1e-3;
                    m[r][4] = -(0..4).map(|i| j[i][r] * g[i]).sum::<f64>();
                }
                let Some(d) = solve4(m) else { break };
                (0..4).for_each(|k| p[k] += d[k]);
                if !p.iter().all(|x| x.abs() < 1e6) {
                    break;
                }
            }
            if self.gap(&p).iter().all(|x| x.abs() < 1e-8) {
                out.push(p);
            }
        }
        out
    }
}

fn dot(a: &V4, b: &V4) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 点が全部、原点を通る平面の円の上にあれば、その 2 つの半径
fn circle(v: &[V4], square: f64) -> Option<[V4; 2]> {
    let a = *v.first()?;
    let off = |p: &V4| { let k = dot(p, &a) / square; let mut q = *p; (0..4).for_each(|i| q[i] -= k * a[i]); q };
    let b = v.iter().map(off).max_by(|x, y| dot(x, x).total_cmp(&dot(y, y)))?;
    let size = dot(&b, &b).sqrt();
    if size < 1e-3 {
        return None;
    }
    let b = b.map(|x| x / size * square.sqrt());
    let flat = v.iter().all(|p| { let q = off(p); let k = dot(&q, &b) / square; (0..4).all(|i| (q[i] - k * b[i]).abs() < 1e-5) });
    flat.then_some([a, b])
}

fn distinct(v: &[V4]) -> Vec<V4> {
    let mut out: Vec<V4> = Vec::new();
    for p in v {
        if !out.iter().any(|q| (0..4).all(|k| (p[k] - q[k]).abs() < 1e-4)) {
            out.push(*p);
        }
    }
    out
}

/// 探し始める点を、向きを散らして
pub(crate) fn seeds(r: f64) -> Vec<Point> {
    (0..48u32).map(|s| {
        let t = f64::from(s) + 0.5;
        let p = [21.13, 5.77, 91.31, 47.07].map(|k: f64| ((t * k).sin() * 24634.6345).fract());
        let n = p.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
        let p = p.map(|x| x / n * r);
        [[p[0], p[1]], [p[2], p[3]]]
    }).collect()
}

fn made(f: &MPoly) -> Option<Table> {
    let all = levels(f)?;
    let curve = Curve::new(f);
    let reach = all.last().map_or(1.0, |l| l.0.sqrt()) * 1.5;
    let found = curve.critical(reach);
    let list: Vec<(usize, usize, fieldnum::links::C)> = f.t.iter().map(|(e, c)| (e[0] as usize, e[1] as usize, [c.to_f64().value(), 0.0])).collect();
    let poly = Poly2::new(&list);
    let count = |lo: f64, hi: Option<f64>| -> Option<usize> {
        let job = crate::timing::job();
        let at = |s: f64| match hi { Some(h) => lo + (h - lo) * s, None => lo.max(0.5) * (1.0 + 2.0 * s) };
        let v: Vec<usize> = [0.3, 0.5, 0.8].iter().map(|s| { let r = at(*s).sqrt(); link_with(&poly, r, &seeds(r), &|| job.out_of_time()).map(|l| l.len()) }).collect::<Option<_>>()?;
        v.iter().all(|n| *n == v[0]).then_some(v[0])
    };
    // 本当に臨界点のある値だけ
    let near = |x: f64| -> Vec<V4> { found.iter().filter(|p| (dot(p, p) - x).abs() < 1e-6 * (1.0 + x)).copied().collect() };
    let mut table = Table { levels: Vec::new(), counts: vec![count(0.0, all.first().map(|l| l.0))?] };
    for (k, (square, text)) in all.iter().enumerate() {
        let n = count(*square, all.get(k + 1).map(|l| l.0))?;
        let before = *table.counts.last()?;
        let own = distinct(&near(*square));
        // 共役どうしでない解から来た根
        if own.is_empty() && n == before {
            continue;
        }
        if own.is_empty() {
            // 数が変わるのに臨界点が見つからなければ、数えまちがい
            return None;
        }
        let ring = if own.len() > 12 { circle(&own, *square) } else { None };
        if own.len() > 12 && ring.is_none() {
            return None;
        }
        table.levels.push(Level { square: *square, text: text.clone(), circle: ring, points: own.len() });
        table.counts.push(n);
    }
    Some(table)
}

thread_local! {
    static TABLES: RefCell<Vec<(MPoly, Option<Table>)>> = const { RefCell::new(Vec::new()) };
}

/// f の表。計算が大きすぎる・数が決まらないときは None
pub(crate) fn table(f: &MPoly) -> Option<Table> {
    if f.n != 2 || f.as_constant().is_some() || f.t.keys().any(|e| e.iter().sum::<u32>() > 6) {
        return None;
    }
    let f = numbers::squarefree(f)?;
    if let Some(t) = TABLES.with(|t| t.borrow().iter().find(|x| x.0 == f).map(|x| x.1.clone())) {
        return t;
    }
    let out = made(&f);
    if crate::effort::over() {
        return out;
    }
    TABLES.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() >= KEPT {
            t.remove(0);
        }
        t.push((f, out.clone()));
    });
    out
}

/// 表の注
pub(crate) fn note(t: Option<&Table>, rho: &str) -> String {
    match t {
        Some(t) => format!("球面の半径 {rho} と本数: {}（境目の {rho} は、臨界値の方程式から厳密に求めた値。本数は、境目の間でたどった曲線から数えました）", t.text(rho)),
        None => format!("球面の半径 {rho} と本数: 本数の変わる半径は、求められませんでした"),
    }
}

/// $\lvert f\rvert=c$ だけの集合の行に、曲線 $f=c$ との違いの注を足す（文は変えない）
fn only_size(page: &Page, line: &str, vars: &[String; 2], cond: &str) -> Option<(String, Told)> {
    let v = crate::views::set_of_sets::split(crate::views::set_of_sets::bare(cond), |c| c == '=');
    let [a, b] = v[..] else { return None };
    let size = |t: &str| t.trim().strip_prefix("abs").map(str::trim).filter(|r| r.starts_with('(') && crate::views::set_of_sets::matching(r) == Some(r.len() - 1)).map(|r| r[1..r.len() - 1].to_string());
    let (f, c) = match (size(a), size(b)) {
        (Some(f), None) => (f, b),
        (None, Some(f)) => (f, a),
        _ => return None,
    };
    let read = |t: &str| page.with(t, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        Ok(crate::expand::expand(&e, page.params).ok().and_then(|e| super::pieces::fraction(&e, vars, page.params)?.poly()))
    }).ok().flatten();
    let (f, c) = (read(&f)?, read(c)?.as_constant()?);
    if f.as_constant().is_some() || !c.is_real() || c.sign() <= 0 {
        return None;
    }
    let names: Vec<String> = vars.iter().map(|n| crate::expand::screen_name(n)).collect();
    let (f, c) = (super::pieces::text(&f, &names), numbers::number(&c));
    let mut told = Told::default();
    told.note(format!("|{f}| = {c} は絶対値だけの条件（実数の等式 1 本）なので、実の次元が 3 の集合です。複素曲線 {f} = {c}（実の次元 2）は、その一部です"));
    told.uses(crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((line.to_string(), told))
}

/// 半径の文字を決めていない行 $\{(z,w)\mid f=0,\ \lvert z\rvert^2+\lvert w\rvert^2=\rho^2\}$ の答え
pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    if !line.contains("abs(") || !line.contains('ℂ') {
        return None;
    }
    let (vars, cond) = crate::views::singular::ports::complex_set(line)?;
    let vars = <[String; 2]>::try_from(vars).ok()?;
    // カンマのある括弧 (f = 0, …) も外す
    let mut inner = cond.trim();
    while inner.starts_with('(') && crate::views::set_of_sets::matching(inner) == Some(inner.len() - 1) {
        inner = inner[1..inner.len() - 1].trim();
    }
    let parts = crate::views::set_of_sets::split(inner, |c| matches!(c, ',' | '∧'));
    if let [_] = parts[..] {
        return only_size(page, line, &vars, &cond);
    }
    let [a, b] = parts[..] else { return None };
    // 半径の文字は決まっていないので、行の一部だけを開き直さずに、書いたまま読む
    let read = |t: &str| page.with("0", |_| {
        let v: Vec<&str> = crate::views::set_of_sets::split(t, |c| c == '=');
        let [a, b] = v[..] else { return Ok(None) };
        let e = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string()).and_then(|e| crate::expand::expand(&e, page.params));
        Ok(Some(crate::parser::Expr::Bin(crate::parser::BinOp::Sub, Box::new(e(a)?), Box::new(e(b)?))))
    }).ok().flatten();
    let bare = crate::views::set_of_sets::bare;
    let (a, b) = (read(bare(a))?, read(bare(b))?);
    let (f, ball) = if super::pieces::fraction(&a, &vars, page.params).is_some() { (a, b) } else { (b, a) };
    let mut free = Vec::new();
    ball.collect_vars(&mut free);
    free.retain(|v| !vars.contains(v) && !page.params.contains_key(v));
    let [rho] = &free[..] else { return None };
    let own = |v: f64| {
        let mut params = page.params.clone();
        params.insert(rho.clone(), C::new(v, 0.0));
        crate::views::singular::ports::sphere(&ball, &vars, &params).flatten()
    };
    if (own(2.0)? - 2.0).abs() > 1e-9 || (own(3.0)? - 3.0).abs() > 1e-9 {
        return None;
    }
    let p = super::pieces::rational(&super::pieces::fraction(&f, &vars, page.params)?.poly()?)?;
    let t = table(&p)?;
    let rho = crate::expand::screen_name(rho);
    let mut told = Told::default();
    told.note(format!("境目の {rho} は、臨界値の方程式から厳密に求めた値です。本数は、境目の間でたどった曲線から数えました。{rho} の値を決めると、交わりの曲線を描きます"));
    told.uses(crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((crate::complex_rows::said(t.text(&rho), String::new()), told))
}
