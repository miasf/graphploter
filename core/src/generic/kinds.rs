//! 引数の種類の表（文書 29）。種類を足すときは、[`KINDS`] に 1 項目を足す: 本体でどう使われていればこの種類か・何を渡せるか・
//! どう具体化するか。呼び出しを探す所・束縛の付け替え・名前付けは、種類を知らずに動く

use super::body::{written, Scan};
use super::{forms, World, MARK};
use crate::parser::Tok;

/// 引数の種類
pub(crate) struct Kind {
    /// 説明と誤りの文での呼び名
    pub label: &'static str,
    /// 使い方の例で渡すもの
    pub example: &'static str,
    /// 本体で、この文字がこの種類として使われているか（数としても読めてよい）
    pub(super) used: fn(&Scan, &str) -> bool,
    /// 使われ方だけで、この種類と決まるか（渡していなくても、数の関数として描かない）
    pub(super) sure: fn(&Scan, &str) -> bool,
    /// `sure` の所は、ほかの種類では読めない（数や関数を渡したら誤り）
    pub(super) strict: bool,
    /// 渡した文を、この種類で受ける（受けないなら None。次の種類か、数として見る）
    pub(super) take: fn(&mut World, &str, &[String]) -> Result<Option<Taken>, String>,
}

/// 点の種類の呼び名（点を元に書く集合が、表から引く）
pub(super) const POINT: &str = "点";
/// 番号の式で引く引数の種類の名前
pub(super) const SEQUENCE: &str = "数列";

/// 微分形式の種類の呼び名
pub(super) const FORM: &str = "形式";

/// 渡したものの具体化
#[derive(Debug, Clone, Default)]
pub(super) struct Taken {
    /// 本体の文字に替わる文（名前 1 つか、括弧で囲ったまとまり）
    pub text: String,
    /// 隠れた名前に入る字（同じものを渡した呼び出しは、同じ定義を使う）
    pub key: String,
    /// 引数として残す数（点の成分）。空なら `text` を入れる
    pub numbers: Vec<String>,
    /// 番号つき `a_1`・`a_(k)` で使う名前か（1 つの字句の `a1` も、この名前の番号に）
    pub indexed: bool,
    /// 文の中の名前と、そのうち呼び出した所だけの文字（具体化した定義の引数に足す）
    pub names: Vec<String>,
    pub locals: Vec<String>,
}

impl Taken {
    /// 文をそのまま入れる
    pub(super) fn text(world: &World, text: String, locals: &[String]) -> Taken {
        let scan = Scan::new(&text);
        let bound = scan.as_ref().map(|s| world.bound(s)).unwrap_or_default();
        let names: Vec<String> = scan.as_ref().map_or(Vec::new(), Scan::names).into_iter().filter(|n| !bound.contains(n)).collect();
        let mut own = scan.as_ref().map_or(Vec::new(), |s| world.local_letters(s));
        own.extend(locals.iter().filter(|l| names.contains(l) && !own.contains(l)).cloned().collect::<Vec<_>>());
        Taken { key: key(&text), text, numbers: Vec::new(), indexed: false, names, locals: own }
    }

    /// 数の式を、括弧で囲って入れる
    pub(super) fn inline(world: &World, text: &str, locals: &[String]) -> Taken {
        Taken::text(world, format!("({text})"), locals)
    }
}

/// 種類の表（上から順に、受けたものに決まる）
pub(super) const KINDS: &[Kind] = &[
    // 代数（文書 32 の BA2）: 演算の添字 x∨_(K)y と、K⊨φ
    Kind { label: "代数", example: "K", used: algebraic, sure: algebraic, strict: true, take: algebra },
    // 行列（文書 35 の DT1）: 番号が 2 つの成分 M_(1,2)・小行列
    Kind { label: "行列", example: "A", used: gridded, sure: gridded, strict: true, take: grid },
    // 微分形式の演算（文書 39 の WF2）: d A・ι_X A・F^* A・∫_C A
    Kind { label: FORM, example: "x dy", used: forms::formed, sure: forms::surely_formed, strict: false, take: forms::form },
    Kind { label: "ベクトル場", example: "(−y, x)", used: forms::inserted, sure: forms::inserted, strict: false, take: forms::field },
    Kind { label: "写像", example: "F", used: forms::pulled, sure: never, strict: false, take: forms::map },
    Kind { label: "関数", example: "g", used: called, sure: surely_called, strict: false, take: function },
    Kind { label: "関係", example: "≤", used: between, sure: never, strict: false, take: relation },
    Kind { label: SEQUENCE, example: "a", used: indexed, sure: surely_indexed, strict: true, take: sequence },
    Kind { label: SEQUENCE, example: "a", used: surely_indexed, sure: never, strict: false, take: coordinates },
    Kind { label: "集合", example: "[0, 1]", used: set_place, sure: set_place, strict: true, take: set },
    Kind { label: POINT, example: "(1, 2)", used: pointed, sure: surely_pointed, strict: true, take: point },
    Kind { label: "集合", example: "[0, 1]", used: either, sure: never, strict: false, take: set },
    Kind { label: "集合", example: "[0, 1]", used: counted, sure: never, strict: false, take: set_or_number },
];

fn algebraic(body: &Scan, k: &str) -> bool {
    body.uses(k).any(|j| {
        body.tok(j + 1) == Some(&Tok::Sym('⊨'))
            || j > 1 && body.tok(j - 1) == Some(&Tok::LParen) && body.tok(j - 2) == Some(&Tok::Sub) && (j == 2 || body.tok(j - 3).is_some_and(crate::algebra::takes_index))
    })
}

fn algebra(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let name = arg.trim().trim_matches(['{', '}']);
    Ok(crate::algebra::is_name(&crate::views::unwritten(name)).then(|| Taken::text(world, arg.trim().into(), locals)))
}

/// 番号が 2 つの成分か、小行列 `@minor(M,1,j)` に使われているか
fn gridded(body: &Scan, m: &str) -> bool {
    body.uses(m).any(|k| crate::textbook::entries::paired(body, k) || k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && matches!(body.tok(k - 2), Some(Tok::Op(o)) if o == "minor"))
}

/// 行列の名前はそのまま、行列の式 `AB`・`⟦1,2;3,4⟧`・`A^(T)` は隠れた定義に
fn grid(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg).filter(|s| world.is_matrix(s, locals)) else { return Ok(None) };
    let mut own = Taken::text(world, arg.trim().into(), locals);
    // 転置 A^(T) の T は文字でない
    own.locals.retain(|l| l != "T");
    own.names.retain(|l| l != "T");
    if scan.len_tokens() == 1 {
        return Ok(Some(own));
    }
    if !own.locals.is_empty() {
        return Err(format!("行列の式 {} の {} は、この場所だけの文字です。行列を先に決めてください", arg.trim(), own.locals.join(", ")));
    }
    let text = world.hide_matrix(format!("{}{MARK}", own.key), arg.trim());
    let mut out = Taken::text(world, text, locals);
    out.names.extend(own.names);
    Ok(Some(out))
}

impl Kind {
    /// 関数・数列の種類なら、式を渡したときの文字（文の定義に渡した `x^2`・`1/n`。1 つ目がおすすめの文字）
    pub(super) fn letters(&self) -> &'static [&'static str] {
        match self.label {
            "関数" => &["x", "t"],
            "数列" => &["n", "k", "m", "i", "j"],
            _ => &[],
        }
    }
}

fn never(_: &Scan, _: &str) -> bool {
    false
}

/// 隠れた名前に入れる字: 英字だけの短い文はそのまま、ほかは文のハッシュを英字で
fn key(text: &str) -> String {
    let bare = text.trim().trim_matches(['{', '}']);
    if !bare.is_empty() && bare.chars().all(char::is_alphabetic) {
        return bare.to_string();
    }
    hashed(text)
}

fn hashed(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes().filter(|b| !b.is_ascii_whitespace()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    let mut out = String::from("h");
    for _ in 0..13 {
        out.push(char::from(b'a' + (h % 26) as u8));
        h /= 26;
    }
    out
}

// ---------------------------------------------------------------------------
// 関数
// ---------------------------------------------------------------------------

/// 文字が呼び出し `f(…)`・`f'`・`f∘g`・`f^(-1)`・命令の引数（`@taylor(f,…)`）に使われているか
fn called(body: &Scan, f: &str) -> bool {
    body.uses(f).any(|k| matches!(body.tok(k + 1), Some(Tok::LParen)) || operated(body, k) || differentiated(body, k))
}

/// 偏微分の命令 `@diff(x) P` の相手か（K(P,Q)(x,y)=∂Q/∂x−∂P/∂y。数の式も渡せるので、これだけでは関数と決まらない）
fn differentiated(body: &Scan, k: usize) -> bool {
    k > 0 && body.tok(k - 1) == Some(&Tok::RParen) && (0..k - 1).any(|j| matches!(body.tok(j), Some(Tok::Op(o)) if o == "diff") && body.close(j + 1) == Some(k - 1))
}

/// 積には読めない使われ方か
fn operated(body: &Scan, k: usize) -> bool {
    matches!(body.tok(k + 1), Some(Tok::Prime | Tok::Compose))
        || k > 0 && body.tok(k - 1) == Some(&Tok::Compose)
        || k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && matches!(body.tok(k - 2), Some(Tok::Op(o)) if matches!(o.as_str(), "taylor" | "fourier"))
}

/// 関数と決まる使われ方: 積に読めないもの・入れ子の呼び出し `f(f(x))`・集める文字を渡す `⦃p∣d(p,c)<r⦄`・関数によく使う文字
pub(super) fn surely_called(body: &Scan, f: &str) -> bool {
    let usual = matches!(f, "f" | "g" | "h" | "F" | "G" | "H" | "phi" | "varphi" | "psi" | "Phi" | "Psi");
    body.uses(f).any(|k| {
        operated(body, k)
            || body.tok(k + 1) == Some(&Tok::LParen) && body.close(k + 1).is_some_and(|end| {
                let args = body.arguments(k + 1, end);
                args.len() > 1 && args.iter().any(|a| body.gathered(a.trim()))
            })
            || body.tok(k + 1) == Some(&Tok::LParen) && (usual || body.close(k + 1).is_some_and(|end| body.uses(f).any(|j| k < j && j < end && body.tok(j + 1) == Some(&Tok::LParen))))
    })
}

/// 関数によく使う文字が、文の中で束縛した文字 1 つを入れて `g(x)` とだけ使われているか（積分・和の中の関数）
pub(super) fn integrand(body: &Scan, f: &str, bound: &std::collections::BTreeSet<String>) -> bool {
    let usual = matches!(f, "f" | "g" | "h" | "F" | "G" | "H" | "phi" | "varphi" | "psi" | "Phi" | "Psi");
    let mut uses = body.uses(f).peekable();
    usual && uses.peek().is_some() && uses.all(|k| {
        body.tok(k + 1) == Some(&Tok::LParen) && matches!(body.tok(k + 2), Some(Tok::Var(v)) if bound.contains(v)) && body.tok(k + 3) == Some(&Tok::RParen)
    })
}

/// 関数の名前の累乗の入った式 `f^(2)`・`f^(2)+g` を、値の計算の式に（`f(x)^(2)`）。逆関数 `f^(-1)`・合成・導関数が混ざれば None
fn valued(world: &World, scan: &Scan, locals: &[String]) -> Option<String> {
    let own = |v: &String| world.functions.contains(v) && !locals.contains(v);
    let mut powers = false;
    let mut out = String::new();
    let mut from = 0;
    for k in 0..scan.len_tokens() {
        match scan.tok(k)? {
            Tok::Compose | Tok::Prime | Tok::Sym(_) | Tok::Comma | Tok::Rel(_) => return None,
            Tok::Var(v) if own(v) && scan.tok(k + 1) != Some(&Tok::LParen) => {
                if world.arity.get(v).is_some_and(|n| *n != 1) {
                    return None;
                }
                if scan.tok(k + 1) == Some(&Tok::Caret) {
                    let positive = match (scan.tok(k + 2), scan.tok(k + 3), scan.tok(k + 4)) {
                        (Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) => *n > 0.0,
                        (Some(Tok::Num(n)), ..) => *n > 0.0,
                        _ => false,
                    };
                    if !positive {
                        return None;
                    }
                    powers = true;
                }
                out.push_str(&scan.chars(from, scan.end(k)));
                out.push_str("(x)");
                from = scan.end(k);
            }
            _ => {}
        }
    }
    out.push_str(&scan.chars(from, scan.len()));
    powers.then_some(out)
}

fn function(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    if scan.len_tokens() == 1 {
        match scan.tok(0) {
            Some(Tok::Var(v)) if world.functions.contains(v) && !locals.contains(v) => return Ok(Some(Taken::text(world, arg.trim().into(), locals))),
            // 指示関数 1_B（B は集合の名前）
            Some(Tok::Var(v)) if v.strip_prefix("one_").is_some_and(|b| world.sets.contains(b)) => {
                let right = format!("@indicator(@cases(1, x∈{}; 0))", written(&v["one_".len()..]));
                return lambda(world, &["x".into()], &right, locals).map(Some);
            }
            // 組み込みの関数は、隠れた定義 1 つに（min・gcd・luk などは、2 つの引数の演算。文書 32 の BA12）
            Some(t @ (Tok::Func(_) | Tok::Recip(..) | Tok::Var(_))) if !matches!(t, Tok::Var(v) if v != "luk" || locals.contains(v) || world.params.contains_key(v)) => {
                use crate::functions::Func;
                let name = arg.trim();
                let two = matches!(t, Tok::Var(_) | Tok::Func(Func::Min | Func::Max | Func::Gcd | Func::Lcm));
                let key = format!("{name}{MARK}").chars().filter(|c| c.is_alphabetic()).collect();
                let list = if two { "x,y" } else { "x" };
                let text = world.hide(key, list, &format!(" {name} ({list})"), true);
                return Ok(Some(Taken::text(world, text, locals)));
            }
            _ => return Ok(None),
        }
    }
    if let Some(t) = arrow(world, &scan, locals)? {
        return Ok(Some(t));
    }
    let functions = world.functions.iter().filter(|f| !locals.contains(f)).cloned().collect();
    if !scan.uncalled(&functions) {
        return Ok(None);
    }
    if let Some(right) = valued(world, &scan, locals) {
        world.squared = true;
        return lambda(world, &["x".into()], &right, locals).map(Some);
    }
    // 関数の式 `f∘g`・`2f+g`・`f'` は、引数の無い定義 `h=f∘g` と同じ
    let own = Taken::text(world, arg.trim().into(), locals);
    if !own.locals.is_empty() {
        return Err(format!("関数の式 {} の {} は、この場所だけの文字です。関数を先に定義してください", arg.trim(), own.locals.join(", ")));
    }
    let text = world.hide(format!("{}{MARK}", own.key), "", arg.trim(), true);
    let mut out = Taken::text(world, text, locals);
    out.names.extend(own.names);
    Ok(Some(out))
}

/// 名前の無い関数 `x↦x+1`・`(x,y)↦xy`: 隠れた定義 1 つに
fn arrow(world: &mut World, scan: &Scan, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(at) = scan.find_outside(|t| *t == Tok::Sym('↦')) else { return Ok(None) };
    let left = scan.until(at);
    let bad = || format!("{}↦ の左は、x か (x, y) の形で書いてください", left.trim());
    let left = Scan::new(&left).ok_or_else(bad)?;
    let params: Vec<String> = match left.tok(0) {
        Some(Tok::Var(v)) if left.len_tokens() == 1 => vec![v.clone()],
        Some(Tok::LParen) if left.close(0) == Some(left.len_tokens() - 1) => left.arguments(0, left.len_tokens() - 1).iter().map(|a| a.trim_matches(['{', '}']).to_string()).collect(),
        _ => return Err(bad()),
    };
    if params.iter().any(|p| !p.chars().all(char::is_alphanumeric) || p.is_empty()) {
        return Err(bad());
    }
    let right = scan.from(at + 1);
    lambda(world, &params, &right, locals).map(Some)
}

/// 引数 `params`・右辺 `right` の、隠れた関数
pub(super) fn lambda(world: &mut World, params: &[String], right: &str, locals: &[String]) -> Result<Taken, String> {
    let others: Vec<String> = locals.iter().filter(|l| !params.contains(l)).cloned().collect();
    let own = Taken::text(world, right.trim().into(), &others);
    let free: Vec<String> = own.locals.iter().filter(|l| !params.contains(l)).cloned().collect();
    if !free.is_empty() {
        return Err(format!("名前の無い関数の中の {} は決まっていません（スライダーか定義にしてください）", free.join(", ")));
    }
    let key = format!("{}{MARK}", hashed(&format!("{}↦{}", params.join(","), right)));
    let list: Vec<String> = params.iter().map(|p| written(p)).collect();
    let text = world.hide(key, &list.join(","), right.trim(), true);
    let mut out = Taken::text(world, text, locals);
    out.names.extend(own.names.into_iter().filter(|n| !params.contains(n)));
    Ok(out)
}

// ---------------------------------------------------------------------------
// 集合
// ---------------------------------------------------------------------------

/// 集合の位置（∈ の右・∪∩∖ の隣・補集合・∂・閉包・測度・∫_S・sup S・像 f[S]）に使われているか
fn set_place(body: &Scan, s: &str) -> bool {
    let op = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∪' | '∩' | '∖' | '△')));
    body.uses(s).any(|k| {
        let before = k.checked_sub(1).and_then(|j| body.tok(j));
        let head = k.checked_sub(2).and_then(|j| body.tok(j));
        let after = body.tok(k + 1);
        op(before)
            || op(after)
            || matches!(before, Some(Tok::Sym('∈' | '∉' | '∂' | '∁' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋')))
            || matches!(after, Some(Tok::Sym('∋' | 'ᶜ' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋')))
            || matches!((before, after), (Some(Tok::LBracket), Some(Tok::RBracket))) && matches!(head, Some(Tok::Var(_) | Tok::RParen))
            || matches!((before, after), (Some(Tok::LParen), Some(Tok::RParen)))
                && match head {
                    Some(Tok::Var(m)) => m == "count",
                    Some(Tok::Op(o)) => matches!(o.as_str(), "cl" | "interior" | "ext" | "derived" | "supof" | "infof" | "maxof" | "minof" | "ub" | "lb" | "maximal" | "minimal"),
                    _ => false,
                }
    })
}

/// 数にも集合にも読める所に使われているか: 閉包と共役 `conj(S)`・測度と積 `λ(S)`・補集合と累乗 `S^(c)`・内部と度 `S^(°)`
fn either(body: &Scan, s: &str) -> bool {
    body.uses(s).any(|k| {
        let alone = k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && body.tok(k + 1) == Some(&Tok::RParen);
        let head = alone.then(|| body.tok(k - 2)).flatten();
        matches!(head, Some(Tok::Func(crate::functions::Func::Conj)))
            || matches!(head, Some(Tok::Var(m)) if m == "lambda" || m == "mu")
            || body.tok(k + 1) == Some(&Tok::Caret)
                && match body.tok(k + 3) {
                    Some(Tok::Sym('°')) => true,
                    Some(Tok::Var(c)) => c == "c" && body.tok(k + 4) == Some(&Tok::RParen),
                    _ => false,
                }
    })
}

/// 個数にも絶対値にも読める `|S|` だけに使われているか。小文字の x・t などは数の文字なので、$f(x)=|x|$ の $f(A)$ は像
/// （前は $|A|$ と読んで、像 $f(\{-1,0,1\})$ を個数の 3 と答えた。検算 qa6）
fn counted(body: &Scan, s: &str) -> bool {
    !matches!(s, "x" | "y" | "z" | "t" | "u" | "v" | "w" | "n" | "k" | "m" | "i" | "j" | "r")
        && body.uses(s).any(|k| k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && body.tok(k - 2) == Some(&Tok::Func(crate::functions::Func::Abs)) && body.tok(k + 1) == Some(&Tok::RParen))
}

fn set(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    // 集合しか受けない所の `h(\{1\})`: 1 要素の波括弧は、小数部分と同じ字で届く
    if let Some(one) = crate::textbook::braces::as_set(arg) {
        return set(world, &one, locals);
    }
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    Ok(match interval(&scan) {
        Some(_) => Some(set_text(world, arg, true, locals)),
        None if world.is_set(&scan, locals) => Some(set_text(world, arg, false, locals)),
        None => None,
    })
}

fn set_or_number(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let open = Scan::new(arg).and_then(|s| interval(&s)) == Some(true);
    if open { Ok(None) } else { set(world, arg, locals) }
}

/// 区間の形 `[a,b]`・`(a,b]`・`(a,b)` か。両側とも丸括弧（点とも読める）なら Some(true)
pub(super) fn interval(s: &Scan) -> Option<bool> {
    let last = s.len_tokens().checked_sub(1)?;
    let shape = matches!(s.tok(0), Some(Tok::LParen | Tok::LBracket)) && matches!(s.tok(last), Some(Tok::RParen | Tok::RBracket)) && s.close(0) == Some(last);
    (shape && s.arguments(0, last).len() == 2).then(|| s.tok(0) == Some(&Tok::LParen) && s.tok(last) == Some(&Tok::RParen))
}

/// 集合の文を入れる形に: 名前と記号はそのまま、区間などは隠れた定義に（その場だけの文字があれば、文のまま）
fn set_text(world: &mut World, arg: &str, interval: bool, locals: &[String]) -> Taken {
    let arg = arg.trim();
    let one = Scan::new(arg).is_some_and(|s| s.len_tokens() == 1);
    if one && !interval {
        return Taken::text(world, arg.into(), locals);
    }
    // 並べた集合 ⦃2,3,4⦄ は、集合の印の括弧を付ける（括弧の無い定義の行は、保存した行のベクトルと同じ形）
    let listed = !interval && arg.starts_with('⦃') && Scan::new(arg).is_some_and(|s| s.find_outside(|t| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '△'))).is_none()) && !arg.contains('∣');
    // 集合の文字は、中で使っていないもの（スライダー q の [0,q] を ⦃q∣q∈[0,q]⦄ にしない）
    let letter = ["q", "s", "p", "r", "k", "m", "c", "b"].into_iter().find(|l| !super::uses(arg, l)).unwrap_or("q'");
    let whole = if interval { format!("⦃{letter}∣{letter}∈({arg})⦄") } else if listed { format!("({arg})") } else { arg.to_string() };
    let own = Taken::text(world, whole.clone(), locals);
    if !own.locals.is_empty() {
        let text = if whole.starts_with('⦃') { whole } else { format!("({whole})") };
        return Taken { text, ..own };
    }
    let text = world.hide(format!("{}{MARK}", own.key), "", &whole, false);
    let mut out = Taken::text(world, text, locals);
    out.names.extend(own.names);
    out
}

// ---------------------------------------------------------------------------
// 数列
// ---------------------------------------------------------------------------

/// 添字つきで使われているか（`a_1`・`a_(k)`・`a_(n+1)`）
fn indexed(body: &Scan, a: &str) -> bool {
    body.components(a).is_some() || surely_indexed(body, a)
}

/// 添字が番号の式か（点の成分 `p_1`・`p_x` には読めない）
fn surely_indexed(body: &Scan, a: &str) -> bool {
    body.uses(a).any(|k| body.tok(k + 1) == Some(&Tok::Sub) && !body.component_from(k))
}

/// 数列の名前はそのまま、関数（名前・`n↦n^2`）は、その値を並べた数列に
fn sequence(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let name = arg.trim().trim_matches(['{', '}']);
    if world.sequences.contains(name) && !locals.iter().any(|l| l == name) {
        return Ok(Some(Taken { indexed: true, ..Taken::text(world, arg.trim().into(), locals) }));
    }
    let Some(f) = function(world, arg, locals)? else { return Ok(None) };
    let text = world.hide(format!("{}{MARK}n{MARK}", f.key), "_(n)", &format!("{}(n)", f.text), true);
    let mut out = Taken { indexed: true, ..Taken::text(world, text, locals) };
    out.names.extend(f.names);
    Ok(Some(out))
}

/// 番号の式で成分を引く所（`@sum(k,1,2) p_(k)q_(k)`）に渡した点: 名前はそのまま、組は隠れた定義に
fn coordinates(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let opened = Scan::new(arg).and_then(|s| world.sized(&s, locals));
    let arg = opened.as_deref().unwrap_or(arg);
    let Some(parts) = world.point(arg, locals)? else { return Ok(None) };
    let own = Taken::text(world, arg.trim().into(), locals);
    // 座標や、この場所だけの文字を使う点（∀p の p も）は、成分を引数にする
    if !own.locals.is_empty() {
        return point(world, arg, locals);
    }
    if Scan::new(arg).is_some_and(|s| s.len_tokens() == 1) {
        return Ok(Some(Taken { indexed: true, ..own }));
    }
    let text = world.hide_point(format!("{}{MARK}", own.key), &format!("({})", parts.join(",")), parts.len());
    Ok(Some(Taken { text, indexed: true, ..own }))
}

// ---------------------------------------------------------------------------
// 点
// ---------------------------------------------------------------------------

/// 文字が点として使われているか: 成分 `p_1`・`p_x`、大きさ `|p-q|` の中、`p∈S`、点の足し算 `p+(1,0)`
fn pointed(body: &Scan, p: &str) -> bool {
    body.components(p).is_some()
        || body.uses(p).any(|k| {
            body.in_norm(k)
                || matches!(body.tok(k + 1), Some(Tok::Sym('∈' | '∉')))
                || matches!(body.tok(k + 1), Some(Tok::Plus | Tok::Minus)) && body.tok(k + 2) == Some(&Tok::LParen) && body.close(k + 2).is_some_and(|e| body.arguments(k + 2, e).len() > 1)
                || beside_point(body, k)
        })
}

/// `p` が、書いた組の倍と足し引きされているか
pub(super) fn beside(body: &Scan, p: &str) -> bool {
    body.uses(p).any(|k| beside_point(body, k))
}

/// 同じ和の中のほかの項に、書いた組の倍がある: `x-a(1,1)` の x
fn beside_point(body: &Scan, k: usize) -> bool {
    let level = body.around(k);
    let here = |j: usize| body.around(j) == level;
    let ends = |j: usize| here(j) && matches!(body.tok(j), Some(Tok::Rel(_) | Tok::Comma));
    let last = (k..body.len_tokens()).find(|&j| ends(j) || body.around(j).len() < level.len()).unwrap_or(body.len_tokens());
    let sum = matches!(body.tok(k + 1), Some(Tok::Plus | Tok::Minus)) || k > 0 && matches!(body.tok(k - 1), Some(Tok::Plus | Tok::Minus));
    // 自分に掛かっている組 `a(1,1)` の a は、倍率のほう
    let other = |j: usize| (k + 1..j).any(|i| here(i) && matches!(body.tok(i), Some(Tok::Plus | Tok::Minus)));
    sum && (k + 1..last).any(|j| {
        here(j) && body.tok(j) == Some(&Tok::LParen) && other(j)
            && !matches!(body.tok(j - 1), Some(Tok::Func(_) | Tok::Op(_) | Tok::Caret | Tok::Sub)) && !matches!(body.tok(j - 1), Some(Tok::Var(f)) if ["f", "g", "h"].contains(&f.to_lowercase().as_str()))
            && body.close(j).is_some_and(|e| body.arguments(j, e).len() > 1)
    })
}

fn surely_pointed(body: &Scan, p: &str) -> bool {
    body.components(p).is_some()
}

fn point(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    Ok(world.point(arg, locals)?.map(|numbers| Taken { key: "p".repeat(numbers.len()), numbers, ..Taken::default() }))
}

// ---------------------------------------------------------------------------
// 関係
// ---------------------------------------------------------------------------

/// `x R a` のように、2 つの項の間にあるか（積とも読めるので、渡したものが関係のときだけ受ける）
fn between(body: &Scan, r: &str) -> bool {
    let ends = |t: Option<&Tok>| matches!(t, Some(Tok::Var(_) | Tok::Num(_) | Tok::RParen));
    let starts = |t: Option<&Tok>| matches!(t, Some(Tok::Var(_) | Tok::Num(_) | Tok::LParen | Tok::Func(_)));
    body.uses(r).any(|k| k > 0 && ends(body.tok(k - 1)) && starts(body.tok(k + 1)))
}

fn relation(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    let known = match scan.tok(0) {
        Some(Tok::Rel(_) | Tok::Sym('∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃' | '⊆' | '⊂')) => true,
        Some(Tok::Var(v)) => world.sets.contains(v) && !locals.contains(v),
        _ => false,
    };
    Ok((scan.len_tokens() == 1 && known).then(|| Taken::text(world, arg.trim().into(), locals)))
}
