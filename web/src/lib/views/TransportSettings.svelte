<script lang="ts">
  // ベクトル場・座標の微分方程式の行の ⚙（文書 30 の DF7）: 流れの線（流線・粒子の道・出し続けた粒子の線）と、運ばれる領域。
  // 値は item.view に入れる。鍵と既定は core/src/views/transport.rs の頭と同じ。項目は、ほかの項目の値で出し入れしない（docs/ui-layout.md）
  import { untrack } from 'svelte'
  import NumberInput from '../NumberInput.svelte'
  import type { ViewPanelProps } from './panels'
  import { FLOW_DISK } from './flowRow.ts'

  let { item, onView, ask }: ViewPanelProps = $props()

  const chosen = $derived(String(item.view?.flowset ?? ''))
  const value = (key: string, initial: number) => {
    const v = Number(item.view?.[key] ?? initial)
    return Number.isFinite(v) ? v : initial
  }
  const from = $derived(value('flowfrom', 0))

  /** 運ぶ領域に選べる集合の名前（計算エンジンに聞く。欄を開いたとき・さわったときに聞き直す） */
  let names = $state<string[]>([])
  const list = $derived(chosen && chosen !== FLOW_DISK && !names.includes(chosen) ? [...names, chosen] : names)
  async function refresh() {
    try {
      const got = (await ask('transport', 'names')).head.names
      if (Array.isArray(got)) names = got.map(String)
    } catch {
      // まだ計算していない行・止まった Worker: 今の並びのまま
    }
  }
  $effect(() => {
    void item.id
    untrack(refresh)
  })
  /** 名前の見せ方: C0 → C₀ */
  const shown = (n: string) => n.replace(/\d+$/, (d) => [...d].map((c) => '₀₁₂₃₄₅₆₇₈₉'[Number(c)]).join(''))
</script>

<div class="transport" role="group" aria-label="流れの線と、運ばれる領域">
  <label class="check">
    <input type="checkbox" checked={item.view?.flow === true} onchange={(e) => onView({ flow: e.currentTarget.checked || undefined })} />
    流れの線（流線・粒子の道・出し続けた粒子）
  </label>
  <div class="line">
    <span class="label">粒子を出す点 x, y, z</span>
    <NumberInput label="粒子を出す点の x" value={value('flowx', 0)} onChange={(v) => onView({ flowx: v })} />
    <NumberInput label="粒子を出す点の y" value={value('flowy', 0)} onChange={(v) => onView({ flowy: v })} />
    <NumberInput label="粒子を出す点の z（3D 表示だけ）" value={value('flowz', 0)} onChange={(v) => onView({ flowz: v })} />
  </div>
  <div class="sliders">
    <span class="label">領域を運ぶ</span>
    <select value={chosen} aria-label="流れで運ぶ領域" onpointerdown={refresh} onfocus={refresh} onchange={(e) => onView({ flowset: e.currentTarget.value || undefined })}>
      <option value="">なし</option>
      <option value={FLOW_DISK}>丸い領域（中心をつまんで動かす）</option>
      {#each list as n (n)}<option value={n}>集合 {shown(n)}</option>{/each}
    </select>
  </div>
  <div class="line">
    <span class="label">丸い領域の半径</span>
    <NumberInput label="丸い領域の半径" value={value('flowr', 1)} onChange={(v) => onView({ flowr: v > 0 ? v : undefined })} />
  </div>
  <div class="line">
    <span class="label">時刻 t の範囲</span>
    <NumberInput label="時刻の始まり" value={from} onChange={(v) => onView({ flowfrom: v === 0 ? undefined : v })} />
    <span>から</span>
    <NumberInput label="時刻の終わり" value={value('flowto', from + 10)} onChange={(v) => onView({ flowto: v })} />
  </div>
  <p class="hint">式の下の ▶ で時刻が進みます。領域には、名前を付けた平面の集合（A = … の行）も選べます。</p>
</div>

<style>
  .transport {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
  }
</style>
