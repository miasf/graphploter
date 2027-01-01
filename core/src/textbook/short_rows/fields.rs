//! 2 つ以上の変数の微分の作用素（ベクトル場）$X=x\,\partial_x+y\,\partial_y$ の積・交換子 $[X,Y]=XY-YX$・関数に掛けた値 $X(x^2y)$。
//!
//! 作用素は $\sum a_\alpha\,\partial^\alpha$ の形（[`Oper`]）にそろえて、係数を式のまま比べる。変数が 1 つだけの行は [`super::differential`]。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{answered, Edit, Page, Scan, Told, Tok};
use crate::complex_rows;
use crate::exact::term::{add, mul, neg, Term};
use crate::exact::{commands, diff, vanish};
use crate::parser::Rel;

/// 階数の限り
const ORDER: usize = 12;

/// $\sum a_\alpha\partial^\alpha$（鍵は変数ごとの階数）
type Oper = BTreeMap<Vec<usize>, Term>;

struct Book<'a> {
    page: &'a Page<'a>,
    coords: Vec<String>,
    ops: Vec<(String, Oper)>,
}

fn tidy(t: Term) -> Term {
    let t = commands::expand(&t);
    if vanish::vanishes(&t) { Term::zero() } else { t }
}

fn gathered(parts: BTreeMap<Vec<usize>, Vec<Term>>) -> Oper {
    parts.into_iter().map(|(k, v)| (k, tidy(add(v)))).filter(|x| !x.1.is_zero()).collect_tree()
}

fn plus(a: &Oper, b: &Oper, minus: bool) -> Oper {
    let mut out: BTreeMap<Vec<usize>, Vec<Term>> = BTreeMap::new();
    a.iter().for_each(|(k, c)| out.entry(k.clone()).or_default().push(c.clone()));
    b.iter().for_each(|(k, c)| out.entry(k.clone()).or_default().push(if minus { neg(c.clone()) } else { c.clone() }));
    gathered(out)
}

impl Book<'_> {
    fn times(&self, t: Term) -> Oper {
        let t = tidy(t);
        if t.is_zero() { Oper::new() } else { Oper::from([(vec![0; self.coords.len()], t)]) }
    }

    /// $\partial_j\circ B$
    fn slope(&self, j: usize, b: &Oper) -> Result<Oper, String> {
        let mut out: BTreeMap<Vec<usize>, Vec<Term>> = BTreeMap::new();
        for (k, c) in b {
            let d = diff::diff(c, &self.coords[j]).map_err(complex_rows::why)?;
            out.entry(k.clone()).or_default().push(d);
            let mut up = k.clone();
            up[j] += 1;
            if up.iter().sum::<usize>() > ORDER {
                return Err("作用素の階数が大きすぎます".into());
            }
            out.entry(up).or_default().push(c.clone());
        }
        Ok(gathered(out))
    }

    fn compose(&self, a: &Oper, b: &Oper) -> Result<Oper, String> {
        let mut out = Oper::new();
        for (k, c) in a {
            let mut now = b.clone();
            for (j, times) in k.iter().enumerate() {
                for _ in 0..*times {
                    now = self.slope(j, &now)?;
                }
            }
            let scaled = gathered(now.into_iter().map(|(k, d)| (k, vec![mul(vec![c.clone(), d])])).collect_tree());
            out = plus(&out, &scaled, false);
        }
        Ok(out)
    }

    fn named(&self, s: &Scan, k: usize) -> Option<&(String, Oper)> {
        let Some(Tok::Var(v)) = s.tok(k) else { return None };
        self.ops.iter().find(|o| o.0 == *v)
    }

    /// 相手の無くてもよい微分 `@diff(x)`・`@diff(x,2)`: 変数の番号・階数・終わり
    fn bare(&self, s: &Scan, k: usize) -> Option<(usize, usize, usize)> {
        matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff").then_some(())?;
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        let v = args.first()?.trim();
        let j = self.coords.iter().position(|c| c == v)?;
        let n = args.get(1).map_or(Some(1), |n| n.trim().parse().ok())?;
        (args.len() <= 2 && n <= ORDER).then_some((j, n, end))
    }

    fn operates(&self, s: &Scan, a: usize, b: usize) -> bool {
        (a..b).any(|k| self.named(s, k).is_some() || self.bare(s, k).is_some())
    }

    /// 項の終わりが作用素か（後ろに掛ける関数が無い）
    fn ends(&self, s: &Scan, a: usize, b: usize) -> bool {
        let Some(last) = b.checked_sub(1).filter(|l| *l >= a) else { return false };
        if self.named(s, last).is_some() {
            return true;
        }
        let Some(open) = (a..last).find(|k| s.close(*k) == Some(last)) else { return false };
        if open > a && self.bare(s, open - 1).is_some() {
            return true;
        }
        if open > a && s.tok(open - 1) == Some(&Tok::Caret) {
            return self.ends(s, a, open - 1);
        }
        self.operates(s, open + 1, last) && (s.tok(last) == Some(&Tok::RBracket) || super::differential::summands(s, open + 1, last).is_ok_and(|v| v.iter().any(|t| self.ends(s, t.0, t.1))))
    }

    fn total(&self, s: &Scan, a: usize, b: usize) -> Result<Oper, String> {
        let mut out = Oper::new();
        for (from, to, minus) in super::differential::summands(s, a, b)? {
            out = plus(&out, &self.term(s, from, to)?, minus);
        }
        Ok(out)
    }

    /// 積。関数は「掛ける作用素」にする
    fn term(&self, s: &Scan, a: usize, b: usize) -> Result<Oper, String> {
        let mut out = self.times(Term::one());
        let mut k = a;
        while k < b {
            if matches!(s.tok(k), Some(Tok::Star | Tok::Compose | Tok::Ast)) {
                k += 1;
                continue;
            }
            let (mut f, mut next) = if let Some(o) = self.named(s, k) {
                (o.1.clone(), k + 1)
            } else if let Some((j, n, end)) = self.bare(s, k) {
                let mut key = vec![0; self.coords.len()];
                key[j] = n;
                (Oper::from([(key, Term::one())]), end + 1)
            } else if let Some(end) = matches!(s.tok(k), Some(Tok::LParen | Tok::LBracket)).then(|| s.close(k)).flatten().filter(|e| *e < b && self.operates(s, k + 1, *e)) {
                let f = if s.tok(k) == Some(&Tok::LBracket) {
                    let cut = (k + 1..end).find(|j| s.tok(*j) == Some(&Tok::Comma) && s.around(*j).first() == Some(&k)).ok_or("[X, Y] の形で書いてください")?;
                    let (p, q) = (self.total(s, k + 1, cut)?, self.total(s, cut + 1, end)?);
                    plus(&self.compose(&p, &q)?, &self.compose(&q, &p)?, true)
                } else {
                    // (X f) の括弧の中が関数の値なら、掛ける関数
                    let f = self.total(s, k + 1, end)?;
                    let whole = super::differential::summands(s, k + 1, end)?.iter().any(|t| self.ends(s, t.0, t.1));
                    if whole { f } else { self.times(self.value(&f)) }
                };
                (f, end + 1)
            } else {
                let mut j = k;
                while j < b && self.named(s, j).is_none() && self.bare(s, j).is_none() {
                    if matches!(s.tok(j), Some(Tok::LParen | Tok::LBracket | Tok::LMat)) {
                        let end = s.close(j).ok_or("括弧が閉じていません")?;
                        if self.operates(s, j + 1, end) {
                            if j == k || matches!(s.tok(j - 1), Some(Tok::Func(_) | Tok::Caret | Tok::Op(_) | Tok::Slash)) {
                                return Err("関数の中の作用素は読めません".into());
                            }
                            break;
                        }
                        j = end + 1;
                    } else {
                        j += 1;
                    }
                }
                let text = s.chars(s.start(k), s.end(j - 1));
                (self.times(self.scalar(text.trim().trim_end_matches(['*', '∘']))?), j)
            };
            if next < b && s.tok(next) == Some(&Tok::Caret) {
                let end = s.close(next + 1).filter(|e| *e < b).ok_or("作用素の冪は X^2 のように書いてください")?;
                let n: usize = s.chars(s.end(next + 1), s.start(end)).trim().parse().map_err(|_| "作用素の冪は X^2 のように、0 以上の整数で書いてください")?;
                if n > ORDER {
                    return Err("作用素の階数が大きすぎます".into());
                }
                let one = f;
                f = self.times(Term::one());
                for _ in 0..n {
                    f = self.compose(&f, &one)?;
                }
                next = end + 1;
            }
            out = self.compose(&out, &f)?;
            k = next;
        }
        Ok(out)
    }

    fn opened(&self, text: &str) -> String {
        let Some(s) = Scan::new(text) else { return text.into() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            if s.tok(k + 1) == Some(&Tok::LParen) {
                continue;
            }
            let Some((_, right)) = self.page.function(v).filter(|(args, _)| args.iter().all(|a| self.coords.contains(a))) else { continue };
            out += &s.chars(from, s.start(k));
            out += &format!("({right})");
            from = s.end(k);
        }
        out + &s.chars(from, s.len())
    }

    fn scalar(&self, text: &str) -> Result<Term, String> {
        // 引数を書かない関数の名前 f は、定義の右辺に
        let text = &self.opened(text);
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        // 決まっていない文字を定数と読むと、∂_x f を 0 にしてしまう
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        if let Some(v) = vars.iter().find(|v| !self.coords.contains(v) && !self.page.params.contains_key(*v) && !self.page.taken(v)) {
            return Err(format!("{} が決まっていません", crate::expand::screen_name(v)));
        }
        vanish::expr_with(&e, self.page.params, &self.coords).map(|t| t.0)
    }

    /// 定数 1 に掛けた値（関数の付いた項は、関数の値になる）
    fn value(&self, o: &Oper) -> Term {
        o.get(&vec![0; self.coords.len()]).cloned().unwrap_or_else(Term::zero)
    }

    /// 画面の文（`tex` なら LaTeX）
    fn shown(&self, o: &Oper, tex: bool) -> String {
        if o.is_empty() {
            return "0".into();
        }
        let mut list: Vec<(&Vec<usize>, &Term)> = o.iter().collect();
        list.sort_by_key(|x| std::cmp::Reverse((x.0.iter().sum::<usize>(), x.0.clone())));
        let mut out = String::new();
        for (key, c) in list {
            let marks: Vec<String> = key.iter().zip(&self.coords).filter(|x| *x.0 > 0).map(|(n, v)| {
                let v = crate::expand::screen_name(v);
                match (tex, n) {
                    (true, 1) => format!(r"\partial_{{{v}}}"),
                    (true, n) => format!(r"\partial_{{{v}}}^{{{n}}}"),
                    (false, 1) => format!("∂_{v}"),
                    (false, n) => format!("∂_{v}^{n}"),
                }
            }).collect();
            let coef = if tex { complex_rows::latex(c) } else { super::words(c) };
            let sum = matches!(c, Term::Add(_));
            let (sign, coef) = match coef.strip_prefix(['-', '−']).filter(|_| !sum) { Some(r) => (true, r.trim().to_string()), None => (false, coef) };
            let coef = if marks.is_empty() { coef } else if coef == "1" { String::new() } else if sum { format!("({coef}) ") } else { format!("{coef} ") };
            out += match (out.is_empty(), sign) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " };
            out += &format!("{coef}{}", marks.join(if tex { "" } else { " " }));
        }
        if tex { out.replace('−', "-") } else { out }
    }
}

/// 作用素を決める行 `X=…` の、名前と右辺
fn definition(line: &str) -> Option<(String, &str)> {
    let (l, r) = line.split_once('=')?;
    if r.contains(['=', '<', '>', '∣', '⇔', '⦃', '∧']) || l.contains('(') {
        return None;
    }
    let name = crate::views::set_of_sets::name_of(l)?;
    (!matches!(name.as_str(), "x" | "y" | "z" | "t")).then_some((name, r.trim()))
}

/// 相手の無い微分のある文の、微分の変数
fn coordinates(line: &str) -> Vec<String> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "diff")).filter_map(|k| Some(s.arguments(k + 1, s.close(k + 1)?).first()?.trim().to_string())).collect()
}

/// 微分の後ろに掛ける相手の無い所があるか
fn loose(line: &str) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1).is_some_and(|e| matches!(s.tok(e + 1), None | Some(Tok::Eof | Tok::Plus | Tok::Minus | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Rel(_)))))
}

/// 作用素を決めるかもしれない行の名前と右辺・微分の変数。変数が 2 つ以上なければ None（字句だけで決まる）
fn variables<'a>(page: &'a Page, rows: &[String]) -> Option<(Vec<(String, &'a str)>, Vec<String>)> {
    let heads: Vec<(String, &str)> = page.lines.iter().filter_map(|l| definition(l)).filter(|h| loose(h.1) || !h.1.contains("@diff(")).collect();
    let mut coords: Vec<String> = heads.iter().map(|h| h.1).chain(rows.iter().map(String::as_str).filter(|r| loose(r))).flat_map(coordinates).collect();
    coords.sort();
    coords.dedup();
    if coords.len() < 2 || coords.iter().any(|c| c.chars().count() > 1 && !matches!(c.as_str(), "theta" | "phi" | "rho")) {
        return None;
    }
    Some((heads, coords))
}

fn book<'a>(page: &'a Page<'a>, rows: &[String]) -> Option<Book<'a>> {
    let (heads, coords) = variables(page, rows)?;
    let mut b = Book { page, coords, ops: Vec::new() };
    loop {
        let before = b.ops.len();
        for (n, r) in &heads {
            if b.ops.iter().any(|o| o.0 == *n) {
                continue;
            }
            let Some(s) = Scan::new(r) else { continue };
            let end = s.len_tokens();
            let whole = b.operates(&s, 0, end) && super::differential::summands(&s, 0, end).is_ok_and(|v| v.iter().any(|t| b.ends(&s, t.0, t.1)));
            if let Some(o) = whole.then(|| b.total(&s, 0, end).ok()).flatten() {
                b.ops.push((n.clone(), o));
            }
        }
        if b.ops.len() == before {
            return Some(b);
        }
    }
}

/// 1 階の項だけ（ベクトル場）か。それだけの行は、矢印の図の道に任せる
fn arrows(o: &Oper) -> bool {
    !o.is_empty() && o.keys().all(|k| k.iter().sum::<usize>() == 1)
}

fn row(b: &Book, line: &str) -> Result<Option<String>, String> {
    // 共変微分 ∇_φ ∂_φ・極限などの演算のある行は、ほかの道
    if line.contains(['⦃', '∣', '⇒', '⇔', '∈', '<', '>', '∧', '∨']) || line.matches('@').count() != line.matches("@diff(").count() {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let n = s.len_tokens();
    let mut cuts = Vec::new();
    let mut k = 0;
    while k < n {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => k = s.close(k).ok_or("括弧が閉じていません")?,
            Some(Tok::Rel(Rel::Eq)) => cuts.push(k),
            Some(Tok::Comma | Tok::Rel(_)) => return Ok(None),
            _ => {}
        }
        k += 1;
    }
    // 𝓛_X f の添字の X は、掛ける作用素でない
    if (2..n).any(|k| b.named(&s, k).is_some() && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k - 2) == Some(&Tok::Sub)) {
        return Ok(None);
    }
    let used: Vec<&String> = b.ops.iter().filter(|o| (0..n).any(|k| b.named(&s, k).is_some_and(|x| x.0 == o.0))).map(|o| &o.0).collect();
    // 名前の作用素も、相手の無い微分も無い行・1 つの変数だけの行は、ほかの道
    if used.is_empty() && !loose(line) || used.is_empty() && { let mut c = coordinates(line); c.sort(); c.dedup(); c.len() < 2 } {
        return Ok(None);
    }
    // 作用素を決める行そのもの
    if let Some((name, right)) = definition(line).filter(|d| b.ops.iter().any(|o| o.0 == d.0) && b.page.lines.iter().find(|l| definition(l).is_some_and(|x| x.0 == d.0)).is_some_and(|l| l == line)) {
        let _ = right;
        let o = &b.ops.iter().find(|o| o.0 == name).expect("作用素").1;
        if arrows(o) {
            return Ok(None);
        }
        let shown = crate::expand::screen_name(&name);
        return Ok(Some(answered(format!("微分の作用素 {shown} = {}。{shown}(f) は関数", b.shown(o, false)), "", Some(&name))));
    }
    let mut spans = Vec::new();
    let mut from = 0;
    for c in cuts.into_iter().chain([n]) {
        if c == from {
            return Ok(None);
        }
        spans.push((from, c));
        from = c + 1;
    }
    let mut whole = false;
    for (a, c) in &spans {
        whole |= super::differential::summands(&s, *a, *c)?.iter().any(|t| b.ends(&s, t.0, t.1));
    }
    // y = X(…) のような、図の行・関数の定義の行
    let left = s.chars(s.start(spans[0].0), s.end(spans[0].1 - 1));
    if spans.len() == 2 && !b.operates(&s, spans[0].0, spans[0].1) && (matches!(left.trim(), "y" | "z") || left.contains('(')) {
        return Ok(None);
    }
    let sides = spans.iter().map(|(a, c)| b.total(&s, *a, *c)).collect::<Result<Vec<_>, _>>()?;
    let names = |o: &Oper| if whole { b.shown(o, false) } else { super::words(&b.value(o)) };
    let sides: Vec<Oper> = if whole { sides } else { sides.iter().map(|o| b.times(b.value(o))).collect() };
    if let [one] = sides.as_slice() {
        if whole && arrows(one) {
            return Ok(None);
        }
        // 関数になった行は、その式のグラフ
        let line = if whole { answered(format!("微分の作用素 {}", names(one)), b.shown(one, true), None) } else { complex_rows::text(&b.value(one)) };
        return Ok(Some(line));
    }
    // 微分の記号をそのまま並べた側は、そろえた形だけを書く
    let what = |k: usize| {
        let (a, c) = spans[k];
        if (a..c).any(|j| b.bare(&s, j).is_some()) { names(&sides[k]) } else { format!("{} = {}", super::differential::side(&s, spans[k]), names(&sides[k])) }
    };
    // 文字のままでは等しくなくても、スライダーの今の値で等しければ、今は成り立つ
    let mut now = false;
    for k in 1..sides.len() {
        let gap = plus(&sides[k - 1], &sides[k], true);
        if !gap.is_empty() && gap.values().all(|c| vanish::at_sliders(c, b.page.params).is_some_and(|c| tidy(c).is_zero())) {
            now = true;
        } else if !gap.is_empty() {
            return Ok(Some(answered(format!("成り立たない（偽）。{}、{}", what(k - 1), what(k)), "", None)));
        }
    }
    let tail = if whole { "作用素として等しい（どの関数に掛けても同じ）。" } else { "" };
    if now {
        return Ok(Some(answered(format!("成り立つ（真）。{tail}スライダーの今の値で等しい: {}", spans.iter().enumerate().map(|(k, _)| names(&sides[k])).collect::<Vec<_>>().join(" = ")), "", None)));
    }
    Ok(Some(answered(format!("成り立つ（真）。{tail}両辺とも {}", names(&sides[0])), "", None)))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    if !page.lines.iter().any(|l| l.contains("@diff(")) {
        return Ok(edit);
    }
    let rows: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    // 微分の変数が 2 つ以上なければ、作用素の行は無い（一覧の定義を読み直す前に見分ける）
    if variables(page, &rows).is_none() {
        crate::derivatives::forget_told();
        return Ok(edit);
    }
    page.with("0", |_| {
        let Some(b) = book(page, &rows) else { return Ok(()) };
        for (r, line) in rows.iter().enumerate() {
            // 決めていない関数・定数の文字のある行（(∂_t+c∂_x)(∂_t−c∂_x)u = …）は、ほかの道
            if let Ok(Some(t)) = row(&b, line) {
                let mut told = Told::default();
                let s = Scan::new(line);
                // 行に直に書いたスライダーも（値で真偽が変わりうる。作用素の行の中のものは、使った名前からたどる）
                told.uses(s.iter().flat_map(|s| s.names()).filter(|n| page.params.contains_key(n)));
                told.uses(b.ops.iter().filter(|o| s.as_ref().is_some_and(|s| (0..s.len_tokens()).any(|k| b.named(s, k).is_some_and(|x| x.0 == o.0)))).map(|o| o.0.clone()));
                edit.rows.push((r, t, told));
            }
        }
        Ok(())
    })?;
    Ok(edit)
}
