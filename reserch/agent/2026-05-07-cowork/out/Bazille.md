# Bazille

![Bazille UI](https://u-he.com/products/bazille/assets/images/uhe-bazille-splash-photo-studio-setup-1100x350.jpg)

## 基本情報
- **開発元**: u-he
- **リリース年**: 2014年
- **謳っている種類**: デジタル・モジュラー・シンセ（PD + FM + Fractal Resonance）
- **対応フォーマット**: VST / VST3 / AU / AAX / CLAP

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    {
      "name": "Digital OSC 1",
      "type": "digital multi-mode",
      "sections": ["Pitch", "Phase / FM", "Phase Distortion", "Fractal Resonance", "Outputs"]
    },
    { "name": "Digital OSC 2", "type": "digital multi-mode (上に同じ)" },
    { "name": "Digital OSC 3", "type": "digital multi-mode" },
    { "name": "Digital OSC 4", "type": "digital multi-mode" }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "noise generator" }
  ],
  "filters": [
    { "name": "Multimode Filter 1", "type": "LP/HP/BP/Notch (analog modeled)" },
    { "name": "Multimode Filter 2", "type": "LP/HP/BP/Notch (analog modeled)" }
  ],
  "amplifier": { "type": "VCA modules with per-voice envelope" },
  "modulation": {
    "lfo": [
      { "count": 4, "type": "selectable shape, tempo-syncable" }
    ],
    "envelope": [
      { "count": 4, "type": "ADSR + Multi-Segment" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Delay" },
    { "name": "Phaser" },
    { "name": "Spring Reverb (Sparkverb 由来)" }
  ],
  "routing": "セミ・モジュラー：4 Digital OSC + Noise → 各種パッチケーブルで Filter / VCA / FX に接続。出力先は Filter1, Filter2, Direct, Delay 等から選択。Mapping Generator や Sample & Hold 等の補助モジュールも接続可。最終的に Output → FX → Out。",
  "architecture_type": "digital modular (Phase Distortion + FM + Fractal Resonance)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 4 LFO、4 エンベロープ、Mapping Generator（任意のカーブ）、Sample & Hold、Quantizer、Lag Generator、ノートプロパティ。
- **モジュレーション・デスティネーション**: パッチケーブルで任意のモジュールに接続。各モジュレーション入力には専用の量つまみ。
- **特徴**: 各オシレータの「Phase / FM」セクションでオペレータ間 FM が可能。Fractal Resonance により1つの波形から鋸歯／矩形のような豊かな倍音を生成。Phase Distortion は Casio CZ シリーズ風の音色変化を提供。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的＋モジュラー風。実際にケーブルが画面上に描かれ、複数の接続が交差する。
- **操作の思想**: 「自由に組み立てる」。固定アーキテクチャを持たず、入出力を全てケーブルで接続。Reaktor や Bitwig Grid に近いが、モジュール数は固定で扱いやすい。
- **特徴**: u-he 独自のデジタル合成（PD + FM + Fractal Resonance）を1パッケージに集約。アナログ風ではなく「デジタルらしい」尖ったサウンド。

## 思想
- **何を簡単にしたいか**: デジタルならではの音色（PD、FM、Fractal）を、モジュラーの自由度で組み合わせて使えるようにすること。
- **何を犠牲にしているか**: アナログ的な太さは Diva に譲る。プリセットからすぐ音を出せるが、構造が見えない初心者にはケーブル配線の理解が必要。
- **音作りの入口**: OSC のセクション（Pitch / PD / Fractal）を弄る → ケーブルでフィルタや VCA に接続 → モジュレーション。
- **立ち位置**: u-he の「実験的・モジュラー寄り」枠。Diva（アナログ）、Hive（モダン）、ACE（仮想モジュラー）、Bazille（デジタルモジュラー）と棲み分け。

## 比較
- **u-he ACE**: 同じく u-he のセミモジュラーだが、ACE はアナログモデリング、Bazille はデジタル合成。
- **Phase Plant (Kilohearts)**: モジュラー寄りシンセだがケーブルではなくレーン式。Bazille の方が自由度は高いが取っつきにくい。
- **Native Instruments Reaktor**: 究極のモジュラー環境。Bazille は Reaktor よりは小規模だが、PD/FM/Fractal という独自の合成方式に特化。

## 参考情報
- [u-he – Bazille 製品ページ](https://u-he.com/products/bazille/)
- [u-he – Bazille User Guide PDF](https://u-he.com/downloads/manuals/plugins/bazille/Bazille-user-guide.pdf)
- [Sound on Sound – U-he Bazille レビュー](https://www.soundonsound.com/reviews/u-he-bazille)
- [u-he – BazilleCM (Computer Music edition)](https://u-he.com/products/bazillecm/)
- [ADSR – Bazille](https://www.adsrsounds.com/product/software/u-he-bazille-digital-modular-virtual-synthesis/)
