//! 階数が文字の微分 $D^kf(a)[h,\dots,h]$ と、多重指数の和 $\sum_{\lvert\alpha\rvert\le N}\frac{\partial^\alpha f(a)}{\alpha!}h^\alpha$。
//!
//! どれも、テイラー多項式の同じ次数の項の並べ方なので、展開の段の `@taylor`（次数の下と上・多重指数を選べる）に直す:
//!
//! | 書き方 | 直した式 |
//! |---|---|
//! | $D^kf(a)[h,\dots,h]$（$k$ は和の番号でもよい）・$D^kf(a)[h]^k$ | $k!$ ×（$k$ 次の項の、$a+h$ での値） |
//! | $(h\cdot\nabla)^kf(a)$ | $D^kf(a)[h,\dots,h]$ と同じ |
//! | $\sum_{\lvert\alpha\rvert\le N}\frac{\partial^\alpha f(a)}{\alpha!}h^\alpha$・$\sum_{\lvert\alpha\rvert=k}$ | $0$〜$N$ 次（$k$ 次だけ）の項の和の、$a+h$ での値 |
//! | $\frac{\partial^{i+j}f}{\partial x^i\partial y^j}(a)$（$i,j$ は和の番号） | $i!\,j!$ ×（$x^iy^j$ の項の、$a+(1,1)$ での値） |
//!
//! $D^kf(a)[h,\dots,h]=\sum_{\lvert\alpha\rvert=k}\frac{k!}{\alpha!}\partial^\alpha f(a)h^\alpha$。混合項の個数 $\frac{k!}{\alpha!}$ は、左辺の中に 1 回だけ入っている

use fieldnum::trees::CollectTree as _;
use super::{function, taken};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 画面が作る、多重指数の和の頭 `@multisum(α,下の次数,上の次数)`
const SUM: &str = "multisum";
/// 展開する文字（利用者の文字とぶつからない名前）
const LETTERS: [&str; 3] = ["{hx}", "{hy}", "{hz}"];

/// 利用者の書いていない文字（説明の多項式に出さない）
pub(crate) fn hidden(name: &str) -> bool {
    name.starts_with('#') || LETTERS.iter().any(|l| l[1..l.len() - 1] == *name)
}

/// ベクトルの成分: 決めた名前・点での値・書いたままの組
fn components(args: &[String], n: usize, sheet: &Sheet) -> Option<Vec<String>> {
    super::direction::components(args, n, sheet).or_else(|| if let [one] = args { super::direction::listed(one, n) } else { None })
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 括弧で囲んだだけの文の、中
fn bare(t: &str) -> String {
    let mut t = squeezed(t);
    while let Some(s) = Scan::new(&t) {
        if s.len_tokens() < 3 || s.tok(0) != Some(&Tok::LParen) || s.close(0) != Some(s.len_tokens() - 1) || s.arguments(0, s.len_tokens() - 1).len() != 1 {
            break;
        }
        t = s.arguments(0, s.len_tokens() - 1)[0].clone();
    }
    t
}

/// `@taylor` の、点 `at` からずれ `by` での値
fn shifted(f: &str, at: &[String], by: &[String], order: &str) -> String {
    let n = at.len();
    let vars = LETTERS[..n].join(",");
    let (vars, center) = if n == 1 { (vars, format!("({})", at[0])) } else { (format!("({vars})"), format!("({})", at.join(","))) };
    let point: String = (0..n).map(|i| format!(",{},({})+({})", LETTERS[i], at[i], by[i])).collect();
    format!("@at(@taylor({},{vars},{center},{order}){point})", crate::views::written(f))
}

/// 添字の番号の後ろの `^(…)`・`^n` の、中の文と終わりの字句
fn exponent(s: &Scan, k: usize) -> Option<(String, usize)> {
    (s.tok(k) == Some(&Tok::Caret)).then_some(())?;
    match s.tok(k + 1)? {
        Tok::LParen => {
            let end = s.close(k + 1)?;
            Some((bare(&s.arguments(k + 1, end).join(",")), end))
        }
        _ => Some((squeezed(&s.chars(s.start(k + 1), s.end(k + 1))), k + 1)),
    }
}

/// 字句 `k` から始まる `D^(k)f(a)[h,…,h]` を直した文と、終わりの字句
fn power(s: &Scan, k: usize, sheet: &Sheet) -> Result<Option<(String, usize)>, String> {
    let Some((order, f, args, open)) = (|| {
        matches!(s.tok(k)?, Tok::Var(d) if d == "D").then_some(())?;
        let (order, end) = exponent(s, k + 1)?;
        let Tok::Var(f) = s.tok(end + 1)? else { return None };
        (s.tok(end + 2) == Some(&Tok::LParen)).then_some(())?;
        let close = s.close(end + 2)?;
        Some((order, f.clone(), s.arguments(end + 2, close), close + 1))
    })() else { return Ok(None) };
    let Some((letters, _)) = function(sheet, &f).filter(|(l, _)| l.len() <= 3) else { return Ok(None) };
    let Some((inside, mut to)) = (match s.tok(open) {
        Some(Tok::LBracket) => s.close(open).map(|e| (s.arguments(open, e), e)),
        Some(Tok::Op(o)) if o == "gauss" => s.close(open + 1).map(|e| (s.arguments(open + 1, e), e)),
        _ => None,
    }) else { return Ok(None) };
    let dots = inside.iter().any(|t| matches!(t.trim(), "…" | "⋯" | "..."));
    let number: Option<usize> = order.parse().ok();
    // [h]^k・[h^k]
    let mut dirs: Vec<String> = inside.iter().filter(|t| !matches!(t.trim(), "…" | "⋯" | "...")).cloned().collect();
    let mut whole = dots;
    if let ([one], false) = (dirs.as_slice(), dots) {
        let same = |t: &str| t == order;
        if let Some((e, end)) = exponent(s, to + 1).filter(|(e, _)| same(e)) {
            let _ = e;
            to = end;
            whole = true;
        } else if let Some(h) = Scan::new(one).and_then(|t| {
            let at = t.len_tokens().checked_sub(if t.tok(t.len_tokens() - 1) == Some(&Tok::RParen) { 4 } else { 2 })?;
            let (e, end) = exponent(&t, at)?;
            (same(&e) && end + 1 == t.len_tokens()).then(|| t.until(at))
        }) {
            dirs = vec![h];
            whole = true;
        }
    }
    if !whole {
        // 向きを別々に書いた、階数が数の微分は、今までの道（向きごとの微分）
        if number.is_some() {
            return Ok(None);
        }
        return Err(format!("{order} 階の微分には、向きを {order} 個入れてください（同じ向きなら [h, …, h]）"));
    }
    let same = dirs.windows(2).all(|w| bare(&w[0]) == bare(&w[1]));
    if !same {
        return Err("… で省いた向きが、どれか決まりません（[h, …, h] のように同じ向きにするか、すべて書いてください）".into());
    }
    let n = letters.len();
    let shown = crate::expand::screen_name(&f);
    let at = if n == 1 { args.clone() } else { components(&args, n, sheet).ok_or_else(|| format!("{shown} は {n} 変数の関数なので、点は {n} つの成分で書いてください"))? };
    let by = if n == 1 { vec![dirs[0].clone()] } else { components(&dirs[..1], n, sheet).ok_or_else(|| format!("向き {} が決まっていません。{n} つの成分の組で決める行を足してください（h = (1, 2) など）", dirs[0].trim()))? };
    if at.len() != n || by.len() != n {
        return Ok(None);
    }
    super::remember(vec![f.clone()]);
    for t in args.iter().chain(&dirs) {
        super::remember(Scan::new(t).map(|s| s.names()).unwrap_or_default().into_iter().filter(|m| taken(sheet, m)).collect());
    }
    Ok(Some((format!("(({order})!*{})", shifted(&f, &at, &by, &format!("{order},{order}"))), to)))
}

/// 向きに座標の文字の入った $D^mf(a)[v_1,\dots,v_m]$（$z=\frac1{2!}D^2f(0,0)[(x,y),(x,y)]$）を、成分ごとの偏微分の値の和に。
/// 向きの文字は、点を入れる文字とは別のもの
pub(super) fn componentwise(f: &str, at: &[String], dirs: &[Vec<String>]) -> String {
    let (n, m) = (at.len(), dirs.len());
    let mut sums: std::collections::BTreeMap<Vec<usize>, Vec<String>> = Default::default();
    for k in 0..n.pow(m as u32) {
        let picks: Vec<usize> = (0..m).map(|j| k / n.pow(j as u32) % n).collect();
        let alpha: Vec<usize> = (0..n).map(|i| picks.iter().filter(|p| **p == i).count()).collect();
        sums.entry(alpha).or_default().push(picks.iter().zip(dirs).map(|(p, v)| format!("({})", v[*p])).collect::<Vec<_>>().join("*"));
    }
    let ones = vec!["1".to_string(); n];
    let parts: Vec<String> = sums
        .into_iter()
        .map(|(alpha, products)| {
            let count: usize = alpha.iter().map(|a| (1..=*a).product::<usize>()).product();
            let order = format!("({})", alpha.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
            format!("{count}*{}*({})", shifted(f, at, &ones, &order), products.join("+"))
        })
        .collect();
    format!("({})", parts.join("+"))
}

/// 字句 `k` から始まる $(h\cdot\nabla)^kf(a)$ を、$D^kf(a)[h,\dots,h]$ と同じに直した文と、終わりの字句
fn dotted(s: &Scan, k: usize, sheet: &Sheet) -> Option<(String, usize)> {
    (s.tok(k)? == &Tok::LParen).then_some(())?;
    let end = s.close(k)?;
    (end >= k + 4 && matches!(s.tok(end - 1), Some(Tok::Op(o)) if o == "grad") && s.tok(end - 2) == Some(&Tok::Star)).then_some(())?;
    let by = s.chars(s.start(k + 1), s.start(end - 2));
    let (order, e) = exponent(s, end + 1)?;
    let Tok::Var(f) = s.tok(e + 1)? else { return None };
    (s.tok(e + 2) == Some(&Tok::LParen)).then_some(())?;
    let to = s.close(e + 2)?;
    let n = function(sheet, f)?.0.len();
    (2..=3).contains(&n).then_some(())?;
    let at = components(&s.arguments(e + 2, to), n, sheet)?;
    let by = vector(&[by.trim().to_string()], n, sheet)?;
    super::remember(vec![f.clone()]);
    Some((format!("(({order})!*{})", shifted(f, &at, &by, &format!("{order},{order}"))), to))
}

/// 和・積の因子に分ける（`((A)/(B))C` → 分子の因子と分母の因子）
fn factors(text: &str, up: bool, out: &mut Vec<(String, bool)>) -> Option<()> {
    let text = bare(text);
    let s = Scan::new(&text)?;
    let mut k = 0;
    // 割り算 1 つの全体
    let slash = (0..s.len_tokens()).scan(0i32, |d, k| {
        *d += match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket) => 1,
            Some(Tok::RParen | Tok::RBracket) => -1,
            _ => 0,
        };
        Some((k, *d))
    }).find(|(k, d)| *d == 0 && s.tok(*k) == Some(&Tok::Slash)).map(|p| p.0);
    if let Some(m) = slash {
        // A/B だけ（A・B は 1 つのまとまり）
        factors(&s.until(m), up, out)?;
        let end = if s.tok(m + 1) == Some(&Tok::LParen) { s.close(m + 1)? } else { return None };
        (end + 1 == s.len_tokens()).then_some(())?;
        return factors(&s.from(m + 1), !up, out);
    }
    while k < s.len_tokens() {
        let from = k;
        match s.tok(k)? {
            Tok::Star => {
                k += 1;
                continue;
            }
            Tok::LParen => {
                let end = s.close(k)?;
                let more = matches!(s.tok(end + 1), Some(Tok::Caret | Tok::Bang));
                // 分数・積のまとまりは、中の因子に
                if !more && s.arguments(k, end).len() == 1 && s.len_tokens() > end + 1 - k {
                    factors(&s.chars(s.start(k), s.end(end)), up, out)?;
                    k = end + 1;
                    continue;
                }
                k = end + 1;
            }
            Tok::Var(_) | Tok::Num(_) | Tok::Sym('∂') | Tok::Op(_) => k += 1,
            _ => return None,
        }
        // 後ろの ^(…)・(…)・! をつなぐ。∂^α f(a)・D^α f(a) は、f(a) まで
        loop {
            match s.tok(k) {
                Some(Tok::Caret) => k = exponent(&s, k)?.1 + 1,
                Some(Tok::Bang) => k += 1,
                Some(Tok::Sub) => k = s.close(k + 1)? + 1,
                Some(Tok::LParen) if matches!(s.tok(k - 1), Some(Tok::Var(_))) && k > from + 1 => k = s.close(k)? + 1,
                Some(Tok::Var(_)) if matches!(s.tok(from), Some(Tok::Sym('∂'))) || matches!(s.tok(from), Some(Tok::Var(d)) if d == "D") => {
                    if (from + 1..k).any(|j| matches!(s.tok(j), Some(Tok::Var(_))) && s.tok(j - 1) != Some(&Tok::LParen)) {
                        break;
                    }
                    k += 1;
                }
                _ => break,
            }
        }
        out.push((s.chars(s.start(from), s.end(k - 1)), up));
    }
    Some(())
}

/// 多重指数の和 1 つを直した文。`body` は和の中身
fn multi(alpha: &str, lo: &str, hi: &str, body: &str, sheet: &Sheet) -> Result<String, String> {
    const SHAPE: &str = "多重指数 α の和は、Σ_{|α| ≤ N} (∂^α f(a)/α!) (x − a)^α の形で書いてください";
    let mut parts = Vec::new();
    factors(body, true, &mut parts).ok_or(SHAPE)?;
    let index = |t: &str| bare(t) == *alpha;
    let mut derived: Option<(String, Vec<String>)> = None;
    let mut by: Option<Vec<String>> = None;
    let mut split: Vec<(usize, String)> = Vec::new();
    let mut divided = false;
    // α の入らない因子（k 階の値の中の個数 3!/α! の 3!）
    let mut scale = String::new();
    for (t, up) in &parts {
        let s = Scan::new(t).ok_or(SHAPE)?;
        let name = crate::views::unwritten(alpha);
        if !s.names().iter().any(|n| *n == name || n.strip_prefix(name.as_str()).is_some_and(|r| r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit()))) {
            scale += &format!("{}({t})", if *up { "*" } else { "/" });
            continue;
        }
        // α!
        if !up && s.tok(s.len_tokens() - 1) == Some(&Tok::Bang) && index(&s.until(s.len_tokens() - 1)) {
            divided = true;
            continue;
        }
        if !up {
            return Err(SHAPE.into());
        }
        let head = matches!(s.tok(0), Some(Tok::Sym('∂'))) || matches!(s.tok(0), Some(Tok::Var(d)) if d == "D");
        if let (true, Some((e, end))) = (head, exponent(&s, 1)) {
            let (Some(Tok::Var(f)), true) = (s.tok(end + 1), index(&e)) else { return Err(SHAPE.into()) };
            let args = match (s.tok(end + 2) == Some(&Tok::LParen)).then(|| s.close(end + 2)).flatten() {
                Some(c) if c + 1 == s.len_tokens() => s.arguments(end + 2, c),
                _ => return Err(SHAPE.into()),
            };
            derived = Some((f.clone(), args));
            continue;
        }
        // (x−a)^α・h^α・x^{α_1}
        let caret = (0..s.len_tokens()).rev().find(|k| s.tok(*k) == Some(&Tok::Caret) && exponent(&s, *k).is_some_and(|e| e.1 + 1 == s.len_tokens())).ok_or(SHAPE)?;
        let e = exponent(&s, caret).ok_or(SHAPE)?.0;
        let base = s.until(caret);
        if index(&e) {
            let b = Scan::new(base.trim()).ok_or(SHAPE)?;
            by = Some(if b.tok(0) == Some(&Tok::LParen) && b.close(0) == Some(b.len_tokens() - 1) { b.arguments(0, b.len_tokens() - 1) } else { vec![base.trim().to_string()] });
            continue;
        }
        let digit = Scan::new(&e).and_then(|x| {
            let Tok::Var(v) = x.tok(0)? else { return None };
            let name = crate::views::unwritten(alpha);
            v.strip_prefix(name.as_str())?.trim_start_matches('_').parse::<usize>().ok().filter(|_| x.len_tokens() == 1)
        });
        split.push((digit.ok_or(SHAPE)?, base));
    }
    let (f, args) = derived.ok_or(SHAPE)?;
    if !divided {
        return Err("多重指数の和の 1/α! がありません（Σ (∂^α f(a)/α!) (x − a)^α の形で書いてください）".into());
    }
    let Some((letters, _)) = function(sheet, &f) else { return Err(format!("{} = … の行を足してください", crate::expand::screen_name(&f))) };
    let n = letters.len();
    if n > 3 {
        return Err("多重指数の和は、3 変数までの関数で計算できます".into());
    }
    let place = |v: &[String]| if n == 1 && v.len() == 1 { Some(v.to_vec()) } else { components(v, n, sheet) };
    let at = place(&args).ok_or_else(|| format!("点は {n} つの成分で書いてください"))?;
    let by = match by {
        Some(v) => vector(&v, n, sheet).ok_or_else(|| format!("α 乗するベクトルは、{n} つの成分で書いてください"))?,
        None => {
            split.sort();
            if split.iter().map(|p| p.0).ne(1..=n) {
                return Err(SHAPE.into());
            }
            split.into_iter().map(|p| p.1).collect()
        }
    };
    super::remember(vec![f.clone()]);
    Ok(format!("({}{scale})", shifted(&f, &at, &by, &format!("{hi},{lo}"))))
}

/// ベクトルの成分: 組・決めた名前・その差 $\mathbf x-\mathbf a$
fn vector(v: &[String], n: usize, sheet: &Sheet) -> Option<Vec<String>> {
    if let Some(c) = components(v, n, sheet).or_else(|| (n == 1 && v.len() == 1).then(|| v.to_vec())) {
        return Some(c);
    }
    let [one] = v else { return None };
    let s = Scan::new(one)?;
    let mut depth = 0;
    let cut = (0..s.len_tokens()).find(|k| {
        depth += i32::from(s.tok(*k) == Some(&Tok::LParen)) - i32::from(s.tok(*k) == Some(&Tok::RParen));
        depth == 0 && *k > 0 && matches!(s.tok(*k), Some(Tok::Minus | Tok::Plus))
    })?;
    let (l, r) = (components(&[s.until(cut).trim().to_string()], n, sheet)?, components(&[s.from(cut + 1).trim().to_string()], n, sheet)?);
    let sign = if s.tok(cut) == Some(&Tok::Minus) { '-' } else { '+' };
    Some(l.iter().zip(&r).map(|(a, b)| format!("({a}){sign}({b})")).collect())
}

/// 字句 `k` から始まる `((∂^(i+j)f)/(∂x^(i)∂y^(j)))(a)`（階数に文字のあるもの）を直した文と、終わりの字句
fn mixed(s: &Scan, k: usize, sheet: &Sheet) -> Result<Option<(String, usize)>, String> {
    let Some((f, args, by, end)) = (|| {
        (s.tok(k)? == &Tok::LParen && s.tok(k + 1)? == &Tok::LParen && s.tok(k + 2)? == &Tok::Sym('∂')).then_some(())?;
        let (top, end) = (s.close(k + 1)?, s.close(k)?);
        let (_, e) = exponent(s, k + 3)?;
        let Tok::Var(f) = s.tok(e + 1)? else { return None };
        let mut args = (s.tok(e + 2) == Some(&Tok::LParen)).then(|| s.close(e + 2).map(|c| s.arguments(e + 2, c))).flatten();
        (s.tok(top + 1)? == &Tok::Slash && s.tok(top + 2)? == &Tok::LParen).then_some(())?;
        let below = s.close(top + 2)?;
        let mut by: Vec<(String, String)> = Vec::new();
        let mut j = top + 3;
        while j < below {
            (s.tok(j)? == &Tok::Sym('∂')).then_some(())?;
            let Tok::Var(x) = s.tok(j + 1)? else { return None };
            match exponent(s, j + 2) {
                Some((e, to)) => {
                    by.push((x.clone(), e));
                    j = to + 1;
                }
                None => {
                    by.push((x.clone(), "1".into()));
                    j += 2;
                }
            }
        }
        let mut to = end;
        if args.is_none() {
            (s.tok(end + 1)? == &Tok::LParen).then_some(())?;
            to = s.close(end + 1)?;
            args = Some(s.arguments(end + 1, to));
        }
        Some((f.clone(), args?, by, to))
    })() else { return Ok(None) };
    // 階数が数だけなら、今までの道
    if by.iter().all(|b| b.1.parse::<u32>().is_ok()) {
        return Ok(None);
    }
    let Some((letters, _)) = function(sheet, &f).filter(|(l, _)| l.len() <= 3) else { return Ok(None) };
    let n = letters.len();
    let Some(at) = (if n == 1 && args.len() == 1 { Some(args.clone()) } else { components(&args, n, sheet) }) else { return Ok(None) };
    let mut orders = vec!["0".to_string(); n];
    for (x, e) in &by {
        let Some(i) = letters.iter().position(|l| l == x) else { return Ok(None) };
        orders[i] = if orders[i] == "0" { format!("({e})") } else { format!("{}+({e})", orders[i]) };
    }
    super::remember(vec![f.clone()]);
    let count: String = orders.iter().map(|o| format!("({o})!*")).collect();
    let order = if n == 1 { format!("{0},{0}", orders[0]) } else { format!("({})", orders.join(",")) };
    Ok(Some((format!("({count}{})", shifted(&f, &at, &vec!["1".to_string(); n], &order)), end)))
}

/// 和の中身の終わり: 次の + − = ・関係・閉じ括弧の前
fn term_end(s: &Scan, from: usize) -> usize {
    let mut k = from;
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket) => match s.close(k) {
                Some(e) => k = e + 1,
                None => return k,
            },
            Some(Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::RParen | Tok::RBracket | Tok::Comma | Tok::Semi) => return k,
            _ => k += 1,
        }
    }
    k
}

/// 極限の中の `@taylor(f,(x,y),(a,b),n)` を、係数を計算した多項式の文に（$\frac{f(x)-T_n(x)}{\lvert x-a\rvert^n}\to0$ を、極限の道が式の形で示せるように）。
/// $\forall x$ の中の等式でも同じ（$\frac16$ を小数にしないで比べる。名前だけの $f$ も、決めた式で計算する）
fn spelled(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "taylor") || s.start(k) < from {
            continue;
        }
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        let [f, vars, center, order] = args.as_slice() else { return None };
        let n: u32 = order.trim().parse().ok().filter(|n| *n <= 20)?;
        let group = |t: &str| Scan::new(t).map(|s| if s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) { s.arguments(0, s.len_tokens() - 1) } else { vec![t.trim().to_string()] });
        let vars: Vec<String> = group(vars)?.iter().map(|v| crate::views::unwritten(v.trim())).collect();
        let center = if vars.len() == 1 { vec![center.clone()] } else { components(&[center.clone()], vars.len(), sheet)? };
        let called = Scan::new(f.trim()).and_then(|s| if let (1, Some(Tok::Var(g))) = (s.len_tokens(), s.tok(0)) { function(sheet, g).map(|_| format!("{}({})", f.trim(), vars.iter().map(|v| crate::views::written(v)).collect::<Vec<_>>().join(","))) } else { None });
        let text = super::with_definitions(sheet, || {
            let parse = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).ok();
            let params = sheet.params.iter().filter(|(n, _)| !vars.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
            let t = crate::exact::term_in(&parse(called.as_deref().unwrap_or(f))?, &params, &vars)?;
            let at: Vec<crate::exact::term::Term> = center.iter().map(|c| crate::exact::term_of(&parse(c)?, sheet.params)).collect::<Option<_>>()?;
            let g = crate::extrema::expanded(&t, &vars, &at, n)?;
            let items: Vec<String> = g.p.t.iter().filter(|(e, _)| e.iter().sum::<u32>() <= n).map(|(e, c)| {
                let body: String = e.iter().zip(vars.iter().zip(&center)).filter(|(a, _)| **a > 0).map(|(a, (v, c))| format!("*({}-({c}))^({a})", crate::views::written(v))).collect();
                format!("({}/{}){body}", c.numerator(), c.denominator())
            }).collect();
            Some(if items.is_empty() { "0".into() } else { items.join("+") })
        })?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({text})"));
        from = s.end(end);
        if let Some(Tok::Var(g)) = Scan::new(f.trim()).as_ref().and_then(|s| s.tok(0)) {
            super::remember(vec![g.clone()]);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("@taylor") && (line.contains("lim(") || line.contains("@forall(")) {
        if let Some(t) = spelled(line, sheet) {
            return Ok(Some(t));
        }
    }
    let sums = line.contains("@multisum(");
    let powers = line.contains("D^") && line.contains(['[', '@']) && !taken(sheet, "D");
    let parts = line.contains("((∂^(");
    let dots = line.contains("@grad") && line.contains(")^");
    if !sums && !powers && !parts && !dots {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let mut weights = false;
    while k < s.len_tokens() {
        let hit = if let (true, Some(Tok::Op(o))) = (sums, s.tok(k)) {
            if o == SUM {
                let close = s.close(k + 1).ok_or("多重指数の和の範囲を読めません")?;
                let head = s.arguments(k + 1, close);
                let [alpha, lo, hi] = head.as_slice() else { return Err("多重指数の和の範囲を読めません".into()) };
                let end = term_end(&s, close + 1);
                if end == close + 1 {
                    return Err("多重指数の和の中身がありません".into());
                }
                weights = true;
                Some((multi(&bare(alpha), lo, hi, &s.chars(s.start(close + 1), s.end(end - 1)), sheet)?, end - 1))
            } else {
                None
            }
        } else if let Some(h) = if powers { power(&s, k, sheet)? } else { None } {
            weights = true;
            Some(h)
        } else if let Some(h) = if dots { dotted(&s, k, sheet) } else { None } {
            weights = true;
            Some(h)
        } else if parts {
            mixed(&s, k, sheet)?
        } else {
            None
        };
        let Some((text, to)) = hit else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push(' ');
        out.push_str(&text);
        out.push(' ');
        from = s.end(to);
        k = to + 1;
    }
    if from == 0 {
        return Ok(None);
    }
    if weights {
        notes.push("D^k f(a)[h,…,h] の中には、混合項が k!/α! 個ずつ入っています（それを k! で割るので、項の係数は ∂^α f(a)/α!）".into());
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}
