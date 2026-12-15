use super::*;
use crate::testing;
use crate::testing::at;

fn berlin() -> Forecast {
    forecasts(testing::BERLIN, 1).expect("reads").remove(0)
}

#[test]
fn one_place_is_an_object_read_on_its_own_clock() {
    let berlin = berlin();

    assert_eq!(berlin.zone, "Europe/Berlin");
    assert_eq!(berlin.offset, 3600);
    assert_eq!(berlin.now.at, at("2026-12-15T09:45:00Z"));
    assert_eq!(berlin.now.code, Some(61));
    assert_eq!(berlin.now.temperature, Some(8.3));
    assert_eq!(berlin.hours.len(), 168);
    assert_eq!(berlin.hours[0].at, at("2026-12-14T23:00:00Z"));
    assert_eq!(berlin.days.len(), 7);
    assert_eq!(berlin.days[0].date, "2026-12-15");
    assert_eq!(
        (berlin.days[0].sunrise, berlin.days[0].sunset),
        (Some(8 * 60 + 10), Some(15 * 60 + 52))
    );
}

#[test]
fn several_places_are_an_array_in_the_order_asked() {
    let two = forecasts(testing::TWO_CITIES, 2).expect("reads");

    assert_eq!(two[0].zone, "Asia/Tokyo");
    assert_eq!(two[1].zone, "Australia/Sydney");
    assert_eq!(two[1].offset, 39600);
}

#[test]
fn an_answer_for_another_count_of_places_is_refused() {
    assert!(matches!(
        forecasts(testing::TWO_CITIES, 3),
        Err(ApiError::Count { asked: 3, got: 2 })
    ));
}

#[test]
fn the_services_refusal_comes_back_in_its_own_words() {
    let err = forecasts(testing::ERROR, 1).expect_err("refused");

    assert!(
        matches!(&err, ApiError::Refused(reason) if reason.starts_with("Latitude must be in range")),
        "{err:?}"
    );
}

#[test]
fn a_null_is_a_value_the_service_has_none_for() {
    let mut answer: Value = serde_json::from_slice(testing::BERLIN).expect("JSON");
    answer["current"]["temperature_2m"] = Value::Null;
    answer["hourly"]["weather_code"][3] = Value::Null;
    answer["daily"]["sunrise"][2] = Value::Null;

    let berlin = forecasts(answer.to_string().as_bytes(), 1).expect("reads").remove(0);

    assert_eq!(berlin.now.temperature, None);
    assert_eq!(berlin.hours[3].code, None);
    assert_eq!(berlin.days[2].sunrise, None);
    assert!(berlin.days[2].sunset.is_some());
}

#[test]
fn the_rain_now_is_per_hour_from_its_quarter_hour_sum() {
    let answer = testing::week("Europe/Berlin", "2026-12-15", at("2026-12-15T11:00:00Z"));

    let forecast = forecasts(answer.to_string().as_bytes(), 1).expect("reads").remove(0);

    assert_eq!(forecast.now.rain, Some(1.0));
}

#[test]
fn an_hour_after_the_spring_change_lands_an_hour_closer_to_utc() {
    // Summer time starts in Berlin on 29 March 2026 at 02:00, which becomes 03:00.
    let answer = testing::week("Europe/Berlin", "2026-03-26", at("2026-03-26T09:00:00Z"));

    let forecast = forecasts(answer.to_string().as_bytes(), 1).expect("reads").remove(0);

    let noon = |date: &str| {
        let local = format!("{date}T12:00");
        let index = answer["hourly"]["time"]
            .as_array()
            .expect("times")
            .iter()
            .position(|time| time == &Value::String(local.clone()))
            .expect("noon is listed");
        forecast.hours[index].at
    };
    assert_eq!(noon("2026-03-28"), at("2026-03-28T11:00:00Z"));
    assert_eq!(noon("2026-03-30"), at("2026-03-30T10:00:00Z"));
    let steps: Vec<i64> = forecast.hours.windows(2).map(|pair| pair[1].at - pair[0].at).collect();
    assert!(steps.iter().all(|&step| step == 3_600_000), "every hour an hour on");
}

#[test]
fn the_hour_autumn_repeats_reads_as_two_hours() {
    // Summer time ends in Berlin on 25 October 2026: 02:00 to 03:00 comes twice.
    let answer = testing::week("Europe/Berlin", "2026-10-23", at("2026-10-23T09:00:00Z"));

    let forecast = forecasts(answer.to_string().as_bytes(), 1).expect("reads").remove(0);

    let mut instants: Vec<i64> = forecast.hours.iter().map(|hour| hour.at).collect();
    instants.dedup();
    assert_eq!(instants.len(), forecast.hours.len());
}

#[test]
fn the_air_quality_joins_each_place_by_its_order() {
    let mut forecast = vec![berlin()];

    air(testing::AIR_BERLIN, &mut forecast).expect("reads");

    assert_eq!(forecast[0].air.len(), 120);
    assert_eq!(forecast[0].air[0].at, at("2026-12-14T23:00:00Z"));
    assert_eq!(forecast[0].air[0].index, Some(2.0));
}

#[test]
fn an_air_quality_of_0_is_the_services_blank_and_reads_as_none() {
    // The service's real answer for Berlin while its European run was missing: 0 now and for 70
    // of the 120 hours, its particles at 0.0 too; 9 more hours it gave no index at all.
    let mut forecast = vec![berlin()];

    air(testing::AIR_BERLIN, &mut forecast).expect("reads");

    let blank = forecast[0].air.iter().filter(|hour| hour.index.is_none()).count();
    assert_eq!(forecast[0].now.air, None);
    assert_eq!(forecast[0].air[1].index, None);
    assert_eq!(blank, 79);
    assert!(forecast[0].air.iter().all(|hour| hour.index != Some(0.0)));
}
