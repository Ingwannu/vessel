## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = 일반

general-content-width-field = 대화 영역 너비(픽셀)
general-content-width-full = 전체 너비
general-content-width-reset = 기본 너비로 복원

# Heading over the send preference rows. Short.
general-sending = 전송

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = 전송 단축키

# Label of the default delivery-mode picker. Short.
general-default-send = 기본 전송

# Queue delivery-mode choice. Short.
general-queue = 대기열

# Steer delivery-mode choice. Short.
general-steer = 지시

# Interrupt delivery-mode choice. Short.
general-interrupt = 중단

# Heading over local preference storage. Short.
general-kept = 보관

# Label of the preference storage row. Short.
general-preferences = 환경설정

# Status when preferences last only until this app quits. Short.
general-this-launch = 이번 실행에만

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = 에이전트가 일하는 동안 보낸 메시지는 기다렸다가, 차례가 끝나면 갑니다. 권한 요청이 기다리는 동안에는 지금 차례를 멈추고 갑니다.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = 에이전트가 일하는 동안 보낸 메시지는, 에이전트가 받을 수 있으면 지금 차례에 합류하고 아니면 지금 차례를 멈추고 다음 차례를 시작합니다.

# Whole hint for interrupt delivery.
general-interrupt-hint = 에이전트가 일하는 동안 보낸 메시지는 지금 차례를 멈추고 다음 차례를 시작합니다.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Vessel이 이 컴퓨터에 보관하므로, 실행할 때마다 그대로 열립니다.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = Vessel을 끝낼 때까지만 보관합니다: 이 컴퓨터에 보관할 곳이 없습니다.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = Vessel을 끝낼 때까지만 보관합니다: 환경설정 위치를 정할 수 없습니다.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = Vessel을 끝낼 때까지만 보관합니다: { $path }{ PARTICLE($path, "topic") } 더 새 Vessel(버전 { NUMBER($version, useGrouping: "false") })이 썼습니다. 그대로 둡니다.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = 환경설정 보관 정보를 표시할 수 없습니다.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = 환경설정 경로

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = Vessel을 끝낼 때까지만 보관합니다: 다음 파일을 읽지 못했습니다: { $path } ({ $problem ->
        [not-toml] TOML 형식이 아닙니다(닫히지 않은 따옴표나 괄호, `=`가 없는 줄을 확인하세요)
        [not-json] JSON 형식이 아닙니다
        [unknown-key] 이 파일에서 쓰지 않는 키가 있습니다
        [duplicate-key] 같은 키가 두 번 있습니다
        [missing-key] 꼭 있어야 하는 키가 없습니다
        [wrong-token] `token`에는 토큰 자체가 아니라 토큰이 든 파일을 적습니다: token = { "{" } file = "…" { "}" }
        [wrong-value] 값의 종류가 맞지 않습니다
       *[cannot-open] 파일을 열 수 없습니다(소유자와 권한을 확인하세요)
    }). 고치거나 지운 뒤 Vessel을 다시 시작하세요.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = Vessel을 끝낼 때까지만 보관합니다: 다음 파일을 읽지 못했습니다: { $path } (`{ $field }` 값의 종류가 맞지 않습니다). 고치거나 지운 뒤 Vessel을 다시 시작하세요.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = Vessel을 끝낼 때까지만 보관합니다: 다음 파일을 읽지 못했습니다: { $path } ({ NUMBER($line, useGrouping: "false") }번째 줄 { NUMBER($column, useGrouping: "false") }번째 칸: { $problem ->
        [not-toml] TOML 형식이 아닙니다(닫히지 않은 따옴표나 괄호, `=`가 없는 줄을 확인하세요)
        [not-json] JSON 형식이 아닙니다
        [unknown-key] 이 파일에서 쓰지 않는 키가 있습니다
        [duplicate-key] 같은 키가 두 번 있습니다
        [missing-key] 꼭 있어야 하는 키가 없습니다
        [wrong-token] `token`에는 토큰 자체가 아니라 토큰이 든 파일을 적습니다: token = { "{" } file = "…" { "}" }
        [wrong-value] 값의 종류가 맞지 않습니다
       *[cannot-open] 파일을 열 수 없습니다(소유자와 권한을 확인하세요)
    }). 고치거나 지운 뒤 Vessel을 다시 시작하세요.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = Vessel을 끝낼 때까지만 보관합니다: 다음 파일을 읽지 못했습니다: { $path } ({ NUMBER($line, useGrouping: "false") }번째 줄 { NUMBER($column, useGrouping: "false") }번째 칸: `{ $field }` 값의 종류가 맞지 않습니다). 고치거나 지운 뒤 Vessel을 다시 시작하세요.

general-setup-title = 처음 설정
general-setup-hint = 화면 모양, 제공자, 프로젝트, 휴대폰 연결을 다시 안내합니다.
general-setup-reopen = 설정 안내 다시 보기
general-setup-resume = 설정 안내 계속하기
general-setup-skip = 설정 건너뛰기
general-setup-back = 뒤로
general-setup-continue = 계속
general-setup-finish = 완료
general-setup-appearance = 화면 모양
general-setup-machine = 호스트
general-setup-machine-hint = Vessel 호스트를 연결하면 해당 호스트의 제공자와 프로젝트를 사용할 수 있습니다.
general-setup-machine-action = 호스트 연결
general-setup-providers = 제공자
general-setup-providers-hint = 사용 가능한 제공자를 확인하고 로그인 방법을 살펴보세요.
general-setup-providers-action = 제공자 설정 열기
general-setup-projects = 프로젝트
general-setup-projects-hint = 호스트에 프로젝트 폴더를 추가하거나 기존 프로젝트를 확인하세요.
general-setup-projects-action = 프로젝트 설정 열기
general-setup-tools = 오케스트레이션
general-setup-tools-hint = 호스트에서 에이전트에 제공하는 도구를 확인하세요.
general-setup-tools-action = 에이전트 설정 열기
general-setup-phone = 휴대폰
general-setup-phone-hint = 기기 설정에서 이 호스트에 휴대폰을 연결할 수 있습니다.
general-setup-phone-action = 기기 설정 열기

general-previous-settings-file = Paseo 환경설정 파일
general-app-settings-defaults = 앱 기본값
general-import-previous-settings = 이전 환경설정 가져오기
general-import-previous-hint = 이 컴퓨터의 환경설정을 바꾸려면 Paseo 환경설정 JSON 파일을 선택하세요.
general-restore-defaults = 기본값 복원
general-restore-defaults-hint = 이 컴퓨터의 모든 앱 환경설정을 기본값으로 복원할까요? 호스트, 프로젝트, 대화는 유지됩니다.
general-restore-cancel = 취소
general-app-settings-saving = 환경설정 저장 중…
general-app-settings-saved = 환경설정을 저장했습니다.
general-app-settings-unavailable = 지금은 환경설정을 저장할 수 없습니다.
general-app-settings-read-import = 선택한 환경설정 파일을 읽을 수 없습니다.
general-app-settings-invalid-import = 512 KiB 이하의 올바른 Paseo 환경설정 JSON 파일을 선택하세요.
general-app-settings-read-current = 현재 환경설정 파일을 읽을 수 없어 그대로 두었습니다.
general-app-settings-write-failed = 환경설정을 저장할 수 없어 기존 설정을 계속 사용합니다.
