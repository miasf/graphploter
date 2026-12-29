//! 「何で微分するか」が文字でない微分と、差の商の仲間（どれも、定義の式に開く）。
//!
//! - $\frac{df}{dg}$・$\frac{d\ln f}{d\ln x}$（弾力性）: $\frac{df/dx}{dg/dx}$
//! - シュワルツ微分 $\{f,x\}$・$S(f)(a)$: $\frac{f'''}{f'}-\frac32\left(\frac{f''}{f'}\right)^2$
//! - 差分商 $f[a,b,c]$: $\frac{f[b,c]-f[a,b]}{c-a}$（同じ点が並べば、そこでの微分）
//! - 引数の名前で書いた偏微分 $f_x(1,2)$・$f_{xy}(x,y)$（厳密値の道が読めるように）

use super::{function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// この段が読む形があるかもしれない文か（字の並びだけ）
pub(super) fn maybe(line: &str) -> bool {
    let b = line.as_bytes();
    let bracket = line.contains(',') && b.windows(2).any(|w| w[1] == b'[' && (w[0].is_ascii_alphanumeric() || w[0] == b'}'));
    bracket || line.contains("S(") || line.contains('⦃') && line.matches(',').count() == 1
}

/// 微分・極限の中身の終わりの字句の次: 括弧の外の、関係・足し引き・閉じ括弧の手前まで
pub(super) fn body_end(s: &Scan, from: usize) -> usize {
    let mut k = from;
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => match s.close(k) {
                Some(e) => k = e + 1,
                None => return s.len_tokens(),
            },
            Some(Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Semi) => return k,
            Some(Tok::Plus | Tok::Minus) if k > from => return k,
            _ => k += 1,
        }
    }
    k
}

/// 引数を書いていない関数の名前に、引数を付ける（1 変数なら `v`、多変数なら自分の引数）。付けた後の文と、使った引数の名前
pub(super) fn called(text: &str, v: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k) else { continue };
        let Some((args, body)) = function(sheet, f) else { continue };
        let next = s.after_primes(k);
        // 座標の名前の関数 x(t)・y(t) は、式の計算では座標と区別できない（y t の積と読む）ので、行の式を入れる
        if let ([own], true, true) = (args.as_slice(), crate::equation::coord_index(f).is_some(), next == k + 1) {
            let call = s.tok(next) == Some(&Tok::LParen);
            let end = if call { s.close(next)? } else { k };
            let plain = !call || end == next + 2 && matches!(s.tok(next + 1), Some(Tok::Var(a)) if a == own || crate::views::written(a) == v);
            if own != f && plain {
                let body = if crate::views::written(own) == v { called(&body, v, sheet)? } else { format!("@at({},{},{v})", called(&body, own, sheet)?, crate::views::written(own)) };
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&format!("({body})"));
                from = s.end(end);
                continue;
            }
        }
        if s.tok(next) == Some(&Tok::LParen) {
            continue;
        }
        let list = if args.len() == 1 { v.to_string() } else { args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",") };
        out.push_str(&s.chars(from, s.end(next - 1)));
        out.push_str(&format!("({list})"));
        from = s.end(next - 1);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 何で微分するか `by` の、もとの文字: 関数の名前なら、その引数。式なら、ただ 1 つの決めていない文字
fn root(by: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(by)?;
    let names: Vec<String> = s.names();
    let free: Vec<&String> = names.iter().filter(|n| !taken(sheet, n)).collect();
    match free.as_slice() {
        [v] => Some((*v).clone()),
        // g だけ・ln g
        [] => {
            let args: Vec<Vec<String>> = names.iter().filter_map(|n| Some(function(sheet, n)?.0)).collect();
            match args.as_slice() {
                [a] if a.len() == 1 => Some(a[0].clone()),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 微分する式 `body` が、`by` をただの文字（動かす変数）として使っているか: 引数の名前が `by` の関数 $f(x,y)$ か、座標の文字 $x$ そのもの。
/// そのときは、一覧に $x(t)$ の行があっても、比でなくふつうの（偏）微分
fn moves_itself(body: &str, by: &str, sheet: &Sheet) -> bool {
    let Some(s) = Scan::new(body) else { return false };
    let name = crate::views::unwritten(by);
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Var(f)) if *f == name => {
            let alone = |j: usize, t: &Tok| s.tok(j) == Some(t);
            // 分子だけを書いた df/dx は f(x) で届く（f の引数が t なら、比）
            crate::equation::coord_index(f).is_some() && !alone(k + 1, &Tok::LParen) && !(k > 1 && alone(k - 1, &Tok::LParen) && alone(k + 1, &Tok::RParen) && matches!(s.tok(k - 2), Some(Tok::Var(g)) if function(sheet, g).is_some_and(|(a, _)| a.len() == 1)))
        }
        Some(Tok::Var(f)) => function(sheet, f).is_some_and(|(a, _)| a.contains(&name)),
        _ => false,
    })
}

/// `@diff(式) …`・`@diff(式,n) …` の、式が文字 1 つでないもの。いちばん右の 1 つを開く
fn quotient(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).rev().find(|&k| {
        matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| {
            let inside: Vec<_> = (k + 2..e).map(|j| s.tok(j)).collect();
            let function = |t: &Option<&Tok>| matches!(t, Some(Tok::Var(g)) if function(sheet, g).is_some_and(|(a, _)| a.len() == 1));
            let formula = inside.iter().any(|t| matches!(t, Some(Tok::Func(_))));
            // 階数 @diff(x,2)
            let inside = match inside.as_slice() {
                [head @ .., Some(Tok::Comma), Some(Tok::Num(_))] => head,
                all => all,
            };
            !inside.iter().any(|t| matches!(t, Some(Tok::Comma))) && (formula && inside.len() == e - k - 2 || inside.len() == 1 && function(&inside[0]))
                && (formula || !moves_itself(&s.chars(s.end(e), s.end(body_end(&s, e + 1) - 1)), &s.chars(s.start(k + 2), s.end(k + 2)), sheet))
        })
    })?;
    let e = s.close(k + 1)?;
    let (by, order) = match s.arguments(k + 1, e).as_slice() {
        [by, n] => (by.trim().to_string(), n.trim().parse::<usize>().ok().filter(|n| (1..=9).contains(n))?),
        _ => (s.chars(s.start(k + 2), s.start(e)).trim().to_string(), 1),
    };
    let v = root(&by, sheet)?;
    let shown = crate::views::written(&v);
    let end = body_end(&s, e + 1);
    if end == e + 1 {
        return None;
    }
    // 画面は f(ln x) と、微分する相手を引数に書いて送る
    let body = s.chars(s.start(e + 1), s.end(end - 1)).replace(&format!("({by})"), &format!("({shown})"));
    let (body, below) = (called(&body, &shown, sheet)?, called(&by, &shown, sheet)?);
    // n 階は、1 階の比をもう一度 dg/dx で割った比の微分（d²y/dx² は y''/x'' ではない）
    let new = (0..order).fold(body, |of, _| format!("((@diff({shown}) ({of}))/(@diff({shown}) ({below})))"));
    notes.push(format!("{by} での微分は、{shown} での微分の比で計算しました", by = by.replace("ln", "ln ")));
    // @at(…, ln x, 2) の点は x = 2
    if k >= 2 && matches!(s.tok(k - 2), Some(Tok::Op(o)) if o == "at") {
        let close = s.close(k - 1)?;
        let args = s.arguments(k - 1, close);
        if let [_, w, a] = args.as_slice() {
            if w.trim() == by {
                return Some(format!("{}@at({new},{shown},{a}{}", s.chars(0, s.start(k - 2)), s.chars(s.start(close), s.len())));
            }
        }
    }
    Some(format!("{}{new}{}", s.chars(0, s.start(k)), s.chars(s.end(end - 1), s.len())))
}

/// 1 変数の、数の関数か
pub(super) fn single(sheet: &Sheet, f: &str) -> bool {
    function(sheet, f).is_some_and(|(a, _)| a.len() == 1 && !a[0].starts_with(char::is_uppercase))
}

/// シュワルツ微分の定義の式
pub(super) fn schwarzian(f: &str, a: &str) -> String {
    let f = crate::views::written(f);
    format!("(({f}'''({a}))/({f}'({a}))-(3/2)*(({f}''({a}))/({f}'({a})))^(2))")
}

/// 名前の無い式の、シュワルツ微分の定義の式
pub(super) fn schwarzian_of(body: &str, v: &str) -> String {
    let v = crate::views::written(v);
    let d = |n: usize| format!("(@diff({v},{n}) ({body}))");
    format!("(({})/({})-(3/2)*(({})/({}))^(2))", d(3), d(1), d(2), d(1))
}

/// 字句 `k` から、$\{f,x\}$・$S(f)(a)$・$S(f)$・$(Sf)(a)$: 式と、終わりの字句
fn schwarz_at(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let name = |j: usize| match s.tok(j) {
        Some(Tok::Var(f)) if single(sheet, f) => Some(f.clone()),
        _ => None,
    };
    match s.tok(k)? {
        Tok::Sym('⦃') => {
            let f = name(k + 1)?;
            let mut j = k + 2;
            // {f(x), x}
            let mut inner = None;
            if s.tok(j) == Some(&Tok::LParen) {
                let e = s.close(j)?;
                inner = Some(s.chars(s.end(j), s.start(e)).trim().to_string());
                j = e + 1;
            }
            let Some(Tok::Var(v)) = s.tok(j + 1) else { return None };
            let fits = s.tok(j) == Some(&Tok::Comma) && s.tok(j + 2) == Some(&Tok::Sym('⦄')) && !taken(sheet, v) && inner.is_none_or(|i| crate::views::unwritten(&i) == *v);
            fits.then(|| (schwarzian(&f, &crate::views::written(v)), j + 2))
        }
        Tok::Var(n) if n == "S" && !taken(sheet, "S") && s.tok(k + 1) == Some(&Tok::LParen) => {
            let f = name(k + 2)?;
            let e = (s.tok(k + 3) == Some(&Tok::RParen)).then_some(k + 3)?;
            if s.tok(e + 1) == Some(&Tok::LParen) {
                let to = s.close(e + 1)?;
                let args = s.arguments(e + 1, to);
                let [a] = args.as_slice() else { return None };
                return Some((schwarzian(&f, a), to));
            }
            Some((schwarzian(&f, "x"), e))
        }
        _ => None,
    }
}

/// 差分商。`at` は点の文で、同じ文が並ぶ所は微分で決める
fn divided(f: &str, at: &[String]) -> String {
    let name = crate::views::written(f);
    let (first, last) = (&at[0], &at[at.len() - 1]);
    if at.iter().all(|a| a == first) {
        let n = at.len() - 1;
        let factorial: u64 = (1..=n as u64).product();
        let value = format!("{name}{}({first})", "'".repeat(n));
        return if factorial == 1 { value } else { format!("(({value})/{factorial})") };
    }
    format!("(({}-{})/(({last})-({first})))", divided(f, &at[1..]), divided(f, &at[..at.len() - 1]))
}

/// 字句 `k` から、$f[a,b,\dots]$（$Df[v]$・$f'(p)[v]$ は向き）
fn divided_at(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let Tok::Var(f) = s.tok(k)? else { return None };
    let before = k.checked_sub(1).and_then(|j| s.tok(j));
    if !single(sheet, f) || s.tok(k + 1) != Some(&Tok::LBracket) || matches!(before, Some(Tok::Var(_) | Tok::Op(_) | Tok::Num(_)) if !matches!(before, Some(Tok::Num(_)))) {
        return None;
    }
    let e = s.close(k + 1)?;
    let mut at = s.arguments(k + 1, e);
    if !(2..=7).contains(&at.len()) || at.iter().any(|a| a.trim().is_empty()) {
        return None;
    }
    // 順番を替えても同じ値。同じ点を隣に集める
    let mut order: Vec<String> = Vec::new();
    for a in &at {
        if !order.contains(a) {
            order.push(a.clone());
        }
    }
    at.sort_by_key(|a| order.iter().position(|o| o == a));
    Some((divided(f, &at), e))
}

pub(super) fn replaced(line: &str, notes: &mut Vec<String>, note: impl Fn(usize) -> &'static str, mut find: impl FnMut(&Scan, usize) -> Option<(String, usize, usize)>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let mut any = false;
    while k < s.len_tokens() {
        match find(&s, k) {
            Some((text, to, which)) => {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&text);
                from = s.end(to);
                k = to + 1;
                any = true;
                let n = note(which);
                if !n.is_empty() && !notes.iter().any(|x| x == n) {
                    notes.push(n.into());
                }
            }
            None => k += 1,
        }
    }
    any.then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now: Option<String> = None;
    if line.contains("@diff(") {
        while let Some(t) = quotient(now.as_deref().unwrap_or(line), sheet, notes) {
            now = Some(t);
        }
    }
    let text = now.as_deref().unwrap_or(line);
    if maybe(text) {
        const NOTES: [&str; 2] = ["{f, x} は、シュワルツ微分 f‴/f′ − (3/2)(f″/f′)² と読みました", "f[a, b, …] は、差分商と読みました（区間の像は f([a, b])）"];
        let t = replaced(text, notes, |w| NOTES[w], |s, k| schwarz_at(s, k, sheet).map(|(t, e)| (t, e, 0)).or_else(|| divided_at(s, k, sheet).map(|(t, e)| (t, e, 1))));
        now = t.or(now);
    }
    Ok(now)
}

/// $f_x(1,2)$・$f_{xy}(x,y)$（$x$ は $f$ の行の引数の名前。$f_{\dots}$ を決めた行があれば、そちら）
pub(super) fn subscripts(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("_(") || !line.contains(")(") {
        return Ok(None);
    }
    Ok(replaced(line, notes, |_| "", |s, k| {
        let Tok::Var(f) = s.tok(k)? else { return None };
        let (args, _) = function(sheet, f).filter(|(a, _)| (2..=6).contains(&a.len()))?;
        (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then_some(())?;
        let e = s.close(k + 2)?;
        let by: Vec<String> = (k + 3..e).map(|j| if let Some(Tok::Var(v)) = s.tok(j) { args.contains(v).then(|| v.clone()) } else { None }).collect::<Option<_>>()?;
        (!by.is_empty() && s.tok(e + 1) == Some(&Tok::LParen)).then_some(())?;
        // f_(x)(…)= と決めた行
        let own = format!("{}_({})(", crate::views::written(f), by.join(""));
        if sheet.lines.iter().any(|l| l.starts_with(&own) && l.contains('=') && l.trim() != line.trim()) {
            return None;
        }
        let to = s.close(e + 1)?;
        let at = super::direction::components(&s.arguments(e + 1, to), args.len(), sheet)?;
        // 番号の付いた点 S_u(σ_i, τ_j)（リーマン和の接する小片など）は、書いた形のまま渡す（値は式の計算が同じに読み、分野ごとの見方は形で見分ける）
        if at.iter().any(|a| a.contains("_(")) {
            return None;
        }
        let names: Vec<String> = args.iter().map(|a| crate::views::written(a)).collect();
        let orders: String = by.iter().rev().map(|v| format!("@diff({}) ", crate::views::written(v))).collect();
        let body = format!("{orders}{}({})", crate::views::written(f), names.join(","));
        let same = at.iter().zip(&names).all(|(a, n)| a.trim() == n);
        let point: String = names.iter().zip(&at).map(|(n, a)| format!(",{n},{a}")).collect();
        Some((if same { format!("({body})") } else { format!("@at({body}{point})") }, to, 0))
    }))
}
