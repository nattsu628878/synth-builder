# Diva

![Diva UI](https://i.ytimg.com/vi/UKPV0BsfGDI/mqdefault.jpg)

## 基本情報
- **開発元**: u-he
- **リリース年**: 2011年
- **謳っている種類**: バーチャルアナログ（リアルタイム回路シミュレーション + ZDF）
- **正式名称**: Dinosaur Impersonating Virtual Analogue synthesizer

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    {
      "name": "OSC Module",
      "type": "selectable analog model",
      "models": [
        "Triple VCO (Minimoog風)",
        "Dual VCO (Roland SH風)",
        "DCO (Juno風)",
        "Dual VCO Eco (低CPU版)",
        "Digital (PD/サブハーモニック)"
      ]
    }
  ],
  "sound_sources": [
    { "name": "Noise", "type": "noise generator (HPF付)" },
    { "name": "Feedback", "type": "feedback path" }
  ],
  "filters": [
    {
      "name": "Filter Module",
      "type": "selectable analog model",
      "models": [
        "Ladder (Minimoog風)",
        "Cascade (Prophet-5風)",
        "Multimode (Oberheim SEM風)",
        "Bite (Korg MS-20風)",
        "Uhbie (現代的Oberheim SEM)"
      ]
    }
  ],
  "amplifier": {
    "type": "selectable amp envelope",
    "models": ["ADS（Juno風）", "ADSR（Minimoog風）", "DigEnv（デジタル）"]
  },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "selectable model (analog / digital)" }
    ],
    "envelope": [
      { "count": 2, "type": "AD/ADS/ADSR/DigEnv 切替可" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Chorus" },
    { "name": "Phaser" },
    { "name": "Plate Reverb" },
    { "name": "Delay" },
    { "name": "Rotary" }
  ],
  "routing": "OSC Module → Filter Module → Amp（各モジュールのモデルを独立に選択）→ FX1 → FX2 → Out。各モジュールの組合せにより異なるアナログハードを再現可能（例: Triple VCO + Ladder = Minimoog 風）。",
  "architecture_type": "virtual analog (real circuit simulation + ZDF)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO（モデル切替）、2 エンベロープ（モデル切替）、ベロシティ、キーボード・トラッキング、アフタータッチ、ピッチベンド。
- **モジュレーション・デスティネーション**: モジュレーション・マトリクスで指定可能（少数だが厳選）。
- **特徴**: モジュレーション・ソース自体もアナログ／デジタルでモデル切替可。アナログLFOは微妙にドリフトする。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的（ハードウェア寄り）。モジュールごとにパネルが切替わり、選択したモデルで見た目も変化。
- **操作の思想**: 「深く・物理的に」。アナログハードウェアの「触感」を再現することが最優先。CPU負荷は高い（DivineモードでオーバーサンプリングON時は特に重い）。
- **特徴**: ZDF（zero delay feedback）と回路シミュレーションを実時間で行う先駆的な実装。アナログ感の評価で業界トップクラス。

## 思想
- **何を簡単にしたいか**: 「複数の名作アナログシンセを1つのプラグインで切替えて使う」こと。OSC／フィルタ／エンベロープのモデルを混ぜることで、実機の組合せ以上の音作りも可能。
- **何を犠牲にしているか**: CPU負荷が高い（特にDivine／Greatモードでは1ノートで数%消費）。モダンなウェーブテーブルやFM等は持たない。プリセット数の少なさは他社製サウンドバンクで補う。
- **音作りの入口**: OSCモデル選択 → フィルタモデル選択 → エンベロープモデル選択 → モジュレーション。
- **立ち位置**: 「ソフトシンセでアナログらしさを追求した最高峰の一つ」。Repro-1/5、Bazille、Hive 2 とともに u-he の中核。

## 比較
- **u-he Repro-1 / Repro-5**: Diva と同じく u-he の回路シミュ系だが、Repro は Sequential Pro-One / Prophet-5 の専用エミュレーション。Diva はモジュール混合型で汎用性が高い。
- **Arturia V Collection（Mini V, Jup-8 V等）**: 個別の名機エミュレーションを集めたコレクション。Diva は1プラグインで複数機種の特性を混ぜられる点で異なる。
- **TAL-J-8 / Cherry Audio Mercury-6**: Roland Jupiter エミュ系。Diva はより汎用、Cherry/TALは特化。

## 参考情報
- [u-he – Diva 製品ページ](https://u-he.com/products/diva/)
- [Thomann – u-he Diva](https://www.thomannmusic.com/u_he_diva.htm)
- [NoiseHarmony – U-he DIVA Review (2025)](https://www.noiseharmony.com/post/u-he-diva)
- [B&H – u-he Diva 製品ページ](https://www.bhphotovideo.com/c/product/1180232-REG/u_he_10_12078_diva_the_oscillators_filters_envelops.html)
- [Plugin Boutique – u-he Diva](https://www.pluginboutique.com/product/1-Instruments/4-Synth/1396-U-he-Diva-Virtual-Analogue-Synth)
