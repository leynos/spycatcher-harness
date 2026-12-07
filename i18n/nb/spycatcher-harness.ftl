harness-error-invalid-config = ugyldig konfigurasjon: { $message }
harness-error-cassette-not-found = fant ikke kassetten: { $cassette_name }
harness-error-request-mismatch = forespørselsavvik ved interaksjon { $interaction_id }: forventet { $expected_hash }, observert { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = ugyldig kassett: { $message }
harness-error-unsupported-cassette-format-version = kassettformatversjon { $found } støttes ikke; støttet versjon er { $supported }
harness-error-upstream-request-failed = oppstrømsforespørselen mislyktes: { $source }
harness-error-mode-not-yet-implemented = modusen er ikke implementert ennå: { $mode }
harness-error-io = I/U-feil: { $source }

cli-about = Deterministisk testrigg for opptak og avspilling ved testing av LLM-API-er
cli-long_about =
    Deterministisk testrigg for opptak og avspilling ved testing av LLM-API-er.
    { $binary } tar opp trafikk mot oppstrøms LLM-API-er i kassetter, spiller av
    kassettsvar for repeterbare tester og verifiserer kassettenes integritet
    før kassettene brukes i automatisering.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Konfigurasjonsprioritet: CLI > env > konfigurasjonsfiler > standardverdier.
    Standardverdier for underkommandoer flettes inn fra navnerommet `cmds`.
    Eksempel:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefiks for miljøvariabler: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Nestede nøkler bruker doble understreker, f.eks.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Videresend forespørsler til oppstrømstjenesten og ta opp interaksjoner.
cli-replay-about = Spill av interaksjoner fra en kassett.
cli-verify-about = Verifiser integriteten til kassetten og konfigurasjonen.

clap-error-missing-argument = mangler påkrevd argument: { $argument }
clap-error-unknown-argument = ukjent argument: { $argument }
clap-error-invalid-value = ugyldig verdi { $value } for { $argument }; gyldige verdier: { $valid_values }
clap-error-invalid-subcommand = ugyldig underkommando { $subcommand }; gyldige underkommandoer: { $valid_subcommands }
clap-error-missing-subcommand = mangler påkrevd underkommando; gyldige underkommandoer: { $valid_subcommands }
clap-error-no-equals = forventet `=` mellom { $argument } og { $value }
clap-error-too-many-values = for mange verdier for { $argument }; forventet { $expected }, fikk { $actual }
clap-error-too-few-values = for få verdier for { $argument }; forventet minst { $min }, fikk { $actual }
clap-error-value-validation = ugyldig verdi { $value } for { $argument }
clap-error-argument-conflict = argumentkonflikt som involverer { $argument }
clap-error-invalid-utf8 = ugyldig UTF-8 i { $argument }
clap-error-io = I/U-feil ved lesing av { $argument }
clap-error-format = ugyldig kommandolinjeformat nær { $argument }
