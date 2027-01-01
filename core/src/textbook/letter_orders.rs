//! 番号の文字の入った群・体の元の個数と、整数のイデアル・剰余類の群の同型を、整数の文に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\lvert\mathbb F_q\rvert$・$\lvert\mathbb F_q^\times\rvert$ | $q$・$q-1$ |
//! | $\lvert GL_n(\mathbb F_q)\rvert$・$\lvert SL_n(\mathbb F_q)\rvert$ | $\prod_{k=0}^{n-1}(q^n-q^k)$・それを $q-1$ で割ったもの |
//! | $\lvert S_n\rvert$・$\lvert A_n\rvert$・$\lvert D_n\rvert$ | $n!$・$\frac{n!}2$（$n\ge2$）・$2n$ |
//! | $\lvert\mathbb Z/n\mathbb Z\rvert$・$\lvert(\mathbb Z/n\mathbb Z)^\times\rvert$ | $n$・$\varphi(n)$ |
//! | $a\mathbb Z+b\mathbb Z$・$a\mathbb Z\cap b\mathbb Z$（等しい・含む） | 生成元 $\gcd(a,b)$・$\operatorname{lcm}(a,b)$（同じ生成元・割り切る） |
//! | $\mathbb Z/mn\mathbb Z\cong\mathbb Z/m\mathbb Z\times\mathbb Z/n\mathbb Z$ | 位数が等しく、$\gcd(m,n)=1$（中国剰余定理。巡回群の直積が巡回群になる条件） |
//!
//! 数だけの行は、今までどおり群・環の道が読む。$q$ の範囲を書いていなければ、素数と読む（注に書く）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::views::set_of_sets::split;

/// `(` で始まる所の、閉じる位置の次
fn past(c: &[char], from: usize) -> Option<usize> {
    let mut depth = 0;
    (from..c.len()).find(|k| {
        depth += match c[*k] {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    }).map(|k| k + 1)
}

fn lettered(t: &str) -> bool {
    Scan::new(t).is_some_and(|s| !s.names().is_empty())
}

/// 添字 `_(n)`・`_3` の中身と、残り
fn subscript(t: &str) -> Option<(String, &str)> {
    let t = t.strip_prefix('_')?;
    if t.starts_with('(') {
        let c: Vec<char> = t.chars().collect();
        let end = past(&c, 0)?;
        let at = t.char_indices().nth(end).map_or(t.len(), |x| x.0);
        return Some((t[1..at - 1].to_string(), &t[at..]));
    }
    let end = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    (end > 0).then(|| (t[..end].to_string(), &t[end..]))
}

/// 体 $\mathbb F_q$ の q と、残り
fn field(t: &str) -> Option<(String, &str)> {
    subscript(t.strip_prefix("{vec_F}").or_else(|| t.strip_prefix("{bb_F}"))?)
}

/// 読んだ個数の文と、q の文字・$n\ge2$ の要る番号
struct Count {
    text: String,
    field: Option<String>,
    from_two: Option<String>,
}

/// 絶対値の中身 → 個数
fn count(t: &str, sheet: &Sheet) -> Option<Count> {
    let plain = |text: String| Some(Count { text, field: None, from_two: None });
    let units = |r: &str| matches!(r, "^(×)" | "^(∗)" | "^(*)" | "^×" | "^∗");
    if let Some((q, rest)) = field(t) {
        let text = match rest {
            "" => format!("({q})"),
            r if units(r) => format!("(({q})-1)"),
            _ => return None,
        };
        return Some(Count { text, field: Some(q), from_two: None });
    }
    if let Some((special, rest)) = t.strip_prefix("GL").map(|r| (false, r)).or_else(|| t.strip_prefix("SL").map(|r| (true, r))) {
        let (n, rest) = subscript(rest)?;
        let (q, "") = field(rest.strip_prefix('(')?.strip_suffix(')')?)? else { return None };
        let all = match n.parse::<u32>() {
            Ok(n) if (1..=6).contains(&n) => (0..n).map(|k| format!("(({q})^({n})-({q})^({k}))")).collect::<Vec<_>>().join("*"),
            Ok(_) => return None,
            Err(_) => format!("(@prod(ʲ,0,({n})-1) (({q})^({n})-({q})^(ʲ)))").replace('ʲ', "j"),
        };
        return Some(Count { text: if special { format!("(({all})/(({q})-1))") } else { format!("({all})") }, field: Some(q), from_two: None });
    }
    if let Some(r) = t.strip_prefix("(ℤ/").and_then(|r| r.split_once("ℤ)")).filter(|(_, r)| units(r)) {
        return plain(format!("phi ({})", r.0));
    }
    if let Some(n) = t.strip_prefix("ℤ/").and_then(|r| r.strip_suffix('ℤ')) {
        return plain(format!("({n})"));
    }
    let name = t.chars().next().filter(|c| matches!(c, 'S' | 'A' | 'D'))?;
    let (n, "") = subscript(&t[1..])? else { return None };
    if super::number_names::named(&name.to_string(), sheet) {
        return None;
    }
    match name {
        'S' => plain(format!("(({n})!)")),
        'A' => Some(Count { text: format!("((({n})!)/(2))"), field: None, from_two: Some(n) }),
        _ => plain(format!("(2({n}))")),
    }
}

/// $a\mathbb Z+b\mathbb Z$ の生成元（`ℤ` の倍の和と共通部分だけ）
fn generator(t: &str) -> Option<String> {
    let t = crate::views::set_of_sets::bare(t.trim());
    let parts = split(t, |c| c == '+');
    if parts.len() > 1 {
        return parts.iter().map(|p| generator(p)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| format!("gcd ({a},{b})"));
    }
    let parts = split(t, |c| c == '∩');
    if parts.len() > 1 {
        return parts.iter().map(|p| generator(p)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| format!("lcm ({a},{b})"));
    }
    let n = t.strip_suffix('ℤ')?.trim();
    (!n.contains(['ℤ', '/', '=', '⇒'])).then(|| if n.is_empty() { "1".into() } else { format!("({n})") })
}

/// 巡回群の直積 $\mathbb Z/a\mathbb Z\times\cdots$ の位数の並び
fn cyclic(t: &str) -> Option<Vec<String>> {
    split(crate::views::set_of_sets::bare(t.trim()), |c| c == '×').into_iter().map(|p| {
        let n = p.trim().strip_prefix("ℤ/")?.strip_suffix('ℤ')?.trim();
        (!n.is_empty() && !n.contains('ℤ')).then(|| n.to_string())
    }).collect()
}

/// 関係 1 つの文
fn atom(t: &str) -> Option<String> {
    if let [a, b] = split(t, |c| c == '≅').as_slice() {
        let (a, b) = (cyclic(a)?, cyclic(b)?);
        let (one, many) = if a.len() == 1 { (a, b) } else if b.len() == 1 { (b, a) } else { return None };
        let size = many.iter().map(|n| format!("({n})")).collect::<Vec<_>>().join("*");
        let mut all = vec![format!("{}={size}", one[0])];
        for (k, x) in many.iter().enumerate() {
            all.extend(many[k + 1..].iter().map(|y| format!("gcd ({x},{y})=1")));
        }
        return Some(format!("({})", all.join("∧")));
    }
    for (sign, turned) in [('=', None), ('⊆', Some(false)), ('⊂', Some(false)), ('⊇', Some(true)), ('⊃', Some(true))] {
        if let [a, b] = split(t, |c| c == sign).as_slice() {
            // 1 つの文字で生成したイデアル (a)
            let ideal = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())).map(|n| format!("({n})"));
            let (a, b) = match (ideal(a), ideal(b)) {
                (Some(a), Some(b)) if turned.is_some() => (a, b),
                _ => (generator(a)?, generator(b)?),
            };
            return Some(match turned {
                None => format!("{a}={b}"),
                Some(false) => format!("{b}∣{a}"),
                Some(true) => format!("{a}∣{b}"),
            });
        }
    }
    None
}

/// イデアルの包含 `(a)⊆(b)` のある文か
fn ideals(t: &str) -> bool {
    ['⊆', '⊂', '⊇', '⊃'].iter().any(|c| t.contains(&format!("){c}(")))
}

/// 論理の記号でつないだ文の、直せる関係を全部直す
fn logic(t: &str, hit: &mut bool) -> String {
    for c in ['⇔', '⇒', '∨', '∧'] {
        let parts = split(t, |x| x == c);
        if parts.len() > 1 {
            return parts.iter().map(|p| logic(p, hit)).collect::<Vec<_>>().join(&c.to_string());
        }
    }
    let inner = crate::views::set_of_sets::bare(t);
    if inner != t && inner.contains(['⇔', '⇒', '∨', '∧']) {
        return format!("({})", logic(inner, hit));
    }
    match atom(t).filter(|_| (t.contains('ℤ') || ideals(t)) && lettered(&t.replace('ℤ', " "))) {
        Some(new) => {
            *hit = true;
            new
        }
        None => t.to_string(),
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if row.contains(['@', '⦃', '⟦', ';', '∈', '→', '…']) || !row.contains(['=', '≅', '⊆', '⊂', '⊇', '⊃', '∣', '<', '>', '≤', '≥']) {
        return None;
    }
    let t: String = row.chars().filter(|c| !c.is_whitespace()).collect();
    let mut fields: Vec<String> = Vec::new();
    let mut from_two: Vec<String> = Vec::new();
    // 絶対値の中の群・体
    let c: Vec<char> = row.chars().collect();
    let (mut out, mut k, mut hit) = (String::new(), 0, false);
    while k < c.len() {
        let head = c[k..].iter().take(4).collect::<String>() == "abs(" && (k == 0 || !c[k - 1].is_alphabetic());
        let found = head.then(|| past(&c, k + 3)).flatten().and_then(|end| {
            let inner: String = c[k + 4..end - 1].iter().filter(|c| !c.is_whitespace()).collect();
            lettered(&inner.replace("{vec_F}", " ").replace("{bb_F}", " ").replace(['S', 'A', 'D', 'G', 'L', 'ℤ', '_', '×', '∗', '^'], " ")).then(|| count(&inner, sheet)).flatten().map(|n| (end, n))
        });
        if let Some((end, n)) = found {
            out += &n.text;
            fields.extend(n.field);
            from_two.extend(n.from_two);
            hit = true;
            k = end;
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    if !hit {
        if !t.contains('ℤ') && !ideals(&t) {
            return None;
        }
        out = logic(&t, &mut hit);
        if !hit {
            return None;
        }
    }
    let names = Scan::new(&out)?.names();
    let mut free: Vec<String> = names.into_iter().filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !(n == "j" && out.contains("@prod(j"))).collect();
    free.sort();
    free.dedup();
    free.retain(|n| !sheet.params.contains_key(n));
    if free.is_empty() {
        return Some(out);
    }
    // 上の行で種類を決めた文字があれば、そちらの道（[`super::whole_claims`]）が条件も読む
    let above = sheet.lines.iter().filter(|l| l.trim() != row).any(|l| free.iter().any(|n| crate::generic::uses(l, n)));
    if above {
        return super::whole_claims::told(&out, row, sheet, notes);
    }
    let heads: String = free.iter().map(|n| if fields.contains(n) { format!("@forall({n}∈{{vec_P}}) ") } else if from_two.contains(n) { format!("@forall({n}∈(ℤ∩[2,∞))) ") } else { format!("@forall({n}∈ℕ) ") }).collect();
    let (primes, others): (Vec<&String>, Vec<&String>) = free.iter().partition(|n| fields.contains(n));
    let list = |v: &[&String]| v.iter().map(|n| n.as_str()).collect::<Vec<_>>().join("、");
    let mut said = Vec::new();
    if !primes.is_empty() {
        said.push(format!("どの素数 {} でも", list(&primes)));
    }
    if !others.is_empty() {
        said.push(format!("どの自然数 {} でも{}", list(&others), if from_two.is_empty() { "" } else { "（2 以上）" }));
    }
    notes.push(format!("個数・生成元を整数の式に直し、{}と読みました", said.join("、")));
    Some(format!("{heads}({out})"))
}
