//! 画面が画素ごとに描く行（GPU）の点検: `web/src/lib/gpu2dMaterial.ts` の `gWork` と同じ判定を CPU で行い、
//! 塗った画素の近くに解があるか・解の近くに塗った画素があるかを見る。
//! 判定の決まりを変えるときは、ここも同じに直す（f32 の丸めは見ない。区間は f64）

use super::{solutions, Field, Found, Frame, P3};
use graph_core::interval::{Dec, Interval};

/// 横の画素の数と、線の太さの半分
const WIDE: usize = 900;
const HALF: f64 = 1.5;

struct Box2 {
    lo: [f64; 2],
    hi: [f64; 2],
}

fn interval(f: &Field, b: &Box2) -> graph_core::interval::DecInterval {
    let boxes = [Interval::new(b.lo[0], b.hi[0]), Interval::new(b.lo[1], b.hi[1]), Interval::point(0.0)];
    f.prog.eval_interval_dec(&boxes[..f.prog.vars().len()])
}

fn value(f: &Field, p: [f64; 2]) -> f64 {
    let cols = [[p[0]], [p[1]], [0.0]];
    let refs: Vec<&[f64]> = cols.iter().take(f.prog.vars().len()).map(|c| &c[..]).collect();
    let mut out = [0.0];
    f.prog.eval_batch_real(&refs, &mut out);
    out[0]
}

/// 点の上の区間の符号（正 1・負 −1・決まらない 0）と大きさ。値が無ければ None
fn sign_at(f: &Field, p: [f64; 2]) -> Option<(i32, f64)> {
    let r = interval(f, &Box2 { lo: p, hi: p });
    (!r.is_empty() && r.lo > -1e30 && r.hi < 1e30).then(|| (if r.lo > 0.0 { 1 } else if r.hi < 0.0 { -1 } else { 0 }, r.lo.abs().max(r.hi.abs())))
}

/// 連続でない所のそばの零点を、9 点の隣どうしの間で探す（`gWork` の t ≥ 22）
fn beside(f: &Field, rim: u8, centre: impl Fn(usize) -> [f64; 2]) -> Option<[f64; 2]> {
    let sign: Vec<Option<i32>> = (0..9).map(|i| sign_at(f, centre(i)).map(|s| s.0)).collect();
    let set = |k: usize| sign[k].is_some_and(|s| s != 0);
    let mut pairs = [None; 3];
    for i in 0..9usize {
        for (m, j) in [(0, i.checked_sub(3)), (1, if i % 3 == 0 { None } else { Some(i - 1) })] {
            let Some(j) = j else { continue };
            if set(i) && set(j) && sign[i] != sign[j] {
                pairs[m] = Some((i, j));
            } else if set(i) && !set(j) {
                pairs[2] = Some((i, j));
            } else if sign[i].is_none() && set(j) {
                pairs[2] = Some((j, i));
            }
        }
    }
    pairs.into_iter().flatten().find_map(|(a, b)| {
        let (mut good, mut bad) = (centre(a), centre(b));
        let first = sign_at(f, good)?;
        // 両側の大きさ（反対側に値が無いうちは None）
        let (mut inner, mut outer) = (first.1, None);
        for step in 0..23 {
            if step == 11 && !(rim == 2 && outer.is_none() && inner < 0.1 * first.1) {
                break;
            }
            let m = [0.5 * (good[0] + bad[0]), 0.5 * (good[1] + bad[1])];
            match sign_at(f, m) {
                Some((s, v)) if s == first.0 => (good, inner) = (m, v),
                v => (bad, outer) = (m, v.map(|v| v.1).or(outer)),
            }
        }
        let zero = match outer {
            Some(o) => o.max(inner) < 0.1 * first.1,
            None => rim == 2 && inner < 2e-3 * first.1,
        };
        zero.then_some(good)
    })
}

/// 曲線 1 本の、画素の中心 c での濃さ（`gWork` の段 1）
fn line(f: &Field, c: [f64; 2], px: [f64; 2], rim: u8) -> f64 {
    let h = [px[0] * (0.5 + HALF), px[1] * (0.5 + HALF)];
    let part = |n: usize, i: usize| {
        let st = [2.0 * h[0] / n as f64, 2.0 * h[1] / n as f64];
        let lo = [c[0] - h[0] + st[0] * (i % n) as f64, c[1] - h[1] + st[1] * (i / n) as f64];
        Box2 { lo, hi: [lo[0] + st[0], lo[1] + st[1]] }
    };
    // 0 無い、1 必ずある、2 分からない（連続）、3 分からない（連続でない）
    let class = |b: &Box2| {
        let r = interval(f, b);
        if r.is_empty() || !r.may_contain_zero() {
            return 0;
        }
        if r.dec < Dec::Dac {
            return 3;
        }
        let mid = [0.5 * (b.lo[0] + b.hi[0]), 0.5 * (b.lo[1] + b.hi[1])];
        let v = [b.lo, b.hi, [b.lo[0], b.hi[1]], [b.hi[0], b.lo[1]], mid].map(|p| value(f, p));
        if v.iter().any(|v| *v > 0.0) && v.iter().any(|v| *v < 0.0) { 1 } else { 2 }
    };
    let mut found = None;
    let mut done = match class(&part(1, 0)) {
        0 => return 0.0,
        1 => 1,
        _ => 0,
    };
    for n in [2, 4] {
        if done != 0 {
            break;
        }
        let all: Vec<i32> = (0..n * n).map(|i| class(&part(n, i))).collect();
        if all.contains(&1) {
            done = 1;
        } else if all.iter().all(|c| *c == 0) {
            return 0.0;
        } else if n == 4 {
            if !all.contains(&2) {
                return 0.0;
            }
            done = 2;
        } else if rim > 0 && !all.contains(&2) {
            let centre = |i: usize| { let b = part(3, i); [0.5 * (b.lo[0] + b.hi[0]), 0.5 * (b.lo[1] + b.hi[1])] };
            found = beside(f, rim, centre);
            if found.is_none() {
                return 0.0;
            }
            done = 1;
        }
    }
    if done == 2 {
        let a = [px[0] * (HALF - 0.5).max(0.25), px[1] * (HALF - 0.5).max(0.25)];
        if class(&Box2 { lo: [c[0] - a[0], c[1] - a[1]], hi: [c[0] + a[0], c[1] + a[1]] }) == 0 {
            return 0.0;
        }
    }
    let v = value(f, c);
    let e = [1e-4 * px[0], 1e-4 * px[1]];
    let g = [(value(f, [c[0] + e[0], c[1]]) - value(f, [c[0] - e[0], c[1]])) / 2e-4, (value(f, [c[0], c[1] + e[1]]) - value(f, [c[0], c[1] - e[1]])) / 2e-4];
    let mut d = if v == 0.0 { 0.0 } else { v.abs() / g[0].hypot(g[1]) };
    if let Some(p) = found {
        let straight = ((p[0] - c[0]) / px[0]).hypot((p[1] - c[1]) / px[1]);
        d = if d < 1e30 { d.min(straight) } else { straight };
    }
    if done == 2 {
        if v != 0.0 && g == [0.0, 0.0] {
            return 0.0;
        }
        return if d < 1e30 && d > HALF + 0.5 { 0.0 } else { 1.0 };
    }
    if d < 1e30 { 1.0 - ((d - HALF + 0.5).clamp(0.0, 1.0)) } else { 1.0 }
}

/// 連続でない所（値が決まる所の端・段・極）のありうる GLSL か。`web/src/lib/gpu2dMaterial.ts` の `rimDefine` と同じ見分け
pub fn broken(glsl: &str) -> u8 {
    const CALLS: [&str; 20] =
        ["sqrt", "ln", "log", "log2", "log10", "pow", "asin", "acos", "acosh", "atanh", "floor", "ceil", "round", "mod", "sign", "nanout", "tan", "cot", "sec", "csc"];
    let word = |t: &str| t.chars().take_while(|c| c.is_alphanumeric()).collect::<String>();
    let uses = |list: &[&str]| list.iter().any(|f| glsl.split(&format!("gi_{f}(")).skip(1).any(|t| t[word(t).len()..].starts_with([',', ')'])));
    let constant = |name: &str| glsl.split(&format!("Div {name} = Div(")).nth(1).is_some_and(|t| t.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()));
    let divided = glsl.split("gi_div(").skip(1).filter_map(|t| t.split_once(", ").filter(|(a, _)| a.len() < 8)).any(|(_, t)| !constant(&word(t)));
    let open = divided || uses(&["ln", "log", "log2", "log10", "atanh", "tan", "cot", "sec", "csc", "nanout"]);
    if !open && uses(&["sqrt", "pow", "asin", "acos", "acosh"]) { 2 } else { u8::from(divided || uses(&CALLS)) }
}

/// 点検。`rim` は、定義域の縁のそばの曲線を探す決まりを入れるか（切ると、2027-01-02 までの決まり）
pub fn check(eq: Option<&Field>, cuts: &[Field], strict: &[bool], frame: Frame, rim: u8, extra: &[[P3; 3]], out: &mut Found) {
    let high = ((WIDE as f64 * frame.size[1] / frame.size[0]).round() as usize).clamp(50, 2400);
    // 縦に長すぎるときは横を減らす
    let px = [frame.size[0] / WIDE as f64, frame.size[1] / high as f64];
    let centre = |i: usize, j: usize| [frame.lo[0] + (i as f64 + 0.5) * px[0], frame.lo[1] + (j as f64 + 0.5) * px[1]];
    let inside = |q: [f64; 2], skip: usize| cuts.iter().enumerate().all(|(k, g)| k == skip || { let v = value(g, q); if strict.get(k) == Some(&true) && eq.is_none() { v < 0.0 } else { v <= 1e-9 } });
    let curves: Vec<(usize, &Field)> = match eq {
        Some(f) => vec![(usize::MAX, f)],
        None => cuts.iter().enumerate().filter(|(k, _)| strict.get(*k) != Some(&true)).collect(),
    };
    // メッシュの添えの線（段の端だけで成り立つ解など）は、画素の絵に重ねて描く
    let drawn = super::Near::new(extra.to_vec(), 0.02);
    for (own, f) in curves {
        let mut paint = vec![0.0f32; WIDE * high];
        // 0 を含まない升をまとめて飛ばす
        let mut todo = vec![(0usize, WIDE, 0usize, high)];
        while let Some((a, b, c, d)) = todo.pop() {
            let m = HALF + 1.0;
            let bx = Box2 { lo: [frame.lo[0] + (a as f64 - m) * px[0], frame.lo[1] + (c as f64 - m) * px[1]], hi: [frame.lo[0] + (b as f64 + m) * px[0], frame.lo[1] + (d as f64 + m) * px[1]] };
            let r = interval(f, &bx);
            if r.is_empty() || !r.may_contain_zero() {
                continue;
            }
            if b - a <= 4 && d - c <= 4 {
                for j in c..d {
                    for i in a..b {
                        paint[j * WIDE + i] = line(f, centre(i, j), px, rim) as f32;
                    }
                }
            } else if b - a >= d - c {
                let m = (a + b) / 2;
                todo.extend([(a, m, c, d), (m, b, c, d)]);
            } else {
                let m = (c + d) / 2;
                todo.extend([(a, b, c, m), (a, b, m, d)]);
            }
        }
        // 塗った画素 → 解
        let on: Vec<P3> = (0..paint.len()).filter(|&k| paint[k] > 0.3).map(|k| (centre(k % WIDE, k / WIDE), k)).filter(|(q, _)| cuts.is_empty() || inside(*q, own)).map(|(q, _)| frame.unit([q[0], q[1], 0.0])).collect();
        super::satisfied(std::slice::from_ref(f), false, super::thin(on, 5_000), LEVELS, out);
        // 解 → 塗った画素
        for q in solutions(f).iter().filter(|q| frame.inside(q, 0.01)) {
            let (x, y) = (q[0] * WIDE as f64, q[1] * high as f64);
            let p = frame.world(*q);
            if !cuts.is_empty() && !inside([p[0], p[1]], own) {
                continue;
            }
            out.solutions += 1;
            let mut best = if extra.is_empty() { f64::INFINITY } else { drawn.distance(q) * WIDE as f64 };
            for j in (y as usize).saturating_sub(10)..(y as usize + 11).min(high) {
                for i in (x as usize).saturating_sub(10)..(x as usize + 11).min(WIDE) {
                    if paint[j * WIDE + i] > 0.3 {
                        best = best.min((i as f64 + 0.5 - x).hypot(j as f64 + 0.5 - y));
                    }
                }
            }
            for (k, l) in [2.0, 4.0, 9.0].into_iter().enumerate() {
                if best > l {
                    out.lost[k] += 1;
                    out.remark(k, || format!("画素が無い ({:.5}, {:.5})", p[0], p[1]));
                }
            }
        }
    }
}

const LEVELS: [f64; 3] = [3.5e-3, 7e-3, 1.5e-2];
