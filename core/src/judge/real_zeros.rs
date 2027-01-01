//! 1 変数の方程式の実数解を、漏れなく全部: $e^x=x+2$ は 2 個、$\cos x=\frac x5$ は 3 個、$e^x=x+1$ は 1 個。
//!
//! 両辺の差 $F$ と導関数を、丸めを入れた区間の計算（[`super::wide`]。答えないものは [`crate::interval::DecInterval`]）で調べる。
//!
//! - 端の無い側 $[T,\infty)$: $F^{(k)}$ が 0 以上で、$F^{(k-1)}(T),\dots,F(T)$ が正なら、$F>0$（負も同じ）。解は無い
//! - 間は細かく分け、$F$ の値の範囲が 0 を含まなければ無し、$F$ が連続で $F'$ の符号が 1 つなら、両端の符号で 0 個か 1 個
//! - 接する解（$e^x=x+1$・$\sin x=x$ の 0）: $F^{(k)}$ の符号が 1 つの所で、$F(p)=\dots=F^{(k-1)}(p)=0$ が厳密に言える点 $p$ があれば、
//!   テイラーの定理から、そこだけ
//! - $\ln$ の範囲の端・分母が 0 の点では区切る。端の近くで $F$ が 0 から離れていることを確かめる
//!
//! どこか 1 か所でも決まらなければ None（個数を言わない）

use super::crossing::{ends, margins, opened};
use super::wide::Wide;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::{Dec, DecInterval, Interval};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 調べる区間の数の上限
const CELLS: usize = 20_000;
/// 見る導関数の階数の上限
const ORDER: usize = 4;
/// 短い式だけは、ここまで（$\sin x-x+\frac{x^3}6$ は 0 で 5 重の解）
const FAR: usize = 8;
/// 短い式の、部品の数
const SHORT: usize = 60;

/// 解 1 つ（正確に分かれば、その式も）
#[derive(Debug, Clone)]
pub(crate) struct Root {
    pub at: f64,
    pub exact: Option<Expr>,
}

impl Root {
    pub(super) fn given(&self) -> super::Given {
        self.exact.clone().map_or(super::Given::Near(self.at), super::Given::Exact)
    }
}

struct Curve<'a> {
    var: &'a str,
    params: &'a Params,
    /// $F$ と導関数の式・計算
    exprs: Vec<Expr>,
    f: Vec<Slope>,
}

struct Slope {
    program: Program,
    wide: Option<Wide>,
}

impl Slope {
    fn new(e: &Expr, var: &str, params: &Params) -> Option<Slope> {
        let program = Program::compile_with(e, &[var], params).ok()?;
        let wide = Wide::new(e, var, params);
        (wide.is_some() || program.supports_interval()).then_some(Slope { program, wide })
    }

    /// 区間での値の範囲。飾りが `Dac` 以上なら、内側のどこでも連続
    fn over(&self, a: f64, b: f64) -> DecInterval {
        match self.wide.as_ref().and_then(|w| w.over(a, b)) {
            Some((lo, hi)) => DecInterval::new(Interval::new(lo, hi), Dec::Dac),
            None => self.program.eval_interval_dec(&[Interval::new(a, b)]),
        }
    }
}

/// 等式 1 つと不等式を並べた条件を満たす実数の全部（小さい順）
pub(crate) fn solutions(var: &str, range: Option<&SetE>, body: &Formula, params: &Params) -> Option<Vec<Root>> {
    let (mut lo, mut hi, mut closed) = ends(range, params)?;
    let mut rows = Vec::new();
    margins(body, &mut rows)?;
    let at = rows.iter().position(|r| r.1)?;
    let gap = opened(&rows.swap_remove(at).0, var, params)?;
    if rows.iter().any(|r| r.1) || !gap.uses_var(var) {
        return None;
    }
    // 条件 a < x・x ≤ b は、調べる範囲を狭める（端の解は、後でほかの条件として調べる）
    for f in crate::logic::conjuncts(body) {
        let Formula::Chain(Chain { exprs, rels, .. }) = f else { return None };
        for (w, r) in exprs.windows(2).zip(rels) {
            let (low, high) = match r {
                Rel::Lt | Rel::Le => (&w[0], &w[1]),
                Rel::Gt | Rel::Ge => (&w[1], &w[0]),
                Rel::Eq => continue,
            };
            let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
            let value = |e: &Expr| (!e.uses_var(var)).then(|| crate::logic::end_value(e, params)).flatten().filter(|v| v.is_finite());
            if let Some(v) = value(low).filter(|v| own(high) && *v >= lo) {
                (lo, closed[0]) = (v, true);
            }
            if let Some(v) = value(high).filter(|v| own(low) && *v <= hi) {
                (hi, closed[1]) = (v, true);
            }
        }
    }
    if lo > hi {
        return Some(Vec::new());
    }
    let mut near = params.clone();
    near.remove(var);
    let whole = Curve::new(var, gap.clone(), &near, params).and_then(|c| c.all(lo, hi, closed));
    let mut roots = match whole {
        Some(roots) => roots,
        // 分母が 0 になる点で切れる式は、分子の解のうち、どの分母も 0 でないもの
        None => {
            let f = super::fractions::split(&gap, var)?;
            let found = if f.up.uses_var(var) {
                Curve::new(var, f.up, &near, params)?.all(lo, hi, closed)?
            } else if crate::belongs::holds(&super::monotone::chain(f.up, Rel::Eq, Expr::Num(0.0)), params) == Some(false) {
                Vec::new()
            } else {
                return None;
            };
            let mut out = Vec::new();
            for r in found {
                let mut fine = true;
                for hole in &f.holes {
                    match &r.exact {
                        Some(at) => fine &= !crate::belongs::is_exact_zero(&hole.substitute(&|v| (v == var).then(|| at.clone())), params),
                        None => {
                            let w = 1e-11 * (1.0 + r.at.abs());
                            let v = Slope::new(hole, var, &near)?.over(r.at - w, r.at + w);
                            if v.is_empty() || v.lo <= 0.0 && v.hi >= 0.0 {
                                return None;
                            }
                        }
                    }
                }
                if fine {
                    out.push(r);
                }
            }
            out
        }
    };
    // ほかの条件: 解のところで、はっきり成り立つか成り立たないか
    let others: Vec<(Expr, Slope)> = rows
        .iter()
        .map(|r| {
            let e = opened(&r.0, var, params)?;
            let p = Slope::new(&e, var, &near)?;
            Some((e, p))
        })
        .collect::<Option<_>>()?;
    let mut out = Vec::new();
    for r in roots.drain(..) {
        let w = if r.exact.is_some() { 1e-14 } else { 1e-11 } * (1.0 + r.at.abs());
        let mut keep = true;
        for (e, p) in &others {
            let v = p.over(r.at - w, r.at + w);
            if v.is_empty() || v.hi < 0.0 {
                keep = false;
            } else if !(v.lo > 0.0 && v.dec >= Dec::Def) {
                // ちょうど境目: 書いた条件を、正確な値で
                let at = r.exact.as_ref()?;
                let put = crate::logic::substitute(body, &|v| (v == var).then(|| at.clone()));
                if !crate::belongs::is_exact_zero(&e.substitute(&|v| (v == var).then(|| at.clone())), params) {
                    return None;
                }
                keep &= crate::belongs::holds(&put, params)?;
            }
        }
        if keep {
            out.push(r);
        }
    }
    Some(out)
}

/// $\forall x\ (F(x)=0\land\dots\Rightarrow Q(x))$: 仮定を満たす x を全部並べ、1 つずつ Q を調べる。真偽・反例・理由
pub(super) fn follows(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>, &'static str)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let Formula::Implies(p, q) = &**body else { return None };
    let roots = solutions(var, range.as_deref(), p, params)?;
    for r in &roots {
        if !at_root(var, r, q, params)? {
            return Some((false, vec![(var.clone(), super::told(&r.given()))], "仮定の方程式の解を漏れなく並べて確かめました"));
        }
    }
    Some((true, Vec::new(), "仮定の方程式の解を漏れなく並べて確かめました"))
}

/// 解のところで Q が成り立つか。値が近似なら、境目から離れているときだけ
fn at_root(var: &str, r: &Root, q: &Formula, params: &Params) -> Option<bool> {
    if let Some(at) = &r.exact {
        let put = crate::logic::substitute(q, &|v| (v == var).then(|| at.clone()));
        return crate::belongs::holds(&put, params);
    }
    match q {
        Formula::And(v) => v.iter().try_fold(true, |all, g| Some(at_root(var, r, g, params)? && all)),
        Formula::Or(v) => v.iter().try_fold(false, |any, g| Some(at_root(var, r, g, params)? || any)),
        Formula::Not(g) => at_root(var, r, g, params).map(|t| !t),
        Formula::Chain(_) => {
            let mut rows = Vec::new();
            margins(q, &mut rows)?;
            let mut near = params.clone();
            near.remove(var);
            let w = 1e-11 * (1.0 + r.at.abs());
            let mut all = true;
            for (e, equal) in rows {
                let v = Slope::new(&opened(&e, var, params)?, var, &near)?.over(r.at - w, r.at + w);
                if v.dec < Dec::Def || v.is_empty() || v.may_contain_zero() {
                    return None;
                }
                all &= !equal && v.lo > 0.0;
            }
            Some(all)
        }
        _ => None,
    }
}

/// 値が整数の定数の式（$\frac{24}{24}$）を、その整数に。丸めを入れた割り算では 1 より少し小さい数も入り、$1-\cos x\ge0$ と言えない
fn whole_constants(e: &Expr) -> Expr {
    // 定義も記法も無い式では、文字の残る節の値は数に決まらない（節ごとに全体を展開して確かめると、長い導関数で何百 ms もかかる）
    let plain = !e.has_notation() && !crate::expand::mentions_defs(e) && elementary(e);
    e.rewrite(&|x| {
        if !matches!(x, Expr::Bin(..)) || plain && lettered(x) {
            return None;
        }
        // 文字の入った部分は数にならない（長い導関数では、部分ごとに式を組み立て直すのが判定の時間のほとんどだった）
        let mut vars = Vec::new();
        x.collect_vars(&mut vars);
        if !vars.is_empty() {
            return None;
        }
        let q = super::rational(x)?;
        let v = q.to_f64().value();
        let whole = v.abs() < 1e9 && v.fract() == 0.0 && crate::exact::num::Rat::from(v as i32) == q;
        whole.then(|| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) })
    })
}

/// 数・文字の四則と初等関数だけの式か
fn elementary(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => elementary(a),
        Expr::Bin(_, a, b) => elementary(a) && elementary(b),
        Expr::Call(Func::Sin | Func::Cos | Func::Tan | Func::Asin | Func::Acos | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp | Func::Ln | Func::Log10 | Func::Sqrt | Func::Abs, v) => v.iter().all(elementary),
        _ => false,
    }
}

/// [`elementary`] な式に、文字があるか
fn lettered(e: &Expr) -> bool {
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => lettered(a),
        Expr::Bin(_, a, b) => lettered(a) || lettered(b),
        Expr::Call(_, v) => v.iter().any(lettered),
        _ => false,
    }
}

fn size(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0);
    e.rewrite(&|_| {
        n.set(n.get() + 1);
        None
    });
    n.get()
}

fn sign(v: DecInterval) -> i32 {
    i32::from(v.lo > 0.0) - i32::from(v.hi < 0.0)
}

impl<'a> Curve<'a> {
    /// 導関数を、式が長くなりすぎない所まで用意する。関数そのものを計算できなければ None
    fn new(var: &'a str, gap: Expr, near: &Params, params: &'a Params) -> Option<Curve<'a>> {
        let mut c = Curve { var, params, exprs: vec![gap], f: Vec::new() };
        for k in 0..=FAR {
            if k > ORDER && size(&c.exprs[k]) > SHORT {
                break;
            }
            match Slope::new(&c.exprs[k], var, near) {
                Some(p) => c.f.push(p),
                None if k == 0 => return None,
                None => break,
            }
            match crate::diff::diff(&c.exprs[k], var) {
                Ok(d) => c.exprs.push(whole_constants(&d)),
                Err(_) => break,
            }
        }
        Some(c)
    }

    fn over(&self, k: usize, a: f64, b: f64) -> DecInterval {
        self.f[k].over(a, b)
    }

    /// 1 点での符号（決まらなければ 0）
    fn point(&self, k: usize, x: f64) -> i32 {
        let v = self.over(k, x, x);
        if v.is_empty() || v.dec < Dec::Def { 0 } else { sign(v) }
    }

    /// `t` から先（`way` の向き）に解が無いと言えるか
    fn clear(&self, t: f64, way: f64) -> bool {
        let (a, b) = if way > 0.0 { (t, f64::INFINITY) } else { (f64::NEG_INFINITY, t) };
        self.leaves(a, b, way)
    }

    /// 区間の端（`way` が正なら左の端 a、負なら右の端 b）から進むと、F が 0 から離れていくだけか: F⁽ᵏ⁾ の符号が 1 つで、
    /// 端での F から F⁽ᵏ⁻¹⁾ までが、同じ向き
    fn leaves(&self, a: f64, b: f64, way: f64) -> bool {
        let t = if way > 0.0 { a } else { b };
        let first = self.over(0, a, b);
        if first.is_empty() || !first.may_contain_zero() {
            return true;
        }
        if first.dec < Dec::Dac {
            return false;
        }
        (1..self.f.len()).any(|k| {
            let v = self.over(k, a, b);
            if v.dec < Dec::Dac || v.is_empty() || (1..k).any(|j| self.over(j, a, b).dec < Dec::Dac) {
                return false;
            }
            // 進む向きに増えるか減るか。奇数階は、向きで符号が変わる
            let s = i32::from(v.lo >= 0.0) - i32::from(v.hi <= 0.0);
            let turn = |j: usize| if way < 0.0 && j % 2 == 1 { -1 } else { 1 };
            s != 0 && (0..k).all(|j| self.point(j, t) * turn(j) == s * turn(k))
        })
    }

    fn all(&self, lo: f64, hi: f64, closed: [bool; 2]) -> Option<Vec<Root>> {
        // 定義される範囲と、分母が 0 になる点で区切る
        let (mut lo, mut hi, mut closed) = (lo, hi, closed);
        let mut breaks = Vec::new();
        for (at, way) in edges(&self.exprs[0], self.var, self.params) {
            match way {
                Edge::From(shut) if at >= lo => (lo, closed[0]) = (at, shut && (closed[0] || at > lo)),
                Edge::To(shut) if at <= hi => (hi, closed[1]) = (at, shut && (closed[1] || at < hi)),
                Edge::Pole => breaks.push(at),
                _ => {}
            }
        }
        if lo > hi {
            return Some(Vec::new());
        }
        breaks.retain(|v| lo < *v && *v < hi);
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        breaks.insert(0, lo);
        breaks.push(hi);
        let mut out = Vec::new();
        let last = breaks.len() - 2;
        for (k, w) in breaks.windows(2).enumerate() {
            out.extend(self.between(w[0], w[1], [k == 0 && closed[0], k == last && closed[1]])?);
        }
        Some(out)
    }

    /// 途中に切れ目の無い範囲の解
    fn between(&self, lo: f64, hi: f64, closed: [bool; 2]) -> Option<Vec<Root>> {
        let mut out = Vec::new();
        let sizes = [2.7, 9.1, 33.3, 257.9, 4099.7, 1.0e5 + 0.7, 1.0e7 + 0.3];
        let middle = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0.0 };
        let left = if lo.is_finite() { lo } else { middle - sizes.iter().find(|t| self.clear(middle - *t, -1.0))? };
        let right = if hi.is_finite() { hi } else { middle + sizes.iter().find(|t| self.clear(middle + *t, 1.0))? };
        if left == right {
            let e = self.exact_at(left)?;
            return Some(if closed[0] && closed[1] && self.vanishes(0, &e) { vec![Root { at: left, exact: Some(e) }] } else { Vec::new() });
        }
        // 端そのものが解なら、端の近くにはほかに無い所まで離れる
        let (mut from, mut to) = (left, right);
        for (end, shut, way) in [(lo, closed[0], 1.0), (hi, closed[1], -1.0)] {
            if !end.is_finite() || self.point(0, end) != 0 {
                continue;
            }
            let near = |k: i32| {
                let h = (right - left) * 0.5f64.powi(k);
                if way > 0.0 { (end, end + h) } else { (end - h, end) }
            };
            let root = self.exact_at(end).filter(|e| self.vanishes(0, e));
            let step = (4..45).find(|k| {
                let (a, b) = near(*k);
                let v = self.over(0, a, b);
                // 端が m 重の解（$\cos T=1$ の 0）なら、m 階の導関数の符号が 1 つの所まで（テイラーの定理）
                let alone = |e: &Expr| {
                    (1..self.f.len()).take_while(|m| *m == 1 || self.vanishes(*m - 1, e)).any(|m| {
                        let v = self.over(m, a, b);
                        v.dec >= Dec::Dac && sign(v) != 0
                    })
                };
                v.dec >= Dec::Dac && root.as_ref().map_or_else(|| !v.is_empty() && !v.may_contain_zero(), alone)
            })?;
            let step = (right - left) * 0.5f64.powi(step);
            if way > 0.0 {
                from = end + step;
            } else {
                to = end - step;
            }
            if let Some(e) = root.filter(|_| shut) {
                out.push(Root { at: end, exact: Some(e) });
            }
        }
        let mut cells = vec![(from, to)];
        let mut seen = 0;
        while let Some((a, b)) = cells.pop() {
            seen += 1;
            if seen > CELLS {
                return None;
            }
            let v = self.over(0, a, b);
            if v.is_empty() || !v.may_contain_zero() {
                continue;
            }
            if v.dec >= Dec::Dac && self.f.len() > 1 {
                if sign(self.over(1, a, b)) != 0 {
                    match (self.point(0, a), self.point(0, b)) {
                        (0, _) | (_, 0) => {}
                        (p, q) if p == q => continue,
                        (p, _) => {
                            out.push(self.refined(a, b, p));
                            continue;
                        }
                    }
                } else if b - a < 0.05 * (1.0 + a.abs()) {
                    let k = (2..self.f.len()).find(|k| {
                        let v = self.over(*k, a, b);
                        v.dec >= Dec::Dac && sign(v) != 0
                    });
                    if let Some(e) = k.and_then(|k| self.touching(k, a, b)) {
                        out.push(e);
                        continue;
                    }
                }
            }
            if self.leaves(a, b, 1.0) || self.leaves(a, b, -1.0) {
                continue;
            }
            if b - a <= 1e-12 * (1.0 + a.abs()) {
                return None;
            }
            // 真ん中が解に当たらないように、少しずらす
            let m = [0.5, 0.4375, 0.5625, 0.40625].iter().map(|w| a + w * (b - a)).find(|m| self.point(0, *m) != 0).unwrap_or(a + 0.47 * (b - a));
            cells.push((a, m));
            cells.push((m, b));
        }
        out.sort_by(|a, b| a.at.total_cmp(&b.at));
        Some(out)
    }

    /// 符号の変わる単調な区間の中の解
    fn refined(&self, mut a: f64, mut b: f64, was: i32) -> Root {
        let mut v = [0.0];
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if m <= a || m >= b {
                break;
            }
            self.f[0].program.eval_batch_real(&[&[m]], &mut v);
            if v[0] == 0.0 {
                (a, b) = (m, m);
                break;
            }
            if (v[0] > 0.0) == (was > 0) { a = m } else { b = m }
        }
        let at = 0.5 * (a + b);
        match self.exact_at(at).filter(|e| self.vanishes(0, e)) {
            Some(e) => Root { at: number(&e).unwrap_or(at), exact: Some(e) },
            None => Root { at, exact: None },
        }
    }

    /// $F^{(k)}$ の符号が 1 つの区間の中で、$F^{(k-1)}$ までが全部 0 の点
    fn touching(&self, k: usize, a: f64, b: f64) -> Option<Root> {
        // F⁽ᵏ⁻¹⁾ の零点へ
        let (mut p, mut q, mut v) = (a, b, [0.0]);
        let mut slope = |x: f64| {
            self.f[k - 1].program.eval_batch_real(&[&[x]], &mut v);
            v[0]
        };
        let (s, t) = (slope(p), slope(q));
        if !(s * t < 0.0) {
            return None;
        }
        for _ in 0..100 {
            let m = 0.5 * (p + q);
            if slope(m) * s > 0.0 { p = m } else { q = m }
        }
        let e = self.exact_at(0.5 * (p + q))?;
        let at = number(&e).filter(|x| *x > a && *x < b)?;
        (0..k).all(|j| self.vanishes(j, &e)).then_some(Root { at, exact: Some(e) })
    }

    fn vanishes(&self, k: usize, at: &Expr) -> bool {
        crate::belongs::is_exact_zero(&self.exprs[k].substitute(&|v| (v == self.var).then(|| at.clone())), self.params)
    }

    /// x に近い、書きやすい数（分数・π の分数倍・分数の平方根・e の分数乗・分数の対数）
    fn exact_at(&self, x: f64) -> Option<Expr> {
        let ratio = |x: f64| {
            (1..=48).find_map(|q| {
                let p = (x * f64::from(q)).round();
                ((x * f64::from(q) - p).abs() <= 1e-7 * (1.0 + p.abs()) && p.abs() < 1e9).then(|| {
                    let n = Expr::Num(p.abs());
                    let e = if q == 1 { n } else { Expr::Bin(BinOp::Div, Box::new(n), Box::new(Expr::Num(f64::from(q)))) };
                    if p < 0.0 { Expr::Neg(Box::new(e)) } else { e }
                })
            })
        };
        let of = |f: Func, e: Expr| Expr::Call(f, vec![e]);
        ratio(x)
            .or_else(|| ratio(x / std::f64::consts::PI).map(|e| Expr::Bin(BinOp::Mul, Box::new(e), Box::new(Expr::Const(Constant::Pi)))))
            // 平方根・e のべき・対数（当てはまるかは、呼ぶ側が正確な式で確かめる）
            .or_else(|| ratio(x * x).map(|e| if x < 0.0 { Expr::Neg(Box::new(of(Func::Sqrt, e))) } else { of(Func::Sqrt, e) }))
            .or_else(|| (x > 0.0).then(|| ratio(x.ln())).flatten().map(|e| of(Func::Exp, e)))
            .or_else(|| (x.abs() < 20.0).then(|| ratio(x.exp())).flatten().map(|e| of(Func::Ln, e)))
    }
}

fn number(e: &Expr) -> Option<f64> {
    super::orbits::value(e, &Params::new())
}

enum Edge {
    /// ここから先だけで定義される（端が入るか）
    From(bool),
    To(bool),
    /// 分母が 0
    Pole,
}

/// $\ln$・平方根の中身と分母が 1 次式のときの、定義される範囲の端と切れ目
fn edges(e: &Expr, var: &str, params: &Params) -> Vec<(f64, Edge)> {
    use crate::functions::Func::{Ln, Log10, Sqrt};
    let zero = |e: &Expr| Wide::new(e, var, params)?.linear().filter(|(k, _)| *k != 0.0).map(|(k, c)| (-c / k, k));
    let found = std::cell::RefCell::new(Vec::new());
    let half = |e: &Expr, shut: bool| {
        if let Some((at, k)) = zero(e) {
            found.borrow_mut().push((at, if k > 0.0 { Edge::From(shut) } else { Edge::To(shut) }));
        }
    };
    let pole = |e: &Expr| {
        if let Some((at, _)) = zero(e) {
            found.borrow_mut().push((at, Edge::Pole));
        }
    };
    e.rewrite(&|x| {
        match x {
            Expr::Call(Ln | Log10, v) if v.len() == 1 => half(&v[0], false),
            Expr::Call(Sqrt, v) if v.len() == 1 => half(&v[0], true),
            Expr::Bin(BinOp::Div, _, b) => pole(b),
            Expr::Bin(BinOp::Pow, a, b) => match super::orbits::value(b, params).filter(|_| !b.uses_var(var)) {
                Some(n) if n.fract() != 0.0 => half(a, n > 0.0),
                Some(n) if n < 0.0 => pole(a),
                _ => {}
            },
            _ => {}
        }
        None
    });
    found.into_inner()
}
