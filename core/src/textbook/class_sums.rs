//! 同値類の計算 $[2]+[3]=[1]$・$[3]^2=[1]$（文書 42 の ST7 の一部）。数の関係 `x∼y⇔…` がほかの行で定義してあるとき、角括弧の和・差・積・べきを、
//! 代表元の計算 `@class((2)+(3),∼)` に直す。等しいかの答えは、じかに並べた $[5]=[1]$ と同じ道（`views/quotient/classes.rs`）。
//!
//! **代表元を取りかえても同じ類になる**と示せるときだけ計算する:
//!
//! - 和・差: 関係が $x-y$ だけで決まる（$x\equiv y\pmod n$・$x-y\in\mathbb Z$ など）。同値関係なら、$x\sim y$・$u\sim v$ から $x+u\sim y+u\sim y+v$
//! - 積・べき: さらに、整数を法とする合同で、代表元が整数。$xu-yv=x(u-v)+(x-y)v$ が $n$ の倍数になる
//!
//! 示せなければ、床関数の値で黙って答えず、理由を言って断る

use super::{Read, Sheet};
use crate::views::set_of_sets::matching;

/// 類の式（代表元の式）
struct Sum {
    text: String,
    /// 類か（偽なら、類に掛ける整数）
    class: bool,
    /// 積・べきを使うか
    product: bool,
    /// 角括弧の中身
    inner: Vec<String>,
}

struct Reader<'a> {
    line: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.line[self.at..]
    }

    fn skip(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start().len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip();
        let hit = self.rest().starts_with(c);
        if hit {
            self.at += c.len_utf8();
        }
        hit
    }

    fn sum(&mut self) -> Option<Sum> {
        let minus = self.eat('-');
        let mut out = self.term()?;
        if minus {
            out.text = format!("-({})", out.text);
        }
        loop {
            self.skip();
            let Some(sign) = self.rest().chars().next().filter(|c| "+-".contains(*c)) else { break };
            self.at += 1;
            let t = self.term()?;
            // 類と数の和は、類の計算でない
            if out.class != t.class {
                return None;
            }
            out.text = format!("{}{sign}{}", out.text, t.text);
            out.product |= t.product;
            out.inner.extend(t.inner);
        }
        Some(out)
    }

    fn term(&mut self) -> Option<Sum> {
        let mut out = self.power()?;
        loop {
            let dot = self.eat('*') || self.eat('·');
            let here = self.at;
            let Some(t) = self.power() else {
                self.at = here;
                if dot {
                    return None;
                }
                break;
            };
            out.product |= t.product || out.class && t.class;
            out.class |= t.class;
            out.text = format!("({})*({})", out.text, t.text);
            out.inner.extend(t.inner);
        }
        Some(out)
    }

    fn power(&mut self) -> Option<Sum> {
        let mut out = self.atom()?;
        if self.eat('^') {
            let e = self.group()?;
            e.trim().parse::<u32>().ok().filter(|e| (1..=1000).contains(e))?;
            out.product |= out.class;
            out.text = format!("({})^({})", out.text, e.trim());
        }
        Some(out)
    }

    /// 丸括弧の中身
    fn group(&mut self) -> Option<&'a str> {
        self.skip();
        let rest = self.rest().strip_prefix('(').map(|_| self.rest())?;
        let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
        self.at += end + 1;
        Some(&rest[1..end])
    }

    fn atom(&mut self) -> Option<Sum> {
        self.skip();
        let rest = self.rest();
        if rest.starts_with("@gauss(") {
            self.at += "@gauss".len();
            let inner = self.group()?.trim();
            return Some(Sum { text: format!("({inner})"), class: true, product: false, inner: vec![inner.into()] });
        }
        if rest.starts_with('(') {
            let start = self.at;
            let inner = self.group()?;
            let mut own = Reader { line: inner, at: 0 };
            let sum = own.sum();
            own.skip();
            let Some(sum) = sum.filter(|_| own.rest().is_empty()) else {
                self.at = start;
                return None;
            };
            return Some(Sum { text: format!("({})", sum.text), ..sum });
        }
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 || rest[digits..].starts_with('.') {
            return None;
        }
        self.at += digits;
        Some(Sum { text: rest[..digits].into(), class: false, product: false, inner: Vec::new() })
    }
}

/// 類 `@gauss(…)` の和・差・積・整数倍だけの文を、代表の計算に（代表の式・類か・類どうしの積を使うか）
pub(crate) fn combination(text: &str) -> Option<(String, bool, bool)> {
    let mut r = Reader { line: text, at: 0 };
    let s = r.sum()?;
    r.skip();
    r.rest().is_empty().then_some((s.text, s.class, s.product))
}

/// 文の始まりになれる所: 行の頭・論理の記号や開き括弧の後ろ・∀ や ∃ の括弧の後ろ
fn starts(line: &str) -> Vec<usize> {
    let mut out = vec![0];
    out.extend(line.char_indices().filter(|(_, c)| "∧∨¬⇒⇔(,".contains(*c)).map(|(k, c)| k + c.len_utf8()));
    for q in ["@forall(", "@exists(", "@unique("] {
        out.extend(line.match_indices(q).filter_map(|(k, _)| matching(&line[k + q.len() - 1..]).map(|e| k + q.len() + e)));
    }
    out.sort_unstable();
    out
}

/// 関係の条件から、差 $x-y$ の所を抜いた形（`mod(δ,4)=0` など）。$x$ か $y$ が残れば None
pub(super) fn of_difference(x: &str, y: &str, body: &str) -> Option<String> {
    let mut t: String = body.split_whitespace().collect();
    for v in [x, y] {
        t = bare_name(&t, v);
    }
    for (a, b) in [(x, y), (y, x)] {
        let d = format!("{a}-{b}");
        let mut from = 0;
        while let Some(k) = t[from..].find(&d).map(|k| k + from) {
            let end = k + d.len();
            let free = |c: Option<char>| c.is_none_or(|c| "(),=<>≤≥≠∈∣∧∨".contains(c));
            if free(t[..k].chars().next_back()) && free(t[end..].chars().next()) {
                t.replace_range(k..end, "0");
                from = k + 1;
            } else {
                from = end;
            }
        }
    }
    let t = t.replace("(0)", "0");
    (![x, y].iter().any(|v| crate::generic::uses(&t, v))).then_some(t)
}

/// 名前 1 つだけの括弧 `(x)` を外す（関数の引数の括弧は、そのまま）
fn bare_name(t: &str, v: &str) -> String {
    let whole = format!("({v})");
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = rest.find(&whole) {
        out.push_str(&rest[..k]);
        let call = out.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '}');
        out.push_str(if call { &whole } else { v });
        rest = &rest[k + whole.len()..];
    }
    out + rest
}

/// `mod(0,n)=0`・`n∣0`・`0∈nℤ` の法 $n$
pub(super) fn modulus(form: &str) -> Option<&str> {
    let of = |a: &str, b: &str| form.strip_prefix(a.to_string().as_str()).and_then(|t| t.strip_suffix(b)).filter(|t| !t.is_empty()).map(|_| (a.len(), form.len() - b.len()));
    let (a, b) = of("mod(0,", ")=0").or_else(|| of("", "∣0")).or_else(|| of("0∈", "ℤ"))?;
    Some(&form[a..b])
}

/// [`of_difference`] の形 `0∈Lℤ`（$x-y\in L\mathbb Z$）の周期 L の文（$\mathbb Z$ なら 1）。$1+3\mathbb Z$・$2\mathbb Z\cup3\mathbb Z$ は群の倍数でないので None
pub(super) fn period(form: &str) -> Option<String> {
    let l = form.strip_prefix("0∈")?.strip_suffix('ℤ')?.trim();
    if l.is_empty() {
        return Some("1".into());
    }
    let mut depth = 0i32;
    let plain = l.chars().all(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        depth >= 0 && !"∪∩∖×ℤℝℚℕ∈,".contains(c) && (depth > 0 || !"+-".contains(c))
    });
    plain.then(|| l.to_string())
}

/// 整数と分かる式か: 整数だけの式・整数のスライダー・行の中で整数の範囲を動かす文字
fn whole(text: &str, line: &str, sheet: &Sheet) -> bool {
    let compact: String = line.split_whitespace().collect();
    let name = |n: &str| ["ℤ", "ℕ"].iter().any(|s| compact.contains(&format!("({n}∈{s})"))) || sheet.params.get(n).is_some_and(|v| v.re.fract() == 0.0 && v.im == 0.0);
    text.split(|c: char| "+-*()^ ".contains(c)).filter(|t| !t.is_empty()).all(|t| {
        // 数と 1 文字の名前を並べた積 3ab も
        let rest = t.trim_start_matches(|c: char| c.is_ascii_digit());
        rest.chars().all(|c| c.is_ascii_alphabetic() && name(&c.to_string())) || name(t)
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@gauss(") || !line.contains(['=', '≠']) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    // 数の関係（順序でないもの）。2 つ以上あれば、じかに並べた等式と同じく、下付きで書いてもらう
    let known: Vec<_> = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).filter(|r| r.1.len() == 1 && !"≼≺≽≻".contains(r.0.as_str())).collect();
    let mut signs: Vec<&str> = known.iter().map(|r| r.0.as_str()).collect();
    signs.sort_unstable();
    signs.dedup();
    if signs.is_empty() {
        return Ok(None);
    }
    let mut out = String::new();
    let mut from = 0;
    for start in starts(line) {
        if start < from {
            continue;
        }
        let mut r = Reader { line, at: start };
        let Some(l) = r.sum().filter(|s| s.class) else { continue };
        r.skip();
        let Some(sign) = r.rest().chars().next().filter(|c| "=≠".contains(*c)) else { continue };
        r.at += sign.len_utf8();
        let Some(m) = r.sum().filter(|s| s.class) else { continue };
        r.skip();
        if !r.rest().chars().next().is_none_or(|c| "∧∨⇒⇔),".contains(c)) {
            continue;
        }
        let single = |s: &Sum| s.inner.len() == 1 && s.text == format!("({})", s.inner[0]);
        let inner: Vec<&String> = l.inner.iter().chain(&m.inner).collect();
        // じかに並べた [a]=[b] は `classes`。座標を使う行は、床関数のグラフのまま
        let moves = |t: &str| ["x", "y", "z"].iter().any(|n| crate::generic::uses(t, n) && !["forall", "exists", "unique"].iter().any(|q| line.contains(&format!("@{q}({n}"))));
        if single(&l) && single(&m) || inner.iter().any(|t| moves(t) || super::classes::tuple(t).is_some()) {
            continue;
        }
        let shown = crate::relation::sign_text(signs[0]);
        if signs.len() > 1 {
            let list = signs.iter().map(|s| crate::relation::sign_text(s)).collect::<Vec<_>>().join("・");
            return Err(format!("関係が 2 つ以上定義してあるので、どれの同値類か決められません（{list}）。[…]_{{{shown}}} のように、下付きで書いてください"));
        }
        let (name, x, y, body) = &known[0];
        let Some(form) = of_difference(&x[0], &y[0], body) else {
            return Err(format!("[ ] の計算が代表元の選び方によらないことを、関係 {shown} では確かめられません（条件が差 {0} − {1} だけで決まる関係や、{0} ≡ {1} (mod n) なら計算できます）", x[0], y[0]));
        };
        if l.product || m.product {
            let n = modulus(&form).filter(|n| whole(n, "", sheet));
            if n.is_none() {
                return Err(format!("[ ] の掛け算が代表元の選び方によらないことを、関係 {shown} では確かめられません（整数 n を法とする {} ≡ {} (mod n) なら計算できます）", x[0], y[0]));
            }
            if let Some(t) = inner.iter().find(|t| !whole(t, line, sheet)) {
                return Err(match t.parse::<f64>() {
                    Ok(_) => format!("[ ] の掛け算は、整数の類どうしで計算します（{t} は整数でありません）"),
                    Err(_) => format!("[ ] の掛け算は、整数の類どうしで計算します（{t} が整数と決まっていません。文字なら ∀a∈ℤ のように範囲を書いてください）"),
                });
            }
        }
        out.push_str(&line[from..start]);
        let side = |s: &Sum| if single(s) { s.inner[0].clone() } else { s.text.clone() };
        out.push_str(&format!(" @class({},{name}){sign}@class({},{name})", side(&l), side(&m)));
        from = r.at;
        if notes.is_empty() {
            notes.push(format!("[ ] は、関係 {shown} の同値類。計算は代表元で（代表元を取りかえても、同じ類になります）"));
        }
    }
    if out.is_empty() {
        return Ok(None);
    }
    out.push_str(&line[from..]);
    let form = of_difference(&known[0].1[0], &known[0].2[0], &known[0].3);
    let count = |n: &str| n.parse::<u64>().ok().or_else(|| sheet.params.get(n).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && (1.0..=1e6).contains(&v.re)).map(|v| v.re as u64));
    let n = form.as_deref().and_then(modulus).and_then(count);
    if let Some(short) = n.and_then(|n| residues(&out, n, line, sheet)) {
        notes.push(format!("整数の文字は、{} で割った余りをすべて調べました", n.unwrap_or_default()));
        out = short;
    }
    Ok(Some(out.trim_start().to_string()))
}

/// 整数の文字が、$n$ を法とする類の中の整数係数の多項式にだけ出る文なら、範囲を $0,\dots,n-1$ に（余りが同じなら、類も同じ）
fn residues(text: &str, n: u64, line: &str, sheet: &Sheet) -> Option<String> {
    // 類の中身と、外に残る文
    let (mut inside, mut outside) = (Vec::new(), String::new());
    let mut rest = text;
    while let Some(k) = rest.find(['@']) {
        let head = ["@class(", "@gauss("].into_iter().find(|h| rest[k..].starts_with(h));
        let Some(h) = head else {
            outside.push_str(&rest[..k + 1]);
            rest = &rest[k + 1..];
            continue;
        };
        let end = k + h.len() - 1 + matching(&rest[k + h.len() - 1..])?;
        outside.push_str(&rest[..k]);
        let body = &rest[k + h.len()..end];
        inside.push(if h == "@class(" { body.rsplit_once(',')?.0 } else { body });
        rest = &rest[end + 1..];
    }
    outside.push_str(rest);
    // 指数に文字があれば、余りだけでは決まらない
    let fixed = |t: &str| t.split('^').skip(1).all(|e| e.trim_start().strip_prefix('(').and_then(|e| e.split(')').next()).is_some_and(|e| e.trim().parse::<u32>().is_ok()));
    if n == 0 || !inside.iter().all(|t| whole(t, line, sheet) && fixed(t)) {
        return None;
    }
    let mut out = text.to_string();
    let mut size = 1u64;
    for q in ["@forall(", "@exists("] {
        for v in ('a'..='z').filter(|v| text.contains(&format!("{q}{v}∈ℤ)"))) {
            let range = format!("{q}{v}∈ℤ)");
            if text.matches(&range).count() != 1 || crate::generic::uses(&outside.replace(&range, " "), &v.to_string()) {
                return None;
            }
            size = size.checked_mul(n)?;
            out = out.replace(&range, &format!("{q}{v}∈(ℤ∩[0,{}]))", n - 1));
        }
    }
    (size > 1 && size <= 20_000).then_some(out)
}
