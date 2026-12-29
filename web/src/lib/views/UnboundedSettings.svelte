<script lang="ts">
  // 無限の側の行（文書 42 の ST9）の ⚙: 木の段の数・直積の影の座標と棒の数・番号の道の長さ。
  // 鍵と既定の値は core/src/views/unbounded/（tree.rs の ubdepth・products.rs の ubi, ubj, ubbars・cardinals.rs の ubcount）と同じ。
  // どの項目を出すかは、図の注で決める（行の種類の文は、真偽の文のこともある）
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const notes = $derived((item.scene?.notes ?? []).join('\n'))
  const depth = $derived(Number(/図は (\d+) 段目/.exec(notes)?.[1] ?? 0))
  const bars = $derived(Number(/初めの (\d+) 個の座標の棒/.exec(notes)?.[1] ?? 0))
  const count = $derived(Number(/図は (\d+) 番まで/.exec(notes)?.[1] ?? 0))
  const whole = (key: string, lo: number) => (v: number) => onView({ [key]: v >= lo ? Math.round(v) : undefined })
</script>

{#if depth > 0}
  <label class="line">
    <span class="label">木の段の数</span>
    <input type="range" min="1" max="11" step="1" value={Number(view.ubdepth ?? depth)} oninput={(e) => whole('ubdepth', 1)(Number(e.currentTarget.value))} />
    <span class="value">{depth}</span>
  </label>
{/if}
{#if bars > 0}
  <div class="line">
    <span class="label">射影に使う座標</span>
    <NumberInput label="射影の横の座標" value={Number(view.ubi ?? 1)} onChange={whole('ubi', 1)} />
    <NumberInput label="射影の縦の座標" value={Number(view.ubj ?? 2)} onChange={whole('ubj', 1)} />
  </div>
  <div class="line">
    <span class="label">棒の数</span>
    <NumberInput label="棒の数" value={bars} onChange={whole('ubbars', 3)} />
  </div>
{/if}
{#if count > 0}
  <div class="line">
    <span class="label">番号の数</span>
    <NumberInput label="番号の数" value={Number(view.ubcount ?? 25)} onChange={whole('ubcount', 2)} />
  </div>
{/if}

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }
  .label {
    min-width: 7em;
  }
  .value {
    min-width: 2ch;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  input[type='range'] {
    flex: 1;
    min-width: 0;
  }
</style>
