//! 成分を決めていないテンソル・ベクトル場・微分形式・計量の、どれでも成り立つ公式。
//!
//! | 書き方 | |
//! |---|---|
//! | $\varepsilon_{ijk}a_jb_k=(\mathbf a\times\mathbf b)_i$・$T_{[ij]}=\frac12(T_{ij}-T_{ji})$・$A_{ij}B_{ji}=\operatorname{tr}(AB)$・$(\mathbf u\otimes\mathbf v)\mathbf w=(\mathbf v\cdot\mathbf w)\mathbf u$ | 直交座標（3 次元） |
//! | $\nabla_iV^j=\partial_iV^j+\Gamma^j_{ik}V^k$・$R_{ijkl}+R_{iklj}+R_{iljk}=0$・$\nabla^iR_{ij}=\frac12\nabla_jR$ | どの計量でも |
//! | $\mathcal L_X\omega=d\iota_X\omega+\iota_Xd\omega$・$F^*d\omega=dF^*\omega$・$\nabla_XY-\nabla_YX=[X,Y]$・$d^2=0$ | 座標によらない記法 |
//! | $\sigma_{ij}=\lambda\varepsilon_{kk}\delta_{ij}+2\mu\varepsilon_{ij}$ の下の $\sigma_{kk}=(3\lambda+2\mu)\varepsilon_{kk}$、$A_{ij}=-A_{ji}$ の下の $A_{ij}x_ix_j=0$ | 上の行で決めた名前・上の行の条件 |
//!
//! 決めていない成分とその偏導関数を、互いに関係の無い値とみて、両辺を 1 点のまわりの展開で計算する（[`jet`]。素数を法とする計算で、丸めの誤差は無い）。
//! 記号の形は見ないので、公式ごとの決まりは持たない。
//!
//! - [`read`]: 式の読み手。[`eval`]: 値の計算
//! - 番号: 1 つの項に 2 度出る文字は和、1 度だけの文字は「どの番号でも」
//! - 形式の次数は、型の合う組を全部調べる。次元は 2・3・4（直交座標の式は 3）。次元で答えが変わる式は、そう書く
//! - 等しくないときも、場や成分への条件・名前を決める式と読める行（$\nabla_iX_j+\nabla_jX_i=0$・$T_{ij}=T_{ji}$・$C_{ij}=A_{ik}B_{kj}$）には「偽」と言わない（[`claimed`]）
//!
//! 名前に値を決めた行（行列・場の成分・座標の計量）があれば、今までの道（`tensors.rs`・`derivatives/covariant.rs`・`forms.rs`）に任せる。
//! テストは `core/tests/any_tensor.rs`

mod blocks;
mod chart;
mod eval;
mod example;
mod functions;
mod jet;
mod read;

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use eval::{letters, no, Env, Given, Machine, Mode, Role, Setting, Val, R};
use jet::{inv, mul, sub, Jet, P};
use read::{apply, bare, field_letter, greek, Link, Node, Op, Slot};

/// 答え: 種類の文・注・使った上の行の名前
#[derive(Debug)]
pub struct Told {
    pub kind: String,
    pub notes: Vec<String>,
    pub names: Vec<String>,
}

/// 1 つの項に 2 度出る番号の文字（出た順）
fn repeated(sides: &[Node]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    sides.iter().for_each(|n| visit(n, &mut |x| {
        let mut seen: Vec<String> = Vec::new();
        let mut factor = |x: &Node| {
            let names: Vec<&String> = match x {
                Node::Sym(_, s) => s.iter().map(|s| &s.name).collect(),
                Node::Delta(a, b) => vec![&a.name, &b.name],
                _ => Vec::new(),
            };
            for n in names.into_iter().filter(|n| !n.starts_with('#')) {
                if !seen.contains(n) {
                    seen.push(n.clone());
                } else if !out.contains(n) {
                    out.push(n.clone());
                }
            }
        };
        match x {
            Node::Term(v) => v.iter().for_each(|x| factor(&x.1)),
            x => factor(x),
        }
    }));
    out.iter().map(|n| screen(n)).collect()
}

/// 両辺の型が合わない
const UNLIKE: &str = "両辺の成分の数が違う";
/// 公式でない行の答え
const CONDITION: &str = "条件の式か、名前を決める式です（どの成分でも成り立つ等式ではありません）";
/// 展開の次数の上限（偏微分を重ねた回数）
const DEEPEST: usize = 7;
/// 条件の行を解くときの、未知数の数の上限（これを超えたら、条件を使わずに調べる）
const UNKNOWNS: usize = 300;

/// 名前の使われ方
#[derive(Default, Debug, Clone)]
struct Use {
    /// 番号を付けずに使った
    bare: bool,
    form: bool,
    field: bool,
    map: bool,
    vector: bool,
    /// 内積の片方
    dotted: bool,
    matrix: bool,
    /// 引数の数 $\omega(X,Y)$
    arity: Option<usize>,
    /// 番号の数と、初めに書いた上下
    slots: BTreeMap<usize, Vec<bool>>,
    /// 微分の直後にある
    derived: bool,
    /// 場に沿った微分の相手
    moved: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum At {
    Any,
    Form,
    Field,
    Vector,
    Dotted,
    Matrix,
    Map,
    Derived,
}

#[derive(Default)]
struct Uses {
    names: BTreeMap<String, Use>,
    /// 出た順
    order: Vec<String>,
    metric: bool,
    geometry: bool,
    /// 直交座標の行列・ベクトルの記法
    plain: bool,
    partial_up: bool,
    upper: bool,
    lower: bool,
    sum: Option<usize>,
    signs: BTreeSet<usize>,
    delta: bool,
    derivative: bool,
    /// Σ の上が文字
    counted: bool,
    /// 場の演算・形式の演算がある（引数に場を入れただけでなく）
    operated: bool,
}

impl Uses {
    fn walk(&mut self, n: &Node, at: At) {
        match n {
            Node::Num(..) => {}
            Node::Sym(name, s) => {
                if !self.names.contains_key(name) {
                    self.order.push(name.clone());
                }
                let own = name.as_str();
                match (own, s.len()) {
                    ("g", 2) | ("Gamma", 3) | ("R", 4) | ("Ric" | "Riem", _) => self.metric = true,
                    ("varepsilon" | "epsilon", k) if k > 2 => {
                        self.signs.insert(k);
                    }
                    _ => {}
                }
                self.upper |= s.iter().any(|x| x.up && !x.name.starts_with('#'));
                self.lower |= s.iter().any(|x| !x.up);
                let u = self.names.entry(name.clone()).or_default();
                u.bare |= s.is_empty();
                u.derived |= at == At::Derived;
                if s.is_empty() {
                    match at {
                        At::Form => u.form = true,
                        At::Field => u.field = true,
                        At::Vector => u.vector = true,
                        At::Dotted => u.dotted = true,
                        At::Matrix => u.matrix = true,
                        At::Map => u.map = true,
                        _ => {}
                    }
                } else {
                    u.slots.entry(s.len()).or_insert_with(|| s.iter().map(|x| x.up).collect());
                }
            }
            Node::Delta(..) => self.delta = true,
            Node::Table(_, v) => v.iter().for_each(|x| self.walk(x, At::Any)),
            Node::Add(v) => v.iter().for_each(|x| self.walk(&x.1, at)),
            Node::Term(v) => {
                let has = |l: Link| v.iter().skip(1).any(|x| x.0 == l);
                let at = if has(Link::Wedge) {
                    self.geometry = true;
                    self.operated = true;
                    At::Form
                } else if has(Link::Tensor) || has(Link::Cross) {
                    self.plain = true;
                    At::Vector
                } else if has(Link::Dot) && at == At::Any {
                    At::Dotted
                } else if at == At::Derived {
                    At::Any
                } else {
                    at
                };
                v.iter().for_each(|x| self.walk(&x.1, at));
            }
            Node::Pow(a, e) => {
                self.walk(a, if matches!(at, At::Matrix) { at } else { At::Any });
                if let Node::Degree(x) = &**e {
                    self.walk(x, At::Any);
                }
            }
            Node::Turned(a) => {
                self.plain = true;
                self.walk(a, At::Vector);
            }
            Node::Pre(op, x) => {
                self.operated = true;
                let mut to = At::Any;
                match op {
                    Op::Partial(s) => {
                        self.partial_up |= s.up;
                        self.lower |= !s.up;
                        self.derivative = true;
                        to = At::Derived;
                    }
                    Op::Nabla(_) => {
                        self.metric = true;
                        self.derivative = true;
                        to = At::Derived;
                    }
                    Op::Along(y) | Op::Lie(y) => {
                        self.metric |= matches!(op, Op::Along(_));
                        self.geometry = true;
                        self.walk(y, At::Field);
                        to = At::Derived;
                    }
                    Op::Inside(y) => {
                        self.geometry = true;
                        self.walk(y, At::Field);
                        to = At::Form;
                    }
                    Op::D | Op::Star => {
                        self.geometry = true;
                        self.metric |= *op == Op::Star;
                        to = At::Form;
                    }
                    Op::Pull(f) => {
                        self.geometry = true;
                        self.walk(f, At::Map);
                        to = At::Form;
                    }
                    Op::Div | Op::Rot => to = At::Vector,
                    Op::Tr | Op::Det | Op::Abs => to = At::Matrix,
                    Op::Sqrt | Op::Ln => {
                        let mut own = *op == Op::Ln;
                        visit(x, &mut |x| own |= matches!(x, Node::Sym(g, _) if g == "g"));
                        self.metric |= own;
                    }
                    Op::Grad | Op::Lap => to = At::Derived,
                }
                let metric = |x: &Node| matches!(x, Node::Sym(g, s) if g == "g" && s.is_empty());
                if metric(x) && matches!(op, Op::Det | Op::Abs | Op::Sqrt | Op::Ln | Op::Lie(_) | Op::Along(_)) {
                    self.metric = true;
                    to = At::Any;
                }
                if *op == Op::Abs && matches!(&**x, Node::Term(_) | Node::Sym(..)) && !metric(x) {
                    to = At::Vector;
                }
                self.walk(x, to);
                // 𝓛_Xω・∇_XT の相手は、番号を付けた ω_i・T_{ij} と同じもの
                if let (Op::Lie(_) | Op::Along(_), Node::Sym(n, s)) = (op, &**x) {
                    if let Some(u) = self.names.get_mut(n).filter(|_| s.is_empty()) {
                        u.moved = true;
                    }
                }
                if *op == Op::D {
                    self.mark(x);
                }
            }
            Node::Bare(_) => {}
            Node::Bracket(a, b) => {
                self.operated = true;
                self.geometry = true;
                self.walk(a, At::Field);
                self.walk(b, At::Field);
            }
            Node::Inner(a, b) => {
                self.metric = true;
                self.walk(a, At::Any);
                self.walk(b, At::Any);
            }
            Node::Call(f, args) => {
                let plain = args.len() == 1 && !self.fieldlike(&args[0]);
                if let Node::Sym(name, s) = &**f {
                    if s.is_empty() && matches!(name.as_str(), "g" | "R") && args.len() == 2 {
                        self.metric = true;
                    }
                }
                self.walk(f, at);
                if let (Node::Sym(name, s), false) = (&**f, plain) {
                    if s.is_empty() && !field_letter(name) {
                        self.geometry = true;
                        if let Some(u) = self.names.get_mut(name) {
                            u.arity.get_or_insert(args.len());
                        }
                    }
                }
                args.iter().for_each(|x| self.walk(x, At::Any));
            }
            Node::After(a, b) => {
                self.walk(a, at);
                self.walk(b, At::Map);
            }
            Node::Sum(_, n, x) => {
                self.sum = self.sum.or(*n);
                self.counted |= n.is_none();
                self.walk(x, at);
            }
            Node::Part(x, s) => {
                self.upper |= s.iter().any(|x| x.up);
                self.plain = true;
                self.walk(x, if s.len() == 2 { At::Matrix } else { At::Vector });
            }
            Node::Int(_, _, x) => {
                self.geometry = true;
                self.walk(x, At::Form);
            }
            Node::Degree(x) | Node::Func(_, x) => self.walk(x, At::Any),
        }
    }

    /// 外微分の直後の名前
    fn mark(&mut self, x: &Node) {
        if let Node::Sym(n, _) = x {
            if let Some(u) = self.names.get_mut(n) {
                u.derived = true;
            }
        }
    }

    fn fieldlike(&self, x: &Node) -> bool {
        match x {
            Node::Sym(n, s) => s.is_empty() && field_letter(n),
            Node::Pre(Op::Along(_), _) | Node::Bracket(..) => true,
            Node::Pre(Op::Lie(_), x) => self.fieldlike(x),
            Node::Add(v) => v.iter().any(|x| self.fieldlike(&x.1)),
            Node::Term(v) => v.last().is_some_and(|x| self.fieldlike(&x.1)),
            _ => false,
        }
    }
}

/// 計量から決まる名前か（番号の数も見る）
fn determined(name: &str, rank: usize) -> bool {
    matches!((name, rank), ("g", 0 | 2) | ("Gamma", 3) | ("R", 0 | 2 | 4) | ("Ric" | "Riem", _) | ("G", 2) | ("x", 1)) || matches!(name, "varepsilon" | "epsilon") && rank > 2
}

/// 関数の文字
fn scalar_letter(n: &str) -> bool {
    matches!(n.trim_end_matches('\''), "f" | "g" | "h" | "u" | "c" | "a" | "b" | "k" | "m" | "n" | "t")
}

/// 位置によらない定数にもよく使う文字
fn steady_letter(n: &str) -> bool {
    matches!(n.trim_end_matches('\''), "a" | "b" | "c" | "k" | "m" | "M" | "C" | "A" | "B" | "lambda" | "mu" | "kappa" | "alpha" | "beta" | "nu" | "eta" | "pi") || n.contains('_')
}

/// 名前の見せ方
fn screen(n: &str) -> String {
    crate::expand::screen_name(n.split('.').next().unwrap_or(n))
}

/// 式に出る名前と番号の数
fn named(n: &Node, out: &mut BTreeSet<(String, usize)>) {
    visit(n, &mut |x| {
        if let Node::Sym(n, s) = x {
            out.insert((n.clone(), s.len()));
        }
    });
}

fn visit(n: &Node, f: &mut dyn FnMut(&Node)) {
    f(n);
    match n {
        Node::Add(v) => v.iter().for_each(|x| visit(&x.1, f)),
        Node::Term(v) => v.iter().for_each(|x| visit(&x.1, f)),
        Node::Pow(a, e) => {
            visit(a, f);
            if matches!(**e, Node::Num(..)) {
                visit(e, f);
            }
        }
        Node::Bracket(a, b) | Node::Inner(a, b) | Node::After(a, b) => {
            visit(a, f);
            visit(b, f);
        }
        Node::Turned(a) | Node::Sum(_, _, a) | Node::Part(a, _) | Node::Int(_, _, a) | Node::Degree(a) | Node::Func(_, a) => visit(a, f),
        Node::Pre(op, a) => {
            if let Op::Along(x) | Op::Lie(x) | Op::Inside(x) | Op::Pull(x) = op {
                visit(x, f);
            }
            visit(a, f);
        }
        Node::Table(_, v) => v.iter().for_each(|x| visit(x, f)),
        Node::Call(g, v) => {
            visit(g, f);
            v.iter().for_each(|x| visit(x, f));
        }
        Node::Num(..) | Node::Sym(..) | Node::Delta(..) | Node::Bare(_) => {}
    }
}

fn change(n: &mut Node, f: &mut dyn FnMut(&mut Node)) {
    match n {
        Node::Add(v) => v.iter_mut().for_each(|x| change(&mut x.1, f)),
        Node::Term(v) => v.iter_mut().for_each(|x| change(&mut x.1, f)),
        Node::Pow(a, b) | Node::Bracket(a, b) | Node::Inner(a, b) | Node::After(a, b) => {
            change(a, f);
            change(b, f);
        }
        Node::Turned(a) | Node::Sum(_, _, a) | Node::Part(a, _) | Node::Int(_, _, a) | Node::Degree(a) | Node::Func(_, a) => change(a, f),
        Node::Pre(op, a) => {
            if let Op::Along(x) | Op::Lie(x) | Op::Inside(x) | Op::Pull(x) = op {
                change(x, f);
            }
            change(a, f);
        }
        Node::Table(_, v) => v.iter_mut().for_each(|x| change(x, f)),
        Node::Call(g, v) => {
            change(g, f);
            v.iter_mut().for_each(|x| change(x, f));
        }
        Node::Num(..) | Node::Sym(..) | Node::Delta(..) | Node::Bare(_) => {}
    }
    f(n);
}

/// 行の頭の名前（読めない行が、どの名前を決めるか）
fn heads(row: &str) -> Vec<String> {
    let left = row.split(['=', '∈', '∼', '<', '>', '≤', '≥', '≠', '⊂', '⊆']).next().unwrap_or_default();
    let c: Vec<char> = left.chars().collect();
    let (mut k, mut out) = (0, Vec::new());
    while k < c.len() {
        if c[k] == '{' {
            let e = (k..c.len()).find(|j| c[*j] == '}').unwrap_or(c.len());
            let n: String = c[k + 1..e].iter().collect();
            out.push(n.trim_start_matches("vec_").to_string());
            k = e + 1;
        } else if c[k].is_ascii_alphabetic() {
            let e = (k..c.len()).find(|j| !c[*j].is_ascii_alphabetic()).unwrap_or(c.len());
            let run: String = c[k..e].iter().collect();
            if greek(&run) { out.push(run) } else { out.extend(run.chars().map(String::from)) }
            k = e;
        } else {
            k += 1;
        }
    }
    out
}

/// 上の行から使うもの
#[derive(Default)]
struct Above {
    given: BTreeMap<(String, usize), Given>,
    signs: BTreeMap<(String, usize), eval::Signs>,
    turns: Vec<String>,
    laws: BTreeMap<String, (Vec<String>, Rc<Node>)>,
    /// 長さの 2 乗が ±1 のベクトル（真なら −1）
    units: Vec<(String, bool)>,
    /// 条件の行（左 − 右 = 0）
    more: Vec<Vec<Node>>,
    /// 境界の無い範囲
    closed: Vec<String>,
    /// α∈Ω^p(M) で決めた次数（数か、次数の文字）
    degrees: BTreeMap<String, String>,
    notes: Vec<String>,
    /// `more` の、上の行の番号
    from: Vec<usize>,
    used: Vec<String>,
}

fn names_of(sides: &[Node]) -> BTreeSet<(String, usize)> {
    let mut out = BTreeSet::new();
    sides.iter().for_each(|n| named(n, &mut out));
    out
}

/// 名前を決める行か: 数の関数 `f(X)=…`（右辺に f が無い）・演算 `u⊗v=…`
fn deciding(l: &Node, r: &Node) -> bool {
    match l {
        Node::Call(f, a) => matches!(&**f, Node::Sym(n, s) if s.is_empty() && scalar_letter(n) && a.iter().all(|x| matches!(x, Node::Sym(_, s) if s.is_empty())) && !names_of(std::slice::from_ref(r)).contains(&(n.clone(), 0))) && !(a.len() == 2 && matches!(&**f, Node::Sym(n, _) if n == "g")),
        // T_{ijk}=0・W=∇_ZZ
        Node::Sym(_, s) if s.len() > 1 && matches!(r, Node::Num(..)) => s.iter().enumerate().all(|(k, x)| !x.name.starts_with('#') && !s[..k].iter().any(|y| y.name == x.name)),
        Node::Sym(n, s) => s.is_empty() && matches!(r, Node::Pre(Op::Along(_), _)) && !names_of(std::slice::from_ref(r)).contains(&(n.clone(), 0)),
        Node::Term(v) => matches!(&v[..], [(_, Node::Sym(a, s)), (Link::Tensor, Node::Sym(b, t))] if s.is_empty() && t.is_empty() && a.starts_with(|c: char| c.is_ascii_lowercase()) && b.starts_with(|c: char| c.is_ascii_lowercase())),
        _ => false,
    }
}

/// 1 つの記号 ±T_{…} か
fn single(n: &Node) -> Option<(bool, &String, &Vec<Slot>)> {
    match n {
        Node::Sym(n, s) => Some((false, n, s)),
        Node::Add(v) => match &v[..] {
            [(minus, x)] => single(x).map(|(m, n, s)| (m != *minus, n, s)),
            _ => None,
        },
        _ => None,
    }
}

impl Above {
    /// 読んだ行を、条件か名前の決め方として使う
    fn take(&mut self, v: Vec<Node>) -> Option<()> {
        let [l, r] = &v[..] else { return None };
        // r^2=x_kx_k は、r=√(x_kx_k)
        if let (Node::Term(_), Node::Pow(..)) = (l, r) {
            if square_of_place(l) {
                return self.take(vec![r.clone(), l.clone()]);
            }
        }
        if let (Node::Pow(x, e), Node::Term(_)) = (l, r) {
            if let (Node::Sym(n, s), Node::Num(2, 1)) = (&**x, &**e) {
                if n == "r" && s.is_empty() && square_of_place(r) {
                    return self.take(vec![(**x).clone(), Node::Pre(Op::Sqrt, Box::new(r.clone()))]);
                }
            }
        }
        // 番号の入れ替え S_{ij}=S_{ji}
        if let (Some((a, n, s)), Some((b, m, t))) = (single(l), single(r)) {
            if n == m && s.len() == t.len() && s.len() > 1 && !determined(n, s.len()) {
                let place: Option<Vec<usize>> = t.iter().map(|x| s.iter().position(|y| y.name == x.name)).collect();
                if let Some(p) = place.filter(|p| (0..p.len()).all(|k| p.contains(&k))) {
                    self.signs.entry((n.clone(), s.len())).or_default().push((p, a != b));
                    return Some(());
                }
            }
        }
        if let Some(n) = turning(l, r).or_else(|| turning(r, l)) {
            self.turns.push(n);
            return Some(());
        }
        if let Some(n) = unit(l, r).or_else(|| unit(r, l)) {
            self.units.push(n);
            return Some(());
        }
        // 関数・場に中身を決めた行 f(x,y)=…
        if let Node::Call(f, a) = l {
            let Node::Sym(name, _) = &**f else { return None };
            // T(X,Y)=∇_XY−∇_YX−[X,Y]
            let letters: Option<Vec<String>> = a.iter().map(|x| if let Node::Sym(n, s) = x { (s.is_empty() && field_letter(n)).then(|| n.clone()) } else { None }).collect();
            if let Some(v) = letters.filter(|v| (1..v.len()).all(|k| !v[..k].contains(&v[k]))) {
                let inside = names_of(std::slice::from_ref(r));
                if !determined(name, 0) && !field_letter(name) && !inside.iter().any(|x| x.0 == *name) && !self.laws.contains_key(name) {
                    self.laws.insert(name.clone(), (v, Rc::new(r.clone())));
                    return Some(());
                }
            }
            if a.iter().all(|x| matches!(x, Node::Sym(n, s) if s.is_empty() && !field_letter(n))) {
                return None;
            }
        }
        // 名前を決める行。右辺が名前だけの ∇_μF^{μν}=J^ν も
        if let (Node::Pre(..), Node::Sym(n, s)) = (l, r) {
            if !s.is_empty() && !determined(n, s.len()) && !names_of(std::slice::from_ref(l)).iter().any(|x| x.0 == *n) && !self.given.keys().any(|k| k.0 == *n) {
                return self.take(vec![r.clone(), l.clone()]);
            }
        }
        if let Node::Sym(n, s) = l {
            let plain = s.iter().enumerate().all(|(k, x)| !x.name.starts_with('#') && !s[..k].iter().any(|y| y.name == x.name));
            let inside = names_of(std::slice::from_ref(r));
            let fine = !matches!(n.as_str(), "g" | "Gamma" | "x") && !bare(r);
            if plain && fine && !inside.iter().any(|x| x.0 == *n && (x.1 == s.len() || s.len() == 1 && x.1 == 0 || s.is_empty() && x.1 == 1)) && !self.given.keys().any(|k| k.0 == *n) {
                self.given.insert((n.clone(), s.len()), Given { slots: s.clone(), by: Rc::new(r.clone()) });
                return Some(());
            }
        }
        self.more.push(v);
        Some(())
    }
}

/// 座標の 2 乗の和 $x_kx_k$ か
fn square_of_place(n: &Node) -> bool {
    matches!(n, Node::Term(v) if matches!(&v[..], [(_, Node::Sym(a, s)), (Link::Near | Link::Dot, Node::Sym(b, t))] if a == "x" && b == "x" && s.len() == 1 && t.len() == 1 && s[0].name == t[0].name))
}

/// 次数を書いた行 $\alpha,\beta\in\Omega^p(M)$ の、名前と次数
fn declared(line: &str) -> Option<(Vec<String>, String)> {
    let (l, r) = line.split_once('∈')?;
    let r = r.trim();
    let r = r.strip_prefix("{Omega}").or_else(|| r.strip_prefix("{Lambda}"))?.trim_start().strip_prefix('^')?;
    let degree = match r.strip_prefix('(') {
        Some(t) => t.split_once(')')?.0.trim().to_string(),
        None => r.chars().next()?.to_string(),
    };
    let names = l.split(',').map(|n| n.trim().trim_matches(['{', '}']).to_string()).collect();
    Some((names, degree))
}

/// 直交行列の条件 $R_{ik}R_{jk}=\delta_{ij}$・$R^\top R=I$ の R
fn turning(l: &Node, r: &Node) -> Option<String> {
    let Node::Term(v) = l else { return None };
    let [(_, a), (Link::Near | Link::Dot, b)] = &v[..] else { return None };
    match (a, b, r) {
        (Node::Sym(n, s), Node::Sym(m, t), Node::Delta(p, q)) if n == m && s.len() == 2 && t.len() == 2 => {
            let side = if s[1].name == t[1].name { (&s[0], &t[0]) } else if s[0].name == t[0].name { (&s[1], &t[1]) } else { return None };
            let same = [&side.0.name, &side.1.name] == [&p.name, &q.name] || [&side.0.name, &side.1.name] == [&q.name, &p.name];
            (same && p.name != q.name).then(|| n.clone())
        }
        (Node::Turned(x), y, Node::Sym(i, s)) | (y, Node::Turned(x), Node::Sym(i, s)) if i == "I" && s.is_empty() && **x == *y => match y {
            Node::Sym(n, s) if s.is_empty() => Some(n.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// 単位ベクトルの条件 $n_in_i=1$・$u_\mu u^\mu=-1$・$\mathbf n\cdot\mathbf n=1$・$\lvert\mathbf n\rvert^2=1$ の、名前と −1 か
fn unit(l: &Node, r: &Node) -> Option<(String, bool)> {
    let minus = match r {
        Node::Num(1, 1) => false,
        Node::Add(v) if matches!(v[..], [(true, Node::Num(1, 1))]) => true,
        _ => return None,
    };
    match l {
        Node::Term(v) => {
            let [(_, Node::Sym(n, s)), (Link::Near | Link::Dot, Node::Sym(m, t))] = &v[..] else { return None };
            (n == m && s.len() == t.len() && s.len() < 2 && s.iter().zip(t).all(|(a, b)| a.name == b.name && !a.name.starts_with('#'))).then(|| (n.clone(), minus))
        }
        Node::Pow(x, e) if matches!(**e, Node::Num(2, 1)) && !minus => match &**x {
            Node::Pre(Op::Abs, x) => match &**x {
                Node::Sym(n, s) if s.is_empty() => Some((n.clone(), false)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// 番号の式 $\partial_kg=gg^{ij}\partial_kg_{ij}$ の、番号の無い g は行列式
fn determinants(sides: &mut [Node]) {
    let bare = |n: &Node| matches!(n, Node::Sym(g, s) if g == "g" && s.is_empty());
    let (mut sloped, mut indexed) = (false, false);
    sides.iter().for_each(|n| visit(n, &mut |x| {
        sloped |= matches!(x, Node::Pre(Op::Partial(s), y) if !s.name.starts_with('#') && bare(y));
        indexed |= matches!(x, Node::Sym(n, s) if matches!((n.as_str(), s.len()), ("g", 2) | ("Gamma", 3)));
    }));
    if sloped && indexed {
        sides.iter_mut().for_each(|n| change(n, &mut |x| {
            if bare(x) {
                *x = Node::Pre(Op::Det, Box::new(x.clone()));
            }
        }));
    }
}

/// 数字だけの番号で区別する名前 $I_1$・$\lambda_2$ を、1 つずつの数の名前に
fn flattened(rows: &mut [Vec<Node>]) {
    let mut lettered: BTreeSet<String> = BTreeSet::new();
    for n in rows.iter().flatten() {
        visit(n, &mut |x| {
            if let Node::Sym(n, s) = x {
                if s.iter().any(|x| !x.name.starts_with('#')) || determined(n, s.len()) && !s.is_empty() {
                    lettered.insert(n.clone());
                }
            }
        });
    }
    for n in rows.iter_mut().flatten() {
        change(n, &mut |x| {
            if let Node::Sym(n, s) = x {
                if !s.is_empty() && !lettered.contains(n) {
                    *n = format!("{n}_{}", s.iter().filter_map(|x| x.name.split_once('.')).map(|x| x.1).collect::<String>());
                    s.clear();
                }
            }
        });
    }
}

/// 名前が文字だけで決まる意味を持つ場合の誤読を避けるため、行に「この段の記号」があるか
fn ours(u: &Uses, sides: &[Node], above: &Above) -> bool {
    let ranked = u.names.iter().any(|(n, x)| x.slots.iter().any(|(r, _)| *r >= 2 || determined(n, *r)));
    let pulled = u.derivative && u.names.values().any(|x| !x.slots.is_empty());
    let product = u.plain && (ranked || sides.iter().any(tensor_product));
    let matrices = u.names.values().any(|x| x.matrix) && !above.given.is_empty() && above.given.values().all(|g| !matches!(*g.by, Node::Num(..)));
    let bent = !above.turns.is_empty();
    // 上下に 1 度ずつ出るギリシャ文字の番号 p_μp^μ
    let mut paired = false;
    // 両辺とも番号 μ の 4 元ベクトル p_μ=mu_μ
    let fourth = |n: &Node| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Sym(_, s) if s.len() == 1 && matches!(s[0].name.as_str(), "mu" | "nu")));
        hit
    };
    paired |= sides.iter().all(fourth);
    sides.iter().for_each(|n| visit(n, &mut |x| {
        if let Node::Term(v) = x {
            let slots: Vec<&Slot> = v.iter().filter_map(|x| if let Node::Sym(_, s) = &x.1 { Some(s) } else { None }).flatten().filter(|s| greek(&s.name)).collect();
            paired |= slots.iter().any(|a| a.up && slots.iter().any(|b| !b.up && a.name == b.name));
        }
    }));
    // ∂_i∂_i(1/r)=0
    let far = u.derivative && u.names.contains_key("r") && above.given.get(&("r".to_string(), 0)).is_some_and(|g| matches!(&*g.by, Node::Pre(Op::Sqrt, x) if square_of_place(x)));
    u.geometry || u.metric || ranked || pulled || product || matrices || bent || far || paired || u.delta || !above.given.is_empty() && u.names.keys().any(|k| k.contains('_')) && u.names.values().all(|x| x.slots.is_empty())
}

fn tensor_product(n: &Node) -> bool {
    let mut hit = false;
    visit(n, &mut |x| hit |= matches!(x, Node::Term(v) if v.iter().skip(1).any(|x| x.0 == Link::Tensor)));
    hit
}

/// 同じ高さの積分 $\int_M\alpha$ だけの式を、中身の式に（$\int_{\partial M}\omega=\int_Md\omega$）
fn unfolded(n: &Node, closed: &[String], domain: &mut Option<String>) -> Option<Node> {
    Some(match n {
        Node::Int(m, edge, x) => {
            (domain.get_or_insert_with(|| m.clone()) == m).then_some(())?;
            if closed.contains(m) && (*edge || matches!(**x, Node::Pre(Op::D, _))) {
                return Some(Node::Num(0, 1));
            }
            if *edge { Node::Pre(Op::D, x.clone()) } else { (**x).clone() }
        }
        Node::Add(v) => Node::Add(v.iter().map(|(m, x)| Some((*m, unfolded(x, closed, domain)?))).collect::<Option<_>>()?),
        Node::Term(v) => {
            let (last, rest) = v.split_last()?;
            // 積分の外には、数と (-1)^p だけ
            rest.iter().all(|x| x.0 != Link::Wedge && matches!(x.1, Node::Num(..) | Node::Pow(..))).then_some(())?;
            let mut out = rest.to_vec();
            out.push((last.0, unfolded(&last.1, closed, domain)?));
            Node::Term(out)
        }
        Node::Num(0, _) => n.clone(),
        _ => return None,
    })
}

/// 読んだ 1 行と、その設定
struct Case {
    sides: Vec<Node>,
    set: Setting,
    /// 次数の決まらない形式の数と、決まっているものの次数
    forms: Vec<Option<usize>>,
    /// 次数の等しい形式の組
    ties: Vec<(usize, usize)>,
    dims: Vec<usize>,
    more: Vec<Vec<Node>>,
    /// 一緒に成り立つはずの、ほかの成分の等式
    rest: Vec<Vec<Node>>,
    /// 計量を使う式か
    metric: bool,
    /// 初めに違った所の、次元・次数・展開の次数（反例を作る）
    hint: std::cell::RefCell<Option<(usize, Vec<usize>, usize)>>,
}

/// 名前の役を決める
fn roles(u: &Uses, above: &Above, mode: Mode, forms: &mut Vec<Option<usize>>) -> Option<(BTreeMap<String, Role>, BTreeMap<(String, usize), Vec<bool>>)> {
    let (mut roles, mut ups) = (BTreeMap::new(), BTreeMap::new());
    for name in &u.order {
        let x = &u.names[name];
        let given = |r: usize| above.given.contains_key(&(name.clone(), r));
        for (r, up) in &x.slots {
            let sign = matches!(name.as_str(), "varepsilon" | "epsilon") && *r > 2;
            let own = matches!((name.as_str(), *r), ("R" | "G", 2)) && mode != Mode::Curved;
            let own = above.given.get(&(name.clone(), 0)).is_some_and(|g| names_of(std::slice::from_ref(&*g.by)).contains(&(name.clone(), *r))) || own;
            if given(*r) || given(0) && !own || (determined(name, *r) || sign) && !own || name == "eta" && *r == 2 && matches!(mode, Mode::Flat(_)) {
                continue;
            }
            ups.insert((name.clone(), *r), up.clone());
        }
        if !x.bare || given(0) || above.laws.contains_key(name) {
            continue;
        }
        if x.map {
            roles.insert(name.clone(), Role::Map);
            continue;
        }
        let ranks: Vec<usize> = x.slots.keys().copied().collect();
        if name == "R" && mode == Mode::Curved && u.metric && above.given.keys().any(|k| k.0 == "R" && k.1 > 1) {
            continue;
        }
        let special = mode == Mode::Curved && !x.form && matches!(name.as_str(), "g" | "R" | "Ric") && u.metric;
        if special || name == "n" && mode != Mode::Plain || above.given.keys().any(|k| k.0 == *name) && !(x.slots.is_empty() && !x.form && !x.field && !x.vector && !x.matrix) {
            continue;
        }
        let capital = name.starts_with(|c: char| c.is_ascii_uppercase());
        let role = if name == "I" && mode == Mode::Plain {
            Role::Tensor(vec![false, false])
        } else if mode != Mode::Plain && (x.field && !scalar_letter(name) || field_letter(name)) {
            Role::Tensor(vec![true])
        } else if (x.form || x.moved && ranks.is_empty() && mode == Mode::Curved && !matches!(name.as_str(), "phi" | "psi" | "chi" | "varphi")) && !scalar_letter(name) {
            // 行列の成分 A.11, A.12, … は、同じ次数
            let same = name.split_once('.').and_then(|(b, _)| roles.iter().find(|(n, _): &(&String, &Role)| n.split_once('.').is_some_and(|x| x.0 == b)).map(|r| r.1.clone()));
            same.unwrap_or_else(|| {
                forms.push(x.arity.or(if ranks.len() == 1 { Some(ranks[0]) } else { None }));
                Role::Form(forms.len() - 1)
            })
        } else if x.arity.is_some() && !scalar_letter(name) {
            let k = x.arity?;
            if capital { Role::Tensor(vec![false; k]) } else {
                forms.push(Some(k));
                Role::Form(forms.len() - 1)
            }
        } else if let ([r], true) = (&ranks[..], mode == Mode::Plain && ranks.first().is_some_and(|r| *r > 1) || x.moved || x.vector || x.dotted || x.matrix || x.field || capital) {
            Role::Tensor(ups.get(&(name.clone(), *r)).cloned()?)
        } else if mode == Mode::Plain && capital && (x.vector || x.matrix || u.plain || u.names.values().any(|x| x.matrix)) {
            Role::Tensor(vec![false, false])
        } else if (x.vector || x.dotted && u.plain) && mode == Mode::Plain {
            Role::Tensor(vec![false])
        } else {
            Role::Scalar
        };
        roles.insert(name.clone(), role);
    }
    Some((roles, ups))
}

/// 計量を決める行か: `ds^(2)=…`・`g=…`・`g(u,v)=…`・`g_(ij)=…`（数の関数 g(x)=… も入る）
fn metric_line(l: &str) -> bool {
    let l = l.trim();
    l.starts_with("ds^") || l.split_once('=').is_some_and(|(h, r)| {
        let h = h.trim();
        h == "g" && (r.contains('⟦') || r.contains('d')) || h.starts_with("g_") && !r.contains("g_") || h.starts_with("g(") && r.contains('⟦')
    })
}

/// 行を読む。この段の行でなければ None
fn case(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool) -> Option<(Case, Above)> {
    // 計量を決めた行のある一覧は、derivatives/covariant.rs
    if above.iter().any(|l| metric_line(l)) {
        return None;
    }
    // 構造定数の表 e_ie_j=Σ C^k_{ij}e_k のある一覧（products.rs）
    if above.iter().filter_map(|l| l.split_once('=')).any(|(h, _)| h.matches("e_").count() > 1 || h.contains("e_1")) {
        return None;
    }
    let mut count = 0;
    let own = read::sides(row, &mut count)?;
    // 上の行のうち、名前でつながるもの
    let mut need: BTreeSet<String> = names_of(&own).into_iter().map(|x| x.0).collect();
    // 積分の範囲 D=⦃(q,p)∣…⦄ も、値の決まった名前
    own.iter().for_each(|n| visit(n, &mut |x| {
        if let Node::Int(m, ..) = x {
            need.insert(m.clone());
        }
    }));
    let mut rows = vec![own];
    let mut places = Vec::new();
    let mut ab = Above::default();
    let parsed: Vec<(usize, Option<Vec<Node>>)> = above.iter().enumerate().filter(|(_, l)| l.trim() != row.trim()).map(|(k, l)| (k, if l.contains("[[") { None } else { read::sides(l, &mut count) })).collect();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    loop {
        let before = taken.len();
        for (k, v) in &parsed {
            if taken.contains(k) {
                continue;
            }
            let line = above[*k].trim();
            if let Some(m) = line.strip_prefix('∂').and_then(|t| t.strip_suffix("=∅")) {
                ab.closed.push(m.trim_matches(['(', ')']).to_string());
                taken.insert(*k);
                continue;
            }
            match v {
                Some(v) => {
                    let names: BTreeSet<String> = names_of(v).into_iter().filter(|x| !determined(&x.0, x.1) || matches!((x.0.as_str(), x.1), ("R", 0 | 2) | ("G", _))).map(|x| x.0).collect();
                    if names.iter().any(|n| need.contains(n)) {
                        taken.insert(*k);
                        need.extend(names);
                        rows.push(v.clone());
                        places.push(*k);
                        ab.used.extend(heads(line));
                    }
                }
                None => {
                    // 読めない行が、使う名前を決めている。α∈Ω^p(M) は、次数を書いただけ
                    let declares = line.contains("{Omega}") || line.contains("{frak_X}") || line.contains("{Lambda}");
                    // 行列 A=⟦…⟧ の成分は a_{ij} とも書く
                    let entries = |h: &String| line.contains(['⟦', '[']) && need.contains(&h.to_ascii_lowercase());
                    if let (true, Some((names, degree))) = (declares, declared(line)) {
                        if names.iter().any(|n| need.contains(n)) {
                            taken.insert(*k);
                            names.into_iter().for_each(|n| {
                                ab.degrees.insert(n, degree.clone());
                            });
                            continue;
                        }
                    }
                    if !declares && heads(line).iter().any(|h| need.contains(h) || entries(h)) {
                        return None;
                    }
                }
            }
        }
        if taken.len() == before {
            break;
        }
    }
    // 符号の記号を e_{ijk} と書く本もある
    if !rows[1..].iter().any(|v| matches!(&v[0], Node::Sym(n, s) if n == "e" && s.len() == 3)) {
        rows.iter_mut().flatten().for_each(|n| change(n, &mut |x| {
            if let Node::Sym(n, s) = x {
                if n == "e" && s.len() == 3 && s.iter().all(|s| !s.name.starts_with('#')) {
                    *n = "varepsilon".into();
                }
            }
        }));
    }
    flattened(&mut rows);
    determinants(&mut rows[0]);
    let arrows: BTreeSet<String> = std::iter::once(&row).chain(above).flat_map(|r| r.split("{vec_").skip(1).filter_map(|t| t.split_once('}')).map(|t| t.0.to_string())).collect();
    let mut own = rows.remove(0);
    for (v, k) in rows.into_iter().zip(places) {
        let before = ab.more.len();
        ab.take(v)?;
        if ab.more.len() > before {
            ab.from.push(k);
        }
    }
    // 座標で決めた形式 η=u²dv と、番号 1 つの数列 ε_n=1/n の 12 番 ε_12
    let mut valued = false;
    ab.given.values().for_each(|g| visit(&g.by, &mut |x| {
        valued |= matches!(x, Node::Pre(Op::D, y) if matches!(&**y, Node::Sym(n, s) if s.is_empty() && n.starts_with(|c: char| c.is_ascii_lowercase()) && !greek(n) && !matches!(n.as_str(), "f" | "g" | "h")));
    }));
    own.iter().for_each(|n| visit(n, &mut |x| {
        valued |= matches!(x, Node::Sym(n, s) if s.len() > 1 && s.iter().all(|s| s.name.starts_with('#')) && ab.given.contains_key(&(n.clone(), 1)));
    }));
    if valued {
        return None;
    }
    let mut bases = false;
    own.iter().for_each(|n| visit(n, &mut |x| bases |= matches!(x, Node::Bare(Op::Partial(_)))));
    // d^2=d は、数の文字 d の方程式
    if own.iter().any(|n| matches!(n, Node::Bare(Op::D))) {
        return None;
    }
    // 演算だけの等式 d²=0・𝓛_X=dι_X+ι_Xd は、どの形式（∇ なら、どの場）でも
    if own.iter().any(bare) {
        let mut along = false;
        own.iter().for_each(|n| visit(n, &mut |x| along |= matches!(x, Node::Bare(Op::Along(_)))));
        let test = Node::Sym(if along { "W" } else { "omega" }.into(), Vec::new());
        own = own.into_iter().map(|n| if matches!(n, Node::Num(0, _)) { Some(n) } else { apply(&n, test.clone()).or_else(|| along.then(|| Node::Term(vec![(Link::Near, n), (Link::Near, test.clone())]))) }).collect::<Option<_>>()?;
    }
    if own.iter().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Int(..)));
        hit
    }) {
        let mut domain = None;
        own = own.iter().map(|n| unfolded(n, &ab.closed, &mut domain)).collect::<Option<_>>()?;
    }
    // 行列の形式は、成分ごとの等式に開く
    let mut more_sides: Vec<Vec<Node>> = Vec::new();
    let blocked = blocks::wanted(own.iter().chain(ab.given.values().map(|g| &*g.by)));
    if blocked {
        if !ab.more.is_empty() || !ab.signs.is_empty() || !ab.laws.is_empty() || ab.given.keys().any(|k| k.1 > 0) {
            return None;
        }
        let sides: Vec<Vec<Node>> = own.iter().map(blocks::cells).collect::<Option<_>>()?;
        let count = sides.iter().map(Vec::len).max()?;
        // 0 との等式は、どの成分も 0
        sides.iter().zip(&own).all(|(s, n)| s.len() == count || matches!(n, Node::Num(0, _))).then_some(())?;
        let at = |k: usize| -> Vec<Node> { sides.iter().map(|s| s.get(k).cloned().unwrap_or(Node::Num(0, 1))).collect() };
        own = at(0);
        more_sides = (1..count).map(at).collect();
        let mut given = BTreeMap::new();
        for ((name, _), g) in &ab.given {
            let v = blocks::cells(&g.by)?;
            for (k, x) in v.iter().enumerate() {
                let name = if v.len() == 1 { name.clone() } else { format!("{name}.{}", [11, 12, 21, 22][k]) };
                given.insert((name, 0), Given { slots: Vec::new(), by: Rc::new(x.clone()) });
            }
        }
        ab.given = given;
    }
    // 座標 x_i と並ぶ r は、原点からの距離
    let names: BTreeSet<(String, usize)> = own.iter().chain(ab.given.values().map(|g| &*g.by)).flat_map(|n| names_of(std::slice::from_ref(n))).collect();
    let has = |n: &str, r: usize| names.contains(&(n.to_string(), r));
    let far = ("r".to_string(), 0);
    let mut slopes = false;
    own.iter().for_each(|n| visit(n, &mut |x| slopes |= matches!(x, Node::Pre(Op::Partial(s), _) if !s.name.starts_with('#'))));
    if has("r", 0) && (has("x", 1) || slopes && names.iter().all(|x| x.0 == "r" && x.1 == 0)) && !ab.given.contains_key(&far) && !decided("r") && !need.contains("g") {
        let x = || Node::Sym("x".into(), vec![Slot { name: "ϱ".into(), up: false }]);
        ab.given.insert(far, Given { slots: Vec::new(), by: Rc::new(Node::Pre(Op::Sqrt, Box::new(Node::Term(vec![(Link::Near, x()), (Link::Near, x())])))) });
        ab.notes.push("r は、原点からの距離 √(x_kx_k) としました".into());
    }
    let mut u = Uses::default();
    own.iter().chain(more_sides.iter().flatten()).for_each(|n| u.walk(n, At::Any));
    // F=dA の左辺も形式
    for p in own.windows(2) {
        for (x, y) in [(&p[0], &p[1]), (&p[1], &p[0])] {
            if let (Node::Sym(n, s), Node::Pre(Op::D | Op::Star | Op::Inside(_), _)) = (x, y) {
                if let Some(e) = u.names.get_mut(n).filter(|_| s.is_empty()) {
                    e.form = true;
                }
            }
        }
    }
    for g in ab.given.iter() {
        u.walk(&Node::Sym(g.0 .0.clone(), g.1.slots.clone()), At::Any);
        u.walk(&g.1.by, At::Any);
    }
    ab.laws.values().for_each(|l| u.walk(&l.1, At::Any));
    ab.more.iter().flatten().for_each(|n| u.walk(n, At::Any));
    if own.iter().all(|n| matches!(n, Node::Num(0, _))) && !ab.closed.is_empty() {
        return Some((Case { sides: own, set: Setting { roles: BTreeMap::new(), ups: BTreeMap::new(), given: BTreeMap::new(), signs: BTreeMap::new(), turns: Vec::new(), laws: BTreeMap::new(), units: Vec::new(), mode: Mode::Plain, steady: Vec::new(), letters: BTreeMap::new(), chart: None }, forms: Vec::new(), ties: Vec::new(), dims: vec![1], more: Vec::new(), rest: Vec::new(), metric: false, hint: Default::default() }, ab));
    }
    // 次数を書いた名前は形式
    for (n, d) in &ab.degrees {
        if let Some(x) = u.names.get_mut(n).filter(|_| d != "0") {
            x.form = true;
            u.geometry = true;
        }
    }
    (ours(&u, &own, &ab) || !arrows.is_empty() && u.names.values().any(|x| !x.slots.is_empty())).then_some(())?;
    // 上の行の条件 P^⊤P=I・|n|²=1 で分かる、行列とベクトル
    u.plain |= !ab.turns.is_empty();
    for n in &ab.turns {
        if let Some(x) = u.names.get_mut(n) {
            x.matrix = true;
        }
    }
    for (n, _) in &ab.units {
        if let Some(x) = u.names.get_mut(n) {
            x.vector = true;
        }
    }
    // 測度の dν=f dμ（views/measure.rs）と、点の重み δ_1
    let only_d = !own.iter().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= match x {
            Node::Term(v) => v.iter().skip(1).any(|x| x.0 == Link::Wedge),
            Node::Pre(op, _) => matches!(op, Op::Inside(_) | Op::Lie(_) | Op::Star | Op::Pull(_)),
            _ => false,
        });
        hit
    });
    let measures = |n: &str| matches!(n, "mu" | "nu" | "lambda" | "pi" | "rho" | "gamma");
    if u.names.iter().any(|(n, x)| n.starts_with("delta_") || only_d && x.form && x.slots.is_empty() && measures(n)) {
        return None;
    }
    for n in &arrows {
        if let Some(x) = u.names.get_mut(n).filter(|x| x.bare) {
            x.vector = true;
            u.plain = true;
        }
    }
    // 数だけの行（1⋆2=3・d(12)=6）・関数を決める行 f(X)=…・演算を決める行 u⊗v=…
    if u.names.is_empty() && !u.delta && u.signs.is_empty() || deciding(&own[0], &own[own.len() - 1]) && arrows.is_empty() {
        return None;
    }
    let arguments = own.iter().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Call(..)));
        hit
    });
    let curvature = own.iter().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Call(f, a) if a.len() == 2 && matches!(&**f, Node::Sym(n, _) if n == "R")));
        hit
    });
    if arguments && !u.operated && !curvature && ab.laws.is_empty() && u.names.values().all(|x| x.slots.is_empty()) {
        return None;
    }
    // 番号で区別した数に値を決めた行 a_1=1 は、数列・スライダーの行
    let valued = |n: &Node| names_of(std::slice::from_ref(n)).is_empty();
    if u.names.values().all(|x| x.slots.is_empty()) && !u.geometry && !u.plain && ab.given.values().any(|g| valued(&g.by)) {
        return None;
    }
    // Σ の上が文字の和は、どの個数でもの式（二重の和の道が読む）。場の式の 1 から n は次元
    if u.counted && !u.metric && !u.geometry && !u.derivative && u.signs.is_empty() {
        return None;
    }
    // 座標の偏微分 f_(xy) の番号・座標 x_1, dx_1
    let coordinate = |n: &str| matches!(n, "x" | "y" | "z" | "u" | "v" | "w" | "theta" | "phi");
    let mut partial = false;
    let mut lone = false;
    own.iter().for_each(|n| visit(n, &mut |x| {
        if let Node::Sym(_, s) | Node::Part(_, s) = x {
            partial |= s.iter().any(|x| coordinate(&x.name)) || !s.is_empty() && s.iter().all(|x| matches!(x.name.as_str(), "t" | "r"));
        }
        // 座標の微分 p dq・ガンマ行列 γ_μγ_ν
        lone |= matches!(x, Node::Pre(Op::D, y) if matches!(&**y, Node::Sym(n, s) if s.is_empty() && matches!(n.as_str(), "p" | "q" | "s"))) || matches!(x, Node::Sym(n, s) if n == "gamma" && s.len() == 1);
        if let Node::Pre(Op::Nabla(s), x) = x {
            lone |= coordinate(&s.name) || matches!(s.name.as_str(), "t" | "r") && matches!(&**x, Node::Sym(_, s) if s.is_empty());
        }
    }));
    // 演算 a⋆b（operations.rs）と、数だけを入れた x_i(0)
    let mut other = false;
    own.iter().for_each(|n| visit(n, &mut |x| {
        let plain = |x: &Node| matches!(x, Node::Sym(n, s) if s.is_empty() && !greek(n) && !matches!(n.as_str(), "f" | "g" | "h"));
        other |= match x {
            Node::Term(v) => v.iter().any(|x| matches!(x.1, Node::Num(0, _))) || v.windows(2).any(|w| matches!(&w[1].1, Node::Pre(Op::Star, b) if plain(b)) && !matches!(w[0].1, Node::Num(..) | Node::Pow(..))) || v.windows(2).any(|w| plain(&w[0].1) && matches!(&w[1].1, Node::Pre(Op::Star, _))),
            Node::Call(_, a) => a.iter().all(|x| matches!(x, Node::Num(..))),
            Node::Sym(n, s) => n == "x" && s.iter().any(|s| s.name.starts_with('#')),
            _ => false,
        };
    }));
    if other {
        return None;
    }
    let latin = |n: &str| n.contains('_') && n.starts_with(|c: char| c.is_ascii_lowercase()) && !greek(n.split('_').next().unwrap_or(n));
    if partial || lone || u.geometry && u.names.keys().any(|n| latin(n)) || u.metric && u.names.keys().any(|n| latin(n) && n.starts_with(['x', 'y', 'z'])) {
        return None;
    }
    // 行列が成分の形式 A∧A・tr(A∧B) と、行列・群の [A,B]（forms/matrix.rs・groups.rs が読む）
    let mut matrices = false;
    own.iter().chain(ab.given.values().map(|g| &*g.by)).for_each(|n| visit(n, &mut |x| {
        let capital = |x: &Node| matches!(x, Node::Sym(n, s) if s.is_empty() && n.starts_with(|c: char| c.is_ascii_uppercase()) && !field_letter(n));
        match x {
            Node::Term(v) if v.iter().skip(1).any(|x| x.0 == Link::Wedge) => matrices |= v.iter().filter(|x| capital(&x.1)).count() > 1,
            Node::Pre(Op::Tr, x) => matrices |= u.geometry && !matches!(**x, Node::Sym(..)),
            Node::Bracket(a, b) => matrices |= capital(a) || capital(b),
            _ => {}
        }
    }));
    // F=dA なら、数の形式の電磁場
    let plain_field = ab.given.values().any(|g| matches!(&*g.by, Node::Pre(Op::D, x) if matches!(**x, Node::Sym(..))));
    if matrices && !blocked && !plain_field {
        return None;
    }
    // ∇_i∂_j=Γ^k_{ij}∂_k は、基底の共変微分
    if u.metric && bases {
        return None;
    }
    // 座標・スライダー・ほかの行で決めた名前の入る行は、値が決まっている
    let plain_coordinate = |n: &str| matches!(n, "y" | "z" | "t" | "r" | "theta");
    if u.names.iter().any(|(n, x)| decided(n) && !(x.slots.is_empty() && !x.form && !x.field && !x.map && !x.vector && !x.matrix) || plain_coordinate(n) && x.slots.is_empty() && !ab.given.contains_key(&(n.clone(), 0)) && !(n == "theta" && ab.degrees.contains_key(n)) && !(n == "theta" && x.form && !own.iter().any(|o| names_of(std::slice::from_ref(o)).iter().any(|x| x.0 == "theta"))) || n.starts_with("theta.") && !ab.given.keys().any(|k| k.0.starts_with("theta.")) || n == "x" && (x.bare || x.slots.keys().any(|k| *k != 1))) {
        return None;
    }
    // 番号の文字が、値の決まった名前
    let mut clash = false;
    own.iter().for_each(|n| visit(n, &mut |x| {
        if let Node::Sym(_, s) | Node::Part(_, s) = x {
            clash |= s.iter().any(|x| decided(&x.name));
        }
    }));
    if clash {
        return None;
    }
    // u∧v はベクトルの外積、e_1∧e_2 は基底（exterior.rs が読む）
    let mut vectors = false;
    own.iter().for_each(|n| visit(n, &mut |x| {
        if let Node::Term(v) = x {
            let wedge = v.iter().skip(1).any(|x| x.0 == Link::Wedge);
            vectors |= wedge && v.iter().any(|x| matches!(&x.1, Node::Sym(n, s) if (s.is_empty() || !s[0].up) && n.starts_with(|c: char| c.is_ascii_lowercase()) && !greek(n.split(['_', '.']).next().unwrap_or(n)) && !matches!(n.as_str(), "f" | "g" | "h")));
        }
    }));
    if vectors || u.names.keys().any(|n| n.starts_with("e_")) || u.names.get("e").is_some_and(|x| x.slots.contains_key(&1)) {
        return None;
    }
    let all_greek = {
        let mut ok = true;
        own.iter().for_each(|n| visit(n, &mut |x| {
            if let Node::Sym(_, s) = x {
                ok &= s.iter().all(|x| greek(x.name.trim_end_matches('\'')) || x.name.starts_with('#'));
            }
            if let Node::Pre(Op::Partial(s), _) = x {
                ok &= greek(s.name.trim_end_matches('\'')) || s.name.starts_with('#');
            }
        }));
        ok && u.names.values().any(|x| !x.slots.is_empty())
    };
    let metric = u.metric && !(ab.given.get(&("R".into(), 2)).is_some_and(|g| !names_of(std::slice::from_ref(&*g.by)).iter().any(|x| x.0 == "g")) || ab.turns.iter().any(|t| t == "R"));
    // δ だけの式は、n を次元とみる。ギリシャ文字の番号は、3 次元とは限らない
    let mut spacetime = u.names.is_empty();
    own.iter().for_each(|n| visit(n, &mut |x| spacetime &= !matches!(x, Node::Delta(a, b) if !greek(&a.name) || !greek(&b.name))));
    let traces = u.delta && (spacetime || u.names.len() == 1 && u.names.get("n").is_some_and(|x| x.slots.is_empty()));
    let mode = if metric || traces || u.geometry || u.upper && !all_greek && !u.partial_up {
        Mode::Curved
    } else if u.partial_up || u.upper || all_greek && u.derivative {
        Mode::Flat(false)
    } else {
        Mode::Plain
    };
    let fixed = u.sum.or(u.signs.iter().next().copied());
    let dims = match (fixed, mode) {
        (Some(n), _) if (2..=5).contains(&n) => vec![n],
        (Some(_), _) => return None,
        (None, Mode::Plain) => vec![3],
        (None, Mode::Flat(_)) => vec![4],
        (None, Mode::Curved) if ab.more.is_empty() => vec![2, 3, 4],
        (None, Mode::Curved) => vec![2, 3],
    };
    let mut forms = Vec::new();
    let (roles, ups) = roles(&u, &ab, mode, &mut forms)?;
    // 書いた次数。同じ文字の次数は同じ
    let mut letters: BTreeMap<String, usize> = BTreeMap::new();
    let mut ties = Vec::new();
    for (n, d) in &ab.degrees {
        let Some(Role::Form(k)) = roles.get(n) else { continue };
        match d.parse::<usize>() {
            Ok(d) if forms[*k].is_none_or(|x| x == d) => {
                forms[*k] = Some(d);
                ab.notes.push(format!("{} は {d} 次の形式です", screen(n)));
            }
            Ok(_) => return None,
            Err(_) if d.len() == 1 && d != "n" && d != "m" => match letters.get(d) {
                Some(first) => ties.push((*first, *k)),
                None => {
                    letters.insert(d.clone(), *k);
                }
            },
            Err(_) => return None,
        }
    }
    let highest = forms.iter().flatten().copied().max().unwrap_or(0);
    let dims: Vec<usize> = dims.into_iter().filter(|n| *n >= highest).collect();
    if dims.is_empty() {
        return None;
    }
    let set = Setting { roles, ups, given: ab.given.clone(), signs: ab.signs.clone(), turns: ab.turns.clone(), laws: ab.laws.clone(), units: ab.units.clone(), mode, steady: Vec::new(), letters, chart: None };
    let derived: BTreeSet<&String> = u.names.iter().filter(|x| x.1.derived).map(|x| x.0).collect();
    let mut set = set;
    // 定数と読んでもよい名前（微分の直後にあるものは関数）
    set.steady = u.names.keys().filter(|n| steady_letter(n) && !derived.contains(n)).cloned().collect();
    Some((Case { sides: own, set, forms, ties, dims, more: std::mem::take(&mut ab.more), rest: more_sides, metric: u.metric || traces, hint: Default::default() }, ab))
}

/// 1 つの次元・次数での答え
#[derive(Clone, Debug, PartialEq)]
enum Found {
    Same,
    /// 違う成分
    Apart(String),
    /// 形式 1 つの次数で変わる（成り立つ次数・成り立たない次数）
    Mixed(Vec<usize>, Vec<usize>),
    /// 両辺の次数・番号の数が合わない
    Unlike,
}


/// 左 − 右 の成分（番号の組ごと）
fn gaps(m: &mut Machine, sides: &[Node], strict: bool) -> R<Vec<(String, Val)>> {
    let zero = |n: &Node| matches!(n, Node::Num(..));
    let mut free: Option<Vec<String>> = None;
    for n in sides.iter().filter(|n| !zero(n)) {
        let mut v: Vec<String> = letters(n, strict)?.free.into_iter().map(|x| x.0).filter(|x| !x.starts_with('#')).collect();
        v.sort();
        if free.as_ref().is_some_and(|f| *f != v) {
            return no("両辺の番号が違う");
        }
        free = Some(v);
    }
    let free = free.unwrap_or_default();
    let mut out = Vec::new();
    for at in m.groups(free.len())? {
        let env: Env = free.iter().cloned().zip(at.iter().copied()).collect_tree();
        let v: Vec<Val> = sides.iter().map(|n| m.val(n, &env, &Vec::new())).collect::<R<_>>()?;
        for p in v.windows(2) {
            let (a, b) = (&p[0], &p[1]);
            let blank = |v: &Val| v.up.is_empty() && v.c[0].c.iter().all(|x| *x == 0);
            let less = |x: &Jet, y: &Jet| x.plus(&y.scaled(P - 1), &m.s);
            let c = if a.up.len() == b.up.len() {
                if strict && a.up != b.up || a.row != b.row {
                    return no("両辺の番号の上下が違う");
                }
                a.c.iter().zip(&b.c).map(|(x, y)| less(x, y)).collect()
            } else if blank(a) {
                b.c.clone()
            } else if blank(b) {
                a.c.clone()
            } else {
                return no(UNLIKE);
            };
            if c.iter().any(|j| j.loose) {
                return no("対数の定数");
            }
            let place = if free.is_empty() { String::new() } else { format!("({}) = ({}) の成分", free.iter().map(|l| screen(l)).collect::<Vec<_>>().join(", "), at.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ")) };
            out.push((place, Val { up: a.up.clone(), c, row: false }));
        }
    }
    Ok(out)
}

/// 条件の行に合うように、決めていない名前 1 つの値を選び直す（条件がその名前の 1 次式のときだけ）
fn imposed(m: &mut Machine, set: &Setting, more: &[Vec<Node>], strict: bool) -> R<bool> {
    let flat = |v: Vec<(String, Val)>, m: &Machine| -> Vec<u64> { v.iter().flat_map(|(_, v)| &v.c).flat_map(|j| j.c[..m.s.upto[j.ord]].to_vec()).collect() };
    let all_gaps = |m: &mut Machine, rows: &[&Vec<Node>]| -> R<Vec<u64>> {
        let mut out = Vec::new();
        for r in rows {
            let g = gaps(m, r, strict)?;
            out.extend(flat(g, m));
        }
        Ok(out)
    };
    let mut left: Vec<&Vec<Node>> = more.iter().collect();
    // いつも成り立つ行は、条件でない
    left.retain(|r| all_gaps(m, &[*r]).map_or(true, |g| g.iter().any(|x| *x != 0)));
    while let Some(first) = left.first().copied() {
        let used = names_of(first);
        let keys: Vec<_> = m.names.keys().filter(|k| k.2.is_empty() && used.iter().any(|u| u.0 == k.0) && !set.turns.contains(&k.0)).cloned().collect();
        let mut done = false;
        'target: for key in keys {
            let rows: Vec<&Vec<Node>> = left.iter().copied().filter(|r| names_of(r).iter().any(|u| u.0 == key.0)).collect();
            let base = m.names[&key].clone();
            let size = m.s.exps.len();
            let count = base.c.len() * size;
            if count > UNKNOWNS {
                return Ok(false);
            }
            let form = matches!(set.roles.get(&key.0), Some(Role::Form(_)));
            let start = all_gaps(m, &rows)?;
            let mut columns: Vec<(Val, Vec<u64>)> = Vec::new();
            for k in 0..count {
                let mut e = Val { c: vec![Jet::zero(&m.s); base.c.len()], ..base.clone() };
                e.c[k / size].c[k % size] = 1;
                let e = m.shaped(&key.0, e, form)?;
                if e.c.iter().all(|j| j.c.iter().all(|x| *x == 0)) {
                    continue;
                }
                let moved = Val { c: base.c.iter().zip(&e.c).map(|(a, b)| a.plus(b, &m.s)).collect(), ..base.clone() };
                m.names.insert(key.clone(), moved);
                m.forget();
                let now = all_gaps(m, &rows)?;
                columns.push((e, now.iter().zip(&start).map(|(a, b)| sub(*a, *b)).collect()));
            }
            let goal: Vec<u64> = start.iter().map(|x| sub(0, *x)).collect();
            if let Some(x) = solved(&columns, goal) {
                let mut v = base.clone();
                for ((e, _), t) in columns.iter().zip(x) {
                    v.c = v.c.iter().zip(&e.c).map(|(a, b)| a.plus(&b.scaled(t), &m.s)).collect();
                }
                m.names.insert(key.clone(), v);
                m.forget();
                if all_gaps(m, &rows)?.iter().all(|x| *x == 0) {
                    left.retain(|r| !rows.iter().any(|q| std::ptr::eq(*q, *r)));
                    done = true;
                    break 'target;
                }
            }
            m.names.insert(key, base);
            m.forget();
        }
        if !done {
            return Ok(false);
        }
    }
    // 後の条件が、前の条件を壊していないか
    let all: Vec<&Vec<Node>> = more.iter().collect();
    Ok(all_gaps(m, &all)?.iter().all(|x| *x == 0))
}

/// 列 `columns` の 1 次結合で `goal` を作る係数
fn solved(columns: &[(Val, Vec<u64>)], mut goal: Vec<u64>) -> Option<Vec<u64>> {
    let mut a: Vec<Vec<u64>> = (0..goal.len()).map(|r| columns.iter().map(|c| c.1[r]).collect()).collect();
    let mut at = Vec::new();
    let mut r = 0;
    for c in 0..columns.len() {
        let Some(p) = (r..a.len()).find(|k| a[*k][c] != 0) else { continue };
        a.swap(p, r);
        goal.swap(p, r);
        let by = inv(a[r][c])?;
        a[r].iter_mut().for_each(|x| *x = mul(*x, by));
        goal[r] = mul(goal[r], by);
        let (row, g) = (a[r].clone(), goal[r]);
        for k in (0..a.len()).filter(|k| *k != r) {
            let f = a[k][c];
            if f != 0 {
                a[k].iter_mut().zip(&row).for_each(|(x, y)| *x = sub(*x, mul(f, *y)));
                goal[k] = sub(goal[k], mul(f, g));
            }
        }
        at.push(c);
        r += 1;
    }
    goal[r..].iter().all(|x| *x == 0).then_some(())?;
    let mut out = vec![0; columns.len()];
    at.iter().zip(&goal).for_each(|(c, g)| out[*c] = *g);
    Some(out)
}

/// 1 つの次元の答えと、条件の行を全部使えたか
fn found(case: &Case, set: &Setting, n: usize) -> R<(Found, bool)> {
    let open = case.forms.iter().filter(|f| f.is_none()).count();
    let strict = set.mode != Mode::Plain;
    if open > 4 {
        return no(eval::LARGE);
    }
    let (mut out, mut whole) = (None, true);
    let (mut good, mut bad): (Vec<usize>, Vec<usize>) = Default::default();
    let mut unlike = true;
    let mut why = String::new();
    for pick in eval::all(n + 1, open) {
        let mut pick = pick.into_iter();
        let degrees: Vec<usize> = case.forms.iter().map(|f| f.unwrap_or_else(|| pick.next().unwrap_or(0))).collect();
        if case.ties.iter().any(|(a, b)| degrees[*a] != degrees[*b]) {
            continue;
        }
        // 次数の和が次元を超える外積は 0
        if open > 1 && degrees.iter().sum::<usize>() > n {
            continue;
        }
        for seed in [0x1f3a, 0x77c5] {
            let mut order = 1;
            let parts = loop {
                let mut m = Machine::new(set, n, order, degrees.clone(), seed);
                let all = (|| {
                    let mut first = gaps(&mut m, &case.sides, strict)?;
                    for s in &case.rest {
                        first.extend(gaps(&mut m, s, strict)?);
                    }
                    if case.more.is_empty() {
                        return Ok(first);
                    }
                    if imposed(&mut m, set, &case.more, strict)? {
                        return gaps(&mut m, &case.sides, strict);
                    }
                    whole = false;
                    Ok(first)
                })();
                match all {
                    Err(e) if e == jet::DEEPER && order < DEEPEST => order += 1,
                    r => break r,
                }
            };
            match parts {
                // 計算しきれない行は、ほかの次数の答えも使わない
                Err(e) if e == eval::LARGE => return Err(e),
                // 型の合わない次数の組
                Err(e) => {
                    unlike &= e == UNLIKE;
                    why = e;
                    break;
                }
                Ok(v) => match v.iter().find(|(_, v)| v.c.iter().any(|j| j.value() != 0)) {
                    Some((place, _)) => {
                        let place = if place.is_empty() { String::new() } else { format!("{place}の") };
                        let place = if open == 0 { place } else { format!("{}{place}", self_degrees(case, &degrees)) };
                        case.hint.borrow_mut().get_or_insert((n, degrees.clone(), order));
                        if open != 1 {
                            return Ok((Found::Apart(place), whole));
                        }
                        bad.extend(degrees.iter().zip(&case.forms).filter(|x| x.1.is_none()).map(|x| *x.0));
                        out = Some(Found::Apart(place));
                        break;
                    }
                    None => {
                        good.extend(degrees.iter().zip(&case.forms).filter(|x| x.1.is_none()).map(|x| *x.0));
                        out = out.or(Some(Found::Same));
                    }
                },
            }
        }
    }
    good.dedup();
    // 数の関数（0 次）だけが外れる・合う式は、ほかの次数で言う
    if bad.iter().any(|d| *d > 0) && good.iter().any(|d| *d > 0) {
        good.retain(|d| *d > 0);
        bad.retain(|d| *d > 0);
    }
    if !good.is_empty() && !bad.is_empty() {
        return Ok((Found::Mixed(good, bad), whole));
    }
    if out.is_none() && unlike && !why.is_empty() {
        return Ok((Found::Unlike, whole));
    }
    out.map(|f| (f, whole)).ok_or(why)
}

/// 反例の次数「ω が 2 次のとき、」
fn self_degrees(case: &Case, degrees: &[usize]) -> String {
    let name = |k: usize| case.set.roles.iter().find(|r| *r.1 == Role::Form(k)).map(|r| screen(r.0));
    let v: Vec<String> = degrees.iter().enumerate().filter(|(k, _)| case.forms[*k].is_none()).filter_map(|(k, d)| Some(format!("{} が {d} 次", name(k)?))).collect();
    if v.is_empty() { String::new() } else { format!("{}のとき、", v.join("・")) }
}

/// 上の行で決めた名前を、その右辺の名前に開いた、式の名前
fn opened(n: &Node, set: &Setting) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    let mut todo: Vec<(String, usize)> = names_of(std::slice::from_ref(n)).into_iter().collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    while let Some((n, r)) = todo.pop() {
        let by = set.given.get(&(n.clone(), r)).or_else(|| set.given.iter().find(|g| g.0 .0 == n).map(|g| g.1));
        match by {
            Some(g) if seen.insert(n.clone()) => todo.extend(names_of(std::slice::from_ref(&*g.by))),
            Some(_) => {}
            None => {
                out.insert(n);
            }
        }
    }
    out
}

/// 等しくないとき、「どれでも成り立つ」という主張と読む行か（場への条件・名前を決める式なら違う）
fn claimed(case: &Case, used: bool) -> bool {
    // 成分で決める行 ω=ω_idx^i・T=T^i_i
    let parts = |l: &Node, r: &Node| matches!(l, Node::Sym(n, s) if s.is_empty() && !determined(n, 0) && names_of(std::slice::from_ref(r)).iter().any(|x| x.0 == *n && x.1 > 0));
    if let [l, r] = &case.sides[..] {
        if parts(l, r) || parts(r, l) {
            return false;
        }
    }
    // 座標・δ・ε だけでできた、微分か距離 r のある式（x_i だけの行は、数列・データの行）
    let mut placed = case.set.given.contains_key(&("r".to_string(), 0));
    case.sides.iter().for_each(|n| visit(n, &mut |x| placed |= matches!(x, Node::Pre(Op::Partial(_), _))));
    if placed && case.sides.iter().flat_map(|n| opened(n, &case.set)).all(|n| matches!(n.as_str(), "x" | "varepsilon" | "epsilon")) && !case.set.ups.keys().any(|k| matches!(k.0.as_str(), "varepsilon" | "epsilon")) {
        return true;
    }
    if used {
        let (l, r) = (&case.sides[0], &case.sides[case.sides.len() - 1]);
        let (a, b) = (opened(l, &case.set), opened(r, &case.set));
        // 新しい名前を決める行
        let fresh = |x: &Node, other: &BTreeSet<String>| single(x).is_some_and(|(_, n, s)| !case.set.given.keys().any(|k| k.0 == *n) && !other.contains(n) && !determined(n, s.len()) && !s.iter().enumerate().any(|(k, x)| s[..k].iter().any(|y| y.name == x.name)));
        if fresh(l, &b) || fresh(r, &a) {
            return false;
        }
        return a.is_empty() || b.is_empty() || a.intersection(&b).next().is_some();
    }
    let free: Vec<BTreeSet<(String, usize)>> = case.sides.iter().map(|n| names_of(std::slice::from_ref(n))).collect();
    let indexed = free.iter().flatten().any(|x| x.1 > 0);
    let fixed = |x: &(String, usize)| case.set.mode == Mode::Curved && determined(&x.0, x.1) || determined(&x.0, x.1) && !matches!(x.0.as_str(), "R" | "G" | "g");
    // ω と ω_{ij} は同じもの、a_{mn} と a_m は別のもの
    let real = |x: &(String, usize)| -> (String, usize) {
        let ranks: Vec<usize> = case.set.ups.keys().filter(|k| k.0 == x.0).map(|k| k.1).collect();
        (x.0.clone(), if let (0, [r]) = (x.1, &ranks[..]) { *r } else { x.1 })
    };
    let base = |k: usize| -> BTreeSet<(String, usize)> { free[k].iter().filter(|x| !fixed(x)).map(&real).collect() };
    let strong = |k: usize| -> BTreeSet<&String> { free[k].iter().filter(|x| fixed(x) && x.0 != "g").map(|x| &x.0).collect() };
    let zero = |k: usize| free[k].is_empty();
    // g_{ij}g^{ij}=3・δ^i_i=4
    if free.iter().flatten().all(|x| x.0 == "g" && x.1 == 2) && case.sides.iter().any(|n| matches!(n, Node::Num(k, 1) if *k != 0)) {
        return true;
    }
    let (a, b) = (0, case.sides.len() - 1);
    let constant = |x: &(String, usize)| matches!(x.0.as_str(), "varepsilon" | "epsilon") && x.1 > 2;
    if free.iter().flatten().all(constant) {
        return true;
    }
    if zero(a) || zero(b) {
        let n = &case.sides[if zero(a) { b } else { a }];
        let other = &free[if zero(a) { b } else { a }];
        // ビアンキの恒等式・ヤコビの恒等式の形、2 度の d・ι
        let mut nested = false;
        visit(n, &mut |x| nested |= matches!(x, Node::Bracket(a, b) if matches!(**a, Node::Bracket(..)) || matches!(**b, Node::Bracket(..))) || matches!(x, Node::Pre(Op::D, y) if matches!(**y, Node::Pre(Op::D, _))) || matches!(x, Node::Pre(Op::Inside(_), y) if matches!(**y, Node::Pre(Op::Inside(_), _))));
        let many = matches!(n, Node::Add(v) if v.len() > 1);
        return nested || many && other.iter().all(|x| fixed(x) && x.0 != "g" && x.1 >= 3);
    }
    if base(a) != base(b) {
        return false;
    }
    if base(a).is_empty() {
        let has = |k: usize, n: &str| strong(k).iter().any(|x| *x == n);
        return strong(a) == strong(b) || has(a, "Gamma") || has(b, "Gamma") || has(a, "R") && has(b, "R");
    }
    // 番号を入れ替えただけの T_{ij}=T_{ji}・∂_iF_j=∂_jF_i・A_{ij}B_{jk}=B_{ij}A_{jk}
    !(indexed && shape(&case.sides[a]) == shape(&case.sides[b]))
}

/// 同じ形式だけでできた等式か（0 との等式 $\alpha\wedge\alpha=0$ は、形式が 2 度出るときだけ。$d\omega=0$ は条件）
fn shape_sides(case: &Case) -> Option<bool> {
    let names: Vec<BTreeSet<(String, usize)>> = case.sides.iter().map(|n| names_of(std::slice::from_ref(n))).collect();
    let (first, last) = (names.first()?, names.last()?);
    if !first.is_empty() && !last.is_empty() {
        return Some(first == last);
    }
    let mut times = 0;
    case.sides.iter().for_each(|n| visit(n, &mut |x| times += usize::from(matches!(x, Node::Sym(..)))));
    Some(times > first.len().max(last.len()))
}

/// 成分の決まっていないテンソル・場だけの行（ほかの道は、数列の番号と読んで誤りにする）
fn condition(case: &Case) -> bool {
    let mut geometric = false;
    case.sides.iter().for_each(|n| visit(n, &mut |x| geometric |= matches!(x, Node::Pre(Op::Nabla(_) | Op::Along(_) | Op::Lie(_) | Op::D, _))));
    let names = names_of(&case.sides);
    let ranked = names.iter().any(|x| x.1 >= 2);
    let loose = names.iter().any(|x| x.1 == 0 && matches!(case.set.roles.get(&x.0), Some(Role::Scalar)) && !steady_letter(&x.0) && x.0 != "p");
    // 4 元ベクトルの行 p_μ=mu_μ・u_μu^μ=−1
    let mut spacetime = false;
    case.sides.iter().for_each(|n| visit(n, &mut |x| spacetime |= matches!(x, Node::Sym(_, s) if s.iter().any(|s| matches!(s.name.as_str(), "mu" | "nu" | "rho" | "sigma" | "lambda")))));
    // D_{kk}=0 と同じく、∂_iv_i=0・n_in_i=1
    let small = match &case.sides[..] {
        [l, r] => unit(l, r).is_some() || matches!((l, r), (Node::Pre(Op::Partial(a), x), Node::Num(0, _)) if matches!(&**x, Node::Sym(_, s) if s.len() == 1 && s[0].name == a.name)),
        _ => false,
    };
    (geometric || ranked) && !loose || spacetime || small
}

/// 番号の文字・符号・掛ける順を忘れた形
fn shape(n: &Node) -> String {
    match n {
        Node::Sym(n, s) => format!("{n}{}", s.len()),
        Node::Pre(op, x) => {
            let name = format!("{op:?}");
            format!("{}<{}>", name.split(['(', ' ']).next().unwrap_or_default(), shape(x))
        }
        Node::Add(v) => match &v[..] {
            [(_, x)] => shape(x),
            _ => {
                let mut v: Vec<String> = v.iter().map(|x| shape(&x.1)).collect();
                v.sort();
                format!("+{v:?}")
            }
        },
        Node::Term(v) => {
            let mut v: Vec<String> = v.iter().map(|x| shape(&x.1)).collect();
            v.sort();
            format!("*{v:?}")
        }
        Node::Delta(..) => "δ".into(),
        other => format!("{other:?}"),
    }
}

/// 座標の一覧の行の答え。平方根のある式は、根の中が平方数になる値を選び、どの値でも同じ答えのときだけ
fn settled(case: &Case, set: &Setting, n: usize) -> Option<Found> {
    let (mut good, mut bad): (usize, Option<String>) = (0, None);
    let (mut count, mut need) = (0, 2);
    for seed in 0..40u64 {
        let mut order = 1;
        let (r, rooted) = loop {
            let mut m = Machine::new(set, n, order, Vec::new(), 0x1f3a + 7919 * seed);
            let r = gaps(&mut m, &case.sides, set.mode != Mode::Plain);
            match r {
                Err(e) if e == jet::DEEPER && order < DEEPEST => order += 1,
                r => break (r, m.rooted.get()),
            }
        };
        if rooted {
            need = 6;
        }
        match r {
            Err(e) if e == functions::AGAIN || rooted && e == "計量の平方根" => continue,
            Err(_) => return None,
            Ok(v) => match v.iter().find(|(_, v)| v.c.iter().any(|j| j.value() != 0)) {
                Some((place, _)) => {
                    let place = if place.is_empty() { String::new() } else { format!("{place}の") };
                    bad.get_or_insert(place);
                }
                None => good += 1,
            },
        }
        count += 1;
        if count >= need {
            break;
        }
    }
    match bad {
        _ if count < need => None,
        None => Some(Found::Same),
        Some(_) if good > 0 => None,
        Some(at) => Some(Found::Apart(at)),
    }
}

/// 座標と計量の決まった一覧の行（[`chart`]）
fn on_chart(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool) -> Option<Told> {
    let (case, ab, either) = chart::case(row, above, decided)?;
    let n = case.dims[0];
    let mut answer = settled(&case, &case.set, n)?;
    // 定数とも関数とも読める文字: 答えが違えば、言わない
    if !either.is_empty() {
        let mut set = case.set.clone();
        set.chart.iter_mut().for_each(|c| either.iter().for_each(|n| {
            c.free.insert(n.clone(), Vec::new());
        }));
        let other = settled(&case, &set, n)?;
        match (&answer, &other) {
            (Found::Same, Found::Same) => {}
            (Found::Apart(_), Found::Apart(_)) => answer = other,
            _ => return None,
        }
    }
    let of = case.set.chart.as_ref()?;
    let inside = |n: &&String| !n.contains('∆');
    let names: Vec<String> = of.free.keys().chain(case.set.ups.keys().map(|k| &k.0)).filter(inside).map(|n| match of.free.get(n) {
        Some(at) if !at.is_empty() => format!("{}({})", screen(n), at.iter().map(|k| screen(&of.names[*k])).collect::<Vec<_>>().join(", ")),
        _ => screen(n),
    }).collect::<BTreeSet<_>>().into_iter().collect();
    let notes = {
        let mut curved = false;
        case.sides.iter().for_each(|n| visit(n, &mut |x| curved |= matches!(x, Node::Sym(n, s) if matches!(n.as_str(), "R" | "K" | "Ric" | "Riem") && !of.free.contains_key(n) && (s.len() != 1))));
        if curved { vec!["曲率は R^k_{lij} = ∂ᵢΓ^k_{jl} − ∂ⱼΓ^k_{il} + Γ^k_{ia}Γ^a_{jl} − Γ^k_{ja}Γ^a_{il}、リッチは R_{lj} = R^i_{lij} と読みました".to_string()] } else { Vec::new() }
    };
    let told = |kind: String| Some(Told { kind, notes: notes.clone(), names: ab.used.clone() });
    let listed = names.join("、");
    match answer {
        Found::Same if names.is_empty() => told("成り立つ（真）。どの点でも等しい".into()),
        Found::Same => told(format!("成り立つ（真）。どの点でも、どの {listed} でも等しい")),
        Found::Apart(at) => {
            // 決めていない f・V への条件 Δf=0
            let metric: BTreeSet<String> = of.square.iter().chain(of.cells.iter().map(|c| &c.2)).flat_map(|n| names_of(std::slice::from_ref(&**n))).map(|x| x.0).collect();
            let free = |n: &Node| -> BTreeSet<String> { names_of(std::slice::from_ref(n)).into_iter().map(|x| x.0.trim_end_matches('\'').to_string()).filter(|n| !metric.contains(n) && (of.free.contains_key(n) || case.set.ups.keys().any(|k| k.0 == *n) || case.set.roles.contains_key(n))).collect() };
            if free(&case.sides[0]) != free(&case.sides[case.sides.len() - 1]) {
                // 計量が決まっていれば、足りないのは V の行（derivatives/covariant.rs がそう言う）
                let open = metric.iter().any(|n| of.free.contains_key(n));
                return if open { told(CONDITION.into()) } else { None };
            }
            told(format!("成り立たない（偽）。{}{at}両辺が違います", if names.is_empty() { String::new() } else { format!("一般の {listed} では、") }))
        }
        _ => None,
    }
}

/// 行の答え。`above` は上の行、`decided` は値の決まっている名前（スライダーなど）か
/// 番号を倍にした項のある数列の決まり $a_n=a_{2n}$ の行か（2n は、番号 2 つの並びではない）
fn stretched(line: &str) -> bool {
    let Some((head, body)) = line.split_once('=') else { return false };
    let Some((name, index)) = head.trim().strip_suffix(')').and_then(|h| h.split_once("_(")) else { return false };
    let letter = index.trim();
    letter.len() == 1 && letter.starts_with(|c: char| c.is_ascii_alphabetic()) && body.match_indices(&format!("{name}_(")).any(|(k, m)| {
        let inner = body[k + m.len()..].split(')').next().unwrap_or_default().trim();
        inner.strip_suffix(letter).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
    })
}

pub fn judge(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool) -> Option<Told> {
    if above.iter().any(|l| stretched(l)) {
        return None;
    }
    if let Some((names, degree)) = declared(row).filter(|_| !row.contains('=') && row.contains("{Omega}")) {
        // α∈Ω^1(M)。中身を決めた ω なら、確かめる主張（views/closed_forms.rs）
        let open = names.iter().all(|n| (greek(n) || n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic())) && !decided(n) && !above.iter().any(|l| l.contains('=') && heads(l).contains(n)));
        return (open && !names.is_empty()).then(|| Told { kind: format!("{} は {degree} 次の微分形式です（次数の宣言）", names.iter().map(|n| screen(n)).collect::<Vec<_>>().join("・")), notes: Vec::new(), names: Vec::new() });
    }
    let chart = above.iter().any(|l| metric_line(l));
    let mut from = Vec::new();
    let first = attempt(row, above, decided, &mut from);
    // 上の行が「どれでも成り立つ」という主張なら、条件には使わない（偽の主張を条件にすると、偽の行まで真になる）
    let asked: Vec<usize> = if !chart { from } else if first.is_none() && row.contains('=') && read::sides(row, &mut 0).is_some() { (0..above.len()).filter(|k| !metric_line(above[*k])).collect() } else { Vec::new() };
    let mut kept: Vec<&str> = Vec::new();
    for (k, l) in above.iter().enumerate() {
        let told = |above: &[&str]| attempt(l, above, decided, &mut Vec::new()).is_some_and(|t| t.kind.starts_with("成り立"));
        // 計量の無い行は、その行だけで主張と分かるときか、出る名前が全部、上の行で決めた名前のとき（D_{kk}=0 は D への条件）
        let settled = || read::sides(l, &mut 0).is_some_and(|v| names_of(&v).iter().filter(|x| !determined(&x.0, x.1)).all(|x| kept.iter().any(|k| k.contains('=') && heads(k).first() == Some(&x.0))));
        let claim = asked.contains(&k) && l.trim() != row.trim() && if chart || settled() { told(&kept) } else { told(&[]) };
        if !claim {
            kept.push(l);
        }
    }
    let told = if kept.len() == above.len() { first } else { attempt(row, &kept, decided, &mut Vec::new()) };
    told.or_else(|| (!chart && naming(row, above, decided)).then(|| Told { kind: CONDITION.into(), notes: Vec::new(), names: Vec::new() }))
}

/// 中身を決めていない名前だけの、条件・名前を決める行か: $n_in_i=1$・$\partial_iv_i=0$・$n_i=x_i/r$・$\omega=df$・$F=dA+A\wedge A$
fn naming(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool) -> bool {
    let Some(sides) = read::sides(row, &mut 0) else { return false };
    let [l, r] = &sides[..] else { return false };
    let names = names_of(&sides);
    let right = names_of(std::slice::from_ref(r));
    let fresh = |n: &String| !decided(n) && !above.iter().any(|a| *a != row && heads(a).contains(n));
    if let Node::Sym(n, s) = l {
        // 直交行列 R の下の B=RAR^⊤ と、成分で書いた場 X=X^i∂_i
        let turned = || {
            let mut hit = false;
            visit(r, &mut |x| hit |= matches!(x, Node::Turned(_)));
            hit && above.iter().filter_map(|a| read::sides(a, &mut 0)).any(|v| matches!(&v[..], [a, b] if turning(a, b).or_else(|| turning(b, a)).is_some_and(|t| right.contains(&(t, 0)))))
        };
        let field = || field_letter(n) && right.contains(&(n.clone(), 1)) && {
            let mut hit = false;
            visit(r, &mut |x| hit |= matches!(x, Node::Bare(Op::Partial(_))));
            hit
        };
        if s.is_empty() && fresh(n) && !right.contains(&(n.clone(), 0)) && (n.starts_with(|c: char| c.is_ascii_uppercase()) && turned() || field()) {
            return true;
        }
    }
    let letters = |s: &[Slot]| s.iter().all(|x| !x.name.starts_with('#') && !matches!(x.name.as_str(), "n" | "x" | "y" | "z" | "t" | "u" | "v" | "r"));
    // 上の行で決めた名前・値の決まった名前・数列の番号 a_n
    if names.iter().any(|x| decided(&x.0) || above.iter().any(|a| heads(a).iter().any(|h| *h == x.0 || a.contains(['⟦', '[']) && h.to_ascii_lowercase() == x.0))) {
        return false;
    }
    let (mut indexed, mut form, mut plain) = (true, false, true);
    sides.iter().for_each(|n| visit(n, &mut |x| match x {
        Node::Sym(_, s) => indexed &= letters(s),
        // 座標の微分 dx・関数でない文字
        Node::Pre(Op::D, y) => {
            form = true;
            plain &= !matches!(&**y, Node::Sym(n, s) if s.is_empty() && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "f" | "g" | "h") && (!greek(n) || matches!(n.as_str(), "theta" | "phi")));
        }
        Node::Term(v) => form |= v.iter().skip(1).any(|x| x.0 == Link::Wedge),
        _ => {}
    }));
    if !indexed {
        return false;
    }
    if unit(l, r).is_some() && names.iter().any(|x| x.1 == 1) {
        return true;
    }
    // ∂_iv_i=0
    let slope = |n: &Node| matches!(n, Node::Pre(Op::Partial(a), x) if !a.name.starts_with('#') && matches!(&**x, Node::Sym(n, s) if n != "x" && s.len() == 1 && s[0].name == a.name));
    if slope(l) && matches!(r, Node::Num(0, _)) {
        return true;
    }
    match l {
        // ε_{ij}=(∂_iu_j+∂_ju_i)/2
        Node::Sym(n, s) if s.len() > 1 => {
            !determined(n, s.len()) && right.iter().any(|x| x.1 > 0) && !right.iter().any(|x| x.0 == *n)
        }
        // n_i=x_i/r
        Node::Sym(n, s) if s.len() == 1 => n != "x" && names.contains(&("x".into(), 1)) && names.contains(&("r".into(), 0)) && !names_of(std::slice::from_ref(r)).iter().any(|x| x.0 == *n),
        // ω=df・F=dA+A∧A
        Node::Sym(n, s) if s.is_empty() => form && plain && !scalar_letter(n) && n != "x" && (greek(n) || n.starts_with(|c: char| c.is_ascii_uppercase())) && !names_of(std::slice::from_ref(r)).contains(&(n.clone(), 0)) && !names.iter().any(|x| matches!(x.0.as_str(), "x" | "y" | "z" | "r" | "t" | "u" | "v") && x.1 == 0),
        _ => false,
    }
}

/// 上の行を全部条件として、行を読む。`from` は、名前の決め方でない条件に使った行の番号
fn attempt(row: &str, above: &[&str], decided: &dyn Fn(&str) -> bool, from: &mut Vec<usize>) -> Option<Told> {
    if above.iter().any(|l| metric_line(l)) {
        return on_chart(row, above, decided);
    }
    // r=√(x_kx_k)・r^2=x_kx_k は、距離 r を決める行
    if row.len() < 40 && row.contains('r') && row.contains("x_(") && !decided("r") {
        if let [l, r] = &read::sides(row, &mut 0)?[..] {
            let by = |l: &Node, r: &Node| {
                let mut ab = Above::default();
                ab.take(vec![l.clone(), r.clone()]);
                ab.given.get(&("r".to_string(), 0)).is_some_and(|g| matches!(&*g.by, Node::Pre(Op::Sqrt, x) if square_of_place(x)))
            };
            if by(l, r) || by(r, l) {
                return Some(Told { kind: CONDITION.into(), notes: Vec::new(), names: Vec::new() });
            }
        }
    }
    let (case, ab) = case(row, above, decided)?;
    from.clone_from(&ab.from);
    // 曲率と並べて書いた K は、2 次元のガウス曲率（成り立つときだけ言う）
    let names = names_of(&case.sides);
    if case.set.mode == Mode::Curved && !decided("K") && names.contains(&("K".to_string(), 0)) && !ab.given.contains_key(&("K".into(), 0)) && names.iter().any(|x| x.0 == "R") && !ab.given.keys().any(|k| k.0 == "R") {
        let mut set = case.set.clone();
        set.steady.clear();
        set.roles.remove("K");
        set.given.insert(("K".into(), 0), Given { slots: Vec::new(), by: Rc::new(Node::Term(vec![(Link::Near, Node::Num(1, 2)), (Link::Near, Node::Sym("R".into(), Vec::new()))])) });
        if let Ok((Found::Same, true)) = found(&case, &set, 2) {
            return Some(Told { kind: "成り立つ（真）。どの計量でも等しい（2 次元。成分とその微分を独立な値として、両辺を計算しました）".into(), notes: vec!["K は、2 次元のガウス曲率（スカラー曲率の半分）と読みました".into()], names: ab.used });
        }
    }
    let used = !ab.used.is_empty();
    // スライダーの値は、どの値でも成り立つ式のときだけ使わずに済む
    let sliders: Vec<String> = names_of(&case.sides).into_iter().chain(ab.given.values().flat_map(|g| names_of(std::slice::from_ref(&*g.by)))).map(|x| x.0).filter(|n| decided(n)).collect();
    // まず、どの文字も関数として。違えば、定数にも使う文字を定数として
    let mut set = case.set.clone();
    let steady = std::mem::take(&mut set.steady);
    let mut out: Vec<(usize, Found)> = Vec::new();
    let mut whole = true;
    let large = std::cell::Cell::new(false);
    let rooted = case.set.mode == Mode::Plain && case.sides.iter().chain(ab.given.values().map(|g| &*g.by)).any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Pre(Op::Sqrt | Op::Abs, _)) || matches!(x, Node::Pow(_, e) if eval::halves(e).is_some()));
        hit
    });
    if rooted && !(case.more.is_empty() && case.rest.is_empty()) {
        return None;
    }
    let run = |set: &Setting, whole: &mut bool| -> Vec<(usize, Found)> {
        let mut out = Vec::new();
        for n in &case.dims {
            // 平方根の入る式は、根の中が平方数になる値で
            if rooted {
                out.extend(settled(&case, set, *n).map(|f| (*n, f)));
                continue;
            }
            match found(&case, set, *n) {
                Ok((f, w)) => {
                    *whole &= w;
                    out.push((*n, f));
                }
                Err(e) if e == eval::LARGE => {
                    large.set(true);
                    break;
                }
                Err(_) => {}
            }
        }
        out
    };
    out.extend(run(&set, &mut whole));
    (!out.is_empty() && !large.get()).then_some(())?;
    let mut notes = ab.notes.clone();
    let same = |v: &[(usize, Found)]| v.iter().all(|x| x.1 == Found::Same);
    if !same(&out) && !steady.is_empty() {
        let first = case.hint.take();
        set.steady.clone_from(&steady);
        let mut w = true;
        let again = run(&set, &mut w);
        if large.get() {
            return None;
        }
        if same(&again) && !again.is_empty() {
            notes.push(format!("{} は、位置によらない定数としました", steady.iter().map(|n| screen(n)).collect::<Vec<_>>().join("・")));
            out = again;
            whole = w;
        } else {
            // 関数としての反例のまま
            set.steady.clear();
            case.hint.replace(first);
        }
    }
    let list = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("・");
    let good: Vec<usize> = out.iter().filter(|x| x.1 == Found::Same).map(|x| x.0).collect();
    let bad: Vec<usize> = out.iter().filter(|x| x.1 != Found::Same).map(|x| x.0).collect();
    let free: Vec<String> = {
        let own = names_of(&case.sides);
        let mut v: Vec<String> = own.iter().filter(|x| !(determined(&x.0, x.1) && !case.set.roles.contains_key(&x.0) && (case.set.mode == Mode::Curved || !matches!(x.0.as_str(), "R" | "G" | "g"))) && !(x.0 == "r" && rooted) && !(x.0 == "n" && case.set.mode != Mode::Plain) && !(x.0 == "I" && case.set.mode == Mode::Plain && x.1 == 0)).map(|x| screen(&x.0)).collect();
        v.dedup();
        v
    };
    let what = match case.set.mode {
        Mode::Curved if free.is_empty() => "計量".to_string(),
        _ if free.is_empty() => String::new(),
        _ => free.join("、"),
    };
    if case.set.mode == Mode::Curved {
        let names = names_of(&case.sides);
        if names.iter().any(|x| matches!(x.0.as_str(), "R" | "Ric" | "Riem" | "G") && determined(&x.0, x.1)) {
            notes.push("曲率は R^k_{lij} = ∂ᵢΓ^k_{jl} − ∂ⱼΓ^k_{il} + Γ^k_{ia}Γ^a_{jl} − Γ^k_{ja}Γ^a_{il}、リッチは R_{lj} = R^i_{lij} と読みました".into());
        }
    }
    let under = if used { "上の行の条件の下で、" } else { "" };
    let told = |kind: String| Some(Told { kind, notes: notes.clone(), names: ab.used.iter().chain(&sliders).cloned().collect() });
    if bad.is_empty() {
        let every = if what.is_empty() { String::new() } else { format!("{under}どの {what} でも等しい") };
        // δ と ε だけの行は、どの番号について足したかを言う
        let twice = if case.set.mode == Mode::Plain && free.is_empty() { repeated(&case.sides) } else { Vec::new() };
        let count = if case.set.mode == Mode::Plain && free.is_empty() {
            case.sides.iter().filter_map(|n| letters(n, false).ok()).map(|c| c.free.iter().filter(|x| !x.0.starts_with('#')).count() as u32).max().unwrap_or(0)
        } else {
            0
        };
        let every = match (count, twice.is_empty()) {
            (0, true) => every,
            (0, false) => format!("2 回出る番号 {} について足しました", twice.join("・")),
            (k, true) => format!("{} 個の成分がすべて同じ", good.iter().map(|n| n.pow(k)).max().unwrap_or(1)),
            (k, false) => format!("{} 個の成分がすべて同じ（2 回出る番号 {} について足しました）", good.iter().map(|n| n.pow(k)).max().unwrap_or(1), twice.join("・")),
        };
        return told(format!("成り立つ（真）。{every}（{} 次元。成分とその微分を独立な値として、両辺を計算しました）", list(&good)));
    }
    // 上の行で決めた曲率と、計量の微分を一緒に使う式は、同じ計量になるかを調べていない
    let bent = ab.given.keys().any(|k| k.0 == "R" && k.1 > 1) && case.sides.iter().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Pre(Op::Nabla(_) | Op::Partial(_), _)) || matches!(x, Node::Sym(g, _) if g == "Gamma"));
        hit
    });
    if bent {
        return None;
    }
    // 番号 2 つの ε は、ひずみとも 2 次元の符号とも読む
    let traced = |n: &Node| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Sym(e, s) if matches!(e.as_str(), "varepsilon" | "epsilon") && s.len() == 2 && s[0].name == s[1].name));
        hit
    };
    let doubt = case.set.roles.get("theta").is_some_and(|r| matches!(r, Role::Form(_))) || case.set.ups.keys().any(|k| matches!(k.0.as_str(), "varepsilon" | "epsilon")) && !case.sides.iter().any(traced);
    if !whole || !sliders.is_empty() {
        return None;
    }
    // 次数で決まる式（α∧α=0・⋆⋆ω=ω）
    let mixed: Vec<(usize, &Vec<usize>, &Vec<usize>)> = out.iter().filter_map(|x| if let Found::Mixed(a, b) = &x.1 { Some((x.0, a, b)) } else { None }).collect();
    let starred = case.sides.iter().any(|n| {
        let mut hit = matches!(n, Node::Num(0, _));
        visit(n, &mut |x| hit |= matches!(x, Node::Pre(Op::Star, _)));
        hit
    });
    if !mixed.is_empty() && starred && shape_sides(&case) == Some(true) {
        let of = screen(case.set.roles.iter().find(|r| matches!(r.1, Role::Form(k) if case.forms[*k].is_none())).map_or("ω", |r| r.0));
        let v: Vec<String> = mixed.iter().map(|(n, a, b)| format!("{n} 次元では {of} が {} 次なら成り立ち、{} 次では成り立ちません", list(a), list(b))).collect();
        return told(format!("次数によります。{}", v.join("。")));
    }
    if out.iter().all(|x| x.1 == Found::Unlike) && (used || shape_sides(&case) == Some(true)) {
        return case.forms.iter().any(Option::is_none).then(|| told("成り立たない（偽）。両辺の形式の次数が違います".into())).flatten();
    }
    if doubt && !used {
        return None;
    }
    // 上の行が決めた名前・条件を付けた名前が、この行に出るか（p_μ=mu_μ の下の u_μu^μ=−1 は、u への条件のまま）
    let own: BTreeSet<String> = names_of(&case.sides).into_iter().map(|x| x.0).collect();
    let fixed = ab.given.keys().map(|k| &k.0).chain(ab.laws.keys()).any(|n| own.contains(n));
    // 記号 1 つの式 D_{kk}=0 は、D の対称の条件があっても、条件を足す行と読める
    let alone = case.sides.iter().all(|n| matches!(n, Node::Num(..)) || single(n).is_some()) && case.sides.iter().any(|n| matches!(n, Node::Num(..)));
    let bound = !case.more.is_empty() || !alone && (ab.signs.keys().any(|k| own.contains(&k.0)) || ab.turns.iter().any(|n| own.contains(n)) || ab.units.iter().any(|n| own.contains(&n.0)));
    let used = used && (fixed || bound);
    if !claimed(&case, used) {
        return condition(&case).then(|| told(CONDITION.into())).flatten();
    }
    if doubt && (!used || case.set.roles.contains_key("theta")) {
        return None;
    }
    // 微分の入った条件は、ほかの点まで続けられるかを調べていない
    let deep = case.more.iter().flatten().any(|n| {
        let mut hit = false;
        visit(n, &mut |x| hit |= matches!(x, Node::Pre(Op::Nabla(_) | Op::Along(_) | Op::Lie(_), _)));
        hit
    });
    if deep {
        return told("真か偽か、この方法では決められません（条件の行を満たす場があるかを調べていません）".into());
    }
    // 計量の無い式が低い次元で成り立つのは、次数が足りずに両辺とも 0 になるため
    if !good.is_empty() && case.metric {
        return told(format!("次元によります。{} 次元では成り立ち、{} 次元では成り立ちません", list(&good), list(&bad)));
    }
    let place = out.iter().find_map(|x| if let Found::Apart(p) = &x.1 { Some(p.clone()) } else { None }).unwrap_or_default();
    let higher = if good.is_empty() && case.set.mode == Mode::Plain && free.is_empty() && !rooted {
        format!("{} 次元では、", list(&bad))
    } else if good.is_empty() { String::new() } else { format!("{} 次元で、", list(&bad)) };
    let hint = case.hint.borrow().clone();
    let such = hint.and_then(|(n, degrees, order)| example::example(&case, &set, n, degrees, order)).map_or(String::new(), |e| format!("（{e}）"));
    told(format!("成り立たない（偽）。{under}{higher}{}{place}両辺が違います{such}", if what.is_empty() { String::new() } else { format!("一般の {what} では、") }))
}
