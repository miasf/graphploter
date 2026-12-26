//! 二重の級数。数を 1 つずつ足すのでは終わらないものを、部分和の外挿で:
//!
//! - 項の中に、番号で決まる端の和がある $\sum_{n=1}^\infty\frac1{n^2}\sum_{m=1}^n\frac1m=2\zeta(3)$（部分和の残りに $\frac{\ln N}N$ が入る）
//! - 整数の組を動く $\sum_{(m,n)\ne(0,0)}\frac1{(m^2+n^2)^2}$（箱 $\lvert m\rvert,\lvert n\rvert\le N$ の部分和）。
//!   絶対収束しないものは、足す順番で値が変わるので、値を出さない
//!
//! どちらも、2 倍ずつの $N$ の部分和から残りの項を順に消し、最後の 2 段の値が合ったときだけ答える

use super::*;
use crate::logic::{Lit, Op};
use num_complex::Complex64 as C;

/// 残りが $\sum_jc_jN^{-p_j}$ の部分和（$N$ は 2 倍ずつ）の極限。差が縮まないか、最後の 2 段が合わなければ None
fn limit_of(partial: &[f64], powers: &[i32]) -> Option<f64> {
    if partial.len() < 6 || partial.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let gaps: Vec<f64> = partial.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let last = *partial.last()?;
    // 等比のように速く縮む和 $\sum2^{-m-n}$ は、端の 2 回がもう丸めより小さい
    if gaps[gaps.len() - 2..].iter().all(|d| *d <= 1e-15 * last.abs()) {
        return Some(last);
    }
    if !gaps[gaps.len() - 4..].windows(2).all(|w| w[1] < 0.85 * w[0]) {
        return None;
    }
    let mut t = partial.to_vec();
    let mut ends = vec![last];
    for p in powers {
        if t.len() < 2 {
            break;
        }
        let q = 2f64.powi(*p);
        t = t.windows(2).map(|w| (q * w[1] - w[0]) / (q - 1.0)).collect();
        ends.push(*t.last()?);
    }
    let [.., a, b] = ends[..] else { return None };
    ((a - b).abs() <= 3e-11 * b.abs().max(1e-3)).then_some(b)
}

/// 項に、番号 `var` で値の変わる、終わりの無い和・積があるか
pub(super) fn endless_inside(body: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    body.rewrite(&|e| {
        if let Expr::Binder { op, args, .. } = e {
            found.set(found.get() || matches!(op.as_str(), "sum" | "prod") && e.uses_var(var) && args.iter().any(|a| a.infinity_sign().is_some()));
        }
        None
    });
    found.get()
}

/// 項に、番号 `var` で端の決まる有限の和・積があるか
fn grows_inside(body: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    body.rewrite(&|e| {
        if let Expr::Binder { op, args, .. } = e {
            found.set(found.get() || matches!(op.as_str(), "sum" | "prod") && args.len() == 2 && args[1].uses_var(var) && args[1].infinity_sign().is_none());
        }
        None
    });
    found.get()
}

/// $\sum_{n=a}^\infty$ の、項の中に有限の和があるもの。値は、発散と分かれば None
pub(super) fn growing(body: &Expr, var: &str, f: &crate::eval::Program, a: i64) -> Option<Option<f64>> {
    if !grows_inside(body, var) || !(-64..=64).contains(&a) {
        return None;
    }
    const TOP: i64 = 2048;
    let xs: Vec<f64> = (a..=TOP).map(|n| n as f64).collect();
    let mut out = vec![C::default(); xs.len()];
    f.eval_batch(&[&xs], &mut out);
    let terms: Vec<f64> = out.iter().map(|v| crate::eval::as_real(*v)).collect();
    if terms.iter().any(|t| !t.is_finite()) {
        return None;
    }
    let at = |n: i64| crate::accurate::sum(&terms[..(n - a + 1) as usize]);
    let ends: Vec<i64> = (0..).map(|k| TOP >> k).take_while(|n| *n >= 4 && *n > a).collect();
    let partial: Vec<f64> = ends.into_iter().rev().map(at).collect();
    // 2 倍ずつの部分和の差が、同じ符号のまま縮まない $\sum\frac{H_n}n$
    let gaps: Vec<f64> = partial.windows(2).map(|w| w[1] - w[0]).collect();
    if gaps.len() >= 4 && gaps[gaps.len() - 4..].windows(2).all(|w| w[0] * w[1] > 0.0 && w[1].abs() >= w[0].abs()) {
        return Some(None);
    }
    limit_of(&partial, &[1, 1, 2, 2, 3, 3, 4, 4]).map(Some)
}

/// 積 $u(m)\,v(n)$ に分ける。分けられなければ None
fn parted(e: &Expr, m: &str, n: &str) -> Option<(Expr, Expr)> {
    let one = || Expr::Num(1.0);
    let join = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    match (e.uses_var(m), e.uses_var(n)) {
        (_, false) => return Some((e.clone(), one())),
        (false, true) => return Some((one(), e.clone())),
        _ => {}
    }
    match e {
        Expr::Neg(a) => parted(a, m, n).map(|(u, v)| (Expr::Neg(Box::new(u)), v)),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let ((u, v), (p, q)) = (parted(a, m, n)?, parted(b, m, n)?);
            Some((join(*op, u, p), join(*op, v, q)))
        }
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(x) if x.fract() == 0.0) => {
            let (u, v) = parted(a, m, n)?;
            Some((join(BinOp::Pow, u, (**k).clone()), join(BinOp::Pow, v, (**k).clone())))
        }
        _ => None,
    }
}

/// 定義の仮引数の名前（`#0`）が残っているか
fn uses_argument(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.iter().any(|n| super::is_argument(n))
}

impl Expander<'_> {
    /// `f` の間、∞ までの和を打ち切らない
    pub(crate) fn with_whole_tails<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let before = std::mem::replace(&mut self.whole_tails, true);
        let out = f(self);
        self.whole_tails = before;
        out
    }

    /// 文字の残る $\sum_{k=a}^\infty g$ を、文字に数が入ってから ∞ まで足す節に。閉じた形のあるべき級数は、その式
    pub(super) fn whole_tail(&mut self, var: &str, a: i64, body: &Expr, g: &Expr) -> Result<Expr, String> {
        if let Some(e) = self.power_series(var, a, g) {
            return Ok(e);
        }
        let start = Lit { l: Expr::Num(a as f64), op: Op::Le, r: Expr::Var(var.into()) };
        let shape = crate::pointwise::ranged::read(true, vec![start], var, &|_| false).ok_or("内部エラー: ∞ までの和の形")?;
        self.ranged_node(&shape, var, body)
    }

    /// 文字 `letters` で値の変わる、∞ までの和があるか。定義した関数・名前の中も見る
    pub(super) fn endless_within(&self, e: &Expr, letters: &[String]) -> bool {
        self.endless_from(e, letters, &mut Vec::new())
    }

    /// 同じ定義・スライダーの新しい計算（∞ までの和を打ち切らない指定も同じ）
    pub(crate) fn beside(&self) -> Expander<'_> {
        Expander { whole_tails: self.whole_tails, ..Expander::new(self.defs, self.params) }
    }

    /// 番号 `n` で変わる ∞ までの和が `e` にあり、まだ打ち切らない計算の中でない
    pub(crate) fn varies_endlessly(&self, e: &Expr, n: &str) -> bool {
        !self.whole_tails && self.endless_within(e, &[n.to_string()])
    }

    fn endless_from(&self, e: &Expr, letters: &[String], seen: &mut Vec<String>) -> bool {
        let found = std::cell::Cell::new(false);
        let calls = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|e| {
            match e {
                Expr::Binder { op, args, .. } if op == "sum" => {
                    let endless = args.iter().any(|a| a.infinity_sign().is_some());
                    found.set(found.get() || endless && letters.iter().any(|v| e.uses_var(v)));
                }
                Expr::Apply { name, args, .. } if args.iter().any(|a| letters.iter().any(|v| a.uses_var(v))) => calls.borrow_mut().push(name.clone()),
                _ => {}
            }
            None
        });
        found.get() || calls.into_inner().iter().any(|n| self.endless_definition(n, seen))
    }

    /// 関数 `name` の値に、引数で変わる ∞ までの和があるか
    fn endless_definition(&self, name: &str, seen: &mut Vec<String>) -> bool {
        if seen.iter().any(|s| s == name) {
            return false;
        }
        seen.push(name.to_string());
        let Some(Def::Function { args, body }) = self.defs.get(name) else { return false };
        self.endless_from(body, args, seen)
    }

    /// 番号の組 `values` の全部での、項 `body` の和（積）。項の中の ∞ までの和は、番号に数を入れて足す。
    /// 項が数にならない（座標が残る・収束しない所がある）なら None
    pub(super) fn whole_tail_total(&mut self, sum: bool, names: &[String], values: &[Vec<f64>], body: &Expr) -> Option<f64> {
        let g = self.with_whole_tails(|x| x.scalar(body)).ok()?;
        let letters: Vec<&str> = names.iter().map(String::as_str).collect();
        let f = crate::eval::Program::compile_with(&g, &letters, self.params).ok()?;
        let columns: Vec<Vec<f64>> = (0..names.len()).map(|k| values.iter().map(|v| v[k]).collect()).collect();
        let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let mut out = vec![C::default(); values.len()];
        f.eval_batch(&inputs, &mut out);
        let terms: Vec<f64> = out.iter().map(|v| crate::eval::as_real(*v)).collect();
        if terms.iter().any(|t| !t.is_finite()) {
            return None;
        }
        f.used_params().iter().for_each(|p| note_param(p));
        mark_numeric();
        Some(if sum { crate::accurate::sum(&terms) } else { crate::accurate::product(&terms) })
    }

    /// 範囲 `bounds` の中の数か所で、中の ∞ までの和の値が決まるか
    pub(super) fn tails_settle(&self, f: &crate::eval::Program, bounds: &[(Bound, Bound)]) -> bool {
        [0.137, 0.434, 0.782].iter().all(|s| {
            let mut at: Vec<f64> = Vec::new();
            for (a, b) in bounds {
                let (a, b) = (bound_at(a, &at), bound_at(b, &at));
                at.push(match (a.is_finite(), b.is_finite()) {
                    (true, true) => a + s * (b - a),
                    (true, false) => a + b.signum() * s / (1.0 - s),
                    (false, true) => b + a.signum() * s / (1.0 - s),
                    _ => 2.0 * s - 1.0,
                });
            }
            let inputs: Vec<&[f64]> = at.chunks(1).collect();
            let mut out = [C::default()];
            f.eval_batch(&inputs, &mut out);
            out[0].re.is_finite() && out[0].im.is_finite()
        })
    }

    /// 引数が数の $f(1)$・$f'(1)$ で、$f$ の中に引数で変わる ∞ までの和があるもの。収束しなければ誤り
    pub(super) fn applied_with_whole_tails(&mut self, call: &Expr, name: &str, args: &[Expr]) -> Result<Option<Val>, String> {
        if self.whole_tails || self.limit_sample_depth > 0 || self.probing_limit || !self.endless_definition(name, &mut Vec::new()) {
            return Ok(None);
        }
        if args.is_empty() || !args.iter().all(|a| self.numeric_value(a).is_some()) {
            return Ok(None);
        }
        let depth = self.stack.len();
        let value = self.with_whole_tails(|x| x.scalar(call)).ok().and_then(|v| self.constant_value(&v));
        self.stack.truncate(depth);
        if let Some(v) = value.filter(|v| v.is_finite()) {
            mark_numeric();
            return Ok(Some(Val::S(complex_constant(v))));
        }
        // 値が無いわけは、引数を入れた和の誤りから
        let found = self.apply_by_substitution(name, args);
        self.stack.truncate(depth);
        match found {
            Err(e) if e.starts_with('Σ') => Err(e),
            // 級数の微分 d/dx Σ は、引数を先に入れると変数が残る。値の無い所（極・収束しない所）と言う
            Ok(Some(Val::S(v))) if uses_argument(&v) => {
                let at = args.iter().filter_map(|a| self.numeric_value(a)).map(crate::discrete::complex_text).collect::<Vec<_>>().join(", ");
                Err(format!("{}({at}) の値がありません（級数の項に値の決まらない番号があるか、級数が収束しません）", super::pretty_name(name)))
            }
            Ok(Some(v)) if !matches!(call, Expr::Apply { primes, .. } if *primes > 0) => Ok(Some(v)),
            _ => Ok(None),
        }
    }

    /// 無限の和の中の無限の和 $\sum_{m=a}^\infty c(m)\sum_{n=b}^\infty h(m,n)$（端 $b$ は $m$ の式でもよい）。
    /// 積に分かれれば 2 つの和の積、そうでなければ、絶対収束するときだけ整数の組の上の和
    pub(super) fn nested_sum(&mut self, m: &str, a: i64, body: &Expr) -> Option<Result<Expr, String>> {
        let (front, inner) = match body {
            Expr::Bin(BinOp::Mul, c, s) => (Some(&**c), &**s),
            _ => (None, body),
        };
        let Expr::Binder { op, var: n, args, body: h } = inner else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        if op != "sum" || n == m || hi.infinity_sign() != Some(1) || lo.uses_var(n) || front.is_some_and(|c| c.uses_var(n)) {
            return None;
        }
        let whole = front.map_or((**h).clone(), |c| Expr::Bin(BinOp::Mul, Box::new(c.clone()), h.clone()));
        let flat = self.scalar(&whole).ok()?;
        crate::eval::Program::compile_with(&flat, &[m, n], self.params).ok()?;
        if !lo.uses_var(m) {
            if let Some((u, v)) = parted(&whole, m, n) {
                let b = self.whole_ends(n, lo, None, "Σ の範囲").ok()?.0;
                let (first, second) = (self.infinite_sum(m, a, &u), self.infinite_sum(n, b, &v));
                return Some(first.and_then(|p| Ok(Expr::Bin(BinOp::Mul, Box::new(p), Box::new(second?)))));
            }
        }
        // 中が等比級数の $\sum_{n\ge2}\sum_{k\ge2}\frac1{n^k}$ は、項の大きさが遅くしか減らないので、閉じた形の値で
        if let Some(v) = self.closed_nested(m, a, body) {
            return Some(v);
        }
        use crate::parser::{Chain, Formula, SetE};
        let letter = |v: &str| Expr::Var(v.into());
        let from = |lo: Expr, v: &str| Formula::Chain(Chain { exprs: vec![lo, letter(v)], rels: vec![Rel::Le], pos: vec![0; 2] });
        let integer = |v: &str| Formula::In(letter(v), SetE::Numbers('ℤ'));
        let cond = Formula::And(vec![integer(m), integer(n), from(Expr::Num(a as f64), m), from(lo.clone(), n)]);
        self.lattice_sum(&[m.to_string(), n.clone()], &cond, &whole).filter(|r| !matches!(r, Err(e) if !e.starts_with('Σ')))
    }

    /// 厳密の道（[`crate::exact::double_sum`]）で決まる 2 重の級数の値か、発散
    fn closed_nested(&mut self, m: &str, a: i64, body: &Expr) -> Option<Result<Expr, String>> {
        let whole = Expr::Binder { op: "sum".into(), var: m.into(), args: vec![Expr::Num(a as f64), Expr::Num(f64::INFINITY)], body: Box::new(body.clone()) };
        let found = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
            crate::exact::convert::Converter::new(self.defs, self.params).double_series(&whole)
        })
        .0?;
        match found {
            Ok(t) => {
                let (re, im) = crate::exact::ball::value(&t, 64).ok()?.to_f64();
                let mut names = Vec::new();
                body.collect_vars(&mut names);
                names.iter().filter(|n| self.params.contains_key(*n)).for_each(|n| note_param(n));
                (im == 0.0).then_some(Ok(Expr::Num(re)))
            }
            Err(crate::exact::Stop::NotExist(why)) => Some(Err(format!("Σ が発散します（{why}）"))),
            Err(_) => None,
        }
    }

    /// 整数の組 (m, n) を動く、上の端の無い和。条件が両方の番号を無限に動かすときだけ
    pub(super) fn lattice_sum(&mut self, names: &[String], cond: &crate::parser::Formula, body: &Expr) -> Option<Result<Expr, String>> {
        let [m, n] = names else { return None };
        let clauses = crate::logic::clauses(cond, names, &|n: &str| set_def(n)).ok()?;
        let vars = [m.as_str(), n.as_str()];
        let whole = |l: &Lit| vars.iter().any(|v| crate::pointwise::ranged::integer_literal(&l.l, l.op, &l.r, v));
        // 両方が整数を動くと書いてあるか（無ければ、書いていない範囲は決めつけない）
        let integers = |c: &Vec<Lit>| vars.iter().all(|v| c.iter().any(|l| crate::pointwise::ranged::integer_literal(&l.l, l.op, &l.r, v)));
        if clauses.is_empty() || !clauses.iter().all(integers) {
            return None;
        }
        let compile = |x: &mut Self, e: &Expr| x.scalar(e).ok().and_then(|e| crate::eval::Program::compile_with(&e, &vars, x.params).ok());
        let mut tests = Vec::new();
        for c in &clauses {
            let mut lits = Vec::new();
            for l in c.iter().filter(|l| !whole(l)) {
                lits.push((compile(self, &l.l)?, l.op, compile(self, &l.r)?));
            }
            tests.push(lits);
        }
        let f = compile(self, body)?;
        f.used_params().iter().for_each(|p| note_param(p));
        // まず 256 まで。残りの消し方が合わなければ 512 まで
        const FIRST: i64 = 256;
        const TOP: i64 = 2 * FIRST;
        let steps: Vec<i32> = (1..=8).collect();
        // 箱の外側の 1 周ずつ
        let ring = |r: i64| -> (Vec<f64>, Vec<f64>) {
            let sides = (-r..=r).flat_map(|j| [(r, j), (-r, j)]).chain((1 - r..r).flat_map(|j| [(j, r), (j, -r)]));
            let points: Vec<(i64, i64)> = if r == 0 { vec![(0, 0)] } else { sides.collect() };
            points.into_iter().map(|(a, b)| (a as f64, b as f64)).unzip()
        };
        let (mut sum, mut size) = (Vec::new(), Vec::new());
        let (mut totals, mut sizes) = (Vec::new(), Vec::new());
        let mut reach = [0i64; 4];
        let mut last = TOP;
        for r in 0..=TOP {
            let (xs, ys) = ring(r);
            let value = |p: &crate::eval::Program| {
                let mut out = vec![C::default(); xs.len()];
                p.eval_batch(&[&xs, &ys], &mut out);
                out.into_iter().map(|v| crate::eval::as_real(v)).collect::<Vec<f64>>()
            };
            let mut inside = vec![false; xs.len()];
            for lits in &tests {
                let mut all = vec![true; xs.len()];
                for (l, op, q) in lits {
                    for (ok, (a, b)) in all.iter_mut().zip(value(l).into_iter().zip(value(q))) {
                        *ok &= match op {
                            Op::Lt => a < b,
                            Op::Le => a <= b,
                            Op::Eq => a == b,
                            Op::Ne => a != b,
                        };
                    }
                }
                inside.iter_mut().zip(all).for_each(|(i, a)| *i |= a);
            }
            for (k, v) in value(&f).into_iter().enumerate().filter(|(k, _)| inside[*k]) {
                if !v.is_finite() {
                    let (a, b) = (xs[k], ys[k]);
                    return Some(Err(format!("({}, {}) = ({a}, {b}) の項が、実数の値になりません", screen_name(m), screen_name(n))));
                }
                sum.push(v);
                size.push(v.abs());
                for (side, c) in [(0, xs[k]), (1, -xs[k]), (2, ys[k]), (3, -ys[k])] {
                    reach[side] = reach[side].max(c as i64);
                }
            }
            if r >= 2 && r.count_ones() == 1 {
                totals.push(crate::accurate::sum(&sum));
                sizes.push(crate::accurate::sum(&size));
            }
            if r == FIRST {
                let gaps: Vec<f64> = sizes.windows(2).map(|w: &[f64]| w[1] - w[0]).collect();
                let slow = gaps[gaps.len() - 3..].windows(2).any(|w| w[1] >= 0.85 * w[0]);
                if slow || limit_of(&sizes, &steps).is_some() && limit_of(&totals, &steps).is_some() {
                    last = r;
                    break;
                }
            }
        }
        // どちらかの番号が箱の端まで届かなければ、有限の集合か細い集合
        if reach[0].max(reach[1]) < last || reach[2].max(reach[3]) < last {
            return None;
        }
        // 項が小さくならない和（範囲の書き忘れ）は、範囲を尋ねる
        let largest = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(*x));
        if largest(&size[size.len() - size.len() / 8..]) >= 0.5 * largest(&size) {
            return None;
        }
        mark_numeric();
        if limit_of(&sizes, &steps).is_none() {
            return Some(Err("Σ が収束するかを確かめられません（項の絶対値の和が、収束しないか、とても遅い。絶対収束しない二重の級数は、足す順番で値が変わります）".into()));
        }
        Some(limit_of(&totals, &steps).map(Expr::Num).ok_or_else(|| "Σ の値を、数値計算で確かめられません".into()))
    }
}
