# Falcon

![Falcon UI](https://i.ytimg.com/vi/ba_LdBO1ztM/mqdefault.jpg)

## 基本情報
- **開発元**: UVI
- **リリース年**: 2015年（最新は Falcon 3）
- **謳っている種類**: クリエイティブ・ハイブリッド・インストゥルメント（24種のオシレータ／合成方式 + サンプラー + IRCAM granular + スクリプト拡張）
- **対応フォーマット**: VST / VST3 / AU / AAX / Standalone

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    {
      "name": "Oscillator (24 種)",
      "type": "selectable",
      "categories": [
        "Sample (Standard / Slice / Stretch / Granular)",
        "Synth (Analog, Analog Stack, FM, Wavetable, Pluck 物理モデリング)",
        "IRCAM (IRCAM Granular, IRCAM Multi Granular, IRCAM Stretch, IRCAM Scrub)",
        "Other (Drum, Organ, Noise, Audio Input)"
      ],
      "limit": "オシレータ数・タイプともに無制限（CPU が許す限り）"
    }
  ],
  "sound_sources": [
    { "name": "Multi-layer Program Architecture", "structure": "Program → Layer（複数）→ Keygroup（複数）→ Oscillator（複数）"}
  ],
  "filters": [
    { "name": "Filter modules", "type": "multimode", "options": "30+ filter types（analog / state-variable / formant / comb / vowel / phase / shelf 等）", "note": "FX rack 内に挿入する形式" }
  ],
  "amplifier": { "type": "per-keygroup amp + per-layer amp + program amp" },
  "modulation": {
    "lfo": [
      { "count": "open-ended", "type": "standard / step / chaos / drunk 等" }
    ],
    "envelope": [
      { "count": "open-ended", "type": "ADSR / Multi-Envelope / Drag Envelope / Analog ADSR" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Effects (100+)", "categories": ["Delays", "Reverbs", "Modulation", "Filters", "Equalizers", "Amps and Stereo", "Drive and Distortions", "Dynamics", "Analysis", "Pitch (Falcon 3 新規)"] }
  ],
  "routing": "Program → Layer（複数）→ Keygroup（複数）→ Oscillator（複数）の階層構造。各レベルにイベントプロセッサ／FX/モジュレーションを挿入可能。最終的に Master FX → Out。階層のどこにでもFX / モジュレーション を挿入できる。",
  "architecture_type": "creative hybrid sampler/synth (multi-layer architecture, 24 oscillator types, IRCAM tech)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 複数の LFO（multiple shapes）、複数のエンベロープ（標準 / Multi-Envelope / Drag Envelope）、Step Modulator、Chaos、Drunk、Macro、ベロシティ／ノート／MPE。
- **モジュレーション・デスティネーション**: ほぼ全パラメータ。モジュレーション・ソースを Drop Zone にドラッグして割当て、深さ／極性／量のモジュレーションを設定。
- **特徴**: イベント・プロセッサで MIDI レベルのスクリプト変調も可能。Lua スクリプティングで独自モジュレーションも書ける。

## UI・設計特徴
- **視覚的／抽象的**: 中間。階層ナビゲータが左、選択中のモジュールが中央、モジュレーション/FX が下部に表示される。情報密度は高め。
- **操作の思想**: 「上限のない作り込み」。プログラム階層を深く掘って音色を組み立てる、サンプル系プロデュース寄りのワークフロー。
- **特徴**: UVI のサンプル製品（Soundbanks）のフォーマットである UFS のホストでもある。Lua スクリプトによるカスタムスクリプト機能で、商用音色の挙動を自前で変更可能。

## 思想
- **何を簡単にしたいか**: 「サンプラーとシンセの境界をなくす」。サンプル再生からウェーブテーブル、IRCAM 製のグラニュラー、物理モデリングまで、同一の階層構造で扱う。
- **何を犠牲にしているか**: 即戦力性。プリセットからすぐ音は出せるが、構造を理解しないと深い編集はできない。CPU 負荷も大きい。
- **音作りの入口**: プリセット → Layer / Keygroup を増やす → オシレータタイプを切替えて重ねる → モジュレーション／FX を任意の階層に挿入。
- **立ち位置**: ハイブリッド・サンプラー／シンセの「最高峰の自由度」。Omnisphere は完成品ライブラリ志向、Falcon は「自分で作る」サンプル＆シンセ環境。Native Instruments Kontakt と直接の競合（Kontakt はサンプラー寄り）。

## 比較
- **NI Kontakt**: スクリプト可能なサンプラー。Kontakt はサンプラーが本籍、Falcon はサンプラー＋シンセ統合。
- **Spectrasonics Omnisphere 2**: 巨大ハイブリッド。Omnisphere は完成品ライブラリ＋STEAM固定構造、Falcon は階層自由＋拡張可能。
- **HALion (Steinberg)**: 同じく階層型ハイブリッドサンプラー／シンセ。Falcon の方がモダン UI と IRCAM 技術で先行。

## 参考情報
- [UVI – Falcon 公式](https://www.uvi.net/falcon)
- [JRR Shop – UVI Falcon](https://www.jrrshop.com/uvi-falcon.html)
- [KVR – Falcon by UVI](https://www.kvraudio.com/product/falcon-by-uvi)
- [Sweetwater – UVI Falcon 3](https://www.sweetwater.com/store/detail/UVIFalcon3--uvi-falcon-3-hybrid-synthesizer-software)
- [Bedroom Producers Blog – UVI Falcon Review](https://bedroomproducersblog.com/2016/04/15/uvi-falcon-review/)
- [Rekkerd – Review: Falcon 3 Creative Hybrid Instrument by UVI](https://rekkerd.org/review-falcon-3-creative-hybrid-instrument-by-uvi/)
