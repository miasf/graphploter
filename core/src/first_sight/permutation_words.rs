//! 値を決めていない置換の文字の等式: $\sigma,\tau\in S_3$ の下の $\sigma\tau=\tau\sigma$・$(\sigma\tau)^{-1}=\tau^{-1}\sigma^{-1}$。
//! と、2 行の書き方の置換の積・べき $\begin{pmatrix}1&2&3\\2&3&1\end{pmatrix}^{-1}$。
//!
//! $n$ が数（5 まで）なら全部の組を試す。$n$ が文字のときは、両辺が群の規則だけで同じ語になれば真、$S_3$・$S_4$ に外れる組があれば偽
//! （$n$ の条件と食い違わないとき）。積は右から順に行う（$(1\ 2)(2\ 3)=(1\ 2\ 3)$）。

use super::told;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;
use crate::views::choice::greek;

/// 置換（k を p[k] に写す。0 から）
type Perm = Vec<usize>;
/// 語: 文字の番号と、逆かどうか
type Word = Vec<(usize, bool)>;

/// 試す組の数の上限（超えるときは何も言わない）
const MOST: usize = 200_000;

fn all(n: usize) -> Vec<Perm> {
    let mut out: Vec<Perm> = vec![Vec::new()];
    for _ in 0..n {
        out = out.into_iter().flat_map(|p| (0..n).filter(|k| !p.contains(k)).map(|k| [p.clone(), vec![k]].concat()).collect::<Vec<_>>()).collect();
    }
    out
}

/// p の後に… でなく、q をしてから p（$pq$）
fn after(p: &Perm, q: &Perm) -> Perm {
    q.iter().map(|k| p[*k]).collect()
}

fn inverse(p: &Perm) -> Perm {
    let mut out = vec![0; p.len()];
    p.iter().enumerate().for_each(|(k, v)| out[*v] = k);
    out
}

fn cycles(p: &Perm) -> String {
    let mut seen = vec![false; p.len()];
    let mut out = String::new();
    for k in 0..p.len() {
        let mut c = Vec::new();
        let mut at = k;
        while !seen[at] {
            seen[at] = true;
            c.push((at + 1).to_string());
            at = p[at];
        }
        if c.len() > 1 {
            out += &format!("({})", c.join(" "));
        }
    }
    if out.is_empty() { "e".into() } else { out }
}

/// べきの肩 `^(-1)`・`^(3)` を読む。次の字句の番号と
fn power(s: &Scan, k: usize) -> Option<(i64, usize)> {
    if s.tok(k) != Some(&Tok::Caret) {
        return Some((1, k));
    }
    if s.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 1)?;
    let v: i64 = s.chars(s.end(k + 1), s.start(end)).replace('−', "-").trim().parse().ok()?;
    (v.abs() <= 60).then_some((v, end + 1))
}

/// 文字の積の語（`from`〜`to` の字句の全部）
fn word(s: &Scan, from: usize, to: usize, names: &[String]) -> Option<Word> {
    let mut out: Word = Vec::new();
    let mut k = from;
    if k >= to {
        return None;
    }
    while k < to {
        let (part, next): (Word, usize) = match s.tok(k)? {
            Tok::Var(v) if names.contains(v) => (vec![(names.iter().position(|n| n == v)?, false)], k + 1),
            // 単位元だけの辺
            Tok::Const(crate::parser::Constant::E) if to == from + 1 => (Vec::new(), k + 1),
            Tok::Var(v) if v == "id" && to == from + 1 => (Vec::new(), k + 1),
            Tok::LParen => {
                let end = s.close(k).filter(|e| *e < to)?;
                (word(s, k + 1, end, names)?, end + 1)
            }
            Tok::Star | Tok::Sym('∘') if k > from && k + 1 < to => {
                k += 1;
                continue;
            }
            _ => return None,
        };
        let (times, next) = power(s, next)?;
        let one: Word = if times < 0 { part.iter().rev().map(|(a, i)| (*a, !i)).collect() } else { part };
        for _ in 0..times.abs() {
            out.extend(&one);
        }
        k = next;
    }
    Some(out)
}

/// 隣の打ち消し合う文字を消した語
fn reduced(w: &Word) -> Word {
    let mut out: Word = Vec::new();
    for x in w {
        if out.last() == Some(&(x.0, !x.1)) {
            out.pop();
        } else {
            out.push(*x);
        }
    }
    out
}

fn value(w: &Word, at: &[&Perm], n: usize) -> Perm {
    w.iter().fold((0..n).collect(), |p, (k, back)| after(&p, &if *back { inverse(at[*k]) } else { at[*k].clone() }))
}

/// `σ,τ∈S_3`・`σ∈S_(n)` の、名前と n（数でなければ None）
fn declared(line: &str) -> Option<(Vec<String>, Option<usize>)> {
    let (left, right) = line.split_once('∈')?;
    let right: String = right.chars().filter(|c| !c.is_whitespace()).collect();
    let n = right.strip_prefix("S_")?;
    let n = n.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(n);
    let names = left.split(',').map(|p| super::names(p).into_iter().next().filter(|v| p.trim().trim_matches(['{', '}']) == v)).collect::<Option<Vec<_>>>()?;
    match n.parse::<usize>() {
        Ok(k) => Some((names, Some(k))),
        Err(_) => (n.len() == 1 && n.chars().all(|c| c.is_ascii_lowercase())).then_some((names, None)),
    }
}

fn equation(line: &str, names: &[String]) -> Option<(Word, Word)> {
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| matches!(t, Tok::Rel(crate::parser::Rel::Eq)))?;
    Some((word(&s, 0, at, names)?, word(&s, at + 1, s.len_tokens(), names)?))
}

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if line.contains("⟦") {
        return two_rows(line);
    }
    if line.matches('=').count() != 1 || line.contains(['@', '⦃', ';', '∈', '⇒', '⇔', ',', '<', '>', '≤', '≥', '≠', '+', '[']) {
        return None;
    }
    let (mut names, mut size): (Vec<String>, Option<Option<usize>>) = (Vec::new(), None);
    let mut rest: Vec<&str> = Vec::new();
    for l in others {
        match declared(l) {
            Some((more, n)) => {
                // 違う大きさの対称群が混ざる行は読まない
                if size.is_some_and(|s| s != n) {
                    return None;
                }
                size = Some(n);
                names.extend(more);
            }
            None => rest.push(l),
        }
    }
    let size = size?;
    let in_row = super::names(line);
    if names.is_empty() || !in_row.iter().any(|n| names.contains(n)) || names.iter().any(|n| sheet.params.contains_key(n)) {
        return None;
    }
    let (l, r) = equation(line, &names)?;
    // 条件の行: 同じ文字の等式だけ
    let mut given = Vec::new();
    for c in rest.iter().filter(|c| super::names(c).iter().any(|n| names.contains(n))) {
        given.push(equation(c, &names)?);
    }
    // n の範囲を書いた行は、反例の n が合うか確かめられないので、3 以下から始まるものだけ
    let bounds: Vec<&&str> = rest.iter().filter(|c| size.is_none() && super::names(c).iter().any(|n| n == "n")).collect();
    let least = bounds.iter().try_fold(1usize, |m, c| {
        let t: String = c.chars().filter(|c| !c.is_whitespace()).collect();
        if t == "n∈ℕ" {
            return Some(m);
        }
        let (v, more) = t.strip_prefix("n>=").or_else(|| t.strip_prefix("n≥")).map(|v| (v, 0)).or_else(|| t.strip_prefix("n>").map(|v| (v, 1)))?;
        Some(m.max(v.parse::<usize>().ok()? + more))
    })?;
    if reduced(&l) == reduced(&r) {
        return told("成り立つ（真）。どの置換でも（群の規則だけで、両辺が同じ積になります）".into());
    }
    let tried: Vec<usize> = match size {
        Some(n) => vec![n],
        None => [3, 4].into_iter().filter(|n| *n >= least).collect(),
    };
    for n in tried {
        if n == 0 || n > 5 {
            return None;
        }
        let every = all(n);
        let total = every.len().checked_pow(names.len() as u32).filter(|t| *t <= MOST)?;
        for code in 0..total {
            let mut c = code;
            let at: Vec<&Perm> = names
                .iter()
                .map(|_| {
                    let p = &every[c % every.len()];
                    c /= every.len();
                    p
                })
                .collect();
            if given.iter().any(|(a, b)| value(a, &at, n) != value(b, &at, n)) || value(&l, &at, n) == value(&r, &at, n) {
                continue;
            }
            let shown = names.iter().zip(&at).filter(|(v, _)| in_row.contains(v)).map(|(v, p)| format!("{} = {}", greek(v), cycles(p))).collect::<Vec<_>>().join("、");
            let group = if size.is_none() { format!("S{} で、", char::from_u32('₀' as u32 + n as u32).unwrap_or('ₙ')) } else { String::new() };
            return told(format!("成り立たない（偽）。反例: {group}{shown}（積は右から順に行います）"));
        }
        if size.is_some() {
            return told(format!("成り立つ（真）。S{} のどの置換でも（全部の組で確かめました）", char::from_u32('₀' as u32 + n as u32)?));
        }
    }
    None
}

/// 2 行の書き方 `⟦1,2,3;2,3,1⟧` の置換（3 文字以上。上の行は 1, 2, …, n）
fn two_row(t: &str) -> Option<Perm> {
    let (top, low) = t.split_once(';')?;
    let row = |r: &str| r.split(',').map(|v| v.trim().parse::<usize>().ok()).collect::<Option<Vec<_>>>();
    let (top, low) = (row(top)?, row(low)?);
    let n = top.len();
    let mut sorted = low.clone();
    sorted.sort_unstable();
    (n >= 3 && top == (1..=n).collect::<Vec<_>>() && sorted == top).then(|| low.iter().map(|v| v - 1).collect())
}

/// 2 行の書き方の積・べき（ほかのものが混ざれば None）
fn product(t: &str) -> Option<Perm> {
    let mut rest = t.trim();
    let mut out: Option<Perm> = None;
    while !rest.is_empty() {
        let end = rest.strip_prefix('⟦')?.find('⟧')?;
        let open = '⟦'.len_utf8();
        let mut p = two_row(&rest[open..open + end])?;
        rest = rest[open + end + '⟧'.len_utf8()..].trim_start();
        if let Some(r) = rest.strip_prefix("^(") {
            let (k, more) = r.split_once(')')?;
            let k: i64 = k.trim().replace('−', "-").parse().ok()?;
            if k.abs() > 1000 {
                return None;
            }
            let base = if k < 0 { inverse(&p) } else { p.clone() };
            p = (0..k.abs()).fold((0..p.len()).collect(), |q, _| after(&q, &base));
            rest = more.trim_start();
        }
        rest = rest.strip_prefix(['∘', '*']).unwrap_or(rest).trim_start();
        out = Some(match out {
            None => p,
            Some(q) if q.len() == p.len() => after(&q, &p),
            Some(_) => return None,
        });
    }
    out
}

fn two_rows(line: &str) -> Option<String> {
    let parts: Vec<&str> = line.split('=').collect();
    match parts.as_slice() {
        // 1 つだけの 2 行の書き方は、行列でもあるので、今までの道に
        [t] if t.matches('⟦').count() > 1 || t.contains('^') => {
            let p = product(t)?;
            let row = |v: Vec<usize>| v.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(" & ");
            let latex = format!("\\begin{{pmatrix}}{}\\\\{}\\end{{pmatrix}}", row((1..=p.len()).collect()), row(p.iter().map(|k| k + 1).collect()));
            Some(crate::derivatives::answer(crate::derivatives::Answer { kind: format!("置換 {}（2 行の書き方の上の行を下の行に写す。積は右から順に行います）", cycles(&p)), latex }))
        }
        [l, r] if line.contains('^') || line.matches('⟦').count() > 2 => {
            let (p, q) = (product(l)?, product(r)?);
            if p.len() != q.len() {
                return None;
            }
            told(if p == q { format!("成り立つ（真）。どちらも置換 {}（積は右から順に行います）", cycles(&p)) } else { format!("成り立たない（偽）。左は置換 {}、右は置換 {}（積は右から順に行います）", cycles(&p), cycles(&q)) })
        }
        _ => None,
    }
}
