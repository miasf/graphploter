//! 商の上の曲線（文書 27 の NQ4）: 媒介変数の類 `[(t, k t)]_X`・`[t]_X`。▶ で t が進む。
//!
//! - 直線かは、厳密値の道の式を t で微分して t が消えるかで決める。閉じるかは、基底の座標で測った向き $(\alpha, \beta)$ の比が有理数か
//!   （式の形から分かるときだけ断定し、分からなければ「判定できません」）
//! - 貼った形では面に巻き付く曲線、基本の領域では辺で途切れて反対側から続く線、元の点では切れない線
//! - コマは、前に商の行の「貼る」▶ と同じ 49 コマ（[`Scene::lead`]。▶ と棒には出さない）、その後に t が進むコマ

use std::f64::consts::TAU;

use fieldnum::lattice::{wrap, V2};

use super::super::table::number_text;
use super::super::{split_args, Row};
use super::moves::followed;
use super::{coords, cut, float, heights, pretty, rational, zero, Axis, Body, Quot, View, FRAMES, MOVING};
use crate::eval::Program;
use crate::exact::convert_source_with;
use crate::exact::diff::{diff, subst};
use crate::exact::num::{Int, Rat};
use crate::exact::term::{div, neg, re_im, Term};
use crate::scene::{Frames, Layer, Part, Role, Scene, Target, Track, BREAK};

/// t のコマの数（スライダーで計算し直しても同じ数）
const STEPS: usize = 120;
/// 決まった範囲で描く長さ（升の数）: 閉じる曲線はここまでなら 1 周分を全部、閉じない曲線は [`OPEN`] ほど。⚙ の t の範囲で延ばせる
const WHOLE: f64 = 300.0;
const OPEN: f64 = 30.0;

/// 点の文の式（組なら 1 つの文に）
fn whole_text(text: &str) -> String {
    let text = text.trim();
    if split_args(text).is_some_and(|p| p.len() > 1) { format!("({text})") } else { text.into() }
}

/// t で動く点の行か（t のスライダーがあれば、1 つの点）
pub(super) fn moves(row: &Row, text: &str) -> bool {
    text.contains('t') && !row.params.contains_key("t") && row.program(&whole_text(text), &["t"]).is_ok_and(|p| p.iter().any(|p| p.uses_var_index(0)))
}

/// 直線 $p_0 + tv$ の、厳密な $p_0$ と $v$
fn straight(row: &Row, g: &Quot, text: &str) -> Option<(Vec<Term>, Vec<Term>)> {
    let c = convert_source_with(text, row.params, super::WORK).0.ok()?;
    let parts = match c.term {
        Term::Tuple(v) => v,
        t => vec![t],
    };
    let still = Term::Sym("t′".into());
    let mut from = Vec::new();
    let mut step = Vec::new();
    for t in &parts {
        let v = diff(t, "t").ok()?;
        if subst(&v, "t", &still) != v {
            return None;
        }
        from.push(re_im(&subst(t, "t", &Term::zero()))?);
        step.push(re_im(&v)?);
    }
    let real = |list: Vec<(Term, Term)>| match list.as_slice() {
        [(re, im)] if g.complex => Some(vec![re.clone(), im.clone()]),
        list => (list.len() == g.axes.len() && list.iter().all(|p| zero(&p.1))).then(|| list.iter().map(|p| p.0.clone()).collect()),
    };
    let (from, step) = (real(from)?, real(step)?);
    from.iter().chain(&step).all(|v| float(v).is_finite()).then_some((from, step))
}

/// 閉じるか
enum End {
    /// t が period 進むと、基底の向きにこれだけ回って元の点に戻る
    Closed { period: f64, period_text: String, turns: Vec<i128>, text: Vec<String> },
    Open(String),
    Unknown,
}

fn end(g: &Quot, v: &[Term]) -> End {
    let (along, across) = coords(&g.basis, v);
    let abs = |t: &Term| if float(t) < 0.0 { neg(t.clone()) } else { t.clone() };
    let sign = |t: &Term| if float(t) < 0.0 { -1 } else { 1 };
    let closed = |period: Term, turns: Vec<i128>| {
        let text = turns.iter().map(|n| n.to_string().replace('-', "−")).collect();
        End::Closed { period: float(&period), period_text: super::far::length_text(&period, false), turns, text }
    };
    if g.rough {
        return End::Unknown;
    }
    match along.as_slice() {
        [a] if !zero(&across) => End::Open(if zero(a) { "まっすぐ上下に進むので".into() } else { "回りながら高さが変わり続ける（らせん）ので".into() }),
        [a] => closed(div(Term::one(), abs(a)), vec![sign(a)]),
        [a, b] if zero(b) => closed(div(Term::one(), abs(a)), vec![sign(a), 0]),
        [a, b] if zero(a) => closed(div(Term::one(), abs(b)), vec![0, sign(b)]),
        [a, b] => {
            let ratio = div(b.clone(), a.clone());
            match rational(&ratio) {
                Ok(Some(r)) => {
                    let whole = |t: String| t.parse::<i128>().ok();
                    let (Some(p), Some(q)) = (whole(r.numerator().to_string()), whole(r.denominator().to_string())) else { return End::Unknown };
                    let period = div(Term::Num(Rat::from(Int::from(q))), abs(a));
                    closed(period, vec![q * sign(a), p * sign(a)])
                }
                Ok(None) => End::Open(format!("2 つの向きに回る速さの比 {} は有理数でないので", super::far::length_text(&ratio, false))),
                Err(()) => End::Unknown,
            }
        }
        _ => End::Unknown,
    }
}

/// t の値 → 平面の点（値の無い所は `None`）
struct Curve<'a> {
    list: Vec<Program>,
    g: &'a Quot,
}

impl Curve<'_> {
    fn at(&self, ts: &[f64]) -> Vec<Option<V2>> {
        let zero = num_complex::Complex64::new(0.0, 0.0);
        let columns: Vec<Vec<num_complex::Complex64>> = self
            .list
            .iter()
            .map(|p| {
                let mut out = vec![zero; ts.len()];
                p.eval_batch(&[ts], &mut out);
                out
            })
            .collect();
        (0..ts.len())
            .map(|k| {
                let p = match columns.as_slice() {
                    [z] if self.g.complex => [z[k].re, z[k].im],
                    [x] => [real(x[k])?, 0.0],
                    [x, y] => [real(x[k])?, real(y[k])?],
                    _ => return None,
                };
                (p[0].is_finite() && p[1].is_finite()).then(|| self.g.spot(p))
            })
            .collect()
    }
}

fn real(z: num_complex::Complex64) -> Option<f64> {
    (z.im.abs() <= 1e-9 * (1.0 + z.re.abs())).then_some(z.re)
}

/// 見方 1 つの線: 頂点と、t のコマごとの見せる数
struct Path {
    at: Vec<Option<V2>>,
    shown: Vec<usize>,
}

/// 絵の座標の折れ線（コマ 1 つに `each` 本）を、見方に合わせて切ってつなぐ
fn path(g: &Quot, view: View, spots: &[Option<V2>], each: usize) -> Path {
    let mut out = Path { at: Vec::new(), shown: Vec::new() };
    let mut last: Option<V2> = None;
    let near = |a: V2, b: V2| (a[0] - b[0]).abs() < 1e-7 && (a[1] - b[1]).abs() < 1e-7;
    let first = spots[0].map(|p| if view == View::Cover { p } else { inside(g, p) });
    if let Some(p) = first {
        out.at.push(Some(p));
        last = Some(p);
    }
    out.shown.push(out.at.len());
    for (k, w) in spots.windows(2).enumerate() {
        if let [Some(p), Some(q)] = w {
            let list = if view == View::Cover { vec![(*p, *q)] } else { cut(*p, *q, !g.torus()) };
            for (a, b) in list {
                if !last.is_some_and(|l| near(l, a)) {
                    if !out.at.is_empty() {
                        out.at.push(None);
                    }
                    out.at.push(Some(a));
                }
                let long = if g.torus() { (b[0] - a[0]).hypot(b[1] - a[1]) } else { (b[0] - a[0]).abs() };
                let n = if view == View::Glued { (96.0 * long).ceil().max(1.0) as usize } else { 1 };
                out.at.extend((1..=n).map(|j| j as f64 / n as f64).map(|u| Some([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u])));
                last = Some(b);
            }
        } else {
            last = None;
        }
        if (k + 1) % each == 0 {
            out.shown.push(out.at.len());
        }
    }
    out
}

/// 基本の領域の中の座標（円柱の高さはそのまま）
fn inside(g: &Quot, [s, t]: V2) -> V2 {
    [wrap(s), if g.torus() { wrap(t) } else { t }]
}

pub(super) fn curve_row(row: &Row, g: &Quot, text: &str) -> Result<Scene, String> {
    let label = pretty(text);
    if !g.all(Axis::Real) {
        return Err(format!("t で動く類 [{label}] は、ℝ の方向だけの商（ℝ/ℤ・ℝ²/ℤ²・ℂ/(ℤ+iℤ) など）で描けます。{} では、t をスライダーにしてください", g.label));
    }
    let text = whole_text(text);
    let curve = Curve { list: row.program(&text, &["t"])?, g };
    if curve.list.len() != g.axes.len() && !(g.complex && curve.list.len() == 1) {
        return Err(format!("{} の曲線は、{}で書いてください", g.label, if g.axes.len() == 2 { "(t, t/2) のように数 2 つの組" } else { "2t のように数 1 つ" }));
    }
    let line = straight(row, g, &text);
    let end = line.as_ref().map_or(End::Unknown, |(_, v)| end(g, v));
    let what = if line.is_some() { "直線" } else { "曲線" };
    let turns = |text: &[String]| if text.len() == 1 { text[0].clone() } else { format!("({})", text.join(", ")) };
    let verdict = match &end {
        End::Closed { text, .. } if text.len() == 2 => format!("{} で閉じる", turns(text)),
        End::Closed { .. } => "1 周で閉じる".into(),
        End::Open(_) => "閉じない".into(),
        End::Unknown => "閉じるかは判定できません".into(),
    };
    let mut s = Scene::new(format!("[{label}] の{what}（{} の上。{verdict}）", g.label));
    if !row.draw {
        return Ok(s);
    }
    let views = followed(row, g);

    // t の範囲
    let auto = match (&line, &end) {
        (Some((from, v)), end) => {
            let near = |v: &[Term]| [float(&v[0]), v.get(1).map_or(0.0, float)];
            // 1 進むごとの、升の数・高さ
            let v = g.spot(near(v));
            let speed = if g.torus() { v[0].hypot(v[1]) } else { v[0].abs() };
            match end {
                End::Closed { period, turns, .. } if (turns[0] as f64).hypot(*turns.get(1).unwrap_or(&0) as f64) <= WHOLE => (0.0, *period),
                End::Open(_) if g.tube() => {
                    // 表示範囲の高さの分
                    let (lo, hi) = heights(row, g, views[0]);
                    let h = g.spot(near(from))[1];
                    let (a, b) = ((lo - h) / v[1], (hi - h) / v[1]);
                    let (a, b) = (a.min(b), a.max(b));
                    if (b - a) * speed <= WHOLE { (a, b) } else { (0.0, OPEN / speed) }
                }
                _ => (0.0, OPEN / speed),
            }
        }
        _ => (0.0, TAU),
    };
    let own = |key: &str| row.settings.text(key).map(str::trim).filter(|t| !t.is_empty());
    let mut ends = [auto.0, auto.1];
    for (e, (key, what)) in ends.iter_mut().zip([("t0", "t の始まり"), ("t1", "t の終わり")]) {
        if let Some(text) = own(key) {
            match row.number(text, what) {
                Ok(v) => *e = v,
                Err(e) => s.note(e),
            }
        }
    }
    let [t0, t1] = ends;
    if !(t0 < t1 && (t1 - t0).is_finite()) {
        return Err("t の範囲は、始まり < 終わり の有限の数にしてください（⚙）".into());
    }

    match &end {
        End::Closed { text, period_text, .. } if text.len() == 2 => s.note(format!(
            "t が {period_text} 進むと、1 つ目の向きに {} 周・2 つ目の向きに {} 周して、同じ点に戻ります",
            text[0], text[1]
        )),
        End::Closed { period_text, .. } => s.note(format!("t が {period_text} 進むと、1 周して同じ点に戻ります")),
        End::Open(why) => s.note(format!("{why}、同じ点には戻りません")),
        End::Unknown if line.is_some() => s.note("回る速さの比が有理数かを、式の形から決められません"),
        End::Unknown => s.note("まっすぐな線ではないので、閉じるかを式の形から決められません"),
    }
    s.note(format!("図は t = {} 〜 {} の分（⚙ で変えられます）", number_text(t0), number_text(t1)));

    // 標本: コマの間を each 個に分ける。曲がった線は、1 歩が升の 1/20 より短くなるまで細かく
    let mut each = if line.is_some() { 1 } else { 16 };
    let times = |each: usize| (0..=(STEPS - 1) * each).map(|k| t0 + (t1 - t0) * k as f64 / ((STEPS - 1) * each) as f64).collect::<Vec<f64>>();
    let mut spots = curve.at(&times(each));
    let long = |spots: &[Option<V2>]| spots.windows(2).filter_map(|w| Some((w[0]?, w[1]?))).map(|(p, q)| (q[0] - p[0]).hypot(if g.torus() { q[1] - p[1] } else { 0.0 })).fold(0.0, f64::max);
    if line.is_none() {
        while each < 1 << 13 && long(&spots) > 0.05 {
            each *= 2;
            spots = curve.at(&times(each));
        }
        // 細かくしても離れている所は、値が跳んでいる
        for k in 1..spots.len() {
            if let (Some(p), Some(q)) = (spots[k - 1], spots[k]) {
                if (q[0] - p[0]).hypot(if g.torus() { q[1] - p[1] } else { 0.0 }) > 0.5 {
                    spots[k - 1] = None;
                }
            }
        }
    }
    if spots.iter().all(Option::is_none) {
        return Err(format!("[{label}] は、t = {} 〜 {} のどこでも実数の値がありません", number_text(t0), number_text(t1)));
    }

    let paths: Vec<(View, Path)> = views.iter().map(|v| (*v, path(g, *v, &spots, each))).collect();
    let glued: usize = paths.iter().filter(|p| p.0 == View::Glued).map(|p| p.1.at.len()).sum();
    // 貼る 49 コマは、頂点が多すぎなければ付ける
    let lead = if glued > 0 && glued * (FRAMES + STEPS) <= 4 * MOVING * FRAMES { FRAMES } else { 0 };
    let stage = |k: usize| k as f64 / (FRAMES - 1) as f64;
    let put = |v: View, q: f64, at: &[Option<V2>]| -> Vec<f64> {
        let body = g.stage(v, q);
        at.iter().flat_map(|p| p.map_or(BREAK, |p| row.place(&body(p)))).collect()
    };
    let mut tracks = Vec::new();
    // 元の点の見方では、直線の続きを薄く
    if let (Some((from, v)), true) = (&line, views.contains(&View::Cover) && g.axes.len() == 2) {
        let near = |v: &[Term]| [float(&v[0]), v.get(1).map_or(0.0, float)];
        let (p, v) = (near(from), near(v));
        let far = 3.0 * row.view[..4].iter().fold(p[0].hypot(p[1]), |m, x| m.max(x.abs())) / v[0].hypot(v[1]);
        let at = [-far, far].map(|u| Some(g.spot([p[0] + u * v[0], p[1] + u * v[1]])));
        s.line(Layer { role: Role::Faint, points: put(View::Cover, 1.0, &at), ..Default::default() });
    }
    let dots: Vec<Option<V2>> = spots.iter().step_by(each).copied().collect();
    for (v, path) in &paths {
        let last = put(*v, 1.0, &path.at);
        let n = path.at.len() as f64;
        let index = s.line(Layer { role: Role::Main, points: last.clone(), ..Default::default() });
        let target = Target::Lines(index);
        if lead > 0 && *v == View::Glued {
            let mut data: Vec<f64> = (0..lead).flat_map(|k| put(*v, stage(k), &path.at)).collect();
            (0..STEPS).for_each(|_| data.extend(&last));
            tracks.push(Track { target, part: Part::All, data });
        }
        let shown = (0..lead).map(|_| n).chain(path.shown.iter().map(|k| *k as f64)).flat_map(|k| [0.0, k]).collect();
        tracks.push(Track { target, part: Part::Shown, data: shown });
        // 今の t の点
        let at: Vec<Option<V2>> = dots.iter().map(|p| p.map(|p| if *v == View::Cover { p } else { inside(g, p) })).collect();
        let end = &at[at.len() - 1..];
        let index = s.point(Layer { role: Role::Closed, tone: 1, points: put(*v, 1.0, end), ..Default::default() });
        let mut data: Vec<f64> = (0..lead).flat_map(|k| put(*v, if *v == View::Glued { stage(k) } else { 1.0 }, end)).collect();
        data.extend(put(*v, 1.0, &at));
        tracks.push(Track { target: Target::Points(index), part: Part::All, data });
    }
    let ts: Vec<f64> = (0..STEPS).map(|k| t0 + (t1 - t0) * k as f64 / (STEPS - 1) as f64).collect();
    let times: Vec<f64> = (0..lead).map(|_| t0).chain(ts).collect();
    s.lead = lead;
    s.frames = Some(Frames { name: "t".into(), at: times.len() - 1, times, tracks, texts: Vec::new() });
    Ok(s)
}
