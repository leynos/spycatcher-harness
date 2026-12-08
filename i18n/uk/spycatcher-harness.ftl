harness-error-invalid-config = неприпустима конфігурація: { $message }
harness-error-cassette-not-found = касету не знайдено: { $cassette_name }
harness-error-request-mismatch = невідповідність запиту у взаємодії { $interaction_id }: очікувалося { $expected_hash }, отримано { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = неприпустима касета: { $message }
harness-error-unsupported-cassette-format-version = непідтримувана версія формату касети { $found }; підтримується версія { $supported }
harness-error-upstream-request-failed = не вдалося виконати запит до висхідного сервісу: { $source }
harness-error-mode-not-yet-implemented = режим ще не реалізовано: { $mode }
harness-error-io = помилка введення-виведення: { $source }

cli-about = Детермінована оснастка запису й відтворення для тестування API LLM
cli-long_about =
    Детермінована оснастка запису й відтворення для тестування API LLM.
    { $binary } записує трафік висхідного API LLM до касет, відтворює
    відповіді з касет для повторюваних тестів і перевіряє цілісність касет,
    перш ніж ці касети буде використано в автоматизації.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Пріоритет конфігурації: CLI > env > файли конфігурації > типові значення.
    Типові значення підкоманд об’єднуються з простору імен `cmds`.
    Приклад:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Префікс змінних середовища: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Вкладені ключі записуються через подвійне підкреслення, наприклад
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Проксіювати запити до висхідного сервісу та записувати взаємодії.
cli-replay-about = Відтворювати взаємодії з касети.
cli-verify-about = Перевіряти цілісність касети та конфігурації.

clap-error-missing-argument = відсутній обов’язковий аргумент: { $argument }
clap-error-unknown-argument = невідомий аргумент: { $argument }
clap-error-invalid-value = неприпустиме значення { $value } для { $argument }; припустимі значення: { $valid_values }
clap-error-invalid-subcommand = неприпустима підкоманда { $subcommand }; припустимі підкоманди: { $valid_subcommands }
clap-error-missing-subcommand = відсутня обов’язкова підкоманда; припустимі підкоманди: { $valid_subcommands }
clap-error-no-equals = очікувався знак `=` між { $argument } та { $value }
clap-error-too-many-values = забагато значень для { $argument }; очікувалося { $expected }, отримано { $actual }
clap-error-too-few-values = замало значень для { $argument }; очікувалося щонайменше { $min }, отримано { $actual }
clap-error-value-validation = неприпустиме значення { $value } для { $argument }
clap-error-argument-conflict = конфлікт аргументів за участю { $argument }
clap-error-invalid-utf8 = неприпустимий UTF-8 у { $argument }
clap-error-io = помилка введення-виведення під час читання { $argument }
clap-error-format = неприпустимий формат командного рядка поблизу { $argument }
