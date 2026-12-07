harness-error-invalid-config = 配置无效：{ $message }
harness-error-cassette-not-found = 找不到卡带：{ $cassette_name }
harness-error-request-mismatch = 交互 { $interaction_id } 的请求不匹配：预期 { $expected_hash }，实际 { $observed_hash }；{ $diff_summary }
harness-error-invalid-cassette = 卡带无效：{ $message }
harness-error-unsupported-cassette-format-version = 不支持的卡带格式版本 { $found }；支持的版本为 { $supported }
harness-error-upstream-request-failed = 上游请求失败：{ $source }
harness-error-mode-not-yet-implemented = 模式尚未实现：{ $mode }
harness-error-io = I/O 错误：{ $source }

cli-about = 面向 LLM API 的确定性录制/回放测试工具
cli-long_about =
    面向 LLM API 的确定性录制/回放测试工具。
    { $binary } 将上游 LLM API 流量录制到卡带中，
    回放卡带中的响应以支持可重复的测试，
    并在这些卡带用于自动化之前校验其完整性。
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    配置优先级：CLI > env > 配置文件 > 默认值。
    子命令的默认值从 `cmds` 命名空间合并而来。
    示例：
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    环境变量前缀：SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    嵌套键使用双下划线，例如
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL。

cli-record-about = 将请求代理到上游并录制交互。
cli-replay-about = 回放卡带中的交互。
cli-verify-about = 校验卡带和配置的完整性。

clap-error-missing-argument = 缺少必需的参数：{ $argument }
clap-error-unknown-argument = 未知参数：{ $argument }
clap-error-invalid-value = { $argument } 的值 { $value } 无效；有效值：{ $valid_values }
clap-error-invalid-subcommand = 子命令 { $subcommand } 无效；有效的子命令：{ $valid_subcommands }
clap-error-missing-subcommand = 缺少必需的子命令；有效的子命令：{ $valid_subcommands }
clap-error-no-equals = { $argument } 与 { $value } 之间应有 `=`
clap-error-too-many-values = { $argument } 的值过多；预期 { $expected }，实际 { $actual }
clap-error-too-few-values = { $argument } 的值过少；预期至少 { $min }，实际 { $actual }
clap-error-value-validation = { $argument } 的值 { $value } 无效
clap-error-argument-conflict = 涉及 { $argument } 的参数冲突
clap-error-invalid-utf8 = { $argument } 中的 UTF-8 无效
clap-error-io = 读取 { $argument } 时发生 I/O 错误
clap-error-format = { $argument } 附近的命令行格式无效
