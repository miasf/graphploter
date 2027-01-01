//! 2 つの番号の漸化式。$c_{i+1,j+1}=c_{i,j}+c_{i,j+1}$, $c_{i,0}=1$, $c_{0,j}=0\ (j\ge1)$・スターリング数・格子の道の数・動的計画法の $\max$。
//!
//! - 書き方は添字 `c_(i+1,j+1)` でも、引数 `S(n,k)` でもよい。式は 1 行に並べても、行を分けてもよい。左辺の番号のずれは、右辺へ移してそろえる
//! - 初めの値は、番号の片方か両方が決まった行（$c_{i,0}$・$c_{0,0}$）・同じ番号の行（$c_{n,n}=1$）・条件の付いた行（$c_{n,k}=0\ (k>n)$）
//! - 値は、使う升だけを下から 1 つずつ、分数のまま計算する。番号の決まった項と、それを使う和・等式を数に直す。文字の番号 $n,k$ の等式は、
//!   反例を探す（見つからなければ、調べた範囲だけを言う）
//! - 表の図は、格子の漸化式（[`crate::views`] の `grid`）の文 `c(i,j)=…`・`c(i,0)=…` に直して、任せる

use std::collections::HashMap;

use super::{answered, pictured, pieces, shown, Edit};
use crate::complex_rows::{self, Page, Told};
use crate::exact::num::{self, Int, Rat};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, Tok};
use crate::scene::Scene;

/// 1 行の答えに計算してよい升の数
const CELLS: usize = 400_000;
/// 文字の番号の等式で調べる、番号の幅
const BOX: i64 = 12;
/// f64 がそのまま表せる整数の上限
const WHOLE: i64 = 9_007_199_254_740_992;

/// 左辺の番号 1 つ
#[derive(Debug, Clone, PartialEq)]
enum Slot {
    Fixed(i64),
    /// 文字と、そのずれ
    Letter(String, i64),
}

/// 番号 2 つの項の等式 1 つ
#[derive(Debug, Clone)]
struct Piece {
    /// 行の文
    line: String,
    name: String,
    /// 添字で書いた（`c_(i,j)`）
    sub: bool,
    slots: [Slot; 2],
    right: String,
    conds: Vec<String>,
    /// ∀ を付けて書いた
    every: bool,
}

/// 項 `c_(a,b)`・`S(a,b)` の頭の字句 `k` なら、名前・添字か・番号の文・終わりの字句
fn reference(s: &Scan, k: usize) -> Option<(String, bool, [String; 2], usize)> {
    let Some(Tok::Var(name)) = s.tok(k) else { return None };
    let (sub, open) = match (s.tok(k + 1)?, s.tok(k + 2)) {
        (Tok::Sub, Some(Tok::LParen)) => (true, k + 2),
        (Tok::LParen, _) => (false, k + 1),
        _ => return None,
    };
    let end = s.close(open)?;
    let args: [String; 2] = s.arguments(open, end).try_into().ok()?;
    Some((name.clone(), sub, args, end))
}

/// 番号の文 `i+1`・`0`・`n`
fn slot(text: &str) -> Option<Slot> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if let Ok(k) = t.parse() {
        return Some(Slot::Fixed(k));
    }
    let cut = t.find(['+', '-']).unwrap_or(t.len());
    let (v, rest) = t.split_at(cut);
    let shift = if rest.is_empty() { 0 } else { rest.parse().ok()? };
    (v.chars().count() == 1 && v.chars().all(char::is_alphabetic)).then(|| Slot::Letter(v.into(), shift))
}

/// 終わりの括弧の条件 `… (n>=1)` を外す
fn trailing(piece: &str) -> (String, Option<String>) {
    let t = piece.trim_end();
    if t.ends_with(')') {
        for (at, _) in t.match_indices('(') {
            if crate::views::set_of_sets::matching(&t[at..]) == Some(t.len() - at - 1) {
                let inner = &t[at + 1..t.len() - 1];
                if inner.contains(['<', '>', '≠', '≤', '≥']) && !t[..at].trim().is_empty() && !t[..at].ends_with(|c: char| c.is_alphabetic()) {
                    return (t[..at].trim().into(), Some(inner.into()));
                }
            }
        }
    }
    (t.into(), None)
}

/// 行の中の、番号 2 つの項の等式（ほかの形が混ざれば空）
fn read_line(line: &str) -> Vec<Piece> {
    let whole = line;
    let (quantifiers, body) = super::quantified(line);
    let line = body.as_str();
    // ∀i,j≥0 は、条件 i>=0 と同じ
    let mut ranges = Vec::new();
    for q in &quantifiers {
        match q.from() {
            Some(from) if !q.exists => ranges.extend(from.map(|a| (q.letter.clone(), format!("{}>={a}", q.letter)))),
            _ => return Vec::new(),
        }
    }
    if !line.contains(',') || !line.contains('=') || line.contains(['⦃', '∣', '⇒', '⇔', '∈', '→']) || line.starts_with("@arrow") {
        return Vec::new();
    }
    let mut out: Vec<Piece> = Vec::new();
    let mut last = 0;
    for part in pieces(line) {
        let (body, cond) = trailing(&part);
        let sides = crate::views::set_of_sets::split(&body, |c| c == '=');
        let related = body.contains(['<', '>', '≠', '≤', '≥']) && !sides.first().is_some_and(|s| s.ends_with(')') && !s.contains(['<', '>'])) || sides.len() < 2;
        if related {
            // 前の等式の条件（1<=i, j<=n の片方だけの文字も）
            if last == 0 || sides.len() < 2 && !body.contains(['<', '>', '≠', '≤', '≥']) && body.chars().count() > 1 {
                return Vec::new();
            }
            let n = out.len();
            out[n - last..].iter_mut().for_each(|p| p.conds.push(body.clone()));
            continue;
        }
        let (right, heads) = sides.split_last().expect("2 つ以上");
        let mut made = Vec::new();
        for h in heads {
            let Some(s) = Scan::new(h.trim()) else { return Vec::new() };
            let Some((name, sub, args, end)) = reference(&s, 0) else { return Vec::new() };
            let (Some(a), Some(b)) = (slot(&args[0]), slot(&args[1])) else { return Vec::new() };
            if end + 1 != s.len_tokens() {
                return Vec::new();
            }
            let slots = [a, b];
            let own = ranges.iter().filter(|r| slots.iter().any(|s| matches!(s, Slot::Letter(l, _) if *l == r.0))).map(|r| r.1.clone());
            let conds = cond.iter().cloned().chain(own).collect();
            made.push(Piece { line: whole.into(), name, sub, slots, right: right.trim().into(), conds, every: !quantifiers.is_empty() });
        }
        last = made.len();
        out.extend(made);
    }
    out
}

/// 項の番号を、式の形で見る。添字の項は [`Expr::Index`]、引数の項は [`Expr::Apply`]
fn cell_of<'e>(e: &'e Expr, name: &str) -> Option<[&'e Expr; 2]> {
    match e {
        Expr::Index { name: n, index } if n == name => match &**index {
            Expr::Tuple(v) => <[&Expr; 2]>::try_from(v.iter().collect::<Vec<_>>()).ok(),
            _ => None,
        },
        Expr::Apply { name: n, primes: 0, args } if n == name => <[&Expr; 2]>::try_from(args.iter().collect::<Vec<_>>()).ok(),
        _ => None,
    }
}

/// 初めの値 1 つ
struct Start {
    slots: [Slot; 2],
    right: Expr,
    conds: Vec<Formula>,
    text: String,
}

struct Table {
    name: String,
    sub: bool,
    letters: [String; 2],
    right: Expr,
    conds: Vec<Formula>,
    starts: Vec<Start>,
    /// 番号の初め
    lo: [i64; 2],
    /// 漸化式の行が決める、いちばん小さい番号
    from: [i64; 2],
    /// ℕ（1 以上）の ∀ を付けた漸化式か
    natural: bool,
}

/// 計算が止まったわけ
enum Halt {
    /// 先に要る升
    Need(usize, [i64; 2]),
    Text(String),
}

type Res<T> = Result<T, Halt>;

fn text<T>(s: impl Into<String>) -> Res<T> {
    Err(Halt::Text(s.into()))
}

fn parsed(t: &str, names: &[String]) -> Result<Vec<crate::parser::Chain>, String> {
    crate::parser::parse_system_indexed(t, names).map_err(|e| e.to_string())
}

fn expr(t: &str, names: &[String]) -> Result<Expr, String> {
    match parsed(t, names)?.as_slice() {
        [c] if c.rels.is_empty() => Ok(c.exprs[0].clone()),
        _ => Err("右辺は式 1 つにしてください".into()),
    }
}

fn conditions(list: &[String], names: &[String]) -> Result<Vec<Formula>, String> {
    let mut out = Vec::new();
    for c in list {
        if c.chars().count() == 1 {
            continue;
        }
        if let Some((a, b)) = c.split_once('≠') {
            out.push(Formula::Ne(expr(a, names)?, expr(b, names)?));
            continue;
        }
        out.extend(parsed(c, names)?.into_iter().map(Formula::Chain));
    }
    Ok(out)
}

impl Table {
    fn read(name: &str, all: &[Piece], names: &[String]) -> Result<Option<Table>, String> {
        let own: Vec<&Piece> = all.iter().filter(|p| p.name == name).collect();
        let letters = |p: &Piece| match &p.slots {
            [Slot::Letter(a, _), Slot::Letter(b, _)] if a != b => Some([a.clone(), b.clone()]),
            _ => None,
        };
        // 右辺の項の番号が、どれも左辺の文字そのまま（D(u,v)=-D(v,u) のような性質の行）なら、漸化式でない
        let uses = |p: &Piece| {
            let bare = |a: &String| slot(a).is_some_and(|a| p.slots.contains(&a));
            Scan::new(&p.right).is_some_and(|s| (0..s.len_tokens()).any(|k| reference(&s, k).is_some_and(|r| r.0 == name && !r.2.iter().all(bare))))
        };
        // 引数の形 S(n,k) は、番号に使う字のときだけ（T(f,x)=T(f∘f,x)+f(x) は関数を渡す定義）
        let index = |v: &String| matches!(v.as_str(), "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q" | "r" | "s" | "a" | "b" | "c" | "K" | "M" | "N");
        let Some(main) = own.iter().find(|p| letters(p).is_some_and(|v| p.sub || v.iter().all(index)) && uses(p)) else { return Ok(None) };
        let vars = letters(main).expect("文字 2 つ");
        let shift = [0, 1].map(|k| if let Slot::Letter(_, s) = main.slots[k] { s } else { 0 });
        // 左辺のずれを、右辺と条件へ
        let moved = |e: &Expr| {
            e.rewrite(&|e| match e {
                Expr::Var(v) => vars.iter().position(|l| l == v).filter(|k| shift[*k] != 0).map(|k| Expr::Bin(BinOp::Sub, Box::new(e.clone()), Box::new(Expr::Num(shift[k] as f64)))),
                _ => None,
            })
        };
        let right = moved(&expr(&main.right, names)?);
        let conds = conditions(&main.conds, names)?.iter().map(|f| f.rewrite_exprs(&|e| Some(moved(e)))).collect();
        let mut starts = Vec::new();
        for p in own.iter().filter(|p| !std::ptr::eq(**p, *main)) {
            starts.push(Start { slots: p.slots.clone(), right: expr(&p.right, names)?, conds: conditions(&p.conds, names)?, text: format!("{}={}", said_cell(name, p.sub, &p.slots), p.right) });
        }
        let fixed = |k: usize| starts.iter().filter_map(|s| if let Slot::Fixed(v) = s.slots[k] { Some(v) } else { None }).min();
        let lo = [fixed(0).or(fixed(1)).unwrap_or(0), fixed(1).or(fixed(0)).unwrap_or(0)];
        // 前の番号を見る向きは、初めの番号の次から
        let back = [0, 1].map(|k| {
            let most = std::cell::Cell::new(0i64);
            right.rewrite(&|e| {
                if let Some(at) = cell_of(e, name) {
                    most.set(most.get().max(-offset(at[k], &vars[k]).unwrap_or(0)));
                }
                None
            });
            most.get()
        });
        // 初めの値まで場合分けの中に書いた式は、番号の初めから式のとおり
        let closed = matches!(&right, Expr::Op { op, .. } if op == "cases");
        let from = [0, 1].map(|k| if closed && fixed(k).is_none() { lo[k] } else { lo[k] + back[k] });
        let natural = super::quantified(&main.line).0.iter().any(|q| q.range.as_deref() == Some("ℕ"));
        Ok(Some(Table { name: name.into(), sub: main.sub, letters: vars, right, conds, starts, lo, from, natural }))
    }

    fn cell(&self, at: [i64; 2]) -> String {
        said_cell(&self.name, self.sub, &at.map(Slot::Fixed))
    }

    /// 番号 `at` の初めの値（行ごと）
    fn given(&self, sheet: &mut Work, at: [i64; 2]) -> Res<Vec<(usize, Rat)>> {
        let mut out = Vec::new();
        for (k, s) in self.starts.iter().enumerate() {
            let mut env: Vec<(String, i64)> = Vec::new();
            let mut fits = true;
            for (slot, v) in s.slots.iter().zip(at) {
                match slot {
                    Slot::Fixed(f) => fits &= *f == v,
                    Slot::Letter(l, d) => match env.iter().find(|e| e.0 == *l) {
                        Some(e) => fits &= e.1 == v - d,
                        None => env.push((l.clone(), v - d)),
                    },
                }
            }
            if !fits {
                continue;
            }
            let mut holds = true;
            for c in &s.conds {
                holds &= sheet.holds(c, &env)?;
            }
            if holds {
                out.push((k, sheet.value(&s.right, &env)?));
            }
        }
        // 番号が 2 つとも決まった行を先に
        out.sort_by_key(|(k, _)| !matches!(self.starts[*k].slots, [Slot::Fixed(_), Slot::Fixed(_)]));
        Ok(out)
    }

    /// 足りない初めの値の文
    fn missing(&self, at: [i64; 2]) -> String {
        let row = |k: usize| {
            let mut slots = self.letters.clone().map(|l| Slot::Letter(l, 0));
            slots[k] = Slot::Fixed(at[k]);
            said_cell(&self.name, self.sub, &slots)
        };
        let short: Vec<String> = [0, 1].into_iter().filter(|k| at[*k] < self.from[*k]).map(row).collect();
        let need = match short.as_slice() {
            [] => "この番号の値を決める行がありません。漸化式の条件を見直すか、初めの値の行を足してください".to_string(),
            v => format!("初めの値 {} = … の行を足してください", v.join(" = … か ")),
        };
        let hint = if self.natural { "（ℕ は 1 以上と読みます。0 も入れるなら ℕ₀ か i ≥ 0）" } else { "" };
        format!("{} が決まっていません。{need}{hint}", self.cell(at))
    }
}

/// 番号の式 `i-1` の、文字からのずれ
fn offset(e: &Expr, letter: &str) -> Option<i64> {
    let (a, b) = [0.0, 1.0].map(|v| crate::views::random::constant(&e.substitute(&|n| (n == letter).then_some(Expr::Num(v))), &crate::eval::Params::new())).into();
    let (a, b) = (a?, b?);
    (b - a == 1.0 && a.fract() == 0.0).then_some(a as i64)
}

fn said_cell(name: &str, sub: bool, at: &[Slot; 2]) -> String {
    let one = |s: &Slot| match s {
        Slot::Fixed(k) => k.to_string().replace('-', "−"),
        Slot::Letter(l, 0) => l.clone(),
        Slot::Letter(l, d) => format!("{l}{}{}", if *d < 0 { "−" } else { "+" }, d.abs()),
    };
    if sub { format!("{}_{{{},{}}}", shown(name), one(&at[0]), one(&at[1])) } else { format!("{}({}, {})", shown(name), one(&at[0]), one(&at[1])) }
}

/// 計算の途中
struct Work<'a> {
    page: &'a Page<'a>,
    tables: &'a [Table],
    done: HashMap<(usize, [i64; 2]), Rat>,
    clash: Option<String>,
    used: Vec<String>,
}

fn whole(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|v| i64::try_from(v).ok())
}

impl Work<'_> {
    /// 升の値（計算してあれば）
    fn at(&self, t: usize, at: [i64; 2]) -> Res<Rat> {
        self.done.get(&(t, at)).cloned().ok_or(Halt::Need(t, at))
    }

    fn one(&mut self, t: usize, at: [i64; 2]) -> Res<Rat> {
        let table = &self.tables[t];
        let given = table.given(self, at)?;
        if let Some((k, v)) = given.first() {
            if let Some((j, w)) = given[1..].iter().find(|g| g.1 != *v).filter(|g| table.starts[g.0].slots.iter().any(|s| matches!(s, Slot::Letter(..))) && table.starts[*k].slots.iter().any(|s| matches!(s, Slot::Letter(..)))) {
                self.clash = Some(format!("{} は 2 つの初めの値の行で違います（{} と {}）。先に書いた行の値にしました", table.cell(at), table.starts[*k].text, table.starts[*j].text));
                let _ = w;
            }
            return Ok(v.clone());
        }
        let env: Vec<(String, i64)> = table.letters.iter().cloned().zip(at).collect();
        let mut inside = at[0] >= table.from[0] && at[1] >= table.from[1];
        for c in &table.conds {
            inside &= self.holds(c, &env)?;
        }
        if !inside {
            return text(table.missing(at));
        }
        self.value(&table.right, &env)
    }

    /// 要る升を下から計算してから、式の値
    fn whole<T>(&mut self, mut f: impl FnMut(&mut Self) -> Res<T>) -> Result<T, String> {
        loop {
            let (t, at) = match f(self) {
                Ok(v) => return Ok(v),
                Err(Halt::Text(s)) => return Err(s),
                Err(Halt::Need(t, at)) => (t, at),
            };
            let mut stack = vec![(t, at)];
            let mut open: std::collections::HashSet<(usize, [i64; 2])> = stack.iter().copied().collect();
            while let Some(&(t, at)) = stack.last() {
                match self.one(t, at) {
                    Ok(v) => {
                        self.done.insert((t, at), v);
                        stack.pop();
                        open.remove(&(t, at));
                        crate::exact::spend(4);
                        if self.done.len() > CELLS || crate::exact::exhausted() {
                            return Err("升が多すぎて、この行の中で計算し切れません（番号を小さくしてください）".into());
                        }
                    }
                    Err(Halt::Need(u, to)) => {
                        if !open.insert((u, to)) {
                            return Err(format!("{} を決めるのに、自分の値が要ります（漸化式の番号の向きを見直してください）", self.tables[u].cell(to)));
                        }
                        stack.push((u, to));
                    }
                    Err(Halt::Text(s)) => return Err(s),
                }
            }
        }
    }

    fn index(&mut self, e: &Expr, env: &[(String, i64)]) -> Res<i64> {
        let v = self.value(e, env)?;
        whole(&v).map_or_else(|| text("番号が整数になりません"), Ok)
    }

    fn holds(&mut self, f: &Formula, env: &[(String, i64)]) -> Res<bool> {
        Ok(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::Ne(a, b) => self.value(a, env)? != self.value(b, env)?,
            Formula::Not(a) => !self.holds(a, env)?,
            Formula::And(v) => {
                for g in v {
                    if !self.holds(g, env)? {
                        return Ok(false);
                    }
                }
                true
            }
            Formula::Or(v) => {
                for g in v {
                    if self.holds(g, env)? {
                        return Ok(true);
                    }
                }
                false
            }
            Formula::Chain(c) => {
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (self.value(&c.exprs[k], env)?, self.value(&c.exprs[k + 1], env)?);
                    if !related(&a, *r, &b) {
                        return Ok(false);
                    }
                }
                true
            }
            _ => return text("この条件は、番号の漸化式では読めません"),
        })
    }

    /// 式の値（分数）
    fn value(&mut self, e: &Expr, env: &[(String, i64)]) -> Res<Rat> {
        let int = |v: i64| Rat::from(Int::from(v));
        for (k, t) in self.tables.iter().enumerate() {
            if let Some([a, b]) = cell_of(e, &t.name) {
                let at = [self.index(a, env)?, self.index(b, env)?];
                return self.at(k, at);
            }
        }
        match e {
            Expr::Num(v) => num::rat_of_literal(*v).map_or_else(|| text("値が有限の数になりません"), Ok),
            Expr::Var(v) => {
                if let Some(x) = env.iter().rev().find(|x| x.0 == *v) {
                    return Ok(int(x.1));
                }
                self.outside(e, env)
            }
            Expr::Const(Constant::I) if env.iter().any(|x| x.0 == "i") => self.value(&Expr::Var("i".into()), env),
            Expr::Neg(a) => Ok(-self.value(a, env)?),
            Expr::Bin(op, a, b) => {
                let x = self.value(a, env)?;
                let y = self.value(b, env)?;
                Ok(match op {
                    BinOp::Add => x + y,
                    BinOp::Sub => x - y,
                    BinOp::Mul => x * y,
                    BinOp::Div if y.is_zero() => return text("0 で割る所があります"),
                    BinOp::Div => x / y,
                    BinOp::Pow => match whole(&y).filter(|k| k.abs() <= 4096) {
                        Some(k) if k < 0 && x.is_zero() => return text("0 で割る所があります"),
                        Some(k) => match crate::exact::term::pow(Term::Num(x), Term::int(k)) {
                            Term::Num(q) => q,
                            _ => return text("この冪は分数になりません"),
                        },
                        None => return text("この冪は分数になりません"),
                    },
                })
            }
            Expr::Call(f @ (Func::Max | Func::Min), v) => {
                let mut best: Option<Rat> = None;
                for a in v {
                    let x = self.value(a, env)?;
                    best = Some(match best {
                        Some(b) if (x > b) != (*f == Func::Max) => b,
                        _ => x,
                    });
                }
                best.map_or_else(|| text("max・min の中が空です"), Ok)
            }
            Expr::Call(f, v) => {
                let mut args = Vec::new();
                for a in v {
                    args.push(Term::Num(self.value(a, env)?));
                }
                self.number(crate::exact::term::call(*f, args))
            }
            Expr::Op { op, args } if op == "cases" => {
                for case in args {
                    let Expr::Op { op, args } = case else { return self.outside(e, env) };
                    let [v, conds @ ..] = args.as_slice() else { return self.outside(e, env) };
                    if op != "case" {
                        return self.outside(e, env);
                    }
                    let mut holds = true;
                    for c in conds {
                        holds &= match c {
                            Expr::Cond(f) => self.holds(f, env)?,
                            Expr::Op { op, args } if op.starts_with("rel:") && args.len() == 2 => {
                                let (a, b) = (self.value(&args[0], env)?, self.value(&args[1], env)?);
                                match &op[4..] {
                                    "=" => a == b,
                                    "<" => a < b,
                                    "<=" | "≤" => a <= b,
                                    ">" => a > b,
                                    ">=" | "≥" => a >= b,
                                    "≠" => a != b,
                                    _ => return self.outside(e, env),
                                }
                            }
                            _ => return self.outside(e, env),
                        };
                    }
                    if holds {
                        return self.value(v, env);
                    }
                }
                text("場合分けの、どの場合にも入らない番号があります")
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => {
                let (a, b) = (self.index(&args[0], env)?, self.index(&args[1], env)?);
                if b.saturating_sub(a) > CELLS as i64 {
                    return text("和の項が多すぎます");
                }
                let mut out = int(i64::from(op == "prod"));
                let mut env = env.to_vec();
                env.push((var.clone(), 0));
                for k in a..=b {
                    env.last_mut().expect("番号").1 = k;
                    let v = self.value(body, &env)?;
                    out = if op == "sum" { out + v } else { out * v };
                }
                Ok(out)
            }
            _ => self.outside(e, env),
        }
    }

    fn number(&self, t: Term) -> Res<Rat> {
        let t = if t.is_number() { crate::exact::commands::expand(&t) } else { t };
        t.as_rat().cloned().map_or_else(|| text("値が分数にならない所があります"), Ok)
    }

    /// 表のほかの式: 番号に数を入れて、一覧の定義で計算する
    fn outside(&mut self, e: &Expr, env: &[(String, i64)]) -> Res<Rat> {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || self.tables.iter().any(|t| cell_of(x, &t.name).is_some()));
            None
        });
        if found.get() {
            return text("この形の中の番号の項は、まだ計算できません");
        }
        let put = |v: &str| env.iter().rev().find(|x| x.0 == v).map(|x| Expr::Num(x.1 as f64));
        let e = e.rewrite(&|x| match x {
            Expr::Var(v) => put(v),
            Expr::Const(Constant::I) => put("i"),
            _ => None,
        });
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        if let Some(v) = free.iter().find(|v| !self.page.params.contains_key(*v) && !crate::expand::is_defined(v)) {
            return text(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        for v in free {
            if !self.used.contains(&v) {
                self.used.push(v);
            }
        }
        match complex_rows::term_of(&e, &[], self.page.params) {
            Ok(t) => self.number(t),
            Err(s) => text(s),
        }
    }
}

fn related(a: &Rat, r: Rel, b: &Rat) -> bool {
    match r {
        Rel::Eq => a == b,
        Rel::Lt => a < b,
        Rel::Le => a <= b,
        Rel::Gt => a > b,
        Rel::Ge => a >= b,
    }
}

/// 文の中の表の項を `f` で替えた文
fn replaced(line: &str, names: &[&str], f: &mut dyn FnMut(&str, bool, &[String; 2]) -> Option<String>) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        let Some((name, sub, args, end)) = reference(&s, k).filter(|r| names.contains(&r.0.as_str())) else { continue };
        let Some(t) = f(&name, sub, &args) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        // 前の文字とくっついて、別の名前に読めないように
        if out.ends_with(|c: char| c.is_alphanumeric()) && t.starts_with(|c: char| c.is_alphabetic()) {
            out.push(' ');
        }
        out.push_str(&t);
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 格子の漸化式の文 `c(i,j)=…` に
fn as_grid(p: &Piece, names: &[&str]) -> Option<String> {
    let index = |v: &str| v.len() == 1 && v.bytes().all(|b| b.is_ascii_lowercase()) && !matches!(v, "x" | "y" | "z" | "w" | "t" | "u" | "v" | "e");
    let mut right = p.right.clone();
    let mut heads = Vec::new();
    let mut shifts: Vec<(String, i64)> = Vec::new();
    for s in &p.slots {
        match s {
            Slot::Fixed(k) => heads.push(k.to_string()),
            Slot::Letter(l, d) => {
                if !index(l) || shifts.iter().any(|x| x.0 == *l) {
                    return None;
                }
                heads.push(l.clone());
                shifts.push((l.clone(), *d));
            }
        }
    }
    // 番号のずれを、番号の式ごとにまとめる
    let moved = |t: &str| -> String {
        let Some(s) = Scan::new(t) else { return t.into() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let own = match s.tok(k) {
                Some(Tok::Var(v)) => shifts.iter().find(|x| x.0 == *v),
                Some(Tok::Const(Constant::I)) => shifts.iter().find(|x| x.0 == "i"),
                _ => None,
            };
            let Some((l, d)) = own.filter(|x| x.1 != 0) else { continue };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("({l}{:+})", -d));
            from = s.end(k);
        }
        out.push_str(&s.chars(from, s.len()));
        out
    };
    right = moved(&right);
    right = replaced(&right, names, &mut |n, _, args| {
        let tidy = |a: &String| {
            // (i-1)+1 → i
            let v = shifts.iter().map(|s| &s.0).find_map(|l| {
                let e = crate::parser::parse_system_indexed(a, &[]).ok().filter(|c| c.len() == 1 && c[0].rels.is_empty())?;
                offset(&e[0].exprs[0], l).map(|d| if d == 0 { l.clone() } else { format!("{l}{d:+}") })
            });
            v.unwrap_or_else(|| a.clone())
        };
        Some(format!("{}({},{})", written(n), tidy(&args[0]), tidy(&args[1])))
    });
    Some(format!("{}({})={right}", written(&p.name), heads.join(",")))
}

/// 決まった表の行を、格子の文の並びに（同じ番号の行 $C(n,n)=1$・条件の付いた 2 文字の行があれば、格子では書けないので None）
fn grid_lines(own: &[&Piece], names: &[&str], main: &Piece) -> Option<Vec<(String, String)>> {
    let both = |p: &Piece| matches!(p.slots, [Slot::Letter(..), Slot::Letter(..)]);
    if own.iter().any(|p| both(p) && !std::ptr::eq(*p, main)) {
        return None;
    }
    // 場合分けだけで決まる表
    if own.len() == 1 && main.right.trim_start().starts_with("@cases") {
        return None;
    }
    let mut out = vec![(main.line.clone(), as_grid(main, names)?)];
    // 番号が 2 つとも決まった行、条件の無い行、条件の付いた行の順（重なる升は、先の行の値）
    let mut rest: Vec<&&Piece> = own.iter().filter(|p| !both(p)).collect();
    rest.sort_by_key(|p| (!matches!(p.slots, [Slot::Fixed(_), Slot::Fixed(_)]), !p.conds.is_empty()));
    for p in &rest {
        out.push((p.line.clone(), as_grid(p, names)?));
    }
    // 条件で外した角（c_{0,j}=0 (j≥1) の c_{0,0}）は、もう片方の行の値を書いておく
    let corner = |a: &Piece, b: &Piece| match (&a.slots, &b.slots) {
        ([Slot::Fixed(i), Slot::Letter(..)], [Slot::Letter(l, d), Slot::Fixed(j)]) | ([Slot::Letter(l, d), Slot::Fixed(j)], [Slot::Fixed(i), Slot::Letter(..)]) => Some((*i, *j, l.clone(), *d)),
        _ => None,
    };
    for p in rest.iter().filter(|p| p.conds.is_empty()) {
        for q in rest.iter().filter(|q| !q.conds.is_empty()) {
            let Some((i, j, ..)) = corner(p, q) else { continue };
            let head = format!("{}({i},{j})=", written(&main.name));
            if p.right.parse::<f64>().is_ok() && !out.iter().any(|o| o.1.starts_with(&head)) {
                out.insert(1, (p.line.clone(), format!("{head}{}", p.right.trim())));
            }
        }
    }
    Some(out)
}

/// 見せる表の大きさ
const SHOWN: i64 = 10;

/// 格子で書けない表の図（決まらない升は空ける）
fn picture(page: &Page, tables: &[Table], k: usize) -> Option<Scene> {
    use crate::views::table::{board, number_text, Color, Paint, Place};
    let t = &tables[k];
    let side = (SHOWN + 1) as usize;
    let values = page.with("0", |_| {
        let mut work = Work { page, tables, done: HashMap::new(), clash: None, used: Vec::new() };
        let mut out = Vec::new();
        for r in (0..=SHOWN).rev() {
            for c in 0..=SHOWN {
                let at = [t.lo[0] + r, t.lo[1] + c];
                out.push(work.whole(|w| w.at(k, at)).map_or(f64::NAN, |v| v.to_f64().value()));
            }
        }
        Ok(out)
    }).ok()?;
    if values.iter().all(|v| v.is_nan()) {
        return None;
    }
    let mut s = Scene::default();
    let texts = values.iter().map(|v| if v.is_nan() { String::new() } else { number_text(*v) }).collect();
    s.cells = Some(board(&values, &Place::matrix(t.lo, side, side), &Paint::new(values.iter().copied(), Color::Auto), texts, true));
    crate::views::grid::heads(&mut s, side, t.lo[0], |k| [t.lo[1] as f64 - 1.0, -(t.lo[0] as f64 + k)]);
    crate::views::grid::heads(&mut s, side, t.lo[1], |k| [t.lo[1] as f64 + k, -(t.lo[0] as f64 - 1.0)]);
    s.note(format!("行 {} は上から下へ、列 {} は左から右へ。空いた升は、書いた行だけでは決まらない番号", t.letters[0], t.letters[1]));
    Some(s)
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    // 字の並びだけで帰る: 番号 2 つの項の等式と、文字の番号
    if !page.lines.iter().any(|l| l.contains('=') && (l.contains("_(") || l.contains('(')) && l.contains(',')) {
        return Ok(Edit::default());
    }
    // 画面からは、自分の行が定義の並びにも入って 2 度来る
    let mut seen = std::collections::HashSet::new();
    let all: Vec<Piece> = page.lines.iter().filter(|l| seen.insert(l.as_str())).flat_map(|l| read_line(l)).collect();
    let mut names: Vec<String> = Vec::new();
    for p in &all {
        if !names.contains(&p.name) && !page.params.contains_key(&p.name) {
            names.push(p.name.clone());
        }
    }
    // 初めの値の行が無く、式で決めた行 C(n,k)=n!/(k!(n-k)!) があれば、C(n,k)=C(n-1,k-1)+C(n-1,k) は主張（行の順は、画面では決まらない）
    names.retain(|n| {
        let own = || all.iter().filter(|p| p.name == *n);
        let closed = |p: &Piece| matches!(&p.slots, [Slot::Letter(a, 0), Slot::Letter(b, 0)] if a != b) && p.conds.is_empty() && !p.right.trim_start().starts_with("@cases") && !Scan::new(&p.right).is_some_and(|s| (0..s.len_tokens()).any(|k| reference(&s, k).is_some_and(|r| r.0 == *n)));
        !own().any(closed) || own().any(|p| p.slots.iter().any(|s| matches!(s, Slot::Fixed(_))))
    });
    let known = names.clone();
    // 番号が 2 つとも決まった行のうち、漸化式から出る値の行は、初めの値でなく等式の文
    let mut tables = Vec::new();
    let mut claims: Vec<Piece> = Vec::new();
    for n in &names {
        let own: Vec<Piece> = all.iter().filter(|p| p.name == *n).cloned().collect();
        // B(p,q)=∫… で決めた関数の B(p+1,q)=…・B(p,q)=B(q,p) は、漸化式でなく公式の行
        if own.iter().any(|p| !p.sub && matches!(&p.slots, [Slot::Letter(a, 0), Slot::Letter(b, 0)] if a != b) && p.right.contains("@int(")) {
            continue;
        }
        let (sure, maybe): (Vec<Piece>, Vec<Piece>) = own.into_iter().partition(|p| !matches!(p.slots, [Slot::Fixed(_), Slot::Fixed(_)]));
        // c_{n,k}=\binom nk・c_{n,k}=c_{n,n-k}（条件の無い 2 文字の等式で、初めに書いた漸化式でないもの）は、初めの値でなく主張
        let recursive = |p: &Piece| matches!(&p.slots, [Slot::Letter(a, _), Slot::Letter(b, _)] if a != b) && Scan::new(&p.right).is_some_and(|s| (0..s.len_tokens()).any(|k| reference(&s, k).is_some_and(|r| r.0 == *n)));
        let main = sure.iter().find(|p| recursive(p)).map(|p| (p.line.clone(), p.right.clone()));
        let general = |p: &Piece| matches!(&p.slots, [Slot::Letter(a, _), Slot::Letter(b, _)] if a != b) && (p.conds.is_empty() || p.every) && main.as_ref().is_none_or(|m| *m != (p.line.clone(), p.right.clone()));
        let (stated, sure): (Vec<Piece>, Vec<Piece>) = sure.into_iter().partition(general);
        claims.extend(stated);
        let Some(first) = Table::read(n, &sure, &known)? else { continue };
        let on_edge = |p: &Piece| {
            let [Slot::Fixed(a), Slot::Fixed(b)] = p.slots else { return false };
            let edge = sure.iter().any(|q| matches!((&q.slots[0], &q.slots[1]), (Slot::Fixed(v), _) if *v == a) || matches!((&q.slots[0], &q.slots[1]), (_, Slot::Fixed(v)) if *v == b));
            edge || a < first.from[0].max(1) || b < first.from[1].max(1)
        };
        let (corner, claim): (Vec<Piece>, Vec<Piece>) = maybe.into_iter().partition(on_edge);
        claims.extend(claim);
        let mut list = sure;
        list.extend(corner);
        if let Some(t) = Table::read(n, &list, &known)? {
            tables.push((t, list));
        }
    }
    if tables.is_empty() {
        return Ok(Edit::default());
    }
    let owned: Vec<String> = tables.iter().map(|t| t.0.name.clone()).collect();
    let names: Vec<&str> = owned.iter().map(String::as_str).collect();
    let mut edit = Edit::default();
    let mut grids: Vec<(String, Vec<String>)> = Vec::new();
    let mut plain = Vec::new();
    for (t, list) in &tables {
        let own: Vec<&Piece> = list.iter().collect();
        let main = own.iter().find(|p| matches!(&p.slots, [Slot::Letter(a, _), Slot::Letter(b, _)] if a != b) && replaced(&p.right, &names, &mut |_, _, _| Some("0".into())) != p.right).expect("漸化式の行");
        match grid_lines(&own, &names, main) {
            Some(lines) => {
                for (old, new) in lines {
                    match grids.iter_mut().find(|g| g.0 == old) {
                        Some(g) => g.1.push(new),
                        None => grids.push((old, vec![new])),
                    }
                }
            }
            None => plain.push(t.name.clone()),
        }
    }
    let only: Vec<Table> = tables.into_iter().map(|t| t.0).collect();
    // ほかの行
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if let Some((_, new)) = grids.iter().find(|g| g.0 == line) {
            // 角の行 c(0,0)=1 を足した初めの値の行も、読むのは自分の行（1 行に並べた式は、初めの漸化式）
            let own = if new.len() == 2 && all.iter().filter(|p| p.line == line).count() == 1 { &new[1] } else { &new[0] };
            if own.replace(' ', "") == line.replace(' ', "") {
                continue;
            }
            let mut told = Told::default();
            told.uses(only.iter().filter(|t| new.iter().any(|n| n.contains(&format!("{}(", written(&t.name))))).map(|t| t.name.clone()).filter(|n| !own.starts_with(&format!("{}(", written(n)))));
            edit.rows.push((r, own.clone(), told));
            continue;
        }
        if let Some(p) = all.iter().find(|p| p.line == line && plain.contains(&p.name)).filter(|p| !claims.iter().any(|c| c.line == p.line)) {
            let k = only.iter().position(|t| t.name == p.name).expect("表");
            let main = matches!(&p.slots, [Slot::Letter(a, _), Slot::Letter(b, _)] if a != b) && all.iter().find(|q| q.name == p.name && q.right == p.right).is_some_and(|q| q.line == line) && replaced(&p.right, &names, &mut |_, _, _| Some("0".into())) != p.right;
            let mark = if main {
                pictured(format!("2 つの番号の漸化式（値は {} のように番号を入れた行で）", said_cell(&p.name, p.sub, &[Slot::Fixed(only[k].lo[0] + 4), Slot::Fixed(only[k].lo[1] + 2)])), "", Some(&p.name), picture(page, &only, k))
            } else {
                answered(format!("{} の初めの値（表の図は、漸化式の行）", shown(&p.name)), "", Some(&said_cell(&p.name, p.sub, &p.slots)))
            };
            edit.rows.push((r, mark, Told::default()));
            continue;
        }
        if replaced(line, &names, &mut |_, _, _| Some("0".into())) == line {
            continue;
        }
        let (new, told) = used(page, &only, &known, line)?;
        edit.rows.push((r, new, told));
    }
    // 一覧の行: 漸化式の行は格子の文に、使う定義の行は値に
    for l in &page.lines {
        if let Some(g) = grids.iter().find(|g| g.0 == *l) {
            edit.lines.push(g.clone());
        } else if all.iter().any(|p| p.line == *l && plain.contains(&p.name)) || claims.iter().any(|p| p.line == *l) {
            edit.lines.push((l.clone(), Vec::new()));
        } else if replaced(l, &names, &mut |_, _, _| Some("0".into())) != *l && !rows.iter().any(|r| r.trim() == l) {
            if let Ok((t, _)) = settled(page, &only, &known, l) {
                edit.lines.push((l.clone(), vec![t]));
            }
        }
    }
    if edit.rows.is_empty() && edit.lines.iter().all(|(a, b)| b.len() == 1 && a.replace(' ', "") == b[0].replace(' ', "")) {
        return Ok(Edit::default());
    }
    Ok(edit)
}

/// 番号の決まった項を、数に直した文
fn settled(page: &Page, tables: &[Table], known: &[String], line: &str) -> Result<(String, Told), String> {
    page.with("0", |_| {
        let mut work = Work { page, tables, done: HashMap::new(), clash: None, used: Vec::new() };
        let mut failed: Option<String> = None;
        let names: Vec<&str> = tables.iter().map(|t| t.name.as_str()).collect();
        let t = replaced(line, &names, &mut |n, sub, args| {
            let k = names.iter().position(|m| *m == n)?;
            let value = |w: &mut Work| -> Result<Rat, String> {
                let at = [expr(&args[0], known)?, expr(&args[1], known)?];
                w.whole(|w| {
                    let at = [w.index(&at[0], &[])?, w.index(&at[1], &[])?];
                    w.at(k, at)
                })
            };
            let _ = sub;
            match value(&mut work) {
                Ok(v) => Some(crate::exact::latex::to_engine(&Term::Num(v))),
                Err(e) => {
                    failed.get_or_insert(e);
                    None
                }
            }
        });
        match failed {
            Some(e) => Err(e),
            None => Ok((t, work.told())),
        }
    })
}

impl Work<'_> {
    fn told(&self) -> Told {
        let mut told = Told::default();
        if let Some(c) = &self.clash {
            told.note(c.clone());
        }
        told.uses(self.tables.iter().enumerate().filter(|(k, _)| self.done.keys().any(|d| d.0 == *k)).map(|(_, t)| t.name.clone()));
        told.uses(self.used.iter().cloned());
        told
    }
}

/// 表を使う行の、直した文
fn used(page: &Page, tables: &[Table], known: &[String], line: &str) -> Result<(String, Told), String> {
    // ∀n,k≥0 の付いた等式は、その番号の範囲で反例を探す
    let (quantifiers, body) = super::quantified(line);
    let mut low: Vec<(String, i64)> = Vec::new();
    let mut ranged = !quantifiers.is_empty();
    for q in &quantifiers {
        match q.from() {
            Some(from) if !q.exists => low.extend(from.map(|a| (q.letter.clone(), a))),
            _ => ranged = false,
        }
    }
    let line = if ranged { body.as_str() } else { line };
    let whole_row = !line.contains(['∣', '⦃', '⇒', '⇔', '∧', '∨', '≠', '→', ';', '∈']) && !line.contains("@forall") && !line.contains("@exists");
    let sides: Option<(Vec<Expr>, Vec<Rel>)> = whole_row
        .then(|| {
            let read = |t: &str| if line.contains("@sum(i") || line.contains("@prod(i") { parsed(t, known) } else { crate::parser::parse_system_with(t, known).map_err(|e| e.to_string()) };
            let v = read(line).ok()?;
            <[crate::parser::Chain; 1]>::try_from(v).ok().map(|[c]| (c.exprs, c.rels))
        })
        .flatten();
    let Some((exprs, rels)) = sides else { return settled(page, tables, known, line) };
    // 決めていない番号の文字
    let mut free = Vec::new();
    exprs.iter().for_each(|e| e.collect_vars(&mut free));
    free.retain(|v| !page.taken(v) && !known.contains(v));
    let index = |v: &String| v.chars().count() == 1 && matches!(v.as_str(), "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q" | "r" | "s" | "a" | "b");
    if !free.is_empty() && !rels.is_empty() && free.iter().all(index) && free.len() <= 3 {
        return universal(page, tables, &exprs, &rels, &free, &low);
    }
    if let (Some(v), true) = (free.first(), free.iter().all(index)) {
        return Err(format!("変数 '{v}' はここでは使えません（番号 {} の値を決めてください）", shown(v)));
    }
    let done = page.with("0", |_| {
        let mut work = Work { page, tables, done: HashMap::new(), clash: None, used: Vec::new() };
        let values = work.whole(|w| exprs.iter().map(|e| w.value(e, &[])).collect::<Res<Vec<_>>>())?;
        Ok((values, work.told()))
    });
    let (values, told) = match done {
        Ok(v) => v,
        // 分数にならない式・座標のある行は、項だけを数に
        Err(e) => return settled(page, tables, known, line).map_err(|f| if f.contains("ここでは使えません") { f } else { e }),
    };
    let latex = |q: &Rat| complex_rows::latex(&Term::Num(q.clone()));
    if rels.is_empty() {
        let v = &values[0];
        let small = |n: &Int| i64::try_from(n.clone()).is_ok_and(|n| n.abs() <= WHOLE);
        if small(v.numerator()) && small(&Int::from(v.denominator().clone())) {
            return Ok((crate::exact::latex::to_engine(&Term::Num(v.clone())), told));
        }
        return Ok((answered(format!("値 {}", complex_rows::words(&Term::Num(v.clone()))), latex(v), None), told));
    }
    let word = |q: &Rat| complex_rows::words(&Term::Num(q.clone()));
    let wrong = rels.iter().enumerate().find(|(k, r)| !related(&values[*k], **r, &values[k + 1]));
    let kind = match wrong {
        None => "成り立つ（真）".to_string(),
        Some((k, _)) => format!("成り立たない（偽）（左 {}、右 {}）", word(&values[k]), word(&values[k + 1])),
    };
    Ok((answered(kind, "", None), told))
}

/// 番号の文字の入った等式: 反例を探す
fn universal(page: &Page, tables: &[Table], exprs: &[Expr], rels: &[Rel], free: &[String], low: &[(String, i64)]) -> Result<(String, Told), String> {
    page.with("0", |_| {
        let mut work = Work { page, tables, done: HashMap::new(), clash: None, used: Vec::new() };
        let lo = tables.iter().flat_map(|t| t.lo).min().unwrap_or(0);
        let mut points: Vec<Vec<i64>> = vec![Vec::new()];
        for v in free {
            let lo = low.iter().find(|x| x.0 == *v).map_or(lo, |x| x.1);
            points = points.into_iter().flat_map(|p| (lo..=lo + BOX).map(move |k| p.iter().copied().chain([k]).collect())).collect();
        }
        points.sort_by_key(|p| p.iter().sum::<i64>());
        let (mut seen, mut why) = (0, None);
        for p in points {
            let env: Vec<(String, i64)> = free.iter().cloned().zip(p.iter().copied()).collect();
            let values = match work.whole(|w| exprs.iter().map(|e| w.value(e, &env)).collect::<Res<Vec<_>>>()) {
                Ok(v) => v,
                Err(e) => {
                    why.get_or_insert(e);
                    continue;
                }
            };
            seen += 1;
            if let Some((k, _)) = rels.iter().enumerate().find(|(k, r)| !related(&values[*k], **r, &values[k + 1])) {
                let at = env.iter().map(|(n, v)| format!("{} = {v}", shown(n))).collect::<Vec<_>>().join("、");
                let word = |q: &Rat| complex_rows::words(&Term::Num(q.clone()));
                return Ok((answered(format!("成り立たない（偽）。反例: {at} のとき、左辺 {}・右辺 {}", word(&values[k]), word(&values[k + 1])), "", None), work.told()));
            }
        }
        match (seen, why) {
            (0, Some(e)) => Err(e),
            (0, None) => Err("調べられる番号がありません".into()),
            _ => Ok((answered(format!("調べた {seen} 組の番号では成り立つ（すべてで成り立つかは決められません）"), "", None), work.told())),
        }
    })
}
