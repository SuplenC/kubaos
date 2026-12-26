use std::fs;

use kubaos_core::sandbox::Sandbox;

use super::*;
use crate::testing;

/// A sandbox whose curl is a fake: it logs its call and answers with `body` and `status`, or
/// exits `exit` with `said`.
fn fake(dir: &std::path::Path, script: &str) -> (Sandbox, Curl) {
    let sandbox = Sandbox::new(&dir.join("sandbox"), &dir.join("home"), "tester");
    sandbox.stub("curl", script);
    let program = sandbox.bin().join("curl");
    let confined = sandbox.clone();
    (sandbox, Curl::with(move || confined.command(&program)))
}

#[test]
fn a_good_answer_is_the_body_and_the_request_names_nothing_of_the_machine() {
    let dir = tempfile::tempdir().expect("a folder");
    let body = dir.path().join("body.json");
    fs::write(&body, testing::BERLIN).expect("write the answer");
    let (sandbox, curl) = fake(dir.path(), &format!("cat '{}'\nprintf 200 >&2", body.display()));

    let got = curl
        .get(&forecast_url(&[Point {
            latitude: 52.52,
            longitude: 13.41,
        }]))
        .expect("fetched");

    assert_eq!(got, testing::BERLIN);
    let call = sandbox.calls().join("\n");
    assert!(call.contains("--user-agent weather-client/1.0"), "{call}");
    assert!(call.contains("--proto =https"), "{call}");
    assert!(
        call.contains("--globoff"),
        "a URL is asked as it is, never as a pattern: {call}"
    );
    assert!(call.contains("--max-time 20"), "{call}");
    assert!(!call.contains("--location"), "no redirect is followed: {call}");
    assert!(call.contains("latitude=52.52000&longitude=13.41000"), "{call}");
    assert!(!call.contains("tester"), "{call}");
}

#[test]
fn the_services_refusal_comes_back_as_its_answer() {
    let dir = tempfile::tempdir().expect("a folder");
    let body = dir.path().join("error.json");
    fs::write(&body, testing::ERROR).expect("write the answer");
    let (_sandbox, curl) = fake(dir.path(), &format!("cat '{}'\nprintf 400 >&2", body.display()));

    let got = curl
        .get(&forecast_url(&[Point {
            latitude: 999.0,
            longitude: 0.0,
        }]))
        .expect("an answer");

    assert_eq!(got, testing::ERROR);
}

#[test]
fn another_http_error_is_its_status() {
    let dir = tempfile::tempdir().expect("a folder");
    let (_sandbox, curl) = fake(dir.path(), "printf '<html>' \nprintf 503 >&2");

    let err = curl.get(FORECAST).expect_err("an error");

    assert!(matches!(err, FetchError::Status(503)), "{err:?}");
}

#[test]
fn no_network_is_curls_own_failure() {
    let dir = tempfile::tempdir().expect("a folder");
    let (_sandbox, curl) = fake(
        dir.path(),
        "printf 'curl: (6) Could not resolve host: api.open-meteo.com\\n000' >&2\nexit 6",
    );

    let err = curl.get(FORECAST).expect_err("no network");

    assert!(
        matches!(&err, FetchError::Curl { code: 6, said } if said.contains("Could not resolve host")),
        "{err:?}"
    );
}

#[test]
fn a_curl_that_is_not_there_fails_rather_than_finding_another() {
    let dir = tempfile::tempdir().expect("a folder");
    let (sandbox, curl) = fake(dir.path(), "exit 0");
    sandbox.without("curl");

    assert!(matches!(curl.get(FORECAST), Err(FetchError::Spawn(_))));
}

#[test]
fn one_request_asks_for_every_place() {
    let points = [
        Point {
            latitude: 35.7,
            longitude: 139.6875,
        },
        Point {
            latitude: -33.848_858,
            longitude: 151.195_51,
        },
    ];

    let url = forecast_url(&points);

    assert!(url.starts_with(
        "https://api.open-meteo.com/v1/forecast?latitude=35.70000,-33.84886&longitude=139.68750,151.19551&timezone=auto"
    ));
    assert!(air_url(&points).contains("&forecast_days=5"));
}
