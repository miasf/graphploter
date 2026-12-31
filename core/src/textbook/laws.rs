//! 名前だけで書いた関数の等式を、「どの引数でも」の文に（文書 42 の ST10）。
//!
//! - $w(u,v)=-w(v,u)$: 書いた文字がどれも、決めた関数の引数にだけ使われ、値を決めていないとき。引数の種類は、関数の行の使い方で決める
//!   （成分 $u_1,u_2$ を使えば 2 次元のベクトル、使わなければ数）。数のときは、その関数の行の仮引数の文字だけ（$f(a)=3$ の $a$ はスライダーにする字）
//! - $f\circ g=g\circ f$・$f=g$: 両辺が決めた関数か、その合成のとき。値を比べるのは、宣言 $f:X\to Y$ があれば $X$、無ければ $\mathbb R$（仮引数が $z$ なら $\mathbb C$）
//!
//! 答えは、$\forall$ を付けた文の判定がそのまま出す（ここでは真偽を決めない）

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::written;

/// 関数の定義の行の頭 `f(x,y)=…`
pub(super) struct Head {
    pub name: String,
    pub params: Vec<String>,
    pub body: String,
}

/// 引数の種類
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Number,
    /// 次元（決まらなければ None）
    Vector(Option<usize>),
}

pub(super) fn head(line: &str) -> Option<Head> {
    let s = Scan::new(line)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let end = (s.tok(1) == Some(&Tok::LParen)).then(|| s.close(1))??;
    (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))).then_some(())?;
    let mut params = Vec::new();
    for (k, t) in (2..end).map(|k| (k, s.tok(k))) {
        match (k % 2, t) {
            (0, Some(Tok::Var(p))) if !params.contains(p) => params.push(p.clone()),
            (1, Some(Tok::Comma)) => {}
            _ => return None,
        }
    }
    let body = s.from(end + 2);
    (!params.is_empty() && !body.trim().is_empty()).then(|| Head { name: name.clone(), params, body })
}

/// 行の左辺の名前（`f(x)=…`・`A=…`・`a_n=…`）
pub(super) fn left_name(line: &str) -> Option<String> {
    let s = Scan::new(line.strip_prefix("@arrow").unwrap_or(line))?;
    let Tok::Var(v) = s.tok(0)? else { return None };
    matches!(s.tok(1), Some(Tok::Rel(Rel::Eq) | Tok::LParen | Tok::Sub)).then(|| v.clone())
}

impl Head {
    fn kind(&self, k: usize) -> Kind {
        let p = &self.params[k];
        let Some(s) = Scan::new(&self.body) else { return Kind::Number };
        if let Some(n) = s.components(p) {
            return Kind::Vector(Some(n.max(2)));
        }
        // 内積・大きさの括弧の中だけなら、ベクトルだが次元は分からない
        let mut uses = s.uses(p).peekable();
        if uses.peek().is_some() && uses.all(|k| s.around(k).first().is_some_and(|o| s.norm(*o) && matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Op(_))))) {
            return Kind::Vector(None);
        }
        Kind::Number
    }
}

/// 読む行を、∀ を付けた文と、その注に
pub(super) fn read(line: &str, lines: &[String], params: &Params) -> Result<Option<(String, String)>, String> {
    if line.starts_with('@') || !line.contains(['=', '≠']) || !(line.contains('(') || line.contains('∘') || line.len() < 24) {
        return Ok(None);
    }
    // f = f⁻¹・f⁻¹(x) = h(x)・g∘f = id は、値の文
    if let Some((t, _, note)) = super::relation_rows::functions(line, &super::Sheet::new(params, lines, &[])) {
        return Ok(Some((t, note)));
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let relation = |t: &Tok| *t == Tok::Rel(Rel::Eq) || *t == Tok::Sym('≠');
    let Some(at) = s.find_outside(relation) else { return Ok(None) };
    let other = |t: &Tok| matches!(t, Tok::Rel(_) | Tok::Comma) || matches!(t, Tok::Sym(c) if !crate::operations::is_star(*c)) || *t == Tok::Sym('≠');
    let (left, right) = (s.until(at), s.from(at + 1));
    if [&left, &right].iter().any(|t| Scan::new(t).is_none_or(|s| s.outside(other))) {
        return Ok(None);
    }
    let mut heads: Vec<Head> = Vec::new();
    // 右辺が自分を使う行 D(u,v)=-D(v,u) は、性質の行（axioms.rs）
    for h in lines.iter().filter(|l| l.as_str() != line).filter_map(|l| head(l)).filter(|h| !crate::generic::uses(&h.body, &h.name) && !endless(&h.body)) {
        if !heads.iter().any(|x| x.name == h.name) {
            heads.push(h);
        }
    }
    if heads.is_empty() {
        return Ok(None);
    }
    let sign = s.chars(s.start(at), s.end(at)).trim().to_string();
    if let Some(r) = functions(&left, &right, &sign, &heads, lines, params) {
        return Ok(Some(r));
    }
    calls(&s, line, [&left, &right], &heads, lines, params)
}

/// 関数だけの辺 `f∘g`・`f` の、名前の並び
fn chain(side: &str, heads: &[Head]) -> Option<Vec<usize>> {
    let t = side.trim();
    let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
    let s = Scan::new(t)?;
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        match (k % 2, s.tok(k)?) {
            (0, Tok::Var(v)) => out.push(heads.iter().position(|h| h.name == *v)?),
            (1, Tok::Compose) => {}
            _ => return None,
        }
    }
    (s.len_tokens() % 2 == 1).then_some(out)
}

fn functions(left: &str, right: &str, sign: &str, heads: &[Head], lines: &[String], params: &Params) -> Option<(String, String)> {
    let (a, b) = (chain(left, heads)?, chain(right, heads)?);
    let n = heads[a[0]].params.len();
    if a.iter().chain(&b).any(|k| heads[*k].params.len() != n) || a == b {
        return None;
    }
    let first = &heads[*a.last()?];
    let taken = |v: &String| params.contains_key(v) || lines.iter().any(|l| left_name(l).as_ref() == Some(v));
    let mut letters: Vec<String> = first.params.clone();
    for k in 0..n {
        if taken(&letters[k]) {
            letters[k] = ["x", "s", "p", "q", "k", "m"].iter().map(|c| c.to_string()).find(|c| !letters.contains(c) && !taken(c))?;
        }
    }
    let declared = lines.iter().find_map(|l| crate::views::mappings::declaration(l).filter(|d| d.name == first.name && n == 1 && d.from != "ℝ")).map(|d| d.from);
    let complex = a.iter().chain(&b).any(|k| heads[*k].params.iter().any(|p| p == "z")) && n == 1;
    let place = declared.unwrap_or_else(|| if complex { "ℂ" } else { "ℝ" }.to_string());
    let applied = |v: &[usize]| v.iter().rev().fold(letters.iter().map(|l| written(l)).collect::<Vec<_>>().join(","), |x, k| format!("{}({x})", written(&heads[*k].name)));
    let (l, r) = (applied(&a), applied(&b));
    // ≠ は、等しくない所が 1 つでもあること
    let (quantifier, word) = if sign == "≠" { ("@exists", "等しくない所がある") } else { ("@forall", "どこでも等しい") };
    let text: String = letters.iter().map(|l| format!("{quantifier}({}∈{place}) ", written(l))).collect::<String>() + &format!("{l}{sign}{r}");
    let shown = crate::views::mappings::shown(&place);
    Some((text, format!("関数どうしの式なので、{} ∈ {shown} の値を比べて「{word}」と読みました", letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>().join(", "))))
}

/// 決めた関数の呼び出しだけに使った文字の等式
fn calls(s: &Scan, line: &str, sides: [&String; 2], heads: &[Head], lines: &[String], params: &Params) -> Result<Option<(String, String)>, String> {
    let find = |v: &str| heads.iter().find(|h| h.name == v);
    let mut letters: Vec<(String, Kind)> = Vec::new();
    let mut own: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if let Some(h) = find(v).filter(|_| s.tok(k + 1) == Some(&Tok::LParen)) {
            own.extend(h.params.iter().cloned());
            continue;
        }
        if params.contains_key(v) || lines.iter().any(|l| left_name(l).as_ref() == Some(v)) {
            continue;
        }
        // 文字は、呼び出しの引数の全部（符号だけは付いてよい）
        let Some(open) = s.around(k).first().copied() else { return Ok(None) };
        let Some(h) = open.checked_sub(1).and_then(|j| if let Some(Tok::Var(f)) = s.tok(j) { find(f) } else { None }) else { return Ok(None) };
        let before = if s.tok(k - 1) == Some(&Tok::Minus) { k - 2 } else { k - 1 };
        if !matches!(s.tok(before), Some(Tok::LParen | Tok::Comma)) || !matches!(s.tok(k + 1), Some(Tok::RParen | Tok::Comma)) {
            return Ok(None);
        }
        let slot = (open + 1..k).filter(|j| s.tok(*j) == Some(&Tok::Comma) && s.around(*j).first() == Some(&open)).count();
        if slot >= h.params.len() {
            return Ok(None);
        }
        let kind = h.kind(slot);
        match letters.iter_mut().find(|x| x.0 == *v) {
            None => letters.push((v.clone(), kind)),
            Some(x) => match (x.1, kind) {
                (a, b) if a == b => {}
                (Kind::Vector(a), Kind::Vector(b)) => x.1 = Kind::Vector(a.max(b)),
                _ => return Ok(None),
            },
        }
    }
    if letters.is_empty() {
        return Ok(None);
    }
    let vector = letters.iter().any(|l| l.1 != Kind::Number);
    // 数の文字 1 つの f(t)=g(t) は、解を求める方程式。2 つ以上なら、入れかえの決まり
    if !vector && letters.len() < 2 {
        return Ok(None);
    }
    // 相手の辺にも呼び出しがあるか、ベクトルの式の 0 のときだけ（w(u,v)=3 は、値を決める行かもしれない）
    let called = |t: &String| vector && t.trim() == "0" || Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if find(v).is_some()) && s.tok(k + 1) == Some(&Tok::LParen)));
    if !sides.iter().all(|t| called(t)) {
        return Ok(None);
    }
    let coordinate = |v: &str| crate::equation::coord_index(v).is_some();
    if !vector && letters.iter().any(|l| coordinate(&l.0) || !own.contains(&l.0)) {
        return Ok(None);
    }
    let names = letters.iter().map(|l| crate::expand::screen_name(&l.0)).collect::<Vec<_>>().join(", ");
    let known = letters.iter().filter_map(|l| if let Kind::Vector(n) = l.1 { n } else { None }).max();
    let mut text = String::new();
    let mut places: Vec<String> = Vec::new();
    for (v, kind) in &letters {
        let (place, shown) = match kind {
            Kind::Number => ("ℝ".to_string(), "ℝ".to_string()),
            Kind::Vector(n) => {
                let Some(n) = n.or(known) else {
                    return Err(format!("{names} が何次元のベクトルか、関数の行からは決まりません。行の頭に ∀{}∈ℝ² のように書いてください", crate::expand::screen_name(v)));
                };
                (format!("ℝ^({n})"), format!("ℝ{}", ["", "", "²", "³"].get(n).map_or_else(|| format!("^{n}"), |t| t.to_string())))
            }
        };
        text.push_str(&format!("@forall({}∈{place}) ", written(v)));
        if !places.contains(&shown) {
            places.push(shown);
        }
    }
    Ok(Some((format!("{text}{}", line.trim()), format!("「すべての {names} ∈ {} で」と読みました", places.join("・")))))
}

/// 終わりの無い並び (a_1, a_2, …) を書いた行か（数列の作用素。`views/operators.rs` が、どの数列でもの文として答える）
fn endless(body: &str) -> bool {
    body.contains(['…', '⋯']) || body.contains("...")
}
