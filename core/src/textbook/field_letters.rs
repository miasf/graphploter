//! 体の名前・番号を決めない公式: $[L:K]=[L:M][M:K]$・$\lvert\operatorname{Gal}(L/K)\rvert=[L:K]$・$N_{L/K}(\alpha\beta)=N_{L/K}(\alpha)N_{L/K}(\beta)$・
//! $\operatorname{Tr}_{L/K}(a\alpha+\beta)=a\operatorname{Tr}_{L/K}(\alpha)+\operatorname{Tr}_{L/K}(\beta)$・$[\mathbb Q(\zeta_n):\mathbb Q]=\varphi(n)$・$[\mathbb F_{p^n}:\mathbb F_p]=n$。
//!
//! - 次数は、体ごとの正の数の比 $[L:K]=\frac{d_L}{d_K}$ にして、比の等式として比べる（塔の法則）
//! - ノルムは積を積に、トレースは和を和に開く。下の体の数は小文字（$a,b,c$）、上の体の元はギリシャ文字・$x,y$。開いた形が同じなら真。
//!   違うときは、$\mathbb Q(\sqrt2)/\mathbb Q$・$\mathbb Q(\sqrt[3]2)/\mathbb Q$ の元で両辺の値が違えば偽
//! - $\zeta_n$ の次数は $\varphi(n)$（$p$ は素数なので $p-1$）。右辺が同じ式なら真、番号を入れて違えば偽

use std::collections::{BTreeMap, BTreeSet};

use super::chance::poly::{self, Frac, Key, Poly};
use super::number_fields::tight;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, split};

fn truth(v: bool, why: &str) -> Option<String> {
    Some(answer(Answer { kind: format!("{}。{why}", if v { "成り立つ（真）" } else { "成り立たない（偽）" }), latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = tight(line);
    if t.contains(['⇒', '⇔', '∧', '∨', '⦃', '∀', '∃', '→', '∈', '<', '>']) {
        return Ok(None);
    }
    Ok(quadratic(&t, sheet).or_else(|| polynomials(&t, sheet, notes)).or_else(|| cyclotomic(&t, sheet, notes)).or_else(|| phi(&t, sheet)).or_else(|| letters(&t, sheet, notes)))
}

/// 体の名前（決めていない大文字）か
fn open_field(t: &str, sheet: &Sheet) -> bool {
    t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase()) && !sheet.params.contains_key(t) && !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == t))
}

/// 置いた名前 `{fl0}` の中身
#[derive(Clone)]
enum Atom {
    /// 次数 $[L:K]$
    Degree(String, String),
    /// ノルム（真）・トレースと、引数の文
    Value(bool, String),
    /// 数・式
    Number(Poly),
}

/// 有限体 $\mathbb F_{p^n}$ の $(p, n)$
fn finite(t: &str) -> Option<(String, String)> {
    let r = t.strip_prefix("{vec_F}_")?;
    let inner = r.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(r);
    let (b, e) = match inner.split_once('^') {
        Some((b, e)) => (b, e.strip_prefix('(').and_then(|e| e.strip_suffix(')')).unwrap_or(e).to_string()),
        None => match inner.parse::<u64>() {
            Ok(q) => {
                let p = (2..=q).find(|d| q % d == 0)?;
                let mut e = 0;
                let mut r = q;
                while r % p == 0 {
                    r /= p;
                    e += 1;
                }
                (r == 1).then_some(())?;
                return Some((p.to_string(), e.to_string()));
            }
            Err(_) => (inner, "1".into()),
        },
    };
    b.chars().all(|c| c.is_ascii_alphanumeric()).then(|| (b.to_string(), e))
}

fn degree(l: &str, k: &str, sheet: &Sheet) -> Option<Atom> {
    if open_field(l, sheet) && open_field(k, sheet) {
        return Some(Atom::Degree(l.into(), k.into()));
    }
    let ((p, a), (q, b)) = (finite(l)?, finite(k)?);
    (p == q).then_some(())?;
    let one = |t: &str| poly::read(&crate::parser::parse(t).ok()?, &|n| Some(Frac::of(Poly::var(n))));
    let f = one(&a)?.div(&one(&b)?)?;
    // 割り切れるものだけ（F_{p^n}/F_{p^m} は m が n を割るとき）
    let d = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
    Some(Atom::Number(f.0.scale(&(Rat::ONE / d))))
}

/// 体で決まる所を、置いた名前に
fn placed(t: &str, sheet: &Sheet, atoms: &mut Vec<Atom>, place: &mut Option<(String, String)>) -> Option<String> {
    let (mut out, mut at) = (String::new(), 0);
    while at < t.len() {
        let rest = &t[at..];
        let glued = t[..at].ends_with(['_', '{', '@']);
        let mut push = |a: Atom, out: &mut String| {
            *out += &format!("({{fl{}}})", atoms.len());
            atoms.push(a);
        };
        if rest.starts_with('[') {
            let end = matching(rest)?;
            let [l, k] = split(&rest[1..end], |c| c == ':')[..] else { return None };
            push(degree(l, k, sheet)?, &mut out);
            at += end + 1;
            continue;
        }
        if let Some(head) = ["abs({Gal}(", "{count}{Gal}("].iter().find(|h| rest.starts_with(**h)) {
            let end = matching(&rest[head.len() - 1..])? + head.len() - 1;
            let (l, k) = rest[head.len()..end].split_once('/')?;
            push(degree(l, k, sheet)?, &mut out);
            at += end + if head.starts_with("abs") { 2 } else { 1 };
            continue;
        }
        if let Some((head, norm)) = [("N_(", true), ("{N}_(", true), ("{Nm}_(", true), ("{Tr}_(", false), ("T_(", false)].into_iter().find(|(h, _)| !glued && rest.starts_with(h)) {
            let end = matching(&rest[head.len() - 1..])? + head.len() - 1;
            let (l, k) = rest[head.len()..end].split_once('/')?;
            (open_field(l, sheet) && open_field(k, sheet)).then_some(())?;
            let own = (l.to_string(), k.to_string());
            if place.as_ref().is_some_and(|p| *p != own) {
                return None;
            }
            *place = Some(own);
            let after = &rest[end + 1..];
            after.starts_with('(').then_some(())?;
            let close = matching(after)?;
            push(Atom::Value(norm, after[1..close].into()), &mut out);
            at += end + 1 + close + 1;
            continue;
        }
        let c = rest.chars().next()?;
        out.push(c);
        at += c.len_utf8();
    }
    Some(out)
}

/// 下の体の数の文字か
fn scalar(n: &str) -> bool {
    matches!(n, "a" | "b" | "c" | "d" | "k" | "r" | "s")
}

/// 引数の多項式
fn argument(t: &str) -> Option<Poly> {
    let f = poly::read(&crate::parser::parse(t).ok()?, &|n| (scalar(n) || matches!(n, "x" | "y" | "z" | "alpha" | "beta" | "gamma" | "theta" | "xi")).then(|| Frac::of(Poly::var(n))))?;
    let d = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
    Some(f.0.scale(&(Rat::ONE / d)))
}

/// 次数の文字
const SIZE: &str = "#n";

fn letters(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let sides = split(t, |c| c == '=');
    if sides.len() != 2 || !(t.contains(':') || t.contains("_(") || t.contains("{Gal}")) {
        return None;
    }
    let (mut atoms, mut place) = (Vec::new(), None);
    let sides = sides.iter().map(|s| placed(s, sheet, &mut atoms, &mut place)).collect::<Option<Vec<_>>>()?;
    if atoms.is_empty() {
        return None;
    }
    let values = atoms.iter().any(|a| matches!(a, Atom::Value(..)));
    let exprs = sides.iter().map(|s| crate::parser::parse(s).ok()).collect::<Option<Vec<Expr>>>()?;
    let open = |n: &str| !sheet.params.contains_key(n);
    if !values {
        let leaf = |n: &str| -> Option<Frac> {
            if let Some(a) = n.strip_prefix("fl").and_then(|k| k.parse::<usize>().ok()).and_then(|k| atoms.get(k)) {
                return match a {
                    Atom::Degree(l, k) => Frac::of(Poly::var(&format!("#{l}"))).div(&Frac::of(Poly::var(&format!("#{k}")))),
                    Atom::Number(p) => Some(Frac::of(p.clone())),
                    Atom::Value(..) => None,
                };
            }
            (open(n) && atoms.iter().any(|a| matches!(a, Atom::Number(p) if p.letters().iter().any(|m| m == n)))).then(|| Frac::of(Poly::var(n)))
        };
        let v = exprs.iter().map(|e| poly::read(e, &leaf)).collect::<Option<Vec<Frac>>>()?;
        let same = v[0].same(&v[1])?;
        if t.contains("{Gal}") && t.contains(':') {
            notes.push("L/K は有限次のガロア拡大としました".into());
        }
        // [L:K]=n のような、次数を決める行は読まない
        if !same && v.iter().any(|f| f.letters().is_empty()) && !atoms.iter().any(|a| matches!(a, Atom::Number(_))) {
            return None;
        }
        return truth(same, if same { "次数は塔に沿って掛かります（[L:K] = [L:M][M:K]）" } else { "次数を塔の法則 [L:K] = [L:M][M:K] で比べると、両辺は一般には違います" });
    }
    let (l, k) = place?;
    let size = |n: &str, a: Option<&Atom>| n == "n" && open("n") || matches!(a, Some(Atom::Degree(x, y)) if *x == l && *y == k);
    let atom = |n: &str| n.strip_prefix("fl").and_then(|k| k.parse::<usize>().ok()).and_then(|k| atoms.get(k));
    // 開いた形
    let value = |norm: bool, text: &str| -> Option<Poly> {
        let p = argument(text)?;
        let whole = |k: &Key| k.iter().filter(|(n, _)| !scalar(n)).map(|(n, e)| (n.clone(), *e)).collect::<Key>();
        if norm {
            // 単項式なら、文字ごとの積
            if p.0.len() == 1 {
                let (key, c) = p.0.iter().next()?;
                let mut out = Key::new();
                if *c != Rat::ONE {
                    *out.entry(format!("#c{c}^n")).or_insert(0) += 1;
                }
                for (n, e) in key {
                    *out.entry(if scalar(n) { format!("{n}^n") } else { format!("N[{n}]") }).or_insert(0) += e;
                }
                return Some(Poly(BTreeMap::from([(out, Rat::ONE)])));
            }
            if p.is_zero() {
                return Some(p);
            }
            return Some(Poly::var(&format!("N[{:?}]", p.0)));
        }
        let mut out = Poly::num(Rat::ZERO);
        for (key, c) in &p.0 {
            let (own, mut rest) = (whole(key), key.clone());
            rest.retain(|n, _| scalar(n));
            let name = if own.is_empty() { SIZE.to_string() } else { format!("T[{own:?}]") };
            *rest.entry(name).or_insert(0) += 1;
            out = out.add(&Poly(BTreeMap::from([(rest, c.clone())])));
        }
        Some(out)
    };
    fn walk(e: &Expr, leaf: &dyn Fn(&str) -> Option<Frac>, size: &dyn Fn(&str) -> bool) -> Option<Frac> {
        // a^n・a^{[L:K]}
        if let Expr::Bin(BinOp::Pow, a, b) = e {
            if let Expr::Var(n) = &**b {
                if size(n) {
                    return Some(Frac::of(match &**a {
                        Expr::Var(a) if scalar(a) => Poly::var(&format!("{a}^n")),
                        Expr::Num(v) => Poly::var(&format!("#c{}^n", crate::exact::num::rat_of_literal(*v)?)),
                        _ => return None,
                    }));
                }
            }
        }
        match e {
            Expr::Neg(a) => Some(walk(a, leaf, size)?.neg()),
            Expr::Bin(op, a, b) if *op != BinOp::Pow => {
                let (a, b) = (walk(a, leaf, size)?, walk(b, leaf, size)?);
                match op {
                    BinOp::Add => a.add(&b),
                    BinOp::Sub => a.sub(&b),
                    BinOp::Mul => a.mul(&b),
                    _ => a.div(&b),
                }
            }
            e => poly::read(e, leaf),
        }
    }
    let leaf = |n: &str| -> Option<Frac> {
        Some(Frac::of(match atom(n) {
            Some(Atom::Value(norm, t)) => value(*norm, t)?,
            a if size(n, a) => Poly::var(SIZE),
            None if scalar(n) => Poly::var(n),
            _ => return None,
        }))
    };
    let v = exprs.iter().map(|e| walk(e, &leaf, &|n| size(n, atom(n)))).collect::<Option<Vec<Frac>>>()?;
    notes.push(format!("{l}/{k} は有限次の拡大、a・b・c は下の体 {k} の数としました"));
    if v[0].same(&v[1])? {
        return truth(true, "ノルムは積を積に、トレースは和を和に移します");
    }
    // 例で違いを確かめる
    let found = example(&exprs, &atoms, &l, &k, &open)?;
    truth(false, &found)
}

/// $\mathbb Q(\sqrt[n]2)$ の元 $\sum c_jt^j$（$t^n=2$）の積
fn times(a: &[i128], b: &[i128]) -> Option<Vec<i128>> {
    let n = a.len();
    let mut out = vec![0i128; n];
    for i in 0..n {
        for j in 0..n {
            let c = a[i].checked_mul(b[j])?.checked_mul(if i + j >= n { 2 } else { 1 })?;
            out[(i + j) % n] = out[(i + j) % n].checked_add(c)?;
        }
    }
    Some(out)
}

fn trace_norm(a: &[i128]) -> Option<(i128, i128)> {
    let n = a.len() as i128;
    let norm = match a {
        [a, b] => a * a - 2 * b * b,
        [a, b, c] => a * a * a + 2 * b * b * b + 4 * c * c * c - 6 * a * b * c,
        _ => return None,
    };
    Some((n * a[0], norm))
}

/// 両辺の値が違う元
fn example(exprs: &[Expr], atoms: &[Atom], l: &str, k: &str, open: &dyn Fn(&str) -> bool) -> Option<String> {
    const VALUES: [[i128; 3]; 6] = [[1, 1, 0], [3, 1, 1], [2, -1, 1], [1, 2, 0], [0, 1, 1], [5, 1, -1]];
    for n in [2usize, 3] {
        for turn in 0..6 {
            let mut names: BTreeSet<String> = BTreeSet::new();
            for a in atoms {
                if let Atom::Value(_, t) = a {
                    names.extend(argument(t)?.letters());
                }
            }
            let names: Vec<String> = names.into_iter().collect();
            let put = |name: &str| -> Vec<i128> {
                let j = names.iter().position(|m| m == name).unwrap_or(0);
                if scalar(name) {
                    let mut v = vec![0; n];
                    v[0] = (j as i128 + turn as i128) % 4 + 2;
                    return v;
                }
                VALUES[(j + turn) % VALUES.len()][..n].to_vec()
            };
            let value = |norm: bool, t: &str| -> Option<Rat> {
                let p = argument(t)?;
                let mut sum = vec![0i128; n];
                for (key, c) in &p.0 {
                    let c = i128::try_from(crate::exact::num::as_int(c)?).ok()?;
                    let mut v = vec![0i128; n];
                    v[0] = c;
                    for (name, e) in key {
                        for _ in 0..*e {
                            v = times(&v, &put(name))?;
                        }
                    }
                    sum.iter_mut().zip(&v).for_each(|(a, b)| *a += b);
                }
                let (t, m) = trace_norm(&sum)?;
                Some(Rat::from(if norm { m } else { t }))
            };
            let leaf = |name: &str| -> Option<Frac> {
                let q = match name.strip_prefix("fl").and_then(|k| k.parse::<usize>().ok()).and_then(|k| atoms.get(k)) {
                    Some(Atom::Value(norm, t)) => value(*norm, t)?,
                    Some(Atom::Degree(a, b)) if a == l && b == k => Rat::from(n as i64),
                    Some(_) => return None,
                    None if name == "n" && open("n") => Rat::from(n as i64),
                    None if scalar(name) => Rat::from(put(name)[0]),
                    None => return None,
                };
                Some(Frac::of(Poly::num(q)))
            };
            let all = exprs.iter().map(|e| poly::read(&numbered(e, n), &leaf).and_then(|f| f.eval(&|_| None))).collect::<Option<Vec<Rat>>>()?;
            if all[0] != all[1] {
                let root = if n == 2 { "√2" } else { "∛2" };
                let shown = |name: &String| {
                    let v = put(name);
                    let parts: Vec<String> = v.iter().enumerate().filter(|c| *c.1 != 0).map(|(j, c)| match j { 0 => c.to_string(), 1 => format!("{c}·{root}"), _ => format!("{c}·{root}²") }).collect();
                    format!("{} = {}", crate::expand::screen_name(name), parts.join(" + "))
                };
                return Some(format!("反例: ℚ({root})/ℚ で {} のとき、左辺 {}・右辺 {}", names.iter().map(shown).collect::<Vec<_>>().join("、"), all[0], all[1]));
            }
        }
    }
    None
}

/// 指数の次数を数に
fn numbered(e: &Expr, n: usize) -> Expr {
    e.rewrite(&|e| match e {
        Expr::Bin(BinOp::Pow, a, b) if matches!(&**b, Expr::Var(m) if m == "n" || m.starts_with("fl")) => Some(Expr::Bin(BinOp::Pow, a.clone(), Box::new(Expr::Num(n as f64)))),
        _ => None,
    })
}

/// $d$ を決めない 2 次の体 $\mathbb Q(\sqrt d)$ の、ノルムとトレース: $w=\sqrt d$ の式 $p+qw$ の $p^2-dq^2$・$2p$
fn quadratic(t: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = t.split_once('=')?;
    let (norm, rest) = l.strip_prefix("N_(ℚ(sqrt(").map(|r| (true, r)).or_else(|| l.strip_prefix("{Tr}_(ℚ(sqrt(").map(|r| (false, r)))?;
    let (d, rest) = rest.split_once("))/ℚ)(")?;
    if d.len() != 1 || !d.starts_with(|c: char| c.is_ascii_lowercase()) || sheet.params.contains_key(d) {
        return None;
    }
    let inner = rest.strip_suffix(')')?.replace(&format!("sqrt({d})"), "{wd}");
    let read = |t: &str| -> Option<Poly> {
        let f = poly::read(&crate::parser::parse(t).ok()?, &|n| (n == "wd" || n.len() == 1).then(|| Frac::of(Poly::var(n))))?;
        let c = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
        Some(f.0.scale(&(Rat::ONE / c)))
    };
    // w² = d で 1 次に
    let (mut p, mut q) = (Poly::num(Rat::ZERO), Poly::num(Rat::ZERO));
    for (k, c) in &read(&inner)?.0 {
        let mut k = k.clone();
        let e = k.remove("wd").unwrap_or(0);
        if e > 1 {
            *k.entry(d.to_string()).or_insert(0) += e / 2;
        }
        let one = Poly(BTreeMap::from([(k, c.clone())]));
        if e % 2 == 0 { p = p.add(&one) } else { q = q.add(&one) }
    }
    let value = if norm { p.mul(&p)?.sub(&q.mul(&q)?.mul(&Poly::var(d))?) } else { p.scale(&Rat::from(2)) };
    let right = read(r)?;
    if right.letters().is_empty() && !value.letters().is_empty() {
        return None;
    }
    truth(value == right, &format!("ℚ(√{d}) の p + q√{d} の共役は p − q√{d}（{d} は平方数でない整数）"))
}

/// 円分多項式 $\Phi_n$ の、番号が文字の公式: $\Phi_n(\zeta_n)=0$・$\prod_{d\mid n}\Phi_d(x)=x^n-1$・$\deg\Phi_n=\varphi(n)$・$\Phi_p(1)=p$
fn polynomials(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if let Some(r) = t.strip_prefix("{zeta}_(") {
        // ζ_n^e=1 は、n が e を割るとき
        let (n, rest) = r.split_once(")^(")?;
        let (e, one) = rest.split_once(")=")?;
        if n.len() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase()) || sheet.params.contains_key(n) || one != "1" {
            return None;
        }
        let f = poly::read(&crate::parser::parse(e).ok()?, &|m| (m == n || m.len() == 1).then(|| Frac::of(Poly::var(m))))?;
        let divides = f.1.letters().is_empty() && f.0 .0.iter().all(|(k, c)| k.contains_key(n) && (c.clone() / f.1.eval(&|_| None).unwrap_or(Rat::ONE)).is_int());
        notes.push("ζₙ は 1 の原始 n 乗根 e^(2πi/n) と読みました".into());
        if divides {
            return truth(true, &format!("指数は {n} の倍数です"));
        }
        let (k, _, _) = instances(&|_| Some(0.0), &format!("mod({e},{n})"), n)??;
        return truth(false, &format!("反例: {n} = {k} のとき、指数は {k} の倍数ではありません"));
    }
    if !t.contains("{Phi}_(") || sheet.lines.iter().any(|l| l.trim_start().starts_with("{Phi}") && tight(l) != t) {
        return None;
    }
    let (l, r) = t.split_once('=')?;
    let letter = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !sheet.params.contains_key(n);
    let mut note = || notes.push("Φₙ は n 番目の円分多項式（1 の原始 n 乗根の全部を根とする、最高次の係数 1 の多項式）と読みました".into());
    if let Some(r0) = l.strip_prefix("@prodset(").filter(|r| r.contains(")")) {
        let (head, body) = r0.split_once(')')?;
        let (d, cond) = head.split_once(';')?;
        let n = cond.strip_prefix(&format!("{d}∣"))?;
        let x = body.strip_prefix(&format!("{{Phi}}_({d})("))?.strip_suffix(')')?;
        if !letter(n) || x.len() != 1 {
            return None;
        }
        // 右辺は、番号を入れて x^n−1 と比べる
        let read = |t: &str, k: i64| -> Option<Poly> {
            let e = crate::parser::parse(t).ok()?.substitute(&|m| (m == n).then_some(Expr::Num(k as f64)));
            poly::read(&e, &|m| (m == x).then(|| Frac::of(Poly::var(m)))).filter(|f| f.1.letters().is_empty()).map(|f| f.0)
        };
        for k in 1..=8 {
            if read(r, k)? != read(&format!("{x}^(n)-1").replace("(n)", &format!("({n})")), k)? {
                note();
                return truth(false, &format!("反例: {n} = {k} のとき、左辺は {x}^{k} − 1"));
            }
        }
        note();
        return (r == format!("{x}^({n})-1") || r == format!("-1+{x}^({n})")).then(|| truth(true, "1 の n 乗根は、どれもちょうど 1 つの約数 d の原始 d 乗根です")).flatten();
    }
    let degree = l.strip_prefix("@deg{Phi}_(").and_then(|r| r.strip_suffix(')')).or_else(|| l.strip_prefix("@deg({Phi}_(").and_then(|r| r.strip_suffix("))")));
    if let Some(n) = degree.filter(|n| letter(n)) {
        note();
        return decided(n, r, "次数");
    }
    let (n, x) = l.strip_prefix("{Phi}_(")?.split_once(")(")?;
    let x = x.strip_suffix(')')?;
    if !letter(n) {
        return None;
    }
    let zero = crate::parser::parse(r).ok().is_some_and(|e| matches!(e, Expr::Num(v) if v == 0.0));
    if let Some(m) = x.strip_prefix("{zeta}_(").and_then(|m| m.strip_suffix(')')) {
        note();
        return (m == n && zero).then(|| truth(true, "ζₙ は 1 の原始 n 乗根なので、Φₙ の根です")).flatten();
    }
    if matches!(n, "p" | "q") && x == "1" {
        note();
        return truth(r == n, &format!("素数 {n} では Φ(x) = 1 + x + … + x^({n}−1) なので、x = 1 での値は {n}"));
    }
    None
}

/// 番号の文字の例で、両辺の値を比べる。素数の文字（p・q・ℓ）には素数だけ。答えは（同じか・違った番号）
fn instances(l: &dyn Fn(u64) -> Option<f64>, r: &str, n: &str) -> Option<Option<(u64, f64, f64)>> {
    let prime = matches!(n, "p" | "q");
    for k in 1u64..=30 {
        if prime && !(k > 1 && (2..k).all(|d| k % d != 0)) {
            continue;
        }
        let mut params = crate::eval::Params::new();
        params.insert(n.into(), num_complex::Complex64::new(k as f64, 0.0));
        let a = l(k)?;
        let b = crate::equation::eval_constant_with(r, &params).ok().map(|v| v.0)?;
        if (a - b).abs() > 1e-9 {
            return Some(Some((k, a, b)));
        }
    }
    Some(None)
}

fn totient(n: u64) -> f64 {
    (1..=n).filter(|k| crate::groups::table::gcd(*k as i64, n as i64) == 1).count() as f64
}

/// $\varphi(n)=\cdots$: $p$ は素数。$\varphi(p)=p-1$・$\varphi(p^2)=p^2-p$ は今までの道が無いときだけ
fn phi(t: &str, sheet: &Sheet) -> Option<String> {
    let (l, r) = t.split_once('=')?;
    let n = l.strip_prefix("phi(")?.strip_suffix(')')?;
    if n.len() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase()) || matches!(n, "x" | "y" | "z" | "t") || sheet.params.contains_key(n) || crate::parser::parse(r).ok().is_none_or(|e| { let mut v = Vec::new(); e.collect_vars(&mut v); v != [n.to_string()] }) {
        return None;
    }
    if sheet.lines.iter().any(|l| tight(l) != t && l.trim_start().starts_with("phi")) {
        return None;
    }
    decided(n, r, "φ")
}

/// $\varphi(n)$ と右辺
fn decided(n: &str, r: &str, what: &str) -> Option<String> {
    let prime = matches!(n, "p" | "q");
    let same = |s: &str| -> bool {
        let read = |t: &str| poly::read(&crate::parser::parse(t).ok()?, &|m| (m == n).then(|| Frac::of(Poly::var(m))));
        read(r).zip(read(s)).and_then(|(a, b)| a.same(&b)) == Some(true)
    };
    if prime && same(&format!("{n}-1")) || tight(r) == format!("phi({n})") {
        return truth(true, &if prime { format!("{n} は素数なので {what} の値は {n} − 1") } else { format!("{what} は φ({n})（{n} と互いに素な 1 以上 {n} 以下の整数の個数）") });
    }
    let found = instances(&|k| Some(totient(k)), r, n)?;
    let (k, a, b) = found?;
    truth(false, &format!("反例: {n} = {k} のとき、左辺 {a}・右辺 {b}"))
}

/// 番号が文字の $\mathbb Q(\zeta_n)$
fn cyclotomic(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // K=ℚ(ζ_p) の行の名前を開く
    let mut text = t.to_string();
    for l in &sheet.lines {
        let Some((h, r)) = l.split_once('=') else { continue };
        let (h, r) = (h.trim(), tight(r));
        if h.len() == 1 && h.starts_with(|c: char| c.is_ascii_uppercase()) && r.starts_with("ℚ({zeta}_(") && tight(l) != t {
            for (a, b) in [(format!("({h}/"), format!("({r}/")), (format!("[{h}:"), format!("[{r}:"))] {
                if text.contains(&a) {
                    text = text.replace(&a, &b);
                    crate::derivatives::use_name(h);
                }
            }
        }
    }
    let k = text.find("ℚ({zeta}_(")? + "ℚ({zeta}_(".len();
    let n = text[k..].split(')').next()?.to_string();
    if n.len() != 1 || !n.starts_with(|c: char| c.is_ascii_lowercase()) || sheet.params.contains_key(&n) {
        return None;
    }
    let field = format!("ℚ({{zeta}}_({n}))");
    let note = format!("ζ は 1 の原始 {n} 乗根{}", if matches!(n.as_str(), "p" | "q") { format!("、{n} は素数としました") } else { "と読みました".into() });
    // 群の形
    if let Some((l, r, not)) = text.split_once('≅').map(|(l, r)| (l, r, false)).or_else(|| text.split_once('≇').map(|(l, r)| (l, r, true))) {
        if l != format!("{{Gal}}({field}/ℚ)") {
            return None;
        }
        notes.push(note);
        let units = [format!("(ℤ/{n}ℤ)^(×)"), format!("(ℤ/{n})^(×)"), format!("(ℤ/({n}ℤ))^(×)")];
        if units.iter().any(|u| u == r) {
            return truth(!not, "σ(ζ) = ζᵃ の a（番号と互いに素な剰余）が、自己同型を決めます");
        }
        // 巡回群 ℤ/mℤ: 素数なら p−1
        let m = r.strip_prefix("ℤ/")?.strip_suffix('ℤ')?;
        let m = m.strip_prefix('(').and_then(|m| m.strip_suffix(')')).unwrap_or(m);
        let prime = matches!(n.as_str(), "p" | "q");
        let same = poly::read(&crate::parser::parse(m).ok()?, &|v| (v == n).then(|| Frac::of(Poly::var(v)))).zip(poly::read(&crate::parser::parse(&format!("{n}-1")).ok()?, &|v| (v == n).then(|| Frac::of(Poly::var(v))))).and_then(|(a, b)| a.same(&b)) == Some(true);
        if prime && same {
            return truth(!not, "素数を法とする既約剰余類の群は、原始根で生成される巡回群です");
        }
        let (k, a, b) = instances(&|k| Some(totient(k)), m, &n)??;
        return truth(not, &format!("反例: {n} = {k} のとき、左の群の元は {a} 個、右は {b} 個"));
    }
    let (l, r) = text.split_once('=')?;
    notes.push(note);
    if l == format!("[{field}:ℚ]") || l == format!("abs({{Gal}}({field}/ℚ))") {
        return decided(&n, r, "次数");
    }
    // N(a+bζ_p)・Tr(a+bζ_p)（p は 3 以上の素数）
    let prime = matches!(n.as_str(), "p" | "q");
    let (norm, rest) = l.strip_prefix(&format!("N_({field}/ℚ)")).map(|r| (true, r)).or_else(|| l.strip_prefix(&format!("{{Tr}}_({field}/ℚ)")).map(|r| (false, r)))?;
    prime.then_some(())?;
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?.replace(&format!("{{zeta}}_({n})"), "{zt}");
    let f = poly::read(&crate::parser::parse(&inner).ok()?, &|v| (v == "zt").then(|| Frac::of(Poly::var(v))))?;
    f.1.letters().is_empty().then_some(())?;
    let d = f.1.eval(&|_| None)?;
    let at = |e: u32| f.0 .0.iter().find(|(k, _)| k.get("zt").copied().unwrap_or(0) == e).map_or(Rat::ZERO, |(_, c)| c.clone() / d.clone());
    if f.0 .0.keys().any(|k| k.get("zt").copied().unwrap_or(0) > 1) {
        return None;
    }
    let (a, b) = (at(0), at(1));
    let read = |t: &str| poly::read(&crate::parser::parse(t).ok()?, &|v| (v == n).then(|| Frac::of(Poly::var(v))));
    let p = Frac::of(Poly::var(&n));
    let one = Frac::of(Poly::num(Rat::ONE));
    let value = if norm {
        let unit = |q: &Rat| *q == Rat::ONE || *q == -Rat::ONE;
        if b == Rat::ZERO && unit(&a) || a == Rat::ZERO && unit(&b) {
            one
        } else if unit(&a) && unit(&b) {
            // (−b)^{p−1}Φ_p(−a/b)
            if a == -b.clone() { p } else { one }
        } else {
            return None;
        }
    } else {
        p.sub(&one)?.mul(&Frac::of(Poly::num(a)))?.sub(&Frac::of(Poly::num(b)))?
    };
    let same = value.same(&read(r)?)?;
    notes.push(format!("{n} は 3 以上の素数です"));
    truth(same, if norm { "ノルムは Φₚ(x) = 1 + x + … + xᵖ⁻¹ の値になります" } else { "ζ の共役の和は −1 です" })
}
