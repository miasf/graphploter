//! 格子・画素より細かく並ぶ陰関数の線（$\sin(200(x^2+y^2))=0$・$\sin(1000x)=0$）。
//!
//! 格子の点の符号だけでは、波が格子より細かい所で、本当は無い大きな輪や、間の抜けた縦線（標本の間隔と波のうなり）が出る。
//! 決まった間隔の標本ではうなりに気づけないので、散らした短い線の上の標本で符号の変わる回数を数え、
//! - 格子では足りないが 1 画素より粗い所は、その升だけ細かい格子で作り直し、
//! - 1 画素より細かい所は、升を塗りつぶした帯にする（どの画素にも線が通るので、画素の絵としては正しい）。
//!
//! どちらでもない（ふつうの曲線の）ときの手間は、[`PROBES`] × [`PROBE_STEPS`] 点の計算だけ。

use crate::eval::Program;
use crate::mesh::Domain;
use crate::system::values_of;

type P3 = [f64; 3];

/// 細かさを疑うかを決める、短い線の数と、1 本の標本の数
const PROBES: usize = 400;
const PROBE_STEPS: usize = 8;
/// 升の 1 辺の、格子のマスの数
const BLOCK: usize = 8;
/// 升ごとの、縦と横の線の標本の数
const STEPS: usize = 64;
/// 画面の横の画素（表示範囲の 1 辺。画面の大きさは分からないので、ふつうの大きさで）
pub(crate) const PIXELS: f64 = 900.0;

/// 種の決まった乱数（0 〜 1）
fn random(k: usize) -> f64 {
    let mut h = (k as u64).wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((h ^ (h >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// 線 p → p + d の上の、`steps` 等分した区間ごとに 1 つ散らした点
fn along(p: P3, d: P3, steps: usize, seed: usize, out: &mut Vec<P3>) {
    for j in 0..steps {
        let t = (j as f64 + random(seed * steps + j)) / steps as f64;
        out.push([0, 1, 2].map(|c| p[c] + t * d[c]));
    }
}

/// 隣どうしで符号の変わる所の番号
fn changes(v: &[f64]) -> impl Iterator<Item = usize> + '_ {
    (0..v.len().saturating_sub(1)).filter(|&k| v[k].is_finite() && v[k + 1].is_finite() && (v[k] < 0.0) != (v[k + 1] < 0.0))
}

/// 短い線の上で 2 回以上符号が変わった線の割合。変わる所の多くが零点でない（極で飛ぶだけ）なら 0
fn suspicion(prog: &Program, dom: Domain, step: P3, dims: usize) -> f64 {
    let mut pts = Vec::with_capacity(PROBES * PROBE_STEPS);
    for k in 0..PROBES {
        let axis = k % dims;
        let p = [0, 1, 2].map(|c| if c < dims { dom.lo[c] + (dom.hi[c] - dom.lo[c] - step[c]) * random(1_000_003 * (c + 1) + k) } else { 0.0 });
        let mut d = [0.0; 3];
        d[axis] = step[axis];
        along(p, d, PROBE_STEPS, k, &mut pts);
    }
    let mut values = values_of(prog);
    let v = values(&pts);
    let mut busy = 0;
    let mut ends: Vec<(P3, P3, f64, f64)> = Vec::new();
    for k in 0..PROBES {
        let row = &v[k * PROBE_STEPS..(k + 1) * PROBE_STEPS];
        let at: Vec<usize> = changes(row).collect();
        if at.len() >= 2 {
            busy += 1;
            let j = k * PROBE_STEPS + at[0];
            ends.push((pts[j], pts[j + 1], v[j], v[j + 1]));
        }
    }
    if busy == 0 {
        return 0.0;
    }
    ends.truncate(32);
    let size: Vec<f64> = ends.iter().map(|e| e.2.abs().max(e.3.abs())).collect();
    for _ in 0..40 {
        let mid: Vec<P3> = ends.iter().map(|e| [0, 1, 2].map(|c| 0.5 * (e.0[c] + e.1[c]))).collect();
        for ((e, m), v) in ends.iter_mut().zip(&mid).zip(values(&mid)) {
            if (v < 0.0) == (e.2 < 0.0) {
                (e.0, e.2) = (*m, v);
            } else {
                (e.1, e.3) = (*m, v);
            }
        }
    }
    let zeros = ends.iter().zip(&size).filter(|(e, s)| e.2.abs().min(e.3.abs()) <= 1e-3 * **s).count();
    if zeros * 4 < ends.len() { 0.0 } else { busy as f64 / PROBES as f64 }
}

/// 2D の曲線 `line`（2 点と NaN の組の列。格子 `n`）と添えの線・点 `extra` の、格子より細かい所を直す。
/// 直したら、説明に足す文（1 本ずつの線にできたら空文字）。`refine` が偽（動かしている間）なら、作り直さずに文だけ
pub(crate) fn mend_2d(prog: &Program, dom: Domain, n: usize, refine: bool, line: &mut Vec<f32>, extra: &mut Vec<f32>) -> Option<&'static str> {
    // 段差のある式は、値が飛ぶ所の道（[`mesh::jump_curve_2d`]）で
    if prog.branch_sites() > 0 || prog.has_slow_pointwise() || prog.has_stairs() || n < 2 * BLOCK {
        return None;
    }
    let step = [0, 1, 2].map(|c| if c < 2 { (dom.hi[c] - dom.lo[c]) / n as f64 } else { 0.0 });
    if suspicion(prog, dom, step, 2) == 0.0 {
        return None;
    }
    let m = n.div_ceil(BLOCK);
    let size = [0, 1].map(|c| (dom.hi[c] - dom.lo[c]) / m as f64);
    let corner = |i: usize, j: usize| [dom.lo[0] + size[0] * i as f64, dom.lo[1] + size[1] * j as f64, 0.0];
    let mut pts = Vec::with_capacity(2 * STEPS * m * m);
    for k in 0..m * m {
        let c = corner(k % m, k / m);
        along([c[0], c[1] + size[1] * random(7 * k + 11), 0.0], [size[0], 0.0, 0.0], STEPS, 2 * k, &mut pts);
        along([c[0] + size[0] * random(7 * k + 13), c[1], 0.0], [0.0, size[1], 0.0], STEPS, 2 * k + 1, &mut pts);
    }
    let v = values_of(prog)(&pts);
    let count: Vec<usize> = v.chunks_exact(2 * STEPS).map(|v| changes(&v[..STEPS]).count().max(changes(&v[STEPS..]).count())).collect();
    // 1 画素に 1 本以上（標本が追いつかない細かさでは、回数は標本の半分ほどになる）
    let dense = ((PIXELS / m as f64) as usize).min(STEPS * 5 / 16);
    let fine = |k: usize| count[k] >= BLOCK / 2;
    let filled = |k: usize| count[k] >= dense;
    if !(0..m * m).any(fine) {
        return None;
    }
    let note = if (0..m * m).any(filled) { "（1 画素より細かく線が並ぶ所は、塗りつぶした帯。線が細かすぎて、1 本ずつは描けません）" } else { "" };
    if !refine && note.is_empty() {
        return Some(note);
    }
    let block = |p: &[f32]| {
        let at = |c: usize| (((0.5 * (crate::origin::abs64(p[c], c) + crate::origin::abs64(p[c + 3], c)) - dom.lo[c]) / size[c]).max(0.0) as usize).min(m - 1);
        at(1) * m + at(0)
    };
    let outside = |line: &[f32]| -> Vec<f32> { crate::system::segments(line).into_iter().filter(|s| !fine(block(s))).flatten().collect() };
    *extra = outside(extra);
    let mut out = outside(line);
    let mut seg = |a: [f64; 2], b: [f64; 2]| out.extend(crate::origin::seg2(a, b));
    // 塗りつぶす帯: 1 画素おきの横線（横につながった升は 1 本に）
    let rows = (PIXELS / m as f64).ceil() as usize;
    for j in 0..m {
        let mut i = 0;
        while i < m {
            let start = i;
            while i < m && filled(j * m + i) {
                i += 1;
            }
            if i > start {
                let (a, b) = (corner(start, j), corner(i, j));
                for r in 0..rows {
                    let y = a[1] + size[1] * (r as f64 + 0.5) / rows as f64;
                    seg([a[0], y], [b[0], y]);
                }
            }
            i += 1;
        }
    }
    for k in (0..m * m).filter(|&k| fine(k) && !filled(k)) {
        let (a, b) = (corner(k % m, k / m), corner(k % m + 1, k / m + 1));
        let local = Domain { lo: [a[0], a[1], dom.lo[2]], hi: [b[0], b[1], dom.hi[2]] };
        trace(prog, local, 5 * BLOCK, &mut out);
    }
    *line = out;
    Some(note)
}

/// 狭い範囲の、符号の変わる線だけの作り方（`n` マスの格子。升の数だけ呼ぶので、接する点・小さい輪は探さない）
fn trace(prog: &Program, dom: Domain, n: usize, out: &mut Vec<f32>) {
    let m = n + 1;
    let at = |k: usize| [dom.lo[0] + (dom.hi[0] - dom.lo[0]) * (k % m) as f64 / n as f64, dom.lo[1] + (dom.hi[1] - dom.lo[1]) * (k / m) as f64 / n as f64, 0.0];
    let mut values = values_of(prog);
    let v = values(&(0..m * m).map(at).collect::<Vec<_>>());
    // 辺（番号は 2 × 始点 + 縦なら 1）の上の零点。直線で求めた点で値が縮まない辺は、極で飛ぶだけ
    let mut ids = Vec::new();
    let mut pts: Vec<P3> = Vec::new();
    let mut size = Vec::new();
    for k in 0..m * m {
        for (dir, to) in [(0, (k % m < n).then_some(k + 1)), (1, (k / m < n).then_some(k + m))] {
            let Some(to) = to.filter(|&to| v[k].is_finite() && v[to].is_finite() && (v[k] < 0.0) != (v[to] < 0.0)) else { continue };
            let (p, q, t) = (at(k), at(to), v[k] / (v[k] - v[to]));
            ids.push(2 * k + dir);
            size.push(v[k].abs().max(v[to].abs()));
            pts.push([0, 1, 2].map(|c| p[c] + t * (q[c] - p[c])));
        }
    }
    let mut found: crate::adaptive::HashMap<usize, P3> = Default::default();
    for ((id, p), (v, s)) in ids.into_iter().zip(&pts).zip(values(&pts).into_iter().zip(size)) {
        if v.abs() <= 0.9 * s {
            found.insert(id, *p);
        }
    }
    for k in (0..m * n).filter(|k| k % m < n) {
        // 下・右・上・左の辺
        let ends: Vec<P3> = [2 * k, 2 * (k + 1) + 1, 2 * (k + m), 2 * k + 1].iter().filter_map(|e| found.get(e).copied()).collect();
        let pairs: &[(usize, usize)] = match ends.len() {
            2 => &[(0, 1)],
            // 鞍点: まん中の符号が左下の角と同じなら、右下と左上の角が切り離される
            4 if (0.25 * (v[k] + v[k + 1] + v[k + m] + v[k + m + 1]) < 0.0) == (v[k] < 0.0) => &[(0, 1), (2, 3)],
            4 => &[(0, 3), (1, 2)],
            _ => &[],
        };
        for &(a, b) in pairs {
            let s = crate::origin::seg2([ends[a][0], ends[a][1]], [ends[b][0], ends[b][1]]);
            // 格子点をちょうど通る所の長さの無い線は、画面が点とみなして丸を付ける
            if s[..3] != s[3..6] {
                out.extend(s);
            }
        }
    }
}

/// 陽関数の曲線（折れ線。`axis` が値の向き）が、1 画素の幅の中で 1 往復より多く、目に見える高さ（3 画素）で振れる所を持つか。持てば、説明に足す文（線は正しくても、帯にしか見えない）
pub(crate) fn note_curve(positions: &[f32], axis: usize, dom: Domain) -> Option<&'static str> {
    let free = usize::from(axis == 0);
    let columns = PIXELS as usize;
    let width = (dom.hi[free] - dom.lo[free]) / PIXELS;
    // 列ごとの、向きの変わり目の数と、値の範囲
    let mut turns = vec![(0u32, f32::INFINITY, f32::NEG_INFINITY); columns];
    let tall = 3.0 * ((dom.hi[axis] - dom.lo[axis]) / PIXELS) as f32;
    let (mut last, mut way) = (f32::NAN, 0.0f32);
    for p in positions.chunks_exact(3) {
        let step = p[axis] - last;
        last = p[axis];
        // 切れ目（NaN）の前後では、向きを忘れる
        if !step.is_finite() {
            way = 0.0;
        } else if step != 0.0 {
            if step * way < 0.0 {
                let at = (crate::origin::abs64(p[free], free) - dom.lo[free]) / width;
                let c = &mut turns[(at.max(0.0) as usize).min(columns - 1)];
                *c = (c.0 + 1, c.1.min(p[axis] - step).min(p[axis]), c.2.max(p[axis] - step).max(p[axis]));
            }
            way = step.signum();
        }
    }
    // ごく一部（sin(1/x) の原点のそばなど）の 1 列だけでは言わない
    (turns.windows(4).filter(|w| w.iter().map(|c| c.0).sum::<u32>() >= 8 && w.iter().all(|c| c.0 == 0 || c.2 - c.1 >= tall)).count() >= 4).then_some("（1 画素より細かく振れる所は、帯に見えます。細かすぎて、1 本ずつの波は見分けられません）")
}

/// 3D の面が、格子（`n`）より細かく重なっているか。重なっていれば、説明に足す文（描いた面は、間引いた標本でできた形なので、正しい形ではない）
pub(crate) fn note_3d(prog: &Program, dom: Domain, n: usize) -> Option<&'static str> {
    if prog.branch_sites() > 0 || prog.has_slow_pointwise() || prog.has_stairs() || prog.vars().len() != 3 {
        return None;
    }
    let step = [0, 1, 2].map(|c| (dom.hi[c] - dom.lo[c]) / n.max(2) as f64);
    (suspicion(prog, dom, step, 3) > 0.1).then_some("（面が格子より細かく重なり、細かすぎて 1 枚ずつは描けません。見えている模様は、正しい形ではありません）")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh;

    const DOM: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

    fn mended(src: &str) -> (Vec<f32>, Option<&'static str>) {
        let p = Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap();
        let mut line = mesh::implicit_curve_2d(&p, DOM, 320).positions;
        let note = mend_2d(&p, DOM, 320, true, &mut line, &mut Vec::new());
        (line, note)
    }

    /// 点 (x, y) の近く（1 画素半）に線があるか
    fn near(line: &[f32], x: f64, y: f64) -> bool {
        line.chunks_exact(9).filter(|s| s[..6].iter().all(|v| v.is_finite())).any(|s| {
            let s: Vec<f64> = s.iter().map(|v| *v as f64).collect();
            let d = [s[3] - s[0], s[4] - s[1]];
            let t = (((x - s[0]) * d[0] + (y - s[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-300)).clamp(0.0, 1.0);
            (s[0] + t * d[0] - x).hypot(s[1] + t * d[1] - y) < 0.017
        })
    }

    #[test]
    fn too_fine_curves_are_bands() {
        for src in ["sin(200(x^2+y^2))", "sin(1000x)", "cos(500x)cos(500y)", "sin(3000x+1000y)-0.5"] {
            let (line, note) = mended(src);
            assert!(note.is_some_and(|n| n.contains("帯")), "{src}");
            for (x, y) in [(2.03, 1.7), (-3.1, 4.4), (4.013, -4.02), (0.9, -3.3)] {
                assert!(near(&line, x, y), "{src}: ({x}, {y}) に線が無い");
            }
        }
    }

    /// 格子より細かく、画素より粗い波は、線の 1 本ずつ
    #[test]
    fn fine_curves_are_traced() {
        let (line, note) = mended("sin(150x)");
        assert_eq!(note, Some(""));
        let step = std::f64::consts::PI / 150.0;
        for k in [-200, -77, 0, 31, 238] {
            assert!(near(&line, k as f64 * step, 1.234), "{k} 本目");
        }
        let len = crate::system::curve_length(&line);
        assert!((len - 477.0 * 10.0).abs() < 60.0, "{len}");
    }

    #[test]
    fn plain_curves_stay() {
        for src in ["x^2+y^2-1", "sin(x)-y", "sin(3x)sin(3y)-0.1", "sec(300x)", "x y-1", "sin(300x)-2", "tan(x)-y"] {
            let p = Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap();
            let before = mesh::implicit_curve_2d(&p, DOM, 320).positions;
            let (line, note) = mended(src);
            assert!(note.is_none() && line.len() == before.len(), "{src}");
        }
    }
}
