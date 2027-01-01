//! 上の行で種類を決めた整数・素数の文字の文: 「$p$ は素数」の下の $a^p\equiv a\pmod p$、$p\in\mathbb P$・$\gcd(a,p)=1$ の下の
//! $a^{p-1}\equiv1\pmod p$、$a,b\in\mathbb Z$ の下の $\gcd(a,b)\mid a+b$。
//!
//! | 上の行 | 読み |
//! |---|---|
//! | $p\in\mathbb P$・「$p$ は素数」・「$p$ は奇素数」・$n\in\mathbb N$・$a,b\in\mathbb Z$ | その文字の動く範囲 |
//! | $p>2$・$p\nmid a$・$\gcd(a,n)=1$・$a\equiv b\pmod n$（文字でつながる行） | 条件。「条件 ⇒ この行」にする |
//!
//! 範囲の行の無い文字は、法・指数・階乗・最大公約数の中なら自然数、ほかは整数と読む。$\left(\frac ap\right)$ は、$p$ が素数のとき
//! ルジャンドルの記号（奇素数で決まる値なので、$p>2$ を足す）。できた文は、ふつうの ∀ の文と同じ道が判定する。
//! 読めない条件の行があるときは、真のときだけ答える

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{parse_formula, BinOp, Expr, Formula, Rel};
use crate::views::set_of_sets::split;

pub(crate) const PRIMES: &str = "{vec_P}";

/// 文字の範囲の行: 文字・範囲・奇素数か
pub(crate) fn ranged(line: &str) -> Option<(Vec<String>, &'static str, bool)> {
    let names = |t: &str| -> Option<Vec<String>> {
        t.split([',', '、']).map(|n| {
            let n = n.trim().trim_matches('$');
            (n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_alphabetic())).then(|| n.to_string())
        }).collect()
    };
    if let Some((l, r)) = line.split_once('∈') {
        let range = match r.trim() {
            "ℤ" => "ℤ",
            "ℕ" => "ℕ",
            "ℚ" => "ℚ",
            "{vec_P}" | "{bb_P}" => PRIMES,
            _ => return None,
        };
        return Some((names(l)?, range, false));
    }
    if let Some((l, r)) = line.split_once('は') {
        let (range, odd) = match r.trim().trim_end_matches('。').trim_start_matches("異なる").trim_start_matches("相異なる") {
            "素数" => (PRIMES, false),
            "奇素数" | "奇数の素数" => (PRIMES, true),
            "自然数" | "正の整数" => ("ℕ", false),
            "整数" => ("ℤ", false),
            _ => return None,
        };
        return Some((names(l)?, range, odd));
    }
    // 画面は「p は素数」を isprime (p)=1 に直す
    let mut all = Vec::new();
    for p in split(line, |c| c == '∧') {
        all.extend(names(p.replace(' ', "").strip_prefix("isprime(")?.strip_suffix(")=1")?)?);
    }
    (!all.is_empty()).then_some((all, PRIMES, false))
}

/// 「n は奇数」・「n は偶数」の行（画面は mod (n,2)=1・0 に直す）の文字
fn parity(line: &str) -> Option<String> {
    let t = line.replace(' ', "");
    let n = t.strip_prefix("mod(")?.strip_suffix(",2)=1").or_else(|| t.strip_prefix("mod(")?.strip_suffix(",2)=0"))?;
    (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())).then(|| n.to_string())
}

/// 「m, n は奇数」の行（画面は `m, mod (n,2)=1` に直す）を、文字ごとの条件に
fn spread(line: &str) -> Option<String> {
    let (names, last) = line.rsplit_once(", mod").map(|(a, b)| (a, format!("mod{b}"))).or_else(|| line.rsplit_once(",mod").map(|(a, b)| (a, format!("mod{b}"))))?;
    let n = parity(&last)?;
    let value = last.trim_end().chars().last()?;
    let all: Option<Vec<&str>> = names.split(',').map(str::trim).map(|n| (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())).then_some(n)).collect();
    Some(all?.into_iter().chain([n.as_str()]).map(|n| format!("mod ({n},2)={value}")).collect::<Vec<_>>().join(", "))
}

/// 和・積・量化が動かす文字 `@sumset(d; …)`・`@sum(k,1,n)`・`@forall(a∈ℤ)`（自由な文字ではない）
pub(crate) fn bound_letters(row: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in row.split('@').skip(1) {
        let Some((word, rest)) = part.split_once('(') else { continue };
        if !word.chars().all(|c| c.is_ascii_alphabetic()) {
            continue;
        }
        if let Some((n, _)) = rest.split_once([';', ',', '∈']).filter(|(n, _)| n.trim().len() == 1) {
            out.push(n.trim().to_string());
        }
    }
    out
}

/// 1 文字の小文字（座標・$e$・$i$ のほか）
fn number(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "w" | "e" | "i")
}

/// 文の中で決まる、自然数の文字（法・指数・階乗・二項係数・最大公約数・数論の関数の中）
pub(crate) fn naturals(f: &Formula) -> Vec<String> {
    let out = std::cell::RefCell::new(Vec::new());
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            let mut v = Vec::new();
            match x {
                Expr::Bin(BinOp::Pow, _, k) => k.collect_vars(&mut v),
                Expr::Call(Func::Mod, a) if a.len() == 2 => a[1].collect_vars(&mut v),
                Expr::Call(Func::Gcd | Func::Lcm | Func::Totient | Func::Gamma | Func::NCr | Func::Moebius | Func::DivisorSigma, a) => a.iter().for_each(|a| a.collect_vars(&mut v)),
                _ => {}
            }
            out.borrow_mut().extend(v);
            None
        });
        None
    });
    out.into_inner()
}

/// 乗法的関数 $\varphi(mn)$・法の文字の累乗 $a^{\varphi(n)}$ のように、整数の文字でしか意味のない式があるか
fn arithmetic(f: &Formula) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || match x {
                Expr::Op { op, .. } => op == crate::parser::SUBCALL,
                Expr::Call(Func::Mod, v) => matches!(v.as_slice(), [e, Expr::Var(n)] if naturals_of(e).iter().any(|m| m == n)),
                _ => false,
            });
            None
        });
        None
    });
    hit.get()
}

/// 指数の文字
fn naturals_of(e: &Expr) -> Vec<String> {
    let out = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Pow, _, k) = x {
            k.collect_vars(&mut out.borrow_mut());
        }
        None
    });
    out.into_inner()
}

fn free(f: &Formula) -> Vec<String> {
    let mut v = Vec::new();
    f.collect_vars(&mut v);
    v.sort();
    v.dedup();
    v
}

/// 括弧で囲んだ分数 `(((a)/(p)))` の、下が `prime` の文字のものを、ルジャンドルの記号に
fn symbols(t: &str, prime: &dyn Fn(&str) -> bool) -> Option<String> {
    let c: Vec<char> = t.chars().collect();
    let close = |from: usize| -> Option<usize> {
        let mut depth = 0;
        (from..c.len()).find(|k| {
            depth += match c[*k] {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth == 0
        })
    };
    let (mut out, mut k, mut hit) = (String::new(), 0, false);
    while k < c.len() {
        let found = (|| {
            if c[k..].iter().take(3).collect::<String>() != "(((" || k > 0 && (c[k - 1] == '^' || c[k - 1] == '(') {
                return None;
            }
            let (end, top) = (close(k)?, close(k + 2)?);
            if c.get(top + 1) != Some(&'/') || c.get(top + 2) != Some(&'(') {
                return None;
            }
            let down = close(top + 2)?;
            if down + 2 != end {
                return None;
            }
            let (a, p): (String, String) = (c[k + 3..top].iter().collect(), c[top + 3..down].iter().collect());
            prime(p.trim()).then(|| (end, format!(" legendreSymbol ({a},{p})")))
        })();
        if let Some((end, t)) = found {
            out += &t;
            k = end + 1;
            hit = true;
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    hit.then_some(out)
}

/// $\varphi(n)$・$\sigma(n)$・$\tau(n)$・$\mu(n)$ を、数論の関数の名前に（その名前を決めたほかの行があれば、そのまま）
fn functions(t: &str, sheet: &Sheet, line: &str) -> Option<String> {
    const NAMES: [(&str, &str); 4] = [("phi", "totient("), ("sigma", "divisorSigma(1,"), ("tau", "divisorSigma(0,"), ("mu", "moebius(")];
    let mut now = t.to_string();
    let primes: Vec<String> = sheet.lines.iter().filter_map(|l| ranged(l.trim())).filter(|r| r.1 == PRIMES).flat_map(|r| r.0).collect();
    // 素数の文字の行 φ(p) = p − 1 は、φ を決める行ではなく、数論の関数の文
    let claimed = |l: &str, n: &str| primes.iter().any(|p| l.trim_start().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with(&format!("({p})"))));
    for (n, by) in NAMES {
        if sheet.params.contains_key(n) || sheet.lines.iter().filter(|l| l.trim() != line).any(|l| l.trim_start().trim_start_matches('{').starts_with(n) && l.contains('=') && !claimed(l, n)) {
            continue;
        }
        // 中の呼び出しから順に
        for _ in 0..8 {
            let Some(s) = crate::generic::Scan::new(&now) else { break };
            let at = (0..s.len_tokens()).rev().find(|k| matches!(s.tok(*k), Some(crate::parser::Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&crate::parser::Tok::LParen));
            let Some((k, end)) = at.and_then(|k| Some((k, s.close(k + 1)?))) else { break };
            now = format!("{} {by}{}){}", s.chars(0, s.start(k)), s.chars(s.start(k + 2), s.start(end)), s.chars(s.end(end), s.len()));
        }
    }
    (now != t).then_some(now)
}

/// $\#\{k\in\mathbb N\mid k\le n,\ \gcd(k,n)=1\}$ を $\varphi(n)$ に
fn coprime_count(t: &str) -> Option<String> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let (head, rest) = t.split_once("{count}(⦃").or_else(|| t.split_once("abs(⦃"))?;
    let (inner, tail) = rest.split_once("⦄)")?;
    let c: Vec<char> = inner.chars().collect();
    let k = c.first().filter(|c| c.is_ascii_lowercase())?;
    let n = inner.split_once("<=")?.1.chars().next().filter(|c| c.is_ascii_lowercase() && c != k)?;
    let plain = inner.replace(',', "∧").replace(['(', ')'], "");
    let want = |g: String| [format!("{k}∣{k}∈ℕ∧{k}<={n}∧{g}"), format!("{k}∣{k}∈ℕ∧{g}∧{k}<={n}"), format!("{k}∣1<={k}<={n}∧{g}")];
    [format!("gcd{k}∧{n}=1"), format!("gcd{n}∧{k}=1")].into_iter().flat_map(want).any(|w| w == plain).then(|| format!("{head} totient({n}){tail}"))
}

/// 両側が同じ文の「⇔」「⇒」か（ℤ/nℤ が体 ⇔ n が素数、を直したもの）
pub(super) fn same_sides(t: &str) -> Option<bool> {
    let plain = |t: &str| crate::views::set_of_sets::bare(t.trim()).replace(' ', "");
    ['⇔', '⇒'].into_iter().find_map(|c| match split(t, |x| x == c).as_slice() {
        [a, b] if plain(a) == plain(b) => Some(true),
        _ => None,
    })
}

/// 条件のつもりかもしれない行か: 1 文字の範囲・$\gcd(a,p)=1$・$p\nmid a$・$p\ne q$・片側が数だけの等式と合同式
fn condition(f: &Formula) -> bool {
    let constant = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.is_empty()
    };
    // 文字の 1 次式
    fn plain(e: &Expr) -> bool {
        match e {
            Expr::Var(_) | Expr::Num(_) => true,
            Expr::Neg(a) => plain(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => plain(a) && plain(b),
            _ => false,
        }
    }
    match f {
        Formula::Ne(..) | Formula::Not(_) => true,
        // n = 2k + 1
        Formula::Chain(c) if matches!(c.exprs.as_slice(), [Expr::Var(n), e] | [e, Expr::Var(n)] if c.rels == [Rel::Eq] && !e.uses_var(n)) => true,
        Formula::Chain(c) => match c.exprs.as_slice() {
            [Expr::Call(Func::Mod, v), Expr::Num(_)] if c.rels == [Rel::Eq] => match &v[0] {
                Expr::Bin(BinOp::Sub, a, b) => constant(a) && plain(b) || constant(b) && plain(a),
                a => plain(a),
            },
            v => v.iter().any(constant) && v.iter().all(|e| constant(e) || plain(e) || matches!(e, Expr::Call(Func::Gcd | Func::Lcm, a) if a.iter().all(|a| matches!(a, Expr::Var(_) | Expr::Num(_))))),
        },
        _ => false,
    }
}

/// $a,b\in\mathbb F_p$（$p$ は文字）の行の下の等式を、合同式の文と、文字の範囲の行に
fn residues(row: &str, above: &[&str]) -> Option<(String, Vec<String>)> {
    // `{vec_F}_(p)`・`{vec_F}_(p)^(×)` の p と、0 でない元か
    let field = |t: &str| -> Option<(String, bool)> {
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        let r = t.strip_prefix("{vec_F}_(").or_else(|| t.strip_prefix("{bb_F}_("))?;
        let (p, rest) = r.split_once(')')?;
        (p.len() == 1 && number(p)).then(|| (p.to_string(), !rest.is_empty())).filter(|_| matches!(rest, "" | "^(×)" | "^(∗)"))
    };
    let mut rows = Vec::new();
    let mut prime: Option<String> = None;
    let mut member = |names: &str, set: &str| -> Option<()> {
        let (p, unit) = field(set)?;
        prime.get_or_insert(p.clone());
        for n in names.split(',').map(str::trim) {
            rows.push(format!("{n}∈ℤ"));
            if unit {
                rows.push(format!("{p}∤{n}"));
            }
        }
        Some(())
    };
    for l in above {
        if let Some((n, s)) = l.split_once('∈') {
            member(n, s);
        }
    }
    let mut body = row;
    while let Some(r) = body.strip_prefix("@forall(").filter(|r| r.contains("_F}")) {
        let end = crate::views::set_of_sets::matching(&body["@forall".len()..])?;
        let (n, s) = r[..end - 1].split_once('∈')?;
        member(n, s)?;
        body = body["@forall".len() + end + 1..].trim_start();
    }
    let p = prime?;
    rows.insert(0, format!("{p}∈{PRIMES}"));
    // 等式 1 つずつを合同式に
    fn logic(t: &str, p: &str) -> Option<String> {
        for c in ['⇔', '⇒', '∨', '∧'] {
            let parts = split(t, |x| x == c);
            if parts.len() > 1 {
                return Some(parts.iter().map(|t| logic(t, p)).collect::<Option<Vec<_>>>()?.join(&c.to_string()));
            }
        }
        let inner = crate::views::set_of_sets::bare(t);
        if inner != t && split(inner, |c| c == '=').len() > 1 {
            return logic(inner, p);
        }
        let parts = split(t, |c| c == '=');
        let [a, b] = parts.as_slice() else { return None };
        (!a.is_empty() && !b.is_empty() && !t.contains(['<', '>', '≠'])).then(|| format!("mod(({a})-({b}),{p})=0"))
    }
    (!row.contains("mod(")).then(|| logic(body, &p)).flatten().map(|t| (t, rows))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), line.trim(), sheet, notes))
}

/// `row` は、一覧の行 `line`（かそれを直した文）
pub(super) fn told(row: &str, line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 範囲だけの行。1 文字の n∈ℤ は、元を 1 つ選ぶ行（今までの道）
    if let Some((names, range, odd)) = ranged(row) {
        let open = names.iter().all(|n| !sheet.params.contains_key(n) && !sheet.lines.iter().filter(|l| l.trim() != line).any(|l| l.trim().strip_prefix(n.as_str()).is_some_and(|r| r.trim_start().starts_with('='))));
        let (own, what) = (range == PRIMES, if odd { "奇素数" } else if range == PRIMES { "素数" } else if range == "ℕ" { "自然数" } else if range == "ℚ" { "有理数" } else { "整数" });
        return (open && (own || names.len() > 1)).then(|| answer(Answer { kind: format!("{} は{what}です（下の行の条件に使います）", names.join("、")), latex: String::new() }));
    }
    let prime = split(row, |c| c == '∈').as_slice().last().is_some_and(|r| r.trim() == PRIMES) && !row.contains('@');
    if let Some(all) = spread(row) {
        let names: Vec<String> = all.split(", ").filter_map(parity).collect();
        return Some(answer(Answer { kind: format!("{} は{}です（下の行の条件に使います）", names.join("、"), if all.ends_with('1') { "奇数" } else { "偶数" }), latex: String::new() }));
    }
    let statement = prime || row.contains("mod(") || row.contains(['∣', '∤', '=', '<', '>', '≤', '≥', '≠', '⇒', '⇔']);
    if !statement || row.contains(['⦃', '⟦', ';', '…', '\'', '⊆', '∪', '∩']) && !row.contains("@sumset(") && coprime_count(row).is_none() || row.starts_with("@prob") {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == line).unwrap_or(sheet.lines.len());
    let spread_out: Vec<String> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != line && !l.is_empty()).map(|l| spread(l).unwrap_or_else(|| l.to_string())).collect();
    let above: Vec<&str> = spread_out.iter().map(String::as_str).collect();
    // 𝔽_p の元の等式は、p を法とする合同式
    if let Some((text, line_rows)) = residues(row, &above) {
        let given: Vec<String> = sheet.lines[..end].iter().map(|l| l.trim().to_string()).filter(|l| *l != line && !l.contains("{vec_F}") && !l.contains("{bb_F}")).chain(line_rows).chain([text.clone()]).collect();
        let more = Sheet::new(sheet.params, &given, std::slice::from_ref(&text));
        let out = told(&text, &text, &more, notes)?;
        notes.push("𝔽_p の元の等式は、素数 p を法とする合同式と読みました".into());
        return Some(out);
    }
    let mut kinds: Vec<(String, &'static str)> = Vec::new();
    let mut odd: Vec<String> = Vec::new();
    let mut different: Vec<(String, String)> = Vec::new();
    for l in &above {
        if let Some((names, range, more)) = ranged(l) {
            if more {
                odd.extend(names.iter().cloned());
            }
            if l.contains("異なる") {
                different.extend(names.iter().enumerate().flat_map(|(k, p)| names[k + 1..].iter().map(move |q| (p.clone(), q.clone()))));
            }
            kinds.extend(names.into_iter().filter(|n| !sheet.params.contains_key(n)).map(|n| (n, range)));
        } else {
            kinds.extend(l.split(", ").map_while(parity).filter(|n| !sheet.params.contains_key(n)).map(|n| (n, "ℤ")));
        }
    }
    // 「p は素数 ⇒ …」の左の種類は、範囲の行と同じ。コンマで並べた条件は「かつ」
    let (mut shorter, turned_row) = (row.to_string(), row != line);
    if let [a, b] = split(row, |c| c == '⇒').as_slice() {
        let (mut left, before): (Vec<&str>, usize) = (Vec::new(), kinds.len());
        for part in split(a, |c| c == '∧' || c == ',') {
            match ranged(part).filter(|(_, r, _)| *r == PRIMES) {
                Some((names, range, _)) => kinds.extend(names.into_iter().filter(|n| !sheet.params.contains_key(n)).map(|n| (n, range))),
                None => left.push(part),
            }
        }
        let changed = kinds.len() > before || split(a, |c| c == ',').len() > 1;
        shorter = if !changed { row.to_string() } else if left.is_empty() { b.to_string() } else { format!("{}⇒{b}", left.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧")) };
    } else if let [a, b] = split(if split(row, |c| c == ',').len() > 1 { row } else { "" }, |c| c == '⇔').as_slice() {
        let joined = |t: &str| split(t, |c| c == ',').iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧");
        shorter = format!("({})⇔({})", joined(a), joined(b));
    }
    let row = shorter.as_str();
    // (2/p) = (−1)^{…} の p は、書いていなくても奇素数
    let signs = row.replace(' ', "").contains("(-1)^(") || row.contains("mod(");
    let bare = std::cell::RefCell::new(Vec::<String>::new());
    let prime = |n: &str| {
        if kinds.iter().any(|(m, r)| m == n && *r == PRIMES) || row.contains(&format!("@forall({n}∈{PRIMES})")) {
            return true;
        }
        let open = signs && matches!(n, "p" | "q") && !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !kinds.iter().any(|(m, _)| m == n);
        if open && !bare.borrow().iter().any(|m| m == n) {
            bare.borrow_mut().push(n.to_string());
        }
        open
    };
    let turned = symbols(row, &prime);
    // φ(n) = #{k ≤ n ∣ gcd(k, n) = 1} の右辺
    let counted = coprime_count(turned.as_deref().unwrap_or(row));
    let turned_row = turned_row || counted.is_some();
    let turned = turned.or_else(|| counted.clone());
    let own = counted.or_else(|| turned.clone()).unwrap_or_else(|| row.to_string());
    let bare = bare.into_inner();
    let f = parse_formula(&own, &[]).ok()?;
    // 名前・数列・関数を決める行 k=2m+1・a_n=2n は、主張ではない
    if let Formula::Chain(c) = &f {
        let typed = |n: &str| kinds.iter().any(|(m, _)| m == n);
        let defines = match &c.exprs[0] {
            Expr::Var(n) => !typed(n) && c.exprs[1..].iter().all(|e| !e.uses_var(n)),
            Expr::Index { name, .. } | Expr::Apply { name, .. } => sheet.lines.iter().filter(|l| l.trim() != line).all(|l| !l.trim().starts_with(name.as_str())),
            _ => false,
        };
        if defines && c.rels == [Rel::Eq] {
            return None;
        }
    }
    let mut letters = free(&f);
    // 積分・極限の主張の、番号の文字の範囲は、letter_conditions.rs
    if row.contains("@int(") || row.contains("@lim(") {
        return None;
    }
    // 座標・決めた名前のある行は、ほかの道
    // （letter_rows::has_row は、この段ではまだ前に読んだ行の記録なので使わない）
    let function = |n: &str| sheet.lines.iter().any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with('(') && l.contains('=')));
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || !matches!(n, "phi" | "sigma" | "tau" | "mu") && function(n);
    let bound = bound_letters(&own);
    // x ≡ 2 (mod 3), x ≡ 3 (mod 5) ⇔ x ≡ 8 (mod 15) の x は整数
    let solved = letters.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z")) && !letters.is_empty() && row.contains("mod(") && !row.contains('@') && matches!(f, Formula::Implies(..) | Formula::Iff(..));
    letters.retain(|n| !decided(n) && !bound.contains(n));
    let typed = |n: &String| kinds.iter().any(|(m, _)| m == n);
    // 自分の ∀p∈ℙ の中の、範囲の無い文字 a
    let words = |t: &str| t.contains("mod(") || t.contains("%%") || t.contains(['∣', '∤']) || t.contains("gcd") || t.contains("lcm");
    let ranged_inside = row.contains(&format!("∈{PRIMES})")) || row.contains("∈ℤ)") || row.contains("∈ℕ)");
    let linked = ranged_inside && above.iter().any(|l| words(l) && letters.iter().any(|n| crate::generic::uses(l, n)));
    let inner = ranged_inside && words(row);
    // 個数・イデアルから直した文（turned_row）の文字は、どれも整数
    // $a=qb+r$ の下の $\gcd(a,b)=\gcd(b,r)$: 整数の言葉のある文の文字は、等式の行でつながる文字も整数
    let tied = words(row) && !row.contains('@') && above.iter().any(|l| {
        let used = crate::generic::Scan::new(l).map(|s| s.names()).unwrap_or_default();
        l.contains('=') && !l.contains(['@', '_', '(', '⦃', '⟦', ';', '⇒', '⇔']) && used.len() > 1 && used.iter().all(|n| number(n)) && letters.iter().any(|n| used.contains(n))
    });
    // $\varphi(n^2)=n\varphi(n)$: 文字 1 つの、オイラーの関数の等式（ほかの文字との積 $\varphi(mn)$ は、決めていない関数の性質とも読む）
    let euler = matches!(letters.as_slice(), [n] if matches!(n.as_str(), "n" | "m" | "k" | "p")) && row.matches("phi").count() > 1 && !row.contains('@') && functions(&own, sheet, line).is_some();
    if letters.is_empty() || !(turned_row || solved || euler || tied && letters.iter().all(|n| number(n)) || letters.iter().any(typed) || !bare.is_empty() || (inner || linked || words(row) && !row.contains('@') && above.iter().any(|l| words(l) && letters.iter().any(|n| crate::generic::uses(l, n))) || !row.contains('@') && arithmetic(&f) && (words(row) || above.iter().any(|l| words(l) && letters.iter().any(|n| crate::generic::uses(l, n))))) && letters.iter().all(|n| number(n))) {
        return None;
    }
    let rounded = (row.contains("floor(") || row.contains("ceil(")) && !words(row);
    let number = |n: &str| number(n) || rounded && matches!(n, "x" | "y" | "z") || matches!(n, "x" | "y" | "z") && words(row) && !inner;
    // 文字でつながる条件の行
    let mut given: Vec<(String, Formula)> = Vec::new();
    let mut unread = false;
    // 数列を決める行 b_n=gcd(n,a) は、条件ではない
    let named_term = |l: &str| l.split_once('=').is_some_and(|(h, _)| matches!(crate::parser::parse(h.trim()), Ok(Expr::Index { .. }))) && !l.contains("mod(");
    let rows: Vec<&&str> = above.iter().filter(|l| ranged(l).is_none() && !named_term(l)).collect();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|k| !used[*k] && letters.iter().any(|n| crate::generic::uses(rows[*k], n))) {
        used[k] = true;
        for part in split(rows[k], |c| c == ',') {
            let plain = !part.contains(['@', '⦃', '⟦', '∈', '…', '\'', ';']);
            match parse_formula(part.trim(), &[]).ok().filter(|_| plain) {
                Some(g) if free(&g).iter().all(|n| decided(n) || typed(n) || number(n)) && !matches!(&g, Formula::Set(_)) => {
                    letters.extend(free(&g).into_iter().filter(|n| !decided(n)));
                    given.push((part.trim().to_string(), g));
                }
                _ => unread = true,
            }
        }
    }
    letters.sort();
    letters.dedup();
    if !letters.iter().all(|n| typed(n) || number(n)) || letters.len() > 6 || given.len() > 8 {
        return None;
    }
    let mut inside: Vec<String> = given.iter().map(|g| &g.1).chain([&f]).flat_map(naturals).collect();
    if euler {
        inside.extend(letters.iter().cloned());
        notes.push("φ は、オイラーの関数（1 から n までの、n と互いに素な数の個数）と読みました".into());
    }
    let range = |n: &String| -> &'static str {
        kinds.iter().find(|(m, _)| m == n).map_or(if bare.contains(n) { PRIMES } else if rounded && matches!(n.as_str(), "x" | "y" | "z") { "ℝ" } else if inside.contains(n) { "ℕ" } else { "ℤ" }, |(_, r)| r)
    };
    let mut conditions: Vec<String> = given.iter().map(|g| format!("({})", g.0)).collect();
    // 記号の下の素数は奇数
    for n in letters.iter().filter(|n| odd.contains(n) || turned.is_some() && own.contains(&format!(",{n})")) && range(n) == PRIMES) {
        conditions.push(format!("({n}>2)"));
    }
    conditions.extend(different.iter().filter(|(p, q)| letters.contains(p) && letters.contains(q)).map(|(p, q)| format!("({p}≠{q})")));
    if let [p, q] = bare.as_slice() {
        conditions.push(format!("({p}≠{q})"));
    }
    let heads: String = letters.iter().map(|n| format!("@forall({n}∈{}) ", range(n))).collect();
    // φ(p)=p−1 の行は、φ を決める行とも読めるので、数論の関数の名前で書く
    let own = functions(&own, sheet, line).unwrap_or(own);
    let conditions: Vec<String> = conditions.iter().map(|c| functions(c, sheet, line).unwrap_or_else(|| c.clone())).collect();
    let text = if conditions.is_empty() { format!("{heads}{own}") } else { format!("{heads}({}⇒({own}))", conditions.join("∧")) };

    let list = |r: &str, what: &str| {
        let v: Vec<&str> = letters.iter().filter(|n| range(n) == r).map(String::as_str).collect();
        (!v.is_empty()).then(|| format!("どの{what} {} でも", v.join("、")))
    };
    let said: Vec<String> = [list(PRIMES, if turned.is_some() || !odd.is_empty() { "奇素数" } else { "素数" }), list("ℕ", "自然数"), list("ℤ", "整数"), list("ℚ", "有理数"), list("ℝ", "実数")].into_iter().flatten().collect();
    let count = match given.len() {
        0 => String::new(),
        1 => "上の行を条件にしました。".into(),
        k => format!("上の {k} 行を条件にしました。"),
    };
    let note = format!("{count}{}と読みました", said.join("、"));
    let judged = || crate::expand::isolated(|| crate::judge::known(&parse_formula(&text, &[]).ok()?, sheet.params));
    if unread {
        return match judged() {
            Some((true, _)) => {
                notes.push(note);
                Some(text)
            }
            _ => Some(answer(Answer { kind: "真か偽か、この方法では決められません（上の行に、条件として読めないものがあります）".into(), latex: String::new() })),
        };
    }
    let named = matches!(&f, Formula::Chain(c) if matches!(c.exprs.as_slice(), [Expr::Var(_), _] | [_, Expr::Var(_)]) && c.rels == [Rel::Eq]);
    // スライダーの値での、文字 1 つの条件 gcd(n,a)=n（a = 12）
    let valued = given.is_empty() && letters.len() == 1 && matches!(&f, Formula::Chain(c) if c.rels == [Rel::Eq]) && free(&f).iter().any(|n| sheet.params.contains_key(n));
    if (given.is_empty() && different.is_empty() || named) && condition(&f) || condition(&f) && letters.len() == 1 || valued {
        if let Some((false, at)) = judged() {
            let at: Vec<String> = at.iter().map(|(n, v)| format!("{n} {v}")).collect();
            return Some(answer(Answer { kind: format!("{} についての条件です（どの値でも成り立つわけではありません{}）", letters.join("、"), if at.is_empty() { String::new() } else { format!("。満たさない例: {}", at.join("、")) }), latex: String::new() }));
        }
    }
    notes.push(note);
    Some(text)
}
