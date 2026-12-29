//! 1 行に並べた集合の漸化式 $K_{n+1}=\frac{K_n}4\cup\frac{K_n+3}4,\ K_0=[0,1]$ と、その段についての行。段の計算は `views/recursion.rs`。
//!
//! - 並べた行は、段の行と初めの段の行に分ける。番号の範囲だけの片（$n\ge0$・$n=0,1,2,\dots$）は、読むのに要らない
//! - 決めた漸化式の段の行 $K_1=[0,\frac14]\cup[\frac34,1]$ は、2 つ目の定義でなく、等しさの主張
//! - 段の行は、像の形 $\{\frac x4\mid x\in K_n\}\cup\{\frac{x+3}4\mid x\in K_n\}$ でも同じ
//! - 番号が文字の長さ $\lambda(K_n)$: 段の行が 1 次の写像 $f_i(x)=a_ix+b_i$ の合併で、初めの段が区間 $I$、$f_i(I)\subseteq I$ が（端のほかで）重ならなければ、
//!   どの段も $I$ の中なので、長さは毎回ちょうど $\sum\lvert a_i\rvert$ 倍。$\lambda(K_n)=\lvert I\rvert(\sum\lvert a_i\rvert)^{n-n_0}$ の式にする

use super::{fraction, interval, name_of, rational, Page, Told};
use crate::exact::num::Rat;
use crate::exact::poly::to_poly;
use crate::views::set_of_sets::{bare, braced, matching, split};

/// 左辺 `K_(n+1)`・`K_(n)` の、名前・文字・ずらし
fn head(left: &str) -> Option<(&str, &str, i64)> {
    let (name, index) = left.trim().split_once("_(")?;
    let index = index.strip_suffix(')')?.trim();
    let (l, s) = match index.find(['+', '-']) {
        Some(k) => (index[..k].trim(), index[k..].replace(' ', "").parse().ok()?),
        None => (index, 0),
    };
    (name_of(name).as_deref() == Some(name) && name_of(l).as_deref() == Some(l) && l.chars().count() == 1).then_some((name, l, s))
}

/// 左辺 `K_0`・`K_(0)` の、名前と番号
fn first(left: &str) -> Option<(&str, i64)> {
    let (name, index) = left.trim().split_once('_')?;
    let index = index.strip_prefix('(').and_then(|i| i.strip_suffix(')')).unwrap_or(index);
    (name_of(name).as_deref() == Some(name)).then_some((name, index.trim().parse().ok()?))
}

/// 段の行の右辺が、書き方だけで集合と分かるか
fn joined(text: &str) -> bool {
    text.contains(['∪', '∩', '∖', '△', '⦃', '∣'])
}

/// 初めの段の右辺（1 点の集合は、小数部分の字で届く。区間は、並びと読まれないように条件の形で）
fn start(text: &str) -> String {
    let t = text.trim();
    crate::textbook::braces::as_set(t).unwrap_or_else(|| if interval(t).is_some() { format!("⦃x∣x∈{t}⦄") } else { t.to_string() })
}

/// 並べた行を、段の行と、初めの段の行に
fn apart(line: &str) -> Option<(String, Vec<String>)> {
    let pieces = split(line, |c| c == ',');
    if pieces.len() < 2 {
        return None;
    }
    let mut step: Option<(&str, &str, String)> = None;
    let mut starts = Vec::new();
    let mut others = Vec::new();
    for p in &pieces {
        let Some((left, right)) = p.split_once('=') else {
            others.push(*p);
            continue;
        };
        if let Some((n, l, _)) = head(left).filter(|h| right.contains(&format!("{}_(", h.0))) {
            if step.replace((n, l, p.to_string())).is_some() {
                return None;
            }
        } else if let Some((n, k)) = first(left) {
            starts.push((n, k, start(right)));
        } else {
            others.push(*p);
        }
    }
    let (name, letter, text) = step?;
    let set = joined(text.split_once('=')?.1) || starts.iter().any(|s| joined(&s.2));
    if !set || starts.is_empty() || starts.iter().any(|s| s.0 != name) {
        return None;
    }
    // 残りは、番号の範囲だけ
    let about = |t: &&str| {
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        let rest = t.replace(letter, "");
        !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || "=<>≤≥∈ℕ…∞".contains(c))
    };
    others.iter().all(about).then(|| (text, starts.into_iter().map(|(n, k, r)| format!("{n}_{k}={r}")).collect()))
}

/// 一覧の漸化式の、段の行の右辺・文字・ずらしと、初めの段
fn recursion<'a>(name: &str, page: &'a Page) -> Option<(&'a str, &'a str, i64, Vec<(i64, &'a str)>)> {
    let (right, letter, shift) = page.lines.iter().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        let (n, l, s) = head(left)?;
        (n == name && right.contains(&format!("{name}_("))).then_some((right.trim(), l, s))
    })?;
    let starts: Vec<(i64, &str)> = page.lines.iter().filter_map(|l| l.split_once('=')).filter_map(|(h, r)| first(h).filter(|f| f.0 == name).map(|f| (f.1, r.trim()))).collect();
    (joined(right) || starts.iter().any(|s| joined(s.1) || interval(s.1).is_some() && split(right, |c| c == '∪').len() > 1)).then_some((right, letter, shift, starts))
}

/// 初めの段として決める、最後の番号（$F_{n+2}=F_{n+1}\cup F_n$ は 2 つなので、$F_0$ から始まれば 1）
fn given(name: &str, page: &Page) -> Option<i64> {
    let (right, letter, shift, starts) = recursion(name, page)?;
    let mark = format!("{name}_(");
    let lowest = right.match_indices(&mark).filter_map(|(k, m)| {
        let open = k + m.len() - 1;
        let end = open + matching(&right[open..])?;
        head(&right[k..=end]).filter(|h| h.1 == letter).map(|h| h.2)
    });
    Some(starts.iter().map(|s| s.0).min()? + shift - lowest.min()? - 1)
}

/// 行が、集合の漸化式の、初めの段より先の段についての主張 `K_1=…` か
pub(super) fn claimed(line: &str, page: &Page) -> bool {
    let read = || {
        let (name, k) = first(line.split_once('=')?.0)?;
        Some(k > given(name, page)?)
    };
    line.contains('_') && read() == Some(true)
}

/// 番号が文字の長さの、初めの長さ・倍・初めの番号
fn lengths(name: &str, page: &Page) -> Option<(Rat, Rat, i64)> {
    let (right, letter, shift, starts) = recursion(name, page)?;
    let (from, set) = *starts.iter().min_by_key(|s| s.0)?;
    let before = format!("{name}_({})", match shift - 1 {
        0 => letter.to_string(),
        s if s > 0 => format!("{letter}+{s}"),
        s => format!("{letter}{s}"),
    });
    // 初めの段は区間 1 つ（印の付いた ⦃x∣x∈([0,1])⦄ も）
    let own = braced(bare(set)).and_then(|i| i.split_once('∣')).and_then(|(v, c)| c.trim().strip_prefix(v.trim())?.trim_start().strip_prefix('∈').map(str::trim)).unwrap_or(set);
    let (a, _, b, _) = interval(bare(own))?;
    let (a, b) = (rational(a, page.params)?, rational(b, page.params)?);
    if a >= b {
        return None;
    }
    let mut images: Vec<(Rat, Rat)> = Vec::new();
    let mut ratio = Rat::ZERO;
    for p in split(right, |c| c == '∪') {
        // 像の形 {g(x) ∣ x∈K_n} は、g(K_n) と同じ
        let image = super::builder(p).filter(|(_, c)| c.contains(&before)).map(|(g, c)| {
            let v = c.strip_suffix(before.as_str())?.trim_end().strip_suffix('∈')?.trim();
            (name_of(v).as_deref() == Some(v)).then(|| crate::textbook::index_sets::put(g, v, "x"))?
        });
        let text = match image {
            Some(t) => t?,
            None => p.replace(&before, "x"),
        };
        if text.contains(&format!("{name}_")) || crate::generic::uses(&text, letter) || !crate::generic::uses(&text, "x") {
            return None;
        }
        let f = to_poly(&crate::exact::convert_source_with(&text, page.params, 100_000).0.ok()?.term, "x").filter(|f| f.deg() == 1)?;
        let at = |x: &Rat| f.lc() * x + f.eval(&Rat::ZERO);
        let (p, q) = (at(&a), at(&b));
        let (p, q) = if p < q { (p, q) } else { (q, p) };
        if p < a || q > b {
            return None;
        }
        ratio += &q - &p;
        images.push((p, q));
    }
    images.sort();
    // 端で触れるのは、長さに関わらない
    images.windows(2).all(|w| w[0].1 <= w[1].0).then(|| (&b - &a, ratio / (&b - &a), from))
}

/// 番号が決まっていない段の長さ `{lambda} (K_(n))` の、名前・文字・ずらし
fn stage_measure(t: &str, page: &Page) -> Option<(String, String, i64)> {
    let t = t.trim();
    let r = t.strip_prefix("{lambda}").or_else(|| t.strip_prefix("abs"))?.trim_start();
    let inner = r.strip_prefix('(').filter(|_| matching(r) == Some(r.len() - 1))?;
    let (n, l, s) = head(bare(&inner[..inner.len() - 1]))?;
    (!page.params.contains_key(l) && page.right(l).is_none()).then(|| (n.to_string(), l.to_string(), s))
}

/// $c\,r^n$ の形の式の $c$ と $r$（どちらも有理数。ほかの形なら None）
fn geometric(t: &crate::exact::term::Term, letter: &str) -> Option<(Rat, Rat)> {
    use crate::exact::term::Term;
    let one = || Rat::from(1);
    let raised = |b: &Rat, k: &Rat| -> Option<Rat> {
        let k = k.denominator().is_one().then(|| i64::try_from(k.numerator().clone()).ok())?.filter(|k| k.abs() <= 64)?;
        let mut v = one();
        for _ in 0..k.abs() {
            v *= b.clone();
        }
        if k < 0 { (v != Rat::ZERO).then(|| one() / v) } else { Some(v) }
    };
    Some(match t {
        Term::Num(q) => (q.clone(), one()),
        Term::Mul(v) => {
            let mut out = (one(), one());
            for x in v {
                let (c, r) = geometric(x, letter)?;
                out = (out.0 * c, out.1 * r);
            }
            out
        }
        Term::Pow(b, e) => {
            let (c, r) = geometric(b, letter)?;
            let e = to_poly(e, letter).filter(|e| e.deg() <= 1)?;
            let (at0, at1) = (e.eval(&Rat::ZERO), e.eval(&one()));
            let slope = &at1 - &at0;
            // (c r^n)^(s n + k): r^(s n²) が残るのは、読まない
            if slope != Rat::ZERO && r != one() {
                return None;
            }
            (raised(&c, &at0)?, raised(&c, &slope)? * raised(&r, &at0)?)
        }
        _ => return None,
    })
}

/// 行の全体が $\lambda(K_n)$ か、$\lambda(K_n)=\dots$ なら、その答え。等式は、初めの段の値と、番号を 1 進めた比で示す（帰納法）
fn settled(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    use crate::derivatives::{answer, Answer};
    // ∀n∈ℕ λ(K_n)=… も、番号が文字の行と同じ主張
    let line = match line.trim().strip_prefix("@forall(").and_then(|r| r.split_once(')')) {
        Some((range, body)) => {
            let letter = range.split('∈').next()?.trim();
            let any = stage_measure(body.split('=').next()?, page).or_else(|| stage_measure(body.split('=').nth(1)?, page));
            (any?.1 == letter && matches!(range.split_once('∈').map(|p| p.1.trim()), None | Some("ℕ" | "ℤ"))).then_some(body)?
        }
        None => line,
    };
    let own = |t: &str| stage_measure(t, page);
    let marks = crate::views::set_of_sets::outside(line, |c| "=<>≠≤≥∧∨⇒⇔∈".contains(c));
    let (measure, other) = match marks[..] {
        [] => (own(line)?, None),
        [(k, '=')] => match (own(&line[..k]), own(&line[k + 1..])) {
            (Some(m), None) => (m, Some(line[k + 1..].trim())),
            (None, Some(m)) => (m, Some(line[..k].trim())),
            _ => return None,
        },
        _ => return None,
    };
    let (name, letter, shift) = measure;
    let (size, ratio, first) = lengths(&name, page)?;
    // 段 k の長さ
    let at = |k: i64| {
        let mut v = size.clone();
        for _ in first..k {
            v *= ratio.clone();
        }
        v
    };
    let why = "どの段も初めの区間の中にあり、写した先が重ならないので、長さは段ごとに同じ倍になります";
    told.uses(&name);
    let shown = crate::expand::pretty_name(&name);
    let index = if shift == 0 { letter.clone() } else { format!("{letter}{}{}", if shift > 0 { '+' } else { '−' }, shift.abs()) };
    let left = if index.chars().count() == 1 { format!("λ({shown}_{index})") } else { format!("λ({shown}_{{{index}}})") };
    let power = if shift == first { letter.clone() } else { format!("{letter}{}{}", if shift > first { '+' } else { '−' }, (shift - first).abs()) };
    let Some(other) = other else {
        let one = Rat::from(1);
        let kind = match (ratio == one, size == one) {
            (true, _) => super::said(&size),
            (false, true) => format!("({})^({power})", super::said(&ratio)),
            _ => format!("{}·({})^({power})", super::said(&size), super::said(&ratio)),
        };
        return Some(answer(Answer { kind: format!("{left} = {kind}（{why}）"), latex: String::new() }));
    };
    let mut params = page.params.clone();
    // 値の決まっていない文字は、座標の x にして読む
    if letter != "x" && crate::generic::uses(other, "x") {
        return None;
    }
    params.remove("x");
    let other = crate::textbook::index_sets::put(other, &letter, "x")?;
    let term = crate::exact::convert_source_with(&other, &params, 100_000).0.ok()?.term;
    let n = |t: crate::exact::term::Term| crate::exact::diff::subst(&term, "x", &t);
    let int = crate::exact::term::Term::int;
    let from = first - shift;
    for k in from..from + 6 {
        let v = crate::exact::simplify::simplify(&n(int(k)), &Default::default(), Default::default(), &crate::exact::Budget::new(20_000));
        let (Some(v), want) = (v.as_rat(), at(k + shift)) else { return None };
        if *v != want {
            let stage = |k: i64| if (0..10).contains(&k) { format!("{shown}_{k}") } else { format!("{shown}_{{{k}}}") };
            return Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {letter} = {k}（λ({}) = {}、もう一方は {}）", stage(k + shift), super::said(&want), super::said(v)), latex: String::new() }));
        }
    }
    // 番号を 1 進めた比が、いつも同じ倍か
    let same = geometric(&term, "x").is_some_and(|(_, r)| r == ratio);
    same.then(|| answer(Answer { kind: format!("成り立つ（真）: {letter} = {from} で等しく、両辺とも {letter} を 1 増やすごとに {} 倍になります（{why}）", super::said(&ratio)), latex: String::new() }))
}

/// `{lambda} (K_(n))` を n の式に
fn measured(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    let mut free: Option<String> = None;
    while let Some((k, h)) = ["{lambda}", "abs"].iter().filter_map(|h| out[from..].find(h).map(|k| (k + from, *h))).min() {
        from = k + h.len();
        let rest = &out[from..];
        let lead = rest.len() - rest.trim_start().len();
        let Some(end) = rest[lead..].starts_with('(').then(|| matching(&rest[lead..])).flatten() else { continue };
        let inner = bare(&rest[lead + 1..lead + end]);
        let Some((name, letter, shift)) = head(inner) else { continue };
        // スライダーの番号は、段の集合を作って測る（今までの道）
        if page.params.contains_key(letter) || name_of(letter).is_some_and(|l| page.right(&l).is_some()) {
            continue;
        }
        let Some((size, ratio, first)) = lengths(name, page) else { continue };
        let power = match shift - first {
            0 => letter.to_string(),
            s if s > 0 => format!("{letter}+{s}"),
            s => format!("{letter}{s}"),
        };
        let one = Rat::from(1);
        let text = if size == one { format!("({})^({power})", fraction(&ratio)) } else { format!("({}*({})^({power}))", fraction(&size), fraction(&ratio)) };
        free = Some(letter.to_string());
        told.uses(name);
        let to = from + lead + end + 1;
        out.replace_range(k..to, &text);
        from = k + text.len();
        changed = true;
    }
    let letter = free?;
    told.note("どの段も初めの区間の中にあり、写した先が重ならないので、長さは段ごとに同じ倍になります");
    // 等式の両辺が c·rⁿ の形なら、初めの値と比で決まる
    let marks = crate::views::set_of_sets::outside(&out, |c| "=<>≠≤≥∧∨⇒⇔∈".contains(c));
    if let ([(k, '=')], Some(name)) = (&marks[..], told.names.last().cloned()) {
        let read = |t: &str| {
            let t = if letter == "x" { t.to_string() } else { crate::textbook::index_sets::put(t, &letter, "x")? };
            let mut params = page.params.clone();
            params.remove("x");
            geometric(&crate::exact::convert_source_with(&t, &params, 50_000).0.ok()?.term, "x")
        };
        if let (Some(p), Some(q)) = (read(&out[..*k]), read(&out[k + 1..])) {
            let first = lengths(&name, page).map_or(0, |l| l.2);
            let at = |v: &(Rat, Rat), n: i64| (0..n).fold(v.0.clone(), |a, _| a * v.1.clone());
            // 違う c·rⁿ は、続いた 2 つの番号のどちらかで違う
            let bad = (first.max(0)..first.max(0) + 2).find(|n| at(&p, *n) != at(&q, *n));
            let kind = match bad {
                Some(n) => format!("成り立たない（偽）。反例: {letter} = {n}（左辺 {}、右辺 {}）", super::said(&at(&p, n)), super::said(&at(&q, n))),
                None => format!("成り立つ（真）: 両辺とも {letter} を 1 増やすごとに {} 倍になり、初めの値も同じです", super::said(&p.1)),
            };
            return Some(crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() }));
        }
    }
    // 等式・不等式の行は、どの番号でも成り立つかの主張
    let claim = !crate::views::set_of_sets::outside(&out, |c| "=<>≠".contains(c)).is_empty() && !out.trim_start().starts_with('@');
    changed.then(|| if claim { format!("@forall({letter}∈ℕ) {}", out.trim()) } else { out })
}

/// 並べた行を分ける
pub(super) fn listed(line: &str, _: &Page, told: &mut Told) -> Result<Option<String>, String> {
    let Some((step, starts)) = line.contains("_(").then(|| apart(line)).flatten() else { return Ok(None) };
    // これから読む行だけにある漸化式も、初めの段を読むときに見えるように
    told.more.push(step.clone());
    told.more.extend(starts);
    Ok(Some(step))
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    if !line.contains('_') {
        return Ok(None);
    }
    if line.contains("{lambda}") || line.contains("abs") {
        let read = settled(line, page, told).or_else(|| measured(line, page, told));
        // λ(K_n) だけの行と、λ(K_n)=… の行
        let sides = split(line, |c| c == '=');
        let open = || if sides.len() <= 2 { sides.iter().find_map(|t| stage_measure(t, page)) } else { None };
        if let (None, Some((n, l, _))) = (&read, open()) {
            if recursion(&n, page).is_some() {
                if !line.contains("{lambda}") {
                    return Err(format!("|{n}_{l}| を {l} の式にできません。{l} のスライダーを足すか、|{n}_3| のように番号を数にすると計算します"));
                }
                return Err(format!("λ({n}_{l}) を {l} の式にできません（写した先が重ならないと示せないときは、段ごとに同じ倍になりません）。{l} のスライダーを足すか、λ({n}_3) のように番号を数にすると計算します"));
            }
        }
        return Ok(read);
    }
    let Some((left, right)) = line.split_once('=') else { return Ok(None) };
    let Some((name, k)) = first(left) else { return Ok(None) };
    if recursion(name, page).is_none() {
        return Ok(None);
    }
    let set = start(right);
    if given(name, page).is_none_or(|m| k <= m) {
        // 初めの段 S_0={0}
        return Ok((set != right.trim()).then(|| format!("{left}={set}")));
    }
    // 数直線の集合の段は、条件の形で書けば主張になる
    let t = bare(&set);
    if t.starts_with('⦃') && t.contains('∣') || page.size(t, 0) != Some(1) || t.starts_with(&format!("{name}_")) {
        return Ok(None);
    }
    Ok(Some(format!("{left}=⦃x∣x∈({t})⦄")))
}
