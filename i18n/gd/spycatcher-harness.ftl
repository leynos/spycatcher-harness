harness-error-invalid-config = rèiteachadh mì-dhligheach: { $message }
harness-error-cassette-not-found = cha deach a' chèiseag a lorg: { $cassette_name }
harness-error-request-mismatch = iarrtas nach eil a' maidseadh aig eadar-ghnìomh { $interaction_id }: bha dùil ri { $expected_hash }, chunnacas { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = cèiseag mhì-dhligheach: { $message }
harness-error-unsupported-cassette-format-version = tionndadh fòrmat na cèiseige { $found } gun taic; is e { $supported } an tionndadh ris a bheil taic
harness-error-upstream-request-failed = dh'fhàillig an t-iarrtas upstream: { $source }
harness-error-mode-not-yet-implemented = modh nach deach a chur an gnìomh fhathast: { $mode }
harness-error-io = mearachd ion-chuir/às-chuir: { $source }

cli-about = Acfhainn chinntitheach clàraidh is ath-chluiche airson deuchainneachd API LLM
cli-long_about =
    Acfhainn chinntitheach clàraidh is ath-chluiche airson deuchainneachd API LLM.
    Bidh { $binary } a' clàradh trafaig API LLM upstream ann an cèiseagan, ag
    ath-chluich freagairtean nan cèiseagan airson deuchainnean a ghabhas
    ath-dhèanamh, agus a' dearbhadh iomlanachd nan cèiseagan mus tèid an
    cleachdadh ann am fèin-obrachadh.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Prìomhachas an rèiteachaidh: CLI > env > faidhlichean rèiteachaidh > bun-roghainnean.
    Thèid bun-roghainnean nam fo-àitheantan a cho-aonadh on ainm-spàs `cmds`.
    Eisimpleir:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Ro-leasachan àrainneachd: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Bidh iuchraichean neadaichte a' cleachdadh dà fho-loidhne, m.e.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Obraich mar phrogsaidh dhan t-seirbheis upstream agus clàraich eadar-ghnìomhan.
cli-replay-about = Ath-chluich eadar-ghnìomhan o chèiseig.
cli-verify-about = Dearbh iomlanachd na cèiseige agus an rèiteachaidh.

clap-error-missing-argument = tha argamaid riatanach a dhìth: { $argument }
clap-error-unknown-argument = argamaid neo-aithnichte: { $argument }
clap-error-invalid-value = luach mì-dhligheach { $value } airson { $argument }; luachan dligheach: { $valid_values }
clap-error-invalid-subcommand = fo-àithne mhì-dhligheach { $subcommand }; fo-àitheantan dligheach: { $valid_subcommands }
clap-error-missing-subcommand = tha fo-àithne riatanach a dhìth; fo-àitheantan dligheach: { $valid_subcommands }
clap-error-no-equals = bha dùil ri `=` eadar { $argument } agus { $value }
clap-error-too-many-values = cus luachan airson { $argument }; bha dùil ri { $expected }, fhuaireadh { $actual }
clap-error-too-few-values = ro bheag de luachan airson { $argument }; bha dùil ri { $min } air a' char as lugha, fhuaireadh { $actual }
clap-error-value-validation = luach mì-dhligheach { $value } airson { $argument }
clap-error-argument-conflict = còmhstri argamaidean anns a bheil { $argument } an sàs
clap-error-invalid-utf8 = UTF-8 mì-dhligheach ann an { $argument }
clap-error-io = mearachd ion-chuir/às-chuir fhad 's a bhathar a' leughadh { $argument }
clap-error-format = fòrmat loidhne-àithne mì-dhligheach faisg air { $argument }
