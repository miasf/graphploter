//! 番号が文字の特殊関数 $J_n,P_n,H_n,L_n,T_n$ の文: 漸化式 $J_{n-1}(x)+J_{n+1}(x)=\frac{2n}xJ_n(x)$・微分方程式
//! $x^2J_n''+xJ_n'+(x^2-n^2)J_n=0$・直交性 $\int_{-1}^1P_m(x)P_n(x)\,dx=0\ (m\ne n)$。
//!
//! どの関数の族も、となりの 3 つの番号の間の 1 次の関係と、微分をとなりの番号で書く関係を満たす:
//!
//! | 族 | $F_{n+1}$ | $F_n'$ |
//! |---|---|---|
//! | $J,Y$ | $\frac{2n}xF_n-F_{n-1}$ | $F_{n-1}-\frac nxF_n$ |
//! | $I$ | $F_{n-1}-\frac{2n}xF_n$ | $F_{n-1}-\frac nxF_n$ |
//! | $K$ | $F_{n-1}+\frac{2n}xF_n$ | $-F_{n-1}-\frac nxF_n$ |
//! | $P$ | $\frac{(2n+1)xF_n-nF_{n-1}}{n+1}$ | $\frac{n(xF_n-F_{n-1})}{x^2-1}$ |
//! | $H$ | $2xF_n-2nF_{n-1}$ | $2nF_{n-1}$ |
//! | $L$ | $\frac{(2n+1-x)F_n-nF_{n-1}}{n+1}$ | $\frac{n(F_n-F_{n-1})}x$ |
//! | $T$ | $2xF_n-F_{n-1}$ | $\frac{n(F_{n-1}-xF_n)}{1-x^2}$ |
//!
//! これで、どの番号の値・微分も $F_n,F_{n-1}$ の 1 次式（係数は n と x の分数式）になる。左右の差の係数が全部 0 なら真。
//! $F_n$ と $F_{n-1}$ は分数式の係数では 1 次独立なので、0 でない係数があれば恒等式ではない（反例の n と x も書く）。
//!
//! 名前を自分で決めた一覧（`P_(n)(x)=…` の行）では読まない

use super::{answer, taken, with_definitions, Answer};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

struct Family {
    name: &'static str,
    /// $F_{n+1}=aF_n+bF_{n-1}$
    next: [&'static str; 2],
    /// $F_n'=cF_n+dF_{n-1}$
    slope: [&'static str; 2],
    /// 直交する範囲・重み・$\int F_n^2w$（番号は N、変数は X）
    square: Option<[&'static str; 4]>,
    /// 負の番号も使うか
    any_order: bool,
}

const FAMILIES: [Family; 8] = [
    Family { name: "J", next: ["(2*N/X)", "(-1)"], slope: ["(-N/X)", "1"], square: None, any_order: true },
    Family { name: "Y", next: ["(2*N/X)", "(-1)"], slope: ["(-N/X)", "1"], square: None, any_order: true },
    Family { name: "I", next: ["(-2*N/X)", "1"], slope: ["(-N/X)", "1"], square: None, any_order: true },
    Family { name: "K", next: ["(2*N/X)", "1"], slope: ["(-N/X)", "(-1)"], square: None, any_order: true },
    Family { name: "P", next: ["((2*N+1)*X/(N+1))", "(-N/(N+1))"], slope: ["(N*X/(X^2-1))", "(-N/(X^2-1))"], square: Some(["-1", "1", "1", "(2/(2*N+1))"]), any_order: false },
    Family { name: "H", next: ["(2*X)", "(-2*N)"], slope: ["0", "(2*N)"], square: Some(["-∞", "∞", "e^(-X^(2))", "(2^(N)*N!*sqrt(pi))"]), any_order: false },
    Family { name: "L", next: ["((2*N+1-X)/(N+1))", "(-N/(N+1))"], slope: ["(N/X)", "(-N/X)"], square: Some(["0", "∞", "e^(-X)", "1"]), any_order: false },
    Family { name: "T", next: ["(2*X)", "(-1)"], slope: ["(-N*X/(1-X^2))", "(N/(1-X^2))"], square: None, any_order: false },
];

/// 書いてある呼び出し $F_{n+k}^{(p)}(x)$: 始まりと終わりの字句・族・番号の文字・ずれ・微分の回数・変数
struct Called {
    from: usize,
    to: usize,
    family: usize,
    index: String,
    shift: i64,
    primes: usize,
    at: String,
}

/// 番号の式 n・n+1・n-2 の、文字とずれ
fn index(s: &Scan, from: usize, to: usize) -> Option<(String, i64)> {
    let Some(Tok::Var(n)) = s.tok(from) else { return None };
    if n.len() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase()) {
        return None;
    }
    if from + 1 == to {
        return Some((n.clone(), 0));
    }
    let sign = match s.tok(from + 1)? {
        Tok::Plus => 1,
        Tok::Minus => -1,
        _ => return None,
    };
    let Some(Tok::Num(k)) = s.tok(from + 2) else { return None };
    (from + 3 == to && k.fract() == 0.0 && *k <= 4.0).then(|| (n.clone(), sign * *k as i64))
}

fn called(s: &Scan, k: usize) -> Option<Called> {
    let Some(Tok::Var(f)) = s.tok(k) else { return None };
    let family = FAMILIES.iter().position(|x| x.name == f)?;
    if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
        return None;
    }
    let close = s.close(k + 2)?;
    let (index, shift) = index(s, k + 3, close)?;
    let open = s.after_primes(close);
    let end = s.close(open).filter(|_| s.tok(open) == Some(&Tok::LParen))?;
    let at = s.chars(s.end(open), s.start(end)).trim().to_string();
    (at.chars().count() == 1 && at.starts_with(char::is_alphabetic) && at != index).then_some(Called { from: k, to: end, family, index, shift, primes: open - close - 1, at })
}

fn filled(t: &str, n: &str, x: &str) -> String {
    t.replace('N', &format!("({n})")).replace('X', x)
}

fn shifted(n: &str, k: i64) -> String {
    match k {
        0 => n.into(),
        k if k > 0 => format!("({n}+{k})"),
        k => format!("({n}-{})", -k),
    }
}

/// $F_{n+k}^{(p)}$ を $F_n,F_{n-1}$ の 1 次式の係数 2 つに
fn reduced(f: &Family, n: &str, k: i64, primes: usize, x: &str) -> [String; 2] {
    if primes > 0 {
        // (αF_{m} + βF_{m−1})′ を、先に m = n+k で作ってから下ろす
        let m = shifted(n, k);
        let below = shifted(n, k - 1);
        let mut c = ["1".to_string(), "0".to_string()];
        for _ in 0..primes {
            let [a, b] = c;
            let [p, q] = f.slope.map(|t| filled(t, &m, x));
            let [r, s] = f.slope.map(|t| filled(t, &below, x));
            // F_{m−2} = (F_m − a(m−1)F_{m−1})/b(m−1)
            let [g, h] = f.next.map(|t| filled(t, &below, x));
            let back = format!("(({s})/({h}))");
            c = [format!("((@diff({x}) ({a}))+({a})*({p})+({b})*({back}))"), format!("((@diff({x}) ({b}))+({a})*({q})+({b})*(({r})-({back})*({g})))")];
        }
        let [top, low] = [reduced(f, n, k, 0, x), reduced(f, n, k - 1, 0, x)];
        return [0, 1].map(|i| format!("(({})*({})+({})*({}))", c[0], top[i], c[1], low[i]));
    }
    let pair = |i: usize| [["1", "0"], ["0", "1"]][i].map(String::from);
    match k {
        0 => pair(0),
        -1 => pair(1),
        k if k > 0 => {
            let [a, b] = f.next.map(|t| filled(t, &shifted(n, k - 1), x));
            let (p, q) = (reduced(f, n, k - 1, 0, x), reduced(f, n, k - 2, 0, x));
            [0, 1].map(|i| format!("(({a})*({})+({b})*({}))", p[i], q[i]))
        }
        k => {
            let [a, b] = f.next.map(|t| filled(t, &shifted(n, k + 1), x));
            let (p, q) = (reduced(f, n, k + 2, 0, x), reduced(f, n, k + 1, 0, x));
            [0, 1].map(|i| format!("((({})-({a})*({}))/({b}))", p[i], q[i]))
        }
    }
}

/// $u=F_n$・$v=F_{n-1}$ の入った式の微分 `@diff(x,k) (…)` を、$u',v'$ を $u,v$ の式に直して開く（$\frac d{dx}(x^nJ_n)$ など）。
/// 読めない形なら None
fn opened(text: &str, f: &Family, n: &str, x: &str, sheet: &Sheet) -> Option<String> {
    let mut now = text.to_string();
    let slopes = [0, -1].map(|k| {
        let [a, b] = reduced(f, n, k, 1, x);
        format!("(({a})*{{atomu}}+({b})*{{atomv}})")
    });
    for _ in 0..16 {
        let s = Scan::new(&now)?;
        let moving = |a: usize, b: usize| (a..b).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if v == "atomu" || v == "atomv"));
        // いちばん内側の微分から
        let found = (0..s.len_tokens()).rev().find_map(|k| {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
                return None;
            }
            let end = s.close(k + 1)?;
            let last = s.close(end + 1).filter(|_| s.tok(end + 1) == Some(&Tok::LParen))?;
            moving(end + 1, last).then_some((k, end, last))
        });
        let Some((k, end, last)) = found else {
            // 括弧の無い中身・ほかの文字での微分が残っていれば読まない
            return Some(now);
        };
        let args = s.arguments(k + 1, end);
        let times = match args.as_slice() {
            [v] if v.trim() == x => 1,
            [v, t] if v.trim() == x => t.trim().parse::<usize>().ok().filter(|t| (1..=4).contains(t))?,
            _ => return None,
        };
        // 後ろに因子が続く @diff(x) (a)(b) は、中身がどこまでか決まらない
        if !matches!(s.tok(last + 1), None | Some(Tok::RParen | Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Star | Tok::Slash)) {
            return None;
        }
        let mut body = s.chars(s.start(end + 1), s.end(last));
        for _ in 0..times {
            // u・v を定数とみなした微分と、u'・v' の分
            body = format!("({})", super::solutions::closed(&format!("(@diff({x}) {body})+(@diff({{atomu}}) {body})*{}+(@diff({{atomv}}) {body})*{}", slopes[0], slopes[1]), sheet)?);
        }
        now = format!("{}{body}{}", s.chars(0, s.start(k)), s.chars(s.end(last), s.len()));
        if now.len() > 60_000 {
            return None;
        }
    }
    None
}

/// 頭の `@forall(n∈ℕ)`・`@forall(x)` を外す。範囲が ℕ・ℤ・ℝ・正の数のほかなら None
fn body(line: &str) -> Option<(&str, Vec<String>)> {
    let (mut rest, mut names) = (line.trim(), Vec::new());
    while let Some(r) = rest.strip_prefix("@forall") {
        let end = crate::views::set_of_sets::matching(r)?;
        let head = &r[1..end];
        let (n, set) = head.split_once('∈').map_or((head, "ℝ"), |(n, s)| (n, s.trim()));
        if !matches!(set, "ℝ" | "ℕ" | "ℤ" | "(0,∞)" | "[0,∞)" | "ℕ_0" | "[-1,1]" | "(-1,1)") {
            return None;
        }
        names.push(n.trim().to_string());
        rest = r[end + 1..].trim_start();
    }
    Some((rest, names))
}

/// 番号を数にした 1 つの関数についての主張 $P_2(x)=\frac12(3x^2-1)$（$P_n$ は `P_(n)(x)=…` の行の族）
fn member(line: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains(['=', '∈', '⇒', ',']))?;
    let (head, rest) = l.trim().split_once('_')?;
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let x = rest.get(digits..)?.trim().strip_prefix('(')?.strip_suffix(')')?.trim();
    let own = sheet.lines.iter().any(|l| l.trim_start().starts_with(&format!("{head}_(")) && l.contains('=') && l.trim() != line);
    // この行も一覧に入っていれば、「P_2 の定義」と、族の式と合うかの注（今までの道）
    if sheet.others.iter().any(|l| l.trim() == line) {
        return None;
    }
    // 族の行が無ければ、T_1(x)=x は T_1 を決める行
    if digits == 0 || head.chars().count() != 1 || x.chars().count() != 1 || !own || sheet.params.contains_key(x) {
        return None;
    }
    // 右辺が数だけなら、x を求める方程式。同じ関数を決める 2 行目でもない
    let right = Scan::new(r)?;
    if right.uses(x).next().is_none() || sheet.lines.iter().any(|o| o.trim() != line && o.split_once('=').is_some_and(|(h, _)| h.trim() == l.trim())) {
        return None;
    }
    // この行そのものは、P_2 を決める行ではない（定義に入れると、どんな式とも等しくなる）
    let others: Vec<String> = sheet.lines.iter().filter(|o| o.trim() != line).cloned().collect();
    let sheet = &Sheet::new(sheet.params, &others, &[]);
    let found = with_definitions(sheet, || {
        let (t, a) = vanish::term_with(&format!("({l})-({r})"), sheet.params, &[x.to_string()]).ok()?;
        Some(vanish::decide(&t, &a, &[], sheet.params))
    })?;
    let kind = match found {
        Zero::Always(_) => format!("成り立つ（真）。どの {x} でも等しい（恒等式）"),
        Zero::Never(p, d) => format!("成り立たない（偽）。反例: {}（左 − 右 = {}）", vanish::point_text(&p), crate::critical::num_text(d)),
        _ => return None,
    };
    super::remember(vec![head.to_string()]);
    Some(answer(Answer { kind, latex: String::new() }))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if let Some(t) = member(line.trim(), sheet) {
        return Ok(Some(t));
    }
    let own = |f: &Family| !taken(sheet, f.name) && !sheet.lines.iter().any(|l| l.trim_start().starts_with(&format!("{}_", f.name)) && l.trim() != line.trim());
    if !FAMILIES.iter().any(|f| line.contains(&format!("{}_(", f.name)) && own(f)) {
        return Ok(None);
    }
    let Some((rest, _)) = body(line) else { return Ok(None) };
    if let Some(t) = orthogonal(rest, sheet) {
        return Ok(Some(t));
    }
    if rest.contains(['⇒', '⇔', '∧', '∨', '¬', '∈', '⦃', '<', '>', '≠', '≤', '≥', ';', '[']) || rest.contains("@int") || rest.contains("@sum") || rest.contains("@lim") {
        return Ok(None);
    }
    let Some((l, r)) = rest.split_once('=').filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
    let gap = format!("({l})-({r})");
    let Some(s) = Scan::new(&gap) else { return Ok(None) };
    let all: Vec<Called> = (0..s.len_tokens()).filter_map(|k| called(&s, k)).collect();
    let Some(first) = all.first() else { return Ok(None) };
    let f = &FAMILIES[first.family];
    if all.iter().any(|c| c.family != first.family || c.index != first.index || c.at != first.at || c.primes > 3) || !own(f) || sheet.params.contains_key(&first.index) || taken(sheet, &first.index) || taken(sheet, &first.at) {
        return Ok(None);
    }
    // P_n(x)=… は、名前を決める行
    if l.trim() == format!("{}_({})({})", f.name, first.index, first.at) && !r.contains(&format!("{}_(", f.name)) {
        return Ok(None);
    }
    // F_n = u、F_{n−1} = v と置いた式
    let (mut text, mut from) = (String::new(), 0);
    for c in &all {
        text += &s.chars(from, s.start(c.from));
        let [a, b] = reduced(f, &c.index, c.shift, 0, &c.at);
        let one = format!("(({a})*{{atomu}}+({b})*{{atomv}})");
        text += &if c.primes == 0 { one } else { format!("(@diff({},{}) {one})", c.at, c.primes) };
        from = s.end(c.to);
    }
    text += &s.chars(from, s.len());
    let Some(text) = opened(&text, f, &first.index, &first.at, sheet) else { return Ok(None) };
    // 番号のほかの使い方（J_n だけの文字）があれば、読まない
    let Some(names) = Scan::new(&text).map(|t| t.names()) else { return Ok(None) };
    let letters: Vec<String> = names.into_iter().filter(|n| !sheet.params.contains_key(n) && !taken(sheet, n) && !matches!(n.as_str(), "e" | "pi" | "i")).collect();
    if letters.iter().any(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())) {
        return Ok(None);
    }
    let found = with_definitions(sheet, || {
        let (t, a) = vanish::term_with(&text, sheet.params, &letters).ok()?;
        Some(vanish::decide(&t, &a, &[], sheet.params))
    });
    let (n, x) = (crate::expand::screen_name(&first.index), crate::expand::screen_name(&first.at));
    let whole = if f.any_order { "整数" } else { "番号" };
    let kind = match found {
        Some(Zero::Always(_)) => format!("成り立つ（真）。両辺が決まるどの {whole} {n}・どの {x} でも（{0}_{n}±₁ と {0}_{n}′ の漸化式で、{0}_{n} と {0}_({n}−1) の式に直すと、左右の係数が同じ）", f.name),
        Some(Zero::Never(p, _)) => {
            // 値を入れた差が、はっきり 0 でない n と x
            let Some(at) = counterexample(&text, first, sheet) else { return Ok(None) };
            let _ = p;
            format!("成り立たない（偽）。反例: {at}")
        }
        _ => return Ok(None),
    };
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// 小さい番号と x で、左右の差（u = F_n, v = F_{n−1} の式）がはっきり 0 でない所
fn counterexample(gap: &str, c: &Called, sheet: &Sheet) -> Option<String> {
    let f = FAMILIES[c.family].name;
    for n in 1..=3 {
        for x in ["0.5", "2", "0.75"] {
            let put = |t: &str, v: &str, by: &str| crate::basis::replaced(t, v, by);
            let t = put(gap, "atomu", &format!("({f}_{n}({x}))"))?;
            let t = put(&t, "atomv", &format!("({f}_{}({x}))", n - 1))?;
            let t = put(&put(&t, &c.index, &format!("({n})"))?, &c.at, &format!("({x})"))?;
            let Some(v) = crate::expand::isolated(|| crate::equation::eval_constant_with(&t, sheet.params)).ok().map(|v| v.0) else { continue };
            if v.is_finite() && v.abs() > 1e-6 {
                return Some(format!("{} = {n}、{} = {x} で 左 − 右 = {}", crate::expand::screen_name(&c.index), crate::expand::screen_name(&c.at), crate::critical::num_text(v)));
            }
        }
    }
    None
}

/// 直交性: 重みを付けた積の積分を、番号が違えば 0・同じなら $\int F_n^2w$ の式に直した文
fn orthogonal(rest: &str, sheet: &Sheet) -> Option<String> {
    if rest.matches("@int(").count() != 1 {
        return None;
    }
    let (given, claim) = match rest.split_once('⇒') {
        Some((g, c)) => (Some(crate::views::set_of_sets::bare(g).replace(' ', "")), crate::views::set_of_sets::bare(c).to_string()),
        None => (None, rest.to_string()),
    };
    let s = Scan::new(&claim)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int"))?;
    let end = s.close(k + 1)?;
    let args = s.arguments(k + 1, end);
    let [x, lo, hi] = args.as_slice() else { return None };
    let last = s.close(end + 1).filter(|_| s.tok(end + 1) == Some(&Tok::LParen))?;
    let inside = Scan::new(&s.chars(s.end(end + 1), s.start(last)))?;
    let all: Vec<Called> = (0..inside.len_tokens()).filter_map(|k| called(&inside, k)).collect();
    let first = all.first()?;
    let f = &FAMILIES[first.family];
    let [from, to, weight, square] = f.square?;
    let flat = |t: &str| t.chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')')).collect::<String>();
    if flat(lo) != from || flat(hi) != to || all.iter().any(|c| c.family != first.family || c.primes > 0 || c.at != x.trim()) || taken(sheet, f.name) {
        return None;
    }
    // 中身が、重み × F_m × F_n か（番号ごとの文字 {atoma}…）
    let mut kinds: Vec<(String, i64)> = Vec::new();
    let (mut text, mut at) = (String::new(), 0);
    for c in &all {
        let key = (c.index.clone(), c.shift);
        let i = kinds.iter().position(|k| *k == key).unwrap_or_else(|| {
            kinds.push(key);
            kinds.len() - 1
        });
        text += &inside.chars(at, inside.start(c.from));
        text += &format!("{{atom{}}}", ["u", "v", "w"].get(i)?);
        at = inside.end(c.to);
    }
    text += &inside.chars(at, inside.len());
    let product = match kinds.len() {
        1 => "{atomu}*{atomu}",
        2 => "{atomu}*{atomv}",
        _ => return None,
    };
    let w = filled(weight, "0", x.trim());
    let letters: Vec<String> = ["atomu", "atomv", x.trim()].map(String::from).to_vec();
    let same = with_definitions(sheet, || {
        let (t, a) = vanish::term_with(&format!("({text})-({product})*({w})"), &Default::default(), &letters).ok()?;
        Some(matches!(vanish::decide(&t, &a, &[], &Default::default()), Zero::Always(_)))
    })?;
    if !same {
        return None;
    }
    let (n, k) = &kinds[0];
    let equal = filled(square, &shifted(n, *k), x.trim());
    let value = if kinds.len() == 1 {
        if given.is_some() {
            return None;
        }
        equal
    } else {
        let (m, j) = &kinds[1];
        let differ = if m == n { k != j } else { *k == 0 && *j == 0 && given.as_deref().is_some_and(|g| [format!("{n}≠{m}"), format!("{m}≠{n}"), format!("{n}<{m}"), format!("{m}<{n}")].contains(&g.to_string())) };
        if !differ {
            return None;
        }
        "0".into()
    };
    // 積分を値に替えた等式
    let put = format!("{}({value}){}", s.chars(0, s.start(k_of(&s)?)), s.chars(s.end(last), s.len()));
    let (l, r) = put.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let mut names: Vec<String> = Scan::new(&put)?.names();
    names.retain(|v| !matches!(v.as_str(), "e" | "pi" | "i"));
    if names.iter().any(|v| sheet.params.contains_key(v) || taken(sheet, v)) {
        return None;
    }
    // どの番号でも同じか: 番号 0, 1, 2, … の値で外れなければ、式の計算で
    for i in 0..6 {
        let at = names.iter().try_fold(format!("({l})-({r})"), |t, v| crate::basis::replaced(&t, v, &format!("({i})")))?;
        let v = vanish::term_with(&at, &Default::default(), &[]).ok().and_then(|(t, _)| crate::exact::ball::value(&t, 64).ok()).map(|b| b.to_f64().0)?;
        if v.abs() > 1e-9 {
            let kind = format!("成り立たない（偽）。反例: {} = {i}（{}_{i} の直交性から、積分の値は左 − 右 = {} だけずれます）", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(" = "), f.name, crate::critical::num_text(v));
            return Some(answer(Answer { kind, latex: String::new() }));
        }
    }
    let zero = names.is_empty() || {
        let (t, a) = vanish::term_with(&format!("({l})-({r})"), &Default::default(), &names).ok()?;
        matches!(vanish::decide(&t, &a, &[], &Default::default()), Zero::Always(_))
    };
    zero.then(|| answer(Answer { kind: format!("成り立つ（真）。{} は、重み {} の付いた積分で直交し、番号が同じなら積分の値は {}", f.name, if weight == "1" { "1".into() } else { crate::generic::atoms::shown(&w) }, filled(square, n, x.trim()).replace("sqrt(pi)", "√π").replace('*', "")), latex: String::new() }))
}

fn k_of(s: &Scan) -> Option<usize> {
    (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int"))
}
