//! 像の重なりの枚数: 領域 $D$ の像の点ごとに、戻る点の数を色の段で塗る（計算は [`super::super::map_checks`]。写した先の小窓と同じ数え方）。
//!
//! - 色は**異なる点の数**。臨界点の像では、重なって 1 つになる点があるので、異なる点の数と、重複度を足した数を分けて言う（$z^2$ の 0 は 1 点・重複度を込めてで 2）
//! - 領域の縁の像と、折り目（$\det Df=0$ となり、向きが逆になる境目）の像を別の線で。どちらも、像の本当の縁になっている所を太く
//! - 極が領域にあれば、見えている範囲に写る所だけを数える。値の無い所のまわりを調べきれなければ、数を言わない

use super::super::image_pane::PlaneMap;
use super::super::map_checks::{self, Asked, Back};
use super::{complex, figure, grips, knobs, placed, put, setting, Plane, Row, P};
use crate::scene::{InputPoint, Label, Role, Scene, Write};

/// 説明の行の数
pub const NOTES: usize = 6;
/// 文に書く臨界点の数
const SHOWN: usize = 3;

pub fn scene(row: &Row, map: &PlaneMap, set: &str) -> Result<Scene, String> {
    let view = [row.view[0], row.view[1], row.view[2], row.view[3]];
    let asked = |about: P| -> Result<_, String> {
        super::with_row(row, row.source, |r| {
            // 領域は、見えている範囲でなく、その領域の大きさで読む（画面を動かしても数が変わらない）。果てしない領域だけ、見えている範囲で切る
            let text = if set.is_empty() { String::new() } else { map_checks::measures::set_text(set) };
            let area = if set.is_empty() { view } else { map_checks::measures::bounds(r, &text).map_or(view, |b| map_checks::roomy(&b)) };
            map_checks::check(r, map, Asked { ranges: "", source: &text, area: &area, about, window: Some(view) })
        })
    };
    // 数える点の既定: 領域の中の 1 点の像（1 度決めたら覚える）
    let mut keep = Vec::new();
    let about = match (row.settings.text("cmu"), row.settings.text("cmv")) {
        (None, None) => {
            let c = asked([0.0; 2])?;
            let p = c.some_image(view).map(|v| {
                let step = super::round(0.01 * super::width(row));
                (v / step).round() * step
            });
            keep = vec![("cmu".to_string(), figure(p[0], 0.0).replace('−', "-")), ("cmv".to_string(), figure(p[1], 0.0).replace('−', "-"))];
            [0, 1].map(|k| keep[k].1.parse().unwrap_or(p[k]))
        }
        _ => [setting(row, "cmu", 0.0), setting(row, "cmv", 0.0)],
    };
    let c = asked(about)?;
    let shown = if set.is_empty() { "見えている範囲".to_string() } else { crate::expand::screen_name(set.trim()) };
    let title = if set.is_empty() || set.contains('⦃') { "重なりの枚数（像の点へ戻る点の数）".to_string() } else { format!("重なりの枚数（{shown} の像の点へ戻る点の数）") };
    let mut s = Scene::new(title);
    let (image, from) = (map_checks::image(&c, false), map_checks::origin(&c));
    s.fills.extend(image.fills.into_iter().map(|l| placed(row, Plane::To, l)));
    s.lines.extend(image.lines.into_iter().map(|l| placed(row, Plane::To, l)));
    s.points.extend(from.points.into_iter().filter(|l| l.name.starts_with("戻る点")).map(|l| placed(row, Plane::From, l)));
    s.points.extend(image.points.into_iter().map(|mut l| {
        l.name = "数える点 w（つかめる）".into();
        placed(row, Plane::To, l)
    }));
    s.labels.push(Label { at: put(row, Plane::To, about), text: "w".into(), role: Role::Result });
    let write = grips(row, Plane::To, ["cmu", "cmv"]);
    if write.iter().any(|w| *w != Write::None) {
        s.handles.push(InputPoint { at: put(row, Plane::To, about), write, within: None });
    }
    s.keep = keep;
    s.knobs = knobs(&[("cmu", about[0]), ("cmv", about[1])]);
    let mut n = c.notes.clone();
    n.truncate(4);
    n[3] = n[3].replacen("点 (", "w = (", 1);
    n.insert(1, critical(&c, map));
    n.push("色は異なる点の数。重複度を込めた個数は、異なる点ごとの重複度（1 つに重なった数）を足したものです".into());
    s.notes = n;
    debug_assert_eq!(s.notes.len(), NOTES);
    Ok(s)
}

/// 臨界点（向きの変わらない $\det Df=0$ の点）の像での数え方
fn critical(c: &map_checks::Checked, map: &PlaneMap) -> String {
    if c.flat {
        return "臨界点: どの点も det Df = 0 です".into();
    }
    let list = c.critical(map);
    let fold = if c.folds.is_empty() { "" } else { "。ほかに、向きが逆になる境目の曲線があります" };
    if list.is_empty() {
        return format!("臨界点（向きを変えずに det Df = 0 になる点）: 見つかりません（数値による探索）{fold}");
    }
    let words: Vec<String> = list
        .iter()
        .take(SHOWN)
        .map(|(z, w, back)| {
            let count = match back {
                Back::Points(p) => {
                    let whole = p.iter().map(|r| r.multiplicity).sum::<Option<u32>>().map_or("決められません".to_string(), |m| m.to_string());
                    format!("異なる点 {} 個・重複度を込めてで {whole}", p.len())
                }
                Back::Many => "戻る点が線か面になって並びます".into(),
                Back::Unknown => "数は決められません".into(),
            };
            format!("z ≈ {} の像 {} では{count}", complex(*z), complex(*w))
        })
        .collect();
    let more = if list.len() > SHOWN { format!("（ほか {} 点）", list.len() - SHOWN) } else { String::new() };
    format!("臨界点（数値による探索）: {}{more}{fold}", words.join("、"))
}
