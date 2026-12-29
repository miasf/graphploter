//! 無限遠: $F(z_1,\dots,z_n)=0$ に、$[z_1:\dots:z_n:1]$ の最後の 1 を文字 $T$ にした同次の式を作り、ほかの座標を 1 にした窓で見る。
//! 無限遠の点は $T=0$ の点

use super::poly::{roots, Poly};
use super::{Field, Z};

/// 同次にした式（文字は $z_1,\dots,z_n,T$ の順）
pub fn homogeneous(f: &Poly) -> Poly {
    let d = f.degree();
    Poly::new(f.n + 1, f.terms.iter().map(|(e, c)| { let mut e = e.clone(); e.push(d - e.iter().sum::<u32>()); (e, *c) }))
}

/// 同次の式で、文字 `k` を 1 にした窓の式（残りの文字は、元の順）
pub fn window(h: &Poly, k: usize) -> Poly {
    Poly::new(h.n - 1, h.terms.iter().map(|(e, c)| (e.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, p)| *p).collect(), *c)))
}

/// 比 $[Z_1:\dots:Z_m]$ を、文字 `k` を 1 にした窓の座標に。`k` 番目が 0 なら、窓には無い（None）
pub fn seen(ratio: &[Z], k: usize) -> Option<Vec<Z>> {
    let top = ratio.iter().map(|c| c.abs()).fold(0.0, f64::max);
    let by = ratio[k];
    (by.abs() > 1e-12 * top).then(|| ratio.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, c)| *c / by).collect())
}

/// 無限遠の点 1 つ（文字が 2 つの曲線）
#[derive(Debug, Clone)]
pub struct End {
    /// $[z:w:0]$（大きいほうの成分が 1）
    pub ratio: [Z; 3],
    /// 無限遠の直線との交わりの重なり（1 なら横切る、2 以上なら接するか、曲線がそこで特異）
    pub times: usize,
    /// 同次の式の傾きが 0 でないか（曲線がそこでなめらか）
    pub smooth: bool,
}

/// $F(z,w)=0$ の無限遠の点の全部（重なりを入れて、次数の数だけある）
pub fn ends(f: &Poly) -> Vec<End> {
    let d = f.degree();
    let h = homogeneous(f);
    let top = f.part(d);
    // [1 : s : 0] の s と、[0 : 1 : 0]
    let mut c = vec![Z::ZERO; d as usize + 1];
    top.terms.iter().for_each(|(e, k)| c[e[1] as usize] = *k);
    let mut found: Vec<([Z; 3], usize)> = Vec::new();
    let missing = d as usize - c.iter().rposition(|k| *k != Z::ZERO).unwrap_or(0);
    // 根をまとめる: 近い根の組は、重なった 1 つの根（丸めで 1e-15 の 1/m 乗だけ離れる）
    let mut left = roots(&c);
    while let Some(first) = left.first().copied() {
        let mut group = vec![first];
        left.remove(0);
        loop {
            let mid = group.iter().fold(Z::ZERO, |a, b| a + *b).scale(1.0 / group.len() as f64);
            let wide = 4.0 * 1e-15f64.powf(1.0 / (group.len() + 1) as f64) * (1.0 + mid.abs());
            let Some(k) = left.iter().position(|r| (*r - mid).abs() <= wide) else { break };
            group.push(left.remove(k));
        }
        let mid = group.iter().fold(Z::ZERO, |a, b| a + *b).scale(1.0 / group.len() as f64);
        // 丸めの分だけの実部・虚部は 0 に
        let tidy = |v: f64| if v.abs() <= 1e-12 * mid.abs() { 0.0 } else { v };
        let s = super::z(tidy(mid.re), tidy(mid.im));
        let ratio = if s.abs() <= 1.0 { [Z::ONE, s, Z::ZERO] } else { [Z::ONE / s, Z::ONE, Z::ZERO] };
        found.push((ratio, group.len()));
    }
    if missing > 0 {
        found.push(([Z::ZERO, Z::ONE, Z::ZERO], missing));
    }
    let scale: f64 = f.terms.iter().map(|t| t.1.abs()).sum();
    found.into_iter().map(|(ratio, times)| End { ratio, times, smooth: h.slopes(&ratio).size() > 1e-7 * scale }).collect()
}
