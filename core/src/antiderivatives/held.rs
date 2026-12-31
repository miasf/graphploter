//! 決めていない関数の、条件の行。[`super::formal`] が、値と導関数を文字とみなして比べるときに使う。
//!
//! | 条件の行 | 使い方 |
//! |---|---|
//! | $f''(x)=-f(x)$ | 高い階の導関数を、低い階で書き直す（[`Rule`]） |
//! | $f(-x)=\pm f(x)$・$f(c-x)=\pm f(x)$・$f(x+p)=\pm f(x)$ | 同じ値になる点を 1 つの点にそろえる（[`Turn`]） |
//! | $f(0)=1$・$f(a)=f(b)$・$f'(0)=0$ | 点での値の文字を消す |
//! | $f(x)>0$ | $\lvert f(x)\rvert=f(x)$ |
//! | $f^{-1}$ | $f(f^{-1}(x))=x$・$(f^{-1})'(x)=\frac1{f'(f^{-1}(x))}$ |

use crate::parser::Expr;

/// 条件の行 $f^{(n)}(v)=\text{body}$（例: $f''(x)=-f(x)$）。n 階以上の導関数を、低い階で書き直す
#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub name: String,
    pub order: u8,
    pub var: String,
    pub body: Expr,
}

/// 点を動かしても値が（符号を除いて）変わらない条件
#[derive(Debug, Clone)]
pub(crate) enum Turn {
    /// $f(c-x)=\pm f(x)$（偶関数・奇関数は c = 0）
    Mirror { center: Expr, minus: bool },
    /// $f(x+p)=\pm f(x)$
    Shift { period: Expr, minus: bool },
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Held {
    pub rules: Vec<Rule>,
    pub turns: Vec<(String, Turn)>,
    /// 点での値の等式（両辺）
    pub points: Vec<(Expr, Expr)>,
    /// いつも正（負なら true）の関数
    pub signs: Vec<(String, bool)>,
    /// 逆関数の名前と、もとの関数の名前
    pub inverses: Vec<(String, String)>,
    /// 式の行で決めた関数（$g(x)=xf(x)$）の、名前・引数・式。点での導関数 $g'(1)$ に使う
    pub defined: Vec<(String, String, Expr)>,
}

impl Held {
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty() && self.turns.is_empty() && self.points.is_empty() && self.signs.is_empty()
    }

    pub fn mirror(&self, name: &str) -> Option<(&Expr, bool)> {
        self.turns.iter().find_map(|(n, t)| if let (true, Turn::Mirror { center, minus }) = (n == name, t) { Some((center, *minus)) } else { None })
    }

    pub fn shift(&self, name: &str) -> Option<(&Expr, bool)> {
        self.turns.iter().find_map(|(n, t)| if let (true, Turn::Shift { period, minus }) = (n == name, t) { Some((period, *minus)) } else { None })
    }

    /// 関数ごとに、折り返しと平行移動が 1 つずつまでか。2 つ以上あると、組み合わせて出る関係を全部は使わないので、
    /// 「違う」とは言えない
    pub fn simple(&self) -> bool {
        self.turns.iter().enumerate().all(|(k, (n, t))| self.turns[..k].iter().all(|(m, u)| m != n || std::mem::discriminant(t) != std::mem::discriminant(u)))
    }
}
