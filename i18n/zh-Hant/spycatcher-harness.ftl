harness-error-invalid-config = 設定無效：{ $message }
harness-error-cassette-not-found = 找不到卡帶：{ $cassette_name }
harness-error-request-mismatch = 互動 { $interaction_id } 的請求不相符：預期 { $expected_hash }，實際 { $observed_hash }；{ $diff_summary }
harness-error-invalid-cassette = 卡帶無效：{ $message }
harness-error-unsupported-cassette-format-version = 不支援的卡帶格式版本 { $found }；支援的版本為 { $supported }
harness-error-upstream-request-failed = 上游請求失敗：{ $source }
harness-error-mode-not-yet-implemented = 模式尚未實作：{ $mode }
harness-error-io = I/O 錯誤：{ $source }

cli-about = 適用於 LLM API 的確定性錄製/重播測試工具
cli-long_about =
    適用於 LLM API 的確定性錄製/重播測試工具。
    { $binary } 會將上游 LLM API 流量錄製到卡帶中，
    重播卡帶中的回應以進行可重複的測試，
    並在這些卡帶用於自動化之前驗證其完整性。
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    設定優先順序：CLI > env > 設定檔 > 預設值。
    子命令的預設值會從 `cmds` 命名空間合併而來。
    範例：
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    環境變數前置詞：SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    巢狀鍵使用雙底線，例如
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL。

cli-record-about = 將請求代理至上游並錄製互動。
cli-replay-about = 重播卡帶中的互動。
cli-verify-about = 驗證卡帶與設定的完整性。

clap-error-missing-argument = 缺少必要的引數：{ $argument }
clap-error-unknown-argument = 未知的引數：{ $argument }
clap-error-invalid-value = { $argument } 的值 { $value } 無效；有效值：{ $valid_values }
clap-error-invalid-subcommand = 子命令 { $subcommand } 無效；有效的子命令：{ $valid_subcommands }
clap-error-missing-subcommand = 缺少必要的子命令；有效的子命令：{ $valid_subcommands }
clap-error-no-equals = { $argument } 與 { $value } 之間應有 `=`
clap-error-too-many-values = { $argument } 的值過多；預期 { $expected }，實際 { $actual }
clap-error-too-few-values = { $argument } 的值過少；預期至少 { $min }，實際 { $actual }
clap-error-value-validation = { $argument } 的值 { $value } 無效
clap-error-argument-conflict = 涉及 { $argument } 的引數衝突
clap-error-invalid-utf8 = { $argument } 中的 UTF-8 無效
clap-error-io = 讀取 { $argument } 時發生 I/O 錯誤
clap-error-format = { $argument } 附近的命令列格式無效
