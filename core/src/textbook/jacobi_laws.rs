//! ヤコビの楕円関数の、文字のままの等式: $\operatorname{sn}^2u+\operatorname{cn}^2u=1$・加法公式・半周期 $K,iK'$ のずれ・微分・$\operatorname{sn}(iu,k)$。
//! 完全楕円積分のルジャンドルの関係式 $EK'+E'K-KK'=\frac\pi2$ と、$\frac{dK}{dk}$ も。
//!
//! 引数を、文字の整数倍と $K$・$iK'$ の整数倍の和に分け、加法公式で、文字 1 つずつの $\operatorname{sn},\operatorname{cn},\operatorname{dn}$ の比に直す。
//! あとは [`super::function_fields`]（$\operatorname{cn}^2=1-\operatorname{sn}^2$・$\operatorname{dn}^2=1-k^2\operatorname{sn}^2$ で整える）。
//! $(u,k)$ の $k$ は母数、$(u,m)$ の $m$ は $k^2$。数を入れた $\operatorname{sn}(u,0.7)$ は、今までの道（特殊関数の値）

use super::chance::poly::{Frac, Key, Poly};
use super::function_fields::{after, settled, imaginary, linear, neat, num, var, Laws, Rule, I};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, Rat};
use std::collections::BTreeMap;

const HEADS: [&str; 3] = ["jacobiSN", "jacobiCN", "jacobiDN"];
/// 商の書き方（グレーシャーの記法）と、分子・分母（3 は 1）
const RATIOS: [(&str, usize, usize); 9] = [("{ns}", 3, 0), ("{nc}", 3, 1), ("{nd}", 3, 2), ("{sc}", 0, 1), ("{sd}", 0, 2), ("{cd}", 1, 2), ("{cs}", 1, 0), ("{ds}", 2, 0), ("{dc}", 2, 1)];
/// 微分の式を作る、仮の引数の文字
const DUMMY: &str = "u0";

/// 関数 1 つ: 0–2 が sn・cn・dn、微分の階数、引数、補母数 $k'$ か
struct Use {
    which: usize,
    primes: u8,
    argument: String,
    other: bool,
}

/// 値 $(\operatorname{sn},\operatorname{cn},\operatorname{dn})=(S,C,D)/N$
#[derive(Clone)]
struct Triple([Frac; 3]);

struct Jacobi {
    uses: Vec<Use>,
    /// 文字の、引数に出てくる分母の最小公倍数（$\operatorname{sn}\frac u2$ があれば 2）
    parts: BTreeMap<String, i64>,
    /// 名前に決めた式 $y=\operatorname{sn}u$
    named: BTreeMap<String, String>,
}

fn square(f: &Frac) -> Option<Frac> {
    f.mul(f)
}

/// 母数の文字（`other` なら補母数）
fn modulus(other: bool) -> Frac {
    var(if other { "k'" } else { "k" })
}

impl Jacobi {
    fn sum(&self, a: &Triple, b: &Triple, other: bool, rules: &[Rule]) -> Option<Triple> {
        let ([s, c, d], [t, e, f]) = (&a.0, &b.0);
        let k = square(&modulus(other))?;
        let low = num(1).sub(&k.mul(&square(s)?)?.mul(&square(t)?)?)?;
        let sn = s.mul(e)?.mul(f)?.add(&t.mul(c)?.mul(d)?)?;
        let cn = c.mul(e)?.sub(&s.mul(t)?.mul(d)?.mul(f)?)?;
        let dn = d.mul(f)?.sub(&k.mul(s)?.mul(t)?.mul(c)?.mul(e)?)?;
        Some(Triple([neat(&sn.div(&low)?, rules)?, neat(&cn.div(&low)?, rules)?, neat(&dn.div(&low)?, rules)?]))
    }

    fn times(&self, n: i64, a: &Triple, other: bool, rules: &[Rule]) -> Option<Triple> {
        let mut out: Option<Triple> = None;
        for _ in 0..n.unsigned_abs() {
            out = Some(match out {
                None => a.clone(),
                Some(b) => self.sum(&b, a, other, rules)?,
            });
        }
        let mut out = out.unwrap_or_else(|| Triple([num(0), num(1), num(1)]));
        if n < 0 {
            out.0[0] = out.0[0].neg();
        }
        Some(out)
    }

    /// 引数の値
    fn at(&self, text: &str, other: bool, rules: &[Rule]) -> Option<Triple> {
        let e = crate::parser::parse(text).ok()?;
        let parts = linear(&e, &|n, p| p == 0 && plain(n) || n == "K" && p <= 1)?;
        let mut out: Option<Triple> = None;
        // iK′ の倍数は、終わりに
        let mut shift = 0i64;
        for (n, i, c) in parts {
            let (real, tall) = if other { ("K'", "K") } else { ("K", "K'") };
            if n == real && !i {
                let k = i64::try_from(as_int(&c)?).ok()?.rem_euclid(4);
                let quarter = Triple([num(1), num(0), modulus(!other)]);
                let v = self.times(k, &quarter, other, rules)?;
                out = Some(out.map_or(Some(v.clone()), |o| self.sum(&o, &v, other, rules))?);
                continue;
            }
            if n == tall && i {
                shift += i64::try_from(as_int(&c)?).ok()?;
                continue;
            }
            if n.starts_with('K') {
                return None;
            }
            let d = self.parts.get(&n).copied().unwrap_or(1);
            let k = i64::try_from(as_int(&(c * Rat::from(d)))?).ok().filter(|k| k.abs() <= 8)?;
            let own = |which: usize, other: bool| var(&letter(which, other, &n));
            let base = if i {
                // sn(iu,k) = i sn(u,k′)/cn(u,k′)
                let c = own(1, !other);
                Triple([var(I).mul(&own(0, !other))?.div(&c)?, num(1).div(&c)?, own(2, !other).div(&c)?])
            } else {
                Triple([own(0, other), own(1, other), own(2, other)])
            };
            let v = self.times(k, &base, other, rules)?;
            out = Some(out.map_or(Some(v.clone()), |o| self.sum(&o, &v, other, rules))?);
        }
        let mut out = out.unwrap_or_else(|| Triple([num(0), num(1), num(1)]));
        for _ in 0..shift.rem_euclid(4) {
            let [s, c, d] = &out.0;
            let low = neat(&modulus(other).mul(s)?, rules).filter(|f| !f.0.is_zero())?;
            let sn = num(1).div(&low)?;
            let cn = var(I).neg().mul(d)?.div(&low)?;
            let dn = var(I).neg().mul(c)?.div(&neat(s, rules)?)?;
            out = Triple([neat(&sn, rules)?, neat(&cn, rules)?, neat(&dn, rules)?]);
        }
        Some(out)
    }
}

/// 引数・母数のふつうの文字
fn plain(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "e" | "i" | "k" | "m") || matches!(n, "alpha" | "beta" | "gamma" | "theta" | "phi" | "xi" | "eta" | "tau" | "lambda")
}

/// 関数を置いた文字の名前
fn letter(which: usize, other: bool, of: &str) -> String {
    format!("#{}{}{of}", ["s", "c", "d"][which], if other { "'" } else { "." })
}

/// 置いた文字の、関数・補母数か・引数の文字
fn opened(n: &str) -> Option<(usize, bool, &str)> {
    let r = n.strip_prefix('#')?;
    let which = ["s", "c", "d"].iter().position(|w| r.starts_with(w))?;
    let other = match r[1..].chars().next()? {
        '.' => false,
        '\'' => true,
        _ => return None,
    };
    Some((which, other, &r[2..]))
}

impl Laws for Jacobi {
    fn rules(&self) -> Vec<Rule> {
        let one = || Poly::num(Rat::ONE);
        let sq = |n: &str| Poly(BTreeMap::from([(Key::from([(n.to_string(), 2)]), Rat::ONE)]));
        let mut out = vec![imaginary(), (Key::from([("k'".to_string(), 2)]), one().sub(&sq("k")))];
        for n in self.parts.keys().map(String::as_str).chain([DUMMY]) {
            for other in [false, true] {
                let s = sq(&letter(0, other, n));
                out.push((Key::from([(letter(1, other, n), 2)]), one().sub(&s)));
                let k = sq(if other { "k'" } else { "k" });
                out.extend(k.mul(&s).map(|ks| (Key::from([(letter(2, other, n), 2)]), one().sub(&ks))));
            }
        }
        // ルジャンドルの関係式: E′K = π/2 + KK′ − EK′
        let two = |a: &str, b: &str| Poly(BTreeMap::from([(Key::from([(a.to_string(), 1), (b.to_string(), 1)]), Rat::ONE)]));
        let half = Poly::var("pi").scale(&Rat::from_parts(1.into(), 2u8.into()));
        out.push((Key::from([("E'".to_string(), 1), ("K".to_string(), 1)]), half.add(&two("K", "K'")).sub(&two("E", "K'"))));
        out
    }

    fn leaf(&self, name: &str, primes: u8) -> Option<Frac> {
        let rules = self.rules();
        if let Some(k) = name.strip_prefix("jf").and_then(|k| k.parse::<usize>().ok()).filter(|_| primes == 0) {
            let u = self.uses.get(k)?;
            let at = self.at(&u.argument, u.other, &rules)?;
            if u.primes == 0 {
                return Some(at.0[u.which].clone());
            }
            // 1 つ目の引数での微分: sn・cn・dn の多項式にしてから、引数での値を入れる
            let mut f = var(&letter(u.which, u.other, DUMMY));
            for _ in 0..u.primes {
                f = neat(&super::function_fields::slope(&f, DUMMY, self)?, &rules)?;
            }
            return super::function_fields::filled(&f, &|n| opened(n).filter(|o| o.2 == DUMMY).map(|o| at.0[o.0].clone())).and_then(|f| neat(&f, &rules));
        }
        if let Some(t) = self.named.get(name) {
            let mut f = super::function_fields::eval(&crate::parser::parse(t).ok()?, self, &rules)?;
            let by = self.parts.keys().next().filter(|_| self.parts.len() == 1 || primes == 0)?;
            for _ in 0..primes {
                f = neat(&super::function_fields::slope(&f, by, self)?, &rules)?;
            }
            return Some(f);
        }
        match (name, primes) {
            ("m", 0) => square(&var("k")),
            ("k" | "K" | "E", 0 | 1) => Some(var(&format!("{name}{}", if primes == 1 { "'" } else { "" }))),
            _ => (primes == 0 && plain(name)).then(|| var(name)),
        }
    }

    fn slope(&self, of: &str, by: &str) -> Option<Frac> {
        if let Some((which, other, n)) = opened(of) {
            if by == "k" || by == "m" {
                return None;
            }
            if n != by {
                return Some(num(0));
            }
            let own = |w: usize| var(&letter(w, other, n));
            let d = Frac::of(Poly::num(Rat::ONE / Rat::from(self.parts.get(n).copied().unwrap_or(1))));
            return d.mul(&match which {
                0 => own(1).mul(&own(2))?,
                1 => own(0).mul(&own(2))?.neg(),
                _ => square(&modulus(other))?.mul(&own(0))?.mul(&own(1))?.neg(),
            });
        }
        if of == by {
            return Some(num(1));
        }
        if by == "k" {
            let (k, c) = (var("k"), var("k'"));
            let low = k.mul(&square(&c)?)?;
            let [kk, e, kc, ec] = ["K", "E", "K'", "E'"].map(var);
            return Some(match of {
                "k'" => k.neg().div(&c)?,
                "K" => e.sub(&square(&c)?.mul(&kk)?)?.div(&low)?,
                "E" => e.sub(&kk)?.div(&k)?,
                "K'" => square(&k)?.mul(&kc)?.sub(&ec)?.div(&low)?,
                "E'" => k.mul(&kc.sub(&ec)?)?.div(&square(&c)?)?,
                _ => num(0),
            });
        }
        // m での微分・k の関数の、ほかの文字での微分
        (by != "m").then(|| num(0))
    }

    fn series(&self, of: &str, by: &str) -> Option<Frac> {
        if let Some((which, other, n)) = opened(of).filter(|o| o.2 == by) {
            let v = var(by).mul(&Frac::of(Poly::num(Rat::ONE / Rat::from(self.parts.get(n).copied().unwrap_or(1)))))?;
            let (v2, k2) = (square(&v)?, square(&modulus(other))?);
            let part = |n: i64, d: u8| Frac::of(Poly::num(Rat::from_parts(n.into(), d.into())));
            let rest = var(&format!("#r{of}")).mul(&v.pow(if which == 0 { 5 } else { 4 })?)?;
            return match which {
                0 => v.sub(&num(1).add(&k2)?.mul(&part(1, 6))?.mul(&v2.mul(&v)?)?)?.add(&rest),
                1 => num(1).sub(&v2.mul(&part(1, 2))?)?.add(&rest),
                _ => num(1).sub(&k2.mul(&v2)?.mul(&part(1, 2))?)?.add(&rest),
            };
        }
        None
    }

    fn root(&self, of: &Frac) -> Option<Frac> {
        let rules = self.rules();
        let same = |f: &Frac| -> Option<bool> { Some(neat(&of.sub(f)?, &rules)?.0.is_zero()) };
        // 0 < k < 1 なので √(k²)=k・√(1−k²)=k′
        for n in ["k", "k'"] {
            if same(&square(&var(n))?)? {
                return Some(var(n));
            }
        }
        let r = of.letters().is_empty().then(|| of.eval(&|_| None)).flatten()?;
        crate::exact::number_field::rational_root(&r, 2).filter(|_| r > Rat::ZERO).map(|r| Frac::of(Poly::num(r)))
    }
}

/// 母数の文: 補母数なら真。数など、ここで読まないものは None
fn kind(t: &str) -> Option<bool> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    match t.as_str() {
        "k" | "m" | "k^(2)" => Some(false),
        "k'" | "sqrt(1-k^(2))" | "1-m" => Some(true),
        _ => None,
    }
}

/// 関数を、置いた名前 `{jf0}` に
fn placed(t: &str, uses: &mut Vec<Use>) -> Option<String> {
    let (mut out, mut at) = (String::new(), 0);
    while at < t.len() {
        let rest = &t[at..];
        let one = HEADS.iter().enumerate().find(|(_, h)| rest.starts_with(**h)).map(|(k, h)| (k, 3, *h));
        let Some((which, under, head)) = one.or_else(|| RATIOS.iter().find(|r| rest.starts_with(r.0)).map(|r| (r.1, r.2, r.0))) else {
            let c = rest.chars().next()?;
            out.push(c);
            at += c.len_utf8();
            continue;
        };
        let (mut primes, power, inside, mut left) = after(&rest[head.len()..], true)?;
        // sn(u,k)' も
        while let Some(r) = left.strip_prefix('\'') {
            primes += 1;
            left = r;
        }
        let inside = inside.unwrap_or_else(|| "u".into());
        let (argument, other) = match crate::views::set_of_sets::split(&inside, |c| c == ',' || c == ';')[..] {
            [a] => (a.to_string(), false),
            [a, m] => (a.to_string(), kind(m)?),
            _ => return None,
        };
        // 同じものは 1 つに
        let mut put = |which: usize| -> String {
            if which == 3 {
                return "1".into();
            }
            let k = uses.iter().position(|u| u.which == which && u.primes == primes && u.argument == argument && u.other == other).unwrap_or_else(|| {
                uses.push(Use { which, primes, argument: argument.clone(), other });
                uses.len() - 1
            });
            format!("{{jf{k}}}")
        };
        if under == 3 {
            out += &format!("({}){power}", put(which));
        } else {
            (primes == 0).then_some(())?;
            out += &format!("(({})/({})){power}", put(which), put(under));
        }
        at = t.len() - left.len();
    }
    Some(out)
}

/// 完全楕円積分だけの文: $K'$ と $E'$ の両方か、$\frac d{dk}$
fn complete(t: &str) -> bool {
    let has = |w: &str| t.match_indices(w).any(|(k, _)| !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{') && !t[k + w.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'));
    t.contains("E'") && t.contains("K'") || t.contains("@diff(k)") && (has("K") || has("E"))
}

/// 名前を決めた行の右辺（範囲の書き添えは外す）
fn right(l: &str) -> Option<(&str, &str)> {
    let (h, r) = l.split_once('=')?;
    let h = h.trim();
    (h.len() == 1 && h.starts_with(|c: char| c.is_ascii_alphabetic()) && !r.contains(['=', '∈', '<', '>', ','])).then_some((h, r.trim()))
}

/// 「sn は奇関数」の文
fn parity(t: &str) -> Option<String> {
    let (f, w) = t.split_once('は')?;
    let (f, w) = (f.trim(), w.trim());
    let f = f.split_once('(').map_or(f, |p| p.0).trim();
    HEADS.contains(&f).then_some(())?;
    match w {
        "偶関数" => Some(format!("{f} (-u)= {f} (u)")),
        "奇関数" => Some(format!("{f} (-u)=- {f} (u)")),
        _ => None,
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let words = parity(line.trim());
    let t = words.as_deref().unwrap_or(line.trim());
    let given = |l: &&String| l.trim() != t && l.contains("jacobi") && right(l).is_some();
    let named: Vec<(&str, &str)> = sheet.lines.iter().filter(given).filter_map(|l| right(l)).collect();
    let uses_name = named.iter().any(|(n, _)| crate::generic::uses(t, n));
    // y=sn(x) は公式でなくグラフ（母数の書き忘れか、sin の打ち間違い）。どの y でもの等式と読んで「偽」と言わない
    if t.split_once('=').is_some_and(|(l, r)| [l, r].iter().any(|s| matches!(s.trim(), "x" | "y" | "z"))) {
        return Ok(None);
    }
    if !t.contains('=') || !t.contains("jacobi") && !complete(t) && !uses_name {
        return Ok(None);
    }
    if let Some(text) = inverse(t) {
        notes.push("sn⁻¹・cn⁻¹ は逆関数と読み、第 1 種の不完全楕円積分 F(φ | k²) で書きました".into());
        return Ok(Some(text));
    }
    told(t, sheet, &named, notes).transpose()
}

/// 逆関数 $\operatorname{sn}^{-1}(x,k)=F(\arcsin x\mid k^2)$・$\operatorname{cn}^{-1}(x,k)=F(\arccos x\mid k^2)$ の入った文
fn inverse(t: &str) -> Option<String> {
    let mut out = t.to_string();
    let mut hit = false;
    for (head, arc) in [("jacobiSN", "asin"), ("jacobiCN", "acos")] {
        while let Some(k) = out.find(&format!("{head} ^(-1)")) {
            let after = out[k + head.len() + " ^(-1)".len()..].trim_start();
            let end = crate::views::set_of_sets::matching(after).filter(|_| after.starts_with('('))?;
            let (x, m) = match crate::views::set_of_sets::split(&after[1..end], |c| c == ',')[..] {
                [x] => (x, "k"),
                [x, m] => (x, m),
                _ => return None,
            };
            let m = if m.trim() == "m" { "m".to_string() } else { format!("({m})^(2)") };
            let new = format!("{} ellipticF ({arc} ({x}),{m}) {}", &out[..k], &after[end + 1..]);
            out = new;
            hit = true;
        }
    }
    hit.then_some(out)
}

fn told(t: &str, sheet: &Sheet, named: &[(&str, &str)], notes: &mut Vec<String>) -> Option<Result<String, String>> {
    // 名前・関数・曲線を決める行は読まない
    let (left, _) = t.split_once('=')?;
    let left = left.trim();
    if left.len() == 1 && !complete(t) || crate::parser::definition_head(t).is_some_and(|h| h.0.len() == 1) {
        return None;
    }
    // K は、k の積分で決めたものか、決めていないもの
    let elsewhere = sheet.lines.iter().any(|l| l.trim() != t && right(l).is_some_and(|(n, r)| matches!(n, "K" | "E" | "k" | "m") && !(n != "k" && n != "m" && r.contains("@int(") && r.contains('k'))));
    if elsewhere || t.contains(['⇒', '⇔', '∧', '∨', '≠', '<', '>', '≤', '≥', '∣', '⟦', '[']) {
        return None;
    }
    let mut body = t;
    while let Some(r) = body.strip_prefix("@forall(") {
        let end = crate::views::set_of_sets::matching(&body[7..])?;
        let _ = r;
        body = body[7 + end + 1..].trim_start();
    }
    if body.contains(['∈', ';', '∀', '∃']) {
        return None;
    }
    let mut uses = Vec::new();
    // ∫cn u dn u du = sn u: 右辺の微分が中身
    let whole;
    if let Some(r) = body.strip_prefix("@int(") {
        let (v, r) = r.split_once(')')?;
        let end = crate::views::set_of_sets::matching(r.trim_start()).filter(|_| plain(v.trim()))?;
        let (inside, right) = (&r.trim_start()[..=end], r.trim_start()[end + 1..].trim().strip_prefix('=')?);
        let right = right.trim().trim_end_matches("+C").trim_end_matches("+ C");
        whole = format!("@diff({}) ({right})={inside}", v.trim());
        body = &whole;
        notes.push("不定積分は、定数の差を除いて同じかを、右辺の微分で確かめました".into());
    }
    let text = placed(body, &mut uses)?;
    let mut kept = BTreeMap::new();
    for (n, r) in named {
        kept.insert(n.to_string(), placed(r, &mut uses)?);
    }
    let mut laws = Jacobi { uses, parts: BTreeMap::new(), named: kept };
    for u in &laws.uses {
        let e = crate::parser::parse(&u.argument).ok()?;
        for (n, _, c) in linear(&e, &|n, p| p == 0 && plain(n) || n == "K" && p <= 1)? {
            if n.starts_with('K') {
                continue;
            }
            let d = i64::try_from(crate::exact::num::Int::from(c.denominator().clone())).ok().filter(|d| *d <= 8)?;
            let e = laws.parts.entry(n).or_insert(1);
            *e = *e / crate::groups::table::gcd(*e, d) * d;
        }
    }
    let truth = match settled(&text, &laws) {
        Ok(v) => v?,
        Err(e) => return Some(Err(e)),
    };
    // 関数の引数でも母数でもない文字（$s=\operatorname{sn}u$ のつもりの s など）が残れば、偽と言わない
    let scan = crate::generic::Scan::new(&text)?;
    let loose = scan.names().into_iter().find(|n| !n.starts_with("jf") && !matches!(n.as_str(), "k" | "m" | "K" | "E") && !laws.parts.contains_key(n) && !laws.named.contains_key(n));
    if let Some(n) = loose.filter(|_| !truth) {
        let n = crate::expand::screen_name(&n);
        return Some(Ok(answer(Answer { kind: format!("真か偽か、決められません（文字 {n} が決まっていません。{n} = sn u のような行を足してください）"), latex: String::new() })));
    }
    // 値を決めた文字があれば、その値でだけ成り立つかもしれない
    let fixed = laws.parts.keys().map(String::as_str).chain(["k", "m"]).any(|n| sheet.params.contains_key(n));
    if !truth && fixed {
        return None;
    }
    let only = laws.uses.is_empty();
    if only {
        notes.push("K・E は母数 k の完全楕円積分、K'・E' は補母数 k' = √(1 − k²) の完全楕円積分と読みました".into());
    } else {
        notes.push("sn・cn・dn は、母数 k（m と書けば m = k²）のヤコビの楕円関数と読みました。K は第 1 種の完全楕円積分、k' = √(1 − k²)（0 < k < 1）".into());
    }
    let how = if only { "ルジャンドルの関係式と、k での微分の公式で、両辺を同じ形に直しました" } else { "加法公式と sn² + cn² = 1・dn² + k² sn² = 1 で、両辺を同じ形に直しました" };
    let kind = if truth { format!("成り立つ（真）。{how}") } else { format!("一般には成り立たない（偽）。{how}が、等しくなりません") };
    Some(Ok(answer(Answer { kind, latex: String::new() })))
}
