harness-error-invalid-config = cấu hình không hợp lệ: { $message }
harness-error-cassette-not-found = không tìm thấy cassette: { $cassette_name }
harness-error-request-mismatch = yêu cầu không khớp tại lượt tương tác { $interaction_id }: mong đợi { $expected_hash }, nhận được { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = cassette không hợp lệ: { $message }
harness-error-unsupported-cassette-format-version = phiên bản định dạng cassette { $found } không được hỗ trợ; phiên bản được hỗ trợ là { $supported }
harness-error-upstream-request-failed = yêu cầu tới dịch vụ upstream thất bại: { $source }
harness-error-mode-not-yet-implemented = chế độ chưa được triển khai: { $mode }
harness-error-io = lỗi vào/ra: { $source }

cli-about = Bộ khung ghi và phát lại tất định để kiểm thử API LLM
cli-long_about =
    Bộ khung ghi và phát lại tất định để kiểm thử API LLM.
    { $binary } ghi lưu lượng API LLM upstream vào các cassette, phát lại
    phản hồi từ cassette để kiểm thử lặp lại được, và xác minh tính toàn vẹn
    của cassette trước khi các cassette đó được dùng trong tự động hóa.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Thứ tự ưu tiên cấu hình: CLI > env > tệp cấu hình > giá trị mặc định.
    Giá trị mặc định của lệnh con được hợp nhất từ không gian tên `cmds`.
    Ví dụ:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Tiền tố biến môi trường: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Khóa lồng nhau dùng hai dấu gạch dưới, ví dụ
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Làm proxy tới dịch vụ upstream và ghi các lượt tương tác.
cli-replay-about = Phát lại các lượt tương tác từ một cassette.
cli-verify-about = Xác minh tính toàn vẹn của cassette và cấu hình.

clap-error-missing-argument = thiếu đối số bắt buộc: { $argument }
clap-error-unknown-argument = đối số không xác định: { $argument }
clap-error-invalid-value = giá trị { $value } không hợp lệ cho { $argument }; giá trị hợp lệ: { $valid_values }
clap-error-invalid-subcommand = lệnh con { $subcommand } không hợp lệ; lệnh con hợp lệ: { $valid_subcommands }
clap-error-missing-subcommand = thiếu lệnh con bắt buộc; lệnh con hợp lệ: { $valid_subcommands }
clap-error-no-equals = mong đợi `=` giữa { $argument } và { $value }
clap-error-too-many-values = quá nhiều giá trị cho { $argument }; mong đợi { $expected }, nhận được { $actual }
clap-error-too-few-values = quá ít giá trị cho { $argument }; mong đợi ít nhất { $min }, nhận được { $actual }
clap-error-value-validation = giá trị { $value } không hợp lệ cho { $argument }
clap-error-argument-conflict = xung đột đối số liên quan đến { $argument }
clap-error-invalid-utf8 = UTF-8 không hợp lệ trong { $argument }
clap-error-io = lỗi vào/ra khi đọc { $argument }
clap-error-format = định dạng dòng lệnh không hợp lệ gần { $argument }
