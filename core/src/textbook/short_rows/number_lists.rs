//! 数の並び $x=(x_0,\dots,x_{N-1})$ の離散フーリエ変換・逆変換・たたみ込み。
//!
//! | 書き方 | 読み方 |
//! |---|---|
//! | $\hat x_k=\sum_{n=0}^{N-1}x_ne^{-2\pi ikn/N}$ | 書いた和のとおり（番号は 0 から）。$\hat x_1$・$\hat x$ は、その値 |
//! | `\operatorname{dft}(x)`・`\operatorname{idft}(x)` | 上の和と、$x_n=\frac1N\sum_k\hat x_ke^{2\pi ikn/N}$ |
//! | $(x*y)_n=\sum_mx_my_{n-m}$・$x\ast y$ | 巡回でないたたみ込み（多項式の積の係数）。並びの外は 0 |
//! | $x\circledast y$・$\sum_mx_my_{(n-m)\bmod N}$ | 巡回のたたみ込み |
//!
//! - 値は式のまま計算する（$e^{-\pi i/2}=-i$）。個数が多くて式で書けないときだけ、近似と書いて数で出す
//! - $a*b$ だけの行は、たたみ込みと決める行（$(a*b)_n=\dots$）が無ければ、今までどおり内積

use super::{answered, shown, Edit};
use crate::complex_rows::{self, Page, Told};
use crate::exact::num;
use crate::exact::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};

/// 式のまま変換する個数の限り（これより多ければ近似）
const EXACT: usize = 24;
/// 変換する個数の限り（近似でも、個数の 2 乗の手間）
const MOST: usize = 2048;
/// この段だけの関数の名前
const CALLS: [&str; 7] = ["dft", "idft", "fft", "ifft", "convolved", "cyclic", "item"];

thread_local! {
    /// 値の組に直した行 `X=((3),…)` と、もとの行 `X=dft(x)` が使っていた名前
    static MADE: std::cell::RefCell<Vec<(String, Vec<String>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[derive(Debug, Clone)]
enum Val {
    Num(Term),
    List(Vec<Term>),
}

/// 番号ごとの式で決めた並び $\hat x_k=\dots$
struct Series {
    line: String,
    name: String,
    letter: String,
    right: Expr,
    /// 番号の個数（0 から）
    count: usize,
}

struct Calc<'a> {
    page: &'a Page<'a>,
    lists: Vec<(String, Vec<Term>)>,
    series: Vec<Series>,
    /// $(x*y)_n=\dots$ の行の、左右の並びと、番号ごとの式
    product: Option<(String, [String; 2], Series)>,
    /// 並びの番号の始まり
    base: i64,
    used: std::cell::RefCell<Vec<String>>,
    notes: std::cell::RefCell<Vec<String>>,
    done: std::cell::RefCell<std::collections::HashMap<(String, i64), Term>>,
}

/// 組 `(1,2,3)` の成分の文
fn tuple(text: &str) -> Option<Vec<String>> {
    let s = Scan::new(text.trim())?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0)? + 1 == s.len_tokens()).then_some(())?;
    let v = s.arguments(0, s.len_tokens() - 1);
    (v.len() > 1 && !text.contains('…')).then_some(v)
}

/// 項の終わりの字句 `end` から左へ、1 つの相手（名前・括弧・呼び出し）の始まり
fn before(s: &Scan, end: usize) -> Option<usize> {
    match s.tok(end)? {
        Tok::Var(_) => Some(end),
        Tok::RParen => {
            let open = (0..end).find(|k| s.close(*k) == Some(end))?;
            Some(if open > 0 && matches!(s.tok(open - 1), Some(Tok::Var(_))) { open - 1 } else { open })
        }
        _ => None,
    }
}

fn after(s: &Scan, from: usize) -> Option<usize> {
    match s.tok(from)? {
        Tok::Var(_) if s.tok(from + 1) == Some(&Tok::LParen) => s.close(from + 1),
        Tok::Var(_) => Some(from),
        Tok::LParen => s.close(from),
        _ => None,
    }
}

impl Calc<'_> {
    /// 並びの値の式か（文の形で）
    fn listy(&self, text: &str) -> bool {
        let t = crate::views::set_of_sets::bare(text.trim());
        tuple(text).is_some()
            || crate::views::set_of_sets::name_of(t).is_some_and(|n| self.lists.iter().any(|l| l.0 == n) || self.series.iter().any(|l| l.name == n))
            || Scan::new(t).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if CALLS.contains(&v.as_str())) || s.names().iter().any(|n| self.lists.iter().any(|l| l.0 == *n)) && t.contains(['⊛', '+', '-']) || t.contains("@cyclic"))
    }

    /// 印の付いた名前の項 `{hat_x}_1` を `{hat_x}_(1)` に（字句に分けるとき、名前の中の _ と番号の _ が混ざらないように）
    fn bracketed(&self, line: &str) -> String {
        let mut out = line.to_string();
        for n in self.lists.iter().map(|l| &l.0).chain(self.series.iter().map(|s| &s.name)).filter(|n| n.contains('_')) {
            let head = format!("{{{n}}}_");
            let mut from = 0;
            while let Some(k) = out[from..].find(&head).map(|k| from + k + head.len()) {
                let digits = out[k..].bytes().take_while(u8::is_ascii_digit).count();
                if digits > 0 {
                    out = format!("{}({}){}", &out[..k], &out[k..k + digits], &out[k + digits..]);
                }
                from = k;
            }
        }
        out
    }

    /// ∗・⊛・`@falling(…,n)` を、この段の関数の呼び出しに直した文
    fn opened(&self, line: &str) -> String {
        let mut text = self.bracketed(line);
        for _ in 0..40 {
            let Some(s) = Scan::new(&text) else { return text };
            let n = s.len_tokens();
            let mut next = None;
            for k in 0..n {
                let (name, always) = match s.tok(k) {
                    Some(Tok::Ast) => ("convolved", true),
                    Some(Tok::Op(o)) if o == "cyclic" => ("cyclic", true),
                    Some(Tok::Star) => ("convolved", false),
                    _ => continue,
                };
                let (Some(a), Some(b)) = (k.checked_sub(1).and_then(|e| before(&s, e)), after(&s, k + 1)) else { continue };
                let (l, r) = (s.chars(s.start(a), s.end(k - 1)), s.chars(s.start(k + 1), s.end(b)));
                if !self.listy(&l) || !self.listy(&r) {
                    continue;
                }
                // ふつうの * は、決めた行があるか、番号を付けた (a*b)_2 だけ
                let same = self.product.as_ref().is_some_and(|p| p.1[0] == l.trim() && p.1[1] == r.trim());
                let inside = a >= 2 && matches!(s.tok(a - 2), Some(Tok::Op(o)) if o == "falling") && s.tok(b + 1) == Some(&Tok::Comma);
                if !always && !same && !inside {
                    continue;
                }
                next = Some(format!("{}{{{name}}}({l},{r}){}", s.chars(0, s.start(a)), s.chars(s.end(b), s.len())));
                break;
            }
            if next.is_none() {
                for k in 0..n {
                    // dft(a)_1 は `{dft} @falling(a,1)`
                    if let (Some(Tok::Var(v)), Some(Tok::Op(o))) = (s.tok(k), s.tok(k + 1)) {
                        if o == "falling" && CALLS.contains(&v.as_str()) {
                            if let Some(end) = s.close(k + 2) {
                                let a = s.arguments(k + 2, end);
                                if let Some((i, rest)) = a.split_last().filter(|x| !x.1.is_empty()) {
                                    next = Some(format!("{}{{item}}({{{v}}}({}),{i}){}", s.chars(0, s.start(k)), rest.join(","), s.chars(s.end(end), s.len())));
                                    break;
                                }
                            }
                        }
                    }
                    if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "falling") {
                        continue;
                    }
                    let Some(end) = s.close(k + 1) else { continue };
                    let v = s.arguments(k + 1, end);
                    if v.len() == 2 && self.listy(&v[0]) {
                        next = Some(format!("{}{{item}}({},{}){}", s.chars(0, s.start(k)), v[0], v[1], s.chars(s.end(end), s.len())));
                        break;
                    }
                }
            }
            match next {
                Some(t) => text = t,
                None => return text,
            }
        }
        text
    }

    fn names(&self) -> Vec<String> {
        let mut v = crate::expand::names();
        v.extend(CALLS.iter().map(|c| c.to_string()));
        v
    }

    fn parse(&self, text: &str) -> Result<(Vec<Expr>, Vec<Rel>), String> {
        let v = crate::parser::parse_system_with(&self.opened(text), &self.names()).map_err(|e| e.to_string())?;
        <[crate::parser::Chain; 1]>::try_from(v).map(|[c]| (c.exprs, c.rels)).map_err(|_| "1 つの式か等式にしてください".into())
    }

    fn note(&self, t: &str) {
        let mut n = self.notes.borrow_mut();
        if !n.iter().any(|x| x == t) {
            n.push(t.into());
        }
    }

    fn mark(&self, n: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == n) {
            u.push(n.into());
        }
    }

    /// 番号の付いた名前 `x1`・`hat_x1` の、並びの名前と番号
    fn numbered(&self, v: &str) -> Option<(String, i64)> {
        let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
        let k = v[base.len()..].parse().ok()?;
        let base = base.trim_end_matches('_');
        (self.lists.iter().any(|l| l.0 == base) || self.series.iter().any(|l| l.name == base)).then(|| (base.to_string(), k))
    }

    /// 並び `name` の番号 `k` の項
    fn item(&self, name: &str, k: i64, outside: bool) -> Result<Term, String> {
        self.mark(name);
        if let Some((_, v)) = self.lists.iter().find(|l| l.0 == name) {
            return match usize::try_from(k - self.base).ok().and_then(|k| v.get(k)) {
                Some(t) => Ok(t.clone()),
                None if outside => Ok(Term::zero()),
                None => Err(format!("{} は {} 個の並びなので、{k} 番目はありません（番号は {} から {} まで）", shown(name), v.len(), self.base, self.base + v.len() as i64 - 1)),
            };
        }
        let s = self.series.iter().find(|s| s.name == name).ok_or("並びがありません")?;
        self.at(s, k)
    }

    fn at(&self, s: &Series, k: i64) -> Result<Term, String> {
        let key = (s.name.clone(), k);
        if let Some(t) = self.done.borrow().get(&key) {
            return Ok(t.clone());
        }
        let Val::Num(t) = self.value(&s.right, &[(s.letter.clone(), k)])? else { return Err("番号ごとの値が、数になりません".into()) };
        let t = complex_rows::neat(&t);
        self.done.borrow_mut().insert(key, t.clone());
        Ok(t)
    }

    fn all(&self, s: &Series) -> Result<Vec<Term>, String> {
        (0..s.count as i64).map(|k| self.at(s, k)).collect()
    }

    fn whole(&self, e: &Expr, env: &[(String, i64)]) -> Result<i64, String> {
        match self.value(e, env)? {
            Val::Num(t) => t.as_rat().and_then(num::as_int).and_then(|v| i64::try_from(v).ok()).ok_or_else(|| "番号が整数になりません".into()),
            Val::List(_) => Err("番号は整数 1 つにしてください".into()),
        }
    }

    fn value(&self, e: &Expr, env: &[(String, i64)]) -> Result<Val, String> {
        use Val::{List, Num};
        let two = |a: &Expr, b: &Expr| Ok::<_, String>((self.value(a, env)?, self.value(b, env)?));
        let each = |a: &[Term], b: &[Term], f: &dyn Fn(Term, Term) -> Term| {
            if a.len() != b.len() {
                return Err(format!("並びの個数が違います（{} 個と {} 個）", a.len(), b.len()));
            }
            Ok(List(a.iter().zip(b).map(|(x, y)| f(x.clone(), y.clone())).collect()))
        };
        Ok(match e {
            Expr::Var(v) => {
                if let Some(k) = env.iter().rev().find(|x| x.0 == *v) {
                    return Ok(Num(Term::int(k.1)));
                }
                if let Some((_, l)) = self.lists.iter().find(|l| l.0 == *v) {
                    self.mark(v);
                    return Ok(List(l.clone()));
                }
                if let Some(s) = self.series.iter().find(|l| l.name == *v) {
                    self.mark(v);
                    return Ok(List(self.all(s)?));
                }
                if let Some((n, k)) = self.numbered(v) {
                    return Ok(Num(self.item(&n, k, false)?));
                }
                // \omega=e^{-2\pi i/4} と式で書いたスライダーは、小数でなく式の値で
                if self.page.params.contains_key(v) {
                    if let Some(t) = crate::exact::convert::written_term(v, self.page.params) {
                        self.mark(v);
                        return Ok(Num(t));
                    }
                }
                Num(self.outside(e, env)?)
            }
            Expr::Const(Constant::I) => Num(env.iter().rev().find(|x| x.0 == "i").map_or(Term::Atom(Atom::I), |x| Term::int(x.1))),
            Expr::Num(_) | Expr::Const(_) => Num(self.outside(e, env)?),
            Expr::Index { name, index } if self.lists.iter().any(|l| l.0 == *name) || self.series.iter().any(|l| l.name == *name) => {
                let k = self.whole(index, env)?;
                // x_m y_{n-m} の、並びの外は 0
                let far = matches!(&**index, Expr::Bin(BinOp::Sub, _, b) if !matches!(**b, Expr::Num(_))) || env.iter().any(|x| x.0 == "#far");
                Num(self.item(name, k, far)?)
            }
            Expr::Tuple(v) => List(v.iter().map(|a| match self.value(a, env)? { Num(t) => Ok(t), List(_) => Err("並びの中の並びは読めません".to_string()) }).collect::<Result<_, _>>()?),
            Expr::Neg(a) => match self.value(a, env)? {
                Num(t) => Num(neg(t)),
                List(v) => List(v.into_iter().map(neg).collect()),
            },
            Expr::Bin(op, a, b) => match (op, two(a, b)?) {
                (BinOp::Add, (Num(a), Num(b))) => Num(add(vec![a, b])),
                (BinOp::Sub, (Num(a), Num(b))) => Num(sub(a, b)),
                (BinOp::Mul, (Num(a), Num(b))) => Num(mul(vec![a, b])),
                (BinOp::Div, (Num(_), Num(b))) if b.is_zero() => return Err("0 で割る所があります".into()),
                (BinOp::Div, (Num(a), Num(b))) => Num(div(a, b)),
                (BinOp::Pow, (Num(a), Num(b))) => Num(pow(a, b)),
                (BinOp::Add, (List(a), List(b))) => each(&a, &b, &|x, y| add(vec![x, y]))?,
                (BinOp::Sub, (List(a), List(b))) => each(&a, &b, &sub)?,
                (BinOp::Mul, (List(a), List(b))) => {
                    self.note("並びどうしの積は、成分ごとの積と読みました");
                    each(&a, &b, &|x, y| mul(vec![x, y]))?
                }
                (BinOp::Mul, (Num(c), List(v)) | (List(v), Num(c))) => List(v.into_iter().map(|x| mul(vec![c.clone(), x])).collect()),
                (BinOp::Div, (List(v), Num(c))) if !c.is_zero() => List(v.into_iter().map(|x| div(x, c.clone())).collect()),
                _ => return Err("並びのこの計算は読めません".into()),
            },
            Expr::Call(f, args) => {
                let mut v = Vec::new();
                for a in args {
                    match self.value(a, env)? {
                        Num(t) => v.push(complex_rows::neat(&t)),
                        List(l) if args.len() == 1 && matches!(f, Func::Conj | Func::Re | Func::Im | Func::Abs) => {
                            return Ok(List(l.into_iter().map(|t| complex_rows::neat(&simple_call(*f, complex_rows::neat(&t)))).collect()));
                        }
                        List(_) => return Err("この関数に並びは渡せません".into()),
                    }
                }
                Num(if let [one] = v.as_slice() { simple_call(*f, one.clone()) } else { call(*f, v) })
            }
            Expr::Apply { name, primes: 0, args } if CALLS.contains(&name.as_str()) => {
                let list = |e: &Expr| match self.value(e, env)? {
                    List(v) => Ok(v),
                    Num(_) => Err(format!("{} には、数の並び (a, b, …) を渡してください", name)),
                };
                // dft(1,0,0,0): 並びの成分を、そのまま引数に書いた形
                let whole;
                let args = if matches!(name.as_str(), "dft" | "idft" | "fft" | "ifft") && args.len() > 1 {
                    whole = [Expr::Tuple(args.clone())];
                    &whole[..]
                } else {
                    args.as_slice()
                };
                match (name.as_str(), args) {
                    ("dft" | "fft", [a]) => List(transform(&list(a)?, false)?),
                    ("idft" | "ifft", [a]) => List(transform(&list(a)?, true)?),
                    ("convolved", [a, b]) => {
                        let (a, b) = (list(a)?, list(b)?);
                        if let Some((_, own, s)) = &self.product {
                            if matches!((&args[0], &args[1]), (Expr::Var(p), Expr::Var(q)) if *p == own[0] && *q == own[1]) {
                                return Ok(List(self.all(s)?));
                            }
                        }
                        self.note("∗ は、巡回でないたたみ込み (x ∗ y)ₙ = Σₘ xₘ yₙ₋ₘ と読みました（並びの外は 0。巡回なら ⊛）");
                        List(convolve(&a, &b, a.len() + b.len() - 1))
                    }
                    ("cyclic", [a, b]) => {
                        let (a, b) = (list(a)?, list(b)?);
                        if a.len() != b.len() {
                            return Err(format!("巡回のたたみ込みは、個数の同じ並びどうしにしてください（{} 個と {} 個。短い方に 0 を足すと、個数がそろいます）", a.len(), b.len()));
                        }
                        self.note("⊛ は、巡回のたたみ込み Σₘ xₘ y₍ₙ₋ₘ₎ mod N と読みました（巡回でないものは ∗）");
                        List(convolve(&a, &b, a.len()))
                    }
                    ("item", [a, k]) => {
                        let v = list(a)?;
                        let k = self.whole(k, env)?;
                        self.note("変換・たたみ込みの番号は 0 から数えます");
                        Num(usize::try_from(k).ok().and_then(|k| v.get(k)).cloned().ok_or_else(|| format!("{} 個の並びなので、{k} 番目はありません（番号は 0 から {} まで）", v.len(), v.len() - 1))?)
                    }
                    _ => return Err(format!("{name} の引数の数が違います")),
                }
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => {
                let (a, b) = (self.whole(&args[0], env)?, self.whole(&args[1], env)?);
                if b.saturating_sub(a) >= MOST as i64 {
                    return Err("和の項が多すぎます".into());
                }
                let mut env = env.to_vec();
                if a <= 0 && product_of_shifted(body, var) {
                    env.push(("#far".into(), 0));
                }
                env.push((var.clone(), 0));
                let mut all = Vec::new();
                for k in a..=b {
                    env.last_mut().expect("番号").1 = k;
                    match self.value(body, &env)? {
                        Num(t) => all.push(t),
                        List(_) => return Err("並びの和は読めません".into()),
                    }
                }
                Num(if op == "sum" { add(all) } else { mul(all) })
            }
            // Σ_m x_m y_{n-m}（範囲を書いていない）: 並びの番号の全部
            Expr::Op { op, args } if op == "sumset" && matches!(args.as_slice(), [Expr::Var(_), Expr::Cond(c), _] if **c == crate::parser::Formula::True) => {
                let [Expr::Var(var), _, body] = args.as_slice() else { return Err("和の書き方が読めません".into()) };
                if !product_of_shifted(body, var) {
                    return Err("範囲の無い Σ は、x_m y_{n−m} の形のたたみ込みだけ読めます（範囲を書いてください）".into());
                }
                let most = self.lists.iter().map(|l| l.1.len()).max().unwrap_or(0) as i64;
                let mut env = env.to_vec();
                env.push(("#far".into(), 0));
                env.push((var.clone(), 0));
                let mut all = Vec::new();
                for k in self.base..self.base + most {
                    env.last_mut().expect("番号").1 = k;
                    if let Num(t) = self.value(body, &env)? {
                        all.push(t);
                    }
                }
                Num(add(all))
            }
            _ => Num(self.outside(e, env)?),
        })
    }

    /// 並びの入らない式
    fn outside(&self, e: &Expr, env: &[(String, i64)]) -> Result<Term, String> {
        let put = |v: &str| env.iter().rev().find(|x| x.0 == v).map(|x| Expr::Num(x.1 as f64));
        let e = e.substitute(&put);
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        for v in free {
            if !self.page.params.contains_key(&v) && !crate::expand::is_defined(&v) {
                return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
            }
            self.mark(&v);
        }
        complex_rows::term_of(&e, &[], self.page.params)
    }

    fn told(&self) -> Told {
        let mut t = Told::default();
        self.notes.borrow().iter().for_each(|n| t.note(n.clone()));
        t.uses(self.used.borrow().iter().cloned());
        t
    }
}

fn simple_call(f: Func, t: Term) -> Term {
    match (f, crate::exact::term::re_im(&t)) {
        (Func::Conj, Some((a, b))) => sub(a, mul(vec![b, Term::Atom(Atom::I)])),
        (Func::Re, Some((a, _))) => a,
        (Func::Im, Some((_, b))) => b,
        (Func::Abs, Some((a, b))) if !b.is_zero() => pow(complex_rows::neat(&add(vec![pow(a, Term::int(2)), pow(b, Term::int(2))])), Term::rat(1, 2)),
        _ => call(f, vec![t]),
    }
}

/// $x_my_{n-m}$ の形の積か（番号 `var` を引く番号がある）
fn product_of_shifted(body: &Expr, var: &str) -> bool {
    let (shifted, plain) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    body.rewrite(&|e| {
        if let Expr::Index { index, .. } = e {
            let inner = match &**index {
                Expr::Call(Func::Mod, v) => &v[0],
                i => i,
            };
            match inner {
                Expr::Bin(BinOp::Sub, _, b) if b.uses_var(var) => shifted.set(true),
                e if e.uses_var(var) => plain.set(true),
                _ => {}
            }
        }
        None
    });
    shifted.get() && plain.get()
}

/// 番号 0〜`count`−1 のたたみ込み（`count` で番号を巻く）
fn convolve(a: &[Term], b: &[Term], count: usize) -> Vec<Term> {
    let mut out: Vec<Vec<Term>> = vec![Vec::new(); count];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[(i + j) % count].push(mul(vec![x.clone(), y.clone()]));
        }
    }
    out.into_iter().map(|v| complex_rows::neat(&add(v))).collect()
}

/// $\sum_nx_n\omega^{kn}$（$\omega=e^{\mp2\pi i/N}$）。逆変換は $N$ で割る
fn transform(x: &[Term], back: bool) -> Result<Vec<Term>, String> {
    let n = x.len() as i64;
    if x.len() > EXACT {
        return Err(format!("{} 個の変換は、式のままでは長すぎます", x.len()));
    }
    // 1 の N 乗根を先に
    let root: Vec<Term> = (0..n)
        .map(|k| {
            let turn = mul(vec![Term::rat(if back { 2 * k } else { -2 * k }, n as u64), Term::Atom(Atom::Pi), Term::Atom(Atom::I)]);
            complex_rows::neat(&pow(Term::Atom(Atom::E), turn))
        })
        .collect();
    Ok((0..n)
        .map(|k| {
            let s = add(x.iter().enumerate().map(|(j, t)| mul(vec![t.clone(), root[(k * j as i64 % n) as usize].clone()])).collect());
            complex_rows::neat(&crate::exact::commands::expand(&if back { mul(vec![Term::rat(1, n as u64), s]) } else { s }))
        })
        .collect())
}

/// 多い個数の変換の、近似の値
fn numeric(x: &[num_complex::Complex64], back: bool) -> Vec<num_complex::Complex64> {
    let n = x.len();
    let sign = if back { 1.0 } else { -1.0 };
    let root: Vec<_> = (0..n).map(|k| num_complex::Complex64::from_polar(1.0, sign * std::f64::consts::TAU * k as f64 / n as f64)).collect();
    (0..n).map(|k| x.iter().enumerate().map(|(j, v)| v * root[k * j % n]).sum::<num_complex::Complex64>() / if back { n as f64 } else { 1.0 }).collect()
}

/// 一覧の並びと、番号ごとの式
fn calc<'a>(page: &'a Page<'a>) -> Option<Calc<'a>> {
    let mut c = Calc { page, lists: Vec::new(), series: Vec::new(), product: None, base: 1, used: Default::default(), notes: Default::default(), done: Default::default() };
    // 同じ名前の行が 2 つあれば、番号ごとの和の行が定義（\hat x_k=\sum… と \hat x=(1,-i,-1,i) の、後のほうは等式）。
    // ただし、和をたどると自分に戻る逆変換の行 x_n=\frac1N\sum\hat x_k… は等式で、並び x=(…) が定義。行の順は、画面では決まらない
    let named = |l: &String| -> Option<String> {
        let (a, _) = l.split_once('=')?;
        crate::views::set_of_sets::name_of(a).or_else(|| match Scan::new(a.trim())? {
            s if s.tok(1) == Some(&Tok::Sub) && s.close(2)? + 1 == s.len_tokens() => if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None },
            _ => None,
        })
    };
    let sums = |n: &str| -> Option<Vec<String>> {
        page.lines.iter().filter(|m| m.contains("@sum") && named(m).as_deref() == Some(n) && m.split_once('=').is_some_and(|(a, _)| a.contains("_("))).find_map(|m| Scan::new(m.split_once('=')?.1).map(|s| s.names()))
    };
    let derived = |n: &str| {
        let Some(mut open) = sums(n) else { return false };
        let mut seen: Vec<String> = Vec::new();
        while let Some(m) = open.pop() {
            if m == n {
                return false;
            }
            if !seen.contains(&m) {
                // X=dft(x) のような行も
                for l in page.lines.iter().filter(|l| named(l).as_deref() == Some(m.as_str())) {
                    let before = MADE.with(|v| v.borrow().iter().rev().find(|x| x.0 == *l).map(|x| x.1.clone()));
                    let own = l.split_once('=').filter(|(_, b)| tuple(b).is_none()).and_then(|(_, b)| Scan::new(b)).map(|s| s.names());
                    open.extend(before.or(own).unwrap_or_default());
                }
                seen.push(m);
            }
        }
        true
    };
    let first = |n: &str, l: &String| page.lines.iter().find(|m| named(m).as_deref() == Some(n)) == Some(l);
    for l in &page.lines {
        let Some((a, b)) = l.split_once('=') else { continue };
        let (Some(n), Some(v)) = (crate::views::set_of_sets::name_of(a), tuple(b)) else { continue };
        if c.lists.iter().any(|x| x.0 == n) || derived(&n) || !first(&n, l) && sums(&n).is_none() {
            continue;
        }
        let terms: Option<Vec<Term>> = v.iter().map(|t| {
            let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
            let mut free = Vec::new();
            e.collect_vars(&mut free);
            // 点 (x, y) のような、数でない組は並びでない
            if free.iter().any(|v| !page.params.contains_key(v) && !crate::expand::is_defined(v)) {
                return None;
            }
            complex_rows::term_of(&e, &[], page.params).ok()
        }).collect();
        if let Some(t) = terms.filter(|t| t.iter().all(Term::is_number)) {
            c.lists.push((n, t));
        }
    }
    let mut kept = Vec::new();
    for l in &page.lines {
        let Some((a, b)) = l.split_once('=') else { continue };
        let (b, range) = ranged(b);
        let b = paired(a, &b);
        let b = b.as_str();
        if !b.contains("@sum") || b.contains('=') && !b.contains("@sumset") || b.contains(['∈', '⇔', '⦃']) {
            continue;
        }
        let Some(s) = Scan::new(a.trim()) else { continue };
        let letter = |t: &str| (t.trim().chars().count() == 1 && t.trim().chars().all(char::is_alphabetic)).then(|| t.trim().to_string());
        // (x*y)_n = … は `@falling(x*y,n)`
        if matches!(s.tok(0), Some(Tok::Op(o)) if o == "falling") {
            let v = s.arguments(1, s.close(1)?);
            let [body, n] = v.as_slice() else { continue };
            let cut = body.split_once(['*', '⊛']).map(|(p, q)| [p.trim().to_string(), q.trim().to_string()]);
            let (Some(pair), Some(n)) = (cut, letter(n)) else { continue };
            let sizes: Option<Vec<usize>> = pair.iter().map(|p| c.lists.iter().find(|l| l.0 == *p).map(|l| l.1.len())).collect();
            let (Some(sizes), Ok(e)) = (sizes, crate::parser::parse_with(b, &crate::expand::names())) else { continue };
            // 番号を巻く書き方なら N 個
            let wraps = b.contains("mod") || b.contains("%%");
            let count = if wraps { sizes[0].max(sizes[1]) } else { sizes[0] + sizes[1] - 1 };
            c.base = 0;
            c.product = Some((l.clone(), pair, Series { line: l.clone(), name: "#product".into(), letter: n, right: e, count }));
            continue;
        }
        let (Some(Tok::Var(name)), Some(Tok::Sub), Some(Tok::LParen)) = (s.tok(0), s.tok(1), s.tok(2)) else { continue };
        if s.close(2)? + 1 != s.len_tokens() || page.params.contains_key(name) {
            continue;
        }
        let Some(k) = letter(&s.arguments(2, s.close(2)?).join(",")) else { continue };
        let range = match range {
            Some(t) => match upto(&t, &k, &c) {
                Some(n) => Some(n),
                None => continue,
            },
            None => None,
        };
        kept.push((l.clone(), name.clone(), k, b.to_string(), range));
    }
    for (line, name, letter, right, range) in kept {
        let Ok(e) = crate::parser::parse_with(&right, &crate::expand::names()) else { continue };
        // 0 から始まる和の中で、並びの項を使う式
        let used = |v: &Expr| {
            let hit = std::cell::Cell::new(false);
            v.rewrite(&|x| {
                if let Expr::Index { name, .. } = x {
                    hit.set(hit.get() || c.lists.iter().any(|l| l.0 == *name) || c.series.iter().any(|s| s.name == *name));
                }
                None
            });
            hit.get()
        };
        let count = std::cell::Cell::new(None);
        e.rewrite(&|x| {
            let sum = match x {
                Expr::Binder { op, var, args, body } => Some((op.as_str(), var, args.as_slice(), &**body)),
                Expr::Op { op, args } if op == "sumset" => match args.as_slice() {
                    [Expr::Var(v), Expr::Cond(_), body] => Some(("sumset", v, &args[..0], body)),
                    _ => None,
                },
                _ => None,
            };
            if let Some((op, var, args, body)) = sum {
                if !used(body) || count.get().is_some() {
                    return None;
                }
                let shifted = product_of_shifted(body, var);
                let sizes: Vec<usize> = c.lists.iter().filter(|l| {
                    let hit = std::cell::Cell::new(false);
                    body.rewrite(&|y| {
                        hit.set(hit.get() || matches!(y, Expr::Index { name, .. } if *name == l.0));
                        None
                    });
                    hit.get()
                }).map(|l| l.1.len()).collect();
                let linear = sizes.iter().sum::<usize>().saturating_sub(sizes.len().saturating_sub(1));
                let wraps = right.contains("mod") || right.contains("%%");
                match (op, args) {
                    ("sum", [lo, hi]) if c.whole(lo, &[]) == Ok(0) => {
                        let fixed = c.whole(hi, &[]).ok().filter(|h| (0..MOST as i64).contains(h)).map(|h| h as usize + 1);
                        count.set(if shifted && !wraps { Some(linear) } else { fixed });
                    }
                    ("sumset", _) if shifted => count.set(Some(if wraps { sizes.iter().copied().max().unwrap_or(0) } else { linear })),
                    _ => {}
                }
            }
            None
        });
        if let Some(count) = count.get().filter(|n| *n > 0).map(|n| range.unwrap_or(n)) {
            c.base = 0;
            c.series.push(Series { line, name, letter, right: e, count });
        }
    }
    Some(c)
}

/// 右辺の後ろに書いた番号の範囲 `…,0<=k<=3`・`… (k=0,1,…,3)` を外す
fn ranged(right: &str) -> (String, Option<String>) {
    let t = right.trim();
    if t.ends_with(')') {
        let hit = t.char_indices().filter(|(_, c)| *c == '(').find(|(at, _)| crate::views::set_of_sets::matching(&t[*at..]) == Some(t.len() - at - 1));
        if let Some((at, _)) = hit {
            let inner = &t[at + 1..t.len() - 1];
            if at > 0 && inner.contains(['=', '<']) && !inner.contains(['(', '@', '∈']) && !t[..at].ends_with(|c: char| c.is_alphabetic()) {
                return (t[..at].trim_end().trim_end_matches(',').to_string(), Some(inner.into()));
            }
        }
    }
    let v = super::pieces(t);
    match v.split_first() {
        Some((first, rest)) if !rest.is_empty() && first.contains("@sum") && rest[0].contains(['<', '=']) => (first.clone(), Some(rest.join(","))),
        _ => (right.into(), None),
    }
}

/// 番号の範囲 `0<=k<=3`・`0<=k<N`・`k=0,1,…,3`・`k=[0,1,2,3]` の個数（0 から始まるものだけ）
fn upto(range: &str, letter: &str, c: &Calc) -> Option<usize> {
    let t: String = range.chars().filter(|c| !c.is_whitespace()).collect();
    let (last, more) = if let Some(list) = t.strip_prefix(&format!("{letter}=")) {
        let list = list.trim_start_matches('[').trim_end_matches(']');
        let (first, _) = list.split_once(',')?;
        (first == "0").then_some(())?;
        (list.rsplit(',').next()?.to_string(), 1)
    } else {
        let rest = t.strip_prefix(&format!("0<={letter}<"))?;
        match rest.strip_prefix('=') {
            Some(r) => (r.to_string(), 1),
            None => (rest.to_string(), 0),
        }
    };
    let e = crate::parser::parse_with(&last, &crate::expand::names()).ok()?;
    let n = c.whole(&e, &[]).ok()? + more;
    usize::try_from(n).ok().filter(|n| (1..=MOST).contains(n))
}

/// $\sum_{i+j=n}u_iv_j$ を、番号 1 つの和 $\sum_iu_iv_{n-i}$ に
fn paired(head: &str, right: &str) -> String {
    let made = || -> Option<String> {
        let s = Scan::new(right)?;
        let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "sumset"))?;
        let end = s.close(k + 1)?;
        let inner = s.chars(s.end(k + 1), s.start(end));
        let (vars, cond) = inner.split_once(';')?;
        let vars: Vec<String> = vars.trim().trim_start_matches('(').trim_end_matches(')').split(',').map(|v| v.trim().to_string()).collect();
        let [i, j] = vars.as_slice() else { return None };
        let (sum, n) = cond.split_once('=')?;
        let sum: String = sum.chars().filter(|c| !c.is_whitespace()).collect();
        let n = n.trim();
        // 和の番号は、左辺の番号
        if n.chars().count() != 1 || !head.contains(n) || sum != format!("{i}+{j}") && sum != format!("{j}+{i}") {
            return None;
        }
        let body = s.chars(s.end(end), s.len());
        let b = Scan::new(&body)?;
        let (mut out, mut from) = (String::new(), 0);
        for x in super::spots(&b, j) {
            out.push_str(&b.chars(from, b.start(x)));
            let alone = x > 0 && b.tok(x - 1) == Some(&Tok::LParen) && b.tok(x + 1) == Some(&Tok::RParen);
            out.push_str(&if alone { format!("{n}-{i}") } else { format!("({n}-{i})") });
            from = b.end(x);
        }
        out.push_str(&b.chars(from, b.len()));
        Some(format!("{} @sumset({i}; ⊤){out}", s.chars(0, s.start(k))))
    };
    made().unwrap_or_else(|| right.into())
}

fn shape(v: &[Term]) -> (String, String) {
    // 丸めた小数のスライダーから出た、桁の長い分数は小数で
    let rough = |t: &Term| {
        let long = complex_rows::latex(t).split(|c: char| !c.is_ascii_digit()).any(|d| d.len() >= 12);
        if long { complex_rows::number(t).map(complex_rows::short) } else { None }
    };
    let words = v.iter().map(|t| rough(t).map_or_else(|| complex_rows::words(t), |s| format!("約 {s}"))).collect::<Vec<_>>().join(", ");
    let tex = v.iter().map(|t| rough(t).map_or_else(|| complex_rows::latex(t), |s| s.replace('−', "-"))).collect::<Vec<_>>().join(",\\ ");
    (format!("({words})"), format!("\\left({tex}\\right)"))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let any = |w: &str| page.lines.iter().any(|l| l.contains(w));
    let named = ["dft}", "fft}", "@cyclic"].iter().any(|w| any(w));
    let joined = any("⊛") && any("(");
    // 番号ごとの式 x_(k)=…Σ… の行。無ければ、上の書き方のない一覧でこの段が読むものは無い
    // （組 u=(1,2,3) と、関係の無い Σ の行があるだけで、どの行を描くときも一覧を全部読み直していた）
    let series = || {
        page.lines.iter().any(|l| {
            let Some((a, b)) = l.split_once('=') else { return false };
            b.contains("@sum") && Scan::new(a.trim()).is_some_and(|s| matches!((s.tok(0), s.tok(1), s.tok(2)), (Some(Tok::Var(_)), Some(Tok::Sub), Some(Tok::LParen))))
        })
    };
    if !named && !joined && (!page.lines.iter().any(|l| l.contains("=(") || l.contains("= (")) || !any("@falling(") && !series()) {
        return Ok(Edit::default());
    }
    page.with("0", |_| lines(page, rows))
}

fn lines(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let Some(c) = calc(page) else { return Ok(edit) };
    // `dft(x)=(1,-i,-1,i)` の x が並びなら、関数の定義でなく等式
    let list = |a: &String| c.lists.iter().any(|l| l.0 == *a) || c.series.iter().any(|l| l.name == *a);
    // 右辺が引数を使わない `dft(x)=(1,-i,-1,i)` も等式（x の並びを決める行が、この行の計算に来ていなくても）
    let own = |f: &(Vec<String>, String)| !f.0.iter().all(list) && Scan::new(&f.1).is_some_and(|s| s.names().iter().any(|n| f.0.contains(n)));
    if CALLS.iter().any(|n| page.function(n).is_some_and(|f| own(&f)) || page.value(n).is_some()) {
        return Ok(edit);
    }
    let concerns = |line: &str| {
        let t = c.opened(line);
        Scan::new(&t).is_some_and(|s| s.names().iter().any(|n| CALLS.contains(&n.as_str()) || c.series.iter().any(|x| x.name == *n) || c.numbered(n).is_some_and(|m| c.series.iter().any(|x| x.name == m.0))))
    };
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        c.used.borrow_mut().clear();
        c.notes.borrow_mut().clear();
        // 番号ごとの式を決める行
        let own = c.series.iter().find(|s| s.line == line).map(|s| (s, shown(&s.name)));
        let own = own.or_else(|| c.product.as_ref().filter(|p| p.0 == line).map(|p| (&p.2, format!("({} ∗ {})", shown(&p.1[0]), shown(&p.1[1])))));
        // もう組で決めてある並びの式 x_n=\frac1N\sum… は、等式
        if let Some((s, name)) = own.as_ref().filter(|o| c.lists.iter().any(|l| l.0 == o.0.name)) {
            let given = c.lists.iter().find(|l| l.0 == s.name).expect("並び").1.clone();
            let kind = compared(&[Val::List(given), Val::List(c.all(s)?)], &[Rel::Eq])?;
            c.mark(&s.name);
            c.note("並びの番号は 0 から数えます");
            let _ = name;
            edit.rows.push((r, answered(kind, "", None), c.told()));
            continue;
        }
        if let Some((s, name)) = own {
            let (kind, tex) = match c.all(s) {
                Ok(v) => {
                    let (w, t) = shape(&v);
                    (format!("{name}（番号 0〜{}）= {w}", s.count - 1), t)
                }
                Err(e) => return Err(e),
            };
            let def = if s.name.starts_with('#') { None } else { Some(s.name.as_str()) };
            let mut told = c.told();
            told.note("並びの番号は 0 から数えます");
            told.names.retain(|n| *n != s.name);
            edit.rows.push((r, answered(kind, tex, def), told));
            continue;
        }
        // 並びを決める行そのもの b=(1,0,2) は、定義のまま
        if line.split_once('=').is_some_and(|(a, b)| tuple(b).is_some() && crate::views::set_of_sets::name_of(a).is_some_and(|n| c.lists.iter().any(|l| l.0 == n) && page.lines.iter().find(|m| m.split_once('=').is_some_and(|(a, b)| tuple(b).is_some() && crate::views::set_of_sets::name_of(a).as_ref() == Some(&n))).is_some_and(|m| m == line))) {
            continue;
        }
        if !concerns(line) || line.contains(['⦃', '∣', '⇒', '⇔', '∧', '∨', '∈', '→']) || line.contains("@forall") {
            continue;
        }
        let (exprs, rels) = c.parse(line)?;
        // X = dft(x): 名前を決める行
        if let ([Expr::Var(n), e], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) {
            let first = page.lines.iter().find(|l| l.split_once('=').is_some_and(|(a, _)| crate::views::set_of_sets::name_of(a).as_deref() == Some(n.as_str())));
            if !c.lists.iter().any(|l| l.0 == *n) && !c.series.iter().any(|l| l.name == *n) && first.is_some_and(|l| l == line) && !matches!(n.as_str(), "x" | "y" | "z") {
                if let Val::List(v) = c.value(e, &[])? {
                    let (w, t) = shape(&v);
                    edit.rows.push((r, answered(format!("{} = {w}", shown(n)), t, Some(n)), c.told()));
                    continue;
                }
            }
        }
        let values = exprs.iter().map(|e| c.value(e, &[])).collect::<Result<Vec<_>, _>>();
        let values = match values {
            Ok(v) => v,
            Err(why) => match approximate(&c, &exprs, &rels) {
                Some(kind) => {
                    edit.rows.push((r, answered(kind, "", None), c.told()));
                    continue;
                }
                None => return Err(why),
            },
        };
        let (kind, tex) = match values.as_slice() {
            [Val::List(v)] => {
                let v: Vec<Term> = v.iter().map(complex_rows::neat).collect();
                let (w, t) = shape(&v);
                (format!("並び {w}（{} 個。番号 0〜{}）", v.len(), v.len() - 1), t)
            }
            [Val::Num(t)] => {
                edit.rows.push((r, complex_rows::text(&complex_rows::neat(t)), c.told()));
                continue;
            }
            all => (compared(all, &rels)?, String::new()),
        };
        edit.rows.push((r, answered(kind, tex, None), c.told()));
    }
    // ほかの行へ: 変換で決めた並びは、値の組に
    for l in &page.lines {
        if c.series.iter().any(|s| s.line == *l) || c.product.as_ref().is_some_and(|p| p.0 == *l) || rows.iter().any(|r| r.trim() == l) || !concerns(l) {
            continue;
        }
        // 数を並べた \hat x=(1,-i,-1,i) は、もう値（番号ごとの式の行があれば、等式）
        let Some((a, b)) = l.split_once('=').filter(|(_, b)| tuple(b).is_none()) else { continue };
        if let Ok((e, k)) = c.parse(b) {
            if let ([e], []) = (e.as_slice(), k.as_slice()) {
                if let Ok(Val::List(v)) = c.value(e, &[]) {
                    let made = format!("{}=({})", a.trim(), v.iter().map(|t| complex_rows::text(&complex_rows::neat(t))).collect::<Vec<_>>().join(","));
                    MADE.with(|v| {
                        let mut v = v.borrow_mut();
                        if v.len() >= 256 {
                            v.remove(0);
                        }
                        v.push((made.clone(), Scan::new(b).map(|s| s.names()).unwrap_or_default()));
                    });
                    edit.lines.push((l.clone(), vec![made]));
                }
            }
        }
    }
    Ok(edit)
}

fn compared(all: &[Val], rels: &[Rel]) -> Result<String, String> {
    if rels.iter().any(|r| *r != Rel::Eq) {
        return Err("並びの比べは = だけ読めます".into());
    }
    for w in all.windows(2) {
        let (a, b) = match (&w[0], &w[1]) {
            (Val::List(a), Val::List(b)) => (a.clone(), b.clone()),
            (Val::Num(a), Val::Num(b)) => (vec![a.clone()], vec![b.clone()]),
            _ => return Err("並びと数は比べられません".into()),
        };
        if a.len() != b.len() {
            return Ok(format!("成り立たない（偽）。個数が違います（左 {} 個、右 {} 個）", a.len(), b.len()));
        }
        for (k, (x, y)) in a.iter().zip(&b).enumerate() {
            let d = complex_rows::neat(&crate::exact::commands::expand(&sub(x.clone(), y.clone())));
            if vanish::vanishes(&d) {
                continue;
            }
            if complex_rows::number(&d).is_none_or(|v| v.norm() < 1e-12) {
                return Ok(format!("真か偽か、この方法では決められません（番号 {k} の両辺が等しいかを、式のまま示せません）"));
            }
            let at = if a.len() > 1 { format!("番号 {k} で、") } else { String::new() };
            return Ok(format!("成り立たない（偽）。{at}左 {}、右 {}", complex_rows::words(&complex_rows::neat(x)), complex_rows::words(&complex_rows::neat(y))));
        }
    }
    Ok("成り立つ（真）".into())
}

/// 個数の多い `dft(x)` だけの行の、近似の値
fn approximate(c: &Calc, exprs: &[Expr], rels: &[Rel]) -> Option<String> {
    let ([Expr::Apply { name, args, .. }], []) = (exprs, rels) else { return None };
    let back = match name.as_str() {
        "dft" | "fft" => false,
        "idft" | "ifft" => true,
        _ => return None,
    };
    let [a] = args.as_slice() else { return None };
    let Ok(Val::List(v)) = c.value(a, &[]) else { return None };
    if v.len() <= EXACT || v.len() > MOST {
        return None;
    }
    let x: Vec<_> = v.iter().map(complex_rows::number).collect::<Option<_>>()?;
    let out = numeric(&x, back);
    let words = out.iter().map(|v| complex_rows::short(*v)).collect::<Vec<_>>().join(", ");
    Some(format!("並び ({words})（{} 個。番号 0〜{}。近似の値）", out.len(), out.len() - 1))
}
