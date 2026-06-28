# Surge XT（オープンソース）

## 基本情報

| 項目 | 内容 |
|------|------|
| 開発元 | 元 Vember Audio（Claes Johanson）→ 2018年オープンソース化 → Surge Synth Team（コミュニティ） |
| リリース年 | Surge XT として 2021年（Surge 本体は 2005年頃が起源） |
| 種類 | ハイブリッド合成（Wavetable / 減算 / FM / Granular / Physical Modeling 等を統合） |
| 価格帯 | 完全無料・オープンソース（GPL-3.0） |

## 構造 / 信号の流れ

```json
{
  "oscillators": [
    {
      "id": "OSC1～3（シーンA/Bそれぞれに3基）",
      "types": [
        "Classic（Sawtooth/Square/Triangle/Sine のミックス、Detune付き）",
        "Wavetable（大容量WTライブラリ）",
        "Window（ウィンドウ関数付きWT）",
        "Sine（FM可能）",
        "FM2（2オペレーターFM）",
        "FM3（3オペレーターFM）",
        "S&H Noise",
        "Audio Input（外部オーディオ入力）",
        "String（Karplus-Strong）",
        "Alias（エイリアシング利用）",
        "Twist（Mutable Instruments の Plaits ベース）",
        "Exciter（励振源として別OSCを駆動）"
      ],
      "count_per_scene": 3,
      "mixing": "各OSCレベル + Route to Filter 1/2/Both を個別設定"
    }
  ],
  "sound_sources": [
    "Scene A：OSC1+2+3",
    "Scene B：OSC1+2+3（AとBはレイヤー/スプリット/チャンネル分割が可能）"
  ],
  "filters": [
    {
      "id": "F1+F2（シーンごと）",
      "routing": "直列（F1→F2）/ 並列 / リングモジュレーション / モーフ",
      "types": [
        "Lowpass 12/24dB（Moog Ladder互換）",
        "Highpass 12/24dB",
        "Bandpass",
        "Notch",
        "K35 LP/HP（Korg 35 互換）",
        "Diode Ladder（Steiner-Parker 互換）",
        "OB-Xd LP/HP/BP/Notch",
        "Cutoff/BF（カットオフ追跡型）",
        "Comb（+/-）",
        "S&H（サンプルホールド型）",
        "その他 20 種類以上"
      ],
      "notes": "フィルター種類が業界最多クラス"
    }
  ],
  "amplifier": {
    "controls": ["amp_env（AHDSR）", "volume", "pan", "scene_output_gain"],
    "routing": "Filter出力 → Amp → Scene Bus"
  },
  "modulation": {
    "lfo": [
      {
        "count": "4基（シーンごと）",
        "types": [
          "LFO（従来型 LFO：Sine/Triangle/Square/Ramp/Random/S&H）",
          "DAHDSR（エンベロープとして使用）",
          "Step Sequencer（16ステップまで）",
          "MSEG（マルチセグメントエンベロープジェネレーター：フリードロー）"
        ],
        "sync": "free または BPM sync"
      }
    ],
    "envelope": [
      {
        "count": "Filter Envelope + Amp Envelope（各シーン）+ LFO/DAHDSR兼用4基",
        "type": "AHDSR + DigitalDecay（曲線形状選択可能）"
      }
    ],
    "mod_matrix": true,
    "additional": [
      "8× Macro（任意パラメータ複数への割り当て）",
      "MIDI CC（全 CC 対応）",
      "Velocity / Aftertouch / Channel Pressure",
      "Pitch Bend",
      "Note / Keytracking",
      "Random / Alternate（ノートごとにランダム）"
    ]
  },
  "effects": [
    "シーンFX（各シーンに独立）：EQ / Conditioner / Frequency Shifter",
    "グローバルFX（8スロット）：",
    "Reverb 1 / Reverb 2（Nimbus：Clouds/Mutable Instruments ベース）",
    "Chorus / Flanger / Phaser",
    "Delay（Tape / Digital / LCR）",
    "Distortion / Bonsai（非線形歪み）",
    "Ring Modulator",
    "Rotary Speaker",
    "Vocoder",
    "Graphic EQ（11バンド）",
    "Conditioner（マスタリング系）"
  ],
  "routing": "OSC1+2+3（Scene A/B） → F1+F2 → Amp → Scene Bus → Global FX（8スロット）",
  "architecture_type": "hybrid_multi_synthesis_dual_scene"
}
```

## モジュレーション詳細

| モジュレーション元 | 対象範囲 | 備考 |
|---------------|---------|------|
| 4× LFO/MSEG/Step-Seq | ほぼ全パラメータ | MSEGはグラフィカルにフリードロー可能 |
| Filter/Amp Envelope | Cutoff / Amp | 高精度のカーブ形状制御 |
| 8× Macro | 任意パラメータ（複数束ねて1ノブ制御） | ライブパフォーマンス向け |
| MIDI CC / Velocity / After touch | 任意パラメータ | フルコントロール |
| Patch Modulation | 特定パラメータ間のルーティング | Surge XT 独自のパッチモジュレーター |

- **モジュレーションマトリクス**: パラメータ名でリスト検索可能。あらゆるパラメータがターゲットになれる
- **MSEG**: フリードローのマルチセグメントエンベロープ。LFO波形としても使える

## UI・設計特徴

- **視覚的 / 抽象的**: 情報密度が高い。1画面に多数パラメータが並ぶ「テキスト+数値ベース」のUI。初見では圧倒される
- **色分け**: シーンA（青系）/ シーンB（橙系）/ グローバル（緑系）で明確に区別
- **操作思想**: 「知識がある人が何でもできる」を目指した設計。プリセットよりもスクラッチからの音作りや学習目的に適している
- **ドキュメント**: 公式マニュアルが非常に詳細（数百ページ）。コミュニティフォーラムも活発

## 思想

1. **何を簡単にしたいか**: 無料でプロクオリティの合成ツールを提供すること。オープンソースで誰もが改造・拡張できる透明性
2. **何を犠牲にしているか**: UIの直感性。機能量が膨大なため、マニュアルなしに全機能を把握するのは困難。プリセット品質も有料シンセに比べ不均一
3. **音作りの入口**: オシレータータイプの選択（12種類）と、それに合わせたフィルター選択の組み合わせが最初の分岐点
4. **他のシンセとの立ち位置**: 無料/オープンソース陣営の最前線。Vital と並ぶが、Surge XTはFM・フィジカルモデリング等の多様な合成方式でVitalより広いカバー範囲。商用シンセと比較しても機能量は遜色ない
5. **コミュニティ主導**: 特定の企業思想がなく、コントリビューターの関心領域で機能が追加される。そのため機能セットが「深くランダム的」な印象を持つ

## 比較

| シンせ | Surge XT との違い |
|-------|-----------------|
| **Vital（Vital Audio）** | UIが視覚的でわかりやすい。WTシンセに特化。Surge XT より合成方式の幅は狭いが「始めやすさ」では勝る |
| **Zebra3（u-he）** | 有料。スペクトラル合成に特化した深さでSurge XTのWTとは異なるアプローチ。サウンドクオリティはu-heが評価が高い |
| **Pigments（Arturia）** | 有料（$99程度）。Granular / Wavetable / VA / Sample の4エンジン統合でSurge XTと競合。UIが圧倒的に視覚的・現代的 |

## 参考情報

- 情報源：学習データ（知識カットオフ 2025年8月）に基づく。WebSearchによる当日収集ではない
- Surge XT 公式サイト: https://surge-synthesizer.github.io/
- GitHub リポジトリ: https://github.com/surge-synthesizer/surge
- 公式マニュアル: https://surge-synthesizer.github.io/manual-xt/
- KVR Audio: https://www.kvraudio.com/product/surge-xt-by-surge-synth-team
