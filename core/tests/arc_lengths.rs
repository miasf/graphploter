//! 曲線の長さ・回転面の面積を、定義の積分のまま書いた行（根号から平方を外す `exact/half_angle.rs`）

#[path = "common/view.rs"]
mod view;
use view::Sheet;

const ROWS: &[(bool, &[&str])] = &[
    (true, &["c(t)=(t- sin t,1- cos t)", "@int(t,0,2 pi)(abs(c'(t))) =8"]),
    (false, &["c(t)=(t- sin t,1- cos t)", "@int(t,0,2 pi)(abs(c'(t))) =2 pi"]),
    (true, &["c(t)=( cos ^(3)t, sin ^(3)t)", "@int(t,0,2 pi)(abs(c'(t))) =6"]),
    (false, &["c(t)=( cos ^(3)t, sin ^(3)t)", "@int(t,0,2 pi)(abs(c'(t))) =4"]),
    (true, &["x= cos ^(3)t", "@int(t,0,pi /2)(sqrt((3 cos ^(2)t sin t)^(2)+(3 sin ^(2)t cos t)^(2))) =((3)/(2))"]),
    (true, &["c(t)=((1+ cos t) cos t,(1+ cos t) sin t)", "@int(t,0,2 pi)(abs(c'(t))) =8"]),
    (false, &["c(t)=((1+ cos t) cos t,(1+ cos t) sin t)", "@int(t,0,2 pi)(abs(c'(t))) =4 pi"]),
    (true, &["c(t)=(2 cos t+ cos 2t,2 sin t- sin 2t)", "@int(t,0,2 pi)(abs(c'(t))) =16"]),
    (false, &["c(t)=(2 cos t+ cos 2t,2 sin t- sin 2t)", "@int(t,0,2 pi)(abs(c'(t))) =18"]),
    (true, &["c(t)=(3t^(2),2t^(3))", "@int(t,0,1)(abs(c'(t))) =4 sqrt(2)-2"]),
    (true, &["c(t)=(3t^(2),2t^(3))", "@int(t,-1,1)(abs(c'(t))) =8 sqrt(2)-4"]),
    (false, &["c(t)=(3t^(2),2t^(3))", "@int(t,-1,1)(abs(c'(t))) =0"]),
    (true, &["c(t)=(t^(2),t^(3))", "@int(t,0,1)(abs(c'(t))) =((13 sqrt(13)-8)/(27))"]),
    (true, &["c(t)=(3t-t^(3),3t^(2))", "@int(t,0,1)(abs(c'(t))) =4"]),
    (false, &["c(t)=(3t-t^(3),3t^(2))", "@int(t,0,1)(abs(c'(t))) =3"]),
    (true, &["@int(t,-1,1)(sqrt(t^(2)+t^(4))) =((4 sqrt(2)-2)/(3))"]),
    (true, &["@int(x,0,2)(sqrt(x^(2)-2x+1)) =1"]),
    (true, &["@int(x,-2,2)(sqrt((x^(2)-1)^(2))) =4"]),
    (false, &["@int(x,-2,2)(sqrt((x^(2)-1)^(2))) =((4)/(3))"]),
    (true, &["@int(x,0,pi)(sqrt(1- sin ^(2)x)) =2"]),
    (false, &["@int(x,0,pi)(sqrt(1- sin ^(2)x)) =0"]),
    (true, &["@int(x,0,2 pi)(sqrt(1+ sin 2x)) =4 sqrt(2)"]),
    (true, &["@int(x,0,1)(((x)/(sqrt(x^(2)+x^(4))))) = ln (1+ sqrt(2))"]),
    (true, &["c(t)=(e^(-t) cos t,e^(-t) sin t)", "@int(t,0,∞)(abs(c'(t))) = sqrt(2)"]),
    (true, &["f(x)= ln cos x", "@int(x,0,pi /4)(sqrt(1+f'(x)^(2))) = ln (1+ sqrt(2))"]),
    (true, &["f(x)=((x^(2))/(4))-((ln x)/(2))", "@int(x,1,e)(sqrt(1+f'(x)^(2))) =((e^(2)+1)/(4))"]),
    (true, &["f(x)=x^(3/2)", "@int(x,0,4)(sqrt(1+f'(x)^(2))) =((8(10 sqrt(10)-1))/(27))"]),
    (true, &["f(x)= sqrt(1-x^(2))", "2 pi @int(x,-1,1)(f(x) sqrt(1+f'(x)^(2))) =4 pi"]),
    (true, &["2 pi @int(x,0,1)(x sqrt(1+4x^(2))) =((pi (5 sqrt(5)-1))/(6))"]),
];

#[test]
fn lengths_and_areas_from_the_definition() {
    let wrong: Vec<String> = ROWS.iter().filter_map(|(want, rows)| {
        let k = Sheet::new(rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| e);
        (!k.starts_with(if *want { "成り立つ（真）" } else { "成り立たない（偽）" })).then(|| format!("{rows:?}: {k}"))
    }).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
