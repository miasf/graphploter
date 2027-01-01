//! 構文木を「命令列」に変換し、たくさんの点でまとめて計算する。
//!
//! 1点ずつ構文木をたどると遅いので、
//!   1. 構文木を命令の列（`Op` の並び）に変換しておき
//!   2. 各命令を CHUNK 個の点に対してまとめて実行する
//!
//! という方式にしている。命令の解釈にかかる手間が点の数で薄まるので速い。
//!
//! 速くするための工夫:
//! - **同じ計算の共有**: 同じ命令（例: 2か所に出てくる `sin(u)`）は1回だけ計算する。
//!   媒介変数表示の成分どうしでも共有する（[`ProgramSet`]）。
//! - **定数の畳み込み**: 引数がすべて定数の命令は、コンパイルのときに計算しておく。
//!   媒介変数の一部を固定した式（[`ProgramSet::bind`]）では、固定した変数だけで決まる部分がまとめて定数になる。
//! - **実数だけの計算**: 値は複素数 (Complex64) で計算するのが基本だが、式の定数がすべて実数で、
//!   使っている関数が初等関数だけなら、まず実数 (f64) だけで計算する。
//!   途中で実数に収まらない所（`sqrt` の中が負など）や、有限でない値が出た CHUNK だけ、複素数で計算し直す。
//!   だから結果は複素数で計算したときと（丸め誤差を除いて）同じになる。

use crate::interval::{Interval, Range};
use mixed::Mixed;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::proxy::{Lookup, Proxy};
use num_complex::Complex64 as C;
use std::f64::consts::{E, PI};
use std::sync::Arc;

mod f32sim;
mod glsl;
mod glsl_complex;
pub(crate) mod early;
mod lanes;
mod mixed;
mod pieces;
pub use glsl::{glsl_bundle, glsl_prelude_all, GlslCode, GlslOptions, MAX_GLSL_OPS};
pub use glsl_complex::{glsl_complex_bundle, GlslComplex};
pub use pieces::Cond;

/// 一度にまとめて計算する点の数
const CHUNK: usize = 256;

thread_local! {
    /// 命令列の実行の作業領域（[`Code::run_inner`]）。呼び出しのたびに確保し直さないよう、使い回す
    static SCRATCH_RE: std::cell::Cell<Vec<f64>> = const { std::cell::Cell::new(Vec::new()) };
    static SCRATCH_CX: std::cell::Cell<Vec<C>> = const { std::cell::Cell::new(Vec::new()) };
    static SCRATCH_IV: std::cell::Cell<Vec<Interval>> = const { std::cell::Cell::new(Vec::new()) };
    static SCRATCH_DEC: std::cell::Cell<Vec<crate::interval::DecInterval>> = const { std::cell::Cell::new(Vec::new()) };
    /// 決めていない名前で失敗したコンパイルの、その式で決めていない名前の全部（新しいものが後ろ。[`unknown_names`]。BF23）
    static UNKNOWN: std::cell::RefCell<Vec<Vec<String>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 式 `expr` の中の、座標（使える変数 `vars`）にもパラメータにも無い名前（出てきた順。展開の段が作る内部の名前 #y1 などは除く）
fn undefined_in(expr: &Expr, vars: &[&str], params: &Params) -> Vec<String> {
    let mut all = Vec::new();
    expr.collect_vars(&mut all);
    all.retain(|n| {
        let plain = n.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        plain && !vars.contains(&n.as_str()) && !params.contains_key(n)
    });
    all
}

/// パラメータを使ってよい欄（範囲の端・点・半径など）の誤り: コンパイルの誤り `err` が決めていない名前の誤りなら
/// 「変数 'a' はここでは使えません（パラメータとして定義してください）」（画面が「a のスライダーを追加」を出す）、
/// ほかの誤り（座標の名前を含む）なら `other`（BF23。前は名前の誤りも `other` の文にしていたので、ボタンが出なかった）
pub fn param_error(err: String, other: impl FnOnce() -> String) -> String {
    match err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')) {
        Some((name, rest)) if rest.starts_with(" はここでは使えません") && crate::equation::coord_index(name).is_none() => format!("変数 '{name}' はここでは使えません（パラメータとして定義してください）"),
        _ => other(),
    }
}

/// 数にならなかった、パラメータを使ってよい式 `expr`（展開した後）の、決めていない名前の誤り（無ければ None）。
/// 名前は覚えておく（[`unknown_names`]。BF23）
/// `vars` は使ってよい変数（決めていない名前に数えない）
pub fn param_error_in(expr: &Expr, vars: &[&str], params: &Params) -> Option<String> {
    let first = undefined_in(expr, vars, params).into_iter().next().filter(|n| crate::equation::coord_index(n).is_none())?;
    note_unknown(&first, expr, vars, params);
    Some(format!("変数 '{first}' はここでは使えません（パラメータとして定義してください）"))
}

/// 数とスライダーだけの所に、数にならない式 `items` があるときの誤り: 決めていない文字があれば、その名前の誤り（画面が「スライダーを追加」を出し、
/// まだ届いていないスライダーなら赤字を出さずに待つ）。無ければ `other`
pub fn only_numbers(items: &[Expr], params: &Params, other: impl FnOnce() -> String) -> String {
    param_error_in(&Expr::list(items.to_vec()), &[], params).unwrap_or_else(other)
}

/// 誤り「変数 'first' はここでは使えません」の、ほかの決めていない名前 `more` を足す（行の全体から集めた名前。
/// [`crate::equation::compile_with`]。BF23）。`first` の新しい記録に足し、無ければ作る
pub fn note_more_unknown(first: &str, more: Vec<String>, params: &Params) {
    let plain = |n: &String| n.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let more: Vec<String> = more.into_iter().filter(|n| n != crate::missing::NAME && plain(n) && !params.contains_key(n)).collect();
    UNKNOWN.with(|u| {
        let mut u = u.borrow_mut();
        let at = u.iter().rposition(|names| names.first().map(String::as_str) == Some(first));
        let names = match at {
            Some(k) => &mut u[k],
            None => {
                if u.len() >= UNKNOWN_KEEP {
                    u.remove(0);
                }
                u.push(vec![first.to_string()]);
                u.last_mut().unwrap()
            }
        };
        for n in more {
            if !names.contains(&n) {
                names.push(n);
            }
        }
    });
}

/// 覚えておく [`UNKNOWN`] の数
const UNKNOWN_KEEP: usize = 16;

/// 誤り「変数 'first' はここでは使えません」の式で、決めていない名前の全部（BF23）。最初は `first`。
/// 画面が「a のスライダーを追加」を名前ごとに出すのに使う。コンパイルは最初の名前で止まるので、止まった式の変数を全部たどって、
/// 座標（使える変数）にもパラメータにも無い名前を、出てきた順に並べる。覚えていなければ `first` だけ
pub fn unknown_names(first: &str) -> Vec<String> {
    UNKNOWN
        .with(|u| u.borrow().iter().rev().find(|names| names.first().map(String::as_str) == Some(first)).cloned())
        .unwrap_or_else(|| vec![first.to_string()])
}

/// 名前 `first` で止まったコンパイルの式 `expr` から、決めていない名前を全部集めて覚える
fn note_unknown(first: &str, expr: &Expr, vars: &[&str], params: &Params) {
    let mut names = vec![first.to_string()];
    for n in undefined_in(expr, vars, params) {
        if !names.contains(&n) && n != crate::missing::NAME {
            names.push(n);
        }
    }
    UNKNOWN.with(|u| {
        let mut u = u.borrow_mut();
        if u.len() >= UNKNOWN_KEEP {
            u.remove(0);
        }
        u.push(names);
    });
}

/// 動かす文字を畳んで 1 つの実数にする命令の中身（[`Op::Sweep`]）
#[derive(Debug)]
enum Fold {
    /// 範囲で動かす文字についての最小
    Min(crate::sweep::SweepMin),
    /// 漸化式の番号ごとの条件の全部・どれか
    Orbit(crate::orbit::Orbit),
}

impl Fold {
    fn eval(&self, cols: &[&[f64]], dst: &mut [f64]) {
        match self {
            Fold::Min(m) => m.eval(cols, dst),
            Fold::Orbit(m) => m.eval(cols, dst),
        }
    }

    fn eval_one(&self, at: &[f64]) -> f64 {
        match self {
            Fold::Min(m) => m.eval_one(at),
            Fold::Orbit(m) => m.eval_one(at),
        }
    }

    fn interval(&self, boxes: &[Interval]) -> Option<Interval> {
        match self {
            Fold::Min(m) => m.interval(boxes),
            Fold::Orbit(m) => m.interval(boxes),
        }
    }

    fn interval_dec(&self, boxes: &[Interval]) -> crate::interval::DecInterval {
        match self {
            Fold::Min(m) => m.interval_dec(boxes),
            Fold::Orbit(m) => m.interval_dec(boxes),
        }
    }
}

/// 命令。引数の `usize` は「何番目の命令の結果を使うか」。
#[derive(Debug, Clone)]
enum Op {
    Const(C),
    Var(usize),
    Neg(usize),
    Bin(BinOp, usize, usize),
    Call1(Func, usize),
    Call2(Func, usize, usize),
    /// 引数が3つ以上の関数
    CallN(Func, Vec<usize>),
    /// 点ごとの極限（文書 2 の X7。[`crate::pointwise`]）。引数は極限が使う座標の値。値は実数（極限が有限でなければ NaN）。
    /// 区間演算・GLSL・段差の枝は扱わない（この命令を含む式は `real` が偽）が、実数だけの計算（`try_real`）には入れる
    Limit(Arc<crate::pointwise::PointwiseLimit>, Vec<usize>),
    /// 範囲で動かす文字についての最小（[`crate::sweep::SweepMin`]）。引数は使う座標の値。値は実数（値の無い点は NaN）。
    /// 区間演算（飾り付きも）は [`crate::sweep::SweepMin::interval`]。GLSL は扱わない
    /// 漸化式の番号を進める条件（[`crate::orbit::Orbit`]）も、同じ形の命令
    Sweep(Arc<Fold>, Vec<usize>),
    /// 式で解けない写像の値（文書 13 の RL9。[`crate::relation::implicit::ImplicitRoot`]）: g(座標, y) = 0 の y。引数は使う座標の値。
    /// 値は実数（根がちょうど 1 つでなければ NaN）。区間演算・GLSL・段差の枝は扱わない（この命令を含む式は `real` が偽）
    Root(Arc<crate::relation::implicit::ImplicitRoot>, Vec<usize>),
}

/// 命令を外から読む形（[`Program::view`]。引数は何番目の命令の結果か）
#[derive(Debug, Clone)]
pub enum OpView {
    Const(C),
    Var(usize),
    Neg(usize),
    Bin(BinOp, usize, usize),
    Call(Func, Vec<usize>),
    /// 点ごとの極限など、式の形で読めない命令
    Other,
}

/// 同じ命令を見つけるためのキー（[`Op`] と同じ形。定数は値のビット）
#[derive(PartialEq, Eq, Hash)]
enum OpKey {
    Const(u64, u64),
    Var(usize),
    Neg(usize),
    Bin(BinOp, usize, usize),
    Call1(Func, usize),
    Call2(Func, usize, usize),
    CallN(Func, Vec<usize>),
    /// 点ごとの極限は、同じ命令の実体（`Arc` の番地）と引数で見分ける
    Limit(usize, Vec<usize>),
    /// 範囲で動かす文字についての最小も、命令の実体と引数で見分ける
    Sweep(usize, Vec<usize>),
    /// 式で解けない写像の値も、命令の実体と引数で見分ける
    Root(usize, Vec<usize>),
}

/// パラメータ（スライダーで値を決める文字）の名前と値
pub type Params = std::collections::BTreeMap<String, C>;

/// 命令の列を組み立てる。定数の畳み込みと、同じ命令の共有をする
#[derive(Default)]
struct Builder {
    ops: Vec<Op>,
    /// 命令 → 番号。同じ命令は1つにまとめる
    seen: crate::adaptive::HashMap<OpKey, usize>,
    /// 特殊関数の代理（[`Builder::append_code`] で元の命令列から引き継いだもの。命令の番号と代理）
    proxies: Vec<(usize, Arc<Proxy>)>,
    /// 実数の式の印（[`Code`] の `strict`。文書 22 の D11）。畳み込む定数にも同じ約束を使う
    strict: bool,
}

impl Builder {
    /// `code` から作る命令列の組み立て（実数の式の印を引き継ぐ）
    fn like(code: &Code) -> Builder {
        Builder { strict: code.strict, ..Builder::default() }
    }

    /// 命令を1つ追加して、その番号を返す。引数がすべて定数なら、その場で計算して定数にする。
    /// 同じ命令がすでにあれば、その番号を返す
    fn push(&mut self, op: Op) -> usize {
        let folded = match &op {
            Op::Neg(a) => self.const_of(*a).map(|a| -a),
            Op::Bin(o, a, b) => match (self.const_of(*a), self.const_of(*b)) {
                (Some(a), Some(b)) => Some(binop(*o, a, b)),
                _ => None,
            },
            Op::Call1(f, a) => self.const_of(*a).map(|a| crate::functions::as_constant(|| f.eval1(a))),
            Op::Call2(f, a, b) => match (self.const_of(*a), self.const_of(*b)) {
                (Some(a), Some(b)) => Some(f.eval2(a, b)),
                _ => None,
            },
            Op::CallN(f, args) => {
                let vals: Option<Vec<C>> = args.iter().map(|&a| self.const_of(a)).collect();
                vals.map(|v| f.call(&v))
            }
            // 座標が全部定数（使わない・固定した）なら、その 1 点の極限
            Op::Limit(l, args) => {
                let vals: Option<Vec<f64>> = args.iter().map(|&a| self.const_of(a).map(|c| if c.im == 0.0 { c.re } else { f64::NAN })).collect();
                vals.map(|v| C::new(l.eval_one(&v), 0.0))
            }
            Op::Sweep(m, args) => {
                let vals: Option<Vec<f64>> = args.iter().map(|&a| self.const_of(a).map(|c| if c.im == 0.0 { c.re } else { f64::NAN })).collect();
                vals.map(|v| C::new(m.eval_one(&v), 0.0))
            }
            Op::Root(m, args) => {
                let vals: Option<Vec<f64>> = args.iter().map(|&a| self.const_of(a).map(|c| if c.im == 0.0 { c.re } else { f64::NAN })).collect();
                vals.map(|v| C::new(m.eval_one(&v), 0.0))
            }
            _ => None,
        };
        // 実数の式（D11）: 実数の定数から実数でない値を作る命令（√−1 など）は、定数でも値なし
        let folded = folded.map(|c| if self.strict && leaves_reals(&op, |k| self.const_of(k).unwrap_or(C::new(f64::NAN, f64::NAN)), c) { NOT_REAL } else { c });
        let op = match folded {
            Some(c) => Op::Const(c),
            None => op,
        };
        // 定数は、ビットまで同じ値だけを同じとみなす（0.0 と −0.0、NaN どうしを取り違えない）
        let key = match &op {
            Op::Const(c) => OpKey::Const(c.re.to_bits(), c.im.to_bits()),
            Op::Var(k) => OpKey::Var(*k),
            Op::Neg(a) => OpKey::Neg(*a),
            Op::Bin(o, a, b) => OpKey::Bin(*o, *a, *b),
            Op::Call1(f, a) => OpKey::Call1(*f, *a),
            Op::Call2(f, a, b) => OpKey::Call2(*f, *a, *b),
            Op::CallN(f, args) => OpKey::CallN(*f, args.clone()),
            Op::Limit(l, args) => OpKey::Limit(Arc::as_ptr(l) as usize, args.clone()),
            Op::Sweep(m, args) => OpKey::Sweep(Arc::as_ptr(m) as usize, args.clone()),
            Op::Root(m, args) => OpKey::Root(Arc::as_ptr(m) as usize, args.clone()),
        };
        if let Some(&k) = self.seen.get(&key) {
            return k;
        }
        self.ops.push(op);
        self.seen.insert(key, self.ops.len() - 1);
        self.ops.len() - 1
    }

    fn const_of(&self, i: usize) -> Option<C> {
        match self.ops[i] {
            Op::Const(c) => Some(c),
            _ => None,
        }
    }

    /// 別の命令列 `ops` を足す。`var` は変数の命令の置き換え（固定する変数なら定数を返す）。
    /// 戻り値は、`ops` の各命令が、足した後の何番目になったか
    fn append(&mut self, ops: &[Op], var: &dyn Fn(usize) -> Op) -> Vec<usize> {
        let mut at: Vec<usize> = Vec::with_capacity(ops.len());
        for op in ops {
            let new = match op {
                Op::Const(c) => Op::Const(*c),
                Op::Var(k) => var(*k),
                Op::Neg(a) => Op::Neg(at[*a]),
                Op::Bin(o, a, b) => Op::Bin(*o, at[*a], at[*b]),
                Op::Call1(f, a) => Op::Call1(*f, at[*a]),
                Op::Call2(f, a, b) => Op::Call2(*f, at[*a], at[*b]),
                Op::CallN(f, args) => Op::CallN(*f, args.iter().map(|&a| at[a]).collect()),
                Op::Limit(l, args) => Op::Limit(l.clone(), args.iter().map(|&a| at[a]).collect()),
                Op::Sweep(m, args) => Op::Sweep(m.clone(), args.iter().map(|&a| at[a]).collect()),
                Op::Root(m, args) => Op::Root(m.clone(), args.iter().map(|&a| at[a]).collect()),
            };
            at.push(self.push(new));
        }
        at
    }

    /// [`Builder::append`] と同じで、特殊関数の代理（[`Code`] の `proxies`）も引き継ぐ。
    /// 引数が定数になって畳み込まれた命令の代理は捨てる（代理は値の範囲の外では元の関数で計算するので、変数を固定しても正しい）
    fn append_code(&mut self, code: &Code, var: &dyn Fn(usize) -> Op) -> Vec<usize> {
        let at = self.append(&code.ops, var);
        for (i, p) in code.proxies.iter().enumerate() {
            if let Some(p) = p {
                self.proxies.push((at[i], p.proxy.clone()));
            }
        }
        at
    }
}

/// 代理にした命令の、代理と、変数に依る引数（ただ 1 つ）の命令の番号
#[derive(Debug, Clone)]
struct ProxyAt {
    proxy: Arc<Proxy>,
    arg: usize,
}

/// 命令 i が代理にできる特殊関数の呼び出しなら、変数に依る引数（ただ 1 つ。残りは定数）の命令の番号
fn varying_arg(ops: &[Op], i: usize) -> Option<usize> {
    let pick = |args: &[usize]| {
        let mut v = args.iter().copied().filter(|&k| !matches!(ops[k], Op::Const(_)));
        let a = v.next()?;
        v.next().is_none().then_some(a)
    };
    match &ops[i] {
        Op::Call1(f, a) if crate::proxy::proxyable(*f) => pick(&[*a]),
        Op::Call2(f, a, b) if crate::proxy::proxyable(*f) => pick(&[*a, *b]),
        Op::CallN(f, args) if crate::proxy::proxyable(*f) => pick(args),
        _ => None,
    }
}

/// 関数の呼び出しの命令を、元の関数で 1 点だけ計算する（`get(k)` は k 番目の命令の値）
fn exact_call(op: &Op, get: impl Fn(usize) -> C) -> C {
    match op {
        Op::Call1(f, a) => f.eval1(get(*a)),
        Op::Call2(f, a, b) => f.eval2(get(*a), get(*b)),
        Op::CallN(f, args) => {
            let vals: Vec<C> = args.iter().map(|&k| get(k)).collect();
            f.call(&vals)
        }
        _ => unreachable!("関数の呼び出しでない命令"),
    }
}

// ---- 実数の式の約束（文書 22 の RC11・D11。issue #135 の決め）----
//
// i を書かず、複素数のパラメータも Re・Im・conj・arg も使わない式（実数の式）では、実数の引数から実数でない値を作る初等関数の
// 命令（√ と偶数・整数でない根・ln・log・負の底の整数でない累乗・|x| > 1 の arcsin・arccos・x < 1 の arcosh・|x| > 1 の artanh）の
// 結果を NaN（その点は定義されない）にする。前は値を複素数で計算して最後の値の虚部だけを見ていたので、√−1 · √−1 = −1・
// (√x)² = x（x < 0 でも）・ln x − ln x = 0 を実数の値として描いていた（GPU（GLSL）の実数の道は前から定義されない点にしていた）。
// 特殊関数は命令の結果を変えない（|Y_l^m|・|H_ν^{(1)}| のように、もともと複素数の値の関数があり、中で複素数を使う計算もそのまま）。
// 実数だけの計算（[`Code::chunk_real`]）は定義域の外で複素数の計算に回すので、約束は複素数の計算（[`Code::chunk_complex`]）と
// 定数の畳み込み（[`Builder::push`]）にだけ入れる（実数で計算できる点の値はビットまで前と同じ）

thread_local! {
    /// 実数の式の約束を使うか（[`with_real_strict`]。既定は使う）
    static REAL_STRICT: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// 複素数のスライダーにしたパラメータの名前（[`set_complex_params`]。今の値の虚部が 0 でも、それを使う式は実数の式でない）
    static COMPLEX_PARAMS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 実数の式の約束で、値なしにした命令の値
const NOT_REAL: C = C::new(f64::NAN, f64::NAN);

/// 実数の式の約束（D11）を `on` にして `f` を動かし、元に戻す。切った値は前と同じ（途中の値が複素数でも、最後の値の虚部だけを見る）。
/// 定数の行の値が「途中の値が実数でないので値なし」か「もともと定義されない（0/0）」かを見分けるのと、テストで比べるのに使う
pub fn with_real_strict<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let _back = real_strict_scope(on);
    f()
}

/// [`with_real_strict`] の、値を落とした所で元に戻す形（[`crate::plot`] が複素数の色分けの行の間だけ約束を切るのに使う）
pub struct RealStrictScope(bool);

impl Drop for RealStrictScope {
    fn drop(&mut self) {
        REAL_STRICT.with(|s| s.set(self.0));
    }
}

/// 実数の式の約束を `on` にし、戻り値を落とした所で元に戻す
pub fn real_strict_scope(on: bool) -> RealStrictScope {
    RealStrictScope(REAL_STRICT.with(|s| s.replace(on)))
}

/// 複素数のスライダーにしたパラメータの名前を覚える（[`crate::plot`] の間だけ。終わりに空を渡す）
pub fn set_complex_params(names: &[String]) {
    COMPLEX_PARAMS.with(|c| *c.borrow_mut() = names.to_vec());
}

/// 複素数のスライダーにしたパラメータか
pub(crate) fn is_complex_param(name: &str) -> bool {
    COMPLEX_PARAMS.with(|c| c.borrow().iter().any(|n| n == name))
}

/// 式 `expr` が実数の式（D11）か: i を書かず、Re・Im・conj・arg を使わず（複素数として考えている式）、
/// 使うパラメータの値がどれも実数で、複素数のスライダーでもない。約束を切っている間（[`with_real_strict`]）は偽
pub fn real_expression(expr: &Expr, params: &Params) -> bool {
    if !REAL_STRICT.with(|s| s.get()) || crate::parser::uses_i(expr) || uses_complex_fn(expr) {
        return false;
    }
    let mut names = Vec::new();
    expr.collect_vars(&mut names);
    COMPLEX_PARAMS.with(|cp| {
        let cp = cp.borrow();
        names.iter().all(|n| params.get(n).is_none_or(|c| c.im == 0.0 && !cp.contains(n)))
    })
}

/// 式が Re・Im・conj・arg を使うか（値を複素数として考えている式。[`real_expression`]）
fn uses_complex_fn(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Re | Func::Im | Func::Conj | Func::Arg, _) => true,
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => false,
        Expr::Neg(a) => uses_complex_fn(a),
        Expr::Bin(_, a, b) => uses_complex_fn(a) || uses_complex_fn(b),
        Expr::Call(_, v) | Expr::Tuple(v) | Expr::List(v, ..) | Expr::Apply { args: v, .. } | Expr::Op { args: v, .. } | Expr::Matrix { items: v, .. } => v.iter().any(uses_complex_fn),
        Expr::Index { index, .. } => uses_complex_fn(index),
        Expr::Binder { args, body, .. } => args.iter().any(uses_complex_fn) || uses_complex_fn(body),
    }
}

/// 実数の引数から実数でない値を作りうる初等関数の命令か（D11 の約束で見る命令）
fn domain_op(op: &Op) -> bool {
    matches!(
        op,
        Op::Bin(BinOp::Pow, ..) | Op::Call1(Func::Sqrt | Func::Ln | Func::Log10 | Func::Asin | Func::Acos | Func::Acosh | Func::Atanh, _) | Op::Call2(Func::Surd, ..)
    )
}

/// 値が実数とみなせるか（[`as_real`] と同じ幅）
#[inline]
fn real_ish(z: C) -> bool {
    z.im.abs() <= 1e-9 * z.re.abs().max(1.0)
}

/// 命令 `op`（`arg(k)` は k 番目の命令の値）が、実数の引数から実数でない値 `r` を作ったか（D11 で値なしにする所）。
/// 虚部が有限でない値（実数の累乗のあふれ (10²⁰⁰)³ = ∞ + NaN i。値の行は ∞ と読む）・NaN は今のまま
#[inline]
fn leaves_reals(op: &Op, arg: impl Fn(usize) -> C, r: C) -> bool {
    domain_op(op)
        && r.im.is_finite()
        && !real_ish(r)
        && match op {
            Op::Bin(_, a, b) | Op::Call2(_, a, b) => real_ish(arg(*a)) && real_ish(arg(*b)),
            Op::Call1(_, a) => real_ish(arg(*a)),
            _ => false,
        }
}

/// 実数だけの計算で扱える命令か（代理を除く）
fn op_real(op: &Op) -> bool {
    match op {
        Op::Const(c) => c.im == 0.0,
        Op::Var(_) | Op::Neg(_) | Op::Bin(..) => true,
        Op::Call1(f, _) => real_fn1(*f),
        Op::Call2(f, _, _) => real_fn2(*f),
        Op::CallN(f, _) => *f == Func::Piece,
        Op::Limit(..) | Op::Root(..) => false,
        Op::Sweep(..) => true,
    }
}

/// 実数だけの計算（[`Code::chunk_real`]）で試せる命令か（[`op_real`] に、点ごとの極限と番号で引く乱数を足したもの。値は実数か NaN）
fn op_try_real(op: &Op) -> bool {
    op_real(op) || matches!(op, Op::Limit(..) | Op::Root(..) | Op::CallN(Func::RandAt | Func::MatVal, _))
}

/// 実数だけの計算（[`Code::chunk_real`]）で扱える1引数の関数か
fn real_fn1(f: Func) -> bool {
    use Func::*;
    matches!(
        f,
        Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp
            | Ln | Log10 | Sqrt | Abs | Sinc | Floor | Ceil | Round | Sign | Re | Im | Conj
    )
}

/// 実数だけの計算で、引数が有限なら値も必ず有限の 1 引数の関数か（使える範囲の外は、その前に複素数の計算へ回す）
fn keeps_finite(f: Func) -> bool {
    use Func::*;
    matches!(f, Sin | Cos | Asin | Acos | Atan | Tanh | Sqrt | Abs | Sinc | Floor | Ceil | Round | Sign | Re | Im | Conj)
}

/// 実数だけの計算で扱える2引数の関数か
fn real_fn2(f: Func) -> bool {
    matches!(f, Func::Min | Func::Max | Func::Mod | Func::Guard | Func::Surd)
}

/// n 乗根の、実数だけの計算での値（実数の根。n が奇数の整数でなく、主値が実数にならない所は NaN にして複素数で計算し直す）
fn surd_real_path(x: f64, n: f64) -> f64 {
    if let Some(v) = crate::functions::real_surd(x, n) {
        return v;
    }
    let v = crate::functions::surd(C::new(x, 0.0), C::new(n, 0.0));
    if v.im == 0.0 { v.re } else { f64::NAN }
}

/// 命令 `op` が、値の無い所（NaN）を外にする包み min(+∞, g)・max(−∞, g)（[`crate::diff::nan_outside`]）なら、g の命令の番号。
/// 区間演算・GLSL の区間では、g が箱の全部で定義されていれば（飾りが Def 以上）g の区間そのまま（値の無い点が無いので、
/// 包みは何もしない）、そうでなければ何も言えない（全部の実数・飾り Trv）。前は定数 ±∞ を「分からない」にしていたので、
/// 包んだ式（「または」の領域）の区間がどこでも全部の実数になり、2D の GPU の塗りが画素ごとに外と言えなかった（#368）。
/// 引数の順が逆の min(g, +∞)（値は +∞ < g ? +∞ : g なので、NaN は NaN のまま）も、値は定義される所で g なので、同じ決まりで正しい
fn nan_wrapped(ops: &[Op], op: &Op) -> Option<usize> {
    let inf = |k: usize, sign: f64| matches!(ops[k], Op::Const(c) if c.im == 0.0 && c.re == sign * f64::INFINITY);
    match *op {
        Op::Call2(Func::Min, a, b) if inf(a, 1.0) && !inf(b, 1.0) => Some(b),
        Op::Call2(Func::Min, a, b) if inf(b, 1.0) && !inf(a, 1.0) => Some(a),
        Op::Call2(Func::Max, a, b) if inf(a, -1.0) && !inf(b, -1.0) => Some(b),
        Op::Call2(Func::Max, a, b) if inf(b, -1.0) && !inf(a, -1.0) => Some(a),
        _ => None,
    }
}

/// 命令 `op` の引数（何番目の命令の結果か）のどれかが `f` を満たすか（区間演算の速い道のため、列を作らない）
fn any_arg(op: &Op, f: impl Fn(usize) -> bool) -> bool {
    match op {
        Op::Const(_) | Op::Var(_) => false,
        Op::Neg(a) | Op::Call1(_, a) => f(*a),
        Op::Bin(_, a, b) | Op::Call2(_, a, b) => f(*a) || f(*b),
        Op::CallN(_, v) | Op::Limit(_, v) | Op::Sweep(_, v) | Op::Root(_, v) => v.iter().any(|&k| f(k)),
    }
}

/// 命令 `b` が、1 以上の奇数の整数の定数なら、その値（n 乗根を単調な関数として扱える所。区間演算・GLSL）
fn odd_root_index(ops: &[Op], b: usize) -> Option<f64> {
    match ops[b] {
        Op::Const(c) if c.im == 0.0 && c.re >= 1.0 && crate::functions::real_surd(1.0, c.re).is_some() => Some(c.re),
        _ => None,
    }
}

/// 計算の結果の受け取り先。CHUNK ごとに、結果ごとの値の列を受け取る
trait Sink {
    /// 虚部も受け取るか（実数の式でなければ、値の虚部の零の符号まで渡す）
    const KEEPS_IM: bool = false;
    /// `out` 番目の結果の、`start` 番目の点からの値（実数だけで計算できたとき）
    fn real(&mut self, out: usize, start: usize, vals: &[f64]);
    /// 同じく、複素数で計算したとき
    fn complex(&mut self, out: usize, start: usize, vals: &[C]);
}

/// 命令の列と、結果にする命令の番号（いくつあってもよい）
#[derive(Debug, Clone)]
struct Code {
    ops: Vec<Op>,
    outs: Vec<usize>,
    /// 定数がすべて実数で、関数が初等関数だけか（区間演算・段差の枝・GLSL など、式の形を調べる所はこれを見る。代理があっても変わらない）
    real: bool,
    /// まず実数だけで計算してみるか（`real` か、特殊関数が全部、実数の値の区間を持つ代理になっている）
    try_real: bool,
    /// 命令ごとの特殊関数の代理（`docs/plan-performance.md` の Q1。代理が無ければ空。あれば命令と同じ長さ）。
    /// 命令そのもの（`ops`）は元のままなので、式の形を調べる所（区間演算・GLSL・因数分け・段差の枝）は代理に気づかない。
    /// 代理を使うのは点の値の計算（[`Code::chunk_real`]・[`Code::chunk_complex`]）だけ
    proxies: Vec<Option<ProxyAt>>,
    /// 実数の式の印（文書 22 の D11。[`real_expression`]）: 複素数の計算で、実数の引数から実数でない値を作った初等関数の命令の値を NaN にする
    strict: bool,
    /// 実数の計算と複素数の計算のビットが同じ命令だけの式か（値の無い点の混ざった CHUNK を点ごとに分けてよい。[`mixed`]）
    same_bits: bool,
    /// `same_bits` の式で、命令ごとに、値が無ければ式の値も無いか（[`mixed::fatal`]）
    fatal: Vec<bool>,
    /// 1 点の計算の重さの見積もり（[`crate::effort`] の単位の 96 倍）
    cost: u64,
}

/// 命令 1 つの重さ（四則が 1）
fn cost(op: &Op) -> u64 {
    match op {
        Op::Const(_) | Op::Var(_) => 0,
        Op::Neg(_) => 1,
        Op::Bin(BinOp::Pow, ..) | Op::Call1(..) => 8,
        Op::Bin(..) => 1,
        Op::Call2(..) => 16,
        // 番号で引く乱数は、番号ごとに乱数を作る
        Op::CallN(Func::RandAt, _) => 2048,
        Op::CallN(..) => 64,
        Op::Limit(..) | Op::Sweep(..) | Op::Root(..) => 256,
    }
}

impl Code {
    /// 結果に使われない命令（畳み込まれた定数の引数など）を捨てて、命令列を仕上げる
    fn new(b: Builder, outs: Vec<usize>) -> Code {
        let proxied = b.proxies;
        let strict = b.strict;
        let ops = b.ops;
        let mut used = vec![false; ops.len()];
        for &o in &outs {
            used[o] = true;
        }
        for i in (0..ops.len()).rev() {
            if !used[i] {
                continue;
            }
            match &ops[i] {
                Op::Const(_) | Op::Var(_) => {}
                Op::Neg(a) | Op::Call1(_, a) => used[*a] = true,
                Op::Bin(_, a, b) | Op::Call2(_, a, b) => {
                    used[*a] = true;
                    used[*b] = true;
                }
                Op::CallN(_, args) | Op::Limit(_, args) | Op::Sweep(_, args) | Op::Root(_, args) => args.iter().for_each(|&a| used[a] = true),
            }
        }
        let mut at = vec![usize::MAX; ops.len()];
        let mut kept = Vec::with_capacity(ops.len());
        for (i, op) in ops.into_iter().enumerate() {
            if !used[i] {
                continue;
            }
            at[i] = kept.len();
            kept.push(match op {
                Op::Neg(a) => Op::Neg(at[a]),
                Op::Bin(o, a, b) => Op::Bin(o, at[a], at[b]),
                Op::Call1(f, a) => Op::Call1(f, at[a]),
                Op::Call2(f, a, b) => Op::Call2(f, at[a], at[b]),
                Op::CallN(f, args) => Op::CallN(f, args.iter().map(|&a| at[a]).collect()),
                Op::Limit(l, args) => Op::Limit(l, args.iter().map(|&a| at[a]).collect()),
                Op::Sweep(m, args) => Op::Sweep(m, args.iter().map(|&a| at[a]).collect()),
                Op::Root(m, args) => Op::Root(m, args.iter().map(|&a| at[a]).collect()),
                leaf => leaf,
            });
        }
        let real = kept.iter().all(op_real);
        let try_real = kept.iter().all(op_try_real);
        let cost = 1 + kept.iter().map(cost).sum::<u64>();
        let mut code = Code { cost, ops: kept, outs: outs.into_iter().map(|o| at[o]).collect(), real, try_real, proxies: Vec::new(), strict, same_bits: false, fatal: Vec::new() };
        code.set_proxies(proxied.into_iter().filter(|&(i, _)| at[i] != usize::MAX).map(|(i, p)| (at[i], p)));
        code
    }

    /// 命令に代理を付けて、`try_real` を決め直す。代理にできない命令（定数に畳み込まれた・変数に依る引数が 1 つでない）の代理は捨てる。
    /// 同じ命令に 2 つ来たら最初のもの
    fn set_proxies(&mut self, list: impl Iterator<Item = (usize, Arc<Proxy>)>) {
        for (i, proxy) in list {
            let Some(arg) = varying_arg(&self.ops, i) else { continue };
            if self.proxies.is_empty() {
                self.proxies = vec![None; self.ops.len()];
            }
            if self.proxies[i].is_none() {
                self.proxies[i] = Some(ProxyAt { proxy, arg });
            }
        }
        self.try_real = self.real
            || self.ops.iter().enumerate().all(|(i, op)| {
                op_try_real(op) || self.proxies.get(i).and_then(Option::as_ref).is_some_and(|p| p.proxy.has_real())
            });
        self.same_bits = self.real && self.proxies.is_empty() && self.ops.iter().all(|op| mixed::same_bits(&self.ops, op));
        self.fatal = if self.same_bits { mixed::fatal(&self.ops, &self.outs) } else { Vec::new() };
    }

    /// 命令 i の代理
    #[inline]
    fn proxy_at(&self, i: usize) -> Option<&ProxyAt> {
        self.proxies.get(i).and_then(Option::as_ref)
    }

    /// `n` 個の点でまとめて計算して、結果を `sink` に渡す。`inputs[k]` は k 番目の変数の値の列
    /// （式に出てこない変数の列は空でもよい）
    /// `run_inner` を呼び、かかった時間と点の数を記録する（[`crate::timing`]）
    fn run<S: Sink>(&self, inputs: &[&[f64]], n: usize, sink: &mut S) {
        crate::effort::charge_points(n as u64 * self.cost / 96 + 1);
        let t = crate::timing::now_ms();
        self.run_inner(inputs, n, sink);
        crate::timing::record_eval(crate::timing::now_ms() - t, n);
    }

    fn run_inner<S: Sink>(&self, inputs: &[&[f64]], n: usize, sink: &mut S) {
        let m = self.ops.len();
        // 命令ごとの作業領域の幅。点が CHUNK より少ない呼び出し（二分法・細分で数点ずつ計算する所。とても多い）では、
        // 点の数だけにする（CHUNK 個分の領域を確保して定数で埋めるだけで、計算より時間がかかっていた）
        let w = CHUNK.min(n.max(1));
        // 作業領域は呼び出しをまたいで使い回す（入れ子の呼び出しでは、空の領域を新しく確保する）
        let mut re: Vec<f64> = SCRATCH_RE.with(|c| c.take());
        let mut cx: Vec<C> = SCRATCH_CX.with(|c| c.take());
        let mut cx_ready = false;
        let mut mixed = Mixed::new(self.same_bits && (self.strict || !S::KEEPS_IM), n);
        if self.try_real {
            // 定数のほかの命令は、読む前に必ず書くので、前の呼び出しの値が残っていてよい（0 で埋め直さない）
            if re.len() < m * w {
                re.resize(m * w, 0.0);
            }
            for (i, op) in self.ops.iter().enumerate() {
                if let Op::Const(c) = op {
                    re[i * w..(i + 1) * w].fill(c.re);
                }
            }
        }
        let mut start = 0;
        while start < n {
            let len = w.min(n - start);
            let real = self.try_real && self.chunk_real(inputs, start, len, w, &mut re, &mut mixed);
            if real && !mixed.found {
                for (j, &o) in self.outs.iter().enumerate() {
                    sink.real(j, start, &re[o * w..o * w + len]);
                }
            } else {
                if !cx_ready {
                    cx_ready = true;
                    if cx.len() < m * w {
                        cx.resize(m * w, C::new(0.0, 0.0));
                    }
                    for (i, op) in self.ops.iter().enumerate() {
                        if let Op::Const(c) = op {
                            cx[i * w..(i + 1) * w].fill(*c);
                        }
                    }
                }
                if real {
                    self.send_mixed(inputs, start, w, &mut re, &mut cx, &mixed, sink);
                } else {
                    self.chunk_complex(inputs, start, len, w, &mut cx);
                    for (j, &o) in self.outs.iter().enumerate() {
                        sink.complex(j, start, &cx[o * w..o * w + len]);
                    }
                }
            }
            start += len;
        }
        SCRATCH_RE.with(|c| c.set(re));
        SCRATCH_CX.with(|c| c.set(cx));
    }

    /// 1つの CHUNK を複素数で計算する
    /// `w` は命令ごとの作業領域の幅（[`Code::run_inner`]）
    fn chunk_complex(&self, inputs: &[&[f64]], start: usize, len: usize, w: usize, regs: &mut [C]) {
        for (i, op) in self.ops.iter().enumerate() {
            // 自分より前の命令の結果だけを読むので、split_at_mut で安全に分けられる
            let (done, rest) = regs.split_at_mut(i * w);
            let dst = &mut rest[..len];
            let arg = |a: usize| &done[a * w..a * w + len];
            // 特殊関数の代理（Q1）: 引数が実数で、代理の範囲の中なら代理の値。そうでなければ元の関数（ほかの引数は定数）。
            // 引数が直前の点とビットまで同じなら、直前の値を使う（下の Call1 と同じ）
            if let Some(px) = self.proxy_at(i) {
                let mut prev: Option<((u64, u64), C)> = None;
                for (j, (d, z)) in dst.iter_mut().zip(arg(px.arg)).enumerate() {
                    let bits = (z.re.to_bits(), z.im.to_bits());
                    *d = match prev {
                        Some((b, v)) if b == bits => v,
                        _ => {
                            let v = match (z.im == 0.0).then(|| px.proxy.lookup(z.re)) {
                                Some(Lookup::Real(v)) => C::new(v, 0.0),
                                Some(Lookup::Complex(v)) => v,
                                _ => exact_call(op, |k| done[k * w + j]),
                            };
                            prev = Some((bits, v));
                            v
                        }
                    };
                }
                continue;
            }
            match op {
                Op::Const(_) => {}
                Op::Var(k) => {
                    for (d, x) in dst.iter_mut().zip(&inputs[*k][start..start + len]) {
                        *d = C::new(*x, 0.0);
                    }
                }
                Op::Neg(a) => {
                    for (d, a) in dst.iter_mut().zip(arg(*a)) {
                        *d = -a;
                    }
                }
                Op::Bin(o, a, b) => {
                    let fixed = if let Op::Const(c) = self.ops[*b] { Some(c) } else { None };
                    lanes::bin_complex(*o, arg(*a), arg(*b), fixed, dst);
                }
                Op::Call1(f, a) if lanes::call_complex(*f, arg(*a), dst) => {}
                // 引数が直前の点とビットまで同じなら、直前の値を使う（[`Code::chunk_real`] の map1_memo と同じ）。
                // 複素数の関数・特殊関数はどれも重いので、全部この形にする
                Op::Call1(f, a) => {
                    let mut prev = ((u64::MAX, u64::MAX), C::new(f64::NAN, f64::NAN));
                    for (d, a) in dst.iter_mut().zip(arg(*a)) {
                        let bits = (a.re.to_bits(), a.im.to_bits());
                        if bits != prev.0 {
                            prev = (bits, f.eval1(*a));
                        }
                        *d = prev.1;
                    }
                }
                Op::Call2(f, a, b) => {
                    let (a, b) = (arg(*a), arg(*b));
                    let mut prev = ([u64::MAX; 4], C::new(f64::NAN, f64::NAN));
                    for j in 0..len {
                        let bits = [a[j].re.to_bits(), a[j].im.to_bits(), b[j].re.to_bits(), b[j].im.to_bits()];
                        if bits != prev.0 {
                            prev = (bits, f.eval2(a[j], b[j]));
                        }
                        dst[j] = prev.1;
                    }
                }
                Op::CallN(f, args) => {
                    let mut vals = vec![C::new(0.0, 0.0); args.len()];
                    for (j, d) in dst.iter_mut().enumerate() {
                        for (v, &a) in vals.iter_mut().zip(args) {
                            *v = done[a * w + j];
                        }
                        *d = f.call(&vals);
                    }
                }
                // 点ごとの極限: 座標が実数でない点は NaN（同じ塊を実数で計算した後なら、覚えた結果を読むだけ）
                Op::Limit(l, args) => {
                    let cols: Vec<Vec<f64>> = args
                        .iter()
                        .map(|&a| arg(a).iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect())
                        .collect();
                    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                    let mut vals = vec![0.0; len];
                    l.eval(&refs, &mut vals);
                    for (d, v) in dst.iter_mut().zip(vals) {
                        *d = C::new(v, 0.0);
                    }
                }
                // 範囲で動かす文字についての最小: 座標が実数でない点は NaN
                Op::Sweep(m, args) => {
                    let cols: Vec<Vec<f64>> = args
                        .iter()
                        .map(|&a| arg(a).iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect())
                        .collect();
                    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                    let mut vals = vec![0.0; len];
                    m.eval(&refs, &mut vals);
                    for (d, v) in dst.iter_mut().zip(vals) {
                        *d = C::new(v, 0.0);
                    }
                }
                // 式で解けない写像の値: 座標が実数でない点は NaN（同じ塊を実数で計算した後なら、覚えた結果を読むだけ）
                Op::Root(m, args) => root_complex(m, args, done, w, len, dst),
            }
            // 実数の式（D11）: 実数の引数から実数でない値を作った初等関数の命令は、その点で値なし
            // （めったに無いので、実数とみなせない値があるかを先にまとめて見る）
            if self.strict && domain_op(op) && lanes::any_unreal(dst) {
                for (j, d) in dst.iter_mut().enumerate() {
                    if leaves_reals(op, |k| done[k * w + j], *d) {
                        *d = NOT_REAL;
                    }
                }
            }
        }
    }

    /// 1つの CHUNK を実数だけで計算する。実数に収まらない所（`sqrt` の中が負など）や、
    /// 有限でない値が出たら false を返す（呼び出し側が複素数で計算し直す）
    /// 区間演算（[`Program::eval_interval`]）。命令は [`Code::chunk_real`] と同じものを扱う。分からなければ None
    #[inline]
    fn interval(&self, boxes: &[Interval]) -> Option<Interval> {
        // 命令ごとの区間の置き場は使い回す（陽関数の細い山探しなどで、1 回の描画に何万回も呼ばれる）
        crate::effort::charge(self.ops.len() as u64 / 4 + 1);
        let mut regs: Vec<Interval> = SCRATCH_IV.with(|c| c.take());
        regs.clear();
        let r = self.interval_with(boxes, &mut regs);
        SCRATCH_IV.with(|c| c.set(regs));
        r
    }

    fn interval_with(&self, boxes: &[Interval], regs: &mut Vec<Interval>) -> Option<Interval> {
        use crate::interval as iv;
        let finite = |i: Interval| i.lo.is_finite() && i.hi.is_finite();
        // ±∞ の定数を置いたか（値の無い所を外にする包みの引数。ほかの命令の引数になったら分からない）
        let mut saw_inf = false;
        for op in &self.ops {
            // 包み min(+∞, g)・max(−∞, g): ここまで来た g は箱の全部で定義されている（分からなければもう None）ので、g の区間そのまま
            if let Some(g) = nan_wrapped(&self.ops, op) {
                let v = regs[g];
                regs.push(v);
                continue;
            }
            if saw_inf && any_arg(op, |k| !finite(regs[k])) {
                return None;
            }
            let r = |k: usize| regs[k];
            let v = match op {
                Op::Const(c) => {
                    if c.im != 0.0 || c.re.is_nan() {
                        return None;
                    }
                    saw_inf |= c.re.is_infinite();
                    Interval::point(c.re)
                }
                Op::Var(k) => boxes[*k],
                Op::Neg(a) => iv::neg(r(*a))?,
                Op::Bin(BinOp::Add, a, b) => iv::add(r(*a), r(*b))?,
                Op::Bin(BinOp::Sub, a, b) => iv::sub(r(*a), r(*b))?,
                Op::Bin(BinOp::Mul, a, b) => iv::mul(r(*a), r(*b))?,
                Op::Bin(BinOp::Div, a, b) => iv::div(r(*a), r(*b))?,
                Op::Bin(BinOp::Pow, a, b) => iv::pow(r(*a), r(*b))?,
                Op::Call1(f, a) => {
                    let x = r(*a);
                    match f {
                        Func::Sin => iv::sin(x)?,
                        Func::Cos => iv::cos(x)?,
                        Func::Tan => iv::tan(x)?,
                        Func::Sec => iv::sec(x)?,
                        Func::Csc => iv::csc(x)?,
                        Func::Cot => iv::cot(x)?,
                        Func::Asin => iv::asin(x)?,
                        Func::Acos => iv::acos(x)?,
                        Func::Atan => iv::atan(x)?,
                        Func::Sinh => iv::sinh(x)?,
                        Func::Cosh => iv::cosh(x)?,
                        Func::Tanh => iv::tanh(x)?,
                        Func::Asinh => iv::asinh(x)?,
                        Func::Acosh => iv::acosh(x)?,
                        Func::Atanh => iv::atanh(x)?,
                        Func::Exp => iv::exp(x)?,
                        Func::Ln => iv::ln(x)?,
                        Func::Log10 => iv::log10(x)?,
                        Func::Sqrt => iv::sqrt(x)?,
                        Func::Abs => iv::abs(x)?,
                        Func::Sinc => iv::sinc(x)?,
                        Func::Floor => iv::floor(x)?,
                        Func::Ceil => iv::ceil(x)?,
                        Func::Round => iv::round(x)?,
                        Func::Sign => iv::sign(x)?,
                        Func::Re | Func::Conj => x,
                        Func::Im => Interval::point(0.0),
                        _ => return None,
                    }
                }
                Op::Call2(f, a, b) => match f {
                    Func::Min => iv::min(r(*a), r(*b))?,
                    Func::Max => iv::max(r(*a), r(*b))?,
                    // 描かない点（NaN）は、値の範囲の外として扱う（値の範囲は v のもの）
                    Func::Guard => r(*a),
                    // 奇数乗根（定数の 1 以上の奇数）は単調に増える。ほかの指数は分からない
                    Func::Surd => iv::surd(r(*a), odd_root_index(&self.ops, *b)?)?,
                    // mod は値が飛ぶ所が多いので、最初は扱わない
                    _ => return None,
                },
                Op::Sweep(m, args) => m.interval(&args.iter().map(|&a| r(a)).collect::<Vec<_>>())?,
                Op::CallN(..) | Op::Limit(..) | Op::Root(..) => return None,
            };
            regs.push(v);
        }
        let out = regs[self.outs[0]];
        // 式が ±∞ の定数そのもの（包みの外）なら、今までどおり分からない
        if saw_inf && !finite(out) {
            return None;
        }
        Some(out)
    }

    /// 飾り付きの区間演算（[`Program::eval_interval_dec`]）。今の区間演算の関数（`iv::*`）をそのまま使い、
    /// 「分からない」になった理由（極・定義域・あふれ）で飾りを決める
    #[inline]
    fn interval_dec(&self, boxes: &[Interval]) -> crate::interval::DecInterval {
        // 命令ごとの区間の置き場は使い回す（[`Code::interval`] と同じ）。取り出して使うので、中から呼び直されても（`Op::Sweep`）ぶつからない
        crate::effort::charge(self.ops.len() as u64 / 4 + 1);
        let mut regs = SCRATCH_DEC.with(|c| c.take());
        regs.clear();
        let r = self.interval_dec_with(boxes, &mut regs);
        SCRATCH_DEC.with(|c| c.set(regs));
        r
    }

    fn interval_dec_with(&self, boxes: &[Interval], regs: &mut Vec<crate::interval::DecInterval>) -> crate::interval::DecInterval {
        use crate::interval::{self as iv, dec_domain, dec_mod, dec_of, dec_step, Dec, DecInterval as D};
        regs.reserve(self.ops.len());
        for op in &self.ops {
            // 変数と有限の実の定数（式の半分ほど）は、下の確かめを通らずに
            match op {
                Op::Var(k) => {
                    regs.push(D::new(boxes[*k], Dec::Com));
                    continue;
                }
                Op::Const(c) if c.im == 0.0 && c.re.is_finite() => {
                    regs.push(D::new(Interval::point(c.re), Dec::Com));
                    continue;
                }
                _ => {}
            }
            // 包み min(+∞, g)・max(−∞, g): g が箱の全部で定義されていれば g、そうでなければ（空も。外の +∞ になる所がある）何も言えない。
            // 空にすると、「または」の min が空を拾って、ほかの条件で中の所まで外にしてしまう
            if let Some(g) = nan_wrapped(&self.ops, op) {
                let v = regs[g];
                regs.push(if !v.is_empty() && v.dec >= Dec::Def { v } else { D::entire(Dec::Trv) });
                continue;
            }
            let pair;
            let args: &[usize] = match op {
                Op::Const(_) | Op::Var(_) => &[],
                Op::Neg(a) | Op::Call1(_, a) => std::slice::from_ref(a),
                Op::Bin(_, a, b) | Op::Call2(_, a, b) => {
                    pair = [*a, *b];
                    &pair
                }
                Op::CallN(_, a) | Op::Limit(_, a) | Op::Sweep(_, a) | Op::Root(_, a) => a,
            };
            // 引数のどれかが空なら空。結果の飾りは、引数の飾りの弱い方以下
            if args.iter().any(|&k| regs[k].is_empty()) {
                regs.push(D::empty());
                continue;
            }
            let inherit = args.iter().map(|&k| regs[k].dec).min().unwrap_or(Dec::Com);
            // 引数に無限大の端があると、今の関数は答えない。そのときは全部の実数（連続かどうかは、引数の飾りのまま）
            let unbounded = args.iter().any(|&k| !regs[k].bounded());
            let r = |k: usize| regs[k].interval();
            let v: D = match op {
                Op::Const(c) => {
                    if c.im != 0.0 || !c.re.is_finite() {
                        D::entire(Dec::Trv)
                    } else {
                        D::new(Interval::point(c.re), Dec::Com)
                    }
                }
                Op::Var(k) => D::new(boxes[*k], Dec::Com),
                Op::Sweep(m, args) => m.interval_dec(&args.iter().map(|&a| r(a)).collect::<Vec<_>>()),
                _ if unbounded => match op {
                    // 割り算・tan などは、引数が有界でないと極を含むかもしれない
                    Op::Bin(BinOp::Div | BinOp::Pow, ..) | Op::Call2(Func::Mod, ..) => D::entire(Dec::Trv),
                    Op::Call2(Func::Surd, _, b) if odd_root_index(&self.ops, *b).is_none() => D::entire(Dec::Trv),
                    Op::Call1(Func::Tan | Func::Cot | Func::Sec | Func::Csc | Func::Ln | Func::Log10 | Func::Sqrt, _) => D::entire(Dec::Trv),
                    Op::Call1(Func::Asin | Func::Acos | Func::Atanh | Func::Acosh, _) => D::entire(Dec::Trv),
                    Op::Call1(Func::Floor | Func::Ceil | Func::Round | Func::Sign, _) | Op::CallN(..) => D::entire(Dec::Def),
                    Op::Call1(Func::Sin | Func::Cos, _) => D::new(Interval::new(-1.0, 1.0), Dec::Com),
                    Op::Call1(Func::Atan | Func::Tanh, _) => D::new(Interval::new(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2), Dec::Com),
                    _ => D::entire(Dec::Dac),
                },
                Op::Neg(a) => dec_of(iv::neg(r(*a)), Dec::Com, Dec::Dac),
                Op::Bin(BinOp::Add, a, b) => dec_of(iv::add(r(*a), r(*b)), Dec::Com, Dec::Dac),
                Op::Bin(BinOp::Sub, a, b) => dec_of(iv::sub(r(*a), r(*b)), Dec::Com, Dec::Dac),
                Op::Bin(BinOp::Mul, a, b) => dec_of(iv::mul(r(*a), r(*b)), Dec::Com, Dec::Dac),
                Op::Bin(BinOp::Div, a, b) => {
                    if r(*b).contains(0.0) {
                        D::entire(Dec::Trv)
                    } else {
                        dec_of(iv::div(r(*a), r(*b)), Dec::Com, Dec::Dac)
                    }
                }
                Op::Bin(BinOp::Pow, a, b) => {
                    let (x, y) = (r(*a), r(*b));
                    let int_exp = y.lo == y.hi && y.lo.fract() == 0.0 && y.lo.abs() <= 1024.0;
                    if int_exp {
                        // 負の整数乗は、底が 0 を含めば極
                        if y.lo < 0.0 && x.contains(0.0) {
                            D::entire(Dec::Trv)
                        } else {
                            dec_of(iv::pow(x, y), Dec::Com, Dec::Dac)
                        }
                    } else if y.lo == y.hi {
                        // 実数乗: 定義域は 0 以上（指数が負なら 0 より大きい）
                        let e = y.lo;
                        if x.hi < 0.0 || (e < 0.0 && x.hi <= 0.0) {
                            D::empty()
                        } else if x.lo < 0.0 || (e < 0.0 && x.lo <= 0.0) {
                            if e > 0.0 {
                                dec_of(iv::pow(Interval::new(0.0, x.hi), y), Dec::Trv, Dec::Trv)
                            } else {
                                D::entire(Dec::Trv)
                            }
                        } else {
                            dec_of(iv::pow(x, y), Dec::Com, Dec::Dac)
                        }
                    } else if x.hi <= 0.0 {
                        D::empty()
                    } else if x.lo <= 0.0 {
                        D::entire(Dec::Trv)
                    } else {
                        dec_of(iv::pow(x, y), Dec::Com, Dec::Dac)
                    }
                }
                Op::Call1(f, a) => {
                    let x = r(*a);
                    match f {
                        Func::Sin => dec_of(iv::sin(x), Dec::Com, Dec::Com),
                        Func::Cos => dec_of(iv::cos(x), Dec::Com, Dec::Com),
                        Func::Tan => dec_of(iv::tan(x), Dec::Com, Dec::Trv),
                        Func::Cot => dec_of(iv::cot(x), Dec::Com, Dec::Trv),
                        Func::Sec => dec_of(iv::sec(x), Dec::Com, Dec::Trv),
                        Func::Csc => dec_of(iv::csc(x), Dec::Com, Dec::Trv),
                        Func::Atan => dec_of(iv::atan(x), Dec::Com, Dec::Dac),
                        Func::Sinh => dec_of(iv::sinh(x), Dec::Com, Dec::Dac),
                        Func::Cosh => dec_of(iv::cosh(x), Dec::Com, Dec::Dac),
                        Func::Tanh => dec_of(iv::tanh(x), Dec::Com, Dec::Dac),
                        Func::Asinh => dec_of(iv::asinh(x), Dec::Com, Dec::Dac),
                        Func::Exp => dec_of(iv::exp(x), Dec::Com, Dec::Dac),
                        Func::Abs => dec_of(iv::abs(x), Dec::Com, Dec::Dac),
                        Func::Sinc => dec_of(iv::sinc(x), Dec::Com, Dec::Com),
                        Func::Asin => dec_domain(x, -1.0, 1.0, iv::asin),
                        Func::Acos => dec_domain(x, -1.0, 1.0, iv::acos),
                        Func::Acosh => dec_domain(x, 1.0, f64::INFINITY, |i| iv::acosh(Interval::new(i.lo, i.hi.min(f64::MAX)))),
                        Func::Atanh => {
                            if x.hi <= -1.0 || x.lo >= 1.0 {
                                D::empty()
                            } else if x.lo <= -1.0 || x.hi >= 1.0 {
                                D::entire(Dec::Trv)
                            } else {
                                dec_of(iv::atanh(x), Dec::Com, Dec::Dac)
                            }
                        }
                        Func::Ln | Func::Log10 | Func::Sqrt => {
                            let g = |i: Interval| match f {
                                Func::Ln => iv::ln(i),
                                Func::Log10 => iv::log10(i),
                                _ => iv::sqrt(i),
                            };
                            // sqrt は 0 で定義される（丸めの分だけ負になった下の端は 0 とみなす。今の区間演算と同じ）
                            let zero_ok = *f == Func::Sqrt;
                            let tol = if zero_ok { 1e-9 * (x.hi.abs() + 1.0) } else { 0.0 };
                            if x.hi < -tol || (!zero_ok && x.hi <= 0.0) {
                                D::empty()
                            } else if x.lo < -tol || (!zero_ok && x.lo <= 0.0) {
                                // 定義域をはみ出す: 定義される所の値の範囲で、飾りは Trv
                                if zero_ok {
                                    dec_of(g(Interval::new(0.0, x.hi)), Dec::Trv, Dec::Trv)
                                } else {
                                    let top = g(Interval::new(x.hi, x.hi)).map_or(f64::INFINITY, |i| i.hi);
                                    D::new(Interval::new(f64::NEG_INFINITY, top), Dec::Trv)
                                }
                            } else {
                                dec_of(g(x), Dec::Com, Dec::Dac)
                            }
                        }
                        Func::Floor => dec_step(x, f64::floor, iv::floor(x)),
                        Func::Ceil => dec_step(x, f64::ceil, iv::ceil(x)),
                        Func::Round => dec_step(x, f64::round, iv::round(x)),
                        Func::Sign => {
                            let cont = x.lo > 0.0 || x.hi < 0.0;
                            dec_of(iv::sign(x), if cont { Dec::Com } else { Dec::Def }, Dec::Def)
                        }
                        Func::Re | Func::Conj => D::new(x, Dec::Com),
                        Func::Im => D::new(Interval::point(0.0), Dec::Com),
                        _ => D::entire(Dec::Trv),
                    }
                }
                Op::Call2(f, a, b) => match f {
                    Func::Min => dec_of(iv::min(r(*a), r(*b)), Dec::Com, Dec::Dac),
                    Func::Max => dec_of(iv::max(r(*a), r(*b)), Dec::Com, Dec::Dac),
                    Func::Mod => dec_mod(r(*a), r(*b)),
                    // 余裕が確かに 0 以上なら v、そうでなければ、描かない点があるかもしれない
                    Func::Guard => if r(*b).lo >= 0.0 { D::new(r(*a), Dec::Com) } else { D::entire(Dec::Trv) },
                    // 奇数乗根はどこでも定義されて連続
                    Func::Surd => match odd_root_index(&self.ops, *b) {
                        Some(n) => dec_of(iv::surd(r(*a), n), Dec::Com, Dec::Dac),
                        None => D::entire(Dec::Trv),
                    },
                    _ => D::entire(Dec::Trv),
                },
                // 行列の特異値・スペクトル半径（文書 30 の DF4）
                Op::CallN(Func::MatVal, args) => match crate::views::subspaces::values::over_box(&args.iter().map(|&a| r(a)).collect::<Vec<_>>()) {
                    Some(v) => D::new(v, Dec::Dac),
                    None => D::entire(Dec::Trv),
                },
                // 場合分け・点ごとの極限など: 値の範囲は言えない
                Op::CallN(..) | Op::Limit(..) | Op::Root(..) => D::entire(Dec::Trv),
            };
            regs.push(v.weaken(inherit));
        }
        regs[self.outs[0]]
    }

    /// `mixed` が使える式では、そういう点を分けて続ける（真を返し、`mixed.found` が立つ）
    fn chunk_real(&self, inputs: &[&[f64]], start: usize, len: usize, w: usize, regs: &mut [f64], mixed: &mut Mixed) -> bool {
        mixed.found = false;
        // 値の無い点（[`Func::Guard`] が NaN にした点など）が混ざっている命令。無ければ空のまま（[`guarded`]・[`Mixed::settle`]）
        let mut cut: Vec<usize> = Vec::new();
        for (i, op) in self.ops.iter().enumerate() {
            // 四則のほかの命令（最小など）が範囲の外の点を読むときは、複素数で計算し直す
            if !cut.is_empty() && !passes_nan(op) && reads(op, &cut) {
                let ok = mixed.on() && (mixed::takes_nan(&self.ops, op) || mixed.drop_nan(&mut cut, &mut regs[..i * w], w, len));
                if !ok {
                    return false;
                }
            }
            // 使える範囲の外の点があったか（点ごとに分けるときだけ、列の最後まで計算する）
            let mut outside = false;
            let (done, rest) = regs.split_at_mut(i * w);
            let dst = &mut rest[..len];
            let arg = |a: usize| &done[a * w..a * w + len];
            // 1引数: dst[j] = f(a[j])
            macro_rules! map1 {
                ($a:expr, $f:expr) => {
                    for (d, &x) in dst.iter_mut().zip(arg($a)) {
                        *d = $f(x);
                    }
                };
            }
            // 1引数の重い関数（三角関数・指数・対数など）: 引数が直前の点とビットまで同じなら、直前の値を使う。
            // 格子の上の点では、1 つの座標だけの式（ジャイロイドの cos(y)・sin(z)、陽関数の cos(y)）は、
            // 格子の行の上でずっと同じ引数になるので、計算の大半を省ける（同じ引数なら同じ値なので、結果は変わらない）
            // 直前の点だけでなく、小さな表（引数のビット → 値、MEMO 個）にも覚える。陰関数の格子はブロックごとに計算するので、
            // ブロックの中の x の値（9 通り）が行ごとに繰り返し出てくる（ジャイロイドの sin(x)・cos(x)）
            macro_rules! map1_memo {
                ($a:expr, $f:expr) => {{
                    const MEMO: usize = 64;
                    // 数点だけの呼び出し（二分法・追跡）では、表を用意するほうが高くつく。直前の点だけを見る
                    if len <= 4 {
                        let mut last = (u64::MAX, f64::NAN);
                        for (d, &x) in dst.iter_mut().zip(arg($a)) {
                            if x.to_bits() != last.0 || last.0 == u64::MAX {
                                last = (x.to_bits(), $f(x));
                            }
                            *d = last.1;
                        }
                    } else {
                    let mut keys = [u64::MAX; MEMO];
                    let mut vals = [0.0f64; MEMO];
                    for (d, &x) in dst.iter_mut().zip(arg($a)) {
                        let bits = x.to_bits();
                        let slot = (bits.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58) as usize;
                        if keys[slot] != bits || bits == u64::MAX {
                            keys[slot] = bits;
                            vals[slot] = $f(x);
                        }
                        *d = vals[slot];
                    }
                    }
                }};
            }
            // 1引数で、使える範囲が決まっているもの（範囲の外が1つでもあれば、複素数で計算し直す）
            macro_rules! map1_if {
                ($a:expr, $ok:expr, $f:expr) => {{
                    let mut ok = true;
                    for (d, &x) in dst.iter_mut().zip(arg($a)) {
                        ok &= $ok(x);
                        *d = $f(x);
                    }
                    if !ok {
                        if !mixed.on() {
                            return false;
                        }
                        outside = true;
                    }
                }};
            }
            macro_rules! map2 {
                ($a:expr, $b:expr, $f:expr) => {{
                    let (a, b) = (arg($a), arg($b));
                    for j in 0..len {
                        dst[j] = $f(a[j], b[j]);
                    }
                }};
            }
            // 四則・小さい整数べき・符号・最大最小: 計算と有限の確かめを 1 回の走査で。全部有限なら次の命令へ
            macro_rules! map1_finite {
                ($a:expr, $f:expr) => {{
                    if lanes::map1_finite(arg($a), dst, $f) {
                        continue;
                    }
                }};
            }
            macro_rules! map2_finite {
                ($a:expr, $b:expr, $f:expr) => {{
                    if lanes::map2_finite(arg($a), arg($b), dst, $f) {
                        continue;
                    }
                }};
            }
            // 特殊関数の代理（Q1）: 実数の値の区間なら代理の値。範囲の外・exact の区間は元の関数（実数にならなければ、複素数で計算し直す）。
            // 値が複素数の区間なら、複素数で計算し直す。引数が直前の点とビットまで同じなら、直前の値を使う
            if let Some(px) = self.proxy_at(i) {
                let mut prev: Option<(u64, f64)> = None;
                for (j, (d, &x)) in dst.iter_mut().zip(arg(px.arg)).enumerate() {
                    let bits = x.to_bits();
                    *d = match prev {
                        Some((b, v)) if b == bits => v,
                        _ => {
                            let v = match px.proxy.lookup(x) {
                                Lookup::Real(v) => v,
                                Lookup::Complex(_) => return false,
                                Lookup::Exact => {
                                    let z = exact_call(op, |k| C::new(done[k * w + j], 0.0));
                                    if z.im != 0.0 {
                                        return false;
                                    }
                                    z.re
                                }
                            };
                            prev = Some((bits, v));
                            v
                        }
                    };
                }
                if !all_finite(dst) {
                    return false;
                }
                continue;
            }
            match op {
                Op::Const(_) => continue,
                Op::Var(k) => dst.copy_from_slice(&inputs[*k][start..start + len]),
                Op::Neg(a) => map1_finite!(*a, |x: f64| -x),
                Op::Bin(BinOp::Add, a, b) => map2_finite!(*a, *b, |x: f64, y: f64| x + y),
                Op::Bin(BinOp::Sub, a, b) => map2_finite!(*a, *b, |x: f64, y: f64| x - y),
                Op::Bin(BinOp::Mul, a, b) => map2_finite!(*a, *b, |x: f64, y: f64| x * y),
                Op::Bin(BinOp::Div, a, b) => map2_finite!(*a, *b, |x: f64, y: f64| x / y),
                // 累乗は複素数の pow と同じ場合分けにする（整数乗 / 0 以上の数の実数乗。それ以外は複素数になる）
                Op::Bin(BinOp::Pow, a, b) => match self.ops[*b] {
                    Op::Const(e) if e.re.fract() == 0.0 && e.re.abs() <= 1024.0 => {
                        // よく出る 2〜4 乗は掛け算にする（`powi` は関数の呼び出しになり、まとめて計算できない）。
                        // `powi` と同じ順番で掛けるので、結果のビットまで同じ
                        match e.re as i32 {
                            1 => map1_finite!(*a, |x: f64| x),
                            2 => map1_finite!(*a, |x: f64| x * x),
                            3 => map1_finite!(*a, |x: f64| x * (x * x)),
                            4 => map1_finite!(*a, |x: f64| {
                                let s = x * x;
                                s * s
                            }),
                            e => lanes::powi_real(arg(*a), dst, e),
                        }
                    }
                    Op::Const(e) => {
                        if !lanes::pow_real(arg(*a), dst, e.re, mixed.on()) {
                            return false;
                        }
                    }
                    // 底が定数の累乗（e^x・2^x）: 指数が同じ点は 1 回だけ計算する（三角関数と同じ。格子では同じ指数が並ぶ）
                    _ if matches!(self.ops[*a], Op::Const(c) if c.re >= 0.0) => {
                        let Op::Const(c) = self.ops[*a] else { unreachable!() };
                        let x = c.re;
                        map1_memo!(*b, |y: f64| if y.fract() == 0.0 { real_integer_pow(x, y) } else { x.powf(y) });
                    }
                    _ => {
                        let (a, b) = (arg(*a), arg(*b));
                        let mut ok = true;
                        for j in 0..len {
                            let (x, y) = (a[j], b[j]);
                            dst[j] = if y.fract() == 0.0 {
                                real_integer_pow(x, y)
                            } else {
                                ok &= x >= 0.0;
                                x.powf(y)
                            };
                        }
                        if !ok && !mixed.on() {
                            return false;
                        }
                    }
                },
                Op::Call1(f, a) => match f {
                    Func::Sin => map1_memo!(*a, crate::large_angles::sin),
                    Func::Cos => map1_memo!(*a, crate::large_angles::cos),
                    Func::Tan => map1_memo!(*a, f64::tan),
                    Func::Sec => map1_memo!(*a, |x: f64| 1.0 / x.cos()),
                    Func::Csc => map1_memo!(*a, |x: f64| 1.0 / x.sin()),
                    Func::Cot => map1_memo!(*a, |x: f64| x.cos() / x.sin()),
                    Func::Asin => map1_if!(*a, |x: f64| x.abs() <= 1.0, f64::asin),
                    Func::Acos => map1_if!(*a, |x: f64| x.abs() <= 1.0, f64::acos),
                    Func::Atan => map1_memo!(*a, f64::atan),
                    Func::Sinh => map1_memo!(*a, f64::sinh),
                    Func::Cosh => map1_memo!(*a, f64::cosh),
                    Func::Tanh => map1_memo!(*a, f64::tanh),
                    Func::Asinh => map1_memo!(*a, f64::asinh),
                    Func::Acosh => map1_if!(*a, |x: f64| x >= 1.0, f64::acosh),
                    Func::Atanh => map1_if!(*a, |x: f64| x.abs() <= 1.0, f64::atanh),
                    Func::Exp => map1_memo!(*a, f64::exp),
                    Func::Ln => map1_if!(*a, |x: f64| x >= 0.0, f64::ln),
                    Func::Log10 => map1_if!(*a, |x: f64| x >= 0.0, f64::log10),
                    Func::Sqrt => map1_if!(*a, |x: f64| x >= 0.0, f64::sqrt),
                    Func::Abs => map1!(*a, f64::abs),
                    Func::Sinc => map1_memo!(*a, |x: f64| if x.abs() < 1e-8 { 1.0 - x * x / 6.0 } else { x.sin() / x }),
                    Func::Floor => map1!(*a, f64::floor),
                    Func::Ceil => map1!(*a, f64::ceil),
                    Func::Round => map1!(*a, f64::round),
                    Func::Sign => map1!(*a, |x: f64| if x == 0.0 { x } else { x / x.abs() }),
                    Func::Re | Func::Conj => map1!(*a, |x: f64| x),
                    Func::Im => dst.fill(0.0),
                    _ => return false,
                },
                Op::Call2(f, a, b) => match f {
                    Func::Min => map2_finite!(*a, *b, |x: f64, y: f64| if y < x { y } else { x }),
                    Func::Max => map2_finite!(*a, *b, |x: f64, y: f64| if y > x { y } else { x }),
                    Func::Guard => map2_finite!(*a, *b, |v: f64, m: f64| if m >= 0.0 { v } else { f64::NAN }),
                    Func::Mod => map2!(*a, *b, crate::functions::real_mod),
                    Func::Surd => map2!(*a, *b, surd_real_path),
                    _ => return false,
                },
                Op::CallN(Func::Piece, args) => {
                    for (j, d) in dst.iter_mut().enumerate() {
                        let pick = crate::functions::piece_index(args.len(), |i| done[args[i] * w + j]);
                        *d = pick.map_or(f64::NAN, |i| done[args[i] * w + j]);
                    }
                }
                Op::CallN(Func::RandAt, args) => rand_real(args, done, w, dst),
                Op::CallN(Func::MatVal, args) => matrix_real(args, done, w, dst),
                Op::CallN(..) => return false,
                Op::Limit(l, args) => {
                    let cols: Vec<&[f64]> = args.iter().map(|&a| arg(a)).collect();
                    l.eval(&cols, dst);
                }
                Op::Sweep(m, args) => {
                    let cols: Vec<&[f64]> = args.iter().map(|&a| arg(a)).collect();
                    m.eval(&cols, dst);
                }
                Op::Root(m, args) => root_real(m, args, done, w, len, dst),
            }
            // 引数が有限なら必ず有限な関数は、確かめない（定数だけの引数は畳み込んであるので、引数は前に確かめた列）
            if cut.is_empty() && !outside && matches!(op, Op::Call1(f, _) if keeps_finite(*f)) {
                continue;
            }
            // 有限でない値（0 での割り算・桁あふれなど）が1つでもあれば、v·0 の和が NaN になる。
            // 和を 8 本に分けて足す（1 本だと、足し算が前の足し算の結果を待つ鎖になり、命令ごとにこの確かめが
            // 計算そのものより遅くなる。NaN が出るかどうかは足す順番によらない）
            if !all_finite(dst) {
                let left = if mixed.on() { mixed.settle(&self.ops, i, self.fatal[i], self.strict, done, dst, w) } else { guarded(op, done, dst, w, &cut).then_some(true) };
                match left {
                    None => return false,
                    Some(true) => cut.push(i),
                    Some(false) if mixed.all_dead() => return true,
                    Some(false) => {}
                }
            }
        }
        !mixed.found || mixed.finish(&self.ops, regs, w)
    }
}

/// NaN を NaN のまま通す命令（四則と、範囲の外を NaN にする命令）か
#[cold]
fn passes_nan(op: &Op) -> bool {
    matches!(op, Op::Neg(_) | Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, ..) | Op::Call2(Func::Guard, ..))
}

/// 命令が `cut` のどれかの結果を読むか
#[cold]
fn reads(op: &Op, cut: &[usize]) -> bool {
    match op {
        Op::Const(_) | Op::Var(_) => false,
        Op::Neg(a) | Op::Call1(_, a) => cut.contains(a),
        Op::Bin(_, a, b) | Op::Call2(_, a, b) => cut.contains(a) || cut.contains(b),
        Op::CallN(_, v) | Op::Limit(_, v) | Op::Sweep(_, v) | Op::Root(_, v) => v.iter().any(|a| cut.contains(a)),
    }
}

/// 有限でない値が、どれも「値のある範囲の外」の点だけか: 範囲を付ける命令が外と決めた点と、そういう点から四則で来た NaN。
/// 範囲の外の点は複素数で計算しても値が無いので、ほかの点まで複素数で計算し直さなくてよい（双曲円の行の時間の 7 割だった。文書 33）
#[cold]
#[inline(never)]
fn guarded(op: &Op, done: &[f64], dst: &[f64], w: usize, cut: &[usize]) -> bool {
    let lane = |a: usize, j: usize| done[a * w + j];
    let known = |a: usize, j: usize| cut.contains(&a) && lane(a, j).is_nan();
    match op {
        Op::Call2(Func::Guard, v, m) => dst.iter().enumerate().all(|(j, d)| d.is_finite() || lane(*m, j) < 0.0 || known(*v, j)),
        Op::Neg(a) => dst.iter().enumerate().all(|(j, d)| d.is_finite() || known(*a, j)),
        Op::Bin(_, a, b) => passes_nan(op) && dst.iter().enumerate().all(|(j, d)| d.is_finite() || known(*a, j) || known(*b, j)),
        _ => false,
    }
}

/// 式で解けない写像の値の命令（[`Op::Root`]）を実数の CHUNK で計算する。めったに使わない命令なので、CHUNK の計算の外に置く
/// （中に埋め込むと、この命令を使わない式の CHUNK の計算の並びが変わって遅くなることがある）
#[cold]
#[inline(never)]
fn root_real(m: &crate::relation::implicit::ImplicitRoot, args: &[usize], done: &[f64], w: usize, len: usize, dst: &mut [f64]) {
    let cols: Vec<&[f64]> = args.iter().map(|&a| &done[a * w..a * w + len]).collect();
    m.eval(&cols, dst);
}

/// 番号で引く乱数の命令（[`Func::RandAt`]。引数 7 つ）を実数の CHUNK で計算する（[`root_real`] と同じ理由で外に置く）
#[cold]
#[inline(never)]
fn rand_real(args: &[usize], done: &[f64], w: usize, dst: &mut [f64]) {
    for (j, d) in dst.iter_mut().enumerate() {
        *d = crate::views::random::rand_at_real(&std::array::from_fn(|k| args.get(k).map_or(0.0, |a| done[a * w + j])));
    }
}

/// 行列の特異値・スペクトル半径の命令（[`Func::MatVal`]）を実数の CHUNK で計算する（[`root_real`] と同じ理由で外に置く）
#[cold]
#[inline(never)]
fn matrix_real(args: &[usize], done: &[f64], w: usize, dst: &mut [f64]) {
    let mut vals = vec![0.0; args.len()];
    for (j, d) in dst.iter_mut().enumerate() {
        for (v, &a) in vals.iter_mut().zip(args) {
            *v = done[a * w + j];
        }
        *d = crate::views::subspaces::values::at_point(&vals);
    }
}

/// [`root_real`] の複素数の CHUNK の版（座標が実数でない点は NaN）
#[cold]
#[inline(never)]
fn root_complex(m: &crate::relation::implicit::ImplicitRoot, args: &[usize], done: &[C], w: usize, len: usize, dst: &mut [C]) {
    let cols: Vec<Vec<f64>> = args
        .iter()
        .map(|&a| done[a * w..a * w + len].iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect())
        .collect();
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut vals = vec![0.0; len];
    m.eval(&refs, &mut vals);
    for (d, v) in dst.iter_mut().zip(vals) {
        *d = C::new(v, 0.0);
    }
}

/// 値がすべて有限か（[`Code::chunk_real`] の確かめ）。v·0 は有限なら ±0、有限でなければ NaN になるので、
/// その和が NaN かどうかで決まる。独立した 8 本の和にして、足し算の鎖を待たずに計算できるようにする
#[inline]
fn all_finite(vals: &[f64]) -> bool {
    let mut acc = [0.0f64; 8];
    let (blocks, rest) = vals.as_chunks::<8>();
    for c in blocks {
        for (a, &v) in acc.iter_mut().zip(c) {
            *a += v * 0.0;
        }
    }
    for (a, &v) in acc.iter_mut().zip(rest) {
        *a += v * 0.0;
    }
    !acc.iter().sum::<f64>().is_nan()
}

/// コンパイル済みの式
#[derive(Debug, Clone)]
pub struct Program {
    code: Code,
    /// 変数名（`Var(k)` の k 番目の名前）
    vars: Vec<String>,
    /// 実際に使われたパラメータの名前
    used_params: Vec<String>,
}

/// 構文木を命令列にする途中の状態
struct Compiler<'a> {
    b: Builder,
    vars: &'a [&'a str],
    /// 使ってよいパラメータ（式の中では定数として扱う）
    params: &'a Params,
    used_params: Vec<String>,
    /// 式が虚数単位 i を使う（複素数の式）。n 乗根 `surd` を主値の累乗 x^(1/n) にする（#165。写像 z ↦ f(z) の z = x + iy のように、
    /// 解析の後で i が入った式の分。i を書いた行は、解析の段で置き換えてある）
    principal_roots: bool,
    /// コンパイルした、式で解けない写像の値の節と命令の番号（文書 13 の RL9。陰関数の微分 −g_x/g_y で同じ節が何度も出るので、1 回だけ解く）
    roots: Vec<(Expr, usize)>,
    /// 決めていない名前で止まったなら、その名前（[`note_unknown`]。BF23）
    unknown: Option<String>,
    /// 値としての論理の演算 [`crate::value_logic::lowered`] に渡す、もう計算した引数（名前 `#bit0`・`#bit1`… の命令の番号）
    bits: Vec<usize>,
}

impl Program {
    /// 構文木をコンパイルする。`vars` は使ってよい変数名の一覧。
    pub fn compile(expr: &Expr, vars: &[&str]) -> Result<Program, String> {
        Self::compile_with(expr, vars, &Params::new())
    }

    /// パラメータ付きでコンパイルする。`params` にある文字は、その値の定数として扱う。
    pub fn compile_with(expr: &Expr, vars: &[&str], params: &Params) -> Result<Program, String> {
        let b = Builder { strict: real_expression(expr, params), ..Builder::default() };
        let mut c = Compiler { b, vars, params, used_params: Vec::new(), principal_roots: crate::parser::uses_i(expr), roots: Vec::new(), unknown: None, bits: Vec::new() };
        let root = match c.emit(expr) {
            Ok(root) => root,
            Err(err) => {
                if let Some(first) = c.unknown.take() {
                    note_unknown(&first, expr, vars, params);
                }
                return Err(err);
            }
        };
        Ok(Program {
            code: Code::new(c.b, vec![root]),
            vars: vars.iter().map(|s| s.to_string()).collect(),
            used_params: c.used_params,
        })
    }

    pub fn vars(&self) -> &[String] {
        &self.vars
    }

    /// 値が定義される所で −1、定義されない所で NaN になる式（0·F − 1）。恒等式の領域の塗り（2D）に使う:
    /// 代入して作った恒等式（座標面の上の x² + y² + z² = 4 など。文書 10 の SL12）の F は丸めの誤差で ±10⁻¹⁶ ほど揺れ、F ≤ 0 は模様になる
    pub fn defined_marker(&self) -> Program {
        let mut p = self.clone();
        let c = &mut p.code;
        let Some(&out) = c.outs.first() else { return p };
        let n = c.ops.len();
        c.ops.push(Op::Const(C::new(0.0, 0.0)));
        c.ops.push(Op::Bin(BinOp::Mul, n, out));
        c.ops.push(Op::Const(C::new(1.0, 0.0)));
        c.ops.push(Op::Bin(BinOp::Sub, n + 1, n + 2));
        if !c.proxies.is_empty() {
            c.proxies.extend([None, None, None, None]);
        }
        c.outs = vec![n + 3];
        p
    }

    /// k 番目の変数を使っているか（定数に畳み込まれて消えた変数は使っていない）
    pub fn uses_var_index(&self, k: usize) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Var(j) if *j == k))
    }

    /// 面に折れ目（勾配が跳ぶ所）ができうるか。なめらかな関数（三角関数・指数・対数など）と整数乗だけなら false。
    /// 値が跳ぶ関数（floor・ceil・round・sign・mod）も false: 跳ぶ所の間では式がなめらかで、面は跳ぶ所で切れるだけ
    /// （折れ曲がって続かない）。abs・min・max・√・整数でない累乗・ほかの関数を使っていれば true（分からない関数も true）
    pub fn may_crease(&self) -> bool {
        use Func::*;
        let smooth = |f: &Func| {
            matches!(
                f,
                Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp | Ln | Log10 | Sinc | Erf | Erfc | Erfi
                    | Floor | Ceil | Round | Sign | Mod
            )
        };
        let ops = &self.code.ops;
        ops.iter().any(|op| match op {
            Op::Call1(f, _) | Op::Call2(f, _, _) | Op::CallN(f, _) => !smooth(f),
            Op::Bin(BinOp::Pow, _, e) => !matches!(&ops[*e], Op::Const(c) if c.im == 0.0 && c.re.fract() == 0.0),
            _ => false,
        })
    }

    /// どんな実数の座標でも値があって連続と、形から分かるか（多項式と sin・cos・|·|・min・max）
    pub(crate) fn plainly_total(&self) -> bool {
        let ops = &self.code.ops;
        ops.iter().all(|op| match op {
            Op::Const(c) => c.im == 0.0 && c.re.is_finite(),
            Op::Var(_) | Op::Neg(_) | Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, ..) => true,
            Op::Bin(BinOp::Div, _, b) => matches!(&ops[*b], Op::Const(c) if c.re != 0.0),
            Op::Bin(BinOp::Pow, _, b) => matches!(&ops[*b], Op::Const(c) if c.re >= 0.0 && c.re.fract() == 0.0),
            Op::Call1(f, _) => matches!(f, Func::Sin | Func::Cos | Func::Abs),
            Op::Call2(f, ..) => matches!(f, Func::Min | Func::Max),
            _ => false,
        })
    }

    /// 式の全体が、漸化式の番号を進める条件 1 つなら、それ
    pub(crate) fn orbit(&self) -> Option<&crate::orbit::Orbit> {
        match self.code.outs[..] {
            [out] => match &self.code.ops[out] {
                Op::Sweep(m, _) => if let Fold::Orbit(m) = &**m { Some(m) } else { None },
                _ => None,
            },
            _ => None,
        }
    }

    /// 点ごとの極限の命令（文書 2 の X7）を含むか
    pub fn has_slow_pointwise(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(m, _) if !m.is_ranged()))
    }

    /// 範囲に座標の入る Σ・Π（階段のグラフ）を使うか
    pub fn has_stairs(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(m, _) if m.is_ranged()) || matches!(op, Op::Call1(Func::PrimePi, _)))
    }

    /// 点ごとの極限の命令を使うか（範囲に座標の入る Σ・Π も）
    pub fn has_pointwise(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(..)))
    }

    /// 点ごとの極限の命令が使う座標の数の最大（無ければ 0）。1 つの座標だけを使う極限（曲面 z = lim … の中身が x だけ）は、
    /// 格子の同じ x の点を 1 回だけ計算するので軽い
    pub fn pointwise_coords(&self) -> usize {
        self.code.ops.iter().map(|op| if let Op::Limit(_, args) = op { args.len() } else { 0 }).max().unwrap_or(0)
    }

    /// 座標を使う入れ子の … の点ごとの極限の命令（文書 19 の EL4）を含むか（説明の範囲の文と点線の枝を作る）
    pub fn pointwise_nest(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(l, _) if l.is_nest()))
    }

    /// 座標を含む ∞ の積の命令（文書 19 の EL11）を含むか（説明を積の言い方にする）
    pub fn pointwise_product(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(l, _) if l.is_product()))
    }

    /// 点ごとの極限の命令が全部、項の多い有限の Σ・Π（BF17）・点ごとに積む積分（#378）か（極限でないので、点ごとの極限の説明を出さない）
    pub fn pointwise_series(&self) -> bool {
        let mut limits = self.code.ops.iter().filter_map(|op| if let Op::Limit(l, _) = op { Some(l) } else { None }).peekable();
        limits.peek().is_some() && limits.all(|l| l.is_series())
    }

    /// 入れ子の … の点ごとの極限の命令の鍵（[`Program::pointwise_nest`]。命令ごとの鍵をつないだもの）
    pub fn pointwise_nest_key(&self) -> String {
        let keys: Vec<&str> = self.code.ops.iter().filter_map(|op| if let Op::Limit(l, _) = op { l.is_nest().then(|| l.nest_key()) } else { None }).collect();
        keys.join("\n")
    }

    /// 点ごとの多変数の極限の命令（文書 2 の X0・X7 の 5）を含むか（1 点ごとの計算が重いので、曲面の格子を粗くする）
    pub fn pointwise_multi(&self) -> bool {
        self.code.ops.iter().any(|op| matches!(op, Op::Limit(l, _) if l.is_multi()))
    }

    /// この式で使われたパラメータの名前
    pub fn used_params(&self) -> &[String] {
        &self.used_params
    }

    /// 命令列の中身の全部の文（同じ値になる式かを見分ける鍵。[`crate::mesh`]）。中身を書けない命令・特殊関数の代理のある式は None
    pub(crate) fn whole_text(&self) -> Option<String> {
        let c = &self.code;
        let plain = c.proxies.is_empty() && !c.ops.iter().any(|op| matches!(op, Op::Limit(..) | Op::Sweep(..) | Op::Root(..)));
        plain.then(|| format!("{:?}{:?}{}{}{}", c.ops, c.outs, c.strict, c.try_real, self.vars.len()))
    }

    /// 命令列を外から読む形（文書 3 の K2: 規則を多項式に展開する [`crate::perturb`]）。
    /// 命令の並びと、結果の命令の番号。引数の番号は並びの中の位置（前の命令だけを指す）
    pub fn view(&self) -> (Vec<OpView>, usize) {
        let ops = self
            .code
            .ops
            .iter()
            .map(|op| match op {
                Op::Const(c) => OpView::Const(*c),
                Op::Var(k) => OpView::Var(*k),
                Op::Neg(a) => OpView::Neg(*a),
                Op::Bin(o, a, b) => OpView::Bin(*o, *a, *b),
                Op::Call1(f, a) => OpView::Call(*f, vec![*a]),
                Op::Call2(f, a, b) => OpView::Call(*f, vec![*a, *b]),
                Op::CallN(f, args) => OpView::Call(*f, args.clone()),
                Op::Limit(..) | Op::Sweep(..) | Op::Root(..) => OpView::Other,
            })
            .collect();
        (ops, self.code.outs[0])
    }

    /// 多数の点でまとめて計算する。
    ///
    /// `inputs[k]` は k 番目の変数の値の列（すべて同じ長さ）。結果は `out` に書き込む。
    pub fn eval_batch(&self, inputs: &[&[f64]], out: &mut [C]) {
        if inputs.is_empty() {
            return crate::functions::as_constant(|| self.eval_all(inputs, out));
        }
        self.eval_all(inputs, out)
    }

    #[inline]
    fn eval_all(&self, inputs: &[&[f64]], out: &mut [C]) {
        assert_eq!(inputs.len(), self.vars.len());
        let n = out.len();
        for inp in inputs {
            assert_eq!(inp.len(), n);
        }
        struct Out<'a>(&'a mut [C]);
        impl Sink for Out<'_> {
            const KEEPS_IM: bool = true;
            fn real(&mut self, _: usize, start: usize, vals: &[f64]) {
                for (d, v) in self.0[start..start + vals.len()].iter_mut().zip(vals) {
                    *d = C::new(*v, 0.0);
                }
            }
            fn complex(&mut self, _: usize, start: usize, vals: &[C]) {
                self.0[start..start + vals.len()].copy_from_slice(vals);
            }
        }
        self.code.run(inputs, n, &mut Out(out));
    }

    /// [`Program::eval_batch`] の結果を [`as_real`] で実数にしたものを、`out` に直に書く（値は同じ。
    /// 実数だけで計算できた所は複素数の列を作らない。点をまとめて流す解法 `flowmap` が、1 歩ごとに何度も呼ぶ）
    pub fn eval_batch_real(&self, inputs: &[&[f64]], out: &mut [f64]) {
        assert_eq!(inputs.len(), self.vars.len());
        let n = out.len();
        for inp in inputs {
            assert_eq!(inp.len(), n);
        }
        struct Out<'a>(&'a mut [f64]);
        impl Sink for Out<'_> {
            fn real(&mut self, _: usize, start: usize, vals: &[f64]) {
                // as_real(C::new(v, 0.0)) は v（NaN も）
                self.0[start..start + vals.len()].copy_from_slice(vals);
            }
            fn complex(&mut self, _: usize, start: usize, vals: &[C]) {
                for (d, v) in self.0[start..start + vals.len()].iter_mut().zip(vals) {
                    *d = as_real(*v);
                }
            }
        }
        self.code.run(inputs, n, &mut Out(out));
    }

    /// 段差の元（`floor`・`ceil`・`round`・`sign`・`mod` の呼び出し）の命令の番号（出てくる順）。
    /// 実数だけで計算できない式（複素数・特殊関数）では空
    fn branch_site_ops(&self) -> Vec<usize> {
        if !self.code.real {
            return Vec::new();
        }
        self.code
            .ops
            .iter()
            .enumerate()
            .filter(|(_, op)| {
                matches!(op, Op::Call1(Func::Floor | Func::Ceil | Func::Round | Func::Sign, _) | Op::Call2(Func::Mod, _, _))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// 段差の元ごとの、隣の枝との境目がどちらの枝に含まれるか（[`Program::eval_branches`] と同じ順）。
    /// `Some(true)`: 番号の大きい枝（`floor(s)` は τ ≤ s < τ + 1、`mod(a, b)` は ⌊a/b⌋ なので同じ。`round` も正の側ではこれ）、
    /// `Some(false)`: 番号の小さい枝（`ceil(s)` は τ − 1 < s ≤ τ）、`None`: 決めない（`sign` は境目そのものが別の枝 0）
    pub fn branch_closed_high(&self) -> Vec<Option<bool>> {
        self.branch_site_ops()
            .iter()
            .map(|&i| match &self.code.ops[i] {
                Op::Call1(Func::Ceil, _) => Some(false),
                Op::Call1(Func::Sign, _) => None,
                _ => Some(true),
            })
            .collect()
    }

    /// 段差の元ごとに、`round` か（半整数で飛ぶ）
    pub fn branch_round_sites(&self) -> Vec<bool> {
        self.branch_site_ops().iter().map(|&i| matches!(self.code.ops[i], Op::Call1(Func::Round, _))).collect()
    }

    /// 段差の元の数（[`Program::eval_branches`]・[`Program::frozen`] で使う）。実数だけで計算できない式では 0
    pub fn branch_sites(&self) -> usize {
        self.branch_site_ops().len()
    }

    /// 点ごとに、段差の元ごとの枝の番号（`floor(a)`・`ceil(a)`・`round(a)` はその値、`sign(a)` は符号、`mod(a, b)` は ⌊a/b⌋）。
    /// 結果は点の順に、段差の元の数ずつ並べる。何度も計算するときは [`Program::branches`] で作ったものを使う
    pub fn eval_branches(&self, inputs: &[&[f64]], n: usize) -> Vec<f64> {
        self.branches().eval(inputs, n)
    }

    /// 枝の番号を計算する命令の列（[`Program::eval_branches`] を何度も呼ぶときに、組み立て直さないように）
    pub fn branches(&self) -> Branches {
        let sites = self.branch_site_ops();
        let k = sites.len();
        if k == 0 {
            return Branches { code: None, k: 0 };
        }
        let mut b = Builder::like(&self.code);
        let at = b.append(&self.code.ops, &|v| Op::Var(v));
        let outs: Vec<usize> = sites
            .iter()
            .map(|&i| match &self.code.ops[i] {
                Op::Call2(Func::Mod, a, d) => {
                    let q = b.push(Op::Bin(BinOp::Div, at[*a], at[*d]));
                    b.push(Op::Call1(Func::Floor, q))
                }
                _ => at[i],
            })
            .collect();
        Branches { code: Some(Code::new(b, outs)), k }
    }
}

/// 枝の番号を計算する命令の列（[`Program::branches`]）
pub struct Branches {
    code: Option<Code>,
    k: usize,
}

impl Branches {
    /// 点ごとの枝の番号（点の順に、段差の元の数ずつ）
    pub fn eval(&self, inputs: &[&[f64]], n: usize) -> Vec<f64> {
        let Some(code) = &self.code else { return Vec::new() };
        let k = self.k;
        struct Out<'a> {
            k: usize,
            vals: &'a mut [f64],
        }
        impl Sink for Out<'_> {
            fn real(&mut self, out: usize, start: usize, vals: &[f64]) {
                for (j, v) in vals.iter().enumerate() {
                    self.vals[(start + j) * self.k + out] = *v;
                }
            }
            fn complex(&mut self, out: usize, start: usize, vals: &[C]) {
                for (j, v) in vals.iter().enumerate() {
                    self.vals[(start + j) * self.k + out] = if v.im == 0.0 { v.re } else { f64::NAN };
                }
            }
        }
        let mut vals = vec![f64::NAN; n * k];
        code.run(inputs, n, &mut Out { k, vals: &mut vals });
        vals
    }
}

impl Program {

    /// 段差の線のちょうど上の点で計算する式（#386）。`floor`・`ceil`・`round`・`mod` の引数を、段差の線を含む側へ許し 10⁻¹⁰（相対）だけずらす。
    ///
    /// 段差の線の上の点は浮動小数点数でちょうどに表せないことがあり（$\lfloor 7x\rfloor$ の x = 3/7、$\lfloor\sqrt2 x\rfloor$ の x = √2）、そのまま計算すると、
    /// 引数が整数のほんの少し下に丸まって 1 つ下の段になる。引数が整数から許しより離れた点では、値は元の式と同じ。段差の元が無ければ `None`
    pub fn nudged(&self) -> Option<Program> {
        const NUDGE: f64 = 1e-10;
        let sites = self.branch_site_ops();
        if !sites.iter().any(|&i| !matches!(self.code.ops[i], Op::Call1(Func::Sign, _))) {
            return None;
        }
        let mut b = Builder::like(&self.code);
        let mut at: Vec<usize> = Vec::with_capacity(self.code.ops.len());
        for (i, op) in self.code.ops.iter().enumerate() {
            // a ± 許し × (1 + |a|)
            let shift = |b: &mut Builder, a: usize, up: bool| {
                let abs = b.push(Op::Call1(Func::Abs, a));
                let one = b.push(Op::Const(C::new(1.0, 0.0)));
                let size = b.push(Op::Bin(BinOp::Add, abs, one));
                let e = b.push(Op::Const(C::new(if up { NUDGE } else { -NUDGE }, 0.0)));
                let d = b.push(Op::Bin(BinOp::Mul, size, e));
                b.push(Op::Bin(BinOp::Add, a, d))
            };
            let new = match op {
                Op::Call1(Func::Floor, a) if sites.contains(&i) => {
                    let s = shift(&mut b, at[*a], true);
                    Op::Call1(Func::Floor, s)
                }
                Op::Call1(Func::Ceil, a) if sites.contains(&i) => {
                    let s = shift(&mut b, at[*a], false);
                    Op::Call1(Func::Ceil, s)
                }
                // 半整数は 0 から遠いほうへ丸める
                Op::Call1(Func::Round, a) if sites.contains(&i) => {
                    let c = b.push(Op::Const(C::new(1.0 + NUDGE, 0.0)));
                    let s = b.push(Op::Bin(BinOp::Mul, at[*a], c));
                    Op::Call1(Func::Round, s)
                }
                // a − d ⌊a/d⌋
                Op::Call2(Func::Mod, a, d) if sites.contains(&i) => {
                    let q = b.push(Op::Bin(BinOp::Div, at[*a], at[*d]));
                    let s = shift(&mut b, q, true);
                    let n = b.push(Op::Call1(Func::Floor, s));
                    let m = b.push(Op::Bin(BinOp::Mul, at[*d], n));
                    Op::Bin(BinOp::Sub, at[*a], m)
                }
                Op::Const(c) => Op::Const(*c),
                Op::Var(v) => Op::Var(*v),
                Op::Neg(a) => Op::Neg(at[*a]),
                Op::Bin(o, a, c) => Op::Bin(*o, at[*a], at[*c]),
                Op::Call1(f, a) => Op::Call1(*f, at[*a]),
                Op::Call2(f, a, c) => Op::Call2(*f, at[*a], at[*c]),
                Op::CallN(f, args) => Op::CallN(*f, args.iter().map(|&a| at[a]).collect()),
                Op::Limit(l, args) => Op::Limit(l.clone(), args.iter().map(|&a| at[a]).collect()),
                Op::Sweep(m, args) => Op::Sweep(m.clone(), args.iter().map(|&a| at[a]).collect()),
                Op::Root(m, args) => Op::Root(m.clone(), args.iter().map(|&a| at[a]).collect()),
            };
            at.push(b.push(new));
        }
        let outs = self.code.outs.iter().map(|&o| at[o]).collect();
        Some(Program { code: Code::new(b, outs), vars: self.vars.clone(), used_params: self.used_params.clone() })
    }

    /// 段差の元を、渡した枝の番号 `k`（[`Program::eval_branches`] と同じ順）で置き換えた式（枝の中での、なめらかな続き）。
    /// `floor(a)`・`ceil(a)`・`round(a)`・`sign(a)` → k、`mod(a, b)` → a − b k
    pub fn frozen(&self, k: &[f64]) -> Program {
        let sites = self.branch_site_ops();
        assert_eq!(sites.len(), k.len());
        let mut b = Builder::like(&self.code);
        let mut at: Vec<usize> = Vec::with_capacity(self.code.ops.len());
        for (i, op) in self.code.ops.iter().enumerate() {
            let new = if let Some(s) = sites.iter().position(|&x| x == i) {
                match op {
                    Op::Call2(Func::Mod, a, d) => {
                        let c = b.push(Op::Const(C::new(k[s], 0.0)));
                        let m = b.push(Op::Bin(BinOp::Mul, at[*d], c));
                        at.push(b.push(Op::Bin(BinOp::Sub, at[*a], m)));
                        continue;
                    }
                    _ => Op::Const(C::new(k[s], 0.0)),
                }
            } else {
                match op {
                    Op::Const(c) => Op::Const(*c),
                    Op::Var(v) => Op::Var(*v),
                    Op::Neg(a) => Op::Neg(at[*a]),
                    Op::Bin(o, a, c) => Op::Bin(*o, at[*a], at[*c]),
                    Op::Call1(f, a) => Op::Call1(*f, at[*a]),
                    Op::Call2(f, a, c) => Op::Call2(*f, at[*a], at[*c]),
                    Op::CallN(f, args) => Op::CallN(*f, args.iter().map(|&a| at[a]).collect()),
                    Op::Limit(l, args) => Op::Limit(l.clone(), args.iter().map(|&a| at[a]).collect()),
                    Op::Sweep(m, args) => Op::Sweep(m.clone(), args.iter().map(|&a| at[a]).collect()),
                    Op::Root(m, args) => Op::Root(m.clone(), args.iter().map(|&a| at[a]).collect()),
                }
            };
            at.push(b.push(new));
        }
        let outs = self.code.outs.iter().map(|&o| at[o]).collect();
        Program { code: Code::new(b, outs), vars: self.vars.clone(), used_params: self.used_params.clone() }
    }

    /// 命令の数（式の重さの目安。区間演算 1 回の手間はこれに比例する）
    pub fn op_count(&self) -> usize {
        self.code.ops.len()
    }

    /// 特殊関数を代理（区間ごとのチェビシェフ補間。[`crate::proxy`]、`docs/plan-performance.md` の Q1）で計算する式にしたもの。
    ///
    /// 代理にするのは、特殊関数の呼び出しのうち、引数が 1 つだけ変数に依り（残りは定数）、その引数の値の範囲が、
    /// 変数の範囲 `boxes` から区間演算で求まるもの（引数に特殊関数が入れ子なら求まらないので諦める）。
    /// `points` はこの式で計算する点の数の見積もり（格子の点の数）。作る価値の見積もりとして、代理を作るのに使う評価の回数の合計を
    /// `points / 20` までにする（2D の数点だけの計算などで、作るほうが遅くならないように）。代理を作れなければ元のまま。
    ///
    /// 命令そのものは変えないので、区間演算・GLSL・式の形を調べる所は元のまま。変わるのは点の値の計算だけ（D7）
    pub fn with_proxies(&self, boxes: &[Interval], points: usize) -> Program {
        if boxes.len() != self.vars.len() {
            return self.clone();
        }
        let mut budget = points / crate::proxy::WORTH;
        let ops = &self.code.ops;
        let mut made: Vec<(usize, Arc<Proxy>)> = Vec::new();
        for i in 0..ops.len() {
            if budget < crate::proxy::NODES {
                break;
            }
            if self.code.proxy_at(i).is_some() {
                continue;
            }
            let Some(a) = varying_arg(ops, i) else { continue };
            let Some(r) = self.op_interval(a, boxes) else { continue };
            if !(r.lo.is_finite() && r.hi.is_finite() && r.lo < r.hi) {
                continue;
            }
            let op = &ops[i];
            let value = |x: f64| {
                exact_call(op, |k| match ops[k] {
                    Op::Const(c) => c,
                    _ => C::new(x, 0.0),
                })
            };
            let (proxy, used) = crate::proxy::build_counted(&value, r.lo, r.hi, crate::proxy::TOL, budget);
            budget -= used;
            if let Some(p) = proxy {
                made.push((i, Arc::new(p)));
            }
        }
        let mut p = self.clone();
        if !made.is_empty() {
            p.code.set_proxies(made.into_iter());
        }
        p
    }

    /// 代理にした特殊関数の呼び出しの数（[`Program::with_proxies`]）
    pub fn proxy_count(&self) -> usize {
        self.code.proxies.iter().filter(|p| p.is_some()).count()
    }

    /// 代理（[`Program::with_proxies`]）の一覧（テスト・記録用）
    pub fn proxies(&self) -> Vec<Arc<Proxy>> {
        self.code.proxies.iter().flatten().map(|p| p.proxy.clone()).collect()
    }

    /// 代理を外した式（同じ命令で、点の値はいつも元の関数で計算する）
    pub fn without_proxies(&self) -> Program {
        let mut p = self.clone();
        p.code.proxies.clear();
        p.code.try_real = p.code.ops.iter().all(op_try_real);
        p
    }

    /// 命令 `root` の値の範囲（変数の範囲 `boxes` の上の区間演算）。区間演算が使えない部分（特殊関数など）を含めば None
    fn op_interval(&self, root: usize, boxes: &[Interval]) -> Option<Interval> {
        let mut b = Builder::like(&self.code);
        let at = b.append(&self.code.ops, &Op::Var);
        let code = Code::new(b, vec![at[root]]);
        if !code.real {
            return None;
        }
        code.interval(boxes)
    }

    /// 実数の式（文書 22 の D11。[`real_expression`]）としてコンパイルしたか: 途中で実数でない値になる点は値なし
    pub fn is_real_expression(&self) -> bool {
        self.code.strict
    }

    /// 区間演算が使える式か（定数がすべて実数で、関数が初等関数だけ。特殊関数・虚数の定数を使う式は使えない）
    pub fn supports_interval(&self) -> bool {
        self.code.real
    }

    /// 区間演算: `boxes[k]`（k 番目の変数の区間）の上で、式の値が入る区間（[`crate::interval`] を参照）。
    /// 区間演算が使えない式は、すぐ `Unknown` を返す
    /// 飾り付きの区間演算（計画 12 章の G1）: 箱の上の値の範囲と、「定義されていて連続か」などの飾り。
    /// 区間演算が使えない式（複素数・特殊関数）は、全部の実数で飾り Trv。
    /// [`Program::eval_interval`] が値の範囲を返す所では、同じ区間を返す（その上で、`mod` の箱・極の箱なども「何も言えない」以外の答えを返す）
    #[inline]
    pub fn eval_interval_dec(&self, boxes: &[Interval]) -> crate::interval::DecInterval {
        assert_eq!(boxes.len(), self.vars.len());
        if !self.code.real {
            return crate::interval::DecInterval::entire(crate::interval::Dec::Trv);
        }
        self.code.interval_dec(boxes)
    }

    pub fn eval_interval(&self, boxes: &[Interval]) -> Range {
        assert_eq!(boxes.len(), self.vars.len());
        if !self.code.real {
            return Range::Unknown;
        }
        match self.code.interval(boxes) {
            Some(i) => Range::Known(i),
            None => Range::Unknown,
        }
    }

    /// 実数だけの計算を使わない式にしたもの（テストで、結果を比べるのに使う）
    #[cfg(test)]
    fn complex_only(&self) -> Program {
        let mut p = self.clone();
        p.code.real = false;
        p.code.try_real = false;
        p
    }
}

impl Compiler<'_> {
    /// 点ごとの極限の節（`expand.rs` が作る。[`crate::pointwise::OP`]）: 中身と近づく先を、極限が使う座標の式にコンパイルして、
    /// 1 つの命令にする。座標でもパラメータでもない名前は、ほかの式と同じ誤り（「変数 'q' はここでは使えません」）
    fn pointwise(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<usize, String> {
        let [target, Expr::Num(side), Expr::Num(sequence), Expr::Num(start)] = args else {
            return Err("内部エラー: 点ごとの極限の形".into());
        };
        let mut names = Vec::new();
        target.collect_vars(&mut names);
        let mut inner = Vec::new();
        body.collect_vars(&mut inner);
        for n in inner {
            if n != var && !names.contains(&n) {
                names.push(n);
            }
        }
        // 座標は、この式の変数の順に並べる
        let mut coords: Vec<&str> = Vec::new();
        for name in &names {
            // パラメータは使ったパラメータに数え、変数でも定数でもない名前は誤り
            self.emit(&Expr::Var(name.clone()))?;
        }
        for v in self.vars {
            if names.iter().any(|n| n == v) {
                coords.push(v);
            }
        }
        // 極限の変数が座標と同じ名前（定義 g(t) = lim_{u→t} sin u に、外の極限の変数を入れた g(x + a)）なら、中身の変数を別の名前にする。
        // 中身の中では極限の変数が外の同じ名前を隠し、近づく先の同じ名前は外の変数（同じ名前のままだと、中身の変数が座標のほうに読まれる）
        let mut fresh = var.to_string();
        while coords.contains(&fresh.as_str()) || names.contains(&fresh) {
            fresh.push('#');
        }
        let renamed;
        let body = if fresh == var {
            body
        } else {
            renamed = body.substitute(&|n| (n == var).then(|| Expr::Var(fresh.clone())));
            &renamed
        };
        let aim = target;
        let target = Program::compile_with(target, &coords, self.params)?;
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        // 座標を使う入れ子の …（文書 19 の EL4。`expand.rs` の `nest_report`）: 文脈・種・前置きを、座標の後ろに穴・番号を並べた式にする。
        // 段の数が数なら（D13 の段 m）、その段で打ち切った値
        if let Expr::Op { op, args } = body {
            if op == crate::nest::OP {
                use crate::nest::{Nest, HOLE, INDEX};
                let [m, context, seed, prefix, _] = args.as_slice() else { return Err("内部エラー: 入れ子の形".into()) };
                let with = |more: &[&'static str]| -> Vec<&str> { coords.iter().copied().chain(more.iter().copied()).collect() };
                let step = Program::compile_with(context, &with(&[HOLE, INDEX]), self.params)?;
                let start = Program::compile_with(seed, &with(&[INDEX]), self.params)?;
                let outer = match prefix {
                    Expr::Var(v) if v == HOLE => None,
                    _ => Some(Program::compile_with(prefix, &with(&[HOLE]), self.params)?),
                };
                // 鍵: 展開した入れ子の式・座標の名前と、使ったパラメータの値（同じ式なら、詰めた境目を使い回す）
                let mut used: Vec<String> = [&step, &start].into_iter().chain(outer.as_ref()).flat_map(|p| p.used_params().to_vec()).collect();
                used.sort();
                used.dedup();
                let values: Vec<String> = used.iter().map(|n| format!("{n}={:?}", self.params.get(n))).collect();
                let key = format!("{args:?}|{coords:?}|{}", values.join(","));
                // 不動点の道（計画 docs/plan-bugfix.md の 2.4）の F'(T)
                let slope = crate::nest::slope(context, &with(&[HOLE, INDEX]), self.params);
                let nest = Nest::new(step, start, outer, context.uses_var(INDEX) || seed.uses_var(INDEX)).with_slope(slope);
                let stage = match m {
                    Expr::Num(m) => Some(*m),
                    _ => None,
                };
                let limit = crate::pointwise::PointwiseLimit::new_nest(nest, target, stage, key);
                return Ok(self.b.push(Op::Limit(Arc::new(limit), ids)));
            }
            // 座標を含む、項の多い有限の Σ・Π（BF17。`expand.rs` の `sum_or_prod`）: 項を、座標の後ろに添字を並べた式にして、点ごとに足す・掛ける
            if op == crate::pointwise::series::OP {
                let Some((sum, a, b, term)) = crate::pointwise::series::read_node(args) else { return Err("内部エラー: 項の多い Σ・Π の形".into()) };
                let with: Vec<&str> = coords.iter().copied().chain([fresh.as_str()]).collect();
                let prog = Program::compile_with(term, &with, self.params)?;
                // 鍵: 展開した項・座標の名前と、使ったパラメータの値（点ごとの途中の和を、続きの頼みで使う）
                let values: Vec<String> = prog.used_params().iter().map(|n| format!("{n}={:?}", self.params.get(n))).collect();
                let key = crate::timing::digest(&[&sum, &a, &b, term, &coords, &values]);
                let series = crate::pointwise::series::PointSeries::new(sum, a, b, prog, var, key);
                let limit = crate::pointwise::PointwiseLimit::new_series(series, target);
                return Ok(self.b.push(Op::Limit(Arc::new(limit), ids)));
            }
            // 範囲に座標の入る Σ・Π（文書 36 の RG3）: 端・約数を並べる数は [座標…]、条件と項は [座標…, 添字] の式にする
            if op == crate::pointwise::ranged::OP {
                let with: Vec<&str> = coords.iter().copied().chain([fresh.as_str()]).collect();
                let mut free = Vec::new();
                body.collect_vars(&mut free);
                let values: Vec<String> = free.iter().filter_map(|n| self.params.get(n).map(|v| format!("{n}={v:?}"))).collect();
                let compile = |e: &Expr, inner: bool| Program::compile_with(e, if inner { &with } else { &coords }, self.params);
                let sum = crate::pointwise::ranged::RangedSum::compile(args, coords.len(), &compile, &values.join(","))?;
                let limit = crate::pointwise::PointwiseLimit::new_ranged(sum, target);
                return Ok(self.b.push(Op::Limit(Arc::new(limit), ids)));
            }
            // 集合の上の Σ・Π で添字の組が多いもの（BF17。`expand.rs` の `set_sum`）: 項を、座標の後ろに添字の内部の名前を並べた式にする
            if op == crate::pointwise::series::SET_OP {
                let Some((sum, set, term, locals)) = crate::pointwise::series::read_set_node(args) else { return Err("内部エラー: 集合の上の Σ・Π の形".into()) };
                let Some(values) = crate::pointwise::series::index_set(set) else { return Err("内部エラー: 集合の上の Σ・Π の添字の並びが見つかりません".into()) };
                let with: Vec<&str> = coords.iter().copied().chain(locals.iter().copied()).collect();
                let prog = Program::compile_with(term, &with, self.params)?;
                let values_used: Vec<String> = prog.used_params().iter().map(|n| format!("{n}={:?}", self.params.get(n))).collect();
                let key = crate::timing::digest(&[&sum, &set, term, &coords, &values_used]);
                let series = crate::pointwise::series::PointSeries::over_set(sum, locals.len(), values, prog, var, key);
                let limit = crate::pointwise::PointwiseLimit::new_series(series, target);
                return Ok(self.b.push(Op::Limit(Arc::new(limit), ids)));
            }
            // 座標を含む ∞ の積（文書 19 の EL11。`expand.rs` の `pointwise_prod`）: 項と項の対数の式を、座標の後ろに添字を並べた式にする
            if op == crate::product::OP {
                let Some((a, term, log)) = crate::product::read_node(args) else { return Err("内部エラー: ∞ の積の形".into()) };
                let with: Vec<&str> = coords.iter().copied().chain([fresh.as_str()]).collect();
                let value = Program::compile_with(term, &with, self.params)?;
                let log = crate::product::compile_log(&log, &with, self.params);
                let product = crate::product::PointProduct::new(a, value, log, term.clone(), &fresh, &coords, self.params);
                let limit = crate::pointwise::PointwiseLimit::new_product(product, target);
                return Ok(self.b.push(Op::Limit(Arc::new(limit), ids)));
            }
        }
        let mut inner_vars = coords.clone();
        inner_vars.push(&fresh);
        let quotient = if *sequence == 0.0 { crate::pointwise::quotient::Quotient::new(body, &fresh, aim, &coords, self.params) } else { None };
        let body = Program::compile_with(body, &inner_vars, self.params)?;
        let limit = crate::pointwise::PointwiseLimit::new(body, target, *side as i8, *sequence != 0.0, *start).with_quotient(quotient);
        Ok(self.b.push(Op::Limit(Arc::new(limit), ids)))
    }

    /// 点ごとに積む積分の節（`expand.rs` が作る。[`crate::pointwise::integral::OP`]。#378）: 端は [座標…]、中身・変わり目のもとになる式は
    /// [座標…, 積分の変数] の式にして、1 つの命令にする。積分の変数は `#` で始まる名前なので、座標と重ならない
    fn pointwise_integral(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<usize, String> {
        use crate::pointwise::integral::{End, PointIntegral};
        // 3 つ目の引数は、複素数の積分の実部・虚部の印（丸めの程度の値を 0 にする）。2 なら複素平面の経路の積分
        let (lo, hi, part, path) = match args {
            [lo, hi] => (lo, hi, false, false),
            [lo, hi, Expr::Num(k)] => (lo, hi, true, *k == 2.0),
            _ => return Err("内部エラー: 点ごとに積む積分の形".into()),
        };
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        names.retain(|n| n != var);
        [lo, hi].iter().for_each(|e| e.collect_vars(&mut names));
        for name in &names {
            self.emit(&Expr::Var(name.clone()))?;
        }
        let coords: Vec<&str> = self.vars.iter().copied().filter(|v| names.iter().any(|n| n == v)).collect();
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        let mut inner = coords.clone();
        inner.push(var);
        let end = |e: &Expr| match e.infinity_sign() {
            Some(s) => Ok(End::Infinite(f64::from(s) * f64::INFINITY)),
            None => Program::compile_with(e, &coords, self.params).map(End::At),
        };
        let mut parts = Vec::new();
        crate::breakpoints::collect(body, var, &mut parts);
        let integral = PointIntegral {
            lo: end(lo)?,
            hi: end(hi)?,
            part,
            path,
            body: Program::compile_with(body, &inner, self.params)?,
            whole: match body {
                Expr::Call(Func::Re | Func::Im, g) if part && g.len() == 1 => Program::compile_with(&Expr::Call(Func::Abs, g.clone()), &inner, self.params).ok(),
                _ => None,
            },
            parts: parts.iter().map(|(g, k)| Ok((Program::compile_with(g, &inner, self.params)?, *k))).collect::<Result<_, String>>()?,
            peaks: crate::breakpoints::quadratic_peaks(body, var, self.params)
                .into_iter()
                .filter_map(|p| Some((Program::compile_with(&p.center, &coords, self.params).ok()?, p.width)))
                .collect(),
        };
        let target = Program::compile_with(&Expr::Num(0.0), &coords, self.params)?;
        let limit = crate::pointwise::PointwiseLimit::new_integral(integral, target);
        Ok(self.b.push(Op::Limit(Arc::new(limit), ids)))
    }

    /// 点ごとの多変数の極限の節（`expand.rs` が作る。[`crate::pointwise::OP_MULTI`]。文書 2 の X0・X7 の 5）: 中身は [座標…, 極限の変数…]、
    /// 近づく先は変数ごとに [座標…] の式にして、1 つの命令にする。極限の変数は `#` で始まる名前なので、座標と重ならない
    fn pointwise_multi(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<usize, String> {
        let (locals, body) = crate::parser::unroll_mlim(var, body);
        let mut names = Vec::new();
        for t in args {
            t.collect_vars(&mut names);
        }
        let mut inner = Vec::new();
        body.collect_vars(&mut inner);
        for n in inner {
            if !locals.contains(&n) && !names.contains(&n) {
                names.push(n);
            }
        }
        for name in &names {
            self.emit(&Expr::Var(name.clone()))?;
        }
        let coords: Vec<&str> = self.vars.iter().copied().filter(|v| names.iter().any(|n| n == v)).collect();
        let targets = args.iter().map(|t| Program::compile_with(t, &coords, self.params)).collect::<Result<Vec<_>, _>>()?;
        let mut inner_vars = coords.clone();
        inner_vars.extend(locals.iter().map(String::as_str));
        let body = Program::compile_with(body, &inner_vars, self.params)?;
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        let limit = crate::pointwise::PointwiseLimit::new_multi(body, targets);
        Ok(self.b.push(Op::Limit(Arc::new(limit), ids)))
    }

    /// 範囲で動かす文字についての最小の節（[`crate::sweep::OP`]。`[lo, hi, n, 正確か]`）: 中身を、使う座標と動かす文字の式にコンパイルして、
    /// 1 つの命令にする。座標でもパラメータでもない名前は、ほかの式と同じ誤り
    fn sweep(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<usize, String> {
        let [Expr::Num(lo), Expr::Num(hi), Expr::Num(n), Expr::Num(exact)] = args else {
            return Err("内部エラー: 範囲で動かす文字の最小の形".into());
        };
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        names.retain(|n| n != var);
        for name in &names {
            self.emit(&Expr::Var(name.clone()))?;
        }
        let coords: Vec<&str> = self.vars.iter().copied().filter(|v| names.iter().any(|n| n == v) && *v != var).collect();
        let op = crate::sweep::SweepMin::compile(body, &coords, var, self.params, (*lo, *hi), *n as usize, *exact == 1.0)?.with_last(*exact == crate::sweep::LAST);
        // 中身で使ったパラメータ（スライダー）も、この式で使ったものに数える（値が変われば計算し直す）
        for name in op.used_params() {
            if !self.used_params.contains(name) {
                self.used_params.push(name.clone());
            }
        }
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        Ok(self.b.push(Op::Sweep(Arc::new(Fold::Min(op)), ids)))
    }

    /// 漸化式の番号を進める節（[`crate::orbit::OP`]）: 使う座標を引数にした 1 つの命令にする
    fn orbit(&mut self, e: &Expr, args: &[Expr], body: &Expr) -> Result<usize, String> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        for name in &names {
            self.emit(&Expr::Var(name.clone()))?;
        }
        let coords: Vec<&str> = self.vars.iter().copied().filter(|v| names.iter().any(|n| n == v)).collect();
        let op = crate::orbit::Orbit::compile(args, body, &coords, self.params)?;
        for name in op.used_params() {
            if !self.used_params.contains(name) {
                self.used_params.push(name.clone());
            }
        }
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        Ok(self.b.push(Op::Sweep(Arc::new(Fold::Orbit(op)), ids)))
    }

    /// 式で解けない写像の値の節（[`crate::relation::implicit::OP`]。`[y の下の端, 上の端]`）: 中身 g を、使う座標と束縛する y の式に
    /// コンパイルして、1 つの命令にする。同じ節は同じ命令にする
    fn implicit_root(&mut self, e: &Expr, var: &str, args: &[Expr], body: &Expr) -> Result<usize, String> {
        if let Some(&(_, k)) = self.roots.iter().find(|(x, _)| x == e) {
            return Ok(k);
        }
        let [Expr::Num(lo), Expr::Num(hi)] = args else {
            return Err("内部エラー: 式で解けない写像の値の形".into());
        };
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        names.retain(|n| n != var);
        for name in &names {
            self.emit(&Expr::Var(name.clone()))?;
        }
        let coords: Vec<&str> = self.vars.iter().copied().filter(|v| names.iter().any(|n| n == v) && *v != var).collect();
        let op = crate::relation::implicit::ImplicitRoot::compile(body, &coords, var, self.params, (*lo, *hi))?;
        for name in op.used_params() {
            if !self.used_params.contains(name) {
                self.used_params.push(name.clone());
            }
        }
        let ids: Vec<usize> = coords.iter().map(|c| self.emit(&Expr::Var((*c).to_string()))).collect::<Result<_, _>>()?;
        let k = self.b.push(Op::Root(Arc::new(op), ids));
        self.roots.push((e.clone(), k));
        Ok(k)
    }

    fn emit(&mut self, e: &Expr) -> Result<usize, String> {
        Ok(match e {
            Expr::Num(n) => self.b.push(Op::Const(C::new(*n, 0.0))),
            Expr::Const(c) => self.b.push(Op::Const(match c {
                Constant::Pi => C::new(PI, 0.0),
                Constant::EulerGamma => C::new(0.577_215_664_901_532_9, 0.0),
                Constant::Catalan => C::new(0.915_965_594_177_219, 0.0),
                Constant::E => C::new(E, 0.0),
                Constant::I => C::new(0.0, 1.0),
            })),
            Expr::Var(name) => {
                if let Some(&id) = name.strip_prefix("#bit").and_then(|k| self.bits.get(k.parse::<usize>().ok()?)) {
                    return Ok(id);
                }
                if let Some(k) = self.vars.iter().position(|v| v == name) {
                    self.b.push(Op::Var(k))
                } else if let Some(&c) = self.params.get(name) {
                    if !self.used_params.contains(name) {
                        self.used_params.push(name.clone());
                    }
                    self.b.push(Op::Const(c))
                } else {
                    // この文言は画面側で「スライダーを追加」ボタンを出すのに使っている（変えるときは注意）。
                    // ほかの決めていない名前は、コンパイルの外で式をたどって集める（[`note_unknown`]）
                    self.unknown = Some(name.clone());
                    return Err(if self.vars.is_empty() {
                        format!("変数 '{name}' はここでは使えません（この式では変数を使えません）")
                    } else {
                        format!("変数 '{name}' はここでは使えません（使える変数: {}）", self.vars.join(", "))
                    });
                }
            }
            Expr::Neg(a) => {
                let a = self.emit(a)?;
                self.b.push(Op::Neg(a))
            }
            Expr::Bin(o, a, b) => {
                let a = self.emit(a)?;
                let b = self.emit(b)?;
                self.b.push(Op::Bin(*o, a, b))
            }
            // n 乗根: 複素数の式では主値 x^(1/n)（前と同じ値）。実数の立方根 cbrt(x) は surd(x, 3)
            Expr::Call(Func::Surd, args) if args.len() == 2 && self.principal_roots => {
                let x = self.emit(&args[0])?;
                let n = self.emit(&args[1])?;
                let one = self.b.push(Op::Const(C::new(1.0, 0.0)));
                let e = self.b.push(Op::Bin(BinOp::Div, one, n));
                self.b.push(Op::Bin(BinOp::Pow, x, e))
            }
            Expr::Call(Func::Cbrt, args) if args.len() == 1 => {
                return self.emit(&Expr::Call(Func::Surd, vec![args[0].clone(), Expr::Num(3.0)]));
            }
            // ヘヴィサイド関数は (1 + sign u)/2、デルタ関数は 0/sign u（u ≠ 0 で 0、u = 0 で NaN）に直す。
            // 区間の計算・GPU・段差の枝・連続性の印は sign のものをそのまま使う
            Expr::Call(Func::Heaviside, args) if args.len() == 1 => {
                let sg = self.emit(&Expr::Call(Func::Sign, vec![args[0].clone()]))?;
                let half = self.b.push(Op::Const(C::new(0.5, 0.0)));
                let h = self.b.push(Op::Bin(BinOp::Mul, half, sg));
                self.b.push(Op::Bin(BinOp::Add, half, h))
            }
            Expr::Call(Func::Dirac, args) if args.len() == 1 => {
                let sg = self.emit(&Expr::Call(Func::Sign, vec![args[0].clone()]))?;
                let zero = self.b.push(Op::Const(C::new(0.0, 0.0)));
                self.b.push(Op::Bin(BinOp::Div, zero, sg))
            }
            // 値としての ∧・∨・⊕・¬（文書 32 の BA1）は、今ある命令だけに直す（区間の計算・GPU もそのまま使う）
            Expr::Call(f, args) if crate::value_logic::is_op(*f) => {
                // 直した式は引数を何度も書くので、深く重ねた演算は、引数を先に 1 回だけ計算する（書いたまま直すと、1 段ごとに何倍にもなる）
                if !crate::value_logic::nested(args, 4) {
                    return self.emit(&crate::value_logic::lowered(*f, args));
                }
                let mut names = Vec::with_capacity(args.len());
                for a in args {
                    let id = self.emit(a)?;
                    names.push(Expr::Var(format!("#bit{}", self.bits.len())));
                    self.bits.push(id);
                }
                return self.emit(&crate::value_logic::lowered(*f, &names));
            }
            Expr::Call(f, args) => {
                let mut ids = Vec::with_capacity(args.len());
                for a in args {
                    ids.push(self.emit(a)?);
                }
                match ids.as_slice() {
                    [a] => self.b.push(Op::Call1(*f, *a)),
                    [a, b] => self.b.push(Op::Call2(*f, *a, *b)),
                    _ => self.b.push(Op::CallN(*f, ids)),
                }
            }
            Expr::Binder { op, var, args, body } if op == crate::pointwise::OP => return self.pointwise(var, args, body),
            Expr::Binder { op, var, args, body } if op == crate::pointwise::OP_MULTI => return self.pointwise_multi(var, args, body),
            Expr::Binder { op, var, args, body } if op == crate::pointwise::integral::OP => return self.pointwise_integral(var, args, body),
            Expr::Binder { op, var, args, body } if op == crate::sweep::OP => return self.sweep(var, args, body),
            Expr::Binder { op, args, body, .. } if op == crate::orbit::OP => return self.orbit(e, args, body),
            Expr::Binder { op, var, args, body } if op == crate::relation::implicit::OP => return self.implicit_root(e, var, args, body),
            Expr::Tuple(_) => return Err("組 (a, b, c) は式の中では使えません".into()),
            Expr::List(..) => {
                return Err("リスト [a, b] は、今は媒介変数表示 ( … ) の中でだけ使えます".into())
            }
            Expr::Text(_) => return Err(crate::expand::TEXT_HERE.into()),
            Expr::Matrix { .. } => return Err("行列は、点の座標や数の式の中では使えません（行列の集合は {行列 ∣ 条件} だけの行に書いてください）".into()),
            Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } | Expr::Index { .. } | Expr::Prime { .. } | Expr::Cond(_) => {
                return Err("内部エラー: 展開されていない式があります".into())
            }
        })
    }
}

/// いくつかの式（媒介変数表示の成分。変数は共通）を、1つの命令列にまとめたもの。
/// 成分どうしで同じ計算（`sin(u)` など）を共有するので、成分ごとに計算するより速い
#[derive(Debug, Clone)]
pub struct ProgramSet {
    code: Code,
    /// 変数の数
    nvars: usize,
}

impl ProgramSet {
    /// `progs`（変数の並びが同じ式）を1つにまとめる。実数の式の印（D11）は、全部の式が実数の式のときだけ
    /// （i を書いた成分がある組は複素数の式。命令を成分どうしで共有するので、成分ごとには分けない）
    pub fn new(progs: &[Program]) -> ProgramSet {
        let mut b = Builder { strict: !progs.is_empty() && progs.iter().all(|p| p.code.strict), ..Builder::default() };
        let outs = progs.iter().map(|p| b.append_code(&p.code, &Op::Var)[p.code.outs[0]]).collect();
        ProgramSet { code: Code::new(b, outs), nvars: progs.first().map_or(0, |p| p.vars.len()) }
    }

    /// 式の数（点の次元）
    pub fn len(&self) -> usize {
        self.code.outs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.code.outs.is_empty()
    }

    /// いくつかの変数を値に固定した式にする（`fixed` は (変数の番号, 値)）。
    /// 固定した変数だけで決まる部分は、ここで計算して定数にする
    pub fn bind(&self, fixed: &[(usize, f64)]) -> ProgramSet {
        let mut b = Builder::like(&self.code);
        let at = b.append_code(&self.code, &|k| match fixed.iter().find(|(v, _)| *v == k) {
            Some(&(_, x)) => Op::Const(C::new(x, 0.0)),
            None => Op::Var(k),
        });
        let outs = self.code.outs.iter().map(|&o| at[o]).collect();
        ProgramSet { code: Code::new(b, outs), nvars: self.nvars }
    }

    /// 1 点だけ計算して `out`（`len()` 個）に書く（常微分方程式の右辺のように、1 点ずつ何十万回も呼ぶ所。ポアンカレ断面）。
    /// 実数だけで計算できれば、作業領域 `regs`（呼び出しをまたいで使い回す）で直に計算する（時間の記録・作業領域の出し入れをしない分だけ速い）。
    /// そうでなければ [`ProgramSet::eval_points`] と同じ。値は [`ProgramSet::eval_points`] と同じ
    pub fn eval_point(&self, vars: &[f64], regs: &mut Vec<f64>, out: &mut [f64]) {
        assert_eq!(vars.len(), self.nvars);
        // 変数が少なければ、列の並びを確保しない
        let (mut few, many) = ([&[] as &[f64]; 8], if vars.len() > 8 { vars.chunks(1).collect() } else { Vec::new() });
        few.iter_mut().zip(vars.chunks(1)).for_each(|(f, v)| *f = v);
        let inputs = few.get(..vars.len()).unwrap_or(&many);
        if self.code.try_real {
            let m = self.code.ops.len();
            if regs.len() != m {
                regs.clear();
                regs.extend(self.code.ops.iter().map(|op| if let Op::Const(c) = op { c.re } else { 0.0 }));
            }
            if self.code.chunk_real(inputs, 0, 1, 1, regs, &mut Mixed::default()) {
                for (d, &o) in out.iter_mut().zip(&self.code.outs) {
                    *d = regs[o];
                }
                return;
            }
        }
        let mut v = Vec::with_capacity(out.len());
        self.eval_points(inputs, 1, &mut v);
        out.copy_from_slice(&v);
    }

    /// `n` 個の点で計算して、点ごとに成分を並べたもの（点ごとに `len()` 個）を `out` の後ろに足す。
    /// 実数にならない成分は NaN。`inputs[k]` は k 番目の変数の値の列（固定した変数の列は空でよい）
    pub fn eval_points(&self, inputs: &[&[f64]], n: usize, out: &mut Vec<f64>) {
        assert_eq!(inputs.len(), self.nvars);
        let d = self.len();
        let base = out.len();
        out.resize(base + n * d, 0.0);
        struct Points<'a> {
            pts: &'a mut [f64],
            d: usize,
        }
        impl Sink for Points<'_> {
            fn real(&mut self, out: usize, start: usize, vals: &[f64]) {
                for (k, v) in vals.iter().enumerate() {
                    self.pts[(start + k) * self.d + out] = *v;
                }
            }
            fn complex(&mut self, out: usize, start: usize, vals: &[C]) {
                for (k, v) in vals.iter().enumerate() {
                    self.pts[(start + k) * self.d + out] = as_real(*v);
                }
            }
        }
        self.code.run(inputs, n, &mut Points { pts: &mut out[base..], d });
    }
}

#[inline]
fn binop(o: BinOp, a: C, b: C) -> C {
    match o {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div => div(a, b),
        BinOp::Pow => pow(a, b),
    }
}

/// 複素数の割り算。ふつうは (ac + bd + i(bc − ad)) / (c² + d²) のまま（今までと同じ値）。
/// 割る数の絶対値が 10¹⁵⁴ ほどを超えると c² + d² が桁あふれして、答えが有限なのに 0 や NaN になる
/// （gamma(160) / gamma(159) が「実数の値になりません」になっていた）ので、そのときだけ Smith の方法で計算し直す。
/// 割る数が 0 でない実数なら、実部・虚部をそれぞれ割る（実数の割り算と同じ値。式の (ac + bd) / c² は t / 2π を 1 ulp ずらし、
/// 端で $\sqrt{1 - t/2\pi}$ の中身の打ち消し合いが 10⁻⁶ の相対誤差になって、積分の誤差が目標に届かなかった。#257）
pub(crate) fn div(a: C, b: C) -> C {
    if b.im == 0.0 && b.re != 0.0 {
        return C::new(a.re / b.re, a.im / b.re);
    }
    // c²+d² が非正規数になると、商が有限でも有効桁を失う。極端な範囲は先に
    // 2 の累乗でそろえる。Smith の分母 c+d(d/c) 自体があふれる場合も含む。
    let scale = b.re.abs().max(b.im.abs());
    if (scale < 1e-150 || scale > 1e150) && scale > 0.0 && scale.is_finite() {
        let factor = if scale < 1e-150 { 2.0f64.powi(600) } else { 0.25 };
        let scaled = a * factor;
        if scaled.re.is_finite() && scaled.im.is_finite() {
            return smith_div(scaled, b * factor);
        }
    }
    let q = a / b;
    if q.re.is_finite() && q.im.is_finite() && q != C::new(0.0, 0.0) {
        return q;
    }
    let finite = |z: C| z.re.is_finite() && z.im.is_finite();
    if !finite(a) || !finite(b) || b == C::new(0.0, 0.0) || a == C::new(0.0, 0.0) {
        return q;
    }
    if a.re.abs().max(a.im.abs()) > f64::MAX / 2.0 {
        return smith_div(a * 0.5, b * 0.5);
    }
    smith_div(a, b)
}

fn smith_div(a: C, b: C) -> C {
    if b.re.abs() >= b.im.abs() {
        let r = b.im / b.re;
        let den = b.re + b.im * r;
        C::new((a.re + a.im * r) / den, (a.im - a.re * r) / den)
    } else {
        let r = b.re / b.im;
        let den = b.re * r + b.im;
        C::new((a.re * r + a.im) / den, (a.im * r - a.re) / den)
    }
}

/// 累乗 [`pow`]（n 乗根の主値 [`crate::functions::surd`] が使う）
pub(crate) fn pow_c(a: C, b: C) -> C {
    pow(a, b)
}

/// 累乗。整数乗や「正の実数の実数乗」は専用の計算にして、誤差と虚部のゴミを防ぐ。
fn pow(a: C, b: C) -> C {
    if b.im == 0.0 {
        if b.re.fract() == 0.0 && b.re.abs() <= 1024.0 {
            return a.powi(b.re as i32);
        }
        if a.im == 0.0 && b.re.fract() == 0.0 {
            return C::new(real_integer_pow(a.re, b.re), 0.0);
        }
        if a.im == 0.0 && a.re >= 0.0 {
            return C::new(a.re.powf(b.re), 0.0);
        }
    }
    if a == C::new(0.0, 0.0) {
        return if b.re > 0.0 { a } else { C::new(f64::NAN, f64::NAN) };
    }
    // 底の虚部の −0 は +0 にそろえる（(−8)^(1/3) が切れ目の下側の 1 − 1.73i にならないように。[`Func::call`] と同じ）
    let a = C::new(a.re, a.im + 0.0);
    // z^{2^n} の n → ∞: 指数か、指数×偏角が ∞ にあふれても、|z| < 1 なら 0（検算 q11）
    if b.im == 0.0 && b.re.abs() > 1e307 && !(b.re * a.arg()).is_finite() && a.norm() != 1.0 && (a.norm() < 1.0) == (b.re > 0.0) {
        return C::new(0.0, 0.0);
    }
    let r = a.powc(b);
    // 絶対値がとても小さい本物の複素数（(-0.25)^15.5 ≈ 4.7e-10 · e^{15.5πi} など）は、虚部が as_real の
    // 「無視できる」幅（1e-9）に収まってしまい、実数の ±0 とみなされる。偏角で符号が入れ替わるので、
    // x^(1/(x y z)) = 0 の x < 0 側にありもしない面の破片ができていた。虚部が誤差でない（実部に比べて大きい）のに
    // 小さすぎて見分けられないものは「定義されない」にする
    // （複素数の底は色分けの表示で原点の近くが消えないよう、対象にしない）
    if a.im == 0.0 && b.im == 0.0 && r.im.abs() <= 1e-9 && r.im.abs() > 1e-9 * r.re.abs() {
        return C::new(f64::NAN, f64::NAN);
    }
    r
}

/// 大きい整数の指数でも、負の実数の底は偏角を経由せず偶奇で符号を決める。
fn real_integer_pow(base: f64, exponent: f64) -> f64 {
    if exponent.abs() <= 1024.0 {
        return base.powi(exponent as i32);
    }
    let magnitude = base.abs().powf(exponent);
    if base.is_sign_negative() && exponent % 2.0 != 0.0 { -magnitude } else { magnitude }
}

/// 複素数の結果を実数として扱う。虚部が無視できないほど大きければ「定義されない」(NaN)。
pub fn as_real(z: C) -> f64 {
    if z.im.abs() <= 1e-9 * z.re.abs().max(1.0) {
        z.re
    } else {
        f64::NAN
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn may_crease_only_for_kinks() {
        let p = |src: &str| Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap().may_crease();
        for src in ["sin(x) sin(y) sin(z) - 0.001", "x^2 + y^2 - z^2", "mod(x y, z) - z/2", "floor(x) + floor(y) + z", "1/(x y) - z"] {
            assert!(!p(src), "{src}");
        }
        for src in ["max(abs(x), abs(y), abs(z)) - 1", "abs(x) + abs(y) + abs(z) - 6", "min(x y, z) - mod(x, 2)", "x^(2/3) + y^(2/3) + z^(2/3) - 4", "sqrt(x^2 + y^2) - z", "x^y - z"] {
            assert!(p(src), "{src}");
        }
    }

    fn eval_xy(src: &str, x: f64, y: f64) -> C {
        let p = Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[x], &[y]], &mut out);
        out[0]
    }

    #[test]
    fn frozen_matches_plain() {
        // 点ごとの枝の番号を渡して固定した式（なめらかな続き）の値が、その点ではふつうの計算と一致する
        let srcs = [
            "floor(x) + floor(y) + z - mod(x y, 3)",
            "mod(x y, z) - 1",
            "round(x z) / 3 + ceil(y - z) - x",
            "sign(sin(x) y) z + floor(x + y) - mod(z, x y)",
            "mod(floor(x) + round(y), 3) + ceil(z) sign(x - y) - z",
        ];
        // 決まった乱数（線形合同法）
        let mut seed: u64 = 12345;
        let mut rnd = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 11) as f64 / (1u64 << 53) as f64) * 20.0 - 10.0
        };
        let (xs, ys, zs): (Vec<f64>, Vec<f64>, Vec<f64>) = (0..1000).map(|_| (rnd(), rnd(), rnd())).fold(
            (Vec::new(), Vec::new(), Vec::new()),
            |(mut a, mut b, mut c), (x, y, z)| {
                a.push(x);
                b.push(y);
                c.push(z);
                (a, b, c)
            },
        );
        for src in srcs {
            let p = Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap();
            let k = p.branch_sites();
            assert!(k > 0, "{src}");
            let mut plain = vec![C::new(0.0, 0.0); 1000];
            p.eval_batch(&[&xs, &ys, &zs], &mut plain);
            let br = p.eval_branches(&[&xs, &ys, &zs], 1000);
            for i in 0..1000 {
                let f = p.frozen(&br[i * k..(i + 1) * k]);
                let mut out = [C::new(0.0, 0.0)];
                f.eval_batch(&[&xs[i..i + 1], &ys[i..i + 1], &zs[i..i + 1]], &mut out);
                let (a, b) = (plain[i].re, out[0].re);
                assert!((a - b).abs() <= 1e-9 * (1.0 + a.abs()), "{src} の点 {i}: {a} と {b}");
            }
        }
        // 段差の元が無い式・複素数の式は 0
        assert_eq!(Program::compile(&parse("x^2 + y^2 - z").unwrap(), &["x", "y", "z"]).unwrap().branch_sites(), 0);
        assert_eq!(Program::compile(&parse("floor(x) + i").unwrap(), &["x", "y", "z"]).unwrap().branch_sites(), 0);
    }

    #[test]
    fn basic() {
        assert_eq!(eval_xy("x^2 + y", 3.0, 1.0), C::new(10.0, 0.0));
        assert_eq!(eval_xy("2xy", 3.0, 4.0), C::new(24.0, 0.0));
        assert!((eval_xy("sin(pi/2)", 0.0, 0.0).re - 1.0).abs() < 1e-15);
    }

    #[test]
    fn complex_division_extreme_scales() {
        for v in [f64::from_bits(1), 1e-160, 1e160, f64::MAX] {
            let z = C::new(v, v);
            assert_eq!(div(z, z), C::new(1.0, 0.0));
            assert_eq!(div(z.conj(), z), C::new(0.0, -1.0));
        }
        let q = div(C::new(1e-150, 0.0), C::new(1e151, 1e151));
        assert!((q.re / 5e-302 - 1.0).abs() < 1e-15 && q.im == -q.re);
        assert_eq!(div(C::new(f64::MAX, f64::MAX), C::new(1.0, 1.0)), C::new(f64::MAX, 0.0));
    }

    #[test]
    fn complex_values() {
        // i^2 = -1
        assert_eq!(eval_xy("i^2", 0.0, 0.0), C::new(-1.0, 0.0));
        // sqrt(-4) = 2i → 実数としては定義されない（i のある式。i の無い実数の式は、途中の値も実数でない所は値なし。文書 22 の D11）
        let z = eval_xy("sqrt(x+0i)", -4.0, 0.0);
        assert!((z - C::new(0.0, 2.0)).norm() < 1e-12);
        assert!(as_real(z).is_nan());
        assert!(eval_xy("sqrt(x)", -4.0, 0.0).re.is_nan());
        // (-2)^2 = 4（虚部のゴミが出ない）
        assert_eq!(eval_xy("x^2", -2.0, 0.0), C::new(4.0, 0.0));
        // 負の数の実数乗で絶対値がとても小さいものも、実数の 0 とはみなさない
        assert!(as_real(eval_xy("x^15.5", -0.25, 0.0)).is_nan());
        assert!(as_real(eval_xy("x^(1/y)", -0.25, 0.07)).is_nan());
    }

    #[test]
    fn many_points() {
        // CHUNK をまたぐ長さでも正しく計算できるか
        let n = 1000;
        let xs: Vec<f64> = (0..n).map(|k| k as f64).collect();
        let ys = vec![1.0; n];
        let p = Program::compile(&parse("x + y").unwrap(), &["x", "y"]).unwrap();
        let mut out = vec![C::new(0.0, 0.0); n];
        p.eval_batch(&[&xs, &ys], &mut out);
        for (k, v) in out.iter().enumerate() {
            assert_eq!(v.re, k as f64 + 1.0);
        }
    }

    #[test]
    fn new_functions() {
        assert_eq!(eval_xy("mod(x, 3)", 7.0, 0.0), C::new(1.0, 0.0));
        assert_eq!(eval_xy("nCr(x, y)", 5.0, 2.0), C::new(10.0, 0.0));
        assert_eq!(eval_xy("nPr(5, 2) + floor(x)", 1.7, 0.0), C::new(21.0, 0.0));
        assert_eq!(eval_xy("max(x, y) - min(x, y)", 1.0, 4.0), C::new(3.0, 0.0));
        // 階乗
        assert!((eval_xy("x!", 5.0, 0.0).re - 120.0).abs() < 1e-9);
        assert!((eval_xy("3!^2", 0.0, 0.0).re - 36.0).abs() < 1e-9);
        assert!((eval_xy("-x!", 3.0, 0.0).re + 6.0).abs() < 1e-9);
    }

    #[test]
    fn params_are_constants() {
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(2.0, 0.0));
        ps.insert("b".into(), C::new(0.0, 1.0));
        let p = Program::compile_with(&parse("a x + b").unwrap(), &["x"], &ps).unwrap();
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[3.0]], &mut out);
        assert_eq!(out[0], C::new(6.0, 1.0));
        assert_eq!(p.used_params(), &["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn special_functions_in_expressions() {
        let v = |src: &str| eval_xy(src, 2.0, 0.0);
        assert!((v("zeta(x)").re - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-12);
        assert!((v("erf(0)").re).abs() < 1e-15);
        assert!((v("beta(x, 3)").re - 1.0 / 12.0).abs() < 1e-12);
        assert!((v("besselJ(0, 1)").re - 0.765_197_686_557_966_6).abs() < 1e-12);
        assert!((v("psi(1)").re + 0.577_215_664_901_532_9).abs() < 1e-12);
        assert!((v("arcsinh(sinh(x))").re - 2.0).abs() < 1e-12);
        assert!((v("cot(x) tan(x)").re - 1.0).abs() < 1e-12);
    }

    #[test]
    fn unknown_variable() {
        assert!(Program::compile(&parse("x + a").unwrap(), &["x", "y"]).is_err());
    }

    /// 実数だけの計算は、複素数での計算と同じ結果になる（実数に収まらない所は複素数で計算し直す）
    #[test]
    fn real_path_matches_complex() {
        let sources = [
            "x^2 + y^2 - 1",
            "sin(x) cos(y) + sin(x)",
            "sqrt(1 - x^2 - y^2)",
            "ln(x) + log(y)",
            "x^y",
            "x^(1/3) + y^-2",
            "1 / (x y)",
            "tan(x) + sec(y) + csc(x) + cot(y)",
            "arcsin(x) + arccos(y) + arctan(x y)",
            "sinh(x) + cosh(y) tanh(x) + arcsinh(x) + arccosh(y) + arctanh(x)",
            "exp(x) / (1 + exp(-y))",
            "abs(x) + floor(y) + ceil(x) + round(y) + sign(x)",
            "mod(x, y) + min(x, y) max(x, y)",
            "sinc(x) + Re(x) + Im(y) + conj(x)",
            "exp(900 x)",
            "x! + gamma(y)",
            "(x + i y)^2",
            "sqrt(x) sqrt(x)",
        ];
        // 0・負の数・定義域の境目・格子の点にちょうど乗る値を含める
        let vals = [-3.0, -1.0, -0.5, 0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 7.3];
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for &x in &vals {
            for &y in &vals {
                xs.push(x);
                ys.push(y);
            }
        }
        // CHUNK をまたぐ長さにする（途中の CHUNK だけが複素数になる場合も確かめる）
        let (xs, ys) = (xs.repeat(7), ys.repeat(7));
        for src in sources {
            let p = Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
            let mut fast = vec![C::new(0.0, 0.0); xs.len()];
            let mut slow = fast.clone();
            p.eval_batch(&[&xs, &ys], &mut fast);
            p.complex_only().eval_batch(&[&xs, &ys], &mut slow);
            for k in 0..xs.len() {
                let (a, b) = (fast[k], slow[k]);
                let same = |u: f64, v: f64| (u.is_nan() && v.is_nan()) || u == v || (u - v).abs() <= 1e-9 * v.abs().max(1.0);
                assert!(same(a.re, b.re) && same(a.im, b.im), "{src} at ({}, {}): {a} vs {b}", xs[k], ys[k]);
            }
        }
        // 初等関数だけの式は実数で、特殊関数・虚数単位を含む式は複素数で計算する
        let real = |src: &str| Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap().code.real;
        assert!(real("sin(x) sqrt(y) + 2^x"));
        assert!(!real("gamma(x)") && !real("x + i y") && !real("arg(x)"));
    }

    #[test]
    fn shared_and_folded() {
        let prog = |src: &str| Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
        // sin(x) は1回だけ計算する: x, sin, y, cos, *, + の6個
        assert_eq!(prog("sin(x) cos(y) + sin(x)").code.ops.len(), 6);
        // 定数だけの部分は畳み込んで、元の定数は捨てる: x, 2π, * の3個
        assert_eq!(prog("2 pi x").code.ops.len(), 3);

        // 成分どうしでも共有する: (cos x cos y, sin x cos y) の cos y は1つ
        let set = ProgramSet::new(&[prog("cos(x) cos(y)"), prog("sin(x) cos(y)"), prog("sin(y)")]);
        assert_eq!(set.len(), 3);
        assert_eq!(set.code.ops.len(), 8); // x, cos x, y, cos y, *, sin x, *, sin y
        let mut pts = Vec::new();
        set.eval_points(&[&[0.0, 1.0], &[0.5, 2.0]], 2, &mut pts);
        assert_eq!(pts.len(), 6);
        assert!((pts[3] - 1f64.cos() * 2f64.cos()).abs() < 1e-15 && (pts[5] - 2f64.sin()).abs() < 1e-15);

        // y を固定すると、y だけで決まる部分が定数になる。固定した変数の列は空でよい
        let bound = set.bind(&[(1, 2.0)]);
        assert_eq!(bound.code.ops.len(), 7); // x, cos x, 定数 cos 2, *, sin x, *, 定数 sin 2
        let mut q = Vec::new();
        bound.eval_points(&[&[1.0], &[]], 1, &mut q);
        assert_eq!(q, pts[3..].to_vec());
        // 全部固定すると定数だけになる
        let all = set.bind(&[(0, 1.0), (1, 2.0)]);
        let mut q = Vec::new();
        all.eval_points(&[&[], &[]], 3, &mut q);
        assert_eq!(q, pts[3..].repeat(3));
    }
}
