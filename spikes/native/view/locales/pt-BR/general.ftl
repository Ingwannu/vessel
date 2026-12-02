## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = Geral

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = Largura do conteúdo em pixels

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = Largura total

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = Redefinir largura

# Heading over the send preference rows. Short.
general-sending = Envio

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = Atalho de envio

# Label of the default delivery-mode picker. Short.
general-default-send = Envio padrão

# Queue delivery-mode choice. Short.
general-queue = Fila

# Steer delivery-mode choice. Short.
general-steer = Orientar

# Interrupt delivery-mode choice. Short.
general-interrupt = Interromper

# Heading over local preference storage. Short.
general-kept = Armazenamento

# Label of the preference storage row. Short.
general-preferences = Preferências

# Status when preferences last only until this app quits. Short.
general-this-launch = Só até fechar o Vessel

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = Uma mensagem enviada enquanto o agente trabalha fica na fila até o fim do turno. Se houver uma solicitação de permissão pendente, a mensagem interrompe o turno imediatamente.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = Uma mensagem enviada enquanto o agente trabalha entra no turno em andamento quando o agente aceita. Caso contrário, a mensagem interrompe o turno e inicia o próximo.

# Whole hint for interrupt delivery.
general-interrupt-hint = Uma mensagem enviada enquanto o agente trabalha interrompe o turno atual e inicia o próximo.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    O Vessel salva as preferências neste computador e as carrega sempre que é aberto.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = As preferências duram até o Vessel fechar: não há um local onde salvá-las neste computador.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = As preferências duram até o Vessel fechar: não foi possível determinar onde salvá-las.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = As preferências duram até o Vessel fechar: { $path } foi criado por uma versão mais recente do Vessel (versão { NUMBER($version, useGrouping: "false") }) e será mantido como está.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = Não há informações sobre o armazenamento das preferências.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = Caminho do arquivo de preferências

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = As preferências duram até o Vessel fechar: não foi possível ler { $path } ({ $problem ->
        [not-toml] TOML inválido (procure aspas ou colchetes abertos e linhas sem `=`)
        [not-json] JSON inválido
        [unknown-key] o arquivo não aceita uma das chaves
        [duplicate-key] uma chave foi informada duas vezes
        [missing-key] falta uma chave obrigatória
        [wrong-token] `token` deve indicar o arquivo que contém o token, token = { "{" } file = "…" { "}" }, nunca o próprio token
        [wrong-value] um valor está no tipo errado
       *[cannot-open] não foi possível abrir o arquivo (verifique o proprietário e as permissões)
    }). Corrija ou remova o arquivo e reinicie o Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = As preferências duram até o Vessel fechar: não foi possível ler { $path } (o valor de `{ $field }` está no tipo errado). Corrija ou remova o arquivo e reinicie o Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = As preferências duram até o Vessel fechar: não foi possível ler { $path } (linha { NUMBER($line, useGrouping: "false") }, coluna { NUMBER($column, useGrouping: "false") }: { $problem ->
        [not-toml] TOML inválido (procure aspas ou colchetes abertos e linhas sem `=`)
        [not-json] JSON inválido
        [unknown-key] o arquivo não aceita uma das chaves
        [duplicate-key] uma chave foi informada duas vezes
        [missing-key] falta uma chave obrigatória
        [wrong-token] `token` deve indicar o arquivo que contém o token, token = { "{" } file = "…" { "}" }, nunca o próprio token
        [wrong-value] um valor está no tipo errado
       *[cannot-open] não foi possível abrir o arquivo (verifique o proprietário e as permissões)
    }). Corrija ou remova o arquivo e reinicie o Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = As preferências duram até o Vessel fechar: não foi possível ler { $path } (linha { NUMBER($line, useGrouping: "false") }, coluna { NUMBER($column, useGrouping: "false") }: o valor de `{ $field }` está no tipo errado). Corrija ou remova o arquivo e reinicie o Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = Configuração inicial

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = Rever aparência, provedores, projetos e pareamento do celular

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = Mostrar configuração novamente

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = Retomar configuração

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = Pular configuração

# Wizard navigation to the previous step.
general-setup-back = Voltar

# Wizard primary action before the final step.
general-setup-continue = Continuar

# Wizard primary action on the final step, recording completion.
general-setup-finish = Concluir

# Wizard step for choosing the visual theme.
general-setup-appearance = Aparência

# Wizard step for connecting a Vessel host.
general-setup-machine = Máquina anfitriã

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = Emparelhe com uma máquina anfitriã do Vessel para usar seus provedores e projetos.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = Emparelhar uma máquina

# Wizard step for reviewing the selected host's providers.
general-setup-providers = Provedores

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = Veja quais provedores estão disponíveis e como entrar em cada um.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = Abrir configurações de provedores

# Wizard step for managing the selected host's projects.
general-setup-projects = Projetos

# Explanation on the step that links to existing project management.
general-setup-projects-hint = Adicione uma pasta de projeto na máquina anfitriã ou consulte os projetos que já existem.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = Abrir configurações de projetos

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = Orquestração

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = Confira as ferramentas que a máquina anfitriã oferece aos agentes.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = Abrir configurações de agentes

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = Celular

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = Abra Dispositivos para convidar seu celular para esta máquina anfitriã.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = Abrir configurações de dispositivos

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Arquivo de configurações do Paseo

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = Padrões do aplicativo

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = Importar configurações anteriores

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Escolha um arquivo JSON de configurações do Paseo para substituir as preferências neste computador.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = Restaurar padrões

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = Restaurar todas as preferências do aplicativo neste computador? Suas máquinas anfitriãs, seus projetos e suas conversas serão mantidos.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = Cancelar

# One of two app preference operations is still writing.
general-app-settings-saving = Salvando preferências…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = Preferências salvas.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = Não foi possível salvar as preferências agora.

# The chooser or input file could not be opened.
general-app-settings-read-import = Não foi possível ler o arquivo de preferências selecionado.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = Escolha um arquivo JSON de configurações do Paseo válido, com até 512 KiB.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = Não foi possível ler o arquivo de preferências atual. Ele foi mantido intacto.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = Não foi possível gravar as preferências. As configurações anteriores continuam em uso.
