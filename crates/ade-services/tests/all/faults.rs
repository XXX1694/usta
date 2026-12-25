use ade_services::is_a_fault;

#[test]
fn a_fault_is_known_by_its_level_its_name_or_its_status() {
    for line in [
        "ERROR cannot read the config",
        "2026-12-25 10:00:01 [ERROR] payment refused",
        "2026-12-25 10:00:01.120 UTC [71] FATAL:  password authentication failed",
        "level=error msg=\"no route\"",
        "ts=1 lvl=\"crit\" msg=x",
        "{\"level\":\"error\",\"msg\":\"no route\"}",
        "{\"severity\":\"CRITICAL\",\"message\":\"x\"}",
        "{\"level\":50,\"msg\":\"x\"}",
        "{\"status\":503,\"path\":\"/\"}",
        "Traceback (most recent call last):",
        "panic: runtime error: index out of range",
        "Unhandled rejection",
        "java.lang.IllegalStateException: closed",
        "10.0.0.1 - - [25/Dec/2026] \"GET / HTTP/1.1\" 502 157",
        "POST /orders 500 12 ms",
    ] {
        assert!(is_a_fault(line), "{line}");
    }
}

#[test]
fn a_word_about_errors_is_not_an_error() {
    for line in [
        "",
        "found 0 errors",
        "0 ERROR lines",
        "no error",
        "no ERROR here",
        "error=null",
        "ERROR=null status=200",
        "ERROR: none",
        "ERRORS are written to stderr",
        "LOG_ERRORS=1",
        "{\"level\":\"info\",\"error\":null}",
        "{\"level\":30,\"msg\":\"an error page was drawn\"}",
        "{\"level\":\"info\",\"status\":200}",
        "{broken",
        "GET /items 200 512",
        "\"GET /500 HTTP/1.1\" 200 502",
        "listening on 5432",
        "took 503 ms",
    ] {
        assert!(!is_a_fault(line), "{line}");
    }
}
