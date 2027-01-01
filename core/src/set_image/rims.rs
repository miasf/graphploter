//! 入力 1 つの像の線を、要素の式の値が無くなる所（$\sqrt t$ の $t=0$）の際まで描く。
//!
//! 入力の点は等間隔なので、値のある最初の点は定義域の端から 1 歩ぶん離れている。$\sqrt t$ のように端で急に動く式では、写した線が端まで届かない。

use crate::coords::evaluate_map;
use crate::eval::ProgramSet;
use crate::mesh::Mesh;

/// 値のある点と無い点の隣り合う所に、値のある側の端の点を足す。足したら真（写した値は求め直す）
pub(super) fn reach(m: &mut Mesh, values: &[f64], set: &ProgramSet) -> bool {
    let arity = set.len();
    let count = m.positions.len() / 3;
    if arity == 0 || values.len() != arity * count || m.normals.len() == m.positions.len() || m.complex.len() == m.positions.len() {
        return false;
    }
    let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
    let mut pairs: Vec<(usize, [f32; 3], [f32; 3])> = Vec::new();
    for k in 1..count {
        let at = |i: usize| -> [f32; 3] { [0, 1, 2].map(|c| m.positions[3 * i + c]) };
        let (p, q) = (at(k - 1), at(k));
        if !p[0].is_finite() || !q[0].is_finite() {
            continue;
        }
        match (finite(&values[arity * (k - 1)..arity * k]), finite(&values[arity * k..arity * (k + 1)])) {
            (true, false) => pairs.push((k, p, q)),
            (false, true) => pairs.push((k, q, p)),
            _ => {}
        }
    }
    // あちこちで値の無い式（⌊…⌋ の逆数など）では、足す点が多くなりすぎる
    if pairs.is_empty() || pairs.len() > 2000 {
        return false;
    }
    for _ in 0..40 {
        let mid: Vec<f32> = pairs.iter().flat_map(|(_, a, b)| [0, 1, 2].map(|c| a[c] + 0.5 * (b[c] - a[c]))).collect();
        let v = evaluate_map(set, &mid);
        for (k, (_, a, b)) in pairs.iter_mut().enumerate() {
            let p = [mid[3 * k], mid[3 * k + 1], mid[3 * k + 2]];
            *(if finite(&v[arity * k..arity * (k + 1)]) { a } else { b }) = p;
        }
    }
    let mut out = Vec::with_capacity(m.positions.len() + 3 * pairs.len());
    let mut from = 0;
    for (k, a, _) in &pairs {
        out.extend_from_slice(&m.positions[3 * from..3 * k]);
        out.extend_from_slice(a);
        from = *k;
    }
    out.extend_from_slice(&m.positions[3 * from..]);
    m.positions = out;
    m.grid_coords.clear();
    true
}
