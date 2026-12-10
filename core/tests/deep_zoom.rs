//! 深い拡大の物差し（文書 3 docs/plan-fractal-hyperbolic.md の K1。K2 の摂動法の物差しもここに足す）。
//!
//! K1: 高い精度の数（`core/src/bigfloat.rs`。dashu-float の `FBig` を包む）の四則が、正確な値を精度のビット数に
//! 「0 に向かって切り捨て」たものと最後のビットまで一致すること（正解は、このテストの中で整数（`IBig`）の正確な和・積を作り、
//! 自分で切り捨てたもの）。10 進の文字列との往復。中心を動かす `deep_move`。深い拡大の表示で描く `plot`（f64 の予備の画像）。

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
fn deep_view_draws_with_f64_image() {
    use graph_core::fractal::{degree, escape_raster, escape_rule_of_line};
    // ふつうの表示範囲: GPU の GLSL だけ（予備の画像なし）
    let m = escape_plot([-2.5, 1.0, -1.25, 1.25]);
    assert!(!m.fractal_glsl().is_empty() && m.fractal_raster_info().is_empty());
    assert!(m.fractal_julia());
    // 深い拡大: 画面の座標は「中心 (−0.75, 0.1) からのずれ ÷ 10⁻¹³」。f64 の予備の画像で描き、範囲は画面の座標のまま。
    // GLSL は残す（画面は予備の画像を塗る）。ジュリア集合の小窓は出さない
    graph_core::deep_view("-0.75", "0.1", -13);
    let local = [-1.5, 1.5, -1.0, 1.0];
    let mut m = escape_plot(local);
    assert!(!m.fractal_glsl().is_empty());
    assert!(!m.fractal_julia());
    let info = m.fractal_raster_info();
    assert_eq!(&info[2..], &local);
    let (w, h) = (info[0] as usize, info[1] as usize);
    let nu = m.take_fractal_raster();
    // 画素の値は、絶対の座標の範囲で作った基準の実装の画像と同じ
    let mut p = graph_core::eval::Params::new();
    p.insert("z0".into(), num_complex::Complex64::new(0.0, 0.0));
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(MANDELBROT, &p));
    let rule = escape_rule_of_line("@escape(z_0, 200)", &p).unwrap();
    let abs = [-0.75 - 1.5e-13, -0.75 + 1.5e-13, 0.1 - 1e-13, 0.1 + 1e-13];
    let want = escape_raster(&rule, abs, w, h, 200, 256.0, degree(&rule.step));
    assert_eq!(nu, want.nu);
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
