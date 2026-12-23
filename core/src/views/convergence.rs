//! 誤差の図と傾き（文書 30 の DF5）。
//!
//! 自分の行は持たない。番号 n・刻み h で変わる近似の行の ⚙「誤差の図」（`err`）を入れると、本当の値との差の絶対値を並べて、
//! 式の下の図（[`crate::scene::ErrorPlot`]）と、傾き（収束の次数）の文を重ねる。`views/mod.rs` の `row` が、行の形が決まった後に
//! [`wanted`] を見て [`attach`] を呼ぶ（呼ばれるのは ⚙ で入れた行だけ）。
//!
//! 題材ごとの分かれ道は「近似を読む所」（`convergence/family.rs` の [`family::read`]）だけで、どれも同じ [`family::Family`] にする:
//!
//! | 行 | 横の量 | 本当の値（自動） |
//! |---|---|---|
//! | スライダー n・h の入った式（差分の商・部分和・$T(n)$）と、その名前の行 | n か h | そのスライダーを ∞・0⁺ にした極限 |
//! | $D(h)=\dots$・$y=\dots$・$\lim\dots$・$\sum_{k=1}^{\infty}$ | 引数・極限の変数・部分和の項の数 | 極限・無限和 |
//! | 数列 $a_n=\dots$・漸化式 | 番号 | 極限か、動かなくなった項 |
//! | リーマン和 $R(f,\Delta,\zeta)$・$\int_a^b$ | 分割の幅 $|\Delta|$ | 積分 |
//! | `orbit`・`descent` の歩み | 歩数 | 行き着いた点 |
//!
//! その後は 1 本道: 点ごとの値と、丸めだけから出うる大きさ（`convergence/noise.rs`）→ 本当の値（`convergence/truth.rs`）→
//! 点の見分け・当てはめる範囲・傾き・1 歩ごとの比（`core/fieldnum/src/order.rs`）→ 文と図（ここ）。
//!
//! ⚙ の鍵（画面は `ConvergenceSettings.svelte`・`ConvergencePanel.svelte`）: `err`・`errOwn`（本当の値を自分で書く）・`errTrue`・`errTrueY`・
//! `errTrueZ`・`errVar`（動かすスライダー）・`errBy`（`count` 番号・`step` 刻み）・`errGrid`（`double` 2 倍ずつ）・`errFrom`・`errTo`（調べる範囲）・
//! `errLo`・`errHi`（当てはめる範囲。横の値）・`errAxes`（`log` 両対数・`semi` 縦だけ）・`errRules`（積分の近似の決まり `left,mid,trap`）・
//! `errWith`（重ねる行の名前）・`errGuides`（基準の傾き `1,2,4`）
//!
//! テストは `core/tests/view_convergence.rs`

mod family;
mod noise;
mod truth;

use fieldnum::order::{levels, line, pace, window, Level, Line, Pace};

use super::{Answer, Row, Shaped, DEPTH};
use crate::expand::Expander;
use crate::scene::{ErrorCurve, ErrorPlot, Scene};
use family::{By, Family, Sample};
use truth::Truth;

/// ⚙ で入れた行か（絵の要らない頼み・写す元を作る間は出さない）
pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("err", false)
}

/// 行の形 `shaped` に、誤差の図を重ねる。読めないわけは注に書く（行そのものは、前のとおり描く）
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    if matches!(shaped, Shaped::Each(_)) {
        return shaped;
    }
    let mine = crate::expand::isolated(|| picture(row)).unwrap_or_else(|e| {
        let mut s = Scene::default();
        s.note(format!("誤差の図: {e}"));
        s
    });
    let merged = |mut base: Scene| {
        base.notes.extend(mine.notes.iter().cloned());
        base.errors = mine.errors.clone();
        base
    };
    match shaped {
        Shaped::No => Shaped::Over(mine),
        Shaped::Scene(s) => Shaped::Scene(merged(s)),
        Shaped::Over(s) => Shaped::Over(merged(s)),
        Shaped::Rewrite(t) => Shaped::Recast(t, mine),
        Shaped::Recast(t, s) => Shaped::Recast(t, merged(s)),
        Shaped::Each(t) => Shaped::Each(t),
    }
}

/// 数だけの頼み `names`: 重ねる相手に選べる名前（番号・刻みの数列、関数、数の定義、歩み）
pub(super) fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    if args != "names" {
        return Err("内部エラー: 誤差の図の頼みの形が合っていません".into());
    }
    let list: Vec<String> = family::partners(row).iter().map(|n| crate::scene::text(n)).collect();
    Ok(Answer { head: format!("{{\"names\":[{}]}}", list.join(",")), data: Vec::new() })
}

// ---------------------------------------------------------------------------
// 1 本の線
// ---------------------------------------------------------------------------

/// 調べた近似 1 つ
struct Curve {
    name: String,
    by: By,
    truth: Truth,
    samples: Vec<Sample>,
    errors: Vec<f64>,
    levels: Vec<Level>,
    /// 当てはめに使った点と、直線に見えるか
    used: Vec<usize>,
    straight: bool,
    /// 縦だけ対数か
    semi: bool,
    fit: Option<Line>,
    pace: Pace,
    now: Option<f64>,
}

/// 誤差の大きさ（成分ごとの差の、ユークリッドの長さ）
fn distance(a: &[f64], b: &[f64]) -> f64 {
    match (a, b) {
        ([a], [b]) => (a - b).abs(),
        _ => a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt(),
    }
}

/// 当てはめる範囲（⚙ で選んでいれば）
fn chosen(row: &Row) -> Option<(f64, f64)> {
    let get = |k: &str| row.settings.text(k).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let (a, b) = (get("errLo")?, get("errHi")?);
    Some((a.min(b), a.max(b)))
}

impl Curve {
    fn of(row: &Row, x: &mut Expander, f: &Family) -> Result<Curve, String> {
        let samples = f.samples(row, x)?;
        let truth = truth::of(row, x, f, &samples)?;
        let dims = truth.at.len();
        if samples.iter().any(|s| s.at.as_ref().is_some_and(|v| v.len() != dims)) {
            let n = samples.iter().find_map(|s| s.at.as_ref()).map_or(1, Vec::len);
            return Err(format!("近似は {n} 成分ですが、本当の値は {dims} 成分です"));
        }
        let errors: Vec<f64> = samples.iter().map(|s| s.at.as_ref().map_or(f64::NAN, |v| distance(v, &truth.at))).collect();
        let noise: Vec<f64> = samples.iter().map(|s| s.noise + truth.loose).collect();
        let mut out = Curve {
            name: f.name.clone(),
            by: f.by.clone(),
            levels: levels(&errors, &noise),
            truth,
            errors,
            samples,
            used: Vec::new(),
            straight: false,
            semi: false,
            fit: None,
            pace: Pace::Unclear,
            now: f.now,
        };
        out.fit(row, &noise);
        Ok(out)
    }

    /// 横の目盛りの上の位置
    fn across(&self, semi: bool) -> Vec<f64> {
        self.samples.iter().map(|s| if semi { s.x } else { s.x.log10() }).collect()
    }

    fn fit(&mut self, row: &Row, noise: &[f64]) {
        // 番号 0 の点は、横の対数に描けない
        let usable = |semi: bool| -> Vec<Level> {
            self.levels.iter().zip(&self.samples).map(|(l, s)| if !semi && s.x <= 0.0 && *l == Level::Clean { Level::Missing } else { *l }).collect()
        };
        let own = chosen(row);
        let ways = |semi: bool| {
            let (xs, ls) = (self.across(semi), usable(semi));
            let (used, straight) = match own {
                Some((a, b)) => {
                    let near = 1.0 + 1e-9;
                    let used: Vec<usize> = (0..xs.len()).filter(|&k| ls[k] == Level::Clean && self.samples[k].x * near >= a && self.samples[k].x <= b * near).collect();
                    (used, true)
                }
                None => window(&xs, &self.errors, noise, &ls),
            };
            let (px, py): (Vec<f64>, Vec<f64>) = used.iter().map(|&k| (xs[k], self.errors[k].log10())).unzip();
            let fit = line(&px, &py);
            // 自動で選んだ範囲が、使える点のほんの一部なら、全体としては直線でない
            let clean = ls.iter().filter(|l| **l == Level::Clean).count();
            let straight = straight && fit.is_some_and(|f| f.bend <= 0.1) && (own.is_some() || 5 * used.len() >= clean);
            (used, straight, fit)
        };
        let walk = matches!(self.by, By::Walk);
        let semi = match (row.settings.text("errAxes"), &self.by) {
            (_, By::Step(_)) | (Some("log"), _) => false,
            (Some("semi"), _) => true,
            // 番号: 1 歩ごとに同じ倍率か、番号のべきか、まっすぐに近いほう（歩みは、いつも縦だけ）
            _ => walk || {
                let clean: Vec<usize> = (0..self.errors.len()).filter(|&k| usable(false)[k] == Level::Clean).collect();
                let bend = |semi: bool| {
                    let xs = self.across(semi);
                    let (px, py): (Vec<f64>, Vec<f64>) = clean.iter().map(|&k| (xs[k], self.errors[k].log10())).unzip();
                    line(&px, &py).map_or(f64::INFINITY, |l| l.bend)
                };
                clean.len() >= 4 && bend(true) < bend(false)
            },
        };
        let (used, straight, fit) = ways(semi);
        // 続いた番号の、細かい側の区切りまでの列
        let inside = |k: usize| self.levels[k] == Level::Clean && (own.is_none() || used.contains(&k));
        let mut run: Vec<f64> = Vec::new();
        let mut best: Vec<f64> = Vec::new();
        for k in 0..self.samples.len() {
            if k > 0 && self.samples[k].x != self.samples[k - 1].x + 1.0 {
                run.clear();
            }
            if inside(k) { run.push(self.errors[k]) } else { run.clear() }
            if run.len() > best.len() {
                best.clone_from(&run);
            }
        }
        self.pace = if matches!(self.by, By::Step(_)) { Pace::Unclear } else { pace(&best) };
        (self.used, self.straight, self.semi, self.fit) = (used, straight, semi, fit);
    }

    /// 誤差が減るのをやめているか: いちばん細かい点と、番号が半分（刻みが 2 倍）より粗い点の誤差が、ほとんど同じ
    fn stuck(&self) -> bool {
        let clean: Vec<usize> = (0..self.errors.len()).filter(|&k| self.levels[k] == Level::Clean).collect();
        let Some(&end) = clean.last() else { return false };
        let coarser = |k: usize| if matches!(self.by, By::Step(_)) { self.samples[k].x >= 2.0 * self.samples[end].x } else { 2.0 * self.samples[k].x <= self.samples[end].x };
        let half = clean.iter().rposition(|&k| coarser(k));
        half.is_some_and(|h| h + 2 < clean.len() && clean[h..].iter().all(|&k| (self.errors[k] / self.errors[end] - 1.0).abs() < 0.02))
    }

    /// 細かいほど、傾きが急になっていくか（どのべきよりも速い近づき方）
    fn steepens(&self) -> bool {
        let xs = self.across(false);
        let slopes: Vec<f64> = self.used.windows(2).map(|w| ((self.errors[w[1]] / self.errors[w[0]]).log10() / (xs[w[1]] - xs[w[0]])).abs()).collect();
        let n = slopes.len();
        n >= 3 && slopes[n - 1] > 1.5 * slopes[0] && slopes[n - 1] >= slopes[n / 2] && slopes[n / 2] >= slopes[0]
    }

    /// 次数（刻みの何乗か。番号なら $1/n^p$ の p）
    fn order(&self) -> Option<f64> {
        self.fit.filter(|_| !self.semi).map(|f| if matches!(self.by, By::Step(_)) { f.slope } else { -f.slope })
    }

    /// 当てはめに使った範囲（横の値の小さい側・大きい側）
    fn range(&self) -> Option<(f64, f64)> {
        let xs: Vec<f64> = self.used.iter().map(|&k| self.samples[k].x).collect();
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        (!xs.is_empty()).then(|| (lo, xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
    }

    fn range_text(&self) -> String {
        let Some((a, b)) = self.range() else { return String::new() };
        format!("{} = {}〜{} の {} 点", self.by.name(), short(a), short(b), self.used.len())
    }
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

/// 有効数字 3 桁の数（小さすぎる・大きすぎる数は 10 のべきで）
fn short(v: f64) -> String {
    if v == 0.0 || (1e-3..1e5).contains(&v.abs()) { super::signal::num_short(v) } else { crate::sci2(v).replace('-', "−") }
}

/// 番号の並び（続いた所はまとめる）
fn listed(xs: &[f64]) -> String {
    let mut parts: Vec<String> = xs.iter().take(5).map(|v| short(*v)).collect();
    if xs.len() > 5 {
        parts.push("…".into());
    }
    parts.join(", ")
}

impl Curve {
    /// 傾き・比の文
    fn told(&self) -> Vec<String> {
        let mut out = Vec::new();
        let head = if self.name.is_empty() { String::new() } else { format!("{}: ", self.name) };
        let n = self.by.name();
        let clean = self.levels.iter().filter(|l| **l == Level::Clean).count();
        if self.used.len() < 2 {
            let why = if self.levels.iter().all(|l| *l == Level::Zero) {
                "調べた全部の点で、誤差がちょうど 0 です"
            } else if clean == 0 {
                "丸めより大きい誤差の点がないので、次数を決められません"
            } else {
                "使える点が 2 つより少ないので、次数を決められません"
            };
            return vec![format!("{head}{why}")];
        }
        let range = self.range_text();
        match (self.semi, self.fit) {
            (false, Some(f)) => {
                let p = self.order().unwrap_or(f64::NAN);
                if self.stuck() {
                    out.push(self.stopped(&head));
                    return out;
                } else if p < 0.0 {
                    out.push(format!("{head}誤差が小さくなっていません（傾き {}。{range}）", super::signal::num_short(p)));
                } else {
                    let (c, power) = (short(10f64.powf(f.base)), super::signal::num_short(p));
                    let n = if n.contains(' ') { format!("({n})") } else { n };
                    let power = if power == "1" { n } else { format!("{n}^{power}") };
                    let form = if matches!(self.by, By::Step(_)) { format!("{c}·{power}") } else { format!("{c}/{power}") };
                    out.push(format!("{head}次数 p ≈ {}（誤差 ≈ {form}。{range}に当てはめ）", two(p)));
                }
                if self.used.len() == 2 {
                    out.push(format!("{head}使える点が 2 つだけなので、次数は目安です"));
                } else if !self.straight && self.steepens() {
                    out.push(format!("{head}細かくするほど傾きが急になっています（どの次数よりも速く近づいているのかもしれません）"));
                } else if !self.straight {
                    out.push(format!("{head}点が一直線に並んでいないので、次数はこの範囲だけの目安です"));
                }
            }
            _ => {
                if self.stuck() {
                    out.push(self.stopped(&head));
                    return out;
                }
                out.push(format!("{head}{}", self.paced()));
            }
        }
        // 番号の両対数でも、1 歩ごとの比がはっきりしていれば書く
        if !self.semi && matches!(self.pace, Pace::Ratio(_) | Pace::Power { .. }) {
            out.push(format!("{head}{}", self.paced()));
        }
        out
    }

    fn stopped(&self, head: &str) -> String {
        let end = self.levels.iter().rposition(|l| *l == Level::Clean).unwrap_or(0);
        format!("{head}誤差が {} ほどのまま変わりません（{} = {} まで調べました）。近似が近づく先と本当の値が違うかもしれません", short(self.errors[end]), self.by.name(), short(self.samples[end].x))
    }

    /// 1 歩ごとの比から見た速さ（言い切らず、調べた範囲を書く）
    fn paced(&self) -> String {
        let n = self.by.name();
        let xs: Vec<f64> = (0..self.samples.len()).filter(|&k| self.levels[k] == Level::Clean).map(|k| self.samples[k].x).collect();
        let seen = match (xs.first(), xs.last()) {
            (Some(a), Some(b)) => format!("{n} = {}〜{} を調べた範囲", short(*a), short(*b)),
            _ => "調べた範囲".into(),
        };
        match self.pace {
            Pace::Ratio(r) => format!("1 次の収束に見えます: 誤差は 1 歩ごとにおよそ {} 倍（{seen}）", super::signal::num_short(r)),
            Pace::Power { order, constant } => {
                format!("{} 次の収束に見えます: 次の誤差 ≈ {} ×（今の誤差）^{}（比の対数から p ≈ {}。{seen}）", whole(order), short(constant), whole(order), two(order))
            }
            Pace::Faster => format!("1 次より速く小さくなっています（次の誤差 ÷ 今の誤差 が 0 へ向かう。{seen}）"),
            Pace::Slower => format!("1 次の収束より遅く見えます（次の誤差 ÷ 今の誤差 が 1 へ向かう。{seen}）。両対数にすると、番号の何乗かが読めます"),
            Pace::Unclear => match self.fit.filter(|_| self.semi && self.straight) {
                Some(f) => format!("誤差は、{n} が 1 増えるごとにおよそ {} 倍（{}に当てはめ）", super::signal::num_short(10f64.powf(f.slope)), self.range_text()),
                None => format!("1 歩ごとの比がそろわないので、収束の速さは決められません（{seen}）"),
            },
        }
    }

    /// 丸めの底・ちょうど 0 の点の文
    fn below(&self) -> Vec<String> {
        let head = if self.name.is_empty() { String::new() } else { format!("{}: ", self.name) };
        let n = self.by.name();
        let at = |want: &[Level]| -> Vec<f64> { (0..self.samples.len()).filter(|&k| want.contains(&self.levels[k])).map(|k| self.samples[k].x).collect() };
        let mut out = Vec::new();
        let floor = at(&[Level::Floor, Level::Growing]);
        if !floor.is_empty() {
            // いちばん粗い側の、丸めに当たった点
            let from = short(floor[0]);
            let side = if matches!(self.by, By::Step(_)) { "≤" } else { "≥" };
            let grown = at(&[Level::Growing]);
            let more = match grown.first() {
                Some(g) if matches!(self.by, By::Step(_)) => format!("。{n} を {} より小さくすると、丸めの影響が増えていきます", short(*g)),
                Some(_) => "。細かくするほど、丸めの影響が増えていきます".into(),
                None => String::new(),
            };
            let what = if self.truth.loose > self.samples.iter().map(|s| s.noise).fold(0.0, f64::max) { "計算の丸めか、本当の値の計算の誤差" } else { "倍精度の丸めの大きさ" };
            out.push(format!("{head}{n} {side} {from} の {} 点は{what}に当たっています（次数に数えません）{more}", floor.len()));
        }
        let zero = at(&[Level::Zero]);
        if !zero.is_empty() && zero.len() < self.samples.len() {
            out.push(format!("{head}誤差がちょうど 0 の点が {} 個あります（対数の図には描けません。{n} = {}）", zero.len(), listed(&zero)));
        }
        out
    }
}

/// 小数 2 桁
fn two(v: f64) -> String {
    format!("{v:.2}").replace('-', "−")
}

/// 整数に近ければ整数、そうでなければ小数 1 桁
fn whole(v: f64) -> String {
    if (v - v.round()).abs() <= 0.1 * v { format!("{}", v.round()) } else { format!("{v:.1}") }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

fn picture(row: &Row) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let x = &mut x;
    let mut s = Scene::default();
    let mut families = family::read(row, x, row.source, None)?;
    // 積分の近似の決まりごとの線
    families = family::ruled(row, families);
    let Some(first) = families.first() else { return Err("比べる近似がありません".into()) };
    let by = first.by.clone();
    for name in row.settings.text("errWith").unwrap_or("").split(',').map(str::trim).filter(|n| !n.is_empty()) {
        match family::partner(row, x, name, &by) {
            Ok(more) => families.extend(more),
            Err(e) => s.note(format!("{name} は重ねられません: {e}")),
        }
    }
    let many = families.len() > 1;
    let mut curves: Vec<Curve> = Vec::new();
    for (k, f) in families.iter().enumerate() {
        match Curve::of(row, x, f) {
            Ok(c) => curves.push(c),
            Err(e) if k == 0 && !many => return Err(e),
            Err(e) => s.note(format!("{}: {e}", if f.name.is_empty() { "この行" } else { &f.name })),
        }
    }
    let Some(main) = curves.first() else { return Err("描ける誤差がありません".into()) };
    // 目盛りは 1 つ: 初めの線に合わせて、ほかの線も同じ目盛りで当てはめる
    let semi = main.semi;
    if !many {
        curves[0].name.clear();
    }
    let forced = super::Settings::parse(&format!("{}\nerrAxes={}", row.settings.text, if semi { "semi" } else { "log" }));
    for c in curves.iter_mut().skip(1).filter(|c| c.semi != semi) {
        let noise: Vec<f64> = c.samples.iter().map(|s| s.noise + c.truth.loose).collect();
        let own = Row { settings: &forced, ..*row };
        c.fit(&own, &noise);
    }
    for c in &curves {
        c.told().into_iter().for_each(|t| s.note(t));
    }
    // 本当の値（全部の線で同じなら 1 回だけ）
    let texts: Vec<String> = curves.iter().map(|c| c.truth.text()).collect();
    if texts.iter().all(|t| *t == texts[0]) {
        s.note(texts[0].clone());
    } else {
        curves.iter().zip(&texts).for_each(|(c, t)| s.note(format!("{}: {t}", c.name)));
    }
    for c in &curves {
        c.below().into_iter().for_each(|t| s.note(t));
    }
    if chosen(row).is_none() && curves.iter().any(|c| c.fit.is_some() && c.used.len() >= 3) {
        s.note("当てはめる範囲は自動です（丸めから離れた点の、いちばん細かい側から、一直線に並ぶかぎり広げます）。図の端のつまみで選び直せます");
    }
    s.errors = Some(plot(row, &curves, semi));
    Ok(s)
}

fn plot(row: &Row, curves: &[Curve], semi: bool) -> ErrorPlot {
    let main = &curves[0];
    let guides = row.settings.text("errGuides").unwrap_or("").split(',').filter_map(|t| t.trim().parse::<f64>().ok()).filter(|p| p.is_finite() && *p > 0.0).collect();
    ErrorPlot {
        across: main.by.name(),
        step: matches!(main.by, By::Step(_)),
        semi,
        own: chosen(row).is_some(),
        range: chosen(row).or_else(|| main.range()),
        now: main.now.filter(|v| v.is_finite()),
        truth: main.truth.at.clone(),
        guides,
        curves: curves
            .iter()
            .map(|c| ErrorCurve {
                name: c.name.clone(),
                xs: c.samples.iter().map(|s| s.x).collect(),
                logs: c.errors.iter().map(|e| if *e > 0.0 { e.log10() } else { f64::NAN }).collect(),
                levels: c
                    .levels
                    .iter()
                    .enumerate()
                    .map(|(k, l)| match l {
                        Level::Clean if c.used.contains(&k) => 1,
                        Level::Clean => 0,
                        Level::Floor => 2,
                        Level::Growing => 3,
                        Level::Zero | Level::Missing => 4,
                    })
                    .collect(),
                range: c.range(),
                fit: c.fit.filter(|_| !c.semi || c.straight).map(|f| (f.slope, f.base)),
                order: c.order(),
            })
            .collect(),
    }
}
