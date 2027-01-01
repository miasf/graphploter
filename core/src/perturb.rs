//! 摂動法の基準の実装（CPU）と深さの物差し（文書 3 docs/plan-fractal-hyperbolic.md の K2）。
//!
//! 深い拡大では、画面の中心の 1 点だけを高い精度（K1 の [`BigFloat`]）で計算し（基準の軌道 $Z_n$）、ほかの画素は
//! 「中心の軌道からのずれ $\delta_n$」だけをふつうの精度で計算する。ずれは小さいので、ふつうの精度でも桁が足りる。
//!
//! 1. 多項式の判定（[`poly_rule`]）: 規則の命令列（変数 $(u, v, x, y)$、$z = u + iv$、$c = x + iy$）を、
//!    $u = \frac{z + \bar z}{2}$、$v = \frac{z - \bar z}{2i}$（$x, y$ も同じ）と置いて $(z, \bar z, c, \bar c)$ の多項式に**正確に**展開する
//!    （係数はガウスの有理数。スライダーの値（f64）もそのままの有理数）。$\bar z$・$\bar c$ の項が残れば（$\bar z^2 + c$ など）多項式でない。
//!    次数は合わせて 16 まで。初項 $z_0 = S(c)$ も同じく $c$ の多項式にする（マンデルブロ集合は $S = 0$、ジュリア集合は $S = c$）。
//! 2. 差の式（[`delta_poly`]）: $\delta_{n+1} = R(Z_n + \delta_n, C + e) - R(Z_n, C) = \sum_{(p,q) \ne (0,0)} b_{pq}(Z_n)\,\delta_n^{\,p} e^{q}$、
//!    $b_{pq}(Z) = \sum_{j \ge p,\ k \ge q} a_{jk} \binom{j}{p}\binom{k}{q} Z^{j-p} C^{k-q}$。$\delta$ も $e$ も含まない項は式の上で消える
//!    （引き算をしないので桁が落ちない）。係数は中心 $C$ の高い精度で計算してから f64 に丸める。
//!    初項のずれも同じく $\delta_0 = S(C + e) - S(C) = \sum_{q \ge 1} \sigma_q e^q$。
//! 3. 基準の軌道（[`reference_orbit`]）: $Z_0 = S(C)$ から高い精度で回し、f64 に丸めて並べる。脱出したら、その脱出した値まで。
//!    リベースのために $Z_m - Z_0$ も高い精度で引いてから丸めて持つ（ジュリア集合は $Z_0 = C \ne 0$ なので、f64 で引くと桁が落ちる）。
//! 4. 画素ごと（[`perturb_pixel`]）: 毎回 $z = Z_m + \delta$ で脱出を調べる。**リベース**（Zhuoran 2021）: $\lvert z - Z_0\rvert < \lvert\delta\rvert$ になったか、
//!    $m$ が基準の軌道の終わりに来たら $\delta \leftarrow z - Z_0$、$m \leftarrow 0$。
//! 5. 指数を分けた数（[`CExp`]）: 幅が $10^{-290}$ より細かいと、$e$ が f64 の範囲（$2.2 \times 10^{-308}$）の下に落ちるので、
//!    $\delta$・$e$ を「f64 の複素数の仮数 + `i64` の指数」で持つ（K3 の GPU の形を先に CPU で確かめる）。
//!
//! 回数の数え方は F0（[`crate::fractal`]）と同じ: $z_0, z_1, \ldots, z_N$ を順に調べ、$\lvert z_n\rvert > R$ になった最初の $n$。

use fieldnum::trees::CollectTree as _;
use crate::bigfloat::{bits_for_width, BigFloat};
use crate::eval::{OpView, Program};
use crate::fractal::{EscapeRaster, EscapeRule};
use crate::parser::BinOp;
use dashu::base::{BitTest, UnsignedAbs};
use dashu::integer::{IBig, UBig};
use dashu::rational::RBig;
use num_complex::Complex64 as C;
use std::collections::BTreeMap;

/// 深い拡大で扱う多項式の次数の上限（$z$ と $c$ の次数の和。文書 3 の K2）
pub const MAX_DEGREE: u32 = 16;
/// 多項式でない規則の説明
pub const NOT_POLYNOMIAL: &str = "深い拡大は、多項式の漸化式（z_{n+1} = z_n^2 + c など）だけで使えます";
/// これより細かい幅では、ずれを指数を分けた数（[`CExp`]）で持つ（$\log_{10}$ の幅。$e$ の最小の画素の間隔が f64 の正規の数に残るように）
pub const EXT_BELOW_LOG10: f64 = -290.0;

// ---- ガウスの有理数と多項式 ----

/// ガウスの有理数 $a + bi$（$a, b \in \mathbb Q$）。規則の係数を正確に持つ
#[derive(Clone, Debug, PartialEq)]
pub struct QC {
    pub re: RBig,
    pub im: RBig,
}

/// f64 をちょうどの有理数に（有限でなければ None）
fn rat_of(x: f64) -> Option<RBig> {
    if !x.is_finite() {
        return None;
    }
    if x == 0.0 {
        return Some(RBig::ZERO);
    }
    let (m, e) = BigFloat::from_f64(x, 64).parts();
    Some(if e >= 0 { RBig::from(m << e as usize) } else { RBig::from_parts(m, UBig::ONE << (-e) as usize) })
}

impl QC {
    pub fn zero() -> Self {
        QC { re: RBig::ZERO, im: RBig::ZERO }
    }
    pub fn real(r: RBig) -> Self {
        QC { re: r, im: RBig::ZERO }
    }
    /// f64 の複素数をちょうどの値で
    pub fn of(c: C) -> Option<Self> {
        Some(QC { re: rat_of(c.re)?, im: rat_of(c.im)? })
    }
    pub fn is_zero(&self) -> bool {
        self.re == RBig::ZERO && self.im == RBig::ZERO
    }
    pub fn is_one(&self) -> bool {
        self.re == RBig::ONE && self.im == RBig::ZERO
    }
    pub fn add(&self, o: &Self) -> Self {
        QC { re: &self.re + &o.re, im: &self.im + &o.im }
    }
    pub fn mul(&self, o: &Self) -> Self {
        QC { re: &self.re * &o.re - &self.im * &o.im, im: &self.re * &o.im + &self.im * &o.re }
    }
    pub fn neg(&self) -> Self {
        QC { re: -self.re.clone(), im: -self.im.clone() }
    }
    /// 逆数（0 なら None）
    pub fn inv(&self) -> Option<Self> {
        let n = &self.re * &self.re + &self.im * &self.im;
        if n == RBig::ZERO {
            return None;
        }
        Some(QC { re: &self.re / &n, im: -(&self.im / &n) })
    }
    /// f64 の近似
    pub fn to_c(&self) -> C {
        C::new(self.re.to_f64().value(), self.im.to_f64().value())
    }
    /// 精度 `bits` の高い精度の数に（切り捨て）
    pub fn to_big(&self, bits: usize) -> BigC {
        BigC { re: big_of_rat(&self.re, bits), im: big_of_rat(&self.im, bits) }
    }
}

/// 有理数 → 精度 `bits` の数（分母が 2 の累乗ならちょうど、ほかは整数の割り算で切り捨て）
fn big_of_rat(r: &RBig, bits: usize) -> BigFloat {
    let num = r.numerator().clone();
    let den = r.denominator().clone();
    if den == UBig::ONE {
        return BigFloat::from_parts(num, 0, bits);
    }
    let nb = num.clone().unsigned_abs().bit_len();
    let shift = (bits + 2 + den.bit_len()).saturating_sub(nb);
    let q = (num << shift) / IBig::from(den);
    BigFloat::from_parts(q, -(shift as isize), bits)
}

/// 単項式の指数 $(z, \bar z, c, \bar c)$
type Mono = [u32; 4];
/// $(z, \bar z, c, \bar c)$ の多項式（0 の係数は持たない）
type Poly = BTreeMap<Mono, QC>;

fn p_const(q: QC) -> Poly {
    let mut p = Poly::new();
    if !q.is_zero() {
        p.insert([0; 4], q);
    }
    p
}

fn p_add(a: &Poly, b: &Poly) -> Poly {
    let mut out = a.clone();
    for (m, q) in b {
        let s = out.get(m).map_or_else(|| q.clone(), |x| x.add(q));
        if s.is_zero() {
            out.remove(m);
        } else {
            out.insert(*m, s);
        }
    }
    out
}

fn p_scale(a: &Poly, q: &QC) -> Poly {
    a.iter().map(|(m, x)| (*m, x.mul(q))).filter(|(_, x)| !x.is_zero()).collect_tree()
}

fn p_mul(a: &Poly, b: &Poly) -> Result<Poly, String> {
    let mut out = Poly::new();
    for (ma, qa) in a {
        for (mb, qb) in b {
            let m = [ma[0] + mb[0], ma[1] + mb[1], ma[2] + mb[2], ma[3] + mb[3]];
            if m.iter().sum::<u32>() > MAX_DEGREE {
                return Err(format!("{NOT_POLYNOMIAL}（次数は {MAX_DEGREE} まで）"));
            }
            let t = qa.mul(qb);
            let s = out.get(&m).map_or(t.clone(), |x: &QC| x.add(&t));
            if s.is_zero() {
                out.remove(&m);
            } else {
                out.insert(m, s);
            }
        }
    }
    Ok(out)
}

/// 定数の多項式の値（定数でなければ None）
fn p_value(a: &Poly) -> Option<QC> {
    match a.len() {
        0 => Some(QC::zero()),
        1 => a.get(&[0; 4]).cloned(),
        _ => None,
    }
}

/// 命令列を $(z, \bar z, c, \bar c)$ の多項式として読む（変数は `#u`・`#v`・`x`・`y`。[`crate::expand::ESCAPE_VARS`]）
fn program_poly(prog: &Program) -> Result<Poly, String> {
    let not = || NOT_POLYNOMIAL.to_string();
    let half = RBig::from_parts(IBig::ONE, UBig::from(2u8));
    let h = QC::real(half.clone());
    let ih = QC { re: RBig::ZERO, im: half.clone() };
    let mono = |k: usize, q: QC| -> (Mono, QC) {
        let mut m = [0; 4];
        m[k] = 1;
        (m, q)
    };
    // u = (z + z̄)/2、v = −i z/2 + i z̄/2（x・y も c で同じ）
    let re_part = |a: usize| -> Poly { [mono(a, h.clone()), mono(a + 1, h.clone())].into_iter().collect_tree() };
    let im_part = |a: usize| -> Poly { [mono(a, ih.neg()), mono(a + 1, ih.clone())].into_iter().collect_tree() };
    let vars: Vec<Poly> = prog
        .vars()
        .iter()
        .map(|v| match v.as_str() {
            "#u" => Ok(re_part(0)),
            "#v" => Ok(im_part(0)),
            "x" => Ok(re_part(2)),
            "y" => Ok(im_part(2)),
            _ => Err(not()),
        })
        .collect::<Result<_, _>>()?;
    let (ops, out) = prog.view();
    let mut vals: Vec<Poly> = Vec::with_capacity(ops.len());
    for op in &ops {
        let p = match op {
            OpView::Const(c) => p_const(QC::of(*c).ok_or_else(not)?),
            OpView::Var(k) => vars.get(*k).cloned().ok_or_else(not)?,
            OpView::Neg(a) => p_scale(&vals[*a], &QC::real(-RBig::ONE)),
            OpView::Bin(o, a, b) => {
                let (a, b) = (&vals[*a], &vals[*b]);
                match o {
                    BinOp::Add => p_add(a, b),
                    BinOp::Sub => p_add(a, &p_scale(b, &QC::real(-RBig::ONE))),
                    BinOp::Mul => p_mul(a, b)?,
                    BinOp::Div => p_scale(a, &p_value(b).and_then(|q| q.inv()).ok_or_else(not)?),
                    BinOp::Pow => {
                        let q = p_value(b).ok_or_else(not)?;
                        let n = (q.im == RBig::ZERO && q.re.denominator() == &UBig::ONE)
                            .then(|| i64::try_from(q.re.numerator().clone()).ok())
                            .flatten()
                            .filter(|n| (0..=i64::from(MAX_DEGREE)).contains(n))
                            .ok_or_else(not)?;
                        let mut r = p_const(QC::real(RBig::ONE));
                        for _ in 0..n {
                            r = p_mul(&r, a)?;
                        }
                        r
                    }
                }
            }
            OpView::Call(..) | OpView::Other => return Err(not()),
        };
        vals.push(p);
    }
    Ok(vals.swap_remove(out))
}

/// 規則 $z_{n+1} = R(z_n, c) = \sum a_{jk} z^j c^k$ と初項 $z_0 = S(c) = \sum s_k c^k$（$c = x + iy$。係数はちょうどの値）
#[derive(Clone, Debug)]
pub struct PolyRule {
    /// $a_{jk}$（`a[j][k]`。$0 \le j \le d_z$、$0 \le k \le d_c$）
    pub a: Vec<Vec<QC>>,
    /// $s_k$
    pub s: Vec<QC>,
}

impl PolyRule {
    /// $z$ の次数
    pub fn deg_z(&self) -> usize {
        self.a.len() - 1
    }
    /// $R(z, c)$ の f64 の値（テスト用）
    pub fn eval(&self, z: C, c: C) -> C {
        let mut out = C::new(0.0, 0.0);
        for (j, row) in self.a.iter().enumerate() {
            for (k, q) in row.iter().enumerate() {
                out += q.to_c() * z.powu(j as u32) * c.powu(k as u32);
            }
        }
        out
    }
    /// $S(c)$ の f64 の値（テスト用）
    pub fn eval_start(&self, c: C) -> C {
        self.s.iter().enumerate().map(|(k, q)| q.to_c() * c.powu(k as u32)).sum()
    }
}

/// 脱出時間の規則を多項式にする（文書 3 の K2 の 1）。多項式でなければ（$\bar z$・$\lvert z\rvert$・$e^z$・$1/z$ など）[`NOT_POLYNOMIAL`]
pub fn poly_rule(rule: &EscapeRule) -> Result<PolyRule, String> {
    let step = program_poly(&rule.step)?;
    let start = program_poly(&rule.start)?;
    if step.keys().chain(start.keys()).any(|m| m[1] > 0 || m[3] > 0) || start.keys().any(|m| m[0] > 0) {
        return Err(NOT_POLYNOMIAL.into());
    }
    let dz = step.keys().map(|m| m[0]).max().unwrap_or(0) as usize;
    let dc = step.keys().map(|m| m[2]).max().unwrap_or(0) as usize;
    let mut a = vec![vec![QC::zero(); dc + 1]; dz + 1];
    for (m, q) in step {
        a[m[0] as usize][m[2] as usize] = q;
    }
    let ds = start.keys().map(|m| m[2]).max().unwrap_or(0) as usize;
    let mut s = vec![QC::zero(); ds + 1];
    for (m, q) in start {
        s[m[2] as usize] = q;
    }
    Ok(PolyRule { a, s })
}

// ---- 高い精度の複素数と、規則の高い精度の計算 ----

/// 高い精度の複素数
#[derive(Clone, Debug)]
pub struct BigC {
    pub re: BigFloat,
    pub im: BigFloat,
}

impl BigC {
    pub fn zero(bits: usize) -> Self {
        BigC { re: BigFloat::zero(bits), im: BigFloat::zero(bits) }
    }
    /// 10 進の文字列の組から
    pub fn parse(re: &str, im: &str, bits: usize) -> Result<Self, String> {
        Ok(BigC { re: BigFloat::parse(re, bits)?, im: BigFloat::parse(im, bits)? })
    }
    pub fn add(&self, o: &Self) -> Self {
        BigC { re: self.re.add(&o.re), im: self.im.add(&o.im) }
    }
    pub fn sub(&self, o: &Self) -> Self {
        BigC { re: self.re.sub(&o.re), im: self.im.sub(&o.im) }
    }
    pub fn mul(&self, o: &Self) -> Self {
        BigC { re: self.re.mul(&o.re).sub(&self.im.mul(&o.im)), im: self.re.mul(&o.im).add(&self.im.mul(&o.re)) }
    }
    pub fn sqr(&self) -> Self {
        let t = self.re.mul(&self.im);
        BigC { re: self.re.sqr().sub(&self.im.sqr()), im: t.add(&t) }
    }
    pub fn to_c(&self) -> C {
        C::new(self.re.to_f64(), self.im.to_f64())
    }
}

/// 規則の係数を精度 `bits` にしたもの（基準の軌道・直接計算）
pub struct BigPoly {
    pub bits: usize,
    a: Vec<Vec<Option<BigC>>>,
    s: Vec<Option<BigC>>,
    /// $z$ の最高次の係数がちょうど 1（$c$ によらない）
    lead_one: bool,
}

/// 点 $c$ での規則 $R(z) = \sum_j A_j z^j$ の係数 $A_j = \sum_k a_{jk} c^k$（0 は None）
pub struct BigStep {
    coef: Vec<Option<BigC>>,
    lead_one: bool,
}

/// $c^0, c^1, \ldots, c^n$
fn powers(c: &BigC, n: usize, bits: usize) -> Vec<BigC> {
    let mut p = vec![BigC { re: BigFloat::from_f64(1.0, bits), im: BigFloat::zero(bits) }];
    for k in 1..=n {
        p.push(if k == 1 { c.clone() } else { p[k - 1].mul(c) });
    }
    p
}

impl BigPoly {
    pub fn new(rule: &PolyRule, bits: usize) -> Self {
        let big = |q: &QC| (!q.is_zero()).then(|| q.to_big(bits));
        let dz = rule.deg_z();
        let lead_one = rule.a[dz].iter().enumerate().all(|(k, q)| if k == 0 { q.is_one() } else { q.is_zero() });
        BigPoly { bits, a: rule.a.iter().map(|row| row.iter().map(big).collect()).collect(), s: rule.s.iter().map(big).collect(), lead_one }
    }

    /// 点 $c$ での規則
    pub fn at(&self, c: &BigC) -> BigStep {
        let kmax = self.a.iter().map(|r| r.len()).max().unwrap_or(1) - 1;
        let cp = powers(c, kmax, self.bits);
        let coef = self.a.iter().map(|row| sum_terms(row, &cp)).collect();
        BigStep { coef, lead_one: self.lead_one }
    }

    /// 初項 $S(c)$
    pub fn start(&self, c: &BigC) -> BigC {
        let cp = powers(c, self.s.len() - 1, self.bits);
        sum_terms(&self.s, &cp).unwrap_or_else(|| BigC::zero(self.bits))
    }
}

/// $\sum_k q_k c^k$（すべて 0 なら None）
fn sum_terms(q: &[Option<BigC>], cp: &[BigC]) -> Option<BigC> {
    let mut acc: Option<BigC> = None;
    for (k, q) in q.iter().enumerate() {
        if let Some(q) = q {
            let t = if k == 0 { q.clone() } else { q.mul(&cp[k]) };
            acc = Some(acc.map_or(t.clone(), |a| a.add(&t)));
        }
    }
    acc
}

impl BigStep {
    /// $R(z)$（ホーナー法。最高次の係数が 1 なら掛けず、$z \cdot z$ は 2 乗にする）
    pub fn apply(&self, z: &BigC) -> BigC {
        enum Acc {
            One,
            Z,
            V(BigC),
        }
        let d = self.coef.len() - 1;
        let bits = z.re.bits();
        let one = || BigC { re: BigFloat::from_f64(1.0, bits), im: BigFloat::zero(bits) };
        let mut acc = if self.lead_one { Acc::One } else { Acc::V(self.coef[d].clone().unwrap_or_else(|| BigC::zero(bits))) };
        for j in (0..d).rev() {
            acc = match acc {
                Acc::One => Acc::Z,
                Acc::Z => Acc::V(z.sqr()),
                Acc::V(a) => Acc::V(a.mul(z)),
            };
            if let Some(aj) = &self.coef[j] {
                acc = Acc::V(match acc {
                    Acc::One => one().add(aj),
                    Acc::Z => z.add(aj),
                    Acc::V(a) => a.add(aj),
                });
            }
        }
        match acc {
            Acc::One => one(),
            Acc::Z => z.clone(),
            Acc::V(a) => a,
        }
    }
}

/// 点 $c$ を高い精度で直接計算した回数 $n$（物差しの正解。脱出しなければ None）と $\lvert z_n\rvert^2$
pub fn direct_count(bp: &BigPoly, c: &BigC, max_iter: u32, radius: f64) -> (Option<u32>, f64) {
    let step = bp.at(c);
    let mut z = bp.start(c);
    let r2max = radius * radius;
    for n in 0..=max_iter {
        let r2 = z.to_c().norm_sqr();
        if !(r2 <= r2max) {
            return (Some(n), r2);
        }
        if n == max_iter {
            break;
        }
        z = step.apply(&z);
    }
    (None, 0.0)
}

// ---- 基準の軌道と差の式 ----

/// 基準の軌道（[`reference_orbit`]）
#[derive(Clone, Debug)]
pub struct Orbit {
    /// $Z_0, Z_1, \ldots$（f64 に丸めた値。脱出したら、その脱出した値まで）
    pub z: Vec<C>,
    /// $Z_m - Z_0$（高い精度で引いてから丸めた値。リベースに使う）
    pub d: Vec<C>,
    /// $Z_m$・$Z_m - Z_0$ の指数を分けた数（文書 3 の K3。f64 の下に落ちる小ささでも 0 にならない。GPU の軌道のテクスチャ）
    pub zx: Vec<CExp>,
    pub dx: Vec<CExp>,
    /// 基準の点が脱出したか
    pub escaped: bool,
    /// 脱出する前に [`ORBIT_MAX_POINTS`] 点で打ち切ったか（文書 3 の K4）。打ち切った軌道の終わりに来た画素は、脱出しない点として扱う
    pub cut: bool,
}

/// 基準の軌道に持つ点の数の上限（文書 3 の K4。回数 $N$ の上限ではなく、メモリの守り）: 回数 $N$ に上限を付けないので、
/// 脱出しない基準の点（ミシュレヴィッチ点・集合の内側）では、軌道を $N + 1$ 点持つとメモリが尽きる。この点の数で打ち切る
/// （1 点 80 バイト + GPU のテクスチャ 48 バイトで 270 MB ほど。テクスチャは 4,096 × 1,536 で、WebGL2 の最低の大きさ 2,048 に収まる）。
/// 打ち切った軌道の終わりでリベースはできない（脱出しない軌道の $Z_m$ は 1 ほどの大きさで、$z = Z_m + \delta$ を f64 で足すと小さな $\delta$ が消える。
/// `cut_orbit_counts_until_the_end` で確かめた）ので、終わりに来た画素は脱出しない点にする（画面は説明を出す）。そこまでに脱出する画素の回数は変わらない
pub const ORBIT_MAX_POINTS: usize = 1 << 21;

/// 軌道を打ち切ったときの説明
pub fn orbit_cut_note() -> String {
    format!("深い拡大の基準の軌道は {} 回で打ち切りました（メモリの守り）。それより多く回ってから飛んでいく点は、内側の色になります", ORBIT_MAX_POINTS - 1)
}

/// 中心 $c$ の基準の軌道（文書 3 の K2 の 3）: $Z_0 = S(C)$ から $N$ 回まで、脱出したらそこまで（[`ORBIT_MAX_POINTS`] 点で打ち切る）
pub fn reference_orbit(bp: &BigPoly, c: &BigC, max_iter: u32, radius: f64) -> Orbit {
    reference_orbit_upto(bp, c, max_iter, radius, ORBIT_MAX_POINTS)
}

/// [`reference_orbit`] の中身（`points` 点で打ち切る。テストで小さくして打ち切りを確かめる）
pub fn reference_orbit_upto(bp: &BigPoly, c: &BigC, max_iter: u32, radius: f64, points: usize) -> Orbit {
    let step = bp.at(c);
    let z0 = bp.start(c);
    let r2max = radius * radius;
    let mut z = z0.clone();
    let cut = (max_iter as usize).saturating_add(1) > points.max(1);
    let max_iter = max_iter.min(u32::try_from(points.max(1) - 1).unwrap_or(u32::MAX));
    let mut o = Orbit { z: Vec::new(), d: Vec::new(), zx: Vec::new(), dx: Vec::new(), escaped: false, cut: false };
    for m in 0..=max_iter {
        let zc = z.to_c();
        o.z.push(zc);
        o.zx.push(CExp::of_big(&z));
        if m == 0 {
            o.d.push(C::new(0.0, 0.0));
            o.dx.push(CExp::ZERO);
        } else {
            let d = z.sub(&z0);
            o.d.push(d.to_c());
            o.dx.push(CExp::of_big(&d));
        }
        if !(zc.norm_sqr() <= r2max) {
            o.escaped = true;
            return o;
        }
        if m < max_iter {
            z = step.apply(&z);
        }
    }
    o.cut = cut;
    o
}

/// 差の式（文書 3 の K2 の 2）: $\delta_{n+1} = \sum b_{pq}(Z_n)\,\delta_n^{\,p} e^{q}$、$\delta_0 = \sum \sigma_q e^q$
#[derive(Clone, Debug)]
pub struct DeltaPoly {
    /// $(p, q, \beta)$: $b_{pq}(Z) = \sum_i \beta_i Z^i$（$\beta$ がすべて 0 の項は持たない）
    pub terms: Vec<(u32, u32, Vec<C>)>,
    /// $(q, \sigma_q)$（$q \ge 1$）
    pub start: Vec<(u32, C)>,
}

fn binom(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64).round()
}

/// 中心 $C$ での差の式の係数を高い精度で計算する道具（[`delta_poly`] と GPU の [`delta_coefs`] で共有）
struct CoefAt<'a> {
    rule: &'a PolyRule,
    /// $C^0, C^1, \ldots$
    cp: Vec<BigC>,
    bits: usize,
}

impl<'a> CoefAt<'a> {
    fn new(rule: &'a PolyRule, center: &BigC, bits: usize) -> Self {
        let dc = rule.a[0].len() - 1;
        CoefAt { rule, cp: powers(center, dc.max(rule.s.len() - 1), bits), bits }
    }
    fn num(&self, x: f64) -> BigC {
        BigC { re: BigFloat::from_f64(x, self.bits), im: BigFloat::zero(self.bits) }
    }
    /// $\sum_{k \ge q} r_k \binom{k}{q} C^{k-q}$
    fn shifted(&self, row: &[QC], q: usize) -> BigC {
        let mut acc = BigC::zero(self.bits);
        for (k, a) in row.iter().enumerate().skip(q) {
            if !a.is_zero() {
                acc = acc.add(&a.to_big(self.bits).mul(&self.num(binom(k, q))).mul(&self.cp[k - q]));
            }
        }
        acc
    }
    /// 項 $(p, q)$ の $\beta_i = \binom{i+p}{p} \sum_{k \ge q} a_{i+p,k} \binom{k}{q} C^{k-q}$（f64 に丸める）
    fn beta(&self, p: usize, q: usize, i: usize) -> C {
        self.shifted(&self.rule.a[i + p], q).mul(&self.num(binom(i + p, p))).to_c()
    }
    /// 初項のずれの $\sigma_q$
    fn sigma(&self, q: usize) -> C {
        self.shifted(&self.rule.s, q).to_c()
    }
}

/// 中心 $C$ での差の式。$\beta_i = \binom{i+p}{p} \sum_{k \ge q} a_{i+p,k} \binom{k}{q} C^{k-q}$ を精度 `bits` で計算して f64 に丸める
pub fn delta_poly(rule: &PolyRule, center: &BigC, bits: usize) -> DeltaPoly {
    let dz = rule.deg_z();
    let dc = rule.a[0].len() - 1;
    let at = CoefAt::new(rule, center, bits);
    let mut terms = Vec::new();
    for p in 0..=dz {
        for q in 0..=dc {
            if p == 0 && q == 0 {
                continue;
            }
            let beta: Vec<C> = (0..=dz - p).map(|i| at.beta(p, q, i)).collect();
            if beta.iter().any(|b| *b != C::new(0.0, 0.0)) {
                terms.push((p as u32, q as u32, beta));
            }
        }
    }
    let start = (1..rule.s.len()).map(|q| (q as u32, at.sigma(q))).filter(|(_, s)| *s != C::new(0.0, 0.0)).collect();
    DeltaPoly { terms, start }
}

// ---- 指数を分けた数 ----

/// $2^k$（$-1022 \le k \le 1023$）
fn pow2(k: i64) -> f64 {
    f64::from_bits(((k + 1023) as u64) << 52)
}

/// $x \cdot 2^k$（範囲の外は 0・無限大）
fn ldexp(x: f64, k: i64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    if k > 2200 {
        return x * f64::INFINITY;
    }
    if k < -2200 {
        return x * 0.0;
    }
    let (mut x, mut k) = (x, k);
    while k > 1023 {
        x *= pow2(1023);
        k -= 1023;
    }
    while k < -1022 {
        x *= pow2(-1022);
        k += 1022;
    }
    x * pow2(k)
}

/// $\lfloor \log_2 a \rfloor$（$a > 0$ の有限の数）
fn ilogb(a: f64) -> i64 {
    let e = ((a.to_bits() >> 52) & 0x7ff) as i64;
    if e == 0 {
        ilogb(a * pow2(64)) - 64
    } else {
        e - 1023
    }
}

/// 指数を分けた複素数 $m \cdot 2^{e}$（$m$ は f64 の複素数で $\max(\lvert \operatorname{Re} m\rvert, \lvert \operatorname{Im} m\rvert) \in [1, 2)$。0 は $m = 0$）。
/// f64 の範囲（$10^{\pm 308}$）を超える小ささでも、仮数の 53 ビットを保つ（文書 3 の K2 の 5。K3 の GPU の `vec2` の仮数 + `int` の指数と同じ形）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CExp {
    pub m: C,
    pub e: i64,
}

impl CExp {
    pub const ZERO: CExp = CExp { m: C::new(0.0, 0.0), e: 0 };

    /// $m \cdot 2^e$ をそろえた形に
    pub fn new(m: C, e: i64) -> Self {
        let a = m.re.abs().max(m.im.abs());
        if a == 0.0 {
            return Self::ZERO;
        }
        if !a.is_finite() {
            return CExp { m, e };
        }
        let k = ilogb(a);
        CExp { m: C::new(ldexp(m.re, -k), ldexp(m.im, -k)), e: e + k }
    }

    /// 高い精度の数の組から（それぞれ上の 53 ビット）
    pub fn of_big(z: &BigC) -> Self {
        let (mr, er) = z.re.to_fexp();
        let (mi, ei) = z.im.to_fexp();
        // 0 の成分（指数は 0 と返る）で、もう片方の小さな成分の指数を 0 に引き上げない（文書 3 の K3 で直した。実軸の上の Z_m など）
        let e = match (mr == 0.0, mi == 0.0) {
            (true, true) => return CExp::ZERO,
            (true, false) => ei,
            (false, true) => er,
            (false, false) => er.max(ei),
        };
        CExp::new(C::new(ldexp(mr, er - e), ldexp(mi, ei - e)), e)
    }

    /// 高い精度の数の組に（ちょうど。`bits` が 53 以上なら）
    pub fn to_big(&self, bits: usize) -> BigC {
        let one = |x: f64| {
            if x == 0.0 {
                return BigFloat::zero(bits);
            }
            let (m, e) = BigFloat::from_f64(x, 64).parts();
            BigFloat::from_parts(m, e + self.e as isize, bits)
        };
        BigC { re: one(self.m.re), im: one(self.m.im) }
    }

    /// $\log_2 \lvert\cdot\rvert$ のおよその値（0 なら $-\infty$）
    pub fn log2(&self) -> f64 {
        if self.m == C::new(0.0, 0.0) {
            f64::NEG_INFINITY
        } else {
            self.e as f64 + self.m.norm().log2()
        }
    }
}

/// 摂動法のずれの数の型（f64 の複素数か、指数を分けた数 [`CExp`]）
pub trait Delta: Copy {
    fn zero() -> Self;
    fn of(c: C) -> Self;
    fn to_c(self) -> C;
    fn add(self, o: Self) -> Self;
    fn mul(self, o: Self) -> Self;
    fn scale(self, c: C) -> Self;
    /// $\lvert \text{self}\rvert < \lvert o\rvert$
    fn smaller(self, o: Self) -> bool;
}

impl Delta for C {
    fn zero() -> Self {
        C::new(0.0, 0.0)
    }
    fn of(c: C) -> Self {
        c
    }
    fn to_c(self) -> C {
        self
    }
    fn add(self, o: Self) -> Self {
        self + o
    }
    fn mul(self, o: Self) -> Self {
        self * o
    }
    fn scale(self, c: C) -> Self {
        self * c
    }
    fn smaller(self, o: Self) -> bool {
        let (a, b) = (self.norm_sqr(), o.norm_sqr());
        if a > 1e-250 || b > 1e-250 {
            a < b
        } else {
            // 2 乗が f64 の下に落ちる小ささ: 2^600 倍してから比べる
            let s = pow2(600);
            (self * s).norm_sqr() < (o * s).norm_sqr()
        }
    }
}

impl Delta for CExp {
    fn zero() -> Self {
        CExp::ZERO
    }
    fn of(c: C) -> Self {
        CExp::new(c, 0)
    }
    fn to_c(self) -> C {
        C::new(ldexp(self.m.re, self.e), ldexp(self.m.im, self.e))
    }
    fn add(self, o: Self) -> Self {
        if self.m == C::new(0.0, 0.0) {
            return o;
        }
        if o.m == C::new(0.0, 0.0) {
            return self;
        }
        let (big, small) = if self.e >= o.e { (self, o) } else { (o, self) };
        let d = big.e - small.e;
        if d > 110 {
            return big;
        }
        CExp::new(big.m + small.m * pow2(-d), big.e)
    }
    fn mul(self, o: Self) -> Self {
        CExp::new(self.m * o.m, self.e + o.e)
    }
    fn scale(self, c: C) -> Self {
        self.mul(CExp::of(c))
    }
    fn smaller(self, o: Self) -> bool {
        if o.m == C::new(0.0, 0.0) {
            return false;
        }
        if self.m == C::new(0.0, 0.0) {
            return true;
        }
        let d = self.e - o.e;
        if d > 4 {
            return false;
        }
        if d < -4 {
            return true;
        }
        self.m.norm_sqr() * pow2(2 * d) < o.m.norm_sqr()
    }
}

// ---- 画素ごとの摂動法 ----

/// 1 画素の結果
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelOut {
    /// 脱出した回数 $n$（脱出しなければ None）
    pub n: Option<u32>,
    /// 脱出したときの $\lvert z_n\rvert^2$（なめらかな色）
    pub r2: f64,
    /// リベースの回数（軌道の終わりに来た分も含む）
    pub rebases: u32,
}

/// 1 画素の摂動法（文書 3 の K2 の 4）。$e$ は画素と中心の差。`rebase` を切ると、$\lvert z - Z_0\rvert < \lvert\delta\rvert$ のリベースをしない
/// （軌道の終わりに来たときは、続けられないのでいつも取り替える。物差しで、リベースが効いているかを見る）
pub fn perturb_pixel<T: Delta>(orbit: &Orbit, dp: &DeltaPoly, e: T, max_iter: u32, radius: f64, rebase: bool) -> PixelOut {
    let r2max = radius * radius;
    let pmax = dp.terms.iter().map(|t| t.0).max().unwrap_or(0) as usize;
    let qmax = dp.terms.iter().map(|t| t.1).chain(dp.start.iter().map(|s| s.0)).max().unwrap_or(0) as usize;
    let mut epow = vec![T::of(C::new(1.0, 0.0)); qmax + 1];
    for q in 1..=qmax {
        epow[q] = if q == 1 { e } else { epow[q - 1].mul(e) };
    }
    let mut delta = dp.start.iter().fold(T::zero(), |acc, (q, s)| acc.add(epow[*q as usize].scale(*s)));
    let mut dpow = vec![T::of(C::new(1.0, 0.0)); pmax + 1];
    let last = orbit.z.len() - 1;
    let mut m = 0usize;
    let mut rebases = 0;
    for n in 0..=max_iter {
        let z = orbit.z[m] + delta.to_c();
        let r2 = z.norm_sqr();
        if !(r2 <= r2max) {
            return PixelOut { n: Some(n), r2, rebases };
        }
        if n == max_iter {
            break;
        }
        // 打ち切った軌道（文書 3 の K4）の終わり: 先へ進めないので、脱出しない点にする
        if m == last && orbit.cut {
            break;
        }
        // リベース（Zhuoran 2021）: z − Z₀ = (Z_m − Z₀) + δ
        if m == last || rebase {
            let zd = T::of(orbit.d[m]).add(delta);
            if m == last || zd.smaller(delta) {
                delta = zd;
                m = 0;
                rebases += 1;
            }
        }
        for p in 1..=pmax {
            dpow[p] = if p == 1 { delta } else { dpow[p - 1].mul(delta) };
        }
        let zm = orbit.z[m];
        let mut next = T::zero();
        for (p, q, beta) in &dp.terms {
            // b_pq(Z_m)（ホーナー法）
            let b = beta.iter().rev().fold(C::new(0.0, 0.0), |acc, c| acc * zm + c);
            let t = match (*p, *q) {
                (0, q) => epow[q as usize].scale(b),
                (p, 0) => dpow[p as usize].scale(b),
                (p, q) => dpow[p as usize].mul(epow[q as usize]).scale(b),
            };
            next = next.add(t);
        }
        delta = next;
        m += 1;
    }
    PixelOut { n: None, r2: 0.0, rebases }
}

/// 深い拡大の 1 つの表示範囲の準備（基準の軌道と差の式）
pub struct Deep {
    /// 基準軌道の生成時間（比較用、ミリ秒）
    pub orbit_ms: f64,
    pub orbit: Orbit,
    pub dp: DeltaPoly,
    pub max_iter: u32,
    pub radius: f64,
    /// ずれを指数を分けた数で持つか（幅が $10^{-290}$ より細かい）
    pub ext: bool,
    /// リベースをするか（物差しで切って比べる）
    pub rebase: bool,
    /// 中心の精度（ビット）
    pub bits: usize,
    /// 中心 $C$（精度 `bits`。GPU の差の式の係数 [`delta_coefs`] に使う）
    pub center: BigC,
}

impl Deep {
    /// 中心 (re, im)（10 進の文字列）・幅 $m \cdot 10^k$（縦横の小さいほう）の表示範囲の準備
    pub fn new(rule: &PolyRule, re: &str, im: &str, width_mant: f64, width_exp: i32, max_iter: u32, radius: f64) -> Result<Deep, String> {
        let big = |s: &str| s.trim().replace('−', "-").parse::<f64>().unwrap_or(0.0).abs();
        let bits = bits_for_width(width_mant, width_exp, big(re).max(big(im)).max(1.0).log2());
        let center = BigC::parse(re, im, bits)?;
        let bp = BigPoly::new(rule, bits);
        let start = crate::timing::now_ms();
        let orbit = reference_orbit(&bp, &center, max_iter, radius);
        let orbit_ms = crate::timing::now_ms() - start;
        if orbit.cut {
            crate::expand::add_note(&orbit_cut_note());
        }
        let dp = delta_poly(rule, &center, bits);
        let ext = width_mant.abs().log10() + f64::from(width_exp) < EXT_BELOW_LOG10;
        Ok(Deep { orbit_ms, orbit, dp, max_iter, radius, ext, rebase: true, bits, center })
    }

    /// 中心との差 $e$ の画素
    pub fn pixel(&self, e: CExp) -> PixelOut {
        if self.ext {
            perturb_pixel(&self.orbit, &self.dp, e, self.max_iter, self.radius, self.rebase)
        } else {
            perturb_pixel(&self.orbit, &self.dp, Delta::to_c(e), self.max_iter, self.radius, self.rebase)
        }
    }
}

/// 深い拡大の回数（文書 3 の D9・K4）: 幅 $w = m \cdot 10^{k}$（`width_mant` は画面の座標の幅。f64 の範囲を超える深さでも）で
/// $\max\!\left(N,\ \left\lceil 64\left(1 + \log_2 \frac{3}{w}\right)\right\rceil\right)$。深く拡大すると、境目の近くの点が飛んでいくまでの回数が増えるため
/// （幅 $10^{-30}$ で 6,544 回、$10^{-100}$ で 21,426 回、$10^{-1000}$ で 212,769 回）。上限は付けない（`u32` に収まる所まで）
pub fn deep_iterations(max_iter: u32, width_mant: f64, width_exp: i32) -> u32 {
    let m = width_mant.abs();
    if !(m > 0.0 && m.is_finite()) {
        return max_iter;
    }
    let l = 3f64.log2() - m.log2() - f64::from(width_exp) * std::f64::consts::LOG2_10;
    let auto = (64.0 * (1.0 + l)).ceil();
    if auto.is_finite() && auto > f64::from(max_iter) {
        auto.min(f64::from(u32::MAX)) as u32
    } else {
        max_iter
    }
}

/// 脱出した回数と $\lvert z_n\rvert^2$ から、なめらかにした回数 $\nu$（[`crate::fractal`] の F0 の `smooth` と同じ式）
fn smooth(n: u32, r2: f64, radius: f64, degree: u32) -> f32 {
    if degree < 2 || radius <= 1.0 || !r2.is_finite() {
        return n as f32;
    }
    let ratio = 0.5 * r2.ln() / radius.ln();
    (f64::from(n) + 1.0 - ratio.ln() / f64::from(degree).ln()) as f32
}

/// 深い拡大の画像（文書 3 の K2。CPU の摂動法）。表示範囲 `local` は「中心 (re, im) からのずれ ÷ $10^k$」の座標（[`crate::DeepView`]）。
/// 画素の値は [`EscapeRaster::nu`] と同じ（脱出しなければ $-1$）。範囲は `local` のまま返す
#[allow(clippy::too_many_arguments)]
pub fn deep_raster(rule: &EscapeRule, re: &str, im: &str, k: i32, local: [f64; 4], w: usize, h: usize, max_iter: u32, radius: f64, degree: u32) -> Result<EscapeRaster, String> {
    let deep = deep_for(rule, re, im, k, local, max_iter, radius)?;
    Ok(deep_image(&deep, k, local, w, h, radius, degree))
}

fn deep_for(rule: &EscapeRule, re: &str, im: &str, k: i32, local: [f64; 4], max_iter: u32, radius: f64) -> Result<Deep, String> {
    let poly = poly_rule(rule)?;
    let width = (local[1] - local[0]).abs().min((local[3] - local[2]).abs());
    Deep::new(&poly, re, im, width, k, max_iter, radius)
}

fn deep_image(deep: &Deep, k: i32, local: [f64; 4], w: usize, h: usize, radius: f64, degree: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = local;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    // 10^k を指数を分けた形で（f64 の範囲を超える k でも）
    let (sm, se) = BigFloat::parse(&format!("1e{k}"), 64).map_or((1.0, 0), |b| b.to_fexp());
    let mut nu = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            let x = x0 + (i as f64 + 0.5) * dx;
            let out = deep.pixel(CExp::new(C::new(x * sm, y * sm), se));
            nu.push(out.n.map_or(-1.0, |n| smooth(n, out.r2, radius, degree)));
        }
    }
    EscapeRaster { w, h, rect: local, nu }
}

/// 深い拡大の予備の画像（`plot` が使う。K1 の f64 の画像の代わり）。画素の数は F4 の予備の画像と同じく計算の時間で決める
/// （縦横 1/16 で時間を測り、残りの時間（約 1 秒）で作れる数。基準の軌道は 1 回だけ作る）
#[allow(clippy::too_many_arguments)]
pub fn deep_fallback(rule: &EscapeRule, re: &str, im: &str, k: i32, local: [f64; 4], max_iter: u32, radius: f64, degree: u32) -> Result<EscapeRaster, String> {
    let t0 = crate::timing::now_ms();
    let deep = deep_for(rule, re, im, k, local, max_iter, radius)?;
    let (w, h) = crate::fractal::fallback_size(local);
    let (pw, ph) = ((w / 16).max(4), (h / 16).max(4));
    let t1 = crate::timing::now_ms();
    let probe = deep_image(&deep, k, local, pw, ph, radius, degree);
    let ms = (crate::timing::now_ms() - t1).max(1e-3);
    let probe_px = (pw * ph) as f64;
    let left = crate::fractal::NEWTON_FALLBACK_MS - (crate::timing::now_ms() - t0);
    let px = (probe_px * left.max(0.0) / ms).min((w * h) as f64);
    if px < 2.0 * probe_px {
        return Ok(probe);
    }
    let scale = (px / (w * h) as f64).sqrt();
    let (fw, fh) = (((w as f64 * scale).round() as usize).max(pw), ((h as f64 * scale).round() as usize).max(ph));
    Ok(deep_image(&deep, k, local, fw, fh, radius, degree))
}

// ---- 摂動法を GPU に（文書 3 の K3）----
//
// GPU（web/src/lib/deepGpu.ts）は、K2 の画素ごとの摂動法（[`perturb_pixel`]）を 32 ビットで回す。
// 計算エンジンが作るのは、差の式の GLSL（[`delta_glsl`]。中心によらない形）と、中心で決まる係数（[`delta_coefs`]。uniform）と、
// 基準の軌道のテクスチャ（[`gpu_orbit`]）。ずれは、幅が $10^{-30}$ より粗ければ `vec2`、細かければ「`vec2` の仮数 + 指数」（`vec3` の z に指数）。

/// 差の式の形（GLSL の組み立て用）: 規則の係数のどれが 0 かだけで決まり、中心 $C$ にもスライダーの値にもよらない
/// （中心を動かしても、0 でないスライダーを動かしても、GLSL を作り直さない）
#[derive(Clone, Debug, PartialEq)]
pub struct DeltaShape {
    /// $(p, q, I)$: $b_{pq}(Z) = \sum_{i \in I} \beta_i Z^i$。$I$ は、ある $k \ge q$ で $a_{i+p,k} \ne 0$ になる $i$（昇順）
    pub terms: Vec<(u32, u32, Vec<u32>)>,
    /// $\sigma_q$ が 0 でありうる $q \ge 1$（ある $k \ge q$ で $s_k \ne 0$）
    pub start: Vec<u32>,
}

impl DeltaShape {
    /// uniform の `uBeta` の数（項ごとの $I$ の数の和）
    pub fn beta_count(&self) -> usize {
        self.terms.iter().map(|t| t.2.len()).sum()
    }
}

/// 規則の差の式の形（文書 3 の K3 の 2）
pub fn delta_shape(rule: &PolyRule) -> DeltaShape {
    let dz = rule.deg_z();
    let dc = rule.a[0].len() - 1;
    let nz = |row: &[QC], q: usize| row.iter().skip(q).any(|a| !a.is_zero());
    let mut terms = Vec::new();
    for p in 0..=dz {
        for q in 0..=dc {
            if p == 0 && q == 0 {
                continue;
            }
            let is: Vec<u32> = (0..=dz - p).filter(|&i| nz(&rule.a[i + p], q)).map(|i| i as u32).collect();
            if !is.is_empty() {
                terms.push((p as u32, q as u32, is));
            }
        }
    }
    let start = (1..rule.s.len()).filter(|&q| nz(&rule.s, q)).map(|q| q as u32).collect();
    DeltaShape { terms, start }
}

/// 中心 $C$ での差の式の係数を、形 `shape` の順に（$\beta$ は項ごとに $I$ の昇順、$\sigma$ は `start` の順）。値は [`delta_poly`] と同じ
pub fn delta_coefs(rule: &PolyRule, shape: &DeltaShape, center: &BigC, bits: usize) -> (Vec<C>, Vec<C>) {
    let at = CoefAt::new(rule, center, bits);
    let mut beta = Vec::with_capacity(shape.beta_count());
    for (p, q, is) in &shape.terms {
        for &i in is {
            beta.push(at.beta(*p as usize, *q as usize, i as usize));
        }
    }
    let sigma = shape.start.iter().map(|&q| at.sigma(q as usize)).collect();
    (beta, sigma)
}

/// GLSL の書き方（ふつうの `vec2` か、指数を分けた `vec3`）。関数は材質（deepGpu.ts の `DEEP_X`）が持つ
struct Dialect {
    ty: &'static str,
    zero: &'static str,
    ext: bool,
}

impl Dialect {
    fn mul(&self, a: &str, b: &str) -> String {
        if self.ext {
            format!("xMul({a}, {b})")
        } else {
            format!("dMul({a}, {b})")
        }
    }
    /// 係数（uniform の vec2）を掛ける
    fn scale(&self, a: &str, c: &str) -> String {
        if self.ext {
            format!("xScale({a}, {c})")
        } else {
            format!("dMul({a}, {c})")
        }
    }
    fn add(&self, a: &str, b: &str) -> String {
        if self.ext {
            format!("xAdd({a}, {b})")
        } else {
            format!("{a} + {b}")
        }
    }
    /// 係数（uniform の vec2）をこの書き方の数に
    fn of(&self, c: &str) -> String {
        if self.ext {
            format!("xOf({c})")
        } else {
            c.to_string()
        }
    }
}

/// 累乗 $x^1, \ldots, x^n$ の変数（`x`、`x2`、…）を作る文
fn power_lines(out: &mut String, d: &Dialect, x: &str, n: u32) {
    for k in 2..=n {
        let prev = if k == 2 { x.to_string() } else { format!("{x}{}", k - 1) };
        out.push_str(&format!("  {} {x}{k} = {};\n", d.ty, d.mul(&prev, x)));
    }
}

fn power_name(x: &str, k: u32) -> String {
    if k == 1 {
        x.to_string()
    } else {
        format!("{x}{k}")
    }
}

/// 差の式の関数（`fDelta`・`xDelta`）と初項のずれ（`fDelta0`・`xDelta0`）の本体
fn delta_fn(out: &mut String, shape: &DeltaShape, d: &Dialect) {
    let (name, name0) = if d.ext { ("xDelta", "xDelta0") } else { ("fDelta", "fDelta0") };
    let ty = d.ty;
    let pmax = shape.terms.iter().map(|t| t.0).max().unwrap_or(0);
    let qmax = shape.terms.iter().map(|t| t.1).max().unwrap_or(0);
    // 1 つの係数だけの項で使う Z の累乗
    let zmax = shape.terms.iter().filter(|t| t.2.len() == 1).map(|t| t.2[0]).max().unwrap_or(0);
    out.push_str(&format!("{ty} {name}({ty} Z, {ty} d, {ty} e) {{\n"));
    power_lines(out, d, "d", pmax);
    power_lines(out, d, "e", qmax);
    power_lines(out, d, "Z", zmax);
    out.push_str(&format!("  {ty} r = {};\n", d.zero));
    let mut k = 0usize;
    for (p, q, is) in &shape.terms {
        let x = match (*p, *q) {
            (0, q) => power_name("e", q),
            (p, 0) => power_name("d", p),
            (p, q) => d.mul(&power_name("d", p), &power_name("e", q)),
        };
        out.push_str(&format!("  // δ^{p} e^{q}\n"));
        let term = if is.len() == 1 {
            let i = is[0];
            let y = if i == 0 { x } else { d.mul(&power_name("Z", i), &x) };
            let t = d.scale(&y, &format!("uBeta[{k}]"));
            k += 1;
            t
        } else {
            // ホーナー法: b = Σ β_i Z^i
            let first = k;
            k += is.len();
            let imax = *is.last().expect("項");
            out.push_str(&format!("  {{\n    {ty} b = {};\n", d.of(&format!("uBeta[{}]", first + is.len() - 1))));
            for i in (0..imax).rev() {
                out.push_str(&format!("    b = {};\n", d.mul("b", "Z")));
                if let Some(pos) = is.iter().position(|&j| j == i) {
                    out.push_str(&format!("    b = {};\n", d.add("b", &d.of(&format!("uBeta[{}]", first + pos)))));
                }
            }
            out.push_str(&format!("    r = {};\n  }}\n", d.add("r", &d.mul("b", &x))));
            continue;
        };
        out.push_str(&format!("  r = {};\n", d.add("r", &term)));
    }
    out.push_str("  return r;\n}\n");
    // 初項のずれ δ₀ = Σ σ_q e^q
    out.push_str(&format!("{ty} {name0}({ty} e) {{\n"));
    power_lines(out, d, "e", shape.start.iter().copied().max().unwrap_or(0));
    out.push_str(&format!("  {ty} r = {};\n", d.zero));
    for (j, q) in shape.start.iter().enumerate() {
        out.push_str(&format!("  r = {};\n", d.add("r", &d.scale(&power_name("e", *q), &format!("uSigma[{j}]")))));
    }
    out.push_str("  return r;\n}\n");
}

/// 差の式の GLSL（文書 3 の 2.5 の `fDelta`。K3 の 2）: `vec2 fDelta(vec2 Z, vec2 d, vec2 e)`（ふつうの数）・
/// `vec3 xDelta(vec3 Z, vec3 d, vec3 e)`（指数を分けた数）と、初項のずれ `fDelta0(e)`・`xDelta0(e)`。
/// 係数は uniform の `uBeta`・`uSigma`（[`delta_coefs`] の順）。複素数の掛け算 `dMul` と指数を分けた数の `xMul`・`xAdd`・`xScale`・`xOf`・`X_ZERO` は材質が持つ
pub fn delta_glsl(shape: &DeltaShape) -> String {
    let mut out = String::from("// 差の式（文書 3 の K3。core/src/perturb.rs の delta_glsl が作る）\n");
    // ふつうの数（vec2）で回すのは |δ| ≥ 2^{D_PLAIN_EXP} のときだけ（δ の最高次 δ^p が f32 の正規の数 2^{-126} の上に残る）
    let pmax = shape.terms.iter().map(|t| t.0).max().unwrap_or(1).max(1);
    out.push_str(&format!("#define D_PLAIN_EXP {:.1}\n", -(120.0 / f64::from(pmax)).floor()));
    let nb = shape.beta_count();
    if nb > 0 {
        out.push_str(&format!("uniform vec2 uBeta[{nb}];\n"));
    }
    if !shape.start.is_empty() {
        out.push_str(&format!("uniform vec2 uSigma[{}];\n", shape.start.len()));
    }
    delta_fn(&mut out, shape, &Dialect { ty: "vec2", zero: "vec2(0.0)", ext: false });
    delta_fn(&mut out, shape, &Dialect { ty: "vec3", zero: "X_ZERO", ext: true });
    out
}

/// 指数を分けた数の 0 を GPU で表す指数（`X_ZERO` の z。足し算で必ず小さいほうになる）
pub const GPU_ZERO_EXP: f32 = -1e30;

/// 基準の軌道 1 点あたりの texel の数（RGBA32F。0: $Z_m$・$Z_m - Z_0$ の f32、1: 両方の仮数、2: 両方の指数）
pub const GPU_TEXELS: usize = 3;
/// 軌道のテクスチャの横の texel の数（$4096 \times \lceil 3(M+1)/4096 \rceil$）
pub const GPU_ORBIT_WIDTH: usize = 4096;

/// 指数を分けた数を f32 の仮数と指数に（仮数は丸めた後も $[1, 2)$ に。0 は仮数 0・指数 [`GPU_ZERO_EXP`]）
fn cexp_f32(x: CExp) -> ([f32; 2], f32) {
    if x.m == C::new(0.0, 0.0) {
        return ([0.0, 0.0], GPU_ZERO_EXP);
    }
    let (mut re, mut im, mut e) = (x.m.re as f32, x.m.im as f32, x.e);
    if re.abs().max(im.abs()) >= 2.0 {
        re *= 0.5;
        im *= 0.5;
        e += 1;
    }
    ([re, im], e as f32)
}

/// 基準の軌道のテクスチャ（文書 3 の K3 の 1）: 点 $m$ ごとに RGBA の 3 texel（[`GPU_TEXELS`]）。
/// 0 は $(Z_m, Z_m - Z_0)$ の f32（ふつうの数の道。f32 の下に落ちる小ささは 0）、1 はそれぞれの仮数、2 はそれぞれの指数（指数を分けた数の道）。
/// 長さは $4096$ の倍数に 0 で埋める
pub fn gpu_orbit(orbit: &Orbit) -> Vec<f32> {
    let n = orbit.z.len() * GPU_TEXELS * 4;
    let mut out = Vec::with_capacity(n.div_ceil(GPU_ORBIT_WIDTH * 4) * GPU_ORBIT_WIDTH * 4);
    for m in 0..orbit.z.len() {
        let (z, d) = (orbit.z[m], orbit.d[m]);
        out.extend([z.re as f32, z.im as f32, d.re as f32, d.im as f32]);
        let (zm, ze) = cexp_f32(orbit.zx[m]);
        let (dm, de) = cexp_f32(orbit.dx[m]);
        out.extend([zm[0], zm[1], dm[0], dm[1]]);
        out.extend([ze, de, 0.0, 0.0]);
    }
    out.resize(n.div_ceil(GPU_ORBIT_WIDTH * 4).max(1) * GPU_ORBIT_WIDTH * 4, 0.0);
    out
}

/// 深い拡大を GPU で描く材料（文書 3 の K3）。中心 (re, im)・回数の上限・脱出半径で決まり、画面を動かしても（中心を作り直すまで）同じ
#[derive(Clone, Debug)]
pub struct DeepGpu {
    /// 基準軌道の生成時間（比較用、ミリ秒）
    pub orbit_ms: f64,
    /// 差の式の GLSL（[`delta_glsl`]。中心によらない）
    pub glsl: String,
    /// 軌道のテクスチャ（[`gpu_orbit`]）
    pub orbit: Vec<f32>,
    /// 軌道の点の数 $M + 1$（脱出したら、その脱出した値まで）
    pub len: usize,
    /// 基準の点が脱出したか
    pub escaped: bool,
    /// 軌道を打ち切ったか（[`Orbit::cut`]。GPU は軌道の終わりに来た画素を脱出しない点にする）
    pub cut: bool,
    /// uniform の `uBeta`・`uSigma`（[`delta_coefs`]）
    pub beta: Vec<C>,
    pub sigma: Vec<C>,
    /// 画面の座標の単位 $10^k = s_m \cdot 2^{s_e}$（$s_m \in [0.5, 1)$。f64 の範囲を超える $k$ でも）
    pub scale: (f64, i64),
}

impl DeepGpu {
    /// 準備した表示範囲（[`Deep`]）から
    pub fn new(rule: &PolyRule, deep: &Deep, k: i32) -> DeepGpu {
        let shape = delta_shape(rule);
        let (beta, sigma) = delta_coefs(rule, &shape, &deep.center, deep.bits);
        let scale = BigFloat::parse(&format!("1e{k}"), 64).map_or((1.0, 0), |b| b.to_fexp());
        DeepGpu { orbit_ms: deep.orbit_ms, glsl: delta_glsl(&shape), orbit: gpu_orbit(&deep.orbit), len: deep.orbit.z.len(), escaped: deep.orbit.escaped, cut: deep.orbit.cut, beta, sigma, scale }
    }

    /// uniform の値（`uBeta` の Re, Im の並びの後に `uSigma` の Re, Im の並び）
    pub fn coefs_f32(&self) -> Vec<f32> {
        self.beta.iter().chain(&self.sigma).flat_map(|c| [c.re as f32, c.im as f32]).collect()
    }
}

/// 深い拡大を GPU で描く材料を作る（`plot` が使う。K2 の [`deep_fallback`] の代わり）。表示範囲 `local` は中心からのずれ ÷ $10^k$ の座標で、
/// 幅（中心の精度を決める）にだけ使う。多項式でない規則は [`NOT_POLYNOMIAL`]
pub fn deep_gpu(rule: &EscapeRule, re: &str, im: &str, k: i32, local: [f64; 4], max_iter: u32, radius: f64) -> Result<DeepGpu, String> {
    let poly = poly_rule(rule)?;
    let width = (local[1] - local[0]).abs().min((local[3] - local[2]).abs());
    let deep = Deep::new(&poly, re, im, width, k, max_iter, radius)?;
    Ok(DeepGpu::new(&poly, &deep, k))
}
