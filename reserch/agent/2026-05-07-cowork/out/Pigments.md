# Pigments

![Pigments UI](https://i.ytimg.com/vi/pZIaSe4XL84/mqdefault.jpg)

## 基本情報
- **開発元**: Arturia
- **リリース年**: 2018年（最新は Pigments 7、2025年）
- **謳っている種類**: ポリクローム・ハイブリッド・シンセ（virtual analog / wavetable / sample / granular / harmonic / modal の6エンジン + utility）
- **対応フォーマット**: VST3 / AU / AAX

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "Engine 1", "type": "selectable", "modes": ["Virtual Analog", "Wavetable", "Sample", "Granular", "Harmonic (additive)", "Modal (physical modeling)"] },
    { "name": "Engine 2", "type": "selectable", "modes": ["Virtual Analog", "Wavetable", "Sample", "Granular", "Harmonic", "Modal"] }
  ],
  "sound_sources": [
    { "name": "Utility Engine", "type": "additional oscillator + 2 sample noise layers", "note": "Engine 1/2 と並行して使用可" }
  ],
  "filters": [
    { "name": "Filter 1", "type": "multimode (Surgeon, Comb, Phaser, Multimode, BL-LP/HP, Mini, SEM, Matrix12, Jupiter-8 emulation 等)" },
    { "name": "Filter 2", "type": "multimode (Filter 1 と同類)" }
  ],
  "amplifier": { "type": "voice amp" },
  "modulation": {
    "lfo": [
      { "count": 3, "type": "standard + drawable" }
    ],
    "envelope": [
      { "count": 3, "type": "AHDSR + Functions（描画式）" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "FX Bus", "count": "Bus A / Bus B + Send + Master の4経路", "options": ["Multiband Comp", "MultiFilter", "Param EQ", "Distortion", "Wavefolder", "BitCrusher", "Chorus", "Flanger", "Phaser", "Chorus JUN-6", "Delay", "Tape Echo", "Reverb", "Convolution Reverb", "Plate Reverb", "Spring Reverb", "Hyper", "Pitch Shifter"] }
  ],
  "routing": "Engine 1 と Engine 2（任意の合成エンジンを各々選択）+ Utility → Filter 1 / Filter 2（serial / parallel 可）→ Bus A / Bus B → Send → Master FX → Out。エンジン同士のクロスモジュレーション可。",
  "architecture_type": "polychrome multi-engine hybrid (6 synthesis methods)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 3 LFO、3 Function（描画式エンベロープ）、3 ランダム、3 Combinate（複数ソース合成）、Turing（バイナリ／確率モジュレーター）、ノートプロパティ全般、マクロ4基。
- **モジュレーション・デスティネーション**: ほぼ全パラメータ。下部のモジュレーション・ストリップでソースを選択 → 対象パラメータ周辺のリングをドラッグして量を設定。
- **特徴**: モジュレーション量は対象ノブの周囲にリアルタイムでアニメーション表示。ソースをさらにソースで変調するメタ・モジュレーション可。

## UI・設計特徴
- **視覚的／抽象的**: 極めて視覚的。配色（ポリクローム）に意味があり、各エンジン／モジュレーションが色分けされる。波形・スペクトル・グレインが画面中央に常時表示。
- **操作の思想**: 「直感的かつ深く」。Vital と並ぶ「現代的に視覚化された」シンセの代表。マクロとプリセットでも使え、深く潜れば加算合成や物理モデルまで触れる。

## 思想
- **何を簡単にしたいか**: 6種の合成方式を「同じUI／同じモジュレーションスキーム」で扱えるようにすること。エンジンを切替えるだけで全く違う音作りが同一ワークフローで可能。
- **何を犠牲にしているか**: 単一合成エンジンに特化したシンセ（Vital, Diva 等）と比べると、各エンジン単体の編集深度はやや浅い面もある。CPU負荷も大きくなりがち。
- **音作りの入口**: エンジン1選択 → エンジン2追加 → フィルタ → モジュレーション・ストリップ。
- **立ち位置**: Arturia の「総合シンセ」のフラッグシップ。Falcon や Omnisphere ほど巨大ではないが、より統合的でモジュレーションが直感的。

## 比較
- **Vital**: 視覚的UIとドラッグ式モジュレーションは思想が近いが、Vital は wavetable 単一エンジンに特化。Pigments は6エンジン横断。
- **Surge XT**: 機能網羅型のハイブリッド。Pigments の方が UI が現代的・視覚的、Surge XT は機能数と拡張性で上回る。
- **Falcon (UVI)**: マルチエンジン・ハイブリッドという点で近いが、Falcon はモジュラー寄り＆スクリプト拡張可、Pigments はより統合的なフレームワーク。

## 参考情報
- [Arturia – Pigments 製品ページ](https://www.arturia.com/products/software-instruments/pigments/overview)
- [Arturia – Pigments details](https://static.arturia.net/products/analog-classics/pigments/details)
- [Sweetwater – Arturia Pigments 7](https://www.sweetwater.com/store/detail/Pigments7--arturia-pigments-7-polychrome-virtual-synthesizer-software)
- [Gearnews – Pigments 3 (harmonics, utilities, wavetables, Jupiter-8 filter)](https://www.gearnews.com/pigments-3-new-harmonics-utilities-wavetables-and-more/)
- [EDMProd – Arturia Pigments Synth](https://www.edmprod.com/arturia-pigments-synth/)
