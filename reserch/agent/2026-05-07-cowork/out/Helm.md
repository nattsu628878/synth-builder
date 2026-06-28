# Helm

![Helm UI](https://tytel.org/static/images/helm_screenshot.png)

## 基本情報
- **開発元**: Matt Tytel
- **リリース年**: 2015年（GPLv3 オープンソース、継続更新は限定的）
- **謳っている種類**: モダン・ポリフォニック・サブトラクティブ・シンセ（軽量＆強力なモジュレーション）
- **対応フォーマット**: LV2 / VST / VST3 / AU / Standalone（Linux / macOS / Windows）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC 1", "type": "anti-aliased basic oscillator", "waveforms_count": 15 },
    { "name": "OSC 2", "type": "anti-aliased basic oscillator", "waveforms_count": 15 }
  ],
  "sound_sources": [
    { "name": "Sub OSC", "type": "sub-oscillator with waveform shaping" },
    { "name": "Noise", "type": "noise generator" },
    { "name": "Cross Modulation", "type": "OSC1 → OSC2 のクロスモジュレーション" }
  ],
  "filters": [
    {
      "name": "Filter",
      "type": "multimode",
      "modes": ["Low Pass", "High Pass", "Band Pass", "Notch", "Low Shelf", "High Shelf", "All Pass", "Formant"]
    }
  ],
  "amplifier": { "type": "voice amp + master gain" },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "LFO (Mono/Poly), Step Sequencer" }
    ],
    "envelope": [
      { "count": 3, "type": "ADSR (Amp + Mod 2基)" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Stutter" },
    { "name": "Delay" },
    { "name": "Reverb" }
  ],
  "routing": "OSC 1 + OSC 2 + Sub + Noise → Mixer → Filter → Amp → Stutter → Delay → Reverb → Out。32-voice polyphony。",
  "architecture_type": "modern subtractive (with wavetable-style waveform shaping)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO、Step Sequencer、3 ADSR エンベロープ、Velocity、Aftertouch、Mod Wheel、Random、Note。
- **モジュレーション・デスティネーション**: ほぼ全パラメータ。モジュレーション・ソースから対象ノブにドラッグ＆ドロップで割当て、ノブ周りに modulation halo として量を表示。
- **特徴**: モジュレーションが起こると、対象ノブの周囲にアニメーション付きの帯（halo）が表示される。Vital に先行する Matt Tytel の「視覚化されたモジュレーション」の原型。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的。波形・LFO・モジュレーション・ハロー全てがリアルタイム表示。
- **操作の思想**: 「軽量だが本格的」。中堅商用シンセに匹敵する機能を、Linux でも動作する完全フリー＆オープンソースで提供。
- **特徴**: ARM／Linux ネイティブ対応で、Raspberry Pi 等の小型 Linux デバイスでも動く。

## 思想
- **何を簡単にしたいか**: 「現代的な視覚モジュレーションを誰でも触れる」こと。Vital へつながる Matt Tytel の設計思想（視覚化＋ドラッグ＆ドロップ・モジュレーション）の出発点。
- **何を犠牲にしているか**: ウェーブテーブル、サンプル、グラニュラー、複数フィルタ、複雑な FX 等は持たない。Vital が出てからは Tytel の主力ではなくなり、更新は限定的。
- **音作りの入口**: OSC 波形選択 → クロスモジュレーション → フィルタ → モジュレーション。
- **立ち位置**: 「無償・軽量・モダン UI」の三拍子を 2015 年時点で実現したパイオニア。後の Vital や Surge XT の流れを生んだとも言える。

## 比較
- **Vital**: 同じ Matt Tytel 製で、Helm の「視覚化された subtractive」を wavetable に進化させたもの。
- **Surge XT**: 同じく無償・OSS。Surge XT は機能網羅型、Helm はミニマルかつ視覚的。
- **TAL-NoiseMaker**: 軽量・無償の subtractive シンセ仲間。TAL はよりクラシック、Helm はモダン UI と視覚化で差別化。

## 参考情報
- [Helm 公式 – tytel.org/helm](https://tytel.org/helm/)
- [GitHub – mtytel/helm](https://github.com/mtytel/helm)
- [KVR – Helm by Matt Tytel](https://www.kvraudio.com/product/helm-by-matt-tytel)
- [Splice – helm by Matt Tytel](https://splice.com/plugins/1762026-helm-vst-au-by-matt-tytel)
- [LinuxLinks – Helm](https://www.linuxlinks.com/helm-create-electronic-music-polyphonic-synthesizer/)
