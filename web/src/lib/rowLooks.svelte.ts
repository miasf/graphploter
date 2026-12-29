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

/** `fallback` は、まだ選んでいないときの値。行の外（見本の画面など）では、その場だけの状態 */
export function keptLook<T extends LookValue | undefined>(key: string, fallback: T): Kept<T> {
  const row = getContext<Access | undefined>(KEY)
  let own = $state<T>(fallback)
  return {
    get value() {
      return row ? ((row.get()?.[key] as T | undefined) ?? fallback) : own
    },
    set value(v: T) {
      if (row) row.put(key, v)
      else own = v
    },
  }
}
