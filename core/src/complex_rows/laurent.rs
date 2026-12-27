//! $f(z)=\sum_{n=-\infty}^\infty c_n(z-a)^n$ の行で決まる係数。
//!
//! 行を、数列の定義 $c_n=\operatorname{Res}_{z=a}\frac{f(z)}{(z-a)^{n+1}}$ に直す。だから $c_{-1}$・$\sum c_n$・$c_n$ の図・
//! $c_{-1}=\frac1{2\pi i}\oint f\,dz$ は、今までの道がそのまま答える。
//!
//! - 左辺は、別の行で決めた $f(z)$ か、$z$ の式そのもの。和は 2 つ以上でもよい（$\sum_{n\ge0}a_n(z-a)^n+\sum_{n\ge1}\frac{b_n}{(z-a)^n}$）
//! - 円環 $r<\lvert z-a\rvert<R$ の行（か、行の後ろの条件）があれば、その円環の中の円の上の積分。中に特異点のある円環では、展開が無いと言う
//! - 番号の範囲が足りない（極があるのに $n\ge0$ だけ）・同じ指数が 2 回出る行は、係数が決まらないと言う

use super::*;
use crate::exact::circle::{self, Shape};
use crate::exact::series::{leading, Map};
use crate::exact::term::{add, mul, pow, sub};
use crate::exact::{num, residue, Budget};
use crate::parser::{BinOp, Expr};

/// 1 つの和 $\sum_nc_n\,w(n)\,(z-a)^{mn+j}$（$m=\pm1$）
struct Part {
    letter: String,
    index: String,
    weight: Term,
    step: i64,
    shift: i64,
    from: Option<i64>,
    to: Option<i64>,
}

impl Part {
    /// 番号 `n` の指数
    fn power(&self, n: i64) -> i64 {
        self.step * n + self.shift
    }

    /// 指数の範囲
    fn range(&self) -> (i64, i64) {
        let end = |n: Option<i64>, out: i64| n.map_or(out, |n| self.power(n));
        if self.step > 0 { (end(self.from, i64::MIN), end(self.to, i64::MAX)) } else { (end(self.to, i64::MIN), end(self.from, i64::MAX)) }
    }
}

/// 読んだ展開の行
struct Expansion {
    /// 展開する式の文と、その文字
    body: String,
    var: String,
    /// 見せる名前（$f(z)$ か、式）
    shown: String,
    center: Term,
    parts: Vec<Part>,
    ring: Option<Ring>,
    /// 使った名前
    used: Vec<String>,
}

/// 円環 $r<\lvert z-a\rvert<R$（端の式。None なら 0・∞）
struct Ring {
    inner: Option<Term>,
    outer: Option<Term>,
    text: String,
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let ours = |l: &str| l.contains("@sum") && l.contains("_(");
    if !page.lines.iter().any(|l| ours(l)) {
        return Ok(edit);
    }
    for (k, l) in page.lines.iter().enumerate().filter(|(_, l)| ours(l)) {
        let row = rows.iter().position(|r| r.trim() == l);
        // 使う行が無ければ、計算しない
        let Some(e) = expansion(l, page) else { continue };
        let asked = |r: &String| e.parts.iter().any(|p| names(r).iter().any(|n| *n == p.letter || n.strip_prefix(p.letter.as_str()).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))));
        if row.is_none() && !rows.iter().any(asked) {
            continue;
        }
        let defs = match page.with("0", |_| definitions(&e, page.params)) {
            Ok(d) => d,
            Err(w) => return Err(w),
        };
        edit.lines.push((k, String::new()));
        edit.more.extend(defs.iter().cloned());
        if let Some(r) = row {
            let (kind, latex) = page.with("0", |_| Ok(list(&e, page.params)))?;
            edit.rows.push((r, said(kind, latex), Told { names: e.used.clone(), ..Told::default() }));
        }
        let used_name = !e.used.is_empty();
        for (r, t) in rows.iter().enumerate().filter(|(r, t)| Some(*r) != row && asked(t)) {
            let place = e.ring.as_ref().map_or_else(|| format!("{} = {} のまわり", e.var, words(&e.center)), |g| g.text.clone());
            let cs: Vec<String> = e.parts.iter().map(|p| format!("{}_{}", p.letter, p.index)).collect();
            let mut told = Told { names: e.used.clone(), ..Told::default() };
            told.note(format!("{} は、{}の {place}での展開の係数です", cs.join("・"), if used_name { format!("{} ", e.shown) } else { e.shown.clone() }));
            if e.parts.iter().any(|p| tight(t) == format!("{}_({})", crate::views::written(&p.letter), p.index)) && e.parts.iter().all(|p| !page.taken(&p.index)) {
                let (kind, latex) = page.with("0", |_| Ok(list(&e, page.params)))?;
                edit.rows.push((r, said(kind, latex), told));
                continue;
            }
            // 等式 c_{-1}=…・…=c_{-1} の係数だけの辺は、係数の値の式に（文字 1 つの数列の項だけの辺は、番号の決め直しと読まれる）
            let whole = |side: &str| -> Option<String> {
                let s = Scan::new(side)?;
                let (Tok::Var(v), Tok::Sub, Tok::LParen) = (s.tok(0)?, s.tok(1)?, s.tok(2)?) else { return None };
                let p = e.parts.iter().find(|p| p.letter == *v)?;
                let end = s.close(2).filter(|e| e + 1 == s.len_tokens())?;
                let n: i64 = s.chars(s.end(2), s.start(end)).replace(' ', "").parse().ok()?;
                let d = defs.iter().find(|d| d.starts_with(&format!("{}_(", crate::views::written(&p.letter))))?.split_once('=')?.1.to_string();
                Some(replaced(&d, &p.index, n))
            };
            let t = match sides(t.trim()) {
                Some((a, b)) if whole(a).is_some() || whole(b).is_some() => format!("{}={}", whole(a).unwrap_or(a.into()), whole(b).unwrap_or(b.into())),
                _ => t.trim().to_string(),
            };
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}

/// `@sumset(n; ⊤)` は、全部の整数の上の和
fn whole(text: &str) -> String {
    let mut out = text.to_string();
    while let Some(at) = out.find("@sumset(") {
        let rest = &out[at + "@sumset(".len()..];
        let Some((n, more)) = rest.split_once(';') else { break };
        let Some(after) = more.trim_start().strip_prefix("⊤)").or_else(|| more.trim_start().strip_prefix(&format!("{}∈ℤ)", n.trim()))) else { break };
        out = format!("{}@sum({},-∞,∞){after}", &out[..at], n.trim());
    }
    out
}

/// 和を項に分ける
fn summands(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            summands(a, out);
            summands(b, out);
        }
        e => out.push(e.clone()),
    }
}

/// 積の因子（割る側なら true）
fn factors(e: &Expr, below: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, below, out);
            factors(b, below, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, below, out);
            factors(b, !below, out);
        }
        e => out.push((e.clone(), below)),
    }
}

/// 端の整数
fn end(e: &Expr) -> Option<Option<i64>> {
    if e.infinity_sign().is_some() {
        return Some(None);
    }
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => Some(Some(*v as i64)),
        Expr::Neg(a) => end(a)?.map(|v| Some(-v)),
        _ => None,
    }
}

fn expansion(line: &str, page: &Page) -> Option<Expansion> {
    // 後ろの条件 f(z)=Σ…, 1<|z|<2 は、範囲つきの値 @cases(…,…) か、カンマの後ろ
    let (line, mut ring_text) = match crate::views::set_of_sets::split(line, |c| c == ',')[..] {
        [a, b] => (a.to_string(), Some(b.to_string())),
        [a] => (a.to_string(), None),
        _ => return None,
    };
    let (a, b) = sides(&line)?;
    let (left, right) = if b.contains("@sum") && b.contains("_(") { (a, b) } else { (b, a) };
    let mut right = right.trim().to_string();
    if let Some(inner) = right.strip_prefix("@cases(").and_then(|r| r.strip_suffix(')')) {
        let [v, c] = crate::views::set_of_sets::split(inner, |c| c == ',')[..] else { return None };
        ring_text = Some(c.to_string());
        right = v.to_string();
    }
    if left.contains("@sum") {
        return None;
    }
    // 左辺: 別の行で決めた f(z) か、式
    let mut used = Vec::new();
    let head = crate::parser::definition_head(&format!("{left}=0"));
    let (body, var, shown) = match head.filter(|h| h.1.len() == 1) {
        Some((f, args)) => {
            let (own, _) = page.lines.iter().filter(|l| !l.starts_with(&line)).find_map(|l| {
                let (h, r) = l.split_once('=')?;
                let (n, args) = crate::parser::definition_head(&format!("{h}=0"))?;
                (n == f && args.len() == 1 && !(r.contains("@sum") && r.contains("_("))).then_some((args, r))
            })?;
            let _ = own;
            used.push(f.clone());
            (left.trim().to_string(), args[0].clone(), format!("{}({})", crate::expand::screen_name(&f), args[0]))
        }
        None => {
            let free: Vec<String> = names(left).into_iter().filter(|n| page.free(n)).collect();
            let [v] = free.as_slice() else { return None };
            (left.trim().to_string(), v.clone(), "左辺の式".to_string())
        }
    };
    let names_of = Vec::new();
    let right = crate::parser::parse_with(&whole(&right), &names_of).ok()?;
    let mut list = Vec::new();
    summands(&right, &mut list);
    let (mut parts, mut center): (Vec<Part>, Option<Term>) = (Vec::new(), None);
    for s in &list {
        let Expr::Binder { op, var: n, args, body } = s else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        if op != "sum" {
            return None;
        }
        let mut all = Vec::new();
        factors(body, false, &mut all);
        let at = all.iter().position(|(f, below)| !below && matches!(f, Expr::Index { name, index } if **index == Expr::Var(n.clone()) && !page.taken(name)))?;
        let Expr::Index { name, .. } = &all[at].0 else { return None };
        let letter = name.clone();
        let mut rest = Expr::Num(1.0);
        for (k, (f, below)) in all.iter().enumerate().filter(|(k, _)| *k != at) {
            let _ = k;
            rest = Expr::Bin(if *below { BinOp::Div } else { BinOp::Mul }, Box::new(rest), Box::new(f.clone()));
        }
        let t = term_of(&rest, &[(n, sym(n), Props::INTEGER), (&var, sym(&var), Props::NONE)], page.params).ok()?;
        let s = circle::split(&t, n, &var)?;
        let Shape::Steps { m, j } = s.shape else { return None };
        if m.abs() != 1 || center.as_ref().is_some_and(|c| !sub(c.clone(), s.center.clone()).is_zero()) || parts.iter().any(|p| p.letter == letter) {
            return None;
        }
        center = Some(s.center);
        parts.push(Part { letter, index: n.clone(), weight: s.coefficient, step: m, shift: j, from: end(lo)?, to: end(hi)? });
    }
    let center = center?;
    let ring = match &ring_text {
        Some(t) => Some(ring(t, &var, &center, page)?),
        None => page.lines.iter().find_map(|l| ring(l, &var, &center, page)),
    };
    Some(Expansion { body, var, shown, center, parts, ring, used })
}

/// 円環の条件 $r<\lvert z-a\rvert<R$・$\lvert z-a\rvert>r$・$0<\lvert z-a\rvert$ の行
fn ring(line: &str, var: &str, center: &Term, page: &Page) -> Option<Ring> {
    if !line.contains("abs(") || !line.contains(['<', '>']) || line.contains(['∈', '∣', '⦃', '⇒']) || line.contains("@") {
        return None;
    }
    let chains = crate::parser::parse_system_with(line, &[]).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let at = chain.exprs.iter().position(|e| matches!(e, Expr::Call(crate::functions::Func::Abs, _)))?;
    let Expr::Call(_, inner) = &chain.exprs[at] else { return None };
    let z = term_of(inner.first()?, &[(var, sym(var), Props::NONE)], page.params).ok()?;
    let d = sub(z, sub(sym(var), center.clone()));
    if !d.is_zero() {
        return None;
    }
    let (mut inside, mut outside) = (None, None);
    for (k, rel) in chain.rels.iter().enumerate() {
        let (other, below) = match (k + 1 == at, k == at) {
            (true, _) => (&chain.exprs[k], matches!(rel, crate::parser::Rel::Lt | crate::parser::Rel::Le)),
            (_, true) => (&chain.exprs[k + 1], matches!(rel, crate::parser::Rel::Gt | crate::parser::Rel::Ge)),
            _ => return None,
        };
        if *rel == crate::parser::Rel::Eq {
            return None;
        }
        if other.infinity_sign().is_some() {
            continue;
        }
        let t = term_of(other, &[], page.params).ok().filter(|t| number(t).is_some_and(|v| v.im == 0.0 && v.re >= 0.0))?;
        *(if below { &mut inside } else { &mut outside }) = Some(t);
    }
    let inner = inside.filter(|t| !t.is_zero());
    let shift = if center.is_zero() { var.to_string() } else { words(&sub(sym(var), center.clone())) };
    let text = match (&inner, &outside) {
        (Some(a), Some(b)) => format!("{} < |{shift}| < {}", words(a), words(b)),
        (None, Some(b)) => format!("0 < |{shift}| < {}", words(b)),
        (Some(a), None) => format!("|{shift}| > {}", words(a)),
        (None, None) => format!("|{shift}| > 0"),
    };
    Some(Ring { inner, outer: outside, text: format!("{text} ") })
}

/// 展開する式の値の式（[`Page::with`] の中で）
fn body(e: &Expansion, params: &Params) -> Result<Term, String> {
    settled(&e.body, &[(&e.var, sym(&e.var), Props::NONE)], params)
}

/// 円環の中の円の半径
fn middle(r: &Ring) -> Term {
    match (&r.inner, &r.outer) {
        (a, Some(b)) => mul(vec![Term::rat(1, 2), add(vec![a.clone().unwrap_or_else(Term::zero), b.clone()])]),
        (Some(a), None) => add(vec![a.clone(), Term::one()]),
        (None, None) => Term::one(),
    }
}

/// 係数の数列の定義の行。係数が決まらなければ、わけ
fn definitions(e: &Expansion, params: &Params) -> Result<Vec<String>, String> {
    let f = body(e, params)?;
    let z = &e.var;
    // 円環の中に特異点があれば、1 つの展開では書けない
    if let Some(r) = &e.ring {
        let far = r.outer.clone();
        let reach = far.clone().unwrap_or_else(|| add(vec![r.inner.clone().unwrap_or_else(Term::one), Term::one()]));
        if let Some(list) = residue::singular_points(&f, z, &e.center, &reach) {
            for p in list {
                let Some(d) = number(&sub(p.clone(), e.center.clone())).map(|d| d.norm()) else { continue };
                let low = r.inner.as_ref().and_then(number).map_or(0.0, |v| v.re);
                let high = far.as_ref().and_then(number).map_or(f64::INFINITY, |v| v.re);
                if d > low * (1.0 + 1e-12) + 1e-12 && d < high * (1.0 - 1e-12) {
                    return Err(format!("{}に {} の特異点 {z} = {} があるので、1 つの展開では書けません。円環を分けてください", r.text, e.shown, words(&p)));
                }
            }
        }
        if far.is_none() && residue::singular_points(&f, z, &e.center, &Term::int(1000)).is_none_or(|l| {
            let low = r.inner.as_ref().and_then(number).map_or(0.0, |v| v.re);
            l.iter().any(|p| number(&sub(p.clone(), e.center.clone())).is_none_or(|d| d.norm() > low * (1.0 + 1e-12) + 1e-12))
        }) {
            return Err(format!("{}で {} に特異点が無いことを確かめられません", r.text, e.shown));
        }
    }
    // どの指数も、ちょうど 1 つの和が受け持つか
    let mut ranges: Vec<(i64, i64)> = e.parts.iter().map(Part::range).collect();
    ranges.sort();
    if ranges.windows(2).any(|w| w[1].0 <= w[0].1) {
        return Err(format!("同じ指数の項が 2 つの和にあるので、係数が 1 つに決まりません"));
    }
    if ranges.windows(2).any(|w| w[0].1.saturating_add(1) != w[1].0) || ranges.last().is_some_and(|r| r.1 != i64::MAX && top(&f, e).is_none_or(|k| k > r.1)) {
        return Err("和の番号の範囲に抜けがあるので、この形の展開になるとは限りません".into());
    }
    let low = ranges[0].0;
    if low != i64::MIN {
        let first = lead(&f, e);
        match first {
            Some(k) if k < low => {
                return Err(format!("{} は {z} = {} に {} 位の極をもつので、番号が {low} 以上の指数だけの展開では書けません（n = {} から足してください）", e.shown, words(&e.center), -k, k.to_string().replace('-', "−")));
            }
            Some(_) => {}
            None => return Err(format!("{} の {z} = {} の近くの形が分からないので、和の番号の始まりが足りるかを決められません（n = −∞ から足してください）", e.shown, words(&e.center))),
        }
    }
    let at = text(&e.center);
    let round = match &e.ring {
        Some(r) => Some(middle(r)),
        None if lead(&f, e).is_none() => residue::singular_points(&f, z, &e.center, &Term::int(1000)).and_then(|l| {
            let near = l.iter().filter_map(|p| number(&sub(p.clone(), e.center.clone()))).map(|d| d.norm()).filter(|d| *d > 1e-12).fold(2.0, f64::min);
            // 半分の距離より小さい、2 の累乗分の 1
            let k = (-(near / 2.0).log2()).ceil().clamp(0.0, 60.0) as u32;
            Some(Term::rat(1, 1u64 << k))
        }),
        None => None,
    };
    Ok(e.parts.iter().map(|p| {
        let n = &p.index;
        let sign = if p.step > 0 { "" } else { "-" };
        let power = format!("({sign}{n}+({}))", p.shift);
        let f = &e.body;
        let zed = crate::views::written(z);
        let weight = crate::exact::diff::subst(&p.weight, "#k", &sym(n));
        let over = if weight == Term::one() { String::new() } else { format!("/{}", text(&weight)) };
        let value = match &round {
            None => format!("@res({zed},{at}) (({f})/(({zed}-{at})^({power}+1)))"),
            Some(r) => format!("((1)/(2 pi i)) @intset((z),abs(z-{at})={}; {{d_z}})((({})/((z-{at})^({power}+1))))", text(r), renamed(f, z)),
        };
        format!("{}_({n})=({value}){over}", crate::views::written(&p.letter))
    }).collect())
}

/// 番号の文字 `n` を数 `k` に
fn replaced(t: &str, n: &str, k: i64) -> String {
    let Some(s) = Scan::new(t) else { return t.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for j in s.uses(n) {
        out.push_str(&s.chars(from, s.start(j)));
        out.push_str(&format!("({k})"));
        from = s.end(j);
    }
    out + &s.chars(from, s.len())
}

/// 式の文字 `z` を、複素積分の文字 z に
fn renamed(f: &str, z: &str) -> String {
    if z == "z" {
        return f.to_string();
    }
    let Some(s) = Scan::new(f) else { return f.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(z) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push('z');
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 展開の始めの指数（$z=a$ の極の位数の −1 倍。真性特異点・枝のある点なら None）
fn lead(f: &Term, e: &Expansion) -> Option<i64> {
    let (q, _) = leading(f, &e.var, &Map::Finite(e.center.clone(), 1)).ok()?;
    i64::try_from(num::as_int(&q)?).ok()
}

/// 外の端の無い円環 $\lvert z-a\rvert>r$ での、いちばん高い指数（$z=a+1/w$ と置いた $w=0$ での位数の −1 倍）
fn top(f: &Term, e: &Expansion) -> Option<i64> {
    e.ring.as_ref().filter(|r| r.outer.is_none())?;
    let g = crate::exact::diff::subst(f, &e.var, &add(vec![e.center.clone(), pow(sym("#w"), Term::int(-1))]));
    let (q, _) = leading(&g, "#w", &Map::Finite(Term::zero(), 1)).ok()?;
    Some(-i64::try_from(num::as_int(&q)?).ok()?)
}

/// 係数を始めから書き並べた答え
fn list(e: &Expansion, params: &Params) -> (String, String) {
    let place = e.ring.as_ref().map_or_else(|| format!("{} = {} のまわり", e.var, words(&e.center)), |g| g.text.clone());
    let names: Vec<String> = e.parts.iter().map(|p| format!("{}_{}", p.letter, p.index)).collect();
    let head = format!("{} の {place}での展開の係数 {} を決めました", e.shown, names.join("・"));
    let Ok(f) = body(e, params) else { return (head, String::new()) };
    let first = if e.ring.is_some() { None } else { lead(&f, e) };
    let from = first.unwrap_or(-3);
    let coefficient = |k: i64| -> Option<Term> {
        let g = mul(vec![f.clone(), pow(sub(sym(&e.var), e.center.clone()), Term::int(-k - 1))]);
        let v = match &e.ring {
            None => residue::residue(&g, &e.var, &e.center, &Budget::new(WORK)).ok()??,
            Some(r) => mul(vec![residue::around_circle(&g, &e.var, &e.center, &middle(r)).ok()?, pow(mul(vec![Term::int(2), Term::Atom(Atom::Pi), i()]), Term::int(-1))]),
        };
        let p = e.parts.iter().find(|p| (p.range().0..=p.range().1).contains(&k))?;
        let n = p.step * (k - p.shift);
        let w = crate::exact::diff::subst(&p.weight, "#k", &Term::int(n));
        Some(neat(&mul(vec![v, pow(w, Term::int(-1))])))
    };
    let mut out = Vec::new();
    for k in from..from + 7 {
        let (Some(v), Some(p)) = (coefficient(k), e.parts.iter().find(|p| (p.range().0..=p.range().1).contains(&k))) else { continue };
        out.push((p.letter.clone(), p.step * (k - p.shift), v));
    }
    if out.is_empty() {
        return (head, String::new());
    }
    let shown: Vec<String> = out.iter().map(|(c, n, v)| format!("{c}_{{{n}}} = {}", words(v))).collect();
    let tex: Vec<String> = out.iter().map(|(c, n, v)| format!("{c}_{{{n}}}={}", latex(v))).collect();
    (format!("{head}: {}, …", shown.join("、").replace('-', "−")), tex.join(r",\ "))
}
