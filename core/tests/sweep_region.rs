//! 範囲で重ねる・∃a ∈ [lo, hi] の通過領域（等式 1 本・不等式 1 本）を、細かく刻んだ正解と比べる。
//!
//! 正解は a を 1000 等分した $\min_a F$・$\max_a F$。等式は $\min F \le 0 \le \max F$、∃ の不等式は $\min G \le 0$、∀ は $\max G \le 0$。
//! - 3D: x 方向の線の上で正解の内外が変わる点（正解の境界）から、いちばん近い頂点までの距離が表示範囲の幅の 2.5% を超えるものを「見落とし」、
//!   正解の境界から幅の 2% より遠い頂点（距離は値 ÷ 勾配で見積もる）を「余計な頂点」と数える（どちらも 0 が条件）
//! - 2D: 80 × 80 の格子の点で、塗った三角形の内外と正解の内外を比べる（境界から幅の 1% の所は数えない）

use graph_core::{plot, MeshResult};

/// 表示範囲（x・y・z とも −3〜3）の幅
const WIDTH: f64 = 6.0;

fn run(src: &str, flat: bool) -> MeshResult {
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 24, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

type F = fn(f64, f64, f64, f64) -> f64;

/// 正解の集合の種類
#[derive(Clone, Copy, PartialEq, Debug)]
enum K {
    /// 等式の通過領域 min F ≤ 0 ≤ max F
    Eq,
    /// ∃ の不等式 min G ≤ 0
    Exists,
    /// ∀ の不等式 max G ≤ 0
    Forall,
}

struct Truth {
    k: K,
    f: F,
    lo: f64,
    hi: f64,
}

impl Truth {
    fn minmax(&self, p: [f64; 3]) -> (f64, f64) {
        let n = 1000;
        (0..=n).map(|i| (self.f)(p[0], p[1], p[2], self.lo + (self.hi - self.lo) * i as f64 / n as f64)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
    }

    /// [`Self::minmax`] と同じ点を、答えが決まるまで調べる
    fn inside(&self, p: [f64; 3]) -> bool {
        let n = 1000;
        let mut values = (0..=n).map(|i| (self.f)(p[0], p[1], p[2], self.lo + (self.hi - self.lo) * i as f64 / n as f64));
        let (mut low, mut high) = (false, false);
        match self.k {
            K::Eq => values.any(|v| {
                low |= v <= 0.0;
                high |= v >= 0.0;
                low && high
            }),
            K::Exists => values.any(|v| v <= 0.0),
            K::Forall => values.all(|v| v <= 0.0),
        }
    }

    /// 正解の境界までの距離の見積もり（境界の式の値 ÷ 勾配の大きさ。等式の内側は min F = 0 と max F = 0 の近いほう）
    fn distance(&self, p: [f64; 3], dims: usize) -> f64 {
        let h = 1e-4;
        let est = |g: &dyn Fn([f64; 3]) -> f64| {
            let v = g(p);
            let grad = (0..dims)
                .map(|a| {
                    let (mut q, mut r) = (p, p);
                    q[a] += h;
                    r[a] -= h;
                    ((g(q) - g(r)) / (2.0 * h)).powi(2)
                })
                .sum::<f64>()
                .sqrt();
            v.abs() / grad.max(1e-9)
        };
        let low = |q: [f64; 3]| self.minmax(q).0;
        let high = |q: [f64; 3]| self.minmax(q).1;
        match self.k {
            // 外側: min F > 0 なら min F = 0 の面、max F < 0 なら max F = 0 の面が近い境界
            K::Eq if !self.inside(p) => {
                if self.minmax(p).0 > 0.0 {
                    est(&low)
                } else {
                    est(&high)
                }
            }
            K::Eq => est(&low).min(est(&high)),
            K::Exists => est(&low),
            K::Forall => est(&high),
        }
    }
}

/// 3D の (見落とし, 余計な頂点, 正解の境界の点の数)
fn check3(src: &str, t: &Truth) -> (usize, usize, usize) {
    let m = run(src, false);
    let pos: Vec<[f64; 3]> = m.positions().chunks(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).filter(|p| p.iter().all(|v| v.is_finite())).collect();
    let mut truth = Vec::new();
    let steps = 600;
    for j in 0..25 {
        for k in 0..25 {
            let (y, z) = (-2.9 + 5.8 * (j as f64 + 0.31) / 25.0, -2.9 + 5.8 * (k as f64 + 0.17) / 25.0);
            let mut prev = None;
            for i in 0..=steps {
                let x = -3.0 + WIDTH * i as f64 / steps as f64;
                let s = t.inside([x, y, z]);
                if prev.is_some_and(|ps| ps != s) {
                    truth.push([x - 0.5 * WIDTH / steps as f64, y, z]);
                }
                prev = Some(s);
            }
        }
    }
    let dist = |q: [f64; 3]| pos.iter().map(|p| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()).fold(f64::INFINITY, f64::min);
    let missed = truth.iter().filter(|&&q| dist(q) > 0.025 * WIDTH).count();
    // 不等式の領域の、表示範囲の端のふたの頂点は数えない
    let on_box = |p: &[f64; 3]| p.iter().any(|v| v.abs() > 2.95);
    let stray = pos
        .iter()
        .step_by((pos.len() / 2000).max(1))
        .filter(|p| !(t.k != K::Eq && on_box(p) && t.inside(**p)))
        .filter(|&&p| t.distance(p, 3) > 0.02 * WIDTH)
        .count();
    (missed, stray, truth.len())
}

/// 2D の (塗りすぎ, 塗り残し, 正解で内側の点の数)
fn check2(src: &str, t: &Truth) -> (usize, usize, usize) {
    let m = run(src, true);
    let pos = m.positions();
    let tri: Vec<[[f64; 2]; 3]> = m
        .indices()
        .chunks_exact(3)
        .map(|tr| [0, 1, 2].map(|i| [pos[tr[i] as usize * 3] as f64, pos[tr[i] as usize * 3 + 1] as f64]))
        .filter(|tr| tr.iter().all(|v| v[0].is_finite() && v[1].is_finite()))
        .collect();
    let covered = |q: [f64; 2]| {
        tri.iter().any(|t| {
            let d = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let (d1, d2, d3) = (d(t[0], t[1], q), d(t[1], t[2], q), d(t[2], t[0], q));
            let area = d(t[0], t[1], t[2]);
            area.abs() > 1e-12 && !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
        })
    };
    let (mut over, mut under, mut total) = (0, 0, 0);
    let n = 80;
    for i in 0..n {
        for j in 0..n {
            let q = [-3.0 + WIDTH * (i as f64 + 0.37) / n as f64, -3.0 + WIDTH * (j as f64 + 0.61) / n as f64];
            let p = [q[0], q[1], 0.0];
            let inside = t.inside(p);
            total += inside as usize;
            if t.distance(p, 2) < 0.01 * WIDTH {
                continue;
            }
            match (covered(q), inside) {
                (true, false) => over += 1,
                (false, true) => under += 1,
                _ => {}
            }
        }
    }
    (over, under, total)
}

fn sphere(x: f64, y: f64, z: f64, a: f64) -> f64 {
    x * x + y * y + (z - a).powi(2) - 1.0
}

fn disk(x: f64, y: f64, _z: f64, a: f64) -> f64 {
    x * x + (y - a).powi(2) - 1.0
}

/// 空の範囲（lo > hi）の ∃ は空集合: 何も描かず、注記「空集合」
#[test]
fn empty_exists_draws_nothing() {
    for src in [
        "@exists(a,0,-1) x^2+y^2+(z-a)^2=1",
        "@exists(a,1,0.9) x^2+y^2+z^2=a",
        "@exists(a,0,-1) x^2+y^2+(z-a)^2<=1",
        "@exists(a,0,-1) x^2+(y-a)^2=1 ∨ y=a",
    ] {
        for flat in [false, true] {
            let m = run(src, flat);
            assert!(m.positions().is_empty() && m.indices().is_empty(), "{src} {flat}: 頂点 {}", m.positions().len() / 3);
            assert!(m.kind().contains("空集合"), "{src} {flat}: {}", m.kind());
        }
    }
}

/// 空の範囲の ∀ はどこでも成り立つ: 2D は表示範囲の全体を塗り、3D は表示範囲の端のふた（6 面）
#[test]
fn empty_forall_is_everything() {
    let src = "@forall(a,0,-1) x^2+(y-a)^2<=1";
    let m = run(src, true);
    let pos = m.positions();
    let area: f64 = m
        .indices()
        .chunks_exact(3)
        .map(|t| {
            let q = |k: usize| [pos[t[k] as usize * 3] as f64, pos[t[k] as usize * 3 + 1] as f64];
            let (a, b, c) = (q(0), q(1), q(2));
            ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0
        })
        .sum();
    assert!((area - WIDTH * WIDTH).abs() < 0.05, "{src}: 面積 {area}");
    assert!(m.kind().contains("全体"), "{}", m.kind());
    let mut m = run("@forall(a,0,-1) x^2+y^2+(z-a)^2<=1", false);
    assert!(m.indices().is_empty(), "全体の境界面は無い");
    let caps = m.take_field().expect("ふたの元").caps(-1, 0.0, false, 0, 16).unwrap();
    let p = caps.positions();
    let area: f64 = caps
        .indices()
        .chunks_exact(3)
        .map(|t| {
            let v = |k: usize| [0, 1, 2].map(|a| p[t[k] as usize * 3 + a] as f64);
            let (a, b, c) = (v(0), v(1), v(2));
            let (u, w) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
            (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() / 2.0
        })
        .sum();
    assert!((area - 6.0 * WIDTH * WIDTH).abs() < 1.0, "3D のふたの面積 {area}");
}

/// 範囲が 1 点 [c, c] なら、a = c の断面（陰関数）と同じ
#[test]
fn single_point_range_is_the_slice() {
    let m = run("@exists(a,0.5,0.5) x^2+y^2+(z-a)^2=1", false);
    assert!(!m.kind().contains("範囲で重ねた"), "{}", m.kind());
    let pos = m.positions();
    assert!(pos.len() > 300);
    for p in pos.chunks(3) {
        let r = ((p[0] * p[0] + p[1] * p[1]) as f64 + (p[2] as f64 - 0.5).powi(2)).sqrt();
        assert!((r - 1.0).abs() < 0.02, "{p:?}");
    }
    let m = run("@forall(a,1,1) x^2+(y-a)^2<=1", true);
    assert!(!m.kind().contains("∀"), "{}", m.kind());
    let (over, under, _) = check2("@forall(a,1,1) x^2+(y-a)^2<=1", &Truth { k: K::Forall, f: disk, lo: 1.0, hi: 1.0 });
    assert_eq!((over, under), (0, 0));
}

/// 等式の族の通過領域（3D）: 2 次以下で係数が座標による族・3 次・三角関数の族。見落とし 0・余計な頂点 0
#[test]
fn swept_families_3d() {
    let cases: [(&str, F, f64, f64, bool); 8] = [
        ("@exists(a,0,1) x^2+y^2+(z-a)^2=1", sphere, 0.0, 1.0, true),
        ("@exists(a,0,3) x^2+y^2+(z-a)^2=1", sphere, 0.0, 3.0, true),
        ("@exists(a,0,1) z=a*x", |x, _y, z, a| z - a * x, 0.0, 1.0, true),
        ("@exists(a,-1,1) z=a^2*x+a*y", |x, y, z, a| z - a * a * x - a * y, -1.0, 1.0, true),
        ("@exists(a,0,1.2) x^2+y^2+(z-a^3)^2=1", |x, y, z, a| x * x + y * y + (z - a.powi(3)).powi(2) - 1.0, 0.0, 1.2, false),
        ("@exists(a,0,1.5) (x-cos(a))^2+(y-sin(a))^2+z^2=0.5", |x, y, z, a| (x - a.cos()).powi(2) + (y - a.sin()).powi(2) + z * z - 0.5, 0.0, 1.5, false),
        ("@exists(a,0,3) x^2+y^2+(z-sin(a))^2=1", |x, y, z, a| x * x + y * y + (z - a.sin()).powi(2) - 1.0, 0.0, 3.0, false),
        ("@exists(a,0,2) z=x*cos(a)+y*sin(a)", |x, y, z, a| z - x * a.cos() - y * a.sin(), 0.0, 2.0, false),
    ];
    for (src, f, lo, hi, exact) in cases {
        let (missed, stray, total) = check3(src, &Truth { k: K::Eq, f, lo, hi });
        eprintln!("{src}: 正解の境界の点 {total} のうち見落とし {missed}・余計な頂点 {stray}");
        assert!(total > 50, "{src}");
        assert_eq!((missed, stray), (0, 0), "{src}");
        let kind = run(src, false).kind();
        assert_eq!(!kind.contains("近似"), exact, "{src}: {kind}");
    }
}

/// 等式の族の通過領域（2D）: 正確な判定の使えない族（三角関数）も、使える族も
#[test]
fn swept_families_2d() {
    let cases: [(&str, F, f64, f64); 4] = [
        ("@exists(a,0,1) x^2+(y-a)^2=1", disk, 0.0, 1.0),
        ("@exists(a,0,1) y=a*x", |x, y, _z, a| y - a * x, 0.0, 1.0),
        ("@exists(a,0,2) y=sin(x+a)", |x, y, _z, a| y - (x + a).sin(), 0.0, 2.0),
        ("@exists(a,0,2) (x-cos(a))^2+(y-sin(a))^2=0.25", |x, y, _z, a| (x - a.cos()).powi(2) + (y - a.sin()).powi(2) - 0.25, 0.0, 2.0),
    ];
    for (src, f, lo, hi) in cases {
        let (over, under, total) = check2(src, &Truth { k: K::Eq, f, lo, hi });
        eprintln!("{src}: 正解で内 {total}・塗りすぎ {over}・塗り残し {under}");
        assert!(total > 100, "{src}");
        assert_eq!((over, under), (0, 0), "{src}");
    }
}

/// ∃・∀ と不等式 1 本（中身の詰まった球・円板が通る領域）: 2 次なら正確（近似の注記なし）。2D・3D とも
#[test]
fn swept_inequalities() {
    for (src, k, lo, hi, exact) in [
        ("@exists(a,0,1) x^2+y^2+(z-a)^2<=1", K::Exists, 0.0, 1.0, true),
        ("@exists(a,0,3) x^2+y^2+(z-a)^2<=1", K::Exists, 0.0, 3.0, true),
        ("@forall(a,0,1) x^2+y^2+(z-a)^2<=1", K::Forall, 0.0, 1.0, true),
    ] {
        let (missed, stray, total) = check3(src, &Truth { k, f: sphere, lo, hi });
        eprintln!("{src}: 正解の境界の点 {total} のうち見落とし {missed}・余計な頂点 {stray}");
        assert!(total > 30, "{src}");
        assert_eq!((missed, stray), (0, 0), "{src}");
        assert_eq!(!run(src, false).kind().contains("近似"), exact, "{src}");
    }
    let wave = |x: f64, y: f64, _z: f64, a: f64| x * x + (y - a.sin()).powi(2) - 1.0;
    for (src, k, f, lo, hi, exact) in [
        ("@exists(a,0,1) x^2+(y-a)^2<=1", K::Exists, disk as F, 0.0, 1.0, true),
        ("@forall(a,0,1) x^2+(y-a)^2<=1", K::Forall, disk as F, 0.0, 1.0, true),
        ("@exists(a,0,3) x^2+(y-sin(a))^2<=1", K::Exists, wave as F, 0.0, 3.0, false),
        ("@forall(a,0,3) x^2+(y-sin(a))^2<=1", K::Forall, wave as F, 0.0, 3.0, false),
    ] {
        let (over, under, total) = check2(src, &Truth { k, f, lo, hi });
        eprintln!("{src}: 正解で内 {total}・塗りすぎ {over}・塗り残し {under}");
        assert!(total > 100, "{src}");
        assert_eq!((over, under), (0, 0), "{src}");
        assert_eq!(!run(src, true).kind().contains("近似"), exact, "{src}");
    }
}
