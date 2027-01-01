//! 微分のある等式の、どの点でも成り立つか（1 変数の $f'(x)=\dots$・$(fg)'=f'g+fg'$・$\frac d{dx}\int_0^{x^2}f(t)\,dt=2xf(x^2)$ と、
//! ベクトルの $\nabla f=(\dots)$・$\operatorname{rot}F=(\dots)$・$\nabla\cdot F=\dots$）。
//!
//! [`super::partials`] が、決めた 2 変数以上の関数の等式に言うことを、ほかの微分の等式にも同じ決まりで言う:
//!
//! - 成分の差が全部、式のまま 0 と示せたときだけ「真」
//! - 0 でない点が見つかったら、今までの図（成り立つ点）のまま「恒等式としては偽」と、外れる点を注に添える
//! - 有限の Σ・Π・テイラー多項式の、x だけの等式（$\sum_{k=0}^3\frac{f^{(k)}(0)}{k!}x^k=x-\frac{x^3}6$）も同じ
//! - 片側が数だけの等式 $f'(x)=0$・$\nabla f=(1,1)$ は、点を求める方程式とも読めるので、偽とは言わない（図だけ）。どちらとも決められないときも、図だけ

use super::Row;
use crate::exact::vanish::{self, Zero};
use crate::parser::Expr;
use crate::scene::Scene;

const MARKS: [&str; 7] = ["@lim(", "@diff(", "@grad", "@div", "@rot", "@curl", "@lap"];

/// 式のプライムを、決めた関数か関数の式だけが持つか（未知関数の $y'$ のある微分方程式ではない）
fn slopes_of_functions(e: &Expr) -> bool {
    let unknown = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let bad = match x {
            Expr::Prime { .. } => true,
            // dy/dx の y は、決まっていない関数
            Expr::Binder { op, var, body, .. } => op == "diff" && matches!(&**body, Expr::Var(v) if v != var),
            _ => false,
        };
        unknown.set(unknown.get() || bad);
        None
    });
    !unknown.get()
}

/// 有限の Σ・Π・テイラー多項式のある、1 変数の等式か。∞ までの和は収束する範囲の話になるので、ここでは見ない
fn finite(source: &str) -> bool {
    ["@sum(", "@prod(", "@taylor"].iter().any(|m| source.contains(m)) && !source.replace("@taylor", "").contains(['∞', 'y', 'z', '≡']) && !source.contains("@int")
}

/// 名前のある特殊関数 $J_n,P_n,H_n$ など
fn special(e: &Expr) -> bool {
    use crate::functions::Func;
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::BesselJ | Func::BesselY | Func::BesselI | Func::BesselK | Func::LegendreP | Func::HermiteH | Func::LaguerreL | Func::ChebyshevT | Func::ChebyshevU, _)));
        None
    });
    hit.get()
}

/// 決めた関数の 2 つ目の行 $W(x)=1$ か。複素関数 $f(z)=z^2+3$ は、今までどおり点を求める方程式
fn repeated(source: &str) -> bool {
    source.contains('(') && !source.contains("(z)") && crate::expand::repeated_definition(source)
}

/// 等式の両辺（決める行・関係の 2 つある行・集合や論理のある行は None）
fn sides(source: &str) -> Option<(Expr, Expr)> {
    // J_1(x)+J_3(x)=4J_2(x)/x・P_2(x)=(3x²−1)/2 は、特殊関数についての主張。決めた関数の 2 つ目の行 W(x)=1 も
    let claims = || {
        let read = |s: &str| crate::parser::parse_with(s.trim(), &crate::expand::names()).ok();
        source.split_once('=').and_then(|(l, r)| Some((read(l)?, read(r)?))).is_some_and(|(l, r)| (special(&l) || special(&r)) && !crate::expand::definition_line(&l).is_some())
    };
    let again = repeated(source) || source.contains('_') && claims();
    if !(again || source.contains('\'') || MARKS.iter().any(|m| source.contains(m)) || finite(source)) || source.contains(['<', '>', '≤', '≥', '≠', '∣', '⦃', '⇔', '⇒', '∈', '∧', '∨', '¬', '∼', ';', '≈']) {
        return None;
    }
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    // h(x)=…・y=… は、式を決める行。微分の付いた左辺だけを、確かめる式と読む
    let named = l.trim().chars().all(|c| c.is_alphanumeric() || "(){}_, ".contains(c));
    if named && !again {
        return None;
    }
    let names = crate::expand::names();
    let read = |s: &str| crate::parser::parse_with(s.trim(), &names).ok().filter(slopes_of_functions);
    Some((read(l)?, read(r)?))
}

/// 引数を書かない関数・場の名前 f・F を、定義の文字の値 f(x,y,z) に
fn called(e: &Expr, params: &crate::eval::Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Var(v) = x else { return None };
        let defs = crate::expand::current_defs();
        match defs.get(v)? {
            crate::expand::Def::Function { args, .. } if !params.contains_key(v) => Some(Expr::Apply { name: v.clone(), primes: 0, args: args.iter().map(|a| Expr::Var(a.clone())).collect() }),
            _ => None,
        }
    })
}

pub(super) fn components(e: &Expr, params: &crate::eval::Params) -> Option<Vec<Expr>> {
    Some(match crate::expand::expand(e, params).or_else(|_| crate::expand::expand(&called(e, params), params)).ok()? {
        Expr::Tuple(v) => v,
        Expr::Matrix { .. } | Expr::List(..) => return None,
        e => vec![e],
    })
}

fn decided(e: &Expr, params: &crate::eval::Params) -> Zero {
    vanish::expr_with(e, params, &[]).map_or(Zero::Unknown, |(t, asm)| vanish::decide(&t, &asm, &[], params))
}

/// ∀ を書かない級数の等式 $\sin x=\sum_{n\ge0}\frac{(-1)^nx^{2n+1}}{(2n+1)!}$: Σ の収束する範囲のどの x でも等しいか。
/// 範囲は項の比の極限から（[`crate::exact::power_series`]）、等しさは $\forall x\in I$ の文と同じ道で。数だけの側のある等式は、点を求める方程式
fn series(row: &Row) -> Option<Scene> {
    use crate::exact::term::{pow, split_coeff, Term};
    use crate::parser::{Formula, Rel, SetE};
    let dots = row.source.contains('…');
    if !dots && (!row.source.contains("@sum(") || !row.source.contains('∞')) || row.source.contains(['<', '>', '≤', '≥', '≠', '∣', '⦃', '⇔', '⇒', '∈', '∧', '∨', '¬', '∼', ';', '≈', '≡']) {
        return None;
    }
    let (l, r) = row.source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let names = crate::expand::names();
    let [l, r] = [l, r].map(|s| crate::parser::parse_with(s.trim(), &names).ok());
    let (l, r) = (l?, r?);
    // $g(x)=\sum x^n$ は、この行が $g$ の定義。同じ名前の 2 行目は主張
    if crate::expand::definition_line(&l).is_some() && !crate::expand::repeated_definition(row.source) {
        return None;
    }
    let free = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|v| !row.params.contains_key(v) && !crate::expand::is_defined(v));
        v.sort();
        v.dedup();
        v
    };
    let letters = free(&l);
    let ([x], true) = (letters.as_slice(), letters == free(&r)) else { return None };
    // 座標でない文字 r の $\sum r^n=\frac1{1-r}$ は、範囲を先に書く前からの答え（「−1 < r < 1 のとき成り立つ（真）」。ほかの行の条件とも比べる）
    crate::equation::coord_index(x)?;
    let endless = |e: &Expr| match e {
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && args[1].infinity_sign() == Some(1) => Some((var.clone(), args[0].clone(), (**body).clone())),
        _ => None,
    };
    let (n, from, body) = match (endless(&l), endless(&r)) {
        (Some(s), None) | (None, Some(s)) => s,
        _ => return None,
    };
    let Expr::Num(from) = from else { return None };
    let found = crate::exact::power_series::of_body(&body, &n, from as i64, x, row.params).filter(|f| !f.nowhere)?;
    let e = |t: &Term| crate::judge::closed::expr(t);
    let far = |s: f64| Expr::Num(s * f64::INFINITY);
    let (range, said) = match &found.ratio {
        None => (SetE::Interval { lo: far(-1.0), hi: far(1.0), lo_open: true, hi_open: true }, format!("どの {x} でも")),
        Some(q) => {
            // 比 q=c·x^m の端 |q|=1
            let (c, rest) = split_coeff(q);
            let m = match &rest {
                t if *t == Term::Sym(x.clone()) => crate::exact::num::Rat::ONE,
                Term::Pow(b, m) if **b == Term::Sym(x.clone()) => m.as_rat()?.clone(),
                _ => return None,
            };
            let even = crate::exact::num::as_int(&m).and_then(|k| i64::try_from(k).ok()).filter(|k| *k > 0)? % 2 == 0;
            let up = c.to_f64().value() > 0.0;
            let size = if up { Term::Num(c) } else { crate::exact::term::neg(Term::Num(c)) };
            let end = pow(size, crate::exact::term::neg(pow(Term::Num(m), Term::int(-1))));
            let [plus, minus] = found.ends;
            // q=1・q=−1 になる端
            let [low, high] = if even { [if up { plus } else { minus }; 2] } else if up { [minus, plus] } else { [plus, minus] };
            let range = SetE::Interval { lo: e(&crate::exact::term::neg(end.clone()))?, hi: e(&end)?, lo_open: !low, hi_open: !high };
            (range, format!("Σ の収束する範囲（{}）のどの {x} でも", found.text))
        }
    };
    let f = Formula::Quant { exists: false, var: x.clone(), range: Some(Box::new(range)), body: Box::new(Formula::Chain(crate::parser::Chain { exprs: vec![l, r], rels: vec![Rel::Eq], pos: vec![0; 2] })) };
    let says = crate::expand::isolated(|| {
        crate::limits_state::pointwise::judged(&f, row.params).or_else(|| (crate::judge::tried(&f, row.params) == Some(true)).then(|| "成り立つ（真）".to_string()))
    })?;
    if says.starts_with("成り立つ（真）") {
        return Some(Scene::new(format!("成り立つ（真）。{said}等しい（恒等式）")));
    }
    if let Some(why) = says.strip_prefix("成り立たない（偽）。") {
        crate::expand::add_note(&format!("恒等式としては偽: {}。図は、成り立つ点", why.trim_start_matches("反例: ")));
    }
    None
}

/// 真と示せた文。偽なら、注を足して None（図は今までの道が描く）
pub(super) fn judged(row: &Row) -> Option<Scene> {
    if let Some(s) = series(row) {
        return Some(s);
    }
    // d/dx ∫ f dx は、不定積分の定義から f
    let undone = |e: Expr| {
        e.rewrite(&|n| match n {
            Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => match &**body {
                Expr::Binder { op, var: v, args, body } if op == "int" && args.is_empty() && v == var => Some((**body).clone()),
                _ => None,
            },
            _ => None,
        })
    };
    let (l, r) = sides(row.source).map(|(l, r)| (undone(l), undone(r)))?;
    let params = row.params;
    let mut used = Vec::new();
    [&l, &r].iter().for_each(|e| e.collect_vars(&mut used));
    used.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
    // 数だけの等式は、数の比べの道。座標でない文字の残る式は、ほかの道
    if used.iter().any(|v| crate::equation::coord_index(v).is_none()) {
        return None;
    }
    // t がスライダーの ∂_t f=∂_x^2 f は、その値での図（書き方が ∂ か d の等式の、前からの読み）
    let slid = std::cell::Cell::new(false);
    [&l, &r].iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            slid.set(slid.get() || matches!(x, Expr::Binder { op, var, .. } if op == "diff" && params.contains_key(var)));
            None
        });
    });
    if slid.get() {
        return None;
    }
    // 数だけを書いた側があるか（計算して数になった div F は、数だけの側でない）
    let bare = [&l, &r].iter().any(|e| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.is_empty()
    });
    // 端に x のある積分の微分は、式のまま開いてから比べる。値の決まる点が無ければ、何も言わない
    let open = [&l, &r].map(|e| super::leibniz::opened(e, params));
    let integrals = open.iter().any(Option::is_some);
    if integrals && !row.source.split('=').all(|s| super::leibniz::converges(s, &used, params)) {
        return None;
    }
    let [l, r] = [(&open[0], l), (&open[1], r)].map(|(o, e)| o.clone().unwrap_or(e));
    // 差の商の極限（微分の定義）は、展開すると数値の極限になるので、式のまま
    let sums = finite(row.source);
    // 片側が数だけの和の等式は、点を求める方程式。確かめもしない（和の計算を余分にしない）
    if sums && bare {
        return None;
    }
    // テイラー多項式の係数も、展開すると小数になる
    let limits = row.source.contains("@lim(") || sums;
    // 積分が近似の求積の式になるなら、その式が 0 かを式のまま調べても、時間がかかるだけで何も分からない
    if !integrals && !limits && row.source.contains("@int(") && [&l, &r].iter().any(|e| crate::expand::isolated(|| crate::expand::expand_exactly(e, params)).1) {
        return None;
    }
    let whole = |e: &Expr| if integrals || limits { Some(vec![e.clone()]) } else { components(e, params) };
    let (mut a, mut b) = (whole(&l)?, whole(&r)?);
    let n = a.len().max(b.len());
    for v in [&mut a, &mut b] {
        if n > 1 && matches!(v.as_slice(), [Expr::Num(z)] if *z == 0.0) {
            *v = vec![Expr::Num(0.0); n];
        }
        // 平面の場は、空間の成分 0 まで出る（∇f = (f_x, f_y, 0)）
        if v.len() + 1 == n && n == 3 {
            v.push(Expr::Num(0.0));
        }
    }
    if a.len() != b.len() {
        return None;
    }
    let free = |v: &[Expr]| {
        let mut out = Vec::new();
        v.iter().for_each(|e| e.collect_vars(&mut out));
        out.retain(|v| !params.contains_key(v));
        out
    };
    let (left, right) = (free(&a), free(&b));
    let letters: Vec<String> = ["x", "y", "z"].iter().filter(|c| left.iter().chain(&right).any(|v| v == *c)).map(|c| c.to_string()).collect();
    if letters.is_empty() {
        return None;
    }
    let verdicts: Vec<Zero> = a
        .iter()
        .zip(&b)
        .map(|(p, q)| {
            let gap = crate::diff::sub(p.clone(), q.clone());
            if integrals { decided(&super::leibniz::gathered(&gap, &|e| decided(e, params) == Zero::Always(false)), params) } else { decided(&gap, params) }
        })
        .collect();
    if verdicts.iter().all(|v| matches!(v, Zero::Always(_))) {
        // ∇・Δ だけの等式の真は、値の無い点まで言う道（`claim/vectors.rs`）へ
        if !sums && !["@diff(", "@lim(", "'"].iter().any(|m| row.source.contains(m)) && !repeated(row.source) {
            return None;
        }
        let now = if verdicts.iter().any(|v| matches!(v, Zero::Always(true))) { "スライダーの今の値で、" } else { "" };
        let point = if let [v] = letters.as_slice() { v.clone() } else { format!("({})", letters.join(", ")) };
        return Some(Scene::new(format!("成り立つ（真）。{now}両辺が決まるどの {point} でも等しい（恒等式）")));
    }
    if bare {
        return None;
    }
    // 特殊関数の等式は、値の誤差の幅が付けられなくても、2 つの点の値がはっきり違えば注に
    if n == 1 && matches!(verdicts[0], Zero::Unknown) && (special(&a[0]) || special(&b[0])) && letters == ["x"] {
        let gap = crate::diff::sub(a[0].clone(), b[0].clone());
        let at = |x: f64| crate::eval::Program::compile_with(&gap.substitute(&|v| (v == "x").then_some(Expr::Num(x))), &[], params).ok().and_then(|p| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].re.abs() > 1e-6).then_some(out[0].re)
        });
        if let (Some(v), Some(_)) = (at(1.0), at(2.5)) {
            crate::expand::add_note(&format!("恒等式としては偽: x = 1 で 左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(v)));
        }
        return None;
    }
    let (k, point, gap) = verdicts.into_iter().enumerate().find_map(|(k, v)| if let Zero::Never(p, d) = v { Some((k, p, d)) } else { None })?;
    let which = if n > 1 { format!("{} 番目の成分の ", k + 1) } else { String::new() };
    let at = if point.is_empty() { "どの点でも、".to_string() } else { format!("{} で ", vanish::point_text(&point)) };
    // $\nabla f=(2x,2y)$ は、勾配を書いた文（$\nabla f=0$・$\nabla f=\lambda\nabla g$ は、点を求める方程式）
    let stated = row.source.split_once('=').is_some_and(|(l, r)| l.trim_start().starts_with("@grad") && r.trim_start().starts_with('(') && !l.contains('+') && !r.contains("@grad"));
    if n > 1 && stated {
        return Some(Scene::new(format!("成り立たない（偽）。{at}{which}左 − 右 = {}", crate::critical::num_text(gap))));
    }
    crate::expand::add_note(&format!("恒等式としては偽: {at}{which}左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(gap)));
    None
}
