//! 平面から平面への写像を、行の文から読む。面積の倍率・ゆがみは $DF$ から。
//!
//! 複素数の関数 $w = f(z)$ は $f(x + iy)$ を 1 つの式として持つ。微分（[`crate::diff`]）の変数は実数なので、$\bar z$ や $|z|$ を使う
//! 関数も $x$・$y$ で微分できる。微分できない式だけ、差で近似する。

use crate::eval::{as_real, Program};
use crate::parser::{BinOp, Constant, Expr};
use crate::views::{split_args, Row};
use num_complex::Complex64 as C;

/// 命令列の変数の名前（スライダー・定義の名前と重ならないよう、式には書けない名前）
const VARS: [&str; 2] = ["@x", "@y"];

/// 値の組か、複素数の値 1 つ
struct Parts(Vec<Program>);

impl Parts {
    /// 点ごとの $(u, v)$
    fn at(&self, xs: &[f64], ys: &[f64]) -> Vec<[f64; 2]> {
        if let [w] = self.0.as_slice() {
            let mut out = vec![C::new(0.0, 0.0); xs.len()];
            w.eval_batch(&[xs, ys], &mut out);
            return out.into_iter().map(|w| [w.re, w.im]).collect();
        }
        let part = |p: &Program| {
            let mut out = vec![C::new(0.0, 0.0); xs.len()];
            p.eval_batch(&[xs, ys], &mut out);
            out.into_iter().map(as_real).collect::<Vec<_>>()
        };
        part(&self.0[0]).into_iter().zip(part(&self.0[1])).map(|(u, v)| [u, v]).collect()
    }
}

/// $DF = \begin{pmatrix} u_x & u_y \\ v_x & v_y \end{pmatrix}$
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bend(pub [[f64; 2]; 2]);

impl Bend {
    /// 面積の倍率（裏返れば負）
    pub fn det(&self) -> f64 {
        let [[a, b], [c, d]] = self.0;
        a * d - b * c
    }

    /// 半径 1 の円の写した先（楕円）の、長い半径と短い半径
    pub fn axes(&self) -> [f64; 2] {
        let [[a, b], [c, d]] = self.0;
        // 等角の部分（回転と拡大）と、裏返して回す部分の大きさの和と差
        let (p, q) = ((a + d).hypot(c - b) / 2.0, (a - d).hypot(b + c) / 2.0);
        [p + q, (p - q).abs()]
    }

    pub fn apply(&self, d: [f64; 2]) -> [f64; 2] {
        self.0.map(|r| r[0] * d[0] + r[1] * d[1])
    }

    pub fn finite(&self) -> bool {
        self.0.iter().flatten().all(|v| v.is_finite())
    }
}

pub struct PlaneMap {
    value: Parts,
    /// $x$・$y$ での微分（式で微分できないときは無い）
    slopes: Option<[Parts; 2]>,
    /// 書いた文字のままの説明
    pub label: String,
    /// 複素数の値 1 つの写像なら、展開した式（変数は [`PlaneMap::VARS`] の $x+iy$）
    pub complex: Option<Expr>,
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn var(k: usize) -> Expr {
    Expr::Var(VARS[k].into())
}

/// $x + iy$
fn complex_point() -> Expr {
    bin(BinOp::Add, var(0), bin(BinOp::Mul, Expr::Const(Constant::I), var(1)))
}

/// 複素数の変数として読む文字（`z ↦ f(z)` と同じ書き方。ほかの文字の 1 変数の関数は、ふつうの関数のグラフ）
fn is_complex_name(name: &str) -> bool {
    matches!(name, "z" | "w" | "zeta")
}

const NOT_MAP: &str = "平面から平面への写像（F(x, y) = (…, …) か f(z) = …）ではありません";

impl PlaneMap {
    pub(crate) const VARS: [&'static str; 2] = VARS;

    pub fn read(row: &Row) -> Result<PlaneMap, String> {
        let source = row.source.trim();
        if source.starts_with("@linear") {
            return Self::linear(row, source);
        }
        let parse = |text: &str| crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string());
        if source.starts_with("@conformal") {
            let Expr::Op { args, .. } = parse(source)? else { return Err(NOT_MAP.into()) };
            let [f] = args.as_slice() else { return Err(NOT_MAP.into()) };
            return Self::build(row, &at_point(f, "z"), true, "z ↦ f(z)".into());
        }
        if let Some(h) = crate::views::head(source).filter(|h| h.name == "mapping") {
            let args = h.args.unwrap_or_default();
            let [vars, body] = args.as_slice() else { return Err(NOT_MAP.into()) };
            let names = inner(&vars.text).ok_or(NOT_MAP)?;
            let [a, b] = names.as_slice() else { return Err(NOT_MAP.into()) };
            let put = parse(&body.text)?.substitute(&|v| (v == *a).then(|| var(0)).or_else(|| (v == *b).then(|| var(1))));
            return Self::build(row, &put, false, format!("({a}, {b}) ↦ F({a}, {b})"));
        }
        // 名前の付いた写像: 引数の文字がスライダーと同じでも、定義の中では引数。名前で呼んで、式を作る
        let source = source.strip_prefix("@arrow").unwrap_or(source).trim();
        let (left, _) = source.split_once('=').ok_or(NOT_MAP)?;
        let expr = parse(left)?;
        let (name, call) = match &expr {
            Expr::Apply { name, primes: 0, args } => match args.as_slice() {
                [Expr::Var(z)] if is_complex_name(z) => (name.clone(), vec![complex_point()]),
                [Expr::Var(_), Expr::Var(_)] => (name.clone(), vec![var(0), var(1)]),
                _ => return Err(NOT_MAP.into()),
            },
            Expr::Var(name) if row.source.trim().starts_with("@arrow") => (name.clone(), vec![var(0), var(1)]),
            _ => return Err(NOT_MAP.into()),
        };
        let single = call.len() == 1;
        Self::build(row, &Expr::Apply { name, primes: 0, args: call }, single, left.trim().into())
    }

    /// 展開する前の式から。`single` は複素数の値 1 つの式か（ほかは組）
    fn build(row: &Row, body: &Expr, single: bool, label: String) -> Result<PlaneMap, String> {
        let mut parts = Vec::new();
        for e in row.expanded(body)? {
            match e {
                // 縦のベクトル (x + y; x y)
                Expr::Matrix { rows: 2, cols: 1, items } => parts.extend(items),
                e => parts.push(e),
            }
        }
        // 複素数の値 1 つ: f(z) と、i を使う (x, y) ↦ h(x + iy)
        let complex = parts.len() == 1 && (single || crate::parser::uses_i(&parts[0]));
        if !complex && (single || parts.len() != 2) {
            return Err(NOT_MAP.into());
        }
        let compile = |list: &[Expr]| list.iter().map(|e| row.compile(e, &VARS)).collect::<Result<Vec<_>, _>>().map(Parts);
        let slope = |k: usize| parts.iter().map(|e| crate::diff::diff(e, VARS[k])).collect::<Result<Vec<_>, _>>().and_then(|d| compile(&d));
        let slopes = slope(0).and_then(|x| Ok([x, slope(1)?])).ok();
        let value = compile(&parts)?;
        Ok(PlaneMap { value, slopes, label, complex: if complex { parts.pop() } else { None } })
    }

    /// 線形写像の行 `@linear(A)`（2 × 2 だけ）
    fn linear(row: &Row, source: &str) -> Result<PlaneMap, String> {
        let m = crate::equation::linear_map_of(source, row.params, false)?;
        crate::views::note_sliders(source, row.params);
        let (2, 2, Some(k)) = (m.rows, m.cols, m.keys.last()) else { return Err("平面から平面への線形写像（2×2 の行列）ではありません".into()) };
        let a = [[k[0], k[1]], [k[3], k[4]]];
        let line = |r: [f64; 2]| bin(BinOp::Add, bin(BinOp::Mul, Expr::Num(r[0]), var(0)), bin(BinOp::Mul, Expr::Num(r[1]), var(1)));
        Self::build(row, &Expr::Tuple(a.map(line).to_vec()), false, "x ↦ A x".into())
    }

    /// 点を写した先（値の無い所は NaN）
    pub fn at(&self, p: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = p.iter().map(|p| (p[0], p[1])).unzip();
        self.value.at(&xs, &ys)
    }

    /// 点ごとの $DF$
    pub fn bend(&self, p: &[[f64; 2]]) -> Vec<Bend> {
        if let Some(d) = &self.slopes {
            let (xs, ys): (Vec<f64>, Vec<f64>) = p.iter().map(|p| (p[0], p[1])).unzip();
            let (dx, dy) = (d[0].at(&xs, &ys), d[1].at(&xs, &ys));
            return dx.iter().zip(&dy).map(|(x, y)| Bend([[x[0], y[0]], [x[1], y[1]]])).collect();
        }
        let side = |k: usize| self.difference(p, k);
        side(0).iter().zip(&side(1)).map(|(x, y)| Bend([[x[0], y[0]], [x[1], y[1]]])).collect()
    }

    /// $k$ 番目の変数での微分を、4 次の差 $\frac{8(F_1 - F_{-1}) - (F_2 - F_{-2})}{12h}$ で
    fn difference(&self, p: &[[f64; 2]], k: usize) -> Vec<[f64; 2]> {
        let h: Vec<f64> = p.iter().map(|p| 1e-3 * p[k].abs().max(1.0)).collect();
        let near = |m: f64| self.at(&p.iter().zip(&h).map(|(p, h)| if k == 0 { [p[0] + m * h, p[1]] } else { [p[0], p[1] + m * h] }).collect::<Vec<_>>());
        let [a, b, c, d] = [-2.0, -1.0, 1.0, 2.0].map(near);
        (0..p.len()).map(|i| [0, 1].map(|j| (8.0 * (c[i][j] - b[i][j]) - (d[i][j] - a[i][j])) / (12.0 * h[i]))).collect()
    }
}

/// 式の文字 `name` を $x + iy$ にする
fn at_point(e: &Expr, name: &str) -> Expr {
    e.substitute(&|v| (v == name).then(complex_point))
}

/// 括弧の中の、カンマで分けた文
fn inner(text: &str) -> Option<Vec<String>> {
    let body = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    Some(split_args(body)?.into_iter().map(|a| crate::views::unwritten(&a.text)).collect())
}
