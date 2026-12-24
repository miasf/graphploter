//! 値の決まる写像を条件で定義する行（文書 36 の RG5）の答えと絵。行の答えは `crate::implicit_maps` が決めたもの（[`crate::implicit_maps::shown`]）で、
//! ここは描くだけ。
//!
//! 数から数への写像の行には、縦線の判定の絵を描く: 条件 φ(x, y) の曲線と、つかめる縦線。交わる点が 1 つなら、その高さが値。
//! 0 個・2 個以上なら色を変え、写像でない所だと見せる。▶ で、縦線が画面の左から右へ動く

use super::{Row, Shaped};
use crate::implicit_maps::{Picture, Shown};
use crate::limit::number_text;
use crate::scene::{Act, Action, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, P3};

/// 縦線の場所を覚える設定の鍵
const AT: &str = "cmapx";
/// ▶ のコマの数
const STEPS: usize = 72;
/// 渡される範囲のうち、画面に映ると見る割合
const SHOWN: f64 = 0.62;
/// 1 本の縦線に描く点の数
const MOST: usize = 6;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::implicit_maps::shown(row.source) else { return Ok(Shaped::No) };
    for n in &s.uses {
        if row.params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
    crate::expand::note_used(&s.name);
    if s.defines {
        crate::expand::mark_def_line(&s.name, Some(s.kind.clone()));
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    for (label, latex) in &s.extra {
        out.actions.push(Action { label: format!("{label} を足す"), what: Act::Append(format!("\\land {latex}")) });
    }
    let Some(p) = s.picture.as_ref().filter(|_| row.draw) else { return Ok(Shaped::Scene(out)) };
    let ranges = [(0.0, std::f64::consts::TAU); 3];
    let curve = |row: &Row| crate::expand::isolated(|| crate::figure_of(&p.text, row, &row.view, &ranges)).ok();
    if p.faint {
        if let Some(f) = curve(row) {
            out.line(Layer { role: Role::Faint, points: f.lines, ..Default::default() });
        }
        return Ok(Shaped::Scene(out));
    }
    test_line(row, &s, p, &mut out);
    // 平面の表示では、曲線は今までの道（画素ごと）で描く
    if row.flat && crate::parser::parse_formula(&p.text, &crate::expand::names()).is_ok() && curve(row).is_some() {
        return Ok(Shaped::Recast(p.text.clone(), out));
    }
    if let Some(f) = curve(row) {
        out.line(Layer { role: Role::Main, points: f.lines, ..Default::default() });
    }
    Ok(Shaped::Scene(out))
}

/// 縦線 1 本の交わり
struct Cut {
    x: f64,
    ys: Vec<f64>,
}

impl Cut {
    fn text(&self, s: &Shown, p: &Picture) -> String {
        let (x, y) = &p.names;
        let round = |v: f64| number_text((v * 1e4).round() / 1e4 + 0.0);
        match self.ys.as_slice() {
            [] => format!("{x} = {}: {y} が無い", round(self.x)),
            [v] if p.many => format!("{x} = {}: {y} が 1 個（{}）", round(self.x), round(*v)),
            [v] => format!("{}({}) = {}", crate::expand::pretty_name(&s.name), round(self.x), round(*v)),
            v if v.len() > MOST => format!("{x} = {}: {y} が {MOST} 個より多い", round(self.x)),
            v => format!("{x} = {}: {y} が {} 個", round(self.x), v.len()),
        }
    }
}

/// つかめる縦線と、交わる点
fn test_line(row: &Row, s: &Shown, p: &Picture, out: &mut Scene) {
    let [left, right, y0, y1, ..] = row.view;
    let Some(cut) = crate::implicit_maps::cutter(&p.text, row.params, [y0, y1]) else { return };
    // 渡される範囲は、画面に映る範囲より広い。縦線は、映る所だけを動かす
    let shown = |a: f64, b: f64, t: f64| 0.5 * (a + b) + 0.5 * (b - a) * SHOWN * t;
    let (x0, x1) = (shown(left, right, -1.0), shown(left, right, 1.0));
    let home = shown(left, right, 0.4);
    let at = row.settings.number(AT, (home * 10.0).round() / 10.0);
    let mut xs: Vec<f64> = (0..=STEPS).map(|k| x0 + (x1 - x0) * k as f64 / STEPS as f64).collect();
    let k = xs.iter().position(|x| *x >= at).unwrap_or(xs.len());
    xs.insert(k, at);
    if row.coarse {
        xs = vec![at];
    }
    let now = if row.coarse { 0 } else { k };
    let cuts: Vec<Cut> = xs.iter().map(|&x| Cut { x, ys: cut(x) }).collect();
    let place = |x: f64, y: f64| -> P3 { row.place(&[x, y, 0.0]) };
    let nowhere = [f64::NAN; 3];
    // 値が 1 つの縦線と、そうでない縦線は、別の層（片方だけに場所を入れる）
    let line = |good: bool| move |c: &Cut| -> Vec<f64> { if (c.ys.len() == 1) == good { [place(c.x, y0), place(c.x, y1)].concat() } else { [nowhere, nowhere].concat() } };
    let one = |c: &Cut| -> Vec<f64> { if let [y] = c.ys[..] { place(c.x, y).to_vec() } else { nowhere.to_vec() } };
    let many = |c: &Cut| -> Vec<f64> { (0..MOST).flat_map(|k| c.ys.get(k).filter(|_| c.ys.len() > 1).map_or(nowhere, |y| place(c.x, *y))).collect() };
    let c = &cuts[now];
    let layer = |role, points| Layer { role, points, ..Default::default() };
    let lines = [out.line(layer(Role::Aux, line(true)(c)).named("縦線（交わる点が 1 つ）")), out.line(layer(Role::Warn, line(false)(c)).named("縦線（交わる点が 1 つでない）"))];
    let points = [out.point(layer(Role::Result, one(c))), out.point(layer(Role::Warn, many(c)))];
    // 札は縦線の右に出る。その幅の間の曲線から、いちばん離れた高さに（上は、狭い画面でボタンの裏になるので使わない）
    let near: Vec<f64> = (0..=6).flat_map(|k| cut(c.x + 0.03 * f64::from(k) * (x1 - x0))).collect();
    let gap = |y: f64| near.iter().map(|v| (v - y).abs()).fold(f64::INFINITY, f64::min);
    let high = [-0.5, -0.6, -0.35, -0.2, 0.2, 0.35].map(|t| shown(y0, y1, t)).into_iter().reduce(|a, b| if gap(b) > gap(a) { b } else { a }).unwrap_or(y0);
    out.labels.push(Label { at: place(c.x, high), text: c.text(s, p), role: if c.ys.len() == 1 { Role::Result } else { Role::Warn } });
    out.handles.push(InputPoint { at: place(at, shown(y0, y1, -0.75)), write: [Write::Setting(AT.into()), Write::None, Write::None], within: None });
    if cuts.len() > 1 {
        let track = |target, f: &dyn Fn(&Cut) -> Vec<f64>| Track { target, part: Part::All, data: cuts.iter().flat_map(f).collect() };
        out.frames = Some(Frames {
            name: "縦線を動かす".into(),
            times: xs.clone(),
            at: now,
            tracks: vec![
                track(Target::Lines(lines[0]), &line(true)),
                track(Target::Lines(lines[1]), &line(false)),
                track(Target::Points(points[0]), &one),
                track(Target::Points(points[1]), &many),
            ],
            texts: cuts.iter().map(|c| c.text(s, p)).collect(),
        });
    }
}
