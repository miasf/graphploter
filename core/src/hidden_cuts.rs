//! 面を不等式で切り取る（[`crate::system::trim_mesh`]）前に、三角形の内側だけに隠れた島・穴を見つけて、そこだけ三角形を割る。
//!
//! 切り取りは頂点での条件の符号だけを見るので、3 頂点がどれも外の三角形の中の小さい島は消え、どれも中の三角形の中の小さい穴は埋まる
//! （$z=0$ を $(x-0.14)^2+(y-0.14)^2\ge0.014^2$ で切ると、格子の間隔 0.04 の間に穴が入って、穴の無い板になっていた）。
//!
//! - 探す: 頂点の符号がそろった三角形を、区間演算で「反対の符号の点は無い」と示せたら捨て、示せない所だけを 4 つに割りながら調べる。
//!   隣どうしの三角形はまとめて 1 つの箱で先に試す。手間には上限があり、粗い段から順に調べる
//! - 割る: 反対の符号の点が実際に見つかった三角形だけを、境目が十分な数の三角形にまたがるまで、辺の中点で割る。
//!   隣の三角形も同じ中点で割るので、すき間はできない
//!
//! 何も隠れていなければ、メッシュには触らない（1 ビットも変わらない）

use crate::adaptive::HashMap;
use crate::eval::Program;
use crate::interval::Interval;
use crate::mesh::Mesh;

type P3 = [f64; 3];

/// 見つけるまでに割る深さ（1 辺の 1/64 まで）
const DEPTH: usize = 6;
/// 割る回数の上限
const ROUNDS: usize = 10;
/// 1 つの場所で、境目がまたがる三角形の数の目安
const ENOUGH: usize = 24;
/// まとめて試す三角形の数
const GROUPS: [usize; 2] = [64, 8];

/// 区間演算の命令の数の上限（本計算。数十 ms まで）
const WORK: usize = 4_000_000;

/// 隠れた島・穴のある三角形を割る。`full` でなければ（スライダーを動かしている間）、手間を 1/8 に抑える。割ったら true
pub fn split_hidden(mesh: &mut Mesh, prog: &Program, full: bool) -> bool {
    if let Some(l) = mesh.lod_mesh.as_deref_mut() {
        split_hidden(l, prog, false);
    }
    let work = if full { WORK } else { WORK / 8 };
    if mesh.indices.is_empty() || !prog.supports_interval() || prog.vars().len() != 3 {
        return false;
    }
    let seeds = find(mesh, prog, work);
    if seeds.is_empty() {
        return false;
    }
    refine(mesh, prog, &seeds);
    true
}

/// 点を全部含む箱の上の、条件の値の範囲から、`inside`（g ≤ 0）の三角形の中に反対の符号の点があるかもしれないか
fn may_hide(prog: &Program, pts: impl Iterator<Item = P3>, inside: bool) -> bool {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in pts {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    let v = prog.eval_interval_dec(&[0, 1, 2].map(|a| Interval { lo: lo[a], hi: hi[a] }));
    if inside {
        // 値の無い所も外なので、全部で定義されていると言えなければ残す
        v.is_empty() || !(v.hi <= 0.0) || v.dec < crate::interval::Dec::Def
    } else {
        !v.is_empty() && v.lo <= 0.0
    }
}

fn mid(a: P3, b: P3) -> P3 {
    [0, 1, 2].map(|c| 0.5 * (a[c] + b[c]))
}

/// 反対の符号の点が見つかった三角形の番号（小さい順）
fn find(mesh: &Mesh, prog: &Program, work: usize) -> Vec<usize> {
    let pos: Vec<P3> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let mut value = crate::system::values_of(prog);
    let inside: Vec<bool> = value(&pos).iter().map(|v| *v <= 0.0).collect();
    let mut left = work / prog.op_count().max(1);
    // 頂点の符号がそろった三角形を、符号ごとに、近い番号（近い場所）でまとめて試す
    let mut open: Vec<(usize, bool)> = Vec::new();
    for want in [true, false] {
        let mut kept: Vec<usize> = (0..mesh.indices.len() / 3)
            .filter(|&t| {
                let v = &mesh.indices[3 * t..3 * t + 3];
                v.iter().all(|&i| inside[i as usize] == want && pos[i as usize].iter().all(|x| x.is_finite()))
            })
            .collect();
        for size in GROUPS {
            if left < kept.len() / size {
                break;
            }
            let mut next = Vec::new();
            for group in kept.chunks(size) {
                left = left.saturating_sub(1);
                if may_hide(prog, group.iter().flat_map(|&t| (0..3).map(move |k| (t, k))).map(|(t, k)| pos[mesh.indices[3 * t + k] as usize]), want) {
                    next.extend_from_slice(group);
                }
            }
            kept = next;
        }
        open.extend(kept.into_iter().map(|t| (t, want)));
    }
    let mut cells: Vec<(usize, bool, [P3; 3])> =
        open.into_iter().map(|(t, w)| (t, w, [0, 1, 2].map(|k| pos[mesh.indices[3 * t + k] as usize]))).collect();
    let mut found = vec![false; mesh.indices.len() / 3];
    for depth in 0..DEPTH {
        cells.retain(|(t, w, p)| {
            if found[*t] || left == 0 {
                return false;
            }
            left -= 1;
            may_hide(prog, p.iter().copied(), *w)
        });
        if cells.is_empty() {
            break;
        }
        // 重心と辺の中点。面は曲がっているので、平らな三角形と面のずれの分だけ法線の向きに動かしても反対の符号のときだけ、見つかったとする
        // （x² + y² + z² = 1 を x² + y² + z² ≥ 1 で切るような、面と境目が重なる・接する条件で、ずれを穴と取り違えない）
        let mut pts = Vec::with_capacity(cells.len() * 12);
        for (t, _, [a, b, c]) in &cells {
            let (n, sag) = bulge(mesh, *t, &pos);
            let center = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
            for p in [center, mid(*a, *b), mid(*b, *c), mid(*c, *a)] {
                for s in [0.0, 1.0, -1.0] {
                    pts.push([0, 1, 2].map(|k| p[k] + s * sag * n[k]));
                }
            }
        }
        let g = value(&pts);
        for ((t, w, _), g) in cells.iter().zip(g.chunks_exact(12)) {
            if g.chunks_exact(3).any(|three| three.iter().all(|v| (*v <= 0.0) != *w)) {
                found[*t] = true;
            }
        }
        if depth + 1 == DEPTH {
            break;
        }
        let mut next = Vec::with_capacity(cells.len() * 4);
        for (t, w, [a, b, c]) in cells {
            if !found[t] {
                let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
                next.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]].map(|p| (t, w, p)));
            }
        }
        cells = next;
    }
    (0..found.len()).filter(|&t| found[t]).collect()
}

/// 三角形の面の向きと、平らな三角形と本当の面のずれの見積もり（端の法線の差から。法線が無ければ 0）
fn bulge(mesh: &Mesh, t: usize, pos: &[P3]) -> (P3, f64) {
    let v = [0, 1, 2].map(|k| mesh.indices[3 * t + k] as usize);
    let [a, b, c] = v.map(|i| pos[i]);
    let (e, f) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
    let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
    let len = n.iter().map(|x| x * x).sum::<f64>().sqrt();
    if !(len > 0.0) || mesh.normals.len() != mesh.positions.len() {
        return ([0.0; 3], 0.0);
    }
    let sag = (0..3)
        .map(|k| {
            let (i, j) = (v[k], v[(k + 1) % 3]);
            // 円弧なら、弦の向きの法線の差は 弦 × 角、ずれは 弦 × 角 / 8。余裕を 2 倍とる
            (0..3).map(|c| (pos[j][c] - pos[i][c]) * (mesh.normals[3 * j + c] - mesh.normals[3 * i + c]) as f64).sum::<f64>().abs() / 4.0
        })
        .fold(0.0, f64::max);
    (n.map(|x| x / len), if sag.is_finite() { sag } else { 0.0 })
}

/// 三角形 1 つの、どの種（見つかった三角形）から来たか。割る途中のものだけ
const NONE: u32 = u32::MAX;

fn refine(mesh: &mut Mesh, prog: &Program, seeds: &[usize]) {
    let mut value = crate::system::values_of(prog);
    let points: Vec<P3> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let mut inside: Vec<bool> = value(&points).iter().map(|v| *v <= 0.0).collect();
    // 割るのは種の周りだけなので、それ以外の三角形の並びはそのまま残す
    let mut owner = vec![NONE; mesh.indices.len() / 3];
    for (s, &t) in seeds.iter().enumerate() {
        owner[t] = s as u32;
    }
    let has = [&mesh.normals, &mesh.grid_coords, &mesh.complex].map(|v| v.len() == mesh.positions.len());
    let limit = mesh.indices.len() / 3 + seeds.len().saturating_mul(4000).min(400_000);
    for _ in 0..ROUNDS {
        // 割る辺と、その持ち主
        let mut cut: HashMap<(u32, u32), (u32, u32)> = Default::default();
        let first = (mesh.positions.len() / 3) as u32;
        let mut fresh: Vec<(u32, u32)> = Vec::new();
        for (t, &o) in owner.iter().enumerate() {
            if o == NONE {
                continue;
            }
            for k in 0..3 {
                let (a, b) = (mesh.indices[3 * t + k], mesh.indices[3 * t + (k + 1) % 3]);
                cut.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    fresh.push((a.min(b), a.max(b)));
                    (first + fresh.len() as u32 - 1, o)
                });
            }
        }
        if fresh.is_empty() || mesh.indices.len() / 3 + 4 * fresh.len() > limit {
            break;
        }
        let half = |v: &mut Vec<f32>, a: u32, b: u32| {
            for c in 0..3 {
                let (p, q) = (v[3 * a as usize + c], v[3 * b as usize + c]);
                v.push(p + 0.5 * (q - p));
            }
        };
        for &(a, b) in &fresh {
            half(&mut mesh.positions, a, b);
            if has[0] {
                half(&mut mesh.normals, a, b);
                let n = mesh.normals.len() - 3;
                let len = mesh.normals[n..].iter().map(|x| x * x).sum::<f32>().sqrt();
                if len > 0.0 {
                    mesh.normals[n..].iter_mut().for_each(|x| *x /= len);
                }
            }
            if has[1] {
                half(&mut mesh.grid_coords, a, b);
            }
            if has[2] {
                half(&mut mesh.complex, a, b);
            }
        }
        let new: Vec<P3> = mesh.positions[3 * first as usize..].chunks_exact(3).map(crate::origin::abs3).collect();
        inside.extend(value(&new).iter().map(|v| *v <= 0.0));

        let mut indices = Vec::with_capacity(mesh.indices.len() + 12 * fresh.len());
        let mut owners = Vec::with_capacity(owner.len() + 4 * fresh.len());
        let mut across = vec![0usize; seeds.len()];
        for (t, &o) in owner.iter().enumerate() {
            let v = [0, 1, 2].map(|k| mesh.indices[3 * t + k]);
            let m = [0, 1, 2].map(|k| {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                cut.get(&(a.min(b), a.max(b))).copied()
            });
            let near = m.iter().flatten().next().map_or(NONE, |c| c.1);
            if near == NONE {
                indices.extend_from_slice(&v);
                owners.push(NONE);
                continue;
            }
            let was_even = v.iter().all(|&i| inside[i as usize] == inside[v[0] as usize]);
            for child in pieces(v, m.map(|c| c.map(|c| c.0))) {
                let mixed = child.iter().any(|&i| inside[i as usize] != inside[child[0] as usize]);
                // 種の子のほか、割った辺の中点で初めて境目が入った隣の三角形も、続けて割る
                let from = if o != NONE {
                    o
                } else if mixed && was_even {
                    near
                } else {
                    NONE
                };
                if from != NONE && mixed {
                    across[from as usize] += 1;
                }
                indices.extend_from_slice(&child);
                owners.push(from);
            }
        }
        mesh.indices = indices;
        owner = owners;
        // 境目が十分な数の三角形にまたがった所・境目の通らない三角形は、もう割らない
        for (t, o) in owner.iter_mut().enumerate() {
            if *o == NONE {
                continue;
            }
            let v = [0, 1, 2].map(|k| mesh.indices[3 * t + k] as usize);
            let mixed = v.iter().any(|&i| inside[i] != inside[v[0]]);
            if across[*o as usize] >= ENOUGH || (!mixed && !may_hide(prog, v.iter().map(|&i| crate::origin::abs3(&mesh.positions[3 * i..3 * i + 3])), inside[v[0]])) {
                *o = NONE;
            }
        }
    }
    // 粗い版の番号の列（頂点は同じ）は残るが、切り取り（rebuild_trimmed）が捨てて、後で作り直す
}

/// 三角形を、割る辺の中点（`m[k]` は k 番目の辺の中点）で分けた三角形（向きは同じ）
pub(crate) fn pieces(v: [u32; 3], m: [Option<u32>; 3]) -> Vec<[u32; 3]> {
    match m.iter().flatten().count() {
        0 => vec![v],
        3 => {
            let [x, y, z] = m.map(Option::unwrap);
            vec![[v[0], x, z], [x, v[1], y], [z, y, v[2]], [x, y, z]]
        }
        1 => {
            let k = m.iter().position(Option::is_some).unwrap();
            let (a, b, c, x) = (v[k], v[(k + 1) % 3], v[(k + 2) % 3], m[k].unwrap());
            vec![[a, x, c], [x, b, c]]
        }
        _ => {
            // 割らない辺 k の向かいの頂点 c の角を切り、残りの四角形を 2 つに
            let k = m.iter().position(Option::is_none).unwrap();
            let (a, b, c) = (v[k], v[(k + 1) % 3], v[(k + 2) % 3]);
            let (x, y) = (m[(k + 1) % 3].unwrap(), m[(k + 2) % 3].unwrap());
            vec![[x, c, y], [a, b, x], [a, x, y]]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{implicit_solid_opt, Domain};

    fn prog(src: &str) -> Program {
        Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap()
    }

    /// 面 f = 0 を条件 g ≤ 0 で切るとき、割るか。割らなければ、メッシュは 1 ビットも変わらない
    fn splits(f: &str, g: &str) -> bool {
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let mut m = implicit_solid_opt(&prog(f), dom, 60, &[], 0, crate::mesh::Refine::Off);
        assert!(!m.indices.is_empty(), "{f}");
        let before = (m.positions.clone(), m.indices.clone());
        let split = split_hidden(&mut m, &prog(g), true);
        assert_eq!(split, before != (m.positions, m.indices), "{f} ; {g}");
        split
    }

    /// 面と境目が重なる・接する・離れている条件では割らず、三角形の間に入る穴・島では割る
    #[test]
    fn only_hidden_features_split() {
        let ball = "x^(2)+y^(2)+z^(2)-1";
        for g in [
            // 同じ面・その少し内と外
            "1-x^(2)-y^(2)-z^(2)", "x^(2)+y^(2)+z^(2)-1", "0.999-x^(2)-y^(2)-z^(2)", "x^(2)+y^(2)+z^(2)-1.0001",
            // 接する平面・離れた穴・大きい穴
            "z-1", "1-(x-20)^(2)-y^(2)", "0.25-x^(2)-y^(2)", "x-10",
        ] {
            assert!(!splits(ball, g), "{g}");
        }
        for g in ["0.0004-(x-0.1)^(2)-(y-0.2)^(2)", "(x-0.1)^(2)+(y-0.2)^(2)-0.0004"] {
            assert!(splits(ball, g), "{g}");
        }
    }
}
