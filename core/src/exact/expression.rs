//! 定義した関数を使った式を、代入した形で出す（`f(x) = x^2` の行があるとき `f(x+2)` → $(x+2)^2$、`f(\sin x)` → $\sin^2 x$）。
//!
//! 行が「定義した関数の呼び出しを含む式」か「`y = …`（左辺は座標 1 つ）」のとき、右辺を厳密値の道で変換し（定義の本体に引数を入れる）、
//! 答えに座標（・媒介変数）が残れば、その式を右下に出す（「行に追加」もできる）。
//! - 形は代入しただけ（展開しない。展開は `\operatorname{expand}`）。正規化で数どうしはまとまる
//! - スライダーの文字は今の値にせず、文字のまま（$f(x) = ax^2$ なら $f(x+2) = a(x+2)^2$）
//! - 照らし合わせ: 座標とスライダーにいくつかの有理数を入れ、今の道（定義を展開して f64 で計算）の値と比べる。
//!   定義域の違い（$\sqrt{x^2}$ を $x$ にするような変形の誤り）は、負の点で食い違って捨てる
//! - 座標・媒介変数は実数なので、その性質で書き換える（$\sqrt{x^2} = |x|$。文書 7 の EX8）。入れる値も性質に合わせる（[`assume::sample`]）
//! - 答えに座標が残らない（`f(2)`）・スライダーだけが残る（`f(a)`）なら、今までの厳密値の道（数の値）に任せる

use super::assume::{self, Assumptions};
use super::latex::{to_engine, to_latex, Style};
use super::term::Term;
use super::{ball, Outcome, Report, Stop};
use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{Expr, Rel};

/// 照らし合わせに入れる値の組の数（値は文字の性質に合わせた [`assume::sample`]。座標・スライダーごとにずらす。実数には負の数も入れる）
const POINTS: usize = 8;

/// 式の中に、定義した関数（`Def::Function`）の呼び出しがあるか
fn calls_defined_function(e: &Expr, defs: &crate::expand::Defs) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        if let Expr::Apply { name, .. } = n {
            if matches!(defs.get(name), Some(Def::Function { .. })) {
                found.set(true);
            }
        }
        None
    });
    found.get()
}

/// 式の「重さ」: 文字（座標・スライダー・束縛された変数）と関数の呼び出し・根号の数。
/// 簡単にした形を出すのは、これが減ったときだけ（`x^2+2x+1`・`sqrt(x)` のような、もともと簡単な行では出さない）
fn expr_weight(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0usize);
    e.rewrite(&|x| {
        match x {
            Expr::Var(_) | Expr::Call(..) | Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } => n.set(n.get() + 1),
            // 整数でない指数のべき（根号）と、e^x
            Expr::Bin(crate::parser::BinOp::Pow, b, k) if !matches!(&**k, Expr::Num(v) if v.fract() == 0.0) || matches!(&**b, Expr::Const(crate::parser::Constant::E)) => n.set(n.get() + 1),
            _ => {}
        }
        None
    });
    n.get()
}

fn term_weight(t: &Term) -> usize {
    match t {
        Term::Sym(_) => 1,
        Term::Num(_) | Term::Atom(_) => 0,
        Term::Fn(_, v) => 1 + v.iter().map(term_weight).sum::<usize>(),
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().map(term_weight).sum(),
        Term::Pow(b, e) => {
            let root = !matches!(&**e, Term::Num(q) if super::num::as_int(q).is_some()) || **b == Term::Atom(super::term::Atom::E);
            usize::from(root) + term_weight(b) + term_weight(e)
        }
    }
}

/// 式の中の文字
fn syms(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Sym(s) => {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
        Term::Num(_) | Term::Atom(_) => {}
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().for_each(|a| syms(a, out)),
        Term::Pow(b, e) => {
            syms(b, out);
            syms(e, out);
        }
    }
}

/// 動く文字（座標・媒介変数）か。ベクトルに定義した u・v は動かない（文書 30 の NX2）
fn moves(name: &str) -> bool {
    crate::equation::coord_index(name).is_some() || matches!(name, "t" | "u" | "v") && crate::expand::defined_point(name).is_none()
}

/// 実部・虚部・共役・偏角を取った中に、文字 z・w がある（実数の座標ではなく、複素数の文字）。$\operatorname{Im}z$ を 0 にしない
pub(super) fn complex_letter(e: &Expr, depth: usize) -> bool {
    let found = std::cell::Cell::new(false);
    let uses = |e: &Expr| e.uses_var("z") || e.uses_var("w");
    e.rewrite(&|x| {
        // 積分・和の文字の z は、外から見えない
        if matches!(x, Expr::Binder { var, .. } if var == "z" || var == "w") {
            return Some(x.clone());
        }
        found.set(found.get() || match x {
            Expr::Call(Func::Re | Func::Im | Func::Conj | Func::Arg, v) => v.iter().any(uses),
            Expr::Apply { args, .. } if depth > 0 && args.iter().any(uses) => crate::expand::inlined(x).is_some_and(|b| complex_letter(&b, depth - 1)),
            _ => false,
        });
        None
    });
    found.get()
}

/// 照らし合わせ: 答え `t` と元の式 `body`（今の道）の値を、いくつかの点で比べる。比べられた点が 3 つ以上要る
fn check(t: &Term, body: &Expr, params: &Params, a: &Assumptions) -> Result<(), String> {
    let mut vars = Vec::new();
    syms(t, &mut vars);
    // 元の式が使う座標・媒介変数（答えで消えたものも入れる）
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    for v in used {
        let coord = moves(&v);
        if (coord || params.contains_key(&v)) && !vars.contains(&v) {
            vars.push(v);
        }
    }
    let (sliders, coords): (Vec<String>, Vec<String>) = vars.into_iter().partition(|v| params.contains_key(v));
    let mut ok = 0;
    let names: Vec<String> = coords.iter().chain(&sliders).cloned().collect();
    'points: for (k, point) in assume::sample_points(&names, a, POINTS).into_iter().enumerate() {
        let mut p = params.clone();
        let mut exact = t.clone();
        let mut inputs: Vec<Vec<f64>> = Vec::new();
        for (i, (name, v)) in point.iter().enumerate() {
            // 0 で割る点は使わない
            let Ok(u) = super::diff::subst_checked(&exact, name, v) else { continue 'points };
            exact = u;
            let f = v.as_rat().map_or(f64::NAN, |q| q.to_f64().value());
            if i < coords.len() && f.is_nan() {
                // 複素数の文字の値は、スライダーの値と同じに入れる
                let Ok(z) = ball::value(v, 64) else { continue 'points };
                let (re, im) = z.to_f64();
                p.insert(name.clone(), num_complex::Complex64::new(re, im));
            } else if i < coords.len() {
                inputs.push(vec![f]);
            } else {
                p.insert(name.clone(), num_complex::Complex64::new(f, 0.0));
            }
        }
        if !exact.is_number() || exact.has_division_by_zero() {
            continue;
        }
        let Ok(a) = ball::value(&exact, 64) else { continue };
        let a = a.to_f64();
        // 今の道: 定義を展開して、座標を変数にして f64 で計算する
        let expanded = crate::expand::expand(body, &p).map_err(|e| format!("今の道で展開できません（{e}）"))?;
        let names: Vec<&str> = coords.iter().filter(|n| !p.contains_key(*n)).map(String::as_str).collect();
        let prog = crate::eval::Program::compile_with(&expanded, &names, &p).map_err(|e| format!("今の道で計算できません（{e}）"))?;
        let refs: Vec<&[f64]> = inputs.iter().map(Vec::as_slice).collect();
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&refs, &mut out);
        let b = out[0];
        if !(b.re.is_finite() && b.im.is_finite()) {
            continue;
        }
        let d = ((a.0 - b.re).powi(2) + (a.1 - b.im).powi(2)).sqrt();
        if d > super::check::F64_TOLERANCE * b.norm().max(1.0) {
            return Err(format!("点 {k} で今の道の値 {b} と違います（{a:?}）"));
        }
        ok += 1;
    }
    if ok < 3 {
        return Err("確かめられる点が足りません".into());
    }
    Ok(())
}

/// 行が、定義した関数を使った式（`f(x+2)`・`y = f(\sin x)`）なら、代入した式の答え。そうでなければ None（ほかの道に任せる）
pub fn report(source: &str, params: &Params, work: u64) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let names = defs.names();
    // `y = 右辺`（左辺は座標 1 つで、右辺に出てこない）か、関係の無い式
    let (head, body) = if source.contains('=') {
        let chains = crate::parser::parse_system_with(source, &names).ok()?;
        let [chain] = chains.as_slice() else { return None };
        let (Some(Expr::Var(h)), Some(r)) = (chain.exprs.first(), chain.exprs.get(1)) else { return None };
        if chain.rels != [Rel::Eq] || crate::equation::coord_index(h).is_none() || r.uses_var(h) {
            return None;
        }
        (Some(h.clone()), r.clone())
    } else {
        (None, crate::parser::parse_with(source, &names).ok()?)
    };
    if complex_letter(&body, 4) {
        return None;
    }
    // 定義した関数を使わない式は、正規化で簡単になったときだけ（sin²x + cos²x → 1、sin²(x + x) → sin²2x）
    let simplify = !calls_defined_function(&body, &defs);
    if simplify {
        let mut vs = Vec::new();
        body.collect_vars(&mut vs);
        if !vs.iter().any(|v| moves(v)) {
            return None;
        }
    }
    // 折れ目のある関数の導関数は、区間ごとの式と、微分できない点の注で（文書 33）
    let bent = bent(&body, &defs, params);
    // x/|x| のように 1 つの式で書ける導関数は、その式のまま。max・min は、区間ごとに
    if let Some((k, x)) = bent.as_ref().filter(|(k, _)| !k.single) {
        let st = Style { decimal: false, input: false };
        let cases = k.cases.clone().unwrap_or_else(|| to_latex(&k.pieces[0], &st));
        let head_latex = head.as_ref().map(|h| format!("{h}=")).unwrap_or_default();
        let mut rep = Report { notes: k.notes.clone(), latex: cases.clone(), input_latex: format!("{head_latex}{cases}"), ..Report::new(Outcome::Found(Term::List(k.pieces.clone()))) };
        rep.engine = format!("{x} の区間ごとの式");
        rep.rules.push("折れ目で分け、区間ごとに微分して、今の道の値と比べた");
        return Some(rep);
    }
    let (r, used) = super::with_work_limit(work, || -> Result<(Term, bool, bool, Assumptions), Stop> {
        let mut c = super::convert::Converter::new(&defs, params);
        c.keep_params = true;
        let t = c.term(&body)?;
        // 座標・媒介変数は実数（Converter が出てきた文字に付けた性質）
        let t = assume::refine(&t, &c.assume);
        Ok((t, c.decimal, c.antiderivative.is_some(), c.assume))
    });
    let (mut t, decimal, antiderivative, assumptions) = r.ok()?;
    // 定義した関数を使わない式は、簡約の探索（EX9）で形を選ぶ（約分 (x² − 1)/(x − 1) → x + 1（x ≠ 1 のとき）、対数をまとめる など）。
    // 定義した関数の行は「代入しただけ」の形のまま。多項式の行（y = x² + 2x + 1）は因数分解して出さない（もともと簡単な行）
    let mut conditions = Vec::new();
    let mut extra_work = 0;
    if simplify && !antiderivative && super::simplify::worth_trying(&t) {
        let s = super::simplify::simplify_full(&t, &assumptions, super::simplify::Prefer::Any, &super::Budget::new(super::simplify_budget(work)));
        extra_work = s.work;
        if s.changed {
            t = s.term;
            conditions = s.conditions;
        }
    }
    // 不定積分の行は、原始関数の道（+ C と、微分して戻る確かめ）に任せる
    if antiderivative {
        return None;
    }
    // 座標・媒介変数が残らない式（`f(2)`・スライダーだけの `f(a)`）は、数の値の道に任せる。組・行列の値もまだ
    let mut vs = Vec::new();
    syms(&t, &mut vs);
    if matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return None;
    }
    if simplify {
        // 簡単になっていなければ出さない（座標が消えて数になったもの（sin²x + cos²x = 1）も出す）。
        // 微分を計算した式 (x^x)′ = x^x (ln x + 1) は、元より長くても答え（文書 33 の TI13）
        if term_weight(&t) >= expr_weight(&body) && !super::convert::uses_derivative(&body) {
            return None;
        }
    } else if !vs.iter().any(|v| !params.contains_key(v)) {
        return None;
    }
    let mut rep = Report { decimal, work: used + extra_work, ..Report::new(Outcome::NotFound(String::new())) };
    if let Err(why) = check(&t, &body, params, &assumptions) {
        rep.outcome = Outcome::Rejected(format!("代入した式が元の式と同じ値になりません（{why}）"));
        return Some(rep);
    }
    rep.notes = bent.map(|(k, _)| k.notes).unwrap_or_default();
    let st = Style { decimal, input: false };
    let sti = Style { decimal, input: true };
    let head_latex = head.as_ref().map(|h| format!("{h}=")).unwrap_or_default();
    rep.latex = super::simplify::with_conditions(&to_latex(&t, &st), &conditions);
    rep.conditions = conditions;
    rep.input_latex = format!("{head_latex}{}", to_latex(&t, &sti));
    rep.engine = format!("{head_latex}{}", to_engine(&t));
    rep.rules.push(if simplify { "正規化で簡単になった形を、いくつかの点で今の道と比べた" } else { "定義した関数に引数を代入し、いくつかの点で今の道と比べた" });
    rep.outcome = Outcome::Found(t);
    Some(rep)
}

/// 式の全体が 1 回の微分 $\frac d{dx}f$・$f'(x)$ で、`f` に折れ目があれば、その導関数と、変数の名前
fn bent(body: &Expr, defs: &crate::expand::Defs, params: &Params) -> Option<(super::kinks::Kinked, String)> {
    let (x, f) = match body {
        Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => (var.clone(), (**body).clone()),
        Expr::Apply { name, primes: 1, args } => match args.as_slice() {
            [Expr::Var(x)] => (x.clone(), Expr::Apply { name: name.clone(), primes: 0, args: args.clone() }),
            _ => return None,
        },
        _ => return None,
    };
    if !moves(&x) {
        return None;
    }
    let budget = super::Budget::new(300_000);
    super::with_work_limit(300_000, || {
        let t = super::convert::Converter::new(defs, params).term_with(vec![(x.clone(), Term::Sym(x.clone()))], &f).ok()?;
        let k = super::kinks::derivative(&t, &x, &budget)?;
        // 今の道の導関数の値と比べる
        let expanded = crate::expand::expand(body, params).ok()?;
        let prog = crate::eval::Program::compile_with(&expanded, &[x.as_str()], params).ok()?;
        let value = |v: f64| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            prog.eval_batch(&[&[v]], &mut out);
            (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
        };
        super::kinks::agrees(&t, &x, &k, &value).then_some((k, x.clone()))
    })
    .0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_rejects_a_wrong_domain() {
        // √(x²) を x にするような変形の誤りは、負の点で食い違って捨てる
        let params = Params::new();
        let body = crate::parser::parse("sqrt(x^2)").unwrap();
        let real = Assumptions::new().with("x", assume::Props::REAL);
        assert!(check(&Term::Sym("x".into()), &body, &params, &real).is_err());
        assert!(check(&super::super::term::pow(super::super::term::pow(Term::Sym("x".into()), Term::int(2)), Term::rat(1, 2)), &body, &params, &real).is_ok());
    }
}
