//! 深い拡大の物差し（文書 3 docs/plan-fractal-hyperbolic.md の K1。K2 の摂動法の物差しもここに足す）。
//!
//! K1: 高い精度の数（`core/src/bigfloat.rs`。dashu-float の `FBig` を包む）の四則が、正確な値を精度のビット数に
//! 「0 に向かって切り捨て」たものと最後のビットまで一致すること（正解は、このテストの中で整数（`IBig`）の正確な和・積を作り、
//! 自分で切り捨てたもの）。10 進の文字列との往復。中心を動かす `deep_move`。深い拡大の表示で描く `plot`（f64 の予備の画像）。
//!
//! K3: GPU の摂動法の材料（差の式の形・係数・GLSL・基準の軌道のテクスチャ。`plot` が `deep_gpu` で頼まれたときに返すもの）。
//! GPU で回した回数と K2 の比べは `tools/gpu-k3`（`npm run test:gpu`）。

use dashu::base::{BitTest, Signed, UnsignedAbs};
use dashu::integer::{IBig, UBig};
use graph_core::bigfloat::{bits_for_width, move_center, BigFloat};
use std::cmp::Ordering;

/// 決まった種の乱数（xorshift64*）
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
}

/// `bits` ビット以下のでたらめな整数（上の位を立てることが多い。符号もでたらめ）
fn random_int(r: &mut Rng, bits: usize) -> IBig {
    let len = if r.below(4) == 0 { 1 + r.below(bits as u64) as usize } else { bits };
    let mut m = UBig::ZERO;
    let mut left = len;
    while left > 0 {
        let take = left.min(64);
        let chunk = r.next() >> (64 - take);
        m = (m << take) + UBig::from(chunk);
        left -= take;
    }
    // 一番上の位を立てる（len ビットちょうど）
    m |= UBig::ONE << (len - 1);
    let m = IBig::from(m);
    if r.below(2) == 0 {
        -m
    } else {
        m
    }
}

/// 値 m · 2^e を、末尾の 0 のビットを除いた形にそろえる（同じ値なら同じ形。0 は (0, 0)）
fn normal(m: IBig, e: isize) -> (IBig, isize) {
    if m.is_zero() {
        return (IBig::ZERO, 0);
    }
    let tz = m.clone().unsigned_abs().trailing_zeros().unwrap_or(0);
    (m >> tz, e + tz as isize)
}

/// 正確な値 m · 2^e を、大きさで p ビットに切り捨てる（0 に向かって）
fn truncate(m: IBig, e: isize, p: usize) -> (IBig, isize) {
    let neg = m.is_negative();
    let a = m.unsigned_abs();
    let len = a.bit_len();
    let (a, e) = if len > p { (a >> (len - p), e + (len - p) as isize) } else { (a, e) };
    let m = IBig::from(a);
    normal(if neg { -m } else { m }, e)
}

/// 正確な和（指数を小さいほうにそろえる）
fn exact_add(a: &(IBig, isize), b: &(IBig, isize)) -> (IBig, isize) {
    let e = a.1.min(b.1);
    ((a.0.clone() << (a.1 - e) as usize) + (b.0.clone() << (b.1 - e) as usize), e)
}

fn got(x: &BigFloat) -> (IBig, isize) {
    let (m, e) = x.parts();
    normal(m, e)
}

#[test]
fn arithmetic_matches_exact_truncation() {
    // 乱数の 1 万組（精度 100〜2,000 ビット）で、和・差・積・2 乗が「正確な値を切り捨てたもの」と最後のビットまで同じ
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let mut cancel = 0;
    for i in 0..10_000 {
        let pa = r.range(100, 2000) as usize;
        let pb = r.range(100, 2000) as usize;
        let ma = random_int(&mut r, pa);
        let ea = r.range(-3000, 3000) as isize;
        // 指数の差: 近い（桁の消える引き算）・精度より遠い（はみ出したビットだけが効く）・ふつう
        let (mb, eb) = match i % 4 {
            0 => {
                // b ≈ a（上の位がそろい、引き算で大きく消える）
                let dbits = 1 + r.below(64) as usize;
                let delta = random_int(&mut r, dbits);
                let base = if pb >= pa { ma.clone() << (pb - pa) } else { ma.clone() >> (pa - pb) };
                (base + delta, ea - (pb as isize - pa as isize))
            }
            1 => (random_int(&mut r, pb), ea + r.range(-6000, 6000) as isize),
            _ => (random_int(&mut r, pb), ea + r.range(-200, 200) as isize),
        };
        let a = BigFloat::from_parts(ma.clone(), ea, pa);
        let b = BigFloat::from_parts(mb.clone(), eb, pb);
        assert_eq!(a.bits(), pa);
        // from_parts そのものも切り捨て（mb は pb ビットを少し超えることがある）
        let xa = truncate(ma, ea, pa);
        let xb = truncate(mb, eb, pb);
        assert_eq!(got(&a), xa, "{i}: a");
        assert_eq!(got(&b), xb, "{i}: b");
        let p = pa.max(pb);
        let sum = exact_add(&xa, &xb);
        assert_eq!(got(&a.add(&b)), truncate(sum.0, sum.1, p), "{i}: 和（{pa}・{pb} ビット）");
        let neg_b = (-xb.0.clone(), xb.1);
        let diff = exact_add(&xa, &neg_b);
        if diff.0.clone().unsigned_abs().bit_len() + 64 < xa.0.clone().unsigned_abs().bit_len() + (xa.1 - diff.1) as usize {
            cancel += 1;
        }
        let want = sum_sign(&diff);
        assert_eq!(got(&a.sub(&b)), truncate(diff.0, diff.1, p), "{i}: 差");
        assert_eq!(got(&a.mul(&b)), truncate(xa.0.clone() * xb.0.clone(), xa.1 + xb.1, p), "{i}: 積");
        assert_eq!(got(&a.sqr()), truncate(xa.0.clone() * xa.0.clone(), 2 * xa.1, pa), "{i}: 2 乗");
        // 比べる
        assert_eq!(a.cmp(&b), want, "{i}: 比べる");
    }
    assert!(cancel > 1000, "桁の消える引き算を十分に試した: {cancel}");
}

fn sum_sign(d: &(IBig, isize)) -> Ordering {
    if d.0.is_zero() {
        Ordering::Equal
    } else if d.0.is_negative() {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

/// でたらめな 10 進の文字列（整数の部分 0〜3 桁・小数点以下 frac 桁。負の数も）
fn random_decimal(r: &mut Rng, frac: usize) -> String {
    let int_len = r.below(4) as usize;
    let mut s = String::new();
    if r.below(2) == 0 {
        s.push('-');
    }
    if int_len == 0 {
        s.push('0');
    } else {
        s.push(char::from(b'1' + r.below(9) as u8));
        for _ in 1..int_len {
            s.push(char::from(b'0' + r.below(10) as u8));
        }
    }
    s.push('.');
    for _ in 0..frac {
        s.push(char::from(b'0' + r.below(10) as u8));
    }
    s
}

#[test]
fn decimal_round_trip() {
    // 10 進の文字列 → 数 → 文字列で、指定した桁まで元に戻る（ビット数は桁数 × log₂10 + 8）
    let mut r = Rng(12345);
    for i in 0..2000 {
        let frac = r.range(1, 600) as usize;
        let s = random_decimal(&mut r, frac);
        let bits = (frac as f64 * std::f64::consts::LOG2_10).ceil() as usize + 20;
        let x = BigFloat::parse(&s, bits).unwrap();
        let back = x.to_decimal(frac);
        // 負の 0（-0.000…）は 0.000… になる
        let want = if s.starts_with("-") && s[1..].bytes().all(|b| b == b'0' || b == b'.') { s[1..].to_string() } else { s.clone() };
        assert_eq!(back, want, "{i}: {bits} ビット");
    }
    // 指数の形・正の記号・負の記号 −・前後の空白
    let p = 200;
    assert_eq!(BigFloat::parse("1.5e-20", p).unwrap().to_decimal(21), "0.000000000000000000015");
    assert_eq!(BigFloat::parse(" +3 ", p).unwrap().to_decimal(2), "3.00");
    assert_eq!(BigFloat::parse("−0.25", p).unwrap().to_decimal(3), "-0.250");
    assert_eq!(BigFloat::parse("12E3", p).unwrap().to_decimal(0), "12000");
    assert_eq!(BigFloat::parse(".5", p).unwrap().to_decimal(1), "0.5");
    for bad in ["", "-", "1.2.3", "abc", "1e", "1e5x", "--1", "1,5"] {
        assert!(BigFloat::parse(bad, p).is_err(), "読めないはず: {bad:?}");
    }
    // f64 の 0.1 はちょうどの 2 進の値（55 桁）。四捨五入は 0 から遠い方へ
    let tenth = BigFloat::from_f64(0.1, 64);
    assert_eq!(tenth.to_decimal(55), "0.1000000000000000055511151231257827021181583404541015625");
    assert_eq!(tenth.to_decimal(20), "0.10000000000000000555");
    assert_eq!(BigFloat::from_f64(-2.5, 64).to_decimal(0), "-3");
    assert_eq!(BigFloat::from_f64(0.125, 64).to_decimal(2), "0.13");
    // 切り捨て: 1/3 に近い 10 進を 64 ビットで読むと、値は少し小さい
    let third = BigFloat::parse("0.33333333333333333333333333333333333333", 64).unwrap();
    assert!(third.to_decimal(40) < "0.3333333333333333333333333333333333333300".to_string());
}

#[test]
fn f64_and_split_exponent() {
    // f64 への変換と、指数を分けた形 (m, e)（|m| ∈ [0.5, 1)）
    let mut r = Rng(777);
    for _ in 0..2000 {
        let x = f64::from_bits(r.next() >> 1) * if r.below(2) == 0 { 1.0 } else { -1.0 };
        if !x.is_normal() {
            continue;
        }
        let b = BigFloat::from_f64(x, 100);
        assert_eq!(b.to_f64(), x);
        let (m, e) = b.to_fexp();
        assert!((0.5..1.0).contains(&m.abs()), "{m}");
        assert_eq!(m * 2f64.powi(e as i32 - 1) * 2.0, x);
    }
    assert_eq!(BigFloat::zero(64).to_fexp(), (0.0, 0));
    // f64 の範囲の外（2^-5000）でも指数があふれない
    let tiny = BigFloat::from_parts(IBig::from(3), -5000, 128);
    assert_eq!(tiny.to_fexp(), (0.75, -4998));
    assert_eq!(tiny.to_f64(), 0.0);
    // 2^-1000 ≈ 9.33 × 10⁻³⁰²（1e-300 の深さ）の 2 乗も f64 の外
    let d = BigFloat::from_parts(IBig::ONE, -1000, 128);
    assert_eq!(d.sqr().to_fexp(), (0.5, -1999));
    // 53 ビットより長い仮数（切り捨てで 1 に上がらない）
    let long = BigFloat::from_parts((IBig::ONE << 300) - IBig::ONE, 0, 400);
    let (m, e) = long.to_fexp();
    assert!(m < 1.0 && m > 0.999_999 && e == 300, "{m} {e}");
    let (m, _) = long.neg().to_fexp();
    assert!(m > -1.0 && m < -0.999_999);
}

#[test]
fn bits_follow_width() {
    // 精度は ⌈log₂(1/幅)⌉ + 64 ビット（中心が 1 より大きければその分も）
    assert_eq!(bits_for_width(1.0, 0, 0.0), 64);
    assert_eq!(bits_for_width(1.0, -30, 0.0), 100 + 64);
    assert_eq!(bits_for_width(3.2, -300, 0.0), 995 + 64);
    assert_eq!(bits_for_width(1.0, -10, 20f64.log2()), 38 + 64);
    // 幅が 1 より大きい・おかしな値でも下限は 64
    assert_eq!(bits_for_width(5.0, 3, 0.0), 64);
    assert_eq!(bits_for_width(0.0, 0, 0.0), 64 + 997);
}

#[test]
fn deep_move_shifts_center() {
    // 幅 10⁻³⁰ で、中心 −0.75 を幅の 1/4 だけ右へ: 小数点以下 30 + 6 桁（末尾の 0 は消す）
    let (re, im) = move_center("-0.75", "0.1", 1.0, -30, 0.25, -0.5).unwrap();
    assert_eq!(re, "-0.74999999999999999999999999999975");
    assert_eq!(im, "0.0999999999999999999999999999995");
    // 動かさない軸はそのまま（桁は丸めない値の分だけ）
    let (re0, im0) = move_center("-0.743643887037158704752191506114774", "0.131825904205311970493132056385139", 3.2, -20, 0.0, 0.0).unwrap();
    assert_eq!(re0, "-0.74364388703715870475219151");
    assert_eq!(im0, "0.13182590420531197049313206");
    // 1000 回に分けて動かしても、1 回で動かしたのと幅の 10⁻⁶ 倍以内で同じ（丸めの差がたまらない）
    let (mut a, mut b) = ("-1.25".to_string(), "0.5".to_string());
    for _ in 0..1000 {
        let (x, y) = move_center(&a, &b, 2.5, -100, 0.001, -0.002).unwrap();
        a = x;
        b = y;
    }
    let (x1, y1) = move_center("-1.25", "0.5", 2.5, -100, 1.0, -2.0).unwrap();
    let bits = bits_for_width(1.0, -110, 0.0);
    let diff = |p: &str, q: &str| BigFloat::parse(p, bits).unwrap().sub(&BigFloat::parse(q, bits).unwrap()).to_f64().abs();
    assert!(diff(&a, &x1) < 2.5e-106 && diff(&b, &y1) < 2.5e-106, "{a} {x1}");
    assert!(diff(&x1, "-1.25") > 2.4e-100, "ちゃんと動いた");
    // 幅 10⁻³⁰⁰ でも動く（K4 の深さの上限）
    let (re, _) = move_center("0.25", "0", 1.0, -300, 1.0, 0.0).unwrap();
    assert_eq!(re.len(), "0.".len() + 300);
    assert!(re.ends_with("0001"));
    // 読めない中心・幅は誤り
    assert!(move_center("x", "0", 1.0, -20, 0.0, 0.0).is_err());
    assert!(move_center("0", "0", 0.0, -20, 0.0, 0.0).is_err());
    // WASM の入れ口の形
    assert_eq!(graph_core::deep_move("0", "0", 1.0, -3, 1.0, 0.0), ["0.001", "0"]);
    assert!(graph_core::deep_move("?", "0", 1.0, -3, 1.0, 0.0).is_empty());
    // 画面に出す桁: 小数点以下 = 幅の位 + extra（桁はそろえる）
    assert_eq!(graph_core::deep_format("-0.7436438870371587047521915", 3.2, -20, 3), "-0.74364388703715870475219");
    assert_eq!(graph_core::deep_format("0.5", 1.0, -5, 3), "0.50000000");
}

const MANDELBROT: &str = "z_(n+1)=z_(n)^2+x+i y";

/// 2D 表示で `@escape(z_0, 200)` を描く（domain は横・縦の範囲）
fn escape_plot(domain: [f64; 4]) -> graph_core::MeshResult {
    graph_core::definitions(MANDELBROT);
    graph_core::plot(
        "@escape(z_0, 200)", &[domain[0], domain[1], domain[2], domain[3], -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "z0", &[0.0, 0.0], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"))
}

#[test]
fn deep_view_draws_with_perturbation_image() {
    use graph_core::fractal::{degree, escape_raster, escape_rule_of_line};
    // ふつうの表示範囲: GPU の GLSL だけ（予備の画像なし）
    let m = escape_plot([-2.5, 1.0, -1.25, 1.25]);
    assert!(!m.fractal_glsl().is_empty() && m.fractal_raster_info().is_empty());
    assert!(m.fractal_julia());
    assert!(m.fractal_deep(), "多項式の規則は深い拡大に入れる");
    // 深い拡大: 画面の座標は「中心 (−0.75, 0.1) からのずれ ÷ 10⁻¹³」。摂動法の CPU の画像（K2）で描き、範囲は画面の座標のまま。
    // GLSL は残す（画面は予備の画像を塗る）。ジュリア集合の小窓は出さない
    graph_core::deep_view("-0.75", "0.1", -13);
    graph_core::deep_auto_iter(false); // K1〜K3 の比べ方は N = 200 のまま（K4 の D9 で増やさない）
    let local = [-1.5, 1.5, -1.0, 1.0];
    let mut m = escape_plot(local);
    assert!(!m.fractal_glsl().is_empty());
    assert!(!m.fractal_julia());
    let info = m.fractal_raster_info();
    assert_eq!(&info[2..], &local);
    let (w, h) = (info[0] as usize, info[1] as usize);
    let nu = m.take_fractal_raster();
    // 画素の値は、摂動法の画像（perturb::deep_raster）と同じ
    let mut p = graph_core::eval::Params::new();
    p.insert("z0".into(), num_complex::Complex64::new(0.0, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(MANDELBROT, &p));
    let rule = escape_rule_of_line("@escape(z_0, 200)", &p).unwrap();
    let d = degree(&rule.step);
    let want = graph_core::perturb::deep_raster(&rule, "-0.75", "0.1", -13, local, w, h, 200, 256.0, d).unwrap();
    assert_eq!(nu, want.nu);
    // 幅 3 × 10⁻¹³ はまだ f64 で数えられるので、絶対の座標の範囲で作った基準の実装の画像（K1 の予備の画像）とほぼ同じ
    let abs = [-0.75 - 1.5e-13, -0.75 + 1.5e-13, 0.1 - 1e-13, 0.1 + 1e-13];
    let f64_image = escape_raster(&rule, abs, w, h, 200, 256.0, d);
    let close = nu.iter().zip(&f64_image.nu).filter(|(a, b)| (**a - **b).abs() < 1e-3).count();
    assert!(close as f64 >= 0.95 * nu.len() as f64, "{close} / {}", nu.len());
    // 多項式でない規則（共役）: 深い拡大でも f64 の予備の画像と、説明
    graph_core::definitions("z_(n+1)=conj(z_(n))^2+x+i y");
    graph_core::deep_view("-0.75", "0.1", -13);
    graph_core::deep_auto_iter(false); // K1〜K3 の比べ方は N = 200 のまま（K4 の D9 で増やさない）
    let m = graph_core::plot(
        "@escape(z_0, 200)", &[local[0], local[1], local[2], local[3], -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "z0", &[0.0, 0.0], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert_eq!(&m.fractal_raster_info()[2..], &local);
    assert!(m.kind().contains(graph_core::perturb::NOT_POLYNOMIAL), "{}", m.kind());
    assert!(!m.fractal_deep(), "多項式でない規則は深い拡大に入らない（画面の deepCapable）");
    // 深い拡大はその 1 回だけ: 次はふつう
    let m = escape_plot([-2.5, 1.0, -1.25, 1.25]);
    assert!(m.fractal_raster_info().is_empty());
    // 中心が幅の 10³ 倍より遠い（K0 の基準点が 0 でない。GPU の 32 ビットでは画素が見分けられない）: 深い拡大の手前でも f64 の予備の画像
    let near = [-0.7500002, -0.7499998, 0.0999998, 0.1000002];
    let m = escape_plot(near);
    assert!(!m.fractal_glsl().is_empty());
    assert_eq!(&m.fractal_raster_info()[2..], &near);
    assert!(m.fractal_julia(), "深い拡大の手前ではジュリア集合の小窓を出せる");
    // 読めない中心は深い拡大にしない
    graph_core::deep_view("abc", "0", -13);
    assert!(escape_plot([-2.5, 1.0, -1.25, 1.25]).fractal_raster_info().is_empty());
}

// ---- K2: 摂動法の基準の実装（CPU）と深さの物差し ----

use graph_core::perturb::{direct_count, poly_rule, BigC, BigPoly, CExp, Deep, PolyRule, NOT_POLYNOMIAL};
use num_complex::Complex64 as C;

/// 定義の行 `defs`・スライダー `list`（複素数）で `@escape(z_0, n)` の規則を多項式にする
fn poly_of(defs: &str, list: &[(&str, C)], n: u32) -> Result<(graph_core::fractal::EscapeRule, PolyRule), String> {
    let mut p: graph_core::eval::Params = list.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    // 定数の初項はスライダー z0（F0 と同じ。`z_0 = 0` の行は初項の定義にならない）
    if !defs.contains("z_0=") {
        p.entry("z0".into()).or_insert(C::new(0.0, 0.0));
    }
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    let rule = graph_core::fractal::escape_rule_of_line(&format!("@escape(z_0, {n})"), &p)?;
    let poly = poly_rule(&rule)?;
    Ok((rule, poly))
}

#[test]
fn poly_rule_reads_polynomials() {
    let a = C::new(0.3, -0.7);
    let cases: &[(&str, &[(&str, C)], usize)] = &[
        ("z_(n+1)=z_(n)^2+x+i y", &[], 2),
        ("z_(n+1)=z_(n)^3+x+i y", &[], 3),
        ("z_(n+1)=z_(n)^2+c\nz_0=x+i y", &[("c", C::new(0.0, 1.0))], 2),
        ("z_(n+1)=a z_(n)^2+(x+i y)^2 z_(n)/3-a+i\nz_0=a (x+i y)", &[("a", a)], 2),
        ("z_(n+1)=(z_(n)+x+i y)^2-(x+i y)^2+z_(n)^5 (x+i y)/(1+i)", &[("z0", C::new(1.0, 0.0))], 5),
        ("z_(n+1)=z_(n)^16+x+i y", &[], 16),
    ];
    let mut r = Rng(7);
    let mut f = || (r.below(2_000_001) as f64 - 1e6) / 1e6;
    for (defs, list, dz) in cases {
        let (rule, poly) = poly_of(defs, list, 50).unwrap_or_else(|e| panic!("{defs}: {e}"));
        assert_eq!(poly.deg_z(), *dz, "{defs}");
        for _ in 0..50 {
            let (u, v, x, y) = (f(), f(), f(), f());
            let mut out = [C::new(0.0, 0.0)];
            rule.step.eval_batch(&[&[u], &[v], &[x], &[y]], &mut out);
            let got = poly.eval(C::new(u, v), C::new(x, y));
            assert!((got - out[0]).norm() <= 1e-12 * (1.0 + out[0].norm()), "{defs}: {got} と {}", out[0]);
            rule.start.eval_batch(&[&[0.0], &[0.0], &[x], &[y]], &mut out);
            let got = poly.eval_start(C::new(x, y));
            assert!((got - out[0]).norm() <= 1e-12 * (1.0 + out[0].norm()), "{defs}: 初項 {got} と {}", out[0]);
        }
    }
    // マンデルブロ集合の係数はちょうど: a_20 = 1、a_01 = 1（c = x + iy）
    let (_, m) = poly_of("z_(n+1)=z_(n)^2+x+i y", &[], 50).unwrap();
    assert!(m.a[2][0].is_one() && m.a[0][1].is_one() && m.a[1].iter().all(|q| q.is_zero()) && m.s.iter().all(|q| q.is_zero()));
    // 多項式でない規則: 共役・絶対値（burning ship）・指数関数・割り算・整数でない累乗・次数 17
    for defs in [
        "z_(n+1)=conj(z_(n))^2+x+i y",
        "z_(n+1)=(abs(Re(z_(n)))+i abs(Im(z_(n))))^2+x+i y",
        "z_(n+1)=exp(z_(n))+x+i y",
        "z_(n+1)=1/z_(n)+x+i y",
        "z_(n+1)=z_(n)^2.5+x+i y",
        "z_(n+1)=z_(n)^17+x+i y",
        "z_(n+1)=z_(n)^2+x",
    ] {
        let err = poly_of(defs, &[], 50).map(|_| ()).unwrap_err();
        // 実数の x だけを足す規則（最後の 1 つ）は、x = (c + c̄)/2 の c̄ が残るので多項式でない
        assert!(err.starts_with(NOT_POLYNOMIAL), "{defs}: {err}");
    }
}

/// 物差しの 1 つの場合の結果
struct Report {
    /// (a) と (b) で n が同じ画素の割合（%）
    same: f64,
    /// (b) の違う n の数
    distinct: usize,
    /// (a) の時間（ミリ秒。基準の軌道を含む）
    ms: f64,
    /// リベースを切った (a) の割合（%）
    same_norebase: f64,
    /// 1 画素のリベースの回数の最大
    max_rebases: u32,
    /// 違う画素の (a, b)
    diff: Vec<(Option<u32>, Option<u32>)>,
    /// (b) の精度（ビット）
    bits: usize,
    /// 指数を分けた数で計算したか
    ext: bool,
}

const GRID: usize = 32;

/// 32 × 32 画素（半画素ずらした格子。幅 = 高さ = m · 10^k）で、(a) 摂動法と (b) 全部の画素を高い精度で直接計算したもの（正解）を比べる。
/// (b) はビット数を 2 倍（4,096 まで）にしても全部の画素の n が変わらないことを確かめる。`force_ext` なら (a) をいつも指数を分けた数で
fn deep_report(poly: &PolyRule, re: &str, im: &str, wm: f64, we: i32, max_iter: u32, force_ext: bool) -> Report {
    let radius = 256.0;
    let (sm, se) = BigFloat::parse(&format!("{wm}e{we}"), 64).unwrap().to_fexp();
    let es: Vec<CExp> = (0..GRID * GRID)
        .map(|k| {
            let (i, j) = (k % GRID, k / GRID);
            let f = |i: usize| (i as f64 + 0.5) / GRID as f64 - 0.5;
            CExp::new(C::new(f(i) * sm, f(j) * sm), se)
        })
        .collect();
    // (a)
    let t0 = std::time::Instant::now();
    let mut deep = Deep::new(poly, re, im, wm, we, max_iter, radius).unwrap();
    deep.ext |= force_ext;
    let a: Vec<_> = es.iter().map(|e| deep.pixel(*e)).collect();
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    deep.rebase = false;
    let a0: Vec<_> = es.iter().map(|e| deep.pixel(*e).n).collect();
    // (b)
    let big = |s: &str| s.parse::<f64>().unwrap().abs();
    let bits = bits_for_width(wm, we, big(re).max(big(im)).max(1.0).log2());
    let direct = |bits: usize| -> Vec<Option<u32>> {
        let bp = BigPoly::new(poly, bits);
        let center = BigC::parse(re, im, bits).unwrap();
        let chunks: Vec<&[CExp]> = es.chunks(GRID * GRID / 8).collect();
        std::thread::scope(|s| {
            let hs: Vec<_> = chunks
                .iter()
                .map(|ch| {
                    let (bp, center) = (&bp, &center);
                    s.spawn(move || ch.iter().map(|e| direct_count(bp, &center.add(&e.to_big(bits)), max_iter, radius).0).collect::<Vec<_>>())
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    };
    // ビット数を 2 倍にしても全部の画素の n が変わらない所まで倍にする（ジュリア集合は z₁ = e² + c なので、log₂(1/幅) の 2 倍ほど要る）
    let mut bits = bits;
    let mut b = direct(bits);
    loop {
        let more = (2 * bits).min(graph_core::bigfloat::MAX_BITS);
        let b2 = direct(more);
        if b2 == b {
            break;
        }
        assert!(more > bits, "{re} + {im} i・幅 {wm}e{we}: (b) が {} ビットでも定まらない", graph_core::bigfloat::MAX_BITS);
        (bits, b) = (more, b2);
    }
    let mut distinct: Vec<_> = b.clone();
    distinct.sort();
    distinct.dedup();
    let n = (GRID * GRID) as f64;
    let same = a.iter().zip(&b).filter(|(x, y)| x.n == **y).count() as f64 / n * 100.0;
    let same_norebase = a0.iter().zip(&b).filter(|(x, y)| x == y).count() as f64 / n * 100.0;
    let diff = a.iter().zip(&b).filter(|(x, y)| x.n != **y).map(|(x, y)| (x.n, *y)).collect();
    Report { same, distinct: distinct.len(), ms, same_norebase, max_rebases: a.iter().map(|x| x.rebases).max().unwrap_or(0), diff, bits, ext: deep.ext }
}

fn print_report(name: &str, wm: f64, we: i32, r: &Report) {
    eprintln!(
        "| {name} | {wm}e{we} | {:.2}% | {:.2}% | {} | {:.0} ms | {} | {} | {} | {:?} |",
        r.same,
        r.same_norebase,
        r.distinct,
        r.ms,
        r.max_rebases,
        r.bits,
        if r.ext { "指数を分けた数" } else { "f64" },
        &r.diff[..r.diff.len().min(8)]
    );
}

const MANDEL_DEFS: &str = "z_(n+1)=z_(n)^2+x+i y";

/// -2 からの距離がおよそ $10^{le}$ の所で、周期 p の実軸の上のミニブロの中心（$f_c^{\,p}(0) = 0$ の実根）を `bits` ビットで探す
/// （$\log$ の格子で符号が変わる最初の所を二分法で詰める。−2 に一番近い根）
fn nucleus_near(p: u32, le: f64, bits: usize) -> BigFloat {
    let two = BigFloat::from_f64(-2.0, bits);
    let g = |d: &BigFloat| -> bool {
        let c = two.add(d);
        let mut z = BigFloat::zero(bits);
        for _ in 0..p {
            z = z.sqr().add(&c);
        }
        z.is_negative()
    };
    let at = |t: f64| BigFloat::parse(&format!("{}e{}", 10f64.powf(t - t.floor()), t.floor()), bits).unwrap();
    let steps = 400;
    let (lo, hi) = (le - 3.0, le + 3.0);
    let mut prev = at(lo);
    let mut gp = g(&prev);
    for k in 1..=steps {
        let d = at(lo + (hi - lo) * k as f64 / steps as f64);
        let gd = g(&d);
        if gd != gp {
            let (mut a, mut b) = (prev, d);
            let half = BigFloat::from_f64(0.5, bits);
            for _ in 0..bits {
                let m = a.add(&b).mul(&half);
                if g(&m) == gp {
                    a = m
                } else {
                    b = m
                }
            }
            return two.add(&a);
        }
        (prev, gp) = (d, gd);
    }
    panic!("周期 {p} のミニブロが見つからない");
}

/// 「ミニブロの脇」の中心: 周期 p の実軸の上のミニブロの中心から、虚部の向きに 0.4 幅ずらした点（幅 $10^{k}$）。
/// ミニブロ（大きさは −2 からの距離 d の 2 乗ほど）が画面の中にあり、基準の点はその中心から外れる。ミニブロに近い画素の軌道は、
/// 基準の軌道より 0 にずっと近づく（$\lvert z\rvert \ll \lvert Z_m\rvert$）ので、リベースが要る（切ると割合が下がる。グリッチ）
fn minibrot_side(p: u32, k: i32) -> (String, String) {
    let bits = (-(f64::from(k)) * 4.0) as usize + 128;
    // 中心は −2 + d、d ≈ 1.41 × 10⁻⁵ · 4^{-(p-10)}（大きさ ≈ d² ≈ 幅）
    let le = (1.41e-5f64).log10() - f64::from(p - 10) * 4f64.log10();
    let c = nucleus_near(p, le, bits);
    let digits = (-k) as usize + 20;
    let im = BigFloat::parse(&format!("0.4e{k}"), bits).unwrap();
    (c.to_decimal(digits), im.to_decimal(digits))
}

/// 物差しの場所（名前・規則・中心・幅の指数・(a) と (b) が同じ割合の下限・違う n の下限・リベースを切ると下がるか）
struct Place {
    name: &'static str,
    julia: bool,
    re: String,
    im: String,
    k: i32,
    want: f64,
    distinct: usize,
    glitch: bool,
}

fn places() -> Vec<Place> {
    let fixed = |name, julia, re: &str, im: &str, k, want, distinct| Place { name, julia, re: re.into(), im: im.into(), k, want, distinct, glitch: false };
    let side = |p, k, want| {
        let (re, im) = minibrot_side(p, k);
        Place { name: "ミニブロの脇", julia: false, re, im, k, want, distinct: 20, glitch: true }
    };
    vec![
        // ミシュレヴィッチ点 c = i（z は 0, i, −1+i, −i, −1+i, … と周期に入る）
        fixed("c = i", false, "0", "1", -10, 99.0, 20),
        fixed("c = i", false, "0", "1", -30, 99.0, 20),
        fixed("c = i", false, "0", "1", -100, 99.0, 20),
        fixed("c = i", false, "0", "1", -300, 98.0, 20),
        // 集合の左端 c = −2。32 × 32 画素では違う n が 7〜8 通りしか作れない（実軸の線の周りだけで、回数は −2 からの距離でほぼ決まる）
        fixed("c = −2", false, "-2", "0", -10, 99.0, 5),
        fixed("c = −2", false, "-2", "0", -30, 99.0, 5),
        fixed("c = −2", false, "-2", "0", -100, 99.0, 5),
        fixed("c = −2", false, "-2", "0", -300, 98.0, 5),
        side(10, -10, 99.0),
        side(27, -30, 99.0),
        side(85, -100, 99.0),
        side(251, -300, 98.0),
        // c = i のジュリア集合を z = 0 の近くで（z → z² で c = i の近くの形が 2 重に写るので、違う n は 18 通り）
        fixed("ジュリア c = i・z = 0", true, "0", "0", -30, 99.0, 15),
    ]
}

fn rules() -> (PolyRule, PolyRule) {
    let (_, mandel) = poly_of(MANDEL_DEFS, &[], 10_000).unwrap();
    let (_, julia) = poly_of("z_(n+1)=z_(n)^2+c\nz_0=x+i y", &[("c", C::new(0.0, 1.0))], 10_000).unwrap();
    (mandel, julia)
}

#[test]
fn perturbation_matches_direct() {
    let (mandel, julia) = rules();
    eprintln!("| 場所 | 幅 | 同じ割合 | リベースなし | 違う n の数 | (a) の時間 | リベースの最大 | (b) のビット | ずれの数 | 違う画素 (a, b) |");
    for pl in places() {
        let poly = if pl.julia { &julia } else { &mandel };
        let r = deep_report(poly, &pl.re, &pl.im, 1.0, pl.k, 10_000, false);
        print_report(pl.name, 1.0, pl.k, &r);
        assert!(r.distinct >= pl.distinct, "{}・幅 1e{}: 違う n が {} 通り", pl.name, pl.k, r.distinct);
        assert!(r.same >= pl.want, "{}・幅 1e{}: {:.2}%", pl.name, pl.k, r.same);
        // 違う画素は、(b) で回数が N に近いもの（脱出するかどうかの境目）だけ
        for (a, b) in &r.diff {
            assert!(a.unwrap_or(10_000) > 9_000 || b.unwrap_or(10_000) > 9_000, "{}・幅 1e{}: (a) {a:?}・(b) {b:?}", pl.name, pl.k);
        }
        // リベースが効いている: ミニブロの脇では、切ると割合が下がる（10^{-10} で 1 ポイントほど、10^{-30} より深いと 13〜30 ポイント）
        if pl.glitch {
            assert!(r.same_norebase < r.same, "{}・幅 1e{}: リベースなしでも {:.2}%", pl.name, pl.k, r.same_norebase);
        }
        // 指数を分けた数の道（幅 10^{-290} より細かい所で使う）を浅い所でも通し、f64 の道と同じ答えになる
        if !r.ext && pl.k <= -30 {
            let x = deep_report(poly, &pl.re, &pl.im, 1.0, pl.k, 10_000, true);
            print_report(&format!("{}（指数を分けた数）", pl.name), 1.0, pl.k, &x);
            assert!(x.same >= pl.want, "{}・幅 1e{}・指数を分けた数: {:.2}%", pl.name, pl.k, x.same);
        }
    }
}

/// (a) の時間（基準の軌道を含む、32 × 32 画素）がどれも 1 秒以内（ネイティブ。時間だけを測るので、ふだんは飛ばす）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（cargo test --release --features timing）")]
fn perturbation_is_fast() {
    let (mandel, julia) = rules();
    for pl in places() {
        let poly = if pl.julia { &julia } else { &mandel };
        let (sm, se) = BigFloat::parse(&format!("1e{}", pl.k), 64).unwrap().to_fexp();
        let t0 = std::time::Instant::now();
        let deep = Deep::new(poly, &pl.re, &pl.im, 1.0, pl.k, 10_000, 256.0).unwrap();
        let f = |i: usize| (i as f64 + 0.5) / GRID as f64 - 0.5;
        let escaped = (0..GRID * GRID).filter(|k| deep.pixel(CExp::new(C::new(f(k % GRID) * sm, f(k / GRID) * sm), se)).n.is_some()).count();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        eprintln!("{}・幅 1e{}: {ms:.0} ms（脱出 {escaped} 画素）", pl.name, pl.k);
        assert!(ms < 1000.0, "{}・幅 1e{}: {ms:.0} ms", pl.name, pl.k);
    }
}

/// 幅 10^{-300} より深い所（指数を分けた数の範囲を測る。重いので、ふだんは飛ばす: cargo test --profile fasttest --test deep_zoom -- --ignored deeper）。
/// 中心の精度の上限（K1 の 4,096 ビット = 幅 10^{-1213} ほど）は K4 で外したので、10^{-1500} も測る
#[test]
#[ignore = "重い測定（10^{-300} より深い所）"]
fn perturbation_deeper_than_300() {
    let (mandel, _) = rules();
    let mut cases: Vec<(&str, String, String, i32)> = vec![("c = i", "0".into(), "1".into(), -600), ("c = i", "0".into(), "1".into(), -1000), ("c = i", "0".into(), "1".into(), -1500)];
    let (re, im) = minibrot_side(500, -600);
    cases.push(("ミニブロの脇", re, im, -600));
    for (name, re, im, k) in cases {
        let r = deep_report(&mandel, &re, &im, 1.0, k, 10_000, false);
        print_report(name, 1.0, k, &r);
        assert!(r.same >= 98.0 && r.distinct >= 20, "{name}・幅 1e{k}");
    }
}

// ---- K3: 摂動法を GPU に（GPU で回す所は tools/gpu-k3 の test:gpu で確かめる。ここは計算エンジンが作る材料）----

use graph_core::perturb::{delta_coefs, delta_glsl, delta_poly, delta_shape, gpu_orbit, reference_orbit, DeltaShape, GPU_ORBIT_WIDTH, GPU_TEXELS, GPU_ZERO_EXP};

#[test]
fn delta_glsl_follows_shape_not_center() {
    let (mandel, julia) = rules();
    // マンデルブロ集合 z² + c: δ' = β₀ e + β₁ Z δ + β₂ δ²（β = 1, 2, 1）。初項のずれは無い
    let shape = delta_shape(&mandel);
    assert_eq!(shape, DeltaShape { terms: vec![(0, 1, vec![0]), (1, 0, vec![1]), (2, 0, vec![0])], start: vec![] });
    let bits = 200;
    let c1 = BigC::parse("0", "1", bits).unwrap();
    let c2 = BigC::parse("-1.7499", "0.00031", bits).unwrap();
    let (b1, s1) = delta_coefs(&mandel, &shape, &c1, bits);
    let (b2, _) = delta_coefs(&mandel, &shape, &c2, bits);
    assert_eq!(b1, vec![C::new(1.0, 0.0), C::new(2.0, 0.0), C::new(1.0, 0.0)]);
    assert_eq!(b1, b2, "係数は中心によらない（z² + c）");
    assert!(s1.is_empty());
    // GLSL は形だけで決まる（中心を動かしても作り直さない）。ふつうの数の道は |δ| ≥ 2^{-60}（δ² が f32 に残る）
    let g = delta_glsl(&shape);
    assert!(g.contains("vec2 fDelta(vec2 Z, vec2 d, vec2 e)") && g.contains("vec3 xDelta(vec3 Z, vec3 d, vec3 e)"), "{g}");
    assert!(g.contains("vec2 fDelta0(vec2 e)") && g.contains("vec3 xDelta0(vec3 e)"));
    assert!(g.contains("#define D_PLAIN_EXP -60.0"), "{g}");
    assert!(g.contains("uniform vec2 uBeta[3];") && !g.contains("uSigma"));
    // ジュリア集合 z² + i（z₀ = x + iy）: δ' = 2Zδ + δ²、δ₀ = e
    let js = delta_shape(&julia);
    assert_eq!(js, DeltaShape { terms: vec![(1, 0, vec![1]), (2, 0, vec![0])], start: vec![1] });
    let (jb, jsg) = delta_coefs(&julia, &js, &BigC::parse("0", "0", bits).unwrap(), bits);
    assert_eq!(jb, vec![C::new(2.0, 0.0), C::new(1.0, 0.0)]);
    assert_eq!(jsg, vec![C::new(1.0, 0.0)]);
    assert!(delta_glsl(&js).contains("uniform vec2 uSigma[1];"));
}

#[test]
fn delta_coefs_match_delta_poly() {
    // 中心によって係数が変わる規則（c² の項・z の 3 次・スライダーの係数）。0 でない β は K2 の delta_poly と同じ値
    let (_, poly) = poly_of("z_(n+1)=z_(n)^3+a z_(n) (x+i y)+(x+i y)^2", &[("a", C::new(0.5, -0.25))], 100).unwrap();
    let bits = 256;
    let center = BigC::parse("0.3", "-0.7", bits).unwrap();
    let shape = delta_shape(&poly);
    let (beta, _) = delta_coefs(&poly, &shape, &center, bits);
    let dp = delta_poly(&poly, &center, bits);
    let mut k = 0;
    for (p, q, is) in &shape.terms {
        let full = dp.terms.iter().find(|t| t.0 == *p && t.1 == *q).map(|t| t.2.clone()).unwrap_or_default();
        for &i in is {
            assert_eq!(beta[k], full.get(i as usize).copied().unwrap_or(C::new(0.0, 0.0)), "δ^{p} e^{q} の β_{i}");
            k += 1;
        }
        // 形に入っていない β は 0
        for (i, b) in full.iter().enumerate() {
            if !is.contains(&(i as u32)) {
                assert_eq!(*b, C::new(0.0, 0.0), "δ^{p} e^{q} の β_{i}");
            }
        }
    }
    assert_eq!(k, beta.len());
    // δ の最高次は 3 なので、ふつうの数の道は |δ| ≥ 2^{-40}
    assert!(delta_glsl(&shape).contains("#define D_PLAIN_EXP -40.0"));
}

#[test]
fn gpu_orbit_layout() {
    let (mandel, _) = rules();
    let bits = 128;
    let bp = BigPoly::new(&mandel, bits);
    let orbit = reference_orbit(&bp, &BigC::parse("0", "1", bits).unwrap(), 10, 256.0);
    let tex = gpu_orbit(&orbit);
    // 点ごとに RGBA の 3 texel、横 4096 の倍数に 0 で埋める
    assert_eq!(tex.len(), GPU_ORBIT_WIDTH * 4);
    for m in 0..orbit.z.len() {
        let t = &tex[m * GPU_TEXELS * 4..(m + 1) * GPU_TEXELS * 4];
        let (z, d) = (orbit.z[m], orbit.d[m]);
        assert_eq!(&t[0..4], &[z.re as f32, z.im as f32, d.re as f32, d.im as f32]);
        // 仮数 × 2^指数 が同じ値（0 は仮数 0・指数 GPU_ZERO_EXP）
        let back = |mr: f32, mi: f32, e: f32| {
            if e == GPU_ZERO_EXP {
                C::new(0.0, 0.0)
            } else {
                C::new(f64::from(mr), f64::from(mi)) * 2f64.powi(e as i32)
            }
        };
        assert_eq!(back(t[4], t[5], t[8]), C::new(z.re as f32 as f64, z.im as f32 as f64), "Z_{m}");
        assert_eq!(back(t[6], t[7], t[9]), C::new(d.re as f32 as f64, d.im as f32 as f64), "Z_{m} − Z_0");
        for v in [t[4], t[5], t[6], t[7]] {
            assert!(v.abs() < 2.0);
        }
    }
    // f64 の下に落ちる小ささも、指数を分けた数なら 0 にならない（実部がちょうど 0 の数で、虚部の指数を 0 に引き上げない）
    let tiny = BigC::parse("0", "1e-400", 1400).unwrap();
    let x = CExp::of_big(&tiny);
    assert_eq!(x.m.re, 0.0);
    assert!((x.log2() - (-400.0 * std::f64::consts::LOG2_10)).abs() < 1e-6, "{x:?}");
    let x = CExp::of_big(&BigC::parse("3e-500", "0", 2000).unwrap());
    assert!((x.log2() - (3f64.log2() - 500.0 * std::f64::consts::LOG2_10)).abs() < 1e-6, "{x:?}");
}

/// 2D 表示で `@escape(z_0, 200)` を深い拡大で描き、GPU の材料を頼む
fn deep_gpu_plot(local: [f64; 4]) -> graph_core::MeshResult {
    graph_core::deep_view("-0.75", "0.1", -13);
    graph_core::deep_auto_iter(false); // K1〜K3 の比べ方は N = 200 のまま（K4 の D9 で増やさない）
    graph_core::deep_gpu(true);
    escape_plot(local)
}

#[test]
fn deep_view_returns_gpu_material() {
    let local = [-1.5, 1.5, -1.0, 1.0];
    let mut m = deep_gpu_plot(local);
    // 予備の画像は作らず、基準の軌道と差の式を返す
    assert!(m.fractal_raster_info().is_empty());
    let info = m.fractal_deep_info();
    assert_eq!(info.len(), 7, "{info:?}");
    let len = info[0] as usize;
    assert!(len >= 2 && len <= 201, "{len}");
    // 10^{-13} = s_m · 2^{s_e}
    assert!((info[2] * 2f64.powi(info[3] as i32) / 1e-13 - 1.0).abs() < 1e-12, "{info:?}");
    assert_eq!((info[4], info[5]), (3.0, 0.0));
    assert_eq!(m.fractal_deep_coefs(), vec![1.0, 0.0, 2.0, 0.0, 1.0, 0.0]);
    assert!(m.fractal_deep_glsl().contains("fDelta"));
    let orbit = m.take_fractal_orbit();
    assert_eq!(orbit.len() % (GPU_ORBIT_WIDTH * 4), 0);
    assert!(orbit.len() >= len * GPU_TEXELS * 4);
    // 頼まなければ K2 の CPU の予備の画像（その 1 回だけ）
    graph_core::deep_view("-0.75", "0.1", -13);
    graph_core::deep_auto_iter(false); // K1〜K3 の比べ方は N = 200 のまま（K4 の D9 で増やさない）
    let m = escape_plot(local);
    assert!(m.fractal_deep_info().is_empty());
    assert_eq!(&m.fractal_raster_info()[2..], &local);
    // 深い拡大でなければ、頼んでも何もしない
    graph_core::deep_gpu(true);
    let m = escape_plot([-2.5, 1.0, -1.25, 1.25]);
    assert!(m.fractal_deep_info().is_empty() && m.fractal_raster_info().is_empty());
    // 多項式でない規則は、頼んでも予備の画像と説明
    graph_core::definitions("z_(n+1)=conj(z_(n))^2+x+i y");
    graph_core::deep_view("-0.75", "0.1", -13);
    graph_core::deep_auto_iter(false); // K1〜K3 の比べ方は N = 200 のまま（K4 の D9 で増やさない）
    graph_core::deep_gpu(true);
    let m = graph_core::plot(
        "@escape(z_0, 200)", &[local[0], local[1], local[2], local[3], -2.0, 2.0], 80, 24, "t", &[0.0, 5.0], "z0", &[0.0, 0.0], "", 3, &[0, 1, 2],
        &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(m.fractal_deep_info().is_empty());
    assert_eq!(&m.fractal_raster_info()[2..], &local);
    assert!(m.kind().contains(NOT_POLYNOMIAL), "{}", m.kind());
}

// ---- K4: 深い拡大の画面（回数を深さに合わせて増やす・深さと回数の上限を外す）----

use graph_core::perturb::{deep_iterations, reference_orbit_upto, ORBIT_MAX_POINTS};

#[test]
fn deep_iterations_follow_width() {
    // D9: max(N, ⌈64(1 + log₂(3/幅))⌉)。幅は f64 の範囲を超えてよい（仮数 × 10^指数）
    assert_eq!(deep_iterations(200, 1.0, -30), 6544);
    assert_eq!(deep_iterations(200, 1.0, -100), 21426);
    assert_eq!(deep_iterations(200, 1.0, -1500), 319_071);
    assert_eq!(deep_iterations(200, 3.0, 0), 200, "幅 3 なら 64 回で、N の方が多い");
    assert_eq!(deep_iterations(1, 3.0, 0), 64);
    assert_eq!(deep_iterations(50_000, 1.0, -100), 50_000, "N の方が多ければ N のまま");
    assert_eq!(deep_iterations(7, f64::NAN, -10), 7);
    assert_eq!(deep_iterations(7, 1.0, i32::MIN), u32::MAX, "u32 に収まる所まで");
}

#[test]
fn deep_view_raises_iterations() {
    // plot: 深い拡大では fractal_info の回数（画面の GPU のループ・色）が深さに合わせて増える（既定オン）。切れば式の N のまま
    let local = [-1.5, 1.5, -1.0, 1.0];
    graph_core::deep_view("0", "1", -50);
    graph_core::deep_gpu(true);
    let m = escape_plot(local);
    assert_eq!(m.fractal_info()[1], f64::from(deep_iterations(200, 3.0, -50)));
    assert_eq!(m.fractal_info()[1], 10_695.0);
    graph_core::deep_view("0", "1", -50);
    graph_core::deep_gpu(true);
    graph_core::deep_auto_iter(false);
    let m = escape_plot(local);
    assert_eq!(m.fractal_info()[1], 200.0);
    // その 1 回だけ効く（次はまたオン）
    graph_core::deep_view("0", "1", -50);
    let m = escape_plot(local);
    assert_eq!(m.fractal_info()[1], 10_695.0);
    // 深い拡大でなければ増やさない
    let m = escape_plot([-2.5, 1.0, -1.25, 1.25]);
    assert_eq!(m.fractal_info()[1], 200.0);
}

#[test]
fn deep_view_beyond_old_limits() {
    // K1 の中心の精度の上限 4,096 ビット（幅 10^{-1213} ほど）と画面の 10^{-300} を外した: 10^{-1500} の中心も読めて、GPU の材料が作れる
    let (mandel, _) = rules();
    let deep = Deep::new(&mandel, "0", "1", 1.0, -1500, 200, 256.0).unwrap();
    assert!(deep.bits > 4096 + 64, "{}", deep.bits);
    assert_eq!(deep.bits, bits_for_width(1.0, -1500, 0.0));
    // 中心の文字列（1,500 桁を超える）を動かせる
    let re = format!("-0.{}", "7436438870371587".repeat(100));
    let (a, b) = move_center(&re, "0.1318", 1.0, -1500, 0.25, 0.0).unwrap();
    assert!(a.len() > 1500 && b.starts_with("0.1318"), "{} 桁", a.len());
    // plot: 幅 3 × 10^{-1500}・N = 200（増やさない）で、10^{-1500} を指数を分けた形で返す
    graph_core::deep_view("0", "1", -1500);
    graph_core::deep_gpu(true);
    graph_core::deep_auto_iter(false);
    let m = escape_plot([-1.5, 1.5, -1.0, 1.0]);
    let info = m.fractal_deep_info();
    assert_eq!(info.len(), 7, "{info:?}");
    let log2 = info[2].log2() + info[3];
    assert!((log2 - (-1500.0 * std::f64::consts::LOG2_10)).abs() < 1e-9, "{info:?}");
    // c = i の軌道は 0, i, −1 + i, −i, −1 + i, … で脱出しない（201 点）
    assert_eq!((info[0], info[1]), (201.0, 0.0));
}

#[test]
fn cut_orbit_counts_until_the_end() {
    // 回数が大きく基準の点が脱出しないとき、基準の軌道は ORBIT_MAX_POINTS 点で打ち切る。打ち切った軌道の終わりではリベースできない
    // （z = Z_m + δ を f64 で足すと 10^{-30} の δ が消える）ので、終わりに来た画素は脱出しない点にする。そこまでに脱出した画素の回数は変わらない
    assert_eq!(ORBIT_MAX_POINTS, 1 << 21);
    let (mandel, _) = rules();
    let full = Deep::new(&mandel, "0", "1", 1.0, -30, 10_000, 256.0).unwrap();
    assert!(!full.orbit.cut && !full.orbit.escaped && full.orbit.z.len() == 10_001);
    let ns: Vec<Option<u32>> = (0..24 * 24)
        .map(|k| full.pixel(CExp::new(C::new(((k % 24) as f64 + 0.5) / 24.0 - 0.5, ((k / 24) as f64 + 0.5) / 24.0 - 0.5), -100)).n)
        .collect();
    let longest = ns.iter().flatten().max().copied().unwrap();
    assert!(ns.iter().flatten().count() > 400 && longest > 60, "{longest}");
    // 回数の途中で打ち切る（cut）
    let shortest = ns.iter().flatten().min().copied().unwrap();
    let points = ((shortest + longest) / 2) as usize;
    let cut = reference_orbit_upto(&BigPoly::new(&mandel, full.bits), &full.center, 10_000, 256.0, points);
    assert_eq!(cut.z.len(), points);
    assert!(cut.cut && !cut.escaped);
    let short = Deep { orbit: cut, ..Deep::new(&mandel, "0", "1", 1.0, -30, 10_000, 256.0).unwrap() };
    let mut kept = 0;
    for (k, want) in ns.iter().enumerate() {
        let got = short.pixel(CExp::new(C::new(((k % 24) as f64 + 0.5) / 24.0 - 0.5, ((k / 24) as f64 + 0.5) / 24.0 - 0.5), -100)).n;
        match want {
            // 軌道の終わりより前に脱出した画素は同じ回数（リベースで m が 0 に戻った画素は、終わりより後でも続く）
            Some(n) if (*n as usize) < points => {
                assert_eq!(got, Some(*n), "画素 {k}");
                kept += 1;
            }
            // 後に脱出する画素は、同じ回数か、脱出しない点
            Some(n) => assert!(got.is_none() || got == Some(*n), "画素 {k}: {got:?}"),
            None => assert_eq!(got, None),
        }
    }
    assert!(kept > 50, "{kept}（{shortest}〜{longest} 回）");
    // 打ち切らなければ cut は立たない（ちょうど N + 1 点）
    let exact = reference_orbit_upto(&BigPoly::new(&mandel, full.bits), &full.center, 99, 256.0, 100);
    assert!(!exact.cut && exact.z.len() == 100);
}
