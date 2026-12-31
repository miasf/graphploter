//! 整数の組の関係の合成 $R\circ R=R$・$R\circ R=\{(m,n)\in\mathbb Z^2\mid m+2\le n\}$ と、逆写像・恒等写像の等式を、定義の文に。
//!
//! | 書き方 | 文 |
//! |---|---|
//! | $S\circ R=T$（条件で書いた $\mathbb Z^2$・$\mathbb N^2$ の部分集合） | $\forall m,n\ (\exists q\ ((m,q)\in R\land(q,n)\in S)\Leftrightarrow(m,n)\in T)$ |
//! | $R\circ R\subseteq R$ | $\forall a,b,c\ (aRb\land bRc\Rightarrow aRc)$（推移的） |
//! | $g\circ f=\operatorname{id}$ | $\forall x\ g(f(x))=x$（$f$ の値のある所） |
//! | $f=f^{-1}$・$f^{-1}(x)=h(x)$ | $f(f(x))=x$・$h(f(x))=x$ |
//!
//! 前は、整数の途中の点 $q$ を 16 までしか調べられず誤りになった。実数の関係の合成は、今までの道のまま

use super::index_sets::put;
use super::{depends, Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['=', '⊆', '⊂']) || !line.contains('∘') && !line.contains("^(-1)") {
        return Ok(None);
    }
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃∧∨⇒⇔∈<>".contains(c));
    let [(at, sign @ ('=' | '⊆' | '⊂'))] = marks[..] else { return Ok(None) };
    let (l, r) = (line[..at].trim(), line[at + sign.len_utf8()..].trim());
    if let Some((t, names)) = composed(l, r, sign, sheet) {
        notes.push("関係の合成 S∘R は、写像の合成と同じく、右の R を先に使います: ある q で (m, q) ∈ R, (q, n) ∈ S".into());
        depends(&t, names);
        return Ok(Some(t));
    }
    if let Some((t, names, note)) = functions(line, sheet) {
        notes.push(note);
        depends(&t, names);
        return Ok(Some(t));
    }
    Ok(None)
}

/// 逆写像・恒等写像の等式の、直した文・使った関数・注（[`super::laws`] も、関数の名前の等式と読む前に聞く）
pub(super) fn functions(line: &str, sheet: &Sheet) -> Option<(String, Vec<String>, String)> {
    if !line.contains("^(-1)") && !line.contains("{id}") {
        return None;
    }
    let marks = outside(line, |c| "=≠⊆⊂⊇⊃∧∨⇒⇔∈<>".contains(c));
    let [(at, '=')] = marks[..] else { return None };
    let (l, r) = (line[..at].trim(), line[at + 1..].trim());
    inverse(l, r, sheet).or_else(|| identity(l, r, sheet)).or_else(|| identity(r, l, sheet))
}

// ---------------------------------------------------------------------------
// 整数の関係
// ---------------------------------------------------------------------------

/// 条件で書いた関係 `⦃(m,n)∣((m,n)∈ℤ×ℤ)∧(条件)⦄`
struct Pairs {
    room: &'static str,
    letters: [String; 2],
    cond: String,
}

impl Pairs {
    fn read(text: &str) -> Option<Pairs> {
        let t = bare(text);
        for room in ["ℤ", "ℕ"] {
            if t.replace(' ', "") == format!("{room}×{room}") || t.replace(' ', "") == format!("{room}^(2)") {
                return Some(Pairs { room, letters: ["m".into(), "n".into()], cond: "0=0".into() });
            }
        }
        let inner = braced(t)?;
        let bar = outside(inner, |c| c == '∣').first()?.0;
        let head = inner[..bar].trim();
        let v = split(head.strip_prefix('(')?.strip_suffix(')')?, |c| c == ',');
        let [a, b] = v[..] else { return None };
        let letters = [name_of(a)?, name_of(b)?];
        let cond = inner[bar + '∣'.len_utf8()..].trim();
        let end = matching(cond).filter(|_| cond.starts_with('('))?;
        let place = cond[1..end].replace(' ', "");
        let room = ["ℤ", "ℕ"].into_iter().find(|s| [format!("({a},{b})∈{s}×{s}"), format!("({a},{b})∈{s}^(2)")].contains(&place))?;
        let cond = cond[end + 1..].trim_start().strip_prefix('∧')?.trim();
        // 動く文字のほかに、同じ文字を束縛する所があれば読まない
        (a != b).then(|| Pairs { room, letters, cond: bare(cond).into() })
    }

    /// (a, b) が入る条件
    fn at(&self, a: &str, b: &str) -> Option<String> {
        // 入れ替えの途中で重ならないように、書けない名前を通す
        let (p, q) = ("{relp}", "{relq}");
        let t = put(&self.cond, &self.letters[0], p)?;
        let t = put(&t, &self.letters[1], q)?;
        Some(format!("({})", t.replace(p, &format!("({a})")).replace(q, &format!("({b})"))))
    }
}

/// 名前か、その場に書いた関係
fn pairs(text: &str, sheet: &Sheet, names: &mut Vec<String>) -> Option<Pairs> {
    let t = bare(text);
    if let Some(n) = name_of(t) {
        let row = sheet.others.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(n.as_str()))?.1;
        names.push(n);
        return Pairs::read(row);
    }
    Pairs::read(t)
}

fn composed(l: &str, r: &str, sign: char, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let (left, right, sign) = if l.contains('∘') { (l, r, if sign == '=' { '⇔' } else { '⇒' }) } else { (r, l, if sign == '=' { '⇔' } else { '⇐' }) };
    if right.contains('∘') {
        return None;
    }
    let [s, f] = split(bare(left), |c| c == '∘')[..] else { return None };
    let mut names = Vec::new();
    let (first, second, whole) = (pairs(f, sheet, &mut names)?, pairs(s, sheet, &mut names)?, pairs(right, sheet, &mut names)?);
    if first.room != second.room || first.room != whole.room {
        return None;
    }
    let d = first.room;
    let taken = |n: &str| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| super::laws::left_name(l).as_deref() == Some(n));
    let mut free = ["m", "n", "q", "a", "b", "c", "j", "k", "u", "v"].into_iter().filter(|n| !taken(n));
    let (m, n, q) = (free.next()?, free.next()?, free.next()?);
    let through = format!("{}∧{}", first.at(m, q)?, second.at(q, n)?);
    let general = format!("@forall({m}∈{d}) @forall({n}∈{d}) (( @exists({q}∈{d}) ({through})){sign}{})", whole.at(m, n)?);
    // どの組でも通る途中の点が書けるときは、∃ の要らない文で
    let chained = format!("@forall({m}∈{d}) @forall({q}∈{d}) @forall({n}∈{d}) ({through}⇒{})", whole.at(m, n)?);
    let text = match sign {
        '⇒' => chained,
        '⇔' if [&first, &second].iter().all(|p| p.cond == whole.cond && p.letters == whole.letters) => {
            // 反射的で推移的なら、合成は自分自身
            format!("((@forall({m}∈{d}) {})∧({chained}))∨({general})", whole.at(m, m)?)
        }
        _ => general,
    };
    Some((text, names))
}

// ---------------------------------------------------------------------------
// 逆写像と恒等写像
// ---------------------------------------------------------------------------

/// 決めた 1 変数の数の関数の、引数と右辺
fn function<'a>(name: &str, sheet: &'a Sheet) -> Option<(&'a str, &'a str)> {
    let (args, body) = sheet.functions().get(name)?;
    let [x] = &args[..] else { return None };
    let b = body.trim();
    (x.starts_with(|c: char| c.is_ascii_lowercase()) && x != "z" && !b.starts_with(['⦃', '[', '⟦', '@']) && !b.contains(['∘', '⦃'])).then_some((x, b))
}

/// 値のある所の書き方: `∀x∈…` の範囲か、「値があれば」の仮定
fn guarded(name: &str, x: &str, body: &str) -> (String, String) {
    let whole = |t: &str| !["/", "ln", "log", "sqrt", "surd", "tan", "sec", "csc", "cot", "arc", "^(-", "^((", "^(1", "@", "!"].iter().any(|w| t.contains(w));
    let t = body.replace(' ', "");
    // 分母が数だけなら、どこでも値がある。奇数の根も
    let number = t.rsplit_once('/').is_some_and(|(a, b)| whole(a) && b.trim_matches(['(', ')']).chars().all(|c| c.is_ascii_digit()));
    let odd = t.strip_prefix("surd(").and_then(|r| r.strip_suffix(')')).and_then(|r| r.rsplit_once(',')).is_some_and(|(a, n)| whole(a) && n.parse::<u32>().is_ok_and(|n| n % 2 == 1));
    let at = |set: &str| (format!("@forall({x}∈{set}) "), String::new());
    if whole(&t) || number || odd {
        return at("ℝ");
    }
    if t == format!("ln{x}") || t == format!("ln({x})") {
        return at("(0,∞)");
    }
    if t == format!("sqrt({x})") {
        return at("[0,∞)");
    }
    (format!("@forall({x}) "), format!("{name}({x})∈ℝ⇒"))
}

/// $f=f^{-1}$・$f^{-1}(x)=h(x)$
fn inverse(l: &str, r: &str, sheet: &Sheet) -> Option<(String, Vec<String>, String)> {
    let (l, r) = if l.contains("^(-1)") { (l, r) } else { (r, l) };
    let at = l.find("^(-1)")?;
    let name = name_of(&l[..at])?;
    let (x, body) = function(&name, sheet)?;
    let shown = crate::views::written(&name);
    let rest = l[at + "^(-1)".len()..].trim();
    let (head, given) = guarded(&shown, x, body);
    let note = |t: &str| format!("逆写像の定義から、{} の値のあるどの {} でも {t} かを調べました", crate::expand::screen_name(&name), crate::expand::screen_name(x));
    if rest.is_empty() {
        (name_of(r)? == name).then_some(())?;
        return Some((format!("{head}({given}{shown}({shown}({x}))={x})"), vec![name.clone()], note("f(f(x)) = x")));
    }
    // f⁻¹(y) = h(y)。数の値 f⁻¹(9) = 2 は、今までの道
    let y = name_of(rest.strip_prefix('(')?.strip_suffix(')')?)?;
    if sheet.params.contains_key(&y) || r.contains(['⦃', '[']) || !crate::generic::uses(r, &y) || crate::generic::uses(r, &name) {
        return None;
    }
    let h = put(r, &y, &format!("({shown}({x}))"))?;
    Some((format!("{head}({given}({h})={x})"), vec![name.clone()], note("f⁻¹(f(x)) = x")))
}

/// $g\circ f=\operatorname{id}$
fn identity(l: &str, r: &str, sheet: &Sheet) -> Option<(String, Vec<String>, String)> {
    let tail = r.strip_prefix("{id}")?.trim();
    if !(tail.is_empty() || tail.starts_with('_')) {
        return None;
    }
    let chain = split(bare(l), |c| c == '∘');
    if chain.len() < 2 {
        return None;
    }
    let names: Vec<String> = chain.iter().map(|t| name_of(t)).collect::<Option<_>>()?;
    names.iter().all(|n| function(n, sheet).is_some()).then_some(())?;
    let first = names.last()?;
    let (x, body) = function(first, sheet)?;
    let value = names.iter().rev().fold(x.to_string(), |v, n| format!("{}({v})", crate::views::written(n)));
    let (head, given) = guarded(&crate::views::written(first), x, body);
    let x = crate::expand::screen_name(x);
    Some((format!("{head}({given}{value}={})", function(first, sheet)?.0), names.clone(), format!("id は恒等写像なので、先に使う {} の値のあるどの {x} でも、合成の値が {x} かを調べました", crate::expand::screen_name(first))))
}
