//! 名前の種類だけを決める行（宣言の行）$f:X\to Y$・「$G$ は群」・「$(X,d)$ は距離空間」・「$X,Y$ は独立」。
//!
//! 下の行の条件として使えているのに、その行には「集合 X の定義がありません」と出ていた。2 つのことをする。
//!
//! 1. [`open`]: 言葉の宣言を、ほかの段がもう読める条件の行に直して渡す（下の表）。宣言から直に決まる主張は、ここで答える
//! 2. [`settled`]: どの段も読まずに誤りになった宣言の行に、何を決めた行と読んだかを答える（[`words`]）。誤りでない行の答えは変えない
//!
//! | 宣言 | 渡し方 |
//! |---|---|
//! | $X,Y$ は独立 | $X\perp Y$（3 つ以上は、まとめての独立 $X\perp Y\perp Z$） |
//! | $G$ は群（$a,b$ の所属を書いていない $(ab)^{-1}=b^{-1}a^{-1}$） | $a,b\in G$ を足す |
//! | $f:X\to Y$ は全単射 | $f$ は全単射 |
//! | $\theta\in(0,\pi)$ | $0<\theta<\pi$ |
//! | 一部の文字に値のある $a,b>0$・$m,n\in\mathbb Z$ | 値が範囲に入っていれば、残りの文字だけの宣言 |
//! | $T:V\to W$ は線型 | [`linear`] が、$T(au+bv)=aT(u)+bT(v)$ と次元の公式を答える |
//! | $f:G\to H$ は準同型 | [`homs`] が、両辺を $f$ の値の並びに開いて比べる |
//! | $i,j\in\mathbb N$ | $i$ を虚数単位でない文字に替えて渡す |
//! | $(X,d)$ は距離空間 | [`metric`] が、距離の 1 次の等式・不等式を答える |
//!
//! $n=3$ の行は、$n\in\mathbb N$ の行があっても $n$ の値を決める行（宣言を条件にして「$n$ についての条件です」と読まない）

use std::cell::RefCell;

use crate::derivatives::{answer, told_ahead, Answer};
use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, Tok};
use crate::views::set_of_sets::{name_of, split};

mod fraction;
mod homs;
mod linear;
mod metric;
mod words;

/// 判定の答え: 種類の文と注
pub(crate) struct Told {
    kind: String,
    notes: Vec<String>,
}

/// 行のほかの一覧と、値の決まった文字
pub(crate) struct Page<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
}

/// 宣言と読める行が誤りになったときの、答えの文と注
pub(crate) type Spare = Option<(String, Vec<String>)>;

thread_local! {
    /// 宣言と読める行の、直した後の文と、誤りになったときの答え
    static SPARE: RefCell<Option<(String, (String, Vec<String>))>> = const { RefCell::new(None) };
}

pub(crate) fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

impl Page<'_> {
    /// 名前 `n` を決める行 `n=…`・`n(x)=…`・`n∼…` があるか
    pub(crate) fn settled(&self, n: &str) -> bool {
        self.lines.iter().any(|l| {
            let t = tight(l);
            if let Some((heads, _)) = t.split_once('∼') {
                return heads.split(',').any(|h| name_of(h).as_deref() == Some(n));
            }
            let Some((head, _)) = t.split_once('=').filter(|(h, r)| !h.contains(['<', '>', '≤', '≥', '≠', '∈', 'は', '→']) && !r.contains("→")) else { return false };
            let head = head.strip_prefix("@arrow").unwrap_or(head);
            let (name, rest) = head.split_once('(').map_or((head, None), |(a, b)| (a.trim_end_matches('_'), b.strip_suffix(')')));
            // f(x)=… は決める行、f(x+y)=…・T(0)=… は条件の行
            name_of(name).as_deref() == Some(n) && rest.is_none_or(|r| r.split(',').all(|a| name_of(a).is_some()) && !t[head.len()..].contains(&format!("{name}(")))
        })
    }

    pub(crate) fn decided(&self, n: &str) -> bool {
        self.params.contains_key(n) || self.settled(n)
    }
}

/// 「主語 は 述語」。「主語 を 述語 とする」も
pub(crate) fn said(line: &str) -> Option<(&str, String)> {
    let t = line.trim().trim_end_matches('。').trim_end();
    let (cut, width) = match (t.find('は'), t.find('を')) {
        (Some(a), Some(b)) if b < a => (b, 'を'.len_utf8()),
        (Some(a), _) => (a, 'は'.len_utf8()),
        (None, Some(b)) => (b, 'を'.len_utf8()),
        (None, None) => return None,
    };
    let mut word = tight(&t[cut + width..]);
    let taken = ["とする", "とおく", "である", "です"].iter().find_map(|w| word.strip_suffix(w)).map(String::from);
    match taken {
        Some(w) => word = w,
        None if t[cut..].starts_with('を') => return None,
        None => {}
    }
    (!word.is_empty() && !t[..cut].trim().is_empty()).then(|| (t[..cut].trim(), word))
}

/// 数の線 ℝ（画面は [-∞,∞] にすることがある）
pub(crate) fn real(t: &str) -> bool {
    matches!(t.trim(), "ℝ" | "[-∞,∞]")
}

/// 名前の並び `X,Y`・「X と Y」
pub(crate) fn names(t: &str) -> Option<Vec<String>> {
    t.replace(['と', '、'], ",").split(',').map(name_of).collect()
}

/// 写像の宣言 $f:X\to Y$ の、名前・両側
pub(crate) fn arrow(t: &str) -> Option<(String, String, String)> {
    let (f, r) = t.split_once(':')?;
    let (x, y) = r.split_once('→')?;
    (!x.trim().is_empty() && !y.trim().is_empty() && !y.contains(['→', '↦', '='])).then(|| Some((name_of(f)?, x.trim().to_string(), y.trim().to_string())))?
}

/// 「X,Y は独立で同分布」
fn same_law(line: &str) -> bool {
    said(line).is_some_and(|(_, w)| w.contains("同分布") || w.contains("同じ分布"))
}

/// 言葉の「独立」
fn independent(line: &str) -> Option<Vec<String>> {
    let (who, word) = said(line)?;
    let word = word.strip_prefix("互いに").unwrap_or(&word);
    let list = names(who)?;
    let capital = list.iter().all(|n| n.starts_with(|c: char| c.is_ascii_uppercase()) && n[1..].bytes().all(|b| b.is_ascii_digit()));
    (capital && list.len() >= 2 && matches!(word, "独立" | "独立な確率変数" | "独立な事象" | "独立な乱数" | "独立な2つの確率変数" | "独立な2つの事象" | "独立で同分布" | "独立同分布" | "独立で同じ分布に従う" | "独立同分布に従う" | "独立で同分布に従う" | "独立同分布な確率変数")).then_some(list)
}

/// 独立の条件の行。事象（確率の記号を使う行）なら、積の確率の等式で
fn apart(list: &[String], events: bool) -> Vec<String> {
    if !events || list.len() == 2 {
        return vec![list.join("⟂")];
    }
    // どの 2 つ以上を選んでも、P(…∩B∩A)=…P(B)P(A)（主張 P(A∩B∩C)=… と同じ文だと、自分の行と見分けられない）
    (1u32..1 << list.len().min(8)).filter(|m| m.count_ones() >= 2).map(|m| {
        let some: Vec<&str> = list.iter().enumerate().rev().filter(|(k, _)| m >> k & 1 == 1).map(|(_, n)| n.as_str()).collect();
        format!("P({})={}", some.join("∩"), some.iter().map(|n| format!("P({n})")).collect::<String>())
    }).collect()
}

/// 「G は群」の、名前
fn group(line: &str) -> Option<String> {
    let (who, word) = said(line)?;
    matches!(word.as_str(), "群" | "有限群" | "アーベル群" | "可換群" | "有限アーベル群" | "巡回群").then(|| name_of(who))?
}

/// 群の元の積と整数の累乗だけの式の文字を集める。ほかの形があれば偽
fn product(e: &Expr, out: &mut Vec<String>) -> bool {
    fn whole(e: &Expr) -> bool {
        match e {
            Expr::Num(v) => v.fract() == 0.0,
            Expr::Var(n) => matches!(n.as_str(), "k" | "m" | "n"),
            Expr::Neg(a) => whole(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => whole(a) && whole(b),
            _ => false,
        }
    }
    match e {
        Expr::Var(n) if n.len() == 1 && "abcdghpqrstuvxyz".contains(n.as_str()) => {
            if !out.contains(n) {
                out.push(n.clone());
            }
            true
        }
        Expr::Const(crate::parser::Constant::E) => true,
        Expr::Bin(BinOp::Mul, a, b) => product(a, out) && product(b, out),
        Expr::Bin(BinOp::Pow, a, k) => product(a, out) && whole(k),
        _ => false,
    }
}

/// 片側が 1 文字だけで、その文字がほかの側に無い（$c=ab$ は、$c$ を決める行）
fn defines(sides: &[Expr], at: usize, n: &str) -> bool {
    !sides.iter().enumerate().any(|(k, e)| {
        let mut all = Vec::new();
        e.collect_vars(&mut all);
        k != at && all.iter().any(|x| x == n)
    })
}

/// 群の元の等式 $(ab)^{-1}=b^{-1}a^{-1}$ の文字
fn word_letters(line: &str) -> Option<Vec<String>> {
    if line.contains(['+', '/', '@', '⟦', '⦃', ';', '\'', '∈', 'は', '{']) {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(line, &[]).ok()? else { return None };
    let mut out = Vec::new();
    (c.rels.iter().all(|r| *r == Rel::Eq) && !c.rels.is_empty() && c.exprs.iter().all(|e| product(e, &mut out)) && !out.is_empty() && !c.exprs.iter().enumerate().any(|(k, e)| matches!(e, Expr::Var(n) if "xyz".contains(n.as_str()) || defines(&c.exprs, k, n))))
        .then_some(out)
}

/// 区間 $\theta\in[0,2\pi]$ の、名前と大小の鎖 $0\le\theta\le2\pi$。1 文字の英字は「選んだ元」（`views/choice.rs`）なので読まない
fn interval(line: &str) -> Option<(String, String)> {
    let (n, set) = line.split_once('∈')?;
    let name = name_of(n)?;
    if name.len() < 2 || name.contains('_') || name.starts_with("vec") || !name.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let set = tight(set);
    let set = set.strip_prefix('(').and_then(|s| s.strip_suffix(')')).filter(|s| s.starts_with(['[', '(']) && s.ends_with([']', ')'])).unwrap_or(&set);
    let (open, close) = (set.chars().next()?, set.chars().last()?);
    if !matches!(open, '[' | '(') || !matches!(close, ']' | ')') {
        return None;
    }
    let ends = split(&set[1..set.len() - 1], |c| c == ',');
    let [lo, hi] = ends.as_slice() else { return None };
    if set.contains(['[', '('].as_slice()) && ends.iter().any(|e| e.contains(['∪', '×', '∈', '∣'])) {
        return None;
    }
    let n = n.trim();
    let below = (!lo.contains('∞')).then(|| format!("{}{}", lo.trim(), if open == '[' { "<=" } else { "<" }));
    let above = (!hi.contains('∞')).then(|| format!("{}{}", if close == ']' { "<=" } else { "<" }, hi.trim()));
    (below.is_some() || above.is_some()).then(|| (name, format!("{}{n}{}", below.unwrap_or_default(), above.unwrap_or_default())))
}

/// 値のある $\theta=1$ の下の $\theta\in[0,2\pi]$ の真偽
fn inside(line: &str, page: &Page) -> Option<Told> {
    let (n, chain) = interval(line)?;
    // スライダーの値か、θ=1 の行（極座標の直線でもある）の値
    let v = match page.params.get(&n) {
        Some(v) => (v.im == 0.0).then_some(v.re)?,
        None => page.lines.iter().filter(|l| valued(l).as_ref() == Some(&n)).find_map(|l| l.split_once('=')?.1.trim().parse().ok())?,
    };
    let Formula::Chain(c) = crate::parser::parse_formula(&chain, &[]).ok()? else { return None };
    let values: Vec<f64> = c.exprs.iter().map(|e| if matches!(e, Expr::Var(x) if *x == n) { Some(v) } else { constant(e) }).collect::<Option<_>>()?;
    let yes = c.rels.iter().enumerate().all(|(k, r)| match r {
        Rel::Lt => values[k] < values[k + 1],
        Rel::Le => values[k] <= values[k + 1],
        _ => false,
    });
    Some(Told { kind: format!("{}（{} = {} のとき）", if yes { "成り立つ（真）" } else { "成り立たない（偽）" }, crate::expand::screen_name(&n), number(v)), notes: Vec::new() })
}

/// 数と π だけの四則の値
fn constant(e: &Expr) -> Option<f64> {
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Neg(a) => -constant(a)?,
        Expr::Bin(BinOp::Add, a, b) => constant(a)? + constant(b)?,
        Expr::Bin(BinOp::Sub, a, b) => constant(a)? - constant(b)?,
        Expr::Bin(BinOp::Mul, a, b) => constant(a)? * constant(b)?,
        Expr::Bin(BinOp::Div, a, b) => constant(a)? / constant(b)?,
        _ => return None,
    })
}

/// 数の種類の宣言 $a,b>0$・$m,n\in\mathbb Z$ を、文字ごとの条件に分けたもの（文字と文）
fn numbers(line: &str) -> Option<Vec<(String, String)>> {
    let t = tight(line);
    let mut out: Vec<(String, String)> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    for part in split(&t, |c| c == ',') {
        if let Some((n, set)) = part.split_once('∈') {
            if !matches!(set, "ℕ" | "ℤ" | "ℚ" | "ℝ") {
                return None;
            }
            waiting.push(n.to_string());
            for w in waiting.drain(..) {
                out.push((name_of(&w)?, format!("{w}∈{set}")));
            }
            continue;
        }
        let Some(at) = part.find(['<', '>', '≤', '≥', '≠']) else {
            waiting.push(part.to_string());
            continue;
        };
        let rest = part[at..].trim_start_matches(['<', '>', '≤', '≥', '≠', '=']);
        if !waiting.is_empty() || rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-')) {
            return None;
        }
        out.push((name_of(&part[..at])?, part.to_string()));
    }
    let letter = |n: &String| n.len() == 1 && !"xyzwei".contains(n.as_str()) || crate::parser::is_greek_letter(n) && n != "pi";
    (waiting.is_empty() && !out.is_empty() && out.iter().all(|(n, _)| letter(n))).then_some(out)
}

/// 値 `v` が、文字の条件 `t`（`a>0`・`m∈ℤ`）を満たすか
fn fits(t: &str, v: num_complex::Complex64) -> Option<bool> {
    if v.im != 0.0 {
        return Some(false);
    }
    let v = v.re;
    if let Some((_, set)) = t.split_once('∈') {
        return match set {
            "ℝ" => Some(true),
            "ℤ" => Some(v.fract() == 0.0),
            "ℕ" => (v != 0.0).then_some(v.fract() == 0.0 && v > 0.0),
            _ => None,
        };
    }
    let at = t.find(['<', '>', '≤', '≥', '≠'])?;
    let body = &t[at..];
    let rest = body.trim_start_matches(['<', '>', '≤', '≥', '≠', '=']);
    let c: f64 = rest.parse().ok()?;
    Some(match &body[..body.len() - rest.len()] {
        ">" => v > c,
        "<" => v < c,
        ">=" | "≥" => v >= c,
        "<=" | "≤" => v <= c,
        "≠" => v != c,
        _ => return None,
    })
}

/// 一部の文字に値のある $a,b>0$ の、値の無い文字だけの宣言。全部に値がある・どれにも無い・値が範囲の外なら None
fn rest_of(line: &str, params: &Params) -> Option<(Vec<String>, Vec<(String, String, f64, bool)>)> {
    if !line.contains(',') {
        return None;
    }
    let list = numbers(line)?;
    let mut left = Vec::new();
    let mut valued = Vec::new();
    for (n, t) in list {
        match params.get(&n) {
            Some(v) => valued.push((n, t.clone(), v.re, fits(&t, *v)?)),
            None => left.push(t),
        }
    }
    (!left.is_empty() && !valued.is_empty()).then_some((left, valued))
}

/// 一部の文字に値のある宣言の行そのものの答え
fn partly(line: &str, params: &Params) -> Option<Told> {
    let (left, valued) = rest_of(line, params)?;
    let shown = |t: &str| words::pretty(t);
    let value = |n: &str, v: f64| format!("{} = {}", crate::expand::screen_name(n), number(v));
    if let Some((n, t, v, _)) = valued.iter().find(|x| !x.3) {
        return Some(Told { kind: format!("成り立たない（偽）。{} は {} を満たしません", value(n, *v), shown(t)), notes: Vec::new() });
    }
    let kept: Vec<String> = valued.iter().map(|(n, t, v, _)| format!("{} は {} を満たします", value(n, *v), shown(t))).collect();
    Some(Told { kind: format!("{}{}", left.iter().map(|t| shown(t)).collect::<Vec<_>>().join("、"), words::ROLE), notes: kept })
}

/// 値を決める行 $n=3$ の文字
fn valued(line: &str) -> Option<String> {
    let (n, v) = line.split_once('=')?;
    let v = v.trim();
    (!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-')) && v.parse::<f64>().is_ok()).then(|| name_of(n))?
}

/// 文字の種類だけを決める行 $n\in\mathbb N$・$p$ は素数 の、文字
fn kinds(line: &str) -> Option<String> {
    let t = tight(line);
    if let Some(n) = t.strip_prefix("isprime(").and_then(|r| r.strip_suffix(")=1")) {
        return name_of(n);
    }
    let list = numbers(&t)?;
    let [(n, t)] = list.as_slice() else { return None };
    t.contains('∈').then(|| n.clone())
}

/// 「G は群, a,b∈G」を、種類の行と所属の行に
fn with_members(l: &str) -> Option<(String, String)> {
    let (head, rest) = l.split_once(',')?;
    let (names, set) = rest.split_once('∈')?;
    let g = group(head)?;
    (names_plain(names) && name_of(set).as_deref() == Some(&g)).then(|| (head.trim().to_string(), rest.trim().to_string()))
}

fn names_plain(t: &str) -> bool {
    names(t).is_some_and(|v| v.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())))
}

/// $i,j\in\mathbb N$ の下の行の $i$ を、使っていない文字に替えた一覧と行
fn index_i(src: &str, own: &str) -> Option<(String, String, String)> {
    let listed = |l: &str| {
        let t = tight(l);
        t.split_once('∈').is_some_and(|(n, s)| matches!(s, "ℕ" | "ℤ") && n.split(',').any(|x| x == "i") && n.split(',').all(|x| x.len() == 1))
    };
    if !src.lines().any(|l| listed(l) && l.trim() != own) || listed(own) || own.contains(['は', '→', '⦃']) {
        return None;
    }
    let used = |t: &str| {
        let s = Scan::new(t)?;
        (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(Constant::I))).then_some(())
    };
    used(own)?;
    let free = ["r", "q", "h", "u", "v"].into_iter().find(|n| !src.lines().chain([own]).any(|l| crate::generic::uses(l, n)))?;
    let put = |t: &str| -> String {
        let Some(s) = Scan::new(t) else { return t.to_string() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.tok(k) == Some(&Tok::Const(Constant::I)) {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(free);
                from = s.end(k);
            }
        }
        out.push_str(&s.chars(from, t.chars().count()));
        out
    };
    Some((src.lines().map(put).collect::<Vec<_>>().join("\n"), put(own), free.to_string()))
}

/// 一覧の行 `l` を、主張 `own` に渡す形に。変わらなければ None
fn given(l: &str, own: &str, page: &Page) -> Option<Vec<String>> {
    if let Some((kind, rest)) = with_members(l) {
        return Some(vec![kind, rest]);
    }
    if l.contains('は') || l.contains('を') {
        if let Some(list) = independent(l) {
            let free = !list.iter().any(|n| page.decided(n));
            let events = own.contains("P(") || own.contains("@prob(");
            let mut rows = apart(&list, events);
            // 同じ分布なら、平均と分散も等しい
            if same_law(l) {
                rows.extend(list.windows(2).flat_map(|w| ["E", "V"].map(|h| format!("{h}[{}]={h}[{}]", w[0], w[1]))));
            }
            return free.then_some(rows);
        }
        let (who, word) = said(l)?;
        if let Some((_, x, y)) = arrow(who) {
            let head = |t: &str| t.split(':').next().unwrap_or(t).trim().to_string();
            let side = |t: &str| real(t) || name_of(t).is_some_and(|n| !page.decided(&n));
            let free = side(&x) && side(&y);
            let word = word.trim_end_matches("写像").trim_end_matches('な').trim_end_matches('の');
            return match word {
                "単射" | "全射" | "全単射" if free => Some(vec![format!("{} は{word}", head(who))]),
                "" | "準同型" if free => Some(vec![format!("{}:{x}→{y}", head(who))]),
                _ => None,
            };
        }
        // 「を…とする」は「は」に
        return l.contains('を').then(|| vec![format!("{who} は{word}")]);
    }
    if let Some((left, all)) = rest_of(l, page.params) {
        return all.iter().all(|v| v.3).then_some(left);
    }
    if let Some((_, chain)) = interval(l).filter(|(n, _)| !page.decided(n)) {
        return Some(vec![chain]);
    }
    // a∈ℝ, a≠0 は 1 つずつの行に（画面の a,b>0 は、もう 1 つずつに分かれて読まれる）
    let list = numbers(l)?;
    let mixed = list.iter().any(|(_, t)| t.contains('∈')) && list.iter().any(|(_, t)| !t.contains('∈'));
    mixed.then(|| list.into_iter().map(|(_, t)| t).collect())
}

/// 画面の数
pub(crate) fn number(v: f64) -> String {
    format!("{v}").replace('-', "−")
}

/// 行を答えに替える
fn settle(row: &mut String, told: Told) {
    let t = answer(Answer { kind: told.kind, latex: String::new() });
    told_ahead(&t, told.notes);
    *row = t;
}

/// 宣言の言葉か記号がありそうな行か（ほとんどの行は、ここで終わる）
fn likely(l: &str) -> bool {
    l.contains(['は', 'を', '→', '∈', '⟂', '∼', '⊂', '⊆']) || l.contains("{Omega}") || l.contains("isprime") || l.contains(',') && l.contains(['<', '>', '≤', '≥', '≠'])
}

/// 一覧 `src` の宣言の行を、ほかの段が読む形に直す。これから読む行が、宣言から直に決まれば答えに替える。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> (Option<String>, Spare) {
    if rows.len() != 1 || !likely(&rows[0]) && !src.lines().any(likely) {
        return (None, None);
    }
    let mut spare = None;
    let src = opened(src, &mut rows[0], params, &mut spare);
    (src, spare)
}

fn opened(src: &str, row: &mut String, params: &Params, kept: &mut Spare) -> Option<String> {
    let own = row.trim().to_string();
    let page = Page { lines: src.lines().map(str::trim).filter(|l| !l.is_empty() && *l != own).collect(), params };
    // n=3 は、n∈ℕ の下でも値を決める行
    if let Some(n) = valued(&own) {
        let kept: Vec<&str> = src.lines().filter(|l| kinds(l).is_none_or(|k| k != n)).collect();
        return (kept.len() < src.lines().count()).then(|| kept.join("\n"));
    }
    // f(x)=x^2 の下の「f:ℝ→ℝ は単射」は、写像の宣言と、性質の行
    if let Some((f, word)) = said(&own).and_then(|(who, word)| Some((arrow(who).filter(|(_, x, y)| real(x) && real(y))?.0, word))).filter(|(f, w)| page.settled(f) && matches!(w.as_str(), "単射" | "全射" | "全単射" | "連続")) {
        let head = own.split(':').next().unwrap_or(&f).trim().to_string();
        *row = format!("{head} は{word}");
        return Some(format!("@mapdecl({head};1;1)\n{}", page.lines.join("\n")));
    }
    if let Some((read, mine, to)) = index_i(src, &own) {
        told_ahead(&mine, vec![format!("i は、上の行で決めた整数の文字と読みました（答えの中では {to}）")]);
        *row = mine;
        return Some(read);
    }
    if let Some(told) = inside(&own, &page) {
        settle(row, told);
        return None;
    }
    let spare = words::describe(&own, &page);
    if let Some(told) = partly(&own, params).or_else(|| words::before(&own, &page)) {
        settle(row, told);
        return None;
    }
    if let Some(list) = independent(&own).filter(|l| !l.iter().any(|n| page.decided(n))) {
        settle(row, Told { kind: format!("{} は独立{}{}", list.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"), if same_law(&own) { "で同じ分布" } else { "" }, words::ROLE), notes: Vec::new() });
        return None;
    }
    if let Some(told) = linear::read(&own, &page).or_else(|| metric::read(&own, &page)).or_else(|| homs::read(&own, &page)) {
        settle(row, told);
        return None;
    }
    let mut changed = false;
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines() {
        match (l.trim() != own).then(|| given(l, &own, &page)).flatten() {
            Some(read) => {
                changed = true;
                lines.extend(read);
            }
            None => lines.push(l.to_string()),
        }
    }
    // 「G は群」の下の、所属を書いていない元
    let groups: Vec<String> = page.lines.iter().filter_map(|l| group(l)).collect();
    if let [g] = groups.as_slice() {
        let others = page.lines.iter().any(|l| l.contains('∈') || said(l).is_some_and(|(_, w)| w.ends_with('環') || w.ends_with('体')));
        if let Some(mut letters) = word_letters(&own).filter(|_| !others && !page.decided(g)) {
            page.lines.iter().filter_map(|l| word_letters(l)).flatten().for_each(|n| if !letters.contains(&n) { letters.push(n) });
            if !letters.iter().any(|n| page.decided(n)) {
                // 主張より上に置く
                lines.insert(0, format!("{}∈{g}", letters.join(",")));
                changed = true;
            }
        }
    }
    if let Some(t) = spare {
        *kept = Some((answer(Answer { kind: t.kind, latex: String::new() }), t.notes));
    }
    changed.then(|| lines.join("\n"))
}

/// 一覧を入れた後に、直した後の行の文と、誤りになったときの答えを覚える
pub(crate) fn remember(read: Option<&String>, spare: Spare) {
    SPARE.with(|s| *s.borrow_mut() = read.map(|r| r.trim().to_string()).zip(spare));
}

/// 宣言の答えに替えてよい誤りか。中身を決めた名前なら、言葉を読めなかっただけの誤りのときだけ（「A は 2×3 の行列」などは、そのまま言う）
pub(crate) fn replaces(spare: &(String, Vec<String>), error: &str) -> bool {
    !spare.1.iter().any(|n| n.contains(words::UNCHECKED)) || ["変数 '", "条件には、", "式の中では使えません", "だけの行は描けません", "余分な文字", "決まっていません", "定義がありません", "定義されていません"].iter().any(|w| error.contains(w))
}

/// 描く所で誤りになった宣言の行を、何を決めた行かの答えに
pub(crate) fn kept(source: &str) -> Spare {
    SPARE.with(|s| s.borrow().clone()).filter(|(own, _)| own == source.trim()).map(|s| s.1)
}

/// [`kept`] の答えを行にする
pub(crate) fn settled(read: Result<Plot, String>, spare: Spare, source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(spare) = spare.filter(|s| s.0 == source.trim() || read.as_ref().err().is_some_and(|e| replaces(s, e))) else { return read };
    let (told, notes) = spare;
    // 一覧を入れる所で誤りになった行は、もう答えの文に替えてある
    let read = if source.trim() == told {
        read
    } else {
        crate::expand::clear_kind();
        crate::expand::clear_notes();
        crate::equation::compile_one(&told, params, space)
    };
    notes.iter().for_each(|n| crate::expand::add_note(n));
    read
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_split() {
        assert_eq!(said("G は群"), Some(("G", "群".into())));
        assert_eq!(said("X,Y を独立な確率変数とする"), Some(("X,Y", "独立な確率変数".into())));
        assert_eq!(said("G を見る"), None);
        assert_eq!(independent("X と Y は互いに独立"), Some(vec!["X".into(), "Y".into()]));
        assert_eq!(independent("v,w は独立"), None);
    }

    #[test]
    fn letters_of_group_words() {
        assert_eq!(word_letters("(ab)^(-1)=b^(-1)a^(-1)"), Some(vec!["a".into(), "b".into()]));
        assert_eq!(word_letters("(a+b)^(2)=a^(2)+b^(2)"), None);
        assert_eq!(word_letters("2a=a"), None);
        assert_eq!(word_letters("y=x^(2)"), None);
        assert_eq!(word_letters("c=ab"), None);
        assert_eq!(word_letters("ab=a"), Some(vec!["a".into(), "b".into()]));
    }

    #[test]
    fn numbers_are_split() {
        let show = |t: &str| numbers(t).map(|v| v.into_iter().map(|x| x.1).collect::<Vec<_>>().join(" "));
        assert_eq!(show("m,n∈ℤ").as_deref(), Some("m∈ℤ n∈ℤ"));
        assert_eq!(show("a>0,b>0").as_deref(), Some("a>0 b>0"));
        assert_eq!(show("a∈ℝ, a≠0").as_deref(), Some("a∈ℝ a≠0"));
        assert_eq!(show("x∈ℝ"), None);
        assert_eq!(show("a>b"), None);
    }

    #[test]
    fn intervals_are_chains() {
        assert_eq!(interval("{theta}∈[0,2pi]").map(|x| x.1).as_deref(), Some("0<={theta}<=2pi"));
        assert_eq!(interval("{theta}∈((0,pi))").map(|x| x.1).as_deref(), Some("0<{theta}<pi"));
        assert_eq!(interval("a∈((0,1))"), None);
    }
}
