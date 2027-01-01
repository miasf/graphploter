//! 数になる不変量 $\chi(X)$・$\operatorname{rank}H_k(X)$・$\dim H_k(X;\mathbb Q)$・$b_k(X)$ を、行の文の中で数に書き直す。
//!
//! 次数 $k$ が Σ の番号のように決まっていない文字なら、次数ごとの値を並べた式（クロネッカーのデルタの和）にする

use super::groups::G;
use super::invariants::{euler, homology, listed, with, Coef};
use super::page::{shown, Page};
use super::space::{bare, read as space, split, tight, World};

/// 始まりの括弧から、組になる括弧の後ろまで
fn closed(t: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => {
                depth -= 1;
                if depth == 0 {
                    return (c == ')').then_some(k + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// `_1`・`_(k)` の番号と、残り
pub(super) fn index(t: &str) -> Option<(&str, &str)> {
    let r = t.trim_start().strip_prefix(['_', '^'])?;
    if r.starts_with('(') {
        let e = closed(r)?;
        return Some((r[1..e - 1].trim(), &r[e..]));
    }
    let e = r.find(|c: char| !c.is_alphanumeric()).unwrap_or(r.len());
    (e > 0).then(|| (&r[..e], &r[e..]))
}

/// 引数の括弧の中と、残り
pub(super) fn argument(t: &str) -> Option<(&str, &str)> {
    let t = t.trim_start();
    if !t.starts_with('(') {
        return None;
    }
    let e = closed(t)?;
    Some((t[1..e - 1].trim(), &t[e..]))
}

/// 係数の群
pub(super) fn coefficients(t: &str, page: &Page) -> Option<Coef> {
    let t = tight(bare(t));
    Some(match t.as_str() {
        "ℤ" => Coef::Mod(0.into()),
        "ℚ" | "ℝ" | "ℂ" => Coef::Field(t.chars().next()?),
        _ => {
            let n = super::claims::residue(&t)?;
            let n = page.number(&n).filter(|n| *n >= 1.0 && n.fract() == 0.0)?;
            Coef::Mod((n as i64).into())
        }
    })
}

/// 文の中の 1 か所
struct Found {
    from: usize,
    to: usize,
    text: String,
    note: String,
}

fn at(t: &str, k: usize, page: &Page) -> Option<Found> {
    let rest = &t[k..];
    if t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{' || c == '@') {
        return None;
    }
    let done = |tail: &str, text: String, note: String| Some(Found { from: k, to: t.len() - tail.len(), text, note });
    if let Some(r) = rest.strip_prefix("{chi}") {
        if page.defined("chi") || page.defined("{chi}") {
            return None;
        }
        let (x, tail) = argument(r)?;
        let Some(s) = space(x, page) else {
            // 図形 X の行が無く、χ(X)=V−E+F の行で値を決めている
            let head = tight(&format!("{{chi}}({x})"));
            let own = tight(t);
            super::space::name(x)?;
            let given = page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| tight(h) == head && !r.contains("{chi}")).map(|p| (tight(l), p.1.trim().to_string())))?;
            return if given.0 == own { Some(Found { from: 0, to: t.len(), text: given.1, note: format!("χ({}) の値です", shown(x)) }) } else { done(tail, format!("({})", given.1), String::new()) };
        };
        let v = euler(&s)?;
        let h = homology(&s).map_or(String::new(), |h| format!("（{}）", listed(&h)));
        return done(tail, format!("({v})"), format!("χ({}) = {v}{h}", shown(x)));
    }
    // 階数・次元は、後ろの H_k(X) ごと。ベッチ数は、後ろが番号
    let (r, betti) = [("@rank", false), ("{rank}", false), ("@dim", false), ("{beta}", true), ("b", true)].iter().find_map(|(h, b)| rest.strip_prefix(h).map(|r| (r, *b)))?;
    let r = r.trim_start();
    let (r, name) = if betti { (r, if rest.starts_with('b') { "b" } else { "{beta}" }) } else {
        // rank(H_1(X)) も
        let r = if let Some((inner, tail)) = argument(r) { if tail.is_empty() || !inner.starts_with('H') { inner } else { return parenthesized(t, k, inner, tail, page) } } else { r };
        (r.strip_prefix('H').filter(|r| r.starts_with(['_', '^']))?, "H")
    };
    if betti && !r.starts_with('_') || page.function(&format!("{name}{}", &r[..r.find('(').unwrap_or(r.len())])) {
        return None;
    }
    let (j, r) = index(r)?;
    if page.function(&format!("{name}_({j})")) || page.function(&format!("{name}_{j}")) {
        return None;
    }
    let (inner, tail) = argument(r)?;
    // 平面の集合の dim H^k(M) は、閉じた形式の道（views/closed_forms.rs）
    if r_is_up(rest) && !super::claims::figured(inner, page) {
        return None;
    }
    let (text, note) = value(j, inner, page)?;
    done(tail, text, note)
}

/// `@dim H^(1)(M)` の、上付きか
fn r_is_up(t: &str) -> bool {
    t.find('H').is_some_and(|k| t[k + 1..].starts_with('^'))
}

/// `rank(H_1(X))`
fn parenthesized(t: &str, k: usize, inner: &str, tail: &str, page: &Page) -> Option<Found> {
    let (j, r) = index(inner.strip_prefix('H')?)?;
    let (x, end) = argument(r)?;
    let (text, note) = value(j, x, page)?;
    end.trim().is_empty().then(|| Found { from: k, to: t.len() - tail.len(), text, note })
}

/// $H_j(X;R)$ の階数・次元
fn value(j: &str, inner: &str, page: &Page) -> Option<(String, String)> {
    let parts = split(inner, |c| c == ';' || c == ',');
    let s = space(parts[0], page)?;
    let h = homology(&s)?;
    let coef = match parts.as_slice() {
        [_] => Coef::Mod(0.into()),
        [_, c] => coefficients(c, page)?,
        _ => return None,
    };
    let count = |k: usize| match with(&h, k, &coef, false) {
        G::Vect(_, n) => n,
        // ℤ/p の上の次元。ℤ なら自由な部分の階数
        G::Ab(a) => a.free + if coef == Coef::Mod(0.into()) { 0 } else { a.torsion.len() },
        _ => 0,
    };
    let note = format!("{} では {}", shown(parts[0]), listed(&h));
    if let Some(k) = page.number(j) {
        let k = (k >= 0.0 && k.fract() == 0.0).then_some(k as usize)?;
        return Some((format!("({})", count(k)), note));
    }
    // Σ の番号
    if !j.chars().all(char::is_alphabetic) {
        return None;
    }
    let terms: Vec<String> = (0..=h.len()).filter(|k| count(*k) > 0).map(|k| format!("{}* @cdiff({j},{k}) ", count(k))).collect();
    Some((format!("({})", terms.join("+")), note))
}

/// 形を決めていない図形の、文字のままのオイラー標数: 図形の名前ごとの整数の文字の多項式
fn generic(t: &str, page: &Page, names: &mut Vec<String>) -> Option<String> {
    let t = bare(t);
    let each = |parts: Vec<&str>, names: &mut Vec<String>| parts.into_iter().map(|p| generic(p, page, names)).collect::<Option<Vec<_>>>();
    // 閉曲面の連結和: 円板を 1 枚ずつ除いて貼るので、2 を引く
    let joined = split(t, |c| c == '⋕');
    if joined.len() > 1 {
        let n = 2 * (joined.len() - 1);
        return Some(format!("({}-{n})", each(joined, names)?.join("+")));
    }
    for (sign, by, extra) in [("⊔⨿", "+", false), ("∨", "+", true), ("×", "*", false)] {
        let parts = split(t, |c| sign.contains(c));
        if parts.len() > 1 {
            let n = parts.len() - 1;
            let list = each(parts, names)?;
            // 1 点の和は、つないだ点を数え過ぎた分だけ引く
            return Some(format!("({}{})", list.join(by), if extra { format!("-{n}") } else { String::new() }));
        }
    }
    let key = tight(t);
    // 合併: χ(A) + χ(B) − χ(A∩B)
    if let [a, b] = split(t, |c| c == '∪')[..] {
        let meet = format!("{}∩{}", tight(a), tight(b));
        return Some(format!("({}+{}-{})", generic(a, page, names)?, generic(b, page, names)?, letter(&meet, names)));
    }
    if let Some(x) = key.strip_prefix("{Sigma}") {
        return Some(format!("(2-{})", generic(x, page, names)?));
    }
    let one = |t: &str| super::space::name(t).is_some_and(|n| n.starts_with(char::is_uppercase) && !page.defined(&n));
    let meet = split(&key, |c| c == '∩');
    if meet.iter().all(|p| one(p)) {
        return Some(letter(&key, names));
    }
    // 決まった図形
    space(t, page).and_then(|s| euler(&s)).map(|v| format!("({v})"))
}

fn letter(key: &str, names: &mut Vec<String>) -> String {
    // B∩A は A∩B と同じ
    let mut parts: Vec<&str> = key.split('∩').collect();
    parts.sort_unstable();
    let key = parts.join("∩");
    let k = names.iter().position(|n| *n == key).unwrap_or_else(|| {
        names.push(key);
        names.len() - 1
    });
    ["u", "v", "w", "p", "q", "r", "s", "t"].get(k).map_or_else(|| format!("a_{k}"), |s| s.to_string())
}

/// 形を決めていない図形の χ の等式 $\chi(X\times Y)=\chi(X)\chi(Y)$ を、整数の文字の等式に
fn identity(line: &str, page: &Page) -> Option<(String, Vec<String>)> {
    if page.defined("chi") || page.function("{chi}") || split(line, |c| c == '=').len() != 2 {
        return None;
    }
    let (mut out, mut rest, mut names, mut drawn) = (String::new(), line, Vec::new(), false);
    while let Some(k) = rest.find("{chi}") {
        let (x, tail) = argument(&rest[k + 5..])?;
        out.push_str(&rest[..k]);
        out.push_str(&format!("({})", generic(x, page, &mut names)?));
        drawn |= tight(x).contains(['×', '∨', '∪', '⊔', '⨿', '⋕']) || x.contains("{Sigma}");
        rest = tail;
    }
    out.push_str(rest);
    if names.is_empty() || names.len() > 8 || !drawn || out.replace(' ', "").chars().any(|c| c.is_uppercase()) {
        return None;
    }
    let heads: String = (0..names.len()).map(|k| format!("@forall({}∈ℤ) ", ["u", "v", "w", "p", "q", "r", "s", "t"][k])).collect();
    let list: Vec<String> = names.iter().enumerate().map(|(k, n)| format!("{} = χ({n})", ["u", "v", "w", "p", "q", "r", "s", "t"][k])).collect();
    Some((format!("{heads}{out}"), vec![format!("形を決めていない図形なので、有限個の胞体に分かれる図形（合併は、胞体の分け方がそろうもの）のどれでも成り立つかを、{} の整数の式で確かめました", list.join("、"))]))
}

/// 数を書き直した行の文と、注。書き直す所が無ければ None
pub(super) fn read(line: &str, page: &Page) -> Result<Option<(String, Vec<String>)>, String> {
    let mut out = String::new();
    let mut notes: Vec<String> = Vec::new();
    let mut from = 0;
    let mut k = 0;
    while k < line.len() {
        if !line.is_char_boundary(k) || !line[k..].starts_with(['{', '@', 'b']) {
            k += 1;
            continue;
        }
        match at(line, k, page) {
            Some(f) => {
                out.push_str(&line[from..f.from]);
                out.push_str(&f.text);
                if !f.note.is_empty() && !notes.contains(&f.note) {
                    notes.push(f.note);
                }
                from = f.to;
                k = f.to;
            }
            None => k += 1,
        }
    }
    if from == 0 {
        if let Some(t) = identity(line, page) {
            return Ok(Some(t));
        }
        if let Some(x) = line.split_once("{chi}").and_then(|p| argument(p.1)).map(|p| p.0).filter(|_| !page.defined("chi") && !page.function("{chi}")) {
            return Err(format!("χ の中の「{}」を、図形と読めません。S^2・T^2・S^1 ∨ S^1・X/∼ のような形で書くか、図形の名前を決める行（X = S^1 × S^1 など）を足してください", shown(x)));
        }
        return Ok(None);
    }
    out.push_str(&line[from..]);
    // 右辺に自分の名前がある定義 χ(X)=V−E+F は、数の等式になる
    Ok(Some((out, notes)))
}
