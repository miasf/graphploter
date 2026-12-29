//! 同じ微分の、ほかの書き方を、今ある書き方か定義の極限に直す（片側・偏・全・方向）。
//!
//! | 書き方 | 直した式 |
//! |---|---|
//! | $\partial^+f(a)$・$\frac{d^+f}{dx}(a)$・$\left(\frac{df}{dx}\right)_+(a)$ | $f'_+(a)$ |
//! | $f''_+(a)$・$D_+^2f(a)$・$D_+f'(a)$ | $\lim_{h\to0+}\frac{f'(a+h)-L}h$（$L$ は $f'_+(a)$。$D_+f'(a)$ では $f'(a)$） |
//! | $f'(a^+)$ | $\lim_{x\to a+}f'(x)$ |
//! | $\frac{\partial^+f}{\partial x}(a,b)$・$D^+_{(u,v)}f(a,b)$・$f'(p;v)$ | $\lim_{h\to0+}$ の差の商 |
//! | $D_xf(a,b)$・$D_4F(\dots)$・$\frac{\partial f}{\partial x}\big\vert_{(a,b)}$ | 点での偏微分 |
//! | $\left(\frac{\partial f}{\partial x}\right)_u$ | $u$ を止めた微分（[`super::held`]） |
//! | $df(p)(v)$・$Df(p)(v)$・$f'(p)(v)$ | 全微分に $v$ を入れた値（場合分けの境目・折れ目では、全微分できるかを確かめてから） |
//! | $\frac{\partial f}{\partial\mathbf v}(p)$・$(v\cdot\nabla)f(p)$・$D_uD_vf(p)$・$D_v^2f(p)$ | [`super::direction`] |
//! | $\lim\frac{F(p+tv)-F(p)}t$（$F$ はベクトル値） | 成分ごとの極限 |

use super::{direction, function, letter, limit_of, named, taken, with_definitions, Edge};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 替えた文と、終わりの字句
pub(super) type Hit = Result<Option<(String, usize)>, String>;

/// この段が読む形があるかもしれない文か（字の並びだけ）
pub(super) fn maybe(line: &str) -> bool {
    line.contains(")(") && line.contains('d') || ["@dirv(", "@ddir(", "(d^(", "@jacobianof("].iter().any(|w| line.contains(w))
}

fn sign(t: Option<&Tok>) -> Option<i32> {
    match t? {
        Tok::Plus => Some(1),
        Tok::Minus => Some(-1),
        _ => None,
    }
}

fn mark(side: i32) -> char {
    if side > 0 { '+' } else { '-' }
}

fn word(side: i32) -> &'static str {
    if side > 0 { "右" } else { "左" }
}

pub(super) fn tell(notes: &mut Vec<String>, note: String) {
    if !notes.contains(&note) {
        notes.push(note);
    }
}

/// 字句 `k` の括弧の中の引数と、閉じ括弧
pub(super) fn call(s: &Scan, k: usize) -> Option<(Vec<String>, usize)> {
    (s.tok(k) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(k)?;
    let args = s.arguments(k, end);
    args.iter().all(|a| !a.is_empty()).then_some((args, end))
}

/// 字句 `k` からの、括弧に入った符号 `(+)`・`(-)`: 側と、次の字句
fn signed(s: &Scan, k: usize) -> Option<(i32, usize)> {
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::RParen)).then_some(())?;
    Some((sign(s.tok(k + 1))?, k + 3))
}

/// 字句 `k` からの、肩か足の側の印 `^(+)`・`_(+)`
fn sided(s: &Scan, k: usize) -> Option<(i32, usize)> {
    matches!(s.tok(k), Some(Tok::Caret | Tok::Sub)).then(|| signed(s, k + 1))?
}

/// 微分の記号の $d$・$\partial$
fn delta(t: Option<&Tok>) -> bool {
    matches!(t, Some(Tok::Var(d)) if d == "d") || t == Some(&Tok::Sym('∂'))
}

/// 分数 $\frac{d^+f}{dx}$・$\frac{\partial f}{\partial\mathbf v}$ のままの形
struct Ratio {
    side: Option<i32>,
    name: Option<String>,
    by: String,
    end: usize,
}

fn ratio(s: &Scan, k: usize) -> Option<Ratio> {
    (s.tok(k) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::LParen) && delta(s.tok(k + 2))).then_some(())?;
    let end = s.close(k)?;
    let top = s.close(k + 1)?;
    let (side, j) = sided(s, k + 3).map_or((None, k + 3), |(d, j)| (Some(d), j));
    let name = match s.tok(j) {
        Some(Tok::Var(f)) if j + 1 == top => Some(f.clone()),
        _ if j == top => None,
        _ => return None,
    };
    let below = top + 2;
    let Some(Tok::Var(by)) = s.tok(below + 2) else { return None };
    (s.tok(top + 1) == Some(&Tok::Slash) && s.tok(below) == Some(&Tok::LParen) && delta(s.tok(below + 1)) && s.tok(below + 3) == Some(&Tok::RParen) && below + 4 == end).then(|| Ratio { side, name, by: by.clone(), end })
}

/// 続く微分・方向微分 `@diff(x) @diff(y) …`・`@dirv((1,2)) …` の後の字句。1 つも無ければ None
pub(super) fn operators(s: &Scan, from: usize, which: &[&str]) -> Option<usize> {
    let mut k = from;
    while matches!(s.tok(k), Some(Tok::Op(o)) if which.contains(&o.as_str())) {
        k = s.close(k + 1)? + 1;
    }
    (k > from).then_some(k)
}

/// 1 変数の関数の、片側の `order` 階の微分係数。`plain` なら、いちばん外だけが片側（$D_+f'(a)$）
fn one_sided(f: &str, order: usize, plain: bool, side: i32, a: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    let g = crate::views::written(f);
    if order == 1 {
        return Ok(format!("{g}_({})'({a})", mark(side)));
    }
    let primes = "'".repeat(order - 1);
    let shown = crate::expand::screen_name(f);
    let base = if plain {
        format!("{g}{primes}({a})")
    } else {
        // 1 つ前の階の、同じ側の微分係数。値が決まれば、数にしてから
        let mut value = format!("{g}({a})");
        for n in 1..order {
            let q = format!("(({g}{}(({a})+x)-({value}))/(x))", "'".repeat(n - 1));
            value = match with_definitions(sheet, || limit_of(&q, "0", side, sheet)) {
                Edge::At(t) => crate::exact::latex::to_engine(&t),
                // 点に決まっていない文字がある・この方法で決められない: 式のまま入れる
                Edge::Open(_) => {
                    let h = letter(sheet, &[a, &value]);
                    format!("(@lim({h},0,{side}) (({g}{}(({a})+{h})-({value}))/({h})))", "'".repeat(n - 1))
                }
                _ => return Err(format!("{shown} の{}からの {n} 階の微分係数が有限の値でないので、{order} 階の片側の微分係数は存在しません", word(side))),
            };
        }
        value
    };
    let h = letter(sheet, &[a, &base]);
    tell(notes, format!("{}からの {order} 階の微分係数（{shown}{} の差の商の、{}からの極限）で計算しました", word(side), ["", "′", "″", "‴"].get(order - 1).map_or_else(|| format!("^({})", order - 1), |p| p.to_string()), word(side)));
    super::remember(vec![f.into()]);
    Ok(format!("(@lim({h},0,{side}) (({g}{primes}(({a})+{h})-({base}))/({h})))"))
}

/// 差の商 $\frac{f(p+tv)-f(p)}t$ の、片側の極限
pub(super) fn along(f: &str, at: &[String], v: &[String], side: i32, sheet: &Sheet) -> String {
    let g = crate::views::written(f);
    let t = letter(sheet, &[&at.join(","), &v.join(",")]);
    let moved: Vec<String> = at.iter().zip(v).map(|(a, c)| match c.trim() {
        "0" => a.trim().to_string(),
        "1" => format!("({a})+{t}"),
        c => format!("({a})+{t}*({c})"),
    }).collect();
    let side = if side == 0 { String::new() } else { format!(",{side}") };
    format!("(@lim({t},0{side}) (({g}({})-{g}({}))/({t})))", moved.join(","), at.join(","))
}

/// 引数 `v` での、片側の偏微分（1 変数なら片側の微分係数）
fn partial_side(f: &str, v: &str, at: &[String], side: i32, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some((letters, _)) = function(sheet, f) else { return Ok(None) };
    if letters.len() == 1 {
        return if at.len() == 1 { one_sided(f, 1, false, side, &at[0], sheet, notes).map(Some) } else { Ok(None) };
    }
    let Some(at) = direction::components(at, letters.len(), sheet) else { return Ok(None) };
    let Some(i) = letters.iter().position(|l| l == v) else {
        return Err(format!("{} は {} の引数ではありません", crate::expand::screen_name(v), crate::expand::screen_name(f)));
    };
    let unit: Vec<String> = (0..letters.len()).map(|j| if i == j { "1" } else { "0" }.to_string()).collect();
    tell(notes, format!("{} についての、{}からの偏微分係数（差の商の極限）で計算しました", crate::expand::screen_name(v), word(side)));
    Ok(Some(along(f, &at, &unit, side, sheet)))
}

/// 片側の微分の書き方
fn one_side(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Hit {
    let single = |f: &str| function(sheet, f).is_some_and(|(a, _)| a.len() == 1);
    match s.tok(k) {
        Some(Tok::LParen) => {
            // (d^+f/dx)(a)・(d^+/dx)f(a)
            if let Some(r) = ratio(s, k) {
                let Some(side) = r.side else { return Ok(None) };
                let (f, open) = match (&r.name, s.tok(r.end + 1)) {
                    (Some(f), _) => (f.clone(), r.end + 1),
                    (None, Some(Tok::Var(f))) => (f.clone(), r.end + 2),
                    _ => return Ok(None),
                };
                let Some((at, end)) = call(s, open) else { return Ok(None) };
                return Ok(partial_side(&f, &r.by, &at, side, sheet, notes)?.map(|t| (t, end)));
            }
            // (d/dx f)_+(a)・(f')_+(a)
            let Some(e) = s.close(k) else { return Ok(None) };
            let Some((side, open)) = sided(s, e + 1) else { return Ok(None) };
            let Some((at, end)) = call(s, open) else { return Ok(None) };
            if let Some(j) = operators(s, k + 1, &["diff"]) {
                let Some(Tok::Var(f)) = s.tok(j).filter(|_| j + 1 == e) else { return Ok(None) };
                let vars = differentiated(s, k + 1, j);
                if single(f) && at.len() == 1 {
                    return Ok(Some((one_sided(f, vars.len(), false, side, &at[0], sheet, notes)?, end)));
                }
                let [v] = vars.as_slice() else { return Ok(None) };
                return Ok(partial_side(f, v, &at, side, sheet, notes)?.map(|t| (t, end)));
            }
            let Some(Tok::Var(f)) = s.tok(k + 1) else { return Ok(None) };
            let n = s.after_primes(k + 1) - k - 2;
            if n == 0 || k + 2 + n != e || !single(f) || at.len() != 1 {
                return Ok(None);
            }
            Ok(Some((one_sided(f, n, false, side, &at[0], sheet, notes)?, end)))
        }
        // (d^+f/dx)|_{x=a}
        Some(Tok::Op(o)) if o == "at" && s.tok(k + 1) == Some(&Tok::LParen) => {
            let Some(r) = ratio(s, k + 2) else { return Ok(None) };
            let (Some(side), Some(f), Some(end)) = (r.side, &r.name, s.close(k + 1)) else { return Ok(None) };
            let puts = &s.arguments(k + 1, end)[1..];
            let Some((letters, _)) = function(sheet, f) else { return Ok(None) };
            let find = |l: &String| puts.chunks(2).find(|p| crate::views::unwritten(p[0].trim()) == *l || letters.len() == 1).and_then(|p| p.get(1).cloned());
            let Some(at) = letters.iter().map(find).collect::<Option<Vec<_>>>() else { return Ok(None) };
            Ok(partial_side(f, &r.by, &at, side, sheet, notes)?.map(|t| (t, end)))
        }
        // ∂/∂x ^+ f(a,b)
        Some(Tok::Op(o)) if o == "diff" && s.tok(k + 1) == Some(&Tok::LParen) => {
            let Some(e) = s.close(k + 1) else { return Ok(None) };
            let Some((side, j)) = sided(s, e + 1) else { return Ok(None) };
            let v = s.arguments(k + 1, e);
            let [v] = v.as_slice() else { return Ok(None) };
            let (Some(Tok::Var(f)), Some((at, end))) = (s.tok(j), call(s, j + 1)) else { return Ok(None) };
            Ok(partial_side(f, &crate::views::unwritten(v.trim()), &at, side, sheet, notes)?.map(|t| (t, end)))
        }
        // ∂^+f(a)
        Some(Tok::Sym('∂')) => {
            let Some((side, j)) = sided(s, k + 1) else { return Ok(None) };
            let (Some(Tok::Var(f)), Some((at, end))) = (s.tok(j), call(s, j + 1)) else { return Ok(None) };
            if !single(f) || at.len() != 1 {
                return Ok(None);
            }
            Ok(Some((one_sided(f, 1, false, side, &at[0], sheet, notes)?, end)))
        }
        // D_+f'(a)・D_+^2f(a)
        Some(Tok::Var(d)) if d == "D" && !taken(sheet, "D") => {
            let Some((side, mut j)) = (s.tok(k + 1) == Some(&Tok::Sub)).then(|| signed(s, k + 2)).flatten() else { return Ok(None) };
            let mut n = 1;
            if s.tok(j) == Some(&Tok::Caret) {
                let Some((m, next)) = power(s, j) else { return Ok(None) };
                (n, j) = (m, next);
            }
            let Some(Tok::Var(f)) = s.tok(j).filter(|t| matches!(t, Tok::Var(f) if single(f))) else { return Ok(None) };
            let open = s.after_primes(j);
            let primes = open - j - 1;
            // D_+f(a) は [`super::sided`]
            if n + primes < 2 || n > 1 && primes > 0 {
                return Ok(None);
            }
            let Some((at, end)) = call(s, open).filter(|c| c.0.len() == 1) else { return Ok(None) };
            Ok(Some((one_sided(f, n + primes, primes > 0, side, &at[0], sheet, notes)?, end)))
        }
        Some(Tok::Var(f)) if single(f) => {
            // f''_+(a)（画面は f_(+)''(a) で送る）
            if let Some((side, j)) = (s.tok(k + 1) == Some(&Tok::Sub)).then(|| signed(s, k + 2)).flatten() {
                let open = s.after_primes(j - 1);
                let n = open - j;
                let Some((at, end)) = call(s, open).filter(|c| n > 1 && c.0.len() == 1) else { return Ok(None) };
                return Ok(Some((one_sided(f, n, false, side, &at[0], sheet, notes)?, end)));
            }
            // f'(a^+)
            let open = s.after_primes(k);
            let n = open - k - 1;
            let Some((_, end)) = call(s, open).filter(|c| n > 0 && c.0.len() == 1) else { return Ok(None) };
            if end < open + 6 || s.tok(end - 4) != Some(&Tok::Caret) {
                return Ok(None);
            }
            let Some((side, _)) = signed(s, end - 3) else { return Ok(None) };
            let a = s.chars(s.start(open + 1), s.start(end - 4)).trim().to_string();
            if n == 1 {
                return Ok(Some((format!("{}'(({a}){}0)", crate::views::written(f), mark(side)), end)));
            }
            let x = letter(sheet, &[&a]);
            tell(notes, format!("{} 階の導関数の、{}からの極限で計算しました", n, word(side)));
            Ok(Some((format!("(@lim({x},{a},{side}) ({}{}({x})))", crate::views::written(f), "'".repeat(n)), end)))
        }
        _ => Ok(None),
    }
}

/// 正の整数乗 `^(2)`・`^2` の回数と次の字句
fn power(s: &Scan, k: usize) -> Option<(usize, usize)> {
    let whole = |t: Option<&Tok>| if let Some(Tok::Num(n)) = t { (n.fract() == 0.0 && (1.0..=8.0).contains(n)).then_some(*n as usize) } else { None };
    (s.tok(k) == Some(&Tok::Caret)).then_some(())?;
    match whole(s.tok(k + 1)) {
        Some(n) => Some((n, k + 2)),
        None => whole(s.tok(k + 2)).filter(|_| s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen)).map(|n| (n, k + 4)),
    }
}

/// `@diff(x) @diff(y,2)` の文字（書いた順。回数だけ並べる）
fn differentiated(s: &Scan, from: usize, to: usize) -> Vec<String> {
    let (mut out, mut k) = (Vec::new(), from);
    while k < to {
        let Some(e) = s.close(k + 1) else { break };
        let a = s.arguments(k + 1, e);
        let n = a.get(1).and_then(|n| n.trim().parse::<usize>().ok()).unwrap_or(1);
        out.extend(std::iter::repeat_n(crate::views::unwritten(a[0].trim()), n));
        k = e + 1;
    }
    out
}

/// $D_3F(1,2,3,4)$: 3 番目からの引数での偏微分（2 番目までは、今までの道）。二面体群 $D_3$ と読まれる前に開く
pub(super) fn numbered(line: &str, sheet: &Sheet) -> Read {
    if !line.contains("D_") || taken(sheet, "D") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(d)) = s.tok(k) else { continue };
        let Some(i) = d.strip_prefix('D').and_then(|n| n.parse::<usize>().ok()).filter(|i| *i > 2 && !taken(sheet, d)) else { continue };
        let Some(Tok::Var(f)) = s.tok(k + 1) else { continue };
        let (Some((letters, _)), Some((at, end))) = (function(sheet, f).filter(|f| f.0.len() > 1), call(&s, k + 2)) else { continue };
        let Some(v) = letters.get(i - 1) else {
            return Err(format!("{} は {} 変数の関数なので、{i} 番目の引数はありません", crate::expand::screen_name(f), letters.len()));
        };
        if at.len() != letters.len() {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&named::opened(&format!("@diff({}) {}", crate::views::written(v), crate::views::written(f)), &at, sheet)?);
        from = s.end(end);
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}

/// 点での関数行列式 $\frac{\partial(F_1,F_2)}{\partial(x,y)}(1,2)$。成分は、ベクトル値の関数の $F_1$ か、関数の名前。
/// $F$ の引数のほうが多ければ、残りの引数を止めた偏微分の小行列式（点は $F$ の点。点を書かなければ、引数の文字のまま）。
/// 点は、括弧でくくった後ろ $\left(\frac{\partial(F_1,F_2)}{\partial(x,y)}\right)(1,2)$・縦棒の下にも書ける
fn jacobian(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    match s.tok(k)? {
        Tok::Op(o) if o == "restrict" && s.tok(k + 2) == Some(&Tok::Op("det".into())) => {
            let end = s.close(k + 1)?;
            let [what, p] = &s.arguments(k + 1, end)[..] else { return None };
            let inner = Scan::new(&format!("{what}{p}"))?;
            let (text, to) = determinant_at(&inner, 0, sheet)?;
            (to + 1 == inner.len_tokens()).then_some((text, end))
        }
        Tok::LParen if s.tok(k + 1) == Some(&Tok::Op("det".into())) && s.tok(s.close(k)? + 1) == Some(&Tok::LParen) => {
            let end = s.close(k)?;
            (s.close(k + 2)? + 1 == end).then_some(())?;
            let to = s.close(end + 1)?;
            let inner = Scan::new(&format!("{}{}", s.chars(s.start(k + 1), s.end(end - 1)), s.chars(s.start(end + 1), s.end(to))))?;
            Some((determinant_at(&inner, 0, sheet)?.0, to))
        }
        _ => determinant_at(s, k, sheet),
    }
}

fn determinant_at(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::Op("det".into())) && s.tok(k + 2) == Some(&Tok::Op("jacobianof".into()))).then_some(())?;
    let end = s.close(k + 1)?;
    let inner = s.close(k + 3).filter(|e| e + 1 == end)?;
    let args = s.arguments(k + 3, inner);
    let (tops, vars) = args.split_first()?;
    let vars: Vec<String> = vars.iter().map(|v| crate::views::unwritten(v.trim())).collect();
    let tops = direction::listed(tops, vars.len())?;
    let mut own: Option<Vec<String>> = None;
    let rows = tops.iter().map(|t| {
        // F_1 は、字句 1 つか F_(1)
        let name = Scan::new(t)?;
        let Tok::Var(n) = name.tok(0)? else { return None };
        let n = &match (name.len_tokens(), name.tok(3)) {
            (1, _) => n.clone(),
            (5, Some(Tok::Num(i))) if name.tok(1) == Some(&Tok::Sub) && i.fract() == 0.0 => format!("{n}{i}"),
            _ => return None,
        };
        let body = match function(sheet, n) {
            Some((l, r)) => (l, r),
            // F_1 は F の 1 番目の成分
            None => {
                let i = n.find(|c: char| c.is_ascii_digit())?;
                let (l, r) = function(sheet, n[..i].trim_end_matches('_'))?;
                let r = Scan::new(&r)?;
                let parts = (r.tok(0) == Some(&Tok::LParen) && r.close(0) == Some(r.len_tokens() - 1)).then(|| r.arguments(0, r.len_tokens() - 1)).filter(|p| p.len() > 1)?;
                (l, parts.get(n[i..].parse::<usize>().ok()?.checked_sub(1)?)?.clone())
            }
        };
        // どの成分も、同じ引数の関数
        (vars.iter().all(|v| body.0.contains(v)) && own.as_ref().is_none_or(|o| *o == body.0)).then_some(())?;
        own = Some(body.0);
        let body = body.1;
        Some(vars.iter().map(|v| Some(format!("(@diff({}) ({body}))", crate::views::written(v)))).collect::<Vec<_>>())
    }).collect::<Option<Vec<_>>>()?;
    let own = own?;
    let value = super::held::determinant(&rows)?;
    let Some((at, to)) = call(s, end + 1) else {
        // 引数の数が同じなら、今までの道（x(u,v)=… と決めた ∂(x,y)/∂(u,v) の x は、座標の文字と混ざるので、ここで開く。r・θ がスライダーなら、その値で比べる今までの道）
        let coordinate = !vars.iter().any(|v| sheet.params.contains_key(v)) && tops.iter().any(|t| matches!(t.trim(), "x" | "y" | "z"));
        return (own.len() > vars.len() || coordinate).then(|| (format!("({value})"), end));
    };
    let at = direction::components(&at, own.len(), sheet)?;
    let puts: String = own.iter().zip(&at).map(|(v, a)| format!(",{},{a}", crate::views::written(v))).collect();
    Some((format!(" @at({value}{puts}) "), to))
}

/// 等式の中の、場合分けのある関数の点での方向微分 $D_vf(0,0)$ を、定義の極限に（厳密に比べられるように）
fn defined(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::Op("at".into())) && s.outside(|t| *t == Tok::Rel(Rel::Eq))).then_some(())?;
    let end = s.close(k + 1)?;
    let j = operators(s, k + 2, &["dirv", "ddir"]).filter(|j| s.close(k + 3) == Some(j - 1))?;
    let Some(Tok::Var(f)) = s.tok(j) else { return None };
    let (letters, right) = function(sheet, f)?;
    (right.contains("@cases") && s.tok(j + 1) == Some(&Tok::Comma)).then_some(())?;
    let args = s.arguments(k + 1, end);
    let at: Vec<String> = args[1..].chunks(2).filter_map(|p| p.get(1).cloned()).collect();
    let v = s.arguments(k + 3, j - 1);
    let v = point(v.first()?, letters.len(), sheet)?;
    (at.len() == letters.len()).then_some(())?;
    let t = along(f, &at, &v, 0, sheet);
    let long = v.iter().map(|c| format!("({c})^(2)")).collect::<Vec<_>>().join("+");
    Some((if s.tok(k + 2) == Some(&Tok::Op("ddir".into())) { format!("({t}/(sqrt({long})))") } else { t }, end))
}

/// 点の文が、数の組か、組と決めた名前なら、その成分
fn point(text: &str, n: usize, sheet: &Sheet) -> Option<Vec<String>> {
    let one = [text.to_string()];
    direction::listed(text, n).or_else(|| direction::components(&one, n, sheet).filter(|_| n > 1))
}

/// 点での偏微分・方向微分の、ほかの書き方
fn at_point(s: &Scan, k: usize, sheet: &Sheet, _: &mut Vec<String>) -> Hit {
    match s.tok(k) {
        // (∂f/∂x)_{(1,2)}・∂f/∂x|_{(1,2)}・D_v f|_{(1,2)}
        Some(Tok::Op(o)) if (o == "falling" || o == "restrict") && s.tok(k + 1) == Some(&Tok::LParen) => {
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let ([what, p], Some(j)) = (args.as_slice(), operators(s, k + 2, &["diff", "dirv", "ddir"])) else { return Ok(None) };
            let Some(Tok::Var(f)) = s.tok(j).filter(|_| s.tok(j + 1) == Some(&Tok::Comma)) else { return Ok(None) };
            let Some(at) = function(sheet, f).filter(|f| f.0.len() > 1).and_then(|(l, _)| point(p, l.len(), sheet)) else { return Ok(None) };
            if operators(s, k + 2, &["diff"]) == Some(j) {
                return Ok(Some((named::opened(what, &at, sheet)?, end)));
            }
            if at.len() > 3 {
                return Ok(None);
            }
            let puts: String = ["x", "y", "z"].iter().zip(&at).map(|(l, a)| format!(",{l},{a}")).collect();
            Ok(Some((format!(" @at({}{puts}) ", what.trim()), end)))
        }
        // D_xf(1,2)・D_{xy}f(1,2)
        Some(Tok::Var(d)) if d == "D" && !taken(sheet, "D") && s.tok(k + 1) == Some(&Tok::Sub) => {
            let Some(e) = s.close(k + 2) else { return Ok(None) };
            let Some(Tok::Var(f)) = s.tok(e + 1) else { return Ok(None) };
            let (Some((letters, _)), Some((at, end))) = (function(sheet, f).filter(|f| f.0.len() > 1), call(s, e + 2)) else { return Ok(None) };
            let by: Option<Vec<String>> = (k + 3..e).map(|j| if let Some(Tok::Var(v)) = s.tok(j) { (letters.contains(v) && !direction::vector(sheet, v)).then(|| v.clone()) } else { None }).collect();
            let (Some(by), Some(at)) = (by.filter(|b| !b.is_empty()), direction::components(&at, letters.len(), sheet)) else { return Ok(None) };
            let what: String = by.iter().rev().map(|v| format!("@diff({}) ", crate::views::written(v))).collect();
            Ok(Some((named::opened(&format!("{what}{}", crate::views::written(f)), &at, sheet)?, end)))
        }
        _ => Ok(None),
    }
}

/// 括弧の外の `sep` で分ける
fn split(text: &str, sep: char) -> Vec<String> {
    let (mut out, mut depth) = (vec![String::new()], 0i32);
    for c in text.chars() {
        depth += i32::from(matches!(c, '(' | '[' | '⟦' | '⦃')) - i32::from(matches!(c, ')' | ']' | '⟧' | '⦄'));
        if c == sep && depth == 0 {
            out.push(String::new());
        } else if let Some(t) = out.last_mut() {
            t.push(c);
        }
    }
    out
}

/// 全微分 $df_p$ に `v` を入れた値。境目・折れ目の点では、$\frac{\lvert f(p+h)-f(p)-Lh\rvert}{\lvert h\rvert}\to0$ を確かめてから
fn total_value(f: &str, p: &[String], v: &[String], sheet: &Sheet) -> Result<Option<String>, String> {
    let Some((letters, _)) = function(sheet, f) else { return Ok(None) };
    let (n, shown) = (letters.len(), crate::expand::screen_name(f));
    if n == 1 {
        let ([a], [v]) = (p, v) else { return Ok(None) };
        return Ok(Some(format!("({}'({a})*({v}))", crate::views::written(f))));
    }
    let given = |t: &[String]| if let [one] = t { point(one, n, sheet) } else { (t.len() == n).then(|| t.to_vec()) };
    let Some(at) = given(p) else { return Err(format!("{shown} は {n} 変数の関数なので、点は {n} つの成分で書いてください")) };
    let Some(v) = given(v) else { return Err(format!("{shown} の微分に入れるベクトルは、{n} つの成分で書いてください")) };
    super::remember(vec![f.into()]);
    let missing = |e: String| if e.contains("存在しません") { e } else { format!("{e}。この点での全微分は存在しません") };
    let Some(m) = super::whole::constant(f, &at, true, sheet).map_err(missing)? else {
        return if n <= 3 { direction::value(f, &at, &[format!("({})", v.join(","))], sheet) } else { Ok(None) };
    };
    let rows: Vec<String> = split(m.trim().trim_start_matches('⟦').trim_end_matches('⟧'), ';')
        .iter()
        .map(|r| split(r, ',').iter().zip(&v).filter(|(c, _)| c.trim() != "0").map(|(c, v)| format!("({c})*({v})")).collect::<Vec<_>>().join("+"))
        .map(|r| if r.is_empty() { "0".into() } else { r })
        .collect();
    Ok(Some(format!("({})", rows.join(","))))
}

/// $df(p)(v)$ と、場合分けの境目・折れ目の点か、値がベクトルの $Df(p)[v]$（$df_p(v)$・$f'(p)(v)$・$Df(p)(v)$ は、先に [`crate::generic::maps`] が読む）
fn total(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Hit {
    let Some(Tok::Var(d)) = s.tok(k).filter(|t| matches!(t, Tok::Var(d) if (d == "d" || d == "D") && !taken(sheet, d))) else { return Ok(None) };
    let Some(Tok::Var(f)) = s.tok(k + 1) else { return Ok(None) };
    let Some((letters, right)) = function(sheet, f) else { return Ok(None) };
    let Some((p, e)) = call(s, k + 2) else { return Ok(None) };
    let bracket = d == "D";
    let slot = if bracket { direction::slots(s, e + 1).filter(|v| v.0.len() == 1) } else { call(s, e + 1) };
    let Some((v, end)) = slot else { return Ok(None) };
    if bracket {
        let n = letters.len();
        let Some(at) = direction::components(&p, n, sheet).filter(|_| n > 1) else { return Ok(None) };
        let vector = Scan::new(&right).is_some_and(|r| r.tok(0) == Some(&Tok::LParen) && r.close(0) == Some(r.len_tokens() - 1) && r.arguments(0, r.len_tokens() - 1).len() > 1);
        let broken = !matches!(super::point::partials(f, &at, sheet), Ok(None));
        // 全微分できない点でも、v の向きの極限があればその値（ガトー微分）。今までの読みのまま
        let gateaux = || point(&v[0], n, sheet).is_some_and(|v| with_definitions(sheet, || super::number(&along(f, &at, &v, 0, sheet), sheet)).is_some());
        if !vector && !broken || broken && gateaux() {
            return Ok(None);
        }
    }
    let Some(t) = total_value(f, &p, &v, sheet)? else { return Ok(None) };
    tell(notes, format!("{} の全微分に、ベクトルを入れた値と読みました", crate::expand::screen_name(f)));
    Ok(Some((t, end)))
}

/// 向きの文: 決めたベクトルの名前か、書いたままの組
fn heading(text: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text.trim())?;
    match s.tok(0)? {
        Tok::Var(v) if s.len_tokens() == 1 && direction::vector(sheet, v) => Some(crate::views::written(v)),
        Tok::LParen if s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() > 1 => Some(text.trim().to_string()),
        _ => None,
    }
}

/// 字句 `k` から続く方向微分 $D_u$・$D_v^2$・$D_v(D_vf)$: 向き（書いた順）・関数・点・終わり
fn chained(s: &Scan, k: usize, sheet: &Sheet) -> Option<(Vec<String>, String, Option<Vec<String>>, usize)> {
    let (mut dirs, mut j) = (Vec::new(), k);
    while matches!(s.tok(j), Some(Tok::Var(d)) if d == "D") && s.tok(j + 1) == Some(&Tok::Sub) {
        let e = s.close(j + 2)?;
        let v = heading(&s.chars(s.end(j + 2), s.start(e)), sheet)?;
        j = e + 1;
        let n = power(s, j).map_or(1, |(n, next)| {
            j = next;
            n
        });
        dirs.extend(std::iter::repeat_n(v, n));
    }
    if dirs.is_empty() {
        return None;
    }
    if s.tok(j) == Some(&Tok::LParen) {
        let e = s.close(j)?;
        let (more, f, at, end) = chained(s, j + 1, sheet)?;
        (at.is_none() && end + 1 == e).then_some(())?;
        dirs.extend(more);
        let (at, end) = call(s, e + 1)?;
        return Some((dirs, f, Some(at), end));
    }
    let Some(Tok::Var(f)) = s.tok(j) else { return None };
    function(sheet, f).filter(|f| f.0.len() > 1)?;
    Some(match call(s, j + 1) {
        Some((at, end)) => (dirs, f.clone(), Some(at), end),
        None => (dirs, f.clone(), None, j),
    })
}

/// 方向微分のほかの書き方
fn toward(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Hit {
    match s.tok(k) {
        Some(Tok::LParen) => {
            // ∂f/∂𝐯 (p)
            if let Some(Ratio { side: None, name: Some(f), by, end }) = ratio(s, k) {
                let Some((at, end)) = call(s, end + 1).filter(|_| direction::vector(sheet, &by)) else { return Ok(None) };
                return Ok(direction::value(&f, &at, &[crate::views::written(&by)], sheet)?.map(|t| (t, end)));
            }
            // (v·∇)f(p)
            let Some(e) = s.close(k) else { return Ok(None) };
            if e < k + 4 || !matches!(s.tok(e - 1), Some(Tok::Op(o)) if o == "grad") || s.tok(e - 2) != Some(&Tok::Star) {
                return Ok(None);
            }
            let Some(v) = heading(&s.chars(s.start(k + 1), s.start(e - 2)), sheet) else { return Ok(None) };
            let (n, j) = power(s, e + 1).unwrap_or((1, e + 1));
            let (Some(Tok::Var(f)), Some((at, end))) = (s.tok(j), call(s, j + 1)) else { return Ok(None) };
            Ok(direction::value(f, &at, &vec![v; n], sheet)?.map(|t| (t, end)))
        }
        Some(Tok::Var(d)) if d == "D" && !taken(sheet, "D") => {
            // D_v^+f(p)
            if s.tok(k + 1) == Some(&Tok::Sub) {
                let hit = (|| {
                    let e = s.close(k + 2)?;
                    let (side, j) = (s.tok(e + 1) == Some(&Tok::Caret)).then(|| signed(s, e + 2)).flatten()?;
                    let Some(Tok::Var(f)) = s.tok(j) else { return None };
                    let n = function(sheet, f)?.0.len();
                    let v = point(&s.chars(s.end(k + 2), s.start(e)), n, sheet)?;
                    let (at, end) = call(s, j + 1)?;
                    Some((along(f, &direction::components(&at, n, sheet)?, &v, side, sheet), end, side))
                })();
                if let Some((t, end, side)) = hit {
                    tell(notes, format!("{}からの方向微分（差の商の極限。向きの長さでは割りません）で計算しました", word(side)));
                    return Ok(Some((t, end)));
                }
            }
            let Some((dirs, f, Some(at), end)) = chained(s, k, sheet).filter(|c| c.0.len() > 1) else { return Ok(None) };
            Ok(direction::value(&f, &at, &dirs, sheet)?.map(|t| (t, end)))
        }
        // f'(p;v)
        Some(Tok::Var(f)) if s.tok(k + 1) == Some(&Tok::Prime) && s.tok(k + 2) == Some(&Tok::LParen) => {
            let (Some((letters, _)), Some(end)) = (function(sheet, f), s.close(k + 2)) else { return Ok(None) };
            let mut depth = 0i32;
            let cut = (k + 3..end).find(|&j| {
                depth += i32::from(s.tok(j) == Some(&Tok::LParen)) - i32::from(s.tok(j) == Some(&Tok::RParen));
                depth == 0 && s.tok(j) == Some(&Tok::Semi)
            });
            let Some(cut) = cut else { return Ok(None) };
            let n = letters.len();
            let read = |a: usize, b: usize| {
                let t = s.chars(a, b).trim().to_string();
                if n == 1 { Some(vec![t]) } else { point(&t, n, sheet).or_else(|| Some(split(&t, ',')).filter(|v| v.len() == n)) }
            };
            let (Some(at), Some(v)) = (read(s.end(k + 2), s.start(cut)), read(s.end(cut), s.start(end))) else {
                return Err(format!("{0}′(p; v) の点 p と向き v は、{n} つの成分で書いてください", crate::expand::screen_name(f)));
            };
            tell(notes, format!("{0}′(p; v) は、点 p から v の向きへの方向微分 lim_(t→0+) ({0}(p+tv) − {0}(p))/t と読みました", crate::expand::screen_name(f)));
            Ok(Some((along(f, &at, &v, 1, sheet), end)))
        }
        _ => Ok(None),
    }
}

/// 式の文の中の名前 `letters` を `args` に
fn put(body: &str, letters: &[String], args: &[String]) -> Option<String> {
    let s = Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(i) = letters.iter().position(|l| l == v) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", args[i]));
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// ベクトル値の関数の差の商の極限を、成分ごとに。中身が、関数の値の和・差を数で割ったものだけのとき
fn vector_limit(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    matches!(s.tok(k), Some(Tok::Op(o)) if o == "lim").then_some(())?;
    let close = s.close(k + 1)?;
    let (open, end) = (close + 1, s.close(close + 1)?);
    (s.tok(open) == Some(&Tok::LParen)).then_some(())?;
    // 行の全体か、等式の片側
    let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
    (edge(k.checked_sub(1).and_then(|j| s.tok(j))) && edge(s.tok(end + 1))).then_some(())?;
    let parts = |f: &str| -> Option<(Vec<String>, Vec<String>)> {
        let (letters, right) = function(sheet, f)?;
        let r = Scan::new(&right)?;
        let v = (r.tok(0) == Some(&Tok::LParen) && r.close(0) == Some(r.len_tokens() - 1)).then(|| r.arguments(0, r.len_tokens() - 1))?;
        (v.len() > 1).then_some((letters, v))
    };
    // 上: 値の和と差。下: 1 つの数の式
    let top = open + 1;
    let top_end = s.close(top).filter(|_| s.tok(top) == Some(&Tok::LParen))?;
    (s.tok(top_end + 1) == Some(&Tok::Slash) && s.tok(top_end + 2) == Some(&Tok::LParen) && s.close(top_end + 2) == Some(end - 1)).then_some(())?;
    let (mut j, mut size, mut calls) = (top + 1, 0, Vec::new());
    while j < top_end {
        if matches!(s.tok(j), Some(Tok::Plus | Tok::Minus)) {
            j += 1;
        }
        let Some(Tok::Var(f)) = s.tok(j) else { return None };
        let (letters, v) = parts(f)?;
        let (args, e) = call(s, j + 1)?;
        let args = direction::components(&args, letters.len(), sheet)?;
        (size == 0 || size == v.len()).then_some(())?;
        size = v.len();
        calls.push((j, e, letters, v, args));
        j = e + 1;
    }
    (size > 1).then_some(())?;
    let one = |i: usize| -> Option<String> {
        let (mut out, mut from) = (s.chars(s.start(k), s.start(top + 1)), s.start(top + 1));
        for (a, e, letters, v, args) in &calls {
            out.push_str(&s.chars(from, s.start(*a)));
            out.push_str(&format!("({})", put(&v[i], letters, args)?));
            from = s.end(*e);
        }
        Some(out + &s.chars(from, s.end(end)))
    };
    Some((format!("({})", (0..size).map(|i| one(i).map(|t| format!("({t})"))).collect::<Option<Vec<_>>>()?.join(",")), end))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = super::squeeze::read(line, sheet, notes)? {
        return Ok(Some(t));
    }
    // 閉じ括弧の後の `_` は、字句にならない
    let line = &line.replace(")_(+)(", ")^(+)(").replace(")_(-)(", ")^(-)(");
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 名前が 1 つも決めた関数でなければ、読む形は無い（F_1 は F の成分・(∂/∂p 式)_q は式のまま）
    if !line.contains("(@diff(") && !line.contains("@jacobianof(") && !s.names().iter().any(|n| function(sheet, n).is_some()) {
        return Ok(None);
    }
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let mut plain = false;
    while k < s.len_tokens() {
        let mut hit = one_side(&s, k, sheet, notes)?;
        if hit.is_none() {
            hit = at_point(&s, k, sheet, notes)?;
        }
        if hit.is_none() {
            hit = super::held::read(&s, k, sheet, notes)?;
            plain |= hit.is_some();
        }
        if hit.is_none() {
            hit = total(&s, k, sheet, notes)?;
        }
        if hit.is_none() {
            hit = toward(&s, k, sheet, notes)?;
        }
        let Some((text, to)) = hit.or_else(|| vector_limit(&s, k, sheet)).or_else(|| jacobian(&s, k, sheet)).or_else(|| defined(&s, k, sheet)) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        // 続く因子との積。式の括弧 (…)(…) が、点を入れる形に読まれないように
        if matches!(s.tok(to + 1), Some(Tok::Var(_) | Tok::Num(_) | Tok::Func(_) | Tok::Const(_) | Tok::LParen | Tok::Op(_))) {
            out.push('*');
        }
        from = s.end(to);
        k = to + 1;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    super::remember(super::slope::names(line, sheet));
    // 止める文字を書いた等式は、図でなく、どの点でも成り立つかを答える
    let alone = !line.contains('=') && !s.names().iter().any(|n| function(sheet, n).is_some());
    if plain && (alone || line.contains('=')) && !matches!(line.split_once('=').map(|p| p.0.trim()), Some("x" | "y" | "z")) {
        if let Ok(t) = super::formula::row(&out, Default::default(), sheet, "式のまま計算すると", notes) {
            return Ok(Some(t));
        }
    }
    Ok(Some(out))
}
