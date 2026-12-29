//! 写した三角形の重なりの枚数を、横の線（走査線）ごとに数える。
//!
//! 画素の中心で数える [`crate::multiplicity`] と違い、線の上の区間の端は三角形の辺との交点そのもの（横の向きは画素に丸めない）なので、
//! 面積の誤差は走査線の間隔の 2 乗ほど。像の面積・枚数ごとの面積・向きを付けた面積がこの 1 回から出る。

type P = [f64; 2];

/// 走査線の上の、枚数の変わらない区間
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub from: f64,
    pub to: f64,
    /// 重なりの枚数（1 以上）
    pub count: u32,
    /// 向きを付けた数（裏返った三角形は −1）
    pub degree: i32,
}

pub struct Cover {
    /// 像を囲む長方形 [x0, x1, y0, y1]
    pub rect: [f64; 4],
    /// 走査線ごとの区間（下の線から。左から順に）
    pub lines: Vec<Vec<Run>>,
}

fn area2(t: &[P; 3]) -> f64 {
    (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])
}

/// 辺と高さ y の線の交点。端の順に依らず同じ値（となりの三角形との間に、丸めのすき間を作らない）
fn cross(a: P, b: P, y: f64) -> f64 {
    let (a, b) = if (a[1], a[0]) <= (b[1], b[0]) { (a, b) } else { (b, a) };
    a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1]))
}

impl Cover {
    /// `cells` は (写す前, 写した後) の三角形。写した後の点は全部有限の数
    pub fn new<'a>(cells: impl Iterator<Item = (&'a [P; 3], &'a [P; 3])> + Clone, lines: usize) -> Option<Cover> {
        let mut rect = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for p in cells.clone().flat_map(|c| c.1) {
            rect = [rect[0].min(p[0]), rect[1].max(p[0]), rect[2].min(p[1]), rect[3].max(p[1])];
        }
        Cover::within(cells, lines, rect)
    }

    /// 長方形 `rect` の中だけを数える
    pub fn within<'a>(cells: impl Iterator<Item = (&'a [P; 3], &'a [P; 3])> + Clone, lines: usize, rect: [f64; 4]) -> Option<Cover> {
        let (w, h) = (rect[1] - rect[0], rect[3] - rect[2]);
        if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
            return None;
        }
        let step = h / lines as f64;
        let mut marks: Vec<Vec<(f64, i32, i32)>> = vec![Vec::new(); lines];
        for (from, to) in cells {
            let (before, after) = (area2(from), area2(to));
            if before == 0.0 || after == 0.0 {
                continue;
            }
            let sign = if (before > 0.0) == (after > 0.0) { 1 } else { -1 };
            let (lo, hi) = (to[0][1].min(to[1][1]).min(to[2][1]), to[0][1].max(to[1][1]).max(to[2][1]));
            // 線の高さ y = y0 + (j + ½) step。頂点をちょうど通る線は、上の側の辺だけを数える（y ≤ より上か）
            let first = ((lo - rect[2]) / step - 0.5).floor().max(0.0) as usize;
            for j in first..lines {
                let y = rect[2] + (j as f64 + 0.5) * step;
                if y > hi {
                    break;
                }
                let mut ends = [0.0; 2];
                let mut n = 0;
                for k in 0..3 {
                    let (a, b) = (to[k], to[(k + 1) % 3]);
                    if (a[1] <= y) != (b[1] <= y) && n < 2 {
                        ends[n] = cross(a, b, y);
                        n += 1;
                    }
                }
                if n == 2 && ends[0] != ends[1] {
                    marks[j].push((ends[0].min(ends[1]), 1, sign));
                    marks[j].push((ends[0].max(ends[1]), -1, -sign));
                }
            }
        }
        // 辺のつなぎ目の丸めだけでできた、極く短い区間は、前の区間の続きと見る
        let thin = 1e-9 * w;
        let lines = marks
            .into_iter()
            .map(|mut m| {
                m.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut runs: Vec<Run> = Vec::new();
                let (mut count, mut degree) = (0i32, 0i32);
                for k in 0..m.len() {
                    count += m[k].1;
                    degree += m[k].2;
                    let (from, to) = (m[k].0.clamp(rect[0], rect[1]), m.get(k + 1).map_or(m[k].0, |n| n.0).clamp(rect[0], rect[1]));
                    if count <= 0 || to - from <= thin {
                        continue;
                    }
                    let count = count as u32;
                    match runs.last_mut() {
                        Some(r) if r.count == count && r.degree == degree && from - r.to <= 2.0 * thin => r.to = to,
                        _ => runs.push(Run { from, to, count, degree }),
                    }
                }
                runs
            })
            .collect();
        Some(Cover { rect, lines })
    }

    pub fn step(&self) -> f64 {
        (self.rect[3] - self.rect[2]) / self.lines.len() as f64
    }

    /// 線の高さ
    pub fn height(&self, line: usize) -> f64 {
        self.rect[2] + (line as f64 + 0.5) * self.step()
    }

    /// 像そのものの面積（重なりを 1 回だけ数える）
    pub fn area(&self) -> f64 {
        self.sum(|_| 1.0)
    }

    /// 区間ごとの重みを付けた面積
    pub fn sum(&self, weight: impl Fn(&Run) -> f64) -> f64 {
        self.lines.iter().flatten().map(|r| weight(r) * (r.to - r.from)).sum::<f64>() * self.step()
    }

    /// 枚数ごとの面積（枚数の小さい順）
    pub fn by_count(&self) -> Vec<(u32, f64)> {
        let mut out = std::collections::BTreeMap::new();
        for r in self.lines.iter().flatten() {
            *out.entry(r.count).or_insert(0.0) += (r.to - r.from) * self.step();
        }
        out.into_iter().collect()
    }

    /// 点の所の枚数（いちばん近い走査線で。像の外は 0）
    pub fn at(&self, p: P) -> u32 {
        let j = ((p[1] - self.rect[2]) / self.step()).floor();
        if !(j >= 0.0 && j < self.lines.len() as f64) {
            return 0;
        }
        let runs = &self.lines[j as usize];
        let k = runs.partition_point(|r| r.to < p[0]);
        runs.get(k).filter(|r| r.from <= p[0]).map_or(0, |r| r.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: [P; 3] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    const RIGHT: [P; 3] = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    #[test]
    fn a_square_has_no_seam() {
        let list = [LEFT, RIGHT];
        let c = Cover::new(list.iter().map(|t| (t, t)), 100).unwrap();
        assert!((c.area() - 1.0).abs() < 1e-12, "{}", c.area());
        assert_eq!(c.by_count().len(), 1);
        assert!(c.lines.iter().all(|l| l.len() == 1 && l[0].count == 1 && l[0].degree == 1));
        assert_eq!((c.at([0.5, 0.5]), c.at([1.5, 0.5]), c.at([0.5, -0.1])), (1, 0, 0));
    }

    #[test]
    fn a_flipped_copy_cancels() {
        // 同じ所に、表と裏の 1 枚ずつ
        let back = [LEFT[1], LEFT[0], LEFT[2]];
        let c = Cover::new([(&LEFT, &LEFT), (&LEFT, &back)].into_iter(), 64).unwrap();
        assert!((c.area() - 0.5).abs() < 1e-9);
        assert!((c.sum(|r| r.count as f64) - 1.0).abs() < 1e-9);
        assert_eq!(c.sum(|r| r.degree as f64), 0.0);
    }
}
