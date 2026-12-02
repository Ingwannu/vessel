//! Workspace draft content is keyed before layout opens; payload ownership stays W6's.
//! Presentation/focus belongs to W12's (`LayoutKey`, `TabId`), never this content map.
#[cfg(test)]
mod send_probe;
mod start;
#[cfg(test)]
mod tests;

use super::{WorkspaceDraftAdmission, create::CreationState};
use crate::{
    areas::layout::registry::{PanelContext, PanelFocus},
    shell::Shell,
};
use gpui::AppContext as _;
use std::collections::BTreeMap;
#[cfg(test)]
use vessel_app_kit::ui::InteractiveElement as _;
use vessel_app_kit::ui::StatefulInteractiveElement as _;
use vessel_app_kit::ui::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, WeakEntity,
    Window, div,
};
use vessel_app_kit::{SendKind, TextField, Tokens, Type, TypeExt as _, send_button};
use vessel_app_view::composer::{
    context::ContextScope,
    drafts::{DraftKey, Drafts},
};
use vessel_app_view::composer_shell::surface::Mode;
use vessel_app_view::connection::ConnectionContext;
use vessel_app_view::creation::{
    DraftDestination, DraftSeed, Flow, Launch, SeedPlace, SeedProblem, Stage,
};
use vessel_app_view::layout::{DraftId, LayoutKey, WorkspaceDraftRef};
use vessel_proto::WorkspaceId;
use vessel_proto::registry::RegistryRevision;

#[derive(Default)]
pub(super) struct WorkspaceDrafts {
    entries: BTreeMap<(LayoutKey, DraftId), WorkspaceDraft>,
    finished: Vec<start::Finished>,
    #[cfg(test)]
    send_probe: send_probe::State,
}

struct WorkspaceDraft {
    destination: DraftDestination,
    launch: Launch,
    composer: TextField,
    // Keeps the one field callback owner alive; the field below shares its engine.
    _editor: Entity<Editor>,
    creation: CreationState,
    attempt: Option<start::Attempt>,
    admission: WorkspaceDraftAdmission,
    error: Option<String>,
}
/// Callback ownership carries this exact draft address through the kit's engine.
struct Editor {
    workspace: LayoutKey,
    draft: DraftId,
    shell: WeakEntity<Shell>,
    field: TextField,
}
impl Editor {
    fn edited(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) {
        let LayoutKey::Workspace { node, workspace } = &self.workspace else {
            return;
        };
        let target = DraftKey::Workspace {
            node: *node,
            workspace: *workspace,
            draft: self.draft,
        };
        let text = self.field.text(cx);
        let _closed = self.shell.update(cx, |shell, cx| {
            shell.composer_keep_workspace_text(target, &text, cx);
        });
    }
    fn submitted(&mut self, text: &str, window: &mut Window, cx: &mut Context<'_, Self>) {
        let _closed = self.shell.update(cx, |shell, cx| {
            shell.submit_workspace_draft(&self.workspace, self.draft, text, window, cx);
        });
    }
}
impl Shell {
    /// Display policy follows this retained launch selection, never a global agent.
    pub(crate) fn workspace_draft_mode(
        &self,
        workspace: &LayoutKey,
        draft: DraftId,
    ) -> Option<Mode> {
        self.areas
            .draft
            .workspace_drafts
            .entries
            .get(&(workspace.clone(), draft))
            .map(|entry| match entry.launch {
                Launch::Chat => Mode::Chat,
                Launch::BlankTerminal | Launch::Profile(_) => Mode::Terminal,
            })
    }
    /// W6 resolves exactly this field; an absent draft is never the global New field.
    pub(crate) fn workspace_draft_field(
        &self,
        workspace: &LayoutKey,
        draft: DraftId,
    ) -> Option<&TextField> {
        self.areas
            .draft
            .workspace_drafts
            .entries
            .get(&(workspace.clone(), draft))
            .map(|entry| &entry.composer)
    }
    /// Scope is exposed only while the original placement is current.
    pub(crate) fn workspace_draft_context_scope(
        &self,
        workspace: &LayoutKey,
        draft: DraftId,
    ) -> Option<ContextScope> {
        self.workspace_draft_admission(workspace, draft)
            .map(|admission| admission.scope)
    }

    /// Read the exact editable chat draft's receipt. The consumer also checks
    /// the selected panel before applying an asynchronous result.
    pub(crate) fn workspace_draft_admission(
        &self,
        workspace: &LayoutKey,
        draft: DraftId,
    ) -> Option<WorkspaceDraftAdmission> {
        let (entry, revision) = self.workspace_draft_current(workspace, draft)?;
        let admission = &entry.admission;
        if entry.launch != Launch::Chat
            || !entry.creation.flow.may_submit()
            || matches!(entry.creation.flow, Flow::Complete { .. })
            || self.composer_attachments_blocked(admission.target)
        {
            return None;
        }
        Some(WorkspaceDraftAdmission {
            revision,
            ..admission.clone()
        })
    }

    /// Rendering can retain an admitted editor while its attachments are busy.
    pub(crate) fn workspace_draft_placement_current(&self, reference: WorkspaceDraftRef) -> bool {
        self.workspace_draft_current(&reference.workspace_key(), reference.draft)
            .is_some()
    }

    fn workspace_draft_current(
        &self,
        workspace: &LayoutKey,
        draft: DraftId,
    ) -> Option<(&WorkspaceDraft, RegistryRevision)> {
        let LayoutKey::Workspace { workspace: id, .. } = workspace else {
            return None;
        };
        let entry = self
            .areas
            .draft
            .workspace_drafts
            .entries
            .get(&(workspace.clone(), draft))?;
        let admission = &entry.admission;
        if self.attachment_context(&entry.destination.machine).as_ref()
            != Some(&admission.connection)
        {
            return None;
        }
        let held = self
            .areas
            .labels
            .active_workspace(&admission.connection, *id)?;
        // The backing remains the draft's original one. Refresh the revision
        // so an old result is refused and the user can try again on this draft.
        (held.root == admission.scope.root && held.revision >= admission.revision)
            .then_some((entry, held.revision))
    }

    /// Receipt observation uses placement admission while Send remains locked.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn workspace_receipt_connection(
        &self,
        source: &vessel_app_link::attachments::receipts::WorkspacePromptSource,
    ) -> Option<ConnectionContext> {
        let target = source.target;
        let (entry, revision) =
            self.workspace_draft_current(&target.workspace_key(), target.draft)?;
        let admission = &entry.admission;
        (entry.launch == Launch::Chat
            && admission.connection.node() == target.node
            && admission.connection.machine().as_str() == source.machine.as_str()
            && admission.scope.root == source.root
            && revision >= source.revision)
            .then(|| admission.connection.clone())
    }
    /// A close cannot invalidate a running creation or an unfinished intake.
    pub(crate) fn can_close_workspace_draft(&self, reference: WorkspaceDraftRef) -> bool {
        !self.composer_attachments_blocked(DraftKey::from(reference))
            && self
                .areas
                .draft
                .workspace_drafts
                .entries
                .get(&(reference.workspace_key(), reference.draft))
                .is_none_or(|entry| entry.creation.flow.may_submit())
    }

    /// Only the keyed layout close calls this after its tab transaction settles.
    pub(crate) fn close_workspace_draft(
        &mut self,
        reference: WorkspaceDraftRef,
        cx: &mut Context<'_, Self>,
    ) {
        drop(
            self.areas
                .draft
                .workspace_drafts
                .entries
                .remove(&(reference.workspace_key(), reference.draft)),
        );
        self.abandon_workspace_composer(DraftKey::from(reference), cx);
    }

    /// Stage selections/editor before `layout_open_target`; a failed open retains it.
    /// History intake is refused until the canonical W6 keyed bridge is adopted.
    pub(crate) fn seed_draft(
        &mut self,
        draft: DraftId,
        seed: DraftSeed,
        original: &ConnectionContext,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Result<(), SeedProblem> {
        let SeedPlace::ExistingWorkspace(workspace) = seed.place else {
            return Err(SeedProblem::TargetMismatch);
        };
        let key = LayoutKey::Workspace {
            node: seed.destination.node,
            workspace,
        };
        let entries = &self.areas.draft.workspace_drafts.entries;
        if entries.contains_key(&(key.clone(), draft)) {
            return Err(SeedProblem::Busy);
        }
        if entries.len() >= Drafts::MAX_DRAFTS {
            return Err(SeedProblem::Context(
                vessel_app_view::composer::context::ContextProblem::Capacity,
            ));
        }
        if seed.history.is_some() {
            return Err(SeedProblem::Context(
                vessel_app_view::composer::context::ContextProblem::Scope,
            ));
        }
        let admission =
            self.admit_workspace_draft(draft, &seed.destination, workspace, original)?;
        let source = admission.target;
        let owner = cx.entity().downgrade();
        let target = key.clone();
        // The kit deliberately takes a function pointer. Put the captured
        // address in its model owner, rather than inferring a global field.
        let editor = cx.new(|cx| {
            let field = TextField::composer(
                "",
                |editor: &mut Editor, text, window, cx| editor.submitted(&text, window, cx),
                window,
                cx,
            );
            field.on_edit(Editor::edited, window, cx);
            field.set_text(seed.text.as_str(), window, cx);
            Editor {
                workspace: target,
                draft,
                shell: owner,
                field,
            }
        });
        let composer = editor.read(cx).field.clone();
        let _previous = self.areas.draft.workspace_drafts.entries.insert(
            (key, draft),
            WorkspaceDraft {
                destination: seed.destination,
                launch: seed.launch,
                composer,
                _editor: editor,
                creation: CreationState::default(),
                attempt: None,
                admission,
                error: None,
            },
        );
        // Programmatic seed writes emit no edit callback. Use the same exact
        // retained field/value check as subsequent typing, after acceptance.
        self.composer_keep_workspace_text(source, seed.text.as_str(), cx);
        cx.notify();
        Ok(())
    }

    fn admit_workspace_draft(
        &self,
        draft: DraftId,
        destination: &DraftDestination,
        workspace: WorkspaceId,
        original: &ConnectionContext,
    ) -> Result<WorkspaceDraftAdmission, SeedProblem> {
        if original.node() != destination.node
            || self.attachment_context(&destination.machine).as_ref() != Some(original)
        {
            return Err(SeedProblem::DestinationChanged);
        }
        let held = self
            .areas
            .labels
            .active_workspace(original, workspace)
            .ok_or(SeedProblem::PlacementGone)?;
        Ok(WorkspaceDraftAdmission {
            target: DraftKey::Workspace {
                node: original.node(),
                workspace,
                draft,
            },
            connection: original.clone(),
            revision: held.revision,
            scope: ContextScope {
                machine: destination.machine.clone(),
                root: held.root,
            },
        })
    }
}

pub(crate) fn render_panel(
    shell: &Shell,
    panel: &PanelContext<'_>,
    tokens: &Tokens,
    window: &mut Window,
    cx: &mut Context<'_, Shell>,
) -> AnyElement {
    let Some(reference) = shell.admitted_draft_panel(panel.workspace, panel.target) else {
        return unavailable(shell);
    };
    let workspace = reference.workspace_key();
    let draft = reference.draft;
    let Some(entry) = shell
        .areas
        .draft
        .workspace_drafts
        .entries
        .get(&(workspace.clone(), draft))
    else {
        return unavailable(shell);
    };
    let field = &entry.composer;
    let source = DraftKey::from(reference);
    let editable = panel.focus == PanelFocus::Focused
        && entry.creation.flow.may_submit()
        && !shell.composer_attachments_blocked(source);
    field.set_editability(
        if editable {
            vessel_app_kit::Editability::Editable
        } else {
            vessel_app_kit::Editability::ReadOnly
        },
        cx,
    );
    let Some(mode) = shell.workspace_draft_mode(&workspace, draft) else {
        return unavailable(shell);
    };
    let send = (mode == Mode::Chat).then(|| {
        let enabled = editable
            && !matches!(entry.creation.flow, Flow::Complete { .. })
            && (!field.text(cx).trim().is_empty()
                || shell.composer_has_files(source)
                || shell.composer_has_context(source));
        let button = send_button(
            "workspace-draft-send",
            SendKind::Send,
            enabled,
            super::compact(window),
            tokens,
        )
        .on_click(cx.listener(move |shell, _event, window, cx| {
            #[cfg(test)]
            send_probe::activated(shell);
            if let Some(field) = shell.workspace_draft_field(&workspace, draft) {
                let text = field.text(cx);
                shell.submit_workspace_draft(&workspace, draft, &text, window, cx);
            }
        }));
        #[cfg(test)]
        let button = send_probe::observe(button, cx);
        button
    });
    let editor = match mode {
        Mode::Chat => {
            let Some(card) =
                crate::areas::composer::workspace_card(shell, source, editable, tokens, window, cx)
            else {
                return unavailable(shell);
            };
            // Keep the action in the editor card's content mask, away from
            // the pane edge where the independently painted control lost hits.
            card.child(div().flex().justify_end().children(send))
                .into_any_element()
        }
        // Terminal input uses this retained field without agent affordances.
        Mode::Terminal => {
            match crate::areas::composer::workspace_text(shell, source, tokens, window, cx) {
                Some(element) => element,
                None => return unavailable(shell),
            }
        }
    };
    let panel = div()
        .size_full()
        .flex()
        .flex_col()
        .type_(Type::Body)
        .child(entry.destination.machine.as_str().to_owned())
        .child(
            match &entry.launch {
                Launch::Chat => shell.words.creation().launch_chat(),
                Launch::BlankTerminal => shell.words.creation().launch_shell(),
                Launch::Profile(_) => shell.words.creation().unsupported(),
            }
            .to_owned(),
        )
        .child(editor)
        .children(draft_status(shell, entry));
    #[cfg(test)]
    let panel = panel.debug_selector(|| "workspace-draft-panel".to_owned());
    panel.into_any_element()
}
fn draft_status(shell: &Shell, entry: &WorkspaceDraft) -> Option<AnyElement> {
    let text = match entry.creation.flow {
        Flow::Creating { stage, .. } => {
            let words = shell.words.creation();
            match stage {
                Stage::Workspace => words.preparing_workspace(),
                Stage::Resource => words.creating_resource(),
                Stage::InitialInput => words.sending_first_message(),
            }
            .to_owned()
        }
        Flow::Editing | Flow::Complete { .. } | Flow::Failed { .. } => entry.error.clone()?,
    };
    Some(div().child(text).into_any_element())
}

fn unavailable(shell: &Shell) -> AnyElement {
    div()
        .child(shell.words.layout().panel_unavailable().to_owned())
        .into_any_element()
}
