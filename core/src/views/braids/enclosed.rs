//! 係数 $c$ の道が、どの特別な値のまわりを何周したか。
//!
//! 特別な値 $c^*$: 判別式 $\operatorname{disc}_zP(z,c)=0$（根が重なる）と、最高次の係数 $=0$（根が無限遠へ行く）。
//! 式が有理数の係数の多項式なら、判別式を係数の文字のまま計算し、因数に分けてから根を求める（重なった根も数え落とさない）。
//! 回った数は、道を「その値までの距離の半分より動かない」刻みに分けて、向きの変わりを足す

use super::track::{self, Part};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;
use crate::parser::Expr;
use num_complex::Complex64 as C;
use std::f64::consts::TAU;

/// 係数の文字のままの方程式と、その文字の道
#[derive(Debug, Clone)]
pub(super) struct Around {
    /// 画面に出す名前（c）
    pub name: String,
    /// 方程式（文字は `unknown` と `letter`）
    pub equation: Expr,
    pub unknown: String,
    pub letter: String,
    /// 道ごとの、1 次式 #p − c(t)
    pub paths: Vec<Part>,
}

/// 特別な値 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Special {
    pub at: C,
    /// 最高次の係数が 0（根が無限遠へ行く）か。偽なら根が重なる
    pub far: bool,
}

/// 特別な値の全部。係数が有理数の多項式でなければ None
pub(super) fn specials(a: &Around, params: &Params) -> Option<Vec<Special>> {
    let names = [a.unknown.clone(), a.letter.clone()];
    let odd = |(n, v): (&String, &C)| (v.im != 0.0 || !v.re.is_finite()) && a.equation.uses_var(n);
    if params.iter().any(odd) {
        return None;
    }
    let e = a.equation.substitute(&|v| params.get(v).map(|x| Expr::Num(x.re)));
    let (disc, lead) = crate::textbook::resultants::family(&e, &names, 0)?;
    let budget = Budget::new(2_000_000);
    let mut out: Vec<Special> = Vec::new();
    for (p, far) in [(lead, true), (disc, false)] {
        let p = single(&p)?;
        if p.is_zero() {
            return None;
        }
        let f = poly::factor(&p, &budget);
        if !f.complete {
            return None;
        }
        for (g, _) in f.factors.iter().filter(|(g, _)| g.deg() > 0) {
            let c: Vec<C> = g.0.iter().map(|c| C::new(c.to_f64().value(), 0.0)).collect();
            for at in track::roots(&c, None)? {
                // 丸めで付いた、小さすぎる実部・虚部
                let clean = |v: f64| if v.abs() < 1e-13 * at.norm() { 0.0 } else { v };
                let at = C::new(clean(at.re), clean(at.im));
                if !out.iter().any(|s| (s.at - at).norm() <= 1e-9 * (1.0 + at.norm())) {
                    out.push(Special { at, far });
                }
            }
        }
    }
    out.sort_by(|a, b| a.far.cmp(&b.far).then(b.at.re.total_cmp(&a.at.re)).then(b.at.im.total_cmp(&a.at.im)));
    Some(out)
}

/// 文字 1（係数の文字）だけの多項式に
fn single(p: &MPoly) -> Option<Poly> {
    let mut c = vec![Rat::ZERO; p.deg_in(1) as usize + 1];
    for (e, a) in &p.t {
        if e[0] > 0 {
            return None;
        }
        c[e[1] as usize] = a.clone();
    }
    Some(Poly::new(c))
}

/// 道の値（1 次式 #p − c の根）
pub(super) fn value(p: &Part, t: f64) -> C {
    let a = p.at_time(t);
    -a[0] / a[1]
}

/// 道の並びが `at` のまわりを回った数。閉じていない・道が `at` を通る・細かくしても決まらないときは None
pub(super) fn turns(paths: &[Part], order: &[(usize, bool)], at: C) -> Option<i64> {
    // 粗い刻みが周期とそろわないように、初めから細かく分ける
    const FIRST: usize = 512;
    let mut whole = 0.0;
    for (k, back) in order {
        let p = &paths[*k];
        let f = |u: f64| value(p, p.from + (p.to - p.from) * u) - at;
        let mut one = 0.0;
        for j in 0..FIRST {
            one += turned(&f, j as f64 / FIRST as f64, (j + 1) as f64 / FIRST as f64, 0)?;
        }
        whole += if *back { -one } else { one };
    }
    let n = whole / TAU;
    ((n - n.round()).abs() < 1e-6).then_some(n.round() as i64)
}

/// 区間の上での向きの変わり
fn turned(f: &dyn Fn(f64) -> C, a: f64, b: f64, depth: u32) -> Option<f64> {
    let mid = 0.5 * (a + b);
    let (p, m, q) = (f(a), f(mid), f(b));
    if ![p, m, q].iter().all(|z| z.re.is_finite() && z.im.is_finite()) || p.norm() == 0.0 || q.norm() == 0.0 {
        return None;
    }
    let near = 0.5 * p.norm().min(q.norm());
    if (m - p).norm() < near && (q - m).norm() < near {
        return Some((m / p).arg() + (q / m).arg());
    }
    if depth > 40 {
        return None;
    }
    Some(turned(f, a, mid, depth + 1)? + turned(f, mid, b, depth + 1)?)
}
