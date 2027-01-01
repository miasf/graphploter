//! 平行体の大きさの書き方を、今までの道が読める文に。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\lvert u\wedge v\rvert$・$\lVert u\wedge v\wedge w\rVert$ | `sqrt(@blade(u,v,u,v))` |
//! | $\langle u\wedge v,a\wedge b\rangle$・$(u\wedge v)\cdot(a\wedge b)$ | `@blade(u,v,a,b)` |
//! | $\lvert\xi\rvert$（$\xi=2e_1\wedge e_3-\dots$ のような元） | 係数の 2 乗の和の $\sqrt{\ }$ |
//! | $\sqrt{\sum_S(\det A_S)^2}$（根号などの中の、番号の組を動かす和） | 書き並べた和 |
//! | $\operatorname{area}(\{p+su+tv\mid0\le s\le1,0\le t\le1\})$ | `(1)*(1)*sqrt(@blade(…))` |
//! | 積分や大きさの中の $\sigma_s$・$\partial_s\sigma$ | `(@diff(s) sigma(s,t))` |
//! | $E=\sigma_s\cdot\sigma_s$ と $\sqrt{EG-F^2}$ | `E(s,t)=…` と `E(s,t)` |
//! | $\sigma_s\wedge\sigma_t$・$\partial_s\sigma(1,2)\wedge\partial_t\sigma(1,2)$ | 成分ごとに微分した組どうしの ∧ |
//!
//! 命題の ∧・束・集合の $\lvert A\wedge B\rvert$ は触らない: 両側が、成分のあるベクトルと分かる名前（行で決めた組・∀ で $\mathbb R^n$ を動く文字・
//! 組を返す関数とその偏微分）を含むときだけ。平面と空間の数の $u\wedge v$ は、今までの道（[`crate::forms`]）が値にするので、そのまま

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::blade::NAME;
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

/// 定義の入れ子をたどる深さ
const DEEP: usize = 16;

/// 名前の定義: 引数の文字と右辺
struct Def {
    args: Vec<String>,
    body: String,
}

struct Book<'a> {
    lines: &'a [String],
    params: &'a Params,
    defs: BTreeMap<String, Def>,
    /// 定義の文に替えて、行の文から消えた名前（$\lvert W\rvert$ の W。その定義が変わったら、行を計算し直すため）
    gone: RefCell<Vec<String>>,
}

fn definition(line: &str) -> Option<(String, Def)> {
    let s = Scan::new(line)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let equals = |k: usize| s.tok(k) == Some(&Tok::Rel(Rel::Eq));
    let (args, at) = if s.tok(1) == Some(&Tok::LParen) {
        let end = s.close(1)?;
        let args = s.arguments(1, end).iter().map(|a| letter(a)).collect::<Option<Vec<_>>>()?;
        (args, end + 1)
    } else {
        (Vec::new(), 1)
    };
    if !equals(at) || (at + 1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_))) && s.around(k).is_empty()) {
        return None;
    }
    Some((name.clone(), Def { args, body: s.from(at + 1) }))
}

/// 1 つの文字だけの文なら、その名前
fn letter(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    match (s.tok(0), s.len_tokens()) {
        (Some(Tok::Var(v)), 1) => Some(v.clone()),
        _ => None,
    }
}

/// 字句 k の文字（番号の i は、字句では虚数単位）
fn index(s: &Scan, k: usize) -> Option<&str> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v),
        Tok::Const(Constant::I) => Some("i"),
        _ => None,
    }
}

/// 全部を囲む括弧を外した範囲
fn unwrapped(s: &Scan, mut a: usize, mut b: usize) -> (usize, usize) {
    while b > a + 2 && s.tok(a) == Some(&Tok::LParen) && s.close(a) == Some(b - 1) && s.arguments(a, b - 1).len() == 1 {
        (a, b) = (a + 1, b - 1);
    }
    (a, b)
}

/// 字句 a..b の、いちばん外側にある字句の番号
fn outer(s: &Scan, a: usize, b: usize, hit: impl Fn(&Tok) -> bool) -> Vec<usize> {
    let mut out = Vec::new();
    let mut k = a;
    while k < b {
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => k = s.close(k).unwrap_or(b),
            Some(t) if hit(t) => out.push(k),
            _ => {}
        }
        k += 1;
    }
    out
}

fn text(s: &Scan, (a, b): (usize, usize)) -> String {
    if a < b { s.chars(s.start(a), s.end(b - 1)).trim().to_string() } else { String::new() }
}

/// ∧ で分けた因子。和・関係・ほかの論理の記号が外側にあれば None
fn factors(s: &Scan, a: usize, b: usize) -> Option<Vec<(usize, usize)>> {
    let (a, b) = unwrapped(s, a, b);
    let cuts = outer(s, a, b, |t| *t == Tok::Sym('∧'));
    let other = outer(s, a, b, |t| matches!(t, Tok::Rel(_) | Tok::Plus | Tok::Comma | Tok::Sym('∨' | '¬' | '⇒' | '⇔' | '∈' | '≠' | '∣' | '∪' | '∩')));
    // 頭でない − は差
    let minus = outer(s, a, b, |t| *t == Tok::Minus).into_iter().any(|k| k > a && !cuts.contains(&(k - 1)));
    if cuts.is_empty() || !other.is_empty() || minus {
        return None;
    }
    let (mut out, mut from) = (Vec::new(), a);
    for c in cuts.into_iter().chain([b]) {
        if c <= from {
            return None;
        }
        out.push((from, c));
        from = c + 1;
    }
    Some(out)
}

/// `∀(u∈ℝ^(4))` の、範囲の文の次元
fn range_size(range: &str) -> Option<usize> {
    let r = range.trim();
    if let Some(n) = r.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')) {
        return n.trim().parse().ok();
    }
    let parts: Vec<&str> = r.split('×').map(str::trim).collect();
    parts.iter().all(|p| matches!(*p, "ℝ" | "[-∞,∞]")).then_some(parts.len())
}

impl<'a> Book<'a> {
    fn new(lines: &'a [String], params: &'a Params) -> Book<'a> {
        let mut defs = BTreeMap::new();
        for (n, d) in lines.iter().filter_map(|l| definition(l)) {
            defs.entry(n).or_insert(d);
        }
        Book { lines, params, defs, gone: RefCell::default() }
    }

    /// 文 `s` の中で、名前 v がベクトルなら成分の数（大きさの分からないベクトルは Some(0)）
    fn size(&self, s: &Scan, v: &str, depth: usize) -> Option<usize> {
        if depth > DEEP {
            return None;
        }
        // 文の中で束縛した文字
        for k in 0..s.len_tokens() {
            if s.tok(k) == Some(&Tok::LParen) && matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists" | "unique")) {
                if let (Some(Tok::Var(n)), Some(Tok::Sym('∈')), Some(end)) = (s.tok(k + 1), s.tok(k + 2), s.close(k)) {
                    if n == v {
                        return range_size(&text(s, (k + 3, end))).filter(|n| *n > 1);
                    }
                }
            }
        }
        let d = self.defs.get(v)?;
        let body = Scan::new(&d.body)?;
        self.range_vector(&body, 0, body.len_tokens(), depth + 1)
    }

    /// 字句 a..b の式がベクトルなら、成分の数（分からなければ 0）。スカラー・行列・読めない式は None
    fn range_vector(&self, s: &Scan, a: usize, b: usize, depth: usize) -> Option<usize> {
        if a >= b || depth > DEEP {
            return None;
        }
        let (a, b) = unwrapped(s, a, b);
        // 和なら、初めの項
        let first = outer(s, a, b, |t| matches!(t, Tok::Plus | Tok::Minus)).into_iter().find(|k| *k > a).unwrap_or(b);
        let mut k = if matches!(s.tok(a), Some(Tok::Minus | Tok::Plus)) { a + 1 } else { a };
        let mut found: Vec<usize> = Vec::new();
        while k < first {
            match s.tok(k)? {
                Tok::LParen => {
                    let end = s.close(k)?;
                    let args = s.arguments(k, end);
                    if args.len() > 1 {
                        found.push(args.len());
                    } else {
                        found.extend(self.range_vector(s, k + 1, end, depth + 1));
                    }
                    k = end + 1;
                }
                Tok::LMat => {
                    let end = s.close(k)?;
                    let inner = text(s, (k + 1, end));
                    // 縦に並べた 1 列だけがベクトル
                    if inner.contains(';') && !inner.contains(',') {
                        found.push(inner.matches(';').count() + 1);
                    }
                    k = end + 1;
                }
                Tok::Op(o) if o == "diff" => {
                    let end = s.close(k + 1)?;
                    // 微分の掛かる名前・括弧
                    if let Some(n) = self.differentiated(s, end + 1, first, depth) {
                        found.push(n.0);
                        k = n.1;
                    } else {
                        return None;
                    }
                }
                Tok::Op(o) if matches!(o.as_str(), "at" | "argat") => {
                    let end = s.close(k + 1)?;
                    let args = s.arguments(k + 1, end);
                    let inner = Scan::new(args.first()?)?;
                    found.extend(self.range_vector(&inner, 0, inner.len_tokens(), depth + 1));
                    k = end + 1;
                }
                // 値が数の命令・関数
                Tok::Op(_) | Tok::Func(_) => {
                    k += 1;
                    if s.tok(k) == Some(&Tok::LParen) || s.tok(k) == Some(&Tok::LMat) {
                        k = s.close(k)? + 1;
                    } else {
                        return None;
                    }
                }
                Tok::Var(v) => {
                    let mut next = k + 1;
                    let mut index = false;
                    if s.tok(next) == Some(&Tok::Sub) {
                        let end = s.close(next + 1)?;
                        let inside = text(s, (next + 2, end));
                        // 番号なら成分。引数の文字なら偏微分
                        index = !self.partial(v, &inside);
                        next = end + 1;
                    }
                    let known = self.defs.get(v);
                    let called = s.tok(next) == Some(&Tok::LParen) && known.is_some_and(|d| !d.args.is_empty());
                    if called {
                        next = s.close(next)? + 1;
                    }
                    if !index {
                        // 引数の無い関数の名前（微分でない）は、値でない。大きさの中の σ は読まない
                        found.extend(self.size(s, v, depth + 1));
                    }
                    k = next;
                }
                Tok::Sym(_) | Tok::Rel(_) => return None,
                _ => k += 1,
            }
        }
        match found.as_slice() {
            // 内積 u·v は数、u·v w は w の倍
            v if v.len() % 2 == 1 => v.iter().copied().max(),
            _ => None,
        }
    }

    /// 微分の掛かる所（字句 a から）: ベクトルを返す関数の名前（引数つきでも）なら、成分の数と終わりの字句
    fn differentiated(&self, s: &Scan, a: usize, end: usize, depth: usize) -> Option<(usize, usize)> {
        match s.tok(a)? {
            Tok::Op(o) if o == "diff" => self.differentiated(s, s.close(a + 1)? + 1, end, depth + 1),
            Tok::Var(v) => {
                let n = self.defs.get(v).filter(|d| !d.args.is_empty()).and_then(|_| self.size(s, v, depth + 1))?;
                let next = if s.tok(a + 1) == Some(&Tok::LParen) { s.close(a + 1)? + 1 } else { a + 1 };
                Some((n, next.min(end)))
            }
            Tok::LParen => {
                let close = s.close(a)?;
                Some((self.range_vector(s, a, close + 1, depth + 1)?, close + 1))
            }
            _ => None,
        }
    }

    /// 添字 `inside` が、関数 v の引数の文字（偏微分 $\sigma_s$・$\sigma_{st}$）か
    fn partial(&self, v: &str, inside: &str) -> bool {
        self.partials(v, inside).is_some()
    }

    fn partials(&self, v: &str, inside: &str) -> Option<Vec<String>> {
        let d = self.defs.get(v).filter(|d| !d.args.is_empty())?;
        let i = Scan::new(inside)?;
        let mut out = Vec::new();
        for k in 0..i.len_tokens() {
            match i.tok(k)? {
                Tok::Var(n) if d.args.contains(n) => out.push(n.clone()),
                Tok::Comma | Tok::Star => {}
                _ => return None,
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// 1 つの名前になっている偏微分 `{g_theta}`（$g_\theta$。同じ名前の行が無いとき）を、`g_(theta)` に
    fn separated(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k).filter(|t| matches!(t, Tok::Var(v) if !self.defs.contains_key(v) && !self.params.contains_key(v))) else { continue };
            let Some((f, a)) = v.split_once('_').filter(|(f, a)| self.defs.get(*f).is_some_and(|d| d.args.iter().any(|x| x == a))) else { continue };
            if self.size(&s, f, 0).is_none() {
                continue;
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("{}_({})", crate::views::written(f), crate::views::written(a)));
            from = s.end(k);
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    }

    /// 組を返す関数の偏微分 `σ_(s)`・`@diff(s) σ`・`@diff(s) σ(s,t)`（引数がもとの文字のまま）を、括弧で囲んだ `(@diff(s) σ(s,t))` に。
    /// 使った引数の文字も返す
    fn spelled(&self, line: &str) -> Option<(String, Vec<String>)> {
        let s = Scan::new(line)?;
        let head = definition(line).map(|(n, _)| n);
        let (mut out, mut from, mut letters) = (String::new(), 0, Vec::new());
        let mut k = 0;
        while k < s.len_tokens() {
            let mut end = None;
            let mut vars: Vec<String> = Vec::new();
            let mut j = k;
            while matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
                let close = s.close(j + 1)?;
                vars.push(text(&s, (j + 2, close)));
                j = close + 1;
            }
            if let Some(Tok::Var(v)) = s.tok(j) {
                let vector = self.defs.get(v).filter(|d| !d.args.is_empty() && head.as_ref() != Some(v)).filter(|_| self.size(&s, v, 0).is_some());
                if let Some(d) = vector {
                    let own = format!("({})", d.args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(","));
                    let mut next = j + 1;
                    if s.tok(next) == Some(&Tok::Sub) {
                        let close = s.close(next + 1)?;
                        if let Some(more) = self.partials(v, &text(&s, (next + 2, close))) {
                            // f_{st} は、先に s で
                            vars.extend(more.into_iter().rev());
                            next = close + 1;
                        } else {
                            vars.clear();
                        }
                    }
                    let given = s.tok(next) == Some(&Tok::LParen);
                    let bare = |t: &str| t.split_whitespace().collect::<String>();
                    let same = given && s.close(next).is_some_and(|c| bare(&text(&s, (next, c + 1))) == bare(&own));
                    // 引き戻し ∂_t F^*ω・番号の付いた成分 ∂_i V^j・引数でない文字の微分は、別の読み方
                    let own_letters = vars.iter().all(|x| d.args.contains(x) || letter(x).is_some_and(|x| d.args.contains(&x)));
                    if !vars.is_empty() && own_letters && (!given && s.tok(next) != Some(&Tok::Caret) || same) {
                        let close = if given { s.close(next)? + 1 } else { next };
                        // もう括弧で囲んだ形なら、そのまま（何度読んでも同じ文）
                        let done = same && s.tok(j + 1) != Some(&Tok::Sub) && k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.close(k - 1) == Some(close);
                        let marks: String = vars.iter().map(|v| format!("@diff({v}) ")).collect();
                        end = Some((close, if done { s.chars(s.start(k), s.end(close - 1)) } else { format!("({marks}{}{own})", crate::views::written(v)) }));
                        d.args.iter().filter(|a| !letters.contains(*a)).cloned().collect::<Vec<_>>().into_iter().for_each(|a| letters.push(a));
                    }
                }
            }
            match end {
                Some((next, t)) => {
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&t);
                    from = if next < s.len_tokens() { s.start(next) } else { s.len() };
                    k = next;
                }
                None => k = j.max(k + 1),
            }
        }
        (!letters.is_empty()).then(|| (out + &s.chars(from, s.len()), letters))
    }

    /// 行 1 つの、大きさ・内積・面積の書き直し（無ければ None）
    fn sized(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        let (mut out, mut from) = (String::new(), 0);
        let mut k = 0;
        while k < s.len_tokens() {
            if let Some((next, t)) = self.at(&s, k) {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&t);
                from = if next < s.len_tokens() { s.start(next) } else { s.len() };
                k = next;
            } else {
                k += 1;
            }
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    }

    /// 字句 k から始まる書き方なら、次の字句の番号と、直した文
    fn at(&self, s: &Scan, k: usize) -> Option<(usize, String)> {
        let open = k + 1;
        match s.tok(k)? {
            Tok::Func(Func::Abs) if s.tok(open) == Some(&Tok::LParen) => {
                let end = s.close(open)?;
                Some((end + 1, self.length(s, open + 1, end)?))
            }
            Tok::Op(o) if o == "norm" && s.tok(open) == Some(&Tok::LParen) => {
                let end = s.close(open)?;
                Some((end + 1, self.length(s, open + 1, end)?))
            }
            Tok::Op(o) if o == "dot" && s.tok(open) == Some(&Tok::LParen) => {
                let end = s.close(open)?;
                let comma = outer(s, open + 1, end, |t| *t == Tok::Comma);
                let [c] = comma.as_slice() else { return None };
                Some((end + 1, self.product(s, (open + 1, *c), (c + 1, end))?))
            }
            // (u∧v)·(a∧b)
            Tok::LParen => {
                let end = s.close(k)?;
                if s.tok(end + 1) != Some(&Tok::Star) || s.tok(end + 2) != Some(&Tok::LParen) || !text(s, (k, end)).contains('∧') {
                    return None;
                }
                let last = s.close(end + 2)?;
                Some((last + 1, self.product(s, (k + 1, end), (end + 3, last))?))
            }
            Tok::Var(v) if measured(v).is_some() && !self.defs.contains_key(v) && s.tok(open) == Some(&Tok::LParen) => {
                let end = s.close(open)?;
                Some((end + 1, self.region(&text(s, (open + 1, end)), measured(v)?)?))
            }
            // 括弧を省いた area{su+tv ∣ …}
            Tok::Var(v) if measured(v).is_some() && !self.defs.contains_key(v) && s.tok(open) == Some(&Tok::Sym('⦃')) => {
                let end = s.close(open)?;
                Some((end + 1, self.region(&text(s, (open, end + 1)), measured(v)?)?))
            }
            // 動くベクトルの番号つきの成分 u_i・範囲を省いた Σ_{i<j}
            Tok::Op(o) if o == "sumset" && s.tok(open) == Some(&Tok::LParen) && self.listed(s, k).is_some() => self.listed(s, k),
            // 根号などの中の、番号の組を動かす和
            Tok::Op(o) if o == "sumset" && s.tok(open) == Some(&Tok::LParen) && s.around(k).into_iter().any(|p| matches!(p.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Func(_)))) => self.subsets(s, k),
            _ => None,
        }
    }

    /// 行列の名前の、行と列の数（行で決めたもの・$\forall A\in M_{4,2}(\mathbb R)$）
    fn matrix(&self, s: &Scan, name: &str) -> Option<(usize, usize)> {
        for k in 0..s.len_tokens().saturating_sub(2) {
            if matches!(s.tok(k), Some(Tok::Var(n)) if n == name) && s.tok(k + 1) == Some(&Tok::Sym('∈')) {
                let end = (k + 2..s.len_tokens()).find(|j| s.tok(*j) == Some(&Tok::RParen) && s.around(*j).len() == s.around(k).len())?;
                let range: String = text(s, (k + 2, end)).split_whitespace().collect();
                let sizes = range.strip_prefix("M_(").and_then(|r| r.split_once(')')).map(|r| r.0.to_string()).or_else(|| Some(range.strip_prefix("ℝ^(")?.strip_suffix(')').filter(|r| r.contains('×'))?.replace('×', ",")))?;
                let (r, c) = sizes.split_once(',').unwrap_or((&sizes, &sizes));
                return Some((r.parse().ok()?, c.parse().ok()?));
            }
        }
        let d = self.defs.get(name).filter(|d| d.args.is_empty())?;
        let b = Scan::new(&d.body)?;
        let end = b.len_tokens().checked_sub(1)?;
        if b.tok(0) != Some(&Tok::LMat) || b.close(0) != Some(end) {
            return None;
        }
        let rows = outer(&b, 1, end, |t| *t == Tok::Semi).len() + 1;
        let commas = outer(&b, 1, end, |t| *t == Tok::Comma).len();
        Some((rows, commas / rows + 1))
    }

    /// 和の中身（字句 `from` から、項の終わりまで）の終わり
    fn body_end(s: &Scan, from: usize) -> Option<usize> {
        let mut end = from;
        while end < s.len_tokens() {
            match s.tok(end)? {
                Tok::Plus | Tok::Minus | Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym(_) => break,
                Tok::LParen | Tok::LBracket | Tok::LMat => end = s.close(end)? + 1,
                _ => end += 1,
            }
        }
        Some(end)
    }

    /// $\sum_{1\le i<j\le n}(u_iv_j-u_jv_i)^2$ の番号が、∀ で動くベクトルか、（範囲を省いた $\sum_{i<j}$ の）決めたベクトルの成分だけに付くとき、書き並べた和に。
    /// 根号の中で、∀ の行列の成分 $A_{i1}$ に付くときも
    fn listed(&self, s: &Scan, k: usize) -> Option<(usize, String)> {
        let close = s.close(k + 1)?;
        let cut = outer(s, k + 2, close, |t| *t == Tok::Semi).first().copied()?;
        let cond: String = text(s, (cut + 1, close)).split_whitespace().collect();
        let (low, n) = match cond.strip_prefix("1<=") {
            Some(c) => c.split_once("<=").map(|(l, n)| (l.to_string(), n.parse::<usize>().ok()))?,
            None => (cond, None),
        };
        // 数で書いていない上の端は、今までの道
        let written = text(s, (cut + 1, close)).contains("<=");
        if written && n.is_none() {
            return None;
        }
        let letters: Vec<&str> = low.split('<').collect();
        /// 番号の文字 `i` か、後ろに数の付いた `i1`（$A_{i1}$）なら、何番目の文字かと、その数
        fn numbered<'w>(letters: &[&str], w: &'w str) -> Option<(usize, &'w str)> {
            letters.iter().enumerate().find_map(|(k, l)| w.strip_prefix(*l).filter(|d| d.chars().all(|c| c.is_ascii_digit())).map(|d| (k, d)))
        }
        let plain = |l: &&str| !l.is_empty() && l.chars().all(char::is_alphabetic);
        if letters.len() < 2 || !letters.iter().all(plain) || (0..letters.len()).any(|i| letters[..i].contains(&letters[i])) {
            return None;
        }
        let end = Self::body_end(s, close + 1)?;
        // 番号の文字が、どれも成分の番号の中にあるか
        let (mut sizes, mut moving, mut matrices) = (Vec::new(), false, false);
        // 字句の番号と、後ろにコンマを足すか（行列の成分の番号 `A_(i1)`・`A_(ij)`）
        let mut taken: Vec<(usize, bool)> = Vec::new();
        for j in close + 1..end {
            let Some(Tok::Var(v)) = s.tok(j) else { continue };
            if s.tok(j + 1) != Some(&Tok::Sub) {
                continue;
            }
            let last = s.close(j + 2)?;
            let used: Vec<usize> = (j + 3..last).filter(|i| index(s, *i).is_some_and(|w| numbered(&letters, w).is_some())).collect();
            if used.is_empty() {
                continue;
            }
            let matrix = self.matrix(s, v).is_some();
            if let Some(n) = self.size(s, v, 0).filter(|_| !matrix && last == j + 4) {
                sizes.push(n);
                moving |= !self.defs.contains_key(v);
            } else if matrix && !self.defs.contains_key(v) && s.around(k).into_iter().any(|p| matches!(p.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Func(_)))) {
                matrices = true;
            } else {
                return None;
            }
            taken.extend(used.into_iter().map(|i| (i, matrix && i + 1 < last && s.tok(i + 1) != Some(&Tok::Comma))));
        }
        let free = (close + 1..end).any(|j| index(s, j).is_some_and(|w| letters.contains(&w)) && !taken.iter().any(|t| t.0 == j));
        if taken.is_empty() || free || !(moving || matrices || n.is_none()) {
            return None;
        }
        let n = match n {
            Some(n) => n,
            None => sizes.first().copied().filter(|n| *n > 1 && sizes.iter().all(|m| m == n))?,
        };
        let last = s.end(end - 1);
        let terms: Vec<String> = super::blade::chosen(n, letters.len())
            .iter()
            .map(|key| {
                let (mut out, mut from) = (String::new(), s.end(close));
                for (j, comma) in &taken {
                    let Some((at, digits)) = index(s, *j).and_then(|w| numbered(&letters, w)) else { continue };
                    out.push_str(&s.chars(from, s.start(*j)));
                    out.push_str(&(key[at] + 1).to_string());
                    out.push_str(&if !digits.is_empty() { format!(",{digits}") } else if *comma { ",".into() } else { String::new() });
                    from = s.end(*j);
                }
                format!("({})", (out + &s.chars(from, last)).trim())
            })
            .collect();
        (!terms.is_empty()).then(|| (end, format!("({})", terms.join("+"))))
    }

    /// 番号の組を動かす和 $\sum_S(\det A_S)^2$・$\sum_{S\subset\{1,2,3,4\},|S|=2}$・$\sum_{1\le i<j\le4}(\det A_{ij})^2$ を、書き並べた和に
    fn subsets(&self, s: &Scan, k: usize) -> Option<(usize, String)> {
        let close = s.close(k + 1)?;
        let set = index(s, k + 2)?;
        let cut = outer(s, k + 2, close, |t| *t == Tok::Semi).first().copied()?;
        let cond: String = text(s, (cut + 1, close)).split_whitespace().collect();
        let end = Self::body_end(s, close + 1)?;
        // 中身の A_S: 字句の範囲と、行列の名前・形
        let mut uses: Vec<(usize, usize, String, (usize, usize))> = Vec::new();
        let mut letters: Vec<String> = vec![set.to_string()];
        let mut top = None;
        if let Some(rest) = cond.strip_prefix("1<=") {
            // 1<=i<j<=n
            let (low, n) = rest.split_once("<=")?;
            letters = low.split('<').map(str::to_string).collect();
            top = Some(n.parse::<usize>().ok()?);
            if letters.first().map(String::as_str) != Some(set) || letters.len() < 2 {
                return None;
            }
        }
        for j in close + 1..end {
            let Some(Tok::Var(v)) = s.tok(j) else { continue };
            if top.is_none() {
                if let Some(name) = v.strip_suffix(&format!("_{set}")) {
                    uses.push((j, j + 1, name.into(), self.matrix(s, name)?));
                }
            } else if s.tok(j + 1) == Some(&Tok::Sub) && matches!(j.checked_sub(1).and_then(|i| s.tok(i)), Some(Tok::Op(o)) if o == "det") {
                let last = s.close(j + 2)?;
                let inside: Vec<&str> = (j + 3..last).filter_map(|i| index(s, i)).collect();
                if inside == letters {
                    uses.push((j, last + 1, v.clone(), self.matrix(s, v)?));
                }
            }
        }
        let (rows, cols) = uses.first()?.3;
        if uses.iter().any(|u| u.3.0.max(u.3.1) != rows.max(cols) || (u.3.0 == u.3.1) != (rows == cols)) {
            return None;
        }
        let (n, size) = if top.is_some() {
            (top?, letters.len())
        } else if cond == "⊤" {
            (rows.max(cols), rows.min(cols))
        } else {
            let (list, size) = cond.split_once(&format!(",abs({set})="))?;
            let items: Vec<usize> = list.strip_prefix(&format!("{set}⊂⦃")).or_else(|| list.strip_prefix(&format!("{set}⊆⦃")))?.strip_suffix('⦄')?.split(',').map(|i| i.parse().ok()).collect::<Option<_>>()?;
            if !items.iter().copied().eq(1..=items.len()) {
                return None;
            }
            (items.len(), size.parse().ok()?)
        };
        // 正方行列なら、行も列も S。そうでなければ、長いほう
        if n > rows.max(cols) || rows != cols && size != rows.min(cols) {
            return None;
        }
        let taken = |name: &str, (r, c): (usize, usize), key: &[usize]| {
            let (p, q): (Vec<usize>, Vec<usize>) = if r == c { (key.to_vec(), key.to_vec()) } else if r > c { (key.to_vec(), (0..c).collect()) } else { ((0..r).collect(), key.to_vec()) };
            let name = crate::views::written(name);
            format!("⟦{}⟧", p.iter().map(|i| q.iter().map(|j| format!("{name}_({},{})", i + 1, j + 1)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"))
        };
        let last = s.end(end - 1);
        let terms: Vec<String> = super::blade::chosen(n, size)
            .iter()
            .map(|key| {
                let (mut out, mut from) = (String::new(), s.end(close));
                for (a, b, name, shape) in &uses {
                    out.push_str(&s.chars(from, s.start(*a)));
                    out.push_str(&taken(name, *shape, key));
                    from = s.end(b - 1);
                }
                format!("({})", (out + &s.chars(from, last)).trim())
            })
            .collect();
        (!terms.is_empty()).then(|| (end, format!("({})", terms.join("+"))))
    }

    /// 名前だけの文は、その定義の文（$W=u\wedge v$ の W）
    fn named(&self, own: &str) -> String {
        let mut t = own.trim().to_string();
        for _ in 0..DEEP {
            let Some((n, d)) = letter(&t).and_then(|n| self.defs.get(&n).map(|d| (n, d))).filter(|x| x.1.args.is_empty()) else { break };
            self.gone.borrow_mut().push(n);
            t = d.body.trim().to_string();
        }
        t
    }

    fn opened(&self, s: &Scan, a: usize, b: usize) -> Option<Scan> {
        Scan::new(&self.named(&text(s, unwrapped(s, a, b))))
    }

    /// 平行体の因子の文（どれも、成分のあるベクトルのとき）
    fn blade(&self, s: &Scan) -> Option<Vec<String>> {
        let parts = factors(s, 0, s.len_tokens())?;
        parts.iter().map(|p| self.range_vector(s, p.0, p.1, 0).map(|_| format!("({})", text(s, *p)))).collect()
    }

    /// 字句 a..b の大きさ
    fn length(&self, s: &Scan, a: usize, b: usize) -> Option<String> {
        let inner = self.opened(s, a, b)?;
        let whole = inner.from(0);
        // 束縛した文字は、中の文だけでは見えないので、行の文から探す
        if let Some(v) = self.bound(s, &inner) {
            let v = v.join(",");
            return Some(format!("sqrt(@{NAME}({v},{v}))"));
        }
        if !whole.contains('∧') && !whole.contains("{Lambda}") && !whole.contains("@bigcap") {
            return None;
        }
        crate::exterior::paired(&whole, &whole, self.lines, self.params).map(|t| format!("sqrt({t})"))
    }

    /// [`Book::blade`] と同じ。行 `line` で束縛した文字も使う
    fn bound(&self, line: &Scan, inner: &Scan) -> Option<Vec<String>> {
        if let Some(v) = self.blade(inner) {
            return Some(v);
        }
        // ∀ の頭を前に付けて読む
        let head: String = (0..line.len_tokens())
            .filter(|k| matches!(line.tok(*k), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists" | "unique")))
            .filter_map(|k| Some(format!("{} ", line.chars(line.start(k), line.end(line.close(k + 1)?)))))
            .collect();
        if head.is_empty() {
            return None;
        }
        let both = Scan::new(&format!("{head}{}", inner.from(0)))?;
        let from = both.len_tokens() - inner.len_tokens();
        let parts = factors(&both, from, both.len_tokens())?;
        parts.iter().map(|p| self.range_vector(&both, p.0, p.1, 0).map(|_| format!("({})", text(&both, *p)))).collect()
    }

    /// 2 つの平行体の内積
    fn product(&self, s: &Scan, a: (usize, usize), b: (usize, usize)) -> Option<String> {
        let (p, q) = (self.opened(s, a.0, a.1)?, self.opened(s, b.0, b.1)?);
        if let (Some(p), Some(q)) = (self.bound(s, &p), self.bound(s, &q)) {
            // 次数が違えば、直交する
            return Some(if p.len() == q.len() { format!("@{NAME}({},{})", p.join(","), q.join(",")) } else { "0".into() });
        }
        let (p, q) = (p.from(0), q.from(0));
        if !p.contains('∧') || !q.contains('∧') {
            return None;
        }
        crate::exterior::paired(&p, &q, self.lines, self.params).map(|t| format!("({t})"))
    }

    /// $\{p+su+tv\mid a\le s\le b,\ c\le t\le d\}$ の面積（`k` = 2）・体積（3）。平面の集合は、今までの道
    fn region(&self, set: &str, k: usize) -> Option<String> {
        let s = Scan::new(&self.named(set))?;
        let (a, b) = unwrapped(&s, 0, s.len_tokens());
        if s.tok(a) != Some(&Tok::Sym('⦃')) || s.close(a) != Some(b - 1) {
            return None;
        }
        let bar = outer(&s, a + 1, b - 1, |t| *t == Tok::Sym('∣'));
        let [bar] = bar.as_slice() else { return None };
        let point = (a + 1, *bar);
        // 平面の点の集合は、今までの道が面積を計算する
        if self.range_vector(&s, point.0, point.1, 0).filter(|n| *n > 2)? < k {
            return None;
        }
        let ranges = ranges(&s, bar + 1, b - 1)?;
        if ranges.len() != k {
            return None;
        }
        let names: Vec<&str> = ranges.iter().map(|r| r.0.as_str()).collect();
        if !affine(&s, point, &names) {
            return None;
        }
        // 1 次式なので、文字を 1 つだけ 1 にした点と、すべて 0 の点の差が、張るベクトル
        let at = |one: Option<usize>| -> String {
            let (mut out, mut from) = (String::new(), s.start(point.0));
            for j in point.0..point.1 {
                if let Some(Tok::Var(v)) = s.tok(j) {
                    if let Some(i) = names.iter().position(|n| n == v) {
                        out.push_str(&s.chars(from, s.start(j)));
                        out.push_str(if one == Some(i) { "(1)" } else { "(0)" });
                        from = s.end(j);
                    }
                }
            }
            out + s.chars(from, s.end(point.1 - 1)).trim_end()
        };
        let base = at(None);
        let v: Vec<String> = (0..k).map(|i| format!("(({})-({base}))", at(Some(i)))).collect();
        let v = v.join(",");
        let scale: String = ranges.iter().filter(|r| r.1.trim() != "0" || r.2.trim() != "1").map(|(_, lo, hi)| format!("(({hi})-({lo}))*")).collect();
        Some(format!("({scale}sqrt(@{NAME}({v},{v})))"))
    }
}

/// 大きさの関数の名前の、次元
fn measured(name: &str) -> Option<usize> {
    match name {
        "area" => Some(2),
        "volume" | "vol" | "Vol" => Some(3),
        _ => name.strip_prefix("Vol_").or_else(|| name.strip_prefix("vol_"))?.parse().ok().filter(|k| *k > 1),
    }
}

/// 文字ごとの範囲 `0<=s<=1,0<=t<=1`・`s∈[0,1],t∈[0,1]`・`s,t∈[0,1]`（∧ でつないでも）。ほかの条件があれば None
fn ranges(s: &Scan, a: usize, b: usize) -> Option<Vec<(String, String, String)>> {
    let (a, b) = unwrapped(s, a, b);
    let mut out = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    let mut from = a;
    for c in outer(s, a, b, |t| matches!(t, Tok::Comma | Tok::Sym('∧'))).into_iter().chain([b]) {
        let (x, y) = unwrapped(s, from, c);
        from = c + 1;
        if let (Some(Tok::Var(v)), true) = (s.tok(x), y == x + 1) {
            waiting.push(v.clone());
            continue;
        }
        if s.tok(x + 1) == Some(&Tok::Sym('∈')) {
            let Some(Tok::Var(v)) = s.tok(x) else { return None };
            let (p, q) = unwrapped(s, x + 2, y);
            if !matches!(s.tok(p), Some(Tok::LBracket | Tok::LParen)) || s.close(p) != Some(q - 1) {
                return None;
            }
            let ends = s.arguments(p, q - 1);
            let [lo, hi] = ends.as_slice() else { return None };
            out.extend(waiting.drain(..).chain([v.clone()]).map(|v| (v, lo.clone(), hi.clone())));
            continue;
        }
        let rels = outer(s, x, y, |t| matches!(t, Tok::Rel(Rel::Le | Rel::Lt)));
        let [p, q] = rels.as_slice() else { return None };
        let Some(Tok::Var(v)) = s.tok(p + 1).filter(|_| *q == p + 2) else { return None };
        if !waiting.is_empty() {
            return None;
        }
        out.push((v.clone(), text(s, (x, *p)), text(s, (q + 1, y))));
    }
    // 端が、ほかの範囲の文字を使えば（三角形など）、平行体でない
    let used = |t: &str| Scan::new(t).is_none_or(|t| t.names().iter().any(|n| out.iter().any(|r| r.0 == *n)));
    let fixed = waiting.is_empty() && out.iter().all(|r| !used(&r.1) && !used(&r.2) && !r.1.contains('∞') && !r.2.contains('∞'));
    let once = (0..out.len()).all(|i| (0..i).all(|j| out[i].0 != out[j].0));
    (fixed && once).then_some(out)
}

/// 点の式が、文字 `names` のどれについても 1 次式と、字の並びから分かるか（項ごとに、文字は 1 つまで・べきや関数や分母の中でない）
fn affine(s: &Scan, (a, b): (usize, usize), names: &[&str]) -> bool {
    let (a, b) = unwrapped(s, a, b);
    let mine = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if names.contains(&v.as_str()));
    let mut from = a;
    let ends = outer(s, a, b, |t| matches!(t, Tok::Plus | Tok::Minus));
    for c in ends.into_iter().chain([b]) {
        let hits: Vec<usize> = (from..c).filter(|k| mine(*k)).collect();
        let deep = |k: usize| s.around(k).into_iter().any(|o| o >= a) || (from..k).any(|j| matches!(s.tok(j), Some(Tok::Slash | Tok::Op(_)))) || matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Func(_) | Tok::Caret)) || matches!(s.tok(k + 1), Some(Tok::Caret | Tok::Sub | Tok::Bang));
        // 組 (s, 2t, s+t) の成分は、1 つずつ
        let tuple = s.tok(from) == Some(&Tok::LParen) && s.close(from) == Some(c.wrapping_sub(1));
        if tuple && !hits.is_empty() {
            let close = c - 1;
            let mut x = from + 1;
            for y in outer(s, from + 1, close, |t| *t == Tok::Comma).into_iter().chain([close]) {
                if !affine(s, (x, y), names) {
                    return false;
                }
                x = y + 1;
            }
        } else if hits.len() > 1 || hits.iter().any(|k| deep(*k)) {
            return false;
        }
        from = c + 1;
    }
    true
}

/// $E=\sigma_s\cdot\sigma_s$ のように、組を返す関数の偏微分を使い、引数の文字が決まっていない行の、名前と引数
fn coefficient(line: &str, book: &Book) -> Option<(String, Vec<String>)> {
    let (name, d) = definition(line).filter(|(_, d)| d.args.is_empty())?;
    let (_, letters) = book.spelled(&d.body)?;
    let s = Scan::new(&d.body)?;
    let free = |v: &String| !book.params.contains_key(v) && !book.defs.contains_key(v);
    // ベクトルの名前（N=σ_s×σ_t・p=σ_s(…)）は、値として使う所が別なので変えない
    let scalar = book.range_vector(&s, 0, s.len_tokens(), 0).is_none();
    (letters.iter().all(free) && scalar && !book.params.contains_key(&name) && !d.body.contains('∧') || d.body.contains("abs(") && letters.iter().all(free) && scalar).then_some((name, letters))
}

/// 行 `line` の中の、名前 `names` を、引数つきの呼び出しに
fn called(line: &str, names: &BTreeMap<String, Vec<String>>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(args) = names.get(v).filter(|_| s.tok(k + 1) != Some(&Tok::LParen) || s.arguments(k + 1, s.close(k + 1).unwrap_or(k + 1)).len() == 1) else { continue };
        out.push_str(&s.chars(from, s.end(k)));
        out.push_str(&format!("({})", args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",")));
        from = s.end(k);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

impl Book<'_> {
    /// 行に残った ∧（大きさの外）の因子の偏微分を、成分ごとに微分した組に
    fn wedged(&self, line: &str) -> Option<String> {
        if !line.contains('∧') {
            return None;
        }
        let s = Scan::new(line)?;
        let (mut out, mut from, mut k) = (String::new(), 0, 0);
        while k < s.len_tokens() {
            if let Some((next, t)) = self.derived(&s, k) {
                // 隣が ∧ の因子だけ
                let near = |j: Option<usize>| j.and_then(|j| s.tok(j)) == Some(&Tok::Sym('∧'));
                if near(k.checked_sub(1)) || near(Some(next)) {
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&t);
                    from = if next < s.len_tokens() { s.start(next) } else { s.len() };
                }
                k = next;
            } else {
                k += 1;
            }
        }
        (from > 0).then(|| out + &s.chars(from, s.len()))
    }

    /// 字句 k から始まる `(@diff(s) σ(s,t))`・`@diff(s) σ(1,2)`・`σ_(s)(1,2)` を、組に
    fn derived(&self, s: &Scan, k: usize) -> Option<(usize, String)> {
        if s.tok(k) == Some(&Tok::LParen) {
            let end = s.close(k)?;
            let (next, t) = self.derived(s, k + 1)?;
            return (next == end).then_some((end + 1, t));
        }
        // 点での値 `@at(@diff(s) σ(s,t),s,1,t,2)`・`@argat(@diff(s) σ,1,2)`
        if let Some(Tok::Op(o)) = s.tok(k).filter(|t| matches!(t, Tok::Op(o) if o == "at" || o == "argat")) {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let (inner, rest) = args.split_first()?;
            let i = Scan::new(inner)?;
            let (next, t) = self.derived(&i, 0)?;
            if next != i.len_tokens() {
                return None;
            }
            let place = if o == "at" {
                rest.join(",")
            } else {
                let d = self.defs.get((0..i.len_tokens()).find_map(|k| if let Some(Tok::Var(v)) = i.tok(k).filter(|_| i.around(k).is_empty()) { Some(v) } else { None })?)?;
                (d.args.len() == rest.len()).then(|| d.args.iter().zip(rest).map(|(a, r)| format!("{},{r}", crate::views::written(a))).collect::<Vec<_>>().join(","))?
            };
            let t = Scan::new(&t)?;
            let items: Vec<String> = t.arguments(0, t.close(0)?).iter().map(|i| format!("@at({i},{place})")).collect();
            return Some((end + 1, format!("({})", items.join(","))));
        }
        let (mut vars, mut j) = (Vec::new(), k);
        while matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
            let close = s.close(j + 1)?;
            vars.push(text(s, (j + 2, close)));
            j = close + 1;
        }
        let Some(Tok::Var(v)) = s.tok(j) else { return None };
        let d = self.defs.get(v).filter(|d| !d.args.is_empty())?;
        let mut next = j + 1;
        if s.tok(next) == Some(&Tok::Sub) {
            let close = s.close(next + 1)?;
            vars.extend(self.partials(v, &text(s, (next + 2, close)))?.into_iter().rev());
            next = close + 1;
        }
        if vars.is_empty() {
            return None;
        }
        let body = Scan::new(&d.body)?;
        let (a, b) = (0, body.len_tokens());
        if body.tok(a) != Some(&Tok::LParen) || body.close(a) != Some(b - 1) {
            return None;
        }
        let parts = body.arguments(a, b - 1);
        if parts.len() < 2 {
            return None;
        }
        let mut place = String::new();
        if s.tok(next) == Some(&Tok::LParen) {
            let close = s.close(next)?;
            let given = s.arguments(next, close);
            if given.len() != d.args.len() {
                return None;
            }
            next = close + 1;
            for (a, g) in d.args.iter().zip(&given).filter(|(a, g)| letter(g).as_ref() != Some(*a)) {
                place.push_str(&format!(",{},{g}", crate::views::written(a)));
            }
        }
        let marks: String = vars.iter().map(|v| format!("@diff({v}) ")).collect();
        let items: Vec<String> = parts.iter().map(|p| if place.is_empty() { format!("{marks}({p})") } else { format!("@at({marks}({p}){place})") }).collect();
        Some((next, format!("({})", items.join(","))))
    }
}

/// 式の一覧の行 `src` と、これから読む行 `rows` を書き直す。返すのは書き直した `src`（変わらなければ None。`rows` だけ変わったときも `src` を返す）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let every = |hit: &dyn Fn(&str) -> bool| src.lines().chain(rows.iter().map(String::as_str)).any(hit);
    let wedge = every(&|l| l.contains('∧') || l.contains("{Lambda}"));
    // 組を返す関数と、その偏微分
    let surface = every(&|l| l.contains(")=(") || l.contains(")= (")) && every(&|l| l.contains("@diff(") || l.contains('_'));
    let regions = |l: &str| ["{area}", "{volume}", "{vol}", "{Vol"].iter().any(|w| l.contains(w)) || l.contains("@sumset(") && (l.contains("@det") || l.contains("_("));
    let sized = every(&regions);
    if !(wedge || surface || sized) {
        return None;
    }
    let before: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).collect();
    let mut lines = before.clone();
    if surface {
        let book = Book::new(&before, params);
        for l in lines.iter_mut() {
            if let Some(t) = book.separated(l) {
                *l = t;
            }
        }
        let split = lines.clone();
        let book = Book::new(&split, params);
        // E・F・G の行
        let named: BTreeMap<String, Vec<String>> = split.iter().filter_map(|l| coefficient(l, &book)).collect_tree();
        // 偏微分だけの行 σ_s は、今までの道が答える
        let alone = |l: &str| Scan::new(l).is_some_and(|s| !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Star | Tok::Plus | Tok::Minus | Tok::Caret | Tok::Sym('∧') | Tok::Rel(_) | Tok::Func(_)) | Some(Tok::Op(_)) if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff"))));
        // 升ごとの和 Σ f(S)‖S_u×S_v‖ΔuΔv の S・S_u は、代表点での値（リーマン和の道が読む）
        for l in lines.iter_mut().filter(|l| !alone(l) && !l.contains("@lap")) {
            if let Some(t) = called(l, &named) {
                *l = t;
            }
            if let Some((t, _)) = book.spelled(l) {
                *l = t;
            }
        }
    }
    if wedge || sized {
        let now = lines.clone();
        let book = Book::new(&now, params);
        let all: Vec<&str> = now.iter().map(String::as_str).collect();
        let first = src.lines().count();
        let mut gone = Vec::new();
        for (k, l) in lines.iter_mut().enumerate() {
            if l.contains('∧') || regions(l) || l.contains("abs(") || l.contains("@norm(") || l.contains("@dot(") {
                // 平面・空間の数のベクトルの u∧v は、今までの道が値にする
                if l.contains('∧') && book.wedged(l).is_none() && crate::forms::numeric_wedge(l, &all, params) {
                    continue;
                }
                book.gone.take();
                if let Some(t) = book.sized(l) {
                    *l = t;
                    // これから読む行だけ
                    if k >= first {
                        gone.extend(book.gone.take());
                    }
                }
                if let Some(t) = book.wedged(l) {
                    *l = t;
                }
            }
        }
        if !gone.is_empty() {
            crate::generic::also(Vec::new(), gone);
        }
    }
    if lines == before {
        return None;
    }
    let count = src.lines().count();
    rows.iter_mut().zip(&lines[count..]).for_each(|(r, l)| if r.trim() != l { *r = l.clone() });
    Some(lines[..count].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(lines: &[&str]) -> String {
        let (last, defs) = lines.split_last().unwrap();
        let mut rows = [last.to_string()];
        open(&defs.join("\n"), &mut rows, &Params::new());
        rows[0].clone()
    }

    const U: &str = "u=(1,2,0,1)";
    const V: &str = "v=(0,1,1,-1)";
    const SIGMA: &str = "sigma(s,t)=(cos(s),sin(s),cos(t),sin(t))";

    #[test]
    fn sizes_of_wedges() {
        assert_eq!(opened(&[U, V, "abs(u∧v)=3"]), "sqrt(@blade((u),(v),(u),(v)))=3");
        assert_eq!(opened(&[U, V, "W=u∧v", "abs(W)"]), "sqrt(@blade((u),(v),(u),(v)))");
        assert_eq!(opened(&[U, V, "@dot(u∧v,v∧u)"]), "@blade((u),(v),(v),(u))");
        assert_eq!(opened(&["@forall(a∈ℝ^(4)) @forall(b∈ℝ^(4)) abs(a∧b)<=abs(a)abs(b)"]), "@forall(a∈ℝ^(4)) @forall(b∈ℝ^(4)) sqrt(@blade((a),(b),(a),(b)))<=abs(a)abs(b)");
    }

    #[test]
    fn sums_over_components() {
        assert_eq!(opened(&["@forall(p∈ℝ^(3)) @forall(q∈ℝ^(3)) @sumset(i; 1<=i<j<=3) (p_(i)q_(j)-p_(j)q_(i))^(2)>=0"]), "@forall(p∈ℝ^(3)) @forall(q∈ℝ^(3)) (((p_(1)q_(2)-p_(2)q_(1))^(2))+((p_(1)q_(3)-p_(3)q_(1))^(2))+((p_(2)q_(3)-p_(3)q_(2))^(2)))>=0");
        // 範囲を省いた Σ_{i<j} は、ベクトルの次元まで
        assert_eq!(opened(&["u=(1,2,3)", "@sumset(i; i<j) u_(i)u_(j)"]), "((u_(1)u_(2))+(u_(1)u_(3))+(u_(2)u_(3)))");
        // 決めたベクトルの、範囲を書いた和は、今までの道
        assert_eq!(opened(&["u=(1,2,3)", "@sumset(i; 1<=i<j<=3) u_(i)u_(j)"]), "@sumset(i; 1<=i<j<=3) u_(i)u_(j)");
        assert_eq!(opened(&["@forall(A∈M_(3,2)(ℝ)) sqrt(@sumset(i; 1<=i<j<=3) A_(i1)A_(j2))>=0"]), "@forall(A∈M_(3,2)(ℝ)) sqrt(((A_(1,1)A_(2,2))+(A_(1,1)A_(3,2))+(A_(2,1)A_(3,2))))>=0");
    }

    /// ベクトルでないものの ∧ には触らない
    #[test]
    fn propositions_are_left_alone() {
        for l in ["abs(p∧q)", "x>0∧y>0", "abs(x)<1∧abs(y)<1"] {
            assert_eq!(opened(&[U, V, l]), l);
        }
        // 空間の u∧v は、今までの道
        assert_eq!(opened(&["u=(1,2,0)", "v=(0,1,1)", "abs(u∧v)"]), "abs(u∧v)");
    }

    #[test]
    fn partial_derivatives_of_surfaces() {
        assert_eq!(opened(&[SIGMA, "abs({sigma}_(s)∧{sigma}_(t))"]), "sqrt(@blade(((@diff(s) sigma(s,t))),((@diff(t) sigma(s,t))),((@diff(s) sigma(s,t))),((@diff(t) sigma(s,t)))))");
        assert_eq!(opened(&[SIGMA, "E={sigma}_(s)*{sigma}_(s)", "sqrt(E)"]), "sqrt(E(s,t))");
        assert_eq!(opened(&[SIGMA, "{sigma}_(s)(1,2)∧{sigma}_(t)(1,2)"]), "(@at(@diff(s) (cos(s)),s,1,t,2),@at(@diff(s) (sin(s)),s,1,t,2),@at(@diff(s) (cos(t)),s,1,t,2),@at(@diff(s) (sin(t)),s,1,t,2))∧(@at(@diff(t) (cos(s)),s,1,t,2),@at(@diff(t) (sin(s)),s,1,t,2),@at(@diff(t) (cos(t)),s,1,t,2),@at(@diff(t) (sin(t)),s,1,t,2))");
    }

    #[test]
    fn other_uses_of_partial_derivatives() {
        // 微分形式の引き戻しの流れ・テンソルの成分・リーマン和は、そのまま
        let flow = "F(x,y)=(x cos t-y sin t,x sin t+y cos t)";
        for lines in [
            [flow, "@at(@diff(t) F^(∗) {omega},t,0) =x dx-y dy"],
            [flow, "@diff(x) F^(∗) {omega}=0"],
            ["V(r,p)=(r,p)", "@bdiff(i) V^(j)= @diff(i) V^(j)+{Gamma}_(ik)^(j)V^(k)"],
            ["S(u,v)=(sin u cos v,sin u sin v,cos u)", "@sum(i,1,2) @sum(j,1,3) f(S) @norm(S_(u)×S_(v)) @lap u_(i) @lap v_(j)"],
        ] {
            assert_eq!(opened(&lines), lines[1]);
        }
    }

    #[test]
    fn areas_of_parallelograms() {
        let sum = "(sqrt(@blade((((1)u+(0)v)-((0)u+(0)v)),(((0)u+(1)v)-((0)u+(0)v)),(((1)u+(0)v)-((0)u+(0)v)),(((0)u+(1)v)-((0)u+(0)v)))))";
        assert_eq!(opened(&[U, V, "{area}(⦃su+tv∣0<=s<=1,0<=t<=1⦄)"]), sum);
        assert_eq!(opened(&[U, V, "{area}(⦃su+tv∣s,t∈[0,1]⦄)"]), sum);
        // 1 次式でない・三角形・平面の集合は、そのまま
        for l in ["{area}(⦃s^(2)u+tv∣0<=s<=1,0<=t<=1⦄)", "{area}(⦃su+tv∣0<=s<=1,0<=t<=s⦄)", "{area}(⦃(x,y)∣x^2+y^2<=1⦄)"] {
            assert_eq!(opened(&[U, V, l]), l);
        }
    }
}
