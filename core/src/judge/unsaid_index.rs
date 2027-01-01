//! ∀ を省いた文のうち、番号 $n$ の文と、条件を後ろに並べた文。
//!
//! | 行 | 読み |
//! |---|---|
//! | $0\le\frac{n!}{n^n}\le\frac1n$・$\left(1+\frac1n\right)^n<e$ | どの自然数 $n$ でも |
//! | $\left\lvert\frac{\sin n}n\right\rvert\le\frac1n\land\lim_{n\to\infty}\frac1n=0$ | $n$ の残る部分だけ、どの $n$ でも |
//! | $1+r+\cdots+r^{n-1}=\frac{1-r^n}{1-r},\ r\ne1$・$\lim_{n\to\infty}\frac{n^k}{a^n}=0,\ a>1$ | 条件を満たすどの値でも（$i,\dots,n$ は自然数、ほかは実数） |
//! | $\sup_nn<\infty$・$\inf_n\frac1n=0$ | 範囲を略した $n$ は自然数の全体 |
//!
//! $n\ge5$ のような、番号 1 文字と数だけの行は条件なので読まない

use super::unsaid::Full;
use super::Params;
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, outside, split};

fn counts(n: &str) -> bool {
    matches!(n, "i" | "j" | "k" | "l" | "m" | "n")
}

/// 決まっていない、束縛されない文字
fn free(text: &str, params: &Params) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let bound = s.bound(&|n| crate::expand::is_defined(n));
    let mut out: Vec<String> = s.names().into_iter().filter(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !bound.contains(n) && crate::expand::seq_def(n).is_none() && !crate::textbook::letter_rows::has_row(n)).collect();
    out.sort();
    out.dedup();
    Some(out)
}

fn related(s: &Scan) -> bool {
    s.outside(|t| matches!(t, Tok::Rel(_))) || s.outside(|t| matches!(t, Tok::Sym('≠')))
}

/// 辺に、文字 1 つと数の 1 次式でないものがあるか
fn rich(text: &str) -> bool {
    ["^(", "!", "sqrt(", "surd(", "@sum", "@prod", "ln", "log", "abs(", "…", "sin", "cos", "tan", "exp", "/", "_(", "nCr"].iter().any(|w| text.contains(w))
}

/// 1 文字の範囲 `a>1`・`abs(r)<1`・`0<r<1` の、文字と区間
fn interval(text: &str) -> Option<(String, String)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace('≤', "<=").replace('≥', ">=");
    let letter = |v: &str| { let v = crate::views::unwritten(v).to_string(); (Scan::new(&v)?.names() == [v.clone()]).then_some(v) };
    let number = |v: &str| Scan::new(v).is_some_and(|s| s.names().is_empty()) && !v.is_empty();
    if let Some((v, b)) = t.strip_prefix("abs(").and_then(|r| r.split_once(")<")) {
        let (b, open) = b.strip_prefix('=').map_or((b, true), |b| (b, false));
        number(b).then_some(())?;
        return Some((letter(v)?, if open { format!("(-({b}),{b})") } else { format!("[-({b}),{b}]") }));
    }
    for (sign, up, open) in [(">=", true, false), ("<=", false, false), (">", true, true), ("<", false, true)] {
        if let Some((a, b)) = t.split_once(sign) {
            if let (Some(v), true) = (letter(a), number(b)) {
                return Some((v, match (up, open) { (true, true) => format!("({b},∞)"), (true, false) => format!("[{b},∞)"), (false, true) => format!("(-∞,{b})"), _ => format!("(-∞,{b}]") }));
            }
            break;
        }
    }
    let (lo, rest) = t.split_once('<')?;
    let (rest, lo_open) = rest.strip_prefix('=').map_or((rest, true), |r| (r, false));
    let (v, hi) = rest.split_once('<')?;
    let (hi, hi_open) = hi.strip_prefix('=').map_or((hi, true), |r| (r, false));
    (number(lo) && number(hi)).then_some(())?;
    Some((letter(v)?, format!("{}{lo},{hi}{}", if lo_open { '(' } else { '[' }, if hi_open { ')' } else { ']' })))
}

/// 範囲を略した $\sup_n$ に、自然数の全体を補った文
fn bounds(source: &str, params: &Params) -> Option<String> {
    let mut out = source.to_string();
    for w in ["@choicesup(", "@choiceinf(", "@choicemax(", "@choicemin("] {
        for n in ["n", "k", "m"] {
            if !params.contains_key(n) {
                out = out.replace(&format!("{w}{n})"), &format!("{w}{n}∈ℕ)"));
            }
        }
    }
    (out != source).then_some(out)
}

/// 前の項だけで決まる数列の $\sup_na_n$・$\inf_na_n$: 増えていくなら、上限は極限・下限は初項
fn steady(source: &str, params: &Params) -> Option<Full> {
    let (up, rest) = [("@choicesup(", true), ("@choiceinf(", false)].into_iter().find_map(|(w, up)| source.trim().strip_prefix(w).map(|r| (up, r)))?;
    let (head, rest) = rest.split_once(')')?;
    let n = head.trim().trim_end_matches("∈ℕ");
    if !matches!(n, "n" | "k" | "m") {
        return None;
    }
    let (at, sign) = *outside(rest, |c| "=<>≤≥".contains(c)).first()?;
    let (term, tail) = (bare(&rest[..at]), &rest[at..]);
    let name = term.strip_suffix(&format!("_({n})")).filter(|a| a.chars().count() == 1)?;
    crate::expand::seq_def(name)?.single_step()?;
    let first = params.keys().filter_map(|p| crate::expand::split_subscript(p).filter(|(h, _)| *h == name)?.1.parse::<i64>().ok()).max()?;
    (first == 1).then_some(())?;
    let holds = |text: &str| {
        crate::expand::isolated(|| {
            let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
            super::known(&f, params)
        })
        .is_some_and(|k| k.0)
    };
    let rises = holds(&format!("@forall(n∈ℕ) {name}_(n)<={name}_(n+1)"));
    if !rises && !holds(&format!("@forall(n∈ℕ) {name}_(n+1)<={name}_(n)")) {
        return None;
    }
    // 極限が要るか、初項でよいか
    if up != rises {
        return Some(Full { text: format!("{}{tail}", crate::critical::num_text(params.get(&format!("{name}1")).or_else(|| params.get(&format!("{name}_1")))?.re).replace('−', "-")), note: format!("{name}_n は単調{}なので、{}は初項です", if rises { "増加" } else { "減少" }, if up { "上限" } else { "下限" }), both: true, integers: false });
    }
    let value = crate::views::set_of_sets::split(tail, |c| "=<>≤≥".contains(c)).last()?.trim().to_string();
    let same = sign == '=' && tail.trim_start_matches('=').trim() == value;
    let limit = |v: &str| crate::expand::isolated(|| crate::judge::settling::fate(name, params)).and_then(|f| f.goes()).zip(crate::expand::isolated(|| crate::equation::eval_constant_with(v, params)).ok()).map(|(a, b)| a - b.0);
    let gap = limit(&value)?;
    let note = format!("{name}_n は単調{}なので、{}は極限です", if rises { "増加" } else { "減少" }, if up { "上限" } else { "下限" });
    // ちょうど等しいかは、右辺が右辺の式の不動点か
    if gap.abs() < 1e-7 {
        let (f, _) = super::orbits::step(name, None, params)?;
        let v = crate::parser::parse(&value).ok()?;
        let at = f.substitute(&|x| (x == super::orbits::X).then(|| v.clone()));
        let fixed = crate::parser::Formula::Chain(crate::parser::Chain { exprs: vec![at, v], rels: vec![Rel::Eq], pos: vec![0; 2] });
        // 近くに、ほかの不動点が無い（傾きが 1 から離れている）
        let slope = crate::diff::diff(&f, super::orbits::X).ok()?;
        let steep = super::orbits::value(&slope.substitute(&|x| (x == super::orbits::X).then(|| crate::parser::parse(&value).ok()).flatten()), params)?;
        (crate::belongs::holds(&fixed, params) == Some(true) && same && (steep - 1.0).abs() > 0.01).then_some(())?;
        return Some(Full { text: format!("{value}={value}"), note, both: true, integers: false });
    }
    Some(Full { text: format!("{}{tail}", crate::critical::num_text(b_value(&value, params)? + gap).replace('−', "-")), note, both: true, integers: false })
}

fn b_value(v: &str, params: &Params) -> Option<f64> {
    crate::equation::eval_constant_with(v, params).ok().map(|v| v.0)
}

pub(super) fn read(source: &str, params: &Params) -> Vec<Full> {
    full(source, params).unwrap_or_default()
}

fn full(source: &str, params: &Params) -> Option<Vec<Full>> {
    if source.contains(['⇒', '⇔', '∨', '¬', '⦃', '∣', ';', '⟦', '\'', 'ʹ', '≡', '∼', '≈', '∪', '∩', '⊂', '⊆']) && !source.contains("∩[1,∞)") || source.contains("mod(") || source.contains("gcd") || source.contains("O(") || source.contains("o(") || source.contains("lcm") || source.contains("@forall") || source.contains("@exists") || source.contains("@toward") {
        return None;
    }
    // 漸化式の行そのもの $x_{n+1}=rx_n(1-x_n)$ は定義で、主張ではない（遠い項が計算できないときの誤りを、真に替えない）
    let head = source.split_once('=').map(|(h, _)| h.trim()).and_then(|h| h.split_once("_("));
    if head.is_some_and(|(name, index)| !index[..index.len().saturating_sub(1)].contains([')', '(']) && index.ends_with(')') && crate::expand::seq_def(name.trim()).is_some_and(|d| d.single_step().is_some())) {
        return None;
    }
    if let Some(full) = steady(source, params) {
        return Some(vec![full]);
    }
    if let Some(text) = bounds(source, params) {
        return Some(vec![Full { text, note: "n は自然数の全体を動くと読みました".into(), both: true, integers: false }]);
    }
    // ∈ は、@sup(x∈[0,1)) の範囲だけ
    let plain = ["@sup(x∈", "@inf(x∈", "@max(x∈", "@min(x∈"].iter().fold(source.to_string(), |t, w| t.replace(w, "@sup("));
    if plain.contains('∈') {
        return None;
    }
    let parts = split(source, |c| c == ',' || c == '∧');
    let whole = Scan::new(source)?;
    if !related(&whole) {
        return None;
    }
    // 漸化式の行そのもの（$a_{n+2}-5a_{n+1}+6a_n=0$ の形も）: 漸化式で決まる列なのに、ほかに書いた行が無い
    let defs = crate::expand::current_defs();
    let only_here = |v: &str| !defs.views.lines().iter().any(|l| l.trim() != source.trim() && l.contains('=') && l.contains(&format!("{v}_(")));
    let defining = |k: usize| matches!(whole.tok(k), Some(Tok::Var(v)) if whole.tok(k + 1) == Some(&Tok::Sub) && crate::expand::seq_def(v).is_some_and(|d| d.single_step().is_some()) && only_here(v));
    if (0..whole.len_tokens()).any(defining) {
        return None;
    }
    let all = free(source, params)?;
    // (1+x)^α=Σ… (|x|<1) は、ほかの文字もあるので図にならない
    let series = source.contains("@sum(") && source.contains('∞') && all.iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z"));
    // 座標は図、関数・行列の文字はほかの道
    let letter = |n: &String| n != "e" && !(matches!(n.as_str(), "y" | "z" | "w") || n == "x" && !series) && (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "f" | "g" | "h" | "u" | "v") || ["alpha", "beta", "gamma", "delta", "lambda", "theta", "mu", "rho", "sigma", "tau"].contains(&n.as_str()));
    if all.is_empty() || all.len() > 4 || !all.iter().all(letter) {
        return None;
    }
    let called = |n: &String| (0..whole.len_tokens()).any(|k| matches!(whole.tok(k), Some(Tok::Var(v)) if v == n) && whole.tok(k + 1) == Some(&Tok::Sub));
    // |S_n|=n^2 の S_n は、自分で決めるつもりかもしれない（row_hints.rs の案内のまま）
    if all.iter().any(called) || crate::textbook::permutations::free_letter().is_some_and(|v| all.contains(&v)) {
        return None;
    }
    // 決まっていない列 S_n のある行は、列の案内のまま
    let listed = |k: usize| matches!(whole.tok(k), Some(Tok::Var(v)) if whole.tok(k + 1) == Some(&Tok::Sub) && crate::expand::seq_def(v).is_none() && !crate::expand::is_defined(v));
    if (0..whole.len_tokens()).any(listed) {
        return None;
    }
    let (claims, limits): (Vec<&str>, Vec<&str>) = match parts.as_slice() {
        // 後ろの条件: 文字と数だけの範囲
        [first, rest @ ..] if !rest.is_empty() && split(source, |c| c == ',').len() > 1 && !source.contains('∧') && rest.iter().all(|r| !rich(&r.replace("abs(", "("))) => (vec![*first], rest.to_vec()),
        _ if split(source, |c| c == ',').len() > 1 => return None,
        all => (all.to_vec(), Vec::new()),
    };
    if !claims.iter().all(|c| Scan::new(c).is_some_and(|s| related(&s)) && rich(c)) {
        return None;
    }
    let moving: Vec<&String> = all.iter().filter(|n| counts(n)).collect();
    if moving.is_empty() && limits.is_empty() {
        return None;
    }
    // 条件の無い文は、番号だけ
    if limits.is_empty() && moving.len() != all.len() {
        return None;
    }
    let heads = |names: &[String]| names.iter().map(|n| if counts(n) { format!("@forall({n}∈ℕ) ") } else { format!("@forall({}∈ℝ) ", written(n)) }).collect::<String>();
    let list = |f: &dyn Fn(&str) -> bool| all.iter().filter(|n| f(n)).map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、");
    let said = [(list(&|n| !counts(n)), "実数"), (list(&counts), "自然数")].into_iter().filter(|x| !x.0.is_empty()).map(|(v, k)| format!("どの{k} {v} でも")).collect::<Vec<_>>().join("、");
    let text = if limits.is_empty() {
        // n の残る部分だけに ∀ を付ける
        let each: Vec<String> = claims.iter().map(|c| { let own = free(c, params).unwrap_or_default(); if own.is_empty() { format!("({c})") } else { format!("({}({c}))", heads(&own)) } }).collect();
        if let [one] = each.as_slice() { one[1..one.len() - 1].to_string() } else { each.join("∧") }
    } else {
        // 1 文字ずつの範囲は、区間に（⇒ の文より、ずっと速く決まる）
        let ranged = if limits.len() == 1 { interval(limits[0]) } else { None };
        match ranged {
            Some((v, range)) if !counts(&v) => {
                let rest: Vec<String> = all.iter().filter(|n| **n != v).cloned().collect();
                format!("{}@forall({}∈{range}) ({})", heads(&rest), written(&v), claims[0])
            }
            _ => format!("{}(({})⇒{})", heads(&all), limits.join("∧"), claims[0]),
        }
    };
    // 片側だけに n のある $n!>1000$ は、n の条件かもしれない
    let sides = |c: &str| {
        let at: Vec<usize> = outside(c, |c| "=<>≤≥≠".contains(c)).iter().map(|x| x.0).collect();
        let mut from = 0;
        let mut count = 0;
        for a in at.iter().copied().chain([c.len()]) {
            if a > from && free(&c[from..a], params).is_some_and(|v| !v.is_empty()) {
                count += 1;
            }
            from = a + c[a..].chars().next().map_or(0, char::len_utf8);
        }
        count
    };
    let both = !limits.is_empty() || claims.iter().any(|c| sides(c) > 1 || c.contains("@sum(") || c.contains('…') || c.contains("_("));
    let note = if limits.is_empty() { format!("∀ が省かれていると読みました（{said}）") } else { format!("条件を満たす、{said}と読みました") };
    let _ = (bare(source), Rel::Eq);
    Some(vec![Full { text, note, both, integers: false }])
}
