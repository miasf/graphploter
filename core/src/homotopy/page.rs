//! 式の一覧から、図形の名前・数・貼り合わせ・境界の行列を引く

use std::cell::RefCell;

use super::complex::Arrow;
use super::space::{bare, name, show, split, tight, Space, World};
use crate::eval::Params;

pub(crate) struct Page<'a> {
    pub params: &'a Params,
    pub lines: Vec<String>,
    src: String,
    used: RefCell<Vec<String>>,
}

impl<'a> Page<'a> {
    pub fn new(src: &str, rows: &[String], params: &'a Params) -> Page<'a> {
        let lines = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        Page { params, lines, src: src.to_string(), used: RefCell::new(Vec::new()) }
    }

    pub fn forget(&self) {
        self.used.borrow_mut().clear();
    }

    pub fn uses(&self) -> Vec<String> {
        self.used.borrow().clone()
    }

    fn note(&self, n: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == n) {
            u.push(n.to_string());
        }
    }

    /// `頭=右辺` の行の右辺
    pub fn right(&self, head: &str) -> Option<String> {
        let head = tight(head);
        self.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| tight(h) == head && !r.starts_with('=')).map(|p| p.1.trim().to_string()))
    }

    /// 並べた集合の直和 ⦃1,2⦄⊔⦃5⦄ や論理の p∨q でなく、球面などの図形の式か（名前は、決めた行を見る）
    pub fn shaped(&self, t: &str) -> bool {
        const MARKS: [&str; 6] = ["S^(", "T^(", "D^(", "P^(", "{Sigma}", "L("];
        let own = |t: &str| MARKS.iter().any(|m| t.contains(m)) || t.starts_with("ℝ^(");
        let t = tight(t);
        own(&t) || split(&t, |c| "∨⊔⨿⋕×".contains(c)).iter().filter_map(|p| name(bare(p))).any(|n| self.right(&n).is_some_and(|r| own(&tight(&r))))
    }

    /// 関数 `名前(…)=…` の行があるか
    pub fn function(&self, head: &str) -> bool {
        let head = format!("{}(", tight(head));
        self.lines.iter().any(|l| {
            let Some((h, _)) = l.split_once('=') else { return false };
            // χ(X)=2 の X は図形の名前で、引数の文字ではない
            let h = tight(h);
            h.strip_prefix(&head).and_then(|a| a.strip_suffix(')')).is_some_and(|a| split(a, |c| c == ',').iter().all(|v| name(v).is_some_and(|v| v.starts_with(char::is_lowercase) && self.right(&v).is_none())))
        })
    }

    /// 決めた名前か（スライダーか、`名前=…` の行）
    pub fn defined(&self, n: &str) -> bool {
        self.params.contains_key(n) || self.right(n).is_some() || self.function(n)
    }

    /// 写像の文（行列の名前か、その場の行列・数）
    pub fn arrow(&self, text: &str) -> Option<Arrow> {
        let t = bare(text);
        let number = |t: &str| self.number(t);
        if let Some(r) = self.right(t) {
            self.note(&tight(t));
            return Arrow::read(&r, &number);
        }
        // ∂_1=0 は、行列の行が別にあれば {partial}_1=0 になっている
        Arrow::read(t, &number)
    }
}

impl World for Page<'_> {
    fn named(&self, n: &str) -> Option<String> {
        if self.params.contains_key(n) {
            return None;
        }
        let r = self.lines.iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            (name(h).as_deref() == Some(n)).then(|| r.trim().to_string())
        })?;
        self.note(n);
        Some(r)
    }

    fn number(&self, text: &str) -> Option<f64> {
        let t = text.trim();
        if let Ok(v) = t.parse() {
            return Some(v);
        }
        if t.is_empty() || t.contains(['∈', '⦃', '⟦', '=', '∼', ',']) {
            return None;
        }
        let (v, _) = crate::equation::eval_constant_with(t, self.params).ok()?;
        self.params.keys().filter(|k| t.contains(k.as_str())).for_each(|k| self.note(k));
        Some(v)
    }

    fn glued(&self, text: &str) -> Option<Space> {
        let g = crate::textbook::glued(text, self.params, &self.src, &self.lines)?;
        // 使った名前
        if let Some((x, _)) = text.split_once('/') {
            if let Some(n) = name(x) {
                self.note(&n);
            }
        }
        Some(match g {
            None => Space::Sphere(1),
            Some(g) => {
                let closed = g.chi + g.boundaries as i64;
                let genus = usize::try_from(if g.orientable { (2 - closed) / 2 } else { 2 - closed }).ok()?;
                Space::Surface(g.orientable, genus, g.boundaries)
            }
        })
    }

    fn degree(&self, f: &str) -> Option<i64> {
        let l = self.lines.iter().find(|l| tight(l).starts_with(&format!("{f}(")))?;
        let (h, r) = l.split_once('=')?;
        let v = tight(h).strip_prefix(&format!("{f}("))?.strip_suffix(')')?.to_string();
        self.note(f);
        let r = tight(bare(r));
        if r == v {
            return Some(1);
        }
        let e = r.strip_prefix(&format!("{v}^"))?;
        self.number(bare(e)).filter(|n| n.fract() == 0.0).map(|n| n as i64)
    }
}

/// 図形の書き方だけで、数や集合の計算でなく図形の話と分かるか
pub(crate) fn drawn(t: &str) -> bool {
    let t = tight(t);
    let power = |c: char| t.match_indices(c).any(|(k, _)| t[k + 1..].starts_with('^') && !t[..k].ends_with(|p: char| p.is_alphanumeric() || p == '_'));
    power('S') || power('T') || power('D') || t.contains(['∨', '⊔', '⨿', '⋕', '∼']) || t.contains("{Sigma}") || t.contains("∪_") || t.contains("P^(") || t.contains("SO(") || t.contains("SU(") || t.contains("L(")
}

/// 右辺が図形で、まだほかの機能が読まない形か（`X=S^1∨S^1`・`X=ΣS^1`・`X=S^2∖{p,q}`）
pub(crate) fn ours(t: &str) -> bool {
    let t = tight(t);
    // 数の 0 だけを除いた ℝⁿ（点の組 (0,0) を除いたものは、今までの道が描く）
    if t.starts_with("ℝ^(") && (t.ends_with(")∖⦃0⦄") || t.ends_with(")∖@fracpart(0)")) || t.starts_with("CS^") || t.starts_with("C(S^") || t.contains("S^(") && t.contains("/(") && !t.contains('∼') {
        return true;
    }
    t.contains(['∨', '⊔', '⨿', '⋕']) || t.contains("{Sigma}") || t.contains("∪_") || t.starts_with("T^") || t.starts_with("L(") || t.contains("S^(") && (t.contains('∖') || t.contains("∼-") && t.contains('×')) || t.starts_with("D^") && t.contains('/') && !t.contains('∂')
}

pub(crate) fn shown(t: &str) -> String {
    show(t)
}

/// 括弧の外の関係の字 1 つで分けた両辺
pub(crate) fn sides(t: &str) -> Option<(&str, char, &str)> {
    let signs = ['≅', '≇', '≃', '≄', '=', '≠'];
    let [l, r] = split(t, |c| signs.contains(&c))[..] else { return None };
    let c = t[l.len()..].trim_start().chars().next()?;
    (signs.contains(&c) && !l.is_empty() && !r.is_empty()).then_some((l, c, r))
}
