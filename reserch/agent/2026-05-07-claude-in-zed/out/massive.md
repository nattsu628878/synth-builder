# Massive（Native Instruments）

## 基本情報

| 項目 | 内容 |
|------|------|
| 開発元 | Native Instruments（ドイツ・ベルリン） |
| リリース年 | 2007年（Massive X は 2019年に別製品として登場） |
| 種類 | Wavetable + 減算合成（ハイブリッド） |
| 価格帯 | 単体販売終了・NI Komplete バンドルに統合 |

## 構造 / 信号の流れ

```json
{
  "oscillators": [
    {
      "id": "OSC1",
      "type": "wavetable",
      "controls": ["wavetable_select（大容量ライブラリ）", "wt_position", "intensity", "pitch", "pan"]
    },
    {
      "id": "OSC2",
      "type": "wavetable",
      "controls": ["wavetable_select", "wt_position", "intensity", "pitch", "pan"]
    },
    {
      "id": "OSC3",
      "type": "wavetable",
      "controls": ["wavetable_select", "wt_position", "intensity", "pitch", "pan"]
    },
    {
      "id": "NOISE/FEEDBACK",
      "type": "noise or self-oscillation feedback",
      "controls": ["color", "amp"]
    }
  ],
  "sound_sources": ["OSC1", "OSC2", "OSC3", "NOISE/FEEDBACK"],
  "filters": [
    {
      "id": "F1",
      "types": [
        "Lowpass 4", "Lowpass 2", "Highpass 4", "Highpass 2",
        "Bandpass 2", "Bandpass 4", "Notch 2", "Notch 4",
        "Doppelgänger（デュアルLP）", "Scream", "Comb+", "Comb-",
        "Peak+", "Peak-"
      ],
      "routing": "F1→F2 直列 / 並列 / F2のみを選択可能"
    },
    {
      "id": "F2",
      "types": ["F1と同じ型リスト"],
      "routing": "F1と直列または並列"
    }
  ],
  "amplifier": {
    "controls": ["amp_env（ENV4がデフォルト）", "pan", "master_volume"],
    "routing": "F2出力 → Amp → Insert FX"
  },
  "modulation": {
    "lfo": [
      {
        "count": 4,
        "shapes": ["sine", "triangle", "sawtooth", "square", "random（S&H）", "performer参照"],
        "rate": "free または BPM sync"
      }
    ],
    "envelope": [
      {
        "count": 4,
        "type": "AHDSR（Attack / Hold / Decay / Sustain / Release）"
      }
    ],
    "mod_matrix": true,
    "additional": [
      "8 Macro スライダー（外部MIDI CCや複数パラメータへの一括割り当て）",
      "4 Performer（フェーズ駆動のステップシーケンサー様モジュレーション）",
      "3 Stepper（ステップ値のモジュレーション）"
    ]
  },
  "effects": [
    "2 Insert FX スロット（Distortion / Decimator / Chorus / Flanger / EQ / Phaser）",
    "3 Master FX スロット（Reverb / Delay / Chorus / Phaser / Flanger / Maximizer など）"
  ],
  "routing": "OSC1/2/3 + NOISE → [F1 / F2 / 直列 / 並列] → Amp → Insert FX（2） → Master FX（3）",
  "architecture_type": "wavetable_subtractive_hybrid"
}
```

## モジュレーション詳細

| モジュレーション元 | 割り当て先 | 備考 |
|---------------|-----------|------|
| 4× LFO | WT Position / Filter Cutoff / Pitch など任意ターゲット | Performer でフェーズ制御 |
| 4× Envelope (AHDSR) | 任意パラメータ | ENV4 が Amp にデフォルト割り当て |
| 8× Macro | 外部MIDI CC や複数パラメータ | ライブパフォーマンス向け |
| 4× Performer | WT Position など | 最大 16 ステップのフェーズシーケンサー |
| 3× Stepper | 任意 | ステップごとの固定値出力 |

モジュレーション割り当ては、ターゲットノブにドラッグするグレーの「mod handle」方式。視覚的に量を確認できる。

## UI・設計特徴

- **視覚的 / 抽象的**: 中間。WT displayでウェーブテーブル形状は見えるが、動きのあるリアルタイムビジュアライズは薄い
- **ページ構造**: シングルページUI。すべての主要パラメータが1画面に収まる
- **操作思想**: ノブ中心。ドラッグでモジュレーション量を設定する独自方式
- **プリセット主義**: 大量の高品質プリセットが付属し、「プリセットから選ぶ」ユーザーを前提とした設計
- **色設計**: 濃いダークグレーの背景に橙・青の配色。EDMプロデューサー向けの「重厚感」を演出

## 思想

1. **何を簡単にしたいか**: ウェーブテーブル合成の即戦力サウンド生成。WT Position のモジュレーションだけで多彩な動きが出せる設計
2. **何を犠牲にしているか**: モジュラー的な柔軟性。信号ルーティングはほぼ固定（OSC→Filter→Amp）で、パラレル合成やフィードバックループは限定的
3. **音作りの入口**: ウェーブテーブル選択 + WT Position のモジュレーション量設定。ここが音の個性を決定する最大の入口
4. **他のシンセとの立ち位置**: EDM・ベースミュージック用途でのデファクトスタンダードだった（2007〜2015年頃）。Serum 登場後は同様の用途でシェアが移行したが、独自のサウンドキャラクターで根強い人気
5. **設計のトレードオフ**: 使いやすさとサウンドデザインの深さのバランスを「プリセット選択者」側に倒した設計。上級者がスクラッチから音を作るには制約を感じる場面も多い

## 比較

| シンセ | Massiveとの違い |
|-------|---------------|
| **Serum（Xfer Records）** | WT編集がグラフィカルで柔軟。Massiveより自作WT向き。モジュレーション量の視覚化も優秀。サウンドはより「クリア」な傾向 |
| **Vital（Vital Audio）** | 無料で使え、スペクトラルワーピングなど現代的機能を多数搭載。ドラッグ&ドロップのモジュレーションはMassiveより直感的 |
| **Massive X（NI）** | Massiveの後継機（2019）。オシレーターが位相変調ベースに変更され、サウンドキャラクターが大きく異なる。モジュレーションルーターも刷新 |

## 参考情報

- 情報源：学習データ（知識カットオフ 2025年8月）に基づく。WebSearchによる当日収集ではない
- Native Instruments 公式ページ: https://www.native-instruments.com/en/products/komplete/synths/massive/
- KVR Audio - Massive 製品ページ: https://www.kvraudio.com/product/massive-by-native-instruments
- Massive マニュアル（NI公式PDF）: NI Webサイト > Komplete > Massive > Manuals より参照可能
