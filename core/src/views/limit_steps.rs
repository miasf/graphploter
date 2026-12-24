//! 極限と積分の順番の図（文書 41 の CG7）: $\lim_{n\to\infty}\int_a^bf_n\,dx$ の行に、$f_n$ の山と面積を ▶ で描き、
//! $\lim\int$ と $\int\lim$ の 2 つの値を並べる。
//!
//! - 読む行: $\lim\int$ だけの行と、$\int\lim$ だけの行。番号は ∞ へ、または数へ（$\lim_{\varepsilon\to0+}$）。比べる等式の行は、真偽だけを
//!   答えるほかの行と同じく、図を足さない（並べた自分の絵を隠さないように）
//! - 2 つの値は、**別々に**状態として求める（[`crate::limits_state::eval`]。片方からもう片方を作らない）。同じ・違うは、式で示せたときだけ言い、
//!   決まらなければ「決められません」。▶ の面積は数値の積分
//! - 行の値・真偽は今までの道のまま。ここは絵と、その下の 2 行だけ

use super::{Row, Shaped};
use crate::eval::Program;
use crate::limits_state::{eval, same, State};
use crate::parser::Expr;
use crate::scene::{Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};

/// ▶ の番号（∞ へ）。数へ近づくときは、隔たりを 1/番号 に
const STAGES: [f64; 20] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 19.0, 24.0, 30.0, 38.0, 48.0, 60.0, 76.0, 96.0, 128.0, 160.0];
/// 初めに見せるコマ
const SHOWN: usize = 5;
/// 1 本の曲線の標本の数（変わり方の大きい所に寄せる）
const COARSE: usize = 128;
const SAMPLES: usize = 420;

/// 読んだ行
struct Ask {
    n: String,
    /// lim の引数（行き先と向き）
    to: Vec<Expr>,
    x: String,
    ends: [Expr; 2],
    f: Expr,
}

impl Ask {
    fn of(e: &Expr) -> Option<Ask> {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let Expr::Binder { op: inner, var: other, args: more, body: f } = &**body else { return None };
        let limit = |op: &str| matches!(op, "lim" | "seqlim");
        let (n, to, x, ends) = if limit(op) && inner == "int" { (var, args, other, more) } else if op == "int" && limit(inner) { (other, more, var, args) } else { return None };
        let [a, b] = ends.as_slice() else { return None };
        (n != x && f.uses_var(n) && f.uses_var(x)).then(|| Ask { n: n.clone(), to: to.clone(), x: x.clone(), ends: [a.clone(), b.clone()], f: (**f).clone() })
    }

    fn integral(&self, body: Expr) -> Expr {
        Expr::Binder { op: "int".into(), var: self.x.clone(), args: self.ends.to_vec(), body: Box::new(body) }
    }

    fn limit(&self, body: Expr) -> Expr {
        Expr::Binder { op: "lim".into(), var: self.n.clone(), args: self.to.clone(), body: Box::new(body) }
    }
}

fn short(v: f64) -> String {
    super::table::number_text((v * 1e5).round() / 1e5 + 0.0)
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let head = ["@lim(", "@seqlim(", "@int("].iter().any(|h| text.starts_with(h));
    if !row.draw || !head || !(text.contains("lim(") && text.contains("@int(")) {
        return Ok(Shaped::No);
    }
    let Some(q) = crate::parser::parse_with(text, &crate::expand::names()).ok().and_then(|e| Ask::of(&e)) else { return Ok(Shaped::No) };
    Ok(match crate::expand::isolated(|| scene(row, &q)) {
        Some(s) => Shaped::Over(s),
        None => Shaped::No,
    })
}

/// 変わり方の大きい所に点を寄せた標本
fn curve(f: &Program, n: f64, a: f64, b: f64) -> Vec<(f64, f64)> {
    let eval = |xs: &[f64]| {
        let mut out = vec![f64::NAN; xs.len()];
        f.eval_batch_real(&[xs, &vec![n; xs.len()]], &mut out);
        out
    };
    // 端の値が無い関数（1/√x の 0）は、すぐ内側から
    let pad = 1e-9 * (b - a);
    let xs: Vec<f64> = (0..=COARSE).map(|k| (a + (b - a) * k as f64 / COARSE as f64).clamp(a + pad, b - pad)).collect();
    let mut list: Vec<(f64, f64)> = xs.iter().copied().zip(eval(&xs)).collect();
    while list.len() < SAMPLES {
        let top = list.iter().map(|p| p.1.abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
        // 高さの変わり方（いちばん高い所との割合）と幅の、大きい順に半分ずつ割る
        let mut cost: Vec<(f64, usize)> = list
            .windows(2)
            .enumerate()
            .map(|(k, w)| {
                let d = (w[1].1 - w[0].1).abs() / top.max(1e-300);
                let d = if d.is_finite() { d } else { 1.0 };
                (d + (w[1].0 - w[0].0) / (b - a), k)
            })
            .filter(|c| list[c.1 + 1].0 - list[c.1].0 > 1e-7 * (b - a))
            .collect();
        cost.sort_by(|p, q| q.0.total_cmp(&p.0));
        cost.truncate((SAMPLES - list.len()).min(48));
        if cost.is_empty() {
            break;
        }
        let mids: Vec<f64> = cost.iter().map(|c| 0.5 * (list[c.1].0 + list[c.1 + 1].0)).collect();
        list.extend(mids.iter().copied().zip(eval(&mids)));
        list.sort_by(|p, q| p.0.total_cmp(&q.0));
    }
    list
}

fn scene(row: &Row, q: &Ask) -> Option<Scene> {
    let defs = crate::expand::current_defs();
    let mut x = crate::expand::Expander::new(&defs, row.params);
    let mut end = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| x.number(e, "端").ok());
    let (a, b) = (end(&q.ends[0])?, end(&q.ends[1])?);
    let target = q.to.first().and_then(&mut end)?;
    if !(a < b) || target == f64::NEG_INFINITY {
        return None;
    }
    // 終わりの無い範囲は、画面の端まで描く
    let (p, r) = (a.max(row.view[0].min(row.view[1] - 1e-9)), b.min(row.view[1]));
    let (p, r) = if p < r { (p, r) } else if a.is_finite() && b.is_finite() { (a, b) } else { return None };
    let one = |e: &Expr| row.expanded(e).ok().and_then(|v| if let [e] = v.as_slice() { Some(e.clone()) } else { None });
    let f = row.compile(&one(&q.f)?, &[&q.x, &q.n]).ok()?;
    let area = row.compile(&one(&q.integral(q.f.clone()))?, &[&q.n]).ok()?;
    let side = match q.to.get(1) {
        Some(Expr::Num(v)) if *v < 0.0 => -1.0,
        Some(Expr::Neg(_)) => -1.0,
        _ => 1.0,
    };
    let stages: Vec<f64> = STAGES.iter().take(if row.coarse { 10 } else { STAGES.len() }).map(|n| if target.is_finite() { target + side / n } else { *n }).collect();
    let mut sizes = vec![f64::NAN; stages.len()];
    area.eval_batch_real(&[&stages], &mut sizes);
    // 数値の積分で決まらない番号（広い範囲・細かい波）は、式で
    for (n, size) in stages.iter().zip(sizes.iter_mut()).filter(|(_, v)| !v.is_finite()) {
        let e = q.integral(q.f.substitute(&|v| (v == q.n).then(|| Expr::Num(*n))));
        if let Ok(State::Value(t)) = eval::of_expr(&e, row.params, eval::LIGHT_WORK).0 {
            *size = crate::exact::ball::eval(&t, 64).map_or(f64::NAN, |v| v.to_f64().0);
        }
    }
    let tall = (row.view[3] - row.view[2]).abs();
    let at = |x: f64, y: f64| row.place(&[x, y.clamp(-50.0 * tall, 50.0 * tall), 0.0]);
    let mut fills: [Vec<P3>; 2] = Default::default();
    let mut lines: Vec<P3> = Vec::new();
    let mut shown: [Vec<f64>; 3] = Default::default();
    let mut texts = Vec::new();
    for (n, size) in stages.iter().zip(&sizes) {
        let from = [fills[0].len(), fills[1].len(), lines.len()];
        let list = curve(&f, *n, p, r);
        if list.iter().all(|p| !p.1.is_finite()) {
            return None;
        }
        for w in list.windows(2) {
            let ((a, u), (b, v)) = (w[0], w[1]);
            if u.is_finite() && v.is_finite() {
                let k = usize::from(u + v < 0.0);
                fills[k].extend([at(a, 0.0), at(b, 0.0), at(b, v), at(a, 0.0), at(b, v), at(a, u)]);
            }
        }
        lines.extend(list.iter().map(|(x, y)| if y.is_finite() { at(*x, *y) } else { BREAK }).chain([BREAK]));
        for (list, (from, to)) in shown.iter_mut().zip(from.into_iter().zip([fills[0].len(), fills[1].len(), lines.len()])) {
            list.extend([from as f64, (to - from) as f64]);
        }
        let top = list.iter().map(|p| p.1).filter(|v| v.is_finite()).fold(f64::NEG_INFINITY, f64::max);
        texts.push(format!("{} = {}: 面積 {}、いちばん高い所 {}", crate::expand::screen_name(&q.n), short(*n), if size.is_finite() { short(*size) } else { "—".into() }, short(top)));
    }
    let mut s = Scene { value_only: true, ..Default::default() };
    let mut tracks = Vec::new();
    let [plus, minus, line] = shown;
    for ((k, name), data) in ["ここまでの番号の面積", "引く分"].into_iter().enumerate().zip([plus, minus]) {
        if !fills[k].is_empty() {
            let n = s.fill(Layer::new(Role::Main, &fills[k]).tone(k as u8).named(if k == 0 { "∫ の中の関数の面積" } else { name }));
            tracks.push(Track { target: Target::Fills(n), part: Part::Shown, data });
        }
    }
    let n = s.line(Layer::new(Role::Main, &lines));
    tracks.push(Track { target: Target::Lines(n), part: Part::Shown, data: line });
    // 点ごとの行き先
    if let Some(g) = one(&q.limit(q.f.clone())).and_then(|e| row.compile(&e, &[&q.x]).ok()) {
        let pad = 1e-9 * (r - p);
        let xs: Vec<f64> = (0..=SAMPLES).map(|k| (p + (r - p) * k as f64 / SAMPLES as f64).clamp(p + pad, r - pad)).collect();
        let mut ys = vec![f64::NAN; xs.len()];
        g.eval_batch_real(&[&xs], &mut ys);
        if ys.iter().any(|y| y.is_finite()) {
            s.line(Layer::new(Role::Main, &xs.iter().zip(&ys).map(|(x, y)| if y.is_finite() { at(*x, *y) } else { BREAK }).collect::<Vec<_>>()).tone(2).named("点ごとの行き先 lim f"));
        }
    }
    // 2 つの値は、別々に求める
    let state = |e: Expr| eval::of_expr(&e, row.params, eval::WORK).0.ok();
    let outer = state(q.limit(q.integral(q.f.clone())));
    let inner = state(q.integral(q.limit(q.f.clone())));
    let told = |s: &Option<State>| s.as_ref().map_or("決められません".to_string(), State::told);
    s.note(format!("先に積分 lim∫ = {}、先に極限 ∫lim = {}", told(&outer), told(&inner)));
    s.note(match outer.as_ref().zip(inner.as_ref()).and_then(|(a, b)| same(a, b)) {
        Some(true) => "順番を入れ替えても、同じ値です",
        Some(false) => "2 つは違います。極限と積分の順番は、入れ替えられません",
        None => "2 つが同じかどうかは、決められません",
    });
    let number = |s: &Option<State>| if let Some(State::Value(t)) = s { crate::exact::ball::eval(t, 64).ok().map(|v| v.to_f64().0) } else { None };
    let times: Vec<f64> = if target.is_finite() { STAGES[..stages.len()].to_vec() } else { stages.clone() };
    let mut series = vec![Series { name: "面積 ∫f".into(), ys: sizes }];
    if let Some(v) = number(&inner) {
        series.push(Series { name: "∫lim f".into(), ys: vec![v; stages.len()] });
    }
    s.graphs.push(MiniSeries { title: "番号を進めたときの面積".into(), xs: times.clone(), series, log: [true, false], follow: Follow::Frames });
    s.frames = Some(Frames { name: if target.is_finite() { "番号".into() } else { crate::expand::screen_name(&q.n) }, times, at: SHOWN.min(stages.len() - 1), tracks, texts });
    Some(s)
}
