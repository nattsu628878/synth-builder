# Alchemy（Apple / Logic Pro）

## 基本情報

| 項目 | 内容 |
|------|------|
| 開発元 | Camel Audio（英国）→ Apple が 2015年に買収・統合 |
| 元の製品リリース年 | Camel Audio Alchemy：2009年 |
| Logic Pro 統合年 | 2015年（Logic Pro X 10.2 でバンドル開始） |
| 種類 | 加算合成（Additive）+ スペクトラル合成（Spectral）+ グラニュラー合成（Granular）+ ヴァーチャルアナログ（VA）+ サンプルの5エンジン統合 |
| 価格帯 | Logic Pro バンドル品（Logic Pro は $199.99 買い切り or $4.99/月サブスク）。Alchemy 単体販売なし |

## 構造 / 信号の流れ

```json
{
  "oscillators": [],
  "sound_sources": [
    {
      "id": "Source_A",
      "types": [
        "Additive（最大 600 倍音の個別制御）",
        "Spectral（スペクトラル分解・再合成、位相操作）",
        "Granular（グレインサイズ / 密度 / 位置を制御）",
        "VA（Virtual Analog：Oscillator + 波形合成）",
        "Sample（WAVファイル / 内蔵ライブラリ）"
      ],
      "controls": ["engine_select", "morph_knob", "pan", "volume", "tune"],
      "notes": "A/B/C/D の各ソースが独立して異なるエンジンを持てる"
    },
    {
      "id": "Source_B",
      "types": ["Source_A と同一の選択肢"]
    },
    {
      "id": "Source_C",
      "types": ["Source_A と同一の選択肢"]
    },
    {
      "id": "Source_D",
      "types": ["Source_A と同一の選択肢"]
    }
  ],
  "filters": [
    {
      "id": "Filter 1",
      "types": [
        "Lowpass 6/12/24dB",
        "Highpass 6/12/24dB",
        "Bandpass",
        "Notch",
        "Bandreject",
        "Peak",
        "Allpass"
      ],
      "drive": true,
      "routing": "Source A+B+C+D のミックス後"
    },
    {
      "id": "Filter 2",
      "types": ["Filter 1 と同一"],
      "routing": "Filter 1 の後（直列）または並列設定可能"
    }
  ],
  "amplifier": {
    "controls": ["master_volume", "velocity_tracking", "pan"],
    "env": "Amplitude Envelope がデフォルト"
  },
  "modulation": {
    "lfo": [
      {
        "count": 4,
        "shapes": ["Sine", "Triangle", "Square", "Sawtooth", "Sample & Hold", "Random Ramp"],
        "sync": "free または BPM sync（小節対応）",
        "additional": ["smooth", "phase_offset", "delay"]
      }
    ],
    "envelope": [
      {
        "count": 6,
        "type": "AHDSR（Delay / Attack / Hold / Decay / Sustain / Release）",
        "notes": "各エンベロープを任意のパラメータにアサイン可能"
      }
    ],
    "mod_matrix": true,
    "additional": [
      "Transform Pad（8セルのXYパッド。各セルが異なるマクロ状態を定義し、XY位置でブレンド）",
      "MSEG（マルチセグメントエンベロープジェネレーター）",
      "Arp / Step Sequencer（アルペジエーター + 16ステップシーケンサー）",
      "Velocity / Aftertouch / Keytracking / MIDI CC"
    ]
  },
  "effects": [
    "エフェクトチェーン（スロット数 不明、順序変更可能）",
    "EQ（マルチバンド）",
    "Compressor",
    "Chorus", "Flanger", "Phaser",
    "Reverb（Convolution / Algorithmic）",
    "Delay（Stereo / Ping-Pong）",
    "Distortion",
    "Bitcrusher",
    "Modulator（リングモジュレーション / AM）"
  ],
  "routing": "Source A+B+C+D → ブレンド/モーフ → Filter 1 → Filter 2 → Amp → Effects",
  "architecture_type": "multi_engine_hybrid_additive_spectral_granular_va_sample"
}
```

## モジュレーション詳細

| モジュレーション元 | 割り当て先 | 特徴 |
|---------------|-----------|------|
| 4× LFO | Cutoff / Pitch / Pan / 各エンジンパラメータ等 | BPM Sync 対応 |
| 6× AHDSR Envelope | 任意パラメータ | Amplitude Env はデフォルトで Amp に |
| Transform Pad | 8セル × XY位置でマクロ状態をブレンド | 最もAlchemyらしい独自機能 |
| MSEG | 複雑な動きを持つエンベロープ / LFO として使用 | フリードロー + セグメント定義 |
| Arp / Step Seq | ピッチ / タイミング / ベロシティ | ノート列生成 |
| MIDI CC / Velocity / Aftertouch | 任意パラメータ | |

**Transform Pad（最大の差別化機能）**:
- 8つのセルがそれぞれ「スナップショット」状態を保持する
- XYパッドを動かすことで隣接セル間をブレンドしたサウンドを生成
- パフォーマンス用途にも、音の動きのデザインにも使える
- Simpleモードではこのパッドが前面に出てくる

## UI・設計特徴

- **2モード構造**:
  - **Simple モード**: プリセット選択 + Transform Pad 操作のみ表示。プリセットユーザー向け
  - **Advanced モード**: Source A/B/C/D のエンジン選択・モジュレーション全設定を表示。サウンドデザイナー向け
- **視覚的 / 抽象的**: Advanced モードでは情報量が多く抽象的。Simple モードは極めて視覚的（Transform Pad が中心）
- **操作思想**: 「入口は直感的、奥は深い」設計。Simpleモードで非専門家でも使えるが、Advancedモードで専門的な合成が可能
- **Logic Pro 統合**: GarageBand / Logic のワークフローに深く統合。Smart Controls やオートメーションとの連携が良い

## 思想

1. **何を簡単にしたいか**: 複雑な多エンジン合成を「Transform Pad を操作するだけ」で使えるようにすること。Simple/Advanced の2モード分離はこの思想の体現
2. **何を犠牲にしているか**: スタンドアロン使用・Logic 外プラットフォームでの利用不可。また複数エンジンを扱う複雑さは Advancedモードで一気に露出し、学習曲線が急
3. **音作りの入口**: Simple モードなら Transform Pad。Advanced モードなら Source エンジン選択（どの合成方式で音を作るか）が最初の分岐
4. **他のシンセとの立ち位置**: Logic Pro バンドルとしては破格の機能量。Granular / Additive / Spectral を1つのシンセに統合したものは商用製品でも少なく、Pigments（Arturia）や Falcon（UVI）と同カテゴリ
5. **サウンドデザインの奥行き**: 4 ソースそれぞれが完全に独立したエンジンを持てるため、複雑なモーフィングサウンド・テクスチャー・パッドに最も強い。リードやベースは他シンセに譲る部分もある

## 比較

| シンせ | Alchemy との違い |
|-------|---------------|
| **Pigments（Arturia）** | VA / WT / Granular / Sample の4エンジン統合で近い構成。単体有料（$99）。UIがより視覚的・カラフル。アナログモデリングの質でArturiaが定評 |
| **Falcon（UVI）** | 更に多エンジン（12以上）を統合するUVI製のフラッグシップ。有料・高価（$349）。Alchemy より「ダウ・プロダクション向け」の傾向 |
| **Massive X（NI）** | 位相変調ベースの合成方式でAlchemyとは根本的に異なる。スペクトラル・グラニュラーは持たない。エレクトロニック音楽特化 |

## 参考情報

- 情報源：学習データ（知識カットオフ 2025年8月）に基づく。WebSearchによる当日収集ではない
- Apple 公式マニュアル: https://support.apple.com/guide/logicpro/alchemy-overview-lgce2a27bb6/mac
- Logic Pro X リリースノート（Alchemy 追加）: https://support.apple.com/en-us/101662
- KVR Audio - Alchemy（Camel Audio 版）: https://www.kvraudio.com/product/alchemy-by-camel-audio
