import random
import sys

SEED = 731904
DAY = "2026-03-12"
UTC_OFFSET_MS = 2 * 3600 * 1000
OPEN = 5 * 3600 * 1000
CLOSE = 15 * 3600 * 1000 + 50 * 60 * 1000
MINUTE = 60 * 1000


def at(hour, minute, second=0, milli=0):
    return ((hour * 60 + minute) * 60 + second) * 1000 + milli


BLOCK_BEGIN = at(13, 26, 41, 873)
BLOCK_END = at(13, 53, 12, 406)
MIDDLE_BEGIN = at(13, 26, 58, 214)
FIRST_FAILURE = at(13, 27, 14, 655)
POOL_EMPTY = at(13, 29, 40)


class Source:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.used = set()

    def chance(self, share):
        return self.random.random() < share

    def number(self, low, high):
        return low + int(self.random.random() * (high - low + 1))

    def pick(self, items):
        return items[int(self.random.random() * len(items))]

    def fresh(self, prefix, digits):
        while True:
            name = prefix + "%0*x" % (digits, int(self.random.random() * 16 ** digits))
            if name not in self.used:
                self.used.add(name)
                return name


class Log:
    def __init__(self, source):
        self.source = source
        self.lines = []

    def put(self, moment, text, late=None):
        delay = self.source.number(5, 380) if late is None else late
        self.lines.append((moment + delay, len(self.lines), text))

    def local(self, moment, component, host, level, text, late=None):
        self.put(moment, f"{DAY} {clock(moment)} {component} {host} {level} {text}", late)

    def database(self, moment, level, text, late=None):
        stamp = clock(moment - UTC_OFFSET_MS)
        self.put(moment, f"{DAY}T{stamp}Z db main {level} {text}", late)

    def write(self, path):
        with open(path, "w", encoding="utf-8", newline="\n") as target:
            for _, _, text in sorted(self.lines):
                target.write(text + "\n")


def clock(moment):
    seconds, milli = divmod(moment, 1000)
    minutes, second = divmod(seconds, 60)
    hour, minute = divmod(minutes, 60)
    return f"{hour:02d}:{minute:02d}:{second:02d}.{milli:03d}"


class Transactions:
    def __init__(self):
        self.reserved = {}

    def name(self, moment, source):
        base = 861000 + (moment - OPEN) // 1400
        while base in self.reserved:
            base += 1
        self.reserved[base] = True
        return f"tx-{base}"


def rate(moment):
    hour = moment / 3600000
    if hour < 7:
        return 16
    if hour < 9:
        return 34
    if hour < 12:
        return 50
    if hour < 14:
        return 58
    return 46


PRODUCT_PATHS = ["/v1/products/%d", "/v1/products/%d/reviews", "/v1/cart", "/v1/search?q=%d", "/v1/orders/%d"]


def access(log, moment, host, name, method, path, status, spent, upstream, attempt=1, late=None):
    text = f"access id={name} method={method} path={path} status={status} ms={spent} upstream={upstream}"
    if attempt > 1:
        text += f" attempt={attempt}"
    log.local(moment, "gateway", host, "INFO", text, late)
    if late is None and log.source.chance(0.006):
        log.local(moment, "gateway", host, "INFO", text, log.source.number(900, 2600))


def browse(log, moment):
    source = log.source
    path = source.pick(PRODUCT_PATHS)
    if "%d" in path:
        path = path % source.number(100, 9999)
    status, upstream, spent = 200, "catalog", source.number(6, 140)
    if path.startswith("/v1/search"):
        upstream = "search"
        if source.chance(0.012):
            status, spent = 503, source.number(900, 1500)
    elif path.startswith("/v1/orders"):
        upstream = "orders"
        if POOL_EMPTY < moment < BLOCK_END and source.chance(0.4):
            status, spent = 503, source.number(8, 40)
    elif source.chance(0.02):
        status = 404
    host = source.pick(["gw-1", "gw-2"])
    access(log, moment, host, source.fresh("req-", 8), "GET", path, status, spent, upstream)


def small_post(log, moment):
    source = log.source
    path = source.pick(["/v1/cart/items", "/v1/cart/items", "/v1/checkout/quote", "/v1/login"])
    status, spent = 200, source.number(12, 210)
    upstream = {"/v1/login": "accounts"}.get(path, "orders")
    if path == "/v1/login" and source.chance(0.08):
        status = 401
    if path == "/v1/checkout/quote" and POOL_EMPTY < moment < BLOCK_END and source.chance(0.5):
        status, spent = 503, source.number(8, 40)
    host = source.pick(["gw-1", "gw-2"])
    access(log, moment, host, source.fresh("req-", 8), "POST", path, status, spent, upstream)


def placed(log, moment, name, attempt, transactions):
    source = log.source
    spent = source.number(180, 900)
    orders = source.pick(["ord-1", "ord-2", "ord-3"])
    if source.chance(0.05):
        first = moment - spent - source.number(1500, 2600)
        spent = moment - first
        log.local(first + 1400, "payments", "pay-1", "ERROR", f"{name} acquirer timeout after 1200 ms, try 1 of 3")
        log.local(moment - 120, "payments", "pay-1", "INFO", f"{name} authorised on try 2 of 3")
    elif source.chance(0.5):
        log.local(moment - 60, "payments", "pay-1", "INFO", f"{name} authorised on try 1 of 3")
    if source.chance(0.006):
        log.local(moment - 20, "payments", "pay-1", "ERROR", f"{name} acquirer refused the connection, try 3 of 3")
        access(log, moment, source.pick(["gw-1", "gw-2"]), name, "POST", "/v1/checkout", 502, spent, "orders", attempt)
        return
    if source.chance(0.6):
        log.local(moment - 15, "orders", orders, "INFO", f"{name} order placed items={source.number(1, 7)}")
    if source.chance(0.01) and not at(13, 20) < moment < at(13, 58):
        waiter = transactions.name(moment - 1300, source)
        other = transactions.name(moment - 1800, source)
        log.database(
            moment - 260,
            "WARN",
            f"session={source.number(5101, 5164)} {waiter} waits for {other} on stock_items since 1000 ms",
        )
    access(log, moment, source.pick(["gw-1", "gw-2"]), name, "POST", "/v1/checkout", 200, spent, "orders", attempt)


def refused(log, moment, name, attempt, host, late, transactions, middle, head):
    source = log.source
    orders = source.pick(["ord-1", "ord-2", "ord-3"])
    if moment > POOL_EMPTY and source.chance(0.55):
        spent = source.number(9, 60)
        log.local(moment - 4, "orders", orders, "ERROR", f"{name} no free database session, 64 of 64 in use")
    else:
        spent = source.number(5030, 5240)
        begun = moment - 5020
        waiter = transactions.name(begun, source)
        session = source.number(5101, 5164)
        blocker = middle if begun > MIDDLE_BEGIN + 400 and source.chance(0.9) else head
        table = "stock_totals" if blocker == middle else "stock_items"
        log.database(begun + 1000, "WARN", f"session={session} {waiter} waits for {blocker} on {table} since 1000 ms")
        log.database(begun + 5000, "ERROR", f"session={session} {waiter} cancelled: lock timeout 5000 ms")
        log.local(moment - 6, "orders", orders, "ERROR", f"{name} stock not reserved, {waiter} cancelled by the database")
    access(log, moment, host, name, "POST", "/v1/checkout", 503, spent, "orders", attempt, late)


def checkout(log, moment, transactions, middle, head, name=None, attempt=1):
    source = log.source
    name = name or source.fresh("req-", 8)
    blocked = FIRST_FAILURE + 2500 < moment < BLOCK_END and source.chance(0.74)
    if not blocked:
        placed(log, moment, name, attempt, transactions)
        return
    host = source.pick(["gw-1", "gw-2"])
    refused(log, moment, name, attempt, host, None, transactions, middle, head)
    if attempt < 4 and source.chance(0.42):
        again = moment + source.number(7000, 26000)
        checkout(log, again, transactions, middle, head, name, attempt + 1)


def traffic(log, transactions, middle, head):
    source = log.source
    for minute in range(OPEN // MINUTE, CLOSE // MINUTE):
        start = minute * MINUTE
        for _ in range(rate(start) + source.number(-6, 6)):
            moment = start + source.number(0, MINUTE - 1)
            draw = source.random.random()
            if draw < 0.70:
                browse(log, moment)
            elif draw < 0.84:
                small_post(log, moment)
            elif FIRST_FAILURE - 6000 < moment <= FIRST_FAILURE + 2500:
                browse(log, moment)
            else:
                checkout(log, moment, transactions, middle, head)


def first_failures(log, transactions, middle, head):
    source = log.source
    names = [source.fresh("req-", 8) for _ in range(3)]
    plan = [
        (FIRST_FAILURE, "gw-2", 2210),
        (FIRST_FAILURE + 731, "gw-1", 40),
        (FIRST_FAILURE + 1604, "gw-1", 55),
    ]
    for name, (moment, host, late) in zip(names, plan):
        refused(log, moment, name, 1, host, late, transactions, middle, head)
    checkout(log, FIRST_FAILURE + 12900, transactions, middle, head, names[1], 2)


def morning_restart(log):
    source = log.source
    base = at(9, 40, 12)
    for index, host in enumerate(["ord-1", "ord-2", "ord-3"]):
        log.local(base + index * 21000, "orders", host, "INFO", "stopping for version 2.40.7")
        log.local(base + index * 21000 + 9000, "orders", host, "INFO", "started version=2.40.7")
    for _ in range(23):
        moment = base + source.number(500, 60000)
        access(log, moment, source.pick(["gw-1", "gw-2"]), source.fresh("req-", 8), "POST", "/v1/checkout", 503, source.number(2, 9), "none")


def afternoon_release(log):
    base = at(13, 19, 30)
    for index, host in enumerate(["ord-1", "ord-2", "ord-3"]):
        log.local(base + index * 48000, "orders", host, "INFO", "stopping for version 2.41.0")
        log.local(base + index * 48000 + 8000, "orders", host, "INFO", "started version=2.41.0")
        log.local(base + index * 48000 + 8200, "orders", host, "WARN", "setting orders.legacy_totals is unknown to version 2.41.0, ignored")
    base = at(13, 44, 5)
    for index, host in enumerate(["ord-1", "ord-2", "ord-3"]):
        log.local(base + index * 15000, "orders", host, "WARN", "restart asked for by the operator on duty")
        log.local(base + index * 15000 + 6000, "orders", host, "INFO", "started version=2.41.0")


REVISIONS = [
    (at(5, 41, 9), 7714, "nadia", "search.page_size: 24 -> 30"),
    (at(6, 22, 47), 7715, "tomas", "mailer.batch: 40 -> 60"),
    (at(6, 58, 3), 7716, "nadia", "cache.ttl_s: 300 -> 240"),
    (at(7, 3, 31), 7717, "ivo", "delivery.max_lines: 800 -> 900"),
    (at(7, 9, 12), 7718, "ivo", "payments.acquirer_timeout_ms: 1500 -> 1200"),
    (at(7, 14, 26), 7719, "lena", "recount.batch_rows: 500 -> 0"),
    (at(7, 21, 55), 7720, "tomas", "mailer.retry_s: 30 -> 45"),
    (at(7, 46, 38), 7721, "nadia", "search.replicas: 2 -> 3"),
    (at(7, 58, 17), 7722, "lena", "recount.batch_rows: 0 -> 500"),
    (at(8, 31, 2), 7723, "tomas", "mailer.sender: shop@ -> orders@"),
    (at(9, 5, 44), 7724, "ivo", "orders.quote_ttl_s: 600 -> 900"),
    (at(9, 52, 20), 7725, "nadia", "cache.max_items: 40000 -> 32000"),
    (at(10, 17, 51), 7726, "ivo", "delivery.max_lines: 900 -> 850"),
    (at(10, 49, 8), 7727, "nadia", "search.replicas: 3 -> 2"),
    (at(11, 38, 33), 7728, "tomas", "mailer.batch: 60 -> 50"),
    (at(12, 14, 19), 7729, "lena", "recount.batch_rows: 500 -> 400"),
    (at(12, 47, 56), 7730, "ivo", "payments.tries: 4 -> 3"),
    (at(13, 11, 5), 7731, "ivo", "orders.db_sessions: 80 -> 64"),
    (at(13, 24, 48), 7732, "nadia", "cache.max_items: 32000 -> 20000"),
    (at(14, 26, 30), 7733, "tomas", "mailer.batch: 50 -> 40"),
]


def settings(log):
    for moment, number, author, change in REVISIONS:
        log.local(moment, "settings", "cfg-1", "INFO", f'published rev-{number} by={author} changes="{change}"')


WAREHOUSES = {"W1": 41288, "W2": 18940, "W3": 9315, "W4": 1210}


class Worker:
    def __init__(self, host, session):
        self.host = host
        self.session = session
        self.batch = 500


def batch_after(revision):
    if revision < 7719:
        return 500
    if revision < 7722:
        return 0
    if revision < 7729:
        return 500
    return 400


def run_recount(log, worker, moment, place, name, transactions):
    source = log.source
    rows = WAREHOUSES[place]
    size = worker.batch or rows
    batches = (rows + size - 1) // size
    log.local(moment, "stock-worker", worker.host, "INFO", f"{name} started kind=recount warehouse={place} rows={rows} session={worker.session}")
    now = moment + 300
    for _ in range(batches):
        transaction = transactions.name(now, source)
        spent = source.number(700, 1900) if worker.batch else 2900
        log.database(now, "INFO", f"session={worker.session} {transaction} begin app=stock-worker")
        log.database(now + spent, "INFO", f"session={worker.session} {transaction} commit after {spent} ms")
        now += spent + source.number(80, 260)
    log.local(now, "stock-worker", worker.host, "INFO", f"{name} finished kind=recount transactions={batches}")
    return now


def run_other(log, worker, moment, kind, name, transactions, length):
    source = log.source
    log.local(moment, "stock-worker", worker.host, "INFO", f"{name} started kind={kind} session={worker.session}")
    if kind == "delivery":
        transaction = transactions.name(moment + 200, source)
        spent = source.number(300, 1400)
        log.database(moment + 200, "INFO", f"session={worker.session} {transaction} begin app=stock-worker")
        log.database(moment + 200 + spent, "INFO", f"session={worker.session} {transaction} commit after {spent} ms")
    if kind == "price-sync" and source.chance(0.3):
        log.local(moment + length // 2, "stock-worker", worker.host, "ERROR", f"{name} supplier feed answered 500, page {source.number(2, 40)} skipped")
    log.local(moment + length, "stock-worker", worker.host, "INFO", f"{name} finished kind={kind}")
    return moment + length


def queue(log, moment, name, kind, place=None):
    extra = f" warehouse={place}" if place else ""
    log.local(moment, "scheduler", "sch-1", "INFO", f"{name} queued kind={kind}{extra}")


def reload_plan():
    return {
        7717: ["wrk-1", "wrk-2", "wrk-3", "wrk-4"],
        7719: ["wrk-4"],
        7722: ["wrk-1", "wrk-2", "wrk-4"],
        7726: ["wrk-1", "wrk-4"],
        7729: ["wrk-1", "wrk-2", "wrk-4"],
    }


def reloads(log, workers):
    moments = {number: moment for moment, number, _, _ in REVISIONS}
    for number, hosts in reload_plan().items():
        for worker in workers:
            moment = moments[number] + log.source.number(400, 1900)
            if worker.host in hosts:
                log.local(moment, "stock-worker", worker.host, "INFO", f"settings in force rev-{number}")
            else:
                log.local(moment, "stock-worker", worker.host, "INFO", "settings not reloaded, a job is running")


def in_force(host, moment):
    revision = 7713
    moments = {number: when for when, number, _, _ in REVISIONS}
    if host == "wrk-3" and moment > at(7, 33):
        return 7720
    for number, hosts in reload_plan().items():
        if moments[number] < moment and host in hosts:
            revision = number
    return revision


def busy_windows():
    windows = []
    moments = {number: when for when, number, _, _ in REVISIONS}
    for number, hosts in reload_plan().items():
        for host in ["wrk-1", "wrk-2", "wrk-3", "wrk-4"]:
            windows.append((host, moments[number], host in hosts))
    return windows


def worker_day(log, worker, transactions):
    source = log.source
    now = OPEN + source.number(20000, 200000)
    windows = sorted(window for window in busy_windows() if window[0] == worker.host)
    fixed = []
    for _, moment, idle in windows:
        fixed.append((moment - (8000 if idle else 47000), "idle" if idle else "busy"))
    if worker.host == "wrk-3":
        fixed.append((at(7, 31, 40), "restart"))
        fixed.append((at(11, 24, 30), "long-export"))
        fixed.append((at(13, 25, 50), "outage"))
    if worker.host == "wrk-1":
        fixed.append((at(13, 26, 40), "middle"))
    if worker.host == "wrk-2":
        fixed.append((at(13, 25, 50), "quiet"))
    if worker.host == "wrk-4":
        fixed.append((at(13, 25, 50), "quiet"))
    fixed.sort()
    while now < CLOSE - 4 * MINUTE:
        if fixed and now >= fixed[0][0] - 4 * MINUTE:
            now = fixed_event(log, worker, fixed.pop(0), transactions) + source.number(3000, 9000)
            continue
        worker.batch = batch_after(in_force(worker.host, now))
        limit = fixed[0][0] if fixed else CLOSE
        now = ordinary_job(log, worker, now, limit, transactions)
        now += source.number(25000, 150000)


def ordinary_job(log, worker, now, limit, transactions):
    source = log.source
    name = source.fresh("job-", 4)
    draw = source.random.random()
    place = source.pick(["W1", "W2", "W3", "W3", "W4", "W4"])
    if worker.batch == 0 and place != "W4":
        draw = 0.9
    if draw < 0.17:
        size = worker.batch or WAREHOUSES[place]
        needed = (WAREHOUSES[place] // size + 1) * 2200
        if now + needed < limit - 5000:
            queue(log, now - source.number(300, 2500), name, "recount", place)
            return run_recount(log, worker, now, place, name, transactions)
    kind = source.pick(["delivery", "delivery", "export", "price-sync", "low-stock-mail"])
    length = source.number(2500, 60000)
    if now + length > limit - 5000:
        return limit
    queue(log, now - source.number(300, 2500), name, kind)
    return run_other(log, worker, now, kind, name, transactions, length)


def fixed_event(log, worker, event, transactions):
    source = log.source
    moment, kind = event
    if kind == "idle":
        return moment + 30000
    if kind in ("busy", "long-export"):
        name = source.fresh("job-", 4)
        length = 260000 if kind == "long-export" else source.number(90000, 150000)
        queue(log, moment - 900, name, "export")
        return run_other(log, worker, moment, "export", name, transactions, length)
    if kind == "restart":
        log.local(moment, "stock-worker", worker.host, "ERROR", "out of memory, stopped by the system")
        worker.session = 4417
        log.local(moment + 41000, "stock-worker", worker.host, "INFO", "started, settings in force rev-7720")
        return moment + 60000
    if kind == "outage":
        name = source.fresh("job-", 4)
        started = BLOCK_BEGIN - 312
        queue(log, started - 1180, name, "recount", "W1")
        log.local(started, "stock-worker", worker.host, "INFO", f"{name} started kind=recount warehouse=W1 rows=41288 session={worker.session}")
        log.database(BLOCK_BEGIN, "INFO", f"session={worker.session} {log.head} begin app=stock-worker")
        spent = BLOCK_END - BLOCK_BEGIN
        log.database(BLOCK_END, "INFO", f"session={worker.session} {log.head} commit after {spent} ms")
        log.local(BLOCK_END + 210, "stock-worker", worker.host, "INFO", f"{name} finished kind=recount transactions=1")
        return BLOCK_END + 60000
    if kind == "middle":
        name = source.fresh("job-", 4)
        started = MIDDLE_BEGIN - 190
        queue(log, started - 700, name, "delivery")
        log.local(started, "stock-worker", worker.host, "INFO", f"{name} started kind=delivery session={worker.session}")
        log.database(MIDDLE_BEGIN, "INFO", f"session={worker.session} {log.middle} begin app=stock-worker")
        log.database(MIDDLE_BEGIN + 1120, "WARN", f"session={worker.session} {log.middle} waits for {log.head} on stock_items since 1000 ms")
        done = BLOCK_END + 340
        log.database(done, "INFO", f"session={worker.session} {log.middle} commit after {done - MIDDLE_BEGIN} ms")
        log.local(done + 90, "stock-worker", worker.host, "INFO", f"{name} finished kind=delivery")
        return done + 60000
    now = moment
    while now < BLOCK_END:
        name = source.fresh("job-", 4)
        other = source.pick(["export", "price-sync", "low-stock-mail"])
        queue(log, now - 800, name, other)
        now = run_other(log, worker, now, other, name, transactions, source.number(9000, 80000))
        now += source.number(20000, 90000)
    return now


def long_readers(log, transactions):
    source = log.source
    for start, length in ((at(8, 40), 52), (at(12, 41), 88)):
        name = transactions.name(start, source)
        session = source.number(4701, 4719)
        for minute in range(5, length, 2):
            moment = start + minute * MINUTE + source.number(0, 900)
            log.database(moment, "WARN", f"session={session} {name} open for {minute * 60} s app=reporting read-only")
    for minute in (15, 20, 25):
        log.database(BLOCK_BEGIN + minute * MINUTE, "WARN", f"session=4417 {log.head} open for {minute * 60} s app=stock-worker")


def background(log):
    source = log.source
    moment = OPEN
    while moment < CLOSE:
        moment += source.number(5000, 13000)
        host = source.pick(["cache-1", "cache-2"])
        if source.chance(0.15):
            log.local(moment, "cache", host, "WARN", f"evicted {source.number(200, 4000)} items, memory limit reached")
        else:
            log.local(moment, "cache", host, "INFO", f"hits={source.number(4000, 9000)} misses={source.number(80, 900)}")
    moment = OPEN
    while moment < CLOSE:
        moment += source.number(6000, 24000)
        host = source.pick(["srch-1", "srch-2", "srch-3"])
        if source.chance(0.4):
            log.local(moment, "search", host, "ERROR", f"shard {source.number(1, 5)} has no replica, reading from the primary")
        else:
            log.local(moment, "search", host, "INFO", f"indexed {source.number(1, 90)} products")
    moment = OPEN
    while moment < CLOSE:
        moment += source.number(9000, 32000)
        if source.chance(0.13):
            log.local(moment, "mailer", "mail-1", "ERROR", f"smtp 451 try later, message {source.number(100000, 999999)} kept in the queue")
        else:
            log.local(moment, "mailer", "mail-1", "INFO", f"sent {source.number(1, 40)} messages")
    moment = OPEN
    while moment < CLOSE:
        moment += source.number(110000, 290000)
        log.database(moment, "INFO", f"checkpoint complete, {source.number(300, 9000)} buffers")


def acquirer_trouble(log):
    source = log.source
    for _ in range(140):
        moment = at(13, 22, 10) + source.number(0, 9 * MINUTE)
        name = source.fresh("pre-", 8)
        log.local(moment, "payments", "pay-1", "ERROR", f"{name} acquirer timeout after 1200 ms, try 1 of 3")
        log.local(moment + source.number(200, 900), "payments", "pay-1", "INFO", f"{name} authorised on try 2 of 3")


def main():
    source = Source(SEED)
    log = Log(source)
    transactions = Transactions()
    log.head = transactions.name(BLOCK_BEGIN, source)
    log.middle = transactions.name(MIDDLE_BEGIN, source)
    settings(log)
    workers = [Worker(f"wrk-{number}", 4400 + number) for number in range(1, 5)]
    for worker in workers:
        worker_day(log, worker, transactions)
    reloads(log, workers)
    morning_restart(log)
    afternoon_release(log)
    first_failures(log, transactions, log.middle, log.head)
    traffic(log, transactions, log.middle, log.head)
    long_readers(log, transactions)
    background(log)
    acquirer_trouble(log)
    log.write(sys.argv[1])


if __name__ == "__main__":
    main()
