//! 動かす経路と、組を値にする書き方の、短い形を定義の式に開く。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\gamma_s(t)=(1-s)e^{it}+se^{-it}$（$s$ はスライダー）の $\gamma_s$ | 番号でなく、名前の一部（$s=0.3$ でもよい）。$\gamma_0$・$\gamma_1$ の行が無ければ、$s$ にその数を入れた経路 |
//! | $\gamma_s=(1-s)\gamma_0+s\gamma_1$・$\int_{(1-s)\gamma_0+s\gamma_1}$ | 経路を点ごとに混ぜたもの（範囲が同じで、係数の和がいつも 1 のときだけ。$\gamma_1-2\gamma_2$ は鎖のまま） |
//! | $P(t)=\operatorname{Re}(e^{it}\mathbf v),\ 0\le t\le2\pi$ | 成分ごとに同じ範囲の付いた曲線 |
//! | $\operatorname{Re}(a,b,c)$ | 組の成分ごとの実部 |
//! | $\int_{\gamma_s}\frac{dz}z=\pi i$ | 原始関数を経路に沿って続けた、終わりと始めの差（厳密値） |
//!
//! 番号によく使う文字 $n,k,m,\dots$ の $f_n$ は、今までどおり番号

use super::carried::{self, Path};
use super::time::path_of;
use super::*;
use crate::exact::{diff, integrate};
use crate::exact::term::{mul, pow, sub};
use crate::functions::Func;
use crate::views::set_of_sets::split;

/// 文の中の `名前_(中身)`: 名前・中身・字句の始まりと終わりの次（`{gamma}_0` のように 1 つの名前になったものは入らない）
fn subscripts(s: &Scan) -> Vec<(String, String, usize, usize)> {
    (0..s.len_tokens())
        .filter_map(|k| match (s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            (Some(Tok::Var(v)), Some(Tok::Sub), Some(Tok::LParen)) => {
                let e = s.close(k + 2)?;
                Some((v.clone(), s.chars(s.end(k + 2), s.start(e)).trim().to_string(), k, e + 1))
            }
            _ => None,
        })
        .collect()
}

/// 番号でなく、動く数の文字か
fn moving(index: &str, page: &Page) -> bool {
    page.params.contains_key(index) && !matches!(index, "n" | "k" | "m" | "j" | "i" | "l" | "p" | "q" | "N" | "M" | "K")
}

/// 下付きがスライダーの関数の族
struct Family {
    base: String,
    index: String,
    /// 引数と右辺（右辺の族の名前は、まだ元のまま）
    args: String,
    body: String,
}

impl Family {
    /// 替えた名前
    fn name(&self) -> String {
        format!("{{{}_{}}}", self.base, self.index)
    }
}

/// 下付きの文字が、その名前を使う行の中で束縛されているか（$\lim_{t\to0}A_t$・$\bigcup_tA_t$・$\int f_s\,ds$・$\forall s$）。
/// そのときの文字はスライダーの値ではない
fn bound(line: &str, base: &str, index: &str) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    if !subscripts(&s).iter().any(|x| x.0 == base && names(&x.1).iter().any(|n| n == index)) {
        return false;
    }
    // 束縛する命令 @lim(t,…)・@bigcup(t; …)・@forall(t∈…) の、最初の文字
    let first = line.match_indices('@').any(|(k, _)| {
        line[k + 1..].split_once('(').is_some_and(|(op, rest)| {
            !matches!(op, "norm" | "cases" | "intset") && op.chars().all(char::is_alphanumeric) && rest.trim_start().strip_prefix(index).is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
        })
    });
    first || line.contains(['∀', '∃'])
}

fn families(page: &Page, rows: &[String]) -> Vec<Family> {
    let mut out: Vec<Family> = Vec::new();
    for l in &page.lines {
        let Some((left, right)) = sides(l) else { continue };
        let Some(s) = Scan::new(left) else { continue };
        let Some((base, index, 0, next)) = subscripts(&s).into_iter().next() else { continue };
        if !moving(&index, page) || out.iter().any(|f| f.base == base) {
            continue;
        }
        let whole = next == s.len_tokens();
        let called = s.tok(next) == Some(&Tok::LParen) && s.close(next) == Some(s.len_tokens() - 1);
        // 前の段で決める式（漸化式）は、番号のまま
        let recursive = Scan::new(right).is_none_or(|r| subscripts(&r).iter().any(|x| x.0 == base && x.1.parse::<f64>().is_err()));
        if !(whole || called) || recursive {
            continue;
        }
        // 引数の無い定義は、経路の和だけ（集合・数の族は、今までの道）
        if whole && !names(right).iter().any(|n| path_of(n, page).is_some()) {
            continue;
        }
        if page.lines.iter().chain(rows).any(|l| bound(l, &base, &index)) {
            continue;
        }
        let args = if called { s.chars(s.end(next), s.start(s.len_tokens() - 1)).trim().to_string() } else { String::new() };
        out.push(Family { base, index, args, body: right.trim().to_string() });
    }
    out
}

/// 数の下付きの名前（`gamma0`・`gamma_0`）の、族の名前と数
fn numbered<'a>(name: &str, list: &'a [Family]) -> Option<(&'a Family, String)> {
    list.iter().find_map(|f| {
        let d = name.strip_prefix(&f.base)?;
        let d = d.strip_prefix('_').unwrap_or(d);
        (!d.is_empty() && d.chars().all(|c| c.is_ascii_digit())).then(|| (f, d.to_string()))
    })
}

/// 下付きの名前を 1 つの名前に替えた文。`more` に、足りない経路の定義を足す
fn renamed(line: &str, list: &[Family], page: &Page, more: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let mut put: Vec<(usize, usize, String)> = Vec::new();
    let value = |f: &Family, v: &str, more: &mut Vec<String>| -> Option<String> {
        let tail: String = v.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        let name = format!("{{{}_{}_{tail}}}", f.base, f.index);
        let body = Scan::new(&f.body)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in body.uses(&f.index) {
            out.push_str(&body.chars(from, body.start(k)));
            out.push_str(&format!("({v})"));
            from = body.end(k);
        }
        out.push_str(&body.chars(from, body.len()));
        let line = if f.args.is_empty() { format!("{name}={out}") } else { format!("{name}({})={out}", f.args) };
        if !more.contains(&line) {
            more.push(line);
        }
        Some(name)
    };
    for (base, inner, k, next) in subscripts(&s) {
        let Some(f) = list.iter().find(|f| f.base == base) else { continue };
        if inner == f.index {
            put.push((s.start(k), s.end(next - 1), f.name()));
        } else if names(&inner).is_empty() && !inner.contains(',') {
            put.push((s.start(k), s.end(next - 1), value(f, &inner, more)?));
        }
    }
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if page.taken(v) {
            continue;
        }
        if let Some((f, d)) = numbered(v, list) {
            put.push((s.start(k), s.end(k), value(f, &d, more)?));
        }
    }
    if put.is_empty() {
        return None;
    }
    put.sort_by_key(|p| p.0);
    let (mut out, mut from) = (String::new(), 0);
    for (a, b, t) in put {
        out.push_str(&s.chars(from, a));
        out.push_str(&t);
        from = b;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 経路の名前の 1 次結合 `(1-s) γ_0+s γ_1` を、点の式と範囲に。範囲が違えば誤り。経路の和の形でなければ None
fn combined(text: &str, page: &Page) -> Result<Option<(String, String, String, String)>, String> {
    let Some(s) = Scan::new(text) else { return Ok(None) };
    let mut found: Vec<(usize, (String, String, String, String))> = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Var(v)) if page.params.contains_key(v) => {}
            Some(Tok::Var(v)) if s.tok(k + 1) != Some(&Tok::LParen) => match path_of(v, page) {
                Some(p) => found.push((k, p)),
                None => return Ok(None),
            },
            Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::RParen) => {}
            _ => return Ok(None),
        }
    }
    let Some((_, first)) = found.first().cloned() else { return Ok(None) };
    // 経路 1 つだけの名前は、今までの道
    if found.len() < 2 {
        return Ok(None);
    }
    // 係数の和がいつも 1 で、スライダーで動くもの（混ぜた経路）だけ。K = γ₁ − 2γ₂ は、鎖（積分の和）
    let sliders: Vec<String> = s.names().into_iter().filter(|n| page.params.contains_key(n)).collect();
    let weights = {
        let (mut out, mut from) = (String::new(), 0);
        for (k, _) in &found {
            out.push_str(&s.chars(from, s.start(*k)));
            out.push_str("*1");
            from = s.end(*k);
        }
        out.push_str(&s.chars(from, s.len()));
        out.trim_start_matches('*').replace("(*1", "(1").replace("+ *", "+").replace("+*", "+").replace("-*", "-").replace("- *", "-")
    };
    let one = |shift: f64| {
        let mut params = page.params.clone();
        sliders.iter().for_each(|n| {
            params.entry(n.clone()).and_modify(|v| *v += shift);
        });
        crate::equation::eval_constant_complex(&weights, &params).is_ok_and(|v| (v - 1.0).norm() < 1e-9)
    };
    if sliders.is_empty() || !one(0.0) || !one(0.37) {
        return Ok(None);
    }
    let end = |t: &str| page.term(t, &[]).ok().and_then(|t| number(&t));
    if found.iter().any(|(_, p)| end(&p.2) != end(&first.2) || end(&p.3) != end(&first.3)) {
        return Err("足し合わせる経路の範囲が違います。同じ範囲（0 ≤ t ≤ 1 など）の経路にそろえてください".into());
    }
    let (mut out, mut from) = (String::new(), 0);
    for (k, (point, t, _, _)) in &found {
        out.push_str(&s.chars(from, s.start(*k)));
        let inner = Scan::new(point).ok_or("経路の式が読めません")?;
        let (mut p, mut at) = (String::from("("), 0);
        for j in inner.uses(t) {
            p.push_str(&inner.chars(at, inner.start(j)));
            p.push_str(&format!("({})", crate::generic::body::written(&first.1)));
            at = inner.end(j);
        }
        p.push_str(&inner.chars(at, inner.len()));
        out.push_str(&p);
        out.push(')');
        from = s.end(*k);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some((out, first.1, first.2, first.3)))
}

/// `Re(a,b,c)` を `Re((a,b,c))` に
fn wrapped(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let mut put: Vec<(usize, &str)> = Vec::new();
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Func(Func::Re | Func::Im | Func::Conj))) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        // 循環連分数 [1;\overline{2,3}] の上線は、組の共役でない
        if s.tok(k) == Some(&Tok::Func(Func::Conj)) && s.chars(0, s.start(k)).trim_end().ends_with([';', ',']) || line.contains("@gauss(") {
            continue;
        }
        let e = s.close(k + 1)?;
        if s.arguments(k + 1, e).len() > 1 {
            put.extend([(s.end(k + 1), "("), (s.start(e), ")")]);
        }
    }
    if put.is_empty() {
        return None;
    }
    put.sort_by_key(|p| p.0);
    let (mut out, mut from) = (String::new(), 0);
    for (at, t) in put {
        out.push_str(&s.chars(from, at));
        out.push_str(t);
        from = at;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 範囲の付いた曲線 `P(t)=@cases(Re(e^(it) {vec_v}),0<=t<=2 pi)` を、成分ごとの範囲つきの組に
fn spread(line: &str, page: &Page) -> Option<String> {
    let (left, right) = sides(line)?;
    let (_, args) = crate::parser::definition_head(&format!("{left}=0"))?;
    if args.is_empty() {
        return None;
    }
    let inner = crate::views::set_of_sets::bare(right).strip_prefix("@cases")?.trim();
    if crate::views::set_of_sets::matching(inner)? + 1 != inner.len() || inner.contains(';') {
        return None;
    }
    let parts = split(&inner[1..inner.len() - 1], |c| c == ',');
    let (body, range) = parts.split_first()?;
    let s = Scan::new(body)?;
    // 組そのもの（括弧の並び）か、組に決めた名前が、ちょうど 1 つ
    let mut found: Vec<(usize, usize, Vec<String>)> = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen) => {
                let e = s.close(k)?;
                let items = s.arguments(k, e);
                // max(a,b)・r(b,x)・f'(a,b)・f_(n)(a,b) は呼び出し。a(1,2) の a が数（スライダー・値の行）なら積
                let called = k > 0
                    && match s.tok(k - 1) {
                        Some(Tok::Op(_) | Tok::Sub | Tok::Func(_) | Tok::Recip(..) | Tok::Prime) => true,
                        Some(Tok::Var(v)) => !page.params.contains_key(v) && page.value(v).is_none(),
                        Some(Tok::RParen) => (1..k - 1).any(|j| s.tok(j) == Some(&Tok::LParen) && s.tok(j - 1) == Some(&Tok::Sub) && s.close(j) == Some(k - 1)),
                        _ => false,
                    };
                if items.len() > 1 && !called {
                    found.push((s.start(k), s.end(e), items));
                }
            }
            Some(Tok::Var(v)) if s.tok(k + 1) != Some(&Tok::LParen) => {
                let Some(value) = page.value(v) else { continue };
                let t = Scan::new(&value)?;
                if t.tok(0) == Some(&Tok::LParen) && t.close(0) == Some(t.len_tokens() - 1) {
                    let items = t.arguments(0, t.len_tokens() - 1);
                    if items.len() > 1 {
                        found.push((s.start(k), s.end(k), items));
                    }
                }
            }
            _ => {}
        }
    }
    let [(a, b, items)] = found.as_slice() else { return None };
    // 組の全体が本体なら、画面の変換がもう分けている
    if *a == 0 && *b == s.len() {
        return None;
    }
    let range = range.join(",");
    let all: Vec<String> = items.iter().map(|c| format!("@cases({}({}){},{range})", s.chars(0, *a), c.trim(), s.chars(*b, s.len()))).collect();
    Some(format!("{left}=({})", all.join(",")))
}

/// 範囲を書かない、混ぜた経路の定義 `γ_s(t)=(1-s)γ_0(t)+sγ_1(t)` に、右辺の経路の範囲を付ける
/// （右辺の経路は範囲の外に値が無いので、同じ意味。範囲が違えば付けない）
fn ranged(line: &str, page: &Page) -> Option<String> {
    let (left, right) = sides(line)?;
    let (_, args) = crate::parser::definition_head(&format!("{left}=0"))?;
    let [t] = &args[..] else { return None };
    let s = Scan::new(right)?;
    // スライダーで動くものだけ
    if !s.names().iter().any(|n| page.params.contains_key(n)) {
        return None;
    }
    let mut ends: Option<(String, String)> = None;
    let same = |x: &str, y: &str| x == y || page.term(x, &[]).ok().zip(page.term(y, &[]).ok()).is_some_and(|(x, y)| neat(&sub(x, y)).is_zero());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if v == t || page.params.contains_key(v) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let e = s.close(k + 1)?;
        let Some((_, _, a, b)) = path_of(v, page) else { continue };
        if crate::views::set_of_sets::name_of(&s.chars(s.end(k + 1), s.start(e))).as_ref() != Some(t) || ends.as_ref().is_some_and(|(x, y)| !same(x, &a) || !same(y, &b)) {
            return None;
        }
        ends = ends.or(Some((a, b)));
    }
    let (a, b) = ends?;
    Some(format!("{}=@cases({},{a}<={}<={b})", left.trim(), right.trim(), crate::generic::body::written(t)))
}

/// 等式の中の、スライダーで動く経路の上の積分を、原始関数を続けた厳密な値に
fn exact(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    sides(line)?;
    let mut now = line.to_string();
    let mut any = false;
    let mut from = 0;
    while let Some(k) = now[from..].find("@intset(").map(|k| k + from) {
        let open = k + "@intset".len();
        let close = open + crate::views::set_of_sets::matching(&now[open..])?;
        let inside = &now[open + 1..close];
        from = close + 1;
        let Some((name, mark)) = inside.split_once(';') else { continue };
        let body = now[from..].trim_start();
        let start = now.len() - body.len();
        if mark.trim() != "{d_z}" || !body.starts_with('(') {
            continue;
        }
        let end = start + crate::views::set_of_sets::matching(body)? + 1;
        // 名前の経路か、点の式と範囲を書いた経路
        let named = crate::views::set_of_sets::name_of(name);
        let (point, t, a, b) = match &named {
            Some(n) => match path_of(n, page) {
                Some(p) => p,
                None => continue,
            },
            None => {
                let [point, range] = split(name, |c| c == ',')[..] else { continue };
                let ends: Vec<&str> = range.split("<=").map(str::trim).collect();
                let [a, t, b] = ends[..] else { continue };
                let Some(t) = crate::views::set_of_sets::name_of(t) else { continue };
                (point.to_string(), t, a.to_string(), b.to_string())
            }
        };
        // 止まった経路は、今までの厳密値の経路
        if !names(&point).iter().any(|n| page.params.contains_key(n)) {
            continue;
        }
        let text_of = &now[start + 1..end - 1];
        let Ok(point) = super::time::opened(&point, "", page) else { continue };
        let Some((v, opened)) = value(text_of, &Path { point: &point, t: &t, ends: [&a, &b] }, &now[k..end], page) else { continue };
        let screen = named.as_deref().map_or("経路".to_string(), crate::expand::screen_name);
        let how = if opened { format!("{screen} の媒介変数 {} の積分に開いて計算", crate::expand::screen_name(&t)) } else { format!("原始関数を {screen} に沿って続けた、終わりと始めの差") };
        told.note(format!("{screen} の上の積分は {}（{how}）", words(&v)));
        told.uses(names(&point).into_iter().filter(|n| page.params.contains_key(n)));
        told.uses(named);
        let put = text(&v);
        now.replace_range(k..end, &put);
        from = k + put.len();
        any = true;
    }
    any.then_some(now)
}

fn value(f: &str, path: &Path, whole: &str, page: &Page) -> Option<(Term, bool)> {
    // z̄・|z|・Re z は原始関数が無いので、t の積分に開く
    let opened = ["conj", "abs(", "Re", "Im"].iter().any(|w| f.contains(w));
    let v = if opened {
        along(f, path, page)?
    } else {
        let f = page.term(f, &[("z", sym("z"), Props::NONE)]).ok()?;
        let whole_f = integrate::antiderivative(&f, "z").ok()??;
        let c = carried::follow(page, &text(&unsigned(&whole_f)), "z", path).ok()?;
        neat(&sub(c.last?, c.first))
    };
    // 数値の積分と合うときだけ
    let near = page.with(whole, |t| crate::equation::eval_constant_complex(t, page.params)).ok()?;
    number(&v).filter(|n| (n - near).norm() <= 1e-7 * (1.0 + near.norm()))?;
    Some((v, opened))
}

/// $\int_a^bf(\gamma(t),\overline{\gamma(t)})\,\gamma'(t)\,dt$ を、実部と虚部に分けた $t$ の原始関数で
fn along(f: &str, path: &Path, page: &Page) -> Option<Term> {
    use crate::exact::term::add;
    let gamma = page.term(path.point, &[(path.t, sym(path.t), Props::REAL)]).ok()?;
    let (x, y) = halves(&gamma)?;
    let i = || Term::Atom(Atom::I);
    let point = add(vec![x.clone(), mul(vec![i(), y.clone()])]);
    // 実の文字 2 つで書いてから、経路の実部・虚部を入れる
    let z = add(vec![sym("zzx"), mul(vec![i(), sym("zzy")])]);
    let f = page.term(f, &[("z", z, Props::NONE), ("zzx", sym("zzx"), Props::REAL), ("zzy", sym("zzy"), Props::REAL)]).ok()?;
    let f = diff::subst(&diff::subst(&f, "zzx", &x), "zzy", &y);
    let (p, q) = halves(&mul(vec![f, diff::diff(&point, path.t).ok()?]))?;
    let ends = [page.term(path.ends[0], &[]).ok()?, page.term(path.ends[1], &[]).ok()?];
    let over = |g: Term| -> Option<Term> {
        let g = neat(&crate::exact::commands::expand(&g));
        let whole = integrate::antiderivative(&g, path.t).ok()??;
        let at = |v: &Term| diff::subst_checked(&whole, path.t, v).ok();
        Some(neat(&sub(at(&ends[1])?, at(&ends[0])?)))
    };
    Some(neat(&add(vec![over(p)?, mul(vec![i(), over(q)?])])))
}

/// 実数の原始関数 $\ln\lvert u\rvert$ を $\ln u$ に
pub(super) fn unsigned(t: &Term) -> Term {
    match t {
        Term::Fn(Func::Ln, v) => match v.as_slice() {
            [Term::Fn(Func::Abs, u)] => Term::Fn(Func::Ln, u.clone()),
            _ => t.clone(),
        },
        Term::Add(v) => crate::exact::term::add(v.iter().map(unsigned).collect()),
        Term::Mul(v) => crate::exact::term::mul(v.iter().map(unsigned).collect()),
        _ => t.clone(),
    }
}

/// 文字が全部実数のときの、実部と虚部
fn halves(t: &Term) -> Option<(Term, Term)> {
    use crate::exact::term::{add, call, div};
    let e = |a: Term| pow(Term::Atom(Atom::E), a);
    let zero = Term::zero;
    if !crate::exact::term::has_i(t) {
        return Some((t.clone(), zero()));
    }
    let product = |a: (Term, Term), b: (Term, Term)| (sub(mul(vec![a.0.clone(), b.0.clone()]), mul(vec![a.1.clone(), b.1.clone()])), add(vec![mul(vec![a.0, b.1]), mul(vec![a.1, b.0])]));
    Some(match t {
        Term::Atom(Atom::I) => (zero(), Term::one()),
        Term::Add(v) => {
            let all = v.iter().map(halves).collect::<Option<Vec<_>>>()?;
            (add(all.iter().map(|p| p.0.clone()).collect()), add(all.into_iter().map(|p| p.1).collect()))
        }
        Term::Mul(v) => v.iter().map(halves).collect::<Option<Vec<_>>>()?.into_iter().reduce(product)?,
        Term::Pow(a, b) if matches!(**a, Term::Atom(Atom::E)) => {
            let (x, y) = halves(b)?;
            (mul(vec![e(x.clone()), call(Func::Cos, vec![y.clone()])]), mul(vec![e(x), call(Func::Sin, vec![y])]))
        }
        Term::Pow(a, b) => {
            let n: i64 = b.as_rat().filter(|q| q.is_int())?.to_string().parse().ok().filter(|n: &i64| (-12..=12).contains(n))?;
            let p = halves(a)?;
            let whole = (0..n.unsigned_abs()).fold((Term::one(), zero()), |w, _| product(w, p.clone()));
            if n > 0 {
                whole
            } else {
                let size = add(vec![pow(whole.0.clone(), Term::int(2)), pow(whole.1.clone(), Term::int(2))]);
                (div(whole.0, size.clone()), crate::exact::term::neg(div(whole.1, size)))
            }
        }
        Term::Fn(f, v) => {
            let [a] = v.as_slice() else { return None };
            let (x, y) = halves(a)?;
            let f2 = |f: Func, t: &Term| call(f, vec![t.clone()]);
            let pair = |a: Func, b: Func, c: Func, d: Func, s: i64| (mul(vec![f2(a, &x), f2(b, &y)]), mul(vec![Term::int(s), f2(c, &x), f2(d, &y)]));
            match f {
                Func::Cosh => pair(Func::Cosh, Func::Cos, Func::Sinh, Func::Sin, 1),
                Func::Sinh => pair(Func::Sinh, Func::Cos, Func::Cosh, Func::Sin, 1),
                Func::Cos => pair(Func::Cos, Func::Cosh, Func::Sin, Func::Sinh, -1),
                Func::Sin => pair(Func::Sin, Func::Cosh, Func::Cos, Func::Sinh, 1),
                Func::Exp => (mul(vec![f2(Func::Exp, &x), f2(Func::Cos, &y)]), mul(vec![f2(Func::Exp, &x), f2(Func::Sin, &y)])),
                Func::Re => (x, zero()),
                Func::Im => (y, zero()),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 複素数の式の実部で書いた面・曲線の定義 $S(u,v)=\operatorname{Re}(\dots)$（実の成分の組でもよい）の、引数と実の成分
fn components(line: &str, page: &Page) -> Option<(Vec<String>, Vec<Term>)> {
    let (left, right) = sides(line)?;
    let (_, args) = crate::parser::definition_head(&format!("{left}=0"))?;
    if args.is_empty() || args.len() > 2 || right.contains("@cases") {
        return None;
    }
    let letters: Vec<(&str, Term, Props)> = args.iter().map(|a| (a.as_str(), sym(a), Props::REAL)).collect();
    let items = page
        .with(right, |r| {
            let e = crate::parser::parse_with(r, &crate::expand::names()).map_err(|e| e.to_string())?;
            let crate::parser::Expr::Tuple(items) = crate::expand::expand(&e, page.params)? else { return Err("組でない".into()) };
            items.iter().map(|e| term_of(e, &letters, page.params)).collect::<Result<Vec<_>, _>>()
        })
        .ok()?;
    let real = |t: &Term| -> Option<Term> {
        let (re, im) = halves(t)?;
        // 実部が (z + z̄)/2 の形で来ることもあるので、展開してから見る。実部も展開しておくと、微分・内積をした後の式が小さい
        let wide = |t: &Term| neat(&crate::exact::commands::expand(t));
        (im.is_zero() || crate::exact::vanish::vanishes(&wide(&im))).then(|| wide(&re))
    };
    let out = items.iter().map(real).collect::<Option<Vec<_>>>()?;
    Some((args, out))
}

/// 面の定義を、実の成分の組で書いた文（微分・内積の行が使う）
fn real_parts(line: &str, page: &Page) -> Option<String> {
    let (left, _) = sides(line)?;
    let (_, out) = components(line, page)?;
    Some(format!("{}=({})", left.trim(), out.iter().map(text).collect::<Vec<_>>().join(",")))
}

/// 面の上の線の長さの定義の式 $\int_a^b\lVert S_u(u,v_0)\rVert\,du$ の、中身の長さを根号の無い式に（$\cosh u$ など。いつも正の平方のときだけ）
fn unrooted(line: &str, page: &Page, surface: &dyn Fn(&str) -> bool) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "int") || s.start(k) < from {
            continue;
        }
        let e = s.close(k + 1)?;
        let var = crate::views::set_of_sets::name_of(s.arguments(k + 1, e).first()?)?;
        // (‖S_(u)(u,0)‖) か (√(S_(u)(u,0)·S_(u)(u,0))) だけの中身
        if s.tok(e + 1) != Some(&Tok::LParen) || s.tok(e + 3) != Some(&Tok::LParen) {
            continue;
        }
        let (whole, mut inner) = (s.close(e + 1)?, s.close(e + 3)?);
        if inner + 1 != whole {
            continue;
        }
        match s.tok(e + 2) {
            Some(Tok::Op(o)) if o == "norm" => {}
            Some(Tok::Func(Func::Sqrt)) => {
                let part = |a: usize, b: usize| tight(&s.chars(s.start(a), s.end(b)));
                let Some(star) = (e + 5..inner - 1).find(|j| s.tok(*j) == Some(&Tok::Star) && part(e + 4, j - 1) == part(j + 1, inner - 1)) else { continue };
                inner = star;
            }
            _ => continue,
        }
        let Some(Tok::Var(f)) = s.tok(e + 4) else { continue };
        if !surface(f) || s.tok(e + 5) != Some(&Tok::Sub) || s.close(e + 6) != Some(e + 8) || s.tok(e + 9) != Some(&Tok::LParen) || s.close(e + 9) != Some(inner - 1) {
            continue;
        }
        let by = crate::views::set_of_sets::name_of(&s.chars(s.start(e + 7), s.end(e + 7)))?;
        let given = s.arguments(e + 9, inner - 1);
        let def = page.lines.iter().find(|l| sides(l).and_then(|(left, _)| crate::parser::definition_head(&format!("{left}=0"))).is_some_and(|h| h.0 == *f))?;
        let (args, items) = components(def, page)?;
        if args.len() != given.len() || !args.contains(&by) {
            return None;
        }
        // 動く文字は 1 つで、ほかは数
        let values = given.iter().map(|g| page.term(g, &[(&var, sym("u"), Props::REAL)])).collect::<Result<Vec<_>, _>>().ok()?;
        let squares = items
            .iter()
            .map(|t| {
                let mut d = diff::diff(t, &by).ok()?;
                // 引数どうしが入れ替わらないように、仮の名前を通す
                for (n, a) in args.iter().enumerate() {
                    d = diff::subst(&d, a, &sym(&format!("zz{n}")));
                }
                for (n, v) in values.iter().enumerate() {
                    d = diff::subst(&d, &format!("zz{n}"), v);
                }
                Some(pow(d, Term::int(2)))
            })
            .collect::<Option<Vec<_>>>()?;
        let root = crate::exact::exp_poly::positive_root(&crate::exact::term::add(squares), "u")?;
        out.push_str(&s.chars(from, s.end(e + 1)));
        out.push_str(&text(&diff::subst(&root, "u", &sym(&var))));
        from = s.start(whole);
    }
    if from == 0 {
        return None;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 一覧の行と、これから読む行に、同じ直し方を当てる
fn each(page: &Page, rows: &[String], edit: &mut Edit, f: &mut dyn FnMut(&str) -> Result<Option<String>, String>) -> Result<(), String> {
    for (k, l) in page.lines.iter().enumerate() {
        // 一覧の中の誤りは、その行を読むときに言う
        if let Ok(Some(t)) = f(l) {
            edit.lines.push((k, t));
        }
    }
    for (k, r) in rows.iter().enumerate() {
        if let Some(t) = f(r.trim())? {
            edit.rows.push((k, t, Told::default()));
        }
    }
    Ok(())
}

/// 下付きがスライダーの族の名前
pub(super) fn read_names(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    if !page.lines.iter().any(|l| l.contains("_(")) {
        return Ok(edit);
    }
    let list = families(page, rows);
    if list.is_empty() {
        return Ok(edit);
    }
    let mut more = Vec::new();
    each(page, rows, &mut edit, &mut |l| Ok(renamed(l, &list, page, &mut more)))?;
    edit.more = more;
    Ok(edit)
}

/// `@diff(u,2) S` を `S_(uu)` に（S は値が組の関数）
fn subscripted(line: &str, vector: &dyn Fn(&str) -> bool) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") || s.start(k) < from {
            continue;
        }
        let Some(e) = s.close(k + 1) else { continue };
        let (args, name) = (s.arguments(k + 1, e), s.tok(e + 1));
        let ([v, n], Some(Tok::Var(f))) = (&args[..], name) else { continue };
        let Some(n) = n.trim().parse::<usize>().ok().filter(|n| (2..=4).contains(n)) else { continue };
        if !vector(f) || s.tok(e + 2) == Some(&Tok::LParen) || v.trim().chars().count() != 1 {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{}_({})", crate::generic::body::written(f), v.trim().repeat(n)));
        from = s.end(e + 1);
    }
    if from == 0 {
        return None;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 面の微分・内積を聞く行があるとき、その面の定義を実の成分に
pub(super) fn read_parts(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let asked: Vec<String> = rows.iter().filter(|r| r.contains('=') && (r.contains("@diff(") || r.contains("_("))).flat_map(|r| names(r)).collect();
    if asked.is_empty() {
        return Ok(edit);
    }
    let vector = |n: &str| page.function(n).is_some_and(|(args, body)| args.len() > 1 && Scan::new(&body).is_some_and(|b| b.tok(0) == Some(&Tok::LParen) && b.close(0) == Some(b.len_tokens() - 1) && b.arguments(0, b.len_tokens() - 1).len() > 1 || body.contains("Re")));
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| r.contains("@diff(") && r.contains('=')) {
        if let Some(t) = subscripted(r.trim(), &vector) {
            edit.rows.push((k, t, Told::default()));
        }
    }
    // 成分に i のある面は、共役なしの内積が長さの 2 乗でないので除く
    let real = |n: &str| vector(n) && page.function(n).is_some_and(|(_, b)| b.contains("Re") || !super::flow::tokens_i(&b));
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| (r.contains("@norm(") || r.contains("@int(") && r.contains("sqrt(")) && r.contains('=')) {
        if let Some(t) = r.contains("@int(").then(|| unrooted(r.trim(), page, &real)).flatten() {
            let mut told = Told::default();
            told.uses(names(r).into_iter().filter(|n| page.taken(n)));
            edit.rows.retain(|e| e.0 != k);
            edit.rows.push((k, t, told));
            continue;
        }
        if let Some(t) = squared(r.trim(), page, &real) {
            let t = subscripted(&t, &vector).unwrap_or(t);
            edit.rows.retain(|e| e.0 != k);
            edit.rows.push((k, t, Told::default()));
        }
    }
    for (k, l) in page.lines.iter().enumerate().filter(|(_, l)| l.contains("Re") && l.contains('=')) {
        let Some((name, _)) = sides(l).and_then(|(left, _)| crate::parser::definition_head(&format!("{left}=0"))) else { continue };
        if asked.contains(&name) && !rows.iter().any(|r| r.trim() == l) {
            if let Some(t) = real_parts(l, page) {
                edit.lines.push((k, t));
            }
        }
    }
    Ok(edit)
}

/// 経路の和・組の実部・範囲つきの組の曲線
pub(super) fn read_paths(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    each(page, rows, &mut edit, &mut |l| {
        let mut now: Option<String> = None;
        if ["Re", "Im", "conj"].iter().any(|w| l.contains(w)) {
            now = wrapped(l);
        }
        let l = now.clone().unwrap_or_else(|| l.to_string());
        if l.contains("@cases") {
            if let Some(t) = spread(&l, page) {
                now = Some(t);
            }
        } else if let Some((left, right)) = sides(&l).filter(|(left, _)| !left.contains("@")) {
            // 名前(t) = 経路の値の和
            if let Some(t) = left.trim().ends_with(')').then(|| ranged(&l, page)).flatten() {
                now = Some(t);
            }
            // 名前 = 経路の和
            if crate::views::set_of_sets::name_of(left).is_some() {
                if let Some((point, t, a, b)) = combined(right, page)? {
                    let t = crate::generic::body::written(&t);
                    now = Some(format!("{}({t})=@cases({point},{a}<={t}<={b})", left.trim()));
                }
            }
        }
        const OVER: &str = "@intset((x,y),(x,y)∈";
        if let Some(k) = l.find(OVER) {
            let rest = &l[k + OVER.len()..];
            if let Some((over, after)) = rest.split_once("; {d_z})") {
                if let Some((point, t, a, b)) = combined(over, page)? {
                    let t = crate::generic::body::written(&t);
                    now = Some(format!("{}@intset({point},{a}<={t}<={b}; {{d_z}}){after}", &l[..k]));
                }
            }
        }
        Ok(now)
    })?;
    Ok(edit)
}

/// ベクトルの長さ・内積の等式が、文字 θ のどの値でも成り立つと、式のまま示せるか（$\forall\theta\ \lVert e^{i\theta}\mathbf v\rVert=\lVert\mathbf v\rVert$。
/// 示せなければ、今までの道へ）
pub(super) fn read_always(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| (r.contains("@norm(") || r.trim_start().starts_with("@forall(") && (r.contains("Re") || r.contains("Im"))) && r.contains('=')) {
        let r = r.trim();
        let (letter, body) = match r.strip_prefix("@forall") {
            Some(t) => {
                // 丸括弧の範囲だけ（書き間違えた `@forall⦃…⦄` は、読む所で誤りにする）
                let Some(e) = crate::views::set_of_sets::matching(t).filter(|_| t.starts_with('(')) else { continue };
                let head = &t[1..e];
                let v = head.split_once('∈').map_or(head, |(v, set)| if tight(set).trim_matches(['(', ')']) == "ℝ" { v } else { "" });
                (crate::views::set_of_sets::name_of(v), &t[e + 1..])
            }
            // 決めていない角の文字か、スライダーの角（どの値でも成り立てば、今の値でも）
            None => (names(r).into_iter().find(|n| matches!(n.as_str(), "theta" | "phi") && (page.free(n) || page.params.contains_key(n))), r),
        };
        let (Some(letter), Some((a, b))) = (letter, sides(body)) else { continue };
        if body.contains(['∀', '∃', '∈']) || body.contains("@forall") || page.function(&letter).is_some() {
            continue;
        }
        if !body.contains("@norm(") {
            if let Some(kind) = vectors(a, b, &letter, page) {
                let mut told = Told::default();
                told.uses(names(body).into_iter().filter(|n| page.taken(n)));
                edit.rows.push((k, said(kind, ""), told));
            }
            continue;
        }
        let side = |t: &str| measured(t, &letter, page);
        let (Some(a), Some(b)) = (side(a), side(b)) else { continue };
        // 分母に文字があれば、値の無い所があるので言わない
        if [&a, &b].iter().any(|t| divided(t, &letter)) {
            continue;
        }
        let gap = sub(a, b);
        let mut told = Told::default();
        told.uses(names(body).into_iter().filter(|n| page.taken(n)));
        if !crate::exact::vanish::vanishes(&gap) {
            // ∀ と書いた行だけ、値の違う所を反例に
            if let Some(v) = r.starts_with("@forall").then(|| differs(std::slice::from_ref(&gap), &letter)).flatten() {
                edit.rows.push((k, said(format!("成り立たない（偽）。反例: {} = {}", crate::expand::screen_name(&letter), words(&v)), ""), told));
            }
            continue;
        }
        edit.rows.push((k, said(format!("成り立つ（真）。どの {} でも等しい（恒等式）", crate::expand::screen_name(&letter)), ""), told));
    }
    Ok(edit)
}

/// $\forall\theta$ の、組どうしの等式 $\operatorname{Re}(e^{i\theta}\mathbf v)=\cos\theta\operatorname{Re}\mathbf v-\sin\theta\operatorname{Im}\mathbf v$ の真偽の文。組でない・決まらないなら None
fn vectors(a: &str, b: &str, letter: &str, page: &Page) -> Option<String> {
    let own = (letter, sym(letter), Props::REAL);
    let parts = |t: &str| -> Option<Vec<Term>> {
        page.with(t, |t| {
            let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
            let crate::parser::Expr::Tuple(items) = crate::expand::expand(&e, page.params)? else { return Err("組でない".into()) };
            items.iter().map(|e| term_of(e, std::slice::from_ref(&own), page.params)).collect::<Result<Vec<_>, _>>()
        })
        .ok()
    };
    let (p, q) = (parts(a)?, parts(b)?);
    if p.len() != q.len() || p.iter().chain(&q).any(|t| divided(t, letter)) {
        return None;
    }
    let gaps: Vec<Term> = p.into_iter().zip(q).map(|(p, q)| sub(p, q)).collect();
    let shown = crate::expand::screen_name(letter);
    if gaps.iter().all(crate::exact::vanish::vanishes) {
        return Some(format!("成り立つ（真）。どの {shown} でも等しい（恒等式）"));
    }
    differs(&gaps, letter).map(|v| format!("成り立たない（偽）。反例: {shown} = {}", words(&v)))
}

/// 差のどれかが 0 でない、文字の値（1・1/2・2 から）
fn differs(gaps: &[Term], letter: &str) -> Option<Term> {
    [Term::int(1), Term::rat(1, 2), Term::int(2)].into_iter().find(|v| gaps.iter().any(|g| diff::subst_checked(g, letter, v).ok().and_then(|g| number(&g)).is_some_and(|g| g.norm() > 1e-9)))
}

/// 式の文の値の式。長さ $\lVert\mathbf a\rVert$ は、成分の大きさの 2 乗の和の根のまま（先に小数にしない）
fn measured(t: &str, letter: &str, page: &Page) -> Option<Term> {
    use crate::exact::term::{add, call};
    let own = (letter, sym(letter), Props::REAL);
    let s = Scan::new(t)?;
    let mut sizes: Vec<Term> = Vec::new();
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm") || s.start(k) < from {
            continue;
        }
        let e = s.close(k + 1)?;
        let inner = s.chars(s.end(k + 1), s.start(e));
        let items = page
            .with(&inner, |t| {
                let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
                let crate::parser::Expr::Tuple(items) = crate::expand::expand(&e, page.params)? else { return Err("組でない".into()) };
                items.iter().map(|e| term_of(e, std::slice::from_ref(&own), page.params)).collect::<Result<Vec<_>, _>>()
            })
            .ok()?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{{zz{}}}", char::from(b'a' + u8::try_from(sizes.len()).ok().filter(|n| *n < 26)?)));
        from = s.end(e);
        sizes.push(pow(add(items.into_iter().map(|c| pow(call(Func::Abs, vec![c]), Term::int(2))).collect()), Term::rat(1, 2)));
    }
    out.push_str(&s.chars(from, s.len()));
    let names: Vec<String> = (0..sizes.len()).map(|k| format!("zz{}", char::from(b'a' + k as u8))).collect();
    let mut letters = vec![own];
    letters.extend(names.iter().map(|n| (n.as_str(), sym(n), Props::REAL)));
    let whole = page.term(&out, &letters).ok()?;
    Some(names.iter().zip(&sizes).fold(whole, |t, (n, v)| diff::subst(&t, n, v)))
}

/// 負の累乗の中に文字があるか
fn divided(t: &Term, v: &str) -> bool {
    match t {
        Term::Add(l) | Term::Mul(l) | Term::Fn(_, l) | Term::Tuple(l) | Term::List(l) => l.iter().any(|t| divided(t, v)),
        Term::Pow(a, b) => b.as_rat().is_some_and(|q| q < &crate::exact::num::Rat::ZERO) && crate::exact::solve::contains(a, v) || divided(a, v) || divided(b, v),
        _ => false,
    }
}

/// 定義の式 $\int_a^bf(\gamma(t))\,\gamma'(t)\,dt$ を、経路の上の積分 $\int_\gamma f\,dz$ の文に（$\gamma$ がスライダーで動く経路で、範囲の全部を積分するとき）
fn gathered(line: &str, page: &Page) -> Option<String> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int"))?;
    let e = s.close(k + 1)?;
    let args = s.arguments(k + 1, e);
    let [t, a, b] = &args[..] else { return None };
    let t = crate::views::set_of_sets::name_of(t)?;
    if s.tok(e + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(e + 1)?;
    let body = s.chars(s.end(e + 1), s.start(end));
    let inner = Scan::new(&body)?;
    // 経路の名前は 1 つだけ
    let paths: Vec<String> = inner.names().into_iter().filter(|n| path_of(n, page).is_some()).collect();
    let [path] = &paths[..] else { return None };
    let (point, _, lo, hi) = path_of(path, page)?;
    let same = |x: &str, y: &str| page.term(x, &[]).ok().zip(page.term(y, &[]).ok()).is_some_and(|(x, y)| neat(&sub(x, y)).is_zero());
    if !same(a, &lo) || !same(b, &hi) || !names(&point).iter().any(|n| page.params.contains_key(n)) {
        return None;
    }
    // γ(t) を z に、γ′(t) を別の文字に
    let (mut out, mut from) = (String::new(), 0);
    for j in inner.uses(path) {
        let open = inner.after_primes(j);
        let close = inner.close(open).filter(|_| inner.tok(open) == Some(&Tok::LParen))?;
        if crate::views::set_of_sets::name_of(&inner.chars(inner.end(open), inner.start(close)))? != t {
            return None;
        }
        out.push_str(&inner.chars(from, inner.start(j)));
        out.push_str(match open - j - 1 {
            0 => "z",
            1 => "{zzp}",
            _ => return None,
        });
        from = inner.end(close);
    }
    out.push_str(&inner.chars(from, inner.len()));
    let whole = page.term(&out, &[("z", sym("z"), Props::NONE), ("zzp", sym("zzp"), Props::NONE), (&t, sym(&t), Props::REAL)]).ok()?;
    // γ′ について 1 次で、残りに t が無い
    let c = crate::exact::solve::poly_in(&whole, "zzp").filter(|c| c.len() == 2 && c[0].is_zero())?;
    if crate::exact::solve::contains(&c[1], &t) {
        return None;
    }
    Some(format!("{}@intset({}; {{d_z}}){}{}", s.chars(0, s.start(k)), crate::generic::body::written(path), text(&c[1]), s.chars(s.end(end), s.len())))
}

/// $\lVert\mathbf a\rVert=b$（$\mathbf a$ は面の偏微分、$b$ はいつも正）を、同じ意味の $\mathbf a\cdot\mathbf a=b^2$ に
fn squared(line: &str, page: &Page, surface: &dyn Fn(&str) -> bool) -> Option<String> {
    let (a, b) = sides(line)?;
    let whole = |t: &str| -> Option<String> {
        let s = Scan::new(t)?;
        let e = matches!(s.tok(0), Some(Tok::Op(o)) if o == "norm").then(|| s.close(1)).flatten()?;
        (e + 1 == s.len_tokens()).then(|| s.chars(s.end(1), s.start(e)))
    };
    let (inner, other) = whole(a).map(|t| (t, b)).or_else(|| whole(b).map(|t| (t, a)))?;
    let s = Scan::new(&inner)?;
    // 偏微分のある面の名前だけ
    let used = s.names();
    if !used.iter().any(|n| surface(n)) || !(inner.contains("@diff(") || inner.contains("_(")) {
        return None;
    }
    let free: Vec<String> = names(other).into_iter().filter(|n| page.free(n)).collect();
    let letters: Vec<(&str, Term, Props)> = free.iter().map(|n| (n.as_str(), sym(n), Props::REAL)).collect();
    let value = page.term(other, &letters).ok()?;
    crate::exact::exp_poly::positive(&value).then(|| format!("({inner})*({inner})=({other})^2"))
}

/// 積分の等式の、厳密な値
pub(super) fn read_values(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (k, r) in rows.iter().enumerate().filter(|(_, r)| (r.contains("{d_z}") || r.contains("@int(") && r.contains('\'')) && r.contains('=')) {
        let mut told = Told::default();
        let opened = gathered(r.trim(), page);
        if let Some(t) = exact(opened.as_deref().unwrap_or(r.trim()), page, &mut told) {
            edit.rows.push((k, t, told));
        }
    }
    Ok(edit)
}
