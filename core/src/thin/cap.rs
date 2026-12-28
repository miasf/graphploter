//! ふた（切り口・表示範囲の端）と 2D の塗りの、升の間に落ちた細い穴・薄いすき間・小さな島。
//!
//! 升の角の値だけで塗るので、升より細い形は見えない。平面の上で細い形が無いと示せない升（ふつうは 1 つも無い）だけを取り出し、
//! 面と同じやり方（[`super::faces::split`]）で点を足してから切る。ほかの升は、今までの塗りのまま

use super::find::Search;
use super::slope::Slopes;
use super::{faces, P3, WORK};
use crate::adaptive::{HashMap, HashSet};
use crate::eval::Program;
use crate::mesh::Mesh;
use crate::system::{trim_mesh, values_of};

/// 平面「`axis` 番目の座標 = `pos`」の格子（横 `us`・縦 `vs`。座標の番号は `ua`・`va`）で、替える升と、その升の中身の三角形。
/// 三角形の向きは、升を分けた [a, b, d]・[a, d, c] と同じ。細い形が無ければ None。`clip` は（軸, 位置, 位置以下を残すか）
#[allow(clippy::type_complexity)]
pub(crate) fn patch(
    cuts: &[&Program],
    [us, vs]: [&[f64]; 2],
    [ua, va, axis]: [usize; 3],
    pos: f64,
    clip: Option<(usize, f64, bool)>,
) -> Option<(HashSet<(usize, usize)>, Mesh)> {
    let place = |u: f64, v: f64| {
        let mut p: P3 = [pos; 3];
        (p[ua], p[va], p[axis]) = (u, v, pos);
        p
    };
    let (cu, cv) = (us.len() - 1, vs.len() - 1);
    let (wu, wv) = ((us[cu] - us[0]) / cu as f64, (vs[cv] - vs[0]) / cv as f64);
    let mut squares: HashSet<(usize, usize)> = Default::default();
    for g in cuts {
        let Some(slopes) = Slopes::new(g) else { continue };
        let mut search = Search::new(g, &slopes, WORK / 4);
        let size = wu.max(wv);
        let mut open = search.leaves(vec![(place(us[0], vs[0]), place(us[cu], vs[cv]))], size);
        for deeper in 1..=3 {
            if open.is_empty() {
                break;
            }
            let (ends, rest) = search.flips(&open);
            for (p, q) in ends {
                // 見つけた点のある升と、そのまわりの升
                for p in [p, q] {
                    let (i, j) = (((p[ua] - us[0]) / wu).floor() as i64, ((p[va] - vs[0]) / wv).floor() as i64);
                    for d in 0..9 {
                        let (i, j) = (i + d % 3 - 1, j + d / 3 - 1);
                        if (0..cu as i64).contains(&i) && (0..cv as i64).contains(&j) {
                            squares.insert((i as usize, j as usize));
                        }
                    }
                }
            }
            open = search.leaves(rest, size * 0.5f64.powi(deeper));
        }
    }
    if squares.is_empty() {
        return None;
    }
    let mut list: Vec<(usize, usize)> = squares.iter().copied().collect();
    list.sort_unstable_by_key(|&(i, j)| (j, i));
    let mut ids: HashMap<(usize, usize), u32> = Default::default();
    let mut mesh = Mesh::default();
    for (i, j) in list {
        let [a, b, c, d] = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|q| {
            *ids.entry(q).or_insert_with(|| {
                mesh.positions.extend(crate::origin::p32(place(us[q.0], vs[q.1])));
                (mesh.positions.len() / 3 - 1) as u32
            })
        });
        mesh.indices.extend_from_slice(&[a, b, d, a, d, c]);
    }
    let mut any = false;
    for g in cuts {
        any |= faces::split(&mut mesh, g, &mut values_of(g), WORK / 4);
    }
    if !any {
        return None;
    }
    for g in cuts {
        trim_mesh(&mut mesh, &mut values_of(g), 12);
    }
    if let Some((a, at, below)) = clip {
        trim_mesh(&mut mesh, &mut |pts: &[P3]| pts.iter().map(|p| if below { p[a] - at } else { at - p[a] }).collect(), 12);
    }
    Some((squares, mesh))
}
