//! 漸化式の番号を 1 つずつ進めて、番号ごとの条件の全部・どれか・初めて成り立つ番号を求める命令
//! （文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」。節は [`crate::recurrence_rule`] が作る）。
//!
//! 番号 n の条件の余裕を $g_n$（$g_n\le0$ か $g_n<0$ が「成り立つ」）、$m_n=g_n/(1+\lvert g_n\rvert)$ として、∀ は $\max_nm_n$、∃ は $\min_nm_n$。
//! 符号は $g_n$ と同じで、値は [−1, 1] に収まる（$\lvert z_{60}\rvert$ が $10^{100}$ を超えても、格子の補間と境目の許しが壊れない）。
//!
//! - 桁あふれ（大きな有限の値から ±∞・値なし）は、そこで止めて、それまでの値を使う（飛んでいく点の $\lvert z_n\rvert\ge1$ は真のまま）
//! - 規則の値が無い点（0/0 など）は、その先の項が無いので、∀ は成り立たない・∃ はそれまでの値

use crate::eval::{Params, Program, ProgramSet};
use dashu::base::{BitTest, UnsignedAbs};
use crate::exact::convert::Converter;
use crate::exact::term::Term;
use crate::exact::{algebraic, Stop};
use crate::interval::{Dec, DecInterval, Interval};
use crate::parser::Expr;
use std::cell::Cell;

/// 節の名前: `@#orbit(#n; 向き, 状態の番号, 範囲か, 番号の数, 番号…, 初項…) (余裕, 規則…)`
pub(crate) const OP: &str = "#orbit";
/// 番号の文字
pub(crate) const INDEX: &str = "#n";
/// 終わりの無い範囲で調べる番号の数（既定。脱出時間の図の回数と同じ）
pub(crate) const STEPS: i64 = 100;

/// ⚙ の鍵: 終わりの無い範囲で調べる番号の数
const KEY: &str = "terms";

/// 終わりの無い範囲で調べる番号の数（行の ⚙ の値。無ければ [`STEPS`]）
pub(crate) fn steps() -> i64 {
    (crate::views::settings().number(KEY, STEPS as f64) as i64).max(1)
}

thread_local! {
    /// 終わりの無い番号を途中まで調べて、決まらなかった点があったか
    static OPEN: Cell<bool> = const { Cell::new(false) };
    /// 決まらなかった点を、逆の答えにするか（[`settle`]）
    static TURNED: Cell<bool> = const { Cell::new(false) };
}

/// 真偽の行 `read` を読む。途中の番号までしか調べていない点で答えが変わりうるなら、「真」「偽」と言い切らない:
/// 決まらなかった点を全部逆の答えにして、もう一度読んで比べる
pub(crate) fn settle<T>(read: impl Fn() -> Result<T, String>) -> Result<T, String> {
    if TURNED.get() {
        return read();
    }
    OPEN.set(false);
    let out = read()?;
    let verdict = || {
        let k = crate::expand::kind_label()?;
        let truth = if k.starts_with(TRUE) { true } else if k.starts_with(FALSE) { false } else { return None };
        Some((truth, k))
    };
    let Some((truth, kind)) = verdict().filter(|_| OPEN.get()) else { return Ok(out) };
    TURNED.set(true);
    let again = read();
    TURNED.set(false);
    let same = again.is_ok() && verdict().is_some_and(|v| v.0 == truth);
    crate::expand::set_kind(if same {
        kind
    } else {
        let rest = &kind[if truth { TRUE } else { FALSE }.len()..];
        let says = if truth { "成り立つ" } else { "成り立たない" };
        format!("調べた {} 個の値では{says}（その先の番号でもそうかは決められません）{rest}", steps())
    });
    Ok(out)
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

/// 何を求めるか
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// 番号の全部で成り立つか
    All,
    /// どれかの番号で成り立つか
    Any,
    /// 初めて成り立つ番号（余裕が 0 以下）
    First,
    /// 初めて成り立つ番号（余裕が 0 より小さい）
    FirstStrict,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::All, Kind::Any, Kind::First, Kind::FirstStrict];
}

/// 調べる番号
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Range {
    Span(i64, i64),
    List(Vec<i64>),
}

impl Range {
    pub(crate) fn last(&self) -> i64 {
        match self {
            Range::Span(_, b) => *b,
            Range::List(v) => v.iter().copied().max().unwrap_or(i64::MIN),
        }
    }

    fn has(&self, n: i64) -> bool {
        match self {
            Range::Span(a, b) => (*a..=*b).contains(&n),
            Range::List(v) => v.binary_search(&n).is_ok(),
        }
    }
}

/// k 番目の状態の成分（変数の一覧に出ないように、番号つきの名前にする）
pub(crate) fn slot(k: usize) -> Expr {
    Expr::Index { name: "#s".into(), index: Box::new(Expr::Num(k as f64)) }
}

/// 節を作る。`from` は初項の状態の番号、`starts`・`rules` は状態の成分ごとの初項と規則、`g` は余裕
pub(crate) fn node(kind: Kind, from: i64, range: &Range, starts: &[Expr], rules: &[Expr], g: &Expr) -> Expr {
    let num = |k: i64| Expr::Num(k as f64);
    let (span, list) = match range {
        Range::Span(a, b) => (1, vec![*a, *b]),
        Range::List(v) => (0, v.clone()),
    };
    let head = [kind as i64, from, span, list.len() as i64];
    let args = head.into_iter().chain(list).map(num).chain(starts.iter().cloned()).collect();
    let body = Expr::Tuple(std::iter::once(g.clone()).chain(rules.iter().cloned()).collect());
    Expr::Binder { op: OP.into(), var: INDEX.into(), args, body: Box::new(body) }
}

/// 式に節があるか
pub(crate) fn inside(e: &Expr) -> bool {
    let found = Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, .. } if op == OP));
        None
    });
    found.get()
}

/// 状態がこの大きさを超えていれば、次の値なしは桁あふれとみなす
const HUGE: f64 = 1e30;
/// 状態がこの大きさを超えたら、桁あふれの前に止める（4 乗までの規則なら、1 回進めてもあふれない）
const OVER: f64 = 1e75;
/// 点がこれより少なければ、1 点ずつ計算する（縁を詰める所は数点ずつ呼ぶので、列を作るほうが重い）
const FEW: usize = 8;
/// 余裕がこれより大きければ（∃ は小さければ）、その先を調べても答えの符号は変わらない
const SURE: f64 = 1e6;

fn squash(g: f64) -> f64 {
    if g.is_infinite() { g.signum() } else { g / (1.0 + g.abs()) }
}

/// 節の頭: 種類・初項の番号・調べる番号と、引数の中の初項の始まる場所
fn head(args: &[Expr]) -> Option<(Kind, i64, Range, usize)> {
    let whole = |k: usize| if let Some(Expr::Num(v)) = args.get(k) { Some(*v as i64) } else { None };
    let kind = *Kind::ALL.get(whole(0)? as usize)?;
    let count = whole(3)? as usize;
    let list = (4..4 + count).map(whole).collect::<Option<Vec<_>>>()?;
    let range = match (whole(2)?, &list[..]) {
        (1, [a, b]) => Range::Span(*a, *b),
        _ => Range::List(list),
    };
    Some((kind, whole(1)?, range, 4 + count))
}

/// 状態の成分 `#s[k]` を、名前の文字 `#sk` に
fn named(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Index { name, index } if name == "#s" => if let Expr::Num(k) = **index { Some(Expr::Var(format!("#s{k}"))) } else { None },
        _ => None,
    })
}

/// 終わりの無い番号で決まらなかった点に印を付け、逆の答えにするときは値を替える
fn told(kind: Kind, range: &Range, d: f64) -> f64 {
    let unsure = matches!(range, Range::Span(..)) && (kind == Kind::All && d <= 0.0 || kind == Kind::Any && d >= 0.0);
    if unsure {
        OPEN.set(true);
    }
    match (unsure && TURNED.get(), kind) {
        (true, Kind::All) => 1.0,
        (true, _) => -1.0,
        _ => d,
    }
}

/// 厳密の道で追う状態の数の、分子・分母の長さの上限（ビット。2 乗のある規則は、番号ごとに桁が倍になる）
const LONG: usize = 128;
/// 余裕の数値がこれより 0 に近い番号だけ、分数の値で決める
const EDGE: f64 = 1e-9;

/// 厳密値の道: 数だけの初項・規則なら、∀・∃ の値の符号（−1・0・1）を返す。境目から離れた番号は数値の値で、
/// 境目の近くの番号は、番号を進めながら追った分数の値で（c = −2 の $z_n$ はずっと ±2 で、$\lvert z_n\rvert\le2$ の境目にちょうど乗る）
pub(crate) fn exact(c: &mut Converter, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let stop = |why: &str| Stop::NotFound(why.into());
    let bad = || stop("漸化式の条件の形");
    let o = Orbit::compile(args, body, &[], c.context().1).map_err(Stop::NotFound)?;
    if !matches!(o.kind, Kind::All | Kind::Any) {
        return Err(stop("初めて成り立つ番号は、まだ厳密に計算できません"));
    }
    let (Some((.., first)), Expr::Tuple(items)) = (head(args), body) else { return Err(bad()) };
    let items: Vec<Expr> = items.iter().map(named).collect();
    let (margin, rules) = items.split_first().ok_or_else(bad)?;
    let short = |t: Term| match &t {
        Term::Num(q) if q.numerator().clone().unsigned_abs().bit_len().max(q.denominator().clone().bit_len()) <= LONG => Some(t),
        _ => None,
    };
    // 分数の状態（長くなりすぎたら None）と、数値の状態
    let mut state: Option<Vec<Term>> = args[first..].iter().map(|e| c.term(&named(e)).ok().and_then(short)).collect();
    let ns = rules.len();
    let (mut regs, mut out, mut at) = ([Vec::new(), Vec::new()], vec![0.0; ns + 1], vec![0.0; ns + 1]);
    at[ns] = o.from as f64;
    o.begin.eval_point(&at, &mut regs[0], &mut out[1..]);
    // 成り立つか成り立たないかが、その番号だけで決まる符号
    let decisive = if o.kind == Kind::All { 1 } else { -1 };
    let mut at_edge = false;
    for n in o.from..=o.range.last() {
        let size = Orbit::size(out[1..].iter().copied());
        if size > OVER {
            break;
        }
        at[..ns].copy_from_slice(&out[1..]);
        at[ns] = n as f64;
        o.step.eval_point(&at, &mut regs[1], &mut out);
        let vars = || state.as_ref().map(|s| s.iter().cloned().enumerate().map(|(k, t)| (format!("#s{k}"), t)).chain([(INDEX.to_string(), Term::int(n))]).collect::<Vec<_>>());
        if o.range.has(n) {
            let sign = match out[0] {
                g if g.is_nan() => return Err(stop("値の無い番号があります")),
                g if g.abs() > EDGE => if g > 0.0 { 1 } else { -1 },
                _ => {
                    let g = c.term_with(vars().ok_or_else(|| stop("項が長くなりすぎます"))?, margin)?;
                    algebraic::of_term(&g).ok_or_else(|| stop("条件の値が、根号の式になりません"))?.sign()
                }
            };
            if sign == decisive {
                return Ok(Term::int(i64::from(sign)));
            }
            at_edge |= sign == 0;
        }
        state = vars().and_then(|v| rules.iter().map(|r| c.term_with(v.clone(), r).ok().and_then(short)).collect());
    }
    let rest = if at_edge { 0.0 } else { -f64::from(decisive) };
    Ok(Term::int(told(o.kind, &o.range, rest) as i64))
}

/// 命令 1 つ。式の変数は、使う座標・状態の成分・番号の順
#[derive(Debug)]
pub struct Orbit {
    pub(crate) kind: Kind,
    pub(crate) from: i64,
    pub(crate) range: Range,
    pub(crate) starts: Vec<Program>,
    pub(crate) rules: Vec<Program>,
    pub(crate) margin: Program,
    /// 初項の全部
    begin: ProgramSet,
    /// 余裕と、次の状態の全部（同じ計算を共有する）
    step: ProgramSet,
    used: Vec<String>,
}

impl Orbit {
    pub(crate) fn compile(args: &[Expr], body: &Expr, coords: &[&str], params: &Params) -> Result<Orbit, String> {
        let bad = || "内部エラー: 漸化式の条件の形".to_string();
        let Expr::Tuple(items) = body else { return Err(bad()) };
        let (kind, from, range, first) = head(args).ok_or_else(bad)?;
        let starts = &args[first..];
        let names: Vec<String> = (0..starts.len()).map(|k| format!("#s{k}")).collect();
        let vars: Vec<&str> = coords.iter().copied().chain(names.iter().map(String::as_str)).chain([INDEX]).collect();
        let read = |e: &Expr| Program::compile_with(&named(e), &vars, params);
        let (margin, rules) = items.split_first().ok_or_else(bad)?;
        if rules.len() != starts.len() {
            return Err(bad());
        }
        let starts = starts.iter().map(read).collect::<Result<Vec<_>, _>>()?;
        let rules = rules.iter().map(read).collect::<Result<Vec<_>, _>>()?;
        let margin = read(margin)?;
        let all: Vec<Program> = std::iter::once(&margin).chain(&rules).cloned().collect();
        let (begin, step) = (ProgramSet::new(&starts), ProgramSet::new(&all));
        let out = Orbit { kind, from, range, starts, rules, margin, begin, step, used: Vec::new() };
        let mut used: Vec<String> = Vec::new();
        for p in out.programs() {
            for n in p.used_params() {
                if !used.contains(n) {
                    used.push(n.clone());
                }
            }
        }
        Ok(Orbit { used, ..out })
    }

    fn programs(&self) -> impl Iterator<Item = &Program> {
        self.starts.iter().chain(&self.rules).chain([&self.margin])
    }

    /// 使ったパラメータ
    pub(crate) fn used_params(&self) -> &[String] {
        &self.used
    }

    /// 塗りの値が、値の無い点の無い連続な関数か（規則・初項・余裕が多項式）
    pub(crate) fn smooth(&self) -> bool {
        self.programs().all(|p| p.plainly_total())
    }

    /// まだ何も調べていないときの値
    fn blank(&self) -> f64 {
        match self.kind {
            Kind::All => -1.0,
            Kind::Any => 1.0,
            _ => f64::NAN,
        }
    }

    /// 状態の大きさの最大（有限でなければ ∞）
    fn size(state: impl Iterator<Item = f64>) -> f64 {
        state.map(|v| if v.is_finite() { v.abs() } else { f64::INFINITY }).fold(0.0, f64::max)
    }

    /// 番号 n の余裕 g で値 d を直し、この先も調べるか
    fn mark(&self, n: i64, g: f64, size: f64, d: &mut f64) -> bool {
        match self.kind {
            Kind::All if g.is_nan() => {
                // 余裕に値が無い番号は、成り立たない（大きな状態からの桁あふれは、決めずに止める）
                if size < HUGE {
                    *d = 1.0;
                }
                false
            }
            Kind::All => {
                *d = d.max(squash(g));
                g < SURE
            }
            Kind::Any => {
                *d = d.min(if g.is_nan() { 1.0 } else { squash(g) });
                !(g <= -SURE)
            }
            Kind::First | Kind::FirstStrict => {
                let hit = g < 0.0 || g == 0.0 && self.kind == Kind::First;
                if hit {
                    *d = n as f64;
                }
                !hit
            }
        }
    }

    /// 調べ終わった値
    fn told(&self, d: f64) -> f64 {
        told(self.kind, &self.range, d)
    }

    /// 1 点での値。`regs`・`out` は作業領域
    fn one(&self, coords: impl Iterator<Item = f64>, regs: &mut [Vec<f64>; 2], out: &mut Vec<f64>, at: &mut Vec<f64>) -> f64 {
        at.clear();
        at.extend(coords);
        if at.iter().any(|c| !c.is_finite()) {
            return f64::NAN;
        }
        let (nc, ns) = (at.len(), self.starts.len());
        at.resize(nc + ns, 0.0);
        at.push(self.from as f64);
        out.resize(ns + 1, 0.0);
        self.begin.eval_point(at, &mut regs[0], &mut out[1..]);
        let (mut d, mut before, last) = (self.blank(), 0.0, self.range.last());
        for n in self.from..=last {
            let size = Self::size(out[1..].iter().copied());
            if size > OVER {
                // 規則に値が無い（桁あふれではない）
                return if size.is_infinite() && before < HUGE && self.kind == Kind::All { 1.0 } else { d };
            }
            at[nc..nc + ns].copy_from_slice(&out[1..]);
            at[nc + ns] = n as f64;
            self.step.eval_point(at, &mut regs[1], out);
            if self.range.has(n) && !self.mark(n, out[0], size, &mut d) {
                return d;
            }
            before = size;
        }
        d
    }

    /// `cols` は座標の列。結果は `dst`（同じ長さ）
    pub(crate) fn eval(&self, cols: &[&[f64]], dst: &mut [f64]) {
        let len = dst.len();
        if len <= FEW {
            let (mut regs, mut out, mut at) = ([Vec::new(), Vec::new()], Vec::new(), Vec::new());
            for (j, d) in dst.iter_mut().enumerate() {
                *d = self.told(self.one(cols.iter().map(|c| c[j]), &mut regs, &mut out, &mut at));
            }
            return;
        }
        self.eval_many(cols, dst);
        dst.iter_mut().for_each(|d| *d = self.told(*d));
    }

    /// 点が多いときの [`Orbit::eval`]
    fn eval_many(&self, cols: &[&[f64]], dst: &mut [f64]) {
        let len = dst.len();
        // 生きている点だけを詰めた列: 座標・状態・番号
        let mut alive: Vec<usize> = Vec::with_capacity(len);
        for (j, d) in dst.iter_mut().enumerate() {
            let ok = cols.iter().all(|c| c[j].is_finite());
            *d = if ok { self.blank() } else { f64::NAN };
            if ok {
                alive.push(j);
            }
        }
        let (nc, ns) = (cols.len(), self.starts.len());
        let mut inputs: Vec<Vec<f64>> = cols.iter().map(|c| alive.iter().map(|&j| c[j]).collect()).collect();
        inputs.resize(nc + ns, vec![0.0; alive.len()]);
        inputs.push(vec![self.from as f64; alive.len()]);
        let run = |p: &ProgramSet, inputs: &[Vec<f64>], out: &mut Vec<f64>| {
            let refs: Vec<&[f64]> = inputs.iter().map(Vec::as_slice).collect();
            out.clear();
            p.eval_points(&refs, inputs[nc + ns].len(), out);
        };
        // 点ごとに、次の状態を並べたもの（`skip` 個目から）
        let (mut out, mut skip) = (Vec::new(), 0);
        run(&self.begin, &inputs, &mut out);
        let mut before = vec![0.0f64; alive.len()];
        let last = self.range.last();
        for n in self.from..=last {
            let wide = skip + ns;
            let mut keep = vec![true; alive.len()];
            for (j, b) in before.iter_mut().enumerate() {
                let next = &out[j * wide + skip..(j + 1) * wide];
                let size = Self::size(next.iter().copied());
                if size > OVER {
                    if size.is_infinite() && *b < HUGE && self.kind == Kind::All {
                        dst[alive[j]] = 1.0;
                    }
                    keep[j] = false;
                }
                for (k, v) in next.iter().enumerate() {
                    inputs[nc + k][j] = *v;
                }
                *b = size;
            }
            shrink(&mut alive, &mut inputs, &mut before, &keep);
            if alive.is_empty() {
                return;
            }
            inputs[nc + ns].fill(n as f64);
            run(&self.step, &inputs, &mut out);
            skip = 1;
            if self.range.has(n) {
                let wide = ns + 1;
                let keep: Vec<bool> = (0..alive.len()).map(|j| self.mark(n, out[j * wide], before[j], &mut dst[alive[j]])).collect();
                if keep.contains(&false) {
                    let mut each = 0;
                    for (j, _) in keep.iter().enumerate().filter(|k| *k.1) {
                        out.copy_within(j * wide..(j + 1) * wide, each * wide);
                        each += 1;
                    }
                    out.truncate(each * wide);
                    shrink(&mut alive, &mut inputs, &mut before, &keep);
                }
            }
        }
    }

    /// 1 点での値
    pub(crate) fn eval_one(&self, coords: &[f64]) -> f64 {
        self.told(self.one(coords.iter().copied(), &mut [Vec::new(), Vec::new()], &mut Vec::new(), &mut Vec::new()))
    }

    /// 座標の箱の上での値の範囲
    pub(crate) fn interval(&self, boxes: &[Interval]) -> Option<Interval> {
        let d = self.interval_dec(boxes);
        (!d.is_empty() && d.lo.is_finite() && d.hi.is_finite()).then(|| Interval::new(d.lo, d.hi))
    }

    /// 飾り付きの区間演算: 状態の箱を進める。箱が広がりすぎたら、それまでに分かった側の端だけを言う
    pub(crate) fn interval_dec(&self, boxes: &[Interval]) -> DecInterval {
        /// 状態の箱の広さの上限
        const WIDE: f64 = 1e3;
        if matches!(self.kind, Kind::First | Kind::FirstStrict) || TURNED.get() {
            return DecInterval::entire(Dec::Trv);
        }
        let all = self.kind == Kind::All;
        // 途中で止めたときの値の範囲: ∀ は今の下限から 1 まで、∃ は −1 から今の上限まで
        let (mut lo, mut hi) = if all { (-1.0, -1.0) } else { (1.0, 1.0) };
        let smooth = self.smooth();
        let mut dec = Dec::Com;
        let stopped = |lo: f64, hi: f64, dec: Dec| {
            let i = if all { Interval::new(lo, 1.0) } else { Interval::new(-1.0, hi) };
            DecInterval::new(i, if smooth { dec.max(Dec::Dac) } else { Dec::Trv })
        };
        let (nc, ns) = (boxes.len(), self.starts.len());
        let mut inputs = boxes.to_vec();
        inputs.extend(std::iter::repeat_n(Interval::point(0.0), ns));
        inputs.push(Interval::point(self.from as f64));
        let mut next: Vec<DecInterval> = self.starts.iter().map(|p| p.eval_interval_dec(&inputs)).collect();
        let last = self.range.last();
        for n in self.from..=last {
            for (k, d) in next.iter().enumerate() {
                if d.is_empty() || !(d.hi - d.lo <= WIDE) || d.lo.abs().max(d.hi.abs()) > HUGE {
                    return stopped(lo, hi, dec);
                }
                dec = dec.min(d.dec);
                inputs[nc + k] = Interval::new(d.lo, d.hi);
            }
            inputs[nc + ns] = Interval::point(n as f64);
            if self.range.has(n) {
                let g = self.margin.eval_interval_dec(&inputs);
                if g.is_empty() || g.lo.is_nan() || g.hi.is_nan() {
                    return stopped(lo, hi, dec);
                }
                dec = dec.min(g.dec);
                let (a, b) = (squash(g.lo), squash(g.hi));
                (lo, hi) = if all { (lo.max(a), hi.max(b)) } else { (lo.min(a), hi.min(b)) };
                // 符号が決まれば、その先の番号は見なくてよい
                if all && lo > 0.0 || !all && hi < 0.0 {
                    return stopped(lo, hi, dec);
                }
            }
            if n < last {
                next = self.rules.iter().map(|p| p.eval_interval_dec(&inputs)).collect();
            }
        }
        DecInterval::new(Interval::new(lo, hi), dec)
    }
}

/// `keep` が偽の点を、列から除く
fn shrink(alive: &mut Vec<usize>, inputs: &mut [Vec<f64>], before: &mut Vec<f64>, keep: &[bool]) {
    if !keep.contains(&false) {
        return;
    }
    let mut each = keep.iter();
    alive.retain(|_| *each.next().unwrap_or(&true));
    for v in inputs.iter_mut().chain([before]) {
        let mut each = keep.iter();
        v.retain(|_| *each.next().unwrap_or(&true));
    }
}

/// 番号ごとの条件の入った集合の開閉を、条件の形から（画面に渡す番号 [`crate::boundary::Outline2d::info`] の 1 つ目: 1 開・2 閉・4 言わない）。
/// 縁の細かい枝は折れ線の型からは決まらない。番号ごとの条件が入っていないか、形から決まらなければ None
///
/// 番号に終わりが無いとき、調べた番号までの集合と本当の集合で開閉が違いうるもの（$\forall n,\ g_n<0$・$\exists n,\ g_n\le0$ とその否定）は、言わない
pub(crate) fn openness(set: &crate::boundary::SetScene) -> Option<f64> {
    use crate::boundary::Node;
    use crate::logic::Op as Rel;
    let Node::Dnf(clauses) = &set.root else { return None };
    let lits: Vec<_> = clauses.iter().flatten().collect();
    let own = |k: usize| set.atoms.get(k).and_then(|a| a.g.orbit());
    if !lits.iter().any(|l| own(l.atom).is_some()) {
        return None;
    }
    let strict = lits[0].rel;
    if !matches!(strict, Rel::Lt | Rel::Le) || lits.iter().any(|l| l.rel != strict) {
        return Some(4.0);
    }
    for l in &lits {
        let Some(m) = own(l.atom) else {
            if !set.atoms[l.atom].g.plainly_total() {
                return Some(4.0);
            }
            continue;
        };
        // 余裕が 0 より小さい側（flip なら大きい側）が、番号の全部の条件か
        let every = (m.kind == Kind::All) != l.flip;
        let endless = matches!(m.range, Range::Span(..));
        if !m.smooth() || endless && every != (strict == Rel::Le) {
            return Some(4.0);
        }
    }
    Some(if strict == Rel::Lt { 1.0 } else { 2.0 })
}

/// 番号ごとの条件の縁（横 `n` 等分の格子の線。線分ごとに 2 点と NaN）。
///
/// 縁は拡大するほど細かく枝分かれする（マンデルブロ集合）ので、ふつうの陰関数のように、触れる点・段差・線の途切れを
/// 升の中まで追いかけると終わらない。格子の辺の上で符号の変わる所だけを二分法で詰めて結ぶ
pub(crate) fn contour(g: &Program, dom: crate::mesh::Domain, n: usize) -> Vec<f32> {
    const HALVES: usize = 18;
    let m = n + 1;
    let at = |axis: usize, k: usize| dom.lo[axis] + (dom.hi[axis] - dom.lo[axis]) * k as f64 / n as f64;
    let inside = |pts: &[[f64; 2]]| -> Vec<bool> {
        let cols: Vec<Vec<f64>> = (0..g.vars().len()).map(|a| pts.iter().map(|p| if a < 2 { p[a] } else { 0.0 }).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; pts.len()];
        g.eval_batch_real(&refs, &mut out);
        out.into_iter().map(|v| v <= 0.0).collect()
    };
    let grid: Vec<[f64; 2]> = (0..m * m).map(|k| [at(0, k % m), at(1, k / m)]).collect();
    let set = inside(&grid);
    // 符号の変わる辺（始点の番号, 縦か）と、その上の点
    let mut index = std::collections::HashMap::new();
    let mut ends: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for k in 0..m * m {
        for (up, step, ok) in [(false, 1, k % m < n), (true, m, k / m < n)] {
            if ok && set[k] != set[k + step] {
                index.insert((k, up), ends.len());
                let (a, b) = (grid[k], grid[k + step]);
                ends.push(if set[k] { (a, b) } else { (b, a) });
            }
        }
    }
    let middle = |e: &([f64; 2], [f64; 2])| [0.5 * (e.0[0] + e.1[0]), 0.5 * (e.0[1] + e.1[1])];
    for _ in 0..HALVES {
        let mids: Vec<[f64; 2]> = ends.iter().map(middle).collect();
        for ((e, p), hit) in ends.iter_mut().zip(&mids).zip(inside(&mids)) {
            if hit { e.0 = *p } else { e.1 = *p }
        }
    }
    let mut out = Vec::new();
    let mut line = |a: Option<&usize>, b: Option<&usize>| {
        let (Some(a), Some(b)) = (a, b) else { return };
        for k in [*a, *b] {
            let p = middle(&ends[k]);
            out.extend(crate::origin::xy32(p[0], p[1]));
        }
        out.extend([f32::NAN; 3]);
    };
    for k in (0..n * m).filter(|k| k % m < n) {
        let [bottom, right, top, left] = [(k, false), (k + 1, true), (k + m, false), (k, true)].map(|e| index.get(&e));
        let found: Vec<&usize> = [bottom, right, top, left].into_iter().flatten().collect();
        match found[..] {
            [a, b] => line(Some(a), Some(b)),
            // 向かい合う 2 つの角が中: 角ごとに切り離す
            [_, _, _, _] if set[k] => {
                line(bottom, left);
                line(right, top);
            }
            [_, _, _, _] => {
                line(bottom, right);
                line(top, left);
            }
            _ => {}
        }
    }
    out
}
