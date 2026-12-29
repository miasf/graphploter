//! 密度 $f_X(x)$・組の密度 $f_{X,Y}(x,y)$・条件つきの密度 $f_{Y\mid X}(y\mid x)$・$f_{X\mid X>1}(x)$ と、$\sum_x$ の台。書き方を命令
//! `@pdf(個数,量…,値…)`・`@pdfgiven(個数,条件の個数,量…,条件の量…,値…,条件の値…)`・`@pdfwithin(量,@cases(1,条件;0),値)` に直すのは [`super::shorthand`]
//!
//! 値は座標の入った式のままでよく、標本は使わない:
//! - 正規分布の 1 次式の組は、平均と共分散から（いくつでも。条件つきは、平均と分散をずらした正規分布）
//! - 同じ個数の独立な乱数の 1 次式の組は、解き直して密度の積 ÷ 行列式の大きさ
//! - 量 1 つは、$e^L$・$\ln L$・$|L|$・$\sqrt L$・$L^n$・$c/L$ を外から順にほどく。独立な 2 つの 1 次式は、たたみ込みの積分
//! - 離散の乱数が混ざれば、値ごとの和。離散だけなら、密度でなく確率 $P(X=x)$
//!
//! どれでもない量は、理由を言って断る（標本の棒の高さを密度と言わない）

use fieldnum::dist::{ln_gamma, Dist};

use super::expect::{atoms_of, cov, nodes, parts_of};
use super::*;
use crate::parser::Formula;

/// 値ごとの和にする、離散の値の組の数の目安
const PAIRS: usize = 4_000;
/// たたみ込みの積分の変数（利用者は書けない名前）
const INNER: &str = "#part";

fn neg(e: Expr) -> Expr {
    if let Expr::Num(v) = e { num(-v) } else { Expr::Neg(Box::new(e)) }
}

fn square(e: Expr) -> Expr {
    bin(BinOp::Pow, e, num(2.0))
}

fn exp(e: Expr) -> Expr {
    call(Func::Exp, vec![e])
}

/// 1 を掛けない積
fn times(a: Expr, b: Expr) -> Expr {
    if a == num(1.0) { b } else if b == num(1.0) { a } else { mul(a, b) }
}

/// 余裕 `m` が 0 以上なら `a`、でなければ 0（数で決まれば、場合分けにしない）
fn gate(m: Expr, a: Expr, params: &Params) -> Expr {
    match constant(&m, params) {
        Some(v) if v >= 0.0 => a,
        Some(_) => num(0.0),
        None => when(m, a, num(0.0)),
    }
}

/// $\Gamma$ の比など、密度の定数の値
fn factor(ln: f64) -> Expr {
    let v = ln.exp();
    // 整数と、2 進の短い小数は、丸めを落とす
    let near = (v * 1024.0).round() / 1024.0;
    num(if v < 1e6 && (v - near).abs() <= 1e-13 * v.abs() { near } else { v })
}

fn power(b: Expr, k: f64) -> Expr {
    if k == 0.0 { num(1.0) } else if k == 1.0 { b } else { bin(BinOp::Pow, b, num(k)) }
}

/// 分布 1 つの密度の、値 `v` での式
fn law_density(d: &Dist, v: &Expr, params: &Params) -> Option<Expr> {
    let pi = || Expr::Const(Constant::Pi);
    let off = |a: f64| if a == 0.0 { v.clone() } else { sub(v.clone(), num(a)) };
    let positive = || call(Func::Max, vec![v.clone(), num(f64::MIN_POSITIVE)]);
    let whole = |a: f64| a.fract() == 0.0 && a < 15.0;
    Some(match *d {
        Dist::Normal { mean, var } if var > 0.0 => div(exp(neg(div(square(off(mean)), num(2.0 * var)))), call(Func::Sqrt, vec![mul(num(2.0 * var), pi())])),
        Dist::Uniform { a, b } => gate(off(a), gate(sub(num(b), v.clone()), div(num(1.0), num(b - a)), params), params),
        Dist::Exp { rate } => gate(v.clone(), times(num(rate), exp(neg(times(num(rate), v.clone())))), params),
        Dist::Gamma { k, theta } => {
            let body = times(power(v.clone(), k - 1.0), exp(neg(if theta == 1.0 { v.clone() } else { div(v.clone(), num(theta)) })));
            let below = factor(ln_gamma(k) + k * theta.ln());
            gate(v.clone(), if below == num(1.0) { body } else { div(body, below) }, params)
        }
        Dist::Beta { a, b } => {
            let body = times(power(v.clone(), a - 1.0), power(sub(num(1.0), v.clone()), b - 1.0));
            gate(v.clone(), gate(sub(num(1.0), v.clone()), times(factor(ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)), body), params), params)
        }
        Dist::StudentT { nu } => {
            let body = power(add(num(1.0), div(square(v.clone()), num(nu))), -0.5 * (nu + 1.0));
            if nu == 1.0 {
                return Some(div(body, pi()));
            }
            mul(factor(ln_gamma(0.5 * (nu + 1.0)) - ln_gamma(0.5 * nu) - 0.5 * (nu * std::f64::consts::PI).ln()), body)
        }
        Dist::FRatio { d1, d2 } => {
            let (a, b, r) = (0.5 * d1, 0.5 * d2, d1 / d2);
            let c = factor(a * r.ln() + ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b));
            gate(v.clone(), times(c, mul(power(v.clone(), a - 1.0), power(add(num(1.0), times(num(r), v.clone())), -(a + b)))), params)
        }
        Dist::Cauchy { at, width } => div(num(width), mul(pi(), add(num(width * width), square(off(at))))),
        Dist::LogNormal { mean, var } => {
            let l = if constant(v, params).is_some_and(|x| x > 0.0) { call(Func::Ln, vec![v.clone()]) } else { call(Func::Ln, vec![positive()]) };
            let l = if mean == 0.0 { l } else { sub(l, num(mean)) };
            let body = div(exp(neg(div(square(l), num(2.0 * var)))), mul(v.clone(), call(Func::Sqrt, vec![mul(num(2.0 * var), pi())])));
            gate(sub(v.clone(), num(f64::MIN_POSITIVE)), body, params)
        }
        Dist::Weibull { k, lambda } => {
            let z = if lambda == 1.0 { v.clone() } else { div(v.clone(), num(lambda)) };
            let c = if whole(k) && lambda == 1.0 { num(k) } else { num(k / lambda) };
            gate(v.clone(), times(c, times(power(z.clone(), k - 1.0), exp(neg(power(z, k))))), params)
        }
        _ => return None,
    })
}

/// 続いた値の乱数の節の密度
fn node_density(node: &Expr, v: &Expr, params: &Params) -> Option<Expr> {
    if let Some((d, _)) = law_of_node(node) {
        return law_density(&d, v, params);
    }
    let Expr::Call(_, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(id)) = (&args[0], &args[1]) else { return None };
    if *kind as usize != FROM_TABLE {
        return None;
    }
    match &*table(*id as u64)? {
        Table::Density(d, own) => Some(div(own.body.substitute(&|n| (n == SAMPLE).then(|| v.clone())), num(d.total))),
        _ => None,
    }
}

/// [`node_density`]（[`super::folding`] が使う）
pub(super) fn of_node(node: &Expr, v: &Expr, params: &Params) -> Option<Expr> {
    node_density(node, v, params)
}

/// 値の範囲（自分の密度は、全部の実数とみる）
fn support(node: &Expr) -> (f64, f64) {
    law_of_node(node).map_or((f64::NEG_INFINITY, f64::INFINITY), |(d, _)| d.support())
}

// ---------------------------------------------------------------------------
// 正規分布の組
// ---------------------------------------------------------------------------

struct Gauss {
    mean: Vec<f64>,
    cov: Vec<Vec<f64>>,
}

/// どれも、正規分布の乱数の 1 次式なら、平均と共分散の行列
fn gauss(qs: &[&Expr], params: &Params) -> Option<Gauss> {
    let parts: Vec<(f64, Vec<(Expr, f64)>)> = qs.iter().map(|q| parts_of(q, params)).collect::<Option<_>>()?;
    let mut mean = Vec::new();
    for (c, terms) in &parts {
        mean.push(c + super::expect::law_of_sum(terms)?.0);
    }
    let cov = parts.iter().map(|a| parts.iter().map(|b| cov(&a.1, &b.1)).collect::<Option<Vec<f64>>>()).collect::<Option<_>>()?;
    Some(Gauss { mean, cov })
}

/// 小さい行列の行列式（余因子で開く。値の短い行列で、丸めを出さない）
pub(super) fn det(m: &[Vec<f64>]) -> f64 {
    match m.len() {
        0 => 1.0,
        1 => m[0][0],
        2 => m[0][0] * m[1][1] - m[0][1] * m[1][0],
        n if n <= 5 => (0..n).map(|j| if m[0][j] == 0.0 { 0.0 } else { (if j % 2 == 0 { 1.0 } else { -1.0 }) * m[0][j] * det(&minor(m, 0, j)) }).sum(),
        n => {
            let (mut a, mut out) = (m.to_vec(), 1.0);
            for k in 0..n {
                let p = (k..n).max_by(|i, j| a[*i][k].abs().total_cmp(&a[*j][k].abs())).unwrap_or(k);
                if a[p][k] == 0.0 {
                    return 0.0;
                }
                if p != k {
                    a.swap(p, k);
                    out = -out;
                }
                out *= a[k][k];
                for i in k + 1..n {
                    let r = a[i][k] / a[k][k];
                    for j in k..n {
                        a[i][j] -= r * a[k][j];
                    }
                }
            }
            out
        }
    }
}

fn minor(m: &[Vec<f64>], i: usize, j: usize) -> Vec<Vec<f64>> {
    m.iter().enumerate().filter(|r| r.0 != i).map(|(_, r)| r.iter().enumerate().filter(|c| c.0 != j).map(|c| *c.1).collect()).collect()
}

/// 余因子（$\det\cdot(A^{-1})_{ij}$）
pub(super) fn adjugate(m: &[Vec<f64>], i: usize, j: usize) -> f64 {
    let v = det(&minor(m, j, i));
    if (i + j) % 2 == 0 { v } else { -v }
}

const FLAT: &str = "この組の値は、いつも 1 本の直線（か平面）の上にある（共分散の行列の行列式が 0）ので、密度がありません";

impl Gauss {
    fn density(&self, v: &[Expr]) -> Result<Expr, String> {
        let k = v.len();
        let d = det(&self.cov);
        let size: f64 = (0..k).map(|i| self.cov[i][i]).product();
        if !(d > 1e-13 * size && size > 0.0) {
            return Err(if k == 1 { "この量は 1 つの決まった値なので、密度がありません".into() } else { FLAT.into() });
        }
        let off: Vec<Expr> = v.iter().zip(&self.mean).map(|(v, m)| if *m == 0.0 { v.clone() } else { sub(v.clone(), num(*m)) }).collect();
        let mut form: Option<Expr> = None;
        for i in 0..k {
            for j in i..k {
                let c = adjugate(&self.cov, i, j) * if i == j { 1.0 } else { 2.0 };
                if c == 0.0 {
                    continue;
                }
                let t = times(num(c), if i == j { square(off[i].clone()) } else { mul(off[i].clone(), off[j].clone()) });
                form = Some(form.take().map_or(t.clone(), |f| add(f, t)));
            }
        }
        let form = form.unwrap_or(num(0.0));
        let turn = mul(num(2.0), Expr::Const(Constant::Pi));
        let root = if k == 1 { call(Func::Sqrt, vec![mul(num(2.0 * d), Expr::Const(Constant::Pi))]) } else { times(power(turn, 0.5 * k as f64), call(Func::Sqrt, vec![num(d)])) };
        Ok(div(exp(neg(div(form, num(2.0 * d)))), root))
    }

    /// 後ろの量が `at` のときの、前の `k` 個の分布の密度
    fn given(&self, k: usize, at: &[Expr], v: &[Expr]) -> Result<Expr, String> {
        let n = self.mean.len();
        let back: Vec<Vec<f64>> = (k..n).map(|i| self.cov[i][k..].to_vec()).collect();
        let d = det(&back);
        let size: f64 = (0..n - k).map(|i| back[i][i]).product();
        if !(d > 1e-13 * size && size > 0.0) {
            return Err("条件の量の組が 1 本の直線（か平面）の上にあるか、決まった値なので、条件つきの密度は決まりません".into());
        }
        // 係数 Σ_QC Σ_CC⁻¹
        let slope: Vec<Vec<f64>> = (0..k).map(|i| (0..n - k).map(|j| (0..n - k).map(|l| self.cov[i][k + l] * adjugate(&back, l, j)).sum::<f64>() / d).collect()).collect();
        let cov = (0..k).map(|i| (0..k).map(|j| self.cov[i][j] - (0..n - k).map(|l| slope[i][l] * self.cov[j][k + l]).sum::<f64>()).collect()).collect();
        let shifted: Vec<Expr> = (0..k)
            .map(|i| {
                (0..n - k).filter(|j| slope[i][*j] != 0.0).fold(v[i].clone(), |e, j| {
                    let from = self.mean[k + j];
                    sub(e, times(num(slope[i][j]), if from == 0.0 { at[j].clone() } else { sub(at[j].clone(), num(from)) }))
                })
            })
            .collect();
        Gauss { mean: self.mean[..k].to_vec(), cov }.density(&shifted)
    }
}

// ---------------------------------------------------------------------------
// 量の密度
// ---------------------------------------------------------------------------

pub(super) const UNKNOWN: &str = "この量の密度は、式で求められません（求められるのは、宣言した乱数・その 1 次式・e^X・ln X・|X|・√X・X^n・1/X と、独立な 2 つの和や差、正規分布の 1 次式）。分布の形は、量だけの行で見られます";

/// 量 1 つの密度の、値 `v` での式（続いた値の乱数だけの式）
fn through(x: &mut Expander, e: &Expr, v: &Expr) -> Result<Expr, String> {
    let params = x.params;
    if let Some((c, terms)) = parts_of(e, params) {
        if let Some(g) = gauss(&[e], params) {
            return g.density(std::slice::from_ref(v));
        }
        let from = if c == 0.0 { v.clone() } else { sub(v.clone(), num(c)) };
        return match terms.as_slice() {
            [(n, d)] => {
                let at = if *d == 1.0 { from } else { div(from, num(*d)) };
                let f = node_density(n, &at, params).ok_or(UNKNOWN)?;
                Ok(if d.abs() == 1.0 { f } else { div(f, num(d.abs())) })
            }
            _ => mixed(x, &from, &terms),
        };
    }
    let free = |e: &Expr| !random(e);
    let fixed = |e: &Expr| constant(e, params).filter(|c| *c != 0.0).ok_or(UNKNOWN);
    let above = |v: &Expr| call(Func::Max, vec![v.clone(), num(f64::MIN_POSITIVE)]);
    let inside = |v: &Expr| sub(v.clone(), num(f64::MIN_POSITIVE));
    match e {
        Expr::Neg(a) => through(x, a, &neg(v.clone())),
        Expr::Bin(BinOp::Add, a, b) if free(b) => through(x, a, &sub(v.clone(), (**b).clone())),
        Expr::Bin(BinOp::Add, a, b) if free(a) => through(x, b, &sub(v.clone(), (**a).clone())),
        Expr::Bin(BinOp::Sub, a, b) if free(b) => through(x, a, &add(v.clone(), (**b).clone())),
        Expr::Bin(BinOp::Sub, a, b) if free(a) => through(x, b, &sub((**a).clone(), v.clone())),
        Expr::Bin(BinOp::Mul, a, b) if free(a) || free(b) => {
            let (c, g) = if free(a) { (fixed(a)?, b) } else { (fixed(b)?, a) };
            Ok(div(through(x, g, &div(v.clone(), num(c)))?, num(c.abs())))
        }
        Expr::Bin(BinOp::Div, a, b) if free(b) => {
            let c = fixed(b)?;
            Ok(mul(through(x, a, &mul(v.clone(), num(c)))?, num(c.abs())))
        }
        Expr::Bin(BinOp::Div, a, b) if free(a) => {
            let c = fixed(a)?;
            Ok(div(mul(num(c.abs()), through(x, b, &div(num(c), v.clone()))?), square(v.clone())))
        }
        Expr::Call(Func::Exp, a) => {
            let f = through(x, &a[0], &call(Func::Ln, vec![above(v)]))?;
            Ok(gate(inside(v), div(f, above(v)), params))
        }
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => through(x, &exp((**b).clone()), v),
        Expr::Call(Func::Ln, a) => Ok(mul(through(x, &a[0], &exp(v.clone()))?, exp(v.clone()))),
        Expr::Call(Func::Abs, a) => {
            let both = add(through(x, &a[0], v)?, through(x, &a[0], &neg(v.clone()))?);
            Ok(gate(v.clone(), both, params))
        }
        Expr::Call(Func::Sqrt, a) => {
            let f = through(x, &a[0], &square(v.clone()))?;
            Ok(gate(v.clone(), mul(mul(num(2.0), v.clone()), f), params))
        }
        Expr::Bin(BinOp::Pow, a, k) if free(k) => {
            let k = constant(k, params).filter(|k| k.fract() == 0.0 && *k != 0.0 && k.abs() < 1e6).ok_or(UNKNOWN)?;
            if k < 0.0 {
                // X^{−n} = 1/X^n
                return through(x, &div(num(1.0), power((**a).clone(), -k)), v);
            }
            if k == 1.0 {
                return through(x, a, v);
            }
            // |v|^{1/k}。傾きは |v|^{1/k}/(k|v|)
            let size = if k % 2.0 == 0.0 { above(v) } else { call(Func::Max, vec![call(Func::Abs, vec![v.clone()]), num(f64::MIN_POSITIVE)]) };
            let root = if k == 2.0 { call(Func::Sqrt, vec![size.clone()]) } else { bin(BinOp::Pow, size.clone(), num(1.0 / k)) };
            let slope = div(root.clone(), mul(num(k), size));
            if k % 2.0 == 0.0 {
                let both = add(through(x, a, &root)?, through(x, a, &neg(root))?);
                return Ok(gate(inside(v), mul(both, slope), params));
            }
            let (up, down) = (through(x, a, &root)?, through(x, a, &neg(root))?);
            Ok(mul(when(v.clone(), up, down), slope))
        }
        e => super::folding::density(e, v, params).unwrap_or_else(|| Err(UNKNOWN.into())),
    }
}

/// 独立な乱数の 1 次式 $\sum c_jN_j$ の、値 `v` での密度: 正規分布は 1 つにまとめ、残った 2 つはたたみ込みの積分
fn mixed(x: &mut Expander, v: &Expr, terms: &[(Expr, f64)]) -> Result<Expr, String> {
    let params = x.params;
    let normal = |n: &Expr| matches!(law_of_node(n), Some((Dist::Normal { .. }, _)));
    let (bell, rest): (Vec<_>, Vec<_>) = terms.iter().cloned().partition(|t| normal(&t.0));
    /// たたみ込みの片方: 密度を作るもの・係数・値の範囲
    enum Part {
        Node(Expr, f64),
        Bell(f64, f64),
    }
    let mut parts: Vec<Part> = rest.into_iter().map(|(n, c)| Part::Node(n, c)).collect();
    if !bell.is_empty() {
        let (m, s) = super::expect::law_of_sum(&bell).ok_or(UNKNOWN)?;
        parts.push(Part::Bell(m, s));
    }
    let [a, b] = parts.as_slice() else { return Err(UNKNOWN.into()) };
    let scaled = |p: &Part| match p {
        Part::Node(n, c) => {
            let (l, h) = support(n);
            if *c > 0.0 { (l * c, h * c) } else { (h * c, l * c) }
        }
        Part::Bell(..) => (f64::NEG_INFINITY, f64::INFINITY),
    };
    let density = |p: &Part, v: &Expr| match p {
        Part::Node(n, c) => node_density(n, &if *c == 1.0 { v.clone() } else { div(v.clone(), num(*c)) }, params).map(|f| if c.abs() == 1.0 { f } else { div(f, num(c.abs())) }),
        Part::Bell(m, s) => law_density(&Dist::Normal { mean: *m, var: *s }, v, params),
    };
    let u = Expr::Var(INNER.into());
    let body = mul(density(a, &u).ok_or(UNKNOWN)?, density(b, &sub(v.clone(), u)).ok_or(UNKNOWN)?);
    // u の範囲: 片方の値の範囲と、もう片方が範囲に入る所
    let ((l, h), (p, q)) = (scaled(a), scaled(b));
    let end = |fixed: f64, moving: f64, f: Func| match (fixed.is_finite(), moving.is_finite()) {
        (true, true) => call(f, vec![num(fixed), sub(v.clone(), num(moving))]),
        (true, false) => num(fixed),
        (false, true) => sub(v.clone(), num(moving)),
        (false, false) => num(fixed),
    };
    let (lo, hi) = (end(l, q, Func::Max), end(h, p, Func::Min));
    let limited = |e: &Expr| !matches!(e, Expr::Num(v) if v.is_infinite());
    let gap = (limited(&lo) && limited(&hi)).then(|| sub(hi.clone(), lo.clone()));
    if gap.as_ref().and_then(|g| constant(g, params)).is_some_and(|g| g <= 0.0) {
        return Ok(num(0.0));
    }
    let whole = x.scalar(&Expr::Binder { op: "int".into(), var: INNER.into(), args: vec![lo, hi], body: Box::new(body) })?;
    Ok(gap.map_or(whole.clone(), |g| gate(g, whole, params)))
}

/// 使う乱数が重なる量どうしのまとまり
fn groups(own: &[Vec<Expr>]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for k in 0..own.len() {
        let (mut joined, rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|g: &Vec<usize>| g.iter().any(|j| own[*j].iter().any(|n| own[k].contains(n))));
        let mut one: Vec<usize> = joined.drain(..).flatten().collect();
        one.push(k);
        out = rest;
        out.push(one);
    }
    out
}

/// 乱数の節を、値の組ごとに替える表（確率つき）。多すぎれば `None`
fn worlds(discrete: &[Expr]) -> Option<Vec<(Vec<f64>, f64)>> {
    let mut out = vec![(Vec::new(), 1.0)];
    for n in discrete {
        let atoms = atoms_of(n)?;
        if out.len().saturating_mul(atoms.len()) > PAIRS {
            return None;
        }
        out = out.iter().flat_map(|(v, p)| atoms.iter().map(move |(a, q)| ([v.as_slice(), &[*a]].concat(), p * q))).collect();
    }
    Some(out)
}

/// 量の組の、値 `vs` での密度（離散の量だけなら確率）の式
pub(super) fn joint(x: &mut Expander, qs: &[Expr], vs: &[Expr]) -> Result<Expr, String> {
    // 自分で決めた分布の乱数
    if let Some(own) = given::density(x, qs, vs) {
        return own;
    }
    let params = x.params;
    let own: Vec<Vec<Expr>> = qs.iter().map(nodes).collect::<Option<_>>().ok_or("標本経路や確率過程の値の密度は、まだ求められません（1 次式の確率微分方程式なら、決まった時刻の P(X_1 ≤ x) は使えます）")?;
    if own.iter().any(Vec::is_empty) {
        return Err("密度 f_X の添字に、乱数の無い量があります".into());
    }
    let mut out: Option<Expr> = None;
    for g in groups(&own) {
        let (q, v): (Vec<Expr>, Vec<Expr>) = g.iter().map(|k| (qs[*k].clone(), vs[*k].clone())).unzip();
        let used: Vec<Expr> = g.iter().flat_map(|k| own[*k].clone()).fold(Vec::new(), |mut a, n| {
            if !a.contains(&n) {
                a.push(n);
            }
            a
        });
        let f = one_group(x, &q, &v, &used)?;
        out = Some(out.take().map_or(f.clone(), |o| times(o, f)));
    }
    let _ = params;
    out.ok_or_else(|| UNKNOWN.into())
}

fn one_group(x: &mut Expander, qs: &[Expr], vs: &[Expr], used: &[Expr]) -> Result<Expr, String> {
    let params = x.params;
    let (discrete, solid): (Vec<Expr>, Vec<Expr>) = used.iter().cloned().partition(|n| atoms_of(n).is_some());
    if discrete.is_empty() {
        let refs: Vec<&Expr> = qs.iter().collect();
        if let Some(g) = gauss(&refs, params) {
            return g.density(vs);
        }
        if let [q] = qs {
            return through(x, q, &vs[0]);
        }
        // 解き直せる 1 次式の組
        let parts: Vec<_> = qs.iter().map(|q| parts_of(q, params)).collect::<Option<Vec<_>>>().ok_or(UNKNOWN)?;
        if solid.len() != qs.len() {
            return Err(UNKNOWN.into());
        }
        let m: Vec<Vec<f64>> = parts.iter().map(|(_, t)| solid.iter().map(|n| t.iter().find(|t| t.0 == *n).map_or(0.0, |t| t.1)).collect()).collect();
        let d = det(&m);
        let size: f64 = m.iter().map(|r| r.iter().map(|v| v * v).sum::<f64>().sqrt()).product();
        if d.abs() <= 1e-13 * size {
            return Err(FLAT.into());
        }
        let mut out = num(1.0);
        for (i, n) in solid.iter().enumerate() {
            let at = (0..qs.len()).filter(|j| adjugate(&m, i, *j) != 0.0).fold(None::<Expr>, |s, j| {
                let from = if parts[j].0 == 0.0 { vs[j].clone() } else { sub(vs[j].clone(), num(parts[j].0)) };
                let t = times(num(adjugate(&m, i, j) / d), from);
                Some(s.map_or(t.clone(), |s| add(s, t)))
            });
            out = times(out, node_density(n, &at.unwrap_or(num(0.0)), params).ok_or(UNKNOWN)?);
        }
        return Ok(if d.abs() == 1.0 { out } else { div(out, num(d.abs())) });
    }
    if solid.is_empty() {
        return mass(qs, vs, &discrete, params);
    }
    // 離散の値ごとの密度の、確率を掛けた和
    let mut out: Option<Expr> = None;
    for (at, p) in worlds(&discrete).ok_or("離散の値の組が多すぎるので、密度の式を作れません")? {
        let put = |e: &Expr| e.rewrite(&|n: &Expr| discrete.iter().position(|d| d == n).map(|k| num(at[k])));
        let q: Vec<Expr> = qs.iter().map(put).collect();
        if q.iter().any(|q| !random(&crate::diff::add(q.clone(), num(0.0))) || parts_of(q, params).is_some_and(|p| p.1.is_empty())) {
            return Err("ちょうど 1 つの値になる確率が 0 でない量なので、密度がありません（P(Y ≤ y) の曲線なら描けます）".into());
        }
        let f = joint(x, &q, vs)?;
        let t = times(num(p), f);
        out = Some(out.take().map_or(t.clone(), |o| add(o, t)));
    }
    out.ok_or_else(|| UNKNOWN.into())
}

/// 離散の量の組が、ちょうど `vs` になる確率
fn mass(qs: &[Expr], vs: &[Expr], discrete: &[Expr], params: &Params) -> Result<Expr, String> {
    crate::expand::add_note("離散の値の乱数なので、密度でなく確率 P(X = x) です");
    if let ([q], [v]) = (qs, vs) {
        let off = sub(q.clone(), v.clone());
        if let Some(p) = exact_prob(&[(off.clone(), false), (neg(off), false)], params) {
            return Ok(p);
        }
    }
    let mut found: Vec<(Vec<f64>, f64)> = Vec::new();
    for (at, p) in worlds(discrete).ok_or("離散の値の組が多すぎるので、確率の式を作れません")? {
        let put = |e: &Expr| constant(&e.rewrite(&|n: &Expr| discrete.iter().position(|d| d == n).map(|k| num(at[k]))), params);
        let here = qs.iter().map(put).collect::<Option<Vec<f64>>>().ok_or(UNKNOWN)?;
        match found.iter_mut().find(|f| f.0.iter().zip(&here).all(|(a, b)| (a - b).abs() <= snap(*a))) {
            Some(f) => f.1 += p,
            None => found.push((here, p)),
        }
    }
    let term = |(at, p): &(Vec<f64>, f64)| {
        vs.iter().zip(at).fold(num(*p), |then, (v, a)| {
            let gap = sub(num(snap(*a)), call(Func::Abs, vec![sub(v.clone(), num(*a))]));
            gate(gap, then, params)
        })
    };
    let all: Vec<Expr> = found.iter().map(term).filter(|e| *e != num(0.0)).collect();
    if all.iter().all(|e| matches!(e, Expr::Num(_))) {
        return Ok(num(all.iter().map(|e| if let Expr::Num(v) = e { *v } else { 0.0 }).sum()));
    }
    Ok(all.into_iter().reduce(add).unwrap_or(num(0.0)))
}

// ---------------------------------------------------------------------------
// 命令
// ---------------------------------------------------------------------------

fn size(e: Option<&Expr>) -> Result<usize, String> {
    match e {
        Some(Expr::Num(v)) if *v >= 1.0 => Ok(*v as usize),
        _ => Err("内部エラー: 密度の命令の形".into()),
    }
}

/// 量と値を展開する（量は標本の全部、値は今の読み方で）
fn read(x: &mut Expander, qs: &[Expr], vs: &[Expr]) -> Result<(Vec<Expr>, Vec<Expr>), String> {
    let q = inner(x, &qs.iter().collect::<Vec<_>>())?;
    if q.iter().any(|q| matches!(q, Expr::Tuple(_)) || !free_vars(q, x.params).is_empty()) {
        return Err("密度 f_X の添字は、乱数の数 1 つの量にしてください（組なら f_{X,Y}(x, y)）".into());
    }
    let v = vs.iter().map(|v| x.scalar(v)).collect::<Result<Vec<_>, _>>()?;
    if v.iter().any(|v| matches!(v, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. })) {
        return Err("密度の括弧の中は、数にしてください".into());
    }
    Ok((q, v))
}

/// 使った標本で、値の無いことがある量（$\ln X$ の X が負など）なら誤り
fn sound(qs: &[Expr], params: &Params) -> Result<(), String> {
    let linear = qs.iter().all(|q| parts_of(q, params).is_some());
    if !linear && columns(qs, params, 2_000)?.0.iter().flatten().any(|v| !v.is_finite()) {
        return Err("この量には値の無いことがある（ln や √ の中が負になるなど）ので、密度は決まりません".into());
    }
    Ok(())
}

/// `@pdf(個数,量…,値…)`
pub(crate) fn pdf(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let k = size(args.first())?;
    if args.len() != 2 * k + 1 {
        return Err(format!("密度の添字は {k} 個、値は {} 個です。同じ個数にしてください", args.len() - 1 - k));
    }
    let (q, v) = read(x, &args[1..=k], &args[k + 1..])?;
    sound(&q, x.params)?;
    if let ([q], [v]) = (q.as_slice(), v.as_slice()) {
        if let Some(c) = constant(v, x.params).filter(|c| super::folding::endless(x, q, *c)) {
            return Err(format!("密度は、値が {} に近づくと限りなく大きくなるので、この 1 点の値は決まりません（1 点の確率は P(Y = {0}) の形で見られます）", short(c)));
        }
    }
    joint(x, &q, &v).map(Val::S)
}

/// `@pdfgiven(個数,条件の個数,量…,条件の量…,値…,条件の値…)`
pub(crate) fn pdf_given(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (k, m) = (size(args.first())?, size(args.get(1))?);
    let n = k + m;
    if args.len() != 2 * n + 2 {
        return Err("条件つきの密度は f_{Y ∣ X}(y ∣ x) のように、添字と同じ個数の値を書いてください".into());
    }
    let (q, v) = read(x, &args[2..2 + n], &args[2 + n..])?;
    sound(&q, x.params)?;
    let refs: Vec<&Expr> = q.iter().collect();
    if let Some(g) = gauss(&refs, x.params) {
        return g.given(k, &v[k..], &v[..k]).map(Val::S);
    }
    // 自分で決めた分布の乱数
    if let Some(own) = given::conditional(x, &q, &v, k) {
        return own.map(Val::S);
    }
    // 条件の量と独立なら、そのままの密度
    let own: Vec<Vec<Expr>> = q.iter().map(nodes).collect::<Option<_>>().ok_or(UNKNOWN)?;
    let shared = own[..k].iter().flatten().any(|n| own[k..].iter().flatten().any(|m| m == n));
    let base = joint(x, &q[k..], &v[k..])?;
    if constant(&base, x.params) == Some(0.0) {
        return Err("条件の値のところの密度（離散なら確率）が 0 なので、条件つきの密度は決まりません".into());
    }
    if !shared {
        return joint(x, &q[..k], &v[..k]).map(Val::S);
    }
    let both = joint(x, &q, &v)?;
    // 条件の密度が 0 の所では値なし
    Ok(Val::S(div(both, base)))
}

/// `@pdfwithin(量,@cases(1,条件;0),値)`: 同じ乱数の範囲に限った密度 $f_X(x)\mathbf 1_B(x)/P(B)$
pub(crate) fn pdf_within(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [q, c, v] = args else { return Err("内部エラー: 密度の命令の形".into()) };
    let (qs, vs) = read(x, std::slice::from_ref(q), std::slice::from_ref(v))?;
    let cond = inner(x, &[c])?.remove(0);
    let why = "範囲に限った密度は、f_{X ∣ X > 1}(x) のように、添字の乱数 1 つの条件にしてください";
    let (at, terms) = parts_of(&qs[0], x.params).ok_or(why)?;
    let [(node, d)] = terms.as_slice() else { return Err(why.into()) };
    if nodes(&cond).is_none_or(|n| n.iter().any(|m| m != node)) || !free_vars(&cond, x.params).is_empty() {
        return Err(why.into());
    }
    let place = div(sub(vs[0].clone(), num(at)), num(*d));
    let on = cond.rewrite(&|n: &Expr| (n == node).then(|| place.clone()));
    let kept = ESTIMATES.with(|e| e.borrow_mut().take());
    let whole = prob(x, std::slice::from_ref(c));
    ESTIMATES.with(|e| *e.borrow_mut() = kept);
    let Val::S(whole) = whole? else { return Err("内部エラー: 確率が関数になりました".into()) };
    if constant(&whole, x.params).is_none_or(|p| p <= 0.0) {
        return Err(moments::NEVER.into());
    }
    let f = joint(x, &qs, &vs)?;
    Ok(Val::S(div(mul(f, on), whole)))
}

/// 厳密値の道に渡す、密度の値の式。母数の数が、書いたとおりの数（整数・2 進の短い小数）でなければ作らない
pub(super) fn exact(defs: &crate::expand::Defs, params: &Params, op: &str, args: &[Expr]) -> Result<Expr, String> {
    let mut x = Expander::new(defs, params);
    let v = match op {
        "pdf" => pdf(&mut x, args),
        "pdfgiven" => pdf_given(&mut x, args),
        _ => pdf_within(&mut x, args),
    }?;
    let Val::S(e) = v else { return Err("内部エラー: 密度が関数になりました".into()) };
    let mut fine = free_vars(&e, params).is_empty();
    walk(&e, &mut |n| {
        fine &= match n {
            Expr::Num(v) => v.is_infinite() || v.abs() < 1e9 && (v * 1024.0).fract() == 0.0,
            Expr::Call(Func::Piece | Func::RandAt, _) => false,
            _ => true,
        };
        !fine
    });
    if fine { Ok(e) } else { Err("この密度は、厳密値の式にできません".into()) }
}

// ---------------------------------------------------------------------------
// Σ_x の台
// ---------------------------------------------------------------------------

/// 条件の中の、文字 `v` ちょうどになる量（`X=x`）
fn bound<'a>(f: &'a Formula, v: &str) -> Option<&'a Expr> {
    match f {
        Formula::And(list) => list.iter().find_map(|g| bound(g, v)),
        Formula::Chain(c) => c.rels.iter().enumerate().filter(|r| *r.1 == Rel::Eq).find_map(|(i, _)| {
            let is = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
            match (&c.exprs[i], &c.exprs[i + 1]) {
                (q, e) if is(e) && named_in(q) => Some(q),
                (e, q) if is(e) && named_in(q) => Some(q),
                _ => None,
            }
        }),
        _ => None,
    }
}

/// 場合分け `@cases(1,条件;0)` の条件の中の、文字 `v` ちょうどになる量。関係の連鎖だけの条件は `rel:=` の節で届く
fn bound_case<'a>(e: &'a Expr, v: &str) -> Option<&'a Expr> {
    let is = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    match e {
        Expr::Cond(f) => bound(f, v),
        Expr::Op { op, args } if op == "case" => args.iter().skip(1).find_map(|a| bound_case(a, v)),
        Expr::Op { op, args } => op.strip_prefix("rel:")?.chars().enumerate().filter(|r| r.1 == '=').find_map(|(i, _)| match (args.get(i)?, args.get(i + 1)?) {
            (q, e) | (e, q) if is(e) && named_in(q) => Some(q),
            _ => None,
        }),
        _ => None,
    }
}

/// 節が、文字 `v` ちょうどになる確率 $P(X=v,\dots)$ か密度（離散）なら、その量
fn event<'a>(e: &'a Expr, v: &str) -> Option<&'a Expr> {
    let Expr::Op { op, args } = e else { return None };
    match op.as_str() {
        "prob" => match args.first()? {
            Expr::Op { op, args } if op == "cases" => args.iter().find_map(|a| bound_case(a, v)),
            _ => None,
        },
        "pdf" => {
            let k = size(args.first()).ok()?;
            (0..k).find(|j| matches!(args.get(1 + k + j), Some(Expr::Var(n)) if n == v)).and_then(|j| args.get(1 + j))
        }
        _ => None,
    }
}

fn find<'a>(e: &'a Expr, v: &str) -> Option<&'a Expr> {
    if let Some(q) = event(e, v) {
        return Some(q);
    }
    match e {
        Expr::Neg(a) => find(a, v),
        Expr::Bin(_, a, b) => find(a, v).or_else(|| find(b, v)),
        Expr::Call(_, args) | Expr::Op { args, .. } | Expr::Tuple(args) => args.iter().find_map(|a| find(a, v)),
        Expr::Binder { body, .. } => find(body, v),
        _ => None,
    }
}

/// $P(X=v)$ が 0 なら、式の全部が 0 か（$0\ln0=0$ とみる）
fn vanishes(e: &Expr, v: &str) -> bool {
    if event(e, v).is_some() {
        return true;
    }
    match e {
        Expr::Neg(a) => vanishes(a, v),
        Expr::Bin(BinOp::Mul, a, b) => vanishes(a, v) || vanishes(b, v),
        Expr::Bin(BinOp::Div, a, _) => vanishes(a, v),
        Expr::Bin(BinOp::Pow, a, k) => vanishes(a, v) && matches!(**k, Expr::Num(k) if k > 0.0),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => vanishes(a, v) && vanishes(b, v),
        Expr::Op { op, args } if op == "sumset" => args.last().is_some_and(|b| vanishes(b, v)),
        Expr::Binder { op, body, .. } if op == "sum" => vanishes(body, v),
        _ => false,
    }
}

/// 範囲を書かない $\sum_x g(x)P(X=x)$・$\sum_{x,y}$ の値。$x$ は $X$ の取る値の全部を動く（形が違えば `None`）
pub(crate) fn over_support(x: &mut Expander, names: &[String], body: &Expr) -> Result<Option<Expr>, String> {
    if names.is_empty() || !names.iter().all(|v| vanishes(body, v)) {
        return Ok(None);
    }
    let v = &names[0];
    let Some(q) = find(body, v) else { return Ok(None) };
    // 残りの文字は、内側の Σ
    let body = if names.len() == 1 {
        body.clone()
    } else {
        let rest: Vec<Expr> = names[1..].iter().map(|n| Expr::Var(n.clone())).collect();
        let vars = if rest.len() == 1 { rest[0].clone() } else { Expr::Tuple(rest) };
        Expr::Op { op: "sumset".into(), args: vec![vars, Expr::Cond(Box::new(Formula::True)), body.clone()] }
    };
    let e = inner(x, &[q])?.remove(0);
    let own = nodes(&e).filter(|n| !n.is_empty()).ok_or("Σ の文字の動く値が決まりません（Σ の下に範囲を書いてください）")?;
    if own.iter().any(|n| atoms_of(n).is_none()) {
        return Err("続いた値の乱数では、P(X = x) がどこでも 0 なので、Σ でなく密度の積分 ∫ x f_X(x) dx にしてください".into());
    }
    let shown = crate::expand::pretty_name(v);
    crate::expand::add_note(&format!("Σ の {shown} は、乱数の取るすべての値を動くと読みました"));
    // 整数の分布 1 つの 1 次式は、番号の Σ（限りなく続くものは、収束も見る）
    if let Some((c, terms)) = parts_of(&e, x.params) {
        if let [(n, d)] = terms.as_slice() {
            if let Some((law, _)) = law_of_node(n).filter(|l| l.0.discrete()) {
                let (first, last) = law.whole_range();
                let k = Expr::Var(v.clone());
                let at = if c == 0.0 && *d == 1.0 { k } else { add(num(c), mul(num(*d), k)) };
                let body = body.substitute(&|n| (n == v).then(|| at.clone()));
                return x.scalar(&Expr::Binder { op: "sum".into(), var: v.clone(), args: vec![num(first), num(last)], body: Box::new(body) }).map(Some);
            }
        }
    }
    let mut values: Vec<f64> = Vec::new();
    for (at, _) in worlds(&own).ok_or("取る値の組が多すぎます。Σ の下に範囲を書いてください")? {
        let v = constant(&e.rewrite(&|n: &Expr| own.iter().position(|d| d == n).map(|k| num(at[k]))), x.params).ok_or(UNKNOWN)?;
        if !values.iter().any(|w| (w - v).abs() <= snap(v)) {
            values.push(v);
        }
    }
    values.sort_by(f64::total_cmp);
    let mut out: Option<Expr> = None;
    for w in values {
        let t = x.scalar(&body.substitute(&|n| (n == v).then(|| num(w))))?;
        out = Some(out.take().map_or(t.clone(), |o| add(o, t)));
    }
    Ok(out)
}
