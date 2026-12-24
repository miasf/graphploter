//! 大きさの文字が 2 つの行列族 $B_{m,n}$ の、文字のままの行（文書 37 の LN9）: 転置・和・積・定数倍・階数と、等式の真偽。
//!
//! 式のまま計算するのは、成分が場合分けの無い 1 つの式のときだけ（$i+j$・$ij$・$2^ix_j$ など）。ほかの成分は、小さい大きさで比べて、
//! 違えば「偽」、違わなければ「どの m, n でもとは言えない」と書く。階数は、左上の小行列が大きさによらないことを使う:
//! 階数の上の端 s の小行列が $s\times s$ にあれば、それを含むどの大きさでも s

use super::read::{size_text, Book, COLS, ROWS};
use super::*;

/// 比べる大きさの終わり
const TRIED: i64 = 5;

/// 行列の大きさ（文字の 1 次式。文字ごとの係数と定数）
type Size = (Vec<(String, i64)>, i64);

#[derive(Clone)]
enum Value {
    /// 行の数・列の数・成分の式（番号は [`I`]・[`J`]、大きさの文字はそのまま）
    Grid(Size, Size, T),
    Num(T),
    /// 階数を求める行列
    Rank(Box<(Size, Size, T)>),
}

struct Reader<'a> {
    book: &'a Book<'a>,
    tab: Table,
    letters: Vec<String>,
}

fn size_at(s: &Size, at: &Env) -> Option<i64> {
    s.0.iter().try_fold(s.1, |t, (v, c)| Some(t + c * at.whole.get(v)?))
}

fn size_term(s: &Size) -> T {
    T::Add(s.0.iter().map(|(v, c)| T::Mul(vec![num(*c as i128), var(v)])).chain([num(s.1 as i128)]).collect())
}

fn size_shown(s: &Size) -> String {
    match s.0.as_slice() {
        [(v, c)] => size_text(v, (*c, s.1)),
        _ => s.1.to_string(),
    }
}

impl Reader<'_> {
    fn size(&self, e: &Expr) -> Option<Size> {
        let t = self.book.term(e, &|_| None)?;
        let mut names = Vec::new();
        t.letters(&mut names);
        let of = |v: Option<&String>, k: i64| t.exact(&Env::new(&names.iter().map(|n| (n.as_str(), if Some(n) == v { k } else { 0 })).collect::<Vec<_>>())).filter(|r| r.d == 1).map(|r| r.n as i64);
        let base = of(None, 0)?;
        let all: Vec<(String, i64)> = names.iter().map(|n| Some((n.clone(), of(Some(n), 1)? - base))).collect::<Option<_>>()?;
        // 1 次式か
        let line = names.iter().zip(&all).all(|(n, (_, c))| (2..=4).all(|k| of(Some(n), k) == Some(base + c * k)));
        (line && all.len() <= 1).then_some((all, base))
    }

    fn value(&self, e: &Expr) -> Result<Value, String> {
        let no = |t: &str| Err(t.to_string());
        let scalar = |e: &Expr| self.book.term(e, &|_| None).map(Value::Num).ok_or("この式は、m, n が文字のままでは読めません".to_string());
        Ok(match e {
            Expr::Index { name, index } if self.book.family(name).is_some_and(|f| f.sizes.len() == 2) => {
                let f = self.book.family(name).ok_or("行列がありません")?;
                let Expr::Tuple(at) = &**index else { return no("大きさは B_{m,n} の形で書いてください") };
                let [a, b] = at.as_slice() else { return no("大きさは B_{m,n} の形で書いてください") };
                let grown = |e: &Expr, (p, q): (i64, i64)| self.size(e).map(|s| (s.0.into_iter().map(|(v, c)| (v, c * p)).collect::<Vec<_>>(), p * s.1 + q)).ok_or("大きさは、文字の 1 次式で書いてください");
                let (r, c) = (grown(a, f.scale[0])?, grown(b, f.scale[1])?);
                let entry = f.entry.put(ROWS, &size_term(&r)).put(COLS, &size_term(&c));
                Value::Grid(r, c, entry)
            }
            Expr::Index { name, index } if matches!(name.as_str(), "I" | "E" | "O") && self.book.family(name).is_none() => {
                let at = if let Expr::Tuple(v) = &**index { v.clone() } else { vec![(**index).clone()] };
                let sizes: Vec<Size> = at.iter().map(|e| self.size(e)).collect::<Option<_>>().ok_or("大きさは、文字の 1 次式で書いてください")?;
                let (Some(r), Some(c)) = (sizes.first(), sizes.last()) else { return no("大きさがありません") };
                let unit = T::Cases(vec![(C::Cmp(Cmp::Eq, var(I), var(J)), num(1))], Some(Box::new(num(0))));
                Value::Grid(r.clone(), c.clone(), if name == "O" { num(0) } else { unit })
            }
            e if !self.holds(e) => scalar(e)?,
            Expr::Neg(a) => self.scaled(self.value(a)?, num(-1))?,
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                let b = if *op == BinOp::Sub { self.scaled(b, num(-1))? } else { b };
                match (a, b) {
                    (Value::Grid(r, c, x), Value::Grid(p, q, y)) if r == p && c == q => Value::Grid(r, c, T::Add(vec![x, y])),
                    (Value::Grid(r, c, _), Value::Grid(p, q, _)) => return Err(format!("{}×{} の行列と {}×{} の行列は足せません", size_shown(&r), size_shown(&c), size_shown(&p), size_shown(&q))),
                    (Value::Num(x), Value::Num(y)) => Value::Num(T::Add(vec![x, y])),
                    _ => return no("行列と数は足せません"),
                }
            }
            Expr::Bin(BinOp::Mul, a, b) => match (self.value(a)?, self.value(b)?) {
                (Value::Grid(r, c, x), Value::Grid(p, q, y)) if c == p => Value::Grid(r, q, self.product(&x, &y, &c).ok_or(LOST)?),
                (Value::Grid(r, c, _), Value::Grid(p, q, _)) => return Err(format!("{}×{} の行列と {}×{} の行列は掛けられません", size_shown(&r), size_shown(&c), size_shown(&p), size_shown(&q))),
                (x, Value::Num(k)) | (Value::Num(k), x) => self.scaled(x, k)?,
                _ => return no("階数は、等式の片側にだけ書いてください"),
            },
            Expr::Bin(BinOp::Div, a, b) => {
                let Value::Num(k) = self.value(b)? else { return no("行列では割れません") };
                self.scaled(self.value(a)?, T::Pow(Box::new(k), Box::new(num(-1))))?
            }
            Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Var(t) if t == "T") => match self.value(a)? {
                Value::Grid(r, c, x) => Value::Grid(c, r, say::turned(&x)),
                _ => return no("転置は、行列に付けてください"),
            },
            Expr::Op { op, args } if op == "rank" && args.len() == 1 => match self.value(&args[0])? {
                Value::Grid(r, c, x) => Value::Rank(Box::new((r, c, x))),
                _ => return no("rank は、行列に書いてください"),
            },
            Expr::Op { op, args } if op == "transpose" && args.len() == 1 => return self.value(&Expr::Bin(BinOp::Pow, Box::new(args[0].clone()), Box::new(Expr::Var("T".into())))),
            _ => return no("m, n が文字のままの長方形の行列は、転置・和・積・定数倍・階数だけを計算します"),
        })
    }

    fn holds(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Index { name, .. } if self.book.family(name).is_some() || matches!(name.as_str(), "I" | "O")));
            None
        });
        found.get()
    }

    fn scaled(&self, v: Value, k: T) -> Result<Value, String> {
        Ok(match v {
            Value::Grid(r, c, x) => Value::Grid(r, c, T::Mul(vec![k, x])),
            Value::Num(x) => Value::Num(T::Mul(vec![k, x])),
            Value::Rank(_) => return Err("階数は、等式の片側にだけ書いてください".into()),
        })
    }

    /// 場合分けの無い式なら、その式
    fn plain(&self, t: &T) -> Option<F> {
        let cases = |t: &T| matches!(t, T::Max(_) | T::Min(_) | T::Abs(_) | T::Sign(_) | T::Mod(..) | T::Cases(..) | T::Gcd(..) | T::Lcm(..) | T::Binom(..));
        if t.any(&cases) { None } else { core::pieces::resolve(&self.tab, t, core::pieces::Region::Low(0)) }
    }

    /// $\sum_{k=1}^{size}A_{ik}B_{kj}$
    fn product(&self, a: &T, b: &T, size: &Size) -> Option<T> {
        let k = var(K);
        let f = self.plain(&T::Mul(vec![a.put(J, &k), b.put(I, &k)]))?;
        let hi = self.plain(&size_term(size))?;
        self.tab.total(&f, K, &self.tab.int(1), &hi).map(|f| matrix::to_term(&self.tab, &f))
    }

    /// 式の値を使わずに書き並べた行列（数なら 1×1）
    fn grid(&self, e: &Expr, at: &Env) -> Option<Vec<Vec<Rat>>> {
        let one = |t: &T| t.exact(at).map(|r| vec![vec![r]]);
        if !self.holds(e) {
            return one(&self.book.term(e, &|_| None)?);
        }
        let each = |m: Vec<Vec<Rat>>, k: Rat| m.into_iter().map(|r| r.into_iter().map(|x| x.mul(k)).collect()).collect::<Option<Vec<Vec<Rat>>>>();
        match e {
            Expr::Index { .. } => {
                let Value::Grid(r, c, x) = self.value(e).ok()? else { return None };
                (1..=size_at(&r, at)?).map(|i| (1..=size_at(&c, at)?).map(|j| x.exact(&at.clone().with(I, i).with(J, j))).collect()).collect()
            }
            Expr::Neg(a) => each(self.grid(a, at)?, Rat::int(-1)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.grid(a, at)?, self.grid(b, at)?);
                let b = if *op == BinOp::Sub { each(b, Rat::int(-1))? } else { b };
                a.iter().zip(&b).map(|(r, s)| r.iter().zip(s).map(|(x, y)| x.add(*y)).collect()).collect()
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let numbers = (!self.holds(a), !self.holds(b));
                let (a, b) = (self.grid(a, at)?, self.grid(b, at)?);
                match numbers {
                    (true, _) => each(b, a[0][0]),
                    (_, true) => each(a, b[0][0]),
                    _ => a.iter().map(|r| (0..b.first()?.len()).map(|j| r.iter().zip(&b).try_fold(Rat::ZERO, |s, (x, row)| s.add(x.mul(row[j])?))).collect()).collect(),
                }
            }
            Expr::Bin(BinOp::Div, a, b) => each(self.grid(a, at)?, self.grid(b, at)?[0][0].inv()?),
            Expr::Bin(BinOp::Pow, a, _) => {
                let a = self.grid(a, at)?;
                Some((0..a.first()?.len()).map(|j| a.iter().map(|r| r[j]).collect()).collect())
            }
            Expr::Op { op, args } if op == "transpose" => self.grid(&Expr::Bin(BinOp::Pow, Box::new(args[0].clone()), Box::new(Expr::Var("T".into()))), at),
            Expr::Op { op, args } if op == "rank" => Some(vec![vec![Rat::int(rank_of(self.grid(&args[0], at)?)? as i128)]]),
            _ => None,
        }
    }

    /// 階数が（十分に大きいところで）s: s と、その小行列のある大きさ。成分が大きさによらず、文字も無いときだけ
    fn rank(&self, r: &Size, c: &Size, x: &T) -> Option<(usize, bool)> {
        let s = det::separate(&self.tab, &self.plain(x)?)?.0.len();
        let mut names = Vec::new();
        x.letters(&mut names);
        let nested = names.iter().all(|v| [I, J].contains(&v.as_str())) && !x.any(&|t| matches!(t, T::Seq(..)));
        let at = |n: usize| core::entries(x, n as i64, n as i64, n as i64).and_then(rank_of);
        // 1 次から s 次まで、左上の小行列の階数がそのまま増えれば、どの m×n でも min(m, n, s)
        let _ = (r, c);
        Some((s, nested && (1..=s).all(|n| at(n) == Some(n))))
    }
}

const LOST: &str = "m, n が文字のままの積は、場合分けの無い成分（i+j・ij など）で、和が閉じた式になるときだけ計算します";

fn rank_of(a: Vec<Vec<Rat>>) -> Option<usize> {
    let (rows, cols) = (a.len(), a.first().map_or(0, Vec::len));
    let mut a = a;
    let mut rank = 0;
    for c in 0..cols {
        let Some(r) = (rank..rows).find(|r| !a[*r][c].is_zero()) else { continue };
        a.swap(r, rank);
        let inv = a[rank][c].inv()?;
        let top = a[rank].clone();
        for row in a.iter_mut().skip(rank + 1) {
            let f = row[c].mul(inv)?.neg();
            for (x, y) in row.iter_mut().zip(&top) {
                *x = x.add(f.mul(*y)?)?;
            }
        }
        rank += 1;
    }
    Some(rank)
}

fn shown_number(r: &Rat) -> String {
    if r.d == 1 { r.n.to_string() } else { format!("{}/{}", r.n, r.d) }.replace('-', "−")
}

/// 行の答え（長方形の行列族を文字のまま使う行でなければ None）
pub(super) fn answer(book: &Book, line: &str) -> Option<Result<Shown, String>> {
    if !book.families.iter().any(|f| f.sizes.len() == 2) {
        return None;
    }
    let s = Scan::new(line)?;
    let used: Vec<&Family> = book.families.iter().filter(|f| f.sizes.len() == 2 && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if *v == f.name) && s.tok(k + 1) == Some(&Tok::Sub))).collect();
    if used.is_empty() {
        return None;
    }
    let marks: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym(_) | Tok::Comma))).collect();
    let r = Reader { book, tab: book.table(), letters: Vec::new() };
    let read = |t: &str| book.parse(t);
    let mut out = match marks.as_slice() {
        [] => single(&r, &read(line)?),
        [k] => {
            let (a, b) = (read(&s.chars(0, s.start(*k)))?, read(&s.chars(s.end(*k), s.len()))?);
            let rel = match s.tok(*k)? { Tok::Rel(x) => Some(*x), Tok::Sym('≠') => None, _ => return None };
            relation(r, &a, &b, rel)
        }
        _ => return None,
    };
    if let Ok(s) = &mut out {
        s.uses = used.iter().map(|f| f.name.clone()).collect();
    }
    Some(out)
}

/// 式の中の、値の決まっていない大きさの文字
fn letters(r: &Reader, exprs: &[&Expr]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in exprs {
        let names = RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Index { index, .. } = x {
                let mut own = Vec::new();
                index.collect_vars(&mut own);
                names.borrow_mut().extend(own);
            }
            None
        });
        out.extend(names.into_inner());
    }
    out.retain(|v| !r.book.params.contains_key(v));
    out.sort();
    out.dedup();
    out
}

fn single(r: &Reader, e: &Expr) -> Result<Shown, String> {
    let mut s = Shown::default();
    let name = |v: &str| v.to_string();
    match r.value(e)? {
        Value::Grid(p, q, x) => {
            s.kind = format!("{} × {} の行列（どの大きさでも）", size_shown(&p), size_shown(&q));
            let f = r.plain(&x).ok_or("成分の式は、簡単な形にまとまりません")?;
            let own = |v: &str| match v { I => "i".into(), J => "j".into(), v => name(v) };
            s.latex = format!(r"\left({}\right)_{{1\le i\le {},\ 1\le j\le {}}}", core::closed::latex(&r.tab, &f, &own), size_shown(&p).replace('−', "-"), size_shown(&q).replace('−', "-"));
        }
        Value::Num(_) => return Err("長方形の行列の入った式だけを読みます".into()),
        Value::Rank(b) => {
            let (p, q, x) = &*b;
            let (k, exact) = r.rank(p, q, x).ok_or("階数は、成分が「i だけの式 × j だけの式」の和に分かれるときだけ、文字のまま分かります")?;
            let (p, q) = (size_shown(p), size_shown(q));
            if exact {
                s.kind = format!("階数は {p} と {q} と {k} のいちばん小さいもの");
                s.latex = if k == 1 { "1".into() } else { format!(r"\min({p},{q},{k})") };
            } else {
                s.kind = format!("階数は {k} 以下（ちょうどいくつかは決められません）");
            }
            s.notes.push(format!("規則: 成分が「i だけの式 × j だけの式」{k} 個の和に分かれる"));
        }
    }
    Ok(s)
}

/// 両辺の比べ。`rel` が None なら ≠
fn relation(mut r: Reader, a: &Expr, b: &Expr, rel: Option<Rel>) -> Result<Shown, String> {
    r.letters = letters(&r, &[a, b]);
    if r.letters.len() > 3 {
        return Err("大きさの文字は 3 つまでにしてください".into());
    }
    let ranked = |e: &Expr| matches!(e, Expr::Op { op, .. } if op == "rank");
    if !matches!(rel, None | Some(Rel::Eq)) && !ranked(a) && !ranked(b) {
        return Err("行列どうしは、= か ≠ で比べてください".into());
    }
    let values = (r.value(a), r.value(b));
    // 大きさの合わない式は、比べる前に言う
    for v in [&values.0, &values.1] {
        if let Err(e) = v {
            if !e.starts_with(LOST) && !e.starts_with("この式は") {
                return Err(e.clone());
            }
        }
    }
    if let (Ok(Value::Grid(p, q, _)), Ok(Value::Grid(u, v, _))) = (&values.0, &values.1) {
        if (p, q) != (u, v) {
            return Err(format!("{}×{} の行列と {}×{} の行列は比べられません", size_shown(p), size_shown(q), size_shown(u), size_shown(v)));
        }
    }
    let holds = |x: &Rat, y: &Rat| -> bool {
        let order = (x.n * y.d).cmp(&(y.n * x.d));
        match rel { None => order.is_ne(), Some(Rel::Eq) => order.is_eq(), Some(Rel::Lt) => order.is_lt(), Some(Rel::Le) => order.is_le(), Some(Rel::Gt) => order.is_gt(), Some(Rel::Ge) => order.is_ge() }
    };
    let mut s = Shown::default();
    let names = r.letters.join(", ");
    // 小さい大きさの全部で
    let mut lost = false;
    let mut equal = None;
    for k in 0..TRIED.pow(r.letters.len() as u32) {
        let at: Vec<(&str, i64)> = r.letters.iter().enumerate().map(|(j, v)| (v.as_str(), 1 + k / TRIED.pow(j as u32) % TRIED)).collect();
        let env = Env::new(&at);
        let where_ = at.iter().map(|(v, k)| format!("{v} = {k}")).collect::<Vec<_>>().join("、");
        let (Some(x), Some(y)) = (r.grid(a, &env), r.grid(b, &env)) else {
            lost = true;
            continue;
        };
        // 行列 = 0
        let zero = |m: &[Vec<Rat>]| m.len() == 1 && m[0].len() == 1 && m[0][0].is_zero();
        let y = if zero(&y) { vec![vec![Rat::ZERO; x[0].len()]; x.len()] } else { y };
        if x.len() != y.len() || x[0].len() != y[0].len() {
            return Err("行列と数は比べられません".into());
        }
        let cells = || x.iter().flatten().zip(y.iter().flatten()).enumerate();
        if rel.is_none() {
            // ≠ は、どこか 1 つの成分が違えばよい
            if cells().all(|(_, (x, y))| x == y) {
                equal = Some(where_);
                break;
            }
            continue;
        }
        if let Some((k, (p, q))) = cells().find(|(_, (x, y))| !holds(x, y)) {
            let cols = x[0].len();
            let place = if x.len() * cols == 1 { String::new() } else { format!(" の ({}, {}) 成分", k / cols + 1, k % cols + 1) };
            s.kind = format!("成り立たない（偽）。{where_}{place}（左 {}、右 {}）で違います", shown_number(p), shown_number(q));
            return Ok(s);
        }
    }
    if let Some(at) = equal {
        s.kind = format!("成り立たない（偽）。{at} では等しい");
        return Ok(s);
    }
    let proved = !lost && rel.is_some() && match &values {
        (Ok(Value::Grid(_, _, x)), Ok(Value::Grid(_, _, y))) => rel == Some(Rel::Eq) && r.plain(&T::Add(vec![x.clone(), T::Mul(vec![num(-1), y.clone()])])).is_some_and(|f| r.tab.is_zero(&f)),
        (Ok(Value::Rank(g)), Ok(Value::Num(y))) => {
            // 階数 s は、min(m, n, s)。1 × 1 から s × s までは上で比べたので、残りは s のところ
            let (p, q, x) = &**g;
            match (r.rank(p, q, x), y.exact(&Env::new(&[]))) {
                (Some((k, exact)), Some(y)) => {
                    let k = Rat::int(k as i128);
                    match rel {
                        Some(Rel::Le | Rel::Lt) => holds(&k, &y),
                        Some(_) => exact && holds(&k, &y),
                        None => false,
                    }
                }
                _ => false,
            }
        }
        _ => false,
    };
    s.kind = if proved {
        format!("成り立つ（真）。どの {names} でも")
    } else {
        format!("{names} = 1〜{TRIED} では成り立ちますが、どの大きさでもとは言えません（決められません）")
    };
    Ok(s)
}
