//! テイラー級数（無限に足したもの）が収束する範囲: 中心から、複素数まで広げていちばん近い特異点まで。
//!
//! 式の形から「0 になると解析的でなくなる式」（壁）を集める（[`walls`]）: 割る式・$\ln$・根号・分数の冪の中、$\tan u$ の $u-\frac\pi2-k\pi$ など。
//! 壁が無ければ、どこでも収束する。壁が多項式なら、向き $v$ ごとに $g(a+tv)=0$ の複素数の根のうち、いちばん近いものまで。
//!
//! 2 文字からは、足し方で範囲が違う:
//!
//! - **次数ごとにまとめて**足す $\sum_k\frac1{k!}D^kf(a)[h,\dots,h]$: $t\mapsto f(a+th)$ の級数の $t=1$ なので、実数の向き $h$ ごとに決まる。
//!   $\frac1{1-x-y}$ は $\lvert x+y\rvert<1$
//! - **混合項を 1 つずつ、どの順で**足してもよい（絶対収束）: $\lvert h_1\rvert,\lvert h_2\rvert$ だけで決まる。同じ大きさの複素数の向き全部で、壁に当たらないこと。
//!   $\frac1{1-x-y}$ は $\lvert x\rvert+\lvert y\rvert<1$（こちらのほうが狭い）

use crate::exact::ode::real_value;
use crate::exact::term::{self, Atom, Term};
use crate::functions::Func;
use num_complex::Complex64 as C;

const ZERO: C = C { re: 0.0, im: 0.0 };
const ONE: C = C { re: 1.0, im: 0.0 };

fn uses(t: &Term, vars: &[String]) -> bool {
    match t {
        Term::Sym(s) => vars.contains(s),
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| uses(a, vars)),
        Term::Pow(b, e) => uses(b, vars) || uses(e, vars),
    }
}

/// 0 になる所のほかでは解析的な式の並び。知らない関数があれば、その名前
pub(crate) fn walls(t: &Term, vars: &[String], at: &[f64], out: &mut Vec<Term>) -> Result<(), String> {
    if !uses(t, vars) {
        return Ok(());
    }
    let mut push = |g: Term| {
        if !out.contains(&g) {
            out.push(g);
        }
    };
    let shifted = |u: &Term, c: Term| term::sub(u.clone(), c);
    // くり返す壁は、中心での値に近い番号のものだけ
    let row = |u: &Term| {
        let z: Vec<C> = at.iter().map(|a| C::new(*a, 0.0)).collect();
        let k = value(u, vars, &z).map_or(0.0, |v| (v.re / std::f64::consts::PI).round());
        let k = if k.is_finite() && k.abs() < 1e12 { k as i64 } else { 0 };
        k - 6..=k + 6
    };
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => {}
        Term::Add(v) | Term::Mul(v) => {
            for a in v {
                walls(a, vars, at, out)?;
            }
        }
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => walls(e, vars, at, out)?,
        Term::Pow(b, e) if !uses(e, vars) => {
            let whole = e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k >= crate::exact::num::Int::ZERO);
            if !whole {
                push((**b).clone());
            }
            walls(b, vars, at, out)?;
        }
        // 底も指数も動く b^e = e^{e ln b}
        Term::Pow(b, e) => {
            if uses(b, vars) {
                push((**b).clone());
            }
            walls(b, vars, at, out)?;
            walls(e, vars, at, out)?;
        }
        Term::Fn(f, v) if v.len() == 1 => {
            let u = &v[0];
            let half = |k: i64| term::mul(vec![Term::rat(2 * k + 1, 2), Term::Atom(Atom::Pi)]);
            let turn = |k: i64| term::mul(vec![Term::int(k), Term::Atom(Atom::Pi)]);
            let i = |t: Term| term::mul(vec![Term::Atom(Atom::I), t]);
            let square = |c: i64| term::add(vec![term::pow(u.clone(), Term::int(2)), Term::int(c)]);
            match f {
                Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh => {}
                Func::Ln | Func::Log10 | Func::Sqrt => push(u.clone()),
                Func::Tan | Func::Sec => row(u).for_each(|k| push(shifted(u, half(k)))),
                Func::Cot | Func::Csc => row(u).for_each(|k| push(shifted(u, turn(k)))),
                Func::Tanh => (-6..=6).for_each(|k| push(shifted(u, i(half(k))))),
                Func::Atan | Func::Asinh => push(square(1)),
                Func::Asin | Func::Acos | Func::Atanh => push(square(-1)),
                f => return Err(format!("{} のある式", f.names().first().unwrap_or(&"この関数"))),
            }
            walls(u, vars, at, out)?;
        }
        Term::Fn(f, _) => return Err(format!("{} のある式", f.names().first().unwrap_or(&"この関数"))),
        _ => return Err("組・行列のある式".into()),
    }
    Ok(())
}

/// 数の式の、複素数の値
fn number(t: &Term) -> Option<C> {
    let v = crate::exact::ball::eval(t, 80).ok()?.to_f64();
    let v = C::new(v.0, v.1);
    (v.re.is_finite() && v.im.is_finite()).then_some(v)
}

/// $t\mapsto g(z_0+tv)$ の係数（多項式でなければ None）
fn line(g: &Term, vars: &[String], at: &[f64], v: &[C]) -> Option<Vec<C>> {
    if !uses(g, vars) {
        return Some(vec![number(g)?]);
    }
    let times = |a: &[C], b: &[C]| -> Vec<C> {
        let mut out = vec![ZERO; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] += x * y;
            }
        }
        out
    };
    match g {
        Term::Sym(s) => {
            let i = vars.iter().position(|x| x == s)?;
            Some(vec![C::new(at[i], 0.0), v[i]])
        }
        Term::Add(items) => items.iter().try_fold(vec![ZERO], |mut acc, a| {
            let p = line(a, vars, at, v)?;
            acc.resize(acc.len().max(p.len()), ZERO);
            p.iter().enumerate().for_each(|(k, c)| acc[k] += c);
            Some(acc)
        }),
        Term::Mul(items) => items.iter().try_fold(vec![ONE], |acc, a| Some(times(&acc, &line(a, vars, at, v)?))),
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k <= 24)?;
            let p = line(b, vars, at, v)?;
            Some((0..k).fold(vec![ONE], |acc, _| times(&acc, &p)))
        }
        _ => None,
    }
}

/// 複素数の点での値
fn value(t: &Term, vars: &[String], z: &[C]) -> Option<C> {
    if !uses(t, vars) {
        return number(t);
    }
    let go = |t: &Term| value(t, vars, z);
    Some(match t {
        Term::Sym(s) => z[vars.iter().position(|x| x == s)?],
        Term::Add(v) => v.iter().map(go).sum::<Option<C>>()?,
        Term::Mul(v) => v.iter().map(go).product::<Option<C>>()?,
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => go(e)?.exp(),
        Term::Pow(b, e) => match e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i32::try_from(&k).ok()) {
            Some(k) => go(b)?.powi(k),
            None => go(b)?.powc(go(e)?),
        },
        Term::Fn(f, v) if v.len() == 1 => {
            let u = go(&v[0])?;
            match f {
                Func::Sin => u.sin(),
                Func::Cos => u.cos(),
                Func::Tan => u.tan(),
                Func::Sec => ONE / u.cos(),
                Func::Csc => ONE / u.sin(),
                Func::Cot => u.cos() / u.sin(),
                Func::Exp => u.exp(),
                Func::Sinh => u.sinh(),
                Func::Cosh => u.cosh(),
                Func::Tanh => u.tanh(),
                Func::Ln => u.ln(),
                Func::Log10 => u.ln() / std::f64::consts::LN_10,
                Func::Sqrt => u.sqrt(),
                Func::Atan => u.atan(),
                Func::Asinh => u.asinh(),
                Func::Asin => u.asin(),
                Func::Acos => u.acos(),
                Func::Atanh => u.atanh(),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 展開する式と、中心の近くの壁
pub(crate) struct Reach {
    vars: Vec<String>,
    at: Vec<f64>,
    walls: Vec<Term>,
}

impl Reach {
    /// 収束する範囲を決められる形にする。決められなければ、わけ
    pub fn new(t: &Term, vars: &[String], at: &[f64]) -> Result<Reach, String> {
        let mut list = Vec::new();
        walls(t, vars, at, &mut list)?;
        // 向きを 1 つ決めて、約分で消える壁（sin x/x の x）を外す
        let v: Vec<C> = (0..vars.len()).map(|i| C::from_polar(1.0, 0.7 + 1.1 * i as f64)).collect();
        let mut kept = Vec::new();
        for g in list {
            let p = line(&g, vars, at, &v).ok_or("割る式・根号の中などが多項式でない式")?;
            let roots = crate::views::complex_sets::zeros::polynomial_roots(&p).ok_or("壁の式が、どこでも 0 です")?;
            let real = |t0: &C| singular(t, vars, at, &v, *t0, &roots);
            if roots.iter().any(real) {
                kept.push(g);
            }
        }
        Ok(Reach { vars: vars.to_vec(), at: at.to_vec(), walls: kept })
    }

    /// どこでも収束する
    pub fn everywhere(&self) -> bool {
        self.walls.is_empty()
    }

    /// 向き `v` へ、$t=$ この値の手前まで収束する（$t\mapsto f(a+tv)$ の収束半径）
    pub fn along(&self, v: &[C]) -> f64 {
        self.walls
            .iter()
            .filter_map(|g| line(g, &self.vars, &self.at, v))
            .filter_map(|p| crate::views::complex_sets::zeros::polynomial_roots(&p))
            .flatten()
            .map(|z| z.norm())
            .fold(f64::INFINITY, f64::min)
    }

    /// 次数ごとにまとめて足すとき、実数の向き `v` へ収束する $t$ の限り
    pub fn grouped(&self, v: &[f64]) -> f64 {
        self.along(&v.iter().map(|x| C::new(*x, 0.0)).collect::<Vec<_>>())
    }

    /// 混合項をどの順で足してもよい範囲（2 文字）: 大きさが同じ複素数の向き全部で
    pub fn absolute(&self, v: [f64; 2]) -> f64 {
        const TURNS: usize = 72;
        let step = std::f64::consts::TAU / TURNS as f64;
        let at = |a: f64| self.along(&[C::new(v[0], 0.0), C::from_polar(v[1], a)]);
        let (best, a) = (0..TURNS).map(|k| (at(step * k as f64), step * k as f64)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((f64::INFINITY, 0.0));
        // いちばん近い角のそばを詰める
        let (mut lo, mut hi) = (a - step, a + step);
        let mut least = best;
        for _ in 0..30 {
            let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            let (f, g) = (at(p), at(q));
            least = least.min(f).min(g);
            if f < g { hi = q } else { lo = p }
        }
        least
    }

    /// 壁が全部 1 次式（実数の係数）なら、範囲の文: 次数ごと $\lvert x+y\rvert<1$ と、どの順でも $\lvert x\rvert+\lvert y\rvert<1$
    pub fn words(&self) -> Option<(String, String)> {
        let n = self.vars.len();
        let shown = |i: usize| {
            let a = self.at[i];
            match a {
                0.0 => self.vars[i].clone(),
                a if a > 0.0 => format!("{} − {}", self.vars[i], neat(a)),
                a => format!("{} + {}", self.vars[i], neat(-a)),
            }
        };
        let (mut one, mut all): (Vec<(String, f64)>, Vec<(String, f64)>) = (Vec::new(), Vec::new());
        for g in &self.walls {
            let unit = |i: usize| -> Vec<C> { (0..n).map(|j| if i == j { ONE } else { ZERO }).collect() };
            let mut c = Vec::new();
            let mut start = ZERO;
            for i in 0..n {
                let p = line(g, &self.vars, &self.at, &unit(i))?;
                (p.iter().skip(2).all(|c| *c == ZERO)).then_some(())?;
                start = p[0];
                c.push(p.get(1).copied().unwrap_or(ZERO));
            }
            // 2 つの文字の積 xy も 1 次でない
            let mixed = line(g, &self.vars, &self.at, &vec![ONE; n])?;
            (mixed.iter().skip(2).all(|c| *c == ZERO) && c.iter().all(|c| c.im == 0.0)).then_some(())?;
            let lead = c.iter().find(|c| c.re != 0.0)?.re;
            let size = start.norm() / lead.abs();
            let c: Vec<f64> = c.iter().map(|c| c.re / lead).collect();
            let (mut sum, mut parts) = (String::new(), Vec::new());
            for (i, k) in c.iter().enumerate().filter(|(_, k)| **k != 0.0) {
                let wrap = self.at[i] != 0.0;
                let by = |k: f64| if k == 1.0 { String::new() } else { neat(k) };
                let name = if wrap && n > 1 { format!("({})", shown(i)) } else { shown(i) };
                sum += &format!("{}{}{name}", if sum.is_empty() { "" } else if *k < 0.0 { " − " } else { " + " }, by(k.abs()));
                parts.push(format!("{}|{}|", by(k.abs()), shown(i)));
            }
            for (list, text) in [(&mut one, format!("|{sum}|")), (&mut all, parts.join(" + "))] {
                match list.iter_mut().find(|x| x.0 == text) {
                    Some(x) => x.1 = x.1.min(size),
                    None => list.push((text, size)),
                }
            }
        }
        let say = |v: Vec<(String, f64)>| v.into_iter().map(|(t, r)| format!("{t} < {}", neat(r))).collect::<Vec<_>>().join(" かつ ");
        (!one.is_empty()).then(|| (say(one), say(all)))
    }
}

/// 点 $a+t_0v$ で本当に解析的でないか: 小さい円の上の値を、$t-t_0$ の負の冪と、1 周したときのずれで見る
fn singular(f: &Term, vars: &[String], at: &[f64], v: &[C], t0: C, others: &[C]) -> bool {
    const N: usize = 48;
    let gap = others.iter().map(|z| (z - t0).norm()).filter(|d| *d > 1e-9).fold(t0.norm(), f64::min);
    let r = 0.05 * gap;
    if r <= 0.0 {
        return true;
    }
    let mut ys = Vec::with_capacity(N);
    for k in 0..N {
        let t = t0 + C::from_polar(r, std::f64::consts::TAU * (k as f64 + 0.5) / N as f64);
        let z: Vec<C> = at.iter().zip(v).map(|(a, v)| C::new(*a, 0.0) + t * v).collect();
        match value(f, vars, &z) {
            Some(y) if y.re.is_finite() && y.im.is_finite() => ys.push(y),
            _ => return true,
        }
    }
    let mean = ys.iter().sum::<C>() / N as f64;
    let spread = ys.iter().map(|y| (y - mean).norm()).fold(0.0, f64::max);
    let part = |m: i32| ys.iter().enumerate().map(|(k, y)| (y - mean) * C::from_polar(1.0, f64::from(m) * std::f64::consts::TAU * (k as f64 + 0.5) / N as f64)).sum::<C>().norm() / N as f64;
    (1..=8).any(|m| part(m) > 1e-7 * spread.max(1e-7 * mean.norm()).max(1e-300))
}

/// 簡単な分数・根号・小数の文
pub(crate) fn neat(v: f64) -> String {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1e-300);
    for q in 1..=24 {
        let p = (v * f64::from(q)).round();
        if p != 0.0 && p.abs() < 1e6 && close(v, p / f64::from(q)) {
            return if q == 1 { format!("{p}") } else { format!("{p}/{q}") };
        }
    }
    let s = v * v;
    for q in 1..=9 {
        let p = (s * f64::from(q * q)).round();
        if (2.0..1000.0).contains(&p) && close(s, p / f64::from(q * q)) {
            return if q == 1 { format!("√{p}") } else { format!("√{p}/{q}") };
        }
    }
    format!("約 {}", crate::critical::num_text(v))
}

/// $\varphi(x)=w$ を $x$ について解いた式 $\psi(w)$（$x$ が 1 回だけ出る式。中心 $a$ の枝）
fn inverse(phi: &Term, x: &str, w: Term) -> Option<Term> {
    let vars = [x.to_string()];
    match phi {
        Term::Sym(_) => Some(w),
        Term::Add(v) => {
            let (moving, still): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| uses(t, &vars));
            let [m] = moving.as_slice() else { return None };
            inverse(m, x, term::sub(w, term::add(still)))
        }
        Term::Mul(v) => {
            let (moving, still): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| uses(t, &vars));
            let [m] = moving.as_slice() else { return None };
            inverse(m, x, term::div(w, term::mul(still)))
        }
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => inverse(e, x, term::call(Func::Ln, vec![w])),
        Term::Pow(b, e) if !uses(b, &vars) => inverse(e, x, term::div(term::call(Func::Ln, vec![w]), term::call(Func::Ln, vec![(**b).clone()]))),
        Term::Pow(b, e) if !uses(e, &vars) => inverse(b, x, term::pow(w, term::div(Term::one(), (**e).clone()))),
        Term::Fn(Func::Exp, v) => inverse(&v[0], x, term::call(Func::Ln, vec![w])),
        Term::Fn(Func::Ln, v) => inverse(&v[0], x, term::call(Func::Exp, vec![w])),
        Term::Fn(Func::Sqrt, v) => inverse(&v[0], x, term::pow(w, Term::int(2))),
        Term::Fn(Func::Sin, v) => inverse(&v[0], x, term::call(Func::Asin, vec![w])),
        Term::Fn(Func::Cos, v) => inverse(&v[0], x, term::call(Func::Acos, vec![w])),
        Term::Fn(Func::Tan, v) => inverse(&v[0], x, term::call(Func::Atan, vec![w])),
        Term::Fn(Func::Sinh, v) => inverse(&v[0], x, term::call(Func::Asinh, vec![w])),
        Term::Fn(Func::Tanh, v) => inverse(&v[0], x, term::call(Func::Atanh, vec![w])),
        _ => None,
    }
}

/// $u=\varphi(x)-\varphi(a)$ の冪の級数の収束半径（$g=f\circ\varphi^{-1}$ のいちばん近い特異点まで）
pub(crate) fn radius_in(f: &Term, phi: &Term, x: &str, a: &Term) -> Option<f64> {
    const W: &str = "#w";
    let start = exact_at(phi, x, a)?;
    let psi = inverse(phi, x, Term::Sym(W.into()))?;
    let g = crate::exact::diff::subst(f, x, &psi);
    let vars = [W.to_string()];
    let r = Reach::new(&g, &vars, &[real_value(&start)?]).ok()?;
    Some(if r.everywhere() { f64::INFINITY } else { r.along(&[ONE]) })
}

fn exact_at(t: &Term, x: &str, a: &Term) -> Option<Term> {
    crate::exact::diff::subst_checked(t, x, a).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sym(s: &str) -> Term {
        Term::Sym(s.into())
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_line_wall() {
        // 1/(1 − x − y)
        let g = term::add(vec![Term::one(), term::neg(sym("x")), term::neg(sym("y"))]);
        let r = Reach::new(&term::pow(g, Term::int(-1)), &names(&["x", "y"]), &[0.0, 0.0]).ok().unwrap();
        assert!((r.grouped(&[1.0, 1.0]) - 0.5).abs() < 1e-12);
        assert!(r.grouped(&[1.0, -1.0]).is_infinite());
        assert!((r.absolute([1.0, 1.0]) - 0.5).abs() < 1e-9);
        assert!((r.absolute([1.0, -1.0]) - 0.5).abs() < 1e-9);
        assert_eq!(r.words(), Some(("|x + y| < 1".into(), "|x| + |y| < 1".into())));
    }

    #[test]
    fn complex_walls_and_cancelled_walls() {
        let x = sym("x");
        let bell = term::pow(term::add(vec![Term::one(), term::pow(x.clone(), Term::int(2))]), Term::int(-1));
        let r = Reach::new(&bell, &names(&["x"]), &[1.0]).ok().unwrap();
        assert!((r.grouped(&[1.0]) - 2f64.sqrt()).abs() < 1e-9);
        // sin x / x は、どこでも
        let sinc = term::mul(vec![Term::Fn(Func::Sin, vec![x.clone()]), term::pow(x.clone(), Term::int(-1))]);
        assert!(Reach::new(&sinc, &names(&["x"]), &[1.0]).ok().unwrap().everywhere());
        // √x は 0 まで
        let root = Term::Fn(Func::Sqrt, vec![x.clone()]);
        assert!((Reach::new(&root, &names(&["x"]), &[2.0]).ok().unwrap().grouped(&[1.0]) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn powers_of_another_function() {
        let x = sym("x");
        let e = Term::Pow(Box::new(Term::Atom(Atom::E)), Box::new(x.clone()));
        assert!((radius_in(&x, &e, "x", &Term::zero()).unwrap() - 1.0).abs() < 1e-9);
        // e^{2x} を e^x の冪で書くと多項式
        let twice = term::pow(Term::Atom(Atom::E), term::mul(vec![Term::int(2), x.clone()]));
        assert!(radius_in(&twice, &e, "x", &Term::zero()).is_none_or(f64::is_infinite));
    }

    #[test]
    fn numbers_are_neat() {
        assert_eq!(neat(0.5), "1/2");
        assert_eq!(neat(2f64.sqrt()), "√2");
        assert_eq!(neat(1.0), "1");
    }
}
