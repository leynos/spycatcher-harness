harness-error-invalid-config = ffurfweddiad annilys: { $message }
harness-error-cassette-not-found = ni chanfuwyd y casét: { $cassette_name }
harness-error-request-mismatch = diffyg cyfatebiaeth cais yn rhyngweithiad { $interaction_id }: disgwyliwyd { $expected_hash }, cafwyd { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = casét annilys: { $message }
harness-error-unsupported-cassette-format-version = fersiwn fformat casét { $found } nas cefnogir; y fersiwn a gefnogir yw { $supported }
harness-error-upstream-request-failed = methodd y cais upstream: { $source }
harness-error-mode-not-yet-implemented = modd heb ei weithredu eto: { $mode }
harness-error-io = gwall mewnbwn/allbwn: { $source }

cli-about = Harnais recordio ac ailchwarae penderfyniadol ar gyfer profi API LLM
cli-long_about =
    Harnais recordio ac ailchwarae penderfyniadol ar gyfer profi API LLM.
    Mae { $binary } yn recordio traffig API LLM upstream i gasetiau, yn ailchwarae
    ymatebion o'r casetiau ar gyfer profion ailadroddadwy, ac yn gwirio cyfanrwydd
    y casetiau cyn eu defnyddio mewn awtomeiddio.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Blaenoriaeth ffurfweddu: CLI > env > ffeiliau ffurfweddu > rhagosodiadau.
    Mae rhagosodiadau'r is-orchmynion yn cael eu cyfuno o'r gofod enwau `cmds`.
    Enghraifft:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Rhagddodiad newidynnau amgylchedd: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Mae allweddi nythog yn defnyddio tanlinellau dwbl, e.e.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Anfon ceisiadau ymlaen i'r upstream drwy ddirprwy a recordio rhyngweithiadau.
cli-replay-about = Ailchwarae rhyngweithiadau o gasét.
cli-verify-about = Gwirio cyfanrwydd y casét a'r ffurfweddiad.

clap-error-missing-argument = ymresymiad gofynnol ar goll: { $argument }
clap-error-unknown-argument = ymresymiad anhysbys: { $argument }
clap-error-invalid-value = gwerth annilys { $value } ar gyfer { $argument }; gwerthoedd dilys: { $valid_values }
clap-error-invalid-subcommand = is-orchymyn annilys { $subcommand }; is-orchmynion dilys: { $valid_subcommands }
clap-error-missing-subcommand = is-orchymyn gofynnol ar goll; is-orchmynion dilys: { $valid_subcommands }
clap-error-no-equals = disgwyliwyd `=` rhwng { $argument } a { $value }
clap-error-too-many-values = gormod o werthoedd ar gyfer { $argument }; disgwyliwyd { $expected }, cafwyd { $actual }
clap-error-too-few-values = rhy ychydig o werthoedd ar gyfer { $argument }; disgwyliwyd o leiaf { $min }, cafwyd { $actual }
clap-error-value-validation = gwerth annilys { $value } ar gyfer { $argument }
clap-error-argument-conflict = gwrthdaro ymresymiadau yn ymwneud â { $argument }
clap-error-invalid-utf8 = UTF-8 annilys yn { $argument }
clap-error-io = gwall mewnbwn/allbwn wrth ddarllen { $argument }
clap-error-format = fformat llinell orchymyn annilys ger { $argument }
