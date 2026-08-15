# synth-builder

「自分好みのシンセを作りたい放題」なアプリ。シンセのデザイン・つまみの位置/形/機能・鍵盤配置を自由にエディットし、複数シンセを大きなキャンバス上に自由配置・自由配線して遊ぶ、リアルタイム演奏可能な楽器ビルダー。長期で作り込む個人の楽器で、最終的には公開してシンセ好きの人に遊んでもらう娯楽ツールを目指す。

## 現状（Phase 3まで実装済み）

- **Phase 0（設計語彙）**: 完了。詳細は[`reserch/phase0_vocabulary.md`](reserch/phase0_vocabulary.md)。
- **Phase 1（音が出る）**: サイン波オシレータ、鍵盤入力、実機で発音確認済み。
- **Phase 2（音色を作れる）**: 波形4種＋State Variable Filter＋ADSR＋LFO。
- **Phase 3（演奏できる）**: モノフォニック鍵盤ロジック（Retrigger/Legato/フォールバック）、MIDI入力対応。
- **UI**: 当初Bevyだったが、egui/eframe（wgpuでGPU描画）へ置き換え済み。数字キー選択+矢印キー調整という開発者向けUIから、スライダー・クリック可能な鍵盤へ。
- **音色の保存・復元**: `presets/`へJSON保存・読込（UIにSave/Loadボタン）。演奏状態(音高等)は含めず、音作りのパラメータのみ保存する。
- **DSP出力の安全性**: フィルタ内部状態のクランプ・NaN/Inf自己復帰、最終出力のクランプを追加済み（極端なパラメータや手編集プリセットでも暴走・無音固着しない）。
- **既知の課題**: cpal（音声）とmidir（MIDI）を同一プロセスで併用すると、このArch機のPipeWire+ALSA互換層で音声出力が無音になる現象が未解決（原因未特定）。

## 構成

```
apps/egui_app/       # UIアプリ本体（パッケージ名 synth_app）
  src/main.rs         # 鍵盤・パラメータスライダー等、動いているシンセ本体
  src/preset.rs       # 音色の保存・復元（SharedParams ⇄ patch_model::Synth）
  examples/           # 独立した検証用プロトタイプ（本体には影響しない）
    patch_canvas.rs    # 自由配線キャンバスの見た目だけの試作（実音声には未接続）
crates/audio_engine/  # DSP・MIDI（cpal + midir）。SharedParamsによるロックフリー共有パラメータ設計
crates/patch_model/   # Phase 0設計語彙（Module/Param/Port/Patch/Synth）の最小Rust表現・JSONパッチ形式
presets/              # 保存された音色（JSON、gitで管理するかは任意）
reserch/              # 設計ドキュメント・調査ログ
  phase0_vocabulary.md # 用語定義・スレッド境界・JSONパッチ形式の詳細な設計ドキュメント
```

## 実行

```sh
# シンセ本体
cargo run -p synth_app

# 配線キャンバスの見た目プロトタイプ（実音声には繋がらない）
cargo run --example patch_canvas -p synth_app

# audio_engineのテスト
cargo test -p audio_engine
```

## 設計方針（詳細は`reserch/phase0_vocabulary.md`）

- **語彙**: Module（音響/制御処理の最小単位）・Param（調整可能な値）・Port（入出力口、Audio/Control）・Patch（2ポート間の配線）・Synth（Module群+Patch群の集合）・Workspace（複数Synthを自由配置するキャンバス、未実装）。
- **スレッド分離**: UI/編集側（メインスレッド）とDSP側（cpalのリアルタイムオーディオコールバック）を分離し、DSP側ではメモリ確保・ロック・ファイルI/Oを行わない。パラメータ変更はロックフリー（`Arc<AtomicF32>`等）で橋渡しする。
- **JSONパッチ形式**: [sound-effect-studio](../../experiments/sound-effect-studio)とModule/Port/Param/Patch語彙・JSON構造を共有する（`crates/patch_model`が両者共通のスキーマ）。UI付帯情報（ノブ位置・Module座標等）はDSP用データと分離し`ui`セクションへ。

## 次の候補

- 配線キャンバスプロトタイプの実機確認・手応え次第で、モジュール単位で自由に繋ぎ変えられる音声エンジンへの拡張を検討。
- cpal+midir併用時の無音化バグの原因特定。
- Phase 4残り: レイアウト固定・スキン・ノブ操作感の最適化・CPU負荷制御（ノイズ・暴走防止は対応済み）。
