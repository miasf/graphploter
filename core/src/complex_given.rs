//! 上の行を条件・文字の決め方にした複素数の文: $\lvert z\rvert=1$ の下の $\bar z=\frac1z$、$\lvert z\rvert=\lvert w\rvert=1$ の下の $\lvert zw\rvert=1$、
//! $z=re^{i\theta}$ の下の $z^n=r^ne^{in\theta}$、$\omega^3=1,\ \omega\ne1$ の下の $\bar\omega=\omega^2$。
//!
//! [`crate::equation::compile_one`] が、今までの道の答えを受け取って [`settled`] に渡す。変えるのは次の行だけ:
//!
//! - 誤り・決められない行: 上の行（と、行の中の「条件 ⇒」）の下で、真か偽かを答える
//! - 条件を見ないで「偽」と答えた行: 条件の下の答えに
//! - 図を描いた行（$\lvert z\rvert=1$ は円）: 図はそのまま。条件の下でいつも成り立つなら種類の文で、成り立たないなら注で言う
//!
//! 確かめ方:
//!
//! | 段 | 方法 |
//! |---|---|
//! | [`ring`] | $z$ と $\bar z$ を別の文字と見た多項式にし、条件と結論の否定が同時に成り立たないことをグレブナー基底で示す |
//! | [`shapes`] | $\lvert z\rvert=r$ を $z=re^{i\theta}$ と置く・上の行の決め方を入れて、実数の文字の恒等式にする |
//! | [`bounds`] | 円・円板の上の、三角不等式の上下からの評価 |
//! | [`slack`] | 大きい側 − 小さい側が、条件で正になる式の積になる不等式 |
//! | [`angles`] | $\operatorname{Arg}$・$\operatorname{Log}$ と主値の累乗: 角の和が $(-\pi,\pi]$ に入るか |
//! | [`points`] | 条件を満たす点を入れて、反例を探す |
//! | [`functions`] | 決めていない正則関数 $f$ の入った、$f$ について 1 次の公式（$f=e^{\lambda z}$ を入れて比べる） |
//! | [`gamma`] | ガンマ関数・三角関数の積の恒等式、部分分数・無限積 |
//! | [`quantified`] | ∀ を省いた、文字の残る周回積分・留数・級数 |
//! | [`operators`] | 微分の作用素だけの等式 $\partial_{\bar z}=\frac12(\partial_x+i\partial_y)$ |
//!
//! 条件を満たす値によって変わる文・どちらとも示せない文は、真とも偽とも言わない

use std::cell::Cell;

use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel};

mod angles;
mod bounds;
pub(crate) mod bare_partials;
pub(crate) mod functions;
pub(crate) mod cross_ratio;
mod gamma;
pub(crate) mod operators;
mod points;
mod quantified;
mod ring;
mod shapes;
mod slack;

/// 条件・結論の 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone)]
struct Atom {
    l: Expr,
    sign: Sign,
    r: Expr,
}

impl Atom {
    fn map(&self, f: &dyn Fn(&Expr) -> Expr) -> Atom {
        Atom { l: f(&self.l), sign: self.sign, r: f(&self.r) }
    }
}

/// 文字の動く範囲
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Complex,
    /// 複素数でも実数でもよい文字（$\lvert a\rvert=1$ の a）: 真は複素数で示し、反例は実数で探す
    Either,
    Real,
    Positive,
    /// 自然数
    Whole,
    /// 整数（$n\in\mathbb Z$ の行のある文字）
    Integer,
}

#[derive(Debug, Clone)]
struct Letter {
    name: String,
    kind: Kind,
}

/// 調べる文
struct Ask<'a> {
    given: Vec<Atom>,
    claim: Vec<Atom>,
    letters: Vec<Letter>,
    params: &'a Params,
    /// 使った上の行の数
    rows: usize,
    /// 行の中に「条件 ⇒」があるか
    implied: bool,
}

impl Ask<'_> {
    fn of(&self, wanted: impl Fn(Kind) -> bool) -> Vec<&str> {
        self.letters.iter().filter(|l| wanted(l.kind)).map(|l| l.name.as_str()).collect()
    }

    fn kind(&self, n: &str) -> Option<Kind> {
        self.letters.iter().find(|l| l.name == n).map(|l| l.kind)
    }

    fn list(&self) -> String {
        self.letters.iter().map(|l| crate::expand::screen_name(&l.name)).collect::<Vec<_>>().join("、")
    }

    /// 「上の 2 行」「条件」
    fn given_text(&self) -> String {
        match (self.rows, self.implied) {
            (0, _) => "条件".into(),
            (1, false) => "上の行".into(),
            (1, true) => "上の行と条件".into(),
            (n, false) => format!("上の {n} 行"),
            (n, true) => format!("上の {n} 行と条件"),
        }
    }
}

/// 調べた答え
enum Found {
    /// いつも成り立つ。確かめ方
    True(String),
    /// 成り立たない。反例の点
    False(String),
    /// 条件の無い公式の、成り立たない値（番号の文字・偏角の合同式）
    Broken(String),
    /// 条件を満たすどの値でも成り立たない
    Never,
    /// 条件を満たす値で変わる。成り立つ点と、成り立たない点
    Varies(String, String),
    /// 条件を同時に満たす値が無い
    Empty,
}

/// 今までの道の答え
#[derive(Clone, Copy, PartialEq)]
enum Before {
    Open,
    Figure,
    False,
    True,
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// 今までの道の答え `read` を、上の行の条件の下の答えに。変えることが無ければ `read` のまま
pub(crate) fn settled(source: &str, params: &Params, read: Result<Plot, String>, judge: &dyn Fn(&str) -> Result<Plot, String>) -> Result<Plot, String> {
    if BUSY.get() {
        return read;
    }
    if let Some(text) = angles::some_turn(source, read.is_err()) {
        if crate::expand::isolated(|| judge(&text).is_ok() && crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立"))) {
            crate::expand::clear_kind();
            crate::expand::clear_notes();
            return judge(&text);
        }
    }
    // $1+\omega+\cdots+\omega^{n-1}$ は、等比の和
    let summed = dotted(source).or_else(|| barred(source));
    let source = summed.as_deref().unwrap_or(source);
    // 宣言で実部・虚部に書き直した行は、書いたままの文で
    let given_line = crate::declare::given_line(source).filter(|_| told_kind(source));
    let source = given_line.as_deref().unwrap_or(source);
    if let Some(done) = logical(source, params, &read, judge) {
        return done.unwrap_or(read);
    }
    if !wanted(source) {
        return read;
    }
    let kind = read.as_ref().map_or_else(|_| String::new(), |p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
    let notes = crate::expand::notes().join(" ");
    // 数か四元数か決まっていない文字は、複素数とも読まない
    if kind.contains("四元数") {
        return read;
    }
    let before = if read.is_err() || kind.contains("のときだけ成り立つ") || ["決められません", "値では成り立つ", "複素数では成り立つ"].iter().any(|w| kind.contains(w)) {
        Before::Open
    } else if kind.contains("（偽）") {
        Before::False
    } else if kind.contains("（真）") {
        Before::True
    } else if (kind.contains("陰関数") || kind.contains("不等式の領域") || (kind.contains("連立方程式") || kind.contains(" = f(")) && told_kind(source)) && !notes.contains("成り立つ") && !notes.contains("恒等式") {
        Before::Figure
    } else {
        return read;
    };
    struct Free;
    impl Drop for Free {
        fn drop(&mut self) {
            BUSY.set(false);
        }
    }
    BUSY.set(true);
    let _free = Free;
    let Some((kind, truth, used)) = crate::expand::isolated(|| find(source, params, (before, &kind), judge)) else { return read };
    crate::expand::note_params(&used);
    if before == Before::Figure && !kind.contains("両辺の値があるどの複素数") {
        // 図は今までのまま
        match truth {
            Some(true) => crate::expand::set_kind(format!("{kind}。図は、この行の式だけを満たす点")),
            _ => crate::expand::add_note(&format!("{kind}。図は、この行の式を満たす点")),
        }
        return read;
    }
    crate::expand::clear_kind();
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    Ok(Plot::Multi(Vec::new()))
}

/// 見る行か: 関係が 1 つ以上あって、量化・集合・論理の記号が無い
fn wanted(source: &str) -> bool {
    source.contains(['=', '≠', '<', '>', '≤', '≥'])
        && !source.contains(['⦃', '⟦', '∨', '¬', '⇔', '∈', '∣', '…', '∅', '≈', '\n', '∪', '∩'])
        && !["@forall(", "@exists(", "@unique(", "@derived(", "vec_", "@grad", "@det", "@tr"].iter().any(|w| source.contains(w))
}

/// 教科書の $1+u+u^2+\cdots+u^{n-1}$ を `@sum(k,0,n-1) u^(k)` に。ほかの … は None
fn dotted(source: &str) -> Option<String> {
    if source.matches('…').count() != 1 {
        return None;
    }
    let t: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    let (head, tail) = t.split_once("+…+")?;
    let head = head.strip_prefix("1+")?;
    let u = crate::views::set_of_sets::split(head, |c| c == '+').first()?.to_string();
    let rest: String = crate::views::set_of_sets::split(head, |c| c == '+').iter().enumerate().map(|(k, _)| if k == 0 { u.clone() } else { format!("+{u}^({})", k + 1) }).collect();
    let letter = crate::generic::Scan::new(&u)?.len_tokens() == 1;
    let after = tail.strip_prefix(&format!("{u}^("))?;
    let (end, rest_of) = after.split_once(')')?;
    (letter && rest == head && !end.contains('(') && rest_of.starts_with('=')).then(|| format!("@sum(k,0,{end}) {}^(k) {rest_of}", if u.len() == 1 { u.clone() } else { format!(" {u}") }))
}

/// 画面が 1 つの名前 `{bar_z2}` にした $\bar z_2$（平均の記号と同じ書き方）を、共役 `conj(z_2)` に
fn barred(text: &str) -> Option<String> {
    let mut out = text.to_string();
    while let Some(at) = ["{bar_z", "{bar_w"].iter().find_map(|h| out.find(h)) {
        let end = at + out[at..].find('}')?;
        let name = out[at + "{bar_".len()..end].to_string();
        if !name[1..].chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        out.replace_range(at..=end, &format!(" conj({})", crate::generic::body::written(&name)));
    }
    (out != text).then_some(out)
}

type Done = Result<Plot, String>;

/// 論理の記号のある、複素数の文字だけの文 $zw=0\Rightarrow z=0\lor w=0$・$\lvert z\rvert=1\Leftrightarrow z\bar z=1$: どの複素数でもの文として。
/// 図のある行は、図のまま注に書く。この形でなければ None、決まらなければ `Some(None)`
fn logical(source: &str, params: &Params, read: &Done, judge: &dyn Fn(&str) -> Done) -> Option<Option<Done>> {
    if !source.contains(['∨', '⇔']) || source.contains(['@', '⦃', '⟦', '∈', '…', '∣', '∪', '∩', ';', ',']) {
        return None;
    }
    let f = formula(source)?;
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    names.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n));
    names.sort();
    names.dedup();
    let told = |n: &String| crate::letter_kinds::declared(n).filter(|k| number(*k));
    let plane = |n: &String| n.starts_with(['z', 'w']) && n[1..].chars().all(|c| c.is_ascii_digit()) || told(n).is_some();
    if names.is_empty() || names.len() > 2 || !names.iter().all(plane) {
        return None;
    }
    let kind = crate::expand::kind_label().unwrap_or_default();
    let figure = read.as_ref().is_ok_and(|p| (kind.clone() + &p.kind_label()).contains("領域")) && !crate::expand::notes().iter().any(|n| n.contains("成り立つ"));
    let complex = ["conj(", "abs(", "Re ", "Re(", "Im ", "Im(", "i"].iter().any(|w| source.contains(w));
    if !(read.is_err() || figure && (complex || names.iter().all(|n| told(n).is_some()))) {
        return None;
    }
    let heads: String = names.iter().map(|n| format!("@forall({}∈{}) ", crate::generic::body::written(n), home(n))).collect();
    let text = format!("{heads}({source})");
    let mut kind = String::new();
    let plot = crate::expand::isolated(|| {
        let plot = judge(&text);
        kind = crate::expand::kind_label().unwrap_or_default();
        plot
    });
    let list = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    if plot.is_err() || !kind.starts_with("成り立") {
        return Some(None);
    }
    if figure {
        crate::expand::add_note(&if kind.starts_with("成り立つ") { format!("どの複素数 {list} でも成り立つ（真）") } else { format!("いつでも成り立つ文ではない（偽）{}", kind.trim_start_matches("成り立たない（偽）")) });
        return Some(None);
    }
    crate::expand::clear_kind();
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    crate::expand::add_note(&if names.iter().all(|n| home(n) == "ℂ") { format!("{list} は、どの複素数でもと読みました") } else { format!("宣言の行のとおり、{list} のどの値でもと読みました") });
    Some(Some(plot))
}

/// 宣言した文字の集合。宣言の無い $z$・$w$ は複素数
fn home(n: &str) -> &'static str {
    use crate::letter_kinds::Kind as Sheet;
    match crate::letter_kinds::declared(n) {
        Some(Sheet::Real) => "ℝ",
        Some(Sheet::Integer) => "ℤ",
        Some(Sheet::Natural) => "ℕ",
        _ => "ℂ",
    }
}

/// 数の種類か
fn number(k: crate::letter_kinds::Kind) -> bool {
    k.real() || k == crate::letter_kinds::Kind::Complex
}

/// 宣言の行で種類の決まった文字か、ほかの行で複素数と決まった文字を使う文か
fn told_kind(source: &str) -> bool {
    let own = crate::declare::given_line(source);
    crate::generic::Scan::new(own.as_deref().unwrap_or(source)).is_some_and(|s| s.names().iter().any(|n| crate::letter_kinds::is_complex(n) || crate::letter_kinds::declared(n).is_some_and(number)))
}

fn formula(text: &str) -> Option<Formula> {
    crate::views::complex_sets::written(|| crate::parser::parse_formula(text, &crate::expand::names())).ok()
}

/// 「かつ」と連鎖を、2 つの式の関係に分ける
fn atoms(f: &Formula) -> Option<Vec<Atom>> {
    Some(match f {
        Formula::And(v) => v.iter().map(atoms).collect::<Option<Vec<_>>>()?.concat(),
        Formula::Ne(l, r) => vec![Atom { l: l.clone(), sign: Sign::Ne, r: r.clone() }],
        Formula::Chain(Chain { exprs, rels, .. }) if !rels.is_empty() => exprs
            .windows(2)
            .zip(rels)
            .map(|(e, rel)| {
                let sign = match rel {
                    Rel::Eq => Sign::Eq,
                    Rel::Lt => Sign::Lt,
                    Rel::Le => Sign::Le,
                    Rel::Gt => Sign::Gt,
                    Rel::Ge => Sign::Ge,
                };
                Atom { l: e[0].clone(), sign, r: e[1].clone() }
            })
            .collect(),
        _ => return None,
    })
}

/// 関数を決める行 $f(z)=z^2+1$・$C(t)=2e^{it}$・$u(x,y)=\dots$ か。条件ではなく、使う所で式に開く
fn defines_function(text: &str) -> bool {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(text) else { return false };
    let Some(end) = (matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::LParen)).then(|| s.close(1)).flatten() else { return false };
    (2..end).all(|k| matches!(s.tok(k), Some(Tok::Var(_) | Tok::Comma))) && s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq))
}

/// 行の条件（コンマで並べた行も）
fn row(text: &str) -> Option<Vec<Atom>> {
    if !wanted(text) || text.contains('⇒') || text.contains('\'') || defines_function(text) {
        return None;
    }
    let parts = crate::views::set_of_sets::split(text, |c| c == ',');
    let all = parts.iter().map(|p| atoms(&formula(p)?)).collect::<Option<Vec<_>>>()?.concat();
    (!all.is_empty()).then_some(all)
}

/// 式の中の、値の決まっていない文字
fn free(e: &Expr, params: &Params) -> Vec<String> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let mut moving = crate::discrete::moving::letters(e);
    // ∮ の文字
    let paths = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Op { op, args } = x {
            if let ("intset", Some(Expr::Var(z))) = (op.as_str(), args.first()) {
                paths.borrow_mut().push(z.clone());
            }
        }
        None
    });
    moving.extend(paths.into_inner());
    names.retain(|n| !moving.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
    names
}

fn letters_of(all: &[Atom], params: &Params) -> Vec<String> {
    let mut out: Vec<String> = all.iter().flat_map(|a| [&a.l, &a.r]).flat_map(|e| free(e, params)).collect();
    out.sort();
    out.dedup();
    out
}

/// 関数 `f` に当てはまる節の中に出てくる文字
fn inside(all: &[Atom], hit: &dyn Fn(&Expr) -> bool, params: &Params) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    for e in all.iter().flat_map(|a| [&a.l, &a.r]) {
        let _ = e.rewrite(&|x| {
            if hit(x) {
                found.borrow_mut().extend(free(x, params));
            }
            None
        });
    }
    found.into_inner()
}

/// 名前の読み方。式の中の使われ方（共役・実部・絶対値・大小）と、ふつうの使い分けから
fn kinds(names: &[String], all: &[Atom], real: &[String], params: &Params) -> Vec<Letter> {
    use crate::functions::Func;
    let call = |fs: &'static [Func]| move |x: &Expr| matches!(x, Expr::Call(f, _) if fs.contains(f));
    let wrapped = inside(all, &call(&[Func::Conj, Func::Re, Func::Im, Func::Arg]), params);
    let sized = inside(all, &call(&[Func::Abs]), params);
    let angles = inside(all, &call(&[Func::Sin, Func::Cos, Func::Tan]), params);
    // 大小を書いた文字は実数（|a|<1 の a は複素数でもよい）
    let ordered: Vec<String> = all.iter().filter(|a| !matches!(a.sign, Sign::Eq | Sign::Ne)).flat_map(|a| [&a.l, &a.r]).filter_map(|e| if let Expr::Var(n) = e { Some(n.clone()) } else { None }).collect();
    let positive = |n: &str| all.iter().any(|a| matches!((&a.l, a.sign, &a.r), (Expr::Var(m), Sign::Gt, Expr::Num(v)) | (Expr::Num(v), Sign::Lt, Expr::Var(m)) if m == n && *v >= 0.0) || matches!((&a.l, a.sign, &a.r), (Expr::Call(Func::Abs, _), Sign::Eq, Expr::Var(m)) | (Expr::Var(m), Sign::Eq, Expr::Call(Func::Abs, _)) if m == n));
    let plane = |n: &str| {
        let base = n.trim_end_matches(|c: char| c.is_ascii_digit());
        matches!(base, "z" | "w" | "zeta" | "omega")
    };
    let logs = inside(all, &call(&[Func::Ln]), params);
    // Re s>1 の s は、ふだん実数の名前でも複素数
    let direct: Vec<&String> = all.iter().flat_map(|a| [&a.l, &a.r]).filter_map(|e| match e {
        Expr::Call(Func::Re | Func::Im | Func::Arg, x) => x.first().and_then(|x| if let Expr::Var(n) = x { Some(n) } else { None }),
        _ => None,
    }).collect();
    let complex = names.iter().any(|n| plane(n)) || !logs.is_empty() || !wrapped.is_empty() || !inside(all, &|x| matches!(x, Expr::Op { op, .. } if op == "intset") || matches!(x, Expr::Binder { op, .. } if op == "res"), params).is_empty();
    names
        .iter()
        .map(|n| {
            let has = |v: &[String]| v.contains(n);
            use crate::letter_kinds::Kind as Sheet;
            let kind = match n.as_str() {
                // シートの行が決めた種類（letter_kinds.rs）が先
                n if matches!(crate::letter_kinds::of(n), Some(Sheet::Complex)) => Kind::Complex,
                n if matches!(crate::letter_kinds::of(n), Some(Sheet::Natural)) => Kind::Whole,
                n if matches!(crate::letter_kinds::of(n), Some(Sheet::Integer)) => Kind::Integer,
                n if matches!(crate::letter_kinds::declared(n), Some(Sheet::Real)) => if crate::letter_kinds::positive_or(n, false) { Kind::Positive } else { Kind::Real },
                n if direct.iter().any(|d| *d == n) => Kind::Complex,
                n if positive(n) && !plane(n) => Kind::Positive,
                "n" | "m" | "k" | "j" | "l" | "N" => Kind::Whole,
                "r" | "R" | "rho" | "varrho" => Kind::Positive,
                "x" | "y" | "t" | "s" | "theta" | "phi" | "varphi" | "psi" | "tau" | "epsilon" | "varepsilon" | "delta" => Kind::Real,
                n if has(&ordered) || has(real) && !plane(n) => Kind::Real,
                n if plane(n) => Kind::Complex,
                _ if has(&wrapped) => Kind::Complex,
                _ if has(&angles) => Kind::Real,
                _ if has(&sized) || complex => Kind::Either,
                _ => Kind::Real,
            };
            Letter { name: n.clone(), kind }
        })
        .collect()
}

/// 名前を決めた行 $z=re^{i\theta}$（右辺に自分の入らない、文字 1 つの左辺）
fn definition(all: &[Atom]) -> Option<(&str, &Expr)> {
    match all {
        [Atom { l: Expr::Var(n), sign: Sign::Eq, r }] if !r.uses_var(n) => Some((n, r)),
        _ => None,
    }
}

/// 行の一部（「かつ」の片方・≠ の否定する前の文）なら、その行の番号。自分の行と下の行を条件にしない
pub(crate) fn part_of<T: AsRef<str>>(lines: &[T], source: &str) -> Option<usize> {
    let plain = |t: &str| crate::views::set_of_sets::bare(t).chars().filter(|c| !c.is_whitespace()).map(|c| if c == '≠' { '=' } else { c }).collect::<String>();
    let own = plain(source);
    lines.iter().position(|l| {
        let l = l.as_ref();
        plain(l) == own || crate::views::set_of_sets::split(crate::views::set_of_sets::bare(l), |c| matches!(c, '∧' | '∨' | '⇒' | '⇔')).iter().any(|p| plain(p) == own)
    })
}

fn find(source: &str, params: &Params, (before, kind_before): (Before, &str), judge: &dyn Fn(&str) -> Result<Plot, String>) -> Option<(String, Option<bool>, Vec<String>)> {
    let plain = |kind: String, t: bool| Some((kind, Some(t), Vec::new()));
    let verdict = |text: &str| {
        let mut kind = String::new();
        let fine = crate::expand::isolated(|| {
            let plot = judge(text);
            kind = plot.as_ref().map_or_else(|_| String::new(), |p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
            plot.is_ok()
        });
        fine.then_some(kind)
    };
    if matches!(before, Before::Open | Before::Figure | Before::False) && source.contains("gamma") || source.contains('∞') && matches!(before, Before::Open | Before::Figure) {
        // 図のある行の「偽」は、図のまま
        if let Some((t, kind)) = gamma::row(source, params, &verdict) {
            if !t && before == Before::Figure {
                return plain(kind.replace("成り立たない（偽）。", "恒等式としては偽。"), t);
            }
            return plain(kind, t);
        }
    }
    // $\sum_{k=0}^{n-1}e^{2\pi ik/n}=0$ は、n = 1 だけが外れる
    let from_two = |text: &str| {
        let only = formula(text).and_then(|f| atoms(&f)).is_some_and(|f| letters_of(&f, params) == ["n"]);
        let holds = |low: u32| verdict(&format!("@forall(n∈ℕ) (n>={low}⇒{text})")).is_some_and(|k| k.starts_with("成り立つ（真）"));
        (only && text.contains("@sum(") && text.contains("pi") && !text.contains('∞') && holds(2)).then(|| "成り立つ（真）。2 以上のどの整数 n でも（n = 1 では、項が 1 つなので成り立ちません）".to_string())
    };
    if kind_before.contains("反例: n = 1 のとき") {
        if let Some(kind) = from_two(source) {
            return plain(kind, true);
        }
    }
    if before == Before::True && !source.contains("@sum(") {
        return None;
    }
    let sheet = crate::expand::current_defs();
    let lines = sheet.views.lines();
    let modulo = angles::modulo(source);
    let before = if modulo.is_some() { Before::Open } else { before };
    let end = lines.iter().position(|l| l.trim() == source.trim() || l.contains('…') && dotted(l.trim()).is_some_and(|d| d == source) || l.contains("{bar_") && barred(l.trim()).is_some_and(|d| d == source)).or_else(|| part_of(&lines, source)).unwrap_or(lines.len());
    let end = if end > 0 && lines[end - 1].contains(['∧', '∨', '⇔']) && part_of(&lines[end - 1..end], source).is_some() { end - 1 } else { end };
    let lines: Vec<String> = lines[..end].iter().map(|l| barred(l).unwrap_or_else(|| l.to_string())).collect();
    let above: Vec<(String, Vec<Atom>)> = lines.iter().filter_map(|l| Some((l.trim().to_string(), row(l.trim())?.iter().map(|a| a.map(&crate::judge::induction::opened)).collect::<Vec<Atom>>()))).collect();
    let text = modulo.as_deref().unwrap_or(source);
    let text_of = text;
    let parts = crate::views::set_of_sets::split(text, |c| c == '⇒');
    let (own_given, claim_text) = match parts.as_slice() {
        [claim] => (Vec::new(), *claim),
        [given, claim] => (row(crate::views::set_of_sets::bare(given))?.iter().map(|a| a.map(&crate::judge::induction::opened)).collect(), *claim),
        _ => return None,
    };
    // 自分で決めた関数 f(z)=… は、式に開く
    let unfold = |v: Vec<Atom>| -> Vec<Atom> { v.iter().map(|a| a.map(&crate::judge::induction::opened)).collect() };
    let bare_claim = row(crate::views::set_of_sets::bare(claim_text))?;
    let claim = unfold(bare_claim.clone());
    // 自分で決めた関数を使う文か
    let unfolded = bare_claim.iter().zip(&claim).any(|(a, b)| a.l != b.l || a.r != b.r);
    // この行が名前を決める行なら、読まない
    let told = |n: &str| above.iter().any(|(_, a)| if let Some((m, _)) = definition(a) { m == n } else { before == Before::Open && letters_of(&claim, params).iter().all(|n| letters_of(a, params).contains(n)) });
    if own_given.is_empty() && definition(&claim).is_some_and(|(n, _)| !told(n)) {
        return None;
    }
    let mut given = own_given.clone();
    let (mut claim, mut names) = (claim, Vec::new());
    names.extend(letters_of(&claim, params));
    names.extend(letters_of(&given, params));
    let mut used = vec![false; above.len()];
    while let Some(k) = (0..above.len()).find(|&k| !used[k] && letters_of(&above[k].1, params).iter().any(|n| names.contains(n))) {
        used[k] = true;
        names.extend(letters_of(&above[k].1, params));
    }
    let rows = used.iter().filter(|u| **u).count();
    if rows > 8 || names.is_empty() {
        return None;
    }
    // 名前を決めた行は、式に入れる
    let mut defs: Vec<(String, Expr)> = Vec::new();
    let mut plain_rows: Vec<&str> = Vec::new();
    let mut said_defs: Vec<(String, String)> = Vec::new();
    for (k, (line, all)) in above.iter().enumerate().filter(|(k, _)| used[*k]) {
        let _ = k;
        match definition(all) {
            Some((n, r)) if !defs.iter().any(|d| d.0 == n) && !defs.iter().any(|d| r.uses_var(&d.0) && d.1.uses_var(n)) => {
                defs.push((n.to_string(), r.clone()));
                said_defs.push((n.to_string(), line.split_once('=').map_or(String::new(), |(_, r)| r.trim().to_string())));
            }
            _ => {
                given.extend(all.iter().cloned());
                plain_rows.push(line);
            }
        }
    }
    // p=2i+3j は、ベクトルか四元数の書き方
    if said_defs.iter().any(|(_, r)| !r.contains(['^', '@']) && crate::parser::parse(r).is_ok_and(|e| crate::parser::uses_i(&e) && (e.uses_var("j") || e.uses_var("k")))) {
        return None;
    }
    // 図を描く行 x=1 などの座標の値は、条件の行ではない
    if before == Before::Figure && !defs.is_empty() && defs.iter().any(|d| matches!(d.0.as_str(), "x" | "y") || d.1.uses_var("x") != d.1.uses_var("y") && matches!(d.1, Expr::Num(_))) {
        return None;
    }
    // $z=x+iy$ の下の $z^2=x^2-y^2+2ixy$ は、決めた名前と右辺の文字の両方がある主張。$\lvert z-1\rvert=\lvert z+i\rvert$ は、点の集合の式
    let mixed = {
        let own = letters_of(&claim, params);
        defs.iter().any(|d| own.contains(&d.0) && free(&d.1, params).iter().any(|n| own.contains(n)))
    };
    let unopened = claim.clone();
    for _ in 0..4 {
        let put = |e: &Expr| e.substitute(&|n: &str| defs.iter().find(|d| d.0 == n).map(|d| d.1.clone()));
        given = given.iter().map(|a| a.map(&put)).collect();
        claim = claim.iter().map(|a| a.map(&put)).collect();
    }
    // 宣言した複素数の文で、どの文字も両辺にあるもの（$z\in\mathbb C$ の下の $\lvert z\rvert^2=z^2$）は、図の行でも、いつも成り立つかを注に書く
    let told_all = told_kind(source) && letters_of(&claim, params).iter().all(|n| crate::letter_kinds::declared(n).is_some_and(number));
    let spoken = told_kind(source) && claim.iter().all(|a| {
        let sides = [free(&a.l, params), free(&a.r, params)];
        let mut all = sides.concat();
        all.sort();
        all.dedup();
        !all.is_empty() && all.iter().all(|n| sides.iter().all(|s| s.contains(n))) && !matches!(a.l, Expr::Var(_))
    });
    if rows == 0 && own_given.is_empty() && before != Before::Open && !unfolded && !spoken && !(told_all && (claim.iter().all(|a| a.sign != Sign::Eq) && names.len() <= 2)) {
        return None;
    }
    let every: Vec<Atom> = given.iter().chain(&claim).cloned().collect();
    // ω = z dx∧dy は微分形式
    if letters_of(&every, params).iter().any(|n| sheet.views.is_form(n)) {
        return None;
    }
    // $w=u+iv$ の u・v は実数
    let real: Vec<String> = defs.iter().filter(|d| crate::parser::uses_i(&d.1)).flat_map(|d| free(&d.1, params)).collect();
    let letters = kinds(&letters_of(&every, params), &every, &real, params);
    if letters.len() > 6 {
        return None;
    }
    let ask = Ask { given, claim, letters, params, rows, implied: !own_given.is_empty() };
    // 実数だけの文は、今までの段に任せる
    if !concerns(&ask, before) {
        return None;
    }
    let reached: Vec<String> = {
        let mut out = Vec::new();
        for f in [formula(text)].into_iter().flatten() {
            out.extend(crate::expand::reached_by(&f, params));
        }
        out
    };
    let text = |own: &str| -> Option<String> {
        // 判定に渡す文。決めた名前・番号の文字のあるもの、3 つ以上の文字のあるものは渡さない
        let stated = ask.letters.iter().all(|l| crate::letter_kinds::declared(&l.name).is_some_and(number));
        if ask.letters.len() > 2 || !stated && ask.letters.iter().any(|l| matches!(l.kind, Kind::Whole | Kind::Integer)) || source.contains('@') && !(source.contains("@sum(") && source.contains('∞') && ask.letters.len() == 1) {
            return None;
        }
        let planes = ask.of(|k| matches!(k, Kind::Complex | Kind::Either)).len();
        if planes == 0 && !stated || planes > 1 && (source.contains('/') || plain_rows.iter().any(|r| r.contains('/')) || source.contains(['<', '>', '≤', '≥'])) {
            return None;
        }
        let heads: String = ask.letters.iter().map(|l| format!("@forall({}∈{}) ", crate::generic::body::written(&l.name), match l.kind {
            Kind::Complex | Kind::Either => "ℂ",
            Kind::Positive => "(0,∞)",
            Kind::Integer => "ℤ",
            Kind::Whole => "ℕ",
            Kind::Real => "ℝ",
        })).collect();
        // 決めた名前は、式に置き換える
        let put = |t: &str| (0..3).try_fold(t.to_string(), |t, _| said_defs.iter().try_fold(t, |t, (n, r)| gamma::renamed(&t, n, &format!("({r})"))));
        let own = &put(own)?;
        let plain_rows: Vec<String> = plain_rows.iter().map(|r| put(r)).collect::<Option<_>>()?;
        let mut conditions: Vec<String> = plain_rows.iter().flat_map(|r| crate::views::set_of_sets::split(r, |c| c == ',')).map(|r| format!("({r})")).collect();
        if let [g, _] = parts.as_slice() {
            conditions.push(format!("({})", put(g)?));
        }
        let claims = crate::views::set_of_sets::split(own, |c| c == ',').iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧");
        let claims = if claims.matches('∧').count() == 0 { own.to_string() } else { claims };
        Some(if conditions.is_empty() { format!("{heads}{claims}") } else { format!("{heads}({}⇒{claims})", conditions.join("∧")) })
    };
    // $\omega=e^{2\pi i/n}$ の下の $1+\omega+\cdots+\omega^{n-1}=0$
    if before == Before::Open && !said_defs.is_empty() && ask.letters.len() == 1 && ask.letters[0].name == "n" {
        let put = (0..3).try_fold(text_of.to_string(), |t, _| said_defs.iter().try_fold(t, |t, (n, r)| gamma::renamed(&t, n, &format!("({r})"))));
        if let Some(kind) = put.and_then(|t| from_two(&t)) {
            return plain(kind, true);
        }
    }
    if let Some(kind) = (before != Before::Figure).then(|| primitive(&defs, &unopened, params)).flatten() {
        return plain(kind, true);
    }
    let found = decide(&ask, modulo.is_some(), before, &|| {
        let kind = verdict(&text(claim_text)?)?;
        if kind.starts_with("成り立つ（真）") {
            return Some(Found::True(if ask.of(|k| matches!(k, Kind::Complex | Kind::Either)).is_empty() { "宣言した範囲の全部で確かめました" } else { "実部と虚部に分けて確かめました" }.into()));
        }
        // 級数は、収束しない点も反例
        let why = kind.strip_prefix("成り立たない（偽）。反例: ").filter(|_| source.contains("@sum("))?;
        Some(Found::False(why.split('（').next().unwrap_or(why).trim().to_string()))
    });
    // 今までの「偽」が条件を見ない反例なら、残さない
    let doubt = || (before == Before::False && kind_before.contains("反例: ") && !source.contains('@') && !ask.given.is_empty() && ask.rows > 0 && ask.letters.iter().any(|l| matches!(l.kind, Kind::Complex | Kind::Either))).then(|| ("真か偽か、この方法では決められません（上の行を満たす反例は見つかりませんでした）".to_string(), None, reached.clone()));
    // $T(T(z))=z$ は、T を式に開く前の文字 z が両辺にある主張
    let stated = unfolded && before == Before::Open && bare_claim.iter().all(|a| {
        let (mut l, mut r) = (free(&a.l, params), free(&a.r, params));
        l.sort();
        r.sort();
        !l.is_empty() && l == r
    });
    let Some(found) = found else {
        return doubt();
    };
    // 種類の一部だけを動く文字（z∈ℂ∖{0}・n は素数）・条件として読めなかった行のある文字では、反例が条件に合うか分からない
    if !matches!(found, Found::True(_) | Found::Empty) && told_kind(source) {
        let own = |l: &str| crate::generic::Scan::new(l).is_none_or(|s| s.names().iter().any(|n| ask.letters.iter().any(|a| a.name == *n)));
        let unread = lines.iter().any(|l| !above.iter().any(|(a, _)| a == l.trim()) && !crate::letter_kinds::declares(l) && crate::parser::definition_head(l).is_none() && own(l));
        if unread || ask.letters.iter().any(|l| crate::letter_kinds::partial(&l.name)) {
            return None;
        }
        // スライダーの値で真偽の変わる図の行は、注の有り無しで下の行が揺れないように、注を付けない
        if before == Before::Figure && !reached.is_empty() {
            return None;
        }
    }
    // $1+\omega=\omega$ の並ぶ一覧の ω は、順序数（どの数でも満たせない）
    if matches!(found, Found::Empty) && ask.letters.len() == 1 && ask.letters[0].name == "omega" && crate::views::unbounded::ordinals::ours(source, params, &[]) {
        return None;
    }
    // 宣言した文字の「ならば」・≠ の文は、どの値でもの主張
    let whole_claim = told_kind(source) && (ask.implied || spoken || ask.claim.iter().all(|a| a.sign == Sign::Ne));
    if !matches!(found, Found::True(_) | Found::Empty | Found::Broken(_)) && !(ask.given.is_empty() && mixed) && !(before == Before::False && ask.rows > 0) && !stated && !claims(&ask) && !whole_claim {
        return None;
    }
    if before == Before::Figure && ask.given.is_empty() && !mixed && !spoken && !matches!(found, Found::True(_) | Found::Broken(_)) {
        return None;
    }
    // ふだん実数の名前を複素数と読んだら、そう書く
    let told = ask.letters.iter().find(|l| l.kind == Kind::Complex && matches!(l.name.as_str(), "s" | "t")).map(|l| format!("（{} は複素数と読みました）", l.name)).unwrap_or_default();
    Some(said(&ask, before, found)).map(|(k, t)| (k + &told, t, reached))
}

/// 条件から決まるかを聞いている文か: どの文字も、条件にあるか、両辺にある（$\lvert z\rvert=r$・$\lvert w-z\rvert=1$ の r・w は、値を決める文字）
fn claims(ask: &Ask) -> bool {
    let given = letters_of(&ask.given, ask.params);
    let every = ask.claim.iter().all(|a| {
        let (l, r) = (free(&a.l, ask.params), free(&a.r, ask.params));
        ask.letters.iter().all(|n| given.contains(&n.name) || l.contains(&n.name) == r.contains(&n.name))
    });
    every && (!ask.given.is_empty() || ask.letters.len() >= 2 || ask.rows > 0)
}

/// 複素数の文か: 複素数の記号（i・共役・実部・偏角・絶対値）があるか、文字が z・w・ω だけ。
/// 記号が無く x・y と並ぶ z は空間の座標で、図の行は図のまま
fn concerns(ask: &Ask, before: Before) -> bool {
    use crate::functions::Func;
    // 文字が全部、数の集合から取ると宣言してある文
    if !ask.letters.is_empty() && ask.letters.iter().all(|l| crate::letter_kinds::declared(&l.name).is_some_and(number)) {
        return true;
    }
    let kind = |want: &[Kind], x: &Expr| free(x, ask.params).iter().any(|n| ask.kind(n).is_some_and(|k| want.contains(&k)));
    let hit = Cell::new(false);
    for e in ask.given.iter().chain(&ask.claim).flat_map(|a| [&a.l, &a.r]) {
        let _ = e.rewrite(&|x| {
            hit.set(
                hit.get()
                    || match x {
                        Expr::Const(Constant::I) | Expr::Call(Func::Conj | Func::Re | Func::Im | Func::Arg, _) => true,
                        Expr::Call(Func::Abs, _) => kind(&[Kind::Complex], x) || ask.rows > 0 && kind(&[Kind::Either], x),
                        Expr::Op { op, .. } => op == "intset",
                        // 1 周の積分 ∫_0^{2π} は、条件の行があれば
                        Expr::Binder { op, .. } => op == "res" || op == "int" && ask.rows > 0,
                        _ => false,
                    },
            );
            None
        });
    }
    let space = ask.letters.iter().any(|l| matches!(l.name.as_str(), "x" | "y")) && !ask.letters.iter().any(|l| l.name.starts_with("omega") || l.name.starts_with("zeta"));
    let named = ask.letters.iter().any(|l| l.kind == Kind::Complex || l.kind == Kind::Either && ask.rows > 0);
    // $z^2+z+1=0$ の下の $z^3=1$ は、文字が 1 つの等式だけ。図の $w^2\le1$・$z=x$ は座標の式
    let roots = matches!(ask.letters.as_slice(), [l] if l.name != "w") && ask.given.iter().chain(&ask.claim).all(|a| matches!(a.sign, Sign::Eq | Sign::Ne));
    hit.get() || named && !space && (before != Before::Figure || roots || ask.implied)
}

/// 終わりの無い和・積があるか
fn has_endless(e: &Expr) -> bool {
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { args, .. } if args.iter().any(|a| a.infinity_sign().is_some())));
        None
    });
    hit.get()
}

fn has_number_side(a: &Atom, params: &Params) -> bool {
    free(&a.l, params).is_empty() || free(&a.r, params).is_empty()
}

/// $\omega=e^{2\pi i/n}$ の行の下の等式を、$\omega^n=1,\ \omega\ne1$（n は 2 以上）だけから示す
fn primitive(defs: &[(String, Expr)], claim: &[Atom], params: &Params) -> Option<String> {
    let [(name, r)] = defs else { return None };
    if free(r, params) != ["n"] {
        return None;
    }
    // n = 5・7・8 での値が e^{2πi/n}
    let root = [5.0, 7.0, 8.0].iter().all(|k| {
        let e = r.substitute(&|n: &str| (n == "n").then_some(Expr::Num(*k)));
        crate::discrete::complex_letters::value(&e, params).is_some_and(|(v, _)| (v - num_complex::Complex64::from_polar(1.0, std::f64::consts::TAU / k)).norm() < 1e-12)
    });
    let n = || Expr::Var("n".into());
    let w = || Expr::Var(name.clone());
    if !root {
        return None;
    }
    let given = vec![Atom { l: Expr::Bin(BinOp::Pow, Box::new(w()), Box::new(n())), sign: Sign::Eq, r: Expr::Num(1.0) }, Atom { l: w(), sign: Sign::Ne, r: Expr::Num(1.0) }];
    let claim: Vec<Atom> = claim.iter().map(|a| a.map(&|e| geometric(e, &given, params))).collect();
    let letters = vec![Letter { name: "n".into(), kind: Kind::Whole }, Letter { name: name.clone(), kind: Kind::Complex }];
    let ask = Ask { given, claim, letters, params, rows: 1, implied: false };
    ring::proved(&ask).map(|_| format!("成り立つ（真）。2 以上のどの整数 n でも（{0}ⁿ = 1 と {0} ≠ 1 から）", crate::expand::screen_name(name)))
}

/// 有限の等比の和 $\sum_{k=a}^bcu^k$ を、$u\ne1$ の条件の下の式に
fn geometric(e: &Expr, given: &[Atom], params: &Params) -> Expr {
    let apart = |u: &Expr| {
        let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
        given.iter().any(|a| a.sign == Sign::Ne && (a.l == *u && one(&a.r) || a.r == *u && one(&a.l)))
            || free(u, params).is_empty() && crate::discrete::complex_letters::value(u, params).is_some_and(|(v, _)| (v - 1.0).norm() > 1e-6)
    };
    e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        if op != "sum" || hi.infinity_sign().is_some() {
            return None;
        }
        let Expr::Bin(BinOp::Pow, u, k) = &**body else { return None };
        if !matches!(&**k, Expr::Var(v) if v == var) || u.uses_var(var) || !apart(u) {
            return None;
        }
        let one = Expr::Num(1.0);
        let up = |k: Expr| Expr::Bin(BinOp::Pow, u.clone(), Box::new(k));
        let end = match hi {
            Expr::Bin(BinOp::Sub, n, b) if **b == one => (**n).clone(),
            hi => crate::diff::add(hi.clone(), one.clone()),
        };
        Some(crate::diff::div(crate::diff::sub(up(end), up(lo.clone())), crate::diff::sub((**u).clone(), one)))
    })
}

fn decide(ask: &Ask, modulo: bool, before: Before, judge: &dyn Fn() -> Option<Found>) -> Option<Found> {
    if modulo {
        return angles::congruent(ask);
    }
    let mut closed = Ask {
        given: ask.given.clone(),
        claim: ask.claim.iter().map(|a| a.map(&|e| geometric(e, &ask.given, ask.params))).collect(),
        letters: ask.letters.clone(),
        params: ask.params,
        rows: ask.rows,
        implied: ask.implied,
    };
    if let Some(f) = quantified::decide(ask) {
        return Some(f);
    }
    let endless = ask.claim.iter().any(|a| [&a.l, &a.r].iter().any(|e| has_endless(e)));
    if endless {
        return judge();
    }
    // 先に反例を探す。反例があれば、確かめは要らない
    let mut seen = points::search(&closed);
    // $\lvert a\rvert=\lvert b\rvert=\lvert c\rvert=1,\ a+b+c=0$ は、実数では満たせない。複素数の文
    if seen.is_none() && closed.letters.iter().any(|l| l.kind == Kind::Either) {
        closed.letters.iter_mut().filter(|l| l.kind == Kind::Either).for_each(|l| l.kind = Kind::Complex);
        seen = points::search(&closed);
    }
    if let Some(points::Seen { broken: Some(no), kept }) = &seen {
        let values = closed.claim.iter().any(|a| (a.sign == Sign::Eq || before == Before::Figure) && has_number_side(a, ask.params));
        if ask.letters.is_empty() {
            return Some(Found::False(String::new()));
        }
        if values && !(ask.rows == 0 && ask.implied) && !(ask.given.is_empty() && ask.claim.iter().all(|a| a.sign == Sign::Ne)) {
            if ring::never(&closed) == Some(true) {
                return Some(Found::Never);
            }
            // 片側が数の等式は、次の条件のつもりかもしれないので、偽と言い切らない
            return kept.as_ref().filter(|_| before != Before::Figure).map(|yes| Found::Varies(yes.clone(), no.clone()));
        }
        return Some(if kept.is_none() && ring::never(&closed) == Some(true) { Found::Never } else { Found::False(no.clone()) });
    }
    let sure = angles::proved(&closed).or_else(|| ring::proved(&closed)).or_else(|| shapes::proved(&closed)).or_else(|| bounds::proved(&closed)).or_else(|| slack::proved(&closed)).map(Found::True).or_else(judge)?;
    // 条件を満たす点が見つからなければ、真とは言わない
    if seen.is_none() && !ask.given.is_empty() {
        return (ring::empty(&closed) == Some(true)).then_some(Found::Empty);
    }
    Some(sure)
}

fn said(ask: &Ask, before: Before, found: Found) -> (String, Option<bool>) {
    let list = ask.list();
    let conditioned = !ask.given.is_empty();
    let given = ask.given_text();
    let defined = ask.rows > 0;
    match found {
        Found::True(how) => {
            let whom = match (list.is_empty(), conditioned) {
                (true, _) => String::new(),
                (_, true) => format!("。{given}を満たし、両辺が決まるどの {list} でも"),
                (_, false) => format!("。両辺が決まるどの {list} でも"),
            };
            (format!("成り立つ（真）{whom}（{how}）"), Some(true))
        }
        Found::Broken(at) => (format!("成り立たない（偽）。反例: {at}"), Some(false)),
        Found::False(at) if before == Before::Figure && !conditioned && !defined => (format!("どの {list} でも成り立つ式としては偽: {at} では成り立ちません"), Some(false)),
        Found::False(at) if before == Before::Figure => (format!("{given}の下では偽: {at}"), Some(false)),
        Found::Never if before == Before::Figure => (format!("{given}の下では偽: {given}を満たすどの {list} でも成り立ちません"), Some(false)),
        Found::False(at) if at.is_empty() => ("成り立たない（偽）".into(), Some(false)),
        Found::False(at) => (format!("成り立たない（偽）。{}反例: {at}", if conditioned { format!("{given}を満たす") } else if defined { format!("{given}の式を入れた") } else { String::new() }), Some(false)),
        Found::Never => (format!("成り立たない（偽）。{given}を満たす {list} では、決して成り立ちません"), Some(false)),
        Found::Varies(yes, no) => (format!("{given}だけからは決まりません（{yes} では成り立ち、{no} では成り立ちません）"), None),
        Found::Empty => (format!("{given}を同時に満たす {list} の値がありません"), None),
    }
}
