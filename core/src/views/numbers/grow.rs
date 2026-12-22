//! 詰まった集合の点を、分母・係数の上限 1, 2, …, N の順に増やす ▶（文書 27 の NQ5）。詰まる集合の行・詰まった商・有理数の像が使う。

use crate::scene::{Frames, Layer, Part, Scene, Target, Track, BREAK, P3};

/// ▶ のコマの数（これより上限が大きいときは、間を飛ばす）
const STEPS: i64 = 60;

/// 点の層 1 つ: 見た目と、（初めて出る上限, 場所）
pub(crate) struct Grown {
    pub layer: Layer,
    pub points: Vec<(i64, P3)>,
}

/// 層を絵に入れて、上限 `upto` までのコマを付ける。`small` なら、点が少なくても小さい印にする（詰まって並ぶとき）
pub(crate) fn finish(s: &mut Scene, list: Vec<Grown>, upto: i64, unit: &str, small: bool) {
    let times: Vec<i64> = if upto <= STEPS {
        (1..=upto).collect()
    } else {
        (1..=STEPS).map(|k| (k as f64 / STEPS as f64 * upto as f64).round() as i64).collect()
    };
    let mut tracks = Vec::new();
    for mut g in list {
        g.points.sort_by_key(|p| p.0);
        let mut at: Vec<P3> = g.points.iter().map(|p| p.1).collect();
        if small {
            // 画面は、点の数の多い層だけを小さい印にする
            at.resize(at.len().max(super::CLOUD), BREAK);
        }
        let k = s.point(Layer { points: at.concat(), ..g.layer });
        let data = times.iter().flat_map(|t| [0.0, g.points.partition_point(|p| p.0 <= *t) as f64]).collect();
        tracks.push(Track { target: Target::Points(k), part: Part::Shown, data });
    }
    if times.len() > 1 {
        let texts = times.iter().map(|t| format!("{unit} {t} まで")).collect();
        s.frames = Some(Frames { name: format!("{unit}の上限"), at: times.len() - 1, times: times.iter().map(|t| *t as f64).collect(), tracks, texts });
    }
}
