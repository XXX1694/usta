use super::script::{Job, ProjectSpec, Step, Track};
use crate::project::Surface;
use crate::session::AgentKind;

pub(super) const PROJECT: ProjectSpec = ProjectSpec {
    name: "ledger-api",
    stack: "Go",
    surfaces: &[Surface::Runtime],
    max_slots: 1,
    tracks: &[Track {
        agent: AgentKind::Codex,
        model: "codex",
        effort: None,
        slot: None,
        start_after_millis: 2_900,
        pace_percent: 150,
        plan: (27, 9),
        jobs: &[IDEMPOTENCY_KEYS, RATE_LIMIT_HEADERS],
    }],
    past: None,
};

const HANDLER_DIFF: &str = "@@ -48,6 +48,47 @@ func (h *Handler) CreateTransfer(w http.ResponseWriter, r *http.Request) {\n+\tkey := r.Header.Get(\"Idempotency-Key\")\n+\tif key == \"\" {\n+\t\thttpx.Error(w, http.StatusBadRequest, \"missing Idempotency-Key\")\n+\t\treturn\n+\t}\n+\tif stored, ok, err := h.keys.Lookup(r.Context(), key); err != nil {\n+\t\thttpx.Internal(w, err)\n+\t\treturn\n+\t} else if ok {\n+\t\thttpx.Replay(w, stored)\n+\t\treturn\n+\t}";

pub(super) const IDEMPOTENCY_KEYS: Job = Job {
    title: "Idempotency keys for POST /transfers",
    prompt: "Retried POST /transfers must not create a second transfer. Accept an Idempotency-Key header and replay the stored response.",
    branch: "feature/idempotency-keys",
    opening: "I'll add an idempotency_keys table, look the key up inside the transfer transaction and replay the stored response on a repeat.",
    closing: "POST /transfers accepts Idempotency-Key. A repeated request returns the stored 201 and creates no second transfer.",
    tasks: &[
        "Add the idempotency_keys table",
        "Check the key in the transfers handler",
        "Replay the stored response",
    ],
    steps: &[
        Step::TaskStart(0),
        Step::Begin {
            role: "Codex",
            text: "adding the idempotency_keys migration",
        },
        Step::Edit {
            path: "migrations/0042_idempotency_keys.sql",
            added: 18,
            removed: 0,
            diff: "@@ -0,0 +1,18 @@\n+CREATE TABLE idempotency_keys (\n+    key          TEXT PRIMARY KEY,\n+    request_hash BYTEA NOT NULL,\n+    status       INTEGER NOT NULL,\n+    body         JSONB NOT NULL,\n+    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()\n+);",
        },
        Step::End("added the idempotency_keys migration"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Codex",
            text: "working on the transfers handler",
        },
        Step::Edit {
            path: "internal/transfers/handler.go",
            added: 41,
            removed: 6,
            diff: HANDLER_DIFF,
        },
        Step::Edit {
            path: "internal/transfers/keys.go",
            added: 33,
            removed: 0,
            diff: "@@ -0,0 +1,33 @@\n+type KeyStore struct{ db *pgxpool.Pool }\n+\n+func (s *KeyStore) Lookup(ctx context.Context, key string) (StoredResponse, bool, error) {\n+\trow := s.db.QueryRow(ctx, `SELECT status, body FROM idempotency_keys WHERE key = $1`, key)\n+\treturn scanStored(row)\n+}",
        },
        Step::End("finished the transfers handler (2 files)"),
        Step::TaskDone(1),
        Step::TaskDone(2),
        Step::Gate {
            check: "vet",
            command: "go vet ./...",
            passed: true,
            verdict: "vet passed",
            output: "",
            millis: 1_800,
        },
        Step::Gate {
            check: "tests",
            command: "go test ./...",
            passed: true,
            verdict: "tests passed (212)",
            output: "ok  \tledger/internal/accounts\t0.412s\nok  \tledger/internal/transfers\t1.907s\nok  \tledger/internal/httpx\t0.088s",
            millis: 5_200,
        },
        Step::Begin {
            role: "Codex",
            text: "replaying a duplicate request against the local server",
        },
        Step::Shell {
            command: "curl -s -o /dev/null -w '%{http_code}\\n' -X POST localhost:8080/transfers -H 'Idempotency-Key: 7f3c' -d @transfer.json",
            output: "201",
            exit_code: 0,
            millis: 640,
        },
        Step::Shell {
            command: "curl -s -o /dev/null -w '%{http_code}\\n' -X POST localhost:8080/transfers -H 'Idempotency-Key: 7f3c' -d @transfer.json",
            output: "201",
            exit_code: 0,
            millis: 310,
        },
        Step::Shell {
            command: "psql -Atc 'SELECT count(*) FROM transfers'",
            output: "1",
            exit_code: 0,
            millis: 280,
        },
        Step::End("a duplicate POST returns the stored 201 and one row"),
    ],
};

pub(super) const RATE_LIMIT_HEADERS: Job = Job {
    title: "Rate limit headers on /accounts",
    prompt: "Return X-RateLimit-Limit, X-RateLimit-Remaining and Retry-After from the accounts endpoints.",
    branch: "feature/rate-limit-headers",
    opening: "I'll expose the limiter state from the middleware and write the three headers on every accounts response.",
    closing: "The accounts endpoints now return X-RateLimit-Limit, X-RateLimit-Remaining and Retry-After on 429.",
    tasks: &[
        "Expose the limiter state",
        "Write the headers in the middleware",
    ],
    steps: &[
        Step::TaskStart(0),
        Step::Begin {
            role: "Codex",
            text: "working on the limiter",
        },
        Step::Edit {
            path: "internal/ratelimit/limiter.go",
            added: 17,
            removed: 3,
            diff: "@@ -29,5 +29,19 @@ func (l *Limiter) Allow(key string) bool {\n+type State struct {\n+\tLimit     int\n+\tRemaining int\n+\tResetIn   time.Duration\n+}\n+\n+func (l *Limiter) Take(key string) (State, bool) {",
        },
        Step::End("finished the limiter (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Codex",
            text: "working on the rate limit middleware",
        },
        Step::Edit {
            path: "internal/httpx/ratelimit.go",
            added: 19,
            removed: 4,
            diff: "@@ -14,6 +14,21 @@ func RateLimit(limiter *ratelimit.Limiter) Middleware {\n+\t\t\tstate, ok := limiter.Take(clientKey(r))\n+\t\t\tw.Header().Set(\"X-RateLimit-Limit\", strconv.Itoa(state.Limit))\n+\t\t\tw.Header().Set(\"X-RateLimit-Remaining\", strconv.Itoa(state.Remaining))\n+\t\t\tif !ok {\n+\t\t\t\tw.Header().Set(\"Retry-After\", strconv.Itoa(int(state.ResetIn.Seconds())))",
        },
        Step::End("finished the middleware (1 file)"),
        Step::TaskDone(1),
        Step::Gate {
            check: "tests",
            command: "go test ./...",
            passed: true,
            verdict: "tests passed (216)",
            output: "ok  \tledger/internal/httpx\t0.094s\nok  \tledger/internal/ratelimit\t0.031s",
            millis: 4_900,
        },
    ],
};
