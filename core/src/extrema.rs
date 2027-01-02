//! 停留点を、2 次より高い項まで見て決める（$x^3-3xy^2$・$x^2+y^4$・$(y-x^2)(y-3x^2)$）。
//!
//! 点 $a$ で $f(a+h)-f(a)$ を有理数の係数の多項式（＋高い次数の残り）にして、原点の近くの符号を [`germ`] が決める。使う所は 2 つ:
//!
//! - 停留点の行 `@crit f`（[`crate::critical`]）の、ヘッセ行列で決まらない点（[`refine`]）
//! - 「$f$ は $(0,0)$ で極小」の行と、その定義の式 $\exists\delta>0\,\forall x,y\,(x^2+y^2<\delta^2\Rightarrow f(x,y)\ge f(0,0))$（[`claims`]）
//!
//! 「負になる曲線がある」は曲線を書いて示し、「近くで 0 以上」は証明できたときだけ言う。どちらでもなければ「決められません」

pub(crate) mod claims;
pub(crate) mod germ;

use crate::critical::Class;
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Rat};
use crate::exact::poly::Poly;
use crate::exact::term::{self, Term};
use crate::exact::{self, Budget};
use crate::functions::Func;
use crate::parser::Expr;
use germ::{small, Curve, Germ, Low};

/// 狭義でない極小・極大の文
pub(crate) const NOT_ALONE: &str = "点のどんなに近くにも、f の値が同じ点がほかにある";

/// 点からのずれの文字
fn shift(i: usize) -> String {
    format!("#u{i}")
}

/// 残りのある式を何次まで計算するか（文字の数ごと）
fn order(n: usize) -> u32 {
    match n {
        1 => 16,
        2 => 10,
        3 => 8,
        _ => 6,
    }
}

/// $f(a+h)$ の、$h$ の多項式（と、分からない残り）。係数が有理数にならなければ None
pub(crate) fn expanded(t: &Term, vars: &[String], at: &[Term], k: u32) -> Option<Germ> {
    let n = vars.len();
    let names: Vec<String> = (0..n).map(shift).collect();
    let mut g = t.clone();
    for (v, (s, a)) in vars.iter().zip(names.iter().zip(at)) {
        g = exact::diff::subst(&g, v, &term::add(vec![a.clone(), Term::Sym(s.clone())]));
    }
    let g = turned(&g, &names);
    let (p, whole) = exact::multilimit::polynomial_near(&g, &names, k)?;
    Some(Germ { p, known: (!whole).then_some(k) })
}

/// 角の足し算で $\sin(c+u)$ を $\sin c\cos u+\cos c\sin u$ に、$e^{c+u}$ を $e^ce^u$ に（$c$ は数）
fn turned(t: &Term, names: &[String]) -> Term {
    let all = |v: &[Term]| v.iter().map(|x| turned(x, names)).collect::<Vec<_>>();
    match t {
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => {
            let u = turned(&v[0], names);
            let c = names.iter().fold(u.clone(), |a, n| exact::diff::subst(&a, n, &Term::zero()));
            if c.is_zero() || !c.is_number() {
                return Term::Fn(*f, vec![u]);
            }
            let h = term::sub(u, c.clone());
            let (s, k) = (term::call(Func::Sin, vec![c.clone()]), term::call(Func::Cos, vec![c]));
            let (sh, kh) = (Term::Fn(Func::Sin, vec![h.clone()]), Term::Fn(Func::Cos, vec![h]));
            if *f == Func::Sin {
                term::add(vec![term::mul(vec![s, kh]), term::mul(vec![k, sh])])
            } else {
                term::sub(term::mul(vec![k, kh]), term::mul(vec![s, sh]))
            }
        }
        Term::Fn(f, v) => Term::Fn(*f, all(v)),
        Term::Add(v) => term::add(all(v)),
        Term::Mul(v) => term::mul(all(v)),
        Term::Pow(b, e) => term::pow(turned(b, names), turned(e, names)),
        t => t.clone(),
    }
}

/// 点のまわりを調べた結果
pub(crate) struct Study {
    /// $f(a+h)-f(a)$
    pub germ: Germ,
    pub value: Rat,
    /// $f-f(a)$ と、その符号を替えたものが、近くで負になるか
    pub down: Low,
    pub up: Low,
    /// 割ってから見たものの文（$e^{x^2-y^4}$ の点での値・$e^xy^2$ の $e^x$。どちらも符号を変えない）
    pub scale: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// 1 次の項が 0 でない
    Slope,
    Min { strict: bool },
    Max { strict: bool },
    /// 近くで一定
    Flat,
    /// どんなに近くにも、大きい所と小さい所がある
    Neither,
    Unknown(String),
}

/// $f$ を点 `at` のまわりで調べる
pub(crate) fn study(t: &Term, vars: &[String], at: &[Term]) -> Option<Study> {
    if let Some((rest, words)) = stripped(t, vars, at) {
        if let Some(s) = studied(&rest, vars, at, false) {
            return Some(Study { scale: Some(words), ..s });
        }
    }
    studied(t, vars, at, false)
}

/// 点で値が 0 の積 $e^xy^2$ から、点で 0 でない因子（指数関数・$\cos$ など）を外したもの。符号は、外した因子の点での符号だけ
fn stripped(t: &Term, vars: &[String], at: &[Term]) -> Option<(Term, String)> {
    let Term::Mul(v) = t else { return None };
    let put = |t: &Term| vars.iter().zip(at).try_fold(t.clone(), |t, (v, a)| exact::diff::subst_checked(&t, v, a).ok());
    let moves = |t: &Term| vars.iter().any(|v| exact::diff::subst(t, v, &Term::int(7)) != *t);
    let (mut kept, mut gone, mut sign) = (Vec::new(), Vec::new(), 1);
    for f in v {
        // 多項式の因子はそのまま
        let whole = !moves(f) || expanded(f, vars, at, 2).is_some_and(|g| g.known.is_none());
        match put(f).filter(|_| !whole).and_then(|c| crate::claim::sure_sign(&c)) {
            Some((s, _)) if s != 0 => {
                sign *= s;
                gone.push(f.clone());
            }
            _ => kept.push(f.clone()),
        }
    }
    (!gone.is_empty() && !kept.is_empty() && put(&term::mul(kept.clone()))?.is_zero()).then_some(())?;
    if sign < 0 {
        kept.push(Term::int(-1));
    }
    let words = format!("f を、点で{}の因子 {} で割って見る", if sign > 0 { "正" } else { "負" }, point_words(&[term::mul(gone)]));
    Some((term::mul(kept), words))
}

/// 係数が分数にならない $f$ を、点での指数関数の値 $e^c$（正の数）で割って調べる
fn divided(t: &Term, vars: &[String], at: &[Term]) -> Option<Study> {
    fn powers(t: &Term, put: &dyn Fn(&Term) -> Option<Term>, out: &mut Vec<Term>) {
        match t {
            Term::Pow(b, e) if **b == Term::Atom(term::Atom::E) => {
                if let Some(c) = put(e).filter(|c| c.is_number() && !c.is_zero() && !out.contains(c)) {
                    out.push(c);
                }
            }
            Term::Pow(b, e) => {
                powers(b, put, out);
                powers(e, put, out);
            }
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|x| powers(x, put, out)),
            _ => {}
        }
    }
    let put = |t: &Term| vars.iter().zip(at).try_fold(t.clone(), |t, (v, a)| exact::diff::subst_checked(&t, v, a).ok());
    let mut all = Vec::new();
    powers(t, &put, &mut all);
    all.into_iter().take(3).find_map(|c| {
        let e = |c: Term| term::pow(Term::Atom(term::Atom::E), c);
        let s = studied(&term::mul(vec![e(term::neg(c.clone())), t.clone()]), vars, at, true)?;
        Some(Study { scale: Some(format!("f を正の数 {} で割って見る", point_words(&[e(c)]))), ..s })
    })
}

fn studied(t: &Term, vars: &[String], at: &[Term], scaled: bool) -> Option<Study> {
    let budget = Budget::new(400_000_000);
    let look = |k: u32| -> Option<Study> {
        let mut g = expanded(t, vars, at, k)?;
        let zero = vec![0; vars.len()];
        let value = g.p.t.remove(&zero).unwrap_or(Rat::ZERO);
        let down = germ::lowest(&g, &budget);
        let up = germ::lowest(&Germ { p: g.p.neg(), known: g.known }, &budget);
        Some(Study { germ: g, value, down, up, scale: None })
    };
    let Some(s) = look(order(vars.len())) else { return if scaled { None } else { divided(t, vars, at) } };
    // 決まらなければ、次数を上げてもう 1 回
    if matches!(s.kind(), Kind::Unknown(_)) && s.germ.known.is_some() && vars.len() <= 2 {
        return look(order(vars.len()) + 6).or(Some(s));
    }
    Some(s)
}

impl Study {
    pub fn kind(&self) -> Kind {
        if self.germ.p.t.keys().any(|e| germ::total(e) == 1) {
            return Kind::Slope;
        }
        match (&self.down, &self.up) {
            (Low::Below(_), Low::Below(_)) => Kind::Neither,
            (Low::Above { .. }, Low::Above { .. }) => Kind::Flat,
            (Low::Above { strict }, _) => Kind::Min { strict: *strict },
            (_, Low::Above { strict }) => Kind::Max { strict: *strict },
            (Low::Unknown(w), _) | (_, Low::Unknown(w)) => Kind::Unknown(w.clone()),
        }
    }

    /// 決め手の文（曲線・最初の 0 でない項・直線だけでは足りないこと）
    pub fn reasons(&self, vars: &[String], at: &[Rat]) -> Vec<String> {
        let mut out: Vec<String> = self.scale.iter().cloned().collect();
        let Some((d, form)) = germ::low_part(&self.germ.p) else {
            if self.germ.known.is_none() {
                out.push("f は一定".into());
            }
            return out;
        };
        if d == 1 {
            let slope: Vec<String> = (0..vars.len())
                .map(|i| {
                    let mut e = vec![0; vars.len()];
                    e[i] = 1;
                    number(&form.t.get(&e).cloned().unwrap_or(Rat::ZERO))
                })
                .collect();
            out.push(if vars.len() == 1 { format!("f′ = {} ≠ 0", slope[0]) } else { format!("∇f = ({}) ≠ 0", slope.join(", ")) });
            return out;
        }
        let words = poly_words(&form, vars, at);
        let circle = (vars.len() == 2).then(|| harmonics(&form, d)).flatten();
        let at_zero = at.iter().all(Rat::is_zero);
        let turn = circle.filter(|_| d > 2).map_or(String::new(), |c| format!(" = {c}{}", if at_zero { "" } else { "（r, θ は点からの極座標）" }));
        out.push(format!("0 でない最初の項は {d} 次の {words}{turn}"));
        let kind = self.kind();
        let named = |c: &Curve| self.on_curve(c, vars, at);
        match &kind {
            Kind::Neither => {
                let (up, down) = (&self.up, &self.down);
                if let (Low::Below(u), Low::Below(l)) = (up, down) {
                    out.push(format!("{}、{}", named(u), named(l)));
                }
            }
            Kind::Min { strict: false } | Kind::Max { strict: false } => out.push(NOT_ALONE.into()),
            _ => {}
        }
        if kind == Kind::Neither {
            if let Some(side) = self.straight() {
                out.push(format!("点を通るどの直線の上だけを見ても{side}なので、直線を何本調べても極値かどうかは決まらない"));
            }
        }
        out
    }

    /// 「曲線 y = 2x² の上では f − f(0, 0) = −x⁴」
    fn on_curve(&self, c: &Curve, vars: &[String], at: &[Rat]) -> String {
        let Some((k, v)) = germ::leading(&self.germ, c) else { return String::new() };
        let whole = self.germ.known.is_none() && germ::along(&self.germ.p, c).is_some_and(|p| p.0.iter().filter(|c| !c.is_zero()).count() == 1);
        let sign = if num::sign(&v) < 0 { "< 0" } else { "> 0" };
        let point = if at.len() == 1 { number(&at[0]) } else { format!("({})", at.iter().map(number).collect::<Vec<_>>().join(", ")) };
        let left = if self.value.is_zero() { "f".to_string() } else if vars[0].starts_with('Δ') { "f − f(点)".into() } else { format!("f − f{}", if at.len() == 1 { format!("({point})") } else { point }) };
        let (path, letter, scale) = curve_words(c, vars, at, k);
        let size = v / scale.pow(k as isize);
        format!("{path}では {left} = {}{} {sign}", monomial_words(&size, &letter, k), if whole { "" } else { " + …" })
    }

    /// 点を通るどの直線の上でも極小（極大）なら、その言葉（2 文字だけ。有理数の向きだけで決まるとき）
    fn straight(&self) -> Option<&'static str> {
        let (d, form) = germ::low_part(&self.germ.p)?;
        if form.n != 2 || d % 2 == 1 {
            return None;
        }
        let mut c = vec![Rat::ZERO; d as usize + 1];
        for (e, v) in &form.t {
            c[e[1] as usize] = v.clone();
        }
        let budget = Budget::new(10_000_000);
        // 向き (1, m) と (0, 1)
        let slopes = Poly::new(c.clone());
        let found = exact::roots::isolate(&slopes, &budget).ok()?;
        let exact = exact::poly::rational_roots(&slopes, &budget).ok()?;
        (found.len() == exact.len()).then_some(())?;
        let mut marks: Vec<Rat> = exact.clone();
        marks.sort();
        let mut tries: Vec<Rat> = marks.windows(2).map(|w| (w[0].clone() + &w[1]) / small(2)).collect();
        tries.push(marks.first().cloned().unwrap_or(Rat::ZERO) - Rat::ONE);
        tries.push(marks.last().cloned().unwrap_or(Rat::ZERO) + Rat::ONE);
        let signs: Vec<i32> = tries.iter().map(|m| num::sign(&slopes.eval(m))).collect();
        let s = *signs.first()?;
        (s != 0 && signs.iter().all(|x| *x == s)).then_some(())?;
        let mut lines: Vec<Curve> = exact.into_iter().map(|m| vec![Poly::x(), Poly::x().scale(&m)]).collect();
        if c[d as usize].is_zero() {
            lines.push(vec![Poly::zero(), Poly::x()]);
        }
        for l in lines {
            let on = germ::along(&self.germ.p, &l)?;
            match germ::leading(&self.germ, &l) {
                Some((k, v)) if k % 2 == 0 && num::sign(&v) == s => {}
                None if on.is_zero() && self.germ.known.is_none() => {}
                _ => return None,
            }
        }
        Some(if s > 0 { "極小" } else { "極大" })
    }
}

/// 分数の文
pub(crate) fn number(c: &Rat) -> String {
    c.to_string().replace('-', "−")
}

fn power(k: u32) -> String {
    if k == 1 { String::new() } else { k.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or('?')).collect() }
}

/// 係数と、文字の部分 `body`（空でよい）
fn times(c: &Rat, body: &str) -> String {
    let neg = num::sign(c) < 0;
    let size = if neg { -c.clone() } else { c.clone() };
    let text = match (body.is_empty(), size == Rat::ONE) {
        (true, _) => number(&size),
        (_, true) => body.to_string(),
        _ => {
            let (p, q) = (size.numerator().to_string(), size.denominator().to_string());
            match (p.as_str(), q.as_str()) {
                (p, "1") => format!("{p}{body}"),
                ("1", q) => format!("{body}/{q}"),
                (p, q) => format!("{p}{body}/{q}"),
            }
        }
    };
    if neg { format!("−{text}") } else { text }
}

fn monomial_words(c: &Rat, letter: &str, k: u32) -> String {
    times(c, &if k == 0 { String::new() } else { format!("{letter}{}", power(k)) })
}

/// 文をつなぐ（`−` で始まる項は引き算に）
fn joined(items: Vec<String>) -> String {
    let mut out = String::new();
    for t in items {
        if out.is_empty() {
            out = t;
        } else if let Some(r) = t.strip_prefix('−') {
            out += &format!(" − {r}");
        } else {
            out += &format!(" + {t}");
        }
    }
    if out.is_empty() { "0".into() } else { out }
}

/// `x − 1`（中心が 0 なら文字だけ）
fn moved(v: &str, a: &Rat) -> (String, bool) {
    match num::sign(a) {
        0 => (v.to_string(), false),
        1 => (format!("{v} − {}", number(a)), true),
        _ => (format!("{v} + {}", number(&-a.clone())), true),
    }
}

/// 多項式の文（`x³ − 3xy²`・`(x − 1)² + y⁴`）
pub(crate) fn poly_words(p: &MPoly, vars: &[String], at: &[Rat]) -> String {
    let mut items: Vec<(&crate::exact::terms::Exps, &Rat)> = p.t.iter().collect();
    items.sort_by_key(|(e, _)| (germ::total(e), std::cmp::Reverse((*e).clone())));
    joined(
        items
            .into_iter()
            .map(|(e, c)| {
                let body: String = e.iter().enumerate().filter(|(_, a)| **a > 0).map(|(i, a)| {
                    let (t, wrap) = moved(&vars[i], &at[i]);
                    if wrap { format!("({t}){}", power(*a)) } else { format!("{t}{}", power(*a)) }
                }).collect();
                times(c, &body)
            })
            .collect(),
    )
}

/// 曲線の文・値を書く文字・その文字が $t$ の何倍か。`k` は値の最初の項の次数
fn curve_words(c: &Curve, vars: &[String], at: &[Rat], k: u32) -> (String, String, Rat) {
    let n = vars.len();
    let straight = |p: &Poly| p.deg() == 1 && p.0[0].is_zero();
    let away: Vec<(String, bool)> = (0..n).map(|i| moved(&vars[i], &at[i])).collect();
    let wrapped = |i: usize| if away[i].1 { format!("({})", away[i].0) } else { away[i].0.clone() };
    if let Some(j) = c.iter().position(straight) {
        let s = c[j].0[1].clone();
        // 値の最初の項が偶数次なら、反対の側でも同じ符号
        let side = if k % 2 == 0 { String::new() } else { format!("（{} {} {}）", vars[j], if num::sign(&s) > 0 { ">" } else { "<" }, number(&at[j])) };
        let rest: Vec<String> = (0..n)
            .filter(|i| *i != j)
            .map(|i| {
                let mut items: Vec<String> = if at[i].is_zero() { Vec::new() } else { vec![number(&at[i])] };
                items.extend(c[i].0.iter().enumerate().filter(|(_, a)| !a.is_zero()).map(|(m, a)| monomial_words(&(a.clone() / s.clone().pow(m as isize)), &wrapped(j), m as u32)));
                format!("{} = {}", vars[i], joined(items))
            })
            .collect();
        let kind = if c.iter().all(|p| p.is_zero() || straight(p)) { "直線" } else { "曲線" };
        let path = if n == 1 { format!("{} の側", if num::sign(&s) > 0 { format!("{} > {}", vars[0], number(&at[0])) } else { format!("{} < {}", vars[0], number(&at[0])) }) } else { format!("{kind} {}{}の上", rest.join(", "), if side.is_empty() { " " } else { &side }) };
        return (path, wrapped(j), s);
    }
    let parts: Vec<String> = (0..n)
        .map(|i| {
            let mut items: Vec<String> = if at[i].is_zero() { Vec::new() } else { vec![number(&at[i])] };
            items.extend(c[i].0.iter().enumerate().filter(|(_, a)| !a.is_zero()).map(|(m, a)| monomial_words(a, "t", m as u32)));
            format!("{} = {}", vars[i], joined(items))
        })
        .collect();
    (format!("曲線 {}（t > 0）の上", parts.join(", ")), "t".into(), Rat::ONE)
}

/// 2 文字の同次式を、単位円の上の角 $\theta$ の式で（`r³ cos 3θ`）。項が 3 つより多ければ None
fn harmonics(form: &MPoly, d: u32) -> Option<String> {
    if d > 12 {
        return None;
    }
    // x = (z + z̄)/2, y = (z − z̄)/(2i): z^a z̄^{d−a} の係数（実部・虚部）
    let mut c = vec![(Rat::ZERO, Rat::ZERO); d as usize + 1];
    for (e, v) in &form.t {
        // (z + w)^m (z − w)^n の係数
        let mut row = vec![Rat::ONE];
        for s in std::iter::repeat_n(1i64, e[0] as usize).chain(std::iter::repeat_n(-1, e[1] as usize)) {
            let mut next = vec![Rat::ZERO; row.len() + 1];
            for (k, r) in row.iter().enumerate() {
                next[k + 1] += r.clone();
                next[k] += r.clone() * small(s);
            }
            row = next;
        }
        let size = v.clone() / small(2).pow(d as isize);
        for (k, r) in row.into_iter().enumerate() {
            let t = r * size.clone();
            // 1/i^n
            match e[1] % 4 {
                0 => c[k].0 += t,
                1 => c[k].1 -= t,
                2 => c[k].0 -= t,
                _ => c[k].1 += t,
            }
        }
    }
    let mut items = Vec::new();
    for a in (d as usize).div_ceil(2)..=d as usize {
        let m = 2 * a - d as usize;
        let twice = small(if m == 0 { 1 } else { 2 });
        let angle = if m == 1 { "θ".to_string() } else { format!("{m}θ") };
        let (p, q) = (c[a].0.clone() * twice.clone(), -(c[a].1.clone() * twice));
        if !p.is_zero() {
            items.push(times(&p, &if m == 0 { String::new() } else { format!(" cos {angle}") }));
        }
        if m > 0 && !q.is_zero() {
            items.push(times(&q, &format!(" sin {angle}")));
        }
    }
    items.reverse();
    let still = items.len() == 1 && d % 2 == 0 && !c[d as usize / 2].0.is_zero();
    if items.len() > 3 || items.is_empty() {
        return None;
    }
    let r = format!("r{}", power(d));
    let tidy = |t: String| t.replace("  ", " ").replace("− ", "−").trim().to_string();
    Some(if still {
        // 円の上で一定
        times(&c[d as usize / 2].0, &r)
    } else if items.len() == 1 {
        let t = tidy(items.remove(0));
        match t.strip_prefix('−') {
            Some(t) => format!("−{r} {t}"),
            None => format!("{r} {t}"),
        }
    } else {
        format!("{r} ({})", joined(items.into_iter().map(tidy).collect()))
    })
}

/// 数で見つけた停留点の近くの、簡単な分数（分母 12 まで）と $\pi$ の分数倍
fn near(v: f64, reach: f64) -> Vec<Term> {
    let mut out: Vec<(f64, Term)> = Vec::new();
    for d in 1..=12u64 {
        let n = (v * d as f64).round();
        let t = Term::rat(n as i64, d);
        let gap = (v - n / d as f64).abs();
        if gap <= reach && n.abs() < 1e12 && !out.iter().any(|(_, x)| *x == t) {
            out.push((gap, t));
        }
    }
    for d in [1u64, 2, 3, 4, 6] {
        let n = (v * d as f64 / std::f64::consts::PI).round();
        let gap = (v - n * std::f64::consts::PI / d as f64).abs();
        if n != 0.0 && gap <= reach && n.abs() < 1e9 {
            let t = term::mul(vec![Term::rat(n as i64, d), Term::Atom(term::Atom::Pi)]);
            if !out.iter().any(|(_, x)| *x == t) {
                out.push((gap, t));
            }
        }
    }
    out.sort_by(fieldnum::sorts::by_first);
    out.into_iter().take(2).map(|x| x.1).collect()
}

/// 停留点の行の、ヘッセ行列で決まらない点を、高い次数まで見て決める。決まらなければ None
pub(crate) fn refine(f: &Expr, vars: &[String], point: &[f64], reach: f64, params: &Params) -> Option<(Class, String, Vec<f64>)> {
    let t = exact::term_in(f, params, vars)?;
    let choices: Vec<Vec<Term>> = point.iter().map(|v| near(*v, reach)).collect();
    if choices.iter().any(Vec::is_empty) {
        return None;
    }
    let count: usize = choices.iter().map(Vec::len).product();
    exact::with_work_limit(20_000_000, || {
        for k in 0..count {
            let mut rest = k;
            let at: Vec<Term> = choices
                .iter()
                .map(|c| {
                    let x = c[rest % c.len()].clone();
                    rest /= c.len();
                    x
                })
                .collect();
            let Some(s) = study(&t, vars, &at) else { continue };
            let class = match s.kind() {
                Kind::Slope => continue,
                Kind::Min { .. } => Class::Min,
                Kind::Max { .. } => Class::Max,
                Kind::Neither => Class::NotExtremum,
                Kind::Flat | Kind::Unknown(_) => return None,
            };
            let place: Vec<f64> = at.iter().zip(point).map(|(a, p)| exact::ball::eval(a, 80).map_or(*p, |b| b.to_f64().0)).collect();
            let why = explain(&s, vars, &at);
            return Some((class, format!("det H = 0。{}", why.join("。")), place));
        }
        None
    })
    .0
}

/// 点の文 `(0, π/2)`
pub(crate) fn point_words(at: &[Term]) -> String {
    let one = |t: &Term| crate::derivatives::show::words(&exact::latex::to_latex(t, &Default::default())).unwrap_or_else(|| num_words(t));
    match at {
        [a] => one(a),
        _ => format!("({})", at.iter().map(one).collect::<Vec<_>>().join(", ")),
    }
}

fn num_words(t: &Term) -> String {
    exact::ball::eval(t, 80).map_or("…".into(), |b| crate::critical::num_text(b.to_f64().0))
}

/// 決め手の文。点が分数でなければ、点からのずれの文字で書く
pub(crate) fn explain(s: &Study, vars: &[String], at: &[Term]) -> Vec<String> {
    let shown: Vec<String> = vars.iter().map(|v| crate::expand::screen_name(v)).collect();
    match at.iter().map(|a| a.as_rat().cloned()).collect::<Option<Vec<Rat>>>() {
        Some(p) => s.reasons(&shown, &p),
        None => s.reasons(&shown.iter().map(|v| format!("Δ{v}")).collect::<Vec<_>>(), &vec![Rat::ZERO; vars.len()]),
    }
}

/// 係数が分数にならないとき: 1 次と 2 次の項（主小行列式の符号）だけで決める
pub(crate) fn by_hessian(t: &Term, vars: &[String], at: &[Term]) -> Option<(Kind, Vec<String>)> {
    let n = vars.len();
    let put = |t: &Term| vars.iter().zip(at).try_fold(t.clone(), |t, (v, a)| exact::diff::subst_checked(&t, v, a).ok());
    let sign = |t: &Term| -> Option<i32> {
        if t.is_zero() || exact::ball::is_zero(t, &mut Vec::new()) == Some(true) { Some(0) } else { crate::claim::sure_sign(t).map(|s| s.0) }
    };
    // 点で値が無ければ、何も言わない
    let here = put(t)?;
    (here.is_number() && !here.has_division_by_zero()).then_some(())?;
    let slopes: Vec<Term> = vars.iter().map(|v| exact::diff::diff(t, v).ok()).collect::<Option<_>>()?;
    let mut flat = true;
    for d in &slopes {
        flat &= sign(&put(d)?)? == 0;
    }
    if !flat {
        return Some((Kind::Slope, vec![if n == 1 { "f′ ≠ 0".into() } else { "∇f ≠ 0".into() }]));
    }
    let mut h = Vec::new();
    for d in &slopes {
        h.push(vars.iter().map(|v| exact::diff::diff(d, v).ok().and_then(|x| put(&x))).collect::<Option<Vec<_>>>()?);
    }
    // 対称な行列の、左上の小行列式
    fn det(m: &[Vec<Term>]) -> Term {
        match m {
            [] => Term::one(),
            _ => term::add((0..m.len()).map(|j| {
                let rest: Vec<Vec<Term>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|x| x.1.clone()).collect()).collect();
                let one = term::mul(vec![m[0][j].clone(), det(&rest)]);
                if j % 2 == 0 { one } else { term::neg(one) }
            }).collect()),
        }
    }
    (n <= 5).then_some(())?;
    let signs: Vec<i32> = (1..=n).map(|k| sign(&det(&h[..k].iter().map(|r| r[..k].to_vec()).collect::<Vec<_>>()))).collect::<Option<_>>()?;
    let last = *signs.last()?;
    if last == 0 {
        return Some((Kind::Unknown("ヘッセ行列の行列式が 0 で、もっと高い次数の係数が分数になりません".into()), Vec::new()));
    }
    let why = vec![format!("ヘッセ行列の左上の小行列式の符号は {}", signs.iter().map(|s| if *s > 0 { "+" } else if *s < 0 { "−" } else { "0" }).collect::<Vec<_>>().join(", "))];
    Some((
        if signs.iter().all(|s| *s > 0) {
            Kind::Min { strict: true }
        } else if signs.iter().enumerate().all(|(k, s)| *s == if k % 2 == 0 { -1 } else { 1 }) {
            Kind::Max { strict: true }
        } else {
            Kind::Neither
        },
        why,
    ))
}
