//! 階数が文字 $n$ の公式: 積の高階微分（ライプニッツの公式）$(fg)^{(n)}=\sum_{k=0}^n\binom nkf^{(k)}g^{(n-k)}$ と、テイラーの定理
//! $f(x)=\sum_{k=0}^{n-1}\frac{f^{(k)}(a)}{k!}(x-a)^k+\frac1{(n-1)!}\int_a^x(x-t)^{n-1}f^{(n)}(t)\,dt$・ラグランジュの剰余 $\frac{f^{(n)}(c)}{n!}(x-a)^n$。
//!
//! - 積: $f^{(i)}g^{(j)}$ はどれも独立なので、正しいのは係数が $\binom nk$ のときだけ。係数の式が二項係数の書き方のどれかなら真、
//!   違う $n,k$ があれば偽
//! - テイラー: 和の上の端を $m$ とすると、剰余は $\frac1{m!}\int_a^x(x-t)^mf^{(m+1)}(t)\,dt$ か $\frac{f^{(m+1)}(c)}{(m+1)!}(x-a)^{m+1}$。
//!   係数・べき・階数を、$n=1,\dots$ の値で比べる（どれも $n$ の階乗と 1 次式なので、数個で決まる）
//!
//! 引数を書かない $f^{(k)}$ も、$f^{(k)}(x)$ も同じ

use super::{answer, Answer};
use crate::eval::Params;
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{bare, matching, outside, split};

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

fn factorial(n: i64) -> f64 {
    (1..=n).map(|k| k as f64).product()
}

/// 数の式の値
fn value(text: &str, at: &[(&str, f64)]) -> Option<f64> {
    let mut p = Params::new();
    for (n, v) in at {
        p.insert((*n).into(), num_complex::Complex64::new(*v, 0.0));
    }
    let v = crate::expand::isolated(|| crate::equation::eval_constant_with(text, &p)).ok()?;
    v.0.is_finite().then_some(v.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

/// 導関数 `f^((階数))(引数)` 1 つ: 始まり・終わり・階数・引数（無ければ空）
fn slope(t: &str, f: &str) -> Option<(usize, usize, String, String)> {
    // f(a)・f'(a) は階数 0・1
    for (at, _) in t.match_indices(f) {
        if t[..at].ends_with(|c: char| c.is_alphanumeric() || "@_{".contains(c)) {
            continue;
        }
        let mut end = at + f.len();
        let primes = t[end..].chars().take_while(|c| *c == '\'').count();
        end += primes;
        let mut order = primes.to_string();
        if let Some(r) = t[end..].strip_prefix("^((") {
            let close = matching(&t[end + 1..])?;
            order = r[..close - 3].to_string();
            end += close + 2;
        }
        let mut arg = String::new();
        if t[end..].starts_with('(') {
            let close = matching(&t[end..])?;
            arg = t[end + 1..end + close].to_string();
            end += close + 1;
        }
        return Some((at, end, order, arg));
    }
    None
}

/// 1 つ目の導関数を 1 に替えた文
fn without(t: &str, s: &(usize, usize, String, String)) -> String {
    format!("{}(1){}", &t[..s.0], &t[s.1..])
}

fn sum_parts(t: &str) -> Option<(String, String, String, String)> {
    let r = t.strip_prefix("@sum(")?;
    let end = matching(&t[4..])?;
    let [v, lo, hi] = <[&str; 3]>::try_from(split(&r[..end - 1], |c| c == ',')).ok()?;
    Some((v.into(), lo.into(), hi.into(), t[4 + end + 1..].into()))
}

/// $(fg)^{(n)}=\sum_{k=0}^n\binom nkf^{(k)}g^{(n-k)}$
fn product(t: &str) -> Option<String> {
    let (l, r) = t.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (l, r) = if l.starts_with("@sum(") { (r, l) } else { (l, r) };
    // 左辺の積と階数
    let (inside, n) = if let Some(rest) = l.strip_prefix("@diff(x,") {
        let end = matching(&l[5..])? + 5;
        (bare(&l[end + 1..]).to_string(), rest[..end - 8].to_string())
    } else {
        let end = matching(l)?;
        (l[1..end].to_string(), l[end + 1..].strip_prefix("^((")?.strip_suffix("))")?.to_string())
    };
    if n.len() != 1 || !n.starts_with(|c: char| "nmN".contains(c)) {
        return None;
    }
    let plain = inside.replace("(x)", "").replace('*', "").replace('·', "");
    let mut two = plain.chars();
    let (f, g) = (two.next()?.to_string(), two.next()?.to_string());
    if two.next().is_some() || f == g || ![&f, &g].iter().all(|s| "fghuvwFG".contains(s.as_str())) {
        return None;
    }
    let (k, lo, hi, body) = sum_parts(r)?;
    let (lo, a) = (lo.parse::<i64>().ok()?, slope(&body, &f)?);
    let left = without(&body, &a);
    let b = slope(&left, &g)?;
    let scale = without(&left, &b);
    if [&f, &g].iter().any(|s| slope(&scale, s).is_some()) || [&a.3, &b.3].iter().any(|x| !matches!(x.as_str(), "" | "x")) {
        return None;
    }
    for m in 0..=7i64 {
        let at = |k0: i64| [(n.as_str(), m as f64), (k.as_str(), k0 as f64)];
        let top = value(&hi, &at(0))?.round() as i64;
        let mut seen = vec![0.0; 9];
        for j in lo..=top {
            let (p, q) = (value(&a.2, &at(j))?, value(&b.2, &at(j))?);
            if !near(p + q, m as f64) || p < 0.0 || q < 0.0 {
                return Some(format!("成り立たない（偽）。{n} = {m} のとき、{k} = {j} の項の階数の和が {n} になりません"));
            }
            seen[p.round() as usize] += value(&scale, &at(j))?;
        }
        for (i, c) in seen.iter().enumerate().take(m as usize + 1) {
            let right = factorial(m) / (factorial(i as i64) * factorial(m - i as i64));
            if !near(*c, right) {
                let name = |f: &str, k: i64| if k == 0 { f.to_string() } else { format!("{f}{}", "′".repeat(k as usize)) };
                return Some(format!("成り立たない（偽）。反例: {n} = {m} のとき、{} {} の係数は左辺 {}・右辺 {}", name(&f, i as i64), name(&g, m - i as i64), crate::critical::num_text(right), crate::critical::num_text(*c)));
            }
        }
    }
    Some("成り立つ（真）。必要な回数だけ微分できるどの関数でも（ライプニッツの公式。係数が二項係数）".into())
}

/// 終わりまでの和 1 つと剰余 1 つのテイラーの定理
fn taylor(t: &str) -> Option<String> {
    let (mut t, mut chosen) = (t.to_string(), None::<String>);
    // ∃c∈(a,x)・∃θ∈(0,1)
    if let Some(r) = t.strip_prefix("@exists") {
        let end = matching(r)?;
        chosen = Some(r[1..end].split(['∈', ',']).next()?.to_string());
        t = bare(&r[end + 1..]).to_string();
    }
    let (l, r) = t.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let f = l.chars().next().filter(|c| "fghuF".contains(*c))?.to_string();
    let x = l.strip_prefix(&f)?.strip_prefix('(')?.strip_suffix(')')?.to_string();
    let parts: Vec<String> = split(r, |c| c == '+').into_iter().map(String::from).collect();
    if parts.len() < 2 || outside(r, |c| c == '-').iter().any(|_| true) {
        return None;
    }
    // 剰余は最後の部分
    let (rest, sums) = parts.split_last()?;
    let [sum] = sums else { return None };
    let (k, lo, hi, body) = sum_parts(sum)?;
    let (0, s) = (lo.parse::<i64>().ok()?, slope(&body, &f)?) else { return None };
    (s.2 == k && !s.3.is_empty() && s.3 != x).then_some(())?;
    let a = s.3.clone();
    let scale = without(&body, &s);
    let (x0, a0) = (1.7, if a == "0" { 0.0 } else { 0.4 });
    // 引数の文字（x・a+h の h）
    let mut names: Vec<(String, f64)> = Vec::new();
    for (k, c) in x.chars().chain(a.chars()).filter(|c| c.is_ascii_lowercase()).enumerate() {
        if !names.iter().any(|n| n.0 == c.to_string()) {
            names.push((c.to_string(), if c.to_string() == a { a0 } else if c.to_string() == x { x0 } else { 0.9 + k as f64 * 0.1 }));
        }
    }
    let env = |more: &[(&str, f64)]| -> Vec<(String, f64)> { names.iter().cloned().chain(more.iter().map(|m| (m.0.to_string(), m.1))).collect() };
    let at = |text: &str, more: &[(&str, f64)]| {
        let e = env(more);
        value(text, &e.iter().map(|p| (p.0.as_str(), p.1)).collect::<Vec<_>>())
    };
    let gap = at(&x, &[])? - at(&a, &[])?;
    for j in 0..6 {
        let want = gap.powi(j) / factorial(i64::from(j));
        if !near(at(&scale, &[(&k, f64::from(j)), ("n", 6.0)])?, want) {
            return Some(format!("成り立たない（偽）。{k} = {j} の項の係数が、テイラー展開の {} と違います", if j < 2 { format!("({x} − {a})^{j}") } else { format!("({x} − {a})^{j}/{j}!") }));
        }
    }
    let wrong = |what: &str, m: i64, n: i64| Some(format!("成り立たない（偽）。n = {n}（和が {m} 次まで）のとき、剰余の{what}が合いません"));
    if let Some(open) = rest.find("@int(") {
        let end = open + 4 + matching(&rest[open + 4..])?;
        let [v, from, to] = <[&str; 3]>::try_from(split(&rest[open + 5..end], |c| c == ',')).ok()?;
        let (from, to, inner) = (from.to_string(), to.to_string(), &rest[end + 1..]);
        let close = matching(inner)?;
        let (inner, after) = (&inner[1..close], &inner[close + 1..]);
        let d = slope(inner, &f)?;
        if d.3 != v || from != a || to != x {
            return None;
        }
        let whole = format!("{}({}){after}", &rest[..open], without(inner, &d));
        for n in 1..=6i64 {
            let m = at(&hi, &[("n", n as f64)])?.round() as i64;
            if m < 0 {
                continue;
            }
            if at(&d.2, &[("n", n as f64)])?.round() as i64 != m + 1 {
                return wrong("導関数の階数", m, n);
            }
            for s in [0.25, 0.6] {
                let t0 = at(&a, &[])? + gap * s;
                let want = (at(&x, &[])? - t0).powi(m as i32) / factorial(m);
                if !near(at(&whole, &[("n", n as f64), (v, t0)])?, want) {
                    return wrong("係数かべき", m, n);
                }
            }
        }
        return Some("成り立つ（真）。n 回微分でき、導関数が連続などの関数でも（テイラーの定理の積分形の剰余）".into());
    }
    let d = slope(rest, &f)?;
    let point = &d.3;
    let c = chosen.clone().unwrap_or_else(|| point.clone());
    // 点は、c そのものか a+θ(x−a)
    let simple = *point == c || {
        let go = |s: f64| at(&point.replace(&format!("{{{}}}", crate::views::unwritten(&c)), "(q)").replace(&c, "(q)"), &[("q", s)]);
        go(0.0).is_some_and(|v| near(v, at(&a, &[]).unwrap_or(f64::NAN))) && go(1.0).is_some_and(|v| near(v, at(&x, &[]).unwrap_or(f64::NAN)))
    };
    if !simple || *point == a || *point == x {
        return None;
    }
    let scale = without(rest, &d);
    for n in 1..=6i64 {
        let m = at(&hi, &[("n", n as f64)])?.round() as i64;
        if m < 0 {
            continue;
        }
        if at(&d.2, &[("n", n as f64)])?.round() as i64 != m + 1 {
            return wrong("導関数の階数", m, n);
        }
        if !near(at(&scale, &[("n", n as f64)])?, gap.powi(m as i32 + 1) / factorial(m + 1)) {
            return wrong("係数かべき", m, n);
        }
    }
    Some(format!("成り立つ（真）。n 回微分できるどの関数でも（テイラーの定理。{} は {a} と {x} の間の、ある点）", if chosen.is_some() && *point != c { format!("f⁽ⁿ⁾ の中の {}", crate::expand::screen_name(point)) } else { crate::expand::screen_name(point) }))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line, sheet))
}

fn told(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@sum(") || !line.contains("^((") || line.contains(['∞', '⇒', '⇔', ';', '⦃', '<', '>', '≤', '≥']) {
        return None;
    }
    let t = tight(line);
    let used = ["f", "g", "h", "u", "v", "w", "F", "G"];
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line.trim()).cloned().collect();
    let functions = super::functions(&others);
    if used.iter().any(|n| crate::generic::uses(&t, n) && (sheet.params.contains_key(*n) || crate::expand::is_defined(n) || functions.contains_key(*n))) || sheet.params.contains_key("n") || sheet.params.contains_key("x") || sheet.params.contains_key("a") {
        return None;
    }
    let kind = product(&t).or_else(|| taylor(&t))?;
    Some(answer(Answer { kind, latex: String::new() }))
}
