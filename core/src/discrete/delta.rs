//! 下付きの無い $\Delta$・$\nabla$・$E$ の読み分けと、差分の式。
//!
//! **見分けはここ 1 か所**（[`subject`]）: 番号の文字 $n,k,m,i,j$ が引数で、$x,y,z$ が無い式・数列の項 $a_n$ なら差分、座標の関数なら今までどおり
//! ラプラシアン・勾配。文字 1 つだけの $\Delta x$・$\Delta t$・$\Delta n$ は「幅」の名前なので、差分にしない（Σ の番号 $\sum_k\Delta k$ は今までどおり差分）。
//!
//! 差分は、番号をずらした項の和 $\Delta^kf(n)=\sum_{j=0}^k(-1)^{k-j}\binom kjf(n+j)$ に書き直す。数列（漸化式も）・決めた関数・式のどれでも、
//! 番号に $n+j$ を入れるだけなので、同じ道で計算できる。
//!
//! 積 $\Delta f(k)\,g(k)$ の Δ は、すぐ後ろの関数・数列の項だけに掛かる（教科書の部分和分 $\sum f\,\Delta g=[fg]-\sum\Delta f\,Eg$ の書き方）。
//! すぐ後ろが数・べき $\Delta k^22^k$ なら、今までどおり直後の項の全体に掛かる

use super::{bin, literal, num, reading, tex, var};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 番号の文字（i は、番号にする Σ の外では虚数単位なので、ここには来ない）
const INDEX: [&str; 5] = ["n", "k", "m", "i", "j"];
const XYZ: [&str; 3] = ["x", "y", "z"];

/// ずらす相手
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Subject {
    /// 番号の文字の式（文字をずらす）
    Index(String),
    /// 引数が番号でない 1 点の値 $\Delta f(3)$・$\Delta^kf(0)$・$\Delta a_5$: 関数・数列の引数をずらす
    Point,
}

/// 差分の種類
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Forward,
    Backward,
    Shift,
}

impl Kind {
    fn sign(self) -> &'static str {
        match self {
            Kind::Forward => r"\Delta",
            Kind::Backward => r"\nabla",
            Kind::Shift => "E",
        }
    }
}

/// 自由な文字（定義した関数・値の名前は除く）
fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 数列（番号で決めた並び）の名前か。定義の行を読んでいる途中（表がまだ無い）でも、行の文から分かる
fn sequence(name: &str) -> bool {
    super::written_sequence(name) || crate::expand::current_defs().seq(name).is_some()
}

/// 関数の仮引数の文字
fn formals(name: &str) -> Option<Vec<String>> {
    super::written_arguments(name).or_else(|| match crate::expand::current_defs().get(name) {
        Some(Def::Function { args, .. }) => Some(args.clone()),
        _ => None,
    })
}

/// 引数が 1 つの関数の、引数の文字
fn argument(name: &str) -> Option<String> {
    formals(name).and_then(|a| <[String; 1]>::try_from(a).ok()).map(|[a]| a)
}

/// `a5` のような、番号が名前に付いた数列の項
pub(crate) fn numbered(e: &Expr) -> Option<(String, f64)> {
    let Expr::Var(v) = e else { return None };
    let (h, d) = crate::expand::split_subscript(v)?;
    (sequence(h) && !crate::expand::is_slider(v)).then(|| Some((h.to_string(), d.parse().ok()?))).flatten()
}

/// 数列の項・点の列 $p_n$ が入っているか
fn has_term(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Index { .. }) || numbered(e).is_some());
        None
    });
    found.get()
}

/// 相手を見分ける。差分でなければ Ok(None)。`forced` は、階数を書いた $\Delta^kf(0)$（引数が 1 つの関数の 1 点の値なら、引数の名前が何でも差分）
pub(crate) fn subject(e: &Expr, forced: bool) -> Result<Option<Subject>, String> {
    if matches!(e, Expr::Var(_)) {
        return Ok(numbered(e).map(|_| Subject::Point));
    }
    // 番号が 2 つの格子の値 u_{i,j} は、どちらの向きの差分か決まらない
    if matches!(e, Expr::Index { index, .. } if matches!(**index, Expr::Tuple(_))) {
        return Ok(None);
    }
    // 仮引数が番号の文字の関数 f(n)=…・f(n,k)=… か、引数が 1 つの関数だけ。勾配降下の ∇f(p_n) は点 p_n での勾配、
    // f(x,y)=… の ∇f(m,n) も点での勾配（関数や点を渡す定義は、点の成分にこういう文字を使う）
    if let Expr::Apply { name, args, .. } = e {
        let formals = formals(name).unwrap_or_default();
        if !formals.iter().any(|a| INDEX.contains(&a.as_str())) && (formals.len() != 1 || args.len() != 1 || args.iter().any(has_term)) {
            return Ok(None);
        }
    }
    let own = letters(e);
    let slider = |v: &str| crate::expand::is_slider(v);
    if own.iter().any(|v| XYZ.contains(&v.as_str()) && !slider(v)) {
        return Ok(None);
    }
    let found: Vec<&String> = own.iter().filter(|v| INDEX.contains(&v.as_str())).collect();
    // 二項係数の k のように、番号がいくつもあれば、すぐ後ろの項の引数の番号
    let inner: Vec<&String> = match e {
        Expr::Index { index, .. } => found.iter().copied().filter(|v| index.uses_var(v)).collect(),
        Expr::Apply { args, .. } => found.iter().copied().filter(|v| args.iter().any(|a| a.uses_var(v))).collect(),
        _ => found.clone(),
    };
    match (e, inner.as_slice()) {
        (_, [one]) => return Ok(Some(Subject::Index((*one).clone()))),
        (Expr::Index { name, .. }, _) if !sequence(name) => return Ok(None),
        (_, [a, b, ..]) => return Err(format!("番号の文字が {a} と {b} の 2 つあるので、どちらの差分か決まりません（Δ_{{{a}}} のように、差分をとる番号を下に書いてください）")),
        _ => {}
    }
    Ok(match e {
        Expr::Index { name, index } if sequence(name) && !matches!(**index, Expr::Tuple(_)) => Some(Subject::Point),
        Expr::Apply { name, primes: 0, args } if args.len() == 1 => argument(name).filter(|a| forced || INDEX.contains(&a.as_str())).map(|_| Subject::Point),
        _ => None,
    })
}

/// 番号（か引数）を `by` だけずらした項
fn shifted(e: &Expr, s: &Subject, by: &Expr) -> Expr {
    let moved = |p: &Expr| match (literal(p), literal(by)) {
        (Some(a), Some(b)) => num(a + b),
        (_, Some(0.0)) => p.clone(),
        (_, Some(b)) if b < 0.0 => bin(BinOp::Sub, p.clone(), num(-b)),
        _ => bin(BinOp::Add, p.clone(), by.clone()),
    };
    match s {
        Subject::Index(n) => super::put(e, n, &moved(&var(n))),
        Subject::Point => {
            if let Some((name, k)) = numbered(e) {
                return Expr::Index { name, index: Box::new(moved(&num(k))) };
            }
            match e {
                Expr::Index { name, index } => Expr::Index { name: name.clone(), index: Box::new(moved(index)) },
                Expr::Apply { name, primes, args } => Expr::Apply { name: name.clone(), primes: *primes, args: args.iter().map(moved).collect() },
                e => e.clone(),
            }
        }
    }
}

/// 階数をまとめて項を並べる上限（これより大きい階数・文字の階数は Σ の節にする）
const LISTED: f64 = 8.0;

/// `kind` の `order` 階を `e` に掛けた式
pub(crate) fn apply(kind: Kind, order: &Expr, e: &Expr, s: &Subject) -> Result<Expr, String> {
    let k = literal(order);
    if k.is_some_and(|k| k < 0.0 || k.fract() != 0.0) {
        return Err(format!("{} の右上の階数は、0 以上の整数にしてください", if kind == Kind::Shift { "E" } else if kind == Kind::Forward { "Δ" } else { "∇" }));
    }
    note(kind, order, e, s);
    if kind == Kind::Shift {
        return Ok(shifted(e, s, order));
    }
    let back = kind == Kind::Backward;
    let term = |j: &Expr| shifted(e, s, &if back { Expr::Neg(Box::new(j.clone())) } else { j.clone() });
    match k {
        Some(k) if k <= LISTED => {
            // Δ は f(n+k) から、∇ は f(n) から、符号を変えながら並べる
            let mut binom = 1.0;
            let mut out: Option<Expr> = None;
            for r in 0..=k as i64 {
                let at = if back { -r as f64 } else { k - r as f64 };
                let t = shifted(e, s, &num(at));
                let t = if binom == 1.0 { t } else { bin(BinOp::Mul, num(binom), t) };
                out = Some(match out {
                    None => t,
                    Some(o) => bin(if r % 2 == 0 { BinOp::Add } else { BinOp::Sub }, o, t),
                });
                binom = binom * (k - r as f64) / (r + 1) as f64;
            }
            Ok(out.unwrap_or_else(|| e.clone()))
        }
        _ => {
            // Σ_{j=0}^{k} (−1)^{k−j} C(k, j) f(n + j)（∇ は (−1)^j と f(n − j)）
            let j = "j′";
            let power = if back { var(j) } else { bin(BinOp::Sub, order.clone(), var(j)) };
            let sign = bin(BinOp::Pow, num(-1.0), power);
            let choose = Expr::Call(Func::NCr, vec![order.clone(), var(j)]);
            let body = bin(BinOp::Mul, bin(BinOp::Mul, sign, choose), term(&var(j)));
            Ok(Expr::Binder { op: "sum".into(), var: j.into(), args: vec![Expr::Num(0.0), order.clone()], body: Box::new(body) })
        }
    }
}

/// 差分に読んだことを書く
fn note(kind: Kind, order: &Expr, e: &Expr, s: &Subject) {
    let sign = kind.sign();
    let one = num(1.0);
    // 1 点の値は、番号 n の形で書く（番号を並べた図で、点ごとに別の文にしない）
    let general = match (s, e, numbered(e)) {
        (Subject::Point, _, Some((name, _))) => Expr::Index { name, index: Box::new(var("n")) },
        (Subject::Point, Expr::Index { name, .. }, _) => Expr::Index { name: name.clone(), index: Box::new(var("n")) },
        (Subject::Point, Expr::Apply { name, primes, .. }, _) => Expr::Apply { name: name.clone(), primes: *primes, args: vec![var("n")] },
        _ => e.clone(),
    };
    let e = &general;
    let (here, next, before) = (tex(e), tex(&shifted(e, s, &one)), tex(&shifted(e, s, &num(-1.0))));
    let what = match kind {
        Kind::Forward => format!(r"\text{{を差分}}\ {next}-{here}"),
        Kind::Backward => format!(r"\text{{を後退差分}}\ {here}-{before}"),
        Kind::Shift => format!(r"\text{{を番号を 1 つ進めた}}\ {next}"),
    };
    let times = if literal(order) == Some(1.0) { String::new() } else { format!(r"\text{{（それを}}\ {}\ \text{{回）}}", tex(order)) };
    let about = match s {
        Subject::Index(n) => format!(r"\text{{（番号}}\ {}\ \text{{の式なので）}}", tex(&var(n))),
        Subject::Point => String::new(),
    };
    reading(format!(r"{sign}\ {what}{times}\ \text{{と読みました}}{about}"));
}

/// 座標の関数の Δ・∇ に読んだことを書く
pub(crate) fn note_laplacian() {
    reading(r"\Delta\ \text{を、座標}\ x,y,z\ \text{の 2 階微分の和（ラプラシアン）と読みました。番号}\ n,k\ \text{の式なら差分です}".into());
}

/// すぐ後ろの関数・数列の項と、残りの積 $\Delta f(k)\,g(k)$ に分ける。頭が関数・数列の項でなければ、全体
pub(crate) fn split(e: &Expr) -> (Expr, Box<dyn Fn(Expr) -> Expr>) {
    match e {
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let (first, wrap) = split(a);
            if !matches!(first, Expr::Apply { .. } | Expr::Index { .. }) && numbered(&first).is_none() {
                return (e.clone(), Box::new(|e| e));
            }
            let (op, b) = (*op, (**b).clone());
            (first, Box::new(move |f| bin(op, wrap(f), b.clone())))
        }
        e => (e.clone(), Box::new(|e| e)),
    }
}

/// $\Delta$・$\nabla$ を掛けた項 `body` を差分に直した式。座標の関数なら None（今までのラプラシアン・勾配）
pub(crate) fn difference(kind: Kind, order: &Expr, body: &Expr, forced: bool) -> Result<Option<Expr>, String> {
    let (first, wrap) = split(body);
    let Some(s) = subject(&first, forced)? else { return Ok(None) };
    Ok(Some(wrap(apply(kind, order, &first, &s)?)))
}

/// Σ・Π の番号 `index` を変数にした $\Delta f(n)$（`parser.rs` の Σ から。番号の文字は何でもよい）
pub(crate) fn over_index(f: &Expr, index: &str) -> Option<Expr> {
    if !f.uses_var(index) || XYZ.iter().any(|v| f.uses_var(v)) {
        return None;
    }
    let s = Subject::Index(index.into());
    let (first, wrap) = split(f);
    let (first, wrap) = if first.uses_var(index) { (first, wrap) } else { (f.clone(), Box::new(|e| e) as Box<dyn Fn(Expr) -> Expr>) };
    apply(Kind::Forward, &num(1.0), &first, &s).ok().map(wrap)
}

/// 下降階乗 $x^{\underline k}$・上昇階乗 $x^{\overline k}$。階数が数なら、かけ算を並べる（負の下降階乗は $\frac1{(x+1)\cdots(x+k)}$）
pub(crate) fn factorial_power(base: Expr, k: Expr, falling: bool) -> Result<Expr, String> {
    let (b, kt) = (super::tex_factor(&base), tex(&k));
    let (mark, word, step) = if falling { (r"\underline", "下降階乗", "-") } else { (r"\overline", "上昇階乗", "+") };
    reading(format!(r"{b}^{{{mark}{{{kt}}}}}\ \text{{を{word}}}\ {b}({b}{step}1)\cdots\ \text{{（}}{kt}\ \text{{個の積）と読みました}}"));
    let at = |j: f64| if j == 0.0 { base.clone() } else { bin(if j > 0.0 { BinOp::Add } else { BinOp::Sub }, base.clone(), num(j.abs())) };
    match literal(&k) {
        Some(n) if n.fract() != 0.0 => Err(format!("{word}の階数は、整数にしてください")),
        Some(n) if n.abs() <= 64.0 => {
            let product = |js: Vec<f64>| js.into_iter().map(at).reduce(|a, b| bin(BinOp::Mul, a, b)).unwrap_or(Expr::Num(1.0));
            let dir = if falling { -1.0 } else { 1.0 };
            let count = n.abs() as i64;
            Ok(if n >= 0.0 { product((0..count).map(|j| dir * j as f64).collect()) } else { bin(BinOp::Div, Expr::Num(1.0), product((1..=count).map(|j| -dir * j as f64).collect())) })
        }
        _ => {
            let start = if falling { bin(BinOp::Add, bin(BinOp::Sub, base, k.clone()), Expr::Num(1.0)) } else { base };
            Ok(Expr::Call(Func::Pochhammer, vec![start, k]))
        }
    }
}
