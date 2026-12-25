<script lang="ts">
  // 代数の行 K=(B,∧,∨,¬,0,1;E) と、代数で読める行の ⚙ の項目（文書 32 の BA2）: 描く表・ハッセ図・添字の無い ∧・∨・¬ を読む代数。
  // 値は item.view に入れる（onView({ 鍵: 値 })。読む側は core/src/views/algebra.rs の draw・algebra）
  import OrderSettings from './OrderSettings.svelte'
  import type { ViewPanelProps } from './panels'
  import StructureSettings from './StructureSettings.svelte'
  import { structureKind } from './structureKind'

  let props: ViewPanelProps = $props()
  const { item, onView } = $derived(props)

  /** 表の絵のある行（代数の行）か。ほかは、値の ∧・∨ の行 */
  const table = $derived(/^(?:ブール代数|代数|束|半順序|構造|群|可換群) /.test(item.kind ?? ''))
  /** 順序だけで決めた代数 K=(D,≼)。初めの絵がハッセ図 */
  const ordered = $derived(/、順序 .+ から/.test(item.kind ?? ''))
  /** ∧ と ∨ のある代数か（演算 1 つの構造には、順序が無い） */
  const lattice = $derived(!/^(?:構造|群|可換群) /.test(item.kind ?? ''))
  /** 束でない順序には、演算の表が無い */
  const partial = $derived(/^半順序 /.test(item.kind ?? ''))
  const initial = $derived(ordered ? 'hasse' : 'and')
  const draw = $derived(partial ? 'hasse' : String(item.view?.draw ?? initial))
  /** 群・距離・関係などの構造の行（文書 31 の LF6） */
  const structure = $derived(structureKind(item.kind ?? '') !== null)
  /** 絵の無い行（妥当・演算の定義）には、項目が無い */
  const reads = $derived(!/^(?:公理|大きさ|成り立|調べ|値は|演算|代数|束|半順序|含意|剰余類)/.test(item.kind ?? ''))
</script>

{#if structure}
  <StructureSettings {item} {onView} />
{:else if table}
  <label class="row">
    <span class="name">描く表・図</span>
    <select value={draw} disabled={partial} aria-label="描く演算表か図" onchange={(e) => onView({ draw: e.currentTarget.value === initial ? undefined : e.currentTarget.value })}>
      <option value="and">∧ の表</option>
      <option value="or">∨ の表</option>
      <option value="not">¬ の表</option>
      <option value="imp">⇒ の表</option>
      {#if lattice}
        <option value="hasse">ハッセ図</option>
        <option value="impdiff">⇒ の 2 つの定義の違い</option>
      {/if}
    </select>
  </label>
  {#if lattice && draw === 'hasse'}
    <OrderSettings {...props} />
  {/if}
{:else if reads}
  <label class="row">
    <span class="name">読む代数</span>
    <input
      type="text"
      value={String(item.view?.algebra ?? '')}
      placeholder="代数の名前（K など）"
      aria-label="∧・∨・¬ を読む代数"
      onchange={(e) => onView({ algebra: e.currentTarget.value.trim() || undefined })}
    />
  </label>
  <p class="hint">この行の ∧・∨・¬ を、書いた代数の演算で読みます（空欄なら 0 と 1 の演算）。式は変わりません。</p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    flex: 0 0 auto;
    min-width: 6em;
  }
  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
