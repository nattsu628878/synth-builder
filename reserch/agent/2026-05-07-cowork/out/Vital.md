# Vital

![Vital UI](https://vital.audio/images/social.png)

## 基本情報
- **開発元**: Matt Tytel（Vital Audio）
- **リリース年**: 2020年11月
- **謳っている種類**: Spectral Warping Wavetable Synthesizer（スペクトル変調型ウェーブテーブル）
- **ライセンス**: Basic版は無償、Plus／Pro 版は有償（GPLv3 のソースコードも公開）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC1", "type": "wavetable", "features": ["spectral warping", "wave warping", "audio-rate FM/RM/PM", "unison up to 16"] },
    { "name": "OSC2", "type": "wavetable", "features": ["spectral warping", "wave warping", "audio-rate FM/RM/PM", "unison up to 16"] },
    { "name": "OSC3", "type": "wavetable", "features": ["spectral warping", "wave warping", "audio-rate FM/RM/PM", "unison up to 16"] }
  ],
  "sound_sources": [
    { "name": "Sample", "type": "sample playback (loop / one-shot)" },
    { "name": "Noise", "type": "noise generator (custom samples可)" }
  ],
  "filters": [
    { "name": "Filter1", "type": "multimode", "modes": ["analog (12/24dB)", "ladder", "digital", "diode", "dirty", "phaser", "comb", "formant"], "blendable_dual_shape": true },
    { "name": "Filter2", "type": "multimode", "modes": ["analog (12/24dB)", "ladder", "digital", "diode", "dirty", "phaser", "comb", "formant"], "blendable_dual_shape": true }
  ],
  "amplifier": { "type": "voice level + master with envelope" },
  "modulation": {
    "lfo": [
      { "count": 4, "type": "drawable, looping, MSEG-like", "stereo_split": true }
    ],
    "envelope": [
      { "count": 3, "type": "ADSR with custom curves" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Chorus" }, { "name": "Compressor" }, { "name": "Delay" },
    { "name": "Distortion" }, { "name": "EQ" }, { "name": "Filter" },
    { "name": "Flanger" }, { "name": "Phaser" }, { "name": "Reverb" }
  ],
  "routing": "3 wavetable OSC + Sample + Noise → Filter1 / Filter2（serial / parallel切替可）→ Voice Amp → 8スロットの並べ替え可能エフェクトチェーン → Master Out。",
  "architecture_type": "wavetable synthesis with spectral / wave warping + modulation matrix"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 4 LFO（描画可能、ステレオ独立可）、3 ADSRエンベロープ（カスタムカーブ）、2 ランダム（perlin / sample-and-hold 等）、ノートプロパティ（pitch / velocity / aftertouch / MPE pressure / slide / lift）、マクロ4基。
- **モジュレーション・デスティネーション**: ほぼ全ての連続パラメータ。ソースをドラッグ＆ドロップで割り当て、量はスライダ、カーブは「Mod Remap」パネルで非線形化可能。
- **特徴**: 各モジュレーションの結果を波形ビジュアライザでリアルタイム可視化。モジュレーション量自体に対するモジュレーション（メタ・モジュレーション）も可能。

## UI・設計特徴
- **視覚的／抽象的**: 極めて視覚的。ウェーブテーブルは3D表示、LFO波形は描画式、モジュレーションが起こると対象パラメータの周りにアニメーション付きの帯（modulation halo）で範囲が表示される。
- **操作の思想**: 「直感的かつ深く」。Massive／Serum で確立されたドラッグ＆ドロップ・モジュレーションのワークフローをさらに洗練し、リアルタイム視覚フィードバックを強化。ウェーブテーブルエディタを内蔵し、画像／音声／数式から生成可能。

## 思想
- **何を簡単にしたいか**: ウェーブテーブル合成における「スペクトル領域での加工」を直感的に扱えるようにした。スペクトル・ワープと波形ワープを並列で持ち、視覚と聴覚の対応関係をリアルタイムで提示する。
- **何を犠牲にしているか**: FM／加算／グラニュラー／フィジカルモデリングといった「異なる合成エンジン」は持たない。1つのアーキテクチャに特化することで深さを得ている。マルチティンバー／レイヤーは持たない。
- **音作りの入口**: ウェーブテーブルの選択（または描画）→ Spectral / Wave Warp で形を変形 → フィルタとモジュレーションで動かす。
- **立ち位置**: Serum を強く意識した「次世代の無料ウェーブテーブルシンセ」。価格と視覚的UIで Serum に対抗する形で広まり、現代のウェーブテーブル系シンセのリファレンスの一つ。

## 比較
- **Serum (Xfer Records)**: 直接の比較対象。Vital はスペクトル・ワープがより強力で無料版でもフル機能、Serum はウェーブテーブル・エディタの完成度と FX チェーンで先行。
- **Massive (Native Instruments)**: モジュレーションをハンドルで割り当てる思想は共通。Vital は描画可能なLFOやスペクトル変調が加わり、より現代的。
- **Pigments (Arturia)**: 視覚的なモジュレーション可視化と複数エンジン（Vital は単一エンジン、Pigments は wavetable / virtual analog / sample / harmonic / utility 等を切替）。

## 参考情報
- [Vital 公式サイト](https://vital.audio/)
- [Bedroom Producers Blog – Matt Tytel Releases FREE Vital Wavetable Synthesizer](https://bedroomproducersblog.com/2020/11/24/vital/)
- [MusicTech – Vital is a new free wavetable synth with unique spectral warping](https://musictech.com/news/matt-tytel-vital-free-synth/)
- [LANDR Blog – Vital Synth: How to Use It and Where to Begin](https://blog.landr.com/vital-synth/)
- [RouteNote – Review: Vital by Matt Tytel](https://routenote.com/blog/vital-matt-tytel-review/)
- [KVR – Vital by Matt Tytel](https://www.kvraudio.com/product/vital-by-matt-tytel)
