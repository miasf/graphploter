// 順序と履歴の展開（core/src/views/histories.rs）の、開く・閉じるボタンの見分け
import type { SceneAction, SceneData } from './scene'

type SetAction = Extract<SceneAction, { set: [string, string] }>

/** 開く・閉じるを決める設定の鍵 */
const OPEN = 'exopen'

export const isExpansionToggle = (a: SceneAction): a is SetAction => 'set' in a && a.set[0] === OPEN

/** 絵に付いた、展開の図を開く・閉じるボタン（無ければ null） */
export const expansionToggle = (scene: SceneData | null | undefined): SetAction | null => scene?.actions.find(isExpansionToggle) ?? null
