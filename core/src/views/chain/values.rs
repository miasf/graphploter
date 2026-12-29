//! 式の中の値（文書 30 の DF11）: $\operatorname{stationary}(P)$ 定常分布・$\operatorname{absorb}(P)$ 吸い込まれる確率・$\operatorname{absorbtime}(P)$ 平均の歩数。
//!
//! - 行の和が全部 1 なら行の向き（$\pi P=\pi$。行列の左に書いた組は横の並びと読む）、そうでなく列の和が全部 1 なら列の向き（$P\pi=\pi$）
//! - 成分に座標・媒介変数・スライダーが入ってよい。いつも 0 の所だけを「移れない」と読み、答えは成分の式にする（スライダーを動かしても、式が
//!   変わらない）。スライダーの今の値がちょうど 0 で、その式では答えが出ない所（かたまりが変わる所）だけ、今の値で組み直す。
//!   数だけの行列は分数で計算する

use fieldnum::markov::{absorption, classes, stationary, Class};

use super::{Cell, Rat, Show, Table};
use crate::diff::{add, div, mul};
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::linalg::{rational_value, Matrix};
use crate::parser::{BinOp, Expr};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 決まっていない文字（座標など）に入れて試す点の数
const TRIALS: usize = 4;

/// 向きをそろえた行列（行 i の列 j が i から j への確率）と、列の向きだったか
struct Read {
    n: usize,
    p: Vec<Expr>,
    /// 今の値での、強くつながったかたまり
    parts: Vec<Class>,
    /// スライダーが 0 でないとしたときのかたまり（今の値と同じなら `None`）
    usual: Option<Vec<Class>>,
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
                    return Ok(Read { n, p, parts: t.classes(), usual: None, exact: t.exact });
                }
            }
            return Err(not_chain(what));
        }
    }
    // 文字には、決まった点を入れて見る（座標は 0 と 1 の間。成分が負になっても、和が 1 なら式としては使える）
    let fill = |k: usize, letters: &[&String]| -> Option<Matrix> {
        let put = |name: &str| letters.iter().position(|f| *f == name).map(|i| trial(k, i));
        let at: Option<Vec<f64>> = m.items.iter().map(|e| x.constant_value(&e.substitute(&put)).filter(|v| v.im == 0.0).map(|v| v.re)).collect();
        at.map(|a| Matrix::new(n, n, a))
    };
    let tables: Vec<Matrix> = (0..if free.is_empty() { 1 } else { TRIALS }).filter_map(|k| fill(k, &free)).collect();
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
    let p = if by_columns { m.transpose().items } else { m.items.clone() };
    let split = |tables: &[Matrix]| classes(n, &|i, j| tables.iter().any(|m| (if by_columns { m.at(j, i) } else { m.at(i, j) }).abs() > super::TINY));
    let parts = split(&tables);
    let all: Vec<&String> = names.iter().collect();
    let usual = split(&(0..TRIALS).filter_map(|k| fill(k, &all)).collect::<Vec<_>>());
    Ok(Read { n, p, usual: Some(usual).filter(|u| *u != parts), parts, exact: None })
}

/// k 回目の試しで、i 番目の文字に入れる数（0 と 1 の間）
fn trial(k: usize, i: usize) -> Expr {
    Expr::Num(0.05 + 0.9 * ((k * 5 + i * 3 + 1) as f64 * 0.7548776662).fract())
}

fn listed(items: Vec<Expr>) -> Expr {
    Mat { rows: items.len(), cols: 1, items }.into_expr()
}

fn not_chain(what: &str) -> String {
    format!("{what} は、成分が負でなく、行の和（か列の和）がどれも 1 の行列で使えます")
}

/// 有理数の式（分子か分母が f64 で書けないほど長ければ小数）
pub(super) fn fraction(r: &Rat) -> Expr {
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

    /// 出られないかたまり `c` の定常分布の式（全部の状態の並び）
    fn formula(&self, c: &Class) -> Vec<Expr> {
        let mut items = vec![Expr::Num(0.0); self.n];
        for (&i, e) in c.states.iter().zip(stationary(self.n, &self.symbols(), &c.states)) {
            items[i] = e.0;
        }
        items
    }

    fn still(&self, x: &Expander) -> Result<Expr, String> {
        // スライダーが 0 でないときの式が、今の値でも有限の数になるなら、それが答え（消す状態のどれからも残りへ行けるので、かたまりは 1 つ）
        if let Some([one]) = self.usual.as_ref().map(|u| u.iter().filter(|c| c.closed).collect::<Vec<_>>()).as_deref() {
            let items = self.formula(one);
            let mut free = Vec::new();
            items.iter().for_each(|e| e.collect_vars(&mut free));
            free.retain(|n| !x.params.contains_key(n));
            let put = |name: &str| free.iter().position(|f| f == name).map(|i| trial(0, i));
            if items.iter().all(|e| x.constant_value(&e.substitute(&put)).is_some()) {
                return Ok(listed(items));
            }
        }
        let closed = self.closed();
        let [one] = closed.as_slice() else {
            let list = closed.iter().map(|c| format!("{{{}}}", c.states.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("・");
            return Err(format!("定常分布が 1 つに決まりません（出られないかたまりが {} つ: {list}）。行列の行の ⚙「推移の図」に、かたまりごとの定常分布が出ます", closed.len()));
        };
        let Some(q) = &self.exact else { return Ok(listed(self.formula(one))) };
        let mut items = vec![Expr::Num(0.0); self.n];
        for (&i, v) in one.states.iter().zip(stationary(self.n, q, &one.states)) {
            items[i] = fraction(&v);
        }
        Ok(listed(items))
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
    read(x, args, "定常分布 stationary")?.still(x).map(Val::S)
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

/// 命令だけの行 `stationary(P)`・`absorb(P)`: 値を種類の文に（数の組が 3 つまでなら、今までの道が点として描く）
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if !["{stationary}", "{absorb}", "{absorbtime}"].iter().any(|w| row.source.starts_with(w)) {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let what = match &e {
        Expr::Op { op, .. } if op == "stationary" => "定常分布 π",
        Expr::Op { op, .. } if op == "absorb" => "吸い込まれる確率",
        Expr::Op { op, .. } if op == "absorbtime" => "吸い込まれるまでの平均の歩数",
        _ => return Ok(Shaped::No),
    };
    let Some((rows, cols, items)) = crate::expand::matrix_value(&e, row.params)? else { return Ok(Shaped::No) };
    crate::expand::note_names(&items);
    let Some(m) = Matrix::from_items(rows, cols, &items, row.params) else { return Ok(Shaped::No) };
    let all: Vec<Cell> = match m.rationals() {
        Some(q) => super::cells(&q),
        None => (0..rows * cols).map(|k| m.at(k / cols, k % cols).cell()).collect(),
    };
    if cols == 1 {
        let kind = format!("{what} = {}", super::tuple(&all));
        if rows <= 3 {
            crate::expand::add_note(&kind);
            return Ok(Shaped::No);
        }
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let mut out = Scene::new(format!("{what}（{rows} 状態、入ると出られないかたまり {cols} つ）"));
    for (i, line) in all.chunks(cols).enumerate() {
        out.note(format!("{} から: {}", i + 1, super::tuple(line)));
    }
    Ok(Shaped::Scene(out))
}

/// 厳密値の道（`exact/convert.rs`）に渡す式。自分の命令でなければ None
pub(crate) fn exact_form(defs: &crate::expand::Defs, params: &crate::eval::Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    let f = match op {
        "stationary" => still,
        "absorb" => absorb,
        "absorbtime" => absorb_time,
        "forward" => super::hidden::forward,
        "posterior" => super::hidden::posterior,
        "viterbi" => super::hidden::viterbi,
        _ => return None,
    };
    let mut x = Expander::new(defs, params);
    Some(f(&mut x, args).and_then(|v| match v {
        Val::S(e) => Ok(e),
        Val::Fn { .. } => Err("内部エラー: 推移の値の形".into()),
    }))
}
