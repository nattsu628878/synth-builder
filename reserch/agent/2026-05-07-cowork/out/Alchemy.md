# Alchemy（Logic Pro 付属）

![Alchemy UI](https://i.ytimg.com/vi/tf-Ny2CF9no/mqdefault.jpg)

## 基本情報
- **開発元**: 元 Camel Audio（2007年に同社初版リリース）→ 2015年1月に Apple が買収 → 2015年8月の Logic Pro X 10.2 で Logic／MainStage に統合
- **リリース年**: Camel Audio 版 2007年、Logic Pro 統合版 2015年8月
- **謳っている種類**: ハイブリッド・シンセ／サンプラー（Additive + Spectral + Granular + Sampler + Virtual Analog の5方式を1ソースで切替・併用可能）
- **ライセンス**: Logic Pro / MainStage に同梱（単体販売は終了）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [],
  "sound_sources": [
    {
      "name": "Source A",
      "type": "multi-element source",
      "elements": ["Additive (最大600部分音)", "Spectral", "Granular", "Sampler (multisample)", "Virtual Analog"],
      "elements_active": "1ソースに複数elementを同時に動かせる"
    },
    { "name": "Source B", "type": "same as A" },
    { "name": "Source C", "type": "same as A" },
    { "name": "Source D", "type": "same as A" }
  ],
  "filters": [
    { "name": "Filter1", "type": "multimode (LP/HP/BP/Notch、analog/digital/comb/formant等)" },
    { "name": "Filter2", "type": "multimode (同上)" }
  ],
  "amplifier": { "type": "per-source amp + master amp (AHDSR with curve shaping per stage)" },
  "modulation": {
    "lfo": [
      { "count": "複数 (8前後、ユーザー追加可)", "type": "standard waveforms + drawable shapes, tempo-syncable" }
    ],
    "envelope": [
      { "count": "複数 (per-source amp env + Mod rack で追加可)", "type": "AHDSR with per-stage curve" },
      { "type": "MSEG（描画式の多段エンベロープ）" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Effects Rack", "count": "複数スロット", "options": ["reverb (algorithmic / convolution)", "delay", "chorus", "flanger", "phaser", "distortion", "EQ", "compressor", "他多数"] }
  ],
  "routing": "Source A/B/C/D（各ソースは additive + spectral + granular + sampler + VA の elementを内包）→ Filter1 / Filter2（serial / parallel）→ Effects Rack → Master。各ソースは XY パッドや Performance Controls でモーフ／ブレンド可能。",
  "architecture_type": "multi-source hybrid synth/sampler (additive + spectral + granular + sampler + VA)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 複数 LFO（描画可能・テンポ同期可）、AHDSR エンベロープ（各ステージにカーブ）、MSEG、ステップシーケンサー、パフォーマンスコントロール（XY パッド、リボン）、ベロシティ／アフタータッチ／MPE。
- **モジュレーション・デスティネーション**: ほぼ全ての連続パラメータ。Modulation Rack 上のソースを、対象ノブにドラッグ＆ドロップして割り当て。Mod Matrix 上で深さ／カーブ／変調元を変調するメタ・モジュレーションも可能。
- **特徴**: 複数の Source を XY パッドでモーフさせる「Performance Controls」が設計の中心。再合成（resynthesis）された音色を additive / spectral / granular の各ドメインで個別にモジュレーションできる点が独自。

## UI・設計特徴
- **視覚的／抽象的**: 二層構造。Simple／Performance ビューは8つのスナップショットと XY パッドだけのシンプルな見た目で、Advanced ビューに切り替えると Source／Filter／Modulation／Master の全構造が露出する。
- **操作の思想**: 「直感的にも、深くにも」。XY パッドでプリセットを動かすだけでも演奏可能だが、Advanced に入れば加算合成の部分音まで個別編集できる。Logic 内蔵という前提もあり、初心者でも扱える層と職業作曲家の両方を対象。
- **特徴**: 任意のオーディオを「Import Audio」で取り込むと、加算／スペクトル／グラニュラーの各方式で同時にリサンプルされ、別ドメインから同じ素材を扱える。

## 思想
- **何を簡単にしたいか**: 「合成方式を選ばない音作り」。同一サンプルを additive / spectral / granular に再合成し、ドメインを横断したモーフや変調を可能にした。XY パッドによる音色モーフを「演奏インターフェース」として確立した。
- **何を犠牲にしているか**: クロスプラットフォーム性（macOS／Logic Pro 専用）。単体販売されておらず、開発も Apple 内部のため新機能のロードマップは外部からは見えにくい。プラグイン構造の透明性・拡張性は他のソフトシンセより低い。
- **音作りの入口**: プリセット → XY パッドで動かす → Source 追加 → 必要なら Advanced で additive／spectral 編集。
- **立ち位置**: Logic Pro 付属の「フラッグシップ・サウンドデザインツール」。商用ソフトシンセとして単体で見ても、Omnisphere や Falcon に並ぶマルチ合成ハイブリッドの代表格。

## 比較
- **Spectrasonics Omnisphere**: マルチソース＋大規模ライブラリの思想は近い。Omnisphere はライブラリと STEAM エンジンによるサンプル＋ハイブリッド、Alchemy は加算／スペクトル／グラニュラーの再合成エンジンの統合性で差別化。
- **UVI Falcon**: 複数の合成方式を切替えるハイブリッド・シンセ／サンプラーという点で最も近い。Falcon はモジュラー寄り、Alchemy はソース×4＋固定構造でより簡潔。
- **Native Instruments Razor**: 加算合成中心。Alchemy は加算を含む複数方式を統合している点で異なる。

## 参考情報
- [Apple Support – Alchemy overview in Logic Pro for Mac](https://support.apple.com/en-ca/guide/logicpro/lgsi2618652a/mac)
- [Apple Support – Alchemy modulation overview in Logic Pro for Mac](https://support.apple.com/guide/logicpro/alchemy-modulation-overview-lgsidbc6a2da/mac)
- [MusicRadar – Logic Pro's monster synth: The ultimate guide to Alchemy (Part 1)](https://www.musicradar.com/news/ultimate-guide-alchemy-logic-pro)
- [MusicRadar – Logic Pro's monster synth: The ultimate guide to Alchemy (Part 2)](https://www.musicradar.com/news/ultimate-guide-alchemy-logic-pro-2)
- [Sound on Sound – Logic Pro: Granular Resynthesis](https://www.soundonsound.com/techniques/logic-pro-granular-resynthesis)
- [MacRumors – Logic Pro X and MainStage Updated With Alchemy Integration](https://www.macrumors.com/2015/08/25/logic-pro-x-mainstage-alchemy-integration/)
- [MacRumors – Apple Acquires Camel Audio](https://www.macrumors.com/2015/02/23/apple-acquires-camel-audio/)
- [Logic Pro – Wikipedia](https://en.wikipedia.org/wiki/Logic_Pro)
