//! 相関のあるブラウン運動（文書 36 の RG9）: $dW_t\,dB_t=\rho\,dt$ の行と $(W,B)\sim\operatorname{Brown}(\rho)$。
//!
//! 独立なブラウン運動 $B^\perp$ を足して $B_t=\rho W_t+\sqrt{1-\rho^2}\,B^\perp_t$ と書き直す（3 つ以上なら相関の行列のコレスキー分解）。書き直した後は、
//! 独立なブラウン運動の式だけなので、道・確率微分方程式・$\int f\,dB$・$[W,B]_t$・平均と共分散がどれも今までの道で出る。
//!
//! $dW_t\,dB_t=\rho\,dt$ が「決める行」になるのは、W と B が 1 つの行 $W,B\sim\operatorname{Brown}$ で独立と決まっておらず、ほかの行の式でもなく、
//! 右辺が 0・$dt$ だけでないとき。ほかは、今までどおり真偽を答える等式

use super::super::sde;
use super::super::{split_args, unwritten};
use super::{decided, matching};
use crate::eval::Params;

/// 2 つのブラウン運動と、相関の文
#[derive(Debug, Clone, PartialEq)]
pub(in crate::views) struct Pair {
    pub names: [String; 2],
    pub rho: String,
}

/// ブラウン運動の名前になる 1 文字（と番号）
fn name(text: &str) -> Option<String> {
    let n = unwritten(text.trim().trim_end_matches("_(t)").trim());
    (n.starts_with(|c: char| c.is_ascii_uppercase()) && n[1..].chars().all(|c| c.is_ascii_digit())).then_some(n)
}

/// `(W,B)∼{Brown}(rho)`
fn declared(line: &str) -> Option<Pair> {
    let (left, right) = line.split_once('∼')?;
    let right = right.trim();
    let open = right.find('(')?;
    if !matches!(right[..open].trim().trim_matches(['{', '}']), "Brown" | "Brownian" | "Wiener" | "BM") {
        return None;
    }
    let rho = right[open..].strip_prefix('(')?.strip_suffix(')')?.trim();
    let left = left.trim();
    let inside = left.strip_prefix('(').and_then(|l| l.strip_suffix(')')).unwrap_or(left);
    let [a, b] = split_args(inside)?.iter().map(|a| name(&a.text)).collect::<Option<Vec<_>>>()?.try_into().ok()?;
    (a != b && !rho.is_empty() && split_args(rho)?.len() == 1).then(|| Pair { names: [a, b], rho: rho.into() })
}

/// `dW_(t) dB_(t)=rho dt`
fn product(line: &str) -> Option<Pair> {
    let (left, right) = line.split_once('=')?;
    let mut rest = left.trim();
    let mut names = Vec::new();
    while !rest.is_empty() {
        let t = rest.strip_prefix('d')?.trim_start();
        let end = t.find("_(t)")?;
        names.push(name(&t[..end])?);
        rest = t[end + 4..].trim_start();
    }
    let [a, b]: [String; 2] = names.try_into().ok()?;
    let right = right.trim();
    let rho = right.strip_suffix('t')?.trim_end().strip_suffix('d')?.trim();
    // 係数の中に、時刻・ほかの微分・関係が無いこと
    let toks = crate::parser::tokenize(rho).ok()?;
    let plain = toks.iter().all(|t| !matches!(&t.tok, crate::parser::Tok::Rel(_)) && !matches!(&t.tok, crate::parser::Tok::Var(v) if matches!(v.as_str(), "t" | "d" | "x" | "y" | "z")));
    let balanced = rho.matches('(').count() == rho.matches(')').count();
    (a != b && !rho.is_empty() && plain && balanced && !rho.ends_with(['+', '-', '*', '/', '^', '_'])).then(|| Pair { names: [a, b], rho: rho.into() })
}

/// 直した宣言の行 `W,{Bperp}∼{Brown}(W,B,rho)` の、組
pub(in crate::views) fn canonical(line: &str) -> Option<Pair> {
    let (_, right) = line.split_once('∼')?;
    let args = split_args(right.trim().strip_prefix("{Brown}(")?.strip_suffix(')')?)?;
    let [a, b, rho] = args.as_slice() else { return None };
    Some(Pair { names: [unwritten(a.text.trim()), unwritten(b.text.trim())], rho: rho.text.trim().into() })
}

/// 数に決まる文の値
fn number(text: &str, params: &Params) -> Option<f64> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    super::random::constant(&e, params)
}

/// 独立な相手の名前
fn other(n: &str) -> String {
    format!("{n}perp")
}

/// 相関の行があれば、一覧の行と、これから読む行を、独立なブラウン運動の式に直す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let own: Vec<String> = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(own.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()).collect();
    if !lines.iter().any(|l| l.starts_with('d') && l.contains("_(t)") || l.starts_with('(') && l.contains('∼')) {
        return None;
    }
    // 1 つの行で並べて決めた名前は独立
    let together: Vec<Vec<String>> = lines.iter().filter_map(|l| sde::wieners(l)).collect();
    let (states, _) = sde::named_processes(&lines);
    let alone = |n: &str| together.iter().any(|t| t.len() == 1 && t[0] == n);
    let settled = |n: &str| states.iter().any(|s| s == n) || params.contains_key(n) || decided(n, &lines, params) && !alone(n);
    let read = |l: &str| -> Option<Pair> {
        if let Some(p) = declared(l) {
            return Some(p);
        }
        let p = product(l)?;
        let independent = together.iter().any(|t| p.names.iter().all(|n| t.contains(n)));
        (!independent && !p.names.iter().any(|n| settled(n)) && number(&p.rho, params) != Some(0.0)).then_some(p)
    };
    let mut pairs: Vec<(String, Pair)> = Vec::new();
    for l in &lines {
        if let Some(p) = read(l) {
            // 同じ 2 つの相関を 2 回決めたら、初めの行
            if !pairs.iter().any(|q| q.0 == *l || q.1.names.iter().all(|n| p.names.contains(n))) {
                pairs.push((l.to_string(), p));
            }
        }
    }
    if pairs.is_empty() {
        return None;
    }
    // 相関でつながった名前の並びと、コレスキー分解の文
    let mut names: Vec<String> = Vec::new();
    for (_, p) in &pairs {
        names.extend(p.names.iter().filter(|n| !names.contains(n)).cloned().collect::<Vec<_>>());
    }
    let rho = |i: usize, j: usize| pairs.iter().find(|(_, p)| p.names.contains(&names[i]) && p.names.contains(&names[j])).map(|(_, p)| format!("({})", p.rho));
    let mut lower: Vec<Vec<Option<String>>> = Vec::new();
    for i in 0..names.len() {
        let mut row: Vec<Option<String>> = Vec::new();
        for j in 0..=i {
            // 前の列の積の和
            let used: Vec<String> = (0..j).filter_map(|k| Some(format!("-{}*{}", row[k].as_ref()?, if i == j { row[k].as_ref()? } else { lower[j][k].as_ref()? }))).collect();
            let start = if i == j { Some("1".to_string()) } else { rho(i, j) };
            row.push(if start.is_none() && used.is_empty() {
                None
            } else {
                let top = format!("({}{})", start.unwrap_or("0".into()), used.concat());
                if i == j {
                    Some(if used.is_empty() { "1".into() } else { format!("sqrt{top}") })
                } else {
                    let pivot = lower[j][j].clone().unwrap_or("1".into());
                    if pivot == "1" {
                        Some(top)
                    } else if number(&pivot, params).is_some_and(|v| v.abs() < 1e-9) {
                        // 相関 ±1 の相手とは、残りの成分が無い
                        None
                    } else {
                        Some(format!("({top}/{pivot})"))
                    }
                }
            });
        }
        lower.push(row);
    }
    // 名前 → 独立なブラウン運動の和。初めの 1 つはそのまま
    let source = |j: usize| if j == 0 { names[0].clone() } else { format!("{{{}}}", other(&names[j])) };
    let sums: Vec<(String, Vec<(String, String)>)> = (1..names.len()).map(|i| (names[i].clone(), (0..=i).filter_map(|j| Some((lower[i][j].clone()?, source(j)))).collect())).collect();
    // 行ごとに、まだ決まっていない独立なブラウン運動を引き受ける
    let mut fresh: Vec<String> = names.iter().enumerate().filter(|(k, n)| *k > 0 || !alone(n)).map(|(k, _)| source(k)).collect();
    let mut canonical: Vec<(String, String)> = Vec::new();
    for (k, (l, p)) in pairs.iter().enumerate() {
        let last = k + 1 == pairs.len();
        let mine: Vec<String> = fresh.iter().filter(|f| last || p.names.iter().any(|n| **f == *n || **f == format!("{{{}}}", other(n)))).cloned().collect();
        fresh.retain(|f| !mine.contains(f));
        let mine = if mine.is_empty() { vec![format!("{{{}{}extra}}", p.names[0], p.names[1])] } else { mine };
        canonical.push((l.clone(), format!("{}∼{{Brown}}({},{},{})", mine.join(","), p.names[0], p.names[1], p.rho)));
    }
    let change = |l: &str| -> String {
        let t = l.trim();
        if let Some((_, c)) = canonical.iter().find(|c| c.0 == t) {
            return c.clone();
        }
        // 1 つだけの宣言の行 B ∼ Brown は、B の道の行に
        if let Some([n]) = sde::wieners(t).as_deref() {
            if let Some((_, parts)) = sums.iter().find(|s| s.0 == *n) {
                return written(parts, &|s| format!("{s}_(t)"));
            }
        }
        replaced(l, &sums)
    };
    rows.iter_mut().for_each(|r| *r = change(r));
    Some(src.lines().map(change).collect::<Vec<_>>().join("\n"))
}

fn written(parts: &[(String, String)], of: &dyn Fn(&str) -> String) -> String {
    format!("({})", parts.iter().map(|(c, s)| if c == "1" { of(s) } else { format!("{c}*{}", of(s)) }).collect::<Vec<_>>().join("+"))
}

/// 行の中の `B_(t)`・`B_1`・`dB_(t)`・$\int f\,dB$・$[W,B]_t$ を、独立なブラウン運動の式に
fn replaced(line: &str, sums: &[(String, Vec<(String, String)>)]) -> String {
    if !sums.iter().any(|(n, _)| line.contains(n.as_str())) {
        return line.to_string();
    }
    let c: Vec<char> = line.chars().collect();
    let text = |a: usize, b: usize| c[a..b].iter().collect::<String>();
    let starts = |k: usize, t: &str| t.chars().enumerate().all(|(j, t)| c.get(k + j) == Some(&t));
    let find = |n: &str| sums.iter().find(|s| s.0 == n).map(|s| &s.1);
    // 2 次変分の相手 1 つずつの和
    let single = |n: &str| find(n).cloned().unwrap_or_else(|| vec![("1".into(), n.to_string())]);
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let call = ["@int(", "@ito(", "@strat(", "@class(", "{repr}(", "{repr} ("].into_iter().find(|t| starts(k, t));
        if let Some(head) = call {
            let open = k + head.chars().count() - 1;
            let made = (|| {
                let close = matching(&c, open)?;
                let args: Vec<String> = split_args(&text(open + 1, close))?.into_iter().map(|a| a.text.trim().to_string()).collect();
                if head.starts_with("@class") || head.starts_with("{repr}") {
                    // [W,B]_T: 2 次変分は、それぞれについて 1 次
                    let (at, pair) = args.split_last()?;
                    let (a, b) = match pair {
                        [a] => (a, a),
                        [a, b] => (a, b),
                        _ => return None,
                    };
                    if find(a).is_none() && find(b).is_none() || [a, b].iter().any(|n| name(n).is_none()) {
                        return None;
                    }
                    let terms: Vec<String> = single(a).iter().flat_map(|(p, s)| single(b).into_iter().map(move |(q, t)| format!("{p}*{q}*@class({s},{t},{at})"))).collect();
                    return Some((format!("({})", terms.join("+")), close + 1));
                }
                // ∫ f dB
                let from = (close + 1..c.len()).find(|j| c[*j] != ' ').filter(|j| c[*j] == '(')?;
                let end = matching(&c, from)?;
                let at = usize::from(head != "@int(");
                let parts = find(args.get(at)?)?;
                let body = replaced(&text(from + 1, end), sums);
                let terms: Vec<String> = parts
                    .iter()
                    .map(|(p, s)| {
                        let mut args: Vec<String> = args.iter().map(|a| replaced(a, sums)).collect();
                        // 時刻の無い書き方は、独立な相手では伊藤の積分の命令に
                        let (op, inside) = match (head, body.trim_end().strip_suffix('∘')) {
                            ("@int(", Some(b)) => ("@strat(", b.to_string()),
                            ("@int(", None) => ("@ito(", body.clone()),
                            _ => (head, body.clone()),
                        };
                        args[at] = s.clone();
                        if head == "@int(" {
                            args.insert(0, "t".into());
                        }
                        let inside = if inside.trim().is_empty() { "1".into() } else { inside };
                        format!("{p}*{op}{})({inside})", args.join(","))
                    })
                    .collect();
                Some((format!("({})", terms.join("+")), end + 1))
            })();
            if let Some((t, next)) = made {
                out.push_str(&t);
                k = next;
                continue;
            }
        }
        if c[k] == '{' {
            let end = c[k..].iter().position(|c| *c == '}').map_or(c.len(), |j| k + j + 1);
            let word = text(k, end);
            // {B_T} は時刻 T の値
            let inside = word.trim_matches(['{', '}']);
            match inside.split_once('_').and_then(|(n, at)| Some((find(n)?, at))).filter(|(_, at)| !at.is_empty() && at.chars().all(char::is_alphanumeric)) {
                Some((parts, at)) => out.push_str(&written(parts, &|s| format!("{s}_({at})"))),
                None => out.push_str(&word),
            }
            k = end;
            continue;
        }
        // 名前 1 つ（語の途中でない）と、時刻
        let before = k.checked_sub(1).map(|j| c[j]);
        let differential = before == Some('d') && !k.checked_sub(2).is_some_and(|j| c[j] == '@' || c[j] == '_');
        if c[k].is_ascii_uppercase() && !matches!(before, Some('@' | '_')) {
            let end = k + 1 + c[k + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            if let Some(parts) = find(&text(k, end)) {
                let (at, next) = if starts(end, "_(") {
                    match matching(&c, end + 1) {
                        Some(close) => (Some(format!("_({})", replaced(&text(end + 2, close), sums))), close + 1),
                        None => (None, end),
                    }
                } else if c.get(end) == Some(&'_') {
                    let stop = end + 1 + c[end + 1..].iter().take_while(|c| c.is_ascii_digit() || **c == '.').count();
                    (Some(format!("_({})", text(end + 1, stop))), stop)
                } else {
                    (None, end)
                };
                if at.is_some() || differential {
                    let tail = at.unwrap_or_default();
                    if differential {
                        // 前の d ごと替える
                        out.pop();
                    }
                    // 前が因子なら掛け算（f(…) と読まれないように）
                    if out.trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | '}' | '\'')) {
                        out.push('*');
                    }
                    out.push_str(&written(parts, &|s| format!("{}{s}{tail}", if differential { "d" } else { "" })));
                    k = next;
                    continue;
                }
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(lines: &[&str]) -> Vec<String> {
        let mut rows = Vec::new();
        open(&lines.join("\n"), &mut rows, &Params::new()).map_or_else(Vec::new, |t| t.lines().map(String::from).collect())
    }

    #[test]
    fn which_rows_decide_the_correlation() {
        assert_eq!(opened(&["dW_(t) dB_(t)=0.5 dt"]), ["W,{Bperp}∼{Brown}(W,B,0.5)"]);
        assert_eq!(opened(&["(W,B)∼{Brown}(0.5)"]), ["W,{Bperp}∼{Brown}(W,B,0.5)"]);
        assert_eq!(opened(&["(W_(t),B_(t))∼ {Brown} (0.5)"]), ["W,{Bperp}∼{Brown}(W,B,0.5)"]);
        assert_eq!(opened(&["W∼{Brown}", "B∼{Brown}", "dW_(t)dB_(t)=0.5dt"])[2], "{Bperp}∼{Brown}(W,B,0.5)");
        // 独立と決まっている・右辺が 0 か dt・同じ名前・ほかの行の式・時刻で変わる
        for lines in [
            vec!["W,B∼{Brown}", "dW_(t) dB_(t)=0.5 dt"],
            vec!["dW_(t) dB_(t)=0"],
            vec!["dW_(t) dB_(t)=0 dt"],
            vec!["dW_(t) dB_(t)=dt"],
            vec!["dW_(t) dW_(t)=0.5 dt"],
            vec!["dW_(t) dB_(t)=t dt"],
            vec!["B_(t)=2W_(t)", "dW_(t) dB_(t)=0.5 dt"],
            vec!["dW_(t) dt=0"],
            vec!["(A,B)∼(1,2)"],
        ] {
            assert!(opened(&lines).is_empty(), "{lines:?}: {:?}", opened(&lines));
        }
    }

    #[test]
    fn the_second_motion_is_a_sum() {
        let two = |l: &str| opened(&["dW_(t) dB_(t)=0.5 dt", l])[1].clone();
        let sum = |t: &str| format!("((0.5))*W{t}+sqrt(1-((0.5))*((0.5)))*{{Bperp}}{t}");
        assert_eq!(two("B_(t)^(2)"), format!("({})^(2)", sum("_(t)")));
        assert_eq!(two("E[W_1B_1]"), format!("E[W_1*({})]", sum("_(1)")));
        assert_eq!(two("dX_(t)=X_(t) dB_(t)"), "dX_(t)=X_(t) *(((0.5))*dW_(t)+sqrt(1-((0.5))*((0.5)))*d{Bperp}_(t))");
        assert_eq!(two("dX_(t)=X_(t) dW_(t)"), "dX_(t)=X_(t) dW_(t)");
        assert_eq!(two("P(B)"), "P(B)");
    }
}
