# Zebralette 3

![Zebralette 3 UI](https://u-he.com/products/freeware/zebralette3/img/spotlight.webp)

## 基本情報
- **開発元**: u-he
- **リリース年**: 2025年12月（パブリックベータ／RC を経て、3.0.0 正式版は 2026年4月20日リリースの Zebra 3 と同系列）
- **謳っている種類**: シングル・オシレータの Wavetable + Additive ハイブリッド・シンセ（Zebra 3 のオシレータエンジンを単体化したフリーウェア）
- **価格**: 無償（フリーウェア）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    {
      "name": "Spectral OSC",
      "type": "wavetable / additive switchable",
      "features": [
        "spline-based waveform editor",
        "up to 16 wavetable snapshots with morph",
        "additive rendering（部分音単位の編集）",
        "spectrum / phase / shape の独立操作"
      ]
    }
  ],
  "sound_sources": [
    { "name": "OSC FX1", "type": "in-oscillator effect slot", "options": ["filter", "formant", "phase distortion", "spectral decay", "他 20以上"] },
    { "name": "OSC FX2", "type": "in-oscillator effect slot", "options": ["filter", "formant", "phase distortion", "spectral decay", "他 20以上"] }
  ],
  "filters": [
    { "name": "Filter (OSC FX 内)", "type": "OSC FX スロットの一形態として提供（独立フィルタモジュールは持たない）" }
  ],
  "amplifier": { "type": "ADSR 制御の amp / VCA" },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "standard LFO" }
    ],
    "envelope": [
      { "count": 1, "type": "ADSR" },
      { "count": 1, "type": "MSEG（多段・描画式）" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Delay" },
    { "name": "Reverb" }
  ],
  "routing": "Spectral OSC（wavetable / additive 切替）→ OSC FX1 → OSC FX2 → Amp → Delay → Reverb → Out。フィルタは独立モジュールではなく OSC FX スロット内のオプション。",
  "architecture_type": "single-oscillator spectral synth (wavetable + additive hybrid)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO、1 ADSR、1 MSEG（描画式・アニメーション可能）、モジュレーション・マトリクス、ノートプロパティ。
- **モジュレーション・デスティネーション**: オシレータの spectrum / phase / shape を含むほぼ全パラメータ。
- **特徴**: モジュレーションの主役は「オシレータ内部のスペクトル形状」であり、フィルタ後段ではなく音源そのものを動かすことを前提とした設計。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的。スプライン編集器による波形のドラッグ操作と、加算合成モードでの部分音バー表示が中心。MSEG も完全に描画式。
- **操作の思想**: 「深く」。シングルオシレータに見えるが、内部で wavetable / additive を切り替えられ、波形・部分音・OSC FX の組み合わせで深い音作りが可能。Zebra 3 全体の「実験場」として位置づけられている。
- **配色**: u-he 伝統のクリーンで落ち着いたUI。

## 思想
- **何を簡単にしたいか**: 「オシレータそのものを編集する」体験を、減算合成の文法を経由せずに直接行えるようにすること。スプライン波形編集と加算編集を同一画面で扱える。
- **何を犠牲にしているか**: シングル・オシレータ構成のため、レイヤー音色やマルチオシレータの厚みは作りにくい。独立フィルタモジュールも持たない（OSC FX のフィルタで代替）。マルチティンバー／スプリットも非対応。
- **音作りの入口**: 波形エディタでスナップショットを描く（または既存波形をロード）→ snapshot 間のモーフ → OSC FX で変形 → MSEG で動かす。
- **立ち位置**: Zebra 3 のテストベッドであり、加算と wavetable を統合する最新のオシレータ設計をフリーで体験できる存在。減算合成中心の他シンセとは設計思想がはっきり異なる。

## 比較
- **Zebra 2 / Zebralette (旧版)**: 同じ「Zebraのオシレータを切り出した」構造だが、Zebralette 3 は加算合成と OSC FX、MSEG、スプライン編集が新規追加されオシレータの能力が大きく進化。
- **Serum / Vital**: ともに wavetable 中心のシンセだが、Zebralette 3 は加算合成と wavetable をシームレスに切り替えられ、フィルタ前段のスペクトル操作に特化している点で差別化。
- **Razor (Native Instruments / Reaktor)**: 加算合成中心のシンセ。Zebralette 3 は加算と wavetable の両方をひとつのオシレータで扱える。

## 参考情報
- [u-he – Zebralette 3 製品ページ](https://u-he.com/products/freeware/zebralette3/)
- [u-he – Zebra 3 製品ページ](https://u-he.com/products/synths/zebra3/)
- [u-he – Zebra 3 リリース告知（2026/04）](https://u-he.com/news/2026/04/zebra3-released/)
- [Gearnews – u-he Zebralette 3 Is Officially Out](https://www.gearnews.com/u-he-zebralette-3/)
- [Bedroom Producers Blog – u-he announces Zebralette 3.0 RC](https://bedroomproducersblog.com/2025/12/10/u-he-zebralette-3/)
- [Synth Anatomy – u-he Zebralette 3, free Synthesizer plugin](https://synthanatomy.com/2025/12/u-he-zebralette-3.html)
- [KVR Forum – Zebralette 3 Public Beta Announcement](https://www.kvraudio.com/forum/viewtopic.php?t=607153)
