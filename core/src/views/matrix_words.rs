//! 行列の書き方（文書 35 の DT2）: 余因子行列 $\operatorname{adj}(A)$、対角行列 $\operatorname{diag}(a,b,c)$、単位行列 $I_n$・零行列 $O_{m,n}$、
//! ブロック行列 $\begin{pmatrix}A&B\\O&D\end{pmatrix}$（列ベクトルを並べた $\begin{pmatrix}a_1&a_2\end{pmatrix}$ も）、指数関数 $e^A$。
//!
//! 並べ方（[`assemble`]）は、展開の段の式と厳密値の道の項の両方が使う。

use super::subspaces;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{Constant, Expr};

/// 決めていなければ行列の書き方として読む名前（単位行列・零行列）か
pub(crate) fn free(name: &str) -> bool {
    // 数列 E_n の項 E_5・E_12 は、その数列のもの
    !crate::expand::is_defined(name) && !crate::expand::is_slider(name) && !numbered(name) && crate::expand::current_defs().seq(name).is_none()
}

/// 式の一覧に、番号で決める行 `E_(n)=…`・`E_(n+1)=…` があるか
fn numbered(name: &str) -> bool {
    // 左辺の全体が E_(…) の行だけ（I_(n)^(2)=I_(n) は、単位行列の等式）
    let head = |l: &str| {
        let Some(rest) = l.trim_start().strip_prefix(name).and_then(|r| r.strip_prefix("_(")) else { return false };
        let mut depth = 1;
        let end = rest.char_indices().find(|(_, c)| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0
        });
        end.is_some_and(|(at, _)| rest[at + 1..].trim_start().starts_with('='))
    };
    name.len() == 1 && crate::expand::current_defs().views.lines().iter().any(|l| head(l))
}

/// 単位行列（`I`・`E`）・零行列（`O`）
pub(crate) fn unit(name: &str, rows: usize, cols: usize) -> Expr {
    let one = |k: usize| if name != "O" && k / cols == k % cols { 1.0 } else { 0.0 };
    Mat { rows, cols, items: (0..rows * cols).map(|k| Expr::Num(one(k))).collect() }.into_expr()
}

/// 決めていない名前 `I2`・`E3`・`O2`（字句では添字が名前に付く）の行列
pub(crate) fn sized(name: &str) -> Option<Expr> {
    let (head, n) = (name.get(..1)?, name.get(1..)?);
    let n = n.parse::<usize>().ok().filter(|n| (2..=9).contains(n))?;
    (matches!(head, "I" | "E" | "O") && name.len() == 2 && free(name) && !given(name)).then(|| unit(head, n, n))
}

/// 式の一覧に、この名前を決めようとした行 `I_2=…` があるか（定義の表に入らない行でも、黙って単位行列にしない）
pub(crate) fn given(name: &str) -> bool {
    numbered(&name[..1]) || crate::expand::current_defs().views.lines().iter().any(|l| {
        l.split_once('=').is_some_and(|(left, _)| left.chars().filter(|c| c.is_alphanumeric()).eq(name.chars()))
    })
}

fn size(name: &str, n: Result<i64, String>) -> Result<usize, String> {
    let n = n?;
    usize::try_from(n).ok().filter(|n| *n >= 1).ok_or_else(|| format!("{name} の大きさは、1 以上の整数にしてください（{n} です）"))
}

/// 添字を式で書いた $I_n$・$O_{m,n}$ の行列。`whole` は番号の値
pub(crate) fn indexed(name: &str, index: &Expr, whole: &mut dyn FnMut(&Expr) -> Result<i64, String>) -> Option<Result<Expr, String>> {
    if !matches!(name, "I" | "E" | "O") || !free(name) {
        return None;
    }
    let made = match index {
        // 行列単位 E_{i,j}・E_{ij}（文書 37 の LN1）
        Expr::Bin(crate::parser::BinOp::Mul, i, j) if name == "E" && matches!((&**i, &**j), (Expr::Var(_), Expr::Var(_))) => {
            return Some(whole(i).and_then(|i| crate::expand::units::unit_name(i, whole(j)?)));
        }
        Expr::Tuple(v) if name == "E" && v.len() == 2 => return Some(whole(&v[0]).and_then(|i| crate::expand::units::unit_name(i, whole(&v[1])?))),
        // 大きさを 3×2 と書いた零行列
        Expr::Op { op, args } if op == "cross" && args.len() == 2 && name == "O" => return indexed(name, &Expr::Tuple(args.clone()), whole),
        Expr::Tuple(v) => match v.as_slice() {
            [r, c] if name == "O" => size(name, whole(r)).and_then(|r| Ok((r, size(name, whole(c))?))),
            _ => return None,
        },
        n => size(name, whole(n)).map(|n| (n, n)),
    };
    Some(made.and_then(|(r, c)| crate::expand::linalg::check_numbers(r, c).map(|()| unit(name, r, c))))
}

// ---------------------------------------------------------------------------
// ブロック行列
// ---------------------------------------------------------------------------

/// ブロック行列の 1 つの所
pub(crate) enum Cell<T> {
    /// 行列（行・列・成分）
    Block(usize, usize, Vec<T>),
    /// 0・O（大きさは周りから）
    Zero,
    /// 単位行列の c 倍（大きさは周りから）
    Unit(T),
    /// 数 1 つ
    One(T),
}

/// 同じ行（列）`line` に並べた 2 つのブロックの高さ（幅）が違うときの文。それぞれ (大きさ, 升の番号)
pub(crate) fn mismatch(what: &str, line: usize, (m, first): (usize, usize), (n, k): (usize, usize), cols: usize) -> String {
    let place = |k: usize| format!("({}, {}) の升", k / cols + 1, k % cols + 1);
    format!("{} {what}目に、{m} {what}と {n} {what}のブロックがあります。{}と{}", line + 1, place(first), place(k))
}

/// ブロックを並べた行列の、行・列・成分。大きさの書いていない所（0・I）は、同じ行・同じ列のブロックに合わせる
pub(crate) fn assemble<T: Clone>(rows: usize, cols: usize, cells: &[Cell<T>], zero: &T) -> Result<(usize, usize, Vec<T>), String> {
    // 大きさを決めた升の番号も覚える（合わない 2 つの升を言うため）
    let set = |slot: &mut Option<(usize, usize)>, n: usize, what: &str, line: usize, k: usize| match slot {
        Some((m, first)) if *m != n => Err(format!("ブロック行列の大きさが合いません（{}）", mismatch(what, line, (*m, *first), (n, k), cols))),
        Some(_) => Ok(()),
        None => {
            *slot = Some((n, k));
            Ok(())
        }
    };
    let (mut first_high, mut first_wide) = (vec![None; rows], vec![None; cols]);
    for (k, c) in cells.iter().enumerate() {
        let (r, w) = match c {
            Cell::Block(r, w, _) => (*r, *w),
            Cell::One(_) => (1, 1),
            _ => continue,
        };
        set(&mut first_high[k / cols], r, "行", k / cols, k)?;
        set(&mut first_wide[k % cols], w, "列", k % cols, k)?;
    }
    let sizes = |v: Vec<Option<(usize, usize)>>| v.into_iter().map(|n| n.map(|n| n.0)).collect::<Vec<_>>();
    let (mut high, mut wide) = (sizes(first_high), sizes(first_wide));
    // 単位行列は正方。残りは、対角のブロックが正方になるように
    for _ in 0..rows + cols {
        for (k, c) in cells.iter().enumerate() {
            if matches!(c, Cell::Unit(_)) {
                match (high[k / cols], wide[k % cols]) {
                    (Some(n), None) => wide[k % cols] = Some(n),
                    (None, Some(n)) => high[k / cols] = Some(n),
                    _ => {}
                }
            }
        }
    }
    // 大きさの分からない列（行）が 1 つだけなら、全体が正方になるように
    let known = |v: &[Option<usize>]| v.iter().flatten().sum::<usize>();
    let missing = |v: &[Option<usize>]| v.iter().filter(|n| n.is_none()).count();
    if (missing(&high), missing(&wide)) == (0, 1) && known(&high) > known(&wide) {
        let rest = known(&high) - known(&wide);
        wide.iter_mut().filter(|n| n.is_none()).for_each(|n| *n = Some(rest));
    } else if (missing(&high), missing(&wide)) == (1, 0) && known(&wide) > known(&high) {
        let rest = known(&wide) - known(&high);
        high.iter_mut().filter(|n| n.is_none()).for_each(|n| *n = Some(rest));
    } else if rows == cols {
        for k in 0..rows {
            (high[k], wide[k]) = (high[k].or(wide[k]), wide[k].or(high[k]));
        }
    }
    let (high, wide): (Vec<usize>, Vec<usize>) = (high.into_iter().map(|n| n.unwrap_or(1)).collect(), wide.into_iter().map(|n| n.unwrap_or(1)).collect());
    let (total, across) = (high.iter().sum::<usize>(), wide.iter().sum::<usize>());
    let mut out = vec![zero.clone(); total * across];
    let mut top = 0;
    for (i, h) in high.iter().enumerate() {
        let mut left = 0;
        for (j, w) in wide.iter().enumerate() {
            let mut put = |r: usize, c: usize, v: &T| out[(top + r) * across + left + c] = v.clone();
            match &cells[i * cols + j] {
                Cell::Block(_, _, items) => items.iter().enumerate().for_each(|(k, v)| put(k / w, k % w, v)),
                Cell::One(v) => put(0, 0, v),
                Cell::Unit(_) if h != w => return Err(format!("ブロック行列の単位行列の所が {h}×{w} です（正方にしてください）")),
                Cell::Unit(v) => (0..*h).for_each(|k| put(k, k, v)),
                Cell::Zero => {}
            }
            left += w;
        }
        top += h;
    }
    Ok((total, across, out))
}

/// 大きさを 1×1 と決めた升か（値が 0 でも、周りに合わせて広げない。[`crate::expand::units`] が作る）
pub(crate) fn exact_one(e: &Expr) -> bool {
    matches!(e, Expr::Matrix { rows: 1, cols: 1, .. })
}

/// 決めていない I・O だけの成分か（ブロックの中でだけ、行列と読む）
fn cell(e: Expr) -> Cell<Expr> {
    if let Some(m) = Mat::of(&e) {
        return Cell::Block(m.rows, m.cols, m.items);
    }
    match &e {
        Expr::Num(v) if *v == 0.0 => Cell::Zero,
        Expr::Var(n) if n == "O" && free(n) => Cell::Zero,
        _ if ["I", "E"].iter().any(|n| e.uses_var(n) && free(n)) => match crate::expand::linalg::identity_multiple(&e) {
            Some(c) => Cell::Unit(c),
            None => Cell::One(e),
        },
        _ => Cell::One(e),
    }
}

/// 展開した成分に行列・ベクトルがあれば、並べた行列。無ければ、成分をそのまま返す
pub(crate) fn blocks(rows: usize, cols: usize, written: &[Expr], items: Vec<Expr>) -> Result<Mat, String> {
    if !items.iter().any(|e| Mat::of(e).is_some()) {
        return Mat { rows, cols, items }.checked();
    }
    let cells: Vec<Cell<Expr>> = items.into_iter().zip(written).map(|(e, w)| if exact_one(w) { Cell::One(e) } else { cell(e) }).collect();
    let (rows, cols, items) = assemble(rows, cols, &cells, &Expr::Num(0.0))?;
    Mat { rows, cols, items }.checked()
}

// ---------------------------------------------------------------------------
// 式の中の命令
// ---------------------------------------------------------------------------

/// $\operatorname{adj}(A)$: 余因子行列の転置
pub(crate) fn adj(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    Ok(Val::S(subspaces::values::matrix(x, args, "余因子行列 adj")?.adjugate()?.into_expr()))
}

/// $\operatorname{diag}(a,b,c)$: 数・行列を対角に並べる。ベクトル 1 つなら、その成分を並べる
pub(crate) fn diag(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let mut items = args.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    if let [Expr::Tuple(v)] = items.as_slice() {
        items = v.clone();
    }
    let n = items.len();
    if n == 0 {
        return Err("diag(a, b, c) の中に、対角の成分を書いてください".into());
    }
    // 対角の 0 は、数の 0
    let on = |e: Expr| if matches!(e, Expr::Num(_)) { Cell::One(e) } else { cell(e) };
    let mut cells: Vec<Cell<Expr>> = (0..n * n).map(|_| Cell::Zero).collect();
    for (k, e) in items.into_iter().enumerate() {
        cells[k * n + k] = on(e);
    }
    let (rows, cols, items) = assemble(n, n, &cells, &Expr::Num(0.0))?;
    Ok(Val::S(Mat { rows, cols, items }.checked()?.into_expr()))
}

/// 成分に文字の残る $e^A$ の誤り。関数 $R(t)=e^{tA}$ なら、t に数を入れてから計算する
pub(crate) const EXP_NEEDS_NUMBERS: &str = "e^A は、成分が数（かスライダー）の行列で計算できます";

/// $e^A$。対角・べき零なら式のまま、そうでなければ数の行列を小数で（$A/2^s$ のべき級数を $s$ 回 2 乗する）
pub(crate) fn exponential(m: &Mat, params: &crate::eval::Params) -> Result<Mat, String> {
    let n = m.rows;
    if n != m.cols {
        return Err(format!("e の肩には、正方行列を書いてください（{}です）", m.describe()));
    }
    let m = &Mat { rows: n, cols: n, items: m.items.iter().map(crate::expand::units::folded).collect() };
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let off = |f: &dyn Fn(usize, usize) -> bool| (0..n * n).all(|k| !f(k / n, k % n) || zero(&m.items[k]));
    if off(&|i, j| i != j) {
        let items = (0..n * n)
            .map(|k| match &m.items[k] {
                e if k / n == k % n && !zero(e) => Expr::Call(Func::Exp, vec![e.clone()]),
                _ => Expr::Num(if k / n == k % n { 1.0 } else { 0.0 }),
            })
            .collect();
        return Ok(Mat { rows: n, cols: n, items });
    }
    if off(&|i, j| i >= j) || off(&|i, j| i <= j) {
        let (mut sum, mut term) = (Mat::identity(n), Mat::identity(n));
        for k in 1..n {
            term = term.times(m)?;
            let by = 1.0 / (1..=k).product::<usize>() as f64;
            let items = sum.items.iter().zip(&term.items).map(|(s, t)| crate::diff::add(s.clone(), if by == 1.0 { t.clone() } else { crate::diff::div(t.clone(), Expr::Num(1.0 / by)) })).collect();
            sum = Mat { rows: n, cols: n, items };
        }
        return Ok(sum);
    }
    let Some(a) = crate::expand::numbers(&m.items, params) else {
        return Err(EXP_NEEDS_NUMBERS.into());
    };
    crate::expand::mark_numeric();
    let times = |p: &[f64], q: &[f64]| -> Vec<f64> { (0..n * n).map(|k| (0..n).map(|l| p[k / n * n + l] * q[l * n + k % n]).sum()).collect() };
    let size = (0..n).map(|i| a[i * n..(i + 1) * n].iter().map(|v| v.abs()).sum::<f64>()).fold(0.0, f64::max);
    let halves = if size > 0.25 { (size / 0.25).log2().ceil().min(60.0) as i32 } else { 0 };
    let small: Vec<f64> = a.iter().map(|v| v / 2f64.powi(halves)).collect();
    let mut sum: Vec<f64> = (0..n * n).map(|k| f64::from(u8::from(k / n == k % n))).collect();
    let mut term = sum.clone();
    for k in 1..=16 {
        term = times(&term, &small).into_iter().map(|v| v / f64::from(k)).collect();
        sum.iter_mut().zip(&term).for_each(|(s, t)| *s += t);
    }
    for _ in 0..halves {
        sum = times(&sum, &sum);
    }
    if sum.iter().any(|v| !v.is_finite()) {
        return Err("e^A の成分が大きすぎます".into());
    }
    Ok(Mat { rows: n, cols: n, items: sum.into_iter().map(Expr::Num).collect() })
}

// ---------------------------------------------------------------------------
// 決めていない文字 1 つの、行列式の方程式
// ---------------------------------------------------------------------------

/// 固有方程式 $\det(A-\lambda I)=0$ のように、行列の演算の入った等式で、決めていない文字が 1 つだけの行。その文字の値を言う。
/// 文字の多項式の等式でなければ None（今までの道）
pub(crate) fn unknown_row(source: &str, params: &crate::eval::Params) -> Option<Result<(), String>> {
    use crate::parser::{BinOp, Chain, Formula, Rel};
    if !["@det", "@tr", "abs("].iter().any(|n| source.contains(n)) || !source.contains('=') || source.contains(['∈', '⇒', '⇔', '∧', '∨', '⦃']) {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [Chain { exprs, rels, .. }] = chains.as_slice() else { return None };
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    if matches!(l, Expr::Var(_) | Expr::Apply { .. } | Expr::Index { .. }) {
        return None;
    }
    let mut names = Vec::new();
    l.collect_vars(&mut names);
    r.collect_vars(&mut names);
    names.sort();
    names.dedup();
    names.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !(matches!(n.as_str(), "I" | "E" | "O" | "T") && free(n)));
    let [name] = names.as_slice() else { return None };
    // 座標・媒介変数の式は、今までどおり図にする
    if !crate::expand::definable(name) || crate::expand::current_defs().seq(name).is_some() {
        return None;
    }
    // 行列の値がどこかに要る（ふつうの方程式 a^2 = 2 は今までの道）
    let uses = std::cell::Cell::new(false);
    for e in [l, r] {
        e.rewrite(&|e| {
            let inner = match e {
                Expr::Op { op, args } if matches!(op.as_str(), "det" | "tr") => args.first(),
                Expr::Call(Func::Abs, args) => args.first(),
                _ => None,
            };
            if inner.is_some_and(|a| matches!(crate::expand::isolated(|| crate::expand::matrix_value(a, params)), Ok(Some((_, c, _))) if c > 1)) {
                uses.set(true);
            }
            None
        });
    }
    if !uses.get() {
        return None;
    }
    let d = match crate::expand::expand(&Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone())), params) {
        Ok(d) => d,
        Err(e) => return Some(Err(e)),
    };
    let zero = Formula::Chain(Chain { exprs: vec![d.clone(), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
    super::note_sliders(source, params);
    let shown = crate::expand::screen_name(name);
    let exact = super::complex_sets::statement::roots(&zero, name);
    let coefficients = coefficients(&d, name, params)?;
    // 根は、同伴行列の固有値
    let n = coefficients.len() - 1;
    let items = (0..n * n).map(|k| if k % n == n - 1 { -coefficients[k / n] / coefficients[n] } else { f64::from(u8::from(k / n == k % n + 1)) }).collect();
    let mut roots: Vec<(f64, f64)> = crate::linalg::Matrix::new(n, n, items).eigenvalues().iter().map(|e| (e.re, e.im)).collect();
    roots.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    // 重なる根は、数では 10⁻⁸ ほど離れて出る
    roots.dedup_by(|a, b| (a.0 - b.0).abs().max((a.1 - b.1).abs()) < 1e-5 * (1.0 + b.0.abs()));
    // 正確に書けた根が、違う根の数だけあれば、それで全部
    if let Some((found, _)) = exact.filter(|(found, all)| *all || !found.is_empty() && found.len() == roots.len()) {
        let texts: Vec<String> = found.into_iter().map(|r| r.1).collect();
        crate::expand::set_kind(format!("{shown} = {} のとき成り立つ", texts.join("、")));
        return Some(Ok(()));
    }
    let short = |v: f64| format!("{}", (v * 1e6).round() / 1e6 + 0.0).replace('-', "−");
    let text = |(re, im): &(f64, f64)| match im {
        i if i.abs() < 1e-9 => short(*re),
        i => format!("{}{}{}i", if re.abs() < 1e-9 { String::new() } else { short(*re) }, if *i < 0.0 { "−" } else if re.abs() < 1e-9 { "" } else { "+" }, short(i.abs())),
    };
    let mut texts: Vec<String> = roots.iter().map(text).collect();
    texts.dedup();
    crate::expand::set_kind(if texts.is_empty() { format!("成り立つ {shown} は無い") } else { format!("{shown} ≈ {} のとき成り立つ", texts.join("、")) });
    Some(Ok(()))
}

/// 1 文字の多項式の係数（低い次数から）。整数の点での値を、差分で解く
fn coefficients(d: &Expr, name: &str, params: &crate::eval::Params) -> Option<Vec<f64>> {
    let mut p = params.clone();
    let mut at = |v: f64| {
        p.insert(name.to_string(), num_complex::Complex64::new(v, 0.0));
        crate::expand::numbers(std::slice::from_ref(d), &p).map(|v| v[0])
    };
    let n = crate::expand::linalg::MAX_SIZE + 1;
    // ニュートンの差分商を、次数 n − 1 まで。1 つ先の点で合わなければ、多項式ではない
    let xs: Vec<f64> = (0..n).map(|k| k as f64 - (n / 2) as f64).collect();
    let mut table = xs.iter().map(|x| at(*x)).collect::<Option<Vec<f64>>>()?;
    for k in 1..n {
        for i in (k..n).rev() {
            table[i] = (table[i] - table[i - 1]) / (xs[i] - xs[i - k]);
        }
    }
    let mut out = vec![0.0; n];
    for k in (0..n).rev() {
        // out ← out·(x − x_k) + table_k
        for i in (1..n).rev() {
            out[i] = out[i - 1] - xs[k] * out[i];
        }
        out[0] = table[k] - xs[k] * out[0];
    }
    let size = out.iter().fold(0.0f64, |s, v| s.max(v.abs()));
    let value = |x: f64| out.iter().rev().fold(0.0, |s, c| s * x + c);
    if !(size.is_finite() && size > 0.0) || (at(7.5)? - value(7.5)).abs() > 1e-6 * size * 7.5f64.powi(n as i32 - 1) {
        return None;
    }
    while out.last().is_some_and(|c| c.abs() <= 1e-9 * size) {
        out.pop();
    }
    (out.len() > 1).then_some(out)
}

/// 自然対数の底か
pub(crate) fn is_e(e: &Expr) -> bool {
    matches!(e, Expr::Const(Constant::E))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_take_their_size_from_their_neighbours() {
        let block = |r, c| Cell::Block(r, c, (1..=r * c).collect::<Vec<usize>>());
        assert_eq!(assemble(2, 2, &[block(2, 2), block(2, 1), Cell::Zero, Cell::One(9)], &0), Ok((3, 3, vec![1, 2, 1, 3, 4, 2, 0, 0, 9])));
        assert_eq!(assemble(2, 2, &[block(1, 2), Cell::Zero, Cell::Unit(7), Cell::Zero], &0).map(|v| (v.0, v.1)), Ok((3, 3)));
        assert_eq!(assemble(1, 2, &[block(2, 1), block(2, 1)], &0), Ok((2, 2, vec![1, 1, 2, 2])));
        assert!(assemble(1, 2, &[block(2, 1), block(3, 1)], &0).is_err());
        assert!(assemble(1, 2, &[block(2, 1), Cell::Unit(1)], &0).is_ok_and(|v| (v.0, v.1) == (2, 3)));
    }
}
