//! 値が有限個の乱数の、平均・分散・確率を、重みつきの和に直して読む。
//!
//! 標本で計算する道（`views/random.rs`）は、値が実数で、式に決めていない文字が無いときだけ使える。次のときは、和の式にして今までの等式の道へ渡す:
//! - 値に複素数がある: $Z\sim\mathrm{Unif}\{1,i\}$ の $\mathbb E[Z^2]=0$
//! - 分布を $P(X=0)=\tfrac13,\ P(X=2)=\tfrac23$ のように確率で決めた
//! - 決めていない文字がある: 特性関数 $\mathbb E[e^{itX}]=\cos t$

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::body::Scan;
use crate::eval::Params;
use crate::parser::{Rel, Tok};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 値が有限個の分布 1 つ
#[derive(Clone)]
struct Law {
    name: String,
    /// 確率と値の文
    atoms: Vec<(String, String)>,
    /// 今までの標本の道では扱えない（値が複素数・確率で決めた）
    only_here: bool,
}

thread_local! {
    /// 分布を決めた行の文と、種類の文・名前
    static SHOWN: RefCell<Vec<(String, String, String)>> = const { RefCell::new(Vec::new()) };
}

/// 二項分布を値の表にする回数の上限（これより多い値の和は、標本の道のほうが向く）
const TRIALS: usize = 30;

fn capital(name: &str) -> bool {
    let n = name.trim();
    n.chars().next().is_some_and(char::is_uppercase) && n.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_')
}

/// `P(X=1)=P(X=-1)=1/2` の行の、名前・値の並びと確率
fn table(line: &str) -> Option<(Vec<(String, String)>, String)> {
    let mut rest = line.trim();
    let mut found = Vec::new();
    while let Some(r) = rest.strip_prefix("@prob(@cases(1,") {
        let (inside, after) = r.split_once(";0))")?;
        let (name, value) = inside.split_once('=')?;
        if !capital(name) || value.contains(['=', '<', '>', ',', ';', '@']) {
            return None;
        }
        found.push((name.trim().to_string(), value.trim().to_string()));
        rest = after.trim_start().strip_prefix('=')?.trim_start();
    }
    (!found.is_empty() && !rest.is_empty() && !rest.contains(['=', '<', '>', '@', '≠', '≤', '≥'])).then(|| (found, rest.to_string()))
}

/// `X∼U⦃1,2,3⦄`・`X∼(1,2,3)`・`X∼{Ber}(p)`・`X∼{Bin}(n,p)` の名前と、確率・値
fn declared(line: &str) -> Option<(String, Vec<(String, String)>)> {
    let (left, right) = line.split_once('∼')?;
    let (left, right) = (left.trim(), right.trim());
    if !capital(left) || right.contains(['∼', '=', '∣']) {
        return None;
    }
    let split = |t: &str| -> Option<Vec<String>> {
        let t = format!("({t})");
        let s = Scan::new(&t)?;
        Some(s.arguments(0, s.close(0)?))
    };
    let listed = |t: &str| t.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).map(str::to_string);
    let round = |t: &str| t.trim_start().strip_prefix('(').and_then(|t| t.strip_suffix(')')).map(str::to_string);
    let after = |t: &'static str| right.strip_prefix(t).map(str::trim_start);
    let even = listed(right).or_else(|| round(right)).or_else(|| after("U").and_then(listed)).or_else(|| after("U").and_then(round).filter(|t| split(t).is_some_and(|v| v.len() > 2)));
    if let Some(values) = even.and_then(|t| split(&t)) {
        let n = values.len();
        return Some((left.into(), values.into_iter().map(|v| (format!("(1/{n})"), v)).collect()));
    }
    if let Some(p) = after("{Ber}").and_then(round) {
        return Some((left.into(), vec![(format!("(1-({p}))"), "0".into()), (format!("({p})"), "1".into())]));
    }
    let args = after("{Bin}").and_then(round).and_then(|t| split(&t)).filter(|a| a.len() == 2)?;
    let n: usize = args[0].trim().parse().ok().filter(|n| *n <= TRIALS)?;
    let p = &args[1];
    let mut ways = 1u64;
    let mut out = Vec::new();
    for k in 0..=n as u64 {
        out.push((format!("({ways}*({p})^({k})*(1-({p}))^({}))", n as u64 - k), k.to_string()));
        ways = ways * (n as u64 - k) / (k + 1);
    }
    Some((left.into(), out))
}

fn number(text: &str, params: &Params) -> Option<num_complex::Complex64> {
    crate::equation::eval_constant_complex(text, params).ok()
}

fn laws(lines: &[&str], params: &Params) -> Vec<Law> {
    let mut out: Vec<Law> = Vec::new();
    for l in lines {
        if let Some((name, atoms)) = declared(l) {
            if out.iter().any(|x| x.name == name) || atoms.iter().any(|a| number(&a.1, params).is_none()) {
                continue;
            }
            let only_here = atoms.iter().any(|a| number(&a.1, params).is_some_and(|v| v.im != 0.0));
            out.push(Law { name, atoms, only_here });
        }
    }
    // 分布の行 X∼… のほか、量の行 Z=(X−3)² で決めた名前の P(Z=1)=1/6 は、分布の表の一部でなく、確かめる等式
    let quantity = |l: &&&str| table(l).is_none() && l.contains('=');
    let known: BTreeSet<String> =
        lines.iter().filter_map(|l| l.split_once('∼')).map(|(l, _)| l.trim().to_string()).chain(lines.iter().filter(quantity).filter_map(|l| super::left_name(l))).chain(lines.iter().flat_map(|l| crate::views::random::given::named(l))).collect();
    let mut tables: Vec<Law> = Vec::new();
    // 分布を ∼ で決めた乱数の $P(X=k)=\binom nkp^k(1-p)^{n-k}$ は、分布の定義でなく主張
    let told = |n: &str| lines.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| h.trim() == n));
    for (found, p) in lines.iter().filter_map(|l| table(l)).filter(|t| !told(&t.0[0].0)) {
        for (name, v) in found.into_iter().filter(|(n, _)| !known.contains(n)) {
            let atom = (format!("({p})"), v);
            match tables.iter_mut().find(|t| t.name == name) {
                Some(t) if t.atoms.contains(&atom) => {}
                Some(t) => t.atoms.push(atom),
                None => tables.push(Law { name, atoms: vec![atom], only_here: true }),
            }
        }
    }
    out.extend(tables);
    out
}

/// 分母の小さい分数か、小数の文
fn fraction(v: f64) -> String {
    match (2..=60).find(|d| (v * f64::from(*d)).fract().abs().min(1.0 - (v * f64::from(*d)).fract().abs()) < 1e-12) {
        Some(d) if v.fract() != 0.0 => format!("{}/{d}", crate::critical::num_text((v * f64::from(d)).round())),
        _ => crate::critical::num_text(v),
    }
}

/// 確率の和
fn total(law: &Law, params: &Params) -> Option<f64> {
    law.atoms.iter().map(|a| number(&a.0, params).map(|v| v.re)).sum()
}

/// 行の中の `E[…]`・`@mean(…)`・`{Var} (…)`・`@prob(…)` を 1 つ、和の式に
fn opened(line: &str, laws: &[Law], lines: &[&str], params: &Params) -> Option<(String, String)> {
    let scan = Scan::new(line)?;
    let taken = |n: &str| params.contains_key(n) || lines.iter().any(|l| *l != line.trim() && super::left_name(l).as_deref() == Some(n));
    for k in 0..scan.len_tokens() {
        let what = match scan.tok(k)? {
            Tok::Var(v) if v == "E" && !taken("E") => 'E',
            Tok::Var(v) if v == "Var" && !taken("Var") => 'V',
            Tok::Op(o) if o == "mean" => 'E',
            Tok::Op(o) if o == "prob" => 'P',
            // キュムラント κ_3(X)（字句は kappa3 の 1 つの名前。平均のまわりのモーメントの式で書ける 6 次まで）
            Tok::Var(v) if v.strip_prefix("kappa").is_some_and(|d| matches!(d, "1" | "2" | "3" | "4" | "5" | "6")) && !taken(v) && !taken("kappa") => v.chars().last().unwrap_or('1'),
            _ => continue,
        };
        if !matches!(scan.tok(k + 1), Some(Tok::LParen | Tok::LBracket)) {
            continue;
        }
        let Some(close) = scan.close(k + 1) else { continue };
        let body = scan.chars(scan.end(k + 1), scan.start(close));
        if body.contains('∣') {
            continue;
        }
        let inner = Scan::new(&body)?;
        // 中の E[D] から先に（E[(D−E[D])²]）
        let nested = |j: usize| matches!(inner.tok(j), Some(Tok::Op(o)) if o == "mean" || o == "prob") || matches!((inner.tok(j), inner.tok(j + 1)), (Some(Tok::Var(v)), Some(Tok::LParen | Tok::LBracket)) if v == "E" || v == "Var" || v == "Cov");
        if (0..inner.len_tokens()).any(nested) {
            continue;
        }
        let names = inner.names();
        let random: Vec<&String> = names.iter().filter(|n| lines.iter().any(|l| l.split_once('∼').is_some_and(|(a, _)| a.split(',').any(|a| a.trim() == **n))) || laws.iter().any(|l| l.name == **n)).collect();
        let [name] = random[..] else { continue };
        let Some(law) = laws.iter().find(|l| l.name == *name) else { continue };
        // 量だけの行 E[s^X] は、文字を横軸にした曲線（views/random/given/rows.rs）。複素数の入る E[e^{itX}] はここで開く
        let alone = what == 'E' && !law.only_here && k == 0 && close + 1 == scan.len_tokens() && !(0..inner.len_tokens()).any(|j| inner.tok(j) == Some(&Tok::Const(crate::parser::Constant::I)));
        if alone {
            continue;
        }
        // 決めていない文字 s の残る等式 E[s^X]=(1/2+s/2)^2 は、文字に値を入れて両辺を比べる道（views/random/）が読む
        let letter = |n: &&String| *n != name && !params.contains_key(*n) && !matches!(n.as_str(), "e" | "i" | "pi") && crate::equation::coord_index(n).is_none() && !crate::equation::is_param_var(n) && !taken(n);
        if what == 'E' && !law.only_here && k == 0 && names.iter().any(|n| letter(&n)) && !(0..inner.len_tokens()).any(|j| inner.tok(j) == Some(&Tok::Const(crate::parser::Constant::I))) {
            continue;
        }
        let free = names.iter().any(|n| n != name && !params.contains_key(n) && !matches!(n.as_str(), "e" | "i" | "pi") && crate::equation::coord_index(n).is_none() && !taken(n));
        if !(law.only_here || free && what != 'P') || total(law, params).is_none_or(|s| (s - 1.0).abs() > 1e-9) {
            continue;
        }
        let sum = |wrap: &dyn Fn(&str) -> String| law.atoms.iter().map(|(p, v)| format!("{p}*{}", wrap(&super::letters::put(&inner, name, v)))).collect::<Vec<_>>().join("+");
        let mean = sum(&|t| format!("({t})"));
        let text = match what {
            'V' => format!("({}-abs({mean})^(2))", sum(&|t| format!("abs({t})^(2)"))),
            '2'..='6' => {
                let c = |j: u32| format!("({})", sum(&|t| format!("(({t})-({mean}))^({j})")));
                match what {
                    '2' => c(2),
                    '3' => c(3),
                    '4' => format!("({}-3{}^(2))", c(4), c(2)),
                    '5' => format!("({}-10{}{})", c(5), c(3), c(2)),
                    _ => format!("({}-15{}{}-10{}^(2)+30{}^(3))", c(6), c(4), c(2), c(3), c(2)),
                }
            }
            _ => format!("({mean})"),
        };
        return Some((format!("{}{text}{}", scan.chars(0, scan.start(k)), scan.chars(scan.end(close), scan.len())), name.clone()));
    }
    None
}

/// 行を書き直し、使った乱数の名前を返す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Vec<String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    let mut used = Vec::new();
    if !src.lines().chain(rows.iter().map(String::as_str)).any(|l| l.contains('∼') || l.contains("@prob(@cases(1,")) {
        return used;
    }
    let whole: Vec<String> = src.lines().map(str::to_string).chain(rows.iter().cloned()).collect();
    let lines: Vec<&str> = whole.iter().map(|l| l.trim()).collect();
    let laws = laws(&lines, params);
    if laws.is_empty() {
        return used;
    }
    for r in rows.iter_mut() {
        let told = |n: &String| lines.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| h.trim() == n));
        let mine = table(r).map(|t| t.0[0].0.clone()).filter(|n| !told(n)).or_else(|| declared(r).map(|d| d.0));
        if let Some(name) = mine {
            if let Some(law) = laws.iter().find(|l| l.name == name && l.only_here) {
                let show = |t: &str| number(t, params).map_or(t.to_string(), |v| if v.im == 0.0 { fraction(v.re) } else { crate::discrete::complex_text(v) });
                let list = law.atoms.iter().map(|(p, v)| format!("P({name} = {}) = {}", show(v), show(p))).collect::<Vec<_>>().join("、");
                let kind = match total(law, params) {
                    Some(s) if (s - 1.0).abs() <= 1e-9 => format!("{name} の分布（{list}）"),
                    Some(s) => format!("{name} の分布の一部（{list}）。確率の和が {} なので、まだ分布は決まりません", crate::critical::num_text(s)),
                    None => format!("{name} の分布（{list}）"),
                };
                SHOWN.with(|s| s.borrow_mut().push((r.trim().to_string(), kind, name)));
            }
            continue;
        }
        for _ in 0..16 {
            let Some((new, name)) = opened(r, &laws, &lines, params) else { break };
            *r = new;
            used.push(name);
        }
    }
    used
}

/// 分布を決めた行（`views::SHAPES`）
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let shown = SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == row.source.trim()).cloned());
    let Some((_, kind, name)) = shown else { return Ok(Shaped::No) };
    crate::views::note_sliders(row.source, row.params);
    crate::expand::mark_def_line(&name, Some(kind.clone()));
    Ok(Shaped::Scene(Scene::new(kind)))
}

/// 等号 1 つだけの文か（ほかの入口も使う）
pub(super) fn one_equation(scan: &Scan) -> Option<usize> {
    let mut at = (0..scan.len_tokens()).filter(|k| scan.around(*k).is_empty() && matches!(scan.tok(*k), Some(Tok::Rel(_))));
    let k = at.next().filter(|k| scan.tok(*k) == Some(&Tok::Rel(Rel::Eq)))?;
    at.next().is_none().then_some(k)
}
