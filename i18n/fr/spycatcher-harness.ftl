harness-error-invalid-config = configuration non valide : { $message }
harness-error-cassette-not-found = cassette introuvable : { $cassette_name }
harness-error-request-mismatch = requête non concordante à l'interaction { $interaction_id } : attendu { $expected_hash }, observé { $observed_hash } ; { $diff_summary }
harness-error-invalid-cassette = cassette non valide : { $message }
harness-error-unsupported-cassette-format-version = version du format de cassette { $found } non prise en charge ; la version prise en charge est { $supported }
harness-error-upstream-request-failed = échec de la requête en amont : { $source }
harness-error-mode-not-yet-implemented = mode pas encore implémenté : { $mode }
harness-error-io = erreur d'E/S : { $source }

cli-about = Harnais déterministe d'enregistrement et de rejeu pour les tests d'API LLM
cli-long_about =
    Harnais déterministe d'enregistrement et de rejeu pour les tests d'API LLM.
    { $binary } enregistre le trafic des API LLM en amont dans des cassettes,
    rejoue les réponses des cassettes pour des tests reproductibles et vérifie
    l'intégrité des cassettes avant leur utilisation dans l'automatisation.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Priorité de configuration : CLI > env > fichiers de configuration > valeurs par défaut.
    Les valeurs par défaut des sous-commandes sont fusionnées depuis l'espace de noms `cmds`.
    Exemple :
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Préfixe d'environnement : SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Les clés imbriquées utilisent deux tirets bas, par exemple
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Relayer les requêtes vers l'amont et enregistrer les interactions.
cli-replay-about = Rejouer les interactions d'une cassette.
cli-verify-about = Vérifier l'intégrité de la cassette et de la configuration.

clap-error-missing-argument = argument requis manquant : { $argument }
clap-error-unknown-argument = argument inconnu : { $argument }
clap-error-invalid-value = valeur { $value } non valide pour { $argument } ; valeurs valides : { $valid_values }
clap-error-invalid-subcommand = sous-commande { $subcommand } non valide ; sous-commandes valides : { $valid_subcommands }
clap-error-missing-subcommand = sous-commande requise manquante ; sous-commandes valides : { $valid_subcommands }
clap-error-no-equals = `=` attendu entre { $argument } et { $value }
clap-error-too-many-values = trop de valeurs pour { $argument } ; attendu { $expected }, reçu { $actual }
clap-error-too-few-values = trop peu de valeurs pour { $argument } ; attendu au moins { $min }, reçu { $actual }
clap-error-value-validation = valeur { $value } non valide pour { $argument }
clap-error-argument-conflict = conflit d'arguments impliquant { $argument }
clap-error-invalid-utf8 = UTF-8 non valide dans { $argument }
clap-error-io = erreur d'E/S lors de la lecture de { $argument }
clap-error-format = format de ligne de commande non valide près de { $argument }
