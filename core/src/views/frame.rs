//! 動く標構: `frame(γ, a)`・面は `frame(S, (a, b))`（文書 25 の 2.7・FV10）。接線・法線・従法線の矢印と接触円、κ・τ のグラフ。
//!
//! - 曲線は、引数 1 つの関数の名前（文字は何でもよい）か、その場に書いた `(cos t, sin t)`。値は点（2・3 成分）・列ベクトル・複素数
//!   （実部と虚部）・実数の関数（グラフ `y = f(t)`）。微分は記号で 3 階まで（[`crate::diff`]）
//! - 位置 `a` の値（[`moving_frame`]）は毎回計算し、曲線の全体を使うもの（グラフ・縮閉線・矢印の長さ）は [`Samples`] に覚える。
//!   鍵に `a` を入れないので、`a` のスライダーを ▶ で動かしている間は計算し直さない
//! - ⚙ の値: `circle`（接触円。既定は入）・`evolute`（縮閉線）・`arrows`（空 = T・N・B、`motion` = 速度と加速度、`none`）・`length`（矢印の長さの倍率）
//! - テストは `core/tests/view_frame.rs`

use super::{unwritten, Arg, Row, Shaped};
use crate::diff::diff_n_marked;
use crate::eval::Program;
use crate::expand::Def;
use crate::parser::{uses_i, Expr};
use crate::scene::{Arrow, Follow, Layer, MiniSeries, Role, Scene, Series, BREAK, P3};
use crate::timing::{self, Resumed};
use std::rc::Rc;

/// 曲線・曲面の文字（利用者の文字・スライダーとぶつからない名前）
const VARS: [&str; 2] = ["#f0", "#f1"];
/// グラフ・縮閉線の点の数（動かしている間は 1/4）と、一度に計算する数
const SAMPLES: usize = 1600;
const CHUNK: usize = 100;
/// 向きが決まらないと見る大きさ（倍精度の丸めの誤差 10⁻¹⁶ より大きく、見える大きさよりずっと小さい）
const TINY: f64 = 1e-12;

/// `frame(γ, a)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let (shape, at) = match args.as_slice() {
        [shape, at] => (shape, at),
        [_] => return Err("位置も書いてください（frame(γ, a) の a。a はスライダーか数）".into()),
        _ => return Err("frame(γ, a) は、曲線の名前と位置の 2 つを書いてください（面は frame(S, (a, b))）".into()),
    };
    let at = position(row, at)?;
    let scene = match find(row, shape, at.len())? {
        Shape::Curve(c) => match at.as_slice() {
            [a] => curve_scene(row, &c, *a)?,
            _ => return Err(format!("曲線 {} の位置は、数 1 つにしてください（frame({0}, a)）", c.label)),
        },
        Shape::Surface(s) => match at.as_slice() {
            [a, b] => surface_scene(row, &s, [*a, *b])?,
            _ => return Err(format!("曲面 {} の位置は、数の組 (a, b) にしてください（frame({0}, (a, b))）", s.label)),
        },
    };
    Ok(Shaped::Scene(scene))
}

// ---------------------------------------------------------------------------
// 引数を読む
// ---------------------------------------------------------------------------

enum Shape {
    Curve(Curve),
    Surface(Surface),
}

struct Curve {
    /// 画面に出す名前（その場に書いた曲線は空）
    label: String,
    /// 平面の曲線か（成分が 2 つ）
    plane: bool,
    /// 0〜3 階の導関数
    orders: Rc<[Components; 4]>,
    /// 文字の範囲
    range: (f64, f64),
    /// 覚えるときの鍵
    key: String,
}

struct Surface {
    label: String,
    /// S, S_u, S_v, S_uu, S_uv, S_vv
    parts: [Components; 6],
}

/// 点の成分の計算
enum Components {
    /// 成分ごとの式
    Real(Vec<Program>),
    /// 複素数の式 1 つ（実部と虚部が成分）
    Complex(Program),
}

impl Components {
    fn at(&self, inputs: &[&[f64]]) -> Vec<P3> {
        let n = inputs[0].len();
        let mut out = vec![[0.0; 3]; n];
        match self {
            Components::Real(progs) => {
                let mut v = vec![0.0; n];
                for (k, p) in progs.iter().enumerate() {
                    p.eval_batch_real(inputs, &mut v);
                    out.iter_mut().zip(&v).for_each(|(o, v)| o[k] = *v);
                }
            }
            Components::Complex(p) => {
                let mut v = vec![num_complex::Complex64::new(0.0, 0.0); n];
                p.eval_batch(inputs, &mut v);
                out.iter_mut().zip(&v).for_each(|(o, v)| *o = [v.re, v.im, 0.0]);
            }
        }
        out
    }
}

/// 位置の数（組なら 2 つ）。無いスライダーの誤りは、画面が「スライダーを足す」ボタンを出せる文のまま返す
fn position(row: &Row, arg: &Arg) -> Result<Vec<f64>, String> {
    row.exprs(&arg.text)?
        .iter()
        .map(|e| {
            let mut out = [f64::NAN];
            row.compile(e, &[]).map_err(own_words)?.eval_batch_real(&[], &mut out);
            if out[0].is_finite() { Ok(out[0]) } else { Err("位置は、有限の実数にしてください".into()) }
        })
        .collect()
}

/// 誤り「変数 'k' はここでは使えません（使える変数: #f0）」の後ろを、内部の名前を見せずに直し方にする（頭の文は画面がボタンに使う）
fn own_words(e: String) -> String {
    match e.split_once("（使える変数:") {
        Some((head, _)) => format!("{head}（スライダーの行を足してください）"),
        None => e,
    }
}

/// 計算エンジンの名前を画面の字に（`gamma` → γ、`gamma1` → γ₁）
fn label(name: &str) -> String {
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    let greek = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"), ("theta", "θ"),
        ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"), ("phi", "φ"), ("varphi", "φ"), ("chi", "χ"),
        ("psi", "ψ"), ("omega", "ω"), ("Gamma", "Γ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Omega", "Ω"), ("Sigma", "Σ"),
    ];
    let head = greek.iter().find(|(n, _)| *n == head).map_or(head.strip_prefix("vec_").unwrap_or(head), |(_, g)| g);
    let low = digits.chars().map(|c| c.to_digit(10).and_then(|v| char::from_u32(0x2080 + v)).unwrap_or(c));
    head.chars().chain(low).collect()
}

/// 引数が名前（`γ`・`γ_1`）か、名前に文字を付けたもの（`γ(t)`）なら、その名前
fn named(text: &str) -> Option<String> {
    let is_name = |n: &str| n.starts_with(char::is_alphabetic) && n.chars().all(|c| c.is_alphanumeric() || c == '_');
    let text = text.trim();
    let head = match text.strip_suffix(')').and_then(|t| t.split_once('(')) {
        Some((head, inner)) if inner.split(',').all(|v| is_name(&unwritten(v))) => head.trim(),
        Some(_) => return None,
        None => text,
    };
    let name = unwritten(head);
    (!head.contains("_(") && is_name(&name)).then_some(name)
}

fn var(k: usize) -> Expr {
    Expr::Var(VARS[k].into())
}

/// 成分ごとの式を、文字 `vars` でそれぞれ `ks` 回微分する（跳ぶ所の値は `NaN`）
fn derivative(value: &[Expr], vars: &[&str], ks: &[usize]) -> Result<Vec<Expr>, String> {
    let once = |es: Vec<Expr>, v: &str| es.iter().map(|e| diff_n_marked(e, v, 1)).collect::<Result<Vec<_>, _>>();
    vars.iter().zip(ks).flat_map(|(v, k)| std::iter::repeat_n(*v, *k)).try_fold(value.to_vec(), once).map_err(|e| {
        if e.contains("内部エラー") { "この式は微分できないので、標構を求められません".into() } else { e }
    })
}

/// 引数の曲線か曲面。`places` は位置の数の個数（その場に書いた式を、曲線と曲面のどちらに読むか）
fn find(row: &Row, arg: &Arg, places: usize) -> Result<Shape, String> {
    let name = named(&arg.text).filter(|n| !matches!(n.as_str(), "t" | "u" | "v") || crate::expand::current_defs().get(n).is_some());
    let (label, arity, value, range) = match name {
        Some(name) => {
            let shown = label(&name);
            let Some((arity, _)) = crate::expand::function_sides(&name) else {
                return Err(match crate::expand::current_defs().get(&name) {
                    Some(_) => format!("{shown} は曲線ではありません（{shown}(t) = (…, …) の形で決めてください）"),
                    None => format!("曲線 {shown} がありません（{shown}(t) = (cos t, sin t) のような行を足してください）"),
                });
            };
            if arity > 2 {
                return Err(format!("{shown} は引数が {arity} 個の関数なので、曲線（1 個）にも曲面（2 個）にもなりません"));
            }
            let value = row.expanded(&Expr::Apply { name: name.clone(), primes: 0, args: (0..arity).map(var).collect() })?;
            (shown, arity, value, range_of(row, &name))
        }
        None => {
            // その場に書いた式: 位置が 1 つなら t の曲線、2 つなら u, v の曲面
            let vars: &[&str] = if places == 2 { &["u", "v"] } else { &["t"] };
            let e = crate::parser::parse_with(&arg.text, &crate::expand::names()).map_err(|e| e.to_string())?;
            let e = e.substitute(&|n: &str| vars.iter().position(|v| *v == n).map(var));
            (String::new(), vars.len(), row.expanded(&e)?, (0.0, std::f64::consts::TAU))
        }
    };
    // 列ベクトル・行ベクトルは点と同じ
    let mut value = match value.as_slice() {
        [Expr::Matrix { rows, cols, items }] if *rows == 1 || *cols == 1 => items.clone(),
        _ => value,
    };
    if value.iter().any(|e| matches!(e, Expr::Matrix { .. } | Expr::Tuple(_) | Expr::List(..))) {
        return Err("曲線は、値が点 (…, …) になる式にしてください（行列・リストは使えません）".into());
    }
    let vars = &VARS[..arity];
    let real = |es: Vec<Expr>| -> Result<Components, String> { Ok(Components::Real(es.iter().map(|e| row.compile(e, vars).map_err(own_words)).collect::<Result<_, _>>()?)) };
    if arity == 2 {
        if value.len() == 1 {
            // 高さの関数 z = f(x, y)
            value = vec![var(0), var(1), value.remove(0)];
        }
        if value.len() != 3 {
            return Err(format!("曲面 {label} は、空間の点 (x, y, z) の 3 成分にしてください（今は {} 成分）", value.len()));
        }
        let order = |ks: &[usize]| real(derivative(&value, vars, ks)?);
        let parts = [order(&[0, 0])?, order(&[1, 0])?, order(&[0, 1])?, order(&[2, 0])?, order(&[1, 1])?, order(&[0, 2])?];
        return Ok(Shape::Surface(Surface { label, parts }));
    }
    let mut complex = false;
    if let [one] = value.as_slice() {
        // 虚数単位のある式で、値が実数でなければ、複素平面の曲線。ほかの 1 成分は関数のグラフ
        complex = uses_i(one) && {
            let p = row.compile(one, vars).map_err(own_words)?;
            let ts: Vec<f64> = (0..17).map(|k| range.0 + (range.1 - range.0) * (k as f64 + 0.37) / 17.0).collect();
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
            p.eval_batch(&[&ts], &mut out);
            out.iter().any(|z| z.re.is_finite() && z.im.is_finite() && crate::eval::as_real(*z).is_nan())
        };
        if !complex {
            let graph = vec![var(0), one.clone()];
            value = graph;
        }
    } else if !(2..=3).contains(&value.len()) {
        return Err(format!("曲線は、平面か空間の点（2 成分か 3 成分）にしてください（今は {} 成分）", value.len()));
    }
    let made = |k: usize| -> Result<Components, String> {
        let es = derivative(&value, vars, &[k])?;
        if complex { Ok(Components::Complex(row.compile(&es[0], vars).map_err(own_words)?)) } else { real(es) }
    };
    let place = made(0)?;
    let used: Vec<(String, String)> = match &place {
        Components::Real(ps) => ps.iter().flat_map(Program::used_params).cloned().collect::<Vec<_>>(),
        Components::Complex(p) => p.used_params().to_vec(),
    }
    .into_iter()
    .map(|n| (format!("{:?}", row.params.get(&n)), n))
    .collect();
    let key = timing::digest(&[&"frame", &value, &used, &range, &row.coarse]);
    // 微分した式は覚える（積分で書いた曲線は式が長く、位置 a が動くたびに微分し直すと重い）
    let shelf = format!("{key} 微分");
    let orders = match timing::resume::<Rc<[Components; 4]>>(&shelf) {
        Resumed::Done(o) => o,
        _ => Rc::new([place, made(1)?, made(2)?, made(3)?]),
    };
    timing::save(&shelf, orders.clone(), true);
    Ok(Shape::Curve(Curve { label, plane: complex || value.len() == 2, orders, range, key }))
}

/// 曲線の行の範囲の欄（画面が送る）。定義の文字（`γ(s)` の s）の範囲、無ければ 0〜2π
fn range_of(row: &Row, name: &str) -> (f64, f64) {
    let defs = crate::expand::current_defs();
    let own = match defs.get(name) {
        Some(Def::Function { args, .. }) => args.first().cloned(),
        _ => None,
    };
    let own = own.unwrap_or_else(|| "t".into());
    let settings = row.settings_of(name);
    settings
        .text(&format!("range.{own}"))
        .and_then(super::split_args)
        .and_then(|ends| match ends.as_slice() {
            [a, b] => Some((row.number(&a.text, "範囲").ok()?, row.number(&b.text, "範囲").ok()?)),
            _ => None,
        })
        .filter(|(a, b)| a < b)
        .or_else(|| crate::expand::param_range(&own).filter(|(a, b)| a < b))
        .unwrap_or((0.0, std::f64::consts::TAU))
}

// ---------------------------------------------------------------------------
// 標構の計算
// ---------------------------------------------------------------------------

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: P3) -> f64 {
    a[0].hypot(a[1]).hypot(a[2])
}

fn scaled(a: P3, k: f64) -> P3 {
    a.map(|v| v * k)
}

/// a + k b
fn plus(a: P3, k: f64, b: P3) -> P3 {
    [0, 1, 2].map(|j| a[j] + k * b[j])
}

fn finite(a: P3) -> bool {
    a.iter().all(|v| v.is_finite())
}

/// 決まらない向き
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// 全部決まる
    Nothing,
    /// 曲率が 0: 接線だけ決まる
    Normal,
    /// 速さが 0: どれも決まらない
    Tangent,
    /// 微分の値が無い
    Value,
}

/// 1 点での標構（[`moving_frame`]）
#[derive(Debug, Clone, Copy)]
pub struct Moving {
    pub missing: Missing,
    /// 接線・法線（曲がる側）・従法線。長さ 1 で互いに直交する。決まらないものは `NaN`
    pub t: P3,
    pub n: P3,
    pub b: P3,
    /// 速さ |γ′|
    pub speed: f64,
    /// 曲率 |γ′ × γ″| / |γ′|³（0 以上）
    pub kappa: f64,
    /// 捩率 det(γ′, γ″, γ‴) / |γ′ × γ″|²
    pub tau: f64,
}

/// 1〜3 階の導関数から標構を作る。`span` は曲線の文字の幅で、向きが決まるかを「その幅の間に見えるほど動くか・曲がるか」で見る
/// （文字の尺度や曲線の大きさには依らない）
pub fn moving_frame(d1: P3, d2: P3, d3: P3, span: f64) -> Moving {
    let none = [f64::NAN; 3];
    let speed = length(d1);
    let mut out = Moving { missing: Missing::Value, t: none, n: none, b: none, speed, kappa: f64::NAN, tau: f64::NAN };
    if !speed.is_finite() {
        return out;
    }
    let change = [length(d2) * span, length(d3) * span * span].into_iter().filter(|v| v.is_finite()).fold(0.0, f64::max);
    if speed <= TINY * change || speed == 0.0 {
        out.missing = Missing::Tangent;
        return out;
    }
    out.t = scaled(d1, 1.0 / speed);
    // 大きさの桁あふれを避けるため、d1 は長さ 1 にしてから掛ける
    let turn = cross(out.t, d2);
    let size = length(turn);
    if !size.is_finite() {
        return out;
    }
    out.kappa = size / speed / speed;
    if size <= TINY * length(d2) || size * span <= TINY * speed {
        out.missing = Missing::Normal;
        out.kappa = 0.0;
        return out;
    }
    out.missing = Missing::Nothing;
    out.b = scaled(turn, 1.0 / size);
    out.n = cross(out.b, out.t);
    out.tau = dot(out.b, d3) / size / speed;
    out
}

impl Curve {
    fn frames(&self, ts: &[f64]) -> Vec<(P3, P3, Moving)> {
        let [p, d1, d2, d3] = [0, 1, 2, 3].map(|k| self.orders[k].at(&[ts]));
        let span = self.range.1 - self.range.0;
        (0..ts.len())
            .map(|k| {
                let mut f = moving_frame(d1[k], d2[k], d3[k], span);
                if self.plane && f.missing == Missing::Nothing {
                    f.tau = 0.0;
                }
                (p[k], d2[k], f)
            })
            .collect()
    }

    /// グラフに書く曲率: 平面なら符号つき（左に曲がるなら正）
    fn shown_kappa(&self, f: &Moving) -> f64 {
        if self.plane && f.b[2] < 0.0 { -f.kappa } else { f.kappa }
    }

    /// 文字の範囲と、位置の大きさ（すぐ隣を見る幅に使う）
    fn reach(&self, a: f64) -> f64 {
        (self.range.1 - self.range.0).max(a.abs())
    }
}

/// 位置の手前と先の食い違い
enum Broken {
    No,
    /// 接線の向きが跳ぶ（折れている）
    Corner,
    /// 曲率が跳ぶ（手前と先の値）
    Bend(f64, f64),
}

/// 位置 a のすぐ手前と先を見る。隣を 1000 倍近づけても差が縮まらなければ、そこで跳んでいる
fn broken(c: &Curve, a: f64) -> Broken {
    let (far, close) = (1e-6 * c.reach(a), 1e-9 * c.reach(a));
    let f = c.frames(&[a - far, a - close, a + close, a + far]);
    let jump = |v: &dyn Fn(&Moving) -> P3| {
        let gap = |i: usize, j: usize| length(plus(v(&f[i].2), -1.0, v(&f[j].2)));
        (gap(1, 2), gap(0, 3))
    };
    let (near, wide) = jump(&|m| m.t);
    if near > 1e-3 && near > 0.5 * wide {
        return Broken::Corner;
    }
    let bend = |m: &Moving| if m.missing == Missing::Normal { [0.0; 3] } else { scaled(m.n, m.kappa) };
    let (near, wide) = jump(&bend);
    let (before, after) = (&f[1].2, &f[2].2);
    if near > 1e-3 * before.kappa.max(after.kappa) && near > 0.5 * wide {
        return Broken::Bend(c.shown_kappa(before), c.shown_kappa(after));
    }
    Broken::No
}

// ---------------------------------------------------------------------------
// 曲線の全体（グラフ・縮閉線）
// ---------------------------------------------------------------------------

/// 曲線の全体を等間隔に見たもの
#[derive(Debug, Clone, Default)]
struct Samples {
    at: Vec<P3>,
    kappa: Vec<f64>,
    tau: Vec<f64>,
    /// 接触円の中心（無ければ `NaN`）と、法線
    centers: Vec<P3>,
    normals: Vec<P3>,
    speeds: Vec<f64>,
    accelerations: Vec<f64>,
    /// 曲率が限りなく大きくなる、止まる点（グラフではそのすぐ近くを切る）
    stops: Vec<f64>,
}

/// 止まる点のまわりで、グラフを切る幅（範囲の割合）
const CUT: f64 = 0.015;

fn time_at(c: &Curve, n: usize, k: usize) -> f64 {
    if k == n { c.range.1 } else { c.range.0 + (c.range.1 - c.range.0) * k as f64 / n as f64 }
}

fn samples(c: &Curve, n: usize) -> Samples {
    let whole = |s: &Samples| s.at.len() == n + 1;
    let s = match timing::resume::<Samples>(&c.key) {
        Resumed::Done(s) | Resumed::Paused(s) => s,
        Resumed::Continue(s) => {
            let mut s = s.unwrap_or_default();
            let job = timing::job();
            while !whole(&s) {
                let from = s.at.len();
                let ts: Vec<f64> = (from..(from + CHUNK).min(n + 1)).map(|k| time_at(c, n, k)).collect();
                for (p, d2, f) in c.frames(&ts) {
                    s.at.push(p);
                    s.kappa.push(c.shown_kappa(&f));
                    s.tau.push(f.tau);
                    s.centers.push(if f.missing == Missing::Nothing { plus(p, 1.0 / f.kappa, f.n) } else { BREAK });
                    s.normals.push(f.n);
                    s.speeds.push(f.speed);
                    s.accelerations.push(length(d2));
                }
                if job.out_of_time() {
                    break;
                }
            }
            if whole(&s) {
                s.stops = stops(c, &s, n);
            }
            s
        }
    };
    timing::save(&c.key, s.clone(), whole(&s));
    if !whole(&s) {
        timing::note_unfinished(&format!("曲線の {} 点まで", timing::count_text(s.at.len() as f64)));
    }
    s
}

/// 速さが 0 になる位置: 速さの谷を三分探索で詰めて、まわりより 100 万倍遅いもの
fn stops(c: &Curve, s: &Samples, n: usize) -> Vec<f64> {
    let v = &s.speeds;
    let top = v.iter().copied().filter(|x| x.is_finite()).fold(0.0, f64::max);
    let speed = |t: f64| length(c.orders[1].at(&[&[t]])[0]);
    let step = (c.range.1 - c.range.0) / n as f64;
    let mut out = Vec::new();
    for k in 0..=n {
        let lower = |j: usize| v[k] <= v[j] || v[j].is_nan();
        // 1 目盛りの間に 0 まで下がれる遅さの谷だけ
        if !v[k].is_finite() || (k > 0 && !lower(k - 1)) || (k < n && !lower(k + 1)) || v[k] > 2.0 * s.accelerations[k] * step + 1e-6 * top {
            continue;
        }
        let (mut lo, mut hi) = (time_at(c, n, k.saturating_sub(1)), time_at(c, n, (k + 1).min(n)));
        for _ in 0..60 {
            let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if speed(p) <= speed(q) { hi = q } else { lo = p }
        }
        let t = 0.5 * (lo + hi);
        if speed(t).min(v[k]) <= 1e-6 * top && top > 0.0 {
            out.push(t);
        }
    }
    out
}

/// 値の並びの、小さいほうから 95 % の所（とびぬけて大きい所に縮尺を合わせない）
fn typical(v: &[f64]) -> f64 {
    let mut v: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() * 95 / 100).copied().unwrap_or(0.0)
}

/// 1 本の線だけの小さなグラフ。今の位置 a の正確な値も点に入れる
fn graph(c: &Curve, s: &Samples, n: usize, title: &str, values: &[f64], a: f64, now: f64) -> MiniSeries {
    let near_stop = |t: f64| s.stops.iter().any(|q| (t - q).abs() <= CUT * (c.range.1 - c.range.0));
    let mut xs: Vec<f64> = (0..=n).map(|k| time_at(c, n, k)).collect();
    let mut ys: Vec<f64> = (0..=n).map(|k| values.get(k).copied().unwrap_or(f64::NAN)).collect();
    if (c.range.0..=c.range.1).contains(&a) {
        let k = xs.partition_point(|x| *x < a);
        if xs.get(k) == Some(&a) {
            ys[k] = now;
        } else {
            xs.insert(k, a);
            ys.insert(k, now);
        }
    }
    xs.iter().zip(&mut ys).for_each(|(x, y)| if near_stop(*x) { *y = f64::NAN });
    MiniSeries { title: title.into(), xs, series: vec![Series { name: String::new(), ys }], follow: Follow::At(a), ..Default::default() }
}

// ---------------------------------------------------------------------------
// 描く
// ---------------------------------------------------------------------------

/// 有効数字 5 桁の数。`unit` に比べて丸めの誤差ほどの大きさは 0 と書く
fn num(v: f64, unit: f64) -> String {
    let a = v.abs();
    if v.is_nan() {
        return "値なし".into();
    }
    if a <= 1e-12 * unit || a == 0.0 {
        return "0".into();
    }
    let trim = |t: String| if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    let text = if (1e-4..1e6).contains(&a) {
        trim(format!("{v:.*}", (4.0 - a.log10().floor()).clamp(0.0, 9.0) as usize))
    } else {
        let e = a.log10().floor();
        format!("{}×10^{e}", trim(format!("{:.3}", v / 10f64.powf(e))))
    };
    text.replace('-', "−")
}

fn point_text(p: P3, plane: bool) -> String {
    let unit = length(p);
    let parts: Vec<String> = p[..if plane { 2 } else { 3 }].iter().map(|v| num(*v, unit)).collect();
    format!("({})", parts.join(", "))
}

/// 画面の大きさ（使う軸の、いちばん短い幅）
fn window(row: &Row) -> f64 {
    (0..if row.flat { 2 } else { 3 }).map(|k| row.view[2 * k + 1] - row.view[2 * k]).fold(f64::INFINITY, f64::min).max(f64::MIN_POSITIVE)
}

/// 画面の枠からの遠さ（中なら 0）
fn outside(row: &Row, p: P3) -> f64 {
    length([0, 1, 2].map(|k| if row.flat && k == 2 { 0.0 } else { (row.view[2 * k] - p[k]).max(p[k] - row.view[2 * k + 1]).max(0.0) }))
}

/// 長さ 1 の矢印を描く長さ: 画面で見やすく、曲線より大きくなりすぎない。`size` は図形の広がりの半分（分からなければ ∞）
fn arrow_length(row: &Row, size: f64) -> f64 {
    let w = window(row);
    let times = row.settings.number("length", 1.0);
    // 3D は枠が画面より小さく見えるので、少し長く
    (if row.flat { 0.16 } else { 0.2 } * w).min(0.45 * size).max(0.03 * w) * if times > 0.0 { times } else { 1.0 }
}

/// 点 p から向き t に進み、向き n に半径 r で曲がる円を、左右に `half` ラジアンずつ（画面の軸で）。
/// 大きな円は、画面の近くほど細かく取る（折れ線が見えない）
fn arc(row: &Row, p: P3, t: P3, n: P3, r: f64, half: f64) -> Vec<P3> {
    let at = |a: f64| row.place(&plus(plus(p, r * a.sin(), t), 2.0 * r * (0.5 * a).sin().powi(2), n));
    let w = window(row);
    let side = |sign: f64| {
        let mut out = Vec::new();
        let mut a = 0.0;
        while a < half {
            let near = (outside(row, at(sign * a)) + w) / 300.0 / r;
            // 2D で空間の曲線を真上から見ると、円はほとんど動かずに奥へ進む。とても大きな円では、画面での速さで刻む（向きが変わる分は 2 次の項で押さえる）
            let near = if r > 1e6 * w {
                let speed = length(plus(at(sign * a + 1e-3), -1.0, at(sign * a - 1e-3))) / (2e-3 * r);
                (near / speed.max(f64::MIN_POSITIVE)).min(near.sqrt())
            } else {
                near
            };
            let step = near.min(std::f64::consts::PI / 180.0);
            // 半径があふれて ∞ になった円（値が 10^9 を超える曲線）では、刻みが 0 になって進まない
            if a + step <= a {
                break;
            }
            a = (a + step).min(half);
            out.push(at(sign * a));
        }
        out
    };
    let mut out = side(-1.0);
    out.reverse();
    out.push(at(0.0));
    out.extend(side(1.0));
    out
}

fn put_arrow(row: &Row, scene: &mut Scene, role: Role, tone: u8, tag: &str, from: P3, along: P3, unit: f64) {
    let (a, b) = (row.place(&from), row.place(&plus(from, 1.0, along)));
    // 2D で真上を向く矢印は点になるので出さない
    if finite(a) && finite(b) && length(plus(b, -1.0, a)) > 1e-6 * unit {
        scene.arrows.push(Arrow { role, tone, from: a, to: b, tag: tag.into() });
    }
}

fn curve_scene(row: &Row, c: &Curve, a: f64) -> Result<Scene, String> {
    let name = if c.label.is_empty() { String::new() } else { format!(" {}", c.label) };
    let mut scene = Scene::new(format!("動く標構（{}の曲線{name}）", if c.plane { "平面" } else { "空間" }));
    if !row.draw {
        return Ok(scene);
    }
    let n = if row.coarse { SAMPLES / 4 } else { SAMPLES };
    let all = samples(c, n);
    let (p, d2, f) = c.frames(&[a])[0];
    let here = finite(p);
    let broken = if here { broken(c, a) } else { Broken::No };
    let corner = matches!(broken, Broken::Corner) && f.missing != Missing::Tangent;
    let missing = if !here { Missing::Value } else if corner { Missing::Tangent } else { f.missing };
    let settings = row.settings;

    // その場に書いた曲線は、ほかに描く行が無い
    if c.label.is_empty() {
        scene.line(Layer::new(Role::Aux, &all.at.iter().map(|p| if finite(*p) { row.place(p) } else { BREAK }).collect::<Vec<_>>()).named("曲線"));
    }
    if settings.on("evolute", false) {
        let w = window(row);
        let mut line = Vec::with_capacity(all.centers.len());
        for (k, q) in all.centers.iter().enumerate() {
            let q = if finite(*q) { row.place(q) } else { BREAK };
            // 変曲点では、中心が片側の遠くへ行き、反対側の遠くから戻る
            if k > 0 && dot(all.normals[k], all.normals[k - 1]) < 0.0 {
                line.push(BREAK);
            }
            line.push(if finite(q) && outside(row, q) < 50.0 * w { q } else { BREAK });
        }
        scene.line(Layer::new(Role::Main, &line).tone(4).named("縮閉線"));
    }
    if here {
        scene.point(Layer::new(Role::Main, &[row.place(&p)]));
    }
    let size = {
        let seen: Vec<P3> = all.at.iter().filter(|p| finite(**p)).map(|p| row.place(p)).collect();
        (0..3).map(|k| seen.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[k]), hi.max(p[k])))).map(|(lo, hi)| 0.5 * (hi - lo)).fold(0.0, f64::max)
    };
    let unit = arrow_length(row, if size > 0.0 { size } else { f64::INFINITY });
    let round = here && missing == Missing::Nothing;
    if round && settings.on("circle", true) {
        let r = 1.0 / f.kappa;
        let center = plus(p, r, f.n);
        scene.line(Layer::new(Role::Main, &arc(row, p, f.t, f.n, r, std::f64::consts::PI)).named("接触円"));
        scene.line(Layer::new(Role::Aux, &[row.place(&p), row.place(&center)]));
        scene.point(Layer::new(Role::Aux, &[row.place(&center)]));
    }

    let motion = settings.text("arrows") == Some("motion");
    // 加速度を接線と法線に分けた大きさ
    let (along, across) = (dot(d2, f.t), f.kappa * f.speed * f.speed);
    if motion && here {
        // どちらかの分がほとんど無ければ、重なる矢印を 1 本にまとめる
        let small = 0.03 * length(d2);
        let whole = match missing {
            Missing::Normal => "a = aT",
            Missing::Nothing if along.abs() <= small => "a = aN",
            Missing::Nothing if across <= small => "a = aT",
            _ => "a",
        };
        let (v, acc) = (1.8 * unit / typical(&all.speeds), 1.8 * unit / typical(&all.accelerations));
        if missing != Missing::Tangent {
            put_arrow(row, &mut scene, Role::Main, 1, "v", p, scaled(f.t, v * f.speed), unit);
        }
        if !corner {
            put_arrow(row, &mut scene, Role::Main, 2, whole, p, scaled(d2, acc), unit);
        }
        if round && whole == "a" {
            put_arrow(row, &mut scene, Role::Aux, 2, "aT", p, scaled(f.t, acc * along), unit);
            put_arrow(row, &mut scene, Role::Aux, 2, "aN", p, scaled(f.n, acc * across), unit);
        }
    } else if here && settings.text("arrows") != Some("none") && !matches!(missing, Missing::Tangent) && finite(f.t) {
        put_arrow(row, &mut scene, Role::Main, 1, "T", p, scaled(f.t, unit), unit);
        if round {
            put_arrow(row, &mut scene, Role::Main, 2, "N", p, scaled(f.n, unit), unit);
            if !(c.plane && row.flat) {
                put_arrow(row, &mut scene, Role::Main, 3, "B", p, scaled(f.b, unit), unit);
            }
        }
    }

    // 文
    let kappa = c.shown_kappa(&f);
    let at = format!("t = {}", num(a, 0.0));
    let straight = all.kappa.iter().all(|k| k.is_nan() || *k == 0.0);
    scene.note(match missing {
        Missing::Value if !here => format!("{at}: 曲線の値がありません（位置を動かしてください）"),
        Missing::Tangent if corner => format!("{at}: ここで折れているので、接線の向きが決まりません"),
        Missing::Tangent => format!("{at}: 速さが 0（ここで止まる）なので、接線の向きが決まりません"),
        Missing::Value if finite(f.t) => format!("{at}: ここでは曲がり方の値が決まらないので、接線だけを描いています"),
        Missing::Value => format!("{at}: ここでは微分の値が無いので、接線の向きが決まりません"),
        Missing::Normal => {
            let why = if straight { "まっすぐな線なので" } else { "ここではまっすぐ（曲率 κ = 0）なので" };
            format!("{at}: {why}、法線の向きが決まりません。接線だけを描いています")
        }
        Missing::Nothing => {
            let turn = match (c.plane, kappa < 0.0) {
                (true, false) => "（左に曲がる）",
                (true, true) => "（右に曲がる）",
                _ => "",
            };
            let twist = if c.plane {
                String::new()
            } else {
                let t = num(f.tau, f.kappa);
                let hand = if t == "0" { "" } else if f.tau > 0.0 { "（右ねじの向き）" } else { "（左ねじの向き）" };
                format!("・捩率 τ = {t}{hand}")
            };
            let center = plus(p, 1.0 / f.kappa, f.n);
            format!("{at}: 曲率 κ = {}{turn}{twist}・接触円の半径 {}・中心 {}", num(kappa, 0.0), num(1.0 / f.kappa, 0.0), point_text(center, c.plane))
        }
    });
    if motion && here && !corner {
        let split = if missing == Missing::Nothing || missing == Missing::Normal {
            let big = length(d2);
            format!("・加速度は、接線の向きに {}、法線の向きに {}", num(along, big), num(across, big))
        } else {
            format!("・加速度の大きさ {}", num(length(d2), 0.0))
        };
        scene.note(format!("速さ {}{split}（矢印の長さは、速度と加速度で別の縮尺）", num(f.speed, 0.0)));
    }
    if let (Broken::Bend(before, after), false) = (&broken, missing == Missing::Tangent) {
        let unit = before.abs().max(after.abs());
        scene.note(format!("ここで曲率が跳んでいます（手前 {}・先 {}）", num(*before, unit), num(*after, unit)));
    }
    if !(c.range.0..=c.range.1).contains(&a) {
        scene.note(format!("位置が、曲線の範囲の外です（{} から {} まで。範囲は曲線の行で変えられます）", num(c.range.0, 0.0), num(c.range.1, 0.0)));
    }
    if row.flat && !c.plane {
        scene.note("空間の曲線を上から見た図です（傾いた矢印は短く、円は楕円に見える）");
    }

    let title = if c.plane { "曲率 κ（左に曲がるなら正）" } else { "曲率 κ" };
    scene.graphs.push(graph(c, &all, n, title, &all.kappa, a, kappa));
    if !c.plane {
        scene.graphs.push(graph(c, &all, n, "捩率 τ", &all.tau, a, f.tau));
    }
    Ok(scene)
}

// ---------------------------------------------------------------------------
// 曲面
// ---------------------------------------------------------------------------

fn surface_scene(row: &Row, s: &Surface, at: [f64; 2]) -> Result<Scene, String> {
    if row.flat {
        return Err("曲面の標構は、3D の表示で描きます（2D の表示を切ってください）".into());
    }
    let name = if s.label.is_empty() { String::new() } else { format!(" {}", s.label) };
    let mut scene = Scene::new(format!("曲面の標構（曲面{name}）"));
    if !row.draw {
        return Ok(scene);
    }
    let [p, su, sv, suu, suv, svv] = [0, 1, 2, 3, 4, 5].map(|k| s.parts[k].at(&[&[at[0]], &[at[1]]])[0]);
    let place = format!("({}, {})", num(at[0], 0.0), num(at[1], 0.0));
    if !finite(p) {
        scene.note(format!("{place}: 曲面の値がありません（位置を動かしてください）"));
        return Ok(scene);
    }
    scene.point(Layer::new(Role::Main, &[row.place(&p)]));
    let (lu, lv) = (length(su), length(sv));
    let across = cross(scaled(su, 1.0 / lu), scaled(sv, 1.0 / lv));
    let slant = length(across);
    if !(slant > TINY) || lu <= TINY * length(suu) || lv <= TINY * length(svv) {
        scene.note(format!("{place}: 縦と横の動く向きがそろう（か、動かない）所なので、法線の向きが決まりません"));
        return Ok(scene);
    }
    let normal = scaled(across, 1.0 / slant);
    let unit = arrow_length(row, f64::INFINITY);
    let wanted = row.settings.text("arrows") != Some("none");
    if wanted {
        put_arrow(row, &mut scene, Role::Main, 1, "n", p, scaled(normal, unit), unit);
    }
    // 接平面の直交する軸 e, g で、曲がり方の行列 [[aa, ab], [ab, bb]] を作る: S_u = lu e、S_v = c e + d g
    let e = scaled(su, 1.0 / lu);
    let g = cross(normal, e);
    let (c, d) = (dot(sv, e), dot(sv, g));
    let (l, m, n) = (dot(suu, normal), dot(suv, normal), dot(svv, normal));
    let aa = l / lu / lu;
    let ab = (m / lu - aa * c) / d;
    let bb = (n - 2.0 * c * d * ab - c * c * aa) / d / d;
    let (mean, half) = (0.5 * (aa + bb), (0.5 * (aa - bb)).hypot(ab));
    let (k1, k2) = (mean + half, mean - half);
    if !k1.is_finite() || !k2.is_finite() {
        scene.note(format!("{place}: ここでは曲がり方の値が決まらないので、法線だけを描いています"));
        return Ok(scene);
    }
    let big = k1.abs().max(k2.abs());
    // 曲がりの丸めの誤差の大きさ
    let rounding = 1e-14 * (length(suu) / lu / lu + length(svv) / d / d + length(suv) / lu / d.abs());
    if big <= rounding {
        scene.note(format!("{place}: ここでは平らなので、主方向は決まりません（ガウス曲率 K = 0・平均曲率 H = 0）"));
        return Ok(scene);
    }
    let values = format!("ガウス曲率 K = {}・平均曲率 H = {}", num(k1 * k2, big * big), num(mean, big));
    if half <= 1e-9 * big {
        scene.note(format!("{place}: どの向きにも同じ曲がり方（k = {}）なので、主方向は決まりません・{values}", num(mean, 0.0)));
        return Ok(scene);
    }
    let turn = 0.5 * (2.0 * ab).atan2(aa - bb);
    let e1 = plus(scaled(e, turn.cos()), turn.sin(), g);
    let e2 = cross(normal, e1);
    for (dir, k, tag, tone) in [(e1, k1, "e₁", 2), (e2, k2, "e₂", 3)] {
        if wanted {
            put_arrow(row, &mut scene, Role::Main, tone, tag, p, scaled(dir, unit), unit);
        }
        if row.settings.on("circle", true) {
            let reach = 2.0 * unit;
            let line = if k.abs() * unit <= 1e-9 {
                vec![row.place(&plus(p, -reach, dir)), row.place(&plus(p, reach, dir))]
            } else {
                let r = 1.0 / k.abs();
                arc(row, p, dir, scaled(normal, k.signum()), r, (reach / r).min(std::f64::consts::PI))
            };
            scene.line(Layer::new(Role::Main, &line).tone(tone).named(&format!("{tag} の向きの曲がり方")));
        }
    }
    let kind = match num(k1 * k2, big * big) {
        t if t == "0" => "筒の形: 片方の向きにはまっすぐ",
        _ if k1 * k2 > 0.0 => "お椀の形: どちらの向きにも同じ側へ曲がる",
        _ => "鞍の形: 向きによって反対側へ曲がる",
    };
    scene.note(format!("{place}: 主曲率 k₁ = {}・k₂ = {}・{values}（{kind}）", num(k1, big), num(k2, big)));
    Ok(scene)
}
