harness-error-invalid-config = 設定が無効です: { $message }
harness-error-cassette-not-found = カセットが見つかりません: { $cassette_name }
harness-error-request-mismatch = インタラクション { $interaction_id } でリクエストの不一致が発生しました: 期待値 { $expected_hash }、観測値 { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = カセットが無効です: { $message }
harness-error-unsupported-cassette-format-version = カセット形式のバージョン { $found } には対応していません。対応しているバージョンは { $supported } です
harness-error-upstream-request-failed = アップストリームへのリクエストに失敗しました: { $source }
harness-error-mode-not-yet-implemented = モードがまだ実装されていません: { $mode }
harness-error-io = I/O エラーが発生しました: { $source }

cli-about = LLM API テスト用の決定論的な記録/再生ハーネス
cli-long_about =
    LLM API テスト用の決定論的な記録/再生ハーネス。
    { $binary } は、アップストリームの LLM API トラフィックをカセットに記録し、
    再現可能なテストのためにカセットのレスポンスを再生し、
    カセットを自動化で使用する前にその整合性を検証します。
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    設定の優先順位: CLI > env > 設定ファイル > 既定値。
    サブコマンドの既定値は `cmds` 名前空間からマージされます。
    例:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    環境変数のプレフィックス: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    ネストされたキーには二重アンダースコアを使います。例:
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL。

cli-record-about = アップストリームへプロキシし、カセットにインタラクションを記録します。
cli-replay-about = カセットからインタラクションを再生します。
cli-verify-about = カセットと設定の整合性を検証します。

clap-error-missing-argument = 必須の引数がありません: { $argument }
clap-error-unknown-argument = 不明な引数です: { $argument }
clap-error-invalid-value = { $argument } の値 { $value } が無効です。有効な値: { $valid_values }
clap-error-invalid-subcommand = サブコマンド { $subcommand } が無効です。有効なサブコマンド: { $valid_subcommands }
clap-error-missing-subcommand = 必須のサブコマンドがありません。有効なサブコマンド: { $valid_subcommands }
clap-error-no-equals = { $argument } と { $value } の間に `=` が必要です
clap-error-too-many-values = { $argument } の値が多すぎます。想定 { $expected }、実際 { $actual }
clap-error-too-few-values = { $argument } の値が少なすぎます。想定 { $min } 以上、実際 { $actual }
clap-error-value-validation = { $argument } の値 { $value } が無効です
clap-error-argument-conflict = { $argument } に関する引数の競合があります
clap-error-invalid-utf8 = { $argument } に無効な UTF-8 が含まれています
clap-error-io = { $argument } の読み取り中に I/O エラーが発生しました
clap-error-format = { $argument } 付近のコマンドライン形式が無効です
