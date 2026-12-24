//! 微分の形の行（文書 41 の CG5）: 伊藤の公式 $d(W_t^3)=3W_t^2\,dW_t+3W_t\,dt$・積の公式 $d(X_tY_t)=X_t\,dY_t+Y_t\,dX_t+dX_t\,dY_t$・
//! 掛け算の表 $dW_t\,dW_t=dt$・$dW_t\,dt=0$。
//!
//! 微分の記号 1 つは、ブラウン運動ごとの $dW^m$ の係数と $dt$ の係数の組。過程 $X$ なら方程式の $b\,dW+a\,dt$、関数なら
//! $dF=\sum F_{x_j}dX_j+(F_t+\frac12\sum F_{x_jx_k}\,b_j\cdot b_k)\,dt$。記号の積は $dW^m\,dW^m=dt$ だけが残り、3 つ以上の積は 0。
//! $g\circ dX=g\,dX+\frac12dg\,dX$。両辺の係数を別々に求めて、式のまま比べる

use super::super::random::num;
use super::super::sde::{self, state_letter, Law};
use super::super::{matching, Row};
use super::form::held;
use super::hidden_note;
use crate::diff::{add, diff, mul, sub};
use crate::exact::vanish::{decide, expr_with, simple, Zero};
use crate::expand::{current_defs, Expander, Val};
use crate::parser::Expr;
use crate::scene::Scene;

/// 微分の記号の中身
#[derive(Clone)]
enum Mark {
    Time,
    /// $dX$ と $\circ\,dX$
    Of(String, bool),
    /// $d(F)$ の F の文
    Function(String),
}

fn hole(k: usize) -> String {
    format!("sdemark{k}")
}

/// 係数の組: ブラウン運動ごとと、$dt$
type Form = (Vec<Expr>, Expr);

/// 文の微分の記号と過程の値を文字にする。微分の記号が無ければ空の並び
fn lettered(text: &str, names: &[String], marks: &mut Vec<Mark>) -> Option<String> {
    let c: Vec<char> = text.chars().collect();
    let skip = |mut k: usize| {
        while c.get(k) == Some(&' ') {
            k += 1;
        }
        k
    };
    // 位置 k から始まる過程 `W_(t)`・`{X}_(t)`・時刻の無い W
    let process = |k: usize| -> Option<(String, usize)> {
        let braced = c.get(k) == Some(&'{');
        let end = if braced { k + c[k..].iter().position(|c| *c == '}')? } else { k + c[k..].iter().take_while(|c| c.is_alphanumeric()).count() };
        let from = if braced { k + 1 } else { k };
        // 掛け算の並び XW は、名前 1 文字ずつ
        let found = names.iter().filter(|n| c[from..end].starts_with(&n.chars().collect::<Vec<_>>()) && (!braced || n.chars().count() == end - from)).max_by_key(|n| n.len())?;
        let next = if braced { end + 1 } else { from + found.chars().count() };
        let time: Vec<char> = "_(t)".chars().collect();
        match c.get(next) {
            Some('_') => c[next..].starts_with(&time).then(|| (found.clone(), next + 4)),
            Some('(') => None,
            _ => Some((found.clone(), next)),
        }
    };
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let apart = k == 0 || !(c[k - 1] == '{' || c[k - 1] == '_' || c[k - 1] == '@');
        let mut put = |m: Mark, out: &mut String| {
            marks.push(m);
            out.push_str(&format!(" {{{}}} ", hole(marks.len() - 1)));
        };
        if c[k] == '∘' {
            let at = skip(k + 1);
            if c.get(at) == Some(&'d') {
                if let Some((n, next)) = process(skip(at + 1)) {
                    // 前の因子に掛かる
                    out.push('*');
                    put(Mark::Of(n, true), &mut out);
                    k = next;
                    continue;
                }
            }
            return None;
        }
        if c[k] == 'd' && apart {
            let at = skip(k + 1);
            if c.get(at) == Some(&'t') && !c.get(at + 1).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '(')) {
                put(Mark::Time, &mut out);
                k = at + 1;
                continue;
            }
            if let Some((n, next)) = process(at) {
                put(Mark::Of(n, false), &mut out);
                k = next;
                continue;
            }
            // d(F)・d f(W_t)
            let open = if c.get(at) == Some(&'(') { Some(at) } else { (c.get(at).is_some_and(|c| c.is_alphabetic()) && c.get(at + 1) == Some(&'(')).then_some(at + 1) };
            if let Some(open) = open {
                // d f(W_t) の f は、決めた関数だけ（決めていなければ、掛け算と読まれる）
                if open != at && current_defs().get(&c[at].to_string()).is_none() {
                    return None;
                }
                let end = matching(&c, open)?;
                let inside: String = c[at..=end].iter().collect();
                put(Mark::Function(inside), &mut out);
                k = end + 1;
                continue;
            }
        }
        if apart && (c[k].is_alphabetic() || c[k] == '{') {
            if let Some((n, next)) = process(k) {
                out.push_str(&format!(" {{{}}} ", state_letter(&n)));
                k = next;
                continue;
            }
            // ほかの名前・関数は、終わりまで写す
            let end = if c[k] == '{' { k + c[k..].iter().position(|c| *c == '}')? + 1 } else { k + c[k..].iter().take_while(|c| c.is_alphabetic()).count() };
            // 1 文字ずつの積（tW）の中の過程も見る
            let end = if c[k] != '{' && (k + 1..end).any(|j| process(j).is_some()) { k + 1 } else { end };
            out.extend(&c[k..end]);
            k = end;
            continue;
        }
        out.push(c[k]);
        k += 1;
    }
    Some(out)
}

struct Reader<'a> {
    law: Law,
    row: &'a Row<'a>,
}

impl Reader<'_> {
    fn open(&self, text: &str) -> Result<Expr, String> {
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let defs = current_defs();
        match Expander::new(&defs, self.row.params).val(&e)? {
            Val::S(e) if !matches!(e, Expr::Tuple(_) | Expr::List(..)) => Ok(e),
            _ => Err("微分の行は、数 1 つの式で書いてください".into()),
        }
    }

    fn slope(e: &Expr, v: &str) -> Result<Expr, String> {
        if e.uses_var(v) { diff(e, v) } else { Ok(num(0.0)) }
    }

    /// 過程 $X_j$ の番号
    fn index(&self, n: &str) -> Result<usize, String> {
        self.law.states.iter().position(|s| s == n).ok_or_else(|| "内部エラー: 過程が表にありません".into())
    }

    fn zero(&self) -> Form {
        (vec![num(0.0); self.law.noises.len()], num(0.0))
    }

    fn of(&self, k: usize) -> Form {
        (self.law.spread[k].clone(), self.law.drift[k].clone())
    }

    fn plus(a: Form, b: Form) -> Form {
        (a.0.into_iter().zip(b.0).map(|(a, b)| add(a, b)).collect(), add(a.1, b.1))
    }

    fn scaled(g: &Expr, f: &Form) -> Form {
        (f.0.iter().map(|b| mul(g.clone(), b.clone())).collect(), mul(g.clone(), f.1.clone()))
    }

    /// 積 $\alpha\beta$ の $dt$ の係数
    fn product(a: &Form, b: &Form) -> Expr {
        a.0.iter().zip(&b.0).fold(num(0.0), |s, (a, b)| add(s, mul(a.clone(), b.clone())))
    }

    /// 伊藤の公式
    fn function(&self, f: &Expr) -> Result<Form, String> {
        let letters: Vec<String> = self.law.states.iter().map(|s| state_letter(s)).collect();
        let mut out = self.zero();
        out.1 = Self::slope(f, "t")?;
        for (j, v) in letters.iter().enumerate() {
            let one = Self::slope(f, v)?;
            if one == num(0.0) {
                continue;
            }
            out = Self::plus(out, Self::scaled(&one, &self.of(j)));
            for (k, w) in letters.iter().enumerate() {
                let two = Self::slope(&one, w)?;
                if two != num(0.0) {
                    out.1 = add(out.1, mul(num(0.5), mul(two, Self::product(&self.of(j), &self.of(k)))));
                }
            }
        }
        Ok(out)
    }

    /// 微分の記号の入った文の、係数の組
    fn form(&self, text: &str, marks: &[Mark]) -> Result<Option<Form>, String> {
        let e = self.open(text)?;
        let clear = |e: &Expr| e.substitute(&|v| v.starts_with("sdemark").then(|| num(0.0)));
        let own: Vec<usize> = (0..marks.len()).filter(|k| e.uses_var(&hole(*k))).collect();
        // 記号の無い項があってはいけない
        if clear(&e) != num(0.0) && !matches!(self.zeroed(&clear(&e))?, Zero::Always(_)) {
            return Ok(None);
        }
        let forms = marks
            .iter()
            .map(|m| match m {
                Mark::Time => Ok((self.zero().0, num(1.0))),
                Mark::Of(n, _) => Ok(self.of(self.index(n)?)),
                Mark::Function(f) => self.function(&self.open(f)?),
            })
            .collect::<Result<Vec<Form>, String>>()?;
        let mut out = self.zero();
        for &j in &own {
            let one = Self::slope(&e, &hole(j))?;
            let g = clear(&one);
            out = Self::plus(out, Self::scaled(&g, &forms[j]));
            if matches!(marks[j], Mark::Of(_, true)) {
                let turned = self.function(&g)?;
                out.1 = add(out.1, mul(num(0.5), Self::product(&turned, &forms[j])));
            }
            for &k in &own {
                let two = clear(&Self::slope(&one, &hole(k))?);
                if two != num(0.0) {
                    out.1 = add(out.1, mul(num(0.5), mul(two, Self::product(&forms[j], &forms[k]))));
                }
            }
        }
        Ok(Some(out))
    }

    fn free(&self) -> Vec<String> {
        self.law.states.iter().map(|s| state_letter(s)).chain(std::iter::once("t".into())).collect()
    }

    fn zeroed(&self, e: &Expr) -> Result<Zero, String> {
        let mut vars = self.free();
        e.collect_vars(&mut vars);
        let (t, a) = expr_with(e, self.row.params, &vars)?;
        Ok(decide(&t, &a, &[], self.row.params))
    }

    /// 係数の組を画面の字に
    fn text(&self, f: &Form) -> Option<String> {
        let mut out = String::new();
        let each = f.0.iter().zip(&self.law.noises).map(|(e, n)| (e, format!("d{}_t", crate::expand::screen_name(n)))).chain(std::iter::once((&f.1, "dt".to_string())));
        for (e, d) in each {
            // 過程の文字を、簡約の後で W_t に替える
            let plain = e.substitute(&|v| self.law.states.iter().position(|s| state_letter(s) == v).map(|k| Expr::Var(held(k))));
            let mut vars = vec!["t".to_string()];
            plain.collect_vars(&mut vars);
            let (t, a) = expr_with(&plain, self.row.params, &vars).ok()?;
            let t = simple(&t, &a);
            if t.is_zero() {
                continue;
            }
            let sum = matches!(t, crate::exact::term::Term::Add(_));
            let mut word = super::form::term_text(&t);
            for (k, s) in self.law.states.iter().enumerate() {
                word = word.replace(&held(k), &format!("{}_t", crate::expand::screen_name(s)));
            }
            let (minus, word) = match word.strip_prefix(['−', '-']).filter(|_| !sum) {
                Some(w) => (true, w.to_string()),
                None => (false, if sum { format!("({word})") } else { word }),
            };
            let word = if word == "1" { d } else { format!("{word} {d}") };
            out = match (out.is_empty(), minus) {
                (true, false) => word,
                (true, true) => format!("−{word}"),
                (false, false) => format!("{out} + {word}"),
                (false, true) => format!("{out} − {word}"),
            };
        }
        Some(if out.is_empty() { "0".into() } else { out })
    }
}

/// 微分の形の行かもしれない文か（$dW_t$・$d(W_t^3)$ のある、方程式でない行）
pub(super) fn shaped(text: &str) -> bool {
    let defs = current_defs();
    let name = |c: &crate::views::Claim| c.names.iter().any(|n| text.contains(&format!("d{n}_(t)")) || text.contains(&format!("d {n}_(t)")) || text.starts_with("d(") && text.contains(&format!("{n}_(t)")));
    defs.views.iter().any(|c| sde::is_process(c) && name(c)) && !defs.views.iter().any(|c| c.line.trim() == text.trim())
}

/// 微分の形の行。違えば `None`
pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    let text = row.source;
    let candidate = text.contains("d") && !text.contains("@int") && !super::written(text);
    if !candidate {
        return Ok(None);
    }
    let defs = current_defs();
    let mut names: Vec<String> = Vec::new();
    for c in defs.views.iter().filter(|c| sde::is_process(c)) {
        names.extend(c.names.iter().cloned());
    }
    let Some(sides) = super::split_outside(text, '=').filter(|s| s.len() <= 2) else { return Ok(None) };
    let mut marks: Vec<Vec<Mark>> = Vec::new();
    let mut texts = Vec::new();
    for s in &sides {
        let mut own = Vec::new();
        let Some(t) = lettered(&s.text, &names, &mut own) else { return Ok(None) };
        marks.push(own);
        texts.push(t);
    }
    // 過程の微分が 1 つも無い行（dt = … や、過程の無い d(x)）は、ほかの行
    let touches = |m: &Mark| match m {
        Mark::Time => false,
        Mark::Of(..) => true,
        Mark::Function(f) => f.contains("sdestate_") || names.iter().any(|n| f.contains(&format!("{n}_(t)"))),
    };
    if !marks.iter().flatten().any(touches) || marks[0].is_empty() {
        return Ok(None);
    }
    // 関数の中の過程も文字に
    for m in marks.iter_mut().flatten() {
        if let Mark::Function(f) = m {
            let mut none = Vec::new();
            let Some(t) = lettered(f, &names, &mut none).filter(|_| none.is_empty()) else { return Ok(None) };
            *f = t;
        }
    }
    let whole = texts.join(" ") + &marks.iter().flatten().map(|m| match m { Mark::Function(f) => f.clone(), Mark::Of(n, _) => format!("{{{}}}", state_letter(n)), Mark::Time => String::new() }).collect::<Vec<_>>().join(" ");
    let used: Vec<String> = names.iter().filter(|n| whole.contains(&format!("{{{}}}", state_letter(n)))).cloned().collect();
    used.iter().for_each(|n| crate::expand::note_used(n));
    let r = Reader { law: sde::law(used, row.params)?, row };
    let mut forms = Vec::new();
    for (t, m) in texts.iter().zip(&marks) {
        match r.form(t, m)? {
            Some(f) => forms.push(f),
            None => return Err("微分の行は、どの項にも dW_t か dt を付けてください".into()),
        }
    }
    let left = r.text(&forms[0]);
    let table = "掛け算の表: dW_t dW_t = dt、dW_t dt = dt dt = 0（違うブラウン運動どうしは 0）";
    let [a, b] = forms.as_slice() else {
        let mut s = Scene::new(format!("= {}", left.ok_or("係数を式のまま計算できません")?));
        s.note(table);
        hidden_note(&mut s);
        return Ok(Some(s));
    };
    let mut unknown = false;
    let mut now = false;
    let mut wrong = None;
    let each = a.0.iter().zip(&b.0).zip(&r.law.noises).map(|((a, b), n)| (sub(a.clone(), b.clone()), format!("d{}_t", crate::expand::screen_name(n)))).chain(std::iter::once((sub(a.1.clone(), b.1.clone()), "dt".to_string())));
    for (d, name) in each {
        match r.zeroed(&d)? {
            Zero::Always(by) => now |= by,
            Zero::Never(..) => wrong = wrong.or(Some(name)),
            Zero::Unknown => unknown = true,
        }
    }
    let mut s = Scene::new(match (&wrong, unknown) {
        (Some(d), _) => format!("成り立たない（偽）。{d} の係数が違います{}", left.map_or(String::new(), |l| format!("（左は {l}）"))),
        (None, true) => "真か偽か、この方法では決められません".into(),
        _ => format!("成り立つ（真）{}", if now { "。スライダーの今の値で" } else { "" }),
    });
    s.note(format!("両辺の dW_t と dt の係数を別々に比べました。{table}"));
    hidden_note(&mut s);
    Ok(Some(s))
}
