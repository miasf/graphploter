//! 条件で書いた範囲 `⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄` を、片のもとの範囲（文字ごとの端）と写像に直す（文書 39 の WF3）。
//!
//! 図形の名前では見分けず、条件の式の形だけで決める:
//!
//! 1. 1 つの文字について 1 次の等式（$z=x^2+y^2$）は、解いて代入する
//! 2. 1 つの文字について 1 次の不等式だけなら、その文字の下の端と上の端にして外す。残りの文字には「下の端 ≤ 上の端」の条件が付く（箱・単体・$g(x)\le y\le h(x)$・柱）
//! 3. 残りの 2 つ以上の文字の 2 次式の条件なら、極座標・球座標（円板・円環・楕円・球殻・球面・半球・帯・4 次元の球）。交差項 $xy$ があれば、先に平方完成
//!    $Q=\sum d_k\bigl(w_k+\sum_{j<k}M_{kj}w_j\bigr)^2$ で消す（斜めの楕円）。$K-P(w)$ の $P$ が正の同次式（$x^4+y^4\le1$）なら、動径を $r=(K/P(\text{向き}))^{1/d}$ に
//! 4. どの条件でもつながっていない文字の組（$|z|\le1$ と $|w|\le1$）は、組ごとに直して掛け合わせる
//!
//! 平面の範囲の $\cup$・$\cap$・$\setminus$ と、上で直せない平面の範囲は [`super::sweep`]
//!
//! 直せない範囲は None（呼ぶ側は、今までの数値の道に任せる）。端はどれも、スライダーの今の値を入れた数の式

use std::collections::BTreeMap;

use super::chains::{number, plainly, put, tidy, uses, Arg, CUT};
use super::read::{Book, Text};
use crate::exact::diff::diff;
use crate::exact::term::{self, Atom, Term};
use crate::functions::Func;
use crate::parser::{Rel, Tok};
use fieldnum::exterior;

/// 条件を解いた範囲
pub(super) struct Region {
    pub args: Vec<Arg>,
    /// もとの文字を、新しい文字で書いた式（同じ文字のままなら無い）
    pub comps: BTreeMap<String, Term>,
    /// 新しい文字の順が、もとの向きと逆
    pub flip: bool,
    pub sense: String,
    pub open: bool,
    pub cut: bool,
    pub collapsed: Vec<String>,
    /// 端の面の名前（[`super::chains::Cell::marks`]）
    pub marks: Vec<(String, bool, String)>,
    /// 交差項のある 2 次式・同次式の範囲
    pub fine: bool,
}

/// 「式 ≥ 0」の条件
#[derive(Clone)]
struct Bound {
    g: Term,
}

/// 解いている途中
struct Work<'a> {
    vars: &'a [String],
    left: Vec<String>,
    bounds: Vec<Bound>,
    equals: Vec<Term>,
    comps: BTreeMap<String, Term>,
    /// 外した文字（後で外したものほど、並びの前）
    tail: Vec<Arg>,
    collapsed: Vec<String>,
    cut: bool,
    marks: Vec<(String, bool, String)>,
    fine: bool,
    /// 端の ∞ を球で切る
    round: bool,
}

const EMPTY: &str = "範囲が空です（条件を満たす点がありません）";

fn sym(v: &str) -> Term {
    Term::Sym(v.into())
}

fn slope(g: &Term, v: &str) -> Option<Term> {
    diff(g, v).ok().map(|d| tidy(&d))
}

fn minus(a: &Term, b: &Term) -> Term {
    tidy(&term::sub(a.clone(), b.clone()))
}

fn pi(n: i64, d: u64) -> Term {
    term::mul(vec![Term::rat(n, d), Term::Atom(Atom::Pi)])
}

/// 動径を決める式の形: 中心・軸ごとの倍率と、交差項を消す入れ替え
#[derive(Clone)]
struct Shape {
    centers: Vec<Term>,
    /// 平方完成 $u_k=w_k+\sum_{j<k}M_{kj}w_j$ の $M_{kj}$（交差項が無ければすべて 0）
    lean: Vec<Vec<Term>>,
    ratios: Vec<Term>,
    /// 2 次でない同次式 $P$（中心を原点に移した式）と、その次数
    power: Option<(Term, i64)>,
}

impl Shape {
    fn same(&self, o: &Shape) -> bool {
        let equal = |a: &Term, b: &Term| minus(a, b).is_zero();
        let kind = match (&self.power, &o.power) {
            (None, None) => true,
            (Some((p, d)), Some((q, e))) => d == e && equal(p, q),
            _ => false,
        };
        kind && self.centers.iter().zip(&o.centers).chain(self.ratios.iter().zip(&o.ratios)).chain(self.lean.iter().flatten().zip(o.lean.iter().flatten())).all(|(a, b)| equal(a, b))
    }

    /// 文字 k が、ほかの文字とまざらないか
    fn upright(&self, k: usize) -> bool {
        self.power.is_some() || self.lean[k].iter().all(Term::is_zero)
    }
}

/// 2 次式 $\pm A(\sum_k\rho_k u_k^2-K)$（$u_k$ は中心からの、平方完成した文字）か、同次式 $\pm(P-K)$
pub(super) struct Quadric {
    shape: Shape,
    /// 符号が −（条件は $\sum\le K$）
    inside: bool,
    level: Term,
}

pub(super) fn quadric(g: &Term, vars: &[String]) -> Option<Quadric> {
    let n = vars.len();
    let zero: Vec<(String, Term)> = vars.iter().map(|v| (v.clone(), Term::zero())).collect();
    let first: Vec<Term> = vars.iter().map(|v| slope(g, v)).collect::<Option<_>>()?;
    let mut s: Vec<Vec<Term>> = first.iter().map(|f| vars.iter().map(|v| slope(f, v)).collect::<Option<_>>()).collect::<Option<_>>()?;
    if s.iter().flatten().any(|t| number(t).is_none()) {
        return None;
    }
    // 後ろの文字から平方完成: S = Mᵀ D M（M は対角が 1 の下三角）
    let mut lean = vec![vec![Term::zero(); n]; n];
    let mut second = vec![Term::zero(); n];
    for k in (0..n).rev() {
        number(&s[k][k]).filter(|d| d.abs() > 1e-12)?;
        second[k] = s[k][k].clone();
        for j in 0..k {
            lean[k][j] = tidy(&term::div(s[k][j].clone(), second[k].clone()));
        }
        for i in 0..k {
            for j in 0..k {
                let part = term::mul(vec![s[i][k].clone(), lean[k][j].clone()]);
                s[i][j] = minus(&s[i][j], &part);
            }
        }
    }
    let sign = number(&second[0])?;
    if second.iter().any(|s| number(s).is_none_or(|s| s * sign <= 0.0)) {
        return None;
    }
    // 中心: Mᵀ D M m = −b
    let mut z: Vec<Term> = first.iter().map(|f| put(f, &zero)).collect();
    for k in (0..n).rev() {
        for i in k + 1..n {
            z[k] = minus(&z[k], &term::mul(vec![lean[i][k].clone(), z[i].clone()]));
        }
    }
    let mut centers: Vec<Term> = Vec::new();
    for k in 0..n {
        let mut m = tidy(&term::neg(term::div(z[k].clone(), second[k].clone())));
        for (j, c) in centers.iter().enumerate() {
            m = minus(&m, &term::mul(vec![lean[k][j].clone(), c.clone()]));
        }
        centers.push(m);
    }
    let ratios = second.iter().map(|s| tidy(&term::div(s.clone(), second[0].clone()))).collect();
    let at: Vec<(String, Term)> = vars.iter().cloned().zip(centers.iter().cloned()).collect();
    let top = put(g, &at);
    // g = (s/2)·(Σ ρ u² − K)、中心での値は −(s/2) K
    let level = tidy(&term::neg(term::div(term::mul(vec![Term::int(2), top]), second[0].clone())));
    Some(Quadric { shape: Shape { centers, lean, ratios, power: None }, inside: sign < 0.0, level })
}

impl Quadric {
    /// 円なら「(x − 1)² + y² = 1/4」の形の名前（ほかの曲線は None）
    pub(super) fn circle_words(&self, vars: &[String]) -> Option<String> {
        let s = &self.shape;
        if s.power.is_some() || !(0..vars.len()).all(|k| s.upright(k)) || !s.ratios.iter().all(|r| r.is_one()) {
            return None;
        }
        let square = |(v, c): (&String, &Term)| {
            let v = crate::expand::screen_name(v);
            match number(c)? {
                0.0 => Some(format!("{v}²")),
                x => Some(format!("({v} {} {})²", if x > 0.0 { "−" } else { "+" }, crate::views::forms::value_words(&if x > 0.0 { c.clone() } else { tidy(&term::neg(c.clone())) }))),
            }
        };
        let sum: Vec<String> = vars.iter().zip(&s.centers).map(square).collect::<Option<_>>()?;
        Some(format!("{} = {}", sum.join(" + "), crate::views::forms::value_words(&self.level)))
    }

    /// 平面の曲線 $\sum=K$ の点を、中心からの角 θ で書いた式
    pub(super) fn loop_at(&self, theta: &Term, vars: &[String]) -> Option<[Term; 2]> {
        let s = &self.shape;
        let (cos, sin) = (term::call(Func::Cos, vec![theta.clone()]), term::call(Func::Sin, vec![theta.clone()]));
        number(&self.level).filter(|k| *k > 0.0)?;
        let place = |k: usize, t: Term| tidy(&term::add(vec![s.centers[k].clone(), t]));
        Some(match &s.power {
            Some((p, d)) => {
                let Term::Sym(name) = theta else { return None };
                let along = put(p, &vars.iter().cloned().zip([cos.clone(), sin.clone()]).collect::<Vec<_>>());
                if !positive_on(&along, &[Arg { name: name.clone(), lo: Term::zero(), hi: pi(2, 1) }]) {
                    return None;
                }
                let r = term::mul(vec![term::pow(self.level.clone(), Term::rat(1, *d as u64)), term::pow(along, Term::rat(-1, *d as u64))]);
                [place(0, term::mul(vec![r.clone(), cos])), place(1, term::mul(vec![r, sin]))]
            }
            None => {
                let r = tidy(&term::pow(self.level.clone(), Term::rat(1, 2)));
                let x = term::mul(vec![r.clone(), cos]);
                let y = term::mul(vec![r, term::pow(s.ratios[1].clone(), Term::rat(-1, 2)), sin]);
                [place(0, x.clone()), place(1, term::sub(y, term::mul(vec![s.lean[1][0].clone(), x])))]
            }
        })
    }

    /// 曲線の上の点 (x, y) の cos θ
    pub(super) fn cosine(&self, x: &Term, y: &Term) -> Option<Term> {
        let s = &self.shape;
        let u = minus(x, &s.centers[0]);
        let r = match &s.power {
            None => tidy(&term::pow(self.level.clone(), Term::rat(1, 2))),
            Some(_) => {
                let v = minus(y, &s.centers[1]);
                tidy(&term::pow(term::add(vec![term::mul(vec![u.clone(), u.clone()]), term::mul(vec![v.clone(), v])]), Term::rat(1, 2)))
            }
        };
        number(&r).filter(|r| *r > 0.0)?;
        Some(tidy(&term::div(u, r)))
    }

    /// 曲線の上の点が、sin θ > 0 の側か
    pub(super) fn above(&self, x: f64, y: f64) -> Option<bool> {
        let s = &self.shape;
        let (m, n, lean) = (number(&s.centers[0])?, number(&s.centers[1])?, number(&s.lean[1][0])?);
        Some(y - n + lean * (x - m) > 0.0)
    }
}

/// 条件の式 $\pm(K-P)$。$P$ は、中心を原点に移すと同次の多項式（次数 4 以上の偶数）
pub(super) fn homogeneous(g: &Term, vars: &[String]) -> Option<Quadric> {
    let degree = |v: &String| crate::exact::solve::poly_in(g, v).map(|c| c.len() as i64 - 1);
    let d = vars.iter().map(degree).collect::<Option<Vec<_>>>()?.into_iter().max()?;
    if !(4..=12).contains(&d) || d % 2 == 1 {
        return None;
    }
    // 中心: 文字ごとに、d − 1 回微分した式 d!·a (w − m) の根（ほかの文字が残れば 0）
    let center = |v: &String| -> Option<Term> {
        let top = (1..d).try_fold(g.clone(), |t, _| slope(&t, v))?;
        let by = slope(&top, v).filter(|s| number(s).is_some_and(|s| s != 0.0))?;
        let m = tidy(&term::sub(sym(v), term::div(top, by)));
        m.is_number().then_some(m)
    };
    let centers: Vec<Term> = vars.iter().map(|v| center(v).unwrap_or_else(Term::zero)).collect();
    let moved = put(g, &vars.iter().zip(&centers).map(|(v, c)| (v.clone(), term::add(vec![sym(v), c.clone()]))).collect::<Vec<_>>());
    let k = put(&moved, &vars.iter().map(|v| (v.clone(), Term::zero())).collect::<Vec<_>>());
    let p = minus(&k, &moved);
    // P(2w) = 2^d P(w): 次数の違う項があれば、どれかの次数の項が残る
    let wide = put(&p, &vars.iter().map(|v| (v.clone(), term::mul(vec![Term::int(2), sym(v)]))).collect::<Vec<_>>());
    if !minus(&wide, &term::mul(vec![Term::int(1i64 << d), p.clone()])).is_zero() {
        return None;
    }
    let sign = number(&put(&p, &vars.iter().enumerate().map(|(i, v)| (v.clone(), Term::int(i64::from(i == 0)))).collect::<Vec<_>>())).filter(|s| *s != 0.0)?;
    let (p, k) = if sign > 0.0 { (p, k) } else { (tidy(&term::neg(p)), tidy(&term::neg(k))) };
    let n = vars.len();
    Some(Quadric { shape: Shape { centers, lean: vec![vec![Term::zero(); n]; n], ratios: vec![Term::one(); n], power: Some((p, d)) }, inside: sign > 0.0, level: k })
}

impl Book<'_> {
    /// 条件の並びを解く。`vars` は点の文字（写像なら引数）
    pub(super) fn solved(&self, vars: &[String], conds: &[String]) -> Result<Option<Region>, String> {
        let mut w = Work { vars, left: vars.to_vec(), bounds: Vec::new(), equals: Vec::new(), comps: BTreeMap::new(), tail: Vec::new(), collapsed: Vec::new(), cut: false, marks: Vec::new(), fine: false, round: self.round_cut.get() };
        let mut open = false;
        for c in conds {
            let Some(()) = self.condition(c, vars, &mut w, &mut open) else { return Ok(None) };
        }
        let written = w.equals.len();
        if !w.solve_equations() {
            return Ok(None);
        }
        // 解けずに残った等式と、残った文字（今までの積分も、この文字の空間で向きを決める）
        let (faces, base) = (w.equals.clone(), w.left.clone());
        let Some(head) = w.reduce(&|v: &str| self.params.contains_key(v) || self.sides(v).is_some())? else { return Ok(None) };
        let Work { mut comps, tail, collapsed, cut, marks, fine, .. } = w;
        let mut args = head.args;
        args.extend(tail.into_iter().rev());
        // 新しい文字で書く
        let with: Vec<(String, Term)> = head.comps.into_iter().collect();
        args.iter_mut().for_each(|a| {
            a.lo = put(&a.lo, &with);
            a.hi = put(&a.hi, &with);
        });
        comps.values_mut().for_each(|c| *c = put(c, &with));
        comps.extend(with);
        // 向き: 文字の順。等式 1 つの曲線・曲面は、今までの線積分・面積分と同じ F = 左辺 − 右辺 から
        let order: Vec<usize> = head.order.iter().chain(args.iter().skip(head.args_len).map(|a| &a.name)).filter_map(|v| base.iter().position(|w| w == v)).collect();
        let mut flip = exterior::sorted(&order).is_some_and(|s| s.1) != head.odd;
        let shown = |v: &[String]| v.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", ");
        let mut sense = match (written, &base[..]) {
            (0, _) => format!("座標の順 ({}) が正", shown(vars)),
            (_, [v]) => format!("{} が増える向き", crate::expand::screen_name(v)),
            _ => format!("({}) の順が正", shown(&base)),
        };
        if !faces.is_empty() {
            let point: Vec<Term> = base.iter().map(|v| comps.get(v).cloned().unwrap_or_else(|| sym(v))).collect();
            let Some(positive) = outward(&faces, &base, &point, &args) else { return Ok(None) };
            flip = !positive;
            sense = match base.len() {
                2 => format!("({}) 平面で、内側（左辺 < 右辺）を左に見る向き", shown(&base)),
                n if n > 3 => "外向き（左辺 − 右辺が増える側）を先頭に置いた向き".into(),
                _ => "法線は、左辺 − 右辺が増える側（球面なら外向き）".into(),
            };
        }
        Ok(Some(Region { args, comps, flip, sense, open, cut, collapsed, marks, fine }))
    }

    /// 条件 1 つ `a<=x<=b`・`z=x^2+y^2` を読む
    fn condition(&self, text: &str, vars: &[String], w: &mut Work, open: &mut bool) -> Option<()> {
        let t = Text::read(text)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        if cuts.is_empty() || !t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Sym(c) if c != '∞')).is_empty() {
            return None;
        }
        let mut from = 0;
        let mut parts = Vec::new();
        for c in cuts.iter().copied().chain([n]) {
            parts.push(t.slice(from, c));
            from = c + 1;
        }
        let far = |s: &str| matches!(s.replace(' ', "").as_str(), "∞" | "-∞" | "+∞");
        for (k, c) in cuts.iter().enumerate() {
            let (a, b) = (&parts[k], &parts[k + 1]);
            if far(a) || far(b) {
                continue;
            }
            let (l, r) = (self.value(a, vars)?, self.value(b, vars)?);
            let Tok::Rel(rel) = &t.toks[*c].tok else { return None };
            let g = match rel {
                Rel::Eq => {
                    w.equals.push(minus(&l, &r));
                    continue;
                }
                Rel::Le | Rel::Lt => minus(&r, &l),
                Rel::Ge | Rel::Gt => minus(&l, &r),
            };
            *open |= matches!(rel, Rel::Lt | Rel::Gt);
            w.bounds.push(Bound { g });
        }
        Some(())
    }
}

/// 文字を外し終えた残り
struct Head {
    args: Vec<Arg>,
    args_len: usize,
    comps: BTreeMap<String, Term>,
    /// もとの文字の並び（向きの符号に使う）
    order: Vec<String>,
    /// 球座標の文字の順が、もとの文字の順と逆の向き
    odd: bool,
}

impl Work<'_> {
    /// 1 つの文字について 1 次の等式を解いて代入する
    fn solve_equations(&mut self) -> bool {
        loop {
            let hit = self.equals.iter().enumerate().find_map(|(i, g)| {
                self.left.iter().rev().find_map(|v| {
                    let d = slope(g, v)?;
                    number(&d).filter(|d| *d != 0.0)?;
                    Some((i, v.clone(), tidy(&term::sub(sym(v), term::div(g.clone(), d)))))
                })
            });
            let Some((i, v, e)) = hit else { return true };
            self.equals.remove(i);
            let with = [(v.clone(), e.clone())];
            self.equals.iter_mut().for_each(|g| *g = put(g, &with));
            self.bounds.iter_mut().for_each(|b| b.g = put(&b.g, &with));
            self.comps.values_mut().for_each(|c| *c = put(c, &with));
            self.comps.insert(v.clone(), e);
            self.left.retain(|w| *w != v);
            if self.equals.iter().any(|g| g.is_number() && !g.is_zero()) {
                return false;
            }
            self.equals.retain(|g| !g.is_zero());
        }
    }

    /// 文字を後ろから外し、残りを極座標に
    fn reduce(&mut self, taken: &dyn Fn(&str) -> bool) -> Result<Option<Head>, String> {
        loop {
            // 文字の無い条件は、成り立つか、空か
            for b in &self.bounds {
                if let Some(v) = number(&b.g) {
                    if v < 0.0 {
                        return Err(EMPTY.into());
                    }
                }
            }
            self.bounds.retain(|b| number(&b.g).is_none());
            if self.left.is_empty() {
                return Ok(self.equals.is_empty().then(|| Head { args: Vec::new(), args_len: 0, comps: BTreeMap::new(), order: Vec::new(), odd: false }));
            }
            if !self.round && self.eliminate() {
                continue;
            }
            if self.left.len() == 1 && self.equals.is_empty() && !self.round {
                if !self.interval()? {
                    return Ok(None);
                }
                continue;
            }
            return self.groups(taken);
        }
    }

    /// 1 次の不等式だけに出る文字を 1 つ外す
    fn eliminate(&mut self) -> bool {
        for v in self.left.clone().iter().rev() {
            if self.equals.iter().any(|g| uses(g, v)) {
                continue;
            }
            let own: Vec<&Bound> = self.bounds.iter().filter(|b| uses(&b.g, v)).collect();
            let mut ends: [Vec<Term>; 2] = [Vec::new(), Vec::new()];
            let linear = own.iter().all(|b| {
                let Some(d) = slope(&b.g, v) else { return false };
                let Some(s) = number(&d).filter(|s| *s != 0.0) else { return false };
                let end = tidy(&term::sub(sym(v), term::div(b.g.clone(), d)));
                let list = &mut ends[usize::from(s < 0.0)];
                if !list.contains(&end) {
                    list.push(end);
                }
                true
            });
            if !linear {
                continue;
            }
            let Some((lo, a)) = self.tightest(&ends[0], -1) else { continue };
            let Some((hi, b)) = self.tightest(&ends[1], 1) else { continue };
            self.cut |= a || b;
            self.bounds.retain(|b| !uses(&b.g, v));
            self.bounds.push(Bound { g: minus(&hi, &lo) });
            self.tail.push(Arg { name: v.clone(), lo, hi });
            self.left.retain(|w| w != v);
            return true;
        }
        false
    }

    /// 端の候補のいちばんきついもの（無ければ ∓N。比べられなければ None）と、∞ を切ったか
    fn tightest(&self, ends: &[Term], side: i32) -> Option<(Term, bool)> {
        match ends {
            [] => Some((if side < 0 { term::neg(sym(CUT)) } else { sym(CUT) }, true)),
            [one] => Some((one.clone(), false)),
            many => {
                let values: Vec<f64> = many.iter().map(number).collect::<Option<_>>()?;
                let k = (0..many.len()).reduce(|i, j| if (values[j] - values[i]) * f64::from(side) < 0.0 { j } else { i })?;
                Some((many[k].clone(), false))
            }
        }
    }

    /// 残った 1 文字の範囲。2 次の条件は、根の間
    fn interval(&mut self) -> Result<bool, String> {
        let v = self.left[0].clone();
        let mut ends: [Vec<Term>; 2] = [Vec::new(), Vec::new()];
        for b in &self.bounds {
            let zero = [(v.clone(), Term::zero())];
            let Some(first) = slope(&b.g, &v) else { return Ok(false) };
            let Some(second) = slope(&first, &v) else { return Ok(false) };
            let Some(a) = number(&second) else { return Ok(false) };
            if a == 0.0 {
                let end = tidy(&term::sub(sym(&v), term::div(b.g.clone(), first.clone())));
                let Some(s) = number(&first).filter(|_| number(&end).is_some()) else { return Ok(false) };
                ends[usize::from(s < 0.0)].push(end);
                continue;
            }
            // g = (a/2) v² + b v + c
            let (p, q) = (put(&first, &zero), put(&b.g, &zero));
            let inner = tidy(&term::sub(term::mul(vec![p.clone(), p.clone()]), term::mul(vec![Term::int(2), second.clone(), q])));
            let Some(d) = number(&inner) else { return Ok(false) };
            if a > 0.0 {
                // 根の外側: いつも成り立つときだけ
                if d <= 0.0 {
                    continue;
                }
                return Ok(false);
            }
            if d < 0.0 {
                return Err(EMPTY.into());
            }
            let root = term::pow(inner, Term::rat(1, 2));
            let at = |r: Term| tidy(&term::div(term::add(vec![term::neg(p.clone()), r]), second.clone()));
            ends[0].push(at(root.clone()));
            ends[1].push(at(term::neg(root)));
        }
        let (Some((lo, a)), Some((hi, b))) = (self.tightest(&ends[0], -1), self.tightest(&ends[1], 1)) else { return Ok(false) };
        self.cut |= a || b;
        if number(&minus(&hi, &lo)).is_some_and(|w| w < 0.0) {
            return Err(EMPTY.into());
        }
        self.bounds.clear();
        self.tail.push(Arg { name: v, lo, hi });
        self.left.clear();
        Ok(true)
    }

    /// 残りの文字を、条件でつながった組ごとに極座標・球座標にして、並べる
    fn groups(&mut self, taken: &dyn Fn(&str) -> bool) -> Result<Option<Head>, String> {
        let mut sets: Vec<Vec<String>> = if self.round { vec![self.left.clone()] } else { self.left.iter().map(|v| vec![v.clone()]).collect() };
        for g in self.bounds.iter().map(|b| &b.g).chain(&self.equals) {
            let (hit, rest): (Vec<_>, Vec<_>) = sets.into_iter().partition(|s| s.iter().any(|v| uses(g, v)));
            sets = rest;
            if hit.is_empty() {
                continue;
            }
            sets.push(hit.concat());
        }
        let all = self.left.clone();
        let place = |v: &String| all.iter().position(|w| w == v).unwrap_or(0);
        sets.iter_mut().for_each(|s| s.sort_by_key(place));
        sets.sort_by_key(|s| s.first().map_or(0, place));
        let mut used: Vec<String> = self.vars.to_vec();
        let mut out = Head { args: Vec::new(), args_len: 0, comps: BTreeMap::new(), order: Vec::new(), odd: false };
        for left in sets {
            let mine = |g: &Term| left.iter().any(|v| uses(g, v));
            let bounds: Vec<Bound> = self.bounds.iter().filter(|b| mine(&b.g)).cloned().collect();
            let equals: Vec<Term> = self.equals.iter().filter(|g| mine(g)).cloned().collect();
            let Some(h) = self.polar(left, &bounds, &equals, &mut used, taken)? else { return Ok(None) };
            out.args.extend(h.args);
            out.comps.extend(h.comps);
            out.order.extend(h.order);
            out.odd ^= h.odd;
        }
        out.args_len = out.args.len();
        self.left.clear();
        self.equals.clear();
        Ok(Some(out))
    }

    /// つながった 2 つ以上の文字 `left` を、極座標・球座標に
    fn polar(&mut self, left: Vec<String>, bounds: &[Bound], equals: &[Term], used: &mut Vec<String>, taken: &dyn Fn(&str) -> bool) -> Result<Option<Head>, String> {
        let m = left.len();
        if !(2..=6).contains(&m) || equals.len() > 1 {
            return Ok(None);
        }
        let mut shape: Option<Shape> = None;
        let (mut inner, mut outer): (Vec<Term>, Vec<Term>) = (Vec::new(), Vec::new());
        let mut rest: Vec<Bound> = Vec::new();
        let round = |g: &Term| quadric(g, &left).or_else(|| homogeneous(g, &left));
        let same = |shape: &mut Option<Shape>, q: &Quadric| match shape {
            None => {
                *shape = Some(q.shape.clone());
                true
            }
            Some(s) => s.same(&q.shape),
        };
        let thin = match equals.first() {
            None => None,
            Some(g) => match round(g).filter(|q| same(&mut shape, q)) {
                Some(q) => Some(q.level),
                None => return Ok(None),
            },
        };
        for b in bounds {
            match round(&b.g) {
                Some(q) if same(&mut shape, &q) => {
                    if q.inside { outer.push(q.level) } else { inner.push(q.level) }
                }
                Some(_) => return Ok(None),
                None => rest.push(b.clone()),
            }
        }
        // 原点を通る半平面・全体などを、原点が中心の球で切る
        let centered = || Shape { centers: vec![Term::zero(); m], lean: vec![vec![Term::zero(); m]; m], ratios: vec![Term::one(); m], power: None };
        let Some(shape) = shape.or_else(|| self.round.then(centered)) else { return Ok(None) };
        self.fine |= shape.power.is_some() || (0..m).any(|k| !shape.upright(k));
        let Shape { centers, ratios, .. } = &shape;
        let root = |t: &Term| tidy(&term::pow(t.clone(), Term::rat(1, shape.power.as_ref().map_or(2, |p| p.1 as u64))));
        // 穴の半径の 2 乗が 0 以下なら、穴は無い
        let hole = if inner.is_empty() { None } else { self.tightest(&inner, -1).map(|e| e.0) };
        let (lo, hi) = match &thin {
            Some(level) => {
                let Some(v) = number(level) else { return Ok(None) };
                if v < 0.0 {
                    return Err(EMPTY.into());
                }
                (root(level), root(level))
            }
            None => {
                let Some((hi, far)) = self.tightest(&outer, 1) else { return Ok(None) };
                self.cut |= far;
                if number(&hi).is_some_and(|v| v < 0.0) {
                    return Err(EMPTY.into());
                }
                let lo = hole.clone().filter(|h| number(h).is_some_and(|v| v > 0.0)).unwrap_or_else(Term::zero);
                if number(&minus(&hi, &lo)).is_some_and(|w| w < 0.0) {
                    return Err(EMPTY.into());
                }
                (root(&lo), if far { sym(CUT) } else { root(&hi) })
            }
        };
        let mut fresh = |list: &[&str]| {
            let numbered = (1..=9).map(|k| format!("{}{k}", list[0]));
            let name = list.iter().map(|v| v.to_string()).chain(numbered).find(|v| !taken(v) && !used.contains(v))?;
            used.push(name.clone());
            Some(name)
        };
        let (Some(r), Some(theta)) = (fresh(&["r", "rho", "s", "q"]), fresh(&["theta", "alpha", "t", "tau"])) else { return Ok(None) };
        // 3 つ目から後ろの文字の、軸からの角
        let Some(leans) = (2..m).map(|k| if k == 2 { fresh(&["phi", "psi", "beta", "u"]) } else { fresh(&["t", "s", "u", "v"]) }).collect::<Option<Vec<_>>>() else { return Ok(None) };
        // 軸の半分・帯の条件
        let mut half = vec![0i32; m];
        let (mut top, mut bottom): (Option<Term>, Option<Term>) = (None, None);
        let mut check: Vec<Term> = Vec::new();
        for b in &rest {
            let own: Vec<usize> = (0..m).filter(|k| uses(&b.g, &left[*k])).collect();
            let line = match own[..] {
                [k] if shape.upright(k) => slope(&b.g, &left[k]).and_then(|d| Some((k, number(&d).filter(|s| *s != 0.0)?, tidy(&term::sub(sym(&left[k]), term::div(b.g.clone(), d)))))),
                _ => None,
            };
            match line {
                Some((k, s, at)) if minus(&at, &centers[k]).is_zero() => {
                    let s = if s > 0.0 { 1 } else { -1 };
                    if half[k] == -s {
                        return Ok(None);
                    }
                    half[k] = s;
                }
                Some((2, s, at)) if thin.is_some() && m == 3 && shape.power.is_none() => {
                    let slot = if s > 0.0 { &mut bottom } else { &mut top };
                    if slot.is_some() {
                        return Ok(None);
                    }
                    *slot = Some(at);
                }
                _ => check.push(b.g.clone()),
            }
        }
        if m == 3 && half[2] != 0 && (top.is_some() || bottom.is_some()) {
            // 球面の z ≥ 0 と z ≤ h: 半分の条件も帯の端として扱う
            let slot = if half[2] > 0 { &mut bottom } else { &mut top };
            if slot.is_none() {
                *slot = Some(centers[2].clone());
                half[2] = 0;
            }
        }
        let turn = match (half[0], half[1]) {
            (0, 0) => (pi(0, 1), pi(2, 1)),
            (0, 1) => (pi(0, 1), pi(1, 1)),
            (0, _) => (pi(1, 1), pi(2, 1)),
            (1, 0) => (pi(-1, 2), pi(1, 2)),
            (_, 0) => (pi(1, 2), pi(3, 2)),
            (1, 1) => (pi(0, 1), pi(1, 2)),
            (1, _) => (pi(3, 2), pi(2, 1)),
            (_, 1) => (pi(1, 2), pi(1, 1)),
            _ => (pi(1, 1), pi(3, 2)),
        };
        let stretch = |k: usize| tidy(&term::pow(ratios[k].clone(), Term::rat(-1, 2)));
        // 向きの単位ベクトル。文字 k ≥ 2 の軸からの角 φ_k: 前の文字は sin φ_k 倍、文字 k は cos φ_k
        let mut rays = vec![term::call(Func::Cos, vec![sym(&theta)]), term::call(Func::Sin, vec![sym(&theta)])];
        for phi in &leans {
            let s = term::call(Func::Sin, vec![sym(phi)]);
            rays = rays.into_iter().map(|t| term::mul(vec![s.clone(), t])).collect();
            rays.push(term::call(Func::Cos, vec![sym(phi)]));
        }
        let mut angles: Vec<Arg> = vec![Arg { name: theta, lo: turn.0, hi: turn.1 }];
        for (j, phi) in leans.iter().enumerate() {
            let lean = |z: &Option<Term>, none: Term| -> Option<Term> {
                let Some(z) = z else { return Some(none) };
                let c = tidy(&term::div(minus(z, &centers[2]), term::mul(vec![lo.clone(), stretch(2)])));
                let v = number(&c)?;
                Some(if v >= 1.0 { Term::zero() } else if v <= -1.0 { pi(1, 1) } else { tidy(&term::call(Func::Acos, vec![c])) })
            };
            let (none_lo, none_hi) = match half[j + 2] {
                1 => (Term::zero(), pi(1, 2)),
                -1 => (pi(1, 2), pi(1, 1)),
                _ => (Term::zero(), pi(1, 1)),
            };
            let (Some(a), Some(b)) = (lean(&top, none_lo), lean(&bottom, none_hi)) else { return Ok(None) };
            if number(&minus(&b, &a)).is_none_or(|w| w <= 0.0) {
                return Err(EMPTY.into());
            }
            angles.insert(0, Arg { name: phi.clone(), lo: a, hi: b });
        }
        // 同次式の動径: r = (K / P(向き))^{1/d}
        let mut stem = None;
        if let Some((p, d)) = &shape.power {
            let along = put(p, &left.iter().cloned().zip(rays.iter().cloned()).collect::<Vec<_>>());
            // P が正でない向きがあれば、範囲はそちらへどこまでも続く
            if !positive_on(&along, &angles) {
                return Ok(None);
            }
            stem = Some(term::pow(along, Term::rat(-1, *d as u64)));
            let shape_words = {
                let moved = left.iter().zip(centers).filter(|(_, c)| !c.is_zero()).fold(p.clone(), |t, (v, c)| crate::exact::diff::subst(&t, v, &term::sub(sym(v), c.clone())));
                crate::views::forms::term_words(&moved)
            };
            let words = |r: &Term| format!("{shape_words} = {}", crate::views::forms::value_words(&tidy(&term::pow(r.clone(), Term::int(*d)))));
            self.marks.push((r.clone(), true, words(&hi)));
            if !lo.is_zero() {
                self.marks.push((r.clone(), false, words(&lo)));
            }
        }
        let scaled = |t: Term| stem.as_ref().map_or(t.clone(), |s| tidy(&term::mul(vec![t, s.clone()])));
        let radius = if thin.is_some() { scaled(lo.clone()) } else { sym(&r) };
        let mut args = Vec::new();
        if thin.is_none() {
            if hole.is_some() && lo.is_zero() {
                self.collapsed.push(format!("{} = 0", crate::expand::screen_name(&r)));
            }
            args.push(Arg { name: r.clone(), lo: scaled(lo), hi: if hi == sym(CUT) { hi } else { scaled(hi) } });
        }
        // 動径の端が角の式なら、角を先に並べる
        let bent = stem.is_some() && !args.is_empty();
        let at = if bent { 0 } else { args.len() };
        args.splice(at..at, angles);
        // (r, …, φ₄, φ₃, θ) と (w₁, w₂, w₃, w₄, …) の向き: k 個目の文字を足すごとに (−1)^(k−1) 倍。動径を後ろに回せば (−1)^(m−1) 倍
        let odd = ((3..=m).filter(|k| k % 2 == 0).count() % 2 == 1) != (bent && m % 2 == 0);
        let mut comps: BTreeMap<String, Term> = BTreeMap::new();
        let mut offsets: Vec<Term> = Vec::new();
        for (k, v) in left.iter().enumerate() {
            let mut parts = vec![term::mul(vec![radius.clone(), stretch(k), rays[k].clone()])];
            parts.extend(offsets.iter().enumerate().filter(|(j, _)| !shape.lean[k][*j].is_zero()).map(|(j, o)| term::neg(term::mul(vec![shape.lean[k][j].clone(), o.clone()]))));
            let offset = tidy(&term::add(parts));
            comps.insert(v.clone(), tidy(&term::add(vec![centers[k].clone(), offset.clone()])));
            offsets.push(offset);
        }
        // 残りの条件（z ≤ h(x, y) の「下の端 ≤ 上の端」など）は、範囲の全部で成り立つときだけ捨てられる
        let with: Vec<(String, Term)> = comps.clone().into_iter().collect();
        if !check.iter().all(|g| never_negative(&put(g, &with), &args)) {
            return Ok(None);
        }
        Ok(Some(Head { args_len: args.len(), args, comps, order: left, odd }))
    }
}

/// 数の端の箱の上で、式がいつも正か（区間の計算。正と分からない箱を分けながら）
pub(super) fn positive_on(g: &Term, args: &[Arg]) -> bool {
    let Some(text) = super::operate::engine_text(g) else { return false };
    let names: Vec<String> = args.iter().map(|a| a.name.clone()).collect();
    let Some(p) = super::stokes::program(&text, &names, &crate::eval::Params::new()) else { return false };
    let Some(whole) = args.iter().map(|a| Some(crate::interval::Interval::new(number(&a.lo)?, number(&a.hi)?))).collect::<Option<Vec<_>>>() else { return false };
    let mut todo = std::collections::VecDeque::from([whole]);
    let mut tried = 0;
    while let Some(b) = todo.pop_front() {
        tried += 1;
        if tried > 4000 {
            return false;
        }
        if matches!(p.eval_interval(&b), crate::interval::Range::Known(i) if i.lo > 0.0) {
            continue;
        }
        let k = (0..b.len()).max_by(|i, j| (b[*i].hi - b[*i].lo).total_cmp(&(b[*j].hi - b[*j].lo))).unwrap_or(0);
        let mid = (b[k].lo + b[k].hi) / 2.0;
        let (mut l, mut h) = (b.clone(), b);
        l[k].hi = mid;
        h[k].lo = mid;
        todo.extend([l, h]);
    }
    true
}

/// 箱の上で式がいつも 0 以上か。区間の計算で、箱を分けながら確かめる（確かめられなければ false）
fn never_negative(g: &Term, args: &[Arg]) -> bool {
    let Some(text) = super::operate::engine_text(g) else { return false };
    let names: Vec<String> = args.iter().map(|a| a.name.clone()).collect();
    let Some(p) = super::stokes::program(&text, &names, &crate::eval::Params::new()) else { return false };
    let Some(whole) = args.iter().map(|a| Some(crate::interval::Interval::new(number(&a.lo)?, number(&a.hi)?))).collect::<Option<Vec<_>>>() else { return false };
    let mut todo = vec![whole];
    let mut tried = 0;
    while let Some(b) = todo.pop() {
        tried += 1;
        if tried > 4000 {
            return false;
        }
        match p.eval_interval(&b) {
            crate::interval::Range::Known(i) if i.lo >= -1e-9 => {}
            _ => {
                let k = (0..b.len()).max_by(|i, j| (b[*i].hi - b[*i].lo).total_cmp(&(b[*j].hi - b[*j].lo))).unwrap_or(0);
                let mid = (b[k].lo + b[k].hi) / 2.0;
                let (mut l, mut h) = (b.clone(), b);
                l[k].hi = mid;
                h[k].lo = mid;
                todo.extend([l, h]);
            }
        }
    }
    true
}

/// 等式で書いた曲線・曲面の、新しい文字の順の向きが、今までの積分の向きと同じか（決まらなければ None）
///
/// 今までの向き（`expand.rs` の `implicit_integral`）: 文字が 2 つなら {F < 0} を左に見る向き、3 つなら ∇F の側
fn outward(faces: &[Term], vars: &[String], point: &[Term], args: &[Arg]) -> Option<bool> {
    if vars.len() < 2 || args.len() + faces.len() != vars.len() {
        return None;
    }
    // 中ほどの点で、勾配・接ベクトルを並べた行列式の符号
    for (p, q) in [(3i64, 7u64), (5, 11), (2, 3)] {
        let mut at: Vec<(String, Term)> = Vec::new();
        for a in args {
            let far = |t: &Term| put(t, &[(CUT.into(), Term::int(2))]);
            let (lo, hi) = (put(&far(&a.lo), &at), put(&far(&a.hi), &at));
            at.push((a.name.clone(), tidy(&term::add(vec![lo.clone(), term::mul(vec![Term::rat(p, q), term::sub(hi, lo)])]))));
        }
        let place: Vec<(String, Term)> = vars.iter().cloned().zip(point.iter().map(|c| put(c, &at))).collect();
        let mut rows: Vec<Vec<f64>> = Vec::new();
        for f in faces {
            rows.push(vars.iter().map(|v| number(&put(&slope(f, v)?, &place))).collect::<Option<_>>()?);
        }
        for a in args {
            rows.push(point.iter().map(|c| number(&put(&slope(c, &a.name)?, &at))).collect::<Option<_>>()?);
        }
        let d = exterior::determinant(&Reals, &exterior::Matrix::new(rows, vars.len())).ok().flatten();
        if let Some(d) = d.filter(|d| d.abs() > 1e-9) {
            return Some(d > 0.0);
        }
    }
    None
}

/// f64 の環（向きの符号を見るだけ）
struct Reals;

impl fieldnum::canonical::Ring for Reals {
    type E = f64;
    fn zero(&self) -> f64 {
        0.0
    }
    fn one(&self) -> f64 {
        1.0
    }
    fn add(&self, a: &f64, b: &f64) -> f64 {
        a + b
    }
    fn neg(&self, a: &f64) -> f64 {
        -a
    }
    fn mul(&self, a: &f64, b: &f64) -> f64 {
        a * b
    }
}

/// 端の文（テストと説明用）
#[allow(dead_code)]
pub(super) fn described(args: &[Arg]) -> String {
    args.iter().map(|a| format!("{}..{} {}", plainly(&a.lo).unwrap_or_default(), plainly(&a.hi).unwrap_or_default(), a.name)).collect::<Vec<_>>().join(", ")
}
