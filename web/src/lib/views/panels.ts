// 分野ごとの見方の、⚙ の項目と式の下の欄の表（文書 25）。FV0b の ViewSettings・ViewPanel が、行ごとに `panelsOf(item)` を並べて出す。
// 自分の行はもうあるので、機能の作業者は `views/<機能>Settings.svelte` の中身だけを書く（このファイルは触らない）。
// どの行に出すかは features.ts の hasFeature（描いた機能は計算エンジンが知らせる）
import type { Component } from 'svelte'
import type { PlotItem } from '../types'
import type { ViewAnswer } from '../plotClient'
import type { ItemFieldProps } from '../fieldExprs'
import { hasFeature, type ViewFeature } from './features.ts'
import ActSettings from './ActSettings.svelte'
import AntiderivativesSettings from './AntiderivativesSettings.svelte'
import AmoebasSettings from './AmoebasSettings.svelte'
import BandsSettings from './BandsSettings.svelte'
import CellsSettings from './CellsSettings.svelte'
import PermutationSettings from './PermutationSettings.svelte'
import ChainSettings from './ChainSettings.svelte'
import ChoiceSettings from './ChoiceSettings.svelte'
import ConditionsPanel from './ConditionsPanel.svelte'
import ConstructSettings from './ConstructSettings.svelte'
import ConvergencePanel from './ConvergencePanel.svelte'
import ConvergenceSettings from './ConvergenceSettings.svelte'
import ConvexityPanel from './ConvexityPanel.svelte'
import ConvexitySettings from './ConvexitySettings.svelte'
import DarbouxSettings from './DarbouxSettings.svelte'
import DataSettings from './DataSettings.svelte'
import DiscSettings from './DiscSettings.svelte'
import LessonSettings from './LessonSettings.svelte'
import PolynomialSettings from './PolynomialSettings.svelte'
import MotionSettings from './MotionSettings.svelte'
import EliminationPanel from './EliminationPanel.svelte'
import EliminationSettings from './EliminationSettings.svelte'
import EvidenceSettings from './EvidenceSettings.svelte'
import PartialSumsPanel from './PartialSumsPanel.svelte'
import PartialSumsSettings from './PartialSumsSettings.svelte'
import EvolveSettings from './EvolveSettings.svelte'
import ExpansionPanel from './ExpansionPanel.svelte'
import ExpansionSettings from './ExpansionSettings.svelte'
import FamilySettings from './FamilySettings.svelte'
import FrameSettings from './FrameSettings.svelte'
import GridSettings from './GridSettings.svelte'
import JointSettings from './JointSettings.svelte'
import JumpsSettings from './JumpsSettings.svelte'
import KernelSettings from './KernelSettings.svelte'
import LinesSettings from './LinesSettings.svelte'
import ImagePanePanel from './ImagePanePanel.svelte'
import ImagePaneSettings from './ImagePaneSettings.svelte'
import MeasureSettings from './MeasureSettings.svelte'
import NeighborhoodSettings from './NeighborhoodSettings.svelte'
import NetlimitSettings from './NetlimitSettings.svelte'
import NumbersSettings from './NumbersSettings.svelte'
import PartitionSettings from './PartitionSettings.svelte'
import PlaneTransformPanel from './PlaneTransformPanel.svelte'
import PlaneTransformSettings from './PlaneTransformSettings.svelte'
import QuotientSettings from './QuotientSettings.svelte'
import RandomSettings from './RandomSettings.svelte'
import RiemannSettings from './RiemannSettings.svelte'
import SightSettings from './SightSettings.svelte'
import SignalSettings from './SignalSettings.svelte'
import SoundBar from './SoundBar.svelte'
import SpreadSettings from './SpreadSettings.svelte'
import StatesSettings from './StatesSettings.svelte'
import StepsSettings from './StepsSettings.svelte'
import SubspacesSettings from './SubspacesSettings.svelte'
import SupremumSettings from './SupremumSettings.svelte'
import SurfaceGeometrySettings from './SurfaceGeometrySettings.svelte'
import TableSettings from './TableSettings.svelte'
import TimeFrequencySettings from './TimeFrequencySettings.svelte'
import TransportSettings from './TransportSettings.svelte'
import TripleSlicesSettings from './TripleSlicesSettings.svelte'
import AlgebraSettings from './AlgebraSettings.svelte'
import CubeSettings from './CubeSettings.svelte'
import WalshSettings from './WalshSettings.svelte'
import SetOfSetsSettings from './SetOfSetsSettings.svelte'
import OrderSettings from './OrderSettings.svelte'
import SetAlgebraSettings from './SetAlgebraSettings.svelte'
import FuzzySettings from './FuzzySettings.svelte'
import TransitionsSettings from './TransitionsSettings.svelte'
import WaveformSettings from './WaveformSettings.svelte'
import ExteriorSettings from './ExteriorSettings.svelte'
import ModalSettings from './ModalSettings.svelte'
import EdgeBitsSettings from './EdgeBitsSettings.svelte'
import OrbitSettings from './OrbitSettings.svelte'
import SdeSettings from './SdeSettings.svelte'
import FormsSettings from './FormsSettings.svelte'
import SupportSettings from './SupportSettings.svelte'
import ApproachSettings from './ApproachSettings.svelte'
import HistoriesSettings from './HistoriesSettings.svelte'
import FibresSettings from './FibresSettings.svelte'
import UnboundedSettings from './UnboundedSettings.svelte'
import TaylorTermsSettings from './TaylorTermsSettings.svelte'
import OpenedSettings from './OpenedSettings.svelte'
import SingularSettings from './SingularSettings.svelte'
import SingularToggle from './SingularToggle.svelte'
import ComplexMapPanel from './ComplexMapPanel.svelte'
import ComplexMapSettings from './ComplexMapSettings.svelte'
import TruthFormsPanel from './TruthFormsPanel.svelte'
import TruthFormsSettings from './TruthFormsSettings.svelte'
import TensorPictureSettings from './TensorPictureSettings.svelte'
import ZerosSettings from './ZerosSettings.svelte'

/** ⚙ の値（item.view）。計算エンジンには「鍵=値」の行で送る（core/src/views/mod.rs の `Row::settings`） */
export type ViewValue = number | string | boolean

/** 部品が受け取るもの（⚙ の項目も、式の下の欄も同じ） */
export interface ViewPanelProps {
  /** 行（設定は item.view、絵は item.scene。絵の数の読み方は scene.ts の part・frameOf） */
  item: PlotItem
  /** ⚙ の値を書き換える（undefined は消す = 既定に戻す）。書き換えると、この行とこの行を使う行が計算し直される */
  onView: (patch: Record<string, ViewValue | undefined>) => void
  /** 絵でなく数だけを頼む（core/src/views/mod.rs の ASKS。音の標本は `ask('samples', '0,2,88201')`） */
  ask: (what: string, args: string) => Promise<ViewAnswer>
  /** 数の欄（EditableValue）に渡す、パラメータの式の props（文書 20）。鍵は `view.<item.view の鍵>`（`{...field('view.n')}`） */
  field: (key: string) => ItemFieldProps
  /** 今の所の縦線を図の上に出す（音の鳴っている所の横の座標。null は消す） */
  onCursor?: (x: number | null) => void
  /** ▶ の棒のコマを変える（式の下の欄だけ。今のコマは item.viewFrame） */
  onFrame?: (k: number) => void
}

export interface ViewPanels {
  feature: ViewFeature
  /** ⚙ の項目 */
  settings?: Component<ViewPanelProps>
  /** ⚙ の項目を「色」のすぐ下に出すか（入れると行の種類が変わり、上の項目が出入りする機能。押したスイッチが動かないように） */
  top?: boolean
  /** 式の下の欄（機能だけの部品。小さなグラフ・▶・注・ボタンは scene.ts の絵から FV0b の部品が出すので、ここには要らない） */
  panel?: Component<ViewPanelProps>
  /** 式の下の欄を、式のすぐ下（見せ方の帯・▶・小さなグラフより上。ViewAbove.svelte）に出すか（押すとそれらが出入りする欄） */
  above?: boolean
}

export const PANELS: readonly ViewPanels[] = [
  // いちばん上: 入れると、ほかの機能の絵（と ⚙ の項目）に替わることがあるので、押したスイッチが動かないように
  { feature: 'disc', settings: DiscSettings, top: true },
  { feature: 'tensor_picture', settings: TensorPictureSettings, top: true },
  { feature: 'upper_end', settings: LessonSettings, top: true },
  { feature: 'both_sides', settings: LessonSettings, top: true },
  { feature: 'term_arrows', settings: PolynomialSettings, top: true },
  { feature: 'root_shadow', settings: PolynomialSettings, top: true },
  { feature: 'motion', settings: MotionSettings, top: true },
  { feature: 'complex_zeros', settings: ZerosSettings, top: true },
  // 入れると行の種類が変わり、上の項目（矢印の数など）が出入りするので、上に出す
  { feature: 'expansion', settings: ExpansionSettings, panel: ExpansionPanel, top: true, above: true },
  { feature: 'partial_sums', settings: PartialSumsSettings, panel: PartialSumsPanel, top: true },
  // 見せるものを替えると行の種類が変わりうるので、上に
  { feature: 'taylor_terms', settings: TaylorTermsSettings, top: true },
  { feature: 'opened', settings: OpenedSettings, top: true },
  { feature: 'truth_forms', settings: TruthFormsSettings, panel: TruthFormsPanel, top: true, above: true },
  // 押すと行の図が替わるので、上に
  { feature: 'singular', settings: SingularSettings, panel: SingularToggle, top: true, above: true },
  { feature: 'antiderivatives', settings: AntiderivativesSettings, top: true },
  { feature: 'complex_map', settings: ComplexMapSettings, panel: ComplexMapPanel, top: true, above: true },
  { feature: 'neighborhood', settings: NeighborhoodSettings },
  { feature: 'approach', settings: ApproachSettings },
  { feature: 'histories', settings: HistoriesSettings },
  { feature: 'fibres', settings: FibresSettings },
  { feature: 'evidence', settings: EvidenceSettings },
  { feature: 'construct', settings: ConstructSettings },
  { feature: 'supremum', settings: SupremumSettings },
  { feature: 'random', settings: RandomSettings },
  { feature: 'unbounded', settings: UnboundedSettings },
  { feature: 'sde', settings: SdeSettings },
  { feature: 'support', settings: SupportSettings },
  { feature: 'data', settings: DataSettings },
  { feature: 'evolve', settings: EvolveSettings },
  { feature: 'steps', settings: StepsSettings },
  { feature: 'table', settings: TableSettings },
  { feature: 'act', settings: ActSettings },
  { feature: 'amoebas', settings: AmoebasSettings },
  { feature: 'states', settings: StatesSettings },
  { feature: 'signal', settings: SignalSettings },
  { feature: 'frame', settings: FrameSettings },
  { feature: 'cells', settings: CellsSettings },
  { feature: 'family', settings: FamilySettings },
  { feature: 'grid', settings: GridSettings },
  { feature: 'numbers', settings: NumbersSettings },
  { feature: 'quotient', settings: QuotientSettings },
  { feature: 'jumps', settings: JumpsSettings },
  { feature: 'partition', settings: PartitionSettings },
  { feature: 'choice', settings: ChoiceSettings },
  { feature: 'darboux', settings: DarbouxSettings },
  { feature: 'riemann', settings: RiemannSettings },
  { feature: 'measure', settings: MeasureSettings },
  { feature: 'netlimit', settings: NetlimitSettings },
  { feature: 'lines', settings: LinesSettings },
  { feature: 'convexity', settings: ConvexitySettings, panel: ConvexityPanel },
  { feature: 'imagepane', settings: ImagePaneSettings, panel: ImagePanePanel },
  { feature: 'spread', settings: SpreadSettings },
  { feature: 'joint', settings: JointSettings },
  { feature: 'bands', settings: BandsSettings },
  { feature: 'surface_geometry', settings: SurfaceGeometrySettings },
  { feature: 'timefreq', settings: TimeFrequencySettings },
  { feature: 'plane_transform', settings: PlaneTransformSettings, panel: PlaneTransformPanel },
  { feature: 'sight', settings: SightSettings },
  { feature: 'tripleslices', settings: TripleSlicesSettings },
  { feature: 'sound', panel: SoundBar },
  // 推移の図を入れると subspaces の項目は消えるので、その上に
  { feature: 'chain', settings: ChainSettings },
  // 見せ方を替えると行の種類が変わり、上の項目（矢印・塗りなど）が出入りするので、上に出す（文書 40 の EA5）
  { feature: 'exterior', settings: ExteriorSettings, top: true },
  { feature: 'permutation', settings: PermutationSettings },
  // 見せ方を替えると行の種類が変わり、上の項目（線の太さなど）が出入りするので、上に出す
  { feature: 'subspaces', settings: SubspacesSettings, top: true },
  // 見せ方で「掃き出し」を選ぶと出るので、その下に（文書 37 の LN3）
  { feature: 'elimination', settings: EliminationSettings, panel: EliminationPanel },
  { feature: 'conditions', panel: ConditionsPanel },
  { feature: 'convergence', settings: ConvergenceSettings, panel: ConvergencePanel },
  { feature: 'transport', settings: TransportSettings },
  { feature: 'set_of_sets', settings: SetOfSetsSettings },
  // ブール代数とその拡張（文書 32）
  // 読む代数を入れると、点の絵が曲面に替わるので上に
  { feature: 'algebra', settings: AlgebraSettings, top: true },
  { feature: 'cube', settings: CubeSettings },
  { feature: 'walsh', settings: WalshSettings },
  { feature: 'order', settings: OrderSettings },
  { feature: 'set_algebra', settings: SetAlgebraSettings },
  { feature: 'fuzzy', settings: FuzzySettings },
  { feature: 'transitions', settings: TransitionsSettings },
  { feature: 'waveform', settings: WaveformSettings },
  // 絵を替えると、下の集合の項目（支持線など）が出入りするので、上に出す
  { feature: 'modal', settings: ModalSettings, top: true },
  { feature: 'edge_bits', settings: EdgeBitsSettings },
  // 漸化式の項の ∀n・∃n（文書 33）
  { feature: 'orbit', settings: OrbitSettings },
  // 見せ方を替えると行の種類が変わり、上の項目（矢印の数など）が出入りするので、上に出す（文書 39 の WF5）
  { feature: 'forms', settings: FormsSettings, top: true },
  // 積分核と積分方程式。図を替えると行の種類が変わり、上の項目（線の太さなど）が出入りするので、上に出す
  { feature: 'kernel', settings: KernelSettings, top: true },
]

/** 行に出す部品（どれも当てはまらなければ空） */
export function panelsOf(item: PlotItem): ViewPanels[] {
  return PANELS.filter((p) => hasFeature(item, p.feature))
}
