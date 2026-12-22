use super::script::{Job, ProjectSpec, Step, Track};
use crate::model::Effort;
use crate::project::Surface;
use crate::session::AgentKind;

pub(super) const PROJECT: ProjectSpec = ProjectSpec {
    name: "atlas-web",
    stack: "Next.js",
    surfaces: &[Surface::Web],
    max_slots: 2,
    tracks: &[Track {
        agent: AgentKind::Claude,
        model: "Opus 5.5",
        effort: Some(Effort::High),
        slot: None,
        start_after_millis: 1_700,
        pace_percent: 115,
        plan: (41, 18),
        jobs: &[INVOICE_TABLE, PAYMENTS_EMPTY_STATE],
    }],
    past: None,
};

const VIRTUAL_ROWS_DIFF: &str = "@@ -12,21 +12,48 @@ export function InvoiceTable({ invoices }: Props) {\n-  return (\n-    <tbody>{invoices.map((invoice) => <InvoiceRow key={invoice.id} invoice={invoice} />)}</tbody>\n-  );\n+  const parentRef = useRef<HTMLDivElement>(null);\n+  const rows = useVirtualizer({\n+    count: invoices.length,\n+    getScrollElement: () => parentRef.current,\n+    estimateSize: () => 44,\n+    overscan: 12,\n+  });";

const INVOICE_TABLE: Job = Job {
    title: "Invoice table: sticky header and column resize",
    prompt: "The invoice table janks past 2,000 rows. Virtualise it, keep the header pinned and let people resize columns.",
    branch: "feature/invoice-table",
    opening: "I'll virtualise the rows with @tanstack/react-virtual, pin the header with position: sticky and keep column widths in localStorage. The package is not installed yet, so I need to add it first.",
    closing: "The invoice table renders about 30 rows at a time, the header stays pinned and resized columns survive a reload. Lint and 38 tests pass.",
    tasks: &[
        "Virtualise the invoice rows",
        "Sticky header with resize handles",
        "Persist column widths",
    ],
    steps: &[
        Step::Begin {
            role: "Planner",
            text: "reading InvoiceTable",
        },
        Step::Tool {
            tool: "Read",
            target: "src/features/invoices/InvoiceTable.tsx",
            output: "export function InvoiceTable({ invoices }: Props) {\n  return (\n    <table className=\"invoice-table\">\n      <InvoiceHeader />\n      <tbody>{invoices.map((invoice) => <InvoiceRow key={invoice.id} invoice={invoice} />)}</tbody>\n    </table>\n  );\n}",
            millis: 540,
            tokens: 2_710,
        },
        Step::End("split the task into 3 parts"),
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on virtual rows in InvoiceTable",
        },
        Step::Ask {
            tool: "Bash",
            detail: "npm install @tanstack/react-virtual",
            wait_millis: 16_000,
        },
        Step::Shell {
            command: "npm install @tanstack/react-virtual",
            output: "added 2 packages, and audited 1184 packages in 3s\nfound 0 vulnerabilities",
            exit_code: 0,
            millis: 3_200,
        },
        Step::Edit {
            path: "src/features/invoices/InvoiceTable.tsx",
            added: 48,
            removed: 21,
            diff: VIRTUAL_ROWS_DIFF,
        },
        Step::End("finished virtual rows (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Implementer",
            text: "working on the sticky header",
        },
        Step::Edit {
            path: "src/features/invoices/InvoiceHeader.tsx",
            added: 36,
            removed: 8,
            diff: "@@ -9,8 +9,36 @@ export function InvoiceHeader({ columns, onResize }: Props) {\n+      {columns.map((column) => (\n+        <th key={column.id} style={{ width: column.width }}>\n+          {column.label}\n+          <ResizeHandle onDrag={(delta) => onResize(column.id, delta)} />\n+        </th>\n+      ))}",
        },
        Step::Edit {
            path: "src/features/invoices/invoice-table.css",
            added: 22,
            removed: 3,
            diff: "@@ -4,3 +4,22 @@\n+.invoice-table thead th {\n+  position: sticky;\n+  top: 0;\n+  z-index: 1;\n+  background: var(--surface-raised);\n+}",
        },
        Step::End("finished the sticky header (2 files)"),
        Step::TaskDone(1),
        Step::TaskStart(2),
        Step::Begin {
            role: "Implementer",
            text: "persisting column widths",
        },
        Step::Edit {
            path: "src/features/invoices/useColumnWidths.ts",
            added: 27,
            removed: 0,
            diff: "@@ -0,0 +1,27 @@\n+const STORAGE_KEY = 'atlas.invoices.columns';\n+\n+export function useColumnWidths(defaults: ColumnWidths) {\n+  const [widths, setWidths] = useState(() => readStored(defaults));\n+  useEffect(() => localStorage.setItem(STORAGE_KEY, JSON.stringify(widths)), [widths]);\n+  return [widths, setWidths] as const;\n+}",
        },
        Step::End("finished useColumnWidths (1 file)"),
        Step::TaskDone(2),
        Step::Gate {
            check: "lint",
            command: "npm run lint",
            passed: true,
            verdict: "lint passed",
            output: "> atlas-web@4.12.0 lint\n> eslint src --max-warnings 0",
            millis: 2_400,
        },
        Step::Gate {
            check: "tests",
            command: "npm test -- --run",
            passed: true,
            verdict: "tests passed (38)",
            output: " Test Files  9 passed (9)\n      Tests  38 passed (38)\n   Duration  4.71s",
            millis: 4_700,
        },
        Step::Begin {
            role: "QA",
            text: "checking /invoices in the web preview",
        },
        Step::Device {
            platform: "web",
            action: "get_accessibility_tree",
            detail: "table \"Invoices\": columnheader \"Number\", \"Customer\", \"Due\", \"Amount\"; 31 of 2,416 rows rendered",
        },
        Step::Device {
            platform: "web",
            action: "drag",
            detail: "resize handle of \"Customer\" by 96 px",
        },
        Step::Device {
            platform: "web",
            action: "assert_visible",
            detail: "header pinned after scrolling 1,800 rows; widths kept after reload",
        },
        Step::End("header stays pinned and widths persist"),
    ],
};

pub(super) const PAYMENTS_EMPTY_STATE: Job = Job {
    title: "Empty state for the payments list",
    prompt: "When a customer has no payments yet, show an empty state with a link to record one.",
    branch: "feature/payments-empty-state",
    opening: "I'll reuse the shared EmptyState component and link it to the new payment form.",
    closing: "Customers without payments now see an empty state with a Record a payment link. One test covers the link target.",
    tasks: &["Add the empty state component", "Cover it with a test"],
    steps: &[
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on PaymentsEmptyState",
        },
        Step::Tool {
            tool: "Grep",
            target: "EmptyState",
            output: "src/components/EmptyState.tsx:6:export function EmptyState({ title, action }: Props) {",
            millis: 360,
            tokens: 1_120,
        },
        Step::Edit {
            path: "src/features/payments/PaymentsList.tsx",
            added: 11,
            removed: 1,
            diff: "@@ -21,4 +21,14 @@ export function PaymentsList({ payments, customerId }: Props) {\n+  if (payments.length === 0) {\n+    return (\n+      <EmptyState\n+        title=\"No payments yet\"\n+        action={<Link href={`/customers/${customerId}/payments/new`}>Record a payment</Link>}\n+      />\n+    );\n+  }",
        },
        Step::End("finished PaymentsEmptyState (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Implementer",
            text: "writing the PaymentsList test",
        },
        Step::Edit {
            path: "src/features/payments/PaymentsList.test.tsx",
            added: 16,
            removed: 0,
            diff: "@@ -0,0 +1,16 @@\n+it('links to the new payment form when the list is empty', () => {\n+  render(<PaymentsList payments={[]} customerId=\"c_81\" />);\n+  expect(screen.getByRole('link', { name: 'Record a payment' })).toHaveAttribute(\n+    'href',\n+    '/customers/c_81/payments/new',\n+  );\n+});",
        },
        Step::End("added 1 test"),
        Step::TaskDone(1),
        Step::Gate {
            check: "tests",
            command: "npm test -- --run",
            passed: true,
            verdict: "tests passed (39)",
            output: " Test Files  10 passed (10)\n      Tests  39 passed (39)\n   Duration  4.83s",
            millis: 4_800,
        },
    ],
};
