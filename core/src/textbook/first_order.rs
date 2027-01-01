//! 決めていない写像と同値関係の、元の言葉で書いた文: 「$g\circ f$ が単射 $\Rightarrow f$ が単射」・$f$ は全射 $\Leftrightarrow\forall y\in Y\,\exists x\in X\;f(x)=y$・
//! 「$R$ は対称的 $\land$ $R$ は推移的 $\Rightarrow R$ は反射的」・$R\circ R\subset R\Leftrightarrow\forall x,y,z\,(xRy\land yRz\Rightarrow xRz)$・
//! $(g\circ f)^{-1}=f^{-1}\circ g^{-1}$・$[a]\cap[b]\ne\emptyset\Rightarrow[a]=[b]$。
//!
//! 言葉と記号を定義の文（$\forall x_1,x_2\ (f(x_1)=f(x_2)\Rightarrow x_1=x_2)$ など）に開いて、1 階の論理の文にする（[`read`]）。
//!
//! | 答え | 道 |
//! |---|---|
//! | 偽 | 元が 3 個までの集合の写像・関係で、成り立たないもの（反例。[`find`]） |
//! | 真 | 文の否定から矛盾を導く（証明。[`prove`]） |
//!
//! どちらも出なければ、何も答えない。上の行「$f$ は単射」「$g\circ f=\operatorname{id}$」は条件にする。
//! 集合の像 $f(A\cap B)$ の文は `views/any_letters/maps.rs`、述語 $P(x)$ の文は `views/any_letters/predicates.rs`

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};

mod find;
mod prove;
mod read;

/// 項: 変数（番号）と、写像を当てたもの
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Term {
    Var(usize),
    App(usize, Box<Term>),
}

#[derive(Debug, Clone, PartialEq)]
enum Form {
    Equal(Term, Term),
    /// $s\sim t$
    Related(Term, Term),
    /// 決めていない関係 $(s,t)\in R$（関係の番号）
    Holds(usize, Term, Term),
    Not(Box<Form>),
    And(Vec<Form>),
    Or(Vec<Form>),
    /// ∀ か・変数
    Each(bool, usize, Box<Form>),
}

fn not(f: Form) -> Form {
    Form::Not(Box::new(f))
}

fn then(a: Form, b: Form) -> Form {
    Form::Or(vec![not(a), b])
}

fn iff(a: Form, b: Form) -> Form {
    Form::And(vec![then(a.clone(), b.clone()), then(b, a)])
}

/// 文の全体: 条件と主張、変数・写像の集合（番号）
struct Claim {
    given: Vec<Form>,
    goal: Form,
    /// 変数ごとの、いる集合
    vars: Vec<usize>,
    /// 写像ごとの、名前と（始域, 終域）
    maps: Vec<(String, usize, usize)>,
    /// 集合の名前（宣言があるもの）
    spaces: Vec<Option<String>>,
    /// ∼ のある集合
    related: Option<usize>,
    /// 関係の名前と、両側の集合
    rels: Vec<(String, usize, usize)>,
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 全部の行で呼ばれるので、記号を見て先に帰る
    let marked = ["単射", "全射", "∘", "@gauss(", "∼", "∈[", ")∈", "反射", "対称", "推移", "同値関係", "順序"].iter().any(|w| row.contains(w)) || row.contains("f(") && row.contains("@forall") || read::infix(row) || row.contains(char::is_uppercase) && sheet.lines.iter().any(|l| ["反射的", "対称的", "推移的", "同値関係", "順序"].iter().any(|w| l.contains(w)));
    if !marked {
        return None;
    }
    let made = read::claim(row, sheet)?;
    if let Some(world) = find::counter(&made.claim) {
        // 条件・定義のつもりかもしれない短い行に、偽と言わない
        if made.short {
            // 「g∘f は単射」の下の「g は単射」: 偽とは言わずに、上の行だけからは言えないことと例を
            let composed = row.contains('は') && sheet.lines.iter().any(|l| l.trim() != row.trim() && l.contains('∘') && l.contains('は'));
            return composed.then(|| answer(Answer { kind: format!("上の行だけからは言えません。成り立たない例: {world}（この行を、下の行の条件に使うことはできます）"), latex: String::new() }));
        }
        notes.extend(made.notes);
        return Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {world}"), latex: String::new() }));
    }
    if !prove::holds(&made.claim) {
        return None;
    }
    notes.extend(made.notes);
    notes.push("定義の文に直し、成り立たないとすると矛盾することを確かめました（証明）".into());
    Some(answer(Answer { kind: format!("成り立つ（真）。{}成り立ちます", made.every), latex: String::new() }))
}
