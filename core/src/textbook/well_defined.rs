//! 行で決めた関係 $a\sim b$ の商に、演算が落ちるか（代表元の取り方によらないか）:
//! $a\sim b\Leftrightarrow a-b\in\mathbb Z$ の下の $a\sim b\land c\sim d\Rightarrow ac\sim bd$・「$[a][b]=[ab]$ は well-defined」・
//! 「$f([x])=x^2$ は well-defined」。
//!
//! | 答え | 道 |
//! |---|---|
//! | 真 | 差の関係 $a-b\in G$（$G=\mathbb Z,\mathbb Q,n\mathbb Z$）なら $b=a-k$ を入れ、両辺の差の多項式の項が、どれも $G$ に入る |
//! | 偽 | 整数・分数・$\sqrt2$ の入った数（$p+q\sqrt2$）の中から、条件を満たし、主張を満たさない組を正確な計算で見つける |
//!
//! - $x-y\in2\pi\mathbb Z$ の下の $\sin x=\sin y$ は、三角関数の中の係数と周期から決める
//! - 組の関係 $(a,b)\sim(c,d)\Leftrightarrow ad=bc$ は、c について解いて両辺の差に入れる（真）か、正の整数の組から反例を探す（偽）
//! - 法が文字の $n\mid a-b$ は、差の項がどれも n の倍数なら真。偽は n = 5 の反例だけを言う
//! - 文字の動く範囲は、∀ に書いてあればそれ、関係が割り切れる・合同なら整数、ほかは実数
//! - 割り算などで値の無い組は、反例に数えない。どちらも言えなければ、何も答えずに後の段に任せる

use super::chance::poly::{Frac, Poly};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, sign, Rat};
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr, Rel};
use crate::views::set_of_sets::{bare, matching, outside, split};

/// $p+q\sqrt2$
#[derive(Debug, Clone, PartialEq)]
struct Q2(Rat, Rat);

impl Q2 {
    fn of(n: i64, d: i64) -> Q2 {
        Q2(Rat::from(n) / Rat::from(d), Rat::ZERO)
    }

    fn add(&self, o: &Q2) -> Q2 {
        Q2(self.0.clone() + o.0.clone(), self.1.clone() + o.1.clone())
    }

    fn neg(&self) -> Q2 {
        Q2(-self.0.clone(), -self.1.clone())
    }

    fn mul(&self, o: &Q2) -> Q2 {
        let two = Rat::from(2);
        Q2(self.0.clone() * o.0.clone() + two * self.1.clone() * o.1.clone(), self.0.clone() * o.1.clone() + self.1.clone() * o.0.clone())
    }

    fn inverse(&self) -> Option<Q2> {
        let norm = self.0.clone() * self.0.clone() - Rat::from(2) * self.1.clone() * self.1.clone();
        (norm != Rat::ZERO).then(|| Q2(self.0.clone() / norm.clone(), -self.1.clone() / norm))
    }

    fn sign(&self) -> i32 {
        let (a, b) = (sign(&self.0), sign(&self.1));
        if a * b >= 0 {
            return if a != 0 { a } else { b };
        }
        // 符号が違えば、2 乗で比べる
        let d = self.0.clone() * self.0.clone() - Rat::from(2) * self.1.clone() * self.1.clone();
        if sign(&d) > 0 { a } else { b }
    }

    fn rational(&self) -> bool {
        self.1 == Rat::ZERO
    }

    fn whole(&self) -> bool {
        self.rational() && *self.0.denominator() == 1u8.into()
    }

    fn floor(&self) -> Option<Q2> {
        self.rational().then(|| Q2(Rat::from(self.0.floor()), Rat::ZERO))
    }

    fn text(&self) -> String {
        let one = |r: &Rat| r.to_string();
        match (self.0 == Rat::ZERO, self.1 == Rat::ZERO) {
            (_, true) => one(&self.0),
            (zero, _) => {
                let head = if zero { String::new() } else { format!("{} + ", one(&self.0)) };
                let by = if self.1 == Rat::ONE { String::new() } else if self.1 == -Rat::ONE { "−".into() } else { one(&self.1) };
                format!("{head}{by}√2")
            }
        }
    }
}

/// 文字に数を入れた値。値が無い・読めない式は None
fn value(e: &Expr, at: &[(String, Q2)]) -> Option<Q2> {
    let go = |e: &Expr| value(e, at);
    Some(match e {
        Expr::Num(v) => Q2(rat_of_literal(*v)?, Rat::ZERO),
        Expr::Var(n) => at.iter().find(|x| x.0 == *n)?.1.clone(),
        Expr::Neg(a) => go(a)?.neg(),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Add => a.add(&b),
                BinOp::Sub => a.add(&b.neg()),
                BinOp::Mul => a.mul(&b),
                BinOp::Div => a.mul(&b.inverse()?),
                BinOp::Pow => {
                    b.whole().then_some(())?;
                    let k = i32::try_from(b.0.numerator().clone()).ok().filter(|k| k.abs() <= 12)?;
                    // 0⁰ は値と言わない
                    (k > 0 || a.sign() != 0).then_some(())?;
                    let p = (0..k.unsigned_abs()).fold(Q2::of(1, 1), |p, _| p.mul(&a));
                    if k < 0 { p.inverse()? } else { p }
                }
            }
        }
        Expr::Call(f, v) => {
            let v: Vec<Q2> = v.iter().map(go).collect::<Option<_>>()?;
            match (f, &v[..]) {
                (Func::Abs, [a]) => if a.sign() < 0 { a.neg() } else { a.clone() },
                (Func::Floor, [a]) => a.floor()?,
                (Func::Max, [a, b]) => if a.add(&b.neg()).sign() < 0 { b.clone() } else { a.clone() },
                (Func::Min, [a, b]) => if a.add(&b.neg()).sign() > 0 { b.clone() } else { a.clone() },
                (Func::Mod, [a, n]) if n.sign() > 0 => a.add(&a.mul(&n.inverse()?).floor()?.mul(n).neg()),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 条件の文（関係の右辺・主張の 1 つ）
enum Test {
    /// 式 ∈ ℤ・ℚ（倍数も。0 の倍数は無い）
    Lies(Expr, char, Rat),
    /// $k\mid e$
    Divides(Expr, Expr),
    Compare(Expr, Rel, Expr),
    Different(Expr, Expr),
    And(Vec<Test>),
    Or(Vec<Test>),
}

fn expression(t: &str) -> Option<Expr> {
    parse(t.trim()).ok()
}

/// ℤ・2ℤ・((1)/(2))ℤ・ℚ の、集合と倍数
fn lattice(t: &str) -> Option<(char, Rat)> {
    let t = bare(t).trim();
    let last = t.chars().last().filter(|c| matches!(c, 'ℤ' | 'ℚ'))?;
    let head = t[..t.len() - last.len_utf8()].trim();
    let by = if head.is_empty() { Rat::ONE } else { value(&expression(head)?, &[]).filter(Q2::rational)?.0 };
    (sign(&by) > 0).then_some((last, by))
}

fn test(t: &str) -> Option<Test> {
    let t = bare(t).trim();
    for (sign, or) in [('∨', true), ('∧', false)] {
        let parts = split(t, |c| c == sign);
        if parts.len() > 1 {
            let v = parts.iter().map(|p| test(p)).collect::<Option<Vec<_>>>()?;
            return Some(if or { Test::Or(v) } else { Test::And(v) });
        }
    }
    let marks = outside(t, |c| "∈∣=≠<>≤≥".contains(c));
    let (k, c) = *marks.first()?;
    let (left, mut right) = (&t[..k], &t[k + c.len_utf8()..]);
    let mut sign = c;
    if matches!(c, '<' | '>') && right.starts_with('=') {
        right = &right[1..];
        sign = if c == '<' { '≤' } else { '≥' };
        (marks.len() == 2).then_some(())?;
    } else {
        (marks.len() == 1).then_some(())?;
    }
    Some(match sign {
        '∈' => {
            let (set, by) = lattice(right)?;
            Test::Lies(expression(left)?, set, by)
        }
        '∣' => Test::Divides(expression(left)?, expression(right)?),
        '≠' => Test::Different(expression(left)?, expression(right)?),
        c => Test::Compare(expression(left)?, match c {
            '=' => Rel::Eq,
            '<' => Rel::Lt,
            '>' => Rel::Gt,
            '≤' => Rel::Le,
            _ => Rel::Ge,
        }, expression(right)?),
    })
}

impl Test {
    fn holds(&self, at: &[(String, Q2)]) -> Option<bool> {
        Some(match self {
            Test::Lies(e, set, by) => {
                let v = value(e, at)?;
                let v = Q2(v.0 / by.clone(), v.1);
                if *set == 'ℚ' { v.rational() } else { v.whole() }
            }
            Test::Divides(k, e) => {
                let (k, e) = (value(k, at)?, value(e, at)?);
                (k.whole() && e.whole()).then_some(())?;
                if k.sign() == 0 { e.sign() == 0 } else { e.mul(&k.inverse()?).whole() }
            }
            Test::Compare(a, r, b) => {
                let d = value(a, at)?.add(&value(b, at)?.neg()).sign();
                match r {
                    Rel::Eq => d == 0,
                    Rel::Lt => d < 0,
                    Rel::Gt => d > 0,
                    Rel::Le => d <= 0,
                    Rel::Ge => d >= 0,
                }
            }
            Test::Different(a, b) => value(a, at)?.add(&value(b, at)?.neg()).sign() != 0,
            Test::And(v) => v.iter().map(|t| t.holds(at)).collect::<Option<Vec<_>>>()?.into_iter().all(|b| b),
            Test::Or(v) => v.iter().map(|t| t.holds(at)).collect::<Option<Vec<_>>>()?.into_iter().any(|b| b),
        })
    }

    /// 差の関係 $x-y\in G$ なら、G の生成元（ℚ は None）
    fn difference(&self, x: &str, y: &str) -> Option<Option<Rat>> {
        let apart = |e: &Expr| {
            let p = polynomial(e)?;
            let d = Poly::var(x).sub(&Poly::var(y));
            (p == d || p == d.scale(&-Rat::ONE)).then_some(())
        };
        match self {
            Test::Lies(e, set, by) => {
                apart(e)?;
                Some((*set == 'ℤ').then(|| by.clone()))
            }
            Test::Divides(k, e) => {
                apart(e)?;
                let k = value(k, &[])?;
                (k.whole() && k.sign() != 0).then(|| Some(if k.sign() < 0 { -k.0 } else { k.0 }))
            }
            Test::Compare(Expr::Call(Func::Mod, v), Rel::Eq, zero) => {
                let [e, n] = &v[..] else { return None };
                apart(e)?;
                (value(zero, &[])?.sign() == 0).then_some(())?;
                let n = value(n, &[])?;
                (n.whole() && n.sign() > 0).then_some(Some(n.0))
            }
            _ => None,
        }
    }
}

/// 有理数の係数の多項式
fn polynomial(e: &Expr) -> Option<Poly> {
    let f = super::chance::poly::read(e, &|n| Some(Frac::of(Poly::var(n))))?;
    let k = f.1 .0.iter().next().filter(|(key, _)| f.1 .0.len() == 1 && key.is_empty())?.1.clone();
    Some(f.0.scale(&(Rat::ONE / k)))
}

/// 一覧で決めた関係
struct Relation {
    sign: String,
    x: String,
    y: String,
    cond: String,
    test: Test,
}

impl Relation {
    /// $s\sim t$ の条件の文（文字に式を入れる）
    fn at(&self, s: &str, t: &str) -> Option<Test> {
        let c = crate::generic::Scan::new(&self.cond)?;
        let mut out = String::new();
        let mut last = 0;
        for k in 0..c.len_tokens() {
            if let Some(crate::parser::Tok::Var(n)) = c.tok(k) {
                let by = if *n == self.x { s } else if *n == self.y { t } else { continue };
                out += &c.chars(last, c.start(k));
                out += &format!("({by})");
                last = c.start(k) + n.chars().count();
            }
        }
        out += &self.cond.chars().skip(last).collect::<String>();
        test(&out)
    }

    /// 整数の間の関係か（割り切れる・合同）
    fn whole(&self) -> bool {
        self.cond.contains('∣') || self.cond.contains("mod(")
    }
}

/// 読んだ主張: 関係のある文字の組と、主張
struct Claim {
    pairs: Vec<(String, String)>,
    /// 文字の動く範囲（書いてあるもの）
    over: Vec<(String, char)>,
    goal: Goal,
}

enum Goal {
    Related(String, String),
    Plain(String),
}

fn letter(t: &str) -> Option<String> {
    let t = bare(t).trim();
    (t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(t, "e" | "i")).then(|| t.to_string())
}

/// 頭の ∀ の文字と範囲を外す
fn quantified(row: &str) -> Option<(Vec<(String, char)>, &str)> {
    let mut rest = row.trim();
    let mut over = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall") {
        let end = matching(r)?;
        let inside = &r[1..end];
        let (n, set) = match inside.split_once('∈') {
            Some((n, s)) => (n, s.trim().chars().next().filter(|c| "ℝℤℚℕ".contains(*c) && s.trim().chars().count() == 1)?),
            None => (inside, 'ℝ'),
        };
        over.push((letter(n)?, set));
        rest = r[end + 1..].trim_start();
    }
    Some((over, rest))
}

/// $a\sim b\land c\sim d\Rightarrow\dots$
fn claim(row: &str, sign: &str) -> Option<Claim> {
    let (over, rest) = quantified(row)?;
    let rest = bare(rest);
    let parts = split(rest, |c| c == '⇒');
    let [given, goal] = parts[..] else { return None };
    if outside(rest, |c| c == '⇔').first().is_some() {
        return None;
    }
    let one = |t: &str| -> Option<(String, String)> {
        let (a, b) = bare(t).split_once(sign)?;
        (!b.contains(sign)).then(|| (a.trim().to_string(), b.trim().to_string()))
    };
    let mut over = over;
    let mut pairs = Vec::new();
    for p in split(bare(given), |c| matches!(c, '∧' | ',')) {
        match one(p) {
            Some((a, b)) => pairs.push((letter(&a)?, letter(&b)?)),
            // c∈ℤ の条件
            None => {
                let (n, set) = bare(p).split_once('∈')?;
                let set = set.trim();
                (set.chars().count() == 1).then_some(())?;
                over.push((letter(n)?, set.chars().next().filter(|c| "ℝℤℚℕ".contains(*c))?));
            }
        }
    }
    let mut all: Vec<&String> = pairs.iter().flat_map(|p| [&p.0, &p.1]).collect();
    let count = all.len();
    all.sort();
    all.dedup();
    // 同じ文字の出てくる推移律などは、ほかの段が読む
    if all.len() != count || pairs.is_empty() || pairs.len() > 3 {
        return None;
    }
    let goal = match one(goal) {
        Some((a, b)) => Goal::Related(a, b),
        None => Goal::Plain(bare(goal).trim().to_string()),
    };
    let texts = match &goal {
        Goal::Related(a, b) => format!("({a})+({b})"),
        Goal::Plain(t) => t.clone(),
    };
    let names = crate::generic::Scan::new(&texts)?.names();
    // 関係に出てこない文字は、範囲が書いてあるものだけ
    names.iter().all(|n| all.contains(&n) || over.iter().any(|o| o.0 == *n)).then_some(Claim { pairs, over, goal })
}

/// 「$[a]+[b]=[a+b]$ は well-defined」・「$f([x])=x^2$ は well-defined」を、代表元の文に
fn worded(row: &str, sign: &str) -> Option<(Claim, String)> {
    let (formula, tail) = row.rsplit_once('は')?;
    let tail: String = tail.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_lowercase();
    if !matches!(tail.as_str(), "welldefined" | "welldefinedである" | "代表元の取り方によらない" | "代表元のとり方によらない" | "代表元によらない") {
        return None;
    }
    let (left, right) = formula.split_once('=')?;
    // 左辺の類 [a]・@gauss(a) の文字
    let classes = |t: &str| -> Option<Vec<String>> {
        let mut out = Vec::new();
        for head in ["@gauss(", "["] {
            for (k, _) in t.match_indices(head) {
                let inside = &t[k + head.len()..];
                out.push((k, letter(&inside[..inside.find([')', ']'])?])?));
            }
        }
        out.sort();
        Some(out.into_iter().map(|x| x.1).collect())
    };
    let own = classes(left)?;
    let mut sorted = own.clone();
    sorted.sort();
    sorted.dedup();
    if own.is_empty() || own.len() > 3 || sorted.len() != own.len() {
        return None;
    }
    // 別の代表元の文字
    let taken = crate::generic::Scan::new(formula)?.names();
    let mut fresh = "pqrstuvwxyzabcd".chars().map(|c| c.to_string()).filter(|c| !taken.contains(c));
    let pairs: Vec<(String, String)> = own.iter().map(|a| Some((a.clone(), fresh.next()?))).collect::<Option<_>>()?;
    let t = right.trim();
    let class = ["@gauss(", "["].iter().find_map(|h| t.strip_prefix(h)).and_then(|r| r.strip_suffix([')', ']']));
    let body = class.unwrap_or(t);
    let (e, names) = (expression(body)?, crate::generic::Scan::new(body)?.names());
    drop(e);
    if names.iter().any(|n| !own.contains(n)) || body.contains(['[', '@', '=']) {
        return None;
    }
    let other = renamed(body, &pairs)?;
    let goal = if class.is_some() { Goal::Related(body.into(), other.clone()) } else { Goal::Plain(format!("({body})=({other})")) };
    let given = pairs.iter().map(|(a, b)| format!("{a} {sign} {b}")).collect::<Vec<_>>().join("、");
    let told = format!("{given} なら {} {} {} と読みました（代表元の取り方によらないこと）", shown(body), if class.is_some() { sign } else { "=" }, shown(&other));
    Some((Claim { pairs, over: Vec::new(), goal }, told))
}

/// 文字を、組の相手に替えた式
fn renamed(body: &str, pairs: &[(String, String)]) -> Option<String> {
    let s = crate::generic::Scan::new(body)?;
    let mut out = String::new();
    let mut last = 0;
    for k in 0..s.len_tokens() {
        if let Some(crate::parser::Tok::Var(n)) = s.tok(k) {
            if let Some(p) = pairs.iter().find(|p| p.0 == *n) {
                out += &s.chars(last, s.start(k));
                out += &p.1;
                last = s.start(k) + n.chars().count();
            }
        }
    }
    out += &body.chars().skip(last).collect::<String>();
    Some(out)
}

fn shown(t: &str) -> String {
    t.replace("^(2)", "²").replace("^(3)", "³").replace("((", "(").replace("))", ")")
}

/// 差の関係で、$b=a-k$ を入れた差の項がどれも G に入るか
fn proved(r: &Relation, c: &Claim, whole: &dyn Fn(&str) -> bool) -> Option<String> {
    let step = r.test.difference(&r.x, &r.y)?;
    let Goal::Related(s, t) = &c.goal else { return None };
    let d = polynomial(&expression(s)?)?.sub(&polynomial(&expression(t)?)?);
    let hidden = |b: &str| format!("#{b}");
    let d = d.put(&|n| match c.pairs.iter().find(|p| p.1 == n) {
        // b = a − g k（k は整数か有理数）
        Some((a, b)) => Some(Poly::var(a).sub(&Poly::var(&hidden(b)).scale(&step.clone().unwrap_or(Rat::ONE)))),
        None => Some(Poly::var(n)),
    })?;
    let fits = d.0.iter().all(|(key, k)| {
        let letters = key.keys().all(|n| n.starts_with('#') || whole(n));
        match &step {
            None => letters,
            Some(g) => letters && *(k.clone() / g.clone()).denominator() == 1u8.into(),
        }
    });
    let given = c.pairs.iter().map(|(a, b)| format!("{a} − {b}")).collect::<Vec<_>>().join("、");
    let set = match &step {
        None => "有理数".to_string(),
        Some(g) if *g == Rat::ONE => "整数".into(),
        Some(g) => format!("{g} の倍数"),
    };
    fits.then(|| format!("{given} が{set}なら、両辺の差も{set}です（差を、この差の多項式に直して確かめました）"))
}

/// 法が文字の関係 $n\mid a-b$・$a\equiv b\pmod n$ の下の主張
fn modulus(line: &str, sign: &str, x: &str, y: &str, cond: &str, sheet: &Sheet) -> Option<(bool, String)> {
    let names = crate::generic::Scan::new(cond)?.names();
    let others: Vec<&String> = names.iter().filter(|n| *n != x && *n != y).collect();
    let [n] = others[..] else { return None };
    (letter(n).is_some() && !sheet.params.contains_key(n) && !crate::expand::is_defined(n)).then_some(())?;
    let c = claim(line, sign)?;
    (c.over.iter().all(|o| matches!(o.1, 'ℤ' | 'ℕ')) && !c.pairs.iter().any(|p| p.0 == *n || p.1 == *n)).then_some(())?;
    // n に 5 を入れた関係（差の形かも、ここで分かる）
    let put = renamed(cond, &[(n.clone(), "5".into())])?;
    let r = Relation { sign: sign.into(), x: x.into(), y: y.into(), test: test(&put)?, cond: put };
    (r.test.difference(x, y)? == Some(Rat::from(5))).then_some(())?;
    if let Goal::Related(s, t) = &c.goal {
        if let (Some(s), Some(t)) = (polynomial(&expression(s)?), polynomial(&expression(t)?)) {
            let d = s.sub(&t).put(&|m| match c.pairs.iter().find(|p| p.1 == m) {
                Some((a, b)) => Poly::var(a).sub(&Poly::var(&format!("#{b}")).mul(&Poly::var(n))?).into(),
                None => Some(Poly::var(m)),
            })?;
            if d.0.iter().all(|(key, k)| key.contains_key(n) && *k.denominator() == 1u8.into()) {
                return Some((true, format!("b = a − {n}k（k は整数）の形を入れると、両辺の差の項はどれも {n} の整数倍です")));
            }
        }
    }
    refuted(&r, &c, &|_| true).map(|e| (false, format!("{n} = 5 での反例: {e}")))
}

/// 反例
fn refuted(r: &Relation, c: &Claim, whole: &dyn Fn(&str) -> bool) -> Option<String> {
    let goal = match &c.goal {
        Goal::Related(a, b) => r.at(a, b)?,
        Goal::Plain(t) => test(t)?,
    };
    let step = r.test.difference(&r.x, &r.y).flatten().unwrap_or(Rat::ONE);
    let base: Vec<Q2> = [(1, 1), (2, 1), (0, 1), (-1, 1), (3, 1), (-2, 1), (1, 2), (3, 2), (-1, 2), (1, 3), (1, 4)].iter().map(|(n, d)| Q2::of(*n, *d)).chain([Q2(Rat::ZERO, Rat::ONE), Q2(Rat::ONE, Rat::ONE), Q2(Rat::ZERO, -Rat::ONE)]).collect();
    // 関係のある 2 つの数
    let related = |p: &(String, String)| -> Vec<(Q2, Q2)> {
        let mut out = Vec::new();
        for a in &base {
            let near = [1, -1].map(|k| a.add(&Q2(step.clone() * Rat::from(k), Rat::ZERO)));
            for b in near.iter().chain(&base) {
                let fits = (!whole(&p.0) || a.whole()) && (!whole(&p.1) || b.whole()) && !out.contains(&(a.clone(), b.clone()));
                if fits && r.test.holds(&[(r.x.clone(), a.clone()), (r.y.clone(), b.clone())]) == Some(true) {
                    out.push((a.clone(), b.clone()));
                }
            }
        }
        out
    };
    let lists: Vec<Vec<(Q2, Q2)>> = c.pairs.iter().map(related).collect();
    // 範囲 ℚ・ℕ の文字
    let allowed = |n: &str, v: &Q2| c.over.iter().find(|o| o.0 == n).is_none_or(|o| match o.1 {
        'ℚ' => v.rational(),
        'ℕ' => v.whole() && v.sign() > 0,
        _ => true,
    });
    // 関係に出てこない文字（c∈ℤ）
    let goal_names = match &c.goal {
        Goal::Related(a, b) => format!("({a})+({b})"),
        Goal::Plain(t) => t.clone(),
    };
    let names = crate::generic::Scan::new(&goal_names)?.names();
    let others: Vec<&String> = c.over.iter().map(|o| &o.0).filter(|n| names.contains(*n) && !c.pairs.iter().any(|p| p.0 == **n || p.1 == **n)).collect();
    let total: usize = lists.iter().map(Vec::len).product::<usize>() * base.len().pow(others.len() as u32);
    for code in 0..total.min(40_000) {
        let mut left = code;
        let mut at: Vec<(String, Q2)> = Vec::new();
        for (p, list) in c.pairs.iter().zip(&lists) {
            let (a, b) = &list[left % list.len()];
            left /= list.len();
            at.push((p.0.clone(), a.clone()));
            at.push((p.1.clone(), b.clone()));
        }
        for n in &others {
            at.push(((*n).clone(), base[left % base.len()].clone()));
            left /= base.len();
        }
        if c.over.iter().any(|o| matches!(o.1, 'ℤ' | 'ℕ') && at.iter().any(|(n, v)| *n == o.0 && !v.whole())) {
            continue;
        }
        if at.iter().all(|(n, v)| allowed(n, v)) && goal.holds(&at) == Some(false) {
            return Some(at.iter().map(|(n, v)| format!("{n} = {}", v.text())).collect::<Vec<_>>().join(", "));
        }
    }
    None
}

/// 差が $c\mathbb Z$ に入る関係で、両辺が同じ式の文字違いのとき: 文字がどれも、c で周期の整数倍だけ動く三角関数の中にあれば真。
/// 1 つの文字の式で、差が c の 2 点の値が離れていれば偽
fn periodic(cond: &str, x: &str, y: &str, c: &Claim, sheet: &Sheet) -> Option<(bool, String)> {
    let (left, set) = cond.split_once('∈')?;
    let d = polynomial(&expression(left)?)?;
    let apart = Poly::var(x).sub(&Poly::var(y));
    (d == apart || d == apart.scale(&-Rat::ONE)).then_some(())?;
    let head = bare(set).trim().strip_suffix('ℤ')?.trim();
    // c = rπ か r
    let (step, pi) = if head.is_empty() { (Rat::ONE, false) } else { super::accumulation::slope(&expression(&format!("({head})*v"))?, "v")? };
    let Goal::Plain(goal) = &c.goal else { return None };
    let (a, b) = goal.split_once('=')?;
    let (a, b) = (bare(a).trim(), bare(b).trim());
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    (plain(&renamed(a, &c.pairs)?) == plain(b)).then_some(())?;
    /// 式の中の虚数単位の数
    fn units(e: &Expr) -> usize {
        match e {
            Expr::Const(Constant::I) => 1,
            Expr::Neg(a) => units(a),
            Expr::Bin(_, a, b) => units(a) + units(b),
            Expr::Call(_, v) => v.iter().map(units).sum(),
            _ => 0,
        }
    }
    /// 積の中の i を 1 に替えた式
    fn real(e: &Expr) -> Option<Expr> {
        Some(match e {
            Expr::Const(Constant::I) => Expr::Num(1.0),
            Expr::Neg(a) => Expr::Neg(Box::new(real(a)?)),
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => Expr::Bin(*op, Box::new(real(a)?), if units(b) == 0 { b.clone() } else if *op == BinOp::Mul { Box::new(real(b)?) } else { return None }),
            e if units(e) == 0 => e.clone(),
            _ => return None,
        })
    }
    fn inside(e: &Expr, v: &str, step: &Rat, pi: bool) -> Option<bool> {
        // sin²・cos² の周期は π
        if let Expr::Bin(BinOp::Pow, b, k) = e {
            if let (Expr::Call(Func::Sin | Func::Cos, v2), Expr::Num(k)) = (&**b, &**k) {
                if let (true, [arg]) = (*k > 0.0 && k % 2.0 == 0.0, &v2[..]) {
                    if let Some((k, own)) = super::accumulation::slope(arg, v) {
                        return Some(own != pi && *(k * step.clone()).denominator() == 1u8.into());
                    }
                }
            }
        }
        Some(match e {
            Expr::Num(_) | Expr::Const(_) => true,
            Expr::Var(n) => n != v,
            Expr::Neg(a) => inside(a, v, step, pi)?,
            // e^{2πix}: 指数の i を外した係数と c の積が、2π の整数倍
            Expr::Bin(BinOp::Pow, b, k) if **b == Expr::Const(Constant::E) && units(k) == 1 && !inside(k, v, step, pi)? => {
                let Some((k, own)) = real(k).and_then(|k| super::accumulation::slope(&k, v)) else { return Some(false) };
                own != pi && *(k * step.clone() / Rat::from(2)).denominator() == 1u8.into()
            }
            // x − ⌊x⌋: 係数と c の積が整数
            Expr::Bin(BinOp::Sub, a, b) if matches!(&**b, Expr::Call(Func::Floor, f) if f.len() == 1 && f[0] == **a) => {
                let Some((k, own)) = super::accumulation::slope(a, v) else { return inside(a, v, step, pi) };
                !own && !pi && *(k * step.clone()).denominator() == 1u8.into()
            }
            Expr::Bin(_, a, b) => inside(a, v, step, pi)? && inside(b, v, step, pi)?,
            Expr::Call(f, args) => {
                if args.iter().map(|a| inside(a, v, step, pi)).collect::<Option<Vec<_>>>()?.into_iter().all(|b| b) {
                    return Some(true);
                }
                let [arg] = &args[..] else { return Some(false) };
                let turn = match f {
                    Func::Sin | Func::Cos => 2,
                    Func::Tan => 1,
                    _ => return Some(false),
                };
                // 係数と c の積が、π の turn 倍の整数倍か
                let Some((k, own)) = super::accumulation::slope(arg, v) else { return Some(false) };
                own != pi && *(k * step.clone() / Rat::from(turn)).denominator() == 1u8.into()
            }
            _ => return None,
        })
    }
    let e = expression(a)?;
    let names: Vec<&String> = c.pairs.iter().map(|p| &p.0).collect();
    if names.iter().map(|n| inside(&e, n, &step, pi)).collect::<Option<Vec<_>>>()?.into_iter().all(|b| b) {
        return Some((true, format!("{} が {}ℤ の数だけ違えば、どの三角関数の中も周期の整数倍だけ動きます", names.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", "), shown(head).replace("pi", "π").replace(' ', ""))));
    }
    let [(n, m)] = &c.pairs[..] else { return None };
    let step = if head.is_empty() { "1" } else { head };
    let at = |t: &str| crate::equation::eval_constant_with(&renamed(a, &[(n.clone(), format!("({t})"))])?, sheet.params).ok().map(|v| v.0).filter(|v| v.is_finite());
    ["0.3", "1.1", "2.3"].iter().find_map(|p| {
        let (u, v) = (at(p)?, at(&format!("{p}+({step})"))?);
        ((u - v).abs() > 1e-3 * (1.0 + u.abs() + v.abs())).then(|| (false, format!("反例: {n} = {p}, {m} = {p} + {}（両辺の値は約 {u:.4} と {v:.4}）", shown(step).replace("pi", "π").replace(' ', ""))))
    })
}

/// 組の関係 $(a,b)\sim(c,d)\Leftrightarrow ad=bc$ の下の $(a,b)\sim(c,d)\land(p,q)\sim(r,s)\Rightarrow(ap,bq)\sim(cr,ds)$
fn tuples(line: &str, sign: &str, own: [&str; 4], cond: &str) -> Option<(bool, String)> {
    let (left, right) = cond.split_once('=')?;
    let h = polynomial(&expression(left)?)?.sub(&polynomial(&expression(right)?)?);
    h.letters().iter().all(|n| own.contains(&n.as_str())).then_some(())?;
    let two = |t: &str| -> Option<[String; 2]> {
        let t = t.trim();
        let inside = t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1))?.strip_suffix(')')?;
        let v = split(inside, |c| c == ',');
        let [a, b] = v[..] else { return None };
        Some([a.trim().to_string(), b.trim().to_string()])
    };
    let side = |t: &str| -> Option<[String; 4]> {
        let (a, b) = t.split_once(sign)?;
        let ([a, b], [c, d]) = (two(a)?, two(b)?);
        Some([a, b, c, d])
    };
    let parts = split(line, |c| c == '⇒');
    let [given, goal] = parts[..] else { return None };
    let given = split(given, |c| c == '∧').iter().map(|p| side(p)).collect::<Option<Vec<_>>>()?;
    let mut all: Vec<String> = given.iter().flatten().map(|t| letter(t)).collect::<Option<_>>()?;
    let count = all.len();
    all.sort();
    all.dedup();
    (all.len() == count && given.len() <= 3).then_some(())?;
    let filled = |v: &[String; 4]| -> Option<Poly> {
        let p = v.iter().map(|t| polynomial(&expression(t)?)).collect::<Option<Vec<_>>>()?;
        h.put(&|n| own.iter().position(|m| *m == n).map(|k| p[k].clone()))
    };
    let goal = filled(&side(goal)?)?;
    goal.letters().iter().all(|n| all.contains(n)).then_some(())?;
    // 条件を、右の組の 1 つ目の文字について解く（1 次のときだけ）
    let mut solved: Vec<(String, Frac)> = Vec::new();
    let mut linear = true;
    for g in &given {
        let p = filled(g)?;
        let with = |v: Rat| p.put(&|n| Some(if n == g[2] { Poly::num(v.clone()) } else { Poly::var(n) }));
        let rest = with(Rat::ZERO)?;
        let by = with(Rat::ONE)?.sub(&rest);
        if by.is_zero() || p != by.mul(&Poly::var(&g[2]))?.add(&rest) {
            linear = false;
            break;
        }
        solved.push((g[2].clone(), Frac(rest.scale(&-Rat::ONE), by)));
    }
    let mut sum = Frac::of(Poly::num(Rat::ZERO));
    for (key, k) in &goal.0 {
        let mut term = Frac::of(Poly::num(k.clone()));
        for (n, e) in key {
            let f = solved.iter().find(|s| s.0 == *n).map_or_else(|| Frac::of(Poly::var(n)), |s| s.1.clone());
            term = term.mul(&f.pow(*e)?)?;
        }
        sum = sum.add(&term)?;
    }
    if linear && sum.0.is_zero() {
        let dens: Vec<String> = solved.iter().filter_map(|s| s.1 .1.letters().first().cloned()).collect();
        let held = if dens.is_empty() { String::new() } else { format!("（{} は 0 でない数）", dens.join(", ")) };
        return Some((true, format!("条件を {} について解いて入れると、主張の両辺の差が 0 になります{held}", solved.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", "))));
    }
    // 正の整数の組の反例（分母が 0 の組を使わない）
    let lists: Vec<Vec<[i64; 4]>> = given.iter().map(|g| {
        let p = filled(g);
        (0..625).map(|c| [1 + c % 5, 1 + c / 5 % 5, 1 + c / 25 % 5, 1 + c / 125]).filter(|v| p.as_ref().and_then(|p| p.eval(&|n| g.iter().position(|m| m == n).map(|k| Rat::from(v[k])))) == Some(Rat::ZERO)).collect()
    }).collect();
    let total: usize = lists.iter().map(Vec::len).product();
    (0..total.min(40_000)).find_map(|code| {
        let mut left = code;
        let mut at: Vec<(&String, i64)> = Vec::new();
        for (g, l) in given.iter().zip(&lists) {
            let v = l[left % l.len()];
            left /= l.len();
            at.extend(g.iter().zip(v));
        }
        let v = goal.eval(&|n| at.iter().find(|a| a.0 == n).map(|a| Rat::from(a.1)))?;
        (v != Rat::ZERO).then(|| (false, format!("反例: {}", at.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join(", "))))
    })
}

/// 答えの行
fn told(truth: bool) -> Read {
    Ok(Some(answer(Answer { kind: if truth { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), latex: String::new() })))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    let well = line.contains('は') && (line.to_lowercase().contains("well") || line.contains("代表元"));
    // 類 [a]=[b] の文は、類の段（classes.rs など）が読む。[a] をガウス記号と読まない
    if !well && (line.contains("@gauss(") || line.contains('[')) {
        return Ok(None);
    }
    if !(line.contains('⇒') || well) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    // 一覧の行 c=2 で値を決めた文字は、その数に
    let given: Vec<(String, String)> = sheet.lines.iter().filter_map(|l| {
        let (n, v) = l.split_once('=')?;
        let v = v.trim();
        (v.parse::<f64>().is_ok()).then_some((letter(n)?, format!("({v})")))
    }).collect();
    let filled = if given.is_empty() { None } else { renamed(line, &given) };
    let line = filled.as_deref().unwrap_or(line);
    let heads = || sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(&l.replacen(":⇔", "⇔", 1)));
    if let Some((sign, l, r, cond)) = heads().find(|h| h.1.len() == 2 && "∼≋≃≅".contains(h.0.as_str()) && line.contains(h.0.as_str())) {
        let clear = |t: &str| crate::generic::Scan::new(t).is_some_and(|s| s.names().iter().all(|n| !sheet.params.contains_key(n) && !crate::expand::is_defined(n)));
        if !well && clear(line) {
            if let Some((truth, why)) = tuples(line, &sign, [&l[0], &l[1], &r[0], &r[1]], &cond) {
                notes.push("∀ が省かれていると読みました（組のどの数でも）".into());
                notes.push(why);
                return told(truth);
            }
        }
        return Ok(None);
    }
    let Some(r) = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(&l.replacen(":⇔", "⇔", 1))).find(|h| h.1.len() == 1 && "∼≋≃≅".contains(h.0.as_str()) && (well || line.contains(h.0.as_str()))) else { return Ok(None) };
    let (sign, x, y, cond) = (r.0, r.1[0].clone(), r.2[0].clone(), r.3);
    // 条件の文字は x と y だけ（スライダーや、ほかの行で決めた名前があれば、ほかの段に任せる）
    let only = crate::generic::Scan::new(&cond).is_some_and(|s| s.names().iter().all(|n| *n == x || *n == y));
    let free = |c: &Claim| c.over.is_empty() && !c.pairs.iter().any(|p| [&p.0, &p.1].iter().any(|n| sheet.params.contains_key(*n) || crate::expand::is_defined(n)));
    if let Some((truth, why)) = only.then(|| if well { worded(line, &sign).map(|c| c.0) } else { claim(line, &sign) }).flatten().filter(free).and_then(|c| periodic(&cond, &x, &y, &c, sheet)) {
        notes.push("∀ が省かれていると読みました（どの実数でも）".into());
        notes.push(why);
        return told(truth);
    }
    // 法が文字の n∣a−b
    if let Some((truth, why)) = modulus(line, &sign, &x, &y, &cond, sheet) {
        notes.push("∀ が省かれていると読みました（どの整数でも）".into());
        notes.push(why);
        return told(truth);
    }
    let Some(test) = test(&cond).filter(|_| only) else { return Ok(None) };
    let r = Relation { sign, x, y, cond, test };
    let (claim, told) = if well {
        let Some((c, t)) = worded(line, &r.sign) else { return Ok(None) };
        (c, Some(t))
    } else {
        let Some(c) = claim(line, &r.sign) else { return Ok(None) };
        (c, None)
    };
    if claim.pairs.iter().any(|p| [&p.0, &p.1].iter().any(|n| sheet.params.contains_key(*n) || crate::expand::is_defined(n))) {
        return Ok(None);
    }
    let whole = |n: &str| match claim.over.iter().find(|o| o.0 == n) {
        Some(o) => matches!(o.1, 'ℤ' | 'ℕ'),
        None => r.whole(),
    };
    let (truth, why) = if let Some(w) = proved(&r, &claim, &whole) {
        (true, w)
    } else if let Some(e) = refuted(&r, &claim, &whole) {
        (false, format!("反例: {e}"))
    } else {
        return Ok(None);
    };
    notes.extend(told);
    if claim.over.is_empty() {
        notes.push(format!("∀ が省かれていると読みました（どの{} {} でも）", if r.whole() { "整数" } else { "実数" }, claim.pairs.iter().flat_map(|p| [p.0.as_str(), p.1.as_str()]).collect::<Vec<_>>().join(", ")));
    }
    notes.push(why);
    Ok(Some(answer(Answer { kind: if truth { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), latex: String::new() })))
}
