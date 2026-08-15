# Phase 0｜設計言語の確立（Bevy/ECS版）

`md_archives/project_phase_plan.md` のPhase 0を、実際に採用したプラットフォーム（Bevy/ECS + Rustオーディオエンジン、`reserch/memo.md`）に合わせて書き直したもの。
`md_archives/` 配下のブラウザ／Web Audio API前提の文書（`tech_stack_plan.md`等）は、この路線転換により**技術選定部分は不採用（アーカイブのまま据え置き）**。ただしPhase 0〜4のフェーズ構成・「1台の楽器として弾ける」というゴール・「やらないこと」は路線転換後も有効なため引き継ぐ。

## 最終目標（変更なし）
ブラウザではなくネイティブアプリ（Bevy）上で、自作シンセを作れる・鍵盤で演奏できる・ノブで音色を変えられる・保存/再ロードできる。「楽器として成立している」状態がゴール。

## 用語定義

> **訂正（2026-08-15）**: 下表の「Bevy/ECSでの対応」列は、UI層をBevyからegui/eframeへ置き換えたことで前提が崩れている（Bevy依存自体を廃止したため、Entity/Component対応は使わない）。実際のRust表現は`crates/patch_model`にプレーンなstruct/enumとして定義した（ECSに寄せず、`examples/patch_canvas.rs`のプロトタイプと同じ流儀）。この列は「当時どう考えていたか」の記録として残す。

| 用語 | 定義 | Bevy/ECSでの対応（廃止・下の訂正注記を参照） |
|---|---|---|
| **Module** | 音響処理・制御処理の最小単位（Oscillator, Filter, Envelope, Gain, Destination等） | 1モジュール = 1 Entity |
| **Param** | Moduleが持つ調整可能な値（周波数、カットオフ等） | Entityに付くComponent（例: `Frequency(f32)`, `Cutoff(f32)`） |
| **Port** | Moduleの入出力口。型（Audio / Control）と方向（in/out）を持つ | Entityが持つComponent（`AudioInPort`, `AudioOutPort`, `ControlOutPort`等）として宣言。実際の配線は下記Patchで表現 |
| **Control** | 音声そのものではなく、他Moduleのパラメータを動かす信号（Envelope出力、LFO出力等） | Portの型の一種（`ControlPort` vs `AudioPort`）として区別。オーディオレート(ar)ではなくコントロールレート(kr)相当 |
| **Patch（接続）** | 2つのPort間の1本の配線 | Edge相当のComponent／Entity。`Connection { from: Entity/PortId, to: Entity/PortId }`。ECSでは「配線」もEntityにして検索・削除・シリアライズをしやすくする案が有力 |
| **Synth（パッチ全体）** | Module群＋Patch（配線）群の集合。1つの音源として完結する単位 | 特定のマーカーComponent（`SynthRoot`）を持つEntityの下に属するModule Entity群、または`Workspace`内の名前空間で束ねる |
| **Workspace** | 複数のSynthを自由配置できるキャンバス（人生をかけて育てる拡張フェーズの対象） | Bevyの`World`そのもの、またはシーン単位。Phase 0〜4では単一Synthのみで良く、Workspaceは複数配置フェーズまで実体化不要 |

## Audio / Control / UI の責務分離（スレッド境界を明示）

`reserch/memo.md`が既に明言している「メインスレッド（UI、ECS）とオーディオスレッド（DSP）は分離する」を具体化する。これはWeb Audio API前提だった旧設計（`md_archives/`）には無かった、ネイティブならではの制約であり、Phase 0で最初に決めるべき最重要事項。

- **ECS側（メインスレッド、Bevy Schedule上で動く）**: Module/Port/Param/Patchの**トポロジー（構造）**を保持する「見た目・編集対象としての真実（source of truth for editing）」。ノブのドラッグ、配線の追加/削除、プリセットの保存/読込はすべてここで完結する。
- **audio_engine側（cpalのオーディオコールバック、リアルタイムスレッド）**: 実際にサンプルを生成するDSPグラフ。**メモリ確保・ロック・ファイルI/Oを行ってはならない**（`research/sound-effect-studio`側のCodex調査でも同じ原則が出ている。ただしSFX側はNRTのためこの制約自体が無かった。synth-builderはリアルタイム演奏が要件のため、ここが本質的に難しい部分）。
- **橋渡し**: ECS側の変更をaudio_engine側へ伝える手段が要る。
  - **パラメータ変更**（Param更新、Envelope値の変化等・高頻度）: ロックフリーの値受け渡し（`Arc<AtomicF32>` やSPSCリングバッファ）。
  - **構造変更**（Module追加/削除、配線変更・低頻度）: オーディオスレッド側のグラフをまるごと差し替える「ダブルバッファ」か、コマンドキュー（SPSC）でオーディオスレッドが安全なタイミング（ブロック境界）に適用する方式。
  - Phase 0の段階では方式を決め切る必要はないが、**「ECSのグラフ編集がそのままリアルタイムに音へ反映される」という要件がある限り、この橋渡し設計は避けて通れない**とだけ明記しておく。Phase 1（音が出る最小シンセ）の実装で最初に検証すべき一番のリスク。

## JSONパッチ保存形式（sound-effect-studioと語彙を共有）

`dev/experiments/sound-effect-studio/research/patch-schema.md` で定義したスキーマと**同じModule/Port/Param/Patch語彙・同じJSON構造**を土台にする（ランタイムは別、詳細は同ファイル参照）。synth-builder固有で追加が要る点:

- **UI付帯情報**: ノブの位置・形、Module配置座標(Workspace上のx/y)、配線の見た目（ケーブルのカーブ等）。sound-effect-studio側は「GUIを持たないプリセットにも余計な意味を持たせない」ためscore/DSP用のJSONに混ぜなかった（Codex調査の提案）。synth-builderも同じ方針を踏襲し、**`ui`セクションへ分離**する。
- **Control系Port**: sound-effect-studio側はオフラインNRTでADSR/pitch envも「固定接続のマクロノード内」に閉じていたためPort型の区別を厳密にしなかったが、synth-builderは自由配線が前提のため**Audio Port / Control Portの型を最初から区別する**（誤配線を防ぐ）。
- **versioning**: 両プロジェクト共通で`"version": <int>`をパッチ最上位に持つ。将来のスキーマ変更時にマイグレーションできるようにする。

```json
{
  "version": 1,
  "id": "my-first-synth",
  "modules": [
    { "id": "osc1", "type": "Oscillator", "params": { "wave": "sine", "freq": 440 } },
    { "id": "gain1", "type": "Gain", "params": { "level": 0.6 } },
    { "id": "out", "type": "Destination", "params": {} }
  ],
  "connections": [
    { "from": "osc1.audioOut", "to": "gain1.audioIn" },
    { "from": "gain1.audioOut", "to": "out.audioIn" }
  ],
  "ui": {
    "modules": {
      "osc1": { "x": 40, "y": 20 },
      "gain1": { "x": 220, "y": 20 },
      "out": { "x": 400, "y": 20 }
    }
  }
}
```

## Phase 0のチェックリスト（`md_archives/project_phase_plan.md`から引き継ぎ・更新）
- [x] 用語定義（Module / Port / Param / Control / Patch / Synth / Workspace）— 本ファイルで完了
- [x] Rustでの最小trait/struct定義（2026-08-15、`crates/patch_model`。ECS前提だった旧方針から、プレーンなstruct/enumへ変更——上の訂正注記を参照。本ファイルのJSON例をラウンドトリップするテスト3件込み）
- [x] Audio / Control / UI の責務分離の明文化（スレッド境界含む・本ファイル）
- [x] 接続ルールの明文化（Port型の区別・本ファイル）
- [x] JSONベースの保存形式設計（versioning含む）— 本ファイル、sound-effect-studioと共有
- [x] READMEとして文章化（2026-08-15、リポジトリ直下に`README.md`を新規作成）

## やらないこと（初期、`md_archives/project_phase_plan.md`から変更なし）
- 無限機能追加
- UI完全カスタマイズ
- DAW化

まずは「楽器」を作る。
