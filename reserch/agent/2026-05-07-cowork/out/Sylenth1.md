# Sylenth1

![Sylenth1 UI](https://www.lennardigital.com/sylenth1/screenshot3thumb.jpg)

## 基本情報
- **開発元**: LennarDigital（Lennar Niehoff）
- **リリース年**: 2007年
- **謳っている種類**: バーチャルアナログ（subtractive）
- **対応フォーマット**: VST / VST3 / AU / AAX

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC A1", "type": "band-limited unison oscillator", "voices_per_note": 8, "waveforms": ["Saw", "Pulse", "HPulse", "QPulse", "Triangle", "Sine", "Noise", "TriSaw"] },
    { "name": "OSC A2", "type": "band-limited unison oscillator", "voices_per_note": 8 },
    { "name": "OSC B1", "type": "band-limited unison oscillator", "voices_per_note": 8 },
    { "name": "OSC B2", "type": "band-limited unison oscillator", "voices_per_note": 8 }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "white noise" }
  ],
  "filters": [
    { "name": "Filter A", "type": "analog modeled multimode (24/12dB LP, HP, BP) with overdrive + nonlinear saturation" },
    { "name": "Filter B", "type": "analog modeled multimode (24/12dB LP, HP, BP) with overdrive + nonlinear saturation" }
  ],
  "amplifier": { "type": "per-part amp + master amp" },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "tempo-syncable" }
    ],
    "envelope": [
      { "count": 4, "type": "ADSR (Amp A, Amp B, Mod Env 1, Mod Env 2)" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Arpeggiator" },
    { "name": "Distortion" },
    { "name": "Phaser" },
    { "name": "Chorus/Flanger" },
    { "name": "EQ" },
    { "name": "Delay" },
    { "name": "Reverb" },
    { "name": "Compressor" }
  ],
  "routing": "Part A（OSC A1+A2）→ Filter A、Part B（OSC B1+B2）→ Filter B、Master Filter（任意）→ FX チェーン → Out。1 ノート最大 32 ボイス（4OSC × 8 ユニゾン）。",
  "architecture_type": "virtual analog subtractive (4-OSC unison)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO、4 ADSR エンベロープ、ベロシティ、キーボード・トラッキング、モジュレーション・ホイール、アフタータッチ。
- **モジュレーション・デスティネーション**: モジュレーション・マトリクスで指定可能（10スロット程度、ピッチ／フィルタ／PWM／パン／FX量等）。
- **特徴**: 各オシレータにユニゾン制御（detune / pan / phase）が独立で備わり、太い音作りが容易。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的。アナログハードウェア風のクロームUIで、ノブとスイッチが整然と並ぶ。
- **操作の思想**: 「直感的・即戦力」。subtractive 合成の文法に忠実で、画面1枚で完結。プリセットを呼び出してすぐに使える設計。
- **特徴**: 1ノートあたり最大32ボイスの並列処理にもかかわらず CPU 負荷が極端に低いことで知られる。

## 思想
- **何を簡単にしたいか**: 「太く明るいリード／ベース／プラック」を、低CPUで素早く出すこと。EDM／トランス／ハウスでの即戦力性に特化。
- **何を犠牲にしているか**: ウェーブテーブル、FM、加算、グラニュラー等のモダンな合成方式は持たない。エフェクト数も最小限。
- **音作りの入口**: 4 OSC のユニゾンと detune → フィルタ → 簡単な FX。モジュレーション・マトリクスは小規模。
- **立ち位置**: 2000年代後半〜2010年代前半のトランス／プログレッシブハウスで圧倒的シェア。「スーパーソウ」サウンドの代表的ツール。

## 比較
- **Spire (Reveal Sound)**: 同じく EDM 向けの太いVAだが、Spire は wavetable 的な OSC モードを持ち、より現代的。
- **Sylenth1 と Massive (NI)**: 同年リリース。Sylenth1 は純粋VA、Massive は wavetable + セミモジュラーで方向性が真逆。
- **u-he Diva**: Diva は回路シミュレーションで「アナログらしさ」を追求。Sylenth1 は「アナログ風サウンドを軽快に出す」ことに特化。

## 参考情報
- [LennarDigital – Sylenth1](https://www.lennardigital.com/sylenth1/)
- [Vintage Synth Explorer – Lennar Digital Sylenth1](https://www.vintagesynth.com/lennar-digital/sylenth1)
- [KVR – Sylenth1 by LennarDigital](https://www.kvraudio.com/product/sylenth1-by-lennardigital)
- [KVR News – LennarDigital releases Sylenth1](https://www.kvraudio.com/news/lennardigital_releases_sylenth1_5961)
- [MusicTech – LennarDigital Sylenth1 Synthesizer Plugin](https://musictech.com/products/lennar-digital-sylenth-1-synthesizer-plugin/)
