//! 写像の値を 1 つずつ書いた行 $f(a)=1$・$f(b)=2$（文書 42 の ST1 の「写像の表」）。
//!
//! 元の $a$・$b$ は、値を決めていない文字（[`crate::generic::atoms`] が目印の数に替えた後）か、有限集合 $X$ から宣言した $f:X\to Y$ の数。
//! 次のどれで書いても、同じ 1 つの表になる:
//!
//! - 1 行ずつ・1 行に並べて $f(a)=1,\ f(b)=2$・矢印で $f:X\to Y,\ a\mapsto1,\ b\mapsto2$（[`split`]）・2 つ組の $f=\{(a,1),(b,2)\}$（宣言か、文字の元があるとき）
//!
//! 表は、読む行が $f$ を使うときだけ、場合分けの関数 $f(t)=1\ (t=a),\ 2\ (t=b)$ の行に替える。像・逆像・$f(a)=f(b)$・∀・Σ は、ふつうの関数の道が
//! そのまま答える。宣言の行 $f:X\to Y$ には値の並びを渡し、写像かどうか（値の無い元・2 つの値）は `views/mappings.rs` が答える。
//!
//! 1 つの元に 2 つの違う値があれば、値を 1 つ選ばずに「写像ではありません」と言う

use std::cell::RefCell;

use crate::generic::{atoms, Scan};
use crate::parser::{Rel, Tok};

/// 値 1 つ `f(a)=1`
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    key: String,
    value: String,
}

/// 表の行を読んだ答え（[`crate::views::mappings`] が図にする）
#[derive(Debug, Clone)]
pub(crate) struct Shown {
    pub name: String,
    /// 元と値（元の並びの順。文は計算エンジンの文）
    pub pairs: Vec<(String, String)>,
    /// この行が図を描くか: 宣言の行 f:X→Y があれば宣言の行、無ければ、いちばん前の元の行だけ
    pub draws: bool,
}

thread_local! {
    static SHOWN: RefCell<Option<(String, Shown)>> = const { RefCell::new(None) };
}

/// 行 `source` が値の表の行なら、その表
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().as_ref().filter(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// `f(a)=1,f(b)=2` の、名前と値の並び。`f` を右辺に使う `f(a)=f(b)` は表でない
fn entries(line: &str) -> Option<(String, Vec<Entry>)> {
    if !line.contains('=') || !line.contains('(') || line.starts_with('@') {
        return None;
    }
    let mut name: Option<String> = None;
    let mut out = Vec::new();
    for part in crate::views::split_outside(line, ',')? {
        let s = Scan::new(part.text.trim())?;
        let Tok::Var(f) = s.tok(0)? else { return None };
        if s.tok(1) != Some(&Tok::LParen) || name.as_ref().is_some_and(|n| n != f) {
            return None;
        }
        let close = s.close(1)?;
        if s.tok(close + 1) != Some(&Tok::Rel(Rel::Eq)) || close == 2 || s.uses(f).count() != 1 {
            return None;
        }
        let other = |t: &Tok| matches!(t, Tok::Rel(_)) || matches!(t, Tok::Sym(c) if "∈∉⊆⊂⇒⇔∧∨∣≠".contains(*c));
        let value = s.from(close + 2);
        if value.trim().is_empty() || Scan::new(&value).is_some_and(|v| v.outside(other)) || s.arguments(1, close).len() != 1 {
            return None;
        }
        // 元は、数（文字の元の目印も）か 1 文字。f(X)={1,2} の X は集合
        let key: String = s.chars(s.end(1), s.start(close)).trim().into();
        let letter = key.starts_with(|c: char| c.is_ascii_lowercase()) && key.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_');
        if !letter && number(&key).is_none() {
            return None;
        }
        name = Some(f.clone());
        out.push(Entry { key, value: value.trim().into() });
    }
    name.map(|n| (n, out))
}

/// 数の文なら、その値
fn number(text: &str) -> Option<f64> {
    let t = text.trim();
    let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// 文字の元の目印か
fn atom(text: &str) -> bool {
    number(text).is_some_and(atoms::is)
}

/// 2 つ組の表 `f=⦃(a,1),(b,2)⦄`
fn pairs(line: &str) -> Option<(String, Vec<Entry>)> {
    let (left, right) = line.split_once('=')?;
    let name = crate::views::set_of_sets::name_of(left)?;
    let right = right.trim();
    let right = right.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(right);
    let inner = right.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    if inner.contains(['⦃', '∣']) {
        return None;
    }
    let out: Option<Vec<Entry>> = crate::views::split_outside(inner, ',')?
        .iter()
        .map(|p| {
            let own = p.text.trim().strip_prefix('(')?.strip_suffix(')')?;
            let v = crate::views::split_outside(own, ',')?;
            let [a, b] = v.as_slice() else { return None };
            Some(Entry { key: a.text.trim().into(), value: b.text.trim().into() })
        })
        .collect();
    out.filter(|v| !v.is_empty()).map(|v| (name, v))
}

/// 2 つ組の表の行の、元の文（表でなければ空）
pub(crate) fn keys(line: &str) -> Vec<String> {
    pairs(line.trim()).map(|p| p.1.into_iter().map(|e| e.key.replace('_', "")).collect()).unwrap_or_default()
}

/// 名前 `f` の宣言の行 `f:X→Y` の X
fn source_of(name: &str, lines: &[&str]) -> Option<String> {
    lines.iter().find_map(|l| crate::views::mappings::declaration(l).filter(|d| d.name == name).map(|d| d.from))
}

/// 元を並べた集合か（名前なら、その行の右辺で）
fn finite(text: &str, lines: &[&str]) -> bool {
    let listed = |t: &str| {
        let t = t.trim();
        let t = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(t);
        t == "∅" || t.starts_with('⦃') && t.ends_with('⦄') && !t.contains('∣')
    };
    listed(text) || lines.iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == text.trim() && listed(b)))
}

/// 矢印で並べた写像の行 `f:X→Y,f(a)=1,f(b)=2`（画面は $a\mapsto1$ をこの形にする）を、宣言と値の並びの 2 行に
fn parted(line: &str, lines: &[&str]) -> Option<(String, String)> {
    let parts = crate::views::split_outside(line, ',').filter(|p| p.len() > 1)?;
    let first = numeric(&parts[0].text, lines).unwrap_or_else(|| parts[0].text.trim().to_string());
    let d = crate::views::mappings::declaration(&first)?;
    let rest = line.chars().skip(parts[1].at).collect::<String>();
    entries(rest.trim()).filter(|e| e.0 == d.name).map(|_| (first, rest.trim().to_string()))
}

/// 有限集合からの宣言 `@mapdecl(f;X;1)`（終域が $\mathbb R^n$ の書き方）を `f:X→ℝ` に。X が集合の行のときだけ（空間 $V=\mathbb R^3$ は今までの道）
fn numeric(line: &str, lines: &[&str]) -> Option<String> {
    let inner = line.trim().strip_prefix("@mapdecl(")?.strip_suffix(')')?;
    let [name, from, to] = inner.split(';').map(str::trim).collect::<Vec<_>>()[..] else { return None };
    let set = lines.iter().any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == from && b.contains(['⦃', '∅'])));
    let n: usize = to.parse().ok().filter(|_| set)?;
    Some(format!("{name}:{from}→{}", if n == 1 { "ℝ".into() } else { format!("ℝ^({n})") }))
}

/// 文字の元を目印にする前に: 矢印の行を分け、宣言をそろえる。変わらなければ None
pub(crate) fn split(src: &str, rows: &mut [String]) -> Option<String> {
    let quick = |l: &str| l.contains('→') && l.contains(")=") || l.contains("@mapdecl(");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(quick) {
        return None;
    }
    let own: Vec<String> = rows.to_vec();
    let all: Vec<&str> = src.lines().chain(own.iter().map(String::as_str)).collect();
    let mut out: Vec<String> = Vec::new();
    for l in src.lines() {
        match parted(l, &all) {
            Some((d, v)) => out.extend([d, v]),
            None => out.push(numeric(l, &all).unwrap_or_else(|| l.to_string())),
        }
    }
    for r in rows.iter_mut() {
        if let Some((d, v)) = parted(r, &all) {
            // この行の表は、宣言の行の答えが使う
            out.push(v);
            *r = d;
        } else if let Some(t) = numeric(r, &all) {
            *r = t;
        }
    }
    let out = out.join("\n");
    (out != src || own != rows).then_some(out)
}

/// 値の表の行を、読む行に合わせた形に。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String]) -> Result<Option<String>, String> {
    SHOWN.with(|s| *s.borrow_mut() = None);
    let quick = |l: &str| l.contains(")=") || l.contains("⦃(");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(quick) {
        return Ok(None);
    }
    let own: Vec<String> = rows.to_vec();
    let all: Vec<&str> = src.lines().map(str::trim).chain(own.iter().map(|r| r.trim())).collect();
    let mut names: Vec<String> = Vec::new();
    for l in &all {
        let (listed, Some((name, v))) = (entries(l).is_some(), entries(l).or_else(|| pairs(l))) else { continue };
        let ruled = source_of(&name, &all).is_some_and(|x| finite(&x, &all)) && v.iter().all(|e| number(&e.key).is_some());
        // 2 つ組の集合は関係かもしれないので、宣言が無ければ、小文字の名前で 1 つの元に値が 1 つのときだけ写像
        let map = listed || name.starts_with(|c: char| c.is_lowercase()) && conflict(&v).is_none();
        if !names.contains(&name) && (ruled || map && v.iter().any(|e| atom(&e.key))) {
            names.push(name);
        }
    }
    // f(x)=… の行があれば、f(a)=1 は値についての文
    names.retain(|n| !all.iter().any(|l| rule(l, n)));
    if names.is_empty() {
        return Ok(None);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    // 画面は、読む行自身も一覧の終わりに付けて渡す。その 1 つは、もう書いてある値に数えない
    let mut others: Vec<&str> = src.lines().map(str::trim).collect();
    if others.last().is_some_and(|l| own.iter().any(|r| r.trim() == *l)) {
        others.pop();
    }
    let mut changed = false;
    for name in names {
        let listed: Vec<Entry> = others.iter().filter_map(|l| entries(l)).filter(|e| e.0 == name).flat_map(|e| e.1).collect();
        let paired: Vec<Entry> = others.iter().filter_map(|l| pairs(l)).filter(|e| e.0 == name).flat_map(|e| e.1).collect();
        let known: Vec<Entry> = if listed.is_empty() { paired } else { listed };
        let declared = source_of(&name, &all).is_some();
        let mut asked = false;
        for r in rows.iter_mut() {
            let t = r.trim().to_string();
            let mine = entries(&t).filter(|e| e.0 == name).map(|e| e.1);
            match mine {
                Some(mine) if !mine.iter().all(|e| known.iter().any(|k| same(&k.key, &e.key) && same(&k.value, &e.value))) => {
                    let mut table = known.clone();
                    table.extend(mine.iter().cloned());
                    // どの行から見ても同じ並びに
                    table.sort_by(|a, b| number(&a.key).unwrap_or(f64::MAX).total_cmp(&number(&b.key).unwrap_or(f64::MAX)));
                    let draws = !declared && table.first().is_some_and(|f| mine.iter().any(|e| same(&e.key, &f.key)));
                    let pairs = table.into_iter().map(|e| (e.key, e.value)).collect();
                    SHOWN.with(|s| *s.borrow_mut() = Some((t.clone(), Shown { name: name.clone(), pairs, draws })));
                }
                // もう書いてある値と同じ行も、f を使う文も、表を関数にして答える
                _ => asked |= pairs(&t).is_none_or(|p| p.0 != name) && crate::views::mappings::declaration(&t).is_none() && calls(&t, &name),
            }
        }
        if known.is_empty() || !asked {
            continue;
        }
        if let Some((a, b)) = conflict(&known) {
            return Err(format!("{} は写像ではありません: {}({}) に 2 つの値 {} と {} が書いてあります", crate::expand::pretty_name(&name), crate::expand::pretty_name(&name), a.key, a.value, b.value));
        }
        // 値が集合・組の表は、場合分けの関数にできない
        if known.iter().any(|e| e.value.contains(['⦃', '∅', '⟦']) || Scan::new(&e.value).is_none_or(|s| s.outside(|t| *t == Tok::Comma)) || tuple(&e.value)) {
            continue;
        }
        let mut done: Vec<&Entry> = Vec::new();
        known.iter().for_each(|e| if !done.iter().any(|d| same(&d.key, &e.key)) { done.push(e) });
        let cases = done.iter().map(|e| format!("{},t={}", e.value, e.key)).collect::<Vec<_>>().join(";");
        let written = crate::views::written(&name);
        let first = lines.iter().position(|l| entries(l).or_else(|| pairs(l)).is_some_and(|e| e.0 == name));
        lines.retain(|l| entries(l).or_else(|| pairs(l)).is_none_or(|e| e.0 != name));
        let at = first.unwrap_or(0).min(lines.len());
        lines.insert(at, format!("{written}(t)=@cases({cases})"));
        if !declared {
            // 逆像を探す所
            lines.insert(at + 1, format!("{written}:(⦃{}⦄)→ℝ", done.iter().map(|e| e.key.as_str()).collect::<Vec<_>>().join(",")));
        }
        changed = true;
    }
    Ok(changed.then(|| lines.join("\n")))
}

/// 組 `(1,2)` か
fn tuple(value: &str) -> bool {
    value.trim().strip_prefix('(').and_then(|v| v.strip_suffix(')')).and_then(|v| crate::views::split_outside(v, ',')).is_some_and(|v| v.len() > 1)
}

/// 行が、文字の引数で `f` を決める `f(x)=…`・矢印の写像・`f=g∘h` か
fn rule(line: &str, name: &str) -> bool {
    let arrow = line.starts_with("@arrow");
    let Some(s) = Scan::new(line.strip_prefix("@arrow").unwrap_or(line)) else { return false };
    if !matches!(s.tok(0), Some(Tok::Var(v)) if v == name) {
        return false;
    }
    match s.tok(1) {
        Some(Tok::Rel(Rel::Eq)) => arrow || pairs(line).is_none(),
        Some(Tok::LParen) => s.close(1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)) && (2..e).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v.starts_with(|c: char| c.is_lowercase())) && s.tok(k + 1) != Some(&Tok::LParen)) && !(2..e).any(|k| matches!(s.tok(k), Some(Tok::Sym(_))))),
        _ => false,
    }
}

/// 名前 `f` を呼び出す・像を取る文か
fn calls(line: &str, name: &str) -> bool {
    Scan::new(line).is_some_and(|s| s.uses(name).any(|k| matches!(s.tok(k + 1), Some(Tok::LParen | Tok::LBracket | Tok::Caret)) || s.tok(k + 1) == Some(&Tok::Compose) || k > 0 && s.tok(k - 1) == Some(&Tok::Compose)))
}

/// 同じ数の文か
fn same(a: &str, b: &str) -> bool {
    a == b || matches!((number(a), number(b)), (Some(x), Some(y)) if x == y)
}

/// 同じ元の、違う値の組
fn conflict(v: &[Entry]) -> Option<(&Entry, &Entry)> {
    // 1/2 と 0.5 のように、式で書いた同じ値は違う値にしない
    let equal = |a: &str, b: &str| {
        same(a, b) || {
            let value = |t: &str| crate::equation::eval_constant_with(t, &crate::eval::Params::new()).ok().and_then(|v| v.0.is_finite().then_some(v.0));
            match (value(a), value(b)) {
                (Some(x), Some(y)) => (x - y).abs() <= 1e-12 * (1.0 + x.abs()),
                _ => false,
            }
        }
    };
    v.iter().enumerate().find_map(|(k, a)| v[k + 1..].iter().find(|b| same(&a.key, &b.key) && !equal(&a.value, &b.value)).map(|b| (a, b)))
}

/// 表の行の、同じ元に書いた 2 つの違う値の文
pub(crate) fn clash(pairs: &[(String, String)]) -> Option<(String, String, String)> {
    let v: Vec<Entry> = pairs.iter().map(|(k, v)| Entry { key: k.clone(), value: v.clone() }).collect();
    conflict(&v).map(|(a, b)| (a.key.clone(), a.value.clone(), b.value.clone()))
}
