// 数式の入力欄の右クリックメニュー。MathLive の既定のメニューには、色・枠・書体・モードなど、このアプリの式では使えないものが
// あるので、使えるものだけで作り直す
import type { MathfieldElement } from 'mathlive'

type MenuItem = MathfieldElement['menuItems'][number]

interface Insert { ja: string; latex: string; /** テストで空欄に入れるもの */ fill?: string[] }

export const INSERTS: readonly Insert[] = [
  { ja: '分数', latex: '\\frac{#?}{#?}' },
  { ja: '平方根 √', latex: '\\sqrt{#?}' },
  { ja: 'n 乗根', latex: '\\sqrt[#?]{#?}', fill: ['3', 'x'] },
  { ja: '絶対値', latex: '\\left|#?\\right|' },
  { ja: '定積分 ∫', latex: '\\int_{#?}^{#?}#?\\,\\mathrm{d}x', fill: ['0', '1', 'x'] },
  { ja: '和 Σ', latex: '\\sum_{n=#?}^{#?}#?', fill: ['1', '5', 'n'] },
  { ja: '積 Π', latex: '\\prod_{n=#?}^{#?}#?', fill: ['1', '5', 'n'] },
  { ja: '極限 lim', latex: '\\lim_{x\\to#?}#?', fill: ['0', 'x'] },
  { ja: '場合分け', latex: '\\begin{cases}#?&#?\\\\#?&#?\\end{cases}', fill: ['x', 'x>0', '0', 'x\\le0'] },
]

const matrix = (rows: number, cols: number) =>
  `\\begin{pmatrix}${Array.from({ length: rows }, () => Array(cols).fill('\\placeholder{}').join('&')).join('\\\\')}\\end{pmatrix}`
export const MATRICES: readonly Insert[] = [[2, 2], [3, 3], [2, 3], [3, 2], [2, 1], [3, 1]].map(([r, c]) => ({ ja: `${r} 行 ${c} 列`, latex: matrix(r, c) }))

/** 行列の囲み（環境の名前） */
const FENCES = [['( )', 'pmatrix'], ['[ ]', 'bmatrix'], ['| | 行列式', 'vmatrix']] as const

export interface FieldActions {
  /** カーソルが行列の中にあるか */
  inMatrix: () => boolean
  editMatrix: (op: 'row+' | 'row-' | 'col+' | 'col-' | 'row^') => void
  setFence: (env: string) => void
  /** 式を入れたことを外へ知らせる */
  changed: () => void
}

export function fieldMenu(el: MathfieldElement, act: FieldActions): MenuItem[] {
  const editable = () => el.isSelectionEditable
  const inMatrix = () => editable() && act.inMatrix()
  const put = ({ ja, latex }: Insert): MenuItem => ({
    label: ja,
    onMenuSelect: () => {
      el.insert(latex, { format: 'latex', selectionMode: 'placeholder', focus: true })
      act.changed()
    },
  })
  const run = (command: 'undo' | 'redo' | 'cutToClipboard' | 'copyToClipboard' | 'pasteFromClipboard' | 'selectAll') => () => {
    el.executeCommand(command)
    if (command === 'undo' || command === 'redo') act.changed()
  }
  return [
    { label: '元に戻す', id: 'undo', keyboardShortcut: 'meta+Z', enabled: () => el.canUndo(), onMenuSelect: run('undo') },
    { label: 'やり直す', id: 'redo', keyboardShortcut: 'meta+Y', enabled: () => el.canRedo(), onMenuSelect: run('redo') },
    { type: 'divider' },
    { label: '切り取り', id: 'cut', keyboardShortcut: 'meta+X', visible: editable, onMenuSelect: run('cutToClipboard') },
    { label: 'コピー（LaTeX）', id: 'copy', keyboardShortcut: 'meta+C', onMenuSelect: run('copyToClipboard') },
    { label: '貼り付け', id: 'paste', keyboardShortcut: 'meta+V', visible: editable, onMenuSelect: run('pasteFromClipboard') },
    { label: 'すべて選ぶ', id: 'select-all', keyboardShortcut: 'meta+A', onMenuSelect: run('selectAll') },
    { type: 'divider' },
    { label: '式を入れる', id: 'insert', visible: editable, submenu: INSERTS.map(put) },
    { label: '行列を入れる', id: 'insert-matrix', visible: editable, submenu: MATRICES.map(put) },
    { type: 'divider' },
    { label: '下に行を足す', id: 'row-after', visible: inMatrix, onMenuSelect: () => act.editMatrix('row+') },
    { label: '上に行を足す', id: 'row-before', visible: inMatrix, onMenuSelect: () => act.editMatrix('row^') },
    { label: '右に列を足す', id: 'col-after', visible: inMatrix, onMenuSelect: () => act.editMatrix('col+') },
    { label: 'この行を消す', id: 'row-delete', visible: inMatrix, onMenuSelect: () => act.editMatrix('row-') },
    { label: 'この列を消す', id: 'col-delete', visible: inMatrix, onMenuSelect: () => act.editMatrix('col-') },
    { label: '行列のかっこ', id: 'fence', visible: inMatrix, submenu: FENCES.map(([label, env]) => ({ label, onMenuSelect: () => act.setFence(env) })) },
  ]
}
