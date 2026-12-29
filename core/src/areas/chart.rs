//! 図の中に置く棒の表（座標面ごとの成分・寄与と、その 2 乗の和の平方根か合計）。形と違って、世界を回しても画面の同じ所に立つ。
//!
//! 棒の欄（上から下まで）をたたくと、番号を ⚙ の鍵に書き込む。棒の数・字の数は、値が変わっても同じ

use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::views::Row;

/// 名前と値を、図の中に全部書く棒の数（4 次元の 6 本まで）。これより多いと字が重なるので、選んだ 1 本だけ（ほかは、たたくと出る）
const LABELS: usize = 6;
/// 行の文に、名前と値を全部書く棒の数
pub(crate) const WRITTEN: usize = 15;

/// 棒 1 本
pub(crate) struct Column {
    /// 影の名前（$e_1\wedge e_3$・`xz`）
    pub name: String,
    /// 値の字
    pub text: String,
    pub value: f64,
    /// 枠だけの棒の高さ（別の読み方での値）と、たたいたときに出す説明。無ければ出さない
    pub outline: Option<(f64, String)>,
}

/// 表 1 枚
pub(crate) struct Chart<'a> {
    pub columns: &'a [Column],
    /// 終わりの 1 本（大きさ・合計）の名前と値の字・値
    pub total: (&'a str, &'a str, f64),
    pub picked: usize,
    /// たたいた番号を書く鍵と、縦の目盛りを覚える鍵
    pub pick: &'a str,
    pub keep: &'a str,
    /// 負の値があるか（あれば、0 は真ん中の高さ）
    pub signed: bool,
    /// 塗った棒（正・負）と、枠の棒の、凡例の名前（空なら凡例に出さない）
    pub names: [&'a str; 3],
}

/// 表の置き場所: 左下の点と、横・縦の向き
struct Place {
    corner: P3,
    right: P3,
    up: P3,
}

impl Place {
    /// 2D では右側に、3D では奥の壁の上半分に立てる（形は原点から張るので、下半分は形に隠れる）
    fn new(row: &Row) -> Place {
        let v = row.view;
        // 2D では、計算する範囲は見えている範囲の 1.5 倍で、真ん中は同じ（web の flatView.ts）
        let seen = if row.flat { 1.5 } else { 1.0 };
        let [w, h] = [(v[1] - v[0]) / seen, (v[3] - v[2]) / seen];
        if row.flat {
            let mid = [0.5 * (v[0] + v[1]), 0.5 * (v[2] + v[3])];
            return Place { corner: [mid[0] + 0.04 * w, mid[1] - 0.38 * h, 0.0], right: [0.42 * w, 0.0, 0.0], up: [0.0, 0.76 * h, 0.0] };
        }
        let tall = v[5] - v[4];
        Place { corner: [v[0] + 0.04 * w, v[3] - 0.01 * h, v[4] + 0.6 * tall], right: [0.92 * w, 0.0, 0.0], up: [0.0, 0.0, 0.4 * tall] }
    }

    /// 表の中の点（横・縦とも 0〜1）
    fn at(&self, x: f64, y: f64) -> P3 {
        [0, 1, 2].map(|k| self.corner[k] + x * self.right[k] + y * self.up[k])
    }

    fn corners(&self, x: [f64; 2], y: [f64; 2]) -> [P3; 4] {
        [self.at(x[0], y[0]), self.at(x[1], y[0]), self.at(x[1], y[1]), self.at(x[0], y[1])]
    }

    fn quad(&self, x: [f64; 2], y: [f64; 2]) -> [P3; 6] {
        let c = self.corners(x, y);
        [c[0], c[1], c[2], c[0], c[2], c[3]]
    }

    fn frame(&self, x: [f64; 2], y: [f64; 2]) -> [P3; 6] {
        let c = self.corners(x, y);
        [c[0], c[1], c[2], c[3], c[0], BREAK]
    }
}

/// 1・2・5 × 10ᵏ の、`v` 以上でいちばん小さい数
fn round_up(v: f64) -> f64 {
    if !(v > 0.0 && v.is_finite()) {
        return 1.0;
    }
    let ten = 10f64.powf(v.log10().floor());
    ten * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * ten >= v * (1.0 - 1e-9)).unwrap_or(10.0)
}

pub(crate) fn draw(row: &Row, chart: &Chart, out: &mut Scene) {
    let count = chart.columns.len();
    let place = Place::new(row);
    // 縦の目盛りは、初めに描いたときの値で決めて行に覚えさせる（動かしている間に、棒の縮尺が変わらない）
    let top = round_up(1.02 * chart.total.2);
    if row.settings.text(chart.keep).is_none() {
        out.keep.push((chart.keep.into(), format!("{top}")));
    }
    let top = row.settings.number(chart.keep, top).abs().max(1e-12);
    let (zero, reach) = if chart.signed { (0.5, 0.46) } else { (0.04, 0.92) };
    let level = |v: f64| zero + reach * (v / top).clamp(if chart.signed { -1.0 } else { 0.0 }, 1.0);
    // 終わりの 1 本の前は、少し空ける
    let step = 1.0 / (count as f64 + 1.6);
    let slot = |k: usize| {
        let x = if k == count { k as f64 + 0.6 } else { k as f64 };
        [step * (x + 0.12), step * (x + 0.88)]
    };
    let from_zero = |v: f64| { let y = level(v); [y.min(zero), y.max(zero)] };
    // たたく所: 棒 1 本ごとの、上から下までの欄
    let mut backs = Layer::new(Role::Faint, &(0..count).flat_map(|k| place.quad(slot(k), [0.02, 0.98])).collect::<Vec<_>>());
    backs.pieces = (0..count).map(|k| 6 * k as u32).collect();
    backs.tags = chart.columns.iter().map(|c| match &c.outline {
        Some((_, t)) => format!("{} {}（{t}）", c.text, c.name),
        None => format!("{} {}", c.text, c.name),
    }).collect();
    backs.pick = chart.pick.into();
    out.fill(backs);
    for (role, sign, name) in [(Role::Main, 1.0, chart.names[0]), (Role::Warn, -1.0, chart.names[1])] {
        if sign > 0.0 || chart.signed {
            let points: Vec<P3> = chart.columns.iter().enumerate().flat_map(|(k, c)| place.quad(slot(k), if c.value * sign > 0.0 { from_zero(c.value) } else { [zero, zero] })).collect();
            out.fill(Layer::new(role, &points).named(name));
        }
    }
    out.fill(Layer::new(Role::Result, &place.quad(slot(count), from_zero(chart.total.2))));
    out.line(Layer::new(Role::Aux, &[place.at(0.0, zero), place.at(1.0, zero), BREAK]));
    if chart.columns.iter().any(|c| c.outline.is_some()) {
        let points: Vec<P3> = chart.columns.iter().enumerate().flat_map(|(k, c)| place.frame(slot(k), from_zero(c.outline.as_ref().map_or(0.0, |o| o.0)))).collect();
        out.line(Layer::new(Role::Aux, &points).named(chart.names[2]));
    }
    out.line(Layer::new(Role::Result, &place.frame(slot(chart.picked.min(count.saturating_sub(1))), [0.02, 0.98])));
    // 斜めから見ても隣の字と重ならないように、棒が多ければ 3 段にずらす
    let low = |k: usize| if count > 4 && k < count { -0.06 - 0.13 * (k % 3) as f64 } else { -0.06 };
    let middle = |k: usize| place.at(0.5 * (slot(k)[0] + slot(k)[1]), low(k));
    for (k, c) in chart.columns.iter().enumerate().filter(|(k, _)| count <= LABELS || *k == chart.picked) {
        out.labels.push(Label { at: middle(k), text: format!("{} {}", c.text, c.name), role: Role::Main });
    }
    out.labels.push(Label { at: middle(count), text: format!("{} {}", chart.total.0, chart.total.1), role: Role::Result });
}
