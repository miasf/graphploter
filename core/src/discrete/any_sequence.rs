//! 決めていない数列の等式 $\sum_{k=1}^n(a_k+b_k)=\sum_{k=1}^na_k+\sum_{k=1}^nb_k$・$\sum_{k=1}^n(a_{k+1}-a_k)=a_{n+1}-a_1$（前は「変数 n は使えません」の誤り）。
//!
//! どの数列でも成り立つかを答える。$a_k$ は番号ごとの文字のまま扱い、式を仮に決めて「真」とは言わない:
//!
//! 1. 番号 $n$ を 1 つ進めたとき増える分が両辺で同じで、いちばん小さい番号でも同じなら、真（数学的帰納法）。
//!    和 $\sum_{k=c}^{n+d}f(k)$ は、中身ごとの 1 つの文字と、端の近くの項 $f(n+1),\dots$ の和に直して比べる
//! 2. 番号と項に数を入れて、違えば反例つきの偽
//! 3. どちらでもなければ「調べた何組では成り立つ」
//!
//! 数列が片側だけにある行（$\sum_{k=1}^na_k=n^2$）は、数列を決める条件かもしれないので受けない

use super::letters::{number, proved};
use super::shown;
use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};
use std::cell::{Cell, RefCell};

/// 端の近くで開く項の数の上限
const NEAR: i64 = 8;

fn plus(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))
}

fn minus(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b))
}

fn put(e: &Expr, name: &str, to: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Var(v) if v == name => Some(to.clone()),
        // 条件で書いた和の条件の中も
        Expr::Cond(f) => Some(Expr::Cond(Box::new(f.rewrite_exprs(&|e| Some(put(e, name, to)))))),
        _ => None,
    })
}

/// 成分の番号 $a_{ij}$（字句では積 $i\cdot j$ の番号）を、番号の組 $a_{i,j}$ に
fn pairs(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Index { name, index } = x else { return None };
        let Expr::Bin(BinOp::Mul, i, j) = &**index else { return None };
        let letter = |e: &Expr| matches!(e, Expr::Var(v) if v.chars().count() == 1 && !params.contains_key(v));
        // $a_{ii}$ も、$a_{i^2}$ でなく対角の成分
        (letter(i) && letter(j)).then(|| Expr::Index { name: name.clone(), index: Box::new(Expr::Tuple(vec![(**i).clone(), (**j).clone()])) })
    })
}

/// 決めていない数列の項の、名前と番号の式
pub(super) fn term(e: &Expr, params: &Params) -> Option<(String, Expr)> {
    let unknown = |n: &str| crate::expand::seq_def(n).is_none() && !crate::expand::is_defined(n) && !params.contains_key(n);
    match e {
        Expr::Index { name, index } if unknown(name) => Some((name.clone(), (**index).clone())),
        Expr::Var(v) if !params.contains_key(v) => {
            let (name, k) = v.split_once('_').or_else(|| crate::expand::split_subscript(v))?;
            let k: f64 = k.parse().ok()?;
            unknown(name).then(|| (name.to_string(), Expr::Num(k)))
        }
        _ => None,
    }
}

/// 式の中の数列の名前（`Index` の形のもの）
fn sequences(e: &Expr, params: &Params) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let (Expr::Index { .. }, Some((n, _))) = (x, term(x, params)) {
            if !out.borrow().contains(&n) {
                out.borrow_mut().push(n);
            }
        }
        None
    });
    out.into_inner()
}

/// 番号の式を `傾き·n + 定数`（どちらも整数）に
fn linear(e: &Expr, n: &str, params: &Params) -> Option<(i64, i64)> {
    let at = |v: f64| {
        let mut p = params.clone();
        p.insert(n.to_string(), num_complex::Complex64::new(v, 0.0));
        number(e, &p).map(|x| x.0).filter(|x| x.fract() == 0.0 && x.abs() < 1e6)
    };
    let (c, one, seven) = (at(0.0)?, at(1.0)?, at(7.0)?);
    (seven == c + 7.0 * (one - c)).then_some(((one - c) as i64, c as i64))
}

/// 項の名前。1 つの文字として計算する
fn opaque(name: &str, slope: i64, at: i64) -> String {
    format!("{name}ǀ{slope}ǀ{at}").replace('-', "m")
}

/// 番号 $n$ の式 `e` で、項を文字に。番号が $n$ の 1 次式でなければ None
fn letters_for_terms(e: &Expr, n: &str, params: &Params) -> Option<Expr> {
    let bad = Cell::new(false);
    let out = e.rewrite(&|x| {
        let (name, index) = term(x, params)?;
        match linear(&index, n, params) {
            Some((s, c)) => Some(Expr::Var(opaque(&name, s, c))),
            None => {
                bad.set(true);
                None
            }
        }
    });
    (!bad.get()).then_some(out)
}

/// 和 $\sum_{k=lo}^{n+c}f(k)$
struct Sum {
    var: String,
    lo: i64,
    c: i64,
    body: Expr,
}

fn sum_of(x: &Expr, n: &str, params: &Params) -> Option<Sum> {
    let Expr::Binder { op, var, args, body } = x else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    let (0, lo) = linear(lo, n, params)? else { return None };
    let (1, c) = linear(hi, n, params)? else { return None };
    let inner = Cell::new(false);
    body.rewrite(&|x| {
        inner.set(inner.get() || matches!(x, Expr::Binder { .. }));
        None
    });
    (op == "sum" && !inner.get() && !body.uses_var(n)).then(|| Sum { var: var.clone(), lo, c, body: (**body).clone() })
}

/// 1 段の証明。番号の始まり（この番号から先で真）
fn induction(l: &Expr, r: &Expr, n: &str, free: &[String], params: &Params) -> Option<i64> {
    let sums = RefCell::new(Vec::new());
    for e in [l, r] {
        e.rewrite(&|x| sum_of(x, n, params).map(|s| { sums.borrow_mut().push(s); Expr::Num(0.0) }));
    }
    let sums = sums.into_inner();
    let from = sums.iter().map(|s| s.lo - s.c).max()?;
    if sums.iter().any(|s| s.c.abs() > NEAR || from + s.c - s.lo >= NEAR) {
        return None;
    }
    let bodies: Vec<(Expr, i64)> = sums.iter().fold(Vec::new(), |mut v, s| {
        let b = put(&s.body, &s.var, &Expr::Var("ǀk".into()));
        match v.iter_mut().find(|(x, _)| *x == b) {
            Some(x) => x.1 = x.1.min(s.lo),
            None => v.push((b, s.lo)),
        }
        v
    });
    if sums.iter().any(|s| bodies.iter().any(|(b, lo)| *b == put(&s.body, &s.var, &Expr::Var("ǀk".into())) && s.lo - lo > NEAR)) {
        return None;
    }
    // 番号が n + shift のときの式（和は、中身ごとの文字と、端の近くの項）
    let general = |e: &Expr, shift: i64| {
        let e = e.rewrite(&|x| {
            let s = sum_of(x, n, params)?;
            let b = put(&s.body, &s.var, &Expr::Var("ǀk".into()));
            let at = bodies.iter().position(|x| x.0 == b)?;
            let f = |k: Expr| put(&b, "ǀk", &k);
            let mut out = Expr::Var(format!("ǀS{at}"));
            for j in bodies[at].1..s.lo {
                out = minus(out, f(Expr::Num(j as f64)));
            }
            // この後 n → n + shift を入れるので、端 n + c までの項は n から数える
            let end = s.c + shift;
            for j in 1..=end {
                out = plus(out, f(plus(Expr::Var("ǀn".into()), Expr::Num(j as f64))));
            }
            for j in end + 1..=0 {
                out = minus(out, f(plus(Expr::Var("ǀn".into()), Expr::Num(j as f64))));
            }
            Some(out)
        });
        let e = put(&e, n, &plus(Expr::Var("ǀn".into()), Expr::Num(shift as f64)));
        letters_for_terms(&e, "ǀn", params)
    };
    let base = |e: &Expr| {
        let e = opened(e, &[(n.to_string(), from as f64)], params)?;
        letters_for_terms(&e, "ǀn", params)
    };
    let check = |a: &Expr, b: &Expr| {
        let mut names: Vec<String> = free.iter().filter(|x| *x != n).cloned().collect();
        a.collect_vars(&mut names);
        b.collect_vars(&mut names);
        names.sort();
        names.dedup();
        names.retain(|x| !params.contains_key(x));
        proved(a, b, &names, &["ǀn".to_string()], params)
    };
    let (l0, r0) = (general(l, 0)?, general(r, 0)?);
    let same = check(&l0, &r0) || check(&minus(general(l, 1)?, l0), &minus(general(r, 1)?, r0));
    (same && check(&base(l)?, &base(r)?)).then_some(from)
}

/// 番号の文字に数を入れ、和・積を項に開く。項が多い・端が数にならないときは None
fn opened(e: &Expr, at: &[(String, f64)], params: &Params) -> Option<Expr> {
    let e = at.iter().fold(e.clone(), |e, (n, v)| put(&e, n, &Expr::Num(*v)));
    let bad = Cell::new(false);
    let out = e.rewrite(&|x| {
        if let Some(all) = listed(x, params) {
            // 条件で書いた和 Σ_{1≤i<j≤n} は、条件に合う番号の組を並べる
            let sum = matches!(x, Expr::Op { op, .. } if op == "sumset");
            let parts = all.iter().map(|t| opened(t, &[], params)).collect::<Option<Vec<_>>>();
            if parts.is_none() {
                bad.set(true);
            }
            let join = |a: Expr, t: Expr| if sum { plus(a, t) } else { Expr::Bin(BinOp::Mul, Box::new(a), Box::new(t)) };
            return Some(parts?.into_iter().reduce(join).unwrap_or(Expr::Num(if sum { 0.0 } else { 1.0 })));
        }
        if matches!(x, Expr::Op { op, .. } if matches!(op.as_str(), "sumset" | "prodset")) {
            bad.set(true);
            return None;
        }
        let Expr::Binder { op, var, args, body } = x else { return None };
        let ends = match (matches!(op.as_str(), "sum" | "prod"), args.as_slice()) {
            (true, [lo, hi]) => number(lo, params).zip(number(hi, params)).map(|(a, b)| (a.0, b.0)).filter(|(a, b)| a.fract() == 0.0 && b.fract() == 0.0 && b - a < 24.0 && b - a >= -1.0),
            _ => None,
        };
        let Some((lo, hi)) = ends else {
            bad.set(true);
            return None;
        };
        let sum = op == "sum";
        let mut all: Option<Expr> = None;
        for k in lo as i64..=hi as i64 {
            let Some(t) = opened(&put(body, var, &Expr::Num(k as f64)), &[], params) else {
                bad.set(true);
                return None;
            };
            all = Some(match all {
                None => t,
                Some(a) if sum => plus(a, t),
                Some(a) => Expr::Bin(BinOp::Mul, Box::new(a), Box::new(t)),
            });
        }
        Some(all.unwrap_or(Expr::Num(if sum { 0.0 } else { 1.0 })))
    });
    (!bad.get()).then_some(out)
}

/// 条件で書いた和・積 $\sum_{1\le i<j\le n}$ の、項の並び（端はもう数）。読めない条件なら None
fn listed(x: &Expr, params: &Params) -> Option<Vec<Expr>> {
    let Expr::Op { op, args } = x else { return None };
    let ("sumset" | "prodset", [_, Expr::Cond(cond), body]) = (op.as_str(), args.as_slice()) else { return None };
    let names = super::index_sums::summed_letters(x)?;
    let parts: Vec<&Formula> = if let Formula::And(v) = &**cond { v.iter().collect() } else { vec![&**cond] };
    // 条件に書いてある数の範囲の中を、全部調べる
    let mut top = 0.0f64;
    for f in &parts {
        let Formula::Chain(c) = f else { return None };
        c.exprs.iter().filter_map(|e| number(e, params)).for_each(|v| top = top.max(v.0.abs()));
    }
    if names.is_empty() || top > 24.0 || names.len() > 3 || !super::index_sums::bounded(x, params) {
        return None;
    }
    let (from, count) = (-1i64, top as i64 + 3);
    let mut out = Vec::new();
    for k in 0..count.pow(names.len() as u32) {
        let at = |j: usize| Expr::Num((k / count.pow(j as u32) % count + from) as f64);
        let fill = |e: &Expr| names.iter().enumerate().fold(e.clone(), |e, (j, n)| put(&e, n, &at(j)));
        let mut inside = true;
        for f in &parts {
            let Formula::Chain(c) = f else { return None };
            let v = c.exprs.iter().map(|e| number(&fill(e), params).map(|v| v.0)).collect::<Option<Vec<f64>>>()?;
            inside &= c.rels.iter().zip(v.windows(2)).all(|(r, p)| match r {
                Rel::Lt => p[0] < p[1],
                Rel::Le => p[0] <= p[1],
                Rel::Gt => p[0] > p[1],
                Rel::Ge => p[0] >= p[1],
                Rel::Eq => p[0] == p[1],
            });
        }
        if inside {
            out.push(fill(body));
        }
    }
    Some(out)
}

/// 試しに入れる項の値（小さい整数。反例を読みやすく）
fn sample(name: usize, k: i64, trial: usize) -> f64 {
    let v = [2, 1, 3, 1, 5, 2, 4, 3, 1, 2, 7][(k * 3 + name as i64 * 4 + trial as i64 * 2).rem_euclid(11) as usize];
    // 正の値だけの組と、負の値も入る組
    if trial % 2 == 1 && (k + name as i64).rem_euclid(3) == 0 { -f64::from(v) } else { f64::from(v) }
}

/// 差分 $\Delta a_n$・$\Delta^2a_n$・$\nabla a_n$・$\Delta(a_nb_n)$ を、定義の $a_{n+1}-a_n$・$a_n-a_{n-1}$ に開いた文。差分が無い・動く番号が 1 つに決まらなければ None
fn differences(text: &str) -> Option<String> {
    use crate::parser::Tok;
    let mut now = text.to_string();
    for turn in 0..12 {
        let s = crate::generic::Scan::new(&now)?;
        // 内側の差分から
        let found = (0..s.len_tokens()).rev().find_map(|k| match s.tok(k) {
            Some(Tok::Op(o)) if matches!(o.as_str(), "lap" | "findiff" | "backdiff" | "grad") => Some((k, o.clone())),
            _ => None,
        });
        let Some((at, op)) = found else { return (turn > 0).then_some(now) };
        let (times, from) = if matches!(op.as_str(), "findiff" | "backdiff") {
            let Some(Tok::Num(m)) = s.tok(at + 2) else { return None };
            if s.close(at + 1) != Some(at + 3) || m.fract() != 0.0 || !(1.0..=5.0).contains(m) {
                return None;
            }
            (*m as usize, at + 4)
        } else {
            (1, at + 1)
        };
        // 相手: a_(n) か (…)
        let open = match s.tok(from)? {
            Tok::Var(_) if s.tok(from + 1) == Some(&Tok::Sub) => from + 2,
            Tok::LParen => from,
            _ => return None,
        };
        let end = s.close(open)?;
        let mut letters: Vec<&String> = (open..end).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }).filter(|v| matches!(v.as_str(), "i" | "j" | "k" | "l" | "m" | "n")).collect();
        letters.sort();
        letters.dedup();
        let [v] = letters.as_slice() else { return None };
        let step = if matches!(op.as_str(), "lap" | "findiff") { "+1" } else { "-1" };
        let mut body = format!("({})", s.chars(s.start(from), s.end(end)));
        for _ in 0..times {
            let moved = crate::basis::replaced(&body, v, &format!("({v}{step})"))?;
            body = if step == "+1" { format!("({moved}-{body})") } else { format!("({body}-{moved})") };
        }
        now = format!("{}{body}{}", s.chars(0, s.start(at)), s.chars(s.end(end), s.len()));
    }
    None
}

/// 和の下の端 $a$ と上の端の文字 $b$ が、項の番号と和の端にだけ現れる等式で、$a$ を 1 にした両辺と $b$。数列は何でもよいので、番号を全部ずらしても同じ
fn from_one(l: &Expr, r: &Expr, whole: &[String], params: &Params) -> Option<(Expr, Expr, String, String)> {
    let [p, q] = whole else { return None };
    let low = RefCell::new(Vec::new());
    let bare = |e: &Expr| {
        fn strip(e: &Expr, params: &Params, low: &RefCell<Vec<String>>) -> Expr {
            e.rewrite(&|x| match x {
                _ if term(x, params).is_some() => Some(Expr::Num(0.0)),
                Expr::Binder { op, args, body, .. } if op == "sum" => {
                    if let Some(Expr::Var(v)) = args.first() {
                        low.borrow_mut().push(v.clone());
                    }
                    Some(strip(body, params, low))
                }
                _ => None,
            })
        }
        strip(e, params, &low)
    };
    let mut left = Vec::new();
    [bare(l), bare(r)].iter().for_each(|e| e.collect_vars(&mut left));
    let sums = RefCell::new(Vec::new());
    [l, r].iter().for_each(|e| {
        e.rewrite(&|x| {
            if let Expr::Binder { var, .. } = x {
                sums.borrow_mut().push(var.clone());
            }
            None
        });
    });
    let low = low.into_inner();
    let a = low.first()?;
    if low.iter().any(|v| v != a) || ![p, q].contains(&a) || left.iter().any(|v| v == p || v == q || sums.borrow().contains(v)) {
        return None;
    }
    let one = Expr::Num(1.0);
    Some((put(l, a, &one), put(r, a, &one), a.clone(), if a == p { q.clone() } else { p.clone() }))
}

/// 番号に ∀ を付けた $\forall n\in\mathbb N\ \sum_{k=1}^na_k=\sum_{k=1}^na_{n+1-k}$ が、どの数列でも成り立つか。決めていない数列が無い・決まらなければ None。
/// 反例があれば、その文
pub(crate) fn quantified(source: &str, params: &Params) -> Option<(bool, String)> {
    use crate::parser::SetE;
    if !source.trim_start().starts_with("@forall(") || !source.contains("_(") || !source.contains('=') || !["@sum(", "@prod(", "@sumset(", "@prodset("].iter().any(|w| source.contains(w)) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let (mut now, mut low, mut inner) = (&f, Vec::<(String, i64)>::new(), source.trim_start());
    while let Formula::Quant { exists: false, var, range, body } = now {
        let from = match range.as_deref()? {
            SetE::Numbers('ℕ') => 1,
            SetE::Inter(a, b) => match (&**a, &**b) {
                (SetE::Numbers('ℤ'), SetE::Interval { lo: Expr::Num(v), hi, lo_open: false, .. }) if hi.infinity_sign() == Some(1) && v.fract() == 0.0 && (0.0..=1.0).contains(v) => *v as i64,
                _ => return None,
            },
            _ => return None,
        };
        low.push((var.clone(), from));
        let head = inner.strip_prefix("@forall")?;
        inner = head[crate::views::set_of_sets::matching(head)? + 1..].trim_start();
        now = body;
    }
    let Formula::Chain(c) = now else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    if mapped_index(source) || sequences(l, params).is_empty() && sequences(r, params).is_empty() {
        return None;
    }
    let open = |e: &Expr| pairs(&crate::judge::induction::opened(e), params);
    if let Some(found) = super::index_sums::shown_from(&open(l), &open(r), &low, params) {
        return (!found.positive).then(|| (true, String::new()));
    }
    // 番号を 1 から入れた反例は、範囲の中にある
    let space = crate::equation::Space::standard();
    let settings = crate::views::Settings::default();
    let row = row(&Row { source: inner, params, space: &space, view: crate::expand::view_box(), flat: true, coarse: false, draw: true, settings: &settings })?;
    match row {
        Shaped::Scene(s) => s.kind.split_once("（偽）。反例: ").map(|(_, at)| (false, at.to_string())),
        _ => None,
    }
}

/// 端の短い式の文
fn plain(e: &Expr) -> String {
    match e {
        Expr::Num(v) => shown(*v),
        Expr::Var(v) => crate::expand::screen_name(v).to_string(),
        Expr::Bin(BinOp::Add, a, b) => format!("{} + {}", plain(a), plain(b)),
        Expr::Bin(BinOp::Sub, a, b) => format!("{} − {}", plain(a), plain(b)),
        Expr::Bin(BinOp::Mul, a, b) => format!("{}{}", plain(a), plain(b)),
        _ => "書いた端".into(),
    }
}

/// 番号の中に、番号の文字でない名前の呼び出し $\sigma(k)$ があるか
fn mapped_index(s: &str) -> bool {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(s) else { return false };
    (0..s.len_tokens()).any(|k| {
        let Some(Tok::Var(v)) = s.tok(k) else { return false };
        let index = |o: &usize| o.checked_sub(1).is_some_and(|o| s.tok(o) == Some(&Tok::Sub));
        s.tok(k + 1) == Some(&Tok::LParen) && !matches!(v.as_str(), "i" | "j" | "k" | "l" | "m" | "n") && s.around(k).iter().any(index)
    })
}

/// 行の答え。決めていない数列の、番号の文字の入った和・積・差分の等式でなければ None
pub(super) fn row(row: &Row) -> Option<Shaped> {
    let differences = ["@lap", "@findiff", "@backdiff", "@grad"].iter().any(|w| row.source.contains(w)).then(|| differences(row.source)).flatten();
    let s = differences.as_deref().unwrap_or(row.source);
    if !s.contains('=') || !s.contains("_(") || s.contains('∞') || super::letters::outside_heads(s).contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;".contains(c)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let ([chain], params) = (chains.as_slice(), row.params) else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    // a_{σ(k)} の σ は、番号を写す関数。積 σ·k と読まない
    if mapped_index(s) {
        return None;
    }
    // 端を略した Σ_{i<j}・Σ_i は、同じ行のほかの和の端で
    let ends = RefCell::new(Vec::<(Expr, Expr)>::new());
    for e in [l, r] {
        e.rewrite(&|x| {
            if let Expr::Binder { op, args, .. } = x {
                if let ("sum" | "prod", [lo, hi]) = (op.as_str(), args.as_slice()) {
                    let pair = (lo.clone(), hi.clone());
                    if !ends.borrow().contains(&pair) {
                        ends.borrow_mut().push(pair);
                    }
                }
            }
            None
        });
    }
    // 条件で書いた 1≤i<j≤n の両端も
    for e in [l, r] {
        e.rewrite(&|x| {
            if let Some(pair) = super::index_sums::edges(x).filter(|p| !ends.borrow().contains(p)) {
                ends.borrow_mut().push(pair);
            }
            None
        });
    }
    // 外の番号で決まる内側の端は数えない
    let moving = RefCell::new(Vec::new());
    [l, r].iter().for_each(|e| {
        e.rewrite(&|x| {
            if let Expr::Binder { var, .. } = x {
                moving.borrow_mut().push(var.clone());
            }
            moving.borrow_mut().extend(super::index_sums::summed_letters(x).unwrap_or_default());
            None
        });
    });
    let moving = moving.into_inner();
    let mut ranges = ends.into_inner();
    ranges.retain(|(lo, hi)| !moving.iter().any(|v| lo.uses_var(v) || hi.uses_var(v)));
    let filled = Cell::new(false);
    let whole_range = |e: &Expr| if let [pair] = ranges.as_slice() { super::index_sums::completed(e, pair, params, &filled) } else { e.clone() };
    // 部分和 S_n=Σa_k のように決めた数列は、右辺に開く
    let written = (l, r);
    let (l, r) = (&pairs(&crate::judge::induction::opened(&whole_range(l)), params), &pairs(&crate::judge::induction::opened(&whole_range(r)), params));
    let summed = |e: &Expr| {
        let hit = Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if op == "sum" || op == "prod") || matches!(x, Expr::Op { op, .. } if op == "sumset" || op == "prodset"));
            None
        });
        hit.get()
    };
    if differences.is_none() && !s.contains('…') && !summed(l) && !summed(r) {
        return None;
    }
    // S_n = Σ a_k は、S の定義
    if differences.is_none() && matches!(written.0, Expr::Var(_) | Expr::Index { .. } | Expr::Apply { .. }) {
        return None;
    }
    let mut names = sequences(l, params);
    let right = sequences(r, params);
    names.sort();
    // 片側だけの数列は、数列を決める条件かもしれないので、どの数列でも成り立つと示せるときだけ
    let fixed = names.is_empty() != right.is_empty();
    if fixed {
        names.extend(right.iter().cloned());
    } else if names.is_empty() || !names.iter().all(|n| right.contains(n)) || right.iter().any(|n| !names.contains(n)) {
        return None;
    }
    // 番号の文字は、和の端・項の番号に出てくるもの。ほかは数
    let mut free = Vec::new();
    [l, r].iter().for_each(|e| e.collect_vars(&mut free));
    let bound = RefCell::new(Vec::new());
    for e in [l, r] {
        e.rewrite(&|x| {
            bound.borrow_mut().extend(super::index_sums::summed_letters(x).unwrap_or_default());
            None
        });
    }
    let bound = bound.into_inner();
    free.retain(|v| !bound.contains(v) && !names.contains(v) && !params.contains_key(v) && !crate::expand::is_defined(v) && term(&Expr::Var(v.clone()), params).is_none());
    free.sort();
    free.dedup();
    if free.iter().any(|v| v.chars().count() > 1 && !matches!(v.as_str(), "alpha" | "beta" | "gamma" | "lambda" | "mu")) {
        return None;
    }
    let ends = RefCell::new(Vec::new());
    for e in [l, r] {
        e.rewrite(&|x| {
            match x {
                Expr::Binder { args, .. } => args.iter().for_each(|a| a.collect_vars(&mut ends.borrow_mut())),
                Expr::Index { index, .. } => index.collect_vars(&mut ends.borrow_mut()),
                Expr::Op { op, args } if matches!(op.as_str(), "sumset" | "prodset") => {
                    if let Some(Expr::Cond(f)) = args.get(1) {
                        f.collect_vars(&mut ends.borrow_mut());
                    }
                }
                _ => {}
            }
            None
        });
    }
    let ends = ends.into_inner();
    let whole: Vec<String> = free.iter().filter(|v| ends.contains(v)).cloned().collect();
    if whole.is_empty() {
        return None;
    }
    let title = |v: &String| crate::expand::screen_name(v).to_string();
    let all = names.iter().map(title).collect::<Vec<_>>().join("、");
    let note = match ranges.as_slice() {
        [(lo, hi)] if filled.get() => format!("（範囲を略した和の番号は、ほかの和と同じ {} から {} までと読みました）", plain(lo), plain(hi)),
        _ => String::new(),
    };
    let say = |k: String| Some(Shaped::Scene(Scene::new(k + &note)));
    if let [n] = whole.as_slice() {
        if let Some(from) = induction(l, r, n, &free, params) {
            let rest: Vec<String> = free.iter().filter(|v| *v != n).map(title).collect();
            let rest = if rest.is_empty() { String::new() } else { format!("、どの {}", rest.join("、")) };
            let n = title(n);
            return say(format!("成り立つ（真）。どの数列 {all}{rest} と {from} 以上のどの整数 {n} でも（{n} を 1 つ増やしたときに増える分が両辺で同じで、{n} = {from} でも同じ）"));
        }
    }
    if let Some((l, r, a, b)) = from_one(l, r, &whole, params) {
        if let Some(from) = induction(&l, &r, &b, &free, params) {
            let (a, b) = (title(&a), title(&b));
            let when = match from - 1 {
                0 => format!("{b} ≧ {a}"),
                k if k > 0 => format!("{b} ≧ {a} + {k}"),
                k => format!("{b} ≧ {a} − {}", -k),
            };
            return say(format!("成り立つ（真）。どの数列 {all} とどの整数 {a}、{b} （{when}）でも（{b} を 1 つ増やしたときに増える分が両辺で同じで、いちばん小さい {b} でも同じ）"));
        }
    }
    // Δa_n=a_{n+1}-a_n のような、和の無い等式
    if let ([n], true) = (whole.as_slice(), differences.is_some()) {
        if let (Some(a), Some(b)) = (letters_for_terms(l, n, params), letters_for_terms(r, n, params)) {
            let mut names = free.clone();
            a.collect_vars(&mut names);
            b.collect_vars(&mut names);
            names.sort();
            names.dedup();
            names.retain(|x| !params.contains_key(x));
            if proved(&a, &b, &names, std::slice::from_ref(n), params) {
                return say(format!("成り立つ（真）。どの数列 {all} とどの整数 {} でも（差分を定義の式に開くと、両辺が同じ）", title(n)));
            }
        }
    }
    // 重なった和・条件で書いた和・積は、項ごとの係数を比べて
    if let Some(found) = super::index_sums::shown(l, r, params) {
        let list = |v: Vec<String>| v.join("、");
        let ints = list(whole.iter().map(title).collect());
        let rest = list(free.iter().filter(|v| !whole.contains(v)).map(title).collect());
        let rest = if rest.is_empty() { rest } else { format!("、どの {rest}") };
        let which = if found.positive { "どの項も正の、どの数列" } else { "どの数列" };
        return say(format!("成り立つ（真）。{which} {all}{rest} とどの整数 {ints} でも（{}。和・積の下の端 ≦ 上の端 + 1 のとき）", if found.product { "両辺の対数で、同じ項に掛かる係数を番号の大小の場合ごとに比べると、どれも同じ" } else { "同じ項の積に掛かる係数を番号の大小の場合ごとに比べると、どれも同じ" }));
    }
    if fixed {
        return None;
    }
    // 数を入れて比べる
    let mut good = 0;
    for trial in 0..12 {
        let mut at: Vec<(String, f64)> = whole.iter().enumerate().map(|(j, n)| (n.clone(), (1 + trial / 2 + 2 * j) as f64)).collect();
        at.extend(free.iter().filter(|v| !whole.contains(v)).enumerate().map(|(j, v)| (v.clone(), (2 + (trial + j) % 3) as f64)));
        let (Some(p), Some(q)) = (opened(l, &at, params), opened(r, &at, params)) else { continue };
        let used = RefCell::new(Vec::<(String, Vec<i64>, f64)>::new());
        let value = |e: &Expr| {
            let bad = Cell::new(false);
            let e = e.rewrite(&|x| {
                let (name, index) = term(x, params)?;
                let whole = |e: &Expr| number(e, params).map(|v| v.0).filter(|v| v.fract() == 0.0).map(|v| v as i64);
                let index = if let Expr::Tuple(v) = &index { v.iter().map(whole).collect::<Option<Vec<i64>>>() } else { whole(&index).map(|k| vec![k]) };
                let Some(k) = index else {
                    bad.set(true);
                    return None;
                };
                // スライダーで決めた項 F_1=1 は、その値
                let set = if let [one] = k.as_slice() { params.get(&format!("{name}{one}")).map(|v| v.re) } else { None };
                let v = set.unwrap_or_else(|| sample(names.iter().position(|n| *n == name).unwrap_or(0), k.iter().fold(0, |s, k| s * 6 + k), trial));
                if !used.borrow().iter().any(|u| u.0 == name && u.1 == k) {
                    used.borrow_mut().push((name, k, v));
                }
                Some(Expr::Num(v))
            });
            if bad.get() { None } else { number(&e, params) }
        };
        let (Some(a), Some(b)) = (value(&p), value(&q)) else { continue };
        if (a.0 - b.0).abs() > 1e-7 * a.0.abs().max(b.0.abs()).max(1.0) {
            let mut used = used.into_inner();
            used.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
            let when = at.iter().map(|(n, v)| format!("{} = {}", title(n), shown(*v))).chain(used.iter().map(|(n, k, v)| {
                let k = if let [k] = k.as_slice() { k.to_string() } else { format!("({})", k.iter().map(i64::to_string).collect::<Vec<_>>().join(",")) };
                format!("{}_{k} = {}", title(n), shown(*v))
            })).collect::<Vec<_>>().join("、");
            return say(format!("いつでも成り立つ式ではありません（偽）。反例: {when} のとき、左辺 {}・右辺 {}", shown(a.0), shown(b.0)));
        }
        good += 1;
    }
    (good > 0).then(|| say(format!("調べた {good} 組の数列と番号では成り立つ（すべてで成り立つかは決められません）"))).flatten()
}
