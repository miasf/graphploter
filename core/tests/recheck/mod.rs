//! 「真」「偽」と答えた行の検算（判定の段とは別の道）。
//!
//! 前の行と調べる行の文を自分で読み（`read.rs`）、文字に値を入れて両辺を数として計算する（`calc.rs`）。
//! - 「真」の行: 条件の行を満たす値を広い範囲から選んで両辺を比べる。1 つでも破れれば食い違い
//! - 「偽」の行: 答えに書いてある反例の値を入れ、条件を全部満たし、主張だけが破れるかを見る。反例の値が無ければ、破れる値を自分で探す
//! - 計算できない行は、理由をつけて「検算できない」とする（検算できた数に入れない）

#![allow(dead_code)]

pub mod calc;
pub mod read;

use calc::{Def, Er, Sheet, Tv, World, V};
use read::{lex, read, Ex, Names, Rel, Tok};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// 合った（確かめた値の組の数）
    Agree(usize),
    /// 「真」なのに、条件を満たして主張が破れる値がある
    FalseTrue(String),
    /// 「偽」の反例が条件を満たさない
    BadCase(String),
    /// 「偽」の反例で、主張が破れていない
    NotBroken(String),
    /// 「偽」なのに、自分で探しても破れる値が見つからない（反例の値は書いていない）
    Doubt(usize),
    Cannot(String),
}

fn flat<'a>(e: &'a Ex, out: &mut Vec<&'a Ex>) {
    if let Ex::And(a, b) = e {
        flat(a, out);
        flat(b, out);
    } else {
        out.push(e);
    }
}

/// 決めていない関数と読んでよい名前
const OPEN: &[&str] = &["f", "g", "h", "F", "G", "psi"];

/// 名前のうち、関数として使っているもの
fn functions(rows: &[&str]) -> Result<Names, String> {
    let mut funcs = HashSet::new();
    let mut given = HashSet::new();
    let field = rows.iter().any(|r| ["@grad", "@div", "@rot", "@lap"].iter().any(|w| r.contains(w)));
    for (at, r) in rows.iter().enumerate() {
        let t = lex(r)?;
        if let (Some(Tok::Name(n)), Some(Tok::Sym('=' | '∈' | ','))) = (t.first(), t.get(1)) {
            given.insert(n.clone());
        }
        for k in 0..t.len() {
            if let (Tok::Name(n), Some(Tok::Sym('∈'))) = (&t[k], t.get(k + 1)) {
                given.insert(n.clone());
            }
            let Tok::Name(n) = &t[k] else { continue };
            let open = |j: usize| t.get(j) == Some(&Tok::Sym('('));
            if t.get(k + 1) == Some(&Tok::Prime) || (OPEN.contains(&n.as_str()) && open(k + 1)) {
                funcs.insert(n.clone());
            }
            // 行の頭の f(x,y)=…
            if field && matches!(n.as_str(), "f" | "g" | "h") {
                funcs.insert(n.clone());
            }
            if k == 0 && open(1) && at + 1 < rows.len() {
                let mut j = 2;
                let mut ps = vec![];
                while let (Some(Tok::Name(p)), Some(Tok::Sym(c))) = (t.get(j), t.get(j + 1)) {
                    ps.push(p.clone());
                    j += 2;
                    if *c == ')' {
                        if t.get(j) == Some(&Tok::Sym('=')) && !ps.contains(n) {
                            funcs.insert(n.clone());
                        }
                        break;
                    }
                    if *c != ',' {
                        break;
                    }
                }
            }
            // 番号のある関数・関数の偏導関数は読まない
            if t.get(k + 1) == Some(&Tok::Sym('_')) && open(k + 2) {
                let e = (k + 2..t.len()).find(|j| t[*j] == Tok::Sym(')'));
                let by = |e: usize| (k + 3..e).all(|j| matches!(&t[j], Tok::Name(x) if matches!(x.as_str(), "x" | "y" | "z" | "t" | "u" | "v" | "r" | "s")));
                if e.is_some_and(|e| open(e + 1) && !by(e)) && (OPEN.contains(&n.as_str()) || funcs.contains(n)) {
                    return Err("番号のある関数・偏導関数".into());
                }
            }
        }
    }
    Ok(Names { funcs, given })
}

fn calls(e: &Ex, n: &str) -> bool {
    let mut y = false;
    e.each(&mut |e| y |= matches!(e, Ex::Var(v) | Ex::Call(v, ..) if v == n));
    y
}

/// 行の木を、定義と条件に分ける
fn sort(rows: Vec<Ex>, sheet: &mut Sheet) -> Result<Vec<Ex>, String> {
    let mut given = vec![];
    for e in rows {
        if let Ex::Chain(l, r) = &e {
            if let [(Rel::Eq, b)] = &r[..] {
                match &**l {
                    Ex::Var(n) if !sheet.defs.contains_key(n) && !sheet.fixed.contains_key(n) && !b.mentions(n) && !sheet.kinds.contains_key(n) => {
                        sheet.defs.insert(n.clone(), Def::Val(b.clone()));
                        continue;
                    }
                    Ex::Call(n, 0, a) if !sheet.defs.contains_key(n) && !a.is_empty() && !calls(b, n) && a.iter().all(|e| matches!(e, Ex::Var(_))) => {
                        let mut odd = false;
                        b.each(&mut |e| odd |= matches!(e, Ex::Call(f, _, _) if a.contains(&Ex::Var(f.clone()))));
                        if odd || a.iter().any(|x| matches!(x, Ex::Var(x) if matches!(x.as_str(), "f" | "p" | "g"))) {
                            return Err("関数を引数にとる作用素".into());
                        }
                        let p: Vec<String> = a.iter().map(|e| if let Ex::Var(v) = e { v.clone() } else { unreachable!() }).collect();
                        sheet.defs.insert(n.clone(), Def::Fun(p, b.clone()));
                        continue;
                    }
                    Ex::Sub(n, s, _) if !sheet.defs.contains_key(n) => {
                        let step = match &s[..] {
                            [Ex::Var(k)] => Some((k.clone(), 0)),
                            [Ex::Add(a, c)] => match (&**a, &**c) {
                                (Ex::Var(k), Ex::Num(c)) => Some((k.clone(), *c as i64)),
                                _ => None,
                            },
                            _ => None,
                        };
                        if let Some((k, c)) = step {
                            if matches!(k.as_str(), "n" | "k" | "m" | "i" | "j") {
                                sheet.defs.insert(n.clone(), Def::Seq(k, c, b.clone()));
                                continue;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // a,b∈ℝ・a∈ℝ: 文字の属する集合
        let mut parts = vec![];
        flat(&e, &mut parts);
        let mut waiting: Vec<String> = vec![];
        let mut rest = vec![];
        for p in parts {
            match p {
                Ex::Var(n) => waiting.push(n.clone()),
                Ex::Chain(l, r) => match (&**l, &r[..]) {
                    (Ex::Var(n), [(Rel::In, s)]) if !sheet.defs.contains_key(n) && !sheet.kinds.contains_key(n) && !s.mentions(n) => {
                        for m in waiting.drain(..).chain([n.clone()]) {
                            sheet.kinds.insert(m, s.clone());
                        }
                    }
                    _ => {
                        for m in waiting.drain(..) {
                            rest.push(Ex::Chain(Box::new(Ex::Var(m)), r.clone()));
                        }
                        rest.push(p.clone());
                    }
                },
                _ => rest.push(p.clone()),
            }
        }
        if !waiting.is_empty() {
            return Err("条件のつもりか分からない行".into());
        }
        given.extend(rest);
    }
    Ok(given)
}

/// 条件の等式の差（実数）
fn gaps(w: &World, given: &[Ex]) -> Option<Vec<f64>> {
    let mut v = vec![];
    for g in given {
        let Ex::Chain(a, r) = g else { continue };
        let mut l = &**a;
        for (k, b) in r {
            if *k == Rel::Eq && !w.is_set(l, &vec![]) && !w.is_set(b, &vec![]) {
                let (x, y) = (w.number(l, &mut vec![]).ok()?.0, w.number(b, &mut vec![]).ok()?.0);
                v.push(x.0 - y.0);
                if x.1 != 0.0 || y.1 != 0.0 {
                    v.push(x.1 - y.1);
                }
            }
            l = b;
        }
    }
    v.iter().all(|x| x.is_finite()).then_some(v)
}

/// 条件の等式を、選んだ実数を動かして満たす（ガウス・ニュートン法）
fn solve(w: &World, given: &[Ex]) -> Option<()> {
    for round in 0..40 {
        let g = gaps(w, given)?;
        let size = g.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
        let names: Vec<String> = {
            let mut m = w.moved.borrow().clone();
            m.sort();
            m.dedup();
            m
        };
        let now: Vec<f64> = names.iter().map(|n| if let V::N(z, _) = w.vars.borrow()[n] { z.0 } else { 0.0 }).collect();
        let put = |x: &[f64], e: f64| {
            for (n, x) in names.iter().zip(x) {
                w.vars.borrow_mut().insert(n.clone(), V::N(calc::C(*x, 0.0), e * (1.0 + x.abs())));
            }
        };
        if size < 1e-14 {
            if round > 0 {
                put(&now, 1e-14);
            }
            return Some(());
        }
        if names.is_empty() {
            return None;
        }
        let (r, c) = (g.len(), names.len());
        let mut j = vec![0.0; r * c];
        for k in 0..c {
            let mut x = now.clone();
            let h = 1e-6 * (1.0 + x[k].abs());
            x[k] += h;
            put(&x, 0.0);
            let p = gaps(w, given);
            x[k] -= 2.0 * h;
            put(&x, 0.0);
            let m = gaps(w, given);
            put(&now, 0.0);
            let (p, m) = (p?, m?);
            if p.len() != r || m.len() != r {
                return None;
            }
            for i in 0..r {
                j[i * c + k] = (p[i] - m[i]) / (2.0 * h);
            }
        }
        // 最小の長さの動き: (J Jᵀ + ε) y = g、x −= Jᵀ y
        let mut a = vec![0.0; r * (r + 1)];
        for p in 0..r {
            for q in 0..r {
                a[p * (r + 1) + q] = (0..c).map(|k| j[p * c + k] * j[q * c + k]).sum::<f64>() + if p == q { 1e-13 } else { 0.0 };
            }
            a[p * (r + 1) + r] = g[p];
        }
        for p in 0..r {
            let t = (p..r).max_by(|x, y| a[x * (r + 1) + p].abs().total_cmp(&a[y * (r + 1) + p].abs()))?;
            for q in 0..=r {
                a.swap(p * (r + 1) + q, t * (r + 1) + q);
            }
            let d = a[p * (r + 1) + p];
            if d.abs() < 1e-300 {
                return None;
            }
            for i in 0..r {
                if i != p {
                    let f = a[i * (r + 1) + p] / d;
                    for q in p..=r {
                        a[i * (r + 1) + q] -= f * a[p * (r + 1) + q];
                    }
                }
            }
        }
        let y: Vec<f64> = (0..r).map(|p| a[p * (r + 1) + r] / a[p * (r + 1) + p]).collect();
        let x: Vec<f64> = (0..c).map(|k| now[k] - (0..r).map(|i| j[i * c + k] * y[i]).sum::<f64>()).collect();
        if x.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
            return None;
        }
        put(&x, 0.0);
        if size < 1e-11 && round > 20 {
            put(&x, 1e-10);
            return Some(());
        }
    }
    None
}

/// 条件が全部成り立つか
fn holds(w: &World, given: &[Ex]) -> Result<Tv, Er> {
    let mut all = Tv(Some(true), true);
    for g in given {
        // 関数を決める条件は、どの x でも成り立つこと
        let mut loose = false;
        let mut names = HashSet::new();
        g.each(&mut |e| match e {
            Ex::Call(f, p, a) => {
                loose |= *p > 0 || !w.sheet.defs.contains_key(f);
                if a.is_empty() {
                    names.insert("x".to_string());
                }
            }
            Ex::Var(n) if matches!(n.as_str(), "x" | "y" | "z" | "s" | "t" | "u" | "v") && !w.sheet.defs.contains_key(n) => {
                names.insert(n.clone());
            }
            _ => {}
        });
        let mut names: Vec<String> = names.into_iter().collect();
        names.sort();
        for k in 0..if loose { 6 } else { 1 } {
            let mut env = vec![];
            if loose {
                for (j, n) in names.iter().enumerate() {
                    env.push((n.clone(), V::N(calc::C([0.7, 1.3, 2.1, 0.4, 1.9, -0.8][(k + j) % 6] + 0.01 * j as f64, 0.0), 0.0)));
                }
            }
            match w.truth(g, &mut env) {
                Ok(Tv(Some(true), s)) => all.1 &= s,
                Ok(t) => return Ok(t),
                Err(Er::Undef) if loose && k > 2 => {}
                // 長さを決めた数列の、外の番号の条件
                Err(Er::Undef) if w.sheet.fixed.values().any(|v| matches!(v, V::M(..))) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(all)
}

const GREEK: &[(&str, &str)] = &[
    ("α", "alpha"), ("β", "beta"), ("γ", "gamma"), ("δ", "delta"), ("ε", "varepsilon"), ("ζ", "zeta"), ("η", "eta"), ("θ", "theta"), ("κ", "kappa"), ("λ", "lambda"), ("μ", "mu"), ("ν", "nu"),
    ("ξ", "xi"), ("ρ", "rho"), ("σ", "sigma"), ("τ", "tau"), ("φ", "phi"), ("χ", "chi"), ("ψ", "psi"), ("ω", "omega"), ("π", "pi"), ("−", "-"), ("√", "sqrt"), ("≈", "="), ("⟨", "("), ("⟩", ")"),
];

/// 答えの文に書いてある反例の値（名前 = 値）。値の書き方が分からないものがあれば None
pub fn case(text: &str) -> Option<Vec<(String, V)>> {
    let at = text.find("反例")? + "反例".len();
    let mut s = text[at..].split(" ‖ ").next()?.trim_start_matches([':', '：', ' ']).to_string();
    // 反例（n = 2）: A = …・反例（2 次の行列）: A = …
    if s.starts_with('（') {
        s = s.split_once("）:")?.1.trim().to_string();
    }
    for stop in ["のとき", "で、", "では", "の点で", "（", "。", " / ", "を入れる", " で "] {
        if let Some(k) = s.find(stop) {
            s.truncate(k);
        }
    }
    for (a, b) in GREEK {
        s = s.replace(a, b);
    }
    let mut parts = vec![String::new()];
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' | '[' | '⟦' | '{' | '（' => depth += 1,
            ')' | ']' | '⟧' | '}' | '）' => depth -= 1,
            _ => {}
        }
        if depth == 0 && matches!(c, ',' | '、' | '・' | ';') {
            parts.push(String::new());
        } else {
            parts.last_mut()?.push(c);
        }
    }
    let empty = Sheet::default();
    let mut out = vec![];
    for p in parts {
        let p = p.trim();
        if p.is_empty() {
            continue;
        }
        let (n, v) = p.split_once('=')?;
        let n = n.trim().replace(['{', '}', '(', ')'], "");
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return None;
        }
        let v = v.trim();
        // 小数で丸めて書いた値は、書いた桁までの値
        let digits = v.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|t| t.split_once('.').map(|(_, d)| d.len())).max();
        let slack = digits.map_or(0.0, |d| if d >= 3 { 0.5 * 10f64.powi(-(d as i32)) } else { 0.0 });
        // [[0, 1], [0, 0]]・(0 1; 0 0)・(1, 0)
        let shown = if v.starts_with("[[") {
            format!("⟦{}⟧", v.trim_start_matches("[[").trim_end_matches("]]").replace("], [", ";"))
        } else if v.starts_with('(') && v.contains(';') && !v.contains(',') {
            format!("⟦{}⟧", v.trim_matches(['(', ')']).split(';').map(|r| r.split_whitespace().collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"))
        } else if v.starts_with('[') || (v.starts_with('(') && v.contains(';')) { format!("⟦{}⟧", v.trim_matches(['(', ')', '[', ']'])) } else { v.to_string() };
        let e = read(&shown, &Names::default()).ok()?;
        let mut ok = true;
        e.each(&mut |x| ok &= !matches!(x, Ex::Var(n) if !matches!(n.as_str(), "pi" | "e" | "i")) && !matches!(x, Ex::Call(..) | Ex::Sub(..)));
        if !ok {
            return None;
        }
        let v = match World::new(&empty, 1, 10_000).value(&e, &mut vec![]).ok()? {
            V::N(z, e) => V::N(z, e + slack),
            V::M(r, c, v) => V::M(r, c, v.into_iter().map(|x| (x.0, x.1 + slack)).collect()),
            V::B(_) => return None,
        };
        out.push((n, v));
    }
    (!out.is_empty()).then_some(out)
}

/// 行を読んで、シート・条件・主張に分ける
pub fn open(line: &str) -> Result<(Sheet, Vec<Ex>, Ex), String> {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$') && r.contains('='));
    let mut sheet = Sheet { names: functions(&rows)?, ..Default::default() };
    for s in sliders {
        let (n, v) = s[1..].split_once('=').ok_or("スライダー")?;
        let x: f64 = v.trim().parse().map_err(|_| "スライダー")?;
        // 画面のスライダーの名前 a1 は、文の中では a_1
        let n = n.trim();
        let cut = n.find(|c: char| c.is_ascii_digit()).unwrap_or(n.len());
        let long = if cut < n.len() && cut > 0 { format!("{}_{}", &n[..cut], &n[cut..]) } else { n.into() };
        sheet.fixed.insert(long, V::N(calc::C(x, 0.0), 0.0));
    }
    let (claim, above) = rows.split_last().ok_or("行が無い")?;
    let claim = read(claim, &sheet.names)?;
    if !read::truth(&claim) {
        return Err("主張でない行".into());
    }
    let above = above.iter().map(|r| read(r, &sheet.names)).collect::<Result<Vec<_>, _>>()?;
    let mut complex = false;
    for e in above.iter().chain([&claim]) {
        // 束縛していない i は虚数単位
        let mut tied = HashSet::new();
        e.each(&mut |e| match e {
            Ex::Folded(_, n, ..) | Ex::Quant(_, n, ..) | Ex::Best(_, n, ..) => {
                tied.insert(n.clone());
            }
            Ex::Over(_, v, ..) => tied.extend(v.iter().cloned()),
            _ => {}
        });
        e.each(&mut |e| {
            complex |= match e {
                Ex::Base('ℂ') | Ex::Mats(_, _, 'ℂ') | Ex::Circle(..) | Ex::Res(..) => true,
                Ex::Fun(f, _) => matches!(*f, "conj" | "Re" | "Im" | "arg" | "cis" | "adjoint" | "root"),
                Ex::Var(n) => n == "i" && !tied.contains(n),
                _ => false,
            }
        });
    }
    sheet.complex = complex;
    sheet.field = rows.iter().any(|r| ["@grad", "@div", "@rot", "@lap"].iter().any(|w| r.contains(w)));
    sheet.solid = above.iter().chain([&claim]).any(|e| e.mentions("z"));
    // f(x,y,z) の z は引数の名前なので、行の文でも見る
    sheet.solid |= rows.iter().any(|r| lex(r).is_ok_and(|t| t.contains(&Tok::Name("z".into()))));
    sheet.space = 2;
    let given = sort(above, &mut sheet)?;
    // どの x でも成り立つ恒等式の条件・どの番号でも成り立つ条件は、値をいくつか入れた条件に開く
    let mut open = vec![];
    for (k, g) in given.iter().enumerate() {
        let alone = |n: &str| !claim.mentions(n) && !given.iter().enumerate().any(|(j, h)| j != k && h.mentions(n)) && !sheet.defs.contains_key(n) && !sheet.fixed.contains_key(n) && !sheet.kinds.contains_key(n);
        let both = matches!(g, Ex::Chain(a, r) if matches!(&r[..], [(Rel::Eq, b)] if a.mentions("x") && b.mentions("x")));
        let mut index = None;
        g.each(&mut |e| {
            if let Ex::Sub(_, s, _) = e {
                if let [Ex::Var(i)] = &s[..] {
                    if matches!(i.as_str(), "i" | "j" | "k" | "n") {
                        index = Some(i.clone());
                    }
                }
            }
        });
        if let Some(i) = index {
            let free = g.put(&i, &Ex::Num(1.0));
            if !free.mentions(&i) && !matches!(g, Ex::Chain(_, r) if r.iter().any(|(r, _)| *r == Rel::Eq)) {
                open.extend((1..=8).map(|k| g.put(&i, &Ex::Num(k as f64))));
                continue;
            }
        }
        if both && alone("x") && !g.put("x", &Ex::Num(1.0)).mentions("x") {
            open.extend([0.5, -1.5, 2.25, 3.0, -0.75].map(|x| g.put("x", &Ex::Num(x))));
        } else {
            open.push(g.clone());
        }
    }
    let mut given = open;
    // 何も決めていない大文字だけの左辺は、曲率・面積のような決まった意味の記号かもしれない
    if let Ex::Chain(a, _) = &claim {
        if matches!(&**a, Ex::Var(n) if n.chars().all(char::is_uppercase) && !sheet.defs.contains_key(n) && !sheet.kinds.contains_key(n) && !sheet.fixed.contains_key(n) && !given.iter().any(|g| g.mentions(n))) {
            return Err("決めていない大文字の主張".into());
        }
    }
    // x̄ は、x_i があれば平均。大文字の上の線は否定・閉包・補集合とも読む
    let mut lined = HashSet::new();
    let mut numbered = HashSet::new();
    for e in given.iter().chain([&claim]) {
        e.each(&mut |e| match e {
            Ex::Fun("conj", a) => {
                if let Ex::Var(n) = &a[0] {
                    lined.insert(n.clone());
                } else {
                    a[0].each(&mut |e| lined.extend(if let Ex::Var(n) = e { Some(n.clone()).filter(|n| n.chars().all(char::is_uppercase)) } else { None }));
                }
            }
            Ex::Sub(n, ..) => {
                numbered.insert(n.clone());
            }
            _ => {}
        });
    }
    if lined.iter().any(|n| numbered.contains(n) || (n.chars().all(char::is_uppercase) && !sheet.defs.contains_key(n) && !sheet.kinds.contains_key(n))) {
        return Err("上の線の意味".into());
    }
    for e in &given {
        let mut odd = false;
        e.each(&mut |e| {
            odd |= match e {
                // 番号の文字の付いた数列の関係式・関数の漸化式
                Ex::Sub(n, s, _) => !sheet.defs.contains_key(n) && s.iter().any(|s| s.mentions("n") || s.mentions("k") || s.mentions("m")),
                Ex::Call(f, _, a) => !sheet.defs.contains_key(f) && a.iter().any(|a| a.mentions("n")),
                _ => false,
            }
        });
        if odd {
            return Err("数列を決める関係式".into());
        }
    }
    // 主張の後ろに書いた条件（…, 0<x<1）
    let mut parts = vec![];
    flat(&claim, &mut parts);
    let comma = lex(rows[rows.len() - 1])?.iter().scan(0, |d, t| {
        *d += matches!(t, Tok::Sym('(' | '[' | '⟦' | '⦃')) as i32 - matches!(t, Tok::Sym(')' | ']' | '⟧' | '⦄')) as i32;
        Some(*d == 0 && *t == Tok::Sym(','))
    }).any(|x| x);
    let claim = if comma && parts.len() > 1 {
        if !parts[1..].iter().all(|p| matches!(p, Ex::Chain(_, r) if r.iter().all(|(r, _)| matches!(r, Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge | Rel::In | Rel::Ne)))) {
            return Err("コンマで並べた主張".into());
        }
        let first = parts[0].clone();
        given.extend(sort(parts[1..].iter().map(|p| (*p).clone()).collect(), &mut sheet)?);
        first
    } else {
        claim
    };
    letters(&mut sheet, &given, &claim);
    Ok((sheet, given, claim))
}

/// 決めていない大文字の役を、使われ方から決める: 命題・集合・正方行列。ベクトルの次元も
fn letters(sheet: &mut Sheet, given: &[Ex], claim: &Ex) {
    let (mut said, mut sets, mut mats, mut cross) = (HashSet::new(), HashSet::new(), HashSet::new(), false);
    let name = |e: &Ex| if let Ex::Var(n) = e { n.chars().next().filter(|c| c.is_uppercase()).map(|_| n.clone()) } else { None };
    let mut all: Vec<Ex> = given.iter().chain([claim]).cloned().collect();
    all.extend(sheet.defs.values().map(|d| match d {
        Def::Val(e) | Def::Fun(_, e) | Def::Seq(_, _, e) => e.clone(),
    }));
    let mut tied = HashSet::new();
    for e in &all {
        e.each(&mut |e| match e {
            Ex::Not(a) => said.extend(name(a)),
            Ex::And(a, b) | Ex::Or(a, b) | Ex::Imp(a, b) | Ex::Iff(a, b) => said.extend(name(a).into_iter().chain(name(b))),
            Ex::Cup(a, b) | Ex::Cap(a, b) | Ex::Minus(a, b) => sets.extend(name(a).into_iter().chain(name(b))),
            Ex::Chain(a, r) => {
                let mut l = &**a;
                for (r, b) in r {
                    match r {
                        Rel::Sub => sets.extend(name(l).into_iter().chain(name(b))),
                        Rel::In | Rel::NotIn => sets.extend(name(b)),
                        _ => {}
                    }
                    l = b;
                }
            }
            Ex::Fun("det" | "tr" | "rank" | "transpose" | "adjoint", a) => a[0].each(&mut |e| mats.extend(name(e))),
            Ex::Cross(..) => cross = true,
            Ex::Quant(_, n, ..) => {
                tied.insert(n.clone());
            }
            _ => {}
        });
    }
    if cross {
        sheet.space = 3;
    }
    let free = |n: &String| !sheet.defs.contains_key(n) && !sheet.kinds.contains_key(n) && !sheet.fixed.contains_key(n);
    let (mut truth, mut set, mut mat) = (vec![], vec![], vec![]);
    for e in &all {
        e.each(&mut |e| {
            if let Some(n) = name(e).filter(|n| free(n) && !tied.contains(n)) {
                if said.contains(&n) {
                    truth.push(n);
                } else if sets.contains(&n) || !sets.is_empty() {
                    set.push(n);
                } else if !mats.is_empty() && !all.iter().any(|e| e.mentions("n")) && !matches!(n.as_str(), "I" | "E" | "O") {
                    mat.push(n);
                }
            }
        });
    }
    for n in truth {
        sheet.kinds.insert(n, Ex::Base('B'));
    }
    sheet.sets = set;
    for n in mat {
        sheet.kinds.insert(n, Ex::Mats(Box::new(Ex::Num(2.0)), Box::new(Ex::Num(2.0)), 'm'));
    }
}

/// 先頭の ∀ を外して自由な文字にし、「ならば」の前提を条件に移す（条件の等式を解いて、前提を満たす値を作るため）
fn unwrap(sheet: &Sheet, given: &[Ex], claim: &Ex) -> (Sheet, Vec<Ex>, Ex) {
    let (mut sheet, mut given, mut claim) = (sheet.clone(), given.to_vec(), claim.clone());
    loop {
        match claim {
            Ex::Quant(read::Quant::All, n, d, b) if !d.as_ref().is_some_and(|d| d.mentions(&n)) && !sheet.defs.contains_key(&n) && !sheet.kinds.contains_key(&n) && !given.iter().any(|g| g.mentions(&n)) && !sheet.defs.values().any(|x| matches!(x, Def::Val(e) | Def::Fun(_, e) | Def::Seq(_, _, e) if e.mentions(&n))) => {
                if let Some(d) = d {
                    sheet.kinds.insert(n, *d);
                }
                claim = *b;
            }
            Ex::Imp(a, b) => {
                let mut p = vec![];
                flat(&a, &mut p);
                given.extend(p.into_iter().cloned());
                claim = *b;
            }
            c => return (sheet, given, c),
        }
    }
}

fn listing(w: &World) -> String {
    let mut v: Vec<String> = w.vars.borrow().iter().map(|(n, v)| format!("{n}={}", calc::show(v))).collect();
    v.sort();
    v.join(", ")
}

/// 決めていない集合の文字に、{1,2,3,4} の部分集合を入れる
fn with_sets(sheet: &Sheet, seed: u64) -> Option<Sheet> {
    if sheet.sets.is_empty() {
        return None;
    }
    let mut s = sheet.clone();
    for (k, n) in sheet.sets.iter().enumerate() {
        let bits = calc::mix(seed * 31 + k as u64 + 7);
        s.defs.insert(n.clone(), Def::Val(Ex::Set((1..=4).filter(|j| bits >> j & 1 == 1).map(|j| Ex::Num(j as f64)).collect())));
    }
    Some(s)
}

/// 条件を満たす値の組を 1 つ作り、主張の真偽を見る
fn one(sheet: &Sheet, given: &[Ex], claim: &Ex, seed: u64, left: &mut u64) -> Result<Option<(Tv, String)>, Er> {
    let own = with_sets(sheet, seed);
    let sheet = own.as_ref().unwrap_or(sheet);
    let w = World::new(sheet, seed, *left);
    let run = || {
        // 先に全部の文字に触れて、値を選ぶ
        let ready = match holds(&w, given) {
            Ok(t) => t,
            Err(Er::Undef) => Tv(None, false),
            Err(e) => return Err(e),
        };
        if ready.0 != Some(true) && solve(&w, given).is_none() {
            return Ok(None);
        }
        let firm = match holds(&w, given) {
            Ok(Tv(Some(true), s)) => s,
            Ok(_) | Err(Er::Undef) => return Ok(None),
            Err(e) => return Err(e),
        };
        // 等式を解いて動かした値が、決めた範囲に残っているか
        for (n, v) in w.vars.borrow().clone() {
            if let Some(s) = sheet.kinds.get(&n) {
                if !matches!(s, Ex::Base('B') | Ex::Mats(..)) && w.member(&v, s, &mut vec![]).map(|t| t.0) == Ok(Some(false)) {
                    return Ok(None);
                }
            }
        }
        match w.truth(claim, &mut vec![]) {
            // 前提を 1 度も満たさなかった「ならば」は、確かめたことにならない
            Ok(t) if t.0 == Some(true) && w.imps.get() > 0 && w.hits.get() == 0 => Ok(None),
            Ok(t) => Ok(Some((Tv(t.0, t.1 && firm), format!("{}{}", listing(&w), sheet.sets.iter().map(|n| format!(" {n}={:?}", sheet.defs.get(n))).collect::<String>())))),
            Err(Er::Undef) => Ok(None),
            Err(e) => Err(e),
        }
    };
    let r = run();
    *left = w.left.get();
    r
}

/// 答えの段（真なら true）と答えの文から、検算の結果を返す
pub fn recheck(line: &str, said: bool, text: &str) -> Found {
    let (mut sheet, given, claim) = match open(line) {
        Ok(x) => x,
        Err(e) => return Found::Cannot(format!("読めない: {e}")),
    };
    let mut left = 800_000;
    let mut written = None;
    if let Some(case) = if said { None } else { case(text) } {
        let known = |n: &str| {
            let mut y = false;
            for e in given.iter().chain([&claim]) {
                e.each(&mut |e| {
                    y |= match e {
                        Ex::Var(v) | Ex::Quant(_, v, ..) => v == n,
                        Ex::Sub(v, _, t) => v == n || format!("{v}_{t}") == n || n.starts_with(&format!("{v}_")),
                        Ex::Call(_, _, a) => a.is_empty(),
                        _ => false,
                    }
                });
            }
            y || sheet.defs.values().any(|d| matches!(d, Def::Val(e) | Def::Fun(_, e) | Def::Seq(_, _, e) if e.mentions(n)))
        };
        if let Some((n, _)) = case.iter().find(|(n, _)| !known(n)) {
            return Found::Cannot(format!("反例の文字 {n} が行に無い"));
        }
        let shown: Vec<String> = case.iter().map(|(n, v)| format!("{n}={}", calc::show(v))).collect();
        let shown = shown.join(", ");
        for (n, v) in case {
            // 式で決めた文字の値も書いてあれば、決めた式と合うことを条件にする
            if let Some(Def::Val(d)) = sheet.defs.get(&n).cloned() {
                let w = World::new(&sheet, 1, 100_000);
                sheet.fixed.iter().for_each(|(n, v)| {
                    w.vars.borrow_mut().insert(n.clone(), v.clone());
                });
                let _ = d;
                continue;
            }
            if let Some(old) = sheet.fixed.get(&n) {
                if let (V::N(a, _), V::N(b, e)) = (old, &v) {
                    if (a.0 - b.0).abs() > 1e-6 + 10.0 * e {
                        return Found::BadCase(format!("スライダーと違う値 {shown}"));
                    }
                }
            }
            sheet.fixed.insert(n, v);
        }
        // 成分を並べた反例 p = (1/4, 3/4): 個数 n はその長さ
        let long = sheet.fixed.values().filter_map(|v| if let V::M(r, c, _) = v { (*c == 1 || r == c).then_some((*c, *r)) } else { None }).max().map(|x| x.1);
        if let Some(r) = long {
            if !sheet.fixed.contains_key("n") && !sheet.defs.contains_key("n") {
                sheet.fixed.insert("n".into(), V::N(calc::C(r as f64, 0.0), 0.0));
            }
        }
        for (n, v) in &sheet.fixed {
            if let Some(s) = sheet.kinds.get(n) {
                let w = World::new(&sheet, 1, 100_000);
                if let Ok(Tv(Some(false), true)) = w.member(v, s, &mut vec![]) {
                    return Found::BadCase(format!("{n} が範囲に無い: {shown}"));
                }
            }
        }
        written = Some(shown);
    }
    // そのままの主張・∀ と前提を外した主張・⇔ の両向き
    let (s1, g1, c1) = unwrap(&sheet, &given, &claim);
    let mut ways = vec![(s1, g1, c1.clone())];
    if let Ex::Iff(a, b) = c1 {
        let (s, g, c) = ways.pop().unwrap();
        for (p, q) in [(&a, &b), (&b, &a)] {
            ways.push(unwrap(&s, &g, &Ex::Imp(p.clone(), q.clone())));
        }
        ways.push((s, g, c));
    }
    let many = ways.len() as u64;
    let (mut yes, mut met, mut stop) = (0, 0, None);
    for seed in 0..120u64 {
        let (sheet, given, claim) = &ways[(seed % many) as usize];
        match one(sheet, given, claim, seed, &mut left) {
            Ok(None) => {}
            Ok(Some((t, at))) => {
                met += 1;
                if t == Tv(Some(false), true) {
                    return if said { Found::FalseTrue(at) } else { Found::Agree(1) };
                }
                yes += (t.0 == Some(true)) as usize;
            }
            Err(Er::Cannot(s)) => return Found::Cannot(s),
            Err(e) => {
                stop = Some(e);
                break;
            }
        }
        if met >= 24 {
            break;
        }
    }
    if let Some(shown) = written {
        // 反例だけを入れて、条件が確かに破れるか
        // ⇔ は 2 つの向きに分けて前提を作っているので、そのままの主張（最後の 1 つ）だけを見る
        for (sheet, given, _) in ways.iter().rev().take(1) {
            let w = World::new(sheet, 3, 100_000);
            for g in given {
                let mut open = false;
                g.each(&mut |e| match e {
                    Ex::Var(n) => open |= !sheet.fixed.contains_key(n) && !matches!(n.as_str(), "pi" | "e" | "i"),
                    Ex::Sub(n, ..) => open |= !sheet.fixed.contains_key(n),
                    Ex::Call(..) | Ex::Quant(..) | Ex::Folded(..) => open = true,
                    _ => {}
                });
                if !open && matches!(w.truth(g, &mut vec![]), Ok(Tv(Some(false), true))) {
                    return Found::BadCase(format!("{shown}（主張の前提か上の行が破れる）"));
                }
            }
        }
        if yes >= 1 && yes == met {
            return Found::NotBroken(shown);
        }
        return match stop {
            Some(e) => refuse(e),
            None if met == 0 => Found::Cannot("反例の値で、条件か主張の値が決まらない".into()),
            None => Found::Cannot("反例で破れることを数値で決められない".into()),
        };
    }
    if yes >= 1 && yes * 2 >= met {
        return if said { Found::Agree(yes) } else { Found::Doubt(yes) };
    }
    match stop {
        Some(e) => refuse(e),
        None if met == 0 => Found::Cannot("条件を満たす値が見つからない".into()),
        None => Found::Cannot("主張の真偽を数値で決められない".into()),
    }
}

fn refuse(e: Er) -> Found {
    Found::Cannot(match e {
        Er::Cannot(s) => s,
        Er::Undef => "式に値が無い".into(),
        Er::Heavy => "計算の量を超えた".into(),
    })
}

/// 答えの文の段: 真なら Some(true)（`core/scripts/rows/compare.mjs` の verdict と同じ言葉）
pub fn verdict(kind: &str) -> Option<bool> {
    let first = |w: &[&str]| w.iter().filter_map(|w| kind.find(w)).min().unwrap_or(usize::MAX);
    let yes = first(&["（真）", "真。恒等式", "両辺は同じ値です", "この方程式の解です"]);
    let no = first(&["（偽）", "としては偽", "の下では偽", "両辺は違う値です", "この方程式の解ではありません", "とは違う数列です"]);
    match yes.cmp(&no) {
        std::cmp::Ordering::Less => Some(true),
        std::cmp::Ordering::Greater => Some(false),
        _ => None,
    }
}
