harness-error-invalid-config = geçersiz yapılandırma: { $message }
harness-error-cassette-not-found = kaset bulunamadı: { $cassette_name }
harness-error-request-mismatch = { $interaction_id } etkileşiminde istek uyuşmazlığı: beklenen { $expected_hash }, gözlenen { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = geçersiz kaset: { $message }
harness-error-unsupported-cassette-format-version = desteklenmeyen kaset biçimi sürümü { $found }; desteklenen sürüm { $supported }
harness-error-upstream-request-failed = yukarı akış isteği başarısız oldu: { $source }
harness-error-mode-not-yet-implemented = mod henüz uygulanmadı: { $mode }
harness-error-io = G/Ç hatası: { $source }

cli-about = LLM API testleri için deterministik kaydetme/yeniden oynatma düzeneği
cli-long_about =
    LLM API testleri için deterministik kaydetme/yeniden oynatma düzeneği.
    { $binary }, yukarı akış LLM API trafiğini kasetlere kaydeder, yinelenebilir
    testler için kaset yanıtlarını yeniden oynatır ve kasetler otomasyonda
    kullanılmadan önce kaset bütünlüğünü doğrular.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Yapılandırma önceliği: CLI > env > yapılandırma dosyaları > varsayılanlar.
    Alt komut varsayılanları `cmds` ad alanından birleştirilir.
    Örnek:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Ortam değişkeni ön eki: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    İç içe anahtarlar çift alt çizgi kullanır, örneğin
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = İstekleri proxy üzerinden yukarı akışa iletir ve etkileşimleri kaydeder.
cli-replay-about = Bir kasetteki etkileşimleri yeniden oynatır.
cli-verify-about = Kaset ve yapılandırma bütünlüğünü doğrular.

clap-error-missing-argument = zorunlu bağımsız değişken eksik: { $argument }
clap-error-unknown-argument = bilinmeyen bağımsız değişken: { $argument }
clap-error-invalid-value = { $argument } için geçersiz değer { $value }; geçerli değerler: { $valid_values }
clap-error-invalid-subcommand = geçersiz alt komut { $subcommand }; geçerli alt komutlar: { $valid_subcommands }
clap-error-missing-subcommand = zorunlu alt komut eksik; geçerli alt komutlar: { $valid_subcommands }
clap-error-no-equals = { $argument } ile { $value } arasında `=` bekleniyordu
clap-error-too-many-values = { $argument } için çok fazla değer; beklenen { $expected }, alınan { $actual }
clap-error-too-few-values = { $argument } için çok az değer; beklenen en az { $min }, alınan { $actual }
clap-error-value-validation = { $argument } için geçersiz değer { $value }
clap-error-argument-conflict = { $argument } ile ilgili bağımsız değişken çakışması
clap-error-invalid-utf8 = { $argument } içinde geçersiz UTF-8
clap-error-io = { $argument } okunurken G/Ç hatası
clap-error-format = { $argument } yakınında geçersiz komut satırı biçimi
