概要
bevy→ECSでシンセの構成、UI、状態管理
rustでオーディオエンジン

具体的
メインスレッド（UI、ECS）とオーディオスレッド（DSP）は分離する。
bevyとrust（）


bevy
    Entity（ノード）
        oscillatr
        fillter
        modulator
    Component（データ）
        周波数やパラメータ数値
    System（処理）
        ノード追加
        接続
        パラメータ更新
rust（）








主な機能
    シンセサイザーを設計する
        UI
        信号処理
            音声信号ルーティング
            同期信号
            