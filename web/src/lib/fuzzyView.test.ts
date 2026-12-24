// 多値・ファジィの ⚙ の計算と、短い書き方の変換（文書 32 の BA7）
import { latexToSetText, latexToText } from './latex.ts'
import { compositionAt, compositionSize, isBinaryRow } from './views/fuzzyView.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${name}: ${JSON.stringify(got)} → expected ${JSON.stringify(want)}`)
}

const row = (kind: string, feature?: string) => ({ kind, scene: feature ? { feature } : undefined }) as unknown as Parameters<typeof compositionSize>[0]

check('立体', isBinaryRow(row('陰関数の曲面')), false)
check('曲面 z = T(x, y)', isBinaryRow(row('z = T(x, y)')), true)
check('定義', isBinaryRow(row('T の定義（z = T(x, y)）')), true)
check('2D', isBinaryRow(row('z の値で塗り分け')), true)
check('曲線', isBinaryRow(row('y = f(x)')), false)
check('誤り', isBinaryRow({ ...row('z = T(x, y)'), error: '誤り' }), false)
check('入れた行の誤り', isBinaryRow({ ...row(''), error: '誤り', view: { tnorm: true } } as Parameters<typeof isBinaryRow>[0]), true)

const composed = row('Q の定義（関係の合成 R ∘ S（2 行 3 列、真ん中 4 個））', 'fuzzy')
check('大きさ', compositionSize(composed), [2, 4, 3])
check('ほかの行', compositionSize(row('行列（2 行 3 列）', 'fuzzy')), null)
// 合成の表は、左上の角が (真ん中 + 1, −真ん中 − 1)
check('左上', compositionAt({ rcX: 5.5, rcY: -5.5 }, [2, 4, 3]), [1, 1])
check('右下', compositionAt({ rcX: 7.9, rcY: -6.1 }, [2, 4, 3]), [2, 3])
check('左の表', compositionAt({ rcX: 0.5, rcY: -5.5 }, [2, 4, 3]), [1, 1])
check('右の外', compositionAt({ rcX: 8.1, rcY: -5.5 }, [2, 4, 3]), [1, 1])
check('▶ の途中', compositionAt({ rcX: 5.5, rcY: -5.5 }, [2, 4, 3], 4), [2, 2])
check('まだ', compositionAt(undefined, [2, 4, 3]), [1, 1])

// 新しい行・保存した行のどちらでも、計算エンジン（core/src/views/fuzzy/notation.rs）の受ける形で届く
const R = String.raw
for (const [latex, want] of [
  [R`\operatorname{luk}\left(0.6,0.6\right)`, '{luk}(0.6,0.6)'],
  [R`S=T^*`, 'S=T^(∗)'],
  [R`S=T^{*}`, 'S=T^(∗)'],
  [R`T^{*}\left(0.3,0.4\right)`, 'T^(∗)(0.3,0.4)'],
  [R`0.8\Rightarrow_T0.3`, '0.8⇒_(T)0.3'],
  [R`z=x\Rightarrow_{\min}y`, 'z=x⇒_(min)y'],
  [R`Q=R\circ_{\max,\min}S`, 'Q=R∘_(max,min)S'],
  [R`Q=R\circ_{\max,T}S`, 'Q=R∘_(max,T)S'],
  [R`Q_{ij}=\max_k\min\left(R_{ik},S_{kj}\right)`, 'Q_(ij)=@choicemax(k)min(R_(ik),S_(kj))'],
]) {
  for (const f of [latexToText, latexToSetText]) check(latex, f(latex).replace(/ /g, ''), want)
}
console.log('fuzzyView.test.ts: ok')
