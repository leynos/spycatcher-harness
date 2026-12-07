harness-error-invalid-config = configuración no válida: { $message }
harness-error-cassette-not-found = no se encontró el casete: { $cassette_name }
harness-error-request-mismatch = discrepancia de solicitud en la interacción { $interaction_id }: se esperaba { $expected_hash }, se observó { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = casete no válido: { $message }
harness-error-unsupported-cassette-format-version = versión del formato de casete { $found } no compatible; la versión compatible es { $supported }
harness-error-upstream-request-failed = falló la solicitud al upstream: { $source }
harness-error-mode-not-yet-implemented = modo aún no implementado: { $mode }
harness-error-io = falla de E/S: { $source }

cli-about = Arnés de pruebas determinista con grabación/reproducción para API de LLM
cli-long_about =
    Arnés de pruebas determinista con grabación/reproducción para API de LLM.
    { $binary } graba en casetes el tráfico de la API de LLM upstream, reproduce
    las respuestas de los casetes para obtener pruebas repetibles y verifica la
    integridad de los casetes antes de que se usen en la automatización.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Precedencia de configuración: CLI > env > archivos de configuración > valores predeterminados.
    Los valores predeterminados de los subcomandos se combinan desde el espacio de nombres `cmds`.
    Ejemplo:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefijo de las variables de entorno: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Las claves anidadas usan doble guion bajo, p. ej.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Actuar como proxy hacia el upstream y grabar las interacciones.
cli-replay-about = Reproducir las interacciones de un casete.
cli-verify-about = Verificar la integridad del casete y de la configuración.

clap-error-missing-argument = falta un argumento obligatorio: { $argument }
clap-error-unknown-argument = argumento desconocido: { $argument }
clap-error-invalid-value = valor no válido { $value } para { $argument }; valores válidos: { $valid_values }
clap-error-invalid-subcommand = subcomando no válido { $subcommand }; subcomandos válidos: { $valid_subcommands }
clap-error-missing-subcommand = falta un subcomando obligatorio; subcomandos válidos: { $valid_subcommands }
clap-error-no-equals = se esperaba `=` entre { $argument } y { $value }
clap-error-too-many-values = demasiados valores para { $argument }; se esperaban { $expected }, se recibieron { $actual }
clap-error-too-few-values = muy pocos valores para { $argument }; se esperaban al menos { $min }, se recibieron { $actual }
clap-error-value-validation = valor no válido { $value } para { $argument }
clap-error-argument-conflict = conflicto de argumentos relacionado con { $argument }
clap-error-invalid-utf8 = UTF-8 no válido en { $argument }
clap-error-io = falla de E/S al leer { $argument }
clap-error-format = formato de línea de comandos no válido cerca de { $argument }
