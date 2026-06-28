# Phase Plant

![Phase Plant UI](https://kilohearts.com/resources/media_dynamic/offers/phase_plant/social.png)

## 基本情報
- **開発元**: Kilohearts
- **リリース年**: 2019年
- **謳っている種類**: セミモジュラー・シンセ（generators / modulators / effects の3レーン構造、複数合成方式）
- **対応フォーマット**: VST / VST3 / AU / AAX / CLAP

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "Generator slot", "type": "open-ended", "options": ["Analog Oscillator", "Wavetable", "Sample player", "Granular", "Noise", "Aux Routing"] }
  ],
  "sound_sources": [
    { "note": "Generator スロットは必要なだけ追加可能。1パッチに複数のオシレータタイプを共存させられる。" }
  ],
  "filters": [
    { "name": "Filter Snapin", "type": "Snapinライブラリ内のフィルタ（Filter, Comb Filter, Formant Filter, Frequency Shifter, Resonator, etc）", "note": "フィルタは独立モジュールではなく Snapin レーンに自由に配置" }
  ],
  "amplifier": { "type": "generatorに内蔵のenvelope routing + master gain" },
  "modulation": {
    "lfo": [
      { "count": "open-ended", "type": "drawable, looping" }
    ],
    "envelope": [
      { "count": "open-ended", "type": "AHDSR + Curve Envelope（描画）" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Snapin Lanes", "count": "3レーン (group 1 / group 2 / master)", "options": ["Filter", "Comb", "Compressor", "Limiter", "Distortion", "Bitcrusher", "Chorus", "Flanger", "Phaser", "Reverb", "Delay", "Tape Stop", "Stereo", "EQ", "Convolver", "Tape Snapin 等 30+"] }
  ],
  "routing": "Generators レーンに任意の数のオシレータ／サンプラ／ノイズを配置 → 各 generator は group 1 / group 2 / master のいずれかの Snapin レーンへ送る → Snapin（FX）を縦に積んで信号処理 → Master Out。Modulator もレーンに自由に追加し、ドラッグでパラメータに割当て。",
  "architecture_type": "semi-modular hybrid (multi-generator + Snapin effect lanes)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: LFO、エンベロープ（ADSR / 描画式）、ランダム、Audio Follower、Note、MIDI CC、マクロ（最大8）、Aux Routing。必要なだけ追加できる。
- **モジュレーション・デスティネーション**: ほぼ全パラメータ。モジュレーター出力をパラメータにドラッグ＆ドロップ、または Modulator 上のドット → 対象パラメータをクリック。
- **特徴**: Audio-rate モジュレーション可。FM / AM / RM が generator 間で自由に組める。Snapin の各パラメータもモジュレーション対象。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的だが情報密度は高い。Generator は左、Modulator は中央、Snapin は右の縦レーンに並ぶ。波形プレビュー常時表示。
- **操作の思想**: 「自由に組み立てる」。固定アーキテクチャを持たず、必要なモジュールを必要なだけ追加して接続する。Reaktor や Bitwig Grid に近いが、もう少し制限を設けて使いやすくしている。
- **特徴**: Kilohearts 製の Snapin（フィルタ、ディレイ等のエフェクトプラグイン）は Phase Plant 内・DAW 上どちらでも同じものが使える。

## 思想
- **何を簡単にしたいか**: モジュラー・シンセの自由度を、Reaktor 的な「ケーブル接続」を見せずに直感的に提供すること。レーンとドラッグだけで複雑な構造を組める。
- **何を犠牲にしているか**: 固定アーキテクチャの「即戦力性」。プリセットからすぐ音を出せるが、構造が見えない初心者にはやや学習が必要。Snapin の追加購入で機能拡張する商業モデル。
- **音作りの入口**: Generator 追加 → 必要なフィルタ／FX を Snapin で追加 → Modulator を追加して接続。
- **立ち位置**: Vital / Serum 系の「単一エンジン視覚型」と、Reaktor / Bazille 系の「フルモジュラー」の中間。直感性と拡張性のバランスを取った2010年代後半の代表作。

## 比較
- **u-he Bazille**: フルモジュラー寄り。ケーブル接続が見える分自由度は最高だが、Phase Plant の方が組立てが速い。
- **Native Instruments Reaktor**: 究極のモジュラー環境。Phase Plant はそこまで自由ではないが、シンセとして完結している。
- **Surge XT**: 固定アーキテクチャだが12種オシレータで横展開。Phase Plant はオシレータ数を可変にできる点で異なる。

## 参考情報
- [Kilohearts – Phase Plant 製品ページ](https://kilohearts.com/products/phase_plant)
- [Kilohearts Docs – Phase Plant](https://kilohearts.com/docs/phase_plant)
- [Plugin Boutique – Phase Plant](https://www.pluginboutique.com/product/1-Instruments/4-Synth/5391-Phase-Plant)
- [Splice – Phase Plant by Kilohearts](https://splice.com/plugins/39120786-phase-plant-au-by-kilohearts)
- [Kilohearts Blog – Phase Plant Questions Answered](https://kilohearts.com/blog/phase_plant_questions_answered)
