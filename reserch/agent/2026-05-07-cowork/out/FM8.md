# FM8

![FM8 UI](https://i.ytimg.com/vi/lx_L9dPIa78/mqdefault.jpg)

## 基本情報
- **開発元**: Native Instruments
- **リリース年**: 2006年10月31日（前身 FM7 は 2002年）
- **謳っている種類**: デジタル FM（フリケンシー・モジュレーション）シンセ
- **対応フォーマット**: VST / VST3 / AU / AAX（macOS / Windows）

## 構造

### 信号の流れベース

```json
{
  "oscillators": [
    { "name": "Operator A", "type": "FM operator (sine + 多数の追加波形)" },
    { "name": "Operator B", "type": "FM operator" },
    { "name": "Operator C", "type": "FM operator" },
    { "name": "Operator D", "type": "FM operator" },
    { "name": "Operator E", "type": "FM operator" },
    { "name": "Operator F", "type": "FM operator" }
  ],
  "sound_sources": [
    { "name": "Operator X", "type": "additional noise/utility operator" },
    { "name": "Operator Z", "type": "additional operator" }
  ],
  "filters": [
    { "name": "Filter Operator", "type": "analog-modeled filter (LP/HP/BP/Notch/Peak)", "note": "FM matrix の中で他のオペレータと並んで配置される" }
  ],
  "amplifier": { "type": "per-operator envelope + master amp" },
  "modulation": {
    "lfo": [
      { "count": 2, "type": "standard LFO + Sample & Hold" }
    ],
    "envelope": [
      { "count": "per-operator envelope (各オペレータ独立)", "type": "multi-segment envelope (DX7 互換) + 描画式モジュレーション・エンベロープ" }
    ],
    "mod_matrix": true
  },
  "effects": [
    { "name": "Tube Amp" },
    { "name": "Cabinet" },
    { "name": "Shelving EQ" },
    { "name": "Peak EQ" },
    { "name": "Chorus" },
    { "name": "Tremolo" },
    { "name": "Phaser" },
    { "name": "Reverb" },
    { "name": "Delay" }
  ],
  "routing": "FM Matrix（行列式）でオペレータ A〜F + X + Z + Filter の任意の接続を組む。各セルは「ある operator から他の operator へのモジュレーション量」を表す。対角線が自己フィードバック。Yamaha DX 系の固定32アルゴリズムから自由なグラフ構造へ拡張。出力後 → FX → Out。",
  "architecture_type": "FM synthesis with full operator matrix (6 main + filter + noise operators)"
}
```

### モジュレーションベース
- **モジュレーション・ソース**: 2 LFO、ベロシティ／キーボード・トラッキング、各オペレータ専用の多段エンベロープ、モジュレーション・ホイール、ピッチベンド、アフタータッチ。
- **モジュレーション・デスティネーション**: ピッチ／フィルタ／FM 量／オペレータ出力など、FM Matrix 経由で指定。各オペレータが他のオペレータを変調する量自体もモジュレーション可能。
- **特徴**: 「Easy/Morph」ページで4プリセット間を XY 補間でモーフ可能。アルペジエーター内蔵。

## UI・設計特徴
- **視覚的／抽象的**: 抽象的。FM Matrix（6×6 + α のグリッド）が中心で、数値と接続線で音作りを行う。Easy ページのみ視覚的。
- **操作の思想**: 「FMの理論を理解した者向け」。DX7 ユーザーには馴染みやすいが、サブトラクティブ畑からは難解。プリセットを使うだけならば簡単。
- **特徴**: DX7 / DX21 / DX11 / TX81Z / Sy77 / DX100 等のSysExインポートが可能で、Yamaha FM 資産との互換性が高い。

## 思想
- **何を簡単にしたいか**: DX7 等の固定アルゴリズム制約を取り払い、「任意のオペレータ間ルーティング」を行列で直感的に組めるようにすること。
- **何を犠牲にしているか**: FM 合成自体の学習コスト。サブトラクティブ的な「音色の予測可能性」が低く、ノブ1つで音色が劇的に変わる。CPU 負荷は低めだが Apple Silicon ネイティブ対応は遅れた。
- **音作りの入口**: アルゴリズム選択 → キャリア／モジュレータの比率（freq ratio） → 各オペレータのエンベロープ。
- **立ち位置**: 2000年代〜2010年代の「ソフトFM代表」。1990年代以降、エレピ／ベル／メタル系を再現する標準ツール。Dexed が無料代替を、Native Instruments FM の遺産を引き継ぐ。

## 比較
- **Dexed**: 無料の DX7 エミュレーション。FM8 はマトリクス自由度が高く、追加 operator やフィルタ／FX を内蔵。Dexed は DX7 互換に特化。
- **Arturia DX7 V**: DX7 の見た目と挙動を忠実に再現。FM8 は「DX7 の進化版」として自由度を優先。
- **Operator (Ableton)**: 4オペレータFM。FM8 は6+α オペレータでより複雑な FM が可能。

## 参考情報
- [Native Instruments – FM8 製品ページ](https://www.native-instruments.com/en/products/komplete/synths/fm8/)
- [Native Instruments – FM8 Feature Details](https://www.native-instruments.com/en/products/komplete/synths/fm8/feature-details/)
- [Vintage Synth Explorer – Native Instruments FM8](https://www.vintagesynth.com/native-instruments/fm8)
- [KVR – FM8 by Native Instruments](https://www.kvraudio.com/product/fm8-by-native-instruments)
- [Splice – FM8 by Native Instruments](https://splice.com/plugins/130-fm8-vst-au-by-native-instruments)
