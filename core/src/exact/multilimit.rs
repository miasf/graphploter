//! 多変数の極限の厳密な判定（計画 `docs/plan-exact-areas.md` の LM3）。
//!
//! 文書 2 の X0（[`crate::multilimit`]）は経路ごとの数値で「存在しません」「どの経路でも L に近づいて見えます」と言う。ここでは証明できるときだけ答える:
//!
//! 1. **存在しない**: 点 $\mathbf a$ を通る経路（直線・べき $y - b = c(x - a)^k$ など。点からのずれを $s \to 0^+$ の多項式で書く）を代入し、
//!    経路の上の 1 変数の極限を厳密に求める。2 本の経路で違う値（有限の値どうし・有限と $\pm\infty$・$+\infty$ と $-\infty$）か、
//!    1 本で振動すれば、極限は存在しない（極限があれば、定義域の中のどの経路でもその値になるため）。
//!    - 中身が有理関数なら、経路の上の分子・分母を $s$ の多項式にして、いちばん低い次数の項で決める。2 変数の直線は傾き $m$ の式
//!      $F(m)$ にする（$\frac{xy}{x^2+y^2}$ は $y = mx$ で $\frac{m}{m^2+1}$）。べきの指数は 2・3 と、分子・分母の項の組がつり合う指数
//!      （$x^4 + y^2$ の $y = cx^2$。ニュートン多角形の辺の傾き）。分母のいちばん低い次数の部分が 0 になる傾き $m_0$ には、
//!      その直線に接する $y - b = m_0(x - a) + c(x - a)^k$ も試す
//!    - そのほかの式は、経路ごとに 1 変数の極限（LM1・LM2。[`super::limit::limit`]）
//!    - 経路の値は、使う前に経路の上の 3 点（$s = 2^{-16}, 2^{-32}, 2^{-48}$）の高い精度の値でも確かめる（定義域の外を通る経路・
//!      $\sqrt{x}$ の $x < 0$ のように値が実数にならない経路は数えない。確かめられない経路も数えない）
//! 2. **存在する**（有理関数だけ）: 点を原点に移した $\frac{N}{D}$ で、
//!    - $D(\mathbf 0) \ne 0$ なら連続なので $\frac{N(\mathbf 0)}{D(\mathbf 0)}$
//!    - $N(\mathbf 0) \ne 0$ で、$D$ の項が全部偶数乗・係数の符号がそろい・各変数だけの項があれば（$x^4 + y^2$）、点の近くで
//!      $D$ はその符号のまま 0 に近づくので $\pm\infty$ に発散（$D$ の低い部分 $y^2$ が定値でなくても言える）
//!    - $D$ のいちばん低い次数 $d$ の同次の部分 $D_d$ が定値（正定値か負定値）なら、点の近くで $\lvert D\rvert \ge c\,r^d$。
//!      $N$ のいちばん低い次数が $d$ より大きければ $\lvert f\rvert \le C r^{\deg N - d} \to 0$。$d$ と同じで $N_d = kD_d$ なら $k$
//!      （$f - k = \frac{N - kD}{D}$ の分子の次数が $d$ より大きい）。$d$ より小さく、$N$ のいちばん低い部分も定値なら $\pm\infty$ に発散
//!    - 定値の判定: 2 変数は $D_d(1, t)$ が実根を持たず次数が $d$（[`super::roots::isolate`]）。3 変数は 2 次ならシルベスターの判定法、
//!      4 次以上は全部の項が偶数乗で係数の符号がそろい、各変数の $d$ 乗の項があるとき
//!    - $\sin$・$e^x$・根号・絶対値の入った式は、点のまわりのテイラー展開と 2 乗で、同じ次数の比べに（[`taylor`]）
//! 3. それ以外は分からない（画面は文書 2 の数値の言葉のまま）
//!
//! 中身がベクトルなら、成分ごと

use super::assume::{self, Assumptions, Props};
use super::ball;
use super::limit::{self, Lim, Point};
use super::mpoly::{Frac, MPoly};
use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{self, Term};
use super::{latex, Budget, Stop};
use crate::parser::Expr;

mod taylor;
pub(crate) use taylor::polynomial_near;

/// 点からのずれの文字（`#` で始まるので入力の名前とぶつからない）
const SHIFT: [&str; 3] = ["#u0", "#u1", "#u2"];
/// 経路の上の 1 変数の極限の変数
const S: &str = "#s";

/// 経路の上の極限
#[derive(Clone, Debug, PartialEq)]
pub enum Along {
    Value(Term),
    PlusInf,
    MinusInf,
    /// 振動する（その経路の極限が無い）
    Oscillates,
    /// 経路の上で中身が定義されない（0 で割る・実数にならない）。数えない
    Outside,
    /// 求められない・確かめられない。数えない
    Unknown,
}

impl Along {
    /// 値（有限・±∞）を持つか
    fn defined(&self) -> bool {
        matches!(self, Along::Value(_) | Along::PlusInf | Along::MinusInf)
    }

    /// 理由の文の中の値（LaTeX を `$` で囲む）
    fn text(&self) -> String {
        match self {
            Along::Value(t) => format!("${}$", tex(t)),
            Along::PlusInf => r"$+\infty$ に発散".into(),
            Along::MinusInf => r"$-\infty$ に発散".into(),
            Along::Oscillates => "振動".into(),
            Along::Outside | Along::Unknown => "不明".into(),
        }
    }
}

/// 2 つの経路の値が違うと示せるか（有限の値どうしは差の高い精度の値が 0 を含まない）
fn differ(a: &Along, b: &Along) -> bool {
    match (a, b) {
        (Along::Value(x), Along::Value(y)) => {
            let d = term::add(vec![x.clone(), term::neg(y.clone())]);
            ball::is_zero(&d, &mut Vec::new()) == Some(false)
        }
        (Along::Value(_), Along::PlusInf | Along::MinusInf) | (Along::PlusInf | Along::MinusInf, Along::Value(_)) => true,
        (Along::PlusInf, Along::MinusInf) | (Along::MinusInf, Along::PlusInf) => true,
        _ => false,
    }
}

/// 2 つの経路の値が同じと言えるか（形が同じか、差が 0）
fn agree(a: &Along, b: &Along) -> bool {
    match (a, b) {
        (Along::Value(x), Along::Value(y)) => {
            x == y || ball::is_zero(&term::add(vec![x.clone(), term::neg(y.clone())]), &mut Vec::new()) == Some(true)
        }
        (Along::PlusInf, Along::PlusInf) | (Along::MinusInf, Along::MinusInf) => true,
        _ => false,
    }
}

/// 根拠の経路
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    /// 経路の式（LaTeX。片側だけのときは「（$x > 0$）」つき。`$` は付けない）
    pub path: String,
    pub along: Along,
}

/// 2 変数の直線の族 $y - b = m(x - a)$ に沿った値 $F(m)$
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    /// 族の式（LaTeX。「y=mx」）
    pub path: String,
    /// 傾きの文字（ふつうは m）
    pub param: String,
    /// $F(m)$
    pub value: Term,
    /// $m$ によって変わるか
    pub varies: bool,
}

/// 「存在する」の示し方
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// 中身が極限の変数を使わない
    Constant,
    /// 有理関数で、分母が点で 0 でない（連続）
    Continuous,
    /// 割る式が $(u-v)^k$ で、分子が対角線の上で 0（[`crate::derivatives::strict`]）
    Diagonal,
    /// 有理関数で、分母のいちばん低い次数の部分が定値（次数で抑える）
    Degree,
}

/// 多変数の極限の判定
#[derive(Clone, Debug, PartialEq)]
pub enum MultiVerdict {
    /// 存在しない: 違う値の 2 本の経路（`b` が無ければ `a` で振動）。`family` は 2 変数の直線の族の式
    NotExist { a: Evidence, b: Option<Evidence>, family: Option<Family> },
    /// $\pm\infty$ に発散する（有理関数で示せた。符号）
    Diverges(i32),
    /// 存在して、値は `value`
    Exists { value: Term, how: How },
    /// 分からない（理由）
    Unknown(String),
}

impl MultiVerdict {
    /// 存在しない・発散の理由の文（式は `$…$` で囲んだ LaTeX）
    pub fn reason(&self) -> String {
        match self {
            MultiVerdict::NotExist { a, b, family } => {
                let along = |e: &Evidence| format!("${}$ に沿うと {}", e.path, e.along.text());
                match (family, b) {
                    (Some(f), Some(b)) if f.varies => {
                        let pick = |e: &Evidence| e.path.clone();
                        format!(
                            "${}$ に沿うと ${}$ で、${}$ によって変わります（${}$ に沿うと {}、${}$ に沿うと {}）",
                            f.path,
                            tex(&f.value),
                            f.param,
                            pick(a),
                            a.along.text(),
                            pick(b),
                            b.along.text()
                        )
                    }
                    (Some(f), Some(b)) => format!("${}$ に沿うと ${}$、{}", f.path, tex(&f.value), along(b)),
                    (_, Some(b)) => format!("{}、{}", along(a), along(b)),
                    (_, None) => format!("${}$ に沿うと振動します", a.path),
                }
            }
            MultiVerdict::Diverges(s) => format!("{} に発散します", if *s > 0 { "+∞" } else { "−∞" }),
            MultiVerdict::Exists { .. } => String::new(),
            MultiVerdict::Unknown(r) => r.clone(),
        }
    }
}

fn tex(t: &Term) -> String {
    latex::to_latex(t, &latex::Style::default())
}

/// 文字を集める
fn syms(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Sym(s) => {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
        Term::Num(_) | Term::Atom(_) => {}
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().for_each(|a| syms(a, out)),
        Term::Pow(b, e) => {
            syms(b, out);
            syms(e, out);
        }
    }
}

fn is_real_number(t: &Term) -> bool {
    limit::finite_point(t) && term::re_im(t).is_some_and(|(_, im)| im.is_zero())
}

/// 多変数の極限 $\lim_{\mathbf x \to \mathbf a} t$（`vars` は 2 つか 3 つ、`at` は実数の点）
pub fn multi_limit(t: &Term, vars: &[&str], at: &[Term], budget: &Budget) -> Result<MultiVerdict, Stop> {
    let n = vars.len();
    if !(2..=3).contains(&n) || at.len() != n {
        return Ok(MultiVerdict::Unknown("多変数の極限は、変数 2 つか 3 つだけ厳密に判定します".into()));
    }
    // 割る式が (u − v)^k で、点が対角線の上（点は、決めていない文字でもよい）
    if let Some(value) = crate::derivatives::strict::diagonal(t, vars, at) {
        return Ok(MultiVerdict::Exists { value, how: How::Diagonal });
    }
    if !at.iter().all(is_real_number) {
        return Ok(MultiVerdict::Unknown("近づく先が実数の点でないので、厳密には判定しません".into()));
    }
    let mut used = Vec::new();
    syms(t, &mut used);
    if used.iter().any(|s| !vars.contains(&s.as_str())) {
        return Ok(MultiVerdict::Unknown("中身が極限の変数のほかの文字（座標）を使うので、厳密には判定しません".into()));
    }
    if used.is_empty() {
        return Ok(MultiVerdict::Exists { value: t.clone(), how: How::Constant });
    }
    let search = Search { t, vars, at, budget };
    // 点を原点に移した式（ずれの文字 #u0…）が有理関数なら、多項式で調べる
    let names: Vec<String> = SHIFT[..n].iter().map(|s| s.to_string()).collect();
    let mut g = t.clone();
    for i in 0..n {
        g = super::diff::subst(&g, vars[i], &term::add(vec![at[i].clone(), Term::Sym(SHIFT[i].into())]));
    }
    if let Some(f) = to_frac(&g, &names) {
        if let Some(v) = rational_verdict(&f, n, budget)? {
            return Ok(v);
        }
        return search.rational(&f);
    }
    if let Some(v) = taylor::verdict(&g, &names, budget)? {
        return Ok(v);
    }
    search.general()
}

// ---------------------------------------------------------------- 有理関数

/// 式を、文字 `names` の有理関数（係数は有理数）にする。なれなければ None
fn to_frac(t: &Term, names: &[String]) -> Option<Frac> {
    let n = names.len();
    if super::exhausted() {
        return None;
    }
    Some(match t {
        Term::Num(q) => Frac::constant(n, q.clone()),
        Term::Sym(s) => Frac::of(MPoly::var(n, names.iter().position(|v| v == s)?)),
        Term::Add(v) => {
            let mut acc = Frac::constant(n, Rat::ZERO);
            for a in v {
                acc = acc.add(&to_frac(a, names)?).ok()?;
            }
            acc
        }
        Term::Mul(v) => {
            let mut acc = Frac::constant(n, Rat::ONE);
            for a in v {
                acc = acc.mul(&to_frac(a, names)?).ok()?;
            }
            acc
        }
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())?;
            if k.abs() > 64 {
                return None;
            }
            to_frac(b, names)?.pow(k).ok()??
        }
        _ => return None,
    })
}

fn total(e: &[u32]) -> u32 {
    e.iter().sum()
}

/// いちばん低い次数と、その同次の部分（0 の多項式は None）
fn low_part(p: &MPoly) -> Option<(u32, MPoly)> {
    let d = p.t.keys().map(|e| total(e)).min()?;
    let mut h = MPoly::zero(p.n);
    for (e, c) in &p.t {
        if total(e) == d {
            h.t.insert(e.clone(), c.clone());
        }
    }
    Some((d, h))
}

/// 同次式 `h`（次数 `d`）が定値なら、その符号（正定値 1・負定値 −1）。分からなければ None
fn definite(h: &MPoly, d: u32, budget: &Budget) -> Result<Option<i32>, Stop> {
    let n = h.n;
    if d == 0 {
        return Ok(h.as_constant().filter(|c| !c.is_zero()).map(|c| num::sign(&c)));
    }
    if d % 2 == 1 || h.is_zero() {
        return Ok(None);
    }
    if n == 2 {
        // h(1, t): 次数が d（h(0, 1) ≠ 0）で実根が無ければ定値（同次なので h(x, y) = x^d h(1, y/x)）
        let mut c = vec![Rat::ZERO; d as usize + 1];
        for (e, v) in &h.t {
            c[e[1] as usize] = v.clone();
        }
        let p = Poly::new(c);
        if p.deg() != i64::from(d) || p.0[0].is_zero() {
            return Ok(None);
        }
        let roots = super::roots::isolate(&p, budget).map_err(|_| Stop::TimeUp)?;
        return Ok(roots.is_empty().then(|| num::sign(&p.0[0])));
    }
    let coef = |e: &[u32]| h.t.get(e).cloned().unwrap_or(Rat::ZERO);
    if d == 2 {
        // シルベスターの判定法（対称行列の首座小行列式）
        let unit = |i: usize, j: usize| -> Vec<u32> {
            let mut e = vec![0; n];
            e[i] += 1;
            e[j] += 1;
            e
        };
        let a = |i: usize, j: usize| if i == j { coef(&unit(i, i)) } else { coef(&unit(i, j)) / Rat::from(Int::from(2)) };
        let m: Vec<Vec<Rat>> = (0..3).map(|i| (0..3).map(|j| a(i, j)).collect()).collect();
        let d1 = m[0][0].clone();
        let d2 = m[0][0].clone() * &m[1][1] - m[0][1].clone() * &m[0][1];
        let d3 = m[0][0].clone() * (m[1][1].clone() * &m[2][2] - m[1][2].clone() * &m[1][2])
            - m[0][1].clone() * (m[0][1].clone() * &m[2][2] - m[1][2].clone() * &m[0][2])
            + m[0][2].clone() * (m[0][1].clone() * &m[1][2] - m[1][1].clone() * &m[0][2]);
        let (s1, s2, s3) = (num::sign(&d1), num::sign(&d2), num::sign(&d3));
        return Ok(if s1 > 0 && s2 > 0 && s3 > 0 {
            Some(1)
        } else if s1 < 0 && s2 > 0 && s3 < 0 {
            Some(-1)
        } else {
            None
        });
    }
    // 4 次以上の 3 変数: 項が全部偶数乗で係数の符号がそろい、各変数の d 乗の項があれば定値
    let signs: Vec<i32> = h.t.values().map(num::sign).collect();
    let s = signs[0];
    let even = h.t.keys().all(|e| e.iter().all(|k| k % 2 == 0));
    let pure = (0..n).all(|i| {
        let mut e = vec![0; n];
        e[i] = d;
        !coef(&e).is_zero()
    });
    Ok((even && pure && signs.iter().all(|v| *v == s)).then_some(s))
}

/// 同次でない多項式 `p`（定数項は 0）が、原点の近く（原点を除く）でいつも同じ符号なら、その符号。
/// 全部の項が偶数乗で係数の符号がそろい、各変数だけのべきの項があるとき（$x^4 + y^2$）
fn even_definite(p: &MPoly) -> Option<i32> {
    let s = num::sign(p.t.values().next()?);
    let even = p.t.keys().all(|e| e.iter().all(|k| k % 2 == 0));
    let pure = (0..p.n).all(|i| p.t.keys().any(|e| e[i] > 0 && e.iter().enumerate().all(|(j, k)| j == i || *k == 0)));
    (even && pure && p.t.values().all(|c| num::sign(c) == s)).then_some(s)
}

/// 有理関数の「存在する」「発散する」の証明（示せなければ None）
fn rational_verdict(f: &Frac, n: usize, budget: &Budget) -> Result<Option<MultiVerdict>, Stop> {
    let zero = vec![0u32; n];
    let at0 = |p: &MPoly| p.t.get(&zero).cloned().unwrap_or(Rat::ZERO);
    let d0 = at0(&f.den);
    if !d0.is_zero() {
        return Ok(Some(MultiVerdict::Exists { value: Term::Num(at0(&f.num) / d0), how: How::Continuous }));
    }
    // 分母が点で 0、点の近くでいつも同じ符号で、分子が点で 0 でない: 分母 → 0 なので ±∞ に発散（$\frac{-1}{x^4+y^2}$）
    let n0 = at0(&f.num);
    if !n0.is_zero() {
        if let Some(sd) = even_definite(&f.den) {
            return Ok(Some(MultiVerdict::Diverges(num::sign(&n0) * sd)));
        }
    }
    let Some((d, dd)) = low_part(&f.den) else { return Ok(None) };
    let Some((k, nk)) = low_part(&f.num) else {
        // 分子が 0: 定義される所ではいつも 0
        return Ok(Some(MultiVerdict::Exists { value: Term::zero(), how: How::Degree }));
    };
    let Some(sd) = definite(&dd, d, budget)? else { return Ok(None) };
    if k > d {
        return Ok(Some(MultiVerdict::Exists { value: Term::zero(), how: How::Degree }));
    }
    if k == d {
        // N_d = c D_d なら c（f − c の分子の次数が d より大きい）
        let (e, v) = dd.t.iter().next().expect("0 でない");
        let c = nk.t.get(e).cloned().unwrap_or(Rat::ZERO) / v.clone();
        if nk.sub(&dd.scale(&c)).is_ok_and(|r| r.is_zero()) {
            return Ok(Some(MultiVerdict::Exists { value: Term::Num(c), how: How::Degree }));
        }
        return Ok(None);
    }
    Ok(definite(&nk, k, budget)?.map(|sn| MultiVerdict::Diverges(sn * sd)))
}

/// 多項式 `p` に、変数ごとのずれ `offsets`（s の多項式）を入れた s の多項式
fn on_path(p: &MPoly, offsets: &[Poly]) -> Poly {
    let mut powers: Vec<Vec<Poly>> = offsets.iter().map(|o| vec![Poly::constant(Rat::ONE), o.clone()]).collect();
    let mut acc = Poly::zero();
    for (e, c) in &p.t {
        let mut m = Poly::constant(c.clone());
        for (i, &k) in e.iter().enumerate() {
            while powers[i].len() <= k as usize {
                let next = powers[i].last().expect("1 つはある").mul(&offsets[i]);
                powers[i].push(next);
            }
            m = m.mul(&powers[i][k as usize]);
        }
        acc = acc.add(&m);
        super::spend(1);
    }
    acc
}

/// いちばん低い次数の項（次数, 係数）
fn lowest(p: &Poly) -> Option<(usize, Rat)> {
    p.0.iter().enumerate().find(|(_, c)| !c.is_zero()).map(|(k, c)| (k, c.clone()))
}

/// 有理関数の、経路の上の極限（分子・分母の s のいちばん低い次数の項）
fn along_rational(f: &Frac, offsets: &[Poly]) -> Along {
    let Some((j, dc)) = lowest(&on_path(&f.den, offsets)) else { return Along::Outside };
    let Some((i, nc)) = lowest(&on_path(&f.num, offsets)) else { return Along::Value(Term::zero()) };
    let r = nc / dc;
    match i.cmp(&j) {
        std::cmp::Ordering::Greater => Along::Value(Term::zero()),
        std::cmp::Ordering::Equal => Along::Value(Term::Num(r)),
        std::cmp::Ordering::Less => {
            if num::sign(&r) > 0 {
                Along::PlusInf
            } else {
                Along::MinusInf
            }
        }
    }
}

/// 2 変数の有理関数の、直線 $y = mx$ に沿った値の式 $F(m) = \frac{P(m)}{Q(m)}$（両側で同じ）。
/// 分子の低い次数が分母より小さい（発散する）なら None。分母の低い次数の部分 $D_d(1, m)$ も返す
fn line_family(f: &Frac) -> Option<(Poly, Poly, Poly)> {
    let part = |p: &MPoly| -> Option<(u32, Poly)> {
        let (k, h) = low_part(p)?;
        let mut c = vec![Rat::ZERO; k as usize + 1];
        for (e, v) in &h.t {
            c[e[1] as usize] = v.clone();
        }
        Some((k, Poly::new(c)))
    };
    let (kd, pd) = part(&f.den)?;
    let Some((kn, pn)) = part(&f.num) else { return Some((Poly::zero(), Poly::constant(Rat::ONE), pd)) };
    if kn > kd {
        return Some((Poly::zero(), Poly::constant(Rat::ONE), pd));
    }
    if kn < kd {
        return None;
    }
    let g = poly::gcd(&pn, &pd);
    let (pn2, pd2) = if g.deg() > 0 { (pn.divrem(&g).0, pd.divrem(&g).0) } else { (pn, pd.clone()) };
    Some((pn2, pd2, pd))
}

/// 1 変数の有理関数 $\frac{P}{Q}$ を式に（係数を整数にそろえる）
fn ratio_term(p: &Poly, q: &Poly, m: &str) -> Term {
    if p.is_zero() {
        return Term::zero();
    }
    let (cp, pp) = p.primitive();
    let (cq, qq) = q.primitive();
    term::mul(vec![Term::Num(cp / cq), poly::from_poly(&pp, m), term::pow(poly::from_poly(&qq, m), Term::int(-1))])
}

/// ニュートン多角形のつり合う指数（2 変数 `i`・`j` の単項式の組から $k = \frac{\Delta p_i}{\Delta p_j}$。ほかの変数を含む項は使わない）。
/// 1 より大きい $k$ は「$x_j$ のずれ $= c\,(x_i$ のずれ$)^k$」、1 より小さい $k$ は役を入れ替えた $\frac1k$
fn balance(polys: &[&MPoly], i: usize, j: usize) -> Vec<(usize, usize, Rat)> {
    let mut mons: Vec<(u32, u32)> = Vec::new();
    for p in polys {
        for e in p.t.keys() {
            if e.iter().enumerate().all(|(l, k)| l == i || l == j || *k == 0) && !mons.contains(&(e[i], e[j])) {
                mons.push((e[i], e[j]));
            }
        }
    }
    let mut out: Vec<(usize, usize, Rat)> = Vec::new();
    for (a, &(p1, q1)) in mons.iter().enumerate() {
        for &(p2, q2) in &mons[a + 1..] {
            let (dp, dq) = (i64::from(p2) - i64::from(p1), i64::from(q1) - i64::from(q2));
            if dp == 0 || dq == 0 || (dp > 0) != (dq > 0) {
                continue;
            }
            // x_j ~ x_i^k でつり合う: p1 + k q1 = p2 + k q2
            let k = Rat::from_parts(Int::from(dp.abs()), Nat::from(dq.unsigned_abs()));
            let (drv, dep, k) = if k > Rat::ONE { (i, j, k) } else if k < Rat::ONE { (j, i, Rat::ONE / k) } else { continue };
            let small = k.numerator().clone() <= Int::from(12) && k.denominator().clone() <= Nat::from(4u8);
            if small && !out.iter().any(|o| o.0 == drv && o.1 == dep && o.2 == k) {
                out.push((drv, dep, k));
            }
        }
    }
    out.truncate(6);
    out
}

// ---------------------------------------------------------------- 経路

/// 経路: 点からのずれを $s \to 0^+$ の多項式で書く
#[derive(Clone, Debug)]
struct Path {
    offsets: Vec<Poly>,
    /// 曲線の式（LaTeX）
    curve: String,
    /// 側の条件（LaTeX。「x>0」）
    side: String,
    /// 同じ曲線の番号（もう片側と同じ値なら側を書かない）
    group: usize,
    /// 2 変数の直線の傾き（縦は None）
    slope: Option<Rat>,
}

fn rat(n: i64, d: u64) -> Rat {
    Rat::from_parts(Int::from(n), Nat::from(d))
}

fn mono(c: Rat, k: usize) -> Poly {
    let mut v = vec![Rat::ZERO; k + 1];
    v[k] = c;
    Poly::new(v)
}

/// 経路を作る道具（変数の名前と点）
struct Builder<'a> {
    vars: &'a [&'a str],
    at: &'a [Term],
    out: Vec<Path>,
    groups: usize,
}

impl Builder<'_> {
    fn var(&self, i: usize) -> Term {
        Term::Sym(self.vars[i].to_string())
    }

    /// 変数 i のずれ（点が 0 なら名前だけ）
    fn shift(&self, i: usize) -> Term {
        term::sub(self.var(i), self.at[i].clone())
    }

    /// 「x_i のずれ = rhs」の式（rhs が 0 なら「x_i = a_i」）
    fn equation(&self, i: usize, rhs: &Term) -> String {
        if rhs.is_zero() {
            format!("{}={}", tex(&self.var(i)), tex(&self.at[i]))
        } else {
            format!("{}={}", tex(&self.shift(i)), tex(rhs))
        }
    }

    fn side(&self, i: usize, sign: i32) -> String {
        format!("{}{}{}", tex(&self.var(i)), if sign > 0 { ">" } else { "<" }, tex(&self.at[i]))
    }

    /// 両側の経路（`make(σ)` がずれ）を足す
    fn push(&mut self, curve: String, drv: usize, slope: Option<Rat>, make: impl Fn(i32) -> Vec<Poly>) {
        for sigma in [1, -1] {
            self.out.push(Path { offsets: make(sigma), curve: curve.clone(), side: self.side(drv, sigma), group: self.groups, slope: slope.clone() });
        }
        self.groups += 1;
    }

    /// 2 変数の直線 $y - b = m(x - a)$
    fn line2(&mut self, m: &Rat) {
        let rhs = term::mul(vec![Term::Num(m.clone()), self.shift(0)]);
        let curve = self.equation(1, &rhs);
        let m = m.clone();
        self.push(curve, 0, Some(m.clone()), move |sg| {
            let s = Rat::from(Int::from(sg));
            vec![mono(s.clone(), 1), mono(s * &m, 1)]
        });
    }

    /// 2 変数の縦の直線 $x = a$
    fn vertical(&mut self) {
        let curve = self.equation(0, &Term::zero());
        self.push(curve, 1, None, |sg| vec![Poly::zero(), mono(Rat::from(Int::from(sg)), 1)]);
    }

    /// 3 変数の直線（向き `d`。成分は −1, 0, 1）
    fn line3(&mut self, d: [i32; 3]) {
        let Some(i0) = (0..3).find(|&i| d[i] != 0) else { return };
        let parts: Vec<String> = (0..3)
            .filter(|&j| j != i0)
            .map(|j| self.equation(j, &term::mul(vec![Term::int(i64::from(d[j] * d[i0])), self.shift(i0)])))
            .collect();
        // 片側は d、もう片側は −d（向きの最初の成分の符号で側を決める）
        let curve = parts.join(",\\ ");
        let side = self.side(i0, d[i0]);
        let side2 = self.side(i0, -d[i0]);
        let offs = |sg: i32| d.iter().map(|&k| mono(Rat::from(Int::from(k * sg)), 1)).collect::<Vec<_>>();
        self.out.push(Path { offsets: offs(1), curve: curve.clone(), side, group: self.groups, slope: None });
        self.out.push(Path { offsets: offs(-1), curve, side: side2, group: self.groups, slope: None });
        self.groups += 1;
    }

    /// べき: $x_{dep}$ のずれ $= c\,(x_{drv}$ のずれ$)^k$（ほかの変数は点のまま）。$k = p/q$ が整数でなければ、
    /// 片側ごとに $x_{drv} = a + \sigma s^q$、$x_{dep} = b + c s^p$（式は $c(\sigma(x - a))^{p/q}$）。`tangent` は接する直線の傾き
    fn power(&mut self, drv: usize, dep: usize, c: &Rat, k: &Rat, tangent: Option<&Rat>) {
        let n = self.vars.len();
        let p = usize::try_from(k.numerator().clone()).unwrap_or(1);
        let q = usize::try_from(k.denominator().clone()).unwrap_or(1);
        let lin = tangent.map(|m| term::mul(vec![Term::Num(m.clone()), self.shift(drv)]));
        let fixed: Vec<String> = (0..n).filter(|&l| l != drv && l != dep).map(|l| self.equation(l, &Term::zero())).collect();
        let with_fixed = |s: String| if fixed.is_empty() { s } else { format!("{s},\\ {}", fixed.join(",\\ ")) };
        let (c, m0) = (c.clone(), tangent.cloned().unwrap_or(Rat::ZERO));
        if q == 1 {
            let rhs = term::add(vec![lin.unwrap_or_else(Term::zero), term::mul(vec![Term::Num(c.clone()), term::pow(self.shift(drv), Term::Num(k.clone()))])]);
            let curve = with_fixed(self.equation(dep, &rhs));
            self.push(curve, drv, None, move |sg| {
                let s = Rat::from(Int::from(sg));
                let mut o = vec![Poly::zero(); n];
                o[drv] = mono(s.clone(), 1);
                let sk = if p % 2 == 1 { s.clone() } else { Rat::ONE };
                o[dep] = mono(s * &m0, 1).add(&mono(c.clone() * sk, p));
                o
            });
            return;
        }
        // 指数が整数でない: 片側ずつ別の曲線
        for sg in [1, -1] {
            let base = term::mul(vec![Term::int(i64::from(sg)), self.shift(drv)]);
            let rhs = term::add(vec![lin.clone().unwrap_or_else(Term::zero), term::mul(vec![Term::Num(c.clone()), term::pow(base, Term::Num(k.clone()))])]);
            let curve = with_fixed(self.equation(dep, &rhs));
            let s = Rat::from(Int::from(sg));
            let mut o = vec![Poly::zero(); n];
            o[drv] = mono(s.clone(), q);
            o[dep] = mono(s * &m0, q).add(&mono(c.clone(), p));
            self.out.push(Path { offsets: o, curve, side: self.side(drv, sg), group: self.groups, slope: None });
            self.groups += 1;
        }
    }
}

/// 経路の探し方の設定
struct Plan {
    slopes: Vec<Rat>,
    coefs: Vec<Rat>,
    /// 「x_dep のずれ = c (x_drv のずれ)^k」の (drv, dep, k)
    powers: Vec<(usize, usize, Rat)>,
    /// 2 変数で、分母の低い部分が 0 になる傾き（その直線に接するべきも試す）
    tangents: Vec<Rat>,
}

fn build(vars: &[&str], at: &[Term], plan: &Plan) -> Vec<Path> {
    let mut b = Builder { vars, at, out: Vec::new(), groups: 0 };
    if vars.len() == 2 {
        for (k, m) in plan.slopes.iter().enumerate() {
            b.line2(m);
            if k == 0 {
                b.vertical();
            }
        }
    } else {
        // 面（1 成分）・辺（2 成分）・頂点（3 成分）の向き。片側の向きは最初の 0 でない成分が正
        for nonzero in 1..=3 {
            for code in 0..27 {
                let d = [code % 3 - 1, code / 3 % 3 - 1, code / 9 - 1];
                let first = d.iter().find(|v| **v != 0).copied().unwrap_or(0);
                if d.iter().filter(|v| **v != 0).count() == nonzero && first > 0 {
                    b.line3(d);
                }
            }
        }
    }
    for (drv, dep, k) in &plan.powers {
        for c in &plan.coefs {
            b.power(*drv, *dep, c, k, None);
        }
    }
    for m in &plan.tangents {
        for k in [2, 3] {
            for c in [Rat::ONE, -Rat::ONE] {
                b.power(0, 1, &c, &Rat::from(Int::from(k)), Some(m));
            }
        }
    }
    b.out
}

fn default_powers(n: usize) -> Vec<(usize, usize, Rat)> {
    let mut out = Vec::new();
    for k in [2, 3] {
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    out.push((i, j, Rat::from(Int::from(k))));
                }
            }
        }
    }
    out
}

fn nonreal(b: &ball::Ball) -> bool {
    b.rad.lt(&ball::mag_of(&b.im).scale(0.5))
}

/// 経路を調べる
struct Search<'a> {
    t: &'a Term,
    vars: &'a [&'a str],
    at: &'a [Term],
    budget: &'a Budget,
}

impl Search<'_> {
    /// 元の式の、経路の上の点 $s$ での高い精度の値（変数にボールの値を入れて計算する。式に数を代入すると、正規化が小さな数の
    /// 根号の中の大きな整数を分解して遅い）。相対 $2^{-40}$ まで決まらなければ None
    fn sample(&self, p: &Path, s: &Rat) -> Option<ball::Ball> {
        for prec in [128usize, 512, 2048] {
            let mut vals = Vec::with_capacity(self.vars.len());
            for i in 0..self.vars.len() {
                let v = term::add(vec![self.at[i].clone(), Term::Num(p.offsets[i].eval(s))]);
                vals.push((self.vars[i].to_string(), ball::eval(&v, prec).ok()?));
            }
            if let Ok(b) = ball::with_values(vals, || ball::eval(self.t, prec)) {
                if b.rad.is_zero() || b.rel_log2() <= -40.0 {
                    return Some(b);
                }
            }
        }
        None
    }

    /// 経路の値を、元の式の経路の上の 3 点の高い精度の値で確かめる（実数でない点があれば Outside、確かめられなければ Unknown）
    fn confirm(&self, p: &Path, along: Along) -> Along {
        if !along.defined() && along != Along::Oscillates {
            return along;
        }
        let mut vals = Vec::new();
        for k in [16usize, 32, 48] {
            let s = Rat::from_parts(Int::ONE, Nat::ONE << k);
            match self.sample(p, &s) {
                None => return Along::Unknown,
                Some(b) if nonreal(&b) => return Along::Outside,
                Some(b) => vals.push(b.to_f64().0),
            }
        }
        if vals.iter().any(|v| !v.is_finite()) {
            return Along::Unknown;
        }
        let ok = match &along {
            Along::Value(l) => match ball::value(l, 64) {
                Ok(lb) => {
                    let l = lb.to_f64().0;
                    (vals[2] - l).abs() <= 1e-6 * l.abs().max(1.0)
                }
                Err(_) => false,
            },
            Along::PlusInf | Along::MinusInf => {
                let s = if along == Along::PlusInf { 1.0 } else { -1.0 };
                vals[0] * s > 0.0 && vals[2] * s > 0.0 && vals[2].abs() >= 10.0 && vals[2].abs() >= 2.0 * vals[0].abs()
            }
            _ => true,
        };
        if ok {
            along
        } else {
            Along::Unknown
        }
    }

    /// 一般の式の、経路の上の極限（1 変数の極限。LM1・LM2）
    fn along_general(&self, p: &Path) -> Result<Along, Stop> {
        let mut h = self.t.clone();
        for i in 0..self.vars.len() {
            let v = term::add(vec![self.at[i].clone(), poly::from_poly(&p.offsets[i], S)]);
            h = match super::diff::subst_checked(&h, self.vars[i], &v) {
                Ok(u) => u,
                Err(()) => return Ok(Along::Outside),
            };
        }
        if h.has_division_by_zero() {
            return Ok(Along::Outside);
        }
        let h = assume::refine(&h, &Assumptions::new().with(S, Props::POSITIVE));
        Ok(match limit::limit(&h, S, &Point::Finite(Term::zero()), 1) {
            Ok(Lim::Value(v)) if term::re_im(&v).is_some_and(|(_, im)| im.is_zero()) => Along::Value(v),
            Ok(Lim::Value(_)) => Along::Outside,
            Ok(Lim::PlusInf) => Along::PlusInf,
            Ok(Lim::MinusInf) => Along::MinusInf,
            Err(Stop::NotExist(r)) if r.contains("振動") => Along::Oscillates,
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(_) => Along::Unknown,
        })
    }

    /// 一般の式: 経路ごとに 1 変数の極限。違う値の 2 本が見つかったら止める
    fn general(&self) -> Result<MultiVerdict, Stop> {
        let n = self.vars.len();
        let plan = Plan {
            slopes: vec![Rat::ZERO, Rat::ONE, -Rat::ONE, Rat::from(Int::from(2)), Rat::from(Int::from(-2)), rat(1, 2), rat(-1, 2)],
            coefs: vec![Rat::ONE, -Rat::ONE],
            powers: default_powers(n),
            tangents: Vec::new(),
        };
        let paths = build(self.vars, self.at, &plan);
        let mut results: Vec<Along> = Vec::with_capacity(paths.len());
        for p in &paths {
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
            self.budget.charge(1).map_err(|_| Stop::TimeUp)?;
            let a = self.along_general(p)?;
            results.push(self.confirm(p, a));
            if let Some(v) = self.evidence(&paths, &results, None) {
                return Ok(v);
            }
        }
        Ok(self.undecided(&results))
    }

    /// 有理関数: 経路の上の値を多項式で求める（全部の経路）
    fn rational(&self, f: &Frac) -> Result<MultiVerdict, Stop> {
        let n = self.vars.len();
        let mut slopes: Vec<Rat> = [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), (3, 1), (-3, 1), (1, 3), (-1, 3)].iter().map(|&(a, b)| rat(a, b)).collect();
        let mut powers = default_powers(n);
        for i in 0..n {
            for j in i + 1..n {
                for b in balance(&[&f.num, &f.den], i, j) {
                    if !powers.contains(&b) {
                        powers.push(b);
                    }
                }
            }
        }
        // 2 変数: 直線の族 F(m) と、分母の低い部分が 0 になる傾き
        let family = if n == 2 { line_family(f) } else { None };
        let mut tangents = Vec::new();
        let mut all_roots_tested = true;
        if let Some((_, _, low)) = &family {
            if low.deg() > 0 {
                let mut rational = poly::rational_roots(low, self.budget).map_err(|_| Stop::TimeUp)?;
                rational.sort();
                rational.dedup();
                let real = super::roots::isolate(low, self.budget).map_err(|_| Stop::TimeUp)?;
                all_roots_tested = real.len() == rational.len();
                for r in rational {
                    if !r.is_zero() {
                        tangents.push(r.clone());
                    }
                    if !slopes.contains(&r) {
                        slopes.push(r);
                    }
                }
            }
        }
        let plan = Plan { slopes, coefs: [(1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2)].iter().map(|&(a, b)| rat(a, b)).collect(), powers, tangents };
        let paths = build(self.vars, self.at, &plan);
        let mut results = Vec::with_capacity(paths.len());
        for p in &paths {
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
            self.budget.charge(1).map_err(|_| Stop::TimeUp)?;
            let a = along_rational(f, &p.offsets);
            results.push(self.confirm(p, a));
        }
        // 直線の族の式（確かめた直線の値と合うときだけ使う）
        let fam = family.and_then(|(pn, pd, _)| self.family(&paths, &results, &pn, &pd, all_roots_tested));
        if let Some(v) = self.evidence(&paths, &results, fam) {
            return Ok(v);
        }
        Ok(self.undecided(&results))
    }

    /// 2 変数の直線の族 $F(m) = \frac{P(m)}{Q(m)}$: 調べた直線（両側）の値が全部 $F(m)$ と合えば、その式。
    /// 変わらない（定数の）族は、分母の低い部分の実根が全部有理数で、その傾きも調べてあるときだけ（「どの直線でも L」と言えるため）
    fn family(&self, paths: &[Path], results: &[Along], pn: &Poly, pd: &Poly, all_roots_tested: bool) -> Option<Family> {
        let used: Vec<String> = self.vars.iter().map(|s| s.to_string()).collect();
        let param = ["m", "k", "c", "t"].into_iter().find(|p| !used.iter().any(|u| u == p))?.to_string();
        let varies = !pn.mul(&pd.deriv()).sub(&pn.deriv().mul(pd)).is_zero();
        let mut checked = 0;
        for (p, r) in paths.iter().zip(results) {
            let Some(m) = &p.slope else { continue };
            let q = pd.eval(m);
            // 式の分母が 0 になる傾き（族の外）と、値の無い直線は比べない
            if q.is_zero() || !r.defined() {
                continue;
            }
            if !agree(r, &Along::Value(Term::Num(pn.eval(m) / q))) {
                return None;
            }
            checked += 1;
        }
        if checked < 2 || (!varies && !all_roots_tested) {
            return None;
        }
        let value = ratio_term(pn, pd, &param);
        if !varies {
            // 「どの直線でも L」: 分母の低い部分が 0 になる傾きの直線も、調べた値が L のとき
            for (p, r) in paths.iter().zip(results) {
                if p.slope.is_some() && !agree(r, &Along::Value(value.clone())) {
                    return None;
                }
            }
        }
        let b = Builder { vars: self.vars, at: self.at, out: Vec::new(), groups: 0 };
        let path = b.equation(1, &term::mul(vec![Term::Sym(param.clone()), b.shift(0)]));
        Some(Family { path, param, value, varies })
    }

    /// 経路の式（もう片側が同じ値なら側を書かない）
    fn describe(&self, paths: &[Path], results: &[Along], i: usize) -> String {
        let p = &paths[i];
        let twin = paths.iter().enumerate().find(|(j, q)| *j != i && q.group == p.group).map(|(j, _)| j);
        match twin {
            Some(j) if j < results.len() && agree(&results[i], &results[j]) => p.curve.clone(),
            _ => format!("{}\\ \\left({}\\right)", p.curve, p.side),
        }
    }

    /// 違う値の 2 本・振動する 1 本があれば「存在しない」。直線の族が変わるなら、族の式と、違う値の 2 本の直線を添える
    fn evidence(&self, paths: &[Path], results: &[Along], family: Option<Family>) -> Option<MultiVerdict> {
        let ev = |i: usize| Evidence { path: self.describe(paths, results, i), along: results[i].clone() };
        let pair = |filter: &dyn Fn(usize) -> bool| -> Option<(usize, usize)> {
            let a = (0..results.len()).find(|&i| filter(i) && results[i].defined())?;
            let b = (0..results.len()).find(|&j| filter(j) && differ(&results[a], &results[j]))?;
            Some((a, b))
        };
        if let Some(f) = family.as_ref().filter(|f| f.varies) {
            // 族の 2 本（傾きのある直線）
            if let Some((a, b)) = pair(&|i| paths[i].slope.is_some()) {
                return Some(MultiVerdict::NotExist { a: ev(a), b: Some(ev(b)), family: Some(f.clone()) });
            }
        } else if let Some(f) = family {
            // どの直線でも同じ値: 直線でない経路（縦の直線・べき）で違う値なら、族の式と、その経路
            if let Some(b) = (0..results.len()).find(|&j| paths[j].slope.is_none() && differ(&Along::Value(f.value.clone()), &results[j])) {
                let a = (0..results.len()).find(|&i| paths[i].slope.is_some() && results[i].defined())?;
                return Some(MultiVerdict::NotExist { a: ev(a), b: Some(ev(b)), family: Some(f) });
            }
        }
        if let Some((a, b)) = pair(&|_| true) {
            return Some(MultiVerdict::NotExist { a: ev(a), b: Some(ev(b)), family: None });
        }
        let o = (0..results.len()).find(|&i| results[i] == Along::Oscillates)?;
        Some(MultiVerdict::NotExist { a: ev(o), b: None, family: None })
    }

    /// 違いが見つからないとき
    fn undecided(&self, results: &[Along]) -> MultiVerdict {
        let first = results.iter().find(|r| r.defined());
        match first {
            Some(Along::Value(v)) if results.iter().filter(|r| r.defined()).all(|r| agree(r, first.expect("ある"))) => MultiVerdict::Unknown(format!(
                "調べた経路ではどれも ${}$ に近づきますが、多変数の極限が存在するかは厳密には示せません",
                tex(v)
            )),
            Some(inf @ (Along::PlusInf | Along::MinusInf)) if results.iter().filter(|r| r.defined()).all(|r| agree(r, inf)) => MultiVerdict::Unknown(format!(
                "調べた経路ではどれも {} ですが、どの近づき方でも発散するかは厳密には示せません",
                inf.text()
            )),
            Some(_) => MultiVerdict::Unknown("調べた経路では、多変数の極限が存在しないとは示せません".into()),
            None => MultiVerdict::Unknown("経路の上の極限が求められないので、多変数の極限は厳密には判定できません".into()),
        }
    }
}

/// 多変数の極限の記法 `@mlim((x, y), (a, b)) 中身`（`convert.rs` の記法の表から呼ぶ）。
/// 存在すれば値、存在しない・発散すれば [`Stop::NotExist`]（理由の式は `$…$`）、分からなければ [`Stop::NotFound`]
pub fn mlim_handler(c: &mut super::convert::Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let (vars, inner) = crate::parser::unroll_mlim(var, body);
    if vars.len() < 2 {
        return Err(Stop::NotFound("ベクトルの名前で書いた多変数の極限は、まだ厳密に判定しません".into()));
    }
    if args.len() != vars.len() {
        return Err(Stop::NotFound("多変数の極限の変数と近づく先の成分の数が違います".into()));
    }
    let at = args.iter().map(|a| c.term(a)).collect::<Result<Vec<_>, _>>()?;
    // 極限の変数は、近づく先のそばの実数（EX8）
    let saved: Vec<(String, Option<Props>)> = vars.iter().map(|v| (v.clone(), c.assume.set(v, Props::REAL))).collect();
    let bound: Vec<(String, Term)> = vars.iter().map(|v| (v.clone(), Term::Sym(v.clone()))).collect();
    let t = c.term_with(bound, inner).map(|t| assume::refine(&t, &c.assume));
    for (v, old) in saved.into_iter().rev() {
        c.assume.restore(&v, old);
    }
    let t = t?;
    if matches!(t, Term::List(_) | Term::Matrix(..)) {
        return Err(Stop::NotFound("中身が行列・リストの多変数の極限は、まだ厳密に判定しません".into()));
    }
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    if let Some(v) = crate::derivatives::strict::diagonal(&t, &names, &at).filter(|v| crate::derivatives::strict::confirmed(&t, &names, &at, v)) {
        c.matched = true;
        return Ok(v);
    }
    c.analytic = true;
    let budget = Budget::new(super::DEFAULT_WORK);
    let one = |t: &Term| match multi_limit(t, &names, &at, &budget)? {
        MultiVerdict::Exists { value, .. } => Ok(value),
        v @ (MultiVerdict::NotExist { .. } | MultiVerdict::Diverges(_)) => Err(Stop::NotExist(v.reason())),
        MultiVerdict::Unknown(r) => Err(Stop::NotFound(r)),
    };
    match &t {
        Term::Tuple(v) => v.iter().map(one).collect::<Result<_, _>>().map(Term::Tuple),
        t => one(t),
    }
}
