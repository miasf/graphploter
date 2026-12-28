<script lang="ts">
  // 表示範囲を式・球などの形で決めているとき、奥行きをまとめる図（合計・最大・深さ）が形の外を数えないように、縁までの距離の格子を頼んで Viewer に渡す。
  // 何も出さない部品。形があり、その見せ方の行があるときだけ App が置く（../sight.ts）
  import { onDestroy, untrack } from 'svelte'
  import type { Viewer } from '../Viewer'
  import type { Domain, PlotItem, PlotRequest } from '../types'
  import { askView } from '../plotClient'
  import { maskArgs } from '../sight'

  let { rows, viewer, box, rev, base }: { rows: PlotItem[]; viewer: Viewer; box: Domain; rev: number; base: (item: PlotItem) => PlotRequest | null } = $props()

  const N = 64
  const keys = new Map<number, string>()
  let gone = false
  async function ask(row: PlotItem) {
    const b = base(row)
    if (!b?.region || b.coord) return void (keys.delete(row.id), viewer.setSightMask(row.id, null))
    const args = maskArgs(N, box, b)
    const key = JSON.stringify([args, b.params, b.definitions])
    if (keys.get(row.id) === key) return
    keys.set(row.id, key)
    try {
      const { data } = await askView(b, 'sightmask', args)
      if (!gone && keys.get(row.id) === key) viewer.setSightMask(row.id, { data, n: N })
    } catch {
      // 読めない範囲の式: 本体の図も切っていない（理由は表示範囲の欄に出る）
      if (!gone) viewer.setSightMask(row.id, null)
    }
  }
  $effect(() => {
    void [box.xmin, box.xmax, box.ymin, box.ymax, box.zmin, box.zmax, rev]
    const now = rows
    untrack(() => {
      for (const id of [...keys.keys()]) if (!now.some((r) => r.id === id)) (keys.delete(id), viewer.setSightMask(id, null))
      now.forEach((r) => void ask(r))
    })
  })
  onDestroy(() => {
    gone = true
    for (const id of keys.keys()) viewer.setSightMask(id, null)
  })
</script>
