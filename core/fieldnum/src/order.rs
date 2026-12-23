//! 誤差の並びから、収束の次数・1 歩ごとの比を読む（文書 30 の DF5 の計算の芯）。
//!
//! 点は**粗い側から細かい側へ**並べて渡す（刻みなら大きい順、番号なら小さい順）。値の無い点の誤差は `NaN`。

/// 誤差の点の見分け
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// 近似の誤差が見えている
    Clean,
    /// 丸めの大きさに当たっている
    Floor,
    /// 細かくしすぎて、丸めの影響が増えている
    Growing,
    /// ちょうど 0（対数では描けない）
    Zero,
    /// 値が無い
    Missing,
}

/// 誤差が、丸めの大きさの見積もりの何倍までなら、丸めとみるか（見積もりは上からの値）
const NEAR: f64 = 4.0;
/// 自動の範囲で使う点: 丸めの混ざり方が 1 % ほどより小さい
const WELL_ABOVE: f64 = 64.0;
/// 自動の範囲で許す、直線からのずれ（10 を底にした対数）。初めの値で 3 点取れなければ、次の値
const BENDS: [f64; 2] = [0.01, 0.05];

/// 点ごとの見分け。`noise` は、その点で丸めだけから出うる誤差の大きさ
pub fn levels(errors: &[f64], noise: &[f64]) -> Vec<Level> {
    let mut least = f64::INFINITY;
    let mut run = 0;
    let mut sunk = false;
    let mut out = Vec::with_capacity(errors.len());
    for (&e, &b) in errors.iter().zip(noise) {
        let grown = b > NEAR * least;
        if b > 0.0 {
            least = least.min(b);
        }
        let low = if grown { Level::Growing } else { Level::Floor };
        let level = if !e.is_finite() {
            Level::Missing
        } else if e == 0.0 {
            Level::Zero
        } else if sunk || e <= NEAR * b {
            low
        } else {
            Level::Clean
        };
        // 2 つ続けて丸めに当たったら、その先（もっと細かい側）は全部丸め
        run = if matches!(level, Level::Floor | Level::Growing) { run + 1 } else if level == Level::Clean { 0 } else { run };
        sunk |= run >= 2;
        out.push(level);
    }
    out
}

/// 当てはめた直線 $y = \text{slope}\cdot x + \text{base}$
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub slope: f64,
    pub base: f64,
    /// 直線からのずれの最大
    pub bend: f64,
}

/// 最小二乗の直線（点が 2 つより少ない・横が全部同じなら `None`）
pub fn line(xs: &[f64], ys: &[f64]) -> Option<Line> {
    let n = xs.len() as f64;
    if xs.len() < 2 {
        return None;
    }
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let (mut a, mut b) = (0.0, 0.0);
    for (x, y) in xs.iter().zip(ys) {
        a += (x - mx) * (x - mx);
        b += (x - mx) * (y - my);
    }
    if !(a > 0.0) {
        return None;
    }
    let slope = b / a;
    let base = my - slope * mx;
    let bend = xs.iter().zip(ys).fold(0.0f64, |m, (x, y)| m.max((y - slope * x - base).abs()));
    Some(Line { slope, base, bend })
}

/// 自動の範囲の点の番号（並びの順）と、直線になっているか。使うのは丸めから離れた点で、いちばん細かい側から、直線からのずれが
/// 小さいかぎり粗い側へ広げる。どこも直線にならなければ、使える点の全部と偽
pub fn window(xs: &[f64], errors: &[f64], noise: &[f64], levels: &[Level]) -> (Vec<usize>, bool) {
    let clean: Vec<usize> = (0..xs.len()).filter(|&k| levels[k] == Level::Clean).collect();
    let far: Vec<usize> = clean.iter().copied().filter(|&k| errors[k] > WELL_ABOVE * noise[k]).collect();
    let usable = if far.len() >= 3 { far } else { clean };
    if usable.len() < 3 {
        return (usable, false);
    }
    let px: Vec<f64> = usable.iter().map(|&k| xs[k]).collect();
    let py: Vec<f64> = usable.iter().map(|&k| errors[k].log10()).collect();
    for bend in BENDS {
        let found = (0..=usable.len() - 3).find(|&s| line(&px[s..], &py[s..]).is_some_and(|l| l.bend <= bend));
        if let Some(s) = found {
            return (usable[s..].to_vec(), true);
        }
    }
    (usable, false)
}

/// 両対数の傾きが、細かい側へ行くほど急になり続けるか（丸めから離れた点を 4 つに分けて、傾きの大きさを比べる）。
/// $h^p$ の誤差は細かい側で傾きが一定になるので、終わりまで増え続けるものだけを真にする
pub fn steepening(xs: &[f64], errors: &[f64], noise: &[f64], levels: &[Level]) -> bool {
    let far: Vec<usize> = (0..xs.len()).filter(|&k| levels[k] == Level::Clean && errors[k] > NEAR * NEAR * noise[k]).collect();
    if far.len() < 5 {
        return false;
    }
    let ends: Vec<usize> = (0..=4).map(|j| far[j * (far.len() - 1) / 4]).collect();
    let slopes: Vec<f64> = ends.windows(2).map(|w| (errors[w[1]] / errors[w[0]]).log10() / (xs[w[1]] - xs[w[0]]).abs()).collect();
    slopes[0] <= 0.0 && slopes.windows(2).all(|w| w[1] < 1.2 * w[0].min(-0.1)) && slopes[3] < -2.0
}

/// 1 歩ごとの誤差の比から見た、収束の速さ
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    /// 毎回およそ同じ倍率（$e_{k+1}\approx r\,e_k$）
    Ratio(f64),
    /// $e_{k+1}\approx C e_k^p$（$p>1$）
    Power { order: f64, constant: f64 },
    /// 比が 0 へ向かう（1 次より速いが、次数は決まらない）
    Faster,
    /// 比が 1 へ向かう（番号のべきなど、1 次より遅い）
    Slower,
    /// 決められない
    Unclear,
}

/// 続いた番号の誤差（粗い側から。きれいな点だけ）の、1 歩ごとの速さ
pub fn pace(errors: &[f64]) -> Pace {
    let n = errors.len();
    if n < 3 {
        return Pace::Unclear;
    }
    let ratios: Vec<f64> = errors.windows(2).map(|w| w[1] / w[0]).collect();
    let last = &ratios[ratios.len().saturating_sub(4)..];
    let (lo, hi) = last.iter().fold((f64::INFINITY, 0.0f64), |(a, b), r| (a.min(*r), b.max(*r)));
    // 比が 1 に近づき続けるなら（1/n では 1 − 比 が 1/n で減る）、毎回同じ倍率ではない
    let middle = 1.0 - ratios[ratios.len() / 2];
    if ratios.len() >= 6 && hi < 1.0 && lo > 0.5 && 1.0 - ratios[ratios.len() - 1] < 0.75 * middle {
        return Pace::Slower;
    }
    if hi - lo <= 0.02 * hi && hi < 0.995 {
        return Pace::Ratio((last.iter().map(|r| r.ln()).sum::<f64>() / last.len() as f64).exp());
    }
    let falling = last.windows(2).all(|w| w[1] < w[0]);
    if falling && ratios[ratios.len() - 1] < 0.2 {
        // log e_{k+1} / log e_k の増え方。終わりの 2 つがそろえば次数とみる
        let orders: Vec<f64> = ratios.windows(2).filter(|w| w[0] < 1.0).map(|w| w[1].ln() / w[0].ln()).collect();
        if let [.., p, q] = orders.as_slice() {
            if (p - q).abs() <= 0.15 * q && *q > 1.2 {
                let near = [2.0, 3.0].into_iter().find(|m| (q - m).abs() <= 0.1 * m).unwrap_or(*q);
                return Pace::Power { order: *q, constant: errors[n - 1] / errors[n - 2].powf(near) };
            }
        }
        return Pace::Faster;
    }
    if last.windows(2).all(|w| w[1] >= w[0]) && lo > 0.8 && hi < 1.0 {
        return Pace::Slower;
    }
    if hi < 1.0 && hi - lo <= 0.1 * hi {
        return Pace::Ratio((last.iter().map(|r| r.ln()).sum::<f64>() / last.len() as f64).exp());
    }
    Pace::Unclear
}

#[cfg(test)]
mod tests {
    use super::*;

    fn powers(p: f64, c: f64, hs: &[f64]) -> Vec<f64> {
        hs.iter().map(|h| c * h.powf(p)).collect()
    }

    fn tens(n: usize) -> Vec<f64> {
        (0..n).map(|k| 10f64.powi(-(k as i32))).collect()
    }

    #[test]
    fn line_through_points() {
        let l = line(&[0.0, 1.0, 2.0], &[1.0, 3.0, 5.0]).unwrap();
        assert!((l.slope - 2.0).abs() < 1e-12 && (l.base - 1.0).abs() < 1e-12 && l.bend < 1e-12);
        assert_eq!(line(&[1.0], &[1.0]), None);
        assert_eq!(line(&[1.0, 1.0], &[1.0, 2.0]), None);
    }

    #[test]
    fn rounding_is_separated() {
        // e = h + 1e-16/h: 10⁻⁸ の先は丸めが増える
        let hs = tens(14);
        let noise: Vec<f64> = hs.iter().map(|h| 1e-16 / h).collect();
        let e: Vec<f64> = hs.iter().zip(&noise).map(|(h, b)| h + 0.6 * b).collect();
        let l = levels(&e, &noise);
        assert_eq!(l[..8], [Level::Clean; 8]);
        assert!(l[8..].iter().all(|v| matches!(v, Level::Growing)), "{l:?}");
        // 変わらない底
        let flat = levels(&[1e-2, 1e-9, 2e-16, 1e-16, 3e-15, 0.0], &[1e-16; 6]);
        assert_eq!(flat, [Level::Clean, Level::Clean, Level::Floor, Level::Floor, Level::Floor, Level::Zero]);
        assert_eq!(levels(&[f64::NAN, 1.0], &[0.0; 2]), [Level::Missing, Level::Clean]);
    }

    #[test]
    fn window_finds_the_straight_part() {
        // h²(1 + h): 粗い側は曲がっている
        let hs: Vec<f64> = (0..12).map(|k| 0.5f64.powi(k)).collect();
        let xs: Vec<f64> = hs.iter().map(|h: &f64| h.log10()).collect();
        let e: Vec<f64> = hs.iter().map(|h| h * h * (1.0 + h)).collect();
        let noise = vec![0.0; 12];
        let (w, straight) = window(&xs, &e, &noise, &levels(&e, &noise));
        assert!(straight && *w.last().unwrap() == 11 && w[0] >= 2 && w.len() >= 5, "{w:?}");
        let l = line(&w.iter().map(|&k| xs[k]).collect::<Vec<_>>(), &w.iter().map(|&k| e[k].log10()).collect::<Vec<_>>()).unwrap();
        assert!((l.slope - 2.0).abs() < 0.02, "{l:?}");
        // ちょうどのべきなら全部
        let e = powers(4.0, 3.0, &hs);
        assert_eq!(window(&xs, &e, &noise, &levels(&e, &noise)).0.len(), 12);
        // ばらばらなら、直線とは言わない
        let e: Vec<f64> = (0..12).map(|k| if k % 2 == 0 { 1.0 } else { 0.01 }).collect();
        assert!(!window(&xs, &e, &noise, &levels(&e, &noise)).1);
    }

    #[test]
    fn steeper_and_steeper() {
        let ns: Vec<f64> = (1..=15).map(f64::from).collect();
        let xs: Vec<f64> = ns.iter().map(|n| n.log10()).collect();
        let steep = |e: Vec<f64>| steepening(&xs, &e, &[0.0; 15], &levels(&e, &[0.0; 15]));
        assert!(steep(ns.iter().map(|n| (-n * n.ln()).exp()).collect()));
        assert!(steep(ns.iter().map(|n| 0.5f64.powf(*n)).collect()));
        for p in [0.5, 1.0, 4.0] {
            assert!(!steep(ns.iter().map(|n| n.powf(-p)).collect()), "{p}");
            // 初めだけ平らで、その後は決まった次数
            assert!(!steep(ns.iter().map(|n| 1.0 / (1.0 + n.powf(p))).collect()), "平らから {p}");
        }
    }

    #[test]
    fn paces() {
        let run = |e0: f64, f: &dyn Fn(f64) -> f64, n: usize| -> Vec<f64> { std::iter::successors(Some(e0), |e| Some(f(*e))).take(n).collect() };
        assert!(matches!(pace(&run(1.0, &|e| 0.5 * e, 10)), Pace::Ratio(r) if (r - 0.5).abs() < 1e-12));
        assert!(matches!(pace(&run(0.5, &|e| 0.35 * e * e, 5)), Pace::Power { order, constant } if (order - 2.0).abs() < 1e-9 && (constant - 0.35).abs() < 1e-9));
        assert!(matches!(pace(&run(0.5, &|e| 2.0 * e * e * e, 4)), Pace::Power { order, .. } if (order - 3.0).abs() < 1e-9));
        // 1/n
        assert_eq!(pace(&(1..30).map(|n| 1.0 / n as f64).collect::<Vec<_>>()), Pace::Slower);
        // 1/n!
        let mut f = 1.0;
        let e: Vec<f64> = (1..15).map(|n| { f /= n as f64; f }).collect();
        assert_eq!(pace(&e), Pace::Faster);
        assert_eq!(pace(&[1.0, 0.5]), Pace::Unclear);
        assert_eq!(pace(&[1.0, 2.0, 4.0, 8.0]), Pace::Unclear);
    }
}
