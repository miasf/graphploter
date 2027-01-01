//! 母数が文字の分布の、母関数・区間の確率・最大と最小の確率を、乱数の無い ∀ の文に書き直す（[`super::density`] の続き）。
//!
//! | 行 | 書き直し |
//! |---|---|
//! | $E[e^{tX}]=\dots$・$E[s^X]=\dots$ | 分布ごとの母関数の式と、有限になる $t$ の範囲 |
//! | $P(a\le X\le b)$・$P(\lvert X-\mu\rvert\le k\sigma)$ | 分布関数の差。正規分布は $\operatorname{erf}$ の奇関数の形にそろえる |
//! | $P(\max(X_1,\dots,X_n)\le x)$ | 分布関数の $n$ 乗 |
//! | $P(X<Y)$（指数分布どうし） | $\frac\lambda{\lambda+\mu}$ |
//! | $\sum_{k=0}^nP(X=k)$ | 確率関数の和 |
//!
//! その前に、母数と文字に数を入れて両辺を比べる（[`Row::outside`]）。分布の式の使えない所（$t<0$ の $P(X>t)$ は 1）も、そのままの確率で計算するので、
//! $\forall t\in\mathbb R\ P(X>t)=e^{-\lambda t}$ は偽と分かる

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::claims::{sampled, settings, with, Conditions, Question, Reading};
use super::expected::{content, Atom, Page, UNIT};
use super::finite::{holds, shown, Range};
use super::laws::{title, Law};
use super::poly::{Frac, Key, Poly};
use super::tree::{index, number, random, Head, Link, Node, Tree};
use crate::exact::num::{as_int, Rat};
use crate::functions::Func;
use crate::generic::body::written;
use crate::parser::{BinOp, Constant, Expr, Rel};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{matching, name_of, outside, split};

/// 書き直した結果
pub(super) enum Out {
    /// 判定に渡す ∀ の文と、注
    Statement(String, String),
    /// 答え
    Told(String),
}

/// 計算エンジンの文
pub(super) fn text(e: &Expr) -> Option<String> {
    Some(match e {
        Expr::Num(v) => format!("{v}"),
        Expr::Const(Constant::Pi) => " pi ".into(),
        Expr::Const(Constant::E) => "e".into(),
        Expr::Const(Constant::I) => "i".into(),
        Expr::Var(n) if index(n).is_some() => super::placeholder(index(n)?),
        Expr::Var(n) => written(n),
        Expr::Neg(a) => format!("(-{})", text(a)?),
        Expr::Bin(op, a, b) => {
            let (a, b) = (text(a)?, text(b)?);
            match op {
                BinOp::Add => format!("({a}+{b})"),
                BinOp::Sub => format!("({a}-{b})"),
                BinOp::Mul => format!("({a}*{b})"),
                BinOp::Div => format!("(({a})/({b}))"),
                BinOp::Pow => format!("({a})^({b})"),
            }
        }
        Expr::Call(Func::NCr, v) => format!(" nCr({},{})", text(&v[0])?, text(&v[1])?),
        Expr::Call(f, v) => {
            let name = match f {
                Func::Exp => "exp",
                Func::Ln => "ln",
                Func::Sqrt => "sqrt",
                Func::Abs => "abs",
                Func::Sin => "sin",
                Func::Cos => "cos",
                _ => return None,
            };
            format!(" {name}({})", v.iter().map(text).collect::<Option<Vec<_>>>()?.join(","))
        }
        _ => return None,
    })
}

/// 約した式の文
fn frac_text(page: &Page, f: &Frac) -> Option<String> {
    let f = reduced(f)?;
    let poly = |p: &Poly| -> Option<String> {
        if p.is_zero() {
            return Some("0".into());
        }
        // 文字 1 つは括弧なし（範囲の書き方をそろえる）
        if let (1, Some((k, c))) = (p.0.len(), p.0.iter().next()) {
            if let (1, Some((n, 1)), true) = (k.len(), k.iter().next().map(|(n, e)| (n, *e)), *c == Rat::ONE) {
                if page.atom(n).is_none() && n != "π" && n != UNIT {
                    return Some(written(n));
                }
            }
        }
        let mut out = String::new();
        for (k, c) in &p.0 {
            let mut t = format!("+(({})/({}))", c.numerator(), c.denominator());
            for (n, e) in k {
                let n = match page.atom(n) {
                    Some(Atom::Root(u)) if u.letters().iter().all(|m| page.atom(m).is_none()) => format!("sqrt({})", u.0.iter().map(|(k, c)| format!("+(({})/({})){}", c.numerator(), c.denominator(), k.iter().map(|(n, e)| format!("*{}^({e})", written(n))).collect::<String>())).collect::<String>().trim_start_matches('+')),
                    Some(_) => return None,
                    None if n == "π" => " pi ".into(),
                    None if n == UNIT => "i".into(),
                    None => written(n),
                };
                t += &if *e == 1 { format!("*{n}") } else { format!("*{n}^({e})") };
            }
            out += &t;
        }
        Some(format!("({})", out.trim_start_matches('+').replace("((1)/(1))*", "")))
    };
    let (a, b) = (poly(&f.0)?, poly(&f.1)?);
    Some(if f.1 == Poly::num(Rat::ONE) { a } else { format!("(({a})/({b}))") })
}

/// 共通の単項式と、定数倍を約す
pub(super) fn reduced(f: &Frac) -> Option<Frac> {
    if f.0.is_zero() {
        return Some(Frac::of(f.0.clone()));
    }
    let ((c, k, p), (d, l, q)) = (content(&f.0)?, content(&f.1)?);
    let both: Key = k.iter().filter_map(|(n, e)| l.get(n).map(|f| (n.clone(), *e.min(f)))).collect_tree();
    let less = |k: &Key| -> Key { k.iter().filter_map(|(n, e)| Some((n.clone(), e - both.get(n).copied().unwrap_or(0))).filter(|t| t.1 > 0)).collect_tree() };
    // 分母の初めの係数は正に
    let (p, q) = if q.0.values().next().is_some_and(|c| *c < Rat::ZERO) { (p.scale(&-Rat::ONE), q.scale(&-Rat::ONE)) } else { (p, q) };
    let scale = c / d;
    let one = |k: Key, c: Rat| Poly(BTreeMap::from([(k, c)]));
    if p == q || p == q.scale(&-Rat::ONE) {
        let sign = if p == q { scale } else { -scale };
        return Some(Frac(one(less(&k), sign), one(less(&l), Rat::ONE)));
    }
    Some(Frac(one(less(&k), scale).mul(&p)?, one(less(&l), Rat::ONE).mul(&q)?))
}

/// 1 次式 `cX+d`
fn linear(page: &Page, f: &Frac) -> Option<(BTreeMap<String, Frac>, Frac)> {
    let below = Frac::of(f.1.clone());
    (!f.1.letters().iter().any(|n| page.random.contains_key(n))).then_some(())?;
    let (mut by, mut rest) = (BTreeMap::new(), Frac::of(Poly::num(Rat::ZERO)));
    for (k, c) in &f.0 .0 {
        let (moving, fixed): (Key, Key) = k.clone().into_iter().partition(|(n, _)| page.random.contains_key(n));
        if fixed.keys().chain(moving.keys()).any(|n| page.atom(n).is_some_and(|a| !matches!(a, Atom::Root(_)))) {
            return None;
        }
        let c = Frac::of(Poly(BTreeMap::from([(fixed, c.clone())]))).div(&below)?;
        match moving.into_iter().collect::<Vec<_>>().as_slice() {
            [] => rest = rest.add(&c)?,
            [(n, 1)] => {
                let old = by.entry(n.clone()).or_insert_with(|| Frac::of(Poly::num(Rat::ZERO)));
                *old = old.add(&c)?;
            }
            _ => return None,
        }
    }
    Some((by, rest))
}

fn whole(n: i64) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

/// 範囲の端
type End = Option<(Frac, bool)>;

struct Row<'a> {
    /// 和・積分で動く文字
    moving: Vec<String>,
    page: Page<'a>,
    /// 文字の範囲（∀ に書く文）
    heads: BTreeMap<String, String>,
    /// 番号の付いた最大・最小の文字: もとの文字・個数・最大か
    extremes: &'a BTreeMap<String, (String, String, bool)>,
}

impl Row<'_> {
    fn up(&self, f: &Frac) -> bool {
        self.page.plainly(&f.0) && self.page.plainly(&f.1)
    }

    /// 文字だけの値の範囲を狭める。文字でなければ、範囲にあると分かるときだけ
    fn within(&mut self, v: &Frac, set: &str, sure: bool) -> Option<()> {
        if let (true, Some((k, c))) = (v.0 .0.len() == 1 && v.1 == Poly::num(Rat::ONE), v.0 .0.iter().next()) {
            if let ([(n, 1)], true) = (k.iter().map(|(n, e)| (n.clone(), *e)).collect::<Vec<_>>().as_slice(), *c == Rat::ONE) {
                if self.moving.contains(n) {
                    return Some(());
                }
                let old = self.heads.get(n);
                // 母数の文字には、もう範囲がある
                if old.is_none() || old.is_some_and(|o| o == set) {
                    self.heads.insert(n.clone(), set.to_string());
                    return Some(());
                }
            }
        }
        sure.then_some(())
    }

    /// erf の中を $\frac z{\sqrt2}$ の形にした式の文
    fn spelled(&self, e: &Expr) -> Option<String> {
        if let Expr::Call(Func::Erf, v) = e {
            // z = 引数 × √2
            let two = self.page.root(&whole(2))?;
            let z = self.page.value(&v[0])?.mul(&two)?;
            let z = reduced(&Frac(self.page.tidy(&z.0)?, self.page.tidy(&z.1)?))?;
            return self.erf(&z);
        }
        Some(match e {
            Expr::Neg(a) => format!("(-{})", self.spelled(a)?),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.spelled(a)?, self.spelled(b)?);
                match op {
                    BinOp::Add => format!("({a}+{b})"),
                    BinOp::Sub => format!("({a}-{b})"),
                    BinOp::Mul => format!("({a}*{b})"),
                    BinOp::Div => format!("(({a})/({b}))"),
                    BinOp::Pow => format!("({a})^({b})"),
                }
            }
            e => text(e)?,
        })
    }

    /// $\operatorname{erf}\left(\frac z{\sqrt2}\right)$ の文。奇関数なので、初めの係数を正に
    fn erf(&self, z: &Frac) -> Option<String> {
        if z.0.is_zero() {
            return Some("0".into());
        }
        // 分母の √2 は有理化
        let two = self.page.root(&whole(2))?;
        let root = two.0.letters().into_iter().next()?;
        let z = if z.1.letters().contains(&root) { reduced(&Frac(self.page.tidy(&z.0.mul(&two.0)?)?, self.page.tidy(&z.1.mul(&two.0)?)?))? } else { z.clone() };
        let minus = z.0 .0.values().next().is_some_and(|c| *c < Rat::ZERO);
        let z = if minus { z.neg() } else { z };
        Some(format!("({} erf((({})/(sqrt(2)))))", if minus { "-" } else { "" }, frac_text(&self.page, &z)?))
    }

    /// 分布関数 $P(X\le v)$ の文（連続な分布）
    fn below(&mut self, law: &Law, v: &Frac) -> Option<String> {
        let a = &law.args[0];
        match law.name {
            "N" => {
                let z = reduced(&v.sub(a)?.div(&self.page.root(&law.args[1])?)?)?;
                let z = reduced(&Frac(self.page.tidy(&z.0)?, self.page.tidy(&z.1)?))?;
                if z.0.is_zero() {
                    return Some("((1)/(2))".into());
                }
                Some(format!("(((1)/(2))*(1+{}))", self.erf(&z)?))
            }
            "Exp" => {
                let sure = self.up(v);
                self.within(v, "(0,∞)", sure)?;
                Some(format!("(1-e^(-{}))", frac_text(&self.page, &a.mul(v)?)?))
            }
            "U" => {
                let b = &law.args[1];
                let (lo, hi) = (frac_text(&self.page, a)?, frac_text(&self.page, b)?);
                let sure = self.up(&v.sub(a)?) && self.up(&b.sub(v)?);
                self.within(v, &format!("[{lo},{hi}]"), sure)?;
                Some(format!("(({}-{lo})/({hi}-{lo}))", frac_text(&self.page, v)?))
            }
            _ => None,
        }
    }

    /// 確率関数 $P(X=k)$ の文
    fn mass(&mut self, law: &Law, k: &str) -> Option<String> {
        let arg = |at: usize| frac_text(&self.page, &law.args[at]);
        Some(match law.name {
            "Poisson" if k == "0" => format!("(e^(-{}))", arg(0)?),
            "Poisson" => format!("(((({})^({k}))/(({k})!))*e^(-{}))", arg(0)?, arg(0)?),
            "Bin" if k == "0" => format!("((1-{})^({}))", arg(1)?, arg(0)?),
            "Bin" => format!("( nCr({},{k})*({})^({k})*(1-{})^({}-({k})))", arg(0)?, arg(1)?, arg(1)?, arg(0)?),
            "Ber" if k == "0" => format!("(1-{})", arg(0)?),
            "Ber" if k == "1" => arg(0)?,
            "Geom" if k != "0" => format!("({}*(1-{})^(({k})-1))", arg(0)?, arg(0)?),
            _ => return None,
        })
    }

    /// 1 つの確率変数の範囲 `lo … hi` の確率
    fn between(&mut self, law: &Law, lo: &End, hi: &End) -> Option<String> {
        if matches!(law.name, "N" | "U" | "Exp") {
            let low = lo.as_ref().map(|l| self.below(law, &l.0)).map_or(Some(None), |t| t.map(Some))?;
            let high = hi.as_ref().map(|h| self.below(law, &h.0)).map_or(Some(None), |t| t.map(Some))?;
            if let (Some(a), Some(b)) = (lo, hi) {
                // 端の向き
                let gap = b.0.sub(&a.0)?;
                if !self.up(&gap) {
                    let low = frac_text(&self.page, &a.0)?;
                    self.heads.remove(b.0 .0.letters().first()?);
                    self.within(&b.0, &format!("[{low},∞)"), false)?;
                }
            }
            return Some(match (low, high) {
                (None, None) => "1".into(),
                (None, Some(h)) => h,
                (Some(l), None) => format!("(1-{l})"),
                (Some(l), Some(h)) => format!("({h}-{l})"),
            });
        }
        // 幾何分布の裾 P(X>k)=(1−p)^k・P(X≥k)=(1−p)^{k−1}
        if let ("Geom", Some((v, open)), None) = (law.name, lo, hi) {
            if !v.letters().is_empty() {
                self.within(v, if *open { "ℤ∩[0,∞)" } else { "ℕ" }, false)?;
                let (p, k) = (frac_text(&self.page, &law.args[0])?, frac_text(&self.page, v)?);
                return Some(if *open { format!("((1-{p})^({k}))") } else { format!("((1-{p})^(({k})-1))") });
            }
        }
        // とびとびの値: 数の端か、文字 1 つの端
        let least = i64::from(law.name == "Geom");
        let small = |f: &Frac| f.letters().is_empty().then(|| f.eval(&|_| None)).flatten().and_then(|v| as_int(&v)).and_then(|v| i64::try_from(v).ok());
        let from = match lo {
            None => least,
            Some((v, open)) => small(v)? + i64::from(*open),
        };
        let sum = |row: &mut Self, a: i64, b: i64| (a.max(least)..=b).map(|k| row.mass(law, &k.to_string())).collect::<Option<Vec<_>>>().map(|v| if v.is_empty() { "0".to_string() } else { format!("({})", v.join("+")) });
        match hi {
            None => {
                (from <= 12).then_some(())?;
                Some(format!("(1-{})", sum(self, least, from - 1)?))
            }
            Some((v, open)) => match small(v) {
                Some(v) => {
                    let to = v - i64::from(*open);
                    (to - from <= 12).then_some(())?;
                    sum(self, from, to)
                }
                None if !open && from <= least => {
                    let top = frac_text(&self.page, v)?;
                    self.within(v, "ℤ∩[0,∞)", false)?;
                    let term = self.mass(law, "j")?;
                    Some(format!("(@sum(j,{least},{top}) {term})"))
                }
                None => None,
            },
        }
    }

    /// 確率の文
    fn chance(&mut self, event: &[Link]) -> Option<String> {
        let (mut lo, mut hi, mut point): (End, End, Option<Frac>) = (None, None, None);
        let mut whose: Option<BTreeMap<String, Frac>> = None;
        let mut turned = false;
        for (a, rel, b) in event {
            // $\lvert u\rvert\le r$ は −r ≤ u ≤ r、$\ge$ はその余り
            let folded = match (a, b) {
                (Expr::Call(Func::Abs, v), r) => Some((v[0].clone(), *rel, r.clone())),
                (r, Expr::Call(Func::Abs, v)) => Some((v[0].clone(), match rel { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, Rel::Eq => Rel::Eq }, r.clone())),
                _ => None,
            };
            let steps: Vec<Link> = match folded {
                Some((u, rel, r)) => {
                    if event.len() > 1 || rel == Rel::Eq {
                        return None;
                    }
                    turned = matches!(rel, Rel::Gt | Rel::Ge);
                    let inner = if matches!(rel, Rel::Lt | Rel::Ge) { Rel::Lt } else { Rel::Le };
                    vec![(Expr::Neg(Box::new(r.clone())), inner, u.clone()), (u, inner, r)]
                }
                None => vec![(a.clone(), *rel, b.clone())],
            };
            for (a, rel, b) in steps {
                let d = self.page.value(&a)?.sub(&self.page.value(&b)?)?;
                let (by, rest) = linear(&self.page, &Frac(self.page.tidy(&d.0)?, self.page.tidy(&d.1)?))?;
                if by.is_empty() {
                    return None;
                }
                // 1 つの確率変数なら係数で割る
                let (by, v, flip) = if let (1, Some((n, c))) = (by.len(), by.iter().next()) {
                    let minus = !self.up(c);
                    if minus && !self.up(&c.neg()) {
                        return None;
                    }
                    (BTreeMap::from([(n.clone(), whole(1))]), reduced(&rest.neg().div(c)?)?, minus)
                } else {
                    (by, rest.neg(), false)
                };
                if whose.as_ref().is_some_and(|w| w.len() != by.len() || !w.iter().zip(&by).all(|(x, y)| x.0 == y.0 && x.1.same(y.1) == Some(true))) {
                    return None;
                }
                whose = Some(by);
                let down = matches!(rel, Rel::Lt | Rel::Le) != flip;
                let open = matches!(rel, Rel::Lt | Rel::Gt);
                match (rel, down) {
                    (Rel::Eq, _) if point.is_none() => point = Some(v),
                    (Rel::Eq, _) => return None,
                    (_, true) if hi.is_none() => hi = Some((v, open)),
                    (_, false) if lo.is_none() => lo = Some((v, open)),
                    _ => return None,
                }
            }
        }
        let whose = whose?;
        let complete = |t: String| if turned { format!("(1-{t})") } else { t };
        if let (1, Some((n, _))) = (whose.len(), whose.iter().next()) {
            if let Some((base, count, top)) = self.extremes.get(n) {
                let law = self.page.laws.get(base)?.clone();
                let n = written(count);
                // 最大 ≤ v は全部 ≤ v、最小 > v は全部 > v
                let (v, upper) = match (&lo, &hi, &point) {
                    (None, Some(v), None) => (v, false),
                    (Some(v), None, None) => (v, true),
                    _ => return None,
                };
                let f = self.below(&law, &v.0)?;
                let all = if *top {
                    format!("({f})^({n})")
                } else if law.name == "Exp" {
                    format!("(e^(-{n}*{}))", frac_text(&self.page, &law.args[0].mul(&v.0)?)?)
                } else {
                    format!("(1-{f})^({n})")
                };
                return Some(complete(if *top != upper { all } else { format!("(1-{all})") }));
            }
            let law = self.page.laws.get(n)?.clone();
            if let Some(v) = point {
                if matches!(law.name, "N" | "U" | "Exp") {
                    return Some("0".into());
                }
                let k = frac_text(&self.page, &v)?;
                let set = match law.name {
                    "Geom" => "ℕ".to_string(),
                    "Bin" => format!("ℤ∩[0,{}]", frac_text(&self.page, &law.args[0])?),
                    _ => "ℤ∩[0,∞)".to_string(),
                };
                let sure = self.up(&v) && law.name == "Poisson";
                self.within(&v, &set, sure)?;
                return self.mass(&law, &k);
            }
            return self.between(&law, &lo, &hi).map(complete);
        }
        // 独立な正規分布の 1 次式は 1 つの正規分布
        let laws: Vec<(Law, Frac)> = whose.iter().map(|(n, c)| Some((self.page.laws.get(n)?.clone(), c.clone()))).collect::<Option<_>>()?;
        if laws.iter().all(|l| l.0.name == "N") {
            let mean = laws.iter().try_fold(whole(0), |s, (l, c)| s.add(&l.args[0].mul(c)?))?;
            let var = laws.iter().try_fold(whole(0), |s, (l, c)| s.add(&l.args[1].mul(&c.pow(2)?)?))?;
            return self.between(&Law { name: "N", args: vec![mean, var] }, &lo, &hi).map(complete);
        }
        // $P(X<Y)$: 指数分布どうし
        let [(a, c), (b, d)] = laws.as_slice() else { return None };
        let end = lo.as_ref().or(hi.as_ref())?;
        let (one, minus) = (c.same(&whole(1))?, c.same(&whole(-1))?);
        if a.name != "Exp" || b.name != "Exp" || !end.0 .0.is_zero() || !(one && d.same(&whole(-1))? || minus && d.same(&whole(1))?) || lo.is_some() && hi.is_some() {
            return None;
        }
        // X − Y < 0 なら、X が先
        let first = if one == hi.is_some() { a } else { b };
        Some(complete(frac_text(&self.page, &first.args[0].div(&a.args[0].add(&b.args[0])?)?)?))
    }

    /// 母関数の変数: 文字 t なら範囲 `set`、−s なら s > 0
    fn under(&mut self, c: &Frac, set: &str, sure: bool) -> Option<()> {
        self.within(c, set, sure).or_else(|| self.within(&c.neg(), "(0,∞)", false))
    }

    /// 文字のべきの平均 $E[X^n]$ の文
    fn power(&mut self, e: &Expr) -> Option<String> {
        let Expr::Bin(BinOp::Pow, x, k) = e else { return None };
        let (Expr::Var(x), Expr::Var(k)) = (&**x, &**k) else { return None };
        let law = self.page.laws.get(x)?.clone();
        self.within(&Frac::of(Poly::var(k)), "ℕ", false)?;
        let k = written(k);
        let arg = |at: usize| frac_text(&self.page, &law.args[at]);
        Some(match law.name {
            "Exp" => format!("((({k})!)/({}^({k})))", arg(0)?),
            "U" if law.args[0].0.is_zero() => format!("(({}^({k}))/({k}+1))", arg(1)?),
            "U" => format!("(({b}^({k}+1)-{a}^({k}+1))/(({k}+1)*({b}-{a})))", a = arg(0)?, b = arg(1)?),
            "Ber" => arg(0)?,
            _ => return None,
        })
    }

    /// 母関数 $E[e^{L}]$・$E[s^{L}]$ の文
    fn transform(&mut self, e: &Expr) -> Option<String> {
        let (base, exponent) = match e {
            Expr::Bin(BinOp::Pow, b, k) if matches!(**b, Expr::Const(Constant::E)) => (None, &**k),
            Expr::Bin(BinOp::Pow, b, k) => (Some(&**b), &**k),
            Expr::Call(Func::Exp, v) => (None, &v[0]),
            _ => return None,
        };
        let f = self.page.value(exponent)?;
        let (by, rest) = linear(&self.page, &f)?;
        if by.is_empty() {
            return None;
        }
        let mut out = match base {
            None => format!("e^({})", frac_text(&self.page, &rest)?),
            Some(_) if rest.0.is_zero() => "1".into(),
            Some(_) => return None,
        };
        let steady = match base {
            Some(b) => {
                let v = self.page.value(b)?;
                (!v.letters().iter().any(|n| self.page.random.contains_key(n))).then_some(())?;
                Some((text(b)?, v))
            }
            None => None,
        };
        for (n, c) in by {
            let law = self.page.laws.get(&n)?.clone();
            let arg = |row: &Self, k: usize| frac_text(&row.page, &law.args[k]);
            let t = frac_text(&self.page, &c)?;
            // e^c か、s^c（c は 1 だけ）
            let (s, up) = match &steady {
                Some((s, v)) => {
                    (c.same(&whole(1)) == Some(true)).then_some(())?;
                    let set = if law.name == "Geom" { "(0,1)" } else { "ℝ" };
                    let sure = law.name != "Geom";
                    self.within(v, set, sure)?;
                    (format!("({s})"), None)
                }
                None => (format!("e^({t})"), Some(c.clone())),
            };
            // 虚数の指数（特性関数）はどの t でも。−s は s > 0 で
            let imaginary = c.0.letters().iter().any(|n| n == UNIT);
            let negative = imaginary || self.up(&c.neg());
            out += "*";
            out += &match (law.name, &up) {
                ("Poisson", _) => format!("e^({}*({s}-1))", arg(self, 0)?),
                ("Bin", _) => format!("(1-{p}+{p}*{s})^({})", arg(self, 0)?, p = arg(self, 1)?),
                ("Ber", _) => format!("(1-{p}+{p}*{s})", p = arg(self, 0)?),
                ("Geom", up) => {
                    let p = arg(self, 0)?;
                    if let Some(c) = up {
                        self.under(c, &format!("(-∞,-ln(1-{p}))"), negative)?;
                    }
                    format!("(({p}*{s})/(1-(1-{p})*{s}))")
                }
                ("N", Some(c)) => format!("e^({}+{})", frac_text(&self.page, &law.args[0].mul(c)?)?, frac_text(&self.page, &law.args[1].mul(&c.pow(2)?)?.div(&whole(2))?)?),
                ("Exp", Some(c)) => {
                    let r = arg(self, 0)?;
                    self.under(c, &format!("(-∞,{r})"), negative)?;
                    format!("(({r})/({r}-{t}))")
                }
                ("U", Some(c)) => {
                    let (a, b) = (arg(self, 0)?, arg(self, 1)?);
                    let sure = self.up(c) || negative;
                    self.within(c, "ℝ∖⦃0⦄", sure)?;
                    format!("((e^({t}*{b})-e^({t}*{a}))/({t}*({b}-{a})))")
                }
                ("Gamma", Some(c)) => {
                    let q = arg(self, 1)?;
                    self.under(c, &format!("(-∞,((1)/({q})))"), negative)?;
                    format!("(1-{q}*{t})^(-{})", arg(self, 0)?)
                }
                ("χ²", Some(c)) => {
                    self.under(c, "(-∞,((1)/(2)))", negative)?;
                    format!("(1-2*{t})^(-(({})/(2)))", arg(self, 0)?)
                }
                _ => return None,
            };
        }
        Some(format!("({out})"))
    }

    fn node(&mut self, node: &Node) -> Option<String> {
        if !node.given.by.is_empty() {
            return None;
        }
        match node.head {
            Head::Prob if node.given.event.is_empty() => self.chance(&node.event),
            Head::Density => {
                let Expr::Var(x) = &node.parts[0] else { return None };
                let law = self.page.laws.get(x)?.clone();
                let v = self.page.value(&node.parts[1])?;
                let t = frac_text(&self.page, &v)?;
                let sure = self.up(&v);
                match law.name {
                    "Exp" => {
                        self.within(&v, "(0,∞)", sure)?;
                        let r = frac_text(&self.page, &law.args[0])?;
                        Some(format!("({r}*e^(-{r}*{t}))"))
                    }
                    "U" => {
                        let (a, b) = (frac_text(&self.page, &law.args[0])?, frac_text(&self.page, &law.args[1])?);
                        self.within(&v, &format!("[{a},{b}]"), false)?;
                        Some(format!("((1)/({b}-{a}))"))
                    }
                    "N" => {
                        let var = frac_text(&self.page, &law.args[1])?;
                        Some(format!("(((1)/(sqrt(2* pi *{var})))*e^(-((({t}-{})^(2))/(2*{var}))))", frac_text(&self.page, &law.args[0])?))
                    }
                    _ => None,
                }
            }
            Head::Mean if node.given.event.is_empty() => self.transform(&node.parts[0]).or_else(|| self.power(&node.parts[0])).or_else(|| {
                let none = BTreeSet::new();
                let f = self.page.mean(&self.page.value(&node.parts[0])?, &none)?;
                frac_text(&self.page, &f)
            }),
            Head::Var if node.given.event.is_empty() => {
                let f = self.page.value(&node.parts[0])?;
                let v = self.page.cov(&f, &f, &Default::default())?;
                frac_text(&self.page, &v)
            }
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// 数を入れて比べる
// ---------------------------------------------------------------------------

/// 分布の、数の母数での $P(X\le v)$（`strict` なら $<$）
fn cdf(name: &str, a: &[f64], v: f64, strict: bool) -> Option<f64> {
    let whole = |from: f64, mass: &dyn Fn(f64) -> f64| {
        let top = if strict { v.ceil() - 1.0 } else { v.floor() };
        let (mut k, mut sum) = (from, 0.0);
        while k <= top.min(400.0) {
            sum += mass(k);
            k += 1.0;
        }
        sum
    };
    Some(match name {
        "N" => 0.5 * (1.0 + crate::special::erf(num_complex::Complex64::new((v - a[0]) / (2.0 * a[1]).sqrt(), 0.0)).re),
        "Exp" => if v <= 0.0 { 0.0 } else { 1.0 - (-a[0] * v).exp() },
        "U" => ((v - a[0]) / (a[1] - a[0])).clamp(0.0, 1.0),
        "Poisson" | "Bin" | "Ber" | "Geom" => whole(0.0, &|k| mass(name, a, k).unwrap_or(0.0)),
        _ => return None,
    })
}

fn mass(name: &str, a: &[f64], k: f64) -> Option<f64> {
    if matches!(name, "N" | "U" | "Exp") || k < 0.0 || k.fract() != 0.0 {
        return Some(0.0);
    }
    let product = |from: f64, f: &dyn Fn(f64) -> f64| {
        let (mut j, mut p) = (from, 1.0);
        while j <= k {
            p *= f(j);
            j += 1.0;
        }
        p
    };
    Some(match name {
        "Poisson" => (-a[0]).exp() * product(1.0, &|j| a[0] / j),
        "Bin" => if k > a[0] { 0.0 } else { product(1.0, &|j| (a[0] - k + j) / j) * a[1].powf(k) * (1.0 - a[1]).powf(a[0] - k) },
        "Ber" => if k == 0.0 { 1.0 - a[0] } else if k == 1.0 { a[0] } else { 0.0 },
        "Geom" => if k < 1.0 { 0.0 } else { a[0] * (1.0 - a[0]).powf(k - 1.0) },
        _ => return None,
    })
}

struct Numbers<'a> {
    q: &'a Question,
    at: &'a BTreeMap<String, f64>,
    extremes: &'a BTreeMap<String, (String, String, bool)>,
}

impl Numbers<'_> {
    fn args(&self, x: &str) -> Option<(&'static str, Vec<f64>)> {
        let (name, args) = self.q.laws.get(x)?;
        Some((name, args.iter().map(|a| self.value(a)).collect::<Option<_>>()?))
    }

    fn value(&self, e: &Expr) -> Option<f64> {
        let v = match e {
            Expr::Num(v) => *v,
            Expr::Const(Constant::Pi) => std::f64::consts::PI,
            Expr::Const(Constant::E) => std::f64::consts::E,
            Expr::Var(n) => match index(n) {
                Some(k) => self.node(self.q.tree.nodes.get(k)?)?,
                None => self.at.get(n).copied().or_else(|| self.q.values.get(n).copied())?,
            },
            Expr::Neg(a) => -self.value(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(Func::NCr, v) => {
                let (n, k) = (self.value(&v[0])?, self.value(&v[1])?);
                (k >= 0.0 && k.fract() == 0.0 && n.fract() == 0.0 && n <= 60.0).then_some(())?;
                (1..=k as u32).map(|j| (n - k + f64::from(j)) / f64::from(j)).product()
            }
            Expr::Call(f, v) => {
                let a = self.value(v.first()?)?;
                match f {
                    Func::Exp => a.exp(),
                    Func::Ln => a.ln(),
                    Func::Sqrt => a.sqrt(),
                    Func::Abs => a.abs(),
                    Func::Erf => crate::special::erf(num_complex::Complex64::new(a, 0.0)).re,
                    Func::Gamma if a > 0.0 && a < 100.0 => fieldnum::dist::ln_gamma(a).exp(),
                    _ => return None,
                }
            }
            _ => return None,
        };
        v.is_finite().then_some(v)
    }

    /// 1 つの確率変数 X と、数の比べ: (X, 符号付きの係数, 余り)
    fn line(&self, e: &Expr) -> Option<(Option<String>, f64, f64)> {
        let mut v = BTreeSet::new();
        self.q.tree.letters(e, &mut v);
        let own: Vec<String> = v.into_iter().filter(|n| random(n)).collect();
        let [x] = own.as_slice() else { return own.is_empty().then(|| self.value(e)).flatten().map(|v| (None, 0.0, v)) };
        let at = |t: f64| {
            let mut at = self.at.clone();
            at.insert(x.clone(), t);
            Numbers { q: self.q, at: &at, extremes: self.extremes }.value(e)
        };
        let (p, q, r) = (at(0.0)?, at(1.0)?, at(2.0)?);
        ((r - 2.0 * q + p).abs() < 1e-9 * (1.0 + p.abs() + q.abs())).then(|| (Some(x.clone()), q - p, p))
    }

    fn node(&self, node: &Node) -> Option<f64> {
        if !node.given.by.is_empty() || !node.given.event.is_empty() {
            return None;
        }
        if node.head == Head::Density {
            let Expr::Var(x) = &node.parts[0] else { return None };
            let (name, a) = self.args(x)?;
            let v = self.value(&node.parts[1])?;
            return Some(match name {
                "N" => (-(v - a[0]).powi(2) / (2.0 * a[1])).exp() / (2.0 * std::f64::consts::PI * a[1]).sqrt(),
                "Exp" => if v < 0.0 { 0.0 } else if v == 0.0 { return None } else { a[0] * (-a[0] * v).exp() },
                "U" => if v < a[0] || v > a[1] { 0.0 } else if v == a[0] || v == a[1] { return None } else { 1.0 / (a[1] - a[0]) },
                _ => return None,
            });
        }
        if node.head != Head::Prob {
            return None;
        }
        // 範囲にまとめる
        let (mut lo, mut hi) = ((f64::NEG_INFINITY, false), (f64::INFINITY, false));
        let (mut x, mut point, mut rest) = (None, None, false);
        for (a, rel, b) in &node.event {
            let (a, rel, b) = match (a, b) {
                (r, Expr::Call(Func::Abs, _)) => (b, match rel { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, Rel::Eq => Rel::Eq }, r),
                _ => (a, *rel, b),
            };
            let steps: Vec<(Option<String>, f64, f64, Rel)> = if let Expr::Call(Func::Abs, v) = a {
                let (n, c, d) = self.line(&v[0])?;
                let r = self.value(b)?;
                (node.event.len() == 1 && rel != Rel::Eq && r >= 0.0).then_some(())?;
                rest = matches!(rel, Rel::Gt | Rel::Ge);
                let inner = if matches!(rel, Rel::Lt | Rel::Ge) { Rel::Lt } else { Rel::Le };
                vec![(n.clone(), c, d - r, inner), (n, -c, -d - r, inner)]
            } else {
                let d = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
                let (n, c, d) = self.line(&d)?;
                vec![(n, c, d, rel)]
            };
            for (n, c, d, rel) in steps {
                let n = n?;
                (c != 0.0 && x.as_ref().is_none_or(|x| *x == n)).then_some(())?;
                x = Some(n);
                let v = -d / c;
                let open = matches!(rel, Rel::Lt | Rel::Gt);
                match (rel, matches!(rel, Rel::Lt | Rel::Le) != (c < 0.0)) {
                    (Rel::Eq, _) => point = Some(v),
                    (_, true) => if v < hi.0 { hi = (v, open) },
                    (_, false) => if v > lo.0 { lo = (v, open) },
                }
            }
        }
        let x = x?;
        let (base, copies) = match self.extremes.get(&x) {
            Some((b, n, top)) => (b.clone(), Some((self.at.get(n).copied()?, *top))),
            None => (x, None),
        };
        let (name, a) = self.args(&base)?;
        let below = |v: f64, strict: bool| -> Option<f64> {
            if v.is_infinite() {
                return Some(if v > 0.0 { 1.0 } else { 0.0 });
            }
            match copies {
                None => cdf(name, &a, v, strict),
                Some((n, true)) => Some(cdf(name, &a, v, strict)?.powf(n)),
                Some((n, false)) => Some(1.0 - (1.0 - cdf(name, &a, v, strict)?).powf(n)),
            }
        };
        if let Some(v) = point {
            return if copies.is_none() { mass(name, &a, v) } else { None };
        }
        let p = (below(hi.0, hi.1)? - below(lo.0, !lo.1)?).max(0.0);
        Some(if rest { 1.0 - p } else { p })
    }
}

/// `M_(X)(t)` などを、その行の右辺に
fn opened(line: &str, sheet: &Sheet, own: [&str; 2]) -> String {
    let mut out = line.to_string();
    for l in sheet.others.iter().filter(|l| !own.contains(&l.trim())) {
        let Some((head, body)) = l.split_once('=') else { continue };
        let head = head.trim();
        if ["M_(", "G_(", "{varphi}_(", "{phi}_(", "{psi}_(", "{phi_", "{varphi_"].iter().any(|h| head.starts_with(h)) && body.contains("E[") {
            out = out.replace(head, &format!("({})", body.trim()));
        }
    }
    // 決めた行の無い $M_X(t)$・$G_X(s)$・$\varphi_X(t)$ は、いつもの定義
    for (head, before, after) in [("M_(", "E[e^((", ")"), ("G_(", "E[(", ")^("), ("{varphi}_(", "E[e^(i(", ")"), ("{phi}_(", "E[e^(i(", ")")] {
        while let Some(at) = out.find(head) {
            let open = at + head.len() - 1;
            let Some(end) = matching(&out[open..]).map(|e| e + open) else { break };
            let Some(x) = name_of(&out[open + 1..end]).filter(|n| random(n)) else { break };
            let rest = out[end + 1..].trim_start();
            let start = out.len() - rest.len();
            let Some(stop) = matching(rest).filter(|_| rest.starts_with('(')).map(|e| e + start) else { break };
            let new = format!("{before}{}{after}{})]", &out[start + 1..stop], written(&x));
            out.replace_range(at..=stop, &new);
        }
    }
    out
}

/// 番号の付いた最大・最小を、1 つの文字に
fn extremes(line: &str, sheet: &Sheet) -> (String, BTreeMap<String, (String, String, bool)>, Vec<String>) {
    let (mut out, mut made, mut rows) = (line.to_string(), BTreeMap::new(), Vec::new());
    for (heads, right) in sheet.others.iter().filter_map(|l| l.split_once('∼')) {
        let Some(s) = sampled(&split(heads, |c| c == ',')) else { continue };
        for (w, top) in [("@max", true), ("@min", false)] {
            while let Some(at) = out.find(&format!("{w}(")) {
                let Some(end) = matching(&out[at + w.len()..]).map(|e| e + at + w.len()) else { break };
                let Some((i, set)) = out[at + w.len() + 1..end].split_once('∈') else { break };
                let rest = out[end + 1..].trim_start();
                let term = format!("{}_({})", s.letter, i.trim());
                if set.replace(' ', "") != format!("ℤ∩[1,{}]", s.count) || !rest.starts_with(&term) {
                    break;
                }
                let stop = out.len() - rest.len() + term.len();
                let name = format!("W_8{}", made.len());
                out.replace_range(at..stop, &format!(" {name} "));
                let own = crate::views::unwritten(&name);
                rows.push(format!("{name}∼{right}"));
                made.insert(own.clone(), (own, s.count.clone(), top));
            }
        }
    }
    (out, made, rows)
}

/// 前に書いた `@forall(t∈…)` の並びと、後ろ
fn quantified(line: &str) -> Option<(Vec<(String, String)>, String)> {
    let (mut heads, mut body) = (Vec::new(), line.trim());
    while let Some(rest) = body.strip_prefix("@forall") {
        let end = matching(rest)?;
        let inner = &rest[1..end];
        // `@forall(x,a,b)` は閉区間
        let (n, set) = match split(inner, |c| c == ',').as_slice() {
            [n, a, b] if !inner.contains('∈') => (n.to_string(), format!("[{a},{b}]")),
            _ => inner.split_once('∈').map_or((inner.to_string(), "ℝ".to_string()), |(n, s)| (n.to_string(), s.to_string())),
        };
        heads.push((name_of(&n)?, set.replace(' ', "")));
        body = rest[end + 1..].trim();
    }
    Some((heads, crate::views::set_of_sets::bare(body).to_string()))
}

/// `@sum(k,a,b) P(X=k)`・`@int(x,a,b)(f_(X)(x))` の前の部分が動かす文字
fn summed(line: &str) -> Vec<String> {
    line.match_indices("@sum(").chain(line.match_indices("@int(")).filter_map(|(at, _)| line[at + 5..].split(',').next().and_then(name_of)).collect()
}

/// 密度の積分 `@int(x,-∞,∞)(… f_(X)(x))` の範囲を、密度が 0 でない所だけに。密度の掛かっていない項があれば None
fn supported(line: &str, laws: &[(String, (&'static str, Vec<String>))]) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("@int(") {
        let open = at + 4;
        let end = matching(&rest[open..])? + open;
        let inner = &rest[open + 1..end];
        let after = rest[end + 1..].trim_start();
        let start = rest.len() - after.len();
        let stop = matching(after).filter(|_| after.starts_with('('))? + start;
        let body = crate::views::set_of_sets::bare(&rest[start..=stop]);
        let [x, a, b] = split(inner, |c| c == ',')[..] else { return None };
        // 中身に密度が因子としてあり、外に足し算が無い
        let (_, (name, args)) = laws.iter().find(|(n, _)| body.replace(' ', "").contains(&format!("f_({n})({x})")))?;
        outside(body, |c| "+-".contains(c)).is_empty().then_some(())?;
        let (lo, hi) = match *name {
            "N" => (a.to_string(), b.to_string()),
            "Exp" if a == "-∞" || a == "0" => ("0".to_string(), b.to_string()),
            "U" if (a == "-∞" || a == args[0]) && (b == "∞" || b == args[1]) => (args[0].clone(), args[1].clone()),
            _ => return None,
        };
        out += &format!("{}@int({x},{lo},{hi}){}", &rest[..at], &rest[start..=stop]);
        rest = &rest[stop + 1..];
    }
    Some(out + rest)
}

pub(super) fn read(line: &str, whole_row: &str, sheet: &Sheet) -> Option<(Out, Vec<String>)> {
    let others = || sheet.others.iter().filter(|l| l.trim() != line && l.trim() != whole_row);
    if !others().any(|l| l.contains('∼')) || line.contains(['⇒', '⇔', '∧', '∨', '∃', '…']) || line.contains("@exists") || line.contains("@lim(") {
        return None;
    }
    let (explicit, body) = quantified(line)?;
    let body = opened(&body, sheet, [line, whole_row]);
    if !["@prob(", "E[", "@mean(", "f_(", "F_(", "p_("].iter().any(|w| body.contains(w)) || outside(&body, |c| "=<>≤≥".contains(c)).is_empty() {
        return None;
    }
    // 確率だけ（最大・最小の平均は、順序統計量の分布から claims.rs で）
    let (body, tops, more) = if body.contains("@prob(") { extremes(&body, sheet) } else { (body, BTreeMap::new(), Vec::new()) };
    let mut lines = sheet.lines.clone();
    lines.extend(more);
    let wide = Sheet::new(sheet.params, &lines, &[line.to_string()]);

    // 和の中の確率関数・積分の中の密度
    let moving = summed(&body);
    let body = if body.contains("@int(") {
        let laws: Vec<(String, (&'static str, Vec<String>))> = others().filter_map(|l| l.split_once('∼')).filter_map(|(h, r)| Some((h.trim().to_string(), crate::views::random_law(r)?))).collect();
        supported(&body, &laws)?
    } else {
        body
    };
    if ["@sumset(", "@prod(", "@diff", "@iint", "@cases(x"].iter().any(|w| body.contains(w)) {
        return None;
    }
    let mut tree = Tree::default();
    let outer = tree.lift(&body)?;
    // 積率だけの行は、積率の式（moments.rs・claims.rs）で
    let wanted = |n: &Node| matches!(n.head, Head::Prob | Head::Density) || matches!(n.parts.as_slice(), [Expr::Call(Func::Exp, _)]) || matches!(n.parts.as_slice(), [Expr::Bin(BinOp::Pow, _, k)] if number(k).is_none());
    if !tree.nodes.iter().any(wanted) {
        return None;
    }
    // 両辺の木（和があれば、数での比べはしない）
    let mut copy = tree.clone();
    let links = copy.links(&outer);
    let count = tree.nodes.len();
    let marks: Vec<Link> = (0..count).map(|k| (super::tree::point(k), Rel::Eq, super::tree::point(k))).collect();
    // 節の外にも文字がある
    let free: Vec<String> = crate::generic::Scan::new(&outer)?.names().into_iter().filter(|n| index(n).is_none() && !moving.contains(n) && super::claims::letter(n)).collect();
    let marks: Vec<Link> = marks.into_iter().chain(free.iter().map(|n| (Expr::Var(n.clone()), Rel::Eq, Expr::Num(0.0)))).collect();
    let (mut q, used): (Question, _) = Reading { sheet: &wide, own: [line, whole_row], tree, links: marks, conditions: Conditions::default() }.question()?;
    if q.laws.is_empty() || q.variables.iter().any(|n| !q.laws.contains_key(n)) {
        return None;
    }
    for (_, count, _) in tops.values() {
        q.conditions.signs.insert(count.clone(), Range::Natural);
        q.constants.insert(count.clone());
    }
    let mut params = BTreeSet::new();
    q.laws.values().flat_map(|l| &l.1).for_each(|a| q.tree.letters(a, &mut params));
    q.constants.extend(params.iter().cloned());
    q.constants.retain(|n| !moving.contains(n));
    if q.constants.is_empty() || q.constants.iter().any(|n| crate::equation::coord_index(n).is_some() && explicit.iter().all(|e| e.0 != *n) && !line.contains("@prob(") && !line.contains("f_(") && !line.contains("F_(")) {
        return None;
    }
    // 片側が座標 1 文字の $y\le P(X\le x)$ は、領域・曲線
    if links.iter().flatten().any(|(a, _, b)| [a, b].iter().any(|e| matches!(e, Expr::Var(n) if crate::equation::coord_index(n).is_some()))) {
        return None;
    }
    let fixed: Vec<String> = explicit.iter().map(|e| e.0.clone()).collect();
    if tops.is_empty() && q.settled(&fixed) {
        return None;
    }
    let names: Vec<&'static str> = {
        let mut v: Vec<&'static str> = q.laws.values().map(|l| title(l.0)).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let note = format!("{}の式を入れて比べました", names.join("・"));

    // 数を入れて外れるか。書いた範囲（∀t∈ℝ）の全部で
    if let (Some(links), true) = (&links, q.conditions.told.is_empty() && !q.unread) {
        let page = q.page(false)?;
        let inside = |at: &BTreeMap<String, f64>| explicit.iter().all(|(n, set)| at.get(n).is_none_or(|v| member(*v, set, at) == Some(true)));
        let wide_letters: Vec<&String> = explicit.iter().filter(|e| !params.contains(&e.0)).map(|e| &e.0).collect();
        let found = settings(&page, &|at| {
            let mut tries = vec![at.clone()];
            // 書いた範囲の、分布の範囲の外
            for v in [-1.0, -2.0, 0.0, 7.5] {
                let mut at = at.clone();
                wide_letters.iter().for_each(|n| {
                    at.insert((*n).clone(), v);
                });
                if !wide_letters.is_empty() {
                    tries.push(at);
                }
            }
            tries.into_iter().find_map(|at| {
                if !inside(&at) {
                    return None;
                }
                let own = Numbers { q: &q, at: &at, extremes: &tops };
                let all: Vec<(f64, Rel, f64)> = links.iter().map(|(a, r, b)| Some((own.value(a)?, *r, own.value(b)?))).collect::<Option<_>>()?;
                let (a, _, b) = all.into_iter().find(|(a, r, b)| holds(*a, *r, *b) == Some(false))?;
                // 省いた ∀ は、分布の値の範囲だけ
                let plain = || q.constants.iter().filter(|n| !params.contains(*n) && !explicit.iter().any(|e| e.0 == **n)).count() == 0;
                (plain() || support(&q, &own)).then(|| (with(&at), a, b))
            })
        });
        if let Some((at, a, b)) = found {
            return Some((Out::Told(format!("成り立たない（偽）。反例: {at}とき、左辺 {}・右辺 {}（{note}）", shown(a), shown(b))), used));
        }
    }
    let page = q.page(false)?;
    let mut heads = BTreeMap::new();
    for (name, args) in q.laws.values() {
        let roles = Law::new(name, args.iter().map(|_| whole(1)).collect())?.roles();
        for (k, (a, role)) in args.iter().zip(roles).enumerate() {
            let n = match a {
                Expr::Bin(BinOp::Pow, n, p) if number(p) == Some(2.0) => n,
                a => a,
            };
            if let Expr::Var(n) = n {
                let set = match (*name, role, k) {
                    ("U", _, 1) => format!("({},∞)", text(&args[0])?),
                    (_, super::laws::Role::Share, _) => "(0,1)".into(),
                    (_, super::laws::Role::Count, _) => "ℕ".into(),
                    (_, super::laws::Role::Positive, _) => "(0,∞)".into(),
                    _ => "ℝ".to_string(),
                };
                heads.entry(n.clone()).or_insert(set);
            }
        }
    }
    for (_, count, _) in tops.values() {
        heads.insert(count.clone(), "ℕ".into());
    }
    let nodes: Vec<Node> = q.tree.nodes[..count].to_vec();
    let mut row = Row { moving: moving.clone(), page, heads, extremes: &tops };
    // 書いた erf の中も、同じ形にそろえる
    let mut out = match &links {
        Some(links) if outer.contains("erf") => {
            let mut parts = Vec::new();
            for (k, (a, rel, b)) in links.iter().enumerate() {
                if k == 0 {
                    parts.push(row.spelled(a)?);
                }
                parts.push(match rel { Rel::Eq => "=", Rel::Lt => "<", Rel::Le => "<=", Rel::Gt => ">", Rel::Ge => ">=" }.to_string());
                parts.push(row.spelled(b)?);
            }
            parts.concat()
        }
        _ => outer.clone(),
    };
    for (k, node) in nodes.iter().enumerate() {
        let name = super::placeholder(k);
        // 中に入った節は、使う側がまとめて計算する
        if out.contains(&name) {
            out = out.replace(&name, &row.node(node)?);
        }
    }
    let mut heads = row.heads;
    heads.retain(|n, _| !moving.contains(n));
    let same = alike(&out, &q, &heads);
    // 書いてある ∀ の範囲は、分布の式の使える範囲の中だけ
    for (n, set) in &explicit {
        if let Some(own) = heads.get(n) {
            let own = own.replace(' ', "");
            let fine = *set == own || own == "ℝ" || own == "(0,∞)" && matches!(set.as_str(), "ℕ" | "[0,∞)") && !params.contains(n) || own == "ℤ∩[0,∞)" && set == "ℕ" || own == "ℕ" && set == "ℕ";
            if !fine {
                return None;
            }
        }
        heads.insert(n.clone(), set.clone());
    }
    for n in &q.constants {
        if !heads.contains_key(n) {
            let set = match q.conditions.signs.get(n) {
                Some(Range::Positive) => "(0,∞)",
                Some(Range::AtLeastZero) => "[0,∞)",
                Some(Range::Natural) => "ℕ",
                _ => "ℝ",
            };
            heads.insert(n.clone(), set.into());
        }
    }
    if same {
        let names = heads.keys().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        return Some((Out::Told(format!("成り立つ（真）。母数・文字の範囲の、どの {names} でも（{note}）")), used));
    }
    // ほかの文字を使う範囲は後に
    let mut order: Vec<(&String, &String)> = heads.iter().filter(|h| !sheet.params.contains_key(h.0)).collect();
    order.sort_by_key(|(n, set)| (crate::generic::Scan::new(set).map_or(0, |s| s.names().iter().filter(|m| m != n && heads.contains_key(*m)).count()), (*n).clone()));
    let prefix: String = order.iter().map(|(n, set)| format!("@forall({}∈{set}) ", written(n))).collect();
    Some((Out::Statement(format!("{prefix}{}", out.trim()), note), used))
}

/// 書き直した等式の両辺が、文字のまま同じ式か
fn alike(out: &str, q: &Question, heads: &BTreeMap<String, String>) -> bool {
    let mut tree = Tree::default();
    let Some(links) = tree.links(out) else { return false };
    let mut page = Page::new(&tree);
    page.values = q.values.iter().filter_map(|(n, v)| Some((n.clone(), crate::exact::num::rat_of_literal(*v)?))).collect_tree();
    page.fixed = q.constants.iter().chain(heads.keys()).map(|n| (n.clone(), match heads.get(n).map(String::as_str) {
        Some("(0,∞)" | "(0,1)") => Range::Positive,
        Some("ℕ") => Range::Natural,
        Some("[0,∞)") => Range::AtLeastZero,
        _ => q.conditions.signs.get(n).copied().unwrap_or(Range::Real),
    })).collect_tree();
    !links.is_empty() && links.iter().all(|(a, rel, b)| *rel == Rel::Eq && page.value(a).zip(page.value(b)).is_some_and(|(a, b)| page.same(&a, &b) == Some(true)))
}

/// 値が、書いた範囲にあるか
fn member(v: f64, set: &str, at: &BTreeMap<String, f64>) -> Option<bool> {
    match set {
        "ℝ" => return Some(true),
        "ℕ" => return Some(v >= 1.0 && v.fract() == 0.0),
        "ℤ" => return Some(v.fract() == 0.0),
        _ => {}
    }
    if let Some(rest) = set.strip_prefix("ℤ∩") {
        return Some(v.fract() == 0.0 && member(v, rest, at)?);
    }
    let (open, close) = (set.chars().next()?, set.chars().last()?);
    let inner = set.strip_prefix(['(', '['])?.strip_suffix([')', ']'])?;
    let [a, b] = split(inner, |c| c == ',')[..] else { return None };
    let end = |t: &str| match t.trim() {
        "∞" => Some(f64::INFINITY),
        "-∞" => Some(f64::NEG_INFINITY),
        t => t.parse().ok().or_else(|| at.get(&name_of(t)?).copied()),
    };
    let (a, b) = (end(a)?, end(b)?);
    Some((if open == '(' { v > a } else { v >= a }) && (if close == ')' { v < b } else { v <= b }))
}

/// 省いた ∀ の文字の値が、確率変数の取る値の範囲にあるか（比べる値だけを見る）
fn support(q: &Question, own: &Numbers) -> bool {
    q.tree.nodes.iter().all(|node| {
        let ends: Vec<(String, f64)> = match node.head {
            Head::Density => {
                let Expr::Var(x) = &node.parts[0] else { return false };
                own.value(&node.parts[1]).map(|v| vec![(x.clone(), v)]).unwrap_or_default()
            }
            Head::Prob => node
                .event
                .iter()
                .filter_map(|(a, _, b)| {
                    let (x, c, d) = own.line(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())))?;
                    Some((x?, -d / c))
                })
                .collect(),
            _ => Vec::new(),
        };
        // a ≤ X ≤ b の向き
        let ordered = ends.len() != 2 || node.event.len() != 2 || ends[0].1 <= ends[1].1;
        ordered
            && ends.iter().all(|(x, v)| {
                let base = own.extremes.get(x).map_or(x, |e| &e.0);
                own.args(base).is_some_and(|(name, a)| match name {
                    "N" => true,
                    "Exp" => *v >= 0.0,
                    "U" => *v >= a[0] && *v <= a[1],
                    "Poisson" => *v >= 0.0 && v.fract() == 0.0,
                    "Bin" => *v >= 0.0 && *v <= a[0] && v.fract() == 0.0,
                    "Geom" => *v >= 1.0 && v.fract() == 0.0,
                    _ => *v >= 0.0 && *v <= 1.0 && v.fract() == 0.0,
                })
            })
    })
}
