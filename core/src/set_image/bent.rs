//! 曲がった写像の像 $\{(f(u,v),g(u,v))\mid(u,v)\in D\}$ の縁の線と印（教材の図 ef2）: 極座標で書いた円環・$(u^2,v)$・$(e^u\cos v,e^u\sin v)$ など。
//! 1 対 1 のアフィン写像の像は、元の領域の縁をそのまま写す（[`super::boundary_lines`]）。ここでは、写した縁が像の縁とは限らない。
//!
//! 像の縁は、$D$ の縁を写した線と、ヤコビ行列式が 0 の線（折り目）を写した線の上にしかない。その線の所々で、すぐ両側の点と線の上の点が
//! 像に入るかを調べ、[`Triple`] の表（文書 11 の 2.2）で、実線・破線・引かないを決める。種類の変わる所は二分法で詰める。
//!
//! 点が像に入るかは、$f(u)=q$ の解を、近くの升から始めるニュートン法で全部たどり、解が $D$ に入るか（[`SetScene::center_at`]）で決める。
//! 扇形の継ぎ目 $\theta=0,2\pi$ は、どちらかが $D$ に入れば線の上も入る。決まらない所が残ったら、線を 1 本も描かない（違う縁を描くより、無いほうがよい）。

use crate::boundary::{self, EdgeKind, SetScene, Triple};
use crate::diff;
use crate::eval::Program;
use crate::mesh::{self, Domain};
use crate::parser::Expr;

type P2 = [f64; 2];

/// 調べる中身: 元の領域の所属の式、写像と微分、ヤコビ行列式
pub(super) struct Bent {
    scene: SetScene,
    map: [Program; 2],
    /// $f_u, f_v, g_u, g_v$
    slopes: [Program; 4],
    fold: Program,
}

/// 縁の線（NaN の組で区切る）と、○・●。座標は像の成分
#[derive(Default)]
pub(super) struct Edges {
    pub solid: Vec<f64>,
    pub dashed: Vec<f64>,
    pub holes: Vec<f64>,
    pub marks: Vec<f64>,
}

/// 縁を作れる形なら、その中身。`items` と `clauses` は変数が座標の名前の式
pub(super) fn of(items: &[Expr], clauses: &[Vec<crate::logic::Lit>], compile: &dyn Fn(&Expr) -> Result<Program, String>, coords: &[String; 3]) -> Option<Box<Bent>> {
    let [f, g] = items else { return None };
    if clauses.is_empty() || clauses.iter().any(|c| c.is_empty() || c.iter().any(|l| l.op == crate::logic::Op::Eq)) {
        return None;
    }
    let d = |e: &Expr, k: usize| diff::diff(e, &coords[k]).ok();
    let j = [d(f, 0)?, d(f, 1)?, d(g, 0)?, d(g, 1)?];
    let det = diff::sub(diff::mul(j[0].clone(), j[3].clone()), diff::mul(j[1].clone(), j[2].clone()));
    let scene = SetScene::from_lits(clauses, 2, compile).ok()?;
    let [a, b, c, e] = &j;
    Some(Box::new(Bent {
        scene,
        map: [compile(f).ok()?, compile(g).ok()?],
        slopes: [compile(a).ok()?, compile(b).ok()?, compile(c).ok()?, compile(e).ok()?],
        fold: compile(&det).ok()?,
    }))
}

fn at(p: &Program, u: P2) -> f64 {
    let mut out = [0.0];
    let cols: [&[f64]; 3] = [&u[..1], &u[1..], &[0.0]];
    p.eval_batch_real(&cols[..p.vars().len().min(3)], &mut out);
    out[0]
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(a: P2) -> f64 {
    a[0].hypot(a[1])
}

fn between(a: P2, b: P2, t: f64) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// 升の数（元の箱と、像の側の置き場）と、線 1 本で調べる所の数（動かしている間は粗く）
const CELLS: usize = 40;
const BINS: usize = 64;
const PROBES: (usize, usize) = (48, 16);

/// 像の側の点から、始める所を引く表
struct Seeds {
    lo: P2,
    step: P2,
    bins: Vec<Vec<u32>>,
    /// 升の真ん中と、写した先の箱（広げてある）
    cells: Vec<(P2, [f64; 4])>,
}

impl Seeds {
    fn new(b: &Bent, dom: &Domain, view: [f64; 4]) -> Seeds {
        let node = |i: usize, j: usize| [dom.lo[0] + (dom.hi[0] - dom.lo[0]) * i as f64 / CELLS as f64, dom.lo[1] + (dom.hi[1] - dom.lo[1]) * j as f64 / CELLS as f64];
        let us: Vec<P2> = (0..=CELLS).flat_map(|j| (0..=CELLS).map(move |i| (i, j))).map(|(i, j)| node(i, j)).collect();
        let cols = [us.iter().map(|u| u[0]).collect::<Vec<_>>(), us.iter().map(|u| u[1]).collect(), vec![0.0; us.len()]];
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let values = b.map.each_ref().map(|p| {
            let mut out = vec![0.0; us.len()];
            p.eval_batch_real(&inputs[..p.vars().len().min(3)], &mut out);
            out
        });
        let step = [(view[1] - view[0]) / BINS as f64, (view[3] - view[2]) / BINS as f64];
        let mut s = Seeds { lo: [view[0], view[2]], step, bins: vec![Vec::new(); BINS * BINS], cells: Vec::new() };
        for j in 0..CELLS {
            for i in 0..CELLS {
                let k = [j * (CELLS + 1) + i, j * (CELLS + 1) + i + 1, (j + 1) * (CELLS + 1) + i, (j + 1) * (CELLS + 1) + i + 1];
                let mut r = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
                for v in k.iter().map(|&k| [values[0][k], values[1][k]]).filter(|v| v[0].is_finite() && v[1].is_finite()) {
                    r = [r[0].min(v[0]), r[1].max(v[0]), r[2].min(v[1]), r[3].max(v[1])];
                }
                if r[0] > r[1] {
                    continue;
                }
                // 升の中でふくらむ分と、縁のすぐ外の点を拾う分（広げすぎると、始める所が何倍にも増えて遅い）
                let (w, h) = (0.2 * (r[1] - r[0]) + 0.02 * step[0], 0.2 * (r[3] - r[2]) + 0.02 * step[1]);
                let r = [r[0] - w, r[1] + w, r[2] - h, r[3] + h];
                let cut = |v: f64, a: usize| ((v - s.lo[a]) / s.step[a]).floor().clamp(-1.0, BINS as f64) as i64;
                let id = s.cells.len() as u32;
                for y in cut(r[2], 1).max(0)..=cut(r[3], 1).min(BINS as i64 - 1) {
                    for x in cut(r[0], 0).max(0)..=cut(r[1], 0).min(BINS as i64 - 1) {
                        s.bins[y as usize * BINS + x as usize].push(id);
                    }
                }
                s.cells.push((node(i, j).into_iter().zip(node(i + 1, j + 1)).map(|(a, b)| 0.5 * (a + b)).collect::<Vec<_>>().try_into().unwrap(), r));
            }
        }
        s
    }

    fn near(&self, q: P2) -> impl Iterator<Item = P2> + '_ {
        let cell = [0, 1].map(|a| ((q[a] - self.lo[a]) / self.step[a]).floor());
        let inside = cell.iter().all(|c| (0.0..BINS as f64).contains(c));
        let bin = if inside { self.bins[cell[1] as usize * BINS + cell[0] as usize].as_slice() } else { &[] };
        bin.iter().map(|&k| &self.cells[k as usize]).filter(move |(_, r)| (r[0]..=r[1]).contains(&q[0]) && (r[2]..=r[3]).contains(&q[1])).map(|c| c.0)
    }
}

struct Look<'a> {
    b: &'a Bent,
    scene: SetScene,
    seeds: Seeds,
    dom: Domain,
    /// 元の箱の対角線・像の側の対角線
    from: f64,
    to: f64,
}

impl Look<'_> {
    fn image(&self, u: P2) -> P2 {
        [at(&self.b.map[0], u), at(&self.b.map[1], u)]
    }

    fn jacobian(&self, u: P2) -> [f64; 4] {
        self.b.slopes.each_ref().map(|p| at(p, u))
    }

    /// $f(u)=q$ の解を `u` から探す（最小 2 乗の向きのニュートン法。ヤコビ行列式が 0 の所へも進める）
    fn solve(&self, q: P2, mut u: P2) -> Option<P2> {
        let goal = 1e-13 * self.to;
        let (mut best, mut stuck) = (f64::INFINITY, 0);
        // 折り目の上の解（u² = 0 など）は半分ずつしか近づかない: 差が十分小さくなった後も、動きが止まるまで進める
        let (mut last, mut before) = (f64::INFINITY, f64::INFINITY);
        let mut there: Option<P2> = None;
        for _ in 0..80 {
            let r = sub(q, self.image(u));
            let size = length(r);
            if !size.is_finite() {
                return None;
            }
            if size <= goal && last <= 1e-9 * self.from {
                return Some(u);
            }
            // 差が小さくなった後の動きが縮まないのは、つぶれた辺（極座標の r = 0）の上: 向きは何でもよいので、着いた所を答える
            if let Some(p) = there.filter(|_| size > goal || last > 0.8 * before) {
                return Some(p);
            }
            if size <= goal {
                there = Some(u);
            }
            before = last;
            stuck = if size < 0.7 * best || size <= goal { 0 } else { stuck + 1 };
            best = best.min(size);
            if stuck > 4 {
                break;
            }
            let [a, b, c, d] = self.jacobian(u);
            // (JᵀJ + λI) s = Jᵀ r。λ は、行列式が 0 でない所の答えを変えないほど小さく
            let (n, m, k) = (a * a + c * c, b * b + d * d, a * b + c * d);
            let tiny = 1e-14 * (n + m) + 1e-300;
            let det = (n + tiny) * (m + tiny) - k * k;
            let (x, y) = (a * r[0] + c * r[1], b * r[0] + d * r[1]);
            let mut s = [((m + tiny) * x - k * y) / det, ((n + tiny) * y - k * x) / det];
            let most = 0.25 * self.from;
            let len = length(s);
            if !len.is_finite() {
                return None;
            }
            last = len;
            if len > most {
                s = s.map(|v| v * most / len);
            }
            u = [u[0] + s[0], u[1] + s[1]];
            if (0..2).any(|k| u[k] < self.dom.lo[k] - most || u[k] > self.dom.hi[k] + most) {
                return None;
            }
        }
        (best <= 1e-10 * self.to).then_some(u)
    }

    /// 折れ線の線分の途中の点を、元の縁のちょうど上へ寄せる（円の縁の弦は、円の少し内側を通る。z² のように同じ点へ写る点がほかにもあると、
    /// そちらも縁の少し内側になり、入らない縁を「入る」と読んでしまう）。`reach` より動くなら寄せない
    fn onto(&self, u: P2, reach: f64) -> P2 {
        let h = 1e-6 * self.from;
        let values = |p: P2| (0..self.scene.atoms.len()).map(|k| boundary::atom_values_at(&self.scene, k, &[[p[0], p[1], 0.0]])[0]).collect::<Vec<_>>();
        let slope = |p: P2| {
            let (l, r, d, t) = (values([p[0] - h, p[1]]), values([p[0] + h, p[1]]), values([p[0], p[1] - h]), values([p[0], p[1] + h]));
            (0..l.len()).map(|k| [(r[k] - l[k]) / (2.0 * h), (t[k] - d[k]) / (2.0 * h)]).collect::<Vec<_>>()
        };
        let away = |v: f64, g: P2| v.abs() / length(g);
        let (v, g) = (values(u), slope(u));
        let Some(k) = (0..v.len()).filter(|&k| away(v[k], g[k]) <= reach).min_by(|&a, &b| away(v[a], g[a]).total_cmp(&away(v[b], g[b]))) else { return u };
        let mut p = u;
        for _ in 0..4 {
            let (v, g) = (values(p)[k], slope(p)[k]);
            let n = g[0] * g[0] + g[1] * g[1];
            let q = [p[0] - v * g[0] / n, p[1] - v * g[1] / n];
            if !(length(sub(q, u)) <= reach) {
                return u;
            }
            p = q;
        }
        p
    }

    /// 像の点 `q` が像に入るか。`on` なら、解が $D$ の縁の上にあるときも、縁の開閉で決める
    fn has(&self, q: P2, on: bool) -> bool {
        let mut seen: Vec<P2> = Vec::new();
        for start in self.seeds.near(q) {
            let Some(u) = self.solve(q, start) else { continue };
            if seen.iter().any(|v| length(sub(*v, u)) <= 1e-7 * self.from) {
                continue;
            }
            seen.push(u);
            let p = [u[0], u[1], 0.0];
            let inside = if on { self.scene.center_at(p, &self.scene.atoms_zero_at(p), &[], 1e-4 * self.from) } else { self.scene.member(&[p])[0] };
            if inside {
                return true;
            }
        }
        false
    }

    /// 元の線の点 `u`（向き `along`）の型。`own` は、線の点が $D$ に入るか。両側とも入らないなど、決められなければ None
    fn kind(&self, u: P2, along: P2, own: bool) -> Option<EdgeKind> {
        let q = self.image(u);
        let [a, b, c, d] = self.jacobian(u);
        let t = [a * along[0] + b * along[1], c * along[0] + d * along[1]];
        let len = length(t);
        if !(len > 0.0 && len.is_finite()) {
            return None;
        }
        let n = [-t[1] / len, t[0] / len];
        // 2 本の縁が接する尖った所では、すぐ両側とも外になるので、だんだん近くを見る
        for scale in [2e-4, 4e-5, 8e-6, 1.6e-6] {
            let h = scale * self.to;
            let [minus, plus] = [-h, h].map(|h| self.has([q[0] + h * n[0], q[1] + h * n[1]], false));
            if minus || plus {
                // 両側が入り、自分も入るなら、線の上は調べなくてよい
                let on = own || self.has(q, true);
                return Some(Triple::new(minus, on, plus).kind());
            }
        }
        None
    }
}

/// 種類の決まった、続いた線（像の座標）。`line` は元の線の番号
struct Run {
    points: Vec<P2>,
    solid: bool,
    line: usize,
}

/// NaN で区切った点の並び → 折れ線（元の座標）
fn polylines(raw: &[f32]) -> Vec<Vec<P2>> {
    let mut out = vec![Vec::new()];
    for c in raw.chunks_exact(3) {
        if c[0].is_finite() && c[1].is_finite() {
            out.last_mut().unwrap().push([c[0] as f64, c[1] as f64]);
        } else if !out.last().unwrap().is_empty() {
            out.push(Vec::new());
        }
    }
    out.retain(|l| l.len() > 1);
    out
}

/// 像の縁の線と印。`dom` は元の箱（縁より少し広い）、`view` は像の側の表示範囲。決められない所があれば None
pub(super) fn edges(b: &Bent, dom: Domain, view: [f64; 4], resolution: usize, fine: bool) -> Option<Edges> {
    let mut scene = b.scene.clone();
    scene.set_view(&dom);
    let from = length([dom.hi[0] - dom.lo[0], dom.hi[1] - dom.lo[1]]);
    let to = length([view[1] - view[0], view[3] - view[2]]);
    let wide = [view[0] - 0.05 * to, view[1] + 0.05 * to, view[2] - 0.05 * to, view[3] + 0.05 * to];
    let look = Look { b, seeds: Seeds::new(b, &dom, wide), scene, dom, from, to };
    let res = (resolution * 2).clamp(40, 400);
    let o = boundary::outline_2d(&look.scene, dom, res);
    // 縁の候補: (元の折れ線, 線の上が D に入るか)
    let mut lines: Vec<(Vec<P2>, bool)> = Vec::new();
    let edges = polylines(&o.solid).len() + polylines(&o.dashed).len();
    lines.extend(polylines(&o.solid).into_iter().map(|l| (l, true)));
    lines.extend(polylines(&o.dashed).into_iter().map(|l| (l, false)));
    // 折り目: D の中だけ。D の縁に重なる所（(u², v) の u = 0）は、縁のほうで調べる
    let (folds, _) = boundary::chain(&mesh::implicit_curve_2d(&b.fold, dom, res).positions, 1e-6 * from);
    let inside = |u: P2| {
        let p = [u[0], u[1], 0.0];
        look.scene.member(&[p])[0] && look.scene.atoms_zero_at(p).is_empty()
    };
    for l in folds {
        let l: Vec<P2> = l.iter().map(|p| [p[0], p[1]]).collect();
        let on: Vec<bool> = l.iter().map(|u| inside(*u)).collect();
        // D の縁をまたぐ線分は、縁の所で切る
        let cut = |mut a: P2, mut b: P2| {
            for _ in 0..50 {
                let m = between(a, b, 0.5);
                if look.scene.member(&[[m[0], m[1], 0.0]])[0] { a = m } else { b = m }
            }
            between(a, b, 0.5)
        };
        let mut part: Vec<P2> = Vec::new();
        for k in 0..l.len() {
            if on[k] {
                if part.is_empty() && k > 0 {
                    part.push(cut(l[k], l[k - 1]));
                }
                part.push(l[k]);
            }
            if !part.is_empty() && (!on[k] || k + 1 == l.len()) {
                if !on[k] {
                    part.push(cut(l[k - 1], l[k]));
                }
                if part.len() > 1 {
                    lines.push((std::mem::take(&mut part), true));
                }
                part.clear();
            }
        }
    }
    let seen = |q: P2| q[0] >= wide[0] && q[0] <= wide[1] && q[1] >= wide[2] && q[1] <= wide[3];
    let mut runs: Vec<Run> = Vec::new();
    // 印を調べる点（像の座標）と、入ると分かっているか
    let mut spots: Vec<(P2, bool)> = Vec::new();
    for (id, (line, own)) in lines.iter().enumerate() {
        let image: Vec<P2> = line.iter().map(|u| look.image(*u)).collect();
        if image.iter().flatten().any(|v| !v.is_finite()) {
            return None;
        }
        let total: f64 = image.windows(2).map(|w| length(sub(w[1], w[0]))).sum();
        // 1 点につぶれる辺（極座標の r = 0）
        if total <= 1e-6 * to {
            spots.push((image[0], *own));
            continue;
        }
        // 線分の番号のうち、像が見えていて長さのあるもの
        let usable: Vec<usize> = (0..line.len() - 1).filter(|&k| length(sub(image[k + 1], image[k])) > 1e-9 * to && (seen(image[k]) || seen(image[k + 1]))).collect();
        if usable.is_empty() {
            continue;
        }
        let probes = if fine { PROBES.0 } else { PROBES.1 };
        let kind = |k: usize, t: f64| {
            let (u, d) = (between(line[k], line[k + 1], t), sub(line[k + 1], line[k]));
            look.kind(if id < edges { look.onto(u, length(d)) } else { u }, d, *own)
        };
        // 調べる所: 等間隔に選んだ線分の真ん中（短い線は全部の線分）
        let picks: Vec<usize> = (0..probes.min(usable.len())).map(|i| usable[(2 * i + 1) * usable.len() / (2 * probes.min(usable.len()))]).collect();
        // 尖った先のごく近くなど、決まらない所は少しだけなら飛ばす
        let found: Vec<(f64, EdgeKind)> = picks.iter().filter_map(|&k| Some((k as f64 + 0.5, kind(k, 0.5)?))).collect();
        if found.is_empty() || (picks.len() - found.len()) * 8 > picks.len() {
            return None;
        }
        // 位置（線分の番号 + 割合）→ 種類。変わり目を二分法で詰める
        let place = |s: f64| {
            let k = (s.floor() as usize).min(line.len() - 2);
            between(line[k], line[k + 1], s - k as f64)
        };
        let mut cuts: Vec<(f64, EdgeKind)> = vec![(0.0, found[0].1)];
        for w in found.windows(2) {
            if w[0].1 == w[1].1 {
                continue;
            }
            let (mut l, mut r) = (w[0].0, w[1].0);
            for _ in 0..46 {
                let m = 0.5 * (l + r);
                let k = (m.floor() as usize).min(line.len() - 2);
                // 変わり目のごく近くは、両側の点が別の縁をまたぐので、決まらなければ左と違うことにする
                if kind(k, m - k as f64) == Some(w[0].1) { l = m } else { r = m }
            }
            let c = 0.5 * (l + r);
            cuts.push((c, w[1].1));
            spots.push((look.image(place(c)), false));
        }
        let end = (line.len() - 1) as f64;
        let closed = length(sub(line[0], line[line.len() - 1])) <= 1e-6 * from;
        if !closed {
            spots.extend([(image[0], false), (image[image.len() - 1], false)]);
        }
        for (i, &(from_s, k)) in cuts.iter().enumerate() {
            let to_s = cuts.get(i + 1).map_or(end, |c| c.0);
            if k == EdgeKind::None {
                continue;
            }
            let mut points = vec![look.image(place(from_s))];
            points.extend((from_s.floor() as usize + 1..=to_s.ceil() as usize - 1).map(|k| image[k]));
            points.push(look.image(place(to_s)));
            runs.push(Run { points, solid: matches!(k, EdgeKind::Closed | EdgeKind::Thin), line: id });
        }
    }
    let mut out = Edges::default();
    for r in &runs {
        let to = if r.solid { &mut out.solid } else { &mut out.dashed };
        to.extend(r.points.iter().flatten());
        to.extend([f64::NAN; 2]);
    }
    spots.extend(o.holes.chunks_exact(3).chain(o.marks.chunks_exact(3)).map(|p| (look.image([p[0] as f64, p[1] as f64]), false)));
    // 同じ点が 2 度出たら、入ると分かっているほうを先に
    spots.sort_by_key(|s| !s.1);
    let mut done: Vec<P2> = Vec::new();
    for (q, known) in spots {
        if !seen(q) || done.iter().any(|d| length(sub(*d, q)) <= 1e-5 * to) {
            continue;
        }
        done.push(q);
        match mark(&look, &runs, q, known) {
            Some(true) => out.marks.extend(q),
            Some(false) => out.holes.extend(q),
            None => {}
        }
    }
    Some(out)
}

/// 点 `q` の印: 線と違う側の点だけ（文書 11 の D4）。● なら真、○ なら偽
fn mark(look: &Look, runs: &[Run], q: P2, known: bool) -> Option<bool> {
    let near = 2e-5 * look.to;
    // 来ている線の、向きと種類
    let mut arms: Vec<(P2, bool, usize)> = Vec::new();
    for r in runs {
        let last = r.points.len() - 1;
        for (end, next) in [(0, 1), (last, last - 1)] {
            if length(sub(r.points[end], q)) <= near {
                let d = sub(r.points[next], r.points[end]);
                let len = length(d).max(f64::MIN_POSITIVE);
                arms.push((d.map(|v| v / len), r.solid, r.line));
            }
        }
        // 途中を通る線
        let passes = r.points.windows(2).any(|w| {
            let (d, e) = (sub(w[1], w[0]), sub(q, w[0]));
            let n = d[0] * d[0] + d[1] * d[1];
            let t = if n > 0.0 { (d[0] * e[0] + d[1] * e[1]) / n } else { return false };
            (0.0..=1.0).contains(&t) && length([e[0] - t * d[0], e[1] - t * d[1]]) <= near
        });
        if passes && length(sub(r.points[0], q)) > near && length(sub(r.points[last], q)) > near {
            arms.push(([0.0; 2], r.solid, r.line));
        }
    }
    // 1 本の線の上で実線と破線が入れ替わる点には、印を付けない
    let turns = |i: usize| arms.iter().enumerate().any(|(j, b)| i != j && b.1 != arms[i].1 && b.0[0] * arms[i].0[0] + b.0[1] * arms[i].0[1] < -0.999);
    let inside = known || look.has(q, true);
    if arms.is_empty() {
        // 線の来ていない点: まわりが全部入るのに、その点だけ入らない
        let ring = (0..8).all(|k| {
            let (s, c) = (std::f64::consts::FRAC_PI_4 * k as f64 + 0.1).sin_cos();
            look.has([q[0] + 2e-4 * look.to * c, q[1] + 2e-4 * look.to * s], false)
        });
        return (ring && !inside).then_some(false);
    }
    (0..arms.len()).any(|i| arms[i].1 != inside && !turns(i)).then_some(inside)
}
