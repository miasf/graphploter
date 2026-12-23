//! 小片の種類を広げたリーマン和（文書 28 の 2.5a の (c)・RL9）: $n$ 重・線・面・流束・$m$ 次元。
//!
//! 作りは 1 つ: 写像 $\Phi:\mathbb R^m\to\mathbb R^N$ と箱の分割 $\Delta_1\times\dots\times\Delta_m$。小片（箱 1 つ）ごとに、$m$ 本の**辺のベクトル** $e_d$ を持つ
//!
//! | | 辺 $e_d$ | 小片の大きさ |
//! |---|---|---|
//! | $\Phi$ を書かない（$n$ 重） | $\Delta x_d$ だけ進む座標の向き | $\Delta x_1\cdots\Delta x_m$ |
//! | $m=1$（線） | 弦 $\gamma(t_k)-\gamma(t_{k-1})$ | $\lVert e_1\rVert$ |
//! | $m\ge2$（面など） | 接する平行四辺形の辺 $\Phi_{u_d}\Delta u_d$（代表点での微分） | $\sqrt{\det(e_a\cdot e_b)}$ |
//!
//! 数の関数なら「値 × 大きさ」、ベクトルの関数なら $F\cdot e_1$（$m=1$）・$\det(F,e_1,\dots,e_m)$（$N=m+1$。面では $F\cdot(e_1\times e_2)$）を足す。
//! 種類（[`Sort`]）は、関数の値（数・ベクトル）・分割の数・4 つ目の成分の数で決まり、違うのは名前と絵だけ。
//! 面を内接する三角形で足さないのは、細かくしても面積に近づかないことがあるため（シュワルツの提灯）
//!
//! | ファイル | 中身 |
//! |---|---|
//! | この下 | 形と値。ほかの機能から引く入口は [`Pieces::of`]・[`Pieces::on`]（別の分割の組での和）・[`Pieces::value`]・[`Pieces::extremes`]・[`Pieces::integral`] |
//! | `pieces/form.rs` | 本来の形 |
//! | `pieces/read.rs` | $\Sigma_i\Sigma_j$ で書いた行の読み取り |
//! | `pieces/rows.rs` | 積分の行を、分割・代表点・和の行にする |
//! | `pieces/draw.rs` | 絵（柱・短冊・接する小片・法線の矢印と柱・小さなグラフ） |
//!
//! テストは `core/tests/view_riemann_pieces.rs`

use super::super::choice::reach::reach_box;
use super::super::choice::Reach;
use super::super::partition::{letter_for, nodes_of, short, shown_name, Nodes};
use super::{balanced, num, number, Extremes, Integrand, Kind, Running, Sum, Tags, KEPT, POINT};
use crate::accurate;
use crate::eval::Program;
use crate::expand::{add_note, Expander, Val};
use crate::functions::Func;
use crate::parser::Expr;
use crate::timing::{note_unfinished, resume, save, Resumed};

pub(crate) mod draw;
pub(crate) mod form;
pub(crate) mod read;
pub(crate) mod rows;

/// まとめて計算する小片の数
const CHUNK: usize = 1024;
/// 代表点の座標を覚えておく、1 つの分割の区間の数（これより多い分割では、そのつど計算する。区間の数の上限ではない）
const TAGS: usize = 1 << 20;

/// 計算の中だけの変数 $u_d$（利用者が書けない名前）
pub(super) fn var(d: usize) -> String {
    format!("#piece{d}")
}

fn vars(m: usize) -> Vec<Expr> {
    (0..m).map(|d| Expr::Var(var(d))).collect()
}

/// 図形の変数の文字（その場に書いた組のとき。初めに合うもの）
fn letters_of(m: usize) -> &'static [&'static [&'static str]] {
    match m {
        1 => &[&["t"], &["u"], &["s"], &["theta"], &["x"]],
        2 => &[&["u", "v"], &["s", "t"], &["theta", "phi"], &["phi", "theta"], &["x", "y"]],
        _ => &[&["u", "v", "w"], &["x", "y", "z"], &["x", "y", "z", "w"]],
    }
}

// ---------------------------------------------------------------------------
// 関数・写像
// ---------------------------------------------------------------------------

/// 足す関数 f・写像 Φ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fun {
    /// 定義した関数の名前（その場に書いた式なら `None`）
    pub name: Option<String>,
    /// 引数の文字（名前なら、定義に書いた文字）
    pub letters: Vec<String>,
    /// 式（名前なら使わない）
    pub body: Expr,
    /// 値の成分の数（数なら `None`）
    pub parts: Option<usize>,
}

impl Fun {
    /// 引数の式から。`dims` は引数の数、`choices` はその場に書いた式で使える文字、`what` は誤りの文での呼び名
    fn of(x: &mut Expander, e: &Expr, dims: usize, choices: &[&[&str]], what: &str, count: impl Fn(usize) -> String) -> Result<Fun, String> {
        if let Expr::Var(name) = e {
            if !x.params.contains_key(name) {
                if let Some(n) = crate::expand::function_arity(name) {
                    if n != dims {
                        return Err(count(n));
                    }
                    let parts = crate::expand::function_sides(name).map(|s| s.1).filter(|p| *p > 1);
                    let letters = match x.defs.get(name) {
                        Some(crate::expand::Def::Function { args, .. }) => args.clone(),
                        _ => choices[0].iter().take(dims).map(|s| s.to_string()).collect(),
                    };
                    return Ok(Fun { name: Some(name.clone()), letters, body: Expr::Var(name.clone()), parts });
                }
                let coordinate = choices.iter().any(|c| c.contains(&name.as_str()));
                if !coordinate && x.defs.get(name).is_none() && x.defs.views.get(name).is_none() {
                    let n = shown_name(name);
                    return Err(format!("{what} {n} を決める行がありません（{n}({})=… のような行を足してください）", choices[0].iter().take(dims).copied().collect::<Vec<_>>().join(",")));
                }
            }
        }
        match crate::expand::isolated(|| Expander::new(x.defs, x.params).val(e)) {
            Ok(Val::Fn { arity, body }) if arity == dims => Ok(Fun { name: None, letters: (0..arity).map(crate::expand::arg_name).collect(), parts: size_of(&body), body }),
            Ok(Val::Fn { arity, .. }) => Err(count(arity)),
            Ok(Val::S(v)) => {
                let mut free = Vec::new();
                v.collect_vars(&mut free);
                free.retain(|n| !x.params.contains_key(n));
                let Some(letters) = choices.iter().find(|c| free.iter().all(|f| c.iter().take(dims).any(|l| l == f))) else {
                    let list = choices[0].iter().take(dims).copied().collect::<Vec<_>>().join("・");
                    let odd = free.iter().find(|f| !choices[0].contains(&f.as_str())).or(free.first()).map_or(String::new(), |f| shown_name(f));
                    return Err(format!("{what}は {list} の式で書いてください（{odd} が決まりません）"));
                };
                // 名前で書いた値（γ=(cos t, sin t)）は、中の文字に入れられるように開いておく
                let hidden = {
                    let mut names = Vec::new();
                    e.collect_vars(&mut names);
                    names.iter().any(|n| !x.params.contains_key(n) && x.defs.get(n).is_some() && crate::expand::function_arity(n).is_none())
                };
                Ok(Fun { name: None, letters: letters.iter().take(dims).map(|s| s.to_string()).collect(), parts: size_of(&v), body: if hidden { v } else { e.clone() } })
            }
            // 𝟏_ℚ(x) のように、そのままでは開けない式
            Err(_) => Ok(Fun { name: None, letters: choices[0].iter().take(dims).map(|s| s.to_string()).collect(), parts: size_of(e), body: e.clone() }),
        }
    }

    /// 点での値の式（展開する前）
    pub fn at(&self, args: &[Expr]) -> Expr {
        match &self.name {
            Some(f) => Expr::Apply { name: f.clone(), primes: 0, args: args.to_vec() },
            None => self.body.substitute(&|n| self.letters.iter().position(|l| l == n).and_then(|k| args.get(k).cloned())),
        }
    }

    /// 定義の中身まで開いた、点での値の式（開けなければ `None`）
    pub fn opened(&self, x: &mut Expander, args: &[Expr]) -> Option<Expr> {
        match &self.name {
            Some(f) => match crate::expand::isolated(|| x.val(&Expr::Var(f.clone()))) {
                Ok(Val::Fn { body, .. }) => Some(crate::expand::apply_body(&body, args)),
                _ => None,
            },
            None => Some(self.at(args)),
        }
    }

    /// 点での値の成分（展開した式）
    pub fn parts_at(&self, x: &mut Expander, args: &[Expr]) -> Result<Vec<Expr>, String> {
        Ok(components(x.scalar(&self.at(args))?))
    }

    /// 数 1 か
    pub fn is_one(&self) -> bool {
        self.name.is_none() && matches!(self.body, Expr::Num(v) if v == 1.0)
    }
}

fn components(e: Expr) -> Vec<Expr> {
    match e {
        Expr::Tuple(v) | Expr::List(v, ..) => v,
        Expr::Matrix { cols: 1, items, .. } | Expr::Matrix { rows: 1, items, .. } => items,
        e => vec![e],
    }
}

fn size_of(e: &Expr) -> Option<usize> {
    match e {
        Expr::Tuple(v) => Some(v.len()),
        Expr::Matrix { rows, cols: 1, .. } => Some(*rows),
        Expr::Matrix { rows: 1, cols, .. } => Some(*cols),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 形
// ---------------------------------------------------------------------------

/// 和の種類（足し方は同じで、違うのは名前と絵だけ）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sort {
    /// Φ が恒等: $n$ 重
    Volume,
    /// 曲線の長さ × 数
    Curve,
    /// 曲線に沿ったベクトル場
    Work,
    /// 曲面の面積 × 数
    Surface,
    /// 曲面を通り抜けるベクトル場
    Flux,
    /// 3 次元以上の図形
    Body,
    /// 1 つ次元の低い図形（3 次元以上）を通り抜けるベクトル場
    HyperFlux,
}

/// 足すもの 1 組: $\sum f(\Phi(\zeta))\cdot$（小片の大きさ）
#[derive(Debug, Clone)]
pub(crate) struct Pieces {
    pub kind: Kind,
    /// 行に書いた名前（`R`・`U`。Σ で書いた行では空）
    pub name: String,
    pub f: Fun,
    /// 図形 Φ（書かなければ恒等）
    pub map: Option<Fun>,
    /// 分割ごとの、点と代表点の決まり（[`Sum`] の関数は使わない）
    pub axes: Vec<Sum>,
    /// 1 つの ζ を、2 つ以上の分割に使っているか（任意なら、小片ごとに別々に選ぶ）
    pub shared: bool,
    /// 書いた引数（f・Δ・ζ・Φ。Σ で書いた行では空）
    pub written: Vec<Expr>,
    /// Φ の成分の数（恒等なら m）
    pub space: usize,
}

/// 直積 `{Delta}_1×{Delta}_2` を分割に分ける
pub(crate) fn factors(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::Op { op, args } if op == "cross" => args.iter().flat_map(factors).collect(),
        e => vec![e.clone()],
    }
}

/// 種類を広げた和か（分割が 2 つ以上・4 つ目が組）。1 変数の和・スティルチェスの和は [`Sum`]
pub(crate) fn applies(x: &mut Expander, op: &str, args: &[Expr]) -> bool {
    let Some(partition) = args.get(2) else { return false };
    if factors(partition).len() > 1 {
        return true;
    }
    if op != "rsum" {
        return false;
    }
    match args.get(4) {
        Some(Expr::Var(n)) if crate::expand::function_arity(n).is_some() => crate::expand::function_sides(n).is_some_and(|s| s.0 > 1 || s.1 > 1),
        Some(g) => matches!(crate::expand::isolated(|| Expander::new(x.defs, x.params).val(g)), Ok(Val::S(v)) if size_of(&v).is_some_and(|p| p > 1)),
        None => false,
    }
}

/// 分割 1 つの、点と代表点の決まり
fn axis(x: &mut Expander, partition: &Expr, nodes: Nodes, tags: Tags, tag: &Expr, prefer: &[&str]) -> Sum {
    Sum {
        kind: Kind::Tagged,
        name: String::new(),
        f: Integrand::Body(POINT.into(), Expr::Var(POINT.into())),
        nodes,
        tags,
        weight: None,
        written: vec![Expr::Var(POINT.into()), partition.clone(), tag.clone()],
        count: super::super::partition::count_expr(x, partition),
        letter: letter_for(x, partition, prefer),
    }
}

/// 分割 d の点の、使いたい文字
pub(super) fn wanted(mapped: bool, m: usize, d: usize) -> &'static [&'static str] {
    match (mapped, m, d) {
        (true, 1, _) => &["t", "u", "x"],
        (true, _, 0) => &["u", "t", "x"],
        (true, _, 1) => &["v", "y"],
        (true, _, 2) => &["w", "z"],
        (_, _, 0) => &["x", "t", "u"],
        (_, _, 1) => &["y", "v"],
        (_, _, 2) => &["z", "w"],
        (_, _, 3) => &["p"],
        (_, _, 4) => &["q"],
        _ => &[],
    }
}

impl Pieces {
    /// 命令 `rsum`・`upsum`・`downsum` の引数 [名前, f, Δ_1×…×Δ_m, ζ, Φ] から（[`applies`] のとき）
    pub fn of(x: &mut Expander, op: &str, args: &[Expr]) -> Result<Pieces, String> {
        let [name, f, partition, rest @ ..] = args else { return Err("内部エラー: 和の形".into()) };
        let kind = match op {
            "upsum" => Kind::Upper,
            "downsum" => Kind::Lower,
            _ => Kind::Tagged,
        };
        let parts = factors(partition);
        let nodes = parts.iter().map(|p| nodes_of(x, p)).collect::<Result<Vec<_>, _>>()?;
        let map = rest.get(1).map(|g| map_of(x, g, parts.len())).transpose()?;
        if kind != Kind::Tagged && map.is_some() {
            return Err("上の和・下の和は、図形を書かない（n 重の）和だけに使えます".into());
        }
        let none = Expr::Text(String::new());
        let tag = rest.first().filter(|_| kind == Kind::Tagged).unwrap_or(&none);
        let m = parts.len();
        // (ξ, η) と書けば分割ごと、ζ 1 つなら同じ選び方をどの分割にも
        let tags: Vec<Expr> = match tag {
            Expr::Tuple(v) if v.len() == m => v.clone(),
            Expr::Tuple(v) => return Err(format!("代表点が {} 個、分割が {m} つで、数が合いません（(ξ, η) のように、分割ごとに 1 つずつ書いてください）", v.len())),
            e => vec![e.clone(); m],
        };
        let shared = m > 1 && !matches!(tag, Expr::Tuple(_) | Expr::Text(_));
        let mut axes = Vec::new();
        for (d, ((p, n), t)) in parts.iter().zip(nodes).zip(&tags).enumerate() {
            let own = if shared { crate::expand::isolated(|| super::tags(x, t, &n)) } else { super::tags(x, t, &n) }.map_err(|e| if m > 1 { format!("{}つ目の分割: {e}", d + 1) } else { e })?;
            axes.push(axis(x, p, n, own, t, wanted(map.is_some(), m, d)));
        }
        let space = map.as_ref().and_then(|g| g.parts).unwrap_or(m);
        let f = target(x, f, space, map.is_some(), m)?;
        let out = Pieces { kind, name: if let Expr::Var(n) = name { n.clone() } else { String::new() }, f, map, axes, shared, written: args[1..].to_vec(), space };
        out.sort()?;
        Ok(out)
    }

    /// 分割の数 m
    pub fn dims(&self) -> usize {
        self.axes.len()
    }

    /// 種類（合わない組なら理由）
    pub fn sort(&self) -> Result<Sort, String> {
        let (m, n) = (self.dims(), self.space);
        match (self.map.is_some(), self.f.parts) {
            (false, None) => Ok(Sort::Volume),
            (false, Some(_)) => Err("n 重の和には、値が数の関数を使ってください（ベクトルの関数は、R(F,Δ,τ;γ) のように、図形を ; の後ろに書いたときに足せます）".into()),
            (true, None) => Ok(match m {
                1 => Sort::Curve,
                2 => Sort::Surface,
                _ => Sort::Body,
            }),
            (true, Some(p)) if p != n => Err(format!("ベクトルの関数の成分は {p} つですが、図形は {n} 次元の中にあります")),
            (true, Some(_)) if m == 1 => Ok(Sort::Work),
            (true, Some(_)) if n == m + 1 => Ok(if m == 2 { Sort::Flux } else { Sort::HyperFlux }),
            (true, Some(_)) => Err(format!("通り抜ける量の和は、1 つ次元の低い図形（3 次元の中の曲面など）だけです（この図形は、{n} 次元の中の {m} 次元の図形です）")),
        }
    }

    fn sorted(&self) -> Sort {
        self.sort().unwrap_or(Sort::Volume)
    }

    /// 画面に出す種類の名前
    pub fn label(&self) -> String {
        let m = self.dims();
        match (self.kind, self.sorted()) {
            (Kind::Upper, _) => format!("{m} 重の上の和"),
            (Kind::Lower, _) => format!("{m} 重の下の和"),
            (_, Sort::Volume) => format!("{m} 重のリーマン和（{}）", match m {
                2 => "二重積分".to_string(),
                3 => "三重積分".to_string(),
                m => format!("{m} 重積分"),
            }),
            (_, Sort::Curve) => "曲線の上のリーマン和（線積分）".into(),
            (_, Sort::Work) => "曲線に沿ったベクトル場のリーマン和（線積分）".into(),
            // 平面から平面への写像なら、小片は写した升に触れる平行四辺形で、大きさは |det J|×(元の升)
            (_, Sort::Surface) if self.space == 2 => "平面の写像で写した升のリーマン和（変数変換。升の大きさは |det J| 倍）".into(),
            (_, Sort::Surface) => "曲面の上のリーマン和（面積分）".into(),
            (_, Sort::Flux) => "曲面を通り抜けるベクトル場のリーマン和（面積分・流束）".into(),
            (_, Sort::Body) if self.space == m => format!("{m} 次元の写像で写した升のリーマン和（変数変換。升の大きさは |det J| 倍）"),
            (_, Sort::Body) => format!("{m} 次元の曲がった空間の上のリーマン和（曲空間積分）"),
            (_, Sort::HyperFlux) => format!("{m} 次元の図形を通り抜けるベクトル場のリーマン和（流束）"),
        }
    }

    /// 小片の数（分割ごとの区間の数の積。上限なし）
    pub fn count(&self) -> f64 {
        self.axes.iter().map(|a| a.nodes.count() as f64).product()
    }

    fn total(&self) -> Result<u128, String> {
        self.axes.iter().try_fold(1u128, |t, a| t.checked_mul(a.nodes.count() as u128)).ok_or_else(|| "小片の数が大きすぎます".to_string())
    }

    /// 一番広い幅（分割ごとの $|\Delta_d|$ の最大）
    pub fn mesh(&self) -> f64 {
        self.axes.iter().map(|a| a.nodes.mesh()).fold(0.0, f64::max)
    }

    /// 同じ関数・同じ図形・同じ選び方の、別の分割の組での和（RL6 の |Δ|→0・分割を細かくするとき）。書き並べた代表点なら `None`
    pub fn on(&self, nodes: &[Nodes]) -> Option<Pieces> {
        if nodes.len() != self.dims() {
            return None;
        }
        let axes = self.axes.iter().zip(nodes).map(|(a, n)| a.on(n)).collect::<Option<Vec<_>>>()?;
        Some(Pieces { axes, ..self.clone() })
    }

    /// 同じ関数・同じ分割の、割合 s の所を選んだ和
    pub fn with_share(&self, s: f64) -> Pieces {
        Pieces { kind: Kind::Tagged, shared: false, axes: self.axes.iter().map(|a| a.with_share(s)).collect(), ..self.clone() }
    }

    /// 計算の中の変数の名前（分割ごと。[`Pieces::density`] の式に出る）
    pub fn names(&self) -> Vec<String> {
        (0..self.dims()).map(var).collect()
    }

    /// 分割 d の点の、ふつうの文字
    pub fn wanted(&self, d: usize) -> &'static [&'static str] {
        wanted(self.map.is_some(), self.dims(), d)
    }

    /// 近づく先の積分で足す式 $f(\Phi)\cdot$（小片の大きさの割合）と、それが連続だと言うのに連続であればよい式（関数の値と接ベクトルの成分）
    pub fn density(&self, x: &mut Expander) -> Result<(Vec<Expr>, Expr), String> {
        let map = self.map_parts(x)?;
        let point = map.clone().unwrap_or_else(|| vars(self.dims()));
        let value = self.f.parts_at(x, &point)?;
        let Some(map) = map else {
            let [one] = value.as_slice() else { return Err("関数の値が数ではありません".into()) };
            return Ok((value.clone(), one.clone()));
        };
        let edges = self.tangents(&map)?;
        let body = measure_expr(self.f.parts.is_some(), &value, &edges);
        Ok((value.into_iter().chain(edges.into_iter().flatten()).collect(), body))
    }

    /// 代表点を、今の値に決めた和（分割を替えている間に読んだ、番号の式の代表点を残すため）
    pub fn fixed(self, x: &mut Expander) -> Option<Pieces> {
        let mut axes = Vec::new();
        for a in &self.axes {
            let tags = (1..=a.nodes.count()).map(|k| a.tag(x, k)).collect::<Result<Vec<Expr>, String>>().ok()?;
            axes.push(Sum { tags: Tags::Items(tags), ..a.clone() });
        }
        Some(Pieces { axes, ..self })
    }

    /// 任意の代表点を使うか
    pub fn arbitrary(&self) -> bool {
        self.kind == Kind::Tagged && self.axes.iter().any(Sum::arbitrary)
    }

    /// どの分割でも同じ、小区間の中の決まった割合なら、その割合
    pub fn share(&self) -> Option<f64> {
        let s = self.axes.first()?.share()?;
        self.axes.iter().all(|a| a.share() == Some(s)).then_some(s)
    }

    /// 分割の点（分割ごと）
    pub fn nodes(&self) -> Vec<Nodes> {
        self.axes.iter().map(|a| a.nodes.clone()).collect()
    }

    // ---- 式のままの項（厳密値・本来の形・任意の選び方の計算） ----

    /// Φ の成分の式（変数は [`var`]）
    fn map_parts(&self, x: &mut Expander) -> Result<Option<Vec<Expr>>, String> {
        let Some(g) = &self.map else { return Ok(None) };
        let v = g.parts_at(x, &vars(self.dims()))?;
        if v.len() != self.space {
            return Err("図形の成分を読めません（(x(t), y(t)) の形で書いてください）".into());
        }
        Ok(Some(v))
    }

    /// 接するベクトル $\Phi_{u_d}$ の成分の式 `[d][c]`
    fn tangents(&self, map: &[Expr]) -> Result<Vec<Vec<Expr>>, String> {
        (0..self.dims()).map(|d| map.iter().map(|c| crate::diff::diff(c, &var(d)).map_err(|e| format!("図形の微分を計算できません（{e}）"))).collect()).collect()
    }

    /// 小片 1 つの項の式: `at` は代表点、`lo`・`hi` は区間の端、`widths` は幅（どれも分割ごと）
    pub(super) fn term(&self, x: &mut Expander, at: &[Expr], lo: &[Expr], hi: &[Expr], widths: &[Expr]) -> Result<Expr, String> {
        use crate::diff::{mul, sub};
        let wide = widths.iter().cloned().reduce(mul).unwrap_or(num(1.0));
        let Some(map) = self.map_parts(x)? else { return Ok(mul(self.f.at(at), wide)) };
        let put = |e: &Expr, to: &[Expr]| e.substitute(&|n| (0..to.len()).find(|d| n == var(*d)).map(|d| to[d].clone()));
        let point: Vec<Expr> = map.iter().map(|c| put(c, at)).collect();
        let value = self.f.at(&point);
        let value: Vec<Expr> = if self.f.parts.is_some() { components(x.scalar(&value)?) } else { vec![value] };
        if self.dims() == 1 {
            let chord: Vec<Expr> = map.iter().map(|c| sub(put(c, hi), put(c, lo))).collect();
            return Ok(measure_expr(self.f.parts.is_some(), &value, &[chord]));
        }
        let edges: Vec<Vec<Expr>> = self.tangents(&map)?.iter().map(|t| t.iter().map(|c| put(c, at)).collect()).collect();
        Ok(mul(measure_expr(self.f.parts.is_some(), &value, &edges), wide))
    }

    /// 番号 `ks` の小片の項の式
    fn term_of(&self, x: &mut Expander, ks: &[usize]) -> Result<Expr, String> {
        let at = self.axes.iter().zip(ks).map(|(a, &k)| a.tag(x, k)).collect::<Result<Vec<_>, _>>()?;
        let side = |s: usize| -> Vec<Expr> { self.axes.iter().zip(ks).map(|(a, &k)| a.nodes.expr(k - s)).collect() };
        let widths: Vec<Expr> = self.axes.iter().zip(ks).map(|(a, &k)| a.nodes.width(k)).collect();
        self.term(x, &at, &side(1), &side(0), &widths)
    }

    /// 項の式の全部（小片の番号の、後ろの分割が速く動く順）
    pub fn terms(&self, x: &mut Expander) -> Result<Vec<Expr>, String> {
        let total = self.total()?;
        (0..total).map(|c| self.term_of(x, &self.split(c))).collect()
    }

    /// 通し番号 → 分割ごとの番号（1 から）
    fn split(&self, mut c: u128) -> Vec<usize> {
        let mut ks = vec![1; self.dims()];
        for (k, a) in ks.iter_mut().zip(&self.axes).rev() {
            let n = a.nodes.count() as u128;
            *k = (c % n) as usize + 1;
            c /= n;
        }
        ks
    }

    // ---- 数の計算 ----

    /// 数の計算の道具
    pub(super) fn kernel(&self, x: &mut Expander) -> Result<Kernel, String> {
        let m = self.dims();
        let map = self.map_parts(x)?;
        let point = map.clone().unwrap_or_else(|| vars(m));
        let f = crate::expand::isolated(|| {
            let v = self.f.parts_at(x, &point).ok()?;
            if v.len() != self.f.parts.unwrap_or(1) {
                return None;
            }
            compile(x, &v, m).ok()
        });
        let (place, tangent) = match &map {
            None => (Vec::new(), Vec::new()),
            Some(g) => {
                let t = self.tangents(g)?;
                (compile(x, g, m)?, t.iter().map(|v| compile(x, v, m)).collect::<Result<Vec<_>, _>>()?)
            }
        };
        let tags = self.axes.iter().map(|a| vec![f64::NAN; if a.nodes.count() <= TAGS { a.nodes.count() } else { 0 }]).collect();
        Ok(Kernel { f, place, tangent, tags })
    }

    /// k 番目の小区間の代表点（分割 d）
    fn tag_number(&self, x: &mut Expander, kernel: &mut Kernel, d: usize, k: usize) -> Result<f64, String> {
        let kept = kernel.tags[d].get(k - 1).copied().unwrap_or(f64::NAN);
        if !kept.is_nan() {
            return Ok(kept);
        }
        let a = &self.axes[d];
        let v = match &a.tags {
            Tags::Share(s) if *s == 0.0 => a.nodes.at(k - 1),
            Tags::Share(s) if *s == 1.0 => a.nodes.at(k),
            Tags::Share(s) => a.nodes.at(k - 1) + (a.nodes.at(k) - a.nodes.at(k - 1)) * s,
            _ => {
                let t = a.tag(x, k)?;
                number(x, &t)?
            }
        };
        if let Some(slot) = kernel.tags[d].get_mut(k - 1) {
            *slot = v;
        }
        Ok(v)
    }

    /// 小片の並び（`ks[i]` は分割ごとの番号）の、値・点・辺。`step` は、隣をまとめて描くときの区間の数（分割ごと。ふつうは 1）
    pub(super) fn block(&self, x: &mut Expander, kernel: &mut Kernel, ks: &[Vec<usize>], step: &[usize]) -> Result<Block, String> {
        let (m, n) = (self.dims(), ks.len());
        let mut at = vec![vec![0.0; n]; m];
        let mut span = vec![vec![[0.0; 2]; n]; m];
        for (i, k) in ks.iter().enumerate() {
            for d in 0..m {
                let nodes = &self.axes[d].nodes;
                let end = (k[d] + step[d] - 1).min(nodes.count());
                span[d][i] = [nodes.at(k[d] - 1), nodes.at(end)];
                // まとめた小片は、真ん中の小片の代表点で
                at[d][i] = self.tag_number(x, kernel, d, k[d] + (end - k[d]) / 2)?;
            }
        }
        let run = |p: &[Program], at: &[Vec<f64>]| -> Vec<Vec<f64>> {
            let cols: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
            p.iter()
                .map(|p| {
                    let mut out = vec![0.0; n];
                    p.eval_batch_real(&cols, &mut out);
                    out
                })
                .collect()
        };
        let value = match &kernel.f {
            Some(f) => run(f, &at),
            // 𝟏_ℚ のように、点の由来が要る関数は 1 つずつ
            None => {
                let mut out = vec![vec![0.0; n]; self.f.parts.unwrap_or(1)];
                let map = self.map_parts(x)?;
                for (i, k) in ks.iter().enumerate() {
                    let tags = (0..m).map(|d| self.axes[d].tag(x, k[d] + (step[d].min(self.axes[d].nodes.count() + 1 - k[d]) - 1) / 2)).collect::<Result<Vec<_>, _>>()?;
                    let point = match &map {
                        Some(g) => g.iter().map(|c| c.substitute(&|v| (0..m).find(|d| v == var(*d)).map(|d| tags[d].clone()))).collect(),
                        None => tags,
                    };
                    for (c, e) in self.f.parts_at(x, &point)?.iter().enumerate().take(out.len()) {
                        out[c][i] = number(x, e)?;
                    }
                }
                out
            }
        };
        let point = if self.map.is_some() { run(&kernel.place, &at) } else { at.clone() };
        let mut start = Vec::new();
        let edge: Vec<Vec<Vec<f64>>> = match (&self.map, m) {
            (None, _) => Vec::new(),
            (_, 1) => {
                let [from, to] = [0, 1].map(|s| run(&kernel.place, &[span[0].iter().map(|v| v[s]).collect::<Vec<_>>()]));
                let chords = (0..self.space).map(|c| (0..n).map(|i| to[c][i] - from[c][i]).collect()).collect();
                start = from;
                vec![chords]
            }
            _ => (0..m).map(|d| run(&kernel.tangent[d], &at).into_iter().map(|v| (0..n).map(|i| v[i] * (span[d][i][1] - span[d][i][0])).collect()).collect()).collect(),
        };
        Ok(Block { value, point, edge, at, span, start })
    }

    /// 値の式（ふつうは数。任意の選び方の計算の間は、項を足した式）
    pub fn value(&self, x: &mut Expander) -> Result<Expr, String> {
        if self.kind != Kind::Tagged {
            let e = self.extremes(x)?;
            return Ok(e.told(self.kind));
        }
        let mut moving = false;
        for a in &self.axes {
            let mut names = Vec::new();
            a.tag(x, 1)?.collect_vars(&mut names);
            moving |= names.iter().any(|v| v.starts_with('?'));
        }
        if moving {
            if self.shared {
                return Err("1 つの代表点の名前を 2 つ以上の分割に使う和の上限・下限は、U(f, Δ_1×Δ_2)・L(f, Δ_1×Δ_2) で書いてください".into());
            }
            let terms = self.terms(x)?.iter().map(|t| x.scalar(t)).collect::<Result<Vec<_>, _>>()?;
            return Ok(balanced(&terms));
        }
        let total = self.total()?;
        let key = crate::timing::digest(&[&"riemann.pieces", self, x.params, &crate::expand::current_defs(), &super::super::settings()]);
        let (mut done, mut sum) = match resume::<(u128, accurate::Sum)>(&key) {
            Resumed::Done(v) => v,
            Resumed::Paused(v) => {
                partial(v.0, total);
                let out = v.1.value();
                save(&key, v, false);
                return Ok(num(out));
            }
            Resumed::Continue(v) => v.unwrap_or_default(),
        };
        let mut kernel = self.kernel(x)?;
        let chunk = if kernel.f.is_some() { CHUNK } else { 16 };
        let step = vec![1; self.dims()];
        let job = crate::timing::job();
        while done < total {
            let n = (total - done).min(chunk as u128) as usize;
            let ks: Vec<Vec<usize>> = (0..n).map(|i| self.split(done + i as u128)).collect();
            let b = self.block(x, &mut kernel, &ks, &step)?;
            for i in 0..n {
                let t = b.term(i);
                if t.is_nan() {
                    return Err(self.missing(&b, i));
                }
                sum.add(t);
            }
            done += n as u128;
            if done < total && job.out_of_time() {
                partial(done, total);
                let v = sum.value();
                save(&key, (done, sum), false);
                return Ok(num(v));
            }
        }
        let v = sum.value();
        save(&key, (done, sum), true);
        Ok(num(v))
    }

    /// 関数の値を、まとめて計算できるか（𝟏_ℚ のように点の由来が要る関数は 1 つずつ）
    pub fn quick(&self, x: &mut Expander) -> bool {
        self.kernel(x).is_ok_and(|k| k.f.is_some())
    }

    /// 時間で区切らずに足した値（小片の少ないとき。小さなグラフ・読み取りの確かめ）
    pub(super) fn whole(&self, x: &mut Expander) -> Option<f64> {
        let total = self.total().ok()?;
        let mut kernel = self.kernel(x).ok()?;
        let step = vec![1; self.dims()];
        let mut sum = accurate::Sum::default();
        let mut done = 0;
        while done < total {
            let n = (total - done).min(CHUNK as u128);
            let ks: Vec<Vec<usize>> = (0..n).map(|i| self.split(done + i)).collect();
            let b = self.block(x, &mut kernel, &ks, &step).ok()?;
            (0..n as usize).for_each(|i| sum.add(b.term(i)));
            done += n;
        }
        Some(sum.value())
    }

    /// 値の無い小片の誤り
    fn missing(&self, b: &Block, i: usize) -> String {
        let at = |v: &[Vec<f64>]| {
            let t: Vec<String> = v.iter().map(|c| short(c[i])).collect();
            if t.len() == 1 { t[0].clone() } else { format!("({})", t.join(", ")) }
        };
        if b.point.iter().chain(b.edge.iter().flatten()).any(|c| c[i].is_nan()) {
            return format!("代表点 {} で、図形の点か、接する小片が決まりません", at(&b.at));
        }
        format!("代表点 {} で、関数の値がありません", at(&b.point))
    }

    /// 小片ごとの上限・下限に、大きさを掛けて足したもの（時間で区切って続きから）。$n$ 重では上の和と下の和、
    /// 図形の上の和では、小片ごとに好きな代表点を選んだときの範囲
    pub fn extremes(&self, x: &mut Expander) -> Result<Extremes, String> {
        let total = self.total()?;
        let key = crate::timing::digest(&[&"riemann.pieces.extremes", &self.f, &self.map, &self.nodes(), x.params, &crate::expand::current_defs()]);
        let (mut r, paused) = match resume::<Running>(&key) {
            Resumed::Done(r) => (r, false),
            Resumed::Paused(r) => (r, true),
            Resumed::Continue(r) => (r.unwrap_or_else(Running::start), false),
        };
        let m = self.dims();
        // 大きさまで含めた項を動かす（恒等なら幅は定数なので、関数だけ）
        let unit = vec![num(1.0); m];
        let body = match (&self.map, m) {
            (None, _) => self.f.at(&vars(m)),
            (_, 1) => num(0.0),
            _ => self.term(x, &vars(m), &unit, &unit, &unit)?,
        };
        let job = crate::timing::job();
        while (r.done as u128) < total && !paused {
            let ks = self.split(r.done as u128);
            let spans: Vec<(String, Expr, Expr)> = self.axes.iter().zip(&ks).enumerate().map(|(d, (a, &k))| (var(d), a.nodes.expr(k - 1), a.nodes.expr(k))).collect();
            let body = if self.map.is_some() && m == 1 { self.term(x, &vars(1), &[spans[0].1.clone()], &[spans[0].2.clone()], &unit)? } else { body.clone() };
            let c = reach_box(x, &body, &spans).map_err(|e| {
                let at: Vec<String> = self.axes.iter().zip(&ks).map(|(a, &k)| format!("[{}, {}]", short(a.nodes.at(k - 1)), short(a.nodes.at(k)))).collect();
                format!("小片 {}: {e}", at.join("×"))
            })?;
            let w = if self.map.is_some() && m == 1 { 1.0 } else { self.axes.iter().zip(&ks).map(|(a, &k)| a.nodes.at(k) - a.nodes.at(k - 1)).product() };
            r.add(&c, w);
            if r.done as u128 % 16 == 0 && job.out_of_time() {
                break;
            }
        }
        let done = r.done as u128 == total;
        if !done {
            partial(r.done as u128, total);
        }
        let out = r.finished();
        save(&key, r, done);
        Ok(out)
    }

    /// 任意の代表点で動く値の範囲と、ちょうどその範囲か（偽なら「この外へは出ない」だけ。
    /// $(\xi_i,\eta_j)$ と書くと、$\xi_i$ はどの $j$ でも同じ点なので、小片ごとに好きには選べない）
    pub fn range(&self, x: &mut Expander) -> Result<(Reach, bool), String> {
        let full = self.dims() == 1 || self.shared;
        if !full && self.total()? <= 64 {
            let e = balanced(&self.named_terms(x)?);
            if let Some(r) = super::super::choice::reach(x, &e, &[])? {
                return Ok((r, true));
            }
        }
        let e = self.extremes(x)?;
        Ok((Reach { lo: e.lower, hi: e.upper, lo_in: e.lower_in, hi_in: e.upper_in, proven: e.proven, spans: Vec::new() }, full))
    }

    /// 任意の代表点を、行の名前のまま書いた項
    fn named_terms(&self, x: &mut Expander) -> Result<Vec<Expr>, String> {
        let total = self.total()?;
        let mut out = Vec::new();
        for c in 0..total {
            let ks = self.split(c);
            let mut at = Vec::new();
            for (a, &k) in self.axes.iter().zip(&ks) {
                at.push(match (&a.tags, a.named_terms(x).is_some()) {
                    (Tags::Chosen(c), true) => Expr::Index { name: c.name().into(), index: Box::new(num(k as f64)) },
                    _ => a.tag(x, k)?,
                });
            }
            let side = |s: usize| -> Vec<Expr> { self.axes.iter().zip(&ks).map(|(a, &k)| a.nodes.expr(k - s)).collect() };
            let widths: Vec<Expr> = self.axes.iter().zip(&ks).map(|(a, &k)| a.nodes.width(k)).collect();
            out.push(self.term(x, &at, &side(1), &side(0), &widths)?);
        }
        Ok(out)
    }

    /// 代表点が入っていない初めの小区間（分割の番号・小区間の番号・代表点）
    pub fn outside(&self, x: &mut Expander) -> Option<(usize, usize, f64)> {
        (0..self.dims()).find_map(|d| self.axes[d].outside(x).map(|(k, v)| (d, k, v)))
    }

    /// 近づく先の積分の値。箱を等分してガウスの求積で足し、箱を半分にした値と合ったときだけ（合わない・次元が高いなら `None`）
    pub fn integral(&self, x: &mut Expander) -> Option<f64> {
        let m = self.dims();
        if m > 5 {
            return None;
        }
        let key = crate::timing::digest(&[&"riemann.pieces.integral", &self.f, &self.map, &self.axes.iter().map(|a| a.nodes.ends()).collect::<Vec<_>>(), x.params, &crate::expand::current_defs()]);
        if let Resumed::Done(v) = resume::<Option<f64>>(&key) {
            save(&key, v, true);
            return v;
        }
        let out = crate::expand::isolated(|| {
            let kernel = self.kernel(x).ok()?;
            let grid = [64, 16, 4, 2, 1][m - 1];
            let (a, b) = (self.gauss(&kernel, grid)?, self.gauss(&kernel, 2 * grid)?);
            (b.is_finite() && (a - b).abs() <= 1e-9 * b.abs().max(1e-3)).then_some(b)
        });
        save(&key, out, true);
        out
    }

    /// 箱を分割ごとに `grid` 等分した、6 点ずつのガウスの求積
    fn gauss(&self, kernel: &Kernel, grid: usize) -> Option<f64> {
        const X: [f64; 3] = [0.238_619_186_083_196_9, 0.661_209_386_466_264_5, 0.932_469_514_203_152];
        const W: [f64; 3] = [0.467_913_934_572_691, 0.360_761_573_048_138_6, 0.171_324_492_379_170_35];
        let f = kernel.f.as_ref()?;
        let m = self.dims();
        let axis: Vec<Vec<(f64, f64)>> = self
            .axes
            .iter()
            .map(|a| {
                let (p, q) = a.nodes.ends();
                let h = (q - p) / grid as f64;
                (0..grid).flat_map(|j| (0..6).map(move |i| (p + h * (j as f64 + 0.5 + 0.5 * if i < 3 { X[i] } else { -X[i - 3] }), 0.5 * h * W[i % 3]))).collect()
            })
            .collect();
        let n = 6 * grid;
        let total = n.pow(m as u32);
        let mut sum = accurate::Sum::default();
        let mut c = 0;
        while c < total {
            let size = (total - c).min(CHUNK);
            let mut at = vec![vec![0.0; size]; m];
            let mut weight = vec![1.0; size];
            for i in 0..size {
                let mut r = c + i;
                for d in 0..m {
                    let (p, w) = axis[d][r % n];
                    r /= n;
                    at[d][i] = p;
                    weight[i] *= w;
                }
            }
            let cols: Vec<&[f64]> = at.iter().map(Vec::as_slice).collect();
            let run = |p: &Program| {
                let mut out = vec![0.0; size];
                p.eval_batch_real(&cols, &mut out);
                out
            };
            let b = Block { value: f.iter().map(run).collect(), point: Vec::new(), edge: kernel.tangent.iter().map(|t| t.iter().map(run).collect()).collect(), at: Vec::new(), span: Vec::new(), start: Vec::new() };
            for (i, w) in weight.iter().enumerate() {
                sum.add(b.term(i) * w);
            }
            c += size;
        }
        Some(sum.value()).filter(|v| v.is_finite())
    }
}

/// 図形 Φ
fn map_of(x: &mut Expander, e: &Expr, m: usize) -> Result<Fun, String> {
    let g = Fun::of(x, e, m, letters_of(m), "図形", |n| format!("図形は {n} 変数ですが、分割は {m} つです"))?;
    match g.parts {
        Some(n) if n >= m => Ok(g),
        Some(n) => Err(format!("図形の成分は {n} つですが、分割は {m} つです（成分の数は、分割の数以上にしてください）")),
        None => Err(format!("; の後ろの図形は、{} のような組にしてください", if m == 1 { "γ(t)=(cos t, sin t)" } else { "S(u,v)=(u, v, u v)" })),
    }
}

/// 足す関数 f（`space` 次元の点の関数）
fn target(x: &mut Expander, e: &Expr, space: usize, mapped: bool, m: usize) -> Result<Fun, String> {
    const NAMES: &[&str] = &["x", "y", "z", "w"];
    let count = |n: usize| {
        if mapped { format!("関数は {n} 変数ですが、図形の成分は {space} つです") } else { format!("関数は {n} 変数ですが、分割は {m} つです") }
    };
    let f = Fun::of(x, e, space, &[&NAMES[..space.min(4)]], "関数", count)?;
    if space > 4 && f.name.is_none() && f.letters.iter().any(|l| f.body.uses_var(l)) && f.letters.len() < space {
        return Err(format!("{space} 変数の関数は、f(x_1, …) のように名前を付けた行で決めてください"));
    }
    Ok(f)
}

fn compile(x: &mut Expander, list: &[Expr], m: usize) -> Result<Vec<Program>, String> {
    let names: Vec<String> = (0..m).map(var).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    list.iter()
        .map(|e| {
            let p = Program::compile_with(e, &names, x.params)?;
            crate::expand::note_params(p.used_params());
            Ok(p)
        })
        .collect()
}

/// 途中までの和の知らせ
fn partial(k: u128, n: u128) {
    note_unfinished(&format!("小片 {k} 個目まで"));
    add_note(&format!("途中の値（小片 {n} 個のうち {k} 個まで）"));
}

// ---------------------------------------------------------------------------
// 小片の大きさ
// ---------------------------------------------------------------------------

/// 数の計算の道具: 代表点での関数の値（𝟏_ℚ のように点の由来が要るものは `None`）・図形の点・接するベクトル
pub(super) struct Kernel {
    f: Option<Vec<Program>>,
    place: Vec<Program>,
    tangent: Vec<Vec<Program>>,
    /// 代表点の控え（分割ごと）
    tags: Vec<Vec<f64>>,
}

/// まとめて計算した小片
pub(super) struct Block {
    /// 関数の値 `[成分][i]`
    pub value: Vec<Vec<f64>>,
    /// 代表点の、図形の上の点 `[成分][i]`
    pub point: Vec<Vec<f64>>,
    /// 辺のベクトル `[分割][成分][i]`（恒等なら空）
    pub edge: Vec<Vec<Vec<f64>>>,
    /// 代表点（分割の座標）`[分割][i]`
    pub at: Vec<Vec<f64>>,
    /// 小区間 `[分割][i]`
    pub span: Vec<Vec<[f64; 2]>>,
    /// 弦の始まりの点 `[成分][i]`（線のときだけ）
    pub start: Vec<Vec<f64>>,
}

impl Block {
    /// i 番目の小片の辺
    pub fn edges(&self, i: usize) -> Vec<Vec<f64>> {
        self.edge.iter().map(|e| e.iter().map(|c| c[i]).collect()).collect()
    }

    /// i 番目の小片の大きさ
    pub fn size(&self, i: usize) -> f64 {
        let wide: f64 = self.span.iter().map(|s| s[i][1] - s[i][0]).product();
        if self.edge.is_empty() { wide } else { measure(&self.edges(i)) }
    }

    /// 足す項: 値 × 大きさ、ベクトルなら F と辺の内積か行列式
    pub fn term(&self, i: usize) -> f64 {
        if self.edge.is_empty() {
            return if self.span.is_empty() { self.value[0][i] } else { self.value[0][i] * self.size(i) };
        }
        let e = self.edges(i);
        match self.value.len() {
            1 => self.value[0][i] * measure(&e),
            _ => {
                let f: Vec<f64> = self.value.iter().map(|c| c[i]).collect();
                through(&f, &e)
            }
        }
    }
}

/// $m$ 本の辺で張った平行多面体の大きさ $\sqrt{\det(e_a\cdot e_b)}$
pub(super) fn measure(e: &[Vec<f64>]) -> f64 {
    match e {
        [] => 1.0,
        [a] => accurate::norm(a),
        [a, b] if a.len() == 3 => accurate::norm(&cross(a, b)),
        e if e.len() == e[0].len() => det(e.to_vec()).abs(),
        e => det(e.iter().map(|a| e.iter().map(|b| accurate::dot(a, b)).collect()).collect()).max(0.0).sqrt(),
    }
}

/// ベクトル `f` が辺に沿って進む量 $F\cdot e_1$ か、辺で張った面を通り抜ける量 $\det(F,e_1,\dots,e_m)$
pub(super) fn through(f: &[f64], e: &[Vec<f64>]) -> f64 {
    match e {
        [a] => accurate::dot(f, a),
        [a, b] if f.len() == 3 => accurate::dot(f, &cross(a, b)),
        e => det(std::iter::once(f.to_vec()).chain(e.iter().cloned()).collect()),
    }
}

pub(super) fn cross(a: &[f64], b: &[f64]) -> Vec<f64> {
    vec![a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 行列式（枢軸を選ぶ消去）
fn det(mut a: Vec<Vec<f64>>) -> f64 {
    let n = a.len();
    let mut out = 1.0;
    for i in 0..n {
        let Some(p) = (i..n).max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs())) else { return out };
        if a[p][i] == 0.0 {
            return 0.0;
        }
        if p != i {
            a.swap(p, i);
            out = -out;
        }
        out *= a[i][i];
        for r in i + 1..n {
            let k = a[r][i] / a[i][i];
            for c in i..n {
                let v = a[i][c];
                a[r][c] -= k * v;
            }
        }
    }
    out
}

/// [`Block::term`] と同じ量の式（`value` は関数の値の成分）
fn measure_expr(vector: bool, value: &[Expr], e: &[Vec<Expr>]) -> Expr {
    use crate::diff::{add, mul, pow, sub};
    let total = |v: Vec<Expr>| v.into_iter().reduce(add).unwrap_or(num(0.0));
    let dot = |a: &[Expr], b: &[Expr]| total(a.iter().zip(b).map(|(p, q)| mul(p.clone(), q.clone())).collect());
    let square = |a: &[Expr]| total(a.iter().map(|p| pow(p.clone(), num(2.0))).collect());
    let root = |e: Expr| Expr::Call(Func::Sqrt, vec![e]);
    let turn = |a: &[Expr], b: &[Expr]| -> Vec<Expr> { [(1, 2), (2, 0), (0, 1)].iter().map(|&(i, j)| sub(mul(a[i].clone(), b[j].clone()), mul(a[j].clone(), b[i].clone()))).collect() };
    if vector {
        return match e {
            [a] => dot(value, a),
            [a, b] if value.len() == 3 => dot(value, &turn(a, b)),
            e => det_expr(&std::iter::once(value.to_vec()).chain(e.iter().cloned()).collect::<Vec<_>>()),
        };
    }
    let size = match e {
        [a] => root(square(a)),
        [a, b] if a.len() == 3 => root(square(&turn(a, b))),
        e if e.len() == e[0].len() => Expr::Call(Func::Abs, vec![det_expr(e)]),
        e => root(det_expr(&e.iter().map(|a| e.iter().map(|b| dot(a, b)).collect()).collect::<Vec<_>>())),
    };
    mul(value[0].clone(), size)
}

/// 行列式の式（1 行目で開く）
fn det_expr(a: &[Vec<Expr>]) -> Expr {
    use crate::diff::{add, mul, sub};
    if let [one] = a {
        return one[0].clone();
    }
    let mut out = num(0.0);
    for (j, p) in a[0].iter().enumerate() {
        let rest: Vec<Vec<Expr>> = a[1..].iter().map(|r| r.iter().enumerate().filter(|(c, _)| *c != j).map(|(_, e)| e.clone()).collect()).collect();
        let t = mul(p.clone(), det_expr(&rest));
        out = if j % 2 == 0 { add(out, t) } else { sub(out, t) };
    }
    out
}

/// まとめて描くときの、分割ごとの区間の数（描く小片が [`KEPT`] 個ほどに収まるように。小片の数の上限ではない）
pub(super) fn steps(counts: &[usize], most: usize) -> Vec<usize> {
    let mut step = vec![1; counts.len()];
    loop {
        let shown: Vec<usize> = counts.iter().zip(&step).map(|(n, s)| n.div_ceil(*s)).collect();
        if shown.iter().map(|n| *n as f64).product::<f64>() <= most as f64 {
            return step;
        }
        let d = (0..counts.len()).max_by_key(|&d| shown[d]).unwrap_or(0);
        step[d] = if shown[d] > 2 * most { counts[d].div_ceil(most) } else { step[d] + 1 };
    }
}

/// 描く小片の数の目安
pub(super) const DRAWN: usize = KEPT;
