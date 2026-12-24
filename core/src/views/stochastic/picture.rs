//! 積分 1 つの行の絵（文書 41 の CG5）: 横が時刻の図に、中身 $f(W_t,t)$ の道と、間ごとの柱を 2 種類。左の端の高さ（伊藤）と、両端の平均の高さ
//! （ストラトノビッチ）。それぞれ「高さ × その間の道の増え」を足したものが和で、▶ で間を半分ずつにすると、和の差が
//! $\frac12\int f'\,dt$（$f=2W$ なら $T$）に近づく。点は、左の端の柱の上の角。細かい段では線と点が重なって塗りが見えなくなるので、
//! 平均の柱は上の辺だけにし、点は描かない。色は、小さなグラフの系列（和 2 つと差）とそろえる

use super::super::random::{self, num, short};
use super::super::sde::{self, Integral, Kind};
use super::super::Row;
use super::form::{self, plain};
use super::{gap, shown_body, short4};
use crate::parser::Expr;
use crate::scene::{Act, Action, Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};

/// 分ける段の数の上限（$2^k$ 個まで）と、初めに見せる段
const LEVELS: u32 = 9;
const SHOWN: usize = 3;
/// 枠の全部と点を描く、間の数の上限
const PLAIN: usize = 32;

/// 式の時刻だけを替えた、同じ量の値の節
fn moved(e: &Expr, at: Expr) -> Expr {
    let Expr::Call(f, a) = e else { return e.clone() };
    let mut a = a.clone();
    a[5] = at;
    Expr::Call(*f, a)
}

pub(super) fn scene(row: &Row, all: &Expr, i: &std::rc::Rc<Integral>, at: &Expr) -> Result<Scene, String> {
    let params = row.params;
    let sample = random::single_sample().unwrap_or_else(|| row.settings.number("sample", 1.0).max(1.0) as u64 - 1);
    let value = super::on_path(all, sample, params).ok_or("この道では、積分の値が決まりません（中身の値の無い所を通ります）")?;
    let (a, b) = (random::constant(&i.from, params).unwrap_or(0.0), random::constant(at, params).ok_or("積分の上の端は、決まった数にしてください")?);
    let name = if i.kind == Kind::Ito { "伊藤積分" } else { "ストラトノビッチ積分" };
    let mut s = Scene::new(format!("{name}の値 {}（標本 {} 本目）", short4(value), sample + 1));
    about(row, all, i, at, sample, &mut s);
    if !row.draw || b <= a {
        return Ok(s);
    }
    // 中身と、積む過程の値: 同じ道の表の、時間の積分でない量
    let by = random::all(|| crate::expand::expand(&Expr::Index { name: i.by.clone(), index: Box::new(Expr::Var("t".into())) }, params))?;
    let mut inside = i.body.clone();
    let mut vars = Vec::new();
    inside.collect_vars(&mut vars);
    for v in vars.iter().filter_map(|v| v.strip_prefix("sdestate_")) {
        let node = match i.inner.iter().find(|x| x.0 == v) {
            Some((_, of)) => {
                let (id, column) = sde::integral_paths(of, params, false)?;
                random::rand_node(vec![num(sde::PATH as f64), num(id as f64), num(column as f64), num(0.0), num(0.0), Expr::Var("t".into()), Expr::Var(random::SAMPLE.into())])
            }
            None => random::all(|| crate::expand::expand(&Expr::Index { name: v.into(), index: Box::new(Expr::Var("t".into())) }, params))?,
        };
        let letter = sde::state_letter(v);
        inside = inside.substitute(&|n| (n == letter).then(|| node.clone()));
    }
    let names = ["t", random::SAMPLE];
    let (f, x) = (row.compile(&inside, &names)?, row.compile(&by, &names)?);
    let run = |p: &crate::eval::Program, ts: &[f64]| {
        let mut out = vec![0.0; ts.len()];
        p.eval_batch_real(&[ts, &vec![sample as f64; ts.len()]], &mut out);
        out
    };
    // 道の刻みより細かくは分けない
    let step = 0.5f64.powi(row.settings_of(&i.by).number("fine", 7.0).clamp(0.0, 24.0) as i32);
    let levels = (1..=LEVELS).take_while(|k| (b - a) / f64::from(1u32 << k) >= 0.999 * step).last().unwrap_or(0);
    let count = 1usize << levels;
    let ts: Vec<f64> = (0..=count).map(|k| a + (b - a) * k as f64 / count as f64).collect();
    let (fs, xs) = (run(&f, &ts), run(&x, &ts));
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let place = |t: f64, v: f64| -> P3 { if v.is_finite() { row.place(&[t, v]) } else { BREAK } };
    // 道は、表の刻みで
    let fine: Vec<f64> = {
        let n = (((b - a) / step).ceil() as usize).clamp(1, 4_000);
        (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect()
    };
    let path = |p: &crate::eval::Program| -> Vec<P3> { fine.iter().zip(run(p, &fine)).map(|(t, v)| place(*t, v)).collect() };
    let same = i.body == Expr::Var(sde::state_letter(&i.by));
    let mut tracks = Vec::new();
    let (mut left, mut tops, mut middle, mut texts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut ranges: [Vec<f64>; 3] = Default::default();
    let mut sums: [Vec<f64>; 3] = Default::default();
    for level in 0..=levels {
        let n = 1usize << level;
        let every = count / n;
        let starts = [left.len(), tops.len(), middle.len()];
        let (mut ito, mut strat) = (0.0, 0.0);
        for k in 0..n {
            let (p, q) = (k * every, (k + 1) * every);
            let (t, u) = (ts[p], ts[q]);
            let (low, mean) = (finite(fs[p]), 0.5 * (finite(fs[p]) + finite(fs[q])));
            let c = [place(t, 0.0), place(u, 0.0), place(u, low), place(t, low)];
            left.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            if n <= PLAIN {
                tops.push(c[3]);
                // 平均の柱は枠だけ（塗りが重なって、左の端の柱を隠さないように）
                middle.extend([place(t, 0.0), place(t, mean), place(u, mean), place(u, 0.0), BREAK]);
            } else {
                middle.extend([place(t, mean), place(u, mean), BREAK]);
            }
            ito += low * (xs[q] - xs[p]);
            strat += mean * (xs[q] - xs[p]);
        }
        for (r, (from, to)) in ranges.iter_mut().zip(starts.into_iter().zip([left.len(), tops.len(), middle.len()])) {
            r.extend([from as f64, (to - from) as f64]);
        }
        sums[0].push(ito);
        sums[1].push(strat);
        sums[2].push(strat - ito);
        texts.push(format!("左の端 {}、平均 {}、差 {}", short4(ito), short4(strat), short4(strat - ito)));
    }
    let shown = SHOWN.min(levels as usize);
    s.fill(Layer::new(Role::Main, &left).named("左の端の柱（伊藤）"));
    tracks.push(Track { target: Target::Fills(s.fills.len() - 1), part: Part::Shown, data: ranges[0].clone() });
    let bars = s.line(Layer::new(Role::Main, &middle).tone(1).named("両端の平均の柱（ストラトノビッチ）"));
    tracks.push(Track { target: Target::Lines(bars), part: Part::Shown, data: ranges[2].clone() });
    if !same {
        s.line(Layer::new(Role::Faint, &path(&x)).named("道"));
    }
    s.line(Layer::new(Role::Aux, &path(&f)).named(if same { "道（中身と同じ）" } else { "中身の値" }));
    let dots = s.point(Layer::new(Role::Main, &tops));
    tracks.push(Track { target: Target::Points(dots), part: Part::Shown, data: ranges[1].clone() });
    let xs: Vec<f64> = (0..=levels).map(|k| f64::from(1u32 << k)).collect();
    let series = |n: &str, ys: &Vec<f64>| Series { name: n.into(), ys: ys.clone() };
    if levels > 0 {
        s.graphs.push(MiniSeries {
            title: "間の数を増やしたときの和".into(),
            xs: xs.clone(),
            series: vec![series("左の端の和（伊藤）", &sums[0]), series("平均の和（ストラトノビッチ）", &sums[1]), series("差", &sums[2])],
            log: [true, false],
            follow: Follow::Frames,
        });
        s.frames = Some(Frames { name: "間の数".into(), times: xs, at: shown, tracks, texts });
    }
    s.note("1 本の柱の分は「高さ × その間の道の増え」（面積ではありません）。▶ で間を半分ずつにします");
    Ok(s)
}

/// 式・平均と分散・もう片方の積分との差
fn about(row: &Row, all: &Expr, i: &std::rc::Rc<Integral>, at: &Expr, sample: u64, s: &mut Scene) {
    let params = row.params;
    // 標本 1 本で読んだ行でも、平均は標本の全部で
    let opened = with_sample(all);
    if let Ok((m, v)) = form::Model::read(&[&opened], params, false).or_else(|_| form::Model::read(&[&opened], params, true)) {
        if let Some(t) = m.text(&v[0]) {
            s.note(format!("= {t}（伊藤の公式）"));
        }
    }
    let one = |e: Expr| plain(&e, params);
    let twice = [&opened, &opened];
    let told = |spread: bool| match form::symbolic(&twice[..if spread { 2 } else { 1 }], spread, params, false) {
        Ok((v, e)) if v.is_finite() => {
            let text = one(e).filter(|t| t.chars().count() < 40);
            Ok(match text {
                Some(t) if t != short(v) => format!("{t} = {}", short(v)),
                _ => short(v),
            })
        }
        _ => match form::moment(&opened, spread, params) {
            form::Reached::Found(f) => Ok(if f.form.is_some() { short(f.value) } else { format!("{}（数値の積分）", short(f.value)) }),
            form::Reached::Endless => Err(true),
            _ => Err(false),
        },
    };
    let mut vars = Vec::new();
    i.body.collect_vars(&mut vars);
    let time_only = !vars.iter().any(|v| v.starts_with("sdestate_")) && sde::is_noise(&i.by);
    match (told(false), told(true)) {
        // スライダーで数の桁が変わっても行の数が変わらないように、どれも 1 行に収まる長さ
        (Ok(m), Ok(v)) if time_only => s.note(format!("正規分布: 平均 {m}、分散 {v}")),
        (Ok(m), Ok(v)) => s.note(format!("標本の全部では、平均 {m}、分散 {v}")),
        (Err(true), _) | (_, Err(true)) => s.note(super::ENDLESS),
        (Ok(m), Err(_)) => s.note(format!("標本の全部では、平均 {m}")),
        _ => s.note("標本ごとに変わる値です（平均と分散は E[…]・V[…] の行で、標本から見積もれます）"),
    }
    // もう片方の積分
    let other = std::rc::Rc::new(Integral { kind: if i.kind == Kind::Ito { Kind::Strat } else { Kind::Ito }, ..(**i).clone() });
    if let Ok((id, column)) = sde::integral_paths(&other, params, false) {
        let Expr::Call(f, a) = moved(all, at.clone()) else { return };
        let mut a = a;
        a[1] = num(id as f64);
        a[2] = num(column as f64);
        let other_node = Expr::Call(f, a);
        let (p, q) = if i.kind == Kind::Ito { (&other_node, all) } else { (all, &other_node) };
        let name = if i.kind == Kind::Ito { "∘ を付けると（ストラトノビッチ）" } else { "∘ が無いと（伊藤）" };
        if let (Some(v), Some(d)) = (super::on_path(&other_node, sample, params), gap(p, q, sample, params)) {
            let half = shown_body(i, params).filter(|t| t.chars().count() < 30).map_or("中身".to_string(), |t| format!("f = {t}"));
            s.note(format!("{name} {}", short4(v)));
            s.note(format!("差 {} は ½∫f′dt（{half}）", short4(d)));
        }
    }
    s.actions.push(Action { label: "次の道".into(), what: Act::Set("sample".into(), format!("{}", sample + 2)) });
}

/// 標本の番号を、全部の標本の文字に戻した式
fn with_sample(e: &Expr) -> Expr {
    e.rewrite(&|n| {
        sde::meaning_of(n)?;
        let Expr::Call(f, a) = n else { return None };
        let mut a = a.clone();
        a[6] = Expr::Var(random::SAMPLE.into());
        Some(Expr::Call(*f, a))
    })
}
