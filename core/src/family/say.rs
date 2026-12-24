//! n が文字のままの行の答え: 式の値と、等式の真偽。文は、使った規則・小さい n の別扱い・文字が重なる場合まで書く。

use fieldnum::matrix_family::{closed, det::Rule, matrix::Shape, CHECKED};

use super::read::{assumed, text, Book};
use super::*;

/// 式の値
#[derive(Debug, Clone)]
pub(super) enum Value {
    /// 成分の式
    Matrix(T),
    /// n の式
    Form(H),
    /// 行列式と、その行列
    Det(Box<Det>, T),
    Rank(Rank, T),
}

/// 式を読む
pub(super) struct Reader<'a> {
    book: &'a Book<'a>,
    /// 大きさの文字
    n: &'a str,
    pub tab: Table,
    /// 途中で使った行列式の答え（規則・別扱い）
    dets: RefCell<Vec<(Det, T)>>,
    guess: std::cell::Cell<bool>,
}

const NO_FORM: &str = "n が文字のままの閉じた式は見つかりません。n をスライダーか数にすると計算できます";

fn identity() -> T {
    T::Cases(vec![(C::Cmp(Cmp::Eq, var(I), var(J)), num(1))], Some(Box::new(num(0))))
}

pub(super) fn turned(t: &T) -> T {
    t.put(I, &var("#t")).put(J, &var(I)).put("#t", &var(J))
}

/// 答えの式を成分の式の形に（残った積があれば None）
fn as_term(tab: &Table, h: &H) -> Option<T> {
    if !h.prods.is_empty() || h.sup != 0 {
        return None;
    }
    let mut l = vec![matrix::to_term(tab, &h.f)];
    if h.fact != 0 {
        l.push(T::Pow(Box::new(T::Fact(Box::new(var(S)))), Box::new(num(h.fact as i128))));
    }
    for (b, c) in &h.tri {
        // b^{c·n(n−1)/2}
        let own = matrix::to_term(tab, &tab.based(b, &fieldnum::matrix_family::field::Lin::int(1), 1)?);
        let e = T::Mul(vec![num(*c as i128), var(S), T::Add(vec![var(S), num(-1)]), T::Num(1, 2)]);
        l.push(T::Pow(Box::new(own), Box::new(e)));
    }
    Some(T::Mul(l))
}

/// 大きさを d ずらした式
fn moved(tab: &Table, h: &H, d: i64) -> Option<H> {
    let t = as_term(tab, h)?;
    closed::read(tab, &t.put(S, &T::Add(vec![var(S), num(d as i128)])))
}

impl<'a> Reader<'a> {
    pub fn new(book: &'a Book<'a>, n: &'a str) -> Reader<'a> {
        Reader { book, n, tab: book.table(), dets: RefCell::default(), guess: std::cell::Cell::new(false) }
    }

    fn scalar(&self, e: &Expr) -> Result<Value, String> {
        let t = self.book.term(e, &|v: &str| (v == self.n).then(|| var(S))).ok_or("この式は、n が文字のままでは読めません")?;
        closed::read(&self.tab, &t).map(Value::Form).ok_or_else(|| "この式は、n が文字のままでは比べられません".into())
    }

    /// 行列（か、行列から作った値）が入る式か
    fn holds_matrix(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if self.named(x).is_some() || matches!(x, Expr::Index { name, .. } if self.book.family(name).is_some()) {
                found.set(true);
            }
            None
        });
        found.get()
    }

    /// 行列の名前（`K_(n)`・$I_n$・$O$・$I$）
    fn named(&self, e: &Expr) -> Option<T> {
        let free = |v: &str| !self.book.params.contains_key(v) && self.book.family(v).is_none();
        match e {
            Expr::Index { name, index } if matches!(&**index, Expr::Var(v) if v == self.n) => match self.book.family(name).filter(|f| f.sizes.len() == 1) {
                Some(f) => Some(f.entry.clone()),
                None if matches!(name.as_str(), "I" | "E") && free(name) => Some(identity()),
                None if name == "O" && free(name) => Some(num(0)),
                None => None,
            },
            Expr::Var(v) if v == "I" && free(v) => Some(identity()),
            Expr::Var(v) if v == "O" && free(v) => Some(num(0)),
            _ => None,
        }
    }

    pub fn value(&self, e: &Expr) -> Result<Value, String> {
        if let Some(t) = self.named(e) {
            return Ok(Value::Matrix(t));
        }
        if !self.holds_matrix(e) {
            return self.scalar(e);
        }
        let tab = &self.tab;
        let lost = || NO_FORM.to_string();
        match e {
            Expr::Index { name, .. } => Err(format!("{0} の番号は、大きさの文字 {1} か数で書いてください（det の中なら {0}_{{{1}+1}} のようにずらせます）", pretty_name(self.book.family(name).map_or(name.as_str(), |f| &f.name)), self.n)),
            Expr::Neg(a) => self.product(Value::Form(H::of(tab.int(-1))), self.value(a)?),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, mut b) = (self.value(a)?, self.value(b)?);
                if *op == BinOp::Sub {
                    b = self.product(Value::Form(H::of(tab.int(-1))), b)?;
                }
                match (a, b) {
                    (Value::Matrix(a), Value::Matrix(b)) => Ok(Value::Matrix(T::Add(vec![a, b]))),
                    // 0 だけは、零行列とも読む
                    (Value::Matrix(_), _) | (_, Value::Matrix(_)) => Err("行列と数は足せません（単位行列の倍なら λI と書いてください）".into()),
                    (a, b) => {
                        let (a, b) = (self.form(&a)?, self.form(&b)?);
                        let plain = |h: &H| h.tri.is_empty() && h.fact == 0 && h.sup == 0 && h.prods.is_empty();
                        // n! などの付いた項は、同じ形のときだけ足せる
                        if plain(&a) && plain(&b) || (H { f: tab.int(1), ..a.clone() }) == (H { f: tab.int(1), ..b.clone() }) {
                            return Ok(Value::Form(H { f: tab.add(&a.f, &b.f).ok_or_else(lost)?, ..a }));
                        }
                        Err(lost())
                    }
                }
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                // A·A⁻¹ = A⁻¹A = I（逆行列があるとき）
                let inverted = |e: &Expr| match e {
                    Expr::Bin(BinOp::Pow, x, k) if self.book.term(k, &|_| None).and_then(|t| t.exact(&Env::new(&[]))) == Some(Rat::int(-1)) => Some((**x).clone()),
                    _ => None,
                };
                for (x, y) in [(a, b), (b, a)] {
                    if let Some(base) = inverted(y) {
                        if let (Value::Matrix(m), Value::Matrix(o)) = (self.value(x)?, self.value(&base)?) {
                            if m == o && det::det(tab, &m).is_some_and(|d| d.rule.proved() && !matches!(&d.answer, Answer::Closed(h) if tab.is_zero(&h.f))) {
                                return Ok(Value::Matrix(identity()));
                            }
                        }
                    }
                }
                self.product(self.value(a)?, self.value(b)?)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let low = as_term(tab, &self.form(&self.value(b)?)?).ok_or_else(lost)?;
                let inverse = closed::read(tab, &T::Pow(Box::new(low), Box::new(num(-1)))).ok_or_else(lost)?;
                self.product(self.value(a)?, Value::Form(inverse))
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let a = self.value(a)?;
                if let Value::Matrix(m) = &a {
                    if matches!(&**b, Expr::Var(t) if t == "T") {
                        return Ok(Value::Matrix(turned(m)));
                    }
                }
                let k = self.book.term(b, &|_| None).and_then(|t| t.exact(&Env::new(&[]))).filter(|r| r.d == 1 && r.n.abs() <= 12).ok_or("n が文字のままのべきは、−12〜12 の整数だけです")?.n;
                let Value::Matrix(m) = a else {
                    let t = as_term(tab, &self.form(&a)?).ok_or_else(lost)?;
                    return closed::read(tab, &T::Pow(Box::new(t), Box::new(num(k)))).map(Value::Form).ok_or_else(lost);
                };
                let m = if k < 0 { matrix::inverse(tab, &m).ok_or_else(|| self.no_inverse(&m))?.entry(tab) } else { m };
                let mut out = identity();
                for t in 0..k.abs() {
                    out = if t == 0 { m.clone() } else { matrix::product(tab, &out, &m).ok_or_else(lost)?.entry(tab) };
                }
                Ok(Value::Matrix(out))
            }
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                ("transpose", [a]) => match self.value(a)? {
                    Value::Matrix(m) => Ok(Value::Matrix(turned(&m))),
                    _ => Err("転置は、行列に書いてください".into()),
                },
                ("inv", [a]) => self.value(&Expr::Bin(BinOp::Pow, Box::new(a.clone()), Box::new(Expr::Num(-1.0)))),
                ("det", [a]) => {
                    // det K_{n+1}: 大きさをずらす
                    if let Expr::Index { name, index } = a {
                        let at = self.book.term(index, &|v: &str| (v == self.n).then(|| var(S))).and_then(|t| tab.lin(&fieldnum::matrix_family::pieces::resolve(tab, &t, fieldnum::matrix_family::pieces::Region::Band(0))?));
                        if let (Some(l), Some(f)) = (at.filter(|l| l.get(S) == 1 && l.of.len() == 1 && l.c != 0), self.book.family(name).filter(|f| f.sizes.len() == 1)) {
                            let h = self.form(&self.det(&f.entry)?)?;
                            return moved(tab, &h, l.c).map(Value::Form).ok_or_else(lost);
                        }
                    }
                    match self.value(a)? {
                        Value::Matrix(m) => self.det(&m),
                        _ => Err("det は、行列に書いてください".into()),
                    }
                }
                ("tr", [a]) => match self.value(a)? {
                    Value::Matrix(m) => matrix::trace(tab, &m).map(|f| Value::Form(H::of(f))).ok_or_else(lost),
                    _ => Err("tr は、行列に書いてください".into()),
                },
                ("rank", [a]) => match self.value(a)? {
                    Value::Matrix(m) => {
                        let d = det::det(tab, &m);
                        matrix::rank(tab, &m, d.as_ref()).map(|r| Value::Rank(r, m)).ok_or_else(lost)
                    }
                    _ => Err("rank は、行列に書いてください".into()),
                },
                // 成分 (K_n^2)_{2,3}
                ("submat", [a, i, j]) => {
                    let Value::Matrix(m) = self.value(a)? else { return Err("成分は、行列に付けてください".into()) };
                    let at = |e: &Expr| self.book.term(e, &|v: &str| (v == self.n).then(|| var(S))).ok_or_else(lost);
                    let t = m.put(J, &var("#t")).put(I, &at(i)?).put("#t", &at(j)?);
                    closed::read(tab, &t).map(Value::Form).ok_or_else(|| "この番号の成分は、n が文字のままでは決まりません".into())
                }
                _ => Err(format!("{op} は、n が文字のままの行列では使えません")),
            },
            _ => Err("この式は、n が文字のままの行列では読めません".into()),
        }
    }

    fn no_inverse(&self, m: &T) -> String {
        match det::det(&self.tab, m).map(|d| d.answer) {
            Some(Answer::Closed(h)) if self.tab.is_zero(&h.f) => "行列式が 0 なので、逆行列はありません".into(),
            _ => NO_FORM.into(),
        }
    }

    fn det(&self, m: &T) -> Result<Value, String> {
        let d = det::det(&self.tab, m).ok_or(NO_FORM)?;
        if !d.rule.proved() {
            self.guess.set(true);
        }
        self.dets.borrow_mut().push((d.clone(), m.clone()));
        Ok(Value::Det(Box::new(d), m.clone()))
    }

    /// n の式としての値
    fn form(&self, v: &Value) -> Result<H, String> {
        match v {
            Value::Form(h) => Ok(h.clone()),
            Value::Det(d, _) => match &d.answer {
                Answer::Closed(h) => Ok(h.clone()),
                _ => Err(NO_FORM.into()),
            },
            Value::Matrix(_) => Err("行列は、数の式の中では使えません".into()),
            Value::Rank(Rank::Full, _) => self.tab.letter(S).map(H::of).ok_or_else(|| NO_FORM.into()),
            Value::Rank(..) => Err("この階数は、n の式の中では使えません".into()),
        }
    }

    fn product(&self, a: Value, b: Value) -> Result<Value, String> {
        let tab = &self.tab;
        let lost = || NO_FORM.to_string();
        match (a, b) {
            (Value::Matrix(a), Value::Matrix(b)) => matrix::product(tab, &a, &b).map(|s| Value::Matrix(s.entry(tab))).ok_or_else(lost),
            (Value::Matrix(m), k) | (k, Value::Matrix(m)) => {
                let k = as_term(tab, &self.form(&k)?).ok_or_else(lost)?;
                Ok(Value::Matrix(T::Mul(vec![k, m])))
            }
            (a, b) => self.form(&a)?.mul(tab, &self.form(&b)?).map(Value::Form).ok_or_else(lost),
        }
    }

    /// 大きさ n の値の余り（行列式は、規則の答えでなく、行列からじかに）
    fn residue(&self, v: &Value, at: &Env) -> Option<u64> {
        let n = *at.whole.get(S)?;
        match v {
            Value::Form(h) => h.residue(&self.tab, at),
            Value::Det(_, m) => Some(core::det_mod(core::entries_mod(m, n, n, at)?, at.modulus)),
            Value::Rank(_, m) => Some(matrix::rank_mod(core::entries_mod(m, n, n, at)?, at.modulus) as u64),
            Value::Matrix(_) => None,
        }
    }

    /// 大きさ n の正確な値（文字があれば None）
    fn exact(&self, v: &Value, n: i64) -> Option<Rat> {
        match v {
            Value::Form(h) => as_term(&self.tab, h)?.exact(&Env::new(&[(S, n)])),
            Value::Det(_, m) => det::rational(core::entries(m, n, n, n)?),
            Value::Rank(_, m) => Some(Rat::int(matrix::rank_mod(core::entries_mod(m, n, n, &Env::new(&[(S, n)]))?, det::PRIME) as i128)),
            Value::Matrix(_) => None,
        }
    }
}

fn number(r: Rat) -> String {
    let t = if r.d == 1 { r.n.to_string() } else { format!("{}/{}", r.n, r.d) };
    t.replace('-', "−")
}

/// 使った規則の文
fn rule_text(r: &Rule) -> String {
    match r {
        Rule::Triangular => "三角行列なので、対角の成分の積".into(),
        Rule::Separable(0) => "成分が全部 0".into(),
        Rule::Separable(s) => format!("成分が「i だけの式 × j だけの式」{s} 個の和なので、階数は {s} 以下。{} 次からは行が 1 次従属で、行列式は 0", s + 1),
        Rule::Lemma(_) => "対角行列に階数の小さい行列を足した形（行列式の補題 det(D+UVᵀ) = det D·det(I+VᵀD⁻¹U)）".into(),
        Rule::Step => "終わりの行から 1 つ前の行の倍を引き、列も同じにすると、1 つ小さい大きさの行列式に戻る".into(),
        Rule::Tridiagonal => "三重対角なので、D_n = a_n D_(n−1) − b_n D_(n−2) と、1 つずつ小さい大きさに戻る".into(),
        Rule::Induction => "掃き出しの k 段目の式を立てて、k から k+1 へ進むことを確かめた（数学的帰納法）".into(),
        Rule::Vandermonde => "ヴァンデルモンドの行列式".into(),
        Rule::Polynomial => "列が 0, 1, 2, … 次式なので、列どうしの足し引きでヴァンデルモンドの行列式になる".into(),
        Rule::Cauchy => "コーシーの行列式".into(),
        Rule::Smith => "最大公約数の行列（スミスの定理）。約数の行列 E で A = E D Eᵀ と分かれる".into(),
        Rule::Circulant => "巡回行列。1 の n 乗根 ω = e^(2πi/n) ごとの固有値の積".into(),
        Rule::Flipped(r) => format!("列を逆の順に並べ替えて（符号は (−1)^(n(n−1)/2)）: {}", rule_text(r)),
        Rule::Guess(k) => format!("n = 1〜{k} の値に合う式を当てただけです。どの n でも正しいとは確かめていません"),
    }
}

/// 文字の LaTeX
fn letter(v: &str, n: &str) -> String {
    if v == S {
        return n.into();
    }
    let digits = v.len() - v.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (h, d) = v.split_at(v.len() - digits);
    let head = if h.chars().count() > 1 { format!("\\{h}") } else { h.to_string() };
    if d.is_empty() || h.is_empty() { head } else { format!("{head}_{{{d}}}") }
}

/// 行が使う大きさの文字（行列族の添字。1 つに決まらなければ None）
fn size_letter(book: &Book, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let mut found: Option<String> = None;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if !book.families.iter().any(|f| f.name == *v && f.sizes.len() == 1) || s.tok(k + 1) != Some(&Tok::Sub) {
            continue;
        }
        let end = s.close(k + 2)?;
        for m in k + 3..end {
            if let Some(Tok::Var(x)) = s.tok(m) {
                if found.as_ref().is_some_and(|f| f != x) {
                    return None;
                }
                found = Some(x.clone());
            }
        }
    }
    let n = found.filter(|n| !book.params.contains_key(n))?;
    // Σ・∃ などが束縛した文字は、大きさではない
    let bound = (0..s.len_tokens()).any(|b| matches!(s.tok(b), Some(Tok::Op(_))) && s.tok(b + 1) == Some(&Tok::LParen) && matches!(s.tok(b + 2), Some(Tok::Var(x)) if *x == n) && matches!(s.tok(b + 3), Some(Tok::Comma | Tok::Semi | Tok::Sym('∈') | Tok::RParen)));
    (!bound).then_some(n)
}

/// n が文字のままの行の答え（この行の形を読まなければ None）
pub(super) fn answer(book: &Book, line: &str) -> Option<Result<Shown, String>> {
    let (mut body, mut least) = (line.to_string(), None);
    // ∀n∈ℕ と、終わりの n≥2
    if let Some(s) = Scan::new(line).filter(|s| matches!(s.tok(0), Some(Tok::Op(o)) if o == "forall")) {
        let end = s.close(1)?;
        if !matches!((s.tok(2), s.tok(3), s.tok(4)), (Some(Tok::Var(_)), Some(Tok::Sym('∈')), Some(Tok::Sym('ℕ' | 'ℤ')))) {
            return None;
        }
        // ∀n∈ℕ, n≥2 ⇒ … の形は読まない
        body = s.from(end + 1).trim().to_string();
        if end != 5 {
            return None;
        }
    }
    let (rest, a) = assumed(&body);
    body = rest;
    let n = size_letter(book, &body)?;
    if let Some((v, k)) = a {
        if v != n {
            return None;
        }
        least = Some(k);
    }
    let own: Vec<String> = book.names_in(&body);
    let least = book.families.iter().filter(|f| own.contains(&f.name)).filter_map(|f| f.least).chain(least).max().unwrap_or(1).max(1);
    let s = Scan::new(&body)?;
    let mut marks = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym(_))));
    let mark = marks.next();
    if marks.next().is_some() || mark.is_some_and(|k| !matches!(s.tok(k), Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')))) {
        return None;
    }
    let read = |t: &str| book.parse(t);
    let reader = Reader::new(book, &n);
    let mut out = match mark {
        None => single(&reader, &read(&body)?, least),
        Some(k) => {
            let (a, b) = (read(&s.chars(0, s.start(k)))?, read(&s.chars(s.end(k), s.len()))?);
            // y=det K_n のような、座標のグラフの行は受け持たない
            if [&a, &b].iter().any(|e| matches!(e, Expr::Var(v) if matches!(v.as_str(), "x" | "y" | "z"))) {
                return None;
            }
            equation(&reader, &a, &b, s.tok(k) == Some(&Tok::Rel(Rel::Eq)), least)
        }
    };
    if let Ok(s) = &mut out {
        s.uses = own;
        if least > 1 {
            s.notes.push(format!("{n} ≧ {least} とします"));
        }
    }
    Some(out)
}

/// 途中で使った行列式の、規則と別扱い
fn explained(r: &Reader, s: &mut Shown, least: i64) {
    let name = |v: &str| letter(v, r.n);
    for (d, m) in r.dets.borrow().iter() {
        s.notes.push(format!("{}: {}", if d.rule.proved() { "規則" } else { "推測" }, rule_text(&d.rule).replace("n = 1", &format!("{} = 1", r.n))));
        // 式が成り立つ大きさより小さい所は、値をじかに
        let early: Vec<String> = (least..d.from).filter_map(|k| Some(format!("{} = {k} \\text{{ のとき }} {}", r.n, closed::latex(&r.tab, &det::small(&r.tab, m, k)?, &name)))).collect();
        if !early.is_empty() {
            s.reasons.push(format!("この式は ${} \\ge {}$ のとき。${}$", r.n, d.from, early.join("$、$")));
        }
        if let Answer::Closed(h) = &d.answer {
            s.reasons.extend(collisions(r, h, m));
        }
    }
    s.guess = r.guess.get();
}

/// 分母が 0 になる文字の重なり（$a=b$ で $\frac{a^{n+1}-b^{n+1}}{a-b}$）では、重ねてから計算し直す
fn collisions(r: &Reader, h: &H, m: &T) -> Vec<String> {
    let tab = &r.tab;
    let name = |v: &str| letter(v, r.n);
    let Some((_, factors)) = tab.factored(&h.f.q) else { return Vec::new() };
    let mut out = Vec::new();
    for (g, _) in factors.into_iter().take(3) {
        for k in g.vars() {
            let Atom::Letter(v) = tab.atom(k) else { continue };
            if tab.is_whole(&v) || g.degree(k) != 1 {
                continue;
            }
            // g = αv+β を v について解く
            let own = F { p: g.clone(), q: tab.int(1).p };
            let Some(low) = tab.put(&own, &v, &tab.int(0)) else { continue };
            let Some(slope) = tab.put(&own, &v, &tab.int(1)).and_then(|x| tab.sub(&x, &low)) else { continue };
            let Some(root) = tab.div(&tab.neg(&low), &slope) else { continue };
            // 答えの式にそのまま入れられるなら、別扱いは要らない
            if tab.put(&h.f, &v, &root).is_some() {
                break;
            }
            let there = m.put(&v, &matrix::to_term(tab, &root));
            if let Some(Det { answer: Answer::Closed(h), rule, .. }) = det::det(tab, &there).filter(|d| d.rule.proved()) {
                let _ = rule;
                out.push(format!("${}={}$ のときは ${}$", name(&v), closed::latex(tab, &root, &name), h.latex(tab, &name)));
            } else {
                out.push(format!("${}={}$ のときは、この式は使えません", name(&v), closed::latex(tab, &root, &name)));
            }
            break;
        }
    }
    out
}

/// 答えの行列式の LaTeX
fn det_latex(r: &Reader, d: &Det) -> String {
    let (tab, n) = (&r.tab, r.n);
    let name = |v: &str| letter(v, n);
    let of = |f: &F| closed::latex(tab, f, &name);
    match &d.answer {
        Answer::Closed(h) => h.latex(tab, &name),
        Answer::Series { product, term } => {
            let head = product.latex(tab, &name);
            format!(r"{head}\cdot\left(1+\sum_{{k=1}}^{{{n}}}{}\right)", of(term))
        }
        Answer::Roots(c) => format!(r"\prod_{{l=0}}^{{{n}-1}}\sum_{{k=0}}^{{{n}-1}}\left({}\right)\omega^{{kl}}", of(c)),
        Answer::Recurrence { a, b, first } => {
            let at = |f: &F| tab.letter(S).and_then(|s| tab.put(f, K, &s)).map_or_else(|| "?".into(), |f| of(&f));
            let factor = |t: String, d: &str| {
                if t == "1" { d.to_string() } else if t == "-1" { format!("-{d}") } else if t.trim_start_matches('-').contains(['+', '-']) && !t.starts_with('\\') { format!(r"\left({t}\right){d}") } else { format!("{t}{d}") }
            };
            let second = factor(at(&tab.neg(b)), &format!("D_{{{n}-2}}"));
            let plus = if second.starts_with('-') { "" } else { "+" };
            format!(r"D_{{{n}}}={}{plus}{second},\quad D_{{0}}=1,\ D_{{1}}={}", factor(at(a), &format!("D_{{{n}-1}}")), of(first))
        }
    }
}

fn single(r: &Reader, e: &Expr, least: i64) -> Result<Shown, String> {
    let v = r.value(e)?;
    let (tab, n) = (&r.tab, r.n);
    let name = |v: &str| letter(v, n);
    let mut s = Shown::default();
    match &v {
        Value::Matrix(m) => {
            s.kind = format!("{n} 次の正方行列（どの {n} でも）");
            match Shape::of(tab, m) {
                Some(shape) => s.latex = format!(r"\left({}\right)_{{i,j=1}}^{{{n}}}", shape.latex(tab, &name)),
                None => s.notes.push("成分の式は、簡単な形にまとまりません".into()),
            }
            // 端だけ違う成分は、計算した形のまま
            s.drawn = Some(picture::Drawn { entry: m.clone(), sizes: vec![None], letters: vec![n.to_string()] });
        }
        Value::Form(h) => {
            s.kind = format!("{n} の式で書けます（どの {n} でも）");
            s.latex = h.latex(tab, &name);
        }
        Value::Det(d, m) => {
            s.kind = match (&d.answer, d.rule.proved()) {
                (_, false) => "推測の式です（証明はありません）".into(),
                (Answer::Closed(h), _) if tab.is_zero(&h.f) => format!("{n} ≧ {} で、いつも 0", d.from.max(least)),
                (Answer::Recurrence { .. }, _) => "漸化式で決まります（閉じた式にはなりません）".into(),
                _ => format!("{n} の式で書けます（どの {n} でも）"),
            };
            s.latex = det_latex(r, d);
            if let Some(size) = (1..=CHECKED).map(|k| Some(number(r.exact(&v, k)?))).collect::<Option<Vec<_>>>() {
                s.notes.push(format!("{n} = 1, 2, … の値: {}, …", size.join(", ")));
            }
            s.drawn = Some(picture::Drawn { entry: m.clone(), sizes: vec![None], letters: vec![n.to_string()] });
        }
        Value::Rank(rank, _) => {
            let full = |t: &str| (format!("階数 {t}"), t.to_string());
            (s.kind, s.latex) = match rank {
                Rank::Full => full(n),
                Rank::Min(k) if least >= *k => full(&k.to_string()),
                Rank::Min(k) => (format!("階数は {n} と {k} の小さいほう"), format!(r"\min({n},{k})")),
                Rank::AtMost(k) => (format!("階数は {k} 以下（ちょうどいくつかは決められません）"), String::new()),
                Rank::Unless => (format!("行列式が 0 でないところでは階数 {n}（0 になるところは決められません）"), String::new()),
            };
            if let Rank::Min(k) | Rank::AtMost(k) = rank {
                s.notes.push(format!("規則: 成分が「i だけの式 × j だけの式」{k} 個の和に分かれる"));
            }
        }
    }
    explained(r, &mut s, least);
    Ok(s)
}

fn equation(r: &Reader, a: &Expr, b: &Expr, equal: bool, least: i64) -> Result<Shown, String> {
    let (a, b) = (r.value(a)?, r.value(b)?);
    let (tab, n) = (&r.tab, r.n);
    let mut s = Shown::default();
    let zero = |v: &Value| matches!(v, Value::Form(h) if tab.is_zero(&h.f));
    // 行列 = 0 は、零行列
    let (a, b) = match (a, b) {
        (Value::Matrix(m), v) if zero(&v) => (Value::Matrix(m), Value::Matrix(num(0))),
        (v, Value::Matrix(m)) if zero(&v) => (Value::Matrix(num(0)), Value::Matrix(m)),
        v => v,
    };
    let mut letters = Vec::new();
    for v in [&a, &b] {
        match v {
            Value::Matrix(m) | Value::Det(_, m) | Value::Rank(_, m) => m.letters(&mut letters),
            Value::Form(h) => letters.extend(tab.letters(&h.f)),
        }
    }
    letters.retain(|v| ![I, J, S, K, P].contains(&v.as_str()));
    let free = if letters.is_empty() { String::new() } else { format!("（{} はどんな値でもよいとして）", letters.iter().map(|v| screen_name(v)).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("・")) };
    // Ok(None): 等しい、Ok(Some(違う所)): 違う、Err(k): k までは等しいが、決められない
    let found: Result<Option<String>, i64> = match (&a, &b) {
        (Value::Matrix(x), Value::Matrix(y)) => match matrix::same(tab, x, y, least) {
            Same::Yes => Ok(None),
            Same::No { n: k, i, j } => {
                let at = Env::new(&[(S, k), (I, i), (J, j)]);
                let values = x.exact(&at).zip(y.exact(&at)).map(|(x, y)| format!("、左 {}、右 {}", number(x), number(y))).unwrap_or_default();
                Ok(Some(format!("{n} = {k} の ({i}, {j}) 成分{values}")))
            }
            Same::Upto(k) => Err(k),
        },
        (Value::Matrix(_), _) | (_, Value::Matrix(_)) => return Err("行列と数は比べられません".into()),
        _ => numbers(r, &a, &b, least),
    };
    match found {
        Ok(None) => {
            s.kind = if equal { format!("成り立つ（真）。どの {n} でも{free}") } else { format!("成り立たない（偽）。どの {n} でも等しい{free}") };
            explained(r, &mut s, least);
            // 真と言えたのは式の形がそろったから。推測の式とそろっても、真とは言わない
            if s.guess {
                s.kind = format!("{n} = 1〜{CHECKED} では成り立ちますが、どの {n} でもとは言えません（決められません）");
            }
            s.reasons.clear();
        }
        // ≠ は「どの n でも違う」と読むので、違う n が 1 つあるだけでは決まらない
        Ok(Some(_)) if !equal => {
            let equal_at = (least..=CHECKED.max(least)).find(|k| {
                let at = Env::new(&[(S, *k)]);
                match (&a, &b) {
                    (Value::Matrix(x), Value::Matrix(y)) => core::entries_mod(x, *k, *k, &at) == core::entries_mod(y, *k, *k, &at),
                    _ => r.residue(&a, &at) == r.residue(&b, &at),
                }
            });
            s.kind = match equal_at {
                Some(k) => format!("成り立たない（偽）。{n} = {k} では等しい"),
                None => format!("{n} = {least}〜{} では違います。どの {n} でもとは言えません（決められません）", CHECKED.max(least)),
            };
        }
        Ok(Some(at)) => s.kind = format!("成り立たない（偽）。{at} で違います{free}"),
        Err(k) => s.kind = format!("{n} = {least}〜{k} では成り立ちますが、どの {n} でもとは言えません（決められません）"),
    }
    Ok(s)
}

/// 数どうしの等式
fn numbers(r: &Reader, a: &Value, b: &Value, least: i64) -> Result<Option<String>, i64> {
    let tab = &r.tab;
    let from = r.dets.borrow().iter().map(|d| d.0.from).max().unwrap_or(1);
    let last = CHECKED.max(from + 1).max(least + 2);
    for k in least..=last {
        for seed in 1..=2 {
            let at = Env { seed, ..Env::new(&[(S, k)]) };
            let (x, y) = (r.residue(a, &at), r.residue(b, &at));
            if x.is_none() || y.is_none() {
                return Err(k - 1);
            }
            if x != y {
                let values = r.exact(a, k).zip(r.exact(b, k)).filter(|(x, y)| x != y).map(|(x, y)| format!("（左 {}、右 {}）", number(x), number(y))).unwrap_or_default();
                return Ok(Some(format!("{} = {k}{values}", r.n)));
            }
        }
    }
    // 小さい n は上で確かめたので、残りは式の形がそろうか
    let rank = |v: &Value, w: &Value| -> Option<bool> {
        let (Value::Rank(rank, _), w) = (v, r.form(w).ok()?) else { return None };
        let want = match rank {
            Rank::Full => tab.letter(S)?,
            Rank::Min(k) if last >= *k => tab.int(*k as i128),
            _ => return None,
        };
        Some(w == H::of(want))
    };
    let recurrence = |v: &Value, w: &Value| -> Option<bool> {
        let Value::Det(d, _) = v else { return None };
        let Answer::Recurrence { a, b, .. } = &d.answer else { return None };
        let w = r.form(w).ok().filter(|h| h.tri.is_empty() && h.fact == 0 && h.sup == 0 && h.prods.is_empty())?.f;
        // 初めの 2 つは上で確かめた。漸化式を満たせば、残りも
        let n = tab.letter(S)?;
        let (a, b) = (tab.put(a, K, &n)?, tab.put(b, K, &n)?);
        let right = tab.sub(&tab.mul(&a, &tab.shift(&w, S, -1)?)?, &tab.mul(&b, &tab.shift(&w, S, -2)?)?)?;
        Some(right == w && least == 1)
    };
    let same = || match (r.form(a), r.form(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    };
    let both = || matches!((a, b), (Value::Det(x, _), Value::Det(y, _)) if x.answer == y.answer);
    let proved = rank(a, b).or_else(|| rank(b, a)).or_else(|| recurrence(a, b)).or_else(|| recurrence(b, a)).unwrap_or(false) || same() || both();
    if proved { Ok(None) } else { Err(last) }
}

/// 番号ごとの値の行 `a_(n)=@det K_(n)`: 閉じた式に替える（替えられなければ、今までどおり 6 次まで）
pub(super) fn sequence(book: &Book, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let end = (s.tok(1) == Some(&Tok::Sub)).then(|| s.close(2)).flatten()?;
    let (Some(Tok::Var(_)), Some(Tok::Var(v)), Some(Tok::Rel(Rel::Eq)), 4) = (s.tok(0), s.tok(3), s.tok(end + 1), end) else { return None };
    let right = s.from(end + 2);
    if size_letter(book, &right).as_ref() != Some(v) {
        return None;
    }
    let r = Reader::new(book, v);
    let e = book.parse(&right)?;
    let value = r.value(&e).ok()?;
    let h = r.form(&value).ok().filter(|_| !r.guess.get())?;
    let write = |t: &T| text(&t.put(S, &var(v)), &Env::new(&[]));
    let whole = write(&as_term(&r.tab, &h)?)?;
    let from = r.dets.borrow().iter().map(|d| d.0.from).max().unwrap_or(1);
    let early: Vec<String> = (1..from).map(|k| {
        let own = r.exact(&value, k)?;
        Some(format!("{},{v}={k}", if own.d == 1 { own.n.to_string() } else { format!("({}/{})", own.n, own.d) }))
    }).collect::<Option<_>>()?;
    let body = if early.is_empty() { whole } else { format!("@cases({};{whole})", early.join(";")) };
    Some(format!("{}{body}", s.until(end + 2)))
}
