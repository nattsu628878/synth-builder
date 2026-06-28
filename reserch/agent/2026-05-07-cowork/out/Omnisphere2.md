# Omnisphere 2

![Omnisphere 2 UI](https://i.ytimg.com/vi/H0g6Zgx0TpI/mqdefault.jpg)

## 基本情報
- **開発元**: Spectrasonics
- **リリース年**: 初代 Omnisphere 2008年、Omnisphere 2 は 2015年（最新は 2.8）
- **謳っている種類**: STEAMエンジン搭載のフラッグシップ・ハイブリッド（ストリーミング・サンプル + DSPウェーブテーブル + グラニュラー + FM + リング変調 + ウェーブシェイピング + 物理的なハードウェア統合）
- **対応フォーマット**: VST / VST3 / AU / AAX

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "Layer A Oscillator", "type": "selectable", "modes": ["Streaming Sample Playback", "DSP Wavetable", "Granular", "FM", "Polyphonic Ring Modulation", "Variable Waveshaping"] },
    { "name": "Layer B Oscillator", "type": "selectable", "modes": ["Streaming Sample Playback", "DSP Wavetable", "Granular", "FM", "Polyphonic Ring Modulation", "Variable Waveshaping"] }
  ],
  "sound_sources": [
    { "name": "Soundsources Library", "type": "Spectrasonics 製の14000+プリセット & 巨大サンプルライブラリ" },
    { "name": "Granular Engine", "type": "1 Layer につき最大8ボイスまでグラニュラー化" },
    { "name": "Hardware Synth Integration", "type": "65+ ハードウェアシンセのパネルを Omnisphere 上で操作可能" }
  ],
  "filters": [
    { "name": "Filter A / B", "type": "multimode (LP/HP/BP/Notch/Vowel/Comb 等、各 Layer に独立)", "models": "33+ filter types" }
  ],
  "amplifier": { "type": "per-layer amp + part amp + master" },
  "modulation": {
    "lfo": [
      { "count": "複数 (per-layer LFO)", "type": "tempo-syncable" }
    ],
    "envelope": [
      { "count": "複数 (per-layer envelope)", "type": "multi-stage with curve" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "FX Rack", "count": "Layer A / Layer B / Aux 1 / Aux 2 / Common / Master の各バスに 4 スロット", "options": ["50+ effects: Reverbs, Delays, Filters, Modulation FX, Distortion, EQ, Compressor 等"] }
  ],
  "routing": "Layer A & Layer B（各々が独立した合成エンジン + フィルタ + AMP + FX）→ Aux 1 / Aux 2（送り）→ Common FX → Master FX → Out。各 Patch は 1〜8 Multi で複数 Patch を統合可能。",
  "architecture_type": "STEAM-engine multi-layer hybrid (sample + wavetable + granular + FM + RM + waveshaping)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 多数の LFO、エンベロープ、ステップシーケンサー、ARP、Performance Controls（XY パッド、リボン、Orb）、ベロシティ／アフタータッチ／MPE。
- **モジュレーション・デスティネーション**: ほぼ全パラメータ。Flex-Mod ルーティングシステムで指定。
- **特徴**: 「Orb」と呼ばれる 2D モーフィング・コントロールが特徴。複数のパラメータを同時に動かして直感的に音色を変化させる。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的＋抽象的の混在。Mini ビューはシンプル、Edit ビューに切替えると STEAM の全構造が露出。Layer A/B のスペクトル・グレイン表示あり。
- **操作の思想**: 「上から下まで」。Mini ビューでプリセットを使うだけでも完結し、Edit ビューに入れば膨大なライブラリと深い編集が可能。プロのスコアリング／映像音楽／プロダクション現場でデファクト。
- **特徴**: ハードウェアシンセを認識して Omnisphere 内で操作できる「Hardware Synth Integration」。ユーザーが自前のサンプルをインポートしてグラニュラー／ウェーブテーブル化できる。

## 思想
- **何を簡単にしたいか**: 「あらゆる音色」を1つのプラグインで実現すること。サンプル系の現実音と、合成系のデジタル音を同じ枠組みで扱う。
- **何を犠牲にしているか**: ストレージ容量（80GB+）、CPU／メモリ消費、価格（標準 $499）。学習コストも高め。
- **音作りの入口**: プリセットライブラリから検索 → Mini ビューで調整 → 必要なら Edit に潜って合成エンジン編集。
- **立ち位置**: ハイブリッド・シンセ／サウンド・ライブラリの「巨人」。映画・テレビ・ゲーム音楽の現場での採用が圧倒的。Falcon と並ぶハイエンド・ハイブリッド代表。

## 比較
- **UVI Falcon**: 同じくハイブリッド・シンセ／サンプラー。Falcon はモジュラー的拡張性とユーザー音色作成の自由度で優位、Omnisphere は完成度の高いプリセットとライブラリで圧倒。
- **NI Kontakt + Massive X**: NI のソフトシンセは個別プラグインが分かれている。Omnisphere は1プラグインに全て統合。
- **Arturia Pigments**: 6エンジンを1プラグインで横断する点は近いが、Omnisphere はサンプル系に強く、規模も格段に大きい。

## 参考情報
- [Spectrasonics – Omnisphere 2.8 公式](https://www.spectrasonics.net/products/omnisphere/)
- [Spectrasonics Manual – STEAM Engine](https://support.spectrasonics.net/manual/Omnisphere2/25/en/topic/concepts-page01)
- [Spectrasonics Manual – Granular](https://support.spectrasonics.net/manual/Omnisphere2/25/en/topic/layer-page-oscillator-page29)
- [Sound on Sound – Spectrasonics Omnisphere 2 レビュー](https://www.soundonsound.com/reviews/spectrasonics-omnisphere-2)
- [Spectrasonics Manual – Oscillators](https://support.spectrasonics.net/manual/Omnisphere2/25/en/topic/layer-page-oscillator-index)
