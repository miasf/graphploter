//! 本当の値（文書 30 の DF5）: ⚙ で書いた値、厳密値の道（極限・無限和・積分）、数値の極限・積分、行き着いた点の順に決める。
//! どれで決めたかと、その値の誤差の見積もりを必ず持つ（誤差がそれより小さい点は、次数に数えない）。

use super::super::riemann::{form, number, Sum};
use super::super::Row;
use super::family::{components, By, Family, Sample, Source, MOVING};
use super::noise;
use crate::exact::ball;
use crate::expand::{Expander, LimitLine};
use crate::functions::Func;
use crate::parser::Expr;

/// 本当の値
#[derive(Debug, Clone)]
pub(super) struct Truth {
    pub at: Vec<f64>,
    /// この値そのものの誤差の見積もり
    pub loose: f64,
    /// どう決めたか
    how: String,
}

/// 前の項から決める数列で、動かなくなるまで見る番号の終わり
const SETTLES: usize = 2000;

impl Truth {
    /// 「本当の値 1.6449（極限の厳密値 π²/6）」
    pub fn text(&self) -> String {
        let one = |v: &f64| {
            let t = format!("{:.*}", (11 - v.abs().max(1e-300).log10().floor() as i32).clamp(0, 14) as usize, v);
            let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
            (if t == "-0" { "0".to_string() } else { t }).replace('-', "−")
        };
        let v = match self.at.as_slice() {
            [v] => one(v),
            v => format!("({})", v.iter().map(one).collect::<Vec<_>>().join(", ")),
        };
        format!("本当の値: {v}（{}）", self.how)
    }
}

pub(super) fn of(row: &Row, x: &mut Expander, f: &Family, samples: &[Sample]) -> Result<Truth, String> {
    let dims = samples.iter().find_map(|s| s.at.as_ref()).map_or(1, Vec::len);
    if row.settings.on("errOwn", false) {
        let at = ["errTrue", "errTrueY", "errTrueZ"][..dims.min(3)]
            .iter()
            .map(|k| row.settings.text(k).filter(|t| !t.trim().is_empty()).map_or(Ok(0.0), |t| row.number(t, "本当の値")))
            .collect::<Result<Vec<f64>, _>>()?;
        // 書いた数も倍精度に丸めた数
        let loose = 0.5 * f64::EPSILON * at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        return Ok(Truth { at, loose, how: "⚙ で書いた値".into() });
    }
    const ASK: &str = "本当の値を自動で求められません。⚙ の「本当の値」で「自分で書く」を選んで、値を書いてください";
    match &f.source {
        Source::Path(p) => match p.end {
            Some(end) => Ok(settled(end[..p.d].to_vec(), samples, "歩みの行き着いた点。もう動かない所")),
            None => Err(format!("歩みが 1 点に落ち着かないので、{ASK}")),
        },
        Source::Sum { sum, .. } => integral(x, sum).ok_or_else(|| ASK.to_string()),
        Source::Terms { name, from } => {
            if let Some(at) = last_term(x, name, *from) {
                return Ok(settled(at, samples, "動かなくなった項の値"));
            }
            let body = Expr::Index { name: name.clone(), index: Box::new(Expr::Var("n".into())) };
            limit(row, x, "n", &body, &By::Count("n".into()), 0.0).ok_or_else(|| ASK.to_string())
        }
        Source::Body { whole: Some(e), .. } => {
            let what = named(e);
            exactly(x, e, what).or_else(|| numerically(row, x, e, what)).ok_or_else(|| ASK.to_string())
        }
        Source::Body { var, body, near, .. } => {
            // 横の量が定義の中にあれば、開いて見えるようにする
            let body = if body.uses_var(var) { body.clone() } else { noise::opened(x, body, var) };
            if !body.uses_var(var) {
                return Err(ASK.into());
            }
            // 組は成分ごと、虚部のある値は実部と虚部
            let parts = match &body {
                Expr::Tuple(items) => items.clone(),
                b if dims == 2 => [Func::Re, Func::Im].map(|f| Expr::Call(f, vec![b.clone()])).to_vec(),
                b => vec![b.clone()],
            };
            let found: Vec<Truth> = parts
                .iter()
                .map(|b| if b.uses_var(var) { limit(row, x, var, b, &f.by, *near) } else { exactly(x, b, "値").or_else(|| numerically(row, x, b, "値")) })
                .collect::<Option<_>>()
                .ok_or_else(|| ASK.to_string())?;
            let how = if found.len() == 1 { found[0].how.clone() } else { "成分ごとの極限".into() };
            Ok(Truth { at: found.iter().map(|t| t.at[0]).collect(), loose: found.iter().map(|t| t.loose).fold(0.0, f64::max), how })
        }
    }
}

/// 終わりの無い式の呼び名
fn named(e: &Expr) -> &'static str {
    match e {
        Expr::Binder { op, .. } if op == "sum" => "無限和",
        Expr::Binder { op, .. } if op == "prod" => "無限積",
        _ => "極限",
    }
}

/// 歩み・項の終わりの点。動かなくなった点と本当の行き先のずれは、1 歩の丸めが 1 − 比 で割られた大きさまで
fn settled(at: Vec<f64>, samples: &[Sample], how: &str) -> Truth {
    let size = at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let errors: Vec<f64> = samples
        .iter()
        .filter_map(|s| s.at.as_ref())
        .map(|v| v.iter().zip(&at).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt())
        .take_while(|e| *e > 1e4 * f64::EPSILON * size)
        .collect();
    let ratio = match errors.as_slice() {
        [.., a, b] if b < a => b / a,
        _ => 0.0,
    };
    // 初めの点に比べて丸めの残りほどの成分は、0 と書く
    let first = samples.iter().find_map(|s| s.at.as_ref()).map_or(0.0, |v| v.iter().fold(0.0f64, |m, v| m.max(v.abs())));
    let at: Vec<f64> = at.into_iter().map(|v| if v.abs() <= 1e4 * f64::EPSILON * first { 0.0 } else { v }).collect();
    Truth { loose: 2.0 * f64::EPSILON * size / (1.0 - ratio.min(0.999_999)), at, how: how.into() }
}

/// 続けて動かなくなった項
fn last_term(x: &mut Expander, name: &str, from: f64) -> Option<Vec<f64>> {
    let mut before: Option<Vec<f64>> = None;
    let mut still = 0;
    let job = crate::timing::job();
    for k in 0..SETTLES {
        let e = Expr::Index { name: name.into(), index: Box::new(Expr::Num(from + k as f64)) };
        let now = crate::expand::isolated(|| components(x, &e)).ok()?;
        if let Some(b) = &before {
            let (gap, size) = b.iter().zip(&now).fold((0.0f64, 0.0f64), |(g, s), (a, b)| (g.max((a - b).abs()), s.max(b.abs())));
            still = if b.len() == now.len() && gap <= 2.0 * f64::EPSILON * size { still + 1 } else { 0 };
        }
        if still >= 4 {
            return Some(now);
        }
        before = Some(now);
        if job.out_of_time() {
            return None;
        }
    }
    None
}

/// 横の量を ∞・0⁺（基点のある刻みは a⁺）にした極限
fn limit(row: &Row, x: &mut Expander, var: &str, body: &Expr, by: &By, near: f64) -> Option<Truth> {
    let (op, args, letter) = match by {
        By::Step(_) => ("lim", vec![Expr::Num(near), Expr::Num(1.0)], "h"),
        _ => ("seqlim", vec![Expr::Num(f64::INFINITY)], "n"),
    };
    // 終わりの番号だけが n の和・積は、終わりの無い和・積にする（部分和の極限より、厳密値が分かりやすい）
    if matches!(by, By::Count(_)) {
        let endless = body.rewrite(&|e| match e {
            Expr::Binder { op, var: k, args, body } if (op == "sum" || op == "prod") && matches!(args.as_slice(), [_, Expr::Var(v)] if v == var) && !body.uses_var(var) => {
                Some(Expr::Binder { op: op.clone(), var: k.clone(), args: vec![args[0].clone(), Expr::Num(f64::INFINITY)], body: body.clone() })
            }
            _ => None,
        });
        if !endless.uses_var(var) {
            let what = named(&endless);
            return exactly(x, &endless, what).or_else(|| numerically(row, x, &endless, what));
        }
    }
    // 束縛する文字は、式のほかの文字と重ならないもの
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    let letter = [letter, "s", "m", "j", "l"].into_iter().find(|l| *l == var || !used.iter().any(|u| u == l)).unwrap_or(MOVING);
    let body = body.substitute(&|v| (v == var).then(|| Expr::Var(letter.into())));
    let e = Expr::Binder { op: op.into(), var: letter.into(), args, body: Box::new(body) };
    let what = if matches!(by, By::Step(_)) { format!("{} → {} の極限", by.name(), if near == 0.0 { "0" } else { "近づく先" }) } else { format!("{} → ∞ の極限", by.name()) };
    crate::expand::without_param(letter, || exactly(x, &e, &what).or_else(|| numerically(row, x, &e, &what)))
}

/// 厳密値の道の値
fn exactly(x: &mut Expander, e: &Expr, what: &str) -> Option<Truth> {
    crate::expand::isolated(|| {
        let (t, decimal) = form::exact(x, e)?;
        let (value, _) = crate::exact::with_work_limit(300_000, || ball::value(&t, 80).ok());
        let value = value?;
        let (v, im) = value.to_f64();
        // 高い精度で決まらない・複素数の値は使わない
        if !v.is_finite() || im != 0.0 || value.rad.to_f64() > 1e-18 * v.abs().max(1e-30) {
            return None;
        }
        let tex = form::exact_tex(x, &t, decimal, v).filter(|t| t.len() <= 40 && t.contains(|c: char| !c.is_ascii_digit() && c != '-'));
        let how = tex.map_or(format!("{what}の厳密値"), |t| format!("{what}の厳密値 ${t}$"));
        Some(Truth { at: vec![v], loose: 0.5 * f64::EPSILON * v.abs(), how })
    })
}

/// 数値で求めた値
fn numerically(row: &Row, x: &mut Expander, e: &Expr, what: &str) -> Option<Truth> {
    crate::expand::isolated(|| {
        let (v, loose) = match e {
            Expr::Binder { op, var, args, body } if op == "lim" || op == "seqlim" => {
                let LimitLine::Panel(_, report) = crate::expand::limit_line(op, var, args, body, row.params).ok()? else { return None };
                let v = report.value().ok().filter(|v| v.is_finite())?;
                let own = report.errors.iter().copied().filter(|e| e.is_finite()).fold(0.0, f64::max);
                (v, if own > 0.0 { 4.0 * own } else { 1e-9 * v.abs().max(1e-3) })
            }
            _ => {
                let v = number(x, e).ok().filter(|v| v.is_finite())?;
                (v, 1e-12 * v.abs().max(1e-3))
            }
        };
        Some(Truth { at: vec![v], loose: loose.max(f64::EPSILON * v.abs()), how: format!("{what}の数値の値。誤差は {} ほどまで", crate::sci2(loose.max(f64::EPSILON * v.abs()))) })
    })
}

/// 積分の値
fn integral(x: &mut Expander, s: &Sum) -> Option<Truth> {
    if s.weight.is_some() {
        return None;
    }
    let letter = Expr::Var("x".into());
    let args = vec![s.nodes.expr(0), s.nodes.expr(s.nodes.count())];
    if let Some(body) = crate::expand::isolated(|| s.f.opened(x, &letter)) {
        let e = Expr::Binder { op: "int".into(), var: "x".into(), args, body: Box::new(body) };
        if let Some(t) = exactly(x, &e, "積分") {
            return Some(t);
        }
    }
    let v = s.integral(x)?;
    let size = noise::weight(x, s).max(v.abs());
    let loose = 1e-13 * size;
    Some(Truth { at: vec![v], loose, how: format!("積分の数値の値。誤差は {} ほどまで", crate::sci2(loose)) })
}
