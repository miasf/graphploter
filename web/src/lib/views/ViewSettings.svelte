<script lang="ts">
  // 分野ごとの見方の ⚙ の差し込み口（文書 25 の FV0b）。「見た目」のタブの下の端に出す: 機能の項目（panels.ts の settings）→ 点を足す → 式の下の欄のスイッチ。
  // 式の下の欄を消すスイッチは、いちばん下（押しても上の項目は動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { panelsOf } from './panels'
  import { frameCount } from './scene'
  import { withPoint } from '../pointInput'
  import { canPutItem } from './partitionText'
  import { hasFeature } from './features'
  import { PANEL_HIDDEN, SOUND_SHOWN } from './settings'

  let {
    item,
    onView,
    ask,
    field,
    addable,
    adding,
    onAddPoints,
    top = false,
  }: ViewPanelProps & {
    /** 図をたたいて点を足せる表示か（xy 平面の 2D） */
    addable?: boolean
    /** 図をたたいて点を足している間か */
    adding?: boolean
    /** 「色」のすぐ下に出す項目（panels.ts の top）だけを出すか */
    top?: boolean
    onAddPoints?: () => void
  } = $props()

  const shown = $derived(panelsOf(item).filter((p) => p.settings && (p.top ?? false) === top))
  /** 点の並びの行か（withPoint が受け取る行だけ） */
  const cut = $derived(hasFeature(item, 'partition') && !item.view?.split && canPutItem(item.latex))
  const list = $derived(!item.param && (cut || withPoint(item.latex, [0, 0]) !== null))
  const hasPanel = $derived(!!item.scene && (frameCount(item.scene) > 1 || item.scene.graphs.length > 0))
  /** 音にできる行か（1 変数の関数・数列） */
  const canHear = $derived(!item.param && hasFeature(item, 'sound'))
</script>

{#if shown.length > 0 || (!top && (list || hasPanel || canHear))}
  <div class="view-settings">
    {#each shown as p (p.feature)}
      {@const Settings = p.settings!}
      <Settings {item} {onView} {ask} {field} />
    {/each}
    {#if !top && list && onAddPoints}
      <div class="sliders">
        <button type="button" class="add" class:on={adding} aria-pressed={adding} disabled={!addable} onclick={onAddPoints}>点を足す</button>
      </div>
      <!-- 文の長さが変わっても、上の項目・ボタンは動かない（下に項目があるので、行の数はどちらも 1 段落） -->
      <p class="hint">{!addable ? 'xy 平面の 2D 表示にすると、図を押して並びに点を追加できます' : adding ? `図を押した位置が${cut ? '分割の点に' : '並びの終わりに'}加わります。もう一度押すと終わります` : `押した後に図の点を選ぶと、その位置が${cut ? '分割の点に' : '並びの終わりに'}加わります`}</p>
    {/if}
    {#if !top && canHear}
      <label class="check">
        <input type="checkbox" checked={item.view?.[SOUND_SHOWN] === true} onchange={(e) => onView({ [SOUND_SHOWN]: e.currentTarget.checked || undefined })} />
        音で聞く（式の下に「聞く」を出す）
      </label>
    {/if}
    {#if !top && hasPanel}
      <label class="check">
        <input type="checkbox" checked={item.view?.[PANEL_HIDDEN] !== true} onchange={(e) => onView({ [PANEL_HIDDEN]: e.currentTarget.checked ? undefined : true })} />
        式の下に ▶ と小さなグラフを出す
      </label>
    {/if}
  </div>
{/if}

<style>
  /* 機能の項目（XxxSettings.svelte）にも同じ見た目を付ける。クラスの名前は式の ⚙ と同じ: 1 行は .sliders（.label・入力・.value）か .check、説明は .hint */
  .view-settings > :global(*) {
    margin-top: 8px;
  }
  .view-settings :global(.sliders) {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: 6px 8px;
  }
  .view-settings :global(.label) {
    font-size: 13px;
  }
  .view-settings :global(.value) {
    font: 12px var(--mono);
    color: var(--muted);
    text-align: right;
  }
  .view-settings :global(.sliders select) {
    grid-column: 2 / -1;
    min-width: 0;
  }
  .view-settings :global(input[type='range']) {
    width: 100%;
    min-width: 0;
  }
  .view-settings :global(.check) {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }
  .view-settings :global(.hint) {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .add {
    justify-self: start;
    padding: 4px 10px;
    border: 1px solid #2d70b3;
    border-radius: 999px;
    background: none;
    color: #2d70b3;
    font-size: 13px;
    cursor: pointer;
  }
  .add.on {
    background: #2d70b3;
    color: #fff;
  }
  .add:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
