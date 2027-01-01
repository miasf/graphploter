//! 正の文字の対数だけの式を、対数の値の文字の式に直す: $a>1,\ b>1$ の下の $\log_ab+\log_ba\ge2$ は、
//! $u=\ln a>0,\ v=\ln b>0$ と置くと $\frac vu+\frac uv\ge2$。
//!
//! 対数の底と中身が、条件のある文字の積・累乗（と正の数の倍）のときだけ。条件は $a>1$・$0<a<1$・$a>0$・$a\ne1$ の形だけ。
//! ほかの条件があれば読まない（条件を 1 つも落とさない）。$a=e^u$ は 1 対 1 なので、書き直した文は元の文と同じ意味

use super::names;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, split};

/// 文字ごとの指数
type Powers = Vec<(String, i64)>;

/// 積・累乗だけの式
fn monomial(e: &Expr, times: i64, out: &mut Powers) -> Option<()> {
    match e {
        Expr::Num(v) if *v == 1.0 => {}
        Expr::Var(n) => match out.iter_mut().find(|p| p.0 == *n) {
            Some(p) => p.1 += times,
            None => out.push((n.clone(), times)),
        },
        Expr::Bin(BinOp::Mul, a, b) => {
            monomial(a, times, out)?;
            monomial(b, times, out)?;
        }
        Expr::Bin(BinOp::Div, a, b) => {
            monomial(a, times, out)?;
            monomial(b, -times, out)?;
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = match &**k {
                Expr::Num(v) => *v,
                Expr::Neg(v) => match &**v {
                    Expr::Num(v) => -*v,
                    _ => return None,
                },
                _ => return None,
            };
            if k.fract() != 0.0 || k.abs() > 50.0 {
                return None;
            }
            monomial(a, times * k as i64, out)?;
        }
        _ => return None,
    }
    Some(())
}

/// 文字の符号: 1（a>1）・−1（0<a<1）・0（a>0 だけ）と、1 でないと書いてあるか
struct Letter {
    name: String,
    sign: i32,
    apart: bool,
    positive: bool,
}

fn condition(line: &str, letters: &mut Vec<Letter>) -> Option<()> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace('≥', ">=").replace('≤', "<=");
    let [name] = names(&t).try_into().ok()?;
    let name: String = name;
    let k = letters.iter().position(|l| l.name == name).unwrap_or_else(|| {
        letters.push(Letter { name: name.clone(), sign: 0, apart: false, positive: false });
        letters.len() - 1
    });
    let l = &mut letters[k];
    if t == format!("{name}≠1") {
        l.apart = true;
    } else if t == format!("0<{name}<1") || t == format!("1>{name}>0") {
        (l.sign, l.apart, l.positive) = (-1, true, true);
    } else {
        let v: f64 = t.strip_prefix(&format!("{name}>")).map(|v| v.trim_start_matches('=')).or_else(|| t.strip_suffix(&format!("<{name}")))?.parse().ok()?;
        if v > 1.0 || v == 1.0 && !t.contains(">=") {
            (l.sign, l.apart, l.positive) = (1, true, true);
        } else if v == 0.0 && !t.contains(">=") {
            l.positive = true;
        } else {
            return None;
        }
    }
    Some(())
}

/// 対数 `@logbase(a) b`・`ln b`・`log b` の中身の終わり（字の番号）
fn operand(text: &str) -> Option<(String, usize)> {
    let t = text.trim_start();
    let skip = text.len() - t.len();
    // ln xy の中身は、読む側と同じ xy（文字の積の全部）
    let run = t.chars().take_while(|c| c.is_ascii_lowercase()).count();
    if run > 1 && !t[run..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '^' | '!' | '(' | '\'')) {
        let whole = crate::parser::parse(&format!("ln {}", &t[..run])).ok()?;
        let Expr::Call(crate::functions::Func::Ln, v) = &whole else { return None };
        let mut inside = Vec::new();
        v.first()?.collect_vars(&mut inside);
        return (inside.len() == run).then(|| (t[..run].to_string(), skip + run));
    }
    let mut end = if t.starts_with('(') { matching(t)? + 1 } else { t.chars().next().filter(|c| c.is_alphanumeric())?.len_utf8() };
    if let Some(r) = t[end..].strip_prefix("^(") {
        end += 1 + matching(&format!("({r}"))? + 1;
    }
    // ln ab・ln a_1 のように、どこまでが中身か決まらない続き方は読まない
    if t[end..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '^' | '!' | '(' | '\'')) {
        return None;
    }
    Some((t[..end].to_string(), skip + end))
}

/// 条件の行と、この行を、対数の値の文字の文に。`loose` なら、底 10 の対数も自然対数の 1/k 倍（k は決めていない正の文字）にする。
/// どの k でも成り立てば元の文も成り立つが、逆は言えないので、「真」だけを使うとき
pub(super) fn rewritten(row: &str, conditions: &[String], loose: bool) -> Option<(Vec<String>, String)> {
    if !["@logbase(", "ln", "log"].iter().any(|w| row.contains(w)) || row.contains([',', '⦃', '⟦', ';', '∈', '⇒', '⇔', '_', '…']) || conditions.is_empty() {
        return None;
    }
    let mut letters = Vec::new();
    for c in conditions.iter().flat_map(|c| split(c, |c| c == ',')) {
        condition(c, &mut letters)?;
    }
    if letters.iter().any(|l| !l.positive) || letters.len() > 4 {
        return None;
    }
    // 使っていない文字
    let busy = names(row);
    let fresh: Vec<String> = ["u", "v", "s", "t", "p", "q", "g", "h"].iter().map(|n| n.to_string()).filter(|n| !busy.contains(n) && !letters.iter().any(|l| l.name == *n)).collect();
    let linear = |text: &str| -> Option<String> {
        let mut powers = Vec::new();
        monomial(&crate::parser::parse(text).ok()?, 1, &mut powers)?;
        let terms = powers.iter().filter(|p| p.1 != 0).map(|(n, k)| {
            let j = letters.iter().position(|l| l.name == *n)?;
            let sign = if letters[j].sign < 0 { -1 } else { 1 };
            Some(format!("({})*{}", k * sign, fresh.get(j)?))
        });
        let terms = terms.collect::<Option<Vec<_>>>()?;
        (!terms.is_empty()).then(|| format!("({})", terms.join("+")))
    };
    let (mut out, mut rest) = (String::new(), row);
    let mut ten = false;
    let mut ground: Option<String> = None;
    loop {
        let found = ["@logbase(", "ln", "log"].iter().filter_map(|w| rest.find(w).map(|k| (k, *w))).min_by_key(|f| f.0);
        let Some((k, w)) = found else { break };
        // 名前の中の log
        if rest[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '{' | '_')) && w != "@logbase(" {
            return None;
        }
        out += &rest[..k];
        rest = &rest[k + w.len()..];
        let base = if w == "@logbase(" {
            let end = matching(&format!("({rest}"))? - 1;
            let text = rest[..end].trim().to_string();
            rest = &rest[end + 1..];
            // 数の底 2 は、底 10 と同じに扱う（1 種類だけのとき）
            match text.parse::<f64>() {
                Ok(v) if loose && v > 1.0 && !row.contains("ln") && !row.contains("log ") && ground.as_ref().map_or(true, |g| *g == text) => {
                    ground = Some(text);
                    ten = true;
                    Some("k".to_string())
                }
                Ok(_) => return None,
                Err(_) => Some(linear(&text)?),
            }
        } else {
            None
        };
        let (inner, used) = operand(rest)?;
        rest = &rest[used..];
        let top = linear(&inner)?;
        out += &match base {
            Some(b) => format!("(({top})/({b}))"),
            // 底 10 と自然対数は、両辺に同じ倍率が掛かる形のこともあるが、真偽が変わる式もあるので、自然対数だけ
            None if w == "ln" => top,
            None if loose && !row.contains("ln") && ground.is_none() => {
                ten = true;
                format!("(({top})/(k))")
            }
            None => return None,
        };
    }
    out += rest;
    // 対数の外に残った文字があれば、置き換えきれていない
    if names(&out).iter().any(|n| letters.iter().any(|l| l.name == *n) || !fresh.contains(n) && !(ten && n == "k")) || ten && busy.iter().any(|n| n == "k") {
        return None;
    }
    let mut given: Vec<String> = letters.iter().zip(&fresh).filter_map(|(l, f)| if l.sign != 0 { Some(format!("{f}>0")) } else if l.apart { Some(format!("{f}≠0")) } else { None }).collect();
    if ten {
        given.push("k>0".into());
    }
    Some((given, out))
}

/// 条件の行のある、対数だけの主張。範囲の付いた ∀ の文にして調べる
pub(super) fn read(line: &str, others: &[&str], sheet: &crate::textbook::Sheet) -> Option<String> {
    if !["@logbase(", "ln", "log"].iter().any(|w| line.contains(w)) || !line.contains(['=', '<', '>', '≤', '≥', '≠']) {
        return None;
    }
    let own = names(line);
    // 座標の行は、図を描く（真偽は注で）
    if own.is_empty() || own.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") || sheet.params.contains_key(n) || sheet.names(n)) {
        return None;
    }
    let conditions: Vec<String> = others.iter().filter(|l| names(l).iter().any(|n| own.contains(n))).map(|l| l.to_string()).collect();
    let (given, claim) = rewritten(line, &conditions, false)?;
    let heads: String = names(&claim)
        .iter()
        .map(|n| {
            let range = if given.contains(&format!("{n}>0")) { "∈(0,∞)" } else if given.contains(&format!("{n}≠0")) { "∈(-∞,0)∪(0,∞)" } else { "" };
            format!("@forall({n}{range}) ")
        })
        .collect();
    let said = crate::expand::isolated(|| {
        crate::expand::clear_kind();
        crate::judge::statement_row(&format!("{heads}({claim})"), sheet.params)?.ok()?;
        crate::expand::kind_label()
    })?;
    if said.starts_with("成り立つ（真）") {
        return super::told("成り立つ（真）（上の行を条件に、文字の対数 ln を 1 つの文字に置いて調べました）".into());
    }
    said.starts_with("成り立たない（偽）").then(|| super::told("成り立たない（偽）（上の行を条件に、文字の対数 ln を 1 つの文字に置いて調べました）".into())).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logarithms_become_letters() {
        let given = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (c, r) = rewritten("@logbase(a) b + @logbase(b) a>=2", &given(&["a>1", "b>1"]), false).unwrap();
        assert_eq!(c, ["u>0", "v>0"]);
        assert_eq!(r, "((((1)*v))/(((1)*u))) + ((((1)*u))/(((1)*v)))>=2");
        // 0<a<1 の対数は負
        assert_eq!(rewritten("@logbase(a) b<0", &given(&["0<a<1", "b>1"]), false).unwrap().1, "((((1)*v))/(((-1)*u)))<0");
        // 条件の無い文字・対数の外の文字・読めない条件
        assert!(rewritten("@logbase(a) b=1", &given(&["a>1"]), false).is_none());
        assert!(rewritten("a @logbase(a) b=1", &given(&["a>1", "b>0"]), false).is_none());
        assert!(rewritten("@logbase(a) b=1", &given(&["a>1", "b>0", "a+b=3"]), false).is_none());
        assert!(rewritten("ln ab=ln a+ln b", &given(&["a>0", "b>0"]), false).is_some());
        assert!(rewritten("ln a^(b)=b ln a", &given(&["a>0", "b>0"]), false).is_none());
        assert_eq!(rewritten("@logbase(2) a+@logbase(2) b=@logbase(2) ab", &given(&["a>0", "b>0"]), true).unwrap().0, ["k>0"]);
        assert!(rewritten("@logbase(2) a=@logbase(3) a", &given(&["a>0"]), true).is_none());
        // 底 10 は、真だけを使うとき
        assert!(rewritten("log a=1", &given(&["a>0"]), false).is_none());
        assert_eq!(rewritten("log (ab)=log a+log b", &given(&["a>0", "b>0"]), true).unwrap().0, ["k>0"]);
    }
}
