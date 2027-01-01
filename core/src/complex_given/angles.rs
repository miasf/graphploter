//! 主値の偏角・対数・累乗の等式。
//!
//! - $\operatorname{Arg}(zw)$ は、$2\pi$ の倍数を除けば $\operatorname{Arg}z+\operatorname{Arg}w$。上の行（$\operatorname{Re}z>0$ など）から分かる範囲で
//!   和が $(-\pi,\pi]$ に入れば、そのまま等しい。$\operatorname{Log}$ も同じ
//! - $2\pi$ を法とする合同式は、角の 1 次式の係数を比べる（2 つの値がどれも決まる、0 でない数の全部で）
//! - 主値の累乗 $z^a=e^{a\operatorname{Log}z}$ は、$e$ の肩の式を比べる

use std::collections::BTreeMap;

use super::{Ask, Found, Kind, Sign};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::textbook::chance::poly::{Frac, Poly};

/// 合同式の行 `mod((A)-(B),2 pi )=0`（画面の $A\equiv B\pmod{2\pi}$）を、等式 `A=B` の文に
pub(super) fn modulo(source: &str) -> Option<String> {
    let t = source.trim().strip_prefix("mod(")?;
    let tight: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if !tight.ends_with(",2pi)=0") && !tight.ends_with(",2{pi})=0") {
        return None;
    }
    let inner = t.rsplit_once(',')?.0.trim();
    let end = crate::views::set_of_sets::matching(inner)?;
    let (l, rest) = (&inner[..=end], inner[end + 1..].trim().strip_prefix('-')?);
    Some(format!("{l}={rest}"))
}

/// 量化した文 $\exists k\in\mathbb Z\ \operatorname{Arg}(zw)=\operatorname{Arg}z+\operatorname{Arg}w+2\pi k$ の、省いた「0 でないどの z・w でも」を補った文
pub(super) fn some_turn(source: &str, failed: bool) -> Option<String> {
    if !failed || !source.trim_start().starts_with("@exists(") || !["{Arg}", "{Log}"].iter().any(|w| source.contains(w)) {
        return None;
    }
    let s = crate::generic::Scan::new(source)?;
    let end = s.close(1)?;
    let own = s.arguments(1, end).first()?.split('∈').next()?.trim().to_string();
    let free: Vec<String> = s.names().into_iter().filter(|n| *n != own && !matches!(n.as_str(), "Arg" | "Log")).collect();
    let plane = |n: &String| n.starts_with(['z', 'w']) && n[1..].chars().all(|c| c.is_ascii_digit());
    (!free.is_empty() && free.iter().all(plane)).then(|| format!("{}{source}", free.iter().map(|n| format!("@forall({}∈ℂ∖⦃0⦄) ", crate::generic::body::written(n))).collect::<String>()))
}

/// $\operatorname{Log}z$ の中身。画面は、複素数として読む印の $+0i$ を付ける
fn plain(u: &Expr) -> &Expr {
    match u {
        Expr::Bin(BinOp::Add, a, b) if matches!(&**b, Expr::Bin(BinOp::Mul, x, y) if matches!((&**x, &**y), (Expr::Num(0.0), Expr::Const(Constant::I)) | (Expr::Const(Constant::I), Expr::Num(0.0)))) => a,
        u => u,
    }
}

/// 角の 1 次式: 文字の偏角の係数と、$\pi$ の係数
#[derive(Debug, Clone, Default, PartialEq)]
struct Turn {
    args: BTreeMap<String, Rat>,
    /// $\ln\lvert z\rvert$ の係数（$\operatorname{Log}$ のとき）
    sizes: BTreeMap<String, Rat>,
    pi: Rat,
}

impl Turn {
    fn plus(mut self, o: &Turn, by: &Rat) -> Turn {
        for (mine, other) in [(&mut self.args, &o.args), (&mut self.sizes, &o.sizes)] {
            for (n, c) in other {
                let v = mine.remove(n).unwrap_or(Rat::ZERO) + c.clone() * by.clone();
                if v != Rat::ZERO {
                    mine.insert(n.clone(), v);
                }
            }
        }
        self.pi += o.pi.clone() * by.clone();
        self
    }

    fn scaled(&self, by: &Rat) -> Turn {
        Turn::default().plus(self, by)
    }
}

/// 角の範囲（$\pi$ を 1 とする）。端を含むか
#[derive(Debug, Clone)]
struct Range {
    lo: Rat,
    hi: Rat,
    /// 下の端・上の端の値も取るか
    ends: [bool; 2],
}

fn rat(a: i64, b: i64) -> Rat {
    Rat::from(a) / Rat::from(b)
}

struct Page<'a> {
    ask: &'a Ask<'a>,
    /// 合同式か（$2\pi$ の倍数の差を見ない）
    loose: bool,
}

impl Page<'_> {
    fn number(e: &Expr) -> Option<Rat> {
        match e {
            Expr::Num(v) => rat_of_literal(*v),
            Expr::Neg(a) => Some(-Page::number(a)?),
            Expr::Bin(BinOp::Div, a, b) => {
                let b = Page::number(b)?;
                (b != Rat::ZERO).then(|| Some(Page::number(a)? / b))?
            }
            _ => None,
        }
    }

    /// 積・商・整数の累乗・共役の、偏角（$2\pi$ の倍数を除く）と大きさ
    fn formal(&self, u: &Expr) -> Option<Turn> {
        Some(match u {
            Expr::Var(n) => match self.ask.kind(n)? {
                Kind::Positive => Turn { sizes: BTreeMap::from([(n.clone(), Rat::ONE)]), ..Turn::default() },
                Kind::Complex | Kind::Either => Turn { args: BTreeMap::from([(n.clone(), Rat::ONE)]), sizes: BTreeMap::from([(n.clone(), Rat::ONE)]), ..Turn::default() },
                _ => return None,
            },
            Expr::Num(1.0) => Turn::default(),
            // e^{iθ}（θ は実数の 1 次式）
            Expr::Bin(BinOp::Pow, e, k) if matches!(**e, Expr::Const(Constant::E)) => {
                let angle = match &**k {
                    Expr::Bin(BinOp::Mul, a, b) if matches!(**a, Expr::Const(Constant::I)) => self.angle(b)?,
                    Expr::Bin(BinOp::Mul, a, b) if matches!(**b, Expr::Const(Constant::I)) => self.angle(a)?,
                    _ => return None,
                };
                Turn { sizes: BTreeMap::new(), ..angle }
            }
            Expr::Const(Constant::I) => Turn { pi: rat(1, 2), ..Turn::default() },
            Expr::Neg(a) => {
                let mut t = self.formal(a)?;
                t.pi += Rat::ONE;
                t
            }
            Expr::Bin(BinOp::Mul, a, b) => self.formal(a)?.plus(&self.formal(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Div, a, b) => self.formal(a)?.plus(&self.formal(b)?, &Rat::from(-1)),
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = Page::number(k).filter(|k| k.is_int())?;
                self.formal(a)?.scaled(&k)
            }
            Expr::Call(Func::Conj, a) => {
                let t = self.formal(&a[0])?;
                Turn { args: t.scaled(&Rat::from(-1)).args, sizes: t.sizes, pi: -t.pi }
            }
            _ => return None,
        })
    }

    /// 文字の偏角の範囲
    fn range(&self, n: &str) -> Range {
        // 実数の文字の角は、条件の行が無ければ、どこまでも
        let real = self.ask.kind(n) == Some(Kind::Real);
        let mut out = if real { Range { lo: Rat::from(-1000), hi: Rat::from(1000), ends: [false, false] } } else { Range { lo: Rat::from(-1), hi: Rat::ONE, ends: [false, true] } };
        let mut cut = |lo: Option<(Rat, bool)>, hi: Option<(Rat, bool)>| {
            if let Some((v, held)) = lo {
                if v > out.lo {
                    out.lo = v;
                    out.ends[0] = held;
                } else if v == out.lo {
                    out.ends[0] = out.ends[0] && held;
                }
            }
            if let Some((v, held)) = hi {
                if v < out.hi {
                    out.hi = v;
                    out.ends[1] = held;
                } else if v == out.hi {
                    out.ends[1] = out.ends[1] && held;
                }
            }
        };
        for a in &self.ask.given {
            for (l, r, sign) in [(&a.l, &a.r, a.sign), (&a.r, &a.l, match a.sign { Sign::Lt => Sign::Gt, Sign::Le => Sign::Ge, Sign::Gt => Sign::Lt, Sign::Ge => Sign::Le, s => s })] {
                if let (true, Expr::Var(m)) = (real, l) {
                    let Some(v) = self.angle(r).filter(|t| t.args.is_empty()).map(|t| t.pi).filter(|_| m == n) else { continue };
                    match sign {
                        Sign::Gt | Sign::Ge => cut(Some((v, sign == Sign::Ge)), None),
                        Sign::Lt | Sign::Le => cut(None, Some((v, sign == Sign::Le))),
                        _ => {}
                    }
                    continue;
                }
                let Expr::Call(f, u) = l else { continue };
                if !matches!(&u[0], Expr::Var(m) if m == n) {
                    continue;
                }
                let zero = *r == Expr::Num(0.0);
                let half = || rat(1, 2);
                match (f, sign) {
                    (Func::Re, Sign::Gt) if zero => cut(Some((-half(), false)), Some((half(), false))),
                    (Func::Re, Sign::Ge) if zero => cut(Some((-half(), true)), Some((half(), true))),
                    (Func::Im, Sign::Gt) if zero => cut(Some((Rat::ZERO, false)), Some((Rat::ONE, false))),
                    (Func::Im, Sign::Ge) if zero => cut(Some((Rat::ZERO, true)), None),
                    (Func::Im, Sign::Lt) if zero => cut(None, Some((Rat::ZERO, false))),
                    (Func::Arg, s) => {
                        let Some(v) = self.angle(r).filter(|t| t.args.is_empty()).map(|t| t.pi) else { continue };
                        match s {
                            Sign::Gt | Sign::Ge => cut(Some((v, s == Sign::Ge)), None),
                            Sign::Lt | Sign::Le => cut(None, Some((v, s == Sign::Le))),
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// 1 次式の値が、いつも $(-\pi,\pi]$ に入るか
    fn principal(&self, t: &Turn) -> bool {
        let (mut lo, mut hi, mut low, mut high) = (t.pi.clone(), t.pi.clone(), true, true);
        for (n, c) in &t.args {
            let r = self.range(n);
            let (a, b) = (r.lo * c.clone(), r.hi * c.clone());
            let (a, b, ends) = if *c > Rat::ZERO { (a, b, r.ends) } else { (b, a, [r.ends[1], r.ends[0]]) };
            lo += a;
            hi += b;
            low = low && ends[0];
            high = high && ends[1];
        }
        (lo > Rat::from(-1) || lo == Rat::from(-1) && !low) && hi <= Rat::ONE
    }

    /// 主値 $\operatorname{Arg}u$・$\operatorname{Log}u$
    fn taken(&self, u: &Expr) -> Option<Turn> {
        let t = self.formal(plain(u))?;
        if self.loose {
            return Some(t);
        }
        // 2π の倍数を足して、主値の範囲に入るもの
        [0, 2, -2, 4, -4].into_iter().map(|k| Turn { pi: t.pi.clone() + Rat::from(k), ..t.clone() }).find(|t| self.principal(t))
    }

    /// 角の式（$\operatorname{Arg}$ の 1 次式）
    fn angle(&self, e: &Expr) -> Option<Turn> {
        Some(match e {
            Expr::Const(Constant::Pi) => Turn { pi: Rat::ONE, ..Turn::default() },
            Expr::Num(0.0) => Turn::default(),
            Expr::Var(n) if self.ask.kind(n) == Some(Kind::Real) => Turn { args: BTreeMap::from([(n.clone(), Rat::ONE)]), ..Turn::default() },
            Expr::Call(Func::Arg, u) => Turn { sizes: BTreeMap::new(), ..self.taken(&u[0])? },
            // Re z > 0 の下の arctan(Im z/Re z)
            Expr::Call(Func::Atan, u) => {
                let Expr::Bin(BinOp::Div, a, b) = &u[0] else { return None };
                let (Expr::Call(Func::Im, p), Expr::Call(Func::Re, q)) = (&**a, &**b) else { return None };
                let Expr::Var(n) = &p[0] else { return None };
                let r = self.range(n);
                let right = p == q && r.lo >= rat(-1, 2) && r.hi <= rat(1, 2) && !(r.ends[0] && r.lo == rat(-1, 2)) && !(r.ends[1] && r.hi == rat(1, 2));
                right.then(|| Turn { args: BTreeMap::from([(n.clone(), Rat::ONE)]), ..Turn::default() })?
            }
            Expr::Neg(a) => self.angle(a)?.scaled(&Rat::from(-1)),
            Expr::Bin(BinOp::Add, a, b) => self.angle(a)?.plus(&self.angle(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => self.angle(a)?.plus(&self.angle(b)?, &Rat::from(-1)),
            Expr::Bin(BinOp::Mul, a, b) => match (Page::number(a), Page::number(b)) {
                (Some(k), _) => self.angle(b)?.scaled(&k),
                (_, Some(k)) => self.angle(a)?.scaled(&k),
                _ => return None,
            },
            Expr::Bin(BinOp::Div, a, b) => self.angle(a)?.scaled(&(Rat::ONE / Page::number(b).filter(|v| *v != Rat::ZERO)?)),
            _ => return None,
        })
    }

    /// 対数の式（$\operatorname{Log}$ の 1 次式。$\pi i$ の数の倍も）
    fn log(&self, e: &Expr) -> Option<Turn> {
        Some(match e {
            Expr::Num(0.0) => Turn::default(),
            Expr::Call(Func::Ln, u) => self.taken(&u[0])?,
            Expr::Neg(a) => self.log(a)?.scaled(&Rat::from(-1)),
            Expr::Bin(BinOp::Add, a, b) => self.log(a)?.plus(&self.log(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => self.log(a)?.plus(&self.log(b)?, &Rat::from(-1)),
            Expr::Bin(BinOp::Mul, a, b) => match (Page::number(a), Page::number(b)) {
                _ if matches!(**b, Expr::Const(Constant::I)) => Turn { sizes: BTreeMap::new(), ..self.angle(a)? },
                _ if matches!(**a, Expr::Const(Constant::I)) => Turn { sizes: BTreeMap::new(), ..self.angle(b)? },
                (Some(k), _) => self.log(b)?.scaled(&k),
                (_, Some(k)) => self.log(a)?.scaled(&k),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn uses(e: &Expr, f: Func) -> bool {
        let hit = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Call(g, _) if *g == f));
            None
        });
        hit.get()
    }

    /// 両辺の差
    fn gap(&self, l: &Expr, r: &Expr) -> Option<Turn> {
        let logs = [l, r].iter().any(|e| Page::uses(e, Func::Ln));
        let read = |e: &Expr| if logs { self.log(e) } else { self.angle(e) };
        Some(read(l)?.plus(&read(r)?, &Rat::from(-1)))
    }
}

/// 条件の下の $\operatorname{Log}u$ を、$\operatorname{Log}z,\operatorname{Log}w$ の 1 次式に（偏角の和が主値の範囲に入るとき）
fn logarithm(u: &Expr, ask: &Ask) -> Option<Poly> {
    let t = Page { ask, loose: false }.taken(u)?;
    if t.args != t.sizes {
        return None;
    }
    let turn = Poly::var("#i").mul(&Poly::var("#pi"))?.scale(&t.pi);
    Some(t.args.iter().fold(turn, |p, (n, c)| p.add(&Poly::var(&format!("#L{n}")).scale(c))))
}

/// 複素数の累乗の式 $e^E$ の $E$。$\operatorname{Log}z$ は文字 `#Lz`
fn exponent(e: &Expr, ask: &Ask) -> Option<Poly> {
    let value = |e: &Expr| -> Option<Poly> {
        // 肩の式。Log z を文字に
        let e = e.rewrite(&|x| match x {
            Expr::Call(Func::Ln, u) => match plain(&u[0]) {
                Expr::Var(n) => Some(Expr::Var(format!("#L{n}"))),
                _ => None,
            },
            Expr::Const(Constant::I) => Some(Expr::Var("#i".into())),
            Expr::Const(Constant::Pi) => Some(Expr::Var("#pi".into())),
            _ => None,
        });
        let leaf = |n: &str| (n.starts_with('#') || ask.kind(n).is_some()).then(|| Frac::of(Poly::var(n)));
        let f = crate::textbook::chance::poly::read(&e, &leaf)?;
        f.1.letters().is_empty().then(|| Some(f.0.scale(&(Rat::ONE / f.1.eval(&|_| None)?))))?
    };
    Some(match e {
        Expr::Num(1.0) => Poly::num(Rat::ZERO),
        Expr::Bin(BinOp::Mul, a, b) => exponent(a, ask)?.add(&exponent(b, ask)?),
        Expr::Bin(BinOp::Div, a, b) => exponent(a, ask)?.sub(&exponent(b, ask)?),
        Expr::Bin(BinOp::Pow, a, k) => match &**a {
            Expr::Const(Constant::E) => value(k)?,
            Expr::Var(n) if matches!(ask.kind(n), Some(Kind::Complex | Kind::Either)) => Poly::var(&format!("#L{n}")).mul(&value(k)?)?,
            u => logarithm(u, ask)?.mul(&value(k)?)?,
        },
        Expr::Call(Func::Sqrt, u) => logarithm(&u[0], ask)?.scale(&rat(1, 2)),
        Expr::Call(Func::Exp, a) => value(&a[0])?,
        Expr::Var(n) if ask.kind(n) == Some(Kind::Complex) => Poly::var(&format!("#L{n}")),
        _ => return None,
    })
}

/// 等式が、条件の下の主値で成り立つか
pub(super) fn proved(ask: &Ask) -> Option<String> {
    let page = Page { ask, loose: false };
    if !ask.claim.iter().all(|a| a.sign == Sign::Eq) {
        return None;
    }
    let turned = |e: &Expr| [Func::Arg, Func::Ln].iter().any(|f| Page::uses(e, *f));
    if ask.claim.iter().all(|a| turned(&a.l) || turned(&a.r)) && ask.claim.iter().all(|a| page.gap(&a.l, &a.r) == Some(Turn::default())) {
        return Some("偏角の和が、条件の下で −π より大きく π 以下に入ります".into());
    }
    let powers = ask.claim.iter().all(|a| {
        let free_power = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            let _ = e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Bin(BinOp::Pow, b, k) if !matches!(**b, Expr::Const(_) | Expr::Num(_)) && !matches!(**k, Expr::Num(_))) || matches!(x, Expr::Call(Func::Sqrt, u) if !matches!(u[0], Expr::Num(_))));
                None
            });
            hit.get()
        };
        (free_power(&a.l) || free_power(&a.r)) && exponent(&a.l, ask).zip(exponent(&a.r, ask)).is_some_and(|(p, q)| p.sub(&q).is_zero())
    });
    powers.then(|| "累乗は主値 zᵃ = e^{a Log z}。e の肩の式が同じ".into())
}

/// $2\pi$ を法とする等式
pub(super) fn congruent(ask: &Ask) -> Option<Found> {
    let [a] = ask.claim.as_slice() else { return None };
    let gap = Page { ask, loose: true }.gap(&a.l, &a.r)?;
    let whole = gap.pi.clone() / Rat::from(2);
    if gap.args.is_empty() && whole.is_int() {
        return Some(Found::True("2π の倍数の差を除いて、偏角の和が同じ。0 の偏角は決まりません".into()));
    }
    // 1 つの文字だけを動かせば、差は 2π の倍数でなくなる。条件があれば、言えるとは限らない
    if !ask.given.is_empty() || ask.letters.iter().any(|l| l.kind != Kind::Complex) {
        return None;
    }
    let at = |angle: &dyn Fn(usize) -> Rat| gap.args.values().enumerate().fold(gap.pi.clone(), |s, (k, c)| s + c.clone() * angle(k));
    let names: Vec<&String> = gap.args.keys().collect();
    // 偏角 0・π/2・π/3 の点
    let tries: [(&str, Rat); 4] = [("1", Rat::ZERO), ("i", rat(1, 2)), ("e^{πi/3}", rat(1, 3)), ("1+i", rat(1, 4))];
    for pick in 0..tries.len().pow(names.len() as u32).min(256) {
        let j = |k: usize| pick / tries.len().pow(k as u32) % tries.len();
        if !(at(&|k| tries[j(k)].1.clone()) / Rat::from(2)).is_int() {
            let all: Vec<String> = ask.letters.iter().map(|l| {
                let v = names.iter().position(|n| **n == l.name).map_or("1", |k| tries[j(k)].0);
                format!("{} = {v}", crate::expand::screen_name(&l.name))
            }).collect();
            return Some(Found::Broken(all.join("、")));
        }
    }
    None
}
