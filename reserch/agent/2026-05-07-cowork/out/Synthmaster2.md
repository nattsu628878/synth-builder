# SynthMaster 2

![SynthMaster 2 UI](https://i.ytimg.com/vi/oYED0TyFA_A/mqdefault.jpg)

## 基本情報
- **開発元**: KV331 Audio
- **リリース年**: SynthMaster 2 系統は2012年以降。最新は SynthMaster 2.9（2017〜継続更新）
- **謳っている種類**: セミモジュラー・ハイブリッド（VAnalog + additive + wavetable + wavescanning + PM/FM/PWM/RM/AM + 物理モデリング + SFZ サンプル再生）
- **対応フォーマット**: VST / VST3 / AU / AAX / iOS

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    {
      "name": "OSC（Layer ごとに複数）",
      "type": "selectable",
      "modes": ["Basic (single-cycle / sample / SFZ)", "Additive (8 basic OSC スタック)", "Wavetable (256 frame まで)", "Vector (4 Basic OSC を XY ミックス)"],
      "unison_voices": 8
    }
  ],
  "sound_sources": [
    { "name": "Modulator OSC", "type": "他 OSC を変調する補助オシレータ", "note": "FM 等で使用" },
    { "name": "SFZ Sample Player", "type": "SFZ 形式のマルチサンプル再生" }
  ],
  "filters": [
    {
      "name": "Filter (Layer ごとに 2)",
      "type": "multimode",
      "categories": ["Digital", "VAnalog", "Ladder", "Diode Ladder", "State Variable", "Bite"],
      "note": "フィルタ前後にカスタム distortion 可"
    }
  ],
  "amplifier": { "type": "per-layer amp + master gain" },
  "modulation": {
    "lfo": [
      { "count": "複数", "type": "standard + 描画式" }
    ],
    "envelope": [
      { "count": "複数", "type": "ADSR + 2D Envelope + Multistage Envelope" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Insert FX", "count": "Layer ごとに 5 スロット", "options": "13 種類のエフェクト（Reverb, Delay, Chorus, Distortion, EQ, Compressor, Vocoder 等）" },
    { "name": "Send FX Bus", "count": 2 }
  ],
  "routing": "1パッチ = 2 Layer。各 Layer 内で OSC（複数）+ Modulator → Filter1 / Filter2（serial / parallel）→ 5 Insert FX → 2 Global Send Bus → Out。Layer 間でも Modulator 経由で FM／AM 可。",
  "architecture_type": "semi-modular hybrid (VAnalog + additive + wavetable + wavescanning + PM/FM/PWM/RM/AM + physical modeling + SFZ)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 95種以上のモジュレーション・ソース（ADSR エンベロープ、2D エンベロープ、Multistage エンベロープ、LFO、KeyScaler、Easy Parameter、Vocoder バンド、MIDI Velocity / Aftertouch / Pitch Bend / CC 等）。
- **モジュレーション・デスティネーション**: 650以上。マトリクスは64スロット、視覚フィルタリング付。
- **特徴**: Modulator は Basic OSC と同じ実体で、他オシレータの位相をモジュレーションして FM 等を構成可能。マトリクス上で目視で見分けやすいフィルタリング機能。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的＋情報密度高め。タブで Edit / Easy / Browser を切替。Easy Parameters は8マクロでプリセット中心の操作を可能にする。
- **操作の思想**: 「全方位を網羅」。1プラグインで合成方式を全種カバー。プリセットは膨大（1000+）。
- **特徴**: 老舗の長期更新型シンセ。SFZ 互換ライブラリ再生でサンプラー機能も持つ。iOS 版が単体販売されており、モバイルでも使える。

## 思想
- **何を簡単にしたいか**: 「全合成方式の網羅」。VAnalog から物理モデリング、サンプル再生まで1プラグインで完結させ、別シンセを起動する必要をなくす。
- **何を犠牲にしているか**: UI の現代性。Vital や Pigments 系の視覚化はなく、メニューとマトリクスで操作する。学習曲線も急。
- **音作りの入口**: プリセット → Easy Parameters でマクロ操作 → 必要なら Edit で深い編集。
- **立ち位置**: Surge XT と双璧をなす「機能網羅型ハイブリッド」。Surge XT がオープンソース志向、SynthMaster 2 は商用＋膨大なプリセット路線。

## 比較
- **Surge XT**: 機能網羅型のハイブリッドという点で最も近い。Surge XT はオープンソース＆ JUCE 製で軽快、SynthMaster 2 は商用で SFZ サンプル再生も統合。
- **u-he Zebra2 / Zebra 3**: モジュラー的な発想は近いが、SynthMaster 2 はより「合成方式の数」で攻める。
- **Tone2 Icarus**: 同じく多合成方式型。SynthMaster 2 の方が古くからあり、合成方式の数とプリセット数で先行。

## 参考情報
- [KV331 Audio – 公式](https://www.kv331audio.com/)
- [KV331 Audio – SynthMaster 2.9](https://kv331audio.com/synthmaster.aspx)
- [B&H – SynthMaster 2.9](https://www.bhphotovideo.com/c/product/1090821-REG/synthmaster_11_33121_synthmaster.html)
- [ADSR – SynthMaster](https://www.adsrsounds.com/product/software/synthmaster/)
- [App Store – SynthMaster 2 for iOS](https://apps.apple.com/us/app/synthmaster-2/id1566704584)
