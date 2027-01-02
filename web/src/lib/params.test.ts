// params.ts のテスト。実行: npm test
import { latexToText } from './latex.ts'
import { addButtons, complexLatex, definitionKey, dimsToRaise, fitRotation, missingParam, missingParams, formatNumber, formatShown, pairs, plainNumber, prettyName, readAsUnused, functionDefinitionName, sequenceDefinitionName, sequenceInitialLatex, sliderValue, stopValue, systemNames, turned, repeatKey, valueKey, inListOrder, waitsFor } from './params.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}


// ▶ を止めた値は刻みにそろえる（行の LaTeX・保存と同じ値。文書 6 の L4 の続き）
{
  const near = (a: number[], b: number[]) => a.every((v, k) => Math.abs(v - b[k]) < 1e-12)
  const box = { min: -2, max: 2 }
  check('回す: 絶対値は同じ', near(turned([0, 1], box, Math.PI / 2), [-1, 0]), true)
  check('回す: 0 からは 6 割の円', near(turned([0, 0], box, 0), [1.2, 0]), true)
  check('回す: 範囲に収める', near(turned([2, 2], box, -Math.PI / 4), [2, 0]), true)
  check('回す: 原点の無い範囲は真ん中のまわり', near(turned([4, 3], { min: 2, max: 4 }, Math.PI), [2, 3]), true)
}
check('止めた値: 自動の刻み 0.1', stopValue(-3.7265000000000033, { min: -10, max: 10 }), -3.7)
check('止めた値: 決めた刻み 0.25', stopValue(1.07505, { min: 0, max: 5, step: 0.25 }), 1)
check('止めた値: 最大値を越えない', stopValue(9.99, { min: 0, max: 10, step: 3 }), 9)
check('止めた値: 最小値から数える刻み', stopValue(0.74, { min: 0.5, max: 2, step: 0.5 }), 0.5)
check('スライダーの範囲に出すギリシャ文字', prettyName('sigma'), 'σ')

// 点のドラッグ・つまみで動かした値は、行に書く桁にそろえて使う（#278: 前は 3.61… で計算して行には a=3.6）
check('動かした値: 自動の刻み 0.1', sliderValue(3.6123456, { min: -10, max: 10 }), 3.6)
check('動かした値: 書く文字と同じ', complexLatex(sliderValue(3.6123456, { min: -10, max: 10 }), 0, 0.1, -10), String(sliderValue(3.6123456, { min: -10, max: 10 })))
check('動かした値: 自動の刻み 0.05 は 2 桁', sliderValue(1.23456, { min: 0, max: 10 }), 1.23)
check('動かした値: 決めた刻み 0.25', sliderValue(1.07505, { min: 0, max: 5, step: 0.25 }), 1)
check('動かした値: 最小値の桁も書く', sliderValue(0.73456, { min: 0.005, max: 10.005 }), 0.735)
check('動かした値: 浮動小数の端数を落とす', sliderValue(0.30000000000000004, { min: -10, max: 10 }), 0.3)
check('動かした値: 範囲の外も丸めるだけ', sliderValue(12.345, { min: -10, max: 10 }), 12.3)

// スライダーの値を式に書く形
check('刻み 0.25 の 0.25', formatNumber(0.25, 0.25), '0.25')
check('刻み 0.25 の 0.75', formatNumber(0.75, 0.25), '0.75')
check('最小値 0.05・刻み 0.1 の 0.15', formatNumber(0.15, 0.1, 0.05), '0.15')
check('丸め誤差を落とす', formatNumber(0.30000000000000004, 0.1), '0.3')
check('最小値 2.5・刻み 5 の 7.5', formatNumber(7.5, 5, 2.5), '7.5')
check('刻みより細かい値は刻みの桁まで', formatNumber(Math.PI, 0.01), '3.14')
check('-0 は 0', formatNumber(-0.0001, 0.1), '0')
// 複素数のスライダーの値の文（#267）: 式の欄に書いた細かい値は刻みの桁に丸めない。つまみで動かした値は刻みの桁のまま
check('値の文: 細かい値はそのまま', formatShown(0.987654, 0.1, -2), '0.987654')
check('値の文: ジュリア集合の例', formatShown(0.156, 0.1, -2), '0.156')
check('値の文: 刻みの値は刻みの桁', formatShown(0.30000000000000004, 0.1, -2), '0.3')
check('値の文: 整数', formatShown(1, 0.1, -2), '1')
// 小さい・大きい数は指数表記にしない（計算エンジンは 1e-8 の e をネイピア数と読む。#177）
check('小さい数', formatNumber(0.0000000101, 1e-10), '0.0000000101')
check('小さい負の数', formatNumber(-2e-8, 1e-10), '-0.00000002')
check('条件で止めた値', plainNumber(1.01e-8), '0.0000000101')
check('桁の多い小さい数', plainNumber(1.2345678901234e-15), '0.0000000000000012345678901234')
check('大きい数', plainNumber(1.5e21), '1500000000000000000000')
check('ふつうの数はそのまま', plainNumber(-3.25), '-3.25')
check('読み直すと同じ数', [1.01e-8, 7.000000000000001e-12, 1.5e21, 9.87654321e-300].every((v) => Number(plainNumber(v)) === v), true)
check('極小の刻み 1e-101', formatNumber(1e-101, 1e-101), plainNumber(1e-101))
check('非正規化数の刻み', Number(formatNumber(3e-309, 1e-309)), 3e-309)
check('極小の刻みの複素数', Number(complexLatex(2e-101, 0, 1e-101)), 2e-101)
check('小さい複素数', complexLatex(3e-9, -2e-9, 1e-10), '0.000000003-0.000000002i')

check('座標を使う初項は番号まで見る', [definitionKey('s', 's_0=x+iy'), definitionKey('s', 's_(1)=x+iy+0.01')].join(), 's0,s1')
check('多項式の環の宣言は、式の定義と別の行', ['f∈ {vec_F}_3 @gauss(X)', 'f,g∈ℚ @gauss(X)', 'f∈K[X]', 'f(X)=X^(3)+2X', 'c∈[0,1]', 'f∈A'].map((s) => definitionKey('f', s)).join(), 'f∈,f∈,f∈,f,f,f')
check('宣言した多項式の名前の全部', systemNames('f,g∈ {vec_F}_3 @gauss(X)').join(), 'f,g')
check('番号 2 つの行は、番号の書き方ごとに別の行', [['psi', 'psi (x)=x'], ['psi', '{psi}_(j,k)(x)=2^(j/2) psi (2^(j)x-k)'], ['N', 'N_(i,0)(t)=1'], ['N', 'N_(i,p)(t)=N_(i,p-1)(t)'], ['P', 'P_(0,1)=(0,1,0)'], ['B', 'B_(i)^(n)(t)=t^(i)']].map(([n, s]) => definitionKey(n, s)).join(' '), 'psi psi_(j,k) N_(i,0) N_(i,p) P_(0,1) B_(i)^(n)')
check('ψ(x)=… の名前（隠した行でも定義と分かる）', [functionDefinitionName('psi (x)= @cases(1, 0<=x<1; 0)'), functionDefinitionName('psi (2)=1')], ['psi', null])
check('関数の列 f_n(x) と行き先の f(x) は別の行', [definitionKey('f', 'f_(n)(x)=x^(n)'), definitionKey('f', 'f_(n)(x)=nx'), definitionKey('f', 'f(x)=0'), definitionKey('f', 'f_(x)(x,y)=2x')].join(), 'f_n,f_n,f,f')
check('渡す行は一覧の順', inListOrder(['@units', 'c=3', 'a=1'], ['a=1', null, 'b=2', 'c=3']).join(), '@units,a=1,c=3')
check('点での値の条件は、点ごとに別の行', ['f(a)=0', 'f(b)=((1)/(2))', 'f(x)=0', 'f(a)=a^(2)', 'f(a,b)=1', '{ord} (b)=3'].map((s) => String(valueKey('f', s))).join(), 'f(a),f(b),null,null,null,f(b)')
check('集合の要素の個数は、集合ごとに別の条件', [repeatKey('n', 'n(A)=3', new Set()), repeatKey('n', 'n(B)=4', new Set(['n(A)'])), repeatKey('n', 'n(A∩B)=2', new Set(['n(A)'])), repeatKey('n', 'n(x)=3', new Set())].join(), 'n(A),n(B),n(A∩B),n')
check('値を 1 つずつ決めた関数の像 f(X)=Y は、2 つ目の定義。f(x)=… は決める行', [repeatKey('f', 'f(X)=Y', new Set(['X', 'f(a)'])), repeatKey('f', 'f(X)=Y', new Set(['f f(a)=1'])), repeatKey('f', 'f(X)=Y', new Set(['X'])), repeatKey('f', 'f(b)=2', new Set(['f(a)'])), repeatKey('f', 'f(x)=x', new Set(['f(a)']))].join(), 'f(a),f f(a)=1,f,f(b),f')
check('関数・番号つきの関数の名前はそのまま', [definitionKey('f', 'f(x)=x^2'), definitionKey('f1', 'f_1(x)=x')].join(), 'f,f1')
check('べき付きの数列定義', sequenceDefinitionName('a_(n+1)^(2)=a_(n)+1'), 'a')
check('名前付きの数列定義', sequenceDefinitionName('{alpha}_(n-2)^3=1'), 'alpha')
check('対数と偶奇の添字', sequenceDefinitionName('log (a_(2(n+1)+1)^(2))=a_(n)+a_1'), 'a')
check('固定の添字は数列定義ではない', sequenceDefinitionName('a_(3)^2=1'), null)
check('項を足した左辺は数列定義ではない', sequenceDefinitionName('a_(n)+b_(n)=1'), null)
check('数列の比較は定義ではない', sequenceDefinitionName('a_(n)^2>=1'), null)
check('括弧を並べた数列の積', sequenceDefinitionName('(a_(n+1))(a_(n))=6'), 'a')
check('数列の積と固定の項', sequenceDefinitionName('a_(2n)*a_(2n+2)^(2)*a_2=36'), 'a')
check('異なる数列の積', sequenceDefinitionName('a_(n+1)*b_(n)=6'), null)
check('分数の形の漸化式', sequenceDefinitionName('((a_(n+1))/(2))=sin a_(n)+1'), 'a')
check('手入力の除算の漸化式', sequenceDefinitionName('a_(n+1)/a_(n)=2'), 'a')
check('分数の外に足し算', sequenceDefinitionName('a_(n+1)/2+1=2'), null)
const hasSequence = (name: string) => name === 'a'
check('初項の添字を補う', sequenceInitialLatex('a1=1.7', hasSequence), 'a_{1}=1.7')
check('初項の右辺と空白を保つ', sequenceInitialLatex(' a12 = b3+1', hasSequence), ' a_{12} = b3+1')
check('対応する数列がない式はそのまま', sequenceInitialLatex('b2=4', hasSequence), 'b2=4')
check('すでに添字がある初項はそのまま', sequenceInitialLatex('a_1=1.7', hasSequence), 'a_1=1.7')

// 保存データの回転角を、今の並び（5次元の 10 個）にそろえる
const want10 = pairs(5).map(([i, j]) => (i === 0 && j === 2 ? 30 : i === 1 && j === 2 ? 45 : 0))
check('古い3次元の保存データ（3個）', fitRotation([0, 30, 45], [1, 2, 3], 3), { rotation: want10, center: [1, 2, 3, 0, 0] })
check('今の形はそのまま', fitRotation(want10, [1, 2, 3, 0, 0], 3), { rotation: want10, center: [1, 2, 3, 0, 0] })
check('壊れた値は 0', fitRotation(null, ['a'], 4).rotation.length, 10)
check('6次元', fitRotation([], [], 6).rotation.length, 15)

// 決めていない名前（BF23）
const E = (n: string) => `変数 '${n}' はここでは使えません（使える変数: x, z）`
check('最初の名前', missingParam(E('a')), 'a')
check('座標は除く', missingParam(E('x')), null)
check('一覧から', missingParams(E('a'), () => ['a', 'b', 'x', 'alpha', '#y1', 'c1']), ['a', 'b', 'alpha', 'c1'])
check('最初が座標でもほかの名前', missingParams(E('z'), () => ['z', 'q']), ['q'])
check('名前の誤りでない', missingParams('z を含む式は = を付けてください', () => ['a']), [])
check('前置きつきの文', missingParams(`t の範囲: ${E('a')}`), ['a'])
check('ボタン 1 つ', addButtons(['a']), [{ label: 'a のスライダーを追加', names: ['a'] }])
check('ボタンはまとめて', addButtons(['a', 'b', 'alpha'], 'y=ax+b+\\alpha'), [{ label: 'a, b, α のスライダーを追加', names: ['a', 'b', 'alpha'] }])
check('関数の呼び出しは定義', addButtons(['a', 'g'], 'y=a+g\\left(x\\right)'), [
  { label: 'a のスライダーを追加', names: ['a'] },
  { label: 'g(x) の定義を追加', names: ['g'] },
])
check('掛け算とも読める形は両方', addButtons(['a'], String.raw`z=a\left(x^2-y^2\right)`), [
  { label: 'a のスライダーを追加', names: ['a'], as: 'slider' },
  { label: 'a(x) の定義を追加', names: ['a'] },
])
check('1 つでも関数の形なら関数', addButtons(['a'], 'y=a(x+1)+a(x)').map((b) => b.label), ['a(x) の定義を追加'])
for (const s of ['y=f(x+1)', "y=a'(x+1)", 'y=a(x)', 'z=a(x+1,y)', 'y=a(-x)']) check(`関数のまま ${s}`, addButtons([s[2]], s).map((b) => b.as), [undefined])
check('添字と中の括弧', addButtons(['a1'], String.raw`y=2a_{1}\left(\left(x-1\right)^2+3\right)`)[0], { label: 'a₁ のスライダーを追加', names: ['a1'], as: 'slider' })
check('名前なし', addButtons([]), [])

// 「x を v と読む」（文書 21 の RD10）: 組の行で使えない x を、使っていない媒介変数 v と読み替える
{
  const err = (name: string, allowed: string) => `変数 '${name}' はここでは使えません（使える変数: ${allowed}）`
  const read = (latex: string, e: string) => readAsUnused(e, latex, latexToText(latex))
  check('x を v と読む', read(String.raw`(3u^4 + x u^2, -4u^3 - 2xu, u)`, err('x', 'u, v')), { label: 'x を v と読む', latex: String.raw`(3u^4 + v u^2, -4u^3 - 2vu, u)` })
  check('命令の中の x は変えない', read(String.raw`\left(u,\exp(x)u,\operatorname{max}(x,u)\right)`, err('x', 'u, v'))?.latex, String.raw`\left(u,\exp(v)u,\operatorname{max}(v,u)\right)`)
  check('媒介変数を全部使っていれば出さない', read('(u, v, x)', err('x', 'u, v')), null)
  check('媒介変数を 1 つも使っていなければ出さない', read('(x, x^2)', err('x', 'u, v')), null)
  check('組でない行は出さない', read('y = xu', err('x', 'u, v')), null)
  check('ほかの誤りは出さない', read('(u, x)', '変数 x はまだ使えません'), null)
}

// 決まっていない名前が、誤りのあるほかの行の定義なら、その行の足りない文字を言う
{
  const no = (n: string) => `変数 '${n}' はここでは使えません（パラメータとして定義してください）`
  const rows = [{ name: null }, { name: 'c' }, { name: 'a', error: no('b'), missing: ['b', 'd'] }, { name: 'k', error: '0 で割っています' }]
  check('先に決める文字', waitsFor(no('a'), () => rows), { error: 'a が決まっていません（a の行の b, d が決まっていないため）', missing: ['b', 'd'] })
  check('ほかの誤りの行', waitsFor(no('k'), () => rows), { error: 'k が決まっていません（k の行に誤りがあるため）', missing: [] })
  check('誤りの無い行・行の無い名前', [waitsFor(no('c'), () => rows), waitsFor(no('q'), () => rows), waitsFor('0 で割っています', () => rows), waitsFor(undefined, () => rows)], [null, null, null, null])
}

// 隠した行の、関数の定義の名前（計算エンジンの名前と同じ形）。{gamma}_1 が抜けていて、隠した曲線 γ₁ を使う鎖が誤りになっていた
for (const [latex, name] of [
  [String.raw`f\left(x\right)=x^2`, 'f'],
  [String.raw`f_1\left(x,y\right)=\left(x,2y\right)`, 'f1'],
  [String.raw`\gamma\left(t\right)=\left(\cos t,\sin t\right)`, 'gamma'],
  [String.raw`\gamma_1\left(t\right)=\left(\cos t,\sin t\right)`, 'gamma1'],
  // 実部と虚部・極形式で決めた複素関数。右辺に引数の文字が無い行は、方程式
  [String.raw`f(x+iy)=x^2-y^2+2ixy`, 'f'],
  [String.raw`f\left(x+iy\right)=u\left(x,y\right)+iv\left(x,y\right)`, 'f'],
  [String.raw`f(re^{i\theta})=\sqrt{r}e^{i\theta/2}`, 'f'],
  [String.raw`f(x+iy)=0`, null],
  [String.raw`f(x+iy)=\exp(1)`, null],
  [String.raw`y=x^2`, null],
  [String.raw`\gamma_1\left(2\right)=1`, null],
] as const) check(`定義の名前 ${latex}`, functionDefinitionName(latexToText(latex)), name)

// 打った式の w で、空間の次元を自動で上げるか
{
  const four = 'w を使うには、次元を 4 以上にしてください'
  for (const [latex, error, want] of [
    ['w=x^2+y^2-z^2', four, 4],
    ['x^2+y^2+z^2+w^2=4', four, 4],
    [String.raw`x^2+w^2\le1`, four, 4],
    ['x+w_2=1', 'w₂ を使うには、次元を 5 以上にしてください', 5],
    ['w=2', four, null],
    [String.raw`w=\exp(1)`, four, null],
    ['xw', four, null],
    [String.raw`(z,w)\in\mathbb{C}^2`, four, null],
    ['w=x', '0 で割っています', null],
    ['w=x', undefined, null],
  ] as const) check(`次元を上げる ${latex}`, dimsToRaise(latex, error), want)
}

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('params.ts: すべて成功')
