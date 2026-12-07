harness-error-invalid-config = ogiltig konfiguration: { $message }
harness-error-cassette-not-found = kassetten hittades inte: { $cassette_name }
harness-error-request-mismatch = begäran matchar inte vid interaktion { $interaction_id }: förväntat { $expected_hash }, observerat { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = ogiltig kassett: { $message }
harness-error-unsupported-cassette-format-version = kassettformatversion { $found } stöds inte; version { $supported } stöds
harness-error-upstream-request-failed = begäran till uppströmstjänsten misslyckades: { $source }
harness-error-mode-not-yet-implemented = läget är inte implementerat ännu: { $mode }
harness-error-io = I/O-fel: { $source }

cli-about = Deterministisk testrigg med inspelning och uppspelning för LLM-API:er
cli-long_about =
    Deterministisk testrigg med inspelning och uppspelning för LLM-API:er.
    { $binary } spelar in trafik mot uppströmstjänstens LLM-API i kassetter,
    spelar upp kassetternas svar för repeterbara tester och verifierar
    kassetternas integritet innan kassetterna används i automatisering.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Konfigurationens prioritetsordning: CLI > env > konfigurationsfiler > standardvärden.
    Standardvärden för underkommandon slås samman från namnrymden `cmds`.
    Exempel:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Miljövariabelprefix: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Nästlade nycklar använder dubbla understreck, t.ex.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Vidarebefordra begäranden via proxy till uppströmstjänsten och spela in interaktioner.
cli-replay-about = Spela upp interaktioner från en kassett.
cli-verify-about = Verifiera kassettens och konfigurationens integritet.

clap-error-missing-argument = obligatoriskt argument saknas: { $argument }
clap-error-unknown-argument = okänt argument: { $argument }
clap-error-invalid-value = ogiltigt värde { $value } för { $argument }; giltiga värden: { $valid_values }
clap-error-invalid-subcommand = ogiltigt underkommando { $subcommand }; giltiga underkommandon: { $valid_subcommands }
clap-error-missing-subcommand = obligatoriskt underkommando saknas; giltiga underkommandon: { $valid_subcommands }
clap-error-no-equals = `=` förväntades mellan { $argument } och { $value }
clap-error-too-many-values = för många värden för { $argument }; förväntat { $expected }, faktiskt { $actual }
clap-error-too-few-values = för få värden för { $argument }; förväntat minst { $min }, faktiskt { $actual }
clap-error-value-validation = ogiltigt värde { $value } för { $argument }
clap-error-argument-conflict = argumentkonflikt som rör { $argument }
clap-error-invalid-utf8 = ogiltig UTF-8 i { $argument }
clap-error-io = I/O-fel vid läsning av { $argument }
clap-error-format = ogiltigt kommandoradsformat nära { $argument }
