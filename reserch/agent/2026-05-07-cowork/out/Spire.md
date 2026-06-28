# Spire

![Spire UI](https://i.ytimg.com/vi/P0CwaVdZ1I4/mqdefault.jpg)

## 基本情報
- **開発元**: Reveal Sound
- **リリース年**: 2012年
- **謳っている種類**: 4 OSC のポリフォニック・バーチャルアナログ＋ウェーブテーブル風オシレータ
- **対応フォーマット**: VST / VST3 / AU / AAX

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC 1", "type": "polymorphing", "modes": ["Classic", "Noise", "FM", "AMSync", "SawPWM", "HardFM", "Vowel"], "unison_voices": 9 },
    { "name": "OSC 2", "type": "polymorphing", "modes": ["Classic", "Noise", "FM", "AMSync", "SawPWM", "HardFM", "Vowel"], "unison_voices": 9 },
    { "name": "OSC 3", "type": "polymorphing", "modes": ["Classic", "Noise", "FM", "AMSync", "SawPWM", "HardFM", "Vowel"], "unison_voices": 9 },
    { "name": "OSC 4", "type": "polymorphing", "modes": ["Classic", "Noise", "FM", "AMSync", "SawPWM", "HardFM", "Vowel"], "unison_voices": 9 }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "noise generator" }
  ],
  "filters": [
    { "name": "Filter 1", "type": "multimode", "models": ["Perfecto", "Infecto", "Acido", "Scorpio", "Combo", "Shaper"] },
    { "name": "Filter 2", "type": "multimode", "models": ["Perfecto", "Infecto", "Acido", "Scorpio", "Combo", "Shaper"] }
  ],
  "amplifier": { "type": "voice amp + master gain" },
  "modulation": {
    "lfo": [
      { "count": 4, "type": "tempo-syncable" }
    ],
    "envelope": [
      { "count": 4, "type": "ADSR (Amp + Mod Env 3基)" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Distortion / Drive" },
    { "name": "Phaser" },
    { "name": "Chorus" },
    { "name": "Equalizer" },
    { "name": "X-Mod" },
    { "name": "Delay" },
    { "name": "Reverb" }
  ],
  "routing": "OSC 1〜4 + Noise → Mixer → Filter 1 / Filter 2（serial / parallel）→ Amp → FX チェーン（5+） → Out。各 OSC は最大9ボイスのユニゾン、ピッチ／フェーズの細かな制御が可能。",
  "architecture_type": "virtual analog with polymorphing oscillators (subtractive hybrid)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 4 LFO、4 ADSR エンベロープ、ベロシティ／キーボード／アフタータッチ／モジュレーション・ホイール、Step Sequencer。
- **モジュレーション・デスティネーション**: モジュレーション・マトリクスで指定（10スロット程度）。
- **特徴**: 「Unison Spread」を独立して制御し、ピッチ・パン・フェーズの広がりを精密に作れる。FM／AMSync／HardFM 等のオシレータモードでデジタル的な硬さも出せる。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的（ハードウェア風）。クロームの大きなノブと暗い背景、左右対称の配置。
- **操作の思想**: 「太く煌びやかな EDM 音色を即戦力で」。プリセット中心のワークフローに最適化されており、ジャンル特化型。
- **特徴**: 著名な EDM／プログレッシブハウスのプロデューサー（Hardwell など）が積極的に採用したことで一気に普及。

## 思想
- **何を簡単にしたいか**: 「EDM／プログレッシブの太く煌びやかなリード／プラック／パッド」を、Sylenth1 より現代的でリッチに出すこと。
- **何を犠牲にしているか**: ウェーブテーブルやサンプル、グラニュラー等の現代的合成方式は持たない。アナログ風よりはデジタル寄りの音色傾向で、Diva 系のリアリズムは追求していない。
- **音作りの入口**: OSC モード選択 → ユニゾンとデチューン → フィルタ → FX。
- **立ち位置**: EDM／プログレッシブハウス／トランスでの「Sylenth1 の次」に来る選択肢。Sylenth1 が VA の極み、Spire は VA + ウェーブテーブル風モードの拡張版。

## 比較
- **Sylenth1**: 直接の比較対象。Sylenth1 の方が CPU 軽くシンプル、Spire はオシレータモードが多くより多彩。
- **u-he Hive 2**: クリーンな現代EDM志向は近い。Hive 2 はwavetable直接対応＆豊富なフィルタモード、Spire はオシレータモードのバリエーションで対抗。
- **Massive (NI)**: ウェーブテーブル＋セミモジュラーで方向性は異なる。Spire はより「即戦力プリセット」型。

## 参考情報
- [Reveal Sound 公式](https://www.reveal-sound.com/)
- [Spire (synthesizer) – Wikipedia](https://en.wikipedia.org/wiki/Spire_(synthesizer))
- [KVR – Spire by Reveal Sound](https://www.kvraudio.com/product/spire-by-reveal-sound)
- [Plugin Boutique – Spire](https://www.pluginboutique.com/product/1-Instruments/4-Synth/3187-Spire)
- [Best Service – Spire](https://www.bestservice.com/en/spire.html)
