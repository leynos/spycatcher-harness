harness-error-invalid-config = ugyldig konfiguration: { $message }
harness-error-cassette-not-found = kassette ikke fundet: { $cassette_name }
harness-error-request-mismatch = uoverensstemmelse i anmodning ved interaktion { $interaction_id }: forventede { $expected_hash }, observerede { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = ugyldig kassette: { $message }
harness-error-unsupported-cassette-format-version = ikke-understøttet kassetteformatversion { $found }; den understøttede version er { $supported }
harness-error-upstream-request-failed = upstream-anmodning mislykkedes: { $source }
harness-error-mode-not-yet-implemented = tilstand endnu ikke implementeret: { $mode }
harness-error-io = I/O-fejl: { $source }

cli-about = Deterministisk harness til optagelse og afspilning ved LLM-API-test
cli-long_about =
    Deterministisk harness til optagelse og afspilning ved LLM-API-test.
    { $binary } optager LLM-API-trafik mod upstream i kassetter, afspiller
    svar fra kassetter til gentagelige test og verificerer kassetternes
    integritet, før kassetterne bruges i automatisering.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Konfigurationsprioritet: CLI > env > konfigurationsfiler > standardværdier.
    Standardværdier for underkommandoer flettes ind fra navnerummet `cmds`.
    Eksempel:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Præfiks for miljøvariabler: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Indlejrede nøgler bruger dobbelte understregninger, f.eks.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Videresend anmodninger til upstream via proxy, og optag interaktioner.
cli-replay-about = Afspil interaktioner fra en kassette.
cli-verify-about = Verificér kassettens og konfigurationens integritet.

clap-error-missing-argument = manglende påkrævet argument: { $argument }
clap-error-unknown-argument = ukendt argument: { $argument }
clap-error-invalid-value = ugyldig værdi { $value } til { $argument }; gyldige værdier: { $valid_values }
clap-error-invalid-subcommand = ugyldig underkommando { $subcommand }; gyldige underkommandoer: { $valid_subcommands }
clap-error-missing-subcommand = manglende påkrævet underkommando; gyldige underkommandoer: { $valid_subcommands }
clap-error-no-equals = forventede `=` mellem { $argument } og { $value }
clap-error-too-many-values = for mange værdier til { $argument }; forventede { $expected }, fik { $actual }
clap-error-too-few-values = for få værdier til { $argument }; forventede mindst { $min }, fik { $actual }
clap-error-value-validation = ugyldig værdi { $value } til { $argument }
clap-error-argument-conflict = argumentkonflikt vedrørende { $argument }
clap-error-invalid-utf8 = ugyldig UTF-8 i { $argument }
clap-error-io = I/O-fejl under læsning af { $argument }
clap-error-format = ugyldigt kommandolinjeformat nær { $argument }
