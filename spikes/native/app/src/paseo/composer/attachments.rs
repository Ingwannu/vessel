//! Intake is scoped to the composer that opened the picker or received paste.

use gpui::{Context, PathPromptOptions};
use vessel_app_kit::field::composer_hooks::{KeyAnswer, Pasted};
use vessel_app_link::paseo::composer::{
    Attachment, AttachmentError, MAX_ATTACHMENT_BYTES, MAX_ATTACHMENTS,
};

use super::{Composer, Notice};

impl Composer {
    pub(super) fn pick(&mut self, cx: &mut Context<'_, Self>) {
        if !self.editable() || self.attachments.len() >= MAX_ATTACHMENTS {
            return;
        }
        let selected = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach files".into()),
        });
        self.picking = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = selected.await;
            let _closed = this.update(cx, |composer, cx| {
                composer.picking = false;
                match result {
                    Ok(Ok(Some(paths))) => composer.intake(vec![Pasted::Files(paths)], cx),
                    Ok(Ok(None)) => {}
                    Ok(Err(_)) | Err(_) => {
                        composer.notice =
                            Some(Notice::Problem("The file picker failed.".to_owned()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn paste(&mut self, pasted: Vec<Pasted>, cx: &mut Context<'_, Self>) -> KeyAnswer {
        if pasted.is_empty() {
            return KeyAnswer::Pass;
        }
        self.intake(pasted, cx);
        KeyAnswer::Taken
    }

    pub(super) fn intake(&mut self, pasted: Vec<Pasted>, cx: &mut Context<'_, Self>) {
        if !self.editable() {
            return;
        }
        let count = MAX_ATTACHMENTS.saturating_sub(self.attachments.len());
        let used = self
            .attachments
            .iter()
            .fold(0_usize, |total, file| total.saturating_add(file.size()));
        let remaining = MAX_ATTACHMENT_BYTES.saturating_sub(used);
        self.picking = true;
        self.notice = None;
        cx.notify();
        let loading = self
            .runtime
            .spawn_blocking(move || read(pasted, count, remaining));
        cx.spawn(async move |this, cx| {
            let result = loading.await;
            let _closed = this.update(cx, |composer, cx| {
                composer.picking = false;
                match result {
                    Ok(Ok(files)) => composer.attachments.extend(files),
                    Ok(Err(problem)) => {
                        composer.notice = Some(Notice::Problem(problem.to_string()));
                    }
                    Err(_) => {
                        composer.notice =
                            Some(Notice::Problem("Reading attachments stopped.".to_owned()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn remove(&mut self, index: usize, cx: &mut Context<'_, Self>) {
        if self.editable() && index < self.attachments.len() {
            drop(self.attachments.remove(index));
            self.notice = None;
            cx.notify();
        }
    }
}

fn read(
    pasted: Vec<Pasted>,
    capacity: usize,
    mut remaining: usize,
) -> Result<Vec<Attachment>, AttachmentError> {
    let mut files = Vec::new();
    for entry in pasted {
        match entry {
            Pasted::Image { mime, bytes } => {
                room(files.len(), 1, capacity)?;
                let file = Attachment::image(mime, bytes, remaining)?;
                remaining = remaining.saturating_sub(file.size());
                files.push(file);
            }
            Pasted::Files(paths) => {
                room(files.len(), paths.len(), capacity)?;
                for path in paths {
                    let file = Attachment::read(&path, remaining)?;
                    remaining = remaining.saturating_sub(file.size());
                    files.push(file);
                }
            }
        }
    }
    Ok(files)
}

fn room(used: usize, additional: usize, capacity: usize) -> Result<(), AttachmentError> {
    if additional > capacity.saturating_sub(used) {
        return Err(AttachmentError::TooMany);
    }
    Ok(())
}
