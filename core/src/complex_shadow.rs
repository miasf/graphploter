//! 複素数の関係式 $R(Z)$（$Z=p+iq\in\mathbb C^n$）の、実の切り口・実部への射影・虚部への射影・決めた点の上の解。4 つを別のものとして返す。
//!
//! 画面が `view_ask('complexshadow', …)` で頼む口（[`answer`]）だけがあり、行の絵は変えない。引数は「仕事;文字;値;関係式」（後ろは省ける）:
//!
//! | 仕事 | 値 | 答え |
//! |---|---|---|
//! | `summary` | — | `vars`・`slice`（$R(p)$）・`re`（$\{p\mid\exists q\ R(p+iq)\}$）・`im`（$\{q\mid\exists p\ R(p+iq)\}$） |
//! | `over` | 実部の点 $p$（`1,sqrt(2)`。式でよい） | その上の $\{q\mid R(p+iq)\}$ |
//! | `under` | 虚部の点 $q$ | その $\{p\mid R(p+iq)\}$ |
//! | `inside re`・`inside im` | 点を並べた数 | `data` に、影の中 1・外 0・決められない NaN |
//!
//! - 文字は `x,y,z` のように並べる（$x^2+y^2=4$ を $\mathbb C^3$ の円柱と読むときなど）。空なら式から決め、答えの `vars` に書く
//! - 関係式は、行の文でないものを調べるとき（宣言 $(x,y)\in\mathbb C^2$ で実の座標に書き直された行の元の文・$\lVert q\rVert\le L$ を足した文など）
//!
//! 図形（`slice`・`over`・`under`）の JSON: `state` は `empty`（厳密に空）・`found`・`undecided`（理由が `why`）。`parts` に図形が並び、
//! `kind`（円 `circle`・直線 `line` など）・`dim`・`count`・`points`・`center`・`radius`・`axes`・`directions`・`words`。
//! `exact` が偽なら、係数に平方根で書けない数があり、丸めた式についての答え。
//!
//! 影の JSON: `state` は `formula`（条件の和集合。`parts` の `text` は計算エンジンの文、`latex`）・`empty`・`points only`（有限個の点だけ）・
//! `pointwise`（式にできない。点ごとに `over`・`inside` で決める）・`undecided`。
//!
//! 計算の中身: 行の読み [`read`]、影を式にする [`quadric`]（2 次の正則な式）と [`project`]（ほか）、点の上の解の種類 [`solve`]、
//! 有限個の解の数と、解があるかの判定 [`ideal`]。近似の探索で「空」とは言わない
//!
//! 画面の点に写る 4 次元以上の点を求める [`crate::nd_fiber`]・範囲を決めた文字の影 [`crate::shadow`] とは別で、ここで消す $q$ は範囲の無い実数の全体

mod ideal;
mod pol;
mod project;
mod quadric;
pub(crate) mod quantified;
mod read;
pub(crate) mod seen;
mod solve;
pub(crate) mod swept;

use crate::exact::latex::{to_engine, to_latex, Style};
use crate::views::{written, Answer, Row};
use pol::{int, zero, Pol, Work, K};
use project::{holds, merged, simplified, Sys, Why, R};
use read::Reader;
use solve::{classify, Ctx, Kind, Part, Side};

/// 影の式を求める仕事の量
const EFFORT: u64 = 20_000_000;
/// 1 点の上の解を求める仕事の量（押した点 1 つなので、多めに）
const POINT: u64 = 100_000_000;

/// 読んだ関係式
struct Relation {
    /// 「かつ」の組の和集合。変数は、実部が 0..n、虚部が n..2n
    parts: Vec<Sys>,
    vars: Vec<String>,
    rounded: bool,
}

impl Relation {
    fn n(&self) -> usize {
        self.vars.len()
    }

    /// 一方（実部か虚部）を `at` に決めた、他方の関係（変数は 0..n）
    fn fixed(&self, real: bool, at: &[K]) -> Vec<Sys> {
        let n = self.n();
        let from = if real { 0 } else { n };
        let set = |p: &Pol| at.iter().enumerate().fold(p.clone(), |p, (k, v)| p.at(from + k, v)).renumber(n, &|i| i - (n - from));
        self.parts.iter().map(|s| s.iter().map(|(p, r)| (set(p), *r)).collect()).collect()
    }

    /// 関係を満たす点の全体（変数は 0..n）
    fn figures(&self, systems: &[Sys], effort: u64) -> Result<(Vec<Part>, bool), Why> {
        let c = Ctx::new(self.rounded, effort);
        let mut out = Vec::new();
        for s in systems {
            for p in classify(s, self.n(), &c)? {
                if !out.iter().any(|q: &Part| same(q, &p)) {
                    out.push(p);
                }
            }
        }
        Ok((out, !c.rounded.get()))
    }

    /// 影。変数は 0..n に付け替える
    fn shadow(&self, real: bool) -> Result<Vec<Sys>, Why> {
        let n = self.n();
        let work = Work::new(EFFORT);
        let gone: Vec<usize> = if real { (n..2 * n).collect() } else { (0..n).collect() };
        let mut out = Vec::new();
        for s in &self.parts {
            match quadric::shadow(s, n, real, &work)? {
                Some(parts) => out.extend(parts),
                None => out.extend(project::project(s, &gone, &work)?),
            }
        }
        let own = if real { 0 } else { n };
        let small: Vec<Sys> = out.iter().map(|s| s.iter().map(|(p, r)| (p.renumber(n, &|i| i - own), *r)).collect()).collect();
        Ok(merged(&small))
    }
}

/// 同じ点だけの図形か（「または」の両側に出た同じ解）
fn same(a: &Part, b: &Part) -> bool {
    a.kind == b.kind && a.side == b.side && a.dim == b.dim && a.at == b.at && a.center == b.center && a.radius2 == b.radius2 && a.dirs == b.dirs && a.axes == b.axes && !a.cut && !b.cut && (!a.at.is_empty() || a.radius2.is_some())
}

/// 画面の頼みに答える（[`crate::views::ASKS`] の `complexshadow`）
pub(crate) fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let _origin = crate::origin::Scope::enter([0.0; 3]);
    let mut args = args.splitn(4, ';').map(str::trim);
    let mut next = || args.next().unwrap_or("");
    let (job, vars, values, own) = (next(), next(), next(), next());
    if own.is_empty() && crate::declare::reads(row.source) {
        return Err("宣言で実の座標に書き直した行です（頼みの 4 つ目に、元の関係式を渡してください）".into());
    }
    let source = if own.is_empty() { row.source } else { own };
    let vars: Vec<String> = vars.split(',').map(crate::views::unwritten).filter(|v| !v.is_empty()).collect();
    let (f, vars) = read::relation(source, &vars, row.params)?;
    let reader = Reader { params: row.params, vars, real: false, rounded: false.into(), work: Work::new(EFFORT) };
    let parts = reader.formula(&f, false, 0)?.iter().filter_map(simplified).collect();
    let rel = Relation { parts, rounded: reader.rounded.get(), vars: reader.vars.clone() };
    let n = rel.n();
    let head = |body: String| {
        let names: Vec<String> = rel.vars.iter().map(|v| format!("\"{}\"", written(v))).collect();
        format!("{{\"vars\":[{}],{body}}}", names.join(","))
    };
    let point = || -> Result<Vec<K>, String> {
        let at = if values.is_empty() { Vec::new() } else { numbers(values, &reader, row)? };
        if at.len() != n {
            return Err(format!("点の成分は {n} 個書いてください（文字は {}）", rel.vars.join(", ")));
        }
        Ok(at)
    };
    match job {
        "summary" => {
            let slice = figure_json(rel.figures(&rel.fixed(false, &vec![zero(); n]), POINT), n, "実の点");
            Ok(Answer { head: head(format!("\"slice\":{slice},\"re\":{},\"im\":{}", shadow_json(&rel, true), shadow_json(&rel, false))), data: Vec::new() })
        }
        "over" | "under" => {
            let real = job == "over";
            let at = point()?;
            let rounded = rel.rounded || reader.rounded.get();
            let rel = Relation { rounded, ..rel };
            let what = if real { "この実部の点の上の解" } else { "この虚部の点の上の解" };
            let body = figure_json(rel.figures(&rel.fixed(real, &at), POINT), n, what);
            let names: Vec<String> = rel.vars.iter().map(|v| format!("\"{}\"", written(v))).collect();
            Ok(Answer { head: format!("{{\"vars\":[{}],\"solutions\":{body}}}", names.join(",")), data: Vec::new() })
        }
        "inside re" | "inside im" => {
            let real = job == "inside re";
            let shadow = rel.shadow(real);
            let nums = values.split(',').map(|t| t.trim().parse::<f64>().ok().and_then(crate::exact::num::rat_of_literal).map(pol::rat)).collect::<Option<Vec<K>>>().ok_or("点は、有限の数を並べてください")?;
            if nums.len() % n != 0 {
                return Err(format!("点の成分は {n} 個ずつ書いてください"));
            }
            let job = crate::timing::job();
            let mut data = Vec::new();
            for p in nums.chunks_exact(n) {
                if job.out_of_time() {
                    crate::timing::note_unfinished(&format!("点 {} 個まで", data.len()));
                    break;
                }
                data.push(match &shadow {
                    Ok(parts) => f32::from(u8::from(parts.iter().any(|s| holds(s, p)))),
                    Err(_) => rel.figures(&rel.fixed(real, p), EFFORT).map_or(f32::NAN, |(v, _)| f32::from(u8::from(!v.is_empty()))),
                });
            }
            Ok(Answer { head: head(format!("\"formula\":{},\"exact\":{}", shadow.is_ok(), !rel.rounded)), data })
        }
        _ => Err("内部エラー: 複素数の解の射影の指定が合っていません".into()),
    }
}

/// 点の成分。数の並びか、数とスライダーの式の並び
fn numbers(text: &str, reader: &Reader, row: &Row) -> Result<Vec<K>, String> {
    let plain: Option<Vec<K>> = text.split(',').map(|t| t.trim().parse::<f64>().ok().and_then(crate::exact::num::rat_of_literal).map(pol::rat)).collect();
    if let Some(v) = plain {
        return Ok(v);
    }
    let e = crate::parser::parse_with(&format!("({text})"), &crate::expand::names()).map_err(|e| e.to_string())?;
    let items = if let crate::parser::Expr::Tuple(v) = e { v } else { vec![e] };
    let own = Reader { params: row.params, vars: Vec::new(), real: false, rounded: false.into(), work: Work::new(EFFORT) };
    let out = items.iter().map(|e| own.number(e)).collect();
    if own.rounded.get() {
        reader.rounded.set(true);
    }
    out
}

fn list(v: Vec<String>) -> String {
    format!("[{}]", v.join(","))
}

fn num(v: f64) -> String {
    // −0 は 0 と書く
    if v.is_finite() { format!("{}", v + 0.0) } else { "null".into() }
}

fn point(p: &[f64]) -> String {
    list(p.iter().map(|v| num(*v)).collect())
}

fn why(w: Why) -> &'static str {
    match w {
        Why::Shape => "この形の関係式は、文字を消した式にできません。点ごとの解で決めてください",
        Why::Long => "計算が長くなるので、決められませんでした（空とは限りません）",
    }
}

/// 数の文（地の文。書けなければ小数）
fn number_text(k: &K) -> String {
    crate::exact::plain::text(&k.to_term()).unwrap_or_else(|| short(k.approx()))
}

fn short(v: f64) -> String {
    let v = format!("{:.6}", v);
    let v = v.trim_end_matches('0').trim_end_matches('.');
    if v == "-0" { "0".into() } else { v.replace('-', "−") }
}

fn root_text(k: &K) -> String {
    match k.as_rational().and_then(|q| crate::exact::algebraic::QRad::sqrt_rational(&q)) {
        Some(r) => number_text(&r),
        None => short(k.approx().sqrt()),
    }
}

/// 図形の名前（JSON の鍵・文）
fn name(p: &Part, n: usize) -> (&'static str, String) {
    // 縁の次元（領域なら 1 つ低い）
    let edge = p.dim.map(|d| if p.side == Side::On { d } else { d.saturating_sub(1) });
    let of = |low: (&'static str, &'static str), mid: (&'static str, &'static str), high: (&'static str, &'static str)| match edge {
        Some(1) => (low.0, low.1.to_string()),
        Some(2) => (mid.0, mid.1.to_string()),
        Some(d) => (high.0, format!("{d} 次元の{}", high.1)),
        None => (high.0, high.1.to_string()),
    };
    match (p.kind, p.side) {
        (Kind::Flat, _) => match p.dim {
            Some(d) if d == n && n > 0 => ("whole", "全体".into()),
            Some(0) => ("point", "点".into()),
            Some(1) => ("line", "直線".into()),
            Some(2) => ("plane", "平面".into()),
            d => ("flat", d.map_or("平らな図形".into(), |d| format!("{d} 次元の平面"))),
        },
        (Kind::Sphere, Side::On) => of(("circle", "円"), ("sphere", "球面"), ("sphere", "球面")),
        (Kind::Sphere, Side::Inside) => of(("disk", "円板"), ("ball", "球"), ("ball", "球面の内側")),
        (Kind::Sphere, Side::Outside) => of(("outside", "円の外側"), ("outside", "球の外側"), ("outside", "球面の外側")),
        (Kind::Ellipsoid, Side::On) => of(("ellipse", "楕円"), ("ellipsoid", "楕円面"), ("ellipsoid", "楕円面")),
        (Kind::Ellipsoid, Side::Inside) => of(("ellipse", "楕円の内側"), ("ellipsoid", "楕円面の内側"), ("ellipsoid", "楕円面の内側")),
        (Kind::Ellipsoid, Side::Outside) => of(("ellipse", "楕円の外側"), ("ellipsoid", "楕円面の外側"), ("ellipsoid", "楕円面の外側")),
        (k, s) => {
            let (key, text) = match k {
                Kind::Cylinder => ("cylinder", "円柱面"),
                Kind::EllipticCylinder => ("elliptic cylinder", "楕円柱面"),
                Kind::Hyperbola => ("hyperbola", "双曲線"),
                Kind::HyperbolicCylinder => ("hyperbolic cylinder", "双曲柱面"),
                Kind::OneSheet => ("one-sheeted hyperboloid", "一葉双曲面"),
                Kind::TwoSheets => ("two-sheeted hyperboloid", "二葉双曲面"),
                Kind::Cone => ("cone", "錐面"),
                Kind::Crossing if edge == Some(1) => ("crossing lines", "交わる 2 直線"),
                Kind::Crossing => ("crossing planes", "交わる 2 平面"),
                Kind::Parabola => ("parabola", "放物線"),
                Kind::ParabolicCylinder => ("parabolic cylinder", "放物柱面"),
                Kind::EllipticParaboloid => ("elliptic paraboloid", "楕円放物面"),
                Kind::HyperbolicParaboloid => ("hyperbolic paraboloid", "双曲放物面"),
                Kind::Slab if n == 1 => ("interval", "区間"),
                Kind::Slab if p.dim == Some(1) => ("segment", "線分"),
                Kind::Slab if p.dim == Some(2) => ("strip", "平行な 2 直線の間の帯"),
                Kind::Slab => ("slab", "平行な 2 平面の間"),
                Kind::Half if p.dim == Some(1) => ("half-line", "半直線"),
                Kind::Half if p.dim == Some(2) => ("half-plane", "半平面"),
                Kind::Half => ("half-space", "半空間"),
                Kind::Region => ("region", "領域"),
                Kind::Graph if edge == Some(1) => ("curve", "多項式のグラフの曲線"),
                Kind::Graph => ("surface", "多項式のグラフの面"),
                Kind::Algebraic if edge == Some(1) => ("curve", "代数曲線"),
                Kind::Algebraic if edge == Some(2) => ("surface", "代数曲面"),
                Kind::Algebraic => ("variety", "代数的な図形（次元は決めていません）"),
                _ => ("quadric", "2 次の図形"),
            };
            let side = match s {
                Side::Outside if key == "segment" => "を除いた、直線の残り",
                Side::Inside if !matches!(k, Kind::Half | Kind::Region | Kind::Slab) => "の内側",
                Side::Outside => "の外側",
                _ => "",
            };
            (key, format!("{text}{side}"))
        }
    }
}

fn part_words(p: &Part, n: usize) -> String {
    let (_, name) = name(p, n);
    let mut notes = Vec::new();
    if p.kind == Kind::Flat {
        if p.dim == Some(n) && n > 0 {
            return name;
        }
        if p.dim == Some(0) && p.at.len() == p.count {
            let show = |k: usize| match &p.exact[k] {
                Some(v) => v.iter().map(number_text).collect::<Vec<_>>().join(", "),
                None => p.at[k].iter().map(|v| short(*v)).collect::<Vec<_>>().join(", "),
            };
            let all: Vec<String> = (0..p.count).map(|k| if n == 1 { show(k) } else { format!("({})", show(k)) }).collect();
            return format!("{} 点: {}", p.count, all.join("、"));
        }
        let count = match (p.count, p.dim) {
            (1, _) => String::new(),
            (k, Some(0)) => format!("{k} 点"),
            (k, Some(1)) => format!("平行な {k} 本の"),
            (k, _) => format!("平行な {k} 枚の"),
        };
        let body = if p.dim == Some(0) && p.count > 1 { count } else { format!("{count}{name}") };
        return if p.cut { format!("{body}の一部") } else { body };
    }
    if let (Kind::Slab, 1, [a, b]) = (p.kind, n, &p.at[..]) {
        let end = |k: usize, v: &[f64]| p.exact[k].as_ref().map_or_else(|| short(v[0]), |v| number_text(&v[0]));
        let closed = p.open == (p.side == Side::Outside);
        let marks = if closed { ("[", "]") } else { ("(", ")") };
        return format!("{} {}{}, {}{}{}", "区間", marks.0, end(0, a), end(1, b), marks.1, if p.side == Side::Outside { " の外側" } else { "" });
    }
    let round = matches!(p.kind, Kind::Sphere | Kind::Cylinder);
    if let Some(c) = p.center.as_ref().filter(|_| round && p.kind == Kind::Sphere) {
        notes.push(format!("中心 ({})", c.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ")));
    }
    if let Some(r) = &p.radius2 {
        notes.push(format!("半径 {}", root_text(r)));
    } else if matches!(p.kind, Kind::Ellipsoid | Kind::EllipticCylinder) {
        notes.push(format!("半軸 {}", p.axes.iter().map(|a| short(a.1)).collect::<Vec<_>>().join("・")));
    }
    if matches!(p.side, Side::Inside | Side::Outside) && p.kind != Kind::Region {
        notes.push(if p.open { "縁を含まない".into() } else { "縁を含む".into() });
    }
    let cut = if p.cut { "の一部" } else { "" };
    if notes.is_empty() { format!("{name}{cut}") } else { format!("{name}{cut}（{}）", notes.join("、")) }
}

fn part_json(p: &Part, n: usize) -> String {
    let (key, _) = name(p, n);
    let mut out = vec![format!("\"kind\":\"{key}\""), format!("\"dim\":{}", p.dim.map_or("null".into(), |d| d.to_string()))];
    if p.kind == Kind::Flat {
        out.push(format!("\"count\":{}", p.count));
    }
    // 見つけた点のうち、図形そのものでないものは標本
    let at = match p.kind {
        Kind::Flat => "points",
        Kind::Slab => "edges",
        _ => "samples",
    };
    if !p.at.is_empty() {
        out.push(format!("\"{at}\":{}", list(p.at.iter().map(|p| point(p)).collect())));
    }
    if p.exact.iter().all(Option::is_some) && !p.exact.is_empty() {
        out.push(format!("\"latex\":{}", list(p.exact.iter().flatten().map(|v| list(v.iter().map(|k| format!("\"{}\"", escaped(&coef(k, true)))).collect())).collect())));
    }
    let side = match p.side {
        Side::On => "on",
        Side::Inside => "inside",
        Side::Outside => "outside",
    };
    if p.side != Side::On {
        out.push(format!("\"side\":\"{side}\",\"open\":{}", p.open));
    }
    if let Some(c) = &p.center {
        out.push(format!("\"center\":{}", point(c)));
    }
    if let Some(r) = p.radius {
        out.push(format!("\"radius\":{}", num(r)));
    }
    if let Some(r) = &p.radius2 {
        out.push(format!("\"radius2\":\"{}\"", escaped(coef(r, false).trim_start_matches('(').trim_end_matches(')'))));
    }
    if !p.axes.is_empty() {
        out.push(format!("\"axes\":{}", list(p.axes.iter().map(|(d, s, real)| format!("{{\"direction\":{},\"semi\":{},\"real\":{real}}}", point(d), num(*s))).collect())));
    }
    if !p.dirs.is_empty() {
        out.push(format!("\"directions\":{}", list(p.dirs.iter().map(|d| point(d)).collect())));
    }
    if p.cut {
        out.push("\"cut\":true".into());
    }
    out.push(format!("\"words\":\"{}\"", part_words(p, n)));
    format!("{{{}}}", out.join(","))
}

fn figure_json(found: Result<(Vec<Part>, bool), Why>, n: usize, what: &str) -> String {
    match found {
        Err(Why::Shape) => format!("{{\"state\":\"undecided\",\"why\":\"{what}の形は、まだ決められません（空とは限りません）\"}}"),
        Err(w) => format!("{{\"state\":\"undecided\",\"why\":\"{}\"}}", why(w)),
        Ok((v, exact)) if v.is_empty() => format!("{{\"state\":\"empty\",\"exact\":{exact},\"words\":\"{what}はありません{}\"}}", rough(exact)),
        Ok((v, exact)) => {
            let words: Vec<String> = v.iter().map(|p| part_words(p, n)).collect();
            format!("{{\"state\":\"found\",\"exact\":{exact},\"parts\":{},\"words\":\"{}{}\"}}", list(v.iter().map(|p| part_json(p, n)).collect()), words.join(" と "), rough(exact))
        }
    }
}

fn rough(exact: bool) -> &'static str {
    if exact { "" } else { "（係数か点の座標を丸めた、近似の式について）" }
}

fn escaped(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 係数の文（LaTeX か、計算エンジンの文）
fn coef(k: &K, latex: bool) -> String {
    let t = k.to_term();
    if latex { to_latex(&t, &Style { decimal: false, input: false }) } else { to_engine(&t) }
}

fn letter(name: &str, latex: bool) -> String {
    if !latex {
        return written(name);
    }
    let base = |s: &str| if s.chars().count() == 1 { s.to_string() } else { format!("\\{s}") };
    match crate::expand::split_subscript(name) {
        Some((h, d)) => format!("{}_{{{d}}}", base(h)),
        None => base(name),
    }
}

/// 関係の文。定数は右辺に移す
fn relation_text((p, r): &(Pol, R), vars: &[String], latex: bool) -> String {
    let none = vec![0; p.n];
    let c = p.t.get(&none).cloned().unwrap_or_else(zero);
    let mut terms: Vec<(&Vec<u16>, &K)> = p.t.iter().filter(|(e, _)| **e != none).collect();
    terms.sort_by(|a, b| b.0.iter().sum::<u16>().cmp(&a.0.iter().sum()).then(b.0.cmp(a.0)));
    let flip = terms.first().is_some_and(|t| t.1.sign() < 0);
    let by = |k: &K| if flip { k.neg() } else { k.clone() };
    let mut out = String::new();
    for (e, k) in terms {
        let k = by(k);
        let minus = k.sign() < 0 && k.terms().len() == 1;
        let k = if minus { k.neg() } else { k };
        out.push_str(if minus { "-" } else if out.is_empty() { "" } else { "+" });
        if k != int(1) {
            let t = coef(&k, latex);
            let plain = t.chars().all(|c| c.is_ascii_digit());
            out.push_str(&if plain || latex && k.terms().len() == 1 { t } else { format!("({t})") });
        }
        let letters: Vec<String> = e.iter().zip(vars).filter(|(k, _)| **k > 0).map(|(k, v)| {
            let v = letter(v, latex);
            if *k == 1 { v } else if latex { format!("{v}^{{{k}}}") } else { format!("{v}^({k})") }
        }).collect();
        out.push_str(&letters.join(" "));
    }
    let sign = match (r, flip, latex) {
        (R::Eq, ..) => "=",
        (R::Ne, _, true) => "\\ne ",
        (R::Ne, ..) => "≠",
        (R::Le, false, true) => "\\le ",
        (R::Le, false, false) => "<=",
        (R::Le, true, true) => "\\ge ",
        (R::Le, true, false) => ">=",
        (R::Lt, false, _) => "<",
        (R::Lt, true, _) => ">",
    };
    let right = coef(&by(&c).neg(), latex);
    // 右辺の数 1 つに括弧は要らない（(-1)・(3/2)）
    let bare = right.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| !t.contains(['(', ')']));
    format!("{out}{sign}{}", bare.unwrap_or(&right))
}

/// 条件の組が、同じ中心の球の間（円環・殻）なら (中心, 内の半径の 2 乗・含むか, 外の半径の 2 乗・含むか)
fn band(s: &Sys, n: usize) -> Option<(Vec<K>, (K, bool), (K, bool))> {
    let [a, b] = &s[..] else { return None };
    let mut ends = Vec::new();
    for (p, r) in [a, b] {
        let strict = match r {
            R::Le => false,
            R::Lt => true,
            _ => return None,
        };
        let (m, l, c) = p.quadratic(&(0..n).collect::<Vec<_>>())?;
        let k = m[0][0].clone();
        if k.is_zero() || m.iter().enumerate().any(|(i, r)| r.iter().enumerate().any(|(j, v)| if i == j { *v != k } else { !v.is_zero() })) {
            return None;
        }
        // k|x|² + l·x + c = k|x − x₀|² − (|l|²/4k − c)
        let half = pol::div(&int(-1), &k.mul(&int(2)));
        let center: Vec<K> = l.iter().map(|v| v.mul(&half)).collect();
        let r2 = pol::dot(&center, &center).sub(&pol::div(&c, &k));
        ends.push((k.sign() > 0, center, r2, !strict));
    }
    ends.sort_by_key(|e| e.0);
    let [(false, c, inner, i), (true, d, outer, o)] = <[_; 2]>::try_from(ends).ok()? else { return None };
    (c == d && inner.sign() > 0 && outer.sub(&inner).sign() > 0).then_some((c, (inner, i), (outer, o)))
}

fn shadow_json(rel: &Relation, real: bool) -> String {
    let n = rel.n();
    let what = if real { "実部への射影" } else { "虚部への射影" };
    let exact = !rel.rounded;
    let parts = match rel.shadow(real) {
        Ok(p) => p,
        Err(w) => return finite(rel, real).unwrap_or_else(|| {
            let state = if w == Why::Shape { "pointwise" } else { "undecided" };
            format!("{{\"state\":\"{state}\",\"why\":\"{}\"}}", why(w))
        }),
    };
    // 組ごとの図形の種類。空と決まった組は落とす
    let mut kept: Vec<(Sys, Option<Vec<Part>>)> = Vec::new();
    for s in parts {
        let c = Ctx::new(rel.rounded, EFFORT / 20);
        let shape = classify(&s, n, &c).ok().filter(|_| c.rounded.get() == rel.rounded);
        if shape.as_ref().is_none_or(|v| !v.is_empty()) {
            kept.push((s, shape));
        }
    }
    if kept.is_empty() {
        return format!("{{\"state\":\"empty\",\"exact\":{exact},\"words\":\"{what}は空です{}\"}}", rough(exact));
    }
    let points: Option<Vec<&Part>> = kept.iter().map(|(_, v)| v.as_ref()).collect::<Option<Vec<_>>>().map(|v| v.into_iter().flatten().collect());
    if let Some(v) = points.filter(|v| v.iter().all(|p| p.kind == Kind::Flat && p.dim == Some(0) && p.at.len() == p.count)) {
        return points_json(v.iter().flat_map(|p| p.at.iter().cloned().zip(p.exact.iter().cloned())).collect(), n, exact, what);
    }
    let mut words = Vec::new();
    let mut out = Vec::new();
    for (s, shape) in &kept {
        let join = |latex: bool| {
            let v: Vec<String> = s.iter().map(|r| relation_text(r, &rel.vars, latex)).collect();
            if latex { v.join(",\\ ") } else { v.join("∧") }
        };
        let mut fields = vec![format!("\"text\":\"{}\"", escaped(&join(false))), format!("\"latex\":\"{}\"", escaped(&join(true)))];
        fields.push(format!("\"relations\":{}", list(s.iter().map(|r| format!("\"{}\"", escaped(&relation_text(r, &rel.vars, false)))).collect())));
        // 形の名前は、組が 1 つの図形で、言い切れるときだけ
        let named = if s.is_empty() {
            Some(("whole", "全体".to_string(), String::new()))
        } else if let Some((c, inner, outer)) = band(s, n) {
            let (key, text) = if n == 2 { ("annulus", "円環") } else { ("shell", "球殻") };
            let size = |v: &(K, bool)| format!("{}（縁を{}）", root_text(&v.0), if v.1 { "含む" } else { "含まない" });
            let center: Vec<f64> = c.iter().map(K::approx).collect();
            Some((key, format!("{text}（中心 ({})、内の半径 {}、外の半径 {}）", c.iter().map(number_text).collect::<Vec<_>>().join(", "), size(&inner), size(&outer)), format!(",\"center\":{},\"inner\":{},\"outer\":{}", point(&center), num(inner.0.approx().sqrt()), num(outer.0.approx().sqrt()))))
        } else {
            match shape.as_deref() {
                Some([p]) if !matches!(p.kind, Kind::Region | Kind::Algebraic | Kind::Quadric) => {
                    let json = part_json(p, n);
                    Some((name(p, n).0, part_words(p, n), format!(",\"shape\":{json}")))
                }
                _ => None,
            }
        };
        let (key, text, more) = named.unwrap_or_else(|| ("set", join(false), String::new()));
        fields.push(format!("\"kind\":\"{key}\"{more}"));
        fields.push(format!("\"nonempty\":{}", if shape.is_some() || s.is_empty() { "true" } else { "null" }));
        words.push(text);
        out.push(format!("{{{}}}", fields.join(",")));
    }
    format!("{{\"state\":\"formula\",\"exact\":{exact},\"parts\":{},\"words\":\"{what}: {}{}\"}}", list(out), escaped(&words.join(" または ")), rough(exact))
}

fn points_json(mut v: Vec<(Vec<f64>, Option<Vec<K>>)>, n: usize, exact: bool, what: &str) -> String {
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    v.dedup_by(|a, b| a.1.is_some() && a.1 == b.1 || (a.1.is_none() || b.1.is_none()) && a.0.iter().zip(&b.0).all(|(x, y)| (x - y).abs() <= 1e-12 * (1.0 + x.abs())));
    let part = Part { at: v.iter().map(|p| p.0.clone()).collect(), exact: v.iter().map(|p| p.1.clone()).collect(), count: v.len(), ..Part::points() };
    format!("{{\"state\":\"points only\",\"exact\":{exact},\"parts\":[{}],\"words\":\"{what}は {}（だけ）{}\"}}", part_json(&part, n), part_words(&part, n), rough(exact))
}

/// 式にできないが、解の全体が有限個の点なら、その実部・虚部
fn finite(rel: &Relation, real: bool) -> Option<String> {
    let n = rel.n();
    // 等式が座標より少なければ、ふつう点だけにはならない
    if rel.parts.iter().any(|s| s.iter().filter(|r| r.1 == R::Eq).count() < 2 * n) {
        return None;
    }
    let c = Ctx::new(rel.rounded, EFFORT);
    let mut all = Vec::new();
    for s in &rel.parts {
        for p in classify(s, 2 * n, &c).ok()? {
            if p.kind != Kind::Flat || p.dim != Some(0) || p.at.len() != p.count {
                return None;
            }
            let own = if real { 0..n } else { n..2 * n };
            all.extend(p.at.iter().zip(&p.exact).map(|(a, e)| (a[own.clone()].to_vec(), e.as_ref().map(|e| e[own.clone()].to_vec()))));
        }
    }
    let what = if real { "実部への射影" } else { "虚部への射影" };
    let exact = !c.rounded.get();
    if all.is_empty() {
        return Some(format!("{{\"state\":\"empty\",\"exact\":{exact},\"words\":\"{what}は空です{}\"}}", rough(exact)));
    }
    Some(points_json(all, n, exact, what))
}
