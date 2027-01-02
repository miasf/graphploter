//! 図を描く行に添える、「両辺がどの x でも等しい」「上の行の定義と同じ」の答え。図と種類の文は変えず、注だけを足す。
//!
//! | 行 | 注 |
//! |---|---|
//! | $x^4-1=(x-1)(x+1)(x^2+1)$・$\frac{x^2-1}{x-1}=x+1$（$x\ne1$ と書いても） | 両辺が決まるどの x でも等しい（真）。恒等式 |
//! | $P(x)=x^3-6x^2+11x-6$ の下の $P(x)=(x-1)(x-2)(x-3)$ | 上の行の P(x) と、どの x でも同じ（真） |
//! | 同じ $P$ の下の $P(x)=(x-1)(x-2)(x+3)$ | 上の行の P(x) とは違う（偽） |

use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::parser::{BinOp, Expr};

/// 差がいつも 0 か。文字は `free`
fn gap(l: &Expr, r: &Expr, free: &[String], params: &Params) -> Option<Zero> {
    let d = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let (t, asm) = vanish::expr_with(&d, params, free).ok()?;
    Some(if t.is_zero() { Zero::Always(false) } else { vanish::decide(&t, &asm, &[], params) })
}

fn vars(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 決めた関数の値があるか
fn applies(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Apply { name, .. } if crate::expand::is_defined(name)));
        None
    });
    hit.get()
}

const MARKS: [char; 21] = ['@', ';', '⇔', '⇒', '∧', '∨', '∈', '⦃', '⟦', '<', '>', '≤', '≥', '∣', '\'', '_', '∞', '≈', '≡', '[', '…'];

/// `l` と `r` が、両辺の決まるどの文字の値でも等しいと示せるか
pub(super) fn always(l: &str, r: &str, free: &[String], params: &Params) -> bool {
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t, &names).ok();
    let (Some(l), Some(r)) = (read(l), read(r)) else { return false };
    matches!(gap(&l, &r, free, params), Some(Zero::Always(false)))
}

/// 座標の等式が恒等式なら、その注。$z$ だけの式は複素数とも読めるので、どちらでも同じになる整関数（多項式・$\sin$・$\cos$・指数・双曲線）だけ
pub(super) fn identity(source: &str, params: &Params, judged: bool) -> Option<String> {
    // 分数・根号・三角関数・絶対値・対数のない等式は、見れば分かる
    if !source.contains('=') || source.contains(MARKS) {
        return None;
    }
    // f(-x)=-f(x) は、f の中身を開けば計算になる
    let plain = !(source.contains('/') || ["sin", "cos", "tan", "sqrt", "abs(", "ln", "log", "^("].iter().any(|w| source.contains(w)));
    // 先の段が真偽を答えた行は、そのまま
    if plain && (!source.contains('(') || judged) {
        return None;
    }
    // f(x)=x² は、f を決める行
    if crate::parser::definition_head(source).is_some() {
        return None;
    }
    // 後ろの条件 x≠1
    let (whole, given) = match source.split_once(',') {
        Some((a, b)) if b.contains('≠') && !b.contains('=') => (a, true),
        Some(_) => return None,
        None if source.contains('≠') => return None,
        None => (source, false),
    };
    let (l, r) = whole.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let names = crate::expand::names();
    let (l, r) = (crate::parser::parse_with(l, &names).ok()?, crate::parser::parse_with(r, &names).ok()?);
    if plain && !(applies(&l) && applies(&r)) {
        return None;
    }
    let used = [vars(&l), vars(&r)].concat();
    let axes = |v: &String| matches!(v.as_str(), "x" | "y" | "z") && !params.contains_key(v);
    let mut free: Vec<String> = used.iter().filter(|v| axes(v)).cloned().collect();
    free.sort();
    free.dedup();
    if free.is_empty() || used.iter().any(|v| !axes(v) && !params.contains_key(v)) || matches!(l, Expr::Var(_)) {
        return None;
    }
    if free == ["z"] && ["abs", "sqrt", "ln", "log", "surd", "^(1/", "^((1)/", "conj", "Re", "Im", "arg", "asin", "acos", "atan", "@"].iter().any(|w| whole.contains(w)) {
        return None;
    }
    if free.len() > 1 && !alike(&l, &r, &free, params) {
        return None;
    }
    let now = match gap(&l, &r, &free, params)? {
        Zero::Always(now) => now,
        Zero::Unknown if free.len() == 1 && free[0] == "x" && steady(&l, &r, params) => false,
        _ => return None,
    };
    let when = if now { "スライダーの今の値で、" } else { "" };
    Some(format!("{when}{}両辺が決まるどの {} でも等しい（真）。恒等式です", if given { "条件の下で、" } else { "" }, if let [v] = free.as_slice() { v.clone() } else { format!("({})", free.join(", ")) }))
}

/// 逆三角関数の等式 $\sin^{-1}x+\cos^{-1}x=\frac\pi2$: 差の導関数が 0 で、$x=0$ で等しく、値のある所が $0$ を含む 1 つの区間なら、いつも等しい
fn steady(l: &Expr, r: &Expr, params: &Params) -> bool {
    use crate::functions::Func::{Acos, Asin, Atan};
    let arc = std::cell::Cell::new(false);
    let d = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let _ = d.rewrite(&|e| {
        arc.set(arc.get() || matches!(e, Expr::Call(Asin | Acos | Atan, _)));
        None
    });
    let free = ["x".to_string()];
    if !arc.get() {
        return false;
    }
    let Ok((t, asm)) = vanish::expr_with(&d, params, &free) else { return false };
    let Ok(slope) = crate::exact::diff::diff(&t, "x") else { return false };
    if !slope.is_zero() && vanish::decide(&slope, &asm, &[], params) != Zero::Always(false) {
        return false;
    }
    // 割り算のある式は、途中に値の無い点がありうる。分母は、平方根（0 になる所の無いもの）だけを、値で確かめる
    let Some(p) = crate::expand::expand(&d, params).ok().and_then(|e| crate::eval::Program::compile_with(&e, &["x"], params).ok()) else { return false };
    let xs: Vec<f64> = (-400..=400).map(|k| f64::from(k) / 20.0).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[&xs], &mut out);
    let real: Vec<bool> = out.iter().map(|v| v.re.is_finite() && v.im.abs() < 1e-12).collect();
    let (Some(a), Some(b)) = (real.iter().position(|v| *v), real.iter().rposition(|v| *v)) else { return false };
    if !real[a..=b].iter().all(|v| *v) || !(a..=b).contains(&400) || out[a..=b].iter().any(|v| v.re.abs() > 1e-9) {
        return false;
    }
    let at = d.substitute(&|v| (v == "x").then_some(Expr::Num(0.0)));
    vanish::expr_with(&at, params, &[]).is_ok_and(|(t, asm)| t.is_zero() || vanish::decide(&t, &asm, &[], params) == Zero::Always(false))
}

/// 3 つの点の値が同じか（違えば恒等式でないので、式の計算をしない。描くたびに通るので）
fn alike(l: &Expr, r: &Expr, free: &[String], params: &Params) -> bool {
    let names: Vec<&str> = free.iter().map(String::as_str).collect();
    let program = |e: &Expr| crate::expand::expand(e, params).ok().and_then(|e| crate::eval::Program::compile_with(&e, &names, params).ok());
    let (Some(p), Some(q)) = (program(l), program(r)) else { return false };
    [[0.7, 1.3, 0.4], [1.6, 0.3, 2.1], [0.2, 0.9, 1.1]].iter().all(|at| {
        let columns: Vec<[f64; 1]> = at.iter().map(|v| [*v]).collect();
        let point: Vec<&[f64]> = columns[..free.len()].iter().map(|c| c.as_slice()).collect();
        let value = |p: &crate::eval::Program| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&point, &mut out);
            out[0]
        };
        let (a, b) = (value(&p), value(&q));
        // 値の無い点では決めない
        !(a - b).is_finite() || (a - b).norm() <= 1e-9 * (1.0 + a.norm().max(b.norm()))
    })
}

/// 上の行でもう決めた関数を、もう一度決める行
pub(super) fn again(source: &str, params: &Params) -> Option<String> {
    if source.contains(MARKS) {
        return None;
    }
    let (name, args) = crate::parser::definition_head(source).filter(|h| (1..=3).contains(&h.1.len()) && !h.1.iter().any(|a| params.contains_key(a)))?;
    let names = crate::expand::names();
    let body = |l: &str| crate::parser::parse_with(l.split_once('=')?.1, &names).ok();
    let first = super::others(source).into_iter().find(|l| !l.contains(MARKS) && crate::parser::definition_head(l).is_some_and(|h| h.0 == name && h.1.len() == args.len()))?;
    let (_, own_args) = crate::parser::definition_head(&first)?;
    let (a, b) = (body(&first)?, body(source)?);
    let called = std::cell::Cell::new(false);
    b.rewrite(&|e| {
        called.set(called.get() || matches!(e, Expr::Apply { .. }));
        None
    });
    let called = called.get();
    let a = a.substitute(&|v| own_args.iter().position(|n| n == v).map(|k| Expr::Var(args[k].clone())));
    let used = [vars(&a), vars(&b)].concat();
    if used.iter().any(|v| !args.contains(v) && !params.contains_key(v)) || crate::antiderivatives::mentions(&b, std::slice::from_ref(&name)) {
        return None;
    }
    let list = args.iter().map(|a| crate::expand::screen_name(a)).collect::<Vec<_>>().join(", ");
    let head = format!("{}({list})", crate::expand::screen_name(&name));
    match gap(&a, &b, &args, params)? {
        Zero::Always(now) => Some(format!("{}上の行の {head} と、どの {list} でも同じ（真）", if now { "スライダーの今の値で、" } else { "" })),
        // $f(z)=z^2+3$・$f(t)=g(t)$・$f(x)=0$ は、違えば方程式
        Zero::Never(..) if args[0] != "x" || called || !vars(&b).contains(&args[0]) => None,
        Zero::Never(at, _) => {
            let at = at.iter().filter(|p| args.contains(&p.0)).map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), crate::forms::shown(v))).collect::<Vec<_>>().join("、");
            Some(format!("上の行の {head} とは違う（偽）{}。ほかの行の {} には、上の行を使います", if at.is_empty() { String::new() } else { format!("。反例: {at}") }, crate::expand::screen_name(&name)))
        }
        Zero::Unknown => None,
    }
}
