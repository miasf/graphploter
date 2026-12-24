//! 漸化式の項に付いた条件（$\forall n\in\mathbb N,\ \lvert z_n\rvert\le2$ など）を、番号を 1 つずつ進める節 [`crate::orbit::OP`] にする
//! （文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」）。前は、番号ごとに項の式を初項から作り直し、60 本の条件にしていた。
//!
//! - 条件に出る数列から始め、規則の中の数列をたどって集める（$u$ と $v$ の組・前の 2 項を使う規則も）
//! - 状態は「番号の新しい順に何項か」。規則と初項の複素数は、1 回分だけ実部と虚部に分ける
//! - 受けない形（場合分け・$a_{2n}$ のような番号・規則の中の Σ や ∫・等式や別の量化の入った条件）は None で、今までの道に任せる

use crate::expand::{current_defs, expand, explicit_term, seq_def, sequence_index, sliders};
use crate::functions::Func;
use crate::orbit::{self, Kind};
use crate::parser::{uses_i, BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::set_image::complex::{is, parts};

/// 状態の成分の数の上限（複素数は 2 つ）
const PARTS: usize = 8;
/// 状態がそろう前の番号を、項の式で直に書く個数の上限
const EARLY: i64 = 4;
/// 実部と虚部の式に開く整数乗
const POWER: f64 = 8.0;

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn squared(e: Expr) -> Expr {
    bin(BinOp::Pow, e, Expr::Num(2.0))
}

/// 調べる番号
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Numbers {
    /// 小さい順の番号（`endless` なら初めの番号だけ）
    pub list: Vec<i64>,
    /// 終わりの無い範囲か
    pub endless: bool,
}

/// 番号の範囲（有限集合・ℕ・$\{n\in\mathbb N\mid n\ge k\}$）。読めなければ None
pub(crate) fn numbers(range: &SetE) -> Option<Numbers> {
    let whole = |e: &Expr| match crate::expand::expand(e, &sliders()).ok()? {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => Some(v as i64),
        Expr::Neg(a) => if let Expr::Num(v) = *a { (v.fract() == 0.0 && v.abs() < 1e9).then_some(-v as i64) } else { None },
        _ => None,
    };
    match range {
        SetE::Numbers('ℕ') => Some(Numbers { list: vec![1], endless: true }),
        SetE::Finite(v) => {
            let mut list = v.iter().map(whole).collect::<Option<Vec<_>>>()?;
            list.sort_unstable();
            list.dedup();
            (!list.is_empty()).then_some(Numbers { list, endless: false })
        }
        // n ≥ 3 と書いた範囲 ℤ ∩ [3, ∞)
        SetE::Inter(a, b) => {
            let (all, span) = if matches!(**a, SetE::Numbers(_)) { (a, b) } else { (b, a) };
            let (SetE::Numbers(c @ ('ℕ' | 'ℤ')), SetE::Interval { lo, hi, lo_open, hi_open }) = (&**all, &**span) else { return None };
            let first = if *c == 'ℕ' { 1 } else { i64::MIN };
            let lo = if lo.infinity_sign() == Some(-1) { first } else { (whole(lo)? + i64::from(*lo_open)).max(first) };
            if lo == i64::MIN {
                return None;
            }
            if hi.infinity_sign() == Some(1) {
                return Some(Numbers { list: vec![lo], endless: true });
            }
            let hi = whole(hi)? - i64::from(*hi_open);
            (lo <= hi && hi - lo < 1_000_000).then(|| Numbers { list: (lo..=hi).collect(), endless: false })
        }
        SetE::Builder { point: Expr::Var(n), cond } => {
            let (mut lo, mut hi, mut inside) = (None::<i64>, None::<i64>, false);
            let mut parts = Vec::new();
            crate::relation::conjuncts(cond, &mut parts);
            for p in &parts {
                match p {
                    Formula::In(Expr::Var(v), SetE::Numbers(c @ ('ℕ' | 'ℤ'))) if v == n => {
                        inside = true;
                        if *c == 'ℕ' {
                            lo = Some(lo.map_or(1, |l| l.max(1)));
                        }
                    }
                    Formula::Chain(c) => {
                        for (k, rel) in c.rels.iter().enumerate() {
                            let me = |e: &Expr| matches!(e, Expr::Var(v) if v == n);
                            let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                            // n rel k の向きに
                            let (k, rel) = if me(a) {
                                (whole(b)?, *rel)
                            } else if me(b) {
                                (whole(a)?, flip(*rel))
                            } else {
                                return None;
                            };
                            match rel {
                                Rel::Ge => lo = Some(lo.map_or(k, |l| l.max(k))),
                                Rel::Gt => lo = Some(lo.map_or(k + 1, |l| l.max(k + 1))),
                                Rel::Le => hi = Some(hi.map_or(k, |h| h.min(k))),
                                Rel::Lt => hi = Some(hi.map_or(k - 1, |h| h.min(k - 1))),
                                Rel::Eq => return None,
                            }
                        }
                    }
                    _ => return None,
                }
            }
            let lo = lo.filter(|_| inside)?;
            match hi {
                Some(hi) if lo <= hi && hi - lo < 1_000_000 => Some(Numbers { list: (lo..=hi).collect(), endless: false }),
                Some(_) => None,
                None => Some(Numbers { list: vec![lo], endless: true }),
            }
        }
        _ => None,
    }
}

fn flip(r: Rel) -> Rel {
    match r {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

/// 数列 1 つ: 名前・規則の番号の文字・規則の左辺のずれ・右辺・持つ項の数
struct Track {
    name: String,
    var: String,
    shift: i64,
    rule: Expr,
    held: i64,
}

/// 漸化式の系: 数列と、条件の番号のずれの最大
pub(crate) struct System {
    tracks: Vec<Track>,
    /// 状態のいちばん新しい項は、番号 n + `ahead` の項
    ahead: i64,
}

/// 番号の式で決まる数列の項を、その式に
fn plain(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Index { name, index } => explicit_term(name, index),
        _ => None,
    })
}

/// 式の中の、番号 `var` で動く項（数列の名前と、番号のずれ）。番号が 1 段ずつでなければ None
fn terms(e: &Expr, var: &str) -> Option<Vec<(String, i64)>> {
    let found = std::cell::RefCell::new(Some(Vec::new()));
    e.rewrite(&|x| {
        if let Expr::Index { name, index } = x {
            if index.uses_var(var) {
                let step = sequence_index(index, var).filter(|s| s.0 == 1 && seq_def(name).is_some());
                let mut f = found.borrow_mut();
                match (step, f.as_mut()) {
                    (Some((_, d)), Some(v)) => v.push((name.clone(), d)),
                    _ => *f = None,
                }
            }
        }
        None
    });
    found.into_inner()
}

fn has_binder(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { .. } | Expr::Op { .. } | Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }));
        None
    });
    found.get()
}

impl System {
    /// 式の並びに出る、番号 `var` の項の系
    pub(crate) fn of(exprs: &[Expr], var: &str) -> Option<System> {
        let mut used = Vec::new();
        for e in exprs {
            if has_binder(e) {
                return None;
            }
            used.extend(terms(e, var)?);
        }
        let ahead = used.iter().map(|u| u.1).max()?;
        let defs = current_defs();
        let mut tracks: Vec<Track> = Vec::new();
        let mut todo: Vec<(String, i64)> = used.into_iter().map(|(n, d)| (n, ahead - d + 1)).collect();
        while let Some((name, held)) = todo.pop() {
            if let Some(t) = tracks.iter_mut().find(|t| t.name == name) {
                t.held = t.held.max(held);
                continue;
            }
            let (v, shift, body) = defs.seq(&name)?.plain_step()?;
            let rule = plain(body);
            if has_binder(&rule) || tracks.len() >= PARTS {
                return None;
            }
            let mut back = 1;
            for (other, d) in terms(&rule, v)? {
                // 同じ番号の項を使う規則（v_{n+1} = u_{n+1} + 1）は、順番が要るので受けない
                let j = shift - d;
                if j < 1 {
                    return None;
                }
                if other == name {
                    back = back.max(j);
                } else {
                    todo.push((other, j));
                }
            }
            tracks.push(Track { name, var: v.to_string(), shift, rule, held: held.max(back) });
        }
        (tracks.iter().map(|t| t.held).sum::<i64>() <= PARTS as i64).then_some(System { tracks, ahead })
    }

    fn slot(&self, name: &str, back: i64) -> Option<Expr> {
        let mut at = 0;
        for t in &self.tracks {
            if t.name == name {
                return (0..t.held).contains(&back).then(|| Expr::Var(state(at + back as usize)));
            }
            at += t.held as usize;
        }
        None
    }

    /// 項を状態に置き換えた条件の式（番号は [`orbit::INDEX`]）
    fn read(&self, e: &Expr, var: &str) -> Expr {
        let e = e.rewrite(&|x| match x {
            Expr::Index { name, index } if index.uses_var(var) => self.slot(name, self.ahead - sequence_index(index, var)?.1),
            _ => None,
        });
        e.substitute(&|v| (v == var).then(|| Expr::Var(orbit::INDEX.into())))
    }

    /// 状態のそろう初めの番号・そのときの状態の式・1 つ進める式（番号は、進む前の状態の番号 n）
    fn motion(&self) -> Option<(i64, Vec<Expr>, Vec<Expr>)> {
        let (defs, params) = (current_defs(), sliders());
        let firsts = self.tracks.iter().map(|t| defs.first_known_term(&t.name, &params)).collect::<Option<Vec<_>>>()?;
        let clock = self.tracks.iter().zip(&firsts).map(|(t, f)| f + t.held - 1).max()?;
        let (mut starts, mut rules) = (Vec::new(), Vec::new());
        for t in &self.tracks {
            for back in 0..t.held {
                starts.push(expand(&Expr::Index { name: t.name.clone(), index: Box::new(Expr::Num((clock - back) as f64)) }, &params).ok()?);
                if back > 0 {
                    rules.push(self.slot(&t.name, back - 1)?);
                    continue;
                }
                // a_{v + shift} を作る: 進む前の状態の新しい番号は v + shift − 1
                let rule = t.rule.rewrite(&|x| match x {
                    Expr::Index { name, index } if index.uses_var(&t.var) => self.slot(name, t.shift - 1 - sequence_index(index, &t.var)?.1),
                    _ => None,
                });
                let from = bin(BinOp::Add, Expr::Var(orbit::INDEX.into()), Expr::Num((self.ahead + 1 - t.shift) as f64));
                let rule = rule.substitute(&|v| (*v == t.var).then(|| from.clone()));
                rules.push(expand(&rule, &params).ok()?);
            }
            crate::expand::note_used(&t.name);
        }
        Some((clock - self.ahead, starts, rules))
    }
}

/// 分ける前の状態の名前
fn state(k: usize) -> String {
    format!("#s{k}")
}

/// 番号ごとの条件の余裕（0 以下・狭義なら 0 より小さいとき成り立つ）と、狭義か。等式・別の量化・狭義の混じった「または」は None
fn margin(f: &Formula, positive: bool) -> Option<(Expr, bool)> {
    let join = |v: Vec<(Expr, bool)>, all: bool| -> Option<(Expr, bool)> {
        let strict = v.first()?.1;
        if v.iter().any(|m| m.1 != strict) {
            return None;
        }
        let f = if all { Func::Max } else { Func::Min };
        Some((v.into_iter().map(|m| m.0).reduce(|a, b| Expr::Call(f, vec![a, b]))?, strict))
    };
    match f {
        Formula::Not(g) => margin(g, !positive),
        Formula::And(v) => join(v.iter().map(|g| margin(g, positive)).collect::<Option<_>>()?, positive),
        Formula::Or(v) => join(v.iter().map(|g| margin(g, positive)).collect::<Option<_>>()?, !positive),
        Formula::Implies(a, b) => join(vec![margin(a, !positive)?, margin(b, positive)?], !positive),
        Formula::Chain(c) => {
            let links = c.rels.iter().enumerate().map(|(k, r)| link(&c.exprs[k], *r, &c.exprs[k + 1], positive)).collect::<Option<_>>()?;
            join(links, positive)
        }
        _ => None,
    }
}

fn link(a: &Expr, rel: Rel, b: &Expr, positive: bool) -> Option<(Expr, bool)> {
    let rel = match (rel, positive) {
        (Rel::Eq, _) => return None,
        (r, true) => r,
        (Rel::Lt, false) => Rel::Ge,
        (Rel::Le, false) => Rel::Gt,
        (Rel::Gt, false) => Rel::Le,
        (Rel::Ge, false) => Rel::Lt,
    };
    let (lo, hi) = if matches!(rel, Rel::Lt | Rel::Le) { (a, b) } else { (b, a) };
    // 両辺が 0 以上と分かるときは 2 乗して、根号の無い式に
    let size = |e: &Expr| match e {
        Expr::Num(v) if *v >= 0.0 => Some(Expr::Num(v * v).to_owned()).filter(|_| (v * v).fract() == 0.0).or_else(|| Some(squared(e.clone()))),
        Expr::Const(Constant::Pi | Constant::E) => Some(squared(e.clone())),
        Expr::Call(Func::Abs, _) => Some(squared(e.clone())),
        _ => None,
    };
    let has_abs = |e: &Expr| matches!(e, Expr::Call(Func::Abs, _));
    let g = match (size(lo), size(hi)) {
        (Some(p), Some(q)) if has_abs(lo) || has_abs(hi) => bin(BinOp::Sub, p, q),
        _ => bin(BinOp::Sub, lo.clone(), hi.clone()),
    };
    Some((g, matches!(rel, Rel::Lt | Rel::Gt)))
}

/// 実数の成分に分けた系（初項・規則・余裕）。余裕が実数にならなければ None
fn real_parts(starts: &[Expr], rules: &[Expr], margin: &Expr) -> Option<(Vec<Expr>, Vec<Expr>, Expr)> {
    let params = sliders();
    let real = |n: &str| params.get(n).is_none_or(|v| v.im == 0.0);
    let mut wide = vec![false; starts.len()];
    let second = |k: usize| format!("#s{k}i");
    let split = |e: &Expr, wide: &[bool]| {
        let e = e.substitute(&|v| {
            let k = v.strip_prefix("#s")?.parse::<usize>().ok()?;
            wide[k].then(|| bin(BinOp::Add, Expr::Var(v.into()), bin(BinOp::Mul, Expr::Const(Constant::I), Expr::Var(second(k)))))
        });
        let e = e.rewrite(&|x| match x {
            // |u|² は根号の無い式に、z⁵〜z⁸ は積に
            Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
                (Expr::Call(Func::Abs, u), Expr::Num(2.0)) if u.len() == 1 => {
                    let (p, q) = parts(&open_powers(&u[0]), &real);
                    Some(if is(&q, 0.0) { squared(p) } else { bin(BinOp::Add, squared(p), squared(q)) })
                }
                _ => None,
            },
            _ => None,
        });
        let (p, q) = parts(&open_powers(&e), &real);
        (squares(&p), squares(&q))
    };
    loop {
        let mut grown = false;
        for k in 0..starts.len() {
            if !wide[k] && [&starts[k], &rules[k]].iter().any(|e| !is(&split(e, &wide).1, 0.0)) {
                wide[k] = true;
                grown = true;
            }
        }
        if !grown {
            break;
        }
    }
    let (g, im) = split(margin, &wide);
    if !is(&im, 0.0) || uses_i(&g) {
        return None;
    }
    // 状態の成分の番号
    let mut names = Vec::new();
    for (k, w) in wide.iter().enumerate() {
        names.push(state(k));
        if *w {
            names.push(second(k));
        }
    }
    if names.len() > PARTS {
        return None;
    }
    let place = |e: Expr| e.substitute(&|v| names.iter().position(|n| n == v).map(orbit::slot));
    let (mut first, mut step) = (Vec::new(), Vec::new());
    for k in 0..starts.len() {
        let ((a, b), (p, q)) = (split(&starts[k], &wide), split(&rules[k], &wide));
        first.push(place(a));
        step.push(place(p));
        if wide[k] {
            first.push(place(b));
            step.push(place(q));
        }
    }
    Some((first, step, place(g)))
}

/// $z^5$〜$z^8$ を、2 乗をくり返す積に（虚数単位の入った底だけ）
fn open_powers(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, a, b) if uses_i(a) => match **b {
            Expr::Num(n) if n.fract() == 0.0 && n > 4.0 && n <= POWER => {
                let a = open_powers(a);
                let two = squared(a.clone());
                let four = squared(two.clone());
                let mut out = four.clone();
                if n >= 8.0 {
                    return Some(squared(four));
                }
                if n % 4.0 >= 2.0 {
                    out = bin(BinOp::Mul, out, two);
                }
                if n % 2.0 == 1.0 {
                    out = bin(BinOp::Mul, out, a);
                }
                Some(out)
            }
            _ => None,
        },
        _ => None,
    })
}

/// $u\cdot u$ を $u^2$ に（区間演算で、負の側が出ないように）
fn squares(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Mul, a, b) if a == b => Some(squared(squares(a))),
        _ => None,
    })
}

/// 規則の全部が、状態の 1 次式で、係数が座標を含まないか（項は座標の 1 次式のまま。今までの道のほうが正確）
fn straight(starts: &[Expr], rules: &[Expr], complex: &[String]) -> bool {
    let known = sliders();
    let fixed = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().all(|n| known.contains_key(n) && !complex.contains(n) || n == orbit::INDEX) && !uses_i(e)
    };
    (0..starts.len()).all(|k| rules.iter().all(|r| !r.uses_var(&state(k)) || crate::diff::diff(r, &state(k)).is_ok_and(|d| fixed(&d))))
}

/// 初項か規則が、座標か集合の文字を使うか（全部が数の数列は、今までの道のまま）。集合の文字 `complex` は、同じ名前のスライダーがあっても動く
fn moves(exprs: &[Expr], complex: &[String]) -> bool {
    let known = sliders();
    let mut v = Vec::new();
    exprs.iter().for_each(|e| e.collect_vars(&mut v));
    v.iter().any(|n| !n.starts_with('#') && (complex.contains(n) || !known.contains_key(n)))
}

/// 複素数を動く名前を、実部と虚部の名前に
fn put(e: &Expr, complex: &[String]) -> Expr {
    e.substitute(&|n| {
        complex.iter().any(|c| c == n).then(|| {
            let part = |p: &str| Expr::Var(format!(" {p} {n}"));
            bin(BinOp::Add, part("Re"), bin(BinOp::Mul, Expr::Const(Constant::I), part("Im")))
        })
    })
}

/// 数列の項の条件 `body` を番号 `range` の全部（`exists` なら、どれか）で調べる 1 本の条件。この形でなければ None。
/// `complex` は、$c\in\mathbb C$ と決めた文字
pub(crate) fn condition(exists: bool, var: &str, range: &SetE, body: &Formula, complex: &[String]) -> Option<Formula> {
    let numbers = numbers(range)?;
    let body = body.rewrite_exprs(&|e| Some(plain(e)));
    // ∀ の「かつ」・∃ の「または」は、条件ごとに分ける
    let pieces: Vec<Formula> = match &body {
        Formula::And(v) if !exists => v.clone(),
        Formula::Or(v) if exists => v.clone(),
        Formula::Chain(c) if !exists && c.rels.len() > 1 => {
            c.rels.iter().enumerate().map(|(k, r)| Formula::Chain(Chain { exprs: vec![c.exprs[k].clone(), c.exprs[k + 1].clone()], rels: vec![*r], pos: vec![0; 2] })).collect()
        }
        f => vec![f.clone()],
    };
    let mut out = Vec::new();
    for f in &pieces {
        let (g, strict) = margin(f, true)?;
        let kind = if exists { Kind::Any } else { Kind::All };
        let (node, early) = node(kind, &numbers, var, &g, complex)?;
        let rel = if strict { Rel::Lt } else { Rel::Le };
        out.extend(early.into_iter().map(|k| crate::logic::substitute(f, &|n: &str| (n == var).then(|| Expr::Num(k as f64)))));
        if let Some(node) = node {
            out.push(Formula::Chain(Chain { exprs: vec![node, Expr::Num(0.0)], rels: vec![rel], pos: vec![0; 2] }));
        }
    }
    if numbers.endless {
        let (sym, first, last) = (if exists { "∃" } else { "∀" }, numbers.list[0], numbers.list[0] - 1 + orbit::steps());
        let say = if exists {
            format!("塗った点は、条件に合う番号が見つかった点。塗っていない点は {last} 番目までに見つからなかった")
        } else {
            format!("塗っていない点は、条件を破る番号が見つかった点。塗った点は {last} 番目までは成り立つ（その先は調べていない）")
        };
        crate::expand::add_note(&format!("{sym}{var} は {var} = {first}〜{last} まで調べた近似。{say}"));
    }
    Some(match out.len() {
        1 => out.remove(0),
        _ if exists => Formula::Or(out),
        _ => Formula::And(out),
    })
}

/// 条件に合う初めの番号の式（$\min\{n\in\mathbb N\mid\lvert z_n\rvert>2\}$。無い点は値なし）
pub(crate) fn first_index(var: &str, range: &SetE, body: &Formula) -> Option<Expr> {
    let numbers = numbers(range)?;
    let (g, strict) = margin(&body.rewrite_exprs(&|e| Some(plain(e))), true)?;
    match node(if strict { Kind::FirstStrict } else { Kind::First }, &numbers, var, &g, &[])? {
        (Some(node), early) if early.is_empty() => Some(node),
        _ => None,
    }
}

/// 節と、状態がそろう前なので項の式で直に書く番号
fn node(kind: Kind, numbers: &Numbers, var: &str, g: &Expr, complex: &[String]) -> Option<(Option<Expr>, Vec<i64>)> {
    node_of(kind, numbers, var, g, complex, false)
}

/// [`node`]。`tail` なら、1 次式の規則も受け、状態がそろう前の番号は調べない
fn node_of(kind: Kind, numbers: &Numbers, var: &str, g: &Expr, complex: &[String], tail: bool) -> Option<(Option<Expr>, Vec<i64>)> {
    let system = System::of(std::slice::from_ref(g), var)?;
    let (from, starts, rules) = system.motion()?;
    let g = expand(&system.read(g, var), &sliders()).ok()?;
    if !moves(&starts, complex) && !moves(&rules, complex) || !tail && straight(&starts, &rules, complex) {
        return None;
    }
    let each = |v: &[Expr]| v.iter().map(|e| put(e, complex)).collect::<Vec<_>>();
    let (starts, rules, g) = real_parts(&each(&starts), &each(&rules), &put(&g, complex))?;
    let early: Vec<i64> = if tail { Vec::new() } else if numbers.endless { (numbers.list[0]..from).collect() } else { numbers.list.iter().copied().filter(|n| *n < from).collect() };
    if early.len() as i64 > EARLY {
        return None;
    }
    let rest = if numbers.endless {
        orbit::Range::Span(numbers.list[0].max(from), numbers.list[0] - 1 + orbit::steps())
    } else {
        orbit::Range::List(numbers.list.iter().copied().filter(|n| *n >= from).collect())
    };
    if matches!(&rest, orbit::Range::List(v) if v.is_empty()) {
        return Some((None, early));
    }
    Some((Some(orbit::node(kind, from, &rest, &starts, &rules, &g)), early))
}

// ---- 有界・極限の条件 ----

/// 逃げる半径の証明が無い規則（2 つ組・番号の入る規則・有理式など）で、「飛んでいった」とみなす大きさ
const FAR: f64 = 1e6;

/// 条件の中の、漸化式の項の有界・極限（$\exists M\ \forall n\ \lvert z_n\rvert\le M$・$\lim z_n=0$・$\lim\lvert z_n\rvert=\infty$・$\sup_n\lvert z_n\rvert<\infty$）を、
/// 番号を進める条件に直した条件。直す所が無ければ None
pub(crate) fn settled(cond: &Formula, complex: &[String]) -> Option<Formula> {
    let go = |f: &Formula| settled(f, complex);
    let any = |v: &[Formula]| -> Option<Vec<Formula>> {
        let new: Vec<Option<Formula>> = v.iter().map(go).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, f)| n.unwrap_or_else(|| f.clone())).collect())
    };
    let found = crate::expand::trial(|| bounded(cond, complex).or_else(|| limit(cond, complex)).or_else(|| each_term(cond, complex)));
    if found.is_some() {
        return found;
    }
    match cond {
        Formula::And(v) => any(v).map(Formula::And),
        Formula::Or(v) => any(v).map(Formula::Or),
        Formula::Not(a) => go(a).map(|a| Formula::Not(Box::new(a))),
        _ => None,
    }
}

/// $\forall n$・$\exists n$ の条件。集合の点を入れる前に直す（項の中に隠れた座標 x には、後から値を入れられない）
fn each_term(f: &Formula, complex: &[String]) -> Option<Formula> {
    let Formula::Quant { exists, var, range: Some(range), body } = f else { return None };
    if let Some(f) = condition(*exists, var, range, body, complex) {
        return Some(f);
    }
    // 係数が数の 1 次式の規則（$a_{n+1}=a_n+a_{n-1}$）は、番号ごとの条件に開いて、項を座標の 1 次式に
    let exprs = std::cell::RefCell::new(Vec::new());
    body.rewrite_exprs(&|e| {
        exprs.borrow_mut().push(plain(e));
        None
    });
    let (_, starts, rules) = System::of(&exprs.into_inner(), var)?.motion()?;
    if !moves(&starts, complex) && !moves(&rules, complex) || !straight(&starts, &rules, complex) {
        return None;
    }
    let params = sliders();
    let term = |e: &Expr| match e {
        Expr::Index { name, index } if seq_def(name).is_some() && !index.uses_var(var) => expand(e, &params).ok(),
        _ => None,
    };
    Some(crate::logic::term_by_term(*exists, var, range, body, complex)?.rewrite_exprs(&|e| Some(e.rewrite(&term))))
}

/// $\lvert a_{n+d}\rvert$ の中の項（絶対値の中が項 1 つの式）
fn sized_term<'e>(e: &'e Expr, n: &str) -> Option<&'e Expr> {
    match e {
        Expr::Call(Func::Abs, v) if v.len() == 1 && matches!(&v[0], Expr::Index { index, .. } if index.uses_var(n)) => Some(&v[0]),
        _ => None,
    }
}

fn endless(e: &Expr) -> bool {
    e.infinity_sign() == Some(1)
}

fn bounded(f: &Formula, complex: &[String]) -> Option<Formula> {
    let (n, term) = match f {
        // ∃M ∀n |z_n| ≤ M
        Formula::Quant { exists: true, var: m, range, body } if any_size(range.as_deref()) => {
            let Formula::Quant { exists: false, var: n, range: Some(over), body } = &**body else { return None };
            if !numbers(over)?.endless {
                return None;
            }
            let Formula::Chain(c) = &**body else { return None };
            let me = |e: &Expr| matches!(e, Expr::Var(v) if v == m);
            match (&c.exprs[..], &c.rels[..]) {
                ([a, b], [Rel::Le | Rel::Lt]) if me(b) => (n, sized_term(a, n)?),
                ([a, b], [Rel::Ge | Rel::Gt]) if me(a) => (n, sized_term(b, n)?),
                _ => return None,
            }
        }
        // sup{|z_n| ∣ n ∈ ℕ} < ∞
        Formula::Chain(c) => {
            let (e, top) = match (&c.exprs[..], &c.rels[..]) {
                ([a, b], [Rel::Lt]) => (a, b),
                ([a, b], [Rel::Gt]) => (b, a),
                _ => return None,
            };
            let Expr::Op { op, args } = e else { return None };
            let ([Expr::Cond(s)], "supof", true) = (&args[..], op.as_str(), endless(top)) else { return None };
            let Formula::Set(SetE::Builder { point, cond }) = &**s else { return None };
            let Formula::In(Expr::Var(n), over) = &**cond else { return None };
            if !numbers(over)?.endless {
                return None;
            }
            (n, sized_term(point, n)?)
        }
        _ => return None,
    };
    let far = Far::of(term, n)?;
    let g = bin(BinOp::Sub, squared(Expr::Call(Func::Abs, vec![term.clone()])), squared(far.radius.clone()));
    let out = held(Kind::All, n, &g, Rel::Le, complex)?;
    let last = orbit::steps();
    crate::expand::add_note(&if far.proved {
        format!("有界かを {n} = 1〜{last} で調べた近似。塗っていない点は、{last} 番目までに逃げる半径を超えた（必ず ∞ へ行く）。塗った点は {last} 番目までに超えなかった")
    } else {
        format!("有界かを {n} = 1〜{last} で調べた近似。塗っていない点は、大きさが 10⁶ を超えたので有界でないとみなした（この規則には、必ず ∞ へ行くという証明が無い）")
    });
    Some(out)
}

/// 上から抑える数 M の範囲（大きさに上限の無いもの: 範囲なし・ℝ・ℕ・(0, ∞) など）
fn any_size(range: Option<&SetE>) -> bool {
    match range {
        None | Some(SetE::Numbers('ℝ' | 'ℕ' | 'ℤ' | 'ℚ')) => true,
        Some(SetE::Interval { hi, .. }) => endless(hi),
        _ => false,
    }
}

/// 余裕 g の 1 本の条件（状態がそろう前の番号は調べない: 有界・極限は、初めの何項かによらない）
fn held(kind: Kind, n: &str, g: &Expr, rel: Rel, complex: &[String]) -> Option<Formula> {
    let node = node_of(kind, &Numbers { list: vec![1], endless: true }, n, g, complex, true)?.0?;
    Some(Formula::Chain(Chain { exprs: vec![node, Expr::Num(0.0)], rels: vec![rel], pos: vec![0; 2] }))
}

/// 前の項 1 つだけの、番号の入らない多項式の規則 $f(z)=\sum a_kz^k$ の係数（座標の式）
fn polynomial_rule(term: &Expr, n: &str) -> Option<Vec<Expr>> {
    let system = System::of(std::slice::from_ref(term), n)?;
    if system.tracks.len() != 1 || system.tracks[0].held != 1 {
        return None;
    }
    let (_, _, rules) = system.motion()?;
    if rules[0].uses_var(orbit::INDEX) {
        return None;
    }
    coefficients(&rules[0], &state(0))
}

/// z の多項式の係数（定数の項から）
fn coefficients(e: &Expr, z: &str) -> Option<Vec<Expr>> {
    const DEGREE: usize = 12;
    use crate::diff::{add, div, mul, neg, sub};
    let zero = Expr::Num(0.0);
    if !e.uses_var(z) {
        return Some(vec![e.clone()]);
    }
    let join = |mut a: Vec<Expr>, mut b: Vec<Expr>, f: &dyn Fn(Expr, Expr) -> Expr| {
        let size = a.len().max(b.len());
        a.resize(size, zero.clone());
        b.resize(size, zero.clone());
        a.into_iter().zip(b).map(|(x, y)| f(x, y)).collect::<Vec<_>>()
    };
    let times = |a: &[Expr], b: &[Expr]| -> Option<Vec<Expr>> {
        if a.len() + b.len() > DEGREE + 2 {
            return None;
        }
        let mut out = vec![zero.clone(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = add(out[i + j].clone(), mul(x.clone(), y.clone()));
            }
        }
        Some(out)
    };
    match e {
        Expr::Var(_) => Some(vec![zero, Expr::Num(1.0)]),
        Expr::Neg(a) => Some(coefficients(a, z)?.into_iter().map(neg).collect()),
        Expr::Bin(BinOp::Add, a, b) => Some(join(coefficients(a, z)?, coefficients(b, z)?, &add)),
        Expr::Bin(BinOp::Sub, a, b) => Some(join(coefficients(a, z)?, coefficients(b, z)?, &sub)),
        Expr::Bin(BinOp::Mul, a, b) => times(&coefficients(a, z)?, &coefficients(b, z)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(z) => Some(coefficients(a, z)?.into_iter().map(|c| div(c, (**b).clone())).collect()),
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(k) if k.fract() == 0.0 && (1.0..=DEGREE as f64).contains(&k) => {
                let a = coefficients(a, z)?;
                (1..k as usize).try_fold(a.clone(), |acc, _| times(&acc, &a))
            }
            _ => None,
        },
        _ => None,
    }
}

/// 逃げる半径
struct Far {
    radius: Expr,
    /// 超えた点は必ず ∞ へ行くと示せるか
    proved: bool,
}

impl Far {
    /// 規則が 2 次以上の多項式なら $R=\max(1,(2+\sum_{k<d}\lvert a_k\rvert)/\lvert a_d\rvert)$。$\lvert z\rvert\ge R$ なら
    /// $\lvert f(z)\rvert\ge\lvert z\rvert^{d-1}(\lvert a_d\rvert\lvert z\rvert-\sum_{k<d}\lvert a_k\rvert)\ge2\lvert z\rvert$ なので、必ず ∞ へ行く。ほかの規則は [`FAR`]
    fn of(term: &Expr, n: &str) -> Option<Far> {
        let zero = Expr::Num(0.0);
        let mut c = polynomial_rule(term, n).unwrap_or_default();
        while c.last() == Some(&zero) {
            c.pop();
        }
        if c.len() < 3 {
            return Some(Far { radius: Expr::Num(FAR), proved: false });
        }
        let size = |e: &Expr| if let Expr::Num(v) = e { Expr::Num(v.abs()) } else { Expr::Call(Func::Abs, vec![e.clone()]) };
        let top = size(&c[c.len() - 1]);
        let rest = c[..c.len() - 1].iter().filter(|a| **a != zero).map(size).fold(Expr::Num(2.0), crate::diff::add);
        Some(Far { radius: Expr::Call(Func::Max, vec![Expr::Num(1.0), crate::diff::div(rest, top)]), proved: true })
    }
}

fn limit(f: &Formula, complex: &[String]) -> Option<Formula> {
    let Formula::Chain(c) = f else { return None };
    let ([a, b], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return None };
    let (lim, to) = if matches!(a, Expr::Binder { .. }) { (a, b) } else { (b, a) };
    let Expr::Binder { op, var: n, args, body } = lim else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || !args.first().is_some_and(endless) || to.uses_var(n) {
        return None;
    }
    let last = orbit::steps();
    if endless(to) {
        // lim |z_n| = ∞
        let term = sized_term(body, n)?;
        let far = Far::of(term, n)?;
        let g = bin(BinOp::Sub, squared(far.radius.clone()), squared((**body).clone()));
        let out = held(Kind::Any, n, &g, Rel::Lt, complex)?;
        crate::expand::add_note(&if far.proved {
            format!("∞ へ行くかを {n} = 1〜{last} で調べた近似。塗った点は、逃げる半径を超えたので必ず ∞ へ行く。塗っていない点は {last} 番目までに超えなかった")
        } else {
            format!("∞ へ行くかを {n} = 1〜{last} で調べた近似。塗った点は、大きさが 10⁶ を超えたので ∞ へ行くとみなした（この規則には証明が無い）")
        });
        return Some(out);
    }
    // lim z_n = L（L は数か、座標の式）。lim |z_n| = 0 も同じ
    let zero = matches!(to, Expr::Num(v) if *v == 0.0);
    let term = match &**body {
        e @ Expr::Index { index, .. } if index.uses_var(n) => e,
        e if zero => sized_term(e, n)?,
        _ => return None,
    };
    let c = polynomial_rule(term, n)?;
    let to = expand(to, &sliders()).ok()?;
    // f(L + w) = Σ b_k w^k
    let me = state(0);
    let rule = c.iter().rev().cloned().reduce(|acc, a| bin(BinOp::Add, bin(BinOp::Mul, acc, Expr::Var(me.clone())), a))?;
    let moved = coefficients(&rule.substitute(&|v| (v == me).then(|| bin(BinOp::Add, to.clone(), Expr::Var(me.clone())))), &me)?;
    // |w| ≤ r で |f′| ≤ Σ k|b_k| r^(k−1) < 1 となる r（係数が数のときだけ）
    let sizes = moved.iter().skip(1).map(size_of).collect::<Option<Vec<f64>>>()?;
    let slope = |r: f64| sizes.iter().enumerate().map(|(k, b)| (k + 1) as f64 * b * r.powi(k as i32)).sum::<f64>();
    let r = (0..40).map(|k| 0.5f64.powi(k)).find(|r| slope(*r) < 0.999)?;
    let g = bin(BinOp::Sub, squared(Expr::Call(Func::Abs, vec![bin(BinOp::Sub, term.clone(), to.clone())])), Expr::Num(r * r));
    let near = held(Kind::Any, n, &g, Rel::Lt, complex)?;
    crate::expand::add_note(&format!("極限を {n} = 1〜{last} で調べた近似。塗った点は、必ず近づく範囲（極限の値から {r} 以内）に入った点。塗っていない点は {last} 番目までに入らなかった"));
    // 極限の値は、規則の動かない点 f(L) = L でなければならない
    if crate::exact_zero::is_zero(&bin(BinOp::Sub, moved[0].clone(), to.clone())) {
        return Some(near);
    }
    let fixed = Formula::Chain(Chain { exprs: vec![moved[0].clone(), to], rels: vec![Rel::Eq], pos: vec![0; 2] });
    Some(Formula::And(vec![fixed, near]))
}

/// 数の式の大きさ（複素数も）
fn size_of(e: &Expr) -> Option<f64> {
    let p = crate::eval::Program::compile_with(e, &[], &sliders()).ok()?;
    let mut out = [num_complex::Complex64::default()];
    p.eval_batch(&[], &mut out);
    Some(out[0].norm()).filter(|v| v.is_finite())
}
