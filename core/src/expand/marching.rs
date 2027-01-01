//! 漸化式の遠い項（$a_{1000000}$）を、初めの項から順に 1 つずつ進めて求める。
//!
//! ふだんの項の計算（[`Expander::resolve_term`]）は、要る項を後ろから積んで、項ごとに式を展開して命令の列を作り、全部の項を覚える。
//! 1 万項で 0.1 秒・それより先は断っていた。ここでは規則の右辺を、前の項を文字にした式のまま 1 度だけ命令の列にし、覚えるのは規則が使う分の項だけ。
//!
//! - 読めるのは、どの項も、いくつか前までの決まった数の項から決まる規則（連立・初めの項を使う規則・場合分けも）。番号の飛ぶ規則
//!   $a_{2n}=a_n$ は、もとの道が少しの項で終わる
//! - 初めの [`WARM`] 項はもとの道で求め、その続きの [`CHECK`] 項が、進めた値と合うときだけ使う
//! - 初めの値の丸めほどの違いで変わる項（$x_{n+1}=3.7x_n(1-x_n)$）は、少し変えた値から一緒に進めて見分け、値を言わずに断る
//! - 長いものは、頼みの持ち時間で区切って続きから進める（[`crate::timing::pause`]）

use super::*;
use crate::eval::{Program, ProgramSet};
use crate::timing::{self, Resumed};
use num_complex::Complex64 as C;

/// もとの道で求める、初めの項の数
const WARM: i64 = 64;
/// 進めた値がもとの道と合うかを見る項の数
const CHECK: i64 = 6;
/// [`Expander::fill_ahead`] で、もとの道とビットまで比べる項の数
const SURE: i64 = 192;

/// 進める用意のできた、連立の数列
struct Ready {
    /// 数列の名前（初めが求める数列）
    names: Vec<String>,
    /// 規則の文（途中から続けるときの鍵）
    texts: Vec<String>,
    tracks: Vec<Track>,
    order: Vec<usize>,
    span: i64,
    complex: bool,
    run: Run,
}

/// 数列 1 つの、番号 m の項を決める式
struct Track {
    /// 番号の文字の値 = m − `shift`
    shift: i64,
    /// 式が使う項（数列の番号, 何個前か）。式の中では `#(100 + 並びの番号)`（複素数なら、虚部に次の番号も）
    uses: Vec<(usize, i64)>,
    set: ProgramSet,
    /// 番号そのものを使うか
    counts: bool,
}

/// 進めている途中の値
#[derive(Clone)]
struct Run {
    /// 求め終わった番号
    at: i64,
    /// 数列ごとの、近い項（番号 m の項は `m mod span` の所。実部・虚部）
    near: Vec<Vec<C>>,
    /// 初めの値を丸めほど変えて進めたもの（変える値が無ければ空）
    moved: Vec<Vec<C>>,
}

/// 番号の文字の変数の名前
const COUNT: &str = "#99";

fn slot(k: usize) -> String {
    format!("#{}", 100 + k)
}

/// 式の中の、数列の項の番号が `var + c` なら c
fn offset(e: &Expr, var: &str) -> Option<i64> {
    let at = |k: f64| {
        let e = e.substitute(&|v| (v == var).then_some(Expr::Num(k)));
        let p = Program::compile(&e, &[]).ok()?;
        let mut out = [C::default()];
        p.eval_batch(&[], &mut out);
        (out[0].im == 0.0).then_some(out[0].re - k)
    };
    let c = at(1000.0)?;
    (c.fract() == 0.0 && c.abs() < 1000.0 && at(2000.0)? == c && at(31.0)? == c).then_some(c as i64)
}

/// ここまでの番号の項は、もとの道だけで求める（値は今までと同じ）
pub(super) const ALONG: i64 = 10_000;
/// [`Expander::climbed`] が 1 度に進む番号
const STRIDE: i64 = 2_000;

thread_local! {
    /// [`Expander::climbed`] が進めている数列の名前
    static CLIMBING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 名前 1 つを [`CLIMBING`] に入れておく間
struct Climb;

impl Climb {
    /// 同じ数列を進めている途中なら None: $a_n=a_{n+1}+a_{n-1}$ のように後の項を使う規則では、いつまでも先の番号を求める
    fn begin(name: &str) -> Option<Climb> {
        CLIMBING.with(|c| {
            let mut c = c.borrow_mut();
            (!c.iter().any(|n| n == name)).then(|| {
                c.push(name.to_string());
                Climb
            })
        })
    }
}

impl Drop for Climb {
    fn drop(&mut self) {
        CLIMBING.with(|c| c.borrow_mut().pop());
    }
}

impl Expander<'_> {
    /// 番号が [`ALONG`] を超える項。求めた項は覚える。番号の小さい項だけで決まる規則（$a_n=n^2$・$a_{2n}=a_n$）は None（もとの道へ）
    pub(super) fn far_term(&mut self, key: &TermKey) -> Option<Result<Expr, String>> {
        let done = match self.marched(key) {
            Some(r) => r,
            None => self.climbed(key)?,
        };
        if let Ok(v) = &done {
            self.term_depth.insert(key.clone(), 0);
            self.memo.insert(key.clone(), v.clone());
        }
        Some(done)
    }

    /// 命令の列にできない規則（ベクトルの項・前の全部の項の和）: 近い項から順に、もとの道で求めて覚えていく
    fn climbed(&mut self, root: &TermKey) -> Option<Result<Expr, String>> {
        if self.term_evaluation.is_some() || !self.defs.seq(&root.0)?.rules.first().is_some_and(|r| r.recursive && r.index.step == 1) {
            return None;
        }
        let _climb = Climb::begin(&root.0)?;
        let first = self.defs.first_known_term(&root.0, self.params).unwrap_or(0).max(0);
        let key = format!("漸化式の項 {} {}", root.0, timing::digest(&[&root.1, &self.defs.seq(&root.0), &self.params]));
        type State = (i64, HashMap<TermKey, Expr>);
        let (mut at, paused) = match timing::resume::<State>(&key) {
            Resumed::Done(s) | Resumed::Continue(Some(s)) => {
                self.memo.extend(s.1);
                (s.0, false)
            }
            Resumed::Paused(s) => {
                self.memo.extend(s.1);
                (s.0, true)
            }
            Resumed::Continue(None) => (first, false),
        };
        let job = timing::job();
        while at + STRIDE < root.1 {
            if paused || job.out_of_time() {
                timing::save(&key, (at, std::mem::take(&mut self.memo)), false);
                return Some(Ok(timing::pause(&format!("{}_{{{}}} まで", screen_name(&root.0), timing::count_text(at as f64)))));
            }
            at += STRIDE;
            if let Err(e) = self.resolve_term_along((root.0.clone(), at)) {
                return Some(Err(e));
            }
        }
        Some(self.resolve_term_along(root.clone()))
    }

    /// 数列 `name` の `last` 番までの項を、順に進めて覚える（軌道の図のように、全部の項が要る所）。もとの道（[`Expander::resolve_term`]）は、
    /// 1 項ごとに規則の式を展開して命令の列を作る。カオスの写像では、丸めが 1 桁でも違うと先の項が別の数になるので、
    /// 続きの [`SURE`] 項がもとの道とビットまで同じときだけ使う。この道で読めない規則・複素数の項なら、何もしない
    pub(super) fn fill_ahead(&mut self, name: &str, last: i64) {
        if self.memo.contains_key(&(name.to_string(), last)) {
            return;
        }
        let Some(mut r) = self.ready(&(name.to_string(), last), SURE, true).filter(|r| !r.complex) else { return };
        r.run.moved.clear();
        let mut work = Work::default();
        while r.run.at < last {
            step(&r.tracks, &r.order, r.span, false, &mut r.run, &mut work);
            let m = r.run.at;
            let new: Vec<f64> = r.run.near.iter().map(|n| n[(m % r.span) as usize].re).collect();
            // 発散した先・値の無い項は、もとの道に言わせる
            if new.iter().any(|v| !v.is_finite()) {
                return;
            }
            for (name, v) in r.names.iter().zip(new) {
                self.term_depth.insert((name.clone(), m), 0);
                self.memo.insert((name.clone(), m), Expr::Num(v));
            }
        }
    }

    /// 数列 `root` の遠い項。この道で読めなければ None（もとの道へ）
    pub(super) fn marched(&mut self, root: &TermKey) -> Option<Result<Expr, String>> {
        let ready = self.ready(root, CHECK, false)?;
        self.run_to(root, ready)
    }

    /// 進める用意: 規則の命令の列と、初めの項。続きの `check` 項が、もとの道の値と合わなければ（`exact` なら、ビットまで同じでなければ）None
    fn ready(&mut self, root: &TermKey, check: i64, exact: bool) -> Option<Ready> {
        let first = self.defs.first_known_term(&root.0, self.params).unwrap_or(0).max(0);
        // ここから先を進める
        let base = first + WARM;
        if root.1 <= base + check || self.term_evaluation.is_some() {
            return None;
        }
        // 規則の右辺から順にたどれる数列を集める
        let mut names = vec![root.0.clone()];
        let mut plans: Vec<(i64, Expr, Vec<(usize, i64)>)> = Vec::new();
        while plans.len() < names.len() {
            let name = names[plans.len()].clone();
            let seq = self.defs.seq(&name)?;
            // どの番号も、初めの規則が決める
            let rule = seq.rules.first().filter(|r| r.index.step == 1)?;
            // 途中の項を別に決めた行・スライダーがあれば、もとの道
            let fixed = self.params.keys().any(|p| initial_index(&name, p).is_some_and(|k| k > base - 8)) || self.defs.starts.keys().any(|(n, k)| *n == name && *k > base - 8);
            if fixed {
                return None;
            }
            let (var, shift) = (rule.index.var.clone(), rule.index.shift);
            let mut uses: Vec<(usize, i64)> = Vec::new();
            let bad = std::cell::Cell::new(false);
            let found = std::cell::RefCell::new((&mut names, &mut uses));
            let body = rule.body.rewrite(&|e| {
                let Expr::Index { name: of, index } = e else {
                    // 番号の文字を束縛し直す式・数列を中で回す和
                    if let Expr::Binder { var: own, body, .. } = e {
                        let turning = std::cell::Cell::new(false);
                        body.rewrite(&|x| {
                            turning.set(turning.get() || matches!(x, Expr::Index { index, .. } if index.uses_var(own)));
                            None
                        });
                        bad.set(bad.get() || *own == var || turning.get());
                    }
                    return None;
                };
                self.defs.seq(of)?;
                if !index.uses_var(&var) {
                    return None;
                }
                let Some(c) = offset(index, &var) else {
                    bad.set(true);
                    return None;
                };
                let (names, uses) = &mut *found.borrow_mut();
                let which = names.iter().position(|n| n == of).unwrap_or_else(|| {
                    names.push(of.clone());
                    names.len() - 1
                });
                let use_ = (which, shift - c);
                let k = uses.iter().position(|u| *u == use_).unwrap_or_else(|| {
                    uses.push(use_);
                    uses.len() - 1
                });
                Some(Expr::Var(slot(2 * k)))
            });
            if bad.get() || names.len() > 16 {
                return None;
            }
            let body = body.substitute(&|v| (v == var).then(|| Expr::Var(COUNT.into())));
            plans.push((shift, body, uses));
        }
        let span = plans.iter().flat_map(|p| &p.2).map(|u| u.1).max().unwrap_or(1).max(1);
        if span > WARM / 2 || plans.iter().flat_map(|p| &p.2).any(|u| u.1 < 0) {
            return None;
        }
        // 同じ番号の項を使う数列（b_n = a_n + 1）は、使われる方から先に
        let mut order: Vec<usize> = Vec::new();
        while order.len() < plans.len() {
            let next = (0..plans.len()).find(|k| !order.contains(k) && plans[*k].2.iter().all(|u| u.1 > 0 || order.contains(&u.0)))?;
            order.push(next);
        }
        // 初めの項（もとの道で）。前の WARM/2 項と、進めた値を確かめる項
        let from = base - span.max(WARM / 2) + 1;
        let known: Vec<Vec<C>> = names.iter().map(|name| (from..=base + check).map(|m| self.known_number(name, m)).collect()).collect::<Option<_>>()?;
        let mut near = vec![vec![C::default(); span as usize]; names.len()];
        for (near, known) in near.iter_mut().zip(&known) {
            for m in base - span + 1..=base {
                near[(m % span) as usize] = known[(m - from) as usize];
            }
        }
        // 項が実数でない番号があるか（i を掛ける規則は、4 つに 1 つだけ 1 になる）
        let complex = known.iter().flatten().any(|v| v.im != 0.0);
        let mut tracks = Vec::with_capacity(names.len());
        for (shift, body, uses) in &plans {
            let body = if complex {
                body.substitute(&|v| {
                    let k: usize = v.strip_prefix('#')?.parse().ok().filter(|k| *k >= 100)?;
                    let i = Expr::Bin(BinOp::Mul, Box::new(Expr::Var(format!("#{}", k + 1))), Box::new(Expr::Const(crate::parser::Constant::I)));
                    Some(Expr::Bin(BinOp::Add, Box::new(Expr::Var(v.into())), Box::new(i)))
                })
            } else {
                body.clone()
            };
            let body = self.scalar(&body).ok()?;
            let parts = if complex {
                let part = |f| Expr::Call(f, vec![body.clone()]);
                vec![part(Func::Re), part(Func::Im)]
            } else {
                vec![body.clone()]
            };
            let letters: Vec<String> = std::iter::once(COUNT.to_string()).chain((0..uses.len()).flat_map(|k| [slot(2 * k), slot(2 * k + 1)])).collect();
            let letters: Vec<&str> = letters.iter().map(String::as_str).collect();
            let programs = parts.iter().map(|p| Program::compile_with(p, &letters, self.params)).collect::<Result<Vec<_>, _>>().ok()?;
            programs.iter().flat_map(|p| p.used_params()).for_each(|p| note_param(p));
            tracks.push(Track { shift: *shift, uses: uses.clone(), set: ProgramSet::new(&programs), counts: body.uses_var(COUNT) });
        }
        // 項が整数だけなら丸めは入らない。偶奇で場合を分ける規則は、少しずらすと別の規則になる
        let moved = if known.iter().flatten().all(|v| v.re.fract() == 0.0 && v.im.fract() == 0.0) {
            Vec::new()
        } else {
            near.iter().map(|v| v.iter().map(|v| v * (1.0 + 2f64.powi(-50))).collect()).collect()
        };
        let mut run = Run { at: base, near, moved };
        let mut work = Work::default();
        // 続きの項が、もとの道と合うか
        for m in base + 1..=base + check {
            step(&tracks, &order, span, complex, &mut run, &mut work);
            for (near, known) in run.near.iter().zip(&known) {
                let (a, b) = (near[(m % span) as usize], known[(m - from) as usize]);
                let same = |a: f64, b: f64| a == b || a.is_nan() && b.is_nan() || (a - b).abs() <= 1e-12 * a.abs().max(b.abs());
                if !same(a.re, b.re) || !same(a.im, b.im) || exact && (a.re.to_bits(), a.im.to_bits()) != (b.re.to_bits(), b.im.to_bits()) {
                    return None;
                }
            }
        }
        let texts: Vec<String> = plans.iter().map(|p| format!("{:?}{:?}", p.1, p.2)).collect();
        Some(Ready { names, texts, tracks, order, span, complex, run })
    }

    /// 用意した所から `root` の番号まで進める
    fn run_to(&mut self, root: &TermKey, ready: Ready) -> Option<Result<Expr, String>> {
        let Ready { texts, tracks, order, span, complex, mut run, .. } = ready;
        let mut work = Work::default();
        let key = format!("漸化式 {} {}", root.0, timing::digest(&[&texts, &root.1, &run.near, &self.params]));
        let shown = |at: i64| format!("{}_{{{}}} まで", screen_name(&root.0), timing::count_text(at as f64));
        let paused = match timing::resume::<Run>(&key) {
            Resumed::Done(r) | Resumed::Continue(Some(r)) => {
                run = r;
                false
            }
            Resumed::Paused(r) => {
                run = r;
                true
            }
            Resumed::Continue(None) => false,
        };
        let steady = tracks.iter().all(|t| !t.counts);
        let job = timing::job();
        while run.at < root.1 {
            if paused || run.at % 4096 == 0 && job.out_of_time() {
                let at = run.at;
                timing::save(&key, run, false);
                return Some(Ok(timing::pause(&shown(at))));
            }
            let before = (steady && run.at % 1024 == 0).then(|| (run.near.clone(), run.moved.clone()));
            step(&tracks, &order, span, complex, &mut run, &mut work);
            // 番号を使わない規則で、項が動かなくなったら、その先はずっと同じ
            if let Some((near, moved)) = before {
                let still = |a: &[Vec<C>], b: &[Vec<C>]| {
                    let bits = |v: C| (v.re.to_bits(), v.im.to_bits());
                    a.iter().zip(b).all(|(a, b)| a.iter().zip(b).all(|(x, y)| bits(*x) == bits(*y)) && a.iter().all(|x| bits(*x) == bits(a[0])))
                };
                if still(&run.near, &near) && still(&run.moved, &moved) {
                    run.at = root.1;
                }
            }
        }
        let value = run.near[0][(root.1 % span) as usize];
        let other = run.moved.first().map(|m| m[(root.1 % span) as usize]);
        timing::save(&key, run, true);
        if let Some(w) = other {
            if value.re.is_finite() && value.im.is_finite() && !((w - value).norm() <= 1e-5 * value.norm().max(w.norm()).max(1e-9)) {
                return Some(Err(sensitive(&root.0, root.1)));
            }
        }
        Some(Ok(number_of(value)))
    }

    /// もとの道で求めた項の、数の値
    fn known_number(&mut self, name: &str, k: i64) -> Option<C> {
        let e = self.term_value(name, k).ok()?;
        self.numeric_value(&e)
    }
}

/// 初めの値の丸めで変わってしまう項の誤り
pub(super) fn sensitive(name: &str, k: i64) -> String {
    format!("{name}_{k} は、初項の丸め（10⁻¹⁵ ほどの違い）で値が変わってしまうので、数値では決められません")
}

/// 使い回す作業領域
#[derive(Default)]
struct Work {
    regs: Vec<Vec<f64>>,
    vars: Vec<f64>,
}

/// 番号を 1 つ進める
fn step(tracks: &[Track], order: &[usize], span: i64, complex: bool, run: &mut Run, work: &mut Work) {
    let m = run.at + 1;
    work.regs.resize_with(tracks.len(), Vec::new);
    for near in [&mut run.near, &mut run.moved].into_iter().filter(|n| !n.is_empty()) {
        // 上書きする所（m − span の項）を、まだ使う数列がある
        let mut new = [C::default(); 16];
        for &k in order {
            let t = &tracks[k];
            work.vars.clear();
            work.vars.push((m - t.shift) as f64);
            for &(of, back) in &t.uses {
                let v = if back == 0 { new[of] } else { near[of][((m - back) % span) as usize] };
                work.vars.extend([v.re, v.im]);
            }
            let mut out = [0.0; 2];
            t.set.eval_point(&work.vars, &mut work.regs[k], &mut out[..if complex { 2 } else { 1 }]);
            new[k] = C::new(out[0], out[1]);
        }
        for (n, v) in near.iter_mut().zip(new) {
            n[(m % span) as usize] = v;
        }
    }
    run.at = m;
}

/// 値を式に（実数なら数 1 つ）
fn number_of(v: C) -> Expr {
    if v.im == 0.0 {
        return Expr::Num(v.re);
    }
    let i = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(v.im)), Box::new(Expr::Const(crate::parser::Constant::I)));
    Expr::Bin(BinOp::Add, Box::new(Expr::Num(v.re)), Box::new(i))
}
