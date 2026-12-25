//! くり返しの冪 $a^{\star n}$（文書 43 の OP5）: 左から順に $((a\star a)\star a)\star\cdots$。
//!
//! 画面の文 `a^(⋆n)` は、[`crate::operations`] が `{pow}_(K)(a,n)` に直す（K は、その演算を持つ組の行。無ければ隠れた組の行）。
//! ここは、その値の隠れた定義を作る。
//!
//! - $n=0$ は単位元、負の $n$ は逆元のくり返し。どちらも、あると決まったときだけ
//! - 底が数なら、数のまま順に計算する。文字の底なら、式のまま重ねて整理する
//! - 結合でない（か、結合が確かめられない）演算では、左から順に掛けたことを注に書く

use super::laws;
use super::solved::{engine, inverse_at, Body, Unit};
use super::transfer;
use crate::algebra::eval::{number, open_table, Opened};
use crate::algebra::{hidden, Source};
use crate::eval::Params;
use crate::exact::commands::expand;
use crate::exact::num::{as_int, Rat};
use crate::exact::term::Term;

/// 冪の指数と、底の成分の、区切り
const CUT: char = '\u{1f}';
/// 重ねた式の長さの上限（文字数）。これを超えたら、途中の値を出さずに断る
const LONG: usize = 4000;

/// 頼みの文: 指数と、底の成分
pub(crate) fn request(n: &str, base: &[String]) -> String {
    std::iter::once(n).chain(base.iter().map(String::as_str)).collect::<Vec<_>>().join(&CUT.to_string())
}

/// 隠れた関数の名前
pub(crate) fn name(k: &str, arg: &str) -> String {
    hidden(k, &format!("pow{}", crate::timing::digest(&[&arg])))
}

/// 指数の値
fn exponent(text: &str, sign: &str, params: &Params) -> Result<i64, String> {
    let bad = || format!("a^({sign} n) の回数 n は、整数（か、整数の値のスライダー・名前）にしてください: {}", text.trim());
    number(text, params).as_ref().and_then(as_int).and_then(|n| i64::try_from(&n).ok()).ok_or_else(bad)
}

/// 値の隠れた定義の行と、読み方の注
pub(crate) fn definition(k: &str, s: &Source, arg: &str, params: &Params) -> Result<(String, Option<String>), String> {
    let sign = crate::operations::shown(&crate::algebra::eval::single_sign(s).to_string());
    let mut parts = arg.split(CUT);
    let written = parts.next().unwrap_or("");
    let n = exponent(written, &sign, params)?;
    crate::algebra::use_sliders(written, params);
    let base: Vec<&str> = parts.collect();
    let letters = ["a", "b", "c"];
    let Some(letters) = letters.get(..base.len()) else { return Err("元の成分が多すぎます（3 個まで）".into()) };
    let head = format!("{}({})", name(k, arg), letters.join(","));
    let set = s.carrier.as_ref().map_or("ℝ".to_string(), |c| c.text.clone());
    let body = Body::read(k, crate::algebra::Role::And.tail(), &set, params).filter(|b| b.size() == base.len());
    // 有限の台の 0 乗・負の冪は、演算の表から。1 回以上なら、台の外の数にも式の値がある
    let table = if n < 1 || body.is_none() { open_table(k, params)?.filter(|o| o.n > 0) } else { None };
    if let Some(o) = table {
        let v = from_table(&o, n, &sign)?;
        return Ok((format!("{head}={}", super::short::cases(&o, &|a| v[a as usize].map(|x| o.a.text(x)), "a")), told_table(&o, n, &sign)));
    }
    let Some(b) = body else { return Err(format!("{sign} の式を、くり返して計算できません（場合分けなどの式は、a {sign} a {sign} a と書いてください）")) };
    let numbers: Option<Vec<Term>> = base.iter().map(|t| number(t, params).map(Term::Num)).collect();
    let start = numbers.clone().unwrap_or_else(|| b.letters(0));
    let e = if n < 1 { Some(unit(&b, &sign, params)?) } else { None };
    let from = match &e {
        Some(e) if n == 0 => return Ok((format!("{head}=({})", engine(e)), None)),
        Some(e) => inverse_at(&b, e, &start, numbers.is_some(), params).map_err(|why| format!("負の回数の冪には、逆元が要ります。{why}"))?,
        None => start,
    };
    let known = b.identity(3) || transfer::carried(&b, params).is_some();
    let v = repeated(&b, &from, n.unsigned_abs(), known).ok_or_else(|| format!("{sign} を {} 回くり返す計算が大きすぎます", n.unsigned_abs()))?;
    let note = (n.abs() > 2 && !known).then(|| {
        let proved = if transfer::counterexample_at(&b, 3, params).is_some() { "結合でないので" } else { "結合が確かめられていないので" };
        order_note(&sign, proved)
    });
    Ok((format!("{head}=({})", engine(&v)), note))
}

fn order_note(sign: &str, why: &str) -> String {
    format!("{sign} は{why}、左から順に掛けました: a^({sign}3) = (a {sign} a) {sign} a")
}

/// 台の単位元
fn unit(b: &Body, sign: &str, params: &Params) -> Result<Vec<Term>, String> {
    match b.unit(params) {
        Unit::Found(u) if b.neutral(&u, params) => Ok(u),
        Unit::None(why) => Err(format!("a^({sign}0) は単位元ですが、{sign} には単位元がありません（{}）", why.replace('⋆', sign))),
        _ => Err(format!("a^({sign}0) は単位元ですが、{sign} の単位元が決まりません")),
    }
}

/// `x` を `n` 回重ねる。結合が分かっていれば、2 倍ずつ
fn repeated(b: &Body, x: &[Term], n: u64, associative: bool) -> Option<Vec<Term>> {
    let numbers = x.iter().all(|t| t.as_rat().is_some());
    let step = |l: &[Term], r: &[Term]| -> Option<Vec<Term>> {
        let v: Vec<Term> = b.at(l, r)?.iter().map(expand).collect();
        // 数の底で値が決まらない（0 で割る）ときも、断る
        (engine(&v).len() <= LONG && (!numbers || v.iter().all(|t| !t.is_number() || !undefined(t)))).then_some(v)
    };
    if associative {
        let (mut out, mut square, mut left): (Option<Vec<Term>>, _, _) = (None, x.to_vec(), n);
        loop {
            if left & 1 == 1 {
                out = Some(match out {
                    None => square.clone(),
                    Some(v) => step(&v, &square)?,
                });
            }
            left >>= 1;
            if left == 0 {
                return out;
            }
            square = step(&square, &square)?;
        }
    }
    let job = crate::timing::job();
    let mut v = x.to_vec();
    for k in 1..n {
        let next = step(&v, x)?;
        // べき等なら、ここから先は同じ
        if next == v {
            break;
        }
        v = next;
        if k % 64 == 0 && job.out_of_time() {
            return None;
        }
    }
    Some(v)
}

fn undefined(t: &Term) -> bool {
    super::solved::denominators(t).iter().any(Term::is_zero)
}

/// 有限の台の、元ごとの冪
fn from_table(o: &Opened, n: i64, sign: &str) -> Result<Vec<Option<u32>>, String> {
    let size = o.n as u32;
    let at = |x: u32, y: u32| Some(o.tables[0][x as usize * o.n + y as usize]).filter(|v| *v < size);
    let e = laws::unit(o, 0);
    if n < 1 && e.is_none() {
        return Err(format!("a^({sign} n) の n が 0 以下のときは単位元が要りますが、この台の {sign} には単位元がありません"));
    }
    let one = |a: u32| -> Option<u32> {
        if n == 0 {
            return e;
        }
        let x = if n > 0 { a } else { laws::inverse(o, 0, e?, a)? };
        // 右から同じ元を掛ける列は、元の数より前にくり返しに入る
        let mut seen = vec![x];
        loop {
            let left = n.unsigned_abs() as usize - 1;
            if left < seen.len() {
                return Some(seen[left]);
            }
            let next = at(*seen.last()?, x)?;
            if let Some(from) = seen.iter().position(|v| *v == next) {
                return Some(seen[from + (left - from) % (seen.len() - from)]);
            }
            seen.push(next);
        }
    };
    Ok((0..size).map(one).collect())
}

fn told_table(o: &Opened, n: i64, sign: &str) -> Option<String> {
    (n.abs() > 2 && o.n <= 64 && !laws::associates(o, 0)).then(|| order_note(sign, "結合でないので"))
}

/// 冪の値（`Table` の代数の文の中。元の番号で）
pub(crate) fn power(size: usize, meet: &dyn Fn(u32, u32) -> u32, e: Option<u32>, x: u32, n: i64) -> Option<u32> {
    if n == 0 {
        return e;
    }
    let from = if n > 0 { x } else { (0..size as u32).find(|&y| Some(meet(x, y)) == e && Some(meet(y, x)) == e)? };
    let mut v = from;
    // 列は size 回までにくり返しに入るので、長い回数は、くり返しの長さで減らす
    let mut seen = vec![v];
    for _ in 1..n.unsigned_abs() {
        v = meet(v, from);
        if let Some(at) = seen.iter().position(|w| *w == v) {
            let left = n.unsigned_abs() as usize - 1;
            return Some(seen[at + (left - at) % (seen.len() - at)]);
        }
        seen.push(v);
    }
    Some(v)
}

/// 整数の値
pub(crate) fn whole(v: &Rat) -> Option<i64> {
    as_int(v).and_then(|n| i64::try_from(&n).ok())
}
