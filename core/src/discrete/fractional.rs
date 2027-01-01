//! 分数階の積分と微分。始まりの点 $a$（書かなければ 0）で値が変わるので、いつも行の下に書く。
//!
//! | 書き方 | 命令 | 意味 |
//! |---|---|---|
//! | $I^\alpha f$・${}_aI_x^\alpha f$ | `@fraci` | $\frac1{\Gamma(\alpha)}\int_a^x(x-t)^{\alpha-1}f(t)\,dt$ |
//! | $D^\alpha f$・${}_aD_x^\alpha f$・$\frac{d^\alpha}{dx^\alpha}f$ | `@fracd` | リーマン–リウヴィル $\frac{d^n}{dx^n}I^{n-\alpha}f$（$n=\lceil\alpha\rceil$） |
//! | ${}^CD^\alpha f$ | `@capd` | カプート $I^{n-\alpha}f^{(n)}$ |
//! | ${}^{GL}D^\alpha f$ | `@glfd` | グリュンワルト–レトニコフ $\lim_{h\to0}h^{-\alpha}\sum_{k}(-1)^k\binom\alpha kf(x-kh)$（$h=\frac{x-a}N$） |
//!
//! - **厳密に直すもの**: $c(x-a)^p$（多項式は $x=a$ のまわりに直してから。$\frac{\Gamma(p+1)}{\Gamma(p+1-\nu)}(x-a)^{p-\nu}$）と、指数 $ce^{\lambda x+\mu}$
//!   （$\frac{(x-a)^{-\nu}}{\Gamma(1-\nu)}{}_1F_1(1;1-\nu;\lambda(x-a))$。階数 $\pm\frac12$ は誤差関数で書く）。始まりが $-\infty$ なら $\lambda^\nu e^{\lambda x}$ と $\sin$・$\cos$
//! - **ほかの式**は、特異な重み $s^{\beta-1}(1-s)^p$ をそのまま持つガウス・ヤコビの求積の和（刻まない・切り捨てない）。点の数を倍にした値との差を、誤差の見積もりとして書く
//! - 整数の階は、ふつうの微分・くり返しの積分そのもの（始まりの点に依らない）
//! - グリュンワルト–レトニコフは、ほかの 3 つの式を使わずに、定義の和から刻みを半分ずつにして外挿する（答えの照らし合わせに使える）

use super::{bin, call1, num, put, shown, sum, value, var};
use crate::diff::{add, diff_n, div, mul, neg, pow, sub};
use crate::eval::Program;
use crate::expand::Expander;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 階数の大きさの上限（微分の回数の上限 8 と同じ）
const MAX_ORDER: f64 = 8.0;

/// 十分に小さい誤差の文
const TINY: &str = "誤差の見積もり 10⁻¹⁰ より小さい";

struct Job<'a, 'b, 'c> {
    x: &'a mut Expander<'b>,
    var: &'c str,
    /// 微分の階数 ν（積分なら負）と、その値
    order: Expr,
    v: f64,
    a: Expr,
    a_value: f64,
    exact: bool,
    /// 誤差の見積もり（数値の求積を使ったとき）と、点の数
    error: Option<(f64, usize)>,
}

/// 係数 × $(x-a)^p$ × 残り
struct Factor {
    c: Expr,
    p: Expr,
    p_value: f64,
    rest: Expr,
}

fn one() -> Expr {
    Expr::Num(1.0)
}

fn is_one(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 1.0)
}

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

fn whole(v: f64) -> bool {
    (v - v.round()).abs() < 1e-12
}

/// 重ねた積分 $I^\alpha I^\beta f=I^{\alpha+\beta}f$ と、積分の後の微分 $D^\alpha I^\beta f=I^{\beta-\alpha}f$（$\beta>\alpha$。どちらも同じ変数・同じ始まり）を、
/// 1 回の積分に。求積の和を重ねると、項が点の数の 2 乗になる
pub(super) fn joined(x: &mut Expander, op: &str, args: &[Expr]) -> Option<[Expr; 4]> {
    let [Expr::Var(var), alpha, start, Expr::Binder { op: inner, var: v, args: own, body: f }] = args else { return None };
    let [beta, from] = own.as_slice() else { return None };
    if !matches!(op, "fraci" | "fracd") || inner != "fraci" || v != var || from != start {
        return None;
    }
    let (a, b) = (x.number(alpha, "分数階の階数").ok()?, x.number(beta, "分数階の階数").ok()?);
    let order = match op {
        "fraci" if a > 0.0 && b > 0.0 => add(alpha.clone(), beta.clone()),
        "fracd" if a > 0.0 && b > a => sub(beta.clone(), alpha.clone()),
        _ => return None,
    };
    Some([Expr::Var(var.clone()), order, start.clone(), (**f).clone()])
}

pub(super) fn form(x: &mut Expander, op: &str, args: &[Expr], exact: bool) -> Result<Expr, String> {
    let [Expr::Var(var), alpha, start, body] = args else { return Err("分数階の微分・積分は、D^{1/2} f(x) のように書いてください".into()) };
    if let Some(joined) = joined(x, op, args) {
        return form(x, "fraci", &joined, exact);
    }
    let (integral, order) = (op == "fraci", x.scalar(alpha)?);
    let v = x.number(alpha, "分数階の階数")?;
    if !v.is_finite() || v.abs() > MAX_ORDER {
        return Err(format!("分数階の階数は、{MAX_ORDER} までの数にしてください（今は {v}）"));
    }
    let v = if whole(v) { v.round() } else { v };
    let (order, v) = if integral { (neg(order), -v) } else { (order, v) };
    let f = x.scalar(body)?;
    if matches!(f, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) {
        return Err("分数階の微分・積分は、値が数 1 つの式に使ってください".into());
    }
    let infinite = start.infinity_sign() == Some(-1);
    let a = if infinite { start.clone() } else { x.scalar(start)? };
    let a_value = if infinite { f64::NEG_INFINITY } else { x.number(start, "始まりの点")? };
    // 内側の I^{1/2} が付けた「x < a では値なし」の印は、外側も同じ始まりなら要らない（外側が付け直す）
    let from = sub(Expr::Var(var.clone()), a.clone());
    let f = f.rewrite(&|e| match e {
        Expr::Call(Func::Guard, p) if p.get(1) == Some(&from) => p.first().cloned(),
        _ => None,
    });
    let mut job = Job { x, var, order, v, a, a_value, exact, error: None };
    // 整数の階は、ふつうの微分
    if whole(v) && v >= 0.0 {
        // 階数のスライダーが整数の所を通っても、行の文の長さが変わらない（下の行の位置を動かさない）
        if !exact && super::literal(alpha).is_none() && !infinite && (op == "glfd" || job.is_hard(&f)) {
            crate::expand::add_note(&format!("整数の階なので、ふつうの微分（{TINY}）"));
        }
        return diff_n(&f, var, v as usize);
    }
    if infinite {
        return job.from_minus_infinity(&f);
    }
    // 折れ目のある関数は、式が 1 つで書ける区間に分ける（定義の和はそのまま）
    let parts = if op == "glfd" { None } else { super::kinks::parts(job.x, &f, var, &job.a.clone(), a_value) };
    let parts = parts.filter(|p| p.len() > 1 || p.first().is_some_and(|p| p.f != f));
    let kinked = parts.is_some();
    let out = match (op, parts) {
        ("glfd", _) => job.by_definition(&f)?,
        (_, Some(p)) => job.by_parts(p, op == "capd")?,
        _ if job.v < 0.0 => job.operate(&f)?,
        ("capd", _) => {
            // カプート: 先に n 回微分してから、残りの階数 n − α だけ積分する
            let n = job.v.ceil();
            let g = diff_n(&f, var, n as usize)?;
            job.order = sub(job.order.clone(), num(n));
            job.v -= n;
            job.operate(&g).map_err(|e| format!("カプートの微分は、f の {n} 階の導関数を積分します。{e}"))?
        }
        _ => job.operate(&f)?,
    };
    if let Some((e, n)) = job.error {
        crate::expand::mark_numeric();
        // 小さい誤差は同じ文にする（スライダーを動かすたびに文が変わって、下の行がずれないように）
        crate::expand::add_note(&if op == "glfd" {
            format!("{EXTRAPOLATED} {n} 個まで足して外挿した近似（誤差の見積もり {} ほど）", shown(e))
        } else if e < 1e-10 {
            format!("分数階の積分を求積の和で近似（{TINY}）")
        } else {
            format!("分数階の積分を {n} 点の求積で近似（誤差の見積もり {} ほど）", shown(e))
        });
    }
    // x < a では決めていない（整数回のくり返しの積分だけは、x < a でも同じ式）
    if exact || whole(v) && !kinked {
        return Ok(out);
    }
    let from = sub(Expr::Var(var.clone()), job.a.clone());
    Ok(Expr::Call(Func::Guard, vec![out, from]))
}

/// 外挿した値の注の頭（主張の判定が、誤差の見積もりより細かい差で真偽を言わないように見る）
pub(crate) const EXTRAPOLATED: &str = "定義の和を";

/// 和に分ける。積の片方が和なら、分けて配る（個数が増えすぎれば、そのまま）
fn addends(e: &Expr, var: &str, out: &mut Vec<Expr>) {
    if out.len() > 200 {
        out.push(e.clone());
        return;
    }
    let part = |e: &Expr| {
        let mut v = Vec::new();
        addends(e, var, &mut v);
        v
    };
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            addends(a, var, out);
            addends(b, var, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            addends(a, var, out);
            out.extend(part(b).into_iter().map(neg));
        }
        Expr::Neg(a) => out.extend(part(a).into_iter().map(neg)),
        Expr::Bin(BinOp::Mul, a, b) if e.uses_var(var) => {
            let (p, q) = (part(a), part(b));
            if p.len() * q.len() == 1 || p.len() * q.len() > 100 {
                out.push(e.clone());
            } else {
                out.extend(p.iter().flat_map(|a| q.iter().map(move |b| mul(a.clone(), b.clone()))));
            }
        }
        Expr::Bin(BinOp::Div, a, b) if e.uses_var(var) => {
            let p = part(a);
            out.extend(p.into_iter().map(|a| div(a, (**b).clone())));
        }
        e => out.push(e.clone()),
    }
}

impl Job<'_, '_, '_> {
    fn point(&self) -> Expr {
        sub(var(self.var), self.a.clone())
    }

    /// $\frac1{\Gamma(z)}$。0 以下の整数では 0
    fn over_gamma(z: Expr, value: f64) -> Option<Expr> {
        if value <= 0.0 && whole(value) {
            return None;
        }
        Some(if whole(value) && (value == 1.0 || value == 2.0) { one() } else { call1(Func::Gamma, z) })
    }

    /// 係数 `c` の $(x-a)^p$ の ν 階（リーマン–リウヴィル）
    fn power(&self, c: Expr, p: Expr, p_value: f64) -> Result<Expr, String> {
        if p_value <= -1.0 {
            return Err(format!("始まりの点の近くで (x − a)^({}) と同じ速さで大きくなるので、積分が有限になりません", shown(p_value)));
        }
        let up = |z: &Expr| add(z.clone(), one());
        let (q, q_value) = (sub(p.clone(), self.order.clone()), p_value - self.v);
        let Some(under) = Self::over_gamma(up(&q), q_value + 1.0) else { return Ok(Expr::Num(0.0)) };
        let top = Self::over_gamma(up(&p), p_value + 1.0).unwrap_or_else(one);
        let moved = if q_value == 0.0 { one() } else if q_value == 1.0 { self.point() } else { pow(self.point(), q) };
        Ok(mul(mul(c, div(top, under)), moved))
    }

    /// 変数の 1 次式なら、傾き
    fn slope(&self, e: &Expr) -> Option<Expr> {
        if !e.uses_var(self.var) {
            return None;
        }
        let d = crate::diff::diff(e, self.var).ok()?;
        if !d.uses_var(self.var) {
            return Some(d);
        }
        // 0·x が残っただけの式
        let second = crate::diff::diff(&d, self.var).ok()?;
        (is_zero(&second)).then(|| put(&d, self.var, &Expr::Num(0.0)))
    }

    /// `b` が $m(x-a)$（m > 0）なら m
    fn from_start(&mut self, b: &Expr) -> Option<Expr> {
        let m = self.slope(b)?;
        let at = put(b, self.var, &self.a.clone());
        (value(self.x, &at)?.abs() < 1e-14 && value(self.x, &m)? > 0.0).then_some(m)
    }

    /// 1 つの項を、係数・$(x-a)$ のべき・残りに分ける
    fn factor(&mut self, e: &Expr) -> Factor {
        let mut out = Factor { c: one(), p: Expr::Num(0.0), p_value: 0.0, rest: one() };
        self.take(e, false, &mut out);
        out
    }

    fn take(&mut self, e: &Expr, inverse: bool, out: &mut Factor) {
        let times = |a: Expr, b: Expr| if inverse { div(a, b) } else { mul(a, b) };
        if !e.uses_var(self.var) {
            out.c = times(out.c.clone(), e.clone());
            return;
        }
        let powered = match e {
            Expr::Bin(BinOp::Mul, a, b) => {
                self.take(a, inverse, out);
                self.take(b, inverse, out);
                return;
            }
            Expr::Bin(BinOp::Div, a, b) => {
                self.take(a, inverse, out);
                self.take(b, !inverse, out);
                return;
            }
            Expr::Neg(a) => {
                self.take(a, inverse, out);
                out.c = neg(out.c.clone());
                return;
            }
            Expr::Bin(BinOp::Pow, b, p) if !p.uses_var(self.var) => Some(((**b).clone(), (**p).clone())),
            Expr::Call(Func::Sqrt, b) => b.first().map(|b| (b.clone(), div(one(), Expr::Num(2.0)))),
            Expr::Call(Func::Surd, b) => if let [b, n] = b.as_slice() { Some((b.clone(), div(one(), n.clone()))) } else { None },
            Expr::Var(_) | Expr::Bin(BinOp::Add | BinOp::Sub, ..) => Some((e.clone(), one())),
            _ => None,
        };
        if let Some((b, p)) = powered {
            if let (Some(m), Some(v)) = (self.from_start(&b), value(self.x, &p)) {
                if !is_one(&m) {
                    out.c = times(out.c.clone(), pow(m, p.clone()));
                }
                out.p = if inverse { sub(out.p.clone(), p) } else { add(out.p.clone(), p) };
                out.p_value += if inverse { -v } else { v };
                return;
            }
        }
        out.rest = times(out.rest.clone(), e.clone());
    }

    /// 指数 $e^{g}$（g は 1 次式）なら、g と傾き
    fn exponent(&self, e: &Expr) -> Option<(Expr, Expr)> {
        let g = match e {
            Expr::Call(Func::Exp, a) => a.first()?.clone(),
            Expr::Bin(BinOp::Pow, b, g) if **b == Expr::Const(Constant::E) => (**g).clone(),
            Expr::Bin(BinOp::Pow, b, g) if !b.uses_var(self.var) && value_positive(b) => mul(call1(Func::Ln, (**b).clone()), (**g).clone()),
            _ => return None,
        };
        let s = self.slope(&g)?;
        Some((g, s))
    }

    /// 式の答えに直せない項があるか（数値の求積が要る）
    fn is_hard(&mut self, f: &Expr) -> bool {
        if taylor(f, self.var, &self.a).is_some() {
            return false;
        }
        let mut items = Vec::new();
        addends(f, self.var, &mut items);
        items.iter().any(|t| {
            let k = self.factor(t);
            taylor(&k.rest, self.var, &self.a).is_none() && !(k.p_value == 0.0 && self.exponent(&k.rest).is_some())
        })
    }

    /// ν 階（ν < 0 は積分）のリーマン–リウヴィル
    fn operate(&mut self, f: &Expr) -> Result<Expr, String> {
        let mut out = Vec::new();
        let mut hard = Vec::new();
        // 多項式は、分けずに a のまわりの係数で
        let mut items = Vec::new();
        if taylor(f, self.var, &self.a).is_some() { items.push(f.clone()) } else { addends(f, self.var, &mut items) }
        for t in items {
            let k = self.factor(&t);
            if let Some(c) = taylor(&k.rest, self.var, &self.a) {
                for (j, c) in c.into_iter().enumerate() {
                    if !is_zero(&c) {
                        out.push(self.power(mul(k.c.clone(), c), add(k.p.clone(), num(j as f64)), k.p_value + j as f64)?);
                    }
                }
                continue;
            }
            if k.p_value == 0.0 {
                if let Some((g, s)) = self.exponent(&k.rest) {
                    out.push(mul(k.c, self.exponential(&g, &s)));
                    continue;
                }
            }
            hard.push(k);
        }
        if !hard.is_empty() {
            if self.exact {
                return Err("分数階の微分・積分の式の答えは、べき (x − a)^p と指数の和だけ厳密に求めます（ほかは数値で計算します）".into());
            }
            out.push(self.quadrature(&hard)?);
        }
        Ok(sum(out))
    }

    /// 折れ目で分けた式の ν 階: $f=f_0+\sum_k[x\ge c_k](f_k-f_{k-1})$ の 1 つずつを、自分の始まりの点から
    fn by_parts(&mut self, mut parts: Vec<super::kinks::Part>, caputo: bool) -> Result<Expr, String> {
        let name = self.var;
        if caputo && self.v > 0.0 {
            // f, f′, …, f^(n−1) がつながっていないと、f^(n) を積分しても元の変わり方が入らない
            let n = self.v.ceil();
            for k in 0..n as usize {
                for w in parts.windows(2) {
                    let gap = put(&sub(diff_n(&w[1].f, name, k)?, diff_n(&w[0].f, name, k)?), name, &w[1].from);
                    if !value(self.x, &gap).is_some_and(|g| g.abs() < 1e-9) {
                        let what = if k == 0 { "f".to_string() } else { format!("f の {k} 階の導関数") };
                        return Err(format!(
                            "カプートの微分は、f の {n} 階の導関数を積分します。{what} が {} でとぶので、決まりません（リーマン–リウヴィルの D^α なら計算できます）",
                            shown(w[1].at)
                        ));
                    }
                }
            }
            for p in &mut parts {
                p.f = diff_n(&p.f, name, n as usize)?;
            }
            self.order = sub(self.order.clone(), num(n));
            self.v -= n;
        }
        let first = (self.a.clone(), self.a_value);
        let mut out = Vec::new();
        for (k, p) in parts.iter().enumerate() {
            (self.a, self.a_value) = (p.from.clone(), p.at);
            let f = if k == 0 { p.f.clone() } else { sub(p.f.clone(), parts[k - 1].f.clone()) };
            let e = self.operate(&f)?;
            if !is_zero(&e) {
                out.push(if k == 0 { e } else { super::kinks::after(name, &p.from, e, self.exact) });
            }
        }
        (self.a, self.a_value) = first;
        Ok(sum(out))
    }

    /// $e^{g}$ の ν 階（始まりは a）
    fn exponential(&mut self, g: &Expr, slope: &Expr) -> Expr {
        let from = self.point();
        let start = call1(Func::Exp, put(g, self.var, &self.a.clone()));
        let scaled = mul(slope.clone(), from.clone());
        let positive = value(self.x, slope).is_some_and(|s| s > 0.0);
        if positive && self.v.abs() == 0.5 {
            let part = mul(call1(Func::Exp, g.clone()), call1(Func::Erf, call1(Func::Sqrt, scaled)));
            let root = call1(Func::Sqrt, slope.clone());
            return if self.v < 0.0 { div(part, root) } else { add(div(start, call1(Func::Sqrt, mul(Expr::Const(Constant::Pi), from))), mul(root, part)) };
        }
        let b = sub(one(), self.order.clone());
        let series = Expr::Call(Func::Hyp1F1, vec![one(), b.clone(), scaled]);
        div(mul(mul(start, pow(from, neg(self.order.clone()))), series), call1(Func::Gamma, b))
    }

    /// 始まりが −∞（ワイル）: $e^{\lambda x}$（λ > 0）は λ^ν 倍、$\sin(\omega x+\varphi)$ は ω^ν 倍で位相が νπ/2 進む
    fn from_minus_infinity(&mut self, f: &Expr) -> Result<Expr, String> {
        let mut items = Vec::new();
        addends(f, self.var, &mut items);
        let mut out = Vec::new();
        for t in items {
            if !t.uses_var(self.var) {
                if self.v < 0.0 {
                    return Err("定数を −∞ から積分すると、有限になりません".into());
                }
                continue;
            }
            let (c, rest) = split_constant(&t, self.var);
            if let Some((g, s)) = self.exponent(&rest) {
                let l = value(self.x, &s).ok_or("指数の係数が、数に決まっていません")?;
                if l <= 0.0 {
                    return Err("−∞ に向かって 0 に近づかない指数は、−∞ から積分できません".into());
                }
                out.push(mul(c, mul(pow(s, self.order.clone()), call1(Func::Exp, g))));
                continue;
            }
            if let Expr::Call(w @ (Func::Sin | Func::Cos), g) = &rest {
                if let Some(s) = g.first().and_then(|g| self.slope(g)) {
                    let l = value(self.x, &s).ok_or("sin・cos の係数が、数に決まっていません")?;
                    if self.v <= -1.0 {
                        return Err("sin・cos を −∞ から 1 階以上積分すると、振動して値が決まりません".into());
                    }
                    let turn = mul(self.order.clone(), div(Expr::Const(Constant::Pi), Expr::Num(2.0)));
                    // 傾きが負なら、sin(−u) = −sin u・cos(−u) = cos u で正にしてから
                    let (c, s, g) = if l < 0.0 { (if *w == Func::Sin { neg(c) } else { c }, neg(s), neg(g[0].clone())) } else { (c, s, g[0].clone()) };
                    out.push(mul(c, mul(pow(s, self.order.clone()), call1(*w, add(g, turn)))));
                    continue;
                }
            }
            return Err("−∞ から始める分数階の微分・積分は、指数 e^{λx}（λ > 0）と sin・cos の和だけ計算できます（始まりの点を D_a^α の a で書いてください）".into());
        }
        Ok(sum(out))
    }

    /// $\frac{(x-a)^{\beta+p}}{\Gamma(\beta)}\int_0^1s^{\beta-1}(1-s)^pg(x-(x-a)s)\,ds$ を、ガウス・ヤコビの求積の和に。微分は、和の式を記号のまま微分する
    fn quadrature(&mut self, hard: &[Factor]) -> Result<Expr, String> {
        if let Some(k) = hard.iter().find(|k| k.p_value <= -1.0) {
            return Err(format!("始まりの点の近くで (x − a)^({}) と同じ速さで大きくなるので、積分が有限になりません", shown(k.p_value)));
        }
        let n = if self.v < 0.0 { 0.0 } else { self.v.ceil() };
        let beta = n - self.v;
        let (name, from) = (self.var, self.point());
        let make = |points: usize| -> Result<Expr, String> {
            let mut parts = Vec::new();
            for k in hard {
                let rule = jacobi(points, beta - 1.0, k.p_value);
                let terms = rule.into_iter().map(|(s, w)| {
                    let at = sub(var(name), mul(from.clone(), Expr::Num(s)));
                    mul(Expr::Num(w), put(&k.rest, name, &at))
                });
                let lead = div(pow(from.clone(), Expr::Num(beta + k.p_value)), Expr::Num(crate::special::gamma(beta.into()).re));
                parts.push(mul(mul(k.c.clone(), lead), sum(terms)));
            }
            diff_n(&sum(parts), name, n as usize)
        };
        self.refine(&[12, 24, 48, 96, 192, 384], make)
    }

    /// 点の数を倍にしながら、前との差が十分に小さくなるまで
    fn refine(&mut self, sizes: &[usize], make: impl Fn(usize) -> Result<Expr, String>) -> Result<Expr, String> {
        let mut before: Option<(Expr, Vec<f64>)> = None;
        let mut last = None;
        for &n in sizes {
            let e = make(n)?;
            let v = self.samples(&e)?;
            if let Some((_, w)) = &before {
                let gap = difference(w, &v);
                last = Some((e.clone(), gap, n));
                if gap < 1e-11 {
                    break;
                }
            }
            before = Some((e, v));
        }
        let (e, gap, n) = last.ok_or("内部エラー: 求積の段")?;
        if !gap.is_finite() {
            return Err("始まりの点から先で f の値が有限にならないので、分数階の積分ができません（始まりの点 a を、f が決まっている所にしてください）".into());
        }
        // 振動が速い・折れ目が多いなどで、点を増やしても値が落ち着かない
        if gap > 0.1 {
            return Err(format!("計算が大きすぎます: 分数階の微分・積分の求積が、{n} 点でも落ち着きません（f の振動が速すぎるか、とびがあります）"));
        }
        self.error = Some((self.error.map_or(gap, |(g, _)| g.max(gap)), n));
        Ok(e)
    }

    /// 始まりの点の先の、いくつかの点での値（ほかの座標は決めた数にする）
    fn samples(&mut self, e: &Expr) -> Result<Vec<f64>, String> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|n| n != self.var && !self.x.params.contains_key(n));
        let vars: Vec<&str> = std::iter::once(self.var).chain(names.iter().map(String::as_str)).collect();
        let p = Program::compile_with(e, &vars, self.x.params)?;
        crate::expand::note_params(p.used_params());
        let at: Vec<f64> = [0.13, 0.4, 0.9, 1.7, 3.1, 5.3, 8.0].iter().map(|d| self.a_value + d).collect();
        let others: Vec<Vec<f64>> = (1..vars.len()).map(|k| vec![0.31 + 0.17 * k as f64; at.len()]).collect();
        let inputs: Vec<&[f64]> = std::iter::once(at.as_slice()).chain(others.iter().map(Vec::as_slice)).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); at.len()];
        p.eval_batch(&inputs, &mut out);
        Ok(out.into_iter().map(|c| if c.im.abs() > 1e-9 * c.re.abs().max(1.0) { f64::NAN } else { c.re }).collect())
    }

    /// グリュンワルト–レトニコフの定義の和。$h=\frac{x-a}N$ を半分ずつにした 3 つの和から、$h$ と $h^2$ の誤差を消す
    fn by_definition(&mut self, f: &Expr) -> Result<Expr, String> {
        if self.exact {
            // 多項式の定義の和の極限は、リーマン–リウヴィルの微分と同じ（厳密値だけはその式で）
            if taylor(f, self.var, &self.a).is_some() {
                return self.operate(f);
            }
            return Err("グリュンワルト–レトニコフの微分は、極限の定義のまま数値で計算します".into());
        }
        let (v, name, from) = (self.v, self.var, self.point());
        let make = |n: usize| -> Result<Expr, String> {
            // 同じ点の重みをまとめる: 細かいほうの点に、粗い和の重みも足す
            let mut w = vec![0.0; n + 1];
            for (part, mix) in [(1usize, 8.0 / 3.0), (2, -2.0), (4, 1.0 / 3.0)] {
                let m = n / part;
                let mut c = (m as f64).powf(v);
                for k in 0..=m {
                    w[k * part] += mix * c;
                    c *= (k as f64 - v) / (k + 1) as f64;
                }
            }
            let terms = w.into_iter().enumerate().map(|(k, w)| {
                let at = sub(var(name), mul(from.clone(), Expr::Num(k as f64 / n as f64)));
                mul(num(w), put(f, name, &at))
            });
            Ok(mul(pow(from.clone(), num(-v)), sum(terms)))
        };
        self.refine(&[32, 64, 128], make)
    }
}

fn value_positive(b: &Expr) -> bool {
    super::literal(b).is_some_and(|v| v > 0.0)
}

/// 変数の無い因子と、残り
fn split_constant(e: &Expr, var: &str) -> (Expr, Expr) {
    match e {
        e if !e.uses_var(var) => (e.clone(), one()),
        Expr::Neg(a) => {
            let (c, r) = split_constant(a, var);
            (neg(c), r)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((c, r), (d, s)) = (split_constant(a, var), split_constant(b, var));
            (mul(c, d), mul(r, s))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => {
            let (c, r) = split_constant(a, var);
            (div(c, (**b).clone()), r)
        }
        e => (one(), e.clone()),
    }
}

fn difference(a: &[f64], b: &[f64]) -> f64 {
    // 値の無い点（f の値の範囲の外）は比べない。全部無ければ無限大
    let pairs: Vec<f64> = a.iter().zip(b).filter(|(a, b)| a.is_finite() && b.is_finite()).map(|(a, b)| (a - b).abs() / b.abs().max(1.0)).collect();
    if pairs.is_empty() { f64::INFINITY } else { pairs.into_iter().fold(0.0, f64::max) }
}

/// 多項式 `e` の、`a` のまわりの係数 $\frac{e^{(j)}(a)}{j!}$。多項式でなければ None
pub(super) fn taylor(e: &Expr, var: &str, a: &Expr) -> Option<Vec<Expr>> {
    if !crate::expand::is_polynomial_in(e, var) {
        return None;
    }
    let zero = matches!(a, Expr::Num(v) if *v == 0.0);
    if zero {
        return crate::expand::polynomial_coefficients(e, var);
    }
    // x = a + s を入れて、s の係数
    let own = "#s";
    let moved = put(e, var, &bin(BinOp::Add, a.clone(), Expr::Var(own.into())));
    crate::expand::polynomial_coefficients(&moved, own)
}

/// $\int_0^1s^{\alpha}(1-s)^{\beta}g(s)\,ds$ の n 点のガウスの求積（点と重み）。3 項漸化式の行列の固有値から
pub(super) fn jacobi(n: usize, alpha: f64, beta: f64) -> Vec<(f64, f64)> {
    // [−1, 1] の重み (1−t)^a (1+t)^b で、s = (1+t)/2 とする: a = beta, b = alpha
    let (a, b) = (beta, alpha);
    let mut d = vec![0.0; n];
    let mut e = vec![0.0; n];
    for k in 0..n {
        let kf = k as f64;
        let c = 2.0 * kf + a + b;
        d[k] = if k == 0 { (b - a) / (a + b + 2.0) } else { (b * b - a * a) / (c * (c + 2.0)) };
        if k + 1 < n {
            let j = kf + 1.0;
            let c = 2.0 * j + a + b;
            let q = if k == 0 {
                4.0 * (1.0 + a) * (1.0 + b) / ((2.0 + a + b).powi(2) * (3.0 + a + b))
            } else {
                4.0 * j * (j + a) * (j + b) * (j + a + b) / (c * c * (c + 1.0) * (c - 1.0))
            };
            e[k] = q.sqrt();
        }
    }
    let first = tridiagonal(&mut d, &mut e);
    let g = |z: f64| crate::special::gamma(z.into()).re;
    let total = g(alpha + 1.0) * g(beta + 1.0) / g(alpha + beta + 2.0);
    let mut out: Vec<(f64, f64)> = d.iter().zip(&first).map(|(t, z)| ((1.0 + t) / 2.0, total * z * z)).collect();
    out.sort_by(|p, q| p.0.total_cmp(&q.0));
    out
}

/// 対称 3 重対角行列（対角 d・となり e）の固有値を d に入れ、固有ベクトルの 1 つ目の成分を返す（QL 法）
fn tridiagonal(d: &mut [f64], e: &mut [f64]) -> Vec<f64> {
    let n = d.len();
    let mut z = vec![0.0; n];
    z[0] = 1.0;
    for l in 0..n {
        for _ in 0..60 {
            let m = (l..n - 1).find(|&m| e[m].abs() <= f64::EPSILON * (d[m].abs() + d[m + 1].abs())).unwrap_or(n - 1);
            if m == l {
                break;
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[m] - d[l] + e[l] / (g + r.copysign(g));
            let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
            let mut early = false;
            for i in (l..m).rev() {
                let f = s * e[i];
                let b = c * e[i];
                r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    early = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                r = (d[i] - g) * s + 2.0 * c * b;
                p = s * r;
                d[i + 1] = g + p;
                g = c * r - b;
                let f = z[i + 1];
                z[i + 1] = s * z[i] + c * f;
                z[i] = c * z[i] - s * f;
            }
            if !early {
                d[l] -= p;
                e[l] = g;
                e[m] = 0.0;
            }
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::jacobi;

    #[test]
    fn jacobi_rule_integrates_polynomials() {
        // ∫₀¹ s^(−1/2) (1−s)^p s^j ds = B(j + 1/2, p + 1)
        let g = |z: f64| crate::special::gamma(z.into()).re;
        for (alpha, beta) in [(-0.5, 0.0), (-0.9, 0.0), (0.3, 0.5), (-0.5, -0.5), (2.0, 0.0)] {
            for n in [4usize, 12, 48] {
                let rule = jacobi(n, alpha, beta);
                for j in [0i32, 1, 3, 7] {
                    if j as usize >= 2 * n {
                        continue;
                    }
                    let got: f64 = rule.iter().map(|(s, w)| w * s.powi(j)).sum();
                    let want = g(f64::from(j) + alpha + 1.0) * g(beta + 1.0) / g(f64::from(j) + alpha + beta + 2.0);
                    assert!((got - want).abs() < 1e-12 * want.max(1.0), "{alpha} {beta} {n} {j}: {got} {want}");
                }
            }
        }
    }
}
