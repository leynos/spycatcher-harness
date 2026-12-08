harness-error-invalid-config = configuración no válida: { $message }
harness-error-cassette-not-found = no se ha encontrado la casete: { $cassette_name }
harness-error-request-mismatch = discrepancia de petición en la interacción { $interaction_id }: se esperaba { $expected_hash }, se ha observado { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = casete no válida: { $message }
harness-error-unsupported-cassette-format-version = versión del formato de casete { $found } no admitida; la versión admitida es { $supported }
harness-error-upstream-request-failed = la petición al upstream ha fallado: { $source }
harness-error-mode-not-yet-implemented = modo aún no implementado: { $mode }
harness-error-io = fallo de E/S: { $source }

cli-about = Arnés de pruebas determinista con grabación/reproducción para API de LLM
cli-long_about =
    Arnés de pruebas determinista con grabación/reproducción para API de LLM.
    { $binary } graba en casetes el tráfico de la API de LLM upstream, reproduce
    las respuestas de las casetes para conseguir pruebas repetibles y verifica la
    integridad de las casetes antes de que se utilicen en la automatización.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Precedencia de configuración: CLI > env > archivos de configuración > valores predeterminados.
    Los valores predeterminados de los subcomandos se fusionan desde el espacio de nombres `cmds`.
    Ejemplo:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefijo de las variables de entorno: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Las claves anidadas utilizan dos guiones bajos, p. ej.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Actúa como proxy hacia el upstream y graba las interacciones.
cli-replay-about = Reproduce las interacciones de una casete.
cli-verify-about = Verifica la integridad de la casete y de la configuración.

clap-error-missing-argument = falta el argumento requerido: { $argument }
clap-error-unknown-argument = argumento desconocido: { $argument }
clap-error-invalid-value = valor no válido { $value } para { $argument }; valores válidos: { $valid_values }
clap-error-invalid-subcommand = subcomando no válido { $subcommand }; subcomandos válidos: { $valid_subcommands }
clap-error-missing-subcommand = falta el subcomando requerido; subcomandos válidos: { $valid_subcommands }
clap-error-no-equals = se esperaba `=` entre { $argument } y { $value }
clap-error-too-many-values = demasiados valores para { $argument }; se esperaban { $expected }, se han recibido { $actual }
clap-error-too-few-values = valores insuficientes para { $argument }; se esperaban al menos { $min }, se han recibido { $actual }
clap-error-value-validation = valor no válido { $value } para { $argument }
clap-error-argument-conflict = conflicto de argumentos que afecta a { $argument }
clap-error-invalid-utf8 = UTF-8 no válido en { $argument }
clap-error-io = fallo de E/S al leer { $argument }
clap-error-format = formato de línea de comandos no válido cerca de { $argument }
