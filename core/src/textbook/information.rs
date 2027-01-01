//! エントロピーと相互情報量・KL ダイバージェンスの、教科書の公式（どの確率変数・どの分布でも成り立つか）。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $I(X;Y)=H(X)-H(X\mid Y)$・$H(X,Y)\le H(X)+H(Y)$ | 同時エントロピー $H(S)$（$S$ は変数の組）の 1 次式に開く |
//! | $X\perp Y$・$Y=f(X)$・$I(X;Z\mid Y)=0$ の下の $H(X,Y)=H(X)+H(Y)$・$I(X;Z)\le I(X;Y)$ | 条件も $H(S)$ の 1 次式 |
//! | $D(P\|Q)\ge0$・$D(P\|Q)=H(P,Q)-H(P)$ | $\sum p\log p$ と $\sum p\log q$ の 1 次式に開く |
//!
//! 真: 差を、いつも 0 以上の量（$H(X\mid\text{残り})\ge0$・$I(X;Y\mid Z)\ge0$・$D\ge0$）の 0 以上の倍の和で書けるとき（[`reach`]）。
//! 偽: 反例があるとき。反例は、公正な硬貨の排他的論理和で作る確率変数（同時エントロピーが整数のビット）と、2 点の上の分布。
//! どちらも無ければ「決められません」。変数は有限個の値を取るものとする（微分エントロピーは負になる）

use std::collections::BTreeMap;

use super::open_letters::guarded;
use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, split};

/// 答えの出なかった主張
const UNSURE: &str = "真か偽か、この方法では決められません";

/// 量（同時エントロピー・$\sum p\log q$）の番号ごとの係数。`None` の番号は定数の項
type Form = BTreeMap<String, Rat>;

fn add(a: &Form, b: &Form, by: &Rat) -> Form {
    let mut out = a.clone();
    for (k, c) in b {
        let v = out.entry(k.clone()).or_insert(Rat::ZERO);
        *v = v.clone() + c.clone() * by.clone();
    }
    out.retain(|_, c| *c != Rat::ZERO);
    out
}

fn one(name: &str) -> Form {
    Form::from([(name.to_string(), Rat::ONE)])
}

/// 定数の項の名前
const CONST: &str = "";

/// 1 次式を読む。`leaf` は名前の付いた量
fn linear(e: &Expr, leaf: &dyn Fn(&str) -> Option<Form>) -> Option<Form> {
    let number = |f: &Form| -> Option<Rat> {
        match f.len() {
            0 => Some(Rat::ZERO),
            1 => f.get(CONST).cloned(),
            _ => None,
        }
    };
    Some(match e {
        Expr::Num(v) => {
            let r = crate::exact::num::rat_of_literal(*v)?;
            if r == Rat::ZERO { Form::new() } else { Form::from([(CONST.to_string(), r)]) }
        }
        Expr::Var(n) => leaf(n)?,
        Expr::Neg(a) => add(&Form::new(), &linear(a, leaf)?, &-Rat::ONE),
        Expr::Bin(op, a, b) => {
            let (a, b) = (linear(a, leaf)?, linear(b, leaf)?);
            match op {
                BinOp::Add => add(&a, &b, &Rat::ONE),
                BinOp::Sub => add(&a, &b, &-Rat::ONE),
                BinOp::Mul => match (number(&a), number(&b)) {
                    (Some(k), _) => add(&Form::new(), &b, &k),
                    (_, Some(k)) => add(&Form::new(), &a, &k),
                    _ => return None,
                },
                BinOp::Div => {
                    let k = number(&b).filter(|k| *k != Rat::ZERO)?;
                    add(&Form::new(), &a, &(Rat::ONE / k))
                }
                BinOp::Pow => return None,
            }
        }
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sign {
    Eq,
    /// 差が 0 以上
    Ge,
    /// 差が正
    Gt,
}

/// 関係 1 つの文を（左 − 右 か 右 − 左, 符号, 入れ替えたか）の前の形に
fn relation(text: &str) -> Option<(String, Sign, String, bool)> {
    let text = text.replace('≤', "<=").replace('≥', ">=");
    if text.contains(['≠', '≈', '∼']) {
        return None;
    }
    let parts = split(&text, |c| "=<>".contains(c));
    let parts: Vec<&str> = parts.iter().map(|p| p.trim()).collect();
    let sign = text.chars().filter(|c| "=<>".contains(*c)).collect::<String>();
    let parts: Vec<&str> = parts.iter().map(|p| p.trim_start_matches(['=', '<', '>']).trim()).filter(|p| !p.is_empty()).collect();
    let [l, r] = parts.as_slice() else { return None };
    let (l, r) = (l.to_string(), r.to_string());
    Some(match sign.as_str() {
        "=" => (l, Sign::Eq, r, false),
        ">=" => (l, Sign::Ge, r, false),
        ">" => (l, Sign::Gt, r, false),
        "<=" => (r, Sign::Ge, l, true),
        "<" => (r, Sign::Gt, l, true),
        _ => return None,
    })
}

/// 変数の並び。$f(X)$ は、$X$ で決まる新しい変数
#[derive(Default)]
struct Names {
    vars: Vec<String>,
    /// （決まる変数, 決める変数の組）
    images: Vec<(usize, u32)>,
    /// 和 $X+Y$ のような、決まった関数の値を使ったか（硬貨の反例は、その関数の値とは限らない）
    exact: bool,
}

impl Names {
    fn at(&mut self, n: &str) -> usize {
        self.vars.iter().position(|v| v == n).unwrap_or_else(|| {
            self.vars.push(n.to_string());
            self.vars.len() - 1
        })
    }

    /// 確率変数 1 つ: `X`・`X_1`・`f(X)`・`g(X,Y)`
    fn variable(&mut self, t: &str) -> Option<usize> {
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        if capital(&t) {
            return Some(self.at(&t));
        }
        // 和と差 $X+Y$: 2 つのうち 1 つと和から、残りも決まる
        let parts = split(&t, |c| matches!(c, '+' | '-'));
        if let [a, b] = parts.as_slice() {
            (capital(a) && capital(b) && a != b).then_some(())?;
            let (a, b) = (self.at(a), self.at(b));
            let k = self.at(&t);
            self.exact = true;
            for image in [(k, 1 << a | 1 << b), (a, 1 << k | 1 << b), (b, 1 << k | 1 << a)] {
                if !self.images.contains(&image) {
                    self.images.push(image);
                }
            }
            return Some(k);
        }
        let (f, rest) = t.split_once('(')?;
        let inner = rest.strip_suffix(')')?;
        if f.len() != 1 || !f.starts_with(|c: char| c.is_ascii_lowercase()) {
            return None;
        }
        let by = self.group(inner)?;
        let k = self.at(&t);
        if !self.images.contains(&(k, by)) {
            self.images.push((k, by));
        }
        Some(k)
    }

    /// 変数の組 `X,Y`・`(X,Y)`
    fn group(&mut self, t: &str) -> Option<u32> {
        let t = crate::views::set_of_sets::bare(t.trim());
        let mut out = 0;
        for p in split(t, |c| c == ',') {
            out |= 1 << self.variable(p)?;
        }
        (out != 0).then_some(out)
    }

    fn shown(&self, k: usize) -> String {
        crate::expand::screen_name(&self.vars[k])
    }
}

/// 確率変数の名前: 大文字 1 つと番号
fn capital(t: &str) -> bool {
    let rest = t.strip_prefix(|c: char| c.is_ascii_uppercase());
    rest.is_some_and(|r| r.is_empty() || r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit()) && !r.ends_with('_'))
}

/// 同時エントロピーの名前
fn joint(mask: u32) -> Form {
    if mask == 0 { Form::new() } else { one(&format!("h{mask}")) }
}

/// $H(A\mid C)$・$I(A;B\mid C)$ を同時エントロピーに
fn opened(a: u32, b: Option<u32>, c: u32) -> Form {
    let minus = -Rat::ONE;
    match b {
        None => add(&joint(a | c), &joint(c), &minus),
        Some(b) => {
            let sum = add(&joint(a | c), &joint(b | c), &Rat::ONE);
            add(&add(&sum, &joint(a | b | c), &minus), &joint(c), &minus)
        }
    }
}

/// `H(…)`・`I(…;…)` を名前に置き換えた文と、その中身
fn lifted(text: &str) -> Option<(String, Vec<(char, String)>)> {
    let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
    while at < text.len() {
        let rest = &text[at..];
        let c = rest.chars().next()?;
        let before = text[..at].chars().next_back();
        let free = !before.is_some_and(|b| b.is_alphabetic() || matches!(b, '_' | '{' | '\\' | '@'));
        if matches!(c, 'H' | 'I' | 'D') && free {
            // `D_(KL) (…)` も
            let mut tail = rest[1..].trim_start();
            if c == 'D' {
                tail = ["_(KL)", "_{KL}", "_({KL})", "_(K*L)", "_(K L)"].iter().find_map(|s| tail.strip_prefix(s)).unwrap_or(tail).trim_start();
            }
            if tail.starts_with('(') {
                let end = matching(tail)?;
                out += &format!(" {{hat_q{}}} ", 9000 + found.len());
                found.push((c, tail[1..end].trim().to_string()));
                at = text.len() - tail.len() + end + 1;
                continue;
            }
        }
        if let Some(tail) = rest.strip_prefix("{KL}").map(str::trim_start).filter(|t| t.starts_with('(')) {
            let end = matching(tail)?;
            out += &format!(" {{hat_q{}}} ", 9000 + found.len());
            found.push(('D', tail[1..end].trim().to_string()));
            at = text.len() - tail.len() + end + 1;
            continue;
        }
        out.push(c);
        at += c.len_utf8();
    }
    Some((out, found))
}

fn expression(text: &str, atom: &mut dyn FnMut(char, &str) -> Option<Form>) -> Option<Form> {
    let (text, found) = lifted(text)?;
    let forms: Vec<Form> = found.iter().map(|(c, t)| atom(*c, t)).collect::<Option<_>>()?;
    let e = crate::parser::parse(&text).ok()?;
    linear(&e, &|n| n.strip_prefix("hat_q").and_then(|k| k.parse::<usize>().ok()).and_then(|k| forms.get(k.checked_sub(9000)?).cloned()))
}

/// 文 1 つの中身: 差が 0・0 以上
#[derive(Clone)]
struct Claim {
    form: Form,
    sign: Sign,
    left: Form,
    right: Form,
    swapped: bool,
}

fn entropies(text: &str, names: &mut Names) -> Option<Claim> {
    // 独立 $X\perp Y$・条件つき独立 $X\perp Y\mid Z$
    if let Some((a, b)) = text.split_once('⟂') {
        let (b, c) = b.split_once('∣').map_or((b, None), |(b, c)| (b, Some(c)));
        let (a, b) = (names.group(a)?, names.group(b)?);
        let c = c.map_or(Some(0), |c| names.group(c))?;
        let form = opened(a, Some(b), c);
        return Some(Claim { form: form.clone(), sign: Sign::Eq, left: form, right: Form::new(), swapped: false });
    }
    let (l, sign, r, swapped) = relation(text)?;
    // $X=Y$: 互いに決まる
    let (x, y) = (l.replace(' ', ""), r.replace(' ', ""));
    if sign == Sign::Eq && capital(&x) && capital(&y) && x != y {
        let (a, b) = (1 << names.variable(&x)?, 1 << names.variable(&y)?);
        let form = add(&opened(a, None, b), &opened(b, None, a), &Rat::ONE);
        return Some(Claim { form: form.clone(), sign: Sign::Eq, left: form, right: Form::new(), swapped: false });
    }
    // $Y=f(X)$
    if sign == Sign::Eq && capital(&l.replace(' ', "")) && r.contains('(') && lifted(&r)?.1.is_empty() {
        let (y, by) = (names.variable(&l)?, { let k = names.variable(&r)?; names.images.iter().find(|x| x.0 == k)?.1 });
        let form = opened(1 << y, None, by);
        // $f(X)$ と $Y$ は同じ変数
        let k = names.variable(&r)?;
        names.images.push((k, 1 << y));
        return Some(Claim { form: form.clone(), sign: Sign::Eq, left: form, right: Form::new(), swapped: false });
    }
    let mut atom = |c: char, t: &str| -> Option<Form> {
        let (t, given) = match split(t, |c| c == '∣').as_slice() {
            [t] => (t.trim().to_string(), 0),
            [t, g] => (t.trim().to_string(), names.group(g.trim_start_matches('∣'))?),
            _ => return None,
        };
        let parts = split(&t, |c| c == ';');
        match (c, parts.as_slice()) {
            ('H', [a]) => Some(opened(names.group(a)?, None, given)),
            ('I', [a, b]) => Some(opened(names.group(a)?, Some(names.group(b.trim_start_matches(';'))?), given)),
            _ => None,
        }
    };
    let (left, right) = (expression(&l, &mut atom)?, expression(&r, &mut atom)?);
    Some(Claim { form: add(&left, &right, &-Rat::ONE), sign, left, right, swapped })
}

/// `goal` を、`ge` の 0 以上の倍と `eq` の倍の和で書けるか（単体法の第 1 段。Bland の規則なので止まる）
fn reach(goal: &Form, ge: &[Form], eq: &[Form]) -> bool {
    let mut keys: Vec<&String> = goal.keys().chain(ge.iter().chain(eq).flat_map(|f| f.keys())).collect();
    keys.sort();
    keys.dedup();
    let mut columns: Vec<Form> = ge.to_vec();
    for f in eq {
        columns.push(f.clone());
        columns.push(add(&Form::new(), f, &-Rat::ONE));
    }
    let zero = Rat::ZERO;
    let n = columns.len();
    // 行ごとに、係数と右辺。右辺は 0 以上にそろえる
    let mut table: Vec<Vec<Rat>> = keys
        .iter()
        .map(|k| {
            let b = goal.get(*k).cloned().unwrap_or(Rat::ZERO);
            let flip = b < zero;
            let set = |v: Rat| if flip { -v } else { v };
            columns.iter().map(|c| set(c.get(*k).cloned().unwrap_or(Rat::ZERO))).chain([set(b.clone())]).collect()
        })
        .collect();
    let mut basis: Vec<usize> = (0..table.len()).map(|i| n + i).collect();
    loop {
        // 人工の変数の和を減らす列（番号の小さいものから）
        let gain = |j: usize, table: &[Vec<Rat>]| -> Rat { table.iter().zip(&basis).filter(|(_, b)| **b >= n).fold(Rat::ZERO, |s, (row, _)| s + row[j].clone()) };
        let Some(j) = (0..n).find(|j| gain(*j, &table) > zero) else { break };
        let mut best: Option<(Rat, usize)> = None;
        for (i, row) in table.iter().enumerate().filter(|(_, row)| row[j] > zero) {
            let ratio = row[n].clone() / row[j].clone();
            let better = best.as_ref().is_none_or(|(r, k)| ratio < *r || ratio == *r && basis[i] < basis[*k]);
            if better {
                best = Some((ratio, i));
            }
        }
        let Some((_, i)) = best else { break };
        let p = table[i][j].clone();
        table[i].iter_mut().for_each(|v| *v = v.clone() / p.clone());
        let pivot = table[i].clone();
        for (_, row) in table.iter_mut().enumerate().filter(|(k, _)| *k != i) {
            let by = row[j].clone();
            if by != zero {
                row.iter_mut().zip(&pivot).for_each(|(v, p)| *v = v.clone() - by.clone() * p.clone());
            }
        }
        basis[i] = j;
    }
    table.iter().zip(&basis).all(|(row, b)| *b < n || row[n] == zero)
}

/// いつも 0 以上の量の全部（$n$ 個の変数の、これより多くは要らない組）
fn elemental(n: usize) -> Vec<Form> {
    let all = (1u32 << n) - 1;
    let mut out: Vec<Form> = (0..n).map(|i| opened(1 << i, None, all & !(1 << i))).collect();
    for i in 0..n {
        for j in i + 1..n {
            let pair = 1 << i | 1 << j;
            out.extend((0..=all).filter(|s| s & pair == 0).map(|s| opened(1 << i, Some(1 << j), s)));
        }
    }
    out.retain(|f| !f.is_empty());
    out
}

fn value(f: &Form, at: &dyn Fn(&str) -> Rat) -> Rat {
    f.iter().fold(Rat::ZERO, |s, (k, c)| s + c.clone() * if k == CONST { Rat::ONE } else { at(k) })
}

/// 変数ごとの、硬貨の選び方 `v[k]`（0 なら定数）での、組のエントロピー（ビット）
fn rank(v: &[u32], mask: u32) -> Rat {
    let mut rows: Vec<u32> = Vec::new();
    for (k, x) in v.iter().enumerate() {
        if mask >> k & 1 == 1 {
            let mut x = *x;
            for r in &rows {
                x = x.min(x ^ r);
            }
            if x != 0 {
                rows.push(x);
                rows.sort_unstable_by(|a, b| b.cmp(a));
            }
        }
    }
    Rat::from(rows.len() as i64)
}

fn holds(c: &Claim, v: &Rat) -> bool {
    match c.sign {
        Sign::Eq => *v == Rat::ZERO,
        Sign::Ge => *v >= Rat::ZERO,
        Sign::Gt => *v > Rat::ZERO,
    }
}

/// 条件の下の主張 1 つ。真・偽（反例の文）・分からない
fn decided(given: &[Claim], claim: &Claim, names: &Names) -> Result<bool, Option<String>> {
    let n = names.vars.len();
    let mut ge = elemental(n);
    let mut eq: Vec<Form> = names.images.iter().map(|(k, by)| opened(1 << k, None, *by)).filter(|f| !f.is_empty()).collect();
    for g in given {
        match g.sign {
            Sign::Eq => eq.push(g.form.clone()),
            _ => ge.push(g.form.clone()),
        }
    }
    // 定数の項 1 は正
    ge.push(one(CONST));
    let proved = match claim.sign {
        Sign::Ge => reach(&claim.form, &ge, &eq),
        Sign::Gt => reach(&add(&claim.form, &one(CONST), &-(Rat::ONE / Rat::from(1_000_000i64))), &ge, &eq),
        Sign::Eq => reach(&claim.form, &ge, &eq) && reach(&add(&Form::new(), &claim.form, &-Rat::ONE), &ge, &eq),
    };
    if proved {
        return Ok(true);
    }
    // 反例: 硬貨 3 枚（変数が多ければ 2 枚）までの排他的論理和
    let bits = if n <= 4 { 3 } else { 2 };
    let sides = 1u64 << bits;
    let total = sides.pow(n as u32);
    for code in 0..total {
        let v: Vec<u32> = (0..n).map(|k| (code / sides.pow(k as u32) % sides) as u32).collect();
        let mut seen: BTreeMap<String, Rat> = BTreeMap::new();
        for mask in 1..1u32 << n {
            seen.insert(format!("h{mask}"), rank(&v, mask));
        }
        let at = |k: &str| seen.get(k).cloned().unwrap_or(Rat::ZERO);
        if eq.iter().any(|f| value(f, &at) != Rat::ZERO) || given.iter().any(|g| !holds(g, &value(&g.form, &at))) || holds(claim, &value(&claim.form, &at)) {
            continue;
        }
        let coin = |x: u32| -> String {
            let set: Vec<String> = (0..bits).filter(|b| x >> b & 1 == 1).map(|b| format!("B{}", ['₁', '₂', '₃'][b as usize])).collect();
            if set.is_empty() { "定数".into() } else { set.join("⊕") }
        };
        let with: Vec<String> = (0..n).map(|k| format!("{} = {}", names.shown(k), coin(v[k]))).collect();
        let used = (0..bits).filter(|b| v.iter().any(|x| x >> b & 1 == 1)).count();
        let (mut l, mut r) = (value(&claim.left, &at), value(&claim.right, &at));
        if claim.swapped {
            std::mem::swap(&mut l, &mut r);
        }
        let coins = match used {
            0 => String::new(),
            1 => "（B₁ は 0 と 1 を半々で取る）".into(),
            _ => "（B₁, B₂, … は 0 と 1 を半々で取り、互いに独立）".into(),
        };
        return Err(Some(format!("{}{coins} のとき、左辺 {l} ビット・右辺 {r} ビット", with.join("、"))));
    }
    Err(None)
}

/// 分布の名前ごとの $\sum p\log q$
fn divergence(text: &str, dists: &mut Vec<String>) -> Option<Claim> {
    // $P=Q$
    let name = |t: &str| -> Option<String> {
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        (matches!(t.as_str(), "P" | "Q" | "R" | "S" | "p" | "q" | "r" | "s" | "U" | "u")).then_some(t)
    };
    let (l, sign, r, swapped) = relation(text)?;
    let mut atom = |c: char, t: &str| -> Option<Form> {
        let parts = split(t, |c| matches!(c, '∥' | ','));
        let parts: Vec<&str> = parts.iter().map(|p| p.trim().trim_start_matches(['∥', ',']).trim()).collect();
        let ids: Vec<String> = parts.iter().map(|p| name(p)).collect::<Option<_>>()?;
        for i in &ids {
            if !dists.contains(i) {
                dists.push(i.clone());
            }
        }
        let pair = |a: &str, b: &str| one(&format!("{a}|{b}"));
        match (c, ids.as_slice()) {
            ('D', [p, q]) if t.contains('∥') => Some(add(&pair(p, p), &pair(p, q), &-Rat::ONE)),
            ('H', [p]) => Some(add(&Form::new(), &pair(p, p), &-Rat::ONE)),
            ('H', [p, q]) => Some(add(&Form::new(), &pair(p, q), &-Rat::ONE)),
            _ => None,
        }
    };
    let (left, right) = (expression(&l, &mut atom)?, expression(&r, &mut atom)?);
    Some(Claim { form: add(&left, &right, &-Rat::ONE), sign, left, right, swapped })
}

fn compared(claim: &Claim, dists: &[String]) -> Result<bool, Option<String>> {
    let pair = |a: &str, b: &str| one(&format!("{a}|{b}"));
    let mut ge = vec![one(CONST)];
    for a in dists {
        for b in dists {
            ge.push(add(&Form::new(), &pair(a, b), &-Rat::ONE));
            if a != b {
                ge.push(add(&pair(a, a), &pair(a, b), &-Rat::ONE));
            }
        }
    }
    let proved = match claim.sign {
        Sign::Ge => reach(&claim.form, &ge, &[]),
        Sign::Gt => false,
        Sign::Eq => claim.form.is_empty(),
    };
    if proved {
        return Ok(true);
    }
    if dists.len() > 3 {
        return Err(None);
    }
    // 分布がどれも等しいとき、$D(P\|Q)>0$ の両辺は等しい
    if claim.sign == Sign::Gt {
        let mut all = Form::new();
        for (k, c) in &claim.form {
            all = add(&all, &one(if k.contains('|') { "same" } else { k }), c);
        }
        if all.is_empty() {
            return Err(Some(format!("{} のとき、両辺は等しくなります", dists.join(" = "))));
        }
    }
    // 反例: 2 点の上の分布 (k/8, 1−k/8)
    let tops = [4i32, 1, 2, 6, 7];
    let total = tops.len().pow(dists.len() as u32);
    for code in 0..total {
        let pick: Vec<f64> = (0..dists.len()).map(|k| f64::from(tops[code / tops.len().pow(k as u32) % tops.len()]) / 8.0).collect();
        let of = |f: &Form| -> f64 {
            f.iter()
                .map(|(k, c)| {
                    let c = c.to_f64().value();
                    let Some((a, b)) = k.split_once('|') else { return c };
                    let p = |n: &str| dists.iter().position(|d| d == n).map_or(0.5, |i| pick[i]);
                    let (a, b) = (p(a), p(b));
                    c * (a * b.log2() + (1.0 - a) * (1.0 - b).log2())
                })
                .sum()
        };
        let d = of(&claim.form);
        // 丸めの誤差（1e-13 ほど）よりずっと大きい差だけ
        let broken = match claim.sign {
            Sign::Eq => d.abs() > 1e-3,
            Sign::Ge => d < -1e-3,
            Sign::Gt => d < -1e-3 || claim.form.is_empty(),
        };
        if broken {
            let with: Vec<String> = dists.iter().zip(&pick).map(|(n, p)| format!("{n} = ({}, {})", p, 1.0 - p)).collect();
            let (mut l, mut r) = (of(&claim.left), of(&claim.right));
            if claim.swapped {
                std::mem::swap(&mut l, &mut r);
            }
            return Err(Some(format!("{} のとき、左辺 {:.3}…・右辺 {:.3}…（ビット）", with.join("、"), l, r)));
        }
    }
    Err(None)
}

/// 行の中に `H(…)`・`I(…;…)`・`D(…∥…)` があるか（読む前に早く分ける）
fn about(t: &str) -> bool {
    let s = t.replace(' ', "");
    (s.contains("H(") || s.contains("I(") && s.contains(';') || s.contains('∥')) && !s.contains(['@', '⦃', '⟦', '[', '∀', '∃', '…', '\''])
}

/// 一覧に、名前 `n` を決める行があるか
fn told(sheet: &Sheet, t: &str, n: &str) -> bool {
    sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.others.iter().filter(|l| l.trim() != t).any(|l| {
        let l = l.trim_start();
        // $H(X)=0$・$H(X\mid Y)=0$ と $X=Y$ は条件で、名前を決める行ではない
        if entropies(l, &mut Names::default()).is_some() {
            return false;
        }
        l.strip_prefix(n).map(str::trim_start).is_some_and(|r| r.starts_with('=') || r.starts_with('(') && crate::parser::definition_head(l).is_some() || r.starts_with([':', '∈', '∼']))
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    // `stated` が条件として読めた行
    let known = |l: &str| entropies(l, &mut Names::default()).is_some();
    Ok(listed(t, sheet, notes).or_else(|| guarded(stated(t, sheet, notes), t, sheet, &known)))
}

/// 確率を並べた分布 $p=(\frac12,\frac14,\frac14)$ の、$H(p)$・$D(p\|q)$ を和に（底は 2）
fn listed(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains('∥') && !t.contains("H(") && !t.contains("H (") || ["H", "D"].iter().any(|n| told(sheet, t, n)) {
        return None;
    }
    // 行 p=[…]・p=(…)・p=⦃x∣x∈([a,b])⦄（数 2 つの角括弧）の中身
    let values = |n: &str| -> Option<Vec<String>> {
        let row = sheet.others.iter().map(|l| l.trim()).find_map(|l| l.strip_prefix(n).map(str::trim_start)?.strip_prefix('='))?.trim();
        let row = row.strip_prefix("⦃x∣x∈(").and_then(|r| r.strip_suffix(")⦄")).unwrap_or(row);
        let inner = (row.starts_with(['(', '[']) && matching(row) == Some(row.len() - 1)).then(|| &row[1..row.len() - 1])?;
        let all: Vec<String> = split(inner, |c| c == ',').into_iter().map(String::from).collect();
        let sum: Option<f64> = all.iter().map(|a| crate::equation::eval_constant(a).ok().filter(|v| *v >= 0.0)).sum();
        (all.len() >= 2 && sum.is_some_and(|s| (s - 1.0).abs() < 1e-12)).then_some(all)
    };
    let (text, found) = lifted(t)?;
    (!found.is_empty()).then_some(())?;
    let mut out = text;
    for (k, (c, inner)) in found.iter().enumerate() {
        let parts = split(inner, |c| c == '∥');
        let zero = |a: &String| crate::equation::eval_constant(a) == Ok(0.0);
        let sum = match (c, parts.as_slice()) {
            ('H', [p]) => {
                let p = values(p)?;
                format!("(0{})", p.iter().filter(|a| !zero(a)).map(|a| format!("-({a})*@logbase(2) ({a})")).collect::<String>())
            }
            ('D', [p, q]) => {
                let (p, q) = (values(p)?, values(q)?);
                (p.len() == q.len() && !p.iter().zip(&q).any(|(a, b)| !zero(a) && zero(b))).then_some(())?;
                format!("(0{})", p.iter().zip(&q).filter(|(a, _)| !zero(a)).map(|(a, b)| format!("+({a})*@logbase(2) (({a})/({b}))")).collect::<String>())
            }
            _ => return None,
        };
        out = out.replace(&format!("{{hat_q{}}}", 9000 + k), &sum);
    }
    notes.push("log の底は 2 と読みました（単位はビット）".into());
    Some(out)
}

fn stated(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !about(t) || ["H", "I", "D"].iter().any(|n| told(sheet, t, n)) {
        return None;
    }
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    // $A,\ B\Rightarrow C$・$A\Leftrightarrow B$
    let arrows = crate::views::set_of_sets::outside(t, |c| matches!(c, '⇒' | '⇔'));
    let (givens, claims, both) = match arrows.as_slice() {
        [] => (Vec::new(), vec![t], false),
        [(at, c)] => {
            let (l, r) = (t[..*at].trim(), t[at + c.len_utf8()..].trim());
            (vec![l], vec![r], *c == '⇔')
        }
        _ => return None,
    };
    if t.contains(['∨', '¬']) {
        return None;
    }

    // 分布どうし
    if t.contains('∥') {
        let mut dists = Vec::new();
        if both {
            // $D(P\|Q)=0\Leftrightarrow P=Q$
            let squeezed: String = t.chars().filter(|c| !c.is_whitespace()).collect();
            let (l, r) = squeezed.split_once('⇔')?;
            let (zero, same) = if l.contains('∥') { (l, r) } else { (r, l) };
            let c = divergence(zero, &mut dists)?;
            let [p, q] = dists.as_slice() else { return None };
            let plain = c.sign == Sign::Eq && c.form == add(&one(&format!("{p}|{p}")), &one(&format!("{p}|{q}")), &-Rat::ONE);
            (plain && (same == format!("{p}={q}") || same == format!("{q}={p}"))).then_some(())?;
            notes.push("P・Q は、同じ有限集合の上のどの確率分布でもと読みました".into());
            return done("成り立つ（真）。D ≥ 0 で、等号は 2 つの分布が等しいときだけです（log が狭義に凹だから）".into());
        }
        if !givens.is_empty() {
            // $P\ne Q\Rightarrow D(P\|Q)>0$
            let c = divergence(claims[0], &mut dists)?;
            let [p, q] = dists.as_slice() else { return None };
            let given: String = givens.concat().chars().filter(|c| !c.is_whitespace()).collect();
            let plain = c.sign == Sign::Gt && c.form == add(&one(&format!("{p}|{p}")), &one(&format!("{p}|{q}")), &-Rat::ONE);
            (plain && (given == format!("{p}≠{q}") || given == format!("{q}≠{p}"))).then_some(())?;
            notes.push("P・Q は、同じ有限集合の上のどの確率分布でもと読みました".into());
            return done("成り立つ（真）。D ≥ 0 で、等号は 2 つの分布が等しいときだけです（log が狭義に凹だから）".into());
        }
        let c = divergence(t, &mut dists)?;
        if dists.iter().any(|d| told(sheet, t, d)) {
            return None;
        }
        // $D(P\|Q)=0$・$D(P\|Q)=1$ は条件
        if c.sign == Sign::Eq && !c.form.is_empty() && (c.left.keys().all(|k| k == CONST) || c.right.keys().all(|k| k == CONST)) {
            return None;
        }
        notes.push("分布は、同じ有限集合の上のどの確率分布でもと読みました（D(P‖Q) は、Q の確率が 0 の所で P も 0 とします）".into());
        return match compared(&c, &dists) {
            Ok(_) => done(format!("成り立つ（真）。どの分布 {} でも", dists.join("、"))),
            Err(Some(why)) => done(format!("成り立たない（偽）。反例: {why}")),
            Err(None) => done(UNSURE.into()),
        };
    }

    // 確率変数
    let mut names = Names::default();
    let list = |text: &str, names: &mut Names| -> Option<Vec<Claim>> { split(text, |c| c == '∧').iter().flat_map(|p| conjuncts(p)).flat_map(|p| corners(&p)).map(|p| entropies(&p, names)).collect() };
    let claim = list(claims[0], &mut names)?;
    let mut given: Vec<Claim> = Vec::new();
    for g in &givens {
        given.extend(list(g, &mut names)?);
    }
    if names.vars.iter().any(|v| told(sheet, t, v) && !sheet.others.iter().any(|l| l.trim() != t && image_row(l, v))) {
        return None;
    }
    let own = given.len();
    // 上の行の条件 $X\perp Y$・$Y=f(X)$・$I(X;Y)=0$
    let mut used = Vec::new();
    for l in sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t) {
        let twin = l.split_once('=').is_some_and(|(a, b)| capital(&a.replace(' ', "")) && capital(&b.replace(' ', "")));
        let fits = twin || l.contains('⟂') || about(l) || names.vars.iter().any(|v| image_row(l, v));
        if !fits || l.contains(['⇒', '⇔']) {
            continue;
        }
        let mut more = Names { vars: names.vars.clone(), images: names.images.clone(), exact: names.exact };
        if let Some(c) = entropies(l, &mut more) {
            // 変数の増えない条件だけ（$Y=f(X)$ の $f(X)$ は増える）
            let grown = more.vars.iter().filter(|v| capital(v)).count() > names.vars.iter().filter(|v| capital(v)).count();
            if !grown {
                names = more;
                used.extend(l.split('=').next().and_then(crate::views::set_of_sets::name_of));
                given.push(c);
            }
        }
    }
    if names.vars.len() > 5 {
        return None;
    }
    let constant = |c: &Claim| c.sign == Sign::Eq && !c.form.is_empty() && (c.left.keys().all(|k| k == CONST) || c.right.keys().all(|k| k == CONST));
    // $I(X;Y)=0$・$H(X)=1$ だけの行は条件。ただし、条件から決まるものは答える
    // $H(X)=H(Y)$ のように、両辺に同じ変数の無い等式も
    let masks = |f: &Form| f.keys().filter_map(|k| k.strip_prefix('h')?.parse::<u32>().ok()).fold(0, |s, m| s | m);
    let apart = |c: &Claim| c.sign == Sign::Eq && masks(&c.left) & masks(&c.right) == 0;
    // $H(X)\le2$ のような、0 でない数との比べも
    let bounded = |c: &Claim| c.form.contains_key(CONST);
    let open = arrows.is_empty() && claim.iter().any(|c| constant(c) || bounded(c) || names.images.is_empty() && apart(c));
    let run = |given: &[Claim], claim: &[Claim]| -> Result<bool, Option<String>> {
        for c in claim {
            decided(given, c, &names)?;
        }
        Ok(true)
    };
    let mut result = run(&given, &claim);
    if both && result.is_ok() {
        let extra = given.iter().skip(own).cloned();
        let back: Vec<Claim> = claim.iter().cloned().chain(extra).collect();
        result = run(&back, &given[..own]);
    }
    if open && result.is_err() {
        // $I(X;Y)=0$ だけの行は条件。上に条件の行があって反例があれば、偽
        if given.is_empty() {
            return done("条件（下の行の情報量の公式が使います）".into());
        }
    }
    let shown: Vec<String> = (0..names.vars.len()).filter(|k| capital(&names.vars[*k])).map(|k| names.shown(k)).collect();
    notes.push(format!("{} は、有限個の値を取るどの確率変数でもと読みました{}", shown.join("・"), if given.len() > own { "（上の行を条件にしました）" } else { "" }));
    let out = match result {
        Ok(_) => done(format!("成り立つ（真）。{}、どの確率変数 {} でも（同時エントロピーの式に開いて確かめました）", if given.is_empty() { "独立でなくても" } else { "条件を満たす" }, shown.join("、"))),
        Err(Some(why)) if !names.exact => done(format!("成り立たない（偽）。反例: {why}")),
        Err(_) => done(UNSURE.into()),
    };
    if let Some(o) = &out {
        depends(o, used);
    }
    out
}

/// 条件の並び $X\perp Y,\ Y=f(X)$ のカンマ。$H(X,Y)$ の中と、$X,Y\perp Z$ の組のカンマは分けない
fn conjuncts(t: &str) -> Vec<String> {
    let parts = split(t, |c| c == ',');
    if parts.len() > 1 && parts.iter().all(|p| p.contains(['=', '<', '>', '≤', '≥', '⟂'])) {
        return parts.iter().map(|p| p.trim_start_matches(',').trim().to_string()).collect();
    }
    vec![t.trim().to_string()]
}

/// $H(X,Y)\ge\max(H(X),H(Y))$・$I(X;Y)\le\min(H(X),H(Y))$ は、中身ごとの不等式
fn corners(t: &str) -> Vec<String> {
    for (word, sign, other) in [("max", ">=", "<="), ("min", "<=", ">=")] {
        for (at, s, flip) in [(t.find(sign), sign, false), (t.find(other), other, true)] {
            let Some(at) = at else { continue };
            let (l, r) = (t[..at].trim(), t[at + 2..].trim());
            let (whole, one) = if flip { (r, l) } else { (l, r) };
            let Some(inner) = one.strip_prefix(word).map(str::trim_start).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) else { continue };
            return split(&inner[1..inner.len() - 1], |c| c == ',').into_iter().map(|p| if flip { format!("{p}{s}{whole}") } else { format!("{whole}{s}{p}") }).collect();
        }
    }
    vec![t.to_string()]
}

/// 行が $Y=f(X)$（中身を決めていない関数）の形で、左辺が `v` か
fn image_row(l: &str, v: &str) -> bool {
    let s: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(rest) = s.strip_prefix(v).and_then(|r| r.strip_prefix('=')) else { return false };
    let Some((f, inner)) = rest.split_once('(') else { return false };
    f.len() == 1 && f.starts_with(|c: char| c.is_ascii_lowercase()) && !crate::expand::is_defined(f) && inner.strip_suffix(')').is_some_and(|i| i.split(',').all(capital))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_simplex_method_finds_the_sum() {
        let d = opened(1, None, 0);
        // H(X) = H(X|Y) + I(X;Y)
        assert!(reach(&d, &elemental(2), &[]));
        assert!(!reach(&add(&Form::new(), &d, &-Rat::ONE), &elemental(2), &[]));
    }

    #[test]
    fn coins() {
        assert_eq!(rank(&[1, 2, 3], 7), Rat::from(2));
        assert_eq!(rank(&[1, 1, 0], 7), Rat::from(1));
    }
}
