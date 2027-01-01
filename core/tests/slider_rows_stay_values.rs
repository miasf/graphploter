//! 値を決める行 a=1 と、座標の入った図の式 cos x+cos y=c を、条件の段が取り違えないこと（画面の並べ替え・元に戻すの点検で見つけた）。
//! 前は、関数の定義の行が並ぶと a=1 を「a − 1 = 0 のときだけ成り立ちます」と言い直してスライダーにせず、
//! 曲面の式を「どの x でも」の恒等式と読んで、矛盾（1 = 0）から何でも「真」としていた

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

/// 終わりの行がスライダーなら None、そうでなければ種類の文
fn said(rows: &[&str]) -> Option<String> {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) if matches!(l.plot, Plot::Param { .. }) => None,
        Ok(l) => Some(l.kind),
        Err(e) => Some(format!("誤り: {e}")),
    }
}

/// 関数・原始関数・変換の定義が並んでも、値の行は値のまま
#[test]
fn value_rows_stay_values() {
    for rows in [
        &["f(x)=((a)/(a^(2)+x^(2)))", "F(k)= @int(x,-∞,∞)(f(x)e^(-ikx))", "a=1"][..],
        &["g(t)=b e^(-t)", "G(s)= @int(t,0,∞)(g(t)e^(-st))", "b=3"],
        &["h(x)=px+q", "H(x)= @int(t,0,x)(h(t))", "q=-2"],
        &["f(x+y)=f(x)+f(y)", "a=5"],
        &["cos x+ cos y+ cos z=c", "c=0"],
        &["cos x+ cos y=c", "c=0"],
        &["sin x+ sin y+ sin z=k", "k=0"],
        &["sin x=m", "m=0"],
        &["cos x+ cos y+ cos z=c", "c=1"],
    ] {
        assert_eq!(said(rows), None, "{rows:?}");
    }
}

/// 図の式（どの x でもは成り立たない）を条件にして、真偽を言わない
#[test]
fn pictures_are_not_identities() {
    for rows in [
        &["cos x+ cos y+ cos z=c", "c^(2)=c"][..],
        &["cos x+ cos y+ cos z=c", "2c=0"],
        &["sin x+ sin y=k", "3k=0"],
        &["sqrt(2) cos x+ sin y=k", "k^(2)=k"],
    ] {
        let k = said(rows).unwrap_or_default();
        assert!(!k.contains("（真）") && !k.contains("同時に満たす"), "{rows:?}: {k}");
    }
}

/// 条件から引ける主張は、今までどおり真偽を言う
#[test]
fn conditions_still_decide() {
    for (good, rows) in [
        (true, &["P(x)=(x-a)Q(x)+R", "P(a)=R"][..]),
        (false, &["P(x)=(x-a)Q(x)+R", "P(a)=R+1"]),
        (true, &["a sin x+b cos x=2 sin (x+((pi)/(6)))", "a^(2)+b^(2)=4"]),
        (false, &["a sin x+b cos x=2 sin (x+((pi)/(6)))", "a^(2)+b^(2)=5"]),
        (true, &["{alpha} + {beta} + {gamma} = pi", "sin ( {alpha} + {beta} )= sin {gamma}"]),
        (false, &["{alpha} + {beta} + {gamma} = pi", "cos ( {alpha} + {beta} )= cos {gamma}"]),
    ] {
        let k = said(rows).unwrap_or_default();
        assert!(k.contains(if good { "（真）" } else { "（偽）" }), "{rows:?}: {k}");
    }
}
