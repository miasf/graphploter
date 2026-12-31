//! 一般の四元数 $p,q\in\mathbb H$ と、$\forall q\in\mathbb H$・$\exists r\in\mathbb H$ の文。
//!
//! 値を決めていない文字は、成分 4 つの実数の文字 $q=a_q+b_qi+c_qj+d_qk$ に置いて計算する。積の順番は変えないので、
//! $\overline{pq}=\bar q\,\bar p$ は真、$pq=qp$ は反例 $p=i,\ q=j$ つきの偽になる。
//!
//! - 条件 $q\ne0$・$\lvert q\rvert=1$・$\operatorname{Re}q=0$（$\bar q=-q$）は、文字の置き方に入れる（$\lvert q\rvert=1$ は $\frac u{\lvert u\rvert}$）
//! - ∀ の偽と ∃ の真は、簡単な四元数（$i,j,k,1+i,\dots$）で実際に確かめた例だけ。∀ の後の ∃ は、前の文字の逆元・共役なども試す
//! - $\lvert p+q\rvert\le\lvert p\rvert+\lvert q\rvert$ のように、和と実数倍と大きさだけの不等式は、$\mathbb R^4$ のベクトルの文に直して渡す
//! - 決められない文は、可換な数としては読まずに、そう答える

use super::*;
use crate::textbook::known_names::complex;

/// 試す四元数の数の上限（文字の値の組 1 つを 1 回と数える）
const TRIES: usize = 600;

#[derive(Debug, Clone, Default)]
pub(super) struct Letter {
    name: String,
    exists: bool,
    real: bool,
    nonzero: bool,
    unit: bool,
    pure: bool,
}

impl Letter {
    pub(super) fn is(&self, name: &str) -> bool {
        self.name == name
    }
}

/// 文字の条件に合う、一般の元
fn general(l: &Letter) -> Element {
    if l.real {
        return Algebra::Quaternion.scalar(Term::Sym(l.name.clone()));
    }
    let short: String = l.name.chars().filter(|c| *c != '_').collect();
    let mut v: Element = ["a", "b", "c", "d"].iter().map(|c| Term::Sym(format!("{c}_{short}"))).collect();
    if l.pure {
        v[0] = Term::zero();
    }
    if l.unit {
        let square = add(v.iter().map(|c| pow(c.clone(), Term::int(2))).collect());
        v = v.into_iter().map(|c| mul(vec![c, pow(square.clone(), Term::rat(-1, 2))])).collect();
    }
    v
}

/// 文字の条件に合う、試す値
fn trials(l: &Letter) -> Vec<Element> {
    let whole = |v: [i64; 4]| v.iter().map(|c| Term::int(*c)).collect::<Element>();
    if l.real {
        return [2, 1, -1, 3, 0].into_iter().filter(|c| !(l.nonzero && *c == 0)).map(|c| whole([c, 0, 0, 0])).collect();
    }
    if l.unit {
        let mut out: Vec<Element> = [[0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], [1, 0, 0, 0], [-1, 0, 0, 0]].into_iter().map(whole).collect();
        out.push([(0, 1), (3, 5), (4, 5), (0, 1)].iter().map(|(p, q)| Term::rat(*p, *q)).collect());
        out.push(vec![Term::rat(1, 2); 4]);
        return out.into_iter().filter(|v| !l.pure || zero(&v[0])).collect();
    }
    [[0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], [1, 1, 0, 0], [1, 1, 2, -1], [1, 0, 0, 0], [0, 0, 0, 0], [-1, 0, 0, 0], [2, 0, 1, 0]]
        .into_iter()
        .filter(|v| !(l.pure && v[0] != 0) && !(l.nonzero && v.iter().all(|c| *c == 0)))
        .map(whole)
        .collect()
}

/// 宣言 `p,q∈ℍ`（条件つきの `q∈ℍ,abs(q)=1` も）の文字と、残りの条件の文。複素数の文字 z・w は上半平面なので読まない
fn declaration(line: &str) -> Option<(Vec<Letter>, Vec<String>)> {
    let (left, right) = line.split_once('∈')?;
    let rest = right.trim().strip_prefix(QUATERNIONS)?.trim();
    let conditions = if rest.is_empty() { Vec::new() } else { split(rest.strip_prefix(',')?, ',') };
    if conditions.iter().any(|c| c.contains('∈')) {
        return None;
    }
    // 1 文字の座標 x・y・w も、ℍ と書いてあれば四元数
    let named = |n: &str| name_of(n).or_else(|| Some(n.trim().to_string()).filter(|n| n.chars().count() == 1 && n.chars().all(char::is_alphabetic)));
    let names = left.split(',').map(named).collect::<Option<Vec<_>>>()?;
    if names.iter().all(|n| complex(n)) {
        return None;
    }
    Some((names.into_iter().map(|name| Letter { name, ..Letter::default() }).collect(), conditions))
}

/// 宣言の行 `p,q∈ℍ` の名前
pub(super) fn declaration_names(line: &str) -> Option<Vec<String>> {
    declaration(line).map(|(l, _)| l.into_iter().map(|l| l.name).collect())
}

/// 値を入れて調べる四元数（簡単なものから）
pub(super) fn fresh_trials() -> Vec<[i64; 4]> {
    vec![[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1], [0, 0, 0, 0], [-1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, 0], [1, 1, 0, 0], [0, 1, 1, 0], [2, 0, 0, 0], [0, 2, 0, 0], [1, 0, 1, 0], [1, 1, 1, 1], [1, 2, 0, -1]]
}

/// 括弧の外の字 `mark` で分ける
fn split(text: &str, mark: char) -> Vec<String> {
    let (mut depth, mut out) = (0i32, vec![String::new()]);
    for c in text.chars() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        if c == mark && depth == 0 {
            out.push(String::new());
        } else if let Some(last) = out.last_mut() {
            last.push(c);
        }
    }
    out.into_iter().map(|p| p.trim().to_string()).collect()
}

/// 全体を囲む括弧を外す
fn bare(text: &str) -> &str {
    let mut t = text.trim();
    while t.starts_with('(') && crate::views::set_of_sets::matching(t) == Some(t.len() - 1) {
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// 条件 1 つを、文字の置き方に入れる。入れられなければ false
fn restrict(letters: &mut [Letter], condition: &str) -> bool {
    let t: String = bare(condition).chars().filter(|c| !c.is_whitespace()).collect();
    for l in letters.iter_mut() {
        let n: String = crate::views::written(&l.name).trim().to_string();
        let is = |forms: &[String]| forms.contains(&t);
        if is(&[format!("{n}≠0"), format!("0≠{n}"), format!("abs({n})≠0"), format!("abs({n})>0")]) {
            l.nonzero = true;
            return true;
        }
        if !l.real && is(&[format!("abs({n})=1"), format!("1=abs({n})"), format!("abs({n})^(2)=1"), format!("{n}conj({n})=1")]) {
            (l.unit, l.nonzero) = (true, true);
            return true;
        }
        if !l.real && is(&[format!("Re({n})=0"), format!("Re{n}=0"), format!("conj({n})=-{n}")]) {
            l.pure = true;
            return true;
        }
    }
    false
}

/// 頭の ∀・∃ の並びと、残りの文。ℍ と ℝ のほかの範囲があれば None
fn quantifiers(line: &str) -> Option<(Vec<Letter>, String)> {
    let (mut out, mut rest) = (Vec::new(), line.trim());
    loop {
        let (exists, after) = if let Some(r) = rest.strip_prefix("@forall") { (false, r) } else if let Some(r) = rest.strip_prefix("@exists") { (true, r) } else { break };
        let end = crate::views::set_of_sets::matching(after)?;
        let (names, place) = after[1..end].split_once('∈')?;
        let place: String = place.chars().filter(|c| !c.is_whitespace()).collect();
        let (real, nonzero) = match place.as_str() {
            "{vec_H}" => (false, false),
            "{vec_H}∖⦃0⦄" => (false, true),
            "ℝ" => (true, false),
            "ℝ∖⦃0⦄" => (true, true),
            _ => return None,
        };
        for n in names.split(',') {
            let name = crate::views::unwritten(n.trim());
            out.push(Letter { name, exists, real, nonzero, ..Letter::default() });
        }
        rest = after[end + 1..].trim();
    }
    Some((out, rest.to_string()))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Same,
    Other,
    /// 左 ≤ 右（真なら等号なし）
    Less(bool),
    More(bool),
}

/// 等式・不等式の並び（かつ）
fn relations(text: &str) -> Option<Vec<(String, Sign, String)>> {
    let mut out = Vec::new();
    for part in split(bare(text), '∧') {
        let part = bare(&part).to_string();
        let (mut depth, mut sides, mut signs) = (0i32, vec![String::new()], Vec::new());
        let mut chars = part.chars().peekable();
        while let Some(c) = chars.next() {
            depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
            let sign = match c {
                _ if depth != 0 => None,
                '=' => Some(Sign::Same),
                '≠' => Some(Sign::Other),
                '≤' => Some(Sign::Less(false)),
                '≥' => Some(Sign::More(false)),
                '<' => Some(Sign::Less(chars.next_if_eq(&'=').is_none())),
                '>' => Some(Sign::More(chars.next_if_eq(&'=').is_none())),
                '∈' | '∉' | '∀' | '∃' | '⇒' | '⇔' | '∧' | '∨' | '¬' | '⦃' | ',' | ';' | '∣' => return None,
                _ => None,
            };
            match sign {
                Some(s) => {
                    signs.push(s);
                    sides.push(String::new());
                }
                None => sides.last_mut()?.push(c),
            }
        }
        if signs.is_empty() || part.contains("@forall") || part.contains("@exists") || sides.iter().any(|s| s.trim().is_empty()) {
            return None;
        }
        out.extend(signs.iter().enumerate().map(|(k, s)| (sides[k].clone(), *s, sides[k + 1].clone())));
    }
    Some(out)
}

struct Search<'a, 'b, 'c> {
    page: &'a Page<'b, 'c>,
    letters: Vec<Letter>,
    claims: Vec<(Expr, Sign, Expr)>,
    left: std::cell::Cell<usize>,
    /// 0 で割って値が無くなった
    broken: std::cell::Cell<bool>,
    /// 計算できない書き方があった
    refused: RefCell<Option<String>>,
    /// 決め手になった文字の値
    example: RefCell<Vec<(String, Element)>>,
}

impl Search<'_, '_, '_> {
    fn values(&self, a: &Expr, b: &Expr) -> Option<(Element, Element)> {
        let calc = Calc { page: self.page, of: &Algebra::Quaternion, free: RefCell::default() };
        match (calc.eval(a, &[], DEPTH * 3), calc.eval(b, &[], DEPTH * 3)) {
            (Ok(a), Ok(b)) => Some((a, b)),
            (Err(e), _) | (_, Err(e)) => {
                if e.contains("0 では割れません") || e.contains("0 で割る") || e.contains("0 で割って") {
                    self.broken.set(true);
                } else {
                    self.refused.borrow_mut().get_or_insert(e);
                }
                None
            }
        }
    }

    /// 今の文字の置き方で、いつも真なら Some(true)、いつも偽なら Some(false)
    fn told(&self) -> Option<bool> {
        self.example.borrow_mut().clear();
        let mut every = Some(true);
        for (a, sign, b) in &self.claims {
            // 0 でない四元数の積は 0 でない
            let nothing = |e: &Expr| matches!(e, Expr::Num(n) if *n == 0.0);
            if matches!(sign, Sign::Same | Sign::Other) && (nothing(b) && self.never_zero(a) || nothing(a) && self.never_zero(b)) {
                if *sign == Sign::Same {
                    return Some(false);
                }
                continue;
            }
            let one = self.values(a, b).and_then(|(a, b)| match sign {
                Sign::Same => equal(&a, &b, &self.symbols()),
                Sign::Other => equal(&a, &b, &self.symbols()).map(|e| !e),
                Sign::Less(strict) | Sign::More(strict) => {
                    if !a[1..].iter().chain(&b[1..]).all(zero) {
                        self.refused.borrow_mut().get_or_insert("四元数の大小は決まっていません（大小を比べられるのは、|q| などの実数だけ）".into());
                        return None;
                    }
                    let (a, b) = if matches!(sign, Sign::More(_)) { (&b[0], &a[0]) } else { (&a[0], &b[0]) };
                    if equal(std::slice::from_ref(a), std::slice::from_ref(b), &self.symbols()) == Some(true) {
                        return Some(!strict);
                    }
                    let d = sub(b.clone(), a.clone());
                    if !d.is_number() {
                        return None;
                    }
                    crate::exact::values::real_sign(&d).map(|s| if s == 0 { !strict } else { s > 0 })
                }
            });
            match one {
                Some(false) => return Some(false),
                Some(true) => {}
                None => every = None,
            }
        }
        every
    }

    /// 0 でない文字の積・商・共役か
    fn never_zero(&self, e: &Expr) -> bool {
        match e {
            Expr::Var(v) => self.letters.iter().any(|l| l.name == *v && l.nonzero) || matches!(v.as_str(), "j" | "k") && !self.letters.iter().any(|l| l.name == *v),
            Expr::Const(_) => true,
            Expr::Num(n) => *n != 0.0,
            Expr::Neg(a) => self.never_zero(a),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => self.never_zero(a) && self.never_zero(b),
            Expr::Bin(BinOp::Pow, a, b) => self.never_zero(a) && matches!(&**b, Expr::Num(_) | Expr::Neg(_)),
            Expr::Call(Func::Conj | Func::Abs, a) => a.len() == 1 && self.never_zero(&a[0]),
            _ => false,
        }
    }

    fn symbols(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (_, v) in self.page.general.borrow().iter() {
            v.iter().for_each(|t| symbols(t, &mut out));
        }
        out
    }

    fn with<T>(&self, l: &Letter, v: Element, run: impl FnOnce() -> T) -> T {
        self.page.general.borrow_mut().push((l.name.clone(), v));
        let out = run();
        self.page.general.borrow_mut().pop();
        out
    }

    fn settle(&self, k: usize) -> Option<bool> {
        let Some(l) = self.letters.get(k) else { return self.told() };
        if self.left.get() == 0 {
            return None;
        }
        let whole = self.with(l, general(l), || self.settle(k + 1));
        if let Some(t) = whole {
            self.example.borrow_mut().clear();
            return Some(t);
        }
        let mut trials = trials(l);
        if l.exists {
            let given = self.made(l);
            trials.splice(0..0, given);
        }
        for v in trials {
            if self.left.get() == 0 {
                return None;
            }
            self.left.set(self.left.get() - 1);
            let t = self.with(l, v.clone(), || self.settle(k + 1));
            if t == Some(l.exists) {
                // 例は、同じ記号の続く所まで（∀q∃r の反例は q だけ）
                let mut example = self.example.borrow_mut();
                if self.letters.get(k + 1).is_none_or(|n| n.exists != l.exists) {
                    example.clear();
                }
                example.insert(0, (l.name.clone(), v));
                return t;
            }
        }
        None
    }

    /// 前の文字から作った、∃ の文字の候補: $x^{-1}$・$\bar x$・$-x$・$x^{-1}y$・$yx^{-1}$
    fn made(&self, l: &Letter) -> Vec<Element> {
        let of = Algebra::Quaternion;
        let env = self.page.general.borrow();
        let kind = |n: &str| self.letters.iter().find(|x| x.name == n);
        let fits = |x: &Letter| (!l.unit || x.unit) && (!l.pure || x.pure) && (!l.nonzero || x.nonzero);
        let mut out = Vec::new();
        for (n, v) in env.iter() {
            let Some(x) = kind(n).filter(|x| fits(x) && x.real == l.real) else { continue };
            out.push(v.clone());
            out.push(v.iter().map(|t| neg(t.clone())).collect());
            out.extend(of.conjugate(v).ok().filter(|_| !l.real));
            if !x.nonzero {
                continue;
            }
            let Ok(inverse) = of.inverse(v) else { continue };
            for (m, w) in env.iter().filter(|(m, _)| m != n) {
                if !l.pure && kind(m).is_some_and(|y| fits(y) && y.real == l.real) {
                    out.push(of.times(&inverse, w));
                    out.push(of.times(w, &inverse));
                }
            }
            out.push(inverse);
        }
        out
    }
}

/// 積が 0 の文 $pq=0\Rightarrow p=0\lor q=0$: 四元数の積が 0 なのは、どれかの文字が 0 のときだけ。偽なら、0 にする文字
fn zero_product(letters: &[Letter], premise: &str, conclusion: &str) -> Option<Result<(), String>> {
    fn factors(e: &Expr, out: &mut Vec<String>) -> bool {
        match e {
            Expr::Var(v) => {
                out.push(v.clone());
                true
            }
            Expr::Neg(a) => factors(a, out),
            Expr::Bin(BinOp::Mul, a, b) => factors(a, out) && factors(b, out),
            Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(n) if n >= 1.0 && n.fract() == 0.0) && factors(a, out),
            Expr::Call(Func::Conj | Func::Abs, a) => a.len() == 1 && factors(&a[0], out),
            _ => false,
        }
    }
    let vanishing = |text: &str| -> Option<Vec<String>> {
        let (a, b) = bare(text).split_once('=')?;
        let side = if b.trim() == "0" { a } else if a.trim() == "0" { b } else { return None };
        let mut out = Vec::new();
        (factors(&parsed(side).ok()?, &mut out) && out.iter().all(|v| letters.iter().any(|l| l.name == *v && !l.exists && !l.nonzero))).then_some(out)
    };
    let given = vanishing(premise)?;
    let told: Vec<String> = split(bare(conclusion), '∨').iter().map(|c| vanishing(c)).collect::<Option<Vec<_>>>()?.concat();
    Some(given.into_iter().find(|v| !told.contains(v)).map_or(Ok(()), Err))
}

fn symbols(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Sym(s) => {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|t| symbols(t, out)),
        Term::Pow(a, b) => {
            symbols(a, out);
            symbols(b, out);
        }
        _ => {}
    }
}

/// どの実数の文字でも等しいか。違う数の成分が 1 つあれば、どの文字でも違う
fn equal(a: &[Term], b: &[Term], free: &[String]) -> Option<bool> {
    let mut every = Some(true);
    for (p, q) in a.iter().zip(b) {
        let d = tidy(sub(p.clone(), q.clone()));
        if d.is_zero() || crate::discrete::letters::vanishes(&d, free) || super::super::quaternion_rows::squares_joined(&d).is_zero() {
            continue;
        }
        if !d.is_number() {
            every = None;
            continue;
        }
        match crate::limits_state::same_value(p, q) {
            Some(false) => return Some(false),
            Some(true) => {}
            None => every = None,
        }
    }
    every
}

/// 式が、四元数の文字の和・実数倍・大きさだけか（$\mathbb R^4$ のベクトルの式として読めるか）
fn linear(e: &Expr, letters: &[Letter]) -> bool {
    let uses = |e: &Expr| letters.iter().any(|l| !l.real && e.uses_var(&l.name));
    match e {
        e if !uses(e) => !crate::parser::uses_i(e) && !e.uses_var("j") && !e.uses_var("k"),
        Expr::Var(_) => true,
        Expr::Neg(a) => linear(a, letters),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => linear(a, letters) && linear(b, letters),
        Expr::Bin(BinOp::Mul, a, b) => (!uses(a) || scalar(a)) && linear(a, letters) && linear(b, letters) || (!uses(b) || scalar(b)) && linear(b, letters) && linear(a, letters),
        Expr::Bin(BinOp::Div, a, b) => (!uses(b) || scalar(b)) && linear(a, letters) && linear(b, letters),
        Expr::Bin(BinOp::Pow, a, b) => scalar(a) && linear(a, letters) && !uses(b),
        Expr::Call(Func::Abs, a) => a.len() == 1 && linear(&a[0], letters),
        _ => false,
    }
}

fn scalar(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Abs, _) | Expr::Num(_) => true,
        Expr::Neg(a) => scalar(a),
        Expr::Bin(_, a, b) => scalar(a) && scalar(b),
        _ => false,
    }
}

/// 不等式の文を、$\mathbb R^4$ のベクトルの文に
fn as_vectors(letters: &[Letter], body: &str) -> Option<String> {
    let s = crate::generic::Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&crate::parser::Tok::Func(Func::Abs)) {
            continue;
        }
        let end = s.close(k + 1)?;
        let inside = crate::generic::Scan::new(&s.chars(s.end(k + 1), s.start(end)))?;
        if inside.names().iter().any(|n| letters.iter().any(|l| !l.real && l.name == *n)) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(" @norm");
            from = s.end(k);
        }
    }
    out.push_str(&s.chars(from, s.len()));
    let heads: String = letters
        .iter()
        .map(|l| format!("@{}({}∈{}{}) ", if l.exists { "exists" } else { "forall" }, crate::views::written(&l.name).trim(), if l.real { "ℝ" } else { "ℝ^(4)" }, if l.nonzero { if l.real { "∖⦃0⦄" } else { "∖⦃(0,0,0,0)⦄" } } else { "" }))
        .collect();
    Some(format!("{heads}{out}"))
}

/// 一覧の宣言で、値の決まっていない四元数の文字
pub(super) fn declared(page: &Page) -> Vec<Letter> {
    let mut out: Vec<Letter> = Vec::new();
    for l in &page.sheet.lines {
        let Some((mut letters, conditions)) = declaration(l.trim()) else { continue };
        conditions.iter().for_each(|c| { restrict(&mut letters, c); });
        out.extend(letters.into_iter().filter(|l| page.right(&l.name).is_none() && !page.sheet.params.contains_key(&l.name)));
    }
    out
}

pub(super) fn read(line: &str, page: &Page, notes: &mut Vec<String>) -> Read {
    let face = |n: &str| crate::expand::screen_name(n);
    let done = |kind: String| Ok(Some(answer(Answer { kind, latex: String::new() })));
    let known = declared(page);
    // 宣言の行
    if let Some((letters, conditions)) = declaration(line).filter(|(l, c)| c.is_empty() && l.iter().all(|l| known.iter().any(|k| k.name == l.name))) {
        let _ = conditions;
        let names = letters.iter().map(|l| face(&l.name)).collect::<Vec<_>>().join("、");
        notes.push("i² = j² = k² = ijk = −1。積は順番で変わる: ij = k、ji = −k".into());
        return done(format!("{names} は、四元数 a + bi + cj + dk（係数は実数。決めていない）。{names} の入ったほかの等式は、どの四元数でも成り立つかを確かめます"));
    }
    let Some((mut letters, body)) = quantifiers(line) else { return Ok(None) };
    let written = !letters.is_empty();
    if written && letters.iter().all(|l| l.real) {
        return Ok(None);
    }
    let names = crate::generic::Scan::new(&body).map(|s| s.names()).unwrap_or_default();
    let free: Vec<Letter> = known.into_iter().filter(|l| names.contains(&l.name) && !letters.iter().any(|b| b.name == l.name)).collect();
    if free.is_empty() && !written {
        return Ok(None);
    }
    letters.splice(0..0, free);
    // 決める行・値だけの行は、ふつうの行と同じ道で（文字は一般の元のまま）
    if !written && (split(&body, '=').len() == 1 && relations(&body).is_none() && !body.contains(['⇒', '⇔', '∧', '∨', '¬', '∈', '⦃']) || line.split_once('=').and_then(|(h, r)| name_of(h).map(|n| (n, r.trim()))).is_some_and(|(n, r)| page.right(&n) == Some(r))) {
        let env: Vec<(String, Element)> = letters.iter().map(|l| (l.name.clone(), general(l))).collect();
        let told = letters.iter().map(|l| { let n = face(&l.name); format!("{n} = a_{n} + b_{n} i + c_{n} j + d_{n} k") }).collect::<Vec<_>>().join("、");
        notes.push(format!("{told}（係数は実数）と置きました"));
        page.general.borrow_mut().extend(env);
        return Ok(None);
    }
    let unsure = |why: &str| done(format!("真か偽か、この方法では決められません{why}"));
    // 条件 ⇒ 結論
    let parts = split(bare(&body), '⇒');
    let (conditions, conclusion) = match parts.as_slice() {
        [c] => (Vec::new(), c.clone()),
        [p, c] => (split(bare(p), '∧'), c.clone()),
        _ => {
            if let Some(t) = super::logic::read(line, page, notes)? {
                return Ok(Some(t));
            }
            return unsure("");
        }
    };
    if let [p] = conditions.as_slice() {
        match zero_product(&letters, p, &conclusion) {
            Some(Ok(())) => return done("成り立つ（真）。|pq| = |p||q| なので、四元数の積が 0 になるのは、どれかが 0 のときだけです".into()),
            Some(Err(v)) => {
                let shown = letters.iter().map(|l| format!("{} = {}", face(&l.name), if l.name == v { "0" } else { "1" })).collect::<Vec<_>>().join("、");
                return done(format!("成り立たない（偽）。反例: {shown}"));
            }
            None => {}
        }
    }
    // ⇔・∨ のある文・二重の量化は、成分の実数の文で（[`super::logic`]）
    if written && body.contains(['⇒', '⇔', '∨', '¬', '∈', '⦃', '@']) {
        if let Some(t) = super::logic::read(line, page, notes)? {
            return Ok(Some(t));
        }
    }
    if letters.iter().any(|l| l.exists) && !conditions.is_empty() || !conditions.iter().all(|c| restrict(&mut letters, c)) {
        return unsure("（四元数の文で読む条件は、q ≠ 0・|q| = 1・Re q = 0 だけ）");
    }
    let Some(claims) = relations(&conclusion) else { return unsure("") };
    // ∃ の文の条件 q ≠ 0
    let claims: Vec<(String, Sign, String)> = claims.into_iter().filter(|(a, s, b)| {
        let text = match s { Sign::Same => format!("{a}={b}"), Sign::Other => format!("{a}≠{b}"), _ => return true };
        let from = letters.iter().rposition(|l| !l.exists).map_or(0, |k| k + 1);
        !restrict(&mut letters[from..], &text)
    }).collect();
    let claims = claims.into_iter().map(|(a, s, b)| Ok((parsed(&page.dotted(&a))?, s, parsed(&page.dotted(&b))?))).collect::<Res<Vec<_>>>()?;
    // 決めていない実数の文字は、どの実数でも
    for n in &names {
        let own = matches!(n.as_str(), "j" | "k") || letters.iter().any(|l| l.name == *n) || page.sheet.params.contains_key(n) || crate::expand::is_defined(n) || page.element(n).is_some() || page.vector(n).is_some();
        if !own {
            letters.insert(0, Letter { name: n.clone(), real: true, ..Letter::default() });
        }
    }
    let ordered = claims.iter().any(|c| matches!(c.1, Sign::Less(_) | Sign::More(_)));
    let search = Search { page, letters: letters.clone(), claims, left: std::cell::Cell::new(TRIES), broken: Default::default(), refused: Default::default(), example: Default::default() };
    let answered = search.settle(0);
    let example = search.example.borrow().clone();
    let at = |env: &[(String, Element)]| env.iter().filter(|(n, v)| { let mut s = Vec::new(); v.iter().for_each(|t| symbols(t, &mut s)); s.is_empty() && letters.iter().any(|l| l.name == *n) }).map(|(n, v)| format!("{} = {}", face(n), Algebra::Quaternion.shown(v))).collect::<Vec<_>>().join("、");
    notes.push("四元数 ℍ の中で計算しました: i² = j² = k² = ijk = −1（積は順番で変わる: ij = k、ji = −k）".into());
    if let Some(e) = search.refused.take().filter(|_| answered.is_none()) {
        return Err(e);
    }
    match answered {
        Some(true) => {
            // 値の無い点があれば、∀ と書いた文は偽
            if letters.iter().all(|l| !l.exists) {
                search.broken.set(false);
                for (k, l) in letters.iter().enumerate() {
                    for v in trials(l) {
                        let mut env: Vec<(String, Element)> = letters.iter().map(|x| (x.name.clone(), trials(x).swap_remove(0))).collect();
                        env[k].1 = v;
                        let shown = at(&env);
                        page.general.borrow_mut().extend(env);
                        search.told();
                        page.general.borrow_mut().clear();
                        if search.broken.take() {
                            return if written { done(format!("成り立たない（偽）。反例: {shown}（値の無い辺があります）")) } else { done("成り立つ（真）。両辺が決まるどの四元数でも（成分を文字のまま計算した式が同じ）".into()) };
                        }
                    }
                }
            }
            let shown = at(&example);
            done(if shown.is_empty() || !letters.iter().any(|l| l.exists) { "成り立つ（真）。成分を文字のまま計算して確かめました".to_string() } else { format!("成り立つ（真）。例: {shown}") })
        }
        Some(false) => {
            // どの値でも成り立たない文は、いちばん簡単な値を例に
            let example = if example.is_empty() && letters.iter().all(|l| !l.exists) { letters.iter().map(|l| (l.name.clone(), trials(l).swap_remove(0))).collect() } else { example };
            let shown = at(&example);
            let sides = search.claims.iter().find_map(|(a, s, b)| {
                page.general.borrow_mut().extend(example.iter().cloned());
                let v = search.values(a, b);
                page.general.borrow_mut().clear();
                let (a, b) = v?;
                let differs = equal(&a, &b, &[]) == Some(false);
                (example.len() == letters.len() && (*s != Sign::Same || differs)).then(|| format!("（左 {}、右 {}）", Algebra::Quaternion.shown(&a), Algebra::Quaternion.shown(&b)))
            }).unwrap_or_default();
            // 宣言だけの下の q² = −1 は、q を決める条件かもしれない
            let one_sided = !written && search.claims.iter().any(|(_, s, b)| *s == Sign::Same && !letters.iter().any(|l| b.uses_var(&l.name)));
            done(match (one_sided, shown.is_empty()) {
                (true, false) => format!("四元数の方程式（解は求めていません）。どの四元数でも成り立つ等式ではありません: {shown} では成り立ちません{sides}"),
                (_, true) => "成り立たない（偽）".to_string(),
                (_, false) => format!("成り立たない（偽）。反例: {shown}{sides}"),
            })
        }
        None if ordered && letters.iter().all(|l| !l.unit && !l.pure) && search.claims.iter().all(|(a, _, b)| linear(a, &letters) && linear(b, &letters)) => {
            notes.pop();
            notes.push("四元数を、成分 4 つのベクトルと見て比べました（|q| はその長さ）".into());
            Ok(as_vectors(&letters, &conclusion))
        }
        None => unsure(""),
    }
}
