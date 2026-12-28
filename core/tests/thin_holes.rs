//! 不等式だけで決めた立体・領域の中の、格子の間に落ちる細い穴・薄いすき間・小さな島

use graph_core::{mesh, plot, system, MeshResult};
use std::f64::consts::PI;

type P = [f64; 3];

fn run(src: &str, r: f64, res: u32, ires: u32, flat: bool) -> MeshResult {
    mesh::set_fixed_timing(true);
    plot(
        src, &[-r, r, -r, r, -r, r], res, ires, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 面とふた（表示範囲の端）を合わせた (点, 三角形)
fn closed(src: &str, r: f64) -> (Vec<P>, Vec<[usize; 3]>, String) {
    let mut m = run(src, r, 100, 80, false);
    let mut faces = mesh::Mesh { positions: m.positions(), indices: m.indices(), ..Default::default() };
    // ふたは面から対角線の 1e-4 倍だけ内側に作るので、同じ所で切る
    let lim = r - 2.0 * r * 3f64.sqrt() * 1e-4;
    for a in 0..3 {
        for s in [-1.0, 1.0] {
            system::trim_mesh(&mut faces, &mut |pts: &[P]| pts.iter().map(|q| s * q[a] - lim).collect(), 30);
        }
    }
    let kind = m.kind();
    let caps = m.take_field().expect("ふたの元").caps(-1, 0.0, false, 0, 100).unwrap();
    let mut p = Vec::new();
    let mut t = Vec::new();
    for (pos, idx) in [(faces.positions, faces.indices), (caps.positions(), caps.indices())] {
        let base = p.len();
        p.extend(pos.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64]));
        t.extend(idx.chunks_exact(3).map(|k| [0, 1, 2].map(|i| base + k[i] as usize)));
    }
    (p, t, kind)
}

fn volume(p: &[P], t: &[[usize; 3]]) -> f64 {
    t.iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| p[i]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        })
        .sum()
}

fn area2(m: &MeshResult) -> f64 {
    let p = m.positions();
    let at = |k: u32| [p[3 * k as usize] as f64, p[3 * k as usize + 1] as f64];
    m.indices()
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()
        })
        .sum()
}

#[test]
#[ignore]
fn probe() {
    graph_core::thin::dbg::dbg();
    let ball = 32.0 * PI / 3.0;
    for (src, want) in [
        ("x^2+y^2+z^2<=4", 0.0),
        ("x^2+y^2+z^2<=4, (x-0.31)^2+(y-0.17)^2>=0.0004", PI * 0.0004 * 2.0 * (4f64 - 0.31f64.powi(2) - 0.17f64.powi(2)).sqrt()),
        ("x^2+y^2+z^2<=4, (x-0.31)^2+(y-0.17)^2>=0.01", PI * 0.01 * 2.0 * (4f64 - 0.31f64.powi(2) - 0.17f64.powi(2)).sqrt()),
        ("x^2+y^2+z^2<=4, x^2+y^2>=10^(-4)", PI * 1e-4 * 4.0),
        ("x^2+y^2+z^2<=4, abs(x-0.3)>=0.001", 0.002 * PI * (4.0 - 0.09)),
        ("x^2+y^2+z^2<=4, abs(x-0.3)>=0.05", 0.1 * PI * (4.0 - 0.09)),
        ("x^2+y^2+z^2<=4, (x-0.31)^2+(y-0.17)^2+(z-0.2)^2>=0.0004", 4.0 / 3.0 * PI * 0.02f64.powi(3)),
        ("(x-0.31)^2+(y-0.17)^2>=0.0004", 0.0024 * PI),
        ("abs(x-0.3)>=0.001", 0.072),
        ("x^2+y^2>=10^(-4)", 6e-4 * PI),
        ("x^2+y^2+z^2>=10^(-4)", 4e-6 / 3.0 * PI),
        ("(x^2+y^2+z^2-1)*((x-2.02)^2+(y-2.02)^2+z^2-0.0001)<=0", 0.0),
        ("x^2+y^2+z^2<=1 ∨ (x-2.02)^2+(y-2.02)^2+z^2<=0.0001", 0.0),
        ("abs(x)<=2, abs(y)<=2, abs(z)<=2, (x-0.31)^2+(y-0.17)^2>=0.0004", PI * 0.0004 * 4.0),
        ("abs(x)<=2, abs(y)<=2, abs(z)<=2, abs(x-0.3)>=0.001", 0.032),
        ("x^2+y^2+z^2<=4, (x-0.31)^2+(y-0.17)^2>=0.0004, z>=0", 0.0),
        ("x^2+y^2+z^2<=4, (x-0.31-0.3z)^2+(y-0.17)^2>=0.0004", 0.0),
        ("x^2+y^2+z^2<=4, (sqrt(x^2+y^2)-1)^2+z^2>=0.0004", 2.0 * PI * PI * 0.0004),
    ] {
        let st = std::time::Instant::now();
        let m = run(src, 3.0, 100, 80, false);
        let ms = st.elapsed().as_millis();
        println!("{src}  面だけの三角形 {}", m.indices().len() / 3);
        let (p, t, kind) = closed(src, 3.0);
        let v = volume(&p, &t);
        println!("    {kind}  三角形 {}  体積 {v:.6}  216-V {:.6} 球-V {:.6} 64-V {:.6} 除くべき {want:.6}  {ms} ms", t.len(), 216.0 - v, ball - v, 64.0 - v);
    }
    for (src, want) in [
        ("x^2+y^2<=4, (x-0.31)^2+(y-0.17)^2>=0.0004", 4.0 * PI - PI * 0.0004),
        ("x^2+y^2<=4, (x-0.31)^2+(y-0.17)^2>=0.00001", 4.0 * PI - PI * 0.00001),
        ("x^2+y^2<=4, abs(x-0.3)>=0.001", 4.0 * PI - 0.002 * 2.0 * 3.91f64.sqrt()),
        ("x^2+y^2>=10^(-4)", 36.0 - PI * 1e-4),
        ("(x-0.31)^2+(y-0.17)^2<=0.00001", PI * 1e-5),
        ("(x^2+y^2-1)*((x-2.02)^2+(y-2.02)^2-0.00001)<=0", PI + PI * 1e-5),
    ] {
        let mut m = run(src, 3.0, 100, 80, true);
        let o = m.take_outline();
        println!("2D {src}\n   {} 面積 {:.7} 正 {want:.7} 差 {:.7} 線の長さ {:.5}", m.kind(), area2(&m), area2(&m) - want, system::curve_length(&o));
    }
}
