//! 2 枚の $m\times n$ の行列の束 $sA+B$ と、$2\times m\times n$ のテンソルの CP 階数。
//!
//! 断面 $A,B$ の張る空間は変えずに $A$ を $A+cB$ に取り替えて、$A$ の階数を束のふつうの階数（$s$ を文字のままにした階数）r にそろえる
//! （無限遠の固有値が無くなる）。そのとき、束の不変因子 $d_1\mid d_2\mid\dots\mid d_r$ のうち、**考えている体の上で、違う 1 次式の積に
//! ならないもの**の数を $\delta$ とすると、切り詰めたテンソル（どの軸の断面も 1 次独立）の CP 階数は
//! $$\sum(\varepsilon_i+1)+\sum(\eta_j+1)+N+\delta=m+n-r+\delta$$
//! （ヤ・ヤの定理。$\varepsilon_i,\eta_j$ はクロネッカーの標準形の細長い塊の大きさ、N は正方の塊の大きさ。
//! 細長い塊の数が $n-r$・$m-r$ なので、左の和は右の形にまとまる）。元の数の多い体（ℝ・ℂ）で成り立つ

use super::{Number, Over};
use crate::canonical::{self as canon, divrem, gcd, trim, Mat, Polys};

/// 束の不変因子（定数のものは除く。モニック、低い次数の係数から）とふつうの階数
#[derive(Debug, Clone)]
pub struct Pencil<E> {
    pub normal: usize,
    pub factors: Vec<Vec<E>>,
}

/// 束 $sA+B$ の不変因子。仕事を使い切ったら None
pub fn invariants<F: Number>(f: &F, a: &Mat<F::E>, b: &Mat<F::E>) -> Option<Pencil<F::E>> {
    let polys = Polys(f);
    // ふつうの階数は、どの c でも A + cB の階数以上。c を動かせば、有限個を除いて届く
    let bound = a.rows.min(a.cols) as i64;
    let mut best: Option<(usize, Mat<F::E>)> = None;
    for c in 0..=bound {
        let c = f.int(c);
        let m = Mat::new(a.rows, a.cols, a.a.iter().zip(&b.a).map(|(x, y)| f.add(x, &f.mul(&c, y))).collect());
        let r = canon::rank(f, &m);
        if best.as_ref().is_none_or(|b| r > b.0) {
            best = Some((r, m));
        }
        if f.stopped() {
            return None;
        }
    }
    let (normal, a) = best?;
    let m = Mat::new(a.rows, a.cols, a.a.iter().zip(&b.a).map(|(x, y)| trim(f, vec![y.clone(), x.clone()])).collect());
    let d = canon::smith(&polys, &m)?.diagonal();
    if f.stopped() {
        return None;
    }
    debug_assert_eq!(d.iter().filter(|p| !p.is_empty()).count(), normal);
    Some(Pencil { normal, factors: d.into_iter().filter(|p| p.len() > 1).collect() })
}

impl<E: Clone + PartialEq + std::fmt::Debug> Pencil<E> {
    /// 違う 1 次式の積にならない不変因子の数
    pub fn heavy<F: Number<E = E>>(&self, f: &F, over: Over) -> Option<usize> {
        self.factors.iter().try_fold(0, |n, p| {
            let splits = match over {
                Over::Complex => squarefree(f, p),
                Over::Real => squarefree(f, p) && real_roots(f, p)? + 1 == p.len(),
            };
            Some(n + usize::from(!splits))
        })
    }
}

pub fn derivative<F: Number>(f: &F, p: &[F::E]) -> Vec<F::E> {
    trim(f, p.iter().enumerate().skip(1).map(|(k, c)| f.mul(&f.int(k as i64), c)).collect())
}

/// 重なる根が無いか
pub fn squarefree<F: Number>(f: &F, p: &[F::E]) -> bool {
    gcd(f, p, &derivative(f, p)).len() <= 1
}

/// 違う実数の根の数（スツルムの列の、両端の符号の変わり目の差）。係数に実数でないものがあれば None
pub fn real_roots<F: Number>(f: &F, p: &[F::E]) -> Option<usize> {
    if p.len() <= 1 {
        return Some(0);
    }
    let mut list = vec![p.to_vec(), derivative(f, p)];
    while list[list.len() - 1].len() > 1 {
        let [a, b] = &list[list.len() - 2..] else { return None };
        let r = divrem(f, a, b).1;
        if r.is_empty() {
            break;
        }
        list.push(r.iter().map(|c| f.neg(c)).collect());
    }
    let changes = |far: i32| -> Option<usize> {
        let signs: Option<Vec<i32>> = list.iter().map(|q| Some(f.sign(&q[q.len() - 1])? * if far < 0 && q.len() % 2 == 0 { -1 } else { 1 })).collect();
        Some(signs?.windows(2).filter(|w| w[0] != w[1]).count())
    };
    Some(changes(-1)? - changes(1)?)
}

/// 重なる根を分けた因子 $(p_i,i)$: $p=c\prod p_i^i$、$p_i$ は重なりの無い多項式（ユンの方法）
pub fn multiplicities<F: Number>(f: &F, p: &[F::E]) -> Vec<(Vec<F::E>, usize)> {
    if p.len() <= 1 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut c = gcd(f, p, &derivative(f, p));
    let mut w = divrem(f, p, &c).0;
    let mut i = 1;
    while w.len() > 1 && !f.stopped() {
        let y = gcd(f, &w, &c);
        let z = divrem(f, &w, &y).0;
        if z.len() > 1 {
            out.push((canon::monic(f, &z), i));
        }
        c = divrem(f, &c, &y).0;
        w = y;
        i += 1;
    }
    out
}
