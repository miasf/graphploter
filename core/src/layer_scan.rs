//! 隠れた座標 k の値だけを替えて、同じ行の $F$ を何度も作るところ（等値面を何枚も重ねる図の、範囲決め。`docs/perf/frames.md`）。
//!
//! 前は、1 つの値ごとに行を初めから読み直していた（160 刻みで、1 コマの 6 割）。行の読み方は k の値によらないので、読んで展開した式を
//! 取っておき、値を入れて命令の列にする所だけをくり返す。どの行でもそうできるとは限らないので、初めの 1 つの値で、
//! 読み直した $F$ と値のビットまで同じかを確かめ、違えば今までどおり読み直す。

use crate::equation::{compile_chains, compile_with, Plot, Space};
use crate::eval::{Params, Program};
use crate::parser::Chain;

pub(crate) struct Layers<'a> {
    source: &'a str,
    params: &'a Params,
    space: Space,
    k: usize,
    /// 読んで展開した式（`None` はまだ・`Some(None)` は使えない）
    read: Option<Option<Vec<Chain>>>,
}

fn implicit(p: Result<Plot, String>) -> Option<Program> {
    match p.ok()? {
        Plot::Implicit { prog, .. } => Some(prog),
        _ => None,
    }
}

impl<'a> Layers<'a> {
    pub(crate) fn new(source: &'a str, params: &'a Params, space: &Space, k: usize) -> Layers<'a> {
        Layers { source, params, space: space.clone(), k, read: None }
    }

    /// 座標 k を `w` にしたときの、点 `cols` での $F$ の値。陰関数として描けなければ None
    pub(crate) fn values(&mut self, w: f64, cols: [&[f64]; 3]) -> Option<Vec<f64>> {
        self.space.slice[self.k] = w;
        let at = |p: &Program| {
            let mut out = vec![0.0; cols[0].len()];
            p.eval_batch_real(&cols, &mut out);
            out
        };
        if let Some(Some(chains)) = &self.read {
            return implicit(compile_chains(chains.clone(), self.params, &self.space)).map(|p| at(&p));
        }
        let whole = at(&implicit(compile_with(self.source, self.params, &self.space))?);
        if self.read.is_none() {
            let chains = crate::equation::one_equation(self.source, self.params);
            let same = |c: &Vec<Chain>| {
                implicit(compile_chains(c.clone(), self.params, &self.space)).is_some_and(|p| at(&p).iter().zip(&whole).all(|(a, b)| a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan()))
            };
            self.read = Some(chains.filter(same));
        }
        Some(whole)
    }
}

/// `0..=steps` のうち `there` が真の、初めと終わりの番号。真が無ければ `Some(None)`、`there` が None（読めない値）なら None。
/// 両端から調べて、初めて真になった所で止める（間は調べない）
pub(crate) fn span(steps: usize, mut there: impl FnMut(usize) -> Option<bool>) -> Option<Option<(usize, usize)>> {
    let mut lo = 0;
    while !there(lo)? {
        if lo == steps {
            return Some(None);
        }
        lo += 1;
    }
    let mut hi = steps;
    while hi > lo && !there(hi)? {
        hi -= 1;
    }
    Some(Some((lo, hi)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_and_last() {
        let of = |v: &'static [usize]| span(10, |i| Some(v.contains(&i)));
        assert_eq!(of(&[]), Some(None));
        assert_eq!(of(&[0]), Some(Some((0, 0))));
        assert_eq!(of(&[10]), Some(Some((10, 10))));
        assert_eq!(of(&[3, 7]), Some(Some((3, 7))));
        assert_eq!(of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), Some(Some((0, 10))));
        assert_eq!(span(4, |i| (i != 1).then_some(false)), None);
    }

    #[test]
    fn same_values_as_reading_the_row_again() {
        let params = Params::new();
        let cols: [Vec<f64>; 3] = std::array::from_fn(|a| (0..200).map(|q| (f64::from(q) * (0.37 + 0.21 * a as f64)).sin() * 2.0).collect());
        let cols = cols.each_ref().map(Vec::as_slice);
        for (source, turned) in [("w=x^(2)+y^(2)+z^(2)", false), ("w=x^(2)+y^(2)+z^(2)", true), ("x^(2)+y^(2)+z^(2)+w^(2)=4", true), ("x y+z w= sin (x w)", false), ("z=x^(2)-w y", true)] {
            let mut space = Space::basic(4, [0, 1, 2], vec![0.0; 4]);
            if turned {
                space.rotation = vec![0.0, 0.0, 0.3, 0.0, 0.5, 0.0];
            }
            let mut layers = Layers::new(source, &params, &space, 3);
            for w in [-1.5, 0.0, 0.25, 2.0] {
                let got = layers.values(w, cols);
                space.slice[3] = w;
                let want = implicit(compile_with(source, &params, &space)).map(|p| {
                    let mut out = vec![0.0; 200];
                    p.eval_batch_real(&cols, &mut out);
                    out
                });
                assert_eq!(got.map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()), want.map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()), "{source} w={w}");
            }
        }
    }
}
