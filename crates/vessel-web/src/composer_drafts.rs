//! Browser composer checkpoints. A recording is local to the authenticated
//! UI bridge, including before a node session exists.

mod model;
mod shelf;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use axum::Json;
use axum::body::to_bytes;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use tokio::sync::Semaphore;

use self::model::Request as DraftRequest;
use self::shelf::{MAX_FILE, Shelf, ShelfError};
use crate::keep::{DraftsAsk, KeptOp};
use crate::server::{Ui, authorized};
use crate::source::NodeSource;
use crate::wire::OpResult;

const MAX_REQUEST: usize = 2 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct Repository {
    root: Option<PathBuf>,
    transfers: Semaphore,
}

impl Repository {
    pub(crate) fn new(legacy: Option<&Path>) -> Self {
        Self {
            root: legacy.map(|path| path.with_extension("composer-v2")),
            transfers: Semaphore::new(2),
        }
    }

    async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce(Shelf, DateTime<Utc>) -> Result<T, ShelfError> + Send + 'static,
    ) -> Result<T, ShelfError> {
        let root = self.root.clone().ok_or(ShelfError::Storage)?;
        tokio::task::spawn_blocking(move || {
            let now = Utc::now();
            f(Shelf::open(&root, now)?, now)
        })
        .await
        .map_err(|_error| ShelfError::Storage)?
    }
}

pub(crate) async fn record<S: NodeSource>(
    State(ui): State<Arc<Ui<S>>>,
    request: Request,
) -> Response {
    let (parts, body) = request.into_parts();
    if !authorized(&ui.auth, &parts.headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(payload) = to_bytes(body, MAX_REQUEST).await else {
        return refusal(&ShelfError::Limit);
    };
    let Ok(call) = serde_json::from_slice::<DraftRequest>(&payload) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let repo = &ui.composer_drafts;
    let result = match call {
        DraftRequest::Read { key } => {
            let legacy = match key.legacy() {
                Some(old) => match ui.keeper.ask(KeptOp::Drafts(DraftsAsk::One(old))).await {
                    Ok(Ok(OpResult::Draft { text })) => text,
                    _ => return refusal(&ShelfError::Storage),
                },
                None => None,
            };
            repo.run(move |mut shelf, now| shelf.read(&key, legacy, now))
                .await
                .map(|snapshot| Json(snapshot).into_response())
        }
        DraftRequest::Write {
            key,
            base,
            lifecycle,
            input,
        } => repo
            .run(move |mut shelf, now| shelf.write(&key, &base, lifecycle, input, now))
            .await
            .map(|snapshot| Json(snapshot).into_response()),
        DraftRequest::Move { key, base, to } => repo
            .run(move |mut shelf, now| shelf.move_to(&key, &base, &to, now))
            .await
            .map(|moved| Json(moved).into_response()),
        DraftRequest::File { key, id } => {
            let Ok(_permit) = repo.transfers.try_acquire() else {
                return StatusCode::TOO_MANY_REQUESTS.into_response();
            };
            repo.run(move |shelf, _now| shelf.file(&key, &id))
                .await
                .map(IntoResponse::into_response)
        }
    };
    result.map_or_else(|error| refusal(&error), private)
}

pub(crate) async fn stage<S: NodeSource>(
    State(ui): State<Arc<Ui<S>>>,
    request: Request,
) -> Response {
    let (parts, body) = request.into_parts();
    if !authorized(&ui.auth, &parts.headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let repo = &ui.composer_drafts;
    let Ok(_permit) = repo.transfers.try_acquire() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let Ok(bytes) = to_bytes(body, MAX_FILE).await else {
        return refusal(&ShelfError::Limit);
    };
    repo.run(move |shelf, _now| shelf.stage(&bytes, SystemTime::now()))
        .await
        .map_or_else(
            |error| refusal(&error),
            |id| private(Json(id).into_response()),
        )
}

fn private(mut response: Response) -> Response {
    let _previous = response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn refusal(error: &ShelfError) -> Response {
    let status = match error {
        ShelfError::Conflict => StatusCode::CONFLICT,
        ShelfError::Missing => StatusCode::NOT_FOUND,
        ShelfError::Limit => StatusCode::PAYLOAD_TOO_LARGE,
        ShelfError::Storage => StatusCode::SERVICE_UNAVAILABLE,
    };
    private((status, error.to_string()).into_response())
}
