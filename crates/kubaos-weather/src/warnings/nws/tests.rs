use super::*;
use crate::testing;
use crate::testing::at;

#[test]
fn the_alerts_at_a_point_are_read_with_their_office_and_times() {
    let alerts = alerts(testing::NWS_SEATTLE).expect("alerts");

    assert_eq!(alerts.len(), 3);
    let advisory = &alerts[0];
    assert_eq!(advisory.event, "Coastal Flood Advisory");
    assert_eq!(advisory.office, "NWS Seattle WA");
    assert_eq!(advisory.rank, 1);
    assert_eq!(advisory.sent, at("2026-12-25T18:12:00Z"));
    assert_eq!(advisory.ends, at("2026-12-25T23:00:00Z"));
    let statement = &alerts[2];
    assert_eq!(statement.ends, at("2026-12-26T00:00:00Z"), "no end: until it expires");
}

#[test]
fn the_services_refusal_is_no_list() {
    assert!(alerts(testing::NWS_REFUSAL).is_err());
}

#[test]
fn an_alert_in_bullets_says_its_what_without_its_label_and_never_where_or_when() {
    let alerts = alerts(testing::NWS_SEATTLE).expect("alerts");

    let words = &alerts[0].words;
    assert!(words.starts_with("For the Coastal Flood Advisory, minor coastal flooding.\nInundation"));
    assert!(words.ends_with("shorelines and low- lying coastal areas."));
    assert!(!words.contains("WHERE") && !words.contains("WHEN") && !words.contains('*'));
}

#[test]
fn an_alert_with_no_bullets_says_its_description_as_it_is() {
    let alerts = alerts(testing::NWS_SEATTLE).expect("alerts");

    assert!(alerts[2].words.starts_with("Heavy rainfall over the past week"));
    assert!(alerts[2].words.ends_with("geologic hazards at: http://bit.ly/2mtA3wn"));
}

#[test]
fn bullets_of_only_where_and_when_say_nothing() {
    assert_eq!(words("* WHERE...Seattle.\n\n* WHEN...Until 3 PM."), "");
    assert_eq!(
        words("* WHAT...Gusts to 50 mph.\n* WHERE...Seattle."),
        "Gusts to 50 mph."
    );
}

#[test]
fn a_where_or_when_paragraph_ends_at_a_blank_line() {
    assert_eq!(
        words("* WHERE...Seattle.\n\n* WHEN...Until 3 PM.\n\nHeavy rain may flood low roads."),
        "Heavy rain may flood low roads."
    );
}

#[test]
fn a_storm_warning_bulleted_its_own_way_says_its_text_as_it_is() {
    let tornado = "The National Weather Service in Norman has issued a\n\n\
        * Tornado Warning for...\n  Northwestern Cleveland County in central Oklahoma...\n\n\
        * Until 1015 PM CDT.\n\n\
        * At 932 PM CDT, a severe thunderstorm capable of producing a tornado was located\n  \
        near Moore, moving east at 25 mph.";
    assert_eq!(words(tornado), tornado);
}

#[test]
fn a_fire_warning_bulleted_its_own_way_says_its_text_less_where_and_when() {
    let red_flag = "...RED FLAG WARNING IN EFFECT...\n\n\
        * AFFECTED AREA...Fire weather zones 278 and 279.\n\n\
        * WHEN...From noon to 8 PM.\n\n\
        * WINDS...Southwest 20 to 30 mph with gusts up to 50 mph.\n\n\
        * IMPACTS...Any fires that develop will spread rapidly.";
    assert_eq!(
        words(red_flag),
        "...RED FLAG WARNING IN EFFECT...\n\n\
        * AFFECTED AREA...Fire weather zones 278 and 279.\n\n\
        * WINDS...Southwest 20 to 30 mph with gusts up to 50 mph.\n\n\
        * IMPACTS...Any fires that develop will spread rapidly."
    );
}
