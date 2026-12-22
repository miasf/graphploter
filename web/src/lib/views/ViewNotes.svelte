<script lang="ts">
  // 分野ごとの見方の、注の行・凡例・ボタン（文書 25 の FV0b）。計算の結果で出入りするので、式の下の説明の欄（ExpressionItem の .status）の中に置く:
  // ▶ と小さなグラフ（ViewPanel.svelte）より下なので、出入りしても押す所は動かない（docs/ui-layout.md）。
  // 誤りのときは、誤りの文の下にボタンだけを出す（「u(x,0) = … を足す」など。Scene.problem）
  import type { PlotItem } from '../types'
  import type { SceneAction } from './scene'
  import { cellCss, cssOf, rgbOf, roleColor } from './sceneColors'

  let { item, onAction }: { item: PlotItem; onAction: (a: SceneAction) => void } = $props()
  const scene = $derived(item.param ? null : (item.scene ?? null))

  /** 凡例: 名前の付いた層と、番号の色の名前 */
  const legend = $derived.by(() => {
    if (!scene) return []
    const row = rgbOf(item.color)
    // 薄い役目も、凡例では地の色に寄せすぎない（白と混ぜた色のまま）
    const css = (role: Parameters<typeof roleColor>[0], tone: number) => cssOf(roleColor(role, tone, row, [0.97, 0.97, 0.96]))
    const seen = new Set<string>()
    const out: { name: string; css: string; dot: boolean }[] = []
    for (const [list, dot] of [[scene.lines, false], [scene.points, true], [scene.fills, true]] as const) {
      for (const l of list) {
        if (!l.name || seen.has(l.name)) continue
        seen.add(l.name)
        out.push({ name: l.name, css: l.values ? '' : css(l.role, l.tone), dot })
      }
    }
    scene.cells?.labels.forEach((name, c) => name && scene.cells!.kind !== 'value' && out.push({ name, css: cellCss(scene.cells!, c), dot: true }))
    return out
  })
</script>

{#if scene}
  {#if !item.error}
    {#each scene.notes as note, n (n)}<p class="note">{note}</p>{/each}
    {#if legend.length > 0}
      <p class="note legend" aria-label="凡例">
        {#each legend as l (l.name)}
          <span class="key"><i class:dot={l.dot} class:ramp={!l.css} style:background={l.css || null}></i>{l.name}</span>
        {/each}
      </p>
    {/if}
  {/if}
  {#if scene.actions.length > 0}
    <p class="actions">
      {#each scene.actions as a, n (n)}
        <!-- 押した瞬間に入力欄からフォーカスが外れると配置が動いて押せなくなるので、フォーカスは動かさない（誤りのボタンと同じ） -->
        <button type="button" class="action" onmousedown={(e) => e.preventDefault()} onclick={() => onAction(a)}>{a.label}</button>
      {/each}
    </p>
  {/if}
{/if}

<style>
  .note {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
  }
  .key {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .key i {
    width: 14px;
    height: 3px;
    border-radius: 2px;
  }
  .key i.dot {
    width: 9px;
    height: 9px;
  }
  .key i.ramp {
    background: linear-gradient(90deg, #1f4df2, #808080, #eb1a1a);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 6px 0 0;
  }
  .action {
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
</style>
