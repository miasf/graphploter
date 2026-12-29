//! 複素の時間と経路を動かして見る図（担当 xv4）。⚙ の `motion` か、式の下のボタン 1 つで入る。自分の行は持たない。
//!
//! | 行 | ボタン | 中身 |
//! |---|---|---|
//! | 微分方程式 $w'=w^2,\ w(0)=1$ | 複素の時間でたどる | [`time`] |
//! | スライダーで動く経路の上の積分 $\int_{\gamma_s}\frac{dz}z$ | 経路を動かして見る | [`path`] |
//! | $S=\operatorname{Re}(e^{-i\theta}\Phi(\zeta))$ | 長さを並べる | [`family`] |
//! | $\operatorname{Re}(e^{i\theta}\mathbf v)$ | 元のベクトルを残す | [`turn`] |
//!
//! どれも本体の図に描き、軸の変換は [`Row::place`]。説明の行の数は、動かしても変えない。
//! ボタンをどの行に出すかは `web/src/lib/views/motionRow.ts`（式の形だけで決める）

use super::{Row, Settings, Shaped, DEPTH};
use crate::scene::{Label, Scene};

mod family;
mod path;
mod time;
mod turn;

/// 重なって読めない札を、1 つにまとめる（画面の幅の 1/25 より近いもの）
fn spaced(labels: Vec<Label>, row: &Row) -> Vec<Label> {
    let near = (row.view[1] - row.view[0]).abs() / 25.0;
    let mut out: Vec<Label> = Vec::new();
    for l in labels {
        match out.iter_mut().find(|o| (0..3).map(|k| (o.at[k] - l.at[k]).powi(2)).sum::<f64>().sqrt() < near) {
            Some(o) if o.text.split('、').any(|t| t == l.text) => {}
            Some(o) => o.text += &format!("、{}", l.text),
            None => out.push(l),
        }
    }
    out
}

/// ⚙ で切った $t\in\mathbb C$ の行・図の中からもう一度読んだ行の、断りを外した文（ふつうの図では読み飛ばす）
pub(super) fn plain(source: &str, settings: &Settings) -> Option<String> {
    (time::declared(source) && (DEPTH.with(|d| d.get()) > 0 || !settings.on("motion", true))).then(|| time::plain(source))
}

/// $t\in\mathbb C$ と断った微分方程式の行は、ほかの機能より先に見る（断りを読めない機能が、誤りにしないように）
pub(super) fn first(row: &Row) -> (&'static str, Shaped) {
    if time::declared(row.source) { attach(row, "", Shaped::No) } else { ("", Shaped::No) }
}

pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    let plane = time::declared(row.source);
    if plane && feature == "motion" || DEPTH.with(|d| d.get()) > 0 || !row.settings.on("motion", plane) {
        return (feature, shaped);
    }
    if !row.draw {
        return if plane { ("motion", Shaped::Scene(Scene::new("複素の時間でたどった解"))) } else { (feature, shaped) };
    }
    // 解の式を確かめる計算などが、この行をもう一度読むことがある。その中では、この図を重ねない
    struct Inside;
    impl Drop for Inside {
        fn drop(&mut self) {
            DEPTH.with(|d| d.set(d.get() - 1));
        }
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    let _inside = Inside;
    let failed = |title: &str, why: String| {
        let mut s = Scene::new(title);
        s.problem = Some(why);
        s
    };
    let scene = crate::expand::isolated(|| {
        if time::reads(row) {
            return Some(Shaped::Scene(time::draw(row).unwrap_or_else(|why| failed("複素の時間でたどった解", why))));
        }
        if path::reads(row) {
            return Some(Shaped::Scene(path::draw(row).unwrap_or_else(|why| failed("経路を動かしたときの積分", why))));
        }
        if let Some(rotor) = family::read(row) {
            // 面そのものは、今までの道が描く
            return Some(Shaped::Over(family::draw(row, &rotor).unwrap_or_else(|why| {
                let mut s = Scene::default();
                s.note(format!("長さを並べられません: {why}"));
                s
            })));
        }
        let rotor = turn::body(row.source).and_then(|e| turn::split(&e, row))?;
        let v = turn::constants(&rotor.inner, row)?;
        Some(Shaped::Scene(turn::draw(row, &rotor, &v).unwrap_or_else(|why| failed("複素ベクトルを回した実部", why))))
    });
    match scene {
        Some(s) => ("motion", s),
        None => (feature, shaped),
    }
}
