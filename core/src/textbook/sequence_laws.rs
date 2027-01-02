//! 決めていない数列の定理の文: $a_n\to\alpha,\ b_n\to\beta\Rightarrow a_n+b_n\to\alpha+\beta$・$\sum|a_n|<\infty\Rightarrow\sum a_n$ は収束・
//! $\limsup(a_n+b_n)\le\limsup a_n+\limsup b_n$・$a_n\to\alpha\Leftrightarrow\forall\varepsilon>0\,\exists N\,\forall n\ge N\,|a_n-\alpha|<\varepsilon$。
//!
//! 1. 文を部品（番号の全部での不等式・極限や級数の値の比べ・「収束」などの言葉）に分ける（[`Atom`]）
//! 2. 反例: 決まった数列（$\frac{(-1)^n}{\sqrt n}$ など）を入れて、条件が成り立ち結論が成り立たないものを探す（[`trial`]）。
//!    極限と収束は、項の大きさ $r^nn^p(\ln n)^q$ の計算で決める（[`germ`]）
//! 3. 証明: 極限の四則・はさみうち・チェザロ平均・級数の判定・上極限の劣加法性から示す（[`proof`]）
//!
//! 反例が見つかれば偽、示せれば真。どちらでもなければ「決められません」。矢印の無い行は、数列を決める条件かもしれないので、
//! 両辺に同じ数列のある行だけを読む。上の行の条件（$a_n\to\alpha$）も使う

mod finite;
mod germ;
mod limits_above;
mod proof;
mod trial;

pub(super) use proof::form;

/// $\lim a_n\lim b_n$・$\int f\int g$ は、2 つ目が 1 つ目の中身に入って読まれる。2 つ目が 1 つ目の変数を使わなければ、外に出す
pub(super) fn unnested(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        if !matches!(op.as_str(), "lim" | "sum" | "int") {
            return None;
        }
        let body = unnested(body);
        let Expr::Bin(BinOp::Mul, a, b) = &body else { return Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(body) }) };
        let own = |body: Expr| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(body) };
        let apart = matches!(&**b, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "sum" | "int")) && !b.uses_var(var);
        Some(if apart { Expr::Bin(BinOp::Mul, Box::new(own((**a).clone())), b.clone()) } else { own(body) })
    })
}

/// $\lim_{n\to\infty}\sum_{k=1}^na_k$ は、無限級数
fn endless_sums(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let (Expr::Binder { op: inner, var: k, args: ends, body: term }, "lim", 1) = (&**body, op.as_str(), args.len()) else { return None };
        let fits = inner == "sum" && ends.len() == 2 && !ends[0].uses_var(var) && !term.uses_var(var) && trial::linear(&ends[1], var).is_some_and(|l| l.0 > 0);
        fits.then(|| Expr::Binder { op: inner.clone(), var: k.clone(), args: vec![ends[0].clone(), args[0].clone()], body: term.clone() })
    })
}

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::{BinOp, Expr, Rel};
use crate::views::set_of_sets::{bare, matching, outside, split};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Word {
    /// 数列が収束・有界・上に有界・下に有界・単調増加・単調減少
    Converges,
    Bounded,
    Above,
    Below,
    Up,
    Down,
    /// 級数が収束・絶対収束・条件収束
    Sum,
    Absolute,
    Conditional,
}

/// 文の部品。番号 `Some(n)` は「どの番号でも」
#[derive(Debug, Clone, PartialEq)]
enum Atom {
    Chain(Vec<Expr>, Vec<Rel>, Option<String>),
    Differ(Expr, Expr, Option<String>),
    Said(Expr, String, Word),
    Not(Box<Atom>),
    /// 値が 0 に近い番号が、いくらでも先にある
    Frequent(Expr, String),
    /// ある番号から先はずっと 0
    Finally(Expr, String),
}

const SERIES: [(&str, Word, bool); 8] = [
    ("絶対収束しない", Word::Absolute, false),
    ("絶対収束", Word::Absolute, true),
    ("条件収束しない", Word::Conditional, false),
    ("条件収束", Word::Conditional, true),
    ("収束しない", Word::Sum, false),
    ("収束", Word::Sum, true),
    ("発散しない", Word::Sum, true),
    ("発散", Word::Sum, false),
];
const WORDS: [(&str, Word, bool); 13] = [
    ("収束しない", Word::Converges, false),
    ("収束", Word::Converges, true),
    ("発散", Word::Converges, false),
    ("上に有界でない", Word::Above, false),
    ("上に有界", Word::Above, true),
    ("下に有界でない", Word::Below, false),
    ("下に有界", Word::Below, true),
    ("有界でない", Word::Bounded, false),
    ("有界", Word::Bounded, true),
    ("単調非減少", Word::Up, true),
    ("単調増加", Word::Up, true),
    ("単調非増加", Word::Down, true),
    ("単調減少", Word::Down, true),
];

fn negated(a: Atom, truth: bool) -> Atom {
    if truth { a } else { Atom::Not(Box::new(a)) }
}

/// 括弧の中を通して、`a_1+a_2+…+a_(n)` を和の記号に
fn summed(text: &str) -> Option<String> {
    let mut out = text.to_string();
    for _ in 0..4 {
        let Some(at) = out.find('…') else { return Some(out) };
        // 始まりは、開いた括弧か行の頭
        let mut depth = 0i32;
        let from = out[..at].char_indices().rev().find_map(|(k, c)| {
            match c {
                ')' => depth += 1,
                '(' => depth -= 1,
                _ => {}
            }
            (depth < 0).then_some(k + 1)
        });
        let from = from.unwrap_or(0);
        let head: Vec<&str> = out[from..at].split('+').map(str::trim).collect();
        let [first, second, rest @ .., ""] = head.as_slice() else { return None };
        if !rest.is_empty() && rest.len() > 1 || !first.contains("_1") || *second != first.replace("_1", "_2") {
            return None;
        }
        let tail = out[at + '…'.len_utf8()..].trim_start().strip_prefix('+')?;
        let end = outside(tail, |c| "+-)=<>≤≥,".contains(c)).first().map_or_else(|| {
            // 深さ 0 の閉じ括弧
            let mut depth = 0i32;
            tail.char_indices().find_map(|(k, c)| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                (depth < 0).then_some(k)
            }).unwrap_or(tail.len())
        }, |x| x.0);
        let last = tail[..end].trim();
        let (left, right) = first.split_once("_1")?;
        let index = last.strip_prefix(left)?.strip_prefix("_(")?;
        let close = matching(&format!("({index}"))? - 1;
        let (index, after) = (&index[..close], &index[close + 1..]);
        if after != right.replace("_1", &format!("_({index})")) {
            return None;
        }
        let v = if crate::generic::uses(index, "k") || crate::generic::uses(first, "k") { "j" } else { "k" };
        let new = format!("@sum({v},1,{index}) ({})", first.replace("_1", &format!("_({v})")));
        let whole = out.len() - (tail.len() - end);
        out = format!("{}{new}{}", &out[..from], &out[whole..]);
    }
    None
}

/// 辺 1 つの式。上極限は `@lim(n,∞,1)`、下極限は `@lim(n,∞,-1)` として読む
fn side(text: &str) -> Option<Expr> {
    let mut t = summed(text)?;
    for (w, s) in [("@limsup(", "1"), ("@liminf(", "-1")] {
        while let Some(at) = t.find(w) {
            let open = at + w.len() - 1;
            let end = open + matching(&t[open..])?;
            t = format!("{}@lim({},{s}){}", &t[..at], &t[open + 1..end], &t[end + 1..]);
        }
    }
    for w in ["@choicesup(", "@choiceinf("] {
        t = ["∈ℕ)", "∈ℤ∩[1,∞))"].iter().fold(t, |t, s| if t.contains(w) { t.replace(s, ")") } else { t });
    }
    let e = crate::parser::parse(t.trim()).ok()?;
    // a_1 と a1 は、1 番の項
    let named = |v: &str| -> Option<Expr> {
        let (a, k) = v.split_once('_').or_else(|| crate::expand::split_subscript(v))?;
        Some(Expr::Index { name: a.into(), index: Box::new(Expr::Num(k.parse().ok()?)) })
    };
    Some(endless_sums(&unnested(&e.rewrite(&|x| if let Expr::Var(v) = x { named(v) } else { None }))))
}

/// 番号に使う文字か
fn counts(n: &str) -> bool {
    matches!(n, "i" | "j" | "k" | "l" | "m" | "n")
}

/// 束縛されずに残る番号の文字（2 つ以上なら Err）
fn running(es: &[&Expr]) -> Result<Option<String>, ()> {
    let mut all = Vec::new();
    es.iter().for_each(|e| e.collect_vars(&mut all));
    all.retain(|v| counts(v) && es.iter().any(|e| e.uses_var(v)));
    all.sort();
    all.dedup();
    match all.as_slice() {
        [] => Ok(None),
        [n] => Ok(Some(n.clone())),
        _ => Err(()),
    }
}

/// 量化の頭 (∃ か, 文字, 範囲)
fn heads(text: &str) -> (Vec<(bool, String, String)>, &str) {
    let (mut out, mut rest) = (Vec::new(), text.trim());
    loop {
        let Some((exists, r)) = rest.strip_prefix("@forall").map(|r| (false, r)).or_else(|| rest.strip_prefix("@exists").map(|r| (true, r))) else { return (out, rest) };
        let Some(end) = matching(r).filter(|_| r.starts_with('(')) else { return (out, rest) };
        let inside = &r[1..end];
        let (v, set) = inside.split_once('∈').unwrap_or((inside, ""));
        out.push((exists, crate::views::unwritten(v.trim()).to_string(), set.replace(' ', "")));
        rest = r[end + 1..].trim_start();
    }
}

/// $\varepsilon$–$N$ の文
fn by_definition(text: &str) -> Option<Atom> {
    let (q, body) = heads(text);
    let eps = |v: &str| matches!(v, "varepsilon" | "epsilon");
    let mut body = bare(body);
    // (n≥N ⇒ …)
    let mut shape: Vec<(bool, char, String)> = Vec::new();
    let mut guarded = false;
    let big = q.iter().map(|h| &h.1).find(|v| matches!(v.as_str(), "N" | "M" | "n_0"))?.clone();
    if let [cond, then] = split(body, |c| c == '⇒').as_slice() {
        let c: String = cond.split_whitespace().collect();
        let n = c.strip_suffix(&format!(">={big}")).or_else(|| c.strip_suffix(&format!(">{big}")))?;
        if !counts(n) {
            return None;
        }
        guarded = true;
        if !q.iter().any(|h| h.1 == n) {
            shape.push((false, 'n', n.to_string()));
        }
        body = bare(then);
    }
    let mut kinds: Vec<(bool, char, String)> = Vec::new();
    for (exists, v, set) in &q {
        if eps(v) {
            (set == "(0,∞)").then_some(())?;
            kinds.push((*exists, 'e', v.clone()));
        } else if *v == big {
            kinds.push((*exists, 'N', v.clone()));
        } else if counts(v) {
            let tail = set.contains(&format!("[{big},∞)")) || set.contains(&format!("({big},∞)"));
            (tail || guarded && !exists).then_some(())?;
            kinds.push((*exists, 'n', v.clone()));
        } else {
            return None;
        }
    }
    kinds.extend(shape);
    let order: String = kinds.iter().map(|k| k.1).collect();
    let signs: String = kinds.iter().map(|k| if k.0 { '∃' } else { '∀' }).collect();
    let at = outside(body, |c| "<>≤≥".contains(c));
    let [(at, sign)] = at.as_slice() else { return None };
    let wide = body[at + sign.len_utf8()..].trim_start_matches('=').trim();
    let (gap, bound) = (side(&body[..*at])?, side(wide)?);
    // 右辺は、ε の正の数倍
    let scale = bound.substitute(&|v: &str| eps(v).then_some(Expr::Num(1.0)));
    let mut free = Vec::new();
    scale.collect_vars(&mut free);
    let double = bound.substitute(&|v: &str| eps(v).then_some(Expr::Num(2.0)));
    let known = trial::Given { sequences: vec![], letters: vec![] };
    let two = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0)), Box::new(scale.clone()));
    if !free.is_empty() || known.holds(&Atom::Chain(vec![Expr::Num(0.0), scale], vec![Rel::Lt], None)) != Some(true) || known.holds(&Atom::Chain(vec![double, two], vec![Rel::Eq], None)) != Some(true) {
        return None;
    }
    let Expr::Call(crate::functions::Func::Abs, inner) = gap else { return None };
    let n = kinds.iter().filter(|k| k.1 == 'n').map(|k| k.2.clone()).collect::<Vec<_>>();
    // コーシー列
    if let [m, n] = n.as_slice() {
        let small = matches!(sign, '<' | '≤');
        let Expr::Bin(BinOp::Sub, first, b) = &inner[0] else { return None };
        let as_n = first.substitute(&|v: &str| (v == m).then(|| Expr::Var(n.clone())));
        let as_m = first.substitute(&|v: &str| (v == n).then(|| Expr::Var(m.clone())));
        return (small && order == "eNnn" && signs == "∀∃∀∀" && (as_n == **b || as_m == **b)).then(|| Atom::Said(if as_n == **b { (**b).clone() } else { (**first).clone() }, n.clone(), Word::Converges));
    }
    let [n] = n.as_slice() else { return None };
    let e = inner[0].clone();
    let limit = || Atom::Chain(vec![Expr::Binder { op: "lim".into(), var: n.clone(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(e.clone()) }, Expr::Num(0.0)], vec![Rel::Eq], None);
    match (order.as_str(), signs.as_str(), matches!(sign, '<' | '≤')) {
        ("eNn", "∀∃∀", true) => Some(limit()),
        ("eNn", "∃∀∃", false) => Some(Atom::Not(Box::new(limit()))),
        ("Nen" | "Nne", "∃∀∀", true) => Some(Atom::Finally(e.clone(), n.clone())),
        ("eNn" | "Nen", "∀∀∃", true) => Some(Atom::Frequent(e.clone(), n.clone())),
        _ => None,
    }
}

fn atom(text: &str) -> Option<Atom> {
    let t = bare(text.trim());
    if let Some(r) = t.strip_prefix('¬') {
        return atom(r).map(|a| Atom::Not(Box::new(a)));
    }
    // 矢印 1 つだけの行 a_n → α
    if let Some(r) = t.strip_prefix("@tends(").and_then(|r| r.strip_suffix(')')) {
        let [e, to] = <[&str; 2]>::try_from(split(r, |c| c == ',')).ok()?;
        return atom(&format!("@lim(n,∞) {e}={to}"));
    }
    if t.starts_with("@forall") || t.starts_with("@exists") {
        if let Some(a) = by_definition(t) {
            return Some(a);
        }
        let (q, body) = heads(t);
        let whole = |h: &(bool, String, String)| !h.0 && counts(&h.1) && matches!(h.2.as_str(), "" | "ℕ" | "ℤ∩[1,∞)");
        return match q.as_slice() {
            [h] if whole(h) => atom(body),
            // ∃M ∀n |a_n| ≤ M
            [(true, m, set), h] if whole(h) && matches!(set.as_str(), "" | "ℝ" | "(0,∞)") => {
                let Atom::Chain(es, rels, Some(n)) = atom(body)? else { return None };
                let ([a, b], [r]) = (es.as_slice(), rels.as_slice()) else { return None };
                let bound = |e: &Expr| matches!(e, Expr::Var(v) if v == m);
                match (bound(a), bound(b), a) {
                    (false, true, Expr::Call(crate::functions::Func::Abs, v)) if matches!(r, Rel::Lt | Rel::Le) => Some(Atom::Said(v[0].clone(), n, Word::Bounded)),
                    (false, true, _) if set != "(0,∞)" && matches!(r, Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge) => Some(Atom::Said(a.clone(), n, if matches!(r, Rel::Lt | Rel::Le) { Word::Above } else { Word::Below })),
                    _ => None,
                }
            }
            _ => None,
        };
    }
    if let Some(at) = outside(t, |c| c == 'は' || c == 'が').last().map(|x| x.0) {
        let word = t[at + 'は'.len_utf8()..].trim().trim_end_matches("である").trim_end_matches("する").trim_end_matches("数列").trim_end_matches("な").trim();
        let mut head = t[..at].trim();
        head = head.strip_prefix("数列").or_else(|| head.strip_prefix("級数")).unwrap_or(head).trim();
        for (open, close) in [("@fracpart(", ")"), ("⦃", "⦄"), ("(", ")")] {
            if let Some(r) = head.strip_prefix(open).and_then(|r| r.strip_suffix(close)).filter(|r| !r.contains(open)) {
                head = r.trim();
            }
        }
        let e = side(head)?;
        if let Expr::Binder { op, var, body, .. } = &e {
            if op == "sum" && trial::endless(&e) {
                let (_, w, truth) = SERIES.iter().find(|w| w.0 == word)?;
                return Some(negated(Atom::Said((**body).clone(), var.clone(), *w), *truth));
            }
        }
        let (_, w, truth) = WORDS.iter().find(|w| w.0 == word)?;
        let n = running(&[&e]).ok()??;
        return Some(negated(Atom::Said(e, n, *w), *truth));
    }
    // a_n ∼ b_n は、比が 1 に近づく
    if let [(at, '∼')] = outside(t, |c| "∼=<>≤≥≠".contains(c)).as_slice() {
        let (a, b) = (side(&t[..*at])?, side(&t[at + '∼'.len_utf8()..])?);
        let n = running(&[&a, &b]).ok()??;
        // X_k ∼ N(0, 1) は分布
        if !a.uses_var(&n) || !b.uses_var(&n) {
            return None;
        }
        let ratio = Expr::Bin(BinOp::Div, Box::new(a), Box::new(b));
        return Some(Atom::Chain(vec![Expr::Binder { op: "lim".into(), var: n, args: vec![Expr::Num(f64::INFINITY)], body: Box::new(ratio) }, Expr::Num(1.0)], vec![Rel::Eq], None));
    }
    // 比べの鎖
    let signs = outside(t, |c| "=<>≤≥≠".contains(c));
    let (mut es, mut rels, mut from) = (Vec::new(), Vec::new(), 0);
    let mut differ = false;
    let mut skip = usize::MAX;
    for (at, c) in signs {
        if at == skip {
            continue;
        }
        es.push(side(&t[from..at])?);
        from = at + c.len_utf8();
        let wide = t[from..].starts_with('=') && matches!(c, '<' | '>');
        if wide {
            skip = from;
            from += 1;
        }
        rels.push(match (c, wide) {
            ('=', _) => Rel::Eq,
            ('<', false) => Rel::Lt,
            ('<', true) | ('≤', _) => Rel::Le,
            ('>', false) => Rel::Gt,
            ('>', true) | ('≥', _) => Rel::Ge,
            _ => {
                differ = true;
                Rel::Eq
            }
        });
    }
    if rels.is_empty() {
        return None;
    }
    es.push(side(&t[from..])?);
    let n = running(&es.iter().collect::<Vec<_>>()).ok()?;
    if differ {
        let [a, b] = <[Expr; 2]>::try_from(es).ok()?;
        return Some(Atom::Differ(a, b, n));
    }
    // Σ a_n < ∞ は収束
    if let ([Expr::Binder { op, var, body, .. }, end], [Rel::Lt]) = (es.as_slice(), rels.as_slice()) {
        if op == "sum" && trial::endless(&es[0]) && matches!(end, Expr::Num(v) if *v == f64::INFINITY) {
            return Some(Atom::Said((**body).clone(), var.clone(), Word::Sum));
        }
    }
    Some(Atom::Chain(es, rels, n))
}

impl Atom {
    fn exprs(&self) -> Vec<&Expr> {
        match self {
            Atom::Chain(es, ..) => es.iter().collect(),
            Atom::Differ(a, b, _) => vec![a, b],
            Atom::Said(e, ..) | Atom::Frequent(e, _) | Atom::Finally(e, _) => vec![e],
            Atom::Not(a) => a.exprs(),
        }
    }

    /// 極限・級数・言葉のある部品か（有限個の項の等式は、ほかの道が読む）
    fn endless(&self) -> bool {
        match self {
            Atom::Chain(es, ..) => es.iter().any(trial::holds_ends),
            Atom::Differ(a, b, _) => trial::holds_ends(a) || trial::holds_ends(b),
            Atom::Not(a) => a.endless(),
            _ => true,
        }
    }
}

fn sequences(e: &Expr) -> Vec<String> {
    let out = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Index { name, .. } = x {
            out.borrow_mut().push(name.clone());
        }
        None
    });
    let mut out = out.into_inner();
    out.sort();
    out.dedup();
    out
}

/// 添字がどれも番号か（流れ $\phi_{-t}$ の $t$ は番号でない）
fn numbered(e: &Expr) -> bool {
    let fine = std::cell::Cell::new(true);
    e.rewrite(&|x| {
        if let Expr::Index { index, .. } = x {
            let mut v = Vec::new();
            index.collect_vars(&mut v);
            fine.set(fine.get() && v.iter().all(|v| counts(v) || v == "N"));
        }
        None
    });
    fine.get()
}

/// 「かつ」・コンマで並べた条件
fn atoms(text: &str) -> Option<Vec<Atom>> {
    split(bare(text), |c| c == ',' || c == '∧').into_iter().filter(|t| !t.trim().is_empty()).map(atom).collect()
}

/// 1 つの「条件 ⇒ 結論」の答え
enum Found {
    True(Vec<String>),
    False(String),
    Open,
}

fn judged(hyps: &[Atom], goal: &[Atom]) -> Found {
    if let Some(t) = counterexample(hyps, goal) {
        return Found::False(t);
    }
    let known = proof::Known::new(hyps);
    if goal.iter().all(|g| known.proves(g)) {
        return Found::True(known.notes.into_inner());
    }
    if let Some(t) = goal.iter().find_map(|g| known.refutes(g)) {
        return Found::False(t);
    }
    Found::Open
}

/// 条件が成り立ち、結論が成り立たない数列
fn counterexample(hyps: &[Atom], goal: &[Atom]) -> Option<String> {
    let mut names: Vec<String> = hyps.iter().chain(goal).flat_map(|a| a.exprs()).flat_map(sequences).collect();
    names.sort();
    names.dedup();
    let mut letters = Vec::new();
    for a in hyps.iter().chain(goal) {
        for e in a.exprs() {
            e.collect_vars(&mut letters);
        }
    }
    letters.sort();
    letters.dedup();
    letters.retain(|v| !counts(v));
    let all = trial::samples();
    // 数列が多いときは、よく使うものだけ
    let most = match names.len() {
        0 => return None,
        1 | 2 => all.len(),
        3 => 12,
        _ => return None,
    };
    // lim … = α の α は、数列で決まる
    let fixed: Vec<(&Expr, &String)> = hyps.iter().filter_map(|h| {
        let Atom::Chain(es, rels, None) = h else { return None };
        let ([a, b], [Rel::Eq]) = (es.as_slice(), rels.as_slice()) else { return None };
        match (a, b) {
            (x, Expr::Var(v)) | (Expr::Var(v), x) if trial::holds_ends(x) => Some((x, v)),
            _ => None,
        }
    }).collect();
    let free: Vec<&String> = letters.iter().filter(|l| !fixed.iter().any(|f| f.1 == *l)).collect();
    if free.len() > 2 {
        return None;
    }
    const TRY: [f64; 4] = [0.5, 2.0, -1.0, 1.0];
    let turns = TRY.len().pow(free.len() as u32);
    let count = most.pow(names.len() as u32);
    for k in 0..count {
        let mut code = k;
        let sequences: Vec<(&str, &trial::Sample)> = names.iter().map(|n| {
            let s = &all[code % most];
            code /= most;
            (n.as_str(), s)
        }).collect();
        for turn in 0..turns {
            let mut code = turn;
            let values: Vec<(String, f64)> = free.iter().map(|l| {
                let v = TRY[code % TRY.len()];
                code /= TRY.len();
                ((*l).clone(), v)
            }).collect();
            let mut at = trial::Given { sequences: sequences.clone(), letters: values };
            let mut fits = true;
            for (e, v) in &fixed {
                if at.letters.iter().any(|l| l.0 == **v) {
                    continue;
                }
                match at.finite(e) {
                    Some(x) => at.letters.push(((*v).clone(), x)),
                    None => {
                        fits = false;
                        break;
                    }
                }
            }
            if !fits || !hyps.iter().all(|h| at.holds(h) == Some(true)) {
                continue;
            }
            if goal.iter().any(|g| at.holds(g) == Some(false)) {
                let mut text: Vec<String> = at.sequences.iter().map(|(n, s)| format!("{}_n = {}", crate::expand::screen_name(n), s.text)).collect();
                text.extend(at.letters.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), crate::critical::num_text(*v))));
                return Some(text.join("、"));
            }
        }
    }
    None
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes).or_else(|| finite::told(line.trim(), sheet, notes)))
}

fn told(own: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 部分和の行 S_n=\sum_{k=1}^na_k は、右辺に開く
    let mut opened = own.to_string();
    for l in sheet.lines.iter().filter(|l| l.trim() != own) {
        let Some((h, body)) = l.split_once('=') else { continue };
        let (h, body) = (h.trim(), body.trim());
        if body.starts_with("@sum(k,1,n)") && h.ends_with("_(n)") && h.chars().count() == 5 && !body.contains(h.trim_end_matches("(n)")) {
            opened = opened.replace(h, &format!("({body})"));
        }
    }
    let t = opened.as_str();
    // 関数の列 f_(n)(x)・流れ φ_(t)(x,y)・偏微分 f_(x)(1,5) は、ほかの道
    if t.match_indices("_(").any(|(k, _)| matching(&t[k + 1..]).is_some_and(|e| t[k + 1 + e + 1..].trim_start().starts_with('('))) {
        return None;
    }
    if !t.contains("_(") || t.contains([';', '⦃', '∣', '⟦', '∨', '\'', '×']) && !t.contains("⦃") || t.contains(":") {
        return None;
    }
    let sides = split(t, |c| c == '⇔');
    let both = sides.len() == 2;
    let parts = if both { sides.clone() } else { split(t, |c| c == '⇒') };
    if sides.len() > 2 || parts.len() > 2 || both && t.contains('⇒') && sides.iter().all(|s| split(bare(s), |c| c == '⇒').len() > 1) {
        return None;
    }
    let goal = atoms(parts[parts.len() - 1])?;
    let mut hyps = if parts.len() == 2 { atoms(parts[0])? } else { Vec::new() };
    let used: Vec<String> = hyps.iter().chain(&goal).flat_map(|a| a.exprs()).flat_map(sequences).collect();
    if used.is_empty() || !hyps.iter().chain(&goal).flat_map(|a| a.exprs()).all(numbered) {
        return None;
    }
    // 決めた数列・スライダーのある行は、値で決まる
    let settled = |n: &String| sheet.params.keys().any(|p| p == n || p.strip_prefix(n.as_str()).is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit() || b == b'_'))) || crate::expand::is_defined(n) || sheet.lines.iter().any(|l| drawn(l, n) || l.trim() != own && defines(l, n));
    // 大文字の列は、部分和の S_n・T_n のほかは、集合や行列の列かもしれない
    if used.iter().any(|n| settled(n) || n.starts_with(char::is_uppercase) && !matches!(n.as_str(), "S" | "T")) {
        return None;
    }
    let mut letters = Vec::new();
    hyps.iter().chain(&goal).flat_map(|a| a.exprs()).for_each(|e| e.collect_vars(&mut letters));
    if letters.iter().any(|v| !counts(v) && (sheet.params.contains_key(v) || crate::expand::is_defined(v))) {
        return None;
    }
    // 上の行の条件
    let mut above = 0;
    if !both {
        let end = sheet.lines.iter().position(|l| l.trim() == own).unwrap_or(sheet.lines.len());
        let mut names = used.clone();
        for l in sheet.lines[..end].iter().rev() {
            if split(l, |c| c == '⇒' || c == '⇔').len() > 1 {
                continue;
            }
            let Some(more) = atoms(l) else { continue };
            let theirs: Vec<String> = more.iter().flat_map(|a| a.exprs()).flat_map(sequences).collect();
            let shared = theirs.iter().any(|n| names.contains(n)) || theirs.is_empty() && more.iter().flat_map(|a| a.exprs()).any(|e| letters.iter().any(|v| e.uses_var(v)));
            if shared && !theirs.iter().any(settled) {
                names.extend(theirs);
                hyps.extend(more);
                above += 1;
            }
        }
    }
    if !hyps.iter().chain(&goal).any(Atom::endless) {
        return None;
    }
    // 条件の無い 1 つの文は、両辺に同じ数列のあるものだけ
    let even = |a: &Atom| match a {
        Atom::Chain(es, ..) => {
            let first = sequences(&es[0]);
            !first.is_empty() && es.iter().all(|e| sequences(e) == first)
        }
        _ => false,
    };
    if parts.len() < 2 && above == 0 && !goal.iter().all(even) {
        return None;
    }
    let found = match judged(&hyps, &goal) {
        Found::True(n) if both => match judged(&goal, &hyps) {
            Found::True(m) => Found::True(n.into_iter().chain(m).collect()),
            f => f,
        },
        Found::Open if both => match judged(&goal, &hyps) {
            f @ Found::False(_) => f,
            _ => Found::Open,
        },
        f => f,
    };
    // 条件を並べている途中の行かもしれないもの（$b_n\to\beta$）には、偽と言わない
    let plain = parts.len() < 2 && above > 0 && goal.iter().all(|g| !even(g) && match g {
        Atom::Chain(es, ..) => es.iter().filter(|e| !sequences(e).is_empty()).all(|e| match e {
            Expr::Binder { op, body, .. } if op == "lim" => matches!(**body, Expr::Index { .. }),
            Expr::Index { .. } => true,
            _ => false,
        }),
        Atom::Said(..) | Atom::Differ(..) => true,
        _ => false,
    });
    // 条件から極限が別の値に決まるなら、どの数列でも成り立たない
    let other = if parts.len() < 2 && above > 0 && !matches!(found, Found::True(_)) { limits_above::other_value(&hyps, &goal) } else { None };
    let kind = match found {
        _ if other.is_some() => format!("成り立たない（偽）。上の行の条件からは、極限は {} に決まります", other.unwrap_or_default()),
        Found::True(mut n) => {
            n.dedup();
            let when = if n.is_empty() { String::new() } else { format!("（{}）", n.join("・")) };
            format!("成り立つ（真）。どの数列でも{when}")
        }
        Found::False(_) | Found::Open if plain => return None,
        Found::False(at) => format!("成り立たない（偽）。反例: {at}"),
        // 1 つの文は、ほかの道で
        Found::Open if parts.len() < 2 => return None,
        Found::Open => "真か偽か、この方法では決められません".into(),
    };
    if above > 0 {
        notes.push(if above == 1 { "上の行を条件にしました".into() } else { format!("上の {above} 行を条件にしました") });
    }
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 行が確率変数の列 `n` を決めるか（$X_k\sim N(0,1)$。右辺に番号が無い）
fn drawn(l: &str, n: &str) -> bool {
    let Some((h, r)) = l.split_once('∼') else { return false };
    h.trim().strip_prefix(n).is_some_and(|k| k.trim().is_empty() || k.starts_with('_')) && !["n", "k", "i", "j", "m"].iter().any(|v| crate::generic::uses(r, v))
}

/// 行が数列 `n` を決めるか（`a_(n)=…`・`a_(n+1)=…`・`a_1=…`。右辺が極限の式の行は条件）
fn defines(l: &str, n: &str) -> bool {
    let Some((h, r)) = l.split_once('=') else { return false };
    let h = h.trim();
    let own = h.strip_prefix(n).is_some_and(|k| k.starts_with("_(") && matching(&k[1..]) == Some(k.len() - 2) || k.strip_prefix('_').is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit())));
    let list = h.strip_prefix(n).is_some_and(|k| k.starts_with("_(") && matching(&k[1..]).is_some_and(|e| k[e + 2..].starts_with('(')));
    list || (own && !h.ends_with(['<', '>']) && !r.contains('⇔')) || h.strip_prefix(n).is_some_and(|k| k.trim().is_empty())
}
