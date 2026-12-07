harness-error-invalid-config = ongeldige configuratie: { $message }
harness-error-cassette-not-found = cassette niet gevonden: { $cassette_name }
harness-error-request-mismatch = niet-overeenkomend verzoek bij interactie { $interaction_id }: verwacht { $expected_hash }, waargenomen { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = ongeldige cassette: { $message }
harness-error-unsupported-cassette-format-version = niet-ondersteunde cassetteformaatversie { $found }; ondersteunde versie is { $supported }
harness-error-upstream-request-failed = upstreamverzoek mislukt: { $source }
harness-error-mode-not-yet-implemented = modus nog niet geïmplementeerd: { $mode }
harness-error-io = I/O-fout: { $source }

cli-about = Deterministisch testharnas voor opnemen en afspelen bij het testen van LLM-API's
cli-long_about =
    Deterministisch testharnas voor opnemen en afspelen bij het testen van LLM-API's.
    { $binary } neemt verkeer naar upstream-LLM-API's op in cassettes, speelt
    cassetteantwoorden af voor herhaalbare tests en verifieert de integriteit
    van cassettes voordat die cassettes in automatisering worden gebruikt.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Configuratievoorrang: CLI > env > configuratiebestanden > standaardwaarden.
    Standaardwaarden voor subopdrachten worden samengevoegd vanuit de naamruimte `cmds`.
    Voorbeeld:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefix voor omgevingsvariabelen: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Geneste sleutels gebruiken dubbele onderstrepingstekens, bijv.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Stuur verzoeken door naar de upstream en neem interacties op.
cli-replay-about = Speel interacties uit een cassette af.
cli-verify-about = Verifieer de integriteit van cassette en configuratie.

clap-error-missing-argument = verplicht argument ontbreekt: { $argument }
clap-error-unknown-argument = onbekend argument: { $argument }
clap-error-invalid-value = ongeldige waarde { $value } voor { $argument }; geldige waarden: { $valid_values }
clap-error-invalid-subcommand = ongeldige subopdracht { $subcommand }; geldige subopdrachten: { $valid_subcommands }
clap-error-missing-subcommand = verplichte subopdracht ontbreekt; geldige subopdrachten: { $valid_subcommands }
clap-error-no-equals = `=` verwacht tussen { $argument } en { $value }
clap-error-too-many-values = te veel waarden voor { $argument }; verwacht { $expected }, ontvangen { $actual }
clap-error-too-few-values = te weinig waarden voor { $argument }; verwacht ten minste { $min }, ontvangen { $actual }
clap-error-value-validation = ongeldige waarde { $value } voor { $argument }
clap-error-argument-conflict = argumentconflict met betrekking tot { $argument }
clap-error-invalid-utf8 = ongeldige UTF-8 in { $argument }
clap-error-io = I/O-fout bij het lezen van { $argument }
clap-error-format = ongeldige opdrachtregelindeling nabij { $argument }
