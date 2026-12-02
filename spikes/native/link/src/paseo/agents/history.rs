use std::{collections::BTreeMap, sync::Arc};

use serde_json::json;

use super::wire::{AgentError, Cursor, Entry, TimelinePage, payload};
use crate::paseo::transport::{PaseoClient, PaseoGeneration};

const PAGE_LIMIT: u16 = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Tail,
    Before,
    After,
}

impl Direction {
    const fn wire(self) -> &'static str {
        match self {
            Self::Tail => "tail",
            Self::Before => "before",
            Self::After => "after",
        }
    }
}

/// The loaded history and whether the daemon has a preceding page.
#[derive(Debug)]
pub struct Timeline {
    /// Epoch changes invalidate both cursors and the rendered rows.
    pub epoch: String,
    /// Records stay chronological even when historical rows are updated live.
    pub rows: Vec<Arc<Entry>>,
    /// Whether a preceding page can be requested.
    pub has_older: bool,
}

#[derive(Default)]
pub(super) struct History {
    entries: BTreeMap<u64, Arc<Entry>>,
    start: Option<Cursor>,
    end: Option<Cursor>,
    has_older: bool,
}

impl History {
    pub(super) async fn read(
        &mut self,
        client: &PaseoClient,
        generation: PaseoGeneration,
        agent: &str,
        mut direction: Direction,
    ) -> Result<Timeline, AgentError> {
        if direction == Direction::Before && self.start.is_none() {
            return Ok(self.snapshot());
        }
        if direction == Direction::After && self.end.is_none() {
            direction = Direction::Tail;
        }
        loop {
            let cursor = match direction {
                Direction::Tail => None,
                Direction::Before => self.start.as_ref(),
                Direction::After => self.end.as_ref(),
            };
            let page = read_page(client, generation, agent, direction, cursor).await?;
            let has_newer = direction == Direction::After && page.has_newer && !page.reset;
            if has_newer
                && page
                    .end_cursor
                    .as_ref()
                    .is_none_or(|end| cursor.is_some_and(|cursor| end.seq <= cursor.seq))
            {
                return Err(AgentError::Protocol("the timeline cursor did not advance"));
            }
            self.merge(page, direction)?;
            if !has_newer {
                return Ok(self.snapshot());
            }
        }
    }

    fn merge(&mut self, page: TimelinePage, direction: Direction) -> Result<(), AgentError> {
        let replacing = direction == Direction::Tail || page.reset;
        if !replacing && self.end.as_ref().is_some_and(|end| end.epoch != page.epoch) {
            return Err(AgentError::Protocol(
                "timeline epoch changed without a reset",
            ));
        }
        if [&page.start_cursor, &page.end_cursor]
            .into_iter()
            .flatten()
            .any(|cursor| cursor.epoch != page.epoch || cursor.seq > page.window.max_seq)
        {
            return Err(AgentError::Protocol(
                "timeline cursor is outside its epoch or window",
            ));
        }
        if replacing {
            self.entries.clear();
        }
        if replacing || direction == Direction::Before {
            self.start = page.start_cursor;
            self.has_older = page.has_older;
        }
        if replacing || direction == Direction::After {
            // A fully caught-up page can cover filtered items without returning rows.
            self.end = if page.has_newer && !replacing {
                page.end_cursor
            } else {
                Some(Cursor {
                    epoch: page.epoch,
                    seq: page.window.max_seq,
                })
            };
        }
        for entry in page.entries {
            if self
                .entries
                .get(&entry.seq_start)
                .is_none_or(|old| **old != entry)
            {
                let _previous = self.entries.insert(entry.seq_start, Arc::new(entry));
            }
        }
        Ok(())
    }

    fn snapshot(&self) -> Timeline {
        Timeline {
            epoch: self
                .end
                .as_ref()
                .map_or_else(String::new, |end| end.epoch.clone()),
            rows: self.entries.values().cloned().collect(),
            has_older: self.has_older,
        }
    }
}

async fn read_page(
    client: &PaseoClient,
    generation: PaseoGeneration,
    agent: &str,
    direction: Direction,
    cursor: Option<&Cursor>,
) -> Result<TimelinePage, AgentError> {
    let mut request = json!({
        "type": "fetch_agent_timeline_request",
        "agentId": agent,
        "projection": "projected",
        "direction": direction.wire(),
        "limit": PAGE_LIMIT,
    });
    if let (Some(cursor), Some(request)) = (cursor, request.as_object_mut()) {
        let _previous = request.insert("cursor".to_owned(), serde_json::to_value(cursor)?);
    }
    let page: TimelinePage = payload(
        client
            .request_on(generation, request, "fetch_agent_timeline_response")
            .await?,
    )?;
    if page.agent_id != agent {
        return Err(AgentError::Protocol("timeline is for a different agent"));
    }
    Ok(page)
}
