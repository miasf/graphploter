<script lang="ts">
  // べき級数の収束円と部分和の ⚙（文書 33 の TS4）: 入り切り・項の数・見る所・調べる点。
  // 値は item.view に入れる。鍵と既定は core/src/views/disc.rs と同じ。入り切りのスイッチはいちばん上で、項目はその下に出る（docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { DISC_ON, DISC_TERMS, DRAWS, onPlane, PLACES } from './disc'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = $derived(item.view?.[DISC_ON] === true)
  const num = (key: string, fallback: number) => {
    const v = Number(item.view?.[key] ?? fallback)
    return Number.isFinite(v) ? v : fallback
  }
  const terms = $derived(num('psn', DISC_TERMS))
  const degrees = $derived(num('psdeg', 0))
  const plane = $derived(onPlane(item))
  const arc = $derived(item.view?.psarc === true)
  /** 欄に式（スライダーの名前）を書いてあれば、棒では動かさない */
  const bound = (key: string) => item.fieldExprs?.[`view.${key}`] !== undefined
  const TITLE = '欄に式を書いています（欄に数を書くと式が外れます）'
</script>

<label class="check">
  <input type="checkbox" checked={on} onchange={(e) => onView({ [DISC_ON]: e.currentTarget.checked || undefined })} />
  べき級数の収束円と部分和
</label>
{#if on}
  <label class="check">
    <input type="checkbox" checked={item.view?.psband === true} onchange={(e) => onView({ psband: e.currentTarget.checked || undefined })} />
    収束する範囲を塗る（部分和は、重ねるまで描かない）
  </label>
  <div class="row">
    <span class="name">項の数 N</span>
    <input
      type="range"
      min="1"
      max={Math.max(40, terms)}
      step="1"
      value={terms}
      disabled={bound('psn')}
      title={bound('psn') ? TITLE : undefined}
      aria-label="部分和の項の数 N"
      oninput={(e) => onView({ psn: e.currentTarget.valueAsNumber })}
    />
    <EditableValue chars={5} value={terms} label="部分和の項の数 N（1 以上の整数）" onChange={(v) => v >= 1 && onView({ psn: Math.round(v) })} {...field('view.psn')} />
  </div>
  <label class="row">
    <span class="name">見る所</span>
    <select value={String(item.view?.psplane ?? '')} onchange={(e) => onView({ psplane: e.currentTarget.value || undefined })}>
      {#each PLACES as [key, name] (key)}
        <option value={key}>{name}</option>
      {/each}
    </select>
  </label>
  <!-- 複素平面の見方では薄くするだけ -->
  <label class="row" class:off={plane}>
    <span class="name">描く曲線</span>
    <select value={item.view?.psdraw === 'both' ? '' : String(item.view?.psdraw ?? '')} disabled={plane} onchange={(e) => onView({ psdraw: e.currentTarget.value || (item.view?.psband ? 'both' : undefined) })}>
      {#each DRAWS as [key, name] (key)}
        <option value={key}>{name}</option>
      {/each}
    </select>
  </label>
  <!-- 数直線の見方では薄くするだけ（行を出し入れしない） -->
  <label class="check" class:off={!plane}>
    <input type="checkbox" checked={arc} disabled={!plane} onchange={(e) => onView({ psarc: e.currentTarget.checked || undefined })} />
    調べる点 z₀ を円の周の上に置く
  </label>
  <div class="row" class:off={!plane || !arc}>
    <span class="name">z₀ の向き（°）</span>
    <input
      type="range"
      min="0"
      max="360"
      step="15"
      value={degrees}
      disabled={!plane || !arc || bound('psdeg')}
      title={bound('psdeg') ? TITLE : undefined}
      aria-label="円の周の上の点の向き（度）"
      oninput={(e) => onView({ psdeg: e.currentTarget.valueAsNumber })}
    />
    <EditableValue chars={5} value={degrees} label="円の周の上の点の向き（度。中心から右が 0、上が 90）" disabled={!plane || !arc} onChange={(v) => onView({ psdeg: v })} {...field('view.psdeg')} />
  </div>
  <p class="hint">
    式の下の ▶ で項を 1 つずつ増やせます。複素平面では、色が部分和の大きさ |S_N(z)|、線が調べる点での S₁, S₂, … の動き。周の線が切れていれば、周の上は全部発散（注意の色なら、確かめられない点がある）
  </p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 7em;
  }

  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.75;
  }

  .off {
    opacity: 0.5;
  }
</style>
