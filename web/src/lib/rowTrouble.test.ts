// 読めない行の文（rowTrouble.ts）: node --experimental-strip-types src/lib/rowTrouble.test.ts
// 壊した行ごとに、利用者が直せる文になっているか（足りないものの名前・書ける形）と、中の書き方が出ていないかを見る。
import { nearName } from './params.ts'
import { rowTrouble, screenText, unfinished } from './rowTrouble.ts'
import { SAMPLE_GROUPS } from './samples.ts'

let bad = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (got !== want) {
    bad++
    console.log(`✗ ${name}: ${String(got)}（正しくは ${String(want)}）`)
  }
}
const NO = (n: string, note = '使える変数: x, z') => `変数 '${n}' はここでは使えません（${note}）`

// ---- 打っている途中の行: 誤りの色にしない（quiet）。右は、行の中のどこか ----
const writing: [string, string][] = [
  [String.raw`y=`, '「=」の後ろ'],
  [String.raw`x^2+`, '「+」の後ろ'],
  [String.raw`x\in`, '「∈」の後ろ'],
  [String.raw`y=\frac{1}{\placeholder{}}`, '分母がまだ空'],
  [String.raw`y=\frac{}{x}`, '分子がまだ空'],
  [String.raw`y=\frac{1}{}`, '分母がまだ空'],
  [String.raw`y=\sqrt{\placeholder{}}`, '根号の中がまだ空'],
  [String.raw`y=x^{\placeholder{}}`, '指数がまだ空'],
  [String.raw`y=x^`, '指数がまだありません'],
  [String.raw`y=a_{}`, '添字がまだ空'],
  [String.raw`\int_{\placeholder{}}^{1}x\,dx`, '∫ の下がまだ空'],
  [String.raw`\int_{0}^{\placeholder{}}x\,dx`, '∫ の上がまだ空'],
  [String.raw`\sum_{\placeholder{}}^{n}k`, 'Σ の下がまだ空です。n = 1'],
  [String.raw`\lim_{\placeholder{}}f(x)`, 'lim の下がまだ空です。x → 0'],
  [String.raw`y=\sin`, 'sin の中身'],
  [String.raw`f\left(x\right.`, '「(」を閉じる「)」'],
  [String.raw`y=(x+1`, '「(」を閉じる「)」'],
  [String.raw`\left\{(x,y)\mid x<1`, '「{」を閉じる「}」'],
]
for (const [latex, say] of writing) {
  const t = rowTrouble('式が途中で終わっています（3文字目）', latex)
  check(`途中 ${latex}`, t.quiet && t.text.includes(say), true)
}

// ---- 書き間違いの行: 誤りとして、どちらの括弧が無いかを言う ----
for (const [latex, say] of [
  [String.raw`y=f x)`, '「(」が無いのに「)」'],
  [String.raw`\left\{x,y)\mid x<1\right\}`, '「(」が無いのに「)」'],
  [String.raw`\left|F z,w)\right|=q`, '「(」が無いのに「)」'],
  [String.raw`[(0,1.5), 0,-1.5)]`, '「(」が無いのに「)」'],
  [String.raw`x= 1,4,9]`, '「[」が無いのに「]」'],
]) {
  const t = rowTrouble('ここで式が終わるはずです（余分な文字があります）（5文字目）', latex)
  check(`括弧 ${latex}`, !t.quiet && t.text.includes(say), true)
}

// ---- 正しく書けている形は、途中と言わない ----
for (const latex of [
  String.raw`y=x^2`, String.raw`x\in[0,1)`, String.raw`x\in(0,1]`, String.raw`x\in]0,1[`, String.raw`\left[x^2\right]_0^1`, String.raw`\left.x^2\right|_{x=1}`, String.raw`\frac12+\sqrt2`,
  String.raw`\frac{1}{2}`, String.raw`\left\{x\mid x<1\right\}`, String.raw`y=\lfloor x\rfloor`, String.raw`\left\lfloor\frac{x}{2}\right\rfloor`, String.raw`{}_2F_1(1,2;3;x)`, String.raw`G=(\mathbb Z,+)`, String.raw`\left\langle u,v\right\rangle=0`,
  String.raw`f(x)=\begin{cases}x&x<0\\1&x\ge0\end{cases}`, String.raw`\int_0^1x\,dx`, String.raw`\lim_{x\to0^+}f(x)`, String.raw`\max\left(x,y\right)`, String.raw`|x|+|y|=1`, String.raw`A^\circ\subset B^\circ`, String.raw`a\in\mathbb F_p^\times`,
  ...SAMPLE_GROUPS.flatMap((g) => g.samples.flatMap((s) => s.items.map((i) => i.latex))),
])
  check(`書けている ${latex}`, unfinished(latex), null)

// ---- 決めていない名前 ----
check('数の文字', rowTrouble(NO('a'), 'y=ax').text, '文字 a の値がありません。a = 1 のような行を足してください')
check('番号の文字', rowTrouble(NO('n'), 'y=x^n').text, '文字 n の値がありません。n = 3 のような行を足してください')
check('2 つ', rowTrouble(NO('a'), 'y=ax+b', ['a', 'b']).text, '文字 a, b の値がありません。a = 1 のような行を足してください')
check('ギリシャ文字', rowTrouble(NO('lambda', 'パラメータとして定義してください'), String.raw`y=\lambda x`).text, '文字 λ の値がありません。λ = 1 のような行を足してください')
check('関数', rowTrouble(NO('f'), 'y=f(x)').text, '関数 f が決まっていません。f(x) = … の行を足してください')
check('積にも読める a(x+1)', rowTrouble(NO('a'), 'y=a(x+1)').text, '文字 a の値がありません。a = 1 のような行を足してください')
check('座標', rowTrouble(NO('x', '使える変数: u, v'), '(u,v,x)').text, 'ここでは文字 x を使えません。使える文字は u, v です')
check('打ち間違い', rowTrouble(NO('coss'), String.raw`y=\operatorname{coss}(x)`).text, '名前 coss が決まっていません。cos の書き間違いなら直し、自分で決めるなら coss = … の行を足してください')
check('ベクトル', rowTrouble(NO('vec_r'), String.raw`\mathbf r`).text, 'ベクトル r の値がありません。r = (1, 0) のような行を足してください')
check('初項', rowTrouble(NO('z0', '初項 z_0 を定義してください'), 'z_0').text, 'z₀ が決まっていません（初項 z_0 を定義してください）')
check('前置き', rowTrouble(`t の範囲: ${NO('a')}`, 'y=x').text, 't の範囲: 文字 a の値がありません。a = 1 のような行を足してください')
check('計算エンジンの案内は残す', rowTrouble(`${NO('n')}。S_n が決まっていません。S_n = … の行を足してください`, 'S_n').text.endsWith('。S_n が決まっていません。S_n = … の行を足してください'), true)
check('行を忘れた名前を先に', rowTrouble('両側を同じ成分の数のベクトルにしてください。なお、u を決めた行がありません。u(x) = … の行を足してください', 'z=u(x,y)').text, 'u を決めた行がありません。u(x) = … の行を足してください（両側を同じ成分の数のベクトルにしてください）')
check('添字を外した', rowTrouble('z_(…) の添字: z が定義されていません（数列なら z_(n) = … の行）', 'z=z_n').text.startsWith('番号の付いた z が決まっていません。数列なら z_n = …'), true)
check('楕円関数の sn', rowTrouble('jacobiSN の引数は 2 個です（1 個あります）（4文字目）', String.raw`y=\operatorname{sn}(x)`).text.includes('正弦なら sin'), true)
check('くっついた命令', rowTrouble(String.raw`\sinx はまだ使えません`, String.raw`y=\sinx`).text, String.raw`\sinx という命令はありません。\sin x のように、間を空けてください`)

// ---- 中の書き方を出さない ----
check('命令', screenText('@lim(x) の中身（3文字目）'), 'lim(x) の中身')
check('矢印の付いた名前', screenText('{vec_A} は 3 成分です'), 'A\u20d7 は 3 成分です')
check('集合の括弧', screenText('⦃x∣x<1⦄ は空です'), '{x | x<1} は空です')
check('∀ の後ろの名前', screenText('∀varepsilon の後に'), '∀ε の後に')
check('sin の後ろが括弧', rowTrouble('ここに値が必要です（9文字目）', String.raw`\left(1+\cos \right)`).text.startsWith('cos の中身'), true)
check('番号', screenText('a_(n) の行'), 'a_n の行')
check('花文字', screenText('集合 cal_T は'), '集合 𝒯 は')

// ---- 近い名前の順 ----
for (const [name, near] of [['cso', 'cos'], ['sni', 'sin'], ['cs', 'cos'], ['sinn', 'sin'], ['Sin', 'sin'], ['foo', null]] as const) check(`近い名前 ${name}`, nearName(NO(name)), near)

if (bad > 0) throw Error(`${bad} 個が違う`)
console.log('rowTrouble: すべて通過')
