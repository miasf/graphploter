//! 信号（文書 25 の 2.8・FV8 畳み込みとスペクトル）。
//!
//! - `f ∗ g`: `latex.ts` は `\ast` を `⊛` にして渡し、解析器は**両側が関数の名前のときだけ** [`crate::parser::CONVOLVE`] の節にする
//!   （数・スライダー・`f(x)` は積のまま。D6）。ここの [`convolve`] が値を作る: 両側を展開し、どちらかが 1 変数の関数でなければ積に戻す。
//!   値は、跳びで分けた区間ごとの多項式（計算の芯は [`pieces`]）を場合分けの式にしたもの。だからほかの式と同じように、微分・値・
//!   面の中で使える。計算した範囲の外は、点ごとの積分の節（[`crate::pointwise::integral`]）にする
//! - 関数の中のスライダーは、ここで数にしてしまう（式に残らない）ので、[`crate::expand::note_params`] で「使った」に数える。
//!   覚えた結果の鍵には、展開した 2 つの式と、使ったスライダーの値が入る
//! - 動く窓は [`row`]（`SHAPES`）が [`Shaped::Over`] で重ねる: $f(s)$・$g(x-s)$・積の下の面積と、結果の点
//! - `spectrum(f)` は [`super::VIEWS`]（届く文は `{spectrum}(f)`）。FFT は `crate::fourier::fft`
//! - ⚙ の鍵: `sweep`（窓を重ねるか）・`from`・`to`（スペクトルの区間）・`rate`（1 あたりの標本の数。無ければ自動）・
//!   `window`（`hann`・`none`・`hamming`・`blackman`）・`map`（時間ごとの色の図）・`span`（その短い区間の幅）
//! - テストは `core/tests/view_signal.rs` と [`pieces`] の中

use std::cell::RefCell;
use std::rc::Rc;

use num_complex::Complex64 as C;

use super::{Row, Shaped, CONTEXT};
use crate::breakpoints::{self, Kind};
use crate::diff::{add, diff_n_marked, mul, sub};
use crate::eval::{Params, Program};
use crate::expand::{arg_name, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, CONVOLVE};
use crate::raster::{Raster, RasterKind};
use crate::scene::{Cells, Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing;

mod pieces;

use pieces::{Beyond, Cell, Convolution, Fail, Halt, Source, Table};

// ---------------------------------------------------------------------------
// ∗ の読み方
// ---------------------------------------------------------------------------

/// `⊛` のある行の、どちらに読んだかの 1 行（種類の文の後ろに付く）
pub fn star_note(source: &str) -> Option<String> {
    let stars = source.matches('⊛').count();
    if stars == 0 {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).unwrap_or_default();
    let mut found = Vec::new();
    chains.iter().flat_map(|c| &c.exprs).for_each(|e| convolutions(e, &mut found));
    let of_functions: Vec<&Expr> = found.into_iter().filter(|e| is_function(e)).collect();
    let product = "∗ は積と読みました。畳み込みは (f ∗ g)(x) と書きます";
    let Some(first) = of_functions.first() else { return Some(product.into()) };
    let read = format!("{} は畳み込み", star_text(first));
    let used: usize = of_functions.iter().map(|e| star_count(e)).sum();
    Some(if used < stars { format!("{read}。ほかの ∗ は積と読みました") } else { read })
}

/// 畳み込みの節（いちばん外のものだけ）
fn convolutions<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Op { op, .. } if op == CONVOLVE => out.push(e),
        Expr::Neg(a) => convolutions(a, out),
        Expr::Bin(_, a, b) => {
            convolutions(a, out);
            convolutions(b, out);
        }
        Expr::Call(_, v) | Expr::Tuple(v) | Expr::List(v, ..) | Expr::Apply { args: v, .. } | Expr::Op { args: v, .. } | Expr::Matrix { items: v, .. } => v.iter().for_each(|a| convolutions(a, out)),
        Expr::Binder { args, body, .. } => {
            args.iter().for_each(|a| convolutions(a, out));
            convolutions(body, out);
        }
        _ => {}
    }
}

fn star_count(e: &Expr) -> usize {
    match e {
        Expr::Op { op, args } if op == CONVOLVE => 1 + args.iter().map(star_count).sum::<usize>(),
        _ => 0,
    }
}

/// ∗ の片側が 1 変数の関数か（定義の形だけを見る。値は計算しない）
fn is_function(e: &Expr) -> bool {
    fn named(name: &str, depth: u32) -> bool {
        match crate::expand::current_defs().get(name) {
            Some(crate::expand::Def::Function { args, .. }) => args.len() == 1,
            // h = f ∗ g・h = f + g・h = f ∘ g
            Some(crate::expand::Def::Value(e)) => depth < 16 && valued(e, depth + 1),
            _ => name.starts_with("one_"),
        }
    }
    fn valued(e: &Expr, depth: u32) -> bool {
        match e {
            Expr::Var(n) | Expr::Prime { name: n, .. } => named(n, depth),
            Expr::Op { op, args } if op == CONVOLVE || op == "compose" => args.iter().all(|a| valued(a, depth)),
            Expr::Neg(a) => valued(a, depth),
            // f + g・2f は関数、f(x) の形（関数 × 式）は値
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => valued(a, depth) || valued(b, depth),
            Expr::Bin(BinOp::Mul, a, b) => valued(b, depth) && (valued(a, depth) || !a.uses_var("x")),
            Expr::Bin(BinOp::Div, a, _) => valued(a, depth),
            _ => false,
        }
    }
    valued(e, 0)
}

/// 関数の側の、読める形（`f`・`f′`・`f ∗ g`）
fn star_text(e: &Expr) -> String {
    match e {
        Expr::Var(n) if n.contains('_') => n.replace('_', ""),
        Expr::Op { op, args } if op == CONVOLVE => args.iter().map(star_text).collect::<Vec<_>>().join(" ∗ "),
        Expr::Var(n) => n.clone(),
        Expr::Prime { name, order } => format!("{name}{}", "′".repeat(*order as usize)),
        _ => "関数".into(),
    }
}

// ---------------------------------------------------------------------------
// 畳み込む関数
// ---------------------------------------------------------------------------

/// 畳み込む関数 1 つ。式の変数は `#0`
struct Operand {
    prog: Program,
    body: Expr,
    params: Params,
    /// 0 になる所で跳ぶ・折れる・発散する式
    parts: Vec<Program>,
    /// 跳びが限りなく続くか（$\lfloor x\rfloor$・$\operatorname{mod}$・$\operatorname{sign}(\sin x)$・$\tan x$）
    steps: bool,
    /// くり返しでない跳び・折れ目（数直線の全部で）
    turns: Vec<f64>,
    /// 細い山の中心と両側
    peaks: Vec<f64>,
    /// 畳み込みの結果そのものなら、その表（値も跳びの位置も、もう分かっている）
    table: Option<Rc<Made>>,
}

/// 符号の変わり目がこれより多ければ、限りなく続くとみる
const ENDLESS: usize = 12;

/// 0 から倍々に離れる点の間で、符号の変わる所（値の有る無しが変わる所も）
fn sign_changes(p: &Program) -> Vec<f64> {
    let mut xs: Vec<f64> = (-80..=160).map(|k| 2f64.powf(f64::from(k) / 4.0) * 1.000_37).filter(|x| *x < FAR).flat_map(|x| [x, -x]).collect();
    xs.push(0.0);
    xs.sort_by(f64::total_cmp);
    let ys = real(p, &xs);
    let at = |x: f64| real(p, &[x])[0];
    let mut out = Vec::new();
    for k in 1..xs.len() {
        let (l, r) = (ys[k - 1], ys[k]);
        if r == 0.0 {
            // ちょうど 0 の所（0 が続くなら、その始まりだけ）
            if l != 0.0 {
                out.push(xs[k]);
            }
        } else if l != 0.0 && (l.is_nan() != r.is_nan() || (!l.is_nan() && (l > 0.0) != (r > 0.0))) {
            out.push(edge(&|x| { let v = at(x); v.is_nan() == l.is_nan() && (l.is_nan() || (v > 0.0) == (l > 0.0)) }, xs[k - 1], xs[k]));
        }
        if out.len() > ENDLESS {
            break;
        }
    }
    out
}

/// 跳びの位置を探す範囲（$\pm 2^{40}$）
const FAR: f64 = 1_099_511_627_776.0;

impl Operand {
    fn new(body: &Expr, params: &Params) -> Result<Operand, String> {
        let var = arg_name(0);
        let prog = Program::compile_with(body, &[&var], params)?;
        let mut found = Vec::new();
        breakpoints::collect(body, &var, &mut found);
        let mut steps = found.iter().any(|p| p.1 == Kind::Integer);
        let parts: Vec<Program> = found.iter().filter(|p| p.1 != Kind::Integer).filter_map(|(g, _)| Program::compile_with(g, &[&var], params).ok()).collect();
        let mut turns = Vec::new();
        for p in &parts {
            let found = sign_changes(p);
            // 遠くまで何度も符号が変わる式（sin 3x）の跳びは、使う範囲だけで探す（[`Source::marks`]）
            if found.len() > ENDLESS { steps = true } else { turns.extend(found) }
        }
        let peaks = breakpoints::quadratic_peaks(body, &var, params)
            .into_iter()
            .filter(|p| !p.moving)
            .filter_map(|p| {
                let c = Program::compile_with(&p.center, &[], params).ok()?;
                let c = real(&c, &[])[0];
                Some(std::iter::once(c).chain(p.width.into_iter().flat_map(move |h| [c - 6.0 * h, c - 2.0 * h, c + 2.0 * h, c + 6.0 * h])))
            })
            .flatten()
            .filter(|c| c.is_finite() && c.abs() < FAR)
            .collect();
        Ok(Operand { prog, body: body.clone(), params: params.clone(), parts, steps, turns, peaks, table: known(body) })
    }

    fn values(&self, xs: &[f64]) -> Vec<f64> {
        real(&self.prog, xs)
    }
}

/// 点での実数の値
fn real(p: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![f64::NAN; xs.len().max(1)];
    if xs.is_empty() { p.eval_batch_real(&[], &mut out) } else { p.eval_batch_real(&[xs], &mut out) }
    out
}

/// `is(a)` と違う値になる所を、a と b の間で二分法で詰める
fn edge(is: &dyn Fn(f64) -> bool, a: f64, b: f64) -> f64 {
    let (mut l, mut r) = (a, b);
    loop {
        let m = 0.5 * (l + r);
        if m <= l.min(r) || m >= l.max(r) {
            return r;
        }
        if is(m) { l = m } else { r = m }
    }
}

impl Source for Rc<Operand> {
    fn eval(&self, xs: &[f64]) -> Vec<f64> {
        match &self.table {
            Some(t) if xs.iter().all(|x| t.table.knows(*x)) => xs.iter().map(|&x| t.table.value(x)).collect(),
            _ => self.values(xs),
        }
    }

    fn grain(&self, xs: &[f64]) -> f64 {
        let Some(t) = &self.table else { return 0.0 };
        let (a, b) = xs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
        t.table.cells.iter().filter(|c| c.b >= a && c.a <= b).fold(0.0, |m, c| m.max(c.err))
    }

    fn marks(&self, a: f64, b: f64) -> Vec<f64> {
        if let Some(t) = &self.table {
            return t.marks.iter().copied().filter(|m| *m >= a && *m <= b).collect();
        }
        if !self.steps && self.parts.is_empty() {
            return Vec::new();
        }
        // 1 回に見つかる数には限りがあるので、多ければ区間を分けて探し直す
        fn search(o: &Operand, a: f64, b: f64, depth: u32, out: &mut Vec<f64>) {
            let found = breakpoints::find(&o.body, &arg_name(0), &o.params, a, b).points;
            if found.len() > 40 && depth < 6 {
                for k in 0..8 {
                    let at = |k: usize| a + (b - a) * k as f64 / 8.0;
                    search(o, at(k), at(k + 1), depth + 1, out);
                    out.push(at(k + 1));
                }
            } else {
                out.extend(found);
            }
        }
        let mut out = Vec::new();
        search(self, a, b, 0, &mut out);
        out
    }

    fn far_marks(&self) -> Vec<f64> {
        if let Some(t) = &self.table {
            return t.far.clone();
        }
        let mut out = self.peaks.clone();
        out.extend(&self.turns);
        if !self.steps {
            out.extend(breakpoints::find(&self.body, &arg_name(0), &self.params, f64::NEG_INFINITY, f64::INFINITY).points.into_iter().filter(|x| x.abs() < FAR));
        }
        out
    }
}

// ---------------------------------------------------------------------------
// f ∗ g の値
// ---------------------------------------------------------------------------

/// 計算した畳み込み
#[derive(Clone)]
struct Made {
    f: Rc<Operand>,
    g: Rc<Operand>,
    table: Table,
    /// 値の跳び・折れ目の位置（計算した範囲の中）と、そのうち限りなく続かないもの
    marks: Vec<f64>,
    far: Vec<f64>,
    /// ∗ の値にした式
    body: Expr,
    /// f・g の 0 でない値の出る範囲
    ends: [(f64, f64); 2],
    /// 途中でないか
    done: bool,
}

impl Made {
    /// 計算した範囲の外にも値が続くなら、(どこまでも続くほうの関数, 範囲の限られたほう)
    fn endless(&self) -> Option<(Rc<Operand>, Rc<Operand>)> {
        let far = 1e4 * self.table.width.max(1.0);
        let far = self.table.knows(-far) && self.table.knows(far);
        let open = |k: usize| self.ends[k].0.is_infinite() || self.ends[k].1.is_infinite();
        match (far, open(0), open(1)) {
            (true, ..) | (_, false, false) | (_, true, true) => None,
            (_, true, false) => Some((self.f.clone(), self.g.clone())),
            (_, false, true) => Some((self.g.clone(), self.f.clone())),
        }
    }
}

/// 覚えておく結果の数（古いものから忘れる）
const KEEP: usize = 48;

thread_local! {
    /// いちばん後に作った（使った）結果（窓の絵を描く [`row`] が受け取る）
    static LAST: RefCell<Option<Rc<Made>>> = const { RefCell::new(None) };
    static MADE: RefCell<Vec<(String, Result<Rc<Made>, String>)>> = const { RefCell::new(Vec::new()) };
}

fn recall(key: &str) -> Option<Result<Rc<Made>, String>> {
    MADE.with(|m| m.borrow().iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
}

fn remember(key: &str, made: Result<Rc<Made>, String>) {
    MADE.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|(k, _)| k != key);
        if m.len() >= KEEP {
            m.drain(..1);
        }
        m.push((key.into(), made));
    });
}

/// 式が、前に計算した畳み込みの値そのものなら、その結果（$h = f \ast g$ をさらに畳み込むとき）
fn known(body: &Expr) -> Option<Rc<Made>> {
    if !matches!(body, Expr::Call(Func::Piece, _)) {
        return None;
    }
    MADE.with(|m| m.borrow().iter().filter_map(|(_, v)| v.as_ref().ok()).find(|v| v.body == *body).cloned())
}

/// ∗ の片側の関数の本体（`#0` の式）。1 変数の関数でなければ `None`
fn side(x: &mut Expander, e: &Expr) -> Result<Result<Expr, Val>, String> {
    let v = match e {
        // f′ ∗ g
        Expr::Prime { name, order } => match x.def_value(name)? {
            Some(Val::Fn { arity: 1, body }) => Val::Fn { arity: 1, body: diff_n_marked(&body, &arg_name(0), *order as usize)? },
            _ => x.val(e)?,
        },
        Expr::Var(n) if n.starts_with("one_") && x.defs.get(n).is_none() && !x.params.contains_key(n) => {
            return Err("畳み込みの中の指示関数 𝟏 は、f(x) = 𝟏(x) のように 1 行で名前を付けてから、f ∗ g と書いてください".into());
        }
        e => x.val(e)?,
    };
    Ok(match v {
        Val::Fn { arity: 1, body } => match body {
            Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. } => return Err(format!("畳み込む関数 {} の値は、数 1 つにしてください（ベクトル・リストの畳み込みはできません）", star_text(e))),
            body => Ok(body),
        },
        v => Err(v),
    })
}

/// `f ⊛ g` の値
pub(crate) fn convolve(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a, b] = args else { return Err("内部エラー: 畳み込みの引数の数".into()) };
    let (f, g) = match (side(x, a)?, side(x, b)?) {
        (Ok(f), Ok(g)) => (f, g),
        (f, g) => {
            // どちらかが関数でない（行列・点・2 変数の関数の名前）: 今までどおり積
            let back = |v: Result<Expr, Val>| v.map_or_else(|v| v, |body| Val::Fn { arity: 1, body });
            let whole = Expr::Bin(BinOp::Mul, Box::new(a.clone()), Box::new(b.clone()));
            return x.bin(BinOp::Mul, back(f), back(g), &whole);
        }
    };
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    g.collect_vars(&mut names);
    names.retain(|n| *n != arg_name(0));
    let sliders: Vec<String> = names.iter().filter(|n| x.params.contains_key(*n)).cloned().collect();
    names.retain(|n| !x.params.contains_key(n));
    if let Some(n) = names.first() {
        let first = n.as_str();
        if n.starts_with('#') || matches!(n.as_str(), "x" | "y" | "z" | "w" | "t" | "u" | "v" | "theta" | "phi" | "rho" | "r") {
            let n = if n.starts_with('#') { "ほかの引数" } else { n };
            let own = star_text(if f.uses_var(first) { a } else { b });
            return Err(format!("畳み込む関数 {own} の中に、{n} があります（{own} の右辺には、引数とスライダーだけを使ってください）"));
        }
        // 決めていない名前: 式の計算の段の「変数 'a' はここでは使えません」（スライダーを足すボタンの出る誤り）に任せる
        let node = Expr::Op { op: CONVOLVE.into(), args: vec![f, g] };
        return Ok(Val::Fn { arity: 1, body: add(Expr::Var(n.clone()), node) });
    }
    crate::expand::note_params(&sliders);
    if let Some(v) = shifted(x, &f, &g)? {
        return Ok(Val::Fn { arity: 1, body: v });
    }
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    if zero(&f) || zero(&g) {
        return Ok(Val::Fn { arity: 1, body: Expr::Num(0.0) });
    }
    let made = make(&f, &g, &sliders, x.params, [&star_text(a), &star_text(b)], true)?;
    LAST.with(|l| *l.borrow_mut() = Some(made.clone()));
    Ok(Val::Fn { arity: 1, body: made.body.clone() })
}

/// δ(x − c) との畳み込み: 相手を c だけずらしたもの（どちらにも δ が無ければ `None`）
fn shifted(x: &Expander, f: &Expr, g: &Expr) -> Result<Option<Expr>, String> {
    let (delta, other) = match (crate::expand::has_dirac(f), crate::expand::has_dirac(g)) {
        (false, false) => return Ok(None),
        (true, _) => (f, g),
        (false, true) => (g, f),
    };
    let var = arg_name(0);
    if let Expr::Call(Func::Dirac, args) = delta {
        // 中身が 1 次式 c x + d なら、重さは 1/|c|、位置は −d/c
        let p = Program::compile_with(&args[0], &[&var], x.params)?;
        let v = real(&p, &[0.0, 1.0, 2.0, -3.0]);
        let (d, c) = (v[0], v[1] - v[0]);
        let linear = v.iter().zip([0.0, 1.0, 2.0, -3.0]).all(|(v, t)| (v - (c * t + d)).abs() <= 1e-12 * (c.abs() + d.abs()));
        let straight = crate::solve::form::degree(&args[0], &[&var], &[&var], x.params).is_some_and(|d| d <= 1);
        if linear && straight && c != 0.0 {
            let at = sub(Expr::Var(var.clone()), Expr::Num(-d / c));
            let moved = other.substitute(&|n: &str| (n == var).then(|| at.clone()));
            return Ok(Some(mul(Expr::Num(1.0 / c.abs()), moved)));
        }
    }
    Err("デルタ関数 δ を含む畳み込みは、片方が δ(x − c) だけの関数のときに計算できます（δ と、ほかの項を別の関数に分けて、畳み込みどうしを足してください）".into())
}

/// 動かしている間か（粗くてよい）
fn coarse() -> bool {
    CONTEXT.with(|c| c.borrow().as_ref().is_some_and(|c| c.coarse))
}

/// 計算する $x$ の範囲: 表示範囲の横に余裕を付けて、2 の累乗の幅の升目にそろえたもの（少し動かしても計算し直さない）
fn stretch(lo: f64, hi: f64) -> (f64, f64) {
    let w = 2f64.powf((hi - lo).log2().ceil());
    if !(w.is_finite() && w > 0.0) {
        return (-16.0, 16.0);
    }
    ((lo / w).floor() * w - 0.5 * w, (hi / w).ceil() * w + 0.5 * w)
}

/// 畳み込みを計算する（覚えていれば使う）。`swap` は、順番を組み替えてよいか。時間が来たら、途中までの結果を返して知らせる
fn make(f: &Expr, g: &Expr, sliders: &[String], params: &Params, names: [&str; 2], swap: bool) -> Result<Rc<Made>, String> {
    let (lo, hi) = crate::expand::view_x();
    let (x0, x1) = stretch(lo, hi);
    let tol = if coarse() { 1e-5 } else { 1e-10 };
    let values: Vec<_> = sliders.iter().map(|n| (n, params[n])).collect();
    // f ∗ g と g ∗ f は同じ値だが、動く窓の絵が違うので別に覚える
    let key = timing::digest(&[&"convolve", f, g, &values, &x0, &x1, &tol]);
    if let Some(m) = recall(&key) {
        if let Ok(m) = &m {
            cut_note(&m.table);
        }
        return m;
    }
    // どこまでも続く関数 P との畳み込みの結果 P ∗ Q に、もう 1 つ畳み込むとき: 計算した範囲の外が要らないように P ∗ (Q ∗ g) の順にする
    // （組み替えた先では、もう組み替えない）
    let swapped = match (known(f).and_then(|t| t.endless()), known(g).and_then(|t| t.endless())) {
        (Some((p, q)), _) => Some((p, q, g)),
        (None, Some((p, q))) => Some((p, q, f)),
        _ => None,
    };
    if let Some((p, q, rest)) = swapped.filter(|_| swap) {
        let inner = make(&q.body, rest, sliders, params, names, false)?;
        let whole = make(&p.body, &inner.body, sliders, params, names, false)?;
        let made = Rc::new(Made { f: Rc::new(Operand::new(f, params)?), g: Rc::new(Operand::new(g, params)?), ..(*whole).clone() });
        if whole.done && inner.done {
            remember(&key, Ok(made.clone()));
        }
        return Ok(made);
    }
    // 最後は、余裕の無い範囲でやり直しているか
    type Work = (Rc<Operand>, Rc<Operand>, Convolution, bool);
    let (f, g, mut c, mut narrow, go) = match timing::resume::<Work>(&key) {
        timing::Resumed::Paused((f, g, c, narrow)) => (f, g, c, narrow, false),
        timing::Resumed::Continue(Some((f, g, c, narrow))) | timing::Resumed::Done((f, g, c, narrow)) => (f, g, c, narrow, true),
        timing::Resumed::Continue(None) => {
            let (f, g) = (Rc::new(Operand::new(f, params)?), Rc::new(Operand::new(g, params)?));
            let c = Convolution::new(Box::new(f.clone()), Box::new(g.clone()), x0, x1, tol, true);
            (f, g, c, false, true)
        }
    };
    let job = timing::job();
    let mut done = if go { c.run(&|| job.out_of_time()) } else { Err(Halt::Pause) };
    if done == Err(Halt::Many) && !narrow {
        // 速く振れる関数: 余裕を付けずに、見えている範囲だけでやり直す
        narrow = true;
        c = Convolution::new(Box::new(f.clone()), Box::new(g.clone()), lo, hi, tol, false);
        done = c.run(&|| job.out_of_time());
    }
    match done {
        Ok(()) => {
            let made = Rc::new(finish(f, g, &c, true));
            cut_note(&made.table);
            remember(&key, Ok(made.clone()));
            Ok(made)
        }
        Err(Halt::Pause) => {
            timing::note_unfinished(&format!("畳み込み {} %", (100.0 * c.progress()).floor()));
            let made = Rc::new(finish(f.clone(), g.clone(), &c, false));
            timing::save(&key, (f, g, c, narrow), false);
            Ok(made)
        }
        Err(Halt::Many) => {
            let e = Err(format!("{} ∗ {} の値が細かく変わりすぎて、この表示範囲では計算できません（横の範囲をせまくしてください）", names[0], names[1]));
            remember(&key, e.clone());
            e
        }
        Err(Halt::Fail(why)) => {
            let e = Err(trouble(&why, names, [&f, &g]));
            remember(&key, e.clone());
            e
        }
    }
}

fn cut_note(t: &Table) {
    if t.cut {
        crate::expand::add_note("∞ まで続く振動を途中で打ち切った近似です");
    }
    if t.rough {
        crate::expand::add_note("限りなく速く振れる所を粗く計算した近似です");
    }
}

/// 計算できない理由と直し方
fn trouble(why: &Fail, [f, g]: [&str; 2], sides: [&Rc<Operand>; 2]) -> String {
    match why {
        Fail::Diverges(x) => format!(
            "{f} ∗ {g} の積分 ∫ {f}(s) {g}(x − s) ds が収束しません（x = {} で調べました）。どちらかの関数を、遠くで 0 に近づく形か、範囲を限った形（𝟏 を掛けた形）にしてください",
            num(*x)
        ),
        Fail::Unsure => format!("{f} ∗ {g} の積分が収束するかを確かめられません（遠くで小さくならないか、小さくなるのが遅すぎます）。どちらかの関数に 𝟏 を掛けて、範囲を限ってください"),
        Fail::Undefined(k) => {
            let n = if *k == 0 { f } else { g };
            // 値が複素数の関数
            let xs: Vec<f64> = (0..40).map(|k| (f64::from(k) - 19.7) * 0.37).collect();
            let mut vs = vec![C::new(0.0, 0.0); xs.len()];
            sides[*k].prog.eval_batch(&[&xs], &mut vs);
            if vs.iter().filter(|v| v.re.is_finite() && v.im.abs() > 1e-9 * v.re.abs().max(1.0)).count() > 30 {
                return format!("{n} の値が複素数なので、{f} ∗ {g} を計算できません。実部と虚部を別の関数にして、それぞれを畳み込んでください（例: a(x) = Re({n}(x))）");
            }
            format!("{f} ∗ {g} の値がありません。{n} に、値の無い所（実数にならない所・発散する所）があります。場合分けで、そこを 0 と書いてください（例: x > 0 のとき √x、ほかは 0）")
        }
    }
}

/// 計算した区間を、ふつうの式と、跳びの位置の表にする
fn finish(f: Rc<Operand>, g: Rc<Operand>, c: &Convolution, done: bool) -> Made {
    let table = c.table();
    let sums = |a: &[f64], b: &[f64]| {
        let mut v: Vec<f64> = a.iter().flat_map(|p| b.iter().map(move |q| p + q)).filter(|m| *m >= table.lo && *m <= table.hi).collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|p, q| (*p - *q).abs() <= 1e-13 * q.abs().max(1e-3));
        v
    };
    let marks = sums(&c.f.marks, &c.g.marks);
    let far = sums(c.f.far_marks(), c.g.far_marks());
    let ((f0, f1), (g0, g1)) = (c.f.extent(), c.g.extent());
    let body = expression(&table, &f.body, &g.body, (f0, f1, g0, g1));
    Made { f, g, table, marks, far, body, ends: [(f0, f1), (g0, g1)], done }
}

/// 区間ごとの多項式を、式にする（変数は `#0`）
fn expression(t: &Table, f: &Expr, g: &Expr, ends: (f64, f64, f64, f64)) -> Expr {
    let x = Expr::Var(arg_name(0));
    let num = Expr::Num;
    let mut out: Vec<Expr> = Vec::new();
    // 1 つの場合: 余裕 m ≥ 0（strict なら m > 0）のとき v
    let mut case = |strict: bool, m: Expr, v: Expr| out.extend([num(1.0), num(f64::from(u8::from(strict))), m, v]);
    let below = sub(num(t.lo), x.clone());
    let above = sub(x.clone(), num(t.hi));
    // 計算した範囲の外: 0 か、点ごとの積分。積分の節は、範囲の中では両端を 0 にする（使わない値を計算しない。値なしにすると、
    // 式の全部が遅い複素数の計算に回る）。∞ から ∞ までの積分と、画面の 100 万倍より遠くまで計算してあるときは、その先は値なし
    let outside = |margin: &Expr, edge: f64| {
        if edge.abs() > 1e6 * t.width {
            return num(f64::INFINITY);
        }
        direct(f, g, &x, margin, ends).unwrap_or(num(f64::INFINITY))
    };
    case(true, below.clone(), if t.below == Beyond::Zero { num(0.0) } else { outside(&below, t.lo) });
    joined(&t.cells, &x, &mut case);
    case(true, above.clone(), if t.above == Beyond::Zero { num(0.0) } else { outside(&above, t.hi) });
    Expr::Call(Func::Piece, out)
}

/// 区間ごとの多項式の場合分けを、`case`（余裕 m > 0 か、余裕, 値）に順に渡す
fn joined(cells: &[Cell], x: &Expr, case: &mut dyn FnMut(bool, Expr, Expr)) {
    let num = Expr::Num;
    for run in runs(cells) {
        let v = match run {
            [c] if c.undefined() => num(f64::NAN),
            [c] => horner(c.powers(), &mul(num(2.0 / (c.b - c.a)), sub(x.clone(), num(0.5 * (c.a + c.b))))),
            cells => {
                // 左の端の値に、区間ごとの増えた分を足す: x を [a, b] に寄せた位置 u ∈ [−1, 1] で p(u) − p(−1) = (u + 1) q(u)。
                // 場合分けの数を増やさないので、境目の 1 つずつを描く側が調べずに済む（値はもともとつながっている）。
                // 隣どうしの端の値のわずかな違いは、まん中の値にそろえる（足していくうちに、ずれがたまらないように）
                let n = cells.len();
                let ends: Vec<f64> = (0..=n)
                    .map(|k| match k {
                        0 => cells[0].value(cells[0].a),
                        k if k == n => cells[n - 1].value(cells[n - 1].b),
                        k => 0.5 * (cells[k - 1].value(cells[k - 1].b) + cells[k].value(cells[k].a)),
                    })
                    .collect();
                let mut terms = vec![num(ends[0])];
                for (k, c) in cells.iter().enumerate() {
                    let near = Expr::Call(Func::Max, vec![num(c.a), Expr::Call(Func::Min, vec![num(c.b), x.clone()])]);
                    let up = mul(num(2.0 / (c.b - c.a)), sub(near, num(c.a)));
                    let mut p = c.powers();
                    p.resize(p.len().max(2), 0.0);
                    p[1] += 0.5 * ((ends[k + 1] - ends[k]) - (c.value(c.b) - c.value(c.a)));
                    // 組み立て除法で (u + 1) を外す
                    let mut q = vec![0.0; p.len() - 1];
                    let mut carry = 0.0;
                    for j in (1..p.len()).rev() {
                        carry = p[j] - carry;
                        q[j - 1] = carry;
                    }
                    terms.push(mul(up.clone(), horner(q, &sub(up, num(1.0)))));
                }
                total(terms)
            }
        };
        case(false, sub(num(run[run.len() - 1].b), x.clone()), v);
    }
}

/// 滑らかな関数 `f`（$[a, b]$）の値を表す式（`at` は引数の式）。15 次の多項式が追いつくまで区間を半分にする。範囲の外は値なし
pub(super) fn fitted(f: &dyn Fn(f64) -> f64, a: f64, b: f64, at: &Expr) -> Expr {
    use fieldnum::cheb;
    let mut cells: Vec<Cell> = Vec::new();
    let mut open = vec![(a, b)];
    let mut size = 0.0f64;
    while let Some((lo, hi)) = open.pop() {
        let (mid, half) = (0.5 * (lo + hi), 0.5 * (hi - lo));
        let values = cheb::nodes().map(|t| f(mid + half * t));
        size = values.iter().filter(|v| v.is_finite()).fold(size, |m, v| m.max(v.abs()));
        let c = cheb::coefficients(&values);
        // 解の精度（10⁻¹¹ ほど）より細かくは追わない
        if values.iter().all(|v| v.is_finite()) && !cheb::settled(&c, 1e-10, size) && half > 1e-5 * (b - a) {
            open.push((mid, hi));
            open.push((lo, mid));
            continue;
        }
        cells.push(Cell { a: lo, b: hi, c: c.to_vec(), err: 0.0 });
    }
    let x = Expr::Var(arg_name(0));
    let mut out: Vec<Expr> = Vec::new();
    let mut case = |strict: bool, m: Expr, v: Expr| out.extend([Expr::Num(1.0), Expr::Num(f64::from(u8::from(strict))), m, v]);
    case(true, sub(Expr::Num(a), x.clone()), Expr::Num(f64::NAN));
    joined(&cells, &x, &mut case);
    Expr::Call(Func::Piece, out).substitute(&|n: &str| (n == arg_name(0)).then(|| at.clone()))
}

/// $\sum p_k u^k$ の式
fn horner(p: Vec<f64>, u: &Expr) -> Expr {
    let mut p = p.into_iter().rev();
    let first = Expr::Num(p.next().unwrap_or(0.0));
    p.fold(first, |v, k| add(mul(v, u.clone()), Expr::Num(k)))
}

/// 項の和（半分ずつまとめて、式の木を深くしない）
fn total(mut terms: Vec<Expr>) -> Expr {
    if terms.len() > 2 {
        let right = terms.split_off(terms.len() / 2);
        return add(total(terms), total(right));
    }
    terms.into_iter().reduce(add).unwrap_or(Expr::Num(0.0))
}

/// 続いた区間がこれより多ければ、1 つの和にまとめる（少なければ、桁の残る場合分けのまま）
const MANY: usize = 24;

/// 式にするときの、区間のまとまり（1 つずつか、続いた区間を和にするもの）。値の無い区間と、値がつながっていない所（1/√x どうしの x = 0）・
/// 大きさが桁違いに変わる所では切る（大きい値の続きに小さい値を足すと、小さいほうの桁が消える）
fn runs(cells: &[Cell]) -> Vec<&[Cell]> {
    let size = |c: &Cell| c.c.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut out: Vec<&[Cell]> = Vec::new();
    let mut close = |from: usize, to: usize| {
        if to - from > MANY { out.push(&cells[from..to]) } else { out.extend(cells[from..to].chunks(1)) }
    };
    let (mut from, mut low, mut high) = (0, f64::INFINITY, 0.0f64);
    for k in 0..cells.len() {
        let c = &cells[k];
        let s = size(c);
        let joined = k > from && {
            let p = &cells[k - 1];
            let (low, high) = (low.min(s), high.max(s));
            !p.undefined() && !c.undefined() && (p.value(p.b) - c.value(c.a)).abs() <= 1e-9 * high && high <= 1e3 * low
        };
        if !joined && k > from {
            close(from, k);
            (from, low, high) = (k, f64::INFINITY, 0.0);
        }
        (low, high) = (low.min(s), high.max(s));
    }
    close(from, cells.len());
    out
}

/// 点 `at` での値を、そのたびに積む節 $\int f(s)\,g(x-s)\,ds$（余裕 `margin` が正の所だけ。ほかは 0）。範囲が両側とも ∞ なら `None`
fn direct(f: &Expr, g: &Expr, at: &Expr, margin: &Expr, (f0, f1, g0, g1): (f64, f64, f64, f64)) -> Option<Expr> {
    let s = "#conv".to_string();
    let put = |e: &Expr, v: &Expr| e.substitute(&|n: &str| (n == arg_name(0)).then(|| v.clone()));
    let body = mul(put(f, &Expr::Var(s.clone())), put(g, &sub(at.clone(), Expr::Var(s.clone()))));
    // 0 でない所だけ: max(f の左端, x − g の右端) から min(f の右端, x − g の左端)
    let end = |own: f64, other: f64, pick: Func| match (own.is_finite(), other.is_finite()) {
        (true, true) => Expr::Call(pick, vec![Expr::Num(own), sub(at.clone(), Expr::Num(other))]),
        (true, false) => Expr::Num(own),
        (false, true) => sub(at.clone(), Expr::Num(other)),
        (false, false) => Expr::Num(own),
    };
    let (lo, hi) = (end(f0, g1, Func::Max), end(f1, g0, Func::Min));
    if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
        return None;
    }
    let outside = |e: Expr| Expr::Call(Func::Piece, vec![Expr::Num(1.0), Expr::Num(1.0), margin.clone(), e, Expr::Num(0.0), Expr::Num(0.0), Expr::Num(0.0)]);
    Some(Expr::Binder { op: crate::pointwise::integral::OP.into(), var: s, args: vec![outside(lo), outside(hi)], body: Box::new(body) })
}

// ---------------------------------------------------------------------------
// 動く窓
// ---------------------------------------------------------------------------

/// 窓のコマの数（動かしている間は少なく）
const FRAMES: usize = 121;
const FRAMES_COARSE: usize = 31;
/// 重なりの面積の、縦の帯の数
const STRIPS: usize = 96;

/// 行の右辺が畳み込みそのもの（`(f ∗ g)(x)`・`f ∗ g`）なら、その節と、引数が付いているか
fn whole(e: &Expr) -> Option<(&Expr, bool)> {
    match e {
        Expr::Op { op, .. } if op == CONVOLVE => Some((e, false)),
        Expr::Bin(BinOp::Mul, a, b) if matches!(&**b, Expr::Var(_)) => match &**a {
            Expr::Op { op, .. } if op == CONVOLVE => Some((a, true)),
            _ => None,
        },
        _ => None,
    }
}

/// 畳み込みの行 `y = (f ∗ g)(x)`・`h = f ∗ g`・`h(x) = (f ∗ g)(x)` に、動く窓を重ねる
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains('⊛') {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    if chain.exprs.len() > 2 || chain.rels.iter().any(|r| *r != crate::parser::Rel::Eq) {
        return Ok(Shaped::No);
    }
    let Some((node, applied)) = chain.exprs.last().and_then(whole) else { return Ok(Shaped::No) };
    if !is_function(node) {
        return Ok(Shaped::No);
    }
    if chain.exprs.len() == 1 && !applied {
        // f ∗ g だけの行は、そのグラフ
        return Ok(Shaped::Rewrite(format!("y=({})(x)", row.source)));
    }
    let left = &chain.exprs[0];
    let graph = chain.exprs.len() == 1 || matches!(left, Expr::Var(n) if n == "y") || crate::expand::definition_line(left).is_some_and(|d| d.1 == 1);
    if !graph {
        return Ok(Shaped::No);
    }
    // 頼みの答えに要るのは、⚙ を出すための機能の名前だけ
    if !row.draw || !row.flat || !row.settings.on("sweep", true) {
        return Ok(Shaped::Over(Scene::default()));
    }
    let Expr::Op { args, .. } = node else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (Ok(f), Ok(g)) = (side(&mut x, &args[0])?, side(&mut x, &args[1])?) else { return Ok(Shaped::No) };
    // 計算できない式の誤りは、今までの道（曲線）と同じ
    LAST.with(|l| *l.borrow_mut() = None);
    convolve(&mut x, args)?;
    let Some(made) = LAST.with(|l| l.borrow_mut().take()) else { return Ok(Shaped::Over(Scene::default())) };
    debug_assert!(made.f.body == f && made.g.body == g);
    let name = |e: &Expr| if star_count(e) > 0 { format!("({})", star_text(e)) } else { star_text(e) };
    Ok(Shaped::Over(sweep(row, &made, [&name(&args[0]), &name(&args[1])])))
}

/// 関数のグラフの点（$[a, b]$。跳びの両側にも点を置くので、跳びは縦の線になる）
fn curve(f: &Rc<Operand>, a: f64, b: f64, n: usize) -> Vec<[f64; 2]> {
    let mut xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect();
    let hair = 1e-9 * (b - a);
    xs.extend(f.marks(a, b).into_iter().chain(f.far_marks()).flat_map(|m| [m - hair, m, m + hair]).filter(|x| *x > a && *x < b));
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let ys = f.eval(&xs);
    xs.into_iter().zip(ys).map(|(x, y)| if y.is_finite() { [x, y] } else { [f64::NAN; 2] }).collect()
}

/// 1 つの窓の位置での、重なりの面積の帯（三角形）。`marks` は積の跳び
fn area(made: &Made, x: f64, view: (f64, f64), marks: &[f64]) -> Vec<P3> {
    let mut cuts: Vec<f64> = vec![view.0, view.1];
    cuts.extend(marks.iter().copied().filter(|m| *m > view.0 && *m < view.1));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    if cuts.len() - 1 > STRIPS {
        cuts = vec![view.0, view.1];
    }
    let product = |ss: &[f64]| -> Vec<f64> {
        let shifted: Vec<f64> = ss.iter().map(|s| x - s).collect();
        made.f.eval(ss).iter().zip(made.g.eval(&shifted)).map(|(a, b)| a * b).map(|v| if v.is_finite() { v } else { 0.0 }).collect()
    };
    // 帯は、積が 0 でない区間の幅に合わせて配る（どの区間にも 1 つは置く）
    let gaps = cuts.len() - 1;
    let tests: Vec<f64> = cuts.windows(2).flat_map(|w| [0.03, 0.21, 0.5, 0.79, 0.97].map(|t| w[0] + (w[1] - w[0]) * t)).collect();
    let mut wide: Vec<f64> = cuts.windows(2).zip(product(&tests).chunks(5)).map(|(w, p)| if p.iter().any(|v| *v != 0.0) { w[1] - w[0] } else { 0.0 }).collect();
    if wide.iter().all(|w| *w == 0.0) {
        wide = cuts.windows(2).map(|w| w[1] - w[0]).collect();
    }
    let total: f64 = wide.iter().sum();
    let mut share: Vec<usize> = wide.iter().map(|w| 1 + (w / total * (STRIPS - gaps) as f64) as usize).collect();
    let mut left = STRIPS - share.iter().sum::<usize>();
    let mut k = 0;
    while left > 0 {
        if wide[k % gaps] > 0.0 {
            share[k % gaps] += 1;
            left -= 1;
        }
        k += 1;
    }
    // 区間の端の値は、跳びの内側から取る
    let mut ss = Vec::with_capacity(2 * STRIPS);
    for (w, n) in cuts.windows(2).zip(&share) {
        let hair = 1e-9 * (w[1] - w[0]);
        for j in 0..*n {
            let at = |j: usize| w[0] + (w[1] - w[0]) * j as f64 / *n as f64;
            ss.extend([at(j).max(w[0] + hair), at(j + 1).min(w[1] - hair)]);
        }
    }
    let ps = product(&ss);
    (0..STRIPS)
        .flat_map(|k| {
            let ([a, b], [p, q]) = ([ss[2 * k], ss[2 * k + 1]], [ps[2 * k], ps[2 * k + 1]]);
            [[a, 0.0, 0.0], [b, 0.0, 0.0], [b, q, 0.0], [a, 0.0, 0.0], [b, q, 0.0], [a, p, 0.0]]
        })
        .collect()
}

/// 動く窓の絵: $f(s)$・$g(x-s)$・積の下の面積・結果の点。▶ で $x$ が左から右へ
fn sweep(row: &Row, made: &Made, [f, g]: [&str; 2]) -> Scene {
    let view = (row.view[0], row.view[1]);
    let n = if row.coarse { FRAMES_COARSE } else { FRAMES };
    let at = |k: usize| view.0 + (view.1 - view.0) * k as f64 / (n - 1) as f64;
    let xs: Vec<f64> = (0..n).map(at).collect();
    let hs: Vec<f64> = xs.iter().map(|&x| made.table.value(x)).collect();
    // 初めの絵は、結果のいちばん大きい所
    let first = (0..n).filter(|&k| hs[k].is_finite()).max_by(|a, b| hs[*a].abs().total_cmp(&hs[*b].abs())).unwrap_or(n / 2);
    let mut scene = Scene::default();
    let flat = |p: &[f64; 2]| if p[0].is_nan() { BREAK } else { row.place(&[p[0], p[1], 0.0]) };
    let fixed: Vec<P3> = curve(&made.f, view.0, view.1, 400).iter().map(flat).collect();
    scene.line(Layer::new(Role::Aux, &fixed).tone(1).named(&format!("{f}(s)")));
    // 裏返した g は、形を変えずに横へ動くだけ: 点 (x − y, g(y))
    let window = curve(&made.g, view.0 - view.1, view.1 - view.0, 800);
    let moved = |x: f64| window.iter().map(move |p| if p[0].is_nan() { [f64::NAN; 2] } else { [x - p[0], p[1]] });
    let line = scene.line(Layer::new(Role::Aux, &moved(xs[first]).map(|p| flat(&p)).collect::<Vec<_>>()).tone(2).named(&format!("{g}(x − s)")));
    let own = made.f.marks(view.0, view.1).into_iter().chain(made.f.far_marks()).collect::<Vec<_>>();
    let other = made.g.marks(view.0 - view.1, view.1 - view.0).into_iter().chain(made.g.far_marks()).collect::<Vec<_>>();
    let fill = |x: f64| {
        let marks: Vec<f64> = own.iter().copied().chain(other.iter().map(|m| x - m)).collect();
        area(made, x, view, &marks).iter().map(|p| row.place(p)).collect::<Vec<P3>>()
    };
    let surface = scene.fill(Layer::new(Role::Result, &fill(xs[first])).named("重なり f(s) g(x − s) の面積"));
    let dot = |k: usize| if hs[k].is_finite() { row.place(&[xs[k], hs[k], 0.0]) } else { BREAK };
    let point = scene.point(Layer::new(Role::Main, &[dot(first)]).named(&format!("({f} ∗ {g})(x)")));
    let every = |f: &dyn Fn(usize) -> Vec<P3>| (0..n).flat_map(f).flatten().collect::<Vec<f64>>();
    let texts = (0..n)
        .map(|k| if hs[k].is_finite() { format!("x = {}: 重なりの面積 {}", num(xs[k]), num(hs[k])) } else { format!("x = {}: 値なし", num(xs[k])) })
        .collect();
    let tracks = vec![
        Track { target: Target::Lines(line), part: Part::All, data: every(&|k| moved(xs[k]).map(|p| flat(&p)).collect()) },
        Track { target: Target::Fills(surface), part: Part::All, data: every(&|k| fill(xs[k])) },
        Track { target: Target::Points(point), part: Part::All, data: every(&|k| vec![dot(k)]) },
    ];
    scene.frames = Some(Frames { name: "x".into(), times: xs, at: first, tracks, texts });
    scene.note(format!("▶ で、裏返した {g} が左から右へ動く。塗った所（積 {f}(s) {g}(x − s) の下）の面積が、曲線の高さ（s 軸より下は負に数える）"));
    scene
}

// ---------------------------------------------------------------------------
// spectrum(f)
// ---------------------------------------------------------------------------

/// 窓（区間の端を滑らかに 0 へ下げる重み）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Window {
    None,
    Hann,
    Hamming,
    Blackman,
}

impl Window {
    fn read(row: &Row) -> Window {
        match row.settings.text("window") {
            Some("none") => Window::None,
            Some("hamming") => Window::Hamming,
            Some("blackman") => Window::Blackman,
            _ => Window::Hann,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Window::None => "窓なし",
            Window::Hann => "ハン窓",
            Window::Hamming => "ハミング窓",
            Window::Blackman => "ブラックマン窓",
        }
    }

    fn weight(self, k: usize, n: usize) -> f64 {
        let t = std::f64::consts::TAU * k as f64 / n as f64;
        match self {
            Window::None => 1.0,
            Window::Hann => 0.5 - 0.5 * t.cos(),
            Window::Hamming => 0.54 - 0.46 * t.cos(),
            Window::Blackman => 0.42 - 0.5 * t.cos() + 0.08 * (2.0 * t).cos(),
        }
    }

    /// 2 つの波が別の山になるのに要る、周波数の差（$1/T$ の何倍か）
    fn width(self) -> f64 {
        match self {
            Window::None => 1.0,
            Window::Hann | Window::Hamming => 2.0,
            Window::Blackman => 3.0,
        }
    }

    /// 山のそばにできる小さな山（窓の裾）より上だけを山とみる、いちばん高い山に対する割合
    fn floor(self) -> f64 {
        if self == Window::None { 0.3 } else { 0.05 }
    }
}

/// 長さがどんな数でもよい離散フーリエ変換 $X_k = \sum_j x_j e^{-2\pi i jk/n}$（2 の累乗でなければ、チャープを掛けた畳み込みにする）
fn transform(x: &[C]) -> Result<Vec<C>, String> {
    let n = x.len();
    let fft = |v: &mut Vec<C>, inverse: bool| {
        let (mut re, mut im): (Vec<f64>, Vec<f64>) = v.iter().map(|c| (c.re, c.im)).unzip();
        crate::fourier::fft(&mut re, &mut im, inverse);
        for (c, (r, i)) in v.iter_mut().zip(re.into_iter().zip(im)) {
            *c = C::new(r, i);
        }
    };
    let room = |len: usize| -> Result<Vec<C>, String> {
        let mut v = Vec::new();
        v.try_reserve_exact(len).map_err(|_| format!("標本が {} 個で多すぎて、覚えておく場所が足りません（区間を短くするか、標本の間隔を広げてください）", timing::count_text(n as f64)))?;
        v.resize(len, C::new(0.0, 0.0));
        Ok(v)
    };
    if n.is_power_of_two() {
        let mut v = room(n)?;
        v.copy_from_slice(x);
        fft(&mut v, false);
        return Ok(v);
    }
    let m = (2 * n - 1).next_power_of_two();
    // e^{−πi k²/n}。k² を 2n で割った余りで角度を作る（大きい k で桁を失わない）
    let chirp: Vec<C> = (0..n).map(|k| C::from_polar(1.0, -std::f64::consts::PI * ((k as u128 * k as u128) % (2 * n as u128)) as f64 / n as f64)).collect();
    let (mut a, mut b) = (room(m)?, room(m)?);
    for k in 0..n {
        a[k] = x[k] * chirp[k];
        b[k] = chirp[k].conj();
        if k > 0 {
            b[m - k] = b[k];
        }
    }
    fft(&mut a, false);
    fft(&mut b, false);
    a.iter_mut().zip(&b).for_each(|(p, q)| *p *= q);
    fft(&mut a, true);
    Ok((0..n).map(|k| a[k] * chirp[k]).collect())
}

/// 周波数ごとの大きさ（周波数, 大きさ。周波数の小さい順）。$A\sin(2\pi\nu x)$ の山の高さが $A$ になるようにそろえる
fn amplitudes(xs: &[C], step: f64, window: Window, real: bool) -> Result<Vec<[f64; 2]>, String> {
    let n = xs.len();
    let weights: Vec<f64> = (0..n).map(|k| window.weight(k, n)).collect();
    let total: f64 = weights.iter().sum();
    let data: Vec<C> = xs.iter().zip(&weights).map(|(x, w)| x * w).collect();
    let big = transform(&data)?;
    let unit = 1.0 / (n as f64 * step);
    Ok(if real {
        // 正と負の周波数は同じ大きさなので、まとめて正の側に。0 と、ちょうど半分の周波数は 1 つしか無い
        (0..=n / 2).map(|k| [k as f64 * unit, big[k].norm() / total * if k == 0 || 2 * k == n { 1.0 } else { 2.0 }]).collect()
    } else {
        // 負の側から順に
        let half = (n - 1) / 2;
        (0..n).map(|j| (j + n - half) % n).map(|k| [if k <= n / 2 { k as f64 } else { k as f64 - n as f64 } * unit, big[k].norm() / total]).collect()
    })
}

/// 山（周波数, 大きさ。大きい順）。隣の 3 本の対数に放物線を当てて、棒の間の位置まで見る
fn peaks(bars: &[[f64; 2]], window: Window) -> Vec<[f64; 2]> {
    let top = bars.iter().fold(0.0f64, |m, b| m.max(b[1]));
    let mut out = Vec::new();
    if !(top > 0.0) {
        return out;
    }
    let unit = if bars.len() > 1 { bars[1][0] - bars[0][0] } else { 0.0 };
    let one_sided = bars[0][0] == 0.0;
    // 正の側だけの棒は、負の側の分を足した高さ。1 つしか無い 0 も同じ物差しで比べる
    let get = |k: isize| if k < 0 { bars.get((-k) as usize) } else { bars.get(k as usize) }.map_or(0.0, |b| if k == 0 && one_sided { 2.0 * b[1] } else { b[1] });
    for (k, b) in bars.iter().enumerate() {
        let k = k as isize;
        let (l, r) = (if k == 0 && !one_sided { 0.0 } else { get(k - 1) }, get(k + 1));
        let own = get(k);
        if own < window.floor() * top || own < l || own <= r {
            continue;
        }
        // 0 の山は、棒が半分の高さ（1 つしか無い）なので、位置をずらさない
        let shift = if l > 0.0 && r > 0.0 && k > 1 {
            let (a, c, d) = (l.ln(), b[1].ln(), r.ln());
            let bend = a - 2.0 * c + d;
            if bend < 0.0 && b[1] < 1e6 * l.min(r) { (0.5 * (a - d) / bend).clamp(-0.5, 0.5) } else { 0.0 }
        } else {
            0.0
        };
        out.push([b[0] + shift * unit, b[1]]);
    }
    out.sort_by(|a, b| b[1].total_cmp(&a[1]));
    out
}

/// 名前の無い式の呼び方
const EXPRESSION: &str = "この式";

/// 調べる関数（変数は 1 つ）
struct Signal {
    prog: Program,
    name: String,
}

fn signal(row: &Row, text: &str) -> Result<Signal, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let var = arg_name(0);
    let (body, name) = match x.val(&e)? {
        Val::Fn { arity: 1, body } => (body, star_text(&e)),
        Val::Fn { arity, .. } => return Err(format!("spectrum には、1 変数の関数を渡してください（{text} は引数が {arity} 個です）")),
        Val::S(s) => {
            // 式 sin(2πx)・sin(2πt) も受ける
            let mut names = Vec::new();
            s.collect_vars(&mut names);
            names.retain(|n| !row.params.contains_key(n));
            let used = ["x", "t"].into_iter().find(|v| names.iter().any(|n| n == v));
            let Some(v) = used else {
                let Some(n) = names.first() else {
                    return Err(format!("spectrum には、関数の名前か x の式を書いてください（{text} は数です。例: f(x) = sin(2πx) の行を足して spectrum(f)）"));
                };
                return Err(format!("関数 {n} がありません（{n}(x) = … の行を足して、spectrum({n}) と書いてください）"));
            };
            (s.substitute(&|n: &str| (n == v).then(|| Expr::Var(var.clone()))), EXPRESSION.into())
        }
    };
    if matches!(body, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err(format!("spectrum の関数の値は、数 1 つにしてください（{name} はベクトル・リストです。成分ごとに分けてください）"));
    }
    let prog = row.compile(&body, &[&var]).map_err(|e| match e.split_once("（使える変数: #") {
        Some((head, _)) => format!("{head}（スライダーの行を足すか、関数の引数に入れてください）"),
        None => e,
    })?;
    Ok(Signal { prog, name })
}

/// 途中まで取った標本（時間で区切ったら、続きから）
#[derive(Clone, Default)]
struct Samples {
    values: Vec<C>,
    /// 値の無い標本の数
    missing: usize,
}

/// 1 回に続けて計算する標本の数（初め。速く終わるなら倍にしていく。積分を含む関数は 1 個に何 ms もかかる）
const BATCH: usize = 64;
/// 間隔を自動で決めるときの、標本の数の始めと終わり
const AUTO_FIRST: usize = 1 << 12;
const AUTO_LAST: usize = 1 << 18;

/// 区間 `from` から `step` おきの `n` 個の標本。時間が来たら途中まで
fn sample(row: &Row, s: &Signal, from: f64, step: f64, n: usize) -> Result<Rc<Samples>, String> {
    // 鍵には、定義を展開した式（命令の列）とスライダーの値まで入れる
    let key = timing::digest(&[&"spectrum", &s.prog.view(), &row.params, &from, &step, &n]);
    let (mut shared, go) = match timing::resume::<Rc<Samples>>(&key) {
        timing::Resumed::Done(s) => (s, false),
        timing::Resumed::Paused(s) => (s, false),
        timing::Resumed::Continue(s) => (s.unwrap_or_default(), true),
    };
    if go {
        let job = timing::job();
        // 覚えた所からは取り出してあるので、写さずに続きを足せる
        let out = Rc::make_mut(&mut shared);
        let mut batch = BATCH;
        while out.values.len() < n {
            let have = out.values.len();
            let len = batch.min(n - have);
            let began = timing::now_ms();
            if out.values.try_reserve(len).is_err() {
                return Err(format!("標本が多くて、覚えておく場所が足りません（{} 個まで計算しました。区間を短くするか、標本の間隔を広げてください）", timing::count_text(have as f64)));
            }
            let xs: Vec<f64> = (have..have + len).map(|k| from + k as f64 * step).collect();
            let mut vals = vec![C::new(0.0, 0.0); len];
            s.prog.eval_batch(&[&xs], &mut vals);
            for v in &mut vals {
                if !(v.re.is_finite() && v.im.is_finite()) {
                    *v = C::new(0.0, 0.0);
                    out.missing += 1;
                }
            }
            out.values.extend(vals);
            if timing::now_ms() - began < 5.0 {
                batch *= 2;
            }
            if job.out_of_time() {
                break;
            }
        }
    }
    let have = shared.values.len();
    timing::save(&key, shared.clone(), have >= n);
    if have < n {
        timing::note_unfinished(&format!("標本 {} 個まで", timing::count_text(have as f64)));
    }
    Ok(shared)
}

/// 標本の間隔を決めずに取った、十分細かい標本: 半端な割合（11/8 倍）で細かくしても、低いほうの大きさが変わらない所まで。`bool` は変わらなくなったか。
/// ちょうど 2 倍と比べると、周波数 1000 の波が 1 あたり 409.6 個でも 819.2 個でも 180.8 に折り返して、同じに見えてしまう
fn enough(row: &Row, s: &Signal, from: f64, long: f64, window: Window) -> Result<(Rc<Samples>, bool), String> {
    let mut n = AUTO_FIRST;
    let mut now = sample(row, s, from, long / n as f64, n)?;
    loop {
        if now.values.len() < n || n >= AUTO_LAST {
            return Ok((now, n < AUTO_LAST));
        }
        let more = n * 11 / 8 + 1;
        let next = sample(row, s, from, long / more as f64, more)?;
        if next.values.len() < more {
            return Ok((now, true));
        }
        let (a, b) = (amplitudes(&now.values, 1.0, window, false)?, amplitudes(&next.values, 1.0, window, false)?);
        let top = b.iter().fold(0.0f64, |m, v| m.max(v[1]));
        // どちらも周波数の小さい順。まん中（0）をそろえて比べる
        let zero = |v: &[[f64; 2]]| v.iter().position(|p| p[0] == 0.0).unwrap_or(0) as isize;
        let (za, zb) = (zero(&a), zero(&b));
        let last = n as isize / 2 - 1;
        let same = |j: isize| (a[(za + j) as usize][1] - b[(zb + j) as usize][1]).abs() <= 3e-3 * top;
        // どちらでも見える周波数が全部同じで、新しく見えた高い周波数にも大きな波が無い
        let quiet = b.iter().all(|p| p[0].abs() * more as f64 <= n as f64 / 2.0 || p[1] <= 3e-2 * top);
        if top == 0.0 || ((-last..=last).all(same) && quiet) {
            return Ok((now, true));
        }
        n *= 2;
        now = sample(row, s, from, long / n as f64, n)?;
    }
}

/// 書いた区間の標本を取り終えたか
fn complete(s: &Samples, fixed: bool, long: f64, step: f64) -> bool {
    !fixed || s.values.len() as f64 >= (long / step * (1.0 + 1e-12)).floor()
}

/// 途中の標本のうち、調べて見せる数
const PARTIAL: usize = 1 << 14;

/// 名前の付いた数の設定（無ければ、行を作った時の表示範囲）
fn interval(row: &Row) -> Result<(f64, f64), String> {
    let (a, b) = (row.settings.number("from", row.view[0]), row.settings.number("to", row.view[1]));
    if a < b { Ok((a, b)) } else { Err(format!("スペクトルの区間は、左の端を右の端より小さくしてください（今は {} から {}）", num(a), num(b))) }
}

/// `spectrum(f)` の行
pub fn spectrum(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let [arg] = args.as_slice() else {
        return Err("スペクトルは spectrum(f) の形で、関数を 1 つだけ書いてください（区間・標本の間隔・窓は ⚙ で決めます）".into());
    };
    let s = signal(row, &arg.text)?;
    let map = row.settings.on("map", false);
    let of = if s.name == EXPRESSION { s.name.clone() } else { format!("{} ", s.name) };
    let kind = if map { format!("{of}の時間ごとのスペクトル（横が x・縦が周波数）") } else { format!("{of}のスペクトル（横が周波数・縦が大きさ）") };
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let (from, to) = interval(row)?;
    let window = Window::read(row);
    let long = to - from;
    let rate = row.settings.text("rate").map(str::trim).filter(|t| !t.is_empty() && *t != "auto");
    let (got, step, settled) = match rate {
        Some(t) => {
            let r = t.parse::<f64>().ok().filter(|r| r.is_finite() && *r > 0.0).ok_or("1 あたりの標本の数は、0 より大きい数にしてください")?;
            let n = (long * r * (1.0 + 1e-12)).floor();
            if n < 4.0 {
                return Err(format!("標本が {n} 個しかありません（区間を長くするか、1 あたりの標本の数を増やしてください）"));
            }
            (sample(row, &s, from, 1.0 / r, n as usize)?, 1.0 / r, true)
        }
        None => {
            let (got, settled) = enough(row, &s, from, long, window)?;
            // 途中で時間が来たときは、取れた分から間隔を戻す
            let n = got.values.len().next_power_of_two().max(AUTO_FIRST);
            (got, long / n as f64, settled)
        }
    };
    let mut got = got;
    if !complete(&got, rate.is_some(), long, step) && got.values.len() > PARTIAL {
        // 標本を取り終えるまでは、初めのほうだけを調べて見せる（毎回全部を変換すると、続きが進まない）
        got = Rc::new(Samples { values: got.values[..PARTIAL].to_vec(), missing: got.missing.min(PARTIAL) });
    }
    let n = got.values.len();
    if got.missing == n {
        return Err(format!("{} は、区間 {} 〜 {} に値がありません（⚙ で区間を変えるか、式を確かめてください）", s.name, num(from), num(to)));
    }
    let mut scene = Scene::new(kind);
    scene.keep = vec![("from".into(), row.view[0].to_string()), ("to".into(), row.view[1].to_string())];
    let real = got.values.iter().all(|v| v.im.abs() <= 1e-12 * v.re.abs().max(1.0));
    let how = if rate.is_some() { "" } else { "自動。" };
    scene.note(format!(
        "x = {} 〜 {} の標本 {} 個（{how}1 あたり {} 個。{} より高い周波数は見えない）・{}",
        num(from),
        num(from + n as f64 * step),
        timing::count_text(n as f64),
        num(1.0 / step),
        num(0.5 / step),
        window.name()
    ));
    let bars = amplitudes(&got.values, step, window, real)?;
    let found = peaks(&bars, window);
    let span = n as f64 * step;
    if found.is_empty() {
        scene.note("どの標本も 0 です（スペクトルも 0）");
    } else {
        let list: Vec<String> = found.iter().take(6).map(|p| format!("{}（大きさ {}）", short(p[0], 0.02 / span), num_short(p[1]))).collect();
        let more = if found.len() > 6 { format!(" ほか {} 個", found.len() - 6) } else { String::new() };
        scene.note(format!("山の周波数: {}{more}。周波数の差が {} より小さい 2 つの波は、1 つの山になる", list.join("・"), num_short(window.width() / span)));
    }
    if got.missing > 0 {
        scene.note(format!("値の無い標本 {} 個は 0 として計算しました", timing::count_text(got.missing as f64)));
    }
    if !settled {
        scene.note("標本をこれ以上細かくしても値が定まりません（もっと高い周波数が、低い周波数に折り返して見えているかもしれません。区間を短くしてください）");
    }
    if rate.is_some() && n as f64 * step >= long * 0.999 - step {
        if let Some(text) = folded(row, &s, from, span, step, window, &found)? {
            scene.note(text);
        }
    }
    if map {
        picture(row, &mut scene, &got.values, from, step, window, real)?;
    } else {
        draw(row, &mut scene, &bars, &found);
        // 調べた標本（窓を掛けた後）
        let every = n.div_ceil(600);
        let ks: Vec<usize> = (0..n).step_by(every).collect();
        let xs = ks.iter().map(|&k| from + k as f64 * step).collect();
        let mut series = vec![Series { name: if real { "標本".into() } else { "標本の実部".into() }, ys: ks.iter().map(|&k| got.values[k].re * window.weight(k, n)).collect() }];
        if !real {
            series.push(Series { name: "虚部".into(), ys: ks.iter().map(|&k| got.values[k].im * window.weight(k, n)).collect() });
        }
        scene.graphs.push(MiniSeries { title: "調べた標本（窓を掛けた後）".into(), xs, series, log: [false, false], follow: Follow::None });
    }
    Ok(Shaped::Scene(scene))
}

/// 書いた間隔では見えない高い周波数があれば、どこに折り返しているかの文（4 倍細かい標本と比べる）
fn folded(row: &Row, s: &Signal, from: f64, span: f64, step: f64, window: Window, found: &[[f64; 2]]) -> Result<Option<String>, String> {
    let n = ((span / step).round() as usize).saturating_mul(4);
    if n > AUTO_LAST {
        return Ok(None);
    }
    let fine = sample(row, s, from, step / 4.0, n)?;
    if fine.values.len() < n {
        return Ok(None);
    }
    let real = fine.values.iter().all(|v| v.im.abs() <= 1e-12 * v.re.abs().max(1.0));
    let limit = 0.5 / step;
    let unit = 1.0 / span;
    let high: Vec<[f64; 2]> = peaks(&amplitudes(&fine.values, step / 4.0, window, real)?, window).into_iter().filter(|p| p[0].abs() > limit + 0.5 * unit).collect();
    let Some(p) = high.first() else { return Ok(None) };
    let r = 1.0 / step;
    let seen = p[0] - r * (p[0] / r).round();
    let seen = if real { seen.abs() } else { seen };
    // 化けた先に、本当に山があるときだけ
    Ok(found.iter().any(|q| (q[0] - seen).abs() <= 2.0 * unit).then(|| {
        format!("標本が粗いので、周波数 {} の波が {} に折り返して見えています（1 あたり {} 個より多く取ると正しく見える）", short(p[0], 0.02 * unit), short(seen, 0.02 * unit), num_short(2.0 * p[0].abs()))
    }))
}

/// 棒の数がこれより多ければ、画面の幅に合わせて隣どうしをまとめる（高いほうを残す）
const BARS: usize = 3000;

fn draw(row: &Row, scene: &mut Scene, bars: &[[f64; 2]], found: &[[f64; 2]]) {
    let (lo, hi) = (row.view[0], row.view[1]);
    let shown: Vec<[f64; 2]> = bars.iter().copied().filter(|b| b[0] >= lo && b[0] <= hi).collect();
    let group = shown.len().div_ceil(BARS).max(1);
    let line: Vec<P3> = shown
        .chunks(group)
        .filter_map(|c| c.iter().max_by(|a, b| a[1].total_cmp(&b[1])))
        .flat_map(|b| [row.place(&[b[0], 0.0, 0.0]), row.place(&[b[0], b[1], 0.0]), BREAK])
        .collect();
    scene.line(Layer::new(Role::Main, &line).named("周波数ごとの大きさ"));
    let tips: Vec<[f64; 2]> = found.iter().take(6).copied().filter(|p| p[0] >= lo && p[0] <= hi).collect();
    if !tips.is_empty() {
        scene.point(Layer::new(Role::Result, &tips.iter().map(|p| row.place(&[p[0], p[1], 0.0])).collect::<Vec<_>>()).named("山"));
    }
    let unit = if bars.len() > 1 { bars[1][0] - bars[0][0] } else { 1.0 };
    for p in tips {
        scene.labels.push(Label { at: row.place(&[p[0], p[1], 0.0]), text: short(p[0], 0.02 * unit), role: Role::Result });
    }
    if let (Some(first), true) = (found.first(), !shown.is_empty()) {
        if first[0] < lo || first[0] > hi {
            scene.note(format!("最も高い山は、画面の外の x = {} にあります", num_short(first[0])));
        }
    }
    if shown.is_empty() {
        scene.note("この表示範囲には周波数の棒がありません（周波数は x = 0 から右です）");
    }
}

/// 時間ごとの色の図の、横の列の数と、縦のマスの数の上限
const COLUMNS: usize = 240;
const ROWS: usize = 240;

/// 短い区間ごとのスペクトルを、横 $x$・縦 周波数の色の図にする
fn picture(row: &Row, scene: &mut Scene, xs: &[C], from: f64, step: f64, window: Window, real: bool) -> Result<(), String> {
    let n = xs.len();
    let whole = n as f64 * step;
    let span = row.settings.number("span", whole / 16.0);
    if !(span > 0.0) {
        return Err("短い区間の幅は、0 より大きい数にしてください".into());
    }
    let m = ((span / step).round() as usize).clamp(4, n);
    // 縦は、見えている周波数の範囲（標本で見える限り）
    let limit = 0.5 / step;
    let bottom = if real { row.view[2].max(0.0) } else { row.view[2].max(-limit) };
    let top = row.view[3].min(limit);
    if !(bottom < top) {
        scene.note(format!("この表示範囲には周波数がありません（周波数は縦の軸の 0 〜 {} です）", num_short(limit)));
        return Ok(());
    }
    let columns = if row.coarse { COLUMNS / 4 } else { COLUMNS }.min(n);
    // 0 を足して長くし、縦のマスより細かい周波数で計算する
    let fine = ((ROWS as f64 / (top - bottom)) / step).ceil().min(65536.0) as usize;
    let size = m.max(fine).next_power_of_two();
    let weights: Vec<f64> = (0..m).map(|k| window.weight(k, m)).collect();
    let total: f64 = weights.iter().sum();
    let mut raster = Raster::new(RasterKind::Value, [from, from + whole, bottom, top], columns, ROWS, 1);
    // 列は、画面が続けて出す頼みで続きから進める（前の列は、同じ標本・同じ設定なら覚えてある）
    let sum: f64 = xs.iter().map(|v| v.re + 2.0 * v.im).sum();
    let key = timing::digest(&[&"spectrogram", &n, &sum.to_bits(), &xs.first().map(|v| v.re), &from, &step, &m, &size, &columns, &bottom, &top, &window]);
    let (mut data, go) = match timing::resume::<Vec<f32>>(&key) {
        timing::Resumed::Done(d) | timing::Resumed::Paused(d) => (d, false),
        timing::Resumed::Continue(d) => (d.unwrap_or_default(), true),
    };
    if go {
        let job = timing::job();
        while data.len() < columns * ROWS {
            let i = data.len() / ROWS;
            let mid = ((i as f64 + 0.5) / columns as f64 * n as f64) as isize;
            let start = mid - m as isize / 2;
            let mut part = vec![C::new(0.0, 0.0); size];
            for (k, w) in weights.iter().enumerate() {
                let at = start + k as isize;
                if at >= 0 && (at as usize) < n {
                    part[k] = xs[at as usize] * w;
                }
            }
            let big = transform(&part)?;
            for j in 0..ROWS {
                let v = bottom + (top - bottom) * (j as f64 + 0.5) / ROWS as f64;
                let k = (v * step * size as f64).round() as isize;
                let k = k.rem_euclid(size as isize) as usize;
                data.push((big[k].norm() / total * if real && k != 0 { 2.0 } else { 1.0 }) as f32);
            }
            if job.out_of_time() {
                break;
            }
        }
    }
    let ready = data.len() / ROWS;
    timing::save(&key, data.clone(), ready >= columns);
    if ready < columns {
        timing::note_unfinished(&format!("時間ごとの列 {ready} / {columns}"));
    }
    for i in 0..ready {
        for j in 0..ROWS {
            raster.data[j * columns + i] = data[i * ROWS + j];
        }
    }
    scene.cells = Some(Cells { raster, numbers: false, texts: Vec::new(), index: None });
    let width = m as f64 * step;
    scene.note(format!("幅 {} の短い区間ごとのスペクトル。横の細かさは {} ほど、縦の細かさは {} ほど（短くすると時間が、長くすると周波数が細かく見える）", num_short(width), num_short(width), num_short(window.width() / width)));
    Ok(())
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

/// 有効数字 `digits` 桁の数
fn digits(v: f64, digits: i32) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    let a = v.abs();
    let s = if v == 0.0 {
        "0".into()
    } else if !(1e-4..1e7).contains(&a) {
        let e = a.log10().floor();
        let m = format!("{:.*}", (digits - 1).max(0) as usize, v / 10f64.powf(e));
        let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { &m };
        format!("{m}×10^{e}")
    } else {
        let after = (f64::from(digits - 1) - a.log10().floor()).clamp(0.0, 9.0) as usize;
        let t = format!("{v:.after$}");
        if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
    };
    let s = if s == "-0" { "0".into() } else { s };
    s.replace('-', "−")
}

pub(super) fn num(v: f64) -> String {
    digits(v, 5)
}

pub(super) fn num_short(v: f64) -> String {
    digits(v, 3)
}

/// 周波数を、分かる細かさ `unit` までの桁で書く
fn short(v: f64, unit: f64) -> String {
    let after = (-unit.log10().floor()).clamp(0.0, 9.0) as usize;
    let t = format!("{v:.after$}");
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    (if t == "-0" { "0".into() } else { t }).replace('-', "−")
}
