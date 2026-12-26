import QtQuick
import QtTest
import "../../config/quickshell/modules/clock/words.js" as Words

// How the clock card writes the weather: in the units the settings pick, °C and km/h without
// them, and a reading the service has no value for as a dash, which the sky leaves to the
// weather's usual; and an official warning with the service, level and time of issue its source's
// terms ask for, or the quiet line in its place.
TestCase {
    name: "ClockWords"

    readonly property var celsius: ({
            units: {
                temperature: "c",
                wind: "km/h"
            }
        })
    readonly property var fahrenheit: ({
            units: {
                temperature: "f",
                wind: "mph"
            }
        })
    // Home at 12:00 on 27 October; a city on home's own clock, so its times read as written here.
    readonly property var how: ({
            now: new Date(2026, 9, 27, 12, 0),
            here: 3600,
            timeFormat: "HH:mm"
        })

    function city(extra) {
        return Object.assign({
            country: "Poland",
            // design-allow(size): a test's fixture, not a design value.
            offset: 3600,
            warnings: "read",
            warningsFrom: "meteoalarm",
            warning: {
                event: "Strong wind",
                description: "Gusts to 90 km/h",
                service: "IMGW",
                level: 2,
                sent: new Date(2026, 9, 27, 14, 5).getTime(),
                ends: new Date(2026, 9, 28, 6, 0).getTime()
            }
        }, extra);
    }

    function test_a_temperature_is_written_in_the_unit_picked_and_in_celsius_without_one() {
        compare(Words.degrees(12.4, celsius), "12°");
        compare(Words.degrees(-2.6, celsius), "−3°");
        compare(Words.degrees(20, fahrenheit), "68°");
        compare(Words.degrees(-40, fahrenheit), "−40°");
        compare(Words.degrees(7, {}), "7°");
    }

    function test_a_wind_speed_given_in_metres_a_second_is_written_in_the_unit_picked() {
        compare(Words.speed(5, celsius), "18 km/h");
        compare(Words.speed(5, fahrenheit), "11 mph");
        compare(Words.speed(5, {
            units: {
                wind: "m/s"
            }
        }), "5 m/s");
        compare(Words.speed(5, {}), "18 km/h");
    }

    function test_a_missing_reading_is_a_dash() {
        compare(Words.number(null), "–");
        compare(Words.degrees(null, celsius), "–°");
        compare(Words.speed(null, celsius), "– km/h");
        compare(Words.clockOf(null, {
            timeFormat: "HH:mm"
        }), "–");
    }

    function test_the_sky_gets_the_readings_there_are_and_none_of_the_missing_ones() {
        const sky = Words.sky({
            wind: 3,
            visibility: null,
            air: null,
            hail: "none"
        });

        compare(sky, {
            wind: 3,
            hail: "none"
        });
    }

    function test_a_warning_from_meteoalarm_names_its_service_its_level_and_its_time_of_issue() {
        compare(Words.warningOf(city({}), how), {
            title: "Strong wind until 06:00",
            body: "Gusts to 90 km/h. IMGW, level 2, issued 14:05."
        });
    }

    function test_a_warning_more_than_a_day_away_names_its_weekday() {
        const later = city({});
        later.warning.ends = new Date(2026, 9, 29, 18, 0).getTime();

        compare(Words.warningOf(later, how).title, `Strong wind until ${Qt.locale().dayName(4, Locale.ShortFormat)} 18:00`);
    }

    function test_a_warning_with_no_level_or_no_words_says_what_it_has() {
        const plain = city({});
        plain.warning.level = null;
        plain.warning.description = "";

        compare(Words.warningOf(plain, how).body, "IMGW, issued 14:05.");
    }

    function test_a_national_weather_service_warning_names_only_its_office() {
        const seattle = city({
            warningsFrom: "nws"
        });
        seattle.warning.service = "NWS Seattle WA";
        seattle.warning.description = "";
        seattle.warning.level = null;

        compare(Words.warningOf(seattle, how).body, "NWS Seattle WA.");
    }

    function test_no_warning_is_no_banner() {
        compare(Words.warningOf(city({
            warning: null
        }), how), null);
    }

    function test_the_quiet_line_says_why_there_is_no_warning() {
        compare(Words.warningLine(city({
            warnings: "none"
        })), "Poland has no official weather warnings we can read.");
        compare(Words.warningLine(city({
            warnings: "unreachable"
        })), "Can't reach the official warnings.");
        compare(Words.warningLine(city({})), "");
        compare(Words.warningLine(city({
            warnings: "checking"
        })), "");
    }

    function test_the_warnings_credit_carries_meteoalarm_s_disclaimer_only_for_its_warnings() {
        const weather = {
            source: {
                warnings: {
                    name: "MeteoAlarm",
                    site: "https://meteoalarm.org",
                    disclaimer: "First sentence. The rest of it."
                }
            }
        };

        compare(Words.warningsCredit(city({}), weather), {
            words: "Warnings from MeteoAlarm",
            name: "Warnings from MeteoAlarm: opens MeteoAlarm's site",
            site: "https://meteoalarm.org",
            tip: "First sentence.",
            tipBody: "The rest of it."
        });
        compare(Words.warningsCredit(city({
            warningsFrom: "nws"
        }), weather), null);
    }
}
