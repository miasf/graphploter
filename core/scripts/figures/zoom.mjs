// 図の点検（core/examples/figure_check.rs）の行: 範囲を変えて比べるための式（細い所・端・尖った点・孤立した点・大きい数と小さい数）。
//
//   node core/scripts/figures/zoom.mjs <出力.tsv> [--solid]
//   figure_check 出力.tsv 結果.tsv --views --pixels
//
// 2D は画面のはじめの範囲（横 ±12.6・縦 ±11.2）、3D は ±5。{a:値} を付けた行は、その範囲（±値）で始める
import { writeFileSync } from 'node:fs'

const flat = `
sqrt(1-x^(2)-y^(2))=0.1
sqrt(1-x^(2)-y^(2))=0.01
sqrt(4-x^(2)-4y^(2))=0.2
ln (4-x^(2)-y^(2))=-3
sqrt(y-x^(2))=0.05
ln x+ ln y=-3
sqrt(x)+ sqrt(y)=1
sqrt(x)+ sqrt(y)=3
sqrt(1-x^(2))=y
arcsin (x)=y
arccos (x)+ arccos (y)=3
x^(y)=y^(x)
sqrt(x^(2)-y^(2))=0.1
sqrt(sin x)=y
(1)/(sqrt(1-x^(2)-y^(2)))=5
(x-y)^(2)=0
(x-y)^(4)=0
(x^(2)+y^(2)-4)^(2)=0
(y-x^(2))^(2)(y-1)=0
y^(2)=x^(3)
y^(2)=x^(3)+0.0001
y^(2)=x^(2)(x+1)
y^(2)=x^(2)(x-1)
x^(2)+y^(2)=0
(x-1.3)^(2)+(y+0.7)^(2)=0
(x-1.3)^(2)+(y+0.7)^(2)=0.0001
x^(2)+y^(2)=100
x^(2)+y^(2)=10000
x^(2)+y^(2)=0.0001
(y-x)(y-x-0.02)=0
(y-x^(2))(y-x^(2)-0.01)=0
(x-y)^(2)=0.0001
(x^(2)+y^(2)-4)^(2)=0.01
x^(2)-y^(2)=0.001
xy=0.001
(x^(2)+y^(2))^(2)=4x^(2)-4y^(2)
(x^(2)+y^(2)-1)^(3)=x^(2)y^(3)
x^(4)+y^(4)=1
x^(40)+y^(40)=1
abs(x)+ abs(y)=1
abs(x)^(0.5)+ abs(y)^(0.5)=1
sin x= sin y
sin (x^(2)+y^(2))=0.5
sin x+ sin y=1
tan x=y
cos x cos y=0.99
e^(x)=y
e^(x+y)=xy
y^(2)=sin x
x sin y=1
floor(x)+y=0
floor(x)=y
x^(3)+y^(3)=3xy
y^(2)(1-x^(2))=(x^(2)+2y-1)^(2)
y=x^(2)
y=x^(3)-3x
y=100x
y=x^(10)
y= sin x
y= sin (50x)
y= sin (1/x)
y=x sin (1/x)
y=1/x
y=1/x^(2)
y=1/(x^(2)-1)
y=(x^(2)-1)/(x-1)
y= tan x
y= ln x
y= ln abs(x)
y= sqrt(x)
y= sqrt(1-x^(2))
y= sqrt(0.01-x^(2))
y= sqrt(x^(2)-1)
y=x^(1/3)
y= arcsin x
y= arctan (100x)
y=e^(x)
y=e^(-100x^(2))
y=e^(-x^(2))
y= floor(x)
y= floor(10x)/10
y=x- floor(x)
y= abs(x-1)
y= sign (x)
y=1/(1+10^(6)(x-1)^(2))
y=1000000x^(2)
y=0.000001x^(2)
y=1000000 sin x
y=1000000+x
y= @cases(x^(2), x<1; 3-x)
y= @cases(x, x<1; 2-x, x<2; x^(2))
y= @cases( sin x/x, x<0; 1/x)
y= @int(0,x) e^(-t^(2)) dt
y= @int(0,x) sin (t^(2)) dt
y= @sum(n,1,5) (( sin (n x))/(n))
y= @sum(n,0,10) ((x^(n))/(n!))
y= @sum(n,1,20) (( cos (3^(n)x))/(2^(n)))
x= sin y
x=y^(2)
x^(2)+y^(2)<1
x^(2)+y^(2)<=0.01
x^(2)+y^(2)>=1
y<x^(2)
y>=x^(2)
y<1/x
xy>1
xy<=0.001
sqrt(1-x^(2)-y^(2))>=0.1
sqrt(1-x^(2)-y^(2))<=0.1
ln (x)>y
abs(y-x)<0.01
abs(y-x)<=0.01
(x-y)^(2)<=0
(x-y)^(2)>0
sin x sin y>0
y^(2)<=x^(3)
y^(2)<x^(2)(x+1)
tan x>y
1<=x^(2)+y^(2)<=1.01
x^(2)+y^(2)=4,x>0
x^(2)+y^(2)=4,y>=x
y=x^(2),y<1
y=x^(2),y=x+1
y=x^(2),y=2x-1
y= sin x,y=x/10
x^(2)+y^(2)=1,x+y=1
x^(2)+y^(2)=1,y=1
( cos t, sin t)
( cos 3t, sin 2t)
(t- sin t,1- cos t)
( cos ^(3) t, sin ^(3) t)
(t cos t,t sin t)
(0.01 cos t,0.01 sin t)
(1000 cos t,1000 sin t)
( tan t,1/ cos t)
( cos t+ cos (20t)/20, sin t+ sin (20t)/20)
r=1+ cos theta
r= cos (3 theta )
r=theta
r=1/ cos theta
r= sin (7 theta )
`
const solid = `
sqrt(1-x^(2)-y^(2)-z^(2))=0.1
ln (4-x^(2)-y^(2)-z^(2))=-3
x^(2)+y^(2)+z^(2)=1
x^(2)+y^(2)+z^(2)=0.01
x^(2)+y^(2)=z^(2)
x^(2)+y^(2)-z^(2)=0.01
(x-y)^(2)=0
(x+y+z)^(2)=0
(x^(2)+y^(2)+z^(2)-4)^(2)=0
( sqrt(x^(2)+y^(2))-2)^(2)+z^(2)=0.25
( sqrt(x^(2)+y^(2))-2)^(2)+z^(2)=0.0025
xyz=0.01
xyz=1
x^(2)y^(2)+y^(2)z^(2)+z^(2)x^(2)=xyz
(x^(2)+(9/4)y^(2)+z^(2)-1)^(3)=x^(2)z^(3)+(9/80)y^(2)z^(3)
x^(2)=y^(3)
sin x+ sin y+ sin z=0
abs(x)+ abs(y)+ abs(z)=1
z=x^(2)+y^(2)
z=1/(x^(2)+y^(2))
z= sqrt(1-x^(2)-y^(2))
z= sin (x) cos (y)
z=xy/(x^(2)+y^(2))
z= floor(x)
z= ln (x^(2)+y^(2))
z=e^(-100(x^(2)+y^(2)))
z=1000(x^(2)-y^(2))
z= sqrt(x-y^(2))
x^(2)+y^(2)+z^(2)<1
x^(2)+y^(2)+z^(2)<=0.01
x+y+z>0
x^(2)+y^(2)<z^(2)
abs(x-y)<0.05
sqrt(1-x^(2)-y^(2)-z^(2))>=0.1
( cos u cos v, sin u cos v, sin v)
((2+ cos v) cos u,(2+ cos v) sin u, sin v)
((2+0.1 cos v) cos u,(2+0.1 cos v) sin u,0.1 sin v)
(u cos v,u sin v,v)
( cos t, sin t,t)
`
const three = process.argv.includes('--solid')
const rows = (three ? solid : flat).trim().split('\n').map((s) => {
  const [x, y, z] = three ? [5, 5, 5] : [12.6, 11.2, 12.6]
  return [s, 3, three ? 0 : 1, [-x, x, -y, y, -z, z].join(','), '', s.startsWith('r=') ? s : '', s].join('\t')
})
writeFileSync(process.argv[2], rows.join('\n') + '\n')
console.log(`行 ${rows.length}`)
