//! 性質だけで決めた写像（文書 35 の DT3）: `D(au+bv,w)=aD(u,w)+bD(v,w)`・`D(u,v)=-D(v,u)`・`D(e_1,e_2)=1` のように、式の無い性質の行だけを
//! 書いた名前 D を、導いた式の**ふつうの定義** `D(u,v)=u_1*v_2-u_2*v_1` に替える。描く・計算する道は、ふつうの定義しか見ない。
//!
//! - 入口は [`open`]（`generic::open` の頭）。性質の行が 1 つも無ければ、字の並びだけ見てすぐ帰る
//! - 性質の行の集まりと読むのは、名前を決めた行がほかに無く、線型・入れ替え・同じものを入れると 0・2 つ以上の文字の関数の等式の、
//!   どれかの行が 1 つ以上あるときだけ（`f(0)=1`・`f'(x)=f(x)`・漸化式・座標の図の行は、今までの道のまま）
//! - 行を読むのは [`read`]、式の値は [`value`]、連立 1 次方程式と答えは [`solve`]、文は [`say`]。行列式・内積・外積の区別は、どこにも無い
//! - これから読む行が性質の行なら `@axiom(番号)` に替え、`views/axioms.rs` が答え（[`shown`]）を描く
//! - テストは `core/tests/axiom_maps.rs`

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use fieldnum::multilinear::Poly;

use crate::eval::Params;
use crate::expand::pretty_name;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

mod read;
mod say;
mod solve;
mod value;

use read::{Row, Sheet};
use say::Style;
pub(crate) use say::{latex_name, quoted};
use solve::State;
use value::{Ctx, Env, Shape};

/// 性質の行（と、まだ決まらない写像を使う行）の答え
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    /// 写像の名前
    pub name: String,
    pub kind: String,
    pub notes: Vec<String>,
    /// この行が、写像の定義の行の 1 つか（使うだけの行なら偽）
    pub defines: bool,
    /// まだ値の決まっていない定数（スライダーが無いもの）
    pub constants: Vec<String>,
    /// 値を 1 つ決める行の案 `D(e_1,e_2)=1`（LaTeX）
    pub normal: Option<String>,
    /// 性質の最後の行の絵
    pub picture: Option<Picture>,
    /// 使ったスライダーと定義
    pub uses: Vec<String>,
}

/// 平面の写像の絵
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Picture {
    /// 平面の 2 つのベクトルの、入れ替えると符号の変わる双線型 $k(u_1v_2-u_2v_1)$ の k（値が決まっていなければ None）と、その字
    Area { k: Option<f64>, letter: String },
    /// 平面から平面への線型写像の行列（行の順）
    Plane([f64; 4]),
}

/// 写像 1 つの答え（覚えておくので、式の一覧を指さない）
struct Answer {
    name: String,
    takes: Vec<Shape>,
    gives: Shape,
    values: Option<Vec<Poly>>,
    atoms: Vec<String>,
    state: State,
    /// 性質の行の文と答え
    rows: Vec<(String, Shown)>,
    /// 導いた定義の行
    definition: Option<String>,
    /// 残った定数で、スライダーの無いもの
    open: Vec<String>,
    /// 性質の行から行き着くスライダー（値が変われば、使う行も計算し直す）
    sliders: Vec<String>,
}

thread_local! {
    /// これから読む行が、性質の行を通して使ったスライダー
    static DEPENDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    static KNOWN: RefCell<Vec<(String, String, Rc<Answer>)>> = const { RefCell::new(Vec::new()) };
}

/// 書き直した行 `@axiom(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 行を読んだ後に、性質の行を通して使ったスライダーを数える
pub(crate) fn explain() {
    DEPENDS.with(|d| crate::expand::note_params(&d.borrow()));
}

fn remember(line: &str, s: Shown) -> String {
    // 数字だけの番号（字にすると、スライダーの名前と読まれる）
    let n = line.bytes().chain(s.kind.bytes()).chain(s.notes.iter().flat_map(|n| n.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@axiom({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、性質だけで決めた写像を定義に替える。返すのは書き直した `src`
/// （変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    DEPENDS.with(|d| d.borrow_mut().clear());
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    if !src.lines().chain(own.iter().map(String::as_str)).any(|l| read::maybe(l) || l.contains("@mapdecl(")) {
        return Ok(None);
    }
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).chain(own.iter().map(String::as_str)).filter(|l| !l.is_empty()).map(kronecker) {
        if !lines.contains(&l) {
            lines.push(l);
        }
    }
    let sheet = Sheet::new(lines, params);
    let answers = answers(&sheet);
    let declared: Vec<Option<_>> = sheet.lines.iter().map(|l| read::declaration(l)).collect();
    if answers.is_empty() && declared.iter().all(Option::is_none) {
        return Ok(None);
    }
    // 書き直した文と、これから読む行の答え
    let mut out: Vec<String> = Vec::new();
    let put = |k: usize, line: &str, row: bool| -> Result<Option<String>, String> {
        if let Some((name, takes, gives)) = &declared[k] {
            // 式の行がある f:ℝ→ℝ は、値の入る所・単射・全射を調べる行（views/mappings.rs。文書 42 の ST3）
            if matches!((takes.as_slice(), gives), ([Shape::Num], Shape::Num)) && sheet.is_defined(name) && !answers.iter().any(|a| a.name == *name) {
                // 一覧には、集合の間の宣言 f:X→Y と同じ形で残す（「f は全射」の始域と終域）
                return Ok((!row).then(|| format!("{name}:ℝ→ℝ")));
            }
            return Ok(row.then(|| remember(line, declaration(&sheet, &answers, name, takes, *gives))));
        }
        let depend = |a: &Answer| {
            if row {
                DEPENDS.with(|d| d.borrow_mut().extend(a.sliders.iter().cloned()));
            }
        };
        if let Some((a, s)) = answers.iter().find_map(|a| a.rows.iter().find(|r| r.0 == line).map(|r| (a, &r.1))) {
            depend(a);
            return Ok(row.then(|| remember(line, s.clone())));
        }
        let mut text = line.to_string();
        for a in &answers {
            let Some(scan) = Scan::new(&text).filter(|s| s.uses(&a.name).next().is_some()) else { continue };
            depend(a);
            if a.definition.is_none() {
                let why = unready(a);
                let named = matches!((scan.tok(0), scan.tok(1)), (Some(Tok::Var(n)), Some(Tok::Rel(Rel::Eq))) if !["x", "y", "z"].contains(&n.as_str()));
                return if !row || named { Err(why) } else { Ok(Some(remember(line, Shown {
                    name: a.name.clone(),
                    kind: why,
                    uses: used(&sheet, line),
                    ..Default::default()
                }))) };
            }
            if row && !a.open.is_empty() {
                let names = a.open.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
                let wait = || Shown { name: a.name.clone(), kind: format!("{names} の値を決めると決まります"), constants: a.open.clone(), uses: used(&sheet, line), ..Default::default() };
                // 定義の行 `g(x)=D(…)` は、定義のまま（使う行が、c が要ることを言う）
                let head = scan.tok(0).is_some_and(|t| matches!(t, Tok::Var(n) if sheet.is_defined(n) && !["x", "y", "z"].contains(&n.as_str())));
                if let Some(s) = with_constants(&sheet, a, line).or_else(|| (!head).then(wait)) {
                    return Ok(Some(remember(line, s)));
                }
            }
            text = rewritten(&sheet, a, &scan)?;
        }
        Ok(Some(text))
    };
    let listed: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let index = |l: &str| {
        let l = kronecker(l);
        sheet.lines.iter().position(|x| *x == l).map(|k| (k, l))
    };
    for l in &listed {
        let Some((k, l)) = index(l) else { continue };
        out.extend(put(k, &l, false).unwrap_or(None));
    }
    out.extend(answers.iter().filter_map(|a| a.definition.clone()));
    for r in rows.iter_mut() {
        if let Some((k, l)) = index(r.trim()) {
            if let Some(t) = put(k, &l, true)? {
                *r = t;
            }
        }
    }
    Ok(Some(out.join("\n")))
}

/// 写像を、まだ使えない理由
fn unready(a: &Answer) -> String {
    let n = pretty_name(&a.name);
    match &a.state {
        State::Missing(why) => format!("{n} はまだ決まりません: {why}"),
        State::Clash(_) => format!("性質をすべて満たす写像 {n} はありません"),
        State::Known { .. } => format!("{n} の式を作れません"),
    }
}

/// 番号の文字の付いた基本のベクトルの行 $D(e_i,e_j)=\delta_{ij}$（δ は `@cdiff(ij)` で届く）を、読める形 `D({basis_i},{basis_j})=@dot({basis_i},{basis_j})` に
fn kronecker(line: &str) -> String {
    // 太字の $\mathbf e_1$ は $e_1$ と同じ
    let mut out = line.replace("{vec_e}_", "e_");
    if !out.contains("e_(") {
        return out;
    }
    let mut letters = Vec::new();
    for c in ["i", "j", "k", "l"] {
        let name = format!("{{{}{c}}}", read::BASIS);
        let new = out.replace(&format!("e_({c})"), &name);
        if new != out {
            letters.push(c);
            out = new;
        }
    }
    for a in &letters {
        for b in letters.iter().filter(|b| *b != a) {
            let dot = format!("@dot({{{0}{a}}},{{{0}{b}}})", read::BASIS);
            for t in [format!("@cdiff({a}{b})"), format!("@cdiff({a},{b})"), format!("@cdiff({a} {b})")] {
                out = out.replace(&t, &dot);
            }
        }
    }
    out
}

/// 式の一覧の中の、性質だけで決めた写像の全部
/// 決めていない d の性質が 1 行だけで、微分形式の等式と読める（$d(d(xyz))=0$）なら、外微分の d
fn exterior(sheet: &Sheet, name: &str, rows: &[Row]) -> bool {
    let [row] = rows else { return false };
    name == "d" && {
        let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
        crate::forms::Book::new(lines, sheet.params).equation(&sheet.lines[row.line]).is_some()
    }
}

fn answers(sheet: &Sheet) -> Vec<Rc<Answer>> {
    let mut names: Vec<String> = Vec::new();
    for (k, l) in sheet.lines.iter().enumerate() {
        if !read::maybe(l) {
            continue;
        }
        let Some(s) = sheet.scan(k) else { continue };
        for j in 1..s.len_tokens() {
            if let (Some(Tok::Var(n)), Some(Tok::LParen)) = (s.tok(j - 1), s.tok(j)) {
                if !names.contains(n) {
                    names.push(n.clone());
                }
            }
        }
    }
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    let mut out = Vec::new();
    for n in names.iter().filter(|n| sheet.open_name(n)) {
        let rows: Vec<Row> = (0..sheet.lines.len()).filter(|k| !taken.contains(k)).filter_map(|k| sheet.row(k, n)).collect();
        if !rows.iter().any(Row::structural) || exterior(sheet, n, &rows) {
            continue;
        }
        let rows: Vec<Row> = rows.into_iter().filter(|r| !r.coordinates || r.structural()).collect();
        taken.extend(rows.iter().map(|r| r.line));
        // 同じ一覧・同じスライダーの値なら、前の答え
        let reach = sheet.reach(rows.iter().filter_map(|r| sheet.scan(r.line)).flat_map(|s| s.names()).collect());
        let values: Vec<_> = reach.iter().filter_map(|n| sheet.params.get_key_value(n)).collect();
        let sliders: Vec<&String> = sheet.params.keys().collect();
        let key = crate::timing::digest(&[&n, &sheet.lines, &values, &sliders]);
        // 決まっていない定数 c は、行に字が無くても、スライダーがあればその値で絵が変わる
        let fixed = |a: &Answer| crate::timing::digest(&[&a.atoms.iter().map(|n| sheet.params.get(n)).collect::<Vec<_>>()]);
        let found = KNOWN.with(|m| m.borrow().iter().find(|x| x.0 == key && x.1 == fixed(&x.2)).map(|x| x.2.clone()));
        out.push(found.unwrap_or_else(|| {
            let sliders = reach.into_iter().filter(|n| sheet.params.contains_key(n)).collect();
            let a = Rc::new(Answer { sliders, ..answer(sheet, n, rows) });
            KNOWN.with(|m| {
                let mut m = m.borrow_mut();
                if m.len() >= 32 {
                    m.remove(0);
                }
                m.push((key, fixed(&a), a.clone()));
            });
            a
        }));
    }
    out
}

/// 使ったスライダーと定義の名前
fn used(sheet: &Sheet, line: &str) -> Vec<String> {
    let names = Scan::new(line).map(|s| s.names()).unwrap_or_default();
    sheet.reach(names.into_iter().collect()).into_iter().filter(|n| sheet.is_defined(n) || sheet.params.contains_key(n)).collect()
}

fn answer(sheet: &Sheet, name: &str, rows: Vec<Row>) -> Answer {
    let s = solve::solve(sheet, name, rows);
    let (mut open, mut constants, mut normal, mut picture, mut definition) = (Vec::new(), Vec::new(), None, None, None);
    if let State::Known { left } | State::Clash(Some(left)) = &s.state {
        if matches!(s.state, State::Known { .. }) {
            definition = Some(format!("{}={}", say::call(&s.ctx, Style::Engine), say::body(&s.ctx, Style::Engine)));
        }
        open = left.iter().map(|l| l.0.clone()).filter(|n| !sheet.params.contains_key(n)).collect();
        constants = open.clone();
        if s.ctx.gives == Shape::Num && s.ctx.takes.iter().all(|t| matches!(t, Shape::Vec(_))) {
            normal = left.first().map(|(_, k)| {
                let args: Vec<String> = s.ctx.place(*k).1.iter().map(|i| format!("e_{{{}}}", i + 1)).collect();
                format!("{}\\left({}\\right)=1", say::latex_name(name), args.join(","))
            });
        }
        picture = drawn(sheet, &s.ctx);
    }
    // まとめを出す行: 決めている最後の行（性質から出る文・ぶつかる文を下に足しても、まとめの場所は動かない）
    let decides = |t: &&solve::Told| t.verdict == solve::Verdict::New || !matches!(t.what, solve::What::Value | solve::What::Other);
    let last = s.told.iter().filter(decides).next_back().or(s.told.last()).map(|t| t.line);
    let told = s
        .told
        .iter()
        .map(|t| {
            let line = &sheet.lines[t.line];
            let mut shown = Shown { name: name.into(), kind: say::kind(&s, t), notes: say::notes(&s, t, &|k| sheet.lines[k].clone()), defines: true, uses: used(sheet, line), ..Default::default() };
            if Some(t.line) == last {
                shown.notes.extend(say::summary(&s));
                shown.constants = constants.clone();
                shown.normal = normal.clone();
                shown.picture = picture.clone();
                // 定数がスライダーなら、その値で絵が変わる
                shown.uses.extend(s.ctx.atoms().into_iter().filter(|n| sheet.params.contains_key(n)));
            }
            (line.clone(), shown)
        })
        .collect();
    let (takes, gives, atoms) = (s.ctx.takes.clone(), s.ctx.gives, s.ctx.atoms());
    Answer { name: name.into(), takes, gives, values: s.ctx.values, atoms, state: s.state, rows: told, definition, open, sliders: Vec::new() }
}

/// 平面の写像の絵
fn drawn(sheet: &Sheet, ctx: &Ctx) -> Option<Picture> {
    let values = ctx.values.as_ref()?;
    let number = |p: &Poly| -> Option<f64> {
        p.0.iter().try_fold(0.0, |s, (m, k)| Some(s + m.iter().try_fold(k.value(), |t, (v, e)| Some(t * sheet.params.get(&ctx.atom_name(*v))?.re.powi(*e as i32)))?))
    };
    match (ctx.takes.as_slice(), ctx.gives) {
        ([Shape::Vec(2), Shape::Vec(2)], Shape::Num) => {
            let turned = values[0].is_zero() && values[3].is_zero() && !values[1].is_zero() && values[1].add(&values[2])?.is_zero();
            turned.then(|| Picture::Area { k: number(&values[1]), letter: Style::Plain.poly(ctx, &values[1]) })
        }
        ([Shape::Vec(2)], Shape::Vec(2)) => Some(Picture::Plane([number(&values[0])?, number(&values[1])?, number(&values[2])?, number(&values[3])?])),
        _ => None,
    }
}

/// 宣言だけの行 $D\colon\mathbb R^2\times\mathbb R^2\to\mathbb R$
fn declaration(sheet: &Sheet, answers: &[Rc<Answer>], name: &str, takes: &[Shape], gives: Shape) -> Shown {
    let n = pretty_name(name);
    let mut notes = Vec::new();
    if !sheet.is_defined(name) && !answers.iter().any(|a| a.name == name) {
        notes.push(format!("{n} の性質の行（線型・入れ替え・値）か、式の行を書くと決まります"));
    }
    let map = format!("{} → {}", takes.iter().map(|s| short(*s)).collect::<Vec<_>>().join(" × "), short(gives));
    Shown { name: name.into(), kind: format!("{n} の宣言（{map}）"), notes, defines: true, ..Default::default() }
}

fn short(s: Shape) -> String {
    match s {
        Shape::Num => "ℝ".into(),
        Shape::Vec(n) => format!("ℝ{}", n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or(c)).collect::<String>()),
        Shape::Mat(n) => format!("{n} 次の行列"),
    }
}

/// 値の決まっていない定数の残る、数・点の行 `D((1,2),(3,4))` の答え（定数を残した式）
fn with_constants(sheet: &Sheet, a: &Answer, line: &str) -> Option<Shown> {
    let ctx = Ctx::known(sheet, &a.name, a.takes.clone(), a.gives, a.values.clone()?, a.atoms.clone());
    let e = sheet.parse(line, &[a.name.clone()])?;
    // 図の行（座標・動く文字のある行）は、ここで答えない
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| !sheet.is_defined(v) && value::unit(v).is_none() && !sheet.params.contains_key(v) && !a.open.contains(v)) {
        return None;
    }
    let v = ctx.eval(&e, &Env::new(), a.takes.first()?.dim()).ok()?;
    let left: Vec<String> = a.open.iter().filter(|n| v.items.iter().any(|p| p.vars().iter().any(|x| *x >= value::ATOM && ctx.atom_name(*x) == **n))).cloned().collect();
    let items: Vec<String> = v.items.iter().map(|p| Style::Latex.poly(&ctx, p)).collect();
    let text = if v.shape == Shape::Num { items[0].clone() } else { format!("({})", items.join(", ")) };
    let names = left.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    Some(Shown {
        name: a.name.clone(),
        kind: if left.is_empty() { "数の値（どの定数にもよらない）".into() } else { format!("数の値（{names} は決まっていない定数）") },
        notes: vec![format!("$={text}$")],
        constants: a.open.clone(),
        uses: used(sheet, line),
        ..Default::default()
    })
}

/// 写像を使う行の文を、ふつうの定義で読める形に: 定義の無い $e_1$ を組に・$T(2,3)$ を $T((2,3))$ に・行列を渡した値を数に
fn rewritten(sheet: &Sheet, a: &Answer, s: &Scan) -> Result<String, String> {
    let mut puts: Vec<(usize, usize, String)> = Vec::new();
    let n = match a.takes.first() {
        Some(Shape::Vec(n)) => *n,
        _ => 0,
    };
    let matrix = a.takes.iter().any(|t| matches!(t, Shape::Mat(_)));
    let mut skip = 0;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if k < skip {
            continue;
        }
        if let Some(j) = value::unit(v).filter(|j| *j <= n && !sheet.is_defined(v) && !sheet.params.contains_key(v)) {
            let items: Vec<&str> = (1..=n).map(|i| if i == j { "1" } else { "0" }).collect();
            puts.push((s.start(k), s.end(k), format!("({})", items.join(","))));
            continue;
        }
        if *v != a.name || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        if matrix {
            let text = s.chars(s.start(k), s.end(end));
            let value = || {
                let ctx = Ctx::known(sheet, &a.name, a.takes.clone(), a.gives, a.values.clone()?, a.atoms.clone());
                let v = ctx.eval(&sheet.parse(&text, &[a.name.clone()])?, &Env::new(), 1).ok()?;
                (v.shape == Shape::Num).then(|| format!("({})", Style::Engine.poly(&ctx, &v.items[0])))
            };
            puts.push((s.start(k), s.end(end), value().ok_or_else(|| format!("{} には、成分の決まった行列だけを渡せます", pretty_name(&a.name)))?));
            skip = end + 1;
        } else if a.takes.len() == 1 && n > 1 && s.arguments(k + 1, end).len() == n {
            puts.push((s.end(k + 1), s.end(k + 1), "(".into()));
            puts.push((s.start(end), s.start(end), ")".into()));
        }
    }
    puts.sort_by_key(|p| p.0);
    let mut out = String::new();
    let mut from = 0;
    for (x, y, t) in puts {
        out.push_str(&s.chars(from, x));
        out.push_str(&t);
        from = y;
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(out)
}
