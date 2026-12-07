harness-error-invalid-config = neplatná konfigurace: { $message }
harness-error-cassette-not-found = kazeta nenalezena: { $cassette_name }
harness-error-request-mismatch = neshoda požadavku u interakce { $interaction_id }: očekáváno { $expected_hash }, zjištěno { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = neplatná kazeta: { $message }
harness-error-unsupported-cassette-format-version = nepodporovaná verze formátu kazety { $found }; podporovaná verze je { $supported }
harness-error-upstream-request-failed = požadavek na upstream selhal: { $source }
harness-error-mode-not-yet-implemented = režim zatím není implementován: { $mode }
harness-error-io = vstupně-výstupní chyba: { $source }

cli-about = Deterministický harness pro záznam a přehrávání při testování LLM API
cli-long_about =
    Deterministický harness pro záznam a přehrávání při testování LLM API.
    { $binary } zaznamenává komunikaci s upstream LLM API do kazet, přehrává
    odpovědi z kazet pro opakovatelné testy a ověřuje integritu kazet
    před jejich použitím v automatizaci.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Priorita konfigurace: CLI > env > konfigurační soubory > výchozí hodnoty.
    Výchozí hodnoty podpříkazů se slučují ze jmenného prostoru `cmds`.
    Příklad:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Předpona proměnných prostředí: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Vnořené klíče používají dvojité podtržítko, např.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Přeposílat požadavky přes proxy na upstream a zaznamenávat interakce.
cli-replay-about = Přehrávat interakce z kazety.
cli-verify-about = Ověřit integritu kazety a konfigurace.

clap-error-missing-argument = chybí povinný argument: { $argument }
clap-error-unknown-argument = neznámý argument: { $argument }
clap-error-invalid-value = neplatná hodnota { $value } pro { $argument }; platné hodnoty: { $valid_values }
clap-error-invalid-subcommand = neplatný podpříkaz { $subcommand }; platné podpříkazy: { $valid_subcommands }
clap-error-missing-subcommand = chybí povinný podpříkaz; platné podpříkazy: { $valid_subcommands }
clap-error-no-equals = mezi { $argument } a { $value } se očekává `=`
clap-error-too-many-values = příliš mnoho hodnot pro { $argument }; očekáváno { $expected }, obdrženo { $actual }
clap-error-too-few-values = příliš málo hodnot pro { $argument }; očekáváno alespoň { $min }, obdrženo { $actual }
clap-error-value-validation = neplatná hodnota { $value } pro { $argument }
clap-error-argument-conflict = konflikt argumentů u { $argument }
clap-error-invalid-utf8 = neplatné kódování UTF-8 v { $argument }
clap-error-io = vstupně-výstupní chyba při čtení { $argument }
clap-error-format = neplatný formát příkazové řádky poblíž { $argument }
