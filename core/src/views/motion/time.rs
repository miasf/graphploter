//! 複素の時間でたどる: 微分方程式 $w'=f(t,w),\ w(t_0)=w_0$ の解を、複素数の $t$ の経路に沿って続けた図。
//!
//! $t$ の経路（細い線）と、その上の $w$ の値の動き（太い線。同じ経路は同じ色）を、1 つの複素平面に重ねる。▶ で、経路の上の点と $w$ の点が一緒に進む。
//!
//! - 経路は、初期条件の点から始まる経路の行 $C\colon t=\gamma(s)$ の全部。1 つも無ければ、つまんで動かせる点までの、上下 2 つの半円
//!   （初めの行き先は、いちばん近い特異点をはさんだ向こう側）
//! - 特異点は、係数の比から見つけて、近づいて測り直したもの（`fieldnum::complex_time`）。見つけたものだけを書き、「無い」とは言わない
//! - 値の計算と経路の読み方は [`crate::complex_rows::time`]（値の行 $w(i)$ と同じもの）

use super::super::Row;
use crate::complex_rows::time::{c64, cx, equation, looks, over_plane, path_of, shown, Equation, Route};
use crate::complex_rows::{words, Page};
use crate::scene::{Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};
use fieldnum::complex_time::{exp, winding, Cx, Kind, Singularity, Trip};
use num_complex::Complex64 as C;

/// 経路を分ける数（▶ のコマは、この 2 つおき）
const STEPS: usize = 240;
const EVERY: usize = 2;

/// 行が、微分方程式か
pub(super) fn reads(row: &Row) -> bool {
    looks(row.source)
}

/// $t\in\mathbb C$ と断ってある行（初めからこの図）
pub(super) fn declared(source: &str) -> bool {
    source.contains("∈ℂ") && looks(source) && crate::views::set_of_sets::split(source, |c| c == ',').into_iter().any(over_plane)
}

/// $t\in\mathbb C$ の断りを外した行
pub(super) fn plain(source: &str) -> String {
    crate::views::set_of_sets::split(source, |c| c == ',').into_iter().filter(|p| !over_plane(p)).collect::<Vec<_>>().join(",")
}

/// 図の中の経路 1 つ
struct Way {
    label: String,
    trip: Trip,
    /// 経路の番号 k/STEPS の点の、時間と値（止まった所の先は無い）
    track: Vec<(C, C)>,
}

fn arcs(from: C, to: C, up: bool) -> impl Fn(f64) -> Cx {
    let mid = 0.5 * (from + to);
    let (m, r) = (cx(mid), cx(from - mid));
    // 上を通る半円は、左から右へ行くとき時計回り
    let turn = if up { -std::f64::consts::PI } else { std::f64::consts::PI };
    move |u| if u >= 1.0 { cx(to) } else { m + r * exp(Cx::new(0.0, turn * u)) }
}

/// 式の一覧の、初期条件の点から始まる経路
fn routes(page: &Page, eq: &Equation) -> Vec<Route> {
    let mut out: Vec<Route> = Vec::new();
    for l in &page.lines {
        let Some((head, _)) = l.split_once('=') else { continue };
        let Some((name, args)) = crate::parser::definition_head(&format!("{head}=0")) else { continue };
        if args.len() != 1 || name == eq.name || out.iter().any(|r| r.name.as_deref() == Some(&name)) {
            continue;
        }
        let Some(way) = path_of(&name, page) else { continue };
        let Ok(route) = Route::new(Some(name), way, page) else { continue };
        if (route.at(0.0) - eq.t0).norm() <= 1e-9 * (1.0 + eq.t0.norm()) {
            // 経路の行を直したら、この図も計算し直す
            crate::expand::note_used(route.name.as_deref().unwrap_or_default());
            out.push(route);
        }
    }
    out
}

fn way(label: String, trip: Trip) -> Way {
    let mut track = Vec::with_capacity(STEPS + 1);
    let mut k = 0;
    for s in &trip.samples {
        if s.s == k as f64 / STEPS as f64 {
            track.push((c64(s.t), c64(s.w[0])));
            k += 1;
        }
    }
    Way { label, trip, track }
}

fn kind_words(s: &Singularity) -> String {
    match s.kind {
        Kind::Pole(m) => format!("{m} 位の極。1 周すると値は戻る"),
        Kind::Branch { turns, factor } => {
            let by = match factor.map(c64) {
                Some(f) if (f + 1.0).norm() < 1e-6 => "1 周で符号が変わる".to_string(),
                Some(f) => format!("1 周で {} 倍", shown(f)),
                None => "1 周で値が変わる".into(),
            };
            match turns {
                Some(n) => format!("{by}、{n} 周で戻る"),
                None => format!("{by}、12 周までに戻らない"),
            }
        }
        Kind::Other => "1 周すると値は戻る".into(),
    }
}

pub(super) fn draw(row: &Row) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let page = Page { lines: defs.views.lines().iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect(), params: row.params };
    let eq = equation(row.source, &page)?.ok_or("1 つの未知関数の微分方程式の行で使えます（dw/dt = w², w(0) = 1）")?;
    let (who, t) = (eq.who(), eq.time());
    let mut s = Scene::new(format!("複素の時間 {t} でたどった解 {who}（細い線が {t} の経路、同じ色の太い線が {who}）"));
    let place = |z: C| -> P3 { row.place(&[z.re, z.im, 0.0]) };
    // 経路
    let own = routes(&page, &eq);
    let mut ways: Vec<Way> = Vec::new();
    if own.is_empty() {
        let kept = row.settings.text("timex").is_some();
        let to = if kept {
            C::new(row.settings.number("timex", 2.0), row.settings.number("timey", 0.0))
        } else {
            // いちばん近い特異点の、ちょうど向こう側
            let near = eq.flow.singular(&eq.begin()).map(|p| c64(p.at)).filter(|p| (p - eq.t0).norm() < 1e3);
            near.map_or(eq.t0 + 2.0, |p| eq.t0 + 2.0 * (p - eq.t0))
        };
        if !kept {
            s.keep.push(("timex".into(), format!("{}", to.re)));
            s.keep.push(("timey".into(), format!("{}", to.im)));
        }
        if (to - eq.t0).norm() > 1e-12 {
            for (name, up) in [("上の経路", true), ("下の経路", false)] {
                let path = arcs(eq.t0, to, up);
                ways.push(way(name.into(), eq.flow.along(&eq.begin(), &path, STEPS)));
            }
        }
        s.handles.push(InputPoint { at: place(to), write: [Write::Setting("timex".into()), Write::Setting("timey".into()), Write::None], within: None });
    } else {
        for r in &own {
            ways.push(way(crate::expand::screen_name(r.name.as_deref().unwrap_or_default()), eq.follow(r, STEPS)?));
        }
    }
    // 特異点
    let mut spots: Vec<Singularity> = Vec::new();
    for w in &ways {
        for p in eq.flow.found(&w.trip) {
            if !spots.iter().any(|q| (c64(q.at) - c64(p.at)).norm() <= 1e-6 * (1.0 + c64(p.at).norm())) {
                spots.push(p);
            }
        }
    }
    spots.sort_by(|a, b| a.at.re.total_cmp(&b.at.re).then(a.at.im.total_cmp(&b.at.im)));
    // 値が画面より遠くへ行く所は、描かない（枠は動かさない）
    let far = 4.0 * row.view.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    let show = |z: C| if z.norm() <= far { place(z) } else { BREAK };
    let frames = STEPS / EVERY + 1;
    let mut tracks = Vec::new();
    for (k, w) in ways.iter().enumerate() {
        let tone = k as u8 + 1;
        let times: Vec<P3> = w.track.iter().map(|p| place(p.0)).collect();
        // 刻みを縮めた所の点も、線に入れる
        let values: Vec<(f64, P3)> = w.trip.samples.iter().map(|x| (x.s, show(c64(x.w[0])))).collect();
        s.line(Layer::new(Role::Aux, &times).tone(tone).named(&format!("{}（{t}）", w.label)));
        let line = s.line(Layer::new(Role::Main, &values.iter().map(|p| p.1).collect::<Vec<_>>()).tone(tone).named(&format!("{who}（{}）", w.label)));
        let Some(end) = w.track.last() else { continue };
        let done = w.trip.stop.is_none();
        let time_dot = s.point(Layer::new(Role::Aux, &[place(end.0)]).tone(tone));
        let kept_in = |z: C| if z.norm() <= far { place(z) } else { place(z * (far / z.norm())) };
        let value_dot = s.point(Layer::new(Role::Result, &[kept_in(end.1)]).tone(tone).named(&format!("{who} の{}", if done { "終わりの値" } else { "止まる前の値" })));
        let at = |j: usize| w.track[(j * EVERY).min(w.track.len() - 1)];
        tracks.push(Track { target: Target::Points(time_dot), part: Part::All, data: (0..frames).flat_map(|j| place(at(j).0)).collect() });
        tracks.push(Track { target: Target::Points(value_dot), part: Part::All, data: (0..frames).flat_map(|j| kept_in(at(j).1)).collect() });
        let upto = |j: usize| values.iter().take_while(|p| p.0 <= (j * EVERY) as f64 / STEPS as f64).count() as f64;
        tracks.push(Track { target: Target::Lines(line), part: Part::Shown, data: (0..frames).flat_map(|j| [0.0, upto(j)]).collect() });
        s.labels.push(Label { at: kept_in(end.1), text: if done { format!("{who} = {}", shown(end.1)) } else { "ここで止まる".into() }, role: Role::Result });
    }
    s.point(Layer::new(Role::Closed, &[place(eq.t0)]).named(&format!("始めの {t} = {}", shown(eq.t0))));
    s.point(Layer::new(Role::Closed, &[place(eq.w0[0])]).named(&format!("始めの {who} = {}", shown(eq.w0[0]))));
    if !spots.is_empty() {
        s.point(Layer::new(Role::Warn, &spots.iter().map(|p| place(c64(p.at))).collect::<Vec<_>>()).named(&format!("特異点（{t}）")));
        for p in &spots {
            s.labels.push(Label { at: place(c64(p.at)), text: format!("{t} = {}", shown(c64(p.at))), role: Role::Warn });
        }
    }
    s.labels = super::spaced(std::mem::take(&mut s.labels), row);
    let texts = (0..frames)
        .map(|j| ways.iter().map(|w| w.track.get(j * EVERY).map_or(format!("{}: 値なし", w.label), |p| format!("{}: {t} = {}、{who} = {}", w.label, shown(p.0), shown(p.1)))).collect::<Vec<_>>().join("　"))
        .collect();
    if !ways.is_empty() {
        s.frames = Some(Frames { name: "経路の進み".into(), times: (0..frames).map(|j| (j * EVERY) as f64 / STEPS as f64).collect(), at: frames - 1, tracks, texts });
    }
    notes(&mut s, &eq, &ways, &own, &spots, &page);
    Ok(s)
}

/// 説明（いつも 3 行。動かしても数は変えない）
fn notes(s: &mut Scene, eq: &Equation, ways: &[Way], own: &[Route], spots: &[Singularity], page: &Page) {
    let (who, t) = (eq.who(), eq.time());
    let ends: Vec<String> = ways
        .iter()
        .map(|w| match (&w.trip.stop, w.track.last()) {
            (Some(stop), _) => format!("{}: {}", w.label, eq.halted(&w.trip, stop)),
            (None, Some(p)) => format!("{}: {t} = {} で {who} = {}", w.label, shown(p.0), shown(p.1)),
            _ => String::new(),
        })
        .collect();
    let done: Vec<&Way> = ways.iter().filter(|w| w.trip.stop.is_none()).collect();
    let near = |a: C, b: C| (a - b).norm() <= 1e-7 * (1.0 + a.norm() + b.norm());
    let last = |w: &Way| w.track.last().copied().unwrap_or_default();
    let compared = match done.as_slice() {
        [a, rest @ ..] if !rest.is_empty() && done.len() == ways.len() && rest.iter().all(|b| near(last(a).0, last(b).0)) => {
            if rest.iter().all(|b| near(last(a).1, last(b).1)) { "。終わりの値は同じ" } else { "。同じ点に着いても、経路によって終わりの値が違う" }
        }
        [a] if ways.len() == 1 && near(last(a).0, eq.t0) => if near(last(a).1, eq.w0[0]) { "。もとの点に戻り、値も戻る" } else { "。もとの点に戻っても、値は戻らない" },
        _ => "",
    };
    s.note(format!("{}{compared}", ends.join("、")));
    s.note(if spots.is_empty() {
        "経路の近くに、特異点は見つかっていません".to_string()
    } else {
        // 2 つの経路を合わせた輪か、閉じた経路が回る数
        let line = |w: &Way| -> Vec<Cx> { w.trip.samples.iter().map(|x| x.t).collect() };
        let ring: Option<Vec<Cx>> = match done.as_slice() {
            [a, b] if near(last(a).0, last(b).0) => Some(line(a).into_iter().chain(line(b).into_iter().rev().skip(1)).collect()),
            [a] if ways.len() == 1 && near(last(a).0, eq.t0) => Some(line(a)),
            _ => None,
        };
        let turns = |p: &Singularity| match ring.as_ref().and_then(|r| winding(r, p.at)) {
            Some(0) => "。経路は囲まない",
            Some(_) => "。経路が囲む",
            None => "",
        };
        format!("見つけた特異点: {}", spots.iter().map(|p| format!("{t} = {}（{}{}）", shown(c64(p.at)), kind_words(p), turns(p))).collect::<Vec<_>>().join("、"))
    });
    // 解の式と比べる
    let formula = eq.formula(page, Some);
    s.note(match formula {
        None => "解の式は求まっていないので、値は級数を継ぎ足した近似だけです".to_string(),
        Some(phi) => {
            let written = words(&crate::exact::diff::subst(&phi, "x", &crate::complex_rows::sym(&eq.var)));
            let agree = own.iter().filter(|r| eq.value(r, 0, page).is_ok_and(|v| v.exact.is_some())).count();
            if own.is_empty() {
                format!("解の式は {who} = {written}")
            } else if agree == done.len() && agree > 0 {
                format!("解の式 {who} = {written} を、同じ経路に沿って続けた値と一致")
            } else {
                format!("解の式は {who} = {written}（経路に沿って続けた値とは比べられていません）")
            }
        }
    });
}
