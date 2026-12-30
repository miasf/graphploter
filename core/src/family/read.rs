//! 行列族の行を読む: 定義の行から [`Family`]、式から成分の式 [`T`]。大きさが数の使い方は、数の行列か値の文に書き直す。

use super::*;
use crate::timing::Resumed;

/// 行列族 1 つ
#[derive(Debug, Clone)]
pub(super) struct Family {
    pub name: String,
    /// 大きさの文字（正方行列なら 1 つ）
    pub sizes: Vec<String>,
    /// 大きさの文字 v の行（列）の数が $av+b$（$K_n$ が $n+1$ 次なら (1, 1)）
    pub scale: Vec<(i64, i64)>,
    /// 成分の式（番号は [`I`]・[`J`]。正方行列の、本当の大きさは [`S`]、長方形なら [`ROWS`]・[`COLS`]）
    pub entry: T,
    /// 大きさの仮定 $n\ge$
    pub least: Option<i64>,
    /// 定義の行の文と、ほかの段に渡す文（変わらなければ None）
    pub line: String,
    pub plain: Option<String>,
}

/// 長方形の行列の、行の数・列の数
pub(super) const ROWS: &str = "#r";
pub(super) const COLS: &str = "#c";

/// 大きさ $s=av+b$ を文字 `size` で書いたときの v
pub(super) fn back(size: &str, (a, b): (i64, i64)) -> T {
    if (a, b) == (1, 0) {
        return var(size);
    }
    let moved = T::Add(vec![var(size), num(-b as i128)]);
    if a == 1 { moved } else { T::Mul(vec![T::Num(1, a as i128), moved]) }
}

/// $av+b$ の文
pub(super) fn size_text(v: &str, (a, b): (i64, i64)) -> String {
    let head = if a == 1 { v.to_string() } else { format!("{a}{v}") };
    match b { 0 => head, b if b > 0 => format!("{head}+{b}"), b => format!("{head}−{}", -b) }
}

impl Family {
    pub fn size_texts(&self) -> Vec<String> {
        self.sizes.iter().zip(&self.scale).map(|(v, s)| size_text(v, *s)).collect()
    }

    /// 図の「n = 5」の名前（大きさが n+1 なら「n+1 = 6」）
    pub fn drawn_letters(&self) -> Vec<String> {
        self.sizes.iter().zip(&self.scale).map(|(v, s)| if *s == (1, 0) { v.clone() } else { size_text(v, *s).replace('−', "-") }).collect()
    }
}

pub(super) struct Book<'a> {
    pub params: &'a Params,
    pub families: Vec<Family>,
    /// 番号の式で決めた数列 `x_(k)=k^2`（文字と右辺）
    lists: Vec<(String, String, String)>,
    /// 式の中の $\Lambda^k$ の次数の式（[`super::wedge`]）
    pub degrees: RefCell<Vec<Expr>>,
}

/// 大きさが数の行の書き直し
pub(super) enum Numbered<'a> {
    Text(String),
    /// 書き並べない大きさの行列 1 つだけの行
    Alone(&'a Family, Vec<i64>),
}

/// 行列族の名前の印（[`Book::parse`]）
const MARK: &str = "family_";

/// 名前の無い行列の、隠れた名前の頭
const HIDDEN: &str = "unnamed";

pub(super) fn is_hidden(text: &str) -> bool {
    text.contains(HIDDEN)
}

/// 式の中の名前の無い行列 `@matrixof(i,1,n;j,1,n)(…)`（n は決まっていない文字）を隠れた名前に替える。定義の行は `out` へ
pub(super) fn hidden(l: &str, params: &Params, out: &mut Vec<String>) -> Option<String> {
    if !l.contains(NAME) {
        return None;
    }
    let mut now = l.to_string();
    let start = Scan::new(l).as_ref().and_then(head).map_or(0, |h| h.2);
    loop {
        let s = Scan::new(&now)?;
        // `K_(n)=@matrixof(…)(…)` は、名前のある定義
        let at = (0..s.len_tokens()).find_map(|k| {
            let (i, j, _, b) = frame(&s, k)?;
            let letter = |t: &str| Scan::new(t).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
            let n = letter(&i.1 .1).filter(|n| letter(&j.1 .1).as_ref() == Some(n) && !params.contains_key(n))?;
            let whole = k == start && start > 0 && matches!(s.tok(b + 1), None | Some(Tok::Comma));
            (!whole).then_some((k, b, n))
        });
        let Some((k, b, n)) = at else { break };
        let body = s.chars(s.start(k), s.end(b));
        let name = format!("{{{HIDDEN}{}}}", "abcdefghijklmnopqrstuvwxyz".chars().nth(out.len())?);
        now = format!("{}{name}_({n}){}", s.chars(0, s.start(k)), s.chars(s.end(b), s.len()));
        out.push(format!("{name}_({n})={body}"));
    }
    (now != l).then_some(now)
}

/// `名前_(文字)=` の、名前・添字の文字・右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, Vec<String>, usize)> {
    let Tok::Var(name) = s.tok(0)? else { return None };
    if s.tok(1) != Some(&Tok::Sub) {
        return None;
    }
    let end = s.close(2)?;
    let mut letters = Vec::new();
    for k in 3..end {
        match s.tok(k)? {
            Tok::Var(v) if k % 2 == 1 => letters.push(v.clone()),
            Tok::Comma if k % 2 == 0 => {}
            _ => return None,
        }
    }
    (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq)) && !letters.is_empty() && letters.len() <= 2).then(|| (name.clone(), letters, end + 2))
}

/// ほかの名前を決める行の頭 `a_(n)=`・`f(n)=`・`c=` が束縛する文字（そういう行でなければ None）
fn bound_by_head(text: &str) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    if let Some((_, letters, _)) = head(&s) {
        return Some(letters);
    }
    // 添字の後ろの引数 f_(n)(x) も
    let mut at = 1;
    let mut letters = Vec::new();
    for round in 0..2 {
        let open = if round == 0 && s.tok(at) == Some(&Tok::Sub) { at + 1 } else { at };
        if s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let end = s.close(open)?;
        for k in open + 1..end {
            match s.tok(k)? {
                Tok::Var(v) => letters.push(v.clone()),
                Tok::Comma => {}
                _ => return None,
            }
        }
        at = end + 1;
    }
    // x・y・z と、もう単位行列と読む I・O は、決める名前ではない
    let named = at > 1 || !matches!(name.as_str(), "x" | "y" | "z" | "I" | "O");
    (s.tok(at) == Some(&Tok::Rel(Rel::Eq)) && named).then_some(letters)
}

/// 終わりの条件 `, n>=2` を外す
pub(super) fn assumed(text: &str) -> (String, Option<(String, i64)>) {
    let parts = crate::views::set_of_sets::split(text, |c| c == ',');
    if parts.len() == 2 {
        let read = || {
            let s = Scan::new(parts[1])?;
            let (Tok::Var(v), Tok::Rel(r), Tok::Num(k)) = (s.tok(0)?, s.tok(1)?, s.tok(2)?) else { return None };
            let k = (s.len_tokens() == 3 && k.fract() == 0.0).then_some(*k as i64)?;
            match r {
                Rel::Ge => Some((v.clone(), k)),
                Rel::Gt => Some((v.clone(), k + 1)),
                _ => None,
            }
        };
        if let Some(a) = read() {
            return (parts[0].trim().to_string(), Some(a));
        }
    }
    (text.to_string(), None)
}

/// $\delta_{ij}$ と、条件の角括弧 $[i=j]$ を、場合分けに
fn worded(body: &str, i: &str, j: &str) -> String {
    let mut out = body.to_string();
    for (a, b) in [(i, j), (j, i)] {
        for t in [format!("@cdiff({a}{b})"), format!("@cdiff({a},{b})"), format!("@cdiff({a} {b})")] {
            out = out.replace(&t, &format!("@cases(1,{a}={b};0)"));
        }
    }
    while let Some(s) = Scan::new(&out) {
        let bracket = (0..s.len_tokens()).find_map(|k| {
            let end = s.close(k).filter(|_| s.tok(k) == Some(&Tok::LBracket))?;
            (k + 1..end).any(|m| matches!(s.tok(m), Some(Tok::Rel(_) | Tok::Sym('≠'))) && s.around(m).first() == Some(&k)).then_some((k, end))
        });
        let Some((k, end)) = bracket else { break };
        out = format!("{}@cases(1,{};0){}", s.chars(0, s.start(k)), s.chars(s.end(k), s.start(end)), s.chars(s.end(end), s.len()));
    }
    out
}

/// 文字の付け替え（番号・大きさ・束縛した文字）
pub(super) type Letters<'a> = &'a dyn Fn(&str) -> Option<T>;

impl<'a> Book<'a> {
    pub fn new(lines: &[String], params: &'a Params) -> Book<'a> {
        let mut book = Book { params, families: Vec::new(), lists: Vec::new(), degrees: RefCell::default() };
        for l in lines.iter().filter(|l| l.contains("_(")) {
            let Some(s) = Scan::new(l) else { continue };
            if let Some((name, letters, from)) = head(&s).filter(|h| h.1.len() == 1) {
                let right = s.from(from);
                // 自分を使う行（漸化式）は、番号の式でない
                if !right.contains(NAME) && s.uses(&name).count() == 1 {
                    book.lists.push((name, letters[0].clone(), right));
                }
            }
        }
        for l in lines.iter().filter(|l| l.contains(NAME)) {
            if let Some(f) = book.define(l) {
                if !book.families.iter().any(|x| x.name == f.name) {
                    book.families.push(f);
                }
            }
        }
        // ほかの行列族の式で決めた行列族
        loop {
            let count = book.families.len();
            for l in lines {
                if book.mentions(l) && !book.families.iter().any(|f| f.line == *l) {
                    if let Some(f) = book.derive(l).filter(|f| !book.families.iter().any(|x| x.name == f.name)) {
                        book.families.push(f);
                    }
                }
            }
            if book.families.len() == count {
                break;
            }
        }
        book
    }

    /// ほかの名前を決める行なら、行の頭が束縛する文字。もう決めた行列族が頭の `K_(n)=M_(n)` は、等式の主張（None）
    pub fn bound(&self, text: &str) -> Option<Vec<String>> {
        let s = Scan::new(text)?;
        if matches!((s.tok(0), s.tok(1)), (Some(Tok::Var(v)), Some(Tok::Sub)) if self.family(v).is_some()) {
            return None;
        }
        bound_by_head(text)
    }

    /// 大きさの文字の、スライダーの値
    pub fn size(&self, v: &str) -> Option<i64> {
        self.params.get(v).map(|x| x.re).filter(|x| x.fract() == 0.0 && x.abs() < 1e6).map(|x| x as i64)
    }

    fn slides(&self, v: &str) -> bool {
        self.params.contains_key(v)
    }

    /// `K_(n)=@matrixof(i,1,n;j,1,n)(式)`
    fn define(&self, l: &str) -> Option<Family> {
        let s = Scan::new(l)?;
        let (name, letters, from) = head(&s)?;
        let (right, least) = assumed(&s.from(from));
        let r = Scan::new(&right)?;
        let (i, j, a, b) = frame(&r, 0)?;
        if b + 1 != r.len_tokens() || least.as_ref().is_some_and(|x| !letters.contains(&x.0)) {
            return None;
        }
        // 大きさは、1 から文字まで（0 から n−1 も）
        let own = |v: &str| letters.iter().any(|x| x == v).then(|| var(v));
        let side = |range: &(String, String)| -> Option<(i128, T)> {
            let at = |t: &str| self.term(&crate::parser::parse_with(t, &[]).ok()?, &own);
            let lo = at(&range.0)?.exact(&Env::new(&[]))?;
            (lo.d == 1).then_some(())?;
            Some((lo.n - 1, T::Add(vec![at(&range.1)?, num(1 - lo.n)])))
        };
        let ((di, rows), (dj, cols)) = (side(&i.1)?, side(&j.1)?);
        // 大きさは、文字の 1 次式 av+b（a ≥ 1、v = 1 で 1 以上）
        let scaled = |t: &T, v: &str| -> Option<(i64, i64)> {
            let at = |k: i64, other: i64| t.exact(&Env::new(&letters.iter().map(|x| (x.as_str(), if x == v { k } else { other })).collect::<Vec<_>>())).filter(|r| r.d == 1).map(|r| r.n as i64);
            let (one, two) = (at(1, 7)?, at(2, 7)?);
            let (a, b) = (two - one, 2 * one - two);
            (a >= 1 && one >= 1 && (1..=4).all(|k| at(k, 7) == Some(a * k + b) && at(k, 5) == Some(a * k + b))).then_some((a, b))
        };
        let (rv, cv) = (letters.first()?, letters.last()?);
        let scale = if letters.len() == 1 { vec![scaled(&rows, rv)?] } else { vec![scaled(&rows, rv)?, scaled(&cols, cv)?] };
        if letters.len() == 1 && scaled(&cols, cv)? != scale[0] {
            return None;
        }
        // 場合分けの値の後ろに書いたカンマ `2,&i=j` は、条件の前のカンマと 1 つに
        let body = worded(&r.chars(r.start(a), r.start(b)).replace(",,", ","), &i.0, &j.0);
        let square = letters.len() == 1;
        let shifted = |v: &str, d: i128| if d == 0 { var(v) } else { T::Add(vec![var(v), num(d)]) };
        let places = |v: &str| {
            if v == i.0 {
                Some(shifted(I, di))
            } else if v == j.0 {
                Some(shifted(J, dj))
            } else if letters.iter().any(|x| x == v) {
                Some(if square { back(S, scale[0]) } else if v == rv { back(ROWS, scale[0]) } else { back(COLS, scale[1]) })
            } else {
                None
            }
        };
        let e = crate::parser::parse_with(&body, &crate::expand::names()).ok()?;
        let entry = self.term(&e, &places)?;
        // 大きさの文字がスライダーでも、番号ごとの行（Σ_k det K_k・a_k=det K_k）は番号の文字のまま
        let plain = if self.slides(rv) && square {
            let m = ["m", "p", "q", "l", "s"].into_iter().find(|v| !self.slides(v) && !letters.iter().any(|x| x == v) && !s.names().iter().any(|n| n == v))?;
            Some(renamed(&format!("{}{right}", s.until(from)), rv, m)?)
        } else {
            least.as_ref().map(|_| format!("{}{right}", s.until(from)))
        };
        Some(Family { name, sizes: letters.clone(), scale, entry, least: least.map(|x| x.1), line: l.into(), plain })
    }

    /// `T_(n)=K_(n)+2I_(n)`（行列になる式だけ）
    fn derive(&self, l: &str) -> Option<Family> {
        let s = Scan::new(l)?;
        let (name, letters, from) = head(&s)?;
        let [n] = letters.as_slice() else { return None };
        let (right, least) = assumed(&s.from(from));
        let e = self.parse(&right)?;
        let reader = super::say::Reader::new(self, n, &[&e]);
        let super::say::Value::Matrix(m) = reader.value(&e).ok()? else { return None };
        let least = self.families.iter().filter(|f| self.uses(&right, &f.name)).filter_map(|f| f.least).chain(least.map(|x| x.1)).max();
        Some(Family { name, scale: vec![reader.scale], sizes: letters, entry: m, least, line: l.into(), plain: None })
    }

    /// 行列族の名前（[`Book::parse`] の印の付いた名前でも）
    pub fn family(&self, name: &str) -> Option<&Family> {
        let name = super::wedge::mark(name).map(|m| m.1).or_else(|| name.strip_prefix(MARK)).unwrap_or(name);
        self.families.iter().find(|f| f.name == name)
    }

    /// 式を読む。行列族の名前には印を付ける（$A_n^2$・$C_n^k$ を順列・組合せの数と読まないように）
    pub fn parse(&self, text: &str) -> Option<Expr> {
        let s = Scan::new(text)?;
        let mut out = String::new();
        let mut at = 0;
        let mut next = 0;
        for k in 0..s.len_tokens() {
            if k < next {
                continue;
            }
            if let Some((name, to)) = self.wedged(&s, k) {
                out += &s.chars(at, s.start(k));
                out += &name;
                at = s.end(to - 1);
                next = to;
                continue;
            }
            if let (Some(Tok::Var(v)), Some(Tok::Sub)) = (s.tok(k), s.tok(k + 1)) {
                if self.family(v).is_some() {
                    out += &s.chars(at, s.start(k));
                    out += &format!("{{{MARK}{v}}}");
                    at = s.end(k);
                }
            }
        }
        out += &s.chars(at, s.len());
        crate::parser::parse_with(&out, &crate::expand::names()).ok()
    }

    fn uses(&self, text: &str, name: &str) -> bool {
        Scan::new(text).is_some_and(|s| {
            (0..s.len_tokens()).any(|k| match s.tok(k) {
                Some(Tok::Var(v)) => v == name && s.tok(k + 1) == Some(&Tok::Sub) || v.strip_prefix(name).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())),
                _ => false,
            })
        })
    }

    pub fn mentions(&self, text: &str) -> bool {
        self.families.iter().any(|f| self.uses(text, &f.name))
    }

    /// 行が使う定義とスライダー（隠れた名前は入れない）
    pub fn names_in(&self, text: &str) -> Vec<String> {
        let mut out: Vec<String> = self.families.iter().filter(|f| self.uses(text, &f.name)).map(|f| f.name.clone()).collect();
        let mut look = vec![text.to_string()];
        look.extend(self.families.iter().filter(|f| out.contains(&f.name)).map(|f| f.line.clone()));
        for t in &look {
            for v in Scan::new(t).map(|s| s.names()).unwrap_or_default() {
                if (self.slides(&v) || self.lists.iter().any(|l| l.0 == v)) && !out.contains(&v) {
                    out.push(v);
                }
            }
        }
        out.retain(|n| !is_hidden(n));
        out
    }

    /// 式を成分の式に。`letters` は番号などの付け替え
    pub fn term(&self, e: &Expr, letters: Letters) -> Option<T> {
        let go = |e: &Expr| self.term(e, letters);
        let two = |f: fn(Box<T>, Box<T>) -> T, a: &Expr, b: &Expr| Some(f(Box::new(go(a)?), Box::new(go(b)?)));
        let minus = |t: T| T::Mul(vec![num(-1), t]);
        Some(match e {
            Expr::Num(v) => {
                let r = Rat::decimal(&format!("{v}"))?;
                T::Num(r.n, r.d)
            }
            Expr::Const(Constant::I) => letters("i")?,
            Expr::Const(Constant::Pi) => var("pi"),
            Expr::Const(Constant::E) => letters("e").unwrap_or_else(|| var("e")),
            Expr::Const(_) => return None,
            Expr::Var(v) => letters(v).unwrap_or_else(|| var(v)),
            Expr::Neg(a) => minus(go(a)?),
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => T::Add(vec![go(a)?, go(b)?]),
                BinOp::Sub => T::Add(vec![go(a)?, minus(go(b)?)]),
                BinOp::Mul => T::Mul(vec![go(a)?, go(b)?]),
                BinOp::Div => T::Mul(vec![go(a)?, T::Pow(Box::new(go(b)?), Box::new(num(-1)))]),
                BinOp::Pow => two(T::Pow, a, b)?,
            },
            Expr::Call(f, args) => match (f, args.as_slice()) {
                (Func::Max, l) => T::Max(l.iter().map(go).collect::<Option<_>>()?),
                (Func::Min, l) => T::Min(l.iter().map(go).collect::<Option<_>>()?),
                (Func::Abs, [a]) => T::Abs(Box::new(go(a)?)),
                (Func::Sign, [a]) => T::Sign(Box::new(go(a)?)),
                (Func::Mod, [a, b]) => two(T::Mod, a, b)?,
                (Func::Gcd, [a, b]) => two(T::Gcd, a, b)?,
                (Func::Lcm, [a, b]) => two(T::Lcm, a, b)?,
                (Func::NCr, [a, b]) => two(T::Binom, a, b)?,
                // 階乗 x! は Γ(x+1) と読まれる
                (Func::Gamma, [Expr::Bin(BinOp::Add, a, one)]) if matches!(**one, Expr::Num(v) if v == 1.0) => T::Fact(Box::new(go(a)?)),
                _ => return None,
            },
            Expr::Index { name, index } => {
                if let Some((_, v, right)) = self.lists.iter().find(|l| l.0 == *name) {
                    let e = crate::parser::parse_with(right, &crate::expand::names()).ok()?;
                    let own = self.term(&e, &|x: &str| (x == v).then(|| var("#s")))?;
                    return Some(own.put("#s", &go(index)?));
                }
                // 番号が 2 つの a_{ij} は、ここでは読まない
                T::Seq(name.clone(), vec![go(index)?])
            }
            Expr::Op { op, args } if op == "cases" => {
                let mut list = Vec::new();
                let mut other = None;
                for c in args {
                    let Expr::Op { args, .. } = c else { return None };
                    let value = go(args.first()?)?;
                    if args.len() == 1 {
                        other = Some(Box::new(value));
                    } else {
                        let all = args[1..].iter().map(|c| self.condition(c, letters)).collect::<Option<Vec<_>>>()?;
                        list.push((C::And(all), value));
                    }
                }
                T::Cases(list, other)
            }
            _ => return None,
        })
    }

    fn condition(&self, e: &Expr, letters: Letters) -> Option<C> {
        match e {
            Expr::Op { op, args } => {
                let rels = op.strip_prefix("rel:")?;
                self.chain(args, rels.chars().map(|c| match c { '<' => Rel::Lt, '≤' => Rel::Le, '>' => Rel::Gt, '≥' => Rel::Ge, _ => Rel::Eq }), letters)
            }
            Expr::Cond(f) => self.formula(f, letters),
            _ => None,
        }
    }

    fn chain(&self, exprs: &[Expr], rels: impl Iterator<Item = Rel>, letters: Letters) -> Option<C> {
        let t: Vec<T> = exprs.iter().map(|e| self.term(e, letters)).collect::<Option<_>>()?;
        let list = t.windows(2).zip(rels).map(|(w, r)| {
            let (a, b) = (w[0].clone(), w[1].clone());
            match r {
                Rel::Eq => C::Cmp(Cmp::Eq, a, b),
                Rel::Lt => C::Cmp(Cmp::Lt, a, b),
                Rel::Le => C::Cmp(Cmp::Le, a, b),
                Rel::Gt => C::Cmp(Cmp::Lt, b, a),
                Rel::Ge => C::Cmp(Cmp::Le, b, a),
            }
        });
        Some(C::And(list.collect()))
    }

    fn formula(&self, f: &Formula, letters: Letters) -> Option<C> {
        let all = |l: &[Formula]| l.iter().map(|f| self.formula(f, letters)).collect::<Option<Vec<_>>>();
        Some(match f {
            Formula::Chain(c) => self.chain(&c.exprs, c.rels.iter().copied(), letters)?,
            Formula::Ne(a, b) => C::Cmp(Cmp::Ne, self.term(a, letters)?, self.term(b, letters)?),
            Formula::Not(a) => C::Not(Box::new(self.formula(a, letters)?)),
            Formula::And(l) => C::And(all(l)?),
            Formula::Or(l) => C::Or(all(l)?),
            _ => return None,
        })
    }

    /// 大きさが数の行列族を、数の行列の文に。大きい行列の det・rank・tr は、値に
    pub fn numbered(&self, text: &str, own: bool, used: &mut Vec<String>) -> Result<Option<Numbered<'_>>, String> {
        let mut now = text.to_string();
        let mut from = 0;
        let own_letters = self.bound(text).unwrap_or_default();
        while let Some(s) = Scan::new(&now) {
            // 使う所 1 つ: 字句の範囲と、大きさ
            let found = (from..s.len_tokens()).find_map(|k| {
                let Tok::Var(v) = s.tok(k)? else { return None };
                for f in &self.families {
                    if let Some(d) = v.strip_prefix(f.name.as_str()).filter(|d| !d.is_empty() && f.sizes.len() == 1) {
                        if let Ok(n) = d.parse::<i64>() {
                            return Some((f, k, k + 1, vec![n], Vec::new()));
                        }
                    }
                    if *v != f.name || s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
                        continue;
                    }
                    let end = s.close(k + 2)?;
                    let inside = s.chars(s.start(k + 3), s.start(end));
                    let parts = crate::views::set_of_sets::split(&inside, |c| c == ',');
                    let mut sliders = Vec::new();
                    let at = |v: &str| self.size(v).map(|k| num(k as i128));
                    let sizes: Option<Vec<i64>> = parts
                        .iter()
                        .map(|p| {
                            let e = crate::parser::parse_with(p, &[]).ok()?;
                            let mut names = Vec::new();
                            e.collect_vars(&mut names);
                            sliders.extend(names.into_iter().filter(|n| self.slides(n)));
                            self.term(&e, &at)?.exact(&Env::new(&[])).filter(|r| r.d == 1).and_then(|r| i64::try_from(r.n).ok())
                        })
                        .collect();
                    // Σ_k の k のような束縛した文字は、スライダーと同じ名前でもそのまま
                    let bound = sliders.iter().any(|v| own_letters.contains(v)) || (0..k).any(|b| matches!(s.tok(b), Some(Tok::Op(o)) if matches!(o.as_str(), "sum" | "prod" | "sumset" | "prodset" | "forall" | "exists")) && matches!(s.tok(b + 2), Some(Tok::Var(x)) if sliders.contains(x)));
                    // 整数でない大きさ（スライダーが 2.5 など）は、下で断る
                    if sizes.is_none() && !bound && sliders.iter().any(|v| self.size(v).is_none()) {
                        return Some((f, k, end + 1, Vec::new(), sliders));
                    }
                    if let Some(sizes) = sizes.filter(|l| l.len() == f.sizes.len() && !bound) {
                        return Some((f, k, end + 1, sizes, sliders));
                    }
                }
                None
            });
            let Some((f, a, b, sizes, sliders)) = found else { break };
            let least = f.least.unwrap_or(1).max(1);
            let name = pretty_name(&f.name);
            if sizes.is_empty() {
                return Err(format!("{name} の大きさ {} は、整数にしてください", sliders.join("・")));
            }
            if sizes.iter().any(|n| *n < least) {
                return Err(format!("{name} の大きさは {least} 以上にしてください（今は {}）", sizes[0]));
            }
            // 番号の値から、本当の行と列の数
            let sizes: Vec<i64> = sizes.iter().zip(&f.scale).map(|(k, (a, b))| a * k + b).collect();
            let (rows, cols) = (sizes[0], *sizes.last().unwrap_or(&1));
            let mut entry = f.entry.clone();
            if f.sizes.len() == 2 {
                entry = entry.put(ROWS, &num(rows as i128)).put(COLS, &num(cols as i128));
            }
            if rows.max(cols) > crate::expand::linalg::MAX_SIZE as i64 {
                entry = self.settled(entry);
            }
            used.push(f.name.clone());
            used.extend(sliders.iter().cloned());
            used.extend(self.names_in(&f.line).into_iter().filter(|n| !f.sizes.contains(n)));
            // スライダーの大きさの det・rank・tr だけの行は、いつも値だけを出す（大きさごとに絵や説明が替わって、下の行が動かないように）
            if !sliders.is_empty() && rows <= WRITTEN && cols <= WRITTEN {
                let inner = if a == 2 { s.tok(1) == Some(&Tok::LParen) && s.tok(b) == Some(&Tok::RParen) && b + 1 == s.len_tokens() } else { a == 1 && b == s.len_tokens() };
                if let (true, Some(Tok::Op(o))) = (inner, s.tok(0)) {
                    if let Some(v) = matches!(o.as_str(), "det" | "rank" | "tr").then(|| large(o, &entry, rows, cols, self.table()).ok()).flatten() {
                        return Ok(Some(Numbered::Text(format!("({v})"))));
                    }
                }
            }
            if rows <= WRITTEN && cols <= WRITTEN {
                match written(&entry, rows, cols, f.sizes.len() == 1) {
                    Some(m) => {
                        now = format!("{}{m}{}", s.chars(0, s.start(a)), s.chars(if b < s.len_tokens() { s.start(b) } else { s.len() }, s.len()));
                        from = 0;
                    }
                    // 0 で割る成分など
                    None => return Err(format!("{name} の {rows}×{cols} の成分に、値の無い所があります")),
                }
                continue;
            }
            // 大きい行列: @det K・@det (K)
            let wrapped = a > 0 && s.tok(a - 1) == Some(&Tok::LParen) && s.tok(b) == Some(&Tok::RParen);
            let (x, y) = if wrapped { (a - 1, b + 1) } else { (a, b) };
            let after = matches!(s.tok(y), Some(Tok::Caret));
            let op = x.checked_sub(1).and_then(|k| match s.tok(k)? {
                Tok::Op(o) if !after && matches!(o.as_str(), "det" | "rank" | "tr") => Some(o.clone()),
                _ => None,
            });
            let Some(op) = op else {
                if own && s.len_tokens() == y - x && x == 0 {
                    return Ok(Some(Numbered::Alone(f, sizes)));
                }
                return Err(format!("{rows}×{cols} の行列は大きすぎて、成分を書き並べる計算はできません（{WRITTEN}×{WRITTEN} まで。det・rank・tr は、もっと大きくても計算できます）"));
            };
            let value = large(&op, &entry, rows, cols, self.table())?;
            now = format!("{}({value}){}", s.chars(0, s.start(x - 1)), s.chars(if y < s.len_tokens() { s.start(y) } else { s.len() }, s.len()));
        }
        Ok((now != text).then_some(Numbered::Text(now)))
    }

    /// 成分の文字のスライダーに、今の値を入れた式。文字のままの行列は 6×6 までしか計算できないので、それより大きいときに使う
    fn settled(&self, entry: T) -> T {
        let mut names = Vec::new();
        entry.letters(&mut names);
        names.iter().fold(entry, |e, v| {
            let value = self.params.get(v).filter(|x| x.im == 0.0).and_then(|x| Rat::decimal(&format!("{}", x.re.abs())).map(|r| (if x.re < 0.0 { -r.n } else { r.n }, r.d)));
            value.map_or_else(|| e.clone(), |(n, d)| e.put(v, &T::Num(n, d)))
        })
    }

    pub fn table(&self) -> Table {
        Table::new(&[I, J, S, K, P, M, "#t", "#g", "#s", ROWS, COLS, core::wedge::W])
    }
}

/// 文の中の文字の付け替え
fn renamed(text: &str, from: &str, to: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    for k in s.uses(from) {
        out += &s.chars(at, s.start(k));
        out += to;
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 数の行列の文 `⟦…;…⟧`（成分に文字があってもよい）
fn written(entry: &T, rows: i64, cols: i64, square: bool) -> Option<String> {
    let base = if square { Env::new(&[(S, rows)]) } else { Env::new(&[]) };
    let mut out = Vec::new();
    for i in 1..=rows {
        let line: Vec<String> = (1..=cols).map(|j| text(entry, &base.clone().with(I, i).with(J, j))).collect::<Option<_>>()?;
        out.push(line.join(","));
    }
    Some(format!("⟦{}⟧", out.join(";")))
}

/// 番号と大きさを入れた成分の文（文字は残る）
pub(super) fn text(t: &T, at: &Env) -> Option<String> {
    if let Some(r) = t.exact(at) {
        return Some(match (r.n, r.d) {
            (n, 1) => n.to_string(),
            (n, d) if n < 0 => format!("-({}/{d})", -n),
            (n, d) => format!("({n}/{d})"),
        });
    }
    let go = |t: &T| text(t, at);
    let all = |l: &[T]| l.iter().map(go).collect::<Option<Vec<_>>>();
    let call = |f: &str, l: &[&T]| Some(format!("{f}({})", l.iter().map(|t| go(t)).collect::<Option<Vec<_>>>()?.join(",")));
    match t {
        T::Num(..) => None,
        T::Var(v) => Some(if at.whole.contains_key(v) { return None } else { crate::views::written(v) }),
        T::Seq(n, l) => {
            let k: Vec<String> = l.iter().map(|t| t.exact(at).filter(|r| r.d == 1).map(|r| r.n.to_string())).collect::<Option<_>>()?;
            Some(format!("{}_({})", crate::views::written(n), k.join(",")))
        }
        T::Add(l) => {
            // 0 と 1 倍は書かない（成分の式を短く）
            let v: Vec<String> = all(l)?.into_iter().filter(|t| t != "0").collect();
            Some(match v.len() {
                0 => "0".into(),
                1 => v[0].clone(),
                _ => format!("({})", v.join("+")),
            })
        }
        T::Mul(l) => {
            let v: Vec<String> = all(l)?;
            if v.iter().any(|t| t == "0") {
                return Some("0".into());
            }
            let v: Vec<String> = v.into_iter().filter(|t| t != "1").map(|t| if t.starts_with('-') { format!("({t})") } else { t }).collect();
            Some(if v.len() == 1 { v[0].clone() } else { v.join("*") })
        }
        T::Pow(a, b) => {
            let k = go(b)?;
            Some(match k.as_str() {
                "0" => "1".into(),
                "1" => go(a)?,
                _ => format!("({})^({k})", go(a)?),
            })
        }
        T::Max(l) => call("max", &l.iter().collect::<Vec<_>>()),
        T::Min(l) => call("min", &l.iter().collect::<Vec<_>>()),
        T::Abs(a) => call("abs", &[a]),
        T::Sign(a) => call("sign", &[a]),
        T::Mod(a, b) => call("mod", &[a, b]),
        T::Gcd(a, b) => call("gcd", &[a, b]),
        T::Lcm(a, b) => call("lcm", &[a, b]),
        T::Binom(a, b) => call("nCr", &[a, b]),
        T::Fact(a) => Some(format!("({})!", go(a)?)),
        T::Cases(l, e) => {
            for (c, t) in l {
                if c.holds(at)? {
                    return go(t);
                }
            }
            go(e.as_ref()?)
        }
    }
}

thread_local! {
    /// 大きい数の行列の det・tr の、最後まで計算した値の文（[`large`]）
    static LARGE: std::cell::RefCell<std::collections::HashMap<String, String>> = std::cell::RefCell::default();
}

/// 大きい数の行列の det・rank・tr の値の文。det・tr は成分の式と大きさだけで決まるので、終わった答えを覚える
/// （行を読むたびに、成分の 200×200 個を並べ直していた。スライダーの値は、成分の式か大きさに入っているので、変われば別の答え）
fn large(op: &str, entry: &T, rows: i64, cols: i64, tab: Table) -> Result<String, String> {
    if op == "rank" {
        return large_value(op, entry, rows, cols, tab);
    }
    let key = crate::timing::digest(&[&"matrix_text", &op, &rows, &cols, entry]);
    if let Some(known) = LARGE.with(|l| l.borrow().get(&key).cloned()) {
        return Ok(known);
    }
    let out = large_value(op, entry, rows, cols, tab)?;
    LARGE.with(|l| {
        let mut l = l.borrow_mut();
        if l.len() >= 64 {
            l.clear();
        }
        l.insert(key, out.clone());
    });
    Ok(out)
}

fn large_value(op: &str, entry: &T, rows: i64, cols: i64, tab: Table) -> Result<String, String> {
    const BIG: &str = "計算が大きすぎます";
    if op != "rank" && rows != cols {
        return Err(format!("{op} は正方行列で使えます（{rows}×{cols} の行列です）"));
    }
    let job = crate::timing::job();
    // 分数の行は、分母の最小公倍数を掛けて整数に
    let (mut a, mut below) = (Vec::new(), Vec::new());
    let base = Env::new(&[(S, rows)]);
    let mut trace = Rat::ZERO;
    for i in 1..=rows {
        let mut line = Vec::new();
        for j in 1..=cols {
            let at = base.clone().with(I, i).with(J, j);
            let r = match entry.exact(&at) {
                Some(r) => r,
                None if text(entry, &at).is_some() => return Err(format!("成分に文字のある行列は、{WRITTEN}×{WRITTEN} までにしてください")),
                None => return Err("成分に、値の無い所があります".into()),
            };
            if i == j {
                trace = trace.add(r).ok_or(BIG)?;
            }
            line.push(r);
        }
        if op == "tr" {
            continue;
        }
        let gcd = |mut a: i128, mut b: i128| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let lcm = line.iter().try_fold(1i128, |l, r| (l / gcd(l, r.d)).checked_mul(r.d)).ok_or(BIG)?;
        for r in &line {
            a.push(r.n.checked_mul(lcm / r.d).ok_or(BIG)?);
        }
        below.push(lcm);
        if job.out_of_time() {
            return Err(BIG.into());
        }
    }
    let shown = |r: Rat| if r.d == 1 { r.n.to_string() } else { format!("{}/{}", r.n, r.d) };
    if op == "tr" {
        return Ok(shown(trace));
    }
    if op == "rank" {
        // 素数で割った余りの階数は、下の端。成分の形から出る上の端と合えば決まる
        let low = core::big::rank_at_least(&a, rows as usize, cols as usize) as i64;
        let top = match matrix::rank(&tab, entry, None) {
            Some(Rank::Min(s) | Rank::AtMost(s) | Rank::From(s, _)) => s.min(rows.min(cols)),
            _ => rows.min(cols),
        };
        return if low == top { Ok(low.to_string()) } else { Err(format!("階数は {low} 以上ですが、この大きさでは正確に決められません")) };
    }
    let key = crate::timing::digest(&[&"matrix_family", &rows, entry]);
    let mut w = match crate::timing::resume::<core::big::Work>(&key) {
        Resumed::Done(w) => w,
        Resumed::Paused(w) => {
            let wait = waiting(&w);
            crate::timing::save(&key, w, false);
            return Err(wait);
        }
        Resumed::Continue(w) => w.unwrap_or_else(|| core::big::Work::new(a, rows as usize)),
    };
    // どの n でも成り立つ式があれば、素数ごとの余りはその式から（掃き出さない）
    let rule = det::det(&tab, entry).filter(|d| d.rule.proved() && d.from <= rows);
    while !w.done() {
        let m = w.prime();
        let at = Env { modulus: m, ..Env::new(&[(S, rows)]) };
        let quick = rule.as_ref().and_then(|d| d.residue(&tab, &at)).map(|r| below.iter().fold(r, |r, l| core::mul_mod(r, core::int_mod(*l, m), m)));
        w.step(quick);
        if job.out_of_time() && !w.done() {
            let wait = waiting(&w);
            crate::timing::note_unfinished(&format!("{rows}×{rows} の行列式"));
            crate::timing::save(&key, w, false);
            return Err(wait);
        }
    }
    let out = assembled(&w.parts, &below);
    crate::timing::save(&key, w, true);
    Ok(out)
}

/// 途中で区切ったときの文の頭（続きの頼みで進む）
pub(super) const WAITING: &str = "計算しています";

fn waiting(w: &core::big::Work) -> String {
    format!("{WAITING}（{}%）", 100 * w.parts.len() / w.needed())
}

/// 余りから、値の文を組み立てる（中国剰余定理）
fn assembled(parts: &[(u64, u64)], below: &[i128]) -> String {
    use dashu::integer::IBig;
    let (mut value, mut whole) = (IBig::from(0), IBig::from(1));
    for (m, r) in parts {
        let big = IBig::from(*m);
        let rest = |x: &IBig| {
            let v = x % &big;
            u64::try_from(if v < IBig::from(0) { v + &big } else { v }).unwrap_or(0)
        };
        let gap = (*r + m - rest(&value)) % m;
        let k = core::inv_mod(rest(&whole), *m).map_or(0, |i| core::mul_mod(gap, i, *m));
        value += &whole * IBig::from(k);
        whole *= big;
    }
    if &value * IBig::from(2) > whole {
        value -= whole;
    }
    let low = below.iter().fold(IBig::from(1), |s, x| s * IBig::from(*x));
    if low == IBig::from(1) {
        return value.to_string();
    }
    let r = dashu::rational::RBig::from_parts(value, low.try_into().unwrap_or_default());
    r.to_string()
}
