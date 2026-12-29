//! 別の関数の差の冪で展開する: $f(x)=\sum_kc_k\,(\varphi(x)-\varphi(a))^k$（$x=u-\frac{u^2}2+\cdots$、$u=e^x-1$）。
//!
//! $h=x-a$ の級数 $F(h)=f(a+h)$・$P(h)=\varphi(a+h)-\varphi(a)$ を [`crate::series`] で作り、低い次数から
//! $c_k=\dfrac{(F-\sum_{j<k}c_jP^j)\text{ の }k\text{ 次の係数}}{P_1^k}$ と決める。$g(u)=f(\varphi^{-1}(u))$ のテイラー係数 $\frac{g^{(k)}(\varphi(a))}{k!}$ と同じ数。
//!
//! $\varphi'(a)=0$ なら $\varphi$ は $a$ のまわりで 1 対 1 でない（$x^2$ の $0$）。$f$ が $\varphi$ の関数になっているとき（$\cos x$ を $x^2$ の冪で）だけ
//! 答え、ほかはわけを言って断る

use crate::diff::{add, mul, pow, sub};
use crate::expand::{Expander, Val};
use crate::parser::Expr;
use num_complex::Complex64 as C;

const ZERO: C = C { re: 0.0, im: 0.0 };

/// 冪の数の限り
const MOST: usize = 20;

fn product(a: &[C], b: &[C]) -> Vec<C> {
    (0..a.len()).map(|k| (0..=k).map(|j| a[j] * b[k - j]).sum()).collect()
}

/// 係数 $c_0,\dots,c_n$ の答え
pub(crate) enum Found {
    Coefficients(Vec<C>),
    /// $\varphi-\varphi(a)$ が $m\ge2$ 次から始まり、$f$ が $\varphi$ の関数でない
    Folded(usize),
    /// $\varphi$ が一定
    Constant,
}

/// $F=\sum c_kP^k$ となる $c_0,\dots,c_n$（`f`・`p` は、同じ長さの係数の並び。$p_0=0$）
pub(crate) fn solve(f: &[C], p: &[C], n: usize) -> Found {
    let size = p.iter().map(|c| c.norm()).fold(0.0, f64::max);
    let Some(m) = p.iter().position(|c| c.norm() > 1e-12 * size && c.norm() > 0.0) else { return Found::Constant };
    let scale = f.iter().map(|c| c.norm()).fold(1e-300, f64::max);
    let mut rest = f.to_vec();
    let mut power = vec![ZERO; f.len()];
    power[0] = C::new(1.0, 0.0);
    let mut out = Vec::new();
    for k in 0..=n {
        if (0..(m * k).min(rest.len())).any(|j| rest[j].norm() > 1e-9 * scale) {
            return Found::Folded(m);
        }
        let Some(lead) = rest.get(m * k) else { break };
        let c = lead / p[m].powu(k as u32);
        for (r, q) in rest.iter_mut().zip(&power) {
            *r -= c * q;
        }
        out.push(c);
        power = product(&power, p);
    }
    Found::Coefficients(out)
}

/// 展開の相手の関数 φ の式と、その文字。変数の名前（組）なら None（ふつうのテイラー展開）
fn along(x: &mut Expander, phi: &Expr) -> Result<Option<(Expr, String)>, String> {
    let body = match phi {
        Expr::Tuple(_) => return Ok(None),
        Expr::Var(_) => match x.val(phi) {
            // 決めた 1 変数の関数の名前
            Ok(Val::Fn { arity: 1, body }) => return Ok(Some((crate::expand::apply_body(&body, &[Expr::Var("x".into())]), "x".into()))),
            _ => return Ok(None),
        },
        e => match x.val(e)? {
            Val::S(s) => s,
            Val::Fn { arity: 1, body } => crate::expand::apply_body(&body, &[Expr::Var("x".into())]),
            Val::Fn { .. } => return Err("展開の相手の関数は、1 変数にしてください".into()),
        },
    };
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    names.retain(|v| !x.params.contains_key(v.as_str()));
    names.sort();
    names.dedup();
    match names.as_slice() {
        [v] => Ok(Some((body, v.clone()))),
        [] => Err("展開の相手の関数 φ(x) に、変数がありません（Taylor(x, e^x, 0, 5) のように書いてください）".into()),
        v => Err(format!("展開の相手の関数の変数は 1 つにしてください（今は {}）", v.join(", "))),
    }
}

/// `@taylor(f, φ(x), a, n)` の式。2 つ目が変数の名前なら None
pub(crate) fn expand(x: &mut Expander, f: &Expr, phi: &Expr, center: &Expr, order: &Expr, least: usize) -> Result<Option<Expr>, String> {
    let Some((phi, var)) = along(x, phi)? else { return Ok(None) };
    let n = x.integer(order, "展開の冪の数")?;
    if !(0..=MOST as i64).contains(&n) {
        return Err(format!("別の関数の冪での展開は、0〜{MOST} 乗までにしてください"));
    }
    let n = n as usize;
    let center = x.scalar(center)?;
    let a = x.constant_value(&center).filter(|a| a.im == 0.0 && a.re.is_finite()).ok_or("展開の中心は、数とスライダーだけで書いた実数にしてください")?;
    let body = match x.val(f)? {
        Val::S(s) => s,
        Val::Fn { arity: 1, body } => crate::expand::apply_body(&body, &[Expr::Var(var.clone())]),
        Val::Fn { .. } => return Err("展開する関数は、1 変数にしてください".into()),
    };
    let mut coefficients = None;
    let mut fold = 0;
    // φ − φ(a) が m 次から始まるときは、m 倍の次数まで要る
    for m in [1, 2, 3, 4, 6, 8] {
        let order = (m * n).max(8);
        let series = |e: &Expr| crate::series::taylor(e, &var, a, order, &|e| x.constant_value(e)).filter(|c| c.iter().all(|c| c.re.is_finite() && c.im.is_finite()));
        let at = crate::critical::num_text(a.re);
        let fs = series(&body).ok_or_else(|| format!("{var} = {at} のまわりで、f のべき級数を計算できません（値が無いか、場合分け・折れ目があります）"))?;
        let mut ps = series(&phi).ok_or_else(|| format!("{var} = {at} のまわりで、φ のべき級数を計算できません（値が無いか、場合分け・折れ目があります）"))?;
        ps[0] = ZERO;
        match solve(&fs, &ps, n) {
            Found::Coefficients(c) if c.len() > n => {
                coefficients = Some(c);
                break;
            }
            Found::Coefficients(_) => {}
            Found::Folded(m) => {
                fold = m;
                break;
            }
            Found::Constant => return Err("展開の相手の関数 φ が一定なので、その冪では展開できません".into()),
        }
    }
    let Some(c) = coefficients else {
        let at = crate::critical::num_text(a.re);
        let why = if fold % 2 == 0 {
            format!("u = φ({var}) − φ({at}) の同じ値に、{var} = {at} の左と右の 2 つの点が来ます。左の枝と右の枝では逆の関数が違い、どちらも u の整数の冪では書けません。枝を選ぶなら、中心を {at} の右か左へ少し動かしてください（右の枝なら {var} > {at}）")
        } else {
            format!("逆の関数は 1 つに決まりますが、u = φ({var}) − φ({at}) の 1/{fold} 乗が要るので、u の整数の冪では書けません")
        };
        return Err(if fold == 0 { "係数を決められませんでした".into() } else { format!("φ′({at}) = 0 なので、{var} = {at} を中心に φ({var}) − φ({at}) の冪では展開できません。{why}") });
    };
    let start = x.constant_value(&phi.substitute(&|v| (v == var).then(|| center.clone()))).ok_or("φ(a) の値を計算できません")?;
    let step = if start == ZERO { phi.clone() } else { sub(phi.clone(), Expr::Num(start.re)) };
    let scale = c.iter().map(|c| c.norm()).fold(1e-300, f64::max);
    let mut terms = Vec::new();
    let mut shown = Vec::new();
    for (k, c) in c.iter().enumerate().filter(|(k, _)| *k >= least) {
        if c.im.abs() > 1e-9 * scale {
            return Err("係数が実数にならないので、展開できません".into());
        }
        let v = if c.re.abs() <= 1e-13 * scale { 0.0 } else { c.re };
        shown.push((vec![k], C::new(v, 0.0)));
        if v != 0.0 {
            terms.push(if k == 0 { Expr::Num(v) } else { mul(Expr::Num(v), pow(step.clone(), Expr::Num(k as f64))) });
        }
    }
    let text = crate::expand::taylor_text(n, &["u".into()], &[0.0], &shown);
    crate::expand::add_note(&format!("{}、u = φ({var}) − φ({})", super::part_text(text, n, least, &None).replacen("次の項だけ", "乗の項だけ", 1), crate::critical::num_text(a.re)));
    Ok(Some(terms.into_iter().reduce(add).unwrap_or(Expr::Num(0.0))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(v: &[f64]) -> Vec<C> {
        v.iter().map(|v| C::new(*v, 0.0)).collect()
    }

    fn got(f: &[f64], p: &[f64], n: usize) -> Vec<f64> {
        match solve(&real(f), &real(p), n) {
            Found::Coefficients(c) => c.iter().map(|c| c.re).collect(),
            _ => panic!("係数が決まらない"),
        }
    }

    #[test]
    fn coefficients() {
        // x を u = e^x − 1 で: ln(1+u)
        let c = got(&[0.0, 1.0, 0.0, 0.0, 0.0], &[0.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0], 4);
        for (a, b) in c.iter().zip([0.0, 1.0, -0.5, 1.0 / 3.0, -0.25]) {
            assert!((a - b).abs() < 1e-12, "{c:?}");
        }
        // cos x を x² で
        let c = got(&[1.0, 0.0, -0.5, 0.0, 1.0 / 24.0, 0.0, -1.0 / 720.0], &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0], 3);
        assert_eq!(c, [1.0, -0.5, 1.0 / 24.0, -1.0 / 720.0]);
        assert!(matches!(solve(&real(&[0.0, 1.0, 0.0]), &real(&[0.0, 0.0, 1.0]), 1), Found::Folded(2)));
        assert!(matches!(solve(&real(&[0.0, 1.0, 0.0, 0.0]), &real(&[0.0, 0.0, 0.0, 1.0]), 1), Found::Folded(3)));
        assert!(matches!(solve(&real(&[0.0, 1.0]), &real(&[0.0, 0.0]), 1), Found::Constant));
    }
}
