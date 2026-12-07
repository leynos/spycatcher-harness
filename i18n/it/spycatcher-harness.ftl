harness-error-invalid-config = configurazione non valida: { $message }
harness-error-cassette-not-found = cassetta non trovata: { $cassette_name }
harness-error-request-mismatch = mancata corrispondenza della richiesta nell'interazione { $interaction_id }: previsto { $expected_hash }, rilevato { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = cassetta non valida: { $message }
harness-error-unsupported-cassette-format-version = versione del formato della cassetta { $found } non supportata; la versione supportata è { $supported }
harness-error-upstream-request-failed = richiesta upstream non riuscita: { $source }
harness-error-mode-not-yet-implemented = modalità non ancora implementata: { $mode }
harness-error-io = errore di I/O: { $source }

cli-about = Harness deterministico di registrazione e riproduzione per il test delle API LLM
cli-long_about =
    Harness deterministico di registrazione e riproduzione per il test delle API LLM.
    { $binary } registra il traffico delle API LLM upstream in cassette, riproduce
    le risposte delle cassette per test ripetibili e verifica l'integrità delle
    cassette prima che vengano usate nell'automazione.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Precedenza della configurazione: CLI > env > file di configurazione > valori predefiniti.
    I valori predefiniti dei sottocomandi vengono uniti a partire dal namespace `cmds`.
    Esempio:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefisso delle variabili d'ambiente: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Le chiavi annidate usano un doppio trattino basso, ad es.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Fa da proxy verso l'upstream e registra le interazioni.
cli-replay-about = Riproduce le interazioni da una cassetta.
cli-verify-about = Verifica l'integrità della cassetta e della configurazione.

clap-error-missing-argument = argomento obbligatorio mancante: { $argument }
clap-error-unknown-argument = argomento sconosciuto: { $argument }
clap-error-invalid-value = valore { $value } non valido per { $argument }; valori validi: { $valid_values }
clap-error-invalid-subcommand = sottocomando { $subcommand } non valido; sottocomandi validi: { $valid_subcommands }
clap-error-missing-subcommand = sottocomando obbligatorio mancante; sottocomandi validi: { $valid_subcommands }
clap-error-no-equals = previsto `=` tra { $argument } e { $value }
clap-error-too-many-values = troppi valori per { $argument }; previsti { $expected }, ricevuti { $actual }
clap-error-too-few-values = troppo pochi valori per { $argument }; previsti almeno { $min }, ricevuti { $actual }
clap-error-value-validation = valore { $value } non valido per { $argument }
clap-error-argument-conflict = conflitto tra argomenti che coinvolge { $argument }
clap-error-invalid-utf8 = UTF-8 non valido in { $argument }
clap-error-io = errore di I/O durante la lettura di { $argument }
clap-error-format = formato della riga di comando non valido vicino a { $argument }
