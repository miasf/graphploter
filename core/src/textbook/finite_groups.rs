//! 有限の剰余類の群の、名前で書いた集合を、元を並べた集合に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $f:\mathbb Z/6\mathbb Z\to\mathbb Z/6\mathbb Z,\ f(x)=2x$ の行があるときの $\ker f$ | $\{x\in\{0,\dots,5\}\mid 2x\bmod6=0\}$ |
//! | 同じ $f$ の $\mathrm{Im} f$・$f(\mathbb Z/6\mathbb Z)$ | $\{2x\bmod6\mid x\in\{0,\dots,5\}\}$ |
//! | $\bigcup_{a\in G}\{\dots\}=G$（$G=\{0,1,2\}$ の行） | $G$ を並べた集合に |
//!
//! 写像は、代表元の取り方によらないもの（$f(x+m)\equiv f(x)\pmod n$）だけを受ける。類 $[k]$ は代表元 $k$ で書く

use super::{Read, Sheet};
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching, split};

/// 並べる元の数
const MOST: u32 = 400;

struct Map {
    name: String,
    from: u32,
    to: u32,
    var: String,
    rule: String,
}

/// `ℤ/6ℤ`
fn cyclic(text: &str) -> Option<u32> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    t.strip_prefix("ℤ/")?.strip_suffix('ℤ')?.parse().ok().filter(|m| (1..=MOST).contains(m))
}

fn declared(line: &str) -> Option<Map> {
    let inner = line.trim().strip_prefix("@quotmap(")?.strip_suffix(')')?;
    let [name, from, to, var, rule] = split(inner, |c| c == ';')[..] else { return None };
    let (from, to) = (cyclic(from)?, cyclic(to)?);
    // 整数の値の式で、代表元によらないこと
    let e = crate::parser::parse(rule).ok()?;
    let modulus = crate::exact::num::Rat::from(to);
    let at = |k: u32| crate::judge::rational(&e.substitute(&|v| (v == var).then(|| crate::parser::Expr::Num(f64::from(k))))).filter(|r| crate::exact::num::as_int(r).is_some());
    let same = |k: u32| Some(crate::exact::num::as_int(&((at(k + from)? - at(k)?) / &modulus)).is_some());
    (0..from).all(|k| same(k) == Some(true)).then(|| Map { name: name.to_string(), from, to, var: var.to_string(), rule: rule.to_string() })
}

/// `heads` のどれかの後に写像の名前 `f` か `(f)` があれば、`new` に
fn replaced(line: &str, heads: &[&str], f: &str, new: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    'all: while let Some(c) = rest.chars().next() {
        let free = !out.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '@' | '_' | '{'));
        for h in heads.iter().filter(|_| free) {
            let Some(after) = rest.strip_prefix(h) else { continue };
            let spaced = after.starts_with(' ') || h.ends_with('}');
            let t = after.trim_start();
            let alone = |r: &&str| spaced && !r.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '(' | '^'));
            if let Some(next) = t.strip_prefix(&format!("({f})")).or_else(|| t.strip_prefix(f).filter(alone)) {
                out.push_str(new);
                rest = next;
                continue 'all;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// 代表元で書いた類 `@gauss(3)`・`conj(3)` を数に
fn representatives(line: &str) -> String {
    let mut out = line.to_string();
    for head in ["@gauss(", "conj("] {
        let mut from = 0;
        while let Some(k) = out[from..].find(head).map(|k| from + k) {
            let open = k + head.len();
            let Some(end) = out[open..].find(')').map(|e| open + e) else { break };
            let inner = out[open..end].trim().to_string();
            from = open;
            if !inner.is_empty() && inner.bytes().all(|b| b.is_ascii_digit()) {
                out.replace_range(k..=end, &inner);
                from = k;
            }
        }
    }
    out
}

fn kernels(line: &str, maps: &[Map]) -> Option<String> {
    let mut now = line.to_string();
    for Map { name, from, to, var, rule } in maps {
        let kernel = format!("⦃{var}∣({var}∈(ℤ∩[0,{}]))∧(mod({rule},{to})=0)⦄", from - 1);
        let list = (0..*from).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
        let image = format!("⦃mod({rule},{to})∣{var}∈⦃{list}⦄⦄");
        now = replaced(&now, &["@ker"], name, &kernel);
        now = replaced(&now, &["Im", "{Im}", "{im}", "@im"], name, &image);
        now = now.replace(&format!("{name}(ℤ/{from}ℤ)"), &image);
    }
    (now != line).then(|| representatives(&now))
}

/// ⋃・⋂ の行の中の、元を並べて決めた集合の名前を、並べた集合に
fn unions(line: &str, sheet: &Sheet) -> Option<String> {
    // 中身をその場で書いた和だけ。番号のついた族 A_(i) の和は、族の行の段が「どの族でも」の文として読む
    let own = |h: &str| line.split(h).skip(1).any(|r| r.split_once(';').and_then(|(_, r)| r.split_once(')')).is_some_and(|(over, body)| over.contains('∈') && body.trim_start().starts_with('⦃')));
    if !(own("@bigcup(") || own("@bigcap(")) || !line.contains('=') {
        return None;
    }
    let listed = |name: &str| -> Option<String> {
        let mut hits = sheet.lines.iter().filter(|l| l.as_str() != line).filter_map(|l| l.split_once('=')).filter(|(l, _)| l.trim() == name);
        let right = bare(hits.next()?.1);
        // 2 度決めた名前は、決め方の行が断る
        (hits.next().is_none() && right.starts_with('⦃') && matching(right) == Some(right.len() - '⦄'.len_utf8()) && !right.contains(['∣', '…', '⋯'])).then(|| right.to_string())
    };
    let all: Vec<char> = line.chars().collect();
    let (mut out, mut from, mut hit) = (String::new(), 0, false);
    for t in crate::parser::tokenize(line).ok()? {
        let Tok::Var(v) = &t.tok else { continue };
        let Some(set) = listed(v) else { continue };
        out.extend(&all[from..t.pos]);
        out += &set;
        from = t.pos + v.chars().count();
        hit = true;
    }
    out.extend(&all[from..]);
    hit.then_some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(unions(line, sheet))
}

/// 剰余類の群の間の写像の、核・像を使う行を書き直す。写像の行は、この後で商の行の段（`views/quotient/sheet.rs`）が読んで消すので、その前に呼ぶ
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    if !src.contains("@quotmap(") {
        return None;
    }
    let maps: Vec<Map> = src.lines().filter_map(declared).collect();
    let new = |line: &str| if line.trim_start().starts_with("@quotmap(") { None } else { kernels(line, &maps) };
    for r in rows.iter_mut() {
        if let Some(t) = new(r) {
            *r = t;
        }
    }
    let mut changed = false;
    let lines: Vec<String> = src.lines().map(|l| match new(l) {
        Some(t) => {
            changed = true;
            t
        }
        None => l.to_string(),
    }).collect();
    changed.then(|| lines.join("\n"))
}
