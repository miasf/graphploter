//! 大きい図形と一緒に描いた、見えないほど小さい部分（$((x-1)^2+y^2-10^{-6})(x^2+y^2-4)=0$ の小さい円）の場所を知らせる。
//! 図形の全体が小さいとき・遠いときは [`crate::near`]（寄るボタン）。

use crate::mesh::{Domain, Mesh};

type P3 = [f64; 3];

/// 見えない大きさとみなす、表示範囲の 1 辺との比（画面で 3 画素ほど）
const SMALL: f64 = 1.0 / 300.0;
/// 小さい部分の辺の長さの、表示範囲の 1 辺との比（ふつうの部分の辺を、つなぐ前に外す）
const EDGE: f64 = 1.0 / 1500.0;
/// 場所を書く数
const LISTED: usize = 3;

/// 小さい部分 1 つ: 真ん中と幅
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Speck {
    pub center: P3,
    pub width: f64,
}

fn root(up: &mut [usize], mut k: usize) -> usize {
    while up[k] != k {
        up[k] = up[up[k]];
        k = up[k];
    }
    k
}

/// 頂点の座標（ビットまで同じものを 1 つに）と、辺でつないだかたまり
#[derive(Default)]
struct Pieces {
    index: crate::adaptive::HashMap<[u32; 3], usize>,
    pts: Vec<P3>,
    up: Vec<usize>,
    /// 頂点ごとの辺の数
    degree: Vec<usize>,
}

impl Pieces {
    fn add(&mut self, p: &[f32]) -> usize {
        let key = [p[0], p[1], p[2]].map(f32::to_bits);
        let (pts, up, degree) = (&mut self.pts, &mut self.up, &mut self.degree);
        *self.index.entry(key).or_insert_with(|| {
            pts.push(crate::origin::abs3(p));
            up.push(up.len());
            degree.push(0);
            pts.len() - 1
        })
    }

    fn join(&mut self, a: usize, b: usize) {
        self.degree[a] += 1;
        self.degree[b] += 1;
        let (a, b) = (root(&mut self.up, a), root(&mut self.up, b));
        self.up[a] = b;
    }

    /// 閉じている（端のほとんど無い）、`limit` より小さいかたまり
    fn closed(mut self, limit: f64) -> Vec<Speck> {
        // f32 に丸めて長さの無くなった辺は抜けているので、端が少し（頂点の 1/4 まで）あってもよい
        let mut boxes: std::collections::BTreeMap<usize, (P3, P3, usize, usize)> = Default::default();
        for k in 0..self.pts.len() {
            let r = root(&mut self.up, k);
            let e = boxes.entry(r).or_insert(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3], 0, 0));
            for c in 0..3 {
                e.0[c] = e.0[c].min(self.pts[k][c]);
                e.1[c] = e.1[c].max(self.pts[k][c]);
            }
            e.2 += 1;
            e.3 += usize::from(self.degree[k] < 2);
        }
        boxes
            .into_values()
            .filter(|b| b.2 >= 8 && 4 * b.3 <= b.2)
            .map(|(lo, hi, ..)| Speck { center: [0, 1, 2].map(|c| 0.5 * (lo[c] + hi[c])), width: (0..3).map(|c| hi[c] - lo[c]).fold(0.0, f64::max) })
            .filter(|s| s.width > 0.0 && s.width <= limit)
            .collect()
    }
}

/// まわり（表示範囲の 1 辺の 1/80）に、ほかの部分が無いものだけ。細い輪・とがった先が格子で途切れた切れ端は、小さい図形ではない
fn alone(found: &mut Vec<Speck>, positions: &[f32], side: f64) {
    if found.is_empty() {
        return;
    }
    // 小さい部分も頂点も多いことがある（細かい波）ので、近い升だけを見る
    let reach = side / 80.0;
    let key = |p: P3| p.map(|v| (v / reach).floor() as i64);
    let mut cells: crate::adaptive::HashMap<[i64; 3], Vec<usize>> = Default::default();
    for (k, f) in found.iter().enumerate() {
        let c = key(f.center);
        for d in 0..27 {
            cells.entry([c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1]).or_default().push(k);
        }
    }
    let mut crowded = vec![false; found.len()];
    for p in positions.chunks_exact(3).filter(|p| p[0].is_finite()).map(crate::origin::abs3) {
        for &k in cells.get(&key(p)).into_iter().flatten().filter(|&&k| !crowded[k]).collect::<Vec<_>>() {
            let far = (0..3).map(|c| (p[c] - found[k].center[c]).abs()).fold(0.0, f64::max);
            crowded[k] = far > found[k].width && far < reach;
        }
    }
    let mut crowded = crowded.iter();
    found.retain(|_| crowded.next() == Some(&false));
}

fn length(a: &[f32], b: &[f32]) -> f64 {
    (0..3).map(|c| (a[c] as f64 - b[c] as f64).powi(2)).sum::<f64>().sqrt()
}

/// 2D の曲線（2 点と NaN の組の列）の中の、小さい閉じた曲線と、その線分
pub(crate) fn loops_2d(line: &[f32], dom: Domain) -> (Vec<Speck>, Vec<f32>) {
    let side = (0..2).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max);
    let lines = crate::system::segments(line);
    let segs: Vec<&[f32; 9]> = lines.iter().filter(|s| s[..3] != s[3..6] && length(&s[..3], &s[3..6]) <= EDGE * side).collect();
    let mut all = Pieces::default();
    for s in &segs {
        let (a, b) = (all.add(&s[..3]), all.add(&s[3..6]));
        all.join(a, b);
    }
    let mut found = all.closed(SMALL * side);
    alone(&mut found, line, side);
    let inside = |s: &[f32]| found.iter().any(|f| (0..2).all(|c| (crate::origin::abs64(s[c], c) - f.center[c]).abs() <= f.width));
    let own = segs.iter().filter(|s| inside(&s[..])).flat_map(|s| s.iter().copied()).collect();
    (found, own)
}

/// 3D の面の中の、小さい閉じた面
pub(crate) fn balls_3d(mesh: &Mesh, dom: Domain) -> Vec<Speck> {
    let side = (0..3).map(|c| dom.hi[c] - dom.lo[c]).fold(0.0, f64::max);
    let at = |k: u32| &mesh.positions[3 * k as usize..3 * k as usize + 3];
    let mut all = Pieces::default();
    for t in mesh.indices.chunks_exact(3) {
        let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
        if length(a, b).max(length(b, c)).max(length(c, a)) <= EDGE * side {
            let k = [a, b, c].map(|p| all.add(p));
            all.join(k[0], k[1]);
            all.join(k[1], k[2]);
            all.join(k[2], k[0]);
        }
    }
    // 面のかたまりが、少しの三角形だけの切れ端でないこと
    let mut found = all.closed(SMALL * side);
    alone(&mut found, &mesh.positions, side);
    found.retain(|f| mesh.positions.chunks_exact(3).filter(|p| (0..3).all(|c| (crate::origin::abs64(p[c], c) - f.center[c]).abs() <= f.width)).take(8).count() == 8);
    found
}

/// 説明に足す文。`what` は「閉じた曲線」「閉じた面」、`dims` は座標の数
pub(crate) fn note(found: &[Speck], what: &str, dims: usize) -> String {
    if found.is_empty() {
        return String::new();
    }
    let place = |s: &Speck| {
        // 真ん中は、幅の 1/10 の桁まで
        let digits = (1.0 - s.width.log10().floor()).max(0.0) as usize;
        let text = |v: f64| {
            let t = format!("{v:.digits$}");
            let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t };
            if t == "-0" { "0".to_string() } else { t.replace('-', "−") }
        };
        format!("({}) のまわり、幅 約 {}", s.center[..dims].iter().map(|v| text(*v)).collect::<Vec<_>>().join(", "), text(s.width))
    };
    let more = if found.len() > LISTED { format!(" ほか、全部で {} 個", found.len()) } else { String::new() };
    format!("（とても小さい{what}を含む: {}{more}）", found.iter().take(LISTED).map(place).collect::<Vec<_>>().join("／"))
}
