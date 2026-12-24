//! 作用素ノルムと条件数の絵（文書 33 の TS3）: 単位円（球）とその像の楕円（楕円体）、いちばん伸びる向きと縮む向き、つかんで回せる $v$ と $Av$。
//!
//! 行が言っている行列は、書き方でなく中身から決める（[`find`]）。専用の名前 $\lVert A\rVert$・$\sigma_{\max}(A)$・$\operatorname{cond}(A)$ は中の行列、
//! 定義 $\sup_{\lVert v\rVert=1}\lVert Av\rVert$・$\max\{\lVert Av\rVert\mid\lVert v\rVert=1\}$ は、式を開いて読んだ 1 次式の係数
//! （[`crate::relation::optimum::ball`]）。自作の関数・名前は開く。積や比は、どの因子も同じ行列（か、その逆）のときだけ。
//! だから、どの書き方でも同じ行列になり、同じ絵と同じ文になる。
//!
//! ⚙ を入れるまでは、空の絵を重ねるだけ（画面が、⚙ を出す行を知るため）。行の値・種類の文は今までの道が出す。

use super::figure::{size, Panel, Stage};
use super::values::pinv_of;
use crate::equation::{format_number, vector_text};
use crate::expand::{expand, inlined, matrix_value, written_value};
use crate::linalg::{Matrix, RankHow};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, ORDER_VALUES};
use crate::relation::optimum::ball::{self, Reading};
use crate::scene::{InputPoint, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::{Row, Shaped};

/// 色の番号: いちばん伸びる向き・いちばん縮む向き
const LONG: u8 = 4;
const SHORT: u8 = 2;
/// 円を分ける数
const TURN: usize = 180;
/// 同じ長さとみなす比
const SAME: f64 = 1e-12;

type V = Vec<f64>;

/// 行に出てくる、行列の伸びの 1 つ
struct Atom {
    map: Matrix,
    label: String,
    /// 逆行列として書いてあるか
    inverse: bool,
    /// ふつうの長さでないノルム・条件
    other: Option<Reading>,
}

/// 絵にするもの
pub(super) struct Found {
    map: Matrix,
    label: String,
    other: Option<Reading>,
}

impl Found {
    /// 行列そのものの行 `A = …` から
    pub(super) fn matrix(map: Matrix, label: String) -> Found {
        Found { map, label, other: None }
    }
}

/// 行の答え。伸びの行でなければ None
pub(super) fn row(row: &Row, on: bool) -> Option<Shaped> {
    let table = |t: &str| t.contains('⟦');
    // 行列を引数に取る定義 N(M) = sup … は、行列の行がまだ無くても
    let general = row.source.contains("@norm(") && row.source.contains(")=");
    if !general && !table(row.source) && !crate::expand::current_defs().views.lines().iter().any(|l| table(l)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let (e, function) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [left, right]) => match crate::expand::definition_line(left)? {
            (_, 0, _) => (right, None),
            (name, ..) => (right, Some((name, left))),
        },
        _ => return None,
    };
    let own = function.as_ref().and_then(|(_, left)| argument(row, left));
    // 数を渡す関数 T(r) = sup_{‖v‖ = r} … は、数が決まるまで描けない
    let found = if own == Some("数") { None } else { crate::expand::isolated(|| find(row, e)) };
    let Some((name, _)) = function else {
        let found = found?;
        return Some(Shaped::Over(if on { picture(row, &found) } else { Scene::default() }));
    };
    // 関数の定義の行 N(A) = …
    if found.is_none() && own.is_none() {
        return None;
    }
    let mut out = match (&found, on) {
        (Some(f), true) => picture(row, f),
        (_, false) if own.is_none() => return Some(Shaped::Over(Scene::default())),
        _ => Scene::default(),
    };
    let whose = found.as_ref().map_or_else(String::new, |f| format!("。絵は {} の行の行列", f.label));
    out.kind = own.map_or_else(String::new, |what| format!("{what}を渡して使います{whose}"));
    crate::expand::mark_def_line(&name, (!out.kind.is_empty()).then(|| out.kind.clone()));
    Some(Shaped::Scene(out))
}

/// 数のままでは値の決まらない関数 `N(M)=…`・`f(v)=Av` が、行列・ベクトルを渡せば決まるなら、何を渡すか
fn argument(row: &Row, left: &Expr) -> Option<&'static str> {
    let Expr::Apply { name, args, .. } = left else { return None };
    if args.len() != 1 {
        return None;
    }
    let of = |a: Expr| crate::expand::isolated(|| expand(&Expr::Apply { name: name.clone(), primes: 0, args: vec![a] }, row.params)).ok();
    let table = |e: &Expr| matches!(e, Expr::Matrix { cols, .. } if *cols > 1);
    let list = |v: &[f64]| v.iter().map(|x| Expr::Num(*x)).collect::<Vec<_>>();
    // 数の関数 y = N(x) として描けるなら、今までどおり
    match of(Expr::Var("x".into())).filter(|e| table(e) || row.compile(e, &["x"]).is_ok()) {
        Some(e) if table(&e) => [&[1.0, 2.0][..], &[1.0, 2.0, 3.0]].into_iter().any(|v| of(Expr::Tuple(list(v))).is_some_and(|e| !table(&e))).then_some("ベクトル"),
        Some(_) => None,
        None => [(2, &[2.0, 1.0, 0.0, 1.0][..]), (3, &[2.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0])]
            .into_iter()
            .any(|(n, v)| of(Expr::Matrix { rows: n, cols: n, items: list(v) }).is_some())
            .then_some("行列")
            // T(r) = sup_{‖v‖ = r} ‖Av‖
            .or_else(|| of(Expr::Num(1.0)).is_some_and(|e| matches!(e, Expr::Num(_))).then_some("数")),
    }
}

// ---------------------------------------------------------------------------
// 行が言っている行列
// ---------------------------------------------------------------------------

fn find(row: &Row, e: &Expr) -> Option<Found> {
    // 座標の残る式（面・曲線）には出さない
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some() && !row.params.contains_key(v) && !crate::expand::is_defined(v)) {
        return None;
    }
    let mut atoms = Vec::new();
    collect(row, e, &mut atoms, 0);
    // 逆行列でない因子の行列。逆行列しか無ければ、それ
    let base = atoms.iter().position(|a| !a.inverse).unwrap_or(0);
    if atoms.is_empty() {
        return None;
    }
    let first = atoms.swap_remove(base);
    let back = atoms.iter().any(|a| a.inverse).then(|| pinv_of(&first.map));
    let same = |a: &Matrix, b: &Matrix| {
        let top = a.a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        (a.rows, a.cols) == (b.rows, b.cols) && a.a.iter().zip(&b.a).all(|(x, y)| (x - y).abs() <= 1e-9 * top)
    };
    let top = |r: &Reading| r.extreme(row.params, true).map(|v| v.0);
    let agree = |a: &Atom| {
        a.other.is_some() == first.other.is_some()
            && if same(&first.map, &a.map) {
                // 同じ行列でも、ノルムの種類が違えば別の絵
                first.other.as_ref().zip(a.other.as_ref()).is_none_or(|(p, q)| top(p).zip(top(q)).is_some_and(|(p, q)| (p - q).abs() <= 1e-9 * p.abs()))
            } else {
                a.inverse && back.as_ref().is_some_and(|b| same(b, &a.map))
            }
    };
    if !atoms.iter().all(agree) {
        return None;
    }
    Some(Found { map: first.map, label: first.label, other: first.other })
}

/// 式の中の、行列の伸びを集める
fn collect(row: &Row, e: &Expr, out: &mut Vec<Atom>, depth: usize) {
    if depth > 16 {
        return;
    }
    let mut go = |e: &Expr| collect(row, e, out, depth + 1);
    match e {
        Expr::Neg(a) => go(a),
        Expr::Bin(_, a, b) => {
            go(a);
            go(b);
        }
        Expr::Call(_, args) => args.iter().for_each(go),
        Expr::Apply { .. } => {
            if let Some(e) = inlined(e) {
                go(&e);
            }
        }
        Expr::Var(n) => {
            if let Some(e) = written_value(n) {
                go(&e);
            }
        }
        Expr::Op { op, args } if ORDER_VALUES.contains(&op.as_str()) => {
            let Some(Expr::Cond(f)) = args.first() else { return };
            let Formula::Set(s) = &**f else { return };
            if let Some(r) = ball::of_set(s, row.params) {
                let label = r.written.as_ref().map_or_else(String::new, name_of);
                let inverse = r.written.as_ref().is_some_and(is_inverse);
                out.push(Atom { map: r.map.clone(), label, inverse, other: r.ball.is_none().then_some(r) });
            }
        }
        Expr::Op { op, args } if matches!(op.as_str(), "norm" | "lpnorm" | "sigmamin" | "sigmamax" | "cond") => {
            let Some(m) = args.first() else { return };
            let Ok(Some((rows, cols, items))) = matrix_value(m, row.params) else { return };
            if cols < 2 {
                return;
            }
            crate::expand::note_names(&items);
            let Some(map) = Matrix::from_items(rows, cols, &items, row.params) else { return };
            // ‖A‖_p は、定義 sup{‖Av‖_p ∣ ‖v‖_p = 1} の形にして読む
            let other = match (op.as_str(), args.get(1)) {
                ("lpnorm", Some(Expr::Num(2.0))) => None,
                ("lpnorm", Some(p)) if *p == Expr::Num(1.0) || p.infinity_sign() == Some(1) => match by_definition(m, p, row) {
                    Some(r) => Some(r),
                    None => return,
                },
                ("lpnorm", _) => return,
                _ => None,
            };
            out.push(Atom { map, label: name_of(m), inverse: is_inverse(m), other });
        }
        _ => {}
    }
}

/// $\lVert A\rVert_p=\sup\{\lVert Av\rVert_p\mid\lVert v\rVert_p=1\}$
fn by_definition(m: &Expr, p: &Expr, row: &Row) -> Option<Reading> {
    let v = Expr::Var("v′".into());
    let size = |e: Expr| Expr::Op { op: "lpnorm".into(), args: vec![e, p.clone()] };
    let cond = Formula::Chain(Chain { exprs: vec![size(v.clone()), Expr::Num(1.0)], rels: vec![Rel::Eq], pos: vec![0, 0] });
    ball::read(&size(Expr::Bin(BinOp::Mul, Box::new(m.clone()), Box::new(v))), &cond, row.params)
}

/// 図と文に出す、行列の呼び名（名前の付けようが無ければ空）
fn name_of(e: &Expr) -> String {
    fn text(e: &Expr) -> Option<String> {
        // 和は括弧に入れる
        let factor = |e: &Expr| text(e).map(|t| if matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) { format!("({t})") } else { t });
        Some(match e {
            Expr::Var(n) => crate::expand::pretty_name(n),
            Expr::Num(v) if *v >= 0.0 => format_number(*v),
            Expr::Neg(a) => format!("−{}", factor(a)?),
            Expr::Bin(BinOp::Add, a, b) => format!("{} + {}", text(a)?, text(b)?),
            Expr::Bin(BinOp::Sub, a, b) => format!("{} − {}", text(a)?, factor(b)?),
            Expr::Bin(BinOp::Mul, a, b) => format!("{}{}", factor(a)?, factor(b)?),
            Expr::Bin(BinOp::Pow, a, k) if matches!(&**k, Expr::Var(t) if t == "T") => format!("{}ᵀ", factor(a)?),
            Expr::Bin(BinOp::Pow, a, _) if is_inverse(e) => format!("{}⁻¹", factor(a)?),
            Expr::Bin(BinOp::Pow, a, k) => match &**k {
                Expr::Num(v) if v.fract() == 0.0 && (2.0..=9.0).contains(v) => format!("{}{}", factor(a)?, "²³⁴⁵⁶⁷⁸⁹".chars().nth(*v as usize - 2)?),
                _ => return None,
            },
            Expr::Op { op, args } if args.len() == 1 => {
                let mark = match op.as_str() {
                    "inv" => "⁻¹",
                    "pinv" => "⁺",
                    "transpose" => "ᵀ",
                    _ => return None,
                };
                format!("{}{mark}", factor(&args[0])?)
            }
            _ => return None,
        })
    }
    let name = text(e).unwrap_or_else(|| if matches!(e, Expr::Matrix { .. }) { "A".into() } else { String::new() });
    if matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) { format!("({name})") } else { name }
}

fn is_inverse(e: &Expr) -> bool {
    match e {
        Expr::Op { op, .. } => op == "inv" || op == "pinv",
        Expr::Bin(BinOp::Pow, _, k) => matches!(&**k, Expr::Num(v) if *v == -1.0) || matches!(&**k, Expr::Neg(k) if **k == Expr::Num(1.0)),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 分かること
// ---------------------------------------------------------------------------

/// 写した長さがいちばん大きい（小さい）所
struct End {
    /// v
    at: V,
    /// Av
    to: V,
    value: f64,
}

/// 図に描く 2 つの向き（1 つに決まらなければ None）
struct Ends {
    long: Option<End>,
    short: Option<End>,
}

/// 図の札の短い数
fn brief(v: f64) -> String {
    let digits = if v.abs() >= 100.0 { 1 } else { 2 };
    format_number(format!("{v:.digits$}").parse().unwrap_or(v))
}

fn subject(label: &str) -> String {
    if label.is_empty() { "この写像は".into() } else { format!("{label} は") }
}

fn image_name(label: &str, what: &str) -> String {
    if label.is_empty() { format!("{what} の像") } else { format!("{label}{what}") }
}

/// 特異値から: 向き・説明の文
fn by_singular_values(out: &mut Scene, f: &Found) -> Ends {
    let m = &f.map;
    let n = m.cols;
    let (red, how) = m.reduce_judged();
    let rank = red.pivots.len();
    let mut s = ball::stretches(m);
    s.iter_mut().skip(rank).for_each(|v| *v = 0.0);
    let axes = m.svd().v;
    let (top, low, short) = (s[0], s[n - 1], m.rows.min(n));
    let show = |v: f64| format_number(v);
    let name = subject(&f.label);
    let round = |a: f64, b: f64| (a - b).abs() <= SAME * top;
    let radii = |s: &[f64]| s.iter().map(|v| show(*v)).collect::<Vec<_>>().join(", ");
    let from = match n {
        2 => "単位円".to_string(),
        3 => "単位球".to_string(),
        n => format!("{n} 次元の単位球"),
    };
    let to = match (rank, n) {
        (0, _) => "1 点 0".to_string(),
        (1, _) => format!("長さ {} の線分", show(2.0 * top)),
        (2, 2) if round(top, low) => format!("半径 {} の円", show(top)),
        (2, 2) => format!("長い半径 {}・短い半径 {} の楕円", show(top), show(low)),
        (2, _) => format!("半径 {} の楕円の板", radii(&s[..2])),
        (k, _) if k == n && round(top, low) => format!("半径 {} の球", show(top)),
        (k, _) => format!("半径 {} の楕円体", radii(&s[..k])),
    };
    out.note(format!("{name}、{from}を{to}に写します"));
    if let RankHow::Approx(small, big) = &how {
        out.note(format!("小さい特異値 {small:.1e}（最大は {big:.3}）を 0 とみなしました"));
    }
    let end = |k: usize| {
        // 初めの 0 でない成分を正に（どの書き方でも同じ向き）
        let v: V = (0..n).map(|i| axes.at(i, k)).collect();
        let sign = v.iter().find(|x| x.abs() > 1e-9).map_or(1.0, |x| x.signum());
        let at: V = v.iter().map(|x| sign * x + 0.0).collect();
        let to = if s[k] == 0.0 { vec![0.0; m.rows] } else { m.apply(&at) };
        End { at, to, value: s[k] }
    };
    let norm = match f.label.trim_start_matches('(').trim_end_matches(')') {
        "" => "作用素ノルム".to_string(),
        inner => format!("‖{inner}‖"),
    };
    let told = if f.label.is_empty() { norm.clone() } else { format!("長さ {norm}") };
    if rank == 0 {
        out.note(format!("どの向きも全部 0 になります。{norm} = 0、条件数 = ∞"));
        return Ends { long: None, short: None };
    }
    if round(top, low) {
        out.note(format!("どの向きも {} 倍で、いちばん伸びる向きは 1 つに決まりません。{norm} = {}、条件数 = 1", show(top), show(top)));
        return Ends { long: None, short: None };
    }
    let long = (!round(top, s[1])).then(|| end(0));
    let alone = !round(low, s[n - 2]);
    let shorter = alone.then(|| end(n - 1));
    let ways = |k: usize| if k == 2 { "平面".to_string() } else { format!("{k} 次元の空間") };
    let up = match &long {
        Some(e) => format!("いちばん伸びる向き v₁ = {} → {} = {}、{told} = {}", vector_text(&e.at), image_name(&f.label, "v₁"), vector_text(&e.to), show(top)),
        None => format!("いちばん伸びる向きは 1 つに決まりません（{}の中のどの向きも {} 倍）。{norm} = {}", ways(s.iter().filter(|v| round(**v, top)).count()), show(top), show(top)),
    };
    let zero = low == 0.0;
    let down = match &shorter {
        Some(e) if zero => format!("いちばん縮む向き v₂ = {} は 0 につぶれる（核の向き）", vector_text(&e.at)),
        Some(e) => format!("いちばん縮む向き v₂ = {} → {} = {}、長さ {}", vector_text(&e.at), image_name(&f.label, "v₂"), vector_text(&e.to), show(low)),
        None if zero => format!("核（{}）の向きは、どれも 0 につぶれる", ways(n - rank)),
        None => format!("いちばん縮む向きは 1 つに決まりません（{}の中のどの向きも {} 倍）", ways(s.iter().filter(|v| round(**v, low)).count()), show(low)),
    };
    out.note(format!("{up} ／ {down}"));
    let small = s[short - 1];
    out.note(if small == 0.0 {
        "条件数 = ∞（つぶれる向きがあり、元に戻せない）".to_string()
    } else if zero {
        format!(
            "条件数 = {}（核に直角な向きだけで比べた {} ÷ {}）。核の向きも入れた「最大 ÷ 最小」は ∞（最小が 0）",
            show(top / small),
            show(top),
            show(small)
        )
    } else {
        format!("条件数 = {}（{} ÷ {}）", show(top / small), show(top), show(small))
    });
    Ends { long, short: shorter }
}

/// ほかのノルム・ほかの条件: 行の式の、いちばん大きい所と小さい所
fn by_search(row: &Row, out: &mut Scene, f: &Found, r: &Reading) -> Ends {
    let get = |up: bool| r.extreme(row.params, up).map(|(value, at)| End { to: f.map.apply(&at), at, value });
    let ends = Ends { long: get(true), short: get(false) };
    let name = if f.label.is_empty() { "この写像".to_string() } else { format!("{} ", f.label) };
    out.note(format!("条件に合う v の形（ふつうの単位円とは違うことがあります）を、{name}で写します"));
    let tell = |what: &str, v: &str, e: &End| format!("{what} {}: {v} = {} → {} = {}", format_number(e.value), vector_text(&e.at), image_name(&f.label, v), vector_text(&e.to));
    let mut parts = Vec::new();
    parts.extend(ends.long.as_ref().map(|e| tell("いちばん大きい値", "v₁", e)));
    parts.extend(ends.short.as_ref().map(|e| tell("いちばん小さい値", "v₂", e)));
    if let (Some(a), Some(b)) = (&ends.long, &ends.short) {
        parts.push(format!("比 = {}", if b.value == 0.0 { "∞".into() } else { format_number(a.value / b.value) }));
    }
    if !parts.is_empty() {
        out.note(parts.join(" ／ "));
    }
    ends
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 球を覆う線（切れ目は空）。平面なら円 1 つ
fn wires(n: usize) -> Vec<V> {
    use std::f64::consts::PI;
    let turn = |k: usize| (2.0 * PI * k as f64 / TURN as f64).sin_cos();
    if n == 2 {
        return (0..=TURN).map(|k| turn(k)).map(|(s, c)| vec![c, s]).collect();
    }
    let mut out = Vec::new();
    // 経線 6 つと緯線 5 つ
    for j in 0..6 {
        let (b, a) = (PI * j as f64 / 6.0).sin_cos();
        out.extend((0..=TURN).map(turn).map(|(s, c)| vec![a * c, b * c, s]));
        out.push(Vec::new());
    }
    for j in -2..=2 {
        let (z, r) = (PI * j as f64 / 6.0).sin_cos();
        out.extend((0..=TURN).map(turn).map(|(s, c)| vec![r * c, r * s, z]));
        out.push(Vec::new());
    }
    out
}

/// 1.25・2・2.5・4・5・8 × 10ᵏ のうち、`v` 以上のいちばん小さい数
fn round_up(v: f64) -> f64 {
    let p = 10f64.powf(v.log10().floor());
    [1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0].into_iter().find(|k| k * p >= v * (1.0 - 1e-9)).unwrap_or(10.0) * p
}

pub(super) fn picture(row: &Row, f: &Found) -> Scene {
    let (rows, n) = (f.map.rows, f.map.cols);
    let mut out = Scene { value_only: true, ..Scene::new(format!("{} の作用素ノルムと条件数", if f.label.is_empty() { "写像" } else { &f.label })) };
    let ends = match &f.other {
        None => by_singular_values(&mut out, f),
        Some(r) => by_search(row, &mut out, f, r),
    };
    if !row.draw {
        return out;
    }
    let far = ends.long.as_ref().map_or(1.0, |e| size(&e.to).max(size(&e.at))).max(ball::stretches(&f.map)[0]).max(1.0);
    let stage = Stage::laid(row, &mut out, n, rows, "over", if far.is_finite() { round_up(1.2 * far) } else { 1.0 });
    let edge = |dirs: &[V]| f.other.as_ref().map_or_else(|| vec![1.0; dirs.len()], |r| r.edges(row.params, dirs));
    let trail = |p: &Panel, points: &[V]| points.iter().map(|v| if v.is_empty() || v.iter().any(|x| !x.is_finite()) { BREAK } else { p.at(row, v) }).collect::<Vec<P3>>();
    if n <= 3 {
        let mut points = wires(n);
        let real: Vec<V> = points.iter().filter(|v| !v.is_empty()).cloned().collect();
        let mut radii = edge(&real).into_iter();
        for v in points.iter_mut().filter(|v| !v.is_empty()) {
            let r = radii.next().unwrap_or(f64::NAN);
            v.iter_mut().for_each(|x| *x *= r);
        }
        let images: Vec<V> = points.iter().map(|v| if v.is_empty() { Vec::new() } else { f.map.apply(v) }).collect();
        if let Some(p) = &stage.output {
            let line = trail(p, &images);
            let name = "像";
            if n == 2 {
                // 中を薄く塗る（原点を囲む形なので、原点からの三角形で）
                let o = p.at(row, &vec![0.0; rows]);
                let fan: Vec<P3> = line.windows(2).filter(|w| w.iter().all(|q| q[0].is_finite())).flat_map(|w| [o, w[0], w[1]]).collect();
                out.fill(Layer::new(Role::Aux, &fan));
                out.line(Layer::new(Role::Main, &line).named(name));
            } else {
                out.line(Layer::new(Role::Faint, &line));
                out.line(Layer::new(Role::Main, &if f.other.is_none() { trail(p, &outline(&f.map)) } else { line }).named(name));
            }
        }
        if let Some(p) = &stage.input {
            let name = match (&f.other, n) {
                (Some(_), _) => "条件の形",
                (None, 2) => "単位円",
                _ => "単位球",
            };
            out.line(Layer::new(Role::Aux, &trail(p, &points)).tone(7).named(name));
        }
    }
    if stage.pair {
        for (p, title) in [(&stage.input, "入力側"), (&stage.output, "出力側")] {
            if let Some(p) = p {
                p.frame(row, &mut out, title, true);
            }
        }
    }
    for (e, tone, tag) in [(&ends.long, LONG, "v₁"), (&ends.short, SHORT, "v₂")] {
        let Some(e) = e else { continue };
        if let Some(p) = &stage.output {
            let tag = format!("{}（{}{}）", image_name(&f.label, tag), brief(e.value), if f.other.is_none() { " 倍" } else { "" });
            p.arrow(row, &mut out, &vec![0.0; rows], &e.to, Role::Main, tone, &tag);
        }
        if let Some(p) = &stage.input {
            p.arrow(row, &mut out, &vec![0.0; n], &e.at, Role::Main, tone, tag);
        }
    }
    if row.settings.on("vector", true) {
        follow(row, &mut out, &stage, f, &edge);
    }
    out
}

/// 楕円体の、軸どうしの面での切り口 3 つ（つぶれていれば、板の縁か線分）
fn outline(m: &Matrix) -> Vec<V> {
    let axes = m.svd().v;
    let column = |k: usize| m.apply(&(0..m.cols).map(|i| axes.at(i, k)).collect::<V>());
    let c: Vec<V> = (0..3).map(column).collect();
    let mut out = Vec::new();
    for (i, j) in [(0, 1), (1, 2), (0, 2)] {
        out.extend((0..=TURN).map(|k| (2.0 * std::f64::consts::PI * k as f64 / TURN as f64).sin_cos()).map(|(s, t)| c[i].iter().zip(&c[j]).map(|(a, b)| a * t + b * s).collect::<V>()));
        out.push(Vec::new());
    }
    out
}

/// 円の上をつかんで回せる v と、写した先 Av
fn follow(row: &Row, out: &mut Scene, stage: &Stage, f: &Found, edge: &dyn Fn(&[V]) -> V) {
    let Some(p) = &stage.input else { return };
    let n = p.dims;
    // つかんだ点は画面の座標で覚える。並べたときは中心が違うので、鍵を分ける
    let keys = if stage.pair { ["ex", "ey", "ez"] } else { ["cx", "cy", "cz"] };
    // 伸びる向き・縮む向きの矢印と重なりにくい向きから始める（どちらも初めの成分が正の側に描く）
    let start: &[f64] = if n == 2 { &[-0.6, 0.8] } else { &[-0.6, 0.64, 0.48] };
    let shift = |k: usize| if k == 0 { p.center } else { 0.0 };
    let raw: V = (0..n).map(|k| row.settings.number(keys[k], start[k] + shift(k)) - shift(k)).collect();
    let length = size(&raw);
    let u: V = if length > 1e-9 { raw.iter().map(|x| x / length).collect() } else { start.to_vec() };
    let r = edge(std::slice::from_ref(&u))[0];
    if !r.is_finite() {
        return;
    }
    let v: V = u.iter().map(|x| r * x).collect();
    let to = f.map.apply(&v);
    let origin = vec![0.0; n];
    p.arrow(row, out, &origin, &v, Role::Result, 0, "v");
    let mut write = [Write::None, Write::None, Write::None];
    for k in 0..n {
        write[k] = Write::Setting(keys[k].into());
    }
    out.handles.push(InputPoint { at: p.at(row, &v), write, within: None });
    let times = size(&to) / size(&v);
    let name = image_name(&f.label, "v");
    // ほかのノルムの形の上では、ふつうの長さの倍率は言わない
    let plain = f.other.is_none();
    if let Some(q) = &stage.output {
        let tag = if plain { format!("{name}（{} 倍）", brief(times)) } else { name.clone() };
        q.arrow(row, out, &vec![0.0; f.map.rows], &to, Role::Result, 0, &tag);
    }
    let tail = if plain { format!("、長さは {} 倍", format_number(times)) } else { String::new() };
    out.note(format!("つかんで回せる v = {} → {name} = {}{tail}", vector_text(&nice(&v)), vector_text(&nice(&to))));
}

/// 丸めの残りを、近い短い数に
fn nice(v: &[f64]) -> V {
    v.iter().map(|x| if x.abs() < 1e-12 { 0.0 } else { *x }).collect()
}
