//! 値・解・式を答える行を、答えを出した段とは別の計算で確かめ直して見つけた間違い（担当 kc36）。正しい値は手計算か、`core/scripts/recheck/` の別の計算。
//!
//! 大きい検算は `python3 core/scripts/recheck/made.py`（乱数の行）と `corpus.py`（サンプルと答えの表の行）。ここには、直した形の対と、
//! 方程式の解・行列・場合分けの積分を、代入・掛け直し・細かい和だけで確かめる小さい版を置く

#[path = "common/view.rs"]
mod view;

use graph_core::equation::eval_constant_with;
use graph_core::eval::Params;
use graph_core::exact::{ball, evaluate, term::Term, Outcome, Report};
use graph_core::expand::{install, Defs};

fn with<T>(defs: &str, f: impl FnOnce(&Params) -> T) -> T {
    let p = Params::new();
    let _d = install(Defs::parse(defs, &p));
    graph_core::mesh::set_fixed_timing(true);
    f(&p)
}

fn exact(row: &str) -> Report {
    with("", |p| evaluate(row, p))
}

fn value(row: &str) -> Result<f64, String> {
    with("", |p| eval_constant_with(row, p).map(|v| v.0))
}

#[track_caller]
fn near(rows: &[(&str, f64)]) {
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(row, want)| match value(row) {
            Ok(v) if (v - want).abs() <= 1e-8 * want.abs().max(1e-30) || (*want == 0.0 && v.abs() < 1e-12) => None,
            v => Some(format!("{row}: {v:?}（答えは {want}）")),
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 値も、厳密値も出さない
#[track_caller]
fn no_value(rows: &[&str]) {
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let (v, r) = (value(row), exact(row));
            (v.is_ok() || matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_))).then(|| format!("{row}: {v:?} {}", r.latex))
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ---- 0 で割る式 ----

/// f64 では 6 × 10⁻¹⁷ のような数になる、ちょうど 0 の数で割る式（前は 1.6 × 10¹⁶ などの値を出していた）
#[test]
fn hidden_zeros_do_not_divide() {
    no_value(&[
        "1/cos(pi/2)", "pi/(cos(1/2 pi))", "3/(2cos(pi/3)-1)", "1+e^2/sin(2pi)", "tan(pi/2)", "tan(7pi/2)", "1/(sqrt(2)*sqrt(2)-2)", "sin(2pi)^(-2)",
        "sin(3pi)/sin(3pi)", "(sin(pi/6)-1/2)/(sin(pi/6)-1/2)", "ln(sin(pi))", "ln(cos(pi/2))", "(sin(6)^2+cos(6)^2-1)^(-6)", "(e^(i pi)+1)/(e^(i pi)+1)",
    ]);
    let s = view::Sheet::new(&["1/cos(pi/2)", "ln(sin(pi))"]);
    assert!(s.kind(0).contains("0 で割っているので、値がありません"), "{}", s.kind(0));
    assert!(s.kind(1).contains("ln 0 は決まりません"), "{}", s.kind(1));
}

/// 0 に近いだけの数で割る式は、今までどおり値を出す
#[test]
fn small_divisors_keep_their_value() {
    near(&[
        ("1/(pi-3.14159)", 376847.997588018),
        ("1/(10^(-12))", 1e12),
        ("1/sin(3.1415926)", 18660269.8171774),
        ("cos(pi/2)/(pi-3.14159)", 0.0),
        ("1/cos(pi/3)", 2.0),
        ("tan(pi/4)", 1.0),
        ("ln(2cos(pi/3))", 0.0),
    ]);
}

// ---- 極限 ----

/// 番号 4,096 より先で場合・符号・大きいほうの変わる数列（前は手前の値を答えていた）
#[test]
fn limits_look_beyond_the_sampled_indices() {
    near(&[
        ("@lim(n,∞) (@cases(0,n<10^(6);1))", 1.0),
        ("@lim(n,∞) (@cases(3,n<10000;2,n>=10000))", 2.0),
        ("@lim(n,∞) (@cases(-1,2n-10^8<=0;1/n,2n-10^8>0))", 0.0),
        ("@lim(x,-∞) (@cases(5,x>-10^7;2,x<=-10^7))", 2.0),
        ("@lim(n,∞) (max(n,10^9)/n)", 1.0),
        ("@lim(x,∞) (max(x,10^9)/x)", 1.0),
        ("@lim(n,∞) (arctan(n-10^7))", std::f64::consts::FRAC_PI_2),
        ("@lim(n,∞) (sign(n-10^7))", 1.0),
        ("@lim(n,∞) (sign(10^7-n))", -1.0),
        ("@lim(x,0) (@cases(1,abs(x)<10^(-12);0))", 1.0),
        ("@lim(m,∞) (min(m,10^5)/m)", 0.0),
        ("@lim(n,∞) (n^2/(n^2+100000n))", 1.0),
        ("@lim(n,∞) (2n/(n+10^7))", 2.0),
        ("@lim(n,∞) (floor(n/10^7)/n)", 1e-7),
        ("@limsup(n,∞) (@cases(2,n<10^6;1))", 1.0),
    ]);
}

/// 遠くの項だけを見て、今まで正しかった極限を変えない（f64 の遠くの項は、丸めで 0 や 1 になる）
#[test]
fn far_terms_do_not_disturb_limits() {
    near(&[
        ("@lim(n,∞) ((n^2+1)-n^2)", 1.0),
        ("@lim(n,∞) (1+1/n)^n", std::f64::consts::E),
        ("@lim(n,∞) (n(sqrt(n^2+1)-n))", 0.5),
        ("@lim(n,∞) (n sin(1/n))", 1.0),
        ("@lim(n,∞) (@cases(0,n<100;1))", 1.0),
        ("@lim(x,2) (@cases(x^2,x<5;7))", 4.0),
    ]);
    for row in ["@lim(n,∞) (-1)^n", "@lim(x,2) (@cases(1,x<2;0))", "@lim(n,∞) (@cases((-1)^n,n>10^6;0))"] {
        assert!(value(row).is_err(), "{row}: {:?}", value(row));
    }
}

// ---- 積分 ----

/// 中身の大きな値どうしが打ち消し合う積分（前は丸めの残り −8.6 × 10¹¹ などを答えていた）
#[test]
fn cancelled_integrals_keep_their_digits() {
    near(&[
        ("@int(t,-2,2) (sinh(t^5)-10^(-14))", -4e-14),
        ("@int(x,-4,4) (e^(x^3)-e^(-x^3)+10^(-7))", 8e-7),
        ("@int(x,-3,3) (e^(x^3)-e^(-x^3)+10^(-8))", 6e-8),
        ("@int(x,-4,4) (sin(10^9 x)+1)", 8.0),
        ("@int(x,-4,4) (x^7*10^6+10^(-6))", 8e-6),
        ("@int(x,-1,1) (e^(x^3)-e^(-x^3)+x^2)", 2.0 / 3.0),
        // 端で限りなく大きくなるだけの中身は、打ち消しではない
        ("@int(t,0,1) (1/t^0.97)", 100.0 / 3.0),
        ("@int(x,0,1/2) (1/(x ln(x)^2))", 1.0 / 2f64.ln()),
        ("@pvint(t,0,3) (1/(t-1))", 2f64.ln()),
    ]);
}

/// 標本の間に入る狭い帯だけで 0 でない中身（前は、中心が割り切れない数のとき、帯の半分を落として値が半分だった）
#[test]
fn narrow_strips_count_both_halves() {
    let strip = |c: f64, n: f64| n * ((c + 1.0 / n).exp() - (c - 1.0 / n).exp());
    near(&[
        ("@int(x,0,2) (@cases(1000,abs(x-sqrt(2)/3)<1/1000;0)*e^(x))", strip(2f64.sqrt() / 3.0, 1e3)),
        ("@int(x,0,2) (@cases(10000,abs(x-pi/4)<1/10000;0)*e^(x))", strip(std::f64::consts::FRAC_PI_4, 1e4)),
        ("@int(x,0,2) (@cases(100000,abs(x-1/7)<1/100000;0)*e^(x))", strip(1.0 / 7.0, 1e5)),
        ("@int(x,0,2) (@cases(1000,abs(x-0.47)<1/1000;0)*e^(x))", strip(0.47, 1e3)),
        ("@int(x,0,3) (max(0,1/1000-abs(x-1/7))*e^(x))", 1.1535650910255e-6),
    ]);
    // 符号が 1 回だけ変わる所の隣を、帯と取り違えない
    near(&[("@int(y,0,2) (@int(x,0,1) (abs(x-y)^(-1/2)))", 4.0 / 3.0 * 2f64.sqrt() * 2.0)]);
    // 高い精度の求積が帯を見落とした 0 を、推定の厳密値にしない
    let r = exact("@int(x,0,3) (max(0,1/1000-abs(x-1/7))*e^(x))");
    assert!(!matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)), "{}", r.latex);
}

/// 格子の点に当たらない、細い帯・小さな円板（前は 0 や 1/3 の値）
#[test]
fn thin_plane_regions() {
    near(&[
        ("@intset((x,y),abs(x-y)<=1/1000,0<=x<=1,0<=y<=1; {d_A}) (e^(x))", 0.00343470480222925160),
        ("@intset((x,y),abs(x-y)<=1/10,0<=x<=1,0<=y<=1; {d_A}) (e^(x))", 0.325335982072352470),
        ("@intset((x,y),(x-1/3)^2+(y-1/7)^2<=1/10^6,0<=x<=1,0<=y<=1; {d_A}) (1)", std::f64::consts::PI * 1e-6),
        ("@intset((x,y),x^2+y^2<=1,x+y>=1.41; {d_A}) (1)", 0.000306521675114256),
        ("@intset((x,y),x^2+y^2<=1; {d_A}) (x^2)", std::f64::consts::FRAC_PI_4),
        ("@intset((x,y),abs(x)+abs(y)<=2; {d_A}) (abs(x))", 16.0 / 3.0),
        ("@intset((x,y),abs(x-1)+abs(y)<=1; {d_A}) (x+y^2)", 2.0 + 1.0 / 3.0),
        ("@intset((x,y),abs(x+y)+abs(x-y)<=2; {d_A}) (1)", 4.0),
    ]);
}

/// 2 重積分の狭い山が標本の間に落ちたとき、0 と言わない
#[test]
fn hidden_double_peaks_are_not_zero() {
    for row in ["@int(x,0,1) (@int(y,0,1) (e^(-10^12((x-1/3)^2+(y-1/7)^2))))", "@int(x,0,1) (@int(y,0,1) (@cases(1,(x-1/3)^2+(y-1/7)^2<1/10^12;0)))"] {
        assert!(value(row).is_err(), "{row}: {:?}", value(row));
    }
    near(&[("@int(x,0,1) (@int(y,0,1) (e^(-((x-1/3)^2+(y-1/7)^2))))", 0.746467674219991)]);
}

// ---- 級数 ----

/// 始めの項だけが小さく、後で限りなく大きくなる級数・数列（前は、小さくなった所までの和を答えていた）
#[test]
fn series_that_blow_up_later_have_no_value() {
    for row in [
        "@sum(n,1,∞) (3^n/n^25)", "@sum(n,1,∞) (n!/50^n)", "@sum(n,1,∞) (1.5^n/n^60)", "@sum(n,1,∞) (n^n/1000^n)", "@sum(k,1,∞) ((-2)^k/k^22)", "@lim(n,∞) (n!/50^n)",
        "@lim(n,∞) (1.001^n/n^5)",
    ] {
        assert!(value(row).is_err(), "{row}: {:?}", value(row));
    }
    let close = |row: &str, want: f64| assert!((value(row).unwrap() - want).abs() <= 1e-9 * want, "{row}: {:?}（答えは {want}）", value(row));
    close("@sum(n,1,∞) (n^5/1.01^n)", 123639180310100.0);
    close("@sum(n,0,∞) (50^n/n!)", 50f64.exp());
    close("@sum(n,1,∞) (n^25/3^n)", value("@sum(n,1,400) (n^25/3^n)").unwrap());
    near(&[("@lim(n,∞) (50^n/n!)", 0.0), ("@lim(n,∞) (n^5/1.001^n)", 0.0)]);
}

/// 大きい番号にだけ山・境目のある級数（前は、始めの項からの見積りで、後ろの項を落としていた）
#[test]
fn series_with_late_terms() {
    let pi = std::f64::consts::PI;
    let peak = |c: u32| (1..c).map(|j| 1.0 / (1.0 + f64::from(j) * f64::from(j))).sum::<f64>() + (pi / pi.tanh() + 1.0) / 2.0;
    near(&[
        ("@sum(n,1,∞) (1/(1+(n-5000)^2))", peak(5000)),
        ("@sum(k,1,∞) (1/(1+(k-20000)^2))", peak(20000)),
        ("@sum(n,1,∞) (@cases(3,n=100000;0))", 3.0),
        ("@sum(n,1,∞) (@cases(1,n<=100000;1/2^n))", 100000.0),
        ("@sum(n,1,∞) (@cases(0,n<1000;1/n^2))", 0.001000500166666633),
        // 前からのもの
        ("@sum(n,1,∞) (1/n^2)", pi * pi / 6.0),
        ("@sum(n,1,∞) ((n-100)/2^n)", -98.0),
        ("@sum(n,1,∞) (1/((n-1/2)^2))", pi * pi / 2.0),
    ]);
    let bump = (1..5000).map(|j| 1.0 + 1.0 / (1.0 + f64::from(j) * f64::from(j))).product::<f64>();
    let whole = 2.0 * (pi * 2f64.sqrt()).sinh() / pi.sinh() / 2f64.sqrt();
    near(&[("@prod(n,1,∞) (1+1/(1+(n-5000)^2))", bump * whole), ("@prod(n,1,∞) (1+1/n^2)", pi.sinh() / pi)]);
    for row in ["@sum(n,1,∞) (@cases(0,n<100000;1/n))", "@sum(n,1,∞) (@cases(1/2^n,n<10^5;1))", "@sum(n,1,∞) (@cases(0,n<10^9;1/n))"] {
        assert!(value(row).is_err(), "{row}: {:?}", value(row));
    }
}

// ---- 近似値の桁 ----

/// 打ち消し・大きな角のために、画面に出す 10 桁が f64 の計算では残らない定数
#[test]
fn constants_keep_their_shown_digits() {
    near(&[
        ("e-2.718281828", 4.590452353602874713526625e-10),
        ("1/(e-2.718281828)", 2178434548.427754),
        ("sin(3.1415926)", 5.35897932384625868e-8),
        ("tan(pi/2-1/10^9)", 1e9),
        ("(sin(pi/6)-1/2)/10^(-12)", 0.0),
        ("(1+10^(-14)-1)*10^14", 1.0),
        ("cos(10000000001000000000)", 0.19190312061922111),
        ("sin(1)", 0.8414709848078965),
    ]);
    assert!(value("sqrt(-2)*sqrt(-3)+1").is_err(), "{:?}", value("sqrt(-2)*sqrt(-3)+1"));
}

// ---- 複素数の文字 ----

/// 決めていない z の虚部・実部を、z を実数とみて 0・z にしない
#[test]
fn parts_of_a_complex_letter_are_not_settled() {
    for row in ["Im(z)", "Im(1/z)", "Re(z)", "conj(z)", "Im(z conj(w))", "z conj(z)"] {
        let r = exact(row);
        assert!(!matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)), "{row}: {}", r.latex);
    }
    assert_eq!(exact("@int(z,0,i) (conj(z))").latex, "\\frac{1}{2}");
    for (row, want) in [("Im(2+3i)", "3"), ("Re((1+i)^2)", "0"), ("conj(1-i)", "1+i")] {
        assert_eq!(exact(row).latex, want, "{row}");
    }
}

// ---- 方程式: 代入と、探し直し ----

/// 行の解の値（一般解の族は、[−10, 10] の中の点）
fn roots(row: &str) -> Option<Vec<f64>> {
    let r = exact(row);
    let Outcome::Found(Term::List(points)) = &r.outcome else { return None };
    let mut out: Vec<f64> = points.iter().map(|t| ball::value(t, 64).expect("解の値").to_f64().0).collect();
    // 族は LaTeX の「a+b n」を、n に数を入れて読む
    let body = r.latex.split("\\quad").next().unwrap_or_default().trim_start_matches("x=").to_string();
    for p in body.split(",\\ ").filter(|p| p.contains('n') && !p.contains("\\in") && p.contains("\\pi")) {
        let text = p.replace("\\frac{", "((").replace("}{", ")/(").replace('}', "))").replace("\\pi", "pi").replace("\\ ", " ");
        for n in -20..=20 {
            let at = text.replace('n', &format!("({n})"));
            out.push(value(&at).unwrap_or_else(|e| panic!("{row}: {p}: {e}")));
        }
    }
    out.retain(|v| v.abs() <= 10.0);
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    Some(out)
}

/// 答えの解を式に入れて 0 に近く（定義域の外は NaN）、[−10, 10] の符号の変わり目がどれも答えにある
#[test]
fn equations_by_substitution_and_scanning() {
    type F = fn(f64) -> f64;
    let cases: [(&str, F); 13] = [
        ("tan(x)*cos(x)=0", |x| if x.cos().abs() < 1e-9 { f64::NAN } else { x.sin() }),
        ("tan(2x)*cos(2x)=0", |x| if (2.0 * x).cos().abs() < 1e-9 { f64::NAN } else { (2.0 * x).sin() }),
        ("x^3-7x+6=0", |x| x * x * x - 7.0 * x + 6.0),
        ("sqrt(x+2)=x", |x| (x + 2.0).sqrt() - x),
        ("sqrt(x+2)=-x", |x| (x + 2.0).sqrt() + x),
        ("(x^2-4)/(x-2)=4", |x| if (x - 2.0).abs() < 1e-9 { f64::NAN } else { x - 2.0 }),
        ("abs(x-3)+abs(x+1)=6", |x| (x - 3.0).abs() + (x + 1.0).abs() - 6.0),
        ("4^x-3*2^x+2=0", |x| 4f64.powf(x) - 3.0 * 2f64.powf(x) + 2.0),
        ("ln(x)+ln(x-3)=ln(4)", |x| x.ln() + (x - 3.0).ln() - 4f64.ln()),
        ("2sin(x)^2+sin(x)=1", |x| 2.0 * x.sin().powi(2) + x.sin() - 1.0),
        ("(x-2)*ln(x)=0", |x| (x - 2.0) * x.ln()),
        ("x/(x-1)=1/(x-1)", |x| if (x - 1.0).abs() < 1e-9 { f64::NAN } else { (x - 1.0) / (x - 1.0) }),
        ("x^4-5x^2+4=0", |x| x.powi(4) - 5.0 * x * x + 4.0),
    ];
    for (row, h) in cases {
        let got = roots(row).unwrap_or_else(|| panic!("{row}: 解が出ない（{}）", exact(row).latex));
        for x in &got {
            assert!(h(*x).abs() < 1e-7 || h(x + 1e-12).abs() < 1e-7, "{row}: 余分な解 {x}（{}）", exact(row).latex);
            assert!(!h(*x).is_nan(), "{row}: 定義域の外の解 {x}（{}）", exact(row).latex);
        }
        let n = 20_011;
        let at = |k: usize| -10.0 + 20.0 * k as f64 / n as f64;
        for k in 0..n {
            let (a, b) = (h(at(k)), h(at(k + 1)));
            // 極（値が大きくなる変わり目）は除く
            if a * b < 0.0 && a.abs() < 1.0 && b.abs() < 1.0 {
                let (mut l, mut r) = (at(k), at(k + 1));
                for _ in 0..60 {
                    let m = 0.5 * (l + r);
                    if h(l) * h(m) <= 0.0 { r = m } else { l = m }
                }
                assert!(h((4.0 * l).round() / 4.0).is_nan() && (4.0 * l - (4.0 * l).round()).abs() < 1e-7 || got.iter().any(|x| (x - l).abs() < 1e-6), "{row}: 抜けた解 {l}（{}）", exact(row).latex);
            }
        }
    }
}

/// z の方程式は複素数の解を全部出す。全部を求められない形は、実数の範囲だけと書く（前は「実数の解はありません」・z = ±2 とだけ出していた）
#[test]
fn equations_in_z_say_which_solutions() {
    // z⁴ + pz² + r の 4 つの根: 和は 0、2 つずつの積の和は p、全部の積は r
    for (row, p, r) in [("z^4+z^2+5=0", 1.0, 5.0), ("z^4-z^2+6=0", -1.0, 6.0), ("z^4-2z^2+3=0", -2.0, 3.0), ("z^4+1=0", 0.0, 1.0)] {
        let rep = exact(row);
        let Outcome::Found(Term::List(points)) = &rep.outcome else { panic!("{row}: {:?}", rep.outcome) };
        assert_eq!(points.len(), 4, "{row}: {}", rep.latex);
        for t in points {
            let (a, b) = ball::value(t, 64).expect("解の値").to_f64();
            // z² = (a² − b²) + 2abi、z⁴ + p z² + r = 0
            let (c, d) = (a * a - b * b, 2.0 * a * b);
            assert!((c * c - d * d + p * c + r).hypot(2.0 * c * d + p * d) < 1e-9, "{row}: ({a}, {b})");
        }
    }
    for row in ["e^z=1", "z conj(z)=4", "(z-1)(z^4+z+1)=0"] {
        let r = exact(row);
        assert!(r.latex.contains("実数の範囲で"), "{row}: {}", r.latex);
    }
    for row in ["z^3=8", "z^5=z", "x^2=4", "z+1=1+z"] {
        assert!(!exact(row).latex.contains("実数の範囲で"), "{row}: {}", exact(row).latex);
    }
}

// ---- 行列: 掛け直し ----

/// 逆行列・べきの LaTeX の成分を読み、元の行列に掛け直す
#[test]
fn matrices_by_multiplying_back() {
    let entries = |latex: &str| -> Vec<Vec<f64>> {
        let body = latex.split("\\begin{pmatrix}").nth(1).and_then(|s| s.split("\\end{pmatrix}").next()).unwrap_or_else(|| panic!("{latex}"));
        let number = |s: &str| {
            let s = s.trim();
            let (sign, s) = s.strip_prefix('-').map_or((1.0, s), |r| (-1.0, r));
            let v: f64 = match s.strip_prefix("\\frac{") {
                Some(r) => {
                    let (a, b) = r.trim_end_matches('}').split_once("}{").expect("分数");
                    a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap()
                }
                None => s.parse().unwrap(),
            };
            sign * v
        };
        body.split("\\\\").map(|r| r.split('&').map(number).collect()).collect()
    };
    let product = |a: &[Vec<f64>], b: &[Vec<f64>]| -> Vec<Vec<f64>> { a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, c)| x * c[j]).sum()).collect()).collect() };
    let mut seed = 36u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) % 9) as f64 - 4.0
    };
    let mut done = 0;
    while done < 20 {
        let n = 2 + done % 3;
        let a: Vec<Vec<f64>> = (0..n).map(|_| (0..n).map(|_| next()).collect()).collect();
        let text = format!("⟦{}⟧", a.iter().map(|r| r.iter().map(f64::to_string).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"));
        let r = exact(&format!("@inv({text})"));
        if !matches!(r.outcome, Outcome::Found(_)) {
            // 逆行列の無いものは、行列式も 0
            assert_eq!(exact(&format!("@det({text})")).latex, "0", "{text}");
            continue;
        }
        let one = product(&a, &entries(&r.latex));
        for (i, row) in one.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                assert!((v - f64::from(u8::from(i == j))).abs() < 1e-9, "{text} の逆行列 {}", r.latex);
            }
        }
        let cube = product(&product(&a, &a), &a);
        assert_eq!(entries(&exact(&format!("{text}^3")).latex), cube, "{text}^3");
        done += 1;
    }
}

// ---- 場合分けの積分: 細かい和 ----

/// 帯の中心と幅を変えた積分を、帯の中だけの中点則と比べる
#[test]
fn strips_by_plain_sums() {
    for k in 1..=24 {
        let c = (k as f64 * 0.618_033_988_7).fract() * 1.6 + 0.2;
        let h = 10f64.powi(-(k % 6) - 1);
        if c - h < 0.0 || c + h > 2.0 {
            continue;
        }
        let m = 2000;
        let want: f64 = (0..m).map(|j| (c - h + (j as f64 + 0.5) * 2.0 * h / m as f64).cos()).sum::<f64>() * 2.0 * h / m as f64;
        let row = format!("@int(x,0,2) (@cases(cos(x),abs(x-{c})<{h};0))");
        let got = value(&row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!((got - want).abs() <= 1e-6 * want.abs(), "{row}: {got}（細かい和は {want}）");
    }
}
