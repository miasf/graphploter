//! 2 変数の関数の劣微分 $\partial f(p)=\{s\mid f(v)\ge f(p)+s\cdot(v-p)\ (\forall v)\}$（文書 41 の CG7）。値は平面の凸な集合。
//!
//! 数を並べて調べるのではなく、凸な関数の計算の規則だけで決める（全平面で実数の値を取る凸関数では、和・正の数倍・最大の規則が等号で成り立つ）:
//!
//! - 1 次式は傾き 1 つ。なめらかな凸関数（ヘッセ行列がすべての点で半正定値と示せるもの）は $\{\nabla f(p)\}$
//! - $\lvert u\rvert$（$u$ は 1 次式）は、$u(p)=0$ なら線分 $[-\nabla u,\nabla u]$。$\max$ は、$p$ で最大になっているものの集合の凸包
//! - 和は集合どうしの和、正の数倍は数倍、$e^u$・$u^k$（$u\ge0$）は合成の規則
//! - $\sqrt q$（$q\ge0$ は 2 次式）は、$q(p)=0$ なら楕円（$\sqrt{x^2+y^2}$ なら単位円板）
//!
//! 凸だと示せないときは、(1) ある向きで左の傾きが右の傾きより大きければ空、(2) なめらかなら、$\nabla f(p)$ の平面が支えるかを文の判定で決める。
//! どれでも決まらなければ断る

use super::{limit_of, not_above, Edge, Sheet};
use crate::exact::diff::{diff, subst};
use crate::exact::latex::to_engine;
use crate::exact::term::{add, mul, neg, sub, Atom, Term};
use crate::exact::values::real_sign;
use crate::functions::Func;

type Slope = [Term; 2];

/// 劣微分の形
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    /// 頂点（左回り。1 つなら点、2 つなら線分）
    Hull(Vec<Slope>),
    /// 中心 `c` の楕円 $\{c+s\mid s^{\mathsf T}Q^{-1}s\le1\}$（`q` は $Q$ の成分 11, 12, 22）
    Oval { c: Slope, q: [Term; 3] },
    Empty,
}

pub(super) fn float(t: &Term) -> Option<f64> {
    crate::exact::ball::eval(t, 80).ok().map(|v| v.to_f64().0).filter(|v| v.is_finite())
}

fn free(t: &Term) -> bool {
    !crate::exact::solve::contains(t, "x") && !crate::exact::solve::contains(t, "y")
}

fn zero(t: &Term) -> Option<bool> {
    if t.is_zero() { Some(true) } else { crate::exact::ball::is_zero(t, &mut Vec::new()) }
}

/// 全平面でなめらかな式か（[`super::distribution::entire`] の 2 変数の版）
pub(super) fn smooth(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(smooth),
        Term::Pow(b, e) => {
            free(t) && !t.has_division_by_zero()
                || smooth(b) && e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k >= crate::exact::num::Int::ZERO)
                || matches!(**b, Term::Atom(Atom::E)) && smooth(e)
        }
        Term::Fn(f, v) => free(t) || matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan) && v.iter().all(smooth),
        _ => false,
    }
}

struct Reader<'a> {
    p: Slope,
    sheet: &'a Sheet<'a>,
}

impl Reader<'_> {
    fn at(&self, t: &Term) -> Option<Term> {
        let v = subst(&subst(t, "x", &self.p[0]), "y", &self.p[1]);
        (super::real(&v) && !v.has_division_by_zero()).then_some(v)
    }

    fn slope(&self, t: &Term) -> Option<Slope> {
        Some([self.at(&diff(t, "x").ok()?)?, self.at(&diff(t, "y").ok()?)?])
    }

    /// 1 次式の傾き
    fn affine(&self, t: &Term) -> Option<Slope> {
        let d = [diff(t, "x").ok()?, diff(t, "y").ok()?];
        (d.iter().all(free) && d.iter().all(super::real)).then_some(d)
    }

    fn always(&self, text: &str) -> Option<bool> {
        super::subgradient::always(&format!("@forall(x) @forall(y) {text}"), self.sheet)
    }

    /// なめらかな関数が、全平面で凸か
    fn convex(&self, t: &Term) -> Option<bool> {
        let (dx, dy) = (diff(t, "x").ok()?, diff(t, "y").ok()?);
        let [a, b, c] = [diff(&dx, "x").ok()?, diff(&dx, "y").ok()?, diff(&dy, "y").ok()?];
        let whole = sub(mul(vec![a.clone(), c.clone()]), mul(vec![b.clone(), b]));
        let mut out = Some(true);
        for e in [a, c, whole] {
            let sure = if free(&e) { real_sign(&e).map(|s| s >= 0).or(zero(&e).filter(|z| *z)) } else { self.always(&format!("{}>=0", to_engine(&e))) };
            match sure {
                Some(true) => {}
                Some(false) => return Some(false),
                None => out = None,
            }
        }
        out
    }

    /// 0 以上の値だけを取ると、形から分かるか
    fn positive(t: &Term) -> bool {
        match t {
            Term::Fn(Func::Abs, _) => true,
            Term::Add(v) | Term::Mul(v) => v.iter().all(Self::positive),
            Term::Pow(b, e) => matches!(**b, Term::Atom(Atom::E)) || Self::positive(b) || e.as_rat().and_then(crate::exact::num::as_int).is_some_and(|k| k.clone() % crate::exact::num::Int::from(2) == crate::exact::num::Int::ZERO),
            t => t.is_number() && real_sign(t).is_some_and(|s| s >= 0),
        }
    }

    /// 凸な関数の劣微分。凸だと示せなければ `None`
    fn rule(&self, t: &Term) -> Option<Shape> {
        if let Some(d) = self.affine(t) {
            return Some(Shape::Hull(vec![d]));
        }
        if smooth(t) && self.convex(t) == Some(true) {
            return Some(Shape::Hull(vec![self.slope(t)?]));
        }
        match t {
            Term::Add(v) => {
                // なめらかな項はまとめて（x² + 2xy + y² は、まとめて凸）
                let (smooth, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(smooth);
                let mut parts = Vec::new();
                if smooth.len() > 1 && !rest.is_empty() {
                    let whole = add(smooth.clone());
                    match self.rule(&whole) {
                        Some(s) => parts.push(s),
                        None => return None,
                    }
                } else {
                    for t in &smooth {
                        parts.push(self.rule(t)?);
                    }
                }
                for t in &rest {
                    parts.push(self.rule(t)?);
                }
                parts.into_iter().map(Some).reduce(|a, b| plus(a?, b?))?
            }
            Term::Mul(v) => {
                let (c, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(free);
                let c = mul(c);
                if real_sign(&c)? <= 0 || rest.is_empty() || c.is_one() {
                    return None;
                }
                Some(times(&c, self.rule(&mul(rest))?))
            }
            Term::Fn(Func::Abs, a) => {
                let d = self.affine(&a[0])?;
                let v = self.at(&a[0])?;
                let minus = d.clone().map(neg);
                Some(Shape::Hull(match zero(&v)? {
                    true => vec![minus, d],
                    false => vec![if real_sign(&v)? > 0 { d } else { minus }],
                }))
            }
            Term::Fn(Func::Max, a) => {
                let mut best: Option<(Term, Vec<Slope>)> = None;
                for u in a {
                    let Shape::Hull(own) = self.rule(u)? else { return None };
                    let v = self.at(u)?;
                    best = Some(match best {
                        None => (v, own),
                        Some((b, mut all)) => match real_sign(&sub(v.clone(), b.clone())).or(zero(&sub(v.clone(), b.clone())).filter(|z| *z).map(|_| 0))? {
                            0 => { all.extend(own); (b, all) }
                            s if s > 0 => (v, own),
                            _ => (b, all),
                        },
                    });
                }
                hull(best?.1).map(Shape::Hull)
            }
            Term::Pow(b, u) if matches!(**b, Term::Atom(Atom::E)) => Some(times(&self.at(t)?, self.rule(u)?)),
            Term::Pow(b, e) if e.as_rat() == Term::rat(1, 2).as_rat() => self.root(b),
            Term::Pow(b, e) => {
                let k = e.as_rat().and_then(crate::exact::num::as_int).filter(|k| *k >= crate::exact::num::Int::from(2))?;
                if !Self::positive(b) {
                    return None;
                }
                let c = mul(vec![Term::Num(crate::exact::num::Rat::from(k.clone())), crate::exact::term::pow(self.at(b)?, Term::Num(crate::exact::num::Rat::from(k - crate::exact::num::Int::from(1))))]);
                let own = self.rule(b)?;
                if zero(&c)? { Some(Shape::Hull(vec![[Term::zero(), Term::zero()]])) } else { Some(times(&c, own)) }
            }
            _ => None,
        }
    }

    /// $\sqrt q$（q は 2 次式）
    fn root(&self, q: &Term) -> Option<Shape> {
        let (dx, dy) = (diff(q, "x").ok()?, diff(q, "y").ok()?);
        let half = |t: Term| mul(vec![Term::rat(1, 2), t]);
        let [a, b, c] = [half(diff(&dx, "x").ok()?), half(diff(&dx, "y").ok()?), half(diff(&dy, "y").ok()?)];
        if ![&a, &b, &c].iter().all(|t| free(t)) {
            return None;
        }
        let whole = sub(mul(vec![a.clone(), c.clone()]), mul(vec![b.clone(), b.clone()]));
        let sign = |t: &Term| if zero(t) == Some(true) { Some(0) } else { real_sign(t) };
        if sign(&a)? < 0 || sign(&c)? < 0 || sign(&whole)? < 0 || self.always(&format!("{}>=0", to_engine(q))) != Some(true) {
            return None;
        }
        let v = self.at(q)?;
        if !zero(&v)? {
            let by = mul(vec![Term::rat(1, 2), crate::exact::term::pow(v, Term::rat(-1, 2))]);
            return Some(times(&by, Shape::Hull(vec![self.slope(q)?])));
        }
        // q ≥ 0 で q(p) = 0 なので、p は q のいちばん低い点で、q = (v − p)ᵀQ(v − p)
        if sign(&whole)? > 0 {
            return Some(Shape::Oval { c: [Term::zero(), Term::zero()], q: [a, b, c] });
        }
        let root = |t: &Term| crate::exact::term::pow(t.clone(), Term::rat(1, 2));
        let end = [root(&a), if sign(&b)? < 0 { neg(root(&c)) } else { root(&c) }];
        hull(vec![end.clone().map(neg), end]).map(Shape::Hull)
    }

    /// ある向きで、左の傾きが右の傾きより大きいか（支える平面があれば、その向きの直線も支えるので、空だと分かる）
    fn broken(&self, body: &str) -> bool {
        let [a, b] = self.p.clone().map(|t| to_engine(&t));
        [("1", "0"), ("0", "1"), ("1", "1"), ("1", "(-1)")].iter().any(|(u, v)| {
            let along = |t: &str| format!("@at({body},x,(({a})+({u})*({t})),y,(({b})+({v})*({t})))");
            let quotient = format!("(({})-({}))/(x)", along("x"), along("0"));
            match (limit_of(&quotient, "0", -1, self.sheet), limit_of(&quotient, "0", 1, self.sheet)) {
                (Edge::At(l), Edge::At(r)) => not_above(&l, &r) == Some(false),
                (Edge::Up, Edge::At(_) | Edge::Down) | (Edge::At(_), Edge::Down) => true,
                _ => false,
            }
        })
    }
}

/// 集合どうしの和
fn plus(a: Shape, b: Shape) -> Option<Shape> {
    let moved = |s: &Slope, t: &Slope| [add(vec![s[0].clone(), t[0].clone()]), add(vec![s[1].clone(), t[1].clone()])];
    match (a, b) {
        (Shape::Hull(a), Shape::Hull(b)) => hull(a.iter().flat_map(|s| b.iter().map(|t| moved(s, t)).collect::<Vec<_>>()).collect()).map(Shape::Hull),
        (Shape::Oval { c, q }, Shape::Hull(v)) | (Shape::Hull(v), Shape::Oval { c, q }) => match v.as_slice() {
            [s] => Some(Shape::Oval { c: moved(&c, s), q }),
            _ => None,
        },
        _ => None,
    }
}

/// 正の数倍
fn times(k: &Term, s: Shape) -> Shape {
    let go = |t: Term| mul(vec![k.clone(), t]);
    match s {
        Shape::Hull(v) => Shape::Hull(v.into_iter().map(|p| p.map(go)).collect()),
        Shape::Oval { c, q } => Shape::Oval { c: c.map(go), q: q.map(|t| mul(vec![k.clone(), k.clone(), t])) },
        Shape::Empty => Shape::Empty,
    }
}

/// 点の凸包（左回り）。向きは厳密に比べる。決まらなければ `None`
fn hull(points: Vec<Slope>) -> Option<Vec<Slope>> {
    let sign = |t: &Term| if zero(t) == Some(true) { Some(0) } else { real_sign(t) };
    let mut v: Vec<(Slope, [f64; 2])> = Vec::new();
    for p in points {
        let f = [float(&p[0])?, float(&p[1])?];
        let mut seen = false;
        for (q, _) in &v {
            seen |= sign(&sub(p[0].clone(), q[0].clone()))? == 0 && sign(&sub(p[1].clone(), q[1].clone()))? == 0;
        }
        if !seen {
            v.push((p, f));
        }
    }
    if v.len() < 3 {
        v.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]).then(a.1[1].total_cmp(&b.1[1])));
        return Some(v.into_iter().map(|p| p.0).collect());
    }
    v.sort_by(|a, b| {
        // 同じ横の座標は、丸めた数でなく等しいかで
        let same = zero(&sub(a.0[0].clone(), b.0[0].clone())) == Some(true);
        if same { a.1[1].total_cmp(&b.1[1]) } else { a.1[0].total_cmp(&b.1[0]) }
    });
    let turn = |a: &Slope, b: &Slope, c: &Slope| {
        let d = |p: &Slope, q: &Slope, k: usize| sub(p[k].clone(), q[k].clone());
        sign(&sub(mul(vec![d(b, a, 0), d(c, a, 1)]), mul(vec![d(b, a, 1), d(c, a, 0)])))
    };
    let half = |list: &[Slope]| -> Option<Vec<Slope>> {
        let mut out: Vec<Slope> = Vec::new();
        for p in list {
            while out.len() >= 2 && turn(&out[out.len() - 2], &out[out.len() - 1], p)? <= 0 {
                out.pop();
            }
            out.push(p.clone());
        }
        out.pop();
        Some(out)
    };
    let mut list: Vec<Slope> = v.into_iter().map(|p| p.0).collect();
    let mut out = half(&list)?;
    list.reverse();
    out.extend(half(&list)?);
    Some(out)
}

/// 劣微分。`body` は x, y の式の文
pub(super) fn slopes(name: &str, p: Slope, sheet: &Sheet) -> Result<Shape, String> {
    let shown = crate::expand::screen_name(name.trim_matches(['{', '}']));
    let unread = || format!("{shown} の値が、x, y の実数の式として決まりません");
    let r = Reader { p, sheet };
    let body = format!("{name}(x,y)");
    let t = crate::exact::vanish::term(&body, sheet.params).map_err(|_| unread())?.0;
    let t = crate::exact::vanish::at_sliders(&t, sheet.params).unwrap_or(t);
    r.at(&t).ok_or_else(unread)?;
    if let Some(s) = r.rule(&t) {
        return Ok(s);
    }
    if r.broken(&body) {
        return Ok(Shape::Empty);
    }
    if smooth(&t) {
        let d = r.slope(&t).ok_or_else(unread)?;
        let v = r.at(&t).ok_or_else(unread)?;
        let [a, b] = r.p.clone().map(|t| to_engine(&t));
        match r.always(&format!("{body}>=({})+({})*(x-({a}))+({})*(y-({b}))", to_engine(&v), to_engine(&d[0]), to_engine(&d[1]))) {
            Some(true) => return Ok(Shape::Hull(vec![d])),
            Some(false) => return Ok(Shape::Empty),
            None => {}
        }
    }
    Err(format!("{shown} が凸だと示せず、支持超平面をすべては決められませんでした（|1 次式|・max・√(2 次式)・なめらかな凸関数の、和と正の数倍で書いた {shown} なら計算できます）"))
}

/// 集合の文（変数 x, y）
pub(super) fn text(s: &Shape) -> String {
    let n = |t: &Term| to_engine(t);
    match s {
        Shape::Empty => "∅".into(),
        Shape::Hull(v) if v.len() == 1 => format!("⦃({},{})⦄", n(&v[0][0]), n(&v[0][1])),
        Shape::Hull(v) if v.len() == 2 => {
            let d = [sub(v[1][0].clone(), v[0][0].clone()), sub(v[1][1].clone(), v[0][1].clone())];
            if zero(&d[0]) == Some(true) {
                return format!("⦃(x,y)∣x={},{}<=y<={}⦄", n(&v[0][0]), n(&v[0][1]), n(&v[1][1]));
            }
            if zero(&d[1]) == Some(true) {
                return format!("⦃(x,y)∣y={},{}<=x<={}⦄", n(&v[0][1]), n(&v[0][0]), n(&v[1][0]));
            }
            let m = crate::exact::term::div(d[1].clone(), d[0].clone());
            let c = sub(v[0][1].clone(), mul(vec![m.clone(), v[0][0].clone()]));
            format!("⦃(x,y)∣y=({})*x+({}),{}<=x<={}⦄", n(&m), n(&c), n(&v[0][0]), n(&v[1][0]))
        }
        Shape::Hull(v) => {
            let edges = (0..v.len()).map(|k| {
                let (a, b) = (&v[k], &v[(k + 1) % v.len()]);
                let d = [sub(b[0].clone(), a[0].clone()), sub(b[1].clone(), a[1].clone())];
                // 左回りなので、内側は辺の左: dx (y − a₂) ≥ dy (x − a₁)
                if zero(&d[0]) == Some(true) {
                    return format!("x{}{}", if real_sign(&d[1]) == Some(1) { "<=" } else { ">=" }, n(&a[0]));
                }
                if zero(&d[1]) == Some(true) {
                    return format!("y{}{}", if real_sign(&d[0]) == Some(1) { ">=" } else { "<=" }, n(&a[1]));
                }
                let m = crate::exact::term::div(d[1].clone(), d[0].clone());
                let c = sub(a[1].clone(), mul(vec![m.clone(), a[0].clone()]));
                format!("y{}({})*x+({})", if real_sign(&d[0]) == Some(1) { ">=" } else { "<=" }, n(&m), n(&c))
            });
            format!("⦃(x,y)∣{}⦄", edges.collect::<Vec<_>>().join(","))
        }
        Shape::Oval { c, q: [a, b, d] } => {
            let (u, v) = (format!("(x-({}))", n(&c[0])), format!("(y-({}))", n(&c[1])));
            let (u, v) = (if c[0].is_zero() { "x".into() } else { u }, if c[1].is_zero() { "y".into() } else { v });
            if a == d && zero(b) == Some(true) {
                return format!("⦃(x,y)∣{u}^(2)+{v}^(2)<={}⦄", n(a));
            }
            let whole = sub(mul(vec![a.clone(), d.clone()]), mul(vec![b.clone(), b.clone()]));
            format!("⦃(x,y)∣({})*{u}^(2)-2*({})*{u}*{v}+({})*{v}^(2)<={}⦄", n(d), n(b), n(a), n(&whole))
        }
    }
}

/// 注に書く形
pub(super) fn shown(s: &Shape) -> String {
    let n = |t: &Term| crate::exact::plain::text(t).unwrap_or_else(|| to_engine(t));
    let point = |p: &Slope| format!("({}, {})", n(&p[0]), n(&p[1]));
    match s {
        Shape::Empty => "∅（空）".into(),
        Shape::Hull(v) => match v.as_slice() {
            [p] => format!("{{{}}}", point(p)),
            [p, q] => format!("{} と {} を結ぶ線分", point(p), point(q)),
            v => {
                // 軸に沿った長方形は、区間の積で
                let ends = |k: usize| {
                    let mut all: Vec<&Term> = Vec::new();
                    for p in v {
                        if !all.iter().any(|t| zero(&sub((*t).clone(), p[k].clone())) == Some(true)) {
                            all.push(&p[k]);
                        }
                    }
                    all.sort_by(|a, b| float(a).unwrap_or(0.0).total_cmp(&float(b).unwrap_or(0.0)));
                    if let [l, h] = all.as_slice() { Some(format!("[{}, {}]", n(l), n(h))) } else { None }
                };
                match (v.len(), ends(0), ends(1)) {
                    (4, Some(a), Some(b)) => format!("{a} × {b}"),
                    _ => format!("頂点 {} の {} 角形（中も）", v.iter().map(point).collect::<Vec<_>>().join("・"), v.len()),
                }
            }
        },
        Shape::Oval { c, q: [a, b, d] } if a == d && zero(b) == Some(true) => format!("中心 {}・半径 {} の円板", point(c), n(&crate::exact::term::pow(a.clone(), Term::rat(1, 2)))),
        Shape::Oval { c, .. } => format!("中心 {} の楕円（中も）", point(c)),
    }
}
