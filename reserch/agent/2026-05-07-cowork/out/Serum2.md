# Serum 2

![Serum 2 UI](https://i.ytimg.com/vi/m7ye22svANI/mqdefault.jpg)

## 基本情報
- **開発元**: Xfer Records（Steve Duda）
- **リリース年**: 2025年（初代 Serum は 2014年）
- **謳っている種類**: アドバンスド・ハイブリッド・シンセ（wavetable + sample + granular + spectral）
- **対応フォーマット**: VST3 / AU / AAX

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "OSC A", "type": "selectable", "modes": ["Wavetable", "Multisample", "Sample", "Granular", "Spectral"], "features": ["enhanced interpolation", "warp modes", "FM", "PD", "RM"] },
    { "name": "OSC B", "type": "selectable", "modes": ["Wavetable", "Multisample", "Sample", "Granular", "Spectral"], "features": ["enhanced interpolation", "warp modes", "FM", "PD", "RM"] },
    { "name": "OSC C", "type": "selectable", "modes": ["Wavetable", "Multisample", "Sample", "Granular", "Spectral"] }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "noise generator (custom samples可)" },
    { "name": "Sub", "type": "sub-oscillator" }
  ],
  "filters": [
    { "name": "Filter1", "type": "multimode (analog/MG/SVF/comb/formant等)" },
    { "name": "Filter2", "type": "multimode (新規追加、Serum 1 はシングル)" }
  ],
  "amplifier": { "type": "voice amp" },
  "modulation": {
    "lfo": [
      { "count": 8, "type": "drawable, looping" }
    ],
    "envelope": [
      { "count": 3, "type": "ADSR with curve" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "FX Rack", "note": "Serum 2 では信号ルーティングが再設計され、より柔軟なFXチェーンが可能。Hyper, Dist, Flanger, Phaser, Chorus, Delay, Reverb, EQ, Compressor 等" }
  ],
  "routing": "OSC A/B/C + Noise + Sub → Filter1 / Filter2（並列／直列構成可）→ FX Rack → Master。OSC やフィルタ自体をモジュレーション・ソースとして利用可能（モジュラー的拡張）。",
  "architecture_type": "advanced hybrid (wavetable + multisample + granular + spectral)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 8 LFO（描画式）、3 エンベロープ、マクロ4基、ベロシティ／ノート／キー／ランダム、さらに OSC A/B/C やフィルタ自体をモジュレーション・ソースとして使用可能。
- **モジュレーション・デスティネーション**: ほぼ全ての連続パラメータ。マトリクスにドラッグ＆ドロップで割当て、量と曲線を個別調整。
- **特徴**: Serum 1 で確立した「LFO波形のドラッグ描画」「波形ビジュアライザ」を継承しつつ、メタ・モジュレーション（モジュレーションをモジュレーション）が大幅に拡張。

## UI・設計特徴
- **視覚的／抽象的**: 視覚的。3D ウェーブテーブル表示、波形描画式 LFO、リアルタイムビジュアライザ。
- **操作の思想**: 「直感的かつ深く」。Serum 1 のシンプルさを維持しつつ、複数オシレータタイプとデュアルフィルタで現代的な深さを獲得。

## 思想
- **何を簡単にしたいか**: ウェーブテーブル合成のスタンダードを保ちつつ、サンプルやグラニュラー、スペクトル合成も同じUIで扱えるようにすること。
- **何を犠牲にしているか**: 単一エンジンの軽快さは失われ、起動時のメモリ／CPU使用は増加。Serum 1 の純粋な wavetable シンセとしての潔さからは乖離。
- **音作りの入口**: OSC モード選択 → ウェーブテーブル／サンプル選択 → Warp と Filter で形成 → モジュレーション。
- **立ち位置**: 2010年代以降のEDM／ベース系制作の事実上の標準。Serum 2 は Vital や Phase Plant に対抗する形で機能を大幅拡張。

## 比較
- **Vital**: 思想・UIともに Serum を強く意識。Vital はスペクトル・ワープに特化、Serum 2 は5種のオシレータエンジンで横展開。
- **Phase Plant (Kilohearts)**: モジュラー的な拡張性で Serum 2 を上回るが、UI は複雑。Serum 2 は固定アーキテクチャの分わかりやすい。
- **Pigments (Arturia)**: 複数エンジン併存の方針は近い。Pigments は modal や additive も含むが、Serum 2 は wavetable に重心がある。

## 参考情報
- [Xfer Records – Serum 2](https://xferrecords.com/products/serum-2)
- [Splice – Serum 2 by Xfer Records](https://splice.com/plugins/39137242-serum-2-au-by-xfer-records)
- [Gearnews – Serum 2 Released](https://www.gearnews.com/serum-2-xfer-records-synths/)
- [ADSR – Xfer Serum 2 VST](https://www.adsrsounds.com/product/software/serum/)
- [KVR – Serum 2 by Xfer Records](https://www.kvraudio.com/product/serum-2-by-xfer-records)
- [Star Samples – Xfer Serum 2: History, Features, Presets](https://starsamples.com/blogs/music-articles/xfer-serum-2-history-features-presets-and-beginner-s-guide)
