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

const PRIMES: &str = "{vec_P}";

/// 文字の範囲の行: 文字・範囲・奇素数か
fn ranged(line: &str) -> Option<(Vec<String>, &'static str, bool)> {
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
    for (n, by) in NAMES {
        if sheet.params.contains_key(n) || sheet.lines.iter().filter(|l| l.trim() != line).any(|l| l.trim_start().trim_start_matches('{').starts_with(n) && l.contains('=')) {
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
        Formula::Chain(c) => match c.exprs.as_slice() {
            [Expr::Call(Func::Mod, v), Expr::Num(_)] if c.rels == [Rel::Eq] => match &v[0] {
                Expr::Bin(BinOp::Sub, a, b) => constant(a) && plain(b) || constant(b) && plain(a),
                a => plain(a),
            },
            v => v.iter().any(constant) && v.iter().all(|e| constant(e) || plain(e) || matches!(e, Expr::Call(Func::Gcd | Func::Lcm, _))),
        },
        _ => false,
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), line.trim(), sheet, notes))
}

/// `row` は、一覧の行 `line`（かそれを直した文）
pub(super) fn told(row: &str, line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 範囲だけの行。1 文字の n∈ℤ は、元を 1 つ選ぶ行（今までの道）
    if let Some((names, range, odd)) = ranged(row) {
        let open = names.iter().all(|n| !sheet.params.contains_key(n) && !sheet.lines.iter().filter(|l| l.trim() != line).any(|l| l.trim().strip_prefix(n.as_str()).is_some_and(|r| r.trim_start().starts_with('='))));
        let (own, what) = (range == PRIMES, if odd { "奇素数" } else if range == PRIMES { "素数" } else if range == "ℕ" { "自然数" } else { "整数" });
        return (open && (own || names.len() > 1)).then(|| answer(Answer { kind: format!("{} は{what}です（下の行の条件に使います）", names.join("、")), latex: String::new() }));
    }
    let statement = row.contains("mod(") || row.contains(['∣', '∤', '=', '<', '>', '≤', '≥', '≠', '⇒', '⇔']);
    if !statement || row.contains(['⦃', '⟦', ';', '…', '\'', '⊆', '∪', '∩']) && !row.contains("@sumset(") || row.starts_with("@prob") {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == line).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != line && !l.is_empty()).collect();
    let mut kinds: Vec<(String, &'static str)> = Vec::new();
    let mut odd: Vec<String> = Vec::new();
    for l in &above {
        if let Some((names, range, more)) = ranged(l) {
            if more {
                odd.extend(names.iter().cloned());
            }
            kinds.extend(names.into_iter().filter(|n| !sheet.params.contains_key(n)).map(|n| (n, range)));
        } else if let Some(n) = parity(l).filter(|n| !sheet.params.contains_key(n)) {
            kinds.push((n, "ℤ"));
        }
    }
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
    let own = turned.clone().unwrap_or_else(|| row.to_string());
    let bare = bare.into_inner();
    let f = parse_formula(&own, &[]).ok()?;
    let mut letters = free(&f);
    // 座標・決めた名前のある行は、ほかの道
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || super::letter_rows::has_row(n);
    letters.retain(|n| !decided(n));
    let typed = |n: &String| kinds.iter().any(|(m, _)| m == n);
    // 自分の ∀p∈ℙ の中の、範囲の無い文字 a
    let words = |t: &str| t.contains("mod(") || t.contains(['∣', '∤']) || t.contains("gcd") || t.contains("lcm");
    let ranged_inside = row.contains(&format!("∈{PRIMES})")) || row.contains("∈ℤ)") || row.contains("∈ℕ)");
    let linked = ranged_inside && above.iter().any(|l| words(l) && letters.iter().any(|n| crate::generic::uses(l, n)));
    let inner = ranged_inside && words(row);
    // 個数・イデアルから直した文の文字は、どれも整数
    let turned_row = row != line;
    if letters.is_empty() || !(turned_row || letters.iter().any(typed) || !bare.is_empty() || (inner || linked || !row.contains('@') && arithmetic(&f) && (words(row) || above.iter().any(|l| words(l) && letters.iter().any(|n| crate::generic::uses(l, n))))) && letters.iter().all(|n| number(n))) {
        return None;
    }
    let number = |n: &str| number(n) || matches!(n, "x" | "y" | "z") && words(row) && !inner;
    // 文字でつながる条件の行
    let mut given: Vec<(String, Formula)> = Vec::new();
    let mut unread = false;
    let rows: Vec<&&str> = above.iter().filter(|l| ranged(l).is_none()).collect();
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
    let inside: Vec<String> = given.iter().map(|g| &g.1).chain([&f]).flat_map(naturals).collect();
    let range = |n: &String| -> &'static str {
        kinds.iter().find(|(m, _)| m == n).map_or(if bare.contains(n) { PRIMES } else if inside.contains(n) { "ℕ" } else { "ℤ" }, |(_, r)| r)
    };
    let mut conditions: Vec<String> = given.iter().map(|g| format!("({})", g.0)).collect();
    // 記号の下の素数は奇数
    for n in letters.iter().filter(|n| odd.contains(n) || turned.is_some() && own.contains(&format!(",{n})")) && range(n) == PRIMES) {
        conditions.push(format!("({n}>2)"));
    }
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
    let said: Vec<String> = [list(PRIMES, if turned.is_some() || !odd.is_empty() { "奇素数" } else { "素数" }), list("ℕ", "自然数"), list("ℤ", "整数")].into_iter().flatten().collect();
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
    if given.is_empty() && condition(&f) || condition(&f) && letters.len() == 1 {
        if let Some((false, at)) = judged() {
            let at: Vec<String> = at.iter().map(|(n, v)| format!("{n} {v}")).collect();
            return Some(answer(Answer { kind: format!("{} についての条件です（どの値でも成り立つわけではありません{}）", letters.join("、"), if at.is_empty() { String::new() } else { format!("。満たさない例: {}", at.join("、")) }), latex: String::new() }));
        }
    }
    notes.push(note);
    Some(text)
}
