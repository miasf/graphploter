//! 霧と、色で読む体積の図（値の格子）を、式で決めた表示範囲（[`Region`]）の形で切る。
//!
//! 形の外の格子点では、式を計算しないで「値が無い」（NaN）にする。値の有無の境目の本当の位置は、今ある縁の距離の格子
//! （`edge_distance`・`region_distance`）がそのまま表すので、描画側は変えない。

use crate::clip_cap::Place;
use crate::clip_region::{current, note_cut, note_missed, Cols, Region};
use crate::equation::Space;
use crate::eval::Program;
use crate::mesh::Domain;
use num_complex::Complex64;
use std::rc::Rc;

/// 範囲と、格子の 3 座標との対応
pub(crate) struct Mask {
    region: Rc<Region>,
    place: Place,
}

impl Mask {
    /// 今の範囲。無ければ None。範囲の式が、範囲で重ねた隠れた座標を使うときは、点ごとに中か外かが決まらないので切らない（印を残す）
    pub fn of(space: &Space) -> Option<Mask> {
        let region = current()?;
        if region.used_coords.iter().any(|k| !space.axes.contains(k) && space.ranges.get(*k).copied().flatten().is_some()) {
            note_missed();
            return None;
        }
        note_cut();
        Some(Mask { region, place: Place { axes: space.axes, slice: space.slice.clone() } })
    }

    /// 点ごとの h（内側 ⇔ 0 以下）
    pub fn values(&self, q: &[&[f64]; 3]) -> Vec<f64> {
        let q: Cols = q.iter().map(|c| c.to_vec()).collect();
        self.region.values(&self.place.cols(&q, self.region.coords))
    }

    /// 範囲を含む箱（`dom` の中。格子の 1 マス分だけ広い）。範囲が無ければ `dom` のまま
    pub fn bounds(&self, dom: Domain, n: usize) -> Domain {
        let coords = self.region.coords.max(self.place.axes.iter().max().map_or(0, |a| a + 1));
        let end = |e: [f64; 3]| -> Vec<f64> { self.place.cols(&[vec![e[0]], vec![e[1]], vec![e[2]]], coords).iter().map(|c| c[0]).collect() };
        let Some(t) = self.region.tight_box(&end(dom.lo), &end(dom.hi)) else { return dom };
        let mut out = dom;
        for a in 0..3 {
            let k = self.place.axes[a];
            let step = (t.hi[k] - t.lo[k]) / (n - 3).max(1) as f64;
            out.lo[a] = (t.lo[k] - step).max(dom.lo[a]);
            out.hi[a] = (t.hi[k] + step).min(dom.hi[a]);
        }
        out
    }

    /// 格子の点で、範囲の外を NaN にした値。外の点では `f` を計算しない
    pub fn eval(&self, f: &Program, cols: &[Vec<f64>; 3]) -> Vec<Complex64> {
        let h = self.values(&[&cols[0], &cols[1], &cols[2]]);
        let live: Vec<usize> = (0..h.len()).filter(|&k| h[k] <= 0.0).collect();
        let pick = cols.each_ref().map(|c| live.iter().map(|&k| c[k]).collect::<Vec<f64>>());
        let mut some = vec![Complex64::new(0.0, 0.0); live.len()];
        if !live.is_empty() {
            f.eval_batch(&[&pick[0], &pick[1], &pick[2]], &mut some);
        }
        let mut out = vec![Complex64::new(f64::NAN, f64::NAN); h.len()];
        live.iter().zip(some).for_each(|(&k, v)| out[k] = v);
        out
    }
}

/// 立体の条件の距離の格子 `inside`（負が中身）に、範囲の縁までの距離 `edge` を重ねる（「かつ」。どちらかが定義されない所は外）
pub(crate) fn meet(inside: &mut [f32], edge: &[f32]) {
    for (a, b) in inside.iter_mut().zip(edge) {
        *a = if a.is_nan() || b.is_nan() { f32::NAN } else { a.max(*b) };
    }
}
