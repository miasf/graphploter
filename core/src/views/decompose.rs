//! 内積・直交化・分解（文書 37 の LN6）。計算の芯は `fieldnum::decompose`。
//!
//! | 書いたもの | 答え |
//! |---|---|
//! | `gramschmidt(u,v,…)`・`gramschmidt(A)`・`orthogonalize(…)` | 列が正規直交（直交）な行列。`gramschmidt_H(…)` は内積 $H(x,y)$（関数か行列）で |
//! | `gramschmidt_H(1,x,x²)`（$H(f,g)=\int fg$） | 関数の並び |
//! | `(Q,R)=qr(A)`・`(U,Σ,V)=svd(A)`・`(Q,S)=polar(A)`・`chol(A)` | 分解した行列。`qr_Q(A)` で 1 つだけ |
//! | `proj_V(u)`・`lstsq(A,b)`・`lowrank(A,k)`・`inertia(A)` | 影・最小二乗解・低い階数の近似・正負 0 の数 |
//!
//! - [`values`]: 引数の読み方と、数の種類ごとの計算（厳密値の道 [`exact`] も同じ手順）
//! - [`notation`]: `(Q,R)=…` を名前ごとの定義に・関数の並びを内積の表に書き直す
//! - [`figure`]: 特異値分解・極分解の段の図、[`form`]: 二次形式の分類の行 `inertia(A)`、
//!   [`picture`]: 番号の式で作った大きな表の近似の行 `lowrank(c,k,m,n)`

mod figure;
mod form;
pub(crate) mod notation;
mod picture;
pub(crate) mod values;

use super::{Claim, Known, Row, Shaped, Use};
use crate::expand::{Expander, Val};
use crate::exact::convert::Converter;
use crate::exact::term::Term;
use crate::exact::Stop;
use crate::parser::Expr;
use values::{Grid, Op, Read, Reader, Task};

/// `(Q,R)=qr(A)`: 名前ごとの定義の行として読ませる
///
/// `P=gramschmidt_H(1,x,x²)`（書き直した後）: 名前だけなら並び、`P_3` は 3 つ目の関数、`P_3(2)` はその値
pub fn claim(line: &str, _: &Known) -> Option<Claim> {
    if line.contains(values::FUNCTIONS) {
        let (name, right) = notation::listed(line)?;
        let mut c = Claim::new("直交化した関数の並び", line, &[&name]);
        c.value = Some(member);
        c.indexed = true;
        c.data = Some(std::rc::Rc::new(right));
        return Some(c);
    }
    let p = notation::parts(line)?;
    let names: Vec<&str> = p.names.iter().map(String::as_str).collect();
    let mut c = Claim::new("分解", line, &names);
    c.instead = Some(p.lines());
    Some(c)
}

/// 直交化した関数の並びの、名前の値
fn member(x: &mut Expander, c: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let Some(right) = c.data.as_ref().and_then(|d| d.downcast_ref::<String>()) else { return Ok(None) };
    let e = crate::parser::parse_with(right, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { args, .. } = &e else { return Ok(None) };
    let list = x.scalar(&e)?;
    let (Expr::List(items, _), Some(index)) = (&list, of.index) else { return Ok(Some(Val::S(list))) };
    let k = crate::expand::numbers(std::slice::from_ref(index), x.params).map_or(f64::NAN, |v| v[0]);
    if !(k >= 1.0 && k.fract() == 0.0 && k <= items.len() as f64) {
        return Err(format!("{0}_k の番号は 1 から {1} までです（直交化した関数は {1} 個）", c.name(), items.len()));
    }
    let f = items[k as usize - 1].clone();
    Ok(Some(Val::S(match (of.args, args.get(2)) {
        ([a], Some(Expr::Var(letter))) => {
            let a = x.scalar(a)?;
            f.substitute(&|n| (n == letter).then(|| a.clone()))
        }
        _ => f,
    })))
}

/// 分解の行（`(Q,R)=qr(A)`・`svd(A)`）: 分けた行列を説明に出し、図を描く
pub fn row(row: &Row) -> Result<Shaped, String> {
    let source = row.source.trim();
    if source.starts_with("{inertia}") {
        return form::row(row);
    }
    if picture::mine(row) {
        return picture::row(row);
    }
    if let Some((name, right)) = notation::listed(source) {
        crate::expand::mark_def_line(&name, None);
        return Ok(Shaped::Rewrite(format!("y={right}")));
    }
    if !notation::splits(source) {
        return Ok(Shaped::No);
    }
    let (op, call, names) = match notation::parts(source) {
        Some(p) => (p.op, p.call, p.names),
        None => {
            let Some(head) = super::head(source) else { return Ok(Shaped::No) };
            let Some(op) = Op::of(&head.name).filter(|o| !o.parts().is_empty()) else { return Ok(Shaped::No) };
            (op, source.to_string(), Vec::new())
        }
    };
    let names_known = crate::expand::names();
    let e = crate::parser::parse_with(&call, &names_known).map_err(|e| e.to_string())?;
    let Expr::Op { args, .. } = &e else { return Ok(Shaped::No) };
    if values::indexed(args) {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let mut x = crate::expand::Expander::new(&defs, row.params);
    let (task, _) = values::read(&mut x, op, args)?;
    let grids = values::solve(&mut x, &task)?;
    let scene = figure::row(row, op, &names, &task, &grids)?;
    if let Some(n) = names.first() {
        crate::expand::mark_def_line(n, Some(scene.kind.clone()));
    }
    Ok(Shaped::Scene(scene))
}

// ---------------------------------------------------------------------------
// 厳密値の道
// ---------------------------------------------------------------------------

struct Exactly<'a, 'b>(&'a mut Converter<'b>);

fn stopped(s: Stop) -> String {
    match s {
        Stop::NotFound(s) | Stop::NotExist(s) => s,
        Stop::TimeUp => "時間切れ".into(),
    }
}

impl Reader for Exactly<'_, '_> {
    type S = Term;

    fn read(&mut self, e: &Expr) -> Result<Read<Term>, String> {
        fn of(t: Term) -> Read<Term> {
            match t {
                Term::Matrix(rows, cols, a) => Read::Grid(Grid { rows, cols, a }),
                Term::Tuple(a) if a.iter().any(|t| matches!(t, Term::Tuple(_))) => Read::List(a.into_iter().map(of).collect()),
                Term::Tuple(a) => Read::Grid(Grid { rows: a.len(), cols: 1, a }),
                Term::List(a) => Read::List(a.into_iter().map(of).collect()),
                t => Read::Scalar(t),
            }
        }
        self.0.term(e).map(of).map_err(stopped)
    }

    fn pair(&mut self, h: &str, x: Vec<Term>, y: Vec<Term>) -> Result<Term, String> {
        // 数の並びを、式にして渡す
        let v = |a: Vec<Term>| -> Result<Expr, String> {
            let mut a = a.iter().map(|t| crate::parser::parse(&crate::exact::latex::to_engine(t)).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
            Ok(if a.len() == 1 { a.remove(0) } else { Expr::Tuple(a) })
        };
        let e = Expr::Apply { name: h.into(), primes: 0, args: vec![v(x)?, v(y)?] };
        // xᵀGy の転置などは展開の段が読むので、開いた式で（丸めた数が混じれば、使わない）
        let (_, params) = self.0.context();
        let opened = crate::expand::isolated(|| crate::expand::expand(&e, params)).ok().filter(values::written);
        self.0.term(opened.as_ref().unwrap_or(&e)).map_err(stopped)
    }

    fn number(v: i64) -> Term {
        Term::int(v)
    }

    fn whole(&mut self, v: &Term) -> Option<usize> {
        v.as_rat().and_then(crate::exact::num::as_int).and_then(|n| usize::try_from(n).ok())
    }
}

fn same(_: &mut Exactly, got: &Term, g: &[Term], p: &[i64], q: &[i64]) -> Option<bool> {
    let n = p.len();
    let want = crate::exact::term::add((0..n * n).map(|k| crate::exact::term::mul(vec![Term::int(p[k / n] * q[k % n]), g[k].clone()])).collect());
    crate::exact::ball::is_zero(&crate::exact::term::sub(got.clone(), want), &mut Vec::new())
}

/// 点の成分で決めた内積の表
pub(crate) fn exact_table(c: &mut Converter, args: &[Expr]) -> Result<Term, Stop> {
    let g = values::listed_table(&mut Exactly(c), args, &same).map_err(Stop::NotFound)?;
    Ok(crate::exact::matrix::EMat { rows: g.rows, cols: g.cols, a: g.a }.into_term())
}

/// 式が（定義をたどって）スライダー `name` を使うか
fn depends(e: &Expr, name: &str, defs: &crate::expand::Defs, depth: usize) -> bool {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    used.iter().any(|v| {
        v == name
            || depth < 12
                && match defs.get(v) {
                    Some(crate::expand::Def::Value(e)) => depends(e, name, defs, depth + 1),
                    _ => false,
                }
    })
}

/// 行列の式がちょうど 0 か（根号の式で確かめる。決められなければ None）。`Q^T Q = I` のように、小数では「ほとんど 0」としか言えない等式に
pub(crate) fn vanishes(e: &Expr, params: &crate::eval::Params) -> Option<bool> {
    let defs = crate::expand::current_defs();
    let opened = super::matrix_rows::opened(e, params);
    // 動かしている途中のスライダーの長い小数では、根号の中の約分に時間がかかるので、確かめない
    let long = |v: f64| format!("{}", v.abs()).bytes().filter(u8::is_ascii_digit).skip_while(|b| *b == b'0').count() > 3;
    if params.iter().any(|(n, v)| long(v.re) && depends(e, n, &defs, 0)) {
        return None;
    }
    let (t, _) = crate::exact::with_work_limit(300_000, || {
        let t = Converter::new(&defs, params).term(opened.as_ref().unwrap_or(e)).ok()?;
        let items = match t {
            Term::Matrix(_, _, a) | Term::Tuple(a) => a,
            t => vec![t],
        };
        let mut zero = true;
        for t in &items {
            zero &= t.is_number().then(|| crate::exact::ball::is_zero(t, &mut Vec::new()))??;
        }
        (!crate::exact::exhausted()).then_some(zero)
    });
    t
}

/// 厳密値の道の、分解の命令の値（[`crate::exact::convert`] の `view_form` から）
pub(crate) fn exact(c: &mut Converter, op: Op, args: &[Expr]) -> Result<Term, Stop> {
    let (task, _) = values::task(&mut Exactly(c), op, args, &same).map_err(Stop::NotFound)?;
    if task.functions {
        return Err(Stop::NotFound(values::NO_FORM.into()));
    }
    let all = checked(&task)?;
    let g = values::pick(op, task.part, all).map_err(Stop::NotFound)?;
    Ok(crate::exact::matrix::EMat { rows: g.rows, cols: g.cols, a: g.a }.into_term())
}

/// 根号の式で計算する（実数と、直交化だけの分解なら複素数も）
fn checked(task: &Task<Term>) -> Result<Vec<Grid<Term>>, Stop> {
    let real = |t: &Term| t.as_rat().is_some() || t.is_number() && crate::exact::ball::value(t, 64).is_ok_and(|b| b.is_real());
    let all = task.a.a.iter().chain(task.form.iter().flat_map(|g| &g.a)).chain(task.b.iter().flatten());
    // 直交化だけで決まる分解は、複素数の成分でも同じ手順（文書 37 の LN9）。特異値・平方根の要るものは実数だけ
    let plain = matches!(task.op, Op::GramSchmidt | Op::Orthogonalize | Op::Qr | Op::Project) && task.a.a.iter().all(Term::is_number);
    if !plain && !all.into_iter().all(real) {
        return Err(Stop::NotFound("分解は、成分が実数の数の行列だけ厳密に計算します".into()));
    }
    values::run_exact(task)
}

/// `(Q,R)=qr(A)`・`qr(A)` の行の厳密な答え
pub(crate) fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<crate::exact::Report> {
    use crate::exact::{latex, Outcome, Report};
    if !notation::splits(source) {
        return None;
    }
    let (op, call, names) = match notation::parts(source) {
        Some(p) => (p.op, p.call, p.names),
        None => (Op::of(&super::head(source.trim())?.name).filter(|o| !o.parts().is_empty())?, source.to_string(), Vec::new()),
    };
    let defs = crate::expand::current_defs();
    let e = crate::parser::parse_with(&call, &defs.names()).ok()?;
    let Expr::Op { args, .. } = &e else { return None };
    if values::indexed(args) {
        return None;
    }
    let (r, used) = crate::exact::with_work_limit(work, || {
        let mut c = Converter::new(&defs, params);
        let (task, _) = values::task(&mut Exactly(&mut c), op, args, &|_, _, _, _, _| None).map_err(Stop::NotFound)?;
        Ok((checked(&task)?, c.decimal))
    });
    let (outcome, text, decimal) = match r {
        Ok((grids, decimal)) => {
            let st = latex::Style { decimal, input: false };
            let one = |(k, g): (usize, &Grid<Term>)| {
                let name = names.get(k).map_or(op.parts()[k][0], String::as_str);
                let name = match name {
                    "Sigma" => "\\Sigma".to_string(),
                    n => n.to_string(),
                };
                let t = crate::exact::matrix::EMat { rows: g.rows, cols: g.cols, a: g.a.clone() }.into_term();
                format!("{name}={}", latex::to_latex(&t, &st))
            };
            let text = grids.iter().enumerate().map(one).collect::<Vec<_>>().join(",\\ ");
            let all = grids.into_iter().map(|g| Term::Matrix(g.rows, g.cols, g.a)).collect();
            (Outcome::Found(Term::List(all)), text, decimal)
        }
        Err(Stop::NotFound(s) | Stop::NotExist(s)) => (Outcome::NotFound(s), String::new(), false),
        Err(Stop::TimeUp) => (Outcome::NotFound("時間切れ".into()), String::new(), false),
    };
    Some(Report { latex: text, decimal, work: used, equation: true, ..Report::new(outcome) })
}
