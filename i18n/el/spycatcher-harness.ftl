harness-error-invalid-config = μη έγκυρες ρυθμίσεις: { $message }
harness-error-cassette-not-found = η κασέτα δεν βρέθηκε: { $cassette_name }
harness-error-request-mismatch = ασυμφωνία αιτήματος στην αλληλεπίδραση { $interaction_id }: αναμενόταν { $expected_hash }, παρατηρήθηκε { $observed_hash }· { $diff_summary }
harness-error-invalid-cassette = μη έγκυρη κασέτα: { $message }
harness-error-unsupported-cassette-format-version = μη υποστηριζόμενη έκδοση μορφής κασέτας { $found }· υποστηρίζεται η έκδοση { $supported }
harness-error-upstream-request-failed = το αίτημα προς το upstream απέτυχε: { $source }
harness-error-mode-not-yet-implemented = η λειτουργία δεν έχει υλοποιηθεί ακόμη: { $mode }
harness-error-io = αποτυχία εισόδου/εξόδου: { $source }

cli-about = Ντετερμινιστικό πλαίσιο δοκιμών με καταγραφή/αναπαραγωγή για API LLM
cli-long_about =
    Ντετερμινιστικό πλαίσιο δοκιμών με καταγραφή/αναπαραγωγή για API LLM.
    Το { $binary } καταγράφει σε κασέτες την κίνηση του upstream API LLM,
    αναπαράγει τις αποκρίσεις των κασετών για επαναλήψιμες δοκιμές και επαληθεύει
    την ακεραιότητα των κασετών προτού αυτές χρησιμοποιηθούν σε αυτοματισμούς.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Προτεραιότητα ρυθμίσεων: CLI > env > αρχεία ρυθμίσεων > προεπιλογές.
    Οι προεπιλογές των υποεντολών συγχωνεύονται από τον χώρο ονομάτων `cmds`.
    Παράδειγμα:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Πρόθεμα μεταβλητών περιβάλλοντος: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Τα ένθετα κλειδιά χρησιμοποιούν διπλή κάτω παύλα, π.χ.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Διαμεσολάβηση προς το upstream και καταγραφή αλληλεπιδράσεων.
cli-replay-about = Αναπαραγωγή αλληλεπιδράσεων από κασέτα.
cli-verify-about = Επαλήθευση της ακεραιότητας κασέτας και ρυθμίσεων.

clap-error-missing-argument = λείπει υποχρεωτικό όρισμα: { $argument }
clap-error-unknown-argument = άγνωστο όρισμα: { $argument }
clap-error-invalid-value = μη έγκυρη τιμή { $value } για το { $argument }· έγκυρες τιμές: { $valid_values }
clap-error-invalid-subcommand = μη έγκυρη υποεντολή { $subcommand }· έγκυρες υποεντολές: { $valid_subcommands }
clap-error-missing-subcommand = λείπει υποχρεωτική υποεντολή· έγκυρες υποεντολές: { $valid_subcommands }
clap-error-no-equals = αναμενόταν `=` μεταξύ { $argument } και { $value }
clap-error-too-many-values = πάρα πολλές τιμές για το { $argument }· αναμένονταν { $expected }, δόθηκαν { $actual }
clap-error-too-few-values = πολύ λίγες τιμές για το { $argument }· αναμένονταν τουλάχιστον { $min }, δόθηκαν { $actual }
clap-error-value-validation = μη έγκυρη τιμή { $value } για το { $argument }
clap-error-argument-conflict = διένεξη ορισμάτων που αφορά το { $argument }
clap-error-invalid-utf8 = μη έγκυρο UTF-8 στο { $argument }
clap-error-io = αποτυχία εισόδου/εξόδου κατά την ανάγνωση του { $argument }
clap-error-format = μη έγκυρη μορφή γραμμής εντολών κοντά στο { $argument }
