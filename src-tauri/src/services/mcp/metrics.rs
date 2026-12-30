use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const MAX_TRACKED_TOOLS: usize = 128;
// Bound the stored bytes as well as the number of client-supplied names.
const MAX_TOOL_NAME_BYTES: usize = 1024;
const UNKNOWN_TOOL: &str = "__unknown__";
pub(super) const OTHER_TOOL: &str = "__other__";

#[derive(Clone, Copy)]
pub(super) struct CompletedCall {
    completed_at: Instant,
    called_at_ms: u64,
    duration_ms: u64,
    is_error: bool,
}

impl CompletedCall {
    fn new(completed_at: Instant, duration_ms: u64, is_error: bool) -> Self {
        let called_at_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64);
        Self {
            completed_at,
            called_at_ms,
            duration_ms,
            is_error,
        }
    }

    pub(super) fn from_start(started_at: Instant, is_error: bool) -> Self {
        let completed_at = Instant::now();
        let duration_ms = completed_at.duration_since(started_at).as_millis() as u64;
        Self::new(completed_at, duration_ms, is_error)
    }
}

#[derive(Default)]
struct ToolCounters {
    calls: AtomicU64,
    errors: AtomicU64,
    total_duration_ms: AtomicU64,
    last_call: Mutex<Option<CompletedCall>>,
}

impl ToolCounters {
    fn record(&self, call: CompletedCall) {
        {
            let mut last_call = self.last_call.lock().unwrap_or_else(|err| err.into_inner());
            // A delayed writer may publish after a call that completed later.
            if last_call.is_none_or(|previous| previous.completed_at <= call.completed_at) {
                *last_call = Some(call);
            }
        }
        if call.is_error {
            self.errors.fetch_add(1, Ordering::Relaxed);
        }
        self.total_duration_ms
            .fetch_add(call.duration_ms, Ordering::Relaxed);
        self.calls.fetch_add(1, Ordering::Relaxed);
    }

    fn snapshot(&self, tool_name: &str) -> Option<ToolMetricSnapshot> {
        let calls = self.calls.load(Ordering::Relaxed);
        if calls == 0 {
            return None;
        }
        let last_call = (*self.last_call.lock().unwrap_or_else(|err| err.into_inner()))?;
        let total_duration_ms = self.total_duration_ms.load(Ordering::Relaxed);
        Some(ToolMetricSnapshot {
            tool_name: tool_name.to_owned(),
            calls,
            errors: self.errors.load(Ordering::Relaxed),
            total_duration_ms,
            avg_duration_ms: total_duration_ms / calls,
            last_duration_ms: last_call.duration_ms,
            last_is_error: last_call.is_error,
            last_called_at_ms: last_call.called_at_ms,
        })
    }
}

/// The last-call fields describe one completion. Aggregate counters are sampled independently.
#[derive(Debug, Serialize)]
pub struct ToolMetricSnapshot {
    pub tool_name: String,
    pub calls: u64,
    pub errors: u64,
    pub total_duration_ms: u64,
    pub avg_duration_ms: u64,
    pub last_duration_ms: u64,
    pub last_is_error: bool,
    pub last_called_at_ms: u64,
}

struct McpMetrics {
    tools: RwLock<BTreeMap<String, Arc<ToolCounters>>>,
    unknown: Arc<ToolCounters>,
    other: Arc<ToolCounters>,
    limit: usize,
}

impl McpMetrics {
    fn with_limit(limit: usize) -> Self {
        Self {
            tools: RwLock::new(BTreeMap::new()),
            unknown: Arc::default(),
            other: Arc::default(),
            limit,
        }
    }

    fn counters_for(&self, tool_name: &str) -> Arc<ToolCounters> {
        if tool_name == UNKNOWN_TOOL || tool_name.trim().is_empty() {
            return Arc::clone(&self.unknown);
        }
        if tool_name == OTHER_TOOL || tool_name.len() > MAX_TOOL_NAME_BYTES {
            return Arc::clone(&self.other);
        }

        {
            let tools = self.tools.read().unwrap_or_else(|err| err.into_inner());
            if let Some(counters) = tools.get(tool_name) {
                return Arc::clone(counters);
            }
            if tools.len() >= self.limit {
                return Arc::clone(&self.other);
            }
        }

        // Recheck after promotion since another thread may have registered the name.
        let mut tools = self.tools.write().unwrap_or_else(|err| err.into_inner());
        if let Some(counters) = tools.get(tool_name) {
            return Arc::clone(counters);
        }
        if tools.len() >= self.limit {
            return Arc::clone(&self.other);
        }
        Arc::clone(tools.entry(tool_name.to_owned()).or_default())
    }

    fn record_call(&self, tool_name: &str, duration_ms: u64, is_error: bool) {
        let call = CompletedCall::new(Instant::now(), duration_ms, is_error);
        self.record_completed_call(tool_name, call);
    }

    fn record_completed_call(&self, tool_name: &str, call: CompletedCall) {
        self.counters_for(tool_name).record(call);
    }

    fn snapshot(&self) -> Vec<ToolMetricSnapshot> {
        let tools = self.tools.read().unwrap_or_else(|err| err.into_inner());
        tools
            .iter()
            .filter_map(|(name, counters)| counters.snapshot(name))
            .chain(self.unknown.snapshot(UNKNOWN_TOOL))
            .chain(self.other.snapshot(OTHER_TOOL))
            .collect()
    }
}

fn registry() -> &'static McpMetrics {
    static METRICS: OnceLock<McpMetrics> = OnceLock::new();
    METRICS.get_or_init(|| McpMetrics::with_limit(MAX_TRACKED_TOOLS))
}

pub fn record_call(tool_name: &str, duration_ms: u64, is_error: bool) {
    registry().record_call(tool_name, duration_ms, is_error);
}

pub(super) fn record_completed_call(tool_name: &str, call: CompletedCall) {
    registry().record_completed_call(tool_name, call);
}

pub fn snapshot() -> Vec<ToolMetricSnapshot> {
    registry().snapshot()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_calls_errors_and_duration() {
        let metrics = McpMetrics::with_limit(1);
        assert!(metrics.snapshot().is_empty());
        metrics.record_call("search_knowledge_base", 10, false);
        metrics.record_call("search_knowledge_base", 15, true);

        let snapshot = metrics.snapshot();
        let row = &snapshot[0];
        assert_eq!(row.tool_name, "search_knowledge_base");
        assert_eq!(row.calls, 2);
        assert_eq!(row.errors, 1);
        assert_eq!(row.total_duration_ms, 25);
        assert_eq!(row.avg_duration_ms, 12);
        assert_eq!(row.last_duration_ms, 15);
        assert!(row.last_is_error);
        assert!(row.last_called_at_ms > 0);
    }

    #[test]
    fn bounds_distinct_tool_cardinality() {
        let metrics = McpMetrics::with_limit(2);
        metrics.record_call(OTHER_TOOL, 1, true);
        metrics.record_call(&"x".repeat(MAX_TOOL_NAME_BYTES + 1), 1, true);
        metrics.record_call("first", 1, false);
        metrics.record_call("second", 1, false);
        metrics.record_call("third", 1, true);
        metrics.record_call("fourth", 1, false);
        metrics.record_call("first", 1, false);

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.len(), 3);
        assert_eq!(snapshot[0].tool_name, "first");
        assert_eq!(snapshot[0].calls, 2);
        assert_eq!(snapshot[1].tool_name, "second");
        assert_eq!(snapshot[2].tool_name, OTHER_TOOL);
        assert_eq!(snapshot[2].calls, 4);
        assert_eq!(snapshot[2].errors, 3);
    }

    #[test]
    fn handles_blank_tool_name() {
        let metrics = McpMetrics::with_limit(0);
        metrics.record_call("", 0, false);
        metrics.record_call(" \t\n", 2, true);

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].tool_name, UNKNOWN_TOOL);
        assert_eq!(snapshot[0].calls, 2);
        assert_eq!(snapshot[0].errors, 1);
    }

    #[test]
    fn keeps_latest_completion_when_older_call_records_late() {
        let metrics = McpMetrics::with_limit(1);
        let older = CompletedCall {
            completed_at: Instant::now(),
            called_at_ms: 1000,
            duration_ms: 10,
            is_error: false,
        };
        let newer = CompletedCall {
            completed_at: older.completed_at + std::time::Duration::from_millis(1),
            called_at_ms: 1001,
            duration_ms: 90,
            is_error: true,
        };
        let (published, wait_for_newer) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let metrics = &metrics;
            scope.spawn(move || {
                wait_for_newer.recv().unwrap();
                metrics.record_completed_call("shared", older);
            });
            metrics.record_completed_call("shared", newer);
            published.send(()).unwrap();
        });

        let snapshot = metrics.snapshot();
        let row = &snapshot[0];
        assert_eq!(row.calls, 2);
        assert_eq!(row.errors, 1);
        assert_eq!(row.total_duration_ms, 100);
        assert_eq!(row.last_duration_ms, 90);
        assert!(row.last_is_error);
        assert_eq!(row.last_called_at_ms, 1001);
    }

    #[test]
    fn aggregates_concurrent_calls() {
        let metrics = McpMetrics::with_limit(1);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for index in 0..1000 {
                        metrics.record_call("shared", 3, index % 2 == 0);
                    }
                });
            }
        });

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].calls, 8000);
        assert_eq!(snapshot[0].errors, 4000);
        assert_eq!(snapshot[0].total_duration_ms, 24000);
    }
}
