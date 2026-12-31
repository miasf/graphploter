//! 2 つの点の間の値 $e(p,q)=\varphi(p)\oplus\varphi(q)$（文書 32 の BA11。絵は `views/edge_bits.rs`）を、一般の定義として読むための書き直し。
//!
//! - 引数が 2 つの関数 $\varphi(i,j)$ に、点の文字を 1 つだけ渡した $\varphi(p)$ は、成分を渡した $\varphi(p_1,p_2)$ と読む（前は引数の数の誤り）
//! - $e(p,q)=\dots$ の行があれば、e とすぐ後ろの 2 つの引数は、自然対数の底との積でなく、この定義の呼び出し（[`EDGE`]）。
//!   引数が 2 つでない $e(x+1)$・$e^x$ は、今までどおり。含意などの $i(x,y)=\dots$ も同じ（虚数単位でなく、この行の関数）
//! - 波形の入力 $x(t)=\dots$（BA9。前は「変数 t は使えません」の誤りの行）: 0・1 の演算の行かほかの関数の定義が $x(t-2)$ のように使っていれば、x とすぐ後ろの
//!   括弧は、座標との積でなく、この行の関数の呼び出し。括弧の無い x は、今までどおり座標
//! - グラフの行 $y=x^2$・$z=x^2+y^2$（画面は $y(x)=x^2$ もこの形で送る）が 1 本だけで、微分方程式の行が無ければ、$y(3)$・$\int_0^1y(x)\,dx$・$z(1,2)$ は
//!   その行の関数の値（[`graphs`]）。引数に、束縛されていない座標のある $y(1-y)$・$y(x+1)$ は、積のまま。
//!   引数を略した $\int_0^1y\,dx$・$\pi\int_0^1y^2\,dx$ の y も、x と y が x での積分の中にだけある行なら、その関数（[`integrated`]。注を付ける）

use super::body::Scan;
use super::{Template, World, MARK};
use crate::eval::Params;
use crate::parser::Tok;
use std::cell::RefCell;

thread_local! {
    /// 引数が 2 つの関数に点の文字のまま渡した引数: 定義の名前と、何番目か（0 から）。成分 `p_1`・`p_2` に直したので、3 成分の点を渡すと黙って 3 つ目を捨ててしまう
    static WHOLE: RefCell<Vec<(String, usize)>> = const { RefCell::new(Vec::new()) };
    /// 読む行の、引数を略した y を、グラフの行の関数と読んだか（行の注に書く）
    static SHORT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 引数を略した y を読み替えた行の注
pub(crate) fn note() {
    if SHORT.get() {
        crate::expand::add_note("積分の中の y は、行 y = … の関数 y(x) と読みました");
    }
}

/// 定義 `name` の `j` 番目の引数は、成分がちょうど 2 つの点か（[`rewrite`] が $\varphi(p)$ を直した）
pub(super) fn takes_pair(name: &str, j: usize) -> bool {
    WHOLE.with(|w| w.borrow().iter().any(|(n, k)| n == name && *k == j))
}

/// $e(p,q)=\dots$ の行の、隠れた名前（見せるときは e。[`super::shown`]）
pub(crate) const EDGE: &str = "eǀ";

/// 行の頭 `名前(文字, …)=` を、字句に分けずに見る: 名前・引数・右辺の始まり（バイト）
pub(super) fn head(line: &str) -> Option<(&str, Vec<&str>, usize)> {
    let at = line.find('=')?;
    let left = line[..at].trim().strip_suffix(')')?;
    let (name, args) = left.split_once('(')?;
    let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    let args: Vec<&str> = args.split(',').map(str::trim).collect();
    (word(name.trim()) && args.iter().all(|a| word(a))).then_some((name.trim(), args, at + 1))
}

/// 波形の入力の行 `x(t)=…` の名前（t は座標でもスライダーでもない文字）
pub(super) fn signal<'a>(line: &'a str, params: &Params) -> Option<&'a str> {
    let (name, args, _) = head(line)?;
    let free = |a: &str| crate::equation::coord_index(a).is_none() && !params.contains_key(a) && !matches!(a, "e" | "i" | "pi") && a.starts_with(|c: char| c.is_alphabetic() || c == '{');
    (matches!(name, "x" | "y" | "z") && args.len() == 1 && free(args[0])).then_some(name)
}

/// 定義の行の後ろの、引数の範囲 `, 0<=t<=pi` を除いた文
pub(super) fn without_range(line: &str) -> Option<&str> {
    let chars: Vec<char> = line.chars().collect();
    let mut depth = 0;
    let at = line.char_indices().zip(&chars).find_map(|((k, _), c)| {
        depth += i32::from(matches!(c, '(' | '[' | '⟦' | '⦃')) - i32::from(matches!(c, ')' | ']' | '⟧' | '⦄'));
        (*c == ',' && depth == 0).then_some(k)
    })?;
    line[at..].contains('<').then(|| line[..at].trim_end())
}

/// 括弧の無い導関数 `x'`・`y''` の文字（あれば、微分方程式の行）
fn moving(line: &str) -> Vec<char> {
    let chars: Vec<char> = line.chars().collect();
    letters(&chars).filter(|(_, primes, open)| *primes > 0 && !open).map(|(k, ..)| chars[k]).collect()
}

/// k 番目の字が、1 文字の名前か。`iz`・`ax` のような 2 文字の積の後ろの字も（3 文字以上の並びは、exp などの関数の名前）
fn single(chars: &[char], k: usize) -> bool {
    let from = (0..k).rev().take_while(|j| chars[*j].is_alphabetic()).last().unwrap_or(k);
    let product = from == k || k - from == 1 && !chars.get(k + 1).is_some_and(|c| c.is_alphabetic());
    product && !(from > 0 && matches!(chars[from - 1], '_' | '{' | '@'))
}

/// 独りの x・y・z の（番号, 後ろの ′ の数, その後ろが括弧か）
fn letters(chars: &[char]) -> impl Iterator<Item = (usize, usize, bool)> + '_ {
    (0..chars.len()).filter_map(|k| {
        let alone = matches!(chars[k], 'x' | 'y' | 'z') && single(chars, k);
        let after = (k + 1..chars.len()).find(|j| chars[*j] != '\'').unwrap_or(chars.len());
        alone.then(|| (k, after - k - 1, chars[after..].iter().find(|c| **c != ' ') == Some(&'(')))
    })
}

/// 微分した文字が全部、ほかの行 `x(t)=cos t` で決めた関数なら、微分方程式でなく、その関数の等式（$x'(t)=-\sin t$・$x''=-x$。画面は x'(t) の
/// (t) を外して送る）: 括弧の無い x・x' を x(t)・x'(t) に。`x''=-x` のように微分方程式と読める行は、解曲線の行のまま（解かどうかは、その行が添える）。
/// 読み直すのは、`x(t)` と書いた所か、絶対値・共役のある行だけ
fn verified(line: &str, known: &[(char, String)]) -> Option<String> {
    let moved = moving(line);
    if moved.is_empty() || !moved.iter().all(|c| known.iter().any(|(n, _)| n == c)) {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let called = letters(&chars).any(|(k, primes, open)| open && primes == 0 && known.iter().any(|(n, t)| *n == chars[k] && chars[k + 1..].iter().filter(|c| **c != ' ').take(t.chars().count() + 2).collect::<String>() == format!("({t})")));
    if !called && !["abs(", "conj("].iter().any(|f| line.contains(f)) {
        return None;
    }
    let mut out = String::new();
    let mut done = 0;
    for (k, primes, open) in letters(&chars) {
        let Some((_, t)) = known.iter().find(|(n, _)| *n == chars[k]).filter(|_| !open) else { continue };
        out.extend(&chars[done..k + 1 + primes]);
        out += &format!("({t})");
        done = k + 1 + primes;
    }
    out.extend(&chars[done..]);
    Some(out)
}

/// グラフの行 `y=g(x)`・`z=g(x,y)` の、名前・引数・右辺。同じ文字の行が 2 本あれば、どちらの値か決まらないので除く
fn graphs(src: &str, params: &Params) -> Vec<(char, Vec<&'static str>, String)> {
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    [('y', vec!["x"]), ('z', vec!["x", "y"])]
        .into_iter()
        .filter_map(|(name, args)| {
            let mut found: Vec<String> = lines.iter().filter_map(|l| {
                let at = l.find('=')?;
                let left: String = l[..at].chars().filter(|c| *c != ' ').collect();
                let own = left == name.to_string() || left == format!("{name}({})", args.join(","));
                own.then(|| l[at + 1..].trim().to_string())
            }).collect();
            // y=x² と y(x)=x² の 2 つの形で届く、同じ行
            found.dedup();
            let body = found.pop().filter(|_| found.is_empty())?;
            // 点・リスト・範囲つきの行・集合・関係のある行は、1 つの値の関数ではない
            if params.contains_key(name.to_string().as_str()) || body.contains(['=', '<', '>', '≤', '≥', '≠', '[', '⟦', '⦃', ';', '\'', '∧', '∨', '±', '∓', '∈']) || crate::views::split_args(&body)?.len() != 1 {
                return None;
            }
            let scan = Scan::new(&body)?;
            let names = scan.names();
            let free = |c: &str| names.iter().any(|n| n == c);
            let others = ["x", "y", "z"].iter().any(|c| !args.contains(c) && free(c));
            (!others && args.iter().any(|a| free(a))).then_some((name, args, body))
        })
        .collect()
}

/// グラフの行の関数の値 `y(3)`・`@int(x,0,1)(y(x))`・`z(1,2)` を、隠れた名前の呼び出しに
fn values(line: &str, graphs: &[(char, Vec<&'static str>, String)]) -> String {
    let chars: Vec<char> = line.chars().collect();
    let bound = |c: char| ["@forall(", "@exists(", "@unique(", "@int(", "@lim(", "@sum(", "@prod(", "@max(", "@min(", "@sup(", "@inf(", "@diff("].iter().any(|h| {
        line.match_indices(h).any(|(at, _)| {
            let rest = line[at + h.len()..].trim_start();
            rest.starts_with(c) && !rest[1..].starts_with(|n: char| n.is_alphanumeric() || n == '_')
        })
    });
    let mut out = String::new();
    for (k, c) in chars.iter().enumerate() {
        let own = graphs.iter().find(|g| g.0 == *c).filter(|_| single(&chars, k) && !bound(*c));
        let called = own.and_then(|(_, args, _)| {
            let open = (k + 1..chars.len()).find(|j| !matches!(chars[*j], ' ' | '\'')).filter(|j| chars[*j] == '(')?;
            let end = crate::views::matching(&chars, open)?;
            let inner: String = chars[open + 1..end].iter().collect();
            let count = crate::views::split_args(&inner)?.len();
            let names = Scan::new(&inner)?.names();
            let loose = names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") && !bound(n.chars().next().unwrap_or(' ')));
            (!inner.trim().is_empty() && count == args.len() && !loose).then_some(())
        });
        match called {
            Some(()) => out.push_str(&format!("{{{c}{MARK}}}")),
            None => out.push(*c),
        }
    }
    out
}

/// 引数を略した $\int_0^1y\,dx$ の y を、$y(x)$ に。x と y が、どれも x での積分の中にあり、y・z で積分などをしていない行だけ
/// （積分の外に y があれば、y は座標）
fn integrated(line: &str) -> Option<String> {
    const HEAD: &str = "@int(x,";
    if !line.contains(HEAD) || line.contains("(y,") || line.contains("(y)=") || line.contains("@diff") {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let head: Vec<char> = HEAD.chars().collect();
    // 積分の本体
    let bodies: Vec<(usize, usize)> = (0..chars.len())
        .filter(|k| chars[*k..].starts_with(&head))
        .filter_map(|k| {
            let end = crate::views::matching(&chars, k + 4)?;
            let open = (end + 1..chars.len()).find(|j| chars[*j] != ' ').filter(|j| chars[*j] == '(')?;
            Some((open, crate::views::matching(&chars, open)?))
        })
        .collect();
    let mut short = Vec::new();
    for (k, primes, open) in letters(&chars) {
        let inside = bodies.iter().any(|(a, b)| (*a..*b).contains(&k));
        // 積分の頭の x
        let own = chars[k] == 'x' && k >= 5 && chars[k - 5..].starts_with(&head);
        if chars[k] == 'z' || primes > 0 || !inside && !own {
            return None;
        }
        // y(x) と書いた所は、もうその形。y(1-y) は積
        let product = open && chars[k + 1..].iter().filter(|c| **c != ' ').take(3).collect::<String>() != "(x)";
        if chars[k] == 'y' && (!open || product) {
            short.push(k);
        }
    }
    if short.is_empty() {
        return None;
    }
    let mut out = String::new();
    for (k, c) in chars.iter().enumerate() {
        out.push(*c);
        if short.contains(&k) {
            out += "(x)";
        }
    }
    Some(out)
}

/// 引数を略した y のある行を、$y(x)$ と書いた行に（[`integrated`]）。定義の行 $V=\pi\int_0^1y^2dx$ を $V(y)=\dots$ と読む段より先に通す
pub(super) fn spelled(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if rows.first().is_none_or(|r| r.trim() != "0") {
        SHORT.set(false);
    }
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    if !all().any(|l| integrated(l).is_some()) || !graphs(src, params).iter().any(|g| g.0 == 'y') || all().any(|l| moving(l).contains(&'y')) {
        return None;
    }
    let put = |l: &str| integrated(l).unwrap_or_else(|| l.to_string());
    let new = src.lines().map(put).collect::<Vec<_>>().join("\n");
    SHORT.set(rows.iter().any(|r| integrated(r).is_some()) || src.lines().any(|l| integrated(l).is_some() && crate::parser::definition_head(l).is_some_and(|h| rows.iter().any(|r| crate::generic::uses(r, &h.0)))));
    rows.iter_mut().for_each(|r| *r = put(r));
    Some(new)
}

/// グラフの行の値を使う行があれば、書き直した一覧（関数の行を足す）
fn valued(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    if !all().any(|l| l.contains("y(") || l.contains("z(") || l.contains("y (") || l.contains("z (") || l.contains("'(")) {
        return None;
    }
    // 微分方程式の行があれば、y(0)=1 は条件
    let graphs: Vec<_> = graphs(src, params).into_iter().filter(|g| !all().any(|l| moving(l).contains(&g.0))).collect();
    let own = |l: &str| head(l).is_some_and(|(n, args, _)| graphs.iter().any(|g| n == g.0.to_string() && args == g.1));
    let put = |l: &str| if own(l) { l.to_string() } else { values(l, &graphs) };
    let mut new: Vec<String> = src.lines().map(put).collect();
    let read: Vec<String> = rows.iter().map(|r| put(r)).collect();
    let mut hit = false;
    for (name, args, body) in &graphs {
        let hidden = format!("{{{name}{MARK}}}");
        // もう書き直した一覧（関数の行のある一覧）は、そのまま
        let done = src.lines().any(|l| l.starts_with(&format!("{hidden}(")) && l.contains('='));
        if !done && new.iter().chain(&read).any(|l| l.contains(&hidden)) {
            new.push(format!("{hidden}({})={body}", args.join(",")));
            hit = true;
        }
    }
    if !hit {
        return None;
    }
    rows.clone_from_slice(&read);
    Some(new.join("\n"))
}

fn is_edge_row(line: &str) -> bool {
    head(line).is_some_and(|(n, args, _)| n == "e" && args.len() == 2 && args[0] != args[1] && !args.contains(&"e"))
}

/// 式の一覧と、これから読む行を書き直す（当てはまる行が無ければ None）
pub(super) fn rewrite(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if let Some(new) = valued(src, rows, params) {
        return Some(rewrite(&new, rows, params).unwrap_or(new));
    }
    WHOLE.with(|w| w.borrow_mut().clear());
    let known: Vec<(char, String)> = src.lines().map(str::trim).filter(|l| signal(l, params).is_some()).filter_map(head).filter_map(|(n, args, _)| Some((n.chars().next()?, args.first()?.to_string()))).collect();
    if !known.is_empty() && src.lines().chain(rows.iter().map(String::as_str)).any(|l| verified(l, &known).is_some()) {
        let put = |l: &str| verified(l, &known).unwrap_or_else(|| l.to_string());
        let new = src.lines().map(put).collect::<Vec<_>>().join("\n");
        rows.iter_mut().for_each(|r| *r = put(r));
        return Some(rewrite(&new, rows, params).unwrap_or(new));
    }
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    // 呼び出しと読む文字と、引数の数
    let mut names: Vec<(char, usize)> = Vec::new();
    if all().any(is_edge_row) {
        names.push(('e', 2));
    }
    // i(x,y)=… も、虚数単位との積ではない（引数が 1 つなら、ほかの行が i(…) と使うときだけ）
    if let Some(n) = all().filter_map(head).find(|(n, args, _)| *n == "i" && !args.contains(&"i") && args.iter().enumerate().all(|(k, a)| !args[..k].contains(a))).map(|(_, args, _)| args.len()) {
        if n > 1 || all().any(|l| !head(l).is_some_and(|h| h.0 == "i") && calls(l, &[('i', 1)]) != l) {
            names.push(('i', n));
        }
    }
    // 微分方程式の行 `x'=y` があれば、`x(0)=1` は初期値の条件なので、定義の呼び出しにしない
    let flow = |n: char| all().any(|l| moving(l).contains(&n));
    for n in all().filter_map(|l| signal(l, params)).filter_map(|n| n.chars().next()) {
        let used = |l: &str| (l.contains(['∧', '∨', '⊕', '¬']) || !flow(n) || head(l).is_some()) && signal(l, params).is_none() && calls(l, &[(n, 1)]) != l;
        if !names.contains(&(n, 1)) && all().any(used) {
            names.push((n, 1));
        }
    }
    // 右辺に `(p)` のある行だけを、字句に分けて見る
    let bare = |l: &str| {
        head(l).is_some_and(|(_, args, from)| {
            let body: String = l[from..].chars().filter(|c| !c.is_whitespace()).collect();
            args.iter().any(|p| body.contains(&format!("({p})")))
        })
    };
    let passes = all().any(bare);
    if names.is_empty() && !passes {
        return None;
    }
    let pairs: Vec<String> = if passes { all().filter_map(head).filter(|(_, args, _)| args.len() == 2).map(|(n, ..)| crate::views::unwritten(n)).collect() } else { Vec::new() };
    let put = |l: &str| {
        // 範囲つきの x(t)=cos t, 0<=t<=pi は、関数の定義としては式だけ
        let mut out = signal(l, params).and_then(|_| without_range(l)).unwrap_or(l).to_string();
        if !pairs.is_empty() && bare(l) {
            out = components(&out, &pairs).unwrap_or(out);
        }
        if names.is_empty() { out } else { calls(&out, &names) }
    };
    let new = src.lines().map(put).collect::<Vec<_>>().join("\n");
    let own: Vec<String> = rows.iter().map(|r| put(r)).collect();
    if new == src && own.iter().zip(rows.iter()).all(|(a, b)| a == b) {
        return None;
    }
    rows.clone_from_slice(&own);
    Some(new)
}

/// 定義の行の右辺の `φ(p)`（φ は引数が 2 つの関数、p はこの行の引数）を `φ(p_1,p_2)` に
fn components(line: &str, pairs: &[String]) -> Option<String> {
    let (name, args, from) = head(line)?;
    let args: Vec<String> = args.iter().map(|a| crate::views::unwritten(a)).collect();
    let scan = Scan::new(&line[from..])?;
    let mut out = line[..from].to_string();
    let mut done = 0;
    for k in 0..scan.len_tokens() {
        let (Some(Tok::Var(g)), Some(Tok::LParen), Some(Tok::Var(p)), Some(Tok::RParen)) = (scan.tok(k), scan.tok(k + 1), scan.tok(k + 2), scan.tok(k + 3)) else { continue };
        if !pairs.contains(g) || !args.contains(p) || args.contains(g) {
            continue;
        }
        let whole = (crate::views::unwritten(name), args.iter().position(|a| a == p)?);
        WHOLE.with(|w| if !w.borrow().contains(&whole) { w.borrow_mut().push(whole) });
        let p = super::body::written(p);
        out.push_str(&scan.chars(done, scan.start(k + 2)));
        out.push_str(&format!("{p}_1,{p}_2"));
        done = scan.start(k + 3);
    }
    out.push_str(&scan.chars(done, scan.len()));
    (done > 0).then_some(out)
}

/// 独りの字（`names` の文字）の後ろの、引数の数の合う括弧を、隠れた名前の呼び出しに
fn calls(line: &str, names: &[(char, usize)]) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    for (k, c) in chars.iter().enumerate() {
        let count = names.iter().find(|n| n.0 == *c).map(|n| n.1);
        let alone = count.is_some() && single(&chars, k);
        // 導関数 x'(t) も、同じ名前の呼び出し
        let open = (k + 1..chars.len()).find(|j| !matches!(chars[*j], ' ' | '\'')).filter(|j| chars[*j] == '(');
        let fits = |open: usize| {
            let end = crate::views::matching(&chars, open)?;
            let inner: String = chars[open + 1..end].iter().collect();
            (crate::views::split_args(&inner)?.len() == count?).then_some(())
        };
        match open.filter(|_| alone).and_then(fits) {
            Some(()) => out.push_str(&format!("{{{c}{MARK}}}")),
            None => out.push(*c),
        }
    }
    out
}

impl Template {
    /// 2 つの点の間の 0・1 の値の定義か: 引数が 2 つで、どちらも成分か点として使い、式が 0・1 の演算か mod(…, 2)
    fn edge(&self) -> bool {
        if self.states || self.curried() || self.params.len() != 2 || self.slots.iter().any(|s| !s.contains(&true)) {
            return false;
        }
        if self.name == EDGE {
            return true;
        }
        let last = self.body.len_tokens().saturating_sub(1);
        let parity = self.body.tok(0) == Some(&Tok::Func(crate::functions::Func::Mod))
            && self.body.close(1) == Some(last)
            && self.body.arguments(1, last).get(1).is_some_and(|a| a.trim() == "2");
        parity || self.body.outside(|t| matches!(t, Tok::Sym('∧' | '∨' | '⊕' | '¬')))
    }
}

impl World<'_> {
    /// 2 つの点の間の 0・1 の値の定義 `name` を、点 (x, y)・(z, w) で読んだ文と、式の中で p だけに使った関数の、点 (x, y) での文
    pub(super) fn edge(&mut self, name: &str, used: &mut Vec<String>) -> Option<(String, Option<String>)> {
        let t = self.templates.get(name).filter(|t| t.edge())?;
        let locals: Vec<String> = ["x", "y", "z", "w"].map(String::from).to_vec();
        let call = format!("{}((x,y),(z,w))", super::body::written(name));
        // 頂点の値かもしれない関数: φ(p)・φ(p_1,p_2)
        let p = t.params[0].clone();
        let mut inner = None;
        for k in 0..t.body.len_tokens() {
            let (Some(Tok::Var(g)), Some(Tok::LParen)) = (t.body.tok(k), t.body.tok(k + 1)) else { continue };
            let Some(end) = t.body.close(k + 1) else { continue };
            let args: String = t.body.arguments(k + 1, end).join(",").chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
            if args == p {
                inner = Some(format!("{}((x,y))", super::body::written(g)));
            } else if args == format!("{p}_1,{p}_2") {
                inner = Some(format!("{}(x,y)", super::body::written(g)));
            }
            if inner.is_some() {
                break;
            }
        }
        let text = self.text(&call, &locals, used).ok()?;
        if text == call {
            return None;
        }
        let inner = inner.and_then(|t| self.text(&t, &locals, used).ok());
        Some((text, inner))
    }
}

/// 隠れた名前のうち、利用者が書いた e・i・x・y・z（使った定義の名前に数える）
pub(super) fn written_by_user(name: &str) -> Option<&str> {
    name.strip_suffix(MARK).filter(|n| matches!(*n, "e" | "i" | "x" | "y" | "z"))
}
