//! 図を描く行に添える、「上の行の定義と同じ」の答え（恒等式の図は `claim.rs` が「恒等式」と書く）。図と種類の文は変えず、注だけを足す。
//!
//! | 行 | 注 |
//! |---|---|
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
