<script lang="ts">
  // リーマン和の ⚙ の項目（文書 28 の RL4・RL9）: 短冊（2 重なら柱、面なら小片）・上の和と下の和の帯・小さなグラフ・矢印
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/riemann/draw.rs・riemann/pieces/draw.rs と同じ。
  // どの行でも同じ項目を同じ所に出す（使えないものは薄くする。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 任意の代表点の行は、帯が初めから入 */
  const any = $derived(/^任意の代表点/.test(item.kind ?? ''))
  const on = (key: string, usual: boolean) => (typeof item.view?.[key] === 'boolean' ? (item.view[key] as boolean) : usual)
  /** 関数を書いていない和（「短冊を描く」を押した行）は、小さなグラフが初めは切 */
  const suggested = $derived(!!item.scene?.actions.some((a) => a.label === '短冊を消す'))
  /** 線の色が値を表す図（2D の線積分）では、代表点の印は初めは切 */
  const coloured = $derived(!!item.scene?.lines.some((l) => l.name.startsWith('弦（色')))
  /** 絵の無い行（リーマン和とも読めると勧めているだけ・極限の行） */
  const blank = $derived(!!item.scene && item.scene.fills.length === 0 && on('bars', true) && item.scene.graphs.length === 0)
  /** 1 変数の和の 1 項の形（core/src/views/riemann/solid.rs の SHAPES と同じ鍵） */
  const SHAPES = [
    ['', '短冊'],
    ['disk', '円板・輪（回転体。切り口の面積が f）'],
    ['shell', '筒（バームクーヘン。y 軸のまわり）'],
    ['square', '切り口が正方形の板'],
    ['triangle', '切り口が正三角形の板'],
    ['half', '切り口が半円の板'],
    ['sector', '扇形（極座標。f = r²/2）'],
  ]
  const shape = $derived(String(item.view?.shape ?? ''))
  /** 2 重・線・面などの和（小片の形は図形で決まる） */
  const many = $derived(/重の[^。]*和|曲線の上の|曲線に沿った|曲面(?:の上|を通り)|写した升|次元の|スティルチェス/.test([item.kind ?? '', ...(item.scene?.notes ?? [])].join(' ')))
</script>

{#snippet check(key: string, label: string, usual: boolean)}
  <label class="row" class:off={blank}>
    <input type="checkbox" checked={on(key, usual)} disabled={blank} onchange={(e) => onView({ [key]: e.currentTarget.checked === usual ? undefined : e.currentTarget.checked })} />
    {label}
  </label>
{/snippet}

<div class="shape" class:off={blank || many}>
  <label class="row">
    <span class="name">小片の形</span>
    <select value={shape} disabled={blank || many} onchange={(e) => onView({ shape: e.currentTarget.value || undefined })}>
      {#each SHAPES as [value, name] (value)}
        <option {value}>{name}</option>
      {/each}
    </select>
  </label>
  <label class="row" class:off={shape !== 'disk' && !blank && !many}>
    <span class="name">輪の内側の半径</span>
    <input type="text" value={String(item.view?.hole ?? '')} placeholder="0（穴なし）。例: x^2・g(x)" disabled={blank || many || shape !== 'disk'} onchange={(e) => onView({ hole: e.currentTarget.value.trim() || undefined })} />
  </label>
</div>
{@render check('bars', '短冊・柱・小片を描く', true)}
{@render check('points', '代表点の印', !coloured)}
{@render check('band', '下の和から上の和までの帯（1 変数の和）', any)}
{@render check('graph', '幅 |Δ| を細かくしたときの小さなグラフ', !suggested)}
{@render check('arrows', '場・法線の矢印（線積分・流束の和）', true)}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .shape {
    display: grid;
    grid-template-columns: minmax(0, 1fr); /* 長い選択肢で、幅の狭い欄からはみ出さない */
  }

  .name {
    flex: 0 0 7em;
  }

  .row select,
  .row input[type='text'] {
    flex: 1 1 0;
    min-width: 0;
  }

  .off {
    opacity: 0.5;
  }
</style>
