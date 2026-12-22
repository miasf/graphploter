//! 曲面の位相を測る（文書 1 `docs/plan-riemann-topology.md` の U0）。
//!
//! 曲面を三角形に分けたとき、頂点の数 $V$・辺の数 $E$・面の数 $F$ から作る $\chi = V - E + F$（オイラー標数）は、
//! どう三角形に分けても同じ値になる。球は 2、トーラスは 0、穴が $g$ 個のドーナツは $2 - 2g$。
//! 連結成分ごとに $\chi$・縁の輪の数・向き付け可能か・3 枚以上の三角形が使う辺の数を数える。
//!
//! **位相は射影する前の形で測る**（計画 2.1）。クラインの壺は 3 次元に入れると自分と交わるが、つながり方は交わりと関係ない。
//! 媒介変数の曲面は格子のつながりで測り、溶接するのは
//! - 向かい合う格子の辺（$u = u_0$ と $u = u_1$、$v$ も同じ）の、同じ位置か逆の位置の点が **n 次元で**一致するもの
//! - 格子の辺が全部 1 点になる所（球の極）
//!
//! だけ。3 次元で重なった点を何でもつなぐと、8 の字型のクラインの壺の自分と交わる所がつながって $\chi$ が狂う。

use crate::mesh::{Domain, Mesh, NdShape};

/// 連結成分 1 つの数
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub chi: i64,
    /// 縁の輪の数
    pub boundaries: usize,
    pub orientable: bool,
    /// 3 枚以上の三角形が使う辺の数
    pub nonmanifold_edges: usize,
    /// 縁の一部が表示範囲の箱の上にある（箱で切れた縁も縁に数える）
    pub cut_by_box: bool,
}

impl Component {
    /// 向き付け可能なら種数 $g = (2 - \chi - b)/2$、不可ならクロスキャップの数 $k = 2 - \chi - b$。
    /// 3 枚以上の三角形が使う辺がある・数が合わない（負・奇数）なら None
    pub fn genus(&self) -> Option<i64> {
        if self.nonmanifold_edges > 0 {
            return None;
        }
        let rest = 2 - self.chi - self.boundaries as i64;
        if self.orientable {
            (rest >= 0 && rest % 2 == 0).then_some(rest / 2)
        } else {
            (rest >= 1).then_some(rest)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topology {
    pub components: Vec<Component>,
}

impl Topology {
    /// 画面に渡す並び: 成分ごとに `[V, E, F, χ, 縁, 向き付け可能 (0/1), 非多様体の辺, 箱で切れた (0/1)]` の 8 個ずつ
    pub fn flatten(&self) -> Vec<f64> {
        self.components
            .iter()
            .flat_map(|c| {
                [c.v as f64, c.e as f64, c.f as f64, c.chi as f64, c.boundaries as f64, f64::from(u8::from(c.orientable)), c.nonmanifold_edges as f64, f64::from(u8::from(c.cut_by_box))]
            })
            .collect()
    }
}

/// 頂点の代表（union-find）
struct Dsu(Vec<u32>);

impl Dsu {
    fn new(n: usize) -> Self {
        Self((0..n as u32).collect())
    }
    fn find(&mut self, mut a: u32) -> u32 {
        while self.0[a as usize] != a {
            let p = self.0[self.0[a as usize] as usize];
            self.0[a as usize] = p;
            a = p;
        }
        a
    }
    fn union(&mut self, a: u32, b: u32) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b) as usize] = a.min(b);
        }
    }
}

fn dist2(points: &[f64], dims: usize, a: u32, b: u32) -> f64 {
    let (a, b) = (a as usize * dims, b as usize * dims);
    (0..dims).map(|k| (points[a + k] - points[b + k]).powi(2)).sum()
}

/// 三角形の一覧（頂点は n 次元。`dims` 個ずつ）の位相を測る。`seams` は溶接してよい頂点の組の候補で、
/// n 次元の距離が `tol` 未満のものだけ溶接する。`on_box` は頂点が表示範囲の箱の面の上にあるか（縁が箱で切れたかを見る）
pub fn measure(points: &[f64], dims: usize, tris: &[u32], seams: &[(u32, u32)], tol: f64, on_box: &dyn Fn(u32) -> bool) -> Topology {
    let count = points.len().checked_div(dims).unwrap_or(0);
    let mut dsu = Dsu::new(count);
    for &(a, b) in seams {
        if dist2(points, dims, a, b) < tol * tol {
            dsu.union(a, b);
        }
    }
    // 三角形を代表の番号にし、つぶれた三角形を捨てる
    let mut faces: Vec<[u32; 3]> = Vec::with_capacity(tris.len() / 3);
    for t in tris.chunks_exact(3) {
        let f = [dsu.find(t[0]), dsu.find(t[1]), dsu.find(t[2])];
        if f[0] != f[1] && f[1] != f[2] && f[0] != f[2] {
            faces.push(f);
        }
    }
    // 重複した三角形を捨てる（いちばん小さい頂点ごとの組に分けて、組の中で比べる。全体を並べ替えるより速い）
    let sorted = |f: &[u32; 3]| {
        let mut s = *f;
        s.sort_unstable();
        s
    };
    let by_min = buckets(count, faces.iter().map(|f| sorted(f)[0]));
    let mut keep = vec![true; faces.len()];
    for list in by_min.lists() {
        if list.len() < 2 {
            continue;
        }
        let mut ks: Vec<([u32; 3], u32)> = list.iter().map(|&k| (sorted(&faces[k as usize]), k)).collect();
        ks.sort_unstable();
        for w in ks.windows(2) {
            if w[0].0 == w[1].0 {
                keep[w[1].1 as usize] = false;
            }
        }
    }
    let faces: Vec<[u32; 3]> = faces.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(f, _)| f).collect();
    // 辺の表: 小さい番号の頂点ごとの組に、(大きい番号, 三角形, 向き)。向きは三角形の中で a → b が小 → 大なら +1
    let half_edges = |f: &[u32; 3]| [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])];
    let by_lo = buckets(count, faces.iter().flat_map(|f| half_edges(f).map(|(a, b)| a.min(b))));
    let mut slots: Vec<(u32, u32, i8)> = vec![(0, 0, 0); faces.len() * 3];
    {
        let mut fill = by_lo.start.clone();
        for (k, f) in faces.iter().enumerate() {
            for (a, b) in half_edges(f) {
                let (lo, hi, dir) = if a < b { (a, b, 1) } else { (b, a, -1) };
                slots[fill[lo as usize] as usize] = (hi, k as u32, dir);
                fill[lo as usize] += 1;
            }
        }
    }
    // 三角形どうしを辺で union-find（連結成分）。辺ごとに使う三角形の数で、縁・内側・非多様体に分ける
    let mut comp = Dsu::new(faces.len());
    // (lo, hi, 最初の三角形, 使う数, 2 枚なら向きが合うための符号の積と 2 枚目)
    let mut edge_list: Vec<(u32, u32, u32, u32, i8, u32)> = Vec::with_capacity(faces.len() * 3 / 2 + 1);
    for lo in 0..count {
        let (s0, s1) = (by_lo.start[lo] as usize, by_lo.start[lo + 1] as usize);
        let group = &mut slots[s0..s1];
        group.sort_unstable_by_key(|e| e.0);
        let mut k = 0;
        while k < group.len() {
            let mut j = k + 1;
            while j < group.len() && group[j].0 == group[k].0 {
                comp.union(group[k].1, group[j].1);
                j += 1;
            }
            // 向きがそろうのは、共有する辺を逆向きに使うとき: s_a · d_a = −s_b · d_b → s_b = −s_a · d_a · d_b
            let (rel, second) = if j - k == 2 { (-(group[k].2 * group[k + 1].2), group[k + 1].1) } else { (0, 0) };
            edge_list.push((lo as u32, group[k].0, group[k].1, (j - k) as u32, rel, second));
            k = j;
        }
    }
    // 成分の番号
    let mut index_of_root = vec![u32::MAX; faces.len()];
    let mut n_comp = 0;
    let face_comp: Vec<usize> = (0..faces.len() as u32)
        .map(|k| {
            let r = comp.find(k) as usize;
            if index_of_root[r] == u32::MAX {
                index_of_root[r] = n_comp;
                n_comp += 1;
            }
            index_of_root[r] as usize
        })
        .collect();
    let mut out = vec![Component { v: 0, e: 0, f: 0, chi: 0, boundaries: 0, orientable: true, nonmanifold_edges: 0, cut_by_box: false }; n_comp as usize];
    for &c in &face_comp {
        out[c].f += 1;
    }
    // 頂点（成分ごとに、使われた代表の頂点）。頂点だけで接する 2 つの成分は、その頂点をそれぞれに数える
    let mut last = vec![usize::MAX; count];
    let mut extra: Vec<(usize, u32)> = Vec::new();
    for (k, f) in faces.iter().enumerate() {
        let c = face_comp[k];
        for &v in f {
            match last[v as usize] {
                l if l == c => {}
                usize::MAX => {
                    last[v as usize] = c;
                    out[c].v += 1;
                }
                _ => extra.push((c, v)),
            }
        }
    }
    extra.sort_unstable();
    extra.dedup();
    for &(c, v) in &extra {
        if last[v as usize] != c {
            out[c].v += 1;
        }
    }
    // 辺・縁・非多様体の辺。向きの隣の表（三角形ごとに 3 つまで）
    let mut adj: Vec<[(u32, i8); 3]> = vec![[(u32::MAX, 0); 3]; faces.len()];
    let mut push_adj = |t: u32, u: u32, rel: i8| {
        if let Some(slot) = adj[t as usize].iter_mut().find(|s| s.0 == u32::MAX) {
            *slot = (u, rel);
        }
    };
    let mut boundary_edges: Vec<(u32, u32, usize)> = Vec::new();
    for &(lo, hi, first, uses, rel, second) in &edge_list {
        let c = face_comp[first as usize];
        out[c].e += 1;
        match uses {
            1 => boundary_edges.push((lo, hi, c)),
            2 => {
                push_adj(first, second, rel);
                push_adj(second, first, rel);
            }
            _ => out[c].nonmanifold_edges += 1,
        }
    }
    let mut sign = vec![0i8; faces.len()];
    let mut stack = Vec::new();
    for s0 in 0..faces.len() {
        if sign[s0] != 0 {
            continue;
        }
        sign[s0] = 1;
        stack.push(s0);
        while let Some(t) = stack.pop() {
            for &(u, rel) in &adj[t] {
                if u == u32::MAX {
                    continue;
                }
                let want = sign[t] * rel;
                if sign[u as usize] == 0 {
                    sign[u as usize] = want;
                    stack.push(u as usize);
                } else if sign[u as usize] != want {
                    out[face_comp[t]].orientable = false;
                }
            }
        }
    }
    // 縁の輪: 縁の辺だけのグラフの連結成分
    let mut ring = Dsu::new(count);
    for &(a, b, _) in &boundary_edges {
        ring.union(a, b);
    }
    let mut counted = vec![false; count];
    for &(a, b, c) in &boundary_edges {
        let r = ring.find(a) as usize;
        if !counted[r] {
            counted[r] = true;
            out[c].boundaries += 1;
        }
        if on_box(a) && on_box(b) {
            out[c].cut_by_box = true;
        }
    }
    for c in &mut out {
        c.chi = c.v as i64 - c.e as i64 + c.f as i64;
    }
    Topology { components: out }
}

/// 番号（0〜n−1）ごとの組（CSR）。`start[k]..start[k+1]` が番号 k の組の、並べた中の範囲
struct Buckets {
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Buckets {
    fn lists(&self) -> impl Iterator<Item = &[u32]> {
        self.start.windows(2).map(|w| &self.items[w[0] as usize..w[1] as usize])
    }
}

/// 要素 i の番号が keys の i 番目のとき、番号ごとの組
fn buckets(n: usize, keys: impl Iterator<Item = u32> + Clone) -> Buckets {
    let mut start = vec![0u32; n + 1];
    for k in keys.clone() {
        start[k as usize + 1] += 1;
    }
    for k in 0..n {
        start[k + 1] += start[k];
    }
    let mut fill = start.clone();
    let mut items = vec![0u32; start[n] as usize];
    for (i, k) in keys.enumerate() {
        items[fill[k as usize] as usize] = i as u32;
        fill[k as usize] += 1;
    }
    Buckets { start, items }
}

/// 頂点が表示範囲の箱の面の上か外にあるか（3 次元の座標。箱の幅の 10⁻⁴ まで）。
/// 陰関数のメッシュは箱より少し広く作って描画側で切るので、箱で切れた縁は箱の少し外にある
fn on_box_face(p: [f64; 3], dom: Domain) -> bool {
    (0..3).any(|a| {
        let eps = 1e-4 * (dom.hi[a] - dom.lo[a]);
        p[a] <= dom.lo[a] + eps || p[a] >= dom.hi[a] - eps
    })
}

/// 媒介変数の曲面（[`NdShape`]）の位相。立体（媒介変数 3 つ）・曲線は None。
/// 細かくした曲面（[`NdShape::tris`]）も、一様な格子（曲面ごとに m × m 個の点。必ず先頭に並んでいる）で測る。
/// 細かくした三角形は向かい合う辺で点の位置がそろわない（片側だけ細かくする）ので、継ぎ目を溶接できないため
pub fn measure_shape(shape: &NdShape) -> Option<Topology> {
    let (m, _) = shape.grid.as_ref()?;
    let m = *m;
    if shape.solid || m < 2 {
        return None;
    }
    let d = shape.dims;
    let count = shape.points.len() / d;
    let base = shape.tris.as_ref().map_or(count, |(b, _)| *b);
    let blocks = base / (m * m);
    let finite = |k: u32| shape.points[k as usize * d..(k as usize + 1) * d].iter().all(|v| v.is_finite());
    // 一様な格子の三角形（射影の前の点の番号）。定義されない点を使う三角形は捨てる
    let mut tris = Vec::with_capacity(blocks * (m - 1) * (m - 1) * 6);
    for b in 0..blocks {
        let at = |j: usize, i: usize| (b * m * m + j * m + i) as u32;
        for j in 0..m - 1 {
            for i in 0..m - 1 {
                let (a, bb, c, e) = (at(j, i), at(j, i + 1), at(j + 1, i), at(j + 1, i + 1));
                for t in [[a, bb, e], [a, e, c]] {
                    if t.iter().all(|&k| finite(k)) {
                        tris.extend_from_slice(&t);
                    }
                }
            }
        }
    }
    // 点の大きさの目安（溶接の許し: n 次元の箱の対角線の 10⁻⁶）
    let mut lo = vec![f64::INFINITY; d];
    let mut hi = vec![f64::NEG_INFINITY; d];
    for p in shape.points[..base * d].chunks_exact(d).filter(|p| p.iter().all(|v| v.is_finite())) {
        for k in 0..d {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let diag = (0..d).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
    if !diag.is_finite() || diag == 0.0 {
        return None;
    }
    let tol = 1e-6 * diag;
    let points = &shape.points[..base * d];
    let mut seams = Vec::new();
    for b in 0..blocks {
        let at = |j: usize, i: usize| (b * m * m + j * m + i) as u32;
        // 格子の 4 つの辺（u 最小・u 最大・v 最小・v 最大）の点の並び
        let sides: [Vec<u32>; 4] = [
            (0..m).map(|j| at(j, 0)).collect(),
            (0..m).map(|j| at(j, m - 1)).collect(),
            (0..m).map(|i| at(0, i)).collect(),
            (0..m).map(|i| at(m - 1, i)).collect(),
        ];
        // (1) 向かい合う辺の、同じ位置か逆の位置の点（n 次元で一致するものだけ、measure が溶接する）
        for (x, y) in [(&sides[0], &sides[1]), (&sides[2], &sides[3])] {
            for k in 0..m {
                seams.push((x[k], y[k]));
                seams.push((x[k], y[m - 1 - k]));
            }
        }
        // (2) 全部が 1 点に集まる辺（球の極）
        for side in &sides {
            if side.iter().all(|&p| finite(p) && finite(side[0]) && dist2(points, d, side[0], p) < tol * tol) {
                seams.extend(side.iter().skip(1).map(|&p| (side[0], p)));
            }
        }
    }
    // 媒介変数の曲面は表示範囲の箱で切っていない（切るのは描画側）ので、箱で切れた縁は無い
    Some(measure(points, d, &tris, &seams, tol, &|_| false))
}

/// 陰関数のメッシュ（頂点を共有している）の位相。表示範囲の箱の上にある縁は「箱で切れた」とする
pub fn measure_mesh(mesh: &Mesh, dom: Domain) -> Topology {
    let points: Vec<f64> = mesh.positions.iter().map(|&v| f64::from(v)).collect();
    let on_box = |k: u32| {
        let p = &points[k as usize * 3..k as usize * 3 + 3];
        on_box_face([p[0], p[1], p[2]], dom)
    };
    // 陰関数のメッシュは頂点を共有しているが、部品の継ぎ目で同じ位置の頂点が 2 つある所は溶接する（位置が完全に同じものだけ）
    let seams = exact_duplicates(&mesh.positions);
    measure(&points, 3, &mesh.indices, &seams, 1e-30, &on_box)
}

/// 位置がビットまで同じ頂点の組
fn exact_duplicates(positions: &[f32]) -> Vec<(u32, u32)> {
    let mut keys: Vec<([u32; 3], u32)> = positions.chunks_exact(3).enumerate().map(|(k, p)| ([p[0].to_bits(), p[1].to_bits(), p[2].to_bits()], k as u32)).collect();
    keys.sort_unstable();
    keys.windows(2).filter(|w| w[0].0 == w[1].0).map(|w| (w[0].1, w[1].1)).collect()
}

/// 絡み数を数える射影の向き（固定。座標軸や座標面に沿った向きを避けた、ばらばらの向き）。
/// 交わる所が線分の端に近すぎる・平行に近いときは、次の向きでやり直す
const LINK_DIRECTIONS: [[f64; 3]; 5] = [
    [0.267_948_3, 0.534_234_7, 0.801_779_1],
    [-0.618_034_0, 0.211_324_9, 0.756_928_4],
    [0.414_213_6, -0.707_106_8, 0.317_837_2],
    [0.886_226_9, 0.173_648_2, -0.429_515_8],
    [-0.141_421_4, -0.909_297_4, 0.391_335_5],
];

/// 射影で交わる所 1 つ（文書 1 の U3・U4。[`crossings`]）。`over`・`under` は上・下を通る側の (曲線の番号, 線分の番号, 線分の中の位置 0〜1)。
/// 線分 k は点 k から点 k + 1 へ（閉じた折れ線なら、最後の線分は最後の点から最初の点へ）。
/// `sign` は交差の符号 $\operatorname{sign}\left(d \cdot (\text{上の線分の向き} \times \text{下の線分の向き})\right)$。
/// 2 本の曲線のあいだの交差の符号の合計の半分が絡み数
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub over: (usize, usize, f64),
    pub under: (usize, usize, f64),
    pub sign: i64,
}

/// 交わる所を数えられなかった理由（[`crossings`] の `strict` のときだけ）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingFail {
    /// 交わる所が線分の端に近すぎる・2 本の線分が平行に重なる（別の向きでやり直す）
    Degenerate,
    /// 交わる所の高さが同じ（曲線どうしが 3 次元で交わっている）
    Touching,
}

/// 折れ線の線分 1 本（射影した平面の座標 u・v、向き d の高さ、射影した線分を囲む箱）
struct FlatSeg {
    curve: usize,
    index: usize,
    p: [f64; 3],
    q: [f64; 3],
    u: [f64; 2],
    v: [f64; 2],
    hu: f64,
    hv: f64,
    bbox: [f64; 4],
}

/// 折れ線 `curves` を向き `d` に垂直な平面へ射影したときの、線分どうしが交わる所（文書 1 の U4。U3 の絡み数の数え方から切り出した）。
///
/// - `closed`: 最後の点から最初の点へも線分でつなぐ（最後の点 = 最初の点でもよい。長さ 0 の線分は使わない）
/// - `with_self`: 同じ曲線の線分どうし（自分との交差）も数える。端の点（位置がビットまで同じ点）を共有する線分どうしは見ない
/// - `strict`: 交わる所が線分の端に近すぎる・平行に重なるなら `Degenerate`、高さが同じなら `Touching` を返す（絡み数は別の向きでやり直す）。
///   偽なら、そういう所は数えずに続ける（結び目の図。線分の位置は半開区間 [0, 1) で、つなぎ目の交差を 2 回数えない）
///
/// 線分の組は、射影した線分を囲む箱の横の範囲で並べて、重なるものだけを調べる
pub fn crossings(curves: &[&[[f64; 3]]], d: [f64; 3], closed: bool, with_self: bool, strict: bool) -> Result<Vec<Crossing>, CrossingFail> {
    use crate::tube::{cross, dot, sub};
    let size = curves.iter().flat_map(|c| c.iter()).flat_map(|p| p.iter()).fold(0.0f64, |m, v| m.max(v.abs())).max(1e-300);
    let l = dot(d, d).sqrt();
    let d = [d[0] / l, d[1] / l, d[2] / l];
    // 射影の平面の正規直交の向き e1, e2
    let e1 = {
        let c = cross(d, if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
        let l = dot(c, c).sqrt();
        [c[0] / l, c[1] / l, c[2] / l]
    };
    let e2 = cross(d, e1);
    let mut segs = Vec::new();
    for (c, p) in curves.iter().enumerate() {
        let n = p.len();
        let count = if closed { n } else { n.saturating_sub(1) };
        for i in 0..count {
            let (a, b) = (p[i], p[(i + 1) % n]);
            if dot(sub(b, a), sub(b, a)) <= (1e-14 * size).powi(2) {
                continue;
            }
            let (u, v) = ([dot(a, e1), dot(a, e2)], [dot(b, e1), dot(b, e2)]);
            let bbox = [u[0].min(v[0]), u[0].max(v[0]), u[1].min(v[1]), u[1].max(v[1])];
            segs.push(FlatSeg { curve: c, index: i, p: a, q: b, u, v, hu: dot(a, d), hv: dot(b, d), bbox });
        }
    }
    let mut order: Vec<usize> = (0..segs.len()).collect();
    order.sort_by(|&i, &j| segs[i].bbox[0].total_cmp(&segs[j].bbox[0]));
    let edge = 1e-9;
    let mut out = Vec::new();
    for (k, &i) in order.iter().enumerate() {
        let pa = &segs[i];
        for &j in &order[k + 1..] {
            let pb = &segs[j];
            if pb.bbox[0] > pa.bbox[1] {
                break;
            }
            if pa.bbox[3] < pb.bbox[2] || pb.bbox[3] < pa.bbox[2] {
                continue;
            }
            if pa.curve == pb.curve && (!with_self || pa.p == pb.p || pa.p == pb.q || pa.q == pb.p || pa.q == pb.q) {
                continue;
            }
            let r = [pa.v[0] - pa.u[0], pa.v[1] - pa.u[1]];
            let s = [pb.v[0] - pb.u[0], pb.v[1] - pb.u[1]];
            let den = r[0] * s[1] - r[1] * s[0];
            let w = [pb.u[0] - pa.u[0], pb.u[1] - pa.u[1]];
            let lr = (r[0] * r[0] + r[1] * r[1]).sqrt();
            let ls = (s[0] * s[0] + s[1] * s[1]).sqrt();
            if den.abs() <= 1e-9 * lr * ls {
                // 平行に近い: 重なっていれば、この向きは使えない
                let gap = (w[0] * r[1] - w[1] * r[0]).abs() / lr.max(1e-300);
                if strict && gap <= 1e-9 * size {
                    return Err(CrossingFail::Degenerate);
                }
                continue;
            }
            let ta = (w[0] * s[1] - w[1] * s[0]) / den;
            let tb = (w[0] * r[1] - w[1] * r[0]) / den;
            if strict {
                if ta < -edge || ta > 1.0 + edge || tb < -edge || tb > 1.0 + edge {
                    continue;
                }
                if ta < edge || ta > 1.0 - edge || tb < edge || tb > 1.0 - edge {
                    return Err(CrossingFail::Degenerate); // 線分の端に近すぎる
                }
            } else if !(0.0..1.0).contains(&ta) || !(0.0..1.0).contains(&tb) {
                continue;
            }
            let ha = pa.hu + (pa.hv - pa.hu) * ta;
            let hb = pb.hu + (pb.hv - pb.hu) * tb;
            if (ha - hb).abs() <= 1e-12 * size {
                if strict {
                    return Err(CrossingFail::Touching);
                }
                continue;
            }
            let (a, b) = ((pa.curve, pa.index, ta), (pb.curve, pb.index, tb));
            let (over, under, dover, dunder) = if ha > hb { (a, b, sub(pa.q, pa.p), sub(pb.q, pb.p)) } else { (b, a, sub(pb.q, pb.p), sub(pa.q, pa.p)) };
            out.push(Crossing { over, under, sign: dot(d, cross(dover, dunder)).signum() as i64 });
        }
    }
    Ok(out)
}

/// 2 本の閉じた折れ線（最後の点から最初の点へも線分でつなぐ。最後の点 = 最初の点でもよい）の絡み数（文書 1 の U3）。
///
/// 向き d に垂直な平面へ射影し、a の線分と b の線分が交わる所を全部数える（[`crossings`]）。交わる所ごとに、
/// $\operatorname{sign}\left(d \cdot (\text{上の線分の向き} \times \text{下の線分の向き})\right)$。
/// 合計は絡み数の 2 倍（ガウスの絡み数の積分 $\frac{1}{4\pi}\oint\oint \frac{(\mathbf r_1 - \mathbf r_2)\cdot(d\mathbf r_1 \times d\mathbf r_2)}{|\mathbf r_1 - \mathbf r_2|^3}$ と同じ符号）。
/// 交わる所が線分の端に近すぎる・平行に近いなら、別の向きでやり直す。2 本が交わっている（交わる所の高さが同じ）なら誤り
pub fn linking_number(a: &[[f64; 3]], b: &[[f64; 3]]) -> Result<i64, String> {
    if a.len() < 3 || b.len() < 3 {
        return Err("絡み数の曲線の点が少なすぎます".into());
    }
    let mut touching = false;
    for d in LINK_DIRECTIONS {
        match crossings(&[a, b], d, true, false, true) {
            Ok(cs) => {
                let total: i64 = cs.iter().map(|c| c.sign).sum();
                if total % 2 != 0 {
                    return Err("絡み数を数えられませんでした（交わる所の符号の合計が奇数）".into());
                }
                return Ok(total / 2);
            }
            Err(CrossingFail::Touching) => touching = true,
            Err(CrossingFail::Degenerate) => {}
        }
    }
    Err(if touching { "2 本の曲線が交わっています（絡み数は、交わらない 2 本の閉じた曲線で数えます）".into() } else { "絡み数を数えられませんでした（どの向きに射影しても、交わる所が線分の端に重なりました）".into() })
}

/// 辺の貼り合わせの文字列（多角形の辺を順に読んだ文字。逆向きの辺は `inverse = true`）の分類（文書 1 の U1）
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glued {
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub chi: i64,
    pub orientable: bool,
    /// 縁の輪の数（[`classify`] ではいつも 0）
    pub boundaries: usize,
}

impl Glued {
    /// 分類の名前（閉曲面の分類定理: 球・穴 g 個のトーラス・射影平面 k 個の連結和）。縁があれば、円板・円柱・メビウスの帯か、「…から円板を b 個除いた形」
    pub fn name(&self) -> String {
        match (self.boundaries, self.chi, self.orientable) {
            (0, ..) => {}
            (1, 1, true) => return "円板".into(),
            (2, 0, true) => return "円柱".into(),
            (1, 0, false) => return "メビウスの帯".into(),
            (b, chi, orientable) => {
                let closed = Glued { chi: chi + b as i64, boundaries: 0, orientable, ..*self };
                return format!("{}から円板を {b} 個除いた形", closed.name());
            }
        }
        if self.orientable {
            match (2 - self.chi) / 2 {
                0 => "球".into(),
                1 => "トーラス（穴 1 個）".into(),
                g => format!("穴 {g} 個のトーラス"),
            }
        } else {
            match 2 - self.chi {
                1 => "射影平面（クロスキャップ 1 個）".into(),
                2 => "クラインの壺（クロスキャップ 2 個）".into(),
                k => format!("クロスキャップ {k} 個（射影平面 {k} 個の連結和）"),
            }
        }
    }
}

/// 多角形 1 枚の辺を、同じ文字どうし矢印の向きに合わせて貼った曲面の $\chi = V - E + F$ と向き付け可能か。
/// 頂点は多角形の角 n 個を、貼り合わせで同じになる組に union-find でまとめた数。
/// 各文字はちょうど 2 回（縁の無い閉曲面）。そうでなければ誤り
pub fn classify(word: &[(char, bool)]) -> Result<Glued, String> {
    glue_word(word, false)
}

/// [`classify`] で、1 回だけの文字を縁として数える（円柱 `a b a⁻¹ c`・メビウスの帯 `a b a c`。文書 27 の NQ3）
pub fn classify_with_boundary(word: &[(char, bool)]) -> Result<Glued, String> {
    glue_word(word, true)
}

fn glue_word(word: &[(char, bool)], open: bool) -> Result<Glued, String> {
    let n = word.len();
    if n == 0 {
        return Err("surface の中に、辺の文字（a や b⁻¹）を書いてください".into());
    }
    let mut letters: Vec<char> = Vec::new();
    for &(c, _) in word {
        if !letters.contains(&c) {
            letters.push(c);
        }
    }
    let mut dsu = Dsu::new(n);
    let mut orientable = true;
    let mut free = Vec::new();
    for &c in &letters {
        let at: Vec<usize> = (0..n).filter(|&i| word[i].0 == c).collect();
        if open && at.len() == 1 {
            free.push(at[0]);
            continue;
        }
        if at.len() != 2 {
            return Err(format!("surface の各文字は 2 回ずつ書いてください（{c} は {} 回）", at.len()));
        }
        // 辺 i は角 i → 角 i+1。逆向きの辺なら、矢印の始点が角 i+1
        let ends = |i: usize| if word[i].1 { ((i + 1) % n, i) } else { (i, (i + 1) % n) };
        let ((t0, h0), (t1, h1)) = (ends(at[0]), ends(at[1]));
        dsu.union(t0 as u32, t1 as u32);
        dsu.union(h0 as u32, h1 as u32);
        // 同じ向きで 2 回出る文字があれば、向き付けできない
        if word[at[0]].1 == word[at[1]].1 {
            orientable = false;
        }
    }
    let v = (0..n as u32).filter(|&i| dsu.find(i) == i).count();
    let (e, f) = (letters.len(), 1);
    // 縁の頂点には縁の辺の端がちょうど 2 つ集まるので、縁の辺だけのグラフの連結成分が、縁の輪
    let mut ring = Dsu::new(n);
    let ends: Vec<(u32, u32)> = free.iter().map(|&i| (dsu.find(i as u32), dsu.find(((i + 1) % n) as u32))).collect();
    ends.iter().for_each(|&(a, b)| ring.union(a, b));
    let mut roots: Vec<u32> = ends.iter().map(|&(a, _)| ring.find(a)).collect();
    roots.sort_unstable();
    roots.dedup();
    Ok(Glued { v, e, f, chi: v as i64 - e as i64 + f as i64, orientable, boundaries: roots.len() })
}
