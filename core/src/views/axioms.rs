//! 性質だけで決めた写像の行（文書 35 の DT3）の答えと絵。行の答えは `crate::axioms` が決めたもの（[`crate::axioms::shown`]）で、ここは描くだけ。
//!
//! 性質の最後の行に、平面の写像なら絵を描く:
//! - 入れ替えると符号の変わる双線型 $k(u_1v_2-u_2v_1)$: つかめる $u,v$ の平行四辺形（向きで色が変わる）。▶ で、$u=u_1e_1+u_2e_2$・$v=v_1e_1+v_2e_2$ と
//!   分けた 4 つのうち、同じ向きの 2 つがつぶれ、残りの 2 つがまとまるところを見せる
//! - 平面から平面への線型写像: 単位の正方形と、その行き先

use super::{Row, Shaped};
use crate::axioms::{Picture, Shown};
use crate::limit::number_text;
use crate::scene::{Act, Action, Arrow, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::axioms::shown(row.source) else { return Ok(Shaped::No) };
    for n in &s.uses {
        if row.params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
    // 決まっていない定数のスライダーができたら、計算し直す
    crate::expand::note_params(&s.constants);
    crate::expand::note_used(&s.name);
    if s.defines {
        crate::expand::mark_def_line(&s.name, None);
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    buttons(&s, &mut out);
    if row.draw {
        match &s.picture {
            Some(Picture::Area { k, letter }) => area(row, &s.name, *k, letter, &mut out),
            Some(Picture::Plane(m)) => plane(row, &s.name, m, &mut out),
            None => {}
        }
    }
    Ok(Shaped::Scene(out))
}

/// 決まっていない定数のボタン。初めは「スライダーを足す」、足した後は「値を決める行を足す」が同じ場所に 1 つだけ出る（押しても、式の下の高さが変わらない）
fn buttons(s: &Shown, out: &mut Scene) {
    if !s.defines {
        return;
    }
    let latex: Vec<String> = s.constants.iter().map(|n| super::recursion::latex(n)).collect();
    if !latex.is_empty() {
        let names = s.constants.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
        out.actions.push(Action { label: format!("{names} のスライダーを足す"), what: Act::AddRows(latex.iter().map(|n| format!("{n}=1")).collect()) });
    } else if let Some(n) = &s.normal {
        let plain = n.replace("\\left", "").replace("\\right", "").replace("e_{", "e").replace('}', "");
        out.actions.push(Action { label: format!("{plain} の行を足す"), what: Act::AddRows(vec![n.clone()]) });
    }
}

type P = [f64; 2];

/// つかめる点の今の場所
fn grip(row: &Row, keys: [&str; 2], first: P) -> P {
    [0, 1].map(|k| row.settings.number(keys[k], first[k]))
}

fn hold(row: &Row, keys: [&str; 2], at: P) -> InputPoint {
    InputPoint { at: row.place(&[at[0], at[1], 0.0]), write: [Write::Setting(keys[0].into()), Write::Setting(keys[1].into()), Write::None], within: None }
}

fn cross(u: P, v: P) -> f64 {
    u[0] * v[1] - u[1] * v[0]
}

fn plus(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn mix(a: P, b: P, t: f64) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// 角 `at` から u・v に張る平行四辺形
#[derive(Clone, Copy)]
struct Tile {
    at: P,
    u: P,
    v: P,
}

impl Tile {
    fn corners(&self) -> [P; 4] {
        [self.at, plus(self.at, self.u), plus(plus(self.at, self.u), self.v), plus(self.at, self.v)]
    }

    fn towards(&self, o: &Tile, t: f64) -> Tile {
        Tile { at: mix(self.at, o.at, t), u: mix(self.u, o.u, t), v: mix(self.v, o.v, t) }
    }
}

/// 導く順の段: 4 枚の平行四辺形の置き方と、その段の文
fn stages(u: P, v: P, name: &str) -> Vec<([Tile; 4], String)> {
    let (u1, u2, v1, v2) = ([u[0], 0.0], [0.0, u[1]], [v[0], 0.0], [0.0, v[1]]);
    let none = [0.0, 0.0];
    let call = |a: &str, b: &str| format!("{name}({a}, {b})");
    // 並び: (u₁e₁, v₁e₁)・(u₁e₁, v₂e₂)・(u₂e₂, v₁e₁)・(u₂e₂, v₂e₂)
    let whole = [Tile { at: none, u: none, v: none }, Tile { at: none, u, v }, Tile { at: plus(u, none), u: none, v }, Tile { at: none, u: none, v: none }];
    let first = [Tile { at: none, u: none, v: none }, Tile { at: none, u: u1, v }, Tile { at: u1, u: u2, v }, Tile { at: none, u: none, v: none }];
    let four = [
        Tile { at: none, u: u1, v: v1 },
        Tile { at: v1, u: u1, v: v2 },
        Tile { at: u1, u: u2, v: v1 },
        Tile { at: plus(u1, v1), u: u2, v: v2 },
    ];
    let two = [Tile { at: none, u: none, v: none }, Tile { at: v1, u: u1, v: v2 }, Tile { at: u1, u: u2, v: v1 }, Tile { at: plus(u1, v1), u: none, v: none }];
    let home = [Tile { at: none, u: none, v: none }, Tile { at: none, u: u1, v: v2 }, Tile { at: none, u: u2, v: v1 }, Tile { at: none, u: none, v: none }];
    vec![
        (whole, call("u", "v")),
        (first, format!("u を分ける: {} + {}", call("u₁e₁", "v"), call("u₂e₂", "v"))),
        (four, "v も分けて、4 つの和にする".into()),
        (two, format!("同じ向きの 2 つは 0: {} = {} = 0", call("e₁", "e₁"), call("e₂", "e₂"))),
        (home, format!("残りは 2 つ: u₁v₂ {} と u₂v₁ {}", call("e₁", "e₂"), call("e₂", "e₁"))),
        (home, format!("まとめると (u₁v₂ − u₂v₁) {}", call("e₁", "e₂"))),
    ]
}

/// 面積の絵
fn area(row: &Row, name: &str, k: Option<f64>, letter: &str, out: &mut Scene) {
    let name = crate::expand::screen_name(name);
    let (ku, kv) = (["axux", "axuy"], ["axvx", "axvy"]);
    let (u, v) = (grip(row, ku, [3.0, 1.0]), grip(row, kv, [1.0, 2.0]));
    let at = |p: P| -> P3 { row.place(&[p[0], p[1], 0.0]) };
    let steps = stages(u, v, &name);
    // 向きで色を分ける: 正の側と負の側の層を作り、その向きでない平行四辺形は、つぶしておく
    let faces = |tiles: &[Tile; 4], sign: f64| -> Vec<f64> {
        tiles
            .iter()
            .flat_map(|t| {
                let c = t.corners();
                let c = if cross(t.u, t.v) * sign > 0.0 { c } else { [t.at; 4] };
                [c[0], c[1], c[2], c[0], c[2], c[3]].into_iter().flat_map(|p| at(p))
            })
            .collect()
    };
    let edges = |tiles: &[Tile; 4]| -> Vec<f64> {
        tiles.iter().flat_map(|t| { let c = t.corners(); [at(c[0]), at(c[1]), at(c[2]), at(c[3]), at(c[0]), BREAK] }).flatten().collect()
    };
    let (mut plus_side, mut minus_side, mut rims, mut texts, mut times) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    const MOVE: usize = 12;
    const REST: usize = 10;
    for (j, (tiles, text)) in steps.iter().enumerate() {
        let mut push = |t: &[Tile; 4]| {
            plus_side.extend(faces(t, 1.0));
            minus_side.extend(faces(t, -1.0));
            rims.extend(edges(t));
            texts.push(text.clone());
            times.push(times.len() as f64);
        };
        if j > 0 {
            let before = &steps[j - 1].0;
            for m in 1..=MOVE {
                let t = m as f64 / MOVE as f64;
                let t = t * t * (3.0 - 2.0 * t);
                push(&[0, 1, 2, 3].map(|i| before[i].towards(&tiles[i], t)));
            }
        }
        (0..REST).for_each(|_| push(tiles));
    }
    let size = plus_side.len() / times.len();
    let layer = |data: &[f64], n: usize, role| Layer { role, points: data[..n].to_vec(), ..Default::default() };
    let green = out.fill(layer(&plus_side, size, Role::Main).named("正の向き（u から v へ左回り）"));
    let red = out.fill(layer(&minus_side, size, Role::Warn).named("負の向き"));
    let rim = out.line(layer(&rims, rims.len() / times.len(), Role::Aux));
    // v を u の向きにずらしても、面積は同じ
    let long = 40.0 / u[0].hypot(u[1]).max(1e-9);
    let (far, near) = (plus(v, [u[0] * long, u[1] * long]), plus(v, [-u[0] * long, -u[1] * long]));
    out.line(Layer { role: Role::Faint, points: [at(near), at(far)].concat(), ..Default::default() }.named("v をこの線の上でずらしても、値は同じ"));
    let o = at([0.0, 0.0]);
    for (p, tag) in [(u, "u"), (v, "v")] {
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: o, to: at(p), tag: tag.into() });
    }
    out.handles.push(hold(row, ku, u));
    out.handles.push(hold(row, kv, v));
    let s = cross(u, v);
    let round = |x: f64| number_text((x * 1e4).round() / 1e4);
    let value = match k {
        Some(k) => round(k * s),
        None if (s * 1e4).round() == 0.0 => "0".into(),
        None => format!("{} {letter}", round(s)),
    };
    let half = plus(u, v);
    out.labels.push(Label { at: at([0.5 * half[0], 0.5 * half[1]]), text: format!("{name}(u, v) = {value}"), role: Role::Result });
    let track = |target, data| Track { target, part: Part::All, data };
    out.frames = Some(Frames { name: "導く順".into(), times, at: 0, tracks: vec![track(Target::Fills(green), plus_side), track(Target::Fills(red), minus_side), track(Target::Lines(rim), rims)], texts });
}

/// 線型写像の絵: 格子と単位の正方形の行き先。▶ で、元の形から動く
fn plane(row: &Row, name: &str, m: &[f64; 4], out: &mut Scene) {
    let name = crate::expand::screen_name(name);
    let at = |p: P| -> P3 { row.place(&[p[0], p[1], 0.0]) };
    let image = |p: P, t: f64| mix(p, [m[0] * p[0] + m[1] * p[1], m[2] * p[0] + m[3] * p[1]], t);
    const N: i32 = 6;
    let grid = |t: f64| -> Vec<f64> {
        (-N..=N)
            .flat_map(|k| {
                let (k, n) = (f64::from(k), f64::from(N));
                [at(image([k, -n], t)), at(image([k, n], t)), BREAK, at(image([-n, k], t)), at(image([n, k], t)), BREAK]
            })
            .flatten()
            .collect()
    };
    let square = |t: f64| -> Vec<f64> { [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0], [1.0, 1.0], [0.0, 1.0]].into_iter().flat_map(|p| at(image(p, t))).collect() };
    let ends = |t: f64| -> Vec<f64> { [[1.0, 0.0], [0.0, 1.0]].into_iter().flat_map(|p| [at([0.0, 0.0]), at(image(p, t))]).flatten().collect() };
    const FRAMES: usize = 40;
    let ts: Vec<f64> = (0..=FRAMES).map(|k| k as f64 / FRAMES as f64).collect();
    let lines = out.line(Layer { role: Role::Aux, points: grid(1.0), ..Default::default() }.named("方眼の行き先"));
    let fill = out.fill(Layer { role: Role::Main, points: square(1.0), ..Default::default() }.named("単位の正方形の行き先"));
    let e = ends(1.0);
    for (k, tag) in ["e₁", "e₂"].iter().enumerate() {
        let p = |j: usize| [e[6 * k + 3 * j], e[6 * k + 3 * j + 1], e[6 * k + 3 * j + 2]];
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: p(0), to: p(1), tag: format!("{name}({tag})") });
    }
    let track = |target, f: &dyn Fn(f64) -> Vec<f64>| Track { target, part: Part::All, data: ts.iter().flat_map(|t| f(*t)).collect() };
    out.frames = Some(Frames {
        name: "動かす".into(),
        times: ts.clone(),
        at: FRAMES,
        tracks: vec![track(Target::Lines(lines), &grid), track(Target::Fills(fill), &square), track(Target::Arrows, &ends)],
        texts: ts.iter().map(|t| if *t == 0.0 { "もとの方眼".into() } else if *t == 1.0 { format!("{name} で動かした後") } else { "動かしている途中".into() }).collect(),
    });
}
