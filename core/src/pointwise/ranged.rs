//! 範囲に座標の入る Σ・Π（文書 36 の RG3）: $\sum_{d\mid n}d$・$\sum_{p\le x}\ln p$・$\sum_{1\le k\le n,\ \gcd(k,n)=1}1$・$\sum_{n=1}^{\lfloor x\rfloor}\mu(n)$。
//!
//! 添字の範囲が点ごとに違うので、式に展開できない。展開した式の中では、点ごとの極限の節（[`super::OP`]）の中身を [`OP`] の節にし、
//! `eval.rs` が点ごとの極限の命令の器に入れる（多い項の Σ・Π の [`super::series`] と同じ）。
//!
//! 添字の動く所は 2 通り:
//! - 約数: 条件 $d\mid N$ の $N$ の約数（素因数分解から作る。$N$ が整数でない点・0 の点は値が無い）
//! - 範囲: 下の端から上の端までの整数（`p` なら素数だけ）。端は `floor`・`ceil` の式にするので、跳ぶ所（`holes.rs`）はそのまま見つかる
//!
//! 上の端だけが座標で決まる和（階段のグラフ）は、点ごとに足し直さず、1 回のふるいで前から足した表（[`Prefix`]）を引く。表は式とパラメータの値の鍵で
//! 覚えて、広い範囲を見たときに続きを足す。
//!
//! 整数でしか意味の無い式（$\gcd(k,n)$ の $n$・約数の $N$）は、整数でない点で値を出さない。そういう式のグラフは整数の点で描く（[`lattice`]）。

use super::Point;
use crate::eval::Program;
use crate::functions::Func;
use crate::logic::{Lit, Op as Cmp};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;
use std::sync::{Arc, Mutex, PoisonError};

/// 節の名前。`#` で始まるので、入力からは書けない
pub const OP: &str = "#sumrange";

/// 1 点で並べる添字の数の上限・表の長さの上限（超える点は描かずに、そう書く）
const REACH: i64 = 1 << 26;
/// 表を引けない和（項にも座標が入る）で、1 つの式が足す項の数の合計の上限（1 秒ほど）。超えたら残りの点は描かずに、そう書く
const WORK: u64 = 14_000_000;
/// 全部の整数の部分和を並べて覚える長さ（ここから先は、聞かれた所の和だけを覚える）
const DENSE: i64 = 1 << 22;
/// 節の 1 つ目の数: 積は 0、和は 1、最大・最小は次の数
const MAX: f64 = 2.0;
const MIN: f64 = 3.0;
/// 1 回の命令列の実行でまとめて計算する数
const BATCH: i64 = 1 << 14;
/// 覚えておく表の数
const SLOTS: usize = 8;

/// 範囲の形
pub(crate) struct Shape {
    pub sum: bool,
    /// 和・積でなく、最大（真）・最小を選ぶ（$\max_{1\le k\le x}$。bg1）
    pub pick: Option<bool>,
    /// 素数だけを足す
    pub prime: bool,
    /// 約数を並べる数 N
    pub target: Option<Expr>,
    /// 端（整数の値になる式）。約数なら無くてよい
    pub lo: Option<Expr>,
    pub hi: Option<Expr>,
    /// 整数でなければ値が無い式
    pub whole: Vec<Expr>,
    /// そのほかの条件（添字を使う）
    pub rest: Vec<Lit>,
}

fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

impl Shape {
    /// 上の端が ∞ か
    pub(crate) fn endless(&self) -> bool {
        matches!(self.hi, Some(Expr::Num(v)) if v == f64::INFINITY)
    }
}

/// 原子が $v\in\mathbb Z$（`logic.rs` は $\sin(\pi v)=0$ にする）か。番号の条件では、いつも真
pub(crate) fn integer_literal(l: &Expr, op: Cmp, r: &Expr, v: &str) -> bool {
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let turn = |e: &Expr| matches!(e, Expr::Bin(BinOp::Mul, p, k) if matches!(**p, Expr::Const(crate::parser::Constant::Pi)) && is_v(k));
    op == Cmp::Eq && matches!(r, Expr::Num(z) if *z == 0.0) && matches!(l, Expr::Call(Func::Sin, a) if a.len() == 1 && turn(&a[0]))
}

/// 条件の並び（「かつ」）から、添字 `v` の範囲の形を読む。`prime` は素数の条件の見分け。端が決まらなければ None
pub(crate) fn read(sum: bool, lits: Vec<Lit>, v: &str, prime: &dyn Fn(&Lit) -> bool) -> Option<Shape> {
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let mut s = Shape { sum, pick: None, prime: false, target: None, lo: None, hi: None, whole: Vec::new(), rest: Vec::new() };
    let narrow = |old: Option<Expr>, new: Expr, f: Func| Some(match old {
        None => new,
        Some(old) => call(f, vec![old, new]),
    });
    for lit in lits {
        if prime(&lit) {
            s.prime = true;
            continue;
        }
        let above = is_v(&lit.l) && lit.r.infinity_sign() == Some(1);
        if integer_literal(&lit.l, lit.op, &lit.r, v) || above && matches!(lit.op, Cmp::Lt | Cmp::Le) {
            continue;
        }
        if let (Expr::Call(Func::Mod, args), Cmp::Eq, Expr::Num(zero)) = (&lit.l, lit.op, &lit.r) {
            if let ([whole, d], true, true) = (args.as_slice(), *zero == 0.0, s.target.is_none()) {
                if is_v(d) && !whole.uses_var(v) {
                    s.target = Some(whole.clone());
                    continue;
                }
            }
        }
        let bound = match (is_v(&lit.l) && !lit.r.uses_var(v), is_v(&lit.r) && !lit.l.uses_var(v)) {
            (true, _) => Some((&lit.r, true)),
            (_, true) => Some((&lit.l, false)),
            _ => None,
        };
        let one = || Expr::Num(1.0);
        match (bound, lit.op) {
            (Some((e, true)), Cmp::Le) => s.hi = narrow(s.hi.take(), call(Func::Floor, vec![e.clone()]), Func::Min),
            (Some((e, true)), Cmp::Lt) => s.hi = narrow(s.hi.take(), crate::diff::sub(call(Func::Ceil, vec![e.clone()]), one()), Func::Min),
            (Some((e, false)), Cmp::Le) => s.lo = narrow(s.lo.take(), call(Func::Ceil, vec![e.clone()]), Func::Max),
            (Some((e, false)), Cmp::Lt) => s.lo = narrow(s.lo.take(), crate::diff::add(call(Func::Floor, vec![e.clone()]), one()), Func::Max),
            (Some((e, _)), Cmp::Eq) => {
                s.lo = narrow(s.lo.take(), call(Func::Ceil, vec![e.clone()]), Func::Max);
                s.hi = narrow(s.hi.take(), call(Func::Floor, vec![e.clone()]), Func::Min);
            }
            _ => s.rest.push(lit),
        }
    }
    if s.prime && s.target.is_none() && s.lo.is_none() {
        s.lo = Some(Expr::Num(2.0));
    }
    // 上の端の無い $k\ge x$ は ∞ まで（bg1）。素数と、条件の付いた積は、級数の足し方が無いので受けない
    if s.target.is_none() && s.lo.is_some() && s.hi.is_none() && !s.prime && (sum || s.rest.is_empty()) {
        s.hi = Some(Expr::Num(f64::INFINITY));
    }
    for lit in &s.rest {
        for e in [&lit.l, &lit.r] {
            integer_arguments(e, &mut |g| {
                if !g.uses_var(v) && !s.whole.contains(g) {
                    s.whole.push(g.clone());
                }
            });
        }
    }
    (s.target.is_some() || (s.lo.is_some() && s.hi.is_some())).then_some(s)
}

/// 整数でしか意味の無い引数（最大公約数・φ などの引数）を `f` に渡す
fn integer_arguments(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Call(Func::Gcd | Func::Lcm, args) = x {
            found.borrow_mut().extend(args.iter().cloned());
        } else if let Some(args) = strict_arguments(x) {
            found.borrow_mut().extend(args.iter().cloned());
        }
        None
    });
    found.into_inner().iter().filter(|g| !matches!(g, Expr::Num(_))).for_each(f);
}

/// 整数でなければ値が無い関数の、引数
fn strict_arguments(e: &Expr) -> Option<&[Expr]> {
    let Expr::Call(f, args) = e else { return None };
    match f {
        Func::Totient | Func::Moebius | Func::Mangoldt | Func::PrimeOmega | Func::PrimeBigOmega | Func::IsPrime | Func::ModInv | Func::Stirling2
        | Func::LegendreSymbol | Func::JacobiSymbol => Some(args),
        Func::DivisorSigma => args.get(1..),
        _ => None,
    }
}

/// 節を作る。添字は `v`、項は `term`。節の中では内部の名前にするので、外の同じ名前と重ならない
/// `log` は、上の端が ∞ の積の、項の対数の式（[`crate::product::node`]）
pub(crate) fn node(shape: &Shape, v: &str, term: &Expr, log: Option<Expr>) -> Expr {
    let shown = format!("{term:?}{:?}", shape.rest.iter().map(|l| (&l.l, &l.r)).collect::<Vec<_>>());
    let depth = (0..).find(|d| !shown.contains(&format!("#range{d}\""))).unwrap_or(0);
    let local = format!("#range{depth}");
    let inside = |e: &Expr| e.substitute(&|n: &str| (n == v).then(|| Expr::Var(local.clone())));
    let flag = |b: bool| Expr::Num(f64::from(u8::from(b)));
    let some = |e: &Option<Expr>| Expr::Tuple(e.iter().cloned().collect());
    let rest = shape.rest.iter().flat_map(|l| {
        let code = match l.op {
            Cmp::Lt => 0.0,
            Cmp::Le => 1.0,
            Cmp::Eq => 2.0,
            Cmp::Ne => 3.0,
        };
        [Expr::Num(code), inside(&l.l), inside(&l.r)]
    });
    let mut args = vec![
        shape.pick.map_or(flag(shape.sum), |max| Expr::Num(if max { MAX } else { MIN })), flag(shape.prime), some(&shape.target), some(&shape.lo), some(&shape.hi),
        Expr::Tuple(shape.whole.clone()), Expr::Tuple(rest.collect()), inside(term),
    ];
    args.extend(log.map(|e| inside(&e)));
    let outer = vec![Expr::Num(f64::INFINITY), Expr::Num(0.0), Expr::Num(1.0), Expr::Num(0.0)];
    Expr::Binder { op: super::OP.into(), var: local, args: outer, body: Box::new(Expr::Op { op: OP.into(), args }) }
}

/// 式の中に、上の端が ∞ の和・積があるか
pub(crate) fn has_endless(e: &Expr) -> bool {
    let infinite = |e: &Expr| matches!(e, Expr::Num(v) if v.is_infinite());
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        let hit = match e {
            Expr::Op { op, args } if op == OP => matches!(args.get(4), Some(Expr::Tuple(hi)) if hi.iter().any(infinite)),
            Expr::Binder { op, args, .. } if op == "sum" || op == "prod" => args.iter().any(infinite),
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// 節 [`node`] が、条件の付かない和 $\sum_{lo\le v\le hi}a(v)$（素数だけも）なら、（素数だけか, 下の端, 上の端, 添字, 項）
pub(crate) fn simple_sum(e: &Expr) -> Option<(bool, &Expr, &Expr, &str, &Expr)> {
    let Expr::Binder { op, var, body, .. } = e else { return None };
    let Expr::Op { op: inner, args } = &**body else { return None };
    if op != super::OP || inner != OP {
        return None;
    }
    match args.as_slice() {
        [Expr::Num(1.0), Expr::Num(prime), Expr::Tuple(target), Expr::Tuple(lo), Expr::Tuple(hi), _, Expr::Tuple(rest), term] if target.is_empty() && rest.is_empty() && !matches!(hi.first(), Some(Expr::Num(v)) if v.is_infinite()) => {
            Some((*prime != 0.0, lo.first()?, hi.first()?, var, term))
        }
        _ => None,
    }
}

/// 節の微分（bg1）: 範囲は段ごとに変わらないので、項の微分の和。端が整数の値を越える所では値が跳ぶので、導関数は無い。
/// 積は、項に `var` が無いときだけ（段の上で 0）
pub(crate) fn derivative(e: &Expr, var: &str) -> Result<Expr, String> {
    use crate::diff::{diff, jump, kink, off_integer};
    let Expr::Binder { op: outer, var: local, args: head, body } = e else { return Err("内部エラー: 範囲に座標の入る Σ・Π の形".into()) };
    let Expr::Op { op, args } = &**body else { return Err("内部エラー: 範囲に座標の入る Σ・Π の形".into()) };
    let [Expr::Num(sum), _, Expr::Tuple(target), Expr::Tuple(lo), Expr::Tuple(hi), Expr::Tuple(whole), Expr::Tuple(rest), term, ..] = args.as_slice() else {
        return Err("内部エラー: 範囲に座標の入る Σ・Π の形".into());
    };
    if target.iter().chain(whole).chain(rest).any(|e| e.uses_var(var)) {
        return Err(format!("範囲の条件が {} で変わる Σ・Π は、微分できません（整数の点でしか決まらない・跳ぶ所を式で書けない）", crate::expand::screen_name(var)));
    }
    let mut out = if !term.uses_var(var) {
        Expr::Num(0.0)
    } else if *sum == 1.0 {
        let mut args = args.clone();
        args[7] = diff(term, var)?;
        Expr::Binder { op: outer.clone(), var: local.clone(), args: head.clone(), body: Box::new(Expr::Op { op: op.clone(), args }) }
    } else {
        return Err("範囲にも項にも座標の入る Π・max・min は、微分できません".into());
    };
    let mut steps = Vec::new();
    if !lo.iter().chain(hi).all(|e| stairs(e, var, &mut steps)) {
        return Err("内部エラー: 範囲に座標の入る Σ・Π の端の形".into());
    }
    for u in &steps {
        out = jump(kink(out, off_integer(u)), off_integer(u));
    }
    Ok(out)
}

/// 端の式の、床・天井の中身のうち `var` で動くもの。ほかの所に `var` があれば false
fn stairs(e: &Expr, var: &str, out: &mut Vec<Expr>) -> bool {
    match e {
        e if !e.uses_var(var) => true,
        Expr::Call(Func::Floor | Func::Ceil, a) if a.len() == 1 => {
            // ⌊⌊x⌋⌋ のように重ねた端は、中の段で跳ぶ
            if whole_valued(&a[0]) && stairs(&a[0], var, out) {
                return true;
            }
            if !out.contains(&a[0]) {
                out.push(a[0].clone());
            }
            true
        }
        Expr::Call(Func::Min | Func::Max, a) => a.iter().all(|e| stairs(e, var, out)),
        Expr::Neg(a) => stairs(a, var, out),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => stairs(a, var, out) && stairs(b, var, out),
        _ => false,
    }
}

/// 前から足した（掛けた）表
struct Prefix {
    /// `dense[k]` は、下の端から `from + k` までの値
    from: i64,
    dense: Vec<f64>,
    /// 覚えた続きの状態（上の端 → そこまでの和）
    far: std::collections::BTreeMap<i64, Total>,
    /// 項が実数の値にならない最初の添字（ここから先は値が無い）
    broken: Option<i64>,
}

/// そこまでの和・積
#[derive(Clone)]
enum Total {
    Sum(crate::accurate::Sum),
    Product(crate::accurate::Product),
    /// 最大（真）・最小と、そこまでの値（1 つも無ければ NaN）
    Pick(bool, f64),
}

impl Total {
    fn new(kind: f64) -> Total {
        if kind == MAX || kind == MIN {
            Total::Pick(kind == MAX, f64::NAN)
        } else if kind != 0.0 {
            Total::Sum(Default::default())
        } else {
            Total::Product(Default::default())
        }
    }

    fn add(&mut self, t: f64) {
        match self {
            Total::Sum(s) => s.add(t),
            Total::Product(p) => p.add(t),
            Total::Pick(max, v) => {
                if v.is_nan() || if *max { t > *v } else { t < *v } {
                    *v = t;
                }
            }
        }
    }

    fn value(&self) -> f64 {
        match self {
            Total::Sum(s) => s.value(),
            Total::Product(p) => p.value(),
            Total::Pick(_, v) => *v,
        }
    }
}

static TABLES: Mutex<Vec<(String, Arc<Mutex<Prefix>>)>> = Mutex::new(Vec::new());

/// 命令の中身。式の入力は [座標…]、条件と項は [座標…, 添字]
pub(crate) struct RangedSum {
    sum: bool,
    /// 節の 1 つ目の数
    kind: f64,
    prime: bool,
    target: Option<Program>,
    lo: Option<Program>,
    hi: Option<Program>,
    whole: Vec<Program>,
    rest: Vec<(u8, Program, Program)>,
    term: Program,
    /// 上の端のほかは座標によらない: 前から足した表
    table: Option<Arc<Mutex<Prefix>>>,
    /// 上の端が ∞
    endless: Option<Endless>,
    /// 点ごとに足した項の数（[`WORK`]）
    spent: std::sync::atomic::AtomicU64,
}

/// 上の端が ∞ の Σ・Π
struct Endless {
    /// 項の対数の式（積だけ）
    log: crate::product::Log,
    /// 項が座標によらない: 下の端の整数 → 値
    known: Option<Mutex<std::collections::BTreeMap<i64, Point>>>,
}

/// 級数の値が無いわけ
enum Lost {
    /// 実数でない項がある（下の端を変えれば、値があるかもしれない）
    Term,
    /// 収束しない
    Diverges,
}

/// 値 1 つ（実数でなければ None）
fn real(p: &Program, at: &[f64]) -> Option<f64> {
    let cols: Vec<&[f64]> = at.chunks(1).collect();
    let mut out = [C::default()];
    p.eval_batch(&cols, &mut out);
    (out[0].im == 0.0 && !out[0].re.is_nan()).then_some(out[0].re)
}

/// 整数の値（丸めの差は許す）
fn integer(p: &Program, at: &[f64]) -> Option<i64> {
    let v = real(p, at)?;
    (v.abs() < 9.0e15 && (v - v.round()).abs() <= 1e-9 * v.abs().max(1.0)).then_some(v.round() as i64)
}

impl RangedSum {
    /// 節の引数から（`compile` は [座標…] か、真なら [座標…, 添字] の命令列にする）
    pub(crate) fn compile(args: &[Expr], coords: usize, compile: &dyn Fn(&Expr, bool) -> Result<Program, String>, params: &str) -> Result<RangedSum, String> {
        let [Expr::Num(sum), Expr::Num(prime), Expr::Tuple(target), Expr::Tuple(lo), Expr::Tuple(hi), Expr::Tuple(whole), Expr::Tuple(rest), term, log @ ..] = args else {
            return Err("内部エラー: 範囲に座標の入る Σ・Π の形".into());
        };
        let endless = matches!(hi.first(), Some(Expr::Num(v)) if *v == f64::INFINITY);
        let hi = if endless { &[][..] } else { hi.as_slice() };
        let one = |e: &[Expr]| e.first().map(|e| compile(e, false)).transpose();
        let mut out = RangedSum {
            sum: *sum != 0.0,
            kind: *sum,
            prime: *prime != 0.0,
            target: one(target)?,
            lo: one(lo)?,
            hi: one(hi)?,
            whole: whole.iter().map(|e| compile(e, false)).collect::<Result<_, _>>()?,
            rest: rest
                .chunks(3)
                .map(|c| match c {
                    [Expr::Num(code), l, r] => Ok((*code as u8, compile(l, true)?, compile(r, true)?)),
                    _ => Err("内部エラー: 範囲に座標の入る Σ・Π の条件".to_string()),
                })
                .collect::<Result<_, _>>()?,
            term: compile(term, true)?,
            table: None,
            endless: None,
            spent: Default::default(),
        };
        let fixed = |p: &Program| (0..coords).all(|k| !p.uses_var_index(k));
        let start = out.lo.as_ref().filter(|p| fixed(p)).and_then(|p| integer(p, &vec![0.0; coords]));
        let steady = out.target.is_none() && out.whole.is_empty() && fixed(&out.term) && out.rest.iter().all(|(_, l, r)| fixed(l) && fixed(r));
        if endless {
            let log = match log {
                [Expr::Op { args, .. }] => crate::product::read_node(args).map(|(_, _, log)| crate::product::compile_log_with(&log, &|e| compile(e, true).ok())),
                _ => None,
            };
            out.endless = Some(Endless { log: log.unwrap_or(crate::product::Log::Direct), known: steady.then(Default::default) });
            return Ok(out);
        }
        if let (Some(from), true) = (start, steady) {
            // 鍵: 上の端のほかの式と、使ったパラメータの値
            let key = format!("{sum}{prime}{from}{rest:?}{term:?}{params}");
            let mut tables = TABLES.lock().unwrap_or_else(PoisonError::into_inner);
            let table = match tables.iter().position(|(k, _)| *k == key) {
                Some(at) => tables.remove(at).1,
                None => Arc::new(Mutex::new(Prefix { from, dense: Vec::new(), far: Default::default(), broken: None })),
            };
            tables.push((key, table.clone()));
            if tables.len() > SLOTS {
                tables.remove(0);
            }
            out.table = Some(table);
        }
        Ok(out)
    }

    /// 添字 `ks` のうち条件に合うものの項を、順に `f` へ渡す。実数でない項があれば、その添字を返して止める
    fn terms(&self, at: &[f64], ks: &[f64], f: &mut dyn FnMut(f64, f64)) -> Result<(), f64> {
        let mut kept = ks.to_vec();
        let columns = |ks: &[f64]| -> Vec<Vec<f64>> { at.iter().map(|v| vec![*v; ks.len()]).chain([ks.to_vec()]).collect() };
        let values = |p: &Program, ks: &[f64]| -> Vec<C> {
            let cols = columns(ks);
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut out = vec![C::default(); ks.len()];
            p.eval_batch(&refs, &mut out);
            out
        };
        for (code, l, r) in &self.rest {
            let (l, r) = (values(l, &kept), values(r, &kept));
            let mut i = 0;
            kept.retain(|_| {
                let (a, b) = (l[i], r[i]);
                i += 1;
                let same = (a - b).norm() <= 1e-9 * a.norm().max(b.norm()).max(1.0);
                match code {
                    0 => a.re < b.re && !same,
                    1 => a.re <= b.re || same,
                    2 => same,
                    _ => !same,
                }
            });
        }
        for (k, t) in kept.iter().zip(values(&self.term, &kept)) {
            if t.im != 0.0 || !t.re.is_finite() {
                return Err(*k);
            }
            f(*k, t.re);
        }
        Ok(())
    }

    /// `from`〜`to` の整数（素数）を、まとまりごとに `f` へ渡す
    fn indices(&self, from: i64, to: i64, f: &mut dyn FnMut(&[f64]) -> bool) {
        if self.prime {
            if to >= 2 {
                crate::primes::for_each_segment(from.max(2) as u64, to as u64, |ps| f(&ps.iter().map(|p| *p as f64).collect::<Vec<_>>()));
            }
            return;
        }
        let mut k = from;
        while k <= to {
            let end = to.min(k + BATCH - 1);
            if !f(&(k..=end).map(|k| k as f64).collect::<Vec<_>>()) {
                return;
            }
            k = end + 1;
        }
    }

    /// 1 点の和・積
    fn direct(&self, at: &[f64]) -> Point {
        if self.whole.iter().any(|p| integer(p, at).is_none()) {
            return Point::NotReal;
        }
        let bound = |p: &Option<Program>, none: i64| match p {
            None => Some(none),
            Some(p) => integer(p, at),
        };
        let mut total = Total::new(self.kind);
        let (Some(lo), Some(hi)) = (bound(&self.lo, i64::MIN), bound(&self.hi, i64::MAX)) else { return Point::NotReal };
        let mut ok = true;
        if let Some(target) = &self.target {
            let Some(n) = integer(target, at).filter(|n| *n != 0) else { return Point::NotReal };
            let mut ds = vec![1u64];
            for (p, e) in crate::arith::factor(n.unsigned_abs()) {
                if self.prime {
                    ds.push(p);
                    continue;
                }
                let known = ds.len();
                for k in 0..known * e as usize {
                    ds.push(ds[k] * p);
                }
            }
            if self.prime {
                ds.remove(0);
            }
            ds.sort_unstable();
            let ks: Vec<f64> = ds.into_iter().filter(|d| (lo..=hi).contains(&(*d as i64))).map(|d| d as f64).collect();
            ok = self.terms(at, &ks, &mut |_, t| total.add(t)).is_ok();
        } else {
            // 1 点ごとに足し直すので、表を引くときより短く
            if hi.saturating_sub(lo) > DENSE {
                crate::expand::add_note(&format!("項が {} 個を超える所は描いていません", crate::primes::grouped(DENSE as u64)));
                return Point::Unknown;
            }
            let count = (hi - lo + 1).max(0) as u64;
            if self.spent.fetch_add(count, std::sync::atomic::Ordering::Relaxed) + count > WORK {
                crate::expand::add_note("計算が大きすぎるので、途中までの点だけを描いています（範囲を狭くするか、端を小さくしてください）");
                return Point::Unknown;
            }
            self.indices(lo, hi, &mut |ks| {
                ok = self.terms(at, ks, &mut |_, t| total.add(t)).is_ok();
                ok
            });
        }
        if ok { finite(total.value()) } else { Point::NotReal }
    }

    /// 添字ごとの項の値（条件に合わない添字は、和なら 0・積なら 1。実数でなければ NaN）
    fn each(&self, at: &[f64], ks: &[f64]) -> Vec<f64> {
        let mut out = vec![if self.sum { 0.0 } else { 1.0 }; ks.len()];
        let mut from = 0;
        // 実数でない項で止まるので、その続きから
        while from < ks.len() {
            let mut j = from;
            let stopped = self.terms(at, &ks[from..], &mut |k, t| {
                while ks[j] != k {
                    j += 1;
                }
                out[j] = t;
            });
            let Err(k) = stopped else { break };
            let Some(bad) = ks[from..].iter().position(|v| *v == k) else { break };
            out[from + bad] = f64::NAN;
            from += bad + 1;
        }
        out
    }

    /// 下の端 `lo` から ∞ までの値
    fn series(&self, endless: &Endless, at: &[f64], lo: i64) -> Result<f64, Lost> {
        if self.sum {
            return crate::expand::sum_to_infinity_quick(&|ks| self.each(at, ks), lo).map_err(|e| if e.contains("実数の値になりません") { Lost::Term } else { Lost::Diverges });
        }
        let term = crate::product::Term { value: &self.term, log: endless.log.clone(), at };
        use crate::product::ProdOutcome as Out;
        match crate::product::product_to_infinity(&term, lo, "k", &mut || None) {
            Out::Value { value, .. } if value.im == 0.0 => Ok(value.re),
            Out::Zero { .. } | Out::ToZero => Ok(0.0),
            Out::NotReal => Err(Lost::Term),
            _ => Err(Lost::Diverges),
        }
    }

    /// 項が座標によらない級数の、下の端 `los`（小さい順・重なり無し）ごとの値: いちばん大きい端の先の値から、項を 1 つずつ戻って足す
    fn tails(&self, endless: &Endless, at: &[f64], los: &[i64], out: &mut std::collections::BTreeMap<i64, Point>) {
        let (Some(&first), Some(&last)) = (los.first(), los.last()) else { return };
        if last.saturating_sub(first) > DENSE {
            let (a, b) = los.split_at(los.len() / 2);
            self.tails(endless, at, a, out);
            self.tails(endless, at, b, out);
            return;
        }
        let far = last.saturating_add(64);
        let start = match self.series(endless, at, far) {
            Ok(v) => v,
            Err(Lost::Term) if los.len() > 1 => {
                let (a, b) = los.split_at(los.len() / 2);
                self.tails(endless, at, a, out);
                self.tails(endless, at, b, out);
                return;
            }
            Err(Lost::Term) => {
                let p = self.series(endless, at, last).map_or(Point::NotReal, finite);
                out.insert(last, p);
                return;
            }
            Err(Lost::Diverges) => {
                out.extend(los.iter().map(|k| (*k, Point::NotReal)));
                return;
            }
        };
        let mut total = Total::new(self.kind);
        total.add(start);
        let mut left = los.iter().rev().copied().peekable();
        let mut end = far;
        let mut broken = false;
        while end > first {
            let from = (end - BATCH).max(first);
            let ks: Vec<f64> = (from..end).map(|k| k as f64).collect();
            for (t, k) in self.each(at, &ks).into_iter().rev().zip((from..end).rev()) {
                broken |= !t.is_finite();
                if !broken {
                    total.add(t);
                }
                if left.next_if_eq(&k).is_some() {
                    out.insert(k, if broken { Point::NotReal } else { finite(total.value()) });
                }
            }
            end = from;
        }
    }

    /// 上の端が ∞ の、点ごとの値
    fn endless_points(&self, endless: &Endless, ats: &[Vec<f64>]) -> Vec<Point> {
        let los: Vec<Option<i64>> = ats.iter().map(|at| self.lo.as_ref().and_then(|p| integer(p, at)).filter(|_| self.whole.iter().all(|p| integer(p, at).is_some()))).collect();
        let Some(known) = &endless.known else {
            return ats.iter().zip(los).map(|(at, lo)| lo.map_or(Point::NotReal, |lo| self.series(endless, at, lo).map_or(Point::NotReal, finite))).collect();
        };
        let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ask: Vec<i64> = los.iter().flatten().copied().filter(|k| !known.contains_key(k)).collect();
        ask.sort_unstable();
        ask.dedup();
        if let Some(at) = ats.first() {
            self.tails(endless, at, &ask, &mut known);
        }
        los.iter().map(|lo| lo.and_then(|k| known.get(&k).copied()).unwrap_or(Point::NotReal)).collect()
    }

    fn too_long(&self) -> Point {
        crate::expand::add_note(&format!("項が {} 個を超える所は描いていません", crate::primes::grouped(REACH as u64)));
        Point::Unknown
    }

    /// 表の値（`his` は上の端。小さい順でなくてよい）
    fn from_table(&self, table: &Mutex<Prefix>, coords: usize, his: &[Option<i64>]) -> Vec<Point> {
        let mut t = table.lock().unwrap_or_else(PoisonError::into_inner);
        let from = t.from;
        let at = vec![0.0; coords];
        let empty = Total::new(self.kind);
        // 並べて覚える所を、聞かれた所の 2 の累乗まで伸ばす
        let near = his.iter().flatten().copied().filter(|h| *h - from < DENSE).max().unwrap_or(from - 1);
        if near - from >= t.dense.len() as i64 {
            let last = from + ((near - from + 1).max(1 << 10) as u64).next_power_of_two() as i64 - 1;
            let start = from + t.dense.len() as i64;
            let mut total = t.far.get(&(start - 1)).cloned().unwrap_or_else(|| empty.clone());
            let mut broken = t.broken;
            let dense = &mut t.dense;
            if broken.is_none() {
                self.indices(start, last, &mut |ks| {
                    let done = self.terms(&at, ks, &mut |k, v| {
                        // 飛ばした添字（条件に合わない・素数でない）は、前の値のまま
                        dense.resize((k as i64 - from) as usize, total.value());
                        total.add(v);
                        dense.push(total.value());
                    });
                    if let Err(k) = done {
                        broken = Some(k as i64);
                    }
                    broken.is_none()
                });
            }
            let value = total.value();
            t.dense.resize((last - from + 1) as usize, value);
            t.broken = broken;
            t.far.insert(last, total);
        }
        // 遠い所は、小さい順に、覚えた状態の続きから
        let mut far: Vec<i64> = his.iter().flatten().copied().filter(|h| *h - from >= DENSE && *h - from <= REACH).collect();
        far.sort_unstable();
        far.dedup();
        for h in far {
            if t.far.contains_key(&h) || t.broken.is_some() {
                continue;
            }
            let (start, mut total) = t.far.range(..h).next_back().map_or((from, empty.clone()), |(k, s)| (k + 1, s.clone()));
            let mut broken = None;
            self.indices(start, h, &mut |ks| {
                if let Err(k) = self.terms(&at, ks, &mut |_, v| total.add(v)) {
                    broken = Some(k as i64);
                }
                broken.is_none()
            });
            t.broken = broken;
            t.far.insert(h, total);
        }
        his.iter()
            .map(|h| match *h {
                None => Point::NotReal,
                Some(h) if h < from => finite(empty.value()),
                Some(h) if t.broken.is_some_and(|b| h >= b) => Point::NotReal,
                Some(h) if h - from < DENSE => finite(t.dense[(h - from) as usize]),
                Some(h) => t.far.get(&h).map_or_else(|| self.too_long(), |s| finite(s.value())),
            })
            .collect()
    }

    /// 点 `which` の値（[`super::PointwiseLimit`] から）
    pub(crate) fn points(&self, coords: &[&[f64]], which: &[usize]) -> Vec<Point> {
        let ats: Vec<Vec<f64>> = which.iter().map(|&i| coords.iter().map(|c| c[i]).collect()).collect();
        if let Some(endless) = &self.endless {
            return self.endless_points(endless, &ats);
        }
        match (&self.table, &self.hi) {
            (Some(table), Some(hi)) => self.from_table(table, coords.len(), &ats.iter().map(|at| integer(hi, at)).collect::<Vec<_>>()),
            _ => ats.iter().map(|at| self.direct(at)).collect(),
        }
    }
}

fn finite(v: f64) -> Point {
    if v.is_finite() { Point::Value(v) } else if v.is_nan() { Point::NotReal } else { Point::TooLarge }
}

/// 式が、変数 `var` の整数の点でしか値を持たないなら、その点の並び $x=\frac{k-b}{a}$ の (a, b): 約数の和の $N$・$\gcd$ の条件・$\varphi$ の引数などが
/// $ax+b$ の形のとき。場合分けのある式は、使わない枝かもしれないので None
pub(crate) fn lattice(e: &Expr, var: &str, params: &crate::eval::Params) -> Option<(f64, f64)> {
    let found = std::cell::RefCell::new(Vec::new());
    let split = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        match x {
            Expr::Call(Func::Piece, _) => split.set(true),
            Expr::Op { op, args } if op == OP => {
                if let [_, _, Expr::Tuple(target), _, _, Expr::Tuple(whole), ..] = args.as_slice() {
                    found.borrow_mut().extend(target.iter().chain(whole).cloned());
                }
            }
            _ => {
                if let Some(args) = strict_arguments(x) {
                    found.borrow_mut().extend(args.iter().cloned());
                }
            }
        }
        None
    });
    if split.get() {
        return None;
    }
    found.into_inner().iter().find_map(|g| {
        let mut free = Vec::new();
        g.collect_vars(&mut free);
        (free.iter().any(|n| n == var) && free.iter().all(|n| n == var || params.contains_key(n))).then(|| crate::holes::line_of(g, var, params)).flatten()
    })
}

/// 上の端 `hi` が、整数の値になると形から分かるか（$\lfloor x\rfloor$・$\lceil x\rceil-1$ など。`free` はその中の座標）
pub(crate) fn whole_valued(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Neg(a) => whole_valued(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => whole_valued(a) && whole_valued(b),
        Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::PrimePi, _) => true,
        Expr::Call(Func::Min | Func::Max, args) => args.iter().all(whole_valued),
        _ => false,
    }
}
