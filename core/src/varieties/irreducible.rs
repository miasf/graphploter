//! 変数が 2 つ以上の多項式の「$f$ は $K[z,w]$ で既約」「可約」の行（$K=\mathbb Q,\mathbb R,\mathbb C,\mathbb Z$）。答えの中身は [`super::factor`]。
//! 変数 1 つの「可約」は、`crate::rings` の「既約」の道の否定として読む。

use super::factor::{factors, Rational};
use super::pieces::{fraction, rational, Pc};
use crate::complex_rows::{Page, Told};
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::views::set_of_sets::name_of;
use crate::views::singular::numbers::{self, Cx};

/// 主張の行: 式の文・体（書いていなければ None）・環の文字・既約だと言っているか
struct Said<'a> {
    f: &'a str,
    base: Option<char>,
    letters: Vec<String>,
    whole: bool,
}

/// `ℂ[z,w]`・`ℂ @gauss(x)`・`ℂ` の、体と文字
fn ring(t: &str) -> Option<(char, Vec<String>)> {
    let base = t.chars().next().filter(|c| "ℚℝℂℤ".contains(*c))?;
    let rest = t[base.len_utf8()..].trim();
    if rest.is_empty() {
        return Some((base, Vec::new()));
    }
    let inner = rest.strip_prefix('[').and_then(|r| r.strip_suffix(']')).or_else(|| rest.strip_prefix("@gauss(").and_then(|r| r.strip_suffix(')')))?;
    let v: Vec<String> = inner.split(',').map(|x| name_of(x.trim())).collect::<Option<_>>()?;
    Some((base, v))
}

fn read(line: &str) -> Option<Said<'_>> {
    let t = line.trim().trim_end_matches('。');
    let t = ["である", "です"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim_end();
    let (t, not) = ["ではない", "でない", "ではありません"].iter().find_map(|w| t.strip_suffix(w)).map_or((t, false), |t| (t.trim_end(), true));
    let t = t.strip_suffix("多項式").or_else(|| t.strip_suffix('元')).unwrap_or(t).trim_end();
    let (t, word) = t.strip_suffix("既約").map(|t| (t, true)).or_else(|| t.strip_suffix("可約").map(|t| (t, false)))?;
    let (f, place) = t.trim_end().trim_end_matches('に').trim_end().rsplit_once('は')?;
    let place = place.trim().trim_start_matches('、').trim();
    let place = ["の中で", "の上で", "上で", "の元として", "において", "の上", "上", "で", "の"].iter().find_map(|w| place.strip_suffix(w)).unwrap_or(place).trim();
    let (base, letters) = if place.is_empty() { (None, Vec::new()) } else { ring(place).map(|(b, v)| (Some(b), v))? };
    let f = f.trim().trim_start_matches("多項式").trim();
    (!f.is_empty()).then_some(Said { f, base, letters, whole: word != not })
}

/// 行の式と文字。名前だけの $f$・$f(z,w)$ は、その定義の行から
fn polynomial(page: &Page, said: &Said) -> Option<(Vec<String>, Pc, Vec<String>)> {
    let head = said.f.split('(').next().unwrap_or("").trim();
    let own = name_of(head).and_then(|n| Some((page.function(&n)?, n)));
    let (body, args, used) = match own {
        Some(((args, body), n)) if said.f == head || said.f.replace(' ', "") == format!("{head}({})", args.join(",")) => (body, args, vec![n]),
        _ => (said.f.to_string(), Vec::new(), Vec::new()),
    };
    let e = page.with(&body, |t| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string()).and_then(|e| crate::expand::expand(&e, page.params))).ok()?;
    let mut found = Vec::new();
    e.collect_vars(&mut found);
    found.retain(|v| !page.params.contains_key(v));
    let mut names = said.letters.clone();
    for v in args.into_iter().chain(found) {
        if !names.contains(&v) {
            // 環に無い文字
            if !said.letters.is_empty() {
                return None;
            }
            names.push(v);
        }
    }
    let p = fraction(&e, &names, page.params)?.poly()?;
    Some((names, p, used))
}

fn joined(v: Vec<(String, u32)>, unit: Option<String>) -> String {
    let one = v.len() == 1 && v[0].1 == 1 && unit.is_none();
    let mut v = v;
    v.sort_by_key(|(t, _)| (t.chars().count(), t.clone()));
    let t: String = v.into_iter().map(|(t, k)| if one || t.chars().count() == 1 { format!("{t}{}", if k == 1 { String::new() } else { crate::rings::ring::raised(k as usize) }) } else { format!("({t}){}", if k == 1 { String::new() } else { crate::rings::ring::raised(k as usize) }) }).collect();
    unit.map_or_else(|| t.clone(), |u| format!("{u}{t}"))
}

/// 掛けて元に戻るときの、残りの定数の文（1 なら None）
fn unit(f: &Pc, whole: &Pc) -> Option<String> {
    use super::field::Field;
    let c = f.t.values().next_back()?.times(&Field::inverse(whole.t.values().next_back()?)?);
    if c == Cx::one() {
        return None;
    }
    let t = super::pieces::number(&c);
    Some(if c == Cx::one().neg() { "−".into() } else if t.contains(['/', '+', ' ', '√']) || t.chars().skip(1).any(|c| c == '−') { format!("({t})") } else { t })
}

/// 体の上の既約な因子の積の文。式が平方根で書けなければ None
pub(super) fn product(f: &Pc, v: &[Rational], base: char, names: &[String]) -> Option<String> {
    let shown: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let text = |p: &Pc| super::pieces::text(p, &shown);
    let mut whole = super::field::Poly::constant(f.n, Cx::one());
    let mut out: Vec<(String, u32)> = Vec::new();
    let mut put = |p: Pc, k: u32| {
        let p = if base == 'ℚ' || base == 'ℤ' { p } else { super::pieces::leading(&p) };
        whole = whole.mul(&p.pow(k));
        out.push((text(&p), k));
    };
    for r in v {
        let own = || super::factor::from_exact(&r.poly).map(&|q: &Rat| Cx::rational(q.clone()));
        let one = match base {
            'ℂ' => r.over_c == 1,
            'ℝ' => r.over_r == 1,
            _ => true,
        };
        if one {
            put(own(), r.times);
            continue;
        }
        let exact: Vec<Pc> = r.parts.iter().map(|p| p.exact.clone()).collect::<Option<_>>().filter(|v: &Vec<Pc>| v.len() == r.over_c)?;
        if base == 'ℂ' {
            exact.into_iter().for_each(|p| put(p, r.times));
            continue;
        }
        // ℝ の上: 共役どうしを掛ける
        let mut left = exact;
        while let Some(p) = left.pop() {
            if p.t.values().all(Cx::is_real) {
                put(p, r.times);
                continue;
            }
            let mate = p.map(&|c: &Cx| Cx { re: c.re.clone(), im: c.im.neg() });
            let k = left.iter().position(|q| *q == mate)?;
            left.remove(k);
            put(p.mul(&mate), r.times);
        }
    }
    let u = unit(f, &whole);
    Some(joined(out, u))
}

fn field(base: char) -> &'static str {
    match base {
        'ℂ' => "ℂ",
        'ℝ' => "ℝ",
        'ℤ' => "ℤ",
        _ => "ℚ",
    }
}

fn number(v: &[Rational], base: char) -> usize {
    v.iter().map(|r| r.times as usize * match base { 'ℂ' => r.over_c, 'ℝ' => r.over_r, _ => 1 }).sum()
}

/// 整数の係数の最大公約数が 1 か（整数でない係数があれば None）
fn primitive(p: &MPoly) -> Option<bool> {
    let mut g = crate::exact::num::Int::ZERO;
    for c in p.t.values() {
        if !c.denominator().is_one() {
            return None;
        }
        g = crate::exact::num::gcd(&g, c.numerator());
    }
    Some(g == crate::exact::num::Int::ONE)
}

pub(super) fn claim(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    if !(line.contains("既約") || line.contains("可約")) || line.contains("vec_F") {
        return None;
    }
    let said = read(line)?;
    let (names, p, used) = polynomial(page, &said)?;
    if names.is_empty() {
        return None;
    }
    let base = said.base.unwrap_or('ℚ');
    let mut told = Told::default();
    told.uses(used);
    told.uses(names_of(page, line));
    if said.base.is_none() {
        told.note("体が書いていないので、ℚ の上で考えました");
    }
    if p.as_constant().is_some() {
        return Some(Err("定数は、既約とも可約とも言いません".into()));
    }
    let done = |truth: bool, why: String, told: Told| Some(Ok((super::verdict(truth == said.whole, &why), told)));
    // 係数が有理数でない式
    let Some(q) = rational(&p).filter(|_| p.t.values().all(|c| c.as_rational().is_some()) || base == 'ℂ') else {
        if base != 'ℂ' {
            let real = p.t.values().all(Cx::is_real);
            return Some(Err(if base == 'ℝ' && real { "係数に平方根のある式が ℝ の上で既約かは、まだ決められません".into() } else { format!("係数に {} の元でない数があります", field(base)) }));
        }
        // ℂ の上の既約な因子の数だけは、どの係数でも決まる
        return match super::factor::count(&p) {
            Some(1) => done(true, "これより次数の低い式の積には書けません".into(), told),
            Some(k) => done(false, format!("ℂ の上で {k} 個以上の因子に分かれます"), told),
            None => Some(Err("計算が大きすぎて、既約かを決められません".into())),
        };
    };
    if names.len() == 1 && said.whole && !line.contains("ではない") {
        // 変数 1 つの「既約」は、環の道が答える
        return None;
    }
    let Some(v) = factors(&q) else { return Some(Err("因数分解の計算が大きすぎて、既約かを決められません".into())) };
    let k = number(&v, base);
    let own = if base == 'ℂ' || p.t.values().all(|c| c.as_rational().is_some()) { &p } else { return None };
    // ℤ の上では、係数の公約数も因子
    if base == 'ℤ' {
        let whole = MPoly { n: p.n, t: p.t.iter().map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect::<Option<_>>()? };
        match primitive(&whole) {
            None => return Some(Err("係数に整数でない数があります".into())),
            Some(false) => return done(false, "係数の最大公約数が 1 でないので、ℤ の上では定数の因子が残ります".into(), told),
            Some(true) => {}
        }
    }
    let text = |b: char| product(own, &v, b, &names);
    let why = if k == 1 {
        "これより次数の低い式の積には書けません".to_string()
    } else {
        text(base).map_or_else(|| format!("{} の上で {k} 個の既約な因子の積です（因子の係数は平方根では書けません）", field(base)), |t| format!("= {t}"))
    };
    // ほかの体の上では
    let other: Vec<String> = ['ℚ', 'ℝ', 'ℂ'].into_iter().filter(|b| *b != if base == 'ℤ' { 'ℚ' } else { base }).map(|b| {
        let n = number(&v, b);
        if n == 1 { format!("{} の上では既約", field(b)) } else { format!("{} の上では{}", field(b), text(b).map_or_else(|| format!(" {n} 個の因子の積"), |t| format!("可約 {t}"))) }
    }).collect();
    told.note(format!("{}（厳密な因数分解）", other.join(" ／ ")));
    done(k == 1, why, told)
}

fn names_of(page: &Page, line: &str) -> Vec<String> {
    crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)).collect()
}
