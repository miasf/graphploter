//! 体積の図（$f(x,y,z)$ の値を色で読む図・霧・不等式の重み）の、奥行きの読み方: 1 本の視線の上の値を、式から計算し直して答える。
//!
//! 図は粗い格子で描くが、ここは視線 $\mathbf p(s)=\mathbf o+s\mathbf d$（$\lVert\mathbf d\rVert=1$ なので $s$ は実の長さ）の上で式をそのまま計算する。
//! 画面が `askView('raydepth', …)` で頼む（[`answer`]）。絵は作らない。
//!
//! 引数の文は `o;d;s0,s1;次元;軸;断面の値;回転（ラジアン）;回転の中心;見せ方;範囲の式`。点は表示中の座標（横, 奥, 縦）、`s0,s1` は視線が表示範囲の箱
//! （切り口で切っていれば、その残り）の中にある間。`s0,s1,s` と 3 つ目を書けば、そこの値も答える（`here`）。見せ方は、$w=f$ の値なら `w`、ほかは空。範囲の式は `clip_region.rs` と同じ条件（無ければ空）。
//!
//! 答えの見出し（JSON）:
//! - `total`: $\int f\,ds$ と誤差の見積もり（値 × 長さ）。発散・確かめられないときは null で、`trouble` に理由
//! - `max`: 一番大きい値と、その値をとる $s$ の全部（$[a,b]$ の並び。1 点なら $a=b$）。限りなく大きくなるなら null で `unbounded`
//! - `plus`・`minus`: 正の部分・負の部分の大きさと重心 $\int s|f|\,ds\big/\int|f|\,ds$（0 なら null）
//! - `pieces`: 値のある間 $[a,b]$ の並び（範囲の外・定義されない所は入れない。0 で埋めない）
//! - `sure`: 区間演算で「見落とした細い山が無い」と確かめられたか
//!
//! 数の列は、グラフの点 $(s-s_0,\ f/u)$ の並び（切れ目は NaN）。$u$ は見出しの `unit`（ふつう 1。値が単精度に入らない大きさのときだけ別の数）。
//!
//! 求め方は `core/fieldnum/src/ray.rs`（式を知らない、計算の芯）。

use super::{Answer, Row};
use crate::clip_region::Region;
use crate::equation::{self, Plot, Space};
use crate::eval::Program;
use crate::interval::{Dec, Interval};
use fieldnum::ray::{profile, thinned, unit, Hull, Line, Part, Profile};

/// 頼みの引数
struct Asked {
    o: [f64; 3],
    d: [f64; 3],
    span: [f64; 2],
    here: Option<f64>,
    space: Space,
    hidden: bool,
    region: Option<String>,
}

fn read(args: &str) -> Option<Asked> {
    let parts: Vec<&str> = args.splitn(10, ';').collect();
    let [head @ .., look, region] = parts.as_slice() else { return None };
    let numbers = |p: &&str| -> Option<Vec<f64>> { p.split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse().ok()).collect() };
    let [o, d, span, dims, axes, slice, rotation, center] = <[Vec<f64>; 8]>::try_from(head.iter().map(numbers).collect::<Option<Vec<_>>>()?).ok()?;
    let dims = *dims.first().filter(|d| **d >= 3.0)? as usize;
    let axes: [usize; 3] = axes.iter().map(|a| *a as usize).collect::<Vec<_>>().try_into().ok()?;
    if axes.iter().any(|a| *a >= dims) || slice.len() != dims {
        return None;
    }
    let mut space = Space::basic(dims, axes, slice);
    if rotation.len() != space.rotation.len() || center.len() != space.center.len() {
        return None;
    }
    space.rotation = rotation;
    space.center = center;
    let finite = |v: &[f64]| v.iter().all(|v| v.is_finite());
    let [o, d]: [[f64; 3]; 2] = [o.try_into().ok()?, d.try_into().ok()?];
    let (span, here) = match span[..] {
        [a, b] => ([a, b], None),
        [a, b, s] => ([a, b], Some(s)),
        _ => return None,
    };
    let size = d.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !(finite(&o) && finite(&d) && finite(&span) && size > 0.0) {
        return None;
    }
    Some(Asked { o, d: d.map(|v| v / size), span, here, space, hidden: look.trim() == "w", region: Some(region.trim()).filter(|r| !r.is_empty()).map(String::from) })
}

/// 視線の上で読む値: 中身 $f$（無ければ 1）と、中の条件 $G_k\le0$
struct Body {
    what: &'static str,
    f: Option<Program>,
    cuts: Vec<Program>,
}

/// 式の図形 → 視線の上で読む値
fn body(plot: &Plot) -> Result<Body, String> {
    let split = |what, prog: &Program| match prog.single_case() {
        Some((f, cuts, _)) => Body { what, f: Some(f), cuts },
        None => Body { what, f: Some(prog.clone()), cuts: Vec::new() },
    };
    match plot {
        Plot::Scalar { prog, .. } => Ok(split("value", prog)),
        Plot::Implicit { prog, .. } => Ok(split("sides", prog)),
        Plot::System { base: None, eqs, cuts, .. } if eqs.is_empty() && !cuts.is_empty() => Ok(Body { what: "region", f: None, cuts: cuts.clone() }),
        _ => Err("この行は、視線の上の値を出せません".into()),
    }
}

/// 頼みに答える
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let q = read(args).ok_or("内部エラー: 視線の頼みの形が合っていません")?;
    if !(q.span[0] < q.span[1]) {
        return Err("視線が表示範囲の箱を通りません".into());
    }
    let region = q.region.as_deref().map(|text| Region::parse(text, row.params).map(Region::exact)).transpose()?;
    let before = equation::flat_view();
    equation::set_flat_view(false);
    let made = if q.hidden {
        equation::hidden_field(row.source, row.params, &q.space).map(|(f, _)| {
            crate::expand::note_params(f.used_params());
            match f.single_case() {
                Some((f, cuts, _)) => Body { what: "value", f: Some(f), cuts },
                None => Body { what: "value", f: Some(f), cuts: Vec::new() },
            }
        })
    } else {
        crate::with_plot_in(row.source, row.params, &q.space, body)
    };
    equation::set_flat_view(before);
    let b = made?;
    let (p, here) = along(&b, region.as_ref(), &q);
    Ok(Answer { head: head(b.what, &p, here), data: thinned(&p, q.span[0], q.span[1] - q.span[0]) })
}

fn along(b: &Body, region: Option<&Region>, q: &Asked) -> (Profile, Option<f64>) {
    // 範囲の式は、元の座標の全部（表示していない座標は断面の値）で決まる
    let world = |shown: [f64; 3]| -> Vec<f64> {
        let mut w = q.space.slice.clone();
        q.space.axes.iter().zip(shown).for_each(|(&a, v)| w[a] = v);
        w
    };
    let values = |s: &[f64]| -> Vec<f64> {
        let cols: [Vec<f64>; 3] = std::array::from_fn(|k| s.iter().map(|s| q.o[k] + s * q.d[k]).collect());
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let mut out = vec![1.0; s.len()];
        if let Some(f) = &b.f {
            f.eval_batch_real(&inputs, &mut out);
        }
        let mut g = vec![0.0; s.len()];
        for c in &b.cuts {
            c.eval_batch_real(&inputs, &mut g);
            out.iter_mut().zip(&g).for_each(|(v, g)| if !(*g <= 0.0) { *v = f64::NAN });
        }
        if let Some(r) = region {
            let mut full = vec![Vec::with_capacity(s.len()); q.space.slice.len()];
            for i in 0..s.len() {
                for (c, v) in full.iter_mut().zip(world([cols[0][i], cols[1][i], cols[2][i]])) {
                    c.push(v);
                }
            }
            out.iter_mut().zip(r.values(&full)).for_each(|(v, h)| if !(h <= 0.0) { *v = f64::NAN });
        }
        out
    };
    let hull = |a: f64, z: f64| -> Hull {
        let boxes: [Interval; 3] = std::array::from_fn(|k| {
            let (u, v) = (q.o[k] + a * q.d[k], q.o[k] + z * q.d[k]);
            Interval::new(u.min(v), u.max(v))
        });
        let mut whole = true;
        for c in &b.cuts {
            let g = c.eval_interval_dec(&boxes);
            if g.is_empty() || g.lo > 0.0 {
                return Hull::Empty;
            }
            whole &= g.hi <= 0.0 && g.dec >= Dec::Def;
        }
        if let Some(r) = region {
            let (lo, hi) = (world(boxes.map(|b| b.lo)), world(boxes.map(|b| b.hi)));
            let all: Vec<Interval> = lo.iter().zip(&hi).map(|(l, h)| Interval::new(*l, *h)).collect();
            let g = r.range(&all);
            if g.0 > 0.0 {
                return Hull::Empty;
            }
            whole &= g.1 <= 0.0;
        }
        match &b.f {
            None => Hull::Known { lo: 1.0, hi: 1.0, whole },
            Some(f) => {
                let v = f.eval_interval_dec(&boxes);
                if v.is_empty() {
                    return Hull::Empty;
                }
                Hull::Known { lo: v.lo, hi: v.hi, whole: whole && v.dec >= Dec::Def }
            }
        }
    };
    let usable = b.f.iter().chain(&b.cuts).all(|p| p.supports_interval());
    let here = q.here.map(|s| values(&[s])[0]).filter(|v| v.is_finite());
    (profile(&Line { values: &values, hull: if usable { Some(&hull) } else { None } }, q.span[0], q.span[1]), here)
}

fn head(what: &str, p: &Profile, here: Option<f64>) -> String {
    let num = |v: f64| if v.is_finite() { v.to_string() } else { "null".into() };
    let spans = |list: &[(f64, f64)]| format!("[{}]", list.iter().map(|(a, b)| format!("[{},{}]", num(*a), num(*b))).collect::<Vec<_>>().join(","));
    let part = |q: &Part| q.center().map_or("null".into(), |c| format!("{{\"mass\":{},\"center\":{}}}", num(q.mass), num(c)));
    // 発散する積分では、正・負の部分の大きさも決まらない
    let (plus, minus) = if p.total.is_some() { (part(&p.plus), part(&p.minus)) } else { ("null".into(), "null".into()) };
    let max = p.max.as_ref().map_or("null".into(), |(v, at)| format!("{{\"value\":{},\"at\":{}}}", num(*v), spans(at)));
    format!(
        "{{\"what\":\"{what}\",\"total\":{},\"error\":{},\"trouble\":\"{}\",\"max\":{max},\"unbounded\":{},\"plus\":{plus},\"minus\":{minus},\"pieces\":{},\"sure\":{},\"unit\":{},\"here\":{}}}",
        p.total.map_or("null".into(), num),
        num(p.error),
        p.trouble,
        p.unbounded,
        spans(&p.pieces),
        p.sure,
        num(unit(p)),
        here.map_or("null".into(), num)
    )
}

/// 視線の合計などの図のための、表示範囲の形（`clip_region.rs`）の縁までの距離の格子: 引数は `n;箱の 6 つの数;軸;断面の値;範囲の式`、
/// 答えの数の列は 1 辺 n 点（x が最も速く変わる）の、縁までの符号つきの距離の見積もり（負なら中。格子の 1.5 マスで頭打ち）
pub fn mask(row: &Row, args: &str) -> Result<Answer, String> {
    let wrong = "内部エラー: 範囲の形の頼みの形が合っていません";
    let parts: Vec<&str> = args.splitn(5, ';').collect();
    let [n, ends, axes, slice, text] = parts.as_slice() else { return Err(wrong.into()) };
    let numbers = |p: &str| -> Vec<f64> { p.split(',').filter_map(|s| s.trim().parse().ok()).collect() };
    let (ends, axes, slice) = (numbers(ends), numbers(axes), numbers(slice));
    let n: usize = n.trim().parse().ok().filter(|n| (2..=256).contains(n)).ok_or(wrong)?;
    if ends.len() != 6 || axes.len() != 3 || axes.iter().any(|a| *a as usize >= slice.len()) {
        return Err(wrong.into());
    }
    let region = Region::parse(text, row.params)?;
    let h: [f64; 3] = std::array::from_fn(|k| (ends[2 * k + 1] - ends[2 * k]) / (n - 1) as f64);
    let count = n * n * n;
    let mut cols: Vec<Vec<f64>> = slice.iter().map(|v| vec![*v; count]).collect();
    for i in 0..count {
        for (k, q) in [i % n, i / n % n, i / n / n].into_iter().enumerate() {
            cols[axes[k] as usize][i] = ends[2 * k] + h[k] * q as f64;
        }
    }
    let g = region.values(&cols);
    let far = 1.5 * h.iter().fold(0.0f64, |m, v| m.max(*v));
    let data = (0..count)
        .map(|i| {
            let mut slope = 0.0;
            for (k, (q, step)) in [(i % n, 1), (i / n % n, n), (i / n / n, n * n)].into_iter().enumerate() {
                let (a, b) = (if q > 0 { i - step } else { i }, if q + 1 < n { i + step } else { i });
                let d = (g[b] - g[a]) / (h[k] * ((b - a) / step) as f64);
                slope += d * d;
            }
            let d = g[i] / slope.sqrt();
            (if d.is_finite() { d.clamp(-far, far) } else if g[i] <= 0.0 { -far } else { far }) as f32
        })
        .collect();
    Ok(Answer { head: format!("{{\"n\":{n}}}"), data })
}
