//! 点の引数（文書 29 の GA2）と、空けた引数 `d(·,c)`（GA4）: 点の式を成分ごとの数の式に開く・点を元に書く集合 `⦃p∣d(p,c)<r⦄` の
//! p を座標の組に開く

use std::collections::BTreeSet;

use super::body::{fresh, put, written, Put, Scan};
use super::{kinds, Template, World, MARK};
use crate::functions::Func;
use crate::parser::Tok;

/// 点を元に書く集合があるかもしれない行か（一般の定義が 1 つも無いときの、早い見分け）
pub(super) fn maybe(line: &str) -> bool {
    line.match_indices('⦃').any(|(at, _)| {
        let mut cs = line[at + '⦃'.len_utf8()..].chars().filter(|c| !c.is_whitespace());
        matches!((cs.next(), cs.next()), (Some(p), Some('∣')) if p.is_alphabetic() && !"xyzwt".contains(p)) && (line.contains("abs") || line.contains('_'))
    })
}

impl Scan {
    /// 全体が組 `(a,b)`・`(a,b,c,d)` なら、その成分の文
    pub(super) fn tuple(&self) -> Option<Vec<String>> {
        let last = self.len_tokens().checked_sub(1)?;
        if self.tok(0) != Some(&Tok::LParen) || self.close(0) != Some(last) || self.tok(last) != Some(&Tok::RParen) {
            return None;
        }
        let parts = self.arguments(0, last);
        (parts.len() > 1).then_some(parts)
    }
}

impl World<'_> {
    /// 関数 `name` の `j` 番目の引数が、本体から $n$ 成分の点と分かるときの、零ベクトル $(0,\ldots,0)$（$f(0)$ の 0）。
    /// 番号が $1\le i\le n$ の束縛の文字・数の番号・書いた範囲 $x\in\{0,1\}^n$ だけから決める。ほかの使い方が 1 つでもあれば None
    pub(super) fn zero_point(&self, name: &str, j: usize) -> Option<String> {
        self.point_size(name, j).map(|n| format!("({})", vec!["0"; n].join(",")))
    }

    /// [`World::zero_point`] の、成分の数
    pub(super) fn point_size(&self, name: &str, j: usize) -> Option<usize> {
        const MOST: usize = 4096;
        let t = self.templates.get(name)?;
        let (body, p) = (&t.body, t.params.get(j)?);
        let whole = |text: &str| {
            let e = crate::parser::parse_with(text, &[]).ok()?;
            let k = crate::exact::num::as_int(&crate::belongs::exact_rational(&e, self.params)?)?;
            usize::try_from(i64::try_from(&k).ok()?).ok()
        };
        // 束縛の文字 `v` の、番号の上の端（`@sum(i,1,n)`・`@max(i∈ℤ∩[1,n])`）
        let top = |v: &str, at: usize| {
            (0..at).rev().find_map(|q| {
                let Some(Tok::Op(o)) = body.tok(q) else { return None };
                let end = matches!(o.as_str(), "sum" | "prod" | "max" | "min" | "sup" | "inf").then(|| body.close(q + 1)).flatten().filter(|e| *e < at)?;
                let args = body.arguments(q + 1, end);
                let head = args.first()?.trim();
                if head == v && args.len() == 3 {
                    return Some(args[2].clone());
                }
                let range = body.chars(body.end(q + 1), body.start(end));
                let (h, set) = range.split_once('∈')?;
                let inside = set.trim().strip_prefix("ℤ∩[")?.strip_suffix(']')?;
                (h.trim() == v).then(|| inside.rsplit_once(',').map(|r| r.1.to_string())).flatten()
            })
        };
        let mut size = 0;
        let mut stated = None;
        for k in body.uses(p) {
            if body.tok(k + 1) == Some(&Tok::Sym('∈')) {
                // x∈S^(n)
                let after = match body.tok(k + 2) {
                    Some(Tok::Sym('⦃')) => body.close(k + 2)? + 1,
                    Some(Tok::Sym('ℝ' | 'ℤ' | 'ℕ' | 'ℚ')) => k + 3,
                    _ => return None,
                };
                if body.tok(after) != Some(&Tok::Caret) || body.tok(after + 1) != Some(&Tok::LParen) {
                    return None;
                }
                stated = Some(whole(&body.chars(body.end(after + 1), body.start(body.close(after + 1)?)))?);
                continue;
            }
            if body.tok(k + 1) != Some(&Tok::Sub) || body.tok(k + 2) != Some(&Tok::LParen) {
                return None;
            }
            let index = body.chars(body.end(k + 2), body.start(body.close(k + 2)?));
            let index = index.trim();
            size = size.max(match index.parse::<usize>() {
                Ok(n) => n,
                Err(_) => whole(&top(index, k)?)?,
            });
        }
        let size = size.max(body.components(p).unwrap_or(0));
        let n = stated.filter(|n| *n >= size).unwrap_or(size);
        (2..=MOST).contains(&n).then_some(n)
    }

    /// 点の式の、成分ごとの数の式。点でなければ None
    pub(super) fn point(&mut self, text: &str, locals: &[String]) -> Result<Option<Vec<String>>, String> {
        let Some(s) = Scan::new(text) else { return Ok(None) };
        let Some(last) = s.len_tokens().checked_sub(1) else { return Ok(None) };
        // 大きさを書かないベクトル e_1・𝟏 は、同じ式のほかの点の大きさか、n の値で
        let opened = self.sized(&s, locals);
        if let Some(t) = opened {
            return self.point(&t, locals);
        }
        if let Some(parts) = s.tuple() {
            for p in &parts {
                if self.point(p, locals)?.is_some() {
                    return Ok(None);
                }
            }
            return Ok(Some(parts));
        }
        // 縦に並べたベクトル ⟦3;4⟧
        if s.tok(0) == Some(&Tok::LMat) && s.close(0) == Some(last) {
            let cuts: Vec<usize> = (1..last).filter(|&k| s.tok(k) == Some(&Tok::Semi) && s.around(k).len() == 1).collect();
            if cuts.is_empty() || (1..last).any(|k| s.tok(k) == Some(&Tok::Comma) && s.around(k).len() == 1) {
                return Ok(None);
            }
            let ends: Vec<usize> = cuts.iter().copied().chain([last]).collect();
            let mut from = s.end(0);
            return Ok(Some(ends.into_iter().map(|k| { let t = s.chars(from, s.start(k)).trim().to_string(); from = s.end(k); t }).collect()));
        }
        // 縦に書いた組 (1,2,3,4)^(T): 成分は同じ
        if last > 3 && s.tok(last - 3) == Some(&Tok::Caret) && s.tok(last - 2) == Some(&Tok::LParen) && matches!(s.tok(last - 1), Some(Tok::Var(t)) if t == "T") && s.close(last - 2) == Some(last) {
            return self.point(&s.until(last - 3), locals);
        }
        if s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Cross | Tok::Caret | Tok::Sym(_) | Tok::LBracket | Tok::LMat | Tok::Sub)) && !self.atom(&s, 0, last) {
            return Ok(None);
        }
        // 和と差: 項が全部、同じ成分の数の点
        let mut cuts = Vec::new();
        let mut from = 0;
        while let Some(k) = (from..=last).find(|&k| matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) && s.around(k).is_empty()) {
            cuts.push(k);
            from = k + 1;
        }
        if !cuts.is_empty() {
            let mut out: Vec<String> = Vec::new();
            let mut starts = vec![0];
            starts.extend(&cuts);
            for (j, &a) in starts.iter().enumerate() {
                let b = starts.get(j + 1).copied().unwrap_or(last + 1);
                if a == b {
                    continue;
                }
                let sign = match s.tok(a) {
                    Some(Tok::Minus) => "-",
                    _ => "+",
                };
                let term = s.chars(if cuts.contains(&a) { s.end(a) } else { 0 }, if b > last { s.len() } else { s.start(b) });
                let Some(parts) = self.point(&term, locals)? else { return Ok(None) };
                if out.is_empty() {
                    out = parts.iter().map(|p| if sign == "-" { format!("-({p})") } else { format!("({p})") }).collect();
                } else if out.len() == parts.len() {
                    out.iter_mut().zip(&parts).for_each(|(o, p)| o.push_str(&format!("{sign}({p})")));
                } else {
                    return Ok(None);
                }
            }
            return Ok(Some(out));
        }
        // 数の倍 `2A`・`tA`・`A/2`: 点の因子が 1 つだけ
        let mut found: Option<(usize, usize, Vec<String>)> = None;
        let mut k = 0;
        while k <= last {
            // 成分ごとの床・天井・四捨五入 ⌊p⌋
            if let (Some(Tok::Func(f @ (Func::Floor | Func::Ceil | Func::Round))), Some(Tok::LParen), Some(end)) = (s.tok(k), s.tok(k + 1), s.close(k + 1)) {
                if let Some(parts) = self.point(&s.chars(s.end(k + 1), s.start(end)), locals)? {
                    if found.is_some() {
                        return Ok(None);
                    }
                    let name = match f {
                        Func::Floor => "floor",
                        Func::Ceil => "ceil",
                        _ => "round",
                    };
                    found = Some((k, end, parts.iter().map(|p| format!("{name}({p})")).collect()));
                }
                k = end + 1;
                continue;
            }
            let end = if matches!(s.tok(k), Some(Tok::LParen)) {
                s.close(k)
            // `t(0,1)` は、t が関数でなければ数の倍
            } else if matches!(s.tok(k), Some(Tok::Var(f)) if !locals.contains(f) && !self.params.contains_key(f)) && matches!(s.tok(k + 1), Some(Tok::LParen)) {
                s.close(k + 1)
            } else {
                Some(k)
            };
            let Some(end) = end else { return Ok(None) };
            if let Some(parts) = self.factor(&s, k, end, locals)? {
                if found.is_some() || k > 0 && matches!(s.tok(k - 1), Some(Tok::Func(_) | Tok::Op(_) | Tok::Slash)) {
                    return Ok(None);
                }
                found = Some((k, end, parts));
            }
            k = end + 1;
        }
        let Some((a, b, parts)) = found else { return Ok(None) };
        let before = s.until(a);
        let before = before.trim_end_matches(['*', '·', ' ']);
        let after = s.from(b + 1);
        let times = if before.is_empty() { "" } else { "*" };
        Ok(Some(if before.is_empty() && after.is_empty() { parts } else { parts.iter().map(|p| format!("{before}{times}({p}){after}")).collect() }))
    }

    /// 標準の基底 $e_1$ と、成分が全部 1 の $\mathbf 1_4$（`{one4}`）を、成分を書いた組に。大きさは、$\mathbf 1_4$ の 4・同じ式の点の成分の数・
    /// 文字 n の値の順に決める。どれも無いか、番号が大きさを超えれば None（今までの道へ）
    pub(super) fn sized(&self, s: &Scan, locals: &[String]) -> Option<String> {
        let free = |v: &String| !locals.contains(v) && !self.params.contains_key(v) && !self.defined.contains(v);
        let word = |k: usize| match s.tok(k) {
            Some(Tok::Var(v)) if free(v) && s.tok(k + 1) != Some(&Tok::LParen) => {
                // 字句では e_1 は `e1`
                let unit = v.strip_prefix('e').and_then(|j| j.parse::<usize>().ok()).filter(|j| *j > 0);
                unit.map(Ok).or_else(|| v.strip_prefix("one")?.parse::<usize>().ok().filter(|n| *n > 0).map(Err))
            }
            _ => None,
        };
        let words: Vec<(usize, Result<usize, usize>)> = (0..s.len_tokens()).filter_map(|k| word(k).map(|w| (k, w))).collect();
        if words.is_empty() {
            return None;
        }
        let beside = (0..s.len_tokens()).find_map(|k| match s.tok(k) {
            Some(Tok::LParen) if k == 0 || !matches!(s.tok(k - 1), Some(Tok::Var(f)) if self.functions.contains(f) || self.templates.contains_key(f)) && !matches!(s.tok(k - 1), Some(Tok::Func(_) | Tok::Op(_) | Tok::Caret)) => {
                Some(s.arguments(k, s.close(k)?).len()).filter(|n| *n > 1)
            }
            Some(Tok::Var(v)) => self.points.get(v).copied(),
            _ => None,
        });
        let own = words.iter().find_map(|w| w.1.err());
        let value = || self.params.get("n").filter(|c| c.im == 0.0 && c.re.fract() == 0.0 && (1.0..=4096.0).contains(&c.re)).map(|c| c.re as usize);
        let n = own.or(beside).or_else(value).filter(|n| *n > 1 && words.iter().all(|w| w.1.is_err() || w.1.is_ok_and(|j| j <= *n)))?;
        let (mut out, mut from) = (String::new(), 0);
        for (k, w) in words {
            out.push_str(&s.chars(from, s.start(k)));
            let parts: Vec<&str> = (1..=n).map(|j| if w.is_err() || w == Ok(j) { "1" } else { "0" }).collect();
            out.push_str(&format!("({})", parts.join(",")));
            from = s.end(k);
        }
        out.push_str(&s.chars(from, s.len()));
        Some(out)
    }

    /// 全体が、添字の付いた点の名前か値が点の呼び出し 1 つか
    fn atom(&self, s: &Scan, a: usize, b: usize) -> bool {
        matches!(s.tok(a), Some(Tok::Var(v)) if self.points.contains_key(v) && a == b || self.tuples.contains_key(v) && s.tok(a + 1) == Some(&Tok::LParen) && s.close(a + 1) == Some(b))
    }

    /// 因子 1 つ（点の名前・括弧・値が点の呼び出し）の成分
    fn factor(&mut self, s: &Scan, a: usize, b: usize, locals: &[String]) -> Result<Option<Vec<String>>, String> {
        match s.tok(a) {
            Some(Tok::LParen) => {
                let inner = s.chars(s.end(a), s.start(b));
                let count = s.arguments(a, b).len();
                if count > 1 { self.point(&format!("({inner})"), locals) } else { self.point(&inner, locals) }
            }
            Some(Tok::Var(v)) if a == b && !locals.contains(v) => Ok(self.points.get(v).map(|n| (1..=*n).map(|j| format!("{{{v}}}_({j})")).collect())),
            Some(Tok::Var(v)) if a < b && !locals.contains(v) => {
                let Some((params, parts)) = self.tuples.get(v).cloned() else { return Ok(None) };
                let args = s.arguments(a + 1, b);
                if args.len() != params.len() {
                    return Ok(None);
                }
                let list: Vec<String> = params.iter().map(|p| written(p)).collect();
                let mut out = Vec::new();
                for (j, p) in parts.iter().enumerate() {
                    let mut used = vec![v.clone()];
                    let right = self.text(p, &params, &mut used)?;
                    let key = format!("{}{MARK}{}{MARK}", v.trim_end_matches(MARK), j + 1);
                    let name = self.hide(key.clone(), &list.join(","), &right, true);
                    self.made.get_mut(&key).expect("今入れた").origins = used;
                    out.push(format!("{name}({})", args.join(",")));
                }
                Ok(Some(out))
            }
            _ => Ok(None),
        }
    }

    /// 文の中の ∀・∃ が動かす点と、成分の数。範囲が $A\times B$（ℝ² もこの形で届く）か、使われ方から点と分かるもの
    pub(super) fn moving_points(&mut self, s: &Scan, locals: &[String]) -> Result<Vec<(String, usize)>, String> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for k in 0..s.len_tokens() {
            let quantifier = matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists" | "unique")) && s.tok(k + 1) == Some(&Tok::LParen);
            let (true, Some(Tok::Var(p)), Some(Tok::Sym('∈')), Some(end)) = (quantifier, s.tok(k + 2), s.tok(k + 3), s.close(k + 1)) else { continue };
            if locals.contains(p) || out.iter().any(|o| o.0 == *p) {
                continue;
            }
            let level = s.around(k + 2);
            let parts = 1 + (k + 4..end).filter(|&j| s.tok(j) == Some(&Tok::Cross) && s.around(j) == level).count();
            let n = if parts > 1 { Some(parts) } else { self.dimension(s, p, k + 1, s.len_tokens(), locals)? };
            if let Some(n) = n.filter(|n| (2..=3).contains(n)) {
                out.push((p.clone(), n));
            }
        }
        Ok(out)
    }

    /// 点を元に書く集合 `⦃p∣…⦄` の p が、点の要る所に使われていれば、座標の組に開く。変わらなければ None
    pub(super) fn open_builders(&mut self, text: &str, locals: &[String]) -> Result<Option<String>, String> {
        if !text.contains('⦃') {
            return Ok(None);
        }
        let mut now: Option<String> = None;
        let mut from = 0;
        loop {
            let Some(s) = Scan::new(now.as_deref().unwrap_or(text)) else { return Ok(now) };
            let Some(k) = (from..s.len_tokens()).find(|&k| s.tok(k) == Some(&Tok::Sym('⦃'))) else { return Ok(now) };
            from = k + 1;
            let (Some(Tok::Var(p)), Some(Tok::Sym('∣' | '∈')), Some(end)) = (s.tok(k + 1), s.tok(k + 2), s.close(k)) else { continue };
            // v∈⦃0,1⦄^(3) の v は、値の論理の書き直し（`value_logic/vectors.rs`）が基本ベクトル e_1 と一緒に開く（文書 32）。
            // 先に (x,y,z) に開くと、f(v⊕e_1) の e_1 が決めていない名前として残る。点を取る定義 d(v,c) を使う集合は、今までどおりここで
            let listed = (k + 1..end).any(|j| s.tok(j) == Some(&Tok::Var(p.clone())) && s.tok(j + 1) == Some(&Tok::Sym('∈')) && s.tok(j + 2) == Some(&Tok::Sym('⦃')) && s.close(j + 2).is_some_and(|c| s.tok(c + 1) == Some(&Tok::Caret)));
            if listed && !(k + 1..end).any(|j| matches!(s.tok(j), Some(Tok::Var(n)) if self.templates.contains_key(n))) {
                continue;
            }
            let Some(n) = self.dimension(&s, p, k + 2, end, locals)? else { continue };
            let global = |n: &str| self.params.contains_key(n) || self.defined.contains(n);
            let mut busy: BTreeSet<String> = s.names().into_iter().chain(locals.iter().cloned()).collect();
            let axes = ["x", "y", "z"].map(String::from);
            // 数と分かるときは、数直線の x に（座標でない 1 文字は、平面の点とも読めるため）
            let letters: Vec<String> = if axes.get(..n).is_some_and(|own| own.iter().all(|a| !busy.contains(a))) { axes[..n].to_vec() } else { (0..n).map(|_| fresh(&mut busy, &global)).collect() };
            let new = if n == 1 { Put::One(letters[0].clone()) } else { Put::Parts(letters) };
            now = Some(put(&s, k + 1..end, std::slice::from_ref(p), &[new], &[]));
        }
    }

    /// 字句 `a`〜`b` の中の使われ方から分かる、点 `p` の成分の数（数と分かれば 1、分からなければ None）
    fn dimension(&mut self, s: &Scan, p: &str, a: usize, b: usize, locals: &[String]) -> Result<Option<usize>, String> {
        let mut found: Option<usize> = s.components(p).map(|n| n.max(2));
        let inside_made = self.depth > 0;
        let known = |t: &str| inside_made || Scan::new(t).is_some_and(|s| !s.names().iter().any(|n| locals.contains(n)));
        let mut number = false;
        let uses: Vec<usize> = s.uses(p).filter(|k| (a..b).contains(k)).collect();
        for k in uses {
            // p∈ℝ^(2)
            if let (Some(Tok::Sym('∈')), Some(Tok::Sym('ℝ')), Some(Tok::Caret)) = (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) {
                if let Some(Tok::Num(n)) = s.tok(k + 5).filter(|_| s.tok(k + 4) == Some(&Tok::LParen)).or(s.tok(k + 4)) {
                    found = found.max(Some(*n as usize).filter(|n| (2..=3).contains(n)));
                }
            }
            // p∈[-1,1]×[0,2]（ℝ² もこの形で届く）
            if s.tok(k + 1) == Some(&Tok::Sym('∈')) {
                let deep = s.around(k);
                let parts = 1 + (k + 2..b).take_while(|&j| s.around(j).len() > deep.len() || !matches!(s.tok(j), Some(Tok::Sym('∧' | '∨') | Tok::RParen))).filter(|&j| s.tok(j) == Some(&Tok::Cross) && s.around(j) == deep).count();
                found = found.max(Some(parts).filter(|n| (2..=3).contains(n)));
            }
            for open in s.around(k).into_iter().filter(|o| *o > a) {
                let Some(close) = s.close(open) else { continue };
                let inside = s.arguments(open, close);
                let mut others: Vec<String> = Vec::new();
                if s.norm(open) {
                    // |p-c| の、p を含まない項
                    let Some(inner) = Scan::new(&s.chars(s.end(open), s.start(close))) else { continue };
                    let cut: Vec<usize> = (0..inner.len_tokens()).filter(|&j| matches!(inner.tok(j), Some(Tok::Plus | Tok::Minus | Tok::Comma)) && inner.around(j).is_empty()).collect();
                    let mut from = 0;
                    for j in cut.iter().copied().chain([inner.len_tokens()]) {
                        others.push(inner.chars(from, if j < inner.len_tokens() { inner.start(j) } else { inner.len() }));
                        from = if j < inner.len_tokens() { inner.end(j) } else { from };
                    }
                } else if let Some(Tok::Var(g)) = open.checked_sub(1).and_then(|j| s.tok(j)) {
                    if inside.len() == 1 && inside[0].trim() == p {
                        // 2 変数の関数 f(p)
                        found = found.max(self.arity.get(g).copied().filter(|n| (2..=3).contains(n)));
                    }
                    if let Some(t) = self.templates.get(g) {
                        let slots: Vec<usize> = (0..inside.len()).filter(|&j| takes_point(t, j)).collect();
                        if let Some(j) = slots.iter().find(|&&j| inside[j].trim() == p) {
                            found = found.max(t.body.components(&t.params[*j]).map(|n| n.max(2)));
                            others.extend(slots.iter().map(|&j| inside[j].clone()));
                            number |= slots.iter().any(|&j| inside[j].trim() != p && known(&inside[j]));
                        }
                    }
                }
                for o in others.iter().filter(|o| !Scan::new(o).is_some_and(|s| s.uses(p).next().is_some())) {
                    found = found.max(self.point(o, locals)?.map(|p| p.len()));
                }
            }
        }
        Ok(found.or(number.then_some(1)))
    }

    /// 引数を空けた呼び出し `d(·,c)`・`h(·,2)`（空けた所は `*`）: 空けた引数の関数の名前に
    pub(super) fn placeholders(&mut self, scan: &Scan, at: usize, locals: &[String], used: &mut Vec<String>) -> Result<Option<(String, usize, bool)>, String> {
        let Some(Tok::Var(name)) = scan.tok(at) else { return Ok(None) };
        let Some(end) = scan.close(at + 1) else { return Ok(None) };
        if !(at + 2..end).any(|k| scan.tok(k) == Some(&Tok::Star)) {
            return Ok(None);
        }
        let mut args = scan.arguments(at + 1, end);
        let empty = |a: &String| matches!(a.trim(), "*" | "·");
        if !args.iter().any(empty) || !(self.functions.contains(name) || self.templates.contains_key(name)) {
            return Ok(None);
        }
        let mut busy: BTreeSet<String> = scan.names().into_iter().chain(locals.iter().cloned()).collect();
        // 空けた所が点なら、ほかの点の引数と同じ成分の数
        let mut wide = 1;
        let slots: Vec<bool> = (0..args.len()).map(|j| self.templates.get(name).is_some_and(|t| takes_point(t, j))).collect();
        for (a, _) in args.clone().iter().zip(&slots).filter(|(a, s)| **s && !empty(a)) {
            wide = wide.max(self.point(a, locals)?.map_or(1, |p| p.len()));
        }
        let global = |n: &str| self.params.contains_key(n) || self.defined.contains(n);
        let mut params: Vec<String> = Vec::new();
        for (a, s) in args.iter_mut().zip(&slots).filter(|(a, _)| empty(a)) {
            let own: Vec<String> = (0..if *s { wide } else { 1 }).map(|_| fresh(&mut busy, &global)).collect();
            *a = if own.len() == 1 { own[0].clone() } else { format!("({})", own.join(",")) };
            params.extend(own);
        }
        let right = self.text(&format!("{}({})", written(name), args.join(",")), locals, used)?;
        let f = kinds::lambda(self, &params, &right, locals)?;
        Ok(Some((f.text, end, false)))
    }
}

/// `t` の `j` 番目の引数が、点を受け取るか
pub(super) fn takes_point(t: &Template, j: usize) -> bool {
    t.slots.get(j).is_some_and(|s| kinds::KINDS.iter().zip(s).any(|(k, b)| *b && k.label == kinds::POINT))
}
