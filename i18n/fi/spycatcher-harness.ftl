harness-error-invalid-config = virheelliset asetukset: { $message }
harness-error-cassette-not-found = kasettia ei löytynyt: { $cassette_name }
harness-error-request-mismatch = pyyntö ei täsmää vuorovaikutuksessa { $interaction_id }: odotettu { $expected_hash }, havaittu { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = virheellinen kasetti: { $message }
harness-error-unsupported-cassette-format-version = kasettimuodon versiota { $found } ei tueta; tuettu versio on { $supported }
harness-error-upstream-request-failed = pyyntö ylävirtaan epäonnistui: { $source }
harness-error-mode-not-yet-implemented = toimintatilaa ei ole vielä toteutettu: { $mode }
harness-error-io = siirräntävirhe: { $source }

cli-about = Deterministiset tallentavat ja toistavat testivaljaat LLM API -testaukseen
cli-long_about =
    Deterministiset tallentavat ja toistavat testivaljaat LLM API -testaukseen.
    { $binary } tallentaa ylävirran LLM API -liikenteen kasetteihin, toistaa
    kasettien vastaukset toistettavia testejä varten ja tarkistaa kasettien
    eheyden ennen kuin kasetteja käytetään automaatiossa.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Asetusten etusijajärjestys: CLI > env > asetustiedostot > oletusarvot.
    Alikomentojen oletusarvot yhdistetään nimiavaruudesta `cmds`.
    Esimerkki:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Ympäristömuuttujien etuliite: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    Sisäkkäisissä avaimissa käytetään kahta alaviivaa, esim.
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Välitä pyynnöt ylävirtaan ja tallenna vuorovaikutukset.
cli-replay-about = Toista vuorovaikutukset kasetilta.
cli-verify-about = Tarkista kasetin ja asetusten eheys.

clap-error-missing-argument = pakollinen argumentti puuttuu: { $argument }
clap-error-unknown-argument = tuntematon argumentti: { $argument }
clap-error-invalid-value = virheellinen arvo { $value } argumentille { $argument }; kelvolliset arvot: { $valid_values }
clap-error-invalid-subcommand = virheellinen alikomento { $subcommand }; kelvolliset alikomennot: { $valid_subcommands }
clap-error-missing-subcommand = pakollinen alikomento puuttuu; kelvolliset alikomennot: { $valid_subcommands }
clap-error-no-equals = odotettiin merkkiä `=` argumentin { $argument } ja arvon { $value } väliin
clap-error-too-many-values = liian monta arvoa argumentille { $argument }; odotettiin { $expected }, saatiin { $actual }
clap-error-too-few-values = liian vähän arvoja argumentille { $argument }; odotettiin vähintään { $min }, saatiin { $actual }
clap-error-value-validation = virheellinen arvo { $value } argumentille { $argument }
clap-error-argument-conflict = argumenttiristiriita, joka koskee argumenttia { $argument }
clap-error-invalid-utf8 = virheellinen UTF-8 argumentissa { $argument }
clap-error-io = siirräntävirhe luettaessa argumenttia { $argument }
clap-error-format = virheellinen komentorivin muoto argumentin { $argument } lähellä
