//! ベクトルと行列の計算（計画 `docs/plan-math-notation.md` の M6）。展開の段で、成分ごとの式にする。
//!
//! 組 `(a, b, c)` は列ベクトルで、n × 1 の行列と同じものとして扱う（[`Mat::of`]）。計算の結果が n × 1 なら組、
//! 1 × 1 ならスカラーに戻す（[`Mat::into_expr`]）。成分の式は `diff.rs` の作り方（数どうしはその場で計算する）で組む

use crate::diff::{add, div, mul, neg, sub};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 成分に文字のある行列の大きさの上限（6 × 6。行列式・逆行列の式が、大きさの指数で大きくなる）
pub const MAX_SIZE: usize = 6;
/// 成分が全部数の行列の、成分の数の限り。大きさに上限は無いが、これを超えると記憶に入らない（1 つの成分に 100 バイトほど使う）
pub const MOST_ENTRIES: usize = 1 << 22;

/// 行列（成分は展開した後の式。行の順）
#[derive(Debug, Clone)]
pub struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub items: Vec<Expr>,
}

thread_local! {
    /// 大きくなりすぎて断ったべき（行列と指数の鍵、理由）
    static TOO_LARGE: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Mat {
    /// 組（列ベクトル）・行列なら、行列として見る。スカラーは None
    pub fn of(e: &Expr) -> Option<Mat> {
        match e {
            Expr::Tuple(items) => Some(Mat { rows: items.len(), cols: 1, items: items.clone() }),
            Expr::Matrix { rows, cols, items } => Some(Mat { rows: *rows, cols: *cols, items: items.clone() }),
            _ => None,
        }
    }

    /// 式に戻す: 1 × 1 はスカラー、n × 1 は組、ほかは行列
    pub fn into_expr(mut self) -> Expr {
        if self.rows == 1 && self.cols == 1 {
            return self.items.pop().unwrap_or(Expr::Num(0.0));
        }
        if self.cols == 1 {
            return Expr::Tuple(self.items);
        }
        Expr::Matrix { rows: self.rows, cols: self.cols, items: self.items }
    }

    pub fn at(&self, i: usize, j: usize) -> &Expr {
        &self.items[i * self.cols + j]
    }

    /// 列ベクトルか（成分が 2 つ以上）
    pub fn is_vector(&self) -> bool {
        self.cols == 1 && self.rows > 1
    }

    /// 大きさの説明（「2×3 の行列」「3 成分のベクトル」）
    pub fn describe(&self) -> String {
        if self.cols == 1 {
            format!("{} 成分のベクトル", self.rows)
        } else {
            format!("{}×{} の行列", self.rows, self.cols)
        }
    }

    fn map(&self, f: impl Fn(&Expr) -> Expr) -> Mat {
        Mat { rows: self.rows, cols: self.cols, items: self.items.iter().map(f).collect() }
    }

    pub fn identity(n: usize) -> Mat {
        let items = (0..n * n).map(|k| Expr::Num(if k / n == k % n { 1.0 } else { 0.0 })).collect();
        Mat { rows: n, cols: n, items }
    }

    pub fn transpose(&self) -> Mat {
        let mut items = Vec::with_capacity(self.items.len());
        for j in 0..self.cols {
            for i in 0..self.rows {
                items.push(self.at(i, j).clone());
            }
        }
        Mat { rows: self.cols, cols: self.rows, items }
    }

    /// 共役転置
    pub fn dagger(&self) -> Mat {
        self.transpose().map(|e| Expr::Call(Func::Conj, vec![e.clone()]))
    }

    pub fn negated(&self) -> Mat {
        self.map(|e| neg(e.clone()))
    }

    /// 行列の積（列の数と行の数が合わなければエラー）
    pub fn times(&self, o: &Mat) -> Result<Mat, String> {
        if self.cols != o.rows {
            return Err(format!("{}と {}は掛けられません", self.describe(), o.describe()));
        }
        if let Some(m) = self.times_numbers(o) {
            return Ok(m);
        }
        // 1/(i+j) のような式のままの成分は、積の式が大きくなりすぎるときだけ、値を小数にしてから掛ける
        let size = self.node_count().saturating_mul(o.cols).saturating_add(o.node_count().saturating_mul(self.rows));
        if size > super::MAX_NODES / 4 && self.rows.max(self.cols).max(o.cols) > MAX_SIZE {
            if let Some(m) = self.decimals().zip(o.decimals()).and_then(|(a, b)| a.times_numbers(&b)) {
                return Ok(m);
            }
        }
        crate::effort::pay(size as u64)?;
        let mut items = Vec::with_capacity(self.rows * o.cols);
        for i in 0..self.rows {
            for j in 0..o.cols {
                let mut s = Expr::Num(0.0);
                for k in 0..self.cols {
                    s = add(s, mul(self.at(i, k).clone(), o.at(k, j).clone()));
                }
                items.push(s);
            }
        }
        Ok(Mat { rows: self.rows, cols: o.cols, items })
    }

    /// 成分が全部数の積（[`Mat::times`] と同じ足す順・同じ 0 と 1 の扱い）。その場で数にならない所（[`crate::diff::clean`]）があれば None
    fn times_numbers(&self, o: &Mat) -> Option<Mat> {
        let numbers = |m: &Mat| m.items.iter().map(|e| if let Expr::Num(v) = e { Some(*v) } else { None }).collect::<Option<Vec<f64>>>();
        let (a, b) = (numbers(self)?, numbers(&o.transpose())?);
        let mut items = Vec::with_capacity(self.rows * o.cols);
        for u in a.chunks(self.cols) {
            for v in b.chunks(o.rows) {
                let mut s = 0.0;
                for (&x, &y) in u.iter().zip(v) {
                    let t = x * y;
                    if !crate::diff::clean(x, y, t) || !crate::diff::clean(s, t, s + t) {
                        return None;
                    }
                    s += t;
                }
                items.push(Expr::Num(s));
            }
        }
        Some(Mat { rows: self.rows, cols: o.cols, items })
    }

    /// 文字の無い成分を小数の値に。実数の値にならない成分があれば None
    fn decimals(&self) -> Option<Mat> {
        let none = crate::eval::Params::new();
        Some(Mat { rows: self.rows, cols: self.cols, items: self.items.iter().map(|e| settled_number(e, &none)).collect::<Option<_>>()? })
    }

    fn square(&self, what: &str) -> Result<usize, String> {
        if self.rows != self.cols {
            return Err(format!("{what}は正方行列で使えます（{}です）", self.describe()));
        }
        Ok(self.rows)
    }

    /// 行列式（余因子展開。下の行から、使う列の組ごとに小行列式を覚えておく）。
    /// 成分が全部、有限桁の小数なら正確に計算する（[`crate::linalg::exact_det`]。#123）
    pub fn det(&self) -> Result<Expr, String> {
        let n = self.square("行列式")?;
        let numbers: Option<Vec<f64>> = self.items.iter().map(|e| if let Expr::Num(v) = e { Some(*v) } else { None }).collect();
        if let Some(v) = numbers.and_then(|a| crate::linalg::exact_det(&a, n)) {
            return Ok(Expr::Num(v));
        }
        if n > MAX_SIZE {
            return self.numbers(&[], n)?.sure_det().map(Expr::Num);
        }
        Ok(minors(self, &(0..n).collect::<Vec<_>>(), &(0..n).collect::<Vec<_>>()))
    }

    pub fn trace(&self) -> Result<Expr, String> {
        let n = self.square("トレース")?;
        Ok((0..n).fold(Expr::Num(0.0), |s, k| add(s, self.at(k, k).clone())))
    }

    /// 逆行列（余因子行列の転置を行列式で割る）
    pub fn inverse(&self) -> Result<Mat, String> {
        let n = self.square("逆行列")?;
        if n > MAX_SIZE {
            return self.inverse_numbers(n);
        }
        let d = self.det()?;
        if matches!(d, Expr::Num(v) if v.abs() < 1e-300) {
            return Err("行列式が 0 なので、逆行列はありません".into());
        }
        if n == 1 {
            return Ok(Mat { rows: 1, cols: 1, items: vec![div(Expr::Num(1.0), d)] });
        }
        let all: Vec<usize> = (0..n).collect();
        let without = |k: usize| all.iter().copied().filter(|&x| x != k).collect::<Vec<_>>();
        let mut items = Vec::with_capacity(n * n);
        for i in 0..n {
            for j in 0..n {
                // 逆行列の (i, j) 成分 = (j, i) の余因子 / det
                let c = minors(self, &without(j), &without(i));
                let c = if (i + j) % 2 == 0 { c } else { neg(c) };
                items.push(div(c, d.clone()));
            }
        }
        Ok(Mat { rows: n, cols: n, items })
    }

    /// 大きい数の行列の逆行列（掃き出し）
    fn inverse_numbers(&self, n: usize) -> Result<Mat, String> {
        let wide = self.numbers(&Mat::identity(n).items, 2 * n)?;
        let exact = wide.reduce_exact();
        let sure = exact.is_some();
        let red = exact.unwrap_or_else(|| wide.reduce(n));
        if red.pivots.iter().filter(|p| **p < n).count() < n {
            return Err(if sure { "行列式が 0 なので、逆行列はありません" } else { "行列式が 0 に近すぎて、逆行列を数値では決められません" }.into());
        }
        Ok(Mat { rows: n, cols: n, items: (0..n * n).map(|k| Expr::Num(red.rref.at(k / n, n + k % n))).collect() })
    }

    /// 余因子行列の転置 adj（$A\operatorname{adj}(A)=\det(A)I$。$\det A=0$ でもある）
    pub fn adjugate(&self) -> Result<Mat, String> {
        let n = self.square("余因子行列")?;
        if n > MAX_SIZE + 2 {
            return Err(format!("{n}×{n} の余因子行列は、計算が大きすぎます"));
        }
        let without = |k: usize| (0..n).filter(|&x| x != k).collect::<Vec<_>>();
        let items = (0..n * n)
            .map(|k| {
                let (i, j) = (k / n, k % n);
                let c = minors(self, &without(j), &without(i));
                if (i + j) % 2 == 0 { c } else { neg(c) }
            })
            .collect();
        Ok(Mat { rows: n, cols: n, items })
    }

    /// べき（負は逆行列のべき）。繰り返し 2 乗で掛ける。成分が数なら何乗でもよく、文字があれば式の大きさで止める
    pub fn power(&self, k: i64, max_nodes: usize) -> Result<Mat, String> {
        // 大きくなりすぎたべきは、行のたくさんの段が同じものを聞くので、断ったことを覚えておく
        let key = (k.unsigned_abs() > 64).then(|| crate::timing::digest(&[&self.rows, &self.items, &k, &max_nodes]));
        if let Some(why) = key.as_ref().and_then(|key| TOO_LARGE.with(|t| t.borrow().iter().find(|x| x.0 == *key).map(|x| x.1.clone()))) {
            return Err(why);
        }
        let out = self.power_read(k, max_nodes);
        if let (Some(key), Err(why)) = (key, &out) {
            if !crate::effort::over() {
                TOO_LARGE.with(|t| {
                    let mut t = t.borrow_mut();
                    if t.len() >= 8 {
                        t.remove(0);
                    }
                    t.push((key, why.clone()));
                });
            }
        }
        out
    }

    fn power_read(&self, k: i64, max_nodes: usize) -> Result<Mat, String> {
        let n = self.square("行列のべき")?;
        let mut base = if k < 0 { self.inverse()? } else { self.clone() };
        let mut out = Mat::identity(n);
        let mut e = k.unsigned_abs();
        while e > 0 {
            if e & 1 == 1 {
                out = out.times(&base)?;
            }
            e >>= 1;
            if e > 0 {
                base = base.times(&base)?;
            }
            if out.node_count() > max_nodes || base.node_count() > max_nodes {
                return Err("行列のべきの式が大きくなりすぎます（べきを小さくするか、成分を数にしてください）".into());
            }
        }
        Ok(out)
    }

    /// 成分が全部、文字の無い式か
    fn plain(&self) -> bool {
        let mut names = Vec::new();
        self.items.iter().for_each(|e| e.collect_vars(&mut names));
        names.is_empty()
    }

    /// 大きさの上限（文字のある行列と、数の行列で別）を確かめる。大きい行列の成分のスライダーは、今の値を入れて数にする
    pub fn checked(mut self) -> Result<Mat, String> {
        if self.rows.max(self.cols) > MAX_SIZE {
            check_numbers(self.rows, self.cols)?;
            if !self.plain() {
                self.put_sliders();
            }
            if !self.plain() {
                return Err(format!("成分に文字のある行列は {MAX_SIZE}×{MAX_SIZE} までにしてください（{}×{} です）", self.rows, self.cols));
            }
        }
        Ok(self)
    }

    /// 成分がスライダーだけで決まるなら、今の値での数に（座標・決めていない文字が残る成分があれば、何もしない）
    fn put_sliders(&mut self) {
        let sliders = super::sliders();
        let mut names = Vec::new();
        self.items.iter().for_each(|e| e.collect_vars(&mut names));
        names.sort_unstable();
        names.dedup();
        if !names.iter().all(|n| sliders.contains_key(n)) {
            return;
        }
        if let Some(items) = self.items.iter().map(|e| settled_number(e, &sliders)).collect() {
            self.items = items;
            super::note_params(&names);
        }
    }

    /// 大きい数の行列（[`MAX_SIZE`] を超えるもの）を、小数と（分かれば）分数の行列に
    fn numbers(&self, extra: &[Expr], cols: usize) -> Result<crate::linalg::Matrix, String> {
        let items: Vec<Expr> = if extra.is_empty() { self.items.clone() } else { (0..self.rows).flat_map(|i| self.items[i * self.cols..(i + 1) * self.cols].iter().chain(&extra[i * (cols - self.cols)..(i + 1) * (cols - self.cols)]).cloned().collect::<Vec<_>>()).collect() };
        crate::linalg::Matrix::from_items(self.rows, cols, &items, &crate::eval::Params::new()).ok_or_else(|| format!("成分が実数の数でない {}×{} の行列は、計算が大きすぎます", self.rows, self.cols))
    }

    pub fn node_count(&self) -> usize {
        self.items.iter().map(Expr::node_count).sum()
    }
}

/// スライダー `sliders` の今の値での、式の実数の値
fn settled_number(e: &Expr, sliders: &crate::eval::Params) -> Option<Expr> {
    if matches!(e, Expr::Num(_)) {
        return Some(e.clone());
    }
    let p = crate::eval::Program::compile_with(e, &[], sliders).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    (out[0].im == 0.0 && out[0].re.is_finite()).then_some(Expr::Num(out[0].re))
}

/// 行 `rows`・列 `cols` を残した小行列式（余因子展開）
fn minors(m: &Mat, rows: &[usize], cols: &[usize]) -> Expr {
    // 使う列の組（ビットの並び）ごとに、「下から何行分」の小行列式を覚える
    fn go(m: &Mat, rows: &[usize], mask: u32, cols: &[usize], memo: &mut std::collections::HashMap<u32, Expr>) -> Expr {
        let Some((&row, rest)) = rows.split_first() else { return Expr::Num(1.0) };
        if let Some(e) = memo.get(&mask) {
            return e.clone();
        }
        let mut s = Expr::Num(0.0);
        let mut sign = true;
        for (k, &c) in cols.iter().enumerate() {
            if mask & (1 << k) == 0 {
                continue;
            }
            let a = m.at(row, c).clone();
            // 0 の成分は、小行列式を作らない
            if !matches!(a, Expr::Num(v) if v == 0.0) {
                let t = mul(a, go(m, rest, mask & !(1 << k), cols, memo));
                s = if sign { add(s, t) } else { sub(s, t) };
            }
            sign = !sign;
        }
        memo.insert(mask, s.clone());
        s
    }
    let mut memo = std::collections::HashMap::new();
    go(m, rows, (1u32 << cols.len()) - 1, cols, &mut memo)
}

/// 紙の上で縦のベクトルを横に書いた $(a,b)^{\mathsf T}$ なら、その組 $(a,b)$（成分 2 つ以上を、その場に書いたものだけ）。
///
/// 組は縦のベクトルと読むので、ふつう $(a,b)^{\mathsf T}$ は 1×2 の行列。ただし 2 列の行列の右に掛けた $M(a,b)^{\mathsf T}$ は、
/// そう読むと積にならず、縦のベクトルの意味しかない。名前の付いた $v$ の $Mv^{\mathsf T}$ は、縦か横かが決まっているので、誤りのまま
pub(crate) fn stood(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Bin(BinOp::Pow, t, k) if matches!(&**k, Expr::Var(k) if k == "T") => Some(&**t),
        Expr::Op { op, args } if op == "transpose" => args.first(),
        _ => None,
    }
    .filter(|t| matches!(t, Expr::Tuple(v) if v.len() > 1))
}

/// ベクトルの大きさ √(Σ |cᵢ|²)。実数の成分は √(Σ cᵢ²)（微分できる形）、i のある成分は絶対値の 2 乗
pub fn norm(items: &[Expr]) -> Expr {
    let s = items.iter().fold(Expr::Num(0.0), |s, c| {
        let c = if crate::parser::uses_i(c) { Expr::Call(Func::Abs, vec![c.clone()]) } else { c.clone() };
        add(s, mul(c.clone(), c))
    });
    Expr::Call(Func::Sqrt, vec![s])
}

/// 内積 Σ uᵢ vᵢ
pub fn dot(u: &[Expr], v: &[Expr]) -> Result<Expr, String> {
    if u.len() != v.len() {
        return Err(format!("{} 成分と {} 成分のベクトルの内積は計算できません", u.len(), v.len()));
    }
    Ok(u.iter().zip(v).fold(Expr::Num(0.0), |s, (a, b)| add(s, mul(a.clone(), b.clone()))))
}

/// 外積（3 成分ならベクトル、2 成分ならスカラー u₁v₂ − u₂v₁）
pub fn cross(u: &[Expr], v: &[Expr]) -> Result<Expr, String> {
    let m = |a: &Expr, b: &Expr| mul(a.clone(), b.clone());
    match (u, v) {
        ([a1, a2, a3], [b1, b2, b3]) => Ok(Expr::Tuple(vec![sub(m(a2, b3), m(a3, b2)), sub(m(a3, b1), m(a1, b3)), sub(m(a1, b2), m(a2, b1))])),
        ([a1, a2], [b1, b2]) => Ok(sub(m(a1, b2), m(a2, b1))),
        _ => Err(format!("外積は 3 成分（か 2 成分）のベクトルどうしで使えます（{} 成分と {} 成分）", u.len(), v.len())),
    }
}

/// ベクトル・行列の 2 項の演算（べき以外）。どちらもスカラーなら None（ふつうの演算）。リストとの演算も None（後でリストを開く）
pub fn binary(op: BinOp, a: &Expr, b: &Expr) -> Result<Option<Expr>, String> {
    use super::units;
    match (Mat::of(a).is_some(), Mat::of(b).is_some()) {
        (true, true) | (false, false) => return settled_binary(op, a, b),
        _ => {}
    }
    // 大きさを書かない 1・E_{ij}（文書 37 の LN1）
    if units::mentions(a) || units::mentions(b) {
        if let Some(v) = units::joined(op, a, b) {
            return v.map(Some);
        }
    }
    // I + O・(I + I)A のような、I・O の混じった式は、今までの読みで読めないときだけ
    match settled_binary(op, a, b) {
        Err(why) if written(a, &["I", "E", "O"]) || written(b, &["I", "E", "O"]) => units::joined(op, a, b).unwrap_or(Err(why)).map(Some),
        v => v,
    }
}

/// [`binary`] の、大きさの決まった行列の計算
pub(super) fn settled_binary(op: BinOp, a: &Expr, b: &Expr) -> Result<Option<Expr>, String> {
    let bin = |x: Expr, y: Expr| Expr::Bin(op, Box::new(x), Box::new(y));
    Ok(Some(match (Mat::of(a), Mat::of(b)) {
        (None, None) => return Ok(None),
        (Some(u), Some(v)) => match op {
            BinOp::Add | BinOp::Sub => {
                if (u.rows, u.cols) != (v.rows, v.cols) {
                    return Err(format!("{}と {}は、足し算・引き算ができません", u.describe(), v.describe()));
                }
                Mat { rows: u.rows, cols: u.cols, items: u.items.iter().zip(&v.items).map(|(x, y)| bin(x.clone(), y.clone())).collect() }.into_expr()
            }
            // ベクトルどうしを並べて書いたもの・`·` は内積
            BinOp::Mul if u.cols == 1 && v.cols == 1 => {
                if u.rows != v.rows {
                    return Err(format!("{} 成分と {} 成分のベクトルは計算できません", u.rows, v.rows));
                }
                dot(&u.items, &v.items)?
            }
            // 組 × 正方行列は、組を横の並びと読む（分布を進める πP^n。文書 30 の DF11。縦のままでは掛けられない）
            BinOp::Mul if u.is_vector() && u.rows == v.rows && v.rows == v.cols => {
                crate::expand::add_note("行列の左の組は、横の並び（行ベクトル）として掛けました");
                // 答えも組のまま（続けて掛けられ、点として描ける）
                u.transpose().times(&v)?.transpose().into_expr()
            }
            BinOp::Mul => u.times(&v)?.into_expr(),
            BinOp::Div => return Err("行列・ベクトルでは割れません（逆行列 A^(-1) を掛けてください）".into()),
            BinOp::Pow => return Err("行列・ベクトルのべきの指数は、整数にしてください".into()),
        },
        (Some(u), None) if !matches!(b, Expr::List(..)) => match op {
            // 単位行列との積 AI・零行列との和 A + O（I・O を決めていないとき。文書 35 の DT2）
            BinOp::Mul if written(b, &["I", "E"]) => match identity_multiple(b) {
                Some(Expr::Num(1.0)) => u.into_expr(),
                Some(c) => u.map(|x| mul(x.clone(), c.clone())).into_expr(),
                None => return Err(format!("{}に、単位行列 I の入った式は掛けられません", u.describe())),
            },
            BinOp::Add | BinOp::Sub if matches!(b, Expr::Var(n) if n == "O") && written(b, &["O"]) => u.into_expr(),
            // 零行列との積 AO（正方の O）
            BinOp::Mul if matches!(b, Expr::Var(n) if n == "O") && written(b, &["O"]) => u.map(|_| Expr::Num(0.0)).into_expr(),
            BinOp::Mul | BinOp::Div => u.map(|x| bin(x.clone(), b.clone())).into_expr(),
            // 単位行列 I（E）の倍との足し算・引き算: A − 3I・A − λE
            BinOp::Add | BinOp::Sub if u.rows == u.cols && identity_multiple(b).is_some() => {
                let c = identity_multiple(b).unwrap_or(Expr::Num(0.0));
                with_diagonal(&u, |x| bin(x.clone(), c.clone()))
            }
            _ => return Err(format!("{}とスカラーは、掛け算・割り算だけが使えます（単位行列は I か E: A − 3I）", u.describe())),
        },
        (None, Some(v)) if !matches!(a, Expr::List(..)) => match op {
            BinOp::Mul if written(a, &["I", "E"]) => match identity_multiple(a) {
                Some(Expr::Num(1.0)) => v.into_expr(),
                Some(c) => v.map(|x| mul(c.clone(), x.clone())).into_expr(),
                None => return Err(format!("単位行列 I の入った式は、{}に掛けられません", v.describe())),
            },
            BinOp::Add if matches!(a, Expr::Var(n) if n == "O") && written(a, &["O"]) => v.into_expr(),
            BinOp::Sub if matches!(a, Expr::Var(n) if n == "O") && written(a, &["O"]) => v.negated().into_expr(),
            BinOp::Mul if matches!(a, Expr::Var(n) if n == "O") && written(a, &["O"]) => v.map(|_| Expr::Num(0.0)).into_expr(),
            BinOp::Mul => v.map(|x| bin(a.clone(), x.clone())).into_expr(),
            BinOp::Div => return Err("行列・ベクトルでは割れません（逆行列 A^(-1) を掛けてください）".into()),
            // λI − A・3E + A
            BinOp::Add | BinOp::Sub if v.rows == v.cols && identity_multiple(a).is_some() => {
                let c = identity_multiple(a).unwrap_or(Expr::Num(0.0));
                let negated = if op == BinOp::Sub { v.map(|x| crate::diff::neg(x.clone())) } else { v };
                with_diagonal(&negated, |x| add(c.clone(), x.clone()))
            }
            _ => return Err(format!("スカラーと{}は、掛け算だけが使えます（単位行列は I か E: 3I − A）", v.describe())),
        },
        _ => return Ok(None),
    }))
}

/// 式が、決めていない（定義にもスライダーにも無い）名前 `names` のどれかを使うか
fn written(e: &Expr, names: &[&str]) -> bool {
    names.iter().any(|n| e.uses_var(n) && crate::views::matrix_words::free(n))
}

/// 単位行列の名前（I・E。定義・パラメータに無いときだけ、行列との足し算・引き算で単位行列として読む）
const IDENTITY: [&str; 2] = ["I", "E"];

/// 式が単位行列の何倍か（I・3I・λI・−2E・I/2）。単位行列を含まない・ほかの形なら None
pub(crate) fn identity_multiple(e: &Expr) -> Option<Expr> {
    let is_id = |e: &Expr| matches!(e, Expr::Var(n) if IDENTITY.contains(&n.as_str()));
    let no_id = |e: &Expr| !IDENTITY.iter().any(|n| e.uses_var(n));
    match e {
        e if is_id(e) => Some(Expr::Num(1.0)),
        Expr::Neg(x) => identity_multiple(x).map(crate::diff::neg),
        Expr::Bin(BinOp::Mul, x, y) if is_id(y) && no_id(x) => Some((**x).clone()),
        Expr::Bin(BinOp::Mul, x, y) if is_id(x) && no_id(y) => Some((**y).clone()),
        Expr::Bin(BinOp::Mul, x, y) if no_id(x) => identity_multiple(y).map(|c| mul((**x).clone(), c)),
        Expr::Bin(BinOp::Div, x, y) if no_id(y) => identity_multiple(x).map(|c| Expr::Bin(BinOp::Div, Box::new(c), y.clone())),
        _ => None,
    }
}

/// 正方行列 m の対角成分だけを f で変えたもの
fn with_diagonal(m: &Mat, f: impl Fn(&Expr) -> Expr) -> Expr {
    let items = m.items.iter().enumerate().map(|(k, x)| if k / m.cols == k % m.cols { f(x) } else { x.clone() }).collect();
    Mat { rows: m.rows, cols: m.cols, items }.into_expr()
}

/// 数の行列が記憶に入るか
pub fn check_numbers(rows: usize, cols: usize) -> Result<(), String> {
    if rows.saturating_mul(cols) > MOST_ENTRIES {
        return Err(format!("行列が大きすぎて、記憶に入りません（{rows}×{cols}。成分は {} 個までです）", crate::primes::grouped(MOST_ENTRIES as u64)));
    }
    Ok(())
}

/// 大きさの上限（6 × 6）を確かめる
pub fn check_size(rows: usize, cols: usize) -> Result<(), String> {
    if rows > MAX_SIZE || cols > MAX_SIZE {
        return Err(format!("行列は {MAX_SIZE}×{MAX_SIZE} までにしてください（{rows}×{cols} です）"));
    }
    Ok(())
}
