//! 分割の幅の極限の行の文と絵: 積分の形と厳密値・どの選び方でも同じか・|Δ| と値の広がりのグラフ・▶ で細かくなる短冊
//!
//! ⚙: `steps`（δ の段の数）・`show`（空: 短冊と、下の和から上の和までの帯、`ring`: 短冊だけ、`none`: 描かない）

use super::make::{make, refined, Kind as Way};
use super::{between, rules, told, Answer, Any, Asked, Net, Settled, Verdict};
use crate::ellipsis::tex_of;
use crate::expand::Expander;
use crate::netlimit::spread::{cumulative, Shell};
use crate::parser::Expr;
use crate::scene::{Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::views::darboux::Basis;
use crate::views::partition::{short, Nodes};
use crate::views::riemann::draw::{layers, Bar};
use crate::views::riemann::form::{self, name_tex};
use crate::views::riemann::{Kind, Sum, Tags};
use crate::views::Row;

/// 図に描く短冊の数の目安（これより細かい段は、1 つ前の段の図のまま）
const BARS: usize = 512;

pub(super) fn scene(row: &Row, x: &mut Expander, net: &Net, a: &Answer, steps: usize, outside: Option<bool>) -> Result<Scene, String> {
    let mut s = Scene::new(kind(net, a, outside));
    if let Some(t) = line(x, net, a, outside) {
        s.note(format!("${t}$"));
    }
    if let Some(t) = every(net, a) {
        s.note(t);
    }
    if !(net.asked.arbitrary || outside.is_some()) && matches!(a.any, Any::Differ(..) | Any::Unknown) {
        if let Some(r) = rule(&net.asked) {
            s.note(format!("この行の選び方（{r}）のままでの値: {}", own_text(a)));
        }
    }
    // 代表点の今の取り方（どの選び方でも同じ極限でも、この行がどれかは言う）
    if outside.is_none() {
        let own = net.asked.parts.iter().find(|p| p.sum.kind == Kind::Tagged);
        let told = own.filter(|p| p.wide.is_none()).and_then(|p| crate::expand::isolated(|| p.sum.manner(x)));
        if let Some(m) = told.or_else(|| own.and_then(|_| rule(&net.asked))) {
            s.note(format!("代表点の取り方: {m}"));
        }
    }
    let last = net.next.saturating_sub(1).max(1);
    s.note(format!("数値判定: |Δ| が δ より小さい分割（今の分割を細かくしたもの・等分・片寄せ・乱数）を、δ = {} から {} まで段ごとに {} 通りずつ調べました", net.power(1), net.power(last), net.ways()));
    if let (true, Some(e)) = (net.counts[1] > 0 && !net.own.is_empty(), &net.failed) {
        s.note(format!("値を計算できない分割は除きました（{e}）"));
    } else if let (true, Some(e)) = (net.own.is_empty(), &net.failed) {
        s.note(format!("この行の選び方では計算できません（{e}）"));
    }
    if let (Verdict::Differ(..), Some(l)) = (a.own, net.own.last().filter(|_| !net.asked.arbitrary && outside.is_none())) {
        let one = |e: &super::End| format!("{}では {}", way(&e.at), told(e.e));
        s.note(format!("例: {}、{}", one(&l.lo), one(&l.hi)));
    }
    for n in a.why.iter().chain(&net.asked.notes) {
        s.note(n.clone());
    }
    let ks: Vec<usize> = (1..=steps).collect();
    let deltas: Vec<f64> = ks.iter().map(|&k| net.delta(k)).collect();
    s.graphs = vec![graph(net, a, &ks, &deltas)];
    s.band = true;
    let levels = levels(net, &ks);
    let show = row.settings.text("show").unwrap_or("");
    let mut frames = Frames { name: "δ".into(), times: deltas.clone(), at: 0, tracks: Vec::new(), texts: Vec::new() };
    let wide = net.asked.parts.iter().find_map(|p| p.wide.as_ref());
    let counts = match wide {
        Some(w) if show != "none" => super::wide::figure(row, x, &net.asked, w, &deltas, &mut s, &mut frames),
        _ => levels.iter().map(Nodes::count).collect(),
    };
    frames.texts = texts(net, &ks, &counts, show != "none", if wide.is_some() { "小片" } else { "小区間" });
    if show != "none" && wide.is_none() {
        let part = net.asked.parts.iter().find(|p| p.sum.weight.is_none() && p.wide.is_none());
        let sums: Vec<Option<Sum>> = levels.iter().map(|n| part.filter(|p| p.of == 0).and_then(|p| Asked::placed(p, n, None).or_else(|| reread(x, &net.asked, p, n)))).collect();
        // 今の分割を細かくしたものの、小区間ごとの下限と上限（図の分割と同じものだけ）
        let cells: Vec<Vec<[f64; 2]>> = levels.iter().enumerate().map(|(i, n)| {
            let k = (0..=i).rev().find(|&k| net.cells.get(k).is_some_and(|c| c.len() == n.count()));
            k.map_or(Vec::new(), |k| net.cells[k].to_vec())
        }).collect();
        strips(row, x, &levels, &sums, &cells, show != "ring" && net.asked.by_extremes(), &mut s, &mut frames);
    }
    keep_fill(&mut s, show == "none" && net.asked.parts.iter().any(|p| p.sum.weight.is_none()));
    s.frames = Some(frames);
    Ok(s)
}

/// 短冊を描かないときも、空の塗りの層を置く（⚙ の「面の濃さ」が消えて、下の欄の位置が動かないように）
pub(super) fn keep_fill(s: &mut Scene, hidden: bool) {
    if hidden {
        s.fill(Layer::new(Role::Main, &[]));
    }
}

/// 番号の式で書いた代表点の和を、別の分割で
fn reread(x: &mut Expander, asked: &Asked, p: &super::Part, nodes: &Nodes) -> Option<Sum> {
    let x = &mut Expander::new(x.defs, x.params);
    (p.sum.kind == Kind::Tagged && !p.sum.written.is_empty()).then_some(())?;
    let mut args = vec![Expr::Var(p.sum.name.clone())];
    args.extend(p.sum.written.iter().cloned());
    crate::views::partition::replaced(&[(asked.moved[p.of].name.clone(), nodes.clone())], || {
        super::apart(None, || {
            let s = Sum::of(x, "rsum", &args).ok()?;
            // 分割を替えている間に、代表点の値まで決めておく
            let tags = (1..=nodes.count()).map(|k| s.tag(x, k)).collect::<Result<Vec<Expr>, String>>().ok()?;
            Some(Sum { tags: Tags::Items(tags), ..s })
        })
    })
}

/// 行の選び方の名前
fn rule(asked: &Asked) -> Option<String> {
    let p = asked.parts.iter().find(|p| p.sum.kind == Kind::Tagged)?;
    if let Some(w) = &p.wide {
        let mut names: Vec<String> = Vec::new();
        for r in w.pieces.axes.iter().filter_map(|a| tag_rule(&a.tags)) {
            if !names.contains(&r) {
                names.push(r);
            }
        }
        return Some(names.join("・"));
    }
    tag_rule(&p.sum.tags)
}

fn tag_rule(tags: &Tags) -> Option<String> {
    match tags {
        Tags::Chosen(c) => Some(c.rule.label()),
        Tags::Share(s) => Some(if *s == 0.0 { "左端".into() } else if *s == 1.0 { "右端".into() } else if *s == 0.5 { "真ん中".into() } else { format!("割合 {}", short(*s)) }),
        Tags::Items(_) => Some("並べて書いた点".into()),
        Tags::Term(..) => Some("書いた式".into()),
    }
}

/// 作り方の名前
fn way(at: &[f64]) -> String {
    let names = ["今の分割を細かくしたもの", "等分", "左に寄せた分割", "右に寄せた分割", "1 か所だけ粗い分割", "乱数の分割", "点が無理数の分割", "乱数の分割"];
    let j = at.last().copied().unwrap_or(0.0) as usize;
    let n: Vec<String> = at[..at.len().saturating_sub(1)].iter().map(|n| n.to_string()).collect();
    format!("{}（{} 個の小区間）", names.get(j).unwrap_or(&"組にした分割"), n.join("・"))
}

fn own_text(a: &Answer) -> String {
    match a.own {
        Verdict::Value(v) => told(v),
        Verdict::Infinite(v) => told(v),
        Verdict::Differ(l, h) => format!("分割の作り方で {}変わる", between(l, h)),
        Verdict::Unknown => "数値では決められません".into(),
    }
}

/// 種類の文
fn kind(net: &Net, a: &Answer, outside: Option<bool>) -> String {
    let exact = a.settled.as_ref().is_some_and(|s| s.basis == Basis::Proven);
    let is = |v: f64| if v.is_infinite() || exact && short(v).len() <= 6 && short(v).parse() == Ok(v) { "=" } else { "≈" };
    if let Some(max) = outside {
        let side = if max { "上限" } else { "下限" };
        return match a.any {
            Any::Same(v) => format!("極限の{side} {} {}（どの選び方でも）", is(v), told(v)),
            Any::Differ(l, h) => format!("極限の{side} ≈ {}（極限は、選び方で {}）", told(if max { h } else { l }), between(l, h)),
            _ => "極限を数値では決められません".into(),
        };
    }
    if net.asked.arbitrary {
        return match a.any {
            Any::Same(v) => format!("極限 {} {}（どの選び方でも）", is(v), told(v)),
            Any::Differ(l, h) => format!("極限なし（代表点の選び方で {}）", between(l, h)),
            _ => "極限を数値では決められません".into(),
        };
    }
    let tail = match a.any {
        Any::Same(_) => "（どの選び方でも）",
        Any::Differ(..) => "（この選び方のとき）",
        _ => "",
    };
    match a.own {
        Verdict::Value(v) | Verdict::Infinite(v) => format!("極限 {} {}{tail}", is(v), told(v)),
        Verdict::Differ(l, h) => format!("極限なし（分割の作り方で {}）", between(l, h)),
        Verdict::Unknown => "極限を数値では決められません".into(),
    }
}

/// どの選び方でも同じか、の 1 行
fn every(net: &Net, a: &Answer) -> Option<String> {
    let whole = net.asked.single().filter(|_| net.asked.by_extremes()).and_then(|p| p.whole.as_ref());
    let sampled = || {
        if net.asked.by_extremes() {
            "上の和と下の和を、数値で確かめました".to_string()
        } else {
            format!("{} の選び方を、数値で確かめました", rules().iter().map(|r| r.label()).collect::<Vec<_>>().join("・"))
        }
    };
    let wide = net.asked.single().filter(|p| p.wide.is_some()).and_then(|p| p.whole.as_ref()).filter(|i| i.equal == Some(true));
    let why = match (&a.settled, whole) {
        (Some(_), None) if wide.is_some() => format!("{}・{}", wide.map_or("", |i| &i.reason), a.basis.text()),
        (Some(_), None) => format!("中の和がどれもリーマン積分できるので。{}", a.basis.text()),
        (_, Some(i)) if a.basis != Basis::Numeric || i.equal.is_some() => format!("{}・{}", i.reason, i.basis.text()),
        _ => wide.map_or_else(sampled, |i| format!("{}・{}", i.reason, i.basis.text())),
    };
    Some(match (&a.any, whole.or(wide).and_then(|i| i.equal)) {
        (Any::None, _) => return None,
        (Any::Same(v), Some(true)) => format!("どの選び方でも同じ値 {} です（リーマン積分できる。{why}）", told(*v)),
        (Any::Same(v), _) => format!("どの選び方でも {} です（{why}）", told(*v)),
        (Any::Differ(l, h), Some(false)) => format!("選び方で {}変わります（リーマン積分できない。{why}）", between(*l, *h)),
        (Any::Differ(l, h), _) => format!("選び方で {}変わります（{why}）", between(*l, *h)),
        (Any::Unknown, _) => format!("どの選び方でも同じかは、数値では決められません{}", whole.map_or(String::new(), |i| format!("（{}）", i.reason))),
    })
}

/// 和 1 つの積分の形 $\int_a^bf\,dx$ の LaTeX
pub(super) fn integral_tex(x: &mut Expander, s: &Sum) -> Option<String> {
    let at = Expr::Var("x".into());
    let body = s.f.opened(x, &at)?;
    let tex = |e: &Expr| Some(tex_of(e)).filter(|t| !t.contains("\\ldots"));
    let t = tex(&body)?;
    let t = if matches!(body, Expr::Bin(crate::parser::BinOp::Add | crate::parser::BinOp::Sub, ..) | Expr::Neg(_)) { format!("\\left({t}\\right)") } else { t };
    let ends = |e: Expr| tex(&crate::views::riemann::read::tidied(&e));
    let (a, b) = (ends(s.nodes.expr(0))?, ends(s.nodes.expr(s.nodes.count()))?);
    match &s.weight {
        None => Some(format!("\\int_{{{a}}}^{{{b}}}{t}\\,dx")),
        Some(g) => Some(format!("\\int_{{{a}}}^{{{b}}}{t}\\,d\\left({}\\right)", tex(&g.opened(x, &at)?)?)),
    }
}

/// 和を文字にした式の LaTeX の、文字の所に `parts` を入れる
fn filled(frame: &Expr, parts: &[String]) -> Option<String> {
    // 書けない名前（#sum0）でなく、ふつうの名前で LaTeX にしてから替える
    let mark = |i: usize| Expr::Index { name: "riemannpart".into(), index: Box::new(Expr::Num(i as f64)) };
    let e = frame.substitute(&|v| v.strip_prefix("#sum").and_then(|i| i.parse().ok()).map(mark));
    let whole = matches!(frame, Expr::Var(_));
    let mut t = tex_of(&e);
    for (i, p) in parts.iter().enumerate() {
        let p = if whole || !p.contains(['+', '-']) || p.starts_with("\\int") { p.clone() } else { format!("\\left({p}\\right)") };
        t = t.replace(&tex_of(&mark(i)), &p);
    }
    let bad = t.contains("\\ldots") || t.contains('#') || t.contains("riemannpart");
    (!bad && t.len() <= 300).then_some(t)
}

/// 行の LaTeX: $\lim_{|\Delta|\to0}R(f,\Delta,\zeta)=\int_0^1x^2\,dx=\frac13$
fn line(x: &mut Expander, net: &Net, a: &Answer, outside: Option<bool>) -> Option<String> {
    let asked = &net.asked;
    let heads: Option<Vec<String>> = asked
        .parts
        .iter()
        .map(|p| {
            if let Some(w) = &p.wide {
                return w.head(x);
            }
            if !p.sum.written.is_empty() {
                return Some(form::head(&p.sum));
            }
            // 区間の数は、細かくすると変わる n のまま
            form::written(&p.sum).map(|mut t| {
                t.indices.iter_mut().for_each(|i| i[2] = "n".into());
                t.tex()
            })
        })
        .collect();
    let left = heads.and_then(|h| filled(&asked.frame, &h));
    let names: Vec<String> = asked.moved.iter().map(|m| format!("\\left|{}\\right|", name_tex(&m.name))).collect();
    let under = if names.len() == 1 { format!("{}\\to0", names[0]) } else { format!("\\left({}\\right)\\to\\left({}\\right)", names.join(","), vec!["0"; names.len()].join(",")) };
    let tag = asked.parts.iter().find_map(|p| if let Tags::Chosen(c) = &p.sum.tags { Some(name_tex(c.name())) } else { None }).unwrap_or_else(|| "\\zeta".into());
    let head = match outside {
        Some(max) => format!("\\{}_{{{tag}}}", if max { "sup" } else { "inf" }),
        None => String::new(),
    };
    let left = left.map(|t| {
        let sum = matches!(asked.frame, Expr::Bin(crate::parser::BinOp::Add | crate::parser::BinOp::Sub, ..));
        format!("{head}\\lim_{{{under}}}{}", if sum { format!("\\left({t}\\right)") } else { t })
    });
    let mut out = left.unwrap_or_default();
    let value = |x: &Expander, v: f64, form: Option<&Expr>, sure: bool| -> String {
        let (mut n, mut exact) = form::number_tex(v);
        if v.is_finite() && v.abs() >= 1e9 {
            let e = v.abs().log10().floor();
            (n, exact) = (format!("{}\\cdot10^{{{e}}}", short(v / 10f64.powf(e))), false);
        }
        match form.and_then(|e| form::exact_value(x, e, v)).filter(|t| *t != n) {
            Some(t) if exact => format!("={t}={n}"),
            Some(t) => format!("={t}\\approx {n}"),
            None => format!("{}{n}", if exact && sure { "=" } else { "\\approx " }),
        }
    };
    match (&a.settled, outside, &a.any) {
        (Some(s), ..) => {
            out.push_str(&settled_tex(x, asked, s).map_or(String::new(), |t| format!("={t}")));
            out.push_str(&value(x, s.value, s.form.as_ref(), s.basis == Basis::Proven || s.value.is_infinite()));
        }
        (None, Some(max), Any::Differ(l, h)) => {
            let v = if max { *h } else { *l };
            let i = asked.single().and_then(|p| p.whole.as_ref());
            let form = i.and_then(|i| if max { i.upper_form.as_ref() } else { i.lower_form.as_ref() });
            out.push_str(&value(x, v, form, a.basis == Basis::Proven));
        }
        _ => {
            let v = match (&a.any, a.own) {
                (Any::Same(v), _) if asked.arbitrary || outside.is_some() => *v,
                (_, Verdict::Value(v) | Verdict::Infinite(v)) if !asked.arbitrary && outside.is_none() => v,
                _ => return None,
            };
            // 重み g の和は、∫ f dg の形も
            if let Some(t) = asked.single().filter(|p| p.sum.weight.is_some()).and_then(|p| integral_tex(x, &p.sum)) {
                out.push_str(&format!("={t}"));
            }
            out.push_str(&value(x, v, None, v.is_infinite()));
        }
    }
    (!out.starts_with(['=', '\\']) || out.starts_with("\\lim") || out.starts_with("\\sup") || out.starts_with("\\inf") || out.starts_with('=')).then_some(out)
}

/// 和を ∫（上積分・下積分）に替えた式の LaTeX
fn settled_tex(x: &mut Expander, asked: &Asked, s: &Settled) -> Option<String> {
    let parts: Option<Vec<String>> = asked
        .parts
        .iter()
        .map(|p| {
            if let Some(w) = &p.wide {
                return w.tex(x);
            }
            let t = integral_tex(x, &p.sum)?;
            let equal = p.whole.as_ref().is_some_and(|i| i.equal == Some(true));
            // 積分できない関数の上の和・下の和は、上積分・下積分へ
            let word = if p.sum.kind == Kind::Upper { "\\overline" } else { "\\underline" };
            Some(if equal { t } else { t.replacen("\\int_", &format!("{word}{{\\int}}_"), 1) })
        })
        .collect();
    if asked.parts.is_empty() {
        return None;
    }
    filled(&s.frame, &parts?)
}

/// |Δ| と値の広がりの小さなグラフ
fn graph(net: &Net, a: &Answer, ks: &[usize], deltas: &[f64]) -> MiniSeries {
    let finite = |v: f64| if v.is_finite() { v } else { f64::NAN };
    let pick = |shells: &[Shell], f: fn((f64, f64)) -> f64| -> Vec<f64> {
        let all = cumulative(shells);
        ks.iter().map(|&k| shells.iter().position(|s| s.k == k).map_or(f64::NAN, |i| finite(f(all[i])))).collect()
    };
    let (shells, names) = if net.any.is_empty() {
        (&net.own, ["最大", "最小"])
    } else if net.asked.by_extremes() {
        (&net.any, ["上の和", "下の和"])
    } else {
        (&net.any, ["選び方で最大", "選び方で最小"])
    };
    let mut series = vec![Series { name: names[0].into(), ys: pick(shells, |b| b.1) }, Series { name: names[1].into(), ys: pick(shells, |b| b.0) }];
    let limit = match (a.own, &a.any) {
        (Verdict::Value(v), _) if !net.asked.arbitrary => Some(v),
        (_, Any::Same(v)) if v.is_finite() => Some(*v),
        _ => None,
    };
    if let Some(v) = limit {
        series.push(Series { name: "極限".into(), ys: vec![v; ks.len()] });
    }
    if !net.any.is_empty() {
        let name = if net.asked.arbitrary { "今つかんでいる選び方（等分）" } else { "この選び方（等分）" };
        series.push(Series { name: name.into(), ys: ks.iter().map(|&k| finite(net.even.get(k - 1).copied().unwrap_or(f64::NAN))).collect() });
    }
    MiniSeries { title: "|Δ| < δ での値の広がり".into(), xs: deltas.to_vec(), series, log: [true, false], follow: Follow::Frames }
}

/// 図に描く分割: 今の分割を細かくしたもの（多すぎれば、1 つ前の段のまま）
fn levels(net: &Net, ks: &[usize]) -> Vec<Nodes> {
    let base = &net.asked.moved[0].base;
    let mut out: Vec<Nodes> = Vec::new();
    for &k in ks {
        let delta = net.delta(k);
        let fine = refined(base, delta).ok().filter(|n| n.count() <= BARS);
        let fine = fine.or_else(|| out.last().cloned()).or_else(|| make(Way::Even, base, delta, k).ok().filter(|n| n.count() <= BARS));
        out.push(fine.unwrap_or_else(|| base.clone()));
    }
    out
}

fn texts(net: &Net, ks: &[usize], counts: &[usize], drawn: bool, unit: &str) -> Vec<String> {
    let (own, any) = (cumulative(&net.own), cumulative(&net.any));
    let find = |shells: &[Shell], all: &[(f64, f64)], k: usize| shells.iter().position(|s| s.k == k).map(|i| all[i]);
    let range = |(l, h): (f64, f64)| if told(l) == told(h) { told(l) } else { between(l, h).trim_end().to_string() };
    ks.iter()
        .zip(counts)
        .map(|(&k, n)| {
            let mut t = format!("|Δ| < {}: ", net.power(k));
            let mut parts = Vec::new();
            if let Some(b) = find(&net.own, &own, k) {
                parts.push(format!("値は {}", range(b)));
            }
            if let Some(b) = find(&net.any, &any, k) {
                parts.push(format!("{} {}", if net.asked.by_extremes() { "下の和から上の和は" } else { "選び方を替えると" }, range(b)));
            }
            t.push_str(&if parts.is_empty() { "まだ調べていません".to_string() } else { parts.join("、") });
            if drawn {
                t.push_str(&format!("（図は{unit} {n} 個）"));
            }
            t
        })
        .collect()
}

/// コマごとの短冊（符号で色分け）・上の和と下の和の帯・分割の点の刻み
/// `cells` は段ごとの、小区間の下限と上限（無ければ空。帯を出さない）
#[allow(clippy::too_many_arguments)]
pub(super) fn strips(row: &Row, x: &mut Expander, levels: &[Nodes], sums: &[Option<Sum>], cells: &[Vec<[f64; 2]>], band: bool, s: &mut Scene, frames: &mut Frames) {
    let (mut plus, mut minus, mut belt, mut ticks) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let tick = 0.02 * (row.view[3] - row.view[2]);
    for ((n, sum), cells) in levels.iter().zip(sums).zip(cells) {
        let ks: Vec<usize> = (1..=n.count()).collect();
        let (mut bars, mut range) = (Vec::new(), Vec::new());
        if let Some(sum) = sum {
            let edge = |k: usize| [n.at(k - 1), n.at(k)];
            crate::timing::whole(|| {
                crate::expand::isolated(|| {
                    if band {
                        range = ks.iter().zip(cells).map(|(&k, c)| Bar { x: edge(k), y: *c }).collect();
                    }
                    bars = match sum.kind {
                        Kind::Tagged => ks.iter().zip(sum.heights(x, &ks)).map(|(&k, (_, h))| Bar { x: edge(k), y: [0.0, h] }).collect(),
                        side => ks.iter().zip(cells).map(|(&k, c)| Bar { x: edge(k), y: [0.0, c[usize::from(side == Kind::Upper)]] }).collect(),
                    };
                })
            });
        }
        let (down, up): (Vec<Bar>, Vec<Bar>) = bars.into_iter().partition(|b| b.y[1] < 0.0);
        plus.push(layers(row, &up));
        minus.push(layers(row, &down));
        belt.push(layers(row, &range).0);
        ticks.push((0..=n.count()).flat_map(|k| [row.place(&[n.at(k), -tick, 0.0]), row.place(&[n.at(k), tick, 0.0]), BREAK]).collect::<Vec<P3>>());
    }
    let mut add = |layer: Layer, runs: Vec<Vec<P3>>, fill: bool| {
        let n = runs.iter().map(Vec::len).max().unwrap_or(0);
        if n == 0 {
            return;
        }
        // コマごとの点の数をそろえる: 塗りはつぶれた三角形、線は切れ目
        let full: Vec<Vec<P3>> = runs
            .into_iter()
            .map(|mut r| {
                let pad = if fill { r.last().copied().unwrap_or([0.0; 3]) } else { BREAK };
                r.resize(n, pad);
                r
            })
            .collect();
        let layer = Layer { points: full[0].iter().flatten().copied().collect(), ..layer };
        let target = if fill { Target::Fills(s.fills.len()) } else { Target::Lines(s.lines.len()) };
        if full.len() > 1 {
            frames.tracks.push(Track { target, part: Part::All, data: full.iter().flatten().flatten().copied().collect() });
        }
        if fill {
            s.fill(layer);
        } else {
            s.line(layer);
        }
    };
    add(Layer::new(Role::Faint, &[]).named("下の和から上の和まで"), belt, true);
    for (tone, name, list) in [(0, "短冊", plus), (1, "負の短冊", minus)] {
        let (fill, line): (Vec<_>, Vec<_>) = list.into_iter().unzip();
        add(Layer::new(Role::Main, &[]).tone(tone).named(name), fill, true);
        add(Layer::new(Role::Main, &[]).tone(tone), line, false);
    }
    add(Layer::new(Role::Aux, &[]).named("分割の点"), ticks, false);
}
