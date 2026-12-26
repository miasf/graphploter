//! 文に名前を付ける定義（文書 31 の LF4）: `Cont(f,a):⇔∀ε>0 ∃δ>0 ∀x (…)`・`P:⇔…`。使う所 `Cont(g,1)∧¬Cont(h,1)` へ、
//! 引数を入れた文をそのまま（括弧で囲って）展開する。中の文字のぶつかりの付け替えと引数の種類は、ほかの一般の定義と同じ表
//! （[`super::kinds`]・[`super::body`]）。連続・単射・開集合などを、ここは知らない

use super::body::{fill, Scan};
use super::kinds::{interval, Taken, KINDS};
use super::{Slot, Template, World, DEPTH};
use crate::parser::{Rel, Tok};

/// 定義の記号
pub(super) const SIGN: &str = ":⇔";
/// 読めない定義の行の誤り
pub(super) const SHAPE: &str = "文の定義は P(x) :⇔ … の形で書いてください（左は名前と、文字だけの引数。もう別の意味のある名前は使えません）";

/// 定義の行を、頭と本体に分ける。コロンの無い `P(x)⇔…` は、左が `名前(文字, …)` のときだけ（2 つ目が偽）
pub(super) fn split(line: &str) -> Option<(&str, &str, bool)> {
    if let Some((h, b)) = line.split_once(SIGN) {
        return Some((h.trim(), b.trim(), true));
    }
    let (h, b) = line.split_once('⇔')?;
    (h.trim_end().ends_with(')') && !h.contains(['@', '⦃', '=', '<', '>', '∧', '∨', '¬', '⇒', '∈'])).then(|| (h.trim(), b.trim(), false))
}

/// 英字の並びの名前 `Cont(f,1)`（画面が立体の字をそのまま送る）を、1 つの名前 `{Cont}(f,1)` に
pub(super) fn braced(text: &str, names: &[String]) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    let mut depth = 0;
    while k < cs.len() {
        depth += i32::from(cs[k] == '{') - i32::from(cs[k] == '}');
        let start = cs[k].is_alphabetic() && (k == 0 || !cs[k - 1].is_alphabetic() && cs[k - 1] != '@');
        if depth > 0 || !start {
            out.push(cs[k]);
            k += 1;
            continue;
        }
        let end = (k..cs.len()).find(|&j| !cs[j].is_alphabetic()).unwrap_or(cs.len());
        let word: String = cs[k..end].iter().collect();
        out.push_str(&if names.contains(&word) { format!("{{{word}}}") } else { word });
        k = end;
    }
    out
}

/// 頭の名前（英字の並びならそのまま。`{Cont}`・`Cont`・`P`・`P_1`）
pub(super) fn head_name(head: &str) -> Option<String> {
    let h = head.split('(').next()?.trim().trim_matches(['{', '}']);
    (!h.is_empty() && h.chars().all(|c| c.is_alphanumeric() || c == '_') && h.starts_with(char::is_alphabetic)).then(|| h.replace('_', ""))
}

impl World<'_> {
    /// 文の定義 `at` の呼び出し（引数の無い定義は名前だけ）。返すのは、展開した文と終わりの字句
    pub(super) fn state(&mut self, scan: &Scan, at: usize, locals: &[String], used: &mut Vec<String>) -> Result<Option<(String, usize)>, String> {
        let Some(Tok::Var(name)) = scan.tok(at) else { return Ok(None) };
        let count = self.templates[name].params.len();
        let (mut end, mut args) = (at, Vec::new());
        while args.len() < count && scan.tok(end + 1) == Some(&Tok::LParen) {
            let Some(close) = scan.close(end + 1) else { return Ok(None) };
            args.extend(scan.arguments(end + 1, close));
            end = close;
        }
        if args.len() != count {
            return Err(format!("{name} の引数は {count} 個です（{} 個あります）", args.len()));
        }
        if self.depth >= DEPTH {
            return Err(format!("文 {name} の定義が、自分自身を使っています"));
        }
        if !used.contains(name) {
            used.push(name.clone());
        }
        let mut args: Vec<String> = args.iter().map(|a| self.text(a, locals, used)).collect::<Result<_, _>>()?;
        // 関数・数列の所に渡した式 `x^2`・`1/n` は、`x↦x^2`・`n↦1/n` と同じ
        let mut outer: Vec<String> = scan.bound_at(at).into_iter().collect();
        outer.extend(locals.iter().cloned());
        for (j, a) in args.iter_mut().enumerate() {
            if let Some(f) = self.as_function(name, j, a, &outer)? {
                *a = f;
            }
        }
        // 名前の無い関数 `x↦ax` は、使う所 `f(b)` へ値を入れる（a がこの場所だけの文字でもよいように）
        let t = &self.templates[name];
        let (params, mut body) = (t.params.clone(), t.body.from(0));
        let lambdas: Vec<Option<(Vec<String>, String)>> = args.iter().map(|a| arrow(a)).collect();
        for (p, l) in params.iter().zip(&lambdas) {
            if let Some((ps, right)) = l {
                body = self.applied(&body, p, ps, right)?;
            }
        }
        let Some(body) = Scan::new(&body) else { return Err(format!("文 {name} の定義を読めません")) };
        let mut taken: Vec<Taken> = Vec::new();
        for (j, a) in args.iter().enumerate() {
            if lambdas[j].is_some() && body.uses(&params[j]).next().is_none() {
                taken.push(Taken::default());
                continue;
            }
            taken.push(match self.slot(name, j, a, locals)? {
                Slot::Number(a) => Taken::inline(self, &a, locals),
                Slot::Taken(t) => {
                    for n in t.names.iter().filter(|n| self.defined.contains(*n)) {
                        if !used.contains(n) {
                            used.push(n.clone());
                        }
                    }
                    t
                }
            });
        }
        let global = |n: &str| self.params.contains_key(n) || self.defined.contains(n);
        let refs: Vec<Option<&Taken>> = taken.iter().map(Some).collect();
        // 点は成分の文字を残すので、2 回目でその数を入れる
        let numbers: Vec<Taken> = taken.iter().flat_map(|t| &t.numbers).map(|n| Taken::inline(self, n, locals)).collect();
        // 1 回目に付け替える文字は、2 回目に入れる数の文字とも、ぶつからないように
        let around: Vec<String> = numbers.iter().flat_map(|n| n.names.clone()).collect();
        let mut filled = fill(&body, &params, &refs, &around, &global);
        filled.params.truncate(numbers.len());
        if !numbers.is_empty() {
            let Some(scan) = Scan::new(&filled.text) else { return Err(format!("文 {name} の定義を読めません")) };
            filled = fill(&scan, &filled.params, &numbers.iter().map(Some).collect::<Vec<_>>(), &[], &global);
        }
        self.depth += 1;
        let text = self.text(&filled.text, locals, used);
        self.depth -= 1;
        Ok(Some((text?, end)))
    }

    /// 引数 `j` が関数か数列として使われていて、渡したものが数の式なら、名前の無い関数 `x↦…`・`(x,y)↦…`・`n↦…` の文。
    /// `outer` は、呼び出しの外の ∀・∃ などの文字（この場所では決まった数）
    fn as_function(&self, name: &str, j: usize, arg: &str, outer: &[String]) -> Result<Option<String>, String> {
        let t = &self.templates[name];
        let Some(kind) = KINDS.iter().zip(&t.slots[j]).filter(|(_, used)| **used).map(|(k, _)| k).find(|k| !k.letters().is_empty()) else { return Ok(None) };
        let Some(scan) = Scan::new(arg) else { return Ok(None) };
        // 関数の名前・関数の式・集合・点・行列は、種類の表が受ける
        let made = |t: &Tok| matches!(t, Tok::Sym('↦' | '⦃' | '∪' | '∩' | '∖' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℚ') | Tok::LMat | Tok::Rel(_) | Tok::Compose | Tok::Prime);
        let named = |n: &String| !outer.contains(n) && (self.functions.contains(n) || self.sequences.contains(n) || self.sets.contains(n) || self.points.contains_key(n));
        let single = match scan.tok(0) {
            Some(Tok::Var(n)) => named(n),
            Some(Tok::Func(_) | Tok::Recip(..)) => true,
            _ => false,
        } && scan.len_tokens() == 1;
        if single || scan.len_tokens() == 0 || scan.outside(made) || interval(&scan).is_some() || scan.uncalled(&self.functions) || self.is_set(&scan, outer) {
            return Ok(None);
        }
        let count = self.arity_of(name, j, 0).unwrap_or(1);
        let free: Vec<String> = self.local_letters(&scan).into_iter().filter(|n| !outer.contains(n)).collect();
        let row = kind.label == "数列";
        let letters: Vec<String> = if count == 1 {
            // 使っている文字 1 つ（無ければおすすめの文字の、定数の関数）
            let usual = kind.letters();
            vec![free.iter().find(|n| usual.contains(&n.as_str())).map_or(usual[0], |n| n.as_str()).to_string()]
        } else {
            ["x", "y", "z"].iter().take(count).map(|l| l.to_string()).collect()
        };
        // 数にも読める `a(x+1)` は、関数の文字の式を渡したときだけ。`p(k)` のように文字か数だけを括弧に入れていれば、かけ算ではない
        let uses = free.iter().any(|n| letters.contains(n));
        if letters.len() != count || !(uses || (t.firm[j] || applied_to_letters(&t.body, &t.params[j])) && !row) {
            return Ok(None);
        }
        let shown = arg.trim();
        if let Some(n) = free.iter().find(|n| !letters.contains(n)) {
            return Err(format!("関数の式 {shown} の {n} が決まっていません（{name} の {} には、{} の式を渡してください）", t.params[j], letters.join(", ")));
        }
        if let Some(n) = scan.names().iter().find(|n| outer.contains(n) && letters.contains(n)) {
            return Err(format!("関数の式 {shown} の {n} は、外の ∀・∃ の {n} です。関数を渡すときは {n}↦{shown} と書いてください"));
        }
        Ok(Some(if count == 1 { format!("{}↦{shown}", letters[0]) } else { format!("({})↦{shown}", letters.join(",")) }))
    }

    /// 本体が、引数 `j` の関数を何個の引数で呼んでいるか（別の文の定義に渡すだけなら、その先で）
    fn arity_of(&self, name: &str, j: usize, depth: usize) -> Option<usize> {
        let t = self.templates.get(name)?;
        let (body, p) = (&t.body, t.params.get(j)?);
        let count = |k: usize| Some(body.arguments(k + 1, body.close(k + 1)?).len());
        let called = body.uses(p).filter(|&k| body.tok(k + 1) == Some(&Tok::LParen)).find_map(count);
        called.or_else(|| {
            (0..body.len_tokens()).filter(|_| depth < DEPTH).find_map(|k| {
                let Some(Tok::Var(g)) = body.tok(k) else { return None };
                if g == name || !self.templates.contains_key(g) || body.tok(k + 1) != Some(&Tok::LParen) {
                    return None;
                }
                let args = body.arguments(k + 1, body.close(k + 1)?);
                let i = args.iter().position(|a| a.trim().trim_matches(['{', '}']) == p)?;
                self.arity_of(g, i, depth + 1)
            })
        })
    }

    /// 本体の中の `f(b, …)` を、`(right の引数に b, … を入れた式)` に
    fn applied(&self, body: &str, f: &str, params: &[String], right: &str) -> Result<String, String> {
        let Some(scan) = Scan::new(body) else { return Ok(body.into()) };
        let Some(r) = Scan::new(right) else { return Err(format!("{right} を読めません")) };
        let global = |n: &str| self.params.contains_key(n) || self.defined.contains(n);
        // 本体の束縛の文字が、右辺のほかの文字とぶつかれば、先に本体の側を付け替える
        let outer: Vec<String> = r.names().into_iter().filter(|n| !params.contains(n)).collect();
        if scan.bound(&global).iter().any(|b| outer.contains(b)) {
            let text = fill(&scan, &[], &[], &outer, &global).text;
            if text != body {
                return self.applied(&text, f, params, right);
            }
        }
        let mut out = String::new();
        let (mut done, mut k) = (0, 0);
        while k < scan.len_tokens() {
            let call = matches!(scan.tok(k), Some(Tok::Var(v)) if v == f) && scan.tok(k + 1) == Some(&Tok::LParen);
            let Some(end) = call.then(|| scan.close(k + 1)).flatten() else {
                k += 1;
                continue;
            };
            let args = scan.arguments(k + 1, end);
            if args.len() != params.len() {
                return Err(format!("{f} に渡した関数の引数は {} 個です（{} 個で使っています）", params.len(), args.len()));
            }
            let args: Vec<Taken> = args.iter().map(|a| Ok(Taken::inline(self, &self.applied(a, f, params, right)?, &[]))).collect::<Result<_, String>>()?;
            let value = fill(&r, params, &args.iter().map(Some).collect::<Vec<_>>(), &[], &global).text;
            super::body::glue(&mut out, &scan.chars(done, scan.start(k)));
            super::body::glue(&mut out, &format!("({value})"));
            done = scan.end(end);
            k = end + 1;
        }
        super::body::glue(&mut out, &scan.chars(done, scan.len()));
        Ok(out)
    }

    /// 文の定義を、名前の表に足す（`=` の定義と同じ名前なら足さない。同じ名前は 1 つ目の行だけ）
    pub(super) fn template(line: &str, body: &str, head: &str) -> Option<Template> {
        let body = Scan::new(body)?;
        let scan = Scan::new(&format!("{head}=0"))?;
        let (name, params, first) = match super::head(&scan) {
            Some((n, p, f, _)) => (n, p, f),
            None => match (scan.tok(0), scan.tok(1)) {
                (Some(Tok::Var(n)), Some(Tok::Rel(Rel::Eq))) => (n.clone(), Vec::new(), 0),
                _ => return None,
            },
        };
        let body = body.with_letters(&params);
        let slots: Vec<Vec<bool>> = params.iter().map(|p| super::KINDS.iter().map(|k| (k.used)(&body, p)).collect()).collect();
        Some(Template { name, first, body, line: line.into(), firm: vec![false; params.len()], loose: vec![false; params.len()], slots, params, needs: false, states: true })
    }
}

/// `x↦右辺`・`(x,y)↦右辺` の、引数と右辺
fn arrow(text: &str) -> Option<(Vec<String>, String)> {
    let (left, right) = text.split_once('↦')?;
    let left = left.trim();
    let left = left.strip_prefix('(').and_then(|l| l.strip_suffix(')')).unwrap_or(left);
    let params: Vec<String> = left.split(',').map(|p| p.trim().trim_matches(['{', '}']).to_string()).collect();
    params.iter().all(|p| !p.is_empty() && p.chars().all(char::is_alphanumeric)).then(|| (params, right.trim().to_string()))
}

/// `f` の後ろがいつも、文字か数だけを入れた括弧 `f(k)`・`f(i,0)` か（かけ算なら ak と書くので、呼び出しと読む）
fn applied_to_letters(body: &Scan, f: &str) -> bool {
    let plain = |a: &String| Scan::new(a).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_) | Tok::Num(_))));
    let mut uses = body.uses(f).peekable();
    uses.peek().is_some() && uses.all(|k| body.tok(k + 1) == Some(&Tok::LParen) && body.close(k + 1).is_some_and(|end| body.arguments(k + 1, end).iter().all(plain)))
}
