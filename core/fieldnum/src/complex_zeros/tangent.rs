//! 零点の集合の点での接する向き。$t$ が接していても、$it$ が接するとは限らない（$F$ が正則なら、いつも両方接する）。
//!
//! 接する向きの全体 $T$（実の線形空間）の中で、$it$ がどれだけ $T$ に入るかは、$T$ の中の $t\mapsto P_T(it)$ の大きさで決まる。
//! 大きさ 1 の向きは $it$ も接し、0 の向きでは $it$ が $T$ と直交する

use super::{dot, rows, Field, Slopes, Z};

/// 行の全部と直交する、長さ 1 の向きの組（$n$ 次元）
pub fn kernel(rows: &[Vec<f64>], n: usize) -> Vec<Vec<f64>> {
    let mut used: Vec<Vec<f64>> = Vec::new();
    let mut add = |v: &[f64], least: f64| -> Option<Vec<f64>> {
        let size = dot(v, v).sqrt();
        let mut r = v.to_vec();
        // 2 回引いて、丸めの残りを消す
        for _ in 0..2 {
            for u in &used {
                let s = dot(&r, u);
                r.iter_mut().zip(u).for_each(|(x, y)| *x -= s * y);
            }
        }
        let l = dot(&r, &r).sqrt();
        if l <= least * size || l == 0.0 {
            return None;
        }
        let r: Vec<f64> = r.iter().map(|x| x / l).collect();
        used.push(r.clone());
        Some(r)
    };
    let top = rows.iter().map(|r| dot(r, r).sqrt()).fold(0.0, f64::max);
    let fixed = rows.iter().filter(|r| dot(r, r).sqrt() > 1e-10 * top).filter_map(|r| add(r, 1e-9)).count();
    let mut out = Vec::new();
    while fixed + out.len() < n {
        // 残っている向きの中で、いちばん大きく残る座標の向きから
        let k = (0..n).max_by(|a, b| {
            let left = |k: usize| 1.0 - rows_part(&out, k);
            left(*a).total_cmp(&left(*b)).then(b.cmp(a))
        });
        let Some(k) = k else { break };
        let mut e = vec![0.0; n];
        e[k] = 1.0;
        let next = match add(&e, 1e-6) {
            Some(v) => v,
            None => match (0..n).find_map(|k| { let mut e = vec![0.0; n]; e[k] = 1.0; add(&e, 1e-6) }) {
                Some(v) => v,
                None => break,
            },
        };
        out.push(next);
    }
    out
}

fn rows_part(basis: &[Vec<f64>], k: usize) -> f64 {
    basis.iter().map(|b| b[k] * b[k]).sum()
}

/// 対称な行列の固有値と、長さ 1 の固有ベクトル（ヤコビの方法）
pub fn symmetric(m: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m.to_vec();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for _ in 0..60 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let all: f64 = a.iter().flatten().map(|x| x * x).sum();
        if off <= 1e-30 * all {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q] == 0.0 {
                    continue;
                }
                let t = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if t >= 0.0 { 1.0 } else { -1.0 } / (t.abs() + (t * t + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for r in a.iter_mut() {
                    (r[p], r[q]) = (c * r[p] - s * r[q], s * r[p] + c * r[q]);
                }
                let (rp, rq) = (a[p].clone(), a[q].clone());
                for k in 0..n {
                    a[p][k] = c * rp[k] - s * rq[k];
                    a[q][k] = s * rp[k] + c * rq[k];
                }
                let (vp, vq) = (v[p].clone(), v[q].clone());
                for k in 0..n {
                    v[p][k] = c * vp[k] - s * vq[k];
                    v[q][k] = s * vp[k] + c * vq[k];
                }
            }
        }
    }
    ((0..n).map(|k| a[k][k]).collect(), v)
}

/// 実の座標の並びに $i$ を掛ける: $(x,y)\mapsto(-y,x)$
pub fn turned(v: &[f64]) -> Vec<f64> {
    v.chunks_exact(2).flat_map(|c| [-c[1], c[0]]).collect()
}

/// 点での接する向き
#[derive(Debug, Clone)]
pub struct Tangents {
    /// 接する向き（長さ 1・互いに直交）と、$it$ の接する成分の大きさ（1 なら $it$ も接する）。大きいほうから
    pub ways: Vec<(Vec<f64>, f64)>,
    /// 式の本数だけ、接する向きが減っているか（減っていなければ、面の上の普通の点と決められない）
    pub regular: bool,
}

impl Tangents {
    /// `it` も接する向きの、実の次元
    pub fn closed(&self) -> usize {
        self.ways.iter().filter(|w| w.1 > 1.0 - 1e-6).count()
    }

    /// `v` の接する成分
    pub fn along(&self, v: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; v.len()];
        for (w, _) in &self.ways {
            let s = dot(w, v);
            out.iter_mut().zip(w).for_each(|(x, y)| *x += s * y);
        }
        out
    }

    /// 向きを選ぶ: 角 0 は $it$ がいちばん接する向き、直角はいちばん接しない向き
    pub fn way(&self, angle: f64) -> Option<Vec<f64>> {
        let (a, b) = (&self.ways.first()?.0, &self.ways.last()?.0);
        Some(if self.ways.len() < 2 { a.clone() } else { a.iter().zip(b).map(|(x, y)| angle.cos() * x + angle.sin() * y).collect() })
    }
}

/// 傾きの大きさが 0 と見なせるか（点の丸めの分を引いて）
pub fn vanishing(f: &dyn Field, at: &[Z], s: &Slopes) -> bool {
    // 少し動かしたときの傾きの変わり方と比べる
    let mut most = 0.0f64;
    for k in 0..f.n() {
        for d in [Z::ONE, Z::I] {
            let mut p = at.to_vec();
            p[k] = p[k] + d.scale(0.01);
            most = most.max(f.slopes(&p).size());
        }
    }
    s.size() <= 1e-4 * most || s.size() == 0.0
}

/// 点での接する向き。傾きが 0 なら None（向きは決まらない）
pub fn tangents(f: &dyn Field, at: &[Z]) -> Option<Tangents> {
    let s = f.slopes(at);
    if vanishing(f, at, &s) {
        return None;
    }
    let r = rows(f, &s);
    let n = 2 * f.n();
    let basis = kernel(&r, n);
    let turn: Vec<Vec<f64>> = basis.iter().map(|b| { let t = turned(b); basis.iter().map(|c| dot(c, &t)).collect() }).collect();
    let k = basis.len();
    let square: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| dot(&turn[i], &turn[j])).collect()).collect();
    let (values, vectors) = symmetric(&square);
    let mut ways: Vec<(Vec<f64>, f64)> = values
        .iter()
        .zip(&vectors)
        .map(|(l, v)| ((0..n).map(|j| basis.iter().zip(v).map(|(b, c)| b[j] * c).sum()).collect(), l.clamp(0.0, 1.0).sqrt()))
        .collect();
    ways.sort_by(|a, b| b.1.total_cmp(&a.1));
    // 向きを 1 つに決める: いちばん大きい成分を正に。全部接するときは、2 つ目を i 倍に
    for w in &mut ways {
        let top = w.0.iter().copied().max_by(|a, b| (a.abs() * (1.0 + 1e-9)).total_cmp(&b.abs())).unwrap_or(0.0);
        if top < 0.0 {
            w.0.iter_mut().for_each(|x| *x = -*x);
        }
    }
    if k == 2 && ways[1].1 > 1.0 - 1e-6 {
        let a = basis[0].clone();
        ways[1].0 = turned(&a);
        ways[0].0 = a;
    }
    Some(Tangents { ways, regular: k == n - r.len() })
}
