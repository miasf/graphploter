//! JIT の試作（`docs/plan-performance.md` の Q5）。実数の道で扱える命令だけの命令列を、
//! 「1 点ずつ、全部の命令をまとめて計算する」1 つの WASM の関数にして、JS（`core/js/jit.js`）に組み立てさせて呼ぶ。
//! 1 回の呼び出しで全部の点を CHUNK（256 点）ずつ計算し、CHUNK ごとに「計算し直しが要るか」の印を返す（JS を通る呼び出しを 1 回にする）。
//!
//! 試作なので、機能 `jit` を立てた `wasm32` のビルド（`tools/wasm-bench` の JIT の列）だけにある。画面の WASM（`plot`）からは使わない。
//!
//! 結果は命令列の解釈（[`Code::chunk_real`]）とビットまで同じにする（計画の 2.2）:
//! - 四則・`Neg`・`abs`・`sqrt`・`floor`・`ceil` は WASM の命令 1 つ（IEEE の丸めは解釈と同じ。FMA・足し算の順序の入れ替えはしない）。
//!   2〜4 乗は解釈と同じ順番の掛け算、それ以外の整数乗・`sin` などの関数は、**計算エンジンから書き出した Rust の関数**（`jit_sin` など。
//!   解釈と同じ libm）を import して呼ぶ（JavaScript の `Math.sin` は使わない）
//! - 解釈の `map1_memo`（引数のビット → 値の 64 個の表）と同じ表を、呼び出しの所ごとに持つ（同じ引数なら同じ値なので、結果は変わらない）
//! - CHUNK の中で、どこかの命令の値が有限でない・関数の使える範囲の外（`sqrt` の中が負など）なら、その CHUNK に印を付けて次の CHUNK へ進み、
//!   呼び出し側はその CHUNK を複素数で計算し直す（`chunk_real` が false を返すのと同じ約束）。
//!   有限かの確かめは、出力と「有限でない値を有限に変えうる所」（割る数・`min`・`max`・`exp` などの引数）の値だけにする。
//!   ほかの所の有限でない値は、必ず出力かそこまで有限でないまま伝わる（足し算・掛け算・`sin` など）ので、失敗の判定は解釈と同じになる
use super::{Code, Op};
use crate::functions::Func;
use crate::parser::BinOp;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

/// JIT で作ったモジュールの番号（JS の側の表の番号）。作れない式（扱えない命令がある）は None
pub(super) type Slot = std::sync::OnceLock<Option<i32>>;

/// これより少ない点の呼び出しでは、まだ作らない（二分法の数点だけの式に、作る時間を使わない）
const MIN_POINTS: usize = 32;

static ENABLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// 作ったモジュールの数・作れなかった式の数・作るのにかかった時間（ms。バイト列を作る + JS で組み立てる）・バイト列の大きさの合計
    static STATS: Cell<(usize, usize, f64, usize)> = const { Cell::new((0, 0, 0.0, 0)) };
}

/// JIT を使うか（既定は使わない。`tools/wasm-bench` の `--jit 1`）
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// (作ったモジュールの数, 作れなかった式の数, 作るのにかかった時間 ms, バイト列の大きさの合計)
pub fn stats() -> (usize, usize, f64, usize) {
    STATS.with(|s| s.get())
}

#[link(wasm_import_module = "graph_jit")]
extern "C" {
    /// バイト列からモジュールを作り、番号を返す（作れなければ −1）。`core/js/jit.js`
    fn graph_jit_compile(ptr: *const u8, len: usize) -> i32;
    /// 番号 `id` のモジュールの `run(ins, n, outs, fails)`。計算し直しが要る CHUNK の `fails` を 1 にする
    fn graph_jit_run(id: i32, ins: *const u32, n: usize, outs: *const u32, fails: *mut u8) -> i32;
}

/// この命令列の JIT の番号（無ければ、点が多い呼び出しのときに作る）
pub(super) fn lookup(code: &Code, nvars: usize, n: usize) -> Option<i32> {
    if !ENABLED.load(Ordering::Relaxed) || !code.real || !code.proxies.is_empty() || nvars > 16 || code.outs.len() > 16 {
        return None;
    }
    if let Some(&id) = code.jit.get() {
        return id;
    }
    if n < MIN_POINTS {
        return None;
    }
    *code.jit.get_or_init(|| compile(code))
}

fn compile(code: &Code) -> Option<i32> {
    let t = crate::timing::now_ms();
    let made = emit(&code.ops, &code.outs).and_then(|bytes| {
        let id = unsafe { graph_jit_compile(bytes.as_ptr(), bytes.len()) };
        (id >= 0).then_some((id, bytes.len()))
    });
    let ms = crate::timing::now_ms() - t;
    STATS.with(|s| {
        let (m, d, t, b) = s.get();
        s.set(match made {
            Some((_, len)) => (m + 1, d, t + ms, b + len),
            None => (m, d + 1, t + ms, b),
        })
    });
    made.map(|(id, _)| id)
}

/// 1 回の JIT の呼び出しで計算する点の数（CHUNK の倍数。出力の作業領域がキャッシュに収まる大きさ）
pub(super) const BLOCK: usize = 16 * super::CHUNK;

/// `start` からの `n` 点（`BLOCK` 以下）を JIT で計算して、q 番目の出力の値を `vals[q * n..(q + 1) * n]` に書き、
/// 計算し直しが要る（有限でない値・範囲の外）CHUNK（`CHUNK` 点ずつ。点が CHUNK より少なければ全部で 1 つ）の `fails` を 1 にする
pub(super) fn run(id: i32, inputs: &[&[f64]], start: usize, n: usize, nouts: usize, vals: &mut [f64], fails: &mut [u8]) {
    debug_assert!(vals.len() >= nouts * n && fails.len() >= n.div_ceil(super::CHUNK));
    // 変数・出力は 16 個まで（[`lookup`] が確かめた）。使わない変数の列は空のことがあるが、JIT は読まない
    let mut ins = [0u32; 16];
    let mut outp = [0u32; 16];
    for (d, s) in ins.iter_mut().zip(inputs) {
        *d = s.as_ptr().wrapping_add(start) as u32;
    }
    let base = vals.as_mut_ptr();
    for (q, d) in outp.iter_mut().enumerate().take(nouts) {
        *d = base.wrapping_add(q * n) as u32;
    }
    unsafe { graph_jit_run(id, ins.as_ptr(), n, outp.as_ptr(), fails.as_mut_ptr()) };
}

// ---- 解釈と同じ libm を使うために書き出す関数（`chunk_real` の各分かれと同じ式） ----

macro_rules! export1 {
    ($($name:ident = $f:expr;)*) => {
        $(
            #[no_mangle]
            pub extern "C" fn $name(x: f64) -> f64 {
                ($f)(x)
            }
        )*
    };
}

export1! {
    jit_sin = f64::sin;
    jit_cos = f64::cos;
    jit_tan = f64::tan;
    jit_sec = |x: f64| 1.0 / x.cos();
    jit_csc = |x: f64| 1.0 / x.sin();
    jit_cot = |x: f64| x.cos() / x.sin();
    jit_asin = f64::asin;
    jit_acos = f64::acos;
    jit_atan = f64::atan;
    jit_sinh = f64::sinh;
    jit_cosh = f64::cosh;
    jit_tanh = f64::tanh;
    jit_asinh = f64::asinh;
    jit_acosh = f64::acosh;
    jit_atanh = f64::atanh;
    jit_exp = f64::exp;
    jit_ln = f64::ln;
    jit_log10 = f64::log10;
    jit_sinc = |x: f64| if x.abs() < 1e-8 { 1.0 - x * x / 6.0 } else { x.sin() / x };
    jit_round = f64::round;
}

#[no_mangle]
pub extern "C" fn jit_powi(x: f64, e: i32) -> f64 {
    x.powi(e)
}

#[no_mangle]
pub extern "C" fn jit_powf(x: f64, y: f64) -> f64 {
    x.powf(y)
}

#[no_mangle]
pub extern "C" fn jit_mod(a: f64, b: f64) -> f64 {
    crate::functions::real_mod(a, b)
}

// ---- バイト列を作る ----

/// 1 引数の関数の扱い: 書き出した関数の名前、使える範囲（範囲の外なら計算し直す）、直前の値の表を使うか
#[derive(Clone, Copy)]
enum Domain {
    All,
    /// |x| ≤ 1
    Unit,
    /// x ≥ 0
    NonNeg,
    /// x ≥ 1
    AtLeast1,
}

fn func1(f: Func) -> Option<(&'static str, Domain, bool)> {
    use Domain::*;
    use Func::*;
    Some(match f {
        Sin => ("jit_sin", All, true),
        Cos => ("jit_cos", All, true),
        Tan => ("jit_tan", All, true),
        Sec => ("jit_sec", All, true),
        Csc => ("jit_csc", All, true),
        Cot => ("jit_cot", All, true),
        Asin => ("jit_asin", Unit, false),
        Acos => ("jit_acos", Unit, false),
        Atan => ("jit_atan", All, true),
        Sinh => ("jit_sinh", All, true),
        Cosh => ("jit_cosh", All, true),
        Tanh => ("jit_tanh", All, true),
        Asinh => ("jit_asinh", All, true),
        Acosh => ("jit_acosh", AtLeast1, false),
        Atanh => ("jit_atanh", Unit, false),
        Exp => ("jit_exp", All, true),
        Ln => ("jit_ln", NonNeg, false),
        Log10 => ("jit_log10", NonNeg, false),
        Sinc => ("jit_sinc", All, true),
        Round => ("jit_round", All, false),
        _ => return None,
    })
}

/// 累乗の指数（定数）の扱い。None は扱えない（変数の指数・大きすぎる整数の指数）
enum PowKind {
    Int(i32),
    Real(f64),
}

fn pow_kind(ops: &[Op], b: usize) -> Option<PowKind> {
    let Op::Const(e) = ops[b] else { return None };
    if !e.re.is_finite() {
        return None;
    }
    if e.re.fract() == 0.0 {
        (e.re.abs() <= 1024.0).then_some(PowKind::Int(e.re as i32))
    } else {
        Some(PowKind::Real(e.re))
    }
}

/// 命令 i の値を、有限かどうか確かめるか（出力・有限でない値を有限に変えうる所の引数）
fn checked(ops: &[Op], outs: &[usize]) -> Vec<bool> {
    let mut check = vec![false; ops.len()];
    for &o in outs {
        check[o] = true;
    }
    for op in ops {
        match op {
            Op::Const(_) | Op::Var(_) | Op::Neg(_) => {}
            Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, _, _) => {}
            // 割る数が無限大なら商は 0（有限）になる
            Op::Bin(BinOp::Div, _, b) => check[*b] = true,
            Op::Bin(BinOp::Pow, a, b) => {
                if !matches!(pow_kind(ops, *b), Some(PowKind::Int(e)) if e >= 1) {
                    check[*a] = true;
                }
            }
            Op::Call1(f, a) => {
                if !matches!(f, Func::Sin | Func::Cos | Func::Abs | Func::Floor | Func::Ceil | Func::Sqrt | Func::Re | Func::Conj) {
                    check[*a] = true;
                }
            }
            Op::Call2(_, a, b) => {
                check[*a] = true;
                check[*b] = true;
            }
            Op::CallN(_, args) => args.iter().for_each(|&a| check[a] = true),
        }
    }
    for (i, op) in ops.iter().enumerate() {
        if matches!(op, Op::Const(_)) {
            check[i] = false;
        }
    }
    check
}

fn leb_u(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn leb_s(out: &mut Vec<u8>, mut v: i64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        let done = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
        out.push(if done { b } else { b | 0x80 });
        if done {
            return;
        }
    }
}

fn name(out: &mut Vec<u8>, s: &str) {
    leb_u(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

fn section(out: &mut Vec<u8>, id: u8, body: &[u8]) {
    out.push(id);
    leb_u(out, body.len() as u64);
    out.extend_from_slice(body);
}

// WASM の命令の番号
const I32: u8 = 0x7f;
const I64: u8 = 0x7e;
const F64: u8 = 0x7c;
const LOCAL_GET: u8 = 0x20;
const LOCAL_SET: u8 = 0x21;
const LOCAL_TEE: u8 = 0x22;

/// 関数の本体を書く道具
struct Body {
    b: Vec<u8>,
}

impl Body {
    fn op(&mut self, x: u8) {
        self.b.push(x);
    }
    fn get(&mut self, l: u32) {
        self.b.push(LOCAL_GET);
        leb_u(&mut self.b, l as u64);
    }
    fn set(&mut self, l: u32) {
        self.b.push(LOCAL_SET);
        leb_u(&mut self.b, l as u64);
    }
    fn tee(&mut self, l: u32) {
        self.b.push(LOCAL_TEE);
        leb_u(&mut self.b, l as u64);
    }
    fn i32c(&mut self, v: i32) {
        self.b.push(0x41);
        leb_s(&mut self.b, v as i64);
    }
    fn i64c(&mut self, v: i64) {
        self.b.push(0x42);
        leb_s(&mut self.b, v);
    }
    fn f64c(&mut self, v: f64) {
        self.b.push(0x44);
        self.b.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    /// 読み書きの命令（`align` は 2 の何乗か）
    fn mem(&mut self, op: u8, align: u32, offset: u32) {
        self.b.push(op);
        leb_u(&mut self.b, align as u64);
        leb_u(&mut self.b, offset as u64);
    }
    fn call(&mut self, f: u32) {
        self.b.push(0x10);
        leb_u(&mut self.b, f as u64);
    }
    /// 積まれた条件（i32）が偽なら、この CHUNK を計算し直す（点のループ $pts の中から、1 つ外の block $fail へ）
    fn fail_unless(&mut self) {
        self.op(0x45); // i32.eqz
        self.op(0x0d); // br_if $fail
        leb_u(&mut self.b, 1);
    }
}

/// 命令列を WASM のモジュールのバイト列にする。扱えない命令（複素数・特殊関数・`piece`・変数の指数など）があれば None。
///
/// モジュールは `env.memory`（計算エンジンのメモリ）と `m.jit_*`（書き出した関数）を import し、
/// `run(ins: i32, n: i32, outs: i32, fails: i32) -> i32` を書き出す。`ins` は変数ごとの値の列の先頭の番地の表（u32）、
/// `outs` は出力ごとの書き先の番地の表、`fails` は CHUNK ごとの印（u8。計算し直しが要れば 1 を書く。0 は書かない）
pub(super) fn emit(ops: &[Op], outs: &[usize]) -> Option<Vec<u8>> {
    // 扱えるかを先に調べ、import する関数と、直前の値の表を使う所の数を数える
    let mut imports: Vec<(&'static str, u8)> = Vec::new(); // (名前, 型の番号)
    let mut import_of = |name: &'static str, ty: u8| -> u32 {
        if let Some(k) = imports.iter().position(|&(n, _)| n == name) {
            return k as u32;
        }
        imports.push((name, ty));
        imports.len() as u32 - 1
    };
    let mut memo_sites = 0usize;
    let mut fidx: Vec<u32> = vec![u32::MAX; ops.len()];
    let mut nvars = 0usize;
    for (i, op) in ops.iter().enumerate() {
        match op {
            Op::Const(c) => {
                if c.im != 0.0 {
                    return None;
                }
            }
            Op::Var(k) => nvars = nvars.max(k + 1),
            Op::Neg(_) | Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, _, _) => {}
            Op::Bin(BinOp::Pow, _, b) => match pow_kind(ops, *b)? {
                PowKind::Int(e) if (1..=4).contains(&e) => {}
                PowKind::Int(_) => fidx[i] = import_of("jit_powi", 3),
                PowKind::Real(_) => fidx[i] = import_of("jit_powf", 2),
            },
            Op::Call1(f, _) => match f {
                Func::Sqrt | Func::Abs | Func::Floor | Func::Ceil | Func::Sign | Func::Re | Func::Conj | Func::Im => {}
                _ => {
                    let (n, _, memo) = func1(*f)?;
                    fidx[i] = import_of(n, 1);
                    if memo {
                        memo_sites += 1;
                    }
                }
            },
            Op::Call2(f, _, _) => match f {
                Func::Min | Func::Max | Func::Guard => {}
                Func::Mod => fidx[i] = import_of("jit_mod", 2),
                _ => return None,
            },
            Op::CallN(..) => return None,
        }
    }
    if outs.len() > 16 || nvars > 16 {
        return None;
    }
    // 直前の値の表（呼び出しの所ごとに 64 個の (引数のビット, 値)。鍵は u64::MAX（どの引数とも一致しない扱い）で埋める）。
    // モジュールが生きている間ずっと使うので、離す（試作。モジュールも捨てない）
    let memo: &'static mut [u64] = Box::leak(vec![u64::MAX; memo_sites * 128].into_boxed_slice());
    let memo_base = memo.as_ptr() as u32;
    let check = checked(ops, outs);

    // 局所変数の番号: 引数 0 ins・1 n・2 outs・3 fails、i32: 4 j（点の番地のずれ）・5 end・6 slot・7 cend（CHUNK の終わり）・
    // 8 c（CHUNK の番号）・9.. 変数の列の番地・出力の書き先、i64: kb（引数のビット）、f64: acc（有限かの確かめ）・命令ごとの値
    let (l_ins, l_n, l_outs, l_fails, l_j, l_end, l_slot, l_cend, l_c) = (0u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32);
    let l_var = |k: usize| 9 + k as u32;
    let l_out = |q: usize| 9 + (nvars + q) as u32;
    let l_kb = 9 + (nvars + outs.len()) as u32;
    let l_acc = l_kb + 1;
    let l_op = |i: usize| l_acc + 1 + i as u32;
    let nimp = imports.len() as u32;

    let mut f = Body { b: Vec::new() };
    // 局所変数の宣言
    leb_u(&mut f.b, 3);
    leb_u(&mut f.b, (5 + nvars + outs.len()) as u64);
    f.op(I32);
    leb_u(&mut f.b, 1);
    f.op(I64);
    leb_u(&mut f.b, (1 + ops.len()) as u64);
    f.op(F64);
    // 番地の表を読む
    for k in 0..nvars {
        f.get(l_ins);
        f.mem(0x28, 2, 4 * k as u32); // i32.load
        f.set(l_var(k));
    }
    for q in 0..outs.len() {
        f.get(l_outs);
        f.mem(0x28, 2, 4 * q as u32);
        f.set(l_out(q));
    }
    f.get(l_n);
    f.i32c(3);
    f.op(0x74); // i32.shl
    f.set(l_end);
    // block $all { br_if $all (n == 0); loop $chunks { cend = min(j + CHUNK·8, end); block $done { block $fail {
    //   acc = 0; loop $pts { 命令 …（範囲の外なら br $fail）; 出力を書く; j += 8; br_if $pts (j < cend) }
    //   br_if $fail (acc が NaN); br $done } fails[c] = 1; j = cend } c += 1; br_if $chunks (j < end) } }
    f.op(0x02); // block $all
    f.op(0x40);
    f.get(l_n);
    f.op(0x45); // i32.eqz
    f.op(0x0d); // br_if $all
    leb_u(&mut f.b, 0);
    f.op(0x03); // loop $chunks
    f.op(0x40);
    f.get(l_j);
    f.i32c((super::CHUNK * 8) as i32);
    f.op(0x6a);
    f.tee(l_cend);
    f.get(l_end);
    f.get(l_cend);
    f.get(l_end);
    f.op(0x49); // i32.lt_u
    f.op(0x1b); // select（cend < end なら cend、そうでなければ end）
    f.set(l_cend);
    f.op(0x02); // block $done
    f.op(0x40);
    f.op(0x02); // block $fail
    f.op(0x40);
    f.f64c(0.0);
    f.set(l_acc);
    f.op(0x03); // loop $pts
    f.op(0x40);

    // 命令 a の値を積む
    let push = |f: &mut Body, a: usize| match ops[a] {
        Op::Const(c) => f.f64c(c.re),
        _ => f.get(l_op(a)),
    };
    let mut site = 0usize;
    for (i, op) in ops.iter().enumerate() {
        match op {
            Op::Const(_) => continue,
            Op::Var(k) => {
                f.get(l_var(*k));
                f.get(l_j);
                f.op(0x6a); // i32.add
                f.mem(0x2b, 3, 0); // f64.load
            }
            Op::Neg(a) => {
                push(&mut f, *a);
                f.op(0x9a);
            }
            Op::Bin(o @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => {
                push(&mut f, *a);
                push(&mut f, *b);
                f.op(match o {
                    BinOp::Add => 0xa0,
                    BinOp::Sub => 0xa1,
                    BinOp::Mul => 0xa2,
                    _ => 0xa3,
                });
            }
            Op::Bin(BinOp::Pow, a, b) => match pow_kind(ops, *b).expect("上で調べた") {
                // 解釈（`chunk_real`）と同じ順番の掛け算
                PowKind::Int(1) => push(&mut f, *a),
                PowKind::Int(2) => {
                    push(&mut f, *a);
                    push(&mut f, *a);
                    f.op(0xa2);
                }
                PowKind::Int(3) => {
                    push(&mut f, *a);
                    push(&mut f, *a);
                    push(&mut f, *a);
                    f.op(0xa2);
                    f.op(0xa2);
                }
                PowKind::Int(4) => {
                    push(&mut f, *a);
                    push(&mut f, *a);
                    f.op(0xa2);
                    f.tee(l_op(i));
                    f.get(l_op(i));
                    f.op(0xa2);
                }
                PowKind::Int(e) => {
                    push(&mut f, *a);
                    f.i32c(e);
                    f.call(fidx[i]);
                }
                PowKind::Real(e) => {
                    // 0 以上の数の実数乗だけ（負の数は複素数になる）
                    push(&mut f, *a);
                    f.f64c(0.0);
                    f.op(0x66); // f64.ge
                    f.fail_unless();
                    push(&mut f, *a);
                    f.f64c(e);
                    f.call(fidx[i]);
                }
            },
            Op::Call1(fun, a) => match fun {
                Func::Sqrt => {
                    push(&mut f, *a);
                    f.f64c(0.0);
                    f.op(0x66);
                    f.fail_unless();
                    push(&mut f, *a);
                    f.op(0x9f);
                }
                Func::Abs => {
                    push(&mut f, *a);
                    f.op(0x99);
                }
                Func::Floor => {
                    push(&mut f, *a);
                    f.op(0x9c);
                }
                Func::Ceil => {
                    push(&mut f, *a);
                    f.op(0x9b);
                }
                Func::Sign => {
                    // if x == 0 { x } else { x / |x| }
                    push(&mut f, *a);
                    push(&mut f, *a);
                    push(&mut f, *a);
                    f.op(0x99);
                    f.op(0xa3);
                    push(&mut f, *a);
                    f.f64c(0.0);
                    f.op(0x61); // f64.eq
                    f.op(0x1b); // select
                }
                Func::Re | Func::Conj => push(&mut f, *a),
                Func::Im => f.f64c(0.0),
                _ => {
                    let (_, dom, memo) = func1(*fun).expect("上で調べた");
                    match dom {
                        Domain::All => {}
                        Domain::Unit => {
                            push(&mut f, *a);
                            f.op(0x99);
                            f.f64c(1.0);
                            f.op(0x65); // f64.le
                            f.fail_unless();
                        }
                        Domain::NonNeg => {
                            push(&mut f, *a);
                            f.f64c(0.0);
                            f.op(0x66);
                            f.fail_unless();
                        }
                        Domain::AtLeast1 => {
                            push(&mut f, *a);
                            f.f64c(1.0);
                            f.op(0x66);
                            f.fail_unless();
                        }
                    }
                    if memo {
                        // 解釈の map1_memo と同じ表: slot = (bits · 0x9E3779B97F4A7C15) >> 58
                        let base = memo_base.wrapping_add((site * 128 * 8) as u32);
                        site += 1;
                        push(&mut f, *a);
                        f.op(0xbd); // i64.reinterpret_f64
                        f.tee(l_kb);
                        f.i64c(0x9E37_79B9_7F4A_7C15u64 as i64);
                        f.op(0x7e); // i64.mul
                        f.i64c(58);
                        f.op(0x88); // i64.shr_u
                        f.op(0xa7); // i32.wrap_i64
                        f.i32c(4);
                        f.op(0x74); // i32.shl
                        f.i32c(base as i32);
                        f.op(0x6a);
                        f.tee(l_slot);
                        f.mem(0x29, 3, 0); // i64.load
                        f.get(l_kb);
                        f.op(0x51); // i64.eq
                        f.get(l_kb);
                        f.i64c(-1);
                        f.op(0x52); // i64.ne
                        f.op(0x71); // i32.and
                        f.op(0x04); // if (result f64)
                        f.op(F64);
                        f.get(l_slot);
                        f.mem(0x2b, 3, 8);
                        f.op(0x05); // else
                        f.get(l_slot);
                        f.get(l_kb);
                        f.mem(0x37, 3, 0); // i64.store
                        f.get(l_slot);
                        push(&mut f, *a);
                        f.call(fidx[i]);
                        f.tee(l_op(i));
                        f.mem(0x39, 3, 8); // f64.store
                        f.get(l_op(i));
                        f.op(0x0b);
                    } else {
                        push(&mut f, *a);
                        f.call(fidx[i]);
                    }
                }
            },
            Op::Call2(fun, a, b) => match fun {
                // if y < x { y } else { x }（WASM の f64.min とは NaN・−0 の扱いが違うので select）
                Func::Min | Func::Max => {
                    push(&mut f, *b);
                    push(&mut f, *a);
                    push(&mut f, *b);
                    push(&mut f, *a);
                    f.op(if *fun == Func::Min { 0x63 } else { 0x64 }); // f64.lt / f64.gt
                    f.op(0x1b);
                }
                // if m >= 0 { v } else { NaN }（NaN なら計算し直すので、範囲の外と同じ）
                Func::Guard => {
                    push(&mut f, *b);
                    f.f64c(0.0);
                    f.op(0x66);
                    f.fail_unless();
                    push(&mut f, *a);
                }
                _ => {
                    push(&mut f, *a);
                    push(&mut f, *b);
                    f.call(fidx[i]);
                }
            },
            Op::CallN(..) => unreachable!("上で調べた"),
        }
        f.set(l_op(i));
        if check[i] {
            // acc += v · 0（v が有限でなければ NaN になり、NaN のまま残る）
            f.get(l_acc);
            f.get(l_op(i));
            f.f64c(0.0);
            f.op(0xa2);
            f.op(0xa0);
            f.set(l_acc);
        }
    }
    // 出力を書く
    for (q, &o) in outs.iter().enumerate() {
        f.get(l_out(q));
        f.get(l_j);
        f.op(0x6a);
        push(&mut f, o);
        f.mem(0x39, 3, 0);
    }
    f.get(l_j);
    f.i32c(8);
    f.op(0x6a);
    f.tee(l_j);
    f.get(l_cend);
    f.op(0x49); // i32.lt_u
    f.op(0x0d); // br_if $pts
    leb_u(&mut f.b, 0);
    f.op(0x0b); // end loop $pts
    // どこかで有限でない値が出ていれば、この CHUNK は計算し直す
    f.get(l_acc);
    f.get(l_acc);
    f.op(0x62); // f64.ne
    f.op(0x0d); // br_if $fail
    leb_u(&mut f.b, 0);
    f.op(0x0c); // br $done
    leb_u(&mut f.b, 1);
    f.op(0x0b); // end block $fail
    f.get(l_fails);
    f.get(l_c);
    f.op(0x6a);
    f.i32c(1);
    f.mem(0x3a, 0, 0); // i32.store8
    f.get(l_cend);
    f.set(l_j);
    f.op(0x0b); // end block $done
    f.get(l_c);
    f.i32c(1);
    f.op(0x6a);
    f.set(l_c);
    f.get(l_j);
    f.get(l_end);
    f.op(0x49);
    f.op(0x0d); // br_if $chunks
    leb_u(&mut f.b, 0);
    f.op(0x0b); // end loop $chunks
    f.op(0x0b); // end block $all
    f.i32c(0);
    f.op(0x0b); // end function

    // モジュール
    let mut m = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    // 型: 0 run (i32 i32 i32 i32) -> i32、1 (f64) -> f64、2 (f64 f64) -> f64、3 (f64 i32) -> f64
    let mut s = Vec::new();
    leb_u(&mut s, 4);
    s.extend_from_slice(&[0x60, 4, I32, I32, I32, I32, 1, I32]);
    s.extend_from_slice(&[0x60, 1, F64, 1, F64]);
    s.extend_from_slice(&[0x60, 2, F64, F64, 1, F64]);
    s.extend_from_slice(&[0x60, 2, F64, I32, 1, F64]);
    section(&mut m, 1, &s);
    // import: env.memory と m.jit_*
    let mut s = Vec::new();
    leb_u(&mut s, 1 + imports.len() as u64);
    name(&mut s, "env");
    name(&mut s, "memory");
    s.extend_from_slice(&[0x02, 0x00, 0x00]);
    for &(n, ty) in &imports {
        name(&mut s, "m");
        name(&mut s, n);
        s.push(0x00);
        leb_u(&mut s, ty as u64);
    }
    section(&mut m, 2, &s);
    section(&mut m, 3, &[1, 0]);
    let mut s = Vec::new();
    leb_u(&mut s, 1);
    name(&mut s, "run");
    s.push(0x00);
    leb_u(&mut s, nimp as u64);
    section(&mut m, 7, &s);
    let mut s = Vec::new();
    leb_u(&mut s, 1);
    leb_u(&mut s, f.b.len() as u64);
    s.extend_from_slice(&f.b);
    section(&mut m, 10, &s);
    Some(m)
}
