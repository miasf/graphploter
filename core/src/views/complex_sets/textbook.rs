//! 複素数の文の、教科書の書き方のままの形を、判定が読める同じ真偽の文に直す。
//!
//! | 書いた文 | 直した文 |
//! |---|---|
//! | $\forall z\in\mathbb C\,(z\ne0\Rightarrow\varphi)$ | $\forall z\in\mathbb C\setminus\{0\}\ \varphi$（[`ranged`]。文の段で） |
//! | $\lvert\lvert z\rvert-\lvert w\rvert\rvert\le R$（中身が実数） | $\lvert z\rvert-\lvert w\rvert\le R\ \land\ -(\lvert z\rvert-\lvert w\rvert)\le R$ |
//! | $\exists k\in\mathbb Z\ \operatorname{Arg}(zw)=\operatorname{Arg}z+\operatorname{Arg}w+2\pi k$ | 両辺の偏角が、$2\pi$ の倍数の差で同じ。文字ごとの指数を比べる |
//! | $\exists c\in\mathbb C\ \lim_{h\to0}\frac{f(z+h)-f(z)}h=c$ | $h$ は複素数。向きによって比の値が違えば、極限は無い |

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

/// 頭の `@forall(z∈ℂ)` の並びの後ろの、仮定 `z≠0∧w≠0⇒` を、範囲 `ℂ∖⦃0⦄` に
pub(crate) fn ranged(line: &str) -> Option<String> {
    let mut rest = line.trim();
    let mut heads: Vec<(String, String)> = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall") {
        let end = crate::views::set_of_sets::matching(r)?;
        let (n, s) = r[1..end].split_once('∈')?;
        heads.push((n.trim().into(), s.trim().into()));
        rest = r[end + 1..].trim_start();
    }
    if !heads.iter().any(|h| h.1 == "ℂ") {
        return None;
    }
    let body = crate::views::set_of_sets::bare(rest);
    let parts = crate::views::set_of_sets::split(body, |c| matches!(c, '⇒'));
    let [given, claim] = parts.as_slice() else { return None };
    if crate::views::set_of_sets::split(body, |c| matches!(c, '⇔' | '∨')).len() > 1 {
        return None;
    }
    let mut kept: Vec<String> = Vec::new();
    let mut hit = false;
    for p in crate::views::set_of_sets::split(crate::views::set_of_sets::bare(given), |c| c == '∧') {
        let p = crate::views::set_of_sets::bare(p);
        // z, w ≠ 0 と、z ≠ 0
        let names: Option<Vec<&str>> = p.strip_suffix("≠0").map(|n| n.split(',').map(str::trim).collect());
        match names.filter(|v| v.iter().all(|n| heads.iter().any(|h| h.0 == *n && h.1 == "ℂ"))) {
            Some(v) => {
                hit = true;
                heads.iter_mut().filter(|h| v.contains(&h.0.as_str())).for_each(|h| h.1 = "ℂ∖⦃0⦄".into());
            }
            None => kept.push(p.to_string()),
        }
    }
    if !hit {
        return None;
    }
    let heads: String = heads.iter().map(|(n, s)| format!("@forall({n}∈{s}) ")).collect();
    Some(if kept.is_empty() { format!("{heads}{}", claim.trim()) } else { format!("{heads}{}⇒{}", kept.join("∧"), claim.trim()) })
}

/// 値がいつも実数と、式の形で分かるか
fn real(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => *c != Constant::I,
        Expr::Neg(a) => real(a),
        Expr::Bin(_, a, b) => real(a) && real(b),
        Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Arg, _) => true,
        _ => false,
    }
}

/// 頭の ∀ を、「かつ」の 1 つずつに分ける
fn over_parts(f: &Formula) -> Option<Formula> {
    match f {
        Formula::Quant { exists: false, var, range, body } => {
            let inner = over_parts(body)?;
            let each = |g: Formula| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(g) };
            Some(match inner {
                Formula::And(v) => Formula::And(v.into_iter().map(each).collect()),
                g => each(g),
            })
        }
        Formula::Chain(c) if c.rels.len() == 1 => {
            let chain = |a: Expr, r: Rel, b: Expr| Formula::Chain(crate::parser::Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0; 2] });
            // |E| ≤ R・R ≥ |E|
            let (small, r, big) = match c.rels[0] {
                r @ (Rel::Le | Rel::Lt) => (&c.exprs[0], r, &c.exprs[1]),
                Rel::Ge => (&c.exprs[1], Rel::Le, &c.exprs[0]),
                Rel::Gt => (&c.exprs[1], Rel::Lt, &c.exprs[0]),
                Rel::Eq => return None,
            };
            let Expr::Call(Func::Abs, a) = small else { return None };
            let e = a.first().filter(|e| real(e) && !matches!(e, Expr::Call(..)))?;
            let turned = match e {
                Expr::Bin(BinOp::Sub, a, b) => Expr::Bin(BinOp::Sub, b.clone(), a.clone()),
                e => Expr::Neg(Box::new(e.clone())),
            };
            Some(Formula::And(vec![chain(e.clone(), r, big.clone()), chain(turned, r, big.clone())]))
        }
        _ => None,
    }
}

/// 積・累乗・共役だけの式の、文字ごとの偏角の係数。正の数の倍は 0
fn angles(e: &Expr, by: i64, out: &mut Vec<(String, i64)>) -> Option<()> {
    match e {
        Expr::Var(n) => {
            match out.iter_mut().find(|x| x.0 == *n) {
                Some(x) => x.1 += by,
                None => out.push((n.clone(), by)),
            }
            Some(())
        }
        Expr::Num(v) if *v > 0.0 => Some(()),
        Expr::Call(Func::Abs, _) => Some(()),
        Expr::Call(Func::Conj, a) if a.len() == 1 => angles(&a[0], -by, out),
        Expr::Bin(BinOp::Mul, a, b) => {
            angles(a, by, out)?;
            angles(b, by, out)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            angles(a, by, out)?;
            angles(b, -by, out)
        }
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k.fract() == 0.0 && k.abs() < 100.0 => angles(a, by * k as i64, out),
            Expr::Neg(ref k) => match **k {
                Expr::Num(k) if k.fract() == 0.0 && k.abs() < 100.0 => angles(a, -by * k as i64, out),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// 左 − 右 を、偏角の和と $\pi$ の倍数・$k$ の係数に分ける
#[derive(Default)]
struct Turn {
    letters: Vec<(String, i64)>,
    /// $\pi$ の倍数
    half: i64,
    /// $\pi k$ の倍数
    free: i64,
}

fn linear(e: &Expr, by: i64, k: &str, out: &mut Turn) -> Option<()> {
    match e {
        Expr::Num(0.0) => Some(()),
        Expr::Neg(a) => linear(a, -by, k, out),
        Expr::Bin(BinOp::Add, a, b) => {
            linear(a, by, k, out)?;
            linear(b, by, k, out)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            linear(a, by, k, out)?;
            linear(b, -by, k, out)
        }
        Expr::Call(Func::Arg, a) if a.len() == 1 => angles(&a[0], by, &mut out.letters),
        // c·Arg z・2πk・π
        e => {
            fn parts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
                match e {
                    Expr::Bin(BinOp::Mul, a, b) => {
                        parts(a, out);
                        parts(b, out);
                    }
                    e => out.push(e),
                }
            }
            let mut v = Vec::new();
            parts(e, &mut v);
            let (mut c, mut pi, mut letter, mut angle) = (by, 0, 0, None);
            for p in v {
                match p {
                    Expr::Num(n) if n.fract() == 0.0 && n.abs() < 100.0 => c *= *n as i64,
                    Expr::Const(Constant::Pi) => pi += 1,
                    Expr::Var(n) if n == k => letter += 1,
                    Expr::Call(Func::Arg, a) if a.len() == 1 && angle.is_none() => angle = Some(&a[0]),
                    _ => return None,
                }
            }
            match (angle, pi, letter) {
                (Some(a), 0, 0) => angles(a, c, &mut out.letters),
                (None, 1, 0) => {
                    out.half += c;
                    Some(())
                }
                (None, 1, 1) => {
                    out.free += c;
                    Some(())
                }
                _ => None,
            }
        }
    }
}

/// 偏角どうしが $2\pi$ の倍数の差で等しい文の真偽
fn turning(f: &Formula) -> Option<bool> {
    let mut f = f;
    let mut names = Vec::new();
    while let Formula::Quant { exists: false, var, range: Some(range), body } = f {
        // 0 を除いた複素数の全体
        let SetE::Diff(a, b) = &**range else { return None };
        if !matches!(&**a, SetE::Numbers('ℂ')) || !matches!(&**b, SetE::Finite(v) if matches!(v.as_slice(), [Expr::Num(0.0)])) {
            return None;
        }
        names.push(var.clone());
        f = body;
    }
    let Formula::Quant { exists: true, var: k, range: Some(range), body } = f else { return None };
    let Formula::Chain(c) = &**body else { return None };
    if !matches!(&**range, SetE::Numbers('ℤ')) || c.rels != [Rel::Eq] || names.is_empty() {
        return None;
    }
    let mut t = Turn::default();
    linear(&c.exprs[0], 1, k, &mut t)?;
    linear(&c.exprs[1], -1, k, &mut t)?;
    if t.letters.iter().any(|(n, _)| !names.contains(n)) || t.free.abs() != 2 {
        return None;
    }
    // 文字の偏角の係数が残れば、その文字を回すと外れる。残らなければ、π の倍数が偶数か
    Some(t.letters.iter().all(|x| x.1 == 0) && t.half % 2 == 0)
}

/// 差の商の極限があるか: $\exists c\in\mathbb C\ \lim_{h\to0}E(h)=c$
fn limits(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let mut f = f;
    let mut names = Vec::new();
    while let Formula::Quant { exists: false, var, range: Some(range), body } = f {
        matches!(&**range, SetE::Numbers('ℂ')).then_some(())?;
        names.push(var.clone());
        f = body;
    }
    let Formula::Quant { exists: true, var: c, range: Some(range), body } = f else { return None };
    let Formula::Chain(chain) = &**body else { return None };
    if !matches!(&**range, SetE::Numbers('ℂ')) || chain.rels != [Rel::Eq] {
        return None;
    }
    let is_c = |e: &Expr| matches!(e, Expr::Var(v) if v == c);
    let side = if is_c(&chain.exprs[1]) { &chain.exprs[0] } else if is_c(&chain.exprs[0]) { &chain.exprs[1] } else { return None };
    let Expr::Binder { op, var: h, args, body } = side else { return None };
    if op != "lim" || !matches!(args.as_slice(), [Expr::Num(0.0)]) {
        return None;
    }
    let e = crate::expand::isolated(|| crate::expand::expand(body, params)).ok()?;
    // 複素数の微分ができない関数（共役・絶対値・実部など）が h に掛かるか
    let (broken, plain) = (std::cell::Cell::new(false), std::cell::Cell::new(true));
    let _ = e.rewrite(&|x| {
        if let Expr::Call(g, a) = x {
            if a.iter().any(|a| a.uses_var(h)) {
                broken.set(broken.get() || matches!(g, Func::Conj | Func::Abs | Func::Re | Func::Im | Func::Arg));
                plain.set(plain.get() && matches!(g, Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh));
            }
        }
        None
    });
    let value = |at: &[(f64, f64)], w: (f64, f64)| -> Option<num_complex::Complex64> {
        let number = |(a, b): (f64, f64)| Expr::Bin(BinOp::Add, Box::new(Expr::Num(a)), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(b)), Box::new(Expr::Const(Constant::I)))));
        let put = e.substitute(&|n| if n == h { Some(number(w)) } else { names.iter().position(|m| m == n).map(|k| number(at[k])) });
        let p = crate::eval::Program::compile_with(&put, &[], params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    const EPS: f64 = 1e-6;
    let points = [(1.0, 0.0), (0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (2.0, -1.0)];
    if broken.get() {
        let at: Vec<(f64, f64)> = Vec::new();
        for k in 0..if names.is_empty() { 1 } else { points.len() } {
            let at: Vec<(f64, f64)> = if names.is_empty() { at.clone() } else { (0..names.len()).map(|j| points[(k + j) % points.len()]).collect() };
            let (Some(a), Some(b)) = (value(&at, (EPS, 0.0)), value(&at, (0.0, EPS))) else { continue };
            // 近づく向きで比の値がはっきり違う
            if (a - b).norm() > 1e-2 && a.norm().max(b.norm()) < 1e4 {
                let shown = |(a, b): (f64, f64)| super::statement::text(&(Expr::Num(a), if b < 0.0 { Expr::Neg(Box::new(Expr::Num(-b))) } else { Expr::Num(b) }));
                return Some((false, names.iter().zip(&at).map(|(n, p)| (n.clone(), format!("= {}", shown(*p)))).collect()));
            }
        }
        return None;
    }
    // 多項式・指数関数・三角関数だけの差の商 (f(z+h)−f(z))/h: 分子が h = 0 で 0 なら、極限は f の微分
    let Expr::Bin(BinOp::Div, top, by) = &e else { return None };
    if !matches!(&**by, Expr::Var(v) if v == h) || !plain.get() {
        return None;
    }
    let quotient = std::cell::Cell::new(false);
    let _ = top.rewrite(&|x| {
        let bad = match x {
            Expr::Bin(BinOp::Div, _, b) => !matches!(**b, Expr::Num(_)),
            Expr::Bin(BinOp::Pow, a, b) => !matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) && !matches!(**a, Expr::Const(Constant::E)),
            _ => false,
        };
        quotient.set(quotient.get() || bad);
        None
    });
    let start = top.substitute(&|n| (n == h).then_some(Expr::Num(0.0)));
    let zero = crate::exact::vanish::expr_with(&start, params, &names).is_ok_and(|(t, a)| matches!(crate::exact::vanish::decide(&t, &a, &[], params), crate::exact::vanish::Zero::Always(_)));
    (!quotient.get() && zero).then(|| (true, Vec::new()))
}

/// 直した文か、答え
pub(super) enum Read {
    Same(Formula),
    Known(bool, Vec<(String, String)>, &'static str),
}

pub(super) fn read(f: &Formula, params: &Params) -> Option<Read> {
    if let Some(t) = turning(f) {
        return Some(Read::Known(t, Vec::new(), "Arg の和と差を、z = |z|e^{i Arg z} の積の指数として比べました（2π の倍数の差は同じ向き）"));
    }
    if let Some((t, at)) = limits(f, params) {
        return Some(Read::Known(t, at, if t { "h は複素数。比の極限は、どの向きから近づいても f の微分になります" } else { "h は複素数。実軸の向きと虚軸の向きから近づくと、比の値が違うので、極限はありません" }));
    }
    over_parts(f).map(Read::Same)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premises_become_ranges() {
        assert_eq!(ranged("@forall(z∈ℂ) @forall(w∈ℂ) z≠0∧w≠0⇒zw≠0").as_deref(), Some("@forall(z∈ℂ∖⦃0⦄) @forall(w∈ℂ∖⦃0⦄) zw≠0"));
        assert_eq!(ranged("@forall(z∈ℂ) z≠0∧abs(z)<1⇒z=z").as_deref(), Some("@forall(z∈ℂ∖⦃0⦄) abs(z)<1⇒z=z"));
        assert_eq!(ranged("@forall(x∈ℝ) x≠0⇒x=x"), None);
        assert_eq!(ranged("@forall(z∈ℂ) z=1⇒z=z"), None);
    }

    #[test]
    fn angles_add_up_to_full_turns() {
        let truth = |t: &str| turning(&crate::parser::parse_formula(t, &[]).unwrap());
        let two = "@forall(z∈ℂ∖⦃0⦄) @forall(w∈ℂ∖⦃0⦄) @exists(k∈ℤ) ";
        assert_eq!(truth(&format!("{two}arg(z*w)=arg(z)+arg(w)+2*pi*k")), Some(true));
        assert_eq!(truth(&format!("{two}arg(z/w)=arg(z)-arg(w)+2*pi*k")), Some(true));
        assert_eq!(truth(&format!("{two}arg(z*w)=arg(z)-arg(w)+2*pi*k")), Some(false));
        assert_eq!(truth(&format!("{two}arg(z*w)=arg(z)+arg(w)+pi*k")), None);
        assert_eq!(truth("@forall(z∈ℂ∖⦃0⦄) @exists(n∈ℤ) arg(conj(z))=-arg(z)+2*pi*n"), Some(true));
    }
}
