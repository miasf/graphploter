//! n が文字のままの行の答え: 式の値と、等式の真偽。文は、使った規則・小さい n の別扱い・文字が重なる場合まで書く。

use fieldnum::matrix_family::{closed, det::Rule, matrix::Shape, CHECKED};

use super::direct::{Cell, Exact, Residue};
use super::read::{assumed, back, size_text, text, Book};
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
    Rank(Rank),
}

/// 式を読む
pub(super) struct Reader<'a> {
    pub book: &'a Book<'a>,
    /// 大きさの文字
    pub n: &'a str,
    /// この行の行列の本当の大きさ $an+b$（[`S`] がこの大きさ）
    pub scale: (i64, i64),
    /// 文字のままのべき $K_n^m$ の m
    power: Option<String>,
    /// 外積の次数の文字（文字のままのとき）
    degree: Option<String>,
    /// 途中で使った、外積の規則の文
    pub rules: RefCell<Vec<String>>,
    pub tab: Table,
    /// 途中で使った行列式の答え（規則・別扱い）
    dets: RefCell<Vec<(Det, T)>>,
    guess: std::cell::Cell<bool>,
    /// 値を入れるスライダー（文字のままでは成り立たない等式を、今の値で見直すとき）
    fixed: Vec<(String, T)>,
    /// 計算した行列の、まとめて書ける形（端の行だけ違う成分も）
    shapes: RefCell<Vec<(T, Shape)>>,
    /// 途中で使った式の全部が成り立つ大きさ（これより小さい n は [`super::direct`] で確かめる）
    valid: std::cell::Cell<i64>,
}

const LETTERED: &str = "文字のままのべき K^m は、K^m = 式 の形の等式なら、m についての帰納法で確かめます（値の式は出せません）";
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

/// 大きさを $cn+d$ にした式
pub(super) fn moved(tab: &Table, h: &H, c: i64, d: i64) -> Option<H> {
    let t = as_term(tab, h)?;
    closed::read(tab, &t.put(S, &T::Add(vec![T::Mul(vec![num(c as i128), var(S)]), num(d as i128)])))
}

impl<'a> Reader<'a> {
    pub fn new(book: &'a Book<'a>, n: &'a str, exprs: &[&Expr]) -> Reader<'a> {
        let (scale, power) = (scale_in(book, n, exprs), power_in(book, n, exprs));
        Reader { book, n, scale, power, degree: None, rules: RefCell::default(), tab: book.table(), dets: RefCell::default(), guess: std::cell::Cell::new(false), fixed: Vec::new(), shapes: RefCell::default(), valid: std::cell::Cell::new(1) }
    }

    /// 次数の文字を決めた読み方
    pub fn with_degree(self, k: &str) -> Reader<'a> {
        Reader { degree: Some(k.into()), ..self }
    }

    pub fn rule(&self, text: String) {
        let mut all = self.rules.borrow_mut();
        if !all.contains(&text) {
            all.push(text);
        }
    }

    pub fn needs(&self, from: i64) {
        self.valid.set(self.valid.get().max(from));
    }

    /// 大きさの文字の値 k のときの、本当の大きさ
    pub fn size(&self, k: i64) -> i64 {
        self.scale.0 * k + self.scale.1
    }

    /// 本当の大きさが s 以上になる、大きさの文字の値
    fn least_for(&self, s: i64) -> i64 {
        (s - self.scale.1 + self.scale.0 - 1).div_euclid(self.scale.0)
    }

    pub fn scale_of(&self, name: &str) -> (i64, i64) {
        self.book.family(name).map_or((1, 0), |f| f.scale[0])
    }

    /// 添字の式の、大きさ（文字 n の 1 次式。行列族なら、その本当の大きさ）
    fn size_at(&self, name: &str, index: &Expr) -> Option<(i64, i64)> {
        let (p, q) = linear(self.book, self.n, index)?;
        let (a, b) = if self.book.family(name).is_some() { self.scale_of(name) } else { (1, 0) };
        Some((a * p, a * q + b))
    }

    /// 大きさの文字と、べきの文字の付け替え
    fn letters(&self, v: &str) -> Option<T> {
        if v == self.n { Some(back(S, self.scale)) } else if self.power.as_deref() == Some(v) { Some(var(M)) } else if self.degree.as_deref() == Some(v) { Some(var(core::wedge::W)) } else { None }
    }

    /// 答えの文字の LaTeX
    fn shown(&self, v: &str) -> String {
        match v {
            S if self.scale != (1, 0) => format!("({})", size_text(self.n, self.scale).replace('−', "-")),
            M => self.power.clone().unwrap_or_else(|| "m".into()),
            v => letter(v, self.n),
        }
    }

    /// 本当の大きさの式を、大きさの文字 n の式に直した LaTeX
    fn latex(&self, h: &H) -> String {
        if self.scale != (1, 0) {
            let (a, b) = self.scale;
            let size = T::Add(vec![T::Mul(vec![num(a as i128), var(S)]), num(b as i128)]);
            if let Some(h) = as_term(&self.tab, h).and_then(|t| closed::read(&self.tab, &t.put(S, &size))) {
                return h.latex(&self.tab, &|v| if v == M { self.shown(v) } else { letter(v, self.n) });
            }
        }
        h.latex(&self.tab, &|v| self.shown(v))
    }

    /// 行列族の成分の式
    pub fn entry_of(&self, name: &str) -> Option<T> {
        self.book.family(name).filter(|f| f.sizes.len() == 1).map(|f| self.filled(&f.entry))
    }

    /// 行列の入らない式
    pub fn scalar_term(&self, e: &Expr) -> Option<T> {
        self.book.term(e, &|v: &str| self.letters(v)).map(|t| self.filled(&t))
    }

    /// 計算した行列の成分の式（形も覚える）
    fn kept(&self, s: Shape) -> T {
        self.needs(s.from);
        let t = s.entry(&self.tab);
        self.shapes.borrow_mut().push((t.clone(), s));
        t
    }

    fn shape(&self, m: &T) -> Option<Shape> {
        self.shapes.borrow().iter().find(|x| x.0 == *m).map(|x| x.1.clone()).or_else(|| Shape::of(&self.tab, m))
    }

    /// 文字にスライダーの値を入れて読む
    fn at_values(book: &'a Book<'a>, n: &'a str, exprs: &[&Expr]) -> Reader<'a> {
        let value = |x: &num_complex::Complex64| Rat::decimal(&format!("{}", x.re)).filter(|_| x.im == 0.0).map(|r| T::Num(r.n, r.d));
        Reader { fixed: book.params.iter().filter_map(|(v, x)| Some((v.clone(), value(x)?))).collect(), ..Reader::new(book, n, exprs) }
    }

    fn filled(&self, t: &T) -> T {
        let t = self.power.as_ref().map_or_else(|| t.clone(), |p| t.put(p, &var(M)));
        self.fixed.iter().fold(t, |t, (v, x)| t.put(v, x))
    }

    fn scalar(&self, e: &Expr) -> Result<Value, String> {
        let t = self.scalar_term(e).ok_or("この式は、n が文字のままでは読めません")?;
        closed::read(&self.tab, &t).map(Value::Form).ok_or_else(|| "この式は、n が文字のままでは比べられません".into())
    }

    /// 行列（か、行列から作った値）が入る式か
    pub fn holds_matrix(&self, e: &Expr) -> bool {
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
    pub fn named(&self, e: &Expr) -> Option<T> {
        let free = |v: &str| !self.book.params.contains_key(v) && self.book.family(v).is_none();
        if matches!(e, Expr::Index { name, .. } if super::wedge::mark(name).is_some()) {
            return None;
        }
        match e {
            Expr::Index { name, index } if self.size_at(name, index) == Some(self.scale) => match self.book.family(name).filter(|f| f.sizes.len() == 1) {
                Some(f) => Some(self.filled(&f.entry)),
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
        if let Expr::Index { name, index } = e {
            if matches!(name.as_str(), "I" | "O") && !self.book.params.contains_key(name) && self.book.family(name).is_none() && self.size_at(name, index).is_some() {
                return Err(format!("{name} の大きさが、この行のほかの行列の大きさ {} と違います", size_text(self.n, self.scale)));
            }
        }
        if !self.holds_matrix(e) {
            return self.scalar(e);
        }
        let tab = &self.tab;
        let lost = || NO_FORM.to_string();
        if let Expr::Index { name, index } = e {
            if let Some(v) = self.wedge(name, index) {
                return v;
            }
        }
        match e {
            Expr::Index { name, .. } => Err(format!("{0} の大きさが、この行のほかの行列の大きさ {1} と違います（det の中なら {0}_{{{2}+1}} のようにずらせます）", pretty_name(self.book.family(name).map_or(name.as_str(), |f| &f.name)), size_text(self.n, self.scale), self.n)),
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
                // 三角行列（対角も 0）の、大きさ以上のべきは 0
                if let (Value::Matrix(m), Some(k)) = (&a, self.scalar_term(b)) {
                    let gap = closed::read(tab, &T::Add(vec![k, T::Mul(vec![num(-1), var(S)])])).and_then(|h| tab.number(&h.f).filter(|_| h == H::of(h.f.clone())));
                    if gap.is_some_and(|(p, _)| p >= 0) && matrix::nilpotent(tab, m) {
                        return Ok(Value::Matrix(num(0)));
                    }
                }
                let k = self.book.term(b, &|_| None).and_then(|t| t.exact(&Env::new(&[]))).filter(|r| r.d == 1 && r.n.abs() <= 12);
                let Some(k) = k.map(|k| k.n) else {
                    // 数の K^m（行列のべきは、等式の行で帰納法で確かめる）
                    let (Value::Form(_) | Value::Det(..), Some(e)) = (&a, self.scalar_term(b)) else { return Err(LETTERED.into()) };
                    let own = self.form(&a)?;
                    // 0^m（m ≥ 1）
                    if tab.is_zero(&own.f) && e == var(M) {
                        return Ok(Value::Form(own));
                    }
                    let t = as_term(tab, &own).ok_or_else(lost)?;
                    return closed::read(tab, &T::Pow(Box::new(t), Box::new(e))).map(Value::Form).ok_or_else(lost);
                };
                let Value::Matrix(m) = a else {
                    let t = as_term(tab, &self.form(&a)?).ok_or_else(lost)?;
                    return closed::read(tab, &T::Pow(Box::new(t), Box::new(num(k)))).map(Value::Form).ok_or_else(lost);
                };
                let m = if k < 0 { self.kept(matrix::inverse(tab, &m).ok_or_else(|| self.no_inverse(&m))?) } else { m };
                let mut out = identity();
                for t in 0..k.abs() {
                    out = if t == 0 { m.clone() } else { self.kept(matrix::product(tab, &out, &m).ok_or_else(lost)?) };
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
                        // この行の大きさ an+b に対して、cn+e 次（c は a の倍数）
                        let (a, b) = self.scale;
                        let at = self.size_at(name, index).filter(|l| *l != self.scale && l.0 % a == 0 && super::wedge::mark(name).is_none());
                        if let (Some((c, e)), Some(f)) = (at, self.book.family(name).filter(|f| f.sizes.len() == 1)) {
                            let by = c / a;
                            let shift = e - b * by;
                            let h = self.form(&self.det(&self.filled(&f.entry))?)?;
                            self.needs((self.valid.get() - shift + by - 1).div_euclid(by));
                            return moved(tab, &h, by, shift).map(Value::Form).ok_or_else(lost);
                        }
                    }
                    // det(K^m) = (det K)^m
                    if let (Expr::Bin(BinOp::Pow, x, m), Some(p)) = (a, &self.power) {
                        if matches!(&**m, Expr::Var(v) if v == p) {
                            return self.value(&Expr::Bin(BinOp::Pow, Box::new(Expr::Op { op: "det".into(), args: vec![(**x).clone()] }), m.clone()));
                        }
                    }
                    match self.value(a)? {
                        Value::Matrix(m) => self.det(&m),
                        _ => Err("det は、行列に書いてください".into()),
                    }
                }
                ("tr", [a]) => match self.value(a)? {
                    Value::Matrix(m) => self.shape(&m).and_then(|s| s.trace(tab)).or_else(|| matrix::trace(tab, &m)).map(|f| Value::Form(H::of(f))).ok_or_else(lost),
                    _ => Err("tr は、行列に書いてください".into()),
                },
                ("rank", [a]) => match self.value(a)? {
                    Value::Matrix(m) => {
                        let d = det::det(tab, &m);
                        matrix::rank(tab, &m, d.as_ref()).map(|r| Value::Rank(r)).ok_or_else(lost)
                    }
                    _ => Err("rank は、行列に書いてください".into()),
                },
                // 成分 (K_n^2)_{2,3}
                ("submat", [a, i, j]) => {
                    let Value::Matrix(m) = self.value(a)? else { return Err("成分は、行列に付けてください".into()) };
                    let at = |e: &Expr| self.book.term(e, &|v: &str| self.letters(v)).ok_or_else(lost);
                    let t = m.put(J, &var("#t")).put(I, &at(i)?).put("#t", &at(j)?);
                    closed::read(tab, &t).map(Value::Form).ok_or_else(|| "この番号の成分は、n が文字のままでは決まりません".into())
                }
                _ => Err(format!("{op} は、n が文字のままの行列では使えません")),
            },
            _ => Err("この式は、n が文字のままの行列では読めません".into()),
        }
    }

    /// 式が、行列族 `name` を使うか
    fn mentions(&self, e: &Expr, name: &str) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if matches!(x, Expr::Index { name: v, .. } if self.book.family(v).is_some_and(|f| f.name == name)) {
                found.set(true);
            }
            None
        });
        found.get()
    }

    fn no_inverse(&self, m: &T) -> String {
        match det::det(&self.tab, m).map(|d| d.answer) {
            Some(Answer::Closed(h)) if self.tab.is_zero(&h.f) => "行列式が 0 なので、逆行列はありません".into(),
            _ => NO_FORM.into(),
        }
    }

    pub fn det(&self, m: &T) -> Result<Value, String> {
        let d = det::det(&self.tab, m).ok_or(NO_FORM)?;
        if !d.rule.proved() {
            self.guess.set(true);
        }
        self.needs(d.from);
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
            Value::Rank(Rank::Full) => self.tab.letter(S).map(H::of).ok_or_else(|| NO_FORM.into()),
            Value::Rank(..) => Err("この階数は、n の式の中では使えません".into()),
        }
    }

    fn product(&self, a: Value, b: Value) -> Result<Value, String> {
        let tab = &self.tab;
        let lost = || NO_FORM.to_string();
        match (a, b) {
            (Value::Matrix(a), Value::Matrix(b)) => matrix::product(tab, &a, &b).map(|s| Value::Matrix(self.kept(s))).ok_or_else(lost),
            (Value::Matrix(m), k) | (k, Value::Matrix(m)) => {
                let k = as_term(tab, &self.form(&k)?).ok_or_else(lost)?;
                Ok(Value::Matrix(T::Mul(vec![k, m])))
            }
            (a, b) => self.form(&a)?.mul(tab, &self.form(&b)?).map(Value::Form).ok_or_else(lost),
        }
    }

    /// 大きさ n の正確な値（文字のある式・行列なら None）
    fn exact(&self, e: &Expr, n: i64) -> Option<Rat> {
        match self.direct(&Exact(Env::new(&[(S, self.size(n))])), e)? {
            Cell::S(v) => Some(v),
            Cell::M(_) => None,
        }
    }
}

pub(super) fn number(r: Rat) -> String {
    let t = if r.d == 1 { r.n.to_string() } else { format!("{}/{}", r.n, r.d) };
    t.replace('-', "−")
}

/// 使った規則の文
fn rule_text(r: &Rule) -> String {
    match r {
        Rule::Triangular => "三角行列なので、対角の成分の積".into(),
        Rule::Separable(0) => "成分がすべて 0".into(),
        Rule::Separable(s) => format!("成分が「i だけの式 × j だけの式」{s} 個の和なので、階数は {s} 以下。{} 次からは行が 1 次従属で、行列式は 0", s + 1),
        Rule::Lemma(_) => "対角行列に階数の小さい行列を足した形（行列式の補題 det(D+UVᵀ) = det D·det(I+VᵀD⁻¹U)）".into(),
        Rule::Step => "終わりの行から 1 つ前の行の倍を引き、列も同じにすると、1 つ小さい大きさの行列式に戻る".into(),
        Rule::Tridiagonal => "三重対角なので、D_n = a_n D_(n−1) − b_n D_(n−2) と、1 つずつ小さい大きさに戻る".into(),
        Rule::Induction => "掃き出しの k 段目の式を立てて、k から k+1 へ進むことを確かめた（数学的帰納法）".into(),
        Rule::Vandermonde => "ヴァンデルモンドの行列式".into(),
        Rule::Polynomial => "列が 0, 1, 2, … 次式なので、列どうしの足し引きでヴァンデルモンドの行列式になる".into(),
        Rule::Cauchy => "コーシーの行列式".into(),
        Rule::Smith => "最大公約数の行列（スミスの定理）。約数の行列 E で A = E D Eᵀ と分かれる".into(),
        Rule::Band(k) => format!("帯の 1 本ずつが同じ数なので、行を 1 つずつ足すときの様子が {k} 通りしかなく、行列式は {k} 次以下の係数の一定な漸化式を満たす"),
        Rule::Edges(s, l) => format!("端の {l} 本の行・列を除くと、成分が「i だけの式 × j だけの式」{s} 個の和なので、階数は {} 以下。{} 次からは行列式は 0", s + l, s + l + 1),
        Rule::Corner => "角の成分だけ違う三重対角。D_n = a_n D_(n−1) − b_n D_(n−2) の、初めか終わりの 1 段だけを替える".into(),
        Rule::Arrow => "1 行目と 1 列目（か、終わりの行と列）のほかは対角行列なので、ほかの行の倍を引いて三角にする".into(),
        Rule::Circulant => "巡回行列。1 の n 乗根 ω = e^(2πi/n) ごとの固有値の積".into(),
        Rule::Flipped(r) => format!("列を逆の順に並べ替えて（符号は (−1)^(n(n−1)/2)）: {}", rule_text(r)),
        Rule::Guess(k) => format!("n = 1〜{k} の値に合う式を当てただけです。どの n でも正しいとは確かめていません"),
    }
}

/// 文字の LaTeX
pub(super) fn letter(v: &str, n: &str) -> String {
    if v == S {
        return n.into();
    }
    let digits = v.len() - v.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (h, d) = v.split_at(v.len() - digits);
    let head = if h.chars().count() > 1 { format!("\\{h}") } else { h.to_string() };
    if d.is_empty() || h.is_empty() { head } else { format!("{head}_{{{d}}}") }
}

/// 行が使う大きさの文字（行列族の添字。1 つに決まらなければ None）
///
/// `free` なら、同じ名前のスライダーがあってもよい（数列の行の番号）
fn size_letter(book: &Book, line: &str, free: bool) -> Option<String> {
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
    let n = found.filter(|n| free || !book.params.contains_key(n))?;
    // Σ・∃ などが束縛した文字は、大きさではない
    let bound = (0..s.len_tokens()).any(|b| matches!(s.tok(b), Some(Tok::Op(_))) && s.tok(b + 1) == Some(&Tok::LParen) && matches!(s.tok(b + 2), Some(Tok::Var(x)) if *x == n) && matches!(s.tok(b + 3), Some(Tok::Comma | Tok::Semi | Tok::Sym('∈') | Tok::RParen)));
    (!bound).then_some(n)
}

/// 添字の式が $pn+q$ なら (p, q)
fn linear(book: &Book, n: &str, e: &Expr) -> Option<(i64, i64)> {
    let t = book.term(e, &|_| None)?;
    let at = |k: i64| t.exact(&Env::new(&[(n, k)])).filter(|r| r.d == 1).map(|r| r.n as i64);
    let (a, b) = (at(2)? - at(1)?, 2 * at(1)? - at(2)?);
    (a >= 1 && (1..=4).all(|k| at(k) == Some(a * k + b))).then_some((a, b))
}

/// 行の行列の大きさ: n 次のものがあれば n、無ければ、初めに出てきた行列の大きさ
fn scale_in(book: &Book, n: &str, exprs: &[&Expr]) -> (i64, i64) {
    let found = RefCell::new(Vec::new());
    let marked = std::cell::Cell::new(false);
    for e in exprs {
        e.rewrite(&|x| {
            if let Expr::Index { name, index } = x {
                marked.set(marked.get() || super::wedge::mark(name).is_some());
                if let (Some(f), Some((p, q))) = (book.family(name).filter(|f| f.sizes.len() == 1), linear(book, n, index)) {
                    found.borrow_mut().push((f.scale[0].0 * p, f.scale[0].0 * q + f.scale[0].1));
                }
            }
            None
        });
    }
    let found = found.into_inner();
    // 外積の印（Pf・tr Λ^k）のある行は、n をそのまま文字に
    if marked.get() || found.contains(&(1, 0)) { (1, 0) } else { found.first().copied().unwrap_or((1, 0)) }
}

/// べきの文字 m: 行列の入った底の肩の、決めていない 1 文字
fn power_in(book: &Book, n: &str, exprs: &[&Expr]) -> Option<String> {
    let found = RefCell::new(None);
    for e in exprs {
        e.rewrite(&|x| {
            if let Expr::Bin(BinOp::Pow, a, k) = x {
                let matrix = std::cell::Cell::new(false);
                a.rewrite(&|y| {
                    matrix.set(matrix.get() || matches!(y, Expr::Index { name, .. } if book.family(name).is_some()));
                    None
                });
                if let (true, Expr::Var(m)) = (matrix.get(), &**k) {
                    if m != n && !matches!(m.as_str(), "T" | "I" | "O") && !book.params.contains_key(m) {
                        found.replace(Some(m.clone()));
                    }
                }
            }
            None
        });
    }
    found.into_inner()
}

/// n が文字のままの行の答え（この行の形を読まなければ None）
pub(super) fn answer(book: &Book, line: &str) -> Option<Result<Shown, String>> {
    let (mut body, mut least) = (line.to_string(), None);
    // ∀n∈ℕ と、終わりの n≥2
    if let Some(s) = Scan::new(line).filter(|s| matches!(s.tok(0), Some(Tok::Op(o)) if o == "forall")) {
        let end = s.close(1)?;
        // ∀n∈ℕ か、∀n≥2（`n∈ℤ∩[2,∞)`）
        let range = s.chars(s.start(4), s.start(end)).replace(' ', "");
        let first = if range == "ℕ" { 1 } else { range.strip_prefix("ℤ∩[")?.strip_suffix(",∞)")?.parse::<i64>().ok()? };
        if s.tok(3) != Some(&Tok::Sym('∈')) {
            return None;
        }
        least = Some(first);
        body = s.from(end + 1).trim().to_string();
    }
    let (rest, a) = assumed(&body);
    body = rest;
    let n = size_letter(book, &body, false)?;
    if book.leftover(&body) {
        return Some(Err("n が文字のままの Λ^k K_n は、トレース tr Λ^k K_n だけ計算できます。行列として並べるには、n を数かスライダーにしてください".into()));
    }
    if let Some((v, k)) = a {
        if v != n {
            return None;
        }
        least = Some(least.map_or(k, |l: i64| l.max(k)));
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
    // 外積の次数 k も文字のままの行
    let parts: Vec<Expr> = match mark {
        None => vec![read(&body)?],
        Some(k) => vec![read(&s.chars(0, s.start(k)))?, read(&s.chars(s.end(k), s.len()))?],
    };
    let reader = Reader::new(book, &n, &parts.iter().collect::<Vec<_>>());
    if let Some(k) = parts.iter().find_map(|e| reader.degree_letter(e)) {
        let reader = reader.with_degree(&k);
        let other = parts.get(1).map(|e| (e, mark.is_some_and(|k| s.tok(k) == Some(&Tok::Rel(Rel::Eq)))));
        return Some(super::wedge::answer(&reader, &k, &parts[0], other, least).map(|s| Shown { uses: own, ..s }));
    }
    let mut out = match mark {
        None => {
            let e = read(&body)?;
            single(&Reader::new(book, &n, &[&e]), &e, least)
        }
        Some(k) => {
            let (a, b) = (read(&s.chars(0, s.start(k)))?, read(&s.chars(s.end(k), s.len()))?);
            // y=det K_n のような、座標のグラフの行は受け持たない
            if [&a, &b].iter().any(|e| matches!(e, Expr::Var(v) if matches!(v.as_str(), "x" | "y" | "z"))) {
                return None;
            }
            let equal = s.tok(k) == Some(&Tok::Rel(Rel::Eq));
            let first = equation(&Reader::new(book, &n, &[&a, &b]), &a, &b, equal, least);
            // 文字のままでは言えないとき: スライダーの文字は、今の値で
            let sliders: Vec<String> = own.iter().filter(|v| book.params.contains_key(*v)).cloned().collect();
            if sliders.is_empty() || first.as_ref().is_ok_and(|s| s.kind.contains("（真）")) {
                first
            } else {
                equation(&Reader::at_values(book, &n, &[&a, &b]), &a, &b, equal, least).map(|mut s| {
                    let shown = sliders.iter().map(|v| format!("{} = {}", screen_name(v), crate::equation::format_number(book.params[v].re))).collect::<Vec<_>>();
                    s.notes.insert(0, format!("{} として調べました", shown.join("、")));
                    s
                }).or(first)
            }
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
    let name = |v: &str| r.shown(v);
    s.notes.extend(r.rules.borrow().iter().map(|t| format!("規則: {t}")));
    for (d, m) in r.dets.borrow().iter() {
        s.notes.push(format!("{}: {}", if d.rule.proved() { "規則" } else { "推測" }, rule_text(&d.rule).replace("n = 1", &format!("{} = 1", r.n))));
        // 式が成り立つ大きさより小さい所は、値をじかに
        let from = r.least_for(d.from);
        let early: Vec<String> = (least..from).filter_map(|k| Some(format!("{} = {k} \\text{{ のとき }} {}", r.n, closed::latex(&r.tab, &det::small(&r.tab, m, r.size(k))?, &name)))).collect();
        if !early.is_empty() {
            s.reasons.push(format!("この式は ${} \\ge {}$ のとき。${}$", r.n, from, early.join("$、$")));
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
    let name = |v: &str| r.shown(v);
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
                out.push(format!("${}={}$ のときは ${}$", name(&v), closed::latex(tab, &root, &name), r.latex(&h)));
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
    // 大きさが n+1 などの行列の漸化式は、k 次の行列式 D_k で書く
    let (tab, n) = (&r.tab, if r.scale == (1, 0) { r.n } else { "k" });
    let name = |v: &str| letter(v, n);
    let of = |f: &F| closed::latex(tab, f, &name);
    match &d.answer {
        Answer::Closed(h) => r.latex(h),
        Answer::Linear { c, first } => {
            let mut out = String::new();
            for (j, c) in c.iter().enumerate().filter(|x| !tab.is_zero(x.1)) {
                let t = of(c);
                let t = if t == "1" { String::new() } else if t == "-1" { "-".into() } else if t.trim_start_matches('-').contains(['+', '-']) { format!(r"\left({t}\right)") } else { t };
                out += &format!("{}{t}D_{{{n}-{}}}", if out.is_empty() || t.starts_with('-') { "" } else { "+" }, j + 1);
            }
            let first: Vec<String> = first.iter().enumerate().map(|(k, f)| format!("D_{{{k}}}={}", of(f))).collect();
            format!(r"D_{{{n}}}={},\quad {}", if out.is_empty() { "0" } else { &out }, first.join(r",\ "))
        }
        Answer::Series { product, term } => {
            let head = product.latex(tab, &name);
            format!(r"{head}\cdot\left(1+\sum_{{k=1}}^{{{n}}}{}\right)", of(term))
        }
        Answer::Roots(c) => format!(r"\prod_{{l=0}}^{{{n}-1}}\sum_{{k=0}}^{{{n}-1}}{}\omega^{{kl}}", Some(of(c)).map(|t| if t.contains(['+', '-']) { format!(r"\left({t}\right)") } else { t }).unwrap_or_default()),
        Answer::Recurrence { a, b, first } => {
            let at = |f: &F| tab.letter(S).and_then(|s| tab.put(f, K, &s)).map_or_else(|| "?".into(), |f| of(&f));
            let factor = |t: String, d: &str| {
                if t == "1" { d.to_string() } else if t == "-1" { format!("-{d}") } else if t.trim_start_matches('-').contains(['+', '-']) && !t.trim_start_matches('-').starts_with(r"\frac") { format!(r"\left({t}\right){d}") } else { format!("{t}{d}") }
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
    let name = |v: &str| r.shown(v);
    let size = size_text(n, r.scale);
    let mut s = Shown::default();
    match &v {
        Value::Matrix(m) => {
            s.kind = format!("{size} 次の正方行列（どの {n} でも）");
            match r.shape(m) {
                Some(shape) => {
                    if r.least_for(shape.from) > least {
                        s.notes.push(format!("{n} ≧ {} のときの式です", r.least_for(shape.from)));
                    }
                    s.latex = format!(r"\left({}\right)_{{i,j=1}}^{{{}}}", shape.latex(tab, &name), size.replace('−', "-"));
                }
                None => s.notes.push("成分の式は、簡単な形にまとまりません".into()),
            }
            s.drawn = Some(picture::Drawn { entry: m.clone(), sizes: vec![None], letters: vec![if r.scale == (1, 0) { n.to_string() } else { size.replace('−', "-") }], from: r.valid.get() });
        }
        Value::Form(h) => {
            s.kind = format!("{n} の式で書けます（どの {n} でも）");
            s.latex = r.latex(h);
            // 小さい n で合わなければ、そこの値を書く
            let wrong: Vec<i64> = (least..=r.least_for(r.valid.get()).max(CHECKED)).filter(|k| {
                let at = Env::new(&[(S, r.size(*k))]);
                matches!((r.direct(&Residue(at.clone()), e), h.residue(tab, &at)), (Some(Cell::S(x)), y) if y != Some(x))
            }).collect();
            if let Some(last) = wrong.last() {
                if tab.is_zero(&h.f) {
                    s.kind = format!("{n} ≧ {} で、いつも 0", last + 1);
                }
                let early: Vec<String> = wrong.iter().filter_map(|k| Some(format!("${n}={k}$ のときは ${}$", number(r.exact(e, *k)?).replace('−', "-")))).collect();
                s.reasons.push(format!(r"この式は ${n}\ge {}$ のとき。{}", last + 1, early.join("、")));
            }
        }
        Value::Det(d, _) => {
            s.kind = match (&d.answer, d.rule.proved()) {
                (_, false) => "推測の式です（証明はありません）".into(),
                (Answer::Closed(h), _) if tab.is_zero(&h.f) => format!("{n} ≧ {} で、いつも 0", r.least_for(d.from).max(least)),
                (Answer::Linear { .. }, _) => "漸化式で決まります（閉じた式は見つかっていません）".into(),
                (Answer::Recurrence { .. }, _) => "漸化式で決まります（閉じた式にはなりません）".into(),
                _ => format!("{n} の式で書けます（どの {n} でも）"),
            };
            s.latex = det_latex(r, d);
            if let Some(size) = (1..=CHECKED).map(|k| Some(number(r.exact(e, k)?))).collect::<Option<Vec<_>>>() {
                s.notes.push(format!("{n} = 1, 2, … の値: {}, …", size.join(", ")));
            }
        }
        Value::Rank(rank) => {
            let full = |t: &str| (format!("階数 {t}"), t.to_string());
            (s.kind, s.latex) = match rank {
                Rank::Full => full(&size),
                Rank::Min(k) if r.size(least) >= *k => full(&k.to_string()),
                Rank::Min(k) => (format!("階数は {size} と {k} の小さいほう"), format!(r"\min({size},{k})")),
                Rank::From(k, from) if r.size(least) >= *from => full(&k.to_string()),
                Rank::From(k, from) => {
                    let early: Vec<String> = (least..r.least_for(*from)).filter_map(|k| Some(format!("{n} = {k} のとき {}", number(r.exact(e, k)?)))).collect();
                    (format!("階数は {n} ≧ {} で {k}（{}）", r.least_for(*from), early.join("、")), k.to_string())
                }
                Rank::AtMost(k) => (format!("階数は {k} 以下（ちょうどいくつかは決められません）"), String::new()),
                Rank::Unless => (format!("行列式が 0 でないところでは階数 {size}（0 になるところは決められません）"), String::new()),
            };
            if let Rank::Min(k) | Rank::AtMost(k) | Rank::From(k, _) = rank {
                s.notes.push(format!("規則: 成分が「i だけの式 × j だけの式」{k} 個の和に分かれる"));
            }
        }
    }
    if r.scale != (1, 0) && s.latex.starts_with("D_") {
        s.notes.push(format!("D_k は、k 次の行列式です（この行の行列は {size} 次）"));
    }
    explained(r, &mut s, least);
    Ok(s)
}

/// 大きさ n で比べた結果
enum Compared {
    Same,
    /// 違う所と値
    Differs(String),
    /// 値が無い（逆行列の無い大きさなど）
    Lost,
}

/// 両辺を、式を使わずに、大きさ n で比べる
fn compared(r: &Reader, a: &Expr, b: &Expr, k: i64, m: i64) -> Compared {
    let n = r.n;
    let at_power = r.power.as_ref().map_or(String::new(), |p| format!("、{p} = {m}"));
    let whole = |c: Cell<u64>, size: usize| match c {
        // 行列 = 0 は、零行列
        Cell::S(0) => vec![vec![0; size]; size],
        Cell::S(v) => vec![vec![v]],
        Cell::M(m) => m,
    };
    for seed in 1..=2 {
        let at = Residue(Env { seed, ..Env::new(&[(S, r.size(k)), (M, m)]) });
        let (Some(x), Some(y)) = (r.direct(&at, a), r.direct(&at, b)) else { return Compared::Lost };
        if x == y {
            continue;
        }
        let exact = |e: &Expr| r.direct(&Exact(Env::new(&[(S, r.size(k)), (M, m)])), e);
        let shown = |x: Rat, y: Rat| format!("（左 {}、右 {}）", number(x), number(y));
        if let (Cell::S(_), Cell::S(_)) = (&x, &y) {
            let values = match (exact(a), exact(b)) {
                (Some(Cell::S(x)), Some(Cell::S(y))) => shown(x, y),
                _ => String::new(),
            };
            return Compared::Differs(format!("{n} = {k}{at_power}{values}"));
        }
        let (x, y) = (whole(x, r.size(k) as usize), whole(y, r.size(k) as usize));
        let Some((i, j)) = (0..x.len()).flat_map(|i| (0..x.len()).map(move |j| (i, j))).find(|(i, j)| y.get(*i).and_then(|r| r.get(*j)) != Some(&x[*i][*j])) else { continue };
        let entry = |e: &Expr| match exact(e)? {
            Cell::S(v) => Some(v),
            Cell::M(m) => m.get(i)?.get(j).copied(),
        };
        let values = entry(a).zip(entry(b)).map(|(x, y)| shown(x, y)).unwrap_or_default();
        return Compared::Differs(format!("{n} = {k}{at_power} の ({}, {}) 成分{values}", i + 1, j + 1));
    }
    Compared::Same
}

fn equation(r: &Reader, a: &Expr, b: &Expr, equal: bool, least: i64) -> Result<Shown, String> {
    let n = r.n;
    let mut s = Shown::default();
    let mut letters = Vec::new();
    for e in [a, b] {
        e.collect_vars(&mut letters);
    }
    for f in r.book.families.iter().filter(|f| r.mentions(a, &f.name) || r.mentions(b, &f.name)) {
        r.filled(&f.entry).letters(&mut letters);
    }
    letters.retain(|v| ![I, J, S, K, P, M, "pi", "e", "T", "I", "O", n].contains(&v.as_str()) && r.power.as_deref() != Some(v) && !r.fixed.iter().any(|x| x.0 == *v));
    let free = if letters.is_empty() { String::new() } else { format!("（{} はどんな値でもよいとして）", letters.iter().map(|v| screen_name(v)).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("・")) };
    // 式の値（閉じた形にならなければ誤り）。小さい n の確かめは、式と別の道 [`compared`] で
    let values = (r.value(a), r.value(b));
    let valid = r.least_for(r.valid.get());
    let last = CHECKED.max(valid + 1).max(least + 2).min(40);
    // 文字のべき K^m = 式 は、m = 1〜4 を試し、m についての帰納法で
    let powers = if r.power.is_some() { 1..=4 } else { 1..=1 };
    let mut same = 0;
    let mut differs = None;
    for k in least..=last {
        let found = powers.clone().map(|m| compared(r, a, b, k, m)).find(|c| !matches!(c, Compared::Same)).unwrap_or(Compared::Same);
        match found {
            Compared::Same => same = k,
            Compared::Differs(at) if differs.is_none() => differs = Some(at),
            Compared::Differs(_) => {}
            Compared::Lost if k == least && differs.is_none() => {
                return Err(values.0.err().or(values.1.err()).unwrap_or_else(|| format!("{n} = {k} のときの値がありません")));
            }
            Compared::Lost => break,
        }
    }
    let tried = r.power.as_ref().map_or(String::new(), |p| format!("、{p} = 1〜4"));
    let each = r.power.as_ref().map_or(format!("どの {n} でも"), |p| format!("どの {n} と {p}（1 以上の整数）でも"));
    let upto = |s: &mut Shown| s.kind = format!("{n} = {least}〜{last}{tried} では成り立ちますが、どの {n} でもとは言えません（決められません）");
    match (differs, equal) {
        // ≠ は「どの n でも違う」と読む
        (Some(_), false) => {
            s.kind = if same >= least {
                format!("成り立たない（偽）。{n} = {same} では等しい")
            } else if never_zero(r, &values) {
                explained(r, &mut s, least);
                s.reasons.clear();
                format!("成り立つ（真）。どの {n} でも 0 になりません")
            } else {
                format!("{n} = {least}〜{last} では違います。どの {n} でもとは言えません（決められません）")
            };
        }
        (Some(at), true) => s.kind = format!("成り立たない（偽）。{at} で違います{free}"),
        (None, _) if same < last => return Err(format!("{n} = {} のときの値がありません", same + 1)),
        (None, _) => {
            let proved = valid <= last && match &values {
                (Ok(x), Ok(y)) => settled(r, x, y, r.size(last)),
                _ => false,
            };
            let stepped = !proved && (inductive(r, a, b) || inductive(r, b, a));
            if stepped {
                s.notes.push(format!("規則: {} = 1 で等しく、右辺にもう 1 回掛けると {0}+1 の式になる（数学的帰納法）", r.power.as_deref().unwrap_or("m")));
            }
            let proved = proved || stepped;
            if proved && !r.guess.get() {
                explained(r, &mut s, least);
                s.reasons.clear();
                s.kind = if equal { format!("成り立つ（真）。{each}{free}") } else { format!("成り立たない（偽）。どの {n} でも等しい{free}") };
            } else if equal {
                upto(&mut s);
            } else {
                s.kind = format!("成り立たない（偽）。{n} = {least} では等しい");
            }
        }
    }
    Ok(s)
}

/// $X^m=R(m)$: $R(1)=X$ と $R(m)X=R(m+1)$ が、式の形から言えるか
fn inductive(r: &Reader, a: &Expr, b: &Expr) -> bool {
    let Some(p) = &r.power else { return false };
    let Expr::Bin(BinOp::Pow, x, m) = a else { return false };
    if !matches!(&**m, Expr::Var(v) if v == p) || x.uses_var(p) {
        return false;
    }
    let tab = &r.tab;
    let at = |k: Expr| b.substitute(&|v| (v == p).then(|| k.clone()));
    let next = Expr::Bin(BinOp::Add, m.clone(), Box::new(Expr::Num(1.0)));
    let read = || -> Option<bool> {
        let matrix = |e: &Expr| if let Value::Matrix(m) = r.value(e).ok()? { Some(m) } else { None };
        let (x, first, general, after) = (matrix(x)?, matrix(&at(Expr::Num(1.0)))?, matrix(b)?, matrix(&at(next.clone()))?);
        let step = matrix::product(tab, &general, &x)?;
        // 積の式が成り立たない小さい大きさがあれば、言わない
        Some(step.from == 1 && matrix::alike(tab, &first, &x)? && matrix::alike(tab, &step.entry(tab), &after)?)
    };
    read() == Some(true)
}

/// $\det A_n\ne0$: 答えの式が、どの大きさでも 0 にならないか
fn never_zero(r: &Reader, values: &(Result<Value, String>, Result<Value, String>)) -> bool {
    let zero = |v: &Value| matches!(v, Value::Form(h) if r.tab.is_zero(&h.f));
    match values {
        (Ok(Value::Det(d, m)), Ok(z)) | (Ok(z), Ok(Value::Det(d, m))) if zero(z) => matrix::rank(&r.tab, m, Some(d)) == Some(Rank::Full),
        _ => false,
    }
}

/// 大きさ `last` までの値が等しい両辺が、その先でも等しいと、式の形から言えるか
fn settled(r: &Reader, a: &Value, b: &Value, last: i64) -> bool {
    let tab = &r.tab;
    let zero = |v: &Value| matches!(v, Value::Form(h) if tab.is_zero(&h.f));
    match (a, b) {
        (Value::Matrix(x), Value::Matrix(y)) => return matrix::same(tab, x, y, last) == Same::Yes,
        (Value::Matrix(x), v) | (v, Value::Matrix(x)) => return zero(v) && matrix::same(tab, x, &num(0), last) == Same::Yes,
        _ => {}
    }
    // 小さい n は上で確かめたので、残りは式の形がそろうか
    let rank = |v: &Value, w: &Value| -> Option<bool> {
        let (Value::Rank(rank), w) = (v, r.form(w).ok()?) else { return None };
        let want = match rank {
            Rank::Full => tab.letter(S)?,
            Rank::Min(k) if last >= *k => tab.int(*k as i128),
            Rank::From(k, from) if last >= *from => tab.int(*k as i128),
            _ => return None,
        };
        Some(w == H::of(want))
    };
    let recurrence = |v: &Value, w: &Value| -> Option<bool> {
        let Value::Det(d, _) = v else { return None };
        // 続いた大きさの値を確かめてあるときだけ（2n 次では、偶数の大きさしか見ていない）
        if r.scale.0 != 1 {
            return None;
        }
        if let Answer::Linear { c, .. } = &d.answer {
            let w = r.form(w).ok().filter(|h| h.tri.is_empty() && h.fact == 0 && h.sup == 0 && h.prods.is_empty())?.f;
            return Some(fieldnum::matrix_family::edge::follows(tab, &w, c)? && last - r.size(1) + 1 >= c.len() as i64);
        }
        let Answer::Recurrence { a, b, .. } = &d.answer else { return None };
        let w = r.form(w).ok().filter(|h| h.tri.is_empty() && h.fact == 0 && h.sup == 0 && h.prods.is_empty())?.f;
        // 初めの 2 つは上で確かめた。漸化式を満たせば、残りも
        let n = tab.letter(S)?;
        let (a, b) = (tab.put(a, K, &n)?, tab.put(b, K, &n)?);
        let right = tab.sub(&tab.mul(&a, &tab.shift(&w, S, -1)?)?, &tab.mul(&b, &tab.shift(&w, S, -2)?)?)?;
        Some(right == w && last >= 2)
    };
    let same = || match (r.form(a), r.form(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    };
    let both = || matches!((a, b), (Value::Det(x, _), Value::Det(y, _)) if x.answer == y.answer);
    rank(a, b).or_else(|| rank(b, a)).or_else(|| recurrence(a, b)).or_else(|| recurrence(b, a)).unwrap_or(false) || same() || both()
}

/// 番号ごとの値の行 `a_(n)=@det K_(n)`: 閉じた式に替える（替えられなければ、今までどおり 6 次まで）
pub(super) fn sequence(book: &Book, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let end = (s.tok(1) == Some(&Tok::Sub)).then(|| s.close(2)).flatten()?;
    let (Some(Tok::Var(_)), Some(Tok::Var(v)), Some(Tok::Rel(Rel::Eq)), 4) = (s.tok(0), s.tok(3), s.tok(end + 1), end) else { return None };
    let right = s.from(end + 2);
    if size_letter(book, &right, true).as_ref() != Some(v) {
        return None;
    }
    let e = book.parse(&right)?;
    let r = Reader::new(book, v, &[&e]);
    let value = r.value(&e).ok()?;
    let h = r.form(&value).ok().filter(|_| !r.guess.get())?;
    let size = T::Add(vec![T::Mul(vec![num(r.scale.0 as i128), var(v)]), num(r.scale.1 as i128)]);
    let write = |t: &T| text(&t.put(S, &size), &Env::new(&[]));
    let whole = write(&as_term(&r.tab, &h)?)?;
    let from = r.least_for(r.valid.get());
    let early: Vec<String> = (1..from).map(|k| {
        let own = r.exact(&e, k)?;
        Some(format!("{},{v}={k}", if own.d == 1 { own.n.to_string() } else { format!("({}/{})", own.n, own.d) }))
    }).collect::<Option<_>>()?;
    let body = if early.is_empty() { whole } else { format!("@cases({};{whole})", early.join(";")) };
    Some(format!("{}{body}", s.until(end + 2)))
}
