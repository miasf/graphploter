//! 穴のある範囲（文書 39 の WF8）: 平面・空間・$\mathbb R^n$・区間の直積から、点・円板・箱・直線・球を抜いた範囲と、その $\dim H^k_{\mathrm{dR}}$。
//!
//! 図形の名前では見分けず、条件の式（座標の 2 次まで）だけで決める:
//!
//! - 範囲は「残す条件（$h>0$ の形。どれも満たす）」と「抜いた集合」の並び。$x^2+y^2>1$ のように、満たさない点の集まりが凸になる条件は、抜いた集合に直す
//! - 抜いた集合 1 つは、座標ごとの区間と、軸のそろった楕円体の直積（点・線分・箱・円板・円柱・座標軸に平行な直線）か、斜めの平らな集合（1 次の等式の解）
//! - どれも閉じた凸集合で、互いに離れていれば、アレクサンダーの双対で次元が決まる: 何の向きにも無限に伸びない方向を $m$ 個残す集合
//!   （点なら $m=0$、直線なら $m=1$）1 つにつき、$H^{n-1-m}$ が 1 増える。半直線のように片側だけ無限なら、増えない
//! - 重なり・触れ合いは式のまま（正確な符号で）調べ、決められなければ [`Err`]。近い数だから離れているとは言わない
//!
//! 係数が定義される点すべて（[`Place::natural`]）も同じ形で持つ。「式 $g$ が範囲のどの点でも 0 でない」の確かめ（[`Place::sign`]）は、
//! 平方完成か、範囲の条件との 1 次の組み合わせで示せたときだけ言う

use std::collections::BTreeMap;

use super::chains::{number, plainly, put, tidy, uses};
use super::integral::{bare, conjuncts, names_of, split_member};
use super::read::{Book, Text};
use crate::exact::diff::diff;
use crate::exact::num;
use crate::exact::term::{self, Term};
use crate::functions::Func;
use crate::parser::{Rel, Tok};

/// 座標の数の上限（$\dim H^k$ を並べるだけなので、これより多い次元は断る）
const WIDE: usize = 16;

const DEEP: usize = 12;

/// 範囲に読めない書き方の誤り
pub(super) const KINDS: &str = "この範囲の形は、まだ扱えません（ℝ^n・区間の直積・円板の中から、点・円板・箱・直線・球を抜いた範囲で書いてください）";

fn sym(v: &str) -> Term {
    Term::Sym(v.into())
}

/// 整理した和（数だけならそのまま足す）
fn sum(v: Vec<Term>) -> Term {
    tidy(&term::add(v))
}

fn prod(v: Vec<Term>) -> Term {
    tidy(&term::mul(v))
}

fn minus(a: &Term, b: &Term) -> Term {
    sum(vec![a.clone(), term::neg(b.clone())])
}

/// 数の式の符号（決められなければ None）
pub(super) fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    if let Term::Num(q) = t {
        return Some(num::sign(q));
    }
    let v = number(t)?;
    if v.abs() > 1e-25 {
        return Some(if v > 0.0 { 1 } else { -1 });
    }
    tidy(t).is_zero().then_some(0)
}

// ---------------------------------------------------------------------------
// 2 次式
// ---------------------------------------------------------------------------

/// $\sum a_{ij}x_ix_j+\sum b_ix_i+c$（$a$ は対称。係数は数）
#[derive(Debug, Clone)]
struct Quad {
    a: Vec<Vec<Term>>,
    b: Vec<Term>,
    c: Term,
}

/// 平方完成 $\sum d_k\ell_k^2+\text{(1 次)}+c$
struct Squares {
    /// 係数と、1 次式 $\ell_k$（係数の並び・定数）
    parts: Vec<(Term, Vec<Term>, Term)>,
    line: Vec<Term>,
    rest: Term,
    /// $xy$ のように、平方の無い積が残った
    crossed: bool,
}

fn quad(g: &Term, names: &[String]) -> Option<Quad> {
    let zero: Vec<(String, Term)> = names.iter().map(|v| (v.clone(), Term::zero())).collect();
    let half = Term::rat(1, 2);
    let mut a = Vec::new();
    let mut b = Vec::new();
    for v in names {
        if !uses(g, v) {
            a.push(vec![Term::zero(); names.len()]);
            b.push(Term::zero());
            continue;
        }
        let first = tidy(&diff(g, v).ok()?);
        let row = names.iter().map(|w| if uses(&first, w) { Some(prod(vec![half.clone(), tidy(&diff(&first, w).ok()?)])).filter(Term::is_number) } else { Some(Term::zero()) }).collect::<Option<Vec<_>>>()?;
        a.push(row);
        b.push(put(&first, &zero));
    }
    let c = put(g, &zero);
    let ok = c.is_number() && !c.has_division_by_zero() && b.iter().all(|t| t.is_number() && !t.has_division_by_zero());
    ok.then_some(Quad { a, b, c })
}

impl Quad {
    fn negated(&self) -> Quad {
        let n = |t: &Term| tidy(&term::neg(t.clone()));
        Quad { a: self.a.iter().map(|r| r.iter().map(n).collect()).collect(), b: self.b.iter().map(n).collect(), c: n(&self.c) }
    }

    fn linear(&self) -> bool {
        self.a.iter().flatten().all(Term::is_zero)
    }

    fn diagonal(&self) -> bool {
        self.a.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, t)| i == j || t.is_zero()))
    }

    fn squares(&self) -> Option<Squares> {
        let n = self.b.len();
        let Quad { mut a, mut b, mut c } = self.clone();
        let mut parts = Vec::new();
        loop {
            let mut pivot = None;
            for (i, r) in a.iter().enumerate() {
                if sign(&r[i])? != 0 {
                    pivot = Some(i);
                    break;
                }
            }
            let Some(i) = pivot else { break };
            let d = a[i][i].clone();
            let l: Vec<Term> = (0..n).map(|j| tidy(&term::div(a[i][j].clone(), d.clone()))).collect();
            let l0 = tidy(&term::div(b[i].clone(), term::mul(vec![Term::int(2), d.clone()])));
            for j in 0..n {
                for k in 0..n {
                    a[j][k] = minus(&a[j][k], &term::mul(vec![d.clone(), l[j].clone(), l[k].clone()]));
                }
                b[j] = minus(&b[j], &term::mul(vec![Term::int(2), d.clone(), l[j].clone(), l0.clone()]));
            }
            c = minus(&c, &term::mul(vec![d.clone(), l0.clone(), l0.clone()]));
            parts.push((d, l, l0));
        }
        Some(Squares { parts, line: b, rest: c, crossed: a.iter().flatten().any(|t| !t.is_zero()) })
    }

    /// $\mathbb R^n$ の上の下限（−∞ なら `Some(None)`）
    fn lowest(&self) -> Option<Option<Term>> {
        let s = self.squares()?;
        let mut up = !s.crossed && s.line.iter().all(Term::is_zero);
        for p in &s.parts {
            up &= sign(&p.0)? > 0;
        }
        Some(up.then_some(s.rest))
    }
}

/// 平方の和 = 0 の点の集まり（平らな集合）を決める 1 次の等式。平方の和でなければ None
fn flat_of(g: &Term, names: &[String]) -> Option<Vec<Term>> {
    let q = quad(g, names)?;
    if q.linear() {
        return (!q.b.iter().all(Term::is_zero)).then(|| vec![g.clone()]);
    }
    let s = q.squares()?;
    let signs = s.parts.iter().map(|p| sign(&p.0)).collect::<Option<Vec<_>>>()?;
    if s.crossed || !s.rest.is_zero() || s.line.iter().any(|t| !t.is_zero()) || signs.iter().any(|x| *x != signs[0]) {
        return None;
    }
    Some(s.parts.iter().map(|(_, l, l0)| sum(l.iter().zip(names).map(|(c, v)| term::mul(vec![c.clone(), sym(v)])).chain([l0.clone()]).collect())).collect())
}

/// 1 次の等式の組を解く: 解いた文字と式（残りの文字の 1 次式）。解が無ければ `Some(None)`、1 次でなければ None
fn solved(eqs: &[Term], names: &[String]) -> Option<Option<Vec<(String, Term)>>> {
    let mut out: Vec<(String, Term)> = Vec::new();
    for e in eqs {
        let e = put(e, &out);
        let q = quad(&e, names).filter(Quad::linear)?;
        let Some(k) = (0..names.len()).find(|k| !q.b[*k].is_zero()) else {
            if sign(&q.c)? != 0 {
                return Some(None);
            }
            continue;
        };
        let right = tidy(&term::sub(sym(&names[k]), term::div(e, q.b[k].clone())));
        let with = [(names[k].clone(), right.clone())];
        out.iter_mut().for_each(|(_, t)| *t = put(t, &with));
        out.push((names[k].clone(), right));
    }
    Some(Some(out))
}

// ---------------------------------------------------------------------------
// 抜いた集合
// ---------------------------------------------------------------------------

type End = Option<Term>;

/// 閉じた凸集合 1 つ（`Shell` だけは、楕円体の表面）
#[derive(Debug, Clone)]
pub(super) enum Body {
    /// 楕円体 $\sum\rho_i(x_i-c_i)^2\le L$（座標の番号・中心・$\rho$）と、残りの座標の区間の直積
    Axis { ball: Vec<(usize, Term, Term)>, level: Term, spans: Vec<(End, End)> },
    /// 斜めの平らな集合（解いた文字と式）
    Flat(Vec<(String, Term)>),
    Shell { ball: Vec<(usize, Term, Term)>, level: Term },
}

/// 条件「式 ≥ 0」（`strict` なら > 0）と「式 = 0」を、どれも満たす点の集まり
#[derive(Debug, Clone, Default)]
pub(super) struct Solid {
    zero: Vec<Term>,
    pos: Vec<(Term, bool)>,
}

#[derive(Debug, Clone)]
pub(super) struct Hole {
    solid: Solid,
    /// 形（読めなければ None）
    body: Option<Body>,
    closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Meet {
    Apart,
    /// 縁だけで触れ合う
    Touch,
    Overlap,
}

/// 軸のそろった楕円体の条件 $h\ge0$
fn ellipsoid(q: &Quad) -> Option<(Vec<(usize, Term, Term)>, Term)> {
    if !q.diagonal() {
        return None;
    }
    let mut ball = Vec::new();
    let mut level = q.c.clone();
    for (i, b) in q.b.iter().enumerate() {
        let rho = tidy(&term::neg(q.a[i][i].clone()));
        match sign(&rho)? {
            0 if b.is_zero() => {}
            1 => {
                let c = tidy(&term::div(b.clone(), term::mul(vec![Term::int(2), rho.clone()])));
                level = sum(vec![level, term::mul(vec![rho.clone(), c.clone(), c.clone()])]);
                ball.push((i, c, rho));
            }
            _ => return None,
        }
    }
    Some((ball, level))
}

impl Solid {
    /// 形。空なら `Ok(None)`、扱えない形なら `Err`
    fn body(&self, names: &[String]) -> Result<Option<Body>, ()> {
        let n = names.len();
        let mut linear = Vec::new();
        for e in &self.zero {
            let q = quad(e, names).ok_or(())?;
            if q.linear() {
                linear.push(e.clone());
            } else if let Some(more) = flat_of(e, names) {
                linear.extend(more);
            } else {
                // x² + y² = 1 だけの条件
                let q = if ellipsoid(&q).is_some() { q } else { q.negated() };
                let (ball, level) = ellipsoid(&q).ok_or(())?;
                return match sign(&level).ok_or(())? {
                    -1 => Ok(None),
                    1 if self.zero.len() == 1 && self.pos.is_empty() && ball.len() == n => Ok(Some(Body::Shell { ball, level })),
                    _ => Err(()),
                };
            }
        }
        let Some(fixed) = solved(&linear, names).ok_or(())? else { return Ok(None) };
        let straight = fixed.iter().all(|(_, e)| e.is_number());
        let mut spans: Vec<(End, End)> = names.iter().map(|v| fixed.iter().find(|f| f.0 == *v).map_or((None, None), |f| (Some(f.1.clone()), Some(f.1.clone())))).collect();
        let mut ball: Option<(Vec<(usize, Term, Term)>, Term)> = None;
        let mut rest = Vec::new();
        for (h, strict) in &self.pos {
            let q = quad(&put(h, &fixed), names).ok_or(())?;
            if q.linear() && q.b.iter().all(Term::is_zero) {
                if sign(&q.c).ok_or(())? < i32::from(*strict) {
                    return Ok(None);
                }
                continue;
            }
            rest.push((q, *strict));
        }
        if !straight {
            return if rest.is_empty() { Ok(Some(Body::Flat(fixed))) } else { Err(()) };
        }
        for (q, strict) in rest {
            if q.linear() {
                let used: Vec<usize> = (0..n).filter(|k| !q.b[*k].is_zero()).collect();
                let [k] = used[..] else { return Err(()) };
                let end = tidy(&term::neg(term::div(q.c.clone(), q.b[k].clone())));
                let up = sign(&q.b[k]).ok_or(())? > 0;
                let slot = if up { &mut spans[k].0 } else { &mut spans[k].1 };
                let tighter = match slot {
                    None => true,
                    Some(old) => (sign(&minus(&end, old)).ok_or(())? > 0) == up,
                };
                if tighter {
                    *slot = Some(end);
                }
                continue;
            }
            let (parts, level) = ellipsoid(&q).ok_or(())?;
            match sign(&level).ok_or(())? {
                -1 => return Ok(None),
                0 if strict => return Ok(None),
                _ if ball.is_some() => return Err(()),
                _ => ball = Some((parts, level)),
            }
        }
        for (a, b) in &spans {
            if let (Some(a), Some(b)) = (a, b) {
                if sign(&minus(b, a)).ok_or(())? < 0 {
                    return Ok(None);
                }
            }
        }
        let (mut ball, level) = ball.unwrap_or((Vec::new(), Term::zero()));
        // 楕円体の座標に、区間の条件もあれば扱わない
        if ball.iter().any(|(i, ..)| spans[*i].0.is_some() || spans[*i].1.is_some()) {
            return Err(());
        }
        // 大きさ 0 の楕円体は点
        if level.is_zero() {
            for (i, c, _) in std::mem::take(&mut ball) {
                spans[i] = (Some(c.clone()), Some(c));
            }
        }
        Ok(Some(Body::Axis { ball, level, spans }))
    }

    fn closed(&self) -> bool {
        self.pos.iter().all(|p| !p.1)
    }

    /// 点（文字と値）が入っているか
    fn contains(&self, at: &[(String, Term)]) -> Option<bool> {
        for z in &self.zero {
            if sign(&put(z, at))? != 0 {
                return Some(false);
            }
        }
        for (h, strict) in &self.pos {
            if sign(&put(h, at))? < i32::from(*strict) {
                return Some(false);
            }
        }
        Some(true)
    }
}

/// 楕円体の座標でない所の、全体に伸びる座標か
fn whole(e: &(End, End)) -> bool {
    e.0.is_none() && e.1.is_none()
}

/// 点 c から区間までの隔たり（中なら 0）
fn gap(c: &Term, e: &(End, End)) -> Option<Term> {
    for (end, side) in [(&e.0, 1), (&e.1, -1)] {
        if let Some(x) = end {
            let d = minus(x, c);
            if sign(&d)? == side {
                return Some(d);
            }
        }
    }
    Some(Term::zero())
}

impl Body {
    /// 両側に無限に伸びる向きの数。片側だけ伸びる向きがあれば None
    fn endless(&self, n: usize) -> Option<usize> {
        match self {
            Body::Axis { ball, spans, .. } => {
                let free = || (0..n).filter(|k| !ball.iter().any(|b| b.0 == *k));
                free().all(|k| spans[k].0.is_some() == spans[k].1.is_some()).then(|| free().filter(|k| whole(&spans[*k])).count())
            }
            Body::Flat(fixed) => Some(n - fixed.len()),
            Body::Shell { .. } => Some(0),
        }
    }

    /// 平らな集合（点・座標軸に平行な直線も）なら、その等式の解
    fn as_flat(&self, names: &[String]) -> Option<Vec<(String, Term)>> {
        match self {
            Body::Flat(v) => Some(v.clone()),
            Body::Axis { ball, spans, .. } if ball.is_empty() => {
                spans.iter().enumerate().filter(|(_, e)| !whole(e)).map(|(k, e)| match e {
                    (Some(a), Some(b)) if a == b => Some((names[k].clone(), a.clone())),
                    _ => None,
                }).collect()
            }
            _ => None,
        }
    }

    /// 2 次以下の式 h の、この集合の上の下限（−∞ なら `Some(None)`。分からなければ None）
    fn low(&self, h: &Term, names: &[String]) -> Option<Option<Term>> {
        if let Some(fixed) = self.as_flat(names) {
            return quad(&put(h, &fixed), names)?.lowest();
        }
        let q = quad(h, names)?;
        let (ball, level, spans) = match self {
            Body::Axis { ball, level, spans } => (ball, level, Some(spans)),
            Body::Shell { ball, level } => (ball, level, None),
            Body::Flat(_) => return None,
        };
        if !q.diagonal() {
            return None;
        }
        let mut total = vec![q.c.clone()];
        let at = |a: &Term, b: &Term, x: &Term| sum(vec![term::mul(vec![a.clone(), x.clone(), x.clone()]), term::mul(vec![b.clone(), x.clone()])]);
        for (k, e) in spans.into_iter().flatten().enumerate() {
            if ball.iter().any(|b| b.0 == k) {
                continue;
            }
            let (a, b) = (&q.a[k][k], &q.b[k]);
            if a.is_zero() && b.is_zero() {
                continue;
            }
            // 端と、頂点
            let up = sign(a)?;
            let mut values = Vec::new();
            for (end, side) in [(&e.0, -1), (&e.1, 1)] {
                match end {
                    Some(x) => values.push(at(a, b, x)),
                    None if up < 0 || up == 0 && sign(b)? * side < 0 => return Some(None),
                    None => {}
                }
            }
            if up > 0 {
                let top = tidy(&term::neg(term::div(b.clone(), term::mul(vec![Term::int(2), a.clone()]))));
                if gap(&top, e)?.is_zero() {
                    values.push(at(a, b, &top));
                }
            }
            let mut best = values.first()?.clone();
            for v in &values[1..] {
                if sign(&minus(v, &best))? < 0 {
                    best = v.clone();
                }
            }
            total.push(best);
        }
        if !ball.is_empty() {
            // y = x − c: κ_i ρ_i y_i² + β_i y_i
            let mut kappa = Vec::new();
            let mut slope = Vec::new();
            for (i, c, rho) in ball {
                total.push(at(&q.a[*i][*i], &q.b[*i], c));
                let b = sum(vec![q.b[*i].clone(), term::mul(vec![Term::int(2), q.a[*i][*i].clone(), c.clone()])]);
                kappa.push(tidy(&term::div(q.a[*i][*i].clone(), rho.clone())));
                slope.push(tidy(&term::div(term::mul(vec![b.clone(), b]), rho.clone())));
            }
            let slope = sum(slope);
            let same = kappa.iter().all(|k| minus(k, &kappa[0]).is_zero());
            let edge = |k: &Term| sum(vec![term::mul(vec![k.clone(), level.clone()]), term::neg(term::pow(term::mul(vec![slope.clone(), level.clone()]), Term::rat(1, 2)))]);
            if same {
                let k = &kappa[0];
                let inside = matches!(self, Body::Axis { .. }) && sign(k)? > 0 && sign(&minus(&term::mul(vec![Term::int(4), k.clone(), k.clone(), level.clone()]), &slope))? >= 0;
                total.push(if inside { tidy(&term::neg(term::div(slope.clone(), term::mul(vec![Term::int(4), k.clone()])))) } else { edge(k) });
            } else if slope.is_zero() {
                let mut least = kappa[0].clone();
                for k in &kappa[1..] {
                    if sign(&minus(k, &least))? < 0 {
                        least = k.clone();
                    }
                }
                if sign(&least)? < 0 || matches!(self, Body::Shell { .. }) {
                    total.push(term::mul(vec![least, level.clone()]));
                }
            } else {
                return None;
            }
        }
        Some(Some(sum(total)))
    }

    /// h がこの集合の上でどれも ≥ 0（`strict` なら > 0）か
    fn within(&self, h: &Term, strict: bool, names: &[String]) -> Option<bool> {
        Some(match self.low(h, names)? {
            None => false,
            Some(v) => sign(&v)? >= i32::from(strict),
        })
    }

    fn meets(&self, other: &Body, names: &[String]) -> Option<Meet> {
        let n = names.len();
        if let (Some(a), Some(b)) = (self.as_flat(names), other.as_flat(names)) {
            let eqs: Vec<Term> = a.iter().chain(&b).map(|(v, e)| term::sub(sym(v), e.clone())).collect();
            return Some(if solved(&eqs, names)?.is_none() { Meet::Apart } else { Meet::Overlap });
        }
        if let Body::Shell { ball, level } = self {
            // 表面と、その中か外にある集合
            let inner = sum(std::iter::once(level.clone()).chain(ball.iter().map(|(i, c, rho)| term::neg(term::mul(vec![rho.clone(), term::pow(term::sub(sym(&names[*i]), c.clone()), Term::int(2))])))).collect());
            let outer = tidy(&term::neg(inner.clone()));
            return (other.within(&inner, true, names)? || other.within(&outer, true, names)?).then_some(Meet::Apart);
        }
        if matches!(other, Body::Shell { .. }) {
            return other.meets(self, names);
        }
        // 斜めの平らな集合と楕円体
        for (flat, body) in [(self, other), (other, self)] {
            if let (Body::Flat(fixed), Body::Axis { ball, level, spans }) = (flat, body) {
                if !(0..n).all(|k| whole(&spans[k])) {
                    return None;
                }
                let far = sum(ball.iter().map(|(i, c, rho)| term::mul(vec![rho.clone(), term::pow(term::sub(sym(&names[*i]), c.clone()), Term::int(2))])).chain([term::neg(level.clone())]).collect());
                let low = quad(&put(&far, fixed), names)?.lowest()??;
                return Some(match sign(&low)? {
                    1 => Meet::Apart,
                    0 => Meet::Touch,
                    _ => Meet::Overlap,
                });
            }
        }
        let (Body::Axis { ball: a, level: la, spans: sa }, Body::Axis { ball: b, level: lb, spans: sb }) = (self, other) else { return None };
        let has = |v: &[(usize, Term, Term)], k: usize| v.iter().any(|x| x.0 == k);
        let mut touch = false;
        for k in (0..n).filter(|k| !has(a, *k) && !has(b, *k)) {
            for (lo, hi) in [(&sa[k].0, &sb[k].1), (&sb[k].0, &sa[k].1)] {
                let (Some(lo), Some(hi)) = (lo, hi) else { continue };
                match sign(&minus(hi, lo))? {
                    -1 => return Some(Meet::Apart),
                    // 1 点だけの区間どうしが同じ点なら、触れ合いでなく同じ所
                    0 if sa[k].0 != sa[k].1 || sb[k].0 != sb[k].1 => touch = true,
                    _ => {}
                }
            }
        }
        // 楕円体の座標と、相手の区間の隔たり
        let spent = |v: &[(usize, Term, Term)], spans: &[(End, End)], w: &[(usize, Term, Term)]| -> Option<Term> {
            Some(sum(v.iter().filter(|x| !has(w, x.0)).map(|(i, c, rho)| gap(c, &spans[*i]).map(|d| term::mul(vec![rho.clone(), d.clone(), d]))).collect::<Option<Vec<_>>>()?))
        };
        let (ta, tb) = (spent(a, sb, b)?, spent(b, sa, a)?);
        for (t, l, v) in [(&ta, la, a), (&tb, lb, b)] {
            if v.is_empty() {
                continue;
            }
            match sign(&minus(l, t))? {
                -1 => return Some(Meet::Apart),
                0 => touch = true,
                _ => {}
            }
        }
        let shared: Vec<(&Term, &Term, &Term, &Term)> = a.iter().filter_map(|(i, c, r)| b.iter().find(|x| x.0 == *i).map(|(_, d, s)| (c, r, d, s))).collect();
        if !shared.is_empty() {
            let rho = shared[0].1;
            let round = a.iter().chain(b).all(|x| minus(&x.2, rho).is_zero());
            if !round || !ta.is_zero() || !tb.is_zero() {
                return None;
            }
            // 中心の隔たりと、半径の和
            let d = sum(shared.iter().map(|(c, r, d, _)| term::mul(vec![(*r).clone(), term::pow(term::sub((*c).clone(), (*d).clone()), Term::int(2))])).collect());
            let root = |t: &Term| term::pow(t.clone(), Term::rat(1, 2));
            match sign(&minus(&term::add(vec![root(la), root(lb)]), &root(&d)))? {
                -1 => return Some(Meet::Apart),
                0 => touch = true,
                _ => {}
            }
        }
        Some(if touch { Meet::Touch } else { Meet::Overlap })
    }
}

// ---------------------------------------------------------------------------
// 範囲
// ---------------------------------------------------------------------------

/// 係数が決まるために要ること
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Need {
    Nonzero,
    Positive,
}

/// 式の符号（範囲のどの点でも）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sure {
    Positive,
    Negative,
    /// 0 でない（符号は、所によって違うかもしれない）
    Nonzero,
}

#[derive(Debug, Clone)]
pub(super) struct Place {
    /// 座標の名前（点の成分の順）
    pub names: Vec<String>,
    /// 残す条件（`true` なら >）
    keep: Vec<(Term, bool)>,
    holes: Vec<Hole>,
    /// 2 次より上の条件（範囲の形は決められないが、点が入るかと、同じ式の比べには使う）
    odd: Vec<(Term, Need)>,
    /// 行の下に書く文
    pub text: String,
}

/// 係数の式が決まって、なめらかであるために要ること。分からない関数があれば false
pub(super) fn needs(t: &Term, out: &mut Vec<(Term, Need)>) -> bool {
    let mut add = |g: &Term, n: Need| {
        if !g.is_number() && !out.iter().any(|o| o.0 == *g && o.1 == n) {
            out.push((g.clone(), n));
        }
    };
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| needs(t, out)),
        Term::Pow(b, e) => {
            if let Some(q) = e.as_rat() {
                let whole = num::as_int(q).is_some();
                if whole && num::sign(q) < 0 {
                    add(b, Need::Nonzero);
                } else if !whole {
                    // 分母が奇数のべき x^(1/3) は、負の所でも値があるかが約束で変わる
                    if (q.denominator() % 2u8) == 1u8 && !evenly(b) {
                        return false;
                    }
                    add(b, Need::Positive);
                }
            } else if !b.is_number() || sign(b).is_none_or(|s| s <= 0) {
                return false;
            }
            needs(b, out) && needs(e, out)
        }
        Term::Fn(f, v) => {
            match (f, &v[..]) {
                (Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Erf, [_]) => {}
                (Func::Tan, [u]) => add(&term::call(Func::Cos, vec![u.clone()]), Need::Nonzero),
                (Func::Abs, [u]) => add(u, Need::Nonzero),
                (Func::Ln, [u]) => match u {
                    Term::Fn(Func::Abs, _) => {}
                    _ => add(u, Need::Positive),
                },
                _ => return false,
            }
            v.iter().all(|t| needs(t, out))
        }
        _ => false,
    }
}

/// 偶数乗と正の数の和・積か（負にならない）
fn evenly(t: &Term) -> bool {
    match t {
        Term::Num(q) => num::sign(q) >= 0,
        Term::Atom(a) => *a != term::Atom::I,
        Term::Pow(b, e) => evenly(b) || e.as_rat().and_then(num::as_int).is_some_and(|k| (k % num::Int::from(2)).is_zero()),
        Term::Add(v) | Term::Mul(v) => v.iter().all(evenly),
        _ => false,
    }
}

impl Place {
    fn new(names: &[String], text: String) -> Place {
        Place { names: names.to_vec(), keep: Vec::new(), holes: Vec::new(), odd: Vec::new(), text }
    }

    /// 穴も条件も無い範囲 $\mathbb R^n$
    pub(super) fn everywhere(names: &[String]) -> Place {
        Place::new(names, String::new())
    }

    /// 係数が定義される点すべて
    pub(super) fn natural(names: &[String], needed: Vec<(Term, Need)>) -> Place {
        let mut out = Place::new(names, String::new());
        let mut said: Vec<String> = Vec::new();
        for (g, n) in needed {
            // いつも成り立つ条件は書かない
            let sure = out.sign(&g);
            if sure == Some(Sure::Positive) || sure.is_some() && n == Need::Nonzero {
                continue;
            }
            said.push(format!("{} {} 0", plainly(&g).unwrap_or_else(|| "（割る式）".into()), if n == Need::Nonzero { "≠" } else { ">" }));
            out.require(g, n);
        }
        out.text = if said.is_empty() { "係数が定義される点すべて（どの点でも決まる）".into() } else { format!("係数が定義される点すべて（{}）", said.join("、")) };
        out
    }

    /// 条件 $g\ne0$・$g>0$ を足す
    fn require(&mut self, g: Term, n: Need) {
        let flat = flat_of(&g, &self.names);
        match (n, flat) {
            (_, Some(eqs)) if n == Need::Nonzero || eqs.len() > 1 || quad(&g, &self.names).is_some_and(|q| !q.linear()) => self.remove(Solid { zero: eqs, pos: Vec::new() }),
            (Need::Nonzero, _) if quad(&g, &self.names).is_some_and(|q| ellipsoid(&q).is_some() || ellipsoid(&q.negated()).is_some()) => self.remove(Solid { zero: vec![g], pos: Vec::new() }),
            (Need::Positive, _) if quad(&g, &self.names).is_some() => self.keep_where(g, true),
            _ => self.odd.push((g, n)),
        }
    }

    fn remove(&mut self, solid: Solid) {
        match solid.body(&self.names) {
            Ok(None) => {}
            Ok(Some(b)) => self.holes.push(Hole { closed: solid.closed(), solid, body: Some(b) }),
            Err(()) => self.holes.push(Hole { closed: solid.closed(), solid, body: None }),
        }
    }

    /// $h>0$ の条件。満たさない点の集まりが凸なら、抜いた集合に
    fn keep_where(&mut self, h: Term, strict: bool) {
        let convex = quad(&h, &self.names).filter(|q| !q.linear()).and_then(|q| q.squares()).is_some_and(|s| !s.crossed && s.parts.iter().all(|p| sign(&p.0) == Some(1)));
        if convex {
            self.remove(Solid { zero: Vec::new(), pos: vec![(tidy(&term::neg(h)), !strict)] });
        } else {
            self.keep.push((h, strict));
        }
    }

    /// 点が入っているか
    pub(super) fn contains(&self, at: &[(String, Term)]) -> Option<bool> {
        for (h, strict) in &self.keep {
            if sign(&put(h, at))? < i32::from(*strict) {
                return Some(false);
            }
        }
        for h in &self.holes {
            if h.solid.contains(at)? {
                return Some(false);
            }
        }
        for (g, n) in &self.odd {
            let s = sign(&put(g, at))?;
            if s == 0 || *n == Need::Positive && s < 0 {
                return Some(false);
            }
        }
        Some(true)
    }

    /// 式 g の、範囲のどの点でもの符号（示せなければ None）
    pub(super) fn sign(&self, g: &Term) -> Option<Sure> {
        use Sure::*;
        if g.is_number() {
            return match sign(g)? {
                1 => Some(Positive),
                -1 => Some(Negative),
                _ => None,
            };
        }
        let flip = |s: Sure| match s {
            Positive => Negative,
            Negative => Positive,
            Nonzero => Nonzero,
        };
        match g {
            Term::Mul(v) => {
                return v.iter().map(|t| self.sign(t)).try_fold(Positive, |a, b| match (a, b?) {
                    (Positive, s) => Some(s),
                    (Negative, s) => Some(flip(s)),
                    (Nonzero, _) => Some(Nonzero),
                });
            }
            Term::Pow(b, e) => {
                if **b == Term::Atom(term::Atom::E) {
                    return Some(Positive);
                }
                let s = self.sign(b)?;
                let even = e.as_rat().and_then(num::as_int).is_some_and(|k| (k % num::Int::from(2)).is_zero());
                return if even || s == Positive { Some(Positive) } else if e.as_rat().and_then(num::as_int).is_some() { Some(s) } else { None };
            }
            Term::Fn(Func::Exp | Func::Cosh, _) => return Some(Positive),
            Term::Fn(Func::Abs, v) => return self.sign(&v[0]).map(|_| Positive),
            _ => {}
        }
        // 範囲の条件と同じ式（の倍）。抜いた円周 1 − x² − y² = 0 も
        let edges = self.holes.iter().filter(|h| h.solid.pos.is_empty() && h.solid.zero.len() == 1).map(|h| (h.solid.zero[0].clone(), Need::Nonzero));
        for (h, n) in &self.odd.iter().cloned().chain(edges).collect::<Vec<_>>() {
            let k = tidy(&term::div(g.clone(), h.clone()));
            if k.is_number() {
                if let Some(s) = sign(&k).filter(|s| *s != 0) {
                    return Some(if *n == Need::Nonzero { Nonzero } else if s > 0 { Positive } else { Negative });
                }
            }
        }
        let Some(q) = quad(g, &self.names) else {
            // 正の項の和
            let Term::Add(v) = g else { return None };
            let all: Vec<Option<Sure>> = v.iter().map(|t| self.sign(t)).collect();
            let weak = |t: &Term| matches!(t, Term::Pow(_, e) if e.as_rat().and_then(num::as_int).is_some_and(|k| (k % num::Int::from(2)).is_zero()));
            return (v.iter().zip(&all).all(|(t, s)| *s == Some(Positive) || weak(t)) && all.contains(&Some(Positive))).then_some(Positive);
        };
        for (q, h, s) in [(q.clone(), g.clone(), Positive), (q.negated(), tidy(&term::neg(g.clone())), Negative)] {
            // 平方の和 + 正の数
            if let Some(Some(low)) = q.lowest() {
                match sign(&low)? {
                    1 => return Some(s),
                    // 0 になる平らな集合が、範囲の外
                    0 if self.misses(&h) => return Some(s),
                    _ => {}
                }
            }
            if self.implied(&q, &h) {
                return Some(s);
            }
        }
        (q.linear() && self.misses(g)).then_some(Nonzero)
    }

    /// 平方の和か 1 次の式 g が 0 になる平らな集合が、範囲とかさならないか
    fn misses(&self, g: &Term) -> bool {
        let Some(eqs) = flat_of(g, &self.names) else { return false };
        let Some(Some(fixed)) = solved(&eqs, &self.names) else { return false };
        let flat = Body::Flat(fixed);
        let within = |h: &Term, strict: bool| flat.within(h, strict, &self.names) == Some(true);
        self.keep.iter().any(|(h, strict)| within(&tidy(&term::neg(h.clone())), !strict))
            || self.holes.iter().any(|h| h.solid.pos.iter().all(|(p, strict)| within(p, *strict)) && h.solid.zero.iter().all(|z| within(z, false) && within(&tidy(&term::neg(z.clone())), false)))
    }

    /// $g-\lambda h\ge0$（$\lambda\ge0$、h は範囲の条件）の形で、g > 0 が分かるか
    fn implied(&self, q: &Quad, g: &Term) -> bool {
        let out: Vec<(Term, bool)> = self.holes.iter().filter(|h| h.solid.zero.is_empty() && h.solid.pos.len() == 1).map(|h| (tidy(&term::neg(h.solid.pos[0].0.clone())), !h.solid.pos[0].1)).collect();
        self.keep.iter().chain(&out).any(|(h, strict)| {
            let Some(p) = quad(h, &self.names) else { return false };
            let pick = |q: &Quad| q.a.iter().flatten().chain(&q.b).cloned().collect::<Vec<_>>();
            pick(q).iter().zip(&pick(&p)).filter(|(_, y)| !y.is_zero()).any(|(x, y)| {
                let by = tidy(&term::div(x.clone(), y.clone()));
                if sign(&by) != Some(1) {
                    return false;
                }
                let left = tidy(&term::sub(g.clone(), term::mul(vec![by, h.clone()])));
                quad(&left, &self.names).and_then(|q| q.lowest()).flatten().and_then(|low| sign(&low)).is_some_and(|s| s > 0 || s == 0 && *strict)
            })
        })
    }

    /// g が 0 になる、範囲の中の点（きりのよい座標で見つかれば）
    pub(super) fn zero_of(&self, g: &Term) -> Option<Vec<(String, Term)>> {
        let eqs = flat_of(g, &self.names);
        let fixed = eqs.and_then(|e| solved(&e, &self.names)).flatten().unwrap_or_default();
        self.points().into_iter().find_map(|p| {
            let at: Vec<(String, Term)> = p.iter().map(|(v, t)| (v.clone(), fixed.iter().find(|f| f.0 == *v).map_or(t.clone(), |f| put(&f.1, &p)))).collect();
            (sign(&put(g, &at)) == Some(0) && self.contains(&at) == Some(true)).then_some(at)
        })
    }

    /// 試す点（範囲の中とは限らない）: 小さい数の組と、条件の中心のそば
    fn points(&self) -> Vec<Vec<(String, Term)>> {
        let n = self.names.len();
        let small: Vec<Term> = [(1, 1), (0, 1), (2, 1), (-1, 1), (1, 2), (-2, 1), (3, 1), (-1, 2), (5, 1), (-3, 1), (1, 4)].iter().map(|(a, b)| Term::rat(*a, *b)).collect();
        let named = |v: Vec<Term>| self.names.iter().cloned().zip(v).collect::<Vec<_>>();
        let count = small.len().pow(n.min(3) as u32).min(500);
        let mut out: Vec<Vec<(String, Term)>> = (0..count).map(|mut k| named((0..n).map(|i| {
            let j = if i < 3 { k % small.len() } else { 0 };
            k /= small.len();
            small[j].clone()
        }).collect())).collect();
        // 円板・箱の中（中心と、中心から端までの割合）
        for (h, _) in &self.keep {
            let Some((ball, level)) = quad(h, &self.names).and_then(|q| ellipsoid(&q)) else { continue };
            let Some(size) = number(&level).filter(|v| *v > 0.0) else { continue };
            for k in 0..60 {
                let mut at = named(vec![Term::rat((k % 5) as i64, 7); n]);
                for (j, (i, c, rho)) in ball.iter().enumerate() {
                    let r = (size / number(rho).unwrap_or(1.0)).sqrt();
                    let share = [0.0, 0.5, -0.5, 0.25, -0.25, 0.7, -0.7][(k * (j + 1) + k / 7) % 7];
                    let step = num::rat_of_literal((share * r * 1e6).round() / 1e6).map_or(Term::zero(), Term::Num);
                    at[*i].1 = sum(vec![c.clone(), step]);
                }
                out.push(at);
            }
        }
        let bounds = Solid { zero: Vec::new(), pos: self.keep.iter().filter(|(h, _)| quad(h, &self.names).is_some_and(|q| q.linear())).cloned().collect() };
        if let Ok(Some(Body::Axis { spans, .. })) = bounds.body(&self.names) {
            for k in 0..80 {
                out.push(named(spans.iter().enumerate().map(|(i, (a, b))| {
                    let share = Term::rat([1, 1, 3, 1, 2, 5, 7][(k * (i + 1) + k / 7) % 7], [2, 4, 4, 3, 3, 9, 8][(k * (i + 1) + k / 7) % 7]);
                    match (a, b) {
                        (Some(a), Some(b)) => sum(vec![a.clone(), term::mul(vec![share, minus(b, a)])]),
                        (Some(a), None) => sum(vec![a.clone(), share]),
                        (None, Some(b)) => minus(b, &share),
                        (None, None) => minus(&share, &Term::rat(1, 2)),
                    }
                }).collect()));
            }
        }
        out
    }

    /// 範囲の中の点（きりのよい座標の並び）
    pub(super) fn inside(&self) -> impl Iterator<Item = Vec<(String, Term)>> + '_ {
        self.points().into_iter().filter(|p| self.contains(p) == Some(true))
    }

    // ---- 位相 ----

    /// 形の分かる抜いた集合（残す条件の外にあるもの・ほかに含まれるものは除く）と、重なりのまとまり
    fn clusters(&self) -> Result<Vec<Vec<&Body>>, String> {
        let unknown = || KINDS.to_string();
        if !self.odd.is_empty() {
            return Err(unknown());
        }
        // 残す条件は、どれも凸
        for (h, _) in &self.keep {
            let s = quad(h, &self.names).and_then(|q| q.squares()).ok_or_else(unknown)?;
            if s.crossed || s.parts.iter().any(|p| sign(&p.0) != Some(-1)) {
                return Err(unknown());
            }
        }
        if !self.keep.is_empty() {
            let open = Place { keep: self.keep.iter().map(|k| (k.0.clone(), true)).collect(), holes: Vec::new(), ..self.clone() };
            if open.inside().next().is_none() {
                return Err("範囲に中身があるかを確かめられません（条件を満たす点が見つかりません）".into());
            }
        }
        let mut kept: Vec<(&Body, bool)> = Vec::new();
        for hole in &self.holes {
            let b = hole.body.as_ref().ok_or_else(unknown)?;
            let mut outside = false;
            for (h, strict) in &self.keep {
                if b.within(h, true, &self.names) == Some(true) {
                    continue;
                }
                let away = tidy(&term::neg(h.clone()));
                if b.within(&away, !strict, &self.names) == Some(true) {
                    outside = true;
                    break;
                }
                // 縁をまたぐ直線は、凸の範囲の中では両端が縁に届く直線のまま
                let flat = b.as_flat(&self.names).filter(|f| f.len() < self.names.len());
                let crossing = flat.is_some_and(|f| {
                    let open = Place { keep: self.keep.iter().map(|k| (put(&k.0, &f), true)).collect(), holes: Vec::new(), ..self.clone() };
                    let found = open.inside().next().is_some();
                    found
                });
                if !crossing {
                    return Err("抜いた集合が、範囲の縁にかかっています。この形は、まだ扱えません".into());
                }
            }
            if !outside {
                kept.push((b, hole.closed));
            }
        }
        // ほかの集合に含まれるものは数えない
        let covers = |a: &Body, b: &Body| -> bool {
            let hole = self.holes.iter().find(|h| h.body.as_ref().is_some_and(|x| std::ptr::eq(x, a)));
            hole.is_some_and(|h| h.solid.pos.iter().all(|(p, s)| b.within(p, *s, &self.names) == Some(true)) && h.solid.zero.iter().all(|z| b.within(z, false, &self.names) == Some(true) && b.within(&tidy(&term::neg(z.clone())), false, &self.names) == Some(true)))
        };
        let mut alone: Vec<(&Body, bool)> = Vec::new();
        for (k, (b, c)) in kept.iter().enumerate() {
            let hidden = kept.iter().enumerate().any(|(j, (a, _))| j != k && covers(a, b) && (j < k || !covers(b, a)));
            if !hidden {
                alone.push((b, *c));
            }
        }
        let mut group: Vec<usize> = (0..alone.len()).collect();
        let mut links = 0;
        for i in 0..alone.len() {
            for j in 0..i {
                match alone[i].0.meets(alone[j].0, &self.names) {
                    Some(Meet::Apart) => continue,
                    Some(Meet::Overlap) => {}
                    Some(Meet::Touch) if alone[i].1 && alone[j].1 => {}
                    _ => return Err("抜いた集合どうしが離れているかを、式のまま決められません".into()),
                }
                if alone[i].0.endless(self.names.len()) != Some(0) || alone[j].0.endless(self.names.len()) != Some(0) || matches!(alone[i].0, Body::Shell { .. }) || matches!(alone[j].0, Body::Shell { .. }) {
                    return Err("抜いた直線や面が、ほかの抜いた集合と交わっています。この形は、まだ扱えません".into());
                }
                let (a, b) = (group[i], group[j]);
                if a == b {
                    return Err("抜いた集合が、輪のように重なっています。この形は、まだ扱えません".into());
                }
                links += 1;
                group.iter_mut().filter(|g| **g == a).for_each(|g| *g = b);
            }
        }
        let mut out: BTreeMap<usize, Vec<&Body>> = BTreeMap::new();
        group.iter().zip(&alone).for_each(|(g, b)| out.entry(*g).or_default().push(b.0));
        debug_assert_eq!(out.len() + links, alone.len());
        Ok(out.into_values().collect())
    }

    /// $\dim H^k_{\mathrm{dR}}$（k = 0 から n まで）
    pub(super) fn betti(&self) -> Result<Vec<usize>, String> {
        let n = self.names.len();
        let mut out = vec![0; n + 1];
        out[0] = 1;
        for c in self.clusters()? {
            if let [Body::Shell { .. }] = c[..] {
                out[0] += 1;
                out[n - 1] += 1;
                continue;
            }
            // 片側だけ無限に伸びる集合は、無限の遠くまで縮められる
            let Some(m) = c[0].endless(n) else { continue };
            match n.checked_sub(m + 1) {
                Some(k) => out[k] += 1,
                None => return Err("範囲が空です".into()),
            }
        }
        Ok(out)
    }

    /// 穴の無い（1 点から見通せる）範囲なら、その点
    pub(super) fn center(&self) -> Option<Vec<(String, Term)>> {
        if !self.odd.is_empty() {
            return None;
        }
        let zero: Vec<(String, Term)> = self.names.iter().map(|v| (v.clone(), Term::zero())).collect();
        let convex = |p: &Place| p.keep.iter().all(|(h, _)| quad(h, &p.names).and_then(|q| q.squares()).is_some_and(|s| !s.crossed && s.parts.iter().all(|x| sign(&x.0) == Some(-1))));
        match &self.holes[..] {
            [] if convex(self) => std::iter::once(zero).filter(|p| self.contains(p) == Some(true)).chain(self.inside().take(60).min_by_key(|p| p.iter().filter(|x| !x.1.is_zero()).count())).next(),
            // 半直線を 1 本抜いた範囲: 端の、伸びる向きの反対側の点
            [Hole { body: Some(Body::Axis { ball, spans, .. }), .. }] if ball.is_empty() && self.keep.is_empty() => {
                let one: Vec<usize> = (0..spans.len()).filter(|k| spans[*k].0 != spans[*k].1).collect();
                let [k] = one[..] else { return None };
                let end = match &spans[k] {
                    (Some(a), None) => minus(a, &Term::one()),
                    (None, Some(b)) => sum(vec![b.clone(), Term::one()]),
                    _ => return None,
                };
                Some(self.names.iter().enumerate().map(|(i, v)| (v.clone(), if i == k { end.clone() } else { spans[i].0.clone().unwrap_or_else(Term::zero) })).collect())
            }
            _ => None,
        }
    }

    /// 穴ごとの、回る道（面）。k 次元の球面だけ。ほかの穴を囲まず、範囲の中にあると確かめたものだけ
    pub(super) fn cycles(&self, k: usize) -> Vec<Cycle> {
        let n = self.names.len();
        let Ok(groups) = self.clusters() else { return self.loose_cycles(k) };
        groups.iter().filter(|c| c[0].endless(n).is_some_and(|m| m + 1 + k == n)).filter_map(|c| self.around(c, &groups.iter().filter(|o| !std::ptr::eq(*o, c)).flatten().copied().collect::<Vec<_>>())).collect()
    }

    /// まとまりの分からない範囲（扱えない条件・交わる直線がある）でも、形の分かる穴を 1 つずつ囲む道
    fn loose_cycles(&self, k: usize) -> Vec<Cycle> {
        let n = self.names.len();
        if !self.odd.is_empty() || self.holes.iter().any(|h| h.body.is_none()) {
            return Vec::new();
        }
        let all: Vec<&Body> = self.holes.iter().filter_map(|h| h.body.as_ref()).collect();
        all.iter().filter(|b| b.endless(n).is_some_and(|m| m + 1 + k == n)).filter_map(|b| self.around(&[b], &all.iter().filter(|o| !std::ptr::eq(**o, *b)).copied().collect::<Vec<_>>())).collect()
    }

    /// 1 つのまとまりを囲む球面
    fn around(&self, own: &[&Body], others: &[&Body]) -> Option<Cycle> {
        let n = self.names.len();
        // 囲む向きの座標と、その中心
        let (across, center): (Vec<usize>, Box<dyn Fn(&[Term]) -> Option<Vec<Term>>>) = match own[0] {
            Body::Axis { ball, spans, .. } => {
                let across: Vec<usize> = (0..n).filter(|k| ball.iter().any(|b| b.0 == *k) || !whole(&spans[*k])).collect();
                let c: Vec<Term> = across.iter().map(|k| ball.iter().find(|b| b.0 == *k).map(|b| b.1.clone()).or_else(|| Some(prod(vec![Term::rat(1, 2), sum(vec![spans[*k].0.clone()?, spans[*k].1.clone()?])])))).collect::<Option<_>>()?;
                (across, Box::new(move |_| Some(c.clone())))
            }
            Body::Flat(fixed) => {
                let across: Vec<usize> = fixed.iter().map(|f| self.names.iter().position(|v| *v == f.0)).collect::<Option<_>>()?;
                let names = self.names.clone();
                let fixed = fixed.clone();
                (across, Box::new(move |free| Some(fixed.iter().map(|f| put(&f.1, &names.iter().cloned().zip(free.iter().cloned()).collect::<Vec<_>>())).collect())))
            }
            Body::Shell { ball, .. } => {
                let c: Vec<Term> = ball.iter().map(|b| b.1.clone()).collect();
                (ball.iter().map(|b| b.0).collect(), Box::new(move |_| Some(c.clone())))
            }
        };
        let sizes: Vec<Term> = [(1, 1), (2, 1), (1, 2), (3, 1), (3, 2), (1, 4), (3, 4), (5, 2), (4, 1), (5, 1), (1, 10), (6, 1), (8, 1), (10, 1), (5, 4), (7, 4), (9, 10), (11, 10), (1, 5), (3, 5), (4, 5), (6, 5), (7, 5), (12, 1), (15, 1), (20, 1), (30, 1), (50, 1), (100, 1), (1, 20), (1, 50), (1, 100), (1, 1000)]
            .iter()
            .map(|(a, b)| Term::rat(*a, *b))
            .collect();
        let shifts = [0, 1, -1, 2, -2, 3, 5, -7, 10];
        let free: Vec<usize> = (0..n).filter(|k| !across.contains(k)).collect();
        let tries = if free.is_empty() { 1 } else { shifts.len() };
        for t in 0..tries {
            let base: Vec<Term> = (0..n).map(|k| free.iter().position(|f| *f == k).map_or(Term::zero(), |j| Term::int(shifts[(t * (j + 1)) % shifts.len()]))).collect();
            let Some(at) = center(&base) else { continue };
            for r in &sizes {
                let level = term::mul(vec![r.clone(), r.clone()]);
                let ball: Vec<(usize, Term, Term)> = across.iter().zip(&at).map(|(k, c)| (*k, c.clone(), Term::one())).collect();
                let spans: Vec<(End, End)> = (0..n).map(|k| if across.contains(&k) { (None, None) } else { (Some(base[k].clone()), Some(base[k].clone())) }).collect();
                let disc = Body::Axis { ball: ball.clone(), level: level.clone(), spans };
                // 自分の穴（の、この切り口）を囲む
                let far = sum(std::iter::once(level.clone()).chain(ball.iter().map(|(k, c, _)| term::neg(term::pow(term::sub(sym(&self.names[*k]), c.clone()), Term::int(2))))).collect());
                let holds = own.iter().all(|b| match b {
                    Body::Flat(_) => true,
                    b => b.within(&far, true, &self.names) == Some(true),
                });
                // 平らな穴どうしの切り口は、円板の中の点との比べ
                let clear = others.iter().all(|o| disc.clear_of(o, &self.names));
                if holds && clear && self.keep.iter().all(|(h, _)| disc.within(h, true, &self.names) == Some(true)) {
                    let axis = if let Body::Flat(fixed) = own[0] { fixed.iter().map(|f| f.1.clone()).collect() } else { at.clone() };
                    let thin = own.len() == 1 && own[0].as_flat(&self.names).is_some();
                    return Some(Cycle { across: across.clone(), center: at, axis, radius: r.clone(), base, thin, names: self.names.clone() });
                }
            }
        }
        None
    }
}

impl Body {
    /// 切り口の円板が、ほかの集合と離れているか
    fn clear_of(&self, other: &Body, names: &[String]) -> bool {
        let Body::Axis { ball, level, spans } = self else { return false };
        if let Body::Flat(fixed) = other {
            // 切り口の座標を止めて、残りの座標で平方の和の下限を比べる
            let held: Vec<Term> = spans.iter().enumerate().filter_map(|(k, e)| Some(term::sub(sym(&names[k]), e.0.clone()?))).collect();
            let eqs: Vec<Term> = fixed.iter().map(|(v, e)| term::sub(sym(v), e.clone())).chain(held).collect();
            return match solved(&eqs, names) {
                None => false,
                Some(None) => true,
                Some(Some(all)) => {
                    let far = sum(ball.iter().map(|(k, c, _)| term::pow(term::sub(sym(&names[*k]), c.clone()), Term::int(2))).chain([term::neg(level.clone())]).collect());
                    quad(&put(&far, &all), names).and_then(|q| q.lowest()).flatten().and_then(|t| sign(&t)) == Some(1)
                }
            };
        }
        self.meets(other, names) == Some(Meet::Apart)
    }
}

/// 穴を囲む球面（1 次元なら円、2 次元なら球面）
#[derive(Debug, Clone)]
pub(super) struct Cycle {
    /// 囲む向きの座標の番号
    pub across: Vec<usize>,
    pub center: Vec<Term>,
    pub radius: Term,
    /// 中心の、残りの座標の式（斜めの直線を囲むとき。ほかは [`Cycle::center`] と同じ）
    pub axis: Vec<Term>,
    /// 残りの座標の値（番号は座標の番号）
    pub base: Vec<Term>,
    /// 抜いたのが、点か平らな集合（円板・箱でない）
    thin: bool,
    names: Vec<String>,
}

/// 見せるための式: スライダーを動かした途中の、分母の長い分数は小数 3 桁に
pub(super) fn rounded(t: &Term) -> Term {
    match t {
        Term::Num(q) if *q.denominator() > num::Nat::from(10_000u32) => Term::Num(num::rat_of_literal((number(t).unwrap_or(0.0) * 1e3).round() / 1e3).unwrap_or_else(|| q.clone())),
        Term::Add(v) => term::add(v.iter().map(rounded).collect()),
        Term::Mul(v) => term::mul(v.iter().map(rounded).collect()),
        Term::Pow(b, e) => term::pow(rounded(b), rounded(e)),
        t => t.clone(),
    }
}

fn words(t: &Term) -> String {
    crate::views::forms::value_words(&rounded(t))
}

impl Cycle {
    /// 「円 x² + y² = 1」「円 (x − 2)² + y² = 1、z = 0」「球面 …」
    pub(super) fn text(&self) -> String {
        let square = |(k, c): (&usize, &Term)| {
            let v = crate::expand::screen_name(&self.names[*k]);
            match sign(c) {
                Some(0) => format!("{v}²"),
                Some(-1) => format!("({v} + {})²", words(&tidy(&term::neg(c.clone())))),
                _ => format!("({v} − {})²", words(c)),
            }
        };
        let left = self.across.iter().zip(&self.center).map(square).collect::<Vec<_>>().join(" + ");
        let held: String = (0..self.names.len()).filter(|k| !self.across.contains(k)).map(|k| format!("、{} = {}", crate::expand::screen_name(&self.names[k]), crate::views::forms::value_words(&self.base[k]))).collect();
        let what = match self.across.len() {
            2 => "円",
            3 => "球面",
            _ => "超球面",
        };
        format!("{what} {left} = {}{held}", crate::views::forms::value_words(&tidy(&term::pow(self.radius.clone(), Term::int(2)))))
    }

    /// 「原点」「点 (1, 0)」「直線 x = 0, y = 0」
    pub(super) fn hole(&self) -> String {
        if self.across.len() == self.names.len() {
            let all: Vec<String> = self.center.iter().map(words).collect();
            return match self.thin {
                true if self.center.iter().all(Term::is_zero) => "原点".into(),
                true => format!("点 ({})", all.join(", ")),
                false => format!("中心 ({}) の穴", all.join(", ")),
            };
        }
        let list: Vec<String> = self.across.iter().zip(&self.axis).map(|(k, c)| format!("{} = {}", crate::expand::screen_name(&self.names[*k]), words(c))).collect();
        format!("{} {}", if self.thin { "直線" } else { "柱の軸" }, list.join(", "))
    }
}

// ---------------------------------------------------------------------------
// 範囲の文を読む
// ---------------------------------------------------------------------------

impl Book<'_> {
    /// 範囲の点の成分の数（範囲に読めなければ None）
    pub(super) fn arity(&self, set: &str, depth: usize) -> Option<usize> {
        let set = bare(set);
        if depth > DEEP {
            return None;
        }
        for by in ['∖', '∩', '∪'] {
            let parts = crate::views::split_outside(set, by)?;
            if parts.len() > 1 {
                return parts.iter().find_map(|p| self.arity(&p.text, depth + 1));
            }
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let parts = crate::views::split_outside(inner, '∣')?;
            let head = crate::views::split_outside(&parts.first()?.text, '∈')?.first()?.text.clone();
            let first = if parts.len() == 1 { crate::views::split_args(&head)?.first()?.text.clone() } else { head };
            let point = first.trim().strip_prefix('(').and_then(|s| s.strip_suffix(')')).map(|s| s.to_string());
            return Some(point.and_then(|s| crate::views::split_args(&s)).map_or(1, |v| v.len()));
        }
        if let Some(v) = self.boxes(set, 1) {
            return Some(v.len());
        }
        let name = crate::views::unwritten(set);
        let (args, right) = self.sides(&name).filter(|_| crate::views::written(&name) == set && !self.params.contains_key(&name))?;
        args.is_empty().then(|| self.arity(right, depth + 1))?
    }

    /// 範囲の文を読む。`names` は座標の名前（成分の順）
    pub(super) fn holed(&self, set: &str, names: &[String]) -> Result<Place, String> {
        if names.len() > WIDE {
            return Err(format!("範囲の次元が大きすぎます（{WIDE} 次元まで）"));
        }
        let mut out = Place::new(names, String::new());
        self.keep_set(set, &mut out, 0)?;
        out.text = shown_set(set);
        if out.keep.iter().any(|(h, s)| h.is_number() && sign(h).is_some_and(|v| v < i32::from(*s))) {
            return Err("範囲が空です".into());
        }
        Ok(out)
    }

    /// 範囲を、残す条件と抜いた集合に
    fn keep_set(&self, set: &str, out: &mut Place, depth: usize) -> Result<(), String> {
        let unknown = || KINDS.to_string();
        if depth > DEEP {
            return Err("範囲の定義が、自分自身を使っています".into());
        }
        let set = bare(set);
        let parts = crate::views::split_outside(set, '∖').ok_or_else(unknown)?;
        if parts.len() > 1 {
            self.keep_set(&parts[0].text, out, depth + 1)?;
            for p in &parts[1..] {
                self.drop_set(&p.text, out, depth + 1)?;
            }
            return Ok(());
        }
        let parts = crate::views::split_outside(set, '∩').ok_or_else(unknown)?;
        if parts.len() > 1 {
            return parts.iter().try_for_each(|p| self.keep_set(&p.text, out, depth + 1));
        }
        if let Some(solid) = self.interval_box(set, &out.names) {
            solid.pos.into_iter().for_each(|(h, s)| out.keep.push((h, s)));
            return Ok(());
        }
        if let Some((names, conds)) = self.builder(set, &out.names)? {
            if names.is_some() {
                return Err(unknown());
            }
            return conds.iter().try_for_each(|c| self.keep_condition(c, out, depth + 1));
        }
        let right = self.set_named(set).ok_or_else(unknown)?;
        self.keep_set(&right, out, depth + 1)
    }

    /// 名前の集合の右辺
    fn set_named(&self, set: &str) -> Option<String> {
        let name = crate::views::unwritten(set);
        let (args, right) = self.sides(&name).filter(|_| crate::views::written(&name) == set && !self.params.contains_key(&name))?;
        args.is_empty().then(|| right.to_string())
    }

    /// 条件 1 つ（文字は、もう座標の名前）
    fn keep_condition(&self, cond: &str, out: &mut Place, depth: usize) -> Result<(), String> {
        let unknown = || KINDS.to_string();
        // (x,y)≠(0,0)・x²+y²≠0・(x,y)∉D・¬(…)
        if let Some([a, b]) = pair(cond, '≠') {
            let solid = self.equals(&a, &b, &out.names).ok_or_else(unknown)?;
            match &solid.zero[..] {
                [g] => out.require(g.clone(), Need::Nonzero),
                _ => out.remove(solid),
            }
            return Ok(());
        }
        if let Some([a, b]) = pair(cond, '∉') {
            let (set, names) = (b, point_names(&a));
            return if names == out.names { self.drop_set(&set, out, depth + 1) } else { Err(unknown()) };
        }
        if let Some((a, set)) = split_member(cond) {
            let names = point_names(&a);
            if names == out.names {
                return self.keep_set(&set, out, depth + 1);
            }
            let solid = self.interval_box(&set, &names).ok_or_else(unknown)?;
            out.keep.extend(solid.pos);
            return Ok(());
        }
        let solid = self.relations(cond, &out.names).ok_or_else(unknown)?;
        if !solid.zero.is_empty() {
            return Err("等式で書いた範囲（曲線・曲面）は、まだ扱えません（中身のある範囲から、点・円板・直線を抜いて書いてください）".into());
        }
        for (h, s) in solid.pos {
            if quad(&h, &out.names).is_some() {
                out.keep_where(h, s);
            } else {
                return Err(unknown());
            }
        }
        Ok(())
    }

    /// 抜く集合
    fn drop_set(&self, set: &str, out: &mut Place, depth: usize) -> Result<(), String> {
        let unknown = || KINDS.to_string();
        if depth > DEEP {
            return Err("範囲の定義が、自分自身を使っています".into());
        }
        let set = bare(set);
        if set == "∅" {
            return Ok(());
        }
        let parts = crate::views::split_outside(set, '∪').ok_or_else(unknown)?;
        if parts.len() > 1 {
            return parts.iter().try_for_each(|p| self.drop_set(&p.text, out, depth + 1));
        }
        if let Some(solid) = self.interval_box(set, &out.names) {
            out.remove(solid);
            return Ok(());
        }
        // 点の並び
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')).filter(|s| crate::views::split_outside(s, '∣').is_some_and(|v| v.len() == 1)) {
            for p in crate::views::split_args(inner).ok_or_else(unknown)? {
                let left = format!("({})", out.names.iter().map(|v| crate::views::written(v)).collect::<Vec<_>>().join(","));
                let solid = self.equals(&left, &p.text, &out.names).filter(|s| s.zero.len() == out.names.len()).ok_or("抜く点の成分の数が、範囲の次元と違います")?;
                out.remove(solid);
            }
            return Ok(());
        }
        if let Some((extra, conds)) = self.builder(set, &out.names)? {
            let mut solid = Solid { zero: extra.unwrap_or_default(), pos: Vec::new() };
            for c in conds {
                if let Some((a, set)) = split_member(&c) {
                    let names = point_names(&a);
                    if names == out.names {
                        // x ∈ [0,1] だけの条件・名前の集合
                        if let Some(s) = self.interval_box(&set, &names) {
                            solid.pos.extend(s.pos);
                            continue;
                        }
                        return self.drop_set(&set, out, depth + 1);
                    }
                    solid.pos.extend(self.interval_box(&set, &names).ok_or_else(unknown)?.pos);
                    continue;
                }
                let s = self.relations(&c, &out.names).ok_or_else(unknown)?;
                solid.zero.extend(s.zero);
                solid.pos.extend(s.pos);
            }
            out.remove(solid);
            return Ok(());
        }
        let right = self.set_named(set).ok_or_else(unknown)?;
        self.drop_set(&right, out, depth + 1)
    }

    /// 区間の直積 `[0,1]×(a,∞)`・`ℝ^(3)` の条件
    fn interval_box(&self, set: &str, names: &[String]) -> Option<Solid> {
        let sides = self.boxes(set, 1).filter(|v| v.len() == names.len())?;
        // 端の数を含まない丸括弧が 1 つでもあるか（座標ごとには分けない）
        let round = crate::views::split_outside(bare(set), '×').is_some_and(|v| v.iter().any(|f| f.text.trim_start().starts_with('(') && f.text.contains(',')));
        let far = |s: &str| matches!(s.replace(' ', "").as_str(), "∞" | "-∞" | "+∞");
        let mut pos = Vec::new();
        for (v, (a, b)) in names.iter().zip(&sides) {
            if !far(a) {
                pos.push((minus(&sym(v), &self.constant(a)?), round));
            }
            if !far(b) {
                pos.push((minus(&self.constant(b)?, &sym(v)), round));
            }
        }
        Some(Solid { zero: Vec::new(), pos })
    }

    /// `⦃点∣条件⦄` の条件（点の文字は座標の名前に替える）。点の成分が座標そのものでなければ、その等式も
    #[allow(clippy::type_complexity)]
    fn builder(&self, set: &str, names: &[String]) -> Result<Option<(Option<Vec<Term>>, Vec<String>)>, String> {
        let unknown = || KINDS.to_string();
        let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) else { return Ok(None) };
        let parts = crate::views::split_outside(inner, '∣').ok_or_else(unknown)?;
        let [point, conds] = &parts[..] else { return Err(unknown()) };
        let mut list: Vec<String> = crate::views::split_args(&conds.text).ok_or_else(unknown)?.into_iter().flat_map(|c| conjuncts(&c.text)).collect();
        // ⦃(x,y)∈ℝ^(2)∣…⦄
        let point = match split_member(&point.text) {
            Some((p, set)) => {
                list.insert(0, format!("{p}∈{set}"));
                p
            }
            None => point.text.clone(),
        };
        let inner = point.trim().strip_prefix('(').and_then(|s| s.strip_suffix(')')).map_or(point.clone(), |s| s.to_string());
        let comps: Vec<String> = crate::views::split_args(&inner).ok_or_else(unknown)?.into_iter().map(|a| a.text).collect();
        if comps.len() != names.len() {
            return Err(format!("範囲の点の成分は {} 個ですが、座標は {} 個です", comps.len(), names.len()));
        }
        // 成分が文字 1 つなら、その座標の名前
        let mut with: BTreeMap<String, String> = BTreeMap::new();
        for (c, v) in comps.iter().zip(names) {
            let word = Text::read(c).filter(|t| t.toks.len() == 1).and_then(|t| t.var(0).map(String::from)).filter(|w| !self.params.contains_key(w));
            if let Some(w) = word {
                with.entry(w).or_insert_with(|| crate::views::written(v));
            }
        }
        let renamed = |s: &str| self.substitute(s, &with).map(|s| s.trim().to_string());
        let mut extra = Vec::new();
        for (c, v) in comps.iter().zip(names) {
            let new = renamed(c)?;
            if bare(&new) != crate::views::written(v) {
                extra.push(minus(&sym(v), &self.value(&new, names).ok_or_else(unknown)?));
            }
        }
        let same = with.iter().all(|(a, b)| *a == crate::views::unwritten(b));
        let conds = list.iter().map(|c| if same { Ok(c.clone()) } else { self.renamed(c, &with) }).collect::<Result<Vec<_>, _>>()?;
        Ok(Some(((!extra.is_empty()).then_some(extra), conds)))
    }

    /// 条件の文の文字を替える（∈ の右の集合の中は、その集合の文字なので替えない）
    fn renamed(&self, cond: &str, with: &BTreeMap<String, String>) -> Result<String, String> {
        if let Some((a, set)) = split_member(cond) {
            return Ok(format!("{}∈{set}", self.renamed(&a, with)?));
        }
        let t = Text::read(cond).ok_or_else(|| KINDS.to_string())?;
        let mut out = String::new();
        for k in 0..t.toks.len() {
            let word = t.var(k).and_then(|v| with.get(v)).cloned().unwrap_or_else(|| t.slice(k, k + 1));
            super::read::glue(&mut out, &word);
        }
        Ok(out.trim().to_string())
    }

    /// 等しい・等しくないの両側の差（組なら成分ごと）
    fn equals(&self, a: &str, b: &str, names: &[String]) -> Option<Solid> {
        let list = |s: &str| {
            let inner = s.trim().strip_prefix('(').and_then(|x| x.strip_suffix(')')).and_then(crate::views::split_args).filter(|v| v.len() > 1);
            inner.map_or_else(|| vec![s.to_string()], |v| v.into_iter().map(|a| a.text).collect::<Vec<_>>())
        };
        let (a, b) = (list(a), list(b));
        // (x,y)≠0 も
        let b = if b.len() == 1 && a.len() > 1 && bare(&b[0]) == "0" { vec!["0".to_string(); a.len()] } else { b };
        if a.len() != b.len() {
            return None;
        }
        let zero = a.iter().zip(&b).map(|(a, b)| Some(minus(&self.value(a, names)?, &self.value(b, names)?))).collect::<Option<Vec<_>>>()?;
        Some(Solid { zero, pos: Vec::new() })
    }

    /// 大小と等号の並び `a<=x<=b`・`x=y=0`
    fn relations(&self, cond: &str, names: &[String]) -> Option<Solid> {
        let t = Text::read(cond)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        if cuts.is_empty() {
            return None;
        }
        let mut from = 0;
        let mut parts = Vec::new();
        for c in cuts.iter().copied().chain([n]) {
            parts.push(t.slice(from, c));
            from = c + 1;
        }
        let far = |s: &str| matches!(s.replace(' ', "").as_str(), "∞" | "-∞" | "+∞");
        let mut out = Solid::default();
        for (k, c) in cuts.iter().enumerate() {
            let (a, b) = (&parts[k], &parts[k + 1]);
            if far(a) || far(b) {
                continue;
            }
            let Tok::Rel(rel) = &t.toks[*c].tok else { return None };
            if *rel == Rel::Eq {
                out.zero.extend(self.equals(a, b, names)?.zero);
                continue;
            }
            let (l, r) = (self.value(a, names)?, self.value(b, names)?);
            out.pos.push(match rel {
                Rel::Le | Rel::Lt => (minus(&r, &l), *rel == Rel::Lt),
                _ => (minus(&l, &r), *rel == Rel::Gt),
            });
        }
        Some(out)
    }
}

/// 括弧の外の記号 `by` 1 つで分けた両側
fn pair(text: &str, by: char) -> Option<[String; 2]> {
    let parts = crate::views::split_outside(bare(text), by)?;
    let [a, b] = &parts[..] else { return None };
    Some([a.text.clone(), b.text.clone()])
}

fn point_names(s: &str) -> Vec<String> {
    Text::read(s).map(|t| names_of(&t)).unwrap_or_default()
}

/// 範囲の文の、行の下に書く形（ℝ²∖{(0, 0)}）
pub(super) fn shown_set(set: &str) -> String {
    let mut out = String::new();
    let mut s = bare(set).to_string();
    for (a, b) in [("^(2)", "²"), ("^(3)", "³"), ("^(4)", "⁴"), ("⦃", "{"), ("⦄", "}"), ("∣", " | "), ("<=", " ≤ "), (">=", " ≥ "), ("∖", " ∖ "), ("-", "−")] {
        s = s.replace(a, b);
    }
    for c in s.chars() {
        match c {
            ' ' if out.ends_with(' ') => {}
            ',' => out.push_str(", "),
            c => out.push(c),
        }
    }
    out.trim().to_string()
}
