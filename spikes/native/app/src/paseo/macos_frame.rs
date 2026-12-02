//! One-shot scene and frame observations for the installed macOS diagnostic.

use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};

use gpui::{Div, Pixels, Window};

static ENABLED: OnceLock<bool> = OnceLock::new();
static OBSERVED: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy)]
enum Stage {
    WindowRootReady,
    WindowOpened,
    WindowFrameCallback,
    ProjectListApplied,
    ProjectRowBuilt,
    ProjectRowPrepainted,
    ProjectFrameCallback,
}

impl Stage {
    const fn marker(self) -> (u8, &'static str) {
        match self {
            Self::WindowRootReady => (0b000_0001, "window_root_ready"),
            Self::WindowOpened => (0b000_0010, "window_opened"),
            Self::WindowFrameCallback => (0b000_0100, "window_frame_callback"),
            Self::ProjectListApplied => (0b000_1000, "project_list_applied"),
            Self::ProjectRowBuilt => (0b001_0000, "project_row_built"),
            Self::ProjectRowPrepainted => (0b010_0000, "project_row_prepainted"),
            Self::ProjectFrameCallback => (0b100_0000, "project_frame_callback"),
        }
    }

    fn record_once(self) -> bool {
        let (bit, label) = self.marker();
        if !enabled() || OBSERVED.fetch_or(bit, Ordering::Relaxed) & bit != 0 {
            return false;
        }
        tracing::info!(
            target: "vessel_gpui_macos_frame",
            stage = label,
            observed = true,
            "macOS frame observation"
        );
        true
    }
}

fn enabled() -> bool {
    *ENABLED.get_or_init(|| {
        std::env::var_os("VESSEL_GPUI_MACOS_FRAME_DIAGNOSTICS").as_deref()
            == Some(std::ffi::OsStr::new("1"))
    })
}

pub(super) fn window_root_ready(window: &Window) {
    if Stage::WindowRootReady.record_once() {
        window.on_next_frame(|_, _| {
            let _observed = Stage::WindowFrameCallback.record_once();
        });
    }
}

pub(super) fn window_opened() {
    let _observed = Stage::WindowOpened.record_once();
}

pub(super) fn project_list_applied() {
    let _observed = Stage::ProjectListApplied.record_once();
}

pub(super) fn observe_project_rows(list: Div) -> Div {
    if !enabled() || OBSERVED.load(Ordering::Relaxed) & Stage::ProjectRowPrepainted.marker().0 != 0
    {
        return list;
    }
    let _observed = Stage::ProjectRowBuilt.record_once();
    list.on_children_prepainted(|children, window, _| {
        if children
            .iter()
            .any(|row| row.size.width > Pixels::ZERO && row.size.height > Pixels::ZERO)
            && Stage::ProjectRowPrepainted.record_once()
        {
            super::macos_renderer_log::project_scene_ready();
            // GPUI drains on_next_frame before the next request draws or
            // presents. This observes the frame pump without forcing a draw.
            window.on_next_frame(|_, _| {
                let _observed = Stage::ProjectFrameCallback.record_once();
            });
        }
    })
}
