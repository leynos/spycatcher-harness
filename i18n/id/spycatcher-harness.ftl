harness-error-invalid-config = konfigurasi tidak sah: { $message }
harness-error-cassette-not-found = kaset tidak ditemukan: { $cassette_name }
harness-error-request-mismatch = ketidakcocokan permintaan pada interaksi { $interaction_id }: diharapkan { $expected_hash }, teramati { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = kaset tidak sah: { $message }
harness-error-unsupported-cassette-format-version = versi format kaset { $found } tidak didukung; versi yang didukung adalah { $supported }
harness-error-upstream-request-failed = permintaan upstream gagal: { $source }
harness-error-mode-not-yet-implemented = mode belum diimplementasikan: { $mode }
harness-error-io = kegagalan I/O: { $source }

cli-about = Harness rekam/putar ulang deterministik untuk pengujian API LLM
cli-long_about =
    Harness rekam/putar ulang deterministik untuk pengujian API LLM.
    { $binary } merekam lalu lintas API LLM upstream ke dalam kaset, memutar ulang
    respons kaset untuk pengujian yang dapat diulang, dan memverifikasi integritas
    kaset sebelum kaset tersebut digunakan dalam otomatisasi.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Prioritas konfigurasi: CLI > env > berkas konfigurasi > nilai bawaan.
    Nilai bawaan subperintah digabungkan dari namespace `cmds`.
    Contoh:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefiks variabel lingkungan: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Kunci bersarang menggunakan garis bawah ganda, misalnya
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Proksikan ke upstream dan rekam interaksi.
cli-replay-about = Putar ulang interaksi dari kaset.
cli-verify-about = Verifikasi integritas kaset dan konfigurasi.

clap-error-missing-argument = argumen wajib tidak ada: { $argument }
clap-error-unknown-argument = argumen tidak dikenal: { $argument }
clap-error-invalid-value = nilai { $value } tidak sah untuk { $argument }; nilai yang sah: { $valid_values }
clap-error-invalid-subcommand = subperintah { $subcommand } tidak sah; subperintah yang sah: { $valid_subcommands }
clap-error-missing-subcommand = subperintah wajib tidak ada; subperintah yang sah: { $valid_subcommands }
clap-error-no-equals = diharapkan `=` di antara { $argument } dan { $value }
clap-error-too-many-values = terlalu banyak nilai untuk { $argument }; diharapkan { $expected }, diterima { $actual }
clap-error-too-few-values = terlalu sedikit nilai untuk { $argument }; diharapkan sedikitnya { $min }, diterima { $actual }
clap-error-value-validation = nilai { $value } tidak sah untuk { $argument }
clap-error-argument-conflict = konflik argumen yang melibatkan { $argument }
clap-error-invalid-utf8 = UTF-8 tidak sah pada { $argument }
clap-error-io = kegagalan I/O saat membaca { $argument }
clap-error-format = format baris perintah tidak sah di dekat { $argument }
