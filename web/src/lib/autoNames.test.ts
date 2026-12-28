// autoNames.ts のテスト。実行: npm test
import { findShortcut, FUNCTION_SHORTCUTS } from './autoNames.ts'
import { latexToSetText } from './latex.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const TABLE: Record<string, string> = {
  sin: '\\sin', sinh: '\\sinh', sinc: '\\operatorname{sinc}', floor: '\\operatorname{floor}', theta: '\\theta',
  gamma: '\\Gamma', gammaP: '\\operatorname{gammaP}', '<=': '\\le', sqrt: '\\sqrt{#?}', asin: '\\operatorname{asin}', arcsin: '\\arcsin',
}
const f = (atoms: string[]) => findShortcut(atoms, TABLE)

check('s・i・n → \\sin', f(['z', '=', 's', 'i', 'n']), { count: 3, latex: '\\sin' })
check('x の後の sin', f(['x', 's', 'i', 'n']), { count: 3, latex: '\\sin' })
check('\\sin の後の h → sinh', f(['\\sin', 'h']), { count: 2, latex: '\\sinh' })
check('\\sin の後の c → sinc', f(['\\sin', 'c']), { count: 2, latex: '\\operatorname{sinc}' })
check('\\Gamma の後の P → gammaP', f(['\\Gamma', 'P']), { count: 2, latex: '\\operatorname{gammaP}' })
check('floor', f(['f', 'l', 'o', 'o', 'r']), { count: 5, latex: '\\operatorname{floor}' })
check('theta', f(['2', 't', 'h', 'e', 't', 'a']), { count: 5, latex: '\\theta' })
check('<=', f(['x', '<', '=']), { count: 2, latex: '\\le' })
check('長い名前を優先（arcsin）', f(['a', 'r', 'c', 's', 'i', 'n']), { count: 6, latex: '\\arcsin' })
check('途中の文字は変えない', f(['s', 'i']), null)
check('もう \\sin なら何もしない', f(['\\sin']), null)
check('\\sin の後の x は何もしない', f(['\\sin', 'x']), null)
check('分数などで切れる', f(['s', '\\frac{1}{2}', 'i', 'n']), null)
check('sqrt', f(['s', 'q', 'r', 't']), { count: 4, latex: '\\sqrt{#?}' })

// 本物の表: 1 行にそれだけ書く関数（文書 3 の F0 の escape・I0 の lsystem・I1 の ifs・Y2 の apollonius・F3 の newton）も立体の名前になる
const real = (word: string) => findShortcut([...word], FUNCTION_SHORTCUTS)
// Y0 の双曲幾何の hline・hseg・hpolygon・hcircle・hdist・hangle、F5 の iterate、F6 の converge、I3 の menger・mandelbulb、Y1 の tiling も
for (const name of ['escape', 'lsystem', 'ifs', 'apollonius', 'newton', 'iterate', 'converge', 'menger', 'mandelbulb', 'hline', 'hseg', 'hpolygon', 'hcircle', 'hdist', 'hangle', 'tiling']) {
  check(`${name}（本物の表）`, real(name), { count: name.length, latex: `\\operatorname{${name}}` })
}

// 記号と同じ意味の名前（担当 kb1）: 続けて打った字が、記号で書いた式と同じ文になる
const typedWord = (word: string, rest: string) => bareText(`${FUNCTION_SHORTCUTS[word] ?? word}${rest}`)
const bareText = (latex: string) => latexToSetText(latex).replace(/\s+/g, '')
for (const [word, rest, symbol] of [
  ['grad', ' f', '\\nabla f'], ['div', '\\vec{F}', '\\nabla\\cdot\\vec{F}'], ['curl', '\\vec{F}', '\\nabla\\times\\vec{F}'], ['rot', '\\vec{F}', '\\nabla\\times\\vec{F}'],
  ['laplacian', ' f', '\\nabla^{2}f'], ['dim', ' V', '\\dim V'], ['det', ' A', '\\det A'], ['ker', ' A', '\\ker A'], ['deg', '(p)', '\\deg\\left(p\\right)'],
  ['sup', '_{x\\in[0,1]}x', '\\sup_{x\\in\\left[0,1\\right]}x'], ['limsup', '_{n\\to\\infty}a_n', '\\limsup_{n\\to\\infty}a_n'],
  ['forall', ' x\\in[0,1],x<2', '\\forall x\\in\\left[0,1\\right],x<2'], ['partial', ' A', '\\partial A'], ['sgn', '(x)', '\\operatorname{sign}\\left(x\\right)'],
  ['alpha', '+1', '\\alpha+1'], ['Res', '_{z=0}\\frac{1}{z}', '\\operatorname{Res}_{z=0}\\frac{1}{z}'],
]) check(`打った ${word}${rest}`, typedWord(word, rest), bareText(symbol))
// 似た名前を取り違えない・途中までの名前で決めない
check('dim・div・det・disc・dist', ['dim', 'div', 'det', 'disc', 'dist'].map((w) => real(w)?.latex), ['\\dim', ...['div', 'det', 'disc', 'dist'].map((w) => `\\operatorname{${w}}`)])
check('sup の後の p → supp', findShortcut(['\\sup', 'p'], FUNCTION_SHORTCUTS), { count: 2, latex: '\\operatorname{supp}' })
check('dist の前の h → hdist', real('hdist')?.latex, '\\operatorname{hdist}')
check('教科書の大文字の名前', ['\\operatorname{Ker}A', '\\operatorname{Tr}A', '\\operatorname{Det}A', '\\operatorname{rk}A', '\\operatorname{Grad}f'].map(bareText), ['\\ker A', '\\operatorname{tr}A', '\\det A', '\\operatorname{rank}A', '\\nabla f'].map(bareText))
check('変数の積は変えない', ['var', 'ext', 'cap', 'eta', 'tr', 'im'].map(real), [null, null, null, null, null, null])

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('autoNames.ts: すべて成功')
