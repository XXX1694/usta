use chrono::TimeDelta;
use serde_json::json;

use super::*;

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

fn failed(code: &str, said: &str) -> Trouble {
    Failure {
        code: &json!(code),
        details: &Value::Null,
        said: Some(said),
    }
    .understood(Some("Opus 5.6"), None, now())
}

#[test]
fn every_message_of_claude_code_leads_to_its_own_cause() {
    let opus = || Cause::Limit(Limit::Model("Opus".to_owned()));
    let sonnet = || Cause::Limit(Limit::Model("Sonnet".to_owned()));
    for (code, said, cause) in [
        (
            "rate_limit",
            "You've hit your session limit · resets 3:45pm",
            Cause::Limit(Limit::FiveHour),
        ),
        (
            "rate_limit",
            "You've hit your weekly limit · resets Mon 12:00am",
            Cause::Limit(Limit::Weekly),
        ),
        (
            "rate_limit",
            "You've hit your Opus limit · resets 3:45pm",
            opus(),
        ),
        (
            "rate_limit",
            "You've hit your Sonnet limit · resets 3:45pm",
            sonnet(),
        ),
        (
            "rate_limit",
            "You've hit your org's monthly spend limit · visit https://claude.ai/admin-settings/usage to raise it",
            Cause::Limit(Limit::Spend),
        ),
        (
            "rate_limit",
            "You've hit your individual usage limit",
            Cause::Limit(Limit::Spend),
        ),
        (
            "rate_limit",
            "API Error: Rate limit reached",
            Cause::Limit(Limit::Unnamed),
        ),
        (
            "rate_limit",
            "Server is temporarily limiting requests (not your usage limit)",
            Cause::Overloaded,
        ),
        ("billing_error", "Credit balance is too low", Cause::Billing),
        ("billing_error", "", Cause::Billing),
        (
            "server_error",
            "API Error: Repeated 529 Overloaded errors. The API is at capacity",
            Cause::Overloaded,
        ),
        (
            "server_error",
            "Opus is experiencing high load, please use /model to switch",
            Cause::Overloaded,
        ),
        (
            "server_error",
            "API Error: 500 Internal server error",
            Cause::ServerFault,
        ),
        (
            "server_error",
            "Response stalled mid-stream",
            Cause::ServerFault,
        ),
        ("server_error", "", Cause::ServerFault),
        (
            "server_error",
            "Unable to connect to API (ConnectionRefused)",
            Cause::Offline,
        ),
        (
            "unknown",
            "No internet route — the Mac is offline (ENETUNREACH)",
            Cause::Offline,
        ),
        ("unknown", "Connection dropped (ECONNRESET)", Cause::Offline),
        (
            "unknown",
            "Couldn't connect through your proxy (ECONNREFUSED)",
            Cause::Offline,
        ),
        (
            "authentication_failed",
            "Invalid API key · Fix external API key",
            Cause::KeyRefused,
        ),
        (
            "authentication_failed",
            "Invalid auth token · Fix external auth token",
            Cause::KeyRefused,
        ),
        (
            "authentication_failed",
            "API Error: 401 {\"error\":{\"message\":\"invalid x-api-key\"}}",
            Cause::KeyRefused,
        ),
        (
            "authentication_failed",
            "Your organization has disabled API key authentication",
            Cause::AccountRefused,
        ),
        (
            "authentication_failed",
            "Not logged in · Please run /login",
            Cause::SignedOut,
        ),
        (
            "authentication_failed",
            "Login expired · Please run /login",
            Cause::SignInExpired,
        ),
        (
            "authentication_failed",
            "API Error: 401 Invalid authentication credentials",
            Cause::SignInExpired,
        ),
        (
            "authentication_failed",
            "This organization has been disabled",
            Cause::AccountRefused,
        ),
        ("oauth_org_not_allowed", "", Cause::AccountRefused),
        (
            "account_on_hold",
            "Your account is on hold and can't use Claude Code.",
            Cause::AccountOnHold,
        ),
        (
            "cloud_credential_error",
            "AWS credentials expired or invalid",
            Cause::CloudAccess,
        ),
        (
            "model_not_found",
            "Model claude-opus-9 not found",
            Cause::ModelMissing,
        ),
        (
            "invalid_request",
            "There's an issue with the selected model (opus)",
            Cause::ModelMissing,
        ),
        ("invalid_request", "Prompt is too long", Cause::ContextFull),
        (
            "unknown",
            "Context limit reached · /compact or /clear to continue",
            Cause::ContextFull,
        ),
        (
            "max_output_tokens",
            "Claude's response exceeded the 32000 output token maximum",
            Cause::AnswerTooLong,
        ),
        ("invalid_request", "Image was too large", Cause::Refused),
        ("unknown", "Something new happened", Cause::Unknown),
        ("", "", Cause::Unknown),
        ("a_code_of_tomorrow", "", Cause::Unknown),
    ] {
        assert_eq!(failed(code, said).cause, cause, "{code}: {said}");
    }
}

#[test]
fn the_time_of_the_status_line_comes_before_the_time_in_the_words() {
    let exact = now() + TimeDelta::minutes(97);
    let plan = |at| PlanUsage {
        five_hour_percent: Some(100),
        five_hour_resets_at: Some(at),
        ..PlanUsage::default()
    };
    let limit = |plan| {
        Failure {
            code: &json!("rate_limit"),
            details: &json!("429"),
            said: Some("You've hit your session limit · resets 3:45pm"),
        }
        .understood(None, plan, now())
    };
    assert_eq!(limit(Some(plan(exact))).resets_at, Some(exact));
    let stale = limit(Some(plan(now() - TimeDelta::minutes(1))));
    assert!(stale.resets_at.is_some_and(|at| at > now()));
    assert_eq!(stale.resets_at, limit(None).resets_at);
}

#[test]
fn a_time_nobody_told_stays_unknown() {
    let bare = failed("rate_limit", "You've hit your session limit");
    assert_eq!(bare.resets_at, None);
}

#[test]
fn the_words_are_kept_once_and_not_without_end() {
    let twice = Failure {
        code: &json!("unknown"),
        details: &json!("boom"),
        said: Some("API Error: boom"),
    };
    assert_eq!(twice.words().as_deref(), Some("API Error: boom"));
    let both = Failure {
        code: &json!("rate_limit"),
        details: &json!("429 Too Many Requests"),
        said: Some("API Error: Rate limit reached"),
    };
    assert_eq!(
        both.words().as_deref(),
        Some("API Error: Rate limit reached\n429 Too Many Requests")
    );
    let endless = "я".repeat(LONGEST * 2);
    assert_eq!(
        failed("unknown", &endless).said.unwrap().chars().count(),
        LONGEST
    );
    let nothing = Failure {
        code: &Value::Null,
        details: &Value::Null,
        said: Some("  "),
    }
    .understood(None, None, now());
    assert_eq!((nothing.said, nothing.code), (None, None));
}

#[test]
fn the_zone_of_the_mac_is_read_from_its_link() {
    let link = Path::new("/var/db/timezone/zoneinfo/Asia/Almaty");
    assert_eq!(zone_name(link), Some("Asia/Almaty"));
    assert_eq!(zone_name(Path::new("/etc/elsewhere")), None);
}
