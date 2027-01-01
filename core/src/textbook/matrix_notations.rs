//! 行で決めていない行列の記号を、教科書の意味の式に直す: 交換子 $[A,B]=AB-BA$・転置の $A'$。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $[A,BC]=[A,B]C+B[A,C]$ | $A(BC)-(BC)A=(AB-BA)C+B(AC-CA)$ |
//! | 上の行 $[A,B]=AB+BA$ と $[A,B]=[B,A]$ | 上の行の式で。決めた行があれば、そちらを使う |
//! | $(AB)'=B'A'$・$X(X'X)^{-1}X'$ | $(AB)^\top=B^\top A^\top$・$X(X^\top X)^{-1}X^\top$ |
//!
//! - $[A,B]$ と読むのは、両側が大文字の行列の文字の式のときだけ。区間 $x\in[A,B]$・並び $M=[A,B]$・ベクトル場・期待値 $E[X]$ は今までどおり
//! - $A'$ を転置と読むのは、行列にしか書かない印（$\det$・$\operatorname{tr}$・$\operatorname{rank}$・逆行列・単位行列・$X'X$・積の順の入れ替わった $B'A'$）があるときだけ。
//!   $(FG)'=F'G+FG'$ は導関数のまま。$A'=P^{-1}AP$ のように $A'$ をほかの行列で決めた一覧では、読まない
//!
//! 読み替えた行は [`super::matrix_rules`] が答え、答えられなければ、書き直した文を今までの道に渡す

use super::{matrix_rules, Sheet};
use crate::derivatives::told_with;
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;
use crate::views::set_of_sets::{outside, split};

/// 行の文字が、行列の文字でなくなる印
const OTHER: [&str; 12] = ["∂", "@diff", "@bdiff", "@int", "@sum", "@lim", "δ", "{hbar}", "≅", "≃", "@arrow", "→"];

fn letter(n: &str) -> bool {
    let h = n.trim_end_matches(|c: char| c.is_ascii_digit());
    h.len() == 1 && h.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 行列の値を書いた行 `A=⟦…⟧`
fn literal(line: &str, n: &str) -> bool {
    left_name(line).as_deref() == Some(n) && line.split_once('=').is_some_and(|(_, r)| r.trim_start().starts_with('⟦'))
}

/// 一覧で、行列でないものに決めてある名前か
fn taken(n: &str, own: &str, lines: &[String], params: &Params) -> bool {
    params.contains_key(n) || lines.iter().any(|l| {
        let l = l.trim();
        if l == own {
            return false;
        }
        let Some((left, right)) = l.split_once('=') else { return false };
        let left = left.trim();
        // X=x∂_x・X=(1,2)・f:X→Y
        // G=D_4 は群
        let group = {
            let r: Vec<char> = right.chars().filter(|c| !matches!(c, ' ' | '(' | ')')).collect();
            r.len() > 2 && r[0].is_ascii_uppercase() && r[1] == '_' && r[2..].iter().all(char::is_ascii_digit)
        };
        left == n && group || left == n && (OTHER.iter().any(|w| right.contains(w)) || right.trim_start().starts_with(['(', '⦃', '[', '@']) && !right.contains("^(")) || left.starts_with(&format!("{n}("))
    })
}

// ---------------------------------------------------------------------------
// 交換子
// ---------------------------------------------------------------------------

/// いちばん内側の `[…,…]` の場所と、2 つの引数
fn innermost(text: &str) -> Option<(usize, usize, String, String)> {
    let end = text.find(']')?;
    let start = text[..end].rfind('[')?;
    let parts = split(&text[start + 1..end], |c| c == ',');
    let [a, b] = parts.as_slice() else { return None };
    Some((start, end, a.trim().to_string(), b.trim().to_string()))
}

/// 交換子の引数になる式か: 行列の文字の、和・積・べき・数の倍
fn operand(t: &str, own: &str, lines: &[String], params: &Params) -> bool {
    let Some(s) = Scan::new(t) else { return false };
    let mut capital = false;
    (0..s.len_tokens()).all(|k| match s.tok(k) {
        Some(Tok::Var(v)) if letter(v) => {
            capital = true;
            !taken(v, own, lines, params)
        }
        Some(Tok::Var(v)) => v.len() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase()) || crate::parser::is_greek_letter(v),
        Some(Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Prime) => true,
        // e^A
        _ => matches!(s.chars(s.start(k), s.end(k)).trim(), "e" | "exp"),
    }) && capital
}

/// 和・数の倍は、掛ける前に括弧に入れる
fn factor(t: &str) -> String {
    if t.starts_with(|c: char| c.is_ascii_uppercase()) && outside(t, |c| matches!(c, '+' | '-' | '/')).is_empty() { t.to_string() } else { format!("({t})") }
}

/// 上の行が決めた括弧積 $[A,B]=\dots$（2 つの文字と右辺）
struct Product {
    left: String,
    right: String,
    body: String,
}

impl Product {
    fn read(line: &str) -> Option<Product> {
        let (l, r) = line.split_once('=')?;
        let inner = l.trim().strip_prefix('[')?.strip_suffix(']')?;
        let (a, b) = inner.split_once(',')?;
        let (a, b) = (a.trim(), b.trim());
        if !letter(a) || !letter(b) || a == b || r.contains(['[', '=', '⇒', '⇔', ';']) {
            return None;
        }
        let s = Scan::new(r)?;
        // 右辺の文字はその 2 つだけで、どちらもある（$[A,B]=O$・$[A,B]=C$ は条件）
        let names: Vec<String> = s.names().into_iter().filter(|n| n != "T").collect();
        (names.len() == 2 && names.iter().any(|n| n == a) && names.iter().any(|n| n == b)).then(|| Product { left: a.into(), right: b.into(), body: r.trim().into() })
    }

    /// ふつうの交換子 $AB-BA$ か
    fn usual(&self) -> bool {
        self.body.chars().filter(|c| !c.is_whitespace()).collect::<String>() == format!("{0}{1}-{1}{0}", self.left, self.right)
    }

    fn of(&self, a: &str, b: &str) -> Option<String> {
        let s = Scan::new(&self.body)?;
        let mut out = String::new();
        let mut from = 0;
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let by = if *v == self.left { a } else if *v == self.right { b } else { continue };
            out += &s.chars(from, s.start(k));
            out += &factor(by);
            from = s.end(k);
        }
        Some(format!("({out}{})", s.chars(from, s.len())))
    }
}

/// 行の中の交換子を全部開いた文。読めない括弧が 1 つでもあれば None
fn opened(line: &str, own: &str, lines: &[String], params: &Params, product: Option<&Product>) -> Option<String> {
    let mut text = line.to_string();
    while text.contains('[') {
        let (start, end, a, b) = innermost(&text)?;
        let before = text[..start].trim_end();
        // 集合・期待値・多項式の環・並びを決める行
        let other = before.ends_with(['∈', '∉', '⊂', '⊆', '∪', '∩', '∖', 'E', 'V', 'ℚ', 'ℝ', 'ℤ', 'ℂ', '}', '_']) || text[..start].trim_end().strip_suffix('=').is_some_and(|l| letter(l.trim()) && text[end + 1..].trim().is_empty());
        if other || !operand(&a, own, lines, params) || !operand(&b, own, lines, params) {
            return None;
        }
        // D²f(X)[H,K] は 2 階の微分の値
        if before.ends_with(')') && (text[..start].contains(|c: char| c.is_ascii_lowercase()) || text[..start].contains("D^(")) && !before.ends_with("^(T)") {
            return None;
        }
        // x,[A,B] は並び（外側の [ の中のカンマなら、入れ子の交換子）
        if before.ends_with(',') && !line.contains('=') && text[..start].matches('[').count() <= text[..start].matches(']').count() {
            return None;
        }
        // [G,G]・[S_4,S_4]・[S_4,A_4] は群の交換子群のことがある
        let digits = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
        let named = |t: &str| t.starts_with(|c: char| c.is_ascii_uppercase()) && t[1..].trim_start_matches(['_', '(']).trim_end_matches(')').bytes().all(|b| b.is_ascii_digit());
        if a == b && matches!(a.as_str(), "G" | "H" | "K" | "N") || named(&a) && named(&b) && !digits(&a).is_empty() && digits(&a) == digits(&b) || lines.iter().any(|l| l.contains('群')) {
            return None;
        }
        let now = match product {
            Some(p) if !p.usual() => p.of(&a, &b)?,
            _ => format!("({0}{1}-{1}{0})", factor(&a), factor(&b)),
        };
        text.replace_range(start..end + 1, &now);
        // [A,B]² は、画面から区間の直積 [A,B]×[A,B] と同じ字で届く
        text = text.replace(")×(", ")(").replace(")×[", ")[");
    }
    Some(text)
}

// ---------------------------------------------------------------------------
// 転置の '
// ---------------------------------------------------------------------------

/// `X'`・`(…)'` を `X^(T)`・`(…)^(T)` にした文と、' の付いた文字。導関数らしい形があれば None
fn turned(line: &str) -> Option<(String, Vec<String>)> {
    if !line.contains('\'') {
        return Some((line.to_string(), Vec::new()));
    }
    if line.contains("''") || OTHER.iter().any(|w| line.contains(w)) {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let mut names = Vec::new();
    for (k, _) in chars.iter().enumerate().filter(|(_, c)| **c == '\'') {
        let before = chars[..k].iter().rev().find(|c| !c.is_whitespace())?;
        match before {
            ')' => {}
            c if c.is_ascii_uppercase() => names.push(c.to_string()),
            // 列ベクトルの x'A・x'x
            c if c.is_ascii_lowercase() && chars[k + 1..].iter().find(|c| !c.is_whitespace()).is_some_and(|n| n.is_ascii_uppercase() || n == c) => {}
            _ => return None,
        }
        // A'(t) は関数
        if chars[k + 1..].iter().find(|c| !c.is_whitespace()) == Some(&'(') && chars[k + 1..].iter().take_while(|c| **c != ')').all(|c| matches!(c, '(' | 't' | 'x' | 's' | ' ')) {
            return None;
        }
    }
    Some((line.replace('\'', "^(T)"), names))
}

/// 転置と読む印が、' のある行 `line` か、その仲間の行にあるか
fn transposes(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
    let functions = ['F', 'G', 'H', 'U', 'V', 'W'];
    if ["@det", "@tr", "@rank", "^(-1)", "≽", "≻", ")')", "')'"].iter().any(|w| t.contains(w)) && t.contains(|c: char| c.is_ascii_uppercase()) {
        return true;
    }
    let c: Vec<char> = t.chars().collect();
    // X'X・XX'
    if c.windows(3).any(|w| w[1] == '\'' && w[0] == w[2] && w[0].is_ascii_uppercase() && !functions.contains(&w[0]) || w[2] == '\'' && w[0] == w[1] && w[0].is_ascii_uppercase() && !functions.contains(&w[0])) {
        return true;
    }
    // A'B=E
    if c.contains(&'\'') && t.split(['=', '⇒', '⇔', '+', '-']).any(|s| matches!(s, "E" | "I")) {
        return true;
    }
    // 2 次形式 x'Ax
    if (0..c.len()).any(|k| k + 3 < c.len() && c[k].is_ascii_lowercase() && c[k + 1] == '\'' && (k == 0 || !c[k - 1].is_ascii_alphabetic()) && c[k + 2].is_ascii_uppercase() && c[k + 2..].iter().skip_while(|x| x.is_ascii_uppercase()).next() == Some(&c[k])) {
        return true;
    }
    // B'AB のように、転置で挟んだ積
    if (0..c.len()).any(|k| k + 3 < c.len() && c[k].is_ascii_uppercase() && c[k + 1] == '\'' && !functions.contains(&c[k]) && c[k + 2..].iter().take_while(|x| x.is_ascii_uppercase()).skip(1).any(|x| *x == c[k])) {
        return true;
    }
    // (AB)' と BA・B'A' のような、入れ替わった積。G'F+FG' のように ' が片方だけなら、積の微分
    t.match_indices(")'").any(|(end, _)| {
        let Some(from) = t[..end].rfind('(') else { return false };
        let w: Vec<char> = t[from + 1..end].chars().collect();
        let back: Vec<char> = w.iter().rev().copied().collect();
        w.len() > 1 && w != back && w.iter().all(char::is_ascii_uppercase) && [back.iter().collect::<String>(), back.iter().map(|c| format!("{c}'")).collect::<String>()].iter().any(|p| t.contains(p.as_str()))
    })
}

/// 行 `C=A'B` の下の `C'=B'A`: 転置すると、積の順が逆になり、' の有無が入れ替わる
fn crossed(row: &str, own: &str) -> bool {
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (row, own) = (plain(row), plain(own));
    let (Some((n, w)), Some((m, v))) = (row.split_once('='), own.split_once('=')) else { return false };
    if !letter(n) || m != format!("{n}'") {
        return false;
    }
    let mut parts: Vec<String> = Vec::new();
    for c in w.chars() {
        match c {
            '\'' if parts.last().is_some_and(|p| p.len() == 1) => parts.last_mut().expect("文字").push('\''),
            c if c.is_ascii_uppercase() => parts.push(c.to_string()),
            _ => return false,
        }
    }
    parts.len() > 1 && parts.iter().rev().map(|p| if p.len() == 2 { p[..1].to_string() } else { format!("{p}'") }).collect::<String>() == v
}

/// 値を書いた行列と、決めていない行列の文字が並ぶ文の、決めていない文字の頭 $\forall B\in M_2(\mathbb R)$
fn heads(now: &str, lines: &[String]) -> Option<String> {
    let names: Vec<String> = Scan::new(now)?.names().into_iter().filter(|n| letter(n) && !matches!(n.as_str(), "T" | "E" | "I" | "O")).collect();
    let size = |n: &String| lines.iter().find(|l| literal(l, n)).map(|l| {
        let inner = l.split_once('=').map_or("", |x| x.1).trim();
        let inner = inner.trim_start_matches('⟦').trim_end_matches('⟧');
        (split(inner, |c| c == ';').len(), split(split(inner, |c| c == ';')[0], |c| c == ',').len())
    });
    let known: Vec<(usize, usize)> = names.iter().filter_map(size).collect();
    let (n, m) = *known.first()?;
    let free: Vec<&String> = names.iter().filter(|x| size(x).is_none()).collect();
    (n == m && known.iter().all(|k| *k == (n, m)) && !free.is_empty() && now.contains('=') && !now.contains(['∀', '∃', '⦃']) && !now.contains("@forall")).then(|| free.iter().map(|x| format!("@forall({x}∈M_{n}(ℝ)) ")).collect())
}

/// ' を転置と読んだ一覧と行。読まないときは None
fn primes(own: &str, lines: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    let others = || lines.iter().map(|l| l.trim()).filter(|l| *l != own);
    if !own.contains('\'') && !others().any(|l| l.contains('\'')) {
        return None;
    }
    let (now, mut names) = turned(own)?;
    let capitals = |t: &str| Scan::new(t).map_or(Vec::new(), |s| s.names().into_iter().filter(|n| letter(n)).collect::<Vec<_>>());
    // 同じ文字を使う行
    let mine = capitals(own);
    let mut out = Vec::new();
    let mut sign = transposes(own) || others().any(|l| crossed(l, own) || mine.iter().any(|n| literal(l, n)));
    for l in lines {
        let near = l.trim() != own && l.contains('\'') && capitals(l).iter().any(|n| mine.contains(n));
        if !near {
            out.push(l.clone());
            continue;
        }
        let (t, more) = turned(l)?;
        names.extend(more);
        sign |= transposes(l);
        out.push(t);
    }
    // 「A は対称行列」の下の A'=A
    sign |= others().any(|l| l.contains('は') && matrix_rules::premises::said(l).is_some() && mine.iter().any(|n| l.contains(n.as_str())));
    sign |= others().any(|l| l.contains('∈') && (l.contains("M_") || l.contains("ℝ^(")) && mine.iter().any(|n| crate::generic::uses(l, n)));
    let worded = others().any(|l| l.contains('は') && matrix_rules::premises::said(l).is_some());
    let used = own.contains('\'') || out.len() == lines.len() && out.iter().zip(lines).any(|(a, b)| a != b);
    if !sign || !used {
        return None;
    }
    // K'・E' は、完全楕円積分の補母数の値のことがある
    if names.iter().any(|n| matches!(n.as_str(), "E" | "I" | "O")) {
        return None;
    }
    // 値を書いた行列の A' は、今までの道が読む。A'=P⁻¹AP・A'=B と決めた A' は、別の行列
    for n in &names {
        // C=A'B の下の C'=B'A は、決める行でなく主張
        let told = others().any(|l| crossed(l, own) || left_name(l).as_ref() == Some(n) && own.trim_start().starts_with(&format!("{n}'")));
        let apart = lines.iter().map(|l| l.trim()).filter(|l| !told || *l != own).chain((!told).then_some(own)).any(|l| l.split_once('=').is_some_and(|(a, b)| a.trim() == format!("{n}'") && !matches!(b.trim().trim_start_matches('-').trim(), x if x == n) && !worded));
        if apart || taken(n, own, lines, params) {
            return None;
        }
    }
    if !names.is_empty() && names.iter().all(|n| others().any(|l| literal(l, n))) && !own.contains(")'") {
        return None;
    }
    Some((now, out))
}

/// 上の行をそろえる: 1 行に並べた条件 `[A,B]=O, [A,C]=O` は 1 つずつに。行 $C=[A,B]$（画面からは区間の集合として届く）は、この行が C を行列として使えば
/// 交換子に
fn named(own: &str, lines: &[String], params: &Params) -> Vec<String> {
    let used = ["@det", "@tr", "@rank", "⟦", "^(T)"].iter().any(|w| own.contains(w)) || own.split(['=', '+', '-']).any(|t| {
        let t = t.trim();
        matches!(t, "O" | "E") || t.len() == 2 && t.bytes().all(|b| b.is_ascii_uppercase())
    });
    lines.iter().flat_map(|l| {
        if l == own || !l.contains('[') {
            return vec![l.clone()];
        }
        if let (true, Some((n, set))) = (used, l.split_once('=')) {
            let inner = set.trim().strip_prefix("⦃x∣x∈(").and_then(|t| t.strip_suffix(")⦄"));
            if let Some(now) = inner.filter(|_| letter(n.trim()) && crate::generic::uses(own, n.trim())).and_then(|t| opened(&format!("{t}=O"), own, lines, params, None)) {
                return vec![format!("{}={}", n.trim(), now.trim_end_matches("=O"))];
            }
        }
        let parts = split(l, |c| c == ',');
        // 宣言の後ろに並べた条件 A,B∈M_n(ℝ), [A,B]=O も
        let from = parts.iter().position(|p| p.contains('=') && !p.contains('∈')).unwrap_or(parts.len());
        if parts.len() > 1 && parts[from..].iter().all(|p| p.contains('=')) && (from == 0 || from < parts.len() && parts[from - 1].contains('∈')) {
            let head = parts[..from].join(",");
            (from > 0).then_some(head).into_iter().chain(parts[from..].iter().map(|p| p.trim().to_string())).collect()
        } else {
            vec![l.clone()]
        }
    }).collect()
}

/// $X^\top X\succeq O$・$XX^\top\succeq O$: どの大きさでも半正定値
fn gram(now: &str, own: &str, lines: &[String], params: &Params) -> Option<String> {
    let (l, r) = now.split_once('≽')?;
    let t: String = l.chars().filter(|c| !matches!(c, ' ' | '(' | ')')).collect();
    let x = t.replace("^T", "");
    let c: Vec<char> = x.chars().collect();
    let fine = matches!(r.trim(), "O" | "0") && c.len() == 2 && c[0] == c[1] && c[0].is_ascii_uppercase() && (t == format!("{0}^T{0}", c[0]) || t == format!("{0}{0}^T", c[0]));
    let n = c.first()?.to_string();
    // 値か宣言のある文字は、今までの道
    if !fine || taken(&n, own, lines, params) || lines.iter().any(|l| l.trim() != own && (left_name(l).as_deref() == Some(n.as_str()) || l.contains('∈') && crate::generic::uses(l, &n))) {
        return None;
    }
    let (a, b) = if t.starts_with(&format!("{n}^T")) { (format!("{n}ᵀ{n}"), format!("{n}v")) } else { (format!("{n}{n}ᵀ"), format!("{n}ᵀv")) };
    Some(format!("成り立つ（真）。どの大きさの行列 {n} でも（どのベクトル v でも vᵀ({a})v = |{b}|² ≥ 0 なので、半正定値です）"))
}

// ---------------------------------------------------------------------------
// 口
// ---------------------------------------------------------------------------

/// 行の記号を書き直す。一覧の行が変わったときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let marked = |l: &str| l.contains(['\'', '≽', '∈']) || l.contains('[') && l.contains(',');
    if crate::implicit_maps::fragment() || !src.lines().chain(rows.iter().map(String::as_str)).any(marked) {
        return None;
    }
    let mut changed: Option<String> = None;
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        if own.is_empty() || crate::derivatives::answered(&own).is_some() || !own.contains(['=', '≠', '≽', '≻', '≤', '≥', '<', '>']) || own.starts_with('@') && OTHER.iter().any(|w| own.contains(w)) {
            continue;
        }
        let all: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
        // 成分が微分形式の行列の [A,B]=A∧B+B∧A
        let wedge = |l: &str| {
            let c: Vec<char> = l.chars().filter(|c| !c.is_whitespace()).collect();
            ["dx", "dy", "dz", "dt", "d theta", "dr"].iter().any(|d| l.contains(&format!("{d} ")) || l.contains(&format!("{d}∧")) || l.contains(&format!("{d},")) || l.contains(&format!("{d};")) || l.contains(&format!("{d}⟧")) || l.trim_end().ends_with(d)) || c.windows(3).any(|w| w[1] == '∧' && w[0].is_ascii_uppercase() && w[2].is_ascii_uppercase())
        };
        if wedge(&own) || all.iter().any(|l| wedge(l)) {
            continue;
        }
        let mut notes: Vec<String> = Vec::new();
        let (mut now, mut lines) = (own.clone(), named(&own, &all, params));
        if all.iter().zip(&lines).any(|(a, b)| a.contains("⦃x∣x∈([") && a != b) || all.len() == lines.len() && all.iter().zip(&lines).any(|(a, b)| a != b) {
            notes.push("[A, B] は交換子 AB − BA と読みました".into());
        }
        let all = lines.clone();
        if let Some((t, l)) = primes(&own, &all, params) {
            notes.push("行列の A′ は、転置 Aᵀ と読みました".into());
            (now, lines) = (t, l);
        }
        // 交換子: この行にあるか、同じ文字を使う条件の行にあるとき
        let end = lines.iter().position(|l| *l == own).unwrap_or(lines.len());
        let product = lines[..end].iter().find_map(|l| Product::read(l));
        if let Some(p) = Product::read(&now).filter(|p| !p.usual() && product.is_none()) {
            // 括弧積をほかの式に決める行は、真偽を言わない
            if opened(&format!("[{},{}]", p.left, p.right), &own, &lines, params, None).is_some() {
                let kind = format!("括弧積 [{0}, {1}] の定義（下の行の [{0}, {1}] は、この式で計算します。決めない行では、交換子 {0}{1} − {1}{0} と読みます）", p.left, p.right);
                *row = crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
            }
            continue;
        }
        let names = |t: &str| Scan::new(&t.replace(['[', ']', ','], " ")).map_or(Vec::new(), |s| s.names());
        let mine = names(&now);
        let near = |l: &String| l.contains('[') && l.contains(',') && *l != own && Product::read(l).is_none() && names(l).iter().any(|n| letter(n) && mine.contains(n));
        if now.contains('[') || lines[..end].iter().any(near) {
            // どの文字にも値の決まった行列の行は、今までの道（成分の計算）が読む
            let valued = product.is_none() && mine.iter().filter(|n| letter(n) && !matches!(n.as_str(), "E" | "I" | "O" | "T")).all(|n| lines.iter().any(|l| literal(l, n)));
            // 条件の行 [A,B]=O は、AB=BA と同じ
            let commuting = |t: &str| -> Option<String> {
                let (l, _) = t.split_once('=').filter(|(_, r)| matches!(r.trim(), "O" | "0") && product.is_none())?;
                let (0, end, a, b) = innermost(l.trim())? else { return None };
                (end + 1 == l.trim().len() && operand(&a, &own, &lines, params) && operand(&b, &own, &lines, params)).then(|| format!("{0}{1}={1}{0}", factor(&a), factor(&b)))
            };
            let read = |t: &str| if t.contains('[') { opened(t, &own, &lines, params, product.as_ref()) } else { Some(t.to_string()) };
            let given: Option<Vec<String>> = lines.iter().enumerate().map(|(k, l)| if k < end && near(l) { commuting(l).or_else(|| read(l)) } else { Some(l.clone()) }).collect();
            if let (false, Some(t), Some(given)) = (valued, read(&now), given) {
                let note = match &product {
                    Some(p) if !p.usual() => format!("[{0}, {1}] は、上の行の式で計算しました", p.left, p.right),
                    _ => "[A, B] は交換子 AB − BA と読みました".into(),
                };
                if !notes.contains(&note) {
                    notes.push(note);
                }
                now = t;
                lines = given.into_iter().filter(|l| Product::read(l).is_none()).collect();
            }
        }
        // 宣言した行列 Q∈O(n) と、宣言していない行列 B の文
        if notes.is_empty() && ["@det", "@tr", "@rank", "^(T)"].iter().any(|w| now.contains(w)) && !now.contains(['∀', '⟦', '⦃', '∈']) {
            let belongs = |n: &String| lines.iter().any(|l| *l != own && l.contains('∈') && crate::generic::uses(l, n));
            let free: Vec<String> = names(&now).into_iter().filter(|n| letter(n) && !matches!(n.as_str(), "T" | "E" | "I" | "O")).collect();
            if free.iter().any(belongs) && free.iter().any(|n| !belongs(n) && !lines.iter().any(|l| *l != own && crate::generic::uses(l, n))) {
                let sheet = Sheet::new(params, &lines, std::slice::from_ref(&now));
                let mut more = Vec::new();
                if let Some(answer) = matrix_rules::sure(&now, &sheet, &mut more) {
                    told_with(&answer, more, Vec::new());
                    *row = answer;
                    continue;
                }
            }
        }
        if let Some(kind) = gram(&now, &own, &lines, params) {
            *row = crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
            told_with(row, notes, Vec::new());
            continue;
        }
        if notes.is_empty() {
            continue;
        }
        // 値を書いた行列と並ぶ、決めていない文字は、同じ大きさの行列
        if let Some(h) = heads(&now, &lines) {
            now = format!("{h}({now})");
        }
        // 自分の行も、書き直した文で一覧に残す
        for l in lines.iter_mut().filter(|l| **l == own) {
            *l = now.clone();
        }
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(&now));
        let mut more = Vec::new();
        match matrix_rules::sure(&now, &sheet, &mut more) {
            Some(answer) => {
                notes.extend(more);
                told_with(&answer, notes, Vec::new());
                *row = answer;
            }
            None => {
                told_with(&now, notes, Vec::new());
                *row = now;
                changed = Some(lines.join("\n"));
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(t: &str) -> Option<String> {
        opened(t, t, &[], &Params::new(), None)
    }

    #[test]
    fn brackets_of_matrices_open() {
        assert_eq!(read("[A,B]=O").as_deref(), Some("(AB-BA)=O"));
        assert_eq!(read("[A+B,C]=O").as_deref(), Some("((A+B)C-C(A+B))=O"));
        assert_eq!(read("[A,[B,C]]=O").as_deref(), Some("(A((BC-CB))-((BC-CB))A)=O"));
        assert_eq!(read("x∈[A,B]"), None);
        assert_eq!(read("M=[A,B]"), None);
        assert_eq!(read("[a,b]=e"), None);
        assert_eq!(read("E[X,Y]=0"), None);
    }

    #[test]
    fn primes_are_transposes_only_with_a_sign() {
        let read = |t: &str| primes(t, &[], &Params::new()).map(|x| x.0);
        assert_eq!(read("(AB)'=B'A'").as_deref(), Some("(AB)^(T)=B^(T)A^(T)"));
        assert_eq!(read("@det A'= @det A").as_deref(), Some("@det A^(T)= @det A"));
        for t in ["(FG)'=F'G+FG'", "(AB)'=A'B+AB'", "A'=-A", "f'=f", "(A+B)'=A'+B'", "A'=AB"] {
            assert_eq!(read(t), None, "{t}");
        }
    }
}
