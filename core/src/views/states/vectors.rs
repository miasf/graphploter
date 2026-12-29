//! ベクトルの微分方程式（[`crate::vector_ode`]）の図: 軌道と ▶ で動く点、時間のグラフ、点に付けた速度（青）と加速度の矢印。
//!
//! 未知のベクトル $\mathbf r$ を、成分 $r_1, r_2, \dots$ の連立（この機能の好きな文字の系）に書き直して解く。だから軸に出す量・見張る量・
//! 解き方の比べの ⚙ は、そのまま使える。4 成分以上は、軸に出した成分への射影になる。
//!
//! ⚙ の鍵: `velocity`（既定は出す）・`acceleration`（既定は出さない）

use super::{init_key, num, system_with, Condition, Equation, Path, Shape};
use crate::eval::Program;
use crate::exact::latex::to_engine;
use crate::exact::term::Term;
use crate::scene::{Act, Action, Arrow, Part, Role, Scene, Target, Track, P3};
use crate::vector_ode::{answered, primes as marks, shown, tex, Answer, Known, Solved, System, TIME};
use crate::views::{Arg, Row, Shaped};

/// 行の中の数を書き換えない印（条件の値は、行の文のどこでもない）
const NOWHERE: usize = usize::MAX / 2;

pub(super) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    match answered(row.source)? {
        Answer::Told { kind, defines, .. } => {
            if let Some(n) = defines {
                crate::expand::mark_def_line(&n, Some(kind.clone()));
            }
            crate::expand::set_kind(kind.clone());
            Some(Ok(Shaped::Scene(Scene::new(kind))))
        }
        Answer::Picture(s) => Some(picture(row, &s)),
        Answer::Flow(..) => None,
    }
}

/// 成分の名前（`vec_r` の 1 つ目 → `r1`）
fn component(name: &str, i: usize) -> String {
    let plain = name.strip_prefix("vec_").unwrap_or(name);
    format!("{plain}{}", i + 1)
}

/// 式の文: 状態の文字を成分の名前に、時間の文字を t に
fn text(t: &Term, s: &System) -> String {
    let mut out = to_engine(t);
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            for j in 0..unknown.order {
                let name = crate::generic::written(&component(&unknown.name, i));
                out = out.replace(&format!("{{{}}}", crate::vector_ode::slot(s.slot(u, i, j))), &format!("{name}{}", "'".repeat(j)));
            }
        }
    }
    out.replace(&format!("{{{TIME}}}"), "t")
}

/// 条件を書いていないときの、仮の初めの値: 右辺が時間だけなら 0、そうでなければ $\mathbf e_1$、導関数は $\mathbf e_2$
fn guess(s: &System) -> Vec<f64> {
    let moving = s.tops.iter().any(|t| s.still(t));
    let mut out = vec![0.0; s.len()];
    if moving {
        for (u, unknown) in s.unknowns.iter().enumerate() {
            for j in 0..unknown.order.min(2) {
                out[s.slot(u, j, j)] = 1.0;
            }
        }
    }
    out
}

fn picture(row: &Row, solved: &Solved) -> Result<Shaped, String> {
    let g = &solved.group;
    let s = &g.system;
    let mut shape = Shape { range: g.range.clone(), first: guess(s), ..Shape::default() };
    for (u, unknown) in s.unknowns.iter().enumerate() {
        for i in 0..s.size {
            shape.equations.push(Equation { name: component(&unknown.name, i), order: unknown.order, rhs: text(&s.tops[u * s.size + i], s) });
        }
    }
    // 2 つの時刻の条件は、初めの時刻での値に直っている
    let start: Option<(Term, Vec<(usize, Term)>)> = match &solved.known {
        Known::Exact { states, at, .. } => {
            let first = |t: &Term| crate::exact::diff::subst(t, &format!("{{{TIME}}}"), at);
            Some((at.clone(), states.iter().map(first).enumerate().collect()))
        }
        Known::Numeric { at, start, .. } => Some((at.clone(), start.iter().cloned().enumerate().collect())),
        Known::Open { .. } => g.conditions.first().map(|c| {
            let list = g.conditions.iter().filter(|x| x.at == c.at).flat_map(|x| x.value.iter().enumerate().map(|(i, v)| (s.slot(x.unknown, i, x.order), v.clone())));
            (c.at.clone(), list.collect())
        }),
    };
    if let Some((at, values)) = start {
        for (u, unknown) in s.unknowns.iter().enumerate() {
            for i in 0..s.size {
                for j in 0..unknown.order {
                    if let Some((_, v)) = values.iter().find(|v| v.0 == s.slot(u, i, j)) {
                        shape.conditions.push(Condition { name: component(&unknown.name, i), order: j, at: to_engine(&at), value: Arg { text: to_engine(v), at: NOWHERE } });
                    }
                }
            }
        }
    }
    crate::expand::note_params(&g.names.iter().filter(|n| row.params.contains_key(*n)).cloned().collect::<Vec<_>>());
    let order = s.unknowns[0].order;
    let plain = row.settings.text("axes").is_none_or(|t| t.trim().is_empty());
    let dims = if row.flat { 2 } else { 3 }.min(s.size);
    let shows = |key: &str, first: bool| plain && row.draw && row.settings.on(key, first);
    let (fast, bent) = (shows("velocity", true), shows("acceleration", false));
    let arrows = |scene: &mut Scene, path: &Path, rates: &[Program]| {
        let mut kinds = Vec::new();
        if fast {
            kinds.push(0);
        }
        // 1 階の方程式の加速度は、式だけでは分からない（右辺を微分した式になる）ので、速度の変化から
        if bent {
            kinds.push(1);
        }
        draw_arrows(row, scene, path, rates, &kinds, s, order, dims, &shown(&s.unknowns[0].name));
    };
    let shaped = system_with(row, &shape, &arrows)?;
    let Shaped::Scene(mut scene) = shaped else { return Ok(shaped) };
    let names: Vec<String> = s.unknowns.iter().map(|u| shown(&u.name)).collect();
    let range = scene.kind.split_once('（').map(|x| format!("（{}", x.1)).unwrap_or_default();
    let orders = match s.unknowns.as_slice() {
        [u] => format!("{} 階", u.order),
        _ => "連立".to_string(),
    };
    scene.kind = format!("ベクトルの微分方程式: {} は {} 成分、{orders}{range}", names.join(", "), s.size);
    // 仮の初めの値の注とボタンは、ベクトルの書き方で
    let missing: Vec<(usize, usize)> = s.unknowns.iter().enumerate().flat_map(|(u, x)| (0..x.order).map(move |j| (u, j))).filter(|(u, j)| !shape.conditions.iter().any(|c| c.name == component(&s.unknowns[*u].name, 0) && c.order == *j)).collect();
    scene.notes.retain(|n| !n.starts_with("初めの条件が書いていない"));
    scene.actions.retain(|a| !matches!(a.what, Act::Append(_)));
    if !missing.is_empty() && row.draw {
        let at = g.conditions.first().map_or(Term::zero(), |c| c.at.clone());
        let value = |u: usize, j: usize, i: usize| row.settings.number(&init_key(&(component(&s.unknowns[u].name, i), j)), shape.first[s.slot(u, i, j)]);
        let items = |u: usize, j: usize| (0..s.size).map(|i| num(value(u, j, i))).collect::<Vec<_>>().join(", ");
        let when = crate::complex_rows::words(&at);
        let list: Vec<String> = missing.iter().map(|(u, j)| format!("{}{}({when}) = ({})", names[*u], marks(*j), items(*u, *j))).collect();
        scene.notes.insert(scene.notes.len().min(1), format!("初めの条件が書いていないので、仮に {} としました", list.join(", ")));
        let add: String = missing.iter().map(|(u, j)| format!(",\\ {}{}\\left({}\\right)=\\left({}\\right)", tex(&s.unknowns[*u].name), "'".repeat(*j), crate::complex_rows::latex(&at), items(*u, *j).replace('−', "-"))).collect();
        scene.actions.push(Action { label: "初めの条件を行に足す".into(), what: Act::Append(add) });
    }
    if s.size > dims && plain && row.draw {
        let shown: Vec<String> = (0..dims).map(|i| format!("{}{}", names[0], char::from_u32(0x2081 + i as u32).unwrap_or(' '))).collect();
        scene.note(format!("図は、{} 成分のうち {} の平面への射影です（⚙「軸に出す量」で選べます）", s.size, shown.join(", ")));
    }
    solved.notes.iter().for_each(|n| scene.note(n.clone()));
    if s.var != "t" {
        scene.note(format!("時間のグラフと ▶ の t は、行の {} です", crate::expand::screen_name(&s.var)));
    }
    Ok(Shaped::Scene(scene))
}

/// 1・2・5 の並びの、`x` 以下の一番大きい数
fn round(x: f64) -> f64 {
    let base = 10f64.powf(x.log10().floor());
    [5.0, 2.0, 1.0].into_iter().map(|k| k * base).find(|v| *v <= x * (1.0 + 1e-9)).unwrap_or(base)
}

/// 点に付けた速度・加速度の矢印（コマごと）
#[allow(clippy::too_many_arguments)]
fn draw_arrows(row: &Row, scene: &mut Scene, path: &Path, rates: &[Program], kinds: &[usize], s: &System, order: usize, dims: usize, name: &str) {
    let Some(frames) = &scene.frames else { return };
    if kinds.is_empty() {
        return;
    }
    let n = s.len();
    let (lo, hi) = (path.ts[0], path.ts[path.ts.len() - 1]);
    let times: Vec<f64> = frames.times.iter().map(|t| t.clamp(lo, hi)).collect();
    // コマの時刻の状態と、変化率
    let states: Vec<Vec<f64>> = times.iter().map(|t| (0..n).map(|k| path.at(&path.ys[k], *t).unwrap_or(f64::NAN)).collect()).collect();
    let mut rate = crate::ode_rhs(rates);
    let mut at = |t: f64, y: &[f64]| {
        let mut out = vec![0.0; n];
        rate(t, y, &mut out);
        out
    };
    let vector = |kind: usize, t: f64, y: &[f64], at: &mut dyn FnMut(f64, &[f64]) -> Vec<f64>| -> [f64; 3] {
        let d = at(t, y);
        let mut out = [0.0; 3];
        if kind == 0 || order >= 2 {
            // 速度は 1 階、加速度は 2 階の導関数
            (0..dims).for_each(|i| out[i] = d[s.slot(0, i, kind)]);
        } else {
            // 1 階の方程式: 解に沿った速度の変化率（中心差分）
            let h = 1e-5 * (1.0 + t.abs());
            let step = |h: f64| y.iter().zip(&d).map(|(y, d)| y + h * d).collect::<Vec<f64>>();
            let (a, b) = (at(t - h, &step(-h)), at(t + h, &step(h)));
            (0..dims).for_each(|i| out[i] = (b[s.slot(0, i, 0)] - a[s.slot(0, i, 0)]) / (2.0 * h));
        }
        out
    };
    let mut data: Vec<Vec<[f64; 3]>> = Vec::new();
    for kind in kinds {
        data.push(times.iter().zip(&states).map(|(t, y)| vector(*kind, *t, y, &mut at)).collect());
    }
    let half = (row.view[1] - row.view[0]).abs().max((row.view[3] - row.view[2]).abs()) / 2.0;
    let reach = row.view.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut said = Vec::new();
    let scales: Vec<f64> = data
        .iter()
        .zip(kinds)
        .map(|(v, kind)| {
            // 長すぎれば縮める（ふだんの長さの目安は、9 割のコマが図の半分の 4 割に入ること）
            let size = |v: &[f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
            // 画面の近くにいるコマだけで決める（遠くへ飛んでいく解の速さに合わせない）
            let near = |k: &usize| (0..dims).all(|i| states[*k][s.slot(0, i, 0)].abs() <= 1.5 * reach);
            let mut sizes: Vec<f64> = (0..v.len()).filter(near).map(|k| size(&v[k])).filter(|x| x.is_finite()).collect();
            sizes.sort_by(f64::total_cmp);
            let big = sizes.get(sizes.len().saturating_sub(1) * 9 / 10).copied().unwrap_or(0.0);
            let scale = if big > 0.4 * half { round(0.4 * half / big) } else { 1.0 };
            let what = if *kind == 0 { format!("速度 {name}′") } else { format!("加速度 {name}″") };
            said.push(if scale == 1.0 { what } else { format!("{what}（長さは {} 倍）", num(scale)) });
            scale
        })
        .collect();
    let ends = |k: usize| -> Vec<(P3, P3)> {
        let from: [f64; 3] = [0, 1, 2].map(|i| if i < dims { states[k][s.slot(0, i, 0)] } else { 0.0 });
        data.iter()
            .zip(&scales)
            .map(|(v, scale)| {
                let to = [0, 1, 2].map(|i| from[i] + scale * v[k][i]);
                let good = from.iter().chain(&to).all(|x| x.is_finite());
                // 値の無いコマは、長さ 0 の矢印
                if good { (row.place(&from), row.place(&to)) } else { (row.place(&[0.0; 3]), row.place(&[0.0; 3])) }
            })
            .collect()
    };
    let now = frames.at.min(times.len().saturating_sub(1));
    for ((from, to), kind) in ends(now).into_iter().zip(kinds) {
        scene.arrows.push(Arrow { role: Role::Main, tone: *kind as u8 + 1, from, to, tag: String::new() });
    }
    let all: Vec<f64> = (0..times.len()).flat_map(|k| ends(k).into_iter().flat_map(|(a, b)| a.into_iter().chain(b)).collect::<Vec<_>>()).collect();
    if let Some(f) = scene.frames.as_mut() {
        f.tracks.push(Track { target: Target::Arrows, part: Part::All, data: all });
    }
    scene.note(format!("矢印は、{}", said.join("・")));
}
