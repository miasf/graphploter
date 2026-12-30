//! 線形写像の伸び（文書 33 の TS3）: 条件の上の上限・下限 $\sup\{\lVert Av\rVert\mid\lVert v\rVert=1\}$ の中身を、1 次式の係数の行列と、
//! 条件の形（単位球面・閉じた球・0 でない $v$ の比・そのほか）に分けて読む。
//!
//! 名前や書き方は見ない。式を成分まで開いて、動く成分の 1 次式の平方の和の根になっているかだけで決めるので、
//! $\lVert Av\rVert$・$\lVert f(v)\rVert$・$\sqrt{(x+y)^2+y^2}$・$\lVert Av\rVert/\lVert v\rVert$ が同じ行列になる。
//! 上限と下限は、その行列の特異値（向きを探さない。成分の数に上限も無い）。絵（`views/subspaces/stretch.rs`）も同じ読みを使う。

use super::{kind, number, parts_of, put, Best, Conditions, Kind, Search};
use crate::eval::Params;
use crate::functions::Func;
use crate::linalg::Matrix;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::relation::judge::Tri;

/// 成分の数を決めていないベクトルを試す、成分の数の上限
pub(super) const TRY: usize = 12;

/// 条件の形
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ball {
    /// $\lVert v\rVert=1$
    Sphere,
    /// $\lVert v\rVert\le1$（真なら、端を含まない）
    Solid(bool),
    /// 長さによらない比 $\lVert Av\rVert/\lVert v\rVert$（$v\ne0$）
    Ratio,
}

/// 読めた中身
pub(crate) struct Reading {
    /// 写す行列（行は値の成分、列は動く成分）
    pub map: Matrix,
    /// 写す式 $Av$ が、行列と動くベクトルの積なら、その行列の式
    pub written: Option<Expr>,
    /// ふつうの長さと単位球なら、その形。ほかのノルム・ほかの条件なら None
    pub ball: Option<Ball>,
    point: Expr,
    cond: Formula,
    names: Vec<String>,
    sizes: Vec<usize>,
}

/// 動く文字と、その種類（読めない形なら None）
pub(super) fn moving(point: &Expr, cond: &Formula, params: &Params) -> Option<(Vec<String>, Vec<Kind>)> {
    let bound = |n: &String| !params.contains_key(n) && !crate::expand::is_defined(n);
    let mut names = Vec::new();
    cond.collect_vars(&mut names);
    names.retain(bound);
    let mut used = Vec::new();
    point.collect_vars(&mut used);
    if names.is_empty() || used.iter().any(|n| bound(n) && !names.contains(n)) {
        return None;
    }
    let whole = Formula::And(vec![Formula::Chain(crate::parser::Chain { exprs: vec![opened(point, 0)], rels: Vec::new(), pos: vec![0] }), cond.rewrite_exprs(&|e| Some(opened(e, 0)))]);
    let kinds = names.iter().map(|n| kind(&whole, n, &names, params)).collect();
    Some((names, kinds))
}

/// 動く文字に、行列に掛けたベクトルがあるか
pub(crate) fn multiplied(point: &Expr, cond: &Formula, params: &Params) -> bool {
    moving(point, cond, params).is_some_and(|(names, kinds)| {
        let hit = std::cell::Cell::new(false);
        opened(point, 0).rewrite(&|e| {
            if let Expr::Bin(BinOp::Mul, _, b) = e {
                hit.set(hit.get() || matches!(&**b, Expr::Var(n) if names.iter().zip(&kinds).any(|(m, k)| m == n && *k == Kind::Vector)));
            }
            None
        });
        hit.get()
    })
}

/// 集合 {点 ∣ 条件} の動く文字に、ベクトルがあるか（名前なら、その定義）
pub(crate) fn moves_vectors(s: &SetE, params: &Params) -> bool {
    match s {
        SetE::Named(n) => crate::expand::set_def(n).is_some_and(|d| !matches!(d, SetE::Named(_)) && moves_vectors(&d, params)),
        SetE::Builder { point, cond } => moving(point, cond, params).is_some_and(|(_, kinds)| kinds.contains(&Kind::Vector)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) => moves_vectors(a, params) || moves_vectors(b, params),
        _ => false,
    }
}

/// 自作の関数を開いた式（動く文字がベクトルかどうかを、中の使われ方で見るため）
fn opened(e: &Expr, depth: usize) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Apply { .. } if depth < 8 => crate::expand::inlined(x).map(|b| opened(&b, depth + 1)),
        _ => None,
    })
}

/// 集合 {`point` ∣ `cond`} の中身を読む
pub(crate) fn read(point: &Expr, cond: &Formula, params: &Params) -> Option<Reading> {
    let (names, kinds) = moving(point, cond, params)?;
    (2..=TRY).take_while(|n| *n == 2 || kinds.contains(&Kind::Vector)).find_map(|n| {
        let sizes: Vec<usize> = kinds.iter().map(|k| match k { Kind::Number => 1, Kind::Vector => n, Kind::Sized(k) => *k }).collect();
        sized(point, cond, &names, &sizes, params)
    })
}

/// 成分の数を決めて読む
fn sized(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params) -> Option<Reading> {
    let parts = parts_of(names, sizes);
    let all = parts.concat();
    if all.len() < 2 {
        return None;
    }
    let goal = put(point, names, &parts);
    let (over, under) = match &goal {
        Expr::Bin(BinOp::Div, a, b) => (&**a, Some(&**b)),
        g => (g, None),
    };
    let moves = |e: &Expr| all.iter().any(|v| e.uses_var(v));
    let mut c = Conditions::default();
    if !c.add(&cond.rewrite_exprs(&|e| Some(put(e, names, &parts))), params, 0).ok()? {
        return None;
    }
    let length = |e: &Expr| measured(e, params, 0).and_then(|w| linear_map(&w, &all, params));
    // ふつうの長さか
    let plain = match under {
        Some(b) if moves(b) => length(over).filter(|_| length(b).is_some_and(|m| keeps_length(&m)) && c.zero.is_empty() && c.least.is_empty() && c.apart.is_empty()).map(|m| (m, Ball::Ratio)),
        Some(_) => None,
        None => length(over).zip(ball_of(&c, &all, params)),
    };
    let reading = |map: Matrix, ball: Option<Ball>| Reading {
        map,
        written: written(over, &names.iter().zip(sizes).map(|(n, k)| (n.as_str(), *k)).collect::<Vec<_>>(), &parts),
        ball,
        point: point.clone(),
        cond: cond.clone(),
        names: names.to_vec(),
        sizes: sizes.to_vec(),
    };
    if let Some((map, ball)) = plain {
        return Some(reading(map, Some(ball)));
    }
    // ほかのノルム・ほかの条件: 長さの中にある 1 次式を写像とみなす（条件の境目が無ければ、描く形が無い）
    if under.is_some_and(moves) || c.zero.len() + c.least.len() == 0 {
        return None;
    }
    let map = linear_map(&inside(over, params, 0)?, &all, params)?;
    Some(reading(map, None))
}

/// 長さの中のベクトルの成分（どのノルムでも）
fn inside(e: &Expr, params: &Params, depth: usize) -> Option<Vec<Expr>> {
    match e {
        Expr::Op { op, args } if matches!(op.as_str(), "norm" | "lpnorm") => vector(&args[0], params),
        Expr::Apply { .. } if depth < 8 => inside(&crate::expand::inlined(e)?, params, depth + 1),
        _ => measured(e, params, depth),
    }
}

fn vector(e: &Expr, params: &Params) -> Option<Vec<Expr>> {
    crate::expand::matrix_value(e, params).ok()?.filter(|m| m.1 == 1).map(|m| m.2)
}

/// 式が、ある並びのふつうの長さ $\sqrt{\sum e_k^2}$ なら、その並び
fn measured(e: &Expr, params: &Params, depth: usize) -> Option<Vec<Expr>> {
    match e {
        Expr::Op { op, args } if op == "norm" || op == "lpnorm" && args.get(1) == Some(&Expr::Num(2.0)) => {
            if let Some(v) = vector(&args[0], params) {
                return Some(v);
            }
        }
        // 自作の長さ g(v) = ‖Av‖
        Expr::Apply { .. } if depth < 8 => return measured(&crate::expand::inlined(e)?, params, depth + 1),
        _ => {}
    }
    match number(e, params).ok()? {
        Expr::Call(Func::Sqrt, v) => squares(&v[0]),
        Expr::Bin(BinOp::Pow, a, b) if *b == Expr::Num(0.5) => squares(&a),
        Expr::Call(Func::Abs, v) => Some(v),
        _ => None,
    }
}

/// 平方の和 $a^2+b\cdot b+\dots$ の、2 乗する前の並び
fn squares(e: &Expr) -> Option<Vec<Expr>> {
    match e {
        Expr::Bin(BinOp::Add, a, b) => Some([squares(a)?, squares(b)?].concat()),
        Expr::Bin(BinOp::Mul, a, b) if a == b => Some(vec![(**a).clone()]),
        // ‖v‖²
        Expr::Bin(BinOp::Pow, a, b) if **b == Expr::Num(2.0) => match &**a {
            Expr::Call(Func::Sqrt, v) => squares(&v[0]),
            a => Some(vec![a.clone()]),
        },
        _ => None,
    }
}

/// 並びが、どれも `names` の 1 次式（定数の項なし）なら、係数の行列
fn linear_map(items: &[Expr], names: &[String], params: &Params) -> Option<Matrix> {
    let rows = items.iter().map(|e| linear(e, names)).collect::<Option<Vec<_>>>()?;
    let all = rows.concat();
    crate::expand::note_names(&all);
    Matrix::from_items(items.len(), names.len(), &all, params)
}

/// 1 次式の係数
fn linear(e: &Expr, names: &[String]) -> Option<Vec<Expr>> {
    use crate::diff::{add, div, mul, sub};
    let fixed = |e: &Expr| !names.iter().any(|v| e.uses_var(v));
    let each = |a: Vec<Expr>, f: &dyn Fn(Expr) -> Expr| a.into_iter().map(f).collect::<Vec<_>>();
    let both = |a: &Expr, b: &Expr, f: fn(Expr, Expr) -> Expr| Some(linear(a, names)?.into_iter().zip(linear(b, names)?).map(|(a, b)| f(a, b)).collect());
    match e {
        Expr::Num(v) if *v == 0.0 => Some(vec![Expr::Num(0.0); names.len()]),
        Expr::Var(v) => names.iter().position(|n| n == v).map(|k| (0..names.len()).map(|j| Expr::Num((j == k) as u8 as f64)).collect()),
        Expr::Neg(a) => Some(each(linear(a, names)?, &|x| sub(Expr::Num(0.0), x))),
        Expr::Bin(BinOp::Add, a, b) => both(a, b, add),
        Expr::Bin(BinOp::Sub, a, b) => both(a, b, sub),
        Expr::Bin(BinOp::Mul, a, b) if fixed(a) => Some(each(linear(b, names)?, &|x| mul((**a).clone(), x))),
        Expr::Bin(BinOp::Mul, a, b) if fixed(b) => Some(each(linear(a, names)?, &|x| mul(x, (**b).clone()))),
        Expr::Bin(BinOp::Div, a, b) if fixed(b) => Some(each(linear(a, names)?, &|x| div(x, (**b).clone()))),
        _ => None,
    }
}

/// $M^{\mathsf T}M=I$（写しても長さが変わらない）か
fn keeps_length(m: &Matrix) -> bool {
    (0..m.cols).all(|i| (0..m.cols).all(|j| ((0..m.rows).map(|k| m.at(k, i) * m.at(k, j)).sum::<f64>() - (i == j) as u8 as f64).abs() <= 1e-15))
}

/// 条件が単位球面・単位球か
fn ball_of(c: &Conditions, names: &[String], params: &Params) -> Option<Ball> {
    if !c.apart.is_empty() || c.zero.len() + c.least.len() != 1 {
        return None;
    }
    let one = |e: &Expr| *e == Expr::Num(1.0);
    // 長さか、長さの 2 乗（1 と比べるなら同じ）
    let size = |e: &Expr| {
        let v = match e {
            Expr::Call(Func::Sqrt, v) => squares(&v[0]),
            e => squares(e),
        };
        v.and_then(|w| linear_map(&w, names, params)).is_some_and(|m| keeps_length(&m))
    };
    match (c.zero.first(), c.least.first()) {
        (Some(Expr::Bin(BinOp::Sub, a, b)), _) if one(b) && size(a) || one(a) && size(b) => Some(Ball::Sphere),
        // 1 − ‖v‖ ≥ 0
        (None, Some((Expr::Bin(BinOp::Sub, a, b), strict))) if one(a) && size(b) => Some(Ball::Solid(*strict)),
        _ => None,
    }
}

/// 長さを測る式が「行列 × 動くベクトル」なら、その行列の式（絵の呼び名に使う）
fn written(e: &Expr, moving: &[(&str, usize)], parts: &[Vec<String>]) -> Option<Expr> {
    let whole = |v: &Expr| match v {
        Expr::Tuple(items) => items.iter().map(|i| if let Expr::Var(n) = i { Some(n) } else { None }).eq(parts.iter().flatten().map(Some)),
        Expr::Var(n) => moving.len() == 1 && moving[0].0 == n,
        _ => false,
    };
    match e {
        Expr::Op { op, args } if matches!(op.as_str(), "norm" | "lpnorm") => match &args[0] {
            Expr::Bin(BinOp::Mul, m, v) if whole(v) => Some((**m).clone()),
            // A(x, y)
            Expr::Apply { name, primes: 0, args } if crate::expand::is_matrix_name(name) && (whole(&Expr::Tuple(args.clone())) || args.len() == 1 && whole(&args[0])) => Some(Expr::Var(name.clone())),
            _ => None,
        },
        Expr::Apply { .. } => written(&crate::expand::inlined(e)?, moving, parts),
        _ => None,
    }
}

/// 特異値（大きい順。列の数だけ。核の向きは 0）。有理数の行列で階数が落ちていれば、丸めの残りでなく 0
pub(crate) fn stretches(m: &Matrix) -> Vec<f64> {
    let z: Vec<(f64, f64)> = m.a.iter().map(|v| (*v, 0.0)).collect();
    let mut s = fieldnum::matrices::singular_values(m.rows, m.cols, &z);
    if let Some(r) = m.reduce_exact() {
        s.iter_mut().skip(r.pivots.len()).for_each(|v| *v = 0.0);
    }
    s.resize(m.cols, 0.0);
    s
}

/// 単位球の上の $\lVert Av\rVert$ の上限（`up` でなければ下限）を、特異値で。この形でなければ None
pub(super) fn best(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params, up: bool) -> Option<Best> {
    let r = sized(point, cond, names, sizes, params)?;
    let ball = r.ball?;
    let s = stretches(&r.map);
    let k = if up { 0 } else { s.len() - 1 };
    if s.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let axes = r.map.svd().v;
    let attained = match ball {
        Ball::Solid(_) if !up => return None,
        Ball::Solid(true) if s[0] > 0.0 => Tri::Out,
        _ => Tri::In,
    };
    Some(Best { value: s[k], attained, open: false, at: (0..r.map.cols).map(|i| axes.at(i, k)).collect(), exact: true })
}

impl Reading {
    /// 厳密値の道に渡す、上限（下限）の式の行列。単位球の上の長さのときだけ
    pub fn exact(&self, up: bool) -> bool {
        matches!(self.ball, Some(b) if up || !matches!(b, Ball::Solid(_)))
    }

    /// いちばん大きい（`up`）か小さい値と、取る点。ふつうの長さなら特異値で足りるので、ほかのノルムのときに使う
    pub fn extreme(&self, params: &Params, up: bool) -> Option<(f64, Vec<f64>)> {
        let s = Search::new(&self.point, &self.cond, &self.names, &self.sizes, params, up).ok()??;
        let b = s.run()?;
        if b.open || b.attained != Tri::In {
            return None;
        }
        // 反対側でも同じ値なら、初めの 0 でない成分が正のほうに（どの書き方でも同じ向き）
        let back: Vec<f64> = b.at.iter().map(|x| 0.0 - x).collect();
        let length = back.iter().map(|x| x * x).sum::<f64>().sqrt();
        let mut at = b.at;
        if at.iter().find(|x| x.abs() > 1e-9).is_some_and(|x| *x < 0.0) {
            let u: Vec<f64> = back.iter().map(|x| x / length).collect();
            let same = |x: f64, y: f64| (x - y).abs() <= 1e-9 * (1.0 + y.abs());
            if s.edge(&u, &super::lengths()).is_some_and(|t| same(t, length)) && same(s.along(&s.goal, &u, &[length])[0], b.value) {
                at = back;
            }
        }
        Some((b.value, at))
    }

    /// 向き `dirs` の半直線が、条件の形の縁と交わる所までの長さ（交わらなければ NaN）
    pub fn edges(&self, params: &Params, dirs: &[Vec<f64>]) -> Vec<f64> {
        if self.ball.is_some() {
            return vec![1.0; dirs.len()];
        }
        let Ok(Some(s)) = Search::new(&self.point, &self.cond, &self.names, &self.sizes, params, true) else { return vec![f64::NAN; dirs.len()] };
        let ts = super::lengths();
        dirs.iter().map(|u| s.edge(u, &ts).unwrap_or(f64::NAN)).collect()
    }
}

/// 集合 `S`（名前なら、その定義）が式の集合 {点 ∣ 条件} なら読む
pub(crate) fn of_set(s: &SetE, params: &Params) -> Option<Reading> {
    let mut s = s.clone();
    for _ in 0..8 {
        match s {
            SetE::Named(n) => s = crate::expand::set_def(&n)?,
            SetE::Builder { point, cond } if !matches!(point, Expr::Tuple(_)) => return read(&point, &cond, params),
            _ => return None,
        }
    }
    None
}
