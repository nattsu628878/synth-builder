# Massive

![Massive UI](https://upload.wikimedia.org/wikipedia/commons/thumb/d/d3/NI_massive_1.5.5_standalone_macOS_12.1.png/640px-NI_massive_1.5.5_standalone_macOS_12.1.png)

## 基本情報
- **開発元**: Native Instruments
- **リリース年**: 2007年
- **謳っている種類**: Wavetable（Wave Scanning方式）／セミモジュラー
- **ポリフォニー**: 16ボイス

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC1", "type": "wavetable", "wavetables": 85, "intra-osc_modulation": ["wave position", "spectrum", "formant"] },
    { "name": "OSC2", "type": "wavetable", "wavetables": 85, "intra-osc_modulation": ["wave position", "spectrum", "formant"] },
    { "name": "OSC3", "type": "wavetable", "wavetables": 85, "intra-osc_modulation": ["wave position", "spectrum", "formant"] }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "noise generator" },
    { "name": "Feedback", "type": "feedback bus" },
    { "name": "Modulation OSC", "type": "audio-rate modulator (no audio output)" }
  ],
  "filters": [
    { "name": "Filter1", "type": "multimode", "modes": ["LP2", "LP4", "HP2", "HP4", "BP", "BR", "Allpass", "Double Notch", "Scream", "Daft", "Comb", "Acid"] },
    { "name": "Filter2", "type": "multimode", "modes": ["LP2", "LP4", "HP2", "HP4", "BP", "BR", "Allpass", "Double Notch", "Scream", "Daft", "Comb", "Acid"] }
  ],
  "amplifier": { "type": "amp section with pan and dynamics" },
  "modulation": {
    "lfo": [
      { "count": 4, "shared_with": "step sequencer", "editable_curves": true }
    ],
    "envelope": [
      { "count": 4, "type": "multi-stage with loop and morph" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Insert FX1", "position": "configurable in signal path" },
    { "name": "Insert FX2", "position": "configurable in signal path" },
    { "name": "Master FX1", "type": "tube/tape/classic FX" },
    { "name": "Master FX2", "type": "reverb/delay/dimension expander" },
    { "name": "EQ", "type": "parametric" }
  ],
  "routing": "OSC×3 + Noise → 各OSCにcrossfaderでFilter1/2への送り量を設定 → Filterはserial/parallelをfaderで連続可変 → Filter出力crossfaderでAmp送り → Insert FX → Master FX → 出力。Bypass faderで原音をフィルタ前にバイパス可能。",
  "architecture_type": "semi-modular wavetable / subtractive hybrid"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 4 LFO（または16ステップシーケンサー、波形編集可）、4 マルチステージ・エンベロープ（ループ／モーフ可）、Performer（ステップシーケンサー）、Stepper、Modulation OSC（オーディオレート）、マクロコントロール（8ノブ）。
- **モジュレーション・デスティネーション**: ほぼすべての連続パラメータ。割り当てはノブの周囲のリング（モジュレーション・ハンドル）にソースをドラッグ＆ドロップする方式。
- **特徴**: 各モジュレーション量を「サイドチェーン化」できる（あるモジュレーションを別のモジュレーションがコントロール）。クロスフェーダーで信号経路自体をモジュレーション可能。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的。信号経路全体が一画面に表示され、クロスフェーダーで経路の比率が可視化される。
- **操作の思想**: 「直感的かつ深く」。減算合成の初心者にも理解できる構造を保ちつつ、モジュレーション・ハンドルやマクロにより深い音作りも可能。ドラッグ＆ドロップでモジュレーションを割り当てる発想は当時画期的。
- **配色**: ダーク基調＋オレンジのアクセント。EDM／ダブステップシーンでの視認性を意識。

## 思想
- **何を簡単にしたいか**: モジュレーションの「割り当て」と「量の調整」を、メニューを開かず視覚的に行えるようにした点。クロスフェーダーで信号ルーティング自体を音作りの一部に組み込んだ。
- **何を犠牲にしているか**: オシレータの種類は wavetable 中心で、FM／加算／グラニュラー等の多様な合成方式は持たない。2014年以降は実質的に開発が停止しており、Apple Silicon ネイティブ対応や CLAP 等の新フォーマットには非対応（Massive Xに引き継がれた）。
- **音作りの入口**: ウェーブテーブルの選択 → wave position と intra-OSC モジュレーション → フィルタ選択。
- **立ち位置**: 2000年代後半〜2010年代前半のEDM／ダブステップ／ベースミュージックの「定番音色」を作った代表的なソフトシンセ。減算合成の文法を保ったまま wavetable を一般化した功績が大きい。

## 比較
- **Serum (Xfer Records)**: Massive の「視覚的なモジュレーション割り当て」の思想を継承しつつ、ウェーブテーブルを直接描画／インポートできる点で大きく差別化。Massive はウェーブテーブルが固定、Serum はユーザー作成可能。
- **Massive X (Native Instruments)**: 後継機。ルーティングがより自由（モジュラー寄り）になり、オシレータ・モードが大幅に拡張。Massive のシンプルさとは方向性が異なる。
- **Sylenth1 (LennarDigital)**: 同時期のEDMシーン定番。Sylenth1は純粋な減算（仮想アナログ）で、Massive はウェーブテーブル＋セミモジュラーという点で差別化。

## 参考情報
- [Native Instruments – Massive 製品ページ](https://www.native-instruments.com/en/products/komplete/synths/massive/)
- [Massive Manual – Signal Flow and Voicing](https://www.native-instruments.com/ni-tech-manuals/massive-manual/en/signal-flow-and-voicing)
- [Sound on Sound – Native Instruments Massive レビュー](https://www.soundonsound.com/reviews/native-instruments-massive)
- [NI Massive – Wikipedia](https://en.wikipedia.org/wiki/NI_Massive)
- [Vintage Synth Explorer – Native Instruments Massive](https://www.vintagesynth.com/native-instruments/massive)
- [hearandknow – Understanding Massive's routing](https://hearandknow.wordpress.com/2013/01/12/understanding-massives-routing/)
