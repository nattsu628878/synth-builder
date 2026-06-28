# Surge XT

![Surge XT UI](https://surge-synthesizer.github.io/images/hero_dark.png)

## 基本情報
- **開発元**: Surge Synth Team（オリジナルは Vember Audio / Claes Johanson 製作）
- **リリース年**: オリジナル Surge は 2005年、2018年9月に GPL3 でオープンソース化、Surge XT として再構築されたバージョンは 2022年初頭に正式リリース（2021年から JUCE への移行作業を開始）
- **謳っている種類**: ハイブリッド・シンセ（subtractive / wavetable / FM / additive / 物理モデル風 を1つのアーキテクチャで提供）
- **ライセンス**: 完全フリー＆オープンソース（GPLv3）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC1", "type": "selectable", "algorithms": ["Classic", "Modern", "Wavetable", "Window", "Sine", "FM2", "FM3", "String", "Twist", "Alias", "S&H Noise", "Audio Input"] },
    { "name": "OSC2", "type": "selectable", "algorithms": ["Classic", "Modern", "Wavetable", "Window", "Sine", "FM2", "FM3", "String", "Twist", "Alias", "S&H Noise", "Audio Input"] },
    { "name": "OSC3", "type": "selectable", "algorithms": ["Classic", "Modern", "Wavetable", "Window", "Sine", "FM2", "FM3", "String", "Twist", "Alias", "S&H Noise", "Audio Input"] }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "white/pink/colorable noise generator" },
    { "name": "Audio Input", "type": "external audio input as oscillator" },
    { "name": "Ring Mod 1×2 / 2×3", "type": "ring modulation between osc pairs" }
  ],
  "filters": [
    {
      "name": "Filter1 / Filter2",
      "type": "multimode",
      "modes": ["LP/HP/BP/Notch (12/24dB)", "Vintage Ladder (Moog風)", "K35", "Diode Ladder", "OB-Xd", "Comb", "Sample & Hold", "Allpass", "他複数"]
    }
  ],
  "amplifier": { "type": "voice amp with waveshaper (43 shapes) inserted between filters" },
  "modulation": {
    "lfo": [
      { "count": 6, "note": "voice 3 + scene 3。各 LFO は 通常LFO / step sequencer / MSEG / envelope を波形切替で兼ねる" }
    ],
    "envelope": [
      { "count": 2, "type": "Amp EG + Filter EG（DAHDSR）。これに加え 6 LFO のうちエンベロープ形状で動作させたものが追加可能" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Send FX", "count": 4 },
    { "name": "Scene Insert FX", "count": 4 },
    { "name": "Global Insert FX", "count": 4 },
    { "note": "合計12スロットのFX。各スロットに30以上のエフェクトから選択可（reverb, delay, chorus, distortion, vocoder, neuron, exciter, conditioner, EQ, rotary 等）" }
  ],
  "routing": "1パッチに 2 Scene（A/B、それぞれが完全な合成エンジン）。各 Scene 内で OSC1/2/3 + Noise → Mixer（Ring Mod 含む）→ Filter1 → Waveshaper → Filter2（serial / parallel 切替）→ Amp。Scene 出力 → Scene Insert FX → Global Insert FX → Send FX → Master Out。",
  "architecture_type": "hybrid (subtractive + wavetable + FM + physical modeling風) with dual-scene voice architecture"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 6 LFO（voice 3、scene 3。各々が通常LFO / step seq / MSEG / envelope を兼ねる）、Amp EG、Filter EG、Velocity / Aftertouch / MPE / Pitch Bend / Note / Polyphonic Aftertouch / Macro（8〜16）／Random／Alternate／Channel AT 等。
- **モジュレーション・デスティネーション**: ほぼ全ての連続パラメータ。Voice モジュレータは voice 単位、Scene モジュレータは scene 単位で動作。
- **割り当て方法**: 上部のモジュレーション・ルーティング・バーから「edit」モードに入ると、すべての対応パラメータがハイライトされ、クリックして量を入力する方式。

## UI・設計特徴
- **視覚的／抽象的**: やや抽象的。情報密度が高く、機能ごとにタブ／セクションが分かれている。波形やLFO形状はリアルタイム表示されるが、ノブとリストが中心の「機能網羅型UI」。
- **操作の思想**: 「深く、徹底的に」。商用シンセの数倍に及ぶオシレータ／フィルタ／FXの種類を網羅し、上級者がパッチを組み立てるための道具立てを優先。スクリーン上でラベルとリストを読みながら操作する場面が多い。
- **その他**: Microtuning（MTS-ESP / Scala）、MPE、CLAP、LV2、VST3、AU、スタンドアローンに完全対応。

## 思想
- **何を簡単にしたいか**: 「複数の合成方式を一つのプラグインで切り替える」こと。OSC ごとに 12種のアルゴリズムを切替えられるため、subtractive、wavetable、FM、物理モデル風（String、Twist）、ノイズ系を同じUI／同じモジュレーションで扱える。
- **何を犠牲にしているか**: 視覚的なシンプルさと「触って分かる」直感性。情報量が多くUIが密で、初心者には学習曲線が急。プリセット数とコミュニティに依存する側面もある。
- **音作りの入口**: OSC アルゴリズムの選択 → Mixer での3OSCバランス → フィルタ／ウェーブシェイパー → モジュレーション。
- **立ち位置**: 商用シンセ（Serum, Massive, Pigments）に肩を並べる「無料・オープンソースのフラッグシップ」。1パッチに2シーン、12スロットFX、6マルチ機能LFOなど、機能数では商用品を凌駕する場面も多い。

## 比較
- **Pigments (Arturia)**: 複数の合成エンジンを切替えられる思想は同じ。Pigments の方が UI が視覚的で取っつきやすく、Surge XT は機能と拡張性で上回る。
- **Vital / Serum**: 単一エンジン（wavetable）に深く特化。Surge XT は逆に幅で勝負する設計。
- **u-he Diva / Bazille**: u-he 系は「アナログ／モジュラー再現」に特化。Surge XT は再現よりも「合成方式の網羅」が思想。

## 参考情報
- [Surge 公式サイト](https://surge-synthesizer.github.io/)
- [Surge XT User Manual](https://surge-synthesizer.github.io/manual-xt/)
- [Surge – History](https://surge-synthesizer.github.io/about/)
- [GitHub – surge-synthesizer/surge](https://github.com/surge-synthesizer/surge)
- [KVR – Surge XT by Surge Synth Team](https://www.kvraudio.com/product/surge-xt-by-surge-synth-team)
- [Bedroom Producers Blog – Vember Audio Surge Synthesizer Is Now Open-Source](https://bedroomproducersblog.com/2018/09/25/vember-audio-surge-open-source/)
- [AudioTechnology – Vember Audio/Surge Synthesiser: Surge XT](https://www.audiotechnology.com/free-stuff/vember-audio-surge-synthesiser-surge-xt)
