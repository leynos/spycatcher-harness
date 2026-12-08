harness-error-invalid-config = недопустимая конфигурация: { $message }
harness-error-cassette-not-found = кассета не найдена: { $cassette_name }
harness-error-request-mismatch = несовпадение запроса во взаимодействии { $interaction_id }: ожидалось { $expected_hash }, получено { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = недопустимая кассета: { $message }
harness-error-unsupported-cassette-format-version = неподдерживаемая версия формата кассеты { $found }; поддерживается версия { $supported }
harness-error-upstream-request-failed = сбой запроса к вышестоящему серверу: { $source }
harness-error-mode-not-yet-implemented = режим ещё не реализован: { $mode }
harness-error-io = ошибка ввода-вывода: { $source }

cli-about = Детерминированная оснастка записи и воспроизведения для тестирования API LLM
cli-long_about =
    Детерминированная оснастка записи и воспроизведения для тестирования API LLM.
    { $binary } записывает в кассеты трафик API LLM вышестоящего сервера,
    воспроизводит ответы из кассет для повторяемых тестов и проверяет
    целостность кассет до их использования в автоматизации.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Приоритет конфигурации: CLI > env > файлы конфигурации > значения по умолчанию.
    Значения по умолчанию для подкоманд объединяются из пространства имён `cmds`.
    Пример:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Префикс переменных окружения: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Вложенные ключи записываются через двойное подчёркивание, например
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Проксировать запросы к вышестоящему серверу и записывать взаимодействия.
cli-replay-about = Воспроизводить взаимодействия из кассеты.
cli-verify-about = Проверить целостность кассеты и конфигурации.

clap-error-missing-argument = отсутствует обязательный аргумент: { $argument }
clap-error-unknown-argument = неизвестный аргумент: { $argument }
clap-error-invalid-value = недопустимое значение { $value } для { $argument }; допустимые значения: { $valid_values }
clap-error-invalid-subcommand = недопустимая подкоманда { $subcommand }; допустимые подкоманды: { $valid_subcommands }
clap-error-missing-subcommand = отсутствует обязательная подкоманда; допустимые подкоманды: { $valid_subcommands }
clap-error-no-equals = ожидался знак `=` между { $argument } и { $value }
clap-error-too-many-values = слишком много значений для { $argument }; ожидалось { $expected }, получено { $actual }
clap-error-too-few-values = слишком мало значений для { $argument }; ожидалось не менее { $min }, получено { $actual }
clap-error-value-validation = недопустимое значение { $value } для { $argument }
clap-error-argument-conflict = конфликт аргументов с участием { $argument }
clap-error-invalid-utf8 = недопустимый UTF-8 в { $argument }
clap-error-io = ошибка ввода-вывода при чтении { $argument }
clap-error-format = недопустимый формат командной строки рядом с { $argument }
