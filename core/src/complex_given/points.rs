//! 条件を満たす点を入れて、結論の反例（と、成り立つ点）を探す。
//!
//! 先に、覚えやすい点（$1,i,-1,e^{2\pi i/3},\dots$）の組を全部入れる。条件を満たす組が無ければ、そこから始めて条件の等式をニュートン法で解く。
//! 主値・平方根は切れ目の上で丸めに弱いので、点を少し動かしても成り立たないときだけ反例にする

use num_complex::Complex64 as C;

use super::{Ask, Atom, Kind, Sign};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 入れる組の数の上限
const MOST: usize = 60_000;
/// 条件の等式の許す差
const NEAR: f64 = 1e-9;

pub(super) struct Seen {
    /// 結論が成り立たない点
    pub broken: Option<String>,
    /// 結論が成り立つ点
    pub kept: Option<String>,
}

fn nice() -> Vec<(&'static str, C)> {
    let h = 3f64.sqrt() / 2.0;
    let q = 0.5f64.sqrt();
    let turn = |k: f64, n: f64| C::from_polar(1.0, std::f64::consts::TAU * k / n);
    vec![
        ("1", C::new(1.0, 0.0)),
        ("i", C::new(0.0, 1.0)),
        ("−1", C::new(-1.0, 0.0)),
        ("2", C::new(2.0, 0.0)),
        ("1+i", C::new(1.0, 1.0)),
        ("e^{2πi/3}", C::new(-0.5, h)),
        ("−i", C::new(0.0, -1.0)),
        ("1/2", C::new(0.5, 0.0)),
        ("2i", C::new(0.0, 2.0)),
        ("i/2", C::new(0.0, 0.5)),
        ("1+2i", C::new(1.0, 2.0)),
        ("−1+i", C::new(-1.0, 1.0)),
        ("1−i", C::new(1.0, -1.0)),
        ("e^{πi/3}", C::new(0.5, h)),
        ("e^{πi/4}", C::new(q, q)),
        ("e^{4πi/3}", C::new(-0.5, -h)),
        ("3/5+4i/5", C::new(0.6, 0.8)),
        ("(1+i)/2", C::new(0.5, 0.5)),
        ("3", C::new(3.0, 0.0)),
        ("3i", C::new(0.0, 3.0)),
        ("−2", C::new(-2.0, 0.0)),
        ("−1−i", C::new(-1.0, -1.0)),
        ("2+i", C::new(2.0, 1.0)),
        ("−1/2+i/3", C::new(-0.5, 1.0 / 3.0)),
        ("e^{2πi/5}", turn(1.0, 5.0)),
        ("e^{3πi/4}", C::new(-q, q)),
        ("0", C::new(0.0, 0.0)),
        ("4", C::new(4.0, 0.0)),
        // 指数・三角関数の周期と、大きさが 1 を超える所
        ("πi", C::new(0.0, std::f64::consts::PI)),
        ("2πi", C::new(0.0, std::f64::consts::TAU)),
    ]
}

fn plain() -> Vec<(&'static str, C)> {
    [("1", 1.0), ("2", 2.0), ("1/2", 0.5), ("3", 3.0), ("−1", -1.0), ("−2", -2.0), ("0", 0.0), ("0.7", 0.7), ("2.3", 2.3), ("4", 4.0), ("−1/3", -1.0 / 3.0)].iter().map(|(n, v)| (*n, C::new(*v, 0.0))).collect()
}

fn pool(kind: Kind) -> Vec<(&'static str, C)> {
    match kind {
        Kind::Complex => nice(),
        // 実数とも読める文字の反例は、実数で
        Kind::Either | Kind::Real => plain(),
        Kind::Positive => plain().into_iter().filter(|p| p.1.re > 0.0).collect(),
        Kind::Integer => [("2", 2.0), ("1", 1.0), ("−1", -1.0), ("3", 3.0), ("0", 0.0)].iter().map(|(n, v)| (*n, C::new(*v, 0.0))).collect(),
        Kind::Whole => [("2", 2.0), ("3", 3.0), ("1", 1.0), ("4", 4.0), ("5", 5.0)].iter().map(|(n, v)| (*n, C::new(*v, 0.0))).collect(),
    }
}

/// 数の番号の文字（式に直に入れる）のほかの文字を、実部と虚部の変数にした計算
struct Machine {
    l: Program,
    r: Program,
    sign: Sign,
}

impl Machine {
    fn new(a: &Atom, put: &dyn Fn(&str) -> Option<Expr>, vars: &[&str], params: &Params) -> Option<Machine> {
        let side = |e: &Expr| {
            let e = crate::expand::expand(&e.substitute(put), params).ok()?;
            Program::compile_with(&e, vars, params).ok()
        };
        Some(Machine { l: side(&a.l)?, r: side(&a.r)?, sign: a.sign })
    }

    fn sides(&self, at: &[Vec<f64>], n: usize) -> (Vec<C>, Vec<C>) {
        let inputs: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
        let zero = C::new(0.0, 0.0);
        let (mut l, mut r) = (vec![zero; n], vec![zero; n]);
        self.l.eval_batch(&inputs, &mut l);
        self.r.eval_batch(&inputs, &mut r);
        (l, r)
    }
}

/// 条件として成り立つか
fn holds(sign: Sign, l: C, r: C) -> bool {
    let gap = (l - r).norm();
    let size = 1.0 + l.norm() + r.norm();
    let real = l.im.abs() <= NEAR * size && r.im.abs() <= NEAR * size;
    match sign {
        Sign::Eq => gap <= NEAR * size,
        Sign::Ne => gap > 1e-6 * size,
        Sign::Lt => real && l.re < r.re - NEAR,
        Sign::Le => real && l.re <= r.re + 1e-12,
        Sign::Gt => real && l.re > r.re + NEAR,
        Sign::Ge => real && l.re >= r.re - 1e-12,
    }
}

/// 結論として崩れているか（値が決まらない点は None）
fn breaks(sign: Sign, l: C, r: C) -> Option<bool> {
    if ![l.re, l.im, r.re, r.im].iter().all(|v| v.is_finite()) {
        return None;
    }
    let gap = (l - r).norm();
    let size = 1.0 + l.norm() + r.norm();
    let far = 1e-6 * size;
    if matches!(sign, Sign::Eq) {
        return if gap > far { Some(true) } else if gap <= NEAR * size { Some(false) } else { None };
    }
    if matches!(sign, Sign::Ne) {
        return if gap > far { Some(false) } else if gap <= 1e-13 * size { Some(true) } else { None };
    }
    if l.im.abs() > NEAR * size || r.im.abs() > NEAR * size {
        return None;
    }
    let (l, r) = if matches!(sign, Sign::Gt | Sign::Ge) { (r.re, l.re) } else { (l.re, r.re) };
    // l < r・l ≤ r
    if l > r + far {
        Some(true)
    } else if l < r - far {
        Some(false)
    } else if matches!(sign, Sign::Lt | Sign::Gt) && (l - r).abs() <= 1e-13 * size {
        Some(true)
    } else if matches!(sign, Sign::Le | Sign::Ge) && l <= r + 1e-12 * size {
        Some(false)
    } else {
        None
    }
}

/// 分母の全部
fn under(e: &Expr, out: &mut Vec<Expr>) {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Bin(BinOp::Div, _, b) if !matches!(**b, Expr::Num(_)) => found.borrow_mut().push((**b).clone()),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Neg(_)) && !matches!(**a, Expr::Const(_)) => found.borrow_mut().push((**a).clone()),
            _ => {}
        }
        None
    });
    for d in found.into_inner() {
        if !out.contains(&d) {
            out.push(d);
        }
    }
}

/// 枝の選び方のある関数を使うか
fn branched(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(
            hit.get()
                || match x {
                    Expr::Call(Func::Arg | Func::Ln | Func::Sqrt | Func::Atan | Func::Asin | Func::Acos, _) => true,
                    Expr::Bin(BinOp::Pow, a, k) => !matches!(&**k, Expr::Num(v) if v.fract() == 0.0) && !matches!(**a, Expr::Const(Constant::E)),
                    _ => false,
                },
        );
        None
    });
    hit.get()
}

fn shown(name: &str, v: C) -> String {
    let n = |x: f64| crate::critical::num_text((x * 1e4).round() / 1e4);
    let text = match (v.re.abs() < 5e-5, v.im.abs() < 5e-5) {
        (_, true) => n(v.re),
        (true, _) => format!("{}i", n(v.im)),
        _ => format!("{} {} {}i", n(v.re), if v.im < 0.0 { "−" } else { "+" }, n(v.im.abs())),
    };
    format!("{} ≈ {text}", crate::expand::screen_name(name))
}

/// 条件を満たす点が 1 つも見つからなければ None
pub(super) fn search(ask: &Ask) -> Option<Seen> {
    let counts = |k: Kind| matches!(k, Kind::Whole | Kind::Integer);
    let wholes: Vec<&str> = ask.of(counts);
    let others: Vec<(&str, Kind)> = ask.letters.iter().filter(|l| !counts(l.kind)).map(|l| (l.name.as_str(), l.kind)).collect();
    let narrow = ask.claim.iter().chain(&ask.given).any(|a| branched(&a.l) || branched(&a.r));
    let re: Vec<String> = (0..others.len()).map(|k| format!("#re{k}")).collect();
    let im: Vec<String> = (0..others.len()).map(|k| format!("#im{k}")).collect();
    let vars: Vec<&str> = re.iter().chain(&im).map(String::as_str).collect();
    let mut seen = Seen { broken: None, kept: None };
    let mut met = false;
    // 番号の文字の値の組
    let count = 5usize.pow(wholes.len().min(2) as u32);
    for w in 0..if wholes.len() > 2 { 0 } else { count } {
        let numbers: Vec<Vec<(&str, C)>> = wholes.iter().map(|n| pool(ask.kind(n).unwrap_or(Kind::Whole))).collect();
        let picks: Vec<(&str, &(&str, C))> = wholes.iter().enumerate().map(|(j, n)| (*n, &numbers[j][w / 5usize.pow(j as u32) % 5])).collect();
        let put = |n: &str| -> Option<Expr> {
            if let Some((_, p)) = picks.iter().find(|p| p.0 == n) {
                return Some(Expr::Num(p.1.re));
            }
            let k = others.iter().position(|o| o.0 == n)?;
            let re = Expr::Var(re[k].clone());
            Some(if others[k].1 == Kind::Complex { crate::diff::add(re, crate::diff::mul(Expr::Const(Constant::I), Expr::Var(im[k].clone()))) } else { re })
        };
        let build = |v: &[Atom]| v.iter().map(|a| Machine::new(a, &put, &vars, ask.params)).collect::<Option<Vec<_>>>();
        let (Some(given), Some(claim)) = (build(&ask.given), build(&ask.claim)) else { continue };
        // 分母が 0 の点は、丸めで値があるように見える
        let mut below = Vec::new();
        ask.claim.iter().for_each(|a| {
            under(&a.l, &mut below);
            under(&a.r, &mut below);
        });
        let below: Vec<Atom> = below.into_iter().map(|d| Atom { l: d, sign: Sign::Ne, r: Expr::Num(0.0) }).collect();
        let Some(below) = build(&below) else { continue };
        let pools: Vec<Vec<(&str, C)>> = others.iter().map(|o| pool(o.1)).collect();
        let total = pools.iter().map(Vec::len).product::<usize>().min(MOST);
        // 組 k の、文字ごとの選び方。始めの方の点どうしの組から
        let mut order: Vec<Vec<usize>> = (0..total)
            .map(|k| {
                let mut k = k;
                pools.iter().map(|p| { let j = k % p.len(); k /= p.len(); j }).collect()
            })
            .collect();
        order.sort_by_key(|p| p.iter().sum::<usize>());
        let columns = |points: &[Vec<C>]| -> Vec<Vec<f64>> { (0..others.len()).map(|j| points.iter().map(|p| p[j].re).collect()).chain((0..others.len()).map(|j| points.iter().map(|p| p[j].im).collect())).collect() };
        let verdicts = |points: &[Vec<C>]| -> Vec<Option<bool>> {
            let at = columns(points);
            let n = points.len();
            let mut fine = vec![true; n];
            for g in &given {
                let (l, r) = g.sides(&at, n);
                fine.iter_mut().zip(l.iter().zip(&r)).for_each(|(f, (l, r))| *f = *f && holds(g.sign, *l, *r));
            }
            let mut out: Vec<Option<bool>> = fine.iter().map(|f| f.then_some(false)).collect();
            for d in &below {
                let (l, _) = d.sides(&at, n);
                out.iter_mut().zip(&l).for_each(|(o, l)| *o = o.filter(|_| l.norm() > 1e-9));
            }
            for c in &claim {
                let (l, r) = c.sides(&at, n);
                for (o, (l, r)) in out.iter_mut().zip(l.iter().zip(&r)) {
                    *o = o.and_then(|b| breaks(c.sign, *l, *r).map(|x| b || x));
                }
            }
            out
        };
        let told = |p: &[usize]| {
            let mut at: Vec<String> = picks.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), v.0)).collect();
            at.extend(p.iter().enumerate().map(|(j, k)| format!("{} = {}", crate::expand::screen_name(others[j].0), pools[j][*k].0)));
            at.join("、")
        };
        let values: Vec<Vec<C>> = order.iter().map(|p| p.iter().enumerate().map(|(j, k)| pools[j][*k].1).collect()).collect();
        for (p, v) in order.iter().zip(verdicts(&values)) {
            match v {
                Some(true) if seen.broken.is_none() => {
                    // 切れ目の上の丸めでないか
                    let sure = !narrow || {
                        let at: Vec<C> = p.iter().enumerate().map(|(j, k)| pools[j][*k].1).collect();
                        let moved: Vec<Vec<C>> = [(1e-7, 1e-7), (-1e-7, 1e-7), (1e-7, -1e-7), (-1e-7, -1e-7)].iter().map(|(a, b)| at.iter().zip(&others).map(|(v, o)| v + C::new(*a, if o.1 == Kind::Complex { *b } else { 0.0 })).collect()).collect();
                        let exact = ask.given.iter().any(|g| g.sign == Sign::Eq);
                        exact && at.iter().all(|v| v.im.abs() > 1e-9) || !exact && verdicts(&moved).iter().filter(|v| **v == Some(true)).count() >= 2
                    };
                    if sure {
                        seen.broken = Some(told(p));
                    }
                }
                Some(false) if seen.kept.is_none() => seen.kept = Some(told(p)),
                _ => {}
            }
            met = met || v.is_some();
        }
        // 条件の等式を解いた点
        if seen.broken.is_none() && !others.is_empty() {
            for start in values.iter().step_by((values.len() / 16).max(1)).take(16) {
                let Some(at) = solved(&given, start, &others, &columns) else { continue };
                if let Some(v) = verdicts(std::slice::from_ref(&at))[0] {
                    // 重なった解 x³ = y³ のそばは、条件の残りが小さくても 1e−4 ほどずれる。結論の小さなずれは反例にしない
                    if v && !claim.iter().any(|c| { let (l, r) = c.sides(&columns(std::slice::from_ref(&at)), 1); c.sign != Sign::Eq || (l[0] - r[0]).norm() > 0.02 }) {
                        continue;
                    }
                    let mut text: Vec<String> = picks.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), v.0)).collect();
                    text.extend(at.iter().zip(&others).map(|(v, o)| shown(o.0, *v)));
                    let slot = if v { &mut seen.broken } else { &mut seen.kept };
                    if slot.is_none() {
                        *slot = Some(text.join("、"));
                    }
                    met = true;
                }
            }
        }
        if seen.broken.is_some() && seen.kept.is_some() || others.is_empty() && wholes.is_empty() {
            break;
        }
    }
    met.then_some(seen)
}

/// 条件の等式の、`start` の近くの解（最小ノルムのニュートン法）
fn solved(given: &[Machine], start: &[C], others: &[(&str, Kind)], columns: &dyn Fn(&[Vec<C>]) -> Vec<Vec<f64>>) -> Option<Vec<C>> {
    let equations: Vec<&Machine> = given.iter().filter(|g| g.sign == Sign::Eq).collect();
    if equations.is_empty() {
        return None;
    }
    // 動かす実数: (文字, 虚部か)
    let moves: Vec<(usize, bool)> = others.iter().enumerate().flat_map(|(k, o)| if o.1 == Kind::Complex { vec![(k, false), (k, true)] } else { vec![(k, false)] }).collect();
    let step = |p: &[C], (k, im): (usize, bool), h: f64| {
        let mut p = p.to_vec();
        p[k] += if im { C::new(0.0, h) } else { C::new(h, 0.0) };
        p
    };
    // 始めの点を、特別な点から外す
    let mut at: Vec<C> = start.iter().zip(others).map(|(v, o)| v + C::new(0.013, if o.1 == Kind::Complex { 0.021 } else { 0.0 })).collect();
    let h = 1e-6;
    for _ in 0..40 {
        let all: Vec<Vec<C>> = std::iter::once(at.clone()).chain(moves.iter().flat_map(|m| [step(&at, *m, h), step(&at, *m, -h)])).collect();
        let cols = columns(&all);
        let gaps: Vec<Vec<C>> = equations.iter().map(|g| { let (l, r) = g.sides(&cols, all.len()); l.iter().zip(&r).map(|(l, r)| l - r).collect() }).collect();
        let f: Vec<f64> = gaps.iter().flat_map(|g| [g[0].re, g[0].im]).collect();
        if !f.iter().all(|v| v.is_finite()) {
            return None;
        }
        if f.iter().all(|v| v.abs() < 1e-13) {
            return Some(at);
        }
        let j: Vec<Vec<f64>> = gaps
            .iter()
            .flat_map(|g| {
                let d: Vec<C> = (0..moves.len()).map(|m| (g[2 * m + 1] - g[2 * m + 2]) / (2.0 * h)).collect();
                [d.iter().map(|v| v.re).collect::<Vec<f64>>(), d.iter().map(|v| v.im).collect()]
            })
            .collect();
        // (JJᵀ + εI) y = f、x −= Jᵀy
        let n = f.len();
        let mut a: Vec<Vec<f64>> = (0..n).map(|p| (0..n).map(|q| j[p].iter().zip(&j[q]).map(|(x, y)| x * y).sum::<f64>() + if p == q { 1e-12 } else { 0.0 }).chain([f[p]]).collect()).collect();
        for c in 0..n {
            let p = (c..n).max_by(|p, q| a[*p][c].abs().total_cmp(&a[*q][c].abs()))?;
            a.swap(c, p);
            if a[c][c].abs() < 1e-300 {
                return None;
            }
            for r in 0..n {
                if r != c {
                    let k = a[r][c] / a[c][c];
                    for q in c..=n {
                        a[r][q] -= k * a[c][q];
                    }
                }
            }
        }
        for (m, (k, im)) in moves.iter().enumerate() {
            let d: f64 = (0..n).map(|p| j[p][m] * a[p][n] / a[p][p]).sum();
            at[*k] -= if *im { C::new(0.0, d) } else { C::new(d, 0.0) };
        }
    }
    // 丸めの残る解（重なった根など）も、条件の許す差に入れば使う
    Some(at)
}
