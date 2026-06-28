# Hive 2

![Hive 2 UI](https://i.ytimg.com/vi/8XOQJkSnHfg/mqdefault.jpg)

## 基本情報
- **開発元**: u-he
- **リリース年**: Hive 1 が 2015年、Hive 2 が 2019年
- **謳っている種類**: モダンサウンド志向のサブトラクティブ＋ウェーブテーブル・シンセ（軽量＆即戦力）
- **対応フォーマット**: VST / VST3 / AU / AAX / CLAP

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC 1", "type": "stereo oscillator", "modes": ["9 waveforms", "Wavetable (140 included, splittable up to 16 parts)", "Sub", "Sync"], "unison_voices": 16 },
    { "name": "OSC 2", "type": "stereo oscillator", "modes": ["同上"], "unison_voices": 16 }
  ],
  "sound_sources": [
    { "name": "Sub OSC", "type": "sub-oscillator (各 OSC に内蔵)" },
    { "name": "Noise", "type": "noise generator" }
  ],
  "filters": [
    { "name": "Filter 1", "type": "multimode (LP, HP, BP, BR, Peaking, Comb, Reverb, Dissonant, Sideband)" },
    { "name": "Filter 2", "type": "multimode (同上)" }
  ],
  "amplifier": { "type": "voice amp + master gain" },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "standard + Shape Sequencer 2基（描画式16ステップ）" }
    ],
    "envelope": [
      { "count": 4, "type": "Amp Env + Mod Env 3基 (ADSR with curves)" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Distortion" },
    { "name": "Chorus" },
    { "name": "Delay" },
    { "name": "Phaser" },
    { "name": "EQ" },
    { "name": "Reverb" },
    { "name": "Compressor" }
  ],
  "routing": "OSC 1 + OSC 2 + Sub + Noise → Mixer → Filter 1 / Filter 2（serial / parallel 切替）→ Amp → 7スロット rearrangeable FX チェーン → Out。エンジンモード（Normal / Dirty / Clean）で全体のキャラクター切替可。",
  "architecture_type": "subtractive + wavetable hybrid (modern-sounding workhorse)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO、2 Shape Sequencer（16ステップ描画式）、Amp Env、3 Mod Env、Velocity / Aftertouch / MIDI CC / Macro。
- **モジュレーション・デスティネーション**: 12スロット × 2ターゲットのモジュレーション・マトリクス。各スロットには Curvature / Rectify / Quantize / Sample & Hold / Slew Rate のモディファイアが用意され、深さもモジュレーション可。
- **特徴**: モジュレーション量を別ソースで掛け合わせる「2-stage モジュレーション」が標準。Shape Sequencer は LFO とステップシーケンサーの中間。

## UI・設計特徴
- **視覚的／抽象的**: 中間。ノブ／スライダ中心だが、Shape Sequencer や Wavetable は視覚化されている。
- **操作の思想**: 「軽快に・モダンに」。Diva ほど CPU を食わず、Massive ほど見た目に頼らない、現代的なワークフローを目指す。
- **特徴**: u-he の中でも特に CPU 効率が良く、ライブ用途で多用される。エンジンモードによる音色キャラ切替（Normal / Dirty / Clean）。

## 思想
- **何を簡単にしたいか**: 「現代的なEDM／ベース／リード」を低 CPU で出すこと。Diva の負荷感や Bazille の複雑さを避け、Sylenth1／Spire と同じレイヤーで使える u-he 製シンセ。
- **何を犠牲にしているか**: 加算・グラニュラー・物理モデリングは持たない。1パッチで作れる音色の幅は広いが、巨大ハイブリッド（Omnisphere / Falcon）には及ばない。
- **音作りの入口**: OSC 波形（または wavetable）選択 → unison → フィルタ → モジュレーション → FX。
- **立ち位置**: u-he の「現代EDM／ポップス向けワークホース」。Sylenth1 や Spire の代替・進化形として設計。

## 比較
- **Sylenth1**: 同じく軽量VA。Hive 2 は wavetable と Shape Sequencer、より多様なフィルタモードで現代化。
- **Reveal Sound Spire**: 4 OSC のVAで EDM志向は同じ。Spire はより尖ったサウンド、Hive 2 はクリーンで多用途。
- **u-he Diva**: Diva は回路シミュで重く・アナログ的、Hive 2 は軽快でデジタル的。同じ u-he 内で対極。

## 参考情報
- [u-he – Hive 2 製品ページ](https://u-he.com/products/hive/)
- [KVR – Hive 2 by u-he](https://www.kvraudio.com/product/hive-2-by-u-he)
- [Thomann – u-he Hive 2](https://www.thomannmusic.com/u_he_hive_2.htm)
- [Uniphonic – u-he Hive 2 Review (2025)](https://uniphonic.com/u-he-hive-2-review/)
- [Sound7 – u-he Hive 2](https://sound7.com/products/u-he-hive-2)
