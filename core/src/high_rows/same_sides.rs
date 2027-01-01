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

const MARKS: [char; 21] = ['@', ';', '⇔', '⇒', '∧', '∨', '∈', '⦃', '⟦', '<', '>', '≤', '≥', '∣', '\'', '_', '∞', '≈', '≡', '[', '…'];

/// x だけの等式が恒等式なら、その注
pub(super) fn identity(source: &str, params: &Params) -> Option<String> {
    // 分数・根号・三角関数・絶対値・対数のない等式は、見れば分かる
    if !source.contains('=') || source.contains(MARKS) || !(source.contains('/') || ["sin", "cos", "tan", "sqrt", "abs(", "ln", "log", "^("].iter().any(|w| source.contains(w))) {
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
    let used = [vars(&l), vars(&r)].concat();
    if !used.iter().any(|v| v == "x") || used.iter().any(|v| v != "x" && !params.contains_key(v)) || !vars(&l).iter().any(|v| v == "x") || !vars(&r).iter().any(|v| v == "x") {
        return None;
    }
    let free = ["x".to_string()];
    let Zero::Always(now) = gap(&l, &r, &free, params)? else { return None };
    let when = if now { "スライダーの今の値で、" } else { "" };
    Some(format!("{when}{}両辺が決まるどの x でも等しい（真）。恒等式です", if given { "条件の下で、" } else { "" }))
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
