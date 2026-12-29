//! 長さを … か番号で書いた組 $(1,\ldots,1)$・$(1,2,\ldots,16)$・$(2,b,1,\ldots,1)\in\mathbb R^n$・$f(1,\ldots,1,1+t)$ と、成分が全部 1 のベクトル $\mathbf 1_n$ を、
//! 成分を全部書いた形に開く。`latex.ts` は `(1,…,1)`・`{one_n}` の形で渡す。
//!
//! - … の前と後が同じ文なら、同じ成分を並べる。全体の長さは、行の終わりの $\in\mathbb R^m$ か、文字 $n$ の値で決める（どちらも無ければ、そう言う）
//! - … の前の数が等差で、後の数に届けば、その間を並べる（前が 1 つなら 1 ずつ）。前が 3 つからは、等比・べき・階乗なども
//! - 文字の入る項 $(x_1,x_2,\ldots,x_n)$・$(t,t^2,\ldots,t^n)$ は、文字がほかの行で決まっているときに、規則を読んで並べる
//! - 規則は、和・リストの … と同じ読み（[`crate::ellipsis::listed_items`]）。1 つに決まらなければ、わけを言う
//! - 決めた行の無い $(x_1,\ldots,x_n)$（ℝⁿ の点・関数の引数）は触らない
//! - 行列の行の … も同じ。行を … で書いたもの（$\vdots$）は、行どうしを成分ごとに
//! - 番号で並べた組 $(x_{i+1}-x_i)_{i=1}^{n-1}$ は `@tupleof(i,1,n-1)(…)` で来る

use super::{Read, Sheet};
use crate::exact::num::{as_int, Int, Rat};
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::views::set_of_sets::{matching, split};

/// 番号で並べた組の命令 `@tupleof(i,1,n)(式)`（`latex.ts` が $(\dots)_{i=1}^{n}$・$(\dots)_{1\le i\le n}$ から作る）
pub(crate) const NAME: &str = "tupleof";
/// 長さを決める文字
const LENGTH: &str = "n";
/// 1 行に開く成分の数の守り（文が大きくなりすぎて止まらないように）
const MOST: i64 = 100_000;

thread_local! {
    /// [`ruled`] が集める、番号・引数の付いた名前
    static NAMES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 文 `text` の値（ほかの行の定義 `n=4` も使う）。使った名前を `used` に
fn value(text: &str, sheet: &Sheet, used: &mut Vec<String>, depth: usize) -> Option<Rat> {
    value_of(&crate::parser::parse_with(text, &[]).ok()?, sheet, used, depth)
}

fn value_of(e: &Expr, sheet: &Sheet, used: &mut Vec<String>, depth: usize) -> Option<Rat> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let mut params = sheet.params.clone();
    for name in names {
        if !params.contains_key(&name) {
            let line = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == name))?;
            let q = value(line.1, sheet, used, depth.checked_sub(1)?)?;
            params.insert(name.clone(), num_complex::Complex64::new(q.to_f64().value(), 0.0));
        }
        used.push(name);
    }
    crate::belongs::exact_rational(e, &params)
}

pub(super) fn whole(text: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<i64> {
    value(text, sheet, used, 4).and_then(|q| as_int(&q)).and_then(|k| i64::try_from(&k).ok())
}

/// 行の終わりの `∈ℝ^(m)` の m の文
fn room(line: &str) -> Option<&str> {
    let (_, r) = line.rsplit_once("∈ℝ^")?;
    r.trim().strip_prefix('(')?.strip_suffix(')')
}

/// 行が値を決めた名前か（`x=…`・`x_(i)=…`・`f(t)=…` の頭か、スライダー）
fn defined(name: &str, sheet: &Sheet) -> bool {
    let head = |l: &String| Scan::new(l).is_some_and(|s| s.tok(0) == Some(&Tok::Var(name.into())) && (1..s.len_tokens()).find(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym(_)))).is_some_and(|k| s.tok(k) == Some(&Tok::Rel(Rel::Eq))));
    sheet.params.contains_key(name) || sheet.lines.iter().any(head)
}

/// 番号の付いた名前 `x1` の x（x1 を直に決めた行が無いとき）
fn base(v: &str) -> &str {
    v.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// 番号ごとに 1 行ずつ決めた名前 p_1=…, p_2=… の項 `p_(2)` を、その名前 `p_2` に
fn single(item: &str, sheet: &Sheet) -> String {
    let Some(s) = Scan::new(item) else { return item.into() };
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(v)), Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) else { continue };
        if n.fract() == 0.0 && (0.0..1e6).contains(n) && defined(&format!("{v}{n}"), sheet) {
            out += &s.chars(at, s.start(k));
            out += &format!("{}_{n}", crate::views::written(v));
            at = s.end(k + 4);
        }
    }
    out + &s.chars(at, s.len())
}

/// 番号が 2 つの名前か（`a_(ij)=…`・行列 `A=⟦…⟧` の a・A）
fn paired(name: &str, sheet: &Sheet) -> bool {
    let line = |l: &String| {
        let Some(s) = Scan::new(l) else { return false };
        let Some(Tok::Var(n)) = s.tok(0) else { return false };
        let two = || s.close(2).and_then(|e| super::entries::plain_indices(&s, 3, e)).is_some_and(|v| v.len() == 2);
        match s.tok(1) {
            Some(Tok::Sub) if s.tok(2) == Some(&Tok::LParen) => n == name && two(),
            Some(Tok::Rel(Rel::Eq)) => (n == name || *n == name.to_uppercase()) && s.tok(2) == Some(&Tok::LMat),
            _ => false,
        }
    };
    sheet.lines.iter().any(line)
}

/// 番号 2 つの成分 `a_11`・`a_(1n)` を、カンマのある `a_(1,1)`・`a_(1,n)` に
fn commas(item: &str, sheet: &Sheet) -> String {
    let Some(s) = Scan::new(item) else { return item.into() };
    let mut out = String::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let mut next = k + 1;
        let mut put = None;
        if let Some(Tok::Var(v)) = s.tok(k) {
            if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                if let Some(e) = s.close(k + 2).filter(|_| paired(v, sheet)) {
                    put = super::entries::plain_indices(&s, k + 3, e).filter(|v| v.len() == 2).map(|i| format!("{}_({})", crate::views::written(v), i.join(",")));
                    next = if put.is_some() { e + 1 } else { next };
                }
            } else if v.len() == base(v).len() + 2 && paired(base(v), sheet) {
                let d = &v[base(v).len()..];
                put = Some(format!("{}_({},{})", crate::views::written(base(v)), &d[..1], &d[1..]));
            }
        }
        let to = if next < s.len_tokens() { s.start(next) } else { s.len() };
        out += &put.unwrap_or_else(|| s.chars(s.start(k), to));
        k = next;
    }
    out
}

/// 並べた式の文
fn text(e: &Expr) -> Option<String> {
    let all = |v: &[Expr]| v.iter().map(text).collect::<Option<Vec<_>>>().map(|v| v.join(","));
    Some(match e {
        Expr::Num(v) if v.is_finite() && *v < 0.0 => format!("({v})"),
        Expr::Num(v) if v.is_finite() => format!("{v}"),
        Expr::Const(Constant::Pi) => "(pi )".into(),
        Expr::Const(Constant::E) => "(e)".into(),
        Expr::Var(v) => crate::views::written(v),
        Expr::Neg(a) => format!("(-{})", text(a)?),
        Expr::Bin(op, a, b) => {
            let sign = match op {
                BinOp::Add => "+",
                BinOp::Sub => "-",
                BinOp::Mul => "*",
                BinOp::Div => "/",
                BinOp::Pow => "^",
            };
            format!("({}{sign}{})", text(a)?, text(b)?)
        }
        Expr::Call(f, args) => format!("({} ({}))", f.names().first()?, all(args)?),
        Expr::Apply { name, primes, args } => format!("{}{}({})", crate::views::written(name), "'".repeat(*primes as usize), all(args)?),
        Expr::Index { name, index } => format!("{}_({})", crate::views::written(name), text(index)?),
        Expr::Tuple(v) => format!("({})", all(v)?),
        _ => return None,
    })
}

/// … の前の項 `before` と後の項 `end` の間を、規則を読んで並べる（前後も入る）。文字の決まっていない並びなら None
fn ruled(before: &[&str], end: &str, shown: &str, bound: &[String], sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<Vec<String>>, String> {
    let items: Vec<String> = before.iter().chain([&end]).map(|t| commas(t, sheet)).collect();
    let (end, before) = items.split_last().expect("後の項がある");
    let Some(terms) = before.iter().map(|t| crate::parser::parse_with(t, &[]).ok()).collect::<Option<Vec<Expr>>>() else { return Ok(None) };
    let Ok(last) = crate::parser::parse_with(end, &[]) else { return Ok(None) };
    let mut names = Vec::new();
    terms.iter().for_each(|e| {
        e.collect_vars(&mut names);
        e.rewrite(&|n| {
            if let Expr::Index { name, .. } | Expr::Apply { name, .. } = n {
                NAMES.with(|v| v.borrow_mut().push(name.clone()));
            }
            None
        });
    });
    names.append(&mut NAMES.with(|v| v.take()));
    let family = |v: &str| defined(v, sheet) && !sheet.params.contains_key(v);
    let known = |v: &String| bound.contains(v) || defined(v, sheet) || base(v) != v && family(base(v));
    if !names.iter().all(known) {
        return Ok(None);
    }
    let mut mine = Vec::new();
    let mut count = |e: &Expr| value_of(e, sheet, &mut mine, 4).and_then(|q| as_int(&q)).and_then(|k| i64::try_from(&k).ok()).filter(|k| *k < MOST);
    // 数だけの並びの終わり 2^n は、値で照らし合わせる
    let last = if names.is_empty() { value_of(&last, sheet, used, 4).filter(|q| as_int(q).is_some()).map(|q| Expr::Num(q.to_f64().value())).unwrap_or(last) } else { last };
    let family = |v: &str| bound.iter().all(|b| b != v) && defined(v, sheet) && !sheet.params.contains_key(v);
    let items = crate::ellipsis::listed_items(&terms, &last, &family, &mut count).map_err(|why| format!("{shown}: {why}"))?;
    used.append(&mut mine);
    let plain = |t: String| t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| matching(&t) == Some(t.len() - 1) && !r.contains(',')).map_or(t.clone(), String::from);
    // 書いた項は、書いた文のまま
    let mut out: Vec<String> = before.iter().map(|t| t.to_string()).collect();
    for e in items.iter().skip(before.len()) {
        out.push(plain(text(e).ok_or_else(|| format!("{shown} の成分は、… で書ける形ではありません。全部書いてください"))?));
    }
    Ok(Some(out))
}

/// 組の中身を開いたもの。触らない並びなら None。`bound` は行の頭の文字（`f(t)=…` の t）
fn filled(items: &[&str], line: &str, bound: &[String], sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<Vec<String>>, String> {
    let Some(at) = items.iter().position(|i| *i == "…").filter(|&k| k > 0 && k + 1 < items.len()) else { return Ok(None) };
    let (before, after) = (&items[..at], &items[at + 1..]);
    if after.contains(&"…") {
        return Ok(None);
    }
    let shown = || format!("({})", items.join(", "));
    let same = before[at - 1] == after[0];
    // … の前の 2 つも同じなら、同じ成分の並び（(1,1,…,1)）
    if same {
        let size = room(line).unwrap_or(LENGTH);
        let n = whole(size, sheet, used).ok_or_else(|| format!("{} の長さが決まりません。n の値を決めるか、行の終わりに ∈ℝ⁵ のように書いてください", shown()))?;
        let others = (before.len() + after.len()) as i64 - 2;
        if n < others.max(1) || n > MOST {
            return Err(format!("{} は、長さ {n} の組にできません（{size} = {n} です）", shown()));
        }
        let mut out: Vec<String> = before[..at - 1].iter().map(|t| t.to_string()).collect();
        out.extend(std::iter::repeat_n(after[0].to_string(), (n - others) as usize));
        out.extend(after[1..].iter().map(|t| t.to_string()));
        return Ok(Some(out));
    }
    let Some(mut out) = between(before, after[0], &shown(), bound, sheet, used)? else { return Ok(None) };
    out.extend(after[1..].iter().map(|t| t.to_string()));
    Ok(Some(out))
}

/// 分数の文
fn fraction(q: &Rat) -> String {
    as_int(q).map_or_else(|| format!("(({})/({}))", q.numerator(), q.denominator()), |i| i.to_string())
}

/// 終わりの項の式 $2n$・$n^2$ の文字を、番号 1, 2, 3, … か 0, 1, 2, … にすると前の数になるなら、終わりの番号までの値。
/// 終わりに文字が無い・合わないなら None
fn general(before: &[&str], end: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<Vec<String>> {
    let e = crate::parser::parse_with(end, &[]).ok()?;
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let mut mine = Vec::new();
    let head = before.iter().map(|t| value(t, sheet, &mut mine, 4)).collect::<Option<Vec<Rat>>>()?;
    for v in &names {
        let Some(n) = whole(v, sheet, &mut mine) else { continue };
        let mut at = |k: i64| value_of(&e.substitute(&|x: &str| (x == v).then(|| Expr::Num(k as f64))), sheet, &mut mine, 4);
        let first = [1i64, 0].into_iter().find(|k0| head.iter().zip(*k0..).all(|(h, k)| at(k).as_ref() == Some(h)));
        let Some(k0) = first.filter(|k0| (k0 + head.len() as i64 - 1..k0 + MOST).contains(&n)) else { continue };
        let rest = (k0 + head.len() as i64..=n).map(|k| at(k).map(|q| fraction(&q))).collect::<Option<Vec<_>>>()?;
        used.append(&mut mine);
        used.push(v.clone());
        return Some(before.iter().map(|t| t.to_string()).chain(rest).collect());
    }
    None
}

/// 前の項 `before` から後の項 `end` までの全部（前後も入る）。文字の決まっていない並びなら None
fn between(before: &[&str], end: &str, shown: &str, bound: &[String], sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<Vec<String>>, String> {
    let has = |t: &str, f: &dyn Fn(&Tok) -> bool| Scan::new(t).is_none_or(|s| (0..s.len_tokens()).any(|k| s.tok(k).is_some_and(f)));
    let letter = |t: &str| has(t, &|t| matches!(t, Tok::Var(_)));
    let lettered = before.iter().any(|t| letter(t));
    // 項が 1 つだけの (2,…,2n) は、偶数とも 2 からの全部とも読めるので、今までどおり 1 ずつ
    if !lettered && letter(end) && before.len() > 1 {
        if let Some(v) = general(before, end, sheet, used) {
            return Ok(Some(v));
        }
    }
    // 同じだけ進む数の並び。文字の累乗・関数は、値が同じだけ進んでも、そういう規則とは限らない
    let curved = |t: &str| letter(t) && has(t, &|t| matches!(t, Tok::Caret | Tok::Func(_) | Tok::Op(_)));
    let mut mine = Vec::new();
    let mut numbers = |ts: &[&str]| ts.iter().map(|t| value(t, sheet, &mut mine, 4)).collect::<Option<Vec<Rat>>>();
    let steady = numbers(before).filter(|_| !before.iter().any(|t| curved(t))).and_then(|v| {
        let step = if v.len() == 1 { Rat::ONE } else { v[1].clone() - v[0].clone() };
        (step != Rat::ZERO && v.windows(2).all(|w| w[1].clone() - w[0].clone() == step)).then_some((v, step))
    });
    if let (Some((v, step)), Some(last)) = (steady, numbers(&[end]).and_then(|v| v.into_iter().next())) {
        if curved(end) {
            return Err(format!("{shown} の … が読めません。後の {end} の文字を 1, 2, 3, … にしても、前の数になりません。項をもう少し書いてください"));
        }
        let from = &v[v.len() - 1];
        let Some(count) = as_int(&((last - from.clone()) / step.clone())).and_then(|k| i64::try_from(&k).ok()).filter(|k| (0..=MOST).contains(k)) else {
            return Err(format!("{shown} は、… の前の数を同じだけ進めても、後の {end} に届きません"));
        };
        used.append(&mut mine);
        return Ok(Some(before.iter().map(|t| t.to_string()).chain((1..=count).map(|k| fraction(&(from.clone() + step.clone() * Rat::from(Int::from(k)))))).collect()));
    }
    ruled(before, end, shown, bound, sheet, used)
}

/// 点の定義の後の `∈ℝ^(m)`（$a=(2,b,1,1)\in\mathbb R^n$）: 成分の数を確かめて、組だけの行に
fn placed(line: &str, sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(size) = room(line) else { return Ok(None) };
    let (left, _) = line.rsplit_once("∈ℝ^").expect("今読んだ");
    let Some((head, right)) = left.split_once('=') else { return Ok(None) };
    let named = head.trim().trim_start_matches('{').starts_with(char::is_alphabetic) && !head.contains(['(', '∈', ',']);
    let right = right.trim();
    if !named || !right.starts_with('(') || matching(right) != Some(right.len() - 1) {
        return Ok(None);
    }
    let count = split(&right[1..right.len() - 1], |c| c == ',').len();
    match whole(size, sheet, used) {
        Some(n) if n == count as i64 => Ok(Some(left.trim().to_string())),
        Some(n) => Err(format!("成分が {count} 個なので、ℝ^{size}（{size} = {n}）の点ではありません").replace(&format!("（{n} = {n}）"), "")),
        None => Ok(None),
    }
}

/// 行の頭の文字（`f(t)=…`・`p_(i)=…`・`u_(i)(t)=…` の t・i）と、右辺の始まり。定義の行でなければ、文字は無い
fn head(line: &str) -> (Vec<String>, usize) {
    let none = (Vec::new(), 0);
    let Some(s) = Scan::new(line) else { return none };
    if !matches!(s.tok(0), Some(Tok::Var(_))) {
        return none;
    }
    let Some(eq) = (1..s.len_tokens()).find(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym(_)))) else { return none };
    if s.tok(eq) != Some(&Tok::Rel(Rel::Eq)) || !(1..eq).all(|k| !s.around(k).is_empty() || matches!(s.tok(k), Some(Tok::Sub | Tok::LParen | Tok::RParen))) {
        return none;
    }
    let letters = (1..eq).filter_map(|k| super::entries::letter(s.tok(k))).collect();
    (letters, s.chars(0, s.end(eq)).len())
}

/// 番号で並べた組 `@tupleof(i,1,n)(式)` を、番号の順の組に
fn numbered(line: &str, sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<String>, String> {
    let mark = format!("@{NAME}(");
    let Some(at) = line.rfind(&mark) else { return Ok(None) };
    let open = at + mark.len() - 1;
    let bad = || "番号で並べた組が読めません（(x_i)_{i=1}^{n} の形で書いてください）".to_string();
    let end = open + matching(&line[open..]).ok_or_else(bad)?;
    let close = line[end + 1..].starts_with('(').then(|| matching(&line[end + 1..])).flatten().map(|k| end + 1 + k).ok_or_else(bad)?;
    let parts = split(&line[open + 1..end], |c| c == ',');
    let [v, lo, hi] = parts.as_slice() else { return Err(bad()) };
    let mut range = |t: &str| whole(t, sheet, used).ok_or_else(|| format!("番号で並べた組の、番号 {v} の端 {t} の値が決まっていません（スライダー {t} を足すか、数で書いてください）"));
    let (lo, hi) = (range(lo)?, range(hi)?);
    if hi < lo || hi - lo >= MOST {
        return Err(format!("番号で並べた組の成分が {} 個になります（番号 {v} は {lo} から {hi} まで）", (hi - lo + 1).max(0)));
    }
    let body = &line[end + 2..close];
    let one = |k: i64| super::entries::placed(body, &[(v, k.to_string())]).map(|t| super::entries::integer(&t).map_or(t, |n| n.to_string()));
    let items = (lo..=hi).map(one).collect::<Option<Vec<_>>>().ok_or_else(|| format!("番号で並べた組の成分の式 {body} を読めません"))?;
    // 直前が文字・数なら掛け算（関数の呼び出しではない）
    let times = line[..at].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | '}'));
    Ok(Some(format!("{}{}({}){}", line[..at].trim_end(), if times { "*" } else { "" }, items.join(","), &line[close + 1..])))
}

/// 行列 `⟦…⟧` の中の … を開く。行の … は [`filled`]、… だけの行（$\vdots$）は、上の行と下の行を成分ごとに
fn matrices(line: &str, bound: &[String], sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<String>, String> {
    let mut now = line.to_string();
    let mut from = 0;
    while let Some(k) = now[from..].find('⟦').map(|k| from + k) {
        from = k + '⟦'.len_utf8();
        let Some(end) = now[k..].find('⟧').map(|e| k + e) else { break };
        let inside = now[from..end].to_string();
        if !inside.contains('…') {
            continue;
        }
        let mut rows: Vec<Vec<String>> = Vec::new();
        for r in split(&inside, |c| c == ';') {
            let items = split(r, |c| c == ',');
            rows.push(match filled(&items, line, bound, sheet, used)? {
                Some(v) if items.iter().any(|i| *i != "…") => v,
                _ => items.iter().map(|t| t.to_string()).collect(),
            });
        }
        let dots = |r: &Vec<String>| r.iter().all(|c| c == "…");
        if let Some(at) = rows.iter().position(dots) {
            let shown = "行列の、行を … で書いた所";
            let (above, below) = (&rows[..at], &rows[at + 1..]);
            if above.is_empty() || below.is_empty() || below.iter().any(dots) {
                return Err(format!("{shown}の上と下に、行を書いてください（… の行は 1 つにしてください）"));
            }
            let width = above[0].len();
            if above.iter().chain(below).any(|r| r.len() != width) {
                return Err(format!("{shown}の上と下の行の、成分の数がそろいません"));
            }
            let mut columns: Vec<Option<Vec<String>>> = Vec::new();
            for c in 0..width {
                let before: Vec<&str> = above.iter().map(|r| r[c].as_str()).collect();
                let last = below[0][c].as_str();
                // どの行でも同じ成分は、ほかの列の長さに合わせる
                columns.push(if before.iter().all(|t| *t == last) { None } else { Some(between(&before, last, &format!("({}, …, {last})", before.join(", ")), bound, sheet, used)?.ok_or_else(|| format!("{shown}の規則が決まりません（{}, …, {last}）", before.join(", ")))?) });
            }
            let mut sizes: Vec<usize> = columns.iter().flatten().map(Vec::len).collect();
            sizes.dedup();
            let [n] = sizes.as_slice() else {
                return Err(if sizes.is_empty() { format!("{shown}の行の数が決まりません（上と下の行が同じです）") } else { format!("{shown}の行の数が、列ごとに違います（{sizes:?}）") });
            };
            let mut all: Vec<Vec<String>> = (0..*n).map(|r| (0..width).map(|c| columns[c].as_ref().map_or_else(|| below[0][c].clone(), |v| v[r].clone())).collect()).collect();
            all.extend(below[1..].iter().cloned());
            rows = all;
        }
        let text = rows.iter().map(|r| r.join(",")).collect::<Vec<_>>().join(";");
        if text.contains('…') {
            return Err(format!("行列の中の … の規則が決まりません（{}）。成分をすべて書いてください", inside.replace(',', ", ")));
        }
        now.replace_range(from..end, &text);
    }
    Ok((now != line).then_some(now))
}

/// `name` が、一覧のどこかの行の頭で `name(引数)=…` と決めた関数の名前か
fn defined_function(name: &str, sheet: &Sheet) -> bool {
    sheet.lines.iter().chain(&sheet.others).any(|l| {
        let rest = l.trim_start().strip_prefix(name).map(str::trim_start).filter(|r| r.starts_with('('));
        rest.and_then(|r| r[matching(r)? + 1..].trim_start().strip_prefix('=')).is_some()
    })
}

/// 行の中の、… の入った組と $\mathbf 1_n$ を全部
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let ones = line.contains("{one_");
    let dotted = line.contains('⟦') && line.contains('…');
    if !ones && !dotted && !line.contains(",…,") && !line.contains(")∈ℝ^(") && !line.contains(NAME) {
        return Ok(None);
    }
    let matrix = ["^(T)", "⟦", "I_", "@mul", "{diag}"].iter().any(|m| line.contains(m));
    let (mut now, mut used, mut hit) = (line.to_string(), Vec::new(), false);
    // 内側（後ろに書いたもの）から
    while let Some(t) = numbered(&now, sheet, &mut used)? {
        now = t;
        hit = true;
    }
    let (bound, right) = head(&now);
    if let Some(t) = if dotted { matrices(&now, &bound, sheet, &mut used)? } else { None } {
        now = t;
        hit = true;
    }
    let mut from = right;
    // 要素を書いた集合 {p_1, …, p_n} も
    while let Some(k) = now[from..].find(['(', '⦃']).map(|k| from + k) {
        let set = now[k..].starts_with('⦃');
        let start = k + if set { '⦃'.len_utf8() } else { 1 };
        from = start;
        let Some(end) = matching(&now[k..]).map(|e| k + e) else { break };
        let inside = &now[start..end];
        if !inside.contains(",…,") || set && split(inside, |c| c == '∣').len() > 1 {
            continue;
        }
        let items = split(inside, |c| c == ',');
        let Some(parts) = filled(&items, line, &bound, sheet, &mut used)? else { continue };
        notes.push(if set { format!("{{{}}} は、要素を {} 個並べたものと読みました", items.join(", "), parts.len()) } else { format!("({}) は、成分が {} 個の並びと読みました", items.join(", "), parts.len()) });
        let text = parts.iter().map(|p| single(p, sheet)).collect::<Vec<_>>().join(",");
        now.replace_range(start..end, &text);
        hit = true;
    }
    let mut from = 0;
    while let Some(k) = now[from..].find("{one_").map(|k| from + k).filter(|_| ones) {
        from = k + 1;
        let Some(end) = now[k..].find('}').map(|e| k + e) else { break };
        // 𝟏_{ab}(x) = … と決めた名前は、1 を並べたベクトルではなく関数（a・b が整数のスライダーだと、ab を成分の数と読んでいた）
        if defined_function(&now[k..=end], sheet) {
            continue;
        }
        let size = now[k + "{one_".len()..end].to_string();
        if let Some(n) = whole(&size, sheet, &mut used).filter(|n| (1..=MOST).contains(n)) {
            // 転置や行列と一緒なら縦ベクトル、ほかは点。`a𝟏` は掛け算で、`a(1,1)`（関数の呼び出し）ではない
            let times = now[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | '}'));
            let text = if matrix { format!("{{one{n}}}") } else { format!("{}({})", if times { "*" } else { "" }, vec!["1"; n as usize].join(",")) };
            now.replace_range(k..=end, &text);
            hit = true;
        }
    }
    if let Some(t) = placed(&now, sheet, &mut used)? {
        now = t;
        hit = true;
    }
    if !hit {
        return Ok(None);
    }
    used.sort();
    used.dedup();
    super::depends(&now, used);
    Ok(Some(now))
}
