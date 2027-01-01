//! 分布を決めず、平均・分散・共分散だけを数で与えた乱数: $E[X]=3,\ V[X]=4$ のもとの $E[X^2]=13$・$V[2X+1]=16$・
//! $V[X+Y]=V[X]+V[Y]+2\operatorname{Cov}(X,Y)$（[`crate::views::random::sheet`] が呼ぶ）。
//!
//! 分からない数は、平均 $\mu_i$・共分散 $c_{ij}$（$c_{ii}$ が分散）・積の平均 $m_{ij}=c_{ij}+\mu_i\mu_j$。与えた行はその 1 次方程式
//! （平均は 2 次までの式、分散・共分散は 1 次式だけ）なので、分からない数が 1 つだけの式から順に解く。独立 $X\perp Y$ は $c_{XY}=0$。
//! 足りなければ、どの値が要るかを言う。値はすべて分数

use std::collections::BTreeMap;

use super::given::region;
use super::sheet::{names_of, starts};
use super::*;
use crate::exact::num::{self as exact, Rat};
use crate::views::{matching, split_outside, unwritten};

/// 乱数の 2 次までの式: 名前の並び（0〜2 個、名前の順）→ 係数
type Poly = BTreeMap<Vec<String>, Rat>;

#[derive(Debug, Clone, PartialEq)]
enum Ask {
    Mean(Poly),
    Cov(Poly, Poly),
    Std(Poly),
    Corr(Poly, Poly),
}

/// 分からない数の名前
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Unknown {
    Mean(String),
    Cov(String, String),
    Second(String, String),
}

/// 1 次式: 分からない数の係数と、数
type Line = (BTreeMap<Unknown, Rat>, Rat);

fn number(text: &str, params: &Params) -> Option<Rat> {
    region::sum(&crate::parser::parse(text).ok()?, params)?.rational()
}

fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (p, c) in a {
        for (q, d) in b {
            let mut key: Vec<String> = p.iter().chain(q).cloned().collect();
            key.sort();
            if key.len() > 2 {
                return None;
            }
            *out.entry(key).or_insert(Rat::ZERO) += c * d;
        }
    }
    Some(out)
}

fn poly(e: &Expr, params: &Params) -> Option<Poly> {
    let one = |v: Rat| Poly::from([(Vec::new(), v)]);
    let plus = |mut a: Poly, b: Poly, s: Rat| {
        for (k, c) in b {
            *a.entry(k).or_insert(Rat::ZERO) += c * &s;
        }
        a
    };
    match e {
        Expr::Var(v) if v.starts_with(|c: char| c.is_ascii_uppercase()) && !params.contains_key(v) => Some(Poly::from([(vec![v.clone()], Rat::ONE)])),
        Expr::Neg(a) => Some(plus(Poly::new(), poly(a, params)?, -Rat::ONE)),
        Expr::Bin(BinOp::Add, a, b) => Some(plus(poly(a, params)?, poly(b, params)?, Rat::ONE)),
        Expr::Bin(BinOp::Sub, a, b) => Some(plus(poly(a, params)?, poly(b, params)?, -Rat::ONE)),
        Expr::Bin(BinOp::Mul, a, b) => times(&poly(a, params)?, &poly(b, params)?),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(v) if v == 2.0) => {
            let a = poly(a, params)?;
            times(&a, &a)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let d = region::sum(b, params)?.rational().filter(|d| !d.is_zero())?;
            Some(plus(Poly::new(), poly(a, params)?, Rat::ONE / d))
        }
        e => region::sum(e, params)?.rational().map(one),
    }
}

/// 位置 `k` から始まる $E[\dots]$・$\operatorname{Var}(\dots)$ と、その終わり
fn ask_at(c: &[char], k: usize, params: &Params) -> Option<(Ask, usize)> {
    if k > 0 && (c[k - 1].is_alphanumeric() || matches!(c[k - 1], '{' | '@' | '_')) {
        return None;
    }
    let heads = [("E", 'E'), ("@mean", 'E'), ("{vec_E}", 'E'), ("V", 'V'), ("{Var}", 'V'), ("{vec_V}", 'V'), ("@var", 'V'), ("{Cov}", 'C'), ("@cov", 'C'), ("rho", 'R'), ("{rho}", 'R'), ("{Corr}", 'R'), ("@corr", 'R'), ("sigma", 'S'), ("{sigma}", 'S')];
    let (kind, mut open) = heads.iter().find(|h| starts(c, k, h.0)).map(|h| (h.1, k + h.0.chars().count()))?;
    while c.get(open) == Some(&' ') {
        open += 1;
    }
    if !matches!(c.get(open), Some('(' | '[')) {
        return None;
    }
    let end = matching(c, open)?;
    let inner: String = c[open + 1..end].iter().collect();
    let parts: Vec<Poly> = split_outside(&inner, ',')?.iter().map(|a| poly(&crate::parser::parse(&a.text).ok()?, params)).collect::<Option<_>>()?;
    if parts.iter().all(|p| p.keys().all(Vec::is_empty)) {
        return None;
    }
    let flat = |p: &Poly| p.keys().all(|k| k.len() < 2);
    let ask = match (kind, parts.as_slice()) {
        ('E', [a]) => Ask::Mean(a.clone()),
        ('V', [a]) if flat(a) => Ask::Cov(a.clone(), a.clone()),
        ('S', [a]) if flat(a) => Ask::Std(a.clone()),
        ('C', [a, b]) if flat(a) && flat(b) => Ask::Cov(a.clone(), b.clone()),
        ('R', [a, b]) if flat(a) && flat(b) => Ask::Corr(a.clone(), b.clone()),
        _ => return None,
    };
    Some((ask, end + 1))
}

/// 与えた条件
#[derive(Debug, Clone)]
enum Fact {
    Value(Ask, Rat),
    Apart(String, String),
}

fn fact(line: &str, params: &Params) -> Option<Vec<Fact>> {
    if let Some((a, b)) = line.split_once('⟂') {
        let name = |t: &str| Some(unwritten(t.trim())).filter(|t| t.starts_with(|c: char| c.is_ascii_uppercase()) && t.chars().skip(1).all(|c| c.is_ascii_digit()));
        return Some(vec![Fact::Apart(name(a)?, name(b)?)]);
    }
    let sides: Vec<String> = split_outside(line, '=')?.into_iter().map(|a| a.text).collect();
    let (last, heads) = sides.split_last().filter(|s| !s.1.is_empty())?;
    let v = number(last, params)?;
    heads
        .iter()
        .map(|h| {
            let c: Vec<char> = h.trim().chars().collect();
            ask_at(&c, 0, params).filter(|a| a.1 == c.len()).map(|a| Fact::Value(a.0, v.clone()))
        })
        .collect()
}

fn letters(f: &Fact) -> Vec<String> {
    let of = |p: &Poly| p.keys().flatten().cloned().collect::<Vec<_>>();
    match f {
        Fact::Value(Ask::Mean(a) | Ask::Std(a), _) => of(a),
        Fact::Value(Ask::Cov(a, b) | Ask::Corr(a, b), _) => [of(a), of(b)].concat(),
        Fact::Apart(a, b) => vec![a.clone(), b.clone()],
    }
}

#[derive(Default, Clone)]
struct Known(BTreeMap<Unknown, Rat>);

impl Known {
    fn pair(a: &str, b: &str) -> (String, String) {
        if a <= b { (a.into(), b.into()) } else { (b.into(), a.into()) }
    }

    fn get(&self, u: &Unknown) -> Option<Rat> {
        if let Some(v) = self.0.get(u) {
            return Some(v.clone());
        }
        let mean = |n: &String| self.0.get(&Unknown::Mean(n.clone()));
        match u {
            Unknown::Mean(_) => None,
            // m = c + μμ
            Unknown::Second(a, b) => Some(self.0.get(&Unknown::Cov(a.clone(), b.clone()))? + mean(a)? * mean(b)?),
            Unknown::Cov(a, b) => Some(self.0.get(&Unknown::Second(a.clone(), b.clone()))? - mean(a)? * mean(b)?),
        }
    }

    /// 分かっている数を入れた 1 次式
    fn reduce(&self, all: Vec<(Unknown, Rat)>, start: Rat) -> Line {
        let mut out = (BTreeMap::new(), start);
        for (u, c) in all {
            match self.get(&u) {
                Some(v) => out.1 += c * v,
                None => *out.0.entry(u).or_insert(Rat::ZERO) += c,
            }
        }
        out.0.retain(|_, c| !c.is_zero());
        out
    }

    fn mean(&self, p: &Poly) -> Line {
        let mut start = Rat::ZERO;
        let mut all = Vec::new();
        for (k, c) in p {
            match k.as_slice() {
                [] => start += c,
                [a] => all.push((Unknown::Mean(a.clone()), c.clone())),
                [a, b, ..] => {
                    let (a, b) = Self::pair(a, b);
                    all.push((Unknown::Second(a, b), c.clone()));
                }
            }
        }
        self.reduce(all, start)
    }

    fn cov(&self, p: &Poly, q: &Poly) -> Line {
        let mut all = Vec::new();
        for (a, c) in p.iter().filter(|p| !p.0.is_empty()) {
            for (b, d) in q.iter().filter(|q| !q.0.is_empty()) {
                let (a, b) = Self::pair(&a[0], &b[0]);
                all.push((Unknown::Cov(a, b), c * d));
            }
        }
        self.reduce(all, Rat::ZERO)
    }

    /// 与えた条件から、決まる数を順に
    fn solve(facts: &[Fact]) -> Known {
        let mut k = Known::default();
        let mut left: Vec<&Fact> = facts.iter().collect();
        loop {
            let before = left.len();
            left.retain(|f| {
                let (line, v) = match f {
                    Fact::Apart(a, b) => {
                        let (a, b) = Known::pair(a, b);
                        k.0.insert(Unknown::Cov(a, b), Rat::ZERO);
                        return false;
                    }
                    Fact::Value(Ask::Mean(p), v) => (k.mean(p), v.clone()),
                    Fact::Value(Ask::Cov(p, q), v) => (k.cov(p, q), v.clone()),
                    Fact::Value(Ask::Std(p), v) => (k.cov(p, p), v * v),
                    Fact::Value(Ask::Corr(p, q), v) => {
                        let (a, b) = (k.cov(p, p), k.cov(q, q));
                        if !a.0.is_empty() || !b.0.is_empty() {
                            return true;
                        }
                        match root(&(a.1 * b.1)) {
                            Some(r) => (k.cov(p, q), v * &r),
                            None => return true,
                        }
                    }
                };
                match line.0.iter().collect::<Vec<_>>().as_slice() {
                    [] => false,
                    [(u, c)] => {
                        let value = (v - line.1) / *c;
                        k.0.insert((*u).clone(), value);
                        false
                    }
                    _ => true,
                }
            });
            if left.len() == before {
                return k;
            }
        }
    }

    /// 分散が負・相関係数が 1 を超える条件は、どんな乱数でも成り立たない
    fn possible(&self) -> bool {
        let var = |n: &String| self.get(&Unknown::Cov(n.clone(), n.clone()));
        let names: Vec<String> = self.0.keys().flat_map(|u| match u {
            Unknown::Mean(a) => vec![a.clone()],
            Unknown::Cov(a, b) | Unknown::Second(a, b) => vec![a.clone(), b.clone()],
        }).collect();
        names.iter().all(|n| var(n).is_none_or(|v| exact::sign(&v) >= 0))
            && self.0.keys().all(|u| match u {
                Unknown::Cov(a, b) | Unknown::Second(a, b) if a != b => match (self.get(&Unknown::Cov(a.clone(), b.clone())), var(a), var(b)) {
                    (Some(c), Some(p), Some(q)) => &c * &c <= p * q,
                    _ => true,
                },
                _ => true,
            })
    }

    /// 問いの値の文
    fn answer(&self, a: &Ask) -> Result<String, String> {
        let text = |v: &Rat| format!("(({})/({}))", v.numerator(), v.denominator());
        let settled = |l: Line| if l.0.is_empty() { Ok(l.1) } else { Err(missing(&l)) };
        Ok(match a {
            Ask::Mean(p) => text(&settled(self.mean(p))?),
            Ask::Cov(p, q) => text(&settled(self.cov(p, q))?),
            Ask::Std(p) => format!(" sqrt({})", text(&settled(self.cov(p, p))?)),
            Ask::Corr(p, q) => {
                let (c, a, b) = (settled(self.cov(p, q))?, settled(self.cov(p, p))?, settled(self.cov(q, q))?);
                if a.is_zero() || b.is_zero() {
                    return Err("標準偏差が 0 なので、相関係数は決まりません".into());
                }
                format!("({}/ sqrt({}))", text(&c), text(&(a * b)))
            }
        })
    }
}

/// 足りない値の言い方
fn missing(l: &Line) -> String {
    let show = |n: &String| crate::expand::screen_name(n);
    let need: Vec<String> = l.0.keys().map(|u| match u {
        Unknown::Mean(a) => format!("E[{}]", show(a)),
        Unknown::Cov(a, b) if a == b => format!("V[{}]", show(a)),
        Unknown::Cov(a, b) => format!("Cov({0}, {1})（独立なら {0} ⟂ {1}）", show(a), show(b)),
        Unknown::Second(a, b) if a == b => format!("V[{0}] か E[{0}²]", show(a)),
        Unknown::Second(a, b) => format!("Cov({0}, {1}) か E[{0}{1}]", show(a), show(b)),
    }).collect();
    format!("与えた値だけでは決まりません。{} の行を足してください", need.join("・"))
}

fn root(v: &Rat) -> Option<Rat> {
    let part = |t: String| exact::exact_root(&t.parse().ok()?, 2);
    Some(Rat::from(part(v.numerator().to_string())?) / Rat::from(part(v.denominator().to_string())?))
}

/// 直した一覧（条件の行を除いたもの）と注
pub(super) fn open(now: &mut Vec<String>, rows: &mut [String], params: &Params, notes: &mut Vec<String>) -> bool {
    let about = |l: &str| l.contains(['[', '(']) && !l.contains(['∼', '⇔', '∈', ';']);
    let read: Vec<(usize, Vec<Fact>)> = now.iter().enumerate().filter(|(_, l)| about(l) || l.contains('⟂')).filter_map(|(k, l)| Some((k, fact(l, params)?))).collect();
    let own: Vec<Option<Vec<Fact>>> = rows.iter().map(|l| fact(l, params).filter(|_| about(l) || l.contains('⟂'))).collect();
    let all: Vec<&Fact> = read.iter().flat_map(|r| &r.1).chain(own.iter().flatten().flatten()).collect();
    if !all.iter().any(|f| matches!(f, Fact::Value(..))) {
        return false;
    }
    // 分布・値・集合を、ほかの行が決めている名前があれば、今までの読み
    let used: Vec<String> = all.iter().flat_map(|f| letters(f)).collect();
    // 並び X_(k)∼… の X_1 も、X で見る
    let base = |n: &str| n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_').to_string();
    let declared = |n: &String| {
        params.contains_key(n) || now.iter().chain(rows.iter()).any(|l| {
            let head = l.split(['∼', '=', '∈']).next().unwrap_or_default();
            let law = l.contains(['∼', '∈']) || l.contains("@prob(") || ["f_(", "p_(", "F_("].iter().any(|h| l.trim_start().starts_with(h));
            let whole = if l.contains("@prob(") { l.as_str() } else { head };
            crate::parser::assigns(l, n) || law && names_of(whole).iter().any(|m| base(m) == base(n))
        })
    };
    // E・V などを自分で決めていれば、その読み
    let taken = ["E", "V", "rho", "sigma", "Var", "Cov", "Corr"].iter().any(|h| now.iter().filter(|l| fact(l, params).is_none()).any(|l| crate::parser::assigns(l, h) || crate::parser::definition_head(l).is_some_and(|d| d.0 == *h)));
    if taken || used.iter().any(declared) {
        return false;
    }
    let mut told = false;
    let texts: Vec<String> = now.iter().map(|l| l.trim().to_string()).collect();
    for (row, own) in rows.iter_mut().zip(own) {
        let at = texts.iter().position(|l| l == row.trim());
        // 自分より上の行（問いの行なら全部）だけで決まるか
        let before: Vec<Fact> = read.iter().filter(|r| r.0 != at.unwrap_or(usize::MAX) && (own.is_none() || at.is_none_or(|k| r.0 < k))).flat_map(|r| r.1.clone()).collect();
        let known = Known::solve(&before);
        let c: Vec<char> = row.chars().collect();
        let (mut out, mut k, mut trouble, mut asks) = (String::new(), 0, None, 0);
        while k < c.len() {
            match ask_at(&c, k, params) {
                Some((a, end)) => {
                    asks += 1;
                    match known.answer(&a) {
                        Ok(v) => out.push_str(&v),
                        Err(e) => trouble = trouble.or(Some(e)),
                    }
                    k = end;
                }
                None => {
                    out.push(c[k]);
                    k += 1;
                }
            }
        }
        // 値は決まらなくても、条件からいつも成り立つ（成り立たない）主張
        if trouble.is_some() && known.possible() && row.contains(['=', '<', '>', '≤', '≥']) {
            if let Some(answer) = crate::textbook::chance::under_values(row, &texts, params, !before.is_empty()) {
                *row = answer;
                told = true;
                continue;
            }
        }
        if let Some(own) = own.filter(|o| trouble.is_some() || matches!(o[0], Fact::Apart(..)) || before.is_empty()) {
            let whole = Known::solve(&before.iter().cloned().chain(own.clone()).collect::<Vec<_>>());
            let mut names: Vec<String> = own.iter().flat_map(letters).map(|n| crate::expand::screen_name(&n)).collect();
            names.sort();
            names.dedup();
            *row = events::push(if whole.possible() {
                Ok((format!("{} の平均・分散の条件（分布は決めていません）", names.join(", ")), Vec::new()))
            } else {
                Err("この平均・分散・共分散になる乱数はありません（分散は 0 以上、相関係数の大きさは 1 以下です）".into())
            });
            told = true;
            continue;
        }
        if asks == 0 || before.is_empty() {
            continue;
        }
        told = true;
        *row = match trouble {
            _ if !known.possible() => events::push(Err("与えた平均・分散・共分散になる乱数はありません（分散は 0 以上、相関係数の大きさは 1 以下です）".into())),
            Some(e) => events::push(Err(e)),
            None => {
                notes.push("平均・分散の性質（E は 1 次式のまま、V[aX + b] = a²V[X] など）で、与えた値から計算しました".into());
                out
            }
        };
    }
    if told {
        let gone: Vec<usize> = read.iter().map(|r| r.0).collect();
        let mut k = 0;
        now.retain(|_| {
            k += 1;
            !gone.contains(&(k - 1))
        });
    }
    told
}
