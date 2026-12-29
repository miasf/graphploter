<script lang="ts">
  import type { SavedItem } from './persist'
  import type { PlotItem } from './types'
  import { SAMPLE_GROUPS, type Sample } from './samples'
  import { MARKS, marksOf } from './sampleMarks'
  import { inCategory, matches, type Category } from './sampleSearch'
  import { loadOpened, saveOpened } from './sampleOpened'
  import { newId } from './library'
  import { exportShelf, importShelf, loadShelf, saveShelf, shelfKey, toSample, type Entry, type UserSample } from './sampleShelf'

  let { onAdd, onRegisterAll, restoreOptions, keepRange, onKeepRange }: {
    keepRange: boolean
    onKeepRange: (on: boolean) => void
    onAdd: (sample: Sample) => void
    onRegisterAll: () => void
    restoreOptions: (item: SavedItem) => Partial<PlotItem>
  } = $props()
  const personal = '自分のサンプル'
  let query = $state('')
  /** 絞り込み: '' は全部、'目印:音'・'分野:線型代数'・'欄:行列式' */
  let category = $state<Category>('')
  let editing = $state(false)
  let entries = $state.raw<Entry[]>([])
  let error = $state('')
  let file = $state<HTMLInputElement>()
  let opened = $state<string[]>(loadOpened(localStorage) ?? [personal])

  function reload() {
    try {
      entries = loadShelf()
      error = ''
    } catch {
      error = '自分のサンプルを読み取れないため、保存を停止しています。'
    }
  }
  reload()

  function commit(next: Entry[]) {
    if (error || !saveShelf(next)) {
      alert(error || '保存できません。ブラウザの空き容量や保存の許可を確認してください。')
      return false
    }
    entries = next
    return true
  }

  export function register(data: Omit<UserSample, 'id' | 'created'>) {
    const label = prompt('サンプルの名前', data.label)?.trim()
    if (!label) return
    const raw = { ...data, label, id: newId(), created: Date.now() }
    const [entry] = importShelf(exportShelf([raw]), entries)
    if ('reason' in entry) return alert(entry.reason)
    if (commit([...entries, entry])) {
      query = category = ''
      remember(personal, true)
    }
  }

  function rename(entry: UserSample) {
    const label = prompt('サンプルの名前', entry.label)?.trim()
    if (label) commit(entries.map(e => e === entry ? { ...entry, label } : e))
  }
  function remove(entry: Entry) {
    if (confirm('「' + entry.label + '」を自分のサンプルから削除しますか？'))
      commit(entries.filter(e => e !== entry))
  }
  function move(index: number, delta: number) {
    const next = [...entries]
    const [entry] = next.splice(index, 1)
    next.splice(index + delta, 0, entry)
    commit(next)
  }
  function download() {
    const a = document.createElement('a')
    a.href = URL.createObjectURL(new Blob([exportShelf(entries)], { type: 'application/json' }))
    a.download = 'graphploter-samples.json'
    a.click()
    setTimeout(() => URL.revokeObjectURL(a.href), 1000)
  }
  async function upload() {
    if (!file) return
    const source = file.files?.[0]
    file.value = ''
    if (!source) return
    try {
      const added = importShelf(await source.text(), entries)
      if (commit([...entries, ...added])) query = category = ''
    } catch {
      alert('読み込めません。サンプルを書き出した JSON ファイルを選んでください。')
    }
  }

  /** 絞り込みの選択肢（分野 → 欄） */
  const fields = [...new Set(SAMPLE_GROUPS.map(g => g.field))]
    .map(field => ({ field, titles: SAMPLE_GROUPS.filter(g => g.field === field).map(g => g.title) }))
  const filtering = $derived(Boolean(query.trim() || category))
  // 一覧の途中で検索し直したとき、検索窓を固定したまま最初の結果を見せる。
  function showFirst(event: Event) {
    const filters = (event.currentTarget as HTMLElement).closest('.filters')!
    const heading = filters.previousElementSibling!
    const offset = heading.getBoundingClientRect().bottom - filters.getBoundingClientRect().top
    if (offset < 0) filters.closest('.panel-body')?.scrollBy(0, offset)
  }

  function remember(title: string, open: boolean) {
    if (filtering || opened.includes(title) === open) return
    opened = open ? [...opened, title] : opened.filter(t => t !== title)
    saveOpened(localStorage, opened)
  }
  const mine = $derived(entries.filter(e => !category && matches(query, e.label, personal, 'items' in e ? e.items : [])))
  const groups = $derived(SAMPLE_GROUPS
    .map(({ title, field, samples }) => ({
      title, field,
      samples: samples.filter(sample => inCategory(category, field, title, () => marksOf(sample))
        && matches(query, sample.label, field + ' ' + title, sample.items, () => marksOf(sample))),
    }))
    .filter(group => group.samples.length))
  const visibleFields = $derived([...new Set(groups.map(g => g.field))].map(field => {
    const children = groups.filter(g => g.field === field)
    return { field, children, count: children.reduce((sum, g) => sum + g.samples.length, 0) }
  }))
  const count = $derived(groups.reduce((sum, group) => sum + group.samples.length, mine.length))
</script>

<svelte:window onstorage={e => { if (!e.key || e.key === shelfKey) reload() }} />

<details class="samples" open>
  <summary>サンプル<span role="status">{count} 件</span></summary>
  <div class="filters">
    <label>
      <svg aria-hidden="true" viewBox="0 0 20 20">
        <circle cx="8" cy="8" r="5.5" /><path d="m12 12 5 5" />
      </svg>
      <input type="search" bind:value={query} oninput={showFirst} placeholder="名前・式で検索" aria-label="サンプルを検索" />
    </label>
    <select bind:value={category} onchange={showFirst} aria-label="分野・欄・目印で絞り込む">
      <option value="">全分野</option>
      <optgroup label="目印（分野をまたぐ）">
        {#each MARKS as mark}
          <option value="目印:{mark}">{mark}</option>
        {/each}
      </optgroup>
      {#each fields as { field, titles }}
        <optgroup label={field}>
          <option value="分野:{field}">{field} の全部</option>
          {#each titles as title}
            <option value="欄:{title}">{title}</option>
          {/each}
        </optgroup>
      {/each}
    </select>
  </div>
  <label class="keep" title="入れると、サンプルを開いても今の表示範囲のまま。開いた直後に入れると、開く前の範囲へ戻る">
    <input type="checkbox" checked={keepRange} onchange={e => onKeepRange(e.currentTarget.checked)} />
    表示範囲を変えない
  </label>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if !filtering || mine.length}
    <details class="personal" open={filtering || opened.includes(personal)}
      ontoggle={e => remember(personal, e.currentTarget.open)}>
      <summary>{personal}<span>{mine.length}</span></summary>
      <div class="manage">
        <button onclick={onRegisterAll}>＋ 今の式をすべて登録</button>
        <button aria-pressed={editing} onclick={() => editing = !editing}>{editing ? '完了' : '✎ 編集'}</button>
      </div>
      {#if editing}
        <div class="manage">
          <button onclick={download} disabled={!entries.length}>書き出し</button>
          <button onclick={() => file?.click()}>読み込み</button>
          <input hidden type="file" accept=".json,application/json" bind:this={file} onchange={upload} />
        </div>
      {/if}
      {#each mine as entry (entry)}
        {@const i = entries.indexOf(entry)}
        <div class="saved">
          {#if 'reason' in entry}
            <button class="broken" onclick={() => alert(entry.reason)}>壊れたサンプル　{entry.label}</button>
            <button onclick={() => remove(entry)}>削除</button>
          {:else}
            <button class="star" onclick={() => onAdd(toSample(entry, restoreOptions))}>★ {entry.label}</button>
            {#if editing}
              <button onclick={() => rename(entry)}>名前変更</button>
              <button disabled={filtering || !i} aria-label="上へ" onclick={() => move(i, -1)}>↑</button>
              <button disabled={filtering || i === entries.length - 1} aria-label="下へ" onclick={() => move(i, 1)}>↓</button>
              <button onclick={() => remove(entry)}>削除</button>
            {/if}
          {/if}
        </div>
      {/each}
    </details>
  {/if}
  {#each visibleFields as { field, children, count: fieldCount } (field)}
    <details class="field" open={filtering || opened.includes(field)} ontoggle={e => remember(field, e.currentTarget.open)}>
      <summary>{field}<span>{fieldCount}</span></summary>
      {#each children as group (group.title)}
        <details class="sample-group" open={filtering || opened.includes(group.title)} ontoggle={e => remember(group.title, e.currentTarget.open)}>
          <summary>{group.title}<span>{group.samples.length}</span></summary>
          {#each group.samples as sample (sample.label)}
            <button class="chip" onclick={() => onAdd(sample)}>
              <span>{sample.label}</span>
              <svg aria-hidden="true" viewBox="0 0 20 20"><path d="M3 10h14M10 3v14" /></svg>
            </button>
          {/each}
        </details>
      {/each}
    </details>
  {/each}
  {#if !count && filtering}
    <p>見つかりません。</p>
    <button class="reset" onclick={() => { query = ''; category = '' }}>絞り込みを解除</button>
  {/if}
</details>

<style>
  .samples {
    margin: 12px 16px 24px;
    font-size: 13px;
  }
  summary {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 0;
    font-size: 14px;
    font-weight: 650;
    cursor: pointer;
  }
  summary::-webkit-details-marker { display: none }
  summary::before {
    content: '';
    width: 6px;
    height: 6px;
    border: solid currentColor;
    border-width: 0 1.5px 1.5px 0;
    transform: rotate(-45deg);
    margin: 0 3px;
  }
  details[open] > summary::before { transform: translateY(-2px) rotate(45deg) }
  summary span {
    margin-left: auto;
    color: var(--muted);
    font: 12px var(--sans);
    font-variant-numeric: tabular-nums;
  }
  .filters {
    display: grid;
    grid-template-columns: 1fr 34%;
    gap: 8px;
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--panel);
    padding: 5px 0;
  }
  label { position: relative; min-width: 0 }
  label svg { position: absolute; left: 10px; top: 11px; pointer-events: none }
  input, select {
    width: 100%;
    height: 38px;
    padding: 0 8px;
    border-radius: 5px;
    border: 1px solid var(--border-strong);
    color: inherit;
    background: var(--panel);
    font: inherit;
    text-overflow: ellipsis;
  }
  input { padding-left: 32px }
  .keep { display: flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 6px; cursor: pointer }
  .keep input { width: 16px; height: 16px; margin: 0; padding: 0; accent-color: var(--ink) }
  input::placeholder { color: var(--muted) }
  @media (pointer: coarse) {
    input, select { font-size: 16px }
  }
  svg {
    width: 16px;
    height: 16px;
    flex: none;
    stroke: var(--muted);
    stroke-width: 1.6;
    fill: none;
    stroke-linecap: round;
  }
  /* 絞り込みで結果が 0 件になっても、固定した検索欄を押し下げない。 */
  .samples[open] { min-height: calc(100% + 42px); overflow-anchor: none }
  .samples :is(summary, button) { scroll-margin-top: 50px }
  .field, .personal { border-bottom: 1px solid var(--border) }
  .field > summary, .personal > summary { min-height: 44px; padding-inline: 6px }
  .personal > summary, .star { color: var(--ink) }
  .sample-group { margin-left: 14px }
  .sample-group summary {
    font-size: 13px;
    padding: 9px 6px;
    background: var(--gutter);
    border-bottom: 1px solid var(--panel);
  }
  .manage, .saved { display: flex; gap: 4px; margin-bottom: 6px; flex-wrap: wrap }
  .manage button, .saved button {
    width: auto;
    min-height: 36px;
    padding: 6px 9px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
  }
  .manage button:first-child { flex: 1 }
  .saved .star, .saved .broken { flex: 1 0 100% }
  .broken, button:disabled { color: var(--muted) }
  button:disabled { opacity: 0.55; cursor: default }
  summary:hover { background: var(--hover) }
  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 42px;
    padding: 9px 8px;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--border);
    cursor: pointer;
    text-align: left;
    font: inherit;
    color: inherit;
    overflow-wrap: anywhere;
  }
  button:is(:hover, :focus-visible) {
    background: var(--hover);
    color: var(--ink);
  }
  button:is(:hover, :focus-visible) svg { stroke: currentColor }
  .reset { color: var(--ink); text-decoration: underline }
  :focus-visible { outline: 2px solid var(--ink); outline-offset: -2px }
</style>
