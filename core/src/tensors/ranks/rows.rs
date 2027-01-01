//! 式の一覧の行の読み。命令の名前を見つけ、引数の式をちょうどの成分にして（[`expr`]）、答えの番号か、値の文に書き直す。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | `rank(T)`・`rank_ℝ(T)`・`rank_ℂ(T)` | CP 階数（行列なら、今までの階数の道へ渡す） |
//! | `\underline{rank}(T)` | 境界階数（近づく列を作れたら、誤差と係数の曲線） |
//! | `mlrank(T)`・`ttrank(T)` | 展開の階数・TT の内部の次元（組） |
//! | `T_{(1)}` | 展開の行列。今までの行列の式の中で使える |
//! | `Det(T)` | 超行列式（数か、文字の式） |
//! | `hosvd(T)`・`lowrank(T,(r_1,r_2,r_3))`・`tt(T)`・`cp(T,r)` | 分解の図 |
//! | `symform(T)`・`symtensor(f)` | 対称テンソル ↔ 斉次多項式 |
//! | $\lim_{h\to0}S(h)=T$・$T=a_1\otimes b_1\otimes c_1+\cdots$（T はほかの行で決めてある） | 全部の成分で比べる |
//!
//! 値が 1 つに決まった命令は数の文に替わるので、式の中・ほかの行の定義の中でも使える。等式・不等式の行は、界のままでも答えられる所は答え、
//! 決まらなければそう書く。引数が行列（軸 2 本）なら、`rank` は今までの道が読む

use fieldnum::trees::CollectTree as _;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use fieldnum::decompose::C;
use fieldnum::tensor_ranks::{numeric, two, Over};

use super::expr::{self, eval, Halt, Names, Value, Words};
use super::{answers, forms, pictures, stated, surds, Given};
use crate::eval::Params;
use crate::exact::num::{as_int, Rat};
use crate::exact::radical_field::Rad;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::scene::{Follow, MiniSeries, Scene, Series};

/// 答えの番号 `@tensorrank(番号)` の行
#[derive(Debug, Clone)]
struct Shown {
    scene: Scene,
    /// 名前を決める行なら、その名前
    name: Option<String>,
    uses: Vec<String>,
    /// 右下の値（計算エンジンの式の文）
    value: Option<String>,
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
}

const KEY: &str = "@tensorrank(";

#[derive(Debug, Clone, Copy, PartialEq)]
enum What {
    /// CP 階数（None は、成分に合わせた体）
    Rank(Option<Over>),
    Border(Option<Over>),
    Multilinear,
    TrainRanks,
    Determinant,
    Hosvd,
    Near,
    Train,
    Search,
    Form,
    Tensor,
    /// 定義の式 $\min\{r\mid T=\sum_{i=1}^{r}a_i\otimes b_i\otimes c_i\}$（画面が見分けて、この名前にする。`web/src/lib/tensorRanksLatex.ts`）
    Least(Option<Over>),
}

/// 命令の名前（計算エンジンの文での書き方）
const NAMES: &[(&str, What)] = &[
    ("@rank", What::Rank(None)),
    ("{rankreal}", What::Rank(Some(Over::Real))),
    ("{rankcomplex}", What::Rank(Some(Over::Complex))),
    ("{borderrankreal}", What::Border(Some(Over::Real))),
    ("{borderrankcomplex}", What::Border(Some(Over::Complex))),
    ("{borderrank}", What::Border(None)),
    ("{mlrank}", What::Multilinear),
    ("{ttrank}", What::TrainRanks),
    ("{Det}", What::Determinant),
    ("{hosvd}", What::Hosvd),
    ("{lowrank}", What::Near),
    ("{tt}", What::Train),
    ("{cp}", What::Search),
    ("{symform}", What::Form),
    ("{symtensor}", What::Tensor),
    ("{leasttermsreal}", What::Least(Some(Over::Real))),
    ("{leasttermscomplex}", What::Least(Some(Over::Complex))),
    ("{leastterms}", What::Least(None)),
];

/// この行に、ここの書き方があるかもしれないか（字の並びだけの、早い見分け）
fn hint(line: &str) -> bool {
    NAMES.iter().any(|n| line.contains(n.0)) || line.contains("_((") || line.contains("@lim(") || line.contains('⊗') && line.contains(['=', '≠'])
        || (line.contains("@exists(") || line.contains("@forall(")) && line.contains("_(")
        || line.contains("x_(") && line.contains("@sum")
        || line.contains("{disc}") && line.contains("@det")
        || line.as_bytes().windows(3).any(|w| w[0] == b'_' && w[1].is_ascii_digit() && w[2].is_ascii_digit())
}

/// 式の一覧
pub(super) struct Sheet<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
    functions: Vec<String>,
    /// $e_i$ の次元（一覧の ⊗ の式に出る、いちばん大きい番号。2 以上）
    basis: Cell<usize>,
    used: RefCell<BTreeSet<String>>,
    /// 標準基底 $e_i$ と読んだか
    units: Cell<bool>,
    /// 今たどっている定義の名前（自分を使う定義で、回り続けない）
    busy: RefCell<Vec<String>>,
    /// 計算した名前の値と、そのとき使った名前・標準基底と読んだか
    known: RefCell<BTreeMap<String, Found>>,
    /// 土台に、この一覧を読ませたか
    opened: Cell<bool>,
}

/// 覚えておく、名前の値
#[derive(Clone)]
struct Found {
    value: Result<Value, Halt>,
    used: BTreeSet<String>,
    units: bool,
}

/// 値の定義 `T=…` の右辺（右に、もう 1 つ関係のある行は定義でない）
fn definition(line: &str) -> Option<(String, String)> {
    if !line.contains('=') || line.starts_with('@') {
        return None;
    }
    let s = Scan::new(line)?;
    let (Tok::Var(n), Some(Tok::Rel(Rel::Eq))) = (s.tok(0)?, s.tok(1)) else { return None };
    let body = Scan::new(&s.from(2))?;
    (!body.outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma))).then(|| (n.clone(), s.from(2)))
}

/// 関数の定義 `S(h)=…` の、名前・仮の引数・右辺
fn function(line: &str) -> Option<(String, Vec<String>, String)> {
    let s = Scan::new(line).filter(|_| line.contains(")=") && !line.starts_with('@'))?;
    let (Tok::Var(n), Some(Tok::LParen)) = (s.tok(0)?, s.tok(1)) else { return None };
    let end = s.close(1)?;
    let words = s.arguments(1, end);
    let args = words.iter().map(|a| match Scan::new(a) {
        Some(a) if a.len_tokens() == 1 => if let Some(Tok::Var(v)) = a.tok(0) { Some(v.clone()) } else { None },
        _ => None,
    });
    let args = args.collect::<Option<Vec<_>>>()?;
    (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| (n.clone(), args, s.from(end + 2)))
}

/// 標準基底 $e_k$ の番号
fn unit(name: &str) -> Option<usize> {
    name.strip_prefix('e')?.parse().ok().filter(|k| (1..=64).contains(k))
}

impl<'a> Sheet<'a> {
    fn new(lines: Vec<&'a str>, params: &'a Params) -> Sheet<'a> {
        let functions = lines.iter().filter_map(|l| function(l)).map(|f| f.0).collect();
        let basis = lines.iter().filter(|l| l.contains('⊗')).filter_map(|l| Scan::new(l)).flat_map(|s| s.names()).filter_map(|n| unit(&n)).max().unwrap_or(2).max(2);
        Sheet { lines, params, functions, basis: Cell::new(basis), used: RefCell::default(), units: Cell::new(false), busy: RefCell::default(), known: RefCell::default(), opened: Cell::new(false) }
    }

    /// 名前を決める行（`T=…` か `T_(…)=…` の、いちばん先のもの）。右辺が T 自身を使う成分の行 `T_(ijk)=T_(jik)` は、確かめる等式なので、
    /// ほかに決める行があれば選ばない
    pub(super) fn owner(&self, name: &str) -> Option<&'a str> {
        let parts = format!("{}_(", crate::generic::written(name));
        let heads = |l: &&str| l.contains('=') && (l.starts_with(&parts) && !l.starts_with(&format!("{parts}(")) || definition(l).is_some_and(|d| d.0 == name));
        let itself = |l: &&str| l.split_once('=').and_then(|(_, r)| Scan::new(r)).is_some_and(|s| s.names().iter().any(|v| v == name));
        self.lines.iter().copied().filter(heads).find(|l| !itself(l)).or_else(|| self.lines.iter().copied().find(heads))
    }

    pub(super) fn value_of(&self, text: &str) -> Result<Value, Halt> {
        self.value_with(text, &[])
    }

    /// 束縛した文字に値を入れた式の値
    fn value_with(&self, text: &str, bound: &[(String, Value)]) -> Result<Value, Halt> {
        let e = crate::parser::parse_with(text, &self.functions).map_err(|_| Halt::Not)?;
        eval(&e, self, &mut bound.to_vec())
    }

    /// `name` の分解として一覧に書いてあるもの（決める行 `T=…` の右辺も、確かめる等式の行も）のうち、全部の成分で正しい、項のいちばん少ないもの
    pub(super) fn shortest(&self, name: &str, value: &Value, t: &Given) -> answers::Known {
        let own = |v: &Value| Some((v.count()?, v.terms.as_ref()?.iter().flatten().flatten().all(|x| x.constant().is_some_and(|c| c.real()))));
        let others = self.lines.iter().filter(|l| l.contains('⊗')).filter_map(|l| definition(l)).filter(|d| crate::generic::written(&d.0) == name.trim());
        let others = others.filter_map(|d| {
            let v = self.value_of(&d.1).ok().filter(|v| v.shape == t.shape)?;
            if v.constants().ok()? == t.items { own(&v) } else { None }
        });
        own(value).into_iter().chain(others).filter(|_| t.shape.len() > 2).min_by_key(|k| (k.0, !k.1))
    }

    fn uses(&self) -> Vec<String> {
        self.used.borrow().iter().cloned().collect()
    }

    /// 成分・断面・縮約で決めたテンソルの値（[`crate::tensors::read`]）。軸 3 本からの、全部の成分が決まったものだけ
    fn founded(&self, text: &str) -> Result<Option<Value>, Halt> {
        if !self.opened.replace(true) {
            // 一覧を読ませる（ほかの行は書き換えない）。読めない行の誤りは、その行を読むときに出る。
            // 成分で決めた T の後の `T=…`（逆も）は確かめる等式なので、決める行と混ぜない
            let first = |l: &&&str| {
                let whole = definition(l).map(|d| d.0);
                let Some(name) = whole.clone().or_else(|| l.split_once("_(").map(|(n, _)| n.trim().trim_matches(['{', '}']).to_string())) else { return true };
                self.owner(&name).is_none_or(|o| o == **l || definition(o).is_none() && whole.is_none())
            };
            let lines: Vec<&str> = self.lines.iter().filter(first).copied().collect();
            let _ = crate::tensors::open(&lines.join("\n"), &mut [text.to_string()], self.params);
        }
        let t = match crate::tensors::read(text) {
            Some(Ok(t)) if t.axes() >= 3 => t,
            // 行列・ベクトルは、今までの道
            _ => return Ok(None),
        };
        if t.count() > crate::exact::num::Int::from(100_000) {
            return Err(Halt::Fail(answers::LARGE.into()));
        }
        let cells = t.cells().map_err(|e| Halt::Fail(e.text()))?;
        self.names_in(text);
        Ok(Some(Value::of_cells(t.shape().to_vec(), &cells, &|n| expr::slider(n, self.params))))
    }

    /// 式と、その中の名前の定義の行に出てくる、決めてある名前を「使った」に数える
    fn names_in(&self, text: &str) {
        let mut wanted: Vec<String> = Scan::new(text).map(|s| s.names()).unwrap_or_default();
        while let Some(n) = wanted.pop() {
            let head = |l: &&&str| Scan::new(l).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if *v == n));
            let owners: Vec<&&str> = self.lines.iter().filter(head).filter(|l| l.contains('=')).collect();
            if (self.params.contains_key(&n) || !owners.is_empty()) && self.used.borrow_mut().insert(n.clone()) {
                wanted.extend(owners.iter().filter_map(|l| Scan::new(l)).flat_map(|s| s.names()));
            }
        }
    }

    /// 計算できない理由を言うのは、⊗ の出てくる式だけ（ほかの式の誤りは、今までの道が言う）
    fn ours(&self, text: &str) -> bool {
        text.contains('⊗') || self.lines.iter().filter(|l| l.contains('⊗')).filter_map(|l| definition(l).map(|d| d.0).or_else(|| function(l).map(|f| f.0))).any(|n| self.used.borrow().contains(&n))
    }

    /// 3 本以上の軸になる ⊗ の並び（少なくとも 1 本は、分かっているベクトル）が、式か、その中の名前の定義にあるか
    fn chained(&self, text: &str) -> bool {
        fn walk(e: &Expr, s: &Sheet, deep: usize) -> bool {
            fn chain<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
                match e {
                    Expr::Op { op, args } if op == crate::parser::KRONECKER => args.iter().for_each(|a| chain(a, out)),
                    e => out.push(e),
                }
            }
            let vector = |e: &Expr| eval(e, s, &mut Vec::new()).is_ok_and(|v| v.shape.len() == 1);
            match e {
                _ if deep > 24 => false,
                Expr::Op { op, args } if op == crate::parser::KRONECKER => {
                    let mut all = Vec::new();
                    args.iter().for_each(|a| chain(a, &mut all));
                    all.len() >= 3 && all.iter().any(|a| vector(a))
                }
                Expr::Op { op, args } if op == crate::parser::KRONECKER_POWER => vector(&args[0]) && !matches!(args.get(1), Some(Expr::Num(n)) if *n < 3.0),
                Expr::Var(n) => s.lines.iter().filter_map(|l| definition(l)).find(|d| d.0 == *n).and_then(|d| crate::parser::parse_with(&d.1, &s.functions).ok()).is_some_and(|e| walk(&e, s, deep + 1)),
                Expr::Neg(a) => walk(a, s, deep + 1),
                Expr::Bin(_, a, b) => walk(a, s, deep + 1) || walk(b, s, deep + 1),
                Expr::Binder { body, .. } => walk(body, s, deep + 1),
                _ => false,
            }
        }
        crate::parser::parse_with(text, &self.functions).is_ok_and(|e| walk(&e, self, 0))
    }

    /// 成分で書いた行列 `⟦…⟧`・その名前を、軸 2 本のテンソルに
    pub(super) fn matrix(&self, text: &str) -> Result<Value, Halt> {
        let mut e = crate::parser::parse_with(text, &self.functions).map_err(|_| Halt::Not)?;
        for _ in 0..24 {
            let Expr::Var(n) = &e else { break };
            let Some((name, body)) = self.lines.iter().filter_map(|l| definition(l)).find(|d| d.0 == *n) else { return Err(Halt::Not) };
            self.used.borrow_mut().insert(name);
            e = crate::parser::parse_with(&body, &self.functions).map_err(|_| Halt::Not)?;
        }
        let Expr::Matrix { rows, cols, items } = e else { return Err(Halt::Not) };
        let parts = items.iter().map(|x| eval(x, self, &mut Vec::new())).collect::<Result<Vec<_>, _>>()?;
        if parts.iter().any(|p| !p.shape.is_empty()) {
            return Err(Halt::Not);
        }
        Ok(Value { shape: vec![rows, cols], items: parts.into_iter().map(|mut p| p.items.remove(0)).collect(), terms: None })
    }

    /// スライダーの名前か
    pub(super) fn valued(&self, name: &str) -> bool {
        self.params.contains_key(name)
    }

    /// `line` のほかの行が、この名前を決めているか
    pub(super) fn defined_elsewhere(&self, name: &str, line: &str) -> bool {
        self.lines.iter().filter(|l| l.trim() != line.trim()).any(|l| definition(l).is_some_and(|d| d.0 == name))
    }

    /// 名前を決める行の右辺（無ければ空）
    pub(super) fn body_of(&self, name: &str) -> String {
        self.lines.iter().filter_map(|l| definition(l)).find(|d| d.0 == name).map_or(String::new(), |d| d.1)
    }

    /// 行列の式（成分を並べた ⟦…⟧ そのものでなく）で決めた名前か
    pub(super) fn composed(&self, name: &str, deep: usize) -> bool {
        let body = self.lines.iter().filter_map(|l| definition(l)).find(|d| d.0 == name).map(|d| d.1.trim().to_string());
        body.is_some_and(|b| {
            let known = |n: &String| self.lines.iter().filter_map(|l| definition(l)).any(|d| d.0 == *n && d.1.trim_start().starts_with('⟦')) || deep < 8 && self.composed(n, deep + 1);
            !b.starts_with(['⟦', '@', '(']) && !b.contains('⊗') && (b.contains("^(T)") || b.contains('⟦') || Scan::new(&b).is_some_and(|s| s.names().iter().any(known)))
        })
    }

    /// 引数のテンソル。`least` は軸の数の下限（2 なら、行列も）
    pub(super) fn tensor(&self, text: &str, least: usize) -> Result<(Value, Option<Given>), Halt> {
        let v = match self.value_of(text) {
            Err(Halt::Not) => match self.founded(text)? {
                Some(v) => v,
                None if least == 2 => self.matrix(text)?,
                None => return Err(Halt::Not),
            },
            Err(Halt::Fail(e)) => return Err(if self.ours(text) { Halt::Fail(e) } else { Halt::Not }),
            v => v?,
        };
        if v.shape.len() < least {
            return Err(Halt::Not);
        }
        let short = Scan::new(text).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(n)) = s.tok(0) { Some(screen_name(n)) } else { None });
        let given = v.constants().ok().map(|items| Given { name: short.unwrap_or_default(), shape: v.shape.clone(), items });
        Ok((v, given))
    }
}

impl Names for Sheet<'_> {
    fn value(&self, name: &str) -> Result<Option<Value>, Halt> {
        if let Some(c) = expr::slider(name, self.params) {
            self.used.borrow_mut().insert(name.into());
            return Ok(Some(Value::fixed(Vec::new(), vec![c])));
        }
        // 成分・断面で決めたテンソル `T_(ijk)=…` は、土台から。決めるのはいちばん先の行だけで、後の `T=…` は確かめる等式
        let owner = self.owner(name);
        if owner.is_some_and(|l| definition(l).is_none()) {
            if let Some(v) = self.founded(&crate::generic::written(name))? {
                return Ok(Some(v));
            }
        }
        if let Some((_, body)) = owner.and_then(definition) {
            let known = self.known.borrow().get(name).cloned();
            let found = match known {
                Some(f) => f,
                None => {
                    if !self.enter(name) {
                        return Err(Halt::Not);
                    }
                    let (before, units) = (self.used.take(), self.units.replace(false));
                    let value = self.value_of(&body);
                    self.leave();
                    let found = Found { value, used: self.used.replace(before), units: self.units.replace(units) };
                    self.known.borrow_mut().insert(name.into(), found.clone());
                    found
                }
            };
            self.used.borrow_mut().insert(name.into());
            self.used.borrow_mut().extend(found.used);
            self.units.set(self.units.get() || found.units);
            return found.value.map(Some);
        }
        // 成分 a_1・T_111（決めた名前の後ろの数字。軸が 2 本以上なら 1 桁ずつ）
        let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        let (head, tail) = name.split_at(name.len() - digits);
        if digits > 0 && !head.is_empty() && self.owner(head).is_some() {
            if let Some(v) = self.value(head)?.filter(|v| !v.shape.is_empty()) {
                let at: Vec<usize> = if v.shape.len() == 1 { vec![tail.parse().map_err(|_| Halt::Not)?] } else { tail.bytes().map(|b| usize::from(b - b'0')).collect() };
                if at.len() != v.shape.len() || at.iter().zip(&v.shape).any(|(i, n)| *i == 0 || i > n) {
                    return Err(Halt::Fail(format!("{} の形は {} なので、番号 {} の成分はありません", screen_name(head), answers::size(&v.shape), answers::list(&at))));
                }
                let at: Vec<usize> = at.iter().map(|i| i - 1).collect();
                let item = v.items[fieldnum::tensor_ranks::flat(&v.shape, &at)].clone();
                return Ok(Some(Value { shape: Vec::new(), items: vec![item], terms: None }));
            }
        }
        if let Some(k) = unit(name) {
            self.units.set(true);
            let n = self.basis.get();
            let one = |j: usize| if j + 1 == k { Rad::rational(Rat::ONE) } else { Rad::default() };
            return Ok(Some(Value::fixed(vec![n], (0..n).map(one).collect())));
        }
        Ok(None)
    }

    fn function(&self, name: &str) -> Option<(Vec<String>, Expr)> {
        let (_, params, body) = self.lines.iter().filter_map(|l| function(l)).find(|f| f.0 == name)?;
        self.used.borrow_mut().insert(name.into());
        Some((params, crate::parser::parse_with(&body, &self.functions).ok()?))
    }

    fn enter(&self, name: &str) -> bool {
        let mut busy = self.busy.borrow_mut();
        let new = !busy.iter().any(|n| n == name);
        if new {
            busy.push(name.into());
        }
        new
    }

    fn leave(&self) {
        self.busy.borrow_mut().pop();
    }
}

/// 命令 1 つの場所（文字単位の始まりと終わり）と引数
struct Call {
    what: What,
    from: usize,
    to: usize,
    args: Vec<String>,
}

/// 文の中の命令を、左から
fn calls(line: &str) -> Vec<Call> {
    let c: Vec<char> = line.chars().collect();
    let mut out: Vec<Call> = Vec::new();
    let mut k = 0;
    while k < c.len() {
        let hit = NAMES.iter().find(|n| { let mut it = c[k..].iter(); n.0.chars().all(|x| it.next() == Some(&x)) });
        let Some((name, what)) = hit else {
            k += 1;
            continue;
        };
        let mut open = k + name.chars().count();
        while c.get(open) == Some(&' ') {
            open += 1;
        }
        // rank T（括弧の無い 1 つの名前）
        let (to, args) = if c.get(open) == Some(&'(') {
            let Some((to, args)) = grouped(&c, open) else { break };
            (to, args)
        } else if let Some(end) = single(&c, open) {
            (end, vec![c[open..end].iter().collect()])
        } else {
            k = open.max(k + 1);
            continue;
        };
        out.push(Call { what: *what, from: k, to, args });
        k = to;
    }
    out
}

/// 括弧 `open` の終わりの次と、コンマで分けた中身
pub(super) fn grouped(c: &[char], open: usize) -> Option<(usize, Vec<String>)> {
    let mut depth = 0i32;
    let mut args = vec![String::new()];
    for (k, x) in c.iter().enumerate().skip(open) {
        if matches!(x, '(' | '[' | '⟦' | '⦃') {
            depth += 1;
            if depth == 1 {
                continue;
            }
        }
        if matches!(x, ')' | ']' | '⟧' | '⦄') {
            depth -= 1;
            if depth == 0 {
                return Some((k + 1, args.iter().map(|a| a.trim().to_string()).collect()));
            }
        }
        if *x == ',' && depth == 1 { args.push(String::new()) } else { args.last_mut()?.push(*x) }
    }
    None
}

/// 1 つの名前 `T`・`{phi}`・`T_1` の終わり。後ろに番号の付くもの `T_(…)` は、名前だけではない
fn single(c: &[char], from: usize) -> Option<usize> {
    let mut k = match c.get(from)? {
        '{' => from + c[from..].iter().position(|x| *x == '}')? + 1,
        x if x.is_alphabetic() => from + 1,
        _ => return None,
    };
    if c.get(k) == Some(&'_') {
        let end = (k + 1..c.len()).find(|j| !c[*j].is_ascii_digit()).unwrap_or(c.len());
        if end == k + 1 {
            return None;
        }
        k = end;
    }
    Some(k)
}

/// 命令の値
#[derive(Debug, Clone, PartialEq)]
enum Amount {
    /// 数（文字の式なら、計算エンジンの文だけ）
    Number(Option<Rad>, String),
    List(Vec<Rad>),
    /// 証明できた範囲だけ
    Between(usize, usize),
}

impl Amount {
    fn whole(r: usize) -> Amount {
        Amount::Number(Some(Rad::rational(Rat::from(r as u64))), r.to_string())
    }
    fn range(low: usize, high: usize) -> Amount {
        if low == high { Amount::whole(low) } else { Amount::Between(low, high) }
    }
    fn list(v: &[usize]) -> Amount {
        // 軸 2 本の TT は 1 つだけ: 数
        if let [r] = v { Amount::whole(*r) } else { Amount::List(v.iter().map(|r| Rad::rational(Rat::from(*r as u64))).collect()) }
    }
    fn text(&self) -> Option<String> {
        match self {
            Amount::Number(_, t) => Some(t.clone()),
            Amount::List(v) => Some(format!("({})", v.iter().map(Rad::engine).collect::<Vec<_>>().join(","))),
            Amount::Between(..) => None,
        }
    }
}

/// 命令の答え: 値（図だけの命令は None）と、その命令だけの行の図
struct Reply {
    amount: Option<Amount>,
    scene: Scene,
}

fn scene(a: answers::Answer) -> Scene {
    let mut s = Scene::new(a.kind);
    a.notes.into_iter().for_each(|n| s.note(n));
    s
}

/// 命令 1 つに答える。引数が行列・ほかの種類なら [`Halt::Not`]
fn reply(c: &Call, sheet: &Sheet) -> Result<Reply, Halt> {
    let f = Halt::Fail;
    let one = |n: usize| if c.args.len() == n { Ok(()) } else { Err(Halt::Not) };
    if c.what == What::Tensor {
        one(1)?;
        return symmetric_tensor(&c.args[0], sheet);
    }
    let Some(first) = c.args.first() else { return Err(Halt::Not) };
    let least = if c.what == What::Rank(None) || c.what == What::Near { 3 } else { 2 };
    let (value, given) = match sheet.tensor(first, least) {
        // ベクトル 3 本以上の ⊗ を、クロネッカー積の 1 列の行列とみなして階数 1 と答えない
        Err(Halt::Not) if least == 3 && sheet.chained(first) => return Err(f("このテンソルの成分を、厳密な数（整数・分数・根号・i）で計算できないので、階数を決められません".into())),
        r => r?,
    };
    if value.items.iter().flat_map(|x| x.names()).any(|n| n.starts_with(expr::OPAQUE)) {
        return Err(f("成分に、厳密な数（整数・分数・根号・i）で書けない値（sin・π など）があるので、決められません".into()));
    }
    if c.what == What::Determinant && given.is_none() {
        one(1)?;
        if value.shape != [2, 2, 2] {
            return Err(f(format!("超行列式 Det は、形が 2×2×2 のテンソルだけ計算します（形は {}）", answers::size(&value.shape))));
        }
        let text = two::hyperdeterminant(&Words, &value.items).engine();
        return Ok(Reply { amount: Some(Amount::Number(None, format!("({text})"))), scene: Scene::default() });
    }
    let Some(t) = given else {
        let left = value.constants().err().unwrap_or_default().iter().map(|n| screen_name(n)).collect::<Vec<_>>().join("・");
        return Err(f(format!("{left} の値が決まっていないので、決められません（階数は文字の値で変わります。スライダーにするか、値の行を足してください）")));
    };
    let over = |o: Option<Over>| o.unwrap_or_else(|| answers::natural(&t));
    let number = |r: Result<Reply, String>| r.map_err(Halt::Fail);
    let small = |text: &str| -> Result<usize, Halt> {
        let v = sheet.value_of(text)?;
        let whole = v.constants().ok().filter(|_| v.shape.is_empty()).and_then(|c| usize::try_from(as_int(&c[0].as_rational()?)?).ok());
        whole.ok_or_else(|| Halt::Fail("項の数は、0 以上の整数にしてください".into()))
    };
    if !matches!(c.what, What::Near | What::Search | What::Hosvd | What::Least(_)) {
        one(1)?;
    }
    match c.what {
        What::Rank(o) => number((|| {
            let known = sheet.shortest(first, &value, &t);
            let b = answers::bounds(&t, over(o), known)?;
            Ok(Reply { amount: Some(Amount::range(b.low, b.high)), scene: scene(answers::rank(&t, over(o), known)?) })
        })()),
        What::Border(o) => number((|| {
            let known = sheet.shortest(first, &value, &t);
            let b = answers::border(&t, over(o), known)?;
            Ok(Reply { amount: Some(Amount::range(b.low, b.high)), scene: pictures::approach(&t, over(o), known)? })
        })()),
        What::Least(o) => number(least_terms(&c.args[1..], &value, &t, over(o), sheet)),
        What::Multilinear => number((|| {
            let r = answers::multilinear(&t)?;
            let mut s = Scene::new(format!("展開の階数 {}（多重線形階数。軸ごとに広げた行列の階数）", answers::list(&r)));
            s.note(format!("CP 階数はこの中の最大値 {} 以上。形は {}", r.iter().max().copied().unwrap_or(0), answers::size(&t.shape)));
            Ok(Reply { amount: Some(Amount::list(&r)), scene: s })
        })()),
        What::TrainRanks => number((|| {
            let r = answers::train(&t)?;
            let mut s = Scene::new(format!("TT 分解の内部の次元 {}", answers::list(&r)));
            s.note("左の k 本の軸と残りの軸に分けた行列の、厳密に求めた階数（k = 1, 2, …）");
            Ok(Reply { amount: Some(Amount::list(&r)), scene: s })
        })()),
        What::Determinant => number((|| {
            let (d, why) = answers::determinant(&t)?;
            let mut s = Scene::new(format!("超行列式 {}", d.shown()));
            s.note(why);
            Ok(Reply { amount: Some(Amount::Number(Some(d.clone()), format!("({})", d.engine()))), scene: s })
        })()),
        What::Hosvd if c.args.len() == 1 => number(pictures::hosvd(&t).map(|scene| Reply { amount: None, scene })),
        What::Hosvd | What::Near => {
            one(2)?;
            let v = sheet.value_of(&c.args[1])?;
            let r = v.constants().ok().filter(|_| v.shape.len() == 1).and_then(|c| c.iter().map(|x| usize::try_from(as_int(&x.as_rational()?)?).ok()).collect::<Option<Vec<_>>>());
            let Some(r) = r else { return Err(f("展開の階数は、(1, 1, 1) のように軸ごとの整数で書いてください".into())) };
            number(pictures::nearer(&t, &r).map(|scene| Reply { amount: None, scene }))
        }
        What::Train => number(pictures::train(&t).map(|scene| Reply { amount: None, scene })),
        What::Search => {
            one(2)?;
            number(pictures::search(&t, small(&c.args[1])?).map(|scene| Reply { amount: None, scene }))
        }
        What::Form => {
            let s = answers::symmetry(&t).map_err(f)?;
            let symmetric = s.kind.starts_with("対称テンソル");
            let text = value.items.iter().enumerate().map(|(n, x)| format!("({})*{}", x.engine(), fieldnum::tensor_ranks::index(&t.shape, n).iter().map(|i| letter(*i, t.shape[0])).collect::<Vec<_>>().join("*"))).collect::<Vec<_>>().join("+");
            Ok(Reply { amount: symmetric.then(|| Amount::Number(None, format!("({text})"))), scene: scene(s) })
        }
        What::Tensor => Err(Halt::Not),
    }
}

/// `leastterms(T,(2,2,2),a,b,c)`: 項の数の最小値。`rest` は、ベクトルの動く空間の次元（書いてなければ `()`）と、ベクトルの名前
fn least_terms(rest: &[String], value: &Value, t: &Given, over: Over, sheet: &Sheet) -> Result<Reply, String> {
    let [sizes, names @ ..] = rest else { return Err("leastterms の引数が足りません".into()) };
    let sizes: Vec<usize> = sizes.trim_matches(['(', ')']).split(',').filter_map(|n| n.trim().parse().ok()).filter(|n| *n > 0).collect();
    if names.len() != t.shape.len() {
        return Err(format!("{} の軸は {} 本、右辺の項のベクトルは {} 本なので、比べられません", if t.name.is_empty() { "テンソル" } else { &t.name }, t.shape.len(), names.len()));
    }
    if !sizes.is_empty() && sizes != t.shape {
        return Err(format!("ベクトルの成分の数 {} が、テンソルの形 {} と合いません", answers::list(&sizes), answers::size(&t.shape)));
    }
    // ∃ が無ければ、a_i は一覧で決めたベクトルかもしれない
    let plain = |n: &String| n.trim_matches(['{', '}']).to_string();
    if let Some(n) = names.iter().filter(|_| sizes.is_empty()).find(|n| sheet.owner(&plain(n)).is_some() || sheet.owner(&format!("{}1", plain(n))).is_some()) {
        return Err(format!("{} はほかの行で決めてあります。どんなベクトルでもよいなら、∃ と動く所（∈ ℝⁿ）を書いてください", screen_name(&plain(n))));
    }
    let known = sheet.shortest(&t.name, value, t);
    let b = answers::bounds(t, over, known)?;
    let mut s = scene(answers::rank(t, over, known)?);
    s.kind = format!("和で書ける項の数の最小値は {}", s.kind);
    Ok(Reply { amount: Some(Amount::range(b.low, b.high)), scene: s })
}

/// 斉次多項式の変数
fn letter(i: usize, n: usize) -> String {
    if n <= 3 { ["x", "y", "z"][i].into() } else { format!("x_{}", i + 1) }
}

/// `symtensor(x^3+3x^2y)`: 斉次多項式の対称テンソル
fn symmetric_tensor(text: &str, sheet: &Sheet) -> Result<Reply, Halt> {
    let v = sheet.value_of(text)?;
    if !v.shape.is_empty() {
        return Err(Halt::Not);
    }
    let own = |n: &String| ["x", "y", "z"].iter().position(|x| x == n);
    if let Some(n) = v.items[0].names().find(|n| own(n).is_none()) {
        return Err(Halt::Fail(format!("symtensor の多項式の変数は x・y・z です（{} の値が決まっていません）", screen_name(n))));
    }
    let n = v.items[0].names().filter_map(own).max().map_or(2, |k| (k + 1).max(2));
    let Some(form) = v.items[0].form(n) else { return Err(Halt::Fail("symtensor には、負の冪の無い多項式を書いてください".into())) };
    let d = form.keys().map(|e| e.iter().sum::<usize>()).max().unwrap_or(0);
    let f = surds::Surds::default();
    let Some(items) = fieldnum::tensor_ranks::symmetric::tensor(&f, n, d, &form).filter(|_| d >= 2) else {
        return Err(Halt::Fail("対称テンソルに対応するのは、どの項の次数も同じ（2 以上）の多項式です".into()));
    };
    let t = Given { name: String::new(), shape: vec![n; d], items };
    let parts: Vec<String> = t.items.iter().enumerate().filter(|x| !x.1.is_zero()).map(|(k, x)| format!("t_{} = {}", fieldnum::tensor_ranks::index(&t.shape, k).iter().map(|i| (i + 1).to_string()).collect::<String>(), x.shown())).collect();
    let mut s = Scene::new(format!("形 {} の対称テンソル", answers::size(&t.shape)));
    s.note(format!("0 でない成分: {}（番号を入れ替えても同じ値。xᵃyᵇ の係数を、同じ番号の組の数で割る）", if parts.is_empty() { "無し".into() } else { parts.join(", ") }));
    if t.shape.len() > 2 {
        s.note(answers::rank(&t, Over::Real, None).map_err(Halt::Fail)?.kind);
    }
    Ok(Reply { amount: None, scene: s })
}

/// 展開 `T_((1))` を行列の文に。使った所の並べ方の注も
fn unfoldings(line: &str, sheet: &Sheet) -> Result<Option<(String, Vec<String>)>, String> {
    let c: Vec<char> = line.chars().collect();
    let (mut out, mut notes) = (String::new(), Vec::new());
    let (mut from, mut k) = (0, 0);
    while k < c.len() {
        let end = if c[k] == '{' || c[k].is_alphabetic() && (k == 0 || c[k - 1] != '@' && c[k - 1] != '{') { name_end(&c, k) } else { None };
        let Some(end) = end else {
            k += 1;
            continue;
        };
        let rest: String = c[end..].iter().take(12).collect();
        let axis = rest.strip_prefix("_((").and_then(|r| r.split_once("))")).and_then(|r| r.0.parse::<usize>().ok().map(|a| (a, 5 + r.0.len())));
        let Some((axis, len)) = axis else {
            k = end;
            continue;
        };
        let name: String = c[k..end].iter().collect();
        match sheet.tensor(&name, 2) {
            Ok((_, Some(t))) => {
                let (m, note) = answers::unfolding(&t, axis)?;
                out.extend(&c[from..k]);
                from = end + len;
                // 転置 T_((1))^(T) の T は、テンソルの名前でない
                if c.get(from..from + 4) == Some(&['^', '(', 'T', ')']) {
                    out += &transposed(&m);
                    from += 4;
                } else {
                    out += &m;
                }
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
            Ok((v, None)) => return Err(format!("{} の値が決まっていないので、展開の行列を作れません", v.constants().err().unwrap_or_default().iter().map(|n| screen_name(n)).collect::<Vec<_>>().join("・"))),
            Err(Halt::Fail(e)) => return Err(e),
            Err(Halt::Not) => {}
        }
        k = end + len;
    }
    out.extend(&c[from..]);
    Ok((from > 0).then_some((out, notes)))
}

/// 行列の文 `⟦a,b;c,d⟧` の転置
fn transposed(m: &str) -> String {
    let rows: Vec<Vec<&str>> = m.trim_matches(['⟦', '⟧']).split(';').map(|r| r.split(',').collect()).collect();
    let cols: Vec<String> = (0..rows[0].len()).map(|j| rows.iter().map(|r| r[j]).collect::<Vec<_>>().join(",")).collect();
    format!("⟦{}⟧", cols.join(";"))
}

/// 名前（1 文字か `{…}`）の終わり
fn name_end(c: &[char], from: usize) -> Option<usize> {
    if c[from] == '{' { Some(from + c[from..].iter().position(|x| *x == '}')? + 1) } else { Some(from + 1) }
}

/// 行の行き先
enum Fate {
    Keep,
    /// 書き直した文と、注
    Pass(String, Vec<String>),
    Mine(Box<Scene>, Option<String>),
    /// 名前を決める行
    Named(String, Box<Scene>),
}

/// 行の関係の記号
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Sign {
    fn of(t: &Tok) -> Option<Sign> {
        Some(match t {
            Tok::Rel(Rel::Eq) => Sign::Eq,
            Tok::Rel(Rel::Lt) => Sign::Lt,
            Tok::Rel(Rel::Le) => Sign::Le,
            Tok::Rel(Rel::Gt) => Sign::Gt,
            Tok::Rel(Rel::Ge) => Sign::Ge,
            Tok::Sym('≠') => Sign::Ne,
            _ => return None,
        })
    }
}

/// 関係の記号で 2 つに分けた行（関係が 1 つのときだけ）
fn sides(line: &str) -> Option<(String, Sign, String)> {
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| Sign::of(t).is_some())?;
    let sign = Sign::of(s.tok(at)?)?;
    let right = s.from(at + 1);
    let more = Scan::new(&right)?.outside(|t| Sign::of(t).is_some() || matches!(t, Tok::Comma | Tok::Sym('∧' | '∨' | '⇒' | '⇔')));
    (!more).then(|| (s.until(at), sign, right))
}

/// 答えの行なら、その図（真偽の文は種類の文に）
pub(super) fn answered(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    Ok(match read(line, sheet)? {
        Fate::Mine(s, _) => Some(*s),
        _ => None,
    })
}

fn read(line: &str, sheet: &Sheet) -> Result<Fate, String> {
    let quiet = |r: Result<Reply, Halt>| match r {
        Ok(r) => Ok(Some(r)),
        Err(Halt::Not) => Ok(None),
        Err(Halt::Fail(e)) => Err(e),
    };
    if let Some(s) = limit(line, sheet)? {
        return Ok(Fate::Mine(Box::new(s), None));
    }
    if let Some(s) = stated::read(line, sheet)? {
        return Ok(Fate::Mine(Box::new(s), None));
    }
    // disc(det(xA+B)) の行列式・P=uvᵀ−vuᵀ の成分 P_12
    if let Some(text) = forms::bundles(line, sheet).or_else(|| forms::entries(line, sheet)) {
        return Ok(match read(&text, sheet)? {
            Fate::Keep => Fate::Pass(text, Vec::new()),
            fate => fate,
        });
    }
    // 展開 T_((1)) は、先に行列の文に（rank(T_((1))) などの中でも）
    if let Some((text, notes)) = unfoldings(line, sheet)? {
        return Ok(match read(&text, sheet)? {
            Fate::Keep => Fate::Pass(text, notes),
            Fate::Pass(t, more) => Fate::Pass(t, [notes, more].concat()),
            Fate::Named(..) => Fate::Keep,
            Fate::Mine(mut s, v) => {
                notes.iter().for_each(|n| s.note(n.clone()));
                Fate::Mine(s, v)
            }
        });
    }
    let found = calls(line);
    let whole = |text: &str| -> Option<Call> {
        let t = text.trim();
        calls(t).into_iter().next().filter(|c| c.from == 0 && c.to == t.chars().count())
    };
    // 命令だけの行
    if let Some(c) = whole(line) {
        if let Some(r) = quiet(reply(&c, sheet))? {
            let value = r.amount.as_ref().and_then(Amount::text);
            // 文字の式（文字の残った Det(T)・斉次多項式の symform は図の行）は、式の行として今までの道へ
            return Ok(match (&value, r.scene.kind.is_empty()) {
                (Some(v), true) => Fate::Pass(v.clone(), Vec::new()),
                _ => Fate::Mine(Box::new(r.scene), value),
            });
        }
    }
    if let Some(s) = forms::equal(line, sheet)? {
        return Ok(Fate::Mine(Box::new(s), None));
    }
    // 命令のある等式・不等式
    if let Some((l, rel, r)) = sides(line).filter(|_| !found.is_empty()) {
        if let Some(s) = compared(&l, rel, &r, &whole, sheet)? {
            return Ok(Fate::Mine(Box::new(s), None));
        }
    }
    if let Some(s) = decomposed(line, sheet)? {
        return Ok(Fate::Mine(Box::new(s), None));
    }
    if let Some((n, s)) = moving(line, sheet) {
        return Ok(Fate::Named(n, Box::new(s)));
    }
    // 式の中の命令は、値の文に
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for call in &found {
        let Some(r) = quiet(reply(call, sheet))? else {
            if matches!(call.what, What::Rank(None) | What::Near) {
                continue;
            }
            let name = NAMES.iter().find(|n| n.1 == call.what).map_or("", |n| n.0).trim_matches(['{', '}']);
            return Err(format!("{name} には、成分を厳密な数（整数・分数・根号・i）で書いたテンソルか行列を渡してください（T=(1,0)⊗(1,0)⊗(0,1)+(0,1)⊗(1,1)⊗(1,0) の形）"));
        };
        let text = match r.amount {
            Some(a) => a.text().ok_or_else(|| format!("{}。値が 1 つに決まらないので、式の中では使えません", r.scene.kind))?,
            None => return Err(format!("{} は、行にそれだけで書いてください", c[call.from..call.to].iter().collect::<String>().replace(['{', '}'], ""))),
        };
        out.extend(&c[from..call.from]);
        out += &text;
        from = call.to;
    }
    out.extend(&c[from..]);
    Ok(if out == line { Fate::Keep } else { Fate::Pass(out, Vec::new()) })
}

/// `rank(T) = 3`・`mlrank(T) = (2,2,2)`・`Det(T) > 0`・`rank_ℝ(T) > rank_ℂ(T)`。読めない辺があれば None
fn compared(l: &str, rel: Sign, r: &str, whole: &dyn Fn(&str) -> Option<Call>, sheet: &Sheet) -> Result<Option<Scene>, String> {
    let side = |text: &str| -> Result<Option<(Amount, Option<Scene>)>, String> {
        if let Some(c) = whole(text) {
            return match reply(&c, sheet) {
                Ok(r) => Ok(r.amount.map(|a| (a, Some(r.scene)))),
                Err(Halt::Not) => Ok(None),
                Err(Halt::Fail(e)) => Err(e),
            };
        }
        let Ok(v) = sheet.value_of(text) else { return Ok(None) };
        let Ok(c) = v.constants() else { return Ok(None) };
        Ok(match v.shape.len() {
            0 => Some((Amount::Number(Some(c[0].clone()), c[0].engine()), None)),
            1 => Some((Amount::List(c), None)),
            _ => None,
        })
    };
    let (Some((a, first)), Some((b, second))) = (side(l)?, side(r)?) else { return Ok(None) };
    if first.is_none() && second.is_none() {
        return Ok(None);
    }
    let Some(truth) = judge(&a, rel, &b) else { return Ok(None) };
    // T=…, rank 3=… のような定義の行でなく、比べる行。答えの文の後ろに、両辺の命令の答え
    let said: Vec<String> = [&first, &second].iter().filter_map(|s| s.as_ref().map(|s| s.kind.clone())).collect();
    let mut out = Scene::new(match truth {
        Truth::Yes => format!("成り立つ（真）。{}", said.join(" ／ ")),
        Truth::No => format!("成り立たない（偽）。{}", said.join(" ／ ")),
        Truth::Open => format!("真か偽か、ここでは決められません。{}", said.join(" ／ ")),
    });
    for s in [first, second].into_iter().flatten() {
        s.notes.into_iter().for_each(|n| out.note(n));
        out.graphs.extend(s.graphs);
    }
    Ok(Some(out))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Truth {
    Yes,
    No,
    Open,
}

/// 2 つの値の関係。比べられない組なら None
fn judge(a: &Amount, rel: Sign, b: &Amount) -> Option<Truth> {
    let sure = |x: bool| Some(if x { Truth::Yes } else { Truth::No });
    let minus = |x: &Rad, y: &Rad| x.add(&y.scale(&-Rat::ONE));
    match (a, b) {
        (Amount::List(x), Amount::List(y)) => {
            let same = x.len() == y.len() && x.iter().zip(y).all(|(p, q)| minus(p, q).is_zero());
            match rel {
                Sign::Eq => sure(same),
                Sign::Ne => sure(!same),
                _ => None,
            }
        }
        (Amount::Number(Some(x), _), Amount::Number(Some(y), _)) => {
            let d = minus(x, y);
            let holds = |f: fn(i32) -> bool| surds::sign(&d).map(|s| if f(s) { Truth::Yes } else { Truth::No });
            match rel {
                Sign::Eq => sure(d.is_zero()),
                Sign::Ne => sure(!d.is_zero()),
                Sign::Lt => holds(|s| s < 0),
                Sign::Le => holds(|s| s <= 0),
                Sign::Gt => holds(|s| s > 0),
                Sign::Ge => holds(|s| s >= 0),
            }
        }
        (Amount::Between(..), Amount::Number(Some(_), _)) | (Amount::Number(Some(_), _), Amount::Between(..)) | (Amount::Between(..), Amount::Between(..)) => {
            // 端の全部の組で同じ答えなら、その答え（単調なので端だけでよい。等号は、範囲が離れているときだけ偽）
            let ends = |x: &Amount| -> Vec<Amount> { if let Amount::Between(l, h) = x { vec![Amount::whole(*l), Amount::whole(*h)] } else { vec![x.clone()] } };
            let all = |rel: Sign| -> Option<Vec<Truth>> { ends(a).iter().flat_map(|x| ends(b).into_iter().map(move |y| (x.clone(), y))).map(|(x, y)| judge(&x, rel, &y)).collect() };
            let steady = |v: Vec<Truth>| if v.iter().all(|t| *t == v[0]) { v[0] } else { Truth::Open };
            match rel {
                Sign::Eq | Sign::Ne => {
                    let apart = steady(all(Sign::Lt)?) == Truth::Yes || steady(all(Sign::Gt)?) == Truth::Yes || !whole_number(a) || !whole_number(b);
                    Some(match (apart, rel == Sign::Eq) {
                        (false, _) => Truth::Open,
                        (true, true) => Truth::No,
                        (true, false) => Truth::Yes,
                    })
                }
                r => Some(steady(all(r)?)),
            }
        }
        _ => None,
    }
}

/// 整数（か、整数の範囲）
fn whole_number(a: &Amount) -> bool {
    match a {
        Amount::Number(Some(x), _) => x.as_rational().is_some_and(|q| as_int(&q).is_some()),
        _ => true,
    }
}

/// 分解の行 $T=a_1\otimes b_1\otimes c_1+\cdots$: T がほかの行で決めてある（この行より前の定義がある）とき、全部の成分で比べる
fn decomposed(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    if !line.contains('⊗') {
        return Ok(None);
    }
    let Some((l, Sign::Eq, r)) = sides(line) else { return Ok(None) };
    // この行が T を決める行なら、比べる相手は無い。左が 1 つの名前でない等式は、今までの道
    let owner = definition(line).and_then(|(n, _)| sheet.owner(&n));
    if owner.is_none_or(|x| x.trim() == line.trim()) {
        return Ok(None);
    }
    let side = |t: &str| match sheet.tensor(t, 3) {
        Ok(v) => Ok(Some(v)),
        Err(Halt::Not) => Ok(None),
        Err(Halt::Fail(e)) => Err(e),
    };
    let (Some((_, Some(a))), Some((v, Some(b)))) = (side(&l)?, side(&r)?) else { return Ok(None) };
    let Some(count) = v.count() else { return Ok(None) };
    Ok(Some(scene(answers::written(&a, &b, count)?)))
}

/// 引数で動く、軸が 3 本以上のテンソルの定義の行 `S(h)=…`（引数の無い定義は [`crate::tensors`] が読む）
fn moving(line: &str, sheet: &Sheet) -> Option<(String, Scene)> {
    if !line.contains('⊗') {
        return None;
    }
    let (name, args, body) = function(line)?;
    let v = sheet.value_of(&body).ok().filter(|v| v.shape.len() >= 3)?;
    let mut out = Scene::new(format!("{}({}) の定義。形 {} のテンソル", screen_name(&name), args.iter().map(|a| screen_name(a)).collect::<Vec<_>>().join(", "), answers::size(&v.shape)));
    out.note(match v.constants() {
        Ok(items) => format!("0 でない成分は {}", nonzero(&Given { name: String::new(), shape: v.shape.clone(), items })),
        Err(left) => format!("成分は {} の式", left.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join("・")),
    });
    Some((name, out))
}

/// $\lim_{h\to0}S(h)$ と $\lim_{h\to0}S(h)=T$（S は軸が 2 本以上の、⊗ の式）
fn limit(line: &str, sheet: &Sheet) -> Result<Option<Scene>, String> {
    if !line.trim_start().starts_with("@lim(") {
        return Ok(None);
    }
    let (left, right) = match sides(line) {
        Some((l, Sign::Eq, r)) => (l, Some(r)),
        Some(_) => return Ok(None),
        None => (line.to_string(), None),
    };
    let c: Vec<char> = left.trim().chars().collect();
    let Some((end, args)) = grouped(&c, 4) else { return Ok(None) };
    let [h, to] = &args[..] else { return Ok(None) };
    // スライダーと同じ名前でも、束縛した h は文字のまま（値を入れない）
    let hidden: Params = sheet.params.iter().filter(|p| p.0 != h).map(|(k, v)| (k.clone(), *v)).collect_tree();
    let inner = Sheet { params: &hidden, lines: sheet.lines.iter().copied().filter(|l| definition(l).is_none_or(|d| d.0 != *h)).collect(), functions: sheet.functions.clone(), basis: sheet.basis.clone(), used: RefCell::default(), units: Cell::new(false), busy: RefCell::default(), known: RefCell::default(), opened: Cell::new(false) };
    let far_end = to.trim() == "∞";
    if to.trim() != "0" && !far_end || !Scan::new(h).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_)))) {
        return Ok(None);
    }
    let Some(Tok::Var(h)) = Scan::new(h).and_then(|s| s.tok(0).cloned()) else { return Ok(None) };
    // n → ∞ は、1/n → 0 と同じ: n に、文字 1/n の逆数を入れる
    let body: String = c[end..].iter().collect();
    // ‖S(h) − T‖ → 0 は、S(h) − T の全部の成分が 0 に近づくこと
    let inside = right.as_ref().filter(|r| r.trim() == "0").and_then(|_| {
        let b: Vec<char> = body.trim().chars().collect();
        let (to, args) = grouped(&b, 5).filter(|_| body.trim().starts_with("@norm("))?;
        (to == b.len()).then(|| args.join(","))
    });
    let normed = inside.is_some();
    let body = inside.unwrap_or(body);
    let (h, read) = if far_end {
        let small = format!("1/{h}");
        let v = inner.value_with(&body, &[(h.clone(), Value::reciprocal(&small))]);
        (small, v.and_then(|v| if v.shape.len() < 2 { Err(Halt::Not) } else { Ok((v, None)) }).map_err(|e| if inner.ours(&body) { e } else { Halt::Not }))
    } else {
        (h, inner.tensor(&body, 2))
    };
    let v = match read {
        // 行列の極限は、今までの道
        Ok((v, _)) if v.terms.is_some() || normed => v,
        Ok(_) | Err(Halt::Not) => return Ok(None),
        Err(Halt::Fail(e)) => return Err(e),
    };
    sheet.used.borrow_mut().extend(inner.uses());
    // h のほかに決めていない文字があれば、ここでは決めない
    if v.items.iter().any(|x| x.powers(&h).is_none()) {
        return Ok(None);
    }
    let place = |n: usize| answers::place(&fieldnum::tensor_ranks::index(&v.shape, n));
    let far = match v.limit(&h) {
        Ok(l) => l,
        Err((n, low)) => {
            let head = if right.is_some() { "成り立たない（偽）。" } else { "" };
            return Ok(Some(Scene::new(format!("{head}収束しない（成分 {} が {} の速さで発散）", place(n), match (h.strip_prefix("1/"), -low) { (Some(n), 1) => screen_name(n), (Some(n), k) => format!("{}^{k}", screen_name(n)), (None, 1) => format!("1/{}", screen_name(&h)), (None, k) => format!("1/{}^{k}", screen_name(&h)) }))));
        }
    };
    let to = Given { name: String::new(), shape: far.shape.clone(), items: far.constants().unwrap_or_default() };
    let mut out = Scene::new("");
    if let Some(r) = right {
        let r = match if normed { Ok((far.clone(), Some(Given { name: String::new(), shape: to.shape.clone(), items: vec![Rad::default(); to.items.len()] }))) } else { sheet.tensor(&r, 2) } {
            Ok((_, Some(r))) => r,
            Ok(_) | Err(Halt::Not) => return Ok(None),
            Err(Halt::Fail(e)) => return Err(e),
        };
        if r.shape != to.shape {
            return Err(format!("左の形は {}、右の形は {} なので、比べられません", answers::size(&to.shape), answers::size(&r.shape)));
        }
        let differ = to.items.iter().zip(&r.items).position(|(a, b)| a != b);
        out.kind = match differ {
            Some(n) => format!("成り立たない（偽）。極限の成分 {} は {}、右は {}", place(n), to.items[n].shown(), r.items[n].shown()),
                None => format!("成り立つ（真）。全部の成分で、{} の負の冪が消えて、残りの定数項が右辺と等しい", screen_name(&h)),
        };
    } else {
        out.kind = format!("極限は形 {} のテンソル。0 でない成分は {}", answers::size(&to.shape), nonzero(&to));
    }
    if to.shape.len() >= 3 && !normed {
        let over = answers::natural(&to);
        let b = answers::bounds(&to, over, None)?;
        let edge = answers::border(&to, over, None)?;
        let (low, from) = (edge.low, edge.from);
        let rank = b.exact().map_or(format!("{} 以上 {} 以下", b.low, b.high), |r| r.to_string());
        let near = v.count().unwrap_or(0);
        out.note(format!("極限の CP 階数は {rank}（{}）。{} ≠ 0 では {near} 項の和", answers::field(over), screen_name(&h)));
        out.note(match (near, low) {
            (n, l) if n == l => format!("{n} 項の和で近づけ、{from}から {l} 項より少なくはできないので、境界階数は {n}"),
            (n, l) if n > 0 => format!("境界階数は {n} 以下（この列）、{from}から {l} 以上"),
            (_, l) => format!("{from}から、境界階数は {l} 以上"),
        });
    }
    if let Some(g) = curves(&v, &far, &h) {
        out.graphs.push(g);
    }
    Ok(Some(out))
}

/// 0 でない成分の文（多ければ数だけ）
fn nonzero(t: &Given) -> String {
    let all: Vec<usize> = (0..t.items.len()).filter(|n| !t.items[*n].is_zero()).collect();
    match all.len() {
        0 => "無し（0 のテンソル）".into(),
        1..=8 => all.iter().map(|n| format!("{}: {}", answers::place(&fieldnum::tensor_ranks::index(&t.shape, *n)), t.items[*n].shown())).collect::<Vec<_>>().join("、"),
        n => format!("{n} 個"),
    }
}

/// 近づく誤差と、項のノルムの最大値。誤差は、極限を引いた式に h を入れて測る（桁落ちしない）
fn curves(v: &Value, far: &Value, h: &str) -> Option<MiniSeries> {
    let terms = v.terms.as_ref()?;
    let rest = v.minus(far);
    let c = |x: &expr::Letters, t: f64| { let z = x.at(t); C(z.0, z.1) };
    let xs: Vec<f64> = (0..=32).map(|k| 10f64.powf(-f64::from(k) / 8.0)).collect();
    let error = xs.iter().map(|t| numeric::norm(&rest.items.iter().map(|x| c(x, *t)).collect::<Vec<_>>())).collect();
    let longest = xs.iter().map(|t| terms.iter().map(|s| s.iter().map(|a| numeric::norm(&a.iter().map(|x| c(x, *t)).collect::<Vec<_>>())).product::<f64>()).fold(0.0, f64::max)).collect();
    let name = screen_name(h);
    Some(MiniSeries {
        title: format!("{name} を 0 に近づけたときの、誤差と係数"),
        xs,
        series: vec![Series { name: "極限との誤差".into(), ys: error }, Series { name: "項のノルムの最大値".into(), ys: longest }],
        log: [true, true],
        follow: Follow::None,
    })
}

/// [`open`] の書き直し
pub(crate) struct Opened {
    pub src: String,
    /// 使ったスライダーと定義
    pub uses: Vec<String>,
    /// 行の番号と、その行に添える注（後の段が行を書き直してから付ける。[`crate::textbook::tell`]）
    pub notes: Vec<(usize, String)>,
}

/// 式の一覧 `src` と、これから読む行 `rows` を書き直す。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<Opened>, String> {
    if !src.lines().chain(rows.iter().map(String::as_str)).any(hint) {
        return Ok(None);
    }
    // Σ_{i=1}^{n} e_i⊗e_i⊗e_i は、項を並べた行に
    let mut changed = false;
    let spread = |l: &str| forms::spread(l).unwrap_or_else(|| l.to_string());
    let wide = src.lines().map(spread).collect::<Vec<_>>().join("\n");
    let src = if wide == src.lines().collect::<Vec<_>>().join("\n") { src } else {
        changed = true;
        &wide
    };
    for r in rows.iter_mut() {
        let w = spread(r);
        changed |= w != *r;
        *r = w;
    }
    let before = rows.to_vec();
    let mut lines: Vec<&str> = Vec::new();
    for l in src.lines().chain(before.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()) {
        if !lines.contains(&l) {
            lines.push(l);
        }
    }
    // 同じ名前の関数を自分で決めていれば、そちら。引数がほかの行で決めた名前（Det(T)=0 の T）なら、定義でなく等式
    let given = |n: &String| lines.iter().any(|l| (l.contains('=') || l.contains('∈')) && Scan::new(l).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if v == n)));
    if lines.iter().filter(|l| l.starts_with('{')).filter_map(|l| function(l)).any(|f| NAMES.iter().any(|n| n.0.trim_matches(['{', '}']) == f.0) && !f.1.iter().any(given)) {
        return Ok(None);
    }
    let sheet = Sheet::new(lines, params);
    let (mut uses, mut said) = (Vec::new(), Vec::new());
    for (k, r) in rows.iter_mut().enumerate().filter(|(_, r)| hint(r)) {
        sheet.used.borrow_mut().clear();
        sheet.units.set(false);
        let line = r.trim().to_string();
        match read(&line, &sheet)? {
            Fate::Keep => {}
            Fate::Pass(text, notes) => {
                said.extend(notes.into_iter().map(|n| (k, n)));
                uses.extend(sheet.uses());
                *r = text;
                changed = true;
            }
            fate => {
                let (mut scene, value, name) = match fate {
                    Fate::Named(n, s) => (s, None, Some(n)),
                    Fate::Mine(s, v) => (s, v, None),
                    _ => continue,
                };
                if sheet.units.get() {
                    scene.note(format!("e₁, e₂, … は ℝ^{} の標準基底（⊗ の式に出る最大の番号まで。2 以上）", sheet.basis.get()));
                }
                let shown = Shown { scene: *scene, name, uses: sheet.uses(), value };
                let n = format!("{line}{shown:?}").bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
                let key = format!("{KEY}{})", n % 1_000_000_007);
                // 書き直した後の一覧で、もう一度ここを通る。答えの番号の行は、そのまま残す
                SHOWN.with(|s| {
                    let mut s = s.borrow_mut();
                    s.retain(|x| x.0 != key);
                    if s.len() >= 64 {
                        s.remove(0);
                    }
                    s.push((key.clone(), shown));
                });
                *r = key;
                changed = true;
            }
        }
    }
    let out: Vec<String> = src
        .lines()
        .map(|l| match if hint(l) { read(l.trim(), &sheet) } else { Ok(Fate::Keep) } {
            Ok(Fate::Pass(t, _)) => {
                changed = true;
                t
            }
            // 答えだけの行は、ほかの行からは使われない。読めない行の誤りは、その行を読むときに出る
            _ => l.to_string(),
        })
        .collect();
    Ok(changed.then(|| Opened { src: out.join("\n"), uses, notes: said }))
}

/// 行 `@tensorrank(番号)` の図
pub(crate) fn row(row: &crate::views::Row) -> Result<crate::views::Shaped, String> {
    let Some(s) = shown(row.source) else { return Ok(crate::views::Shaped::No) };
    crate::exterior::mark(&s.uses);
    if let Some(n) = &s.name {
        crate::expand::mark_def_line(n, Some(s.scene.kind.clone()));
    }
    crate::expand::set_kind(s.scene.kind.clone());
    Ok(crate::views::Shaped::Scene(s.scene))
}

fn shown(source: &str) -> Option<Shown> {
    if !source.trim_start().starts_with(KEY) {
        return None;
    }
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 右下の値
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let s = shown(source)?;
    Some(match s.value {
        Some(v) if !v.contains(',') => crate::exact::evaluate(&v, params),
        Some(v) => {
            let text = v.replace(',', ", ");
            let mut rep = Report::new(Outcome::Found(Term::Sym(text.clone())));
            rep.input_latex = text.clone();
            rep.latex = text;
            rep
        }
        None => Report::new(Outcome::NotFound("答えは式の下に書きました".into())),
    })
}
