//! $\{0,1\}^n$ の元に付けた 1 つの文字を、成分に開く（文書 32 の BA1）。
//!
//! `@sumset(v; v∈⦃0,1⦄^(3)) (-1)^(f(v)+v_1)` → `@sumset((v_1,v_2,v_3); (v_1,v_2,v_3)∈⦃0,1⦄^(3)) (-1)^(f(v_1,v_2,v_3)+v_1)`。
//!
//! - 文字を束縛する書き方は 3 つ: Σ・Π の添字、集合 `⦃v∣v∈S^(n)∧…⦄`、`@forall(v∈S^(n))`。S は書き並べた有限集合
//! - n は数か、整数のスライダー（使ったスライダーに数える）
//! - 関数の引数の中の式 `f(v⊕e_1)` は、成分ごとの式を引数に並べる。その中の `e_1` は基本ベクトル
//! - 番号が文字の `v_(i)`・`e_(i)` は、番号ごとの場合分けにする

use super::rewrite::brackets;
use super::Names;
use crate::eval::Params;
use crate::parser::{tokenize, Rel, Tok, Token};

/// 開く文字 1 つ
pub(super) struct Vector {
    pub name: String,
    pub n: usize,
    /// 同じ行の、同じ成分の数のほかの文字。f(v⊕u) の引数を成分ごとに並べるときに、一緒に開く
    pub others: Vec<String>,
}

pub(super) struct Scan {
    chars: Vec<char>,
    pub toks: Vec<Token>,
    pub close: Vec<usize>,
}

impl Scan {
    pub fn new(src: &str) -> Option<Scan> {
        let toks = tokenize(src).ok()?;
        let close = brackets(&toks)?;
        Some(Scan { chars: src.chars().collect(), toks, close })
    }

    pub fn text(&self, a: usize, b: usize) -> String {
        self.chars[self.toks[a].pos..self.toks[b].pos].iter().collect()
    }

    pub fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    /// 字句 `k` を囲む、いちばん内側の開き括弧
    pub fn around(&self, k: usize) -> Option<usize> {
        (0..k).rev().find(|&o| self.close[o] > k)
    }

    /// 括弧 `open` の中の、いちばん外のカンマで分けた範囲
    pub fn components(&self, open: usize) -> Vec<(usize, usize)> {
        components(self, open)
    }
}

/// `v∈⦃0,1⦄^(n)` の n（`at` は ∈ の字句）と、その後ろの字句
fn power(s: &Scan, at: usize, params: &Params) -> Option<(usize, usize)> {
    if s.tok(at) != Some(&Tok::Sym('∈')) || s.tok(at + 1) != Some(&Tok::Sym('⦃')) {
        return None;
    }
    let end = s.close[at + 1];
    if (at + 2..end).any(|k| s.tok(k) == Some(&Tok::Sym('∣'))) || s.tok(end + 1) != Some(&Tok::Caret) || s.tok(end + 2) != Some(&Tok::LParen) || s.tok(end + 4) != Some(&Tok::RParen) {
        return None;
    }
    let n = match s.tok(end + 3)? {
        Tok::Num(n) => *n,
        Tok::Var(v) => {
            let n = params.get(v)?.re;
            crate::expand::note_params(std::slice::from_ref(v));
            n
        }
        _ => return None,
    };
    (n.fract() == 0.0 && (1.0..=4096.0).contains(&n)).then_some((n as usize, end + 5))
}

/// 行の中の、いちばん左の束縛（文字・範囲の始まりと終わりの字句・∈ の後ろの字句）
fn find(s: &Scan, params: &Params) -> Option<(Vector, usize, usize)> {
    let end = s.toks.len() - 1;
    for k in 1..end {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some((n, _)) = power(s, k + 1, params) else { continue };
        let Some(open) = s.around(k) else { continue };
        let op = open.checked_sub(1).and_then(|o| s.tok(o));
        let vector = || Vector { name: v.clone(), n, others: others(s, v, n, params) };
        // Σ・Π の添字と、∀・∃: 中身は、囲む括弧の終わりまで
        let binder = matches!(op, Some(Tok::Op(o)) if matches!(o.as_str(), "sumset" | "prodset" | "bigoplus") && s.tok(open + 1) == Some(&Tok::Var(v.clone())) && s.tok(open + 2) == Some(&Tok::Semi) || matches!(o.as_str(), "forall" | "exists" | "unique") && open + 1 == k);
        if binder {
            let stop = s.around(open - 1).map_or(end, |o| s.close[o]);
            // 同じ文字を束縛し直す所まで
            let again = (s.close[open] + 1..stop).find(|&i| matches!(s.tok(i), Some(Tok::Op(o)) if matches!(o.as_str(), "sumset" | "prodset" | "bigoplus" | "forall" | "exists" | "unique")) && s.tok(i + 2) == Some(&Tok::Var(v.clone())));
            return Some((vector(), open + 1, again.unwrap_or(stop)));
        }
        // ⦃v∣…⦄（条件の並びが括弧の中にあってもよい）
        let set = (0..k).rev().find(|&o| s.close[o] > k && s.tok(o) == Some(&Tok::Sym('⦃')) && s.tok(o + 1) == Some(&Tok::Var(v.clone())) && s.tok(o + 2) == Some(&Tok::Sym('∣')));
        if let Some(o) = set {
            return Some((vector(), o + 1, s.close[o]));
        }
    }
    None
}

/// 成分の名前（計算エンジンの文）。w_2 などは座標の名前なので避ける
pub(super) fn component(v: &str, k: usize) -> String {
    let base = if v == "w" { "omega" } else { v };
    let written = crate::views::written(base);
    format!("{written}_{k}")
}

/// 行の中で {0,1}^n を動く、`v` のほかの文字
fn others(s: &Scan, v: &str, n: usize, params: &Params) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.toks.len() {
        if let Some(Tok::Var(o)) = s.tok(k) {
            if o != v && !out.contains(o) && power(s, k + 1, params).is_some_and(|p| p.0 == n) {
                out.push(o.clone());
            }
        }
    }
    out
}

/// 字句の名前 `v1`（`v_1` と書いたもの）の番号
fn numbered(name: &str, v: &Vector) -> Option<usize> {
    name.strip_prefix(v.name.as_str()).and_then(|d| d.parse().ok()).filter(|j| (1..=v.n).contains(j))
}

/// 字句 k が `w_1` か（字句では、座標の w と同じ名前になる）
fn first_w(s: &Scan, k: usize) -> bool {
    s.text(k, k + 1).trim_end() == "w_1"
}

/// 番号 `index` の文で場合分けした値
fn chosen(index: &str, values: &[String]) -> String {
    let cases: Vec<String> = values.iter().enumerate().map(|(k, v)| format!("{v},{index}={}", k + 1)).collect();
    format!("@cases({})", cases.join(";"))
}

/// `a..b` の字句の文を、文字を開いて作る。`part` があれば、その番号の成分だけ
pub(super) fn open_range(s: &Scan, a: usize, b: usize, v: &Vector, part: Option<usize>, names: &Names) -> String {
    let mut out = String::new();
    let mut k = a;
    while k < b {
        let index = |k: usize| (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close[k + 2]);
        match s.tok(k) {
            Some(Tok::Var(n)) if *n == v.name && first_w(s, k) => {
                out += &component(&v.name, 1);
                k += 1;
            }
            Some(Tok::Var(n)) if part.is_some() && v.others.contains(n) && index(k).is_none() && !first_w(s, k) => {
                out += &component(n, part.unwrap_or(1));
                k += 1;
            }
            Some(Tok::Var(n)) if *n == v.name => {
                if let Some(end) = index(k) {
                    // v_(i)
                    let i = open_range(s, k + 3, end, v, None, names);
                    let all: Vec<String> = (1..=v.n).map(|j| component(&v.name, j)).collect();
                    out += &match i.trim().parse::<usize>() {
                        Ok(j) if (1..=v.n).contains(&j) => component(&v.name, j),
                        _ => chosen(i.trim(), &all),
                    };
                    k = end + 1;
                    continue;
                }
                match part {
                    Some(j) => out += &component(&v.name, j),
                    None => {
                        let all: Vec<String> = (1..=v.n).map(|j| component(&v.name, j)).collect();
                        out += &format!("({})", all.join(","));
                    }
                }
                k += 1;
            }
            // 名前を替えた成分（w_1 → ω_1）
            Some(Tok::Var(n)) if v.name == "w" && numbered(n, v).is_some() => {
                out += &component(&v.name, numbered(n, v).unwrap_or(1));
                k += 1;
            }
            // 基本ベクトル e_1・e_(i)。関数の引数の外（v⊕e_1=w）では組
            Some(Tok::Var(n)) if basis(n).is_some_and(|b| b <= v.n) => {
                let unit = |j: usize| if basis(n) == Some(j) { "1" } else { "0" };
                match part {
                    Some(j) => out += unit(j),
                    None => out += &format!("({})", (1..=v.n).map(unit).collect::<Vec<_>>().join(",")),
                }
                k += 1;
            }
            Some(Tok::Var(n)) if n == BASIS && index(k).is_some() => {
                let end = index(k).unwrap_or(k);
                let i = open_range(s, k + 3, end, v, None, names);
                let unit = |j: usize| chosen(i.trim(), &(1..=v.n).map(|b| if b == j { "1".into() } else { "0".into() }).collect::<Vec<_>>());
                match part {
                    Some(j) => out += &unit(j),
                    None => out += &format!("({})", (1..=v.n).map(unit).collect::<Vec<_>>().join(",")),
                }
                k = end + 1;
            }
            // 値が組の名前 w=(1,0,0) の、この番号の成分
            Some(Tok::Var(n)) if part.is_some() && names.tuples.get(n) == Some(&v.n) && index(k).is_none() && !first_w(s, k) => {
                out += &format!("{}_({})", crate::views::written(n), part.unwrap_or(1));
                k += 1;
            }
            // 組で書いた向き (1,0,0) の、この番号の成分（呼び出しの括弧は別）
            Some(Tok::LParen) if part.is_some() && !matches!(k.checked_sub(1).and_then(|p| s.tok(p)), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::RParen)) && components(s, k).len() == v.n => {
                let (from, to) = components(s, k)[part.unwrap_or(1) - 1];
                out += &format!("({})", open_range(s, from, to, v, None, names));
                k = s.close[k] + 1;
            }
            // 関数の引数: 文字か基本ベクトルを含む引数を、成分ごとに並べる
            Some(Tok::Var(f)) if s.tok(k + 1) == Some(&Tok::LParen) && *f != v.name && names.functions.contains_key(f) => {
                let close = s.close[k + 1];
                out += &s.text(k, k + 2);
                let mut from = k + 2;
                let mut args = Vec::new();
                let mut i = from;
                while i <= close {
                    if i == close || s.tok(i) == Some(&Tok::Comma) {
                        // 引数の全体が 1 つの呼び出し G(G(v)) なら、組の値をそのまま渡す
                        let first = (from..i).find(|&j| !matches!(s.tok(j), Some(Tok::Var(n)) if names.functions.contains_key(n)));
                        let call = first == Some(from + 1) && s.tok(from + 1) == Some(&Tok::LParen) && s.close[from + 1] + 1 == i;
                        if mentions(s, from, i, v) && !call {
                            args.extend((1..=v.n).map(|j| open_range(s, from, i, v, Some(j), names)));
                        } else {
                            args.push(open_range(s, from, i, v, None, names));
                        }
                        from = i + 1;
                    }
                    i = if s.close[i] > i { s.close[i] + 1 } else { i + 1 };
                }
                out += &args.join(",");
                out += &s.text(close, close + 1);
                k = close + 1;
            }
            _ => {
                out += &s.text(k, k + 1);
                k += 1;
            }
        }
    }
    out
}

/// 括弧 `open` の中の、いちばん外のカンマで分けた範囲
fn components(s: &Scan, open: usize) -> Vec<(usize, usize)> {
    let end = s.close[open];
    let mut out = Vec::new();
    let mut from = open + 1;
    let mut k = from;
    while k <= end {
        if k == end || s.tok(k) == Some(&Tok::Comma) {
            out.push((from, k));
            from = k + 1;
        }
        k = if s.close[k] > k { s.close[k] + 1 } else { k + 1 };
    }
    out
}

/// 基本ベクトルの仮の名前（字句は e を数と読むので、先に替える）
pub(super) const BASIS: &str = "basisvector";

/// 文の中の `e_1`・`e_(i)` を [`BASIS`] に
pub(super) fn named_basis(source: &str) -> String {
    let mut out = String::new();
    let mut before = ' ';
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        if c == 'e' && rest[1..].starts_with('_') && !before.is_alphanumeric() && before != '{' && before != '_' {
            out += &format!("{{{BASIS}}}");
        } else {
            out.push(c);
        }
        before = c;
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// `e_1` → 1
fn basis(name: &str) -> Option<usize> {
    name.strip_prefix(BASIS).and_then(|d| d.parse().ok()).filter(|k| *k > 0)
}

/// 引数が、文字の全体（番号の付かない v）を使うか
fn mentions(s: &Scan, a: usize, b: usize, v: &Vector) -> bool {
    (a..b).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if *n == v.name) && s.tok(k + 1) != Some(&Tok::Sub) && !first_w(s, k))
}

/// 組を 1 つの文字で受ける定義 `w(s)=… (-1)^(f(x)+s*x)`・`g(p)=… p_(i)^(b_(i))`（同じ行の Σ が {0,1}^n を動く。文書 32 の BA4）の、
/// 引数を成分に開いた文 `w(s_1,s_2,s_3)=…`。引数が数なら None
pub(super) fn argument(source: &str, params: &Params) -> Option<String> {
    let s = Scan::new(source)?;
    let (Some(Tok::Var(_)), Some(Tok::LParen), Some(Tok::Var(p)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.tok(4)) else { return None };
    let bound: Vec<(String, usize)> = (5..s.toks.len()).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some((v.clone(), power(&s, k + 1, params)?.0)) } else { None }).collect();
    let v = Vector { name: p.clone(), n: bound.first()?.1, others: Vec::new() };
    if bound.iter().any(|b| b.1 != v.n || b.0 == *p) {
        return None;
    }
    // 番号の付いた p_(i)・p_1 か、動く組との内積 p·x か、成分ごとの順序 b≤p
    let moving = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if bound.iter().any(|b| b.0 == *v));
    let star = |k: usize| matches!(s.tok(k), Some(Tok::Star | Tok::Rel(Rel::Le | Rel::Ge)));
    let vector = (5..s.toks.len()).any(|k| match s.tok(k) {
        Some(Tok::Var(n)) if n == p => s.tok(k + 1) == Some(&Tok::Sub) || first_w(&s, k) || star(k + 1) && moving(k + 2) || star(k - 1) && moving(k - 2),
        Some(Tok::Var(n)) => numbered(n, &v).is_some(),
        _ => false,
    });
    if !vector {
        return None;
    }
    let all: Vec<String> = (1..=v.n).map(|j| component(p, j)).collect();
    Some(s.text(0, 2) + &all.join(",") + ")=" + &open_range(&s, 5, s.toks.len() - 1, &v, None, &Names::default()))
}

/// 関数の呼び出し `f((x,y,z)⊕e_(i))`（引数は 1 つで、組を含む）の引数を、成分に開く
fn basis_calls(source: &str, names: &Names) -> Option<String> {
    let text = named_basis(source);
    let s = Scan::new(&text)?;
    let last = s.toks.len() - 1;
    let (mut out, mut done, mut k) = (String::new(), 0, 0);
    while k < last {
        let n = match (s.tok(k), s.tok(k + 1)) {
            (Some(Tok::Var(f)), Some(Tok::LParen)) => names.functions.get(f).map_or(0, Vec::len),
            _ => 0,
        };
        let end = s.close[k + 1];
        let numbered = |j: usize| matches!(s.tok(j), Some(Tok::Var(b)) if b == BASIS) && s.tok(j + 1) == Some(&Tok::Sub);
        let tuple = |j: usize| s.tok(j) == Some(&Tok::LParen) && components(&s, j).len() == n && s.tok(j - 1) != Some(&Tok::Sub);
        if n > 1 && components(&s, k + 1).len() == 1 && (k + 2..end).any(numbered) && (k + 2..end).any(tuple) {
            let v = Vector { name: String::new(), n, others: Vec::new() };
            out += &s.text(done, k + 2);
            out += &(1..=n).map(|j| open_range(&s, k + 2, end, &v, Some(j), names)).collect::<Vec<_>>().join(",");
            (done, k) = (end, end);
        }
        k += 1;
    }
    (done > 0).then(|| out + &s.text(done, last)).filter(|t| !t.contains(BASIS))
}

/// 成分ごとの順序 `b<=s`（b は {0,1}^n を動く文字。s は同じ行の動く文字・定義の左辺の引数・組の名前・組）を、`(b_1<=s_1∧b_2<=s_2)` に。
/// $a_S=\bigoplus_{b\le S}f(b)$ の添字に使う
fn order(source: &str, names: &Names, params: &Params) -> Option<String> {
    let s = Scan::new(source)?;
    let last = s.toks.len() - 1;
    let size = |name: &str| (0..last).find_map(|k| if s.tok(k) == Some(&Tok::Var(name.into())) { power(&s, k + 1, params).map(|p| p.0) } else { None });
    let head = if s.tok(1) == Some(&Tok::LParen) && s.tok(3) == Some(&Tok::RParen) && s.tok(4) == Some(&Tok::Rel(Rel::Eq)) { s.tok(2) } else { None };
    // 片側 1 つ: (字句の範囲, 成分, 動く文字の n)
    let side = |from: usize, to: usize| -> Option<(Vec<String>, Option<usize>, Option<usize>)> {
        match s.tok(from)? {
            Tok::Var(v) if from + 1 == to => {
                let n = size(v);
                let known = n.is_some() || head == Some(&Tok::Var(v.clone())) || names.tuples.contains_key(v);
                known.then(|| (vec![crate::views::written(v)], n, names.tuples.get(v).copied()))
            }
            Tok::LParen if s.close[from] + 1 == to => {
                let parts: Vec<String> = components(&s, from).iter().map(|(a, b)| s.text(*a, *b)).collect();
                let n = parts.len();
                (n > 1).then_some((parts, None, Some(n)))
            }
            _ => None,
        }
    };
    for k in 1..last {
        let Some(Tok::Rel(rel @ (Rel::Le | Rel::Ge))) = s.tok(k) else { continue };
        let from = if s.tok(k - 1) == Some(&Tok::RParen) { (0..k).rev().find(|&o| s.close[o] == k - 1)? } else { k - 1 };
        let to = if s.tok(k + 1) == Some(&Tok::LParen) { s.close[k + 1] + 1 } else { k + 2 };
        let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Comma | Tok::Semi | Tok::LParen | Tok::RParen | Tok::Eof | Tok::Sym('∧' | '∣' | '⦄' | '⇒')));
        if !edge(from.checked_sub(1).and_then(|p| s.tok(p))) || !edge(s.tok(to)) {
            continue;
        }
        let (Some(l), Some(r)) = (side(from, k), side(k + 1, to)) else { continue };
        let Some(n) = l.1.or(r.1) else { continue };
        if [&l, &r].iter().any(|x| x.1.or(x.2).is_some_and(|m| m != n)) {
            continue;
        }
        let at = |x: &(Vec<String>, Option<usize>, Option<usize>), j: usize| if x.0.len() == n && n > 1 { format!("({})", x.0[j].trim()) } else { format!("{}_({})", x.0[0], j + 1) };
        let sign = if *rel == Rel::Le { "<=" } else { ">=" };
        let all: Vec<String> = (0..n).map(|j| format!("{}{sign}{}", at(&l, j), at(&r, j))).collect();
        let text = format!("{}({}){}", s.text(0, from), all.join("∧"), s.text(to, last));
        return Some(order(&text, names, params).unwrap_or(text));
    }
    None
}

/// 行の中の文字を全部開く（無ければ None）
pub(super) fn open(source: &str, names: &Names, params: &Params) -> Option<String> {
    // 組に番号の文字の基本ベクトルを足した点 f((x,y,z)⊕e_(i))（文書 32 の BA12）
    let shifted = if source.contains("e_(") { basis_calls(source, names) } else { None };
    if !source.contains("⦄^(") {
        return shifted;
    }
    let source = shifted.as_deref().unwrap_or(source);
    let ordered = order(source, names, params);
    let source = ordered.as_deref().unwrap_or(source);
    let headed = argument(source, params);
    let source = headed.as_deref().unwrap_or(source);
    // 束縛する文字が無ければ、名前は替えない
    let text = named_basis(source);
    if find(&Scan::new(&text)?, params).is_none() {
        return ordered;
    }
    let mut out: Option<String> = Some(text);
    for _ in 0..16 {
        let text = out.as_deref().unwrap_or(source);
        let s = Scan::new(text)?;
        let Some((v, a, b)) = find(&s, params) else { break };
        let next = s.text(0, a) + &open_range(&s, a, b, &v, None, names) + &s.text(b, s.toks.len() - 1);
        out = Some(next);
    }
    out
}

/// 組の範囲 `(x,y)∈⦃0,1⦄^(n)` の指数のスライダーを、今の値にする（無ければ None）
pub(super) fn exponents(source: &str, params: &Params) -> Option<String> {
    if !source.contains("⦄^(") {
        return None;
    }
    let s = Scan::new(source)?;
    for k in 0..s.toks.len() {
        if let (Some(_), Some(Tok::Var(n))) = (power(&s, k, params), s.close.get(k + 1).and_then(|e| s.tok(e + 3))) {
            let at = s.close[k + 1] + 3;
            let value = params.get(n)?.re;
            let text = s.text(0, at) + &format!("{value}") + &s.text(at + 1, s.toks.len() - 1);
            return Some(exponents(&text, params).unwrap_or(text));
        }
    }
    None
}

/// 矢印の書き方 `f: \{0,1\}^n → \{0,1\}, (x,y) ↦ 式`（latex.ts は `@arrow f=⦃(x,y,w)∣((x,y,w)∈⦃0,1⦄^(2)×⦃0,1⦄)∧(w=式)⦄` を送る。n ≥ 2）を、
/// 関数の定義 `f(x,y)=式`（引数と値は 0・1 だけ）に。ほかの写像は None
pub(super) fn arrow(source: &str) -> Option<String> {
    let body = crate::expand::arrow_body(source)?;
    if !body.contains("⦄^(") {
        return None;
    }
    let s = Scan::new(body)?;
    let bits = |k: usize| s.tok(k) == Some(&Tok::Sym('⦃')) && s.tok(k + 1) == Some(&Tok::Num(0.0)) && s.tok(k + 2) == Some(&Tok::Comma) && s.tok(k + 3) == Some(&Tok::Num(1.0)) && s.tok(k + 4) == Some(&Tok::Sym('⦄'));
    let (Some(Tok::Var(_)), Some(Tok::Rel(Rel::Eq)), Some(Tok::Sym('⦃')), Some(Tok::LParen)) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3)) else { return None };
    let close = s.close[3];
    let vars: Vec<String> = (4..close).step_by(2).map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
    let (out, args) = vars.split_last()?;
    let member = (close..s.toks.len()).find(|&k| s.tok(k) == Some(&Tok::Sym('∈')))?;
    let (n, after) = power(&s, member, &Params::new())?;
    if n != args.len() || !bits(member + 1) || s.tok(after) != Some(&Tok::Cross) || !bits(after + 1) {
        return None;
    }
    // ∧ ( w = 式 )
    let at = (after..s.toks.len()).find(|&k| s.tok(k) == Some(&Tok::Sym('∧')))? + 1;
    if s.tok(at) != Some(&Tok::LParen) || s.tok(at + 1) != Some(&Tok::Var(out.clone())) || s.tok(at + 2) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let value = s.text(at + 3, s.close[at]);
    let written: Vec<String> = args.iter().map(|a| crate::views::written(a)).collect();
    // 引数が 0・1 でなければ値なし: 1 ∨ (x ⊕ y ⊕ …) は、値があればいつも 1
    let guard = written.iter().skip(1).fold(written[0].clone(), |e, v| format!("@bxor({e},{v})"));
    Some(format!("{}({})=@band({},@bor(1,{guard}))", s.text(0, 1), written.join(","), value.trim()))
}
