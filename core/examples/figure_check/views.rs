//! 同じ式を、もとの範囲・拡大・縮小・ずらした範囲・横長と縦長の画面で描くときの範囲と、広い図と狭い図の比べ。
//! 範囲の変え方は、行の名前の終わりの `@寄る10` などで渡す（`figure_check --views` が行を増やす）

use super::{along, over, Found, Frame, Near, P3};

/// 範囲の変え方: (名前, 横の倍率, 縦の倍率, 図の上の点を中心にするか, 中心のずれ（半分の幅の何倍か）)
pub const VIEWS: [(&str, f64, f64, bool, [f64; 2]); 9] = [
    ("もと", 1.0, 1.0, false, [0.0, 0.0]),
    ("寄る10", 0.1, 0.1, true, [0.0, 0.0]),
    ("寄る100", 0.01, 0.01, true, [0.0, 0.0]),
    ("寄る10000", 1e-4, 1e-4, true, [0.0, 0.0]),
    ("引く10", 10.0, 10.0, false, [0.0, 0.0]),
    ("引く100", 100.0, 100.0, false, [0.0, 0.0]),
    ("ずらす", 1.0, 1.0, false, [0.63, -0.37]),
    ("横長", 1.0, 0.45, false, [0.0, 0.0]),
    ("縦長", 0.5, 1.07, false, [0.0, 0.0]),
];

/// 図の部品の上から、行の名前で決まる 1 点（拡大の中心。表示範囲の端の近くは選ばない）
pub fn focus(name: &str, lines: &[[P3; 3]], tris: &[[P3; 3]], frame: Frame) -> Option<P3> {
    let mut at = if tris.is_empty() { along(lines, frame) } else if frame.flat { along(&rims(tris), frame) } else { over(tris, frame) };
    at.retain(|q| frame.inside(q, 0.03));
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    (!at.is_empty()).then(|| at[((hash >> 20) % at.len() as u64) as usize])
}

/// 塗りの縁（1 つの三角形だけが使う辺）
pub fn rims(tris: &[[P3; 3]]) -> Vec<[P3; 3]> {
    let key = |p: &P3| p.map(|v| (v * 1e5).round() as i64);
    let mut count: std::collections::HashMap<[[i64; 3]; 2], (usize, [P3; 3])> = Default::default();
    for t in tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let mut k = [key(&a), key(&b)];
            k.sort_unstable();
            if k[0] == k[1] {
                continue;
            }
            count.entry(k).or_insert((0, [a, b, b])).0 += 1;
        }
    }
    let mut out: Vec<_> = count.into_iter().filter(|(_, v)| v.0 == 1).collect();
    out.sort_by_key(|(k, _)| *k);
    out.into_iter().map(|(_, v)| v.1).collect()
}

/// 範囲を変える。`centre` は本当の座標
pub fn change(view: [f64; 6], kind: &str, centre: Option<P3>) -> Option<[f64; 6]> {
    let (_, w, h, on, off) = VIEWS.into_iter().find(|v| v.0 == kind)?;
    let scale = [w, h, if w == h { w } else { 1.0 }];
    let mut out = view;
    for k in 0..3 {
        let (c, r) = ((view[2 * k] + view[2 * k + 1]) / 2.0, (view[2 * k + 1] - view[2 * k]) / 2.0);
        let c = if on { centre?[k] } else { c + off.get(k).unwrap_or(&0.0) * r };
        (out[2 * k], out[2 * k + 1]) = (c - r * scale[k], c + r * scale[k]);
    }
    Some(out)
}

/// 広い図（`wide`）のうち狭い範囲に入る部分と、狭い範囲で描いた図（`now`）が合うか。ずれは広い図の幅に対する割合。
/// `off` は狭い図だけにある点、`lost` は広い図だけにある点
pub fn compare(wide: (&[[P3; 3]], Frame), now: (&[[P3; 3]], Frame), faces: bool, levels: [f64; 3], out: &mut Found) {
    let points = |parts: &[[P3; 3]], f: Frame| if faces { over(parts, f) } else { along(parts, f) };
    let to = |p: &P3, a: Frame, b: Frame| b.unit(a.world(*p));
    // 狭い範囲に掛かる広い図の部品だけを細かく
    let near_now: Vec<[P3; 3]> = now.0.iter().map(|t| t.map(|p| to(&p, now.1, wide.1))).collect();
    let (a, b) = (Near::new(wide.0.to_vec(), levels[2] * 2.0), Near::new(near_now, levels[2] * 2.0));
    for q in points(now.0, now.1).iter().map(|q| to(q, now.1, wide.1)).filter(|q| wide.1.inside(q, 0.0)) {
        let d = a.distance(&q);
        out.drawn += 1;
        count(d, levels, &mut out.off);
        if d > levels[2] && out.worst.is_none() {
            let p = wide.1.world(q);
            out.worst = Some((2, format!("狭い図だけ ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2])));
        }
    }
    let inner: Vec<[P3; 3]> = wide.0.iter().map(|t| t.map(|p| to(&p, wide.1, now.1))).filter(|t| (0..now.1.axes()).all(|k| t.iter().any(|p| p[k] > 0.0) && t.iter().any(|p| p[k] < 1.0))).collect();
    // 範囲の縁から許しの分だけ内側の点で
    let shrink = (levels[2] * wide.1.size[0] / now.1.size[0]).min(0.45);
    for q in points(&inner, now.1).iter().filter(|q| now.1.inside(q, shrink)).map(|q| to(q, now.1, wide.1)).filter(|q| wide.1.inside(q, 0.0)) {
        let d = b.distance(&q);
        out.solutions += 1;
        count(d, levels, &mut out.lost);
        if d > levels[2] && out.worst.is_none() {
            let p = wide.1.world(q);
            out.worst = Some((2, format!("広い図だけ ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2])));
        }
    }
}

fn count(d: f64, levels: [f64; 3], to: &mut [usize; 3]) {
    for (n, l) in to.iter_mut().zip(levels) {
        *n += usize::from(d > l);
    }
}
