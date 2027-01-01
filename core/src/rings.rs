//! 環・体・加群を、教科書の書き方のまま（文書 42 の ST8）。
//!
//! 入口は [`open`]: ほかの段より先に、有限の環の言葉のある行を計算して書き直す。$\mathbb Z/n\mathbb Z$・$\mathbb F_p$ の中の集合は、代表元を並べた
//! 集合の文（`⦃0,4,8⦄`・`⦃(0,1),(0,4)⦄`）にするので、図・個数・名前は今までの道がそのまま答える。環・イデアルの束・$\mathbb F_p[t]/(f)$ の元と集合・真偽は
//! 目印の行 `@ring(番号)` にして、`views/rings.rs` が描く（答えは [`shown`]）。
//!
//! | 書き方 | 部品 |
//! |---|---|
//! | $\mathbb F_p$・$\mathbb F_p^2$・$\mathbb F_p^\times$・$a^{-1}$・$\frac ab$、$I=(4)\text{ in }R$・$I+J$・$IJ$・$\sqrt I$・$R/I$・$\{I\mid I\trianglelefteq R\}$、$\mathbb F_p[t]/(f)$・$a=[t]$、$M[n]$・$nM$ | [`syntax`]（読む）・[`eval`]（全部の組で計算）・[`ring`]（環の計算の芯） |
//! | $\mathbb Q(\sqrt d)$ の元・$N_{K/\mathbb Q}$・$\operatorname{Tr}_{K/\mathbb Q}$、$\mathbb Q[t]/(f)$ の $a=[t]$ | [`numbers`]（分数の係数） |
//! | $\mathbb F_p[x]$ の中の計算と等式・形式微分 $(x^5+2x^2)'=4x$ | [`polys`] |
//! | $\mathbb Q[x]$・$\mathbb Z[x]$・$\mathbb R[x]$ の中の等式・$g\mid f$・余り・$\gcd$・既約 | [`rational_polys`] |
//! | $\mathbb Z^2/A\mathbb Z^2$ | [`grid`] |
//! | $V_K(f)$ | [`roots`] |
//!
//! - 剰余の集合だけの行（ST4）は、今までどおり `textbook/residue_sets.rs` が読む。ここで読むのは、[`special`] の書き方のある行と、それで決めた名前を使う行だけ
//! - ここの書き方でない・環を使わない行は、書き直さない（[`eval::Stop::Not`]）

use std::cell::RefCell;
use std::rc::Rc;

use crate::eval::Params;

mod eval;
mod factor_claims;
mod folds;
pub(crate) mod grid;
mod isomorphism;
pub(crate) mod numbers;
mod polys;
mod rational_polys;
pub(crate) mod ring;
pub(crate) mod root_sums;
pub(crate) mod roots;
mod syntax;

use crate::views::set_of_sets::matching;
use eval::{definition, ideal_text, listed, placed, Page, Stop, Val};
use grid::Grid;
use numbers::{Out, Reader};
use roots::Roots;
use ring::{Kind, Ring};
use syntax::Node;

/// 目印の行の頭
const MARK: &str = "@ring(";
/// 文に書き並べる元の数の上限（多ければ個数だけ）
const WRITTEN: usize = 5000;

/// 目印の行の答え
#[derive(Clone, Debug)]
pub(crate) struct Shown {
    pub kind: String,
    pub notes: Vec<String>,
    /// 定義の行なら、その名前
    pub defines: Option<String>,
    pub uses: Vec<String>,
    pub picture: Option<Picture>,
}

/// 図（`views/rings.rs` が描く）
#[derive(Clone, Debug)]
pub(crate) enum Picture {
    /// 環だけの行: 体なら単元の群の円、体でなければ表
    Whole(Rc<Ring>),
    /// 足し算と掛け算の表 `{table}(K)`
    Tables(Rc<Ring>),
    /// 元 1 つ
    Element(Rc<Ring>, u64),
    /// 部分集合
    Part(Rc<Ring>, Rc<Vec<u64>>),
    /// イデアルの束。初めの並びが選んだもの
    Lattice(Rc<Ring>, Vec<Rc<Vec<u64>>>),
    /// 2 次の体の元 $a+b\sqrt d$ と共役（$d$, $a$, $b$, 元と共役の文）
    Conjugate(i128, f64, f64, [String; 2]),
    Grid(grid::Grid),
    Roots(roots::Roots),
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 集合・数に書き直した行の文と、使った名前・注
    static READ: RefCell<Vec<(String, Vec<String>, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 環の行の文字（[`hint`]）
    static LETTERS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// 目印の行の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    let s = source.trim();
    s.starts_with(MARK).then(|| SHOWN.with(|v| v.borrow().iter().find(|x| x.0 == s).map(|x| x.1.clone())))?
}

/// 環 $\mathbb R[\varepsilon]/(\varepsilon^2)$・$\mathbb H$ の行の文字（文字の文と、環の書き方）
fn written_letters<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for l in lines {
        let (name, right) = definition(l).map_or((None, l), |(n, r)| (Some(n), r));
        let (body, place) = placed(right);
        let ring = place.unwrap_or(body).trim();
        let letters: Vec<String> = if ring == "{vec_H}" || ring.ends_with("∈ {vec_H}") {
            vec!["j".into(), "k".into()]
        } else if ring.starts_with(['ℝ', 'ℚ']) && ring.contains('/') {
            ring.split_once("@gauss(").and_then(|t| t.1.split_once(')')).map(|t| crate::views::unwritten(t.0.trim())).into_iter().collect()
        } else {
            Vec::new()
        };
        let place = if letters.len() == 2 { "ℍ".to_string() } else { name.filter(|_| place.is_none()).map_or("ℝ[…]/(…) の環".into(), |n| crate::expand::screen_name(&n)) };
        out.extend(letters.into_iter().map(|v| (v, place.clone())));
    }
    out
}

/// 「変数 ε は使えません」の誤りに、ε を文字に持つ環の行があれば、書き方を添える
pub(crate) fn hint(error: String) -> String {
    if !error.contains("ここでは使えません") {
        return error;
    }
    let found = LETTERS.with(|l| l.borrow().iter().find(|(v, _)| error.starts_with(&format!("変数 '{v}' は"))).cloned());
    match found {
        Some((v, place)) => format!("{error}。{} を {place} の元として計算するなら、行の終わりに in（\\text{{ in }}）と環を書いてください", crate::expand::screen_name(&v)),
        None => error,
    }
}

/// 使った名前を数える（スライダーか定義か）
pub(crate) fn note(names: &[String], params: &Params) {
    for n in names {
        if params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
}

/// 行を読んだ後に、書き直した行の注と使った名前を付ける
pub(crate) fn explain(source: &str, params: &Params) {
    READ.with(|r| {
        for (_, uses, notes) in r.borrow().iter().filter(|x| x.0 == source.trim()) {
            note(uses, params);
            notes.iter().for_each(|n| crate::expand::add_note(n));
        }
    });
}

/// 行の答え
enum Answer {
    Text(String, Vec<String>),
    Shown(Shown),
}

/// 文の中に名前があるか。読めない文では、命令の字（`@gauss` の a）を除いて、広めに拾う
fn mentions(text: &str, name: &str) -> bool {
    if !text.contains(name) {
        // X1 は、文では X_1
        let split = name.len() > 1 && name.ends_with(|c: char| c.is_ascii_digit());
        return split && text.contains(&format!("{}_{}", name.trim_end_matches(|c: char| c.is_ascii_digit()), name.trim_start_matches(|c: char| !c.is_ascii_digit())));
    }
    if let Some(n) = syntax::parse(placed(text).0) {
        let mut names = Vec::new();
        n.names(&mut names);
        return names.iter().any(|n| n == name) || placed(text).1.is_some_and(|p| mentions(p, name));
    }
    if name.len() > 1 {
        return true;
    }
    let mut rest = text.to_string();
    for w in ["@gauss", "@forall", "@exists", "@unique", "@det", "abs(", "sqrt(", "mod(", "conj(", "{Spec}", "{Max}", "{trace}", "{norm}", "{Tr}", "{ideals}", "{vec_F}"] {
        rest = rest.replace(w, " ");
    }
    rest.contains(name)
}

/// ここで読む書き方があるか。`rings` は環に決めた名前。動く文字が e・i の行（べき等元 e² = e）も、ここで読む
/// （今までの道は、束縛した e・i も定数と読む）
fn special(text: &str, rings: &[String]) -> bool {
    let (body, place) = placed(text);
    if (body.contains("@sumset(") || body.contains("@prodset(")) && body.contains('∈') && (body.contains("{vec_F}_") || rings.iter().any(|r| mentions(body, r))) {
        return true;
    }
    if place.is_some() || ["{vec_F}_", "⊴", "は", "{Spec}", "{Max}", ")∈", "∈ℕ)", "∣n∈ℕ", "(e∈", "(i∈"].iter().any(|w| body.contains(w)) {
        return true;
    }
    // 逆元・割り算（ℤ/nℤ の / は割り算でない）
    if body.contains("^(×)") && body.contains('=') {
        return true;
    }
    let divides = body.match_indices('/').any(|(k, _)| !body[..k].ends_with('ℤ'));
    if divides || body.contains("^(-") {
        return true;
    }
    rings.iter().any(|r| {
        body.match_indices(r.as_str()).any(|(k, _)| {
            let (before, after) = (body[..k].trim_end(), &body[k + r.len()..]);
            // M[4]・4M・aR・{ideals}(R)・∃b∈R∖{0}
            after.starts_with('[') || after.starts_with('∖') && before.ends_with('∈') || before.ends_with(|c: char| c.is_ascii_alphanumeric()) || before.ends_with("{ideals} (") || before.ends_with("{ideals}")
        })
    })
}

/// 前からある道の行（体 𝔽₅・空間 𝔽₅² だけの行と、それに付けた名前）か
fn plain_space(text: &str) -> bool {
    match syntax::parse(text) {
        Some(Node::Field(_) | Node::Mod(_)) => true,
        Some(Node::Pow(a, _)) => matches!(*a, Node::Field(_) | Node::Mod(_)),
        _ => false,
    }
}

struct Sheet<'a> {
    page: Page<'a>,
    lines: Vec<String>,
    /// 環に決めた名前
    rings: Vec<String>,
    /// $\mathbb F_p[t]/(f)$ の行がある（角括弧 [t] は、その類）
    classes: bool,
}

impl<'a> Sheet<'a> {
    fn new(lines: &[String], params: &'a Params) -> Sheet<'a> {
        let page = Page::new(lines, params);
        let rings = page.defs.iter().filter(|(_, t)| t.contains("ℤ/") || t.contains("{vec_F}_") || t.starts_with(char::is_uppercase) && t.contains('/')).filter(|(n, t)| !t.contains('⦃') && matches!(page.value(n), Ok(Some(Val::Ring(_))))).map(|d| d.0.clone()).collect();
        let classes = lines.iter().any(|l| l.contains("{vec_F}_") && l.contains("@gauss("));
        Sheet { page, lines: lines.to_vec(), rings, classes }
    }

    /// 行か、行が使う名前をたどった所に、ここの書き方があるか
    fn ours(&self, line: &str, seen: &mut Vec<String>) -> bool {
        let text = definition(line).map_or(line, |d| d.1);
        if !plain_space(text) && (special(text, &self.rings) || self.classes && text.contains("@gauss(")) {
            return true;
        }
        let next: Vec<(String, String)> = self.page.defs.iter().filter(|d| !seen.contains(&d.0) && mentions(text, &d.0)).cloned().collect();
        next.iter().any(|(n, t)| {
            seen.push(n.clone());
            // 体に付けた名前 F=𝔽₅ を、集合の範囲に使う行
            if t.trim_start().starts_with("{vec_F}_") && ["∈", "^(×)", "abs("].iter().any(|w| text.contains(w)) {
                return true;
            }
            self.ours(t, seen)
        })
    }

    fn answer(&self, line: &str, again: bool) -> Result<Option<Answer>, String> {
        // 番号の最小値 min{k∈ℕ ∣ aᵏ=1} は、先に数にする
        if let Some((found, notes)) = self.smallest(line)? {
            let uses = self.page.used.take();
            return Ok(Some(match self.answer(&found, again)? {
                Some(Answer::Shown(mut s)) => {
                    s.notes.extend(notes);
                    s.uses.extend(uses);
                    Answer::Shown(s)
                }
                Some(Answer::Text(t, more)) => Answer::Text(t, notes.into_iter().chain(more).collect()),
                None => {
                    uses.iter().for_each(|n| self.page.note(n));
                    Answer::Text(found, notes)
                }
            }));
        }
        let head = definition(line).filter(|_| !again);
        let text = head.as_ref().map_or(line, |d| d.1);
        self.page.used.borrow_mut().clear();
        if let Some(a) = self.other(line, head.as_ref().map(|d| d.0.as_str()), text)? {
            return Ok(Some(a));
        }
        // もう決めた名前の 2 行目は、左の名前の側も
        let known = again && definition(line).is_some_and(|(n, _)| matches!(self.page.value(&n), Ok(Some(Val::Set(_) | Val::Ring(_) | Val::Family(..) | Val::El(..)))));
        if !(known || self.ours(line, &mut Vec::new())) || plain_space(text) {
            return Ok(None);
        }
        let (v, cx) = match self.page.calculate(text) {
            Ok(v) => v,
            Err(Stop::Not) if name_free(&head) => return self.belongs(text),
            Err(Stop::Not) => return Ok(None),
            Err(Stop::Say(e)) => return Err(e),
        };
        if !cx.touched.get() {
            return Ok(None);
        }
        let name = head.map(|d| d.0);
        let left = name.as_ref().map(|_| line.split_once('=').map_or("", |p| p.0.trim()).to_string());
        let shown = |kind: String, notes: Vec<String>, picture: Option<Picture>| {
            let kind = name.as_ref().map_or(kind.clone(), |n| format!("{} = {kind}", crate::expand::screen_name(n)));
            Ok(Some(Answer::Shown(Shown { kind, notes, defines: name.clone(), uses: Vec::new(), picture })))
        };
        let written = |body: String, notes: Vec<String>| {
            let t = left.as_ref().map_or(body.clone(), |l| format!("{l}=({body})"));
            Ok(Some(Answer::Text(t, notes)))
        };
        match v {
            Val::Bool(b) if name.is_none() => {
                let mut notes: Vec<String> = Vec::new();
                let w = cx.witness.borrow();
                if !w.is_empty() {
                    let list: Vec<String> = w.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect();
                    notes.push(format!("{}: {}", if b { "例" } else { "反例" }, list.join("、")));
                }
                notes.extend(cx.reasons.borrow().iter().cloned());
                shown(if b { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), notes, None)
            }
            Val::Int(k) => written(k.to_string(), vec!["環の中で数えた数です".into()]),
            // 和・積の行の、素体に入る値
            Val::El(r, a) if name.is_none() && folds::told(&r, a).is_some() && text.contains("set(") => {
                let notes = std::iter::once(format!("{} の中で、元を 1 つずつ入れて計算した値", r.name())).chain(folds::built(&r)).collect();
                shown(format!("値 {}", folds::told(&r, a).unwrap_or_default()), notes, None)
            }
            Val::El(r, a) => {
                let mut notes = vec![format!("{} の元", r.name())];
                if let Some(b) = r.inverse(a).filter(|_| r.order > 1) {
                    notes.push(format!("逆元は {}", eval::shown(&Val::El(r.clone(), b))));
                } else if a != 0 {
                    notes.push("単元ではありません（逆元が無い）".into());
                }
                let text = eval::shown(&Val::El(r.clone(), a));
                shown(if name.is_some() { text } else { format!("値 {text}") }, notes, Some(Picture::Element(r, a)))
            }
            Val::Ring(r) => self.whole(&r).and_then(|(kind, notes)| shown(kind, notes, Some(Picture::Whole(r)))),
            Val::Set(s) => {
                if matches!(s.ring.kind, Kind::Mod(_)) && s.members.len() <= WRITTEN && s.arity <= 2 {
                    let mut notes = Vec::new();
                    if s.arity == 1 && cx.ideals {
                        notes.push(format!("{} のイデアル {}", s.ring.name(), ideal_text(&s)));
                    }
                    notes.push(format!("{} の元{}を、代表元で書いています", s.ring.name(), if s.arity == 2 { "の組" } else { "" }));
                    if s.members.is_empty() {
                        return written("∅".into(), notes);
                    }
                    return written(format!("⦃{}⦄", s.members.iter().map(|c| s.shown(*c).replace(' ', "")).collect::<Vec<_>>().join(",")), notes);
                }
                let mut notes = vec![format!("{} の中の集合", s.ring.name())];
                if s.arity == 1 && s.members.len() > 1 {
                    let i = ideal_text(&s);
                    if i.starts_with('(') {
                        notes.push(format!("イデアル {i}"));
                    }
                }
                let picture = (s.arity == 1).then(|| Picture::Part(s.ring.clone(), s.members.clone()));
                shown(format!("有限集合（{} 個: {}）", s.members.len(), listed(&s, 24)), notes, picture)
            }
            Val::Family(r, v) => {
                // 名前は図の札に出る。並べると、スライダーで行の高さが変わる
                let notes = vec!["線は、下の集合が上の集合に含まれること".into()];
                shown(format!("{} のイデアル {} 個", r.name(), v.len()), notes, Some(Picture::Lattice(r, v)))
            }
            Val::Polys(..) => shown(format!("{}（多項式の環。元は無限個）", eval::shown(&v)), Vec::new(), None),
            _ => Ok(None),
        }
    }

    /// 有限の環の元の条件を満たす番号の最小値 $\min\{k\in\mathbb N\mid a^k=1\}$ を数にした行。
    /// 番号がべきの指数だけに出る条件は、$\lvert K\rvert$ の 2 つ分までにくり返すので、そこまでに無ければ断る
    fn smallest(&self, line: &str) -> Result<Option<(String, Vec<String>)>, String> {
        let Some(k) = line.find("min ⦃") else { return Ok(None) };
        let open = k + "min ".len();
        let Some(end) = matching(&line[open..]).map(|e| open + e) else { return Ok(None) };
        let inner = line[open..end].trim_start_matches('⦃');
        let Some((v, cond)) = inner.split_once('∣') else { return Ok(None) };
        let v = v.trim();
        let Some(cond) = cond.trim().strip_prefix(&format!("({v}∈ℕ)∧")).filter(|_| v.chars().count() == 1) else { return Ok(None) };
        let cond = crate::views::set_of_sets::bare(cond);
        if !self.page.defs.iter().any(|(n, t)| t.contains("@gauss(") && mentions(cond, n)) {
            return Ok(None);
        }
        let most = self.page.rings().iter().map(|r| 2 * r.order).max().unwrap_or(0).min(4096);
        for n in 1..=most {
            match self.page.calculate(&format!("@exists({v}∈⦃{n}⦄) ({cond})")) {
                Ok((Val::Bool(true), _)) => {
                    let new = format!("{}{n}{}", &line[..k], &line[end + '⦄'.len_utf8()..]);
                    return Ok(Some((new, vec![format!("{} = 1, 2, … を順に入れて、初めて条件を満たす番号です", crate::expand::screen_name(v))])));
                }
                Ok((Val::Bool(false), _)) => {}
                Err(Stop::Say(e)) => return Err(e),
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    /// 剰余環の元の所属 $2x+1\in\mathbb F_3[x]/(x^2+1)$・$(x+1)^{-1}\in K$: 左を、右の環の中で計算する。逆元の無い元なら、そう断る
    fn belongs(&self, text: &str) -> Result<Option<Answer>, String> {
        if text.contains(['∀', '∃', '⦃', '∧', '∨', '⇒', '⇔', '=', '¬']) || text.contains("@forall") || text.contains("@exists") {
            return Ok(None);
        }
        let [(k, sign)] = crate::views::set_of_sets::outside(text, |c| matches!(c, '∈' | '∉'))[..] else { return Ok(None) };
        let (left, right) = (text[..k].trim(), text[k + sign.len_utf8()..].trim());
        let Ok(ring) = self.page.place(right) else { return Ok(None) };
        if matches!(ring.kind, Kind::Mod(_)) {
            return Ok(None);
        }
        match self.page.calculate(&format!("{left} in {right}")) {
            Ok((Val::El(r, a), _)) => {
                let kind = if sign == '∈' { "成り立つ（真）" } else { "成り立たない（偽）" };
                let mut notes = vec![format!("左辺は {} の元 {}", r.name(), eval::shown(&Val::El(r.clone(), a)))];
                match r.inverse(a).filter(|_| r.order > 1) {
                    Some(b) => notes.push(format!("逆元は {}", eval::shown(&Val::El(r.clone(), b)))),
                    None if a != 0 => notes.push("単元ではありません（逆元が無い）".into()),
                    None => {}
                }
                Ok(Some(Answer::Shown(Shown { kind: kind.into(), notes, defines: None, uses: Vec::new(), picture: Some(Picture::Element(r, a)) })))
            }
            Err(Stop::Say(e)) => Err(e),
            _ => Ok(None),
        }
    }

    /// 演算の表 $\operatorname{table}(\mathbb F_7)$・$\operatorname{table}(K)$（$K$ は有限の環の名前）
    fn table(&self, text: &str) -> Result<Option<Answer>, String> {
        let Some(inner) = text.trim().strip_prefix("{table}").map(str::trim_start).filter(|t| t.starts_with('(') && matching(t) == Some(t.len() - 1)) else { return Ok(None) };
        let Ok(r) = self.page.place(&inner[1..inner.len() - 1]) else { return Ok(None) };
        let (kind, mut notes) = self.whole(&r)?;
        notes.retain(|n| !n.starts_with("元: "));
        Ok(Some(Answer::Shown(Shown { kind: format!("{kind}の、足し算と掛け算の表"), notes, defines: None, uses: Vec::new(), picture: Some(Picture::Tables(r)) })))
    }

    fn reader(&self) -> Reader<'_> {
        Reader { params: self.page.params, defs: &self.page.defs, used: RefCell::default() }
    }

    /// 有限の環でない行: $\mathbb Z^2/A\mathbb Z^2$・$V_K(f)$・$\mathbb Q(\sqrt d)$・$\mathbb Q[t]/(f)$
    fn other(&self, line: &str, name: Option<&str>, text: &str) -> Result<Option<Answer>, String> {
        let r = self.reader();
        if let Some(a) = self.table(text)? {
            return Ok(Some(a));
        }
        for read in [Self::polynomials, Self::rational_polynomials] {
            match read(self, line) {
                Ok(Some(a)) => return Ok(Some(a)),
                Err(Stop::Say(e)) => return Err(e),
                _ => self.page.used.borrow_mut().clear(),
            }
        }
        let got = self.quotient_grid(&r, name, text).and_then(|a| match a {
            Some(a) => Ok(Some(a)),
            None => match self.zeros(&r, name, text)? {
                Some(a) => Ok(Some(a)),
                None => self.infinite(&r, line, name, text),
            },
        });
        let used = r.used.take();
        used.iter().for_each(|n| self.page.note(n));
        match got {
            Err(Stop::Say(e)) => Err(e),
            Err(Stop::Not) | Ok(None) => {
                self.page.used.borrow_mut().clear();
                Ok(None)
            }
            Ok(a) => Ok(a),
        }
    }

    fn quotient_grid(&self, r: &Reader, name: Option<&str>, text: &str) -> Result<Option<Answer>, Stop> {
        let Some((from, to, matrix)) = grid::find(text) else { return Ok(None) };
        let Some(g) = Grid::read(matrix, r)? else { return Ok(None) };
        let det = g.det();
        let title = format!("ℤ²/{0}ℤ²", g.name);
        if from == 0 && to == text.len() {
            let kind = if det == 0 { format!("{title}（類は無限個。≅ {}）", g.shape()) } else { format!("{title}（{} 個の類。≅ {}）", g.points()?.len(), g.shape()) };
            let mut notes = vec![format!("det {} = {}{}", g.name, signed(det), if det == 0 { "（列が 1 直線に並ぶので、どこまで行っても違う類がある）" } else { "。類の個数は、その絶対値" })];
            notes.push(match g.factors().into_iter().filter(|d| *d > 1).max() {
                Some(d) => format!("ねじれ: {d} 倍で 0 になる類がある（自由加群でない）"),
                None => "ねじれは無い（自由加群）".into(),
            });
            let kind = name.map_or(kind.clone(), |n| format!("{} = {kind}", crate::expand::screen_name(n)));
            return Ok(Some(Answer::Shown(Shown { kind, notes, defines: name.map(String::from), uses: Vec::new(), picture: Some(Picture::Grid(g)) })));
        }
        // 個数 |ℤ²/Aℤ²|
        let (Some(k), true) = (text[..from].trim_end().strip_suffix("abs("), text[to..].trim_start().starts_with(')')) else { return Ok(None) };
        if det == 0 {
            return Err(Stop::Say(format!("det {} = 0 なので、{title} の類は無限個あります", g.name)));
        }
        let n = g.points()?.len();
        let after = &text[to..];
        let after = &after[after.find(')').map_or(0, |i| i + 1)..];
        let note = format!("|{title}| = {n}（平行四辺形の中の整数の点を数えました）");
        if name.is_none() && k.trim().is_empty() {
            // = |det A|・= 6 を、数えた個数と比べる
            if let Some(right) = after.trim_start().strip_prefix('=') {
                let right = right.replace(' ', "");
                let size = [format!("abs(@det{})", g.name), format!("abs(@det({}))", g.name)];
                let value = if size.contains(&right) { det.abs() } else { r.whole(&right)? };
                let holds = n as i128 == value;
                let kind = if holds { "成り立つ（真）" } else { "成り立たない（偽）" }.to_string();
                let notes = vec![note, format!("右辺は {}", signed(value))];
                return Ok(Some(Answer::Shown(Shown { kind, notes, defines: None, uses: Vec::new(), picture: Some(Picture::Grid(g)) })));
            }
        }
        let body = format!("{k}{n}{after}");
        Ok(Some(Answer::Text(name.map_or(body.clone(), |m| format!("{m}={body}")), vec![note])))
    }

    /// $V_K(f)$ だけの行
    fn zeros(&self, r: &Reader, name: Option<&str>, text: &str) -> Result<Option<Answer>, Stop> {
        if name.is_some() {
            return Ok(None);
        }
        let Some((field, f, _)) = zero_parts(text).filter(|z| z.2.trim().is_empty()) else { return Ok(None) };
        let vars = unknowns(f, self.page.params, &|n| self.page.text(n).is_some());
        // 文字の無い f は、定数
        let x = match vars.as_slice() {
            [] => &"x".to_string(),
            [x] => x,
            _ => return Ok(None),
        };
        let (kind, p) = match field.trim() {
            "ℚ" => ('ℚ', 13),
            "ℝ" => ('ℝ', 13),
            "ℂ" => ('ℂ', 13),
            t => match &self.page.place(t)?.kind {
                Kind::Mod(p) if ring::is_prime(*p) => ('F', *p),
                _ => return Ok(None),
            },
        };
        let c = r.coefficients(f, x)?;
        let v = Roots::new(&c, String::new(), kind, p).map_err(Stop::Say)?;
        let title = format!("V({})", roots::text(&v.whole, x));
        let v = Roots { text: roots::text(&v.whole, x), ..v };
        let list = if kind == 'F' {
            // 定義のままの集合 {x∈𝔽ₚ ∣ f(x)=0} で数える
            let (Val::Set(s), _) = self.page.calculate(&format!("⦃{x}∣({x}∈{field})∧({f}=0)⦄"))? else { return Err(Stop::Not) };
            s.members.iter().map(u64::to_string).collect()
        } else {
            v.listed()
        };
        let place = if kind == 'F' { ring::field_name(p) } else { kind.to_string() };
        let shown = if list.is_empty() { "∅".into() } else { format!("{{{}}}", list.join(", ")) };
        let counts = format!("ℚ に {} 個、ℝ に {} 個、ℂ に {} 個、{} に {} 個", v.rational.len(), v.real.len(), v.complex.len(), ring::field_name(p), v.modulo(p).len());
        Ok(Some(Answer::Shown(Shown { kind: format!("{place} の中の {title} = {shown}（{} 個）", list.len()), notes: vec![format!("同じ式の根は、{counts}")], defines: None, uses: Vec::new(), picture: Some(Picture::Roots(v)) })))
    }

    /// $\mathbb Q(\sqrt d)$ と $\mathbb Q[t]/(f)$ の元
    fn infinite(&self, r: &Reader, line: &str, name: Option<&str>, text: &str) -> Result<Option<Answer>, Stop> {
        let (body, place) = placed(text);
        if let (None, Some(p)) = (name, place) {
            if let Some((t, note)) = r.divides(body, p)? {
                return Ok(Some(Answer::Shown(Shown { kind: if t { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), notes: vec![note], defines: None, uses: Vec::new(), picture: None })));
            }
        }
        let (k, body) = if let Some((t, place)) = r.scripts(text) {
            (r.field(&place)?, t)
        } else if let Some(p) = place {
            (r.field(p)?, r.words(body))
        } else {
            // 角括弧の類（名前を付けたもの・逆元）。文字の入った等式は、今までの道
            let classes = |t: &str| t.contains("@gauss(") && !t.starts_with(['ℚ', 'ℝ', 'ℂ']);
            let named = self.page.defs.iter().any(|d| classes(&d.1) && d.1 != text && mentions(text, &d.0));
            let direct = name.is_some() || text.contains("^(-") || text.contains('/');
            if !(named || direct && classes(text)) || text.contains(['∀', '⦃']) || text.starts_with(['ℚ', 'ℝ', 'ℂ']) {
                return Ok(None);
            }
            let Some(k) = r.only() else { return Ok(None) };
            let letter = k.root.as_ref().err().cloned().unwrap_or_default();
            // a=[2] だけなら、ガウス記号のまま
            if !named && !mentions(text, &letter) {
                return Ok(None);
            }
            (Some(k), body.to_string())
        };
        let Some(k) = k else { return Ok(None) };
        let _ = line;
        let head = |t: String| name.map_or(t.clone(), |n| format!("{} = {t}", crate::expand::screen_name(n)));
        let shown = |kind: String, notes: Vec<String>, picture: Option<Picture>| Ok(Some(Answer::Shown(Shown { kind, notes, defines: name.map(String::from), uses: Vec::new(), picture })));
        match r.answer(&body, &k)? {
            Out::Is(v) if name.is_none() => shown(if v { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), vec![format!("{} の中で、分数のまま計算しました", k.name())], None),
            Out::Is(_) => Ok(None),
            Out::Number(v, note) => {
                let t = v.written();
                Ok(Some(Answer::Text(name.map_or(t.clone(), |n| format!("{n}={t}")), vec![note])))
            }
            Out::Element(k, a) => {
                let t = k.shown(&a);
                let mut notes = vec![format!("{} の元", k.name())];
                if k.base == 'ℝ' && k.name() == format!("ℝ[{0}]/({0}² + 1)", k.name().chars().nth(2).unwrap_or('t')) {
                    notes.push("[a + bt] を複素数 a + bi とみなすと、足し算も掛け算も同じです".into());
                }
                let (trace, norm) = k.trace_norm(&a)?;
                let mut picture = None;
                if let Ok(d) = k.root {
                    let at = |i: usize| a.get(i).map_or(0.0, |c| c.f());
                    let conj: Vec<numbers::Q> = a.iter().enumerate().map(|(i, c)| if i == 1 { c.neg() } else { *c }).collect();
                    notes.push(format!("共役 {}、ノルム {}、トレース {}", k.shown(&conj), norm.text(), trace.text()));
                    picture = Some(Picture::Conjugate(d, at(0), at(1), [t.clone(), k.shown(&conj)]));
                }
                match k.inverse(&a) {
                    Ok(b) => notes.push(format!("逆元 {}", k.shown(&b))),
                    Err(Stop::Say(e)) => notes.push(e),
                    Err(Stop::Not) => {}
                }
                shown(if name.is_some() { head(t) } else { format!("値 {t}") }, notes, picture)
            }
        }
    }

    /// 環だけの行の、種類の文と注
    fn whole(&self, r: &Rc<Ring>) -> Result<(String, Vec<String>), String> {
        let mut notes = Vec::new();
        if let Kind::Poly { p, f, letter } = &r.kind {
            if let Some(v) = ring::factor(f, *p, eval::MOST) {
                let whole = v.len() == 1 && v[0].1 == 1;
                notes.push(if whole { format!("{} は {} の上で既約", ring::poly_text(f, letter), ring::field_name(*p)) } else { format!("{} = {}（既約でない）", ring::poly_text(f, letter), ring::factors_text(&v, letter)) });
            }
        }
        if r.order > eval::MOST {
            notes.push("元が多いので、並べずに個数だけを出しています".into());
            return Ok((format!("{}（元 {} 個の環）", r.name(), r.order), notes));
        }
        let what = if r.order == 1 { "0 だけの環" } else if r.non_unit().is_none() { "体" } else { "環。体ではない" };
        if r.order <= 32 {
            notes.push(format!("元: {}", (0..r.order).map(|a| r.shown(a)).collect::<Vec<_>>().join("、")));
        }
        notes.extend(inverses(r));
        match r.zero_divisors() {
            Some((a, b)) => {
                notes.push(format!("零因子がある: [{}]·[{}] = [0]", r.shown(a), r.shown(b)));
                let stuck: Vec<u64> = (1..r.order).filter(|a| !r.is_unit(*a)).collect();
                let list: Vec<String> = stuck.iter().take(12).map(|a| r.shown(*a)).collect();
                notes.push(format!("逆元の無い元は、0 のほかに {} 個: {}{}", stuck.len(), list.join("、"), if stuck.len() > list.len() { "、…" } else { "" }));
            }
            None if r.order > 1 => {
                if let (Some(g), n @ 2..) = r.primitive() {
                    notes.push(format!("0 でない {n} 個の元は、どれも g = [{}] の累乗", r.shown(g)));
                }
            }
            None => {}
        }
        Ok((format!("{}（元 {} 個の{what}）", r.name(), r.order), notes))
    }

    /// 式の中の個数 `abs(…)` を数に（ほかの式と混ざった行）
    fn counted(&self, line: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = line;
        let mut hit = false;
        while let Some(k) = rest.find("abs(") {
            let open = k + 3;
            let end = open + matching(&rest[open..])?;
            let whole = &rest[k..=end];
            match self.page.calculate(whole) {
                Ok((Val::Int(v), cx)) if cx.touched.get() => {
                    out.push_str(&rest[..k]);
                    out.push_str(&v.to_string());
                    hit = true;
                }
                _ => out.push_str(&rest[..=end]),
            }
            rest = &rest[end + 1..];
        }
        hit.then(|| out + rest)
    }
}

fn signed(v: i128) -> String {
    v.to_string().replace('-', "−")
}

/// `V_(K)(f)…` の、体と式と残り
fn zero_parts(text: &str) -> Option<(&str, &str, &str)> {
    let rest = text.trim_start().strip_prefix("V_")?;
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let after = rest[end + 1..].trim_start();
    let close = matching(after).filter(|_| after.starts_with('('))?;
    Some((&rest[1..end], &after[1..close], &after[close + 1..]))
}

/// 式の中の、値の決まっていない 1 文字の名前（出た順）
fn unknowns(f: &str, params: &Params, known: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(n) = syntax::parse(f) {
        n.names(&mut names);
    }
    names.retain(|n| !params.contains_key(n) && !known(n));
    names.sort();
    names
}

/// 名前 V を、ほかの行が決めていないか
fn zero_sets_allowed(lines: &[String], params: &Params) -> bool {
    !params.contains_key("V") && !lines.iter().any(|l| definition(l).is_some_and(|d| d.0 == "V") || l.split_once('=').is_some_and(|(a, _)| a.trim_start().starts_with("V_(") && !a.contains(")(")))
}

/// 文の中の $V_K(f)$ を、定義のままの集合 $\{x\in K\mid f(x)=0\}$ に
fn zero_set(line: &str, params: &Params, lines: &[String]) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(k) = rest.find("V_(") {
        out.push_str(&rest[..k]);
        let (field, f, after) = zero_parts(&rest[k..])?;
        let vars = unknowns(f, params, &|n| lines.iter().any(|l| definition(l).is_some_and(|d| d.0 == n)));
        match vars.as_slice() {
            [x] => out.push_str(&format!("⦃{x}∣({x}∈{field})∧({f}=0)⦄")),
            [x, y] => out.push_str(&format!("⦃({x},{y})∣(({x},{y})∈{field}^(2))∧({f}=0)⦄")),
            _ => return None,
        }
        hit = true;
        rest = after;
    }
    hit.then(|| out + rest)
}

/// $V_K(p)$ の $p$ が、$p(x)=x^2+1$ の行で決めた関数の名前なら、その式に
fn named_polynomials(line: &str, functions: &std::collections::HashMap<String, (Vec<String>, String)>) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(k) = rest.find("V_(") {
        out.push_str(&rest[..k]);
        let Some((field, f, after)) = zero_parts(&rest[k..]) else { break };
        let named = crate::views::set_of_sets::name_of(f).and_then(|n| functions.get(&n));
        hit |= named.is_some();
        out.push_str(&format!("V_({field})({})", named.map_or(f, |d| d.1.as_str())));
        rest = after;
    }
    hit.then(|| out + rest)
}

/// 逆元の一覧（元が 16 個まで。0 のほかの、逆元のある元）
pub(crate) fn inverses(r: &Ring) -> Option<String> {
    const MANY: u64 = 16;
    if !(3..=MANY).contains(&r.order) {
        return None;
    }
    let show = |a: u64| if matches!(r.kind, Kind::Mod(_)) { r.shown(a) } else { format!("[{}]", r.shown(a)) };
    let list: Vec<String> = (1..r.order).filter_map(|a| Some(format!("{}⁻¹ = {}", show(a), show(r.inverse(a)?)))).collect();
    Some(format!("逆元: {}", list.join("、")))
}

/// 頭に名前の無い行か
fn name_free(head: &Option<(String, &str)>) -> bool {
    head.is_none()
}

/// 計算の済んだ行の答えを覚えて、その行の代わりに置く目印を作る（環のほかの段からも使う）
pub(crate) fn say(line: &str, kind: String, notes: Vec<String>) -> String {
    remember(line, Shown { kind, notes, defines: None, uses: Vec::new(), picture: None }, Vec::new())
}

fn remember(line: &str, mut s: Shown, uses: Vec<String>) -> String {
    s.uses = uses;
    let n = line.bytes().chain(s.kind.bytes()).chain(s.notes.iter().flat_map(|n| n.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("{MARK}{})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、環の言葉を開く。返すのは書き直した `src`（変わらなければ None）
/// 体 K の上で既約な多項式の文 `f は K 上既約` を、$K[x]/(f)$ は体、に（体の上の 1 変数の多項式では、同じこと）
fn irreducible_over(line: &str) -> Option<String> {
    let (f, rest) = line.split_once('は')?;
    let rest = rest.trim().trim_end_matches("です").trim_end_matches("である").trim_end_matches("多項式").trim_end_matches('な').trim();
    let k = rest.strip_suffix("既約")?.trim().trim_end_matches('で').trim().strip_suffix('上')?.trim().trim_end_matches('の').trim();
    let number = k.strip_prefix("{vec_F}_").is_some_and(|q| q.trim_matches(['(', ')']).parse::<u64>().is_ok());
    if !number && !["ℚ", "ℝ", "ℂ"].contains(&k) {
        return None;
    }
    let names = crate::generic::Scan::new(f.trim())?.names();
    let [x] = names.as_slice() else { return None };
    (x.len() == 1 && !f.contains(['=', ','])).then(|| format!("{k} @gauss({x}) /({})は体", f.trim()))
}

pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    READ.with(|s| s.borrow_mut().clear());
    rows.iter_mut().for_each(|r| if let Some(t) = irreducible_over(r) { *r = t });
    LETTERS.with(|l| *l.borrow_mut() = written_letters(src.lines().map(str::trim)));
    let mut renamed = None;
    if src.contains("V_(") || rows.iter().any(|r| r.contains("V_(")) {
        let all: Vec<String> = src.lines().map(String::from).chain(rows.iter().cloned()).collect();
        let functions = crate::derivatives::functions(&all);
        rows.iter_mut().for_each(|r| if let Some(t) = named_polynomials(r, &functions) { *r = t });
        let new: Vec<String> = src.lines().map(|l| named_polynomials(l, &functions).unwrap_or_else(|| l.to_string())).collect();
        renamed = Some(new.join("\n")).filter(|t| t != src);
    }
    let whole = renamed.clone();
    let src = whole.as_deref().unwrap_or(src);
    let stirred = |l: &str| l.contains(['≅', '≇']) && (l.contains("@gauss(") || l.contains("^(×)") || l.contains("ℚ(")) || ["{vec_F}_", "ℤ/", " in ", "ℤ^(2)/", "V_(", "N_(", "{Tr}_(", "{Nm}_("].iter().any(|w| l.contains(w)) || l.contains("@gauss(") && l.contains("/") || l.contains("既約") || l.contains("{minpoly}") || l.contains('∣') && !l.contains('⦃') || l.trim_end().ends_with("@gauss(x) )") || l.contains("@exists(") && ["∈ℚ @gauss(", "∈ℤ @gauss(", "∈ℝ @gauss(", "∈ℂ @gauss("].iter().any(|w| l.contains(w));
    if !src.lines().chain(rows.iter().map(String::as_str)).any(stirred) {
        return Ok(None);
    }
    // ベクトル F⃗=(1,2,3)・ベクトル場 F⃗(x,y)=… があれば、{vec_F}_3 はその成分
    let vector = |l: &str| l.trim_start().strip_prefix("{vec_F}").is_some_and(|r| r.trim_start().starts_with(['=', '(']) && r.contains('='));
    if params.contains_key("vec_F") || src.lines().chain(rows.iter().map(String::as_str)).any(vector) {
        return Ok(None);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for r in rows.iter() {
        if !lines.iter().any(|l| l == r.trim()) {
            lines.push(r.trim().to_string());
        }
    }
    // 根の集合 V_K(f) は、名前をたどるときは定義のままの集合
    let zeros = |l: &String| if zero_sets_allowed(&lines, params) { zero_set(l, params, &lines).unwrap_or_else(|| l.clone()) } else { l.clone() };
    let read: Vec<String> = lines.iter().map(zeros).collect();
    let sheet = Sheet::new(&read, params);
    let mut opened: Vec<(String, String)> = Vec::new();
    // 行が使う、ここの書き方の定義だけを開く
    let mut needed: Vec<String> = Vec::new();
    for r in rows.iter() {
        let mut stack = vec![r.trim().to_string()];
        while let Some(t) = stack.pop() {
            let text = definition(&t).map_or(t.as_str(), |d| d.1).to_string();
            for (n, right) in &sheet.page.defs {
                if !needed.contains(n) && mentions(&text, n) {
                    needed.push(n.clone());
                    stack.push(right.clone());
                }
            }
        }
    }
    let turn = |line: &str, again: bool| -> Result<Option<String>, String> {
        // 環の同型・ℤ[i]/(α)・𝔽₄（元の数の文も）
        let known = |n: &str| sheet.page.text(n).map(String::from);
        let head = definition(line).filter(|_| !again && !line.contains(['≅', '≇']));
        if let Some(told) = isomorphism::read(head.as_ref().map_or(line, |d| d.1), params, &known) {
            let name = head.as_ref().map(|d| d.0.clone());
            match told {
                isomorphism::Told::Text(t, notes) if name.is_none() => {
                    READ.with(|r| r.borrow_mut().push((t.clone(), Vec::new(), notes)));
                    return Ok(Some(t));
                }
                isomorphism::Told::Kind(kind, notes, ring) => {
                    let kind = name.as_ref().map_or(kind.clone(), |n| format!("{} = {kind}", crate::expand::screen_name(n)));
                    let picture = ring.map(|r| Picture::Whole(Rc::new(r)));
                    return Ok(Some(remember(line, Shown { kind, notes, defines: name, uses: Vec::new(), picture }, Vec::new())));
                }
                isomorphism::Told::Text(..) => {}
            }
        }
        let answer = sheet.answer(line, again)?;
        let uses = sheet.page.used.borrow().clone();
        Ok(match answer {
            Some(Answer::Text(t, notes)) => {
                READ.with(|r| r.borrow_mut().push((t.clone(), uses, notes)));
                Some(t)
            }
            Some(Answer::Shown(s)) => Some(remember(line, s, uses)),
            None => sheet.counted(line).filter(|_| sheet.ours(line, &mut Vec::new())).inspect(|t| READ.with(|r| r.borrow_mut().push((t.clone(), sheet.page.used.borrow().clone(), Vec::new())))),
        })
    };
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        let name = definition(&line).map(|d| d.0);
        // V_K(f) と、ほかの式の混ざった行は、定義のままの集合で読む
        let whole = zero_parts(&line).is_some_and(|z| z.2.trim().is_empty() && !z.1.contains('y')) || !zero_sets_allowed(&lines, params);
        let put = if whole { None } else { zero_set(&line, params, &lines) };
        // もう決めた名前の 2 行目は、等式
        let again = name.is_some_and(|n| sheet.page.text(&n).is_some_and(|t| Some(t) != definition(&line).map(|d| d.1)));
        let mut t = if put.is_none() { turn(&line, again)? } else { None };
        // V_K(f) だけの行で、図にできないもの（K が 𝔽ₚ[t]/(f) など）も、定義のままの集合で
        let put = put.or_else(|| if t.is_none() && zero_sets_allowed(&lines, params) { zero_set(&line, params, &lines) } else { None });
        if let Some(p) = put {
            t = turn(&p, again)?.or(Some(p));
        }
        if let Some(t) = t {
            opened.push((r.trim().to_string(), t.clone()));
            *r = t;
        }
    }
    let mut changed = false;
    let out: Vec<String> = src.lines().map(|l| {
        let t = l.trim();
        if let Some((_, new)) = opened.iter().find(|o| o.0 == t) {
            changed = true;
            return new.clone();
        }
        let wanted = definition(t).is_some_and(|d| needed.contains(&d.0));
        let put = lines.iter().position(|x| x == t).map_or(t, |k| read[k].as_str());
        match wanted.then(|| turn(put, false)) {
            Some(Ok(Some(new))) => {
                changed = true;
                new
            }
            _ => l.to_string(),
        }
    }).collect();
    Ok(changed.then(|| out.join("\n")).or(renamed))
}
