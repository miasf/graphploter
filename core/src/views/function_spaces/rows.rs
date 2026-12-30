//! 関数の世界の行を読む: 定義 $e_2=f_2-\dots$・$p=\operatorname{proj}_Vf$、値 $\lVert f-\operatorname{proj}_Vf\rVert$・$\lVert T\rVert$、
//! 並べた関数の直交化、最小の距離 $\min_{a,b}\lVert f-(a+bx)\rVert$、文 $f\perp g$・$f\in V$・$f\in L^p$・等式と不等式。
//!
//! どれも [`super::sheet::World`] が $x$ の式 1 つにしてから計算する。今までの道でそのまま読める行（引数を書いた関数・決まった式だけの内積）には触らない（[`World::ours`]）

use super::bounds::Size;
use super::sheet::{bare, engine, sign, value, whole_call, World};
use super::{shown, Said};
use crate::exact::circle::uses;
use crate::exact::term::{sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::views::{split_outside, written};

/// 行の答え
pub(super) enum Out {
    /// 今までの道に渡す文と、注
    Text(String, Vec<String>),
    Said(Said),
}

type Answer = Result<Option<Out>, String>;

const NEAR: &str = "閉じた形の無い積分を、小数で計算した近似です";

fn verdict(b: bool, why: impl std::fmt::Display) -> Out {
    Out::Said(Said { kind: format!("{}。{why}", if b { "成り立つ（真）" } else { "成り立たない（偽）" }), ..Said::default() })
}

fn open(why: impl std::fmt::Display) -> Out {
    Out::Said(Said { kind: format!("真か偽か、この方法では決められません（{why}）"), ..Said::default() })
}

/// `@sup(f;@norm(f)<=1) @norm(Tf)`・`@sup(f;f≠0) ‖Tf‖/‖f‖`・`@supof(⦃‖Tf‖∣‖f‖<=1⦄)` を `@norm(T)` に（変わらなければ None）。
/// T は、式の一覧が作用素に決めている名前（`operator` が見分ける）。行列は、今までの道が読む
pub(super) fn suprema(line: &str, operator: &dyn Fn(&str) -> bool) -> Option<String> {
    if !line.contains("@sup") || !line.contains("norm(") {
        return None;
    }
    let s = Scan::new(line)?;
    for k in 0..s.len_tokens() {
        let Some(Tok::Op(o)) = s.tok(k) else { continue };
        let Some(end) = s.close(k + 1) else { continue };
        let (f, given, body, stop) = if o == "sup" {
            let inner = s.chars(s.end(k + 1), s.start(end));
            let Some((f, given)) = inner.split_once(';').map(|(f, g)| (f.trim().to_string(), g.to_string())) else { continue };
            // 中身は、関係の記号まで
            let stop = (end + 1..s.len_tokens()).find(|&j| matches!(s.tok(j), Some(Tok::Rel(_))) && s.around(j).len() == s.around(k).len()).unwrap_or(s.len_tokens());
            (f, given, s.chars(s.end(end), if stop < s.len_tokens() { s.start(stop) } else { s.len() }), stop)
        } else if o == "supof" {
            let inner = s.chars(s.end(k + 1), s.start(end));
            let Some((body, given)) = inner.trim().trim_start_matches('⦃').trim_end_matches('⦄').split_once('∣').map(|(b, g)| (b.to_string(), g.to_string())) else { continue };
            let Some(f) = given.split(['(', ',', ')', '∈', '≠']).nth(1).map(|f| f.trim().to_string()) else { continue };
            (f, given, body, end + 1)
        } else {
            continue;
        };
        let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        // ‖…‖ の中身（ℓ²・L² の下付きも）
        let norm = |t: &str| -> Option<String> { whole_call(bare(t), "norm").filter(|a| a.len() == 1).map(|a| a[0].clone()).or_else(|| whole_call(bare(t), "lpnorm").filter(|a| a.len() == 2 && a[1].trim() == "2").map(|a| a[0].clone())) };
        let given = tight(&given);
        let unit = ["<=1", "=1", "<1"].iter().any(|r| given.strip_suffix(r).and_then(norm).is_some_and(|a| tight(&a) == f));
        let body = body.trim();
        let image = if unit {
            norm(body)
        } else if given == format!("{f}≠0") {
            split_outside(bare(body), '/').filter(|v| v.len() == 2 && norm(&v[1].text).is_some_and(|a| tight(&a) == f)).and_then(|v| norm(&v[0].text))
        } else {
            None
        };
        let Some(image) = image else { continue };
        // Tf・T(f)・(Tf)
        let Some(i) = Scan::new(bare(&image)) else { continue };
        let Some(Tok::Var(t)) = i.tok(0) else { continue };
        let rest = i.from(1);
        if !operator(t) || tight(bare(&rest)) != f {
            continue;
        }
        let new = format!("{}@norm({}){}", s.chars(0, s.start(k)), written(t), if stop < s.len_tokens() { s.chars(s.start(stop), s.len()) } else { String::new() });
        return Some(suprema(&new, operator).unwrap_or(new));
    }
    None
}

impl World<'_> {
    /// 引数を書かない関数・番号の付いた関数・射影・作用素を使っていて、今までの道では読めない文か
    fn ours(&self, line: &str) -> bool {
        let Ok(t) = self.placed(line) else { return false };
        if t.contains('ǂ') {
            return true;
        }
        if self.short_rule() && ["@dot(", "@norm("].iter().any(|w| line.contains(w)) {
            return true;
        }
        // ‖f‖ だけの行のほかは、長さも式のまま
        if self.lengths(line) && whole_call(line, "norm").is_none() {
            return true;
        }
        let Some(s) = Scan::new(&t) else { return false };
        let related = split_outside(line, '=').is_some_and(|v| v.len() == 2);
        (0..s.len_tokens()).any(|k| {
            let Some(Tok::Var(v)) = s.tok(k) else { return false };
            if self.from_family(v) {
                return true;
            }
            // e_2(x)=x^2-1/3: 計算して決まる関数の、値の等式
            if related && self.funs.get(v).is_some_and(|f| f.line != line && !self.constant_name(v) && !self.scalar(v) && self.made(&f.body)) {
                return true;
            }
            if !self.is_function(v) || self.constant_name(v) || matches!(s.tok(s.after_primes(k)), Some(Tok::LParen)) {
                return false;
            }
            // ⟨f, g⟩・‖f‖ の名前 1 つの引数は、今までの道が読む
            let alone = matches!(s.tok(k.wrapping_sub(1)), Some(Tok::LParen | Tok::Comma)) && matches!(s.tok(k + 1), Some(Tok::RParen | Tok::Comma));
            !alone || s.around(k).first().is_none_or(|&o| !s.norm(o))
        })
    }

    /// 関数の長さ ‖f‖ が入っているか
    fn lengths(&self, text: &str) -> bool {
        text.contains("@norm(") && Scan::new(text).is_some_and(|s| {
            (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm") && s.close(k + 1).is_some_and(|e| self.functional(&s.chars(s.end(k + 1), s.start(e)))))
        })
    }

    /// 射影・番号の和・内積の入った右辺か
    fn made(&self, body: &str) -> bool {
        body.contains("@dot(") || self.lengths(body) || self.placed(body).is_ok_and(|t| t.contains('ǂ'))
    }

    /// 数でなく、関数の式か（内積・ノルムの外に、関数か x がある）
    fn functional(&self, text: &str) -> bool {
        let Ok(e) = self.parse(text, &[]) else { return false };
        let found = std::cell::Cell::new(false);
        e.rewrite(&|e| match e {
            Expr::Op { op, .. } if matches!(op.as_str(), "dot" | "norm" | "lpnorm" | "lpnormon") => Some(Expr::Num(0.0)),
            Expr::Binder { op, .. } if op == "int" => Some(Expr::Num(0.0)),
            Expr::Var(v) | Expr::Prime { name: v, .. } => {
                found.set(found.get() || v == "x" || self.is_function(v) && !self.scalar(v) && self.named(v).is_ok());
                None
            }
            Expr::Apply { name, args, .. } if name.contains('ǂ') => {
                // 点の値 (Tf)(2) は数
                found.set(found.get() || args.len() == 1 || args[1].uses_var("x"));
                Some(Expr::Num(0.0))
            }
            _ => None,
        });
        found.get()
    }

    /// 内積・ノルムの値で決めた数 $c=\frac{\langle f,g\rangle}{\langle g,g\rangle}$ の名前か
    fn scalar(&self, name: &str) -> bool {
        let Some(f) = self.funs.get(name).filter(|f| f.bare && (f.body.contains("@dot(") || f.body.contains("norm("))) else { return false };
        self.asking(name, || !self.functional(&f.body)).unwrap_or(false)
    }

    /// 番号ごとの決まりの行 $e_n(x)=f_n(x)-\dots$: 初めのいくつか
    fn numbered_rule(&self, line: &str) -> Option<Out> {
        let (name, right) = self.family_line(line)?;
        if !self.ours(&right) {
            return None;
        }
        let first: Vec<(i64, Term)> = (0..4).filter_map(|k| self.member(&name, k).ok().map(|t| (k, t))).collect();
        if first.is_empty() {
            return None;
        }
        let low = |k: i64| ["₀", "₁", "₂", "₃"][k as usize];
        let list = first.iter().map(|(k, t)| format!("{name}{} = {}", low(*k), shown(t))).collect::<Vec<_>>().join("、");
        Some(Out::Said(Said { kind: format!("番号ごとの関数 {name}ₙ の定義。{list}"), notes: self.told(Vec::new()), defines: Some(name), ..Said::default() }))
    }

    /// 直交化した並びの定義 `P=@gramschmidt(1,x,x^2)` の、内積の値を入れた文
    fn listed(&self, line: &str) -> Option<String> {
        let [left, _] = World::sides(line).filter(|_| line.contains("gramschmidt") || line.contains("orthogonalize"))?;
        if matches!(left.as_str(), "y" | "z") {
            return None;
        }
        match self.orthogonalized(line).ok()?? {
            Out::Text(t, _) => Some(t),
            _ => None,
        }
    }

    fn told(&self, mut notes: Vec<String>) -> Vec<String> {
        if self.near.get() {
            notes.push(NEAR.into());
        }
        notes
    }

    /// 前の行の答えの残っていない写し
    pub fn fresh(&self) -> World<'_> {
        let w = self.clone();
        w.used.borrow_mut().clear();
        w.near.set(false);
        w
    }

    /// 行 1 つの答えと、使った名前
    pub fn answer(&self, line: &str) -> Result<Option<(Out, Vec<String>)>, String> {
        let out = self.read_row(line)?;
        Ok(out.map(|o| (o, self.used.borrow().iter().cloned().collect())))
    }

    /// 書き直す定義の行の、新しい文
    pub fn defined(&self, line: &str) -> Option<String> {
        self.inner.as_ref()?;
        self.definition(line).ok().flatten().map(|d| d.0).or_else(|| self.listed(line))
    }

    fn read_row(&self, line: &str) -> Answer {
        if self.inner.as_ref().is_some_and(|r| r.line == line) || line.contains('…') {
            return Ok(None);
        }
        if let Some(out) = self.declaration(line) {
            return Ok(Some(out));
        }
        if let Some(out) = self.worded(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.sizes(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.squares(line)? {
            return Ok(Some(out));
        }
        if self.inner.is_none() {
            return Ok(None);
        }
        if let Some(out) = self.numbered_rule(line) {
            return Ok(Some(out));
        }
        // 式だけで決めた関数の列 s_k(x)=sin(kx) は、今までの道
        if self.family_line(line).is_some() {
            return Ok(None);
        }
        if let Some(out) = self.orthogonalized(line)? {
            return Ok(Some(out));
        }
        // ¬(f⟂g)
        if let Some(inner) = line.strip_prefix("¬(").and_then(|l| l.strip_suffix(')')).filter(|l| l.contains('⟂')) {
            return Ok(self.membership(inner)?.map(turned));
        }
        if let Some(out) = self.membership(line)? {
            return Ok(Some(out));
        }
        // ほかの論理の文は、今までの道
        if line.contains(['∈', '∉', '⟂', '⇒', '⇔', '∧', '∨', '¬', '∣', '⦃', '→', '∼', '~', '⊆', '⊂']) && !line.contains("@min(") && !line.contains("@inf(") && !line.contains("@choice") || line.contains("@forall") || line.contains("@exists") {
            return Ok(None);
        }
        if let Some(out) = self.nearest(line)? {
            return Ok(Some(out));
        }
        let powered = self.powers(line)?;
        let own = powered.as_deref().unwrap_or(line);
        if own.contains("@lpnormon(") {
            if powered.is_none() {
                return Ok(None);
            }
            return Ok(Some(Out::Text(own.into(), self.told(vec!["範囲は、上の行の内積の範囲です".into()]))));
        }
        if powered.is_none() && !self.ours(line) {
            return Ok(None);
        }
        // 決まっていない f のまま確かめる等式は、作用素の道
        if !self.maps.is_empty() && self.undecided(line) {
            return Ok(None);
        }
        let marked = powered.is_some() || self.short_rule() || self.made(line);
        let out = match self.statement(own) {
            // この道の書き方が無い行は、読めなければ今までの道へ
            Err(why) if !marked && !why.contains("自分に戻って") => return Ok(None),
            r => r?,
        };
        Ok(match (out, self.domain().filter(|_| powered.is_some())) {
            (Some(Out::Text(t, mut notes)), Some(d)) => {
                notes.push(range_note(&d));
                Some(Out::Text(t, notes))
            }
            (o, _) => o,
        })
    }

    /// $T:L^2[0,1]\to L^2[0,1]$・$V=\operatorname{span}\{1,x\}$
    fn declaration(&self, line: &str) -> Option<Out> {
        if let Some((name, _)) = line.split_once(':').filter(|p| p.1.contains('→') && p.1.contains("L^(2)")) {
            let n = crate::views::unwritten(name);
            if self.rooms.contains_key(&n) && self.maps.contains_key(&n) {
                let (_, d) = self.space_of(&n).ok()?;
                return Some(Out::Said(Said { kind: format!("{} は L²({}) からそれ自身への作用素", crate::expand::screen_name(&n), d.shown()), defines: Some(n), ..Said::default() }));
            }
            return None;
        }
        self.inner.as_ref()?;
        let [left, right] = World::sides(line)?;
        let fs = whole_call(&right, "span")?;
        let name = crate::views::unwritten(&left);
        if !self.spans.contains_key(&name) || fs.iter().any(|f| f.trim_start().starts_with('(') && f.contains(',')) {
            return None;
        }
        let basis = self.basis(&name).ok()?;
        let (es, dropped) = self.orthogonal(&basis).ok()?;
        let list = basis.iter().map(shown).collect::<Vec<_>>().join(", ");
        let notes = self.told(vec![format!("直交化した関数: {}", es.iter().map(|e| shown(&e.0)).collect::<Vec<_>>().join("、"))]);
        let more = if dropped > 0 { format!("、前の関数の 1 次結合になっている {dropped} 本を除いて") } else { String::new() };
        Some(Out::Said(Said { kind: format!("関数の空間 {} = span{{{list}}}（{} 次元{more}）", crate::expand::screen_name(&name), es.len()), notes, defines: Some(name), ..Said::default() }))
    }

    /// 作用素のノルムの入った行
    fn sizes(&self, line: &str) -> Answer {
        if self.maps.is_empty() || !line.contains("norm(") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let mut found: Vec<(usize, usize, String)> = Vec::new();
        for k in 0..s.len_tokens() {
            let lp = matches!(s.tok(k), Some(Tok::Op(o)) if o == "lpnorm");
            if !(lp || matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm")) {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let plain = args.len() == 1 || lp && args.len() == 2 && matches!(args[1].trim(), "op" | "2" | "{op}");
            let name = crate::views::unwritten(bare(&args[0]));
            if plain && self.maps.contains_key(&name) && (args[0].trim() == written(&name) || bare(&args[0]) == written(&name)) {
                found.push((s.start(k), s.end(end), name));
            }
        }
        let Some(first) = found.first().cloned() else { return Ok(None) };
        let own = crate::expand::screen_name(&first.2);
        let whole = |out: &dyn Fn(usize) -> String| {
            let (mut t, mut at) = (String::new(), 0);
            for (k, f) in found.iter().enumerate() {
                t.push_str(&s.chars(at, f.0));
                t.push_str(&out(k));
                at = f.1;
            }
            t.push_str(&s.chars(at, s.len()));
            t
        };
        // ‖T‖ = sup … ‖Tf‖: 左右とも同じもの
        if found.len() == 2 && found[0].2 == found[1].2 && whole(&|_| "#".into()).replace(' ', "") == "#=#" {
            let kind = match self.operator_norm(&first.2)? {
                Size::Exact(t, how) => format!("作用素のノルムの定義の式。値は {}（{how}）", number(&t, self)),
                Size::Written(t, how) => format!("作用素のノルムの定義の式。値は {}（{how}）", crate::equation::eval_constant_with(&t, self.params).map_or("式".into(), |v| crate::equation::format_number(v.0))),
                Size::Infinite(why) => format!("作用素のノルムの定義の式。値は ∞（{own} は有界でない: {why}）"),
                Size::Between(a, b) => format!("作用素のノルムの定義の式。{}", between(a, b)),
            };
            return Ok(Some(Out::Said(Said { kind, notes: self.told(Vec::new()), ..Said::default() })));
        }
        let sizes = found.iter().map(|f| self.operator_norm(&f.2)).collect::<Result<Vec<_>, _>>()?;
        let mut notes = Vec::new();
        for (f, z) in found.iter().zip(&sizes) {
            let n = crate::expand::screen_name(&f.2);
            match z {
                Size::Exact(_, how) | Size::Written(_, how) => notes.push(format!("作用素のノルム ‖{n}‖: {how}")),
                Size::Infinite(why) => return Ok(Some(self.endless(&whole(&|_| "∞".into()), found.len(), &n, why))),
                Size::Between(a, b) => return Ok(Some(self.squeezed(&s, f, found.len(), *a, *b, &n))),
            }
        }
        let text = whole(&|k| match &sizes[k] {
            Size::Exact(t, _) => format!("({})", engine(t)),
            Size::Written(t, _) => format!("({t})"),
            _ => String::new(),
        });
        // 全部が式の値なら、式のまま比べる
        if self.near.get() || sizes.iter().any(|z| matches!(z, Size::Written(..))) || !World::related(&text) {
            return Ok(Some(Out::Text(text, self.told(notes))));
        }
        Ok(match self.statement(&text)? {
            Some(Out::Said(mut s)) => {
                s.notes.extend(notes);
                Some(Out::Said(s))
            }
            _ => Some(Out::Text(text, self.told(notes))),
        })
    }

    /// ノルムが ∞ の行
    fn endless(&self, text: &str, count: usize, name: &str, why: &str) -> Out {
        let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let why = format!("‖{name}‖ = ∞。{name} は有界でない（{why}）");
        let number = |t: &str| self.function(t).ok().is_some_and(|t| value(&t, self.params).is_some());
        match t.strip_prefix('∞').filter(|_| count == 1) {
            Some("") => Out::Said(Said { kind: format!("ノルムは ∞（{name} は有界でない: {})", why.split_once('（').map_or("", |p| p.1).trim_end_matches('）')).replace(')', "）"), ..Said::default() }),
            Some("=∞") => verdict(true, why),
            Some("<∞") => verdict(false, why),
            Some(r) if r.starts_with('>') && number(r.trim_start_matches(['>', '='])) => verdict(true, why),
            Some(r) if r.starts_with(['=', '<']) && number(r.trim_start_matches(['<', '='])) => verdict(false, why),
            _ => open(why),
        }
    }

    /// 値の決まらないノルムの行: 見積もりだけで決まる不等式は答える
    fn squeezed(&self, s: &Scan, f: &(usize, usize, String), count: usize, a: f64, b: Option<f64>, name: &str) -> Out {
        let told = format!("‖{name}‖ は{}", between(a, b));
        let (before, after): (String, String) = (s.chars(0, f.0).trim().into(), s.chars(f.1, s.len()).trim().into());
        if before.is_empty() && after.is_empty() {
            return Out::Said(Said { kind: format!("作用素のノルムの正確な値は、この方法では決められません。{}", between(a, b)), notes: self.told(Vec::new()), ..Said::default() });
        }
        let rel = |t: &str, from_left: bool| -> Option<(&'static str, f64)> {
            for (r, m) in [("<=", ">="), (">=", "<="), ("<", ">"), (">", "<"), ("=", "=")] {
                let rest = if from_left { t.strip_prefix(r) } else { t.strip_suffix(r) };
                if let Some(c) = rest {
                    let c = if c.trim() == "∞" { f64::INFINITY } else { self.function(c).ok().and_then(|t| value(&t, self.params))? };
                    return Some((if from_left { r } else { m }, c));
                }
            }
            None
        };
        let asked = if count > 1 { None } else if before.is_empty() { rel(&after, true) } else if after.is_empty() { rel(&before, false) } else { None };
        let Some((r, c)) = asked else { return open(told) };
        let top = b.unwrap_or(f64::INFINITY);
        // a ≤ ‖T‖ ≤ top
        let answer = match r {
            "=" if c < a || c > top => Some(false),
            "<=" | "<" if c < a => Some(false),
            "<=" | "<" if c > top || c == f64::INFINITY && b.is_some() => Some(true),
            ">=" | ">" if c < a => Some(true),
            ">=" | ">" if c > top => Some(false),
            _ => None,
        };
        answer.map_or_else(|| open(&told), |t| verdict(t, &told))
    }

    /// 並べた関数の直交化 `[P=]@gramschmidt(1,x,x^2)`
    fn orthogonalized(&self, line: &str) -> Answer {
        if !line.contains("gramschmidt") && !line.contains("orthogonalize") {
            return Ok(None);
        }
        let (left, right) = match World::sides(line) {
            Some([l, r]) => (l, r),
            None if !World::related(line) => ("y".into(), line.to_string()),
            None => return Ok(None),
        };
        let Some(args) = super::sheet::listed(&right) else { return Ok(None) };
        let args = self.items(args);
        // ベクトル・行列の直交化は、今までの道
        let vector = |a: &String| {
            let t = a.trim();
            let named = || self.funs.get(&crate::views::unwritten(t)).is_some_and(|f| f.body.starts_with('⟦') || f.body.starts_with('(') && bare(&f.body).contains(','));
            t.starts_with('⟦') || t.starts_with('(') && split_outside(bare(t), ',').is_some_and(|v| v.len() > 1) || named()
        };
        if args.is_empty() || args.iter().any(vector) {
            return Ok(None);
        }
        let fs = args.iter().map(|a| self.function(a)).collect::<Result<Vec<_>, _>>()?;
        let (es, dropped) = self.orthogonal(&fs)?;
        let mut table = Vec::new();
        for f in &fs {
            for g in &fs {
                table.push(engine(&self.product(f, g)?));
            }
        }
        for (i, f) in fs.iter().enumerate() {
            for j in 0..i {
                if sign(&sub(self.product(f, &fs[j])?, self.product(&fs[j], f)?), self.params) != Some(0) && !self.near.get() {
                    return Err("⟨f, g⟩ と ⟨g, f⟩ が違うので、この行は内積ではありません".into());
                }
            }
        }
        let texts = |v: Vec<String>| v.join("、");
        let mut notes = vec![format!("直交化した関数: {}", texts(es.iter().map(|e| shown(&e.0)).collect()))];
        let lengths = es.iter().map(|e| self.length(&e.0).map(|l| number(&l, self))).collect::<Result<Vec<_>, _>>()?;
        notes.push(format!("長さは {}。長さで割ると正規直交", texts(lengths)));
        if dropped > 0 {
            notes.push(format!("前の関数の 1 次結合になっている {dropped} 本を除きました"));
        }
        let call = format!("@{}(2,{},x,{},{})", crate::views::decompose::values::FUNCTIONS, fs.len(), fs.iter().map(|f| format!("({})", engine(f))).collect::<Vec<_>>().join(","), table.join(","));
        // 名前を付けた並び P は P_3(2) のように使えるので、並びの命令のまま。ほかは、計算した式を描く
        let text = if left == "y" { format!("y=[{}]", es.iter().map(|e| engine(&e.0)).collect::<Vec<_>>().join(",")) } else { format!("{left}={call}") };
        Ok(Some(Out::Text(text, self.told(notes))))
    }

    /// $f\perp g$・$f\in V$・$f\in L^p$（範囲を書かない形は、内積の行の範囲）
    fn membership(&self, line: &str) -> Answer {
        for (sign_of, denied) in [('⟂', false), ('∈', false), ('∉', true)] {
            let Some((left, right)) = line.split_once(sign_of) else { continue };
            if line.contains("@forall") || line.contains("@exists") || left.contains(['⦃', '@']) && sign_of != '⟂' {
                return Ok(None);
            }
            let (left, right) = (left.trim(), right.trim());
            if sign_of == '⟂' {
                let functions = |t: &str| self.spans.contains_key(&crate::views::unwritten(t)) || whole_call(t, "span").is_some() || self.functional(t);
                if !functions(left) || !functions(right) {
                    return Ok(None);
                }
                let (fs, gs) = (self.basis(left)?, self.basis(right)?);
                let mut open_pair = None;
                for f in &fs {
                    for g in &gs {
                        let p = self.product(f, g)?;
                        let pair = format!("⟨{}, {}⟩", shown(f), shown(g));
                        match self.zero(&p) {
                            Some(true) => {}
                            Some(false) => return Ok(Some(self.noted(verdict(false, format!("{pair} = {}", number(&p, self)))))),
                            None => open_pair = Some(pair),
                        }
                    }
                }
                let one = if fs.len() * gs.len() == 1 { format!("⟨{}, {}⟩ = 0", shown(&fs[0]), shown(&gs[0])) } else { "もとになる関数どうしの内積が、すべて 0".into() };
                return Ok(Some(self.noted(match open_pair {
                    Some(p) => open(format!("{p} は、小数では 0 と見分けられません")),
                    None => verdict(true, one),
                })));
            }
            let tight: String = right.chars().filter(|c| !c.is_whitespace()).collect();
            if self.spans.contains_key(&crate::views::unwritten(right)) || whole_call(right, "span").is_some() {
                if !self.functional(left) && !matches!(self.function(left), Ok(t) if !uses(&t, "x")) {
                    return Ok(None);
                }
                let f = self.function(left)?;
                let rest = sub(f.clone(), self.project(&self.basis(right)?, &f)?);
                let rest = vanish::simple(&crate::exact::commands::expand(&rest), &Default::default());
                let size = self.square(&rest)?;
                return Ok(Some(self.noted(match self.zero(&size) {
                    Some(true) => verdict(!denied, "張る空間への射影が、もとの関数と同じ"),
                    Some(false) => verdict(denied, format!("射影との差 {} が残る", shown(&rest))),
                    None => open("射影との差が、小数では 0 と見分けられません"),
                })));
            }
            // f ∈ L^p
            let Some(p) = tight.strip_prefix("L^(").and_then(|t| t.strip_suffix(')')) else { return Ok(None) };
            if p.contains(['(', ')', ',']) || self.funs.contains_key("L") || !self.functional(left) {
                return Ok(None);
            }
            let d = self.domain().ok_or(NO_RANGE)?;
            let f = self.function(left)?;
            let goal = if denied { "=∞" } else { "<∞" };
            let note = vec![range_note(&d)];
            return Ok(Some(if p == "∞" {
                Out::Text(format!("@sup(x∈{}) abs({}){goal}", d.set(), engine(&f)), note)
            } else {
                Out::Text(format!("@int(x,{},{})(abs({})^({p})*({})){goal}", d.lo, d.hi, engine(&f), engine(&d.weight)), note)
            }));
        }
        Ok(None)
    }

    /// 0 か（小数にした積分では、近いときは決めない）
    fn zero(&self, t: &Term) -> Option<bool> {
        if self.near.get() {
            return value(t, self.params).filter(|v| v.abs() > 1e-9).map(|_| false);
        }
        sign(t, self.params).map(|s| s == 0)
    }

    fn noted(&self, out: Out) -> Out {
        match out {
            Out::Said(s) => Out::Said(Said { notes: self.told(s.notes), ..s }),
            o => o,
        }
    }

    /// $\min_{a,b}\int_0^1(f-a-bx)^2dx$: 積分を内積と見た、長さの 2 乗の最小（2 文字以上。1 文字は今までの道）
    fn squares(&self, line: &str) -> Answer {
        if line.matches("∈ℝ)").count() < 2 || !line.contains("@int(") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let Some(k) = (0..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "int")) else { return Ok(None) };
        let head = s.until(k);
        let (Some(mid), true) = (s.close(k + 1), head.trim_start().starts_with("@min(") || head.trim_start().starts_with("@inf(")) else { return Ok(None) };
        if s.tok(mid + 1) != Some(&Tok::LParen) {
            return Ok(None);
        }
        let Some(end) = s.close(mid + 1) else { return Ok(None) };
        let body = s.chars(s.end(mid + 1), s.start(end));
        let Some(e) = body.trim().strip_suffix("^(2)").filter(|e| e.starts_with('(') && bare(e) != e.trim()) else { return Ok(None) };
        let ends = s.arguments(k + 1, mid);
        let [v, lo, hi] = ends.as_slice() else { return Ok(None) };
        let mut own = self.clone();
        own.inner = Some(super::sheet::Inner { names: ["ǂf".into(), "ǂg".into()], right: format!("@int({v},{lo},{hi})({{ǂf}}({v}){{ǂg}}({v}))"), line: String::new() });
        let e = Scan::new(bare(e)).map(|s| (0..s.len_tokens()).fold((String::new(), 0), |(mut t, at), k| match s.tok(k) {
            Some(Tok::Var(n)) if n == v && v != "x" => {
                t.push_str(&s.chars(at, s.start(k)));
                t.push_str(" x ");
                (t, s.end(k))
            }
            _ => (t, at),
        })).map_or_else(String::new, |(t, at)| t + &bare(e).chars().skip(at).collect::<String>());
        own.nearest(&format!("{head} @norm({e})^(2) {}", s.chars(s.end(end), s.len())))
    }

    /// 最小の距離: `@min(a∈ℝ) @min(b∈ℝ) @norm(…)`・`@choicemin(v∈V) @norm(f-v)`・`@dist(f,V)`
    fn nearest(&self, line: &str) -> Answer {
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let Some(k) = (0..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "min" | "inf" | "choicemin" | "choiceinf" | "dist"))) else { return Ok(None) };
        if !s.around(k).is_empty() {
            return Ok(None);
        }
        let stop = (k..s.len_tokens()).find(|&j| matches!(s.tok(j), Some(Tok::Rel(_))) && s.around(j).is_empty()).unwrap_or(s.len_tokens());
        let cut = if stop < s.len_tokens() { s.start(stop) } else { s.len() };
        let mine = s.chars(s.start(k), cut);
        let mut letters: Vec<String> = Vec::new();
        let mut space: Option<(String, String)> = None;
        let body;
        if let Some(v) = whole_call(mine.trim(), "dist") {
            let [f, room] = v.as_slice() else { return Ok(None) };
            if !self.spans.contains_key(&crate::views::unwritten(room)) && whole_call(room, "span").is_none() {
                return Ok(None);
            }
            space = Some(("#v".into(), room.clone()));
            body = format!("@norm({f})");
        } else {
            let mut at = k;
            loop {
                let Some(Tok::Op(o)) = s.tok(at) else { break };
                if !matches!(o.as_str(), "min" | "inf" | "choicemin" | "choiceinf") {
                    break;
                }
                let Some(end) = s.close(at + 1) else { return Ok(None) };
                let inner = s.chars(s.end(at + 1), s.start(end));
                let Some((v, room)) = inner.split_once('∈').map(|(v, r)| (v.trim().to_string(), r.trim().to_string())) else { return Ok(None) };
                if room == "ℝ" {
                    letters.push(v);
                } else if self.spans.contains_key(&crate::views::unwritten(&room)) || whole_call(&room, "span").is_some() {
                    space = Some((v, room));
                } else {
                    return Ok(None);
                }
                at = end + 1;
            }
            body = if at < s.len_tokens() { s.chars(s.start(at), cut) } else { return Ok(None) };
        }
        // ‖…‖・‖…‖²
        let Some(b) = Scan::new(bare(&body)) else { return Ok(None) };
        let (inner, squared) = match (b.tok(0), b.close(1)) {
            (Some(Tok::Op(o)), Some(end)) if o == "norm" => {
                let rest: String = b.chars(b.end(end), b.len()).chars().filter(|c| !c.is_whitespace()).collect();
                match rest.as_str() {
                    "" => (b.chars(b.end(1), b.start(end)), false),
                    "^(2)" => (b.chars(b.end(1), b.start(end)), true),
                    _ => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        // 動く文字について 1 次か: 0 と 1 を入れて、もとになる関数を取り出す
        let at = |v: &dyn Fn(usize) -> i64| -> Result<Term, String> {
            let e = self.parse(&inner, &[])?;
            let e = e.substitute(&|n| letters.iter().position(|l| l == n).map(|k| Expr::Num(v(k) as f64)).or_else(|| space.as_ref().filter(|(l, _)| l == n).map(|_| Expr::Num(0.0))));
            self.term(&self.lower(&e, &super::sheet::Env { var: "x".into(), ..Default::default() })?)
        };
        let base = at(&|_| 0)?;
        let mut basis = (0..letters.len()).map(|k| at(&|j| i64::from(j == k)).map(|t| vanish::simple(&crate::exact::commands::expand(&sub(t, base.clone())), &Default::default()))).collect::<Result<Vec<_>, _>>()?;
        let probe = at(&|k| k as i64 + 2)?;
        let sum = crate::exact::term::add(std::iter::once(base.clone()).chain(basis.iter().enumerate().map(|(k, b)| crate::exact::term::mul(vec![Term::int(k as i64 + 2), b.clone()]))).collect());
        if !vanish::vanishes(&crate::exact::commands::expand(&sub(probe, sum))) {
            return Ok(None);
        }
        if let Some((v, room)) = &space {
            // f − v の形だけ
            if v != "#v" {
                let once = Scan::new(&inner).map_or(0, |s| s.uses(v).count());
                let plain = split_outside(&inner, '-').is_some_and(|p| p.iter().any(|p| bare(&p.text) == v)) || bare(&inner).starts_with(&format!("{v}-"));
                if once != 1 || !plain {
                    return Ok(None);
                }
            }
            basis.extend(self.basis(room)?);
        }
        let near = self.project(&basis, &base)?;
        let rest = vanish::simple(&crate::exact::commands::expand(&sub(base.clone(), near.clone())), &Default::default());
        let size = if squared { self.square(&rest)? } else { self.length(&rest)? };
        let mut notes = vec![format!("最小になるのは、差が {} のとき（張る空間への射影）", shown(&rest))];
        if space.is_some() {
            notes[0] = format!("最も近い関数は、射影 {}", shown(&near));
        }
        let text = format!("{}({}){}", s.chars(0, s.start(k)), engine(&size), s.chars(cut, s.len()));
        if World::related(&text) {
            if let Some(Out::Said(mut o)) = self.statement(&text)? {
                o.notes.extend(notes);
                return Ok(Some(Out::Said(o)));
            }
        }
        Ok(Some(Out::Text(text, self.told(notes))))
    }

    /// `@lpnorm(f,p)`（範囲を書かない形）を、内積の行の範囲・重みでの値に
    fn powers(&self, line: &str) -> Result<Option<String>, String> {
        if !line.contains("@lpnorm(") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "lpnorm") || s.start(k) < from {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let [f, p] = args.as_slice() else { continue };
            if !self.functional(f) {
                continue;
            }
            let d = self.domain().ok_or(NO_RANGE)?;
            let f = self.function(f)?;
            let new = match p.trim() {
                "2" if !self.endless_power(&f, "2", &d) => format!("({})", engine(&self.length(&f)?)),
                "∞" => format!("@lpnormon({},∞,{})", engine(&f), d.set()),
                p => {
                    let q = self.function(p)?;
                    if value(&q, self.params).is_none_or(|v| v < 1.0) {
                        return Err("‖f‖_p の p は、1 以上の数か ∞ にしてください".into());
                    }
                    let text = format!("@int(x,{},{})(abs({})^({})*({}))", d.lo, d.hi, engine(&f), engine(&q), engine(&d.weight));
                    let e = crate::parser::parse(&text).map_err(|e| e.to_string())?;
                    // 発散は、今までの L^p の道が ∞ と答える
                    if self.endless_power(&f, p, &d) {
                        if !d.plain() {
                            return Err(format!("|f|^{p} の積分が発散するので、‖f‖ は ∞ です"));
                        }
                        out.push_str(&s.chars(from, s.start(k)));
                        out.push_str(&format!("@lpnormon({},{p},{})", engine(&f), d.set()));
                        from = s.end(end);
                        continue;
                    }
                    let t = self.number(&e)?;
                    format!("({})", engine(&vanish::simple(&crate::exact::term::pow(t, crate::exact::term::div(Term::one(), q)), &Default::default())))
                }
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&new);
            from = s.end(end);
        }
        if from == 0 {
            return Ok(None);
        }
        out.push_str(&s.chars(from, s.len()));
        Ok(Some(out))
    }

    /// $\int\lvert f\rvert^pw$ が発散するか
    fn endless_power(&self, f: &Term, p: &str, d: &super::sheet::Domain) -> bool {
        let text = format!("@int(x,{},{})(abs({})^({p})*({}))", d.lo, d.hi, engine(f), engine(&d.weight));
        crate::parser::parse(&text).is_ok_and(|e| matches!(vanish::expr_with(&e, self.params, &[]), Err(why) if why.contains("発散")))
    }

    /// 定義・関数の式・数の式・等式と不等式
    fn statement(&self, line: &str) -> Answer {
        // ≠ は、= の答えの逆
        if let Some([l, r]) = split_outside(line, '≠').filter(|v| v.len() == 2).as_deref() {
            return self.compare(&l.text, &r.text, Rel::Eq).map(|o| Some(turned(o)));
        }
        let Some(s) = Scan::new(&self.placed(line)?) else { return Ok(None) };
        let Some(at) = s.find_outside(|t| matches!(t, Tok::Rel(_))) else {
            let f = self.function(line)?;
            let is_number = !self.functional(line);
            let text = if is_number { engine(&f) } else { format!("y={}", engine(&f)) };
            let notes = if is_number { Vec::new() } else { vec![format!("計算した関数: {}", shown(&f))] };
            return Ok(Some(Out::Text(text, self.told(notes))));
        };
        let Some(Tok::Rel(r)) = s.tok(at).cloned() else { return Ok(None) };
        let (left, right) = (s.chars(0, s.start(at)).trim().to_string(), s.from(at + 1));
        if Scan::new(&right).is_none_or(|s| s.outside(|t| matches!(t, Tok::Rel(_)))) {
            return Ok(None);
        }
        if r == Rel::Eq {
            if let Some(t) = self.definition(line)? {
                return Ok(Some(Out::Text(t.0, self.told(vec![format!("計算した関数: {}", shown(&t.1))]))));
            }
            if matches!(left.as_str(), "y" | "z") {
                let f = self.function(&right)?;
                return Ok(Some(Out::Text(format!("{left}={}", engine(&f)), self.told(vec![format!("計算した関数: {}", shown(&f))]))));
            }
        }
        self.compare(&left, &right, r).map(Some)
    }

    /// 関数を決める行なら、x の式で書いた定義と、その式
    pub fn definition(&self, line: &str) -> Result<Option<(String, Term)>, String> {
        let Some([left, _]) = World::sides(line) else { return Ok(None) };
        let head = left.split_once('(').filter(|(h, _)| !h.ends_with('_')).map_or(left.as_str(), |p| p.0);
        let name = Scan::new(head).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
        let Some(name) = name else { return Ok(None) };
        let Some(own) = self.funs.get(&name).filter(|f| f.line == line) else { return Ok(None) };
        if !self.ours(&own.body) && !self.made(&own.body) {
            return Ok(None);
        }
        // 数 c=⟨f,g⟩ の定義
        let is_number = own.bare && !self.functional(&own.body);
        let t = self.named(&name)?;
        Ok(Some((if is_number { format!("{}={}", written(&name), engine(&t)) } else { format!("{}(x)={}", written(&name), engine(&t)) }, t)))
    }

    fn compare(&self, left: &str, right: &str, r: Rel) -> Result<Out, String> {
        let (l, m) = (self.function(left)?, self.function(right)?);
        let d = crate::exact::commands::expand(&sub(l.clone(), m.clone()));
        let sides = format!("左 {}・右 {}", shown(&l), shown(&m));
        if r == Rel::Eq || uses(&d, "x") {
            if r != Rel::Eq {
                return Ok(open("関数どうしの大小の行です"));
            }
            let answer = if self.near.get() {
                match value(&d, self.params) {
                    Some(v) if v.abs() > 1e-9 => Some(false),
                    _ => None,
                }
            } else {
                match vanish::decide(&d, &Default::default(), &[l.clone(), m.clone()], self.params) {
                    Zero::Always(_) => Some(true),
                    Zero::Never(..) => Some(false),
                    Zero::Unknown => None,
                }
            };
            return Ok(self.noted(match answer {
                Some(true) => verdict(true, if uses(&l, "x") { format!("どの x でも、左右とも {}", shown(&l)) } else { format!("左右とも {}", number(&l, self)) }),
                Some(false) => verdict(false, sides),
                None => open(if self.near.get() { format!("小数で計算した近似では等しく見えます。{sides}") } else { sides }),
            }));
        }
        let s = if self.near.get() { value(&d, self.params).filter(|v| v.abs() > 1e-9).map(|v| if v > 0.0 { 1 } else { -1 }) } else { sign(&d, self.params) };
        let Some(s) = s else { return Ok(self.noted(open(sides))) };
        let holds = match r {
            Rel::Lt => s < 0,
            Rel::Le => s <= 0,
            Rel::Gt => s > 0,
            Rel::Ge => s >= 0,
            Rel::Eq => s == 0,
        };
        Ok(self.noted(verdict(holds, sides)))
    }
}

/// 否定の答え
fn turned(out: Out) -> Out {
    const SAY: [&str; 2] = ["成り立つ（真）", "成り立たない（偽）"];
    match out {
        Out::Said(s) => {
            let kind = match SAY.iter().position(|w| s.kind.starts_with(w)) {
                Some(k) => s.kind.replacen(SAY[k], SAY[1 - k], 1),
                None => s.kind.clone(),
            };
            Out::Said(Said { kind, ..s })
        }
        o => o,
    }
}

fn range_note(d: &super::sheet::Domain) -> String {
    format!("範囲は、上の行の内積の {}{}", d.shown(), if d.plain() { String::new() } else { format!("、重み {}", shown(&d.weight)) })
}

const NO_RANGE: &str = "内積の行が ∫ f(x) g(x) w(x) dx の形でないので、ノルムの範囲が決まりません";

fn between(a: f64, b: Option<f64>) -> String {
    match b {
        Some(b) => format!("少なくとも {a}、多くとも {b}（下は多項式を入れた倍率、上は核の 2 乗の積分から）"),
        None => format!("少なくとも {a}（多項式を入れた倍率の最大値）"),
    }
}

/// 数の文（式と小数）
fn number(t: &Term, w: &World) -> String {
    let short = crate::exact::plain::text(t);
    let v = value(t, w.params).map(crate::equation::format_number);
    match (short, v) {
        (Some(s), _) if t.as_rat().is_some() => s,
        (Some(s), Some(v)) => format!("{s}（≈ {v}）"),
        (Some(s), None) => s,
        (None, Some(v)) => format!("≈ {v}"),
        (None, None) => shown(t),
    }
}
