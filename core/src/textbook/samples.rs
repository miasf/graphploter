//! データ $x_1,\dots,x_n$ の、値を決めていない平均・分散の公式。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $\bar x=\frac1n\sum_{i=1}^nx_i$・$s^2=\frac1n\sum(x_i-\bar x)^2$ だけの行 | 名前の定義 |
//! | $\sum(x_i-\bar x)=0$・$s^2=\overline{x^2}-\bar x^2$・$y_i=ax_i+b$ の下の $\bar y=a\bar x+b$ | べきの和 $\sum x_i^py_i^q$ を文字と見て、両辺を文字のまま比べる |
//!
//! 読むのは、行か、行の使う定義に平均 $\bar x$（$x_i$ の付いた文字の）があるときだけ。データか $n$ の値を決めた一覧では、今までの道が答える。
//! べきの和どうしには（$n$ が十分大きければ）いつでも成り立つ関係が無いので、差が 0 でなければ反例がある。反例は数を入れて確かめてから言う

use std::collections::{BTreeMap, BTreeSet};

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula};
use crate::textbook::chance::poly::{read as fraction, Frac, Key, Poly};
use crate::views::set_of_sets::split;

/// 名前の決め方: 右辺の式と、2 乗で決めたか（$s^2=\dots$）
struct Def {
    value: Expr,
    squared: bool,
}

struct Data<'a> {
    /// $x_i$ の形で使う文字
    names: BTreeSet<String>,
    defs: BTreeMap<String, Def>,
    /// $y_i=ax_i+b$ の、番号の文字と右辺
    each: BTreeMap<String, (String, Expr)>,
    /// 個数の文字
    count: String,
    sheet: &'a Sheet<'a>,
}

/// 名前の付いた量: 文字か $s_{xy}$
fn name(e: &Expr) -> Option<String> {
    match e {
        Expr::Var(n) => Some(n.strip_prefix("bar_").map_or_else(|| n.clone(), |x| format!("conj {x}"))),
        Expr::Index { name, index } => {
            let mut v = Vec::new();
            index.collect_vars(&mut v);
            Some(format!("{name}_{}", v.concat()))
        }
        Expr::Call(Func::Conj, a) => if let [Expr::Var(x)] = a.as_slice() { Some(format!("conj {x}")) } else { None },
        _ => None,
    }
}

fn walk(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    match e {
        Expr::Neg(a) => walk(a, f),
        Expr::Bin(_, a, b) => {
            walk(a, f);
            walk(b, f);
        }
        Expr::Call(_, v) | Expr::Op { args: v, .. } => v.iter().for_each(|a| walk(a, f)),
        Expr::Binder { args, body, .. } => {
            args.iter().for_each(|a| walk(a, f));
            walk(body, f);
        }
        _ => {}
    }
}

/// 和 1 つ: 番号・上の端の文字（書いていなければ None）・中身
fn sum(e: &Expr) -> Option<(&str, Option<&str>, &Expr)> {
    match e {
        Expr::Binder { op, var, args, body } if op == "sum" => match args.as_slice() {
            [Expr::Num(a), Expr::Var(n)] if *a == 1.0 => Some((var, Some(n), body)),
            _ => None,
        },
        Expr::Op { op, args } if op == "sumset" => match args.as_slice() {
            [Expr::Var(i), Expr::Cond(c), body] if matches!(**c, Formula::True) => Some((i, None, body)),
            _ => None,
        },
        _ => None,
    }
}

/// 式の中の、$x_i$ の文字と個数の文字
fn found(e: &Expr, names: &mut BTreeSet<String>, counts: &mut BTreeSet<String>) {
    walk(e, &mut |e| {
        let Some((i, n, body)) = sum(e) else { return };
        counts.extend(n.map(str::to_string));
        walk(body, &mut |e| {
            if let Expr::Index { name, index } = e {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    names.insert(name.clone());
                }
            }
        });
    });
}

fn sides(line: &str) -> Option<(Expr, Expr)> {
    let parts = split(line, |c| "=<>≤≥≠≈≡∈,".contains(c));
    let [l, r] = parts.as_slice() else { return None };
    line.contains('=').then_some(())?;
    let side = |t: &str| crate::parser::parse(&apart(t)).ok();
    let (l, r) = (side(l)?, side(r)?);
    // $y_i=ax_i+b$ の i は番号（虚数単位ではない）
    if matches!(&l, Expr::Index { index, .. } if **index == Expr::Const(Constant::I)) {
        let plain = |e: &Expr| e.rewrite(&|x| (*x == Expr::Const(Constant::I)).then(|| Expr::Var("i".into())));
        return Some((plain(&l), plain(&r)));
    }
    Some((l, r))
}

/// つなげて書いた係数 `ax_(i)` を、`a x_(i)` に
pub(super) fn apart(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(at) = rest.find("_(") {
        let (front, back) = rest.split_at(at);
        let from = front.rfind(|c: char| !c.is_ascii_lowercase()).map_or(0, |k| k + front[k..].chars().next().map_or(1, char::len_utf8));
        let word = &front[from..];
        let whole = word.len() < 2 || front[..from].ends_with(['{', '_', '@']) || crate::views::choice::greek(word) != word || crate::expand::is_defined(word);
        if whole {
            out += front;
        } else {
            out += &front[..from];
            out += &word.chars().map(String::from).collect::<Vec<_>>().join(" ");
        }
        out += "_(";
        rest = &back[2..];
    }
    out + rest
}

impl Data<'_> {
    /// 名前を使った式を読む。`open` は、中にいる和の番号
    fn value(&self, e: &Expr, open: &[String], deep: usize) -> Option<Frac> {
        (deep < 24).then_some(())?;
        let go = |e: &Expr| self.value(e, open, deep + 1);
        if let Some((i, n, body)) = sum(e) {
            n.is_none_or(|n| n == self.count).then_some(())?;
            (!open.iter().any(|o| o == i)).then_some(())?;
            let inner: Vec<String> = open.iter().cloned().chain([i.to_string()]).collect();
            return self.added(&self.value(body, &inner, deep + 1)?, i);
        }
        Some(match e {
            Expr::Num(_) => fraction(e, &|_| None)?,
            Expr::Neg(a) => go(a)?.neg(),
            Expr::Bin(BinOp::Pow, a, b) => {
                let Expr::Num(k) = **b else { return None };
                (k.fract() == 0.0 && (1.0..=6.0).contains(&k)).then_some(())?;
                // $s^2$ は、2 乗で決めた量
                if let Some(d) = name(a).and_then(|n| self.defs.get(&n)).filter(|d| d.squared) {
                    (k % 2.0 == 0.0).then_some(())?;
                    return self.value(&d.value, &[], deep + 1)?.pow(k as u32 / 2);
                }
                go(a)?.pow(k as u32)?
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a.add(&b)?,
                    BinOp::Sub => a.sub(&b)?,
                    BinOp::Mul => a.mul(&b)?,
                    _ => a.div(&b)?,
                }
            }
            Expr::Index { name: x, index } if matches!(&**index, Expr::Var(k) if open.contains(k)) => {
                let Expr::Var(k) = &**index else { return None };
                if let Some((i, body)) = self.each.get(x) {
                    let body = body.substitute(&|n| (n == i).then(|| (**index).clone()));
                    return self.value(&body, open, deep + 1);
                }
                Frac::of(Poly::var(&format!("#{k}|{x}")))
            }
            // 平均 $\bar x$・$\overline{xy}$: 中の文字は、番号の付いた $x_i$
            Expr::Call(Func::Conj, a) => self.mean(a.first()?, deep)?,
            Expr::Var(n) if n.strip_prefix("bar_").is_some_and(|x| self.names.contains(x)) => self.mean(&Expr::Var(n[4..].into()), deep)?,
            _ => {
                let n = name(e)?;
                match self.defs.get(&n) {
                    Some(d) if d.squared => return None,
                    Some(d) => self.value(&d.value, &[], deep + 1)?,
                    None => {
                        // データの文字・番号は、番号を付けずには使えない
                        let plain = !self.names.contains(&n) && !open.contains(&n) && matches!(e, Expr::Var(_)) && n != "i" && n != "e";
                        (plain && !self.sheet.params.contains_key(&n) && !crate::expand::is_defined(&n)).then(|| Frac::of(Poly::var(&n)))?
                    }
                }
            }
        })
    }

    fn mean(&self, e: &Expr, deep: usize) -> Option<Frac> {
        let mut all = Vec::new();
        e.collect_vars(&mut all);
        all.iter().any(|x| self.names.contains(x)).then_some(())?;
        let numbered = e.substitute(&|x| self.names.contains(x).then(|| Expr::Index { name: x.into(), index: Box::new(Expr::Var("mean".into())) }));
        let total = self.added(&self.value(&numbered, &["mean".into()], deep + 1)?, "mean")?;
        total.div(&Frac::of(Poly::var(&self.count)))
    }

    /// 番号 `i` で足した和: 番号の付いた文字の積ごとに、べきの和の文字にする
    fn added(&self, f: &Frac, i: &str) -> Option<Frac> {
        let head = format!("#{i}|");
        (!f.1.letters().iter().any(|n| n.starts_with(&head))).then_some(())?;
        let mut out = Poly::num(Rat::ZERO);
        for (key, c) in &f.0 .0 {
            let (inside, mut outside): (Key, Key) = key.clone().into_iter().partition(|(n, _)| n.starts_with(&head));
            let total = if inside.is_empty() { self.count.clone() } else { format!("Σ{}", inside.iter().map(|(n, k)| format!("{}:{k}", &n[head.len()..])).collect::<Vec<_>>().join(";")) };
            *outside.entry(total).or_insert(0) += 1;
            out = out.add(&Poly([(outside, c.clone())].into()));
        }
        Some(Frac(out, f.1.clone()))
    }
}

/// 決めていない文字の式を、画面の書き方で
fn listed(names: &BTreeSet<String>) -> String {
    names.iter().map(|x| format!("{0}₁, …, {0}ₙ", crate::expand::screen_name(x))).collect::<Vec<_>>().join("、")
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !["@sum(", "@sumset(", "conj(", "{bar_", "…"].iter().any(|w| t.contains(w)) && !sheet.others.iter().any(|l| l.contains("conj(") || l.contains("{bar_")) {
        return Ok(None);
    }
    if t.starts_with("@derived") || t.contains(['∀', '∃', '⦃', '⟦', ';', '∼']) && !t.contains("@sumset(") || sheet.others.iter().any(|l| l.contains('∼')) {
        return Ok(None);
    }
    Ok(told(t, sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let (left, right) = sides(t)?;
    // 一覧の行のうち、等式 1 つの行
    let others: Vec<(&str, Expr, Expr)> = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).filter_map(|l| sides(l).map(|(a, b)| (l, a, b))).collect();
    let (mut names, mut counts) = (BTreeSet::new(), BTreeSet::new());
    for e in [&left, &right].into_iter().chain(others.iter().flat_map(|(_, a, b)| [a, b])) {
        found(e, &mut names, &mut counts);
    }
    let set = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n);
    let mut each = BTreeMap::new();
    for (_, a, b) in &others {
        if let Expr::Index { name, index } = a {
            if let Expr::Var(i) = &**index {
                each.insert(name.clone(), (i.clone(), b.clone()));
            }
        }
    }
    // $y_i=ax_i+b$ の右辺の文字もデータ
    for (i, body) in each.values() {
        walk(body, &mut |e| {
            if let Expr::Index { name, index } = e {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    names.insert(name.clone());
                }
            }
        });
    }
    each.retain(|y, (i, body)| {
        let mut uses = false;
        walk(body, &mut |e| uses |= matches!(e, Expr::Index { name, index } if name != y && matches!(&**index, Expr::Var(k) if k == i)));
        uses
    });
    names.extend(each.keys().cloned());
    let valued = |x: &str| others.iter().any(|(_, a, _)| matches!(a, Expr::Var(n) if n == x));
    let data = |x: &String| x.chars().count() == 1 && !sheet.params.contains_key(x) && !valued(x);
    // 項を式で決めた数列 $x_n=\frac1n$: どのデータでも成り立つ式だけ答える
    let known = names.iter().any(|x| !each.contains_key(x) && (set(x) || others.iter().any(|(_, a, _)| matches!(a, Expr::Index { name, .. } if name == x))));
    (!names.is_empty() && names.iter().all(data)).then_some(())?;
    if counts.is_empty() {
        counts.insert("n".into());
    }
    let count = counts.iter().next().filter(|_| counts.len() == 1)?.clone();
    (!set(&count)).then_some(())?;

    // 名前を決めた行（初めの 1 本）。$\bar x=\frac1n\sum x_i$ は平均そのもの
    let head = |e: &Expr| match e {
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(k) if k == 2.0) => name(a).map(|n| (n, true)),
        e => name(e).map(|n| (n, false)),
    };
    let average = |n: &str| n.strip_prefix("conj ").is_some_and(|x| names.contains(x));
    let quantity = |n: &str| !n.starts_with("conj ") && !names.contains(n) && n != count && !set(n) && !valued(n);
    let mut defs = BTreeMap::new();
    let mut from = BTreeMap::new();
    for (row, a, b) in &others {
        let Some((n, squared)) = head(a).filter(|(n, _)| quantity(n)) else { continue };
        let (mut x, mut c) = (BTreeSet::new(), BTreeSet::new());
        found(b, &mut x, &mut c);
        walk(b, &mut |e| if let Some(m) = name(e) { if average(&m) { x.insert(m); } });
        if !x.is_empty() && !defs.contains_key(&n) {
            defs.insert(n.clone(), Def { value: b.clone(), squared });
            from.insert(n, row.to_string());
        }
    }
    let page = Data { names: names.clone(), defs, each, count: count.clone(), sheet };

    // 平均が出てこない行は、データの公式ではない
    let (mut means, mut used) = (false, Vec::new());
    for e in [&left, &right] {
        walk(e, &mut |e| {
            if let Expr::Call(Func::Conj, a) = e {
                let mut v = Vec::new();
                a.iter().for_each(|a| a.collect_vars(&mut v));
                means |= v.iter().any(|x| names.contains(x));
                used.extend(v);
            }
            if let Some(n) = name(e) {
                means |= average(&n) || page.defs.contains_key(&n);
                used.push(n.split(['_', ' ']).next().unwrap_or(&n).to_string());
            }
        });
    }
    means.then_some(())?;
    let done = |kind: String| {
        let out = answer(Answer { kind, latex: String::new() });
        depends(&out, used.iter().filter(|n| crate::expand::is_defined(n) || page.defs.keys().any(|d| d.split('_').next() == Some(n)) || page.each.contains_key(*n)).cloned().collect());
        Some(out)
    };

    let whole = |x: &BTreeSet<String>| format!("どの個数 {} の、どのデータ {} でも", crate::expand::screen_name(&count), listed(x));
    // 名前を初めて決めた行
    if let Some((n, squared)) = head(&left).filter(|(n, _)| quantity(n) && !page.defs.contains_key(n)) {
        let mut inner = Vec::new();
        right.collect_vars(&mut inner);
        (!inner.contains(&n)).then_some(())?;
        page.value(&right, &[], 0)?;
        let shown = crate::expand::screen_name(n.split('_').next().unwrap_or(&n));
        return done(format!("{shown}{} の定義（データ {} の量）", if squared { "²" } else { "" }, listed(&names)));
    }
    let (l, r) = (page.value(&left, &[], 0)?, page.value(&right, &[], 0)?);
    let same = l.same(&r)?;
    if let Some((n, false)) = head(&left).filter(|(n, _)| same && average(n)) {
        let x = crate::expand::screen_name(n.trim_start_matches("conj "));
        let mut summed = false;
        walk(&right, &mut |e| summed |= sum(e).is_some());
        if summed {
            return done(format!("{x}\u{304} の定義（{x}₁, …, {x}ₙ の平均）"));
        }
    }
    let mut letters: BTreeSet<String> = BTreeSet::new();
    let of = |f: &Frac| f.letters().into_iter().filter(|n| !n.starts_with('Σ') && *n != count).collect::<BTreeSet<_>>();
    let (a, b) = (of(&l), of(&r));
    letters.extend(a.iter().chain(&b).cloned());
    if same {
        let more = if letters.is_empty() { String::new() } else { format!("・どの数 {}", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) };
        return done(format!("成り立つ（真）。{}{more} でも（Σ を開いて、両辺を文字のまま比べました）", whole(&names).trim_end_matches(" でも")));
    }
    // 片側だけの文字（$\bar x=m$・$\bar x=3$）は、条件
    let sums = |f: &Frac| f.letters().iter().any(|n| n.starts_with('Σ'));
    let mut row = Vec::new();
    left.collect_vars(&mut row);
    right.collect_vars(&mut row);
    let mut elsewhere = Vec::new();
    others.iter().for_each(|(_, _, b)| b.collect_vars(&mut elsewhere));
    let lone = a.symmetric_difference(&b).any(|n| row.contains(n) && !elsewhere.contains(n));
    if known || lone || sums(&l) != sums(&r) {
        return None;
    }
    // 反例: 小さいデータ
    for size in [2_i64, 3, 4] {
        let value = |x: usize, k: i64| Rat::from([[1, 3, 4, 8], [2, 1, 5, 3], [1, 2, 6, 4], [3, 1, 2, 7]][x % 4][k as usize]);
        let roots: Vec<&String> = names.iter().filter(|x| !page.each.contains_key(*x)).collect();
        let at = |n: &str| -> Option<Rat> {
            if n == count {
                return Some(Rat::from(size));
            }
            let Some(key) = n.strip_prefix('Σ') else {
                return letters.iter().position(|l| l == n).map(|k| Rat::from(k as i64 + 2));
            };
            let mut total = Rat::ZERO;
            for k in 0..size {
                let mut term = Rat::ONE;
                for part in key.split(';') {
                    let (x, p) = part.split_once(':')?;
                    let x = roots.iter().position(|r| *r == x)?;
                    for _ in 0..p.parse::<u32>().ok()? {
                        term *= value(x, k);
                    }
                }
                total += term;
            }
            Some(total)
        };
        let (Some(p), Some(q)) = (l.eval(&at), r.eval(&at)) else { continue };
        if p == q {
            continue;
        }
        let mut with: Vec<String> = roots.iter().enumerate().map(|(x, n)| format!("{} = ({})", crate::expand::screen_name(n), (0..size).map(|k| value(x, k).to_string()).collect::<Vec<_>>().join(", "))).collect();
        with.extend(letters.iter().filter_map(|n| Some(format!("{} = {}", crate::expand::screen_name(n), at(n)?))));
        return done(format!("成り立たない（偽）。反例: {} のとき、左辺 {p}・右辺 {q}", with.join("、")));
    }
    None
}
