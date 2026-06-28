# Zebralette3（u-he）

## 基本情報

| 項目 | 内容 |
|------|------|
| 開発元 | u-he（Urs Heckmann、ドイツ・ベルリン） |
| リリース年 | 2023年頃（Zebra3 の無料コンパニオン版として）※正確なリリース日は不明 |
| 種類 | Wavetable + Spectral Morphing（Zebra3 エンジンの単一オシレーター版） |
| 価格帯 | 無料（Zebra3 フルバージョンの無料体験版として位置づけ） |

> **注意**: Zebralette3 は比較的新しい製品であり、以下の情報の一部は不確かな点を含む。不明点は「不明」と記載した。

## 構造 / 信号の流れ

```json
{
  "oscillators": [
    {
      "id": "OSC1（単一）",
      "type": "wavetable + spectral morphing",
      "controls": [
        "wavetable_select",
        "spectral_morphing_type",
        "morph_amount",
        "pitch",
        "pan",
        "unison（不明：台数・detune）"
      ],
      "notes": "Zebralette3 は単一オシレーター構成。Zebra3 フルバージョンは複数オシレーター"
    }
  ],
  "sound_sources": ["OSC1のみ"],
  "filters": [
    {
      "id": "FILTER",
      "types": ["不明：u-he独自のフィルターアルゴリズムを使用（Lowpass / Highpass / Bandpass 等と推測）"],
      "count": 1,
      "notes": "Zebra2 では複数フィルターを持っていたが Zebralette3 での詳細は不明"
    }
  ],
  "amplifier": {
    "controls": ["volume", "velocity_tracking"],
    "env": "不明"
  },
  "modulation": {
    "lfo": [
      {
        "count": "不明",
        "shapes": ["不明"],
        "notes": "u-he製品共通のLFOモジュールを持つと推測されるが詳細仕様は不明"
      }
    ],
    "envelope": [
      {
        "count": "不明",
        "type": "不明（AHDSR ベースと推測）"
      }
    ],
    "mod_matrix": "不明",
    "additional": ["不明"]
  },
  "effects": ["不明（Zebra2 では Chorus / Delay / Reverb / Phaser 等を持っていた）"],
  "routing": "OSC1 → Filter → Amp → Effects（詳細不明）",
  "architecture_type": "wavetable_spectral_single_oscillator"
}
```

## モジュレーション詳細

Zebralette3 の詳細なモジュレーション仕様は、学習データの範囲では確認できなかった部分が多い。

| 項目 | 情報 |
|------|------|
| モジュレーション方式 | 不明（Zebra3 系の mod matrix 方式と推測） |
| LFO 数 | 不明 |
| Envelope 数 | 不明 |
| Mod Matrix | 不明（Zebra2 は持っていた） |

**確認できている点**:
- u-he 製品は一般的に「プロ向けの深いモジュレーション」設計を持つ
- Zebra2（前世代）は LFO / Envelope / MSeg（マルチセグメントエンベロープ）を持っていた
- Zebra3 もそれに準じた設計と考えられるが、Zebralette3（無料版）での制限内容は不明

## UI・設計特徴

- **視覚的 / 抽象的**: u-he 製品共通の「実用的だが視覚的にはシンプル」なデザイン。Zebra2 時代は非常にシンプルなグラフィックだったが、Zebra3 では近代的なUIに更新されたと見られる（詳細不明）
- **操作思想**: u-he 製品の哲学は「音に真剣なユーザー向けの高精度設計」。学習コストを許容するがサウンドクオリティで報いる
- **特徴**: SpectroMorph ベースのスペクトラル合成を統合していると考えられる（Zebra3 の特徴）

## 思想

1. **何を簡単にしたいか**: Zebra3 エンジンのスペクトラル合成サウンドへのアクセスを無料で体験させること。単一オシレーターに絞ることで複雑さを排除
2. **何を犠牲にしているか**: Zebra3 フルバージョンのマルチオシレーター構成・複雑なモジュレーションルーティング
3. **音作りの入口**: ウェーブテーブル選択 + スペクトラルモーフィング量の設定と推測
4. **他のシンセとの立ち位置**: 「スペクトラル合成」領域では Padshop（Steinberg）や Alchemy と競合。u-he のサウンドクオリティへの信頼から音楽家への訴求力が高い
5. **無料戦略**: Zebralette2（無料）→ Zebra2 購入への導線と同様に、Zebralette3 → Zebra3 購入の体験版として機能

## 比較

| シンせ | Zebralette3 との違い |
|-------|-------------------|
| **Vital（Vital Audio）** | 同じく無料のWTシンセ。Vitalの方がモジュレーション接続の視覚化が優秀。Zebralette3 はスペクトラル処理の質（u-heのアルゴリズム）で差別化 |
| **Padshop 2（Steinberg）** | グラニュラー + スペクトラル。グレインベースのサウンドはPadshopが強い。Zebralette3 はウェーブテーブルベース |
| **Alchemy（Apple）** | 複合エンジン（加算/スペクトラル/グラニュラー）で高機能。Logic Proバンドル品。Zebralette3 より多エンジン統合だがLogicユーザー限定 |

## 参考情報

- 情報源：学習データ（知識カットオフ 2025年8月）に基づく。WebSearchによる当日収集ではない
- **この資料の注意**: Zebralette3 は比較的新しい製品であり、仕様の詳細は公式ドキュメントで要確認
- u-he 公式サイト: https://u-he.com/products/zebralette/
- u-he フォーラム（Zebra3 / Zebralette3 スレッド）: https://forum.u-he.com/
