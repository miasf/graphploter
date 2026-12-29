//! 微分の演算子の、頭の書き方の別名。どれも**定義の式**か、ほかの段がもう読む形に開く。
//!
//! | 書き方 | 開いた式 |
//! |---|---|
//! | $D_tf$（$f$ の行に引数 $t$ がある） | $\frac{\partial f}{\partial t}$ |
//! | $D^nx^2$（$n$ は書いた整数） | $\frac{d^n}{dx^n}x^2$ |
//! | $D^*f(a)(v)$（余微分） | $Df(a)^{\mathsf T}v$（1 変数なら $f'(a)\,v$） |
//! | $S_f(x)$・$(Sf)(x)$・$S(e^x)$・$(f,x)$・$\{f;x\}$、決めていない $S$ の $S(f)(x)=2$ | シュワルツ微分の式 |
//! | $H(2)$ | 段の関数の値 |
//!
//! どれも、前は誤りだった形だけを受ける（$(e^x,x)$ のように、ほかの意味で読める形は触らない）。頭の文字を自分で決めた一覧では、何もしない

use super::ratio::{body_end, replaced, schwarzian, schwarzian_of, single};
use super::{function, taken};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

const SCHWARZ: &str = "シュワルツ微分 f‴/f′ − (3/2)(f″/f′)² と読みました";
const NOTES: [&str; 6] = ["", SCHWARZ, "D* は、余微分（導関数の転置を掛ける）と読みました", "D_t は、t での偏微分と読みました", "D^n は、n 回の微分と読みました", "定義の無い H・θ は、ヘヴィサイドの階段関数（x < 0 で 0、x > 0 で 1）と読みました"];

/// 読む形があるかもしれない文か（字の並びだけ。D のある行は、呼ぶ側がもう見ている）
pub(super) fn maybe(line: &str) -> bool {
    line.contains('S') || line.contains("H(") || line.contains("@int(") && line.contains("theta") || pair(line)
}

/// `f,x)`・`f∣x⦄`: 1 文字の後にすぐ閉じる並び
fn pair(line: &str) -> bool {
    let c: Vec<char> = line.chars().collect();
    c.windows(3).any(|w| matches!(w[0], ',' | '∣') && w[1].is_ascii_lowercase() && matches!(w[2], ')' | '⦄'))
}

fn is(s: &Scan, k: usize, name: &str) -> bool {
    matches!(s.tok(k), Some(Tok::Var(v)) if v == name)
}

/// 組か集合の成分の式。値が数の関数なら None
pub(super) fn parts(right: &str) -> Option<Vec<String>> {
    let s = Scan::new(right.trim())?;
    let last = s.len_tokens().checked_sub(1)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last)).then(|| s.arguments(0, last)).filter(|v| v.len() > 1)
}

/// 余微分 $D^*f(a)(v)$
fn adjoint(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let star = is(s, k, "D") && s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4);
    if !star || !matches!(s.chars(s.start(k + 3), s.end(k + 3)).trim(), "∗" | "*") {
        return None;
    }
    let Tok::Var(f) = s.tok(k + 5)? else { return None };
    let (letters, right) = function(sheet, f)?;
    let open = (s.tok(k + 6) == Some(&Tok::LParen)).then_some(k + 6)?;
    let end = s.close(open)?;
    let last = (s.tok(end + 1) == Some(&Tok::LParen)).then(|| s.close(end + 1))??;
    let at = super::direction::components(&s.arguments(open, end), letters.len(), sheet)?;
    let values = parts(&right).unwrap_or_else(|| vec![right.clone()]);
    let v = super::direction::components(&s.arguments(end + 1, last), values.len(), sheet)?;
    if let ([a], [_]) = (at.as_slice(), values.as_slice()) {
        return Some((format!("({}'({a})*({}))", crate::views::written(f), v[0]), last));
    }
    let point: String = letters.iter().zip(&at).map(|(l, a)| format!(",{},{a}", crate::views::written(l))).collect();
    let row = |l: &String| {
        let sum: Vec<String> = values.iter().zip(&v).map(|(g, w)| format!("({w})*@at((@diff({}) ({g})){point})", crate::views::written(l))).collect();
        format!("({})", sum.join("+"))
    };
    let all: Vec<String> = letters.iter().map(row).collect();
    Some((if all.len() == 1 { all[0].clone() } else { format!("({})", all.join(",")) }, last))
}

/// $D_tf$・$D_tf(x,t)$
fn in_time(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let head = is(s, k, "D") && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && is(s, k + 3, "t") && s.tok(k + 4) == Some(&Tok::RParen);
    let Tok::Var(f) = s.tok(k + 5).filter(|_| head && !taken(sheet, "t"))? else { return None };
    let (letters, _) = function(sheet, f).filter(|(l, _)| l.len() > 1 && l.iter().any(|l| l == "t"))?;
    let call = if s.tok(k + 6) == Some(&Tok::LParen) { String::new() } else { format!("({})", letters.join(",")) };
    Some((format!("@diff(t) {}{call}", crate::views::written(f)), k + 5))
}

/// $D^2x^3$: 決めた関数でも括弧でもない式の、整数回の微分
fn power(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let Some(Tok::Num(n)) = s.tok(k + 3).filter(|_| is(s, k, "D") && s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4)) else { return None };
    if n.fract() != 0.0 || !(1.0..=8.0).contains(n) {
        return None;
    }
    match s.tok(k + 5)? {
        Tok::Num(_) => {}
        Tok::Var(v) if function(sheet, v).is_none() && !matches!(v.as_str(), "delta" | "H" | "D") => {}
        _ => return None,
    }
    let end = body_end(s, k + 5);
    let body = s.chars(s.start(k + 5), s.end(end.checked_sub(1)?));
    let free: Vec<String> = Scan::new(&body)?.names().into_iter().filter(|v| !taken(sheet, v)).collect();
    let [v] = free.as_slice() else { return None };
    Some((format!("(@diff({v},{n}) ({body}))"), end - 1))
}

/// 決めていない $S$ の、シュワルツ微分の書き方
fn schwarz(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let named = |j: usize| match s.tok(j) {
        Some(Tok::Var(f)) if single(sheet, f) => Some(f.clone()),
        _ => None,
    };
    let letter = |j: usize| match s.tok(j) {
        Some(Tok::Var(v)) if !taken(sheet, v) && v.chars().count() == 1 => Some(v.clone()),
        _ => None,
    };
    let point = |j: usize| -> Option<(String, usize)> {
        let e = (s.tok(j) == Some(&Tok::LParen)).then(|| s.close(j))??;
        let [a] = s.arguments(j, e).try_into().ok()?;
        Some((a, e))
    };
    match s.tok(k)? {
        // {f; x} は、縦の棒で届く
        Tok::Sym('⦃') if s.tok(k + 2) == Some(&Tok::Sym('∣')) && s.tok(k + 4) == Some(&Tok::Sym('⦄')) => Some((schwarzian(&named(k + 1)?, &letter(k + 3)?), k + 4)),
        Tok::LParen => {
            // 組 (f, x) の f は、呼び出していない関数の名前（関数の引数・命令の引数の中は除く）
            let alone = k == 0 || !matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Prime | Tok::RParen | Tok::Caret | Tok::Sub));
            // \sum_{f(x)=0} の添字 @sumset((f,x); …) は、組ではない
            let index = s.tok(k + 5) == Some(&Tok::Semi) && k > 1 && matches!(s.tok(k - 2), Some(Tok::Op(_)));
            if alone && !index && s.tok(k + 2) == Some(&Tok::Comma) && s.tok(k + 4) == Some(&Tok::RParen) {
                return Some((schwarzian(&named(k + 1)?, &letter(k + 3)?), k + 4));
            }
            // (Sf)(x)
            let head = is(s, k + 1, "S") && s.tok(k + 3) == Some(&Tok::RParen) && !taken(sheet, "S");
            let f = named(k + 2).filter(|_| head)?;
            let (a, e) = point(k + 4)?;
            Some((schwarzian(&f, &a), e))
        }
        Tok::Var(n) if n == "S" && !taken(sheet, "S") => {
            // S_f(x)
            if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen) {
                let f = named(k + 3)?;
                return Some(point(k + 5).map_or_else(|| (schwarzian(&f, "x"), k + 4), |(a, e)| (schwarzian(&f, &a), e)));
            }
            // S(e^x): 式のまま。文字 1 つ・1 次式の S(x) は、決め忘れた関数かもしれないので読まない
            let (body, e) = point(k + 1)?;
            let b = Scan::new(&body)?;
            let shaped = (0..b.len_tokens()).any(|j| matches!(b.tok(j), Some(Tok::Func(_) | Tok::Caret | Tok::Slash)));
            let free: Vec<String> = b.names().into_iter().filter(|v| !taken(sheet, v)).collect();
            let [v] = free.as_slice() else { return None };
            (shaped && s.tok(e + 1) != Some(&Tok::LParen)).then(|| (schwarzian_of(&body, v), e))
        }
        _ => None,
    }
}

/// $H(2)$ だけの式（等式 $H(0)=2$ は、決める行かもしれないので読まない）
fn step(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    if !is(s, k, "H") || taken(sheet, "H") || s.tok(k + 1) != Some(&Tok::LParen) || s.outside(|t| matches!(t, Tok::Rel(_))) {
        return None;
    }
    let e = s.close(k + 1)?;
    let [a] = s.arguments(k + 1, e).try_into().ok()?;
    let value = super::with_definitions(sheet, || super::number(&a, sheet))?;
    (!value.is_zero()).then(|| (format!("heaviside({a})"), e))
}

/// 積分 $\int\dots\theta(x)\dots dx$ の中の、決めていない $\theta(x)$（段の関数 $H$ の別の書き方。角 $\theta$ と $x$ の積なら、$\theta$ の値が要る）
fn theta(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let e = (is(s, k, "theta") && !taken(sheet, "theta") && s.tok(k + 1) == Some(&Tok::LParen)).then(|| s.close(k + 1))??;
    let v = super::rate::bound(s, k)?;
    let [a] = s.arguments(k + 1, e).try_into().ok()?;
    let alone = s.uses("theta").all(|j| s.tok(j + 1) == Some(&Tok::LParen));
    (alone && v != "theta" && crate::generic::uses(&a, &v)).then(|| (format!(" heaviside ({a})"), e))
}

/// 決めていない $S$ の $S(f)(x)=2$: $f$ が決めた関数で、右辺が $f$ を使わなければ、$S$ を決める行でなく、シュワルツ微分の等式
fn claimed(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    if !is(&s, 0, "S") || s.tok(1) != Some(&Tok::LParen) || s.tok(3) != Some(&Tok::RParen) || s.tok(4) != Some(&Tok::LParen) {
        return None;
    }
    let Some(Tok::Var(f)) = s.tok(2) else { return None };
    let e = s.close(4)?;
    let mine = |l: &String| l.trim() == line.trim();
    if !single(sheet, f) || s.tok(e + 1) != Some(&Tok::Rel(Rel::Eq)) || sheet.params.contains_key("S") || sheet.lines.iter().any(|l| !mine(l) && super::decides(l, "S")) {
        return None;
    }
    let right = s.from(e + 2);
    let [a] = s.arguments(4, e).try_into().ok()?;
    (!crate::generic::uses(&right, f)).then(|| format!("{}={right}", schwarzian(f, &a)))
}

/// 分数階の微分の、値が $\pm\infty$ に発散する点での値の等式 $D^{1/2}f(0)=0$ は偽（有限の値と比べた、もう片方の辺は数）
fn unbounded(line: &str, sheet: &Sheet) -> Option<String> {
    use super::Edge;
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains(['=', '<', '>', '∈']))?;
    let value = |t: &str| -> Option<(&'static str, String)> {
        let s = Scan::new(t.trim())?;
        (is(&s, 0, "D") && s.tok(1) == Some(&Tok::Caret) && s.tok(2) == Some(&Tok::LParen)).then_some(())?;
        let e = s.close(2)?;
        let Some(Tok::Var(f)) = s.tok(e + 1) else { return None };
        let end = s.close(e + 2).filter(|j| s.tok(e + 2) == Some(&Tok::LParen) && j + 1 == s.len_tokens())?;
        let [a] = s.arguments(e + 2, end).try_into().ok()?;
        if !single(sheet, f) || matches!(s.tok(3), Some(Tok::Num(n)) if e == 4 && n.fract() == 0.0) {
            return None;
        }
        let head = s.chars(0, s.end(e + 1));
        super::with_definitions(sheet, || {
            super::number(&a, sheet)?;
            let edge = super::limit_of(&format!("{head}(x)"), &a, 1, sheet);
            let sign = match edge {
                Edge::Up => "+∞",
                Edge::Down => "−∞",
                _ => return None,
            };
            // 点での値があれば、ふつうの比べ
            crate::exact::evaluate_term(t, sheet.params).is_err().then(|| (sign, super::point_text(&a, sheet)))
        })
    };
    let other = |t: &str| super::with_definitions(sheet, || super::number(t, sheet)).is_some();
    let (side, (sign, a)) = if other(r) { ("左辺", value(l)?) } else if other(l) { ("右辺", value(r)?) } else { return None };
    super::remember(super::slope::names(line, sheet));
    Some(super::answer(super::Answer { kind: format!("成り立たない（偽）。{side}の値は有限になりません（x → {a} で {sign} に発散します）"), latex: String::new() }))
}

/// $\partial|\cdot|(a)$・$\partial\lVert\cdot\rVert(a,b)$（1 つ目は、画面では縦棒の組が崩れた文で届く）の、点の始まりまで
const BARS: [&str; 3] = ["∂ abs(* abs((", "∂ abs(*)(", "∂ @norm(*) ("];

/// 名前の無いノルムの劣微分を、定義の条件で書いた集合に（計算は [`super::supports`]）
fn dotted(line: &str) -> Option<String> {
    let (at, head) = BARS.iter().find_map(|b| Some((line.find(b)?, b)))?;
    let rest = &line[at + head.len()..];
    let end = crate::views::set_of_sets::matching(&format!("({rest}"))?.checked_sub(1)?;
    let set = match rest[..end].split(',').collect::<Vec<_>>().as_slice() {
        [a] => format!("⦃s∣@forall(y) abs(y)>=abs({a})+s*(y-({a}))⦄"),
        [a, b] => format!("⦃(p,q)∣@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=sqrt(({a})^(2)+({b})^(2))+p*(s-({a}))+q*(t-({b}))⦄"),
        _ => return None,
    };
    Some(format!("{}{set}{}", &line[..at], &rest[end + 1..]))
}

/// 余微分の値と集合 $\{12\}$ の等式は、1 つの元の集合どうし
fn as_sets(text: &str) -> Option<String> {
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let set = |t: &str| crate::textbook::braces::as_set(t).or_else(|| t.trim().starts_with('⦃').then(|| t.trim().to_string()));
    match (set(l), set(r)) {
        (None, Some(r)) => Some(format!("⦃{}⦄={r}", l.trim())),
        (Some(l), None) => Some(format!("{l}=⦃{}⦄", r.trim())),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = dotted(line) {
        return Ok(Some(t));
    }
    if !line.contains('D') && !maybe(line) {
        return Ok(None);
    }
    if line.contains("D^(") && !taken(sheet, "D") {
        if let Some(t) = unbounded(line, sheet) {
            return Ok(Some(t));
        }
    }
    if let Some(t) = claimed(line, sheet) {
        notes.push(format!("S(f) は、{SCHWARZ}"));
        return Ok(Some(t));
    }
    let own_d = taken(sheet, "D");
    let mut dual = false;
    let mut seen = Vec::new();
    let new = replaced(line, &mut seen, |w| NOTES[w], |s, k| {
        if !own_d {
            if let Some((t, e)) = adjoint(s, k, sheet) {
                dual = true;
                return Some((t, e, 2));
            }
            if let Some((t, e)) = in_time(s, k, sheet) {
                return Some((t, e, 3));
            }
            if let Some((t, e)) = power(s, k, sheet) {
                return Some((t, e, 4));
            }
        }
        schwarz(s, k, sheet).map(|(t, e)| (t, e, 1)).or_else(|| step(s, k, sheet).or_else(|| theta(s, k, sheet)).map(|(t, e)| (t, e, 5)))
    });
    let Some(new) = new else { return Ok(None) };
    notes.extend(seen);
    Ok(Some(if dual { as_sets(&new).unwrap_or(new) } else { new }))
}

/// 名前に添字の付いた演算子 $D_t(f)(x,t)=\dots$ を自分で決めた一覧では、`D_(t)(` を 1 つの名前 `{D_t}(` に
pub(super) fn subscripted(src: &str, rows: &mut [String]) -> Option<String> {
    let head = |l: &str| -> Option<String> {
        let s = Scan::new(l.trim())?;
        let (Some(Tok::Var(n)), Some(Tok::Var(v))) = (s.tok(0), s.tok(3)) else { return None };
        let shape = s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen) && s.tok(4) == Some(&Tok::RParen) && s.tok(5) == Some(&Tok::LParen);
        let first = shape.then(|| s.close(5))??;
        let second = (s.tok(first + 1) == Some(&Tok::LParen)).then(|| s.close(first + 1))??;
        // 引数を書いていない 1 つの名前 f を受け取り、右辺でその f を微分する演算子
        let [f] = s.arguments(5, first).try_into().ok()?;
        let plain = Scan::new(&f)?.len_tokens() == 1 && s.tok(second + 1) == Some(&Tok::Rel(Rel::Eq));
        let right = s.from(second + 2);
        (plain && n.chars().count() == 1 && ["@diff(", "@lim(", "'"].iter().any(|w| right.contains(w)) && crate::generic::uses(&right, &crate::views::unwritten(&f))).then(|| format!("{n}_({v})("))
    };
    let mut names: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).filter_map(head).collect();
    names.dedup();
    if names.is_empty() {
        return None;
    }
    let put = |l: &str| names.iter().fold(l.to_string(), |l, n| l.replace(n.as_str(), &format!("{{{}}}(", n.replace("_(", "_").replace(")(", ""))));
    let out = src.lines().map(put).collect::<Vec<_>>().join("\n");
    rows.iter_mut().for_each(|r| *r = put(r));
    Some(out)
}
