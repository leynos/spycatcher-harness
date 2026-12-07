harness-error-invalid-config = érvénytelen konfiguráció: { $message }
harness-error-cassette-not-found = a kazetta nem található: { $cassette_name }
harness-error-request-mismatch = kéréseltérés a(z) { $interaction_id } azonosítójú interakciónál: várt { $expected_hash }, észlelt { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = érvénytelen kazetta: { $message }
harness-error-unsupported-cassette-format-version = nem támogatott kazettaformátum-verzió: { $found }; a támogatott verzió: { $supported }
harness-error-upstream-request-failed = az upstream kérés sikertelen: { $source }
harness-error-mode-not-yet-implemented = az üzemmód még nincs megvalósítva: { $mode }
harness-error-io = I/O-hiba: { $source }

cli-about = Determinisztikus rögzítő-visszajátszó tesztkeret LLM API-k teszteléséhez
cli-long_about =
    Determinisztikus rögzítő-visszajátszó tesztkeret LLM API-k teszteléséhez.
    A(z) { $binary } az upstream LLM API forgalmát kazettákba rögzíti,
    a kazetták válaszait megismételhető tesztekhez visszajátssza, és ellenőrzi
    a kazetták integritását, mielőtt automatizálásban használnák őket.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    A konfiguráció elsőbbségi sorrendje: CLI > env > beállításfájlok > alapértelmezések.
    Az alparancsok alapértelmezései a `cmds` névtérből fésülődnek össze.
    Példa:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Környezeti változók előtagja: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    A beágyazott kulcsok dupla aláhúzásjelet használnak, például:
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = A kérések továbbítása proxyként az upstream felé és az interakciók rögzítése.
cli-replay-about = Az interakciók visszajátszása egy kazettából.
cli-verify-about = A kazetta és a konfiguráció integritásának ellenőrzése.

clap-error-missing-argument = hiányzó kötelező argumentum: { $argument }
clap-error-unknown-argument = ismeretlen argumentum: { $argument }
clap-error-invalid-value = érvénytelen { $value } érték ehhez: { $argument }; érvényes értékek: { $valid_values }
clap-error-invalid-subcommand = érvénytelen alparancs: { $subcommand }; érvényes alparancsok: { $valid_subcommands }
clap-error-missing-subcommand = hiányzó kötelező alparancs; érvényes alparancsok: { $valid_subcommands }
clap-error-no-equals = `=` jelnek kell állnia a(z) { $argument } és a(z) { $value } között
clap-error-too-many-values = túl sok érték ehhez: { $argument }; várt { $expected }, kapott { $actual }
clap-error-too-few-values = túl kevés érték ehhez: { $argument }; várt legalább { $min }, kapott { $actual }
clap-error-value-validation = érvénytelen { $value } érték ehhez: { $argument }
clap-error-argument-conflict = argumentumütközés, érintett argumentum: { $argument }
clap-error-invalid-utf8 = érvénytelen UTF-8 ebben: { $argument }
clap-error-io = I/O-hiba a(z) { $argument } olvasása közben
clap-error-format = érvénytelen parancssori formátum a(z) { $argument } közelében
