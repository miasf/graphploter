//! 計量の行がある式の一覧での、書き方のゆれをそろえる（[`super::super::induced::open`] の初めに 1 度だけ）。
//!
//! | 書いた形 | 直した形 |
//! |---|---|
//! | 計量・曲率の行の中の $f_x$・$f_{xy}$（計量の行では $\partial_xf$ も） | 微分した式 |
//! | $g_{ij,k}$・$g_{ij;k}$・$V^i{}_{,j}$・$V^i{}_{;j}$ | $\partial_kg_{ij}$・$\nabla_kg_{ij}$・$\partial_jV^i$・$\nabla_jV^i$ |
//! | $G_{ij}=R_{ij}-\frac12Rg_{ij}$ と決めた $G_{ab}$ | 右辺（番号を置き換えたもの） |
//! | $\forall i,j\in\{1,2\},\ \dots$ | 番号の全部の値で確かめる行 |

use super::{has_metric, is_op, is_scalar_function, label, metric_line, number_letter, split, unquantified, var};
use crate::derivatives::calc::Calc;
use crate::derivatives::{decides, function, taken, with_definitions};
use crate::generic::{uses, Scan};
use crate::parser::{Expr, Tok};
use crate::textbook::Sheet;
use crate::views::{unwritten, written};

/// 直した所の続き `a..b`（字句）と、新しい文
type Change = (usize, usize, String);

thread_local! {
    /// 引数を付けて書いた、曲率の名前の行 `K(x,y)=…`（利用者の関数の定義。前の段が `K=…` を直した `K(x,y)=…` と区別する）
    static TYPED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 行の、空白を除いた文
fn dense(line: &str) -> String {
    line.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 引数を付けて書いた `K(x,y)=…` か
pub(super) fn typed(line: &str) -> bool {
    TYPED.with(|t| !t.borrow().is_empty() && t.borrow().contains(&dense(line)))
}

/// 一覧の行 `lines` と、これから読む行 `rows` を直す。直した行が使っていた名前を返す（直す所が無ければ空で、行はそのまま）
pub(in crate::derivatives) fn open(lines: &mut Vec<String>, rows: &mut [String], params: &crate::eval::Params) -> Option<Vec<String>> {
    let called = |l: &&String| l.split_once('=').and_then(|(h, _)| Scan::new(h)).is_some_and(|h| h.tok(1) == Some(&Tok::LParen) && var(&h, 0).is_some_and(|v| super::curvature::is_name(v)));
    TYPED.with(|t| *t.borrow_mut() = lines.iter().chain(rows.iter()).filter(called).map(|l| dense(l)).collect());
    if !lines.iter().any(|l| metric_line(l)) {
        return None;
    }
    let mut touched: Vec<String> = Vec::new();
    // 番号で決めた量 G_(ij)=…: 使う所に右辺を入れ、決める行は一覧から外す
    let own: Vec<(String, Made)> = {
        let sheet = Sheet::new(params, lines, rows);
        let mut own: Vec<(String, Made)> = Vec::new();
        for l in lines.iter() {
            // 同じ名前の 2 つ目の行は、主張
            if let Some(m) = made(l, &sheet).filter(|m| own.iter().all(|o| o.1.name != m.name)) {
                own.push((l.clone(), m));
            }
        }
        own
    };
    if !own.is_empty() {
        for l in lines.iter_mut().chain(rows.iter_mut()) {
            // 決める行は、右辺の成分の表を答える
            let new = match own.iter().find(|o| o.0 == l.trim()) {
                Some((_, m)) => m.body.clone(),
                None => own.iter().fold(l.clone(), |t, (_, m)| m.put(&t).unwrap_or(t)),
            };
            if new != *l {
                touched.push(std::mem::replace(l, new));
            }
        }
        lines.retain(|l| !own.iter().any(|o| o.1.body == *l));
    }
    let sheet = Sheet::new(params, lines, rows);
    let fix = |l: &String| {
        let open = unquantified(l, &sheet);
        let now = open.as_ref().unwrap_or(l);
        let marked = derived(now);
        let now = marked.as_ref().unwrap_or(now);
        let sloped = slopes(now, &sheet);
        sloped.or(marked).or(open)
    };
    let new: Vec<Option<String>> = lines.iter().chain(rows.iter()).map(fix).collect();
    let used = |l: &str| Scan::new(l).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| taken(&sheet, n)).collect::<Vec<_>>();
    let mut names: Vec<String> = touched.iter().flat_map(|l| used(l)).collect();
    names.extend(lines.iter().chain(rows.iter()).zip(&new).filter(|p| p.1.is_some()).flat_map(|p| used(p.0)));
    let changed = !touched.is_empty() || new.iter().any(Option::is_some);
    for (l, t) in lines.iter_mut().chain(rows.iter_mut()).zip(new) {
        if let Some(t) = t {
            *l = t;
        }
    }
    changed.then_some(names)
}

/// 直す所を順に入れた文
fn replaced(s: &Scan, changes: Vec<Change>) -> Option<String> {
    if changes.is_empty() {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for (a, b, t) in changes {
        out.push_str(&s.chars(from, s.start(a)));
        out.push_str(&t);
        from = s.end(b - 1);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 計量から決まる量（Γ・R・K・∇・g の成分）の入った行か
fn about_metric(line: &str) -> bool {
    ["Gamma", "@bdiff(", "@lap", "Ric", "Riem", "g^(", "g_(", "R_(", "R^("].iter().any(|w| line.contains(w)) || uses(line, "K") || uses(line, "R")
}

/// $f_x$・$f_{xy}(x,y)$・（計量の行の）$\partial_xf$ を、微分した式に
fn slopes(line: &str, sheet: &Sheet) -> Option<String> {
    let whole = metric_line(line);
    if !(line.contains("_(") || whole && line.contains("@diff(")) || !whole && !about_metric(line) {
        return None;
    }
    let s = Scan::new(line)?;
    let mut changes: Vec<Change> = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        match slope(&s, k, whole, sheet) {
            Some((t, end)) => {
                changes.push((k, end, t));
                k = end;
            }
            None => k += 1,
        }
    }
    replaced(&s, changes)
}

/// 字句 `k` から始まる偏微分の値の文と、次の字句
fn slope(s: &Scan, k: usize, whole: bool, sheet: &Sheet) -> Option<(String, usize)> {
    let mut by: Vec<(String, usize)> = Vec::new();
    let mut j = k;
    while whole && is_op(s, j, "diff") {
        let e = s.close(j + 1)?;
        let args = s.arguments(j + 1, e);
        by.push((unwritten(args.first()?.trim()), args.get(1).map_or(Some(1), |n| n.trim().parse().ok())?));
        j = e + 1;
    }
    let f = var(s, j).filter(|f| *f != "g" && is_scalar_function(sheet, f))?;
    let (args, right) = function(sheet, f).filter(|x| x.0.len() > 1 && !x.1.contains('⟦'))?;
    j += 1;
    if s.tok(j) == Some(&Tok::Sub) && s.tok(j + 1) == Some(&Tok::LParen) {
        let e = s.close(j + 1)?;
        by.extend((j + 2..e).map(|m| var(s, m).map(|v| (v.to_string(), 1))).collect::<Option<Vec<_>>>()?);
        j = e + 1;
    }
    if by.is_empty() || by.iter().any(|b| !args.iter().any(|a| unwritten(a) == b.0)) || right.contains('@') {
        return None;
    }
    // 引数を書いてあれば、定義の行と同じ文字のときだけ
    if s.tok(j) == Some(&Tok::LParen) {
        let e = s.close(j)?;
        let given = s.arguments(j, e);
        if given.len() == args.len() {
            given.iter().zip(&args).all(|(a, b)| unwritten(a.trim()) == unwritten(b)).then_some(())?;
            j = e + 1;
        }
    }
    let text = with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, Default::default());
        let t = calc.term(&Expr::Apply { name: f.into(), primes: 0, args: args.iter().map(|a| Expr::Var(unwritten(a))).collect() }, &[]).ok()?;
        let t = by.iter().try_fold(t, |t, (v, n)| calc.diff_n(&t, v, *n).ok())?;
        calc.engine(&calc.neat(&t))
    })?;
    Some((format!("({text})"), j))
}

/// $g_{ij,k}$・$V^i{}_{;j}$ の、コンマ（偏微分）とセミコロン（共変微分）
fn derived(line: &str) -> Option<String> {
    if !line.contains("_(") || !line.contains([';', ',']) {
        return None;
    }
    let s = Scan::new(line)?;
    let mut changes: Vec<Change> = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        let Some((t, end)) = mark(&s, k) else {
            k += 1;
            continue;
        };
        changes.push((k, end, t));
        k = end;
    }
    replaced(&s, changes)
}

fn mark(s: &Scan, k: usize) -> Option<(String, usize)> {
    let name = var(s, k)?;
    // 上の添字は、先に書いてあるものだけ
    let mut j = k + 1;
    if s.tok(j) == Some(&Tok::Caret) && s.tok(j + 1) == Some(&Tok::LParen) {
        let e = s.close(j + 1)?;
        (j + 2..e).all(|m| label(s, m).is_some_and(|l| number_letter(&l))).then_some(())?;
        j = e + 1;
    }
    let upper = j > k + 1;
    (s.tok(j) == Some(&Tok::Sub) && s.tok(j + 1) == Some(&Tok::LParen)).then_some(())?;
    let e = s.close(j + 1)?;
    let cuts: Vec<usize> = (j + 2..e).filter(|m| matches!(s.tok(*m), Some(Tok::Comma | Tok::Semi))).collect();
    let [cut] = cuts[..] else { return None };
    // l i j の li（対数積分）のように、続けた文字が関数の名前と同じ字になることがある
    let each = |m: usize| match s.tok(m) {
        Some(Tok::Func(_)) => Some(s.chars(s.start(m), s.end(m)).chars().map(|c| c.to_string()).collect()),
        _ => label(s, m).map(|l| vec![l]),
    };
    let all = |a: usize, b: usize| (a..b).map(each).collect::<Option<Vec<Vec<String>>>>().map(|v| v.concat());
    let (before, after) = (all(j + 2, cut)?, all(cut + 1, e)?);
    let semi = s.tok(cut) == Some(&Tok::Semi);
    let letters = before.iter().chain(&after).all(|l| number_letter(l));
    // T_(i,j) のコンマは、番号の区切り。g_(ij,k)（番号が足りている）と V^(i)_(,j)（前が空）だけを微分と読む
    let sure = semi || before.is_empty() && upper || name == "g" && before.len() == 2;
    (letters && sure && !after.is_empty() && (upper || !before.is_empty())).then_some(())?;
    let op = if semi { "bdiff" } else { "diff" };
    let mut t: String = after.iter().rev().map(|l| format!(" @{op}({}) ", written(l))).collect();
    t.push_str(&s.chars(s.start(k), s.end(j - 1)));
    if !before.is_empty() {
        t.push_str(&format!("_({})", s.chars(s.start(j + 2), s.end(cut - 1))));
    }
    Some((t, e + 1))
}

/// 番号で決めた量 `G_(ij)=…`
struct Made {
    name: String,
    letters: [String; 2],
    body: String,
}

/// 行が、計量から決まる量で新しい名前の 2 つの番号の成分を決めるか
fn made(line: &str, sheet: &Sheet) -> Option<Made> {
    let (h, body) = line.split_once('=')?;
    let s = Scan::new(h)?;
    let name = var(&s, 0)?.to_string();
    (s.len_tokens() == 6 && s.tok(1) == Some(&Tok::Sub) && s.close(2) == Some(5) && has_metric(sheet)).then_some(())?;
    let letters = [label(&s, 3)?, label(&s, 4)?];
    let new = !matches!(name.as_str(), "g" | "h" | "R" | "Ric" | "Riem" | "Gamma") && !name.contains("tilde_") && !name.contains("bar_") && !name.contains("hat_") && !sheet.params.contains_key(&name) && !sheet.lines.iter().any(|l| decides(l, &name) && Scan::new(l).is_none_or(|s| s.tok(1) != Some(&Tok::Sub)));
    (new && letters[0] != letters[1] && letters.iter().all(|l| number_letter(l))).then_some(())?;
    let curved = ["Gamma", "@bdiff(", "Ric", "R_(", "R^("].iter().any(|w| body.contains(w));
    (curved && !uses(body, &name) && !body.contains(['=', '<', '>', '≤', '≥', '∈'])).then(|| Made { name, letters, body: body.trim().to_string() })
}

impl Made {
    /// 文の中の `G_(ab)`・`G_12` に、右辺を入れる
    fn put(&self, line: &str) -> Option<String> {
        if !line.contains(&self.name) {
            return None;
        }
        let s = Scan::new(line)?;
        let mut changes: Vec<Change> = Vec::new();
        for k in 0..s.len_tokens() {
            let Some((base, digits)) = var(&s, k).map(split).filter(|x| x.0 == self.name) else { continue };
            let (given, end) = if digits.len() == 2 {
                (digits.chars().map(|c| c.to_string()).collect::<Vec<_>>(), k + 1)
            } else if digits.is_empty() && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                let e = s.close(k + 2)?;
                ((k + 3..e).filter(|j| s.tok(*j) != Some(&Tok::Comma)).map(|j| label(&s, j)).collect::<Option<Vec<_>>>()?, e + 1)
            } else {
                return None;
            };
            debug_assert!(base == self.name);
            let [a, b] = <[String; 2]>::try_from(given).ok()?;
            changes.push((k, end, format!("({})", self.with(&a, &b, line)?)));
        }
        replaced(&s, changes)
    }

    /// 右辺の番号を (a, b) にした文。和を取る番号は、行に無い文字に
    fn with(&self, a: &str, b: &str, line: &str) -> Option<String> {
        let s = Scan::new(&self.body)?;
        let other = Scan::new(line)?;
        let there: Vec<String> = (0..other.len_tokens()).filter_map(|k| label(&other, k)).chain((0..s.len_tokens()).filter_map(|k| label(&s, k))).collect();
        let mut free = "abcdefhklmnpqs".chars().map(|c| c.to_string()).filter(|c| !there.contains(c) && c != a && c != b);
        let mut names: Vec<(String, String)> = vec![(self.letters[0].clone(), a.into()), (self.letters[1].clone(), b.into())];
        let mut changes: Vec<Change> = Vec::new();
        let mut depth: Vec<usize> = Vec::new();
        for k in 0..s.len_tokens() {
            // 添字の括弧と、微分・和の命令の括弧の中の文字だけが番号
            let opens = s.tok(k) == Some(&Tok::LParen) && k > 0 && matches!(s.tok(k - 1), Some(Tok::Sub | Tok::Caret | Tok::Op(_)));
            if opens {
                depth.push(s.close(k)?);
            }
            depth.retain(|e| *e > k);
            if !depth.is_empty() && matches!(s.tok(k), Some(Tok::Func(_))) {
                return None;
            }
            let Some(l) = label(&s, k).filter(|l| number_letter(l) && !depth.is_empty()) else { continue };
            let new = match names.iter().find(|n| n.0 == l) {
                Some(n) => n.1.clone(),
                None => {
                    let n = free.next()?;
                    names.push((l, n.clone()));
                    n
                }
            };
            changes.push((k, k + 1, format!(" {} ", written(&new))));
        }
        replaced(&s, changes)
    }
}
