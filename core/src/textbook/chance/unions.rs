//! 番号の付いた $n$ 個の事象・確率変数の公式: $P\left(\bigcup_{i=1}^nA_i\right)\le\sum_{i=1}^nP(A_i)$・$V\left[\sum_{i=1}^nX_i\right]=\sum_i\sum_j\operatorname{Cov}(X_i,X_j)$。
//!
//! - 事象: 起こる個数を $K$ とすると、$P(\bigcup A_i)=P(K\ge1)$・$P(\bigcap A_i)=P(K=n)$・$\sum P(A_i)=E[K]$。1 次の等式・不等式は、
//!   $K=0$・$1\le K\le n-1$（1 次式なので両端）・$K=n$ の全部で成り立つこと（[`events`]）
//! - 確率変数: 平均の線形性で、番号の和を外へ出した形にそろえる（[`variables`]）
//! - 正しくない式は、$n=2,3$ を書き並べた行の反例から

use std::collections::BTreeMap;

use super::poly::{Frac, Key, Poly};
use super::tree::{index, random, Head, Tree};
use super::{relation, value, Sign, Told, UNSURE};
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, matching, split};

/// 番号の動く記号 `@sum(i,1,n)`・`@bigcap(i; 1<=i<=n)` の、番号・上の端・後ろの始まり
fn moving(rest: &str) -> Option<(&str, String, String, usize)> {
    let word = ["@sum", "@prod", "@bigcup", "@bigcap"].into_iter().find(|w| rest.starts_with(w) && rest[w.len()..].starts_with('('))?;
    let end = matching(&rest[word.len()..])? + word.len();
    let inner = &rest[word.len() + 1..end];
    let (i, n) = if let [i, one, n] = split(inner, |c| c == ',').as_slice() {
        (*one == "1").then(|| (i.to_string(), n.to_string()))?
    } else {
        let (i, range) = inner.split_once(';')?;
        let i = i.trim();
        let n = range.replace(' ', "").strip_prefix(&format!("1<={i}<="))?.to_string();
        (i.to_string(), n)
    };
    let letter = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase());
    (letter(&i) && letter(&n)).then_some((word, i, n, end + 1))
}

/// 番号の記号の中身の終わり: 次の、括弧の外の `=`・`+`・`-`・不等号か、囲む括弧の終わり
fn body_end(rest: &str) -> usize {
    let mut depth = 0i32;
    for (k, c) in rest.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => return k,
            ')' | ']' | '}' => depth -= 1,
            '=' | '+' | '-' | '<' | '>' | '≤' | '≥' | ',' | '∣' if depth == 0 => return k,
            _ => {}
        }
    }
    rest.len()
}

/// 番号 `_(i)` を数に
fn numbered(text: &str, i: &str, k: usize) -> String {
    text.replace(&format!("_({i})"), &format!("_{k}"))
}

/// n 個を書き並べた文
fn listed(text: &str, count: &str, n: usize) -> Option<String> {
    let (mut out, mut at) = (String::new(), 0);
    while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with('@') {
            if let Some((word, i, top, open)) = moving(rest) {
                (top == count).then_some(())?;
                let end = open + body_end(&rest[open..]);
                let body = listed(&rest[open..end], count, n)?;
                let parts: Vec<String> = (1..=n).map(|k| numbered(&body, &i, k)).collect();
                out += &match word {
                    "@sum" => format!("({})", parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("+")),
                    "@prod" => format!("({})", parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("*")),
                    "@bigcup" => parts.join("∪"),
                    _ => parts.join("∩"),
                };
                at += end;
                continue;
            }
        }
        let c = rest.chars().next()?;
        // 個数の文字そのもの
        if count.starts_with(c) && !out.ends_with(|c: char| c.is_ascii_alphabetic() || c == '@' || c == '_') && !rest[1..].starts_with(|c: char| c.is_ascii_lowercase()) && !["Cr", "Pr"].iter().any(|w| rest[1..].starts_with(w)) {
            out += &format!("({n})");
        } else {
            out.push(c);
        }
        at += c.len_utf8();
    }
    Some(out)
}

pub(super) fn read(line: &str, whole: &str, sheet: &Sheet) -> Told {
    let at = ["@sum(", "@prod(", "@bigcup(", "@bigcap("].iter().filter_map(|w| line.find(w)).min()?;
    let (_, _, count, _) = moving(&line[at..])?;
    if sheet.params.contains_key(&count) || crate::expand::is_defined(&count) || line.contains(['⇒', '∼', '∧', ';', '∣']) && !line.contains("@big") || sheet.others.iter().any(|l| l.contains('∼')) {
        return None;
    }
    // 番号の付いた小文字（データ・値）は別の話
    if line.match_indices("_(").any(|(k, _)| line[..k].ends_with(|c: char| c.is_ascii_lowercase())) {
        return None;
    }
    let (left, sign, right, _) = relation(bare(line))?;
    if !["E[", "V[", "P(", "{Cov}", "{Var}", "@mean", "@var"].iter().any(|w| line.contains(w)) {
        return None;
    }
    // 事象・確率変数の名前は、番号付きだけ
    let chance = line.contains("P(");
    if let Some(why) = if chance { events(&left, sign, &right, &count) } else { variables(&left, sign, &right, &count, &same_mean(sheet)) } {
        let who = if chance { "どの事象でも" } else { "平均・分散のある、どの確率変数でも" };
        let who = if same_mean(sheet).is_empty() || chance { who.to_string() } else { format!("{who}（条件 {} のもとで）", same_mean(sheet).iter().map(|(x, m)| format!("E[{x}ᵢ] = {}", crate::expand::screen_name(m))).collect::<Vec<_>>().join("、")) };
        return Some((format!("成り立つ（真）。どの個数 {count} の、{who}（{why}）"), Vec::new()));
    }
    // 平均を与えた行があれば、書き並べた反例は条件に合わないかもしれない
    if sheet.others.iter().any(|l| l.trim() != whole && (l.contains("E[") || l.contains("V["))) {
        return Some((UNSURE.to_string(), Vec::new()));
    }
    for n in [2, 3] {
        let text = listed(line, &count, n)?;
        let told = super::events::read(&text, whole, sheet).or_else(|| super::claims::read(&text, whole, sheet))?;
        if told.0.starts_with("成り立たない（偽）") {
            return Some((told.0.replacen("反例: ", &format!("反例: {count} = {n}、"), 1), told.1));
        }
        if !told.0.starts_with("成り立つ（真）") {
            break;
        }
    }
    Some((UNSURE.to_string(), Vec::new()))
}

/// 事象の名前の中身が `A_(i)` か、その余事象か
fn member(text: &str, i: &str) -> Option<(String, bool)> {
    let t = bare(text).replace(' ', "");
    let (t, other) = ["^(c)", "^c"].iter().find_map(|c| t.strip_suffix(c)).map_or((t.clone(), false), |s| (s.to_string(), true));
    let t = bare(&t).to_string();
    let (t, other) = match t.strip_prefix("conj(").and_then(|r| r.strip_suffix(')')) {
        Some(inner) => (inner.to_string(), !other),
        None => (t, other),
    };
    let name = t.strip_suffix(&format!("_({i})"))?;
    (name.len() == 1 && name.starts_with(|c: char| c.is_ascii_uppercase())).then(|| (name.to_string(), other))
}

/// 事象の式を、個数 K の関数の文字に
fn events(left: &str, sign: Sign, right: &str, count: &str) -> Option<&'static str> {
    let mut family: Option<String> = None;
    let mut same = |n: String| family.get_or_insert_with(|| n.clone()) == &n;
    // 文字: some = 1{K≥1}、all = 1{K=n}、many = K
    let mut side = |t: &str| -> Option<Frac> {
        let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
        while at < t.len() {
            let rest = &t[at..];
            if let Some((word, i, _, open)) = moving(rest).filter(|m| m.0 == "@sum") {
                let _ = word;
                let end = open + body_end(&rest[open..]);
                let inner = bare(&rest[open..end]).strip_prefix('P')?.trim().strip_prefix('(')?.strip_suffix(')')?;
                let (name, other) = member(inner, &i)?;
                same(name).then_some(())?;
                let many = Poly::var("many");
                found.push(Frac::of(if other { Poly::var(count).sub(&many) } else { many }));
                out += &format!(" {} ", super::placeholder(found.len() - 1));
                at += end;
                continue;
            }
            if rest.starts_with("P(") {
                let end = matching(&rest[1..])? + 1;
                // 外の余事象
                let mut inner = bare(&rest[2..end]).to_string();
                let mut turned = false;
                while let Some(s) = ["^(c)", "^c"].iter().find_map(|c| inner.trim_end().strip_suffix(c)).filter(|s| s.trim_end().ends_with(')') && s.trim_start().starts_with('(')) {
                    turned = !turned;
                    inner = bare(s).to_string();
                }
                let (word, i, _, open) = moving(&inner)?;
                let (name, other) = member(&inner[open..], &i)?;
                same(name).then_some(())?;
                let one = Poly::num(Rat::ONE);
                let (some, all) = (Poly::var("some"), Poly::var("all"));
                // 余事象の和は、全部起こることの余り
                let p = match (word, other) {
                    ("@bigcup", false) => some,
                    ("@bigcup", true) => one.sub(&all),
                    ("@bigcap", false) => all,
                    ("@bigcap", true) => one.sub(&some),
                    _ => return None,
                };
                found.push(Frac::of(if turned { Poly::num(Rat::ONE).sub(&p) } else { p }));
                out += &format!(" {} ", super::placeholder(found.len() - 1));
                at += end + 1;
                continue;
            }
            let c = rest.chars().next()?;
            out.push(c);
            at += c.len_utf8();
        }
        value(&out, &found, &|n| (n == count).then(|| Frac::of(Poly::var(n))))
    };
    let gap = side(right)?.sub(&side(left)?)?;
    (gap.1.letters().is_empty() && sign != Sign::Lt).then_some(())?;
    let scale = gap.1.eval(&|_| None)?;
    let gap = gap.0.scale(&(Rat::ONE / scale));
    // 1 次式だけ
    if gap.0.keys().any(|k| k.iter().filter(|(n, _)| *n != count).map(|(_, e)| *e).sum::<u32>() > 1) {
        return None;
    }
    let num = |v: i64| Poly::num(Rat::from(v));
    // K の値と n ≥ 下の端
    let n = Poly::var(count);
    let at = |some: i64, all: i64, many: Poly| gap.put(&|m| match m { "some" => Some(num(some)), "all" => Some(num(all)), "many" => Some(many.clone()), _ => None });
    // K=0（n≥1）・K=n（n≥1）・K=1 と K=n−1（n≥2）
    let cases = [(at(0, 0, num(0))?, 1), (at(1, 1, n.clone())?, 1), (at(1, 0, num(1))?, 2), (at(1, 0, n.sub(&num(1)))?, 2)];
    let holds = cases.iter().all(|(p, from)| match sign {
        Sign::Eq => p.is_zero(),
        // n = m + 下の端 として、係数がどれも 0 以上
        _ => p.put(&|m| (m == count).then(|| Poly::var("m").add(&num(*from)))).is_some_and(|p| p.0.values().all(|c| *c >= Rat::ZERO)),
    });
    holds.then_some("起こる事象の個数ごとに比べました")
}

/// 番号の和を外へ出した形: 番号の付いた確率変数の積の平均の、番号の和
fn variables(left: &str, sign: Sign, right: &str, count: &str, means: &[(String, String)]) -> Option<&'static str> {
    (sign == Sign::Eq).then_some(())?;
    let (mut a, mut b) = (Tree::default(), Tree::default());
    let (l, r) = (a.side(left)?, b.side(right)?);
    (!a.nodes.is_empty() || !b.nodes.is_empty()).then_some(())?;
    let f = Sums { tree: &a, count, means }.value(&l, &[])?;
    let g = Sums { tree: &b, count, means }.value(&r, &[])?;
    (f.same(&g)?).then_some("平均の線形性で、番号の和を外へ出して比べました")
}

/// 多項式の文字: 番号付きの確率変数 `X@i`・番号の付いた平均の積 `⟨X@i·X@j⟩`・和 `Σ…`
struct Sums<'a> {
    tree: &'a Tree,
    count: &'a str,
    /// どの番号でも同じ平均 $E[X_i]=\mu$
    means: &'a [(String, String)],
}

/// 条件の行 `E[X_(i)]=mu`
fn same_mean(sheet: &Sheet) -> Vec<(String, String)> {
    sheet
        .others
        .iter()
        .filter_map(|l| {
            let (a, b) = l.split_once('=')?;
            let a = a.replace(' ', "");
            let (x, i) = a.strip_prefix("E[")?.strip_suffix(")]")?.split_once("_(")?;
            let m = crate::views::set_of_sets::name_of(b)?;
            (random(x) && i.len() == 1 && !random(&m)).then(|| (x.to_string(), m))
        })
        .collect()
}

fn single(name: String) -> Poly {
    Poly::var(&name)
}

impl Sums<'_> {
    /// `open` は、外の和の番号
    fn value(&self, e: &Expr, open: &[String]) -> Option<Frac> {
        let go = |e: &Expr| self.value(e, open);
        Some(match e {
            Expr::Num(_) => super::poly::read(e, &|_| None)?,
            Expr::Neg(a) => go(a)?.neg(),
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(2.0) => {
                    // 2 乗は、番号を付け替えた積
                    let p = go(a)?;
                    Frac(self.product(&p.0, &p.0)?, p.1.mul(&p.1)?)
                }
                _ => return None,
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a.add(&b)?,
                    BinOp::Sub => a.sub(&b)?,
                    BinOp::Mul => Frac(self.product(&a.0, &b.0)?, a.1.mul(&b.1)?),
                    BinOp::Div if b.letters().iter().all(|n| n.len() == 1) => a.div(&b)?,
                    _ => return None,
                }
            }
            Expr::Index { name, index } if random(name) => {
                let Expr::Var(i) = &**index else { return None };
                open.contains(i).then(|| Frac::of(single(format!("{name}@{i}"))))?
            }
            Expr::Binder { op, var, args, body } if op == "sum" => {
                if !matches!(args.as_slice(), [Expr::Num(a), Expr::Var(n)] if *a == 1.0 && n == self.count) || open.contains(var) {
                    return None;
                }
                let inner: Vec<String> = open.iter().cloned().chain([var.clone()]).collect();
                let f = self.value(body, &inner)?;
                Frac(self.total(&f.0, var)?, f.1)
            }
            Expr::Var(n) => match index(n) {
                Some(k) => {
                    let node = self.tree.nodes.get(k)?;
                    (node.given.by.is_empty() && node.given.event.is_empty()).then_some(())?;
                    // 割る数は 1 文字の数だけ
                    let parts: Vec<Frac> = node.parts.iter().map(|p| self.value(p, open).filter(|f| f.1.letters().iter().all(|n| n.len() == 1))).collect::<Option<_>>()?;
                    let cov = |a: &Frac, b: &Frac| Some(Frac(self.mean(&self.product(&a.0, &b.0)?)?.sub(&self.product(&self.mean(&a.0)?, &self.mean(&b.0)?)?), a.1.mul(&b.1)?));
                    match node.head {
                        Head::Mean => Frac(self.mean(&parts[0].0)?, parts[0].1.clone()),
                        Head::Var => cov(&parts[0], &parts[0])?,
                        Head::Cov => cov(&parts[0], &parts[1])?,
                        _ => return None,
                    }
                }
                None if !random(n) && (n.len() == 1 || self.means.iter().any(|m| m.1 == *n)) => Frac::of(Poly::var(n)),
                // 番号の付かない確率変数
                None if random(n) && n.len() == 1 => Frac::of(single(format!("{n}@0"))),
                None => return None,
            },
            _ => return None,
        })
    }

    /// 番号 `i` で足す: 番号の付いた因子だけを和の中へ
    fn total(&self, p: &Poly, i: &str) -> Option<Poly> {
        let mut out = Poly::num(Rat::ZERO);
        for (k, c) in &p.0 {
            let (inside, mut outside): (Key, Key) = k.clone().into_iter().partition(|(n, _)| uses(n, i));
            let name = if inside.is_empty() { self.count.to_string() } else { sum_name(&inside, &[i.to_string()])? };
            *outside.entry(name).or_insert(0) += 1;
            out = out.add(&Poly(BTreeMap::from([(outside, c.clone())])));
        }
        Some(out)
    }

    fn product(&self, a: &Poly, b: &Poly) -> Option<Poly> {
        a.mul(b)
    }

    /// 平均: 和の記号の番号を、確率変数の積の外へ
    fn mean(&self, p: &Poly) -> Option<Poly> {
        let mut out = Poly::num(Rat::ZERO);
        for (k, c) in &p.0 {
            let (mut moving, mut fixed) = (Key::new(), Key::new());
            let (mut indices, mut bodies) = (Vec::new(), Key::new());
            for (n, e) in k {
                if let Some((own, body)) = sum_parts(n).filter(|(_, b)| b.keys().any(|m| m.contains('@') && !m.starts_with('⟨'))) {
                    for _ in 0..*e {
                        // 番号を新しくする
                        let fresh: Vec<String> = own.iter().enumerate().map(|(j, _)| format!("k{}", indices.len() + j)).collect();
                        for (m, e) in &body {
                            *bodies.entry(renamed(m, &own, &fresh)).or_insert(0) += e;
                        }
                        indices.extend(fresh);
                    }
                } else if n.contains('@') && !n.starts_with(['⟨', 'Σ']) {
                    moving.insert(n.clone(), *e);
                } else {
                    fixed.insert(n.clone(), *e);
                }
            }
            let (known, own): (Key, Key) = bodies.into_iter().partition(|(n, _)| n.starts_with('⟨'));
            for (n, e) in own {
                *moving.entry(n).or_insert(0) += e;
            }
            let mut inside = known;
            let same = match moving.iter().collect::<Vec<_>>().as_slice() {
                [(n, 1)] => n.split_once('@').and_then(|(x, _)| self.means.iter().find(|m| m.0 == x)).map(|m| m.1.clone()),
                _ => None,
            };
            if let Some(m) = same {
                *fixed.entry(m).or_insert(0) += 1;
            } else if !moving.is_empty() {
                inside.insert(format!("⟨{}⟩", moving.iter().map(|(n, e)| format!("{n}^{e}")).collect::<Vec<_>>().join("·")), 1);
            }
            if inside.is_empty() && !indices.is_empty() {
                // 中身がどれも同じなら、個数倍
                *fixed.entry(self.count.to_string()).or_insert(0) += indices.len() as u32;
            } else if indices.is_empty() {
                for (n, e) in inside {
                    *fixed.entry(n).or_insert(0) += e;
                }
            } else {
                (indices.len() <= 3).then_some(())?;
                *fixed.entry(sum_name(&inside, &indices)?).or_insert(0) += 1;
            }
            out = out.add(&Poly(BTreeMap::from([(fixed, c.clone())])));
        }
        Some(out)
    }
}

/// 名前が番号 `i` を使うか
fn uses(name: &str, i: &str) -> bool {
    name.match_indices(&format!("@{i}")).any(|(at, w)| !name[at + w.len()..].starts_with(|c: char| c.is_alphanumeric()))
}

fn renamed(name: &str, old: &[String], new: &[String]) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(at) = rest.find('@') {
        out += &rest[..=at];
        rest = &rest[at + 1..];
        let len = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len());
        out += old.iter().position(|o| *o == rest[..len]).map_or(&rest[..len], |k| &new[k]);
        rest = &rest[len..];
    }
    out += rest;
    // ⟨…⟩ の中の並びをそろえる
    if let Some(inner) = out.strip_prefix('⟨').and_then(|t| t.strip_suffix('⟩')) {
        let mut v: Vec<&str> = inner.split('·').collect();
        v.sort_unstable();
        return format!("⟨{}⟩", v.join("·"));
    }
    out
}

/// 和の記号の名前。番号の付け方によらないように、いちばん小さい書き方。中にもう 1 つの和があれば、1 つの和にまとめる
fn sum_name(inside: &Key, indices: &[String]) -> Option<String> {
    let mut all: Vec<String> = indices.to_vec();
    let mut body = Key::new();
    for (n, e) in inside {
        match sum_parts(n) {
            Some((own, inner)) => {
                (*e == 1).then_some(())?;
                let fresh: Vec<String> = own.iter().enumerate().map(|(j, _)| format!("u{}", all.len() + j)).collect();
                for (m, e) in inner {
                    *body.entry(renamed(&m, &own, &fresh)).or_insert(0) += e;
                }
                all.extend(fresh);
            }
            None => *body.entry(n.clone()).or_insert(0) += e,
        }
    }
    (all.len() <= 3).then_some(())?;
    let names: Vec<String> = (0..all.len()).map(|k| format!("s{k}")).collect();
    let orders: Vec<Vec<usize>> = match all.len() {
        1 => vec![vec![0]],
        2 => vec![vec![0, 1], vec![1, 0]],
        _ => vec![vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0]],
    };
    orders
        .iter()
        .map(|o| {
            let new: Vec<String> = o.iter().map(|k| names[*k].clone()).collect();
            let mut v: Vec<String> = body.iter().map(|(n, e)| format!("{}‖{e}", renamed(n, &all, &new))).collect();
            v.sort_unstable();
            format!("Σ{}‖‖{}", names.len(), v.join("‖‖"))
        })
        .min()
}

/// [`sum_name`] の名前の、番号と中身
fn sum_parts(name: &str) -> Option<(Vec<String>, Key)> {
    let rest = name.strip_prefix('Σ')?;
    let mut parts = rest.split("‖‖");
    let count: usize = parts.next()?.parse().ok()?;
    let body = parts.map(|p| p.rsplit_once('‖').and_then(|(n, e)| Some((n.to_string(), e.parse().ok()?)))).collect::<Option<Key>>()?;
    Some(((0..count).map(|k| format!("s{k}")).collect(), body))
}
