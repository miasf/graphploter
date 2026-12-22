//! 絵の部品と口を全部使う見本（文書 25 の FV0。キー・補完には出さない）。新しい機能は、ここの書き方をまねて始める。
//!
//! - `@viewprobe(p, n, S)`（[`row`]）: 点 p のまわりに、線・点（●・○ も）・三角形・矢印・マス目・札・n コマの ▶・小さなグラフ・つかめる点を全部出す。
//!   引数はどれも省ける。S（図形の名前）を書くと、p だけずらした写しを重ねる（[`super::figure`]）
//! - `y = x + @viewprobe(2)`（[`shape`]・[`call`]）: 式の中では引数の値そのもの。今までの道の絵に、値の高さの線を重ねる（[`Shaped::Over`]）
//! - `X∼@viewprobe(2)`（[`claim`]・[`shape`]）: ほかの行から名前で使える行。X は 2、X_k は 2 + k、X(x) は 2x、X_n(x) は 2x + n。
//!   `X∼@viewprobe(2, 1)` は、書き直した数列 `X_(n)=2 n` として今までの道が読む（[`Claim::instead`]・[`Shaped::Rewrite`]）

use super::{Claim, Known, Row, Shaped, Use};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};
use crate::raster::{Raster, RasterKind};
use crate::scene::{
    Act, Action, Arrow, CellIndex, Cells, Follow, Frames, Label, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, BREAK, P3,
};

/// 行の中の見本の呼び出し `@viewprobe(`・`{viewprobe}(` の、括弧の次の位置（無ければ `None`）
fn inside(line: &str) -> Option<usize> {
    // latexToText の文には、名前と括弧の間に空白が入る（`X∼ {viewprobe} (2)`）
    ["@viewprobe", "{viewprobe}"].iter().find_map(|n| {
        let at = line.find(n)? + n.len();
        let rest = &line[at..];
        rest.trim_start().starts_with('(').then(|| at + rest.len() - rest.trim_start().len() + 1)
    })
}

/// `@viewprobe(p, n, S)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let mut s = Scene::new("部品の見本");
    // 絵の要らない頼み（関係の判定・交点の相手の行など）には、種類の文だけを返す
    if !row.draw {
        return Ok(Shaped::Scene(s));
    }
    let args = row.args();
    let p = match args.first() {
        Some(a) => row.numbers(&a.text, "見本の位置")?,
        None => vec![0.0, 0.0],
    };
    // 数に上限は付けない。動かしている間（coarse）は粗く
    let frames = args.get(1).map_or(Ok(8.0), |a| row.number(&a.text, "コマの数"))?.max(1.0) as usize;
    let count = (row.settings.number("points", 65.0).max(2.0) as usize / if row.coarse { 8 } else { 1 }).max(2);
    let base = [p[0], p.get(1).copied().unwrap_or(0.0), p.get(2).copied().unwrap_or(0.0)];
    // 画面の軸に合わせた点（2D では z = 0）
    let at = |x: f64, y: f64, z: f64| -> P3 { row.place(&[base[0] + x, base[1] + y, base[2] + z]) };
    let xs: Vec<f64> = (0..count).map(|k| 4.0 * k as f64 / (count - 1) as f64).collect();
    let wave = |x: f64, step: f64| (x * std::f64::consts::PI / 2.0 - step * 0.5).sin();

    // 線: 0 番は動く波（値の色つき）、1 番は 1 本ずつ増える線、2 番は 2 色目の線
    let curve: Vec<P3> = xs.iter().map(|&x| at(x, wave(x, 0.0), 0.0)).collect();
    let moving = s.line(Layer::new(Role::Main, &curve).named("波").colored(xs.iter().map(|&x| wave(x, 0.0) as f32).collect(), Palette::Diverging));
    let steps: Vec<P3> = (0..frames).flat_map(|k| [at(0.0, -2.0, 0.0), at(4.0 * (k + 1) as f64 / frames as f64, -3.0, 0.0), BREAK]).collect();
    let growing = s.line(Layer::new(Role::Aux, &steps));
    s.line(Layer::new(Role::Main, &[at(0.0, 1.5, 0.0), at(4.0, 1.5, 0.0)]).tone(2).named("2 色目"));

    // 点: 本体・含む ●・含まない ○・注意
    let dot = s.point(Layer::new(Role::Main, &[at(0.0, wave(0.0, 0.0), 0.0)]));
    s.point(Layer::new(Role::Closed, &[at(0.0, 1.5, 0.0)]));
    s.point(Layer::new(Role::Open, &[at(4.0, 1.5, 0.0)]));
    s.point(Layer::new(Role::Warn, &[at(4.0, -2.0, 0.0)]));

    // 三角形: かたまり 2 つ（たたくと札。番号は設定 piece に入る）
    let mut fill = Layer::new(Role::Result, &[at(-2.0, 0.0, 0.0), at(-1.0, 0.0, 0.0), at(-1.5, 1.0, 0.0), at(-2.0, -1.5, 0.0), at(-1.0, -1.5, 0.0), at(-1.5, -0.5, 0.0)])
        .colored(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], Palette::Class);
    fill.pieces = vec![0, 3];
    fill.tags = vec!["もと".into(), "写し".into()];
    fill.pick = "piece".into();
    s.fill(fill);

    // 名前の行の図形を、p だけずらして重ねる
    if let Some(name) = args.get(2) {
        let f = super::figure(&super::unwritten(&name.text), row)?;
        let moved = |v: &[f64]| -> Vec<P3> { v.chunks_exact(3).map(|q| [q[0] + base[0], q[1] + base[1], q[2] + base[2]]).collect() };
        s.line(Layer::new(Role::Aux, &moved(&f.lines)).named("写した図形"));
        s.fill(Layer::new(Role::Aux, &moved(&f.fills)));
        s.point(Layer { points: f.points.iter().flat_map(|q| moved(q)).flatten().collect(), ..Layer::new(Role::Aux, &[]) });
        s.note(format!("{}（{}）を写しました", name.text, f.kind));
    }

    // 矢印
    let tip = |k: usize| {
        let a = k as f64 * 0.4;
        at(-1.5 + a.cos(), 2.5 + a.sin(), 0.0)
    };
    s.arrows = vec![Arrow { role: Role::Main, tone: 1, from: at(-1.5, 2.5, 0.0), to: tip(0), tag: "T".into() }];

    // マス目: 4 × 3 の番号と、上がり・右の番号の増え
    let rect = [base[0] + 5.0, base[0] + 9.0, base[1], base[1] + 3.0];
    let cell = |k: usize, step: usize| ((k + step) % 3) as f64;
    let mut raster = Raster::new(RasterKind::Class, rect, 4, 3, 1);
    raster.data = (0..12).map(|k| cell(k, 0) as f32).collect();
    raster.labels = vec!["余り 0".into(), "余り 1".into(), "余り 2".into()];
    s.cells = Some(Cells { raster, numbers: true, texts: Vec::new(), index: Some(CellIndex { first: [1, 1], right: [1, 0], up: [0, 1] }) });

    s.labels = vec![Label { at: at(4.0, 1.5, 0.0), text: "見本".into(), role: Role::Main }];

    // コマ: 波は縦だけ（Axis(1)。2D・回転なしのとき）、線は見せる範囲、矢印・点は座標の全部、マス目は値
    let all: Vec<usize> = (0..frames).collect();
    let track = |target, part, data: Vec<f64>| Track { target, part, data };
    s.frames = Some(Frames {
        name: "段".into(),
        times: all.iter().map(|&k| k as f64).collect(),
        at: 0,
        tracks: vec![
            track(Target::Lines(moving), Part::All, all.iter().flat_map(|&k| xs.iter().flat_map(move |&x| at(x, wave(x, k as f64), 0.0))).collect()),
            track(Target::Lines(moving), Part::Values, all.iter().flat_map(|&k| xs.iter().map(move |&x| wave(x, k as f64))).collect()),
            track(Target::Lines(growing), Part::Shown, all.iter().flat_map(|&k| [0.0, 3.0 * (k + 1) as f64]).collect()),
            track(Target::Points(dot), Part::All, all.iter().flat_map(|&k| at(0.0, wave(0.0, k as f64), 0.0)).collect()),
            track(Target::Arrows, Part::All, all.iter().flat_map(|&k| [at(-1.5, 2.5, 0.0), tip(k)].into_iter().flatten()).collect()),
            track(Target::Cells, Part::Values, all.iter().flat_map(|&k| (0..12).map(move |c| cell(c, k))).collect()),
        ],
        texts: all.iter().map(|k| format!("{k} 段目")).collect(),
    });
    s.graphs = vec![MiniSeries {
        title: "端の高さ".into(),
        xs: all.iter().map(|&k| k as f64).collect(),
        series: vec![Series { name: "左".into(), ys: all.iter().map(|&k| wave(0.0, k as f64)).collect() }, Series { name: "右".into(), ys: all.iter().map(|&k| wave(4.0, k as f64)).collect() }],
        log: [false, false],
        follow: Follow::Frames,
    }];

    // つかめる点: 1 つ目の引数の数に書き戻す
    s.handles.extend(args.first().and_then(|a| row.handle(a, at(0.0, 0.0, 0.0))));
    s.actions = vec![Action { label: "点の数を 2 倍にする".into(), what: Act::Set("points".into(), (2 * count).to_string()) }];
    s.keep = vec![("left".into(), row.view[0].to_string())];
    s.note(format!("線の点は {count} 個"));
    Ok(Shaped::Scene(s))
}

/// 行のどこかに見本の名前がある行（全部の行で呼ばれるので、名前が無ければすぐ返す）
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let Some(at) = inside(row.source) else { return Ok(Shaped::No) };
    // ほかの行から名前で使える行
    if let Some((name, args)) = declared(row.source) {
        if args.len() == 2 {
            return Ok(Shaped::Rewrite(rewritten(name, &args[0])));
        }
        let v = row.number(&args[0], "見本の値")?;
        let mut s = Scene::new("名前の見本");
        s.note(format!("{name} = {v}"));
        return Ok(Shaped::Scene(s));
    }
    // 式の中で使った行: 今までの道の絵に、値の高さの線を重ねる
    let inner = row.source[at..].split(')').next().unwrap_or("");
    let v = row.number(inner, "見本の値")?;
    let mut s = Scene::default();
    s.line(Layer::new(Role::Aux, &[row.place(&[row.view[0], v]), row.place(&[row.view[1], v])]));
    Ok(Shaped::Over(s))
}

/// 式の中の `@viewprobe(a)`: a の値
pub(crate) fn call(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [a] = args else { return Err("式の中の見本は、引数 1 つにしてください".into()) };
    x.val(a)
}

/// `名前∼@viewprobe(a)` の名前と引数
fn declared(line: &str) -> Option<(&str, Vec<String>)> {
    let (name, right) = line.split_once('∼')?;
    let right = right.trim();
    let args = super::split_args(right[inside(right)?..].strip_suffix(')')?)?;
    (!args.is_empty()).then(|| (name.trim(), args.into_iter().map(|a| a.text).collect()))
}

/// 書き直した文: 数列 X_n = a n
fn rewritten(name: &str, a: &str) -> String {
    format!("{}_(n)=({a})*n", super::written(name))
}

/// 名前の見本の行を引き受ける
pub fn claim(line: &str, _: &Known) -> Option<Claim> {
    let (name, args) = declared(line)?;
    let name = super::unwritten(name);
    let mut c = Claim::new("見本", line, &[&name]);
    if args.len() == 2 {
        c.instead = Some(rewritten(&name, &args[0]));
        return Some(c);
    }
    c.value = Some(value);
    (c.callable, c.indexed) = (true, true);
    c.data = Some(std::rc::Rc::new(crate::parser::parse(&args[0]).ok()?));
    Some(c)
}

/// 引き受けた名前の値: a, a + k, a u, a u + n
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let Some(a) = claim.data.as_ref().and_then(|d| d.downcast_ref::<Expr>()) else { return Ok(None) };
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let mut e = a.clone();
    if let Some(u) = of.args.first() {
        e = bin(BinOp::Mul, e, u.clone());
    }
    if let Some(k) = of.index {
        e = bin(BinOp::Add, e, k.clone());
    }
    x.val(&e).map(Some)
}
