//! ∪・∩・∖・¬ でつないだ平面の領域の重積分（文書 33）。重なりは 1 回だけ数える。
//!
//! 1. 条件を、多項式の符号 $g(x,y)\ge0$ を ∧・∨・¬ でつないだ木に読む（境目の線の面積は 0 なので、等号の有無は見ない）
//! 2. $g$ は、$y$ の 2 次以下（だめなら $x$ と $y$ を入れ替える）。境目の曲線が、交わる・折り返す・無限に行く $x$ を、終結式と判別式の根から全部求める
//! 3. その $x$ で分けた帯の中では、曲線の上下の順は変わらない。帯ごとに、曲線と曲線の間の 1 点の符号を分数の計算で調べれば、間の全体が領域に入るかが決まる
//! 4. 入る所だけを、下の曲線から上の曲線まで積分して足す
//!
//! 係数が有理数でない・$y$ の 3 次以上の条件は、断る。答えは、呼び出し側がいつもどおり数値と照らし合わせる

use super::assume::Assumptions;
use super::limit::Point;
use super::multiple::{run_plan, Step};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, mul, pow, Term};
use super::{roots, solve, Budget, Stop};

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.into())
}

/// 条件の木。`Atom(k)` は $g_k\ge0$
#[derive(Debug, Clone)]
pub enum Tree {
    Is(bool),
    Atom(usize),
    Not(Box<Tree>),
    And(Vec<Tree>),
    Or(Vec<Tree>),
}

impl Tree {
    fn holds(&self, signs: &[bool]) -> bool {
        match self {
            Tree::Is(b) => *b,
            Tree::Atom(k) => signs[*k],
            Tree::Not(t) => !t.holds(signs),
            Tree::And(v) => v.iter().all(|t| t.holds(signs)),
            Tree::Or(v) => v.iter().any(|t| t.holds(signs)),
        }
    }
}

/// $a(x)y^2+b(x)y+c(x)$
#[derive(Debug, Clone, PartialEq)]
struct Quad([Poly; 3]);

impl Quad {
    /// 式を、内側の変数 `y` の 2 次以下の多項式に
    fn read(g: &Term, x: &str, y: &str) -> Option<Quad> {
        let at = |k: i64| poly::to_poly(&super::diff::subst(g, y, &Term::int(k)), x);
        // y の多項式として 2 次以下か（3 階微分が 0）
        let third = (0..3).try_fold(g.clone(), |t, _| super::diff::diff(&t, y).ok())?;
        if !super::commands::expand(&third).is_zero() {
            return None;
        }
        let (p0, p1, m1) = (at(0)?, at(1)?, at(-1)?);
        let half = Rat::from(Int::from(1)) / Rat::from(Int::from(2));
        let a = p1.add(&m1).scale(&half).sub(&p0);
        let b = p1.sub(&m1).scale(&half);
        Some(Quad([p0, b, a]))
    }

    fn degree(&self) -> usize {
        (0..3).rev().find(|k| !self.0[*k].is_zero()).unwrap_or(0)
    }

    fn discriminant(&self) -> Poly {
        let [c, b, a] = &self.0;
        b.mul(b).sub(&a.mul(c).scale(&Rat::from(Int::from(4))))
    }

    /// 点での符号が 0 以上か
    fn sign(&self, x: &Rat, y: &Rat) -> bool {
        let [c, b, a] = &self.0;
        num::sign(&((a.eval(x) * y + b.eval(x)) * y + c.eval(x))) >= 0
    }

    /// $x$ での根（小さい順）
    fn roots(&self, x: &Rat) -> Vec<f64> {
        let v = |p: &Poly| p.eval(x).to_f64().value();
        let [c, b, _] = &self.0;
        match self.degree() {
            0 => Vec::new(),
            1 => vec![-v(c) / v(b)],
            _ => {
                let a = &self.0[2];
                let d = v(&self.discriminant());
                if d < 0.0 {
                    return Vec::new();
                }
                let (r, a2) = (d.sqrt() / (2.0 * v(a)).abs(), 2.0 * v(a));
                let m = -v(b) / a2;
                vec![m - r, m + r]
            }
        }
    }

    /// `k` 番目の根の式。`x0` は、帯の中の点
    fn branch(&self, k: usize, x: &str, x0: &Rat) -> Term {
        let t = |p: &Poly| poly::from_poly(p, x);
        let [c, b, a] = &self.0;
        let over = |n: Term, d: Term| super::commands::expand(&mul(vec![n, pow(d, Term::int(-1))]));
        if self.degree() == 1 {
            return over(mul(vec![Term::int(-1), t(c)]), t(b));
        }
        let up = (k == 1) == (num::sign(&a.eval(x0)) > 0);
        // a が数なら、根号の中を割っておく（√(4−4x²)/2 でなく √(1−x²)）
        if a.deg() == 0 {
            let lead = Rat::from(Int::from(2)) * a.lc();
            let size = lead.clone() * &lead;
            let root = pow(t(&self.discriminant().scale(&(Rat::ONE / size))), Term::rat(1, 2));
            let mid = t(&b.scale(&(-Rat::ONE / lead)));
            return add(vec![mid, if k == 1 { root } else { super::term::neg(root) }]);
        }
        let root = pow(t(&self.discriminant()), Term::rat(1, 2));
        let top = add(vec![mul(vec![Term::int(-1), t(b)]), if up { root } else { super::term::neg(root) }]);
        mul(vec![top, pow(mul(vec![Term::int(2), t(a)]), Term::int(-1))])
    }
}

/// 終結式 $\operatorname{res}_y(p,q)$（どちらも 1 次以上 2 次以下）
fn resultant(p: &Quad, q: &Quad) -> Poly {
    let n = |k: usize, m: usize| p.0[k].mul(&q.0[m]).sub(&p.0[m].mul(&q.0[k]));
    match (p.degree(), q.degree()) {
        (1, 1) => n(1, 0),
        (2, 2) => n(2, 0).mul(&n(2, 0)).sub(&n(2, 1).mul(&n(1, 0))),
        (2, 1) => {
            let ([c, b, a], [e, d, _]) = (&p.0, &q.0);
            a.mul(e).mul(e).sub(&b.mul(d).mul(e)).add(&c.mul(d).mul(d))
        }
        _ => resultant(q, p),
    }
}

/// 境目の $x$。式で書けなければ `exact` は None
#[derive(Debug, Clone)]
struct Cut {
    at: f64,
    exact: Option<Term>,
}

fn cuts(critical: Vec<Poly>, budget: &Budget) -> Result<Vec<Cut>, Stop> {
    let mut seen: Vec<Poly> = Vec::new();
    let mut out: Vec<Cut> = Vec::new();
    for p in critical {
        if p.deg() < 1 {
            continue;
        }
        let f = poly::factor(&p, budget);
        if !f.complete {
            return Err(Stop::TimeUp);
        }
        for (g, _) in f.factors {
            let g = g.monic();
            if g.deg() < 1 || seen.contains(&g) {
                continue;
            }
            let near = roots::real_roots_f64(&g, budget).map_err(|_| Stop::TimeUp)?;
            // 根号で書けない根は、位置だけ（領域の端でなければ、後で消える）
            let exact = if g.deg() <= 2 || !near.is_empty() { solve::real_poly_roots(&g, budget).ok().filter(|v| v.len() == near.len()) } else { None };
            for (k, at) in near.into_iter().enumerate() {
                out.push(Cut { at, exact: exact.as_ref().map(|v| v[k].clone()) });
            }
            seen.push(g);
        }
    }
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    // 別の既約な因数の根は、必ず違う数。近すぎて順が決まらなければやめる
    if out.windows(2).any(|w| w[1].at - w[0].at <= 1e-9 * (1.0 + w[0].at.abs())) {
        return Err(nf("領域の境目の交わる所が近すぎて、順が決まりません"));
    }
    Ok(out)
}

/// 帯の中の、領域に入る所（下の境目, 上の境目）。境目は（曲線の番号, 何番目の根）で、None は限りなく続く
type Band = Vec<(Option<(usize, usize)>, Option<(usize, usize)>)>;

fn band(tree: &Tree, curves: &[Quad], x: &Rat) -> Result<Band, Stop> {
    let mut edges: Vec<(f64, (usize, usize))> = Vec::new();
    for (k, q) in curves.iter().enumerate() {
        edges.extend(q.roots(x).into_iter().enumerate().map(|(i, v)| (v, (k, i))));
    }
    if edges.iter().any(|e| !e.0.is_finite()) {
        return Err(nf("領域の境目の値が求められません"));
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    let gap = |a: f64, b: f64| (b - a) / (1.0 + a.abs().max(b.abs()));
    // 同じ曲線を 2 つの条件に書いたもの（y ≤ x と x ≤ y）は、1 本に
    let mut lines: Vec<(f64, (usize, usize))> = Vec::new();
    for e in edges {
        match lines.last() {
            Some(l) if gap(l.0, e.0) <= 1e-12 => {
                if !resultant(&curves[l.1 .0], &curves[e.1 .0]).is_zero() {
                    return Err(nf("領域の境目が近すぎて、順が決まりません"));
                }
            }
            Some(l) if gap(l.0, e.0) <= 1e-9 => return Err(nf("領域の境目が近すぎて、順が決まりません")),
            _ => lines.push(e),
        }
    }
    let n = lines.len();
    let mut out: Band = Vec::new();
    for k in 0..=n {
        let y = match (k.checked_sub(1).map(|j| lines[j].0), lines.get(k).map(|l| l.0)) {
            (None, None) => 0.0,
            (None, Some(b)) => b - 1.0,
            (Some(a), None) => a + 1.0,
            (Some(a), Some(b)) => a + (b - a) / 2.0,
        };
        let y = rational(y)?;
        let signs: Vec<bool> = curves.iter().map(|q| q.sign(x, &y)).collect();
        if !tree.holds(&signs) {
            continue;
        }
        let (lo, hi) = (k.checked_sub(1).map(|j| lines[j].1), lines.get(k).map(|l| l.1));
        match out.last_mut() {
            Some(last) if last.1.is_some() && last.1 == lo => last.1 = hi,
            _ => out.push((lo, hi)),
        }
    }
    Ok(out)
}

fn rational(v: f64) -> Result<Rat, Stop> {
    num::rat_of_literal(v).ok_or_else(|| nf("領域の中の点が求められません"))
}

/// 領域 `tree` の上の $\iint f\,dx\,dy$。`atoms` は条件の式 $g_k$
pub fn integrate(f: &Term, names: [&str; 2], tree: &Tree, atoms: &[Term], asm: &Assumptions, budget: &Budget) -> Result<Term, Stop> {
    let mut last = nf("この領域の条件はまだ厳密に扱えません（有理数の係数で、2 次以下の条件で書いてください）");
    for (x, y) in [(names[0], names[1]), (names[1], names[0])] {
        let Some(curves) = atoms.iter().map(|g| Quad::read(&super::commands::expand(g), x, y)).collect::<Option<Vec<_>>>() else { continue };
        match over(f, x, y, tree, &curves, asm, budget) {
            Ok(v) => return Ok(v),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(Stop::NotExist(r)) => last = nf(&format!("積分が発散するかもしれません（{r}）")),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// 曲線が交わる・折り返す・無限に行く x を根に持つ多項式
fn critical(curves: &[Quad]) -> Vec<Poly> {
    let mut critical = Vec::new();
    for (k, q) in curves.iter().enumerate() {
        critical.push(q.0[q.degree()].clone());
        if q.degree() == 2 {
            critical.push(q.discriminant());
        }
        if q.degree() == 0 {
            continue;
        }
        critical.extend(curves[..k].iter().filter(|p| p.degree() > 0).map(|p| resultant(p, q)));
    }
    critical
}

fn over(f: &Term, x: &str, y: &str, tree: &Tree, curves: &[Quad], asm: &Assumptions, budget: &Budget) -> Result<Term, Stop> {
    let cuts = cuts(critical(curves), budget)?;
    // 帯ごとの、領域に入る所
    let mut cells: Vec<(Option<usize>, Option<usize>, Rat, Band)> = Vec::new();
    for k in 0..=cuts.len() {
        let mid = match (k.checked_sub(1).map(|j| cuts[j].at), cuts.get(k).map(|c| c.at)) {
            (None, None) => 0.0,
            (None, Some(b)) => b - 1.0,
            (Some(a), None) => a + 1.0,
            (Some(a), Some(b)) => a + (b - a) / 2.0,
        };
        let mid = rational(mid)?;
        let inside = band(tree, curves, &mid)?;
        let hi = (k < cuts.len()).then_some(k);
        match cells.last_mut() {
            // 上下の曲線が同じなら、1 つの帯に
            Some(c) if c.3 == inside => c.1 = hi,
            _ => cells.push((k.checked_sub(1), hi, mid, inside)),
        }
    }
    let end = |k: Option<usize>, side: Point| match k {
        None => Ok(side),
        Some(k) => cuts[k].exact.clone().map(Point::Finite).ok_or_else(|| nf("領域の境目の交わる所を、式で書けません")),
    };
    let mut parts = Vec::new();
    for (lo, hi, mid, inside) in &cells {
        if inside.is_empty() {
            continue;
        }
        let (a, b) = (end(*lo, Point::MinusInf)?, end(*hi, Point::PlusInf)?);
        let edge = |e: &Option<(usize, usize)>, side: Point| e.map_or(side, |(k, i)| Point::Finite(curves[k].branch(i, x, mid)));
        for (from, to) in inside {
            let plan = [
                Step::Range(x.into(), a.clone(), b.clone()),
                Step::Range(y.into(), edge(from, Point::MinusInf), edge(to, Point::PlusInf)),
            ];
            parts.push(run_plan(f, &plan, asm)?);
        }
    }
    Ok(add(parts))
}

/// 平面の領域 $\{g_k\ge0\}$ の上の $\iint f$ の近似値を、帯ごとのガウスの求積で（帯の中では端がなめらかなので、とがった先でも桁が落ちない）。
/// 切り口を標本で探す道（[`crate::region`]）は、三日月形の先のように細い所を切り落とすことがある。
/// 有限の帯に分けられない・2 通りの点の数で値がそろわないなら None
pub(crate) fn measured(conditions: &[Term], names: [&str; 2], f: &dyn Fn(f64, f64) -> f64) -> Option<f64> {
    let budget = Budget::new(200_000);
    let [x, y] = names;
    let mut atoms = Vec::new();
    let tree = Tree::And(conditions.iter().map(|g| folded(g, &mut atoms)).collect());
    let curves = atoms.iter().map(|g| Quad::read(&super::commands::expand(g), x, y)).collect::<Option<Vec<_>>>()?;
    let cuts = cuts(critical(&curves), &budget).ok()?;
    if cuts.is_empty() || !band(&tree, &curves, &rational(cuts[0].at - 1.0).ok()?).ok()?.is_empty() || !band(&tree, &curves, &rational(cuts[cuts.len() - 1].at + 1.0).ok()?).ok()?.is_empty() {
        return None;
    }
    let mut cells = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0].at, w[1].at);
        let inside = band(&tree, &curves, &rational(a + (b - a) / 2.0).ok()?).ok()?;
        // 限りなく続く帯は、ここでは見ない
        let ends = inside.iter().map(|(lo, hi)| Some(((*lo)?, (*hi)?))).collect::<Option<Vec<_>>>()?;
        cells.push((a, b, ends));
    }
    let plain: Vec<[Vec<f64>; 3]> = curves.iter().map(|q| [0, 1, 2].map(|k| q.0[k].0.iter().map(|c| c.to_f64().value()).collect())).collect();
    let sum = |outer: usize, inner: usize| -> f64 {
        let (xs, ws) = crate::expand::gauss_legendre(outer);
        let (ys, vs) = crate::expand::gauss_legendre(inner);
        let mut total = 0.0;
        for (a, b, ends) in &cells {
            for (s, w) in xs.iter().zip(&ws) {
                // 端での √ の形を、なめらかに
                let angle = std::f64::consts::FRAC_PI_2 * s;
                let (mid, half) = ((a + b) / 2.0, (b - a) / 2.0);
                let u = mid + half * angle.sin();
                let weight = w * half * std::f64::consts::FRAC_PI_2 * angle.cos();
                for ((p, i), (q, j)) in ends {
                    let (lo, hi) = (root(&plain[*p], u, *i), root(&plain[*q], u, *j));
                    let (m, h) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
                    total += weight * h * ys.iter().zip(&vs).map(|(t, v)| v * f(u, m + h * t)).sum::<f64>();
                }
            }
        }
        total
    };
    let (rough, fine) = (sum(40, 20), sum(64, 32));
    (fine.is_finite() && (fine - rough).abs() <= 1e-10 * (1.0 + fine.abs())).then_some(fine)
}

/// $\max(g,h)\ge0$ は「どちらか」、$\min(g,h)\ge0$ は「どちらも」（近似値の道が、∨・∧ を 1 本の不等式にまとめた形）
fn folded(g: &Term, atoms: &mut Vec<Term>) -> Tree {
    match g {
        Term::Fn(crate::functions::Func::Max, v) => Tree::Or(v.iter().map(|h| folded(h, atoms)).collect()),
        Term::Fn(crate::functions::Func::Min, v) => Tree::And(v.iter().map(|h| folded(h, atoms)).collect()),
        g => {
            let k = atoms.iter().position(|a| a == g).unwrap_or_else(|| {
                atoms.push(g.clone());
                atoms.len() - 1
            });
            Tree::Atom(k)
        }
    }
}

/// 点 `x` での、`k` 番目の根（根の無い側へ丸めではみ出したら、重根の値）
fn root(q: &[Vec<f64>; 3], x: f64, k: usize) -> f64 {
    let v = |p: &Vec<f64>| p.iter().rev().fold(0.0, |s, c| s * x + c);
    let (c, b, a) = (v(&q[0]), v(&q[1]), v(&q[2]));
    if q[2].iter().all(|c| *c == 0.0) {
        return -c / b;
    }
    let r = (b * b - 4.0 * a * c).max(0.0).sqrt() / (2.0 * a).abs();
    -b / (2.0 * a) + if k == 1 { r } else { -r }
}
