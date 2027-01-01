//! 自分で決めた微分・積分（文書 41 の D7）: $L(f)(x)=\lim_{h\to0}\frac{f(x+h)-f(x)}h$・$J(f)(x)=\int_0^xf(t)\,dt$ と決めた行に関数を渡した
//! $L(J(p))(x)=p(x)$・$J(L(p))(x)=p(x)-p(0)$ を、式のまま計算する（[`super::calc`]）。
//!
//! 一般の定義（文書 29）が呼び出しを具体化した後の行を見る。中身は定義の行のままで、$L$ や $J$ という名前・式の形は見ない。
//! 式を決めていない $p$（文字の関数）は、[`prepare`] が「決まっていない関数」として知らせ、$p$ のまま計算する

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::calc::{Calc, Verdict};
use super::Answer;
use crate::eval::Params;
use crate::exact::term::Term;
use crate::expand::Def;
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};

thread_local! {
    /// 式の決まっていない関数の名前（これから読む行の）
    static OPAQUE: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// 2 段の括弧の定義 `L(f)(x)=…` の、名前・関数の引数の名前・右辺に極限・積分・微分があるか
fn curried(line: &str) -> Option<(String, Vec<String>, bool)> {
    let (_, right) = line.split_once('=')?;
    let s = Scan::new(line)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let end = (s.tok(1) == Some(&Tok::LParen)).then(|| s.close(1))??;
    let second = (s.tok(end + 1) == Some(&Tok::LParen)).then(|| s.close(end + 1))??;
    (s.tok(second + 1) == Some(&Tok::Rel(Rel::Eq))).then_some(())?;
    let args = s.arguments(1, end).iter().map(|a| crate::views::unwritten(a)).collect();
    Some((name.clone(), args, ["@lim", "@int", "@diff", "'"].iter().any(|o| right.contains(o))))
}

/// もう決めた作用素の等式 `L(p)(x)=p'(x)` は、定義の行と同じ形に見える。同じ名前を上の行が決めていれば、左辺を括弧で囲んで等式と読ませる
fn statement(line: &str, before: &[&str]) -> Option<String> {
    let (name, _, _) = curried(line)?;
    before.iter().any(|l| *l != line && curried(l).is_some_and(|c| c.0 == name)).then(|| line.split_once('=').map(|(l, r)| format!("({l})={r}")))?
}

/// これから読む行 `rows` の中で、2 段の括弧の定義に渡した、式の決まっていない関数 `p` を見つけ、定義の一覧に印の行を足す
pub(crate) fn prepare(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    OPAQUE.with(|o| o.borrow_mut().clear());
    // 名前に添字の付いた演算子 D_t(f)(x,t) = …
    let named = super::heads::subscripted(src, rows);
    let src = named.as_deref().unwrap_or(src);
    prepared(src, rows, params).or_else(|| named.clone())
}

fn prepared(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !src.contains(")(") && !rows.iter().any(|r| r.contains(")(")) {
        return None;
    }
    let all: Vec<&str> = src.lines().map(str::trim).collect();
    let mut wrapped = false;
    let mut lines: Vec<String> = Vec::new();
    for (k, l) in all.iter().enumerate() {
        let new = statement(l, &all[..k]);
        wrapped |= new.is_some();
        lines.push(new.unwrap_or_else(|| l.to_string()));
    }
    let new: Vec<Option<String>> = rows.iter().map(|r| {
        let r = r.trim();
        statement(r, &all[..all.iter().position(|l| *l == r).unwrap_or(all.len())])
    }).collect();
    for (r, n) in rows.iter_mut().zip(new) {
        if let Some(n) = n {
            *r = n;
        }
    }
    let src = lines.join("\n");
    marked(&src, rows, params).or_else(|| wrapped.then_some(src))
}

fn marked(src: &str, rows: &[String], params: &Params) -> Option<String> {
    let lines: Vec<&str> = src.lines().chain(rows.iter().map(String::as_str)).map(str::trim).collect();
    // 微分・積分の無い演算子 S(p)(x) = 1/p(x) は、等式の行だけ（値の行は、関数が決まっていない案内のまま）
    // グラフの行 y=D(x↦ax)(x) は値の行
    let equality = rows.iter().any(|r| r.contains('=') && !r.trim_start().starts_with(['y', 'z']) && curried(r).is_none());
    let known: Vec<(String, Vec<String>, bool)> = lines.iter().filter_map(|l| curried(l)).filter(|c| c.2 || equality && c.1.len() == 1).collect();
    if known.is_empty() {
        return None;
    }
    let mut found = BTreeSet::new();
    for r in rows.iter().filter(|r| curried(r).is_none()) {
        let Some(s) = Scan::new(r) else { continue };
        // t ↦ t²・(s, t) ↦ st の仮引数
        let bound: BTreeSet<String> = (1..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sym('↦'))).flat_map(|k| {
            let from = if s.tok(k - 1) == Some(&Tok::RParen) { (0..k).rev().find(|&j| s.tok(j) == Some(&Tok::LParen) && s.close(j) == Some(k - 1)).unwrap_or(k) } else { k - 1 };
            (from..k).filter_map(|j| if let Some(Tok::Var(v)) = s.tok(j) { Some(v.clone()) } else { None }).collect::<Vec<_>>()
        }).collect();
        for (name, _, operated) in &known {
            for k in s.uses(name).filter(|k| s.tok(k + 1) == Some(&Tok::LParen)) {
                let Some(end) = s.close(k + 1) else { continue };
                // 微分・積分の無い演算子では、式で書いた関数 x↦ax の中の文字は、決め忘れた数
                if !operated && (k + 2..end).any(|j| s.tok(j) == Some(&Tok::Sym('↦'))) {
                    continue;
                }
                // 引数の中の、呼び出していない名前
                for j in k + 2..end {
                    let Some(Tok::Var(v)) = s.tok(j) else { continue };
                    let head = |l: &&str| Scan::new(l.split('=').next().unwrap_or_default()).is_some_and(|h| matches!(h.tok(0), Some(Tok::Var(n)) if n == v) && l.contains('='));
                    if s.tok(j + 1) != Some(&Tok::LParen) && !bound.contains(v) && !lines.iter().any(head) && !params.contains_key(v) && crate::equation::coord_index(v).is_none() && crate::expand::callable(v) {
                        found.insert(v.clone());
                    }
                }
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    // 名前を関数と読ませるための行。値は使わない（計算するのは [`Calc`] だけで、できなければ断る）
    let more: Vec<String> = found.iter().map(|n| format!("{}(x)=x", crate::views::written(n))).collect();
    OPAQUE.with(|o| *o.borrow_mut() = found);
    Some(format!("{src}\n{}", more.join("\n")))
}

/// 具体化した定義の呼び出しで、極限・積分を使うものの、重なりの深さ
fn layers(e: &Expr, depth: usize) -> usize {
    if depth > 24 {
        return 0;
    }
    let defs = crate::expand::current_defs();
    let best = std::cell::Cell::new(0);
    e.rewrite(&|e| {
        if let Expr::Binder { op, .. } = e {
            if matches!(op.as_str(), "lim" | "int") {
                best.set(best.get().max(1));
            }
        }
        let Expr::Apply { name, .. } = e else { return None };
        if crate::generic::hidden(name) {
            if let Some(Def::Function { body, .. }) = defs.get(name).filter(|_| !defs.returns(name)) {
                let own = !body_is_plain(body);
                best.set(best.get().max(usize::from(own) + layers(body, depth + 1).saturating_sub(usize::from(own && !calls(body)))));
            }
        }
        None
    });
    best.get()
}

fn body_is_plain(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        // p''(x)/p'(x) のように、プライムで書いた微分も
        if matches!(e, Expr::Binder { op, .. } if matches!(op.as_str(), "lim" | "int" | "diff")) || matches!(e, Expr::Apply { primes: 1.., .. } | Expr::Prime { .. }) {
            found.set(true);
        }
        None
    });
    !found.get()
}

fn calls(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if matches!(e, Expr::Apply { name, .. } if crate::generic::hidden(name)) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 答え（行の文・書き直した文）
pub(super) enum Read {
    Answer(Answer),
    /// 式のまま計算した文に替えて、今までの道へ
    Instead(String),
}

/// 具体化した後の行。受けなければ None
pub(super) fn row(source: &str, params: &Params) -> Option<Result<Read, String>> {
    let opaque = OPAQUE.with(|o| o.borrow().clone());
    if opaque.is_empty() && !source.contains(crate::generic::MARK) {
        return None;
    }
    let names = crate::expand::names();
    // `S(f)(x)=0` は「どの x でも」の文 ∀x∈ℝ として届く。等式はどの文字についても恒等式として見るので、頭を外す
    let mut source = source.trim();
    while let Some((var, rest)) = source.strip_prefix("@forall(").and_then(|r| r.split_once(')')) {
        if !var.split('∈').next().is_some_and(|v| crate::equation::coord_index(v.trim()).is_some()) || !(var.ends_with('ℝ') || !var.contains('∈')) {
            return opaque_left(&opaque);
        }
        source = rest.trim_start();
    }
    let Ok(chains) = crate::parser::parse_system_with(source, &names) else { return if opaque.is_empty() { None } else { opaque_left(&opaque) } };
    let [chain] = chains.as_slice() else { return opaque_left(&opaque) };
    if chain.rels.iter().any(|r| *r != Rel::Eq) || crate::generic::definition(source).is_some() {
        return opaque_left(&opaque);
    }
    let deep = chain.exprs.iter().map(|e| layers(e, 0)).max().unwrap_or(0);
    let used = |n: &String| chain.exprs.iter().any(|e| reaches(e, n, 0));
    let opaque: BTreeSet<String> = opaque.into_iter().filter(used).collect();
    if deep == 0 && (opaque.is_empty() || chain.exprs.len() < 2) {
        return opaque_left(&opaque);
    }
    let calc = Calc::new(params, opaque.clone());
    let budget = crate::exact::DEFAULT_WORK;
    let read = |e: &Expr| crate::exact::with_work_limit(budget, || calc.term(e, &[])).0;
    let told = |_: ()| {
        for n in &opaque {
            crate::expand::add_note(&format!("{} は、何回でも微分できる関数として、文字のまま計算しました", crate::expand::screen_name(n)));
        }
        // 使った定義（具体化した名前は、もとの名前に戻して数えられる）
        let mut seen = BTreeSet::new();
        chain.exprs.iter().for_each(|e| visit(e, &mut seen));
        let sliders: Vec<String> = seen.iter().filter(|n| params.contains_key(*n)).cloned().collect();
        crate::expand::note_params(&sliders);
        seen.iter().filter(|n| crate::expand::is_defined(n) && !opaque.contains(*n)).for_each(|n| crate::expand::note_used(n));
    };
    // y = L(J(p))(x) と、値だけの行
    let graph = matches!(chain.exprs.as_slice(), [Expr::Var(y), _] if matches!(y.as_str(), "y" | "z"));
    let value = chain.exprs.len() == 1;
    if graph || value {
        if opaque.is_empty() && deep < 2 {
            return None;
        }
        let t = match read(chain.exprs.last()?) {
            Ok(t) => t,
            Err(_) if opaque.is_empty() => return None,
            Err(w) => return Some(Err(w)),
        };
        told(());
        if let Some(text) = calc.engine(&t) {
            let head = if let (true, Expr::Var(y)) = (graph, &chain.exprs[0]) { format!("{y}=") } else { String::new() };
            return Some(Ok(Read::Instead(format!("{head}{text}"))));
        }
        let latex = calc.latex(&t);
        return Some(Ok(Read::Answer(Answer { kind: format!("式のまま計算すると {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into())), latex })));
    }
    // 等式: 座標 y のある式は曲線
    let mut vars = Vec::new();
    chain.exprs.iter().for_each(|e| e.collect_vars(&mut vars));
    // 時刻 t もあれば、曲線の式でなく、どの点・時刻でも成り立つかの文
    if vars.iter().any(|v| matches!(v.as_str(), "y" | "z")) && !vars.iter().any(|v| v == "t") && opaque.is_empty() && deep < 2 {
        return None;
    }
    let mut sides: Vec<Term> = Vec::new();
    for e in &chain.exprs {
        match read(e) {
            Ok(t) => sides.push(t),
            Err(_) if opaque.is_empty() && deep < 2 => return None,
            Err(w) => return Some(Err(format!("式のままでは計算できませんでした（{w}）"))),
        }
    }
    told(());
    let mut letters: Vec<String> = vars.into_iter().filter(|v| !params.contains_key(v) && crate::expand::current_defs().get(v).is_none()).collect();
    letters.dedup();
    let everywhere = if letters.is_empty() { String::new() } else { format!("どの {} でも等しい", letters.join(", ")) };
    let mut open = false;
    for p in sides.windows(2) {
        let d = crate::exact::term::sub(p[0].clone(), p[1].clone());
        match crate::exact::with_work_limit(budget, || calc.decide(&d)).0 {
            Verdict::True => {}
            Verdict::False(why) => return Some(Ok(Read::Answer(Answer { kind: format!("成り立たない（偽）。{why}"), latex: String::new() }))),
            Verdict::Unknown => open = true,
        }
    }
    let left = super::show::words(&calc.latex(&sides[0])).map(|l| format!("（左辺を計算すると {l}）")).unwrap_or_default();
    let kind = if open { "真か偽か、この方法では決められません".into() } else { format!("成り立つ（真）。{everywhere}{left}") };
    Some(Ok(Read::Answer(Answer { kind, latex: String::new() })))
}

/// 決まっていない関数を使った行は、今までの道に渡さない（印の行 `p(x)=x` の値を出さないため）
fn opaque_left(opaque: &BTreeSet<String>) -> Option<Result<Read, String>> {
    let n = opaque.iter().next()?;
    let n = crate::expand::screen_name(n);
    Some(Err(format!("関数 {n} が決まっていません。{n}(x) = … の行を足してください")))
}

/// 式から、定義をたどって行き着く名前
fn visit(e: &Expr, seen: &mut BTreeSet<String>) {
    let defs = crate::expand::current_defs();
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let names = std::cell::RefCell::new(vars);
    e.rewrite(&|e| {
        if let Expr::Apply { name, .. } = e {
            names.borrow_mut().push(name.clone());
        }
        None
    });
    for n in names.into_inner() {
        if seen.insert(n.clone()) {
            match defs.get(&n) {
                Some(Def::Function { body, .. } | Def::Value(body)) => visit(body, seen),
                _ => {}
            }
        }
    }
}

/// 式が、名前 `n` の関数に行き着くか
fn reaches(e: &Expr, n: &str, depth: usize) -> bool {
    let found = std::cell::Cell::new(false);
    let defs = crate::expand::current_defs();
    e.rewrite(&|e| {
        if let Expr::Apply { name, .. } | Expr::Prime { name, .. } | Expr::Var(name) = e {
            // 関数どうしの式 f∘g・fg に付けた名前も、中まで見る
            let inside = || depth < 24 && (depth == 0 || !defs.returns(name)) && matches!(defs.get(name), Some(Def::Function { body, .. } | Def::Value(body)) if reaches(body, n, depth + 1));
            if name == n || !found.get() && inside() {
                found.set(true);
            }
        }
        None
    });
    found.get()
}
