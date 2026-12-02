use vessel_app_kit::ui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Window, div,
};
use vessel_app_kit::{
    ButtonKind, ButtonState, DialogContent, DialogSize, Tokens, button_with_kind, dialog,
    outline_button, settings,
};
use vessel_app_link::preference_store::Problem;

use super::{Phase, Shell};

pub(in crate::areas::settings) fn actions(
    shell: &Shell,
    tokens: &Tokens,
    compact: bool,
    cx: &mut Context<'_, Shell>,
) -> [AnyElement; 2] {
    let words = shell.words.general();
    let state = &shell.areas.settings.store;
    let idle = state.phase == Phase::Idle;
    let can_import = idle && shell.available_app_settings();
    let import = outline_button(
        "settings-import-previous",
        words.import_previous_settings(),
        can_import,
        tokens,
    )
    .debug_selector(|| "settings-import-previous".to_owned())
    .on_click(cx.listener(|shell, _, _, cx| shell.choose_settings_import(cx)));
    let restore = outline_button(
        "settings-restore-defaults",
        words.restore_defaults(),
        idle,
        tokens,
    )
    .debug_selector(|| "settings-restore-defaults".to_owned())
    .on_click(cx.listener(|shell, _, window, cx| shell.ask_restore_defaults(window, cx)));
    let status = match state.status {
        Some(Ok(())) => Some(words.app_settings_saved()),
        Some(Err(problem)) => Some(problem_words(shell, problem)),
        None if matches!(state.phase, Phase::Saving(_)) => Some(words.app_settings_saving()),
        None => None,
    };
    [
        settings::row_at(
            words.previous_settings_file(),
            Some(words.import_previous_hint().into()),
            None,
            Some(import.into_any_element()),
            false,
            compact,
            tokens,
        )
        .into_any_element(),
        settings::row_at(
            words.app_settings_defaults(),
            status.map(Into::into),
            None,
            Some(restore.into_any_element()),
            false,
            compact,
            tokens,
        )
        .into_any_element(),
    ]
}

fn problem_words(shell: &Shell, problem: Problem) -> &'static str {
    let words = shell.words.general();
    match problem {
        Problem::Unavailable => words.app_settings_unavailable(),
        Problem::ReadImport => words.app_settings_read_import(),
        Problem::InvalidImport => words.app_settings_invalid_import(),
        Problem::ReadCurrent => words.app_settings_read_current(),
        Problem::Write => words.app_settings_write_failed(),
    }
}

pub(in crate::areas::settings) fn restore_dialog(
    shell: &Shell,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let state = &shell.areas.settings.store;
    if !shell.general_settings_visible() || state.phase != Phase::Confirming {
        return None;
    }
    let words = shell.words.general();
    let cancel = button_with_kind(
        "settings-restore-cancel",
        words.restore_cancel(),
        ButtonKind::Secondary,
        ButtonState::Enabled,
        tokens,
    )
    .debug_selector(|| "settings-restore-cancel".to_owned())
    .on_click(cx.listener(|shell, _, window, cx| shell.close_restore_defaults(window, cx)));
    let confirm = button_with_kind(
        "settings-restore-confirm",
        words.restore_defaults(),
        ButtonKind::Destructive,
        ButtonState::Enabled,
        tokens,
    )
    .debug_selector(|| "settings-restore-confirm".to_owned())
    .on_click(cx.listener(|shell, _, window, cx| shell.confirm_restore_defaults(window, cx)));
    let compact = vessel_app_kit::breakpoint::phone(window);
    Some(dialog(
        &state.dialog,
        DialogContent {
            title: words.restore_defaults().into(),
            body: div()
                .child(words.restore_defaults_hint())
                .into_any_element(),
            footer: vec![cancel.into_any_element(), confirm.into_any_element()],
            size: DialogSize::Normal,
        },
        tokens,
        window,
        compact,
        |shell: &mut Shell, window, cx| shell.close_restore_defaults(window, cx),
        cx,
    ))
}
