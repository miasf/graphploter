//! 決めていない群の、元の位数の文: $\operatorname{ord}(a)=6$ の下の $\operatorname{ord}(a^2)=3$、$\operatorname{ord}(a^k)=\frac n{\gcd(n,k)}$、
//! $\operatorname{ord}(ab)=\operatorname{ord}(ba)$、$a^n=e\Leftrightarrow\operatorname{ord}(a)\mid n$。
//!
//! 位数を自然数の文字に置き、次の決まりで整数の文に直して判定する（位数の有限な元について読む）:
//!
//! | 元 | 位数 |
//! |---|---|
//! | $w^k$ | $\frac{\operatorname{ord}w}{\gcd(\operatorname{ord}w,k)}$ |
//! | 共役な語 $gwg^{-1}$・語の端を回したもの $ba$・逆元 $w^{-1}$ | $w$ と同じ |
//! | $ab=ba$ の積 $ab$ | $\operatorname{lcm}(\operatorname{ord}a,\operatorname{ord}b)$ の約数。互いに素なら積 |
//! | $\lvert G\rvert=n$ の元 | $n$ の約数（ラグランジュの定理） |
//!
//! 文字 1 つの冪だけの文の反例は、巡回群の直積で本当に作れるので、偽と言える。ほかの語のある文は、小さい群で反例を探し、無ければ決めない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::groups::read::{Line, E};
use crate::groups::table::{gcd, Group};
use crate::parser::parse_formula;

type Word = Vec<i32>;

/// 語の長さ・調べる組の数の上限
const LONG: usize = 64;
const WORK: usize = 400_000;

struct Orders {
    elements: Vec<String>,
    /// 語の類（巡回した並びと逆の中で、いちばん小さいもの）と、位数の式
    of: Vec<(Word, String)>,
    /// 新しく置いた文字
    fresh: Vec<char>,
    /// 利用者の書いた数の文字
    numbers: Vec<char>,
    given: Vec<String>,
    /// 交換する文字の組
    swap: Vec<(i32, i32)>,
    abelian: bool,
    /// 互いに素と分かっている位数の式の組
    apart: Vec<(String, String)>,
    /// 群の位数
    size: Option<String>,
    /// 文字 1 つの冪だけか
    plain: bool,
}

fn reduced(w: &[i32]) -> Word {
    let mut out: Word = Vec::new();
    for k in w {
        if out.last() == Some(&-k) { out.pop(); } else { out.push(*k) }
    }
    out
}

fn inverse(w: &[i32]) -> Word {
    w.iter().rev().map(|k| -k).collect()
}

/// 共役で短くした語の、くり返しの 1 つ分と回数
fn root(w: &[i32]) -> (Word, usize) {
    let mut w = reduced(w);
    while w.len() > 1 && w[0] == -w[w.len() - 1] {
        w = w[1..w.len() - 1].to_vec();
    }
    let n = w.len();
    let step = (1..=n).find(|d| n % d == 0 && (0..n).all(|k| w[k] == w[k % d])).unwrap_or(n.max(1));
    (w[..step.min(n)].to_vec(), if n == 0 { 0 } else { n / step })
}

/// 巡回した並びと逆の中で、いちばん小さいもの
fn class(w: &[i32]) -> Word {
    let turns = |w: &[i32]| (0..w.len().max(1)).map(|k| w[k.min(w.len())..].iter().chain(&w[..k.min(w.len())]).copied().collect::<Word>()).collect::<Vec<_>>();
    turns(w).into_iter().chain(turns(&inverse(w))).min_by_key(|w| w.iter().map(|k| (k.abs(), *k < 0)).collect::<Vec<_>>()).unwrap_or_default()
}

impl Orders {
    fn letter(&self, n: &str) -> Option<i32> {
        self.elements.iter().position(|m| m == n).map(|k| k as i32 + 1)
    }

    /// 数の肩だけの語
    fn word(&self, e: &E) -> Option<Word> {
        let out = match e {
            E::Name(n) => match self.letter(n) {
                Some(k) => vec![k],
                None if n == "e" => Vec::new(),
                None => return None,
            },
            E::Num(1) => Vec::new(),
            E::Bin('*' | '·', a, b) => reduced(&[self.word(a)?, self.word(b)?].concat()),
            E::Bin('^', a, k) => {
                let k = match &**k {
                    E::Num(k) => *k,
                    E::Neg(k) => match **k {
                        E::Num(k) => -k,
                        _ => return None,
                    },
                    _ => return None,
                };
                let w = self.word(a)?;
                let one = if k < 0 { inverse(&w) } else { w };
                if one.len().checked_mul(usize::try_from(k.abs()).ok()?)? > LONG {
                    return None;
                }
                reduced(&one.repeat(k.unsigned_abs() as usize))
            }
            _ => return None,
        };
        (out.len() <= LONG).then_some(out)
    }

    fn commute(&self, a: i32, b: i32) -> bool {
        self.abelian || a.abs() == b.abs() || self.swap.iter().any(|s| *s == (a.abs(), b.abs()) || *s == (b.abs(), a.abs()))
    }

    /// 位数 `o` の元の `k` 乗の位数
    fn power(o: &str, k: &str) -> String {
        if o == "1" || matches!(k, "1" | "(1)") { o.to_string() } else { format!("(({o})/(gcd ({o},{k})))") }
    }

    /// 語の位数
    fn order_of(&mut self, w: &[i32]) -> String {
        // 全部交換するなら、文字ごとにまとめる
        let w = if w.iter().all(|a| w.iter().all(|b| self.commute(*a, *b))) {
            let mut v = w.to_vec();
            v.sort_unstable_by_key(|k| k.abs());
            let total = |l: i32| v.iter().filter(|k| k.abs() == l).map(|k| k.signum()).sum::<i32>();
            let mut letters: Vec<i32> = v.iter().map(|k| k.abs()).collect();
            letters.dedup();
            let parts: Vec<Word> = letters.into_iter().filter(|l| total(*l) != 0).map(|l| vec![l * total(l).signum(); total(l).unsigned_abs() as usize]).collect();
            if parts.len() > 1 {
                let each: Vec<String> = parts.iter().map(|p| self.order_of(p)).collect();
                let apart = |a: &String, b: &String| self.apart.iter().any(|(p, q)| p == a && q == b || p == b && q == a) || matches!((whole(a), whole(b)), (Some(p), Some(q)) if gcd(p, q) == 1);
                if each.iter().enumerate().all(|(k, a)| each[k + 1..].iter().all(|b| apart(a, b))) {
                    return format!("({})", each.iter().map(|o| format!("({o})")).collect::<Vec<_>>().join("*"));
                }
                let w = parts.concat();
                let known = self.of.iter().any(|x| x.0 == class(&w));
                let o = self.class_order(&w);
                if !known {
                    let all = each.into_iter().reduce(|a, b| format!("lcm ({a},{b})")).unwrap_or_default();
                    self.given.push(format!("({o})∣({all})"));
                }
                return o;
            }
            parts.concat()
        } else {
            w.to_vec()
        };
        let (one, k) = root(&w);
        if one.is_empty() {
            return "1".into();
        }
        let o = self.class_order(&one);
        Self::power(&o, &k.to_string())
    }

    fn class_order(&mut self, w: &[i32]) -> String {
        let key = class(w);
        if let Some(x) = self.of.iter().find(|x| x.0 == key) {
            return x.1.clone();
        }
        self.plain &= key.len() == 1;
        let c = "hkdglmnopqrstuvabc".chars().find(|c| !self.numbers.contains(c) && !self.fresh.contains(c)).unwrap_or('f');
        self.fresh.push(c);
        self.of.push((key, c.to_string()));
        if let Some(n) = self.size.clone() {
            self.given.push(divisor(&c.to_string(), &n));
        }
        c.to_string()
    }

    /// 元の式の位数（肩に文字があってもよい）
    fn order(&mut self, e: &E) -> Option<String> {
        if let Some(w) = self.word(e) {
            return Some(self.order_of(&w));
        }
        match e {
            E::Bin('^', a, k) => {
                let o = self.order(a)?;
                let k = if let E::Neg(k) = &**k { k } else { k };
                let k = self.number(k)?;
                Some(Self::power(&o, &k))
            }
            _ => None,
        }
    }

    fn number(&mut self, e: &E) -> Option<String> {
        Some(match e {
            E::Num(n) => n.to_string(),
            E::Name(n) => {
                let c = n.chars().next().filter(|_| n.len() == 1)?;
                self.numbers.contains(&c).then(|| n.clone())?
            }
            E::Word("ord", _, v) => match v.as_slice() {
                [x] => self.order(x)?,
                _ => return None,
            },
            E::Word("abs", _, v) => match v.as_slice() {
                [E::Gen(g, _)] if g.len() == 1 => self.order(&g[0])?,
                [E::Name(g)] if g == "G" => self.size.clone()?,
                _ => return None,
            },
            E::Word(w @ ("gcd" | "lcm"), _, v) if v.len() == 2 => format!("{w} ({},{})", self.number(&v[0])?, self.number(&v[1])?),
            E::Bin(op @ ('+' | '-' | '/' | '^'), a, b) => format!("(({}){op}({}))", self.number(a)?, self.number(b)?),
            E::Bin('*' | '·', a, b) => format!("(({})*({}))", self.number(a)?, self.number(b)?),
            E::Neg(a) => format!("(-({}))", self.number(a)?),
            _ => return None,
        })
    }

    fn statement(&mut self, e: &E) -> Option<String> {
        let list = |s: &mut Orders, v: &[E], by: &str| -> Option<String> { Some(v.iter().map(|e| s.statement(e).map(|t| format!("({t})"))).collect::<Option<Vec<_>>>()?.join(by)) };
        Some(match e {
            E::And(v) => list(self, v, "∧")?,
            E::Or(v) => list(self, v, "∨")?,
            E::Not(a) => format!("¬({})", self.statement(a)?),
            E::Imp(a, b) => format!("({})⇒({})", self.statement(a)?, self.statement(b)?),
            E::Iff(a, b) => format!("({})⇔({})", self.statement(a)?, self.statement(b)?),
            E::Rel(op @ ('=' | '≠'), a, b) if element(a, &self.elements) && element(b, &self.elements) => {
                // w = e は、ord(w) = 1。w^k = e は、ord(w) ∣ k
                let (w, one) = if self.word(b).is_some_and(|w| w.is_empty()) { (a, true) } else if self.word(a).is_some_and(|w| w.is_empty()) { (b, true) } else { (a, false) };
                if !one {
                    return None;
                }
                let t = match &**w {
                    E::Bin('^', x, k) => {
                        let (o, k) = (self.order(x)?, self.number(if let E::Neg(k) = &**k { k } else { k })?);
                        format!("({o})∣({k})")
                    }
                    w => format!("{}=1", self.order(w)?),
                };
                if *op == '=' { t } else { format!("¬({t})") }
            }
            E::Rel(op @ ('=' | '∣' | '<' | '>' | '≤' | '≥' | '≠'), a, b) => format!("{}{}{}", self.number(a)?, match op { '≤' => "<=".to_string(), '≥' => ">=".to_string(), c => c.to_string() }, self.number(b)?),
            _ => return None,
        })
    }
}

/// 元の名前に使うギリシャ文字
const GREEK: [&str; 5] = ["sigma", "tau", "rho", "alpha", "beta"];

/// 位数を数で決めた行 `{ord} (σ)=6` の、元の名前
fn bare_order(l: &str) -> Option<String> {
    let t: String = l.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
    let (n, k) = t.strip_prefix("ord(")?.split_once(")=")?;
    (k.parse::<u32>().is_ok() && (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) || GREEK.contains(&n))).then(|| n.to_string())
}

fn whole(t: &str) -> Option<i64> {
    t.trim_matches(['(', ')']).parse().ok()
}

/// 位数 `c` が群の位数 `n` の約数: 数なら、約数のどれか
fn divisor(c: &str, n: &str) -> String {
    match whole(n).filter(|n| (1..=5000).contains(n)) {
        Some(n) => (1..=n).filter(|d| n % d == 0).map(|d| format!("({c}={d})")).collect::<Vec<_>>().join("∨"),
        None => format!("({c})∣({n})"),
    }
}

/// 元の式か（数の式ではない）
fn element(e: &E, elements: &[String]) -> bool {
    match e {
        E::Name(n) => n == "e" || elements.contains(n),
        E::Num(1) => true,
        E::Bin('*' | '·', a, b) => element(a, elements) && element(b, elements),
        E::Bin('^', a, _) => element(a, elements),
        _ => false,
    }
}

/// 数の文字（元でない小文字）
fn letters(e: &E, elements: &[String], out: &mut Vec<char>) {
    match e {
        E::Name(n) => out.extend(n.chars().next().filter(|c| n.len() == 1 && c.is_ascii_lowercase() && *c != 'e' && !elements.contains(n))),
        E::Word(_, _, v) | E::And(v) | E::Or(v) | E::Gen(v, _) => v.iter().for_each(|e| letters(e, elements, out)),
        E::Bin(_, a, b) | E::Rel(_, a, b) | E::Imp(a, b) | E::Iff(a, b) => [a, b].into_iter().for_each(|e| letters(e, elements, out)),
        E::Neg(a) | E::Not(a) => letters(a, elements, out),
        _ => {}
    }
}

/// 群の演算表での計算
struct Table<'a> {
    g: &'a Group,
    elements: &'a [String],
    at: &'a [usize],
}

impl Table<'_> {
    fn value(&self, e: &E) -> Option<usize> {
        Some(match e {
            E::Name(n) => match self.elements.iter().position(|m| m == n) {
                Some(k) => self.at[k],
                None if n == "e" => self.g.unit,
                None => return None,
            },
            E::Num(1) => self.g.unit,
            E::Bin('*' | '·', a, b) => self.g.op(self.value(a)?, self.value(b)?),
            E::Bin('^', a, k) => {
                let (a, k) = (self.value(a)?, self.number(k)?);
                if k < 0 { self.g.power(self.g.inv(a), -k) } else { self.g.power(a, k) }
            }
            _ => return None,
        })
    }

    fn number(&self, e: &E) -> Option<i64> {
        Some(match e {
            E::Num(n) => *n,
            E::Neg(a) => -self.number(a)?,
            E::Word("ord", _, v) if v.len() == 1 => self.g.order(self.value(&v[0])?) as i64,
            E::Word("abs", _, v) => match v.as_slice() {
                [E::Gen(g, _)] if g.len() == 1 => self.g.order(self.value(&g[0])?) as i64,
                [E::Name(g)] if g == "G" => self.g.len() as i64,
                _ => return None,
            },
            E::Word(w @ ("gcd" | "lcm"), _, v) if v.len() == 2 => {
                let (a, b) = (self.number(&v[0])?, self.number(&v[1])?);
                let d = gcd(a, b).abs().max(1);
                if *w == "gcd" { d } else { a.checked_mul(b)?.abs() / d }
            }
            E::Bin(op, a, b) => {
                let (a, b) = (self.number(a)?, self.number(b)?);
                match op {
                    '+' => a.checked_add(b)?,
                    '-' => a.checked_sub(b)?,
                    '*' | '·' => a.checked_mul(b)?,
                    '/' if b != 0 && a % b == 0 => a / b,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    fn holds(&self, e: &E) -> Option<bool> {
        Some(match e {
            E::And(v) => v.iter().map(|e| self.holds(e)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
            E::Or(v) => v.iter().map(|e| self.holds(e)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
            E::Not(a) => !self.holds(a)?,
            E::Imp(a, b) => !self.holds(a)? || self.holds(b)?,
            E::Iff(a, b) => self.holds(a)? == self.holds(b)?,
            E::Rel(op @ ('=' | '≠'), a, b) if element(a, self.elements) && element(b, self.elements) => (self.value(a)? == self.value(b)?) == (*op == '='),
            E::Rel(op, a, b) => {
                let (a, b) = (self.number(a)?, self.number(b)?);
                match op {
                    '=' => a == b,
                    '≠' => a != b,
                    '<' => a < b,
                    '>' => a > b,
                    '≤' => a <= b,
                    '≥' => a >= b,
                    '∣' => a != 0 && b % a == 0,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

/// 小さい群での反例
fn against(given: &[E], own: &E, elements: &[String], abelian: bool) -> Option<String> {
    let mut work = 0;
    for g in super::any_group::small_groups() {
        if abelian && (0..g.len()).any(|a| (0..a).any(|b| g.op(a, b) != g.op(b, a))) {
            continue;
        }
        let total = g.len().checked_pow(elements.len() as u32)?;
        for code in 0..total {
            work += 1;
            if work > WORK {
                return None;
            }
            let mut c = code;
            let at: Vec<usize> = elements.iter().map(|_| {
                let k = c % g.len();
                c /= g.len();
                k
            }).collect();
            let t = Table { g: &g, elements, at: &at };
            let mut all = true;
            for e in given {
                all = all && t.holds(e)?;
            }
            if all && !t.holds(own)? {
                let shown: Vec<String> = elements.iter().zip(&at).map(|(n, k)| format!("{n} = {}", if g.labels[*k] == "()" { "e" } else { &g.labels[*k] })).collect();
                return Some(format!("G = {}、{}", g.name, shown.join("、")));
            }
        }
    }
    None
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if t.contains(['@', ';', '⟦', '⦃', '∈']) || !t.contains("{ord}") && !(t.contains(['=', '≠']) && sheet.lines.iter().any(|l| l.contains("{ord}"))) {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && !l.is_empty()).collect();
    // 上の行: 元の所属・群の種類・条件
    let (mut elements, mut abelian, mut rows, mut primes, mut unread, mut declared) = (Vec::<String>::new(), false, Vec::<&str>::new(), Vec::<String>::new(), false, false);
    for l in &above {
        if let Some((_, w)) = l.split_once('は').map(|(n, w)| (n.trim(), w.trim())).filter(|(n, _)| *n == "G") {
            abelian |= ["アーベル群", "可換群", "有限アーベル群", "巡回群", "有限巡回群"].contains(&w);
            unread |= !["群", "有限群", "アーベル群", "可換群", "有限アーベル群", "巡回群", "有限巡回群"].contains(&w);
            declared = true;
        } else if let Some((names, _)) = l.split_once('∈').filter(|(_, g)| g.trim() == "G") {
            elements.extend(names.split(',').map(|n| n.trim().to_string()));
        } else if let Some((names, range, _)) = super::whole_claims::ranged(l) {
            if range == super::whole_claims::PRIMES {
                primes.extend(names);
            }
        } else {
            rows.push(l);
        }
    }
    elements.dedup();
    // 群を書かない ord(σ)=6 の下の σ^12=e: 位数を決めた行の文字は、どこかの群の元
    if elements.is_empty() {
        elements = rows.iter().filter_map(|l| bare_order(l)).collect();
        elements.sort();
        elements.dedup();
    }
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with('=')));
    if elements.is_empty() || elements.len() > 3 || !elements.iter().all(|n| (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "e") || GREEK.contains(&n.as_str())) || decided("G") || elements.iter().any(|n| decided(n)) || !declared && abelian {
        return None;
    }
    let Some(Line::Row(own)) = super::group_theorems::read_line(t) else { return None };
    let mut given: Vec<E> = Vec::new();
    for l in rows {
        match super::group_theorems::read_line(l) {
            Some(Line::Row(E::And(v))) => given.extend(v),
            Some(Line::Row(e)) => given.push(e),
            _ => unread = true,
        }
    }
    let mut claim = own.clone();
    while let E::Imp(a, b) = claim {
        if let E::And(v) = *a { given.extend(v) } else { given.push(*a) }
        claim = *b;
    }
    let mut numbers = Vec::new();
    given.iter().chain([&claim]).for_each(|e| letters(e, &elements, &mut numbers));
    numbers.sort_unstable();
    numbers.dedup();
    if numbers.iter().any(|c| decided(&c.to_string())) {
        return None;
    }
    let mut s = Orders { elements, of: Vec::new(), fresh: Vec::new(), numbers, given: Vec::new(), swap: Vec::new(), abelian, apart: Vec::new(), size: None, plain: true };
    // 先に: 群の位数・交換する組・位数を書いた文字
    for e in &given {
        let E::Rel('=', a, b) = e else { continue };
        for (a, b) in [(a, b), (b, a)] {
            match &**a {
                E::Word("abs", _, v) if matches!(v.as_slice(), [E::Name(g)] if g == "G") => s.size = s.number(b),
                E::Bin('*' | '·', x, y) => {
                    if let (Some([x]), Some([y]), Some(back)) = (s.word(x).as_deref(), s.word(y).as_deref(), s.word(b)) {
                        if back == [*y, *x] {
                            s.swap.push((x.abs(), y.abs()));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut rest: Vec<&E> = Vec::new();
    for e in &given {
        if let E::Rel('=', a, b) = e {
            if let (E::Word("ord", _, v), true) = (&**a, matches!(**b, E::Num(_) | E::Name(_))) {
                if let Some([w]) = v.first().and_then(|x| s.word(x)).as_deref() {
                    if let Some(n) = s.number(b).filter(|_| s.size.is_none() && !s.of.iter().any(|x| x.0 == [w.abs()])) {
                        s.of.push((vec![w.abs()], n));
                        continue;
                    }
                }
            }
            if matches!(&**a, E::Word("abs", ..)) && matches!(&**a, E::Word(_, _, v) if matches!(v.as_slice(), [E::Name(_)])) {
                continue;
            }
            if let (E::Bin('*' | '·', x, y), Some(back)) = (&**a, s.word(b)) {
                if matches!((s.word(x).as_deref(), s.word(y).as_deref()), (Some([x]), Some([y])) if back == [*y, *x]) {
                    continue;
                }
            }
        }
        rest.push(e);
    }
    // gcd(ord a, ord b) = 1
    for e in &rest {
        if let E::Rel('=', a, b) = e {
            if let (E::Word("gcd", _, v), E::Num(1)) = (&**a, &**b) {
                if let [x, y] = v.as_slice() {
                    if let (Some(x), Some(y)) = (s.number(x), s.number(y)) {
                        s.apart.push((x, y));
                    }
                }
            }
        }
    }
    let mut conditions: Vec<String> = Vec::new();
    for e in &rest {
        match s.statement(e) {
            Some(t) => conditions.push(t),
            None => unread = true,
        }
    }
    let goal = s.statement(&claim)?;
    conditions.extend(s.given.iter().cloned());
    let heads: String = s.fresh.iter().chain(&s.numbers).map(|c| if primes.iter().any(|p| *p == c.to_string()) { format!("@forall({c}∈{}) ", super::whole_claims::PRIMES) } else { format!("@forall({c}∈ℕ) ") }).collect();
    let text = if conditions.is_empty() { format!("{heads}({goal})") } else { format!("{heads}(({})⇒({goal}))", conditions.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧")) };
    let say = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    notes.push("決めていない群は、どの群でもと読みました（元の位数は有限とします）".into());
    let f = parse_formula(&text, &[]).ok()?;
    let found = crate::expand::isolated(|| if heads.is_empty() { crate::judge::known(&f, sheet.params).or_else(|| crate::judge::holds(&f, sheet.params).map(|t| (t, Vec::new()))) } else { crate::judge::known(&f, sheet.params) });
    if let Some((true, _)) = found {
        return say("成り立つ（真）。位数の決まり（ord(aᵏ) = ord(a)/gcd(ord(a), k)、共役な元の位数は同じ、など）から、整数の文にして確かめました".into());
    }
    // ord(a) = 6 だけの行は、下の行の条件のつもりかもしれない
    let condition = matches!(&claim, E::Rel('=', a, b) if matches!(&**a, E::Word("ord", ..)) && matches!(**b, E::Num(_) | E::Name(_))) && rest.is_empty() && !s.of.iter().any(|x| x.0.len() == 1 && !s.fresh.iter().any(|c| x.1 == c.to_string()));
    if condition {
        return say("群の元の位数についての条件です（下の行の条件に使います）".into());
    }
    if unread {
        return say("真か偽か、この方法では決められません（上の行に、条件として読めないものがあります）".into());
    }
    if let Some(at) = against(&given, &claim, &s.elements, s.abelian) {
        return say(format!("成り立たない（偽）。反例: {at}"));
    }
    if let Some((false, at)) = found.filter(|_| s.plain && s.size.is_none()) {
        let at: Vec<String> = at.iter().map(|(n, v)| match s.of.iter().find(|x| x.1 == *n && x.0.len() == 1 && s.fresh.iter().any(|c| c.to_string() == *n)) {
            Some(x) => format!("ord({}) {v}", s.elements[x.0[0].unsigned_abs() as usize - 1]),
            None => format!("{n} {v}"),
        }).collect();
        return say(format!("成り立たない（偽）{}", if at.is_empty() { String::new() } else { format!("。反例（巡回群の直積で作れます）: {}", at.join("、")) }));
    }
    say("真か偽か、この方法では決められません".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_the_same_order() {
        // ab と ba、gag⁻¹ と a、逆元
        assert_eq!(class(&[1, 2]), class(&[2, 1]));
        assert_eq!(root(&[2, 1, -2]), (vec![1], 1));
        assert_eq!(class(&[1, 2]), class(&[-2, -1]));
        assert_ne!(class(&[1, 2]), class(&[1, -2]));
        assert_eq!(root(&[1, 2, 1, 2]), (vec![1, 2], 2));
        assert_eq!(root(&[1, -1]).0, Vec::<i32>::new());
        assert_eq!(divisor("h", "6"), "(h=1)∨(h=2)∨(h=3)∨(h=6)");
    }
}
