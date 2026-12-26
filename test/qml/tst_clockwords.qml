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
            words: "Gusts to 90 km/h.",
            credit: "IMGW, level 2, issued 14:05."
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

        compare(Words.warningBody(Words.warningOf(plain, how), 40, wide), "IMGW, issued 14:05.");
    }

    function test_a_national_weather_service_warning_names_only_its_office() {
        const seattle = city({
            warningsFrom: "nws"
        });
        seattle.warning.service = "NWS Seattle WA";
        seattle.warning.description = "";
        seattle.warning.level = null;

        compare(Words.warningBody(Words.warningOf(seattle, how), 40, wide), "NWS Seattle WA.");
    }

    // A width for the cut's tests: one for each character.
    function wide(said) {
        return said.length;
    }

    function test_a_warnings_words_are_one_line_of_text_however_its_feed_breaks_them() {
        const broken = city({});
        broken.warning.description = "Gusts to 90 km/h\nalong the coast.\n\nStay in";

        compare(Words.warningOf(broken, how).words, "Gusts to 90 km/h along the coast. Stay in.");
    }

    function test_words_that_fit_their_lines_are_kept_whole() {
        compare(Words.warningBody({
            words: "Gusts to 90 km/h. Stay in.",
            credit: "IMGW."
        }, 10, wide), "Gusts to 90 km/h. Stay in. IMGW.");
    }

    function test_long_words_are_cut_at_the_last_whole_sentence_that_fits_and_the_credit_follows_whole() {
        const said = {
            words: "Gusts to 90 km/h. Trees may fall on roads. Stay away from the coast and from rivers.",
            credit: "IMGW, level 2, issued 14:05."
        };

        compare(Words.warningBody(said, 20, wide), "Gusts to 90 km/h. Trees may fall on roads. IMGW, level 2, issued 14:05.");
    }

    function test_a_stop_before_a_small_letter_ends_no_sentence() {
        const said = "Snow over 1000 metres. Max. gusts below the peaks. In exposed places near the peaks up to 100 km/h.";

        compare(Words.cutToLines(said, words => Words.linesOf(words, 20, wide) <= 3), "Snow over 1000 metres. Max. gusts below the peaks.");
    }

    function test_a_stop_after_a_short_word_or_a_figure_ends_no_sentence() {
        const said = "Neuschnee ca. 10 cm. Böen max. 90 km/h im Bergland. Gilt ab dem 26. Dezember. Ab kl. 18 Uhr in St. Gallen auch Regen.";

        compare(Words.sentenceEnds(said).map(end => said.slice(end - 9, end)), ["Bergland.", "Dezember."]);
    }

    function test_a_cut_never_stops_at_an_abbreviation_as_if_whole() {
        const said = "Es fallen verbreitet Schneemengen von ca. 10 cm, in Staulagen bis 20 cm, auf allen Straßen.";

        compare(Words.cutToLines(said, words => Words.linesOf(words, 20, wide) <= 3), "Es fallen verbreitet Schneemengen von ca. 10 cm, in Staulagen…");
    }

    function test_a_stop_before_a_figure_or_after_a_longer_shortening_ends_no_sentence() {
        const said = "Neuschnee über 1000 Meter. 10 cm in Tälern. Schnee von mind. 10 cm, Regen und evtl. Gewitter, inkl. Hagel. Approx. Sturm.";

        compare(Words.sentenceEnds(said).map(end => said.slice(end - 7, end)), ["Tälern.", " Hagel."]);
    }

    function test_a_cut_at_a_word_after_a_stop_puts_its_ellipsis_in_the_stops_place() {
        const said = `Neuschnee bis 10 cm. ${"x".repeat(70)} am Abend.`;

        compare(Words.cutToLines(said, words => Words.linesOf(words, 20, wide) <= 3), "Neuschnee bis 10 cm…");
    }

    function test_a_sentence_closed_by_a_quote_or_a_bracket_after_its_stop_ends_there() {
        const said = 'Police advise: "Avoid all travel." Coastal roads may flood (Danger to life!) Stay indoors tonight and tomorrow.';
        const quoted = city({});
        quoted.warning.description = 'Police advise: "Avoid all travel."';

        compare(Words.sentenceEnds(said).map(end => said.slice(end - 8, end)), ['travel."', 'o life!)']);
        compare(Words.cutToLines(said, words => Words.linesOf(words, 20, wide) <= 3), 'Police advise: "Avoid all travel."');
        compare(Words.warningOf(quoted, how).words, 'Police advise: "Avoid all travel."');
    }

    function test_a_cut_after_an_ellipsis_ends_in_one_ellipsis() {
        const said = `Des orages sont attendus… ${"x".repeat(70)} ce soir.`;

        compare(Words.cutToLines(said, words => Words.linesOf(words, 30, wide) <= 3), "Des orages sont attendus…");
    }

    function test_a_quote_closed_the_german_the_danish_or_the_french_way_ends_its_sentence() {
        const german = "Die Polizei rät: »Bleiben Sie zu Hause.« Straßen können überflutet werden.";
        const danish = "Politiet siger: ›Bliv hjemme.‹ Veje kan blive oversvømmet.";
        const french = "La préfecture dit : « Restez chez vous. » Les routes peuvent être inondées.";
        const ends = said => Words.sentenceEnds(said).map(end => said.slice(0, end));

        compare(ends(german), ["Die Polizei rät: »Bleiben Sie zu Hause.«"]);
        compare(ends(danish), ["Politiet siger: ›Bliv hjemme.‹"]);
        compare(ends(french), ["La préfecture dit : « Restez chez vous. »"]);
    }

    function test_a_german_quote_opened_after_a_stop_is_not_taken_into_the_sentence_before() {
        const said = "Sturm am Abend. »Bleiben Sie zu Hause.« Mehr folgt.";

        compare(Words.sentenceEnds(said).map(end => said.slice(0, end)), ["Sturm am Abend.", "Sturm am Abend. »Bleiben Sie zu Hause.«"]);
    }

    function test_words_ending_in_a_closed_quote_get_no_second_stop() {
        for (const said of ["»Bleiben Sie zu Hause.«", "« Restez chez vous. »", "›Bliv hjemme.‹"]) {
            const quoted = city({});
            quoted.warning.description = said;
            compare(Words.warningOf(quoted, how).words, said);
        }
    }

    function test_a_stop_before_a_letter_of_a_script_with_no_capitals_ends_a_sentence() {
        const said = "צפוי ערפל כבד באזורי החוף. הנהגים מתבקשים לנסוע בזהירות. הראות תרד אל מתחת למאה מטרים.";

        compare(Words.cutToLines(said, words => Words.linesOf(words, 30, wide) <= 2), "צפוי ערפל כבד באזורי החוף. הנהגים מתבקשים לנסוע בזהירות.");
    }

    function test_a_word_wider_than_a_line_takes_the_lines_it_runs_over() {
        const run = "x".repeat(50);

        compare(Words.linesOf(run, 20, wide), 3);
        compare(Words.linesOf(`Go ${run} now`, 20, wide), 4);
        compare(Words.cutToLines("y".repeat(100), words => Words.linesOf(words, 20, wide) <= 3), `${"y".repeat(59)}…`);
    }

    function test_a_first_sentence_too_long_is_cut_at_a_word_with_an_ellipsis() {
        const said = "Heavy rain over the past week, combined with snow melt, has raised the threat of landslides across the west.";

        compare(Words.cutToLines(said, words => Words.linesOf(words, 20, wide) <= 3), "Heavy rain over the past week, combined with snow melt, has…");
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
