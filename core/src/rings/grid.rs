//! 整数の行列の像で割った $\mathbb Z^2/A\mathbb Z^2$: 個数は、列の張る平行四辺形（縁は半分だけ）の中の整数の点を数える。

use super::eval::Stop;
use super::numbers::Reader;
use crate::views::set_of_sets::matching;

/// 並べる代表元の数の上限
const MOST: i128 = 200_000;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Grid {
    /// 行列の文（$A$ か、成分）
    pub name: String,
    /// 行ごとの成分
    pub m: [[i128; 2]; 2],
}

/// 文の中の `ℤ^(2)/Aℤ^(2)`・`ℤ×ℤ/A(ℤ×ℤ)` の始まりと終わり、行列の文
pub(super) fn find(text: &str) -> Option<(usize, usize, &str)> {
    for (head, tail) in [("ℤ^(2)/", "ℤ^(2)"), ("ℤ×ℤ/", "(ℤ×ℤ)")] {
        let Some(k) = text.find(head) else { continue };
        let from = k + head.len();
        let rest = &text[from..];
        let len = if rest.starts_with('⟦') { matching(rest)? + '⟧'.len_utf8() } else { rest.find(tail)? };
        let after = &rest[len..];
        let gap = after.len() - after.trim_start().len();
        if after.trim_start().starts_with(tail) && !rest[..len].trim().is_empty() {
            return Some((k, from + len + gap + tail.len(), rest[..len].trim()));
        }
    }
    None
}

impl Grid {
    /// 行列の名前か `⟦a,b;c,d⟧` から。ここの形でなければ None
    pub(super) fn read(text: &str, r: &Reader) -> Result<Option<Grid>, Stop> {
        let own = r.defs.iter().find(|d| d.0 == text);
        let body = own.map_or(text, |d| d.1.as_str()).trim();
        let Some(inner) = body.strip_prefix('⟦').and_then(|b| b.strip_suffix('⟧')) else { return Ok(None) };
        if own.is_some() {
            r.used.borrow_mut().push(text.into());
        }
        let rows: Vec<Vec<&str>> = inner.split(';').map(|r| r.split(',').map(str::trim).collect()).collect();
        if rows.len() != 2 || rows.iter().any(|r| r.len() != 2) {
            return Err(Stop::Say("ℤ²/Aℤ² の A は、2×2 の行列にしてください".into()));
        }
        let mut m = [[0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                m[i][j] = r.whole(rows[i][j])?;
            }
        }
        Ok(Some(Grid { name: if own.is_some() { text.into() } else { format!("({} {}; {} {})", m[0][0], m[0][1], m[1][0], m[1][1]).replace('-', "−") }, m }))
    }

    pub fn det(&self) -> i128 {
        self.m[0][0] * self.m[1][1] - self.m[0][1] * self.m[1][0]
    }

    /// スミス標準形の対角（$\mathbb Z/d_1\oplus\mathbb Z/d_2$。0 は $\mathbb Z$）
    pub fn factors(&self) -> [i128; 2] {
        let g = self.m.iter().flatten().fold(0i128, |g, v| super::numbers::gcd(g, *v));
        [g, if g == 0 { 0 } else { self.det().abs() / g }]
    }

    /// 点を張る 2 つの列で表した係数に行列式を掛けたもの
    fn along(&self, x: i128, y: i128) -> [i128; 2] {
        let [[a, b], [c, d]] = self.m;
        let s = self.det().signum();
        [s * (d * x - b * y), s * (a * y - c * x)]
    }

    /// 同じ類の、平行四辺形の中の点
    pub fn reduced(&self, x: i128, y: i128) -> [i128; 2] {
        let n = self.det().abs();
        let [s, t] = self.along(x, y).map(|v| v.div_euclid(n));
        [x - s * self.m[0][0] - t * self.m[0][1], y - s * self.m[1][0] - t * self.m[1][1]]
    }

    /// 平行四辺形の中の整数の点（類の代表元の全部）
    pub(super) fn points(&self) -> Result<Vec<[i128; 2]>, Stop> {
        let n = self.det().abs();
        if n > MOST {
            return Err(Stop::Say(format!("計算が大きすぎます（類が {MOST} 個より多く、並べて数えられません）")));
        }
        let [[a, b], [c, d]] = self.m;
        let span = |p: i128, q: i128| ([0, p, q, p + q].into_iter().min().unwrap_or(0), [0, p, q, p + q].into_iter().max().unwrap_or(0));
        let ((x0, x1), (y0, y1)) = (span(a, b), span(c, d));
        if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > 50 * MOST {
            return Err(Stop::Say("計算が大きすぎます（平行四辺形が細長すぎて、中の点を数えられません）".into()));
        }
        let mut out = Vec::new();
        for x in x0..=x1 {
            for y in y0..=y1 {
                if self.along(x, y).iter().all(|v| (0..n).contains(v)) {
                    out.push([x, y]);
                }
            }
        }
        Ok(out)
    }

    /// 群の形の文
    pub fn shape(&self) -> String {
        let part = |d: i128| if d == 0 { "ℤ".to_string() } else { format!("ℤ/{d}ℤ") };
        let v: Vec<String> = self.factors().into_iter().filter(|d| *d != 1).map(part).collect();
        if v.is_empty() { "{0}".into() } else { v.join(" ⊕ ") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_are_determinants() {
        for (m, n, shape) in [([[2, 1], [0, 3]], 6, "ℤ/6ℤ"), ([[2, 0], [0, 2]], 4, "ℤ/2ℤ ⊕ ℤ/2ℤ"), ([[1, 2], [3, 4]], 2, "ℤ/2ℤ"), ([[0, -1], [1, 0]], 1, "{0}"), ([[-3, 1], [1, 2]], 7, "ℤ/7ℤ")] {
            let g = Grid { name: "A".into(), m };
            let v = g.points().ok().unwrap();
            assert_eq!((v.len(), g.shape().as_str()), (n, shape), "{m:?}");
            // どの点も、代表元のどれか 1 つと同じ類
            for x in -4..5 {
                for y in -4..5 {
                    assert!(v.contains(&g.reduced(x, y)), "{m:?} ({x}, {y})");
                }
            }
        }
        assert_eq!(Grid { name: "A".into(), m: [[1, 2], [2, 4]] }.shape(), "ℤ");
        assert_eq!(Grid { name: "A".into(), m: [[2, 4], [4, 8]] }.shape(), "ℤ/2ℤ ⊕ ℤ");
    }

    #[test]
    fn reads_the_quotient_in_a_row() {
        assert_eq!(find("ℤ^(2)/Aℤ^(2)").map(|f| f.2), Some("A"));
        assert_eq!(find("abs(ℤ×ℤ/A(ℤ×ℤ))= abs( @det A)").map(|f| f.2), Some("A"));
        assert_eq!(find("ℤ^(2)/⟦2,1;0,3⟧ℤ^(2)").map(|f| f.2), Some("⟦2,1;0,3⟧"));
        assert_eq!(find("ℝ^(2)/ℤ^(2)"), None);
        assert_eq!(find("ℤ^(2)/2ℤ×ℤ"), None);
    }
}
