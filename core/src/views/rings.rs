//! 環・イデアル・剰余の元の図（文書 42 の ST8）。答えは `crate::rings` が決めたもので、ここは描くだけ。
//!
//! | 行 | 図 | ▶ |
//! |---|---|---|
//! | 体 $\mathbb F_p[t]/(f)$・その元 | 0 でない元を生成元 $g$ の累乗の順に並べた円。真ん中が 0 | $g^0,g^1,g^2,\dots$ と 1 周する |
//! | 体でない環・$R/I$・$\operatorname{table}(K)$ | 足し算と掛け算の表。掛けて 0 になるマス（零因子）を別の色に | 1 行ずつ |
//! | $\{I\mid I\trianglelefteq R\}$・$\operatorname{Spec}R$ | 包含の束。素イデアルを別の色に | イデアルを順に選び、それを含むもの（$R/I$ のイデアル）を光らせる |
//! | $\mathbb Q(\sqrt d)$ の元・$\mathbb Z^2/A\mathbb Z^2$・$V_K(f)$ | [`plane`] | 根の図は $p$ を変える |
//! | 部分集合 | 元の全部の並びの中で、入る元を濃く | |

mod plane;

use std::rc::Rc;

use super::{Row, Shaped};
use crate::rings::ring::{maximal_failure, prime_failure, raised, Ideal, Ring};
use crate::rings::Picture;
use crate::raster::{Raster, RasterKind};
use crate::scene::{Arrow, Cells, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};

/// 円に並べる元の数・札を付ける元の数・表の行の数の上限
const ROUND: u64 = 400;
const LETTERED: usize = 40;
const TABLE: u64 = 48;
/// 数を書く表の行の数
const FILLED: u64 = 13;

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::rings::shown(row.source) else { return Ok(Shaped::No) };
    crate::rings::note(&s.uses, row.params);
    if let Some(n) = &s.defines {
        crate::expand::mark_def_line(n, None);
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if row.draw {
        match &s.picture {
            Some(Picture::Whole(r)) => whole(row, r, None, &mut out),
            Some(Picture::Tables(r)) if r.order <= TABLE => tables(row, r, &mut out),
            Some(Picture::Tables(_)) => out.note(format!("表の図は、元が {TABLE} 個までのときに描きます")),
            Some(Picture::Element(r, a)) => whole(row, r, Some(*a), &mut out),
            Some(Picture::Part(r, m)) => part(row, r, m, &mut out),
            Some(Picture::Lattice(r, v)) => lattice(row, r, v, &mut out),
            Some(Picture::Conjugate(d, a, b, names)) => plane::conjugate(row, *d, *a, *b, names, &mut out),
            Some(Picture::Grid(g)) => plane::grid(row, g, &mut out),
            Some(Picture::Roots(r)) => plane::roots(row, r, &mut out),
            None => {}
        }
    }
    Ok(Shaped::Scene(out))
}

fn on(row: &Row, r: f64, turn: f64) -> P3 {
    let a = std::f64::consts::FRAC_PI_2 - turn * std::f64::consts::TAU;
    row.place(&[r * a.cos(), r * a.sin()])
}

/// 円の線
fn circle(row: &Row, r: f64) -> Vec<P3> {
    (0..=128).map(|k| on(row, r, f64::from(k) / 128.0)).collect()
}

fn whole(row: &Row, r: &Rc<Ring>, picked: Option<u64>, out: &mut Scene) {
    if r.order > ROUND || r.order < 2 {
        return;
    }
    if r.non_unit().is_none() {
        cycle(row, r, picked, out);
    } else if let Some(a) = picked {
        part(row, r, &[a], out);
    } else if r.order <= TABLE {
        tables(row, r, out);
    } else {
        out.note(format!("表の図は、元が {TABLE} 個までのときに描きます"));
    }
}

/// 体: 0 でない元を、生成元の累乗の順に円に
fn cycle(row: &Row, r: &Rc<Ring>, picked: Option<u64>, out: &mut Scene) {
    let (Some(g), n) = r.primitive() else { return };
    let mut round = vec![r.one()];
    while (round.len() as u64) < n {
        round.push(r.mul(round[round.len() - 1], g));
    }
    const R: f64 = 6.0;
    let at = |k: usize| on(row, R, k as f64 / n as f64);
    out.line(Layer::new(Role::Faint, &circle(row, R)));
    let pts: Vec<P3> = (0..round.len()).map(at).collect();
    // 元 1 つの行は、その元だけに字を付ける（環の行・ほかの元の行と並べても、字が重ならないように）
    if let Some(a) = picked {
        let k = round.iter().position(|x| *x == a);
        out.point(Layer::new(Role::Faint, &pts).named("0 でない元"));
        out.point(Layer::new(Role::Result, &[k.map_or_else(|| row.place(&[0.0, 0.0]), at)]).named(&r.shown(a)));
        out.labels.push(Label { at: k.map_or_else(|| row.place(&[0.0, 0.9]), |k| on(row, R + 1.3, k as f64 / n as f64)), text: r.shown(a), role: Role::Main });
        out.note(format!("円は、g = {} の累乗の順（右回り）", r.shown(g)));
        return;
    }
    out.point(Layer::new(Role::Main, &pts).tone(0).named("0 でない元"));
    out.point(Layer::new(Role::Faint, &[row.place(&[0.0, 0.0])]));
    if round.len() <= LETTERED {
        for (k, a) in round.iter().enumerate() {
            out.labels.push(Label { at: on(row, R + 1.3, k as f64 / n as f64), text: r.shown(*a), role: Role::Main });
        }
        if n > 1 {
            // 隣への矢印は、円の少し内側に
            for k in 0..round.len() {
                let (a, b) = ((k as f64 + 0.18) / n as f64, (k as f64 + 0.82) / n as f64);
                out.arrows.push(Arrow { role: Role::Aux, tone: 1, from: on(row, R * 0.93, a), to: on(row, R * 0.93, b), tag: String::new() });
            }
        }
    }
    out.labels.push(Label { at: row.place(&[0.0, 0.9]), text: "0".into(), role: Role::Aux });
    out.note(format!("円の矢印は、g = {} を 1 回掛けること。{n} 回で 1 に戻ります", r.shown(g)));
    if n < 2 {
        return;
    }
    let k = out.point(Layer::new(Role::Result, &[at(0)]).named("gᵏ"));
    let steps: Vec<usize> = (0..=round.len()).collect();
    out.frames = Some(Frames {
        name: "k".into(),
        times: steps.iter().map(|k| *k as f64).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Points(k), part: Part::All, data: steps.iter().flat_map(|k| at(k % round.len())).collect() }],
        texts: steps.iter().map(|k| format!("g{} = {}", raised(*k), r.shown(round[k % round.len()]))).collect(),
    });
}

/// 四角の塗り 2 枚の三角形
fn square(row: &Row, x: f64, y: f64, s: f64) -> [P3; 6] {
    let p = |a: f64, b: f64| row.place(&[x + a * s, y + b * s]);
    [p(0.04, 0.04), p(0.96, 0.04), p(0.96, 0.96), p(0.04, 0.04), p(0.96, 0.96), p(0.04, 0.96)]
}

/// 足し算と掛け算の表
fn tables(row: &Row, r: &Rc<Ring>, out: &mut Scene) {
    let n = r.order;
    // 横に 2 つ。狭い画面では縦に
    let (wide, tall) = (row.view[1] - row.view[0], row.view[3] - row.view[2]);
    let beside = wide >= tall;
    // 2 つの表と、間の 1 列で 1 枚のマス目（字はマスの真ん中に、マスに収まる大きさで出る）
    let m = n as usize + 1;
    let s = 17.0 / (2 * m + 1) as f64;
    let side = s * m as f64;
    let corner = |k: usize| if beside { [-8.5 + (m + 1) as f64 * s * k as f64, side / 2.0] } else { [-side / 2.0, 8.5 - (m + 1) as f64 * s * k as f64] };
    let (w, h) = if beside { (2 * m + 1, m) } else { (m, 2 * m + 1) };
    let mut texts = vec![String::new(); w * h];
    // k 番目の表の、上から i 行・左から j 列のマス（マス目は下の行から）
    let mut write = |k: usize, i: u64, j: u64, t: String| {
        let (x, y) = if beside { (k * (m + 1) + j as usize, i as usize) } else { (j as usize, k * (m + 1) + i as usize) };
        texts[(h - 1 - y) * w + x] = t;
    };
    let written = n <= FILLED;
    let unit = (0..n).map(|a| r.is_unit(a)).collect::<Vec<bool>>();
    let mut zero = Vec::new();
    let mut one = Vec::new();
    let mut other = Vec::new();
    for (k, sign) in ["+", "·"].iter().enumerate() {
        let [x0, y0] = corner(k);
        let cell = |i: u64, j: u64| (x0 + j as f64 * s, y0 - (i + 1) as f64 * s);
        write(k, 0, 0, (*sign).into());
        for a in 0..n {
            if written {
                write(k, a + 1, 0, r.shown(a));
                write(k, 0, a + 1, r.shown(a));
            }
            for b in 0..n {
                let v = if k == 0 { r.add(a, b) } else { r.mul(a, b) };
                let (x, y) = cell(a + 1, b + 1);
                let to = if k == 1 && v == 0 && a != 0 && b != 0 { &mut zero } else if k == 1 && v == r.one() && unit[a as usize] { &mut one } else { &mut other };
                to.extend(square(row, x, y, s));
                if written {
                    write(k, a + 1, b + 1, r.shown(v));
                }
            }
        }
        // 見出しと中身の境の線
        let p = |x: f64, y: f64| row.place(&[x, y]);
        out.line(Layer::new(Role::Aux, &[p(x0, y0 - s), p(x0 + side, y0 - s), BREAK, p(x0 + s, y0), p(x0 + s, y0 - side)]));
    }
    let rect = if beside { [-8.5, 8.5, -side / 2.0, side / 2.0] } else { [-side / 2.0, side / 2.0, -8.5, 8.5] };
    out.cells = Some(Cells { raster: Raster::new(RasterKind::Value, rect, w, h, 1), numbers: false, texts, index: None });
    out.fill(Layer::new(Role::Faint, &other));
    if written && (0..n).any(|a| r.shown(a).chars().count() > 7) {
        out.note("字の入らないマスは空けています（拡大すると出ます）");
    }
    if !zero.is_empty() {
        out.fill(Layer::new(Role::Main, &zero).tone(1).named("0 でない元どうしの積が 0"));
        out.note("掛け算の表の色の付いたマスは、0 でない元どうしの積が 0（零因子）");
    }
    if !one.is_empty() {
        out.fill(Layer::new(Role::Main, &one).tone(3).named("積が 1（単元）"));
    }
    // ▶: 1 行ずつ
    let frame = |a: u64| -> Vec<P3> {
        (0..2).flat_map(|k| {
            let [x0, y0] = corner(k);
            let (y1, y2) = (y0 - (a + 1) as f64 * s, y0 - (a + 2) as f64 * s);
            [[x0, y1], [x0 + side, y1], [x0 + side, y2], [x0, y2], [x0, y1]].map(|p| row.place(&p)).into_iter().chain([BREAK]).collect::<Vec<_>>()
        }).collect()
    };
    let k = out.line(Layer::new(Role::Result, &frame(0)).named("見ている行"));
    let line = |a: u64| {
        let list: Vec<String> = (0..n.min(12)).map(|b| r.shown(r.mul(a, b))).collect();
        format!("{} を掛ける: {}{}", r.shown(a), list.join(", "), if n > 12 { ", …" } else { "" })
    };
    out.frames = Some(Frames {
        name: "行".into(),
        times: (0..n).map(|a| a as f64).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Lines(k), part: Part::All, data: (0..n).flat_map(|a| frame(a).into_iter().flatten()).collect() }],
        texts: (0..n).map(line).collect(),
    });
}

/// 部分集合: 元の全部を円（少ないとき）かマス目に並べ、入る元を濃く
fn part(row: &Row, r: &Rc<Ring>, members: &[u64], out: &mut Scene) {
    let n = r.order;
    if n > 4096 {
        out.note("図は、環の元が 4096 個までのときに描きます");
        return;
    }
    let per = (n as f64).sqrt().ceil() as u64;
    let step = if per > 1 { 14.0 / (per - 1) as f64 } else { 1.0 };
    let place = |a: u64, up: f64| {
        if n <= LETTERED as u64 {
            return on(row, 6.0 + up, a as f64 / n as f64);
        }
        row.place(&[-7.0 + (a % per) as f64 * step, 7.0 - (a / per) as f64 * step])
    };
    if n <= LETTERED as u64 {
        out.line(Layer::new(Role::Faint, &circle(row, 6.0)));
        for a in 0..n {
            let inside = members.binary_search(&a).is_ok();
            out.labels.push(Label { at: place(a, 1.3), text: r.shown(a), role: if inside { Role::Main } else { Role::Aux } });
        }
    }
    let (inside, outside): (Vec<u64>, Vec<u64>) = (0..n).partition(|a| members.binary_search(a).is_ok());
    let at = |v: &[u64]| v.iter().map(|a| place(*a, 0.0)).collect::<Vec<P3>>();
    if !outside.is_empty() {
        out.point(Layer::new(Role::Faint, &at(&outside)).named("入らない元"));
    }
    if !inside.is_empty() {
        out.point(Layer::new(Role::Main, &at(&inside)).tone(0).named("入る元"));
    }
}

/// イデアルの束
fn lattice(row: &Row, r: &Rc<Ring>, picked: &[Rc<Vec<u64>>], out: &mut Scene) {
    let all = r.ideals();
    let has = |i: &Ideal| picked.iter().any(|p| **p == i.members);
    // 段: 含む鎖の長さ。(1) がいちばん上
    let below = |a: &Ideal, b: &Ideal| a.members.len() < b.members.len() && a.members.iter().all(|x| b.members.binary_search(x).is_ok());
    let mut level = vec![0usize; all.len()];
    for k in 0..all.len() {
        level[k] = (0..k).filter(|j| below(&all[*j], &all[k])).map(|j| level[j] + 1).max().unwrap_or(0);
    }
    let top = level.iter().copied().max().unwrap_or(0);
    let widest = (0..=top).map(|l| level.iter().filter(|x| **x == l).count()).max().unwrap_or(1);
    let gap = (15.0 / widest.max(2) as f64).min(5.0);
    let rise = if top == 0 { 0.0 } else { (13.0 / top as f64).min(4.5) };
    let at: Vec<P3> = (0..all.len()).map(|k| {
        let same: Vec<usize> = (0..all.len()).filter(|j| level[*j] == level[k]).collect();
        let place = same.iter().position(|j| *j == k).unwrap_or(0) as f64 - (same.len() - 1) as f64 / 2.0;
        row.place(&[place * gap, (level[k] as f64 - top as f64 / 2.0) * rise])
    }).collect();
    let mut lines = Vec::new();
    for a in 0..all.len() {
        for b in 0..all.len() {
            if below(&all[a], &all[b]) && !(0..all.len()).any(|c| below(&all[a], &all[c]) && below(&all[c], &all[b])) {
                lines.extend([at[a], at[b], BREAK]);
            }
        }
    }
    if !lines.is_empty() {
        out.line(Layer::new(Role::Aux, &lines));
    }
    let kinds = |i: &Ideal| (prime_failure(r, &i.members).is_none(), maximal_failure(r, &i.members, &all).is_none());
    let group = |f: &dyn Fn(usize) -> bool| (0..all.len()).filter(|k| f(*k)).map(|k| at[k]).collect::<Vec<P3>>();
    let prime: Vec<bool> = all.iter().map(|i| kinds(i).0).collect();
    let rest = group(&|k| !has(&all[k]));
    if !rest.is_empty() {
        out.point(Layer::new(Role::Faint, &rest).named("選ばれていないイデアル"));
    }
    let plain = group(&|k| has(&all[k]) && !prime[k]);
    if !plain.is_empty() {
        out.point(Layer::new(Role::Main, &plain).tone(0).named("素でないイデアル"));
    }
    let primes = group(&|k| has(&all[k]) && prime[k]);
    if !primes.is_empty() {
        out.point(Layer::new(Role::Main, &primes).tone(1).named("素イデアル"));
        let names: Vec<String> = all.iter().filter(|i| kinds(i).0).map(|i| format!("({})", r.shown(i.gen))).collect();
        let same = all.iter().all(|i| kinds(i).0 == kinds(i).1);
        out.note(format!("素イデアルは {}{}", names.join("・"), if same { "（どれも極大イデアル）" } else { "" }));
    }
    let name = |i: &Ideal| if i.members.len() as u64 == r.order { "(1)".to_string() } else { format!("({})", r.shown(i.gen)) };
    if all.len() <= LETTERED {
        for (k, i) in all.iter().enumerate() {
            let mut p = at[k];
            // 上へ出る線に重ならないように、真横に（左の列は左）
            let left = at[k][0] < row.place(&[0.0, 0.0])[0] - 1e-9;
            let shift = row.place(&[if left { -0.9 - 0.22 * name(i).chars().count() as f64 } else { 0.3 }, -0.35]);
            let zero = row.place(&[0.0, 0.0]);
            (0..3).for_each(|c| p[c] += shift[c] - zero[c]);
            out.labels.push(Label { at: p, text: name(i), role: if has(i) { Role::Main } else { Role::Aux } });
        }
    }
    // ▶: 選んだイデアルと、それを含むもの
    let frame = |k: usize| -> Vec<P3> { (0..all.len()).map(|j| if j == k || below(&all[k], &all[j]) { at[j] } else { at[k] }).collect() };
    // 小さいものから。終わりは (1) だけが光り、素イデアルの色が見える
    let ring = out.point(Layer::new(Role::Result, &frame(0)).named("選んだイデアルを含むもの"));
    let order: Vec<usize> = (0..all.len()).collect();
    out.frames = Some(Frames {
        name: "I".into(),
        times: (1..=all.len()).map(|k| k as f64).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Points(ring), part: Part::All, data: order.iter().flat_map(|k| frame(*k).into_iter().flatten()).collect() }],
        texts: order.iter().map(|k| {
            let over = (0..all.len()).filter(|j| *j == *k || below(&all[*k], &all[*j])).count();
            format!("I = {}（元 {} 個）を含むイデアルは {over} 個 = R/I のイデアルの数", name(&all[*k]), all[*k].members.len())
        }).collect(),
    });
}
