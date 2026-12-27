//! 確率微分方程式 $dX_t = a(X_t,t)\,dt + b(X_t,t)\,dW_t$ の行（文書 36 の RG1）: 道の束・平均の線・分位の帯と、ほかの行で使う $X_1$・$X_t$。
//!
//! # 届く文と読み方
//!
//! `dX_(t)=-X_(t) dt+0.5 dW_(t)`（`d X_(t)`・`d t` も。`,X_0=1` を同じ行に書いてもよい）。[`read`] が、`dt`・`dW_(t)` を文字に置き換えて
//! 「微分の記号の 1 次式」に分ける。右辺に出てくるほかの過程 $Y_t$ は、その行と連立にする（[`System`]）。`dW_(t)^(2)` は別のブラウン運動 W²
//!
//! # 解き方（[`Paths`]）
//!
//! - 刻み $h = 2^{-d}$（⚙ の `fine` = d。既定 7）。$dt$ の項は 4 次のルンゲ・クッタ、$dW$ の項は伊藤の意味のミルシテインの方法
//!   （$b\,\Delta W + \frac12\sum_j b_j\partial_jb\,(\Delta W^2-h)$）。$b=0$ ならふつうの微分方程式の解と同じになる
//! - ブラウン運動は、時刻の整数の間を真ん中から割って作る（レヴィの作り方。[`Motion`]）。種・名前・標本の番号・時刻だけで決まり、
//!   刻みを細かくしても同じ道の細かい所が見えるだけで、道そのものは変わらない
//! - 道の番号は乱数の標本の番号と同じ。$P(X_1>2)$・$\mathbb E[X_1]$・$(X_1,Y_1)$ は `random.rs` の道がそのまま計算する（値は [`Func::RandAt`] の
//!   種類 [`PATH`]）
//!
//! # 行
//!
//! 方程式の行と、過程だけの式の行 $X_t^2$・$(X_t,Y_t)$・$W_t$（[`process`]）を描く。⚙ の鍵: `copies`（重ねる道の数）・`sample`・`n`・`until`（終わりの時刻。
//! 0 は自動）・`fine`・`bandFrom`・`bandTo`（帯の割合 %）・`seed`。テストは `core/tests/view_sde.rs`
//!
//! # ブラウン運動の宣言と、道に沿った積分（文書 41 の CG5。中身は [`super::stochastic`]）
//!
//! `W∼{Brown}` の行は、方程式の無いブラウン運動 [`wieners`]。積分 $\int_a^bf\,dW$ は、同じ道の表に足した量 $dI=f\,dW$（[`Integral`]・[`added`]）で、
//! 種・刻み・標本の番号が $W$ の行と同じなので、同じ道の値になる

use std::cell::RefCell;
use std::rc::Rc;

use super::random::{self, num, rand_node, short, table_of, Table};
use super::{split_args, Claim, Known, Row, Shaped, Use};
use crate::diff::{add, diff, mul, neg};
use crate::eval::{Params, Program};
use crate::expand::{current_defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing;

pub(super) mod affine;

/// 過程の値: [`PATH`], 表の番号, 何番目の量か, 0, 0, 時刻, 標本の番号
pub(super) const PATH: usize = 17;

/// 刻みの細かさ d（$h = 2^{-d}$）の既定と上限（1 つの時刻の間を割る番号が 32 ビットに入るまで）
const FINE: f64 = 7.0;
const FINEST: f64 = 24.0;

/// 重ねる道の数・分布の標本の数の既定、帯の割合
const COPIES: f64 = 20.0;
const DRAWN: f64 = 1_000.0;
const BAND: [f64; 2] = [5.0, 95.0];

/// ▶ のコマの数・道 1 本の点の数・平均の線の点の数の目安
const FRAMES: usize = 120;
const PATH_POINTS: usize = 1_500;
const MOMENTS: usize = 400;

// ---------------------------------------------------------------------------
// 行の文を読む
// ---------------------------------------------------------------------------

/// 方程式の行（右辺はまだ文のまま）
#[derive(Debug, Clone, PartialEq)]
struct Raw {
    name: String,
    /// `dt`・`dW_(t)`・`X_(t)` を文字にした右辺
    right: String,
    /// 右辺のブラウン運動の名前（出てくる順）
    noises: Vec<String>,
    /// 同じ行に書いた初めの値（時刻, 文）
    starts: Vec<(i64, String)>,
}

const TIME: &str = "sdetime";

fn noise_letter(w: &str) -> String {
    format!("sdenoise_{w}")
}

pub(super) fn state_letter(x: &str) -> String {
    format!("sdestate_{x}")
}

/// 位置 k から始まる名前 1 つ（`X`・`{alpha}`・`theta`）と、次の位置
fn name_at(c: &[char], k: usize) -> Option<(String, usize)> {
    if c.get(k) == Some(&'{') {
        let end = k + c[k..].iter().position(|c| *c == '}')?;
        let s: String = c[k + 1..end].iter().collect();
        return (!s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_')).then_some((s, end + 1));
    }
    let word: String = c[k..].iter().take_while(|c| c.is_alphabetic()).collect();
    if ["theta", "phi", "rho", "sigma", "tau", "mu", "nu", "psi"].contains(&word.as_str()) {
        return Some((word.clone(), k + word.chars().count()));
    }
    c.get(k).filter(|c| c.is_alphabetic()).map(|c| (c.to_string(), k + 1))
}

fn skip(c: &[char], mut k: usize) -> usize {
    while c.get(k) == Some(&' ') {
        k += 1;
    }
    k
}

fn starts_with(c: &[char], k: usize, t: &str) -> bool {
    t.chars().enumerate().all(|(j, t)| c.get(k + j) == Some(&t))
}

/// 位置 k から始まる `W_(t)`・`W_(t)^(1)`・`W_(1,t)`・`{W}_(t)`（名前 `W`・`W1`）と、次の位置
fn at_time(c: &[char], k: usize) -> Option<(String, usize)> {
    let (name, k) = name_at(c, k)?;
    if starts_with(c, k, "_(t)") {
        let k = k + 4;
        // 番号の肩 W_t^{(1)}・W_t^1（べき W_t^2 と同じ書き方なので、dW の中だけで使う。[`noise_at`]）
        return Some((name, k));
    }
    let digit = c.get(k + 2).filter(|d| d.is_ascii_digit())?;
    starts_with(c, k, "_(").then_some(())?;
    starts_with(c, k + 3, ",t)").then(|| (format!("{name}{digit}"), k + 6))
}

/// `d` の後ろのブラウン運動
fn noise_at(c: &[char], k: usize) -> Option<(String, usize)> {
    let (name, k) = at_time(c, k)?;
    for (open, close) in [("^((", "))"), ("^(", ")")] {
        if starts_with(c, k, open) {
            let from = k + open.len();
            let digits: String = c[from..].iter().take_while(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty() && starts_with(c, from + digits.len(), close) {
                return Some((format!("{name}{digits}"), from + digits.len() + close.len()));
            }
        }
    }
    Some((name, k))
}

/// `dX_(t)=…` の行を読む（形が違えば `None`。右辺に `dt` か `dW_(t)` のどちらかが要る）。`others` は、方程式で決まるほかの過程の名前
fn read(line: &str, others: &dyn Fn(&str) -> bool) -> Option<Raw> {
    let t = line.trim_start();
    if !t.starts_with('d') || !line.contains("_(t)") {
        return None;
    }
    let mut parts = split_args(t)?.into_iter().map(|a| a.text);
    let first = parts.next()?;
    let c: Vec<char> = first.chars().collect();
    let (name, k) = at_time(&c, skip(&c, 1))?;
    let k = skip(&c, k);
    if c.get(k) != Some(&'=') || c[k + 1..].iter().any(|c| matches!(c, '=' | '<' | '>' | '≤' | '≥' | '∈')) {
        return None;
    }
    let (right, noises, found) = lettered(&c[k + 1..], &|n| n == name || others(n), true);
    if !found {
        return None;
    }
    let mut starts = Vec::new();
    for p in parts {
        // X_0=1
        let (left, value) = p.split_once('=')?;
        let left = super::unwritten(left.trim());
        let time = left.strip_prefix(name.as_str())?.parse().ok()?;
        starts.push((time, value.trim().to_string()));
    }
    Some(Raw { name, right, noises, starts })
}

/// 文の中の過程 `X_(t)`（`process` が真の名前）を文字にする。`differentials` なら `dt`・`dW_(t)` も。返すのは、文・ブラウン運動の名前・微分の記号があったか
fn lettered(c: &[char], process: &dyn Fn(&str) -> bool, differentials: bool) -> (String, Vec<String>, bool) {
    let mut out = String::new();
    let mut noises: Vec<String> = Vec::new();
    let mut found = false;
    let mut k = 0;
    while k < c.len() {
        // 波括弧の名前・`\theta` のような語の途中からは読まない
        let inside = k > 0 && c[k - 1] == '{';
        if differentials && c[k] == 'd' && !inside {
            let at = skip(c, k + 1);
            let ends = |j: usize| !c.get(j).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '^' | '('));
            if c.get(at) == Some(&'t') && ends(at + 1) {
                out.push_str(&format!(" {{{TIME}}} "));
                (k, found) = (at + 1, true);
                continue;
            }
            if let Some((w, next)) = noise_at(c, at) {
                out.push_str(&format!(" {{{}}} ", noise_letter(&w)));
                if !noises.contains(&w) {
                    noises.push(w);
                }
                (k, found) = (next, true);
                continue;
            }
        }
        if !inside && (c[k].is_alphabetic() || c[k] == '{') {
            if let Some((x, next)) = at_time(c, k).filter(|(x, _)| process(x)) {
                out.push_str(&format!(" {{{}}} ", state_letter(&x)));
                k = next;
                continue;
            }
            if c[k] == '{' {
                // 名前の終わりまで写す
                let end = c[k..].iter().position(|c| *c == '}').map_or(c.len(), |j| k + j + 1);
                out.extend(&c[k..end]);
                k = end;
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    (out, noises, found)
}

/// 行の並びの、方程式で決まる過程の名前
fn processes(lines: &[&str]) -> Vec<String> {
    lines.iter().filter_map(|l| Some(read(l, &|_| false)?.name)).collect()
}

/// 方程式の行か（決めていない文字を集めるとき、`dt` の d などを数えない）
pub(crate) fn is_equation(line: &str) -> bool {
    read(line, &|_| false).is_some()
}

const LABEL: &str = "確率微分方程式";

/// 引き受けた行の中身
struct Held(Raw);

fn held(c: &Claim) -> Option<&Raw> {
    Some(&c.data.as_ref()?.downcast_ref::<Held>()?.0)
}

/// ブラウン運動の宣言の行 `W∼{Brown}`・`W_(t)∼{Wiener}`・`W,B∼{Brown}` の名前（ほかの行なら `None`）
pub(super) fn wieners(line: &str) -> Option<Vec<String>> {
    let (left, right) = line.split_once('∼')?;
    // 相関のある 2 つの宣言を直した行（文書 36 の RG9）
    let pair = super::stochastic::correlated::canonical(line).is_some();
    if !pair && !matches!(right.trim().trim_matches(['{', '}']), "Brown" | "Brownian" | "Wiener" | "BM") {
        return None;
    }
    let names: Vec<String> = split_args(left)?.iter().map(|a| super::unwritten(a.text.trim().trim_end_matches("_(t)"))).collect();
    let fine = |n: &String| !n.is_empty() && !n.starts_with(|c: char| c.is_ascii_digit()) && n.chars().all(|c| c.is_alphanumeric() || c == '_');
    names.iter().all(fine).then_some(names)
}

/// 宣言の行で決めたブラウン運動
struct Wiener;

fn is_wiener(c: &Claim) -> bool {
    c.data.as_ref().is_some_and(|d| d.is::<Wiener>())
}

/// 過程（方程式で決めた $X$ か、ブラウン運動 $W$）を決めた行か
pub(super) fn is_process(c: &Claim) -> bool {
    held(c).is_some() || is_wiener(c)
}

/// 名前 `name` がブラウン運動か（宣言の行か、方程式の右辺の $dW_t$）
pub(super) fn is_noise(name: &str) -> bool {
    current_defs().views.iter().any(|c| if is_wiener(c) { c.names.iter().any(|n| n == name) } else { held(c).is_some_and(|r| r.name != name && r.noises.iter().any(|w| w == name)) })
}

/// 行が決める過程の名前（式の一覧を定義にする前に、文だけで見る）: 方程式の過程と、ブラウン運動
pub(super) fn named_processes(lines: &[&str]) -> (Vec<String>, Vec<String>) {
    let all: Vec<Raw> = lines.iter().filter_map(|l| read(l, &|_| false)).collect();
    let mut noises: Vec<String> = all.iter().flat_map(|r| r.noises.clone()).chain(lines.iter().filter_map(|l| wieners(l)).flatten()).collect();
    let states: Vec<String> = all.into_iter().map(|r| r.name).collect();
    noises.sort();
    noises.dedup();
    noises.retain(|n| !states.contains(n));
    (states, noises)
}

/// 行を引き受けるか。名前は $X$ と、この行が決めるブラウン運動
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if let Some(names) = wieners(line) {
        if names.iter().any(|n| known.params.contains_key(n)) {
            return None;
        }
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut c = Claim::new("ブラウン運動", line, &names);
        c.value = Some(value);
        c.data = Some(Rc::new(Wiener));
        return Some(c);
    }
    let all = processes(known.lines);
    let raw = read(line, &|n| all.iter().any(|p| p == n))?;
    if known.params.contains_key(&raw.name) {
        return None;
    }
    let mut names = vec![raw.name.clone()];
    for w in &raw.noises {
        // 同じブラウン運動を使う行が 2 つ以上なら、名前の順で初めの行が決めたことにする（描く行は一覧の最後に付いて届くので、
        // 並びの順では、行ごとに答えが変わる）。利用者がほかに決めた名前は除く
        let before = known.lines.iter().filter_map(|l| read(l, &|_| false)).any(|r| r.name < raw.name && r.noises.contains(w));
        let own = known.params.contains_key(w) || known.lines.iter().any(|l| crate::parser::assigns(l, w) || wieners(l).is_some_and(|n| n.contains(w)) || l.split_once('∼').is_some_and(|(a, _)| super::unwritten(a.trim()) == *w));
        if !before && !own && !all.contains(w) && *w != raw.name {
            names.push(w.clone());
        }
    }
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut c = Claim::new(LABEL, line, &names);
    c.value = Some(value);
    c.data = Some(Rc::new(Held(raw)));
    Some(c)
}

// ---------------------------------------------------------------------------
// 連立の方程式
// ---------------------------------------------------------------------------

thread_local! {
    /// 描いている行が決める過程の名前（その行の ⚙ は、行そのものにある）
    static OWN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// 過程 `name` の行の ⚙
fn settings_of(name: &str) -> super::Settings {
    let settings = super::settings();
    if OWN.with(|o| o.borrow().as_deref() == Some(name)) { settings } else { settings.of(name) }
}

/// 微分の記号 `letters` の 1 次式を、記号ごとの係数に分ける
fn split(e: &Expr, letters: &[String]) -> Option<Vec<Expr>> {
    let has = |e: &Expr| letters.iter().any(|l| e.uses_var(l));
    if let Expr::Var(v) = e {
        if letters.contains(v) {
            return Some(letters.iter().map(|l| num(f64::from(u8::from(l == v)))).collect());
        }
    }
    if !has(e) {
        // 微分の記号の無い項があってはいけない
        return None;
    }
    let all = |v: Vec<Expr>, f: &dyn Fn(Expr) -> Expr| Some(v.into_iter().map(f).collect());
    match e {
        Expr::Neg(a) => all(split(a, letters)?, &neg),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (split(a, letters)?, split(b, letters)?);
            Some(a.into_iter().zip(b).map(|(a, b)| add(a, if *op == BinOp::Sub { neg(b) } else { b })).collect())
        }
        Expr::Bin(BinOp::Mul, a, b) => match (has(a), has(b)) {
            (true, false) => all(split(a, letters)?, &|c| mul(c, (**b).clone())),
            (false, true) => all(split(b, letters)?, &|c| mul((**a).clone(), c)),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) if !has(b) => all(split(a, letters)?, &|c| crate::diff::div(c, (**b).clone())),
        _ => None,
    }
}

/// 連立の方程式を組み立てたもの
struct System {
    /// 量の名前（方程式の過程と、右辺に値で出てくるブラウン運動）
    states: Vec<String>,
    /// 初めの時刻と、量ごとの初めの値の式（変数は標本の番号）
    from: i64,
    starts: Vec<Expr>,
    drift: Vec<Expr>,
    /// ブラウン運動の名前と種、量ごと × ブラウン運動ごとの係数
    noises: Vec<(String, f64)>,
    spread: Vec<Vec<Expr>>,
    fine: u32,
    /// √ の中を 0 以上に切った係数があるか
    cut: bool,
    /// 終わりに足した、道に沿った積分の量（無ければ空）
    integrals: Vec<Added>,
}

/// 何で足すか
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// $\int f\,dX$（左の端の値で足す）
    Ito,
    /// $\int f\circ dX$（両端の平均で足す）
    Strat,
    /// $\int f\,dt$
    Time,
}

/// 道に沿った積分 $\int_a^{\cdot}f\,dX$。中身は `t` と、過程の文字 [`state_letter`] の式
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Integral {
    pub kind: Kind,
    /// 積む過程（[`Kind::Time`] なら空）
    pub by: String,
    pub body: Expr,
    pub from: Expr,
    /// 中身に出てくる内側の積分（文字の名前と中身）
    pub inner: Vec<(String, Rc<Integral>)>,
}

/// 表の量が何か
#[derive(Debug, Clone)]
pub(super) enum Meaning {
    /// ブラウン運動
    Wiener(String),
    /// 方程式で決めた過程
    Process,
    Integral(Rc<Integral>),
}

/// 足した積分の量
struct Added {
    of: Rc<Integral>,
    /// 積み始める時刻
    from: f64,
    /// 刻みの中の動きの補正: $\frac h2(\dots)\Delta W_m$・$(\dots)(\Delta W_m^3-3h\Delta W_m)$ の係数（ブラウン運動ごと）と、$h^2$ の係数
    cross: Vec<Expr>,
    cubic: Vec<Expr>,
    lift: Expr,
}

impl System {
    /// 揺れの項も、初めの値の乱数も無いか（どの標本でも同じ道）
    fn still(&self, params: &Params) -> bool {
        self.spread.iter().flatten().all(|b| random::constant(b, params) == Some(0.0)) && !self.starts.iter().any(random::random)
    }
}

/// 過程 `name`（かブラウン運動）から始めて、右辺に出てくる過程を全部集める
fn system(name: &str, params: &Params) -> Result<System, String> {
    system_of(vec![name.to_string()], params)
}

fn system_of(mut states: Vec<String>, params: &Params) -> Result<System, String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, params);
    let raws: Vec<(String, &Raw)> = defs.views.iter().filter_map(|c| Some((c.name().to_string(), held(c)?))).collect();
    let equation = |n: &str| raws.iter().find(|r| r.1.name == n);
    let declared = |n: &str| defs.views.iter().find(|c| is_wiener(c) && c.names.iter().any(|w| w == n));
    let noise = |n: &str| declared(n).is_some() || raws.iter().any(|r| r.1.noises.iter().any(|w| w == n));
    let asked = states.clone();
    let (mut drift, mut parts, mut noises, mut starts) = (Vec::new(), Vec::new(), Vec::<String>::new(), Vec::new());
    let mut fine = 0.0f64;
    let mut from: Option<i64> = None;
    let mut cut = false;
    let mut k = 0;
    while k < states.len() {
        let own = states[k].clone();
        k += 1;
        let Some((line, raw)) = equation(&own) else {
            // ブラウン運動そのもの: dW = 1·dW、W_0 = 0
            drift.push(num(0.0));
            parts.push(vec![(own.clone(), num(1.0))]);
            if !noises.contains(&own) {
                noises.push(own);
            }
            starts.push(None);
            continue;
        };
        crate::expand::note_used(line);
        fine = fine.max(settings_of(line).number("fine", FINE).floor().clamp(0.0, FINEST));
        // 右辺に値で出てくるブラウン運動も量にする
        let c: Vec<char> = raw.right.chars().collect();
        let (right, _, _) = lettered(&c, &|n| noise(n), false);
        let e = crate::parser::parse_with(&right, &crate::expand::names()).map_err(|e| e.to_string())?;
        let mut letters = vec![TIME.to_string()];
        letters.extend(raw.noises.iter().map(|w| noise_letter(w)));
        if let Some(w) = raw.noises.iter().find(|w| equation(w).is_some()) {
            return Err(format!("d{own} の右辺の d{w} は、方程式で決まる過程の微分です。右辺は dt と、ブラウン運動の dW で書いてください（d{w} の右辺を代入する）"));
        }
        let coefs = split(&e, &letters).ok_or_else(|| format!("d{own}_t の右辺は、a dt + b dW_t の形（dt と dW の 1 次式）にしてください"))?;
        let mut open = |e: &Expr| -> Result<Expr, String> {
            let e = match x.val(e)? {
                Val::S(e @ (Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. })) => return Err(format!("{own} は数 1 つの過程にしてください（成分ごとに行を分ける。今は {e:?}）")),
                Val::S(e) => e,
                Val::Fn { .. } => return Err("右辺が関数になっています（引数を付けてください）".into()),
            };
            if random::random(&e) {
                return Err("確率微分方程式の右辺に、ほかの乱数は使えません（初めの値 X_0 には使えます）".into());
            }
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            for v in &vars {
                if let Some(s) = v.strip_prefix("sdestate_") {
                    if !states.iter().any(|n| n == s) {
                        states.push(s.to_string());
                    }
                }
            }
            Ok(e)
        };
        drift.push(open(&coefs[0])?);
        let mut own_parts = Vec::new();
        for (w, b) in raw.noises.iter().zip(&coefs[1..]) {
            let b = open(b)?;
            // 刻みの誤差で √ の中が負になった所は 0 とみる（X_t ≥ 0 の過程 √X_t dW_t）
            let b = b.rewrite(&|e: &Expr| match e {
                Expr::Call(Func::Sqrt, a) if uses_state(&a[0]) => Some(Expr::Call(Func::Sqrt, vec![Expr::Call(Func::Max, vec![a[0].clone(), num(0.0)])])),
                _ => None,
            });
            cut |= matches!(&b, b if has_cut(b));
            own_parts.push((w.clone(), b));
            if !noises.contains(w) {
                noises.push(w.clone());
            }
        }
        parts.push(own_parts);
        // 初めの値
        let start = match raw.starts.first() {
            Some((k, text)) => Some((*k, crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?)),
            None => (0..=50).find_map(|k| Some((k, random::start_of(&own, k, params)?))),
        };
        // 決めていない文字は、初めの値 X_0 も一緒に知らせる（画面が、まとめてスライダーを足すボタンを出す）
        let mut needed: Vec<Expr> = vec![drift[drift.len() - 1].clone()];
        needed.extend(parts[parts.len() - 1].iter().map(|p| p.1.clone()));
        if start.is_none() {
            needed.push(Expr::Var(format!("{own}0")));
        }
        let needed = Expr::Tuple(needed);
        let mut seen = Vec::new();
        needed.collect_vars(&mut seen);
        let mut allowed: Vec<&str> = seen.iter().filter(|v| v.starts_with("sdestate_")).map(String::as_str).collect();
        allowed.push("t");
        if let Some(e) = crate::eval::param_error_in(&needed, &allowed, params) {
            return Err(e);
        }
        let Some((time, e)) = start else {
            return Err(format!("{own} の初めの値を {own}_0 = 1 のように決めてください"));
        };
        if from.is_some_and(|f| f != time) {
            return Err("連立の過程は、初めの時刻をそろえてください（X_0 と Y_0）".into());
        }
        from = Some(time);
        starts.push(Some(e));
    }
    let starts = starts
        .into_iter()
        .map(|e| match e {
            None => Ok(num(0.0)),
            Some(e) => match random::all(|| x.val(&e))? {
                Val::S(e) if !matches!(e, Expr::Tuple(_) | Expr::List(..)) => Ok(e),
                _ => Err("初めの値は、数 1 つにしてください".to_string()),
            },
        })
        .collect::<Result<Vec<_>, String>>()?;
    let spread = parts.iter().map(|own| noises.iter().map(|w| own.iter().find(|p| p.0 == *w).map_or(num(0.0), |p| p.1.clone())).collect()).collect();
    // ブラウン運動の種は、その名前を決めた行のもの
    let seeds = noises
        .iter()
        .map(|w| {
            let owner = declared(w).or_else(|| defs.views.iter().find(|c| held(c).is_some() && c.names[1..].contains(w))).or_else(|| defs.views.iter().find(|c| held(c).is_some_and(|r| r.noises.contains(w))));
            owner.inspect(|c| crate::expand::note_used(c.name())).map_or(1.0, |c| settings_of(c.name()).number("seed", 1.0)).abs().floor().min(9e15)
        })
        .collect::<Vec<f64>>();
    if fine == 0.0 && raws.iter().all(|r| !asked.contains(&r.1.name)) {
        // ブラウン運動だけの行: 宣言の行の刻みか、それを使う方程式と同じ刻み
        let own = asked.iter().filter_map(|n| declared(n)).map(|c| settings_of(c.name()).number("fine", FINE).floor().clamp(0.0, FINEST)).fold(0.0, f64::max);
        fine = raws.iter().filter(|r| own == 0.0 && r.1.noises.iter().any(|w| asked.contains(w))).map(|r| settings_of(&r.0).number("fine", FINE).floor().clamp(0.0, FINEST)).fold(own, f64::max);
    }
    Ok(System { states, from: from.unwrap_or(0), starts, drift, noises: noises.into_iter().zip(seeds).collect(), spread, fine: fine as u32, cut, integrals: Vec::new() })
}

/// 積分 `of` の値の量を足す（内側の積分が先）。`letter` は量の名前
fn added(s: &mut System, letter: &str, of: &Rc<Integral>, params: &Params) -> Result<(), String> {
    for (name, inner) in &of.inner {
        if !s.states.contains(name) {
            added(s, name, inner, params)?;
        }
    }
    let a = random::constant(&of.from, params).ok_or("積分の下の端は、決まった数にしてください")?;
    if a < s.from as f64 {
        return Err(format!("過程は時刻 {} から始まるので、積分の下の端は {} 以上にしてください（今は {}）", s.from, s.from, short(a)));
    }
    let zero = || num(0.0);
    let f = &of.body;
    let letters: Vec<String> = s.states.iter().map(|x| state_letter(x)).collect();
    let slope = |e: &Expr, v: &str| if e.uses_var(v) { diff(e, v).unwrap_or_else(|_| zero()) } else { zero() };
    // Σ_j ∂_j e · b_j の、ブラウン運動 m の分
    let along = |e: &Expr, m: usize| letters.iter().enumerate().fold(zero(), |sum, (j, v)| if s.spread[j][m] == num(0.0) { sum } else { add(sum, mul(slope(e, v), s.spread[j][m].clone())) });
    let (drift, spread) = if of.kind == Kind::Time {
        (f.clone(), vec![zero(); s.noises.len()])
    } else {
        let k = s.states.iter().position(|x| *x == of.by).ok_or("内部エラー: 積む過程が表にありません")?;
        let spread: Vec<Expr> = s.spread[k].iter().map(|b| mul(f.clone(), b.clone())).collect();
        let mut drift = mul(f.clone(), s.drift[k].clone());
        if of.kind == Kind::Strat {
            // ∫ f∘dX = ∫ f dX + ½[f, X]
            for m in 0..s.noises.len() {
                drift = add(drift, mul(num(0.5), mul(along(f, m), s.spread[k][m].clone())));
            }
        }
        (drift, spread)
    };
    // 刻みの中で中身が動く分（伊藤・テイラー展開の次の項）。∫W dt・∫t dW が、左の端の和より 1 桁細かくなる
    let second = |e: &Expr| {
        (0..s.noises.len()).fold(zero(), |sum, m| {
            let inside = letters.iter().enumerate().fold(zero(), |t, (j, v)| if s.spread[j][m] == num(0.0) { t } else { add(t, mul(along(&slope(e, v), m), s.spread[j][m].clone())) });
            add(sum, mul(num(0.5), inside))
        })
    };
    let moving = |e: &Expr| letters.iter().zip(&s.drift).fold(add(slope(e, "t"), second(e)), |sum, (v, a)| if *a == num(0.0) { sum } else { add(sum, mul(slope(e, v), a.clone())) });
    // 方程式の過程で積むときは、その道と同じ計算にそろえる（∫dX が X の増えとちょうど同じになるように）
    let refined = of.kind == Kind::Time || s.noises.iter().any(|w| w.0 == of.by);
    let cross = if !refined { vec![zero(); spread.len()] } else { spread.iter().enumerate().map(|(m, b)| add(if *b == num(0.0) { zero() } else { moving(b) }, along(&drift, m))).collect() };
    let cubic = if !refined { vec![zero(); spread.len()] } else { spread.iter().enumerate().map(|(m, b)| if *b == num(0.0) { zero() } else { mul(num(1.0 / 6.0), along(&along(b, m), m)) }).collect() };
    let lift = if refined { mul(num(0.5), second(&drift)) } else { zero() };
    s.integrals.push(Added { of: of.clone(), from: a, cross, cubic, lift });
    s.states.push(letter.into());
    s.starts.push(zero());
    s.drift.push(drift);
    s.spread.push(spread);
    Ok(())
}

/// 積分 `of` の表の番号と、その中の番号。`lenient` なら、決めていない文字があっても（値の無い表で）答える
pub(super) fn integral_paths(of: &Rc<Integral>, params: &Params, lenient: bool) -> Result<(u64, usize), String> {
    fn used(of: &Integral, out: &mut Vec<String>) {
        let mut vars = Vec::new();
        of.body.collect_vars(&mut vars);
        out.extend(vars.iter().filter_map(|v| v.strip_prefix("sdestate_")).filter(|v| of.inner.iter().all(|i| i.0 != *v)).map(String::from));
        if of.kind != Kind::Time {
            out.push(of.by.clone());
        }
        of.inner.iter().for_each(|i| used(&i.1, out));
    }
    let mut names = Vec::new();
    used(of, &mut names);
    names.sort();
    names.dedup();
    let made = || -> Result<System, String> {
        let mut s = system_of(names.clone(), params)?;
        added(&mut s, "sdewhole", of, params)?;
        Ok(s)
    };
    let s = match made() {
        Ok(s) => s,
        Err(_) if lenient => {
            let key = format!("sdeblank{}", timing::digest(&[of]));
            return Ok((table_of(&key, || Ok(Table::Paths(Paths::blank(of))))?, 0));
        }
        Err(e) => return Err(e),
    };
    let all: Vec<&Expr> = s.starts.iter().chain(&s.drift).chain(s.spread.iter().flatten()).collect();
    let key = format!("sdewith{}", timing::digest(&[of, &s.states, &s.from, &s.noises, &s.fine, &random::print_of(&all, params), &random::constant(&of.from, params)]));
    let mut vars = Vec::new();
    all.iter().for_each(|e| e.collect_vars(&mut vars));
    of.from.collect_vars(&mut vars);
    vars.retain(|v| params.contains_key(v));
    crate::expand::note_params(&vars);
    let column = s.states.len() - 1;
    match table_of(&key, || Paths::new(&s, params).map(Table::Paths)) {
        Ok(id) => Ok((id, column)),
        Err(_) if lenient => {
            let key = format!("sdeblank{}", timing::digest(&[of]));
            Ok((table_of(&key, || Ok(Table::Paths(Paths::blank(of))))?, 0))
        }
        Err(e) => Err(e),
    }
}

/// 2 つの過程の 2 次変分 $[X,Y]_t$ の、密度 $\sum_mb_{X,m}b_{Y,m}$（`t` と過程の文字の式）
pub(super) fn bracket(x: &str, y: &str, params: &Params) -> Result<Expr, String> {
    let s = system_of(if x == y { vec![x.into()] } else { vec![x.into(), y.into()] }, params)?;
    let at = |n: &str| s.states.iter().position(|v| v == n).map(|k| &s.spread[k]).ok_or("内部エラー: 過程が表にありません".to_string());
    Ok(at(x)?.iter().zip(at(y)?).fold(num(0.0), |sum, (a, b)| add(sum, mul(a.clone(), b.clone()))))
}

/// 過程 `x` の方程式の係数: $dt$ の係数と、ブラウン運動ごとの係数（ブラウン運動そのものなら 0 と 1）、使う過程の名前
pub(super) struct Law {
    pub states: Vec<String>,
    pub drift: Vec<Expr>,
    pub noises: Vec<String>,
    pub spread: Vec<Vec<Expr>>,
    /// 初めの時刻と、過程ごとの初めの値
    pub from: i64,
    pub starts: Vec<Expr>,
}

pub(super) fn law(names: Vec<String>, params: &Params) -> Result<Law, String> {
    let s = system_of(names, params)?;
    Ok(Law { states: s.states, drift: s.drift, noises: s.noises.into_iter().map(|n| n.0).collect(), spread: s.spread, from: s.from, starts: s.starts })
}

/// 式の節が道の表の値なら、量の意味と時刻の式
pub(super) fn meaning_of(e: &Expr) -> Option<(Meaning, &Expr, String)> {
    let Expr::Call(Func::RandAt, a) = e else { return None };
    let (Expr::Num(kind), Expr::Num(id), Expr::Num(column)) = (&a[0], &a[1], &a[2]) else { return None };
    if *kind as usize != PATH {
        return None;
    }
    match random::table(*id as u64).as_deref() {
        Some(Table::Paths(p)) => p.meanings.get(*column as usize).map(|m| (m.0.clone(), &a[5], m.1.clone())),
        _ => None,
    }
}

fn uses_state(e: &Expr) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| v.starts_with("sdestate_"))
}

fn has_cut(e: &Expr) -> bool {
    let mut found = false;
    random::walk(e, &mut |e| {
        found |= matches!(e, Expr::Call(Func::Sqrt, a) if matches!(&a[0], Expr::Call(Func::Max, m) if uses_state(&m[0])));
        found
    });
    found
}

// ---------------------------------------------------------------------------
// 道の表
// ---------------------------------------------------------------------------

/// 1 つのかたまりで覚えておく数の個数と、表 1 つの合計（超えた段は、頼まれたら計算し直す）
const KEPT_ROWS: usize = 1 << 21;
const KEPT_NUMBERS: usize = 1 << 24;

/// 道の表（標本の番号と時刻から引く）
pub(super) struct Paths {
    from: i64,
    fine: u32,
    states: usize,
    starts: Vec<Program>,
    /// 変数は [t, 量…]
    drift: Vec<Program>,
    noises: Vec<(u64, u64)>,
    /// 量ごと × ブラウン運動ごと（0 なら `None`）
    spread: Vec<Vec<Option<Program>>>,
    /// $\frac12\sum_j b_{jm}\partial_jb_{km}$（量 k・ブラウン運動 m）
    curve: Vec<Vec<Option<Program>>>,
    /// 量ごとの意味と名前
    meanings: Vec<(Meaning, String)>,
    /// 量ごとの、1 次式の方程式（平均と分散が式で書けるもの。[`affine`]）
    affine: Vec<Option<Rc<affine::Affine>>>,
    /// 終わりの量の、積分の補正（[`Added`]）
    integrals: Vec<Refined>,
    blocks: RefCell<Vec<Block>>,
}

/// [`Added`] を計算する命令にしたもの
struct Refined {
    column: usize,
    /// 積み始める段
    first: i64,
    cross: Vec<Option<Program>>,
    cubic: Vec<Option<Program>>,
    lift: Option<Program>,
}

struct Block {
    base: usize,
    size: usize,
    /// 初めの段から順の値（量ごとに標本の数ずつ）
    rows: Vec<f32>,
    /// 今の段の番号と値
    step: i64,
    now: Vec<f64>,
    /// 1 つ前の段の値
    last: Vec<f64>,
    /// ブラウン運動ごとの、今の所
    motions: Vec<Motion>,
}

/// 時刻の整数の間 `unit`〜`unit + 1` のブラウン運動を、2^d 個に割りながら左から順に進める。真ん中の値を、広い区間から順に決める
/// （長さ l の区間の真ん中は、両端の平均 + √l/2 · Z）。覚えるのは、今の所を含む区間の右端だけ
struct Motion {
    seed: u64,
    name: u64,
    /// 今の値と、割り方の段ごとの区間の右端（標本ごとに d + 1 個）
    now: Vec<f64>,
    right: Vec<f64>,
}

impl Motion {
    fn new(seed: u64, name: u64, size: usize, fine: u32) -> Motion {
        Motion { seed, name, now: vec![0.0; size], right: vec![0.0; size * (fine as usize + 1)] }
    }

    /// 間の中の `at` 番目（0 から）の増え。`at` は 0 から順に進める
    fn gain(&mut self, unit: i64, at: u32, base: usize, fine: u32) -> Vec<f64> {
        let normal = |sample: u64, k: u32| {
            let u = fieldnum::rng::unit(self.seed, self.name, unit, sample, 2 * k);
            let v = fieldnum::rng::unit(self.seed, self.name, unit, sample, 2 * k + 1);
            (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
        };
        let d = fine as usize;
        // ここから始まるいちばん広い区間の段
        let from = if at == 0 { 0 } else { d - at.trailing_zeros() as usize };
        self.now
            .iter_mut()
            .zip(self.right.chunks_exact_mut(d + 1))
            .enumerate()
            .map(|(i, (now, right))| {
                let sample = (base + i) as u64;
                if at == 0 {
                    (*now, right[0]) = (0.0, normal(sample, 0));
                } else {
                    // 親の区間の右半分なので、右端は同じ
                    right[from] = right[from - 1];
                }
                for l in from..d {
                    let half = 0.5 * 0.5f64.powi(l as i32).sqrt();
                    right[l + 1] = 0.5 * (*now + right[l]) + half * normal(sample, (1 << l) + (at >> (d - l)));
                }
                let step = right[d] - *now;
                *now = right[d];
                step
            })
            .collect()
    }
}

impl Paths {
    fn new(s: &System, params: &Params) -> Result<Paths, String> {
        let letters: Vec<String> = std::iter::once("t".to_string()).chain(s.states.iter().map(|x| state_letter(x))).collect();
        let vars: Vec<&str> = letters.iter().map(String::as_str).collect();
        let compile = |e: &Expr, vars: &[&str]| {
            let p = Program::compile_with(e, vars, params).map_err(|e| crate::eval::param_error(e.clone(), || e))?;
            crate::expand::note_params(p.used_params());
            Ok::<Program, String>(p)
        };
        let some = |e: &Expr| if random::constant(e, params) == Some(0.0) { Ok(None) } else { compile(e, &vars).map(Some) };
        let first = s.states.len() - s.integrals.len();
        let integrals = s
            .integrals
            .iter()
            .enumerate()
            .map(|(k, i)| {
                Ok(Refined {
                    column: first + k,
                    first: ((i.from - s.from as f64) / 0.5f64.powi(s.fine as i32) - 1e-7).ceil() as i64,
                    cross: i.cross.iter().map(some).collect::<Result<_, String>>()?,
                    cubic: i.cubic.iter().map(some).collect::<Result<_, String>>()?,
                    lift: some(&i.lift)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let meanings = s
            .states
            .iter()
            .enumerate()
            .map(|(k, n)| {
                let m = match s.integrals.get(k.wrapping_sub(first)) {
                    Some(i) => Meaning::Integral(i.of.clone()),
                    None if s.noises.iter().any(|w| w.0 == *n) => Meaning::Wiener(n.clone()),
                    None => Meaning::Process,
                };
                (m, n.clone())
            })
            .collect();
        let mut curve = Vec::new();
        for own in &s.spread {
            let mut row = Vec::new();
            for (m, b) in own.iter().enumerate() {
                let mut sum = num(0.0);
                for (j, x) in s.states.iter().enumerate() {
                    if s.spread[j][m] != num(0.0) && b.uses_var(&state_letter(x)) {
                        sum = add(sum, mul(s.spread[j][m].clone(), diff(b, &state_letter(x)).unwrap_or(num(0.0))));
                    }
                }
                row.push(some(&if sum == num(0.0) { sum } else { mul(num(0.5), sum) })?);
            }
            curve.push(row);
        }
        Ok(Paths {
            from: s.from,
            fine: s.fine,
            states: s.states.len(),
            starts: s.starts.iter().map(|e| compile(e, &[random::SAMPLE])).collect::<Result<_, _>>()?,
            drift: s.drift.iter().map(|e| compile(e, &vars)).collect::<Result<_, _>>()?,
            noises: s.noises.iter().map(|(w, seed)| (*seed as u64, fieldnum::rng::name_id(&format!("#wiener{w}")))).collect(),
            spread: s.spread.iter().map(|own| own.iter().map(some).collect()).collect::<Result<_, _>>()?,
            curve,
            meanings,
            affine: (0..s.states.len()).map(|k| affine::of(s, k, params).map(Rc::new)).collect(),
            integrals,
            blocks: RefCell::default(),
        })
    }

    /// 値の無い表（決めていない文字のある積分の、式の意味だけ）
    fn blank(of: &Rc<Integral>) -> Paths {
        Paths {
            from: 0,
            fine: 0,
            states: 0,
            starts: Vec::new(),
            drift: Vec::new(),
            noises: Vec::new(),
            spread: Vec::new(),
            curve: Vec::new(),
            meanings: vec![(Meaning::Integral(of.clone()), "sdewhole".into())],
            affine: vec![None],
            integrals: Vec::new(),
            blocks: RefCell::default(),
        }
    }

    fn step_size(&self) -> f64 {
        0.5f64.powi(self.fine as i32)
    }

    /// 1 段進める
    fn advance(&self, b: &mut Block) {
        let (n, h) = (b.size, self.step_size());
        let per = 1i64 << self.fine;
        let (unit, at) = (self.from + b.step.div_euclid(per), b.step.rem_euclid(per) as u32);
        let gains: Vec<Vec<f64>> = b.motions.iter_mut().map(|m| m.gain(unit, at, b.base, self.fine)).collect();
        let t = self.from as f64 + b.step as f64 * h;
        let run = |progs: &[Program], t: f64, x: &[f64]| -> Vec<f64> {
            let time = vec![t; n];
            let inputs: Vec<&[f64]> = std::iter::once(time.as_slice()).chain(x.chunks_exact(n)).collect();
            let mut out = vec![0.0; n * progs.len()];
            progs.iter().zip(out.chunks_exact_mut(n)).for_each(|(p, o)| p.eval_batch_real(&inputs, o));
            out
        };
        let moved = |x: &[f64], k: &[f64], h: f64| -> Vec<f64> { x.iter().zip(k).map(|(x, k)| x + h * k).collect() };
        let x = &b.now;
        let k1 = run(&self.drift, t, x);
        let k2 = run(&self.drift, t + 0.5 * h, &moved(x, &k1, 0.5 * h));
        let k3 = run(&self.drift, t + 0.5 * h, &moved(x, &k2, 0.5 * h));
        let k4 = run(&self.drift, t + h, &moved(x, &k3, h));
        let mut next: Vec<f64> = (0..x.len()).map(|i| x[i] + h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])).collect();
        for (k, own) in next.chunks_exact_mut(n).enumerate() {
            for (m, gains) in gains.iter().enumerate() {
                if let Some(p) = &self.spread[k][m] {
                    let c = run(std::slice::from_ref(p), t, x);
                    own.iter_mut().enumerate().for_each(|(i, v)| *v += c[i] * gains[i]);
                }
                if let Some(p) = &self.curve[k][m] {
                    let c = run(std::slice::from_ref(p), t, x);
                    // √ の中を 0 に切った所では、傾きが決まらない（0 × ∞）。そこは 1 次の項だけ
                    own.iter_mut().enumerate().filter(|(i, _)| c[*i].is_finite()).for_each(|(i, v)| *v += c[i] * (gains[i] * gains[i] - h));
                }
            }
        }
        for i in &self.integrals {
            let own = &mut next[i.column * n..(i.column + 1) * n];
            let old = &x[i.column * n..(i.column + 1) * n];
            if b.step < i.first {
                own.copy_from_slice(old);
                continue;
            }
            let mut put = |p: &Option<Program>, by: &dyn Fn(usize) -> f64| {
                if let Some(p) = p {
                    let c = run(std::slice::from_ref(p), t, x);
                    own.iter_mut().enumerate().filter(|(i, _)| c[*i].is_finite()).for_each(|(i, v)| *v += c[i] * by(i));
                }
            };
            for (m, g) in gains.iter().enumerate() {
                put(&i.cross[m], &|j| 0.5 * h * g[j]);
                put(&i.cubic[m], &|j| g[j] * (g[j] * g[j] - 3.0 * h));
            }
            put(&i.lift, &|_| h * h);
            // 初めの段だけは、値の無い端（t^{−1/4} の 0）を飛ばす
            if b.step == i.first {
                own.iter_mut().zip(old).filter(|(v, _)| !v.is_finite()).for_each(|(v, o)| *v = *o);
            }
        }
        b.last = std::mem::replace(&mut b.now, next);
        b.step += 1;
        if b.rows.len() == b.step as usize * b.now.len() && b.rows.len() + b.now.len() <= KEPT_ROWS.max(2 * b.now.len()) {
            b.rows.extend(b.now.iter().map(|v| *v as f32));
        }
    }

    fn block(&self, base: usize, size: usize) -> Block {
        let samples: Vec<f64> = (base..base + size).map(|k| k as f64).collect();
        let mut now = vec![0.0; size * self.states];
        self.starts.iter().zip(now.chunks_exact_mut(size)).for_each(|(p, o)| p.eval_batch_real(&[&samples], o));
        let motions = self.noises.iter().map(|(seed, name)| Motion::new(*seed, *name, size, self.fine)).collect();
        Block { base, size, rows: now.iter().map(|v| *v as f32).collect(), step: 0, last: now.clone(), now, motions }
    }

    /// 時刻 `t`（段の間は直線でつなぐ）の、量 `state` の値
    pub(super) fn at(&self, state: usize, t: f64, sample: usize) -> f64 {
        let s = (t - self.from as f64) / self.step_size();
        // 段の番号の丸め
        let s = if (s - s.round()).abs() < 1e-7 { s.round() } else { s };
        if !(s >= 0.0 && s < 1e12) || state >= self.states {
            return f64::NAN;
        }
        let (k, part) = (s.floor() as i64, s.fract());
        let last = if part > 0.0 { k + 1 } else { k };
        let (base, size) = random::block_of(sample);
        let mut blocks = self.blocks.borrow_mut();
        let found = blocks.iter().rposition(|b| b.base == base);
        let at = match found {
            Some(at) => at,
            None => {
                while !blocks.is_empty() && blocks.iter().map(|b| b.rows.len()).sum::<usize>() > KEPT_NUMBERS {
                    blocks.remove(0);
                }
                blocks.push(self.block(base, size));
                blocks.len() - 1
            }
        };
        let b = &mut blocks[at];
        let width = b.now.len();
        let column = state * size + sample - base;
        let kept = |b: &Block, k: i64| b.rows.get(k as usize * width + column).map(|v| f64::from(*v));
        let there = |b: &Block, k: i64| k == b.step || k + 1 == b.step || kept(b, k).is_some();
        if b.step >= last && !(there(b, k) && there(b, last)) {
            // 覚えていない、通り過ぎた段: 初めからやり直す
            *b = self.block(base, size);
        }
        while b.step < last && kept(b, last).is_none() {
            self.advance(b);
        }
        let value = |k: i64| if b.step == k { b.now[column] } else if b.step == k + 1 { b.last[column] } else { kept(b, k).unwrap_or(f64::NAN) };
        let v = value(k);
        if part > 0.0 { v + part * (value(last) - v) } else { v }
    }
}

/// 命令 `Func::RandAt`（種類 [`PATH`]）の値。`v` は種類の次から
pub(super) fn path_at(v: &[f64]) -> f64 {
    match random::table(v[0] as u64).as_deref() {
        Some(Table::Paths(p)) if v[5] >= 0.0 => p.at(v[1] as usize, v[4], v[5] as usize),
        _ => f64::NAN,
    }
}

/// 過程 `name` の表の番号と、その中の番号・初めの時刻
fn paths(name: &str, params: &Params) -> Result<(u64, usize, i64, System), String> {
    let s = system(name, params)?;
    let mut all: Vec<&Expr> = s.starts.iter().chain(&s.drift).collect();
    s.spread.iter().for_each(|own| all.extend(own));
    let key = format!("sde{}", timing::digest(&[&s.states, &s.from, &s.noises, &s.fine, &random::print_of(&all, params)]));
    // 使ったスライダーを数える
    let mut used = Vec::new();
    all.iter().for_each(|e| e.collect_vars(&mut used));
    used.retain(|v| params.contains_key(v));
    crate::expand::note_params(&used);
    let id = table_of(&key, || Paths::new(&s, params).map(Table::Paths))?;
    Ok((id, 0, s.from, s))
}

/// 式の中の `X_(t)`・`X_1`
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let Some(index) = of.index else {
        return Err(format!("{0} は時刻 t ごとの値なので、{0}_t や {0}_1 のように時刻を付けてください", of.name));
    };
    if !of.args.is_empty() {
        return Ok(None);
    }
    crate::expand::note_used(claim.name());
    let at = x.scalar(index)?;
    // 初めの値がまだ無いときの X_0 は、決めていない文字のまま（行 X_0 = 1 が、スライダーになるように）
    let known = |c: &Claim| is_noise(of.name) || held(c).is_some_and(|r| r.name != of.name || !r.starts.is_empty());
    if random::constant(&at, x.params) == Some(0.0) && !known(claim) && (0..=50).all(|k| random::start_of(of.name, k, x.params).is_none()) {
        return Ok(None);
    }
    let (id, column, from, _) = paths(of.name, x.params)?;
    let at = match random::constant(&at, x.params) {
        Some(v) if v < from as f64 => return Err(format!("{0} は時刻 {from} から始まるので、{0}_t の t は {from} 以上にしてください（今は {1}）", of.name, short(v))),
        Some(v) if !super::stochastic::keeps_letters() => num(v),
        _ => at,
    };
    let sample = random::sample_expr();
    Ok(Some(Val::S(rand_node(vec![num(PATH as f64), num(id as f64), num(column as f64), num(0.0), num(0.0), at, sample]))))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 方程式の行と、過程だけの式の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = current_defs();
    if let Some(own) = defs.views.iter().find(|c| c.line.trim() == row.source && is_process(c)) {
        let name = own.name().to_string();
        OWN.with(|o| *o.borrow_mut() = Some(name.clone()));
        let out = if is_wiener(own) { wiener_scene(row, own) } else { equation_scene(row, own, &name) };
        OWN.with(|o| *o.borrow_mut() = None);
        return out.map(Shaped::Scene);
    }
    if !row.source.contains("_(t)") || !defs.views.iter().any(|c| is_process(c) || super::arrivals::is_counting(c)) {
        // 名前がスライダーと同じ方程式の行
        if row.source.starts_with('d') && read(row.source, &|_| false).is_some_and(|r| row.params.contains_key(&r.name)) {
            return Err("過程の名前と同じ名前のスライダーがあります。スライダーの行を消すか、別の文字にしてください".into());
        }
        return Ok(Shaped::No);
    }
    process(row).map(|s| s.map_or(Shaped::No, Shaped::Scene))
}

/// 宣言の行 `W∼{Brown}`
fn wiener_scene(row: &Row, own: &Claim) -> Result<Scene, String> {
    if let Some(pair) = super::stochastic::correlated::canonical(&own.line) {
        return pair_scene(row, &pair);
    }
    let at = |n: &String| Expr::Index { name: n.clone(), index: Box::new(Expr::Var("t".into())) };
    let parts = own.names.iter().take(3).map(|n| random::all(|| crate::expand::expand(&at(n), row.params))).collect::<Result<Vec<_>, _>>()?;
    let names = own.names.iter().map(|n| format!("{}_t", crate::expand::screen_name(n))).collect::<Vec<_>>().join("・");
    let mut s = drawn(row, &parts, 0, &format!("ブラウン運動 {names} の道"), false)?;
    s.note("0 から始まり、増え W_t − W_s は平均 0・分散 t − s の正規分布（重ならない時間の増えは独立）");
    let seed = row.settings.number("seed", 1.0).abs().floor();
    s.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
    Ok(s)
}

/// 相関のある 2 つのブラウン運動の行: 平面の道 $(W_t,B_t)$
fn pair_scene(row: &Row, pair: &super::stochastic::correlated::Pair) -> Result<Scene, String> {
    let e = crate::expand::expand(&crate::parser::parse_with(&pair.rho, &crate::expand::names()).map_err(|e| e.to_string())?, row.params)?;
    let rho = random::constant(&e, row.params).ok_or_else(|| crate::eval::param_error_in(&e, &[], row.params).unwrap_or_else(|| "相関 ρ は、時刻によらない 1 つの数にしてください".into()))?;
    if !(-1.0..=1.0).contains(&rho) {
        return Err(format!("相関 ρ は −1 以上 1 以下にしてください（今は {}）", short(rho)));
    }
    let [a, b] = &pair.names;
    let at = |n: &str| Expr::Index { name: n.into(), index: Box::new(Expr::Var("t".into())) };
    let whole = |n: &String| current_defs().views.get(n).is_some_and(is_wiener);
    // 2 つ目以降は、独立なブラウン運動の和（一覧の行と同じ直し方）
    let first = random::all(|| crate::expand::expand(&at(a), row.params));
    let parts = match (whole(a), first) {
        (true, Ok(w)) => {
            let other = random::all(|| crate::expand::expand(&at(&format!("{b}perp")), row.params));
            match other {
                Ok(z) => vec![w.clone(), add(mul(e.clone(), w), mul(Expr::Call(Func::Sqrt, vec![add(num(1.0), neg(mul(e.clone(), e.clone())))]), z))],
                Err(_) => return Err("この相関は、ほかの相関の行と合わせて決まります".into()),
            }
        }
        _ => {
            let mut s = Scene::new(format!("ブラウン運動 {a}_t・{b}_t の相関 {}", short(rho)));
            s.note("ほかの相関の行と合わせて、3 つ以上のブラウン運動を決めました");
            return Ok(s);
        }
    };
    let mut s = drawn(row, &parts, 0, &format!("相関 {} のブラウン運動 ({a}_t, {b}_t) の平面の道", short(rho)), false)?;
    s.note(format!("同じ時刻の増えの相関が {0}: d{a}_t d{b}_t = {0} dt、Cov({a}_s, {b}_t) = {0}·min(s, t)。1 つずつは標準ブラウン運動", short(rho)));
    let seed = row.settings.number("seed", 1.0).abs().floor();
    s.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
    Ok(s)
}

fn equation_scene(row: &Row, own: &Claim, name: &str) -> Result<Scene, String> {
    let (_, _, from, s) = paths(name, row.params)?;
    let t = Expr::Var("t".into());
    let e = Expr::Index { name: name.into(), index: Box::new(t) };
    let parts = vec![random::all(|| crate::expand::expand(&e, row.params))?];
    let still = s.still(row.params);
    let mut scene = drawn(row, &parts, from, &format!("{name}_t の道"), still)?;
    let h = if s.fine == 0 { "1".to_string() } else { format!("1/{}", timing::count_text(2f64.powi(s.fine as i32))) };
    scene.note(if still { format!("ブラウン運動の項が無いので、ふつうの微分方程式の解（刻み {h}。4 次のルンゲ・クッタ法）") } else { format!("刻み {h}（⚙ で変えても、ブラウン運動の道は同じ）。伊藤の意味の積分") });
    if s.cut {
        scene.note("√ の中が刻みの誤差で負になった所は 0 とみました");
    }
    if row.view[1] - row.view[0] < 64.0 * 0.5f64.powi(s.fine as i32) {
        scene.note("見えている時刻の幅に比べて刻みが粗いので、⚙ の刻みを細かくしてください");
    }
    if !still {
        if let Some(raw) = held(own) {
            // 種は、ブラウン運動を決めた行（[`claim`]）にある
            if own.names.len() > 1 || raw.noises.iter().all(|w| current_defs().views.get(w).is_none_or(|c| c.name() == name || !is_process(c))) {
                let seed = row.settings.number("seed", 1.0).abs().floor();
                scene.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
            } else if let Some(c) = raw.noises.iter().find_map(|w| current_defs().views.get(w).cloned()) {
                scene.note(format!("ブラウン運動は d{}_t の行と同じ道です（引き直すのも、その行のボタン）", c.name()));
            }
        }
    }
    Ok(scene)
}

/// 過程から作った過程の行 $M_t=N_t-2t$ の、左辺と右辺の文
fn rule(l: &str) -> Option<(String, String)> {
    let (left, right) = l.split_once('=')?;
    let name = left.trim().strip_suffix("_(t)")?;
    let plain = name.starts_with(|c: char| c.is_ascii_uppercase()) && name[1..].bytes().all(|b| b.is_ascii_digit());
    (plain && right.contains("_(t)") && !right.contains(['=', '<', '>', '≤', '≥', '∈', '∼'])).then(|| (format!("{name}_(t)"), right.trim().to_string()))
}

/// 式の中の、作った過程 $M_t$ を、その右辺の式に
pub(super) fn made(source: &str, lines: &[&str]) -> String {
    let mut out = source.to_string();
    // 微分の方程式 dX_t=…・宣言 W_t∼… で決まっている名前の X_t=… は、作った過程でなく、等しいかを聞く文
    let decided = |name: &str| lines.iter().any(|l| {
        let t: String = l.split_whitespace().collect();
        t.starts_with(&format!("d{name}=")) || t.contains('∼') && t.split('∼').next().is_some_and(|h| h.contains(name.trim_end_matches("_(t)")))
    });
    let rules: Vec<(String, String)> = lines.iter().filter_map(|l| rule(l)).filter(|r| !decided(&r.0)).collect();
    // 作った過程から作った過程も。自分自身を使う定義で終わらなくならないように、行の数まで
    for _ in 0..rules.len() {
        let Some((name, right)) = rules.iter().find(|r| out.contains(&r.0) && !r.1.contains(&r.0)) else { break };
        out = out.replace(name, &format!("({right})"));
        if out.len() > 10_000 {
            return source.to_string();
        }
    }
    out
}

/// 過程だけの式の行 $X_t^2$・$(X_t,Y_t)$・$W_t$（ほかの座標や関係のある行なら `None`）
fn process(row: &Row) -> Result<Option<Scene>, String> {
    let defs = current_defs();
    let source = made(&rule(row.source).map_or(row.source.to_string(), |r| r.1), &defs.views.lines());
    let Ok(chains) = crate::parser::parse_system_with(&source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let ([], [e]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return Ok(None) };
    let mut names = Vec::new();
    random::walk(e, &mut |n| {
        if let Expr::Index { name, index } = n {
            if **index == Expr::Var("t".into()) && defs.views.get(name).is_some_and(|c| is_process(c) || super::arrivals::is_counting(c)) {
                names.push(name.clone());
            }
        }
        false
    });
    if names.is_empty() || row.params.contains_key("t") {
        return Ok(None);
    }
    let parts = match random::all(|| crate::expand::expand(e, row.params))? {
        Expr::Tuple(items) => items,
        e => vec![e],
    };
    if parts.len() > 3 || parts.iter().any(|p| random::free_vars(p, row.params).iter().any(|v| v != "t") || matches!(p, Expr::Tuple(_) | Expr::List(..))) {
        return Ok(None);
    }
    // 時刻が残らない式（E[…]・P(…) の値や、積分の値）は、ほかの行
    if !parts.iter().any(|p| p.uses_var("t")) {
        return Ok(None);
    }
    let (mut from, mut still) = (i64::MIN, true);
    for n in &names {
        if defs.views.get(n).is_some_and(super::arrivals::is_counting) {
            (from, still) = (from.max(0), false);
            continue;
        }
        let (_, _, start, s) = paths(n, row.params)?;
        from = from.max(start);
        still &= s.still(row.params);
    }
    let title = match parts.len() {
        1 => "時刻ごとの値の道",
        2 => "平面の道",
        _ => "空間の道",
    };
    // 揺れの無い方程式の組・乱数の入らない式は 1 本の線
    let still = still || !parts.iter().any(random::random);
    drawn(row, &parts, from, title, still).map(Some)
}

/// 時刻 1 つの、標本の平均・標準偏差・分位
#[derive(Clone)]
struct Moment {
    t: f64,
    mean: Vec<f64>,
    sd: f64,
    marks: [f64; 3],
}

/// 途中まで進めた絵
#[derive(Clone, Default)]
struct Course {
    /// 時刻ごとの、道（太い 1 本と重ねる分）の値。成分ごとに本数ずつ
    paths: Vec<Vec<f64>>,
    moments: Vec<Moment>,
    lost: usize,
}

/// 量 `parts`（時刻 `t` の式）の道の束・平均・帯と、時刻の ▶
pub(super) fn drawn(row: &Row, parts: &[Expr], from: i64, title: &str, still: bool) -> Result<Scene, String> {
    use timing::Resumed;
    let size = parts.len();
    let until = row.settings.number("until", 0.0);
    let start = from as f64;
    let end = if until > start {
        until
    } else if size == 1 && row.flat && row.view[1] > start {
        row.view[1]
    } else {
        start + 10.0
    };
    let mut s = Scene::new(format!("{title}（t = {}〜{}）", short(start), short(end)));
    let progs = parts.iter().map(|p| row.compile(p, &["t", random::SAMPLE])).collect::<Result<Vec<_>, _>>()?;
    if !row.draw {
        return Ok(s);
    }
    let copies = if still { 1 } else { row.settings.number("copies", COPIES).max(1.0).floor() as usize };
    let sample = random::single_sample().unwrap_or(0) as usize;
    let count = if still { 0 } else { random::count(DRAWN) };
    let band = [("bandFrom", BAND[0]), ("bandTo", BAND[1])].map(|(k, d)| (row.settings.number(k, d) / 100.0).clamp(0.0, 1.0));
    let band = [band[0].min(band[1]), band[0].max(band[1])];
    // 時刻: 道の点は等間隔、平均の線はその一部
    let steps = if row.coarse { PATH_POINTS / 4 } else { PATH_POINTS };
    let times: Vec<f64> = (0..=steps).map(|k| start + (end - start) * k as f64 / steps as f64).collect();
    let every = (steps / if row.coarse { MOMENTS / 4 } else { MOMENTS }).max(1);
    let samples: Vec<f64> = (sample..sample + copies).chain(0..count).map(|k| k as f64).collect();
    let refs: Vec<&Expr> = parts.iter().collect();
    let key = format!("sdedraw{}", timing::digest(&[&random::print_of(&refs, row.params), &start, &end, &copies, &sample, &count, &band, &steps]));
    let mut c = match timing::resume::<Course>(&key) {
        Resumed::Done(c) | Resumed::Paused(c) => c,
        Resumed::Continue(c) => c.unwrap_or_default(),
    };
    let job = timing::job();
    while c.paths.len() < times.len() {
        let k = c.paths.len();
        let full = k % every == 0 || k + 1 == times.len();
        let who = if full { &samples[..] } else { &samples[..copies] };
        let time = vec![times[k]; who.len()];
        let values: Vec<Vec<f64>> = progs
            .iter()
            .map(|p| {
                let mut out = vec![0.0; who.len()];
                p.eval_batch_real(&[&time, who], &mut out);
                out
            })
            .collect();
        c.paths.push(values.iter().flat_map(|v| v[..copies].iter().copied()).collect());
        if full && count > 0 {
            let good: Vec<usize> = (copies..who.len()).filter(|&i| values.iter().all(|v| v[i].is_finite())).collect();
            let m = good.len() as f64;
            let mean: Vec<f64> = values.iter().map(|v| good.iter().map(|&i| v[i]).sum::<f64>() / m).collect();
            let var = values.iter().zip(&mean).map(|(v, mean)| good.iter().map(|&i| (v[i] - mean).powi(2)).sum::<f64>() / m).sum::<f64>();
            let marks = if size == 1 && !good.is_empty() {
                let mut v: Vec<f64> = good.iter().map(|&i| values[0][i]).collect();
                v.sort_by(f64::total_cmp);
                [band[0], 0.5, band[1]].map(|p| fieldnum::spread::quantile(&v, p))
            } else {
                [f64::NAN; 3]
            };
            c.lost = c.lost.max(count - good.len());
            c.moments.push(Moment { t: times[k], mean, sd: var.sqrt(), marks });
        }
        if k > 2 && c.paths.len() < times.len() && job.out_of_time() {
            timing::note_unfinished(&format!("t = {} まで", short(times[k])));
            break;
        }
    }
    // 1 次式の方程式の過程は、平均と分散が式で書ける（標本の数は使わない）
    let law = if size == 1 && !still { random::increments::course(&parts[0], row.params) } else { None };
    if let Some(law) = &law {
        let run = |e: &Expr, t: f64| -> f64 { random::constant(&e.substitute(&|v| (v == "t").then(|| num(t))), row.params).unwrap_or(f64::NAN) };
        for m in &mut c.moments {
            let (mean, sd) = (run(&law.mean, m.t), run(&law.var, m.t).max(0.0).sqrt());
            (m.mean, m.sd) = (vec![mean], sd);
            if law.normal {
                m.marks = [band[0], 0.5, band[1]].map(|p| if sd == 0.0 { mean } else { mean + sd * random::normal_level(p) });
            }
        }
    }
    let done = c.paths.len();
    let place = |t: f64, v: &dyn Fn(usize) -> f64| -> P3 {
        let p: Vec<f64> = if size == 1 { vec![t, v(0)] } else { (0..size).map(v).collect() };
        if p.iter().all(|v| v.is_finite()) { row.place(&p) } else { BREAK }
    };
    let at = |k: usize, i: usize| place(times[k], &|c_| c.paths[k][c_ * copies + i]);
    let mut tracks: Vec<Track> = Vec::new();
    // コマの時刻（道の点の番号）
    let frames: Vec<usize> = {
        let n = done.min(if row.coarse { 24 } else { FRAMES } + 1);
        (0..n).map(|j| if n > 1 { j * (done - 1) / (n - 1) } else { 0 }).collect()
    };
    if size == 1 && !c.moments.is_empty() {
        let line = |k: usize| -> Vec<P3> { c.moments.iter().map(|m| place(m.t, &|_| m.marks[k])).collect() };
        let (low, high) = (line(0), line(2));
        let fill: Vec<P3> = low.windows(2).zip(high.windows(2)).filter(|(a, b)| a.iter().chain(*b).all(|p| p[0].is_finite())).flat_map(|(a, b)| [a[0], a[1], b[1], a[0], b[1], b[0]]).collect();
        s.fill(Layer::new(Role::Aux, &fill).named(&format!("{}〜{} % の帯", short(100.0 * band[0]), short(100.0 * band[1]))));
        let mut edge = low;
        edge.push(BREAK);
        edge.extend(high);
        s.line(Layer::new(Role::Faint, &edge));
    }
    if copies > 1 {
        // 時刻の順に並べて、▶ では初めの方だけを見せる
        let (mut points, mut pieces, mut tags, mut ends) = (Vec::new(), Vec::new(), Vec::new(), vec![0usize]);
        for w in frames.windows(2) {
            for i in 1..copies {
                pieces.push(points.len() as u32);
                tags.push(format!("道 {} 本目", sample + i + 1));
                points.extend((w[0]..=w[1]).map(|k| at(k, i)));
                points.push(BREAK);
            }
            ends.push(points.len());
        }
        let layer = s.line(Layer { pieces, tags, ..Layer::new(Role::Aux, &points) }.named("ほかの道"));
        tracks.push(Track { target: Target::Lines(layer), part: Part::Shown, data: ends.iter().flat_map(|e| [0.0, *e as f64]).collect() });
    }
    let main: Vec<P3> = (0..done).map(|k| at(k, 0)).collect();
    let layer = s.line(Layer::new(Role::Main, &main).named(if still { "値" } else { "道" }));
    tracks.push(Track { target: Target::Lines(layer), part: Part::Shown, data: frames.iter().flat_map(|k| [0.0, *k as f64 + 1.0]).collect() });
    if !c.moments.is_empty() {
        let mean: Vec<P3> = c.moments.iter().map(|m| place(m.t, &|k| m.mean[k])).collect();
        s.line(Layer::new(Role::Result, &mean).named("平均"));
    }
    // 道の先の点
    let last = frames.last().copied().unwrap_or(0);
    let tips = |k: usize| -> Vec<P3> { (0..copies).map(|i| at(k, i)).collect() };
    if size > 1 && copies > 1 {
        let others = |k: usize| tips(k)[1..].to_vec();
        let layer = s.point(Layer::new(Role::Aux, &others(last)));
        tracks.push(Track { target: Target::Points(layer), part: Part::All, data: frames.iter().flat_map(|k| others(*k)).flatten().collect() });
    }
    let layer = s.point(Layer::new(Role::Main, &tips(last)[..1]));
    tracks.push(Track { target: Target::Points(layer), part: Part::All, data: frames.iter().flat_map(|k| tips(*k)[0]).collect() });
    // 有効数字 4 桁（標本の揺れより細かい桁は出さない）。▶ とスライダーで行の数が変わらないように、1 行に収まる長さにする
    let rough = super::spread::rough;
    let of = |m: &Moment| {
        if size == 1 { format!("平均 {}、標準偏差 {}", rough(m.mean[0]), rough(m.sd)) } else { format!("平均からの遠さ {}", rough(m.sd)) }
    };
    if let Some(m) = c.moments.last() {
        let count = timing::count_text(count as f64);
        s.note(if let Some(law) = &law {
            // 初めの値のスライダー X0 は、画面の字 X_0 で
            let shown = |e: &Expr| {
                let mut vars = Vec::new();
                e.collect_vars(&mut vars);
                let text = super::stochastic::plain(e, row.params)?;
                let text = vars.iter().filter(|v| v.ends_with(|c: char| c.is_ascii_digit())).fold(text, |t, v| t.replace(v.as_str(), &crate::expand::screen_name(v)));
                (text.chars().count() <= 60).then_some(text)
            };
            match (shown(&law.mean), shown(&law.var)) {
                (Some(m), Some(v)) => format!("平均 {m}、分散 {v}（標本でなく、方程式から{}）", if law.normal { "。帯も正規分布から" } else { "" }),
                _ => format!("t = {} の平均 {}、分散 {}（標本でなく、方程式から{}）", short(m.t), short(m.mean[0]), short(m.sd * m.sd), if law.normal { "。帯も正規分布から" } else { "" }),
            }
        } else if size == 1 { format!("t = {} の分散 {}（標本 {count} 個から）", short(m.t), rough(m.sd * m.sd)) } else { format!("平均の線と遠さ（2 乗の平均の √）は標本 {count} 個から") });
    }
    if copies > 1 {
        s.note(format!("道 {copies} 本。太い線は {} 本目{}", sample + 1, if size == 1 { format!("、帯は時刻ごとの {}〜{} % の範囲", short(100.0 * band[0]), short(100.0 * band[1])) } else { String::new() }));
    }
    if c.lost > 0 {
        s.note(format!("途中で値が決まらなくなった道があります（標本 {} 個のうち {} 個。平均と帯では除きました）", timing::count_text(count as f64), timing::count_text(c.lost as f64)));
    }
    if frames.len() > 1 {
        let texts = frames
            .iter()
            .map(|&k| {
                let near = c.moments.iter().rev().find(|m| m.t <= times[k] + 1e-12);
                let own = (0..size).map(|j| rough(c.paths[k][j * copies])).collect::<Vec<_>>().join(", ");
                let own = if size == 1 { own } else { format!("({own})") };
                format!("t = {}：道 {own}{}", rough(times[k]), near.map_or(String::new(), |m| format!("、{}", of(m))))
            })
            .collect();
        s.frames = Some(Frames { name: "t".into(), times: frames.iter().map(|k| times[*k]).collect(), at: frames.len() - 1, tracks, texts });
    }
    if c.moments.len() > 1 {
        let mut series = Vec::new();
        if size == 1 {
            series.push(Series { name: "平均".into(), ys: c.moments.iter().map(|m| m.mean[0]).collect() });
        }
        series.push(Series { name: if size == 1 { "標準偏差" } else { "平均からの遠さ" }.into(), ys: c.moments.iter().map(|m| m.sd).collect() });
        s.graphs.push(MiniSeries {
            title: if size == 1 { "平均と標準偏差の移り変わり" } else { "広がりの移り変わり" }.into(),
            xs: c.moments.iter().map(|m| m.t).collect(),
            series,
            log: [false, false],
            follow: if frames.len() > 1 { Follow::Frames } else { Follow::None },
        });
    }
    timing::save(&key, c, done >= times.len());
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(line: &str) -> Option<(String, String, Vec<String>, usize)> {
        read(line, &|n| n == "Y").map(|r| (r.name, r.right.split_whitespace().collect::<Vec<_>>().join(" "), r.noises, r.starts.len()))
    }

    #[test]
    fn equations_are_read_from_the_text() {
        let some = |a: &str, b: &str, w: &[&str], n: usize| Some((a.to_string(), b.to_string(), w.iter().map(|s| s.to_string()).collect::<Vec<_>>(), n));
        assert_eq!(raw("dX_(t)=-X_(t) dt+0.5 dW_(t)"), some("X", "- {sdestate_X} {sdetime} +0.5 {sdenoise_W}", &["W"], 0));
        assert_eq!(raw("d X_(t)=0.1X_(t) d t+0.2X_(t) d W_(t)"), some("X", "0.1 {sdestate_X} {sdetime} +0.2 {sdestate_X} {sdenoise_W}", &["W"], 0));
        assert_eq!(raw("dX_(t)=Y_(t)dt+dB_(t)^((2)),X_0=3"), some("X", "{sdestate_Y} {sdetime} + {sdenoise_B2}", &["B2"], 1));
        assert_eq!(raw("dS_(t)= mu S_(t) dt"), some("S", "mu {sdestate_S} {sdetime}", &[], 0));
        assert_eq!(raw("dX_(t)=adt+bdW_(1,t)"), some("X", "a {sdetime} +b {sdenoise_W1}", &["W1"], 0));
        // 微分の記号の無い式・ほかの形
        for line in ["dX_(t)=X_(t)", "X_(t)=dt", "d mu =e^(-x)dx", "dx=-x dt+dW_(t)", "d(p,A)=1", "dX_(t)=dt=dW_(t)", "dX_(n)=dt", "dX_(t)=dt,Z_0=1"] {
            assert_eq!(raw(line), None, "{line}");
        }
    }

    /// 刻みを細かくしても、粗い目盛りの上の値は変わらない
    #[test]
    fn finer_steps_keep_the_same_motion() {
        let increments = |seed, name, unit, sample: usize, fine: u32| -> Vec<f64> {
            let mut m = Motion::new(seed, name, 1, fine);
            (0..1u32 << fine).map(|at| m.gain(unit, at, sample, fine)[0]).collect()
        };
        let sum = |v: &[f64], n: usize| v.chunks(v.len() / n).map(|c| c.iter().sum::<f64>()).collect::<Vec<_>>();
        let (a, b) = (increments(1, 2, 3, 4, 3), increments(1, 2, 3, 4, 8));
        sum(&b, 8).iter().zip(&a).for_each(|(p, q)| assert!((p - q).abs() < 1e-12));
        // 増えの分散は刻みの長さ、隣どうしは無関係
        let all: Vec<f64> = (0..4000).flat_map(|s| increments(1, 2, 0, s, 4)).collect();
        let var = all.iter().map(|v| v * v).sum::<f64>() / all.len() as f64;
        let next = all.windows(2).map(|w| w[0] * w[1]).sum::<f64>() / all.len() as f64;
        assert!((var * 16.0 - 1.0).abs() < 0.025 && (next * 16.0).abs() < 0.02, "{var} {next}");
    }
}
