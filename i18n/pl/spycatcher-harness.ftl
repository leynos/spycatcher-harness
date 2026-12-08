harness-error-invalid-config = nieprawidłowa konfiguracja: { $message }
harness-error-cassette-not-found = nie znaleziono kasety: { $cassette_name }
harness-error-request-mismatch = niezgodność żądania w interakcji { $interaction_id }: oczekiwano { $expected_hash }, zaobserwowano { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = nieprawidłowa kaseta: { $message }
harness-error-unsupported-cassette-format-version = nieobsługiwana wersja formatu kasety { $found }; obsługiwana wersja to { $supported }
harness-error-upstream-request-failed = żądanie do usługi nadrzędnej nie powiodło się: { $source }
harness-error-mode-not-yet-implemented = tryb nie został jeszcze zaimplementowany: { $mode }
harness-error-io = błąd wejścia/wyjścia: { $source }

cli-about = Deterministyczne jarzmo testowe z nagrywaniem i odtwarzaniem do testowania API modeli LLM
cli-long_about =
    Deterministyczne jarzmo testowe z nagrywaniem i odtwarzaniem do testowania API modeli LLM.
    { $binary } nagrywa na kasety ruch do nadrzędnych API modeli LLM, odtwarza
    odpowiedzi z kaset na potrzeby powtarzalnych testów i weryfikuje integralność
    kaset, zanim zostaną one użyte w automatyzacji.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Pierwszeństwo konfiguracji: CLI > env > pliki konfiguracyjne > wartości domyślne.
    Wartości domyślne podpoleceń są scalane z przestrzeni nazw `cmds`.
    Przykład:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefiks zmiennych środowiskowych: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Klucze zagnieżdżone używają podwójnych podkreśleń, np.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Przekazuj żądania do usługi nadrzędnej i nagrywaj interakcje.
cli-replay-about = Odtwarzaj interakcje z kasety.
cli-verify-about = Zweryfikuj integralność kasety i konfiguracji.

clap-error-missing-argument = brak wymaganego argumentu: { $argument }
clap-error-unknown-argument = nieznany argument: { $argument }
clap-error-invalid-value = nieprawidłowa wartość { $value } argumentu { $argument }; prawidłowe wartości: { $valid_values }
clap-error-invalid-subcommand = nieprawidłowe podpolecenie { $subcommand }; prawidłowe podpolecenia: { $valid_subcommands }
clap-error-missing-subcommand = brak wymaganego podpolecenia; prawidłowe podpolecenia: { $valid_subcommands }
clap-error-no-equals = oczekiwano `=` między { $argument } a { $value }
clap-error-too-many-values = zbyt wiele wartości argumentu { $argument }; oczekiwano { $expected }, otrzymano { $actual }
clap-error-too-few-values = zbyt mało wartości argumentu { $argument }; oczekiwano co najmniej { $min }, otrzymano { $actual }
clap-error-value-validation = nieprawidłowa wartość { $value } argumentu { $argument }
clap-error-argument-conflict = konflikt argumentów dotyczący argumentu { $argument }
clap-error-invalid-utf8 = nieprawidłowy UTF-8 w argumencie { $argument }
clap-error-io = błąd wejścia/wyjścia podczas odczytu argumentu { $argument }
clap-error-format = nieprawidłowy format wiersza poleceń w pobliżu argumentu { $argument }
