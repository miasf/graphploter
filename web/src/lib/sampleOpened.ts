// サンプルの一覧で開いている分野・欄の記憶（SampleBrowser.svelte）。分け直し（文書 38）の前の題名で覚えていたら、新しい題名に読み替えて書き戻す
import { OLD_SAMPLE_GROUPS } from './samples.ts'
import { renameOpened } from './samples/placement.ts'

export const openKey = 'graphploter:sampleOpen'
type Store = Pick<Storage, 'getItem' | 'setItem'>

/** 覚えた題名。まだ何も覚えていない・読めないときは null（書き戻さない） */
export function loadOpened(store: Store): string[] | null {
  try {
    const saved: unknown = JSON.parse(store.getItem(openKey) ?? 'null')
    if (!Array.isArray(saved)) return null
    const names = saved.filter((name) => typeof name === 'string')
    const opened = renameOpened(names, OLD_SAMPLE_GROUPS)
    if (JSON.stringify(opened) !== JSON.stringify(saved)) saveOpened(store, opened)
    return opened
  } catch {
    return null
  }
}

/** 保存できない環境では、この画面だけで保つ */
export function saveOpened(store: Store, opened: readonly string[]) {
  try { store.setItem(openKey, JSON.stringify(opened)) } catch { /* この画面だけで保持 */ }
}
