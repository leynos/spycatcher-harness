harness-error-invalid-config = configuração inválida: { $message }
harness-error-cassette-not-found = cassete não encontrado: { $cassette_name }
harness-error-request-mismatch = divergência de requisição na interação { $interaction_id }: esperado { $expected_hash }, observado { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = cassete inválido: { $message }
harness-error-unsupported-cassette-format-version = versão { $found } do formato do cassete não suportada; a versão suportada é { $supported }
harness-error-upstream-request-failed = falha na requisição ao upstream: { $source }
harness-error-mode-not-yet-implemented = modo ainda não implementado: { $mode }
harness-error-io = falha de E/S: { $source }

cli-about = Harness determinístico de gravação e reprodução para testes de API de LLM
cli-long_about =
    Harness determinístico de gravação e reprodução para testes de API de LLM.
    { $binary } grava em cassetes o tráfego de API de LLM do upstream, reproduz
    as respostas dos cassetes para testes repetíveis e verifica a integridade
    dos cassetes antes que eles sejam usados em automação.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    Precedência de configuração: CLI > env > arquivos de configuração > valores padrão.
    Os valores padrão dos subcomandos são mesclados a partir do namespace `cmds`.
    Exemplo:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    Prefixo das variáveis de ambiente: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    As chaves aninhadas usam dois sublinhados, por exemplo
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = Encaminhar requisições ao upstream e gravar interações.
cli-replay-about = Reproduzir interações de um cassete.
cli-verify-about = Verificar a integridade do cassete e da configuração.

clap-error-missing-argument = falta um argumento obrigatório: { $argument }
clap-error-unknown-argument = argumento desconhecido: { $argument }
clap-error-invalid-value = valor inválido { $value } para { $argument }; valores válidos: { $valid_values }
clap-error-invalid-subcommand = subcomando inválido { $subcommand }; subcomandos válidos: { $valid_subcommands }
clap-error-missing-subcommand = falta um subcomando obrigatório; subcomandos válidos: { $valid_subcommands }
clap-error-no-equals = esperava-se `=` entre { $argument } e { $value }
clap-error-too-many-values = muitos valores para { $argument }; esperado { $expected }, recebido { $actual }
clap-error-too-few-values = poucos valores para { $argument }; esperado no mínimo { $min }, recebido { $actual }
clap-error-value-validation = valor inválido { $value } para { $argument }
clap-error-argument-conflict = conflito de argumentos envolvendo { $argument }
clap-error-invalid-utf8 = UTF-8 inválido em { $argument }
clap-error-io = falha de E/S ao ler { $argument }
clap-error-format = formato de linha de comando inválido próximo a { $argument }
