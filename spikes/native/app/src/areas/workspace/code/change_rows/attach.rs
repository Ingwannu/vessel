//! A Changes header can contribute a path while its comparison still owns it.

use super::super::shown_source::ShownChangesContext;
use crate::shell::Shell;
use vessel_app_kit::assets::Glyph;
use vessel_app_kit::ui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement as _,
    StatefulInteractiveElement as _, Window,
};
use vessel_app_kit::{
    ButtonContent, ButtonIcon, ButtonKind, ButtonState, ControlSizing, Tokens, button_with_content,
};
use vessel_app_view::composer::context::{
    ContextAttachment, ContextScope, Selection, WorkspaceFile,
};
use vessel_app_view::composer::drafts::DraftKey;
use vessel_app_view::composer_shell::surface::{Access, Mode};
use vessel_app_view::machine_book::Name;
use vessel_app_view::workspace::file_scope::FileScope;
use vessel_proto::workspace::{ChangeStatus, DiffScope, FileChange};

struct Intent {
    shown: ShownChangesContext,
    target: DraftKey,
    file: WorkspaceFile,
}

impl Intent {
    fn capture(shell: &Shell, change: &FileChange, cx: &App) -> Option<Self> {
        let shown = shell.shown_changes_context()?;
        // The pointer describes a file at the live root. A historical or
        // removed path can refer to different bytes or no file at all.
        if matches!(shown.comparison, DiffScope::Commit { .. })
            || matches!(change.status, ChangeStatus::Deleted | ChangeStatus::Unknown)
        {
            return None;
        }
        let target = DraftKey::Session {
            session: shown.root.session,
        };
        let file = WorkspaceFile {
            scope: attachment_scope(&shown.scope)?,
            path: change.path.clone(),
            selection: Selection::Whole,
        };
        let intent = Self {
            shown,
            target,
            file,
        };
        intent.admitted(shell, cx).then_some(intent)
    }

    fn admitted(&self, shell: &Shell, cx: &App) -> bool {
        shell.composer_current_target() == Some(self.target)
            && shell.attachment_context(&self.file.scope.machine).as_ref()
                == Some(self.shown.scope.connection())
            && shell
                .composer_surface(self.target, cx)
                .is_some_and(|surface| {
                    surface.mode() == Mode::Chat && surface.access() == Access::Editable
                })
            && shell.composer_context_scope(self.target).as_ref() == Some(&self.file.scope)
    }

    fn apply(&self, shell: &mut Shell, window: &mut Window, cx: &mut Context<'_, Shell>) {
        // A retained row belongs to the original comparison even when the
        // replacement contains a row with the same path and status.
        if !shell.shown_changes_is_current(&self.shown) || !self.admitted(shell, cx) {
            return;
        }
        let file = ContextAttachment::WorkspaceFile(self.file.clone());
        match shell.composer_attach_context(self.target, &self.file.scope, file, window, cx) {
            Ok(()) => shell.code_handed_to_composer(window),
            Err(problem) => shell.composer_context_refused(problem, cx),
        }
    }
}

fn attachment_scope(source: &FileScope) -> Option<ContextScope> {
    Some(ContextScope {
        machine: Name::parse(source.connection().machine().as_str()).ok()?,
        root: source.root(),
    })
}

pub(super) fn button(
    shell: &Shell,
    index: usize,
    change: &FileChange,
    tokens: &Tokens,
    cx: &mut Context<'_, Shell>,
) -> Option<AnyElement> {
    let intent = Intent::capture(shell, change, cx)?;
    Some(
        button_with_content(
            ("changes-add-to-chat", index),
            ButtonContent::Icon(ButtonIcon::new(Glyph::MessagePlus)),
            ButtonKind::Ghost,
            ButtonState::Enabled,
            ControlSizing::Pointer,
            tokens,
        )
        .aria_label(shell.words().labels().add_to_chat)
        .debug_selector(move || format!("changes-add-to-chat-{index}"))
        .on_click(cx.listener(move |shell, _event, window, cx| {
            cx.stop_propagation();
            intent.apply(shell, window, cx);
        }))
        .into_any_element(),
    )
}

#[cfg(test)]
mod tests;
