//! 式の一覧から、性質の行（写像の値どうしの等式）を読む（文書 35 の DT3）: 定義されている名前・等式の左右・文字の役（ベクトル・数・行列）・
//! 引数の 1 次結合だけの恒等式（線型かを示すのに使う）

use fieldnum::trees::CollectTree as _;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use fieldnum::multilinear::{Arg, Identity, Poly, Rat, Term};

use super::value::{component, identity, unit};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};

/// 番号の文字の付いた基本のベクトル $e_i$ の名前の頭（`{basis_i}`。[`super::kronecker`]）
pub(super) const BASIS: &str = "basis_";
/// 座標の文字。∀ の無い行に、これが引数の外や組の中に出てくれば、性質でなく図の行
const COORDS: [&str; 3] = ["x", "y", "z"];

/// 式の一覧
pub(super) struct Sheet<'a> {
    pub params: &'a Params,
    pub lines: Vec<String>,
    scans: Vec<Option<Scan>>,
    /// ほかの行が決めた名前と、値の行 `A=…` なら右辺の文
    defined: BTreeMap<String, Option<String>>,
    /// 関数の定義 `g(a,b)=…` の引数と右辺の文
    functions: BTreeMap<String, (Vec<String>, String)>,
    depth: Cell<usize>,
}

/// ∀ で動く文字
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Given {
    /// 成分の数（1 なら数）
    pub size: usize,
    /// 範囲が全部か（区間の一部だけなら、0・1 を入れて線型を示すのには使えない。恒等式としては同じ）
    pub whole: bool,
}

/// 文字の役
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    /// 写像の引数（位置）
    Vector(usize),
    Scalar,
    Matrix,
}

/// 等式の行 1 つ
#[derive(Debug, Clone)]
pub(super) struct Row {
    /// 一覧の中の番号
    pub line: usize,
    pub left: Expr,
    pub right: Expr,
    pub given: BTreeMap<String, Given>,
    pub roles: BTreeMap<String, Role>,
    /// 引数の数（行の中の呼び出しの、いちばん少ないもの）
    pub arity: usize,
    pub identity: Option<Identity>,
    /// ∀ の無い行に、座標の文字がある
    pub coordinates: bool,
    /// 番号の文字の付いた基本のベクトル $e_i$ の名前（`basis_i`）
    pub indices: Vec<String>,
    /// 線型でも入れ替えでもない、2 つ以上の文字の関数の等式 $f(xy)=f(x)+f(y)$
    pub functional: bool,
}

/// 名前を呼び出す行かもしれないか（字の並びだけの、早い見分け）: 同じ字の後ろの `(` が 2 回以上か、同じ文字を 2 回渡している
pub(super) fn maybe(line: &str) -> bool {
    if !line.contains('=') || arithmetic(line) {
        return false;
    }
    let mut seen: Vec<char> = Vec::new();
    let mut before = ' ';
    for (at, c) in line.char_indices() {
        if c == '(' && (before.is_alphanumeric() || before == '}') {
            if seen.contains(&before) {
                return true;
            }
            seen.push(before);
            let inner = line[at + 1..].split(['(', ')']).next().unwrap_or("");
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if parts.iter().enumerate().any(|(k, p)| !p.is_empty() && parts[..k].contains(p)) {
                return true;
            }
        }
        if c != ' ' {
            before = c;
        }
    }
    false
}

/// 自然数だけを動く文の、積での値 $\varphi(mn)$・$\sigma(mn)$ は、数論の関数の文（決めていない準同型 $\varphi$ の性質は、$\varphi(m+n)$ か、群・ℤ の上で書く）
fn arithmetic(line: &str) -> bool {
    let mut heads = line.split("@forall(").skip(1).peekable();
    if heads.peek().is_none() || !heads.all(|h| h.split_once(')').is_some_and(|(r, _)| r.trim_end().ends_with("∈ℕ"))) {
        return false;
    }
    ["phi", "sigma", "tau", "mu"].iter().any(|n| {
        line.split(n).skip(1).any(|t| t.trim_start().strip_prefix('(').and_then(|t| t.split_once(')')).is_some_and(|(v, _)| v.len() == 2 && v.bytes().all(|c| c.is_ascii_lowercase()) && v.as_bytes()[0] != v.as_bytes()[1]))
    })
}

/// 写像の宣言 `@mapdecl(D;2,2;1)` の、名前・引数の大きさ・値の大きさ（大きさは `2` か `2x2`）
pub(super) fn declaration(line: &str) -> Option<(String, Vec<super::value::Shape>, super::value::Shape)> {
    use super::value::Shape;
    let inner = line.trim().strip_prefix("@mapdecl(")?.strip_suffix(')')?;
    let [name, takes, gives] = inner.split(';').collect::<Vec<_>>().try_into().ok()?;
    let shape = |t: &str| {
        Some(match t.trim().split_once('x') {
            Some((a, b)) if a == b => Shape::Mat(a.parse().ok().filter(|n| *n >= 1)?),
            Some(_) => return None,
            None => match t.trim().parse::<usize>().ok()? {
                0 => return None,
                1 => Shape::Num,
                n => Shape::Vec(n),
            },
        })
    };
    let name = Scan::new(name).and_then(|s| if let (Some(Tok::Var(v)), 1) = (s.tok(0), s.len_tokens()) { Some(v.clone()) } else { None })?;
    Some((name, takes.split(',').map(shape).collect::<Option<_>>()?, shape(gives)?))
}

impl<'a> Sheet<'a> {
    pub fn new(lines: Vec<String>, params: &'a Params) -> Sheet<'a> {
        let scans: Vec<Option<Scan>> = lines.iter().map(|l| Scan::new(l)).collect();
        let mut s = Sheet { params, lines, scans, defined: BTreeMap::new(), functions: BTreeMap::new(), depth: Cell::new(0) };
        // 値の行の名前を先に覚える（`D(A,B)=1` の A・B が点なら、D の定義でなく値の行）
        for heads in [false, true] {
            (0..s.lines.len()).for_each(|k| s.define(k, heads));
        }
        s
    }

    /// 行 `k` が決める名前を覚える（`heads` なら、関数の形 `f(a,b)=…` の行だけ）
    fn define(&mut self, k: usize, heads: bool) {
        if let Some(name) = self.lines[k].strip_prefix("@arrow").and_then(Scan::new).and_then(|s| s.names().into_iter().next()) {
            self.defined.insert(name, None);
            return;
        }
        // 規則まで書いた空間の間の写像（文書 37 の LN5）
        if let Some(name) = self.lines[k].strip_prefix("@spacemap(").filter(|t| !t.ends_with(";;)")).and_then(|t| t.split(';').next()).and_then(Scan::new).and_then(|s| s.names().into_iter().next()) {
            self.defined.insert(name, None);
            return;
        }
        let Some(s) = &self.scans[k] else {
            // 字句に分けられない行（`X∼N(0,1)` の仲間など）は、頭の名前だけ
            let head: String = self.lines[k].chars().take_while(|c| c.is_alphabetic()).collect();
            if head.chars().count() == 1 {
                self.defined.insert(head, None);
            }
            return;
        };
        let Some(Tok::Var(name)) = s.tok(0) else { return };
        if heads != (s.tok(1) == Some(&Tok::LParen)) {
            return;
        }
        match s.tok(1) {
            Some(Tok::Rel(Rel::Eq)) => {
                self.defined.insert(name.clone(), Some(s.from(2)));
            }
            Some(Tok::LParen) => {
                let Some(end) = s.close(1) else { return };
                if s.tok(end + 1) == Some(&Tok::LParen) && s.close(end + 1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))) {
                    self.defined.insert(name.clone(), None);
                    return;
                }
                if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
                    return;
                }
                // 引数が違う文字だけ（組に入れた文字も）で、右辺に自分がいなければ定義
                let mut letters = Vec::new();
                if (2..end).any(|j| s.tok(j) == Some(&Tok::LParen) && matches!(s.tok(j - 1), Some(Tok::Var(_) | Tok::RParen))) {
                    return;
                }
                for t in (2..end).filter_map(|j| s.tok(j)) {
                    match t {
                        Tok::Var(v) if !letters.contains(v) => letters.push(v.clone()),
                        Tok::Comma | Tok::LParen | Tok::RParen => {}
                        _ => return,
                    }
                }
                if s.uses(name).any(|j| j > end) || letters.is_empty() {
                    return;
                }
                // $D(e_1,e_2)=1$・$D(A,B)=1$（A・B は点）は、性質の行があれば値を 1 つ決める行
                if letters.iter().any(|l| self.known(l) && self.constant(l) != Some(None)) {
                    return;
                }
                if (2..end).all(|j| s.tok(j) != Some(&Tok::LParen)) {
                    self.functions.insert(name.clone(), (letters, s.from(end + 2)));
                }
                self.defined.insert(name.clone(), None);
            }
            Some(Tok::Sub | Tok::Prime | Tok::Sym(_)) => {
                self.defined.insert(name.clone(), None);
            }
            _ => {}
        }
    }

    pub fn scan(&self, k: usize) -> Option<&Scan> {
        self.scans[k].as_ref()
    }

    pub fn is_defined(&self, name: &str) -> bool {
        self.defined.contains_key(name)
    }

    /// 性質で決めてよい名前か
    pub fn open_name(&self, name: &str) -> bool {
        // 添字つきで特殊関数の名前 T_4(x)・J_0(x) は、その関数
        let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let special = crate::parser::SPECIAL_SUBS.iter().any(|s| s.0 == base && s.1 == (base.len() < name.len()));
        !special && !self.about_chance(base) && !self.is_defined(name) && !self.params.contains_key(name) && !COORDS.contains(&name) && unit(name).is_none() && !self.scans.iter().flatten().any(|s| s.uses(name).any(|k| matches!(s.tok(k + 1), Some(Tok::Prime | Tok::Sub))))
    }

    /// 決めた乱数（`X,Y∼N(0,1)` の行の名前）を取る、平均・分散・キュムラントの書き方か。
    /// $\operatorname{Var}(X+Y)=\operatorname{Var}(X)+\operatorname{Var}(Y)$ は、Var の性質でなく両辺の値の等式
    fn about_chance(&self, name: &str) -> bool {
        if !["E", "V", "Var", "Cov", "Corr", "sigma", "rho", "kappa", "Cum", "cum", "vec_E", "vec_V"].contains(&name) {
            return false;
        }
        let drawn: Vec<String> = self
            .lines
            .iter()
            .filter(|l| !l.contains('⇔'))
            .filter_map(|l| l.split_once('∼'))
            .flat_map(|(left, _)| left.split([',', '(', ')', '⟦', '⟧', ';', ' ']).map(|n| n.replace('_', "")).collect::<Vec<_>>())
            .filter(|n| n.starts_with(char::is_uppercase))
            .collect();
        !drawn.is_empty()
            && self.scans.iter().flatten().any(|s| {
                (0..s.len_tokens()).any(|k| {
                    let own = matches!(s.tok(k), Some(Tok::Var(v)) if v.trim_end_matches(|c: char| c.is_ascii_digit()) == name);
                    let Some(end) = own.then(|| s.close(k + 1)).flatten() else { return false };
                    (k + 2..end).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if drawn.contains(v)))
                })
            })
    }

    /// 値の行 `A=…` の右辺（決めた行が無ければ None、値の行でなければ Some(None)）
    pub fn constant(&self, name: &str) -> Option<Option<Expr>> {
        let text = self.defined.get(name)?;
        Some(text.as_ref().and_then(|t| self.parse(t, &[])))
    }

    pub fn function(&self, name: &str) -> Option<(Vec<String>, Expr)> {
        let (params, body) = self.functions.get(name)?;
        Some((params.clone(), self.parse(body, &[])?))
    }

    /// 定義をたどる深さを数える
    pub fn deeper<T>(&self, f: impl FnOnce() -> Result<T, super::value::Halt>) -> Result<T, super::value::Halt> {
        let d = self.depth.get();
        if d > 16 {
            return Err(super::value::Halt::Cannot("定義の入れ子が深すぎます".into()));
        }
        self.depth.set(d + 1);
        let out = f();
        self.depth.set(d);
        out
    }

    pub fn parse(&self, text: &str, more: &[String]) -> Option<Expr> {
        let names: Vec<String> = self.functions.keys().cloned().chain(more.iter().cloned()).collect();
        crate::parser::parse_with(text, &names).ok()
    }

    /// 名前から定義をたどって行き着く名前の全部
    pub fn reach(&self, from: BTreeSet<String>) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut next: Vec<String> = from.into_iter().collect();
        while let Some(n) = next.pop() {
            if !seen.insert(n.clone()) {
                continue;
            }
            let text = self.defined.get(&n).cloned().flatten().or_else(|| self.functions.get(&n).map(|f| f.1.clone()));
            next.extend(text.and_then(|t| Scan::new(&t)).map(|s| s.names()).unwrap_or_default());
        }
        seen
    }

    /// 行 `k` を、名前 `name` の値どうしの等式として読む
    pub fn row(&self, k: usize, name: &str) -> Option<Row> {
        let s = self.scan(k)?;
        s.uses(name).next()?;
        // 呼び出しでない使い方（c(u+v) の c が、ほかの所で数）があれば、写像の名前でない
        if s.uses(name).any(|j| s.tok(j + 1) != Some(&Tok::LParen)) {
            return None;
        }
        let mut at = 0;
        let mut given = BTreeMap::new();
        while s.tok(at) == Some(&Tok::Op("forall".into())) && s.tok(at + 1) == Some(&Tok::LParen) {
            let end = s.close(at + 1)?;
            let (letter, range) = quantified(&s.chars(s.end(at + 1), s.start(end)))?;
            given.insert(letter, range);
            at = end + 1;
            if s.tok(at) == Some(&Tok::Comma) {
                at += 1;
            }
        }
        let rest = Scan::new(&s.from(at))?;
        let eq = rest.find_outside(|t| matches!(t, Tok::Rel(_)))?;
        if rest.tok(eq) != Some(&Tok::Rel(Rel::Eq)) || (0..rest.len_tokens()).any(|j| j != eq && rest.tok(j).is_some_and(|t| matches!(t, Tok::Rel(_) | Tok::Sym(_)))) || rest.outside(|t| *t == Tok::Comma) {
            return None;
        }
        let names = [name.to_string()];
        let (left, right) = (self.parse(&rest.until(eq), &names)?, self.parse(&rest.from(eq + 1), &names)?);
        let mut calls = Vec::new();
        [&left, &right].into_iter().for_each(|e| called(e, name, &mut calls));
        let arity = calls.iter().map(|c| c.len()).min()?;
        let mut row = Row { line: k, left, right, given, roles: BTreeMap::new(), arity, identity: None, coordinates: false, indices: Vec::new(), functional: false };
        self.cast(&mut row, &calls);
        Some(row)
    }

    fn known(&self, name: &str) -> bool {
        self.is_defined(name) || unit(name).is_some() || identity(name).is_some() || name.starts_with(BASIS)
    }

    /// 文字の役を決める
    fn cast(&self, row: &mut Row, calls: &[Vec<Expr>]) {
        // 引数を、項（因子の並び）に開く
        let args: Vec<(usize, Vec<Vec<Expr>>)> = calls.iter().flat_map(|c| c.iter().enumerate()).map(|(i, e)| (i, terms(e))).collect();
        let flat = |c: usize| if row.arity == 1 { 0 } else { c };
        let letter = |e: &Expr| if let Expr::Var(v) = e { (!self.known(v)).then(|| v.clone()) } else { None };
        let count = |v: &str| args.iter().flat_map(|a| a.1.iter().flatten()).filter(|e| matches!(e, Expr::Var(n) if n == v)).count();
        let mut roles: BTreeMap<String, Role> = BTreeMap::new();
        for (i, list) in &args {
            for t in list {
                for v in t.iter().filter_map(letter) {
                    let bold = v.starts_with("vec_");
                    let long = row.given.get(&v).is_some_and(|g| g.size > 1);
                    // 1 つだけの項 D(u+…, …) は引数の文字。スライダーの名前なら、2 回以上出てくるときだけ
                    if bold || long || t.len() == 1 && (row.given.contains_key(&v) || !self.params.contains_key(&v) || count(&v) > 1) {
                        roles.entry(v).or_insert(Role::Vector(flat(*i)));
                    }
                }
            }
        }
        let moving = !roles.is_empty();
        for (i, list) in &args {
            for t in list.iter().filter(|t| t.len() > 1) {
                let is_vector = |e: &Expr| matches!(e, Expr::Tuple(_) | Expr::Matrix { .. }) || matches!(e, Expr::Var(v) if matches!(roles.get(v), Some(Role::Vector(_))) || unit(v).is_some() && !self.is_defined(v) || self.is_defined(v) && !self.number(v));
                let mut has = t.iter().any(is_vector);
                for v in t.iter().rev().filter_map(letter) {
                    if roles.contains_key(&v) || self.params.contains_key(&v) && !row.given.contains_key(&v) && !moving {
                        continue;
                    }
                    let base = v.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
                    let role = if !has && base.len() == 1 && "uvwxyzpq".contains(base) {
                        has = true;
                        Role::Vector(flat(*i))
                    } else if base.len() == 1 && base.starts_with(|c: char| c.is_ascii_uppercase()) && !row.given.contains_key(&v) && !self.params.contains_key(&v) {
                        Role::Matrix
                    } else {
                        Role::Scalar
                    };
                    roles.insert(v, role);
                }
            }
        }
        // 組の中の文字 D((a,0),(0,b)) は、動く数（スライダーは今の値）
        let mut inner = Vec::new();
        calls.iter().flatten().for_each(|e| e.collect_vars(&mut inner));
        for v in inner {
            let part = roles.keys().any(|l| component(&v, l).is_some());
            if !part && !roles.contains_key(&v) && !self.known(&v) && (row.given.contains_key(&v) || !self.params.contains_key(&v)) && !v.starts_with(|c: char| c.is_ascii_uppercase()) {
                roles.insert(v, Role::Scalar);
            }
        }
        let mut all = Vec::new();
        [&row.left, &row.right].into_iter().for_each(|e| e.collect_vars(&mut all));
        row.indices = all.iter().filter(|v| v.starts_with(BASIS)).cloned().collect();
        for v in row.given.keys() {
            roles.entry(v.clone()).or_insert(Role::Scalar);
        }
        row.coordinates = all.iter().any(|v| COORDS.contains(&v.as_str()) && !row.given.contains_key(v) && !self.is_defined(v));
        row.roles = roles;
        row.identity = self.identity(row);
        let plain = |e: &Expr| matches!(e, Expr::Var(_));
        let id = row.identity.as_ref();
        let told = id.is_some_and(|i| i.swap().is_some() || i.repeat().is_some());
        row.functional = !told
            && row.arity == 1
            && calls.len() > 1
            && row.roles.len() > 1
            && calls.iter().flatten().any(|e| !plain(e) && terms(e).iter().flatten().filter(|f| plain(f)).count() > 1)
            && all.iter().all(|v| row.roles.contains_key(v));
    }

    /// 名前の値が数か（行列・点でない）
    fn number(&self, name: &str) -> bool {
        !matches!(self.constant(name), Some(Some(Expr::Tuple(_) | Expr::Matrix { .. })))
    }

    /// 引数の 1 次結合だけの恒等式（ほかの項・範囲の一部だけを動く文字があれば None）
    fn identity(&self, row: &Row) -> Option<Identity> {
        if row.given.values().any(|g| !g.whole) {
            return None;
        }
        let letters: Vec<&String> = row.roles.iter().filter(|r| matches!(r.1, Role::Vector(_))).map(|r| r.0).collect();
        let scalars: Vec<&String> = row.roles.iter().filter(|r| *r.1 == Role::Scalar).map(|r| r.0).collect();
        let f = Formal { letters: &letters, scalars: &scalars, arity: row.arity };
        let terms = match (f.read(&row.left)?, f.read(&row.right)?) {
            (a, b) => f.sum(a, f.scale(b, &Poly::constant(Rat::int(-1)))?)?,
        };
        let Side::Calls(list) = terms else { return None };
        // 同じ引数の項はまとめる
        let mut out: Vec<Term> = Vec::new();
        for t in list {
            match out.iter_mut().find(|o| o.args == t.args) {
                Some(o) => o.times = o.times.add(&t.times)?,
                None => out.push(t),
            }
        }
        out.retain(|t| !t.times.is_zero());
        Some(Identity { terms: out, letters: letters.len(), scalars: (0..scalars.len() as u32).collect() })
    }
}

/// ∀ の中の文 `a`・`u∈[-∞,∞]×[-∞,∞]`
fn quantified(text: &str) -> Option<(String, Given)> {
    let (name, range) = text.split_once('∈').map_or((text, None), |(a, b)| (a, Some(b.trim())));
    let name = match Scan::new(name.trim())? {
        s if s.len_tokens() == 1 => s.names().pop()?,
        _ => return None,
    };
    let Some(range) = range else { return Some((name, Given { size: 1, whole: true })) };
    let mut out = Given { size: 0, whole: true };
    for part in crate::views::split_outside(range, '×')? {
        out.size += 1;
        match part.text.trim() {
            "ℝ" | "[-∞,∞]" | "(-∞,∞)" => {}
            // 全部を動かなくても、多項式の恒等式としては同じ
            "ℤ" | "ℕ" | "ℚ" => out.whole = false,
            t => {
                let ends = t.strip_prefix(['[', '(']).and_then(|t| t.strip_suffix([']', ')'])).and_then(|t| t.split_once(','))?;
                let end = |t: &str| match t.trim() {
                    "∞" => Some(f64::INFINITY),
                    "-∞" => Some(f64::NEG_INFINITY),
                    t => t.parse::<f64>().ok(),
                };
                if end(ends.0)? >= end(ends.1)? {
                    return None;
                }
                out.whole = false;
            }
        }
    }
    Some((name, out))
}

/// 名前の呼び出しの引数を集める
pub(super) fn called(e: &Expr, name: &str, out: &mut Vec<Vec<Expr>>) {
    match e {
        Expr::Apply { name: n, args, .. } => {
            if n == name {
                out.push(args.clone());
            }
            args.iter().for_each(|a| called(a, name, out));
        }
        Expr::Neg(a) => called(a, name, out),
        Expr::Bin(_, a, b) => {
            called(a, name, out);
            called(b, name, out);
        }
        Expr::Call(_, v) | Expr::Tuple(v) | Expr::List(v, _) | Expr::Op { args: v, .. } | Expr::Matrix { items: v, .. } => v.iter().for_each(|a| called(a, name, out)),
        _ => {}
    }
}

/// 式を開いた項（因子の並び）。符号は捨てる
pub(super) fn terms(e: &Expr) -> Vec<Vec<Expr>> {
    match e {
        Expr::Neg(a) => terms(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => [terms(a), terms(b)].concat(),
        Expr::Bin(BinOp::Mul, a, b) => {
            let right = terms(b);
            terms(a).into_iter().flat_map(|x| right.iter().map(move |y| [x.clone(), y.clone()].concat())).collect()
        }
        Expr::Bin(BinOp::Div, a, _) => terms(a),
        e => vec![vec![e.clone()]],
    }
}

/// 恒等式の片側
enum Side {
    Number(Poly),
    Letters(Arg),
    Calls(Vec<Term>),
}

struct Formal<'a> {
    letters: &'a [&'a String],
    scalars: &'a [&'a String],
    arity: usize,
}

impl Formal<'_> {
    fn sum(&self, a: Side, b: Side) -> Option<Side> {
        let zero = |s: &Side| matches!(s, Side::Number(p) if p.is_zero());
        Some(match (a, b) {
            (a, b) if zero(&b) => a,
            (a, b) if zero(&a) => b,
            (Side::Number(p), Side::Number(q)) => Side::Number(p.add(&q)?),
            (Side::Letters(mut p), Side::Letters(q)) => {
                for (l, k) in q {
                    let now = p.remove(&l).unwrap_or_default().add(&k)?;
                    if !now.is_zero() {
                        p.insert(l, now);
                    }
                }
                Side::Letters(p)
            }
            (Side::Calls(p), Side::Calls(q)) => Side::Calls([p, q].concat()),
            _ => return None,
        })
    }

    fn scale(&self, s: Side, k: &Poly) -> Option<Side> {
        Some(match s {
            Side::Number(p) => Side::Number(p.mul(k)?),
            Side::Letters(a) => Side::Letters(a.into_iter().map(|(l, p)| Some((l, p.mul(k)?))).collect::<Option<Arg>>()?.into_iter().filter(|p| !p.1.is_zero()).collect_tree()),
            Side::Calls(v) => Side::Calls(v.into_iter().map(|t| Some(Term { times: t.times.mul(k)?, args: t.args })).collect::<Option<_>>()?),
        })
    }

    fn read(&self, e: &Expr) -> Option<Side> {
        match e {
            Expr::Num(v) => Some(Side::Number(Poly::constant(Rat::decimal(&format!("{v}"))?))),
            Expr::Var(v) => {
                if let Some(k) = self.letters.iter().position(|l| *l == v) {
                    return Some(Side::Letters([(k, Poly::constant(Rat::ONE))].into()));
                }
                self.scalars.iter().position(|l| *l == v).map(|k| Side::Number(Poly::var(k as u32)))
            }
            Expr::Neg(a) => self.scale(self.read(a)?, &Poly::constant(Rat::int(-1))),
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.read(a)?, self.read(b)?);
                match (op, x, y) {
                    (BinOp::Add, x, y) => self.sum(x, y),
                    (BinOp::Sub, x, y) => self.sum(x, self.scale(y, &Poly::constant(Rat::int(-1)))?),
                    (BinOp::Mul, Side::Number(k), s) | (BinOp::Mul, s, Side::Number(k)) => self.scale(s, &k),
                    (BinOp::Div, s, Side::Number(k)) => self.scale(s, &Poly::constant(k.number()?.inv()?)),
                    (BinOp::Pow, Side::Number(p), Side::Number(k)) => {
                        let k = k.number().filter(|k| k.d == 1 && (0..=6).contains(&k.n))?.n;
                        Some(Side::Number((0..k).try_fold(Poly::constant(Rat::ONE), |q, _| q.mul(&p))?))
                    }
                    _ => None,
                }
            }
            Expr::Apply { primes: 0, args, .. } if args.len() == self.arity => {
                let args = args
                    .iter()
                    .map(|a| match self.read(a)? {
                        Side::Letters(a) => Some(a),
                        Side::Number(p) if p.is_zero() => Some(Arg::new()),
                        _ => None,
                    })
                    .collect::<Option<_>>()?;
                Some(Side::Calls(vec![Term { times: Poly::constant(Rat::ONE), args }]))
            }
            _ => None,
        }
    }
}
