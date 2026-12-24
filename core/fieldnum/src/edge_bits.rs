//! 格子の頂点と辺のビット・情報の量（文書 32 の BA11）。式を知らない純粋な関数だけを置く。
//!
//! 頂点は (i, j)（0 ≤ i ≤ w, 0 ≤ j ≤ h）、番号は下の行から。辺は、横の辺（(i, j)—(i+1, j)）の全部、縦の辺の全部の順。
//! 四角は左下の頂点 (i, j) で呼ぶ。四角の値 = 4 辺の XOR

/// 格子の大きさ（四角の数）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
}

impl Grid {
    pub fn vertices(&self) -> usize {
        (self.w + 1) * (self.h + 1)
    }

    pub fn vertex(&self, i: usize, j: usize) -> usize {
        j * (self.w + 1) + i
    }

    /// 頂点の番号から (i, j)
    pub fn at(&self, v: usize) -> [usize; 2] {
        [v % (self.w + 1), v / (self.w + 1)]
    }

    /// 辺の両端（右・上のほうが後）
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let across = (0..=self.h).flat_map(|j| (0..self.w).map(move |i| (i, j))).map(|(i, j)| (self.vertex(i, j), self.vertex(i + 1, j)));
        let up = (0..self.h).flat_map(|j| (0..=self.w).map(move |i| (i, j))).map(|(i, j)| (self.vertex(i, j), self.vertex(i, j + 1)));
        across.chain(up).collect()
    }

    /// (i, j) から右への辺の番号
    pub fn right(&self, i: usize, j: usize) -> usize {
        j * self.w + i
    }

    /// (i, j) から上への辺の番号
    pub fn up(&self, i: usize, j: usize) -> usize {
        self.w * (self.h + 1) + j * (self.w + 1) + i
    }

    /// 四角の 4 辺（下・右・上・左）
    pub fn sides(&self, i: usize, j: usize) -> [usize; 4] {
        [self.right(i, j), self.up(i + 1, j), self.right(i, j + 1), self.up(i, j)]
    }

    /// 四角の値（下の行から）
    pub fn squares(&self, edges: &[bool]) -> Vec<bool> {
        (0..self.h).flat_map(|j| (0..self.w).map(move |i| (i, j))).map(|(i, j)| self.sides(i, j).iter().fold(false, |a, e| a ^ edges[*e])).collect()
    }

    /// 長方形（左下の角 `a`・右上の角 `b`）の周りを、左下から左回りに 1 周する道: (辺, 着く頂点)。幅か高さが 0 なら、行って戻る道
    pub fn rim(&self, a: [usize; 2], b: [usize; 2]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = (a[0]..b[0]).map(|i| (self.right(i, a[1]), self.vertex(i + 1, a[1]))).collect();
        out.extend((a[1]..b[1]).map(|j| (self.up(b[0], j), self.vertex(b[0], j + 1))));
        out.extend((a[0]..b[0]).rev().map(|i| (self.right(i, b[1]), self.vertex(i, b[1]))));
        out.extend((a[1]..b[1]).rev().map(|j| (self.up(a[0], j), self.vertex(a[0], j))));
        out
    }
}

/// 頂点の値から作った辺の値（両端の XOR）
pub fn from_vertices(g: Grid, bits: &[bool]) -> Vec<bool> {
    g.edges().iter().map(|(a, b)| bits[*a] ^ bits[*b]).collect()
}

/// 辺の値が、頂点の値の XOR で書けるなら、その 1 つ（左下の頂点が 0 のもの。もう 1 つは全部の反転）。四角の値が 1 つでも 1 なら `None`
pub fn potential(g: Grid, edges: &[bool]) -> Option<Vec<bool>> {
    let mut out = vec![false; g.vertices()];
    for j in 0..=g.h {
        for i in 0..=g.w {
            out[g.vertex(i, j)] = match (i, j) {
                (0, 0) => false,
                (0, _) => out[g.vertex(0, j - 1)] ^ edges[g.up(0, j - 1)],
                _ => out[g.vertex(i - 1, j)] ^ edges[g.right(i - 1, j)],
            };
        }
    }
    (from_vertices(g, &out) == edges).then_some(out)
}

/// 出てくる回数から、情報の量 −Σ p log₂ p（ビット）を「整数 a − Σ (c/N) log₂ c」に分けたもの: N = 2ᵃ、c は 2 のべきでない奇数の部分を残した回数。
/// 返すのは (有理数の部分 × N, [(c, c の奇数の部分)])
pub fn information(counts: &[usize]) -> (i64, Vec<(usize, usize)>) {
    let all: usize = counts.iter().sum();
    let log = |v: usize| i64::from(v.trailing_zeros());
    // −Σ (c/N)(log₂ c − log₂ N)、log₂ c = (2 のべき) + log₂(奇数の部分)
    let whole = counts.iter().filter(|c| **c > 0).map(|c| *c as i64 * (log(all) - log(*c))).sum();
    let odd = counts.iter().filter(|c| **c > 0).map(|c| (*c, c >> c.trailing_zeros())).filter(|(_, o)| *o > 1).collect();
    (whole, odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: Grid = Grid { w: 4, h: 3 };

    fn some_bits(n: usize, mut s: u64) -> Vec<bool> {
        (0..n).map(|_| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); s >> 63 == 1 }).collect()
    }

    #[test]
    fn numbering() {
        let e = G.edges();
        assert_eq!(e.len(), 4 * 4 + 3 * 5);
        assert_eq!(e[G.right(2, 1)], (G.vertex(2, 1), G.vertex(3, 1)));
        assert_eq!(e[G.up(4, 2)], (G.vertex(4, 2), G.vertex(4, 3)));
        assert_eq!(G.at(G.vertex(3, 2)), [3, 2]);
        // 周りの道は、つながって左下に戻る
        let mut at = G.vertex(0, 0);
        for (k, v) in G.rim([0, 0], [4, 3]) {
            assert!(e[k] == (at, v) || e[k] == (v, at));
            at = v;
        }
        assert_eq!((at, G.rim([0, 0], [4, 3]).len()), (0, 14));
        assert_eq!(G.rim([1, 1], [1, 1]), []);
    }

    /// 頂点から作った辺は、どの四角も 0。頂点を全部反転しても同じ。頂点の値に戻せる
    #[test]
    fn edges_from_vertices() {
        for s in 1..30 {
            let bits = some_bits(G.vertices(), s);
            let e = from_vertices(G, &bits);
            assert!(G.squares(&e).iter().all(|v| !v));
            assert!(!G.rim([1, 0], [3, 2]).iter().fold(false, |a, (k, _)| a ^ e[*k]));
            assert_eq!(from_vertices(G, &bits.iter().map(|b| !b).collect::<Vec<_>>()), e);
            assert_eq!(potential(G, &e).unwrap(), bits.iter().map(|b| b ^ bits[0]).collect::<Vec<_>>());
        }
    }

    /// 頂点に集まる辺を全部反転しても四角は同じ。辺を 1 本反転すると、両側（端の辺なら片側）の四角だけが変わる
    #[test]
    fn flips() {
        let e = some_bits(G.edges().len(), 7);
        let before = G.squares(&e);
        assert!(potential(G, &e).is_none());
        for v in 0..G.vertices() {
            let f: Vec<bool> = G.edges().iter().zip(&e).map(|((a, b), x)| x ^ (*a == v || *b == v)).collect();
            assert_eq!(G.squares(&f), before);
        }
        for k in 0..e.len() {
            let mut f = e.clone();
            f[k] ^= true;
            let changed = G.squares(&f).iter().zip(&before).filter(|(a, b)| a != b).count();
            let [(a, _), (_, b)] = [G.edges()[k]; 2];
            let ([i, j], [p, q]) = (G.at(a), G.at(b));
            let outer = j == q && (j == 0 || j == G.h) || i == p && (i == 0 || i == G.w);
            assert_eq!(changed, if outer { 1 } else { 2 });
            assert!(potential(G, &f) != potential(G, &e) || potential(G, &f).is_none());
        }
    }

    /// 周りの XOR = 中の四角の値の XOR
    #[test]
    fn rim_is_the_sum_of_squares() {
        for s in 1..30 {
            let e = some_bits(G.edges().len(), s);
            let squares = G.squares(&e);
            for (a, b) in [([0, 0], [4, 3]), ([1, 0], [3, 2]), ([2, 1], [2, 3]), ([3, 2], [4, 3])] {
                let inside = (a[1]..b[1]).flat_map(|j| (a[0]..b[0]).map(move |i| j * G.w + i)).fold(false, |s, k| s ^ squares[k]);
                assert_eq!(G.rim(a, b).iter().fold(false, |s, (k, _)| s ^ e[*k]), inside);
            }
        }
    }

    #[test]
    fn amounts() {
        let bits = |c: &[usize]| {
            let (whole, odd) = information(c);
            let all = c.iter().sum::<usize>() as f64;
            whole as f64 / all - odd.iter().map(|(c, o)| *c as f64 / all * (*o as f64).log2()).sum::<f64>()
        };
        assert_eq!(information(&[1, 1]), (2, vec![]));
        assert_eq!(bits(&[2, 2]), 1.0);
        assert_eq!(bits(&[4]), 0.0);
        assert_eq!(bits(&[4, 0]), 0.0);
        assert_eq!(bits(&[1, 1, 1, 1]), 2.0);
        // x∧y: 3/4 と 1/4
        assert!((bits(&[3, 1]) - 0.8112781244591328).abs() < 1e-15);
        assert_eq!(information(&[3, 1]).1, [(3, 3)]);
        // 6/8 と 2/8 も同じ
        assert!((bits(&[6, 2]) - 0.8112781244591328).abs() < 1e-15);
        // (x∧y, x∨y): 1/4, 1/2, 1/4
        assert_eq!(bits(&[1, 2, 1]), 1.5);
    }
}
