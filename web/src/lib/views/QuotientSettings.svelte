<script lang="ts">
  // 商の行（群で割った商は文書 27 の NQ2、同一視で割った商は NQ3）の ⚙ の項目: 見方・強調する点 a・ℤ/nℤ の +k の矢印・ℚ の分母の上限
  // 割る側が詰まった商（ℝ/ℚ。NQ5）は、見方が元の点だけで、点 a は 2 つ目の類の代表
  // 鍵と既定の値は core/src/views/quotient.rs（view・a・step・q。曲線の行は quotient/trace.rs の t0・t1）と同じ。選んでも項目の位置が動かないよう、使えない項目は薄くするだけにする
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const view = $derived(item.view ?? {})
  const kind = $derived(item.kind ?? '')
  /** 商の上の曲線の行 [(t, kt)]_X（文書 27 の NQ4） */
  const curve = $derived(/^\[.*\] の(?:直線|曲線)（/.test(kind))
  /** 類の行・2 つの類の距離の行（点は行に書いてある） */
  const point = $derived(curve || /の類（|^(?:同じ|違う)類|^d\(\[/.test(kind))
  const clock = $derived(/円周の上の点/.test(kind) && !point)
  /** 商でない S^n・D^n の行（見方は無い） */
  const plain = $derived(/^[SD][¹²]（/.test(kind))
  /** 割る側が詰まった商（基本の領域も貼った形も無い） */
  const dense = $derived(/割る側が詰まっている商|数直線に詰まっている/.test(kind))
  /** 有限集合を関係で割った商 X/∼（core/src/views/quotient/groups.rs の lay・pick） */
  const finite = $derived(/^商 .*個の類）/.test(kind))
  const picked = $derived(item.view?.pick !== undefined)
  const rational = $derived(/有理数の点/.test(kind) && !point)
</script>

{#if finite}
<div class="quotient">
  <label class="line">
    <span class="name">図</span>
    <select value={String(view.lay ?? '')} aria-label="有限集合の商の図" onchange={(e) => onView({ lay: e.currentTarget.value || undefined })}>
      <option value="">自動（文字の元は囲み、数は元の場所）</option>
      <option value="group">類ごとに囲む</option>
      <option value="line">元の場所のまま（数直線・平面）</option>
    </select>
  </label>
  <div class="line">
    <span class="name">押した点</span>
    <button type="button" disabled={!picked} onclick={() => onView({ pick: undefined })}>線を戻す</button>
  </div>
  <p class="hint">点を押すと、その元と関係のある元だけに線が出ます。</p>
</div>
{:else}
<div class="quotient">
  <label class="line">
    <span class="name">見方</span>
    <select value={String(view.view ?? '')} disabled={plain || dense} onchange={(e) => onView({ view: e.currentTarget.value || undefined })}>
      <option value="">貼った形（円・トーラスなど）</option>
      <option value="domain">基本の領域（貼る前）</option>
      <option value="cover">元の点（割る前）</option>
    </select>
  </label>
  {#if point}
    <p class="hint">同じ図に商の行があれば、その行の見方に合わせます</p>
    {#if curve}
      {#each [['t0', 't の始まり'], ['t1', 't の終わり']] as const as [key, name] (key)}
        <label class="line">
          <span class="name">{name}</span>
          <input
            type="text"
            value={String(view[key] ?? '')}
            placeholder="自動。数かスライダーの名前"
            onchange={(e) => onView({ [key]: e.currentTarget.value.trim() || undefined })}
          />
        </label>
      {/each}
    {/if}
  {:else}
    <label class="line">
      <span class="name">点 a の類</span>
      <input
        type="text"
        value={String(view.a ?? '')}
        placeholder="例: 1/4・(1/4, 0)・スライダーの名前"
        disabled={plain}
        onchange={(e) => onView({ a: e.currentTarget.value.trim() || undefined })}
      />
    </label>
    <label class="line">
      <span class="name">+k の矢印</span>
      <input
        type="text"
        value={String(view.step ?? '')}
        placeholder="ℤ/nℤ だけ。数かスライダーの名前"
        disabled={!clock}
        onchange={(e) => onView({ step: e.currentTarget.value.trim() || undefined })}
      />
    </label>
    {#if rational || dense}
      <div class="line">
        <span class="name">{rational ? '分母' : '分母・係数'}の上限（0 は自動）</span>
        <NumberInput label="分母・係数の上限" value={Number(view.q ?? 0)} onChange={(v) => onView({ q: v >= 1 ? Math.floor(v) : undefined })} />
      </div>
    {/if}
  {/if}
</div>
{/if}

<style>
  .quotient {
    display: grid;
    gap: 6px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
  }

  .name {
    flex: 0 0 6em;
  }

  .line select,
  .line input[type='text'] {
    flex: 1 1 0;
    min-width: 0;
  }

  .line:has(:disabled) {
    opacity: 0.5;
  }
</style>
