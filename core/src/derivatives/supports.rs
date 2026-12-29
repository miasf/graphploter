//! 支える傾きの集合を、定義の条件 $\{s\mid\forall y\ f(y)\ge f(a)+s(y-a)\}$ のまま書いた行と、値が $\infty$ の所・定義されない所のある関数の劣微分。
//!
//! 条件の両辺の差は、どれも傾き $s$ の 1 次式 $P(y)-s\,Q(y)$ になる。$Q$ が $q(y-a)$（$q$ は 0 でない数）の形なら、$P(a)=0$ のとき、この集合は
//! 関数 $P/|q|$ の $a$ での劣微分（$q<0$ なら符号を替えたもの）そのもの、$P(a)<0$ なら空。だから、記号の $\partial f(a)$ と同じ計算
//! （[`super::subgradient`]・[`super::planes`]）で決める。文字の名前・$\forall$ の数（1 つか 2 つ）・書き方の順は問わない。
//! 当てはまらない条件（ほかの文字のあるもの・$P(a)>0$ など）は、何もしないで今までの道へ渡す

use super::subgradient::{always, interval, Slopes};
use super::{limit_of, number, planes, with_definitions, Edge};
use crate::exact::diff::{diff, subst};
use crate::exact::latex::to_engine;
use crate::exact::term::{call, div, neg, pow, sub, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Expr, Formula, Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 式の一覧に足す、隠れた関数の名前
const NAME: &str = "{supported}";

fn free_of(t: &Term, letters: &[String]) -> bool {
    !letters.iter().any(|v| crate::exact::solve::contains(t, v))
}

fn zero(t: &Term) -> bool {
    vanish::vanishes(t) || vanish::simple(t, &Default::default()).is_zero()
}

/// 関数 `NAME` を足した一覧で計算する
fn with_function<T>(head: &str, t: &Term, sheet: &Sheet, f: impl FnOnce(&Sheet) -> T) -> T {
    let mut lines = sheet.lines.clone();
    lines.push(format!("{NAME}({head})={}", to_engine(t)));
    let own = Sheet::new(sheet.params, &lines, &[]);
    with_definitions(&own, || f(&own))
}

/// 集合 1 つの条件
struct Condition {
    /// 傾きの文字（1 つか 2 つ）
    slopes: Vec<String>,
    /// ∀ の文字
    over: Vec<String>,
    /// 0 以上になる式の文（左 − 右）
    gap: String,
}

/// `s(y-0)` は、画面が左からの極限 `@lim(t,y,-1) s(t)` と読んで送る。$s$ が集合の元（数）なら、積
fn products(s: &Scan, from: usize, to: usize, slopes: &[String]) -> String {
    let (mut out, mut at) = (String::new(), s.start(from));
    for k in from..to {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "lim") {
            continue;
        }
        let Some(e) = s.close(k + 1) else { continue };
        let args = s.arguments(k + 1, e);
        let (Some(Tok::Var(v)), Some(Tok::Var(n)), Some(Tok::Var(w))) = (s.tok(k + 2), s.tok(e + 1), s.tok(e + 3)) else { continue };
        if args.len() == 3 && slopes.contains(n) && v == w && s.tok(e + 2) == Some(&Tok::LParen) && s.tok(e + 4) == Some(&Tok::RParen) {
            out.push_str(&s.chars(at, s.start(k)));
            out.push_str(&format!("{n}*({})", args[1]));
            at = s.end(e + 4);
        }
    }
    out + &s.chars(at, s.end(to - 1))
}

/// 字句 `k` からの `⦃s∣@forall(y) L>=R⦄`・`⦃(a,b)∣…⦄` と、終わりの字句。2 つ目は、範囲つきの ∀ で、積を直しただけの文
fn condition(s: &Scan, k: usize) -> Option<(Result<Condition, String>, usize)> {
    if s.tok(k) != Some(&Tok::Sym('⦃')) {
        return None;
    }
    let end = s.close(k)?;
    let bar = (k + 1..end).find(|j| s.tok(*j) == Some(&Tok::Sym('∣')))?;
    let slopes: Vec<String> = match (s.tok(k + 1)?, bar - k - 1) {
        (Tok::Var(v), 1) => vec![v.clone()],
        (Tok::LParen, 5) => [k + 2, k + 4].iter().map(|j| if let Some(Tok::Var(v)) = s.tok(*j) { Some(v.clone()) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    let (mut over, mut j, mut whole) = (Vec::new(), bar + 1, true);
    // {s ∈ ℝ | …} は (s∈ℝ)∧(…) で届く
    let mut stop = end;
    if let (Some(Tok::LParen), Some(e)) = (s.tok(j), s.close(j)) {
        let real = s.chars(s.end(j), s.start(e)).split_whitespace().collect::<String>();
        if slopes.len() == 1 && real == format!("{}∈ℝ", slopes[0]) && s.chars(s.end(e), s.start(e + 2)).trim() == "∧" && s.tok(e + 2) == Some(&Tok::LParen) && s.close(e + 2) == Some(end - 1) {
            (j, stop) = (e + 3, end - 1);
        }
    }
    while matches!(s.tok(j), Some(Tok::Op(o)) if o == "forall") {
        let e = s.close(j + 1)?;
        let Tok::Var(v) = s.tok(j + 2)? else { return None };
        let args = s.arguments(j + 1, e);
        whole &= args.len() == 1 && (e == j + 3 || s.chars(s.end(j + 2), s.start(e)).trim() == "∈ℝ");
        over.push(v.clone());
        j = e + 1;
    }
    if over.is_empty() {
        return None;
    }
    let body = products(s, j, stop, &slopes);
    if !whole {
        let own = s.chars(s.start(j), s.end(stop - 1));
        return (body != own).then(|| (Err(format!("{}{body}{}", s.chars(s.start(k), s.start(j)), s.chars(s.start(stop), s.end(end)))), end));
    }
    // 外側の括弧を外して、不等式 1 つに
    let mut b = Scan::new(&body)?;
    while b.tok(0) == Some(&Tok::LParen) && b.close(0) == Some(b.len_tokens() - 1) {
        b = Scan::new(&b.chars(b.end(0), b.start(b.len_tokens() - 1)))?;
    }
    let at = b.find_outside(|t| matches!(t, Tok::Rel(_)))?;
    let (l, r) = (b.chars(0, b.start(at)), b.from(at + 1));
    let plain = |t: &str| !t.contains(|c| "⇔⇒∧∨¬∈∉⦃∣≠<>≤≥=;".contains(c)) && Scan::new(t).is_some_and(|s| !s.outside(|t| *t == Tok::Comma));
    if !plain(&l) || !plain(&r) || over.len() > 2 || slopes.iter().any(|v| over.contains(v)) {
        return None;
    }
    let gap = match b.tok(at)? {
        Tok::Rel(Rel::Ge) => format!("({l})-({r})"),
        Tok::Rel(Rel::Le) => format!("({r})-({l})"),
        _ => return None,
    };
    Some((Ok(Condition { slopes, over, gap }), end))
}

/// 傾き `s` の係数 $-Q(y)$ の、動く文字・$q$・$a$
fn lever(gap: &Term, s: &str, c: &Condition) -> Option<(String, Term, Term)> {
    let q = neg(diff(gap, s).ok()?);
    if !free_of(&q, &c.slopes) {
        return None;
    }
    let moving: Vec<&String> = c.over.iter().filter(|v| crate::exact::solve::contains(&q, v)).collect();
    let [v] = moving[..] else { return None };
    let k = vanish::simple(&diff(&q, v).ok()?, &Default::default());
    if !super::real(&k) || zero(&k) {
        return None;
    }
    let a = vanish::simple(&neg(div(subst(&q, v, &Term::zero()), k.clone())), &Default::default());
    super::real(&a).then(|| (v.clone(), k, a))
}

/// 条件の集合の文と、注に書く形
fn solved(c: &Condition, sheet: &Sheet, line: &str) -> Option<(String, String)> {
    let free: Vec<String> = c.slopes.iter().chain(&c.over).cloned().collect();
    let mut params = sheet.params.clone();
    params.retain(|n, _| !free.contains(n));
    let gap = with_definitions(sheet, || vanish::term_with(&c.gap, &params, &free).ok())?.0;
    let gap = vanish::at_sliders(&gap, &params)?;
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(&gap, &mut names);
    if names.iter().any(|n| !free.contains(n)) {
        return None;
    }
    let bottom = c.slopes.iter().fold(gap.clone(), |t, s| subst(&t, s, &Term::zero()));
    let levers = c.slopes.iter().map(|s| lever(&gap, s, c)).collect::<Option<Vec<_>>>()?;
    let at_point = levers.iter().fold(bottom.clone(), |t, (v, _, a)| subst(&t, v, a));
    if at_point.has_division_by_zero() || !super::real(&at_point) {
        return None;
    }
    let height = if zero(&at_point) { 0 } else { crate::exact::values::real_sign(&at_point)? };
    match (levers.as_slice(), height) {
        (_, h) if h > 0 => None,
        // 差が 0 になる点で、もう成り立たない
        (_, h) if h < 0 => Some(("∅".into(), "∅（空）".into())),
        ([(v, k, a)], _) => {
            // P/|k| の、a での劣微分。k < 0 なら、−s がその元
            let turned = crate::exact::values::real_sign(k)? < 0;
            let size = if turned { neg(k.clone()) } else { k.clone() };
            let f = subst(&vanish::simple(&div(bottom, size), &Default::default()), v, &Term::Sym("x".into()));
            let set = with_function("x", &f, sheet, |own| super::subgradient::slopes(NAME, &to_engine(a), own)).ok()?;
            let set = if turned { set.reversed() } else { set };
            let letter = if crate::generic::uses(line, "x") { super::letter(sheet, &[line]) } else { "x".into() };
            Some((super::subgradient::text(&set, &letter), super::subgradient::shown(&set)))
        }
        ([(v, k, a), (w, m, b)], _) if v != w && k.is_one() && m.is_one() => {
            let f = subst(&subst(&bottom, v, &Term::Sym("#x".into())), w, &Term::Sym("#y".into()));
            let f = subst(&subst(&f, "#x", &Term::Sym("x".into())), "#y", &Term::Sym("y".into()));
            let set = with_function("x,y", &f, sheet, |own| planes::slopes(NAME, [a.clone(), b.clone()], own)).ok()?;
            Some((planes::text(&set), planes::shown(&set)))
        }
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("∣@forall(") && !line.contains("∈ℝ)∧(@forall(") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        let Some((c, end)) = condition(&s, k) else { continue };
        let text = match c {
            Err(t) => t,
            Ok(c) => {
                let Some((t, shown)) = solved(&c, sheet, line) else { continue };
                notes.push(format!("∀ の条件で書いた傾きの集合は {shown}（支持する傾きすべて、つまり劣微分）"));
                t
            }
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(end);
    }
    if from == 0 {
        return Ok(None);
    }
    super::remember(super::slope::names(line, sheet));
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

/// 数直線の範囲。端と、その端が入るか（無ければ ±∞）
#[derive(Clone, Default)]
struct Domain {
    lo: Option<(Term, bool)>,
    hi: Option<(Term, bool)>,
}

impl Domain {
    /// $kx+c\ (\ge,>)\ 0$ を足す
    fn cut(&mut self, u: &Term, closed: bool) -> Option<()> {
        let k = diff(u, "x").ok()?;
        if !super::real(&k) || zero(&k) {
            return None;
        }
        let a = vanish::simple(&neg(div(subst(u, "x", &Term::zero()), k.clone())), &Default::default());
        let up = super::real(&a).then(|| crate::exact::values::real_sign(&k))?? > 0;
        let side = if up { &mut self.lo } else { &mut self.hi };
        let tighter = match side {
            None => true,
            Some((b, c)) => {
                let d = if up { sub(a.clone(), b.clone()) } else { sub(b.clone(), a.clone()) };
                if zero(&d) { *c && !closed } else { crate::exact::values::real_sign(&d)? > 0 }
            }
        };
        if tighter {
            *side = Some((a, closed));
        }
        Some(())
    }

    /// 点が範囲のどこにあるか: 外（−1）・端（0）・中（1）
    fn place(&self, a: &Term) -> Option<i32> {
        let mut out = 1;
        for (end, up) in [(&self.lo, true), (&self.hi, false)] {
            let Some((b, closed)) = end else { continue };
            let d = if up { sub(a.clone(), b.clone()) } else { sub(b.clone(), a.clone()) };
            let s = if zero(&d) { 0 } else { crate::exact::values::real_sign(&d)? };
            out = out.min(if s == 0 && !closed { -1 } else { s });
        }
        Some(out)
    }

    fn text(&self) -> String {
        let one = |e: &Option<(Term, bool)>, op: &str| e.as_ref().map(|(t, c)| format!("x{op}{}{}", if *c { "=" } else { "" }, to_engine(t)));
        [one(&self.lo, ">"), one(&self.hi, "<")].into_iter().flatten().collect::<Vec<_>>().join("∧")
    }
}

/// 式がなめらかな範囲（$\ln u$ の $u>0$ など。$u$ は 1 次式）を足しながら、その範囲でなめらかか
fn smooth(t: &Term, d: &mut Domain) -> Option<()> {
    if super::distribution::entire(t) {
        return Some(());
    }
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().try_for_each(|t| smooth(t, d)),
        Term::Fn(Func::Ln, v) => d.cut(&v[0], false),
        Term::Pow(b, e) if e.is_number() => {
            if let Some(k) = e.as_rat().and_then(crate::exact::num::as_int) {
                // 1/x は、0 の両側で値がある
                return if k >= crate::exact::num::Int::ZERO { smooth(b, d) } else { None };
            }
            // 偶数の根だけ、中身が負の所で値が無い（√u の端は、傾きが無限大かもしれないので除く）
            let even = e.as_rat().is_some_and(|e| crate::exact::num::as_int(&(e.clone() * crate::exact::num::Rat::from(crate::exact::num::Int::from(2)))).is_some());
            if even { d.cut(b, false) } else { None }
        }
        Term::Fn(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, v) => v.iter().try_for_each(|t| smooth(t, d)),
        _ => None,
    }
}

/// 不等式だけの条件を、範囲に
fn bounds(f: &Formula, d: &mut Domain, sheet: &Sheet) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|f| bounds(f, d, sheet)),
        Formula::Chain(c) => c.exprs.windows(2).zip(&c.rels).try_for_each(|(w, r)| {
            let side = |e: &Expr| vanish::at_sliders(&vanish::expr_with(e, sheet.params, &[]).ok()?.0, sheet.params);
            let gap = sub(side(&w[1])?, side(&w[0])?);
            match r {
                Rel::Le => d.cut(&gap, true),
                Rel::Lt => d.cut(&gap, false),
                Rel::Ge => d.cut(&neg(gap), true),
                Rel::Gt => d.cut(&neg(gap), false),
                Rel::Eq => None,
            }
        }),
        _ => None,
    }
}

/// 有限の値を取る所が 1 つの範囲で、その外の値が $+\infty$ の場合分け $f=\begin{cases}g&a\le x\le b\\\infty\end{cases}$ の、$g$ と範囲
fn extended(f: &str, sheet: &Sheet) -> Option<(Term, Domain)> {
    let name = crate::views::unwritten(f);
    let (letters, body) = super::function(sheet, &name)?;
    let [x] = letters.as_slice() else { return None };
    let e = crate::parser::parse_with(&body, &crate::expand::names()).ok()?;
    let e = e.substitute(&|v| (v == x).then(|| Expr::Var("x".into())));
    let Expr::Op { op, args } = &e else { return None };
    if op != "cases" {
        return None;
    }
    let mut found = None;
    for (k, case) in args.iter().enumerate() {
        let Expr::Op { args: own, .. } = case else { return None };
        if own[0].infinity_sign() == Some(1) {
            // ∞ の枝は、最後の「それ以外」だけ
            let rest = own.len() == 1 || matches!(&own[1], Expr::Cond(c) if **c == Formula::True);
            if k + 1 != args.len() || !rest {
                return None;
            }
            continue;
        }
        let mut d = Domain::default();
        if found.is_some() || own.len() < 2 {
            return None;
        }
        for c in &own[1..] {
            match c {
                Expr::Cond(c) => bounds(c, &mut d, sheet)?,
                Expr::Op { op, args } => {
                    let rels = op.strip_prefix("rel:")?;
                    for (w, r) in args.windows(2).zip(rels.chars()) {
                        let side = |e: &Expr| vanish::at_sliders(&vanish::expr_with(e, sheet.params, &[]).ok()?.0, sheet.params);
                        let gap = sub(side(&w[1])?, side(&w[0])?);
                        match r {
                            '≤' => d.cut(&gap, true)?,
                            '<' => d.cut(&gap, false)?,
                            '≥' => d.cut(&neg(gap), true)?,
                            '>' => d.cut(&neg(gap), false)?,
                            _ => return None,
                        }
                    }
                }
                _ => return None,
            }
        }
        let t = vanish::at_sliders(&vanish::expr_with(&own[0], sheet.params, &[]).ok()?.0, sheet.params)?;
        found = Some((t, d));
    }
    found.filter(|_| args.len() > 1)
}

/// 範囲のある凸関数・値が ∞ の所のある関数の劣微分（[`super::subgradient`] の、すべての点で値のある関数の計算が決めなかったとき）
pub(super) fn inside(f: &str, a: &str, sheet: &Sheet) -> Option<Slopes> {
    let at = number(a, sheet)?;
    let (t, d, whole) = match extended(f, sheet) {
        Some((t, d)) => (t, d, false),
        None => {
            let t = vanish::term(&format!("{f}(x)"), sheet.params).ok()?.0;
            (vanish::at_sliders(&t, sheet.params)?, Domain::default(), true)
        }
    };
    let mut d = d;
    if whole {
        smooth(&t, &mut d)?;
        if d.lo.is_none() && d.hi.is_none() {
            return None;
        }
    } else {
        let mut inner = Domain::default();
        smooth(&t, &mut inner)?;
        // 範囲の中で、式がなめらか
        if inner.lo.is_some() || inner.hi.is_some() {
            return None;
        }
    }
    let place = d.place(&at)?;
    if place < 0 {
        // f(a) = ∞ の点では、支える傾きは無い（値の無い点は決めない）
        return (!whole).then_some(Slopes::Empty);
    }
    // 範囲の中で凸か
    let second = diff(&diff(&t, "x").ok()?, "x").ok()?;
    let convex = zero(&second) || with_definitions(sheet, || always(&format!("@forall(x) ({}⇒{}>=0)", d.text(), to_engine(&vanish::simple(&second, &Default::default()))), sheet)) == Some(true);
    if !convex {
        return None;
    }
    let slope = vanish::simple(&subst(&diff(&t, "x").ok()?, "x", &at), &Default::default());
    if slope.has_division_by_zero() || !super::real(&slope) {
        return None;
    }
    let edge = |e: &Option<(Term, bool)>| e.as_ref().is_some_and(|(b, _)| zero(&sub(b.clone(), at.clone())));
    // 端では、外側の向きに制限が無い
    Some(Slopes::Between((!edge(&d.lo)).then(|| slope.clone()), (!edge(&d.hi)).then(|| slope)))
}

/// 床関数・天井関数のある関数の、点のすぐ左（右）での式の極限で決まる端。左の商が $+\infty$・右の商が $-\infty$ なら、支える傾きは無い
pub(super) fn steps(f: &str, a: &str, sheet: &Sheet) -> bool {
    let Some(at) = number(a, sheet) else { return false };
    let Ok((t, _)) = vanish::term(&format!("{f}(x)"), sheet.params) else { return false };
    let Some(t) = vanish::at_sliders(&t, sheet.params) else { return false };
    [-1, 1].iter().any(|side| {
        let mut any = false;
        let Some(near) = beside(&t, &at, *side, &mut any).filter(|_| any) else { return false };
        let quotient = format!("(({})-({f}({a})))/(x-({a}))", to_engine(&near));
        matches!((side, limit_of(&quotient, a, *side, sheet)), (-1, Edge::Up) | (1, Edge::Down))
    })
}

/// 点のすぐ左（右）での、床関数・天井関数の値を入れた式
fn beside(t: &Term, at: &Term, side: i32, any: &mut bool) -> Option<Term> {
    let mut all = |v: &[Term]| v.iter().map(|t| beside(t, at, side, any)).collect::<Option<Vec<_>>>();
    Some(match t {
        Term::Fn(f @ (Func::Floor | Func::Ceil), v) => {
            let (u, k) = (subst(&v[0], "x", at), diff(&v[0], "x").ok()?);
            if !super::real(&u) || !super::real(&k) || zero(&k) {
                return None;
            }
            *any = true;
            let here = call(*f, vec![u.clone()]);
            let whole = zero(&sub(here.clone(), u));
            // 中身が減る向きなら、床は 1 下がる
            let down = (crate::exact::values::real_sign(&k)? > 0) == (side < 0);
            match (f, whole, down) {
                (Func::Floor, true, true) => sub(here, Term::one()),
                (Func::Ceil, true, false) => crate::exact::term::add(vec![here, Term::one()]),
                _ => here,
            }
        }
        Term::Add(v) => crate::exact::term::add(all(v)?),
        Term::Mul(v) => crate::exact::term::mul(all(v)?),
        Term::Pow(b, e) => pow(beside(b, at, side, any)?, beside(e, at, side, any)?),
        Term::Fn(f, v) => call(*f, all(v)?),
        t => t.clone(),
    })
}

/// 3 変数からの、1 つずつの変数の関数の和 $f(x)=\sum_if_i(x_i)$ の劣微分: $\prod_i\partial f_i(a_i)$ の文と、注に書く形
pub(super) fn separable(f: &str, letters: &[String], at: &[String], sheet: &Sheet) -> Result<(String, String), String> {
    let name = crate::expand::screen_name(f.trim_matches(['{', '}']));
    let wrong = || format!("{} 変数の関数の劣微分は、1 つずつの変数の関数の和（|x| + |y| + |z| など）で計算できます（{name} は、変数ごとの和に分かれません）", letters.len());
    let call: Vec<String> = letters.iter().map(|l| crate::views::written(l)).collect();
    let (t, _) = vanish::term_with(&format!("{f}({})", call.join(",")), sheet.params, letters).map_err(|_| wrong())?;
    let t = vanish::at_sliders(&t, sheet.params).ok_or_else(wrong)?;
    let items = if let Term::Add(v) = &t { v.clone() } else { vec![t] };
    let mut own: Vec<Vec<Term>> = vec![Vec::new(); letters.len()];
    for t in items {
        let used: Vec<usize> = (0..letters.len()).filter(|k| crate::exact::solve::contains(&t, &letters[*k])).collect();
        match used[..] {
            [] => {}
            [k] => own[k].push(t),
            _ => return Err(wrong()),
        }
    }
    let mut sets = Vec::new();
    for ((v, l), a) in own.into_iter().zip(letters).zip(at) {
        let g = subst(&crate::exact::term::add(v), l, &Term::Sym("x".into()));
        sets.push(with_function("x", &g, sheet, |own| super::subgradient::slopes(NAME, a, own))?);
    }
    if sets.iter().any(|s| matches!(s, Slopes::Empty)) {
        return Ok(("∅".into(), "∅（空）".into()));
    }
    // 3 変数は、図にもなる条件の形で
    let text = if sets.len() == 3 {
        let range = |(s, v): (&Slopes, &str)| match s {
            Slopes::Between(Some(l), Some(h)) if l == h => format!("{v}={}", to_engine(l)),
            Slopes::Between(Some(l), Some(h)) => format!("{}<={v}<={}", to_engine(l), to_engine(h)),
            Slopes::Between(Some(l), None) => format!("{v}>={}", to_engine(l)),
            Slopes::Between(None, Some(h)) => format!("{v}<={}", to_engine(h)),
            _ => String::new(),
        };
        let all: Vec<String> = sets.iter().zip(["x", "y", "z"]).map(range).filter(|t| !t.is_empty()).collect();
        if all.is_empty() { "ℝ^(3)".into() } else { format!("⦃(x,y,z)∣{}⦄", all.join(",")) }
    } else {
        sets.iter().map(interval).collect::<Vec<_>>().join("×")
    };
    Ok((text, sets.iter().map(super::subgradient::shown).collect::<Vec<_>>().join(" × ")))
}
