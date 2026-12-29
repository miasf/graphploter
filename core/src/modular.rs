//! 整数の余りの正確な計算。$5^{100}\bmod7$ を小数で計算すると、べきの下の桁が丸めで消えて、余りが黙って違う数になる。
//!
//! 階乗 $100!\bmod101$ と二項係数 $\binom{100}{50}\bmod7$ も同じ（二項係数は、素数ごとの重複度から）。
//!
//! 整数の和・差・積・べき・階乗・二項係数だけの式は、一歩ごとに余りを取りながら計算する。負のべきは法の下の逆元（$3^{-1}\bmod11=4$）で、
//! 法と互いに素でなければ「逆元がありません」。小数のままで正しい式（途中が全部 2⁵³ まで）には何もしない。
//!
//! - [`fold`]: 式を読むとき（数だけの式。2⁵³ を超える整数の字句は、もとの桁の並びを [`Literals`] から引く）
//! - [`value`]: 展開の段（スライダー・番号の入った $a^n\bmod m$）

use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 小数で全部の整数が表せる大きさ
const EXACT: i128 = 1 << 53;
/// 階乗・二項係数を余りで計算する n の目安（掛け算の回数）
const FACTORS: i128 = 10_000_000;

/// 2⁵³ を超える整数の字句（小数に丸めた値, 桁の並び）
pub(crate) type Literals = Vec<(f64, String)>;

/// 式の文の中の、2⁵³ を超える整数の字句
pub(crate) fn literals(src: &str) -> Literals {
    let mut out: Literals = Vec::new();
    for part in src.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        if part.len() < 16 || part.contains('.') {
            continue;
        }
        if let Ok(v) = part.parse::<f64>() {
            if v >= EXACT as f64 && !out.iter().any(|(_, d)| d == part) {
                out.push((v, part.to_string()));
            }
        }
    }
    out
}

/// 途中の値: m で割った余りと、そのままの値（i128 に入る間だけ）
#[derive(Clone, Copy)]
struct Residue {
    rest: i128,
    whole: Option<i128>,
}

struct Reader<'a> {
    m: i128,
    leaf: &'a mut dyn FnMut(&Expr) -> Option<f64>,
    literals: &'a Literals,
    /// 小数の計算では正しくないか（2⁵³ を超えた・逆元を使った）
    needed: bool,
}

/// 整数の式でない
struct NotInteger;

/// 誤りの文か、整数の式でない
type Read<T> = Result<T, Result<String, NotInteger>>;

fn no<T>() -> Read<T> {
    Err(Err(NotInteger))
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// 法 m の逆元
fn inverse(a: i128, m: i128) -> Option<i128> {
    let (mut r0, mut r1, mut s0, mut s1) = (a.rem_euclid(m), m, 1i128, 0i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1, s0, s1) = (r1, r0 - q * r1, s1, s0 - q * s1);
    }
    (r0 == 1).then(|| s0.rem_euclid(m))
}

impl Reader<'_> {
    fn whole(&mut self, v: i128) -> Residue {
        Residue { rest: v.rem_euclid(self.m), whole: Some(v) }
    }

    fn done(&mut self, rest: i128, whole: Option<i128>) -> Residue {
        if whole.is_none_or(|v| v.abs() > EXACT) {
            self.needed = true;
        }
        Residue { rest: rest.rem_euclid(self.m), whole }
    }

    fn number(&mut self, v: f64) -> Read<Residue> {
        if !v.is_finite() || v.fract() != 0.0 {
            return no();
        }
        if v.abs() < EXACT as f64 {
            return Ok(self.whole(v as i128));
        }
        let mut same = self.literals.iter().filter(|(l, _)| *l == v.abs());
        let digits = match (same.next(), same.next()) {
            (Some((_, d)), None) => d.clone(),
            // 丸めると同じになる 2 つの字句は、どちらか分からない
            (Some(_), Some(_)) => return no(),
            // 計算で出た値（ちょうどの整数と信じられるのは 2⁵³ まで）
            (None, _) => return no(),
        };
        self.needed = true;
        let rest = digits.bytes().fold(0i128, |r, b| (r * 10 + (b - b'0') as i128) % self.m);
        let whole = digits.parse::<i128>().ok();
        let negative = v < 0.0;
        Ok(Residue { rest: if negative { (-rest).rem_euclid(self.m) } else { rest }, whole: whole.map(|w| if negative { -w } else { w }) })
    }

    fn read(&mut self, e: &Expr) -> Read<Residue> {
        match e {
            Expr::Num(v) => self.number(*v),
            Expr::Neg(a) => {
                let a = self.read(a)?;
                Ok(self.done(-a.rest, a.whole.map(|v| -v)))
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                let both = a.whole.zip(b.whole);
                Ok(match op {
                    BinOp::Add => self.done(a.rest + b.rest, both.and_then(|(p, q)| p.checked_add(q))),
                    BinOp::Sub => self.done(a.rest - b.rest, both.and_then(|(p, q)| p.checked_sub(q))),
                    _ => self.done(a.rest * b.rest, both.and_then(|(p, q)| p.checked_mul(q))),
                })
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let a = self.read(a)?;
                // 指数は余りでなく、そのままの値が要る
                let Some(n) = self.exponent(b)? else { return no() };
                let mut base = a.rest;
                if n < 0 {
                    self.needed = true;
                    base = match inverse(a.rest, self.m) {
                        Some(v) => v,
                        None => {
                            let g = gcd(a.rest, self.m);
                            return Err(Ok(format!("逆元がありません（{} と {} の最大公約数が {g} です）", a.whole.unwrap_or(a.rest), self.m)));
                        }
                    };
                }
                let (mut k, mut out, mut p) = (n.unsigned_abs(), 1i128.rem_euclid(self.m), base);
                while k > 0 {
                    if k & 1 == 1 {
                        out = out * p % self.m;
                    }
                    p = p * p % self.m;
                    k >>= 1;
                }
                let whole = u32::try_from(n).ok().and_then(|n| a.whole.and_then(|v| v.checked_pow(n)));
                Ok(self.done(out, whole))
            }
            // n! は Γ(n + 1)
            Expr::Call(Func::Gamma, args) if args.len() == 1 => {
                let n = match self.whole_value(&args[0])? {
                    Some(k) if (1..=FACTORS).contains(&k) => k - 1,
                    _ => return self.leaf(e),
                };
                let m = self.m;
                let rest = if n >= m { 0 } else { (2..=n).fold(1 % m, |s, k| s * (k % m) % m) };
                let whole = (n <= 33).then(|| (2..=n).product());
                // Γ の小数の値は、小さい n! でもちょうどの整数にならない（10! mod 11 = 10.0000000005 だった）
                self.needed |= n > 1;
                Ok(self.done(rest, whole))
            }
            Expr::Call(Func::NCr, args) if args.len() == 2 => {
                let (Some(n), Some(k)) = (self.whole_value(&args[0])?, self.whole_value(&args[1])?) else { return self.leaf(e) };
                if !(0..=FACTORS).contains(&n) {
                    return self.leaf(e);
                }
                if !(0..=n).contains(&k) {
                    return Ok(self.whole(0));
                }
                // 素数 p の重複度は、k と n − k を足すときの p 進の繰り上がりの回数（クンマー）
                let carries = |p: i128| {
                    let (mut a, mut b, mut c, mut count) = (k, n - k, 0, 0u32);
                    while a + b + c > 0 {
                        c = i128::from(a % p + b % p + c >= p);
                        count += c as u32;
                        (a, b) = (a / p, b / p);
                    }
                    count
                };
                let (mut rest, mut whole) = (1 % self.m, Some(1i128));
                for p in crate::primes::small_primes(n as u64) {
                    let p = i128::from(p);
                    for _ in 0..carries(p) {
                        rest = rest * (p % self.m) % self.m;
                        whole = whole.and_then(|w| w.checked_mul(p));
                    }
                }
                Ok(self.done(rest, whole))
            }
            _ => self.leaf(e),
        }
    }

    fn leaf(&mut self, e: &Expr) -> Read<Residue> {
        match (self.leaf)(e) {
            Some(v) => self.number(v),
            None => no(),
        }
    }

    /// 余りでない、そのままの値（整数の式で、i128 に入るとき）
    fn whole_value(&mut self, e: &Expr) -> Read<Option<i128>> {
        self.exponent(e)
    }

    fn exponent(&mut self, e: &Expr) -> Read<Option<i128>> {
        // 指数の途中の大きさは、答えの要る・要らないに関係しない
        let needed = self.needed;
        let whole = self.read(e)?.whole;
        self.needed = needed;
        Ok(whole)
    }
}

fn residue(a: &Expr, m: &Expr, literals: &Literals, leaf: &mut dyn FnMut(&Expr) -> Option<f64>) -> Option<Result<f64, String>> {
    let m = {
        let mut r = Reader { m: i64::MAX as i128, leaf, literals, needed: false };
        r.read(m).ok()?.whole?
    };
    // 法が 1 の x mod 1 は小数部分のこと
    if !(2..=EXACT).contains(&m) {
        return None;
    }
    let mut r = Reader { m, leaf, literals, needed: false };
    match r.read(a) {
        Ok(v) => r.needed.then_some(Ok(v.rest as f64)),
        Err(Ok(e)) => Some(Err(e)),
        Err(Err(NotInteger)) => None,
    }
}

/// 数だけの `a mod m` の値。小数の計算で正しければ None（書いた形のまま）
pub(crate) fn fold(a: &Expr, m: &Expr, literals: &Literals) -> Option<Result<f64, String>> {
    residue(a, m, literals, &mut |_| None)
}

/// 式の中に、べきの余り $a^n\bmod m$ で、べきが `var` を使うものがあるか（番号に数を入れてから、余りを取りながら計算する）
pub(crate) fn has_power(e: &Expr, var: &str) -> bool {
    let power = |a: &Expr| {
        let found = std::cell::Cell::new(false);
        a.rewrite(&|n| {
            if matches!(n, Expr::Bin(BinOp::Pow, ..)) && n.uses_var(var) {
                found.set(true);
            }
            None
        });
        found.get()
    };
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        // 3^{100} mod n のように、法だけが番号を使うものも
        if matches!(n, Expr::Call(Func::Mod, args) if args.first().is_some_and(power) || args.first().is_some_and(grows) && args.get(1).is_some_and(|m| m.uses_var(var))) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 展開の段: 葉（スライダー・定義・番号の式）の値を `leaf` で引く
pub(crate) fn value(a: &Expr, m: &Expr, leaf: &mut dyn FnMut(&Expr) -> Option<f64>) -> Option<Result<f64, String>> {
    residue(a, m, &Vec::new(), leaf)
}

/// 小数で計算すると桁が消えることのある式（べき・階乗・二項係数のある整数の式）か
pub(crate) fn grows(e: &Expr) -> bool {
    match e {
        Expr::Bin(BinOp::Pow, ..) | Expr::Call(Func::Gamma | Func::NCr, _) => true,
        Expr::Bin(_, a, b) => grows(a) || grows(b),
        Expr::Neg(a) => grows(a),
        _ => false,
    }
}

/// 展開し終わった式の中の、値の決まる $a\bmod m$（$a$ にべき・階乗・二項係数がある）を、余りを取りながら計算した数にする。
/// 小数で正しければそのまま（全部そうなら None）。スライダーの値は `slider` で引く。
///
/// 前は、展開の要らない式（スライダー $n=5$ の $23^{17}\bmod n$）と、関数の引数に数を入れた式（$f(n)=3^{100}\bmod n$ の $f(7)$）が
/// 小数の計算のまま残り、桁の消えた余り（3 でなく 1）を答えた（検算 qa9）
pub(crate) fn settled(e: &Expr, slider: &dyn Fn(&str) -> Option<f64>) -> Result<Option<Expr>, String> {
    let (hit, wrong) = (std::cell::Cell::new(false), std::cell::RefCell::new(None));
    let out = e.rewrite(&|n| {
        let Expr::Call(Func::Mod, args) = n else { return None };
        let [a, m] = args.as_slice() else { return None };
        if !grows(a) {
            return None;
        }
        let mut leaf = |e: &Expr| if let Expr::Var(v) = e { slider(v) } else { None };
        match residue(a, m, &Vec::new(), &mut leaf)? {
            Ok(v) => {
                hit.set(true);
                Some(Expr::Num(v))
            }
            Err(t) => {
                *wrong.borrow_mut() = Some(t);
                None
            }
        }
    });
    match wrong.into_inner() {
        Some(t) => Err(t),
        None => Ok(hit.get().then_some(out)),
    }
}

/// 文字の入った逆元 $a^{-1}\bmod m$ は、逆元の関数に（厳密値の道も同じ答えになる）
pub(crate) fn inverse_call(a: &Expr, m: &Expr) -> Option<Expr> {
    let Expr::Bin(BinOp::Pow, base, n) = a else { return None };
    let k = match &**n {
        Expr::Neg(k) => match &**k {
            Expr::Num(k) => *k,
            _ => return None,
        },
        Expr::Num(k) => -*k,
        _ => return None,
    };
    if k < 1.0 || k.fract() != 0.0 || *m == Expr::Num(1.0) {
        return None;
    }
    // 座標・媒介変数の逆数は、実数の余りのまま
    if ["x", "y", "z", "w", "t", "u", "v"].iter().any(|v| base.uses_var(v)) {
        return None;
    }
    let one = Expr::Call(Func::ModInv, vec![(**base).clone(), m.clone()]);
    Some(if k == 1.0 { one } else { Expr::Call(Func::Mod, vec![Expr::Bin(BinOp::Pow, Box::new(one), Box::new(Expr::Num(k))), m.clone()]) })
}

#[cfg(test)]
mod tests {
    use crate::parser::{parse, Expr};

    fn number(src: &str) -> f64 {
        match parse(src) {
            Ok(Expr::Num(v)) => v,
            other => panic!("{src}: {other:?}"),
        }
    }

    #[test]
    fn remainders_of_big_powers() {
        // 5^6 ≡ 1 (mod 7)、100 = 6·16 + 4 → 5^4 = 625 = 7·89 + 2
        assert_eq!(number("5^(100)%%7"), 2.0);
        // 7^4 ≡ 1 (mod 10)、222 = 4·55 + 2 → 49
        assert_eq!(number("7^(222)%%10"), 9.0);
        assert_eq!(number("9007199254740993%%2"), 1.0);
        assert_eq!(number("123456789012345678901234567890%%9"), 0.0);
        assert_eq!(number("mod(2^(100)-1,3)"), 0.0);
        assert_eq!(number("(-(5^(100)))%%7"), 5.0);
        assert_eq!(number("3^(-1)%%11"), 4.0);
        assert_eq!(number("3^(-2)%%11"), 5.0);
        assert!(parse("2^(-1)%%4").unwrap_err().message.contains("逆元がありません"));
        // ウィルソンの定理 100! ≡ −1 (mod 101)、100 = 202₇・50 = 101₇ なので C(100, 50) ≡ C(2,1)·C(0,0)·C(2,1) = 4 (mod 7)
        assert_eq!(number("100!%%101"), 100.0);
        assert_eq!(number("(50!*51!)%%53"), 26.0);
        assert_eq!(number("nCr(100,50)%%7"), 4.0);
        assert_eq!(number("nCr(100,50)%%4"), 0.0);
        // 小数で正しい式・整数でない式は、書いた形のまま
        for src in ["17%%5", "x%%3", "0.5%%2", "2^(-1)%%1", "(1/3)%%2", "x^(-1)%%3"] {
            assert!(!matches!(parse(src), Ok(Expr::Num(_))), "{src}");
        }
    }
}
