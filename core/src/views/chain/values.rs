//! 式の中の値（文書 30 の DF11）: $\operatorname{stationary}(P)$ 定常分布・$\operatorname{absorb}(P)$ 吸い込まれる確率・$\operatorname{absorbtime}(P)$ 平均の歩数。
//!
//! - 行の和が全部 1 なら行の向き（定常分布は横の並びで、$\pi P=\pi$）、そうでなく列の和が全部 1 なら列の向き（縦の並びで、$P\pi=\pi$）
//! - 成分に座標・媒介変数・スライダーが入ってよい。0 と書いてある所（スライダーは今の値も見る）だけを「移れない」と読み、答えは成分の式にする。
//!   数だけの行列は分数で計算する

use fieldnum::markov::{absorption, classes, stationary, Class};

use super::{Rat, Table};
use crate::diff::{add, div, mul};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::linalg::{rational_value, Matrix};
use crate::parser::{BinOp, Expr};

/// 決まっていない文字（座標など）に入れて試す点の数
const TRIALS: usize = 4;

/// 向きをそろえた行列（行 i の列 j が i から j への確率）と、列の向きだったか
struct Read {
    n: usize,
    p: Vec<Expr>,
    by_columns: bool,
    parts: Vec<Class>,
    /// 数だけの行列の、有理数の成分
    exact: Option<Vec<Rat>>,
}

fn read(x: &mut Expander, args: &[Expr], what: &str) -> Result<Read, String> {
    let [arg] = args else { return Err(format!("{what} の引数は、行列 1 つにしてください")) };
    let v = x.scalar(arg)?;
    let m = Mat::of(&v).ok_or_else(|| format!("{what} には、確率の行列を書いてください"))?;
    let n = m.rows;
    if n != m.cols {
        return Err(format!("{what} は、正方行列で使えます（{}です）", m.describe()));
    }
    let mut names = Vec::new();
    m.items.iter().for_each(|e| e.collect_vars(&mut names));
    names.sort();
    names.dedup();
    let free: Vec<&String> = names.iter().filter(|n| !x.params.contains_key(*n)).collect();
    if names.is_empty() {
        if let Some(q) = m.items.iter().map(|e| rational_value(e, x.params)).collect::<Option<Vec<Rat>>>() {
            let whole = Matrix::from_rationals(n, n, q);
            for by_columns in [false, true] {
                let t = Table::new(&whole, by_columns);
                if t.faults().is_empty() {
                    let p = if by_columns { m.transpose().items } else { m.items.clone() };
                    return Ok(Read { n, p, by_columns, parts: t.classes(), exact: t.exact });
                }
            }
            return Err(not_chain(what));
        }
    }
    // 文字には、決まった点を入れて見る（座標は 0 と 1 の間。成分が負になっても、和が 1 なら式としては使える）
    let mut tables = Vec::new();
    for k in 0..if free.is_empty() { 1 } else { TRIALS } {
        let put = |name: &str| free.iter().position(|f| *f == name).map(|i| Expr::Num(0.05 + 0.9 * ((k * 5 + i * 3 + 1) as f64 * 0.7548776662).fract()));
        let at: Option<Vec<f64>> = m.items.iter().map(|e| x.constant_value(&e.substitute(&put)).filter(|v| v.im == 0.0).map(|v| v.re)).collect();
        tables.extend(at.map(|a| Matrix::new(n, n, a)));
    }
    if tables.is_empty() {
        return Err(format!("{what} の行列の成分に、値の決まらない文字があります"));
    }
    let sums = |by: bool| {
        tables.iter().all(|m| (0..n).all(|i| ((0..n).map(|j| if by { m.at(j, i) } else { m.at(i, j) }).sum::<f64>() - 1.0).abs() < super::NEAR))
    };
    let by_columns = if sums(false) { false } else if sums(true) { true } else { return Err(not_chain(what)) };
    // 数とスライダーだけなら、負の成分も見る
    if free.is_empty() && (0..n * n).any(|k| tables[0].at(k / n, k % n) < -super::TINY) {
        return Err(not_chain(what));
    }
    let p = if by_columns { m.transpose().items } else { m.items };
    let some = |i: usize, j: usize| tables.iter().any(|m| (if by_columns { m.at(j, i) } else { m.at(i, j) }).abs() > super::TINY);
    let parts = classes(n, &some);
    // 0 になっている成分は、式からも外す
    let p = p.into_iter().enumerate().map(|(k, e)| if some(k / n, k % n) { e } else { Expr::Num(0.0) }).collect();
    Ok(Read { n, p, by_columns, parts, exact: None })
}

fn not_chain(what: &str) -> String {
    format!("{what} は、成分が負でなく、行の和（か列の和）がどれも 1 の行列で使えます")
}

/// 有理数の式（分子か分母が f64 で書けないほど長ければ小数）
fn fraction(r: &Rat) -> Expr {
    let part = |b: String| b.parse::<f64>().ok().filter(|v| v.abs() < 9e15);
    match (part(r.0.numerator().to_string()), part(r.0.denominator().to_string())) {
        (Some(n), Some(d)) if d == 1.0 => Expr::Num(n),
        (Some(n), Some(d)) => Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(d))),
        _ => Expr::Num(r.f()),
    }
}

/// 成分が式の数（[`fieldnum::markov`] の計算に、式のまま入れる）
#[derive(Clone, PartialEq)]
struct Sym(Expr);

impl fieldnum::markov::Number for Sym {
    fn zero() -> Sym {
        Sym(Expr::Num(0.0))
    }
    fn one() -> Sym {
        Sym(Expr::Num(1.0))
    }
    fn add(&self, o: &Sym) -> Sym {
        Sym(add(self.0.clone(), o.0.clone()))
    }
    fn mul(&self, o: &Sym) -> Sym {
        Sym(mul(self.0.clone(), o.0.clone()))
    }
    fn div(&self, o: &Sym) -> Sym {
        Sym(div(self.0.clone(), o.0.clone()))
    }
}

impl Read {
    fn symbols(&self) -> Vec<Sym> {
        self.p.iter().cloned().map(Sym).collect()
    }

    fn closed(&self) -> Vec<&Class> {
        self.parts.iter().filter(|c| c.closed).collect()
    }

    fn still(&self) -> Result<Expr, String> {
        let closed = self.closed();
        let [one] = closed.as_slice() else {
            let list = closed.iter().map(|c| format!("{{{}}}", c.states.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("・");
            return Err(format!("定常分布が 1 つに決まりません（出られないかたまりが {} つ: {list}）。行列の行の ⚙「推移の図」に、かたまりごとの定常分布が出ます", closed.len()));
        };
        let found: Vec<Expr> = match &self.exact {
            Some(q) => stationary(self.n, q, &one.states).iter().map(fraction).collect(),
            None => stationary(self.n, &self.symbols(), &one.states).into_iter().map(|s| s.0).collect(),
        };
        let mut items = vec![Expr::Num(0.0); self.n];
        for (&i, e) in one.states.iter().zip(found) {
            items[i] = e;
        }
        let (rows, cols) = if self.by_columns { (self.n, 1) } else { (1, self.n) };
        Ok(Mat { rows, cols, items }.into_expr())
    }

    /// 状態 × 出られないかたまりの確率と、平均の歩数
    fn sink(&self) -> (Vec<Expr>, Vec<Expr>) {
        match &self.exact {
            Some(q) => {
                let a = absorption(self.n, q, &self.parts);
                (a.into.iter().flatten().map(fraction).collect(), a.steps.iter().map(fraction).collect())
            }
            None => {
                let a = absorption(self.n, &self.symbols(), &self.parts);
                (a.into.into_iter().flatten().map(|s| s.0).collect(), a.steps.into_iter().map(|s| s.0).collect())
            }
        }
    }
}

pub(crate) fn still(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    read(x, args, "定常分布 stationary")?.still().map(Val::S)
}

/// 行が状態、列が出られないかたまり（いちばん小さい番号の順）。かたまりが 1 つなら、縦の並び
pub(crate) fn absorb(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = read(x, args, "吸い込まれる確率 absorb")?;
    Ok(Val::S(Mat { rows: m.n, cols: m.closed().len(), items: m.sink().0 }.into_expr()))
}

pub(crate) fn absorb_time(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = read(x, args, "吸い込まれるまでの平均の歩数 absorbtime")?;
    Ok(Val::S(Mat { rows: m.n, cols: 1, items: m.sink().1 }.into_expr()))
}

/// 厳密値の道（`exact/convert.rs`）に渡す式。自分の命令でなければ None
pub(crate) fn exact_form(defs: &crate::expand::Defs, params: &crate::eval::Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    let f = match op {
        "stationary" => still,
        "absorb" => absorb,
        "absorbtime" => absorb_time,
        _ => return None,
    };
    let mut x = Expander::new(defs, params);
    Some(f(&mut x, args).and_then(|v| match v {
        Val::S(e) => Ok(e),
        Val::Fn { .. } => Err("内部エラー: 推移の値の形".into()),
    }))
}
