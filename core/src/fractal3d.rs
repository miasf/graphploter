//! 3D のフラクタル（文書 3 `docs/plan-fractal-hyperbolic.md` の I3）: メンガーのスポンジ `@menger(n)` と
//! マンデルバルブ `@mandelbulb(p, N)`。
//!
//! どちらも式からは作らず、決まった「距離の見積もり」（点から図形までの距離か、それより小さい値）を持つ。描くのは GPU の光線
//! （`web/src/lib/deMaterial.ts`。距離の分だけ進む「球の追跡」）で、同じ式をここ（CPU の基準の実装）にも持つ。
//! CPU の実装は、テスト・押した点の光線 1 本（`lib.rs` の `de_ray`）・メンガーのメッシュ（GPU の光線が使えないときの面）に使う。
//!
//! - メンガーのスポンジ: 立方体 $[-1, 1]^3$ を 27 個に分け、真ん中と面の中心の 7 個を抜くのを $n$ 回くり返した立体。
//!   距離は、立方体の距離と、深さごとの「$3^m$ 倍して $[-1, 1]$ に折り返した十字の穴」の距離の最大（Quilez の式）
//! - マンデルバルブ: マンデルブロ集合の $z^2$ を、3 次元の極座標で「角度を $p$ 倍・長さを $p$ 乗」に替えたもの。
//!   $\mathbf z \leftarrow r^p(\sin p\theta\cos p\varphi, \sin p\theta\sin p\varphi, \cos p\theta) + \mathbf c$、
//!   $\mathrm dr \leftarrow p r^{p-1}\mathrm dr + 1$ を $N$ 回（$r > 2$ で止める）、距離 $\approx \frac12 \frac{r\ln r}{\mathrm dr}$

use crate::eval::{Params, Program};
use crate::parser::{parse_with, Expr};
use num_complex::Complex64 as C;

/// マンデルバルブの脱出半径（$r$ がこれを超えたら止める）
pub const BAILOUT: f64 = 2.0;
/// 光線の歩数の上限（止まっているとき。GPU の材質の RAY_DE_STILL と同じ）
pub const MAX_STEPS: u32 = 256;
/// 光線 1 本の、距離の見積もりの中のくり返しの合計の上限（GPU の材質の DE_STILL と同じ。1 回の見積もりは「回した数 + 1」と数える）。$n$・$N$ に上限を付けない代わりに、
/// 1 画素の計算の量をこれで抑えて、画面（GPU）が固まらないようにする
pub const MAX_WORK: u32 = 16384;
/// 当たりとみなす距離（1 画素の大きさの何倍か）
pub const HIT: f64 = 0.5;
/// メンガーのスポンジのメッシュ（GPU の光線が使えないときの面）の三角形の数の目安。超える深さでは作らない（深さ 4 で 672,768 個）
pub const MESH_TRIANGLES: u64 = 1_000_000;
/// 32 ビットの数（GPU）で見分けられるメンガーの深さの目安（$3^{14} \approx 4.8 \times 10^6$ 倍すると刻みが 0.5 になる）
pub const GPU_DEPTH: u32 = 13;

/// 3D のフラクタルの形
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape3 {
    /// メンガーのスポンジ（深さ $n$）
    Menger { depth: u32 },
    /// マンデルバルブ（べき $p$・回数 $N$）
    Mandelbulb { power: f64, iters: u32 },
}

/// 行 `@menger(n)`・`@mandelbulb(p, N)`（[`crate::equation::Plot::Distance`]）
#[derive(Debug, Clone)]
pub struct Distance {
    pub shape: Shape3,
    /// 引数が使うスライダーの名前
    pub uses: Vec<String>,
}

impl Shape3 {
    /// 点 p での距離の見積もり（図形の中なら 0 以下）
    pub fn distance(&self, p: [f64; 3]) -> f64 {
        self.distance_lod(p, 0.0)
    }

    /// 距離の見積もり。`lim` より細かい穴（メンガーの深さ）は見ない（GPU の材質と同じ。1 画素より小さい穴は画面に出ないため）
    pub fn distance_lod(&self, p: [f64; 3], lim: f64) -> f64 {
        self.distance_work(p, lim).0
    }

    /// 距離の見積もりと、実際に回したくり返しの数（光線の計算の量の数え方。GPU の材質と同じ）
    fn distance_work(&self, p: [f64; 3], lim: f64) -> (f64, u32) {
        match *self {
            Shape3::Menger { depth } => menger_distance_lod(p, depth, lim),
            Shape3::Mandelbulb { power, iters } => {
                let (d, n) = mandelbulb_distance(p, power, iters);
                (d, if n < iters { n + 1 } else { iters })
            }
        }
    }

    /// 図形が収まる箱 $[-h, h]^3$ の $h$（光線はこの箱と表示範囲の重なりの中だけを進む）
    pub fn half(&self) -> f64 {
        match *self {
            Shape3::Menger { .. } => 1.2,
            // $\lvert \mathbf c\rvert > 2^{1/(p-1)}$ なら大きくなり続けて脱出する（$p = 8$ で 1.104）。少し余裕を見て、1.2〜2（脱出半径）に収める
            Shape3::Mandelbulb { power, .. } => {
                let r = if power > 1.0 { 1.1 * 2f64.powf(1.0 / (power - 1.0)) } else { BAILOUT };
                r.clamp(1.2, BAILOUT)
            }
        }
    }

    /// 画面に渡す数 [種類（0: メンガー, 1: マンデルバルブ）, n か p, 0 か N, 箱の h]
    pub fn info(&self) -> Vec<f64> {
        match *self {
            Shape3::Menger { depth } => vec![0.0, f64::from(depth), 0.0, self.half()],
            Shape3::Mandelbulb { power, iters } => vec![1.0, power, f64::from(iters), self.half()],
        }
    }

    /// [`Shape3::info`] から戻す（押した点の光線。`lib.rs` の `de_ray`）
    pub fn from_info(info: &[f64]) -> Option<Shape3> {
        match info {
            [k, a, _, ..] if *k == 0.0 && *a >= 0.0 => Some(Shape3::Menger { depth: *a as u32 }),
            [k, p, n, ..] if *k == 1.0 && *n >= 1.0 => Some(Shape3::Mandelbulb { power: *p, iters: *n as u32 }),
            _ => None,
        }
    }

}

/// 箱 $[-1, 1]^3$ までの符号つきの距離
fn box_distance(p: [f64; 3]) -> f64 {
    let d = p.map(|v| v.abs() - 1.0);
    let outside = d.map(|v| v.max(0.0));
    d[0].max(d[1]).max(d[2]).min(0.0) + (outside[0] * outside[0] + outside[1] * outside[1] + outside[2] * outside[2]).sqrt()
}

/// メンガーのスポンジ（深さ `depth`）までの距離（中なら 0 以下）
pub fn menger_distance(p: [f64; 3], depth: u32) -> f64 {
    menger_distance_lod(p, depth, 0.0).0
}

/// メンガーのスポンジの距離と、実際に見た深さ。穴の大きさ $2/3^{m+1}$ が `lim` より小さくなる深さからは見ない
/// （GPU の材質と同じ。`lim` は当たった所の 1 画素の大きさの目安。0 なら全部の深さ）
pub fn menger_distance_lod(p: [f64; 3], depth: u32, lim: f64) -> (f64, u32) {
    let mut d = box_distance(p);
    let mut s = 1.0f64;
    let mut used = 0;
    for _ in 0..depth {
        if 2.0 / (3.0 * s) < lim || s > 1e300 {
            break;
        }
        // $3^m$ 倍して $[-1, 1]$ に折り返す（GLSL の mod と同じ、床の割り算の余り）
        let a = p.map(|v| (v * s).rem_euclid(2.0) - 1.0);
        s *= 3.0;
        let r = a.map(|v| (1.0 - 3.0 * v.abs()).abs());
        let da = r[0].max(r[1]);
        let db = r[1].max(r[2]);
        let dc = r[2].max(r[0]);
        let c = (da.min(db).min(dc) - 1.0) / s;
        d = d.max(c);
        used += 1;
    }
    (d, used)
}

/// 点 p がメンガーのスポンジ（深さ `depth`）の中か（距離の式を使わない数え方: 3 進の桁で、どこかの深さで 2 つ以上の座標の桁が 1 なら抜いた穴）。
/// テストで距離の式の符号と比べる
pub fn menger_inside(p: [f64; 3], depth: u32) -> bool {
    if p.iter().any(|v| v.abs() > 1.0) {
        return false;
    }
    let mut u = p.map(|v| (v + 1.0) / 2.0);
    for _ in 0..depth {
        let digits = u.map(|v| ((v * 3.0).floor() as i64).clamp(0, 2));
        if digits.iter().filter(|&&d| d == 1).count() >= 2 {
            return false;
        }
        u = [0, 1, 2].map(|k| u[k] * 3.0 - digits[k] as f64);
    }
    true
}

/// マンデルバルブの距離の見積もりと、脱出までの回数（脱出しなければ `iters`）。中（脱出しない）なら 0 以下になりうる。
///
/// 微分の大きさ $\mathrm dr$ には、写像 $\mathbf z \mapsto r^p(\ldots)$ のヤコビ行列の一番大きい伸び
/// $p r^{p-1} \max\left(1, \left\lvert \frac{\sin p\theta}{\sin\theta} \right\rvert\right)$ を掛ける（球座標の $r$・$\theta$ の向きは $p r^{p-1}$ 倍、
/// $\varphi$ の向きは $p r^{p-1} \frac{\sin p\theta}{\sin\theta}$ 倍に伸びる）。よく使われる $p r^{p-1}$ だけの式は極の近くの伸び（最大 $p$ 倍）を見落とし、
/// 表面の近くの 1,000 点のうち 5 点で見積もりが本当の距離の最大 3.9 倍になった（光線が細い所を飛び越える）。伸びを入れると最大 0.6 倍
pub fn mandelbulb_distance(c: [f64; 3], power: f64, iters: u32) -> (f64, u32) {
    let mut z = c;
    let mut dr = 1.0f64;
    let mut r = 0.0f64;
    let mut n = iters;
    for i in 0..iters {
        r = (z[0] * z[0] + z[1] * z[1] + z[2] * z[2]).sqrt();
        if r > BAILOUT {
            n = i;
            break;
        }
        if r < 1e-300 {
            // 原点: 角度が決まらない（写像の値は 0 なので、次は c。伸びも 0）
            dr = 1.0;
            z = c;
            continue;
        }
        let theta = (z[2] / r).clamp(-1.0, 1.0).acos() * power;
        let phi = z[1].atan2(z[0]) * power;
        // sin θ（θ は掛ける前）= √(x² + y²) / r。軸の上では sin pθ / sin θ → p
        let s0 = (z[0] * z[0] + z[1] * z[1]).sqrt() / r;
        let stretch = if s0 < 1e-12 { power } else { (theta.sin() / s0).abs().max(1.0) };
        dr = power * r.powf(power - 1.0) * stretch * dr + 1.0;
        let zr = r.powf(power);
        z = [zr * theta.sin() * phi.cos() + c[0], zr * theta.sin() * phi.sin() + c[1], zr * theta.cos() + c[2]];
    }
    if r < 1e-300 {
        return (0.0, n);
    }
    (0.5 * r.ln() * r / dr, n)
}

/// 点 c がマンデルバルブ（$N$ 回で脱出しない点の集まり）の中か。テストの「本当の表面」の二分法に使う
pub fn mandelbulb_inside(c: [f64; 3], power: f64, iters: u32) -> bool {
    mandelbulb_distance(c, power, iters).1 >= iters
}

/// 光線 o + t d（d は長さ 1）が箱 $[-h, h]^3$ を通る区間 [t₀, t₁]（通らなければ None）
pub fn box_range(o: [f64; 3], d: [f64; 3], lo: [f64; 3], hi: [f64; 3]) -> Option<(f64, f64)> {
    let mut t0 = f64::NEG_INFINITY;
    let mut t1 = f64::INFINITY;
    for k in 0..3 {
        if d[k] == 0.0 {
            if o[k] < lo[k] || o[k] > hi[k] {
                return None;
            }
            continue;
        }
        let a = (lo[k] - o[k]) / d[k];
        let b = (hi[k] - o[k]) / d[k];
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    let t0 = t0.max(0.0);
    (t0 < t1).then_some((t0, t1))
}

/// 光線が当たった所（[`march`]）
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub t: f64,
    /// 進んだ歩数（GPU はこれで暗くする）
    pub steps: u32,
    pub point: [f64; 3],
    /// 面の向き（距離の中心差分。長さ 1）
    pub normal: [f64; 3],
}

/// 光線 o + t d（d は長さ 1、t ∈ [t₀, t₁]）を、距離の分だけ進める（球の追跡）。距離が「1 画素の大きさ（`pixel` · t）× [`HIT`]」より
/// 小さくなったら当たり。歩数・計算の量の上限で止まったら、そのときの距離が 4 倍の幅に入っていれば当たり（輪郭をかすめる光線）。
/// GPU の材質（deMaterial.ts の deMarch）と同じ手順
pub fn march(shape: &Shape3, o: [f64; 3], d: [f64; 3], t0: f64, t1: f64, pixel: f64, max_steps: u32) -> Option<Hit> {
    let mut t = t0;
    let mut work = 0u32;
    let at = |t: f64| [o[0] + t * d[0], o[1] + t * d[1], o[2] + t * d[2]];
    let mut last = f64::INFINITY;
    let mut steps = 0;
    while steps < max_steps && work < MAX_WORK {
        let eps = HIT * pixel * t;
        let (dist, used) = shape.distance_work(at(t), 0.5 * eps);
        last = dist;
        work = work.saturating_add(used + 1);
        if dist < eps {
            return Some(hit(shape, at(t), t, steps, eps));
        }
        t += dist;
        steps += 1;
        if t > t1 {
            return None;
        }
    }
    let eps = HIT * pixel * t;
    (last < 4.0 * eps).then(|| hit(shape, at(t), t, steps, eps))
}

fn hit(shape: &Shape3, p: [f64; 3], t: f64, steps: u32, eps: f64) -> Hit {
    let e = eps.max(1e-9);
    let lim = 0.5 * eps;
    let g = [0, 1, 2].map(|k| {
        let mut a = p;
        let mut b = p;
        a[k] += e;
        b[k] -= e;
        shape.distance_lod(a, lim) - shape.distance_lod(b, lim)
    });
    let len = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    let normal = if len > 0.0 && len.is_finite() { g.map(|v| v / len) } else { [0.0, 0.0, 0.0] };
    Hit { t, steps, point: p, normal }
}

/// メンガーのスポンジ（深さ n）のメッシュの三角形の数 $4 \cdot 20^n + 8 \cdot 8^n$（外に見える面の数は
/// $2 \cdot 20^n + 4 \cdot 8^n$。テストで、作ったメッシュと比べる）
/// 大きな数を万・億・兆・京の単位で（1,280 万・2.6 億）。1 万より小さければそのまま
fn large_count(v: u64) -> String {
    for (unit, name) in [(1e16, "京"), (1e12, "兆"), (1e8, "億"), (1e4, "万")] {
        let x = v as f64 / unit;
        if x >= 1.0 {
            return if x >= 100.0 { format!("{} {name}", group_digits(x.round())) } else { format!("{} {name}", (x * 10.0).round() / 10.0) };
        }
    }
    v.to_string()
}

pub fn menger_triangles(depth: u32) -> u64 {
    let d = depth.min(40);
    4u64.saturating_mul(20u64.saturating_pow(d)).saturating_add(8u64.saturating_mul(8u64.saturating_pow(d)))
}

/// メンガーのスポンジ（深さ n）のメッシュ: 残った小さな立方体 $20^n$ 個の面のうち、隣の立方体と接していない面だけ
/// （1 面 = 頂点 4 つ・三角形 2 つ。法線は面ごと）。GPU の光線が使えないときの面（と、形の確かめ）に使う
pub fn menger_mesh(depth: u32) -> crate::mesh::Mesh {
    let m = 3usize.pow(depth);
    let h = 2.0 / m as f64;
    // 残った立方体の表（3 進の桁で、どこかの深さで 2 つ以上の座標の桁が 1 なら抜いた穴）
    let kept_at = |i: usize, j: usize, k: usize| -> bool {
        let (mut a, mut b, mut c) = (i, j, k);
        for _ in 0..depth {
            if u8::from(a % 3 == 1) + u8::from(b % 3 == 1) + u8::from(c % 3 == 1) >= 2 {
                return false;
            }
            a /= 3;
            b /= 3;
            c /= 3;
        }
        true
    };
    let mut kept = vec![false; m * m * m];
    for i in 0..m {
        for j in 0..m {
            for k in 0..m {
                kept[(i * m + j) * m + k] = kept_at(i, j, k);
            }
        }
    }
    let is_kept = |i: isize, j: isize, k: isize| -> bool {
        let n = m as isize;
        (0..n).contains(&i) && (0..n).contains(&j) && (0..n).contains(&k) && kept[((i * n + j) * n + k) as usize]
    };
    let mut mesh = crate::mesh::Mesh::default();
    let tris = menger_triangles(depth) as usize;
    mesh.positions.reserve(tris * 6);
    mesh.normals.reserve(tris * 6);
    mesh.indices.reserve(tris * 3);
    // 6 つの向き: 軸 a の ± 側。面の 4 隅は、残りの 2 軸 (b, c) の右手系の順（外から見て反時計回り）
    for i in 0..m {
        for j in 0..m {
            for k in 0..m {
                if !kept[(i * m + j) * m + k] {
                    continue;
                }
                let cell = [i as isize, j as isize, k as isize];
                for axis in 0..3 {
                    for sign in [-1isize, 1] {
                        let mut nb = cell;
                        nb[axis] += sign;
                        if is_kept(nb[0], nb[1], nb[2]) {
                            continue;
                        }
                        let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
                        let lo = cell.map(|v| -1.0 + v as f64 * h);
                        let base = (mesh.positions.len() / 3) as u32;
                        let order: [(f64, f64); 4] = if sign > 0 { [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] } else { [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)] };
                        let mut nrm = [0.0f32; 3];
                        nrm[axis] = sign as f32;
                        for (u, v) in order {
                            let mut q = lo;
                            q[axis] += if sign > 0 { h } else { 0.0 };
                            q[b] += u * h;
                            q[c] += v * h;
                            mesh.positions.extend(q.map(|x| x as f32));
                            mesh.normals.extend(nrm);
                        }
                        mesh.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                    }
                }
            }
        }
    }
    // 頂点をまとめる粗い版は作らない（立方体の角がつぶれる）
    mesh.keep_full = true;
    mesh
}

/// 行 `@menger(n)`・`@mandelbulb(p, N)`（文書 3 の I3）。2D 表示では描かずに説明だけ
pub(crate) fn distance_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(USAGE.into()) };
    let mut uses = Vec::new();
    let mut value = |e: &Expr, what: &str| -> Result<f64, String> {
        // 決まっていない名前は「変数 'n' はここでは使えません」のまま返す（画面がスライダーを足すボタンを出す）
        let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params)
            .map_err(|err| if err.contains("はここでは使えません") { err } else { format!("{what}は、数とスライダーだけで書いてください") })?;
        crate::expand::note_params(p.used_params());
        for n in p.used_params() {
            if !uses.contains(n) {
                uses.push(n.clone());
            }
        }
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
            return Err(format!("{what}は実数にしてください"));
        }
        Ok(o[0].re)
    };
    let integer = |v: f64, what: &str, min: f64| -> Result<u32, String> {
        if (v - v.round()).abs() > 1e-9 {
            return Err(format!("{what}は整数にしてください（スライダーなら、刻みを 1 にしてください）"));
        }
        if v.round() < min {
            return Err(format!("{what}は {min} 以上にしてください"));
        }
        // 上限は付けない（利用者の決まり）。u32 に入らない大きさは u32 の最大で同じ（計算の量の上限 MAX_WORK で止まる）
        Ok(v.round().min(f64::from(u32::MAX)) as u32)
    };
    let shape = match (op.as_str(), args.as_slice()) {
        ("menger", [n]) => {
            let depth = integer(value(n, "メンガーのスポンジの深さ n")?, "メンガーのスポンジの深さ n", 0.0)?;
            Shape3::Menger { depth }
        }
        ("mandelbulb", [p, n]) => {
            let power = value(p, "マンデルバルブのべき p")?;
            if power <= 1.0 {
                return Err("マンデルバルブのべき p は 1 より大きくしてください".into());
            }
            let iters = integer(value(n, "マンデルバルブの回数 N")?, "マンデルバルブの回数 N", 1.0)?;
            Shape3::Mandelbulb { power, iters }
        }
        ("mandelbulb", [p]) => {
            let power = value(p, "マンデルバルブのべき p")?;
            if power <= 1.0 {
                return Err("マンデルバルブのべき p は 1 より大きくしてください".into());
            }
            Shape3::Mandelbulb { power, iters: DEFAULT_ITERS }
        }
        _ => return Err(USAGE.into()),
    };
    crate::expand::set_kind(label(&shape));
    if crate::equation::flat_view() {
        crate::expand::add_note("3D のフラクタルは 3D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    match shape {
        Shape3::Menger { depth } if depth > GPU_DEPTH => {
            crate::expand::add_note(&format!("深さ {} からは、穴が GPU の 32 ビットの数の刻みより小さくなり、絵は深さ {GPU_DEPTH} とほぼ同じです", GPU_DEPTH + 1));
        }
        Shape3::Menger { depth } if menger_triangles(depth) > MESH_TRIANGLES => {
            crate::expand::add_note(&format!(
                "深さ {depth} の面のメッシュは三角形が約 {}個になるので作らず、GPU の光線だけで描きます",
                large_count(menger_triangles(depth))
            ));
        }
        Shape3::Mandelbulb { .. } => crate::expand::add_note("マンデルバルブは面のメッシュを作らず、GPU の光線だけで描きます"),
        _ => {}
    }
    if let Shape3::Mandelbulb { iters, .. } = shape {
        if iters > HEAVY_ITERS {
            crate::expand::add_note("回数 N が大きいほど光線が重くなります（1 画素の計算の量に上限を付けて、画面が固まらないようにしています）");
        }
    }
    Ok(crate::equation::Plot::Distance(Box::new(Distance { shape, uses })))
}

/// `@mandelbulb(p)` の回数 $N$ の既定
pub const DEFAULT_ITERS: u32 = 10;
/// これより多い回数 $N$ では、重さの知らせを出す
const HEAVY_ITERS: u32 = 100;
const USAGE: &str = "3D のフラクタルは menger(n)（メンガーのスポンジ、深さ n）か mandelbulb(p, N)（マンデルバルブ、べき p・回数 N）の形で書いてください";

/// 説明（画面の行の種類）
pub fn label(shape: &Shape3) -> String {
    match *shape {
        Shape3::Menger { depth } => format!("メンガーのスポンジ（深さ {depth}・立方体 {} 個）", group_digits(20f64.powi(depth.min(300) as i32))),
        Shape3::Mandelbulb { power, iters } => format!("マンデルバルブ（p = {}・{iters} 回）", crate::critical::num_text(power)),
    }
}

/// 大きな数を 3 桁ごとに区切る（$20^n$ が u64 を超えたら指数の形）
fn group_digits(v: f64) -> String {
    if v >= 1e15 {
        return format!("{v:.2e}");
    }
    let s = format!("{}", v as u64);
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
