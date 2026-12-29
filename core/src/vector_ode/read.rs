//! 一覧の行の見分けと、方程式の成分の式。
//!
//! 1. [`plain`] で微分の書き方を `@diff(t,k)` にそろえ、カンマで分けた部分ごとに、導関数のある名前を集める（[`derived`]）
//! 2. 未知のベクトルらしい名前ごとに、成分の数を条件・右辺の大きさから決め、両辺の差を成分ごとの式にする（[`Opener`]）
//! 3. 差が最高階の導関数について 1 次で解ければ、方程式。解けなければ主張（$\mathbf r\cdot\mathbf r'=0$・$\frac d{dt}(\mathbf r\times\mathbf r')=\mathbf 0$）
//! 4. 同じ時刻の $\mathbf r(t_0)$・$\mathbf r'(t_0)$ の行を、足りる数だけ条件にする。残りの行は、解についての主張

use std::cell::RefCell;

use super::{slot, sym, within, TIME};
use crate::complex_rows::{neat, term_of};
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::matrix::{inverse, mul_m, EMat};
use crate::exact::term::{neg, sub, Term};
use crate::exact::{commands, diff, solve};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::views::set_of_sets::split;

/// 文・集合の記号のある行は、方程式でも条件でもない
const LOGIC: &str = "⇔⇒∧∨¬∈⦃∣≠≈∼";

/// 最高階の導関数の成分 `k` の文字（方程式を読む間だけ）
fn top(k: usize) -> String {
    format!("vodep{k}")
}

/// 途中で決まった式の代わりの文字
fn held(k: usize) -> String {
    format!("vodeh{k}")
}

/// 未知のベクトル 1 つ
#[derive(Clone, Debug)]
pub(crate) struct Unknown {
    pub name: String,
    pub order: usize,
    /// 状態の並びの、初めの番号（成分 i の j 階の導関数は `at + i*order + j`）
    pub at: usize,
}

/// 方程式の全体: $u^{(k)}=F(t,u,u',\dots)$
#[derive(Clone, Debug)]
pub(crate) struct System {
    pub unknowns: Vec<Unknown>,
    /// 成分の数
    pub size: usize,
    /// 書いてあった時間の文字
    pub var: String,
    /// 未知のベクトルごと・成分ごとの、最高階の導関数の式（文字は [`slot`] と [`TIME`]）
    pub tops: Vec<Term>,
}

impl System {
    /// 状態の成分の数
    pub(crate) fn len(&self) -> usize {
        self.unknowns.iter().map(|u| u.order * self.size).sum()
    }

    /// 未知のベクトル `u` の成分 `i` の、`j` 階の導関数の番号
    pub(crate) fn slot(&self, u: usize, i: usize, j: usize) -> usize {
        self.unknowns[u].at + i * self.unknowns[u].order + j
    }

    /// 状態の成分ごとの、時間の微分の式
    pub(crate) fn rates(&self) -> Vec<Term> {
        let mut out = vec![Term::zero(); self.len()];
        for (u, unknown) in self.unknowns.iter().enumerate() {
            for i in 0..self.size {
                for j in 0..unknown.order {
                    let k = u * self.size + i;
                    // 方程式を読む間は、最高階の導関数はまだ文字
                    out[self.slot(u, i, j)] = if j + 1 < unknown.order { sym(&slot(self.slot(u, i, j + 1))) } else { self.tops.get(k).cloned().unwrap_or_else(|| sym(&top(k))) };
                }
            }
        }
        out
    }

    /// 解に沿った時間の微分
    pub(crate) fn total(&self, t: &Term) -> Result<Term, String> {
        if self.tops.is_empty() && (0..self.unknowns.len() * self.size).any(|k| solve::contains(t, &format!("{{{}}}", top(k)))) {
            return Err("階数が合いません".into());
        }
        let part = |name: &str| diff::diff(t, &format!("{{{name}}}")).map_err(crate::complex_rows::why);
        let mut sum = vec![part(TIME)?];
        for (k, r) in self.rates().iter().enumerate() {
            let name = slot(k);
            if solve::contains(t, &format!("{{{name}}}")) {
                sum.push(crate::exact::term::mul(vec![part(&name)?, r.clone()]));
            }
        }
        Ok(crate::exact::term::add(sum))
    }

    /// 式に、時間か状態の文字が残っているか
    pub(crate) fn moves(&self, t: &Term) -> bool {
        solve::contains(t, &format!("{{{TIME}}}")) || self.still(t)
    }

    /// 式に、状態の文字が残っているか
    pub(crate) fn still(&self, t: &Term) -> bool {
        (0..self.len()).any(|k| solve::contains(t, &format!("{{{}}}", slot(k))))
    }
}

/// 条件 $u^{(j)}(a)=v$
#[derive(Clone, Debug)]
pub(crate) struct Condition {
    pub unknown: usize,
    pub order: usize,
    pub at: Term,
    pub value: Vec<Term>,
}

/// 解の量に付けた名前 $E(t)=\frac12|\mathbf r'(t)|^2$・$\mathbf L=\mathbf r\times\mathbf r'$
#[derive(Clone, Debug)]
pub(crate) struct Quantity {
    pub name: String,
    pub letter: Option<String>,
    pub body: String,
}

/// 1 つの方程式（連立なら、その全体）と、それを使う行
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub key: String,
    pub owner: usize,
    pub members: Vec<usize>,
    /// 別の行に書いた条件の行
    pub given: Vec<usize>,
    pub system: System,
    pub conditions: Vec<Condition>,
    /// 計算する時間 $0\le t\le10$（方程式の行に書いたもの）
    pub range: Option<(String, String)>,
    /// 使ったスライダーと定義の名前
    pub names: Vec<String>,
    /// 計算に使う定義の行（方程式・条件・解を使う行を除く）
    pub lines: Vec<String>,
    pub quantities: Vec<Quantity>,
    /// 今までの道（座標の連立の流れの図）が読める行なら、条件を足して座標で書いた文と、読み方の注
    pub plain: Option<(String, Option<String>)>,
    /// 成分の数を、式の形だけから仮に決めたか
    pub guessed: bool,
}

impl Group {
    pub(crate) fn unknowns(&self) -> &[Unknown] {
        &self.system.unknowns
    }

    /// 行が、解か、解の量を使っているか
    pub(crate) fn uses(&self, line: &str) -> bool {
        let taken = |n: &String| !self.names.contains(n) && !self.lines.iter().any(|l| crate::generic::left_name(l).as_ref() == Some(n));
        let parts = self.unknowns().iter().flat_map(|u| (0..self.system.size).flat_map(|i| Opener::components(&u.name, i))).filter(taken);
        let names: Vec<String> = self.unknowns().iter().map(|u| u.name.clone()).chain(self.quantities.iter().map(|q| q.name.clone())).chain(parts).collect();
        Scan::new(line).is_some_and(|s| names.iter().any(|n| s.uses(n).next().is_some()))
    }

    /// 全部の名前
    pub(crate) fn written(&self) -> Vec<String> {
        self.unknowns().iter().map(|u| u.name.clone()).collect()
    }
}

/// 一覧から読んだもの
#[derive(Default)]
pub(crate) struct Found {
    pub groups: Vec<Group>,
    /// 読めない方程式の行: 番号・理由・決まっていない名前
    pub errors: Vec<(usize, String, Vec<String>)>,
    /// 読めない方程式の、条件の行
    pub idle: Vec<usize>,
    /// 読めない方程式の、未知のベクトルの名前（誤りの順）
    pub waiting: Vec<Vec<String>>,
}

/// 微分のある等式かもしれない行か（字の並びだけを見る）
pub(super) fn hinted(line: &str) -> bool {
    line.contains('=') && (line.contains(['\'', '′']) || line.contains("@diff(") || line.contains("((d"))
}

/// 括弧の組の終わり（バイトの位置。`text[from]` が開き括弧）
fn matching(text: &str, from: usize) -> Option<usize> {
    crate::views::set_of_sets::matching(&text[from..]).map(|k| from + k)
}

/// ベクトル（かその導関数・値）に等しい $\langle1,2t\rangle$ は、内積でなく成分の並び: `{vec_r}'(t)=@dot(1,2t)` → `…=(1,2t)`
fn angled(line: &str) -> String {
    if !line.contains("@dot(") {
        return line.into();
    }
    let part = |p: &str| -> Option<String> {
        let (left, right) = p.split_once('=')?;
        let head = left.trim();
        let vector = head.starts_with("{vec_") || head.starts_with("((d") || head.starts_with("@diff(") || head.starts_with(char::is_alphabetic) && head.contains('\'');
        let inner = right.trim().strip_prefix("@dot").filter(|r| crate::views::set_of_sets::matching(r) == Some(r.len() - 1))?;
        (vector && !inner.contains("vec_") && !left.contains(['*', '×'])).then(|| format!("{left}={inner}"))
    };
    match crate::views::split_args(line) {
        Some(v) => v.iter().map(|a| part(&a.text).unwrap_or_else(|| a.text.clone())).collect::<Vec<_>>().join(", "),
        None => line.into(),
    }
}

/// 決めていない単位ベクトル $\mathbf i,\mathbf j,\mathbf k$ を決める行（$\mathbf k$ か 3 成分の組があれば 3 次元）
pub(super) fn units(lines: &[String], params: &Params) -> Vec<String> {
    let used = |v: &str| lines.iter().any(|l| l.contains(v));
    let names = ["{vec_i}", "{vec_j}", "{vec_k}"];
    let given = |v: &str| lines.iter().any(|l| crate::generic::left_name(l).is_some_and(|n| format!("{{{n}}}") == v)) || params.contains_key(v.trim_matches(['{', '}']));
    if !(used(names[0]) || used(names[1])) || names.iter().any(|v| given(v)) {
        return Vec::new();
    }
    let solid = used(names[2]) || lines.iter().any(|l| l.contains("{vec_") && lengths(l).contains(&3));
    let n = if solid { 3 } else { 2 };
    (0..n).map(|k| format!("{}=({})", names[k], (0..n).map(|j| if j == k { "1" } else { "0" }).collect::<Vec<_>>().join(","))).collect()
}

/// `((d^(2) {vec_r} (t))/(dt^(2)))`・`((d {vec_r})/(dt))` を `@diff(t,2) ({vec_r} (t))` に
pub(super) fn plain(line: &str) -> String {
    let mut text = angled(&line.replace('′', "'"));
    let mut from = 0;
    while let Some(k) = text[from..].find("((d").map(|k| k + from) {
        from = k + 3;
        let made = (|| {
            let end = matching(&text, k)?;
            let close = matching(&text, k + 1)?;
            let below = text[close + 1..end].trim().strip_prefix('/')?.trim().strip_prefix('(')?.strip_suffix(')')?.trim().strip_prefix('d')?.trim();
            let above = &text[k + 3..close];
            let (count, body) = match above.trim_start().strip_prefix("^(") {
                Some(r) => {
                    let (n, body) = r.split_once(')')?;
                    (n.trim().parse::<usize>().ok()?, body)
                }
                None => (1, above),
            };
            let (var, twice) = below.split_once("^(").map_or((below, 1), |(v, n)| (v, n.trim_end_matches(')').trim().parse().unwrap_or(0)));
            let var = var.trim();
            let name = Scan::new(var).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_))));
            let starts = body.trim_start().starts_with(['{', '(']) || body.starts_with(' ');
            (name && twice == count && starts && !body.trim().is_empty()).then(|| {
                let order = if count == 1 { String::new() } else { format!(",{count}") };
                (end, format!("@diff({var}{order}) ({})", body.trim()))
            })
        })();
        if let Some((end, new)) = made {
            text.replace_range(k..=end, &new);
            from = k;
        }
    }
    text
}

fn letter(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

/// 導関数の書いてある所: 名前・階数・時間の文字（書いてあれば）
struct Derived {
    name: String,
    order: usize,
    var: Option<String>,
    /// 決まった時刻での値 $u'(0)$ か
    valued: bool,
}

/// 部分の中の導関数
fn derived(part: &str, params: &Params) -> Vec<Derived> {
    let Some(s) = Scan::new(part) else { return Vec::new() };
    let mut out = Vec::new();
    // 引数: 書いていない・時間の文字・決まった時刻
    let argument = |k: usize| -> (Option<String>, bool) {
        if s.tok(k) != Some(&Tok::LParen) {
            return (None, false);
        }
        match s.close(k) {
            Some(end) if end == k + 2 => match letter(&s, k + 1).filter(|v| *v == "t" || !params.contains_key(*v)) {
                Some(v) => (Some(v.to_string()), false),
                None => (None, true),
            },
            Some(end) if super::argument(&s, k) && end > k + 1 => (None, true),
            _ => (None, false),
        }
    };
    let mut k = 0;
    while k < s.len_tokens() {
        if let Some(Tok::Op(o)) = s.tok(k) {
            if o == "diff" && s.tok(k + 1) == Some(&Tok::LParen) {
                let Some(end) = s.close(k + 1) else { break };
                let args = s.arguments(k + 1, end);
                let order = match args.as_slice() {
                    [_] => 1,
                    [_, n] => n.trim().parse().unwrap_or(0),
                    _ => 0,
                };
                // @diff(t) (u(t))・@diff(t) u
                let mut at = end + 1;
                while s.tok(at) == Some(&Tok::LParen) && s.close(at).is_some_and(|c| letter(&s, at + 1).is_some() && (s.after_primes(at + 1) == c || s.close(s.after_primes(at + 1)) == Some(c - 1))) {
                    at += 1;
                }
                if let (Some(n), true) = (letter(&s, at), order > 0) {
                    let next = s.after_primes(at);
                    let (own, valued) = argument(next);
                    out.push(Derived { name: n.into(), order: order + next - at - 1, var: own.or(Some(args[0].trim().to_string())), valued });
                    k = next;
                    continue;
                }
                k = end + 1;
                continue;
            }
        }
        if let Some(n) = letter(&s, k) {
            let next = s.after_primes(k);
            if next > k + 1 {
                let (var, valued) = argument(next);
                out.push(Derived { name: n.into(), order: next - k - 1, var, valued });
            }
            k = next;
            continue;
        }
        k += 1;
    }
    out
}

/// 値がベクトルになりそうな文か（組 `(a,b)`・縦の並び `⟦…⟧`・太字の名前）
fn vectorial(text: &str, matrices: &[String]) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::LMat) => true,
        Some(Tok::Var(v)) => v.starts_with("vec_") || matrices.iter().any(|m| m == v),
        Some(Tok::LParen) => {
            let called = k > 0 && matches!(s.tok(k - 1), Some(Tok::Func(_) | Tok::Op(_) | Tok::Var(_) | Tok::RParen));
            !called && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1)
        }
        Some(Tok::Op(o)) => o == "dot" && k <= 1,
        _ => false,
    })
}

/// 条件の値が、列の 2 つ以上ある行列か（行列そのものか、決めていない単位行列 $I$・$E$ の入った式）
fn square(text: &str, page: &Page) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    let whole = s.tok(0) == Some(&Tok::LMat) && text.trim().find('⟧') == Some(text.trim().len() - '⟧'.len_utf8());
    let identity = |n: &String| matches!(n.as_str(), "I" | "E") && !page.settled(n);
    whole && text.contains(',') && text.contains(';') || s.names().iter().any(identity)
}

/// 行の部分
struct Part {
    line: usize,
    text: String,
    sides: Option<(String, String)>,
    derived: Vec<Derived>,
}

/// 条件の左辺 $u'(0)$: 名前・階数・時刻の文
fn head(left: &str, params: &Params) -> Option<(String, usize, String)> {
    let s = Scan::new(left)?;
    // @at(@diff(t) (u),t,0)
    if matches!(s.tok(0), Some(Tok::Op(o)) if o == "at") && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1) {
        let args = s.arguments(1, s.len_tokens() - 1);
        let [body, _, at] = args.as_slice() else { return None };
        let d = derived(body, params);
        return match d.as_slice() {
            [d] if !d.valued => Some((d.name.clone(), d.order, at.trim().to_string())),
            [] => Scan::new(body).and_then(|b| letter(&b, 0).filter(|_| b.len_tokens() == 1).map(String::from)).map(|n| (n, 0, at.trim().to_string())),
            _ => None,
        };
    }
    let name = letter(&s, 0)?;
    let open = s.after_primes(0);
    (s.tok(open) == Some(&Tok::LParen) && s.close(open) == Some(s.len_tokens() - 1) && super::argument(&s, open)).then(|| (name.to_string(), open - 1, s.chars(s.end(open), s.start(s.len_tokens() - 1)).trim().to_string()))
}

/// 決まった時刻の文か: 決めていない文字・時間の文字を含まない
fn fixed(at: &str, page: &Page) -> bool {
    Scan::new(at).is_some_and(|s| s.len_tokens() > 0 && s.names().iter().all(|n| page.settled(n) || crate::expand::split_subscript(n).is_some_and(|(_, d)| !d.is_empty())))
}

struct Page<'a> {
    lines: &'a [String],
    params: &'a Params,
    /// 行の左辺が決める名前（名前, 引数の文字, 行）
    heads: Vec<(String, Option<String>, usize)>,
}

impl Page<'_> {
    fn settled(&self, name: &str) -> bool {
        self.params.contains_key(name) || self.heads.iter().any(|h| h.0 == name && h.1.is_none())
    }
}

/// 行が決める名前（`E(t)=…`・`{vec_L}=…`）
fn definition(line: &str, params: &Params) -> Option<(String, Option<String>, String)> {
    let sides = split(line, |c| c == '=');
    let [left, right] = sides[..] else { return None };
    if right.is_empty() || left.ends_with(['<', '>']) {
        return None;
    }
    let s = Scan::new(left)?;
    let name = letter(&s, 0)?.to_string();
    let arg = match s.len_tokens() {
        1 => None,
        4 if s.tok(1) == Some(&Tok::LParen) && s.tok(3) == Some(&Tok::RParen) => Some(letter(&s, 2).filter(|v| !params.contains_key(*v))?.to_string()),
        _ => return None,
    };
    Some((name, arg, right.to_string()))
}

/// 行が決める名前
pub(super) fn definition_of(line: &str, params: &Params) -> Option<String> {
    definition(line, params).map(|d| d.0)
}

/// 一覧の方程式を全部読む
pub(super) fn find(lines: &[String], params: &Params) -> Found {
    let mut out = Found::default();
    let read: Vec<String> = lines.iter().map(|l| plain(l)).collect();
    let heads = read.iter().enumerate().filter_map(|(k, l)| definition(l, params).map(|(n, a, _)| (n, a, k))).collect();
    let page = Page { lines: &read, params, heads };
    let matrices: Vec<String> = read.iter().filter_map(|l| l.split_once('=').filter(|(_, r)| r.trim_start().starts_with('⟦')).map(|(h, _)| h.trim().trim_matches(['{', '}']).to_string())).collect();
    let mut parts: Vec<Part> = Vec::new();
    for (line, l) in read.iter().enumerate() {
        if l.contains(|c| LOGIC.contains(c)) || !l.contains('=') {
            continue;
        }
        for a in crate::views::split_args(l).unwrap_or_default() {
            let sides = split(&a.text, |c| c == '=');
            let sides = match sides[..] {
                [x, y] if !x.is_empty() && !y.is_empty() && !x.ends_with(['<', '>']) && !a.text.contains(['<', '>', '≤', '≥']) => Some((x.to_string(), y.to_string())),
                _ => None,
            };
            let derived = if sides.is_some() { derived(&a.text, params) } else { Vec::new() };
            parts.push(Part { line, text: a.text, sides, derived });
        }
    }
    let conditions: Vec<(usize, String, usize, String, String)> = parts
        .iter()
        .enumerate()
        .filter_map(|(k, p)| {
            let (left, right) = p.sides.as_ref()?;
            let (name, order, at) = head(left, params)?;
            fixed(&at, &page).then(|| (k, name, order, at, right.clone()))
        })
        .collect();
    // 未知のベクトルの候補（書いてある順）と、その方程式の部分
    let mut wanted: Vec<(String, usize)> = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        for d in p.derived.iter().filter(|d| !d.valued) {
            if wanted.iter().any(|w| w.0 == d.name && w.1 == k) || params.contains_key(&d.name) || matches!(d.name.as_str(), "d" | "e" | "i") {
                continue;
            }
            // 決まった関数・値の微分は、確かめる等式
            // 方程式より下の r(t)=… は、条件があるときだけ、解についての主張
            let settled = conditions.iter().any(|c| c.1 == d.name);
            let known = page.heads.iter().any(|h| h.0 == d.name && (h.1.is_none() || h.2 < p.line || !settled));
            let bold = d.name.starts_with("vec_");
            let given = conditions.iter().any(|c| c.1 == d.name && vectorial(&c.4, &[]));
            let upper = d.name.starts_with(char::is_uppercase);
            // 細字は、左辺がその導関数だけの行
            let tuple = !upper && alone(p, &d.name) && p.sides.as_ref().is_some_and(|(_, r)| vectorial(r, &matrices));
            // 値が行列の U(0)=I・V(1)=⟦1,2;0,1⟧ は、行列の微分方程式
            let matrix = !bold && conditions.iter().any(|c| c.1 == d.name && square(&c.4, &page));
            if !known && !matrix && (bold || given || tuple) {
                wanted.push((d.name.clone(), k));
            }
        }
    }
    let mut used: Vec<String> = Vec::new();
    while let Some((name, _)) = wanted.iter().find(|w| !used.contains(&w.0)).cloned() {
        // 方程式になりそうな順に: 左辺が導関数だけの行・ほかの行
        let mut tries: Vec<usize> = wanted.iter().filter(|w| w.0 == name).map(|w| w.1).collect();
        tries.sort_by_key(|p| (!alone(&parts[*p], &name), *p));
        let mut failed = None;
        let mut names = vec![name.clone()];
        for first in tries {
            // 使い合う方程式を集める
            names = vec![name.clone()];
            let mut own: Vec<(String, usize)> = Vec::new();
            let mut k = 0;
            while k < names.len() {
                let n = names[k].clone();
                let next = wanted.iter().filter(|w| w.0 == n && !own.iter().any(|o| o.1 == w.1)).map(|w| w.1).min_by_key(|p| (!alone(&parts[*p], &n), *p));
                if let Some(p) = if k == 0 { Some(first) } else { next } {
                    own.push((n, p));
                    if let Some(s) = Scan::new(&parts[p].text) {
                        for m in s.names() {
                            if wanted.iter().any(|w| w.0 == m) && !names.contains(&m) && !used.contains(&m) {
                                names.push(m);
                            }
                        }
                    }
                }
                k += 1;
            }
            match group(&own, &parts, &conditions, &page, lines) {
                Ok(Some(g)) => {
                    out.groups.push(g);
                    failed = None;
                    break;
                }
                Ok(None) => {}
                Err(e) => failed = failed.or(Some((e, own.iter().map(|o| parts[o.1].line).collect::<Vec<_>>()))),
            }
        }
        used.extend(names.iter().cloned());
        if let Some(((line, why, missing), own)) = failed {
            let wait = conditions.iter().map(|c| (&c.1, parts[c.0].line)).filter(|(n, l)| names.contains(n) && *l != line && !own.contains(l));
            out.idle.extend(wait.map(|x| x.1));
            out.errors.push((line, why, missing));
            out.waiting.push(names.clone());
        }
    }
    out
}

/// 左辺が、名前の導関数だけか（$m\ddot{\mathbf r}$ も）
fn alone(p: &Part, name: &str) -> bool {
    let Some((left, _)) = &p.sides else { return false };
    // (x', y')=(y, -x) は、数の方程式の組
    let several = |s: &Scan| s.names().iter().any(|n| n != name && s.uses(n).any(|k| s.after_primes(k) > k + 1));
    Scan::new(left).is_some_and(|s| !several(&s) && s.names().iter().filter(|n| n.as_str() == name || n.starts_with("vec_")).count() == 1 && s.uses(name).count() == 1 && !left.contains(['×', '*']) && !left.contains("abs(") && !left.contains("@norm"))
}

type Failed = (usize, String, Vec<String>);

/// 方程式の部分 `own`（未知のベクトルごとに 1 つ）を 1 つの連立に
fn group(own: &[(String, usize)], parts: &[Part], conditions: &[(usize, String, usize, String, String)], page: &Page, written: &[String]) -> Result<Option<Group>, Failed> {
    let Some(owner) = own.iter().map(|o| parts[o.1].line).min() else { return Ok(None) };
    let lines: Vec<usize> = own.iter().map(|o| parts[o.1].line).collect();
    // 方程式の行のほかの部分は、条件か時間の範囲
    let mut range = None;
    for (k, p) in parts.iter().enumerate().filter(|(_, p)| lines.contains(&p.line)) {
        if own.iter().any(|o| o.1 == k) || conditions.iter().any(|c| c.0 == k) {
            continue;
        }
        match time_range(&p.text) {
            Some(r) => range = Some(r),
            None => return Ok(None),
        }
    }
    let mut at;
    let mut unknowns: Vec<Unknown> = Vec::new();
    let mut var = None;
    for (n, p) in own {
        let all: Vec<&Derived> = own.iter().flat_map(|o| &parts[o.1].derived).filter(|d| d.name == *n && !d.valued).collect();
        var = var.or_else(|| parts[*p].derived.iter().find_map(|d| d.var.clone()));
        unknowns.push(Unknown { name: n.clone(), order: all.iter().map(|d| d.order).max().unwrap_or(1), at: 0 });
    }
    let var = var.unwrap_or_else(|| "t".into());
    let names: Vec<String> = unknowns.iter().map(|u| u.name.clone()).collect();
    if names.contains(&var) || unknowns.iter().any(|u| u.order > 8) {
        return Ok(None);
    }
    // 解の量の名前（使い合うものも）
    let mut quantities: Vec<Quantity> = Vec::new();
    loop {
        let before = quantities.len();
        for (k, l) in page.lines.iter().enumerate() {
            if lines.contains(&k) || l.contains(|c| LOGIC.contains(c)) {
                continue;
            }
            let Some((name, letter, body)) = definition(l, page.params) else { continue };
            let about = |n: &String| names.contains(n) || quantities.iter().any(|q| q.name == *n);
            if !names.contains(&name) && !quantities.iter().any(|q| q.name == name) && Scan::new(&body).is_some_and(|s| s.names().iter().any(about)) {
                quantities.push(Quantity { name, letter, body });
            }
        }
        if quantities.len() == before {
            break;
        }
    }
    let about: Vec<String> = names.iter().cloned().chain(quantities.iter().map(|q| q.name.clone())).collect();
    let free = |l: &str| Scan::new(l).is_none_or(|s| !s.names().iter().any(|n| about.contains(n)));
    // 方程式より下の r_1(t)=…・r_2(1)=… は、成分についての主張
    let part = |k: usize, l: &str| {
        let called = Scan::new(l).filter(|s| s.tok(s.after_primes(0)) == Some(&Tok::LParen)).and_then(|s| letter(&s, 0).map(String::from));
        k > owner && called.is_some_and(|c| names.iter().any(|n| (0..9).any(|i| Opener::components(n, i).contains(&c))))
    };
    let env: Vec<String> = page.lines.iter().zip(written).enumerate().filter(|(k, (l, _))| free(l) && !part(*k, l)).map(|(_, p)| p.1.clone()).collect();
    let used = depends(own.iter().map(|o| parts[o.1].text.as_str()).chain(conditions.iter().filter(|c| names.contains(&c.1)).map(|c| parts[c.0].text.as_str())), &env, page.params);
    let fail = |why: String| (owner, why, Vec::new());

    // 条件の値（同じ時刻のものを、足りる数だけ）
    let mine: Vec<_> = conditions.iter().filter(|c| names.contains(&c.1)).collect();
    // 方程式の行に書いた条件が先
    let ordered = mine.iter().filter(|c| lines.contains(&parts[c.0].line)).chain(mine.iter().filter(|c| !lines.contains(&parts[c.0].line)));
    let mut chosen: Vec<(usize, usize, usize, Term, Result<Value<Term>, String>)> = Vec::new();
    // 条件の中の、まだ決まっていない名前（スライダーができるのを、画面が待つ）
    let mut missing: Vec<String> = Vec::new();
    for c in ordered {
        let u = names.iter().position(|n| *n == c.1).unwrap_or(0);
        if c.2 >= unknowns[u].order || chosen.len() == unknowns.iter().map(|u| u.order).sum::<usize>() {
            continue;
        }
        let opener = Opener::new(&names, page.params);
        let at = within(&env, page.params, || opener.finish(&opener.parse(&c.3)?));
        missing.extend(opener.free.take());
        let Ok(at) = at else { continue };
        let Value::One(at) = at else { continue };
        let at = neat(&at);
        let twice = chosen.iter().any(|x| x.0 == u && x.1 == c.2);
        // 2 つの時刻の条件は、2 階の u(a), u(b) だけ
        let other = chosen.first().is_some_and(|x| x.3 != at);
        if twice && !(other && unknowns[u].order == 2 && c.2 == 0 && names.len() == 1 && !chosen.iter().any(|x| x.1 == 1)) || other && !twice {
            continue;
        }
        let value = within(&env, page.params, || opener.finish(&opener.parse(&c.4)?));
        missing.extend(opener.free.take());
        chosen.push((u, c.2, c.0, at, value));
    }
    if let Some(v) = missing.first().filter(|_| names.iter().any(|n| n.starts_with("vec_")) || mine.iter().any(|c| vectorial(&c.4, &[]))) {
        let first = super::shown(v);
        return Err((owner, format!("変数 '{v}' はここでは使えません（{} の条件で使えるのは、数・スライダーと、ほかの行で決めた名前です。{first} をスライダーにするか、{first} = … の行を足してください）", names.iter().map(|n| super::shown(n)).collect::<Vec<_>>().join(", ")), missing.clone()));
    }
    for c in &chosen {
        if let (Err(e), true) = (&c.4, names[c.0].starts_with("vec_")) {
            return Err((parts[c.2].line, format!("条件の右辺が読めません（{}）", opened(e, &names, &var)), Vec::new()));
        }
    }

    // 成分の数
    let sized: Vec<usize> = chosen.iter().filter_map(|c| if let Ok(Value::Many(v)) = &c.4 { Some(v.len()) } else { None }).collect();
    if let Some(n) = sized.iter().find(|n| **n != sized[0]) {
        return Err(fail(format!("条件の成分の数が {} と {n} で違います（同じ数の成分で書いてください）", sized[0])));
    }
    let mut sizes = match sized.first() {
        Some(n) => vec![*n],
        None => {
            let mut v = vec![2, 3];
            v.extend(env.iter().chain(own.iter().map(|o| &parts[o.1].text)).flat_map(|l| lengths(l)));
            v
        }
    };
    let mut seen = Vec::new();
    sizes.retain(|n| *n > 1 && !seen.contains(n) && { seen.push(*n); true });
    let simple = own.iter().all(|o| alone(&parts[o.1], &o.0));
    let mut why: Option<Trouble> = None;
    for n in sizes.iter().copied() {
        at = 0;
        for u in unknowns.iter_mut() {
            u.at = at;
            at += n * u.order;
        }
        let bare = System { unknowns: unknowns.clone(), size: n, var: var.clone(), tops: Vec::new() };
        match within(&env, page.params, || Ok(tops(&bare, own, parts, page.params))) {
            Ok(Ok(tops)) => {
                let system = System { tops, ..bare };
                let mut conds = Vec::new();
                for (u, order, _, at, v) in &chosen {
                    let value = match v {
                        Ok(Value::Many(v)) => v.clone(),
                        Ok(Value::One(z)) if z.is_zero() => vec![Term::zero(); n],
                        _ if !names[*u].starts_with("vec_") => return Ok(None),
                        _ => return Err(fail(format!("{} は {n} 成分のベクトルなので、条件の右辺は ({}) のように {n} 個の成分で書いてください", super::shown(&names[*u]), vec!["0"; n].join(", ")))),
                    };
                    conds.push(Condition { unknown: *u, order: *order, at: at.clone(), value });
                }
                let given: Vec<usize> = chosen.iter().map(|c| parts[c.2].line).filter(|l| !lines.contains(l)).collect();
                let bounds = range.clone();
                let mut members: Vec<usize> = lines.iter().copied().filter(|l| *l != owner).collect();
                members.dedup();
                let key = crate::timing::digest(&[&system, &conds, &bounds, &quantities, &env, &page.params]);
                let guessed = sized.is_empty() && fits_any(&bare_like(&system), own, parts, page.params, &env);
                let old = plain_row(&system, owner, written, &given, &env, page.params, &conds);
                return Ok(Some(Group { key, owner, members, given, system, conditions: conds, range, names: used, lines: env, quantities, plain: old, guessed }));
            }
            Ok(Err(e)) => {
                let better = why.as_ref().is_none_or(|w| e.rank() > w.rank());
                if better {
                    why = Some(e);
                }
            }
            Err(e) => why = why.or(Some(Trouble::Unread(e))),
        }
    }
    // 左辺が導関数だけの、ベクトルの行は方程式のつもり。ほかの形は、主張や数の方程式かもしれないので何も言わない
    let sure = own.iter().all(|(n, p)| n.starts_with("vec_") || parts[*p].sides.as_ref().is_some_and(|(_, r)| r.trim_start().starts_with(['(', '⟦'])));
    if !simple || !sure {
        return Ok(None);
    }
    match why {
        Some(Trouble::Free(v)) => {
            let first = super::shown(&v[0]);
            let what = names.iter().map(|n| super::shown(n)).collect::<Vec<_>>().join(", ");
            if v[0].starts_with("vec_") {
                return Err((owner, format!("ベクトル {first} の値が決まっていません（{first} = (1, 0) のように、{first} を決める行を足してください）"), Vec::new()));
            }
            Err((owner, format!("変数 '{}' はここでは使えません（{what} の微分方程式で使えるのは、{what}・時間 {var}・スライダーと、ほかの行で決めた名前です。{first} をスライダーにするか、{first} = … の行を足してください）", v[0]), v))
        }
        Some(Trouble::Size { left, right }) => Err(fail(format!(
            "左辺と右辺の成分の数が合いません（左辺は {left}、右辺は {right}）。ベクトルの微分方程式は、r′(t) = (−sin t, cos t) のように両辺の成分の数をそろえてください"
        ))),
        Some(Trouble::Gone) => Err(fail(format!("{}{} の係数が 0 なので、微分方程式として解けません（係数の値を 0 でない数にしてください）", super::shown(&names[0]), super::primes(unknowns[0].order)))),
        Some(Trouble::Unread(e)) if sized.len() + usize::from(vectorial(&parts[own[0].1].text, &[])) > 0 => Err(fail(format!("右辺が読めません（{}）", opened(&e, &names, &var)))),
        _ => Ok(None),
    }
}

fn bare_like(s: &System) -> System {
    System { unknowns: s.unknowns.clone(), size: s.size, var: s.var.clone(), tops: Vec::new() }
}

/// ほかの成分の数でも読めるか（成分の数が、式だけでは決まらない）
fn fits_any(s: &System, own: &[(String, usize)], parts: &[Part], params: &Params, env: &[String]) -> bool {
    let n = s.size + 1;
    let mut other = bare_like(s);
    other.size = n;
    let mut at = 0;
    for u in other.unknowns.iter_mut() {
        u.at = at;
        at += n * u.order;
    }
    matches!(within(env, params, || Ok(tops(&other, own, parts, params))), Ok(Ok(_)))
}

/// 誤りの文の、中で使った文字を、書いた名前に
fn opened(e: &str, names: &[String], var: &str) -> String {
    let mut t = e.replace(TIME, var);
    if t.contains("vodes") || t.contains("vodeh") || t.contains("vodep") {
        t = format!("{} の成分の計算ができません", names.iter().map(|n| super::shown(n)).collect::<Vec<_>>().join(", "));
    }
    t
}

/// `0<=t<=10`
fn time_range(text: &str) -> Option<(String, String)> {
    let t = text.replace("<=", "<").replace('≤', "<");
    match t.split('<').map(str::trim).collect::<Vec<_>>()[..] {
        [a, v, b] if !a.is_empty() && !b.is_empty() && Scan::new(v).is_some_and(|s| s.len_tokens() == 1) => Some((a.into(), b.into())),
        _ => None,
    }
}

/// 文の中の、組・行列の成分の数
fn lengths(text: &str) -> Vec<usize> {
    let Some(s) = Scan::new(text) else { return Vec::new() };
    (0..s.len_tokens())
        .filter_map(|k| {
            let end = matches!(s.tok(k), Some(Tok::LParen | Tok::LMat)).then(|| s.close(k)).flatten()?;
            Some(if s.tok(k) == Some(&Tok::LMat) { s.chars(s.end(k), s.start(end)).split(';').count() } else { s.arguments(k, end).len() })
        })
        .collect()
}

/// 文が使うスライダーと、定義の名前（定義の中で使うものも）
fn depends<'a>(texts: impl Iterator<Item = &'a str>, env: &[String], params: &Params) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut queue: Vec<String> = texts.filter_map(Scan::new).flat_map(|s| s.names()).collect();
    while let Some(n) = queue.pop() {
        if out.contains(&n) {
            continue;
        }
        let line = env.iter().find(|l| crate::generic::left_name(l).as_deref() == Some(n.as_str()));
        if params.contains_key(&n) || line.is_some() {
            queue.extend(line.and_then(|l| Scan::new(l)).map(|s| s.names()).unwrap_or_default());
            out.push(n);
        }
    }
    out
}

/// 今までの道（[`crate::views::matrix_values::flow`]）が読めて、流れの図になる行: 1 階で、右辺に時間が無く、2・3 成分で、太字か x
fn plain_row(s: &System, owner: usize, written: &[String], given: &[usize], env: &[String], params: &Params, conds: &[Condition]) -> Option<(String, Option<String>)> {
    let [u] = s.unknowns.as_slice() else { return None };
    let time = format!("{{{TIME}}}");
    let linear = s.tops.iter().all(|t| !solve::contains(t, &time) && (0..s.len()).all(|k| diff::diff(t, &format!("{{{}}}", slot(k))).is_ok_and(|d| !s.still(&neat(&d)))));
    if u.order > 1 && !conds.is_empty() || s.size > 3 || !linear || s.tops.iter().all(|t| !s.still(t)) || conds.len() > 1 {
        return None;
    }
    let line = std::iter::once(written[owner].clone()).chain(given.iter().map(|k| written[*k].clone())).collect::<Vec<_>>().join(", ");
    within(env, params, || Ok(crate::views::matrix_values::flow(&line, params))).ok()?
}

/// 読めない理由
enum Trouble {
    /// 決めていない名前
    Free(Vec<String>),
    Size { left: String, right: String },
    /// 最高階の導関数の係数が全部 0
    Gone,
    /// 最高階の導関数について解けない
    Other,
    Unread(String),
}

impl Trouble {
    /// 言う順（大きいほど、先に言う）
    fn rank(&self) -> usize {
        match self {
            Trouble::Free(_) => 3,
            Trouble::Size { .. } => 2,
            Trouble::Unread(_) | Trouble::Gone => 1,
            Trouble::Other => 0,
        }
    }
}

/// 方程式の部分から、最高階の導関数の成分の式
fn tops(s: &System, own: &[(String, usize)], parts: &[Part], params: &Params) -> Result<Vec<Term>, Trouble> {
    let mut out = Vec::new();
    let n = s.size;
    for (u, (_, p)) in own.iter().enumerate() {
        let Some((left, right)) = &parts[*p].sides else { return Err(Trouble::Other) };
        let mut opener = Opener::new(&s.unknowns.iter().map(|u| u.name.clone()).collect::<Vec<_>>(), params);
        opener.system = Some(s);
        opener.letters = vec![s.var.clone()];
        let side = |t: &str| -> Result<Value<Term>, Trouble> {
            let e = opener.parse(t).map_err(Trouble::Unread)?;
            let v = opener.finish(&e);
            let free = opener.free.borrow().clone();
            if !free.is_empty() {
                return Err(Trouble::Free(free));
            }
            v.map_err(Trouble::Unread)
        };
        let (l, r) = (side(left)?, side(right)?);
        let many = |v: Value<Term>| match v {
            Value::Many(v) => Some(v),
            Value::One(z) if z.is_zero() => Some(vec![Term::zero(); n]),
            Value::One(_) => None,
        };
        let words = |v: &Value<Term>| match v {
            Value::Many(v) => format!("{} 成分のベクトル", v.len()),
            Value::One(_) => "数".to_string(),
        };
        let size = Trouble::Size { left: words(&l), right: words(&r) };
        if matches!((&l, &r), (Value::One(_), Value::One(_))) {
            return Err(Trouble::Other);
        }
        let (Some(l), Some(r)) = (many(l), many(r)) else { return Err(size) };
        if l.len() != n || r.len() != n {
            return Err(size);
        }
        let gap: Vec<Term> = l.into_iter().zip(r).map(|(a, b)| sub(a, b)).collect();
        let name = |k: usize| format!("{{{}}}", top(k));
        let marks = 0..s.unknowns.len() * n;
        let mut m = Vec::new();
        for g in &gap {
            for k in marks.clone() {
                let c = diff::diff(g, &name(k)).map_err(|_| Trouble::Other)?;
                let c = neat(&c);
                if marks.clone().any(|j| solve::contains(&c, &name(j))) || !(u * n..(u + 1) * n).contains(&k) && !c.is_zero() {
                    return Err(Trouble::Other);
                }
                if (u * n..(u + 1) * n).contains(&k) {
                    m.push(c);
                }
            }
        }
        let m = EMat { rows: n, cols: n, a: m };
        if m.a.iter().all(Term::is_zero) {
            return Err(Trouble::Gone);
        }
        let back = inverse(&m).map_err(|_| Trouble::Other)?;
        if back.a.iter().any(Term::has_division_by_zero) {
            return Err(Trouble::Other);
        }
        let rest: Vec<Term> = gap.iter().map(|g| neg(marks.clone().fold(g.clone(), |t, k| diff::subst(&t, &name(k), &Term::zero())))).collect();
        let solved = mul_m(&back, &EMat { rows: n, cols: 1, a: rest }).map_err(|_| Trouble::Other)?;
        out.extend(solved.a.iter().map(commands::expand));
    }
    Ok(out)
}

/// 数か、成分の並び
#[derive(Clone, Debug)]
pub(crate) enum Value<T> {
    One(T),
    Many(Vec<T>),
}

/// 未知のベクトルを使う式を、状態の成分の式に開く。定義の表が入っている間（[`within`]）に使う
pub(super) struct Opener<'a> {
    names: Vec<String>,
    params: &'a Params,
    pub system: Option<&'a System>,
    /// 時間と読む文字
    pub letters: Vec<String>,
    pub quantities: &'a [Quantity],
    /// 時刻ごとの状態の値
    pub values: Option<&'a dyn Fn(&Term) -> Result<Vec<Term>, String>>,
    /// 数値解の、初めの時刻
    pub from: Option<Term>,
    /// 計算に使う定義の行が決めている名前
    taken: Vec<String>,
    held: RefCell<Vec<Term>>,
    /// 決まっていない名前
    pub free: RefCell<Vec<String>>,
}

impl<'a> Opener<'a> {
    pub(super) fn new(names: &[String], params: &'a Params) -> Opener<'a> {
        Opener { names: names.to_vec(), params, system: None, letters: Vec::new(), quantities: &[], values: None, from: None, taken: Vec::new(), held: RefCell::default(), free: RefCell::default() }
    }

    /// 解を使う行を読むとき
    pub(super) fn of(g: &'a Group, params: &'a Params) -> Opener<'a> {
        let mut o = Opener::new(&g.written(), params);
        o.system = Some(&g.system);
        o.quantities = &g.quantities;
        o.taken = g.lines.iter().filter_map(|l| crate::generic::left_name(l)).collect();
        o
    }

    /// 成分 `i`（0 から）の書き方: 太字の `{vec_r}_1` と、細字の `r_1`
    pub(super) fn components(name: &str, i: usize) -> Vec<String> {
        let plain = name.strip_prefix("vec_");
        if name.ends_with(|c: char| c.is_ascii_digit()) {
            return Vec::new();
        }
        std::iter::once(name).chain(plain).map(|n| format!("{n}{}", i + 1)).collect()
    }

    /// 成分の名前か: 未知のベクトルと番号
    fn component(&self, name: &str) -> Option<(String, usize)> {
        let s = self.system.filter(|s| !s.tops.is_empty())?;
        if self.params.contains_key(name) || self.taken.iter().any(|t| t == name) {
            return None;
        }
        s.unknowns.iter().find_map(|u| (0..s.size).find(|i| Self::components(&u.name, *i).iter().any(|c| c == name)).map(|i| (u.name.clone(), i)))
    }

    /// 未知のベクトルか、その成分の、`order` 階の導関数
    fn named(&self, name: &str, order: usize) -> Result<Value<Term>, String> {
        match self.component(name) {
            Some((u, i)) => self.state(&u, order).map(|v| Value::One(v[i].clone())),
            None => self.state(name, order).map(Value::Many),
        }
    }

    fn own(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name) || self.component(name).is_some()
    }

    fn put(&self, v: Value<Term>) -> Expr {
        match v {
            Value::One(t) => self.hold(t),
            Value::Many(v) => self.tuple(v),
        }
    }

    pub(super) fn parse(&self, text: &str) -> Result<Expr, String> {
        crate::parser::parse_with(text, &self.known()).map_err(|e| e.to_string())
    }

    /// 式を読むときに、呼び出しと読む名前
    pub(super) fn known(&self) -> Vec<String> {
        let mut names = crate::expand::names();
        names.extend(self.names.iter().cloned());
        names.extend(self.quantities.iter().map(|q| q.name.clone()));
        if let Some(s) = self.system {
            names.extend(s.unknowns.iter().flat_map(|u| (0..s.size).flat_map(|i| Self::components(&u.name, i))).filter(|n| self.component(n).is_some()));
        }
        names
    }

    fn hold(&self, t: Term) -> Expr {
        let mut h = self.held.borrow_mut();
        h.push(t);
        Expr::Var(held(h.len() - 1))
    }

    fn release(&self, t: &Term) -> Term {
        let h = self.held.borrow();
        (0..h.len()).fold(t.clone(), |t, k| {
            let name = format!("{{{}}}", held(k));
            if solve::contains(&t, &name) { diff::subst(&t, &name, &h[k]) } else { t }
        })
    }

    /// 成分の並びの式
    fn tuple(&self, v: Vec<Term>) -> Expr {
        Expr::Tuple(v.into_iter().map(|t| self.hold(t)).collect())
    }

    /// 未知のベクトル `name` の `order` 階の導関数
    fn state(&self, name: &str, order: usize) -> Result<Vec<Term>, String> {
        let s = self.system.ok_or_else(|| format!("{} の値は、条件には使えません", super::shown(name)))?;
        let u = s.unknowns.iter().position(|u| u.name == name).ok_or("名前がありません")?;
        let most = s.unknowns[u].order;
        if order < most {
            return Ok((0..s.size).map(|i| sym(&slot(s.slot(u, i, order)))).collect());
        }
        if s.tops.is_empty() {
            return if order == most { Ok((0..s.size).map(|i| sym(&top(u * s.size + i))).collect()) } else { Err("階数が合いません".into()) };
        }
        let mut v: Vec<Term> = s.tops[u * s.size..(u + 1) * s.size].to_vec();
        for _ in most..order {
            v = v.iter().map(|t| s.total(t)).collect::<Result<_, _>>()?;
        }
        Ok(v)
    }

    /// 時刻 `at` での値（`at` が時間の文字なら、そのまま）
    fn at(&self, v: Value<Term>, at: &Expr, letters: &[String]) -> Result<Expr, String> {
        if matches!(at, Expr::Var(n) if self.time(n, letters)) {
            return Ok(self.put(v));
        }
        let Value::One(at) = self.settle(at, letters)? else { return Err("時刻には、数を書いてください".into()) };
        let s = self.system.ok_or("時刻の値が決まりません")?;
        let values = self.values.ok_or("時刻の値が決まりません")?;
        // 数値解でも、時間によらない量（角運動量 L(5)）の値は、初めの値から厳密に
        let still = |t: &Term| s.total(t).is_ok_and(|d| super::solve::vanishes(&d, s.len()));
        let at = match &self.from {
            Some(from) if at != *from && match &v { Value::One(t) => still(t), Value::Many(v) => v.iter().all(still) } => from.clone(),
            _ => at,
        };
        let states = values(&at)?;
        // 時間の文字が先（状態の値に時間の文字の残る r(t+π) で、2 回替えない）
        let one = |t: &Term| {
            let t = diff::subst(t, &format!("{{{TIME}}}"), &at);
            (0..states.len()).fold(t, |t, k| diff::subst(&t, &format!("{{{}}}", slot(k)), &states[k]))
        };
        debug_assert_eq!(states.len(), s.len());
        Ok(self.put(match v {
            Value::One(t) => Value::One(one(&t)),
            Value::Many(v) => Value::Many(v.iter().map(one).collect()),
        }))
    }

    /// 時間の文字か
    fn time(&self, n: &str, letters: &[String]) -> bool {
        letters.iter().any(|l| l == n)
    }

    /// 式を開いて、成分の式に
    pub(super) fn finish(&self, e: &Expr) -> Result<Value<Term>, String> {
        self.settle(e, &self.letters)
    }

    fn settle(&self, e: &Expr, letters: &[String]) -> Result<Value<Term>, String> {
        let e = self.open(e, letters)?;
        let v = match value(&e, self.params) {
            Ok(v) => v,
            // 行列に掛かる組は、縦の並びとして読み直す
            Err(why) => value(&e.rewrite(&|x| self.upright(x)), self.params).map_err(|_| why)?,
        };
        let term = |e: &Expr| -> Result<Term, String> {
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            let own = |n: &String| n == TIME || n.starts_with("vodes") || n.starts_with("vodeh") || n.starts_with("vodep");
            for n in names.iter().filter(|n| !own(n) && !self.params.contains_key(*n)) {
                if !self.free.borrow().contains(n) {
                    self.free.borrow_mut().push(n.clone());
                }
            }
            let letters: Vec<(&str, Term, Props)> = names.iter().filter(|n| own(n)).map(|n| (n.as_str(), sym(n), Props::REAL)).collect();
            term_of(e, &letters, self.params).map(|t| self.release(&t))
        };
        Ok(match v {
            Value::One(e) => Value::One(term(&e)?),
            Value::Many(v) => Value::Many(v.iter().map(term).collect::<Result<_, _>>()?),
        })
    }

    fn upright(&self, e: &Expr) -> Option<Expr> {
        match e {
            Expr::Tuple(v) if v.len() > 1 => Some(Expr::Matrix { rows: v.len(), cols: 1, items: v.clone() }),
            _ => None,
        }
    }

    /// 未知のベクトル・解の量・時間の微分を、成分の式に
    fn open(&self, e: &Expr, letters: &[String]) -> Result<Expr, String> {
        let problem: RefCell<Option<String>> = RefCell::new(None);
        let done = |r: Result<Expr, String>| {
            Some(r.unwrap_or_else(|m| {
                problem.borrow_mut().get_or_insert(m);
                Expr::Num(0.0)
            }))
        };
        let quantity = |n: &str| self.quantities.iter().find(|q| q.name == n);
        let out = e.rewrite(&|x| match x {
            Expr::Var(n) if self.own(n) => done(self.named(n, 0).map(|v| self.put(v))),
            Expr::Prime { name, order } if self.own(name) => done(self.named(name, *order as usize).map(|v| self.put(v))),
            Expr::Apply { name, primes, args } if self.own(name) => done(match args.as_slice() {
                [a] => self.named(name, *primes as usize).and_then(|v| self.at(v, a, letters)),
                _ => Err(format!("{} の引数は、時刻 1 つにしてください", super::shown(name))),
            }),
            Expr::Var(n) if quantity(n).is_some() => done(self.quantity(n, 0, None, letters)),
            Expr::Prime { name, order } if quantity(name).is_some() => done(self.quantity(name, *order as usize, None, letters)),
            Expr::Apply { name, primes, args } if quantity(name).is_some() => done(match args.as_slice() {
                [a] => self.quantity(name, *primes as usize, Some(a), letters),
                _ => Err(format!("{} の引数は、時刻 1 つにしてください", super::shown(name))),
            }),
            Expr::Op { op, args } if op == "at" => match args.as_slice() {
                [body, Expr::Var(v), a] if self.time(v, letters) => done(self.settle(body, letters).and_then(|v| self.at(v, a, letters))),
                _ => None,
            },
            Expr::Binder { op, var, args, body } if op == "diff" && self.time(var, letters) && self.moving(body, letters) => {
                let times = match args.as_slice() {
                    [] => Some(1),
                    [Expr::Num(n)] if *n >= 1.0 && n.fract() == 0.0 && *n <= 8.0 => Some(*n as usize),
                    _ => None,
                };
                done(match times {
                    // 未知のベクトルそのものの導関数
                    Some(k) => match self.derivative(body, letters) {
                        Some((n, j)) => self.state(&n, j + k).map(|v| self.tuple(v)),
                        None => self.settle(body, letters).and_then(|v| self.differentiated(v, k)),
                    },
                    None => Err("微分の回数が読めません".into()),
                })
            }
            // 上に出てくる微分方程式の時間の文字
            Expr::Binder { var, .. } if self.time(var, letters) => done(Err("時間の文字を動かす式は、ここでは計算できません".into())),
            Expr::Var(n) if self.time(n, letters) => Some(Expr::Var(TIME.into())),
            _ => None,
        });
        match problem.into_inner() {
            Some(m) => Err(m),
            None => Ok(out),
        }
    }

    /// 時間か、未知のベクトル・解の量を使う式か
    fn moving(&self, e: &Expr, letters: &[String]) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            let name = match x {
                Expr::Var(n) | Expr::Prime { name: n, .. } | Expr::Apply { name: n, .. } => Some(n),
                _ => None,
            };
            if name.is_some_and(|n| self.time(n, letters) || self.own(n) || self.quantities.iter().any(|q| q.name == *n)) {
                hit.set(true);
            }
            None
        });
        hit.get()
    }

    /// 未知のベクトルか、その導関数だけの式
    fn derivative(&self, e: &Expr, letters: &[String]) -> Option<(String, usize)> {
        match e {
            Expr::Var(n) if self.names.contains(n) => Some((n.clone(), 0)),
            Expr::Prime { name, order } if self.names.contains(name) => Some((name.clone(), *order as usize)),
            Expr::Apply { name, primes, args } if self.names.contains(name) && matches!(args.as_slice(), [Expr::Var(v)] if self.time(v, letters)) => Some((name.clone(), *primes as usize)),
            _ => None,
        }
    }

    fn differentiated(&self, v: Value<Term>, times: usize) -> Result<Expr, String> {
        let s = self.system.ok_or("微分できません")?;
        let one = |t: &Term| (0..times).try_fold(t.clone(), |t, _| s.total(&t));
        Ok(match v {
            Value::One(t) => self.hold(one(&t)?),
            Value::Many(v) => self.tuple(v.iter().map(one).collect::<Result<_, _>>()?),
        })
    }

    /// 解の量 $E$・$E'(t)$・$E(0)$
    fn quantity(&self, name: &str, primes: usize, at: Option<&Expr>, letters: &[String]) -> Result<Expr, String> {
        let q = self.quantities.iter().find(|q| q.name == name).ok_or("名前がありません")?;
        let mut own: Vec<String> = self.letters.clone();
        own.extend(q.letter.iter().filter(|l| !self.letters.contains(l)).cloned());
        let body = self.parse(&q.body)?;
        let v = self.settle(&body, &own)?;
        let v = if primes == 0 { v } else {
            let s = self.system.ok_or("微分できません")?;
            let one = |t: &Term| (0..primes).try_fold(t.clone(), |t, _| s.total(&t));
            match v {
                Value::One(t) => Value::One(one(&t)?),
                Value::Many(v) => Value::Many(v.iter().map(one).collect::<Result<_, _>>()?),
            }
        };
        match at {
            Some(a) => self.at(v, a, letters),
            None => Ok(self.put(v)),
        }
    }
}

/// 展開した式の、数か成分の並び
fn value(e: &Expr, params: &Params) -> Result<Value<Expr>, String> {
    if let Some((r, c, items)) = crate::expand::matrix_value(e, params)? {
        return if r == 1 || c == 1 { Ok(Value::Many(items)) } else { Err(format!("{r}×{c} の行列は、ベクトルと比べられません")) };
    }
    crate::expand::number_value(e, params)?.map(Value::One).ok_or_else(|| "数かベクトルの式にしてください".into())
}

/// 等式・不等式の行を、式の並びに
pub(super) fn chain(text: &str, names: &[String]) -> Option<(Vec<Expr>, Vec<Rel>)> {
    let chains = crate::parser::parse_system_with(text, names).ok()?;
    let [c] = chains.as_slice() else { return None };
    Some((c.exprs.clone(), c.rels.clone()))
}

/// 行の中の、時間と読む文字: 方程式の時間の文字と、解に渡した決めていない文字
pub(super) fn letters(line: &str, g: &Group, params: &Params) -> Vec<String> {
    let mut out = vec![g.system.var.clone()];
    if let Some(s) = Scan::new(line) {
        for n in g.unknowns().iter().map(|u| &u.name).chain(g.quantities.iter().map(|q| &q.name)) {
            for k in s.uses(n) {
                let open = s.after_primes(k);
                if s.tok(open) == Some(&Tok::LParen) && s.close(open) == Some(open + 2) {
                    let v = letter(&s, open + 1).filter(|v| !params.contains_key(*v) && !g.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(*v)));
                    if let Some(v) = v.filter(|v| !out.iter().any(|o| o == v)) {
                        out.push(v.to_string());
                    }
                }
            }
        }
    }
    out.retain(|v| !params.contains_key(v));
    out
}
