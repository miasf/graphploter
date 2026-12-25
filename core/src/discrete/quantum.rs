//! $q$ 解析: $q$ 微分 $D_qf(x)=\frac{f(qx)-f(x)}{(q-1)x}$・$q$ 数 $[n]_q=\frac{1-q^n}{1-q}$・$q$ 階乗・$q$ 二項係数・ジャクソン積分
//! $\int_0^af\,d_qx=(1-q)a\sum_{k\ge0}q^kf(aq^k)$・$\int_0^\infty f\,d_qx=(1-q)\sum_{k\in\mathbb Z}q^kf(q^k)$
//! （[`endless`]。収束は $\Sigma$ の節の判定のまま）。
//!
//! - 多項式は、項ごとに $D_qx^k=[k]_qx^{k-1}$・$\int_0^ax^k\,d_qx=\frac{a^{k+1}}{[k+1]_q}$ とし、$[k]_q=1+q+\dots+q^{k-1}$ を和のまま書く。
//!   0 で割らないので、$q=1$・$x=0$ でも、文字の $q$ のままでも計算でき、$q\to1$ の極限もそのまま読める
//! - 多項式でない式の $D_q$ は定義の商。$q=1$ なら $f'(x)$（$q\to1$ の極限の値）
//! - ジャクソン積分の和は、残りが $10^{-16}$ より小さくなるまで足す。$0<q<1$ でなければ、和が収束しないので断る（$q=1$ はふつうの積分）

use super::{bin, num, put, shown, sum, value};
use crate::diff::{add, diff, div, mul, neg, pow, sub};
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// $[k]_q$ を和のまま書く個数の上限
const LISTED: f64 = 64.0;
/// ジャクソン積分の、足す項の上限（項の数だけ中身の写しを並べるので、これより多いと 1 秒で終わらない）
const MAX_TERMS: usize = 2_000;

fn one() -> Expr {
    Expr::Num(1.0)
}

/// $[n]_q$。`v` は q の値（文字のままなら None）
fn number(n: &Expr, q: &Expr, v: Option<f64>) -> Expr {
    let count = super::literal(n);
    if v == Some(1.0) {
        return n.clone();
    }
    match count {
        Some(k) if k.fract() == 0.0 && (0.0..=LISTED).contains(&k) => {
            // ホーナーの形でなく、1 + q + q² + … の和（文字のままの答えが読みやすい）
            let power = |j: usize| match j {
                0 => one(),
                1 => q.clone(),
                _ => bin(BinOp::Pow, q.clone(), num(j as f64)),
            };
            if k == 0.0 { Expr::Num(0.0) } else { (0..k as usize).map(power).reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or_else(one) }
        }
        _ => bin(BinOp::Div, bin(BinOp::Sub, one(), bin(BinOp::Pow, q.clone(), n.clone())), bin(BinOp::Sub, one(), q.clone())),
    }
}

pub(super) fn form(x: &mut Expander, op: &str, args: &[Expr], exact: bool) -> Result<Expr, String> {
    match (op, args) {
        ("qnum", [n, q]) => {
            let (n, v) = (count(x, n), value(x, q));
            Ok(number(&n, q, v))
        }
        ("qfact", [n, q]) => {
            let (k, v) = (x.integer(n, "q 階乗 [n]_q! の n")?, value(x, q));
            if !(0..=200).contains(&k) {
                return Err(format!("q 階乗 [n]_q! の n は、0 から 200 までの整数にしてください（今は {k}）"));
            }
            Ok((2..=k).map(|j| number(&num(j as f64), q, v)).reduce(|a, b| bin(BinOp::Mul, a, b)).unwrap_or_else(one))
        }
        ("qbinom", [n, k, q]) => {
            let (n, k, v) = (x.integer(n, "q 二項係数の上の数")?, x.integer(k, "q 二項係数の下の数")?, value(x, q));
            if n < 0 || n > 40 {
                return Err(format!("q 二項係数の上の数は、0 から 40 までの整数にしてください（今は {n}）"));
            }
            if k < 0 || k > n {
                return Ok(Expr::Num(0.0));
            }
            Ok(sum(gaussian(n as usize, k as usize).into_iter().enumerate().map(|(j, c)| {
                let p = if v == Some(1.0) || j == 0 { one() } else { bin(BinOp::Pow, q.clone(), num(j as f64)) };
                if c == 1.0 { p } else if j == 0 { num(c) } else { bin(BinOp::Mul, num(c), p) }
            })))
        }
        ("qdiff", [Expr::Var(var), q, body]) => derivative(x, var, q, body, exact),
        ("qint", [Expr::Var(var), q, a, b, body]) => integral(x, var, q, a, b, body, exact),
        _ => Err("q 解析の書き方が違います".into()),
    }
}

/// $[n]_q$ の n。数・スライダーなら、その数
fn count(x: &mut Expander, n: &Expr) -> Expr {
    match value(x, n) {
        Some(v) if v.fract() == 0.0 => num(v),
        _ => n.clone(),
    }
}

/// $q$ 二項係数の、$q$ の多項式としての係数。$\binom nk_q=\binom{n-1}{k-1}_q+q^k\binom{n-1}k_q$
fn gaussian(n: usize, k: usize) -> Vec<f64> {
    let mut row: Vec<Vec<f64>> = vec![vec![1.0]];
    for m in 1..=n {
        let next = (0..=m.min(k))
            .map(|j| {
                let mut out: Vec<f64> = if j > 0 { row[j - 1].clone() } else { Vec::new() };
                if let Some(up) = row.get(j) {
                    out.resize(out.len().max(up.len() + j), 0.0);
                    up.iter().enumerate().for_each(|(i, c)| out[i + j] += c);
                }
                out
            })
            .collect();
        row = next;
    }
    row.pop().unwrap_or_default()
}

fn derivative(x: &mut Expander, var: &str, q: &Expr, body: &Expr, exact: bool) -> Result<Expr, String> {
    let (f, v, q) = (x.scalar(body)?, value(x, q), x.scalar(q)?);
    if matches!(f, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) {
        return Err("q 微分は、値が数 1 つの式に使ってください".into());
    }
    let t = Expr::Var(var.to_string());
    if v == Some(1.0) {
        return diff(&f, var);
    }
    if let Some(c) = super::fractional::taylor(&f, var, &Expr::Num(0.0)) {
        return Ok(sum(c.into_iter().enumerate().skip(1).map(|(k, c)| {
            let p = if k == 1 { one() } else { pow(t.clone(), num((k - 1) as f64)) };
            mul(mul(c, number(&num(k as f64), &q, v)), p)
        })));
    }
    let moved = put(&f, var, &mul(q.clone(), t.clone()));
    let ratio = div(sub(moved, f.clone()), mul(sub(q, one()), t.clone()));
    // x = 0 では商が 0/0 になる。そこでの q 微分は f′(0) と決める（f′(0) が有限のとき）
    let slope = put(&diff(&f, var)?, var, &Expr::Num(0.0));
    if exact || !value(x, &slope).is_some_and(f64::is_finite) {
        return Ok(ratio);
    }
    let case = |args: Vec<Expr>| Expr::Op { op: "case".into(), args };
    let at_zero = Expr::Op { op: "rel:=".into(), args: vec![t, Expr::Num(0.0)] };
    Ok(Expr::Op { op: "cases".into(), args: vec![case(vec![slope, at_zero]), case(vec![ratio])] })
}

fn integral(x: &mut Expander, var: &str, q: &Expr, a: &Expr, b: &Expr, body: &Expr, exact: bool) -> Result<Expr, String> {
    let v = value(x, q);
    if v == Some(1.0) {
        return Ok(Expr::Binder { op: "int".into(), var: var.into(), args: vec![a.clone(), b.clone()], body: Box::new(body.clone()) });
    }
    if let Some(v) = v.filter(|v| *v <= 0.0 || *v > 1.0) {
        return Err(format!("q 積分の和 (1−q)a Σ q^k f(a q^k) は、0 < q < 1 のときだけ収束します（今は q = {}）", shown(v)));
    }
    if a.infinity_sign().is_some() || b.infinity_sign().is_some() {
        if v.is_none() {
            return Err("q が文字のままの、∞ までの q 積分は計算できません（q のスライダーを足してください）".into());
        }
        return endless(x, (var, q, a, b), body, exact);
    }
    let own = "#q";
    let f = x.scalar(&put(body, var, &Expr::Var(own.into())))?;
    let (q, a, b) = (x.scalar(q)?, x.scalar(a)?, x.scalar(b)?);
    // 項ごとに c·t^p
    if let Some(c) = super::fractional::taylor(&f, own, &Expr::Num(0.0)) {
        if v.is_none() {
            crate::expand::add_note("q 積分は 0 < q < 1 のときの値です");
        }
        let at = |end: &Expr| {
            sum(c.iter().enumerate().map(|(k, c)| {
                let up = (k + 1) as f64;
                let p = if k == 0 { end.clone() } else { pow(end.clone(), num(up)) };
                div(mul(c.clone(), p), number(&num(up), &q, v))
            }))
        };
        return Ok(if matches!(a, Expr::Num(z) if z == 0.0) { at(&b) } else { sub(at(&b), at(&a)) });
    }
    let Some(v) = v else { return Err("q が文字のままの q 積分は、多項式だけ計算できます（q のスライダーを足してください）".into()) };
    // c·t^p（p が整数でないべき）: c b^{p+1} (1−q)/(1−q^{p+1})
    if let Expr::Call(Func::Sqrt, u) = &f {
        if u.first() == Some(&Expr::Var(own.into())) {
            let p = div(num(3.0), num(2.0));
            let at = |end: &Expr| div(mul(pow(end.clone(), p.clone()), sub(one(), q.clone())), sub(one(), pow(q.clone(), p.clone())));
            return Ok(sub(at(&b), at(&a)));
        }
    }
    if exact {
        return Err("q 積分の式の答えは、多項式と √x だけ厳密に求めます（ほかは定義の和を数値で足します）".into());
    }
    // 残り Σ_{k≥K} が 10⁻¹⁶ より小さくなるまで
    let terms = (1e-17f64.ln() / v.ln()).ceil() as usize;
    if terms > MAX_TERMS {
        return Err(format!("計算が大きすぎます: q = {} の q 積分は {terms} 項の和になります（q を 0.98 くらいまでにしてください）", shown(v)));
    }
    let side = |end: &Expr| -> Expr {
        let mut p = 1.0;
        let parts: Vec<Expr> = (0..terms)
            .map(|_| {
                let t = mul(Expr::Num(p), put(&f, own, &mul(Expr::Num(p), end.clone())));
                p *= v;
                t
            })
            .collect();
        mul(mul(Expr::Num(1.0 - v), end.clone()), sum(parts))
    };
    // 0 のそばで f が 1/x のように大きいと、項 q^k f(a q^k) が 0 に近づかない
    let mut rest = 0.0f64;
    for end in [&a, &b] {
        let Some(e) = value(x, end).filter(|e| *e != 0.0) else { continue };
        let last = v.powi(terms as i32);
        let y = value(x, &put(&f, own, &Expr::Num(e * last)));
        rest = rest.max(y.map_or(f64::INFINITY, |y| (y * last * e).abs()));
    }
    if rest.is_nan() || rest >= 1e-7 {
        return Err("0 のそばで f(x) が大きくなりすぎて、q 積分の和が収束しません".into());
    }
    crate::expand::mark_numeric();
    crate::expand::add_note(&format!("q 積分は、定義の和を {terms} 項まで足した近似（残りは {} より小さい）", if rest < 1e-15 { "10⁻¹⁵".into() } else { shown(rest / (1.0 - v)) }));
    let up = side(&b);
    Ok(if matches!(a, Expr::Num(z) if z == 0.0) { up } else { add(up, neg(side(&a))) })
}

/// 端が ∞ の q 積分（0 < q < 1）。0 から ∞ は $q^k$（k は全部の整数）の格子、正の数 $a$ から ∞ は $aq^{-k}$（$k\ge1$）の格子で足す
fn endless(x: &mut Expander, (var, q, a, b): (&str, &Expr, &Expr, &Expr), body: &Expr, exact: bool) -> Result<Expr, String> {
    let zero = || Expr::Num(0.0);
    let inf = || Expr::Num(f64::INFINITY);
    let turned = put(body, var, &Expr::Neg(Box::new(Expr::Var(var.into()))));
    let less = |e: &Expr| matches!(e.infinity_sign(), Some(-1));
    let more = |e: &Expr| matches!(e.infinity_sign(), Some(1));
    // 左が −∞: x を −x に
    if less(a) {
        if more(b) {
            let (up, down) = (endless(x, (var, q, &zero(), &inf()), body, exact)?, endless(x, (var, q, &zero(), &inf()), &turned, exact)?);
            return Ok(bin(BinOp::Add, up, down));
        }
        return endless(x, (var, q, &Expr::Neg(Box::new(b.clone())), &inf()), &turned, exact);
    }
    if !more(b) {
        return Err("q 積分の端の順が逆です（小さいほうを下に書いてください）".into());
    }
    let from = x.number(a, "q 積分の下の端")?;
    let q = x.scalar(q)?;
    let k = || Expr::Var("k′".into());
    let lead = bin(BinOp::Sub, one(), q.clone());
    // Σ (1−q) t f(t)、t = 始まり × 格子の点
    let term = |t: Expr| bin(BinOp::Mul, bin(BinOp::Mul, lead.clone(), t.clone()), put(body, var, &t));
    let far = |x: &mut Expander, start: Option<&Expr>| {
        let t = bin(BinOp::Pow, q.clone(), Expr::Neg(Box::new(k())));
        super::endless_sum(x, "k′", 1, term(start.map_or(t.clone(), |s| bin(BinOp::Mul, s.clone(), t))), exact)
    };
    if from > 0.0 {
        crate::expand::add_note("∞ までの q 積分は、下の端 a に q をくり返し割った点 a/q, a/q², … で足します");
        return Ok(far(x, Some(a)));
    }
    let near = super::endless_sum(x, "k′", 0, term(bin(BinOp::Pow, q.clone(), k())), exact);
    let whole = bin(BinOp::Add, near, far(x, None));
    if from == 0.0 {
        return Ok(whole);
    }
    let start = integral(x, var, &q, &zero(), a, body, exact)?;
    Ok(bin(BinOp::Sub, whole, start))
}

#[cfg(test)]
mod tests {
    #[test]
    fn gaussian_coefficients() {
        // [4 choose 2]_q = 1 + q + 2q² + q³ + q⁴
        assert_eq!(super::gaussian(4, 2), [1.0, 1.0, 2.0, 1.0, 1.0]);
        assert_eq!(super::gaussian(3, 0), [1.0]);
        assert_eq!(super::gaussian(5, 5), [1.0]);
        // q = 1 の和は、ふつうの二項係数
        assert_eq!(super::gaussian(7, 3).iter().sum::<f64>(), 35.0);
    }
}
