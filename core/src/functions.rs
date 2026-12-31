//! 組み込み関数の一覧と、その複素数での計算。
//!
//! 新しい関数を足すときは:
//!   1. `Func` に名前を追加
//!   2. `TABLE` に「関数・入力で使える名前・引数の個数」を1行追加
//!   3. `call()` に計算を書く（引数の個数で意味が変わる関数は、個数ごとに書く）
//!   4. 必要なら `special/` に実装を書く

use crate::special as sp;
use num_complex::Complex64 as C;

thread_local! {
    /// 定数の式を計算している間か（0 の偏角を値なしにする）
    static NO_ANGLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 定数の式の計算 `f` の間、0 の偏角 $\arg0$ を値なし（NaN）にする。図の格子の計算では、原点の 1 点だけ 0 のまま
/// （NaN にすると、原点に触る三角形が全部消えて、面に穴の輪ができる）
pub(crate) fn as_constant<T>(f: impl FnOnce() -> T) -> T {
    let before = NO_ANGLE.with(|n| n.replace(true));
    let out = f();
    NO_ANGLE.with(|n| n.set(before));
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Func {
    // 初等関数
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
    Exp,
    Ln,
    Log10,
    Sqrt,
    /// n 乗根 `surd(x, n)`（LaTeX の `\sqrt[n]{x}`。#165）。n が奇数の整数で x が実数なら実数の根（surd(−8, 3) = −2）、
    /// それ以外は主値 x^(1/n)（[`surd`]）。i を書いた行では、解析の段で主値の累乗 x^(1/n) に置き換える（parser.rs）
    Surd,
    /// 実数の立方根 `cbrt(x)`。解析の段で `surd(x, 3)` に置き換えるので、構文木には残らない
    Cbrt,
    Abs,
    Sinc,
    // 整数・丸め
    Floor,
    Ceil,
    Round,
    Sign,
    /// ヘヴィサイドの階段関数 `heaviside(x)`（LaTeX は `\operatorname{H}(x)`）。x < 0 で 0、x > 0 で 1、$H(0) = \frac12$
    /// （SymPy・MATLAB と同じ。$\frac{1 + \operatorname{sign} x}{2}$）。今の道では `sign` に直して計算する（`eval.rs` の `emit`）
    Heaviside,
    /// ディラックのデルタ関数 `dirac(x)`（LaTeX は `\delta(x)`）。普通の関数としての値は無いので、今の道では x ≠ 0 で 0、
    /// x = 0 で NaN（描かない）。重さ 1 は厳密値の道（ラプラス変換・積分）でだけ意味を持つ
    Dirac,
    Mod,
    Min,
    Max,
    // 組合せ
    NCr,
    NPr,
    Pochhammer,
    // 複素数用
    Re,
    Im,
    Conj,
    Arg,
    // ガンマ関数の仲間
    Gamma,
    LogGamma,
    GammaRegP,
    GammaRegQ,
    Beta,
    /// 最大公約数・最小公倍数（引数は四捨五入した整数。計画 M13）
    Gcd,
    Lcm,
    /// オイラーの φ 関数・合同式の逆元・第 2 種スターリング数・素数判定（文書 8 の DM0。引数は整数のときだけ値、ほかは NaN）
    Totient,
    ModInv,
    Stirling2,
    /// 第 1 種スターリング数 $\left[{n\atop k}\right]$（符号なし。$n$ 個の、巡回 $k$ 個の置換の数）
    Stirling1,
    IsPrime,
    /// メビウスの μ・フォン・マンゴルトの Λ・約数の k 乗の和 `divisorSigma(k, n)`・異なる素因数の個数・重複を込めた素因数の個数（文書 36 の RG3。
    /// 引数は正の整数のときだけ値、ほかは NaN。[`crate::arith`]）
    Moebius,
    Mangoldt,
    DivisorSigma,
    PrimeOmega,
    PrimeBigOmega,
    /// x 以下の素数の個数 `primepi(x)`（実数の階段。x は 10¹² まで）
    PrimePi,
    /// カントール関数 `cantor(x)`・真ん中の抜き方を変えた `cantor(x, r)`（残す割合 $0<r\le\frac12$。ふつうは 1/3。文書 41 の CG1。[`crate::selfsimilar`]）
    Cantor,
    /// ルジャンドルの記号 `legendreSymbol(a, p)`（p は奇素数）・ヤコビの記号 `jacobiSymbol(a, n)`（n は正の奇数）
    LegendreSymbol,
    JacobiSymbol,
    BetaReg,
    Digamma,
    Polygamma,
    // ゼータ関数の仲間
    Zeta,
    Polylog,
    Eta,
    // 誤差関数の仲間
    Erf,
    Erfc,
    Erfi,
    Dawson,
    FresnelS,
    FresnelC,
    // 指数積分の仲間
    Ei,
    ExpIntE,
    LogInt,
    SinInt,
    CosInt,
    SinhInt,
    CoshInt,
    // ベッセル関数の仲間
    BesselJ,
    BesselY,
    BesselI,
    BesselK,
    HankelH1,
    HankelH2,
    SphericalJ,
    SphericalY,
    AiryAi,
    AiryBi,
    AiryAiPrime,
    AiryBiPrime,
    // 直交多項式
    LegendreP,
    HermiteH,
    LaguerreL,
    ChebyshevT,
    ChebyshevU,
    GegenbauerC,
    JacobiP,
    SphericalHarmonicY,
    // 超幾何関数
    Hyp0F1,
    Hyp1F1,
    Hyp2F1,
    HypU,
    // 楕円積分・楕円関数
    EllipticK,
    EllipticE,
    EllipticF,
    EllipticPi,
    JacobiSN,
    JacobiCN,
    JacobiDN,
    /// ワイエルシュトラスの $\wp(z)$・$\wp'(z)$。引数は $z,\omega_1,\tau=\omega_2/\omega_1$（`complex_rows/elliptic.rs` が作る。利用者は `\wp` と書く）
    WeierstrassP,
    WeierstrassPPrime,
    // その他
    LambertW,
    /// 場合分け（計画 `docs/plan-math-notation.md` の M2）。利用者は名前で呼べない（`@cases` を展開して作る）。
    /// 引数は、場合ごとに [条件の数 k, 厳密な条件の印（ビット）, 余裕 m₁, …, m_k, 値] を並べたもの。
    /// 余裕 m は 0 以上（厳密な条件は 0 より大きい）なら成り立つ。条件が全部成り立つ最初の場合の値を返す（[`piece_index`]）
    Piece,
    /// 値 v と余裕 m の 2 つの引数で、m ≥ 0 なら v、そうでなければ NaN（利用者は名前で呼べない）。
    /// 変数の端の積分の、誤差の見積もりが大きい点を描かないのに使う（計画 stage2b の 2.5）。
    /// 場合分けと違って、値が飛ぶ所としては扱わない（描く途中で段差を探さない）。微分は v だけを微分する
    Guard,
    /// 番号で引く乱数（文書 25 の FV1。種・名前・番号・標本の番号から直に決まる値。中身と引数は [`crate::views::random`]）。
    /// 利用者は名前で呼べない（乱数の名前 `X_(k)` を展開して作る）。GPU では描かず、CPU で計算する
    RandAt,
    /// 値としての ∧・∨・⊕・¬・⇒（文書 32 の BA1。0・1 のほかの数では値なし）。利用者は名前で呼べない（`x∧y` を
    /// [`crate::value_logic`] が書き直して作る）
    BAnd,
    BOr,
    BXor,
    BNot,
    BImp,
    /// 行列の特異値・スペクトル半径（文書 30 の DF4。引数は求める値の番号・大きさ・成分。中身は [`crate::views::subspaces::values`]）。
    /// 利用者は名前で呼べない（$\sigma_{\min}(M)$ などを展開して作る）。GPU では描かず、CPU で計算する
    MatVal,
    /// 置換の計算 `@permute(何, n, σ, b)`（文書 35 の DT1。中身は [`crate::permutation`]）。利用者は名前で呼べない
    /// （$\sigma(i)$・$\operatorname{sgn}(\sigma)$ を書き直して作る）。GPU では描かず、CPU で計算する
    Perm,
    /// 条件で決めた整数の値 `@condint(番号, 引数…)`（文書 36 の RG5。中身は [`crate::implicit_maps::whole`]）。利用者は名前で呼べない。
    /// GPU では描かず、CPU で計算する
    CondInt,
}

/// 場合分け [`Func::Piece`] の引数（`n` 個。`get(i)` は i 番目の引数の実部）のうち、選ばれた値の番号。どの場合も成り立たなければ None
pub fn piece_index(n: usize, get: impl Fn(usize) -> f64) -> Option<usize> {
    let mut pos = 0;
    while pos + 2 < n {
        let k = get(pos) as usize;
        let strict = get(pos + 1) as u64;
        let value = pos + 2 + k;
        if value >= n {
            return None;
        }
        let ok = (0..k).all(|j| {
            let m = get(pos + 2 + j);
            if strict >> j & 1 == 1 { m > 0.0 } else { m >= 0.0 }
        });
        if ok {
            return Some(value);
        }
        pos = value + 1;
    }
    None
}

/// 関数・入力で使える名前（最初のものが代表名）・使える引数の個数。
/// ISO・仏・露の長い別名（cosec・arsinh・argsh など）は、文字で打った式でも読む（文書 21 の RD1・D4）。
/// sech・csch・coth とその逆関数は表に無く、読むときに 1/cosh(x)・arcosh(1/x) などに書き換える（`parser.rs` の `RECIPROCAL_NAMES`）
const TABLE: &[(Func, &[&str], &[usize])] = &[
    (Func::Sin, &["sin"], &[1]),
    (Func::Cos, &["cos"], &[1]),
    (Func::Tan, &["tan"], &[1]),
    (Func::Sec, &["sec"], &[1]),
    (Func::Csc, &["csc", "cosec"], &[1]),
    (Func::Cot, &["cot"], &[1]),
    (Func::Asin, &["arcsin", "asin"], &[1]),
    (Func::Acos, &["arccos", "acos"], &[1]),
    (Func::Atan, &["arctan", "atan"], &[1]),
    (Func::Sinh, &["sinh"], &[1]),
    (Func::Cosh, &["cosh"], &[1]),
    (Func::Tanh, &["tanh"], &[1]),
    (Func::Asinh, &["arcsinh", "asinh", "arsinh", "argsh"], &[1]),
    (Func::Acosh, &["arccosh", "acosh", "arcosh", "argch"], &[1]),
    (Func::Atanh, &["arctanh", "atanh", "artanh", "argth"], &[1]),
    (Func::Exp, &["exp"], &[1]),
    (Func::Ln, &["ln"], &[1]),
    (Func::Log10, &["log"], &[1]),
    (Func::Sqrt, &["sqrt"], &[1]),
    (Func::Surd, &["surd"], &[2]),
    (Func::Cbrt, &["cbrt"], &[1]),
    (Func::Abs, &["abs"], &[1]),
    (Func::Sinc, &["sinc"], &[1]),
    (Func::Floor, &["floor"], &[1]),
    (Func::Ceil, &["ceil"], &[1]),
    (Func::Round, &["round"], &[1]),
    (Func::Sign, &["sign"], &[1]),
    (Func::Heaviside, &["heaviside", "unitstep"], &[1]),
    (Func::Dirac, &["dirac", "diracdelta"], &[1]),
    (Func::Mod, &["mod"], &[2]),
    (Func::Min, &["min"], &[2]),
    (Func::Max, &["max"], &[2]),
    (Func::NCr, &["nCr", "binomial"], &[2]),
    (Func::NPr, &["nPr"], &[2]),
    (Func::Pochhammer, &["pochhammer"], &[2]),
    (Func::Re, &["Re"], &[1]),
    (Func::Im, &["Im"], &[1]),
    (Func::Conj, &["conj"], &[1]),
    (Func::Arg, &["arg"], &[1]),
    (Func::Gamma, &["gamma", "Γ"], &[1, 2]),
    (Func::LogGamma, &["loggamma", "lngamma"], &[1]),
    (Func::GammaRegP, &["gammaP"], &[2]),
    (Func::GammaRegQ, &["gammaQ"], &[2]),
    (Func::Beta, &["beta"], &[2, 3]),
    (Func::Gcd, &["gcd"], &[2]),
    (Func::Lcm, &["lcm"], &[2]),
    (Func::Totient, &["totient", "eulerphi"], &[1]),
    (Func::ModInv, &["modinv"], &[2]),
    (Func::Stirling2, &["stirling"], &[2]),
    (Func::Stirling1, &["stirlingFirst"], &[2]),
    (Func::IsPrime, &["isprime"], &[1]),
    (Func::Moebius, &["moebius", "mobius"], &[1]),
    (Func::Mangoldt, &["mangoldt"], &[1]),
    (Func::DivisorSigma, &["divisorSigma"], &[2]),
    (Func::PrimeOmega, &["primeomega"], &[1]),
    (Func::PrimeBigOmega, &["primebigomega"], &[1]),
    (Func::PrimePi, &["primepi"], &[1]),
    (Func::Cantor, &["cantor"], &[1, 2]),
    (Func::LegendreSymbol, &["legendreSymbol"], &[2]),
    (Func::JacobiSymbol, &["jacobiSymbol"], &[2]),
    (Func::BetaReg, &["betaRegularized"], &[3]),
    (Func::Digamma, &["digamma", "psi", "ψ"], &[1]),
    (Func::Polygamma, &["polygamma"], &[2]),
    (Func::Zeta, &["zeta", "ζ"], &[1, 2]),
    (Func::Polylog, &["polylog", "Li"], &[2]),
    (Func::Eta, &["dirichletEta"], &[1]),
    (Func::Erf, &["erf"], &[1]),
    (Func::Erfc, &["erfc"], &[1]),
    (Func::Erfi, &["erfi"], &[1]),
    (Func::Dawson, &["dawson"], &[1]),
    (Func::FresnelS, &["fresnelS"], &[1]),
    (Func::FresnelC, &["fresnelC"], &[1]),
    (Func::Ei, &["Ei", "expIntegralEi"], &[1]),
    (Func::ExpIntE, &["En", "expIntegralE"], &[2]),
    (Func::LogInt, &["li", "logIntegral"], &[1]),
    (Func::SinInt, &["Si", "sinIntegral"], &[1]),
    (Func::CosInt, &["Ci", "cosIntegral"], &[1]),
    (Func::SinhInt, &["Shi", "sinhIntegral"], &[1]),
    (Func::CoshInt, &["Chi", "coshIntegral"], &[1]),
    (Func::BesselJ, &["besselJ"], &[2]),
    (Func::BesselY, &["besselY"], &[2]),
    (Func::BesselI, &["besselI"], &[2]),
    (Func::BesselK, &["besselK"], &[2]),
    (Func::HankelH1, &["hankelH1"], &[2]),
    (Func::HankelH2, &["hankelH2"], &[2]),
    (Func::SphericalJ, &["sphericalJ", "sphericalBesselJ"], &[2]),
    (Func::SphericalY, &["sphericalY", "sphericalBesselY"], &[2]),
    (Func::AiryAi, &["airyAi"], &[1]),
    (Func::AiryBi, &["airyBi"], &[1]),
    (Func::AiryAiPrime, &["airyAiPrime"], &[1]),
    (Func::AiryBiPrime, &["airyBiPrime"], &[1]),
    (Func::LegendreP, &["legendreP"], &[2, 3]),
    (Func::HermiteH, &["hermiteH"], &[2]),
    (Func::LaguerreL, &["laguerreL"], &[2, 3]),
    (Func::ChebyshevT, &["chebyshevT"], &[2]),
    (Func::ChebyshevU, &["chebyshevU"], &[2]),
    (Func::GegenbauerC, &["gegenbauerC"], &[3]),
    (Func::JacobiP, &["jacobiP"], &[4]),
    (Func::SphericalHarmonicY, &["sphericalHarmonicY"], &[4]),
    (Func::Hyp0F1, &["hyp0F1"], &[2]),
    (Func::Hyp1F1, &["hyp1F1"], &[3]),
    (Func::Hyp2F1, &["hyp2F1"], &[4]),
    (Func::HypU, &["hypU"], &[3]),
    (Func::EllipticK, &["ellipticK"], &[1]),
    (Func::EllipticE, &["ellipticE"], &[1, 2]),
    (Func::EllipticF, &["ellipticF"], &[2]),
    (Func::EllipticPi, &["ellipticPi"], &[2, 3]),
    (Func::JacobiSN, &["jacobiSN"], &[2]),
    (Func::JacobiCN, &["jacobiCN"], &[2]),
    (Func::JacobiDN, &["jacobiDN"], &[2]),
    (Func::WeierstrassP, &["wpǀ0"], &[3]),
    (Func::WeierstrassPPrime, &["wpǀ1"], &[3]),
    (Func::LambertW, &["lambertW", "productLog"], &[1, 2]),
    (Func::Piece, &[], &[]),
    (Func::Guard, &[], &[2]),
    (Func::RandAt, &[], &[]),
    (Func::MatVal, &[], &[]),
    (Func::Perm, &[], &[4]),
    (Func::CondInt, &[], &[]),
    (Func::BAnd, &[], &[2]),
    (Func::BOr, &[], &[2]),
    (Func::BXor, &[], &[2]),
    (Func::BNot, &[], &[1]),
    (Func::BImp, &[], &[2]),
];

/// 実数の点なのに、複素数の計算の 0·∞ で値が消えたら、実数の関数の値（cosh 1000 = ∞）
fn real_if_lost(v: C, x: C, f: fn(f64) -> f64) -> C {
    if v.is_nan() && x.im == 0.0 { C::new(f(x.re), 0.0) } else { v }
}

impl Func {
    /// すべての関数
    pub fn all() -> impl Iterator<Item = Func> {
        TABLE.iter().map(|(f, _, _)| *f)
    }

    fn entry(self) -> &'static (Func, &'static [&'static str], &'static [usize]) {
        TABLE.iter().find(|(f, _, _)| *f == self).expect("TABLE に無い関数")
    }

    /// 入力で使える名前（最初のものが代表名）
    pub fn names(self) -> &'static [&'static str] {
        self.entry().1
    }

    /// 使える引数の個数（例: gamma は 1 個なら Γ(z)、2 個なら上側不完全ガンマ関数 Γ(a, z)）
    pub fn arities(self) -> &'static [usize] {
        self.entry().2
    }

    /// 1引数で計算する（よく使うので専用にしてある）
    pub fn eval1(self, z: C) -> C {
        self.call(&[z])
    }

    /// 2引数で計算する
    pub fn eval2(self, a: C, b: C) -> C {
        self.call(&[a, b])
    }

    /// 引数 `x` で計算する。引数の個数は `arities()` のどれかであること
    #[inline]
    pub fn call(self, x: &[C]) -> C {
        // 虚部の −0 は +0 にそろえる。符号を変える（-4 = −(4 + 0i) = −4 − 0i）・負の数で割ると虚部が −0 になり、
        // 負の実数の上に切れ目のある関数（sqrt・ln・arg・逆三角関数など）が切れ目の下側の値を返していた
        // （sqrt(-4) が −2i、arg(-1) が −π）。数学の約束（Wolfram|Alpha なども）では上側の値
        if x.iter().any(|z| z.im == 0.0 && z.im.is_sign_negative()) {
            let mut y = [C::new(0.0, 0.0); 8];
            if x.len() <= y.len() {
                for (d, z) in y.iter_mut().zip(x) {
                    *d = C::new(z.re, z.im + 0.0);
                }
                return self.call_raw(&y[..x.len()]);
            }
            let y: Vec<C> = x.iter().map(|z| C::new(z.re, z.im + 0.0)).collect();
            return self.call_raw(&y);
        }
        self.call_raw(x)
    }

    fn call_raw(self, x: &[C]) -> C {
        let nan = C::new(f64::NAN, f64::NAN);
        let r = |v: f64| C::new(v, 0.0);
        match (self, x.len()) {
            (Func::Sin, 1) => x[0].sin(),
            (Func::Cos, 1) => x[0].cos(),
            (Func::Tan, 1) => x[0].tan(),
            (Func::Sec, 1) => 1.0 / x[0].cos(),
            (Func::Csc, 1) => 1.0 / x[0].sin(),
            (Func::Cot, 1) => x[0].cos() / x[0].sin(),
            (Func::Asin, 1) => x[0].asin(),
            (Func::Acos, 1) => x[0].acos(),
            (Func::Atan, 1) => x[0].atan(),
            (Func::Sinh, 1) => real_if_lost(x[0].sinh(), x[0], f64::sinh),
            (Func::Cosh, 1) => real_if_lost(x[0].cosh(), x[0], f64::cosh),
            (Func::Tanh, 1) => {
                let v = x[0].tanh();
                // 実部が大きいと分子も分母も ∞ になる（tanh 1000）。値は ±1 と見分けられない
                if v.is_nan() && x[0].im.is_finite() && x[0].re.abs() > 300.0 { C::new(x[0].re.signum(), 0.0) } else { v }
            }
            // log(z + √(z² + 1)) は実部が負の大きい z で桁落ちする（asinh(−3×10⁷) で 10⁻³ ずれた）ので、奇関数として正の側で計算する（#376）
            (Func::Asinh, 1) => if x[0].re < 0.0 { -(-x[0]).asinh() } else { x[0].asinh() },
            (Func::Acosh, 1) => x[0].acosh(),
            (Func::Atanh, 1) => x[0].atanh(),
            (Func::Exp, 1) => x[0].exp(),
            (Func::Ln, 1) => x[0].ln(),
            (Func::Log10, 1) => x[0].log10(),
            (Func::Sqrt, 1) => x[0].sqrt(),
            (Func::Surd, 2) => surd(x[0], x[1]),
            (Func::Cbrt, 1) => surd(x[0], r(3.0)),
            (Func::Abs, 1) => r(x[0].norm()),
            (Func::Sinc, 1) => {
                if x[0].norm() < 1e-8 {
                    r(1.0) - x[0] * x[0] / 6.0
                } else {
                    x[0].sin() / x[0]
                }
            }
            // 複素数では実部と虚部をそれぞれ丸める
            (Func::Floor, 1) => C::new(x[0].re.floor(), x[0].im.floor()),
            (Func::Ceil, 1) => C::new(x[0].re.ceil(), x[0].im.ceil()),
            (Func::Round, 1) => C::new(x[0].re.round(), x[0].im.round()),
            // 符号: z / |z|（0 なら 0）。実数なら -1, 0, 1
            (Func::Sign, 1) => {
                let n = x[0].norm();
                if n == 0.0 {
                    x[0]
                } else {
                    x[0] / n
                }
            }
            // ヘヴィサイド関数: (1 + sign z) / 2（実数で 0, 1/2, 1。H(0) = 1/2）。
            // デルタ関数: 0 / sign z（0 でない数で 0、0 では値が無い）。どちらも eval.rs の emit と同じ式
            (Func::Heaviside, 1) => {
                let n = x[0].norm();
                let s = if n == 0.0 { x[0] } else { x[0] / n };
                (r(1.0) + s) * 0.5
            }
            (Func::Dirac, 1) if x[0].norm() != 0.0 && !x[0].norm().is_nan() => r(0.0),
            // a を b で割った余り（b と同じ符号）: a − b·floor(a / b)。
            // 実数は f64 の剰余（丸めの無い fmod）で計算する（a / b を作ると、a が大きいとき下の桁が消える。mod(2^100, 13) = 3）
            (Func::Mod, 2) => {
                if x[0].im == 0.0 && x[1].im == 0.0 {
                    return C::new(real_mod(x[0].re, x[1].re), 0.0);
                }
                let q = x[0] / x[1];
                x[0] - x[1] * C::new(q.re.floor(), q.im.floor())
            }
            // 大小は実部で比べる
            (Func::Min, 2) => {
                if x[1].re < x[0].re {
                    x[1]
                } else {
                    x[0]
                }
            }
            (Func::Max, 2) => {
                if x[1].re > x[0].re {
                    x[1]
                } else {
                    x[0]
                }
            }
            (Func::NCr, 2) => sp::binomial(x[0], x[1]),
            (Func::NPr, 2) => sp::permutation(x[0], x[1]),
            (Func::Pochhammer, 2) => sp::pochhammer(x[0], x[1]),
            (Func::Re, 1) => r(x[0].re),
            (Func::Im, 1) => r(x[0].im),
            (Func::Conj, 1) => x[0].conj(),
            (Func::Arg, 1) if x[0] == C::new(0.0, 0.0) && NO_ANGLE.with(|n| n.get()) => C::new(f64::NAN, 0.0),
            (Func::Arg, 1) => r(x[0].arg()),
            (Func::Gamma, 1) => sp::gamma(x[0]),
            (Func::Gamma, 2) => sp::gamma_upper(x[0], x[1]),
            (Func::LogGamma, 1) => sp::log_gamma(x[0]),
            (Func::GammaRegP, 2) => sp::gamma_p(x[0], x[1]),
            (Func::GammaRegQ, 2) => sp::gamma_q(x[0], x[1]),
            (Func::Beta, 2) => sp::beta(x[0], x[1]),
            (Func::Gcd, 2) | (Func::Lcm, 2) => {
                let (a, b) = (x[0].re.round().abs(), x[1].re.round().abs());
                // gcd(6, i) の i（虚数単位）を 0 と読んで 6 と答えない
                if x.iter().any(|z| crate::eval::as_real(*z).is_nan()) {
                    return C::new(f64::NAN, 0.0);
                }
                if !a.is_finite() || !b.is_finite() || a > 9.0e15 || b > 9.0e15 {
                    return C::new(f64::NAN, 0.0);
                }
                let (mut p, mut q) = (a as u64, b as u64);
                while q != 0 {
                    (p, q) = (q, p % q);
                }
                let g = p as f64;
                if self == Func::Gcd {
                    C::new(g, 0.0)
                } else if g == 0.0 {
                    C::new(0.0, 0.0)
                } else {
                    C::new(a / g * b, 0.0)
                }
            }
            (Func::Totient, 1) => int_args(x).and_then(|v| integer::totient(v[0])).map_or(C::new(f64::NAN, 0.0), |v| C::new(v, 0.0)),
            (Func::ModInv, 2) => int_args(x).and_then(|v| integer::mod_inverse(v[0], v[1])).map_or(C::new(f64::NAN, 0.0), |v| C::new(v, 0.0)),
            (Func::Stirling2, 2) => int_args(x).and_then(|v| integer::stirling2(v[0], v[1])).map_or(C::new(f64::NAN, 0.0), |v| C::new(v, 0.0)),
            (Func::Stirling1, 2) => int_args(x).and_then(|v| integer::stirling1(v[0], v[1])).map_or(C::new(f64::NAN, 0.0), |v| C::new(v, 0.0)),
            (Func::IsPrime, 1) => int_args(x).map_or(C::new(f64::NAN, 0.0), |v| C::new(if integer::is_prime(v[0]) { 1.0 } else { 0.0 }, 0.0)),
            (Func::Moebius | Func::Mangoldt | Func::PrimeOmega | Func::PrimeBigOmega | Func::PrimePi, 1)
            | (Func::DivisorSigma | Func::LegendreSymbol | Func::JacobiSymbol, 2) => {
                let real = x.iter().all(|c| c.im == 0.0);
                let xs: Vec<f64> = x.iter().map(|c| c.re).collect();
                C::new(real.then(|| crate::arith::call(self, &xs)).flatten().unwrap_or(f64::NAN), 0.0)
            }
            (Func::Cantor, 1 | 2) if x.iter().all(|c| c.im == 0.0) => C::new(crate::selfsimilar::cantor(x[0].re, x.get(1).map_or(1.0 / 3.0, |r| r.re)), 0.0),
            (Func::Beta, 3) => sp::beta_incomplete(x[0], x[1], x[2]),
            (Func::BetaReg, 3) => sp::beta_regularized(x[0], x[1], x[2]),
            (Func::Digamma, 1) => sp::digamma(x[0]),
            (Func::Polygamma, 2) => sp::polygamma(x[0], x[1]),
            (Func::Zeta, 1) => sp::zeta(x[0]),
            (Func::Zeta, 2) => sp::hurwitz_zeta(x[0], x[1]),
            (Func::Polylog, 2) => sp::polylog(x[0], x[1]),
            (Func::Eta, 1) => sp::dirichlet_eta(x[0]),
            (Func::Erf, 1) => sp::erf(x[0]),
            (Func::Erfc, 1) => sp::erfc(x[0]),
            (Func::Erfi, 1) => sp::erfi(x[0]),
            (Func::Dawson, 1) => sp::dawson(x[0]),
            (Func::FresnelS, 1) => sp::fresnel_s(x[0]),
            (Func::FresnelC, 1) => sp::fresnel_c(x[0]),
            (Func::Ei, 1) => sp::ei(x[0]),
            (Func::ExpIntE, 2) => sp::expint_e(x[0], x[1]),
            (Func::LogInt, 1) => sp::li(x[0]),
            (Func::SinInt, 1) => sp::si(x[0]),
            (Func::CosInt, 1) => sp::ci(x[0]),
            (Func::SinhInt, 1) => sp::shi(x[0]),
            (Func::CoshInt, 1) => sp::chi(x[0]),
            // besselJ(ν, z) など: 1つ目が次数 ν、2つ目が変数 z
            (Func::BesselJ, 2) => sp::bessel_j(x[0], x[1]),
            (Func::BesselY, 2) => sp::bessel_y(x[0], x[1]),
            (Func::BesselI, 2) => sp::bessel_i(x[0], x[1]),
            (Func::BesselK, 2) => sp::bessel_k(x[0], x[1]),
            (Func::HankelH1, 2) => sp::hankel(x[0], x[1], 1.0),
            (Func::HankelH2, 2) => sp::hankel(x[0], x[1], -1.0),
            (Func::SphericalJ, 2) => sp::spherical_j(x[0], x[1]),
            (Func::SphericalY, 2) => sp::spherical_y(x[0], x[1]),
            (Func::AiryAi, 1) => sp::airy(x[0]).0,
            (Func::AiryBi, 1) => sp::airy(x[0]).1,
            (Func::AiryAiPrime, 1) => sp::airy_prime(x[0]).0,
            (Func::AiryBiPrime, 1) => sp::airy_prime(x[0]).1,
            (Func::LegendreP, 2) => sp::legendre_p(x[0], x[1]),
            (Func::LegendreP, 3) => sp::legendre_p_assoc(x[0], x[1], x[2]),
            (Func::HermiteH, 2) => sp::hermite_h(x[0], x[1]),
            (Func::LaguerreL, 2) => sp::laguerre_l(x[0], r(0.0), x[1]),
            (Func::LaguerreL, 3) => sp::laguerre_l(x[0], x[1], x[2]),
            (Func::ChebyshevT, 2) => sp::chebyshev_t(x[0], x[1]),
            (Func::ChebyshevU, 2) => sp::chebyshev_u(x[0], x[1]),
            (Func::GegenbauerC, 3) => sp::gegenbauer_c(x[0], x[1], x[2]),
            (Func::JacobiP, 4) => sp::jacobi_p(x[0], x[1], x[2], x[3]),
            (Func::SphericalHarmonicY, 4) => sp::spherical_harmonic_y(x[0], x[1], x[2], x[3]),
            (Func::Hyp0F1, 2) => sp::hyp0f1(x[0], x[1]),
            (Func::Hyp1F1, 3) => sp::hyp1f1(x[0], x[1], x[2]),
            (Func::Hyp2F1, 4) => sp::hyp2f1(x[0], x[1], x[2], x[3]),
            (Func::HypU, 3) => sp::hyp_u(x[0], x[1], x[2]),
            // 楕円積分・楕円関数は、Wolfram と同じくパラメータ m（= k²）で表す
            (Func::EllipticK, 1) => sp::elliptic_k(x[0]),
            (Func::EllipticE, 1) => sp::elliptic_e(x[0]),
            (Func::EllipticE, 2) => sp::elliptic_e_inc(x[0], x[1]),
            (Func::EllipticF, 2) => sp::elliptic_f(x[0], x[1]),
            (Func::EllipticPi, 2) => sp::elliptic_pi(x[0], x[1]),
            (Func::EllipticPi, 3) => sp::elliptic_pi_inc(x[0], x[1], x[2]),
            (Func::JacobiSN, 2) => sp::jacobi_elliptic(x[0], x[1]).0,
            (Func::JacobiCN, 2) => sp::jacobi_elliptic(x[0], x[1]).1,
            (Func::JacobiDN, 2) => sp::jacobi_elliptic(x[0], x[1]).2,
            (Func::WeierstrassP, 3) => sp::weierstrass_p(x[0], x[1], x[2]),
            (Func::WeierstrassPPrime, 3) => sp::weierstrass_p_prime(x[0], x[1], x[2]),
            (Func::LambertW, 1) => sp::lambert_w(0.0, x[0]),
            (Func::RandAt, 7) => crate::views::random::rand_at(x),
            (Func::MatVal, n) if n > 3 => crate::views::subspaces::values::at_complex(x),
            (Func::CondInt, n) if n > 1 => {
                let real: Option<Vec<f64>> = x.iter().map(|z| (z.im == 0.0).then_some(z.re)).collect();
                C::new(real.map_or(f64::NAN, |v| crate::implicit_maps::whole::value(&v)), 0.0)
            }
            (Func::Perm, 4) => {
                let args: Vec<f64> = x.iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect();
                r(crate::permutation::value(&args).unwrap_or(f64::NAN))
            }
            (Func::Guard, 2) => if x[1].re >= 0.0 { x[0] } else { nan },
            (Func::BAnd | Func::BOr | Func::BXor | Func::BImp, 2) | (Func::BNot, 1) => {
                let bits: Vec<f64> = x.iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect();
                r(crate::value_logic::value(self, &bits))
            }
            (Func::Piece, n) => match piece_index(n, |i| x[i].re) {
                Some(i) => x[i],
                None => nan,
            },
            (Func::LambertW, 2) => sp::lambert_w(x[0].re.round(), x[1]),
            _ => nan,
        }
    }
}

/// 実数の n 乗根（n が 0 でない奇数の整数のとき。負の数の根も実数: $\sqrt[3]{-8} = -2$）。n がそれ以外なら None
pub fn real_surd(x: f64, n: f64) -> Option<f64> {
    if !(n.is_finite() && n.fract() == 0.0 && n.abs() <= 9007199254740992.0 && n.rem_euclid(2.0) == 1.0) {
        return None;
    }
    let a = x.abs();
    let r = match n.abs() {
        1.0 => a,
        3.0 => a.cbrt(),
        k => a.powf(1.0 / k),
    };
    let r = if n < 0.0 { 1.0 / r } else { r };
    Some(if x < 0.0 { -r } else { r })
}

/// n 乗根 [`Func::Surd`]: n が奇数の整数で x が実数なら実数の根（[`real_surd`]）、それ以外は主値 x^(1/n)
/// （`\sqrt[n]{x}` を累乗に直していた前と同じ値）
pub fn surd(x: C, n: C) -> C {
    if x.im == 0.0 && n.im == 0.0 {
        if let Some(v) = real_surd(x.re, n.re) {
            return C::new(v, 0.0);
        }
    }
    crate::eval::pow_c(x, crate::eval::div(C::new(1.0, 0.0), n))
}

/// 実数の $a \bmod b$（$b$ と同じ符号）。f64 の剰余は丸めが無いので、$a / b$ を作る式より正確（$a$ が大きくても下の桁が消えない）
pub fn real_mod(a: f64, b: f64) -> f64 {
    if b == 0.0 || !a.is_finite() || !b.is_finite() {
        return f64::NAN;
    }
    let mut r = a % b;
    if r != 0.0 && (r < 0.0) != (b < 0.0) {
        r += b;
    }
    r
}

/// 引数が全部、実数の整数で |v| ≤ 2^53 なら、その整数の列
fn int_args(x: &[C]) -> Option<Vec<i64>> {
    x.iter()
        .map(|c| (c.im == 0.0 && c.re.is_finite() && c.re.fract() == 0.0 && c.re.abs() <= 9007199254740992.0).then_some(c.re as i64))
        .collect()
}

/// 素数か（[`integer::is_prime`]）
pub(crate) fn is_prime(n: i64) -> bool {
    integer::is_prime(n)
}

/// 整数の関数の f64 の道（文書 8 の DM0）。厳密値の道は `exact/num.rs`
pub(crate) mod integer {
    /// オイラーの φ 関数（n ≥ 1）
    pub fn totient(n: i64) -> Option<f64> {
        if n < 1 {
            return None;
        }
        // 大きい数（条件を区間で調べるときの端）でも試し割りだけにしない
        Some(crate::arith::factor(n as u64).into_iter().fold(n as u64, |r, (p, _)| r / p * (p - 1)) as f64)
    }

    /// a の m を法とする逆元（0 以上 |m| 未満）。a と m が互いに素でなければ None
    pub fn mod_inverse(a: i64, m: i64) -> Option<f64> {
        if m == 0 {
            return None;
        }
        let m = (m as i128).abs();
        let (mut r0, mut r1) = ((a as i128).rem_euclid(m), m);
        let (mut s0, mut s1) = (1i128, 0i128);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (s0, s1) = (s1, s0 - q * s1);
        }
        if r0 != 1 && m != 1 {
            return None;
        }
        Some(s0.rem_euclid(m) as f64)
    }

    /// 第 2 種スターリング数 S(n, k)（n ≤ 1000。値は f64 に丸める）
    pub fn stirling2(n: i64, k: i64) -> Option<f64> {
        if n < 0 || k < 0 || n > 1000 {
            return None;
        }
        if k > n {
            return Some(0.0);
        }
        let (n, k) = (n as usize, k as usize);
        let mut row = vec![0.0f64; k + 1];
        row[0] = 1.0;
        for i in 1..=n {
            for j in (1..=k.min(i)).rev() {
                row[j] = j as f64 * row[j] + row[j - 1];
            }
            row[0] = 0.0;
        }
        Some(row[k])
    }

    /// 第 1 種スターリング数（符号なし。$c(n+1,k)=n\,c(n,k)+c(n,k-1)$。n ≤ 1000。値は f64 に丸める）
    pub fn stirling1(n: i64, k: i64) -> Option<f64> {
        if n < 0 || k < 0 || n > 1000 {
            return None;
        }
        if k > n {
            return Some(0.0);
        }
        let k = k as usize;
        let mut row = vec![0.0f64; k + 1];
        row[0] = 1.0;
        for i in 0..n {
            for j in (1..=k).rev() {
                // 大きすぎる値と 0 の積を NaN にしない
                row[j] = if row[j] == 0.0 { 0.0 } else { i as f64 * row[j] } + row[j - 1];
            }
            row[0] = 0.0;
        }
        Some(row[k])
    }

    fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
        ((a as u128 * b as u128) % m as u128) as u64
    }

    fn pow_mod(mut a: u64, mut e: u64, m: u64) -> u64 {
        let mut r = 1 % m;
        a %= m;
        while e > 0 {
            if e & 1 == 1 {
                r = mul_mod(r, a, m);
            }
            a = mul_mod(a, a, m);
            e >>= 1;
        }
        r
    }

    /// 素数判定（2^64 未満は 12 個の底の Miller–Rabin で確定）
    pub fn is_prime(n: i64) -> bool {
        if n < 2 {
            return false;
        }
        let n = n as u64;
        for p in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
            if n % p == 0 {
                return n == p;
            }
        }
        let (mut d, mut s) = (n - 1, 0);
        while d % 2 == 0 {
            d /= 2;
            s += 1;
        }
        'bases: for a in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
            let mut x = pow_mod(a, d, n);
            if x == 1 || x == n - 1 {
                continue;
            }
            for _ in 1..s {
                x = mul_mod(x, x, n);
                if x == n - 1 {
                    continue 'bases;
                }
            }
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: f64) -> C {
        C::new(x, 0.0)
    }

    #[test]
    fn rounding() {
        assert_eq!(Func::Floor.eval1(r(-1.5)), r(-2.0));
        assert_eq!(Func::Ceil.eval1(r(-1.5)), r(-1.0));
        assert_eq!(Func::Round.eval1(r(2.5)), r(3.0));
        assert_eq!(Func::Sign.eval1(r(-3.0)), r(-1.0));
        assert_eq!(Func::Sign.eval1(r(0.0)), r(0.0));
    }

    #[test]
    fn integer_functions() {
        let c = |f: Func, a: &[f64]| f.call(&a.iter().map(|&v| r(v)).collect::<Vec<_>>()).re;
        assert_eq!(c(Func::Totient, &[36.0]), 12.0);
        assert_eq!(c(Func::Totient, &[1.0]), 1.0);
        assert_eq!(c(Func::Totient, &[97.0]), 96.0);
        assert_eq!(c(Func::ModInv, &[3.0, 7.0]), 5.0);
        assert_eq!(c(Func::ModInv, &[17.0, 3120.0]), 2753.0);
        assert!(c(Func::ModInv, &[4.0, 8.0]).is_nan());
        assert_eq!(c(Func::Stirling2, &[5.0, 2.0]), 15.0);
        assert_eq!(c(Func::Stirling2, &[10.0, 3.0]), 9330.0);
        assert_eq!(c(Func::Stirling2, &[0.0, 0.0]), 1.0);
        assert_eq!(c(Func::Stirling1, &[4.0, 2.0]), 11.0);
        assert_eq!(c(Func::Stirling1, &[10.0, 3.0]), 1172700.0);
        assert_eq!(c(Func::Stirling1, &[0.0, 0.0]), 1.0);
        assert_eq!(c(Func::Stirling1, &[3.0, 0.0]), 0.0);
        assert_eq!(c(Func::IsPrime, &[97.0]), 1.0);
        assert_eq!(c(Func::IsPrime, &[91.0]), 0.0);
        assert_eq!(c(Func::IsPrime, &[1.0]), 0.0);
        // 2^53 より小さい最大の素数
        assert_eq!(c(Func::IsPrime, &[9007199254740881.0]), 1.0);
        assert!(c(Func::Totient, &[2.5]).is_nan());
        assert!(c(Func::IsPrime, &[2.5]).is_nan());
    }

    #[test]
    fn modulo() {
        assert_eq!(Func::Mod.eval2(r(7.0), r(3.0)), r(1.0));
        assert_eq!(Func::Mod.eval2(r(-7.0), r(3.0)), r(2.0));
        assert!((Func::Mod.eval2(r(5.5), r(2.0)) - r(1.5)).norm() < 1e-15);
        assert_eq!(Func::Mod.eval2(r(7.0), r(-3.0)), r(-2.0));
        // 2^100 は f64 でちょうど表せるので、余りも正しい（a / b を作ると下の桁が消える）
        assert_eq!(Func::Mod.eval2(r(2f64.powi(100)), r(13.0)), r(3.0));
    }

    #[test]
    fn min_max() {
        assert_eq!(Func::Min.eval2(r(2.0), r(-1.0)), r(-1.0));
        assert_eq!(Func::Max.eval2(r(2.0), r(-1.0)), r(2.0));
    }

    #[test]
    fn every_function_has_a_formula() {
        // 表にある関数と引数の個数の組み合わせは、すべて計算できる（NaN 固定になっていない）
        for f in Func::all() {
            for &n in f.arities() {
                let mut args = vec![C::new(0.3, 0.1); n];
                if f == Func::Polygamma {
                    args[0] = C::new(2.0, 0.0); // 階数は 0 以上の整数だけ
                }
                if f == Func::Cantor {
                    args = vec![C::new(0.3, 0.0); n]; // 実数の関数
                }
                let v = f.call(&args);
                assert!(!(v.re.is_nan() && v.im.is_nan()), "{:?}（引数 {n} 個）が計算されない", f);
            }
        }
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn special_values_match_reference() {
        // 参照値は mpmath（30 桁）で計算したもの
        #[rustfmt::skip]
        let cases: Vec<(&str, Vec<C>, C)> = vec![
        ("sinc", vec![C::new(2.5, 0.0)], C::new(0.2393888576415826, 0.0)),
        ("pochhammer", vec![C::new(2.5, 0.0), C::new(3.0, 0.0)], C::new(39.375, 0.0)),
        ("pochhammer", vec![C::new(0.5, 0.0), C::new(1.5, 0.0)], C::new(0.5641895835477563, 0.0)),
        ("binomial", vec![C::new(5.5, 0.0), C::new(2.0, 0.0)], C::new(12.375, 0.0)),
        ("gamma", vec![C::new(1.5, 0.0), C::new(2.0, 0.0)], C::new(0.23171655200098068, 0.0)),
        ("gamma", vec![C::new(0.0, 0.0), C::new(3.3, 0.0)], C::new(0.00893904254203214, 0.0)),
        ("gamma", vec![C::new(-2.0, 0.0), C::new(1.5, 0.0)], C::new(0.025217551186824123, 0.0)),
        ("loggamma", vec![C::new(-1.3, 0.0)], C::new(1.2024757863901114, -6.283185307179586)),
        ("loggamma", vec![C::new(3.0, 4.0)], C::new(-1.7566267846037842, 4.742664438034658)),
        ("gammaP", vec![C::new(2.0, 0.0), C::new(1.5, 0.0)], C::new(0.4421745996289254, 0.0)),
        ("gammaQ", vec![C::new(2.5, 0.0), C::new(10.0, 0.0)], C::new(0.0012497305630313753, 0.0)),
        ("beta", vec![C::new(0.3, 0.0), C::new(1.5, 0.0), C::new(2.5, 0.0)], C::new(0.08162011893537471, 0.0)),
        ("betaRegularized", vec![C::new(0.6, 0.0), C::new(2.0, 0.0), C::new(3.0, 0.0)], C::new(0.8208, 0.0)),
        ("polygamma", vec![C::new(1.0, 0.0), C::new(2.5, 0.0)], C::new(0.49035775610023485, 0.0)),
        ("polygamma", vec![C::new(3.0, 0.0), C::new(-0.5, 1.0)], C::new(-2.508842885277068, -0.5664043783267628)),
        ("zeta", vec![C::new(2.0, 0.0), C::new(0.5, 0.0)], C::new(4.934802200544679, 0.0)),
        ("zeta", vec![C::new(3.0, 1.0), C::new(2.0, 0.0)], C::new(0.1072144084314092, -0.14829086717817536)),
        ("polylog", vec![C::new(2.0, 0.0), C::new(0.5, 0.0)], C::new(0.5822405264650125, 0.0)),
        ("polylog", vec![C::new(3.0, 0.0), C::new(-4.0, 0.0)], C::new(-2.9671076939431944, 0.0)),
        ("polylog", vec![C::new(2.5, 0.0), C::new(0.9, 0.0)], C::new(1.1390030252021568, 0.0)),
        ("polylog", vec![C::new(-1.0, 0.0), C::new(0.3, 0.5)], C::new(-0.5076698319941563, 0.6026296566837107)),
        ("dirichletEta", vec![C::new(0.5, 0.0)], C::new(0.6048986434216304, 0.0)),
        ("dirichletEta", vec![C::new(-2.0, 1.0)], C::new(-0.05954931475057942, 0.24091199819933137)),
        ("erfi", vec![C::new(1.5, 0.0)], C::new(4.584733257284427, 0.0)),
        ("erfi", vec![C::new(-3.007, 0.0)], C::new(-1695.362248025778, 0.0)),
        ("dawson", vec![C::new(2.0, 0.0)], C::new(0.30134038892379195, 0.0)),
        ("dawson", vec![C::new(10.0, 0.0)], C::new(0.05025384718759853, 0.0)),
        ("fresnelS", vec![C::new(1.2, 0.0)], C::new(0.6234009185462497, 0.0)),
        ("fresnelS", vec![C::new(6.331, -0.037)], C::new(0.435967332045625, -0.005134997827390842)),
        ("fresnelC", vec![C::new(1.2, 0.0)], C::new(0.7154377229230734, 0.0)),
        ("Ei", vec![C::new(1.5, 0.0)], C::new(3.301285449129798, 0.0)),
        ("Ei", vec![C::new(-2.0, 0.0)], C::new(-0.04890051070806112, 0.0)),
        ("Ei", vec![C::new(20.0, 0.0)], C::new(25615652.664056588, 0.0)),
        ("En", vec![C::new(2.0, 0.0), C::new(1.5, 0.0)], C::new(0.07310078653848084, 0.0)),
        ("En", vec![C::new(0.5, 0.0), C::new(0.7, 0.0)], C::new(0.5014959375020237, 0.0)),
        ("li", vec![C::new(10.0, 0.0)], C::new(6.165599504787298, 0.0)),
        ("li", vec![C::new(0.5, 0.0)], C::new(-0.37867104306108795, 0.0)),
        ("Si", vec![C::new(3.0, 0.0)], C::new(1.8486525279994683, 0.0)),
        ("Si", vec![C::new(20.0, 0.0)], C::new(1.54824170104344, 0.0)),
        ("Si", vec![C::new(-0.0, -10.0)], C::new(0.0, -1246.1144901994232)),
        ("Ci", vec![C::new(3.0, 0.0)], C::new(0.11962978600800032, 0.0)),
        ("Ci", vec![C::new(15.0, 0.0)], C::new(0.04627867767436044, 0.0)),
        ("Shi", vec![C::new(2.0, 0.0)], C::new(2.5015674333549756, 0.0)),
        ("Shi", vec![C::new(-8.775, 0.0)], C::new(-427.1274551174436, 0.0)),
        ("Chi", vec![C::new(2.0, 0.0)], C::new(2.4526669226469147, 0.0)),
        ("Chi", vec![C::new(12.0, 0.0)], C::new(7479.7663329612105, 0.0)),
        ("besselJ", vec![C::new(0.0, 0.0), C::new(30.0, 0.0)], C::new(-0.08636798358104021, 0.0)),
        ("besselJ", vec![C::new(10.0, 0.0), C::new(30.0, 0.0)], C::new(-0.12987689399858876, 0.0)),
        ("besselJ", vec![C::new(2.5, 0.0), C::new(-12.0, 0.0)], C::new(0.0, 0.07242267383180952)),
        ("besselY", vec![C::new(0.0, 0.0), C::new(2.0, 0.0)], C::new(0.5103756726497451, 0.0)),
        ("besselY", vec![C::new(1.0, 0.0), C::new(26.0, 0.0)], C::new(-0.15579655322960265, 0.0)),
        ("besselY", vec![C::new(0.0, 0.0), C::new(-30.0, 0.0)], C::new(-0.11729573168666403, -0.17273596716208042)),
        ("besselI", vec![C::new(1.0, 0.0), C::new(3.0, 0.0)], C::new(3.9533702174026093, 0.0)),
        ("besselK", vec![C::new(0.0, 0.0), C::new(2.0, 0.0)], C::new(0.11389387274953344, 0.0)),
        ("besselK", vec![C::new(1.5, 0.0), C::new(8.0, 0.0)], C::new(0.00016722900749831942, 0.0)),
        ("besselK", vec![C::new(0.0, 0.0), C::new(-30.0, 0.0)], C::new(2.1324774964630563e-14, -2455695948358.4604)),
        ("sphericalBesselJ", vec![C::new(1.0, 0.0), C::new(2.0, 0.0)], C::new(0.4353977749799916, 0.0)),
        ("sphericalBesselY", vec![C::new(2.0, 0.0), C::new(3.0, 0.0)], C::new(-0.26703833526449916, 0.0)),
        ("airyAi", vec![C::new(1.0, 0.0)], C::new(0.13529241631288141, 0.0)),
        ("airyAi", vec![C::new(-8.2, 0.0)], C::new(-0.2215994548036039, 0.0)),
        ("airyAi", vec![C::new(8.0, 0.0)], C::new(4.6922076160992316e-08, 0.0)),
        ("airyBi", vec![C::new(-3.5, 0.5)], C::new(0.244447846474437, -0.4035091561166998)),
        ("airyBi", vec![C::new(7.0, 0.0)], C::new(80327.79070943025, 0.0)),
        ("airyAiPrime", vec![C::new(2.0, 0.0)], C::new(-0.05309038443365363, 0.0)),
        ("airyAiPrime", vec![C::new(-10.0, 0.0)], C::new(0.99626504413279, 0.0)),
        ("airyBiPrime", vec![C::new(1.5, 0.0)], C::new(1.8862122548481655, 0.0)),
        ("legendreP", vec![C::new(3.0, 0.0), C::new(0.4, 0.0)], C::new(-0.44, 0.0)),
        ("legendreP", vec![C::new(2.5, 0.0), C::new(0.3, 0.0)], C::new(-0.4636610134572232, 0.0)),
        ("legendreP", vec![C::new(3.0, 0.0), C::new(1.0, 0.0), C::new(0.5, 0.0)], C::new(-0.3247595264191645, 0.0)),
        ("legendreP", vec![C::new(2.0, 0.0), C::new(-1.0, 0.0), C::new(0.3, 0.0)], C::new(0.14309088021254185, 0.0)),
        ("legendreP", vec![C::new(1.5, 0.0), C::new(0.5, 0.0), C::new(0.2, 0.0)], C::new(-0.7415835379803722, 0.0)),
        ("hermiteH", vec![C::new(5.0, 0.0), C::new(1.3, 0.0)], C::new(-76.70624000000001, 0.0)),
        ("hermiteH", vec![C::new(2.5, 0.0), C::new(10.0, 0.0)], C::new(1772.0786476033043, 0.0)),
        ("laguerreL", vec![C::new(4.0, 0.0), C::new(2.5, 0.0)], C::new(0.9609375, 0.0)),
        ("laguerreL", vec![C::new(3.0, 0.0), C::new(1.5, 0.0), C::new(2.0, 0.0)], C::new(-1.5208333333333333, 0.0)),
        ("chebyshevT", vec![C::new(5.0, 0.0), C::new(0.3, 0.0)], C::new(0.99888, 0.0)),
        ("chebyshevT", vec![C::new(2.5, 0.0), C::new(0.4, 0.0)], C::new(-0.9705256307795276, 0.0)),
        ("chebyshevU", vec![C::new(4.0, 0.0), C::new(1.5, 0.0)], C::new(55.0, 0.0)),
        ("gegenbauerC", vec![C::new(3.0, 0.0), C::new(1.5, 0.0), C::new(0.7, 0.0)], C::new(0.7524999999999992, 0.0)),
        ("jacobiP", vec![C::new(3.0, 0.0), C::new(-2.0, 0.0), C::new(0.7, 0.0), C::new(0.4, 0.0)], C::new(0.2382615, 0.0)),
        ("jacobiP", vec![C::new(2.5, 0.0), C::new(0.5, 0.0), C::new(0.5, 0.0), C::new(0.2, 0.0)], C::new(-0.5921239794839915, 0.0)),
        ("sphericalHarmonicY", vec![C::new(2.0, 0.0), C::new(1.0, 0.0), C::new(0.7, 0.0), C::new(0.4, 0.0)], C::new(-0.3506053748459931, -0.14823357493803718)),
        ("hyp0F1", vec![C::new(1.5, 0.0), C::new(-6.0, 0.0)], C::new(-0.20058104804562038, 0.0)),
        ("hyp1F1", vec![C::new(0.5, 0.0), C::new(1.5, 0.0), C::new(-30.0, 0.0)], C::new(0.16180215937964007, 0.0)),
        ("hyp2F1", vec![C::new(1.0, 0.0), C::new(1.0, 0.0), C::new(2.0, 0.0), C::new(-1.0, 0.0)], C::new(0.6931471805599453, 0.0)),
        ("hyp2F1", vec![C::new(0.3, 0.0), C::new(0.7, 0.0), C::new(1.5, 0.0), C::new(10.0, 0.0)], C::new(0.593129103425216, -0.5073418142534278)),
        ("hyp2F1", vec![C::new(0.5, 0.0), C::new(0.5, 0.0), C::new(1.0, 0.0), C::new(0.99, 0.0)], C::new(2.3527158167797424, 0.0)),
        ("hypU", vec![C::new(2.5, 0.0), C::new(1.0, 0.0), C::new(22.0, 0.0)], C::new(0.0003421831766341301, 0.0)),
        ("hypU", vec![C::new(0.3, 0.0), C::new(0.7, 0.0), C::new(5.0, 0.0)], C::new(0.598237513081305, 0.0)),
        ("hypU", vec![C::new(1.0, 0.0), C::new(2.0, 0.0), C::new(0.5, 0.0)], C::new(2.0, 0.0)),
        ("ellipticK", vec![C::new(0.5, 0.0)], C::new(1.8540746773013719, 0.0)),
        ("ellipticK", vec![C::new(2.0, 0.0)], C::new(1.3110287771460598, -1.3110287771460598)),
        ("ellipticE", vec![C::new(0.5, 0.0)], C::new(1.3506438810476755, 0.0)),
        ("ellipticE", vec![C::new(-3.0, 0.0)], C::new(2.422112055136919, 0.0)),
        ("ellipticE", vec![C::new(1.2, 0.0), C::new(0.5, 0.0)], C::new(1.082717119300184, 0.0)),
        ("ellipticE", vec![C::new(4.0, 0.0), C::new(0.3, 0.0)], C::new(3.7210652682686023, 0.0)),
        ("ellipticF", vec![C::new(1.2, 0.0), C::new(0.5, 0.0)], C::new(1.340733523660133, 0.0)),
        ("ellipticPi", vec![C::new(0.5, 0.0), C::new(0.7, 0.0)], C::new(3.089663490480848, 0.0)),
        ("ellipticPi", vec![C::new(2.0, 0.0), C::new(0.5, 0.0)], C::new(-0.31354468346518405, -1.8137993642342178)),
        ("ellipticPi", vec![C::new(0.3, 0.0), C::new(1.2, 0.0), C::new(0.5, 0.0)], C::new(1.5303674742027078, 0.0)),
        ("jacobiSN", vec![C::new(0.7, 0.0), C::new(0.5, 0.0)], C::new(0.6243400909662173, 0.0)),
        ("jacobiSN", vec![C::new(2.0, 1.0), C::new(0.3, 0.0)], C::new(1.314604252923062, -0.1759953031617644)),
        ("jacobiSN", vec![C::new(5.0, 0.0), C::new(-6.0, 0.0)], C::new(0.5420868002662286, 0.0)),
        ("jacobiCN", vec![C::new(2.0, 0.0), C::new(1.5, 0.0)], C::new(0.611027646597911, -8.417992558341002e-37)),
        ("jacobiDN", vec![C::new(10.0, 0.0), C::new(0.99, 0.0)], C::new(0.16405504440062638, 0.0)),
        ("lambertW", vec![C::new(1.0, 0.0)], C::new(0.5671432904097838, 0.0)),
        ("lambertW", vec![C::new(-0.3, 0.0)], C::new(-0.4894022271802149, 0.0)),
        ("lambertW", vec![C::new(0.0, 2.0)], C::new(0.683408016326576, 0.7433860047413521)),
        ("lambertW", vec![C::new(-1.0, 0.0), C::new(-0.2, 0.0)], C::new(-2.5426413577735265, 0.0)),
        ("lambertW", vec![C::new(1.0, 0.0), C::new(3.0, 0.0)], C::new(-0.43584653317240457, 4.6182937405071645)),

        ];
        for (name, args, want) in cases {
            let f = Func::all().find(|f| f.names().contains(&name)).unwrap();
            let got = f.call(&args);
            let err = (got - want).norm() / want.norm().max(1e-300);
            assert!(err < 1e-8, "{name}{args:?} = {got}（正しくは {want}、相対誤差 {err:.1e}）");
        }
    }
}
