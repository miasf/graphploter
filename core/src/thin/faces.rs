//! 面を不等式で切る（[`crate::system::trim_mesh`]）前に、三角形の頂点に当たらない細い穴・すき間・島の中の点を、三角形の頂点にする。
//!
//! [`crate::hidden_cuts`]（曲面と等式の図）は、見つけた三角形を辺の真ん中で割り続けるので、長く続く細いすき間では、すき間の幅まで割れず途切れる。
//! ここでは、辺の上・三角形の中で、反対の符号のいちばん深い点を頂点にする。すき間が三角形を横切れば、横切る 2 本の辺の点を結ぶ辺が
//! すき間の中を通るので、幅が 0 に近くても、少ない三角形のまま途切れずに切れる。丸い穴は、その後で縁の弦のたわみが目立つ所だけを割る

use super::find::{dive, Place};
use super::slope::{Bound, Slopes};
use super::{dot, lerp, norm, sub, P3};
use crate::adaptive::{HashMap, HashSet};
use crate::eval::Program;
use crate::mesh::Mesh;
use crate::system::{gradients, values_of};

/// 点を足す回数の上限（1 つの三角形にいくつもの細い形が入るとき）
const TURNS: usize = 6;
/// 縁を丸める回数の上限
const ROUNDS: usize = 40;
/// 縁の弦のたわみ（弦の長さに対する比）がこれより大きければ割る
const BEND: f64 = 0.03;
/// 足す三角形の数の上限
const TRIANGLES: usize = 400_000;
/// 1 度に範囲を求める三角形の数
const GROUP: usize = 32;
/// 三角形を分けて調べる深さ
const DEPTH: usize = 5;

/// 点を、切る前の面の上へ寄せる
pub(crate) type Onto<'a> = &'a dyn Fn(&[P3]) -> Vec<P3>;

fn at(mesh: &Mesh, v: u32) -> P3 {
    crate::origin::abs3(&mesh.positions[3 * v as usize..3 * v as usize + 3])
}

fn tri(mesh: &Mesh, t: usize) -> [u32; 3] {
    [0, 1, 2].map(|k| mesh.indices[3 * t + k])
}

fn key(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// 三角形の面の向きと、平らな三角形と本当の面のずれの見積もり（端の法線の差から。法線が無ければ 0）
fn sag(mesh: &Mesh, t: usize) -> (P3, f64) {
    let v = tri(mesh, t);
    let [a, b, c] = v.map(|k| at(mesh, k));
    let (e, f) = (sub(b, a), sub(c, a));
    let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
    let len = norm(n);
    if !(len > 0.0) || mesh.normals.len() != mesh.positions.len() {
        return ([0.0; 3], 0.0);
    }
    let p = [a, b, c];
    let d = (0..3)
        .map(|k| {
            let (i, j) = (k, (k + 1) % 3);
            let turn = [0, 1, 2].map(|x| (mesh.normals[3 * v[j] as usize + x] - mesh.normals[3 * v[i] as usize + x]) as f64);
            dot(sub(p[j], p[i]), turn).abs() / 4.0
        })
        .fold(0.0, f64::max);
    (n.map(|x| x / len), if d.is_finite() { d } else { 0.0 })
}

/// 面 `mesh` を `g` ≤ 0 で切る前に、隠れた細い形の点を頂点に足す。`value` は切るときに使う値（面の中身の側へずらしたものなど）。
/// `onto` は点を面の上へ寄せる（足す頂点は、縁を決める前に寄せておく）。`work` は区間の計算の命令の数の上限。`thin` なら、細い形のまわりだけの面と分かっているので、縁の全部を丸める。足したら true
pub(crate) fn split(mesh: &mut Mesh, g: &Program, value: &mut dyn FnMut(&[P3]) -> Vec<f64>, onto: Onto, work: usize, thin: bool) -> bool {
    let Some(slopes) = super::slopes(g) else { return false };
    if mesh.indices.is_empty() {
        return false;
    }
    if let Some(l) = mesh.lod_mesh.as_deref_mut() {
        split(l, g, value, onto, work / 4, thin);
    }
    let mut left = work / slopes.cost();
    let pts: Vec<P3> = mesh.positions.chunks_exact(3).map(crate::origin::abs3).collect();
    let mut raw = values_of(g);
    let mut values = raw(&pts);
    let mut inside: Vec<bool> = values.iter().map(|v| *v <= 0.0).collect();
    let count = mesh.indices.len() / 3;
    let mut ask = near_zero(mesh, &slopes, &pts, &values, &mut left);
    // 割ってできた三角形（縁を丸める候補）
    let mut touched: Vec<usize> = Vec::new();
    let mut done = false;
    // 頂点 1 つだけに当たった小さい穴・島は、縁が角ばるので、丸める所に入れる
    let lone = if thin { (0..count).collect() } else { lone_triangles(mesh, &inside, &ask) };
    for _ in 0..TURNS {
        let found = hidden(mesh, g, &slopes, &inside, &values, &ask, value, &mut left);
        if left == 0 {
            super::mark_unsure();
        }
        if found.is_empty() {
            break;
        }
        done = true;
        ask = insert(mesh, found, &mut inside, g, onto);
        let new: Vec<P3> = (values.len()..mesh.positions.len() / 3).map(|k| at(mesh, k as u32)).collect();
        values.extend(raw(&new));
        touched.extend(&ask);
        touched.sort_unstable();
        touched.dedup();
        if mesh.indices.len() / 3 > count + TRIANGLES {
            super::mark_unsure();
            break;
        }
    }
    touched.extend(lone);
    touched.sort_unstable();
    touched.dedup();
    if !touched.is_empty() {
        done |= round_rims(mesh, g, &mut inside, touched, onto, count + TRIANGLES);
    }
    if done {
        // 番号だけの粗い版は、もう頂点と合わない
        mesh.lod.clear();
    }
    done
}

/// 隣の頂点が全部反対の符号の頂点（面の縁にあるものは除く）を持つ三角形。`ask` は混ざった三角形を全部含む
/// （そういう頂点のまわりは、全部が混ざった三角形。同じ符号の隣があれば、その辺は混ざった三角形にも入っている）
fn lone_triangles(mesh: &Mesh, inside: &[bool], ask: &[usize]) -> Vec<usize> {
    let mixed: Vec<usize> = ask.iter().copied().filter(|&t| tri(mesh, t).iter().any(|&v| inside[v as usize] != inside[mesh.indices[3 * t] as usize])).collect();
    let mut paired: HashSet<u32> = Default::default();
    for &t in &mixed {
        let v = tri(mesh, t);
        for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
            if inside[a as usize] == inside[b as usize] {
                paired.extend([a, b]);
            }
        }
    }
    let around: Vec<usize> = mixed.into_iter().filter(|&t| tri(mesh, t).iter().any(|v| !paired.contains(v))).collect();
    // 縁の辺（三角形 1 つだけの辺）の頂点は、向こう側が見えないので除く
    let mut count: HashMap<(u32, u32), usize> = Default::default();
    for &t in &around {
        let v = tri(mesh, t);
        for k in 0..3 {
            *count.entry(key(v[k], v[(k + 1) % 3])).or_default() += 1;
        }
    }
    for (e, n) in count {
        if n == 1 && !(paired.contains(&e.0) && paired.contains(&e.1)) {
            paired.extend([e.0, e.1]);
        }
    }
    around.into_iter().filter(|&t| tri(mesh, t).iter().any(|v| !paired.contains(v))).collect()
}

/// 反対の符号の点があるかもしれない三角形（混ざった三角形も入る）。近い番号（近い場所）の三角形 [`GROUP`] 個ごとに値と傾きの範囲を 1 度求め、
/// 頂点の値と合わせて、ほとんどの三角形をここで除く。頂点がどれも 0 の三角形は、面が `g` = 0 と重なる所（0 ≤ xy ≤ x の x = 0）で、細い形ではない
fn near_zero(mesh: &Mesh, slopes: &Slopes, pts: &[P3], values: &[f64], left: &mut usize) -> Vec<usize> {
    let tiny = 1e-6 * values.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let mut out = Vec::new();
    for (k, group) in mesh.indices.chunks(3 * GROUP).enumerate() {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &v in group {
            let p = pts[v as usize];
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        *left = left.saturating_sub(1);
        let b = slopes.bound(lo, hi);
        if b.is_some_and(|b| b.value.lo > 0.0 || b.value.hi < 0.0) {
            continue;
        }
        let steep = b.map_or(f64::INFINITY, |b| norm(b.slope.map(|s| s.lo.abs().max(s.hi.abs()))));
        for (i, t) in group.chunks_exact(3).enumerate() {
            let v = [0, 1, 2].map(|c| values[t[c] as usize]);
            if v.iter().all(|x| x.abs() <= tiny) {
                continue;
            }
            let same = (v[0] <= 0.0) == (v[1] <= 0.0) && (v[1] <= 0.0) == (v[2] <= 0.0);
            if let (true, Some(b)) = (same, &b) {
                let p = [0, 1, 2].map(|c| pts[t[c] as usize]);
                // 頂点の値が、三角形の大きさの割に 0 から遠い
                let big = v[0].abs().max(v[1].abs()).max(v[2].abs());
                let size2 = [sub(p[1], p[0]), sub(p[2], p[1]), sub(p[0], p[2])].iter().fold(0.0f64, |m, e| m.max(dot(*e, *e)));
                if (big > 0.0 && steep.is_finite() && big * big > steep * steep * size2 * (1.0 + 1e-9)) || settled(b, p, v, [false; 3]) {
                    continue;
                }
            }
            out.push(k * GROUP + i);
        }
    }
    out
}

/// 値と傾きの範囲 `b` と、符号のそろった頂点の値 `v` から、三角形 `p` の中に反対の符号の点が無いと言えるか: どれかの向きに値が増えるだけ・減るだけで
/// （いちばん深い点は辺の上）、どの辺の上でも、両端の値と傾きの範囲から符号が変わらない（`seen` の辺は調べない）
fn settled(b: &Bound, p: [P3; 3], v: [f64; 3], seen: [bool; 3]) -> bool {
    let sign = if v[0] <= 0.0 { -1.0 } else { 1.0 };
    let w = v.map(|x| sign * x);
    if w.iter().any(|x| x.is_nan()) {
        return false;
    }
    let mut steady = false;
    for k in 0..3 {
        let (i, j) = (k, (k + 1) % 3);
        let along = b.along(sub(p[j], p[i]));
        steady |= along.has_sign();
        if seen[k] {
            continue;
        }
        let (l, h) = if sign > 0.0 { (along.lo, along.hi) } else { (-along.hi, -along.lo) };
        // 辺の上の値は w[i] + l t 以上で、w[j] − h (1 − t) 以上
        let least = if l >= 0.0 {
            w[i]
        } else if h <= 0.0 {
            w[j]
        } else if l.is_finite() && h.is_finite() {
            w[i] + l * ((w[i] - w[j] + h) / (h - l)).clamp(0.0, 1.0)
        } else {
            return false;
        };
        if !(least > 0.0) {
            return false;
        }
    }
    steady || {
        let c = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
        p.iter().any(|q| b.along(sub(c, *q)).has_sign())
    }
}

/// 三角形に足す点
enum Added {
    /// 辺（番号の小さい頂点, 大きい頂点）の上
    Edge((u32, u32), P3),
    /// 三角形の中
    Middle(usize, P3),
}

/// 三角形 `ask` のうち、頂点の符号がそろっていて、反対の符号の点が隠れているもの。その点を返す
#[allow(clippy::too_many_arguments)]
fn hidden(mesh: &Mesh, g: &Program, slopes: &Slopes, inside: &[bool], values: &[f64], ask: &[usize], value: &mut dyn FnMut(&[P3]) -> Vec<f64>, left: &mut usize) -> Vec<Added> {
    let open: Vec<usize> = ask.iter().copied().filter(|&t| tri(mesh, t).iter().all(|&v| inside[v as usize] == inside[tri(mesh, t)[0] as usize])).collect();
    // 三角形ごとに、反対の符号の点が無いと示す（[`doubtful`]）。見えている境目が、辺を少し越えてふくらむだけの所（境目に沿った
    // 三角形の半分ほど）は、越える辺を除いて示す
    // （辺 → 中と外の混ざった三角形の数）
    let mut rim: HashMap<(u32, u32), Vec<usize>> = Default::default();
    for (t, v) in mesh.indices.chunks_exact(3).enumerate() {
        if inside[v[0] as usize] != inside[v[1] as usize] || inside[v[1] as usize] != inside[v[2] as usize] {
            for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
                if inside[a as usize] == inside[b as usize] {
                    rim.entry(key(a, b)).or_default().push(t);
                }
            }
        }
    }
    // 混ざった三角形どうしが共有する、両端の符号のそろった辺: すき間がこの辺をまたいで、両側の頂点をつないでいるかもしれない
    let bridges: Vec<((u32, u32), usize)> = {
        let mut l: Vec<_> = rim
            .iter()
            .filter(|(_, ts)| ts.len() == 2)
            .filter(|(&(a, b), _)| {
                let (p, q) = (at(mesh, a), at(mesh, b));
                let (lo, hi) = ([0, 1, 2].map(|k| p[k].min(q[k])), [0, 1, 2].map(|k| p[k].max(q[k])));
                *left = left.saturating_sub(1);
                slopes.bound(lo, hi).is_some_and(|v| !(if inside[a as usize] { v.value.hi <= 0.0 } else { v.value.lo > 0.0 } || v.along(sub(q, p)).has_sign()))
            })
            .map(|(e, ts)| (*e, ts[0]))
            .collect();
        l.sort_unstable();
        l
    };
    let open: Vec<usize> = open
        .into_iter()
        .filter(|&t| {
            let v = tri(mesh, t);
            let seen = [0, 1, 2].map(|k| rim.contains_key(&key(v[k], v[(k + 1) % 3])));
            let seen = if seen.iter().filter(|s| **s).count() == 1 { seen } else { [false; 3] };
            let p = v.map(|v| at(mesh, v));
            let (lo, hi) = ([0, 1, 2].map(|k| p[0][k].min(p[1][k]).min(p[2][k])), [0, 1, 2].map(|k| p[0][k].max(p[1][k]).max(p[2][k])));
            *left = left.saturating_sub(1);
            // 値の範囲の分からない所（極・定義されない所）は、今までの切り方に任せる
            let Some(b) = slopes.bound(lo, hi) else { return false };
            !settled(&b, p, v.map(|v| values[v as usize]), seen) && doubtful(slopes, &b, p, seen, inside[v[0] as usize], left)
        })
        .collect();
    if open.is_empty() {
        return Vec::new();
    }
    if open.is_empty() && bridges.is_empty() {
        return Vec::new();
    }
    // 辺の上と、三角形の中の、いちばん深い点
    let mut edges: Vec<(u32, u32)> = Vec::new();
    let mut index: HashMap<(u32, u32), usize> = Default::default();
    let mut places = Vec::new();
    let sides = open.iter().flat_map(|&t| {
        let v = tri(mesh, t);
        [0, 1, 2].map(|k| key(v[k], v[(k + 1) % 3]))
    });
    let all: Vec<(u32, u32)> = sides.chain(bridges.iter().map(|b| b.0)).collect();
    {
        for e in all {
            index.entry(e).or_insert_with(|| {
                edges.push(e);
                let (a, b) = (at(mesh, e.0), at(mesh, e.1));
                places.push(Place { base: a, axes: vec![sub(b, a)], triangle: false, start: [0.5; 3], sign: if inside[e.0 as usize] { -1.0 } else { 1.0 } });
                edges.len() - 1
            });
        }
    }
    let first = places.len();
    for &t in &open {
        let v = tri(mesh, t);
        let [a, b, c] = v.map(|v| at(mesh, v));
        places.push(Place { base: a, axes: vec![sub(b, a), sub(c, a)], triangle: true, start: [1.0 / 3.0; 3], sign: if inside[v[0] as usize] { -1.0 } else { 1.0 } });
    }
    let dips: Vec<Option<P3>> = dive(g, &places, false).into_iter().zip(&places).map(|((u, v), p)| (v < 0.0).then(|| p.at(u))).collect();
    // 見えている境目が、辺を少しだけ越えてふくらんだ所か: 越えた先の三角形に反対の符号の頂点があり、この三角形ではほかの辺を越えない
    let bulge = |dipped: &[(u32, u32)]| matches!(dipped, [e] if rim.contains_key(e));
    let mut wanted: Vec<(usize, Added)> = Vec::new();
    let mut taken: HashSet<(u32, u32)> = Default::default();
    for (j, &t) in open.iter().enumerate() {
        let v = tri(mesh, t);
        let dipped: Vec<(u32, u32)> = (0..3).map(|k| key(v[k], v[(k + 1) % 3])).filter(|e| dips[index[e]].is_some()).collect();
        if bulge(&dipped) {
            continue;
        }
        if dipped.is_empty() {
            if let Some(p) = dips[first + j] {
                wanted.push((t, Added::Middle(t, p)));
            }
        }
        for e in dipped {
            if let Some(p) = dips[index[&e]].filter(|_| taken.insert(e)) {
                wanted.push((t, Added::Edge(e, p)));
            }
        }
    }
    for (e, t) in bridges {
        if let Some(p) = dips[index[&e]].filter(|_| taken.insert(e)) {
            wanted.push((t, Added::Edge(e, p)));
        }
    }
    if wanted.is_empty() {
        return Vec::new();
    }
    // 面は曲がっているので、平らな三角形と面のずれの分だけ動かしても反対の符号で、切るときの値でも反対の符号のものだけ
    let mut probes = Vec::with_capacity(3 * wanted.len());
    for (t, a) in &wanted {
        let (Added::Edge(_, p) | Added::Middle(_, p)) = a;
        let (n, d) = sag(mesh, *t);
        probes.extend([0.0, 1.0, -1.0].map(|s| [0, 1, 2].map(|k| p[k] + s * d * n[k])));
    }
    let v = values_of(g)(&probes);
    let own: Vec<P3> = probes.iter().step_by(3).copied().collect();
    let w = value(&own);
    let wanted_sign: Vec<Option<(u32, u32)>> = wanted.iter().map(|(_, a)| if let Added::Edge(e, _) = a { Some(*e) } else { None }).collect();
    wanted
        .into_iter()
        .enumerate()
        .filter(|(k, (t, _))| {
            let was = match &wanted_sign[*k] {
                Some(e) => inside[e.0 as usize],
                None => inside[tri(mesh, *t)[0] as usize],
            };
            v[3 * k..3 * k + 3].iter().chain([&w[*k]]).all(|v| (*v <= 0.0) != was)
        })
        .map(|(_, (_, a))| a)
        .collect()
}

/// 三角形の中に、頂点と反対の符号の点が無いとは言えないか。次のどちらかなら無い:
/// 箱の上の値が 0 をまたがない・どれかの向きに値が増えるだけか減るだけ（いちばん深い点は辺の上）で、どの辺の上にも無い。
/// `v` は三角形の箱の上の範囲。`seen` は、越えてもよい辺（越えた先が見えている。そこから入ってくるだけのふくらみは数えない）
fn doubtful(slopes: &Slopes, v: &Bound, p: [P3; 3], seen: [bool; 3], inside: bool, left: &mut usize) -> bool {
    let clear = |lo: P3, hi: P3| slopes.bound(lo, hi).map(|v| (if inside { v.value.hi <= 0.0 } else { v.value.lo > 0.0 }, v));
    let hull = |ps: &[P3]| {
        let lo = [0, 1, 2].map(|k| ps.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min));
        let hi = [0, 1, 2].map(|k| ps.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max));
        (lo, hi)
    };
    // 辺 [a, b] の上に無いか（8 つまで分ける。両端は中と分かっている）
    let edge = |a: P3, b: P3, left: &mut usize| {
        let mut open = vec![(a, b)];
        for depth in 0..4 {
            let mut next = Vec::new();
            for (x, y) in open {
                *left = left.saturating_sub(1);
                let (lo, hi) = hull(&[x, y]);
                match clear(lo, hi) {
                    None | Some((true, _)) => {}
                    // 端から端まで増えるだけ・減るだけなら、深い点は端
                    Some((_, v)) if depth == 0 && v.along(sub(y, x)).has_sign() => {}
                    _ => next.extend([(x, lerp(x, y, 0.5)), (lerp(x, y, 0.5), y)]),
                }
            }
            if next.is_empty() {
                return true;
            }
            open = next;
        }
        false
    };
    {
        if if inside { v.value.hi <= 0.0 } else { v.value.lo > 0.0 } {
            return false;
        }
        let [a, b, c] = p;
        let mid = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
        let down = v.slope.map(|s| if s.lo.is_finite() && s.hi.is_finite() { 0.5 * (s.lo + s.hi) } else { 0.0 });
        // 傾きの真ん中の値を、三角形の面へ落とした向き
        let (e, f) = (sub(b, a), sub(c, a));
        let (ee, ef, ff, de, df) = (dot(e, e), dot(e, f), dot(f, f), dot(down, e), dot(down, f));
        let det = ee * ff - ef * ef;
        let flat = [0, 1, 2].map(|k| ((ff * de - ef * df) * e[k] + (ee * df - ef * de) * f[k]) / det.max(f64::MIN_POSITIVE));
        let steady = [sub(b, a), sub(c, b), sub(a, c), sub(mid, a), sub(mid, b), sub(mid, c), flat].iter().any(|u| v.along(*u).has_sign());
        if steady && (0..3).all(|k| seen[k] || edge(p[k], p[(k + 1) % 3], left)) {
            return false;
        }
    }
    let mut level = vec![p];
    for depth in 0..=DEPTH {
        let mut next = Vec::new();
        for [a, b, c] in level {
            if *left == 0 {
                return false;
            }
            *left -= 1;
            let lo = [0, 1, 2].map(|k| a[k].min(b[k]).min(c[k]));
            let hi = [0, 1, 2].map(|k| a[k].max(b[k]).max(c[k]));
            // 値の範囲の分からない所（極・定義されない所）は、今までの切り方に任せる
            let Some(v) = slopes.bound(lo, hi) else { continue };
            if if inside { v.value.hi <= 0.0 } else { v.value.lo > 0.0 } {
                continue;
            }
            next.push([a, b, c]);
        }
        if next.is_empty() {
            return false;
        }
        // 1 段目で半分以上が片付かなければ、分けても同じことが多い。探すほうが速い
        if depth == DEPTH || next.len() > 24 {
            return true;
        }
        level = next
            .into_iter()
            .flat_map(|[a, b, c]| {
                let (x, y, z) = (lerp(a, b, 0.5), lerp(b, c, 0.5), lerp(c, a, 0.5));
                [[a, x, z], [x, b, y], [z, y, c], [x, y, z]]
            })
            .collect();
    }
    true
}

/// 頂点を足す。位置は `p`、ほかの値は `from`（頂点と重み）から
fn push(mesh: &mut Mesh, p: P3, from: &[(u32, f64)]) -> u32 {
    let n = mesh.positions.len();
    let mix = |v: &Vec<f32>| [0, 1, 2].map(|c| from.iter().map(|&(k, w)| w * v[3 * k as usize + c] as f64).sum::<f64>());
    if mesh.normals.len() == n {
        let v = mix(&mesh.normals);
        let l = norm(v);
        mesh.normals.extend(v.map(|x| if l > 0.0 { x / l } else { x } as f32));
    }
    if mesh.grid_coords.len() == n {
        let v = mix(&mesh.grid_coords);
        mesh.grid_coords.extend(v.map(|x| x as f32));
    }
    if mesh.complex.len() == n {
        let v = mix(&mesh.complex);
        mesh.complex.extend(v.map(|x| x as f32));
    }
    mesh.positions.extend(crate::origin::p32(p));
    (n / 3) as u32
}

/// 点を足して三角形を割る。新しくできた三角形の番号を返す（番号は、割った三角形の所と、並びの後ろ）
fn insert(mesh: &mut Mesh, added: Vec<Added>, inside: &mut Vec<bool>, g: &Program, onto: Onto) -> Vec<usize> {
    let mut on_edge: HashMap<(u32, u32), u32> = Default::default();
    let mut middle: HashMap<usize, u32> = Default::default();
    let first = mesh.positions.len() / 3;
    for a in added {
        match a {
            Added::Edge((a, b), p) => {
                let (pa, pb) = (at(mesh, a), at(mesh, b));
                let t = (norm(sub(p, pa)) / norm(sub(pb, pa)).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
                let id = push(mesh, p, &[(a, 1.0 - t), (b, t)]);
                on_edge.insert((a, b), id);
            }
            Added::Middle(t, p) => {
                let v = tri(mesh, t);
                let w = weights(p, v.map(|k| at(mesh, k)));
                let id = push(mesh, p, &[(v[0], w[0]), (v[1], w[1]), (v[2], w[2])]);
                middle.insert(t, id);
            }
        }
    }
    settle(mesh, first, onto);
    let new: Vec<P3> = (first..mesh.positions.len() / 3).map(|k| at(mesh, k as u32)).collect();
    inside.extend(values_of(g)(&new).iter().map(|v| *v <= 0.0));
    let mut fresh = Vec::new();
    for t in 0..mesh.indices.len() / 3 {
        let v = tri(mesh, t);
        let m = [0, 1, 2].map(|k| on_edge.get(&key(v[k], v[(k + 1) % 3])).copied());
        let parts = match middle.get(&t) {
            // 中の点から、割った辺も含めた縁の全部へ扇形に
            Some(&c) => {
                let mut ring = Vec::with_capacity(6);
                for k in 0..3 {
                    ring.push(v[k]);
                    ring.extend(m[k]);
                }
                (0..ring.len()).map(|k| [c, ring[k], ring[(k + 1) % ring.len()]]).collect()
            }
            None if m.iter().all(Option::is_none) => continue,
            None => crate::hidden_cuts::pieces(v, m),
        };
        replace(mesh, t, parts, &mut fresh);
    }
    fresh
}

fn replace(mesh: &mut Mesh, t: usize, parts: Vec<[u32; 3]>, fresh: &mut Vec<usize>) {
    for (i, p) in parts.into_iter().enumerate() {
        if i == 0 {
            mesh.indices[3 * t..3 * t + 3].copy_from_slice(&p);
            fresh.push(t);
        } else {
            mesh.indices.extend_from_slice(&p);
            fresh.push(mesh.indices.len() / 3 - 1);
        }
    }
}

/// 三角形の中の点の、頂点ごとの重み
fn weights(p: P3, [a, b, c]: [P3; 3]) -> [f64; 3] {
    let (e, f, q) = (sub(b, a), sub(c, a), sub(p, a));
    let (ee, ef, ff, qe, qf) = (dot(e, e), dot(e, f), dot(f, f), dot(q, e), dot(q, f));
    let d = ee * ff - ef * ef;
    if !(d > 0.0) {
        return [1.0 / 3.0; 3];
    }
    let (u, v) = ((ff * qe - ef * qf) / d, (ee * qf - ef * qe) / d);
    [1.0 - u - v, u, v]
}

/// 切った後の縁（中と外が混ざる三角形の、境目の弦）が粗い所を割る。`near` は、足した点のまわりの三角形
fn round_rims(mesh: &mut Mesh, g: &Program, inside: &mut Vec<bool>, near: Vec<usize>, onto: Onto, limit: usize) -> bool {
    let mut raw = values_of(g);
    let mut near = near;
    let mut any = false;
    for _ in 0..ROUNDS {
        // 混ざった三角形の、境目の弦の両端
        let mixed: Vec<usize> = near.iter().copied().filter(|&t| tri(mesh, t).iter().any(|&v| inside[v as usize] != inside[mesh.indices[3 * t] as usize])).collect();
        if mixed.is_empty() {
            break;
        }
        let mut ends = Vec::with_capacity(2 * mixed.len());
        for &t in &mixed {
            let v = tri(mesh, t);
            for k in 0..3 {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                if inside[a as usize] != inside[b as usize] {
                    let (a, b) = if inside[a as usize] { (a, b) } else { (b, a) };
                    ends.push((at(mesh, a), at(mesh, b)));
                }
            }
        }
        let all: Vec<P3> = ends.iter().flat_map(|e| [e.0, e.1]).collect();
        let v = raw(&all);
        let ends: Vec<(P3, P3, f64, f64)> = ends.iter().zip(v.chunks_exact(2)).map(|(e, v)| (e.0, e.1, v[0], v[1])).collect();
        let ts = crate::system::edge_cuts(&ends, &mut raw, 12);
        let cuts: Vec<P3> = ends.iter().zip(ts).map(|(e, t)| lerp(e.0, e.1, t)).collect();
        let mids: Vec<P3> = cuts.chunks_exact(2).map(|c| lerp(c[0], c[1], 0.5)).collect();
        let long: Vec<f64> = cuts.chunks_exact(2).map(|c| norm(sub(c[0], c[1]))).collect();
        let v = raw(&mids);
        let d = gradients(g, &mids, 1e-6 * all.chunks_exact(2).map(|e| norm(sub(e[0], e[1]))).fold(0.0, f64::max));
        let mut on_edge: HashMap<(u32, u32), u32> = Default::default();
        let mut add: Vec<(u32, u32)> = Vec::new();
        for (j, &t) in mixed.iter().enumerate() {
            let v3 = tri(mesh, t);
            let [a, b, c] = v3.map(|v| at(mesh, v));
            let (e, f) = (sub(b, a), sub(c, a));
            let n = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
            let l = norm(n);
            if !(l > 0.0) || long[j] <= 1e-6 * norm(e).max(norm(f)) {
                continue;
            }
            // 三角形の面に沿った傾きで、縁までの距離を見積もる
            let n = n.map(|x| x / l);
            let k = dot(d[j], n);
            let along = norm([0, 1, 2].map(|x| d[j][x] - k * n[x]));
            if v[j].abs() > BEND * long[j] * along && v[j].is_finite() {
                for k in 0..3 {
                    let e = key(v3[k], v3[(k + 1) % 3]);
                    if let std::collections::hash_map::Entry::Vacant(s) = on_edge.entry(e) {
                        s.insert(0);
                        add.push(e);
                    }
                }
            }
        }
        if add.is_empty() || mesh.indices.len() / 3 + 4 * add.len() > limit {
            break;
        }
        let added = add.into_iter().map(|(a, b)| Added::Edge((a, b), lerp(at(mesh, a), at(mesh, b), 0.5))).collect();
        near = insert(mesh, added, inside, g, onto);
        any = true;
    }
    any
}

/// `first` 番目からの頂点を `to` の点へ動かす
pub(crate) fn settle(mesh: &mut Mesh, first: usize, to: Onto) {
    let pts: Vec<P3> = mesh.positions[3 * first..].chunks_exact(3).map(crate::origin::abs3).collect();
    mesh.positions.truncate(3 * first);
    mesh.positions.extend(to(&pts).into_iter().flat_map(crate::origin::p32));
}
