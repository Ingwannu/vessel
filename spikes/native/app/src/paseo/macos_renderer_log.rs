//! Forward only the pinned macOS renderer's allowlisted error categories and
//! optional shadow measurements. The native logger otherwise accepts tracing.

use std::{
    ffi::OsStr,
    sync::atomic::{AtomicBool, Ordering},
};

const RENDERER: &str = "gpui_apple::metal_renderer";
const PROBE: &str = "vessel_gpui_macos_metal";
const PROJECT_ARMED: &str = "vessel_gpui_macos_metal_project_armed";
static PROJECT_SCENE_READY: AtomicBool = AtomicBool::new(false);
static ERRORS: RendererLog = RendererLog { probe: false };
static SHADOW: RendererLog = RendererLog { probe: true };

struct RendererLog {
    probe: bool,
}

pub(super) fn install() {
    let shadow = enabled("VESSEL_GPUI_MACOS_METAL_DIAGNOSTICS");
    if !shadow && !enabled("VESSEL_GPUI_MACOS_RENDER_ERRORS") {
        return;
    }
    let logger = if shadow { &SHADOW } else { &ERRORS };
    let bridge_ready = log::set_logger(logger).is_ok();
    if bridge_ready {
        log::set_max_level(if shadow {
            log::LevelFilter::Info
        } else {
            log::LevelFilter::Error
        });
    }
    tracing::info!(
        target: "vessel_gpui_macos_render_error",
        bridge_ready,
        "macOS renderer log bridge"
    );
}

pub(super) fn project_scene_ready() {
    PROJECT_SCENE_READY.store(true, Ordering::Relaxed);
}

fn enabled(key: &str) -> bool {
    std::env::var_os(key).as_deref() == Some(OsStr::new("1"))
}

impl log::Log for RendererLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        match (metadata.level(), metadata.target()) {
            (log::Level::Error, RENDERER | "") => true,
            (log::Level::Info, PROBE) => self.probe,
            (log::Level::Info, PROJECT_ARMED) => {
                self.probe && PROJECT_SCENE_READY.load(Ordering::Relaxed)
            }
            _ => false,
        }
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        if record.target() == PROBE {
            emit_metal_observation(&record.args().to_string());
        } else if let Some(category) = renderer_category(record) {
            tracing::warn!(
                target: "vessel_gpui_macos_render_error",
                category,
                observed = true,
                "macOS renderer category"
            );
        }
    }

    fn flush(&self) {}
}

fn renderer_category(record: &log::Record<'_>) -> Option<&'static str> {
    if record.target() == RENDERER {
        let text = record.args().to_string();
        [
            (
                "Unable to enumerate Metal devices; attempting to use system default device",
                "metal_device_list_empty",
            ),
            (
                "unable to access a compatible graphics device",
                "metal_device_unavailable",
            ),
            (
                "unable to create the Display P3 color space",
                "metal_color_space_unavailable",
            ),
            ("draw() called on headless renderer", "metal_layer_absent"),
            (
                "failed to retrieve next drawable, drawable size:",
                "metal_next_drawable_unavailable",
            ),
            ("failed to render:", "metal_encode_failed"),
        ]
        .into_iter()
        .find_map(|(prefix, category)| text.starts_with(prefix).then_some(category))
    } else {
        // ResultExt sends the display-link startup error with an empty
        // target for a registry source path and preserves its callsite.
        (record
            .file()
            .is_some_and(|path| path.ends_with("gpui-pre-macos-0.3.10/src/window.rs"))
            && record.line() == Some(835))
        .then_some("macos_display_link_start_failed")
    }
}

fn emit_metal_observation(text: &str) {
    let Some((frame @ ("initial" | "project"), stage)) = text.split_once(' ') else {
        return;
    };
    if matches!(
        stage,
        "draw_entered"
            | "viewport_nonempty"
            | "scene_nonempty"
            | "scene_has_quads"
            | "scene_has_glyph_sprites"
            | "next_drawable_entered"
            | "drawable_acquired"
            | "drawable_unavailable"
            | "encode_succeeded"
            | "encode_failed"
            | "submitted"
            | "command_completed"
            | "command_error"
            | "present_callback"
            | "presented"
    ) {
        tracing::info!(
            target: "vessel_gpui_macos_metal",
            frame,
            stage,
            observed = true,
            "macOS Metal observation"
        );
    }
}
