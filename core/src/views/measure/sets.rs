//! 測るための集合の読み方。
//!
//! - **数直線**（[`Sets::line`]）: 数を「整数・整数でない有理数・無理数」の 3 つの組に分け、組ごとに点と区間の並び（[`LineSet`]）を持つ（[`Classes`]）。
//!   どの組もどの区間にも詰まっている（整数は離れている）ので、長さは無理数の組の長さ、有限個で覆う長さ（容積）は 3 つを合わせた長さ、
//!   中に入る長さは 3 つの共通部分の長さになる。ℚ∩[0,1] も [0,1]∖ℚ も同じ計算で済む
//! - 条件は今の道（`claim/line.rs`・`line_set.rs`）で、数直線の全体か、先に決まった範囲の中で解く。解き切れなければ答えない
//! - 端は [`Sets::end`] が、集合に出てくる等式を解いた式（$\frac\pi6$・$\sqrt c$）に直す。直せない端は数値のまま（[`Length::exact`] が偽）
//! - **平面・空間**（[`flat`]）: 条件の中の「x は有理数」「等式」を、ほとんどすべての点での真偽に置き換えてから、今までの重積分に渡す

use std::cell::RefCell;

use super::exprs::{self, num, sub, total, var};
use super::tail;
use crate::claim::line::{Line, Reader};
use crate::eval::Params;
use crate::functions::Func;
use crate::line_set::{LineSet, Span};
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 数直線の計算の変数（`claim/line.rs` と同じ）
pub(super) const VAR: &str = "#pt0";
/// 名前・定義の入れ子の深さ
const DEEP: usize = 24;
/// 番号の列の、代わりの標本の数
const TERMS: usize = 400;

/// 調べ切れなかったときの文
pub(super) const UNKNOWN: &str = "数値では決められません";

/// 区間の端に値が無い（$[0, \frac10]$。数列 $\lambda([0, \frac1n])$ の $n = 0$ など）
pub(super) const NO_END: &str = "区間の端の値がありません";

pub(super) fn whole_line() -> Span {
    Span::new(f64::NEG_INFINITY, f64::INFINITY, true, true)
}

fn line_of(spans: Vec<Span>) -> LineSet {
    LineSet::of(spans, &|_| 0.0)
}

/// 数の組ごとの、点と区間の並び。集合 = (ℤ∩`whole`) ∪ ((ℚ∖ℤ)∩`rational`) ∪ (ℚᶜ∩`irrational`)
#[derive(Debug, Clone)]
pub(super) struct Classes {
    pub whole: LineSet,
    pub rational: LineSet,
    pub irrational: LineSet,
}

impl Classes {
    fn same(s: LineSet) -> Classes {
        Classes { whole: s.clone(), rational: s.clone(), irrational: s }
    }

    pub fn empty() -> Classes {
        Classes::same(LineSet::empty())
    }

    fn zip(&self, o: &Classes, f: impl Fn(&LineSet, &LineSet) -> LineSet) -> Classes {
        Classes { whole: f(&self.whole, &o.whole), rational: f(&self.rational, &o.rational), irrational: f(&self.irrational, &o.irrational) }
    }

    fn each(&self, f: impl Fn(&LineSet) -> LineSet) -> Classes {
        Classes { whole: f(&self.whole), rational: f(&self.rational), irrational: f(&self.irrational) }
    }

    fn within(&self, dom: Span) -> Classes {
        self.each(|s| s.inter(&line_of(vec![dom])))
    }

    fn complement(&self, dom: Span) -> Classes {
        self.each(|s| s.complement(dom))
    }

    fn parts(&self) -> [&LineSet; 3] {
        [&self.whole, &self.rational, &self.irrational]
    }

    /// 全部を含むいちばん狭い閉区間（空なら None）
    fn hull(&self) -> Option<Span> {
        let spans = || self.parts().into_iter().flat_map(|s| s.spans.iter());
        let lo = spans().map(|s| s.lo).min_by(f64::total_cmp)?;
        let hi = spans().map(|s| s.hi).max_by(f64::total_cmp)?;
        Some(Span::closed(lo, hi))
    }

    /// 全部を含む範囲の両端（空なら None）
    pub fn reach(&self) -> Option<(f64, f64)> {
        self.hull().map(|h| (h.lo, h.hi))
    }

    pub fn is_empty(&self) -> bool {
        self.hull().is_none()
    }

    /// 有界な所に収まるか
    pub fn bounded(&self) -> bool {
        self.hull().is_none_or(|h| h.lo.is_finite() && h.hi.is_finite())
    }

    /// 閉包（長さの計算に使う。整数は離れているので、有界なら長さに関わらない）
    pub fn closure(&self) -> LineSet {
        self.rational.union(&self.irrational)
    }

    /// 内部（端の点を除いて）
    pub fn interior(&self) -> LineSet {
        self.rational.inter(&self.irrational)
    }

    /// 有理数の組と無理数の組が違うか（ℚ が混ざっている）
    pub fn mixed(&self) -> bool {
        let fat = |s: &LineSet| s.spans.iter().filter(|s| s.hi > s.lo).map(|s| (s.lo, s.hi)).collect::<Vec<_>>();
        fat(&self.rational) != fat(&self.irrational)
    }

    /// 可算か（無理数の区間が無い）
    pub fn countable(&self) -> bool {
        self.irrational.spans.iter().all(Span::is_point)
    }
}

/// 長さ
#[derive(Debug, Clone)]
pub(super) struct Length {
    pub expr: Expr,
    pub exact: bool,
}

/// 集合を読む道具
pub(super) struct Sets<'a> {
    pub params: &'a Params,
    /// 集合に出てくる等式（端の式を探すのに使う）。初めて使うときに集める
    equations: RefCell<Option<Vec<(Expr, Expr)>>>,
    /// 決められなかった理由
    why: RefCell<String>,
}

fn deeper(s: &SetE) -> Option<SetE> {
    match s {
        SetE::Named(n) => crate::expand::set_def(n),
        _ => None,
    }
}

/// 有限個の番号の ⋃・⋂ を開き、終わりの無いものは区間の和に直す
pub(super) fn opened(s: &SetE, params: &Params) -> SetE {
    // 数直線の集合の閉包・内部・境界は、区間と点に（文書 26 の SN22）
    if let Some(Ok(t)) = crate::views::topology::resolved(s) {
        return t;
    }
    if !s.has_big() {
        return s.clone();
    }
    if let Some(t) = tail::open(s, params) {
        return t;
    }
    match crate::expand::expand_big(&Formula::Set(s.clone()), params) {
        Ok(Formula::Set(t)) => t,
        _ => s.clone(),
    }
}

/// [`opened`] に、全体が名前 1 つなら定義をたどるのも足したもの
pub(super) fn resolved(s: &SetE, params: &Params) -> SetE {
    let mut s = opened(s, params);
    for _ in 0..DEEP {
        let Some(d) = deeper(&s) else { break };
        s = opened(&d, params);
    }
    s
}

/// 集合に ℚ が出てくるか（名前は定義をたどる）
pub(super) fn rational_inside(f: &Formula, depth: usize) -> bool {
    fn set(s: &SetE, depth: usize) -> bool {
        if depth > DEEP {
            return false;
        }
        match s {
            SetE::Numbers(c) => *c == 'ℚ',
            SetE::Named(_) => deeper(s).is_some_and(|d| set(&d, depth + 1)),
            SetE::Builder { cond, .. } => rational_inside(cond, depth + 1),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => set(a, depth + 1) || set(b, depth + 1),
            SetE::Complement(a) | SetE::Preimage(_, a) | SetE::Image(_, a) => set(a, depth + 1),
            SetE::Product(v) => v.iter().any(|s| set(s, depth + 1)),
            _ => false,
        }
    }
    match f {
        Formula::In(_, s) | Formula::Set(s) => set(s, depth),
        Formula::Not(a) => rational_inside(a, depth),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| rational_inside(g, depth)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => rational_inside(a, depth) || rational_inside(b, depth),
        Formula::Big { body, .. } | Formula::Quant { body, .. } => rational_inside(body, depth),
        _ => false,
    }
}

/// ⊕・⇔・⇒ などを、かつ・または・でない に直す
fn basic(f: &Formula) -> Option<Formula> {
    let not = |a: &Formula| Formula::Not(Box::new(a.clone()));
    let or = |a: Formula, b: Formula| Formula::Or(vec![a, b]);
    let and = |a: Formula, b: Formula| Formula::And(vec![a, b]);
    Some(match f {
        Formula::Xor(a, b) => or(and((**a).clone(), not(b)), and(not(a), (**b).clone())),
        Formula::Iff(a, b) => or(and((**a).clone(), (**b).clone()), and(not(a), not(b))),
        Formula::Implies(a, b) => or(not(a), (**b).clone()),
        Formula::Nand(a, b) => or(not(a), not(b)),
        Formula::Nor(a, b) => and(not(a), not(b)),
        _ => return None,
    })
}

impl<'a> Sets<'a> {
    pub fn new(params: &'a Params) -> Sets<'a> {
        Sets { params, equations: RefCell::new(None), why: RefCell::new(String::new()) }
    }

    /// 決められなかったときの誤り。集合に決まっていない文字があれば、その文字を言う
    pub fn unknown(&self, set: &SetE) -> String {
        if let Some(e) = self.stray(set) {
            return e;
        }
        let why = self.why.borrow();
        if why.is_empty() {
            format!("{UNKNOWN}（集合の区間の端を全部は見つけられませんでした。範囲を区切ると決まることがあります）")
        } else {
            format!("{UNKNOWN}（{why}）")
        }
    }

    /// 決まっていない文字の無い式か（値が無いのは 1/0 のような所）
    fn fixed(&self, e: &Expr) -> bool {
        crate::expand::expand(e, self.params).is_ok_and(|e| crate::eval::Program::compile_with(&e, &[], self.params).is_ok())
    }

    /// 決まっていない文字の誤り（画面が「スライダーを追加」を出す文）
    fn stray(&self, set: &SetE) -> Option<String> {
        let set = &resolved(set, self.params);
        let k = crate::logic::arity(set, &crate::expand::set_def).unwrap_or(1).clamp(1, 3);
        let names: Vec<String> = if k == 1 { vec![VAR.into()] } else { ["x", "y", "z"][..k].iter().map(|s| s.to_string()).collect() };
        let point = if k == 1 { var(VAR) } else { Expr::Tuple(names.iter().map(|n| var(n)).collect()) };
        let f = match crate::logic::member(&point, set, &crate::expand::set_def) {
            Ok(f) => f,
            Err(e) if e.contains("定義されていません") => return Some(e),
            Err(_) => return None,
        };
        if crate::logic::has_quantifier(&f, &crate::expand::set_def) || set.has_big() {
            return None;
        }
        let known: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut found = None;
        let seen = RefCell::new(Vec::new());
        f.rewrite_exprs(&|e| {
            seen.borrow_mut().push(e.clone());
            None
        });
        for e in seen.into_inner() {
            if let Ok(open) = crate::expand::expand(&e, self.params) {
                found = found.or_else(|| crate::eval::param_error_in(&open, &known, self.params));
            }
        }
        found
    }

    // ------------------------------------------------------------ 数直線

    /// 数直線の集合を組ごとの並びに。調べ切れなければ None
    pub fn line(&self, s: &SetE) -> Option<Classes> {
        self.set(&opened(s, self.params), whole_line(), 0)
    }

    /// `dom` の中の部分
    pub(super) fn set(&self, s: &SetE, dom: Span, depth: usize) -> Option<Classes> {
        if depth > DEEP {
            return None;
        }
        // 先に決まった範囲の中だけで、もう片方を調べる
        let narrow = |a: &SetE, b: &SetE, keep: bool| -> Option<Classes> {
            let first = self.set(a, dom, depth + 1);
            let (one, other) = match first {
                Some(r) => (r, b),
                // a だけでは決まらない（sin x > 1/2 など）: b の範囲の中で
                None if keep => (self.set(b, dom, depth + 1)?, a),
                None => return None,
            };
            let Some(hull) = one.hull() else { return Some(Classes::empty()) };
            let two = self.set(other, hull, depth + 1)?;
            Some(if keep { one.zip(&two, LineSet::inter) } else { one.zip(&two.complement(whole_line()), LineSet::inter) })
        };
        let all = |c: char| -> Classes {
            let (full, none) = (line_of(vec![whole_line()]), LineSet::empty());
            match c {
                'ℤ' => Classes { whole: full, rational: none.clone(), irrational: none },
                'ℕ' => Classes { whole: line_of(vec![Span::closed(1.0, f64::INFINITY)]), rational: none.clone(), irrational: none },
                'ℚ' => Classes { whole: full.clone(), rational: full, irrational: none },
                _ => Classes::same(full),
            }
        };
        Some(match s {
            SetE::Empty => Classes::empty(),
            SetE::Numbers(c) => all(*c).within(dom),
            SetE::Named(_) => self.set(&opened(&deeper(s)?, self.params), dom, depth + 1)?,
            SetE::Finite(items) => {
                let points = items.iter().map(|e| exprs::value(e, self.params).filter(|v| v.is_finite()).map(|v| Span::point(v + 0.0)));
                Classes::same(line_of(points.collect::<Option<_>>()?)).within(dom)
            }
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let end = |e: &Expr| {
                    let v = exprs::value(e, self.params);
                    if v.is_none() && self.fixed(e) {
                        *self.why.borrow_mut() = NO_END.into();
                    }
                    v
                };
                let (a, b) = (end(lo)?, end(hi)?);
                Classes::same(line_of(vec![Span::new(a + 0.0, b + 0.0, *lo_open, *hi_open)])).within(dom)
            }
            SetE::Union(a, b) => self.set(a, dom, depth + 1)?.zip(&self.set(b, dom, depth + 1)?, LineSet::union),
            SetE::Inter(a, b) => narrow(a, b, true)?,
            SetE::Diff(a, b) => narrow(a, b, false)?,
            SetE::SymDiff(a, b) => {
                let (a, b) = (self.set(a, dom, depth + 1)?, self.set(b, dom, depth + 1)?);
                let (na, nb) = (a.complement(dom), b.complement(dom));
                a.zip(&nb, LineSet::inter).zip(&b.zip(&na, LineSet::inter), LineSet::union)
            }
            SetE::Complement(a) => self.set(a, dom, depth + 1)?.complement(dom),
            // 名前 1 つの内包 {x ∣ 条件} は、条件を先に見る（中の ℚ を組に分けるため）
            SetE::Builder { point: Expr::Var(v), cond } if !crate::expand::is_slider(v) => {
                let f = crate::logic::substitute(cond, &|n: &str| (n == v).then(|| var(VAR)));
                return self.formula(&f, dom, depth + 1).or_else(|| self.plain_set(s, dom));
            }
            s => {
                let f = crate::logic::member(&var(VAR), s, &crate::expand::set_def).ok();
                return f.and_then(|f| self.formula(&f, dom, depth + 1)).or_else(|| self.plain_set(s, dom));
            }
        })
    }

    fn of_line(&self, l: Line, dom: Span) -> Option<Classes> {
        l.complete().then(|| Classes { whole: l.whole, rational: l.rest.clone(), irrational: l.rest }.within(dom))
    }

    fn reader(&self, dom: Span) -> Reader<'_> {
        Reader { params: self.params, dom: (dom.lo.is_finite() && dom.hi.is_finite()).then_some((dom.lo, dom.hi)) }
    }

    /// 今の道（像 {f(t) ∣ …} も読む）
    fn plain_set(&self, s: &SetE, dom: Span) -> Option<Classes> {
        if rational_inside(&Formula::Set(s.clone()), 0) || dom.lo == dom.hi && dom.lo.is_infinite() {
            return None;
        }
        self.of_line(self.reader(dom).set(s, 0)?, dom)
    }

    fn formula(&self, f: &Formula, dom: Span, depth: usize) -> Option<Classes> {
        if depth > DEEP {
            return None;
        }
        // ℚ・区間に直せる ⋃ の無い条件は、まとめて解く
        let special = |f: &Formula| rational_inside(f, 0) || matches!(f, Formula::Big { .. }) || matches!(f, Formula::In(p, s) if *p == var(VAR) && s.has_big());
        let is_x = |p: &Expr| *p == var(VAR);
        if !special(f) {
            // x ∈ S だけなら、集合の側の読み方で（区間の和・補集合がそのまま計算できる）
            if let Formula::In(p, s) = f {
                if is_x(p) {
                    return self.set(s, dom, depth + 1);
                }
            }
            let f = &self.eased(f);
            if let Some(found) = self.reader(dom).formula(f, VAR).and_then(|l| self.of_line(l, dom)) {
                return Some(found);
            }
            // sin x > 1/2 のように全体では終わらない条件は、ほかの条件で範囲を区切ってから
            let Formula::And(v) = f else { return None };
            let mut inside = dom;
            for g in v {
                let part = self.reader(dom).formula(g, VAR).and_then(|l| self.of_line(l, dom));
                if let Some(h) = part.map(|c| c.hull()) {
                    let Some(h) = h else { return Some(Classes::empty()) };
                    (inside.lo, inside.hi) = (inside.lo.max(h.lo), inside.hi.min(h.hi));
                }
            }
            if inside.lo > inside.hi {
                return Some(Classes::empty());
            }
            if inside.lo.is_infinite() || inside.hi.is_infinite() || inside == dom {
                return None;
            }
            let inside = Span::closed(inside.lo, inside.hi);
            return self.of_line(self.reader(inside).formula(f, VAR)?, inside);
        }
        let go = |f: &Formula, dom: Span| self.formula(f, dom, depth + 1);
        Some(match f {
            Formula::And(v) => {
                let (hard, easy): (Vec<Formula>, Vec<Formula>) = v.iter().cloned().partition(|g| special(g));
                let mut acc = if easy.is_empty() { None } else { go(&Formula::And(easy.clone()), dom) };
                // 解けない条件があれば、ほかの範囲が決まった後でもう一度
                let mut left = if acc.is_none() && !easy.is_empty() { vec![Formula::And(easy)] } else { Vec::new() };
                left.splice(0..0, hard);
                for g in left {
                    let inside = match &acc {
                        Some(a) => match a.hull() {
                            Some(h) => h,
                            None => return Some(Classes::empty()),
                        },
                        None => dom,
                    };
                    let part = go(&g, inside)?;
                    acc = Some(acc.map_or(part.clone(), |a| a.zip(&part, LineSet::inter)));
                }
                acc?
            }
            Formula::Or(v) => {
                let mut acc = Classes::empty();
                for g in v {
                    acc = acc.zip(&go(g, dom)?, LineSet::union);
                }
                acc
            }
            Formula::Not(a) => go(a, dom)?.complement(dom),
            Formula::In(p, s) if is_x(p) => self.set(&opened(s, self.params), dom, depth + 1)?,
            Formula::Set(s) => self.set(&opened(s, self.params), dom, depth + 1)?,
            Formula::In(p, s) => match opened(s, self.params) {
                // ax + b ∈ ℚ（a ≠ 0・b が有理数）は、x ∈ ℚ と同じ
                SetE::Numbers('ℚ') if self.rational_line(p)? => self.set(&SetE::Numbers('ℚ'), dom, depth + 1)?,
                SetE::Numbers('ℚ') => return None,
                s => go(&crate::logic::member(p, &s, &crate::expand::set_def).ok()?, dom)?,
            },
            f => match basic(f) {
                Some(g) => go(&g, dom)?,
                None => return None,
            },
        })
    }

    /// 指数・対数・1 次式だけを通る比べ $e^x < 2$ を、$x < \ln 2$ の形に（数直線の全体で解けるように）。直せない条件はそのまま
    fn eased(&self, f: &Formula) -> Formula {
        match f {
            Formula::And(v) => Formula::And(v.iter().map(|g| self.eased(g)).collect()),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| self.eased(g)).collect()),
            Formula::Not(a) => Formula::Not(Box::new(self.eased(a))),
            // 名前の付いた集合 x ∈ X は、定義をたどる
            Formula::In(p, s) if matches!(s, SetE::Named(_)) => Formula::In(p.clone(), resolved(s, self.params)),
            Formula::Chain(c) if c.rels.iter().all(|r| *r != Rel::Eq) => {
                let mut out = Vec::new();
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    let one = Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![*r], pos: vec![0, 0] });
                    out.push(match (a.uses_var(VAR), b.uses_var(VAR)) {
                        (true, false) => exprs::untangled(a, *r, b.clone(), VAR, self.params).unwrap_or(one),
                        (false, true) => exprs::untangled(b, exprs::turned(*r), a.clone(), VAR, self.params).unwrap_or(one),
                        _ => one,
                    });
                }
                if out.len() == 1 { out.remove(0) } else { Formula::And(out) }
            }
            f => f.clone(),
        }
    }

    /// 式が ax + b で、a ≠ 0 と b が有理数と分かるか
    fn rational_line(&self, p: &Expr) -> Option<bool> {
        let open = crate::expand::expand(p, self.params).ok()?;
        let a = crate::diff::diff(&open, VAR).ok()?;
        if a.uses_var(VAR) {
            return None;
        }
        let b = exprs::put(&open, VAR, &num(0.0));
        let known = |e: &Expr| matches!(crate::belongs::rational(e), Some(Ok(true)));
        (known(&a) && known(&b)).then(|| exprs::value(&a, self.params).is_some_and(|v| v != 0.0))
    }

    // ------------------------------------------------------------ 端の式と長さ

    /// 集合 `s` の等式を、端の候補に足す（長さを式にする前に呼ぶ）
    pub fn learn(&self, s: &SetE) {
        let mut out = self.equations.borrow_mut().take().unwrap_or_default();
        self.gather(&opened(s, self.params), &mut out, 0);
        *self.equations.borrow_mut() = Some(out);
    }

    fn gather(&self, s: &SetE, out: &mut Vec<(Expr, Expr)>, depth: usize) {
        if depth > DEEP {
            return;
        }
        let mut go = |s: &SetE| self.gather(s, out, depth + 1);
        match s {
            SetE::Named(_) => {
                if let Some(d) = deeper(s) {
                    go(&opened(&d, self.params));
                }
            }
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
                go(a);
                go(b);
            }
            SetE::Complement(a) => go(a),
            SetE::Interval { lo, hi, .. } => out.extend([(var(VAR), lo.clone()), (var(VAR), hi.clone())]),
            SetE::Finite(v) => out.extend(v.iter().map(|e| (var(VAR), e.clone()))),
            SetE::Numbers(_) | SetE::Empty => {}
            s => {
                if let Ok(f) = crate::logic::member(&var(VAR), s, &crate::expand::set_def) {
                    self.gather_formula(&f, out, depth + 1);
                }
            }
        }
    }

    fn gather_formula(&self, f: &Formula, out: &mut Vec<(Expr, Expr)>, depth: usize) {
        if depth > DEEP {
            return;
        }
        match f {
            Formula::Chain(c) => out.extend(c.exprs.windows(2).map(|w| (w[0].clone(), w[1].clone()))),
            Formula::Ne(a, b) => out.push((a.clone(), b.clone())),
            Formula::Not(a) => self.gather_formula(a, out, depth + 1),
            Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| self.gather_formula(g, out, depth + 1)),
            Formula::Set(s) => self.gather(&opened(s, self.params), out, depth + 1),
            Formula::In(p, s) if *p == var(VAR) => self.gather(&opened(s, self.params), out, depth + 1),
            Formula::In(p, s) => {
                if let Ok(g) = crate::logic::member(p, s, &crate::expand::set_def) {
                    self.gather_formula(&g, out, depth + 1);
                }
            }
            f => {
                if let Some(g) = basic(f) {
                    self.gather_formula(&g, out, depth + 1);
                }
            }
        }
    }

    /// 端の値の式と、厳密か
    pub fn end(&self, x: f64) -> (Expr, bool) {
        if x.is_infinite() || x.fract() == 0.0 {
            return (num(x), true);
        }
        let known = self.equations.borrow();
        for (l, r) in known.iter().flatten() {
            let open = |e: &Expr| crate::expand::expand(e, self.params).unwrap_or_else(|_| e.clone());
            if let Some(e) = exprs::solve(&open(l), &open(r), VAR, x, self.params) {
                return (e, true);
            }
        }
        // 解いて出てきた、式に直せない端（cos x = x の 0.739…）は、桁が短く見えても数値
        (num(x), false)
    }

    /// 区間の並びの長さの和
    pub fn length(&self, set: &LineSet) -> Length {
        let mut exact = true;
        let mut terms = Vec::new();
        for s in set.spans.iter().filter(|s| s.hi > s.lo) {
            if s.lo.is_infinite() || s.hi.is_infinite() {
                return Length { expr: num(f64::INFINITY), exact: true };
            }
            let ((lo, a), (hi, b)) = (self.end(s.lo), self.end(s.hi));
            exact &= a && b;
            terms.push(sub(hi, lo));
        }
        Length { expr: total(terms), exact }
    }

    // ------------------------------------------------------------ 個数

    /// 点の数（無限なら ∞。決められなければ None）
    pub fn count(&self, s: &SetE) -> Option<f64> {
        // 番号で並べた列は、値を並べて決める（数直線の計算は、点が集まる所で時間を使い切る）
        if let Some(n) = self.count_listed(s) {
            return Some(n);
        }
        let c = self.line(s)?;
        if [&c.rational, &c.irrational].iter().any(|l| l.spans.iter().any(|s| s.hi > s.lo)) {
            return Some(f64::INFINITY);
        }
        self.learn(s);
        let mut n = 0.0;
        for s in &c.whole.spans {
            if s.lo.is_infinite() || s.hi.is_infinite() {
                return Some(f64::INFINITY);
            }
            let (mut a, mut b) = (s.lo.ceil(), s.hi.floor());
            a += f64::from(u8::from(s.lo_open && a == s.lo));
            b -= f64::from(u8::from(s.hi_open && b == s.hi));
            n += (b - a + 1.0).max(0.0);
        }
        // 整数でない点
        let mut points: Vec<f64> = [&c.rational, &c.irrational].iter().flat_map(|l| l.spans.iter().map(|s| s.lo)).filter(|x| x.fract() != 0.0).collect();
        points.sort_by(f64::total_cmp);
        points.dedup();
        for x in points {
            let inside = (c.rational.contains(x), c.irrational.contains(x));
            n += match inside {
                (true, true) => 1.0,
                (q, _) => {
                    let (e, exact) = self.end(x);
                    let rational = exact.then(|| crate::belongs::rational(&e)).flatten()?.ok()?;
                    f64::from(u8::from(rational == q))
                }
            };
        }
        Some(n)
    }

    /// 内包 {式 ∣ n ∈ ℕ} の個数: 値が 1 つに固まらない分数式なら ∞、有限個の番号なら違う値の数
    fn count_listed(&self, s: &SetE) -> Option<f64> {
        let l = self.listed(s)?;
        if !l.endless {
            let mut v = l.values.clone();
            v.sort_by(f64::total_cmp);
            v.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * (1.0 + b.abs()));
            return Some(v.len() as f64);
        }
        (l.fraction && l.values.iter().any(|v| *v != l.values[0])).then_some(f64::INFINITY)
    }

    /// 番号 1 つで並べた内包 {f(n) ∣ n ∈ ℕ, …}
    pub fn listed(&self, s: &SetE) -> Option<Listed> {
        let s = resolved(s, self.params);
        let SetE::Builder { point, cond } = &s else { return None };
        if matches!(point, Expr::Tuple(_)) {
            return None;
        }
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        let [n] = names.as_slice() else { return None };
        // 番号の宣言（n ∈ ℕ）が無い {x ∣ x > 0} は、番号の列ではない
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let whole = |f: &Formula| matches!(f, Formula::In(Expr::Var(v), SetE::Numbers('ℤ' | 'ℕ')) if v == n);
        if !parts.iter().any(whole) {
            return None;
        }
        let (values, endless) = match tail::endless_count(n, cond, self.params) {
            Some((from, step)) => ((0..TERMS as i64).map(|k| (from + step * k) as f64).collect(), true),
            None => match crate::expand::index_set(true, &var(n), cond, self.params).ok()?.1 {
                crate::expand::IndexSet::Values(v) if !v.is_empty() => (v.into_iter().map(|v| v[0]).collect::<Vec<_>>(), false),
                _ => return None,
            },
        };
        let far: Vec<f64> = if endless { [1e4, 1e5, 1e6, 1e7].iter().map(|m| values[0] + (values[1] - values[0]) * m).collect() } else { Vec::new() };
        let f = crate::expand::expand(point, self.params).ok()?;
        let at = |ks: &[f64]| exprs::values(&f, n, ks, self.params);
        // 四則と整数乗だけの式（定数でなければ、同じ値は有限回しか取らない）
        fn fraction(e: &Expr) -> bool {
            match e {
                Expr::Num(_) | Expr::Var(_) | Expr::Const(_) => true,
                Expr::Neg(a) => fraction(a),
                Expr::Bin(crate::parser::BinOp::Pow, a, b) => fraction(a) && matches!(**b, Expr::Num(k) if k.fract() == 0.0),
                Expr::Bin(_, a, b) => fraction(a) && fraction(b),
                _ => false,
            }
        }
        Some(Listed { values: at(&values)?, far: at(&far)?, endless, fraction: fraction(&f) })
    }

    // ------------------------------------------------------------ 可算・有理点

    /// 式の形から可算と分かるか（ℚ の部分・番号で並べた集合）
    pub fn countable(&self, s: &SetE) -> bool {
        self.countable_at(s, 0)
    }

    /// なめらかな定数でない式の 0 点だけの集合（$\{x\mid\sin x=0\}$。離れた点の並びなので可算）か。区間の並びにできなかった集合の長さに使う
    pub fn discrete(&self, s: &SetE) -> bool {
        match resolved(s, self.params) {
            SetE::Union(a, b) => [a, b].iter().all(|s| self.countable(s) || self.discrete(s)),
            SetE::Inter(a, b) => [a, b].iter().any(|s| self.countable(s) || self.discrete(s)),
            SetE::Builder { point: Expr::Var(v), cond } => {
                let mut parts = Vec::new();
                crate::relation::conjuncts(&cond, &mut parts);
                parts.iter().any(|f| matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && thin(&sub(c.exprs[0].clone(), c.exprs[1].clone()), &[&v], self.params)))
            }
            _ => false,
        }
    }

    fn countable_at(&self, s: &SetE, depth: usize) -> bool {
        if depth > DEEP {
            return false;
        }
        let go = |s: &SetE| self.countable_at(s, depth + 1);
        match s {
            SetE::Empty | SetE::Finite(_) => true,
            SetE::Numbers(c) => matches!(c, 'ℤ' | 'ℕ' | 'ℚ'),
            SetE::Named(_) => deeper(s).is_some_and(|d| go(&d)),
            SetE::Union(a, b) | SetE::SymDiff(a, b) => go(a) && go(b),
            SetE::Inter(a, b) => go(a) || go(b),
            SetE::Diff(a, _) => go(a),
            SetE::Product(v) => v.iter().all(go),
            SetE::Image(_, a) => go(a),
            SetE::Builder { point, cond } => {
                // 点を決める文字が全部、可算な集合の中を動く
                let mut parts = Vec::new();
                crate::relation::conjuncts(cond, &mut parts);
                let mut names = crate::bound::names(point, cond, &crate::expand::is_slider);
                let mut seen = Vec::new();
                point.collect_vars(&mut seen);
                names.extend(seen.into_iter().filter(|v| !self.params.contains_key(v)));
                let listed = |n: &String| {
                    parts.iter().any(|f| match f {
                        Formula::In(Expr::Var(v), s) => v == n && go(s),
                        // x² ∈ ℚ: 折れ・跳びの無い、定数でない式の値が可算個なら、x も可算個
                        Formula::In(p, s) if !matches!(p, Expr::Tuple(_)) => p.uses_var(n) && go(s) && thin(p, &[n], self.params),
                        Formula::In(Expr::Tuple(v), s) => v.iter().any(|e| matches!(e, Expr::Var(v) if v == n)) && go(s),
                        _ => false,
                    })
                };
                !names.is_empty() && names.iter().all(listed)
            }
            _ => false,
        }
    }
}

/// 番号で並べた数の列
pub(super) struct Listed {
    pub values: Vec<f64>,
    /// 遠い番号の値
    pub far: Vec<f64>,
    pub endless: bool,
    /// 四則だけの式か
    pub fraction: bool,
}

impl Listed {
    /// 1 点に集まる（有界で、遠い番号の値がその点に近づく）か
    pub fn gathers(&self) -> bool {
        if !self.endless {
            return true;
        }
        let last = self.far[self.far.len() - 1];
        let gap: Vec<f64> = self.far[..self.far.len() - 1].iter().map(|v| (v - last).abs()).collect();
        self.values.iter().chain(&self.far).all(|v| v.is_finite()) && self.fraction && gap[0] < 1e-2 * (1.0 + last.abs()) && gap.windows(2).all(|w| w[1] <= 0.2 * w[0])
    }
}

// ---------------------------------------------------------------------------
// 平面・空間の集合の条件
// ---------------------------------------------------------------------------

/// どの点の真偽を見るか: 組の中の「x は有理数」の真偽を決めた見方
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Rationals {
    /// ほとんどすべての点（無理数）
    None,
    /// 座標ごとに、この番号のビットで
    Bits(u32),
}

/// 条件に、等式か、整数・有理数の条件があるか
pub(super) fn has_thin(f: &Formula) -> bool {
    match f {
        Formula::Chain(c) => c.rels.contains(&Rel::Eq),
        Formula::In(_, SetE::Numbers(c)) => *c != 'ℝ',
        Formula::Not(a) => has_thin(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(has_thin),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => has_thin(a) || has_thin(b),
        _ => false,
    }
}

/// 「x は有理数」「x は整数」の条件を、いつも成り立つとしたもの（もとの集合を含む、広がりを見るため）。でない の中にあれば、そのまま
pub(super) fn any_number(f: &Formula) -> Formula {
    match f {
        Formula::In(_, SetE::Numbers(_)) => Formula::True,
        Formula::And(v) => Formula::And(v.iter().map(any_number).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(any_number).collect()),
        f => f.clone(),
    }
}

/// 折れ・跳びの無い、定数でない式か（等式が成り立つ所の面積が 0 と言える）
fn smooth(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => smooth(a),
        Expr::Bin(_, a, b) => smooth(a) && smooth(b),
        Expr::Call(f, args) => {
            matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Exp | Func::Ln | Func::Sqrt | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asin | Func::Acos)
                && args.iter().all(smooth)
        }
        _ => false,
    }
}

/// 等式 `d = 0` の成り立つ所が、長さ・面積 0 と言えるか（折れ・跳びの無い、定数でない式）
pub(super) fn thin(d: &Expr, names: &[&str], params: &Params) -> bool {
    let Ok(d) = crate::expand::expand(d, params) else { return false };
    if !smooth(&d) || !names.iter().any(|n| d.uses_var(n)) {
        return false;
    }
    let Ok(p) = crate::eval::Program::compile_with(&d, names, params) else { return false };
    // でたらめな所の値がそろっていなければ、定数ではない
    let at: Vec<Vec<f64>> = (0..names.len()).map(|k| (0..24).map(|i| ((i * (7 + 4 * k) + k * 5 + 3) as f64 * 0.618_033_988_7).fract() * 4.0 - 2.0 + 0.1 * i as f64).collect()).collect();
    let inputs: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
    let mut out = vec![0.0; 24];
    p.eval_batch_real(&inputs, &mut out);
    out.retain(|v| v.is_finite());
    out.iter().any(|v| (v - out[0]).abs() > 1e-6)
}

/// 点の条件を、面積の計算に渡せる形にする: 等式は偽、≠ は真、有理数の条件は `q` の見方で。座標は `names`
pub(super) fn flat(f: &Formula, names: &[&str], q: Rationals, params: &Params, depth: usize) -> Result<Formula, String> {
    if depth > 4 * DEEP {
        return Err("集合の定義の入れ子が深すぎます".into());
    }
    let go = |g: &Formula| flat(g, names, q, params, depth + 1);
    let many = |v: &[Formula], or: bool| -> Result<Formula, String> {
        let (stop, skip) = if or { (Formula::True, Formula::False) } else { (Formula::False, Formula::True) };
        let mut out = Vec::new();
        for g in v {
            match go(g)? {
                g if g == stop => return Ok(stop),
                g if g == skip => {}
                g => out.push(g),
            }
        }
        Ok(match out.len() {
            0 => skip,
            1 => out.remove(0),
            _ if or => Formula::Or(out),
            _ => Formula::And(out),
        })
    };
    let moves = |e: &Expr| names.iter().any(|n| e.uses_var(n));
    let thin = |a: &Expr, b: &Expr| thin(&sub(a.clone(), b.clone()), names, params);
    Ok(match f {
        Formula::True | Formula::False => f.clone(),
        Formula::Not(a) => match go(a)? {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            g => Formula::Not(Box::new(g)),
        },
        Formula::And(v) => many(v, false)?,
        Formula::Or(v) => many(v, true)?,
        Formula::Ne(a, b) if thin(a, b) => Formula::True,
        Formula::Chain(c) => {
            let mut parts = Vec::new();
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                if *r == Rel::Eq && thin(a, b) {
                    return Ok(Formula::False);
                }
                parts.push(*r);
            }
            Formula::Chain(Chain { rels: parts, ..c.clone() })
        }
        Formula::Set(s) => go(&crate::logic::member(&point_of(names), s, &crate::expand::set_def)?)?,
        Formula::In(p, s) => match opened(s, params) {
            SetE::Named(n) => match crate::expand::set_def(&n) {
                Some(d) => go(&Formula::In(p.clone(), d))?,
                None if crate::views::data::plane::why_not(&n).is_some() => return Err(crate::views::data::plane::why_not(&n).unwrap_or_default()),
                None => return Err(format!("集合 {n} は定義されていません（{n} = {{(x, y) | …}} の行を足してください）")),
            },
            SetE::Numbers('ℚ') => {
                let one = names.iter().position(|n| matches!(p, Expr::Var(v) if v == n));
                match (one, q) {
                    (Some(_), Rationals::None) => Formula::False,
                    (Some(k), Rationals::Bits(b)) => if b >> k & 1 == 1 { Formula::True } else { Formula::False },
                    // x² ∈ ℚ など: 定数でない滑らかな式なら、成り立つ所は面積 0
                    (None, Rationals::None) if thin(p, &num(0.0)) => Formula::False,
                    (None, _) if moves(p) => return Err(format!("{UNKNOWN}（ℚ の条件は、座標そのもの x ∈ ℚ の形だけ扱えます）")),
                    _ => crate::logic::member(p, &SetE::Numbers('ℚ'), &crate::expand::set_def)?,
                }
            }
            SetE::Numbers('ℤ' | 'ℕ') if moves(p) => Formula::False,
            SetE::Union(a, b) => many(&[Formula::In(p.clone(), *a), Formula::In(p.clone(), *b)], true)?,
            SetE::Inter(a, b) => many(&[Formula::In(p.clone(), *a), Formula::In(p.clone(), *b)], false)?,
            SetE::Diff(a, b) => many(&[Formula::In(p.clone(), *a), Formula::Not(Box::new(Formula::In(p.clone(), *b)))], false)?,
            SetE::Complement(a) => go(&Formula::Not(Box::new(Formula::In(p.clone(), *a))))?,
            SetE::Product(parts) => {
                let items = crate::logic::components(p);
                let mut k = 0;
                let mut out = Vec::new();
                for part in parts {
                    let n = crate::logic::arity(&part, &crate::expand::set_def)?;
                    let q = items.get(k..k + n).ok_or("直積の成分の数が、点の成分の数と違います")?;
                    out.push(Formula::In(if n == 1 { q[0].clone() } else { Expr::Tuple(q.to_vec()) }, part));
                    k += n;
                }
                if k != items.len() {
                    return Err("直積の成分の数が、点の成分の数と違います".into());
                }
                many(&out, false)?
            }
            SetE::Builder { point, cond } => {
                // 点が文字の並びなら、中の条件をそのまま見る（中の ℚ のため）
                let (from, to) = (crate::logic::components(&point), crate::logic::components(p));
                let letters: Option<Vec<String>> = from.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect();
                match letters {
                    Some(v) if v.len() == to.len() => go(&crate::logic::substitute(&cond, &|n: &str| v.iter().position(|m| m == n).map(|k| to[k].clone())))?,
                    _ => go(&crate::logic::member(p, &SetE::Builder { point, cond }, &crate::expand::set_def)?)?,
                }
            }
            s => go(&crate::logic::member(p, &s, &crate::expand::set_def)?)?,
        },
        f => match basic(f) {
            Some(g) => go(&g)?,
            None => f.clone(),
        },
    })
}

pub(super) fn point_of(names: &[&str]) -> Expr {
    Expr::Tuple(names.iter().map(|n| var(n)).collect())
}
