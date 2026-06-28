# Vital（Matt Tytel / Vital Audio）

## 基本情報

| 項目 | 内容 |
|------|------|
| 開発元 | Matt Tytel（個人開発）/ Vital Audio |
| リリース年 | 2020年（正式リリース）|
| 種類 | Wavetable + Spectral Warping |
| 価格帯 | 無料（Basic）/ $25（Plus）/ $80（Pro）のフリーミアム |

## 構造 / 信号の流れ

```json
{
  "oscillators": [
    {
      "id": "OSC1",
      "type": "wavetable + spectral warping",
      "controls": [
        "wavetable_select",
        "level", "pan", "midi_channel",
        "unison_count（最大16ボイス）", "unison_detune", "unison_spread",
        "phase（ランダム/固定切替）",
        "spectral_warp_type", "spectral_warp_amount",
        "formant_scale（Formant Shift）",
        "transpose", "tune"
      ]
    },
    {
      "id": "OSC2",
      "type": "wavetable + spectral warping",
      "controls": ["OSC1と同じセット"]
    },
    {
      "id": "OSC3",
      "type": "wavetable + spectral warping",
      "controls": ["OSC1と同じセット"]
    },
    {
      "id": "SAMPLER",
      "type": "sample playback",
      "controls": ["sample_file", "loop_mode", "transpose", "tune", "level", "pan"]
    }
  ],
  "sound_sources": ["OSC1", "OSC2", "OSC3", "SAMPLER"],
  "filters": [
    {
      "id": "FILTER1",
      "types": [
        "Dirty（LP12）", "Dual Notch Band Pass", "Comb+", "Comb-",
        "Analog LP/HP/BP/Notch（2/4pole）", "Formant", "DiodeLP",
        "K35 LP/HP", "Phaser", "Flanger", "Allpass"
      ],
      "drive": true,
      "routing": "OSCからドラッグで割り当て（OSCごとにFilter1/2/なし を選択）"
    },
    {
      "id": "FILTER2",
      "types": ["FILTER1と同様"],
      "routing": "OSCからドラッグで割り当て"
    }
  ],
  "amplifier": {
    "controls": ["volume", "pan", "velocity_tracking"],
    "env": "ENV1がAmpにデフォルト"
  },
  "modulation": {
    "lfo": [
      {
        "count": 8,
        "shapes": ["sine", "triangle", "square", "sawtooth", "sample_and_hold", "random", "custom_draw（ドロー可）"],
        "rate": "free または BPM sync（小節単位対応）",
        "additional": ["smooth", "stereo_phase", "delay", "fade_in"]
      }
    ],
    "envelope": [
      {
        "count": 6,
        "type": "DAHDSR（Delay / Attack / Hold / Decay / Sustain / Release）",
        "notes": "各セグメントのカーブ形状を調整可能"
      }
    ],
    "mod_matrix": true,
    "method": "任意のノブにドラッグ&ドロップで接続。モジュレーション量は視覚的に表示（弧状のオーバーレイ）",
    "additional": [
      "4× Random（Clocked/Random-LFO様）",
      "Velocity", "Aftertouch", "Note", "MIDI CC",
      "Modwheel", "Keytracking"
    ]
  },
  "effects": [
    "6スロット（順序入れ替え可）",
    "Chorus", "Compressor", "Delay", "Distortion",
    "EQ（マルチバンド）", "Filter", "Flanger", "Phaser",
    "Reverb"
  ],
  "routing": "OSC1/2/3 + SAMPLER → [FILTER1 / FILTER2 / なし] → Amp → Effects（6スロット）",
  "architecture_type": "wavetable_spectral_warping_hybrid"
}
```

## モジュレーション詳細

| モジュレーション元 | 割り当て方 | 特徴 |
|---------------|-----------|------|
| 8× LFO | ターゲットにドラッグ | ドロー機能で波形をカスタム作成可能 |
| 6× Envelope | ターゲットにドラッグ | DAHDSRで各カーブを個別調整 |
| 4× Random | ターゲットにドラッグ | クロック同期のランダム変動 |
| Velocity / Note / MIDI CC | ターゲットにドラッグ | フルコントロール可能 |

- **Spectral Warp**（独自機能）: 周波数ドメインでウェーブテーブルを変形する。Vocoder的、Formant的、Smear など複数のアルゴリズムを選択可能。これにより同じウェーブテーブルでも音色バリエーションが大幅に増える

## UI・設計特徴

- **視覚的度**: 非常に高い。全オシレーターのウェーブテーブルがリアルタイムでアニメーション表示される
- **モジュレーション可視化**: 接続されたモジュレーションの量と現在値を弧状のビジュアルで表示。どのパラメータにどれだけかかっているか一目でわかる
- **操作思想**: Serum ライクの「視覚的ドラッグ接続」+ 現代的なスペクトラル処理。複雑なルーティングを色と線で表現
- **フリーミアムモデル**: 無料版でも合成エンジン全機能が使える。Pro版はプリセット・ウェーブテーブルの追加コンテンツが中心

## 思想

1. **何を簡単にしたいか**: Serum 相当のウェーブテーブル合成を無料で・視覚的に提供すること。ドラッグ&ドロップのモジュレーション接続は学習コストが低い
2. **何を犠牲にしているか**: CPU効率（Spectral Warp は重い）。また、オシレーターの種類がウェーブテーブル+サンプラーのみで、FM・加算合成エンジンは持たない
3. **音作りの入口**: ウェーブテーブル選択 + Spectral Warp 設定。ここで音の「テクスチャー」が決まる。LFO の波形ドローとモジュレーションの視覚配線が次の入口
4. **他のシンセとの立ち位置**: Serum の「視覚的WT合成」に対して無料で対抗。スペクトラル機能は Serum に無い独自アドバンテージ。Massive や Zebra 系よりも「見ながら作る」スタイル
5. **開発思想**: Matt Tytel がほぼ単独で開発した Helm（前作シンセ）の後継。オープンソースから商用フリーミアムへの転換モデルを採用

## 比較

| シンセ | Vitalとの違い |
|-------|-------------|
| **Serum（Xfer Records）** | WT編集機能が充実（Vitalより高機能）。有料（$189）。CPU効率は Serum が優秀。Vitalの方が Spectral Warp に独自性がある |
| **Massive（NI）** | 有料・クローズドエコシステム。WT Positionのみ変調でVitalのSpectral Warpに相当する機能はない。サウンドはより「アナログ寄り」 |
| **Surge XT（OSS）** | 完全無料かつオープンソース。多様な合成方式（FM・加算等）を持つが、UIの視覚的わかりやすさはVitalが上 |

## 参考情報

- 情報源：学習データ（知識カットオフ 2025年8月）に基づく。WebSearchによる当日収集ではない
- Vital Audio 公式サイト: https://vital.audio/
- KVR Audio - Vital 製品ページ: https://www.kvraudio.com/product/vital-by-vital-audio
- GitHub（DSP参照）: https://github.com/mtytel/vital
