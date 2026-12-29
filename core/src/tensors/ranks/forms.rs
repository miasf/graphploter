//! 階数の行のまわりの、定義の式の書き方: 斉次多項式の等式（$\operatorname{symform}(T)=\sum_{i,j,k}T_{ijk}x_ix_jx_k$）・
//! 断面の束の行列式の判別式（$\operatorname{disc}(\det(xA+B))$）・標準基底の番号の和（$\sum_{i=1}^{3}e_i\otimes e_i\otimes e_i$）・
//! 行列の式で決めた行列の成分（$P=uv^{\mathsf T}-vu^{\mathsf T}$ の $P_{12}$）

use fieldnum::canonical::Ring;
use fieldnum::tensor_ranks::{flat, index};

use super::expr::{eval, Halt, Letters, Names, Value, Words};
use super::rows::{grouped, Sheet};
use super::stated::{factors, split};
use super::{answers, Given};
use crate::parser::Expr;
use crate::scene::Scene;

const LETTERS: [&str; 3] = ["x", "y", "z"];

/// $\sum t_{ij\cdots}x_ix_j\cdots$（$x_1=x$・$x_2=y$・$x_3=z$）
fn polynomial(t: &Given) -> Option<Letters> {
    let n = t.shape[0];
    if n > 3 || t.shape.iter().any(|m| *m != n) {
        return None;
    }
    Some(t.items.iter().enumerate().filter(|x| !x.1.is_zero()).fold(Letters::default(), |s, (k, c)| s.add(&index(&t.shape, k).iter().fold(Letters::number(c.clone()), |p, i| p.mul(&Letters::letter(LETTERS[*i]))))))
}

/// $\sum_{i,j,k}T_{ijk}x_ix_jx_k$ のテンソル。T の番号は全部違う字で、どれも x の番号に 1 度ずつ
fn contracted(text: &str, sheet: &Sheet) -> Result<Option<Given>, String> {
    let mut rest = text.trim().to_string();
    let mut ranges: Vec<(String, Option<(usize, usize)>)> = Vec::new();
    loop {
        let c: Vec<char> = rest.chars().collect();
        if rest.starts_with("@sumset(") {
            let Some((end, args)) = grouped(&c, 7) else { return Ok(None) };
            let inner = args.join(",");
            let Some(names) = inner.strip_suffix('⊤').and_then(|t| t.trim().strip_suffix(';')) else { return Ok(None) };
            ranges.extend(names.trim().trim_matches(['(', ')']).split(',').map(|n| (n.trim().to_string(), None)));
            rest = c[end..].iter().collect::<String>().trim().to_string();
        } else if rest.starts_with("@sum(") {
            let Some((end, args)) = grouped(&c, 4) else { return Ok(None) };
            let [n, a, b] = &args[..] else { return Ok(None) };
            let (Ok(a), Ok(b)) = (a.parse(), b.parse()) else { return Ok(None) };
            ranges.push((n.clone(), Some((a, b))));
            rest = c[end..].iter().collect::<String>().trim().to_string();
        } else {
            break;
        }
    }
    let Some((None, list)) = factors(&rest).filter(|_| !ranges.is_empty()) else { return Ok(None) };
    let (own, others): (Vec<_>, Vec<_>) = list.into_iter().partition(|f| f.0 != "x");
    let [(name, below)] = &own[..] else { return Ok(None) };
    let letters: Vec<String> = below.chars().map(String::from).collect();
    let sorted = |mut v: Vec<String>| { v.sort(); v };
    let all = sorted(letters.clone());
    if all.windows(2).any(|w| w[0] == w[1]) || sorted(others.into_iter().map(|f| f.1).collect()) != all || sorted(ranges.iter().map(|r| r.0.clone()).collect()) != all || sheet.owner("x").is_some() {
        return Ok(None);
    }
    let t = match sheet.tensor(name, 2) {
        Ok((_, Some(t))) => t,
        Err(Halt::Fail(e)) => return Err(e),
        _ => return Ok(None),
    };
    let full = t.shape.len() == letters.len() && letters.iter().zip(&t.shape).all(|(l, n)| ranges.iter().any(|r| r.0 == *l && r.1.is_none_or(|x| x == (1, *n))));
    Ok(full.then_some(t))
}

/// 斉次多項式の等式: 片方が `symform(T)` か、成分で書いた和
pub(super) fn equal(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    if !line.contains("{symform}") && !(line.contains("@sum") && line.contains("x_(")) {
        return Ok(None);
    }
    let sides = split(line, &['=', '≠', '<', '>', '∧', '∨', '⇒', '⇔', ',']);
    let [(None, l), (Some(sign @ ('=' | '≠')), r)] = &sides[..] else { return Ok(None) };
    let side = |text: &str| -> Result<Option<(Letters, bool)>, String> {
        if let Some(arg) = text.trim().strip_prefix("{symform}") {
            let t = match sheet.tensor(arg, 2) {
                Ok((_, Some(t))) => t,
                Err(Halt::Fail(e)) => return Err(e),
                _ => return Ok(None),
            };
            let symmetric = answers::symmetry(&t)?.kind.starts_with("対称テンソル");
            return Ok(polynomial(&t).filter(|_| symmetric).map(|p| (p, true)));
        }
        if let Some(t) = contracted(text, sheet)? {
            return Ok(polynomial(&t).map(|p| (p, true)));
        }
        Ok(sheet.value_of(text).ok().filter(|v| v.shape.is_empty() && v.items[0].form(3).is_some()).map(|v| (v.items[0].clone(), false)))
    };
    let (Some((a, own)), Some((b, other))) = (side(l)?, side(r)?) else { return Ok(None) };
    if !own && !other {
        return Ok(None);
    }
    let (Some(p), Some(q)) = (a.form(3), b.form(3)) else { return Ok(None) };
    let word = |e: &[usize]| -> String {
        let s: String = e.iter().zip(LETTERS).filter(|x| *x.0 > 0).map(|(k, v)| if *k == 1 { v.to_string() } else { format!("{v}^{k}") }).collect();
        if s.is_empty() { "定数".into() } else { s }
    };
    let shown = |c: Option<&crate::exact::radical_field::Rad>| c.map_or("0".to_string(), |c| c.shown());
    // x の次数の高い順に、係数の違う項
    let mut keys: Vec<&Vec<usize>> = p.keys().chain(q.keys()).collect();
    keys.sort_by(|a, b| b.cmp(a));
    let differ = keys.into_iter().find(|k| p.get(*k) != q.get(*k));
    let head = if differ.is_none() == (*sign == '=') { "成り立つ（真）" } else { "成り立たない（偽）" };
    let mut s = Scene::new(match differ {
        None => format!("{head}。x・y・z の多項式として、係数がすべて同じ"),
        Some(k) => format!("{head}。x・y・z の多項式として、{} の係数が、左 {}・右 {}", word(k), shown(p.get(k)), shown(q.get(k))),
    });
    s.note("x₁ = x、x₂ = y、x₃ = z と書いた斉次多項式。テンソルの成分は、番号を入れ替えた組の分だけ足される");
    Ok(Some(s))
}

/// 行列の名前も、成分の並びとして引く
struct Grids<'a, 'b>(&'a Sheet<'b>);

impl Names for Grids<'_, '_> {
    fn value(&self, name: &str) -> Result<Option<Value>, Halt> {
        match self.0.matrix(&crate::generic::written(name)) {
            Ok(m) => Ok(Some(m)),
            Err(_) => self.0.value(name),
        }
    }
    fn function(&self, name: &str) -> Option<(Vec<String>, Expr)> {
        self.0.function(name)
    }
    fn enter(&self, name: &str) -> bool {
        self.0.enter(name)
    }
    fn leave(&self) {
        self.0.leave();
    }
}

/// 行列式（1 行目での展開）
fn determinant(n: usize, m: &[Letters]) -> Letters {
    if n == 0 {
        return Words.one();
    }
    (0..n).filter(|j| !m[*j].is_zero()).fold(Letters::default(), |s, j| {
        let rest: Vec<Letters> = (1..n).flat_map(|i| (0..n).filter(move |k| *k != j).map(move |k| (i, k))).map(|(i, k)| m[flat(&[n, n], &[i, k])].clone()).collect();
        let one = m[j].mul(&determinant(n - 1, &rest));
        s.add(&if j % 2 == 0 { one } else { Words.neg(&one) })
    })
}

/// `disc(det(xA+B))` の中の行列式を、文字の多項式に書き直した文
pub(super) fn bundles(line: &str, sheet: &Sheet) -> Option<String> {
    let at = line.find("{disc}")?;
    let c: Vec<char> = line[at + "{disc}".len()..].chars().collect();
    let open = c.iter().position(|x| *x != ' ').filter(|k| c[*k] == '(')?;
    let (end, args) = grouped(&c, open)?;
    let inner = args.first()?.trim().strip_prefix("@det")?;
    // det の後ろに続く式があれば、ここでは読まない
    let arg: Vec<char> = inner.trim().chars().collect();
    grouped(&arg, 0).filter(|g| g.0 == arg.len() && arg[0] == '(')?;
    let e = crate::parser::parse_with(inner, &[]).ok()?;
    let v = eval(&e, &Grids(sheet), &mut Vec::new()).ok()?;
    let [n, m] = v.shape[..] else { return None };
    if n != m || n > 7 {
        return None;
    }
    let more: String = args[1..].iter().map(|a| format!(",{a}")).collect();
    Some(format!("{}{{disc}}({}{more}){}", &line[..at], determinant(n, &v.items).engine(), c[end..].iter().collect::<String>()))
}

/// 標準基底の番号が動く和 `@sum(i,1,3) e_(i)⊗e_(i)` を、項を並べた文に（ほかの行からも、並べて書いた行と同じに見える）
pub(crate) fn spread(line: &str) -> Option<String> {
    if !line.contains("@sum(") || !line.contains("e_(") || !line.contains('⊗') {
        return None;
    }
    let mut out = line.to_string();
    // 内側（いちばん右）の Σ から
    while let Some(at) = out.rfind("@sum(") {
        let c: Vec<char> = out[at..].chars().collect();
        let (end, args) = grouped(&c, 4)?;
        let [v, a, b] = &args[..] else { return None };
        let (a, b): (usize, usize) = (a.parse().ok()?, b.parse().ok()?);
        let v = Some(v.chars().next()?).filter(|_| v.chars().count() == 1)?;
        if b < a || b - a > 10_000 {
            return None;
        }
        // 和の中身は、括弧の外の +・−・関係の記号まで
        let mut depth = 0i32;
        let mut stop = c.len();
        for (k, x) in c.iter().enumerate().skip(end) {
            depth += match x { '(' | '[' | '⟦' | '⦃' => 1, ')' | ']' | '⟧' | '⦄' => -1, _ => 0 };
            let begun = c[end..k].iter().any(|x| *x != ' ');
            if depth < 0 || depth == 0 && (matches!(x, '=' | ',' | '<' | '>' | '≠' | '∧' | '∨' | '⇒' | '⇔') || begun && matches!(x, '+' | '-' | '−')) {
                stop = k;
                break;
            }
        }
        let body = &c[end..stop];
        // ほかの束縛・命令の中では、広げない
        if body.contains(&'@') {
            return None;
        }
        let terms: Vec<String> = (a..=b).map(|k| placed(body, v, k)).collect();
        let tail: String = c[stop..].iter().collect();
        out = format!("{}({}){tail}", &out[..at], terms.join("+"));
    }
    Some(out)
}

/// 文字 `v` を数 `k` に替えた文。添字の中は `e_(i)` → `e_2`・`A_(ij)` → `A_(2j)`、ほかは `(2)`
fn placed(body: &[char], v: char, k: usize) -> String {
    let mut out = String::new();
    let mut n = 0;
    let (mut depth, mut below) = (0i32, Vec::new());
    while n < body.len() {
        let x = body[n];
        if x == '{' {
            let end = body[n..].iter().position(|x| *x == '}').map_or(body.len(), |p| n + p + 1);
            out.extend(&body[n..end]);
            n = end;
            continue;
        }
        if x == '_' && body.get(n + 1..n + 4) == Some(&['(', v, ')']) {
            out += &format!("_{k}");
            n += 4;
            continue;
        }
        match x {
            '(' => {
                depth += 1;
                if n > 0 && body[n - 1] == '_' {
                    below.push(depth);
                }
            }
            ')' => {
                if below.last() == Some(&depth) {
                    below.pop();
                }
                depth -= 1;
            }
            _ => {}
        }
        if x == v {
            out += &if below.is_empty() { format!("({k})") } else { format!("{k}") };
        } else {
            out.push(x);
        }
        n += 1;
    }
    out
}

/// 行列の式で決めた行列の成分 `P_12` を、行と列に分けて書いた `P_(1,2)` に（成分を並べた行列・テンソルの成分は、今までの道が読む）
pub(super) fn entries(line: &str, sheet: &Sheet) -> Option<String> {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let (mut k, mut changed) = (0, false);
    while k < c.len() {
        let digits = c.get(k + 1) == Some(&'_') && c.get(k + 2).is_some_and(char::is_ascii_digit) && c.get(k + 3).is_some_and(char::is_ascii_digit) && !c.get(k + 4).is_some_and(char::is_ascii_digit);
        if digits && c[k].is_alphabetic() && c[k + 2] != '0' && c[k + 3] != '0' && !inside(&c, k) {
            let name = c[k].to_string();
            let whole: String = [c[k], c[k + 2], c[k + 3]].iter().collect();
            let text: String = c[k..k + 4].iter().collect();
            // `P_12=3` だけの行は、P が決まっていれば成分の等式。ほかの行が P_12 を決めているか、P の式が P_12 を使っていれば、その名前
            if !sheet.defined_elsewhere(&whole, line) && !sheet.valued(&whole) && sheet.composed(&name, 0) && !sheet.body_of(&name).contains(&text) {
                out += &format!("{name}_({},{})", c[k + 2], c[k + 3]);
                (k, changed) = (k + 4, true);
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    changed.then_some(out)
}

/// `{…}`・`@…` の名前の中の文字か
fn inside(c: &[char], k: usize) -> bool {
    let start = (0..k).rev().take_while(|j| c[*j].is_alphanumeric()).last().unwrap_or(k);
    start > 0 && matches!(c[start - 1], '@' | '{')
}
