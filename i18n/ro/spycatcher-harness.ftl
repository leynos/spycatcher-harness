harness-error-invalid-config = configurație nevalidă: { $message }
harness-error-cassette-not-found = caseta nu a fost găsită: { $cassette_name }
harness-error-request-mismatch = nepotrivire a cererii la interacțiunea { $interaction_id }: așteptat { $expected_hash }, observat { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = casetă nevalidă: { $message }
harness-error-unsupported-cassette-format-version = versiunea { $found } a formatului casetei nu este acceptată; versiunea acceptată este { $supported }
harness-error-upstream-request-failed = cererea către upstream a eșuat: { $source }
harness-error-mode-not-yet-implemented = modul nu este încă implementat: { $mode }
harness-error-io = eroare de intrare/ieșire: { $source }

cli-about = Harness determinist de înregistrare/redare pentru testarea API-urilor LLM
cli-long_about =
    Harness determinist de înregistrare/redare pentru testarea API-urilor LLM.
    { $binary } înregistrează în casete traficul API-urilor LLM din upstream, redă
    răspunsurile din casete pentru teste repetabile și verifică integritatea
    casetelor înainte ca acestea să fie folosite în automatizări.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Prioritatea configurației: CLI > env > fișiere de configurare > valori implicite.
    Valorile implicite ale subcomenzilor se îmbină din spațiul de nume `cmds`.
    Exemplu:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefixul variabilelor de mediu: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Cheile imbricate folosesc două caractere de subliniere, de exemplu
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Transmite cererile prin proxy către upstream și înregistrează interacțiunile.
cli-replay-about = Redă interacțiunile dintr-o casetă.
cli-verify-about = Verifică integritatea casetei și a configurației.

clap-error-missing-argument = lipsește un argument obligatoriu: { $argument }
clap-error-unknown-argument = argument necunoscut: { $argument }
clap-error-invalid-value = valoare nevalidă { $value } pentru { $argument }; valori valide: { $valid_values }
clap-error-invalid-subcommand = subcomandă nevalidă { $subcommand }; subcomenzi valide: { $valid_subcommands }
clap-error-missing-subcommand = lipsește o subcomandă obligatorie; subcomenzi valide: { $valid_subcommands }
clap-error-no-equals = se aștepta `=` între { $argument } și { $value }
clap-error-too-many-values = prea multe valori pentru { $argument }; așteptate: { $expected }, primite: { $actual }
clap-error-too-few-values = prea puține valori pentru { $argument }; așteptate: cel puțin { $min }, primite: { $actual }
clap-error-value-validation = valoare nevalidă { $value } pentru { $argument }
clap-error-argument-conflict = conflict de argumente care implică { $argument }
clap-error-invalid-utf8 = UTF-8 nevalid în { $argument }
clap-error-io = eroare de intrare/ieșire la citirea argumentului { $argument }
clap-error-format = format nevalid al liniei de comandă lângă { $argument }
