# Dexed

![Dexed UI](https://i.ytimg.com/vi/wSs1-020nNY/mqdefault.jpg)

## 基本情報
- **開発元**: Digital Suburban（asb2m10）他コミュニティ
- **リリース年**: 2014年〜（オープンソース、継続更新中）
- **謳っている種類**: Yamaha DX7 互換 6オペレータ FM シンセ
- **ライセンス**: GPL v3（無償・オープンソース）
- **対応フォーマット**: VST / VST3 / AU / CLAP / Standalone

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "Operator 1", "type": "sine wave operator (DX7 互換)" },
    { "name": "Operator 2", "type": "sine wave operator" },
    { "name": "Operator 3", "type": "sine wave operator" },
    { "name": "Operator 4", "type": "sine wave operator" },
    { "name": "Operator 5", "type": "sine wave operator" },
    { "name": "Operator 6", "type": "sine wave operator" }
  ],
  "sound_sources": [
    { "note": "DX7と同じく、すべてのオペレータが正弦波。波形のバリエーションはない（DX7 後継機の追加波形は持たない）。" }
  ],
  "filters": [
    { "note": "独立フィルタモジュールは持たない（DX7仕様）" }
  ],
  "amplifier": { "type": "operator-level rate/level envelope (DX7 互換) + master gain" },
  "modulation": {
    "lfo": [
      { "count": 1, "type": "DX7 互換 LFO (Sine, Triangle, Saw Up, Saw Down, Square, Sample & Hold)" }
    ],
    "envelope": [
      { "count": "operator ごとに 1（合計 6）", "type": "DX7 仕様 4-rate / 4-level envelope" },
      { "name": "Pitch Envelope", "count": 1 }
    ],
    "mod_matrix": false
  },
  "effects": [
    { "note": "内蔵FXなし（DX7 仕様の踏襲。必要なら DAW 側で追加）" }
  ],
  "routing": "32 のプリセット・アルゴリズム（DX7 と同一）から選択。各アルゴリズムは「6 オペレータ間のキャリア／モジュレータ接続」を定義。出力は 1 つの voice level → master out。SysEx インポートで DX7 のパッチをそのまま読込可。",
  "architecture_type": "FM synthesis (6 operators, 32 fixed algorithms, DX7-compatible)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 1 LFO（Pitch / Amplitude を全オペレータに）、ピッチエンベロープ、各オペレータの Rate/Level エンベロープ、ベロシティ／キーボード・スケーリング、モジュレーション・ホイール／ブレスコントロール／フットペダル／アフタータッチ。
- **モジュレーション・デスティネーション**: DX7 仕様に準拠。Pitch、Amplitude、フィルタは無し。
- **特徴**: フリーなモジュレーション・マトリクスは存在しない（DX7 仕様の忠実な再現）。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的。DX7 のパラメータをすべて1画面に並べた構成で、現代的な視覚化は持たない。
- **操作の思想**: 「DX7 そのまま」。MIDI Learn、SysEx インポート／エクスポート、カートリッジ管理を完備。実機 DX7 と同じパッチを使える。
- **特徴**: 内部実装に「Modern」「Mark I」「OPL Series」の3エンジンを切替可能。Modern は 24bit の高精度、Mark I は OPL チップ近似、OPL Series は実チップのリバースエンジニアリング由来。

## 思想
- **何を簡単にしたいか**: 「DX7 のパッチをそのまま使う」「FM の仕組みを実機どおりに学ぶ」こと。商用 FM8 のような自由度は持たないが、DX7 互換性は最高峰。
- **何を犠牲にしているか**: モダンな UI、内蔵 FX、フリーなモジュレーション・マトリクス、追加オペレータや波形バリエーション。商用機能はすべて持たないが、その分軽量で無償。
- **音作りの入口**: アルゴリズム選択 → 各オペレータの freq ratio / output level → エンベロープ。
- **立ち位置**: 無償のFMシンセの定番。Yamaha DX シリーズの SysEx 資産（数万パッチ）をそのまま使える唯一の選択肢の一つ。教育用途・ノスタルジー用途の事実上の標準。

## 比較
- **Native Instruments FM8**: DX 互換 + 自由なマトリクス + フィルタ・FX 内蔵。Dexed は DX7 完全互換に特化、FM8 は拡張版。
- **Arturia DX7 V**: 同じく DX7 エミュ。Arturia 版は GUI が現代化、Dexed は無償＆軽量。
- **Operator (Ableton)**: 4 オペレータの簡易FM。Dexed は 6 オペレータでより複雑。

## 参考情報
- [Dexed 公式サイト](https://asb2m10.github.io/dexed/)
- [GitHub – asb2m10/dexed](https://github.com/asb2m10/dexed)
- [KVR – Dexed by Digital Suburban](https://www.kvraudio.com/product/dexed-by-digital-suburban)
- [Failed Muso – DEXED Free DX7 Emulation and Librarian](https://www.failedmuso.com/dexed-free-dx7-emulation-and-librarian/)
- [Cochrane Music – FM Synthesis with Dexed](https://cochranemusic.com/dexed-tutorial)
