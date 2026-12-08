harness-error-invalid-config = 설정이 잘못되었습니다: { $message }
harness-error-cassette-not-found = 카세트를 찾을 수 없습니다: { $cassette_name }
harness-error-request-mismatch = 상호작용 { $interaction_id }에서 요청 불일치가 발생했습니다: 예상 { $expected_hash }, 관측 { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = 카세트가 잘못되었습니다: { $message }
harness-error-unsupported-cassette-format-version = 지원하지 않는 카세트 형식 버전 { $found }입니다. 지원하는 버전은 { $supported }입니다
harness-error-upstream-request-failed = 업스트림 요청에 실패했습니다: { $source }
harness-error-mode-not-yet-implemented = 모드가 아직 구현되지 않았습니다: { $mode }
harness-error-io = I/O 오류가 발생했습니다: { $source }

cli-about = LLM API 테스트를 위한 결정적 기록/재생 하네스
cli-long_about =
    LLM API 테스트를 위한 결정적 기록/재생 하네스.
    { $binary }은(는) 업스트림 LLM API 트래픽을 카세트에 기록하고,
    반복 가능한 테스트를 위해 카세트의 응답을 재생하며,
    카세트를 자동화에 사용하기 전에 카세트의 무결성을 검증합니다.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    설정 우선순위: CLI > env > 설정 파일 > 기본값.
    하위 명령의 기본값은 `cmds` 네임스페이스에서 병합됩니다.
    예:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    환경 변수 접두사: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    중첩 키에는 밑줄 두 개를 사용합니다. 예:
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = 업스트림으로 프록시하고 상호작용을 기록합니다.
cli-replay-about = 카세트의 상호작용을 재생합니다.
cli-verify-about = 카세트와 설정의 무결성을 검증합니다.

clap-error-missing-argument = 필수 인자가 없습니다: { $argument }
clap-error-unknown-argument = 알 수 없는 인자입니다: { $argument }
clap-error-invalid-value = { $argument }의 값 { $value }이(가) 잘못되었습니다. 유효한 값: { $valid_values }
clap-error-invalid-subcommand = 하위 명령 { $subcommand }이(가) 잘못되었습니다. 유효한 하위 명령: { $valid_subcommands }
clap-error-missing-subcommand = 필수 하위 명령이 없습니다. 유효한 하위 명령: { $valid_subcommands }
clap-error-no-equals = { $argument }와(과) { $value } 사이에 `=` 기호가 필요합니다
clap-error-too-many-values = { $argument }의 값이 너무 많습니다. 예상 { $expected }, 실제 { $actual }
clap-error-too-few-values = { $argument }의 값이 너무 적습니다. 예상 최소 { $min }, 실제 { $actual }
clap-error-value-validation = { $argument }의 값 { $value }이(가) 잘못되었습니다
clap-error-argument-conflict = { $argument }와(과) 관련된 인자 충돌이 있습니다
clap-error-invalid-utf8 = { $argument }에 잘못된 UTF-8이 있습니다
clap-error-io = { $argument }을(를) 읽는 중 I/O 오류가 발생했습니다
clap-error-format = { $argument } 근처의 명령줄 형식이 잘못되었습니다
