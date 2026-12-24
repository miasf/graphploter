// 分野をまたいでサンプルを探す目印（文書 38 の SG3）。手では付けず、サンプルの中身（次元・表示の仕方・▶・音の行）から決める
import type { Sample, SampleItem } from './samples.ts'
import { sampleRowText } from './sampleChecks.ts'
import { FRAMED } from './samples/framed.ts'
import { SOUND_SHOWN } from './views/settings.ts'

export type Mark = '4次元' | '3D' | '動く' | '音'
/** 絞り込みに出る順 */
export const MARKS: readonly Mark[] = ['4次元', '3D', '動く', '音']
/** 検索の言葉の、ほかの言い方（全角・大文字・カタカナはそろえた後の字） */
const WORDS: Record<Mark, readonly string[]> = {
  '4次元': ['4次元', '四次元', '4d'],
  '3D': ['3d', '3次元', '三次元'],
  '動く': ['動く', 'あにめーしょん'],
  '音': ['音', 'さうんど'],
}
/** 検索の言葉がちょうど目印の名前なら、その目印（「3」や「d」では当てない） */
export const markOf = (term: string): Mark | undefined => MARKS.find((m) => WORDS[m].includes(term))

const framed = new Set(FRAMED)

/** スライダー・回転・断面・移行・積分の図・点の群の、何かの ▶ が開いたとき始まると書いてあるか */
export function playsByItself(s: Sample): boolean {
  const iv = s.integralView
  return s.play !== undefined || s.playIterate === true || s.playLinear === true || s.playLift === true
    || s.view?.play !== undefined || s.view?.playSlice !== undefined || s.slice?.play === true || s.slice?.playTilt === true
    || s.coord?.play === true || iv?.story === true || iv?.play !== undefined
}

/** 立体の画面のまま開いても、平面の上にしか描かない行か、値だけの行か（2D にすると書いていない例から、3D と呼べないものを除く） */
function planar(row: SampleItem): boolean {
  if (row.param !== undefined) return true
  if (row.options?.complexMode !== undefined) return false
  const text = sampleRowText(row)
  // 2 × 2 の行列に付けた名前
  if (/^[A-Z]= ?⟦[^;,]*,[^;,]*;[^;,]*,[^;,]*⟧$/.test(text)) return true
  // ほかの行列・集合・貼り合わせ・図形の命令は、空間に描く
  if (/[⟦⦃ℝℤ∧∂]|@(?!sum\(|prod\(|lim\(|int\()/.test(text)) return false
  // y = f(x)・傾きの場
  if (/^(?:y|[xy]'+)=/.test(text)) return !text.includes('z')
  // 漸化式と初めの値
  if (/^[a-z]_(?:\d+|\(n\+1\))=/.test(text)) return true
  // z・w を使う式と、空間の点 (1, 0, 1)
  if (/[zw]|(?<!@[a-z]*)\([^()]*,[^()]*,/.test(text)) return false
  // 文字の無い値
  if (!/(?<![a-z]|n[CP])[xyruvt](?![a-z])|xy|uv|i[tuvxy]|rho|phi|theta|tau|sigma/.test(text)) return true
  // 複素平面の点・曲線・格子、平面の点（x, y）
  if (/(?<![a-z])i(?![a-z])|i[tuvxy]/.test(text) && !text.includes(',')) return true
  return /^[A-Z]?\([^,]*,[^,]*\)$/.test(text)
}

function opens3d(s: Sample): boolean {
  if (s.flat === true || s.slice || s.coord?.flat === true) return false
  return s.flat === false || s.coord !== undefined || !s.items.every(planar)
}

const cache = new WeakMap<Sample, readonly Mark[]>()
export function marksOf(sample: Sample): readonly Mark[] {
  let marks = cache.get(sample)
  if (!marks) {
    const has: Record<Mark, boolean> = {
      '4次元': (sample.view?.dims ?? sample.dims ?? 3) >= 4,
      '3D': opens3d(sample),
      // 絵のコマは計算エンジンが作るので、式を見ても有無が分からない。全部を流して調べた一覧（samples/framed.ts）を引く
      '動く': playsByItself(sample) || (sample.playFrames === true && framed.has(sample.label)),
      '音': sample.items.some((row) => row.options?.view?.[SOUND_SHOWN] === true),
    }
    marks = MARKS.filter((m) => has[m])
    cache.set(sample, marks)
  }
  return marks
}
