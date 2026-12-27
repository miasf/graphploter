//! 止める文字を書いた偏微分 $\left(\frac{\partial f}{\partial x}\right)_u$・$\frac{\partial f}{\partial x}\Big\vert_u$（熱力学・座標の取り替えの書き方）。
//!
//! 止めるものも、微分する相手も、文字か、同じ引数の関数。$n$ 個の引数の関数 $f$ では $n-1$ 個を止め、連鎖律を解いた形
//! $$\left(\frac{\partial f}{\partial x}\right)_{u}=\frac{\partial(f,u)}{\partial(a,b)}\Big/\frac{\partial(x,u)}{\partial(a,b)}$$
//! （$a,b$ は $f$ の行の引数）で計算する。止めるのがほかの引数そのものなら、ふつうの偏微分。
//! 式のまま書いた $\left(\frac{\partial}{\partial x}f(x,s-x)\right)_s$ は、$s$ を動かさない文字として微分する

use super::spelled::{call, tell, Hit};
use super::{direction, function};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;

/// 引数のどれか 1 つか、同じ引数を持つ関数
enum Quantity {
    Letter(usize),
    /// 書く形 `u(x,y)`
    Function(String),
}

fn quantity(name: &str, letters: &[String], sheet: &Sheet) -> Option<Quantity> {
    if let Some(i) = letters.iter().position(|l| l == name) {
        return Some(Quantity::Letter(i));
    }
    let (own, _) = function(sheet, name)?;
    let same = own.len() == letters.len() && own.iter().all(|l| letters.contains(l));
    same.then(|| Quantity::Function(format!("{}({})", crate::views::written(name), own.iter().map(|l| crate::views::written(l)).collect::<Vec<_>>().join(","))))
}

/// 引数ごとの偏微分（0 は None、1 は空の文）
fn slopes(q: &Quantity, letters: &[String]) -> Vec<Option<String>> {
    (0..letters.len())
        .map(|i| match q {
            Quantity::Letter(k) => (*k == i).then(String::new),
            Quantity::Function(f) => Some(format!("(@diff({}) {f})", crate::views::written(&letters[i]))),
        })
        .collect()
}

/// 行列式の文（1 行目で開く）。0 なら None、1 なら空の文
pub(super) fn determinant(rows: &[Vec<Option<String>>]) -> Option<String> {
    let Some((first, rest)) = rows.split_first() else { return Some(String::new()) };
    let mut terms = Vec::new();
    for (j, c) in first.iter().enumerate() {
        let Some(c) = c else { continue };
        let below: Vec<Vec<Option<String>>> = rest.iter().map(|r| r.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, x)| x.clone()).collect()).collect();
        let Some(d) = determinant(&below) else { continue };
        let product = match (c.is_empty(), d.is_empty()) {
            (true, _) => d,
            (_, true) => c.clone(),
            _ => format!("{c}*{d}"),
        };
        terms.push((j % 2 == 1, product));
    }
    match terms.as_slice() {
        [] => None,
        [(false, t)] => Some(t.clone()),
        _ => Some(format!("({})", terms.iter().map(|(minus, t)| format!("{}{}", if *minus { "-" } else { "+" }, if t.is_empty() { "1" } else { t })).collect::<String>().trim_start_matches('+'))),
    }
}

/// 止める文字の並び `u`・`(y,z)`・`yz`（名前だけ）
fn names(args: &[String]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for a in args {
        let s = Scan::new(a)?;
        for k in 0..s.len_tokens() {
            match s.tok(k)? {
                Tok::Var(v) => out.push(v.clone()),
                Tok::Comma | Tok::LParen | Tok::RParen => {}
                _ => return None,
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

pub(super) fn read(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Hit {
    if !matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "falling" | "restrict" | "submat")) || s.tok(k + 1) != Some(&Tok::LParen) || s.tok(k + 2) != Some(&Tok::Op("diff".into())) {
        return Ok(None);
    }
    let (Some(end), Some(e)) = (s.close(k + 1), s.close(k + 3)) else { return Ok(None) };
    let args = s.arguments(k + 1, end);
    let Some(fixed) = names(&args[1..]) else { return Ok(None) };
    let by = s.arguments(k + 3, e);
    let [by] = by.as_slice() else { return Ok(None) };
    let by = crate::views::unwritten(by.trim());
    if by.is_empty() {
        return Ok(None);
    }
    let shown = |v: &str| crate::expand::screen_name(v);
    let list = fixed.iter().map(|v| shown(v)).collect::<Vec<_>>().join("・");
    // 式のまま: 止める文字と、微分する文字のほかは、決まっている
    let alone = matches!(s.tok(e + 1), Some(Tok::Var(_))) && s.tok(e + 2) == Some(&Tok::Comma);
    let Some(Tok::Var(f)) = s.tok(e + 1).filter(|_| alone) else {
        let body = args[0].splitn(2, ')').nth(1).unwrap_or_default().trim().to_string();
        let Some(b) = Scan::new(&body) else { return Ok(None) };
        let known = |n: &String| *n == by || fixed.contains(n) || super::taken(sheet, n);
        if let Some(n) = b.names().iter().find(|n| !known(n)) {
            return Err(format!("{0} を止めて {1} で微分するとき、{2} がどう動くか決まっていません（{2} も {0} と {1} で書いてください）", list, shown(&by), shown(n)));
        }
        tell(notes, format!("{list} を止めて、{} で微分しました", shown(&by)));
        return Ok(Some((format!("(@diff({}) ({body}))", crate::views::written(&by)), end)));
    };
    // V のように引数の文字そのものなら、止める・微分する関数の引数の並びで
    let own_letters = |n: &String| function(sheet, n).map(|f| f.0);
    let host = std::iter::once(&by).chain(&fixed).filter_map(own_letters).find(|l| l.contains(f));
    let Some(letters) = own_letters(f).or(host) else { return Ok(None) };
    // 点は、f の行の引数の順
    let (at, to) = match call(s, end + 1) {
        Some((a, to)) => match direction::components(&a, letters.len(), sheet) {
            Some(a) => (Some(a), to),
            None => return Err(format!("{} は {} 変数の関数なので、点は {1} つの成分で書いてください", shown(f), letters.len())),
        },
        None => (None, end),
    };
    let read = |v: &String| quantity(v, &letters, sheet).ok_or_else(|| format!("{0} は、{1} の引数（{2}）でも、同じ引数の関数でもないので、止める・微分する相手にできません。{0}({2}) = … の行を足してください", shown(v), shown(f), letters.iter().map(|l| shown(l)).collect::<Vec<_>>().join(", ")));
    let moving = read(&by)?;
    let mut held = fixed.iter().map(read).collect::<Result<Vec<_>, _>>()?;
    let what = read(f)?;
    let own = if let Quantity::Function(t) = &what { t.clone() } else { crate::views::written(f) };
    // 引数だけを書いたとき: 書いていない引数も止まっている
    let only: Option<Vec<usize>> = std::iter::once(&moving).chain(&held).map(|q| if let Quantity::Letter(i) = q { Some(*i) } else { None }).collect();
    if let Some(only) = &only {
        if only[1..].contains(&only[0]) {
            return Err(format!("{0} で微分するのに、{0} を止めています", shown(&by)));
        }
        let rest: Vec<usize> = (0..letters.len()).filter(|i| !only.contains(i)).collect();
        if !rest.is_empty() {
            tell(notes, format!("{} も止めて微分しました", rest.iter().map(|i| shown(&letters[*i])).collect::<Vec<_>>().join("・")));
            held.extend(rest.into_iter().map(Quantity::Letter));
        }
    }
    if held.len() + 1 != letters.len() {
        return Err(format!("{0} は {1} 変数の関数なので、止める文字は {2} つ要ります（{3} つあります）", shown(f), letters.len(), letters.len() - 1, held.len()));
    }
    let point = at.map(|at| letters.iter().zip(&at).map(|(l, a)| format!(",{},{a}", crate::views::written(l))).collect::<String>());
    let text = if only.is_some() {
        format!("@diff({}) {own}", crate::views::written(&by))
    } else {
        let fixed: Vec<_> = held.iter().map(|q| slopes(q, &letters)).collect();
        let with = |q: &Quantity| determinant(&std::iter::once(slopes(q, &letters)).chain(fixed.iter().cloned()).collect::<Vec<_>>());
        let Some(below) = with(&moving) else {
            return Err(format!("{list} を止めると {} も動かないので、この偏微分はありません", shown(&by)));
        };
        let above = with(&what).unwrap_or_else(|| "0".into());
        let above = if above.is_empty() { "1".into() } else { above };
        tell(notes, format!("{list} を止めて、{} で微分しました（{}(…) の引数 {} についての連鎖律を解いた式）", shown(&by), shown(f), letters.iter().map(|l| shown(l)).collect::<Vec<_>>().join(", ")));
        if below.is_empty() { above } else { format!("(({above})/({below}))") }
    };
    Ok(Some((match point {
        Some(p) => format!(" @at({text}{p}) "),
        None => format!("({text})"),
    }, to)))
}
