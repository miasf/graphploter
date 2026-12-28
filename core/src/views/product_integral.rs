//! 積の積分 $\prod_a^b(I+A(s)\,ds)$（文書 41 の CG6）: 区間を細かく分けて、小さな変化 $I+A(s_k)\,\Delta s$ を**順に左から**掛けた積の極限。
//!
//! | 書き方 | 計算エンジンの文（`latex.ts` の `productIntegral.ts` が作る） |
//! |---|---|
//! | $\prod_a^b(I+A(s)\,ds)$・$\prod_{s=a}^b$・$\prod_a^be^{A(s)\,ds}$ | `@prodint(s,a,b)(中身)`。$ds$ は文字 [`STEP`] |
//! | $\operatorname{P}\exp\int_a^bA(s)\,ds$・$\mathcal T\exp(-i\int H\,ds)$ | `@pexp(s,a,b)(A(s))` |
//!
//! - 後の時刻が左。微分方程式 $Y'=A(s)Y$、$Y(a)=I$ の $Y(b)$ と同じ
//! - 値は、方程式を数値で解いたもの（[`solve`]）。端が文字・無限なら、式で書ける形（[`closed`]）
//! - 定義の行 $\lim_{n\to\infty}\prod_{k=1}^n(I+A(s_k)\Delta s)$ は、方程式を使わずに、有限個の積から求める（[`refined`]）。普通の $\prod_{k=1}^n$ は
//!   番号の小さい方が左なので、後の時刻を左にするには番号を逆に書く
//! - 行の図と文は [`draw`]、等式の行は [`super::matrix_claims`]

pub(crate) mod closed;
mod draw;
mod solve;

use crate::eval::Params;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
pub(crate) use draw::row;
pub(crate) use solve::Field;
use solve::C;

/// $\prod_a^b(\dots ds\dots)$
pub(crate) const PRODUCT: &str = "prodint";
/// 順序のある指数関数 $\operatorname{P}\exp\int_a^bA\,ds$
pub(crate) const ORDERED: &str = "pexp";
/// 中身の $ds$ の文字
pub(crate) const STEP: &str = "dstep";

/// 端が文字のままの誤りの文（関数 $Y(t)=\prod_0^t(I+A\,ds)$ は、引数に数を入れてから計算する）
pub(crate) const END_NEEDS_NUMBER: &str = "A(s) どうしが交換しない積の積分は、端が文字のままでは式で書けません。端の文字をスライダーにすると、数値で計算できます";
const NEEDS_ENDS: &str = "積の積分には、下と上の端を書いてください（∏_0^1 (I + A(s) ds)）";
const NEEDS_SQUARE: &str = "積の積分の A(s) は、数か正方行列にしてください";
const NEEDS_FORM: &str = "積の積分の中身は、I + A(s) ds の形（ds が 0 なら単位行列か 1 になる、ds の 1 次式か e の A(s) ds 乗）で書いてください";

pub(crate) fn is_name(op: &str) -> bool {
    op == PRODUCT || op == ORDERED
}

/// 行の文にあるか（ほかの行は、読まずに帰る）
pub(crate) fn mentioned(source: &str) -> bool {
    source.contains("@prodint") || source.contains("@pexp")
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $ds$ の 1 次式（$ds^2$ からは、極限で消える）: ($ds$ の無い所, $ds$ の係数)。積の順は変えない
fn linear(e: &Expr) -> Option<(Option<Expr>, Option<Expr>)> {
    if !e.uses_var(STEP) {
        return Some((Some(e.clone()), None));
    }
    let sum = |op: BinOp, a: Option<Expr>, b: Option<Expr>| match (a, b) {
        (Some(a), Some(b)) => Some(bin(op, a, b)),
        (None, Some(b)) if op == BinOp::Sub => Some(Expr::Neg(Box::new(b))),
        (a, b) => a.or(b),
    };
    let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
    let times = |a: &Option<Expr>, b: &Option<Expr>| match (a, b) {
        (Some(a), Some(b)) => Some(if one(a) { b.clone() } else if one(b) { a.clone() } else { bin(BinOp::Mul, a.clone(), b.clone()) }),
        _ => None,
    };
    let power = |x: &Expr| -> Option<(Option<Expr>, Option<Expr>)> {
        // e^{A ds} = I + A ds + …
        let (rest, slope) = linear(x)?;
        rest.is_none().then_some((Some(Expr::Num(1.0)), slope))
    };
    match e {
        Expr::Var(_) => Some((None, Some(Expr::Num(1.0)))),
        Expr::Neg(a) => {
            let (p, q) = linear(a)?;
            let minus = |e: Option<Expr>| e.map(|e| Expr::Neg(Box::new(e)));
            Some((minus(p), minus(q)))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (linear(a)?, linear(b)?);
            Some((sum(*op, p, r), sum(*op, q, s)))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (linear(a)?, linear(b)?);
            Some((times(&p, &r), sum(BinOp::Add, times(&p, &s), times(&q, &r))))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(STEP) => {
            let (p, q) = linear(a)?;
            let over = |e: Option<Expr>| e.map(|e| bin(BinOp::Div, e, (**b).clone()));
            Some((over(p), over(q)))
        }
        Expr::Bin(BinOp::Pow, a, x) if matches!(**a, Expr::Const(Constant::E)) => power(x),
        Expr::Call(Func::Exp, x) => power(x.first()?),
        _ => None,
    }
}

/// 中身から $A(s)$ の式を取り出す。$ds=0$ で単位行列（数なら 1）になることを確かめる
pub(crate) fn generator(op: &str, body: &Expr, params: &Params) -> Result<Expr, String> {
    if op == ORDERED {
        return Ok(body.clone());
    }
    let (Some(head), Some(a)) = linear(body).ok_or(NEEDS_FORM)? else { return Err(NEEDS_FORM.into()) };
    let unit = match &head {
        Expr::Num(v) => *v == 1.0,
        e if crate::expand::linalg::identity_multiple(e).is_some_and(|c| c == Expr::Num(1.0)) => true,
        // 書いた単位行列・名前の付いた単位行列
        e => match crate::expand::isolated(|| crate::expand::matrix_value(e, params)) {
            Ok(Some((r, c, items))) => r == c && crate::expand::numbers(&items, params).is_some_and(|v| v.iter().enumerate().all(|(k, x)| *x == f64::from(u8::from(k / r == k % r)))),
            _ => crate::expand::isolated(|| crate::expand::expand(e, params)).is_ok_and(|e| crate::expand::numbers(&[e], params) == Some(vec![1.0])),
        },
    };
    if unit { Ok(a) } else { Err(NEEDS_FORM.into()) }
}

/// 展開した $A(s)$（成分の式と、その中の文字の名前）
pub(crate) fn field_of(x: &mut Expander, op: &str, var: &str, body: &Expr) -> Result<(Mat, String), String> {
    let a = generator(op, body, x.params)?;
    let mut local = "prodvar".to_string();
    while a.uses_var(&local) {
        local.push('a');
    }
    let renamed = a.substitute(&|n| (n == var).then(|| Expr::Var(local.clone())));
    let v = crate::expand::units::settled(x.scalar(&renamed)?)?;
    let m = match &v {
        Expr::Tuple(_) => return Err(NEEDS_SQUARE.into()),
        v => Mat::of(v).unwrap_or(Mat { rows: 1, cols: 1, items: vec![v.clone()] }),
    };
    if m.rows != m.cols {
        return Err(NEEDS_SQUARE.into());
    }
    Ok((m, local))
}

fn number(z: C, size: f64) -> Expr {
    let clean = |v: f64| if v.abs() <= 1e-15 * size { 0.0 } else { v };
    let real = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
    match (clean(z.re), clean(z.im)) {
        (a, 0.0) => real(a),
        (a, b) => crate::diff::add(real(a), crate::diff::mul(real(b), Expr::Const(Constant::I))),
    }
}

fn matrix_of(n: usize, y: &[C]) -> Expr {
    let size = solve::largest(y).max(1.0);
    let items: Vec<Expr> = y.iter().map(|z| number(*z, size)).collect();
    if n == 1 { items[0].clone() } else { Mat { rows: n, cols: n, items }.into_expr() }
}

/// 両端が数なら、その値
fn ends(x: &mut Expander, args: &[Expr]) -> Result<(Expr, Expr, Option<(f64, f64)>), String> {
    let [lo, hi] = args else { return Err(NEEDS_ENDS.into()) };
    let (lo, hi) = (x.scalar(lo)?, x.scalar(hi)?);
    let real = |e: &Expr| x.constant_value(e).filter(|v| v.im == 0.0).map(|v| v.re);
    let both = real(&lo).zip(real(&hi));
    Ok((lo, hi, both))
}

/// 式の中の値（`views::SIGNS`）。引数は [変数, 下, 上, 中身]
fn value(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(var), ends_written @ .., body] = args else { return Err(NEEDS_ENDS.into()) };
    let (_, _, both) = ends(x, ends_written)?;
    if let Some((a, b)) = both {
        let (m, local) = field_of(x, op, var, body)?;
        crate::expand::mark_numeric();
        let field = Field::new(m.rows, m.items, &local, x.params)?;
        let y = field.along(&[a, b], x.params)?.pop().ok_or("内部エラー: 積の積分")?;
        return Ok(Val::S(matrix_of(field.n, &y.y)));
    }
    let m = closed::form(x, op, var, ends_written, body).map_err(|why| {
        let endless = ends_written.iter().any(|e| e.infinity_sign().is_some());
        if endless || why != closed::NO_FORM {
            format!("積の積分の値を式で出せません: {why}")
        } else {
            END_NEEDS_NUMBER.into()
        }
    })?;
    // 答えの式の文字（スライダーは使わない）は、そのまま
    let items = m.items.iter().map(|e| x.scalar(e)).collect::<Result<Vec<_>, _>>()?;
    Ok(Val::S(if m.rows == 1 { items[0].clone() } else { Mat { items, ..m }.into_expr() }))
}

pub(crate) fn product(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    value(x, PRODUCT, args)
}

pub(crate) fn ordered(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    value(x, ORDERED, args)
}

/// 細かくしていく分け方の数（16・32・…）
const LEVELS: usize = 9;

/// 定義の行 $\lim_{n\to\infty}\prod_{k=1}^{n}(I+A(s_k)\Delta s)$: $n=16,32,\dots$ の**有限個の行列の積**を順に作り、
/// $\frac1n$ の誤差を消していく。行列の値でない積・この形でない極限は None（今までの道）
pub(crate) fn refined(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
    let ([target], Expr::Binder { op, var: k, args: range, body: factor }) = (args, body) else { return None };
    let ([lo, hi], true) = (range.as_slice(), op == "prod" && target.infinity_sign() == Some(1)) else { return None };
    if !hi.uses_var(var) || !super::matrix_language::may_be_matrix(factor) && !factor.uses_var("I") {
        return None;
    }
    let (n, i) = ("prodcount".to_string(), "prodindex".to_string());
    let put = |e: &Expr| e.substitute(&|v| if v == var { Some(Expr::Var(n.clone())) } else if v == k { Some(Expr::Var(i.clone())) } else { None });
    let whole = crate::views::matrix_rows::opened(&put(factor), x.params).unwrap_or_else(|| put(factor));
    let made = crate::expand::isolated(|| x.scalar(&whole)).ok()?;
    let m = Mat::of(&crate::expand::units::settled(made).ok()?).filter(|m| m.rows == m.cols && m.rows > 1)?;
    Some(limit(x, &m, [&n, &i], &put(lo), &put(hi)))
}

fn limit(x: &mut Expander, m: &Mat, [n, i]: [&str; 2], lo: &Expr, hi: &Expr) -> Result<Expr, String> {
    use crate::eval::Program;
    let size = m.rows;
    let prog = m.items.iter().map(|e| Program::compile_with(e, &[n, i], x.params)).collect::<Result<Vec<_>, _>>()?;
    prog.iter().for_each(|p| crate::expand::note_params(p.used_params()));
    crate::expand::mark_numeric();
    let mut end = |e: &Expr, count: f64| -> Result<i64, String> {
        let v = x.scalar(&e.substitute(&|v| (v == n).then_some(Expr::Num(count))))?;
        x.constant_value(&v).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 1e9).map(|v| v.re as i64).ok_or_else(|| "Π の範囲が整数になりません".into())
    };
    // 誤差の 1/n・1/n²・… の項を、分け方を 2 倍にした値との差で消す（リチャードソンの補外）
    let mut last: Vec<Vec<C>> = Vec::new();
    let mut best: Option<(f64, Vec<C>)> = None;
    for level in 0..LEVELS {
        let count = (16u32 << level) as f64;
        let (a, b) = (end(lo, count)?, end(hi, count)?);
        if b - a > 200_000 {
            return Err("Π の項が多すぎます".into());
        }
        let ks: Vec<f64> = (a..=b).map(|k| k as f64).collect();
        let ns = vec![count; ks.len()];
        let mut columns = vec![vec![C::default(); ks.len()]; size * size];
        prog.iter().zip(&mut columns).for_each(|(p, out)| p.eval_batch(&[&ns, &ks], out));
        // 普通の Π と同じく、番号の小さい方が左
        let now = (0..ks.len()).fold(solve::identity(size), |y, j| solve::times(size, &y, &columns.iter().map(|c| c[j]).collect::<Vec<_>>()));
        if !solve::largest(&now).is_finite() {
            return Err("積が大きくなりすぎるか、値の決まらない項があります".into());
        }
        let mut row = vec![now];
        for (j, old) in last.iter().enumerate() {
            let f = 2f64.powi(j as i32 + 1);
            let next = row[j].iter().zip(old).map(|(p, q)| (p * f - q) / (f - 1.0)).collect();
            row.push(next);
        }
        if let (Some(p), Some(q)) = (row.last(), last.last()) {
            let gap = p.iter().zip(q).fold(0.0f64, |s, (a, b)| s.max((a - b).norm()));
            if best.as_ref().is_none_or(|b| gap <= b.0) {
                best = Some((gap, p.clone()));
            }
        }
        last = row;
    }
    let Some((gap, y)) = best else { return Err("極限を決められません".into()) };
    if gap > 1e-7 * solve::largest(&y).max(1.0) {
        return Err("分け方を細かくしても、行列の積が 1 つの値に近づくことを確かめられません".into());
    }
    crate::expand::add_note("普通の Π は、番号の小さい方が左です。積の積分（後の時刻が左）と比べるときは、番号の大きい方が左になるように書きます");
    Ok(matrix_of(size, &y))
}

/// 読み終えた積の積分（両端・ベクトルが数で、成分が実数の 2 次・3 次）。項ごとに開く図（[`super::histories::orders`]）が使う
pub(crate) struct Ready {
    pub n: usize,
    pub a: f64,
    pub b: f64,
    /// 積む文字（画面の名前）
    pub name: String,
    /// 右から掛けるベクトル
    pub start: Option<Vec<f64>>,
    field: Field,
}

impl Ready {
    /// 時刻 s の行列
    pub(crate) fn at(&self, s: f64) -> Option<Vec<f64>> {
        self.field.at(&[s]).ok()?.pop().map(|m| m.iter().map(|z| z.re).collect())
    }

    /// 時刻ごとの、積の積分と成分ごとの積分
    pub(crate) fn along(&self, times: &[f64], params: &Params) -> Result<(Vec<Vec<f64>>, Vec<Vec<f64>>), String> {
        let real = |m: Vec<C>| m.iter().map(|z| z.re).collect::<Vec<f64>>();
        Ok(self.field.along(times, params)?.into_iter().map(|r| (real(r.y), real(r.sum))).unzip())
    }

    /// 行列の大きさ（行の絶対値の和の最大）の積分の近似
    pub(crate) fn size(&self, times: &[f64]) -> f64 {
        let of = |s: f64| self.at(s).map_or(f64::NAN, |m| m.chunks(self.n).map(|r| r.iter().map(|v| v.abs()).sum()).fold(0.0, f64::max));
        times.windows(2).map(|w| (w[1] - w[0]).abs() / 6.0 * (of(w[0]) + 4.0 * of(0.5 * (w[0] + w[1])) + of(w[1]))).sum()
    }
}

/// 行の全体が積の積分（後ろにベクトルを掛けたものも）なら、読んだもの
pub(crate) fn ready(row: &super::Row) -> Result<Option<Ready>, String> {
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(None) };
    let Some((Expr::Binder { op, var, args, body }, start)) = draw::shape(&e) else { return Ok(None) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (_, _, Some((a, b))) = ends(&mut x, args)? else { return Ok(None) };
    let (m, local) = field_of(&mut x, op, var, body)?;
    let n = m.rows;
    if !(2..=3).contains(&n) || a == b {
        return Ok(None);
    }
    let start = match start {
        None => None,
        Some(v) => match crate::expand::matrix_value(v, row.params)?.filter(|v| v.0 == n && v.1 == 1).and_then(|v| crate::expand::numbers(&v.2, row.params)) {
            Some(v) => Some(v),
            None => return Ok(None),
        },
    };
    let field = Field::new(n, m.items, &local, row.params)?;
    let probe: Vec<f64> = (0..=16).map(|k| a + (b - a) * (k as f64 + 0.5) / 17.0).collect();
    if !field.at(&probe).is_ok_and(|v| v.iter().flatten().all(|z| z.im == 0.0)) {
        return Ok(None);
    }
    Ok(Some(Ready { n, a, b, name: crate::expand::screen_name(var).to_string(), start, field }))
}
