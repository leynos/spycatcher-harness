harness-error-invalid-config = پیکربندی نامعتبر: { $message }
harness-error-cassette-not-found = کاست پیدا نشد: { $cassette_name }
harness-error-request-mismatch = ناهمخوانی درخواست در تعامل { $interaction_id }: مورد انتظار { $expected_hash }، مشاهده‌شده { $observed_hash }؛ { $diff_summary }
harness-error-invalid-cassette = کاست نامعتبر: { $message }
harness-error-unsupported-cassette-format-version = نسخهٔ قالب کاست { $found } پشتیبانی نمی‌شود؛ نسخهٔ پشتیبانی‌شده { $supported } است
harness-error-upstream-request-failed = درخواست به سرویس بالادستی ناموفق بود: { $source }
harness-error-mode-not-yet-implemented = این حالت هنوز پیاده‌سازی نشده است: { $mode }
harness-error-io = خطای ورودی/خروجی: { $source }

cli-about = بستر آزمون قطعی با ضبط/بازپخش برای APIهای LLM
cli-long_about =
    بستر آزمون قطعی با ضبط/بازپخش برای APIهای LLM.
    ابزار { $binary } ترافیک API بالادستی LLM را در کاست‌ها ضبط می‌کند،
    پاسخ‌های کاست‌ها را برای آزمون‌های تکرارپذیر بازپخش می‌کند و یکپارچگی کاست‌ها را
    پیش از به‌کارگیری آن‌ها در خودکارسازی راستی‌آزمایی می‌کند.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    تقدم پیکربندی: CLI > env > پرونده‌های پیکربندی > پیش‌فرض‌ها.
    پیش‌فرض‌های زیرفرمان‌ها از فضای نام `cmds` ادغام می‌شوند.
    نمونه:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    پیشوند متغیرهای محیطی: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    کلیدهای تودرتو از دو زیرخط پیاپی استفاده می‌کنند، برای نمونه
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = پراکسی‌کردن درخواست‌ها به سرویس بالادستی و ضبط تعامل‌ها.
cli-replay-about = بازپخش تعامل‌ها از یک کاست.
cli-verify-about = راستی‌آزمایی یکپارچگی کاست و پیکربندی.

clap-error-missing-argument = آرگومان الزامی ارائه نشده است: { $argument }
clap-error-unknown-argument = آرگومان ناشناخته: { $argument }
clap-error-invalid-value = مقدار نامعتبر { $value } برای { $argument }؛ مقادیر معتبر: { $valid_values }
clap-error-invalid-subcommand = زیرفرمان نامعتبر { $subcommand }؛ زیرفرمان‌های معتبر: { $valid_subcommands }
clap-error-missing-subcommand = زیرفرمان الزامی ارائه نشده است؛ زیرفرمان‌های معتبر: { $valid_subcommands }
clap-error-no-equals = میان { $argument } و { $value } علامت `=` انتظار می‌رفت
clap-error-too-many-values = تعداد مقادیر { $argument } بیش از حد است؛ مورد انتظار { $expected }، دریافت‌شده { $actual }
clap-error-too-few-values = تعداد مقادیر { $argument } کمتر از حد است؛ مورد انتظار دست‌کم { $min }، دریافت‌شده { $actual }
clap-error-value-validation = مقدار نامعتبر { $value } برای { $argument }
clap-error-argument-conflict = تعارض آرگومان‌ها در ارتباط با { $argument }
clap-error-invalid-utf8 = کدگذاری UTF-8 نامعتبر در { $argument }
clap-error-io = خطای ورودی/خروجی هنگام خواندن { $argument }
clap-error-format = قالب نامعتبر خط فرمان در نزدیکی { $argument }
