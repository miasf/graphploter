//! 複素数の等式 $F(z,w)=0$・$F(z_1,z_2,z_3)=0$（宣言 $(z,w)\in\mathbb C^2$ の行と、集合 $\{(z,w)\in\mathbb C^2\mid F=0\}$）を、
//! 実部 $p$ と虚部 $q$（$z=p+iq$）に分けて見る。式の行のすぐ下の、見せ方の並び（［断面］［通過範囲］…）から選ぶ。
//!
//! | 見せ方（⚙ の `cz`） | 図 |
//! |---|---|
//! | `cut` 実の断面 | $q=0$ の点 |
//! | `re`・`im` 影 | $\{p\mid\exists q\ F(p+iq)=0\}$・$\{q\mid\exists p\ F(p+iq)=0\}$ |
//! | `size` 虚部の大きさ | $p$ の上の解の $\lVert q\rVert$ の一番小さい値を、色で |
//! | `way` 接ベクトル | 点での接ベクトル $t$ と $it$ |
//! | `solve` 局所座標 | $\lvert F_w\rvert\ge\lvert F_z\rvert$ と反対の所の色分けと、両方の座標の網（曲線だけ） |
//! | `parts` 既約な成分・`normal` 法線・`cone` 接錐 | [`local`]（曲線だけ） |
//! | `tube` 管 | [`tube`]: $\lvert F\rvert=\varepsilon$ を、$F$ の偏角の色で（$\lvert F\rvert=\varepsilon$・$\le\varepsilon$ と書いた集合の行は、初めからこの図） |
//! | `far` 無限遠 | $[z:w:1]$ の、ほかの座標を 1 にした窓 |
//!
//! - 計算は `fieldnum::complex_zeros`。影と断面の式は [`crate::complex_shadow`]（厳密）、式にできない影は標本から探し、そう書く
//! - 図は、$\mathbb R^{2n}$ の点を軸と同じ変換（[`crate::equation::Space::view`]）で写して置く。実部の射影は $q=0$ の面、虚部の射影は $p=0$ の面
//! - 文の数は、⚙・スライダーの値で変わらない

mod draw;
mod field;
mod local;
mod tube;

use std::cell::RefCell;

use fieldnum::complex_zeros::poly::Poly;
use fieldnum::complex_zeros::{Field, Z};

use super::singular::ports;
use super::{Row, Shaped};
use crate::complex_shadow::seen::Parts;
use crate::exact::mpoly::MPoly;
use crate::parser::Expr;
use crate::scene::{Knob, Scene};
use field::Written;

/// ⚙ の鍵: 見せ方・虚部の上限・点（文字ごとの実部と虚部）・向きの角・窓の番号
pub(super) const MODE: &str = "cz";
const LIMIT: &str = "czl";
const POINT: [&str; 6] = ["czx", "czy", "czu", "czv", "czs", "czt"];
const ANGLE: &str = "cza";
const WINDOW: &str = "czw";
/// 接錐の見せ方の、拡大の ε（管の見せ方の ε も）
const SHRINK: &str = "cze";
/// 決まらない所（標本で解の見つからなかった点・管の網のずれの大きい三角形）だけを、2 倍の細かさで調べ直すか
const AGAIN: &str = "czf";
/// 管と書いた行の印
const OWN: &str = "czo";
const MODES: [&str; 11] = ["cut", "re", "im", "size", "way", "solve", "far", "parts", "normal", "cone", "tube"];
/// 管の行で、今までの図を選んだとき
const PLAIN: &str = "plain";
/// 虚部の上限の初めの値
const LIMIT_AT: f64 = 3.0;

/// 見る等式
struct Target {
    /// 文字（宣言の順。k 番目の文字は、座標 2k と 2k + 1）
    vars: Vec<String>,
    /// 条件の文（影の式を求めるのに使う）
    text: String,
    /// 左 − 右
    gap: Expr,
    /// 多項式なら、その係数
    poly: Option<Poly>,
    /// 係数が有理数の多項式なら、厳密な式
    exact: Option<MPoly>,
    written: Written,
    /// 実部・虚部の文字の名前
    names: [Vec<String>; 2],
    /// $\lvert F\rvert=\varepsilon$・$\le\varepsilon$ と書いた行
    tube: Option<tube::Tube>,
    /// 集合の形で書いた行か
    set: bool,
}

impl Target {
    fn field(&self) -> &dyn Field {
        match &self.poly {
            Some(p) => p,
            None => &self.written,
        }
    }

    fn n(&self) -> usize {
        self.vars.len()
    }

    fn parts(&self, row: &Row) -> Option<Parts> {
        crate::complex_shadow::seen::parts(&self.text, &self.vars, row.params)
    }

    /// 画面に出す文字（z₁）
    fn faces(&self) -> Vec<String> {
        self.vars.iter().map(|v| crate::declare::face(v)).collect()
    }
}

/// 行の等式。複素数 2 つか 3 つの、等式 1 本の行だけ
fn target(row: &Row) -> Option<Target> {
    let (given, lines) = ports::written_row(row.source)?;
    if given.len() > 4000 || !given.contains(['=', '<', '>', '≤', '≥']) {
        return None;
    }
    let set = ports::complex_set(&given);
    let braced = set.is_some();
    let (vars, text) = match set {
        Some(s) => s,
        None if given.contains(['⦃', '∈', '∃', '∀', ';', '@', '\'', '<', '>', '≤', '≥', '≠']) => return None,
        None => (crate::declare::complex_letters(&given, &lines, row.params)?, given),
    };
    if !(2..=3).contains(&vars.len()) || row.space.dims < 2 * vars.len() || vars.iter().any(|v| row.params.contains_key(v)) {
        return None;
    }
    let tube = tube::Tube::read(row, &text, &vars);
    // ≤ の行は、等式の見せ方を使わない（管だけ）
    let gap = match &tube {
        Some(t) if t.filled => t.gap().clone(),
        _ => <[Expr; 1]>::try_from(ports::gaps(row, &text)?).ok()?.into_iter().next()?,
    };
    let written = Written::new(&gap, &vars, row.params)?;
    let poly = field::polynomial(&gap, &vars, row.params);
    if poly.as_ref().is_some_and(|p| p.degree() == 0) {
        return None;
    }
    let exact = poly.as_ref().and_then(|_| ports::with_values(&gap, &vars, row.params));
    // 実部と虚部の文字: ふだんは x, y と u, v
    let taken = |n: &str| vars.iter().any(|v| v == n);
    let numbered = |c: char| (0..vars.len()).map(|k| format!("{c}{}", crate::numbered::subscript(k + 1))).collect::<Vec<_>>();
    let names = if vars.len() == 2 && !["x", "y", "u", "v"].iter().any(|n| taken(n)) {
        [vec!["x".into(), "y".into()], vec!["u".into(), "v".into()]]
    } else {
        [numbered('p'), numbered('q')]
    };
    Some(Target { vars, text, gap, poly, exact, written, names, tube, set: braced })
}

thread_local! {
    /// 作りかけの表（鍵と、終わった細かさ）。時間で区切ったときに、続きから細かくする
    static TABLES: RefCell<Vec<(String, draw::Made)>> = const { RefCell::new(Vec::new()) };
}

/// 行の図に、見せ方を選べる印を足すか、選んだ見せ方の図に替える
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    if !row.draw || super::DEPTH.with(|d| d.get()) > 0 || matches!(shaped, Shaped::Each(_)) || row.space.dims < 4 {
        return (feature, shaped);
    }
    let Some(t) = crate::expand::isolated(|| target(row)) else { return (feature, shaped) };
    let asked = row.settings.text(MODE).map(str::trim);
    let filled = t.tube.as_ref().is_some_and(|x| x.filled);
    let mode = asked.and_then(|m| MODES.iter().find(|x| **x == m && (!filled || m == "tube"))).copied();
    // 管を集合で書いた行は、選ぶ前から管の図
    let own = t.tube.is_some() && t.set;
    let mode = mode.unwrap_or(if own && asked != Some(PLAIN) { "tube" } else { "" });
    // 画面が、見せ方の並びと ⚙ に使う: 今の見せ方と、文字の数・上限と文字の名前・管の行か（1 は等式、2 は ≤）
    let mut knobs = vec![Knob { key: MODE, name: mode.into(), value: t.n() as f64, slider: None }, Knob { key: LIMIT, name: t.faces().join(","), value: limit(row), slider: None }];
    if own {
        knobs.push(Knob { key: OWN, name: String::new(), value: if filled { 2.0 } else { 1.0 }, slider: None });
    }
    if mode.is_empty() {
        // 入力と出力を入れ替えたときの値の個数（w² = z・w = e^z）
        let ways = crate::expand::isolated(|| super::complex_cuts::both_ways(&t.gap, &t.vars, row.params));
        return match shaped {
            Shaped::No => ("complex_zeros", Shaped::Over(Scene { knobs, notes: ways.into_iter().collect(), ..Scene::default() })),
            Shaped::Over(s) => (feature, Shaped::Over(with(told(s, ways), knobs))),
            Shaped::Scene(s) => (feature, Shaped::Scene(with(told(s, ways), knobs))),
            Shaped::Recast(x, s) => (feature, Shaped::Recast(x, with(told(s, ways), knobs))),
            Shaped::Rewrite(x) => (feature, Shaped::Recast(x, Scene { knobs, notes: ways.into_iter().collect(), ..Scene::default() })),
            other => (feature, other),
        };
    }
    let made = crate::expand::isolated(|| draw::scene(row, &t, mode));
    if filled {
        // 図を替えたので、実 4 つの媒介変数の図の範囲の注は外す
        crate::expand::drop_notes(|n| n.starts_with("範囲") || n.contains("実 4 つの媒介変数"));
    }
    // 隠れた座標のスライダーの場所が、見せ方を替えても動かないように、使った座標を知らせる
    crate::expand::note_params(&(0..2 * t.n()).map(crate::equation::coord_name).collect::<Vec<_>>());
    let mut vars = Vec::new();
    t.gap.collect_vars(&mut vars);
    vars.retain(|v| row.params.contains_key(v));
    crate::expand::note_params(&vars);
    let over = made.under;
    let s = with(made.scene, knobs);
    match (over, shaped) {
        // 今までの図に重ねる
        (true, Shaped::Rewrite(x) | Shaped::Recast(x, _)) => ("complex_zeros", Shaped::Recast(x, s)),
        (true, _) => ("complex_zeros", Shaped::Over(s)),
        (false, _) => {
            if row.space.dims >= 4 {
                crate::mesh::note_placed(&row.space.view(0.0));
            }
            ("complex_zeros", Shaped::Scene(s))
        }
    }
}

fn told(mut s: Scene, note: Option<String>) -> Scene {
    note.into_iter().for_each(|n| s.note(n));
    s
}

fn with(mut s: Scene, knobs: Vec<Knob>) -> Scene {
    s.knobs.extend(knobs);
    s
}

fn limit(row: &Row) -> f64 {
    let l = row.settings.number(LIMIT, LIMIT_AT);
    if l.is_finite() && l > 0.0 { l } else { LIMIT_AT }
}

/// 小数の文（有効 6 桁。負の数は −）
fn decimal(v: f64) -> String {
    ports::decimal(if v.abs() < 5e-13 { 0.0 } else { v })
}

/// 複素数の文
fn number(c: Z) -> String {
    let size = c.abs();
    let tidy = |v: f64| if v.abs() <= 1e-9 * size { 0.0 } else { v };
    let (a, b) = (tidy(c.re), tidy(c.im));
    let i = |b: f64| if (b - 1.0).abs() < 1e-12 { "i".to_string() } else { format!("{}i", decimal(b)) };
    match (a == 0.0, b == 0.0) {
        (_, true) => decimal(a),
        (true, _) if b < 0.0 => format!("−{}", i(-b)),
        (true, _) => i(b),
        _ if b < 0.0 => format!("{} − {}", decimal(a), i(-b)),
        _ => format!("{} + {}", decimal(a), i(b)),
    }
}

fn tuple(v: impl IntoIterator<Item = String>) -> String {
    format!("({})", v.into_iter().collect::<Vec<_>>().join(", "))
}
