# Massive X

![Massive X UI](https://i.ytimg.com/vi/tGWlJr8nsqo/mqdefault.jpg)

## 基本情報
- **開発元**: Native Instruments
- **リリース年**: 2019年6月
- **謳っている種類**: 次世代ポリフォニック・ウェーブテーブル・シンセ（先代 Massive のフルリプレース）
- **対応フォーマット**: VST3 / AU / AAX / NKS

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC 1", "type": "wavetable", "wavetables_count": "170+", "modes_count": 10, "modes": ["Standard", "Gorilla", "Wavetable Bend", "Hardsync", "Formant", "Format-Sync", "Mirror", "Random", "Jitter", "Spectral 等"] },
    { "name": "OSC 2", "type": "wavetable", "wavetables_count": "170+", "modes_count": 10 }
  ],
  "sound_sources": [
    { "name": "Phase Modulation OSC", "count": 2, "type": "phase modulation (operators)" },
    { "name": "Aux Modulation Input", "type": "external mod input" },
    { "name": "Insert FX OSC", "type": "Insert FX スロットに sine / saw / pulse OSC や Ring Mod / S&H / PM OSC を挿入可能", "note": "オシレータ数は実質増設可能" }
  ],
  "filters": [
    {
      "name": "Filter",
      "type": "multimode (9 types)",
      "models": ["Asimov（acid LP）", "Creak", "Groian（formant/flange）", "Series Dual", "Parallel Dual", "Comb 等"]
    }
  ],
  "amplifier": { "type": "voice amp" },
  "modulation": {
    "lfo": [
      { "count": "複数", "type": "Tracker（描画式）, Performer（ステップ＋カーブ）, Random Generator, Switcher" }
    ],
    "envelope": [
      { "count": "複数", "type": "Envelope (Standard) + Tracker（カーブ描画式）" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Insert FX", "count": "信号経路上の任意の場所に配置可能", "note": "ポリフォニックで動作。フィルタ前／後／フィードバック経路など、自由に挿入" },
    { "name": "Stereo Effects", "options": ["Reverb", "Delay", "Chorus", "Flanger", "Phaser", "Distortion", "EQ 等"] }
  ],
  "routing": "OSC 1 + OSC 2 + Phase Modulation OSC × 2 + Aux Mod → 自由なルーティング・グリッド上で接続。Insert FX を経路の任意の位置に配置可。出力 → Stereo FX → Out。先代 Massive の固定経路から、フルカスタマイズ可能なルーティングへ進化。",
  "architecture_type": "next-gen wavetable synth with free routing (semi-modular)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: Envelopes（標準＋ Tracker）、Performer（ステップシーケンサー＋カーブ）、Tracker（描画式モジュレーション）、Random Generator、Switcher、Velocity / Note / Aftertouch / MPE。
- **モジュレーション・デスティネーション**: ルーティング・グリッド上のすべてのパラメータ。
- **特徴**: モジュレーション・ソースは「Voice」セクションに集約され、ルーティング・グリッドへドラッグ＆ドロップで接続。先代 Massive のクロスフェーダー型から、より明示的な接続型へ。

## UI・設計特徴
- **視覚的／抽象的**: 中間。ウェーブテーブルや LFO の波形は視覚的、ルーティング・グリッドは抽象的（ノードとケーブル）。
- **操作の思想**: 「自由に組み立てる」。先代 Massive の固定経路を解放し、Insert FX もどこでも入れられる。引換えに最初のとっつきやすさは犠牲に。
- **特徴**: 先代 Massive の同名プリセット移植には未対応（合成エンジンが完全に別物）。リリース当初は機能不足が指摘されたが、アップデートで MPE、追加ウェーブテーブル等を強化。

## 思想
- **何を簡単にしたいか**: ウェーブテーブル合成における「読み取り方」（modes）と「ルーティング」を解放し、現代的な深い音作りを可能にすること。
- **何を犠牲にしているか**: 先代 Massive の即戦力性とプリセット互換。Massive X の評価は分かれ、Serum / Vital のシェアを奪うには至らなかった。
- **音作りの入口**: OSC モード選択 → ウェーブテーブル選択 → ルーティングで Filter / Insert FX を接続 → モジュレーション。
- **立ち位置**: NI の「ハイエンド・ウェーブテーブル」枠。Serum / Vital が支配する市場に対し、深いルーティングとオシレータ・モードで差別化を図るが、シェアは Massive ほど取れていない。

## 比較
- **先代 Massive**: 同じ NI、思想は対極。先代は固定経路でわかりやすく即戦力、Massive X は自由ルーティングで深い。
- **Serum / Vital**: ウェーブテーブル中心の競合。Serum / Vital は単一エンジンに視覚的UIで深さを出し、Massive X はルーティングと10種オシレータモードで深さを出す。
- **u-he Zebra3**: 自由なルーティングと先進的オシレータという発想は近い。Zebra3 はモジュラー寄り、Massive X は半固定の枠で組む。

## 参考情報
- [Native Instruments – Massive X 製品ページ](https://www.native-instruments.com/en/products/komplete/synths/massive-x/)
- [Native Instruments – Massive X Manual: Wavetable Oscillators](https://native-instruments.com/ni-tech-manuals/massive-x-manual/en/wavetable-oscillators)
- [Native Instruments – Massive X Details](https://www.native-instruments.com/en/products/komplete/synths/massive-x/details/)
- [Sound on Sound – Native Instruments Massive X](https://www.soundonsound.com/reviews/native-instruments-massive-x)
- [MacProVideo – Review: Native Instruments Massive X](https://www.macprovideo.com/article/audio-software/review-native-instruments-massive-x)
