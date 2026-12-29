//! 行列の式の書き方（文書 37 の LN1）: 式の後ろの添字 $(A^3)_{12}$・$(AB)_{1,2}$・$(A)_{:,2}$・$A_{\{1,3\},\{1,2\}}$、成分ごとの積 $A\circ B$・$A^{\circ2}$、
//! 列を積んだ $\operatorname{vec}(A)$、交換子 $[A,B]$。
//!
//! 番号の読み（[`Place`]）と選び方（[`Place::pick`]）は、成分の種類によらない。展開の段の式と、厳密値の道の項の両方が使う。
//! 大きさを書かない $\mathbf 1$・$E_{ij}$ は `expand/units.rs`

use crate::expand::linalg::Mat;
use crate::expand::{Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 行（列）の選び方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Part {
    /// 全部（`:`）
    All,
    One(usize),
    Some(Vec<usize>),
}

/// 後ろの添字が指す所
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Place {
    rows: Part,
    cols: Part,
}

impl Part {
    fn indices(&self, n: usize) -> Vec<usize> {
        match self {
            Part::All => (1..=n).collect(),
            Part::One(k) => vec![*k],
            Part::Some(v) => v.clone(),
        }
    }
}

impl Place {
    /// `rows`×`cols` の行列の成分の番号（0 から、行の順）と、選んだ行・列の数
    pub(crate) fn pick(&self, rows: usize, cols: usize) -> Result<(usize, usize, Vec<usize>), String> {
        let (r, c) = (self.rows.indices(rows), self.cols.indices(cols));
        if let Some(k) = r.iter().find(|k| **k < 1 || **k > rows) {
            return Err(format!("{rows}×{cols} の行列なので、{k} 行目はありません"));
        }
        if let Some(k) = c.iter().find(|k| **k < 1 || **k > cols) {
            return Err(format!("{rows}×{cols} の行列なので、{k} 列目はありません"));
        }
        let at = r.iter().flat_map(|i| c.iter().map(move |j| (i - 1) * cols + j - 1)).collect();
        Ok((r.len(), c.len(), at))
    }
}

fn index(e: &Expr, whole: &mut dyn FnMut(&Expr) -> Result<i64, String>) -> Result<usize, String> {
    let k = whole(e)?;
    usize::try_from(k).ok().filter(|k| *k > 0).ok_or_else(|| format!("行列の成分の番号は 1 からです（{k} です）"))
}

/// `@submat(A,行,列)` の行・列の書き方: 0 は全部、リストは選んだ番号
pub(crate) fn chosen(rows: &Expr, cols: &Expr, whole: &mut dyn FnMut(&Expr) -> Result<i64, String>) -> Result<Place, String> {
    let mut part = |e: &Expr| -> Result<Part, String> {
        Ok(match e {
            Expr::Num(v) if *v == 0.0 => Part::All,
            Expr::List(items, ..) => Part::Some(items.iter().map(|e| index(e, whole)).collect::<Result<_, _>>()?),
            e => Part::One(index(e, whole)?),
        })
    };
    Ok(Place { rows: part(rows)?, cols: part(cols)? })
}

/// コンマの無い添字 $(A^3)_{12}$・$(A)_{ij}$・$(Av)_2$ の読み方。桁の分け方が決まらない番号は、コンマを案内する
pub(crate) fn written(at: &Expr, rows: usize, cols: usize, whole: &mut dyn FnMut(&Expr) -> Result<i64, String>) -> Result<Place, String> {
    let one = |i: usize, j: usize| Place { rows: Part::One(i), cols: Part::One(j) };
    if let Expr::Tuple(v) = at {
        let [i, j] = v.as_slice() else { return Err("行列の成分の番号は、行と列の 2 つです".into()) };
        return Ok(one(index(i, whole)?, index(j, whole)?));
    }
    if cols == 1 {
        return Ok(one(index(at, whole)?, 1));
    }
    if rows == 1 {
        return Ok(one(1, index(at, whole)?));
    }
    match at {
        Expr::Bin(BinOp::Mul, i, j) => Ok(one(index(i, whole)?, index(j, whole)?)),
        Expr::Num(v) if v.fract() == 0.0 && *v >= 0.0 && *v < 1e15 => {
            let text = format!("{v}");
            let digits: Vec<usize> = text.bytes().map(|b| usize::from(b - b'0')).collect();
            match digits[..] {
                [i, j] if i > 0 && j > 0 => Ok(one(i, j)),
                [_] => Err(format!("行列の成分は、行と列の 2 つの番号で書いてください（(A)_{{{text},1}} など。行全体は (A)_{{{text},:}}）")),
                _ => Err(format!("番号 {text} は、どこまでが行の番号か決まりません。{},{} のように、コンマで分けて書いてください", &text[..text.len() - 1], &text[text.len() - 1..])),
            }
        }
        _ => Err("行列の成分は、行と列の番号を 1,2 のようにコンマで分けて書いてください".into()),
    }
}

fn taken(m: &Mat, place: &Place) -> Result<Val, String> {
    let (rows, cols, at) = place.pick(m.rows, m.cols)?;
    Ok(Val::S(Mat { rows, cols, items: at.into_iter().map(|k| m.items[k].clone()).collect() }.into_expr()))
}

/// 行列の部分 `@submat(A,行,列)`
pub(crate) fn submat(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, rows, cols] = args else { return Err("行列の部分は、行列と、行・列の番号で書いてください".into()) };
    let value = x.scalar(a)?;
    let m = Mat::of(&value).ok_or("成分の番号 (…)_{1,2} の前には、行列を書いてください")?;
    let place = chosen(rows, cols, &mut |e| x.integer(e, "行列の成分の番号"))?;
    taken(&m, &place)
}

/// `(中身)_番号`（`@falling`）: 中身が行列・ベクトルなら成分、数なら下降階乗
pub(crate) fn suffix(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, at] = args else { return Err("内部エラー: 後ろの添字の形".into()) };
    let value = x.scalar(a)?;
    crate::expand::units::unsized_value(&value)?;
    let Some(m) = Mat::of(&value) else {
        let e = crate::ellipsis::number_notation("falling", args.to_vec())?;
        return x.val(&e);
    };
    let place = written(at, m.rows, m.cols, &mut |e| x.integer(e, "行列の成分の番号"))?;
    taken(&m, &place)
}

/// 式の値が行列・ベクトルかもしれないか（読むときに、`(中身)_番号` を下降階乗と決めない。決めるのは [`suffix`]）
pub(crate) fn may_be_matrix(e: &Expr) -> bool {
    let named = |n: &str| match crate::expand::current_defs().get(n) {
        Some(Def::Value(v)) => match v {
            Expr::Matrix { .. } | Expr::Tuple(_) => true,
            Expr::Num(_) => false,
            v => v != &Expr::Var(n.into()) && may_be_matrix_within(v),
        },
        Some(_) => false,
        None => n.starts_with("vec_") || n.starts_with(|c: char| c.is_ascii_uppercase()) && !crate::expand::is_slider(n),
    };
    match e {
        Expr::Matrix { .. } | Expr::Tuple(_) => true,
        Expr::Var(n) => named(n),
        Expr::Neg(a) => may_be_matrix(a),
        Expr::Bin(BinOp::Pow, a, b) => matches!(&**b, Expr::Var(t) if t == "T") || may_be_matrix(a) || may_be_matrix(b),
        Expr::Bin(_, a, b) => may_be_matrix(a) || may_be_matrix(b),
        Expr::Call(Func::Exp, a) => a.iter().any(may_be_matrix),
        // 行列の名前の後の括弧の積・行列を返す関数 R(t)
        Expr::Apply { name, .. } => name.starts_with(|c: char| c.is_ascii_uppercase()),
        Expr::Index { name, .. } => {
            let defs = crate::expand::current_defs();
            let vectors = || ["1", "2"].iter().any(|k| matches!(defs.get(&format!("{name}{k}")), Some(Def::Value(Expr::Matrix { .. } | Expr::Tuple(_)))));
            defs.seq(name).is_none() && (name.starts_with(|c: char| c.is_ascii_uppercase()) || vectors())
        }
        Expr::Binder { op, body, .. } => matches!(op.as_str(), "sum" | "prod" | "bigoplus" | "bigotimes") && may_be_matrix(body),
        Expr::Op { op, args } if op == "compose" => args.iter().all(may_be_matrix),
        Expr::Op { op, .. } => {
            matches!(op.as_str(), "transpose" | "inv" | "adj" | "diag" | "submat" | "hadamard" | "hadamardpow" | "vec" | "minor" | "pinv") || [crate::parser::KRONECKER, crate::parser::DIRECT_SUM, crate::parser::KRONECKER_POWER].contains(&op.as_str())
        }
        _ => false,
    }
}

/// 式の値が数か（真）、行列・ベクトルか（偽）。まだ決めていない名前があって分からなければ None
pub(crate) fn is_number(e: &Expr) -> Option<bool> {
    if !may_be_matrix(e) {
        return Some(true);
    }
    let v = crate::expand::isolated(|| crate::expand::expand(e, &crate::expand::sliders())).ok()?;
    if crate::expand::units::mentions(&v) || matches!(&v, Expr::Var(n) if matches!(n.as_str(), "I" | "O" | "E")) {
        return Some(false);
    }
    Some(crate::expand::linalg::Mat::of(&v).is_none())
}

/// 名前の定義の右辺。中の名前をさらにたどるのは 1 段だけにして、循環を避ける
fn may_be_matrix_within(v: &Expr) -> bool {
    let mut names = Vec::new();
    v.collect_vars(&mut names);
    let matrix = |n: &String| matches!(crate::expand::current_defs().get(n), Some(Def::Value(Expr::Matrix { .. } | Expr::Tuple(_))));
    names.iter().any(matrix) || matches!(v, Expr::Bin(..) | Expr::Op { .. } | Expr::Apply { .. }) && names.iter().any(|n| crate::expand::is_factor_name(n) && !crate::expand::is_slider(n) && !matches!(crate::expand::current_defs().get(n), Some(Def::Value(Expr::Num(_)))))
}

thread_local! {
    /// いま読んでいる行が、組 `(1, 2, 3, 4)` で始まるか（書いた点は、今までどおり次元を案内する）
    static WRITTEN_POINT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 行を読み始める
pub(crate) fn begin(source: &str) {
    WRITTEN_POINT.set(source.trim_start().starts_with('('));
}

/// 行の全体が数の行列・ベクトルで、図に描けない大きさ（$A\otimes B$・$\operatorname{vec}(A)$・横の並び・桁のあふれる $A^{1000}$）なら、大きさを種類の文にする。
/// 成分は厳密値の欄に出る。厳密に計算できない小数の成分は、文に並べる
pub(crate) fn shown(e: &Expr, dims: usize, params: &crate::eval::Params) -> bool {
    let Some(m) = Mat::of(e) else { return false };
    let mut names = Vec::new();
    m.items.iter().for_each(|e| e.collect_vars(&mut names));
    if super::matrix_values::complex_shown(e, params) {
        return true;
    }
    // 成分が複素数の行列は、図は無いが値はある（∮ (zI − A)⁻¹ dz = 2πi I）。縦の並びは、今までどおり下の道
    let complex = m.items.iter().any(crate::parser::uses_i);
    if !names.iter().all(|n| params.contains_key(n)) || complex && (m.cols == 1 || matches!(e, Expr::Tuple(_))) {
        return false;
    }
    let values = if complex { None } else { crate::expand::numbers(&m.items, params) };
    // 列ベクトルは、表示の次元に入れば点として描く。行列は、列を矢印に描けなかったものだけがここに来る
    if m.cols == 1 && (m.rows <= dims.max(3) || matches!(e, Expr::Tuple(_)) && WRITTEN_POINT.get()) {
        return false;
    }
    // 成分の無い行列
    if m.cols == 0 {
        return false;
    }
    let mut kind = m.describe();
    if let Some(v) = values.filter(|v| crate::expand::numeric_used() && v.len() <= 36) {
        let short = |v: &f64| format!("{}", (v * 1e4).round() / 1e4 + 0.0).replace('-', "−");
        let rows: Vec<String> = v.chunks(m.cols).map(|r| format!("[{}]", r.iter().map(short).collect::<Vec<_>>().join(", "))).collect();
        kind.push_str(&format!(" ≈ [{}]", rows.join(", ")));
    }
    crate::expand::forget_contour();
    crate::expand::note_params(&names);
    crate::expand::set_kind(kind);
    true
}

/// 行列を返す関数の定義の行 $R(t)=e^{tA}$。t に数を入れるまで成分が決まらない（誤り `why`）のは、誤りではない。
/// 仮引数に数を入れれば計算できることを確かめてから、定義と言う。ほかの行・ほかの誤りは、そのまま
pub(crate) fn function_row(source: &str, params: &crate::eval::Params, why: String) -> Result<crate::equation::Plot, String> {
    // t のまま成分が出る e^{tA} は、行列の等式と読んだ誤りで来る（文書 37 の LN4 の後）
    if !why.starts_with(super::matrix_words::EXP_NEEDS_NUMBERS) && !why.starts_with(super::product_integral::END_NEEDS_NUMBER) && !why.contains(crate::equation::MATRIX_EQUATION) {
        return Err(why);
    }
    let made = || -> Option<String> {
        // 自分の行が定義の表に無くても（ほかの行だけを渡されたとき）読めるように、左辺は字の形で見る
        let (left, right) = source.split_once('=')?;
        let (name, args) = left.trim().strip_suffix(')')?.split_once('(')?;
        let name = name.trim().trim_matches(['{', '}']).replace('_', "");
        let word = |t: &str| t.starts_with(char::is_alphabetic) && t.chars().all(char::is_alphanumeric);
        let letters: Vec<&str> = args.split(',').map(str::trim).collect();
        if !word(&name) || !letters.iter().all(|l| word(l)) {
            return None;
        }
        let body = crate::parser::parse_with(right, &crate::expand::names()).ok()?;
        let one = body.substitute(&|n| letters.contains(&n).then_some(Expr::Num(1.0)));
        let (rows, cols, _) = crate::expand::matrix_value(&one, params).ok()??;
        Some(format!("{} の定義（値が {rows}×{cols} の行列の関数）", crate::expand::screen_name(&name)))
    };
    let kind = made().ok_or(why)?;
    crate::expand::set_kind(kind);
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 成分ごとの積。大きさが違えば誤り
pub(crate) fn entrywise(a: &Mat, b: &Mat) -> Result<Mat, String> {
    if (a.rows, a.cols) != (b.rows, b.cols) {
        return Err(format!("{}と {}は、成分ごとに掛けられません", a.describe(), b.describe()));
    }
    Ok(Mat { rows: a.rows, cols: a.cols, items: a.items.iter().zip(&b.items).map(|(x, y)| crate::diff::mul(x.clone(), y.clone())).collect() })
}

/// 成分ごとのべき $A^{\circ n}$（`@hadamardpow(A,n)`）
pub(crate) fn entrywise_power(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, n] = args else { return Err("成分ごとのべきは、A^{\\circ 2} の形で書いてください".into()) };
    let (value, n) = (x.scalar(a)?, x.scalar(n)?);
    let m = Mat::of(&value).ok_or("^{\\circ n} の左には、行列（成分ごとのべき）か、関数の名前（くり返しの合成）を書いてください")?;
    let raised = |e: &Expr| Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(n.clone()));
    Ok(Val::S(Mat { rows: m.rows, cols: m.cols, items: m.items.iter().map(raised).collect() }.into_expr()))
}

/// 列を左から順に積んだベクトル
pub(crate) fn vec(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let m = super::subspaces::values::matrix(x, args, "vec")?;
    let items = m.transpose().items;
    Ok(Val::S(Mat { rows: items.len(), cols: 1, items }.into_expr()))
}

/// 交換子 $[A,B]=AB-BA$。2 つとも、同じ大きさの正方行列（2 次以上）のときだけ
pub(crate) fn commutator(items: &[Expr]) -> Option<Result<Expr, String>> {
    let [a, b] = items else { return None };
    let (a, b) = (Mat::of(a)?, Mat::of(b)?);
    if a.cols < 2 || a.rows != a.cols || (a.rows, a.cols) != (b.rows, b.cols) {
        return None;
    }
    crate::expand::add_note("[A, B] は交換子 AB − BA と読みました");
    let made = a.times(&b).and_then(|ab| Ok((ab, b.times(&a)?))).map(|(ab, ba)| {
        let items = ab.items.into_iter().zip(ba.items).map(|(x, y)| crate::diff::sub(x, y)).collect();
        Mat { rows: a.rows, cols: a.cols, items }.into_expr()
    });
    Some(made)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(at: Expr, rows: usize, cols: usize) -> Result<(usize, usize, Vec<usize>), String> {
        let mut whole = |e: &Expr| if let Expr::Num(v) = e { Ok(*v as i64) } else { Err("数でない".into()) };
        written(&at, rows, cols, &mut whole)?.pick(rows, cols)
    }

    #[test]
    fn two_digits_are_a_row_and_a_column() {
        assert_eq!(read(Expr::Num(12.0), 3, 3), Ok((1, 1, vec![1])));
        assert_eq!(read(Expr::Num(21.0), 3, 3), Ok((1, 1, vec![3])));
        assert_eq!(read(Expr::Num(2.0), 4, 1), Ok((1, 1, vec![1])));
        assert_eq!(read(Expr::Num(12.0), 1, 14), Ok((1, 1, vec![11])));
        // 分け方が決まらない・範囲の外
        assert!(read(Expr::Num(112.0), 12, 12).unwrap_err().contains("11,2"));
        assert!(read(Expr::Num(2.0), 3, 3).is_err());
        assert!(read(Expr::Num(13.0), 2, 2).unwrap_err().contains("3 列目"));
        assert!(read(Expr::Num(10.0), 2, 2).is_err());
    }

    #[test]
    fn parts_are_taken_in_the_written_order() {
        let p = Place { rows: Part::Some(vec![3, 1]), cols: Part::All };
        assert_eq!(p.pick(3, 2), Ok((2, 2, vec![4, 5, 0, 1])));
        assert!(Place { rows: Part::Some(vec![1, 4]), cols: Part::All }.pick(3, 2).is_err());
    }
}
