import QtQuick
import QtTest
import "../../config/quickshell/modules/clock/words.js" as Words

// How the clock card writes the weather: in the units the settings pick, °C and km/h without
// them, and a reading the service has no value for as a dash, which the sky leaves to the
// weather's usual.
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
}
