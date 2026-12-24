//! 作用素の行の答えの文と、有限次元と違う所（単射だが全射でない・固有値が無い・有界でない）

use std::collections::BTreeMap;

use crate::exact::commands;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::latex::to_engine;
use crate::exact::num::Rat;
use crate::exact::poly::Poly;
use crate::exact::term::Term;
use crate::expand::screen_name;
use crate::views::split_outside;

use super::coef::{Coef, Growth, Zeros};
use super::fun::{self, joined, poly_text, Miss};
use super::read::{said, Kind, Oper, Val, World};
use super::seq::{self, letters, Banded, Seq};
use super::{Out, Picture, Shown};

pub(super) const KINDS: [&str; 2] = ["数列", "多項式"];
/// 並びに書く項の数・行列の大きさ
const FIRST: usize = 5;
const TABLE: usize = 6;
const ROWS: i64 = 9;

/// 作用素・関数の名前（自分で決めた Δ は記号で）
pub(super) fn name_text(n: &str) -> String {
    if n == "Delta" { "Δ".into() } else { screen_name(n) }
}

/// 式の文。分数・累乗・関数を、画面の字で（書けない形なら None）
pub(super) fn pretty(t: &Term) -> Option<String> {
    use crate::exact::term::Atom;
    let closed = |t: &Term| -> Option<String> {
        let s = pretty(t)?;
        let bare = matches!(t, Term::Sym(_) | Term::Atom(_) | Term::Fn(..) | Term::Pow(..)) || t.as_rat().is_some_and(|r| crate::exact::num::sign(r) >= 0 && crate::exact::num::as_int(r).is_some());
        Some(if bare { s } else { format!("({s})") })
    };
    let base = |t: &Term| -> Option<String> { if matches!(t, Term::Pow(..)) { pretty(t).map(|s| format!("({s})")) } else { closed(t) } };
    Some(match t {
        Term::Num(r) => fun::fraction(r),
        Term::Atom(Atom::Pi) => "π".into(),
        Term::Atom(Atom::E) => "e".into(),
        Term::Atom(Atom::I) => "i".into(),
        Term::Atom(_) => return None,
        Term::Sym(s) => letter_text(s),
        Term::Add(v) => {
            let mut out: Vec<(Rat, String)> = Vec::new();
            for x in v {
                let (c, rest) = crate::exact::term::split_coeff(x);
                out.push((c, if rest.is_one() { String::new() } else { pretty(&rest)? }));
            }
            joined(out)
        }
        Term::Mul(v) => {
            let (c, rest) = crate::exact::term::split_coeff(t);
            // 分母にまわる因子
            let factors = if let Term::Mul(v) = &rest { v.clone() } else { vec![rest.clone()] };
            let down = |x: &Term| matches!(x, Term::Pow(_, e) if e.as_rat().is_some_and(|r| crate::exact::num::sign(r) < 0));
            let (low, high): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(down);
            if low.is_empty() {
                let body = high.iter().map(|x| if matches!(x, Term::Add(_)) { closed(x) } else { pretty(x) }).collect::<Option<Vec<_>>>()?.join(" ");
                return Some(joined(vec![(c, body)]));
            }
            let up = crate::exact::term::mul(high.into_iter().chain([Term::Num(Rat::from(c.numerator().clone()))]).collect());
            let under = crate::exact::term::mul(low.into_iter().map(|x| if let Term::Pow(b, e) = x { crate::exact::term::pow(*b, crate::exact::term::neg(*e)) } else { x }).chain([Term::Num(Rat::from(crate::exact::num::Int::from(c.denominator().clone())))]).collect());
            let _ = v;
            let up = if matches!(up, Term::Add(_)) { closed(&up)? } else { pretty(&up)? };
            format!("{up}/{}", closed(&under)?)
        }
        Term::Pow(b, e) => match e.as_rat() {
            Some(r) if crate::exact::num::sign(r) < 0 => format!("1/{}", closed(&crate::exact::term::pow((**b).clone(), Term::Num(-r.clone())))?),
            Some(r) if r.to_string() == "1/2" => format!("√{}", closed(b)?),
            Some(r) => match super::coef::small(r) {
                Some(k) => format!("{}{}", base(b)?, fun::raised(k)),
                None => format!("{}^({})", base(b)?, fun::fraction(r)),
            },
            None => match &**e {
                Term::Sym(s) if s == "n" => format!("{}ⁿ", base(b)?),
                e => format!("{}^({})", base(b)?, pretty(e)?),
            },
        },
        Term::Fn(f, v) => format!("{}({})", f.names().first()?, v.iter().map(pretty).collect::<Option<Vec<_>>>()?.join(", ")),
        _ => return None,
    })
}

/// 計算エンジンの式の文（文字 x を `var` に戻す）
pub(super) fn engine(t: &Term, var: &str) -> String {
    to_engine(&subst_checked(t, "x", &Term::Sym(var.into())).unwrap_or_else(|()| t.clone()))
}

/// 一般項の文。初めの項は場合分けに
pub(super) fn formula(s: &Seq) -> String {
    if s.head.is_empty() {
        return to_engine(&s.tail);
    }
    let heads = s.head.iter().enumerate().map(|(k, t)| format!("{}, n={}", to_engine(t), s.start + k as i64)).collect::<Vec<_>>().join("; ");
    format!("@cases({heads}; {})", to_engine(&s.tail))
}

fn low(k: &str) -> String {
    k.chars().map(|c| match c {
        '+' => '₊',
        '-' => '₋',
        'n' => 'ₙ',
        c => c.to_digit(10).and_then(|d| "₀₁₂₃₄₅₆₇₈₉".chars().nth(d as usize)).unwrap_or(c),
    }).collect()
}

/// 項の文字 `a_(n+1)` を aₙ₊₁ に
fn letter_text(sym: &str) -> String {
    match sym.strip_suffix(')').and_then(|s| s.rsplit_once("_(")) {
        Some((n, k)) => format!("{}{}", screen_name(n), low(k)),
        None => screen_name(sym),
    }
}

/// 根号の中が数だけの、いつもの形（√2/2・π²/6）
fn number_text(t: &Term) -> Option<String> {
    crate::exact::plain::text(t).filter(|_| t.is_number())
}

/// 数・番号の式の文
fn plain(t: &Term) -> Option<String> {
    if let Some(r) = t.as_rat() {
        return Some(fun::fraction(r));
    }
    number_text(t).or_else(|| pretty(t))
}

/// 項の式の文 `(1/2)a₃ + 1`
pub(super) fn term_text(t: &Term) -> String {
    let t = commands::expand(t);
    let own = letters(&t);
    // 1 次式なら、係数と文字に分けて
    let linear = || -> Option<String> {
        let mut rest = t.clone();
        let mut terms: Vec<(Rat, String)> = Vec::new();
        let mut sorted = own.clone();
        sorted.sort_by_key(|(_, (n, at))| (n.clone(), at.map_or_else(|j| (1, -j), |k| (0, k))));
        for (s, _) in &sorted {
            let c = diff(&t, s).ok()?;
            if !letters(&c).is_empty() {
                return None;
            }
            rest = subst_checked(&rest, s, &Term::zero()).ok()?;
            let name = letter_text(s);
            match c.as_rat() {
                Some(r) => terms.push((r.clone(), name)),
                None => {
                    let c = plain(&c)?;
                    let sum = c.contains([' ', '/']);
                    let (c, sign) = c.strip_prefix('−').filter(|_| !sum).map_or((c.clone(), Rat::ONE), |c| (c.to_string(), -Rat::ONE));
                    terms.push((sign, if sum { format!("({c}){name}") } else { format!("{c} {name}") }));
                }
            }
        }
        let rest = commands::expand(&rest);
        if let Some(r) = rest.as_rat() {
            if *r != Rat::ZERO || terms.is_empty() {
                terms.push((r.clone(), String::new()));
            }
        } else {
            terms.push((Rat::ONE, plain(&rest)?));
        }
        Some(joined(terms))
    };
    linear().or_else(|| pretty(&t)).unwrap_or_else(|| {
        let mut out = to_engine(&t).replace('*', "·");
        for (s, _) in &own {
            out = out.replace(s.as_str(), &letter_text(s));
        }
        out
    })
}

/// 並びの文 `(0, a₁, a₂, …)`
pub(super) fn list(s: &Seq) -> String {
    let n = FIRST.max(s.head.len() + 2).min(12) as i64;
    let items: Vec<String> = (s.start..s.start + n).map(|k| s.at(k).map_or_else(|_| "?".into(), |t| term_text(&t))).collect();
    format!("({}, …)", items.join(", "))
}

/// 一般項の文
pub(super) fn general(s: &Seq) -> Option<String> {
    let from = if s.head.is_empty() { String::new() } else { format!("（n ≥ {}）", s.from()) };
    Some(format!("n 番目の項は {}{from}", term_text(&s.tail)))
}

/// 有限個だけ 0 でない数列の文
fn finite(a: &BTreeMap<i64, Rat>, start: i64) -> String {
    let last = a.keys().last().copied().unwrap_or(start).max(start + 1);
    if last > start + 9 {
        return a.iter().map(|(k, v)| format!("{} 番目が {}", k, fun::fraction(v))).collect::<Vec<_>>().join("、") + "、ほかは 0 の数列";
    }
    let items: Vec<String> = (start..=last).map(|k| a.get(&k).map_or("0".into(), fun::fraction)).collect();
    format!("({}, 0, …)", items.join(", "))
}

/// 数列の等式の、外れる所
pub(super) fn differs(at: i64, left: &Term, right: &Term, example: &[(String, BTreeMap<i64, Rat>)], start: i64) -> String {
    let given = example.iter().map(|(n, a)| format!("{} = {}", screen_name(n), finite(a, start))).collect::<Vec<_>>().join("、");
    let lead = if given.is_empty() { String::new() } else { format!("反例: {given} のとき、") };
    format!("{lead}{at} 番目の項が 左 {}・右 {}", term_text(left), term_text(right))
}

/// 数列の内積の等式の、外れる例
pub(super) fn unequal(example: &[(String, BTreeMap<i64, Rat>)], start: i64) -> String {
    let given = example.iter().map(|(n, a)| format!("{} = {}", screen_name(n), finite(a, start))).collect::<Vec<_>>().join("、");
    format!("反例: {given} のとき、左右の値が違う")
}

/// 関数の等式の、外れる所
pub(super) fn missed(m: &Miss, var: &str) -> String {
    let show = |t: &Term| function_text(t, var);
    let given = m.at.iter().map(|(n, p)| format!("{} = {}", screen_name(n), poly_text(p, var))).collect::<Vec<_>>().join("、");
    let lead = if given.is_empty() { String::new() } else { format!("反例: {given} のとき、") };
    format!("{lead}左 {}・右 {}", show(&m.left), show(&m.right))
}

/// 決まった関数の式の文
pub(super) fn function_text(t: &Term, var: &str) -> String {
    crate::exact::poly::to_poly(&commands::expand(t), "x").map_or_else(|| words(t, var), |p| poly_text(&p, var))
}

/// 関数の式の文（文字に直せない形は、「式」とだけ）
pub(super) fn words(t: &Term, var: &str) -> String {
    let t = subst_checked(t, "x", &Term::Sym(var.into())).unwrap_or_else(|()| t.clone());
    plain(&t).unwrap_or_else(|| tidy(&to_engine(&t).replace('*', "·")))
}

/// 行の文を、画面の字で
pub(super) fn tidy(line: &str) -> String {
    let mut out = line.replace("{Delta}", "Δ").replace("@lap", "Δ").replace("@falling", "").replace("^(∗)", "*");
    for (k, c) in "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().enumerate() {
        out = out.replace(&format!("^({k})"), &c.to_string());
    }
    let own: String = crate::space::plain(&out.replace("( ", "(").replace(" )", ")"));
    let mut own = own.replace('-', "−");
    for (k, c) in "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().enumerate() {
        own = own.replace(&format!("^({k})"), &c.to_string());
    }
    own
}

/// `S(a)_3` の 3
pub(super) fn index_of(line: &str) -> String {
    let inner = line.trim().trim_end_matches(')');
    split_outside(inner.rsplit_once('(').map_or(inner, |p| p.1), ',').and_then(|v| v.last().map(|a| a.text.clone())).unwrap_or_default()
}

/// 初めの項の値（決まっていない文字があれば None）
pub(super) fn values(s: &Seq) -> Option<Vec<f64>> {
    (s.start..s.start + 24).map(|k| number(&s.at(k).ok()?)).collect()
}

pub(super) fn number(t: &Term) -> Option<f64> {
    if !t.is_number() {
        return None;
    }
    let (re, im) = crate::exact::ball::value(t, 64).ok()?.to_f64();
    (im.abs() < 1e-12).then_some(re)
}

fn float(r: &Rat) -> f64 {
    r.to_f64().value()
}

impl World<'_> {
    /// 作用素を決めた行の答え
    pub(super) fn describe(&self, name: &str) -> Result<Shown, String> {
        let kind = self.rules[name].kind;
        let shown = name_text(name);
        let mut s = self.facts(&Oper::Named(name.into()), kind)?;
        let arg = if kind == Kind::Seq { "a" } else { "p" };
        let word = if s.kind.is_empty() { String::new() } else { format!("。{shown}({arg}) = {}", s.kind) };
        s.kind = format!("{}の作用素 {shown} の定義{word}", KINDS[usize::from(kind == Kind::Fun)]);
        if let Some(Picture::Table { name, .. }) = &mut s.picture {
            *name = shown.clone();
        }
        if let Some(Picture::Moves { names, .. }) = &mut s.picture {
            names[1] = format!("{shown}(a)");
        }
        Ok(s)
    }

    /// 作用素の、分かったこと。`kind` に入れるのは、決まっていない a・p に掛けた式
    pub(super) fn facts(&self, o: &Oper, kind: Kind) -> Result<Shown, String> {
        match self.shape(o, kind) {
            Err(fun::Halt::Curved) => Ok(Shown { notes: self.bent(o, kind).into_iter().collect(), ..Shown::default() }),
            Err(h) => Err(said(h)),
            Ok(Val::Seq(s)) => Ok(self.sequence_facts(&s, o)),
            Ok(Val::Fun(f)) => self.function_facts(&f, o),
            Ok(_) => Err("作用素の値が、数列・関数になりません".into()),
        }
    }

    /// 線型でない例: 2 倍を渡した値が、値の 2 倍にならない
    fn bent(&self, o: &Oper, kind: Kind) -> Option<String> {
        let double = Oper::Times(Box::new(Val::Num(Term::int(2))));
        let (after, before) = (Oper::Chain(vec![double.clone(), o.clone()]), Oper::Chain(vec![o.clone(), double]));
        if kind == Kind::Fun {
            let sides = |at: &[(String, Poly)]| {
                let f = Val::Fun(fun::Fun::poly(&at[0].1));
                Ok((super::function(&self.apply(&before, &f)?)?, super::function(&self.apply(&after, &f)?)?))
            };
            let m = fun::counterexample(&["p".into()], &sides)?;
            return Some(format!("線型でない（p = {} のとき、2p の像と、p の像の 2 倍が違う）", poly_text(&m.at[0].1, "x")));
        }
        let (Val::Seq(a), Val::Seq(b)) = (self.shape(&before, kind).ok()?, self.shape(&after, kind).ok()?) else { return None };
        match a.same(&b).ok()? {
            seq::Verdict::False { example, .. } if example.is_empty() => Some("線型でない（0 が 0 に写らない）".into()),
            seq::Verdict::False { example, .. } => Some(format!("線型でない（a = {} のとき、2a の像と、a の像の 2 倍が違う）", finite(&example.first()?.1, a.start))),
            _ => None,
        }
    }

    fn sequence_facts(&self, s: &Seq, o: &Oper) -> Shown {
        let mut out = Shown { kind: list(s), ..Shown::default() };
        let Some(b) = s.banded("a") else {
            out.notes.extend(self.bent(o, Kind::Seq));
            return out;
        };
        out.picture = moves(&b);
        let f = b.facts();
        let mut line = Vec::new();
        if let Some((n, found)) = &f.kernel {
            line.push(match (n, found.first()) {
                (0, _) => "単射（0 に写るのは 0 だけ）".into(),
                (_, Some(a)) => format!("単射でない（{} が 0 に写る）", finite(a, b.start)),
                (n, None) => format!("数列の全部の上では単射でない（0 に写る数列が {n} 次元。どれも、有限個の項だけでは終わらない）"),
            });
        }
        if let Some(m) = f.missing {
            line.push(match m {
                0 => "数列の全部の上で全射".into(),
                m => match outside(&b) {
                    Some(k) => format!("全射でない（{} になる a は無い）", finite(&BTreeMap::from([(k, Rat::ONE)]), b.start)),
                    None => format!("全射でない（像に入らない向きが {m} 次元）"),
                },
            });
        }
        if let (Some((n, _)), Some(m)) = (&f.kernel, f.missing) {
            if (*n == 0) != (m == 0) {
                line.push("有限次元の正方行列なら、単射と全射はいつも一緒".into());
            }
        }
        if !line.is_empty() {
            out.notes.push(line.join("。"));
        }
        let mut more = Vec::new();
        match b.eigen() {
            Some(seq::Eigen::Nothing) => more.push("固有値が無い（T(a) = λa を 1 番目から順に解くと、どの λ でも a = 0）".into()),
            Some(seq::Eigen::Powers) => more.push("固有値が連続して並ぶ: (1, λ, λ², …) の像は λ 倍（ℓ² に入るのは |λ| < 1 のとき）".into()),
            Some(seq::Eigen::Diagonal(c)) => more.push(diagonal(&c, b.start)),
            None => {}
        }
        match b.bounded() {
            Some(false) => more.push("ℓ² で有界でない（1 つの項だけが 1 の、長さ 1 の数列の像が、いくらでも長くなる）".into()),
            Some(true) if b.steady() == Some(Rat::ONE) && f.kernel.as_ref().is_some_and(|k| k.0 == 0) => more.push("長さを変えない（ℓ² で ‖T(a)‖ = ‖a‖）".into()),
            _ => {}
        }
        if !more.is_empty() {
            out.notes.push(more.join("。"));
        }
        out
    }

    fn function_facts(&self, f: &fun::Fun, o: &Oper) -> Result<Shown, String> {
        let mut out = Shown { kind: fun::text(f, "x").unwrap_or_default(), ..Shown::default() };
        if !f.linear() {
            out.notes.extend(self.bent(o, Kind::Fun));
            return Ok(out);
        }
        if !f.rest.is_zero() {
            out.notes.push("線型でない（0 が 0 に写らない）".into());
            return Ok(out);
        }
        let name = f.names().into_iter().next().unwrap_or_else(|| "p".into());
        if let Ok((m, over)) = fun::corner(f, &name, TABLE) {
            out.picture = Some(Picture::Table { name: String::new(), rows: m.iter().map(|r| r.iter().map(float).collect()).collect(), var: "x".into() });
            if over {
                out.notes.push(format!("図は、基底 1, x, x², … での終わりの無い行列の左上 {TABLE}×{TABLE}。下へはみ出した成分は、切り落としている"));
            } else {
                out.notes.push(format!("図は、基底 1, x, x², … での終わりの無い行列の左上 {TABLE}×{TABLE}"));
            }
        }
        let g = fun::facts(f);
        let mut line = Vec::new();
        if let Some(n) = g.finite {
            line.push(format!("単射でも全射でもない（像は {n} 次元なので、核は無限次元）"));
        }
        if let Some(k) = &g.kernel {
            line.push(match k.len() {
                0 => "多項式の上で単射".into(),
                _ => format!("単射でない（核は {}）", span(k)),
            });
        }
        if let Some((m, at)) = &g.missing {
            line.push(match (m, at) {
                (0, _) => "多項式の上で全射".into(),
                (_, Some(k)) => format!("全射でない（{} になる p は無い）", poly_text(&Poly::x().pow(*k as u32), "x")),
                (m, None) => format!("全射でない（像に入らない向きが {m} 次元）"),
            });
        }
        if let (Some(k), Some((m, _))) = (&g.kernel, &g.missing) {
            if k.is_empty() != (*m == 0) {
                line.push("有限次元の正方行列なら、単射と全射はいつも一緒".into());
            }
        }
        if !line.is_empty() {
            out.notes.push(line.join("。"));
        }
        let mut more = Vec::new();
        match &g.eigen {
            Some(fun::Eigen::Nothing) => more.push("固有値が無い（像の次数が、いつも上がる）".to_string()),
            Some(fun::Eigen::Zero) => more.push("多項式の上の固有値は 0 だけ（像の次数が、いつも下がる）".to_string()),
            Some(fun::Eigen::Degrees(c)) => {
                let list: Vec<String> = (0..5).filter_map(|k| c.at(k)).map(|v| fun::fraction(&v)).collect();
                more.push(if *c == Coef::constant(c.at(0).unwrap_or(Rat::ZERO)) { format!("固有値は {} だけ", list[0]) } else { format!("固有値は {}, …（k 次の多項式に 1 つずつ）", list.join(", ")) });
            }
            None => {}
        }
        if g.bounded == Some(false) {
            more.push("有界でない（[0, 1] での大きさがいつも 1 の xᵏ の像が、いくらでも大きくなる）".into());
        }
        if !more.is_empty() {
            out.notes.push(more.join("。"));
        }
        Ok(out)
    }

    /// 核・像の行 `@ker D`・`@ker S=⦃0⦄`・`Im D`
    pub(super) fn space_row(&self, line: &str) -> Result<Option<Out>, String> {
        let l = line.trim();
        let (kernel, rest) = match (l.strip_prefix("@ker"), l.strip_prefix("Im ")) {
            (Some(r), _) => (true, r),
            (_, Some(r)) => (false, r),
            _ => return Ok(None),
        };
        let Some(sides) = split_outside(rest, '=') else { return Ok(None) };
        let target = match sides.as_slice() {
            [_] => None,
            [_, r] if kernel && r.text.replace(' ', "") == "@fracpart(0)" => Some(()),
            _ => return Err("核の等式は ker T = {0} だけ読めます".into()),
        };
        let kinds = self.operators(&sides[0].text);
        let Some(kind) = kinds.first().copied() else { return Ok(None) };
        let Some(e) = self.expr(&sides[0].text, &[]) else { return Ok(None) };
        let Val::Op(o) = self.value(&e, &super::Scope::new(kind)).map_err(said)? else { return Ok(None) };
        let name = tidy(&sides[0].text);
        let (dims, basis, missing) = match self.shape(&o, kind).map_err(said)? {
            Val::Seq(s) => {
                let b = s.banded("a").ok_or("この作用素の核は、式で決められません")?;
                let f = b.facts();
                let k = f.kernel.map(|(n, v)| (n, if v.len() == n { v.iter().map(|a| finite(a, b.start)).collect() } else { Vec::new() }));
                (k.clone().map(|k| k.0), k.map(|k| k.1).unwrap_or_default(), f.missing.map(|m| (m, outside(&b).map(|k| finite(&BTreeMap::from([(k, Rat::ONE)]), b.start)))))
            }
            Val::Fun(f) => {
                let g = fun::facts(&f);
                let list = |k: &Vec<Poly>| k.iter().map(|p| poly_text(&whole_numbers(p), "x")).collect::<Vec<_>>();
                (g.kernel.as_ref().map(Vec::len), g.kernel.as_ref().map(list).unwrap_or_default(), g.missing.map(|(m, k)| (m, k.map(|k| poly_text(&Poly::x().pow(k as u32), "x")))))
            }
            _ => return Ok(None),
        };
        let all = KINDS[usize::from(kind == Kind::Fun)];
        let kind_text = if kernel {
            let Some(n) = dims else {
                let finite = if let Ok(Val::Fun(f)) = self.shape(&o, kind) { fun::facts(&f).finite } else { None };
                return match (finite, target) {
                    (Some(_), None) => Ok(Some(Out::Shown(Shown { kind: format!("ker {name} は無限次元（像が有限次元なので）"), ..Shown::default() }))),
                    (Some(_), Some(())) => Ok(Some(Out::Shown(Shown { kind: format!("成り立たない（偽）。ker {name} は無限次元（像が有限次元なので）"), ..Shown::default() }))),
                    _ => Err("核を、式で決められません".into()),
                };
            };
            let own = match n {
                0 => format!("ker {name} = {{0}}（単射）"),
                n if basis.is_empty() => format!("ker {name} は {n} 次元（{all}の全部の中で）"),
                n => format!("ker {name} = span{{{}}}（{n} 次元）", basis.join(", ")),
            };
            match (target, n) {
                (None, _) => own,
                (Some(()), 0) => format!("成り立つ（真）。{own}"),
                (Some(()), _) => format!("成り立たない（偽）。{own}"),
            }
        } else {
            let Some((m, at)) = missing else { return Err("像を、式で決められません".into()) };
            match (m, at) {
                (0, _) => format!("Im {name} は{all}の全部（全射）"),
                (m, at) => format!("Im {name} は{all}の全部ではない。入らない向きが {m} 次元{}", at.map(|a| format!("（例: {a}）")).unwrap_or_default()),
            }
        };
        Ok(Some(Out::Shown(Shown { kind: kind_text, ..Shown::default() })))
    }
}

/// 分母を払った多項式
fn whole_numbers(p: &Poly) -> Poly {
    p.primitive().1
}

fn span(k: &[Poly]) -> String {
    format!("span{{{}}}", k.iter().map(|p| poly_text(&whole_numbers(p), "x")).collect::<Vec<_>>().join(", "))
}

/// 像に入らない、1 つの項だけ 1 の数列（その項の番号）
fn outside(b: &Banded) -> Option<i64> {
    // 転置の核に、その番号の成分があれば、像と直交しない
    let t = b.transpose()?.banded("b")?.facts().kernel?.1;
    t.first().and_then(|a| a.keys().next().copied())
}

fn diagonal(c: &Coef, start: i64) -> String {
    let list: Vec<String> = (start..start + 4).filter_map(|k| c.at(k)).map(|v| fun::fraction(&v)).collect();
    let mut out = format!("固有値は、対角の成分 {}, … の全部", list.join(", "));
    if matches!(c.growth(), Some(Growth::Vanishes)) && c.zeros(start) == Zeros::Few(Vec::new()) {
        out.push_str("。0 は固有値でないが、固有値がいくらでも 0 に近づくので、逆の作用素は ℓ² で有界でない");
    }
    out
}

/// 図の、項の動き
fn moves(b: &Banded) -> Option<Picture> {
    let rows = (b.start..b.start + ROWS).map(|n| (b.start..b.start + ROWS + 4).filter_map(|m| Some((m, b.entry(n, m)?))).filter(|(_, c)| *c != Rat::ZERO).map(|(m, c)| (m, float(&c))).collect()).collect();
    let input = (0..ROWS + 4).map(|k| 4.0 / (1.0 + k as f64 * 0.45)).collect();
    Some(Picture::Moves { start: b.start, rows, input, names: ["a".into(), "T(a)".into()] })
}
