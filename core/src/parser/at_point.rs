//! 微分の後ろの、点での値: $\nabla f(1,2)$・$\partial_xf(1,2)$・$\frac{d}{dx}g(2)$・$(\nabla f)(1,2)$。
//!
//! 書いたとおりに「点を入れてから微分」すると、定数の微分でいつも 0 になる。引数に微分する文字が無ければ、教科書では
//! 「微分してから点を入れた値」の書き方なので、点での値の節 `@at(微分 f(x,y), x, 1, y, 2)` に直す（$\left.\nabla f\right|_{x=1,y=2}$ と同じ節なので、
//! 描く道も厳密値の道もそのまま読める）。$\frac{d}{dx}g(2x)$・$\nabla f(x,2y)$ のように文字が入る形は、合成した式の微分のまま。
//!
//! - 引数と文字の対応は、定義の仮引数（`f(r,s)=…` の $\partial_rf(1,2)$）。分からなければ x, y, z か u, v, w の順
//! - $\frac{\partial}{\partial x}\bigl(f(x)+g(y)\bigr)$ の $g(y)$ は、ほかの変数だけの式なので 0 のまま
//! - 本体に、仮引数でない微分の文字が残る定義（$g(x)=x+t$ の $\frac{d}{dt}g(2)=1$）は、書いたとおりの微分

use super::*;
use crate::expand::Def;

/// 座標・媒介変数の文字（同じ名前のスライダーがあれば数）
const MOVING: [&str; 11] = ["x", "y", "z", "w", "t", "u", "v", "r", "theta", "phi", "rho"];
const XYZ: [&str; 3] = ["x", "y", "z"];

/// 微分の節か（中身は [`body_of`]）
fn is_derivative(op: &str) -> bool {
    matches!(op, "diff" | "grad" | "div" | "rot" | "curl" | "lap" | "pdiff" | "ddir" | "dirv") || crate::discrete::keeps_variable(op)
}

/// 微分の節の中身
fn body_of(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Binder { op, body, .. } if is_derivative(op) => Some(body),
        Expr::Op { op, args } if is_derivative(op) => args.last(),
        _ => None,
    }
}

/// 微分の節の中身を取り替える
fn with_body(e: &Expr, new: Expr) -> Expr {
    match e {
        Expr::Binder { op, var, args, .. } => Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(new) },
        Expr::Op { op, args } => {
            let mut args = args.clone();
            if let Some(last) = args.last_mut() {
                *last = new;
            }
            Expr::Op { op: op.clone(), args }
        }
        _ => new,
    }
}

/// 微分する文字。∇ の仲間・D_k・D_u は座標 x, y, z
fn variables(e: &Expr) -> Vec<&str> {
    match e {
        Expr::Binder { var, .. } => vec![var],
        _ => XYZ.to_vec(),
    }
}

/// 点での値 `@at(式, x, 1, y, 2)` が束縛する文字（形が違えば無し）
pub(super) fn bound_letters(args: &[Expr]) -> impl Iterator<Item = &str> {
    let args = if args.len() % 2 == 1 { args } else { &[] };
    args.iter().skip(1).step_by(2).filter_map(|a| if let Expr::Var(v) = a { Some(v.as_str()) } else { None })
}

fn uses_any(e: &Expr, names: &[&str]) -> bool {
    names.iter().any(|n| e.uses_var(n))
}

fn point_value(of: Expr, letters: &[String], point: &[Expr]) -> Expr {
    let pairs = letters.iter().zip(point).flat_map(|(l, p)| [Expr::Var(l.clone()), p.clone()]);
    Expr::Op { op: "at".into(), args: std::iter::once(of).chain(pairs).collect() }
}

/// 数の値の関数の微分か（$\frac{\partial f}{\partial y}(x,y)$・$\Delta f$）。ベクトルの値の $\gamma'(t)$ は点になる
fn scalar_derivative(e: &Expr) -> bool {
    let inner = match e {
        Expr::Binder { op, body, .. } if op == "diff" => body,
        Expr::Op { op, .. } if op == "lap" || op == "div" => return true,
        _ => return false,
    };
    match &**inner {
        Expr::Apply { name, .. } => matches!(crate::expand::current_defs().get(name), Some(Def::Function { body, .. }) if !matches!(body, Expr::Tuple(_) | Expr::Matrix { .. })),
        _ => false,
    }
}

/// 関数 `name` の、点の成分の並び。点の名前 1 つ（$\nabla f(P)$）は、成分 $P_1, P_2$ に分ける
fn point_of(name: &str, args: &[Expr]) -> Vec<Expr> {
    if let [one] = args {
        let defs = crate::expand::current_defs();
        let arity = match defs.get(name) {
            Some(Def::Function { args, .. }) => args.len(),
            _ => 1,
        };
        match one {
            Expr::Tuple(items) if items.len() == arity => return items.clone(),
            Expr::Var(p) if arity > 1 && matches!(defs.get(p), Some(Def::Value(_))) => {
                return (1..=arity).map(|k| Expr::Index { name: p.clone(), index: Box::new(Expr::Num(k as f64)) }).collect();
            }
            // 数・座標・スライダー 1 つ（引数の数が合わない）は、今までどおり誤りにする
            Expr::Num(_) | Expr::Tuple(_) => {}
            Expr::Var(p) if MOVING.contains(&p.as_str()) || crate::expand::is_slider(p) => {}
            // (∂f/∂x)(∂f/∂y) は、点での値でなく積
            _ if scalar_derivative(one) => {}
            // 式で書いた点（∇f(2P)・∇f(p_n)・∇f(γ(t))）は、単位ベクトルとの内積で成分に分ける。分けないと、点を先に入れてから微分して、黙って 0 になる
            _ if arity == 2 || arity == 3 => {
                let unit = |k: usize| Expr::Tuple((0..arity).map(|j| Expr::Num(f64::from(u8::from(j == k)))).collect());
                return (0..arity).map(|k| Expr::Bin(BinOp::Mul, Box::new(one.clone()), Box::new(unit(k)))).collect();
            }
            _ => {}
        }
    }
    args.to_vec()
}

/// 関数 `name` の引数 n 個に当てる文字。微分する文字 `vars` がどの引数か決まらなければ None
fn letters_for(name: &str, n: usize, node: &Expr) -> Option<Vec<String>> {
    if n == 0 || n > 3 {
        return None;
    }
    let owned = |l: &[&str]| l[..n].iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let defs = crate::expand::current_defs();
    let def = match defs.get(name) {
        Some(Def::Function { args, body }) => Some((args, body)),
        _ => None,
    };
    if def.is_some_and(|(args, _)| args.len() != n) {
        return None;
    }
    let Expr::Binder { var, .. } = node else { return Some(owned(&XYZ)) };
    match def {
        Some((args, _)) if args.contains(var) => return Some(args.clone()),
        Some((_, body)) if body.uses_var(var) => return None,
        _ => {}
    }
    if n == 1 {
        return Some(vec![var.clone()]);
    }
    [XYZ, ["u", "v", "w"]].iter().find(|l| l[..n].contains(&var.as_str())).map(|l| owned(l))
}

/// 場の名前の後ろの括弧が、場の演算の値 $F(\nabla\cdot G)$・$f(\Delta g)$ なら、引数でなく掛ける数: $F(x,y,z)\,(\nabla\cdot G)$。
/// 引数が座標の 2・3 変数の関数で、括弧の中が 1 つだけのとき（引数の数が合わないので、今までは誤り）
pub(super) fn field_times(name: &str, primes: u8, args: &[Expr]) -> Option<Expr> {
    let ([one], 0) = (args, primes) else { return None };
    let own = coordinates_of(name).filter(|a| a.len() > 1)?;
    let found = std::cell::Cell::new(false);
    let _ = one.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Op { op, .. } if matches!(op.as_str(), "div" | "lap")));
        None
    });
    let call = Expr::Apply { name: name.into(), primes: 0, args: own.into_iter().map(Expr::Var).collect() };
    found.get().then(|| Expr::Bin(BinOp::Mul, Box::new(call), Box::new(one.clone())))
}

/// 引数が座標 x, y, z をこの順に並べたものの関数なら、その引数
pub(crate) fn coordinates_of(name: &str) -> Option<Vec<String>> {
    match crate::expand::current_defs().get(name) {
        Some(Def::Function { args, .. }) if args.len() <= 3 && args.iter().zip(XYZ).all(|(a, c)| a == c) => Some(args.clone()),
        _ => None,
    }
}

/// 点での値にした因子
struct Found {
    /// その因子を入れた積の全体
    whole: Expr,
    /// 式に置く形（[`shown`]）と、`@at` の節
    shown: Expr,
    at: Expr,
    /// もとの呼び出し（外側の微分から見たときは None）
    call: Option<Expr>,
}

/// 式に置く形。2 変数の関数の勾配の値 $\nabla f(1,2)$ は、成分 2 つの組 $(f_x,f_y)$ にする（座標の場 $\nabla f$ と曲線の上の $\nabla f(t,2t)$ は、今までどおり 3 成分）
fn shown(at: &Expr) -> Expr {
    let Expr::Op { args, .. } = at else { return at.clone() };
    match &args[0] {
        Expr::Op { op, args: inner } if op == "grad" && args.len() == 5 && !args[1..].iter().skip(1).step_by(2).any(|p| uses_any(p, &MOVING)) => {
            let part = |k: usize| {
                let d = Expr::Binder { op: "diff".into(), var: XYZ[k].into(), args: Vec::new(), body: Box::new(inner[0].clone()) };
                Expr::Op { op: "at".into(), args: std::iter::once(d).chain(args[1..].iter().cloned()).collect() }
            };
            Expr::Tuple(vec![part(0), part(1)])
        }
        _ => at.clone(),
    }
}

/// 微分の節の、いちばん内側の呼び出し f(…) の名前と引数
pub(crate) fn differentiated_call(node: &Expr) -> Option<(&str, &[Expr])> {
    let mut e = body_of(node)?;
    while let Some(inner) = body_of(e) {
        e = inner;
    }
    match e {
        Expr::Apply { name, primes: 0, args } => Some((name, args)),
        _ => None,
    }
}

/// 微分の節 `node` の関数 `name` に、点 `point` の成分を入れた値の式（読むときに引数の数が分からなかった $\nabla f(p)$ の読み直し）
pub(crate) fn point_by_components(node: &Expr, name: &str, point: &[Expr]) -> Option<Expr> {
    fn fill(node: &Expr, call: Expr) -> Expr {
        match body_of(node) {
            Some(inner) if body_of(inner).is_some() => with_body(node, fill(inner, call)),
            _ => with_body(node, call),
        }
    }
    let letters = letters_for(name, point.len(), node)?;
    let call = Expr::Apply { name: name.to_string(), primes: 0, args: letters.iter().cloned().map(Expr::Var).collect() };
    Some(shown(&point_value(fill(node, call), &letters, point)))
}

impl Parser<'_> {
    /// ∇・∇·・∇×・Δ を掛ける式: すぐ後ろの項。ただし、書いた積の記号（`*`・`×`・`/`）と、次の微分の演算子の手前まで
    /// （$\nabla f\times\nabla g$ は $(\nabla f)\times(\nabla g)$、$\Delta f\cdot g$ は $(\Delta f)g$、$\Delta f\,\Delta g$ は値の積）。並べて書いた $\nabla fg$ は $\nabla(fg)$
    pub(super) fn field_operand(&mut self) -> Result<Expr, ParseError> {
        let kind = |t: &Tok| if let Tok::Op(o) = t { op_kind(o) } else { None };
        let mut depth = 0i32;
        let mut k = self.i;
        let mut begun = false;
        while let Some(t) = self.toks.get(k).map(|t| &t.tok) {
            match t {
                Tok::Star | Tok::Cross | Tok::Slash if depth == 0 && begun => break,
                Tok::Op(o) if depth == 0 && (is_derivative(o) || matches!(kind(t), Some(OpKind::Prefix))) => {
                    if begun {
                        break;
                    }
                    // ∇(∇·F)・Δ ∂_x f: 演算子の重なり。後ろの括弧は、微分する文字か、相手
                    if o == "diff" && self.toks.get(k + 1).map(|t| &t.tok) == Some(&Tok::LParen) {
                        let mut inner = 0;
                        loop {
                            k += 1;
                            match self.toks.get(k).map(|t| &t.tok) {
                                Some(Tok::LParen) => inner += 1,
                                Some(Tok::RParen) => inner -= 1,
                                None => break,
                                _ => {}
                            }
                            if inner == 0 {
                                break;
                            }
                        }
                    }
                    k += 1;
                    continue;
                }
                Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat => depth -= 1,
                _ => {}
            }
            if depth < 0 {
                break;
            }
            begun = true;
            k += 1;
        }
        // 終わりの字句を、読む間だけ文の終わりに替える
        let Some(at) = self.toks.get_mut(k).filter(|t| matches!(t.tok, Tok::Star | Tok::Cross | Tok::Slash | Tok::Op(_))) else { return self.term() };
        let kept = std::mem::replace(&mut at.tok, Tok::Eof);
        let body = self.term();
        // 読む間に括弧を外して字句の数が変わっても、終わりの印の所へ戻す
        if let Some(t) = self.toks[..].iter_mut().find(|t| t.tok == Tok::Eof) {
            t.tok = kept;
        }
        body
    }

    /// 関数の式の導関数の値 $(f\circ g)'(a)$・$(f+g)''(a)$・$(f\circ g)^{(3)}(a)$。中身が、決めた関数の名前の合成と四則だけのとき
    pub(super) fn group_derivative(&mut self, e: &Expr) -> Result<Option<Expr>, ParseError> {
        let primes = self.toks[self.i..].iter().take_while(|t| t.tok == Tok::Prime).count();
        // $(fg)^{(4)}(a)$・$(f\circ g)^{(3)}(a)$: 中身に、決めた関数の名前があるとき（数の (a)^{(2)} は、下で外れる）
        let (order, len) = match (primes, self.paren_order()) {
            (0, Some((n, len))) if (1..=64).contains(&n) => (n as usize, len),
            (0, _) => return Ok(None),
            (n, _) => (n, n),
        };
        if self.toks.get(self.i + len).map(|t| &t.tok) != Some(&Tok::LParen) {
            return Ok(None);
        }
        let v = Expr::Var("#c".into());
        let Some(body) = self.group_at(e, &v).filter(|b| b.uses_var("#c")) else { return Ok(None) };
        self.i += len + 1;
        let at = self.expr()?;
        self.expect(Tok::RParen, "閉じ括弧 ')'")?;
        let count = if order == 1 { Vec::new() } else { vec![Expr::Num(order as f64)] };
        let d = Expr::Binder { op: "diff".into(), var: "#c".into(), args: count, body: Box::new(body) };
        Ok(Some(Expr::Op { op: "at".into(), args: vec![d, v, at] }))
    }

    /// 決めた関数の合成の値 $(g\circ f)(x)$ は、$g(f(x))$ と同じ式に。集合の像 $(g\circ f)(A)$ と、関数でない名前（行列・関係・測度）の ∘ は、そのまま
    pub(super) fn composed_at(&mut self, e: &Expr) -> Result<Option<Expr>, ParseError> {
        fn only_functions(e: &Expr) -> bool {
            match e {
                Expr::Var(n) => crate::expand::function_arity(n).is_some(),
                Expr::Op { op, args } if op == "compose" => args.iter().all(only_functions),
                _ => false,
            }
        }
        if *self.peek() != Tok::LParen || !matches!(e, Expr::Op { op, .. } if op == "compose") || !only_functions(e) {
            return Ok(None);
        }
        let from = self.i;
        self.next();
        let at = self.expr()?;
        let v = Expr::Var("#c".into());
        let whole = self.group_at(e, &v).filter(|_| *self.peek() == Tok::RParen && !matches!(&at, Expr::Var(a) if crate::expand::is_set_name(a)));
        let Some(whole) = whole else {
            self.i = from;
            return Ok(None);
        };
        self.next();
        Ok(Some(whole.substitute(&|n| (n == "#c").then(|| at.clone()))))
    }

    /// 関数の式 `e` に x を当てはめた式（関数の名前・合成・四則・数だけ）。ほかの形は None
    fn group_at(&self, e: &Expr, x: &Expr) -> Option<Expr> {
        Some(match e {
            Expr::Num(_) | Expr::Const(_) => e.clone(),
            Expr::Var(n) if self.names.contains(n) => Expr::Apply { name: n.clone(), primes: 0, args: vec![x.clone()] },
            Expr::Neg(a) => Expr::Neg(Box::new(self.group_at(a, x)?)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => Expr::Bin(*op, Box::new(self.group_at(a, x)?), Box::new(self.group_at(b, x)?)),
            Expr::Op { op, args } if op == "compose" && args.len() == 2 => self.group_at(&args[0], &self.group_at(&args[1], x)?)?,
            _ => return None,
        })
    }

    /// `(f)(1,2)` の名前だけの括弧を外す（$\operatorname{div}(F)(1,2)$）
    pub(super) fn open_function_name(&mut self) {
        let at = |k: usize| self.toks.get(self.i + k).map(|t| &t.tok);
        if let (Some(Tok::LParen), Some(Tok::Var(f)), Some(Tok::RParen), Some(Tok::LParen)) = (at(0), at(1), at(2), at(3)) {
            // 束縛の作用域は字句の番号で持っているので、あるときは字句を動かさない
            if self.bound.is_empty() && self.names.contains(f) && !crate::expand::is_factor_name(f) {
                self.toks.remove(self.i + 2);
                self.toks.remove(self.i);
            }
        }
    }

    /// 微分の節 `node` を読んだ後: 中身の積の因子に、数の点での呼び出しがあれば、その因子を点での値にする
    pub(super) fn derivative(&mut self, node: Expr) -> Expr {
        let Some(body) = body_of(&node) else { return node };
        let Some(found) = self.at_factor(&node, body) else { return node };
        if let (Expr::Binder { op, var, .. }, Some(Expr::Apply { name, args, .. })) = (&node, &found.call) {
            if op != "diff" {
                self.values_at.push((found.shown, found.at));
                return found.whole;
            }
            let point = args.iter().map(|a| crate::ellipsis::tex_of(a).trim().to_string()).collect::<Vec<_>>().join(",");
            let (f, v, d) = (crate::ellipsis::tex_of(&Expr::Var(name.clone())), crate::ellipsis::tex_of(&Expr::Var(var.clone())), if args.len() == 1 { "d" } else { r"\partial" });
            let (f, v) = (f.trim(), v.trim());
            crate::ellipsis::record_note(format!(r"\frac{{{d}}}{{{d} {v}}}{f}\left({point}\right)\ \text{{を、微分してから}}\ {point}\ \text{{を入れた値と読みました}}"));
        }
        self.values_at.push((found.shown, found.at));
        found.whole
    }

    /// 因子を 1 つ点での値にした積
    fn at_factor(&self, node: &Expr, body: &Expr) -> Option<Found> {
        match body {
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                let vars = variables(node);
                if !uses_any(b, &vars) {
                    if let Some(f) = self.at_factor(node, a) {
                        return Some(Found { whole: Expr::Bin(*op, Box::new(f.whole), b.clone()), ..f });
                    }
                }
                if *op == BinOp::Mul && !uses_any(a, &vars) {
                    let f = self.at_factor(node, b)?;
                    return Some(Found { whole: Expr::Bin(*op, a.clone(), Box::new(f.whole)), ..f });
                }
                None
            }
            Expr::Neg(a) => self.at_factor(node, a).map(|f| Found { whole: Expr::Neg(Box::new(f.whole)), ..f }),
            Expr::Apply { name, primes, args } => {
                let point = point_of(name, args);
                let letters = letters_for(name, point.len(), node)?;
                let moving = |a: &Expr| MOVING.iter().any(|m| a.uses_var(m) && !crate::expand::is_slider(m));
                if point.iter().any(|a| uses_any(a, &variables(node))) || (letters.len() == 1 && matches!(node, Expr::Binder { .. }) && moving(&point[0])) {
                    return None;
                }
                let call = Expr::Apply { name: name.clone(), primes: *primes, args: letters.iter().cloned().map(Expr::Var).collect() };
                let at = point_value(with_body(node, call), &letters, &point);
                let shown = shown(&at);
                Some(Found { whole: shown.clone(), shown, at, call: Some(body.clone()) })
            }
            // ∂_x∂_y f(1, 2): 内側の微分がもう点での値になっている。点は、全部微分した後に入れる
            _ => {
                let (_, at) = self.values_at.iter().find(|(shown, _)| shown == body)?;
                let Expr::Op { op, args } = at else { return None };
                if matches!(node, Expr::Binder { var, .. } if !args[1..].iter().step_by(2).any(|l| *l == Expr::Var(var.clone()))) {
                    return None;
                }
                let mut args = args.clone();
                args[0] = with_body(node, args[0].clone());
                let at = Expr::Op { op: op.clone(), args };
                let shown = shown(&at);
                Some(Found { whole: shown.clone(), shown, at, call: None })
            }
        }
    }

    /// 括弧に入れた導関数の後ろの点 $(\nabla f)(1,2)$・$(\partial_xf)(1,2)$（`e` は括弧の中身。次の字句は `(`）。
    /// 中身が関数の名前だけの微分でなければ None で、何も読まない（今までどおり積）
    pub(super) fn derivative_then_point(&mut self, e: &Expr) -> Result<Option<Expr>, ParseError> {
        let mut chain = vec![e];
        while let Some(inner) = body_of(chain[chain.len() - 1]) {
            chain.push(inner);
        }
        let Some((end, nodes)) = chain.split_last() else { return Ok(None) };
        // (∇f(x, y))(1, 2) の f(x, y) も、名前だけの f と同じ
        let name = match end {
            Expr::Var(name) => name,
            Expr::Apply { name, primes: 0, args } if args.iter().enumerate().all(|(k, a)| matches!(a, Expr::Var(_)) && !args[..k].contains(a)) => name,
            _ => return Ok(None),
        };
        if nodes.is_empty() || !self.names.contains(name) || crate::expand::is_factor_name(name) {
            return Ok(None);
        }
        let start = self.i;
        self.next();
        let args = self.args_until(Tok::RParen, "閉じ括弧 ')'")?;
        let point = point_of(name, &args);
        // 微分する文字が全部そろう当て方
        let letters = nodes.iter().filter_map(|n| letters_for(name, point.len(), n)).find(|l| {
            nodes.iter().all(|n| match n {
                Expr::Binder { var, .. } => l.contains(var),
                _ => true,
            })
        });
        let Some(letters) = letters else {
            self.i = start;
            return Ok(None);
        };
        let mut d = Expr::Apply { name: name.clone(), primes: 0, args: letters.iter().cloned().map(Expr::Var).collect() };
        for n in nodes.iter().rev() {
            d = with_body(n, d);
        }
        let at = point_value(d, &letters, &point);
        let value = shown(&at);
        self.values_at.push((value.clone(), at));
        Ok(Some(value))
    }
}
