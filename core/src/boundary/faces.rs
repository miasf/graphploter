//! BD4: 3D の境目の面を型で残す・捨てる（文書 11 `docs/plan-set-boundary.md` の BD4）。
//!
//! 不等式の領域の面（[`crate::system::region_faces_typed`]）の三角形を、重心 ± δ·法線の 3 つ組（BD1 の [`Triple`]）で分け、
//! 「境界でない」三角形（(1,1,1)・(0,0,0)。$z^2 \ge 0$ の $z = 0$、和集合の継ぎ目）を捨てる。δ は 1 マスの $10^{-3}$ 倍。
//! 面の式 $G_i$ の中と外が三角形を挟んで入れ替わる三角形は、今の切り取りで境目と分かっているので調べない
//! （今の正しい絵をそのまま残し、時間も増やさない）。調べるのは、$G_i$ が 0 に接するだけの面などの、両側が同じ側の三角形だけ。
//!
//! 位相の演算のある木（$\partial V$ など）は、塗りの領域の面には入らない面（薄い部分・切れ目）を、原子ごとの候補の面
//! （零点の面・飛ぶ面・定義域の縁の面）から型で切り出す（[`FaceTyping::thin_faces`]）。

use super::{Cand, EdgeKind, Node, SetScene, Triple};
use crate::eval::Program;
use crate::mesh::{self, Domain, Mesh, Refine};
use crate::system::{cell, cols_of, drop_on_surface, gradients, onto_surface, trim_mesh_by, values_at};
use std::cell::Cell;

type P = [f64; 3];

thread_local! {
    static ON: Cell<bool> = const { Cell::new(true) };
}

/// テスト用: 3D の面の型（BD4）を使うか（このスレッドだけ。既定は使う）。切ると、変更の前と同じメッシュ
/// （型で三角形を捨てない・定義域の縁の面を作らない）。型と関係の無い式のメッシュが前後で同じかを比べるため
#[doc(hidden)]
pub fn set_face_types(on: bool) {
    ON.with(|c| c.set(on));
}

/// 3D の面の型を使うか（[`set_face_types`]）
pub fn face_types_on() -> bool {
    ON.with(|c| c.get())
}

/// 塗りの領域の面に入らない面（[`FaceTyping::thin_faces`]）を作る集合か: 根が ∂ のときと、位相の演算が入れ子・集合の演算の中にあるとき
/// （閉包・内部・外部が根で、その下が選言標準形だけなら、面は塗りの領域の面と同じ）
pub fn has_thin_faces(scene: &SetScene) -> bool {
    match &scene.root {
        Node::Closure(n) | Node::Interior(n) | Node::Exterior(n) => !matches!(**n, Node::Dnf(_)),
        _ => scene.topology_label().is_some(),
    }
}

/// 見た種類のビット（[`FaceTyping::seen`]）
pub const SEEN_CLOSED: u8 = 1;
pub const SEEN_OPEN: u8 = 2;
pub const SEEN_CRACK: u8 = 4;
pub const SEEN_THIN: u8 = 8;

/// 3D の面の型を決める所属の式（3 次元にして、表示範囲で許しを決めたもの）と、見た種類
pub struct FaceTyping {
    pub scene: SetScene,
    /// 薄い部分・切れ目を候補の面から作る（[`has_thin_faces`]）。塗りの領域の面の、その種類の三角形は捨てる（二重に描かない）
    thin: bool,
    seen: Cell<u8>,
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn along(p: P, s: f64, n: P) -> P {
    [p[0] + s * n[0], p[1] + s * n[1], p[2] + s * n[2]]
}

fn norm(v: P) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn unit(n: P) -> Option<P> {
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len > 0.0 && len.is_finite()).then(|| n.map(|v| v / len))
}

/// 三角形ごとの重心と単位法線（面積の無い三角形は 0 の法線）
fn triangle_frames(m: &Mesh) -> (Vec<P>, Vec<P>) {
    let p = &m.positions;
    let at = |k: u32| [0, 1, 2].map(|c| crate::origin::abs64(p[k as usize * 3 + c], c));
    m.indices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let (u, v) = (sub(b, a), sub(c, a));
            let nrm = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            ([0, 1, 2].map(|x| (a[x] + b[x] + c[x]) / 3.0), unit(nrm).unwrap_or([0.0; 3]))
        })
        .unzip()
}

/// 値の種類（定義されない・負・0・正）
fn class(v: f64) -> u8 {
    if !v.is_finite() {
        0
    } else if v < 0.0 {
        1
    } else if v == 0.0 {
        2
    } else {
        3
    }
}

impl FaceTyping {
    /// 所属の式を 3 次元にし、表示範囲 `dom` で許し ε を決める
    pub fn new(mut scene: SetScene, dom: &Domain) -> FaceTyping {
        scene.dims = 3;
        scene.set_view(dom);
        let thin = has_thin_faces(&scene);
        FaceTyping { scene, thin, seen: Cell::new(0) }
    }

    /// 型を調べた三角形・頂点に現れた種類（`SEEN_*` のビット）
    pub fn seen(&self) -> u8 {
        self.seen.get()
    }

    /// 三角形を調べずに分かった種類を足す（平らな面だけの多面体。[`crate::polytope`]）
    pub fn see(&self, bits: u8) {
        self.seen.set(self.seen.get() | bits);
    }

    fn record(&self, ts: &[Triple]) {
        let mut s = self.seen.get();
        for t in ts {
            s |= match t.kind() {
                EdgeKind::Closed => SEEN_CLOSED,
                EdgeKind::Open => SEEN_OPEN,
                EdgeKind::Crack => SEEN_CRACK,
                EdgeKind::Thin => SEEN_THIN,
                EdgeKind::None => 0,
            };
        }
        self.seen.set(s);
    }

    /// 式の下の分類の文に足す説明（D5: 3D では開いた面も同じ絵なので、文で示す）。閉包は「境界を全部含みます」、内部・外部は
    /// 「境界を含みません」。ほかは、含む面（含む縁・薄い部分）と含まない面（含まない縁・切れ目）が両方あれば「境界の一部を含みません」
    pub fn note(&self) -> Option<&'static str> {
        match &self.scene.root {
            Node::Closure(_) => Some("境界を全部含みます"),
            Node::Interior(_) | Node::Exterior(_) => Some("境界を含みません"),
            Node::Boundary(_) => None,
            _ => {
                let s = self.seen.get();
                (s & (SEEN_CLOSED | SEEN_THIN) != 0 && s & (SEEN_OPEN | SEEN_CRACK) != 0).then_some("境界の一部を含みません")
            }
        }
    }

    /// 面 G = 0（`g`）の三角形・頂点の 3 つ組。点を G = 0 の上へ寄せ（ニュートン法 2 回）、そこで 0 にいちばん近い原子
    /// （|g_j| / ε_j が最小）を「ちょうど 0」、ほかの原子は許しの中なら 0 とする。G が原子の min・max（まとめた和集合）でも、
    /// 0 になっている原子を選べる。
    /// ほかの原子の許しは、稜線の幅だけ広げる（ε_j + (10⁻²·h + 2·|寄せた距離|)·|∇g_j|。文書 22 の RC6）。
    /// 2 つ以上の面の交わる稜線・角の三角形の点は、ほかの原子の値が ε_j より大きく外に出ることがあり、そのままでは
    /// 「含まない縁」(1,0,0) になって、閉集合に「境界の一部を含みません」が付いていた。外に出る分は 2 つ:
    /// (1) 切り取りの誤差。面のメッシュは、重心がほかの面の外 10⁻²·h·|∇g_j| までの三角形を稜線の上として残す
    /// （`system::drop_outside`）。球 4 つの共通部分（872）の 3 つの球の交わる角 (1, 0, 0) で、重心が g_j = 3.2·10⁻⁵ 外（ε_j = 1.1·10⁻⁵）。
    /// (2) 寄せた分。G の勾配の向きに寄せると、勾配が斜めに交わるもう片方の原子の値も |寄せた距離|·|∇g_j| まで動く
    /// （円柱 2 本の共通部分（816）の稜線 y = ±z で、g_j = −3.2·10⁻⁴ → +3.0·10⁻⁵、ε_j = 7·10⁻⁶）。
    /// 広げるのは ≤ の原子を「成り立つ」、< の原子を「成り立たない」に寄せる向きなので、本当に縁を含まない面（< の面の上では、
    /// その原子が「ちょうど 0」）の文は消えない
    fn zero_triples(&self, g: &Program, pts: &[P], normals: &[P], h: f64) -> Vec<Triple> {
        if pts.is_empty() {
            return Vec::new();
        }
        // 調べるのは G が 0 に接するだけの所なので、両側は寄せ方によらず同じ側（寄せるのは、0 になる原子を選ぶため）
        let on_pts = onto_surface(g, pts, h);
        let moved: Vec<f64> = pts.iter().zip(&on_pts).map(|(p, q)| norm(sub(*q, *p))).collect();
        let s = &self.scene;
        let mut on = s.values(&on_pts);
        // 稜線の幅（原子ごと・点ごと）。許しの外の点だけ勾配を測る
        let slack: Vec<Vec<f64>> = on
            .iter()
            .enumerate()
            .map(|(j, vs)| {
                let mut out = vec![0.0; on_pts.len()];
                if s.relative.contains(&j) {
                    return out;
                }
                let idx: Vec<usize> = (0..on_pts.len()).filter(|&i| vs[i].is_finite() && vs[i].abs() > s.eps[j]).collect();
                if idx.is_empty() {
                    return out;
                }
                let at: Vec<P> = idx.iter().map(|&i| on_pts[i]).collect();
                for (d, &i) in gradients(&s.atoms[j].g, &at, 1e-6 * h).iter().zip(&idx) {
                    let w = (1e-2 * h + 2.0 * moved[i]) * norm(*d);
                    if w.is_finite() {
                        out[i] = w;
                    }
                }
                out
            })
            .collect();
        for i in 0..on_pts.len() {
            let mut best: Option<(usize, f64)> = None;
            for (j, vs) in on.iter().enumerate() {
                let r = vs[i].abs() / s.eps[j];
                if !s.relative.contains(&j) && r.is_finite() && best.map_or(true, |b| r < b.1) {
                    best = Some((j, r));
                }
            }
            for (j, vs) in on.iter_mut().enumerate() {
                if best.is_some_and(|b| b.0 == j) || s.relative.contains(&j) || vs[i].abs() <= s.eps[j] + slack[j][i] {
                    vs[i] = 0.0;
                }
            }
        }
        s.triples_on(&on, &on_pts, normals, 1e-3 * h)
    }

    /// 飛ぶ面・定義域の縁の面（`g` の値が 0 を通らずに種類の変わる所）の上の点の 3 つ組。法線の向きに ±h/2 の区間で `g` の種類
    /// （定義されない・負・0・正）が変わる所を二分法 64 回で詰め、座標ごとに簡単な数へ寄せる（BD2 の `snap_jumps` と同じ）。
    /// 詰めた区間の両端で種類が変わり、値がどちらも大きい（|g| が表示範囲の最大の 10³ 倍を超えるか、定義されない）原子は極として、
    /// 点の上では定義されない（[`Cand::Pole`]）。ほかの原子は、点の上の値をそのまま（許しの中なら 0）使う（[`Cand::Jump`]）。
    /// 区間の中で種類が変わらなければ、元の点の値をそのまま使う
    fn jump_triples(&self, g: &Program, pts: &[P], normals: &[P], h: f64) -> Vec<Triple> {
        if pts.is_empty() {
            return Vec::new();
        }
        let n = pts.len();
        let w = 0.5 * h;
        let mut a: Vec<P> = (0..n).map(|i| along(pts[i], -w, normals[i])).collect();
        let mut b: Vec<P> = (0..n).map(|i| along(pts[i], w, normals[i])).collect();
        let va = values_at(g, &cols_of(&a));
        let vb = values_at(g, &cols_of(&b));
        let active: Vec<usize> = (0..n).filter(|&i| class(va[i]) != class(vb[i])).collect();
        for _ in 0..64 {
            if active.is_empty() {
                break;
            }
            let mids: Vec<P> = active.iter().map(|&i| along(a[i], 0.5, sub(b[i], a[i]))).collect();
            let vm = values_at(g, &cols_of(&mids));
            for (s, &i) in active.iter().enumerate() {
                if class(vm[s]) == class(va[i]) {
                    a[i] = mids[s];
                } else {
                    b[i] = mids[s];
                }
            }
        }
        let s = &self.scene;
        let mut on_pts = pts.to_vec();
        for &i in &active {
            on_pts[i] = [0, 1, 2].map(|c| super::outline::snap_between(a[i][c], b[i][c], s.size));
        }
        let mut on = s.values(&on_pts);
        let (at_a, at_b) = (s.values(&a), s.values(&b));
        let big: Vec<f64> = s.eps.iter().map(|e| e / super::TOLERANCE * 1e3).collect();
        let large = |v: f64, j: usize| !v.is_finite() || v.abs() > big[j];
        let mut is_active = vec![false; n];
        for &i in &active {
            is_active[i] = true;
        }
        for (j, vs) in on.iter_mut().enumerate() {
            for i in 0..n {
                let (x, y) = (at_a[j][i], at_b[j][i]);
                if s.relative.contains(&j) {
                    vs[i] = 0.0;
                } else if is_active[i] && class(x) != class(y) && large(x, j) && large(y, j) {
                    vs[i] = f64::NAN;
                } else if vs[i].abs() <= s.eps[j] {
                    vs[i] = 0.0;
                }
            }
        }
        s.triples_on(&on, &on_pts, normals, 1e-3 * h)
    }

    /// 面 G_i（`g`。`strict` なら G_i < 0 が中）の三角形のうち、型が「境界でない」もの（薄い部分・切れ目を候補の面から作るときは、
    /// その種類も）を捨てる（`jump` は飛ぶ面・定義域の縁の面）。
    /// 重心 ± h/4·法線で G_i の中と外が入れ替わる三角形は、調べずに残す。説明の文（[`FaceTyping::note`]）のために、
    /// 入れ替わる三角形も 32 個ほど調べて、種類だけ覚える。粗い版（`lod_mesh`）も同じように捨てる
    pub(crate) fn drop_none(&self, m: &mut Mesh, g: &Program, strict: bool, jump: bool, h: f64) {
        if let Some(l) = m.lod_mesh.as_deref_mut() {
            self.drop_none(l, g, strict, jump, h);
        }
        let (centers, normals) = triangle_frames(m);
        let count = centers.len();
        if count == 0 {
            return;
        }
        let inside = |s: f64| -> Vec<bool> {
            let q: Vec<P> = centers.iter().zip(&normals).map(|(c, n)| along(*c, s, *n)).collect();
            values_at(g, &cols_of(&q)).iter().map(|v| if strict { *v < 0.0 } else { *v <= 0.0 }).collect()
        };
        let (minus, plus) = (inside(-0.25 * h), inside(0.25 * h));
        // 面積の無い三角形（法線が 0）は見えないので調べない（捨てると、型と関係の無い式でも三角形の数が変わる）
        let same = |t: usize| minus[t] == plus[t] && normals[t] != [0.0; 3];
        let mut todo: Vec<usize> = (0..count).filter(|&t| same(t)).collect();
        let crossing: Vec<usize> = (0..count).filter(|&t| !same(t) && normals[t] != [0.0; 3]).collect();
        let step = crossing.len().div_ceil(32).max(1);
        todo.extend(crossing.iter().step_by(step).copied());
        let pts: Vec<P> = todo.iter().map(|&t| centers[t]).collect();
        let ns: Vec<P> = todo.iter().map(|&t| normals[t]).collect();
        let ts = if jump { self.jump_triples(g, &pts, &ns, h) } else { self.zero_triples(g, &pts, &ns, h) };
        self.record(&ts);
        let mut drop = vec![false; count];
        for (s, &t) in todo.iter().enumerate() {
            let k = ts[s].kind();
            if same(t) && (k == EdgeKind::None || (self.thin && matches!(k, EdgeKind::Thin | EdgeKind::Crack))) {
                drop[t] = true;
            }
        }
        if !drop.iter().any(|&d| d) {
            return;
        }
        m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| !drop[*k]).flat_map(|(_, t)| t.iter().copied()).collect();
        m.lod.clear();
    }

    /// 原子 k の零点の面の頂点の 3 つ組（頂点を g_k = 0 の上へ寄せ、原子 k を「ちょうど 0」にする）。向きは頂点の法線
    /// （無ければ g_k の勾配）
    fn vertex_zero_triples(&self, k: usize, pts: &[P], normals: &[P], h: f64) -> Vec<Triple> {
        let g = &self.scene.atoms[k].g;
        let on = onto_surface(g, &onto_surface(g, pts, h), h);
        let grads = gradients(g, &on, 1e-6 * h);
        let ns: Vec<P> = normals.iter().zip(&grads).map(|(n, d)| unit(*n).or_else(|| unit(*d)).unwrap_or([0.0; 3])).collect();
        self.scene.triples(Cand::Zero(k), &on, &ns, 1e-3 * h)
    }

    /// 位相の演算のある木の、塗りの領域の面に入らない面: 薄い部分 (0,1,0)・切れ目 (1,0,1)（∂V はこれだけ）。
    /// 原子ごとに、零点の面（[`mesh::implicit_solid_opt`]）・飛ぶ面（[`mesh::implicit_jumps`]）・定義域の縁の面（[`mesh::domain_edge_3d`]）を作り、
    /// 頂点ごとの型で切る（[`trim_mesh_by`]。境目は辺の上の二分法 12 回）。先の原子の零点の面と重なる所は、そちらで描くので消す
    pub fn thin_faces(&self, dom: Domain, n: usize, refine: Refine) -> Mesh {
        let h = cell(dom, n);
        let keep = |ts: &[Triple]| -> Vec<bool> { ts.iter().map(|t| matches!(t.kind(), EdgeKind::Thin | EdgeKind::Crack)).collect() };
        let mut parts = Vec::new();
        for k in 0..self.scene.atoms.len() {
            if self.scene.relative.contains(&k) {
                continue;
            }
            let g = &self.scene.atoms[k].g;
            let mut z = mesh::implicit_solid_opt(g, dom, n, &[], 0, refine);
            crate::thin::complete(&mut z, g, dom, n);
            trim_mesh_by(
                &mut z,
                &mut |pts: &[P], ns: &[P]| {
                    let ts = self.vertex_zero_triples(k, pts, ns, h);
                    self.record(&ts);
                    keep(&ts)
                },
                12,
            );
            for j in 0..k {
                drop_on_surface(&mut z, g, &self.scene.atoms[j].g, h);
            }
            parts.push(z);
            for mut e in [mesh::implicit_jumps(g, dom, n), mesh::domain_edge_3d(g, dom, n)] {
                if e.indices.is_empty() {
                    continue;
                }
                trim_mesh_by(
                    &mut e,
                    &mut |pts: &[P], ns: &[P]| {
                        let ns: Vec<P> = ns.iter().map(|v| unit(*v).unwrap_or([0.0; 3])).collect();
                        let ts = self.jump_triples(g, pts, &ns, h);
                        self.record(&ts);
                        keep(&ts)
                    },
                    12,
                );
                parts.push(e);
            }
        }
        mesh::merge(parts, false)
    }
}

/// 定義域の縁の面の三角形のうち、ほかの面 G = 0 の上にあるもの（重心で |G| ≤ 10⁻⁶ マス × |∇G|）を消す
/// （`x ≥ 0, z ≤ √x` の x = 0 は、x ≥ 0 の面で描くので、縁の面を重ねない）
pub(crate) fn drop_on_zero(m: &mut Mesh, g: &Program, h: f64) {
    let (centers, _) = triangle_frames(m);
    if centers.is_empty() {
        return;
    }
    let vals = values_at(g, &cols_of(&centers));
    let grads = gradients(g, &centers, 1e-6 * h);
    let on: Vec<bool> = vals
        .iter()
        .zip(&grads)
        .map(|(v, d)| {
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            v.is_finite() && len.is_finite() && v.abs() <= 1e-6 * h * len
        })
        .collect();
    if !on.iter().any(|&b| b) {
        return;
    }
    m.indices = m.indices.chunks_exact(3).enumerate().filter(|(k, _)| !on[*k]).flat_map(|(_, t)| t.iter().copied()).collect();
    m.lod.clear();
    m.lod_mesh = None;
}
