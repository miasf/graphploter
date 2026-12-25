//! 構造の名前を添字に付ける短い書き方。どれも、隠れたふつうの定義・集合の文に直す（同じ値を、定義の行でも書ける）
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $e_G$・$\operatorname{inv}_G(a)$・$\operatorname{ord}_G(a)$ | 表から作る定数・場合分けの関数 |
//! | $\langle a\rangle_G$ | 元を並べた集合（a の値が変われば作り直す） |
//! | $a\star_GH$・$H\star_Ga$ | $\{a\star h\mid h\in H\}$ |
//! | $a^{\star n}$（`{pow}_(M)(a,n)`） | 値か式の定義（[`super::powers`]） |
//! | $d_X(p,q)$・$B_X(c,r)$・$\bar B_X(c,r)$ | 距離の関数・$\{p\in X\mid d(p,c)<r\}$ |

use super::{dims, inner, laws, letters};
use crate::algebra::eval::{number, open_table, Opened};
use crate::algebra::{hidden, plane, Role, Short, World};
use crate::eval::Params;

/// 引数の数が違うときの誤り
pub(crate) fn usage(short: Short, k: &str) -> String {
    match short {
        Short::Unit => format!("e_{k} は、{k} の単位元です"),
        Short::Inverse => format!("inv_{k}(a) の形で、元を 1 つ書いてください"),
        Short::Order => format!("ord_{k}(a) の形で、元を 1 つ書いてください"),
        Short::Span => format!("⟨a⟩_{k} の形で、元を 1 つ書いてください"),
        Short::Coset(_) => format!("a ⋆_{k} H の形で、元と集合を書いてください"),
        Short::Power => "a^(⋆ n) の形で、元と回数を書いてください".to_string(),
        Short::Distance => format!("d_{k}(p, q) の形で、点を 2 つ書いてください"),
        Short::Ball(_) => format!("B_{k}(c, r) の形で、中心と半径を書いてください"),
    }
}

/// 点の文を成分に分ける（組・点の名前・点を動く文字）
fn components(t: &str, d: usize) -> Result<Vec<String>, String> {
    if d == 1 {
        return Ok(vec![t.to_string()]);
    }
    if let Some(v) = inner(t) {
        return if v.len() == d { Ok(v) } else { Err(format!("点 {t} の成分は {d} 個にしてください")) };
    }
    let name = t.trim();
    if name.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}' | '_')) && name.contains(char::is_alphabetic) {
        return Ok((1..=d).map(|j| format!("{name}_{j}")).collect());
    }
    Err(format!("点 {t} を、成分 {d} 個の組か、点の名前で書いてください"))
}

/// 短い書き方 1 つを、計算エンジンの文に
pub(crate) fn render(world: &World, k: &str, short: Short, args: &[String]) -> Result<String, String> {
    let s = world.source(k)?;
    let ask = |what: Short, arg: &str| world.ask(k, what, arg);
    let d = s.carrier.as_ref().map_or(1, dims);
    Ok(match short {
        Short::Unit => {
            ask(short, "");
            format!("{}(0)", hidden(k, "unit"))
        }
        Short::Inverse => {
            ask(short, "");
            format!("{}({})", hidden(k, "inv"), args[0])
        }
        Short::Order => {
            ask(short, "");
            format!("{}({})", hidden(k, "ord"), args[0])
        }
        Short::Power => {
            let base = components(&args[0], d)?;
            let asked = super::powers::request(&args[1], &base);
            ask(short, &asked);
            format!("{}({})", super::powers::name(k, &asked), base.join(","))
        }
        Short::Span => {
            ask(short, &args[0]);
            span_name(k, &args[0])
        }
        Short::Coset(right) => {
            let f = hidden(k, Role::And.tail());
            let put = if right { format!("q,{}", args[0]) } else { format!("{},q", args[0]) };
            format!("⦃{f}({put})∣q∈{}⦄", args[1])
        }
        Short::Distance => {
            let all: Vec<String> = args.iter().map(|a| components(a, d)).collect::<Result<Vec<_>, _>>()?.concat();
            format!("{}({})", hidden(k, "dist"), all.join(","))
        }
        Short::Ball(closed) => {
            let c = components(&args[0], d)?;
            let vars = letters(&[d]).ok_or("点の成分が多すぎます")?.concat();
            let sign = if closed { "<=" } else { "<" };
            let near = format!("{}({},{}){sign}{}", hidden(k, "dist"), vars.join(","), c.join(","), args[1]);
            // 平面の全部なら、所属の条件は要らない
            let whole = s.carrier.as_ref().is_some_and(|c| plane(&c.text).is_some() && c.text.starts_with('ℝ') || c.text == "ℝ");
            let p = super::packed(&vars);
            if whole { format!("⦃{p}∣{near}⦄") } else { format!("⦃{p}∣({p}∈{})∧({near})⦄", world.set_name(k)?) }
        }
    })
}

fn span_name(k: &str, arg: &str) -> String {
    hidden(k, &format!("span{}", crate::timing::digest(&[&arg])))
}

/// 値を表から、文字 `x` の場合分けの関数にする
pub(crate) fn cases(o: &Opened, f: &dyn Fn(u32) -> Option<String>, x: &str) -> String {
    let v: Vec<String> = (0..o.n as u32).filter_map(|a| Some(format!("{},{x}=({})", f(a)?, o.a.text(a)))).collect();
    if v.is_empty() { "@cases(0,1=0)".into() } else { format!("@cases({})", v.join(";")) }
}

/// 位数: $a^n=e$ となる最小の n
pub(crate) fn order(o: &Opened, t: usize, e: u32, a: u32) -> Option<usize> {
    powers(o, t, e, a).filter(|v| v.last() == Some(&e)).map(|v| v.len())
}

/// $a, a^2, \dots$ を、単位元か、前に出た元に戻るまで（台の外に出たら None）
pub(crate) fn powers(o: &Opened, t: usize, e: u32, a: u32) -> Option<Vec<u32>> {
    let mut out = vec![a];
    let mut x = a;
    while x != e {
        x = o.tables[t][x as usize * o.n + a as usize];
        if x as usize >= o.n {
            return None;
        }
        if out.contains(&x) {
            return Some(out);
        }
        out.push(x);
    }
    Some(out)
}

type Asked = std::collections::BTreeSet<(String, Short, String)>;

/// 短い書き方の使う隠れた定義の行。`src`: ほかの定義の行の全部、`asked`: 読む行の書き方、`others`: ほかの行の書き方（誤りは飛ばす）
pub(crate) fn definitions(src: &str, asked: &Asked, others: &Asked, params: &Params) -> Result<Vec<String>, String> {
    crate::expand::isolated(|| {
        let _defs = crate::expand::install(crate::expand::Defs::parse(src, params));
        let own = |(k, short, arg): &(String, Short, String)| {
            if *short != Short::Power {
                return definition(k, *short, arg, params);
            }
            let s = crate::algebra::world().source(k)?;
            let (line, note) = super::powers::definition(k, &s, arg, params)?;
            note.into_iter().for_each(|n| crate::algebra::tell(k, n));
            Ok(line)
        };
        let mut out: Vec<String> = asked.iter().map(own).collect::<Result<_, String>>()?;
        out.extend(others.difference(asked).filter_map(|(k, short, arg)| definition(k, *short, arg, params).ok()));
        Ok(out)
    })
}

fn definition(k: &str, short: Short, arg: &str, params: &Params) -> Result<String, String> {
    let world = crate::algebra::world();
    let s = world.source(k)?;
    if short == Short::Power {
        return super::powers::definition(k, &s, arg, params).map(|d| d.0);
    }
    let none = || format!("{k} には単位元がありません（e_{k}・ord_{k}・inv_{k} は決まりません）");
    let Some(o) = open_table(k, params)? else { return Err(format!("{k} の演算の表を作っている途中です")) };
    if o.n == 0 {
        // 無限の台は、単位元と、式で出た逆元（文書 43 の OP4）
        let (found, _) = laws::endless(k, &s, params);
        let exact = |name: &str| found.iter().find(|f| f.name == name).and_then(|f| f.exact.clone());
        return match (short, exact("単位元")) {
            (Short::Unit, Some(e)) => Ok(format!("{}(x)=({e})", hidden(k, "unit"))),
            (Short::Unit | Short::Inverse, None) => Err(none()),
            (Short::Inverse, _) => match exact("逆元").filter(|t| !t.starts_with('(') || !t.contains(',')) {
                Some(t) => Ok(format!("{}(a)={t}", hidden(k, "inv"))),
                None => Err(format!("{k} の逆元の式が決まりません（逆元の無い元があるか、この方法では解けません）")),
            },
            _ => Err(format!("ord_{k}・⟨a⟩_{k} は、元が有限個の構造で使えます")),
        };
    }
    let e = laws::unit(&o, 0).ok_or_else(none)?;
    Ok(match short {
        Short::Unit => format!("{}(x)=({})", hidden(k, "unit"), o.a.text(e)),
        Short::Inverse => format!("{}(x)={}", hidden(k, "inv"), cases(&o, &|a| laws::inverse(&o, 0, e, a).map(|b| o.a.text(b)), "x")),
        Short::Order => format!("{}(x)={}", hidden(k, "ord"), cases(&o, &|a| order(&o, 0, e, a).map(|n| n.to_string()), "x")),
        _ => {
            let v = number(arg, params).ok_or_else(|| format!("⟨{arg}⟩_{k} の {arg} は、数かスライダーで決まる元にしてください"))?;
            let a = o.a.index(&crate::algebra::Elem::Num(v)).filter(|a| (*a as usize) < o.n).ok_or_else(|| format!("{arg} は、{k} の台の元ではありません"))?;
            let mut v = powers(&o, 0, e, a).ok_or_else(|| format!("{arg} を {k} の演算で重ねると、台の外に出ます"))?;
            v.sort_unstable();
            format!("{}=⦃q∣q∈⦃{}⦄⦄", span_name(k, arg), v.iter().map(|x| o.a.text(*x)).collect::<Vec<_>>().join(","))
        }
    })
}
