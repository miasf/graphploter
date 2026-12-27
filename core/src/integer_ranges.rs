//! 整数の点の集合 $\{(x,y)\in\mathbb Z^2\mid x\ge0,\ y\ge0,\ 2x+5y\le20\}$ の範囲を、1 次の不等式から決める。
//!
//! 1 つの不等式だけを見ても $x$ の上の端は決まらない（$2x\le20-5y$）。ほかの文字を 1 つずつ消すと（不等式どうしに正の数を掛けて足す。
//! フーリエ・モツキンの消去）、文字 1 つの不等式だけが残り、それが端になる。
//!
//! - [`bounds`]: 数だけの不等式の、文字ごとの端。調べる箱を絞る（`views/set_of_sets.rs`）。1 次でない条件は使わないので、端は広めになるだけ
//! - [`count`]: 条件が 1 次の不等式だけの集合の個数。いちばん内の文字は端の差で数えるので、点を並べない
//! - [`nested`]: 定義の引数が残った $N(n)=\#\{(x,y)\mid x,y\ge0,\ 2x+5y\le n\}$ の、文字ごとの範囲の条件。引数の値は後で入る
//!
//! 係数は整数のまま（割り算をしない）なので、端の上の点を丸めで落とさない

use crate::diff::{add, div, mul, sub};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 不等式の数の目安（消去で増えすぎたら、決めない）
const MOST: usize = 4000;
/// 係数の大きさの目安（ここまでの整数の積・和は、丸めが無い）
const LARGE: f64 = 1e15;
/// [`count`] で動かす外側の組の数の目安
const STEPS: u64 = 20_000_000;

/// $\sum c_iv_i+k+\sum(\text{数}\times\text{文字の式})\le0$（`strict` なら $<0$）
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Half {
    c: Vec<f64>,
    k: f64,
    /// 動かす文字の入らない、値の決まっていない式とその係数
    rest: Vec<(Expr, f64)>,
    strict: bool,
}

/// 1 次式。1 次でなければ None。`value` は、スライダーの値
fn affine(e: &Expr, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Option<Half> {
    let number = |k: f64| Half { c: vec![0.0; vars.len()], k, rest: Vec::new(), strict: false };
    let plain = |h: &Half| (h.rest.is_empty() && h.c.iter().all(|c| *c == 0.0)).then_some(h.k);
    let found = match e {
        Expr::Num(v) if v.is_finite() => number(*v),
        Expr::Num(_) => return None,
        Expr::Var(v) => match (vars.iter().position(|w| w == v), value(v)) {
            (Some(i), _) => {
                let mut h = number(0.0);
                h.c[i] = 1.0;
                h
            }
            (None, Some(k)) => number(k),
            (None, None) => Half { rest: vec![(e.clone(), 1.0)], ..number(0.0) },
        },
        Expr::Neg(a) => affine(a, vars, value)?.times(-1.0),
        Expr::Bin(BinOp::Add, a, b) => affine(a, vars, value)?.plus(&affine(b, vars, value)?),
        Expr::Bin(BinOp::Sub, a, b) => affine(a, vars, value)?.plus(&affine(b, vars, value)?.times(-1.0)),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let (x, y) = (affine(a, vars, value), affine(b, vars, value));
            match (op, x.as_ref().and_then(plain), y.as_ref().and_then(plain)) {
                (BinOp::Mul, Some(k), _) => y?.times(k),
                (BinOp::Mul, _, Some(k)) => x?.times(k),
                (BinOp::Div, _, Some(k)) if k != 0.0 => x?.times(1.0 / k),
                _ if !vars.iter().any(|v| e.uses_var(v)) => Half { rest: vec![(e.clone(), 1.0)], ..number(0.0) },
                _ => return None,
            }
        }
        _ if !vars.iter().any(|v| e.uses_var(v)) => Half { rest: vec![(e.clone(), 1.0)], ..number(0.0) },
        _ => return None,
    };
    Some(found)
}

impl Half {
    fn times(mut self, m: f64) -> Half {
        self.c.iter_mut().for_each(|c| *c *= m);
        self.k *= m;
        self.rest.iter_mut().for_each(|r| r.1 *= m);
        self
    }

    fn plus(mut self, o: &Half) -> Half {
        self.c.iter_mut().zip(&o.c).for_each(|(a, b)| *a += b);
        self.k += o.k;
        for (e, m) in &o.rest {
            match self.rest.iter_mut().find(|r| r.0 == *e) {
                Some(r) => r.1 += m,
                None => self.rest.push((e.clone(), *m)),
            }
        }
        self.rest.retain(|r| r.1 != 0.0);
        self.strict |= o.strict;
        self
    }

    fn free(&self) -> bool {
        self.c.iter().all(|c| *c == 0.0)
    }

    /// 係数が全部整数か（文字の値が整数なら、端を丸めずに決められる）
    fn whole(&self) -> bool {
        self.c.iter().chain([&self.k]).chain(self.rest.iter().map(|r| &r.1)).all(|v| v.fract() == 0.0 && v.abs() < LARGE)
    }
}

/// 関係 `l op r` を不等式に。1 次でなければ空
pub(crate) fn halves(gap: &Expr, op: crate::logic::Op, vars: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Vec<Half> {
    use crate::logic::Op;
    let Some(h) = affine(gap, vars, value) else { return Vec::new() };
    match op {
        Op::Le => vec![h],
        Op::Lt => vec![Half { strict: true, ..h }],
        Op::Eq => vec![h.clone(), h.times(-1.0)],
        Op::Ne => Vec::new(),
    }
}

/// 文字 `j` を消す。増えすぎたら None
fn eliminate(list: &[Half], j: usize) -> Option<Vec<Half>> {
    let mut out: Vec<Half> = list.iter().filter(|h| h.c[j] == 0.0).cloned().collect();
    for up in list.iter().filter(|h| h.c[j] > 0.0) {
        for down in list.iter().filter(|h| h.c[j] < 0.0) {
            let mut h = up.clone().times(-down.c[j]).plus(&down.clone().times(up.c[j]));
            h.c[j] = 0.0;
            if h.c.iter().chain([&h.k]).any(|v| v.abs() > LARGE) {
                return None;
            }
            if !out.contains(&h) {
                out.push(h);
            }
            if out.len() > MOST {
                return None;
            }
        }
    }
    Some(out)
}

/// 文字ごとの端
pub(crate) enum Bounds {
    /// どんな値でも成り立たない
    Empty,
    /// 下の端と上の端（決まらない側は ±∞）
    Box(Vec<(f64, f64)>),
}

/// 数だけの不等式を満たす**整数**の端（端の上の点は入れる。広めになることはあっても、狭くはならない）
pub(crate) fn bounds(list: &[Half], n: usize) -> Bounds {
    let list: Vec<Half> = list.iter().filter(|h| h.rest.is_empty()).cloned().collect();
    let mut out = vec![(f64::NEG_INFINITY, f64::INFINITY); n];
    let slack = |v: f64| 1e-9 * (1.0 + v.abs());
    for (i, b) in out.iter_mut().enumerate() {
        let mut now = list.clone();
        for j in (0..n).filter(|j| *j != i) {
            match eliminate(&now, j) {
                Some(v) => now = v,
                None => {
                    // 消しきれないときは、文字 1 つの不等式だけを使う
                    now = list.iter().filter(|h| (0..n).all(|j| j == i || h.c[j] == 0.0)).cloned().collect();
                    break;
                }
            }
        }
        for h in &now {
            if h.free() {
                if h.k > slack(h.k) {
                    return Bounds::Empty;
                }
                continue;
            }
            let end = -h.k / h.c[i];
            if h.c[i] > 0.0 {
                b.1 = b.1.min((end + slack(end)).floor());
            } else {
                b.0 = b.0.max((end - slack(end)).ceil());
            }
        }
        if b.0 > b.1 {
            return Bounds::Empty;
        }
    }
    Bounds::Box(out)
}

/// 整数の係数の不等式だけで決まる集合の、整数の点の個数。無限個・係数が整数でない・組が多すぎるなら None
pub(crate) fn count(list: &[Half], n: usize) -> Option<f64> {
    if n == 0 || !list.iter().all(|h| h.whole() && h.rest.is_empty()) {
        return None;
    }
    // stages[i] は、i 番目より後の文字を消した不等式のうち、i 番目の文字の入るもの
    let mut stages = vec![Vec::new(); n];
    let mut now = list.to_vec();
    for i in (0..n).rev() {
        stages[i] = now.iter().filter(|h| h.c[i] != 0.0).cloned().collect();
        now = eliminate(&now, i)?;
    }
    if now.iter().any(|h| h.k > 0.0 || h.strict && h.k == 0.0) {
        return Some(0.0);
    }
    let mut steps = 0;
    walk(&stages, 0, &mut vec![0i128; n], &mut steps)
}

/// i 番目の文字の、外の文字の値を入れた範囲の整数を動かして数える
fn walk(stages: &[Vec<Half>], i: usize, at: &mut Vec<i128>, steps: &mut u64) -> Option<f64> {
    let (mut lo, mut hi) = (None::<i128>, None::<i128>);
    for h in &stages[i] {
        // c·v ≤ m（狭義なら c·v ≤ m − 1）
        let used: i128 = (0..i).map(|j| h.c[j] as i128 * at[j]).sum();
        let m = -(h.k as i128) - used - i128::from(h.strict);
        let c = h.c[i] as i128;
        if c > 0 {
            let v = m.div_euclid(c);
            hi = Some(hi.map_or(v, |b| b.min(v)));
        } else {
            let v = -m.div_euclid(-c);
            lo = Some(lo.map_or(v, |b| b.max(v)));
        }
    }
    let (lo, hi) = (lo?, hi?);
    if hi < lo {
        return Some(0.0);
    }
    if i + 1 == stages.len() {
        return Some((hi - lo + 1) as f64);
    }
    let mut total = 0.0;
    for v in lo..=hi {
        *steps += 1;
        if *steps > STEPS {
            return None;
        }
        at[i] = v;
        total += walk(stages, i + 1, at, steps)?;
    }
    Some(total)
}

/// 文字 `vars` を外から順に動かすときの、それぞれの範囲の条件。どれかの側の端が決まらなければ None
pub(crate) fn nested(list: &[Half], vars: &[String]) -> Option<Vec<Formula>> {
    if !list.iter().all(Half::whole) {
        return None;
    }
    let n = vars.len();
    let mut out = vec![Formula::True; n];
    let mut now = list.to_vec();
    for i in (0..n).rev() {
        let (mut lower, mut upper) = (false, false);
        let mut conds = Vec::new();
        for h in now.iter().filter(|h| h.c[i] != 0.0) {
            // c·v ≤ −(ほかの項)
            let mut right = Expr::Num(-h.k);
            for (e, m) in &h.rest {
                right = sub(right, mul(Expr::Num(*m), e.clone()));
            }
            for j in (0..i).filter(|j| h.c[*j] != 0.0) {
                right = add(right, mul(Expr::Num(-h.c[j]), Expr::Var(vars[j].clone())));
            }
            let up = h.c[i] > 0.0;
            let end = if h.c[i].abs() == 1.0 { if up { right } else { crate::diff::neg(right) } } else { div(right, Expr::Num(h.c[i])) };
            let rel = match (up, h.strict) {
                (true, false) => Rel::Le,
                (true, true) => Rel::Lt,
                (false, false) => Rel::Ge,
                (false, true) => Rel::Gt,
            };
            (lower, upper) = (lower || !up, upper || up);
            conds.push(Formula::Chain(Chain { exprs: vec![Expr::Var(vars[i].clone()), end], rels: vec![rel], pos: vec![0; 2] }));
        }
        if !(lower && upper) {
            return None;
        }
        out[i] = Formula::And(conds);
        now = eliminate(&now, i)?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::Op;

    fn list(rows: &[(&str, Op)], vars: &[&str]) -> (Vec<Half>, Vec<String>) {
        let vars: Vec<String> = vars.iter().map(|v| v.to_string()).collect();
        let list = rows.iter().flat_map(|(e, op)| halves(&crate::parser::parse(e).unwrap(), *op, &vars, &|_| None)).collect();
        (list, vars)
    }

    fn counted(rows: &[(&str, Op)], vars: &[&str]) -> Option<f64> {
        count(&list(rows, vars).0, vars.len())
    }

    /// 個数は、書き並べて数えたもの
    #[test]
    fn counts_of_lattice_points() {
        // y = 0,…,4 で x は 0〜10, 7, 5, 2, 0 → 11 + 8 + 6 + 3 + 1
        assert_eq!(counted(&[("-x", Op::Le), ("-y", Op::Le), ("2*x+5*y-20", Op::Le)], &["x", "y"]), Some(29.0));
        // 狭義: 2x + 5y < 20 は、線の上の 3 点 (0,4)・(5,2)・(10,0) を除く
        assert_eq!(counted(&[("-x", Op::Le), ("-y", Op::Le), ("2*x+5*y-20", Op::Lt)], &["x", "y"]), Some(26.0));
        // x + y + z ≤ 20 は C(23, 3)
        assert_eq!(counted(&[("-x", Op::Le), ("-y", Op::Le), ("-z", Op::Le), ("x+y+z-20", Op::Le)], &["x", "y", "z"]), Some(1771.0));
        // 等式 2x + 5y = 20
        assert_eq!(counted(&[("-x", Op::Le), ("-y", Op::Le), ("2*x+5*y-20", Op::Eq)], &["x", "y"]), Some(3.0));
        // 空・片側だけ
        assert_eq!(counted(&[("1-x", Op::Le), ("x", Op::Le)], &["x"]), Some(0.0));
        assert_eq!(counted(&[("-x", Op::Le), ("2*x+5*y-20", Op::Le)], &["x", "y"]), None);
    }

    #[test]
    fn ends_of_each_letter() {
        let ends = |rows: &[(&str, Op)], vars: &[&str]| match bounds(&list(rows, vars).0, vars.len()) {
            Bounds::Empty => None,
            Bounds::Box(b) => Some(b),
        };
        assert_eq!(ends(&[("-x", Op::Le), ("-y", Op::Le), ("2*x+5*y-20", Op::Le)], &["x", "y"]), Some(vec![(0.0, 10.0), (0.0, 4.0)]));
        // 0 ≤ x、x + y ≤ 3、x − y ≤ 3 では、y は決まらない
        assert_eq!(ends(&[("-x", Op::Le), ("x+y-3", Op::Le), ("x-y-3", Op::Le)], &["x", "y"]).unwrap()[0], (0.0, 3.0));
        assert_eq!(ends(&[("x", Op::Le), ("2-x", Op::Le)], &["x"]), None);
    }
}
