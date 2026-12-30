//! 作用素のノルム $\lVert T\rVert=\sup_{\lVert f\rVert\le1}\lVert Tf\rVert$（$(Tf)(x)=\dots$ と決めた、$L^2$ の作用素）。
//!
//! 右辺を $f$ について 1 次の部品に分ける（[`Piece`]）: $m(x)f^{(k)}(\varphi(x))$ と $\int K(x,t)f(t)\,dt$。値を言うのは、次の形だけ:
//!
//! - $m(x)f(x)$: $\lvert m\rvert$ の本質的な上限
//! - $m(x)f(\varphi(x))$（$\varphi$ は単調）: 変数を替えて $\sup\frac{\lvert m\rvert^2w}{(w\circ\varphi)\lvert\varphi'\rvert}$ の平方根
//! - $f'$・1 点の値 $f(c)$ が残る: 有界でない
//! - $c\int_a^xf$・$c\int_x^bf$（重み 1）: $\frac2\pi\lvert c\rvert(b-a)$（$T^*Tf=\lambda f$ は $f''=-\frac{c^2}\lambda f$ と、片方の端で $f'=0$・もう片方で $f=0$）
//! - $K(x,t)=\sum u_i(x)v_i(t)$: 有限次元の行列 $(\langle u_i,u_j\rangle)(\int v_iv_j/w)$ の最大の固有値の平方根
//!
//! ほかは、多項式を入れた $\lVert Tf\rVert/\lVert f\rVert$ の最大値で「少なくとも」、核の 2 乗の積分で「多くとも」だけを言う

use super::sheet::{engine, value, x, Domain, Env, Inner, World};
use crate::exact::circle::uses;
use crate::exact::commands::expand;
use crate::exact::term::{add, call, div, mul, pow, sub, Atom, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 下からの見積もりに使う多項式の数
const TRIAL: usize = 6;

/// ノルムの値
pub(super) enum Size {
    /// 値の式と、求め方・上限に届くか
    Exact(Term, String),
    /// 計算エンジンの文（閉じた形が無い上限）
    Written(String, String),
    Infinite(String),
    /// 下からの見積もりと、上からの見積もり
    Between(f64, Option<f64>),
}

/// $f$ について 1 次の部品
pub(super) enum Piece {
    /// $m\,f^{(k)}(u)$
    Point { m: Expr, k: u8, u: Expr },
    /// $\int_{lo}^{hi}K(x,t)f(t)\,dt$
    Kernel { k: Expr, lo: Expr, hi: Expr },
}

const LINEAR: &str = "(Tf)(x) の右辺が f について 1 次の式でないので、作用素のノルムは決められません";
/// 積分の変数の文字
const T: &str = "t";

fn mentions(e: &Expr, f: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        match e {
            Expr::Var(v) | Expr::Prime { name: v, .. } | Expr::Apply { name: v, .. } if v == f => found.set(true),
            _ => {}
        }
        None
    });
    found.get()
}

fn times(a: &Expr, b: &Expr) -> Expr {
    crate::diff::mul(a.clone(), b.clone())
}

/// `e` を `c` 倍して、部品に分ける。`var` は、点の文字
pub(super) fn split(e: &Expr, f: &str, var: &str, c: &Expr, out: &mut Vec<Piece>) -> Result<(), String> {
    let here = || Expr::Var(var.into());
    match e {
        e if !mentions(e, f) => match e {
            Expr::Num(v) if *v == 0.0 => {}
            _ => return Err(LINEAR.into()),
        },
        Expr::Var(_) => out.push(Piece::Point { m: c.clone(), k: 0, u: here() }),
        Expr::Prime { order, .. } => out.push(Piece::Point { m: c.clone(), k: *order, u: here() }),
        Expr::Apply { name, primes, args } if name == f && args.len() == 1 && !mentions(&args[0], f) => out.push(Piece::Point { m: c.clone(), k: *primes, u: args[0].clone() }),
        Expr::Neg(a) => split(a, f, var, &Expr::Neg(Box::new(c.clone())), out)?,
        Expr::Bin(BinOp::Add, a, b) => {
            split(a, f, var, c, out)?;
            split(b, f, var, c, out)?;
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            split(a, f, var, c, out)?;
            split(b, f, var, &Expr::Neg(Box::new(c.clone())), out)?;
        }
        Expr::Bin(BinOp::Mul, a, b) if !mentions(a, f) => split(b, f, var, &times(c, a), out)?,
        Expr::Bin(BinOp::Mul, a, b) if !mentions(b, f) => split(a, f, var, &times(c, b), out)?,
        Expr::Bin(BinOp::Div, a, b) if !mentions(b, f) => split(a, f, var, &Expr::Bin(BinOp::Div, Box::new(c.clone()), b.clone()), out)?,
        Expr::Binder { op, var: s, args, body } if op == "int" && args.len() == 2 => {
            let mut inner = Vec::new();
            split(body, f, s, &Expr::Num(1.0), &mut inner)?;
            for p in inner {
                match p {
                    Piece::Point { m, k: 0, u: Expr::Var(v) } if v == *s => {
                        let m = m.substitute(&|v| (v == s).then(|| Expr::Var("#t".into())));
                        out.push(Piece::Kernel { k: times(c, &m), lo: args[0].clone(), hi: args[1].clone() });
                    }
                    _ => return Err("この形の積分の作用素のノルムは決められません".into()),
                }
            }
        }
        _ => return Err(LINEAR.into()),
    }
    Ok(())
}

/// 部品を、x・t の正確な式に
enum Exact {
    Point { m: Term, k: u8, u: Term },
    /// 端が ±∞ なら None
    Kernel { k: Term, lo: Option<Term>, hi: Option<Term> },
}

fn agree(a: &Option<Term>, b: &Option<Term>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        _ => a.is_none() && b.is_none(),
    }
}

fn same(a: &Term, b: &Term) -> bool {
    vanish::vanishes(&sub(a.clone(), b.clone()))
}

/// 有限の端の値
fn end(text: &str, w: &World) -> Option<Term> {
    if text.contains('∞') { None } else { w.function(text).ok() }
}

/// $K(x,t)=\sum u_i(x)v_i(t)$ に分ける
fn apart(k: &Term) -> Option<Vec<(Term, Term)>> {
    if !uses(k, T) {
        return Some(vec![(k.clone(), Term::one())]);
    }
    if !uses(k, "x") {
        return Some(vec![(Term::one(), k.clone())]);
    }
    let product = |a: Vec<(Term, Term)>, b: Vec<(Term, Term)>| -> Vec<(Term, Term)> { a.iter().flat_map(|p| b.iter().map(move |q| (mul(vec![p.0.clone(), q.0.clone()]), mul(vec![p.1.clone(), q.1.clone()])))).collect() };
    // 足し算の、x だけの部分と t だけの部分
    let halves = |e: &Term| -> Option<(Term, Term)> {
        let v = if let Term::Add(v) = &expand(e) { v.clone() } else { return None };
        let (b, a): (Vec<Term>, Vec<Term>) = v.into_iter().partition(|t| uses(t, T));
        b.iter().all(|t| !uses(t, "x")).then(|| (add(a), add(b)))
    };
    Some(match k {
        Term::Add(v) => {
            let mut out: Vec<(Term, Term)> = Vec::new();
            for (u, v) in v.iter().map(apart).collect::<Option<Vec<_>>>()?.into_iter().flatten() {
                match out.iter_mut().find(|p| p.0 == u) {
                    Some(p) => p.1 = add(vec![p.1.clone(), v]),
                    None => out.push((u, v)),
                }
            }
            out
        }
        Term::Mul(v) => v.iter().map(apart).collect::<Option<Vec<_>>>()?.into_iter().fold(vec![(Term::one(), Term::one())], product),
        Term::Pow(b, e) if !uses(b, "x") && !uses(b, T) => {
            let (p, q) = halves(e)?;
            vec![(pow((**b).clone(), p), pow((**b).clone(), q))]
        }
        Term::Pow(b, e) => {
            let n = e.as_rat().and_then(crate::exact::num::as_int).and_then(|n| u32::try_from(&n).ok()).filter(|n| *n <= 12)?;
            let one = apart(b)?;
            (0..n).fold(vec![(Term::one(), Term::one())], |a, _| product(a, one.clone()))
        }
        Term::Fn(f @ (Func::Sin | Func::Cos), a) => {
            let (p, q) = halves(&a[0])?;
            let of = |f: Func, t: &Term| call(f, vec![t.clone()]);
            let minus = |t: Term| mul(vec![Term::int(-1), t]);
            if *f == Func::Sin {
                vec![(of(Func::Sin, &p), of(Func::Cos, &q)), (of(Func::Cos, &p), of(Func::Sin, &q))]
            } else {
                vec![(of(Func::Cos, &p), of(Func::Cos, &q)), (minus(of(Func::Sin, &p)), of(Func::Sin, &q))]
            }
        }
        _ => return None,
    })
}

/// 対称な行列（正定値の `g`）で測った、`m` の最大の固有値 $\max\frac{v^\top mv}{v^\top gv}$
fn largest(m: &[Vec<f64>], g: &[Vec<f64>]) -> Option<f64> {
    let n = m.len();
    // g = LLᵀ
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s = g[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            l[i][j] = if i == j { if s <= 1e-14 * g[i][i].abs() { return None } else { s.sqrt() } } else { s / l[j][j] };
        }
    }
    let solve = |b: &[f64]| -> Vec<f64> {
        let mut y = vec![0.0; n];
        for i in 0..n {
            y[i] = (b[i] - (0..i).map(|k| l[i][k] * y[k]).sum::<f64>()) / l[i][i];
        }
        y
    };
    // L⁻¹ m L⁻ᵀ
    let half: Vec<Vec<f64>> = (0..n).map(|j| solve(&(0..n).map(|i| m[i][j]).collect::<Vec<_>>())).collect();
    let mut a: Vec<Vec<f64>> = (0..n).map(|i| solve(&(0..n).map(|j| half[j][i]).collect::<Vec<_>>())).collect();
    // ヤコビの回転
    for _ in 0..60 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        if off < 1e-30 {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for r in a.iter_mut() {
                    (r[p], r[q]) = (c * r[p] - s * r[q], s * r[p] + c * r[q]);
                }
                let (rp, rq) = (a[p].clone(), a[q].clone());
                for k in 0..n {
                    a[p][k] = c * rp[k] - s * rq[k];
                    a[q][k] = s * rp[k] + c * rq[k];
                }
            }
        }
    }
    (0..n).map(|i| a[i][i]).max_by(f64::total_cmp).filter(|v| v.is_finite())
}

impl World<'_> {
    /// 作用素の動く空間。宣言 $T:L^2[a,b]\to L^2[a,b]$ があればそれ、無ければ内積の行
    pub fn space_of(&self, name: &str) -> Result<(World<'_>, Domain), String> {
        let mut own = self.clone();
        if let Some((a, b)) = self.rooms.get(name) {
            own.inner = Some(Inner { names: ["f".into(), "g".into()], right: format!("@int(x,{a},{b})(f(x)g(x))"), line: String::new() });
        }
        if own.inner.is_none() {
            let t = crate::expand::screen_name(name);
            return Err(format!("{t} がどの空間の作用素かの行を足してください（例: ⟨f, g⟩ = ∫₀¹ f(x) g(x) dx か、{t} : L²[0, 1] → L²[0, 1]）"));
        }
        let d = own.domain().ok_or("内積の行が ∫ f(x) g(x) w(x) dx の形でないので、作用素のノルムは決められません")?;
        Ok((own, d))
    }

    /// $\lVert T\rVert$
    pub fn operator_norm(&self, name: &str) -> Result<Size, String> {
        let (own, d) = self.space_of(name)?;
        let size = own.size(name, &d);
        self.used.borrow_mut().extend(own.used.borrow().iter().cloned());
        self.used.borrow_mut().insert(name.into());
        self.near.set(self.near.get() || own.near.get());
        size
    }

    fn size(&self, name: &str, d: &Domain) -> Result<Size, String> {
        let m = self.maps.get(name).ok_or("内部エラー: 作用素の名前")?;
        let body = self.parse(&m.body, &[&m.f])?;
        let mut raw = Vec::new();
        split(&body, &m.f, &m.var, &Expr::Num(1.0), &mut raw)?;
        let env = Env { var: "x".into(), ..Env::default() };
        let exact = |e: &Expr| -> Result<Term, String> {
            // 作用素の変数を x に、積分の変数を t に
            let e = e.substitute(&|v| if v == m.var { Some(Expr::Var("x".into())) } else if v == "#t" { Some(Expr::Var(T.into())) } else { None });
            self.term_in(&self.lower(&e, &env)?, &["x", T])
        };
        let mut parts: Vec<Exact> = Vec::new();
        for p in &raw {
            match p {
                Piece::Point { m, k, u } => {
                    let (m, u) = (exact(m)?, exact(u)?);
                    match parts.iter_mut().find_map(|p| match p {
                        Exact::Point { m: n, k: j, u: v } if j == k && same(v, &u) => Some(n),
                        _ => None,
                    }) {
                        Some(n) => *n = expand(&add(vec![n.clone(), m])),
                        None => parts.push(Exact::Point { m, k: *k, u }),
                    }
                }
                Piece::Kernel { k, lo, hi } => {
                    let side = |e: &Expr| if e.infinity_sign().is_some() { Ok(None) } else { exact(e).map(Some) };
                    let (k, lo, hi) = (exact(k)?, side(lo)?, side(hi)?);
                    match parts.iter_mut().find_map(|p| match p {
                        Exact::Kernel { k, lo: a, hi: b } if agree(a, &lo) && agree(b, &hi) => Some(k),
                        _ => None,
                    }) {
                        Some(n) => *n = expand(&add(vec![n.clone(), k])),
                        None => parts.push(Exact::Kernel { k, lo, hi }),
                    }
                }
            }
        }
        parts.retain(|p| !vanish::vanishes(match p {
            Exact::Point { m, .. } => m,
            Exact::Kernel { k, .. } => k,
        }));
        if parts.is_empty() {
            return Ok(Size::Exact(Term::zero(), "どの f も 0 に写る".into()));
        }
        // f の値を使う点が、範囲の外に出ないか
        for p in &parts {
            let (a, b) = match p {
                Exact::Point { u, .. } if *u == x() => continue,
                Exact::Point { u, .. } => self.reach(u, d),
                Exact::Kernel { lo, hi, .. } => match (lo.as_ref().map_or(Some((f64::NEG_INFINITY, f64::NEG_INFINITY)), |t| self.reach(t, d)), hi.as_ref().map_or(Some((f64::INFINITY, f64::INFINITY)), |t| self.reach(t, d))) {
                    (Some(p), Some(q)) => Some((p.0.min(q.0), p.1.max(q.1))),
                    _ => None,
                },
            }
            .ok_or("f の値を使う点の動く範囲が分かりません")?;
            let (lo, hi) = self.ends(d);
            let near = 1e-9 * (1.0 + a.abs().min(b.abs()));
            if a < lo - near || b > hi + near {
                return Err(format!("f の値を、範囲 {} の外の点でも使っています", d.shown()));
            }
        }
        let rough: Vec<(&Term, u8)> = parts.iter().filter_map(|p| if let Exact::Point { m, k, u } = p { (*k > 0 || !uses(u, "x")).then_some((m, *k)) } else { None }).collect();
        if let [(_, k)] = rough.as_slice() {
            return Ok(Size::Infinite(if *k > 0 { "細かく振動する f で、導関数がいくらでも大きくなる".into() } else { "1 点の近くだけで大きい f で、その点の値がいくらでも大きくなる".into() }));
        }
        let known = match parts.as_slice() {
            [Exact::Point { m, k: 0, u }] => self.weighted(m, u, d),
            [Exact::Kernel { k, lo, hi }] => self.kernel(k, lo, hi, d)?,
            _ => None,
        };
        match known {
            Some(s) => Ok(s),
            None => self.trial(name, d, &parts),
        }
    }

    fn ends(&self, d: &Domain) -> (f64, f64) {
        let of = |t: &str, s: f64| end(t, self).and_then(|t| value(&t, self.params)).unwrap_or(s);
        (of(&d.lo, f64::NEG_INFINITY), of(&d.hi, f64::INFINITY))
    }

    /// 範囲の上での、式の下限と上限
    fn reach(&self, u: &Term, d: &Domain) -> Option<(f64, f64)> {
        if !uses(u, "x") {
            return value(u, self.params).map(|v| (v, v));
        }
        let (lo, hi) = self.ends(d);
        if *u == x() {
            return Some((lo, hi));
        }
        let top = |u: &Term| self.top(u, d).map(|t| t.map_or(Some(f64::INFINITY), |t| value(&t, self.params)));
        if let (Ok(Some(a)), Ok(Some(b))) = (top(&mul(vec![Term::int(-1), u.clone()])), top(u)) {
            return Some((-a, b));
        }
        let of = |op: &str| crate::equation::eval_constant_with(&format!("@{op}({},{})", engine(u), d.set()), self.params).ok().map(|v| v.0).filter(|v| !v.is_nan());
        Some((of("essinf")?, of("esssup")?))
    }

    /// 範囲の上での上限（∞ なら None）
    fn top(&self, u: &Term, d: &Domain) -> Result<Option<Term>, ()> {
        super::image::supremum(u, [end(&d.lo, self), end(&d.hi, self)], self.params)
    }

    /// $m(x)f(\varphi(x))$
    fn weighted(&self, m: &Term, u: &Term, d: &Domain) -> Option<Size> {
        let sup = |t: &Term| -> Option<Term> { crate::exact::evaluate_term(&format!("@esssup({},{})", engine(t), d.set()), self.params).ok().filter(|t| t.0.is_number()).map(|t| t.0) };
        let steady = !uses(m, "x");
        let absolute = call(Func::Abs, vec![m.clone()]);
        if *u == x() {
            let inner = if let Term::Fn(Func::Abs, v) = m { &v[0] } else { m };
            let how = |t: &str| format!("掛ける関数 |{}| の本質的な上限{t}", super::shown(inner));
            if steady {
                return Some(Size::Exact(vanish::simple(&absolute, &Default::default()), how("")));
            }
            // 上限の値を、幅のある所で取るか（場合分け・絶対値の無い式なら、取らない）
            let smooth = super::analytic(m);
            let how = how(if smooth { "。近づくだけで、ちょうどこの倍率になる f は無い" } else { "" });
            match self.top(&absolute, d) {
                Ok(Some(t)) => return Some(Size::Exact(t, how)),
                Ok(None) => return Some(Size::Infinite("掛ける関数が有界でない".into())),
                Err(()) => {}
            }
            if let Some(t) = sup(&absolute) {
                return Some(Size::Exact(t, how));
            }
            let text = format!("@esssup({},{})", engine(&absolute), d.set());
            let v = crate::equation::eval_constant_with(&text, self.params).ok()?.0;
            return Some(if v == f64::INFINITY { Size::Infinite("掛ける関数が有界でない".into()) } else if v.is_finite() { Size::Written(text, how) } else { return None });
        }
        // 単調な φ
        let slope = crate::exact::diff::diff(u, "x").ok()?;
        let (a, b) = self.reach(&slope, d)?;
        if a < 0.0 && b > 0.0 {
            return None;
        }
        let at = crate::exact::diff::subst_checked(&d.weight, "x", u).ok()?;
        let ratio = div(mul(vec![m.clone(), m.clone(), d.weight.clone()]), mul(vec![Term::int(if a < 0.0 { -1 } else { 1 }), at, slope]));
        let ratio = vanish::simple(&expand(&ratio), &Default::default());
        let how = "変数を替えて、伸ばす倍率の上限".to_string();
        let t = if uses(&ratio, "x") {
            match self.top(&ratio, d) {
                Ok(Some(t)) => Some(t),
                Ok(None) => return Some(Size::Infinite("変数を替えたときの倍率が有界でない".into())),
                Err(()) => sup(&ratio),
            }
        } else {
            Some(ratio.clone())
        };
        if let Some(t) = t {
            return Some(Size::Exact(vanish::simple(&pow(t, Term::rat(1, 2)), &Default::default()), how));
        }
        let text = format!("sqrt(@esssup({},{}))", engine(&ratio), d.set());
        let v = crate::equation::eval_constant_with(&text, self.params).ok()?.0;
        if v == f64::INFINITY { Some(Size::Infinite("変数を替えたときの倍率が有界でない".into())) } else { v.is_finite().then_some(Size::Written(text, how)) }
    }

    /// 積分の作用素
    fn kernel(&self, k: &Term, lo: &Option<Term>, hi: &Option<Term>, d: &Domain) -> Result<Option<Size>, String> {
        let (a, b) = (end(&d.lo, self), end(&d.hi, self));
        let at = |t: &Option<Term>, e: &Option<Term>| t.is_some() && agree(t, e);
        let moving = Some(x());
        if let (Some(p), Some(q), true) = (&a, &b, d.plain()) {
            let steady = !uses(k, "x") && !uses(k, T);
            if steady && (at(lo, &a) && *hi == moving || at(hi, &b) && *lo == moving) {
                let size = mul(vec![Term::rat(2, 1), pow(Term::Atom(Atom::Pi), Term::int(-1)), call(Func::Abs, vec![k.clone()]), sub(q.clone(), p.clone())]);
                return Ok(Some(Size::Exact(vanish::simple(&expand(&size), &Default::default()), "T*T の最大の固有値の平方根。4 分の 1 周期の余弦か正弦で届く".into())));
            }
        }
        if !(agree(lo, &a) && agree(hi, &b)) {
            return Ok(None);
        }
        let Some(parts) = apart(k) else { return Ok(None) };
        let n = parts.len();
        let one = Term::one();
        let mean = |f: &Term, w: &Term| -> Result<Term, String> {
            let t = expand(&mul(vec![f.clone(), w.clone()]));
            self.number(&crate::parser::parse(&format!("@int(x,{},{})({})", d.lo, d.hi, engine(&t))).map_err(|e| e.to_string())?)
        };
        let us: Vec<Term> = parts.iter().map(|p| p.0.clone()).collect();
        let vs: Vec<Term> = parts.iter().map(|p| crate::exact::diff::subst(&p.1, T, &x())).collect();
        let low = div(one, d.weight.clone());
        let table = |f: &[Term], w: &Term| -> Result<Vec<Vec<Term>>, String> { f.iter().map(|p| f.iter().map(|q| mean(&mul(vec![p.clone(), q.clone()]), w)).collect()).collect() };
        let (Ok(gu), Ok(gv)) = (table(&us, &d.weight), table(&vs, &low)) else { return Ok(None) };
        let how = || format!("核が {n} 個の積の和なので、{n} 次元の行列の最大の特異値");
        // gu·gv の最大の固有値
        let m = |i: usize, j: usize| add((0..n).map(|r| mul(vec![gu[i][r].clone(), gv[r][j].clone()])).collect());
        let root = |t: Term| vanish::simple(&pow(vanish::simple(&expand(&t), &Default::default()), Term::rat(1, 2)), &Default::default());
        Ok(match n {
            1 => Some(Size::Exact(root(m(0, 0)), "核が 1 つの積 u(x)v(t) なので ‖u‖‖v‖".into())),
            2 => {
                let trace = add(vec![m(0, 0), m(1, 1)]);
                let det = sub(mul(vec![m(0, 0), m(1, 1)]), mul(vec![m(0, 1), m(1, 0)]));
                let inside = vanish::simple(&expand(&sub(mul(vec![trace.clone(), trace.clone()]), mul(vec![Term::int(4), det]))), &Default::default());
                Some(Size::Exact(root(div(add(vec![trace, pow(inside, Term::rat(1, 2))]), Term::int(2))), how()))
            }
            _ => {
                let of = |g: &[Vec<Term>]| -> Option<Vec<Vec<f64>>> { g.iter().map(|r| r.iter().map(|t| value(t, self.params)).collect()).collect() };
                let (Some(gu), Some(gv)) = (of(&gu), of(&gv)) else { return Ok(None) };
                // gu·gv の固有値 = gv·gu·gv を gv で測ったもの
                let prod = |a: &[Vec<f64>], b: &[Vec<f64>]| -> Vec<Vec<f64>> { (0..n).map(|i| (0..n).map(|j| (0..n).map(|r| a[i][r] * b[r][j]).sum()).collect()).collect() };
                largest(&prod(&prod(&gv, &gu), &gv), &gv).filter(|v| *v > 0.0).and_then(|v| {
                    self.near.set(true);
                    crate::exact::num::rat_of_literal((v.sqrt() * 1e10).round() / 1e10).map(|r| Size::Exact(Term::Num(r), how()))
                })
            }
        })
    }

    /// 多項式を入れて、下からの見積もり。核だけなら、上からも
    fn trial(&self, name: &str, d: &Domain, parts: &[Exact]) -> Result<Size, String> {
        const OPEN: &str = "この作用素のノルムは決められません";
        let (lo, hi) = self.ends(d);
        // 終わりの無い範囲では、小さくなる因子を付ける
        let tail = match (lo.is_finite(), hi.is_finite(), d.plain()) {
            (true, false, true) => pow(Term::Atom(Atom::E), mul(vec![Term::int(-1), x()])),
            (false, true, true) => pow(Term::Atom(Atom::E), x()),
            (false, false, true) => pow(Term::Atom(Atom::E), mul(vec![Term::rat(-1, 2), x(), x()])),
            _ => Term::one(),
        };
        let mut pairs: Vec<(Term, Term)> = Vec::new();
        for i in 0..TRIAL {
            let f = mul(vec![pow(x(), Term::int(i as i64)), tail.clone()]);
            let Ok(g) = self.apply(name, &f) else { break };
            pairs.push((f, g));
        }
        let table = |pick: &dyn Fn(&(Term, Term)) -> &Term| -> Option<Vec<Vec<f64>>> {
            pairs.iter().map(|p| pairs.iter().map(|q| self.product(pick(p), pick(q)).ok().and_then(|t| value(&t, self.params))).collect()).collect()
        };
        let below = (!pairs.is_empty()).then(|| largest(&table(&|p| &p.1)?, &table(&|p| &p.0)?)).flatten();
        let below = below.filter(|v| *v >= 0.0).ok_or(OPEN)?.sqrt();
        // 丸めの分だけ下げてから、6 桁で切り捨てる
        let below = ((below * (1.0 - 1e-7)) * 1e6).floor() / 1e6;
        let above = match parts {
            [Exact::Kernel { k, lo, hi }] => {
                let square = mul(vec![k.clone(), k.clone(), d.weight.clone(), div(Term::one(), crate::exact::diff::subst(&d.weight, "x", &Term::Sym(T.into())))]);
                let text = format!("@int(x,{},{})(@int({T},{},{})({}))", d.lo, d.hi, lo.as_ref().map_or("-∞".into(), engine), hi.as_ref().map_or("∞".into(), engine), engine(&expand(&square)));
                crate::exact::evaluate_term(&text, self.params).ok().and_then(|t| value(&t.0, self.params)).filter(|v| *v > 0.0).map(|v| (v.sqrt() * (1.0 + 1e-9) * 1e6).ceil() / 1e6)
            }
            _ => None,
        };
        Ok(Size::Between(below, above))
    }
}
