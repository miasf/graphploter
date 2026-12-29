//! ベクトルの微分方程式を、教科書の書き方のまま読む: $\mathbf r''=-\frac{\mathbf r}{|\mathbf r|^3},\ \mathbf r(0)=(1,0),\ \mathbf r'(0)=(0,1)$。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`read`] | 一覧の行から、方程式・条件・解を使う行を見分け、成分の数と、最高階の導関数の成分の式を決める |
//! | [`solve`] | 初期条件で決まる解: 式で書けるもの（成分ごとの積分・定数係数の線形・等速円運動の形）と、数値解 |
//! | [`claims`] | 解の値と主張（$\mathbf r(\pi)=(-1,0)$・$|\mathbf r(t)|=1$・保存則 $\frac d{dt}(\mathbf r\times\mathbf r')=\mathbf 0$）の真偽 |
//!
//! 図は [`crate::views`] の `states/vectors.rs`（好きな文字の連立の図に、速度と加速度の矢印を重ねる）。
//!
//! - 入口は [`open`]。[`crate::generic::install`] が、ほかの読みより先に、一覧の全部の行で呼ぶ。答えの決まった行は印 `@vectorode(番号)` に替え、
//!   解が式で書けて、主張でない行（曲線 $\mathbf r(t)$・別の量の定義など）は、解を定義の行 $\mathbf r(t)=(\cos t,\sin t)$ に替えて今までの道に渡す
//! - 未知のベクトルは、太字・矢印の名前か、条件・右辺がベクトルの文字。$u'=-u,\ u(0)=1$ は数の方程式のまま
//! - 方程式より上の行で決めた $\mathbf r(t)=(\cos t,\sin t)$ の $\mathbf r'(t)=\dots$ は、確かめる等式のまま（ここでは読まない）
//! - 式で書けない解の値は近似と書く。等しいと示せない等式は、真とも偽とも言わない

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::generic::Scan;

mod claims;
mod read;
mod solve;

pub(crate) use read::{Group, System, Unknown};
pub(crate) use solve::Known;

/// 時間の文字（書いてあった $t$・$s$ の代わり）
pub(crate) const TIME: &str = "vodet";
/// 行の全体を答えに替えた印
const MARK: &str = "@vectorode(";
/// 1 行の計算に使ってよい仕事の量
const WORK: u64 = 4_000_000;
/// 覚えておく答えの数
const KEEP: usize = 64;

/// 状態の成分 `k` の文字
pub(crate) fn slot(k: usize) -> String {
    format!("vodes{k}")
}

/// 文字 `name` の式。文にすると `{name}` で、1 つの名前に読める
pub(crate) fn sym(name: &str) -> Term {
    Term::Sym(format!("{{{name}}}"))
}

/// 行の答え
#[derive(Clone)]
pub(crate) enum Answer {
    /// 方程式の行: 解の図
    Picture(Rc<Solved>),
    /// 今までの道の、座標で書いた文と注（[`flowing`]）
    Flow(String, Option<String>),
    /// 文だけの行。`defines` は、行が決める名前
    Told { kind: String, latex: String, defines: Option<String> },
}

/// 解いた方程式
pub(crate) struct Solved {
    pub group: Group,
    pub known: Known,
    /// 右下に出す式（特殊解か一般解）
    pub latex: String,
    pub notes: Vec<String>,
}

/// [`open`] の答え: 書き直した一覧と、行を読み終えた後に足す注・使った名前（[`Opened::explain`]）
#[derive(Default)]
pub(crate) struct Opened {
    pub src: Option<String>,
    notes: Vec<String>,
    names: Vec<String>,
}

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
    /// 印の番号ごとの答え（番号, 鍵, 答え）
    static ANSWERS: RefCell<(usize, Vec<(usize, String, Answer)>)> = const { RefCell::new((0, Vec::new())) };
    /// 一覧とスライダーの値ごとの、読んだ方程式
    static FOUND: RefCell<Vec<(String, Rc<read::Found>)>> = const { RefCell::new(Vec::new()) };
    /// 方程式ごとの解
    static SOLVED: RefCell<Vec<(String, Rc<Solved>)>> = const { RefCell::new(Vec::new()) };
}

/// 自分の計算の中で一覧を読み直すあいだ、[`open`] を休ませる
struct Busy(bool);

impl Busy {
    fn start() -> Busy {
        Busy(BUSY.replace(true))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.set(self.0);
    }
}

/// 覚えた一覧の中を探し、無ければ作って覚える
fn kept<T>(store: &'static std::thread::LocalKey<RefCell<Vec<(String, Rc<T>)>>>, key: String, make: impl FnOnce() -> T) -> Rc<T> {
    if let Some(v) = store.with(|s| s.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return v;
    }
    let v = Rc::new(make());
    store.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() >= KEEP {
            s.remove(0);
        }
        s.push((key, v.clone()));
    });
    v
}

/// 答えを覚えて、行の文の代わりになる印を返す。`key` が同じなら、同じ印
fn mark(key: String, a: Answer) -> String {
    ANSWERS.with(|v| {
        let mut v = v.borrow_mut();
        if let Some(x) = v.1.iter_mut().find(|x| x.1 == key) {
            x.2 = a;
            return format!("{MARK}{})", x.0);
        }
        let k = v.0;
        v.0 += 1;
        if v.1.len() >= KEEP {
            v.1.remove(0);
        }
        v.1.push((k, key, a));
        format!("{MARK}{k})")
    })
}

pub(crate) fn answered(source: &str) -> Option<Answer> {
    let k: usize = source.trim().strip_prefix(MARK)?.strip_suffix(')')?.parse().ok()?;
    ANSWERS.with(|v| v.borrow().1.iter().find(|x| x.0 == k).map(|x| x.2.clone()))
}

fn told(kind: String, latex: String) -> String {
    mark(format!("told|{kind}|{latex}"), Answer::Told { kind, latex, defines: None })
}

/// 一覧の中で `f` を動かす。`lines` は、計算に使う定義の行
pub(crate) fn within<T>(lines: &[String], params: &Params, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let _busy = Busy::start();
    crate::complex_rows::Page { lines: lines.to_vec(), params }.with("0", |_| crate::exact::with_work_limit(WORK, f).0)
}

/// 画面に出す名前: `vec_r` → `r`
pub(crate) fn shown(name: &str) -> String {
    crate::expand::screen_name(name.strip_prefix("vec_").unwrap_or(name))
}

/// 名前の LaTeX: `vec_r` → `\mathbf r`
pub(crate) fn tex(name: &str) -> String {
    let (bold, plain) = name.strip_prefix("vec_").map_or((false, name), |n| (true, n));
    let (head, sub) = crate::expand::split_subscript(plain).unwrap_or((plain, ""));
    let head = if head.chars().count() > 1 { format!("\\{head}") } else { head.to_string() };
    let head = match (bold, head.starts_with('\\')) {
        (true, true) => format!("\\boldsymbol{{{head}}}"),
        (true, false) => format!("\\mathbf{{{head}}}"),
        _ => head,
    };
    if sub.is_empty() { head } else { format!("{head}_{{{sub}}}") }
}

/// 導関数の印
pub(crate) fn primes(k: usize) -> String {
    "′".repeat(k)
}

/// 式の一覧 `src` と、これから読む行 `rows` を直す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Opened, String> {
    let mut out = Opened::default();
    if BUSY.get() {
        return Ok(out);
    }
    // 番号の付いた太字の名前 v_0 = (1,0) は、1 つの名前
    let renamed = numbered(src, rows);
    let src = renamed.as_deref().unwrap_or(src);
    out.src = renamed.clone();
    if !src.lines().chain(rows.iter().map(String::as_str)).any(read::hinted) {
        return Ok(out);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for r in rows.iter() {
        if !r.trim().is_empty() && !lines.iter().any(|l| l == r.trim()) {
            lines.push(r.trim().into());
        }
    }
    lines.extend(read::units(&lines, params));
    let key = crate::timing::digest(&[&lines, &params]);
    let found = kept(&FOUND, key, || crate::expand::isolated(|| read::find(&lines, params)));
    for r in rows.iter_mut() {
        let Some(k) = lines.iter().position(|l| l == r.trim()) else { continue };
        // 方程式の行か、その解を使う行
        let uses = |names: &[String]| Scan::new(&lines[k]).is_some_and(|s| names.iter().any(|n| s.uses(n).next().is_some()));
        let own = found.errors.iter().find(|e| e.0 == k);
        let used = || found.errors.iter().zip(&found.waiting).find(|(_, n)| !found.idle.contains(&k) && uses(n)).map(|x| x.0);
        if let Some((_, why, missing)) = own.or_else(used) {
            if let Some(first) = missing.first() {
                crate::eval::note_more_unknown(first, missing.clone(), params);
            }
            return Err(why.clone());
        }
        if found.idle.contains(&k) {
            *r = told("微分方程式の条件（方程式の行が読めないので、まだ使っていません）".into(), String::new());
            continue;
        }
        // 2 つの方程式の解を使う行: 式で書ける解を定義の行にして、残りの 1 つの方程式で読む
        let several: Vec<&Group> = found.groups.iter().filter(|g| g.owner != k && !g.members.contains(&k) && !g.given.contains(&k) && g.uses(&lines[k])).collect();
        if several.len() > 1 {
            let solved: Vec<_> = several.iter().map(|g| solved(g, params)).collect();
            let at = solved.iter().position(|s| s.states().is_some()).ok_or("2 つの微分方程式の、式で書けない解を同じ行で使うことは、まだできません（1 つの連立として、同じ行に並べて書いてください）")?;
            let (g, s) = (several[at], &solved[at]);
            let rest: Vec<String> = lines.iter().enumerate().filter(|(j, _)| *j != k && *j != g.owner && !g.members.contains(j) && !g.given.contains(j)).map(|(_, l)| l.clone()).collect();
            let t = &g.system.var;
            let known: Vec<String> = claims::solutions(s, &lines).into_iter().chain(rest.iter().map(|l| called(l, &g.written(), t))).collect();
            let mut own = [called(&lines[k], &g.written(), t)];
            let inner = open(&known.join("\n"), &mut own, params)?;
            let [text] = own;
            *r = text;
            out.src = Some(inner.src.unwrap_or_else(|| known.join("\n")));
            out.note(g, Some(format!("{} は、微分方程式の行の、条件で 1 つに決まる解です", g.written().iter().map(|n| shown(n)).collect::<Vec<_>>().join(", "))));
            out.notes.extend(inner.notes);
            out.names.extend(inner.names);
            continue;
        }
        for g in &found.groups {
            if g.owner == k {
                if let Some((text, note)) = g.plain.clone() {
                    // 条件の無い行は、今までの読みのまま
                    if !g.conditions.is_empty() {
                        *r = mark(format!("flow|{}", g.key), Answer::Flow(text, note));
                        out.note(g, None);
                    }
                    break;
                }
                let s = solved(g, params);
                *r = mark(format!("picture|{}", g.key), Answer::Picture(s));
                out.note(g, None);
                break;
            }
            if g.members.contains(&k) {
                *r = told("連立の微分方程式の 1 つ（図は、連立のいちばん上の式の行）".into(), String::new());
                break;
            }
            if g.given.contains(&k) {
                *r = told("微分方程式の条件（方程式の行の解に使っています）".into(), String::new());
                break;
            }
            if !g.uses(&lines[k]) {
                continue;
            }
            let s = solved(g, params);
            let names = g.unknowns().iter().map(|u| shown(&u.name)).collect::<Vec<_>>().join(", ");
            let known = !matches!(s.known, Known::Open { .. } | Known::Numeric { sure: false, .. });
            let said = known.then(|| format!("{names} は、微分方程式の行の、条件で 1 つに決まる解です"));
            match claims::read(&lines[k], &s, params)? {
                claims::Read::Told { kind, latex, defines } => {
                    let key = format!("told|{kind}|{latex}|{defines:?}");
                    *r = mark(key, Answer::Told { kind, latex, defines });
                }
                claims::Read::Instead(t) => {
                    out.src = Some(claims::definitions(&s, &lines, &lines[k]).join("\n"));
                    *r = t;
                }
            }
            out.note(g, said);
            break;
        }
    }
    Ok(out)
}

/// 番号つきの太字の名前 `{vec_X}_k` の、書いてある所: 名前・番号・始まり・終わり（バイト）
fn subscripts(l: &str) -> Vec<(String, String, usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(a) = l[from..].find("{vec_").map(|k| k + from) {
        from = a + 5;
        let Some(b) = l[from..].find('}').map(|k| k + from) else { break };
        let name = &l[from..b];
        let digits: String = l[b + 1..].strip_prefix('_').map(|r| r.trim_start_matches('(').chars().take_while(char::is_ascii_digit).collect()).unwrap_or_default();
        if !digits.is_empty() && name.chars().all(char::is_alphabetic) {
            let open = usize::from(l[b + 2..].starts_with('('));
            let end = b + 2 + open + digits.len();
            if open == 0 || l[end..].starts_with(')') {
                out.push((name.to_string(), digits, a, end + open));
            }
        }
        from = b;
    }
    out
}

/// ベクトルを決める行 `{vec_v}_0=(1,0)` か、微分方程式の導関数 `{vec_r}_1''` のある番号つきの太字の名前を、1 つの名前 `{vec_v0}` に。
/// `{vec_v}=(…)` と決めた名前・`{vec_r}'` の方程式のある名前の番号は、成分
fn numbered(src: &str, rows: &mut [String]) -> Option<String> {
    if !src.contains("}_") && !rows.iter().any(|r| r.contains("}_")) {
        return None;
    }
    let mut names: Vec<(String, String)> = Vec::new();
    let all: Vec<&str> = src.lines().chain(rows.iter().map(String::as_str)).map(str::trim).collect();
    for l in &all {
        let Some((head, right)) = l.split_once('=') else { continue };
        let Some((name, k)) = head.trim().strip_prefix("{vec_").and_then(|h| h.split_once("}_")) else { continue };
        let k = k.trim().trim_matches(['(', ')']);
        let vector = right.trim_start().starts_with(['(', '⟦', '{']) && !right.contains('=');
        let whole = format!("{{vec_{name}}}=");
        let own = |l: &&str| l.replace(' ', "").starts_with(&whole);
        let k = k.trim_end_matches(' ');
        if name != "e" && name.chars().all(char::is_alphabetic) && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) && vector && !all.iter().any(own) {
            names.push((format!("{{vec_{name}}}_{k}"), format!("{{vec_{name}{k}}}")));
            names.push((format!("{{vec_{name}}}_({k})"), format!("{{vec_{name}{k}}}")));
        }
    }
    // 導関数のある番号つきの名前
    for l in &all {
        for (name, k, a, b) in subscripts(l) {
            let before = l[..a].trim_end();
            let moving = l[b..].trim_start().starts_with(['\'', '′']) || before.ends_with("((d") || before.ends_with("((d^(2)") || before.ends_with(')') && before.contains("@diff(") && before.rsplit("@diff(").next().is_some_and(|r| r.len() <= 4);
            // {vec_r}' の方程式があれば、r_1' は成分
            let whole = format!("{{vec_{name}}}");
            let bare = |l: &&str| l.match_indices(&whole).any(|(p, _)| !l[p + whole.len()..].starts_with('_'));
            let to = format!("{{vec_{name}{k}}}");
            // ただし、条件 r_1(0)=(1,0) の値がベクトルなら、成分ではない
            let given = |l: &&str| {
                subscripts(l).iter().filter(|x| x.0 == name && x.1 == k).any(|x| {
                    let rest = l[x.3..].trim_start().trim_start_matches(['\'', '′']).trim_start();
                    let value = crate::views::set_of_sets::matching(rest).filter(|_| rest.starts_with('(')).and_then(|e| rest[e + 1..].trim_start().strip_prefix('='));
                    value.is_some_and(|v| {
                        let v = v.trim_start().trim_start_matches('-');
                        v.starts_with('⟦') || v.starts_with('(') && crate::views::set_of_sets::matching(v).is_some_and(|e| crate::views::split_args(&v[1..e]).is_some_and(|a| a.len() > 1))
                    })
                })
            };
            if moving && !names.iter().any(|n| n.1 == to) && (!all.iter().any(bare) || all.iter().any(given)) {
                names.push((format!("{{vec_{name}}}_{k}"), to.clone()));
                names.push((format!("{{vec_{name}}}_({k})"), to));
            }
        }
    }
    if names.is_empty() {
        return None;
    }
    let put = |l: &str| {
        let mut out = l.to_string();
        for (from, to) in &names {
            let mut at = 0;
            while let Some(k) = out[at..].find(from.as_str()).map(|k| k + at) {
                let end = k + from.len();
                if out[end..].starts_with(|c: char| c.is_ascii_digit()) {
                    at = end;
                } else {
                    out.replace_range(k..end, &format!("{to} "));
                    at = k + to.len() + 1;
                }
            }
        }
        out.trim_end().to_string()
    };
    rows.iter_mut().for_each(|r| *r = put(r));
    Some(src.lines().map(put).collect::<Vec<_>>().join("\n"))
}

impl Opened {
    fn note(&mut self, g: &Group, text: Option<String>) {
        self.notes.extend(text);
        self.names.extend(g.names.iter().cloned());
    }

    /// 行を読み終えた後に、注と、使ったスライダー・定義の名前を足す
    pub(crate) fn explain(self) {
        let (sliders, defs): (Vec<String>, Vec<String>) = self.names.into_iter().partition(|n| crate::expand::is_slider(n));
        crate::expand::note_params(&sliders);
        defs.iter().for_each(|n| crate::expand::note_used(n));
        self.notes.iter().for_each(|n| crate::expand::add_note(n));
    }
}

/// 印の行が、今までの道の座標の連立なら、その文と注（[`crate::views::matrix_values::flow`]）
pub(crate) fn flowing(source: &str) -> Option<(String, Option<String>)> {
    match answered(source)? {
        Answer::Flow(text, note) => Some((text, note)),
        _ => None,
    }
}

fn solved(g: &Group, params: &Params) -> Rc<Solved> {
    kept(&SOLVED, g.key.clone(), || crate::expand::isolated(|| solve::solved(g, params)))
}

/// 印の行の、右下の式
pub(crate) fn report(source: &str) -> Option<Report> {
    let latex = match answered(source)? {
        Answer::Picture(s) => s.latex.clone(),
        Answer::Told { latex, .. } => latex,
        Answer::Flow(..) => return None,
    };
    if latex.is_empty() {
        return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into())));
    }
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.equation = true;
    rep.rules = vec!["ベクトルの微分方程式: 成分ごとに解き、方程式と条件に入れて確かめた"];
    Some(rep)
}

/// 文の中の、`u'` でも `u(…)` でもない名前 `u` に `(t)` を付ける
pub(crate) fn called(text: &str, names: &[String], t: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let mut at: Vec<usize> = Vec::new();
    for n in names {
        for k in s.uses(n) {
            let next = s.after_primes(k);
            if s.tok(next) != Some(&crate::parser::Tok::LParen) || !argument(&s, next) {
                at.push(s.end(next - 1));
            }
        }
    }
    at.sort_unstable();
    let (mut out, mut from) = (String::new(), 0);
    for p in at {
        out += &s.chars(from, p);
        out += &format!("({t})");
        from = p;
    }
    out + &s.chars(from, s.len())
}

/// 字句 `open` の括弧の中が、引数 1 つか（組 $\mathbf r\,(1,2)$ は積）
pub(crate) fn argument(s: &Scan, open: usize) -> bool {
    s.close(open).is_some_and(|end| s.arguments(open, end).len() == 1)
}
