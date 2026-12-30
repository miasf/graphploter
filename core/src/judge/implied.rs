//! 省いて書いた ∀（ε–δ・ε–N の文の、教科書の書き方）。
//!
//! $\forall\varepsilon>0\ \exists\delta>0\ (|x|<\delta\Rightarrow|x^2|<\varepsilon)$ の $x$ や、$\exists N\in\mathbb N\ (n\ge N\Rightarrow\dots)$ の $n$ には、
//! 「どの $x$ でも」が省かれている。∀ で始まり ∃ で終わる量化の列の中身が $A\Rightarrow B$ で、$A$ に決めていない文字があるときだけ、
//! ∃ のすぐ後に ∀ を補う（読みは注に書く）。
//!
//! $a$・$x_0$・$c$ のような、点を表す文字は補わない（補うと、点での連続が一様連続の文に変わる）

use super::*;

/// 動く文字として書く習慣のある文字
const MOVING: [&str; 14] = ["x", "y", "z", "t", "s", "u", "v", "w", "n", "m", "k", "l", "i", "j"];

/// 量化の列 `@forall(…) … @exists(…)` の終わり（バイトの位置）と、最後が ∃ か
pub(super) fn prefix(source: &str) -> Option<(usize, bool)> {
    let (mut at, mut exists) = (0, false);
    loop {
        let rest = &source[at..];
        let from = at + (rest.len() - rest.trim_start().len());
        let word = ["@forall(", "@exists("].into_iter().find(|w| source[from..].starts_with(w));
        let Some(word) = word else {
            return (at > 0).then_some((at, exists));
        };
        let mut depth = 0i32;
        let end = source[from..].char_indices().find_map(|(k, c)| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            (c == ')' && depth == 0).then_some(from + k + 1)
        })?;
        (at, exists) = (end, word == "@exists(");
    }
}

/// 恒等式としての微分の式 $\forall a,b\ \left(\frac{d^2}{dx^2}(a\cos2x+b\sin2x)+\dots=0\right)$ の x と、決めた行と同じ引数の
/// $\forall v\ \lvert R(t)v\rvert=\lvert v\rvert$（$R(t)=\dots$）の t に、省いた ∀
fn differentiated(source: &str, params: &Params) -> Option<(String, String)> {
    if source.contains(['∈', '⇒', '⇔', '∨']) && source.contains('⦃') {
        return None;
    }
    let (end, _) = prefix(source)?;
    let mut f = &crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let mut bound = Vec::new();
    while let Formula::Quant { var, body, .. } = f {
        bound.push(var.clone());
        f = body;
    }
    let equations = |f: &Formula| matches!(f, Formula::Chain(c) if !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq));
    if !(equations(f) || matches!(f, Formula::And(v) if v.iter().all(equations))) {
        return None;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.retain(|n| !bound.contains(n) && !params.contains_key(n) && !settled(n, params));
    free.sort();
    free.dedup();
    let [x] = free.as_slice() else { return None };
    // 周回積分 ∮ f(z) dz の z は、積分の中だけの文字
    let inner = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        if let Expr::Op { op, args } = e {
            inner.set(inner.get() || op == "intset" && args.first().is_some_and(|a| a.uses_var(x)));
        }
        None
    });
    if inner.get() {
        return None;
    }
    let by = std::cell::Cell::new(false);
    let defs = crate::expand::current_defs();
    let _ = f.rewrite_exprs(&|e| {
        by.set(by.get() || match e {
            Expr::Binder { op, var, .. } => op == "diff" && var == x,
            Expr::Apply { name, args, .. } => match defs.get(name) {
                Some(crate::expand::Def::Function { args: own, .. }) => own.iter().zip(args).any(|(o, a)| o == x && matches!(a, Expr::Var(v) if v == x)),
                _ => false,
            },
            _ => false,
        });
        None
    });
    (by.get() && MOVING.contains(&x.as_str())).then(|| {
        (format!("{} @forall({x}) ({})", &source[..end], source[end..].trim()), format!("{x} には ∀ が省かれていると読みました（どの実数 {x} でも）"))
    })
}

/// 補った文と、注。補うところが無ければ None
pub(super) fn read(source: &str, params: &Params) -> Option<(String, String)> {
    if let Some(found) = differentiated(source, params) {
        return Some(found);
    }
    if !source.trim_start().starts_with("@forall(") || !source.contains("@exists(") || !source.contains('⇒') {
        return None;
    }
    let (end, true) = prefix(source)? else { return None };
    let mut f = &crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let (mut bound, mut whole) = (Vec::new(), Vec::new());
    while let Formula::Quant { var, range, body, .. } = f {
        if matches!(range.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ'))) {
            whole.push(var.clone());
        }
        bound.push(var.clone());
        f = body;
    }
    let Formula::Implies(premise, conclusion) = f else { return None };
    let letters = |f: &Formula| {
        let mut v = Vec::new();
        f.collect_vars(&mut v);
        let mut seen: Vec<String> = Vec::new();
        for n in v {
            if !bound.contains(&n) && !params.contains_key(&n) && !settled(&n, params) && !seen.contains(&n) {
                seen.push(n);
            }
        }
        seen
    };
    let free = letters(premise);
    if free.is_empty() || letters(conclusion).iter().any(|n| !free.contains(n)) || !free.iter().all(|n| MOVING.contains(&n.as_str())) {
        return None;
    }
    // 番号（ℕ・ℤ の文字とだけ比べる n）は整数、ほかは実数
    let mut used = Vec::new();
    premise.collect_vars(&mut used);
    let integers = used.iter().all(|n| free.contains(n) || whole.contains(n)) && used.iter().any(|n| whole.contains(n));
    let heads: String = free.iter().map(|n| if integers { format!("@forall({n}∈ℤ) ") } else { format!("@forall({n}) ") }).collect();
    let names = free.join("、");
    Some((
        format!("{} {heads}({})", &source[..end], source[end..].trim()),
        format!("{names} には ∀ が省かれていると読みました（どの{} {names} でも）", if integers { "整数" } else { "実数" }),
    ))
}
