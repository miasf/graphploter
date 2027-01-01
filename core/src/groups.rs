//! 有限の群（文書 42 の ST5）: 部分群・剰余類・正規・商群・準同型・作用を、教科書の書き方のまま。
//!
//! | 書き方 | 計算エンジンの文 |
//! |---|---|
//! | $H\le G$・$H\trianglelefteq G$ | `H<=G`・`H⊴G` |
//! | $\langle a,b\rangle$ | `@dot(a,b)`（2 つ）・`@gen(…)`（ほか） |
//! | $gH$・$a+H$・$G/H$・$[G:H]$・$gHg^{-1}$・$\{gH\mid g\in G\}$ | `gH`・`a+H`・`G/H`・`[G:H]`・`gHg^(-1)`・`⦃gH∣g∈G⦄` |
//! | $\operatorname{ord}(a)$・$\operatorname{Sub}(G)$・$Z(G)$・$C_G(a)$・$N_G(H)$・$[G,G]$ | `{ord}(a)`・`{Sub}(G)`・`Z(G)`・`C_(G)(a)`・`N_(G)(H)`・`[G,G]` |
//! | $f:G\to K$ と $f(x)=\dots$、$\ker f$・$\operatorname{im}f$・$G/\ker f\cong\operatorname{im}f$ | `f:G→K`、`@ker f`・`Im f`・`G/ @ker f≅ Im f` |
//! | $G\curvearrowright X$ と $g\cdot x=\dots$、$G\cdot x$・$G_x$・$X^g$・$X/G$ | `G↷X`、`G*x`・`G_(x)`・`X^(g)`・`X/G` |
//!
//! 群は $\mathbb Z/n\mathbb Z$・$(\mathbb Z/n\mathbb Z)^\times$・$S_n$・$A_n$・$D_n$・$Q_8$・$V_4$ と、その直積。元は番号で持ち（[`table`]）、文は定義のとおり全部の元で調べる
//! （[`eval`]）。だから短い書き方と定義の行は、別の道で同じ答えになる。
//!
//! - 入口は [`open`]（`generic::open` の頭）。**群の言葉（上の表）を使った行だけ**を受け持ち、`@group(番号)` に替えて `views/groups.rs` が描く。
//!   $S_n$ の元の集合・$\mathbb Z/n\mathbb Z$ を動く文・置換の積は、今までの道（`textbook` の `permutations`・`residue_sets`）のまま
//! - 数になる行 $|H|$・$[G:H]$ は、数の文に替えて今までの道に渡す
//! - 群の言葉で決めた名前 $H=\langle4\rangle$ の行は、ほかの機能には $\{0,4,8\}$ として渡す（渡せないものは外す）
//! - $H=\{0,4,8\}$ は整数の集合。$H\le G$・$H\trianglelefteq G$ の行があれば $G$ の中で読み、そう読んだと書く

use std::cell::RefCell;
use std::rc::Rc;

use crate::eval::Params;

pub(crate) mod eval;
mod plain;
pub(crate) mod read;
pub(crate) mod table;

use eval::{defect_text, element, set_text, text, Action, Map, World, V};
use read::{Line, E};
use table::{Group, Kind, Part};

/// 行の図
#[derive(Debug, Clone)]
pub(crate) enum Picture {
    /// 剰余類の色分け: 群の元 G を H で分ける。`left`: 色は左の剰余類か。`mark`: 今の g。`still`: g をスライダーが動かすので、▶ を付けない
    Cosets { u: Rc<Group>, g: Part, h: Part, left: bool, mark: Option<usize>, still: bool },
    /// 演算表を剰余類の順に並べて、色分けしたもの
    Table { u: Rc<Group>, cosets: Vec<Part>, normal: bool },
    /// 元の組分け（共役類・中心など）: 名前と、番号
    Parts { u: Rc<Group>, parts: Vec<(String, Part)> },
    /// 部分群の束: 名前・元の数・正規か、と線
    Lattice { nodes: Vec<(String, usize, bool)>, edges: Vec<(usize, usize)> },
    /// 準同型: 左は核の剰余類、右は行き先
    Hom(Rc<Map>),
    /// 作用: 点と、軌道。`mark` は今の点の番号
    Action { act: Rc<Action>, mark: Option<usize>, mover: Option<usize> },
}

/// 行の答え
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    pub notes: Vec<String>,
    /// 使った定義とスライダーの名前
    pub uses: Vec<String>,
    pub defines: Option<String>,
    pub picture: Option<Picture>,
}

/// 行の読み方
enum Read {
    /// ほかの機能の行
    Other,
    Shown(Box<Shown>),
    /// 数になった行
    Text(String, Shown),
}

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 数の文に替えた行の、使った名前と注
    static TOLD: RefCell<Shown> = RefCell::new(Shown::default());
}

/// 行 `@group(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    let t = source.trim();
    if !t.starts_with("@group(") {
        return None;
    }
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == t).map(|x| x.1.clone()))
}

/// 行を読んだ後に、数に替えた行の使った名前と注を付ける
pub(crate) fn explain(params: &Params) {
    TOLD.with(|t| {
        let t = t.borrow();
        note(&t.uses, params);
        t.notes.iter().for_each(|n| crate::expand::add_note(n));
    });
}

pub(crate) fn note(names: &[String], params: &Params) {
    crate::space::note(names, params);
}

/// 群の言葉だけの記号（ほかの機能には読めない）
fn worded(line: &str) -> bool {
    ["⊴", "⋬", "⊲", "↷", "@gen(", "@groupmap("].iter().any(|w| line.contains(w))
}

/// 部分群 H ≤ G か作用 G ↷ X と書いて、G を群として使うと言っている行か
pub(crate) fn as_group(line: &str) -> bool {
    let name = |e: &E| matches!(e, E::Name(n) if n.starts_with(char::is_uppercase));
    line.contains('↷') || line.contains("<=") && matches!(read::line(line), Some(Line::Row(E::Rel('≤', a, b))) if name(&b) && !matches!(*a, E::Name(ref n) if !n.starts_with(char::is_uppercase)))
}

/// 群の行だけが使う宣言の行か（`web/src/lib/groupText.ts` が、定義としてほかの行へ渡すもの）
fn declares(line: &str) -> bool {
    // |z|≤1・a≤2・x+y≤r は、部分群 H ≤ G ではなく、数の条件
    let amount = |t: &str| t.contains(|c: char| c.is_ascii_digit()) && t.trim().parse::<f64>().is_ok() || ["abs(", "Re ", "Re(", "Im ", "Im(", "+", "^"].iter().any(|w| t.contains(w));
    if line.contains("<=") && !line.contains(['⊆', '⊴', '→', '↷', '⟨']) && line.split("<=").any(amount) {
        return false;
    }
    let signed = ["⊆", "<=", "⊴", "↷", "→", "*", "@groupmap(", "@op(sign"].iter().any(|w| line.contains(w));
    signed && (worded(line) || line.starts_with("@op(sign") || matches!(read::line(line), Some(Line::Map(_, _, _, None) | Line::Rule(..)) | Some(Line::Row(E::Rel('≤' | '⊆', ..)))))
}

/// 群が出てくるかもしれない行か（字の並びだけ）
fn maybe(line: &str) -> bool {
    let ring = |l: &str| l.split('(').skip(1).any(|t| t.split(')').next().is_some_and(|t| t.trim().contains(' ') && t.chars().all(|c| c.is_ascii_digit() || c == ' ')));
    let digit = |w: &str| line.match_indices(w).any(|(k, _)| line[k + w.len()..].starts_with(|c: char| c.is_ascii_digit() || c == '('));
    worded(line) || line.contains("ℤ/") || line.contains("{ord} (") || line.contains("{ord}(") || line.contains("{Aut}") || ["S_", "A_", "D_", "Q_", "V_", "frak_S}_"].iter().any(|w| digit(w)) || line.contains("sign") && line.contains("@ker") || ring(line)
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、群の言葉を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    TOLD.with(|t| *t.borrow_mut() = Shown::default());
    rows.iter_mut().for_each(|r| if let Some(t) = worded_claim(r).or_else(|| worded_map(r, src)) { *r = t });
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) {
        // 画面が群の行のために渡した宣言 H⊆G・g·x=… は、群が無ければ誰の定義でもない。写像の宣言 f:X→Y は、写像の行（views/mappings.rs）も使う
        let kept: Vec<&str> = src.lines().filter(|l| !declares(l) || !worded(l) && matches!(read::line(l), Some(Line::Map(_, _, _, None)))).collect();
        return Ok((kept.len() < src.lines().count()).then(|| kept.join("\n")));
    }
    let first: Vec<(&str, Option<Line>)> = src.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| (l, read::line(l))).collect();
    let known: Vec<Line> = first.iter().filter_map(|x| x.1.clone()).collect();
    let others: Vec<(&str, Option<Line>)> = first.into_iter().map(|(t, l)| (t, l.map(|l| read::settled(l, &known)))).collect();
    // 文に直した行 A_4 = [S_4,S_4] は、名前を決めない
    let taken: Vec<Line> = others.iter().filter(|x| !matches!(&x.1, Some(Line::Row(E::Rel('=', a, _))) if matches!(**a, E::Name(_)))).filter_map(|x| read::taken(x.0)).collect();
    let lines = |own: Option<&Line>| -> Vec<Line> { others.iter().filter_map(|x| x.1.clone()).chain(own.cloned()).chain(taken.iter().cloned()).collect() };
    let mut mine: Vec<String> = Vec::new();
    for r in rows.iter_mut() {
        let t = r.trim().to_string();
        let own = read::line(&t).map(|l| read::settled(l, &known));
        let syntactic = worded(&t);
        let Some(line) = own else {
            if syntactic {
                return Err(unread(&t));
            }
            continue;
        };
        // 矢印の行 f: ℤ/6ℤ → ℤ/6ℤ, x ↦ 2x の核と像だけの行は、今までの道
        if let Line::Row(E::Word("ker" | "im", _, args)) = &line {
            if others.iter().any(|(t, l)| t.starts_with("@arrow") && matches!((l, args.as_slice()), (Some(Line::Map(m, ..)), [E::Name(n)]) if m == n)) {
                continue;
            }
        }
        let w = World::new(params, &lines(Some(&line)));
        if w.groups.is_empty() && !syntactic && !maybe(&t) && !others.iter().any(|x| maybe(x.0)) {
            continue;
        }
        match answer(&w, &line, &t) {
            Ok(Read::Other) => {
                if syntactic {
                    return Err(unread(&t));
                }
            }
            Ok(Read::Shown(mut s)) => {
                s.uses = w.used.take();
                s.notes.extend(w.notes.take());
                *r = remember(&t, *s);
                mine.push(t.clone());
            }
            Ok(Read::Text(text, mut s)) => {
                s.uses = w.used.take();
                s.notes.extend(w.notes.take());
                TOLD.with(|t| *t.borrow_mut() = s);
                *r = text;
            }
            // 読めない行の名前を使っているなら、ほかの機能の行かもしれない
            // 置換を組・集合の中の元に使う行は、群の言葉で読めなくても、集合の集合の道（views/set_of_sets）が読む
            Err(_) if !syntactic && crate::views::set_of_sets::perms::inside(&t, &|s| symmetric(s, &others)) => {}
            Err(e) if w.strong.get() && (!w.missing.get() || syntactic) || syntactic => return Err(e),
            Err(_) => {}
        }
    }
    // ほかの機能に渡す一覧（答えた行そのものは外す）
    let mut changed = false;
    let all = lines(None);
    let out: Vec<String> = others
        .iter()
        .filter_map(|(l, read)| {
            if mine.iter().any(|m| m == l) {
                changed = true;
                return None;
            }
            let Some(line) = read else {
                changed |= worded(l);
                return (!worded(l)).then(|| l.to_string());
            };
            let new = passed(params, &all, line, l);
            changed |= new.as_deref() != Some(*l);
            new
        })
        .collect();
    Ok(changed.then(|| out.join("\n")))
}

/// $G$ は巡回群・可換群（アーベル群）の行を、定義の式に
fn worded_claim(line: &str) -> Option<String> {
    let t = line.trim().trim_end_matches("である").trim_end_matches("です").trim();
    let (g, what) = t.rsplit_once('は')?;
    let g = g.trim();
    // 群の名前か、群の書き方だけ
    let plain = g.starts_with(|c: char| c.is_ascii_uppercase()) && g.len() <= 6 || g.starts_with("ℤ/") || g.starts_with("(ℤ/");
    if !plain || !matches!(read::line(g), Some(Line::Row(_))) {
        return None;
    }
    let mut letters = ["a", "b", "g", "h", "k"].into_iter().filter(|c| !g.contains(c));
    let (a, b) = (letters.next()?, letters.next()?);
    match what.trim() {
        "巡回群" => Some(format!("@exists({a}∈{g}) @gen({a}) ={g}")),
        "可換群" | "アーベル群" | "可換" => Some(format!("@forall({a}∈{g}) @forall({b}∈{g}) {a}*{b}={b}*{a}")),
        _ => None,
    }
}

/// 群の写像 `@groupmap(f;A;B)` の、$f$ は単射・全射・全単射・準同型・同型の行を、定義の式に
fn worded_map(line: &str, src: &str) -> Option<String> {
    let t = line.trim().trim_end_matches("である").trim_end_matches("です").trim();
    let (f, what) = t.rsplit_once('は')?;
    let f = f.trim();
    let (a, b) = src.lines().find_map(|l| {
        let inner = l.trim().strip_prefix("@groupmap(")?.strip_suffix(')')?;
        let [n, a, b] = inner.split(';').map(str::trim).collect::<Vec<_>>()[..] else { return None };
        (n == f || format!("{{{n}}}") == f).then_some((a, b))
    })?;
    let taken = |c: &&str| *c != f && !a.contains(*c) && !b.contains(*c);
    let mut letters = ["u", "v", "a", "b", "g", "h"].into_iter().filter(taken);
    let (x, y) = (letters.next()?, letters.next()?);
    let one = format!("(@forall({x}∈{a}) @forall({y}∈{a}) ({f}({x})={f}({y})⇒{x}={y}))");
    let onto = format!("(@forall({y}∈{b}) @exists({x}∈{a}) {f}({x})={y})");
    // 積の書き方は、ℤ/nℤ なら和
    let sign = |g: &str| if g.starts_with("ℤ/") && !g.contains("^(×)") { '+' } else { '*' };
    let additive = |g: &str| src.lines().find_map(|l| l.split_once('=').filter(|(n, _)| n.trim() == g)).map_or(sign(g), |(_, r)| sign(r.trim()));
    let kept = format!("(@forall({x}∈{a}) @forall({y}∈{a}) {f}({x}{}{y})={f}({x}){}{f}({y}))", additive(a), additive(b));
    Some(match what.trim().trim_end_matches("写像") {
        "単射" => one,
        "全射" => onto,
        "全単射" => format!("{one}∧{onto}"),
        "準同型" | "群準同型" => kept,
        "同型" | "群同型" => format!("{kept}∧{one}∧{onto}"),
        _ => return None,
    })
}

/// 対称群の文か、対称群に付けた名前か（文の形だけで見る）
fn symmetric(text: &str, others: &[(&str, Option<Line>)]) -> bool {
    let own = |t: &str| t.starts_with("S_") || t.starts_with("{frak_S}_");
    let t = text.trim();
    own(t) || others.iter().any(|(l, _)| l.split_once('=').is_some_and(|(h, r)| h.trim() == t && (own(r.trim()) || r.contains("∈S_") || r.contains("∈ {frak_S}_"))))
}

fn unread(line: &str) -> String {
    if line.contains("@gen(") {
        return "⟨X⟩ は、内積 ⟨a, b⟩ か、群の元で生成する部分群 ⟨a⟩ です。部分群なら、群の行 G = ℤ/12ℤ などを足すか、⟨(1 2), (1 2 3)⟩ のように置換で書いてください".into();
    }
    if line.contains('↷') {
        return "作用の行は G ↷ X（群と、作用する集合）の形で書いてください".into();
    }
    "この群の書き方は、まだ読めません（読めるのは、ℤ/nℤ・(ℤ/nℤ)^×・S_n・A_n・D_n・Q_8・V_4 と、その直積・部分群です）".into()
}

/// 群の言葉で決めた行を、ほかの機能に渡す文（渡せなければ None）
fn passed(params: &Params, all: &[Line], line: &Line, text: &str) -> Option<String> {
    match line {
        Line::Def(_, Some(_), _) => Some(text.into()),
        Line::Def(_, None, e) if torus(e) => Some(text.into()),
        Line::Def(name, None, e) => {
            let w = World::new(params, all);
            let v = w.eval(e, &Vec::new());
            if !w.strong.get() || w.missing.get() {
                return (!worded(text)).then(|| text.into());
            }
            let head = text.split_once('=').map_or(name.as_str(), |x| x.0);
            match v.ok()? {
                V::Set(u, p) if matches!(u.kind, Kind::Residues(_)) => Some(format!("{head}=(⦃{}⦄)", p.iter().map(ToString::to_string).collect::<Vec<_>>().join(","))),
                V::Num(n, 1) => Some(format!("{head}={n}")),
                _ => None,
            }
        }
        // 宣言だけの行・作用の決め方は、ほかの機能の定義ではない（画面が、群の行のために渡している）
        Line::Map(_, _, _, None) if !text.starts_with("@op(") || text.starts_with("@op(sign") => None,
        Line::Map(..) => (!text.starts_with("@groupmap(")).then(|| text.into()),
        Line::Acts(..) => None,
        Line::Rule(..) => None,
        // H ≤ G・H ⊆ G の行は、名前を決める行ではない
        Line::Row(E::Rel('≤' | '<' | '⊴' | '⊆' | '⊊', a, _)) if matches!(**a, E::Name(_)) || worded(text) => None,
        Line::Row(_) | Line::Taken(_) => Some(text.into()),
    }
}

fn remember(line: &str, s: Shown) -> String {
    let n = line.bytes().chain(format!("{s:?}").bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@group({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 名前 1 つの、書いた形
fn screen(e: &E) -> Option<String> {
    if let E::Name(n) = e { Some(crate::expand::screen_name(n)) } else { None }
}

/// 行の答え
fn answer(w: &World, line: &Line, source: &str) -> Result<Read, String> {
    match line {
        Line::Def(_, None, e) | Line::Row(e) if torus(e) => Ok(Read::Other),
        Line::Def(name, None, e) => {
            // 写像・番号つきの群の名前 f = …・もう決めた名前は、ほかの道
            let v = w.eval(e, &Vec::new())?;
            // 作用する集合 X={0,1}^4: 組が長くて図にできなくても、名前として使える
            if let V::List(items) = &v {
                let long = items.iter().any(|x| matches!(x, V::Tuple(t) if t.len() > 3));
                if long && w.acts.iter().any(|(_, x)| *x == E::Name(name.clone())) {
                    w.uses("↷");
                    return Ok(Read::Shown(Box::new(Shown { kind: format!("{} = {}（組 {} 個）", crate::expand::screen_name(name), clipped(&text(&v)), items.len()), defines: Some(name.clone()), ..Shown::default() })));
                }
            }
            if !w.strong.get() {
                return Ok(Read::Other);
            }
            if let V::Num(n, d) = v {
                let head = source.split_once('=').map_or("", |x| x.0);
                return Ok(Read::Text(format!("{head}={}", number(n, d)), Shown::default()));
            }
            if matches!(v, V::Truth(_)) {
                return Ok(Read::Other);
            }
            let mut s = value(w, e, &v)?;
            s.kind = format!("{} = {}", crate::expand::screen_name(name), s.kind);
            s.defines = Some(name.clone());
            // 図はどれも同じ場所に描くので、名前を決める行は答えだけ（使う行の図と重ならないように）
            if s.picture.take().is_some() {
                s.notes.push(format!("図は、{0} だけの行や、{0} を使う行（剰余類・Sub・作用）に出ます", crate::expand::screen_name(name)));
            }
            Ok(Read::Shown(Box::new(s)))
        }
        Line::Def(_, Some(_), _) | Line::Taken(_) => Ok(Read::Other),
        Line::Map(name, a, b, rule) => {
            // 前からある矢印の行は、今までの図のまま
            if source.starts_with("@arrow") || source.starts_with("@op(") && name != "sgn" {
                return Ok(Read::Other);
            }
            for e in [a, b] {
                let v = w.eval(e, &Vec::new())?;
                w.as_group(&v).map_err(|e| { w.strong.set(false); e })?;
            }
            let _ = rule;
            w.strong.set(true);
            let f = w.map(name)?;
            let mut s = homomorphism(w, &f);
            s.defines = Some(format!("{name}→"));
            Ok(Read::Shown(Box::new(s)))
        }
        Line::Acts(g, x) => {
            let act = w.action(Some(&w.eval(g, &Vec::new())?), Some(&w.eval(x, &Vec::new())?))?;
            let mut s = acting(&act);
            s.defines = Some("↷".into());
            Ok(Read::Shown(Box::new(s)))
        }
        Line::Rule(g, _, _) => {
            if w.acts.is_empty() {
                return Ok(Read::Other);
            }
            let act = w.action(None, None)?;
            let mut s = acting(&act);
            s.kind = format!("作用の決め方。{}", s.kind);
            s.defines = Some(format!("{g}·"));
            Ok(Read::Shown(Box::new(s)))
        }
        Line::Row(e) => {
            if is_statement(e) {
                return statement(w, e);
            }
            // 元が 2 つの ⟨a, b⟩ は、群の元と分かるときだけ生成する部分群
            if let E::Gen(items, true) = e {
                let v = items.iter().map(|e| w.eval(e, &Vec::new())).collect::<Result<Vec<_>, _>>()?;
                if !v.iter().any(|v| matches!(v, V::Perm(_) | V::El(..) | V::Set(..))) {
                    if v.iter().all(|v| matches!(v, V::Num(..))) && w.only().is_some() {
                        TOLD.with(|t| t.borrow_mut().notes.push("⟨a, b⟩ は内積と読みました。生成する部分群なら、H = ⟨a, b⟩ か ⟨a, b⟩ ≤ G と書いてください".into()));
                    }
                    w.strong.set(false);
                    return Ok(Read::Other);
                }
            }
            let v = w.eval(e, &Vec::new())?;
            // 矢印の行 f: ℤ/6ℤ → ℤ/6ℤ, x ↦ 2x の核と像は、今までの図
            if !w.strong.get() || matches!(e, E::Name(n) if w.maps.contains_key(n)) {
                return Ok(Read::Other);
            }
            Ok(match v {
                V::Num(n, d) => Read::Text(number(n, d), Shown::default()),
                V::Perm(p) => {
                    let k = p.len().max(2);
                    let full: Vec<usize> = p.iter().copied().chain(p.len() + 1..=k).collect();
                    Read::Text(format!("{{permutation}}({k},{})", crate::permutation::rank(&full).unwrap_or(1)), Shown::default())
                }
                v => Read::Shown(Box::new(value(w, e, &v)?)),
            })
        }
    }
}

/// 剰余の集合の直積だけの式 ℤ/4ℤ×ℤ/5ℤ（今までの、トーラスの上の点の図のまま）
fn torus(e: &E) -> bool {
    match e {
        E::Residues(_) => true,
        E::Bin('×', a, b) => torus(a) && torus(b),
        _ => false,
    }
}

fn number(n: i128, d: i128) -> String {
    if d == 1 { n.to_string() } else { format!("({n})/({d})") }
}

fn is_statement(e: &E) -> bool {
    matches!(e, E::Rel(..) | E::And(_) | E::Or(_) | E::Not(_) | E::Imp(..) | E::Iff(..) | E::Quant(..))
}

/// 集合の呼び方
fn describe(u: &Rc<Group>, p: &Part) -> String {
    let what = if u.is_subgroup(p) { if p.len() == u.len() { "群" } else { "部分群" } } else { "集合" };
    format!("{what} {}（元 {} 個）", set_text(u, p), p.len())
}

/// 集合 `p` を含む、式の一覧の群（無ければ全体）
fn home(w: &World, u: &Rc<Group>, p: &Part) -> Part {
    let mut best: Option<Part> = None;
    for e in w.groups.iter().chain(&w.inside.values().cloned().collect::<Vec<_>>()) {
        if let Ok(V::Set(x, q)) = w.eval(e, &Vec::new()) {
            if x == *u && u.is_subgroup(&q) && p.iter().all(|k| q.binary_search(k).is_ok()) && best.as_ref().is_none_or(|b| q.len() > b.len()) {
                best = Some(q);
            }
        }
    }
    best.unwrap_or_else(|| u.whole())
}

/// 集合の集まりが、ある部分群の剰余類の全部なら、H と、左の剰余類か（右とも同じなら左）
fn as_cosets(sets: &[Part], u: &Rc<Group>) -> Option<(Part, Part, bool)> {
    let h = sets.iter().find(|s| s.contains(&u.unit))?.clone();
    if !u.is_subgroup(&h) {
        return None;
    }
    let mut g: Part = sets.iter().flatten().copied().collect();
    g.sort_unstable();
    if g.windows(2).any(|w| w[0] == w[1]) || !u.is_subgroup(&g) {
        return None;
    }
    let sorted = |mut v: Vec<Part>| { v.sort(); v };
    let mine = sorted(sets.to_vec());
    [true, false].into_iter().find(|left| sorted(u.cosets(&g, &h, *left)) == mine).map(|left| (g, h, left))
}

/// 値の行の答え
fn value(w: &World, e: &E, v: &V) -> Result<Shown, String> {
    let mut s = Shown { kind: text(v), ..Shown::default() };
    match v {
        V::Set(u, p) => {
            s.kind = describe(u, p);
            let g = home(w, u, p);
            if let Some((h, left, mark)) = coset_form(w, e, u) {
                let c = |left: bool| if left { u.times(&[mark], &h) } else { u.times(&h, &[mark]) };
                let (l, r) = (c(true), c(false));
                s.kind = format!("{}剰余類 {}（元 {} 個）", if u.additive() || l == r { "" } else if left { "左" } else { "右" }, set_text(u, p), p.len());
                let x = &u.labels[mark];
                if !u.additive() {
                    s.notes.push(if l == r { format!("g = {x} では gH = Hg") } else { format!("g = {x} では gH = {}、Hg = {} で違います", set_text(u, &l), set_text(u, &r)) });
                }
                s.picture = Some(Picture::Cosets { u: u.clone(), g, h, left, mark: Some(mark), still: steered(w) });
                return Ok(s);
            }
            let rest: Part = g.iter().copied().filter(|k| p.binary_search(k).is_err()).collect();
            if u.is_subgroup(p) && p.len() < g.len() {
                s.picture = Some(Picture::Cosets { u: u.clone(), g, h: p.clone(), left: true, mark: Some(u.unit), still: false });
                let gens = u.generators(p);
                if !gens.is_empty() {
                    s.notes.push(format!("生成元の例: ⟨{}⟩", gens.iter().map(|k| u.labels[*k].clone()).collect::<Vec<_>>().join(", ")));
                }
            } else {
                let mut parts = vec![(crate::groups::short(e), p.clone())];
                if !rest.is_empty() {
                    parts.push(("ほか".into(), rest));
                }
                s.picture = Some(Picture::Parts { u: u.clone(), parts });
            }
            match e {
                E::Word("ker" | "im", _, args) => {
                    if let [E::Name(n)] = args.as_slice() {
                        if let Ok(f) = w.map(n) {
                            if let Some(t) = broken_text(&f) {
                                s.notes.push(format!("{} は準同型ではありません（{t}）", f.name));
                            }
                            s.picture = Some(Picture::Hom(f));
                        }
                    }
                }
                E::Bracket(..) => s.notes.push("すべての交換子 aba⁻¹b⁻¹ が生成する部分群です".into()),
                _ => {}
            }
        }
        V::Quot(u, g, h, c) => {
            s.kind = format!("剰余類 {} 個: {}", c.len(), several(u, c));
            s.notes.push(format!("|G| = [G:H]·|H|: {} = {} · {}", g.len(), c.len(), h.len()));
            let bad = u.abnormal(h, g);
            s.notes.push(match bad {
                None => "H は正規なので、剰余類どうしの演算が決まり、G/H は群です（図は、その演算表）".into(),
                Some((x, y)) => format!("H は正規ではないので、G/H は群になりません（g = {}、h = {} で ghg⁻¹ = {}）", u.labels[x], u.labels[y], u.labels[u.conjugate(x, y)]),
            });
            s.picture = Some(Picture::Table { u: u.clone(), cosets: c.clone(), normal: bad.is_none() });
        }
        V::List(items) => {
            let sets: Vec<(&Rc<Group>, &Part)> = items.iter().filter_map(|x| if let V::Set(u, p) = x { Some((u, p)) } else { None }).collect();
            if let (Some((u, _)), true) = (sets.first(), sets.len() == items.len() && sets.iter().all(|x| x.0 == sets[0].0)) {
                let parts: Vec<Part> = sets.iter().map(|x| x.1.clone()).collect();
                if matches!(e, E::Word("Sub", ..)) {
                    let g = parts.last().cloned().unwrap_or_default();
                    lattice(u, &g, &parts, &mut s);
                } else if let Some((g, h, left)) = as_cosets(&parts, u) {
                    s.kind = format!("剰余類 {} 個: {}", parts.len(), several(u, &parts));
                    let same = u.abnormal(&h, &g).is_none();
                    if !u.additive() {
                        s.notes.push(if same { "左の剰余類と右の剰余類は同じです（H は正規）".into() } else { format!("{}の剰余類への分け方です。左と右で分け方が違います（H は正規でない）", if left { "左" } else { "右" }) });
                    }
                    s.picture = Some(if left { Picture::Table { u: (*u).clone(), cosets: u.cosets(&g, &h, true), normal: same } } else { Picture::Cosets { u: (*u).clone(), g, h, left, mark: None, still: false } });
                } else {
                    s.kind = format!("{} 個の集合: {}", parts.len(), several(u, &parts));
                    let mut seen: Part = parts.iter().flatten().copied().collect();
                    let n = seen.len();
                    seen.sort_unstable();
                    seen.dedup();
                    if seen.len() == n {
                        if matches!(e, E::Word("Cl", ..)) {
                            s.kind = format!("共役類 {} 個: {}", parts.len(), several(u, &parts));
                            s.notes.push(format!("元の数の和: {} = {n}", parts.iter().map(|p| p.len().to_string()).collect::<Vec<_>>().join(" + ")));
                        }
                        s.picture = Some(Picture::Parts { u: (*u).clone(), parts: parts.into_iter().map(|p| (u.labels[p[0]].clone(), p)).collect() });
                    }
                }
            } else {
                s.kind = format!("{} 個: {}", items.len(), clipped(&text(v)));
                // 軌道・動かない点・軌道の全部
                if let Ok(act) = w.action(None, None) {
                    let at = |x: &V| act.points.iter().position(|p| p == x);
                    let mut mark = None;
                    let mut mover = None;
                    match e {
                        E::Bin('/', ..) => s.kind = format!("軌道 {} 個: {}", items.len(), clipped(&text(v))),
                        E::Bin('*', ..) | E::Word("Orb", ..) => {
                            s.kind = format!("軌道 {}（点 {} 個）", clipped(&text(v)), items.len());
                            let point = match e { E::Bin(_, _, x) => w.eval(x, &Vec::new()).ok(), E::Word(_, _, x) => x.first().and_then(|x| w.eval(x, &Vec::new()).ok()), _ => None };
                            mark = point.as_ref().and_then(at);
                            if let Some(k) = mark {
                                let stab = act.stabilizer(k);
                                s.notes.push(format!("|G| = |軌道|·|固定群|: {} = {} · {}", act.group.1.len(), items.len(), stab.len()));
                            }
                        }
                        E::Bin('^', _, g) => {
                            s.kind = format!("動かない点 {} 個: {}", items.len(), clipped(&text(v)));
                            mover = w.eval(g, &Vec::new()).ok().and_then(|g| eval::index(&act.group.0, &g).ok()).and_then(|g| act.group.1.binary_search(&g).ok());
                        }
                        E::Word("Fix", _, g) => {
                            s.kind = format!("動かない点 {} 個: {}", items.len(), clipped(&text(v)));
                            mover = g.first().and_then(|g| w.eval(g, &Vec::new()).ok()).and_then(|g| eval::index(&act.group.0, &g).ok()).and_then(|g| act.group.1.binary_search(&g).ok());
                        }
                        _ => {}
                    }
                    s.picture = Some(Picture::Action { act, mark, mover });
                }
            }
        }
        V::El(u, k) => {
            s.kind = format!("{} の元 {}（位数 {}）", u.name, u.labels[*k], u.order(*k));
            let own = u.span(&[*k]);
            s.picture = Some(Picture::Cosets { u: u.clone(), g: u.whole(), h: own, left: true, mark: Some(u.unit), still: false });
            s.notes.push(format!("図の色は、⟨{}⟩ の剰余類です", u.labels[*k]));
        }
        V::Perm(p) => s.kind = format!("置換 {}", table::cycles(p)),
        V::Map(f) => s = homomorphism(w, f),
        _ => {}
    }
    if let (V::Set(u, p), true) = (v, matches!(e, E::Word("Stab", ..)) || matches!(e, E::Sub(a, _) if !matches!(**a, E::Gen(..)) && eval::named(e).is_none()) || matches!(e, E::Name(n) if !w.defs.contains_key(n) && eval::named(e).is_none())) {
        s.kind = format!("固定群 {}（元 {} 個）", set_text(u, p), p.len());
    }
    Ok(s)
}

/// 行が使った名前に、スライダーがあるか
fn steered(w: &World) -> bool {
    w.used.borrow().iter().any(|n| w.params.contains_key(n))
}

/// 長い並びは途中まで
fn clipped(t: &str) -> String {
    if t.chars().count() <= 160 { t.into() } else { format!("{}…", t.chars().take(150).collect::<String>()) }
}

fn several(u: &Group, c: &[Part]) -> String {
    clipped(&c.iter().map(|c| set_text(u, c)).collect::<Vec<_>>().join("、"))
}

/// 図の札に使う短い名前
fn short(e: &E) -> String {
    screen(e).unwrap_or_else(|| match e {
        E::Word("Z", ..) => "中心".into(),
        E::Word("C", ..) => "中心化群".into(),
        E::Word("N", ..) => "正規化群".into(),
        E::Word("Cl", ..) => "共役類".into(),
        E::Call(f, _) if matches!(&**f, E::Name(n) if n == "Z") => "中心".into(),
        _ => "この集合".into(),
    })
}

/// $gH$・$Hg$・$a+H$ の形なら、H・左か・g
fn coset_form(w: &World, e: &E, u: &Rc<Group>) -> Option<(Part, bool, usize)> {
    let (c, a, b) = match e {
        E::Bin(c @ ('*' | '+'), a, b) => (*c, &**a, &**b),
        // H(1 3)
        E::Call(a, v) if v.len() == 1 => ('*', &**a, &v[0]),
        _ => return None,
    };
    if (c == '+') != u.additive() {
        return None;
    }
    let (x, y) = (w.eval(a, &Vec::new()).ok()?, w.eval(b, &Vec::new()).ok()?);
    let part = |v: &V| if let V::Set(o, p) = v { p.iter().map(|k| eval::index(u, &element(o, *k)).ok()).collect::<Option<Part>>().filter(|p| u.is_subgroup(p)) } else { None };
    let one = |v: &V| if matches!(v, V::Set(..) | V::List(_)) { None } else { eval::index(u, v).ok() };
    if let (Some(g), Some(h)) = (one(&x), part(&y)) {
        return Some((h, true, g));
    }
    let (h, g) = (part(&x)?, one(&y)?);
    Some((h, false, g))
}

fn lattice(u: &Rc<Group>, g: &Part, all: &[Part], s: &mut Shown) {
    let normal: Vec<bool> = all.iter().map(|h| u.abnormal(h, g).is_none()).collect();
    let count = normal.iter().filter(|n| **n).count();
    s.kind = format!("部分群 {} 個（正規なもの {count} 個）", all.len());
    let name = |h: &Part| {
        if h.len() == g.len() { "G".into() } else { format!("⟨{}⟩", u.generators(h).iter().map(|k| u.labels[*k].clone()).collect::<Vec<_>>().join(", ")).replace("⟨⟩", &format!("{{{}}}", u.unit_text())) }
    };
    s.notes.push(clipped(&all.iter().map(|h| format!("{}（{} 個）", name(h), h.len())).collect::<Vec<_>>().join("、")));
    s.notes.push("図は包含の束です（下ほど元が少なく、線は、間にほかの部分群が無い包含）。正規な部分群は色を変えてあります".into());
    let on: Vec<Vec<bool>> = all.iter().map(|h| u.marks(h)).collect();
    let within = |a: usize, b: usize| all[a].len() < all[b].len() && all[a].iter().all(|k| on[b][*k]);
    let mut edges = Vec::new();
    for a in 0..all.len() {
        for b in a + 1..all.len() {
            if within(a, b) && !(a + 1..b).any(|c| within(a, c) && within(c, b)) {
                edges.push((a, b));
            }
        }
    }
    s.picture = Some(Picture::Lattice { nodes: all.iter().zip(&normal).map(|(h, n)| (name(h), h.len(), *n)).collect(), edges });
}

/// 準同型でない組の文
fn broken_text(f: &Map) -> Option<String> {
    let (a, b) = f.broken()?;
    let (g, k) = (&f.from.0, &f.to.0);
    let (x, y) = (&g.labels[a], &g.labels[b]);
    let ab = if g.additive() { format!("{x} + {y}") } else { format!("{x} · {y}") };
    let (p, q) = (&k.labels[f.at(a)], &k.labels[f.at(b)]);
    let pq = if k.additive() { format!("{p} + {q}") } else { format!("{p} · {q}") };
    Some(format!("反例: {0}({ab}) = {1}、{0}({x}) と {0}({y}) の{2} {pq} = {3}", f.name, k.labels[f.at(g.op(a, b))], if k.additive() { "和" } else { "積" }, k.labels[k.op(f.at(a), f.at(b))]))
}

fn homomorphism(w: &World, f: &Rc<Map>) -> Shown {
    let mut s = Shown::default();
    w.strong.set(true);
    let (g, k) = (&f.from.0, &f.to.0);
    let bad = broken_text(f);
    s.kind = format!("写像 {}: {} → {}（{}）", f.name, g.name, k.name, if bad.is_none() { "準同型" } else { "準同型ではない" });
    if matches!(g.kind, Kind::Residues(_) | Kind::Product(..)) {
        s.notes.push("値は、代表元の選び方によりません（代表元を替えて、すべての場合で確かめた）".into());
    }
    match bad {
        Some(t) => s.notes.push(t),
        None => {
            let (ker, im) = (f.kernel(), f.image());
            s.notes.push(format!("核 {}、像 {}。{} = {} · {}（|G| = |ker {n}|·|im {n}|）", set_text(g, &ker), set_text(k, &im), f.from.1.len(), ker.len(), im.len(), n = f.name));
            s.notes.push(match (ker.len() == 1, im.len() == f.to.1.len()) {
                (true, true) => "核が単位元だけで、像が全体なので、同型です".into(),
                (true, false) => "核が単位元だけなので単射、全射ではありません".into(),
                (false, true) => "像が全体なので全射、単射ではありません".into(),
                _ => "単射でも全射でもありません".into(),
            });
        }
    }
    s.picture = Some(Picture::Hom(f.clone()));
    s
}

fn acting(act: &Rc<Action>) -> Shown {
    let mut s = Shown::default();
    let orbits = act.orbits();
    s.kind = format!("作用（群の元 {} 個、点 {} 個、軌道 {} 個）", act.group.1.len(), act.points.len(), orbits.len());
    s.notes.push(clipped(&format!("軌道: {}", orbits.iter().map(|o| format!("{{{}}}", o.iter().map(|k| text(&act.points[*k])).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("、"))));
    let fixed: usize = act.moves.iter().map(|m| m.iter().enumerate().filter(|(k, v)| k == *v).count()).sum();
    s.notes.push(format!("動かない点の数の平均: {fixed} / {} = {}（軌道の数と同じ）", act.group.1.len(), fixed / act.group.1.len().max(1)));
    s.picture = Some(Picture::Action { act: act.clone(), mark: None, mover: None });
    s
}

/// 文の行の答え
fn statement(w: &World, e: &E) -> Result<Read, String> {
    // 余りの多項式だけの文は、群の言葉が無いので、整数の文の道が答える（元の組を全部調べるのは、その道だけにする）
    if plain::residues_only(e) {
        return Ok(Read::Other);
    }
    let mut trail = Vec::new();
    let holds = w.truth(e, &Vec::new(), &mut trail)?;
    if !w.strong.get() {
        return Ok(Read::Other);
    }
    let mut s = Shown::default();
    let evidence = trail.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join("、");
    s.kind = match (holds, evidence.is_empty()) {
        (true, true) => "成り立つ（真）".into(),
        (true, false) => format!("成り立つ（真）。例: {evidence}"),
        (false, true) => "成り立たない（偽）".into(),
        (false, false) => format!("成り立たない（偽）。反例: {evidence}"),
    };
    if matches!(e, E::Quant('∀', ..)) && holds {
        s.notes.push("すべての元の組で確かめました".into());
    }
    if let E::Rel(c, a, b) = e {
        relation(w, *c, a, b, &mut s)?;
    } else if let Some((u, g, h)) = ranged(w, e) {
        s.picture = Some(Picture::Cosets { u, g, h, left: true, mark: None, still: false });
    }
    if let E::Rel('≤' | '<' | '⊴', a, _) = e {
        if let E::Name(n) = &**a {
            s.defines = Some(format!("{n}≤"));
        }
    }
    Ok(Read::Shown(Box::new(s)))
}

/// 文に出てくる、群 G とその部分群 H の範囲（図に使う）
fn ranged(w: &World, e: &E) -> Option<(Rc<Group>, Part, Part)> {
    let mut sets: Vec<(Rc<Group>, Part)> = Vec::new();
    let mut at = e;
    while let E::Quant(_, _, over, body) = at {
        if let Ok(V::Set(u, p)) = w.eval(over, &Vec::new()) {
            sets.push((u, p));
        }
        at = body;
    }
    let (u, h) = sets.iter().filter(|x| x.0.is_subgroup(&x.1)).min_by_key(|x| x.1.len())?.clone();
    let g = home(w, &u, &h);
    (h.len() < g.len()).then_some((u, g, h))
}

/// 関係 1 つの理由と図
fn relation(w: &World, c: char, a: &E, b: &E, s: &mut Shown) -> Result<(), String> {
    let (x, y) = w.sides(a, b, &Vec::new())?;
    let (x, y, c) = match c { '≥' => (y, x, '≤'), '>' => (y, x, '<'), c => (x, y, c) };
    let part = |v: &V, u: &Rc<Group>| -> Option<Part> { w.items(v).ok()?.iter().map(|k| eval::index(u, k).ok()).collect::<Option<std::collections::BTreeSet<_>>>().map(|p| p.into_iter().collect()) };
    let u = match (&x, &y) {
        (V::Set(u, _), V::Set(v, _)) => Some(if u.len() >= v.len() { u.clone() } else { v.clone() }),
        (V::Set(u, _), _) | (_, V::Set(u, _)) => Some(u.clone()),
        _ => None,
    };
    match (c, &u) {
        ('≤' | '<' | '⊴' | '⋬', Some(u)) => {
            let (Some(h), Some(g)) = (part(&x, u), part(&y, u)) else { return Ok(()) };
            let labels = &u.labels;
            if let Some(k) = h.iter().find(|k| g.binary_search(k).is_err()) {
                s.notes.push(format!("× 含まれていません: {} は右の群の元ではありません", labels[*k]));
                return Ok(());
            }
            s.notes.push(if h.is_empty() { "× 空集合です".into() } else { "○ 空でない".into() });
            let on = u.marks(&h);
            let open = h.iter().find_map(|a| h.iter().find(|b| !on[u.op(*a, **b)]).map(|b| table::Defect::Product(*a, *b)));
            let (sum, inverse) = if u.additive() { ("和", "−a") } else { ("積", "逆元") };
            s.notes.push(open.map_or(format!("○ {sum}で閉じている（{} 組すべて）", h.len() * h.len()), |d| format!("× {sum}で閉じていない: {}", defect_text(u, d))));
            let lone = h.iter().find(|a| !on[u.inv(**a)]).map(|a| table::Defect::Inverse(*a));
            s.notes.push(lone.map_or(format!("○ {inverse}も入る"), |d| format!("× {}", defect_text(u, d))));
            let sub = u.is_subgroup(&h);
            if matches!(c, '⊴' | '⋬') && sub {
                s.notes.push(match u.abnormal(&h, &g) {
                    None => "○ どの g でも gHg⁻¹ = H".into(),
                    Some((x, y)) => format!("× g = {}、h = {} で ghg⁻¹ = {} が H に入らない", labels[x], labels[y], labels[u.conjugate(x, y)]),
                });
            }
            if c == '<' && sub && h.len() == g.len() {
                s.notes.push("H = G なので、真の部分群ではありません（等しくてもよいなら ≤）".into());
            }
            if sub && u.is_subgroup(&g) {
                s.notes.push(format!("|G| = [G:H]·|H|: {} = {} · {}", g.len(), g.len() / h.len(), h.len()));
                s.picture = Some(Picture::Cosets { u: u.clone(), g, h, left: true, mark: None, still: false });
            } else {
                let rest = g.iter().copied().filter(|k| !on[*k]).collect();
                s.picture = Some(Picture::Parts { u: u.clone(), parts: vec![(crate::groups::short(a), h), ("ほか".into(), rest)] });
            }
        }
        ('≅' | '≇', _) => {
            let (g, h) = (w.as_group(&x)?, w.as_group(&y)?);
            s.notes.push(format!("元の数: 左 {} 個、右 {} 個", g.len(), h.len()));
            if let Some(f) = g.isomorphism(&h)? {
                let gens = g.generators(&g.whole());
                if !gens.is_empty() {
                    s.notes.push(format!("対応の例: {}（生成元の像。残りは演算で決まる）", gens.iter().map(|k| format!("{} ↦ {}", g.labels[*k], h.labels[f[*k]])).collect::<Vec<_>>().join("、")));
                }
            } else if g.len() == h.len() {
                let orders = |g: &Group| { let mut v: Vec<usize> = (0..g.len()).map(|k| g.order(k)).collect(); v.sort_unstable(); v };
                let (p, q) = (orders(&g), orders(&h));
                let differ = (1..=g.len()).find(|k| p.iter().filter(|v| *v == k).count() != q.iter().filter(|v| *v == k).count());
                s.notes.push(match differ {
                    Some(k) => format!("位数 {k} の元の数が違います（左 {} 個、右 {} 個）", p.iter().filter(|v| **v == k).count(), q.iter().filter(|v| **v == k).count()),
                    None => "生成元の像の選び方をすべて試しましたが、演算を保つ対応がありません".into(),
                });
            }
            // 第一同型定理 G/ker f ≅ im f
            if let (E::Bin('/', g, k), E::Word("im", _, v)) = (a, b) {
                if let (E::Word("ker", _, u), [E::Name(n)]) = (&**k, v.as_slice()) {
                    if u == v {
                        let f = w.map(n)?;
                        if w.eval(g, &Vec::new())? == V::Set(f.from.0.clone(), f.from.1.clone()) {
                            match broken_text(&f) {
                                Some(t) => s.notes.push(format!("{} は準同型ではないので、第一同型定理は使えません（{t}）", f.name)),
                                None => s.notes.push(format!("ker {0} の剰余類 1 つ 1 つが、像の元 1 つに対応します（x + ker {0} や x·ker {0} ↦ {0}(x)）", f.name)),
                            }
                            s.picture = Some(Picture::Hom(f));
                        }
                    }
                }
            }
        }
        ('=' | '≠', _) => {
            s.kind += &format!("。左 {}、右 {}", clipped(&text(&x)), clipped(&text(&y)));
            if let (Some(u), V::Set(..), V::Set(..)) = (&u, &x, &y) {
                let form = coset_form(w, a, u).or_else(|| coset_form(w, b, u));
                if let Some((h, left, mark)) = form {
                    let g = home(w, u, &h);
                    s.picture = Some(Picture::Cosets { u: u.clone(), g, h, left, mark: Some(mark), still: steered(w) });
                } else if let (Some(p), Some(q)) = (part(&x, u), part(&y, u)) {
                    let both: Part = p.iter().copied().filter(|k| q.contains(k)).collect();
                    let only = |p: &Part, q: &Part| p.iter().copied().filter(|k| !q.contains(k)).collect::<Part>();
                    let parts = [("両方", both), ("左だけ", only(&p, &q)), ("右だけ", only(&q, &p))].into_iter().filter(|x| !x.1.is_empty()).map(|(n, p)| (n.to_string(), p)).collect();
                    s.picture = Some(Picture::Parts { u: u.clone(), parts });
                }
            }
        }
        _ => {}
    }
    Ok(())
}
