// 定義の行を通してスライダーを使う行の見分け（readsThrough.ts）: node --experimental-strip-types src/lib/readsThrough.test.ts
import { readersThrough, type ReadingRow } from './readsThrough.ts'

let bad = 0
const check = (name: string, rows: Omit<ReadingRow, 'id' | 'usedParams'>[], params: string[], want: number[]) => {
  const got = [...readersThrough(rows.map((r, id) => ({ id, usedParams: [], ...r })), params)].sort((a, b) => a - b)
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    bad++
    console.log(`✗ ${name}: ${JSON.stringify(got)}（正しくは ${JSON.stringify(want)}）`)
  }
}
const R = String.raw

// 四元数の積: v だけが s を使う
const quaternion = [
  { latex: R`\mathbf u=\left(2,0,0\right)`, def: 'vec_u', usedDefs: ['vec_u'] },
  { latex: R`\mathbf v=\left(2\cos s,2\sin s,0\right)`, def: 'vec_v', usedDefs: ['vec_v'] },
  { latex: R`\mathbf u\mathbf v\text{ in }\mathbb{H}`, usedDefs: ['vec_u', 'vec_v'] },
  { latex: R`\left|\mathbf u\right|`, usedDefs: ['vec_u'] },
]
check('ベクトルの定義を通す積', quaternion, ['s'], [1, 2])
check('使わないスライダー', quaternion, ['k'], [])
check('スライダーの名前が無い', quaternion, [], [])

// 隠した定義（計算していないので、使った名前は無い）と、定義の定義
check('行列のべき乗', [
  { latex: R`N=\begin{pmatrix}0 & 1\\ 0 & 0\end{pmatrix}`, def: 'N' },
  { latex: 'A=kI+N', def: 'A' },
  { latex: 'N^2=0', usedDefs: ['N'] },
  { latex: 'A^n', usedDefs: ['N', 'A'] },
], ['k'], [1, 3])
check('定義を 2 段通す', [
  { latex: R`C=\left(a,b\right)`, def: 'C' },
  { latex: R`Q=c\left(A,B,C\right)`, def: 'Q' },
  { latex: R`\left(Q_1,Q_2\right)`, usedDefs: ['Q'] },
], ['b'], [0, 1, 2])
check('計算エンジンが定義の名前を返さない行', [
  { latex: R`A=\begin{pmatrix}2+c & a\\ a & 2-c\end{pmatrix}`, def: 'A' },
  { latex: R`X=\begin{pmatrix}0 & 1\\ 1 & 0\end{pmatrix}`, def: 'X' },
  { latex: R`\operatorname{pauli}\left(A\right)` },
  { latex: 'XZ=ZX', usedDefs: ['X'] },
], ['a'], [0, 2])

// 引数の文字は、同じ名前のスライダーではない
check('引数の文字', [{ latex: R`f\left(a\right)=a^2`, def: 'f' }, { latex: R`y=f\left(x\right)`, usedDefs: ['f'] }], ['a'], [])
check('引数でない文字', [{ latex: R`f\left(t\right)=at^2`, def: 'f' }, { latex: R`y=f\left(x\right)`, usedDefs: ['f'] }], ['a'], [0, 1])

// 式に直に書いた文字（計算エンジンが使った名前に入れない行）
const orbit = [
  { latex: R`O\left(p\right)=\left\{g\left(p\right)\mid g\in G\right\}`, def: 'O' },
  { latex: R`O\left(\left(a,b,c\right)\right)`, usedDefs: ['O', 'G'] },
  { latex: R`\left|G\right|`, usedDefs: ['G'] },
]
check('軌道の点', orbit, ['b'], [1])
check('引数だけの文字', orbit, ['p'], [])
check('演算子・集合・環境の名前の中の文字', [{ latex: R`\operatorname{rank}\left(\begin{pmatrix}1&2\end{pmatrix}\right)\in\mathbb{N}\text{ in }\mathbb{R}` }], ['r', 'a', 'N', 'i', 'R', 'x'], [])
check('演算子の引数の文字', [{ latex: R`\operatorname{rank}\left(M+rN\right)` }], ['r'], [0])

// ⚙ の値に書いた名前
const group = [{ latex: R`G=\left(\mathbb{Z}/12\mathbb{Z},+\right)`, def: 'G', view: { draw: 'graph', gens: 'g', size: 3 } }]
check('⚙ の値の文字', group, ['g'], [0])
check('⚙ の値の語の中の文字', group, ['r'], [])
check('⚙ の値の 2 つ目の文字', [{ latex: 'G=H', def: 'G', view: { gens: '3, k' } }], ['k'], [0])

// 互いを使う定義でも止まる
check('輪になった定義', [
  { latex: 'p=q+k', def: 'p', usedDefs: ['q'] },
  { latex: 'q=p', def: 'q', usedDefs: ['p'] },
  { latex: 'y=qx', usedDefs: ['q'] },
], ['k'], [0, 1, 2])

if (bad) throw new Error(`${bad} 件失敗`)
console.log('ok')
