//! 行列族の外積（文書 40 の EX7）: $\operatorname{Pf}(K_{2n})$ と $\operatorname{tr}\Lambda^kK_n$。規則は [`fieldnum::matrix_family::wedge`]。
//!
//! | 行 | 読み方 |
//! |---|---|
//! | `{Pf}(K_(2n))`・`@tr{Lambda}^(2)K_(n)` | n の式。ほかの式・等式・∀n の中でも使える（[`Reader::value`]） |
//! | `@tr{Lambda}^(k)K_(n)`（k も文字） | $\binom nk$ の入った式か、次数ごとの表。等式は $0\le k\le n$ で比べる（[`answer`]） |
//! | `{Pf}(K_4)`・`{Lambda}^(2)K_4`・n がスライダー | 数の行列に書き直して、外積代数の道（`crate::exterior`）へ |
//!
//! 外積代数の行は `crate::exterior` が先に見るので、この行だけは、その前に [`open`] が読む

use fieldnum::matrix_family::{closed, pieces, wedge as rules, wedge::W};

use super::direct::{Arith, Cell, Exact, Residue};
use super::read::Book;
use super::say::{Reader, Value};
use super::*;

/// 式の中の印: `{family_pf_K}_(2n)`・`{family_tw0_K}_(n)`（0 は、次数の式の番号）
const PF: &str = "family_pf_";
const TW: &str = "family_tw";

/// 印の付いた名前
pub(super) enum Mark {
    Pfaffian,
    /// 次数の式の番号
    Sum(usize),
}

/// 印と、行列族の名前
pub(super) fn mark(name: &str) -> Option<(Mark, &str)> {
    if let Some(n) = name.strip_prefix(PF) {
        return Some((Mark::Pfaffian, n));
    }
    let (k, n) = name.strip_prefix(TW)?.split_once('_')?;
    Some((Mark::Sum(k.parse().ok()?), n))
}

fn marked(l: &str) -> bool {
    ["{Pf}", "{pf}", "{Lambda}", "@wedgepow"].iter().any(|w| l.contains(w))
}

/// 行列族の外積の行を、外積代数の行より先に読む（無ければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    if !src.contains(NAME) && !rows.iter().any(|r| r.contains(NAME)) || !src.lines().chain(rows.iter().map(String::as_str)).any(marked) {
        return Ok(None);
    }
    let all: Vec<String> = src.lines().map(|l| l.trim().to_string()).chain(rows.iter().map(|r| r.trim().to_string())).collect();
    let book = Book::new(&all, params);
    if book.families.is_empty() {
        return Ok(None);
    }
    let ours = |l: &str| marked(l) && book.mentions(l);
    for r in rows.iter_mut().filter(|r| ours(r)) {
        let mut used = Vec::new();
        if let Some(t) = line(&book, r.trim(), true, &mut used)? {
            crate::generic::also(Vec::new(), used);
            *r = t;
            continue;
        }
    }
    let out: Vec<String> = src.lines().map(|l| if ours(l) { line(&book, l.trim(), false, &mut Vec::new()).ok().flatten().unwrap_or_else(|| l.to_string()) } else { l.to_string() }).collect();
    let out = out.join("\n");
    Ok((out != src).then_some(out))
}

type Read = Result<Option<String>, String>;

impl Book<'_> {
    /// 文字の大きさの $\Lambda^kK_n$ が、トレースの外に残っているか（数の大きさの行列族は、もう数の行列に書き直してある）
    pub(super) fn leftover(&self, text: &str) -> bool {
        let Some(s) = Scan::new(text) else { return false };
        let mut k = 0;
        while k < s.len_tokens() {
            if let Some((_, next)) = self.wedged(&s, k) {
                k = next;
                continue;
            }
            match s.tok(k) {
                Some(Tok::Op(o)) if o == "wedgepow" => return true,
                Some(Tok::Var(v)) if v == "Lambda" && s.tok(k + 1) == Some(&Tok::Caret) && !self.params.contains_key(v) => return true,
                _ => k += 1,
            }
        }
        false
    }

    /// 字句 `k` から始まる $\operatorname{Pf}(K_m)$・$\operatorname{tr}\Lambda^kK_m$ の、印の付いた名前と、次の字句
    pub(super) fn wedged(&self, s: &Scan, k: usize) -> Option<(String, usize)> {
        let family = |at: usize| -> Option<(String, usize)> {
            // 名前と、番号の括弧の終わり
            let Some(Tok::Var(v)) = s.tok(at) else { return None };
            self.family(v).filter(|f| f.sizes.len() == 1 && s.tok(at + 1) == Some(&Tok::Sub) && s.tok(at + 2) == Some(&Tok::LParen))?;
            Some((v.clone(), s.close(at + 2)?))
        };
        // 包む括弧を外して読む
        let wrapped = |mut at: usize| -> Option<(String, usize, String)> {
            let mut open = Vec::new();
            while s.tok(at) == Some(&Tok::LParen) {
                open.push(at);
                at += 1;
            }
            let (name, end) = family(at)?;
            let index = s.chars(s.start(at + 2), s.end(end));
            let mut next = end + 1;
            for o in open.into_iter().rev() {
                if s.close(o) != Some(next) {
                    return None;
                }
                next += 1;
            }
            Some((name, next, index))
        };
        match s.tok(k)? {
            Tok::Var(v) if matches!(v.as_str(), "Pf" | "pf") && !self.params.contains_key(v) => {
                let (name, next, index) = wrapped(k + 1)?;
                Some((format!("{{{PF}{name}}}_{index}"), next))
            }
            Tok::Op(o) if o == "tr" => {
                let open = (s.tok(k + 1) == Some(&Tok::LParen)).then_some(k + 1);
                let at = open.map_or(k + 1, |o| o + 1);
                let from = match s.tok(at)? {
                    Tok::Var(v) if v == "Lambda" && s.tok(at + 1) == Some(&Tok::Caret) => at + 2,
                    Tok::Op(o) if o == "wedgepow" => at + 1,
                    _ => return None,
                };
                let end = s.close(from)?;
                let degree = crate::parser::parse_with(&s.chars(s.start(from + 1), s.start(end)), &crate::expand::names()).ok()?;
                let (name, mut next, index) = wrapped(end + 1)?;
                if let Some(o) = open {
                    if s.close(o) != Some(next) {
                        return None;
                    }
                    next += 1;
                }
                let mut all = self.degrees.borrow_mut();
                let id = all.iter().position(|e| *e == degree).unwrap_or_else(|| {
                    all.push(degree);
                    all.len() - 1
                });
                Some((format!("{{{TW}{id}_{name}}}_{index}"), next))
            }
            _ => None,
        }
    }
}

const NO_RULE: &str = "この形の成分では、n が文字のままのパフィアンの規則が見つかりません（読めるのは、対角の上が「i だけの式 × j だけの式」・三重対角・階数の小さいもの・(x_i−x_j)/(x_i+x_j)）。n をスライダーか数にすると計算できます";

fn rule_text(rule: rules::Rule) -> String {
    match rule {
        rules::Rule::Product => "対角の上が「i だけの式 × j だけの式」なので、1 行目から 2 行目の倍を引く（列も同じに）と、2 つ小さい大きさに戻る".into(),
        rules::Rule::Tridiagonal => "三重対角なので、1 行目で展開すると、2 つ小さい大きさに戻る".into(),
        rules::Rule::Rank(s) => format!("成分が「i だけの式 × j だけの式」{s} 個の和なので、階数は {s} 以下。それより大きい交代行列のパフィアンは 0"),
        rules::Rule::Schur => "シューアのパフィアン（xᵢ と xⱼ の差と和の比）".into(),
        rules::Rule::Newton => "ニュートンの恒等式で、K, K², … のトレースから（tr ΛᵏK は、固有値を k 個ずつ掛けた和）".into(),
        rules::Rule::Lemma(s) => format!("単位行列の定数倍に、階数 {s} の行列を足した形"),
        rules::Rule::Triangular => "三角行列で、対角の成分が全部同じ".into(),
    }
}

impl Reader<'_> {
    /// 式が、印の付いた名前 1 つなら、その値
    pub(super) fn wedge(&self, name: &str, index: &Expr) -> Option<Result<Value, String>> {
        let (mark, family) = mark(name)?;
        let entry = self.entry_of(family)?;
        Some(match mark {
            Mark::Pfaffian => self.pfaffian(&entry, self.real(family, index)),
            Mark::Sum(id) => self.sum(&entry, id, self.real(family, index)),
        })
    }

    /// 番号の式 $an+b$
    fn line_of(&self, e: &Expr) -> Option<(i64, i64)> {
        let t = pieces::resolve(&self.tab, &self.scalar_term(e)?, pieces::Region::Band(0))?;
        let l = self.tab.lin(&t)?;
        (l.of.keys().all(|v| v == S)).then_some((l.get(S), l.c))
    }

    /// 番号の式 $an+b$ の所の、行列の本当の大きさ（$K_n$ を 2n 次と決めた族なら 2 倍）
    fn real(&self, family: &str, index: &Expr) -> Option<(i64, i64)> {
        let ((a, b), (p, q)) = (self.line_of(index)?, self.scale_of(family));
        Some((p * a, p * b + q))
    }

    fn pfaffian(&self, entry: &T, size: Option<(i64, i64)>) -> Result<Value, String> {
        let n = self.n;
        let (a, b) = size.ok_or_else(|| format!("Pf の中の行列の大きさは、2{n} のように書いてください"))?;
        let found = match rules::pfaffian(&self.tab, entry) {
            Err(rules::Lost::Shape) => return Err("パフィアンは交代行列（対角が 0 で、転置すると符号が変わる行列）で使えます。この行列族は、交代行列ではありません".into()),
            other => other,
        };
        if a % 2 == 0 && b % 2 != 0 {
            self.rule("奇数次の交代行列のパフィアンは、いつも 0".into());
            return Ok(Value::Form(H::of(self.tab.int(0))));
        }
        if a != 2 {
            return Err(format!("パフィアンは偶数次の行列で使います。Pf(K_{{2{n}}}) のように、大きさを 2{n} と書いてください"));
        }
        let d = found.map_err(|_| NO_RULE)?;
        self.rule(rule_text(d.rule));
        let shift = b / 2;
        self.needs((d.from - shift).max(1));
        let h = if shift == 0 { Some(d.answer) } else { super::say::moved(&self.tab, &d.answer, 1, shift) };
        h.map(Value::Form).ok_or_else(|| NO_RULE.into())
    }

    fn degree_of(&self, id: usize) -> Option<T> {
        let e = self.book.degrees.borrow().get(id).cloned()?;
        // 次数のスライダーは、今の値で
        self.scalar_term(&e).map(|t| self.book.params.keys().fold(t, |t, v| self.book.size(v).map_or(t.clone(), |k| t.put(v, &num(k as i128)))))
    }

    fn sum(&self, entry: &T, id: usize, size: Option<(i64, i64)>) -> Result<Value, String> {
        let n = self.n;
        if size != Some((1, 0)) {
            return Err(format!("Λ^k の中の行列の大きさは、文字 {n} か数で書いてください"));
        }
        let k = self.degree_of(id).ok_or("Λ の次数が読めません")?;
        // 最高次 Λⁿ: 行列式
        if k == var(S) {
            self.rule("いちばん上の次数 Λⁿ の成分は、行列式 1 つだけ".into());
            return self.det(entry);
        }
        let whole = k.exact(&Env::new(&[])).filter(|r| r.d == 1).ok_or_else(|| format!("Λ の次数は、数か、{n} と別の文字 1 つ（に数を足したもの）で書いてください"))?.n;
        let k = usize::try_from(whole).map_err(|_| "Λ の次数は、0 以上の整数にしてください")?;
        let s = rules::sum(&self.tab, entry, k).ok_or("この行列族の tr Λᵏ は、n が文字のままの閉じた式になりません。n をスライダーか数にすると計算できます")?;
        self.rule(rule_text(s.rule));
        self.needs(s.from);
        Ok(Value::Form(H::of(s.f)))
    }

    /// 式の中の、次数の文字（n と別の、決めていない文字）
    pub(super) fn degree_letter(&self, e: &Expr) -> Option<String> {
        let found = RefCell::new(None);
        e.rewrite(&|x| {
            if let Expr::Index { name, .. } = x {
                if let Some((Mark::Sum(id), _)) = mark(name) {
                    let mut names = Vec::new();
                    if let Some(d) = self.book.degrees.borrow().get(id) {
                        d.collect_vars(&mut names);
                    }
                    if let Some(k) = names.into_iter().find(|v| v != self.n && !self.book.params.contains_key(v)) {
                        found.replace(Some(k));
                    }
                }
            }
            None
        });
        found.into_inner()
    }

    /// 印の付いた名前の、大きさを決めた値（行列を書き並べて、じかに）
    pub(super) fn wedge_direct<A: Arith>(&self, a: &A, name: &str, index: &Expr) -> Option<Cell<A::E>> {
        let (mark, family) = mark(name)?;
        let entry = self.entry_of(family)?;
        let whole = |t: &T| t.exact(a.at()).filter(|r| r.d == 1 && (0..=60).contains(&r.n)).map(|r| r.n as i64);
        let (p, q) = self.scale_of(family);
        let m = self.grid(a, &entry, p * whole(&self.scalar_term(index)?)? + q)?;
        Some(Cell::S(match mark {
            Mark::Pfaffian => folded(a, m)?,
            Mark::Sum(id) => {
                let k = whole(&self.degree_of(id)?)? as usize;
                minors(a, &m)?.get(k).cloned().unwrap_or_else(|| a.int(0))
            }
        }))
    }
}

/// 交代行列の値: 行と列を一緒に、2 つずつ掃き出す
fn folded<A: Arith>(a: &A, mut m: Vec<Vec<A::E>>) -> Option<A::E> {
    let n = m.len();
    let minus = |x: &A::E| a.mul(x, &a.int(-1));
    if (0..n).any(|i| (0..=i).any(|j| minus(&m[j][i]).as_ref() != Some(&m[i][j]))) {
        return None;
    }
    if n % 2 == 1 {
        return Some(a.int(0));
    }
    let mut out = a.int(1);
    for k in (0..n).step_by(2) {
        let Some(j) = (k + 1..n).find(|j| m[k][*j] != a.int(0)) else { return Some(a.int(0)) };
        if j != k + 1 {
            m.swap(j, k + 1);
            m.iter_mut().for_each(|r| r.swap(j, k + 1));
            out = minus(&out)?;
        }
        out = a.mul(&out, &m[k][k + 1])?;
        let by = a.inverse(&m[k][k + 1])?;
        let (p, q) = (m[k].clone(), m[k + 1].clone());
        for row in m.iter_mut().skip(k + 2) {
            let (x, y) = (minus(&a.mul(&row[k + 1], &by)?)?, a.mul(&row[k], &by)?);
            for c in k + 2..n {
                row[c] = a.add(&a.add(&row[c], &a.mul(&x, &p[c])?)?, &a.mul(&y, &q[c])?)?;
            }
        }
    }
    Some(out)
}

/// 次数ごとの、主小行列式の和（固有多項式の係数）
fn minors<A: Arith>(a: &A, m: &[Vec<A::E>]) -> Option<Vec<A::E>> {
    let n = m.len();
    let mut out = vec![a.int(1)];
    let mut now: Vec<Vec<A::E>> = (0..n).map(|i| (0..n).map(|j| a.int(i64::from(i == j))).collect()).collect();
    for k in 1..=n {
        let own: Vec<Vec<A::E>> = m.iter().map(|r| (0..n).map(|j| r.iter().zip(&now).try_fold(a.int(0), |s, (x, row)| a.add(&s, &a.mul(x, &row[j])?))).collect()).collect::<Option<_>>()?;
        let trace = (0..n).try_fold(a.int(0), |s, i| a.add(&s, &own[i][i]))?;
        let c = a.mul(&trace, &a.inverse(&a.int(k as i64))?)?;
        out.push(c.clone());
        now = own.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, x)| { let y = a.mul(x, &a.int(-1))?; if i == j { a.add(&c, &y) } else { Some(y) } }).collect()).collect::<Option<_>>()?;
    }
    Some(out)
}

// ---- 次数 k も文字の行 ----

/// 片側の値: 1 つの式（$\binom nk$ は [`rules::B`]）
fn value(r: &Reader, e: &Expr) -> Option<F> {
    let tab = &r.tab;
    let both = |a: &Expr, b: &Expr| Some((value(r, a)?, value(r, b)?));
    match e {
        Expr::Index { name, .. } if mark(name).is_some() => {
            let Some((Mark::Sum(id), family)) = mark(name) else { return None };
            let g = rules::general(tab, &r.entry_of(family)?)?;
            let l = tab.lin(&pieces::resolve(tab, &r.degree_of(id)?, pieces::Region::Band(0))?).filter(|l| l.get(W) == 1 && l.of.len() == 1)?;
            r.rule(rule_text(g.rule));
            rules::joined(tab, &g, l.c)
        }
        Expr::Call(Func::NCr, l) => {
            let [n, k] = l.as_slice() else { return None };
            let line = |e: &Expr| tab.lin(&pieces::resolve(tab, &r.scalar_term(e)?, pieces::Region::Band(0))?);
            let (n, k) = (line(n)?, line(k)?);
            // C(n+a, k+b) か、C(n+a, n−k+b) = C(n+a, k+a−b)
            let own = |l: &fieldnum::matrix_family::field::Lin| (l.get(S), l.get(W));
            let b = match (own(&n), own(&k)) {
                ((1, 0), (0, 1)) => k.c,
                ((1, 0), (1, -1)) => n.c - k.c,
                _ => return None,
            };
            (n.c.abs() <= 6 && b.abs() <= 6).then(|| rules::shifted_binomial(tab, n.c, b))?
        }
        Expr::Neg(a) => Some(tab.neg(&value(r, a)?)),
        Expr::Bin(BinOp::Add, a, b) => both(a, b).and_then(|(a, b)| tab.add(&a, &b)),
        Expr::Bin(BinOp::Sub, a, b) => both(a, b).and_then(|(a, b)| tab.sub(&a, &b)),
        Expr::Bin(BinOp::Mul, a, b) => both(a, b).and_then(|(a, b)| tab.mul(&a, &b)),
        Expr::Bin(BinOp::Div, a, b) => both(a, b).and_then(|(a, b)| tab.div(&a, &b)),
        _ if !r.holds_matrix(e) => pieces::resolve(tab, &r.scalar_term(e)?, pieces::Region::Band(0)),
        _ => None,
    }
}

/// 次数の文字 `k` の残る行の答え。`other` があれば等式
pub(super) fn answer(r: &Reader, k: &str, left: &Expr, other: Option<(&Expr, bool)>, least: i64) -> Result<Shown, String> {
    let (n, tab) = (r.n, &r.tab);
    let name = |v: &str| if v == W { k.to_string() } else { super::say::letter(v, n) };
    let mut s = Shown::default();
    let notes = |r: &Reader, s: &mut Shown| s.notes.extend(r.rules.borrow().iter().map(|t| format!("規則: {t}")));
    let Some((right, equal)) = other else {
        // 値の行
        let Expr::Index { name: own, .. } = left else { return Err(format!("次数 {k} が文字のままの tr Λ^{k} は、1 つだけの行か、等式で使えます")) };
        let family = mark(own).ok_or("この式は読めません")?.1;
        let g = r.entry_of(family).and_then(|t| rules::general(tab, &t)).ok_or_else(|| format!("{n} と {k} が両方とも文字のままの式は見つかりません。{k} を 2 などの数にすると、{n} の式を探します"))?;
        s.notes.push(format!("規則: {}", rule_text(g.rule)));
        if let Some(f) = value(r, left) {
            let rest = tab.div(&f, &tab.letter(rules::B).ok_or("計算が大きすぎます")?).ok_or("計算が大きすぎます")?;
            let t = closed::latex(tab, &rest, &name);
            let t = if t.contains(['+', '-']) && !t.starts_with('\\') { format!(r"\left({t}\right)") } else { t };
            s.latex = format!(r"\binom{{{n}}}{{{k}}}{}", if t == "1" { "" } else { &t });
            s.kind = format!("{n} と {k} の式で書けます（どの {n} でも、0 ≦ {k} ≦ {n}）");
        } else if tab.is_zero(&g.c) {
            let rows: Vec<String> = g.e.iter().enumerate().map(|(j, e)| format!(r"{}&\left({k}={j}\right)", closed::latex(tab, e, &name))).chain([format!(r"0&\left({k}\ge {}\right)", g.e.len())]).collect();
            s.latex = format!(r"\begin{{cases}}{}\end{{cases}}", rows.join(r"\\"));
            s.kind = format!("{k} ≧ {} では、いつも 0（どの {n} でも）", g.e.len());
        } else {
            return Err(format!("{k} が文字のままの式にまとまりません。{k} を数にしてください"));
        }
        return Ok(s);
    };
    // 等式: 小さい n と 0 ≦ k ≦ n の全部で、じかに計算した値を比べる
    let last = 7.max(least + 3);
    let mut found = None;
    'all: for m in least..=last {
        for d in 0..=m {
            for seed in 1..=2 {
                let env = Env { seed, ..Env::new(&[(S, m), (W, d)]) };
                let at = Residue(env.clone());
                let (Some(Cell::S(x)), Some(Cell::S(y))) = (r.direct(&at, left), r.direct(&at, right)) else {
                    return Err(format!("{n} = {m}, {k} = {d} のときの値がありません"));
                };
                if x != y {
                    let exact = |e: &Expr| if let Some(Cell::S(v)) = r.direct(&Exact(env.clone()), e) { Some(super::say::number(v)) } else { None };
                    let values = exact(left).zip(exact(right)).map(|(a, b)| format!("（左 {a}、右 {b}）")).unwrap_or_default();
                    found = Some(format!("{n} = {m}, {k} = {d}{values}"));
                    break 'all;
                }
            }
        }
    }
    let same = || value(r, left).zip(value(r, right)).is_some_and(|(a, b)| a == b);
    s.kind = match (found, equal) {
        (Some(at), true) => format!("成り立たない（偽）。{at} で違います"),
        (None, false) => format!("成り立たない（偽）。{n} = {least}, {k} = 0 では等しい"),
        (Some(_), false) => return Err(format!("次数 {k} が文字のままの ≠ の文は、まだ決められません")),
        (None, true) if same() => {
            notes(r, &mut s);
            format!("成り立つ（真）。どの {n} と 0 ≦ {k} ≦ {n} でも")
        }
        (None, true) => format!("{n} = {least}〜{last} と 0 ≦ {k} ≦ {n} では成り立ちますが、どの {n}, {k} でもとは言えません（決められません）"),
    };
    Ok(s)
}
