//! 2 つの点を両方とも動かす差の商 $\lim_{(u,v)\to(a,a),\,u\ne v}\frac{f(u)-f(v)}{u-v}$ と、割る式が $(u-v)^k$ の 2 変数の極限。
//!
//! **なめらかな式**（[`diagonal`]。[`crate::exact`] の多変数の極限が先に呼ぶ）: $N(u,v)$ が点 $(a,a)$ のまわりで何回でも微分でき、
//! $N,\partial_uN,\dots,\partial_u^{k-1}N$ が対角線 $u=v$ の上で恒等的に 0 なら、テイラーの定理の積分の余りから
//! $$\frac{N(u,v)}{(u-v)^k}=\int_0^1\frac{(1-s)^{k-1}}{(k-1)!}\,\partial_u^kN(v+s(u-v),v)\,ds\ \longrightarrow\ \frac{\partial_u^kN(a,a)}{k!}$$
//! どの近づき方でもこの値になるので、経路を調べるだけでは言えない「存在する」が言える。$a$ は決めていない文字でもよい。
//!
//! **場合分け・絶対値のある関数**（[`read`]）: $f$ が $a$ で連続で、$a$ のほかの近くで微分できるとき、この極限が $L$ になるのは、
//! ちょうど $\lim_{x\to a}f'(x)=L$ のとき（$u,v$ の間の平均値の定理と、$u\to v$ とした式）。$f'(a)$ があるだけでは足りない:
//! $x^2\sin\frac1x$ の $0$ では $f'(0)=0$ だが、この極限は無い

use super::{answer, number, point, with_definitions, Answer, Edge};
use crate::exact::num::{as_int, Int, Rat};
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::exact::{diff, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::{Read, Sheet};

fn gone(t: &Term) -> bool {
    t.is_zero() || crate::textbook::hypercomplex::tidy(t.clone()).is_zero() || vanish::simple(t, &Default::default()).is_zero() || crate::textbook::hypercomplex::zero(t)
}

/// 点 `at` のまわりで、何回でも微分できると分かる式か。値の決まっていない文字のある所は、式の値が決まる（分母が 0 でない・根号や対数の中が正の）点として見る
fn regular(t: &Term, vars: [&str; 2], at: &Term) -> bool {
    let here = |t: &Term| vars.iter().try_fold(t.clone(), |t, v| diff::subst_checked(&t, v, at).ok());
    let free = |t: &Term| {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        vars.iter().all(|v| !names.iter().any(|n| n == v))
    };
    // 点での値が 0 でない・正。文字が残れば、そうなる文字だけを見る
    let nonzero = |t: &Term| here(t).is_some_and(|v| if v.is_number() { crate::exact::values::real_sign(&v).is_some_and(|s| s != 0) } else { !gone(&v) });
    let positive = |t: &Term| here(t).is_some_and(|v| if v.is_number() { crate::exact::values::real_sign(&v) == Some(1) } else { !gone(&v) });
    let sub = |t: &Term| regular(t, vars, at);
    if free(t) {
        return !t.has_division_by_zero();
    }
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(sub),
        Term::Pow(b, e) => match e.as_rat() {
            Some(q) if as_int(q).is_some() => sub(b) && (*q >= Rat::ZERO || nonzero(b)),
            _ => sub(b) && sub(e) && positive(b),
        },
        Term::Fn(f, v) if v.len() == 1 => sub(&v[0]) && match f {
            Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh => true,
            Func::Tan => nonzero(&Term::Fn(Func::Cos, v.clone())),
            Func::Ln | Func::Sqrt => positive(&v[0]),
            // 中が 0 でなければ、近くでは ± の式
            Func::Abs => here(&v[0]).is_some_and(|w| w.is_number()) && nonzero(&v[0]),
            _ => false,
        },
        _ => false,
    }
}

/// `t` の、文字 `vars` が両方とも `at` に近づく極限（割る式が $(u-v)^k$ の倍数で、上のわけで決まるとき）
pub(crate) fn diagonal(t: &Term, vars: &[&str], at: &[Term]) -> Option<Term> {
    let ([u, v], [a, b]) = (vars, at) else { return None };
    if !gone(&sub(a.clone(), b.clone())) {
        return None;
    }
    let apart = sub(Term::Sym((*u).into()), Term::Sym((*v).into()));
    // 因子 (c(u − v))^(-k) の c と k
    let divided = |f: &Term| -> Option<(Term, u32)> {
        let Term::Pow(base, e) = f else { return None };
        let k = as_int(e.as_rat()?).and_then(|k| i64::try_from(&k).ok()).filter(|k| (-8..0).contains(k))?;
        if !gone(&diff::subst_checked(base, u, &Term::Sym((*v).into())).ok()?) {
            return None;
        }
        let c = vanish::simple(&diff::diff(base, u).ok()?, &Default::default());
        (c.is_number() && !gone(&c) && gone(&sub((**base).clone(), mul(vec![c.clone(), apart.clone()])))).then(|| (pow(c, e.as_ref().clone()), k.unsigned_abs() as u32))
    };
    let items = if let Term::Add(v) = t { v.clone() } else { vec![t.clone()] };
    let parts: Vec<(Term, u32)> = items.iter().map(|i| {
        let factors = if let Term::Mul(v) = i { v.clone() } else { vec![i.clone()] };
        let (mut rest, mut times) = (Vec::new(), 0);
        for f in factors {
            match divided(&f) {
                Some((c, k)) => {
                    rest.push(c);
                    times += k;
                }
                None => rest.push(f),
            }
        }
        (mul(rest), times)
    }).collect();
    let k = parts.iter().map(|p| p.1).max().filter(|k| *k > 0)?;
    let top = add(parts.into_iter().map(|(t, j)| mul(vec![t, pow(apart.clone(), Term::int(i64::from(k - j)))])).collect());
    if !regular(&top, [u, v], a) {
        return None;
    }
    let mut now = top;
    let mut size = 1i64;
    for j in 1..=k {
        if !gone(&diff::subst_checked(&now, u, &Term::Sym((*v).into())).ok()?) {
            return None;
        }
        now = diff::diff(&now, u).ok()?;
        size *= i64::from(j);
    }
    let value = [u, v].iter().try_fold(now, |t, x| diff::subst_checked(&t, x, a).ok())?;
    let value = vanish::simple(&mul(vec![value, Term::Num(Rat::ONE / Rat::from(Int::from(size)))]), &Default::default());
    (!value.has_division_by_zero()).then_some(value)
}

/// 対角線から外れた、点のすぐ近くの 2 か所の高い精度の値が、`value` に近づいているか（文字の残る値は確かめない）
pub(crate) fn confirmed(t: &Term, vars: &[&str], at: &[Term], value: &Term) -> bool {
    let gap = |n: u64| -> Option<f64> {
        let near = |i: usize, k: i64| add(vec![at[i].clone(), Term::rat(k, n)]);
        let t = [near(0, 1), near(1, -2)].iter().zip(vars).try_fold(t.clone(), |t, (a, v)| diff::subst_checked(&t, v, a).ok())?;
        crate::exact::ball::eval(&sub(t, value.clone()), 400).ok().map(|b| b.to_f64()).map(|v| v.0.hypot(v.1))
    };
    value.is_number() && matches!((gap(1_000_000), gap(1_000_000_000_000)), (Some(p), Some(q)) if q <= 1e-9 && q <= p + 1e-30 && p < 1.0)
}

/// 中身の割り算のどれかの割る式が、$u=v$ の上で恒等的に 0 か
pub(super) fn divides(body: &str, u: &str, v: &str, sheet: &Sheet) -> bool {
    let (u, v) = (crate::views::unwritten(u.trim()), crate::views::unwritten(v.trim()));
    with_definitions(sheet, || {
        let Ok(e) = crate::parser::parse_with(body, &crate::expand::names()) else { return false };
        let found = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            if let Expr::Bin(BinOp::Div, _, low) = e {
                let low = low.substitute(&|w| (*w == u).then(|| Expr::Var(v.clone())));
                found.set(found.get() || super::kept::settled(&low, std::slice::from_ref(&v), sheet).is_some_and(|t| gone(&t)));
            }
            None
        });
        found.get()
    })
}

/// `@mlim((u,v),(a,b)) 中身` 1 つ
struct Limit {
    from: usize,
    to: usize,
    letters: [String; 2],
    at: String,
    body: String,
}

fn limits(s: &Scan) -> Vec<Limit> {
    let one = |k: usize| -> Option<Limit> {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "mlim") {
            return None;
        }
        let end = s.close(k + 1)?;
        let [l, p]: [String; 2] = s.arguments(k + 1, end).try_into().ok()?;
        let pair = |t: &str| -> Option<[String; 2]> {
            let s = Scan::new(t)?;
            let e = s.close(0).filter(|e| e + 1 == s.len_tokens())?;
            s.arguments(0, e).try_into().ok()
        };
        let ([u, v], [a, b]) = (pair(&l)?, pair(&p)?);
        let to = if s.tok(end + 1) == Some(&Tok::LParen) { s.close(end + 1)? } else { return None };
        (a == b).then(|| Limit { from: k, to, letters: [crate::views::unwritten(&u), crate::views::unwritten(&v)], at: a, body: s.chars(s.start(end + 1), s.end(to)) })
    };
    (0..s.len_tokens()).filter_map(one).collect()
}

/// 中身が $\frac{F(u)-F(v)}{c(u-v)}$ なら、$F$（文字は `x`）と $c$
fn quotient(l: &Limit) -> Option<(Expr, Expr)> {
    let [u, v] = &l.letters;
    let put = |e: &Expr, a: &str, b: &str| e.substitute(&|w| (w == a).then(|| Expr::Var(b.into())));
    let bare = |e: &Expr, w: &str| !e.uses_var(w);
    let Expr::Bin(BinOp::Div, top, low) = crate::parser::parse_with(&l.body, &crate::expand::names()).ok()? else { return None };
    let split = |e: &Expr| -> Option<(Expr, bool)> {
        let Expr::Bin(BinOp::Sub, p, q) = e else { return None };
        let straight = bare(p, v) && bare(q, u) && put(p, u, "x") == put(q, v, "x");
        let turned = bare(p, u) && bare(q, v) && put(p, v, "x") == put(q, u, "x");
        (straight || turned).then(|| (put(p, if straight { u } else { v }, "x"), straight))
    };
    let (f, up) = split(&top)?;
    let (scale, low) = match *low {
        Expr::Bin(BinOp::Mul, c, d) if bare(&c, u) && bare(&c, v) => (*c, *d),
        e => (Expr::Num(1.0), e),
    };
    let (g, down) = split(&low)?;
    (g == Expr::Var("x".into())).then(|| (f, if up == down { scale } else { Expr::Neg(Box::new(scale)) }))
}

/// 場合分け・折れ目のある $F$ の、この極限。決められなければ None
fn bent(l: &Limit, sheet: &Sheet) -> Option<Result<Term, String>> {
    let (f, scale) = quotient(l)?;
    let a = number(&l.at, sheet)?;
    let (here, left, right) = point::slopes_beside(&f, &a, sheet)?;
    let shown = |t: &Term| super::show::term_text(t).unwrap_or_else(|| "…".into());
    for (side, e) in [("左", &left.0), ("右", &right.0)] {
        match e {
            Edge::At(t) if gone(&sub(t.clone(), here.clone())) => {}
            Edge::At(t) => return Some(Err(format!("F(u) − F(v) の F が {0} で連続でない（{side}からの極限 {1}、値 {2}）ので、{0} をはさんで近づけると、差の商はいくらでも大きくなります", shown(&a), shown(t), shown(&here)))),
            _ => return None,
        }
    }
    let c = with_definitions(sheet, || crate::exact::convert::Converter::new(&crate::expand::current_defs(), sheet.params).with_letters(&[], &[], &scale).ok()).filter(|c| c.is_number() && !gone(c))?;
    match (&left.1, &right.1) {
        (Edge::At(p), Edge::At(q)) if gone(&sub(p.clone(), q.clone())) => Some(Ok(vanish::simple(&mul(vec![p.clone(), pow(c, Term::int(-1))]), &Default::default()))),
        // 両側とも同じ符号の ∞ なら、「無い」でなく発散（今までの道に任せる）
        (Edge::Up, Edge::Up) | (Edge::Down, Edge::Down) => None,
        (Edge::Open(_) | Edge::Missing, _) | (_, Edge::Open(_) | Edge::Missing) => None,
        (p, q) => Some(Err(format!("{0} の近くの点での導関数が、x → {0} で 1 つの値に近づきません（左から: {1}、右から: {2}）", shown(&a), told(p)?, told(q)?))),
    }
}

/// 片側の極限の様子の文
fn told(e: &Edge) -> Option<String> {
    let text = super::show::term_text;
    match e {
        Edge::Swing(l, h) => Some(format!("{} と {} の間で振動", text(l)?, text(h)?)),
        e => super::slope::value(e),
    }
}

/// 先に読む段（[`super::ahead`]）: 条件 $u\ne v$ を外し、等式の中の極限と、場合分けの関数の極限を値にする
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@mlim") {
        return Ok(None);
    }
    let opened = if line.contains("@mlimon(") { super::along::read(line, sheet, &mut Vec::new()).ok().flatten() } else { None };
    let text = opened.as_deref().unwrap_or(line);
    let Some(s) = Scan::new(text) else { return Ok(None) };
    let found = limits(&s);
    if found.is_empty() {
        return Ok(opened);
    }
    let alone = found.len() == 1 && found[0].from == 0 && found[0].to + 1 == s.len_tokens();
    let broken = ["@cases", "abs", "sign"].iter().any(|w| text.contains(w) || sheet.lines.iter().any(|l| l.contains(w)));
    let (mut out, mut from) = (String::new(), 0);
    for l in &found {
        let value = if alone && !broken { None } else { smooth(l, sheet) };
        let value = match value {
            Some(t) => Some(t),
            None if broken => match with_definitions(sheet, || bent(l, sheet)) {
                Some(Ok(t)) => {
                    notes.push("差の商の極限は、近くの点での導関数の極限で決めました（2 つの点を別々に動かすので、1 点での微分係数だけでは決まりません）".into());
                    Some(t)
                }
                // 絶対値だけなら、違う値になる 2 本の経路を言う今までの答え
                Some(Err(_)) if alone && !sheet.lines.iter().any(|l| l.contains("@cases")) => None,
                Some(Err(why)) => {
                    super::remember(super::slope::names(line, sheet));
                    let kind = format!("極限は存在しません: {why}");
                    // 値のある辺との等式は偽
                    if alone {
                        return Err(kind);
                    }
                    let other = s.chars(0, s.start(l.from)) + &s.chars(s.end(l.to), s.len());
                    let other = other.trim();
                    let side = other.strip_prefix('=').or_else(|| other.strip_suffix('=')).filter(|t| !t.contains('=') && found.len() == 1);
                    if side.is_some_and(|t| with_definitions(sheet, || number(t, sheet)).is_some()) {
                        return Ok(Some(answer(Answer { kind: format!("成り立たない（偽）。左の{kind}").replace("左の", if other.starts_with('=') { "左辺の" } else { "右辺の" }), latex: String::new() })));
                    }
                    None
                }
                None => None,
            },
            None => None,
        };
        let Some(t) = value else { continue };
        out += &s.chars(from, s.start(l.from));
        out += &format!("({})", crate::exact::latex::to_engine(&t));
        from = s.end(l.to);
    }
    if from == 0 {
        return Ok(opened);
    }
    super::remember(super::slope::names(line, sheet));
    let text = out + &s.chars(from, s.len());
    Ok(Some(refuted(&text, sheet).unwrap_or(text)))
}

/// 極限を値にした等式 $3a^2=2a^2$ が、決めていない文字のどれかの値で違えば、偽の答え（合う等式は、恒等式の道が答える）
fn refuted(text: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let free: Vec<String> = Scan::new(text)?.names().into_iter().filter(|n| !sheet.params.contains_key(n) && !super::taken(sheet, n)).collect();
    // 片側だけに出る文字は、値を聞いている等式かもしれない
    let both = |v: &String| crate::generic::uses(l, v) && crate::generic::uses(r, v);
    if free.is_empty() || !free.iter().all(both) {
        return None;
    }
    let read = |t: &str| super::kept::settled(&crate::parser::parse_with(t, &crate::expand::names()).ok()?, &free, sheet);
    let (a, b) = with_definitions(sheet, || Some((read(l)?, read(r)?)))?;
    let mut example = Vec::new();
    if crate::textbook::hypercomplex::same(&a, &b, &free, &mut example) != Some(false) {
        return None;
    }
    let at: Vec<String> = example.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect();
    let shown = |t: &Term| super::show::term_text(t).unwrap_or_else(|| "右下の式".into());
    let at = if at.is_empty() { String::new() } else { format!("反例: {}", at.join("、")) };
    Some(answer(Answer { kind: format!("成り立たない（偽）。{at}（左辺を計算すると {}、右辺は {}）", shown(&a), shown(&b)), latex: String::new() }))
}

/// 決めていない文字のすぐ後に括弧がある（$f$ の行が無い $f(u)$。積 $f\cdot u$ と読むと、違う極限になる）
pub(super) fn called(text: &str, sheet: &Sheet) -> bool {
    let Some(s) = Scan::new(text) else { return true };
    (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if s.tok(k + 1) == Some(&Tok::LParen) && !sheet.params.contains_key(v) && !super::taken(sheet, v)))
}

/// なめらかな式の値。文字は、決めていないものを残したまま
fn smooth(l: &Limit, sheet: &Sheet) -> Option<Term> {
    let [u, v] = &l.letters;
    let known = |n: &String| sheet.params.contains_key(n) || super::taken(sheet, n);
    let free: Vec<String> = Scan::new(&format!("{} {}", l.body, l.at))?.names().into_iter().filter(|n| n != u && n != v && !known(n)).collect();
    if called(&l.body, sheet) {
        return None;
    }
    with_definitions(sheet, || {
        let read = |text: &str, more: &[&String]| {
            let mut all = free.clone();
            all.extend(more.iter().map(|m| (*m).clone()));
            let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
            super::kept::settled(&e, &all, sheet)
        };
        let (body, at) = (read(&l.body, &[u, v])?, read(&l.at, &[])?);
        diagonal(&body, &[u, v], &[at.clone(), at])
    })
}
