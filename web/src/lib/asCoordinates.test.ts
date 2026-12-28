// 決めていない文字を座標にする宣言（asCoordinates.ts）。
//   cd web && npm test -- asCoordinates
import { asComplexCoordinates, asCoordinates, type OpenRow } from './asCoordinates.ts'

let failures = 0
const check = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${what}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, ...missing: string[]): OpenRow => ({ latex, missing })
const line = (rows: OpenRow[], at = 0) => asCoordinates(rows, at)?.latex ?? null

check('5 次元の球面', asCoordinates([row('x^2+y^2+z^2+u^2+v^2=1', 'u', 'v')], 0), { label: 'u, v を座標にする（5 次元）', names: ['u', 'v'], dims: 5, latex: '\\left(x,y,z,u,v\\right)\\in\\mathbb{R}^{5}', first: 0 })
const three = [row('u^2=x', 'u'), row('v^2=y', 'v'), row('z=u+v', 'u', 'v')]
check('文字を分け合う 3 行は、どの行からも同じ宣言', [0, 1, 2].map((k) => line(three, k)), Array(3).fill('\\left(x,y,z,u,v\\right)\\in\\mathbb{R}^{5}'))
check('別の文字の行は入らない', line([row('u^2=x', 'u'), row('y=b', 'b')]), '\\left(x,y,u\\right)\\in\\mathbb{R}^{3}')
check('放物線の接線の族は曲面', line([row('y=2ax-a^2', 'a')]), '\\left(x,y,a\\right)\\in\\mathbb{R}^{3}')
check('w を使う行', line([row('x^2+w^2+u^2=1', 'u')]), '\\left(x,y,w,u\\right)\\in\\mathbb{R}^{4}')
check('番号の付いた文字', line([row('x+u_1=u_2', 'u1', 'u2')]), '\\left(x,y,u_{1},u_{2}\\right)\\in\\mathbb{R}^{4}')
check('スライダーだけの行（座標が無い）', line([row('a+b=1', 'a', 'b')]), null)
check('関数の定義・呼び出し・集合・和', ['f(x)=ax', 'y=a\\left(x\\right)', 'x\\in A', 'y=\\sum_{n=1}^{N}x^n'].map((l) => line([row(l, 'a')])), [null, null, null, null])
check('10 次元まで', line([row('x=abcdfghkm', ...'abcdfghkm')]), null)

const told = (when: string) => `いつでも成り立つ式ではありません（偽）。反例: ${when} のとき、左辺 0.3 + 5.1i・右辺 1。4 次元の図形として見るには、次元を 4 にしてください`
const complex = (s: string | undefined) => { const c = asComplexCoordinates(s); return c && [c.label, c.latex, c.dims] }
check('平方根の面', complex(told('w = 0.7 + 0.9i、z = -0.4 + 4.2i')), ['z, w を複素数の座標にする（4 次元）', '\\left(z,w\\right)\\in\\mathbb{C}^{2}', 4])
check('ζ', complex(told('z = 0.7 + 0.9i、ζ = -0.4 + 4.2i')), ['z, ζ を複素数の座標にする（4 次元）', '\\left(z,\\zeta\\right)\\in\\mathbb{C}^{2}', 4])
check('番号の付いた文字', complex(told('z₁ = 0.7 + 0.9i、z₂ = -0.4 - 4.2i')), ['z₁, z₂ を複素数の座標にする（4 次元）', '\\left(z_{1},z_{2}\\right)\\in\\mathbb{C}^{2}', 4])
check('実数の反例・1 文字・ほかの文', [told('a = 1、b = 2'), told('z = 0.7 + 0.9i'), '成り立つ（真）', undefined].map(complex), [null, null, null, null])

if (failures > 0) throw new Error('asCoordinates')
console.log('asCoordinates: ok')
