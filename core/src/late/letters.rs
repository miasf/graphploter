//! 「どの値でも」と書いていない等式・別の意味の名前を動く文字にした文・決めていない関数の値の等式。
//!
//! | 行 | 読み |
//! |---|---|
//! | $\forall\pi\in\{1,2,3\}\ \pi\le3$ | $\pi$ は、この文の中だけの文字 |
//! | $\frac{f(x)^2-f(a)^2}{f(x)-f(a)}=f(x)+f(a)$（$f$ の行が無い） | どの関数でも。$f(x)$・$f(a)$ を 1 つずつ実数の文字に置いた有理式の恒等式 |
//! | $\sum_{k=0}^{n-1}\sin(\theta+k\varphi)=\cdots$・$\prod_{k=0}^{n-1}(1+x^{2^k})=\cdots$ | どの番号 $n$・どの実数でも。$n$ を 1 増やしたときの差（積なら比）と、初めの番号で確かめる |
//! | $\cos(n+1)x-\cos(n-1)x=2\sin nx\sin x$ | どの実数でも。外れる値があれば反例 |
//! | $\forall p,q\in\mathbb H\ (\lvert p\rvert=1\land\lvert q\rvert=1\Rightarrow\lvert pq\rvert=1)$ | 四元数の大きさは $\lvert pq\rvert=\lvert p\rvert\lvert q\rvert$。大きさだけの文なので、0 以上の数の文に |
//! | $ax^2+bx+c=0\Leftrightarrow x=\frac{b\pm\sqrt{b^2-4ac}}{2a}$ | 小さい整数の係数で、左右の真偽の違う例だけを探す（真とは言わない） |

use super::{any, free, integer, sides, value_at, Ask, Found};
use crate::critical::num_text;
use crate::diff::sub;
use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, SetE, Tok};

/// `text` の字句を、`f` の返す文に替えた文
fn replaced(text: &str, s: &Scan, f: &dyn Fn(usize) -> Option<(usize, String)>) -> Option<String> {
    let (mut out, mut from, mut k, mut hit) = (String::new(), 0, 0, false);
    while k < s.len_tokens() {
        match f(k) {
            Some((end, new)) => {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&new);
                from = s.end(end);
                k = end + 1;
                hit = true;
            }
            None => k += 1,
        }
    }
    out.push_str(&s.chars(from, text.chars().count()));
    hit.then_some(out)
}

/// 使っていない 1 文字の名前
fn fresh(text: &str, params: &Params, skip: &[String]) -> Option<String> {
    let s = Scan::new(text)?;
    let names = s.names();
    ["s", "r", "v", "w", "u", "q", "m", "h", "g", "b", "c", "a"].iter().map(|n| n.to_string()).find(|n| !names.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n) && !skip.contains(n))
}

/// ∀・∃ の動かす文字が π・e・i の文
pub(super) fn bound_constant(ask: &Ask) -> Option<Found> {
    let heads = ["@forall(", "@exists("];
    if !heads.iter().any(|h| ask.source.contains(h)) {
        return None;
    }
    let s = Scan::new(ask.source)?;
    let constant = (0..s.len_tokens()).find_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
        (Some(Tok::Op(q)), Some(Tok::LParen), Some(Tok::Const(c))) if q == "forall" || q == "exists" => Some(*c),
        _ => None,
    })?;
    let name = fresh(ask.source, ask.params, &[])?;
    let text = replaced(ask.source, &s, &|k| (s.tok(k) == Some(&Tok::Const(constant))).then(|| (k, format!(" {name} "))))?;
    let f = crate::parser::parse_formula(&text, &crate::expand::names()).ok()?;
    let (truth, at) = crate::judge::known(&f, ask.params)?;
    let shown = match constant {
        Constant::Pi => "π",
        Constant::E => "e",
        Constant::I => "i",
        _ => return None,
    };
    let at = at.iter().map(|(n, v)| format!("{} {v}", if *n == name { shown } else { n })).collect::<Vec<_>>().join("、");
    let example = if at.is_empty() { String::new() } else { format!("（{}: {at}）", if truth { "例" } else { "反例" }) };
    Some(Found { truth, why: format!("{shown} は、∀・∃ で動かす文字と読みました{example}") })
}

/// 四元数の大きさだけの文: $\lvert pq\rvert$ を $\lvert p\rvert\lvert q\rvert$ に直し、$\lvert p\rvert$ を 0 以上の数の文字に
pub(super) fn norms(ask: &Ask) -> Option<Found> {
    fn split(e: &Expr, names: &[String]) -> Option<Expr> {
        Some(match e {
            Expr::Var(v) if names.contains(v) => e.clone(),
            Expr::Num(v) => Expr::Num(v.abs()),
            Expr::Neg(a) => split(a, names)?,
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => Expr::Bin(*op, Box::new(split(a, names)?), Box::new(split(b, names)?)),
            Expr::Bin(BinOp::Pow, a, n) => Expr::Bin(BinOp::Pow, Box::new(split(a, names)?), Box::new(Expr::Num(integer(n)? as f64))),
            _ => return None,
        })
    }
    fn open(f: &Formula, names: &mut Vec<String>, failed: &std::cell::Cell<bool>) -> Option<Formula> {
        if let Formula::Quant { exists, var, range, body } = f {
            if !matches!(range.as_deref(), Some(SetE::Named(n)) if n == "vec_H") {
                return None;
            }
            names.push(var.clone());
            let range = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
            return Some(Formula::Quant { exists: *exists, var: var.clone(), range: Some(Box::new(range)), body: Box::new(open(body, names, failed)?) });
        }
        if crate::judge::quantified(f) || names.is_empty() {
            return None;
        }
        Some(f.rewrite_exprs(&|e| {
            let bare = e.rewrite(&|x| matches!(x, Expr::Call(Func::Abs, _)).then_some(Expr::Num(1.0)));
            // 大きさの外に、四元数そのものが残る文は読まない
            if names.iter().any(|n| bare.uses_var(n)) {
                failed.set(true);
            }
            Some(e.rewrite(&|x| {
                let Expr::Call(Func::Abs, v) = x else { return None };
                let new = split(v.first()?, names);
                failed.set(failed.get() || new.is_none());
                new
            }))
        }))
    }
    let failed = std::cell::Cell::new(false);
    let f = open(ask.formula?, &mut Vec::new(), &failed)?;
    if failed.get() {
        return None;
    }
    let (truth, at) = crate::judge::known(&f, ask.params)?;
    let at = at.iter().map(|(n, v)| format!("|{n}| {v}")).collect::<Vec<_>>().join("、");
    let at = if at.is_empty() { String::new() } else { format!("（{}: {at}）", if truth { "例" } else { "反例" }) };
    Some(Found { truth, why: format!("四元数の大きさは積で掛け算になる（|pq| = |p||q|）ので、大きさだけの文に直しました{at}") })
}

/// 差が、両辺の決まるどの値でも 0 か
pub(super) fn always_equal(l: &Expr, r: &Expr, names: &[String], params: &Params) -> Zero {
    vanish::expr_with(&sub(l.clone(), r.clone()), params, names).map_or(Zero::Unknown, |(t, a)| vanish::decide(&t, &a, &[], params))
}

/// 式を決めていない関数の値 $f(x)$・$f(a)$ の等式
pub(super) fn function_values(ask: &Ask) -> Option<Found> {
    function_rows(ask.source, ask.params, false)
}

/// 引数の文を、展開して並べた形に（$x+1+4$ と $x+5$ を同じ値と見るため）
fn place(text: &str, params: &Params) -> Option<String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let names = free(&e, params);
    let (t, a) = vanish::expr_with(&e, params, &names).ok()?;
    let text = crate::exact::latex::to_engine(&vanish::simple(&crate::exact::commands::expand(&t), &a)).replace([' ', '*'], "");
    Some(crate::views::set_of_sets::bare(&text).to_string())
}

/// `free`: 関数を決める行が無いことを、呼ぶ側がもう確かめたか（一覧を入れる前に調べるとき）
pub(super) fn function_rows(source: &str, params: &Params, free_names: bool) -> Option<Found> {
    struct Row<'a> {
        source: &'a str,
        params: &'a Params,
    }
    let ask = Row { source, params };
    const NAMES: [&str; 6] = ["f", "g", "h", "F", "G", "u"];
    if ask.source.contains(['@', '∣', '⦃', '⇒', '⇔', '\'', '_', '∈']) || ask.source.matches('=').count() != 1 {
        return None;
    }
    let s = Scan::new(ask.source)?;
    let letter = |n: &str| NAMES.contains(&n) && !ask.params.contains_key(n) && (free_names || !crate::expand::is_defined(n));
    // 名前はどれも、引数を付けて使う
    let calls: Vec<(usize, usize, String)> = (0..s.len_tokens())
        .filter_map(|k| {
            let Some(Tok::Var(n)) = s.tok(k) else { return None };
            if !letter(n) || s.tok(k + 1) != Some(&Tok::LParen) {
                return None;
            }
            let end = s.close(k + 1)?;
            Some((k, end, format!("{n}({})", place(&s.chars(s.end(k + 1), s.start(end)), ask.params)?)))
        })
        .collect();
    let all = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(n)) if letter(n))).count();
    if calls.is_empty() || calls.len() != all {
        return None;
    }
    let mut seen: Vec<(String, String)> = Vec::new();
    for (.., text) in &calls {
        if !seen.iter().any(|x| x.0 == *text) {
            let taken: Vec<String> = seen.iter().map(|x| x.1.clone()).collect();
            seen.push((text.clone(), fresh(ask.source, ask.params, &taken)?));
        }
    }
    let text = replaced(ask.source, &s, &|k| {
        let (_, end, call) = calls.iter().find(|c| c.0 == k)?;
        Some((*end, format!(" {} ", seen.iter().find(|x| x.0 == *call)?.1)))
    })?;
    let (l, r) = text.split_once('=')?;
    let names = crate::expand::names();
    let (l, r) = (crate::parser::parse_with(l.trim(), &names).ok()?, crate::parser::parse_with(r.trim(), &names).ok()?);
    let letters: Vec<String> = seen.iter().map(|x| x.1.clone()).collect();
    // 関数の値のほかに、文字が残らないこと
    let mut left = free(&l, ask.params);
    left.extend(free(&r, ask.params));
    if left.iter().any(|n| !letters.contains(n)) {
        return None;
    }
    match always_equal(&l, &r, &letters, ask.params) {
        Zero::Always(false) => {
            let shown = seen.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join("・");
            Found::yes(format!("{shown} は、どの関数の値でもと読みました{}", if source.contains('/') { "（両辺の分母が 0 でないとき）" } else { "" }))
        },
        // f(x+1)=f(x)+1・f(0)=1 は f への条件かもしれない。両辺に同じ値が 2 つ以上出る分数の式か、作用素を開いた式だけに、反例を言う
        Zero::Never(at, _) if !at.is_empty() && (free_names || ask.source.contains('/') && seen.len() > 1 && seen.iter().all(|x| l.uses_var(&x.1) && r.uses_var(&x.1))) => {
            let shown = at.iter().filter_map(|(n, v)| Some(format!("{} = {}", seen.iter().find(|x| x.1 == *n)?.0, crate::exact::ball::value(v, 64).ok().map(|v| num_text(v.to_f64().0))?))).collect::<Vec<_>>().join("、");
            Found::no(format!("反例: {shown} となる関数"))
        }
        _ => None,
    }
}

/// 端の上が番号 `n` で動く和・積: (和か, 番号, 下の端, 上の端のずれ, 項)
fn stepped(e: &Expr) -> Option<(bool, String, i64, String, i64, &Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let sum = match op.as_str() {
        "sum" => true,
        "prod" => false,
        _ => return None,
    };
    let [lo, hi] = args.as_slice() else { return None };
    let lo = integer(lo)?;
    let mut names = Vec::new();
    hi.collect_vars(&mut names);
    let [n] = names.as_slice() else { return None };
    let (1, shift) = crate::judge::index_form(hi, n)? else { return None };
    (!body.uses_var(n)).then(|| (sum, var.clone(), lo, n.clone(), shift, &**body))
}

/// $2^{n+1}$ を $2\cdot2^n$ に
fn doubled(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Bin(BinOp::Pow, b, n) = x else { return None };
        let c = integer(b).filter(|c| *c > 1)?;
        let mut names = Vec::new();
        n.collect_vars(&mut names);
        let [m] = names.as_slice() else { return None };
        let (1, j) = crate::judge::index_form(n, m)? else { return None };
        (1..=6).contains(&j).then(|| crate::diff::mul(Expr::Num((c as f64).powi(j as i32)), Expr::Bin(BinOp::Pow, b.clone(), Box::new(Expr::Var(m.clone())))))
    })
}

/// 指数の中の $2^n$ を、1 つの文字に
fn lettered(e: &Expr, name: &str) -> Expr {
    e.rewrite(&|x| matches!(x, Expr::Bin(BinOp::Pow, b, n) if integer(b).is_some_and(|c| c > 1) && matches!(&**n, Expr::Var(_))).then(|| Expr::Var(name.into())))
}

/// 番号を 1 増やしたときの差（積なら比）と、初めの番号で確かめる
fn telescoped(l: &Expr, r: &Expr, params: &Params) -> Option<Found> {
    let (sum, k, lo, n, shift, term) = stepped(l)?;
    if params.contains_key(&n) || any(r, &|e| matches!(e, Expr::Binder { .. })) || !r.uses_var(&n) {
        return None;
    }
    // 上の端が lo になる番号と、次の番号で足される項の番号
    let first = lo - shift;
    let put = |e: &Expr, v: &str, to: &Expr| e.substitute(&|x: &str| (x == v).then(|| to.clone()));
    let next = crate::diff::add(Expr::Var(n.clone()), Expr::Num(1.0));
    let index = crate::diff::add(Expr::Var(n.clone()), Expr::Num((shift + 1) as f64));
    let (now, later, item) = (doubled(r), doubled(&put(r, &n, &next)), doubled(&put(term, &k, &index)));
    let parts = [now, later, item].map(|e| lettered(&e, "ϖ"));
    let mut names: Vec<String> = Vec::new();
    parts.iter().for_each(|e| e.collect_vars(&mut names));
    names.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
    let [now, later, item] = parts;
    let step = if sum { always_equal(&sub(later, now), &item, &names, params) } else { always_equal(&later, &crate::diff::mul(now, item), &names, params) };
    let start = Expr::Num(first as f64);
    let first_term = put(term, &k, &Expr::Num(lo as f64));
    let base = always_equal(&put(r, &n, &start), &first_term, &names, params);
    (step == Zero::Always(false) && base == Zero::Always(false)).then_some(())?;
    Found::yes(format!("{n} = {first} で両辺が等しく、{n} を 1 増やしたときの{}も両辺で等しいので、どの {n} ≥ {first} でも成り立ちます（数学的帰納法）", if sum { "差" } else { "比" }))
}

/// $\sum_{k=a}^{N}k^j$ の、$N$ の多項式（$S_j(N)=\sum_{k=1}^Nk^j$。$\sum_{i\le j}\binom{j+1}iS_i=(N+1)^{j+1}-1$ から）
fn powers_to(j: usize, n: &Expr) -> Expr {
    use crate::diff::{div, mul, pow};
    let count = |v: f64| Expr::Num(v);
    let mut known: Vec<Expr> = vec![n.clone()];
    for d in 1..=j {
        let top = sub(pow(crate::diff::add(n.clone(), count(1.0)), count((d + 1) as f64)), count(1.0));
        let (mut c, mut rest) = (1.0, top);
        for (i, s) in known.iter().enumerate() {
            rest = sub(rest, mul(count(c), s.clone()));
            c = c * (d + 1 - i) as f64 / (i + 1) as f64;
        }
        known.push(div(rest, count(c)));
    }
    known.swap_remove(j)
}

/// 番号 `k` の多項式（係数はほかの文字の式）の和を、閉じた形に
fn summed(e: &Expr, params: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "sum" || integer(lo) != Some(1) || hi.infinity_sign().is_some() {
        return None;
    }
    let mut slope = crate::expand::expand(body, params).ok()?;
    let names = free(&slope, params);
    let (mut total, mut fact) = (Expr::Num(0.0), 1.0);
    for j in 0..=8usize {
        if always_equal(&slope, &Expr::Num(0.0), &names, params) == Zero::Always(false) {
            return Some(total);
        }
        let c = slope.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0)));
        total = crate::diff::add(total, crate::diff::mul(crate::diff::div(c, Expr::Num(fact)), powers_to(j, hi)));
        slope = crate::diff::diff(&slope, var).ok()?;
        fact *= (j + 1) as f64;
    }
    None
}

/// 自分で決めた関数・数列の入った $\forall n\in\mathbb N$ の等式: 定義に開き、番号の多項式の和を閉じた形にして比べる
pub(super) fn closed_sums(ask: &Ask) -> Option<Found> {
    let (names, body) = super::unwrapped(ask.formula?);
    let [(n, Some(SetE::Numbers('ℕ')))] = names.as_slice() else { return None };
    let (l, r) = sides(body)?;
    let hit = std::cell::Cell::new(false);
    let open = |e: &Expr| {
        let e = crate::judge::opened_terms(e);
        e.rewrite(&|x| {
            let new = summed(&crate::judge::opened_terms(x), ask.params)?;
            hit.set(true);
            Some(new)
        })
    };
    let (l, r) = (open(l), open(r));
    if !hit.get() || any(&l, &undecided) || any(&r, &undecided) {
        return None;
    }
    (always_equal(&l, &r, &[n.to_string()], ask.params) == Zero::Always(false)).then_some(())?;
    Found::yes("定義の式に開き、番号の多項式の和を閉じた形（Σk²= N(N+1)(2N+1)/6 など）に直して比べました")
}

/// 値を決めていない文字の残る等式
pub(super) fn unsaid(ask: &Ask) -> Option<Found> {
    if let Some(f) = either_sign(ask) {
        return Some(f);
    }
    let (l, r) = sides(ask.formula?)?;
    let (mut a, mut b) = (free(l, ask.params), free(r, ask.params));
    // 和・積の番号は、その中だけの文字
    let inner = |e: &Expr, v: &mut Vec<String>| {
        let _ = e.rewrite(&|x| {
            if let Expr::Binder { var, .. } = x {
                BOUND.with(|b| b.borrow_mut().push(var.clone()));
            }
            None
        });
        BOUND.with(|b| b.borrow_mut().drain(..).for_each(|n| v.retain(|m| *m != n)));
    };
    inner(l, &mut a);
    inner(r, &mut b);
    a.sort();
    b.sort();
    // 両辺に同じ文字。1 つだけの等式は、その文字を求める方程式かもしれない
    if a != b || a.len() < 2 || any(l, &undecided) || any(r, &undecided) {
        return None;
    }
    if let Some(f) = telescoped(l, r, ask.params).or_else(|| telescoped(r, l, ask.params)) {
        return Some(f);
    }
    let moving = any(l, &wave) || any(r, &wave);
    if !moving {
        return None;
    }
    if always_equal(l, r, &a, ask.params) == Zero::Always(false) {
        return Found::yes(format!("{} は、両辺の決まるどの値でもと読みました", a.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
    }
    // sin nx = cos nx は、x を求める方程式。偽と言うのは、和の公式と、番号をずらした角のある積和の公式の形だけ
    let count = |e: &Expr, f: &dyn Fn(&Expr) -> bool| {
        let n = std::cell::Cell::new(0);
        let _ = e.rewrite(&|x| {
            n.set(n.get() + usize::from(f(x)));
            None
        });
        n.get()
    };
    let index = |v: &str| matches!(v, "n" | "m" | "k" | "N");
    let shifted = |e: &Expr| matches!(e, Expr::Call(_, v) if wave(e) && any(&v[0], &|x| matches!(x, Expr::Bin(BinOp::Add | BinOp::Sub, a, b) if matches!(&**a, Expr::Var(v) if index(v)) && integer(b).is_some())));
    // 座標の入らない角 sin(n+1)
    let bare = |e: &Expr| matches!(e, Expr::Call(_, v) if wave(e) && { let mut names = Vec::new(); v[0].collect_vars(&mut names); !names.is_empty() && names.iter().all(|n| index(n)) });
    let both = |f: &dyn Fn(&Expr) -> bool| count(l, f) + count(r, f);
    let formula = both(&|e| matches!(e, Expr::Binder { .. })) > 0 || both(&shifted) > 0 && (both(&wave) > 2 || both(&bare) > 0);
    if !formula {
        return None;
    }
    // 反例: 番号の文字は小さい整数、ほかは 1 の近く
    let gap = sub(l.clone(), r.clone());
    let pools = [[2.0, 1.0, 0.5, 1.5], [3.0, 0.5, 1.0, 2.0], [4.0, 2.0, 1.5, 0.5]];
    let mut differs = None;
    for p in pools {
        let at: Vec<(&str, f64)> = a.iter().enumerate().map(|(k, n)| (n.as_str(), if matches!(n.as_str(), "n" | "m" | "N") { p[0] } else { p[1 + k % 3] })).collect();
        // 番号の入った端は、数にしてから展開する
        let filled = gap.substitute(&|v: &str| at.iter().find(|x| x.0 == v).map(|x| Expr::Num(x.1)));
        let Some(v) = crate::expand::expand(&filled, ask.params).ok().and_then(|e| value_at(&e, &[], ask.params)) else { continue };
        if v.abs() < 1e-6 {
            continue;
        }
        differs.get_or_insert_with(|| format!("反例: {} で 左 − 右 = {}", at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), num_text(*v))).collect::<Vec<_>>().join("、"), num_text(v)));
    }
    Found::no(differs?)
}

thread_local! {
    static BOUND: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 三角関数があるか（角の公式は、いつも成り立つと読む）
fn wave(e: &Expr) -> bool {
    use crate::functions::Func::{Cos, Cot, Sin, Tan};
    matches!(e, Expr::Call(Sin | Cos | Tan | Cot, _))
}

/// 読み方の決まらない部分（決めていない関数・微分・組）
fn undecided(e: &Expr) -> bool {
    matches!(e, Expr::Apply { .. } | Expr::Prime { .. } | Expr::Index { .. } | Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. } | Expr::Op { .. } | Expr::Const(Constant::I))
        || matches!(e, Expr::Binder { op, .. } if !matches!(op.as_str(), "sum" | "prod"))
}

/// 解の公式の形 $P(x)=0\Leftrightarrow x=A\pm B$ の反例
fn either_sign(ask: &Ask) -> Option<Found> {
    let (left, right) = ask.source.split_once('⇔').filter(|(_, r)| !r.contains('⇔'))?;
    let (x, root) = right.split_once('=')?;
    if root.matches('±').count() != 1 || root.contains(['∓', '∨', '∧']) || left.matches('=').count() != 1 || ask.source.contains(['@', '∈', '_']) {
        return None;
    }
    let x = x.trim();
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (p, q) = left.split_once('=')?;
    let gap = sub(read(p)?, read(q)?);
    let roots = [read(&root.replace('±', "+"))?, read(&root.replace('±', "-"))?];
    let mut letters = Vec::new();
    roots.iter().for_each(|e| e.collect_vars(&mut letters));
    letters.retain(|v| !ask.params.contains_key(v));
    if letters.is_empty() || letters.len() > 3 || letters.iter().any(|v| v == x) || !gap.uses_var(x) {
        return None;
    }
    for code in 0..5usize.pow(letters.len() as u32) {
        let at: Vec<(&str, f64)> = letters.iter().enumerate().map(|(k, n)| (n.as_str(), [1.0, -1.0, 2.0, -3.0, 0.0][code / 5usize.pow(k as u32) % 5])).collect();
        for root in &roots {
            let Some(v) = value_at(root, &at, ask.params) else { continue };
            let mut with = at.clone();
            with.push((x, v));
            let Some(g) = value_at(&gap, &with, ask.params) else { continue };
            if g.abs() > 1e-3 {
                let shown = with.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), num_text(*v))).collect::<Vec<_>>().join("、");
                return Found::no(format!("反例: {shown} は右の式で決まる値ですが、左の方程式の左辺 − 右辺は {} で、0 になりません", num_text(g)));
            }
        }
    }
    None
}

/// $\int\frac{dx}{\sqrt{a^2-x^2}}=\arcsin\frac xa+C$: 右辺の微分と中身の 2 乗が同じ式で、中身が 0 にならないとき。
/// つながった範囲では符号が変わらないので、符号は $a$ の正負ごとに 1 点で決まる
pub(super) fn antiderivative(ask: &Ask) -> Option<Found> {
    let (l, r) = sides(ask.formula?)?;
    let Expr::Binder { op, var, args, body } = l else { return None };
    if op != "int" || !args.is_empty() {
        return None;
    }
    let slope = crate::diff::diff(&crate::expand::expand(r, ask.params).ok()?, var).ok()?;
    let inside = crate::expand::expand(body, ask.params).ok()?;
    let mut names = free(&slope, ask.params);
    free(&inside, ask.params).into_iter().for_each(|n| if !names.contains(&n) { names.push(n) });
    names.retain(|n| n != var);
    let [a] = names.as_slice() else { return None };
    // 分子が 0 でない数の分数
    if !matches!(&inside, Expr::Bin(BinOp::Div, p, _) if integer(p).is_some_and(|p| p != 0)) {
        return None;
    }
    let square = |e: &Expr| crate::diff::pow(e.clone(), Expr::Num(2.0));
    let all = vec![var.clone(), a.clone()];
    if always_equal(&square(&slope), &square(&inside), &all, ask.params) != Zero::Always(false) {
        return None;
    }
    let same = |s: f64| -> Option<bool> {
        let at = [(var.as_str(), 0.3), (a.as_str(), s)];
        let (p, q) = (value_at(&slope, &at, ask.params)?, value_at(&inside, &at, ask.params)?);
        Some((p - q).abs() < 1e-9 * (1.0 + p.abs()))
    };
    let shown = crate::expand::screen_name(a);
    match (same(2.0)?, same(-2.0)?) {
        (true, true) => Found::yes(format!("右辺を {var} で微分すると、どの {shown} ≠ 0 でも中身と同じ式になります")),
        (true, false) => Found::yes(format!("{shown} > 0 のとき、右辺を {var} で微分すると中身と同じ式になります（{shown} < 0 では符号が逆になるので、{shown} を |{shown}| と書きます）")),
        _ => None,
    }
}
