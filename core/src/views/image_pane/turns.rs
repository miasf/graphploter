//! 閉じた曲線を写した先が、点 $q$ のまわりを何回まわるか（偏角の変わり $\div 2\pi$）。
//!
//! 隣の標本との向きの差が小さくなるまで曲線を細かくして足す。$q$ を通る（差がいくら細かくしても縮まない・距離が 0 になる）、
//! 値が跳ぶ・値が無いときは、数を言わない。折れ線で届く曲線（陰関数）は、弦と本当の曲線のずれより $q$ に近ければ言わない。

use super::trace::{distance, to_segment, Path};
use super::{finite, short, PlaneMap, Shape};
use crate::scene::{Follow, Layer, MiniSeries, Role, Scene, Series};

type P = [f64; 2];

/// 隣の標本との向きの差の上限
const TURN: f64 = 0.3;
/// 二分する回数の上限
const DEPTH: u32 = 44;

/// 数えられないわけ
#[derive(Debug, PartialEq)]
enum Fail {
    Through,
    Jump,
    Missing,
}

/// $q$ から見た動き: パラメータと、初めからの偏角の変わり（周）
struct Walk {
    at: Vec<f64>,
    turned: Vec<f64>,
    /// 写した先が閉じているか
    closed: bool,
}

fn cross_angle(a: P, b: P) -> f64 {
    (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])
}

fn size(w: P) -> f64 {
    w[0].hypot(w[1])
}

fn walk(map: &PlaneMap, path: &Path, q: P) -> Result<Walk, Fail> {
    let seen = |s: &[f64]| -> Vec<P> { map.at(&path.at(s)).into_iter().map(|p| [p[0] - q[0], p[1] - q[1]]).collect() };
    let s = path.samples();
    let mut list: Vec<(f64, P)> = s.iter().copied().zip(seen(&s)).collect();
    if !list.iter().all(|(_, w)| finite(w)) {
        return Err(Fail::Missing);
    }
    let scale = list.iter().map(|(_, w)| size(*w)).fold(0.0, f64::max);
    let zero = 1e-9 * (scale + size(q));
    if scale <= zero {
        return Err(Fail::Through);
    }
    let mut open = vec![true; list.len() - 1];
    for _ in 0..DEPTH {
        let asked: Vec<usize> = (0..open.len()).filter(|&k| open[k]).collect();
        if asked.is_empty() {
            break;
        }
        let mids: Vec<f64> = asked.iter().map(|&k| 0.5 * (list[k].0 + list[k + 1].0)).collect();
        let found = seen(&mids);
        if !found.iter().all(finite) {
            return Err(Fail::Missing);
        }
        let (mut next, mut wants) = (Vec::with_capacity(list.len() + asked.len()), Vec::with_capacity(list.len() + asked.len()));
        let mut m = 0;
        for k in 0..list.len() {
            next.push(list[k]);
            if k == open.len() {
                break;
            }
            if open[k] {
                let b = found[m];
                next.push((mids[m], b));
                wants.push(cross_angle(list[k].1, b).abs() > TURN);
                wants.push(cross_angle(b, list[k + 1].1).abs() > TURN);
                m += 1;
            } else {
                wants.push(false);
            }
        }
        (list, open) = (next, wants);
    }
    if list.iter().any(|(_, w)| size(*w) <= zero) || touches(&seen, &list, zero) || path_is_close(map, path, q, zero) {
        return Err(Fail::Through);
    }
    if let Some(k) = (0..open.len()).find(|&k| open[k]) {
        // いくら細かくしても向きが揃わない: q のすぐそばなら通り、離れていれば値が跳ぶ
        let near = to_segment([0.0; 2], list[k].1, list[k + 1].1);
        return Err(if size(list[k].1).max(size(list[k + 1].1)) <= 1e-6 * scale || near > 0.0 && distance(list[k].1, list[k + 1].1) <= 1e-6 * scale { Fail::Through } else { Fail::Jump });
    }
    let mut sum = 0.0;
    let mut turned = vec![0.0];
    for w in list.windows(2) {
        sum += cross_angle(w[0].1, w[1].1);
        turned.push(sum / std::f64::consts::TAU);
    }
    let closed = distance(list[0].1, list[list.len() - 1].1) <= 1e-6 * scale;
    Ok(Walk { at: list.iter().map(|p| p.0).collect(), turned, closed })
}

/// 標本の間で q に触れて戻る所（向きが変わらないので、差だけでは見つからない）を、距離の小さい所を狭めて探す
fn touches(seen: &dyn Fn(&[f64]) -> Vec<P>, list: &[(f64, P)], zero: f64) -> bool {
    let d = |k: usize| size(list[k].1);
    // 隣の標本までの動きよりずっと遠い所からは、間で q に届かない
    let reach = |k: usize| 4.0 * (distance(list[k - 1].1, list[k].1) + distance(list[k].1, list[k + 1].1));
    (1..list.len() - 1).filter(|&k| d(k) <= d(k - 1) && d(k) <= d(k + 1) && d(k) <= reach(k)).any(|k| {
        let (mut a, mut b) = (list[k - 1].0, list[k + 1].0);
        for _ in 0..80 {
            let (p, r) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            let w = seen(&[p, r]);
            if size(w[0]) <= zero || size(w[1]) <= zero {
                return true;
            }
            if size(w[0]) < size(w[1]) { b = r } else { a = p }
        }
        false
    })
}

/// 折れ線の曲線で、弦と本当の曲線のずれの分だけ動かすと q を通りうるか
fn path_is_close(map: &PlaneMap, path: &Path, q: P, zero: f64) -> bool {
    let Path::Line(line) = path else { return false };
    let (to, bend) = (map.at(line), map.bend(line));
    let n = line.len();
    let step = |k: usize| distance(line[k], line[k + 1]);
    let angle = |k: usize| {
        let d = |k: usize| [line[k + 1][0] - line[k][0], line[k + 1][1] - line[k][1]];
        if k == 0 || k + 1 >= n { 0.0 } else { cross_angle(d(k - 1), d(k)).abs() }
    };
    (0..n - 1).any(|k| {
        // 弦の高さは、曲がる角 × 長さ ÷ 8 ほど。余裕を見て 4 倍
        let sag = 0.5 * step(k) * angle(k).max(angle(k + 1));
        let stretch = bend[k].axes()[0].max(bend[k + 1].axes()[0]);
        to_segment(q, to[k], to[k + 1]) <= zero.max(sag * stretch)
    })
}

/// 折れ線の輪を、反時計回りにそろえる（陰関数の曲線には向きが無いので）
fn counterclockwise(mut line: Vec<P>) -> Vec<P> {
    let area: f64 = line.windows(2).map(|w| w[0][0] * w[1][1] - w[0][1] * w[1][0]).sum();
    if area < 0.0 {
        line.reverse();
    }
    line
}

fn is_loop(path: &Path) -> bool {
    let (a, b) = path.range();
    let p = path.at(&[a, b]);
    let far = path.at(&super::trace::even((a, b), 16)).iter().map(|q| distance(*q, p[0])).fold(0.0, f64::max);
    distance(p[0], p[1]) <= 1e-6 * far
}

fn length(path: &Path) -> f64 {
    path.at(&path.samples()).windows(2).map(|w| distance(w[0], w[1])).filter(|d| d.is_finite()).sum()
}

pub(super) fn scene(map: &PlaneMap, shape: &Shape, q: P) -> Result<Scene, String> {
    // 閉じた線のうち、いちばん長いもの（無ければ、いちばん長い線）
    let path = shape
        .paths
        .iter()
        .max_by(|a, b| (is_loop(a), length(a)).partial_cmp(&(is_loop(b), length(b))).unwrap_or(std::cmp::Ordering::Equal))
        .ok_or("曲線の行を選んでください（点・式だけの行では数えられません）")?;
    let turned_line;
    let (path, exact) = match path {
        Path::Line(p) if is_loop(path) => {
            turned_line = Path::Line(counterclockwise(p.clone()));
            (&turned_line, false)
        }
        p => (p, matches!(p, Path::Exact { .. })),
    };
    let mut out = Scene::new("回った回数");
    let tiny = 1e-9;
    let name = if size(q) <= tiny { "原点".to_string() } else { format!("点 ({}, {})", short(q[0], tiny), short(q[1], tiny)) };
    out.point(Layer::new(Role::Result, &[[q[0], q[1], 0.0]]));
    match walk(map, path, q) {
        Err(Fail::Through) => out.note(format!("写した先が{name}を通るか、すぐそばなので、回った回数は数えられません")),
        Err(Fail::Jump) => out.note("写した先が途中で跳ぶので、回った回数は数えられません"),
        Err(Fail::Missing) => out.note("写した先の値が無い所があるので、回った回数は数えられません"),
        Ok(w) => {
            let total = w.turned[w.turned.len() - 1];
            let way = if exact { "" } else { "曲線を反時計回りに 1 周。" };
            if w.closed && (total - total.round()).abs() < 1e-3 {
                let n = total.round() as i64;
                let side = match n {
                    0 => "まわらない",
                    1.. => "反時計回り",
                    _ => "時計回り",
                };
                out.note(format!("{name}のまわりを回った回数 {}（{way}{side}）", n.to_string().replace('-', "−")));
            } else {
                out.note(format!("写した先が閉じていないので、回った回数は決まりません（{name}から見た向きの変わりは {} 周）", short(total, tiny)));
            }
            let (a, b) = path.range();
            // 小さなグラフには 400 点あれば足りる
            let every = w.at.len().div_ceil(400);
            let keep: Vec<usize> = (0..w.at.len()).filter(|k| k % every == 0 || k + 1 == w.at.len()).collect();
            out.graphs.push(MiniSeries {
                title: if exact { "偏角の変わり（周。横は曲線の t）" } else { "偏角の変わり（周。横は曲線に沿って 0〜1）" }.into(),
                xs: keep.iter().map(|&k| if exact { w.at[k] } else { (w.at[k] - a) / (b - a) }).collect(),
                series: vec![Series { name: String::new(), ys: keep.iter().map(|&k| w.turned[k]).collect() }],
                log: [false, false],
                follow: Follow::None,
            });
        }
    }
    Ok(out)
}
