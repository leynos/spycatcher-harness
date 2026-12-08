harness-error-invalid-config = ungültige Konfiguration: { $message }
harness-error-cassette-not-found = Kassette nicht gefunden: { $cassette_name }
harness-error-request-mismatch = Anfrageabweichung bei Interaktion { $interaction_id }: erwartet { $expected_hash }, beobachtet { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = ungültige Kassette: { $message }
harness-error-unsupported-cassette-format-version = nicht unterstützte Kassettenformatversion { $found }; unterstützt wird Version { $supported }
harness-error-upstream-request-failed = Upstream-Anfrage fehlgeschlagen: { $source }
harness-error-mode-not-yet-implemented = Modus noch nicht implementiert: { $mode }
harness-error-io = E/A-Fehler: { $source }

cli-about = Deterministisches Aufzeichnungs- und Wiedergabe-Harness für LLM-API-Tests
cli-long_about =
    Deterministisches Aufzeichnungs- und Wiedergabe-Harness für LLM-API-Tests.
    { $binary } zeichnet den LLM-API-Datenverkehr mit dem Upstream in Kassetten auf,
    gibt Antworten aus Kassetten für wiederholbare Tests wieder und überprüft die
    Integrität der Kassetten, bevor sie in der Automatisierung verwendet werden.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Rangfolge der Konfiguration: CLI > env > Konfigurationsdateien > Standardwerte.
    Standardwerte für Unterbefehle werden aus dem Namensraum `cmds` zusammengeführt.
    Beispiel:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Präfix für Umgebungsvariablen: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Verschachtelte Schlüssel verwenden doppelte Unterstriche, z. B.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Anfragen per Proxy an den Upstream weiterleiten und Interaktionen aufzeichnen.
cli-replay-about = Interaktionen aus einer Kassette wiedergeben.
cli-verify-about = Integrität von Kassette und Konfiguration überprüfen.

clap-error-missing-argument = erforderliches Argument fehlt: { $argument }
clap-error-unknown-argument = unbekanntes Argument: { $argument }
clap-error-invalid-value = ungültiger Wert { $value } für { $argument }; gültige Werte: { $valid_values }
clap-error-invalid-subcommand = ungültiger Unterbefehl { $subcommand }; gültige Unterbefehle: { $valid_subcommands }
clap-error-missing-subcommand = erforderlicher Unterbefehl fehlt; gültige Unterbefehle: { $valid_subcommands }
clap-error-no-equals = `=` zwischen { $argument } und { $value } erwartet
clap-error-too-many-values = zu viele Werte für { $argument }; erwartet { $expected }, erhalten { $actual }
clap-error-too-few-values = zu wenige Werte für { $argument }; erwartet mindestens { $min }, erhalten { $actual }
clap-error-value-validation = ungültiger Wert { $value } für { $argument }
clap-error-argument-conflict = Argumentkonflikt bei { $argument }
clap-error-invalid-utf8 = ungültiges UTF-8 in { $argument }
clap-error-io = E/A-Fehler beim Lesen von { $argument }
clap-error-format = ungültiges Befehlszeilenformat bei { $argument }
