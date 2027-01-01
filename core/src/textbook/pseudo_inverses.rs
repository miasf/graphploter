//! 値を決めていない行列の一般逆行列（ムーア・ペンローズ）$A^+$ の文: $AA^+A=A$・$(AA^+)^\top=AA^+$・$(A^+)^+=A$・$AA^+=E$（偽）。
//!
//! $A^+$ は、4 つの等式 $AGA=A,\ GAG=G,\ (AG)^\top=AG,\ (GA)^\top=GA$ を満たすただ 1 つの行列 G。
//!
//! 1. 偽: 成分が簡単な 2 次の行列を入れ、$A^+$ を数で計算して、条件が成り立ち結論が崩れる組を探す
//! 2. 真: $A^+$ を新しい文字 G に置き、4 つの等式を条件にして、積の順を保った計算（[`super::matrix_rules`]）で示す。結論が $Y^+=Z$ の形なら、
//!    Z が Y についての 4 つの等式を満たすことを示す（1 つしか無いので、それで等しい）
//! 3. $(Y^\top)^+=(Y^+)^\top$・$(Y^\top Y)^+=Y^+(Y^+)^\top$・$(Y^+)^+=Y$ は、先に使う
//!
//! 上の行が $A^+=(A^\top A)^{-1}A^\top$ と決めていれば、その式で読む。値を書いた行列の $A^+$ は、今までの道（成分の計算）が答える

use std::collections::BTreeMap;

use super::{matrix_rules, Sheet};
use crate::derivatives::{answer, told_with, Answer};
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::{parse_formula, BinOp, Chain, Constant, Expr, Formula, Rel};
use crate::views::set_of_sets::{bare, outside, split};

const MARK: &str = "^(+)";

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 一般逆行列 1 つ: 置いた文字と、もとの行列の式
#[derive(Clone)]
struct Inverse {
    name: String,
    of: String,
}

/// `^(+)` の前の因子の始まり（文字・括弧・右上に T の付いたもの）
fn base(text: &str, at: usize) -> Option<usize> {
    let left = text[..at].trim_end();
    if left.ends_with(')') {
        let open = left.match_indices('(').map(|(k, _)| k).find(|k| crate::views::set_of_sets::matching(&left[*k..]) == Some(left.len() - k - 1))?;
        return if left[..open].ends_with('^') { base(text, open - 1) } else { Some(open) };
    }
    let digits = left.trim_end_matches(|c: char| c.is_ascii_digit());
    let stem = if digits.len() < left.len() { digits.strip_suffix('_')? } else { left };
    stem.ends_with(|c: char| c.is_ascii_uppercase()).then(|| stem.len() - 1)
}

struct Names {
    all: Vec<Inverse>,
    letter: char,
}

impl Names {
    fn new_name(&mut self, of: String) -> String {
        let name = format!("{}_{}", self.letter, self.all.len() + 1);
        self.all.push(Inverse { name: name.clone(), of });
        name
    }

    /// Y⁺ の式
    fn of(&mut self, y: &str) -> String {
        let y = tight(bare(y));
        // E⁺ = E・O⁺ = O
        if matches!(y.as_str(), "E" | "I" | "O") {
            return y;
        }
        if let Some(i) = self.all.iter().find(|i| i.of == y) {
            return i.name.clone();
        }
        // (Y⁺)⁺ = Y
        if let Some(i) = self.all.iter().find(|i| i.name == y) {
            return format!("({})", i.of);
        }
        // (Yᵀ)⁺ = (Y⁺)ᵀ
        if let Some(inner) = y.strip_suffix("^(T)").filter(|t| single(t)) {
            return format!("({})^(T)", self.of(inner));
        }
        // (YᵀY)⁺ = Y⁺(Y⁺)ᵀ・(YYᵀ)⁺ = (Y⁺)ᵀY⁺
        if let Some(n) = y.split("^(T)").next().filter(|n| single(n)).map(String::from) {
            if y == format!("{n}^(T){n}") {
                let g = self.of(&n);
                return format!("({g} ({g})^(T))");
            }
        }
        if let Some(t) = y.strip_suffix("^(T)").filter(|t| t.len() % 2 == 0 && t.is_char_boundary(t.len() / 2)) {
            let (a, b) = t.split_at(t.len() / 2);
            if a == b && single(a) {
                let g = self.of(a);
                return format!("(({g})^(T) {g})");
            }
        }
        self.new_name(y)
    }

    fn replaced(&mut self, text: &str) -> Option<String> {
        let mut text = text.to_string();
        while let Some(at) = text.find(MARK) {
            let from = base(&text, at)?;
            let now = self.of(&text[from..at].to_string());
            text.replace_range(from..at + MARK.len(), &format!(" {now} "));
        }
        Some(text)
    }
}

/// 文字 1 つか、括弧 1 つ
fn single(t: &str) -> bool {
    t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase()) || t.starts_with('(') && crate::views::set_of_sets::matching(t) == Some(t.len() - 1)
}

/// Z が Y の一般逆行列である 4 つの等式
fn penrose(y: &str, z: &str) -> [String; 4] {
    let wrap = |t: &str| if single(t) || t.contains('_') && t.len() == 3 { t.to_string() } else { format!("({t})") };
    let (y, z) = (wrap(y.trim()), wrap(z.trim()));
    [format!("{y} {z} {y}={y}"), format!("{z} {y} {z}={z}"), format!("({y} {z})^(T)={y} {z}"), format!("({z} {y})^(T)={z} {y}")]
}

/// 結論 $Y^+=Z$ を、Z についての 4 つの等式に
fn unique(goal: &str, names: &[Inverse]) -> Option<Vec<String>> {
    let sides = split(goal, |c| c == '=');
    let [a, b] = sides.as_slice() else { return None };
    let found = [(a, b), (b, a)].into_iter().find_map(|(g, z)| {
        let g = tight(bare(g));
        let (name, turned) = match g.strip_suffix("^(T)") {
            Some(t) => (tight(bare(t)), true),
            None => (g, false),
        };
        let i = names.iter().find(|i| i.name == name)?;
        let y = if turned { format!("({})^(T)", i.of) } else { i.of.clone() };
        Some(penrose(&y, z).to_vec())
    });
    found
}

/// 階数の等式: $A=AA^+A$・$A^+=A^+AA^+$ なので $A,A^+,AA^+,A^+A$ の階数は同じ。$AA^+$・$A^+A$ は射影なので、跡も階数と同じ
fn ranks(goal: &str, names: &[Inverse]) -> bool {
    let mut t = tight(goal);
    for i in names {
        let (y, g) = (&i.of, &i.name);
        let y = if single(y) { y.clone() } else { format!("({y})") };
        let to = format!("@rank{y}");
        for of in [format!("({y}{g})"), format!("({g}{y})")] {
            t = t.replace(&format!("@rank{of}"), &to).replace(&format!("@tr{of}"), &to);
            // E − AA⁺ も射影で、階数は n − rank A
            for e in ["E", "I"] {
                t = t.replace(&format!("@rank({e}-{}", &of[1..]), &format!("n-{to}"));
            }
        }
        for of in [format!("({g})"), g.clone()] {
            t = t.replace(&format!("@rank{of}"), &to);
        }
    }
    t.split_once('=').is_some_and(|(a, b)| a == b)
}

// ---------------------------------------------------------------------------
// 小さい行列を入れた反例
// ---------------------------------------------------------------------------

type Mat = [[f64; 2]; 2];

/// 数か 2 次の行列
#[derive(Clone, Copy, Debug)]
enum Value {
    Number(f64),
    Matrix(Mat),
}

fn product(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

fn turned(a: &Mat) -> Mat {
    [[a[0][0], a[1][0]], [a[0][1], a[1][1]]]
}

fn det(a: &Mat) -> f64 {
    a[0][0] * a[1][1] - a[0][1] * a[1][0]
}

fn times(a: &Mat, c: f64) -> Mat {
    a.map(|r| r.map(|x| x * c))
}

fn inverse(a: &Mat) -> Option<Mat> {
    let d = det(a);
    (d.abs() > 1e-9).then(|| times(&[[a[1][1], -a[0][1]], [-a[1][0], a[0][0]]], 1.0 / d))
}

/// 2 次の一般逆行列: 正則なら逆行列、階数 1 なら $A^\top/\operatorname{tr}(A^\top A)$、O なら O
fn pseudo(a: &Mat) -> Mat {
    inverse(a).unwrap_or_else(|| {
        let size: f64 = a.iter().flatten().map(|x| x * x).sum();
        if size < 1e-12 { [[0.0; 2]; 2] } else { times(&turned(a), 1.0 / size) }
    })
}

fn evaluated(e: &Expr, at: &BTreeMap<String, Value>) -> Option<Value> {
    use Value::{Matrix, Number};
    let value = |e: &Expr| evaluated(e, at);
    Some(match e {
        Expr::Num(v) => Number(*v),
        Expr::Var(n) => match (at.get(n), n.as_str()) {
            (Some(v), _) => *v,
            (None, "E" | "I") => Matrix([[1.0, 0.0], [0.0, 1.0]]),
            (None, "O") => Matrix([[0.0; 2]; 2]),
            _ => return None,
        },
        Expr::Neg(a) => match value(a)? {
            Number(x) => Number(-x),
            Matrix(m) => Matrix(times(&m, -1.0)),
        },
        Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Var(t) if t == "T") => match value(a)? {
            Matrix(m) => Matrix(turned(&m)),
            x => x,
        },
        Expr::Bin(BinOp::Pow, a, k) if !matches!(**a, Expr::Const(Constant::E)) => {
            let Number(k) = value(k)? else { return None };
            match value(a)? {
                Number(x) => Number(x.powf(k)).finite()?,
                Matrix(m) if k.fract() == 0.0 && k.abs() <= 8.0 => {
                    let m = if k < 0.0 { inverse(&m)? } else { m };
                    Matrix((0..k.abs() as usize).fold([[1.0, 0.0], [0.0, 1.0]], |p, _| product(&p, &m)))
                }
                Matrix(_) => return None,
            }
        }
        Expr::Bin(op, a, b) => match (op, value(a)?, value(b)?) {
            (BinOp::Add, Number(x), Number(y)) => Number(x + y),
            (BinOp::Sub, Number(x), Number(y)) => Number(x - y),
            (BinOp::Mul, Number(x), Number(y)) => Number(x * y),
            (BinOp::Div, Number(x), Number(y)) => Number(x / y).finite()?,
            (BinOp::Add, Matrix(x), Matrix(y)) => Matrix(std::array::from_fn(|i| std::array::from_fn(|j| x[i][j] + y[i][j]))),
            (BinOp::Sub, Matrix(x), Matrix(y)) => Matrix(std::array::from_fn(|i| std::array::from_fn(|j| x[i][j] - y[i][j]))),
            (BinOp::Mul, Matrix(x), Matrix(y)) => Matrix(product(&x, &y)),
            (BinOp::Mul, Number(c), Matrix(m)) | (BinOp::Mul, Matrix(m), Number(c)) => Matrix(times(&m, c)),
            (BinOp::Div, Matrix(m), Number(c)) if c != 0.0 => Matrix(times(&m, 1.0 / c)),
            _ => return None,
        },
        Expr::Op { op, args } if args.len() == 1 => {
            let Matrix(m) = value(&args[0])? else { return None };
            match op.as_str() {
                "det" => Number(det(&m)),
                "tr" => Number(m[0][0] + m[1][1]),
                "rank" => Number(if det(&m).abs() > 1e-9 { 2.0 } else if m.iter().flatten().any(|x| x.abs() > 1e-9) { 1.0 } else { 0.0 }),
                "transpose" => Matrix(turned(&m)),
                "inv" => Matrix(inverse(&m)?),
                _ => return None,
            }
        }
        _ => return None,
    })
}

impl Value {
    fn finite(self) -> Option<Value> {
        matches!(self, Value::Number(x) if x.is_finite()).then_some(self)
    }

    /// 差の大きさ（数なら符号つき）。行列と 0 も比べられる
    fn gap(self, o: Value) -> Option<(f64, bool)> {
        let size = |m: &Mat| m.iter().flatten().fold(0.0f64, |a, x| a.max(x.abs()));
        Some(match (self, o) {
            (Value::Number(a), Value::Number(b)) => (a - b, true),
            (Value::Matrix(a), Value::Matrix(b)) => (size(&std::array::from_fn(|i| std::array::from_fn(|j| a[i][j] - b[i][j]))), false),
            (Value::Matrix(a), Value::Number(b)) | (Value::Number(b), Value::Matrix(a)) if b == 0.0 => (size(&a), false),
            _ => return None,
        })
    }
}

fn truth(f: &Formula, at: &BTreeMap<String, Value>) -> Option<bool> {
    let all = |v: &[Formula]| v.iter().map(|f| truth(f, at)).collect::<Option<Vec<bool>>>();
    Some(match f {
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let values: Vec<Value> = exprs.iter().map(|e| evaluated(e, at)).collect::<Option<_>>()?;
            for (k, r) in rels.iter().enumerate() {
                let (d, number) = values[k].gap(values[k + 1])?;
                let zero = d.abs() < 1e-9;
                let fine = match r {
                    Rel::Eq => zero,
                    _ if !number => return None,
                    Rel::Le => zero || d < 0.0,
                    Rel::Ge => zero || d > 0.0,
                    Rel::Lt => !zero && d < 0.0,
                    Rel::Gt => !zero && d > 0.0,
                };
                if !fine {
                    return Some(false);
                }
            }
            true
        }
        Formula::Ne(a, b) => evaluated(a, at)?.gap(evaluated(b, at)?)?.0.abs() >= 1e-9,
        Formula::Not(a) => !truth(a, at)?,
        Formula::And(v) => all(v)?.into_iter().all(|t| t),
        Formula::Or(v) => all(v)?.into_iter().any(|t| t),
        Formula::Implies(a, b) => !truth(a, at)? || truth(b, at)?,
        Formula::Iff(a, b) => truth(a, at)? == truth(b, at)?,
        _ => return None,
    })
}

/// 入れてみる行列（簡単なものから）と数
const POOL: [Mat; 14] = [
    [[1.0, 0.0], [0.0, 0.0]],
    [[0.0, 1.0], [0.0, 0.0]],
    [[1.0, 1.0], [0.0, 0.0]],
    [[0.0, 0.0], [0.0, 0.0]],
    [[1.0, 0.0], [0.0, 1.0]],
    [[1.0, 0.0], [1.0, 0.0]],
    [[1.0, 1.0], [1.0, 1.0]],
    [[2.0, 0.0], [0.0, 1.0]],
    [[0.0, -1.0], [1.0, 0.0]],
    [[1.0, 1.0], [0.0, 1.0]],
    [[0.0, 1.0], [1.0, 0.0]],
    [[2.0, 0.0], [0.0, 0.0]],
    [[1.0, 2.0], [3.0, 4.0]],
    [[1.0, 0.0], [0.0, -1.0]],
];
const NUMBERS: [f64; 5] = [2.0, -1.0, 3.0, 0.5, 1.0];

/// 条件が成り立ち、結論が崩れる組。文に読めない所があれば Err
fn broken(given: &[Formula], goal: &Formula, letters: &[String], names: &[(String, Expr)]) -> Result<Option<BTreeMap<String, Value>>, ()> {
    let sizes: Vec<usize> = letters.iter().map(|n| if n.starts_with(|c: char| c.is_ascii_uppercase()) { POOL.len() } else if n == "n" { 1 } else { NUMBERS.len() }).collect();
    let mut read = false;
    for k in 0..sizes.iter().product::<usize>() {
        let mut rest = k;
        let mut at: BTreeMap<String, Value> = BTreeMap::new();
        for (n, size) in letters.iter().zip(&sizes) {
            at.insert(n.clone(), if *size == POOL.len() { Value::Matrix(POOL[rest % size]) } else if *size == 1 { Value::Number(2.0) } else { Value::Number(NUMBERS[rest % size]) });
            rest /= size;
        }
        for (g, of) in names {
            let Some(Value::Matrix(m)) = evaluated(of, &at) else { return Err(()) };
            at.insert(g.clone(), Value::Matrix(pseudo(&m)));
        }
        // 逆行列の無い組では、条件も結論も言えない
        let Some(holds) = given.iter().map(|f| truth(f, &at)).collect::<Option<Vec<bool>>>() else { continue };
        if holds.contains(&false) {
            read = true;
            continue;
        }
        match truth(goal, &at) {
            Some(false) => return Ok(Some(at)),
            Some(true) => read = true,
            None => {}
        }
    }
    if read { Ok(None) } else { Err(()) }
}

fn shown(m: &Mat) -> String {
    let n = |x: f64| crate::critical::num_text(x);
    format!("[[{}, {}], [{}, {}]]", n(m[0][0]), n(m[0][1]), n(m[1][0]), n(m[1][1]))
}

/// 画面の字: `A^(T)` は Aᵀ
fn screen(t: &str) -> String {
    t.replace("^(T)", "ᵀ").replace("^(-1)", "⁻¹")
}

fn read(own: &str, lines: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    let end = lines.iter().position(|l| l.trim() == own).unwrap_or(lines.len());
    // 「A は正則」などの言葉は等式の条件に、行列の宣言は大きさだけに
    let mut sizes: Vec<String> = Vec::new();
    let mut spelled: Vec<String> = Vec::new();
    for l in lines[..end].iter().map(|l| l.trim()) {
        match matrix_rules::premises::said(l).filter(|s| s.definite.is_empty()) {
            Some(s) => {
                sizes.extend(s.sizes);
                spelled.extend(s.rows);
            }
            // X∈ℝ^(m×n) は、どの大きさでも
            None if l.contains("∈ℝ^(") && !l.contains(['=', '⇒']) => {}
            None => spelled.push(l.to_string()),
        }
    }
    let others: Vec<&str> = spelled.iter().map(String::as_str).collect();
    if !own.contains('=') && !own.contains('≠') || !(own.contains(MARK) || others.iter().any(|l| l.contains(MARK))) {
        return None;
    }
    if own.contains(['⟦', '⦃', '[', '∈', '∀', '∃', '\'', ';', ',']) || own.contains("@forall") || own.contains("@exists") || own.contains("vec_") {
        return None;
    }
    // 上の行のうち、文字でつながるもの
    let names = |t: &str| Scan::new(t).map_or(Vec::new(), |s| s.names().into_iter().filter(|n| !matches!(n.as_str(), "T" | "E" | "I" | "O")).collect::<Vec<_>>());
    let mut letters = names(own);
    let mut given: Vec<&str> = Vec::new();
    while let Some(l) = others.iter().find(|l| !given.contains(l) && names(l).iter().any(|n| letters.contains(n))) {
        letters.extend(names(l));
        given.push(l);
    }
    letters.sort();
    letters.dedup();
    let settled = |n: &String| params.contains_key(n);
    // P=AA⁺ だけの行は、P を決める行
    if left_name(own).is_some_and(|n| !given.iter().any(|l| names(l).contains(&n)) && !own.split_once('=').is_some_and(|(_, r)| names(r).contains(&n))) && own.split_once('=').is_some_and(|(l, _)| l.trim().len() == 1) {
        return None;
    }
    let fine = |n: &String| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic());
    if letters.len() > 4 || letters.iter().any(|n| settled(n) || !fine(n)) || given.iter().any(|l| l.contains(['⟦', '⦃', '∈', ';', ',']) || !l.contains(['=', '≠'])) {
        return None;
    }
    let letter = ['G', 'H', 'K', 'M', 'N'].into_iter().find(|c| !letters.contains(&c.to_string()))?;
    let mut all = Names { all: Vec::new(), letter };
    let goal = all.replaced(own)?;
    let given: Vec<String> = given.iter().map(|l| all.replaced(l)).collect::<Option<_>>()?;
    // 上の行が決めた A⁺=(AᵀA)⁻¹Aᵀ は、その式
    let chosen = |i: &Inverse| given.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| tight(a) == i.name));
    let parse = |t: &str| parse_formula(t, &[]).ok();
    let label: Vec<(String, String)> = all.all.iter().map(|i| (i.name.clone(), if single(&i.of) { format!("{}⁺", screen(&i.of)) } else { format!("({})⁺", screen(&i.of)) })).collect();
    let mut notes = vec!["A⁺ は、一般逆行列（ムーア・ペンローズ）と読みました".to_string()];
    if !given.is_empty() {
        notes.push(if given.len() == 1 { "上の行を条件にしました".into() } else { format!("上の {} 行を条件にしました", given.len()) });
    }
    let who = letters.iter().filter(|n| n.starts_with(|c: char| c.is_ascii_uppercase())).cloned().collect::<Vec<_>>().join("、");
    // 一般逆行列を式で決めた行の下では、縦長の行列もあるので、行列の文の段に任せる。列ベクトルの文 x=A⁺b も
    let columns = letters.iter().any(|n| matches!(n.as_str(), "x" | "y" | "b" | "u" | "v" | "w"));
    if columns || all.all.iter().any(chosen) {
        let mut now: Vec<String> = given.clone();
        for i in all.all.iter().filter(|i| !chosen(i)) {
            now.extend(penrose(&i.of, &i.name).map(|r| format!("({r})")));
        }
        now.push(goal.clone());
        let sheet = Sheet::new(params, &now, std::slice::from_ref(&goal));
        let mut more = Vec::new();
        let found = matrix_rules::sure(&goal, &sheet, &mut more)?;
        let kind = label.iter().fold(crate::derivatives::answered(&found)?.kind, |k, (n, l)| k.replace(&n.replace('_', ""), l).replace(n, l));
        return Some((kind, notes));
    }
    let formulas: Vec<Formula> = given.iter().map(|l| parse(l)).collect::<Option<_>>()?;
    let body = parse(&goal)?;
    let of: Vec<(String, Expr)> = all.all.iter().map(|i| Some((i.name.replace('_', ""), crate::parser::parse(&i.of).ok()?))).collect::<Option<_>>()?;
    if letters.is_empty() {
        let holds = truth(&body, &BTreeMap::new())?;
        return Some((if holds { "成り立つ（真）。どの大きさの単位行列・零行列でも".into() } else { "成り立たない（偽）".into() }, notes));
    }
    match broken(&formulas, &body, &letters, &of) {
        Ok(Some(at)) => {
            let mut list: Vec<String> = letters.iter().filter_map(|n| Some(match at.get(n)? {
                Value::Matrix(m) => format!("{n} = {}", shown(m)),
                Value::Number(x) => format!("{n} = {}", crate::critical::num_text(*x)),
            })).collect();
            list.extend(all.all.iter().zip(&label).filter_map(|(i, (_, l))| match at.get(&i.name.replace('_', ""))? {
                Value::Matrix(m) => Some(format!("{l} = {}", shown(m))),
                Value::Number(_) => None,
            }));
            // 2 次でない大きさを宣言していれば、この反例は使えない
            if sizes.iter().any(|s| s != "2") {
                return None;
            }
            return Some((format!("成り立たない（偽）。反例（2 次の行列）: {}", list.join("、")), notes));
        }
        Ok(None) => {}
        Err(()) => return None,
    }
    let mut rows: Vec<String> = given.clone();
    for i in &all.all {
        rows.extend(penrose(&i.of, &i.name).map(|r| format!("({r})")));
    }
    // 仮定 ⇒ 結論 は、仮定を条件の行に
    let cut = outside(&goal, |c| matches!(c, '⇒' | '⇔'));
    let (before, last) = match cut.as_slice() {
        [] => (None, goal.trim().to_string()),
        [(k, '⇒')] => (Some(goal[..*k].trim().to_string()), goal[k + '⇒'.len_utf8()..].trim().to_string()),
        _ => (None, String::new()),
    };
    let whole = |goal: &str, rows: &[String]| matrix_rules::proved(goal, rows, params);
    let ranked = goal.contains("@rank");
    let mut true_ = if ranked { ranks(&last, &all.all) } else { whole(goal.trim(), &rows) };
    if !true_ && !ranked && !last.is_empty() {
        rows.extend(before.iter().flat_map(|b| split(b, |c| c == '∧')).map(|b| bare(b).to_string()));
        true_ = tight(&last).split_once('=').is_some_and(|(a, b)| a == b) || whole(&last, &rows) || unique(&last, &all.all).is_some_and(|v| v.iter().all(|g| tight(g).split_once('=').is_some_and(|(a, b)| a == b) || whole(g, &rows)));
    }
    let kind = if true_ {
        let g = &label.first()?.1;
        let of = screen(&all.all.first()?.of);
        format!("成り立つ（真）。どの大きさの正方行列 {who} でも（{g} を決める 4 つの等式 {of}{g}{of} = {of}、{g}{of}{g} = {g}、({of}{g})ᵀ = {of}{g}、({g}{of})ᵀ = {g}{of} から、積の順を保った計算で確かめました）")
    } else {
        "真か偽か、この方法では決められません".into()
    };
    Some((kind, notes))
}

/// 一般逆行列の文の行を、答えに替える。いつも成り立つ公式の行 $AA^+A=A$ は条件にならないので、一覧から外した文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if crate::implicit_maps::fragment() || !rows.iter().any(|r| r.contains(MARK)) && !src.contains(MARK) {
        return None;
    }
    // A⁺=(AᵀA)⁻¹Aᵀ は、A⁺ を決める行（列が一次独立なときの式）
    let decides = |l: &str| l.split_once('=').is_some_and(|(x, _)| tight(x).strip_suffix(MARK).is_some_and(single));
    let law = |l: &str| l.contains(MARK) && !decides(l) && !rows.iter().any(|r| r.trim() == l.trim()) && read(l.trim(), &[], params).is_some_and(|(kind, _)| kind.contains("（真）"));
    let kept: Vec<&str> = src.lines().filter(|l| !law(l)).collect();
    let changed = (kept.len() < src.lines().count()).then(|| kept.join("\n"));
    let src = changed.as_deref().unwrap_or(src);
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    for row in rows.iter_mut() {
        let own = row.trim().to_string();
        if crate::derivatives::answered(&own).is_some() {
            continue;
        }
        if let Some((kind, notes)) = read(&own, &lines, params) {
            *row = answer(Answer { kind, latex: String::new() });
            told_with(row, notes, Vec::new());
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Tok;

    #[test]
    fn pseudo_inverses_of_small_matrices() {
        for a in POOL {
            let g = pseudo(&a);
            let near = |x: &Mat, y: &Mat| x.iter().flatten().zip(y.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-9);
            let (ag, ga) = (product(&a, &g), product(&g, &a));
            assert!(near(&product(&ag, &a), &a) && near(&product(&ga, &g), &g) && near(&turned(&ag), &ag) && near(&turned(&ga), &ga), "{a:?}");
        }
    }

    #[test]
    fn marks_become_letters() {
        let mut n = Names { all: Vec::new(), letter: 'G' };
        assert_eq!(tight(&n.replaced("AA^(+)A=A").unwrap()), "AG_1A=A");
        assert_eq!(tight(&n.replaced("(A^(+))^(+)=A").unwrap()), "(A)=A");
        assert_eq!(tight(&n.replaced("(A^(T))^(+)=A^(+)").unwrap()), "(G_1)^(T)=G_1");
        assert_eq!(tight(&n.replaced("(AB)^(+)=B^(+)A^(+)").unwrap()), "G_2=G_3G_1");
        assert!(n.replaced("3^(+)").is_none());
        // 画面の字では Tok も
        assert!(matches!(Scan::new("G_1").unwrap().tok(0), Some(Tok::Var(v)) if v == "G1"));
    }
}
