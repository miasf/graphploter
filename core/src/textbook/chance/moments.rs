//! どの確率変数でも成り立つ、平均・分散・共分散の公式と、母数が文字の分布の平均・分散。
//!
//! 平均の線形性で、どの式も「積の平均 $E[X^iY^j\cdots]$ の多項式」にそろえる。積の平均どうしには、独立などの条件が無ければ関係が無いので、
//! 等式は多項式として同じかで決まる。違えば、値を 2 つだけ取る分布を動かして反例を見つける（見つからなければ偽と言わない）。
//! 独立（$X\perp Y$・別々に書いた分布）なら、積の平均は平均の積

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::laws::{Law, Role};
use super::poly::{Frac, Key, Poly};
use super::{lifted, relation, shown, value, Sign, Told, UNSURE};
use crate::exact::num::Rat;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, name_of, outside, split};

const HEADS: [&str; 13] = ["@mean", "@var", "{Var}", "{Cov}", "{cov}", "Var", "Cov", "{E}", "{V}", "E", "V", "@cov", "{var}"];
/// 反例を探す回数の上限
const TRIES: usize = 20_000;

#[derive(Clone, Copy, PartialEq)]
enum Head {
    Mean,
    Var,
    Cov,
}

fn head(k: usize) -> Head {
    match HEADS[k] {
        "@mean" | "{E}" | "E" => Head::Mean,
        "{Cov}" | "{cov}" | "Cov" | "@cov" => Head::Cov,
        _ => Head::Var,
    }
}

/// 確率変数の名前（大文字 1 つと番号）
fn random(n: &str) -> bool {
    let mut c = n.chars();
    c.next().is_some_and(|c| c.is_ascii_uppercase() && !"EVP".contains(c)) && c.all(|c| c.is_ascii_digit() || c == '_')
}

struct World {
    laws: BTreeMap<String, Law>,
    /// 独立と書いた組
    apart: Vec<(String, String)>,
    values: BTreeMap<String, Rat>,
    /// 出てきた積の平均: 名前 → 中身
    products: RefCell<BTreeMap<String, Key>>,
    seen: RefCell<Vec<String>>,
}

impl World {
    fn independent(&self, a: &str, b: &str) -> bool {
        self.laws.contains_key(a) && self.laws.contains_key(b) || self.apart.iter().any(|(x, y)| x == a && y == b || x == b && y == a)
    }

    fn letter(&self, n: &str) -> Option<Frac> {
        if let Some(v) = self.values.get(n) {
            return Some(Frac::of(Poly::num(v.clone())));
        }
        if random(n) && !self.seen.borrow().iter().any(|s| s == n) {
            self.seen.borrow_mut().push(n.to_string());
        }
        (n.chars().next()?.is_alphabetic()).then(|| Frac::of(Poly::var(n)))
    }

    /// 積の平均。独立な組に分かれるものは、平均の積
    fn product(&self, key: &Key) -> Option<Frac> {
        let mut groups: Vec<Key> = Vec::new();
        for (n, e) in key {
            let (tied, free): (Vec<Key>, Vec<Key>) = groups.into_iter().partition(|g| g.keys().any(|m| !self.independent(n, m)));
            let mut joined = Key::from([(n.clone(), *e)]);
            tied.into_iter().for_each(|g| joined.extend(g));
            groups = free;
            groups.push(joined);
        }
        // どの 2 つも独立でも、3 つまとめて独立とは限らない（別々に書いた分布は、まとめて独立）
        if groups.len() > 2 && key.keys().any(|n| !self.laws.contains_key(n)) || groups.len() == 2 && key.len() > 2 && key.keys().any(|n| !self.laws.contains_key(n)) {
            groups = vec![key.clone()];
        }
        groups.iter().try_fold(Frac::of(Poly::num(Rat::ONE)), |out, g| {
            let one = match (g.len(), g.iter().next()) {
                (1, Some((n, e))) if self.laws.contains_key(n) => self.laws[n].moment(*e)?,
                _ => {
                    let name = format!("⟨{}⟩", g.iter().map(|(n, e)| format!("{n}^{e}")).collect::<Vec<_>>().join("·"));
                    self.products.borrow_mut().insert(name.clone(), g.clone());
                    Frac::of(Poly::var(&name))
                }
            };
            out.mul(&one)
        })
    }

    /// $E[f]$
    fn mean(&self, f: &Frac) -> Option<Frac> {
        if f.1.letters().iter().any(|n| random(n)) {
            return None;
        }
        let mut sum = Frac::of(Poly::num(Rat::ZERO));
        for (k, c) in &f.0 .0 {
            let (moving, fixed): (Key, Key) = k.clone().into_iter().partition(|(n, _)| random(n));
            let fixed = Frac::of(Poly(BTreeMap::from([(fixed, c.clone())])));
            sum = sum.add(&fixed.mul(&self.product(&moving)?)?)?;
        }
        sum.div(&Frac::of(f.1.clone()))
    }

    fn cov(&self, a: &Frac, b: &Frac) -> Option<Frac> {
        self.mean(&a.mul(b)?)?.sub(&self.mean(a)?.mul(&self.mean(b)?)?)
    }

    fn side(&self, text: &str) -> Option<Frac> {
        let (outer, found) = lifted(text, &HEADS)?;
        let mut values = Vec::new();
        for (k, inner) in found {
            if !outside(&inner, |c| "=<>≤≥≠∣;∈∧".contains(c)).is_empty() {
                return None;
            }
            let parts = split(&inner, |c| c == ',').into_iter().map(|p| self.side(p)).collect::<Option<Vec<_>>>()?;
            values.push(match (head(k), parts.as_slice()) {
                (Head::Mean, [a]) => self.mean(a)?,
                (Head::Var, [a]) => self.cov(a, a)?,
                (Head::Cov, [a, b]) => self.cov(a, b)?,
                _ => return None,
            });
        }
        value(&outer, &values, &|n| self.letter(n))
    }
}

/// 独立の条件 $X\perp Y$
fn apart(text: &str) -> Option<(String, String)> {
    let (a, b) = bare(text).split_once(['⟂', '⊥'])?;
    Some((name_of(bare(a))?, name_of(bare(b))?)).filter(|(a, b)| random(a) && random(b))
}

/// 分布の行 `X∼N(mu,sigma^(2))`・`X_1,X_2∼…` の名前と分布
fn law(line: &str, world: &World) -> Option<(Vec<String>, Law)> {
    let (left, right) = line.split_once('∼')?;
    let names = split(left, |c| c == ',').into_iter().map(name_of).collect::<Option<Vec<_>>>()?;
    let (name, args) = crate::views::random_law(right.trim())?;
    let args = args.iter().map(|a| value(a, &[], &|n| world.letter(n))).collect::<Option<Vec<_>>>()?;
    names.iter().all(|n| random(n)).then_some(())?;
    Some((names, Law::new(name, args)?))
}

/// 文に、名前のどれかが出てくるか（$f_X$ の添字も）
fn mentions(text: &str, names: &[String]) -> bool {
    text.split(|c: char| !c.is_alphanumeric() && c != '_').flat_map(|w| [w.trim_matches('_').to_string(), w.replace('_', "")]).any(|w| names.contains(&w))
}

/// 平均・分散・共分散の頭のある式か
pub(super) fn told(text: &str) -> bool {
    lifted(text, &HEADS).is_some_and(|f| !f.1.is_empty())
}

/// 頭の中身が、その確率変数か
pub(super) fn about(text: &str, name: &str) -> bool {
    lifted(text, &HEADS).is_some_and(|f| f.1.iter().any(|(_, t)| t.replace(' ', "") == name))
}

pub(super) fn read(line: &str, whole: &str, sheet: &Sheet) -> Told {
    let (_, any) = lifted(line, &HEADS)?;
    if any.is_empty() {
        return None;
    }
    let (before, claim) = match split(line, |c| c == '⇒').as_slice() {
        [c] => (Vec::new(), c.trim().to_string()),
        [p, c] => (split(p, |c| c == '∧' || c == ',').into_iter().map(String::from).collect(), c.trim().to_string()),
        _ => return None,
    };
    let (left, sign, right, swapped) = relation(bare(&claim))?;
    let values = sheet.params.iter().filter(|(_, v)| v.im == 0.0).filter_map(|(n, v)| Some((n.clone(), crate::exact::num::rat_of_literal(v.re)?))).collect_tree();
    let mut world = World { laws: BTreeMap::new(), apart: Vec::new(), values, products: RefCell::new(BTreeMap::new()), seen: RefCell::new(Vec::new()) };
    for p in &before {
        world.apart.push(apart(p)?);
    }
    let (mut used, mut given) = (Vec::new(), false);
    let mut open = false;
    for l in sheet.others.iter().filter(|l| l.trim() != line && l.trim() != whole) {
        if let Some(pair) = apart(l) {
            used.extend([pair.0.clone(), pair.1.clone()]);
            world.apart.push(pair);
        } else if l.contains('∼') {
            let Some((names, law)) = law(l, &world) else {
                given = true;
                continue;
            };
            open |= law.args.iter().any(|a| !a.letters().is_empty());
            used.extend(names.iter().cloned());
            for n in names {
                world.laws.insert(n, law.clone());
            }
        } else {
            // 平均の値・確率の値 $P(X=0)=\frac13$ を与えた行
            given |= l.contains("@prob(@cases(1,") || lifted(l, &HEADS).is_some_and(|f| !f.1.is_empty());
        }
    }
    let (l, r) = (world.side(&left)?, world.side(&right)?);
    let seen = world.seen.borrow().clone();
    // 密度 $f_X(x)=2x$ のように、ほかの行が確率変数の名前を使っていれば、その行が分布を決めているかもしれないので、値の道で
    let made = |l: &&String| l.trim() != line && l.trim() != whole && !l.contains('∼') && apart(l).is_none() && !told(l) && mentions(l, &seen);
    if sheet.others.iter().any(|l| made(&l)) {
        return None;
    }
    let here: Vec<&String> = seen.iter().filter(|n| !world.laws.contains_key(*n)).collect();
    // 中身を決めた名前・残った確率変数そのもの・行を持つ文字
    let row = |n: &str| sheet.others.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h).as_deref() == Some(n) || crate::parser::definition_head(l).is_some_and(|d| d.0 == n)));
    let mut letters = l.letters();
    letters.extend(r.letters());
    letters.sort();
    letters.dedup();
    // 定数の平均と分散 $E[c]=c$・$V[c]=0$。丸括弧の $V(r)=\frac43\pi r^3$ は関数の定義
    if seen.is_empty() && !row("E") && !row("V") && l.same(&r)? && sign != Sign::Lt && any.iter().all(|(_, t)| line.contains(&format!("[{t}]"))) {
        return Some(("成り立つ（真）（定数の平均はその数、分散は 0）".to_string(), used));
    }
    if seen.is_empty() || seen.iter().any(|n| row(n)) || ["E", "V"].iter().any(|n| row(n)) || letters.iter().any(|n| random(n) || row(n)) || !world.apart.is_empty() && !world.laws.is_empty() {
        return None;
    }
    // 数だけの分布の、数だけの式は、値の道で
    if here.is_empty() && !open && letters.is_empty() {
        return None;
    }
    let constants: Vec<String> = letters.iter().filter(|n| !n.starts_with('⟨')).cloned().collect();
    // 反例では、式に出てこない母数にも値を入れる
    let mut settled = constants.clone();
    for n in seen.iter().filter_map(|n| world.laws.get(n)).flat_map(|w| w.args.iter().flat_map(Frac::letters)) {
        if !settled.contains(&n) {
            settled.push(n);
        }
    }
    if constants.iter().any(|n| crate::equation::coord_index(n).is_some()) {
        return None;
    }
    let gap = r.sub(&l)?;
    let zero = l.same(&r)?;
    let laws: Vec<&'static str> = {
        let mut v: Vec<&'static str> = seen.iter().filter_map(|n| world.laws.get(n)).map(|w| super::laws::title(w.name)).collect();
        v.dedup();
        v
    };
    let whose = {
        let mut names: Vec<String> = here.iter().map(|n| n.to_string()).collect();
        names.sort();
        let letters: Vec<String> = constants.iter().map(|n| crate::expand::screen_name(n)).collect();
        match (names.is_empty(), letters.is_empty()) {
            (false, _) => format!("平均・分散のある、どの確率変数 {} でも", names.join("、")),
            (true, false) => format!("どの {} でも", letters.join("、")),
            _ => "どの場合でも".to_string(),
        }
    };
    let how = if laws.is_empty() { "E[ ] の線形性で両辺を積の平均にそろえた式が同じ".to_string() } else { format!("{}の積率の式から", laws.join("・")) };
    let tied = if world.apart.is_empty() { String::new() } else { format!("（条件 {} のもとで）", world.apart.iter().map(|(a, b)| format!("{a} と {b} は独立")).collect::<Vec<_>>().join("、")) };
    if sign == Sign::Le && !zero && gram(&gap, &world, &here).unwrap_or(false) {
        return Some((format!("成り立つ（真）。{whose}{tied}（コーシー・シュワルツの不等式）"), used));
    }
    if zero && sign != Sign::Lt || sign == Sign::Le && never_negative(&gap, &world) {
        return Some((format!("成り立つ（真）。{whose}{tied}（{how}）"), used));
    }
    // $E[X]=\mu$ の μ が、分布の母数でも決めた値でもない（どの μ でもの主張ではない）
    let alone = |f: &Frac| f.0 .0.len() == 1 && matches!(f.letters().as_slice(), [n] if !n.starts_with('⟨') && !world.laws.values().any(|w| w.args.iter().any(|a| a.letters().contains(n))));
    if alone(&l) || alone(&r) {
        return None;
    }
    let found = counterexample(&l, &r, sign, &world, &here, &settled);
    if given {
        return None;
    }
    let Some((told, x, y)) = found else { return Some((UNSURE.to_string(), used)) };
    let (x, y) = if swapped { (y, x) } else { (x, y) };
    let hint = independent_hint(&left, &right, sign, &world, &here).unwrap_or_default();
    let scope = if here.is_empty() { String::new() } else { "。どの確率変数でも成り立つわけではありません".to_string() };
    Some((format!("成り立たない（偽）{scope}{tied}。反例: {told}とき、左辺 {}・右辺 {}{hint}", shown(&x), shown(&y)), used))
}

/// 1 つの確率変数の式が 0 以上か: $E[X^2]=v+E[X]^2$（$v\ge0$）を入れて、どの項も偶数乗と 0 以上の係数の積
fn never_negative(gap: &Frac, world: &World) -> bool {
    let products = world.products.borrow();
    if !world.laws.is_empty() || !gap.1.letters().is_empty() {
        return false;
    }
    let spread = |name: &str| {
        let key = products.get(name)?;
        let (n, _) = key.iter().next().filter(|(_, e)| key.len() == 1 && **e == 2)?;
        let m = Poly::var(&format!("⟨{n}^1⟩"));
        Some(Poly::var(&format!("#{n}")).add(&m.mul(&m)?))
    };
    let Some(p) = gap.0.put(&spread) else { return false };
    let Some(by) = gap.1.eval(&|_| None) else { return false };
    let even = |k: &Key| k.iter().all(|(n, e)| n.starts_with('#') || e % 2 == 0 && products.get(n).is_none_or(|p| p.values().all(|e| *e <= 1)) || products.get(n).is_some_and(|p| p.values().all(|e| e % 2 == 0)));
    p.0.iter().all(|(k, c)| c.clone() * by.clone() > Rat::ZERO && even(k))
}

/// 差が $E[X^2]E[Y^2]-E[XY]^2$ か $V[X]V[Y]-\operatorname{Cov}(X,Y)^2$ の正の数倍か
fn gram(gap: &Frac, world: &World, here: &[&String]) -> Option<bool> {
    let [a, b] = here else { return None };
    let by = gap.1.eval(&|_| None)?;
    let (x, y) = (Frac::of(Poly::var(a)), Frac::of(Poly::var(b)));
    let second = |p: &Frac, q: &Frac| world.mean(&p.mul(q)?);
    let raw = second(&x, &x)?.mul(&second(&y, &y)?)?.sub(&second(&x, &y)?.pow(2)?)?;
    let own = world.cov(&x, &x)?.mul(&world.cov(&y, &y)?)?.sub(&world.cov(&x, &y)?.pow(2)?)?;
    Some([raw, own].iter().any(|g| {
        let Some((k, c)) = g.0 .0.iter().next() else { return false };
        let scale = gap.0 .0.get(k).map(|v| v.clone() / c.clone());
        scale.is_some_and(|s| s.clone() * by.clone() > Rat::ZERO && gap.0 == g.0.scale(&s))
    }))
}

/// 独立なら成り立つ式なら、そのことを添える
fn independent_hint(left: &str, right: &str, sign: Sign, world: &World, here: &[&String]) -> Option<String> {
    let [a, b] = here else { return None };
    if sign != Sign::Eq || !world.apart.is_empty() {
        return None;
    }
    let other = World { laws: BTreeMap::new(), apart: vec![(a.to_string(), b.to_string())], values: world.values.clone(), products: RefCell::new(BTreeMap::new()), seen: RefCell::new(Vec::new()) };
    other.side(left)?.same(&other.side(right)?)?.then(|| format!("。{a} と {b} が独立なら成り立ちます"))
}

/// 母数の動く値
fn choices(role: Role) -> Vec<Rat> {
    let r = |a: i32, b: i32| Rat::from(a) / Rat::from(b);
    match role {
        Role::Share => vec![r(1, 2), r(1, 3), r(1, 4)],
        Role::Count => vec![r(2, 1), r(3, 1), r(5, 1)],
        Role::Positive => vec![r(2, 1), r(3, 1), r(1, 2)],
        Role::Real => vec![r(2, 1), r(1, 1), r(3, 1), r(-1, 1)],
    }
}

/// 反例: 定数と、値を 2 つだけ取る分布を動かす
fn counterexample(l: &Frac, r: &Frac, sign: Sign, world: &World, here: &[&String], constants: &[String]) -> Option<(String, Rat, Rat)> {
    // 文字の役目（分布の母数がその文字 1 つのとき）
    let role = |n: &String| {
        let own = |a: &Frac| a.1.letters().is_empty() && a.0 .0.len() == 1 && a.letters() == [n.clone()];
        world.laws.values().flat_map(|w| w.args.iter().zip(w.roles()).filter(|(a, _)| own(a)).map(|(_, r)| r).collect::<Vec<_>>()).find(|r| *r != Role::Real).unwrap_or(Role::Real)
    };
    if here.len() > 3 || constants.len() > 4 {
        return None;
    }
    let pools: Vec<Vec<Rat>> = constants.iter().map(|n| choices(role(n))).collect();
    let mut settings: Vec<Vec<Rat>> = vec![Vec::new()];
    for (k, p) in pools.iter().enumerate() {
        // 同じ値を続けて選ばないように、始まりをずらす
        settings = settings.into_iter().flat_map(|s| (0..p.len()).map(move |i| s.iter().cloned().chain([p[(i + k) % p.len()].clone()]).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
    }
    // 分布: 独立でなければ同時に 2 点、独立なら 1 つずつ 2 点
    // 値は 2 倍して書く（終わりの組は 0 と 1/2）
    let points: [[i32; 2]; 7] = [[0, 2], [-2, 2], [0, 4], [2, 6], [2, 0], [2, 2], [0, 1]];
    let split = !world.apart.is_empty();
    let kinds = if here.is_empty() { 1 } else { points.len().pow(here.len() as u32) };
    let weights = [Rat::from(1) / Rat::from(2), Rat::from(1) / Rat::from(3)];
    let products = world.products.borrow();
    let mut tries = 0;
    for w in weights.iter().take(if here.is_empty() { 1 } else { 2 }) {
        for kind in 0..kinds {
            let picked: BTreeMap<&str, [i32; 2]> = here.iter().enumerate().map(|(i, n)| (n.as_str(), points[kind / points.len().pow(i as u32) % points.len()])).collect_tree();
            let half = |v: i32| Rat::from(v) / Rat::from(2);
            let power = |v: i32, e: u32| (0..e).fold(Rat::ONE, |p, _| p * half(v));
            let average = |key: &Key| -> Option<Rat> {
                let rest = Rat::ONE - w.clone();
                let at = |j: usize, own: &Key| own.iter().try_fold(Rat::ONE, |p, (n, e)| Some(p * power(picked.get(n.as_str())?[j], *e)));
                if split {
                    return key.iter().try_fold(Rat::ONE, |p, (n, e)| {
                        let own = Key::from([(n.clone(), *e)]);
                        Some(p * (at(0, &own)? * w.clone() + at(1, &own)? * rest.clone()))
                    });
                }
                Some(at(0, key)? * w.clone() + at(1, key)? * rest)
            };
            for s in &settings {
                tries += 1;
                if tries > TRIES {
                    return None;
                }
                let look = |n: &str| constants.iter().position(|c| c == n).map(|k| s[k].clone()).or_else(|| average(products.get(n)?));
                // 一様分布の端の向き・分散の正
                let fits = world.laws.values().all(|law| {
                    let v: Option<Vec<Rat>> = law.args.iter().map(|a| a.eval(&look)).collect();
                    v.is_some_and(|v| law.roles().iter().zip(&v).all(|(r, v)| match r {
                        Role::Share => *v > Rat::ZERO && *v < Rat::ONE,
                        Role::Count => *v > Rat::ZERO && crate::exact::num::as_int(v).is_some(),
                        Role::Positive => *v > Rat::ZERO,
                        Role::Real => true,
                    }) && (law.name != "U" || v[0] < v[1]))
                });
                let (true, Some(x), Some(y)) = (fits, l.eval(&look), r.eval(&look)) else { continue };
                let bad = match sign {
                    Sign::Eq => x != y,
                    Sign::Le => x > y,
                    Sign::Lt => x >= y,
                };
                if !bad {
                    continue;
                }
                let mut told: Vec<String> = Vec::new();
                if !here.is_empty() {
                    let names: Vec<&str> = here.iter().map(|n| n.as_str()).collect();
                    let share = |w: &Rat| shown(w);
                    let rest = Rat::ONE - w.clone();
                    if split || names.len() == 1 {
                        for n in &names {
                            let v = picked[n];
                            if v[0] == v[1] {
                                told.push(format!("{n} がいつも {} を取り", shown(&half(v[0]))));
                                continue;
                            }
                            told.push(format!("{n} が {} を確率 {}、{} を確率 {} で取り", shown(&half(v[0])), share(w), shown(&half(v[1])), share(&rest)));
                        }
                    } else {
                        let tuple = |j: usize| format!("({})", names.iter().map(|n| shown(&half(picked[n][j]))).collect::<Vec<_>>().join(", "));
                        told.push(format!("({}) が {} を確率 {}、{} を確率 {} で取り", names.join(", "), tuple(0), share(w), tuple(1), share(&rest)));
                    }
                }
                let fixed: Vec<String> = constants.iter().zip(s).map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(v))).collect();
                if !fixed.is_empty() {
                    told.push(fixed.join("、"));
                }
                let told = told.join("、");
                return Some((told.strip_suffix("取り").map_or(format!("{told} の"), |t| format!("{t}取る")), x, y));
            }
        }
    }
    None
}
