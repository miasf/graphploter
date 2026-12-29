// 式の下の欄の見た目を、行と一緒に保存する状態にする（表と検査は rowLook.ts）。
// 行（ExpressionItem.svelte）が provideLooks で置き、中の部品は keptLook で $state の代わりに使う: `const open = keptLook('lesson.open', false)`・`open.value`
import { getContext, setContext } from 'svelte'
import type { LookValue, RowLooks } from './rowLook'

const KEY = Symbol('row looks')
interface Access { get: () => RowLooks | undefined; put: (key: string, v: LookValue | undefined) => void }

export function provideLooks(access: Access) {
  setContext(KEY, access)
}

export interface Kept<T> { value: T }
/** 始めの値から決めた型を、その種類の全部に広げる（0 → number）。文字の選択肢はそのまま */
type Wide<T> = T extends number ? number : T extends boolean ? boolean : T

/** `fallback` は、まだ選んでいないときの値。行の外（見本の画面など）では、その場だけの状態 */
export function keptLook<T extends LookValue | undefined>(key: string, fallback: T): Kept<Wide<T>>
export function keptLook(key: string, fallback: LookValue | undefined): Kept<LookValue | undefined> {
  const row = getContext<Access | undefined>(KEY)
  let own = $state(fallback)
  return {
    get value() {
      return row ? (row.get()?.[key] ?? fallback) : own
    },
    set value(v) {
      if (row) row.put(key, v)
      else own = v
    },
  }
}
