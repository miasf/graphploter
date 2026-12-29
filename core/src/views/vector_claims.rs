//! 数の空間を動くベクトルの恒等式（検算 q12）: $\forall u,v\in\mathbb R^4,\ |u\wedge v|^2=|u|^2|v|^2-(u\cdot v)^2$・
//! $\forall u,v\in\mathbb R^2,\ \omega(u,v)=-\omega(v,u)$・$\forall u,v,w\in\mathbb R^3,\ u\times(v\times w)=(u\cdot w)v-(u\cdot v)w$。
//!
//! ベクトルの成分を決めていない文字のまま $u=(u_1,\dots,u_n)$ と置き、両辺を成分の式に直して、差が式のまま 0 かを見る
//! （[`crate::exact::vanish`]）。0 と示せて、両辺がどの点でも値を持てば真、0 でない点が見つかれば、その成分が反例。どちらでもなければ、今までの道に渡す。
//!
//! 受けるのは、先頭が全部 ∀ で、範囲が $\mathbb R$・$\mathbb R^n$、中身が等式 1 つの行だけ（条件・論理の入った文は、[`crate::judge`]）

use super::{Row, Shaped};
use crate::diff::sub;
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};
use crate::scene::Scene;

/// 範囲の次元（ℝ は 1）。数の空間でなければ None
fn dimension(set: &str) -> Option<usize> {
    let s: String = set.chars().filter(|c| !c.is_whitespace()).collect();
    if s == "ℝ" || s == "[-∞,∞]" {
        return Some(1);
    }
    if let Some(n) = s.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')) {
        return n.parse().ok().filter(|n| *n >= 1);
    }
    let sides: Vec<&str> = s.split('×').collect();
    sides.iter().all(|t| *t == "[-∞,∞]").then_some(sides.len())
}

/// 先頭の ∀ の文字と次元の並び、中身の文
fn heads(source: &str) -> Option<(Vec<(String, usize)>, String)> {
    let s = Scan::new(source)?;
    let (mut out, mut k) = (Vec::new(), 0);
    while matches!(s.tok(k), Some(Tok::Op(o)) if o == "forall") {
        let e = s.close(k + 1)?;
        let (names, set) = {
            let inner = s.chars(s.end(k + 1), s.start(e));
            // ∀x∈ℝ は、範囲を書かない @forall(x) で届く
            let (a, b) = inner.split_once('∈').unwrap_or((&inner, "ℝ"));
            (a.to_string(), b.to_string())
        };
        let n = dimension(&set)?;
        for v in names.split(',') {
            let v = super::unwritten(v.trim());
            (!v.is_empty() && v.chars().all(|c| c.is_alphanumeric() || c == '_') && !out.iter().any(|(o, _): &(String, usize)| *o == v)).then(|| out.push((v, n)))?;
        }
        k = e + 1;
    }
    // 数だけが動く文は、微分の定義の極限 ∀x∈ℝ, lim_{h→0}… だけ
    (out.iter().any(|v| v.1 > 1) || !out.is_empty() && source.contains("@lim(")).then(|| (out, s.from(k).trim().to_string()))
}

/// ∀ で動くベクトルどうしの ∧（外積）のある文か。値の論理の「かつ」に書き直さないため（[`crate::value_logic`]）
pub(crate) fn wedges(source: &str, lines: &[&str], params: &crate::eval::Params) -> bool {
    let Some((vars, body)) = source.trim_start().starts_with("@forall(").then(|| heads(source.trim())).flatten() else { return false };
    let Some(s) = Scan::new(&body) else { return false };
    let vector = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if vars.iter().any(|x| x.0 == *v && x.1 > 1));
    // (Au)∧(Av)・(α∧β)(u,v) も
    let inside = |k: usize| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| (k..e).any(vector));
    let before = |k: usize| vector(k) || s.tok(k) == Some(&Tok::RParen) && (0..k).rev().find(|o| s.close(*o) == Some(k)).is_some_and(inside);
    let book = crate::forms::Book::new(lines.to_vec(), params);
    let form = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if book.is_form(&super::written(v)));
    (1..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Sym('∧')) && (before(k - 1) || vector(k + 1) || inside(k + 1) || form(k - 1) || form(k + 1)))
}

/// 成分の代わりの文字（ほかの行と重ならない、英字だけの名前）
fn letter(k: usize, i: usize) -> String {
    let a = |n: usize| (b'a' + (n % 26) as u8) as char;
    format!("qv{}{}{}", a(k), a(i / 26), a(i))
}

/// 片側を成分に（数・ベクトル。行列などは None）
fn side(text: &str, params: &crate::eval::Params) -> Option<Vec<Expr>> {
    let new = crate::forms::rewrite(text, params).ok()?;
    let text = new.as_deref().unwrap_or(text);
    // 直せなかった ∧ は、成分ごとの「かつ」と計算してはいけない
    if text.contains('∧') {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    if text.contains("@lim(") { Some(vec![e]) } else { super::identities::components(&e, params) }
}

/// 負にならないと形から分かる式か（$a\cdot a$・偶数乗・絶対値とその和・積）
fn nonnegative(e: &Expr) -> bool {
    use crate::functions::Func::*;
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Const(crate::parser::Constant::E | crate::parser::Constant::Pi) => true,
        Expr::Bin(BinOp::Mul, a, b) if a == b => true,
        Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => nonnegative(a) && nonnegative(b),
        Expr::Bin(BinOp::Pow, a, b) => nonnegative(a) || matches!(&**b, Expr::Num(k) if k.rem_euclid(2.0) == 0.0),
        Expr::Call(Abs | Sqrt | Exp | Cosh, _) => true,
        _ => false,
    }
}

/// 0 にならないと形から分かる式か（0 でない数・$1+x^2$・$e^x$）
fn nonzero(e: &Expr) -> bool {
    use crate::functions::Func::*;
    match e {
        Expr::Num(v) => *v != 0.0,
        Expr::Const(_) | Expr::Call(Exp | Cosh, _) => true,
        Expr::Neg(a) => nonzero(a),
        Expr::Bin(BinOp::Mul, a, b) => nonzero(a) && nonzero(b),
        Expr::Bin(BinOp::Add, a, b) => nonnegative(a) && nonnegative(b) && (nonzero(a) || nonzero(b)),
        Expr::Bin(BinOp::Pow, a, _) => nonzero(a),
        _ => false,
    }
}

/// どの実数の成分でも値を持つと形から言える式か。∀ の文は、$\frac1a$ の $a=0$ のように両辺とも値の無い点があれば、差が 0 でも真ではない
fn total(e: &Expr) -> bool {
    use crate::functions::Func::*;
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => total(a) && total(b),
        Expr::Neg(a) => total(a),
        Expr::Bin(BinOp::Div, a, b) => total(a) && total(b) && nonzero(b),
        Expr::Bin(BinOp::Pow, a, b) if matches!(&**b, Expr::Num(k) if *k < 0.0 && k.fract() == 0.0) => total(a) && nonzero(a),
        Expr::Call(Sqrt, v) => v.iter().all(|a| total(a) && nonnegative(a)),
        Expr::Call(Floor | Ceil | Round | Sign, _) => false,
        e => crate::claim::defined_everywhere(e),
    }
}

/// 書いた側の全体が、どの点でも値を持つと言えるか。極限は、多項式と三角・指数だけの差の商か、続いた式のときだけ
fn holds_everywhere(e: &Expr, params: &crate::eval::Params) -> bool {
    let Expr::Binder { op, var, args, body } = e else {
        return super::identities::components(e, params).is_some_and(|v| v.iter().all(total));
    };
    let ([target, ..], "lim") = (args.as_slice(), op.as_str()) else { return false };
    let mut inner = params.clone();
    inner.remove(var);
    let Some(parts) = super::identities::components(body, &inner) else { return false };
    parts.iter().all(|p| {
        if total(p) {
            return true;
        }
        // 差の商 (f(x+h)−f(x))/h: 分子がなめらかで、分母は動く文字だけ
        let Expr::Bin(BinOp::Div, a, b) = p else { return false };
        let smooth = std::cell::Cell::new(true);
        let _ = a.rewrite(&|x| {
            smooth.set(smooth.get() && !matches!(x, Expr::Call(crate::functions::Func::Abs | crate::functions::Func::Sqrt | crate::functions::Func::Min | crate::functions::Func::Max, _)));
            None
        });
        smooth.get() && total(a) && matches!(&**b, Expr::Var(v) if v == var) && matches!(target, Expr::Num(z) if *z == 0.0)
    })
}

enum Verdict {
    True(bool),
    False(Vec<(String, String)>, f64),
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.trim_start().starts_with("@forall(") || row.source.contains(['⇒', '⇔', '∨', '¬', '<', '>', '≤', '≥', '≠', '⦃', '⟦', ';', '∣']) {
        return Ok(Shaped::No);
    }
    let Some((vars, body)) = heads(row.source.trim()) else { return Ok(Shaped::No) };
    let Some(s) = Scan::new(&body) else { return Ok(Shaped::No) };
    let n = s.len_tokens();
    let cuts: Vec<usize> = (0..n).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_)))).collect();
    let [cut] = cuts[..] else { return Ok(Shaped::No) };
    if s.tok(cut) != Some(&Tok::Rel(Rel::Eq)) || (0..n).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists" | "unique"))) {
        return Ok(Shaped::No);
    }
    let sides = [s.until(cut), s.from(cut + 1)];
    let defs = crate::expand::current_defs();
    let lines: Vec<String> = defs.views.lines().iter().map(|l| l.to_string()).collect();
    // 同じ名前の行・スライダーは、束縛が隠す
    let mut params = row.params.clone();
    params.retain(|p, _| !vars.iter().any(|v| v.0 == *p));
    let hidden = |l: &String| l.split_once('=').is_some_and(|(h, _)| vars.iter().any(|v| super::unwritten(h.split('(').next().unwrap_or_default().trim()) == v.0));
    let mut own: Vec<String> = lines.iter().filter(|l| !hidden(l)).cloned().collect();
    // 数の文字は、そのまま動く文字（x=… の行は、値の定義にならない）
    for (k, (v, n)) in vars.iter().enumerate().filter(|v| v.1.1 > 1) {
        let parts: Vec<String> = (0..*n).map(|i| super::written(&letter(k, i))).collect();
        own.push(format!("{}=({})", super::written(v), parts.join(",")));
    }
    let free: Vec<String> = vars.iter().enumerate().flat_map(|(k, (v, n))| (0..*n).map(move |i| if *n == 1 { v.clone() } else { letter(k, i) })).collect();
    let found = apart(|| {
        let _defs = crate::expand::install(crate::expand::Defs::parse(&own.join("\n"), &params));
        verdict(&sides, &free, &vars, &params)
    });
    let Some(found) = found else { return Ok(Shaped::No) };
    crate::forms::note_names(&body, &lines.iter().map(String::as_str).collect::<Vec<_>>(), &params);
    super::note_sliders(&body, &params);
    let named = vars.iter().map(|v| crate::expand::screen_name(&v.0)).collect::<Vec<_>>().join(", ");
    Ok(Shaped::Scene(Scene::new(match found {
        Verdict::True(now) => format!("成り立つ（真）。{}どの {named} でも、両辺の成分がすべて等しい（恒等式）", if now { "スライダーの今の値で、" } else { "" }),
        Verdict::False(at, gap) => format!("成り立たない（偽）。反例: {}（左 − 右 = {}）", at.iter().map(|(v, p)| format!("{} = {p}", crate::expand::screen_name(v))).collect::<Vec<_>>().join("、"), crate::critical::num_text(gap)),
    })))
}

/// 中で定義を入れ替えて調べる間の、注と使った名前の記録を戻す
fn apart<T>(run: impl FnOnce() -> T) -> T {
    let (notes, used, sliders) = (crate::expand::notes(), crate::expand::used(), crate::expand::used_params());
    let out = run();
    crate::expand::clear_notes();
    notes.iter().for_each(|n| crate::expand::add_note(n));
    used.iter().for_each(|n| crate::expand::note_used(n));
    crate::expand::note_params(&sliders);
    out
}

fn verdict(sides: &[String; 2], free: &[String], vars: &[(String, usize)], params: &crate::eval::Params) -> Option<Verdict> {
    let (mut a, mut b) = (side(&sides[0], params)?, side(&sides[1], params)?);
    let everywhere = a.iter().chain(&b).all(|e| holds_everywhere(e, params));
    let n = a.len().max(b.len());
    for v in [&mut a, &mut b] {
        if n > 1 && matches!(v.as_slice(), [Expr::Num(z)] if *z == 0.0) {
            *v = vec![Expr::Num(0.0); n];
        }
    }
    if a.len() != b.len() {
        return None;
    }
    let mut now = false;
    let mut open = false;
    for (p, q) in a.iter().zip(&b) {
        // 決めていない文字の残る式は、ほかの道
        let mut names = Vec::new();
        [p, q].iter().for_each(|e| e.collect_vars(&mut names));
        if names.iter().any(|v| !params.contains_key(v) && !free.contains(v) && !crate::expand::is_defined(v)) {
            return None;
        }
        let (t, asm) = vanish::expr_with(&sub(p.clone(), q.clone()), params, free).ok()?;
        match vanish::decide(&t, &asm, &[], params) {
            Zero::Always(s) => now |= s,
            Zero::Unknown => open = true,
            Zero::Never(point, gap) => {
                let value = |name: &String| point.iter().find(|x| x.0 == *name).map_or("0".to_string(), |x| super::forms::term_words(&x.1));
                let mut names = free.iter();
                let at = vars
                    .iter()
                    .map(|(v, n)| {
                        let parts: Vec<String> = names.by_ref().take(*n).map(value).collect();
                        (v.clone(), if *n == 1 { parts.concat() } else { format!("({})", parts.join(", ")) })
                    })
                    .collect();
                return Some(Verdict::False(at, gap));
            }
        }
    }
    (!open && everywhere).then_some(Verdict::True(now))
}
