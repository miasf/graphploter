use super::*;

fn curve(t: &[(f64, i32, i32)]) -> Curve {
    Curve::new(&t.iter().map(|(a, m, n)| Term { a: (*a, 0.0), m: *m, n: *n }).collect::<Vec<_>>())
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8 || a == b, "{a} と {b}");
}

/// $z+w=1$: 列は $[\ln|1-e^u|,\ln(1+e^u)]$
#[test]
fn line_columns_match_the_formula() {
    let c = curve(&[(1.0, 1, 0), (1.0, 0, 1), (-1.0, 0, 0)]);
    for u in [-3.0, -0.7, -1e-3, 0.0, 0.3, 2.0, 9.0f64] {
        let s = c.column(u);
        assert_eq!(s.len(), 1, "{u}");
        close(s[0][0], (1.0 - u.exp()).abs().ln());
        close(s[0][1], (1.0 + u.exp()).ln());
    }
}

/// $1+z+w+3zw=0$: $w=-(1+z)/(1+3z)$ の大きさは、$z=\pm r$ で最大・最小（実軸に中心のある円に写る）
#[test]
fn moebius_columns_match_the_formula() {
    let c = curve(&[(1.0, 0, 0), (1.0, 1, 0), (1.0, 0, 1), (3.0, 1, 1)]);
    for u in [-4.0, -1.5, -0.2, 0.4, 3.0f64] {
        let r = u.exp();
        let f = |z: f64| ((1.0 + z) / (1.0 + 3.0 * z)).abs().ln();
        let s = c.column(u);
        assert_eq!(s.len(), 1);
        close(s[0][0], f(r).min(f(-r)));
        close(s[0][1], f(r).max(f(-r)));
    }
}

/// 点の上の解: 内部は共役な 2 つ、縁は 1 つ、外は 0
#[test]
fn solutions_are_counted() {
    let c = curve(&[(1.0, 1, 0), (1.0, 0, 1), (-1.0, 0, 0)]);
    let n = |u: f64, v: f64| match c.over(u, v) {
        Over::Points(p) => {
            for s in &p {
                assert!(abs(sub(add(s.z, s.w), (1.0, 0.0))) < 1e-6, "{s:?}");
                close(abs(s.z).ln(), u);
            }
            (p.len(), p.iter().filter(|s| s.double).count())
        }
        Over::Endless => panic!(),
    };
    assert_eq!(n(0.0, 0.0), (2, 0));
    assert_eq!(n(0.3, 0.5), (2, 0));
    assert_eq!(n(-(2.0f64.ln()), -(2.0f64.ln())), (1, 1));
    assert_eq!(n(2.0f64.ln(), 0.0), (1, 1));
    assert_eq!(n(2.0, 0.0), (0, 0));
    assert_eq!(n(-3.0, -3.0), (0, 0));
}

#[test]
fn constant_and_monomial_curves() {
    // w = z²: 1 本の直線 v = 2u、解は円 1 つ分
    let c = curve(&[(1.0, 0, 1), (-1.0, 2, 0)]);
    let s = c.column(0.7);
    assert_eq!(s.len(), 1);
    close(s[0][0], 1.4);
    close(s[0][1], 1.4);
    assert_eq!(c.over(0.7, 1.4), Over::Endless);
    assert_eq!(c.over(0.7, 1.5), Over::Points(vec![]));
    // (z-2)(w-3): 縦の直線も
    let c = curve(&[(1.0, 1, 1), (-3.0, 1, 0), (-2.0, 0, 1), (6.0, 0, 0)]);
    let up = c.upright();
    assert_eq!(up.len(), 1);
    close(up[0].0, 2.0);
    let s = c.column(0.1);
    close(s[0][0], 3.0f64.ln());
    close(s[0][1], 3.0f64.ln());
    assert_eq!(c.over(2.0f64.ln(), 0.4), Over::Endless);
}

/// $1+z^3+w^3+azw$ の穴: 内側の整数の点は 1 つ。$|a|$ が大きければ穴 1 つ。$1+z^3+w^3-3zw$ は直線 3 本の積で穴が無い
#[test]
fn holes_open_and_close() {
    let c = |a: f64| curve(&[(1.0, 0, 0), (1.0, 3, 0), (1.0, 0, 3), (a, 1, 1)]);
    assert_eq!(c(5.0).inner_points(), 1);
    let h = c(5.0).holes(200);
    assert_eq!(h.len(), 1, "{h:?}");
    // 原点では |a| > 3 なら 1+z³+w³ が届かない
    assert!(h[0].across[0] < 0.0 && h[0].across[1] > 0.0);
    // 対角線の上 u = v = s: 1 + 2e^{3s} = 5e^{2s} の間
    assert_eq!(c(5.0).over(0.0, 0.0), Over::Points(vec![]));
    assert_eq!(c(-3.0).holes(200).len(), 0);
    assert_eq!(c(1.0).holes(200).len(), 0);
    // 2 次の三角形は、内側の整数の点が無い
    let q = curve(&[(1.0, 2, 0), (1.0, 0, 2), (4.0, 1, 1), (1.0, 0, 0)]);
    assert_eq!(q.inner_points(), 0);
    assert!(q.holes(100).is_empty());
}

/// 高い次数の根: $(w-1)(w-2)(w-3)(w-4e^{3i})$ と、大きさの離れた根
#[test]
fn roots_of_high_degree() {
    let want = [(1.0, 0.0), (2.0, 0.0), (3e5, 0.0), polar(4e-6, 3.0), (0.0, -2.0)];
    let mut c = vec![(1.0, 0.0)];
    for r in want {
        let mut n = vec![(0.0, 0.0); c.len() + 1];
        for (k, a) in c.iter().enumerate() {
            n[k + 1] = add(n[k + 1], *a);
            n[k] = sub(n[k], mul(*a, r));
        }
        c = n;
    }
    let mut out = Vec::new();
    solve(&c, &mut out);
    assert_eq!(out.len(), 5);
    for r in want {
        assert!(out.iter().any(|x| apart(*x, r) < 1e-9), "{r:?} {out:?}");
    }
}

/// $z+w=1$ の偏角の像: $0<\theta<\pi$ で $(\theta-\pi,0)$、$-\pi<\theta<0$ で $(0,\theta+\pi)$
#[test]
fn line_fans_match_the_formula() {
    let c = curve(&[(1.0, 1, 0), (1.0, 0, 1), (-1.0, 0, 0)]);
    for t in [0.2, 1.0, 2.5, 3.1] {
        let s = c.fan(t);
        assert_eq!(s.len(), 1, "{t} {s:?}");
        close(s[0][0], t - PI);
        close(s[0][1], 0.0);
        let s = c.fan(-t);
        assert_eq!(s.len(), 1);
        close(s[0][0], 0.0);
        close(s[0][1], PI - t);
    }
    let n = |t: f64, p: f64| if let Over::Points(v) = c.along(t, p) { v.len() } else { 99 };
    assert_eq!(n(1.0, -1.0), 1);
    assert_eq!(n(1.0, 1.0), 0);
    assert_eq!(n(1.0, -2.5), 0);
    // 実数の解だけの角は、限りなく多い
    assert_eq!(n(0.0, 0.0), 99);
    // w = z²: φ = 2θ
    let s = curve(&[(1.0, 0, 1), (-1.0, 2, 0)]).fan(1.0);
    close(s[0][0], 2.0);
    close(s[0][1], 2.0);
}

/// 台形をつないだ面積: $z+w=1$ の対数の像の面積は $\pi^2/2$、偏角の像は $\pi^2$（どちらも手計算の値）
#[test]
fn areas_agree() {
    let c = curve(&[(1.0, 1, 0), (1.0, 0, 1), (-1.0, 0, 0)]);
    let run = |xs: Vec<f64>, clip: Option<Span>, f: &dyn Fn(f64) -> Vec<Span>| {
        let mut s = Sweep::new(&xs, clip, 1e-4, 1e-4, f);
        while s.step(f) {}
        s.slabs().iter().map(|s| (s.x[1] - s.x[0]) * (s.left[1] - s.left[0] + s.right[1] - s.right[0]) / 2.0).sum::<f64>()
    };
    let log = run((0..=60).map(|k| -12.0 + 0.4 * k as f64).collect(), Some([-12.0, 12.5]), &|u| c.column(u));
    assert!((log - PI * PI / 2.0).abs() < 3e-3, "{log}");
    let args = run((0..=40).map(|k| -PI + TAU * k as f64 / 40.0).collect(), None, &|t| c.fan(t));
    assert!((args - PI * PI).abs() < 3e-3, "{args}");
}

/// 最大の項: $\max(0,u,v)$ の折れ線は、原点から $(-1,0)$・$(0,-1)$・$(1,1)$ の 3 本の半直線
#[test]
fn the_largest_term() {
    let r = regions(&[[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [-2.0, 2.0, -2.0, 2.0]);
    assert_eq!(r.creases.len(), 3);
    let ends: Vec<[f64; 2]> = r.creases.iter().map(|c| if c.0[0].hypot(c.0[1]) > 1e-9 { c.0 } else { c.1 }).collect();
    for want in [[0.0, -2.0], [-2.0, 0.0], [2.0, 2.0]] {
        assert!(ends.iter().any(|e| (e[0] - want[0]).hypot(e[1] - want[1]) < 1e-9), "{ends:?}");
    }
    let area = |p: &Vec<[f64; 2]>| (0..p.len()).map(|k| p[k][0] * p[(k + 1) % p.len()][1] - p[k][1] * p[(k + 1) % p.len()][0]).sum::<f64>() / 2.0;
    assert_eq!(r.cells.iter().map(area).map(|a| (a * 1e6).round() / 1e6).collect::<Vec<_>>(), vec![4.0, 6.0, 6.0]);
    // 1 度も最大にならない項は、空
    let r = regions(&[[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [-1.0, 1.0, 0.0]], [-2.0, 2.0, -2.0, 2.0]);
    assert!(r.cells[2].len() < 3 || area(&r.cells[2]) == 0.0);
    assert_eq!(r.creases.len(), 1);
}

/// $z+\frac1z+w+\frac1w=c$ の穴は $\lvert c\rvert>4$ で開き、横の端は $2\cosh u=\lvert c\rvert-2$
#[test]
fn the_middle_hole() {
    let c = |k: f64| curve(&[(1.0, 1, 0), (1.0, -1, 0), (1.0, 0, 1), (1.0, 0, -1), (-k, 0, 0)]);
    for k in [5.0f64, 6.0, 4.1, -5.0, -6.0] {
        let b = c(k).bands(0.0);
        let want = ((k.abs() - 2.0) / 2.0).acosh();
        close(b[1][0], want);
        close(b[0][1], -want);
        for n in [60, 200, 240] {
            let h = c(k).holes(n);
            assert_eq!(h.len(), 1, "{k} {n} {h:?}");
            assert!((h[0].across[1] - want).abs() < 1e-6 && (h[0].across[0] + want).abs() < 1e-6, "{h:?} {want}");
        }
    }
    for k in [-3.9, 0.5, 3.0] {
        assert!(c(k).holes(240).is_empty());
        // |z| = |w| = 1 の上では 2cos θ + 2cos φ = c で、曲線になる（c が 4 に近いと短い弧）
        assert_eq!(c(k).over(0.0, 0.0), Over::Endless, "{k}");
    }
}
