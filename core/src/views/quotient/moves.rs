//! 類の点をつまんで動かす（文書 27 の NQ4）: 図のつかめる点と、つまんで動かした所 → スライダーの値（画面からの頼み `quotient`）
//!
//! - 成分がスライダー 1 つずつの点（`[a]_X`・`[(a,b)]_X`・`[(0,b)]_X`・ℂ なら `[a+bi]_X`）だけ。どの見方の点も、写しの全部をつまめる
//! - 平らな見方（基本の領域・元の点）では、つまみ始めからの動いた分を足す。辺を越えても、値は続いたまま
//! - 貼った形では、視線と面の交わりを絵の座標 $(s, t)$ に戻し、今の値にいちばん近い回数だけ回したものにする（1 周すると値は $L$ 増え、跳ばない）

use std::f64::consts::TAU;

use fieldnum::lattice::{self, V2};

use super::super::{split_args, split_outside, unwritten, Answer, Row};
use super::{class_texts, copies, float, group_of, pixel, translates, usable, Axis, Body, Drawing, Quot, View, RING, TUBE};
use crate::exact::term::Term;
use crate::parser::Tok;
use crate::scene::{InputPoint, Write, P3};

/// 表示の点どうしがこの画素より近ければ、写しは 1 つずつつまめない（取っ手の当たり判定ほど）
const APART: f64 = 10.0;

/// 類の行の見方（同じ図の商の行に合わせたもの。無ければ自分の ⚙）
pub(super) fn followed(row: &Row, g: &Quot) -> Vec<View> {
    let mut views: Vec<View> = Vec::new();
    for v in row.settings.text("follow").unwrap_or(row.settings.text("view").unwrap_or("")).split(',') {
        let v = usable(row, g, View::read(Some(v)));
        if !views.contains(&v) {
            views.push(v);
        }
    }
    views
}

/// 点の文の、成分ごとのスライダーの名前（スライダー 1 つでない成分と、ほかの成分にも出るスライダーは `None`）
fn sliders(row: &Row, g: &Quot, text: &str) -> [Option<String>; 2] {
    let text = text.trim();
    let inner = super::unwrapped(text).unwrap_or(text);
    let mut parts: Vec<String> = split_args(inner).unwrap_or_default().into_iter().map(|p| p.text).collect();
    if parts.len() == 1 && g.complex {
        // a + b i
        let sum: Vec<String> = split_outside(inner, '+').unwrap_or_default().into_iter().map(|p| p.text).collect();
        parts = match sum.as_slice() {
            [re, im] => match imaginary_part(im) {
                Some(b) => vec![re.clone(), b],
                None => Vec::new(),
            },
            _ => Vec::new(),
        };
    }
    if parts.len() != g.axes.len() {
        return [None, None];
    }
    let slider = |k: usize| {
        let name = unwritten(parts.get(k)?);
        let real = row.params.get(&name).is_some_and(|z| z.im == 0.0);
        let alone = parts.iter().enumerate().all(|(j, p)| j == k || !words(p).contains(&name));
        (real && alone).then_some(name)
    };
    [slider(0), slider(1)]
}

/// 式の文に出る文字
fn words(text: &str) -> Vec<String> {
    let toks = crate::parser::tokenize(text).unwrap_or_default();
    toks.into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect()
}

/// `bi`・`b i`・`i b`・`b*i` の b
fn imaginary_part(text: &str) -> Option<String> {
    let t: String = text.chars().filter(|c| !c.is_whitespace() && *c != '*').collect();
    let b = t.strip_suffix('i').or_else(|| t.strip_prefix('i'))?;
    (!b.is_empty()).then(|| b.to_string())
}

/// 類の点 p（行の文 `text`）の、つかめる点の全部
pub(super) fn handles(d: &Drawing, views: &[View], text: &str, p: &[Term]) -> Vec<InputPoint> {
    let (row, g) = (d.row, d.quot);
    let names = sliders(row, g, text);
    if names.iter().all(Option::is_none) {
        return Vec::new();
    }
    let mut out: Vec<InputPoint> = Vec::new();
    for v in views {
        let turn = *v == View::Glued;
        let write = |k: usize| match names.get(k).cloned().flatten() {
            Some(n) if turn => Write::Turn(n),
            Some(n) => Write::Param(n),
            None => Write::None,
        };
        let own = [float(&p[0]), p.get(1).map_or(0.0, float)];
        let spots = if *v == View::Cover {
            let apart = g.near.get(1).map_or(g.around(), |b| {
                let (a, b) = lattice::reduce(g.near[0], *b);
                a[0].hypot(a[1]).min(b[0].hypot(b[1]))
            });
            let all = if apart >= APART * pixel(row).0 { translates(row, g, own) } else { None };
            all.unwrap_or_else(|| vec![own]).into_iter().map(|q| g.spot(q)).collect()
        } else {
            copies(g, p)
        };
        for at in spots {
            let at = d.place(*v, at, 1.0);
            // 辺の上の点は、貼ると同じ所になる
            let seen = turn && out.iter().any(|h| (0..3).all(|k| (h.at[k] - at[k]).abs() < 1e-9));
            if !seen {
                out.push(InputPoint { at, write: [write(0), write(1), Write::None], within: None });
            }
        }
    }
    out
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(p: P3, dir: P3, u: f64) -> P3 {
    [p[0] + u * dir[0], p[1] + u * dir[1], p[2] + u * dir[2]]
}

/// つまんだ面: 面までの符号つきの距離（`far`）・外向きの法線・調べる半径
struct Surface<'a> {
    far: &'a dyn Fn(P3) -> f64,
    normal: &'a dyn Fn(P3) -> P3,
    reach: f64,
}

/// 視線を分けて調べる数（管の太さより十分細かく。もっと浅くかすめる所は、縁として扱う）
const LOOKS: usize = 512;

impl Surface<'_> {
    /// 視線（p を通る単位ベクトル dir の直線）の、原点にいちばん近い所と、その前後の調べる位置
    fn line(&self, p: P3, dir: P3) -> (P3, Vec<f64>) {
        (along(p, dir, -dot(p, dir)), (0..=LOOKS).map(|k| self.reach * (2.0 * k as f64 / LOOKS as f64 - 1.0)).collect())
    }

    /// 視線と面の交わり（手前から順に）
    fn hits(&self, p: P3, dir: P3) -> Vec<P3> {
        let (from, at) = self.line(p, dir);
        let value = |u: f64| (self.far)(along(from, dir, u));
        let mut out = Vec::new();
        for w in at.windows(2) {
            let (mut lo, mut hi, below) = (w[0], w[1], value(w[0]) < 0.0);
            if below == (value(hi) < 0.0) {
                continue;
            }
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if (value(mid) < 0.0) == below { lo = mid } else { hi = mid }
            }
            out.push(along(from, dir, 0.5 * (lo + hi)));
        }
        out
    }

    /// 面の点 h が、ほかの所に隠れずに見えているか
    fn sees(&self, h: P3, dir: P3) -> bool {
        self.hits(h, dir).first().is_none_or(|q| (0..3).all(|k| (q[k] - h[k]).abs() < 1e-3))
    }

    /// 視線の先の面の点。見えている点をつまんだなら、いちばん手前の交わり。隠れている点（裏側）なら、同じ向き（表か裏か）の交わりのうち
    /// 今の点 now にいちばん近いもの。交わらなければ、面にいちばん近づく所（輪郭で止まる）と偽
    fn meet(&self, p: P3, dir: P3, now: P3, seen: bool) -> (P3, bool) {
        let hits = self.hits(p, dir);
        if let (true, Some(q)) = (seen, hits.first()) {
            return (*q, true);
        }
        let front = |q: P3| dot((self.normal)(q), dir) < 0.0;
        let gap = |q: &P3| (0..3).map(|k| (q[k] - now[k]).powi(2)).sum::<f64>();
        let nearest = |list: Vec<P3>| list.into_iter().min_by(|a, b| gap(a).total_cmp(&gap(b)));
        let same: Vec<P3> = hits.iter().copied().filter(|q| front(*q) == front(now)).collect();
        if let Some(q) = nearest(same).or_else(|| nearest(hits)) {
            return (q, true);
        }
        let (from, at) = self.line(p, dir);
        let value = |u: f64| (self.far)(along(from, dir, u));
        let list: Vec<f64> = at.iter().map(|u| value(*u)).collect();
        let k = (0..=LOOKS).min_by(|a, b| list[*a].total_cmp(&list[*b])).unwrap_or(0);
        let (mut lo, mut hi) = (at[k.saturating_sub(1)], at[(k + 1).min(LOOKS)]);
        for _ in 0..100 {
            let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if value(a) < value(b) { hi = b } else { lo = a }
        }
        (along(from, dir, 0.5 * (lo + hi)), false)
    }
}

/// つまみ始めの点が見えていたか（トーラス・円柱。円ではいつも真）
fn visible(g: &Quot, h: P3, dir: P3) -> bool {
    match (g.axes.len(), g.torus()) {
        (1, _) => true,
        (_, true) => Surface { far: &tube, normal: &tube_normal, reach: RING + 2.0 * TUBE }.sees(h, dir),
        _ => h[0] * dir[0] + h[1] * dir[1] <= 0.0,
    }
}

fn tube(q: P3) -> f64 {
    (q[0].hypot(q[1]) - RING).hypot(q[2]) - TUBE
}

fn tube_normal(q: P3) -> P3 {
    let ring = q[0].hypot(q[1]).max(1e-300);
    let out = (ring - RING) / ring;
    [q[0] * out / TUBE, q[1] * out / TUBE, q[2] / TUBE]
}

/// 貼った形の上でつまんだ所 → 絵の座標 $(s, t)$（s と、トーラスの t は 1 の整数倍だけ決まらない）。視線（単位ベクトル）が無ければ p がそのまま面の点。
/// `now` は点の今の場所、`seen` は点が見えている側か。2 つ目の答えは、視線が面に当たったか
fn unglued(g: &Quot, p: P3, ray: Option<P3>, now: P3, seen: bool) -> (V2, bool) {
    if g.torus() {
        let (q, hit) = ray.map_or((p, true), |dir| Surface { far: &tube, normal: &tube_normal, reach: RING + 2.0 * TUBE }.meet(p, dir, now, seen));
        // `torus` の貼り終わりの逆: 輪の角は +y の向きから、管の角は真上から
        let out = (q[0].hypot(q[1]) - RING) * lattice::det(g.near[0], g.near[1]).signum();
        return ([(-q[0]).atan2(q[1]) / TAU, out.atan2(q[2]) / TAU], hit);
    }
    let r = g.around() / TAU;
    let mut hit = true;
    let q = match ray {
        None => p,
        // 円は z = 0 の平面の中
        Some(dir) if g.axes.len() == 1 => if dir[2].abs() > 1e-9 { along(p, dir, -p[2] / dir[2]) } else { p },
        Some(dir) => {
            // 軸のまわりだけを見る（高さはそのまま）。軸に沿った視線では、高さは決まらない
            let flat = dir[0].hypot(dir[1]);
            if flat < 1e-6 {
                [p[0], p[1], now[2]]
            } else {
                let u = -(p[0] * dir[0] + p[1] * dir[1]) / (flat * flat);
                let from = along(p, dir, u);
                let gap = r * r - from[0] * from[0] - from[1] * from[1];
                if gap <= 0.0 {
                    hit = false;
                    from
                } else {
                    let ends = [-1.0, 1.0].map(|e| along(from, dir, e * gap.sqrt() / flat));
                    if seen { ends[0] } else { ends[1] }
                }
            }
        }
    };
    ([q[1].atan2(q[0]) / TAU, if g.tube() { q[2] } else { 0.0 }], hit)
}

/// 画面からの頼み `quotient`: `名前,名前;glued か flat;つまんで動かした所;視線の向き（2D は 0）;つまみ始めの点の所;つまみ始めの値,値`
/// と、2 回目からは `;1`（つまみ始めの点が見えていた）か `;0`。→ 見出しに新しい値と、見えていたか `{"a":1.02,"b":0.3,"@seen":1}`
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let bad = || "内部エラー: つまんだ点の頼みの形が合っていません".to_string();
    let parts: Vec<&str> = args.split(';').collect();
    let [names, mode, p, dir, held, start, seen @ ..] = parts.as_slice() else { return Err(bad()) };
    let names: Vec<Option<String>> = names.split(',').map(|n| (!n.is_empty()).then(|| n.to_string())).collect();
    let list = |t: &str| t.split(',').map(|v| v.parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<Vec<_>>>();
    let three = |t: &str| list(t).and_then(|v| <[f64; 3]>::try_from(v).ok()).ok_or_else(bad);
    let (p, dir, held) = (three(p)?, three(dir)?, three(held)?);
    let start = list(start).filter(|v| v.len() == 2).ok_or_else(bad)?;
    let mut out = Vec::new();
    for (text, space) in class_texts(row).unwrap_or_default() {
        let g = Quot::new(row, &group_of(row, &space)?)?;
        let own = sliders(row, &g, &text);
        if own.iter().ne(names.iter().take(2)) {
            continue;
        }
        let now = g.point(row, &text)?.0;
        let now = [float(&now[0]), now.get(1).map_or(0.0, float)];
        let next: V2 = if *mode == "glued" {
            let size = dot(dir, dir).sqrt();
            let ray = (size > 0.0).then(|| dir.map(|v| v / size));
            let seen = seen.first().map_or_else(|| ray.is_none_or(|dir| visible(&g, held, dir)), |t| *t == "1");
            let at = g.spot(now);
            let place = g.stage(View::Glued, 1.0)(at);
            let (to, hit) = unglued(&g, p, ray, place, seen);
            // 裏の点も、輪郭の外まで引けば表に回る
            out.push(format!("\"@seen\":{}", u8::from(seen || !hit)));
            // 今の値にいちばん近い回数だけ回す
            let turn = |k: usize| if k == 0 || g.torus() { (to[k] - at[k]) - (to[k] - at[k]).round() } else { to[k] - at[k] };
            let step = g.plane([turn(0), turn(1)]);
            [now[0] + step[0], now[1] + step[1]]
        } else {
            [start[0] + p[0] - held[0], start[1] + p[1] - held[1]]
        };
        for (k, name) in own.iter().enumerate() {
            let Some(name) = name else { continue };
            let v = if g.axes[k] == Axis::Whole { next[k].round() } else { next[k] };
            out.push(format!("\"{name}\":{v}"));
        }
        break;
    }
    Ok(Answer { head: format!("{{{}}}", out.join(",")), data: Vec::new() })
}
